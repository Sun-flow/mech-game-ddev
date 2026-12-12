# A hit removes at least 1 HP after armour

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.4 | Least damage of a hit after armour | constant | none (0: armour could stop a hit) | 1 |

- Reason: units whose damage was at or below an enemy's armour did nothing to it (a Chaff, a Skirmisher or a Shield against a Sentinel; Chaff and Skirmishers against Dragoons and Shields), so an out-armoured unit could survive them forever, and a hit that removed nothing looked like a miss. treemom: "to ensure that units could not infinitely survive vs opponents they out-armor, and also to give players more clarity about whether their attacks are hitting or missing".
- Evidence: treemom's playtest feedback, brief B0.6. The both-out scenario of `crates/harness/tests/verify_command.rs` shows the size of the effect: 36 Skirmishers now wear down a pack of two Sentinels within one round, so the scenario's last round needs a second pack to still time out.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes: every scenario where a hit met armour above its damage (20 scenarios, 759 lines) |
| Versions raised | none |
| Ships in version | unreleased |
| Patch-notes row added | yes |
| Decision note | [2026-12-11-playtest-rule-changes.md](../decisions/2026-12-11-playtest-rule-changes.md) |
