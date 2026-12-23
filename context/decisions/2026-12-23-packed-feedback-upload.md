---
title: Feedback files are packed before they are sent
topic: decision
sources:
  - treemom, project thread, 2026-12-23 09:15 UTC
  - treemom, note on P60.5, decision page "Feedback and upload: nine choices", 2026-12-23
updated: 2026-12-23
status: stable
---

# Feedback files are packed before they are sent

## Summary

treemom asked why a larger file cannot be sent (P60.5), was offered packing the file before it is sent, and answered "yes, build that".

## What was chosen in building it

- **What is packed.** Only what travels. The saved file stays one plain JSON object, so the GitHub button, "Send it myself" and `mech-harness feedback` work as before.
- **The limit.** 8 MiB still, now of the packed body. Real logs and reports of the final review packed to between a third and a seventh of their size, a match file to half.
- **What the service checks.** The free plan gives a request 10 ms of processor time, too little to unpack a large file. The service unpacks at most the first 64 KiB, which hold every answer of the form, and fills the index from them. A file damaged further in is stored and is found when it is fetched.
- **Plain files.** The service still takes them, so a build made before this change, and the README's `curl` checks, keep working.
- **The object's name.** It stays `ID.json`, packed or not, so the index table does not change; a packed one is known by its first two bytes and by its content type in the bucket.

## What it changes

- A248: `SPECS.md` sections 2.2, 5.1, 5.3, 10.14, 13.10 (R18.15, R18.17), 18.9 and 18.12 (AC114, AC115).
