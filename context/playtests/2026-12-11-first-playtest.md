# The first playtest, as reported by treemom

| Field | Value |
| --- | --- |
| Build version | 0.2.0 |
| Commit | not stated |
| Platforms | not stated |
| Mode | not stated |
| Players | not stated; reported by treemom (brief B0.6) |
| Evidence | none |

| ID | Kind | Area | Severity | What was seen | Status | Follow-up |
| --- | --- | --- | --- | --- | --- | --- |
| F1 | `UX` | Build (10.5), Main menu (10.2), Escape menu (10.10) | `sev3` | There is no way to see a unit's stats before buying it; testers want a short unit guide behind one icon and a stat block beside the pointer in the shop. | `open` | Q232 to Q235, answered ([decision](../decisions/2026-12-12-units-guide.md)); built on branch `claude/project-thread-jvor9f` |
| F2 | `FEEL` | Camera (10.12) | `sev4` | Holding the right button on the map should move the camera as holding the middle button does. | `open` | none |
| F3 | `FEEL` | Build (10.5) | `sev3` | The old build's "grabbed" state is missing: clicking an already selected pack, double-clicking one, or selecting with the box should make the packs follow the pointer until the next click, without holding the button. | `open` | none |
| F4 | `UX` | Battle (10.6) | `sev3` | Scrolling the unit list at the right of the Battle screen also zooms the camera; the wheel should act on what is under the pointer. | `open` | none |
| F5 | `IDEA` | Build (10.5) | `sev4` | Against the AI the build phase should have no time limit, so a new player can explore the units. | `open` | none |
| F6 | `BAL` | `sim` (8.5) | `sev3` | Armour can bring a hit's damage to 0; a hit should always remove at least 1 HP, as armour 30 against damage 20 removing 1. | `open` | none |
