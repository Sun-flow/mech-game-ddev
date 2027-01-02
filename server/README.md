# The upload service

The small web service the game sends a feedback file to when a player presses Send on the Feedback screen (`SPECS.md` section 13.10, rules R18.15 to R18.18), and a finished match's file to when the player has turned on "Share matches" (`SPECS.md` section 22, rules R22.5 and R22.8 to R22.10).
It is a Cloudflare Worker on an account treemom owns, with a bucket of object storage (R2) for the files and a database (D1) for an index of them.
It is not part of the cargo workspace or of the game's zip: nothing here is built by `cargo`, and nothing here reaches a player's machine.
The deployed service's address is `https://mech-game-uploads.botmech.workers.dev`, which is also the game's `SERVICE_ADDRESS` in `crates/game/src/upload.rs` (R18.16); it is public.

| File | What it is |
| --- | --- |
| `src/worker.js` | The program: one plain module, no build step, nothing to install to run it |
| `wrangler.toml` | Its name, its bucket, its database and its two rate limits |
| `schema.sql` | The two index tables |
| `fetch.py` | Lists an index and downloads its files, for treemom's account only |
| `worker.test.mjs`, `test_fetch.py`, `test_address.py` | The tests |

## What it does

It answers two requests, each with a file as the body, packed with gzip as the game sends it, or plain.

`POST /v1/feedback` takes a feedback file of format 2:

| Case | Answer |
| --- | --- |
| The file is stored and indexed | 201 |
| The start of the body does not unpack, or the body is not UTF-8 JSON, not a JSON object, its `format` is not 2, or its `game_version` is not a version text such as `0.7.0` | 400 |
| The body is larger than 8 MiB (8,388,608 bytes) as sent | 413 |
| More than 5 requests in 60 seconds came from one address | 429 |
| The storage or the index failed | 500 |
| Any other method or path | 404 |

Every answer has an empty body.

A packed file can unpack to far more than 8 MiB, and the free plan gives a request 10 ms of processor time.
So the program unpacks only the start of it, at most 64 KiB, up to the key `files`, and checks and indexes that.
A file that is damaged further in is stored like any other; `fetch.py` says so when it is fetched.

`POST /v1/match` takes the copy of a finished match's file that a player shares (`SPECS.md` R22.4): the match file, with the display names of its players who share, no other person's, and no clock time.

| Case | Answer |
| --- | --- |
| The file is stored and indexed | 201 |
| The start of the body does not unpack, or does not start as a match file does | 400 |
| The body is larger than 256 KiB (262,144 bytes) as sent | 413 |
| More than 20 requests in 60 seconds came from one address | 429 |
| The storage or the index failed | 500 |

A match file is small: an eight-player round robin of forty rounds, played by the harness on 2027-01-01, was 9,034 bytes and packed to 6,300.
The limit of 256 KiB is far over any match and keeps a sender from filling the bucket through a path that checks only a file's start.

The program reads only the start of a match file, and keeps at most the first 1 KiB of what a packed one unpacks to: the 12 header bytes (the four bytes `4D 47 44 31`, the protocol version, type 100, a zero byte, and a length of at most 16 MiB), then the game version, the 16 bytes of the match ID and the layout's byte.
The rest of a match file changes its layout from version to version, so the service does not read it.
Whether a stored file is a true match is found after it is fetched, with `mech-harness verify`.
The test `r22_8_the_start_the_upload_service_reads` of `crates/protocol` fails when the game changes that start; `src/worker.js` then changes with it.

Any other method or path is answered 404.
Nothing can be read through the service: it has no request that returns a file, a list or a count.

## What it keeps, and what it does not

It keeps each file exactly as it was sent, as one object named `feedback/YYYY/MM/DD/ID.json`, or `match/YYYY/MM/DD/ID.mgm` for a match file.
A packed file has that name too: it is known by its first two bytes, `1F 8B`, and its content type in the bucket is `application/gzip`.
The date is the UTC date it arrived, and ID is 16 random hexadecimal digits.
It keeps one index row for each feedback file, in the table `feedback`: the time it arrived, the ID, `game_version`, `form`, `kind`, `screen`, the six ratings and the size in bytes, as sent.
Those index values are copied from the file; one that is not a short text, or not a whole number from 1 to 5 for a rating, is left empty.
It keeps one index row for each match file, in the table `matches`: the time it arrived, the ID, the file's game version and protocol version, its match ID as 32 hexadecimal digits, its layout's number and the size in bytes, as sent.
Several players send the same match, so a match ID can be in several rows.

It does not keep the sender's network address.
It does not keep any header of the request.
It writes no log: the program never logs, and `wrangler.toml` turns the host's logging of the Worker off.
The address of the sender is used once, as the key of the host's own rate limit, which stores nothing of ours.
A match file says nothing of who sent it, so a stored match cannot be found again by its sender, and there is no request that deletes one; treemom can delete an object and its row in the Cloudflare dashboard.

What a feedback file itself may contain is set by `SPECS.md` section 13.10, and what a shared match file holds by R22.4.

## The rate limit

The limit is 5 requests in 60 seconds for one address, enforced by the host's rate limiting binding (`[[ratelimits]]` in `wrangler.toml`).
That is what `SPECS.md` R18.17 (section 13.10) says today.
Section 18.9 first asked for 30 requests an hour, but the binding offers periods of 10 or 60 seconds only.
treemom kept 5 in 60 seconds on 2026-12-23 (P60.1).
The binding counts in each of the host's locations on its own and is not exact, so it slows a flood and is not a hard cap.

`/v1/match` has a limit of its own, 20 requests in 60 seconds for one address (`MATCH_LIMITER`; `SPECS.md` R22.9), so that the eight players of one match behind one address are all taken, and a match upload never uses up the five of `/v1/feedback`.

## Deploying it from a fresh Cloudflare account

You need Node.js 22 or newer.
Wrangler, Cloudflare's command-line tool, must be 4.36.0 or later for the rate limit; `npx wrangler` fetches the current one.
All commands are run in this folder, `server/`.
The repository's `wrangler.toml` describes the deployed service; the steps below are for a new account, whose address has its own `SUBDOMAIN`.

1. Log in. A browser window opens and asks you to allow Wrangler.

   ```
   npx wrangler login
   ```

2. Make the bucket. Object storage (R2) must be switched on for the account first, in the Cloudflare dashboard; it asks for a payment method even on the free allowance.

   ```
   npx wrangler r2 bucket create mech-game-uploads
   ```

3. Make the database.

   ```
   npx wrangler d1 create mech-game-uploads
   ```

   It prints a `database_id`.
   If it offers to add the database to the configuration file, answer no.
   The `database_id` under `[[d1_databases]]` in `wrangler.toml` is the deployed service's; on a new account, put the new id in its place.
   The id is not a secret and may be committed.

4. Make the index tables.

   ```
   npx wrangler d1 execute mech-game-uploads --remote --file schema.sql
   ```

5. Register the account's `workers.dev` subdomain, if it has none: in the Cloudflare dashboard, under Workers & Pages.
   It becomes part of the public address, so it is not a personal name.
   On an account with no subdomain the deploy of step 6 can fail with "name is unavailable".

6. Deploy the program.

   ```
   npx wrangler deploy
   ```

   Its last lines print the service's address, `https://mech-game-uploads.SUBDOMAIN.workers.dev`.
   That address, without a path, is what goes into the constant of `game` that R18.16 names (`SERVICE_ADDRESS` in `crates/game/src/upload.rs`), in a pull request; it is public.

To check the configuration without deploying anything, run `npx wrangler deploy --dry-run`.
After a change to `src/worker.js` or `wrangler.toml`, run `npx wrangler deploy` again.

## Checking it

Send one tiny valid file, with the address from step 6 in place of `SUBDOMAIN`:

```
curl -i -X POST -H "Content-Type: application/json" --data '{"format":2,"game_version":"0.0.0","form":"problem","kind":"BUG","screen":"test"}' https://mech-game-uploads.SUBDOMAIN.workers.dev/v1/feedback
```

The first line of the answer is `HTTP/2 201`.
The same command with `"format":1` answers 400, and `curl -i https://mech-game-uploads.SUBDOMAIN.workers.dev/` answers 404.
The test file is stored like any other: `fetch.py` lists it with version `0.0.0`.

Then send one valid plain file of nearly 8 MiB, which costs the service more than any packed file the game sends.
The Worker decodes and parses the whole body, which for a file of 5 to 8 MiB took about 7 to 12 ms of processor time in Node on a developer's machine, and the free plan limits a request's processor time.
Make the file in a folder outside the repository and post it:

```
python3 -c "import json; open('../big.json', 'w').write(json.dumps({'format': 2, 'game_version': '0.0.0', 'details': 'x' * 8380000}))"
curl -i -X POST -H "Content-Type: application/json" --data-binary @../big.json https://mech-game-uploads.SUBDOMAIN.workers.dev/v1/feedback
```

The file is 8,380,053 bytes, just under the limit, and the first line of the answer is `HTTP/2 201`.
If the answer is another status, or the connection breaks off, the Worker ran out of processor time.
treemom then chooses between the paid Workers plan and a lower upload limit; on 2026-12-23 she kept the free plan and 8 MiB (P60.8).
Delete `../big.json` afterwards.

### Measured at the deployment of 2026-12-22

On the free plan, with Wrangler 4.176.2, against `https://mech-game-uploads.botmech.workers.dev`:

| Check | Result |
| --- | --- |
| `POST /v1/feedback`, a tiny valid file | 201 |
| `GET /` and `GET /v1/feedback` | 404 |
| `POST /v1/feedback`, `"format":1` | 400 |
| `POST /v1/feedback`, a valid file of 8,380,053 bytes, twice | 201, 201 |
| `POST /v1/feedback`, a file of 8,400,053 bytes | 413 |
| Quick posts in a row from one address | 27 accepted, the 28th answered 429 |
| `fetch.py` on Windows | listed and downloaded every stored file |

The rate limit let 27 posts through, not 5, because the binding counts in each location on its own and is not exact ("The rate limit" above; P60.1).

`POST /v1/match` has not been measured on the deployed service: it was added on 2027-01-01 and is deployed by the merge that adds it.
Its check after a deploy is `curl -i -X POST --data 'x' https://mech-game-uploads.SUBDOMAIN.workers.dev/v1/match`, which answers 400 and stores nothing; before that deploy the answer is 404.

These checks use `curl`, so they do not check how the game verifies the service's certificate.
The repository's tests post over plain HTTP to the test's own machine, so the first real Send from a release build is the check of the certificate path, and nothing else is.

## Deploying on a merge

The workflow `.github/workflows/deploy-server.yml` keeps the service the same as `server/` on `main`.
It runs on a push to `main` that changes `server/`, `crates/game/src/upload.rs` or the workflow itself, and can be started by hand in the Actions tab.
It runs the tests of this folder, makes each index table that is missing, deploys the Worker with Wrangler 4.176.2, and then posts a file of format 1 to the game's `SERVICE_ADDRESS`, and one byte that is no match file to its `/v1/match`: each answer must be 400, which only this service gives and which stores nothing.

It needs two repository secrets, which only treemom can add (Settings > Secrets and variables > Actions):

| Secret | What it is |
| --- | --- |
| `CLOUDFLARE_API_TOKEN` | A Cloudflare API token allowed to edit the account's Workers scripts, D1 and R2 |
| `CLOUDFLARE_ACCOUNT_ID` | The account's id |

Without them the deploy step only warns, and the run still checks that the game's address answers, and warns when `/v1/match` does not; the deploy is then by hand, with steps 4 and 6.

Renaming the service:

- The Worker's name is `name` in `wrangler.toml`, and it is part of the address.
  A pull request that changes it changes `SERVICE_ADDRESS` too, or `test_address.py` fails in CI.
  The merge deploys the Worker under the new name; the Worker of the old name stays until it is deleted in the dashboard.
- The account's `workers.dev` subdomain is renamed by hand in the dashboard, under Workers & Pages, and never by the workflow.
  `SERVICE_ADDRESS` changes in a pull request at the same time, and the workflow's check is red until both are done.
- Builds already given to players keep the address they were built with, so the address changes only together with a release.

## Fetching the files

`fetch.py` needs Python 3 and the login of step 1; it holds no token and runs Wrangler for each step.
From the repository's root:

```
python3 server/fetch.py --since 2026-12-01 --out ../mech-game-uploads
```

It prints one line for each file received on or after that UTC date, then writes each file to the folder as `ID.json`, unpacked.
It refuses, with a line that names the row, a file that does not unpack or unpacks to more than 256 MiB.
A file that is already in the folder is not fetched again, so the same command can be run every day.
The folder is outside the repository, here beside it, because a tester's file is never committed: keep it that way.
Read a file with the harness:

```
cargo run -p harness -- feedback ../mech-game-uploads/ID.json ../mech-game-uploads/ID
```

With `--matches` it fetches the match files players shared instead:

```
python3 server/fetch.py --matches --since 2027-01-01 --out ../mech-game-matches
```

It prints each row with its game version, protocol version, match ID and layout, and writes each file as `ID.mgm`, unpacked, refusing one that unpacks to more than a match file can hold (12 bytes and 16 MiB).
A fetched file holds the display name of the player who sent it, so it is a tester's data: keep the folder outside the repository, as the command above does, and never commit a file from it.
Several rows can hold the same match, one from each player who shared it, and anyone can post to a public address, so a fetched file is trusted only once it replays to the digests it holds:

```
cargo run -p harness -- verify ../mech-game-matches/ID.mgm
```

`verify` reads a file of the game version it was built from; the row's version says which that is.

If an upload was answered 500 because the index failed, its object is in the bucket without an index row and `fetch.py` does not list it.
Such an object can be seen and downloaded in the Cloudflare dashboard, under the bucket `mech-game-uploads`; a packed one is opened with `gzip -dc FILE`.

## Tests

Nothing needs installing: the tests use Node's built-in test runner and Python's standard library, with stand-ins for the bucket, the database and the rate limit.
From the repository's root:

```
node --test server/worker.test.mjs
python3 -m unittest discover -s server -p "test_*.py"
```

`test_address.py` fails when the game's `SERVICE_ADDRESS` is neither empty nor `https://NAME.SUBDOMAIN.workers.dev`, NAME being `name` of `wrangler.toml`.
CI runs both commands in its job `server`.

## Removing it

`npx wrangler delete` removes the Worker; the bucket and the database, with every file, stay until they are deleted in the dashboard.
