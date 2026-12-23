---
title: Feedback and upload, nine choices
topic: decision
sources:
  - treemom, decision page "Feedback and upload: nine choices", 2026-12-23 08:15 to 08:20 UTC
updated: 2026-12-23
status: stable
---

# Feedback and upload, nine choices

## Summary

treemom answered P60.1 to P60.9: eight as built, and P60.2 changed to the browser-opening crate.

## Answers

| # | Choice | Her note |
| --- | --- | --- |
| P60.1 | As proposed: Cloudflare's own limiter, 5 requests in 60 seconds for one address, approximate | |
| P60.2 | Changed: the `webbrowser` crate opens the issue page, not `rundll32` | "is this safer for more systems?" |
| P60.3 | As proposed: `reqwest` and `rustls`, no proxy support | "let me know if you think proxy support is important" |
| P60.4 | As proposed: ticks follow the form shown until the player changes one | |
| P60.5 | As proposed: Send stands beside the other buttons after "too large" | "why cant a larger file be uploaded? is this possible even?" |
| P60.6 | As proposed: the small formats | |
| P60.7 | As proposed: the system's own lookups are accepted and named in the spec | |
| P60.8 | As proposed: the free plan and 8 MiB | |
| P60.9 | As proposed: the address test and the deploy on a merge | |

## Answers to her notes

- **P60.2.** On Linux, yes: the crate tries several openers where the game tried `xdg-open` alone; it does not try `xdg-open` itself, so the game keeps that as the last resort. On Windows it is about equal: it starts the default browser itself, where `rundll32` asked the shell to. It also refuses anything that is not a web address.
- **P60.3.** Not important now: a player behind a required proxy can still send on GitHub or by hand. It is worth adding if a tester reports it.
- **P60.5.** It is possible. The 8 MiB is our own limit; Cloudflare's free plan takes a request of up to 100 MB. What holds it down is the 10 ms of processor time the free plan gives a request, as the service reads the whole file to check it. Compressing the file before sending would fit far larger logs in the same limit. She then asked for it ([decision note](2026-12-23-packed-feedback-upload.md)).

## What it changes

- A244: `SPECS.md` sections 2.2, 5.1 and 13.10 (R18.25).
- P60.1 to P60.9 are answered in [questions-answered/](../questions-answered/README.md).
