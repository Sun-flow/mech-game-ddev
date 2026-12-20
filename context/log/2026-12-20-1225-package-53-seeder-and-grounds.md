# Package 53: the Seeder, its canisters and the grounds

- Date and who: 2026-12-20, Claude (a Fable 5.2 agent at medium effort wrote it; an Opus 5.5 agent at high effort read the diff), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/156, `claude/project-thread-k76unc`
- Input: `SPECS.md` 17.13, package 53 (17.9: R17.17 to R17.21, AC97, AC98; A159); treemom's word of 2026-12-19 to build every package with Fable at medium effort.
- Changed: `SPECS.md` first, in its own commits: 17.9 moved into sections 6.4 to 6.6, 7.2, 8.1, 8.3 to 8.7, 8.10, 8.11, 8.14, 8.15, 8.33, 10.4 to 10.6, 10.15, 12.1 to 12.4, 12.9 and 12.13, and AC10 counts fifteen packs. Then:
  - `sim`: the kind Seeder (14), the projectile kind canister, techs 35 to 39 with the levels of Wide Canisters and Lingering Ground; `ground/` (the launch and its random pick, standing on a ground); the state's `grounds` and the unit fields `fire_ticks`, `frost_ticks` and `frozen_ticks`, all in the digest; a frozen unit in movement, interception and attacks.
  - `render`: the semicircle, the canister in flight, the ground with its fire and frost signs, the frozen ring.
  - `ui`: the Seeder's names and texts, its five techs, the unit card's status line, a dash for its damage.
  - `ai`, `harness`, `session`, `protocol` and `gamelog` tests: fifteen kinds, 39 techs.
  - After main came in with the readings treemom changed (pull request 154): the Seeder's DPS is a dash as its damage is, its projectile speed row shows 250, and a frozen unit shows its health bar with Impaired.
- Player-facing: 9 rows in `patch-notes/2026-12-20-1225-package-53-seeder-and-grounds.md` (Units, Techs, Screens)
- Compatibility: `sim`, `report` (the battle state's new fields). The protocol's number stays 4, raised once for this release by package 48; a build without the Seeder cannot read kind 14 or techs 35 to 39.
- Verified: the gate (`SPECS.md` 13.8), Linux: fmt and clippy pass; 3,054 passed, 0 failed, 2 ignored, run crate by crate after the last merge of main. `python3 context/check.py` passes. Seen on a virtual screen with software graphics: the Seeders in the shop with their stat block, the info box with a dash for damage and DPS and the eight tech tiles, a ground lying in a battle. Not run: Windows; the bench; `golden_digests.py` (the digests change, as declared, and the golden scenario of eight players fields other armies, as its kinds now wrap at fifteen); the canister in flight, the fire and frost signs, the frozen ring and the unit card's status line on screen.
- Open: the readings below wait on treemom. Left for package 52: the harness's Seeder line and its reference army, the measurement of every first number, `third-1`. The game's version is still 0.5.0; the release raises it.

## Readings

Those made in moving 17.9 are listed in its note in `SPECS.md`; the ones a player could notice:

| Where | Reading |
| --- | --- |
| 8.6 | A ground acts on every team, its owner's too; own-team fire gives no experience and counts as no kill. |
| 8.5 | The unit a canister is fired at is picked from the enemies in range when the attackers are listed, so one that died earlier in the same tick can still be picked. |
| 8.4 | A frozen unit stands still, also with Unstoppable, and still chooses targets. |
| 10.5, 10.15 | The Seeder's DPS is a dash, as its damage is; the Draft/ban detail line still reads "Damage 0", which 10.4 does not change. |
| 12.9 | With Impaired a frozen unit shows its health bar, as a poisoned or burning one does (A169). |

## Second reading

Nothing that had to be fixed: numbers, the order inside a tick, the last tick of a ground, the digest, the limits of fifteen kinds and the tests of AC97 and AC98 match the spec.
Noted and left: grounds and canisters take their colour from the Seeder's owner, not its team, which is the same thing until team modes exist; the status line's separator is written in the code, as the Game over screen's is.
