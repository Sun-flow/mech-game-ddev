# Package 60: three feedback forms, Send to the game's own service, the repaired GitHub button, the upload service

- Date and who: 2026-12-22, an agent session for treemom; each part written by an agent at medium effort and read by a second, lower-tier model
- PR and branch: [pull request 180](https://github.com/Sun-flow/mech-game-ddev/pull/180), `claude/project-thread-9daq0x`
- Input: `SPECS.md` section 18.9 and row 60 of section 18.13 (A200, from treemom's answers to Q432 to Q435); her word to build packages 54 to 61, project thread, 2026-12-22; her message of 2026-12-22 that a change of the server's name in the code must reach Cloudflare at once (P60.9).
- Changed:
  - `SPECS.md`, in commits before the code: section 18.9 moved into 2.2 (`reqwest`, `rustls`), 2.4, 5.1, 5.3, 7.11 (R18.19), 10.2, 10.14 (rewritten), 13.2 (`feedback_sent`), 13.10 (rewritten: format 2, R18.15 to R18.18, R18.25), 14 and 15.2; the service's address in R18.16.
  - `server/` (new, outside the cargo workspace): the Worker, `wrangler.toml`, `schema.sql`, `fetch.py`, their tests, `test_address.py`, a README with the steps to deploy and what was measured.
  - `.github/workflows/`: a `server` job in `ci.yml`; `deploy-server.yml`, which deploys on a merge that changes `server/` or the address and checks that the address answers.
  - `protocol`, `gamelog`: the feedback file's format 2, format 1 still read; the event `feedback_sent`.
  - `game`: `upload.rs`, the HTTPS client and `SERVICE_ADDRESS`; the worker thread's save-then-send and "Try again"; the issue page through `rundll32` on Windows, the address held to 2,000 characters; a test build starts with no service and cannot post beyond its own machine.
  - `ui`: the Feedback screen's three forms and every state of section 10.14.
  - `harness`: `mech-harness feedback` prints and writes the new fields; `tests/workspace.rs` lists the two crates.
  - Root `README.md`: "Report a problem or give feedback" rewritten for Send. `context/playtests/README.md`: the code `EXP`. `context/definition-of-done.md`: LG5 and LG7. `context/status.md`: the Feedback row.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-0610-package-60-feedback-forms-and-upload.md): the three forms, Send, "Report a problem" without ratings, "Send on GitHub" repaired; two known issues (a proxy, a file over 8 MB).
- Compatibility: `events` (a new event, `feedback_sent`). The feedback file is format 2; `mech-harness feedback` reads both.
- Verified:

  | Check | Result |
  | --- | --- |
  | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` | clean |
  | `cargo test --workspace`, Linux, after merging `main` | 3,399 passed, 0 failed, 2 ignored |
  | `node --test server/worker.test.mjs` | 16 passed |
  | `python3 -m unittest discover -s server -p "test_*.py"` | 23 passed |
  | `python3 context/golden_digests.py` | the digests match the base's |
  | `python3 context/check.py` | passed |
  | CI on Windows and Ubuntu, before the address was set | passed |
  | The service at deployment: tiny file, GET, format 1, 8,380,053 bytes twice, 8,400,053 bytes | 201, 404, 400, 201 and 201, 413 |
  | Quick posts in a row before the first 429 | 27 |
  | `fetch.py` on Windows | listed and wrote every stored file |
  | Send from a Windows release build, by treemom | sent: yes; the file arrived, form `experience`; no name, path or address in it |
  | "Send on GitHub" on Windows, by treemom (AC118) | browser opened: yes; page filled in: yes |
  | A second reading (Opus, high) | no high finding; its medium and low findings fixed |

  Not seen: the look of the three forms (treemom did not say), a Send behind a proxy, a slow name lookup, closing the game during "Sending...", the deploy workflow with its secrets.
- Open:
  - P60.1 to P60.9 in `context/open-questions/P60.md` wait for treemom; each default is what was built.
  - The deploy workflow only checks until treemom adds the secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
  - The rate limit let 27 quick posts through before refusing (P60.1), and nothing caps the account's storage: a billing alert on the account is advised.
  - The service holds 31 test files from the deployment's checks.
  - Changing the account's subdomain or the Worker's name breaks Send in every build already given out; change them only with a release.
