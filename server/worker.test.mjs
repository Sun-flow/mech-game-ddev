// Tests for the upload service's Worker, with Node's built-in runner and
// in-memory stand-ins for the bucket, the index and the rate limiter:
//
//     node --test server/worker.test.mjs
//
// Nothing needs installing.

import assert from "node:assert/strict";
import { test } from "node:test";
import { gzipSync } from "node:zlib";

import worker from "./src/worker.js";

const URL_FEEDBACK = "https://service.example/v1/feedback";
const MAX_BODY = 8 * 1024 * 1024;

function fakeEnv({ allow = true, failInsert = false, failPut = false } = {}) {
  const env = {
    objects: new Map(),
    rows: [],
    statements: [],
    limiterKeys: [],
    BUCKET: {
      async put(key, value, options) {
        if (failPut) {
          throw new Error("put failed");
        }
        env.objects.set(key, { bytes: new Uint8Array(value), options });
      },
    },
    DB: {
      prepare(sql) {
        env.statements.push(sql);
        return {
          bind(...values) {
            return {
              async run() {
                if (failInsert) {
                  throw new Error("insert failed");
                }
                env.rows.push(values);
                return { success: true };
              },
            };
          },
        };
      },
    },
    LIMITER: {
      async limit({ key }) {
        env.limiterKeys.push(key);
        return { success: allow };
      },
    },
  };
  return env;
}

function validFile(extra = {}) {
  return {
    format: 2,
    game_version: "0.7.0",
    form: "experience",
    created: "2026-12-22T10:00:00Z",
    kind: "EXP",
    severity: null,
    screen: "build",
    ratings: { balance: 3, feel: 4, interface: null, look: 5, performance: 1, fun: 2 },
    details: "",
    files: [],
    ...extra,
  };
}

// The file in the game's order: `files` is the last key (section 13.10).
function filesLast(extra) {
  const { files, ...rest } = validFile(extra);
  return JSON.stringify({ ...rest, files });
}

function post(body, { url = URL_FEEDBACK, headers = {} } = {}) {
  return new Request(url, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "X-Game-Version": "0.7.0",
      "CF-Connecting-IP": "192.0.2.7",
      ...headers,
    },
    body,
  });
}

// A request whose headers say what the test wants, whatever the body holds:
// the Worker reads only `method`, `url`, `headers` and `body`.
function rawRequest(chunks, headers) {
  let pulled = 0;
  let cancelled = false;
  const body = new ReadableStream({
    pull(controller) {
      if (pulled < chunks.length) {
        controller.enqueue(chunks[pulled]);
        pulled += 1;
      } else {
        controller.close();
      }
    },
    cancel() {
      cancelled = true;
    },
    // Nothing is taken from the source before the Worker reads.
  }, { highWaterMark: 0 });
  return {
    request: { method: "POST", url: URL_FEEDBACK, headers: new Headers(headers), body },
    pulled: () => pulled,
    cancelled: () => cancelled,
  };
}

async function assertEmpty(response, status) {
  assert.equal(response.status, status);
  assert.equal((await response.arrayBuffer()).byteLength, 0);
  assert.equal(response.headers.get("Access-Control-Allow-Origin"), null);
}

function assertNothingStored(env) {
  assert.equal(env.objects.size, 0);
  assert.equal(env.rows.length, 0);
}

test("a valid file is stored as sent, indexed and answered 201", async () => {
  const env = fakeEnv();
  // Spacing, key order and a character outside ASCII must come back as sent.
  const text = '{ "game_version":"0.7.0",\n  "format": 2, "form":"experience", "kind":"EXP",' +
    ' "screen":"build", "details":"caf\u00e9 \u2713",' +
    ' "ratings":{"balance":3,"feel":4,"interface":null,"look":5,"performance":1,"fun":2} }\n';
  const sent = new TextEncoder().encode(text);
  const before = new Date().toISOString();
  const response = await worker.fetch(post(sent), env);
  const after = new Date().toISOString();
  await assertEmpty(response, 201);

  assert.equal(env.objects.size, 1);
  const [[key, object]] = [...env.objects];
  assert.match(key, /^feedback\/[0-9]{4}\/[0-9]{2}\/[0-9]{2}\/[0-9a-f]{16}\.json$/);
  assert.deepEqual(object.bytes, sent);
  assert.deepEqual(object.options, { httpMetadata: { contentType: "application/json" } });

  assert.equal(env.rows.length, 1);
  const [received, id, ...rest] = env.rows[0];
  assert.match(received, /^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}\.[0-9]{3}Z$/);
  assert.ok(before <= received && received <= after);
  assert.equal(key, `feedback/${received.slice(0, 10).replaceAll("-", "/")}/${id}.json`);
  assert.deepEqual(rest, ["0.7.0", "experience", "EXP", "build", 3, 4, null, 5, 1, 2, sent.byteLength]);

  // The statement takes every value as a bound parameter.
  assert.equal(env.statements.length, 1);
  assert.equal(env.statements[0].split("?").length - 1, env.rows[0].length);
  assert.ok(!env.statements[0].includes("0.7.0"));
});

test("the connecting address is the limiter's key and is stored nowhere", async () => {
  const env = fakeEnv();
  const response = await worker.fetch(post(JSON.stringify(validFile())), env);
  assert.equal(response.status, 201);
  assert.deepEqual(env.limiterKeys, ["192.0.2.7"]);
  const [[key, object]] = [...env.objects];
  const kept = key + JSON.stringify(object.options) + JSON.stringify(env.rows);
  assert.ok(!kept.includes("192.0.2.7"));
});

test("two uploads get different ids", async () => {
  const env = fakeEnv();
  await worker.fetch(post(JSON.stringify(validFile())), env);
  await worker.fetch(post(JSON.stringify(validFile())), env);
  assert.equal(env.objects.size, 2);
  assert.notEqual(env.rows[0][1], env.rows[1][1]);
});

test("version texts", async () => {
  for (const version of ["0.6.1", "10.20.30", "0.7.0-rc.1", "1.0.0-playtest-3"]) {
    const env = fakeEnv();
    const response = await worker.fetch(post(JSON.stringify(validFile({ game_version: version }))), env);
    assert.equal(response.status, 201, version);
    assert.equal(env.rows[0][2], version);
  }
  const bad = ["", "0.7", "0.7.0.1", "v0.7.0", "0.7.0-", "0.7.0 ", "0.7.0\n", "0.7.0-a b",
    "0.7.0+build", "0.7.0'; DROP TABLE feedback;--", "0.7.0-" + "a".repeat(27), 7, null, ["0.7.0"]];
  for (const version of bad) {
    const env = fakeEnv();
    const response = await worker.fetch(post(JSON.stringify(validFile({ game_version: version }))), env);
    await assertEmpty(response, 400);
    assertNothingStored(env);
  }
});

test("400 for a body that is not a format 2 file", async () => {
  const noVersion = validFile();
  delete noVersion.game_version;
  const noFormat = validFile();
  delete noFormat.format;
  const bodies = {
    "empty": "",
    "not JSON": "hello",
    "cut short": '{"format":2,"game_version":"0.7.0"',
    "an array": JSON.stringify([validFile()]),
    "a string": '"text"',
    "a number": "2",
    "null": "null",
    "format 1": JSON.stringify(validFile({ format: 1 })),
    "format as text": JSON.stringify(validFile({ format: "2" })),
    "no format": JSON.stringify(noFormat),
    "no version": JSON.stringify(noVersion),
    "not UTF-8": new Uint8Array([0x7b, 0x22, 0xff, 0xfe, 0x22, 0x7d]),
    "a byte order mark": new Uint8Array([0xef, 0xbb, 0xbf,
      ...new TextEncoder().encode(JSON.stringify(validFile()))]),
  };
  for (const [name, body] of Object.entries(bodies)) {
    const env = fakeEnv();
    const response = await worker.fetch(post(body), env);
    assert.equal(response.status, 400, name);
    await assertEmpty(response, 400);
    assertNothingStored(env);
  }
});

test("a body of exactly the limit is taken", async () => {
  const env = fakeEnv();
  const head = '{"format":2,"game_version":"0.7.0","details":"';
  const tail = '"}';
  const body = new Uint8Array(MAX_BODY).fill(0x61);
  body.set(new TextEncoder().encode(head), 0);
  body.set(new TextEncoder().encode(tail), MAX_BODY - tail.length);
  const response = await worker.fetch(post(body), env);
  assert.equal(response.status, 201);
  assert.equal(env.rows[0].at(-1), MAX_BODY);
  assert.equal([...env.objects.values()][0].bytes.byteLength, MAX_BODY);
});

test("a packed file is stored as sent, indexed from its head and answered 201", async () => {
  // The texts and the settings hold what could be taken for the key `files`.
  const text = filesLast({
    details: 'a "files": [ \\ and } caf\u00e9 \u2713',
    wanted: "files",
    settings: { files: { files: 1 }, list: ["files", { files: [] }] },
    files: [{ name: "events.jsonl", content: '{"format":1}\n'.repeat(9) }],
  });
  assert.ok(text.indexOf('"files":[{') > text.indexOf('"settings"'));
  const sent = new Uint8Array(gzipSync(text));
  const env = fakeEnv();
  const response = await worker.fetch(post(sent, { headers: { "Content-Type": "application/gzip" } }), env);
  await assertEmpty(response, 201);
  const [[key, object]] = [...env.objects];
  assert.match(key, /^feedback\/[0-9/]+\/[0-9a-f]{16}\.json$/);
  assert.deepEqual(object.bytes, sent);
  assert.deepEqual(object.options, { httpMetadata: { contentType: "application/gzip" } });
  assert.deepEqual(env.rows[0].slice(2),
    ["0.7.0", "experience", "EXP", "build", 3, 4, null, 5, 1, 2, sent.byteLength]);
});

test("a packed file far over the limit unpacked is taken, and little of it is unpacked", async (t) => {
  let written = 0;
  const real = globalThis.DecompressionStream;
  t.after(() => { globalThis.DecompressionStream = real; });
  globalThis.DecompressionStream = class {
    constructor(format) {
      const inner = new real(format);
      const writer = inner.writable.getWriter();
      this.readable = inner.readable;
      this.writable = new WritableStream({
        write(chunk) {
          written += chunk.length;
          return writer.write(chunk);
        },
        close: () => writer.close(),
      });
    }
  };
  let lines = "";
  for (let i = 0; lines.length < 10 * 1024 * 1024; i += 1) {
    lines += `{"t":${i},"v":"${(i * 2654435761 % 4294967296).toString(16)}"}\n`;
  }
  const sent = new Uint8Array(gzipSync(filesLast({ files: [{ content: lines }] })));
  assert.ok(sent.length > 1024 * 1024);
  const env = fakeEnv();
  const response = await worker.fetch(post(sent), env);
  await assertEmpty(response, 201);
  assert.equal(env.rows[0].at(-1), sent.byteLength);
  assert.ok(written < 128 * 1024, `unpacked ${written} packed bytes`);
});

test("a packed file of the longest texts fits the head", async () => {
  // The experience form's limits (section 10.14), and more settings than the
  // game has.
  const env = fakeEnv();
  const response = await worker.fetch(post(gzipSync(filesLast({
    details: "\u{1f600}".repeat(1000), wanted: "\u{1f600}".repeat(500),
    enjoyed: "\n".repeat(500), frustrated: '"'.repeat(500),
    settings: Object.fromEntries(Array.from({ length: 200 }, (_, i) => [`key_${i}`, "x".repeat(60)])),
    files: [{ content: "x".repeat(100000) }],
  }))), env);
  await assertEmpty(response, 201);
});

test("400 for a packed body that is not a format 2 file", async () => {
  const valid = gzipSync(JSON.stringify(validFile()));
  const bodies = {
    "format 1": gzipSync(JSON.stringify(validFile({ format: 1 }))),
    "format only after the files": gzipSync('{"files":[],"format":2,"game_version":"0.7.0"}'),
    "an array": gzipSync(JSON.stringify([validFile()])),
    "not JSON": gzipSync("hello"),
    "nothing": gzipSync(""),
    "packed twice": gzipSync(valid),
    "a head that never ends": gzipSync(JSON.stringify(validFile({ details: "x".repeat(1024 * 1024) }))),
    "cut short in the head": valid.subarray(0, 40),
    "not gzip after its first bytes": new Uint8Array([0x1f, 0x8b, 1, 2, 3]),
    "the first bytes alone": new Uint8Array([0x1f, 0x8b]),
  };
  for (const [name, body] of Object.entries(bodies)) {
    const env = fakeEnv();
    const response = await worker.fetch(post(body), env);
    assert.equal(response.status, 400, name);
    assertNothingStored(env);
  }
});

test("413 by the Content-Length header, without reading the body", async () => {
  const env = fakeEnv();
  const raw = rawRequest([new TextEncoder().encode(JSON.stringify(validFile()))],
    { "Content-Length": String(MAX_BODY + 1) });
  const response = await worker.fetch(raw.request, env);
  await assertEmpty(response, 413);
  assert.equal(raw.pulled(), 0);
  assertNothingStored(env);
});

test("413 for a body longer than its header says, and reading stops", async () => {
  const env = fakeEnv();
  const chunk = new Uint8Array(1024 * 1024).fill(0x20);
  // 12 MiB behind a header that says 100 bytes.
  const raw = rawRequest(new Array(12).fill(chunk), { "Content-Length": "100" });
  const response = await worker.fetch(raw.request, env);
  await assertEmpty(response, 413);
  assert.ok(raw.cancelled());
  assert.ok(raw.pulled() <= 10, `read ${raw.pulled()} chunks`);
  assertNothingStored(env);
});

test("413 for a body over the limit with no Content-Length", async () => {
  const env = fakeEnv();
  const raw = rawRequest([new Uint8Array(MAX_BODY), new Uint8Array(1)], {});
  const response = await worker.fetch(raw.request, env);
  await assertEmpty(response, 413);
  assertNothingStored(env);
});

test("429 when the limiter refuses, before the body is read", async () => {
  const env = fakeEnv({ allow: false });
  const raw = rawRequest([new TextEncoder().encode(JSON.stringify(validFile()))],
    { "CF-Connecting-IP": "192.0.2.7" });
  const response = await worker.fetch(raw.request, env);
  await assertEmpty(response, 429);
  assert.equal(raw.pulled(), 0);
  assert.deepEqual(env.limiterKeys, ["192.0.2.7"]);
  assertNothingStored(env);
});

test("404 for every other method and path, without asking the limiter", async () => {
  const body = JSON.stringify(validFile());
  const requests = [
    new Request(URL_FEEDBACK),
    new Request(URL_FEEDBACK, { method: "HEAD" }),
    new Request(URL_FEEDBACK, { method: "OPTIONS" }),
    new Request(URL_FEEDBACK, { method: "PUT", body }),
    new Request(URL_FEEDBACK, { method: "DELETE" }),
    new Request("https://service.example/"),
    post(body, { url: "https://service.example/" }),
    post(body, { url: "https://service.example/v1/match" }),
    post(body, { url: "https://service.example/v1/feedback/" }),
    post(body, { url: "https://service.example/v1/feedback/0123456789abcdef.json" }),
    post(body, { url: "https://service.example/V1/FEEDBACK" }),
    new Request("https://service.example/feedback/2026/12/22/0123456789abcdef.json"),
  ];
  for (const request of requests) {
    const env = fakeEnv();
    const response = await worker.fetch(request, env);
    assert.equal(response.status, 404, `${request.method} ${request.url}`);
    await assertEmpty(response, 404);
    assert.deepEqual(env.limiterKeys, []);
    assertNothingStored(env);
  }
});

test("a query after the path does not change the answer", async () => {
  const env = fakeEnv();
  const response = await worker.fetch(post(JSON.stringify(validFile()), { url: URL_FEEDBACK + "?a=1" }), env);
  assert.equal(response.status, 201);
});

test("untrusted index values become NULL and the file is still stored", async () => {
  const cases = [
    [{ form: 7, kind: ["EXP"], screen: { a: 1 } }, [null, null, null]],
    [{ form: "x".repeat(33), kind: "y".repeat(32), screen: null }, [null, "y".repeat(32), null]],
    [{ form: undefined, kind: true, screen: "" }, [null, null, ""]],
  ];
  for (const [extra, expected] of cases) {
    const env = fakeEnv();
    const response = await worker.fetch(post(JSON.stringify(validFile(extra))), env);
    assert.equal(response.status, 201);
    assert.deepEqual(env.rows[0].slice(3, 6), expected);
    assert.equal(env.objects.size, 1);
  }

  const ratings = [
    [{ balance: 0, feel: 6, interface: 2.5, look: "3", performance: true, fun: [4] },
      [null, null, null, null, null, null]],
    [{ balance: 1, feel: 5, interface: -1, look: 1e3, performance: {}, fun: 3.0 },
      [1, 5, null, null, null, 3]],
    [{ balance: 4 }, [4, null, null, null, null, null]],
    ["high", [null, null, null, null, null, null]],
    [[1, 2, 3, 4, 5, 1], [null, null, null, null, null, null]],
    [null, [null, null, null, null, null, null]],
    [undefined, [null, null, null, null, null, null]],
  ];
  for (const [value, expected] of ratings) {
    const env = fakeEnv();
    const response = await worker.fetch(post(JSON.stringify(validFile({ ratings: value }))), env);
    assert.equal(response.status, 201);
    assert.deepEqual(env.rows[0].slice(6, 12), expected);
  }
});

test("500 when the index insert fails; the object stays", async () => {
  const env = fakeEnv({ failInsert: true });
  const response = await worker.fetch(post(JSON.stringify(validFile())), env);
  await assertEmpty(response, 500);
  assert.equal(env.objects.size, 1);
  assert.equal(env.rows.length, 0);
});

test("500 when the object cannot be stored; no index row", async () => {
  const env = fakeEnv({ failPut: true });
  const response = await worker.fetch(post(JSON.stringify(validFile())), env);
  await assertEmpty(response, 500);
  assertNothingStored(env);
});

test("the program writes no log", async () => {
  const { readFile } = await import("node:fs/promises");
  const source = await readFile(new URL("./src/worker.js", import.meta.url), "utf8");
  const code = source.split("\n").filter((line) => !line.trim().startsWith("//")).join("\n");
  assert.ok(!/console\s*\./.test(code));
});
