# Deliverable 3: the overhauled prototype (first milestone)

The checklist for brief B6.3 and B7.
It starts only after `SPECS.md` is on `main`.
Build order follows B10.7: shared foundation, then feature areas, then cross-cutting passes, then the final review.
The section list is refined from `SPECS.md` once it exists; the IDs below are the ones each stage must satisfy.
IDs refer to [the definition of done](../definition-of-done.md).

Every stage: tests first, from the spec (CQ2, CQ3, CQ4, CQ5, CQ6); the spec leads (P11); each pull request names its spec sections and IDs (P12); the test command passes (CQ1); the code rules hold (CQ7, CQ8, CQ9, CQ10, CQ12, CQ13, CQ14, CQ15, CQ16, CQ17); no personal information or reference-game material is committed (HR5, HR6, HR8).

## 1. Shared foundation

- [x] Project layout in Rust with the simulation as a separate, headless module (TC1, TC8, DV6)
- [x] Simulation core: tick, number representation, ordering, randomness, entity IDs, state digest (HR1, HR2, HR9, HR10, TC9, TC10)
- [x] Determinism harness and the two-client test rig without a real network (DV1, DV2)
- [x] Structured logging (LG1, LG2, LG4, HR7)
- [x] Benchmarks for each performance budget (DV3, TC7)

## 2. Feature areas

- [x] Units and combat: the 13 kinds, movement, pathfinding, collision, targeting, projectiles, sized for 1000s of entities (UN1, UN2, UN9, HR4)
- [x] The other sections of the original game that treemom decided join the milestone (UN3, UN4-UN8, UN10-UN20), each legacy row covered by a test before old code is removed (P16)
- [x] Networking: hosting, joining, state sync, result confirmation, disconnects, protocol version and chat (NE1, NE2, NE3, NE4, NE5, NE6, NE7, HR3, LG3, TC4)
- [x] Camera (CA1, CA2, CA3, CA4, CA5)
- [x] Settings and display modes and the input table with rebinding (ST1, ST2, ST3, ST4, ST5, ST6)
- [x] Screens and simple visuals (TC5, UI1-UI11)
- [x] Replay and debug tools (DV4, DV5)

## 3. Cross-cutting passes

- [ ] Display modes and interface scale on every screen (W10)
- [x] Accessibility: keyboard, focus, contrast, not by colour alone, reduced motion, Escape, labels, automated check (W1, W2, W3, W4, W5, W6, W7, W8)
- [x] Look files: `look/palette.toml` and `look/rules.md`; the colour tables of `render` and `ui` are tested against the palette file (VZ5)
- [x] Windows and Linux builds (TC6)
- [x] Root `README.md` rewritten, `balance/` removed, the `condense-repo` skill still present (P17, P18, S11)

## 3b. After the first milestone, for playtesters

- [x] Feedback form and feedback file, `SPECS.md` 10.14 and 13.10 (LG5, LG6)
- [x] Units guide and the shop's stat block, `SPECS.md` 10.5 and 10.15 (UI12)
- [x] Range circles for selected and hovered units, `SPECS.md` 10.5 and 10.6 (UI13)
- [x] The Replays screen on the main menu, `SPECS.md` 10.16 and 13.3 (UI14)
- [x] Host match settings in the lobby: build timer, last player timer, life points, points, bans, gold, packs, longest battle, remembered per mode, `SPECS.md` 4.4 and 10.3 (UI15)
- [x] The display name changed in the lobby, `SPECS.md` 7.3 and 10.3 (UI20)
- [ ] The second playtest's unit changes and new rules: the changed numbers, the Sniper's instant shot, the Ranger's pass-through shot, Poison and Burn, `SPECS.md` 17.1 to 17.3 and 17.8 (UN24, UN25)
- [ ] The Echo, `SPECS.md` 17.4 (UN21)
- [ ] The ground-effect kind and ground effects, `SPECS.md` 17.9 (UN26)
- [ ] The AI's difficulty levels, `SPECS.md` section 19 (UN27)
- [ ] Reinforcement cards, `SPECS.md` section 20 (UN31 to UN36, UI27, UI28)
- [ ] New techs, `SPECS.md` sections 21.1 to 21.6 (UN37, UI29), and the Summoner, sections 21.7 to 21.12 (UN38 to UN40, UI30)
- [x] Match uploads with the player's consent, `SPECS.md` section 22 (LG8, UI31)
- [ ] The sandbox's first version, `SPECS.md` section 23 (UI32, UI33)
- [ ] Levels and experience, tech levels and starting gold, `SPECS.md` 17.5 to 17.7 (UN22, UN23)
- [ ] The info box and the targets shown before battle, `SPECS.md` 17.10, and the Health bars setting, `SPECS.md` 12.11 (UI16, UI17, UI18)
- [ ] A pack's level in its label and as its units' outline in battle, and the level-up arrow, `SPECS.md` 10.5, 10.6 and 12.9 (UI19)
- [ ] The third playtest's unit changes: the Echo as one unit, the Sentinel's Chaff Bay, selling a tech or a level in its build phase, `SPECS.md` 18.2 to 18.4 (UN28, UN29, UN30)
- [ ] The third playtest's Build screen: everything shown after Lock in, tech marks over level marks, stat cards, the timer alert, `SPECS.md` 18.1 and 18.5 to 18.7 (UI21, UI22, UI23, UI24)
- [ ] Spending and the measure switch in the statistics, `SPECS.md` 18.8 (UI25)
- [ ] The two feedback forms and Send, `SPECS.md` 18.9 (LG7)
- [x] The tutorial, `SPECS.md` 10.17, from 18.10 (UI26)

## 4. Final review

- [ ] Run [final-review.md](final-review.md) (W9); stop at the first milestone (P13)
