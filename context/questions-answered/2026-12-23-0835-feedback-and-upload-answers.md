# The answers to package 60's questions; "Send on GitHub" opens through the `webbrowser` crate

| # | Question | Answer | Decision note |
| --- | --- | --- | --- |
| P60.1 | What limits uploads from one address, since Cloudflare counts over 10 or 60 seconds only? | 5 requests in 60 seconds, by its own approximate limiter. | [note](../decisions/2026-12-23-feedback-and-upload.md) |
| P60.2 | How does the game open the issue page, without `unsafe`? | Through the crate `webbrowser` (A244). | [note](../decisions/2026-12-23-feedback-and-upload.md) |
| P60.3 | Which crates make the upload's HTTPS client? | `reqwest` and `rustls`, no proxy support. | [note](../decisions/2026-12-23-feedback-and-upload.md) |
| P60.4 | Which Attach ticks show after a change of form? | Those the form starts with, until the player changes one. | [note](../decisions/2026-12-23-feedback-and-upload.md) |
| P60.5 | Which buttons stand after "too large to send", and with no service address? | Send beside the other three; with no address, Save in place of Send. | [note](../decisions/2026-12-23-feedback-and-upload.md) |
| P60.6 | The event's fields, the issue's body and the harness's output? | As built. | [note](../decisions/2026-12-23-feedback-and-upload.md) |
| P60.7 | Are the system's own name lookup and certificate check during a Send accepted? | Yes, and the spec names them. | [note](../decisions/2026-12-23-feedback-and-upload.md) |
| P60.8 | Do files near 8 MiB fit the free plan? | Yes, measured; plan and limit stay. | [note](../decisions/2026-12-23-feedback-and-upload.md) |
| P60.9 | Does a changed server name reach Cloudflare as she meant? | Yes: the address test and the deploy on a merge. | [note](../decisions/2026-12-23-feedback-and-upload.md) |
