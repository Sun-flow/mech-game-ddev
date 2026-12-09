# Wireframe: settings

Opens from the Main menu and from the Escape menu, and shows the same client settings in both (ST1). Match settings are not here: they belong to the host in the Lobby.

```
+----------------------------------------------------------------------+
| < Back                         SETTINGS                              |
| +------------+ +---------------------------------------------------+ |
| | Display  < | | DISPLAY                                           | |
| | Controls   | | Mode            [ Windowed | Borderless | Exclus. ]| |
| | Interface  | | Monitor         [ 1: 2560 x 1440            v ]   | |
| | Network    | | Resolution      [ 1920 x 1080 @ 60          v ]   | |
| | Logging    | |   (exclusive mode only)                           | |
| |            | | Vertical sync   [ on ]                            | |
| |            | | Frame-rate cap  [ 144            ]                | |
| |            | | Interface scale [----o-----] 100%                 | |
| |            | |                                                   | |
| |            | | [ Reset this page ]                               | |
| +------------+ +---------------------------------------------------+ |
| [ Reset everything ]                                    [ Apply ]    |
+----------------------------------------------------------------------+

        +---------------- Keep these settings? ----------------+
        |  The display changed. Reverting in 10 seconds.       |
        |            [ Keep ]            [ Revert ]            |
        +------------------------------------------------------+
```

## Pages

| Page | Contents |
| --- | --- |
| Display | As drawn |
| Controls | The list of actions and their keys (read-only in the first milestone); pan speed, zoom speed, zoom anchor (cursor or centre), edge scrolling, camera easing |
| Interface | Reduced motion; team markers and patterns; health bars; damage numbers |
| Network | Display name; relay address (under "Advanced") |
| Logging | Level; "Open log folder"; network diagnostics, off by default, labelled "records network addresses in the log" |

## States

- **Unchanged:** Apply is disabled.
- **Changed:** changed rows are marked; Apply is enabled; Back asks "Discard changes?".
- **Display change applied:** the "Keep these settings?" dialog appears; no answer in 10 seconds reverts.
- **Exclusive mode not available** (Wayland): the option is not shown, with a one-line note explaining why.
- **Opened inside a match:** identical; the match keeps running underneath, and nothing here affects it (ST5).

## Controls

| Control | Keys | Leads to |
| --- | --- | --- |
| Page list | Up and Down | Switches page |
| Any setting | Tab to it; Left and Right or Space change it | Marks the row changed |
| Reset this page / Reset everything | Enter, then confirm | Default values, not yet applied |
| Apply | Enter | Saves; display changes show the keep-or-revert dialog |
| Back | Escape | Where settings was opened from ([Main menu](main-menu.md) or [Escape menu](escape-menu.md)) |
