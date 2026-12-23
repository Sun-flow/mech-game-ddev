# Feedback files are packed before they are sent

- Date and who: 2026-12-23, an agent session for treemom; read by a second, lower-tier model
- PR and branch: [pull request 206](https://github.com/Sun-flow/mech-game-ddev/pull/206), `claude/project-thread-9daq0x`
- Input: treemom, project thread, 2026-12-23: "yes, build that", to packing a file before it is sent so that larger logs fit ([decision note](../decisions/2026-12-23-packed-feedback-upload.md)).
- Changed:
  - `SPECS.md` 2.2, 5.1, 5.3, 10.14, 13.10 (R18.15, R18.17), 18.9, AC114 and AC115 (A246), in a commit before the code.
  - `game`: `upload.rs` packs the file with gzip (`flate2`, already in the build) and counts the 8 MiB on the packed body; the lock file gained one line and no crate.
  - `server/`: the Worker takes packed and plain bodies, stores them as sent, and unpacks at most the first 64 KiB of a packed one to check and index it; `fetch.py` unpacks, up to 256 MiB.
- Player-facing: [patch notes](../../patch-notes/2026-12-23-0940-packed-feedback-upload.md): more logs fit in a Send; the limitation row of package 60's patch notes is reworded.
- Compatibility: none. The new service takes the plain files of older builds; a new build's Send needs the new service, which the merge deploys.
- Verified:
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test -p game` 381 passed, 2 failed on the old content type; after the fix those and the other upload tests passed, 16 of 16; `-p harness --test workspace` 6 passed.
  - `node --test server/worker.test.mjs` 20 passed; `python3 -m unittest discover -s server -p "test_*.py"` 27 passed.
  - In Cloudflare's local runtime (workerd, compatibility date 2026-05-01): the game's own client sent a small file and one of 10 MiB, both 201. A packed file of about 40 MiB cost the runtime less processor time than the plain file of 7.9 MiB that the live service takes; small files that unpack to 100 MiB cost 12 to 17 ms.
  - The logs and reports of the final review packed to between a third and a seventh of their size.
- Open: a packed Send to the live service has not been seen; one Send after the merge shows it.
