#!/usr/bin/env python3
"""Writes the mockups of the second milestone's screens (SPECS.md 16.8) as SVG.

    python3 context/design/mockups/make_mockups_16.py       # writes 16-*.svg and contrast-16.md
    node context/design/mockups/render_png.js 16-           # renders those SVGs to PNG

Package 42. The screens of section 10 that change for more than two players:
the lobby, the standings, Build, Battle, Round result and Game over, for the
free-for-all and the round robin. Where a look could reasonably go two ways,
a second image (suffix -b) shows the other way, for treemom to choose.

It reuses the drawing helpers of `mocklib.py` and the pieces of
`make_mockups.py`, so the first milestone's images are unchanged.
"""

import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from mocklib import *  # noqa: E402,F403
import make_mockups as mm  # noqa: E402
from make_mockups import tag, label_value, chat_closed, TIER_STRIPE  # noqa: E402

# Every person and AI of these images: (slot, team entry, name). Slot 0 is the local player.
FFA = [(0, 1, "Kestrel"), (1, 2, "Halcyon"), (2, 3, "Marlin"), (3, 4, "Anvil")]
RR = [(0, 1, "Kestrel"), (1, 2, "Halcyon"), (2, 3, "Marlin"), (3, 4, "Juniper"), (4, 5, "Osprey"), (5, 6, "Talon"), (6, 7, "Anvil"), (7, 8, "Bastion")]
NAME = {t: n for _s, t, n in RR}
FFA_NAME = {t: n for _s, t, n in FFA}
ME = 1

# ------------------------------------------------------------------ data of the round shown

# Free-for-all, round 5: points before the round and gained in it (R16.3).
FFA_POINTS = {1: (1240, 610), 2: (1580, 0), 3: (980, 930), 4: (1460, 420)}
# Round robin, round 5: LP and the pairs of R16.4. Juniper went out in round 4 (0 LP), so seven
# players are left and one fights a copy.
RR_LP = {1: 2602, 2: 2868, 3: 1940, 4: 0, 5: 3410, 6: 2210, 7: 1325, 8: 2775}
RR_BOARDS = [(1, 5, 8, False), (2, 1, 2, False), (3, 3, 6, False), (4, 7, 5, True)]  # board, seat 0, seat 1, seat 1 is a copy
OUT = {4: "0 LP in round 4"}


def rr_lp(team, after=False):
    """LP before round 5, or after it (R16.8: applied all at once when the round is verified)."""
    lp = RR_LP[team]
    if after:
        for _b, (kind, _w, loser, loss) in RR_RESULTS.items():
            if loser == team:
                lp -= loss
    return lp


def board_of(team):
    for b, a, c, copy in RR_BOARDS:
        if team == a:
            return b, c, copy
        if team == c and not copy:
            return b, a, False
    return None


# ------------------------------------------------------------------ shared pieces


def fold_chevron(S, x, y, open_=True, colour=TEXT):
    if open_:
        S.path(f"M{f(x)} {f(y)} L{f(x + 6)} {f(y + 6)} L{f(x + 12)} {f(y)}", stroke=colour, sw=2, extra='stroke-linecap="round" stroke-linejoin="round"')
    else:
        S.path(f"M{f(x + 3)} {f(y - 3)} L{f(x + 9)} {f(y + 3)} L{f(x + 3)} {f(y + 9)}", stroke=colour, sw=2, extra='stroke-linecap="round" stroke-linejoin="round"')


def standings(S, x, y, mode, focus=False):
    """The standings list of 16.8: floats at the upper left of the arena view, ordered by LP or
    points, highest first; a player who is out is disabled with "out"; in a round robin each row
    names the player's board this round, or "copy of NAME" for the player who fights a copy."""
    if mode == "ffa":
        rows = sorted(FFA, key=lambda p: (-sum(FFA_POINTS[p[1]]) if S.after else -FFA_POINTS[p[1]][0], p[0]))
        w = 300
    else:
        rows = sorted(RR, key=lambda p: (-rr_lp(p[1], S.after), p[0]))
        w = 390
    h = 44 + 30 * len(rows) + 8
    S.panel(x, y, w, h, outline=True, rx=6)
    S.text(x + 16, y + 29, "Standings", 16)
    fold_chevron(S, x + w - 30, y + 18)
    if focus:
        focus_ring(S, x + 4, y + 4, w - 8, 36)
    S.line(x + 12, y + 42, x + w - 12, y + 42, DIVIDER)
    for i, (_slot, team, name) in enumerate(rows):
        ry = y + 66 + i * 30
        out = mode == "rr" and team in OUT
        colour = MUTED if out else TEXT
        nx = tag(S, x + 16, ry, team, name, 16, colour)
        if team == ME:
            S.text(nx + 8, ry, "you", 13, MUTED)
        if mode == "ffa":
            pts = sum(FFA_POINTS[team]) if S.after else FFA_POINTS[team][0]
            S.text(x + w - 16, ry, f"{pts:,}", 16, colour, anchor="end")
        else:
            S.text(x + w - 16, ry, "out" if out else f"{rr_lp(team, S.after):,}", 16, colour, anchor="end")
            if not out:
                b = board_of(team)
                if b[2] and team != b[1]:
                    pass
                label = f"copy of {NAME[RR_BOARDS[3][2]]}" if team == RR_BOARDS[3][1] else f"Board {b[0]}"
                S.text(x + 180, ry, label, 13, MUTED)
    S.bg = BG
    return w, h


def units_icon(S, x, y):
    """The Units icon at the right end of the top bar (10.15); drawn as a small button."""
    S.rect(x, y + 4, 32, 32, RAISED, stroke=LINE, rx=4)
    neutral_unit(S, x + 11, y + 22, "Striker", 6, TEXT)
    neutral_unit(S, x + 22, y + 24, "Sentinel", 6, TEXT)


def points_text(team, after=False):
    p = sum(FFA_POINTS[team]) if after else FFA_POINTS[team][0]
    return f"{p:,} / 3,000 points"


# ------------------------------------------------------------------ the free-for-all arena

FFA_SIZE = 1920
FFA_UP = {1: (0, -1), 2: (1, 0), 3: (0, 1), 4: (-1, 0)}  # camera start of each slot (16.1), by team = slot + 1
FFA_ZONES = {1: (420, 1500, 1500, 1920), 2: (0, 420, 420, 1500), 3: (420, 1500, 0, 420), 4: (1500, 1920, 420, 1500)}
FFA_WALLS = {8: [(720, 720, 30, 30), (1200, 720, 30, 30), (720, 1200, 30, 30), (1200, 1200, 30, 30)], 7: [(960, 960, 80, 80)]}


class TurnView:
    """A camera with any of the four quarter-turn directions of 16.1: `up` is the world
    direction that points up the screen."""

    def __init__(self, rect, focus, scale, up):
        self.rect, self.focus, self.s, self.up = rect, focus, scale, up
        self.right = (-up[1], up[0])
        self.cx, self.cy = rect[0] + rect[2] / 2, rect[1] + rect[3] / 2

    def p(self, wx, wy):
        dx, dy = wx - self.focus[0], wy - self.focus[1]
        return (self.cx + (dx * self.right[0] + dy * self.right[1]) * self.s, self.cy - (dx * self.up[0] + dy * self.up[1]) * self.s)

    def box(self, x0, x1, y0, y1):
        a, b = self.p(x0, y0), self.p(x1, y1)
        return min(a[0], b[0]), min(a[1], b[1]), abs(a[0] - b[0]), abs(a[1] - b[1])

    def facing(self, d):
        """Screen angle, clockwise from up, of a world direction."""
        sx = d[0] * self.right[0] + d[1] * self.right[1]
        sy = -(d[0] * self.up[0] + d[1] * self.up[1])
        return math.degrees(math.atan2(sx, -sy))


def walls(S, v, rects):
    for wx, wy, hw, hh in rects:
        bx = v.box(wx - hw, wx + hw, wy - hh, wy + hh)
        S.rect(*bx, WALL)
        hid = S.uid()
        S.defs.append(f'<clipPath id="{hid}"><rect x="{f(bx[0])}" y="{f(bx[1])}" width="{f(bx[2])}" height="{f(bx[3])}"/></clipPath>')
        S.add(f'<g clip-path="url(#{hid})">' + "".join(
            f'<line x1="{f(bx[0] + i)}" y1="{f(bx[1])}" x2="{f(bx[0] + i - bx[3])}" y2="{f(bx[1] + bx[3])}" stroke="{GROUND}" stroke-width="2"/>'
            for i in range(0, int(bx[2] + bx[3]) + 12, 12)
        ) + "</g>")
        S.rect(*bx, "none", stroke=TEXT, sw=1)


def ffa_arena(S, v, wall_layout=8, zones=True):
    x, y, w, h = v.rect
    cid = S.uid()
    S.defs.append(f'<clipPath id="{cid}"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath>')
    S.add(f'<g clip-path="url(#{cid})">')
    S.rect(x, y, w, h, BG)
    S.rect(*v.box(0, FFA_SIZE, 0, FFA_SIZE), GROUND, stroke=DIVIDER)
    if zones:
        for team, (x0, x1, y0, y1) in FFA_ZONES.items():
            if team == ME:
                S.rect(*v.box(x0, x1, y0, y1), "none", stroke=ZONE, sw=2)
            else:
                S.rect(*v.box(x0, x1, y0, y1), "none", stroke=ZONE, sw=1.5, dash="14 8")
    walls(S, v, FFA_WALLS.get(wall_layout, []))


def turned_pack(S, v, pack, centre, d, team, state="plain", label=None, opacity=None):
    """A pack in world coordinates whose front faces the world direction d: its columns run
    across d, its rows along it (section 12.2). Units face the arena centre (Q205); here d."""
    _n, kind, rows, cols, _c = PACK[pack]
    r = KINDS[kind][0]
    sp = 2.5 * r
    right = (-d[1], d[0])
    pts = []
    for i in range(rows):
        for j in range(cols):
            a, b = (j - (cols - 1) / 2) * sp, (i - (rows - 1) / 2) * sp
            pts.append((centre[0] + a * right[0] - b * d[0], centre[1] + a * right[1] - b * d[1]))
    scr = [v.p(*p) for p in pts]
    rp = r * v.s
    pad = 5
    x0 = min(p[0] for p in scr) - rp - pad
    y0 = min(p[1] for p in scr) - rp - pad
    x1 = max(p[0] for p in scr) + rp + pad
    y1 = max(p[1] for p in scr) + rp + pad
    if state == "movable":
        S.rect(x0, y0, x1 - x0, y1 - y0, GOOD, opacity=0.16, rx=2)
        S.rect(x0, y0, x1 - x0, y1 - y0, "none", stroke=GOOD, sw=2, rx=2)
    fa = v.facing(d)
    for px, py in scr:
        unit(S, px, py, kind, team, rp, fa, opacity=opacity)
    if label is not None:
        S.text((x0 + x1) / 2, y0 - 10, f"{pack} · R{label}", 13, MUTED, anchor="middle", bg=GROUND)
    return x0, y0, x1 - x0, y1 - y0


# Packs placed in rounds 1 to 4 by each player, in that player's zone: (pack, along the zone, depth from the inner edge, round).
FFA_ARMIES = {
    1: [("Strikers", 380, 120, 1), ("Sentinels", 600, 70, 2), ("Rangers", 760, 190, 3), ("Chaff", 260, 60, 4), ("Bruisers", 520, 230, 5)],
    2: [("Chaff", 300, 60, 1), ("Bruisers", 520, 80, 2), ("Artillery", 700, 260, 3), ("Scouts", 820, 90, 4)],
    3: [("Sentinels", 540, 70, 1), ("Rangers", 380, 200, 2), ("Strikers", 720, 160, 3), ("Shields", 560, 300, 4)],
    4: [("Skirmishers", 420, 70, 1), ("Dragoons", 650, 120, 2), ("Strikers", 300, 220, 3), ("Artillery", 760, 300, 4)],
}


def zone_point(team, along, depth):
    """A world point in a team's zone: `along` from the zone's left end as its player sees it,
    `depth` back from the inner edge (towards the arena edge)."""
    up = FFA_UP[team]
    right = (-up[1], up[0])
    x0, x1, y0, y1 = FFA_ZONES[team]
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    # inner edge midpoint: from the zone centre towards the arena centre by half the depth (210)
    ix, iy = cx + up[0] * 210, cy + up[1] * 210
    return (ix + right[0] * (along - 540) - up[0] * depth, iy + right[1] * (along - 540) - up[1] * depth)


def ffa_build_field(S, rect):
    v = TurnView(rect, (960, 960), min(rect[2], rect[3]) * 0.94 / FFA_SIZE, FFA_UP[ME])
    ffa_arena(S, v)
    for team, packs in FFA_ARMIES.items():
        for pack, along, depth, rnd in packs:
            if rnd == 0 or pack not in PACK:
                continue
            if team != ME and rnd == 5:
                continue
            c = zone_point(team, along, depth)
            mine = team == ME
            turned_pack(S, v, pack, c, FFA_UP[team], team, "movable" if mine and rnd == 5 else "plain", label=rnd if mine else None)
    S.add("</g>")
    return v


# ------------------------------------------------------------------ top bars


def ffa_top_bar(S, round_n, left_items, after=False, all_players=True):
    """Every player's points, the local player first (Q276)."""
    S.panel(0, 0, W, 40)
    S.text(24, 26, f"Round {round_n}", 16)
    x = 130
    for label, value in left_items:
        x = label_value(S, x, 26, label, value, 16) + 44
    if all_players:
        # the duel's way: every player with swatch, name and points, the local player first
        xx = 1010
        for _s, team, name in FFA:
            xx = tag(S, xx, 26, team, name)
            pts = sum(FFA_POINTS[team]) if after else FFA_POINTS[team][0]
            xx += 10 + S.text(xx + 10, 26, f"{pts:,}", 16) + 30
        S.text(xx - 16, 26, "of 3,000", 13, MUTED)
    else:
        xx = tag(S, 1460, 26, ME, NAME[ME])
        S.text(xx + 10, 26, points_text(ME, after), 16)
    units_icon(S, 1876, 0)
    S.bg = BG


def rr_top_bar(S, round_n, left_items, against=True):
    S.panel(0, 0, W, 40)
    S.text(24, 26, f"Round {round_n}", 16)
    x = 130
    for label, value in left_items:
        x = label_value(S, x, 26, label, value, 16) + 44
    if against:
        b, opp, copy = board_of(ME)
        x = 1060
        x += S.text(x, 26, f"Board {b} against", 16, MUTED) + 10
        x = tag(S, x, 26, opp, ("a copy of " if copy else "") + NAME[opp])
    xx = tag(S, 1620, 26, ME, NAME[ME])
    S.text(xx + 10, 26, f"{RR_LP[ME]:,} LP", 16)
    units_icon(S, 1876, 0)
    S.bg = BG


def board_tabs(S, x, named=True, view=2):
    """The board tabs of 16.8 in the top bar: one per board with its pair's swatches; the local
    player's board is marked (a bar under its label, and "yours" or the player's name), the board
    in view is pressed (heavier frame, tick)."""
    surface = S.bg
    for b, a, c, copy in RR_BOARDS:
        mine = ME in (a, c)
        if named:
            label = f"{b}  {NAME[a]} v {('copy of ' if copy else '') + NAME[c]}"
            w = 56 + text_width(label, 13) + 28
        else:
            label = str(b)
            w = 150 if mine else 92
        chosen = b == view
        S.rect(x, 4, w, 32, RAISED, stroke=TEXT if chosen else LINE, sw=2 if chosen else 1, rx=4)
        S.bg = RAISED
        if named:
            swatch(S, x + 10, 12, a, 16)
            swatch(S, x + 30, 12, c, 16)
            S.text(x + 56, 25, label, 13, TEXT)
        else:
            S.text(x + 14, 26, label, 16)
            swatch(S, x + 34, 11, a, 18)
            swatch(S, x + 56, 11, c, 18)
            if mine:
                S.text(x + 84, 25, "yours", 13, TEXT)
        if mine:
            S.rect(x + 8, 31, w - 16, 3, TEXT)
        if chosen:
            icon_check(S, x + w - 18, 2, 10, TEXT)
        x += w + 8
    S.bg = surface
    return x


def speed_row(S, chose="Halcyon chose 1x."):
    """The status row (10.6) with the debug tools off: no sync line, the speed control."""
    S.panel(0, 1040, W, 40)
    x = 1100
    S.text(x, 1066, "Speed", 13, MUTED)
    for i, sp in enumerate(["1x", "2x", "4x"]):
        button(S, x + 56 + i * 64, 1044, 56, 32, sp, "chosen" if sp == "2x" else "normal")
    icon_check(S, x + 56 + 64 + 40, 1046, 9, TEXT)
    S.text(x + 264, 1066, f"Your choice: 2x.  In use: 1x.  {chose}", 16)
    S.bg = BG


def unit_counts(S, players, counts, y=1024, names=None):
    names = names or NAME
    x = 16
    for team in players:
        x = tag(S, x, y, team, names[team], 13, MUTED)
        x += 8 + S.text(x + 8, y, counts[team], 16) + 36


# ------------------------------------------------------------------ 10.3 Lobby


LOBBY_CHAT = [(2, "Halcyon", "hi all, good luck"), (5, "Osprey", "eight of us, finally"), (3, "Marlin", "who picked two pillars?"), (1, "Kestrel", "me, it is fair from both seats")]


def chat_people(S, x, y, w, h, people, lines):
    """The lobby's docked chat panel (10.11) with every person of the match; AIs never chat."""
    S.panel(x, y, w, h, outline=True, rx=6)
    S.text(x + 16, y + 34, "Chat", 22)
    yy = y + 70
    for team, name in people:
        tag(S, x + 16, yy, team, name)
        if team != ME:
            mute_button(S, x + w - 56, yy - 22)
        yy += 40
    S.line(x + 16, yy - 14, x + w - 16, yy - 14, DIVIDER)
    my = y + h - 76 - (len(lines) - 1) * 30
    for team, name, text in lines:
        nx = tag(S, x + 16, my, team, name, 13, MUTED)
        S.text(nx + 8, my, text, 16)
        my += 30
    field(S, x + 16, y + h - 56, w - 32, 40, "Type a message", placeholder=True)
    S.bg = BG



def seat_row(S, x, y, w, slot, kind, team=None, name="", ready=False, focus=False):
    S.panel(x, y, w, 44, rx=4)
    S.text(x + 14, y + 28, f"Seat {slot + 1}", 13, MUTED)
    if kind == "empty":
        S.text(x + 84, y + 28, "Waiting for a player...", 16, MUTED)
        button(S, x + w - 104, y + 6, 94, 32, "Add AI", focus=focus)
    else:
        nx = tag(S, x + 84, y + 28, team, name)
        if slot == 0:
            S.text(nx + 10, y + 28, "host", 13, MUTED)
        elif kind == "ai":
            S.text(nx + 10, y + 28, "AI", 13, MUTED)
        rx_ = x + w - 210
        if ready:
            icon_check(S, rx_, y + 13, 16)
            S.text(rx_ + 24, y + 28, "READY", 16, GOOD)
        else:
            S.text(rx_ + 24, y + 28, ". . .", 16, MUTED)
        if kind == "ai":
            button(S, x + w - 104, y + 6, 94, 32, "Remove", focus=focus)
    S.bg = BG


LOBBY_SEATS = [(0, "person", 1, "Kestrel", False), (1, "person", 2, "Halcyon", True), (2, "person", 3, "Marlin", True), (3, "person", 4, "Juniper", False),
               (4, "person", 5, "Osprey", True), (5, "empty", None, "", False), (6, "ai", 7, "Anvil", True), (7, "ai", 8, "Bastion", True)]


def lobby_common(S, x):
    button(S, 40, 32, 120, 40, "Leave")
    S.text(200, 62, "Lobby", 22)
    S.text(x, 116, "Invite code", 13, MUTED)
    mm.invite_code(S, x, 156)
    S.text(x, 192, "Share this code", 13, MUTED)
    button(S, x, 206, 100, 40, "Copy")


def lobby_settings(S, x, y, label_w, cw, stacked=False):
    S.text(x, y, "Match settings", 22)
    items = [("Mode", "Round robin (8 players)", "chooser"), ("Terrain walls", "Two pillars", "chooser"), ("Draft/ban", True, "toggle"), ("AI builder", "Random", "chooser")]
    yy = y + 20
    for label, value, kind in items:
        if stacked:
            S.text(x, yy + 18, label, 13, MUTED)
            cy = yy + 26
            step = 74
            lx = x
        else:
            S.text(x, yy + 24, label, 16)
            cy = yy
            step = 50
            lx = x + label_w
        if kind == "chooser":
            chooser(S, lx, cy, cw, 36, value)
        else:
            toggle(S, lx, cy + 2, value)
        yy += step
    return yy


def team_entries(S, x, y, step=130, size=56):
    S.text(x, y, "Team colour and pattern", 22)
    taken = {t for _s, k, t, _n, _r in LOBBY_SEATS if t}
    for n in range(1, 9):
        sx = x + (n - 1) * step
        swatch(S, sx, y + 20, n, size)
        S.text(sx, y + 20 + size + 22, TEAMS[n][0], 13, TEXT)
        if n == ME:
            S.rect(sx - 5, y + 15, size + 10, size + 10, "none", stroke=TEXT, sw=2, rx=3)
            icon_check(S, sx, y + 20 + size + 30, 12, TEXT)
            S.text(sx + 18, y + 20 + size + 42, "yours", 13, TEXT)
        elif n in taken:
            icon_padlock(S, sx, y + 20 + size + 29, 11, MUTED)
            S.text(sx + 18, y + 20 + size + 42, "taken", 13, MUTED)


def lobby(two_columns=False):  # treemom chose one column (Q275)
    if two_columns:
        S = Svg("16.8 (10.3)", "Lobby, round robin, seats in two columns", "host's view: Mode set to round robin, eight seats in two columns of four, five people, two AIs, one empty seat with focus on its Add AI; option B")
    else:
        S = Svg("16.8 (10.3)", "Lobby, round robin", "host's view: Mode set to round robin, eight seats in one column, five people, two AIs, one empty seat with focus on its Add AI; option A")
    x = 200
    lobby_common(S, x)
    if two_columns:
        S.text(x, 300, "Players", 22)
        for i, (slot, kind, team, name, ready) in enumerate(LOBBY_SEATS):
            col, row = divmod(i, 4)
            seat_row(S, x + col * 530, 316 + row * 52, 510, slot, kind, team, name, ready, focus=kind == "empty")
        lobby_settings(S, x, 560, 240, 340)
        team_entries(S, x, 800, 130, 48)
    else:
        S.text(x, 300, "Players", 22)
        for i, (slot, kind, team, name, ready) in enumerate(LOBBY_SEATS):
            seat_row(S, x, 316 + i * 52, 620, slot, kind, team, name, ready, focus=kind == "empty")
        lobby_settings(S, x + 680, 300, 0, 360, stacked=True)
        team_entries(S, x, 768, 130, 48)
    button(S, x, 948, 200, 56, "Ready")
    button(S, x + 224, 948, 220, 56, "Start match", "disabled", note="Waiting for all seats to be filled")
    button(S, x + 880, 948, 160, 56, "Settings")
    people = [(t, n) for _s, k, t, n, _r in LOBBY_SEATS if k == "person"]
    chat_people(S, 1340, 232, 520, 772, people, LOBBY_CHAT)
    return ("16-03-lobby-rr-b" if two_columns else "16-03-lobby-rr"), S


# ------------------------------------------------------------------ 10.5 Build


SHOP_HIDDEN = {"Skirmishers", "Berserkers", "Interceptors", "Dragoons"}


def shop(S):
    """The shop as decided (Q129, Q152): every kind not banned, tier headings without a price."""
    S.panel(0, 40, 300, H - 40)
    S.text(20, 92, "Shop", 22)
    y = 112
    last = 0
    for name, kind, rows, cols, cost in PACKS:
        if name in SHOP_HIDDEN:
            continue
        tier = cost // 100
        if tier != last:
            S.text(20, y + 22, f"Tier {tier}", 13, MUTED)
            y += 32
            last = tier
        S.rect(12, y, 276, 56, RAISED, stroke=LINE, rx=4)
        S.rect(12, y + 1, 4, 54, TIER_STRIPE[tier])
        unit(S, 44, y + 28, kind, ME, min(KINDS[kind][0] * 0.95, 16))
        S.text(72, y + 24, name, 16, TEXT, bg=RAISED)
        n = rows * cols
        S.text(72, y + 44, f"{n} units" if n > 1 else "1 unit", 13, MUTED, bg=RAISED)
        S.text(276, y + 24, str(cost), 16, TEXT, anchor="end", bg=RAISED)
        y += 64
    S.bg = BG


def toolbar(S):
    """Full width under the shop and the field (Q145)."""
    S.panel(300, 1040, W - 300, 40)
    for i, name in enumerate(["Undo", "Grid", "Rotate", "Sell"]):
        button(S, 316 + i * 112, 1044, 100, 32, name)
    S.text(316 + 4 * 112 + 8, 1065, mm.HINTS, 13, MUTED)
    button(S, W - 16 - 180, 1044, 180, 32, "Lock in", "primary")
    S.bg = BG


BUILD_VIEW = (300, 40, 1620, 1000)


def build_ffa():
    S = Svg("16.8 (10.5)", "Build, free-for-all", "round 5, nothing selected; the whole arena in view with every other player's packs from earlier rounds; the local player's points in the top bar; the standings open")
    S.after = False
    shop(S)
    ffa_build_field(S, BUILD_VIEW)
    ffa_top_bar(S, 5, [("Build time", "0:41"), ("Gold", "300"), ("Packs", "1 / 3"), ("Army value", "1,400")])
    standings(S, 316, 56, "ffa")
    toolbar(S)
    chat_closed(S, 316, 990, [(3, "Marlin", "four pillars, nice")])
    return "16-05-build-ffa", S


def build_rr():
    S = Svg("16.8 (10.5)", "Build, round robin", "round 5, nothing selected; the player's own board in their planning frame with the opponent's packs of earlier rounds turned as they will stand; the top bar names the board and the opponent; the standings open")
    S.after = False
    shop(S)
    v = View(BUILD_VIEW, (CENTRE_X, ARENA_H / 2), View.fit(BUILD_VIEW, 0, ARENA_W, 0, ARENA_H))
    arena(S, v)
    # Halcyon's packs of rounds 1 to 4, turned a half turn (R16.6): they face down the screen
    for pack, wx, wy, rnd in [("Chaff", 545, 660, 1), ("Scouts", 600, 1020, 2), ("Artillery", 700, 830, 3), ("Bruisers", 560, 860, 4)]:
        draw_pack(S, v, pack, wx, wy, 2, facing=180, label=rnd)
    for pack, wx, wy, rnd in [("Strikers", 240, 740, 1), ("Rangers", 70, 960, 2), ("Sentinels", 380, 820, 3), ("Chaff", 150, 600, 4)]:
        draw_pack(S, v, pack, wx, wy, ME, label=rnd)
    draw_pack(S, v, "Bruisers", 340, 1000, ME, "movable", label=5)
    end_arena(S)
    rr_top_bar(S, 5, [("Build time", "0:41"), ("Gold", "300"), ("Packs", "1 / 3"), ("Army value", "1,600")])
    standings(S, 316, 56, "rr")
    toolbar(S)
    chat_closed(S, 316, 990, [(2, "Halcyon", "board 2 again, hi")])
    return "16-05-build-rr", S


# ------------------------------------------------------------------ 10.6 Battle

BATTLE_VIEW = (0, 40, W, 1000)


def ffa_battle_field(S, ended=False):
    # the camera zoomed in on the middle of the arena, as a player watching the fight would have it
    v = TurnView(BATTLE_VIEW, (960, 980), 0.86, FFA_UP[ME])
    ffa_arena(S, v, zones=False)
    rnd = random.Random(11)
    alive = {1: [], 2: [], 3: [], 4: []}

    def toward(team, frac):
        """A point between a team's zone and the centre, frac 0 at its zone's inner edge, 1 at the centre."""
        up = FFA_UP[team]
        x0, x1, y0, y1 = FFA_ZONES[team]
        cx, cy = (x0 + x1) / 2 + up[0] * 210, (y0 + y1) / 2 + up[1] * 210
        return cx + (960 - cx) * frac, cy + (960 - cy) * frac

    plans = {  # kind, count, how far forward (0 zone edge, 1 centre), spread along, spread depth, hp
        1: [("Sentinel", 2, 0.5, 120, 10), ("Bruiser", 2, 0.46, 90, 10), ("Striker", 5, 0.3, 240, 30), ("Ranger", 3, 0.16, 200, 20), ("Chaff", 12, 0.56, 220, 40)],
        2: [("Bruiser", 2, 0.5, 100, 10), ("Chaff", 14, 0.58, 240, 40), ("Artillery", 2, 0.02, 160, 10), ("Scout", 5, 0.4, 160, 20)],
        3: [("Sentinel", 1, 0.5, 40, 10), ("Ranger", 2, 0.25, 160, 20), ("Striker", 2, 0.35, 160, 20), ("Shield", 2, 0.12, 100, 10)],
        4: [("Dragoon", 3, 0.45, 160, 10), ("Skirmisher", 10, 0.52, 240, 40), ("Striker", 3, 0.3, 180, 20), ("Artillery", 2, 0.02, 160, 10)],
    }
    if ended:
        plans = {1: [("Sentinel", 1, 0.8, 40, 10), ("Striker", 3, 0.6, 140, 30), ("Ranger", 2, 0.45, 100, 20), ("Bruiser", 1, 0.75, 20, 10)],
                 3: [("Ranger", 2, 0.65, 80, 20), ("Shield", 1, 0.4, 20, 10), ("Striker", 1, 0.7, 20, 10)],
                 4: [("Artillery", 1, 0.25, 10, 10)]}
    for team, groups in plans.items():
        up = FFA_UP[team]
        right = (-up[1], up[0])
        for kind, n, fwd, spread, depth in groups:
            bx, by = toward(team, fwd)
            for _ in range(n):
                a, d = rnd.uniform(-spread, spread), rnd.uniform(-depth, depth)
                wx, wy = bx + right[0] * a + up[0] * d, by + right[1] * a + up[1] * d
                # face the nearest enemy roughly: towards the centre with some spread
                fa = v.facing((960 - wx, 960 - wy)) + rnd.uniform(-25, 25)
                px, py = v.p(wx, wy)
                r = KINDS[kind][0] * v.s
                unit(S, px, py, kind, team, r, fa)
                hp = rnd.choice([1, 1, 1, 0.7, 0.4]) if not ended else rnd.choice([1, 0.6])
                if hp < 1 and r >= 4:
                    health_bar(S, px, py, r, hp)
                alive[team].append(kind)
    if not ended:
        for _ in range(18):
            wx, wy = 960 + rnd.uniform(-300, 300), 960 + rnd.uniform(-300, 300)
            px, py = v.p(wx, wy)
            icon_cross(S, px - 6, py - 6, 12, DEATH, 2)
        for team in (1, 2, 3, 4):  # a few bullets in the team colour
            for _ in range(5):
                bx, by = toward(team, rnd.uniform(0.6, 0.85))
                px, py = v.p(bx + rnd.uniform(-80, 80), by + rnd.uniform(-80, 80))
                S.circle(px, py, 2.5, TEAMS[team][1])
        px, py = v.p(860, 1020)
        S.circle(px, py, 45 * v.s, stroke=TEXT, sw=1.5)
    S.add("</g>")
    return v, {t: f"{len(k)} units" for t, k in alive.items()}


def battle_ffa():
    S = Svg("16.8 (10.6)", "Battle, free-for-all", "fighting, round 5, the camera zoomed in on the middle; every player's points in the top bar; the standings open at the upper left")
    S.after = False
    v, counts = ffa_battle_field(S)
    ffa_top_bar(S, 5, [("Battle clock", "1:02")])
    standings(S, 16, 56, "ffa")
    unit_counts(S, [1, 2, 3, 4], counts, names=FFA_NAME)
    speed_row(S, "Halcyon and Marlin chose 1x.")
    return "16-06-battle-ffa", S


def battle_rr():
    S = Svg("16.8 (10.6)", "Battle, round robin", "fighting, round 5, on the player's own board 2; board tabs with both names (Q277), the own board marked with a bar; the standings open")
    named = True
    S.after = False
    # reuse the duel battle of the first milestone: board 2 is Kestrel (entry 1) against Halcyon (entry 2)
    mm.battle_field(S, card=False)
    S.panel(0, 0, W, 40)
    S.text(24, 26, "Round 5", 16)
    label_value(S, 130, 26, "Battle clock", "1:07", 16)
    S.bg = PANEL
    board_tabs(S, 400 if named else 520, named=named)
    S.bg = PANEL
    xx = tag(S, 1620, 26, ME, NAME[ME])
    S.text(xx + 10, 26, f"{RR_LP[ME]:,} LP", 16)
    units_icon(S, 1876, 0)
    S.bg = BG
    standings(S, 16, 56, "rr")
    unit_counts(S, [1, 2], {1: "8 units", 2: "22 units"})
    speed_row(S, "Halcyon chose 1x.")
    chat_closed(S, 16, 958, [(5, "Osprey", "my copy is holding off Anvil")])
    return "16-06-battle-rr", S


# ------------------------------------------------------------------ 10.7 Round result


def damage_chart(S, x, y, w, rows, n_show=None, bar_w=None):
    S.text(x, y, "Damage this round", 16)
    top = max(sum(p) for _o, _k, p in rows)
    bar_x = x + 200
    bar_w = bar_w or (w - 200 - 80)
    for i, (owner, kind, packs) in enumerate(rows[: n_show or len(rows)]):
        ry = y + 24 + i * 40
        swatch(S, x, ry + 6, owner, 20)
        unit(S, x + 46, ry + 16, kind, owner, min(KINDS[kind][0] * 0.9, 13), 0)
        S.text(x + 70, ry + 22, kind, 16)
        bx = bar_x
        for dmg in packs:
            seg = bar_w * dmg / top - (2 if len(packs) > 1 else 0)
            pattern_fill(S, bx, ry + 6, seg, 20, owner)
            bx += seg + 4
        S.text(x + w - 12, ry + 22, f"{sum(packs):,}", 16, anchor="end")


FFA_DAMAGE = [(3, "Ranger", [3120, 1980]), (1, "Striker", [2860]), (4, "Artillery", [2700]), (3, "Striker", [2210]), (1, "Sentinel", [1940]), (2, "Bruiser", [1730]), (4, "Dragoon", [1510]), (1, "Ranger", [1320])]
RR_DAMAGE = mm.DAMAGE_ROWS


def result_ffa():
    S = Svg("16.8 (10.7)", "Round result, free-for-all", "round 5: one player's army is left, every player's points before, the points gained and after; the damage chart; countdown running, focus on Continue")
    S.after = True
    _v, counts = ffa_battle_field(S, ended=True)
    ffa_top_bar(S, 5, [("Battle clock", "0:21")], after=True)
    standings(S, 16, 56, "ffa")
    unit_counts(S, [1, 2, 3, 4], names=FFA_NAME, counts={1: "7 units", 2: "0 units", 3: "4 units", 4: "1 unit"})
    speed_row(S, "Halcyon and Marlin chose 1x.")
    x, y, w, h = 580, 110, 760, 820
    S.panel(x, y, w, h, outline=True, rx=6)
    S.text(x + 32, y + 46, "Round 5 result", 16, MUTED)
    S.text(x + 32, y + 92, "Time ran out", 28)
    S.text(x + 32, y + 120, "Survivors give points to their owner", 13, MUTED)
    S.line(x + 32, y + 138, x + w - 32, y + 138, DIVIDER)
    for hd, at in (("Before", 440), ("Gained", 580), ("After", 728)):
        S.text(x + at, y + 166, hd, 13, MUTED, anchor="end")
    rows = sorted(FFA, key=lambda p: -sum(FFA_POINTS[p[1]]))
    for i, (_s, team, name) in enumerate(rows):
        ry = y + 200 + i * 40
        tag(S, x + 32, ry, team, name)
        b, g = FFA_POINTS[team]
        S.text(x + 440, ry, f"{b:,}", 16, anchor="end")
        S.text(x + 580, ry, f"+{g:,}" if g else "+0", 16, TEXT if g else MUTED, anchor="end")
        S.text(x + 728, ry, f"{b + g:,}", 22, anchor="end")
    S.line(x + 32, y + 362, x + w - 32, y + 362, DIVIDER)
    damage_chart(S, x + 32, y + 398, w - 64, FFA_DAMAGE, n_show=7)
    scrollbar(S, x + w - 22, y + 422, 270, 0.0, 0.85)
    button(S, x + 32, y + h - 84, 240, 56, "Continue", "primary", focus=True)
    S.text(x + 296, y + h - 50, "Next round in 0:03", 16, MUTED)
    S.bg = BG
    return "16-07-result-ffa", S


RR_RESULTS = {  # board: headline kind, winner, LP change of the loser
    1: ("win", 5, 8, 410),
    2: ("win", 2, 1, 730),
    3: ("draw", None, None, 0),
    4: ("win", 5, 7, 520),  # the copy of Osprey beat Anvil
}


def board_block(S, x, y, w, board, compact=False):
    b, a, c, copy = RR_BOARDS[board - 1]
    kind, winner, loser, loss = RR_RESULTS[board]
    mine = ME in (a, c)
    S.rect(x, y, w, 132, RAISED if mine else PANEL, stroke=TEXT if mine else DIVIDER, sw=2 if mine else 1, rx=4)
    S.bg = RAISED if mine else PANEL
    S.text(x + 16, y + 26, f"Board {b}" + ("  ·  yours" if mine else ""), 13, MUTED)
    if kind == "draw":
        S.text(x + 16, y + 52, "Time ran out: draw", 16)
    else:
        nm = ("Copy of " + NAME[winner]) if (copy and winner == c) else NAME[winner]
        nx = tag(S, x + 16, y + 52, winner, nm)
        S.text(nx + 8, y + 52, "wins the board", 16)
    for i, team in enumerate((a, c)):
        ry = y + 84 + i * 30
        is_copy = copy and team == c
        tag(S, x + 16, ry, team, ("Copy of " + NAME[team]) if is_copy else NAME[team], 16)
        if is_copy:
            S.text(x + w - 16, ry, "no LP", 13, MUTED, anchor="end")
            continue
        before = RR_LP[team]
        after = RR_LP[team] - (loss if team == loser else 0)
        if team == loser:
            S.text(x + w - 150, ry, f"{before:,}", 13, MUTED, anchor="end")
            S.text(x + w - 80, ry, f"-{loss}", 16, anchor="end")
        else:
            S.text(x + w - 80, ry, "no change", 13, MUTED, anchor="end")
        S.text(x + w - 16, ry, f"{after:,}", 16, anchor="end")
    S.bg = PANEL


def result_rr():
    S = Svg("16.8 (10.7)", "Round result, round robin", "round 5: one block per board in a column, the player's own first and outlined, the damage chart of the board in view beside them (Q278); the board tabs stay in the top bar")
    S.after = True
    mm.battle_field(S, ended=True)
    S.panel(0, 0, W, 40)
    S.text(24, 26, "Round 5", 16)
    label_value(S, 130, 26, "Battle clock", "0:38", 16)
    S.bg = PANEL
    board_tabs(S, 400)
    S.bg = PANEL
    xx = tag(S, 1620, 26, ME, NAME[ME])
    S.text(xx + 10, 26, f"{rr_lp(ME, True):,} LP", 16)
    units_icon(S, 1876, 0)
    S.bg = BG
    unit_counts(S, [1, 2], {1: "0 units", 2: "11 units"})
    speed_row(S, "Halcyon chose 1x.")
    standings(S, 16, 56, "rr")
    x, y, w, h = 440, 80, 1060, 880
    S.panel(x, y, w, h, outline=True, rx=6)
    S.text(x + 32, y + 44, "Round 5 result", 16, MUTED)
    for i, b in enumerate([2, 1, 3, 4]):
        board_block(S, x + 32, y + 64 + i * 148, 376, b)
    S.line(x + 440, y + 64, x + 440, y + h - 32, DIVIDER)
    damage_chart(S, x + 472, y + 90, 556, RR_DAMAGE, n_show=8, bar_w=240)
    S.text(x + 472, y + 448, "Board 2, the board in view", 13, MUTED)
    button(S, x + 32, y + h - 84, 240, 56, "Continue", "primary", focus=True)
    S.text(x + 296, y + h - 50, "Next round in 0:03", 16, MUTED)
    S.bg = BG
    return "16-07-result-rr", S


# ------------------------------------------------------------------ 10.8 Game over

MARKERS = ["circle", "square", "triangle", "diamond", "circle", "square", "triangle", "diamond"]
DASHES = [None, "7 5", "2 4", "10 3 2 3", None, "7 5", "2 4", "10 3 2 3"]


def marker(S, x, y, i, col):
    m = MARKERS[i]
    if m == "circle":
        S.circle(x, y, 4.5, col, stroke=INK, sw=1)
    elif m == "square":
        S.rect(x - 4, y - 4, 8, 8, col, stroke=INK, sw=1)
    elif m == "triangle":
        S.path(f"M{f(x)} {f(y - 5.5)} L{f(x + 5)} {f(y + 4)} L{f(x - 5)} {f(y + 4)} Z", fill=col, stroke=INK, sw=1)
    else:
        S.path(f"M{f(x)} {f(y - 5.5)} L{f(x + 5.5)} {f(y)} L{f(x)} {f(y + 5.5)} L{f(x - 5.5)} {f(y)} Z", fill=col, stroke=INK, sw=1)


def line_chart(S, x, y, w, h, title, series, top, ticks, n, suffix=""):
    S.text(x, y - 14, title, 16)
    px0, px1, py0, py1 = x + 52, x + w - 8, y + 8, y + h - 24
    for t in ticks:
        ty = py1 - (py1 - py0) * t / top
        S.line(px0, ty, px1, ty, DIVIDER)
        S.text(px0 - 8, ty + 4, f"{t:,}{suffix}", 13, MUTED, anchor="end")
    for i in range(n):
        S.text(px0 + (px1 - px0) * i / (n - 1), y + h - 4, str(i + 1), 13, MUTED, anchor="middle")
    for idx, (team, values) in enumerate(series):
        col = TEAMS[team][1]
        pts = [(px0 + (px1 - px0) * i / (n - 1), py1 - (py1 - py0) * v / top) for i, v in enumerate(values)]
        if not pts:
            continue
        d = "M" + " L".join(f"{f(a)} {f(b)}" for a, b in pts)
        S.path(d, stroke=col, sw=2, extra=f'stroke-dasharray="{DASHES[idx]}"' if DASHES[idx] else "")
        for a, b in pts:
            marker(S, a, b, idx, col)


def legend(S, x, y, teams, per_row=4, step=170, names=None):
    names = names or NAME
    for i, team in enumerate(teams):
        lx, ly = x + (i % per_row) * step, y + (i // per_row) * 24
        col = TEAMS[team][1]
        S.line(lx, ly - 5, lx + 30, ly - 5, col, 2, dash=DASHES[i])
        marker(S, lx + 15, ly - 5, i, col)
        tag(S, lx + 40, ly, team, names[team], 13, TEXT)


def series(teams, n, seed, top, rising=True, last=None):
    """Made-up values per round; a player's line ends with the round they went out in."""
    rnd = random.Random(seed)
    out = []
    for t in teams:
        v, vals = top * 0.05, []
        for _ in range((last or {}).get(t, n)):
            if rising:
                v = min(top * 0.97, v + rnd.uniform(0.04, 0.16) * top)
            else:
                v = min(top * 0.95, max(0, v + rnd.uniform(-0.12, 0.18) * top))
            vals.append(v)
        out.append((t, vals))
    return out


def placings_table(S, x, y, w, mode, row_h=34):
    S.panel(x, y, w, 78 + row_h * (4 if mode == "ffa" else 8) + 16, rx=6)
    S.text(x + 24, y + 36, "Placings", 22)
    if mode == "ffa":
        cols = [("Place", 24), ("Player", 100), ("Points", w - 24)]
        rows = [(1, 3, "Marlin", "3,120"), (2, 4, "Anvil", "2,690"), (3, 1, "Kestrel", "2,450"), (4, 2, "Halcyon", "1,580")]
    else:
        cols = [("Place", 24), ("Player", 100), ("How", 330), ("LP at the end", w - 24)]
        rows = [(1, 5, "Osprey", "winner", "1,180"), (2, 2, "Halcyon", "0 LP in round 9", "0"), (3, 1, "Kestrel", "0 LP in round 8", "0"),
                (3, 8, "Bastion", "0 LP in round 8", "0"), (5, 6, "Talon", "surrendered in round 7", "1,040"), (6, 3, "Marlin", "0 LP in round 6", "0"),
                (7, 7, "Anvil", "0 LP in round 5", "0"), (8, 4, "Juniper", "0 LP in round 4", "0")]
    hy = y + 68
    for label, at in cols:
        S.text(x + at, hy, label, 13, MUTED, anchor="end" if at == w - 24 else "start")
    for i, row in enumerate(rows):
        ry = hy + 10 + (i + 1) * row_h - 8
        place, team, name = row[0], row[1], row[2]
        if team == ME:
            S.rect(x + 12, ry - 23, w - 24, row_h - 2, RAISED, rx=3)
            S.bg = RAISED
        S.text(x + 24, ry, str(place), 16)
        nx = tag(S, x + 100, ry, team, name)
        if team == ME:
            S.text(nx + 8, ry, "you", 13, MUTED)
        if mode == "ffa":
            S.text(x + w - 24, ry, row[3], 16, anchor="end")
        else:
            S.text(x + 330, ry, row[3], 16, GOOD if row[3] == "winner" else TEXT)
            S.text(x + w - 24, ry, row[4], 16, anchor="end")
        S.bg = PANEL
    S.bg = BG


def stats_panel(S, x, y, w, h, teams, n, legend_rows=1, names=None, last=None):
    S.panel(x, y, w, h, rx=6)
    S.text(x + 24, y + 38, "Match statistics", 22)
    per_row = 4
    legend(S, x + 260, y + 34, teams, per_row, step=(w - 290) / per_row, names=names)
    cy = y + 76 + 24 * (legend_rows - 1) + 30
    ch = h - (cy - y) - 24
    cw = (w - 72) / 2
    line_chart(S, x + 24, cy, cw, ch, "Army value", series(teams, n, 5, 6000, last=last), 6000, (0, 2000, 4000, 6000), n)
    line_chart(S, x + 48 + cw, cy, cw, ch, "Tech share", series(teams, n, 9, 40, rising=False, last=last), 40, (0, 20, 40), n, "%")
    S.bg = BG


def game_over_buttons(S, y=968):
    for i, name in enumerate(["Rematch", "Save match file", "Send feedback", "Settings", "Main menu"]):
        button(S, 60 + i * 352, y, 320, 56, name, "primary" if i == 0 else "normal", focus=i == 0)


RR_LAST = {4: 4, 7: 5, 3: 6, 6: 7, 1: 8, 8: 8}  # the round each player went out in

BEST = {
    "ffa": [("Most damage dealt", 3, "Rangers", "Marlin", "18,320"), ("Most damage soaked", 1, "Sentinels", "Kestrel", "14,900"), ("Most kills", 4, "Skirmishers", "Anvil", "71")],
    "rr": [("Most damage dealt", 5, "Artillery", "Osprey", "24,610"), ("Most damage soaked", 2, "Sentinels", "Halcyon", "19,300"), ("Most kills", 1, "Strikers", "Kestrel", "82")],
}


def best_packs(S, x, y, w, h, mode):
    S.panel(x, y, w, h, rx=6)
    S.text(x + 24, y + 36, "Best packs of the match", 22)
    col = (w - 48) / 3
    for i, (lab, team, pack, who, val) in enumerate(BEST[mode]):
        bx = x + 24 + i * col
        S.text(bx, y + 76, lab, 13, MUTED)
        unit(S, bx + 18, y + 112, PACK[pack][1], team, 14, 0)
        S.text(bx + 44, y + 118, pack, 22)
        tag(S, bx + 44, y + 146, team, who, 13, MUTED)
        S.text(bx + col - 24, y + 182, val, 22, anchor="end")
    S.bg = BG


def page_scrollbar(S, frac_start, frac_len):
    """Game over scrolls in the larger modes (Q286); the buttons below stay."""
    scrollbar(S, 1896, 230, 714, frac_start, frac_len)


def game_over_head(S, headline, line=None):
    S.text(W / 2, 92, "Match over", 22, MUTED, anchor="middle")
    S.text(W / 2, 156, headline, 56, anchor="middle")
    if line:
        lw = text_width(line[1], 16) + 28
        tag(S, W / 2 - lw / 2, 196, line[0], line[1])


def game_over_ffa():
    S = Svg("16.8 (10.8)", "Game over, free-for-all", "Marlin reached 3,000 points in round 7; the placings beside the best packs, the charts below; the screen scrolls to the Rounds panel and the damage by unit kind")
    game_over_head(S, "Marlin wins the match", (3, "Marlin reached 3,000 points in round 7"))
    placings_table(S, 60, 230, 780, "ffa")
    best_packs(S, 860, 230, 1000, 200, "ffa")
    stats_panel(S, 60, 456, 1800, 488, [3, 4, 1, 2], 7, names=FFA_NAME)
    page_scrollbar(S, 0.0, 0.62)
    game_over_buttons(S)
    return "16-08-game-over-ffa", S


def game_over_rr():
    S = Svg("16.8 (10.8)", "Game over, round robin", "Osprey won in round 9; the placings of eight beside the best packs, the charts below, as the free-for-all (Q279, Q284); the screen scrolls")
    game_over_head(S, "Osprey wins the match")
    placings_table(S, 60, 200, 1000, "rr", row_h=30)
    best_packs(S, 1080, 200, 780, 334, "rr")
    stats_panel(S, 60, 556, 1800, 388, [5, 2, 1, 8, 6, 3, 7, 4], 9, legend_rows=2, last=RR_LAST)
    page_scrollbar(S, 0.0, 0.55)
    game_over_buttons(S)
    return "16-08-game-over-rr", S


FFA_ROUND_WINNERS = [None, 1, 3, None, None, 4, None]  # one army left, or several at the battle clock's end
RR_ROUND_WINNERS = [  # each board's winner per round; 0 a draw; None no board
    [5, 2, 0, 8], [1, 6, 5, 3], [2, 5, 8, 0], [5, 1, 6, 2], [5, 2, 0, 5],
    [8, 5, 2, 1], [5, 1, 2, None], [2, 5, None, None], [5, None, None, None],
]


def kind_damage(S, x, y, w, h, players, names, rounds):
    S.panel(x, y, w, h, rx=6)
    S.text(x + 24, y + 38, "Damage by unit kind", 22)
    S.text(x + 270, y + 38, "by round", 13, MUTED)
    bx, by = x + 24, y + 56
    for i, team in enumerate(players):
        bw = 46 + text_width(names[team], 13) + 16
        if bx + bw > x + w - 24:  # the row of player buttons wraps
            bx, by = x + 24, by + 40
        S.rect(bx, by, bw, 32, RAISED, stroke=TEXT if team == ME else LINE, sw=2 if team == ME else 1, rx=4)
        S.bg = RAISED
        tag(S, bx + 12, by + 21, team, names[team], 13, TEXT)
        if team == ME:
            icon_check(S, bx + bw - 14, by - 2, 9, TEXT)
        S.bg = PANEL
        bx += bw + 8
    y += by - (y + 56)
    data = [(k, v[:rounds]) for k, v in mm.KIND_DAMAGE]
    top = max(v for _k, vals in data for v in vals if v)
    cw, chh = min(82, (w - 220) / rounds - 6), 36
    gx = x + 170
    for i, (kind, vals) in enumerate(data):
        ry = y + 110 + i * (chh + 8)
        unit(S, x + 38, ry + chh / 2, kind, ME, min(KINDS[kind][0] * 0.8, 12), 0)
        S.text(x + 60, ry + chh / 2 + 5, kind, 13, TEXT)
        for r, v in enumerate(vals):
            cx = gx + r * (cw + 6)
            S.rect(cx, ry, cw, chh, BG, rx=2)
            if v:
                bh = max(chh * v / top, 2)
                S.rect(cx + 8, ry + chh - bh, cw - 16, bh, TEXT)
    for r in range(rounds):
        S.text(gx + r * (cw + 6) + cw / 2, y + 110 + len(data) * (chh + 8) + 14, str(r + 1), 13, MUTED, anchor="middle")
    S.bg = BG


def game_over_lower(mode):
    title = "free-for-all" if mode == "ffa" else "round robin"
    S = Svg("16.8 (10.8)", f"Game over, {title}, scrolled down", "the lower part of the screen: the Rounds panel and the damage by unit kind of the duel, kept below the charts (Q286); the buttons stay")
    # the bottom of the match statistics, scrolled up out of view
    teams, names, n = ([3, 4, 1, 2], FFA_NAME, 7) if mode == "ffa" else ([5, 2, 1, 8, 6, 3, 7, 4], NAME, 9)
    sh = 488 if mode == "ffa" else 388
    stats_panel(S, 60, 128 - sh, 1800, sh, teams, n, legend_rows=1 if mode == "ffa" else 2, names=names, last=None if mode == "ffa" else RR_LAST)
    y, h = 150, 794
    if mode == "ffa":
        x, w = 60, 520
        S.panel(x, y, w, h, rx=6)
        S.text(x + 24, y + 38, "Rounds", 22)
        S.text(x + 24, y + 72, "Round", 13, MUTED)
        S.text(x + 110, y + 72, "Winner", 13, MUTED)
        for i, wnr in enumerate(FFA_ROUND_WINNERS):
            ry = y + 108 + i * 40
            S.text(x + 24, ry, str(i + 1), 16)
            if wnr:
                tag(S, x + 110, ry, wnr, FFA_NAME[wnr])
            else:
                S.text(x + 110, ry, "Time ran out", 16, MUTED)
        S.bg = BG
        kind_damage(S, 600, y, 1260, h, [1, 2, 3, 4], FFA_NAME, 7)
    else:
        x, w = 60, 900
        S.panel(x, y, w, h, rx=6)
        S.text(x + 24, y + 38, "Rounds", 22)
        S.text(x + 24, y + 72, "Round", 13, MUTED)
        for b in range(4):
            S.text(x + 110 + b * 196, y + 72, f"Board {b + 1} winner", 13, MUTED)
        for i, row in enumerate(RR_ROUND_WINNERS):
            ry = y + 108 + i * 60
            S.text(x + 24, ry, str(i + 1), 16)
            for b, wnr in enumerate(row):
                cx = x + 110 + b * 196
                if wnr is None:
                    continue
                if wnr == 0:
                    S.text(cx, ry, "Draw", 16, MUTED)
                else:
                    tag(S, cx, ry, wnr, NAME[wnr])
        S.bg = BG
        kind_damage(S, 980, y, 880, h, [1, 5, 2, 8, 6, 3, 7, 4], NAME, 9)
    page_scrollbar(S, 0.45, 0.55)
    game_over_buttons(S)
    return f"16-08-game-over-{mode}-lower", S


# ------------------------------------------------------------------ main

SCREENS = [
    lobby, build_ffa, build_rr, battle_ffa, battle_rr, result_ffa, result_rr,
    game_over_ffa, lambda: game_over_lower("ffa"), game_over_rr, lambda: game_over_lower("rr"),
]


def main():
    failures = []
    report = ["# Contrast check of the second milestone's mockups", "", "Written by `make_mockups_16.py`; do not edit by hand. Ratios by the WCAG formula; the palette's own pairs are in [contrast.md](contrast.md).", ""]
    report += ["| Mockup | Text colour | Surface | Smallest size | Ratio | Rule | Result |", "| --- | --- | --- | --- | --- | --- | --- |"]
    for make in SCREENS:
        name, S = make()
        with open(os.path.join(HERE, name + ".svg"), "w") as fh:
            fh.write(S.render())
        smallest = {}
        for fg, bg, size in S.pairs:
            smallest[(fg, bg)] = min(size, smallest.get((fg, bg), 999))
        for (fg, bg), size in sorted(smallest.items()):
            ratio = contrast(fg, bg)
            need = 3.0 if size >= 24 else 4.5
            ok = ratio >= need
            if not ok:
                failures.append(f"{name}: {fg} on {bg} at {size}px is {ratio:.1f}")
            report.append(f"| `{name}` | `{fg}` | `{bg}` | {size} | {ratio:.1f} : 1 | {need:g} : 1 | {'pass' if ok else 'FAIL'} |")
    with open(os.path.join(HERE, "contrast-16.md"), "w") as fh:
        fh.write("\n".join(report) + "\n")
    if failures:
        print("CONTRAST FAILURES:")
        for line in failures:
            print("  " + line)
        sys.exit(1)
    print(f"OK: {len(SCREENS)} mockups written, every text pair passes")


if __name__ == "__main__":
    main()
