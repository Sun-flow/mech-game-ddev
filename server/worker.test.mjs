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
const URL_MATCH = "https://service.example/v1/match";
const MAX_BODY = 8 * 1024 * 1024;
const MAX_MATCH_BODY = 256 * 1024;

function fakeEnv({ allow = true, allowMatch = true, failInsert = false, failPut = false } = {}) {
  const env = {
    objects: new Map(),
    rows: [],
    statements: [],
    limiterKeys: [],
    matchLimiterKeys: [],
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
    MATCH_LIMITER: {
      async limit({ key }) {
        env.matchLimiterKeys.push(key);
        return { success: allowMatch };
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
    new Request(URL_MATCH),
    new Request(URL_MATCH, { method: "PUT", body }),
    post(body, { url: "https://service.example/v1/match/" }),
    post(body, { url: "https://service.example/v1/matches" }),
    post(body, { url: "https://service.example/v1/match/0123456789abcdef.mgm" }),
    new Request("https://service.example/match/2027/01/01/0123456789abcdef.mgm"),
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
    assert.deepEqual(env.matchLimiterKeys, []);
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

// ---------------------------------------------------------------------------
// Match files (SPECS.md section 22, R22.8 and R22.9; AC152).
// ---------------------------------------------------------------------------

const MATCH_ID = Uint8Array.from({ length: 16 }, (_, n) => 0xa0 + n);
const MATCH_ID_HEX = "a0a1a2a3a4a5a6a7a8a9aaabacadaeaf";

// A match file as the game writes it (sections 7.2 and 13.3): 12 header
// bytes, then the payload, which starts with the game version as a text (a
// length byte and its characters), the 16 bytes of the match ID and the
// layout's byte. `rest` stands for the fields after them, which the service
// does not read.
function matchFile({
  version = "0.7.1",
  protocol = 7,
  type = 100,
  reserved = 0,
  layout = 2,
  magic = [0x4d, 0x47, 0x44, 0x31],
  rest = 300,
  length = null,
} = {}) {
  const text = new TextEncoder().encode(version);
  const payload = new Uint8Array(1 + text.length + 16 + 1 + rest);
  payload[0] = text.length;
  payload.set(text, 1);
  payload.set(MATCH_ID, 1 + text.length);
  payload[1 + text.length + 16] = layout;
  for (let n = 1 + text.length + 17; n < payload.length; n += 1) {
    payload[n] = (n * 31) % 251;
  }
  const file = new Uint8Array(12 + payload.length);
  file.set(magic, 0);
  const view = new DataView(file.buffer);
  view.setUint16(4, protocol, true);
  file[6] = type;
  file[7] = reserved;
  view.setUint32(8, length ?? payload.length, true);
  file.set(payload, 12);
  return file;
}

function postMatch(body, headers = {}) {
  return post(body, {
    url: URL_MATCH,
    headers: { "Content-Type": "application/gzip", ...headers },
  });
}

test("a match file is stored as sent, packed or plain, indexed and answered 201", async () => {
  for (const packed of [true, false]) {
    const env = fakeEnv();
    const file = matchFile();
    const sent = packed ? new Uint8Array(gzipSync(file)) : file;
    const before = new Date().toISOString();
    const response = await worker.fetch(postMatch(sent), env);
    const after = new Date().toISOString();
    await assertEmpty(response, 201);

    assert.equal(env.objects.size, 1);
    const [[key, object]] = [...env.objects];
    assert.match(key, /^match\/[0-9]{4}\/[0-9]{2}\/[0-9]{2}\/[0-9a-f]{16}\.mgm$/);
    assert.deepEqual(object.bytes, sent, "the body as sent");
    assert.equal(
      object.options.httpMetadata.contentType,
      packed ? "application/gzip" : "application/octet-stream",
    );
    // Nothing of the request is kept with the object.
    assert.deepEqual(Object.keys(object.options), ["httpMetadata"]);
    assert.deepEqual(Object.keys(object.options.httpMetadata), ["contentType"]);

    assert.equal(env.rows.length, 1);
    assert.match(env.statements[0], /^INSERT INTO matches \(/);
    const [received, id, version, protocol, matchId, layout, size, ...more] = env.rows[0];
    assert.deepEqual(more, []);
    assert.ok(before <= received && received <= after, received);
    assert.equal(key, `match/${received.slice(0, 4)}/${received.slice(5, 7)}/${received.slice(8, 10)}/${id}.mgm`);
    assert.equal(version, "0.7.1");
    assert.equal(protocol, 7);
    assert.equal(matchId, MATCH_ID_HEX);
    assert.equal(layout, 2);
    assert.equal(size, sent.byteLength);
    // The match's limiter was asked, the feedback's was not.
    assert.deepEqual(env.matchLimiterKeys, ["192.0.2.7"]);
    assert.deepEqual(env.limiterKeys, []);
  }
});

test("a match upload keeps no address and no header of the request", async () => {
  const env = fakeEnv();
  const sent = new Uint8Array(gzipSync(matchFile()));
  const response = await worker.fetch(
    postMatch(sent, { "CF-Connecting-IP": "198.51.100.23", "User-Agent": "someone's machine" }),
    env,
  );
  assert.equal(response.status, 201);
  const kept = JSON.stringify([...env.objects.keys(), ...env.rows.flat()]) +
    JSON.stringify([...env.objects.values()].map((object) => object.options));
  for (const secret of ["198.51.100.23", "someone", "0.7.0"]) {
    // "0.7.0" is the request's X-Game-Version; the row's version is the file's.
    assert.ok(!kept.includes(secret), secret);
  }
});

test("the start of a match file: versions, layouts and the longest version text", async () => {
  const taken = [
    { version: "0.7.1" },
    { version: "12.345.6789" },
    { version: "1.0.0-rc.1" },
    { version: "1.2.3-" + "a".repeat(26) }, // 32 characters
    { protocol: 6 },
    { protocol: 65535 },
    { layout: 0 },
    { layout: 255 },
    { rest: 0 },
    { length: 16 * 1024 * 1024 },
  ];
  for (const fields of taken) {
    for (const packed of [true, false]) {
      const env = fakeEnv();
      const file = matchFile(fields);
      const response = await worker.fetch(postMatch(packed ? gzipSync(file) : file), env);
      assert.equal(response.status, 201, JSON.stringify(fields));
      const [, , version, protocol, , layout] = env.rows[0];
      assert.equal(version, fields.version ?? "0.7.1");
      assert.equal(protocol, fields.protocol ?? 7);
      assert.equal(layout, fields.layout ?? 2);
    }
  }
});

test("400 for a body that does not start as a match file does", async () => {
  const whole = matchFile();
  const refused = {
    "empty": new Uint8Array(0),
    "a feedback file": new TextEncoder().encode(JSON.stringify(validFile())),
    "other first bytes": matchFile({ magic: [0x4d, 0x47, 0x44, 0x32] }),
    "a message's type": matchFile({ type: 1 }),
    "a reserved byte that is not zero": matchFile({ reserved: 1 }),
    "a length over 16 MiB": matchFile({ length: 16 * 1024 * 1024 + 1 }),
    "a length shorter than the start": matchFile({ length: 10 }),
    "no version": matchFile({ version: "" }),
    "a version that is no version": matchFile({ version: "seven" }),
    "a version with a line break": matchFile({ version: "0.7.1\n" }),
    "a version text of 33 characters": matchFile({ version: "1.2.3-" + "a".repeat(27) }),
    "cut off in the header": whole.subarray(0, 11),
    "cut off in the version": whole.subarray(0, 15),
    "cut off in the match ID": whole.subarray(0, 12 + 1 + 5 + 15),
    "cut off before the layout": whole.subarray(0, 12 + 1 + 5 + 16),
  };
  for (const [name, file] of Object.entries(refused)) {
    for (const packed of [true, false]) {
      const env = fakeEnv();
      const response = await worker.fetch(postMatch(packed ? gzipSync(file) : file), env);
      await assertEmpty(response, 400);
      assert.equal(response.status, 400, name);
      assertNothingStored(env);
    }
  }
  // A packed body that does not unpack.
  const broken = new Uint8Array(gzipSync(whole));
  broken.fill(0xff, 10, 40);
  const env = fakeEnv();
  await assertEmpty(await worker.fetch(postMatch(broken.subarray(0, 40)), env), 400);
  assertNothingStored(env);
});

test("a match file posted as feedback is refused", async () => {
  for (const packed of [true, false]) {
    const env = fakeEnv();
    const file = matchFile();
    const response = await worker.fetch(post(packed ? gzipSync(file) : file), env);
    await assertEmpty(response, 400);
    assertNothingStored(env);
  }
});

test("a packed match file far over a megabyte unpacked is taken, and little of it is unpacked", async (t) => {
  const env = fakeEnv();
  // 8 MiB of one byte after the start packs to a few kilobytes.
  const file = matchFile({ rest: 0, length: 8 * 1024 * 1024 });
  const long = new Uint8Array(12 + 8 * 1024 * 1024);
  long.set(file);
  const sent = new Uint8Array(gzipSync(long));
  let unpacked = 0;
  const Real = globalThis.DecompressionStream;
  globalThis.DecompressionStream = class {
    constructor(format) {
      const real = new Real(format);
      const counted = new TransformStream({
        transform(chunk, controller) {
          unpacked += chunk.byteLength;
          controller.enqueue(chunk);
        },
      });
      this.writable = real.writable;
      this.readable = real.readable.pipeThrough(counted);
    }
  };
  t.after(() => {
    globalThis.DecompressionStream = Real;
  });
  const response = await worker.fetch(postMatch(sent), env);
  assert.equal(response.status, 201);
  assert.deepEqual(env.objects.values().next().value.bytes, sent);
  assert.ok(unpacked < 2 * 1024 * 1024, `${unpacked} bytes were unpacked`);
});

test("413 for a match body over the limit, by its header or by its bytes", async () => {
  const env = fakeEnv();
  const raw = rawRequest([new Uint8Array(16)], {
    "Content-Length": String(MAX_MATCH_BODY + 1),
    "CF-Connecting-IP": "192.0.2.7",
  });
  raw.request.url = URL_MATCH;
  await assertEmpty(await worker.fetch(raw.request, env), 413);
  assert.equal(raw.pulled(), 0, "the body was not read");
  assertNothingStored(env);

  // One byte over, with no header to say so, and with a header that lies.
  const file = matchFile({ rest: 0 });
  const over = new Uint8Array(MAX_MATCH_BODY + 1);
  over.set(file);
  const unsaid = fakeEnv();
  await assertEmpty(await worker.fetch(postMatch(over), unsaid), 413);
  assertNothingStored(unsaid);
  const lying = rawRequest([over.subarray(0, 100_000), over.subarray(100_000)], {
    "Content-Length": "100",
    "CF-Connecting-IP": "192.0.2.7",
  });
  lying.request.url = URL_MATCH;
  const lied = fakeEnv();
  await assertEmpty(await worker.fetch(lying.request, lied), 413);
  assertNothingStored(lied);

  // Exactly the limit is taken; what feedback may send is far over it.
  const exact = new Uint8Array(MAX_MATCH_BODY);
  exact.set(matchFile({ rest: 0, length: MAX_MATCH_BODY - 12 }));
  const taken = fakeEnv();
  assert.equal((await worker.fetch(postMatch(exact), taken)).status, 201);
  assert.equal(taken.rows[0][6], MAX_MATCH_BODY);
  assert.equal(MAX_MATCH_BODY, 262144);
  assert.ok(MAX_MATCH_BODY < MAX_BODY);
});

test("429 when the match limiter refuses, before the body is read; the feedback's is not asked", async () => {
  const env = fakeEnv({ allowMatch: false });
  const raw = rawRequest([matchFile()], { "CF-Connecting-IP": "192.0.2.7" });
  raw.request.url = URL_MATCH;
  await assertEmpty(await worker.fetch(raw.request, env), 429);
  assert.equal(raw.pulled(), 0);
  assert.deepEqual(env.matchLimiterKeys, ["192.0.2.7"]);
  assert.deepEqual(env.limiterKeys, []);
  assertNothingStored(env);

  // Each path has its own limit: feedback refused, a match still taken.
  const other = fakeEnv({ allow: false });
  assert.equal((await worker.fetch(postMatch(matchFile()), other)).status, 201);
  assert.equal((await worker.fetch(post(JSON.stringify(validFile())), other)).status, 429);
});

test("500 when the storage or the index fails for a match, with nothing logged", async (t) => {
  const logged = [];
  for (const name of ["log", "warn", "error", "info", "debug"]) {
    const real = console[name];
    console[name] = (...words) => logged.push(words);
    t.after(() => {
      console[name] = real;
    });
  }
  for (const failure of [{ failPut: true }, { failInsert: true }]) {
    const env = fakeEnv(failure);
    await assertEmpty(await worker.fetch(postMatch(gzipSync(matchFile())), env), 500);
    assert.equal(env.rows.length, 0);
  }
  assert.deepEqual(logged, []);
});

test("the configuration has a limit of 20 in 60 seconds for matches and a table for them", async () => {
  const { readFileSync } = await import("node:fs");
  const here = new URL(".", import.meta.url);
  const toml = readFileSync(new URL("wrangler.toml", here), "utf8");
  const limits = [...toml.matchAll(
    /\[\[ratelimits\]\]\nname = "([A-Z_]+)"\nnamespace_id = "([0-9]+)"\nsimple = \{ limit = ([0-9]+), period = ([0-9]+) \}/g,
  )].map(([, name, namespace, limit, period]) => [name, namespace, Number(limit), Number(period)]);
  assert.deepEqual(limits, [
    ["LIMITER", "1001", 5, 60],
    ["MATCH_LIMITER", "1002", 20, 60],
  ]);
  const schema = readFileSync(new URL("schema.sql", here), "utf8");
  const table = /CREATE TABLE IF NOT EXISTS matches \(([^;]*)\);/.exec(schema);
  assert.ok(table, "schema.sql makes the table matches");
  const columns = table[1].split("\n").map((line) => line.trim().split(" ")[0]).filter(Boolean);
  assert.deepEqual(columns, ["received", "id", "game_version", "protocol", "match_id", "layout", "size"]);
});
