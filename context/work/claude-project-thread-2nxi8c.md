# The tick's repeated work after the fields are filled only when read

- Branch: `claude/project-thread-2nxi8c`. PR: not opened yet; it stays unmerged until v0.7.0 is tagged.
- State: three changes that leave every result the same are written and measured.
- Next action: commit them, close, open the pull request.
- Sim: no
- Numbers: none
- Tried and ruled out: a grid cell of 100 (PR 219's log entry): slower in a crowd.
- Waiting on treemom: nothing.
- Last verified: `cargo test -p sim --lib`, 1,276 passed, 2026-12-27
