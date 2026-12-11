---
title: treemom's answers on the feedback submission feature
topic: decision
sources:
  - treemom, context message B0.4, project chat, 2026-12-11: "write a spec for adding a "feedback submission" feature"
  - treemom, answers on an approval page, 2026-12-11 13:21 UTC: Q226 to Q231, each with a choice, one with a note
  - treemom, project thread, 2026-12-11 13:27 UTC: brief B0.5, a send-by-hand choice and feedback fields
updated: 2026-12-11
status: stable
---

# treemom's answers on the feedback submission feature

## Summary

treemom settled the six questions of the "Report a problem" form. Five she took as proposed. On where a report goes (Q226) she chose the option that also opens a prefilled issue on the public GitHub repository, against the proposal of a file sent by hand only, and noted that the game uploading reports itself is wanted later.

## Her choices

| Question | Proposed | Her choice |
| --- | --- | --- |
| Q226 Where does a submitted report go? | A file the player sends by hand | "File, plus a prefilled GitHub issue": as the proposal, and the form also opens the browser on a new public issue with the codes filled in; the tester attaches the file. The option said a GitHub account is needed and the report is public. |
| Q227 Which files go in, and who chooses? | Listed, ticked by default | as proposed |
| Q228 What does the form ask? | Coded choices and two short text boxes | as proposed |
| Q229 Where can a tester open the form? | Main menu, escape menu, Game over, and F8 | as proposed |
| Q230 After a crash, offer a report on the next start? | Yes, on the main menu | as proposed |
| Q231 What shape is the saved report? | One JSON file | as proposed |

## Her note, word for word

- On Q226: "ultimately, i think C would be nice, but this seems appropriate for now". Option C was "The game uploads it": the game sends the report to a server we run.

## Her follow-up, word for word (B0.5)

> build an option to save and send file by hand, rather than just offering GitHub issue. we should include feedback fields as well in both cases, not just crash reports and bugs and such. also on balance, feel, ui, issue, etc.

Applied as A121: after saving, the form offers "Send on GitHub" and "Send it myself" side by side; About gains Feel (`FEEL`) and General (`GEN`) beside Balance, Interface and Idea; six optional 1-to-5 ratings go with every kind; the screen is named Feedback and its buttons "Send feedback".

## What it changes

| What | Change |
| --- | --- |
| `open-questions.md`, `questions-answered.md` | Q226 to Q231 answered |
| `SPECS.md` | A119 to A121 in section 3; 10.14 and 13.10 gain the issue page (Q226); 2.4 and 7.11 say the game hands a web address to the browser and sends nothing itself; 15.2 gains the game uploading reports |
| `playtests/README.md` | The kind codes gain `FEEL` and `GEN`, which the form writes |
| `todo.md` | "Later" gains the game uploading reports (her note on Q226) |
| Q11 | Still holds for the game: it opens no connection for a report. The browser the player opens sends the issue, and only when the player submits it. |
| Brief B4.3 | A tester who files a public issue publishes their own GitHub account and words; nothing is written to the repository by us. Findings copied into `context/playtests/` are anonymized as before. |
