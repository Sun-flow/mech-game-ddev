// The game's upload service (SPECS.md section 13.10, R18.17): a Cloudflare
// Worker with a bucket of object storage (R2, binding BUCKET), an index
// database (D1, binding DB) and the host's rate limiting binding (LIMITER).
//
// It takes two requests, each with a file as the body, packed with gzip as
// the game sends it or plain, stores the body as one object and adds one
// index row:
//
// - `POST /v1/feedback`, a feedback file of format 2 (R18.15);
// - `POST /v1/match`, a finished match's file, the display names of its
//   players who share in it and no clock time (R22.4), from a player
//   who shares their matches (section 22, R22.5 and R22.8), counted by a
//   rate limiting binding of its own (MATCH_LIMITER, R22.9).
//
// Nothing can be read through it: every other method and path is answered
// 404, and files are fetched by the owner's account only (`fetch.py`).
//
// What it keeps: the file as sent, and the index row. What it does not keep:
// the sender's address, any header of the request, or a log of them. So this
// file never calls `console.log` and `wrangler.toml` turns observability off.
// The connecting address is read once, as the key of the host's rate limiter,
// and goes nowhere else.

// R18.15: the upload limit is 8 MiB, of the body as sent.
const MAX_BODY = 8 * 1024 * 1024;

// A packed file can unpack to a hundred megabytes, which takes more processor
// time than the host gives a request. So only its head is unpacked, at most
// HEAD_LIMIT bytes: the fields before `files` (section 13.10's order), whose
// texts have limits, fit in it. The packed bytes go in a slice at a time,
// because the host unpacks a whole slice at once, up to a thousand times its
// size.
const HEAD_LIMIT = 64 * 1024;
const PACKED_SLICE = 1024;

// The game version: MAJOR.MINOR.PATCH, with an optional suffix after a
// hyphen, at most 32 characters.
const VERSION = /^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$/;
const MAX_VERSION = 32;

// The longest `form`, `kind` or `screen` the index keeps.
const MAX_CODE = 32;

// The six ratings, in the order of the index's columns (`schema.sql`).
const RATINGS = ["balance", "feel", "interface", "look", "performance", "fun"];

const INSERT =
  "INSERT INTO feedback (received, id, game_version, form, kind, screen, " +
  "rating_balance, rating_feel, rating_interface, rating_look, " +
  "rating_performance, rating_fun, size) " +
  "VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";

// Every answer has an empty body and no header of ours: no CORS headers, as
// only the game calls the service.
function answer(status) {
  return new Response(null, { status });
}

// The body's bytes, or null once more than `limit` bytes have arrived. The
// Content-Length header is not trusted: the bytes are counted as they come.
async function readBody(request, limit) {
  if (!request.body) {
    return new Uint8Array(0);
  }
  const reader = request.body.getReader();
  const chunks = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) {
      break;
    }
    size += value.byteLength;
    if (size > limit) {
      await reader.cancel().catch(() => {});
      return null;
    }
    chunks.push(value);
  }
  const bytes = new Uint8Array(size);
  let at = 0;
  for (const chunk of chunks) {
    bytes.set(chunk, at);
    at += chunk.byteLength;
  }
  return bytes;
}

// A gzip stream starts with these two bytes, and neither a JSON text nor a
// match file does.
function isPacked(bytes) {
  return bytes.length >= 2 && bytes[0] === 0x1f && bytes[1] === 0x8b;
}

// The start of what `packed` unpacks to: all of it, or its first `limit`
// bytes. Null when it does not unpack that far.
async function unpackHead(packed, limit = HEAD_LIMIT) {
  const stream = new DecompressionStream("gzip");
  const writer = stream.writable.getWriter();
  const reader = stream.readable.getReader();
  const head = new Uint8Array(limit);
  let size = 0;

  const reading = (async () => {
    while (size < limit) {
      const { done, value } = await reader.read();
      if (done) {
        break;
      }
      const part = value.subarray(0, limit - size);
      head.set(part, size);
      size += part.length;
    }
  })();
  // A stream piped in would be unpacked to its end, whatever is read of it,
  // so each slice is written only while the head still wants more. The host
  // may take some slices ahead of the reading; they are small for that.
  const writing = (async () => {
    for (let at = 0; at < packed.length && size < limit; at += PACKED_SLICE) {
      await writer.write(packed.subarray(at, at + PACKED_SLICE));
    }
    if (size < limit) {
      await writer.close();
    }
  })();
  // Once the head is full, what the writing still waits for is not wanted.
  writing.catch(() => {});

  try {
    await reading;
  } catch {
    return null;
  }
  reader.cancel().catch(() => {});
  return head.subarray(0, size);
}

// The bytes of a JSON object up to its own key `files`, closed there, so that
// they parse without the files' contents. The bytes as they are when the
// object has no such key.
function withoutFiles(bytes) {
  const QUOTE = 0x22;
  const BACKSLASH = 0x5c;
  const key = new TextEncoder().encode('"files":');
  let depth = 0;
  for (let i = 0; i < bytes.length; i += 1) {
    const byte = bytes[i];
    if (byte === QUOTE) {
      if (depth === 1 && key.every((want, n) => bytes[i + n] === want)) {
        const closed = new Uint8Array(i + key.length + 2);
        closed.set(bytes.subarray(0, i + key.length));
        closed.set([0x30, 0x7d], i + key.length); // 0}
        return closed;
      }
      // To the end of this text.
      for (i += 1; i < bytes.length && bytes[i] !== QUOTE; i += 1) {
        if (bytes[i] === BACKSLASH) {
          i += 1;
        }
      }
    } else if (byte === 0x7b || byte === 0x5b) {
      depth += 1;
    } else if (byte === 0x7d || byte === 0x5d) {
      depth -= 1;
    }
  }
  return bytes;
}

// The file as a JSON object, or null when the bytes are not UTF-8, not JSON,
// or not an object.
function parseObject(bytes) {
  let value;
  try {
    const text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
    value = JSON.parse(text);
  } catch {
    return null;
  }
  if (value === null || typeof value !== "object" || Array.isArray(value)) {
    return null;
  }
  return value;
}

function isVersion(value) {
  return typeof value === "string" && value.length <= MAX_VERSION && VERSION.test(value);
}

// The index's values come from the file and are untrusted: one that is not
// what the column expects is stored as NULL, and the file is still taken.
function code(value) {
  return typeof value === "string" && value.length <= MAX_CODE ? value : null;
}

function rating(ratings, name) {
  if (ratings === null || typeof ratings !== "object" || Array.isArray(ratings)) {
    return null;
  }
  if (!Object.hasOwn(ratings, name)) {
    return null;
  }
  const value = ratings[name];
  return Number.isInteger(value) && value >= 1 && value <= 5 ? value : null;
}

// 16 random hexadecimal digits.
function newId() {
  const bytes = new Uint8Array(8);
  crypto.getRandomValues(bytes);
  let id = "";
  for (const byte of bytes) {
    id += byte.toString(16).padStart(2, "0");
  }
  return id;
}

async function feedback(request, env) {
  // The host's own rate limit for one address. The address is only the
  // limiter's key: it is not stored, logged or passed on by this program.
  const key = request.headers.get("CF-Connecting-IP") ?? "unknown";
  const { success } = await env.LIMITER.limit({ key });
  if (!success) {
    return answer(429);
  }

  const declared = request.headers.get("Content-Length");
  if (declared !== null && /^[0-9]+$/.test(declared) && Number(declared) > MAX_BODY) {
    return answer(413);
  }
  const bytes = await readBody(request, MAX_BODY);
  if (bytes === null) {
    return answer(413);
  }

  const packed = isPacked(bytes);
  const head = packed ? await unpackHead(bytes) : bytes;
  const file = head === null ? null : parseObject(packed ? withoutFiles(head) : head);
  if (file === null || file.format !== 2 || !isVersion(file.game_version)) {
    return answer(400);
  }

  // The UTC time of receipt, as 2026-12-22T10:20:30.123Z.
  const received = new Date().toISOString();
  const id = newId();
  const objectKey =
    "feedback/" +
    received.slice(0, 4) + "/" + received.slice(5, 7) + "/" + received.slice(8, 10) +
    "/" + id + ".json";

  // The body exactly as received: `fetch.py` unpacks a packed one, which it
  // knows by its first two bytes, as here.
  await env.BUCKET.put(objectKey, bytes, {
    httpMetadata: { contentType: packed ? "application/gzip" : "application/json" },
  });

  // If this insert fails the answer is 500 and the object stays in the
  // bucket without an index row; the game shows "Not sent" and the player may
  // send again, which stores a second object. `fetch.py` does not list such
  // an object; the README says how to find one.
  await env.DB.prepare(INSERT)
    .bind(
      received,
      id,
      file.game_version,
      code(file.form),
      code(file.kind),
      code(file.screen),
      ...RATINGS.map((name) => rating(file.ratings, name)),
      bytes.byteLength,
    )
    .run();

  return answer(201);
}

// ---------------------------------------------------------------------------
// Match files (SPECS.md section 22, R22.8 and R22.9).
// ---------------------------------------------------------------------------

// R22.8: a match file's body is at most 256 KiB as sent. No match comes
// near it (an eight-player round robin of forty rounds packs to under
// 8 KiB), and the limit keeps anyone from filling the storage through a
// path that checks only a file's start.
const MAX_MATCH_BODY = 256 * 1024;

// Of a packed match file only this much is kept: its start is 12 header
// bytes, a length byte, a version text of at most 32 bytes, the 16 bytes of
// the match ID and the layout's byte, 62 bytes at most.
const MATCH_HEAD_LIMIT = 1024;

// The four fixed bytes every message and match file starts with (R7.2).
const MAGIC = [0x4d, 0x47, 0x44, 0x31];
const HEADER_LENGTH = 12;
// A match file's type, and the most its payload may hold (section 13.3).
const MATCH_FILE_TYPE = 100;
const MAX_MATCH_PAYLOAD = 16 * 1024 * 1024;
const MATCH_ID_LENGTH = 16;

const INSERT_MATCH =
  "INSERT INTO matches (received, id, game_version, protocol, match_id, " +
  "layout, size) VALUES (?, ?, ?, ?, ?, ?, ?)";

// What the start of a match file says (R22.8): the protocol version of its
// header, then the payload's first three fields, `game_version`, `match_id`
// and `layout`. Null when the bytes do not start as a match file does. The
// rest of the file changes its layout from version to version and is not
// read here.
function matchStart(bytes) {
  if (bytes.length < HEADER_LENGTH + 1) {
    return null;
  }
  if (!MAGIC.every((want, n) => bytes[n] === want)) {
    return null;
  }
  if (bytes[6] !== MATCH_FILE_TYPE || bytes[7] !== 0) {
    return null;
  }
  const protocol = bytes[4] + bytes[5] * 256;
  const length = bytes[8] + bytes[9] * 256 + bytes[10] * 65536 + bytes[11] * 16777216;
  // A text's length is written as a variable-length number; one of at most
  // 32 is one byte, and a longer text is no version.
  const versionLength = bytes[HEADER_LENGTH];
  if (versionLength > MAX_VERSION) {
    return null;
  }
  const idAt = HEADER_LENGTH + 1 + versionLength;
  const end = idAt + MATCH_ID_LENGTH + 1;
  if (bytes.length < end || length > MAX_MATCH_PAYLOAD || length < end - HEADER_LENGTH) {
    return null;
  }
  let version = "";
  for (const byte of bytes.subarray(HEADER_LENGTH + 1, idAt)) {
    version += String.fromCharCode(byte);
  }
  if (!isVersion(version)) {
    return null;
  }
  let matchId = "";
  for (const byte of bytes.subarray(idAt, idAt + MATCH_ID_LENGTH)) {
    matchId += byte.toString(16).padStart(2, "0");
  }
  return { protocol, version, matchId, layout: bytes[end - 1] };
}

async function match(request, env) {
  // A limit of its own (R22.9), so that a match upload never uses up the
  // feedback's. As there, the address is only the limiter's key.
  const key = request.headers.get("CF-Connecting-IP") ?? "unknown";
  const { success } = await env.MATCH_LIMITER.limit({ key });
  if (!success) {
    return answer(429);
  }

  const declared = request.headers.get("Content-Length");
  if (declared !== null && /^[0-9]+$/.test(declared) && Number(declared) > MAX_MATCH_BODY) {
    return answer(413);
  }
  const bytes = await readBody(request, MAX_MATCH_BODY);
  if (bytes === null) {
    return answer(413);
  }

  const packed = isPacked(bytes);
  const head = packed ? await unpackHead(bytes, MATCH_HEAD_LIMIT) : bytes;
  const start = head === null ? null : matchStart(head);
  if (start === null) {
    return answer(400);
  }

  const received = new Date().toISOString();
  const id = newId();
  const objectKey =
    "match/" +
    received.slice(0, 4) + "/" + received.slice(5, 7) + "/" + received.slice(8, 10) +
    "/" + id + ".mgm";

  // The body exactly as received, as for feedback.
  await env.BUCKET.put(objectKey, bytes, {
    httpMetadata: { contentType: packed ? "application/gzip" : "application/octet-stream" },
  });

  // As for feedback: if this insert fails the answer is 500 and the object
  // stays without a row. The game does not send a match again (R22.5).
  await env.DB.prepare(INSERT_MATCH)
    .bind(
      received,
      id,
      start.version,
      start.protocol,
      start.matchId,
      start.layout,
      bytes.byteLength,
    )
    .run();

  return answer(201);
}

export default {
  async fetch(request, env) {
    try {
      const { pathname } = new URL(request.url);
      if (request.method === "POST" && pathname === "/v1/feedback") {
        return await feedback(request, env);
      }
      if (request.method === "POST" && pathname === "/v1/match") {
        return await match(request, env);
      }
      // Everything else is 404.
      return answer(404);
    } catch {
      // A failure of the storage, the index or the limiter. Nothing about
      // the request or the failure is logged.
      return answer(500);
    }
  },
};
