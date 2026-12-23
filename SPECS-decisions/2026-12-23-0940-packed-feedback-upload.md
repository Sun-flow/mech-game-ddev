# Feedback files are packed before they are sent

| # | Decision | Source | Specified in |
| --- | --- | --- | --- |
| A246 | The game packs a feedback file with gzip before the upload, and the 8 MiB limit counts the packed body. The service stores the body as sent and checks the start of the file only, up to its attached files; `server/fetch.py` unpacks. The saved file stays plain. The crate is `flate2`, already in the build. | decision 2026-12-23-packed-feedback-upload.md | 2.2, 5.1, 5.3, 10.14, 13.10 (R18.15, R18.17), 18.9, 18.12 (AC114, AC115) |
