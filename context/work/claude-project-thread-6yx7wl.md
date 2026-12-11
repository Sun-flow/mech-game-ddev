# Apply treemom's Build screen answers (Q122 to Q152) outside the Build screen

- Branch: `claude/project-thread-6yx7wl`, stacked on `claude/project-thread-rq6hjq` (pull request 59) until that merges. PR: not opened yet.
- State: claimed. Scope from the decision note of 2026-12-11 (package 26): sim drops `TechFault::NoPackOfKind` (R8.22); session's draft buys without a centre and drops the pack at the free spot nearest the deploy zone's centre (R8.25), no `EditRefusal::TechNeedsPack`, a sale is undoable, Undo is never refused; ui and render lose the placement ghost; the Settings screen gains "Arrow keys move packs". Smallest edits in `ui/src/screens/build*` only to keep the workspace compiling; package 26's thread reworks that screen.
- Next action: tests first, then code, with a Fable writer and an Opus second reader.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: not yet.
