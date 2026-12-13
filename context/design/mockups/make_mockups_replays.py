#!/usr/bin/env python3
"""Writes the mockups of the Replays screen (SPECS.md 10.16) as SVG.

    python3 context/design/mockups/make_mockups_replays.py   # writes 10-16-*.svg
    node context/design/mockups/render_png.js 10-16-          # renders them to PNG

The main menu with its Replays button, and the Replays screen listing the
saved and recent match files with one chosen. Reuses `mocklib.py` and the
pieces of `make_mockups.py`, so the other images are unchanged.
"""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from mocklib import *  # noqa: E402,F403
import make_mockups as mm  # noqa: E402

VERSION = "Version 0.3.0"

# (group, when, mode, players, rounds, outcome, playable)
FILES = [
    ("Saved", "13 Dec 2026, 14:05", "Online duel", "2 players", "6 rounds", "Player 1 won", True),
    ("Saved", "12 Dec 2026, 21:40", "Duel against the AI", "2 players", "4 rounds", "Player 2 won", True),
    ("Saved", "11 Dec 2026, 18:12", "Online duel", "2 players", "5 rounds", None, False),
    ("Recent", "13 Dec 2026, 15:30", "Duel against the AI", "2 players", "3 rounds", "Not finished", True),
    ("Recent", "13 Dec 2026, 13:22", "Online duel", "2 players", "7 rounds", "Draw", True),
    ("Recent", "13 Dec 2026, 12:51", "Online duel", "2 players", "5 rounds", "Player 1 won", True),
]
CHOSEN = 0


def main_menu():
    S = Svg("10.2", "Main menu with the Replays button", "Default state, focus on Replays")
    x = 160
    for i, kind in enumerate(KINDS):
        neutral_unit(S, x + 14 + i * 44, 170, kind, KINDS[kind][0] * 0.8, MUTED)
    S.text(x, 270, "Mech Game Dev", 72, TEXT)
    names = ["Host match", "Join match", "Play against the AI", "Replays", "Settings", "Send feedback", "Quit"]
    for i, name in enumerate(names):
        button(S, x, 330 + i * 64, 360, 50, name, align="left", focus=name == "Replays")
    S.text(x, 806, "Display name", 13, MUTED)
    field(S, x, 818, 360, 44, mm.ME_NAME)
    S.text(W - 24, H - 24, VERSION, 13, MUTED, anchor="end")
    return "10-16-main-menu", S


def replays():
    S = Svg("10.16", "Replays", "Saved and recent match files, the newest saved one chosen, focus on the list")
    S.text(80, 92, "Replays", 22)
    S.text(80, 126, "Matches you saved stay until you delete them; the 20 newest of the others are kept.", 16, MUTED)
    x, y, w, h = 80, 160, 1760, 760
    S.panel(x, y, w, h, rx=6)
    cols = [(x + 32, "Played"), (x + 360, "Mode"), (x + 700, "Players"), (x + 900, "Rounds"), (x + 1080, "Result")]
    ry = y + 24
    group = None
    row_h = 56
    for i, (grp, when, mode, players, rounds, outcome, playable) in enumerate(FILES):
        if grp != group:
            group = grp
            if i:
                ry += 16
            S.text(x + 32, ry + 24, grp, 22)
            ry += 40
            for cx, label in cols:
                S.text(cx, ry + 16, label, 13, MUTED)
            ry += 28
        chosen = i == CHOSEN
        if chosen:
            S.rect(x + 16, ry, w - 56, row_h - 6, RAISED, stroke=TEXT, sw=2, rx=4)
            S.rect(x + 16, ry, 6, row_h - 6, TEXT)
            S.bg = RAISED
        colour = TEXT if playable else MUTED
        S.text(cols[0][0], ry + 32, when, 16, colour)
        S.text(cols[1][0], ry + 32, mode, 16, colour)
        S.text(cols[2][0], ry + 32, players, 16, colour)
        S.text(cols[3][0], ry + 32, rounds, 16, colour)
        S.text(cols[4][0], ry + 32, outcome if playable else "Made by version 0.2.0: cannot be watched", 16, colour)
        if chosen:
            focus_ring(S, x + 16, ry, w - 56, row_h - 6)
        S.bg = PANEL
        ry += row_h
    scrollbar(S, x + w - 22, y + 24, h - 48, 0.0, 0.85)
    S.bg = BG
    button(S, 80, 948, 220, 52, "Watch", "primary")
    button(S, 320, 948, 220, 52, "Open data folder")
    button(S, 1620, 948, 220, 52, "Back")
    return "10-16-replays", S


def main():
    for make in (main_menu, replays):
        name, S = make()
        with open(os.path.join(HERE, name + ".svg"), "w", encoding="utf-8") as out:
            out.write(S.render())
        print("wrote", name + ".svg")


if __name__ == "__main__":
    main()
