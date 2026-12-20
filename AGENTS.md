# Agent instructions

Mech Game Dev is a deterministic auto-battler RTS in Rust for 2 players online or 1 against the AI, built from `SPECS.md` and now going to playtesters.

Read these four files in full first:

@context/README.md
@context/status.md
@context/notes.md
@context/todo.md

Rules that cannot wait:

1. **Spec before code.** `SPECS.md` says what the game is and how it behaves. A change to what the game does, or to a game number, changes `SPECS.md` first, in the same pull request and in a commit before the code; code never leads the spec. Number changes follow `context/balance/README.md`.
2. **Never commit to the default branch.** Every change goes on a branch and through a pull request that the reviewer merges. Never merge your own.
3. **Run `python3 context/check.py`** at the start of a session and before every push, and read all of its output.
4. **Claim and close work.** A branch's first commit adds its work file in `context/work/`; its closing commit deletes that file, adds an entry in `context/log/`, and updates `context/status.md` and `context/notes.md` where the work changed them.
5. **The code wins over a note on what exists.** If `context/` disagrees with the code, the tests or git history about what the project is today, follow the code, tell the reviewer and fix the note before finishing. On what to build, the brief, the decisions in `context/decisions/` and the spec hold until the reviewer changes them.
6. **No personal information of developers or players is committed.** This repository is public: no names, addresses, machine details or tester data, and feedback is anonymized before it is written down.

Where a new fact goes: the state of `main` in `context/status.md`; a gotcha, preference or hazard in `context/notes.md`; progress on a branch in its work file; a choice by the reviewer in `context/decisions/`; what testers reported in `context/playtests/`; what players will notice in a file of `patch-notes/`, which the release gathers into `PATCH_NOTES.md`. Everything else, including the session routine and which source wins, is in `context/setup.md`.
