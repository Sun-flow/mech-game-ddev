# Package 60: the three feedback forms, Send, the repaired GitHub button, the upload service

- Branch: `claude/project-thread-9daq0x`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/180 (draft).
- State: built and read a second time (Opus, high): the spec moved into sections 2.2, 2.4, 5.1, 5.3, 7.11, 10.2, 10.14, 13.2, 13.10 and 14; the service in `server/` with its tests and CI job; format 2, the three forms, Send, the upload client, the issue page through `rundll32`, the harness, the root README. The second reading's four medium and its low findings are fixed, except that a sender with many addresses can pass the rate limit (accepted; a billing alert on the account is advised).
- Next action: when treemom has the Cloudflare account, deploy `server/` by its README, run its checks (the file of nearly 8 MiB among them, P60.8), set `SERVICE_ADDRESS` in `crates/game/src/upload.rs`, send once from a release build, then the closing commit (log entry, patch notes, status, this file deleted).
- Sim: no
- Numbers: none
- Tried and ruled out: `reqwest`'s feature `rustls` (adds `aws-lc-rs` and a C library to the lock file; `rustls-no-provider` with `ring` is used); `ShellExecuteW` (`unsafe`, P60.2).
- Waiting on treemom: the Cloudflare account with R2 turned on; answers to P60.1 to P60.8.
- Last verified: full gate 3,297 passed, 0 failed, 2 ignored before the fixes; after them `cargo test -p game` 369 passed, `cargo test -p ui feedback` 39, server tests 16 and 20, `check.py` passed, golden digests match; Linux, 2026-12-22. Not seen: Windows, a real HTTPS service, the screen.
