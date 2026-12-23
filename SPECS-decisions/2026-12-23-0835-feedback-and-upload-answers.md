# The answers to package 60's questions; "Send on GitHub" opens through the `webbrowser` crate

| # | Decision | Source | Specified in |
| --- | --- | --- | --- |
| A244 | "Send on GitHub" opens the issue page through the crate `webbrowser`, already in the build through the interface library, in place of `rundll32`; on Linux `xdg-open` stays as the last resort. The other choices of package 60 stand as built. | decision 2026-12-23-feedback-and-upload.md | 2.2, 5.1, 13.10 (R18.25) |
