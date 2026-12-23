# Package 72: measure the reinforcement cards

- Branch: `claude/project-thread-phlwir`. PR: not opened yet.
- State: a card's worth in gold is the margin it adds over the same random armies, divided by what 100 gold more of packs adds; armies are those the gold of rounds 3, 5 and 7 buys. Cards that act outside a battle are played by the Hard AI against itself, one side taking the card and the other skipping.
- Next action: finish the round 5 and 7 armies and the matches, then put the numbers that miss to treemom. The target is the worth column of the approved proposal: 75 to 125 gold for a free card, then two and a half times the cost.
- Sim: no
- Numbers: none
- Tried and ruled out: win shares of the Hard AI against itself as a scale of gold: 100 gold more in round 3 already wins 79%, so they only say whether a card beats the skip
- Waiting on treemom: nothing yet
- Last verified: `python3 context/check.py`, passed, 2026-12-23
