# Package 61: the tutorial

| # | Question | Answer | Decision note |
| --- | --- | --- | --- |
| P61.11 | The tutorial's step "Click the pack" (step 6 of the fourteen) ends when "a pack is selected for 3 seconds", and the pack just bought is selected. Must the player click? | The pack just bought does not count: the selection is cleared by itself when the step after the purchases comes up, step 4 of the fourteen. A pack the player selects after that counts for a later step, by a click or by a drag. | [note](../decisions/2026-12-22-tutorial-deselects.md) |
| P61.16 | A checklist step ended in the frame its last row was ticked, so that tick was never seen. Hold the panel a moment? | The step does not end by itself: when every required row is ticked, the panel offers "Next". | [note](../decisions/2026-12-22-tutorial-deselects.md) |
| P61.18 | Packs turned about their own centres, so packs side by side, three Chaff as bought, could not turn together. Turn a group as one body? | Yes: "turn the group as a block" (A230). | [note](../decisions/2026-12-22-tutorial-deselects.md) |
