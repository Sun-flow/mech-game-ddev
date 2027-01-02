# Feedback on dragging units

| Field | Value |
| --- | --- |
| Build version | 0.7.0 (read from the recording's screen: the Sell button over the field came with it) |
| Commit | `ae490574` |
| Platforms | Windows |
| Mode | not said; the recording shows Build 1 |
| Players | tester-1 |
| Evidence | a screen recording of five drops, not committed |

| ID | Kind | Area | Severity | What was seen | Status | Follow-up |
| --- | --- | --- | --- | --- | --- | --- |
| F1 | BUG | Build screen | sev4 | A pack let go after a drag is drawn at its old place for one frame (1/60 s in the recording, five drops of five), then where it was dropped | open | The pull request of branch `claude/project-thread-7lujy8`; in 0.6.1 too |
