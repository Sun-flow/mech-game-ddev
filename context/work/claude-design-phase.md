# Design phase: the design index, reference note, spikes, design notes and wireframes (kickoff Phase 3, Gate 2)

- Branch: `claude/design-phase`, cut from `claude/project-thread-41bpda` (the Gate 1 branch, PR 1). PR: opened at Gate 2 (see the log entry that closes this file).
- State: reference note, four spikes (Linux and Windows), balance parity note, design index, 18 design notes and 10 wireframes are written, on the proposed defaults in `open-questions.md`. Three questions were added (Q25 to Q27).
- Next action: open the Gate 2 pull request; then revise notes as Mae answers, and record each choice in `decisions/` and in the note's Decision section.
- Tried and ruled out: reading camera, lobby or settings behaviour from the Mechabellum install folder (not there); public sources for its camera controls (two searches, nothing usable); verifying Rust documentation quotes from the cloud machine (the docs site is blocked there; quotes came through the fetch tool).
- Not measured, stated in the notes: rendering speed (no graphics device in the cloud container), connecting two real home networks, a whole simulation tick.
- Waiting on Mae: Gate 1 answers (Q1 to Q24) and legacy decisions; they change defaults used here. Gate 2 needs her own choice on every design-index row and legacy row.
- Last verified: `python3 context/check.py` exit 0 on this branch, 2026-12-09 UTC.
