# Interface: the keys a focused control takes

- Branch: `claude/project-thread-996qjh`. PR: not opened yet.
- State: starting. Adds `UiOutput::keys_taken` (the Space and arrow keys a focused control uses this frame, so `game` neither fires their actions nor pans by them; section 12.10, Q153 and Q156), filled by the base; fixes the stale `arena_view` doc (A107: the pack panel floats).
- Next action: tests first in `crates/ui/src/base/router/tests.rs`, then the base.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: nothing yet.
