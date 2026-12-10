#!/usr/bin/env python3
"""Writes the screen mockups as SVG and checks their contrast.

    python3 context/design/mockups/make_mockups.py          # writes *.svg and contrast.md
    node context/design/mockups/render_png.js               # renders each *.svg to a 1,920 x 1,080 PNG

One function per screen of SPECS.md section 10. The scenario is the same in
every image: Kestrel (seat 0, entry 1, the local player) against Halcyon
(seat 1, entry 2), round 3, wall layout "Two pillars".
"""

import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mocklib import *  # noqa: E402,F403

HERE = os.path.dirname(os.path.abspath(__file__))
ME, FOE = 1, 2
ME_NAME, FOE_NAME = "Kestrel", "Halcyon"
_rng = random.Random(7)
INVITE = "mg1" + "".join(_rng.choice("abcdefghijklmnopqrstuvwxyz234567") for _ in range(52))


def invite_code(S, x, y):
    """The invite code as the old prototype drew its room code: large, monospace, in the
    accent colour, on an underline (sections 10.2 and 10.3). y is the text baseline."""
    w = S.text(x, y, INVITE, 22, ACCENT, mono=True)
    S.line(x, y + 12, x + w + 14, y + 12, ACCENT, 2)


TIER_STRIPE = {1: MUTED, 2: ACCENT, 3: "#E8B84A"}  # section 12.12
HINTS = "Drag: move · R: rotate · Delete: sell · G: grid · Ctrl+Z: undo · Wheel: zoom"


def tag(S, x, y, team, name, size=16, colour=TEXT):
    """Swatch and name; y is the text baseline. Returns the x after the name."""
    sw = 20 if size >= 16 else 16
    swatch(S, x, y - sw + 3, team, sw)
    return x + sw + 8 + S.text(x + sw + 8, y, name, size, colour)


def label_value(S, x, y, label, value, vsize=22):
    w = S.text(x, y, label, 13, MUTED)
    return x + w + 8 + S.text(x + w + 8, y, value, vsize, TEXT)


def chip(S, x, y, text, colour=TEXT, icon=None, size=16, anchor="start"):
    """A line of text on a small panel, for text that sits over the arena."""
    w = text_width(text, size) + 24 + (26 if icon else 0)
    if anchor == "middle":
        x -= w / 2
    S.rect(x, y, w, 34, PANEL, stroke=DIVIDER, rx=4)
    tx = x + 12
    if icon == "cross":
        icon_cross(S, tx, y + 10, 14, WARN, 2.5)
        tx += 26
    elif icon == "check":
        icon_check(S, tx, y + 8, 16)
        tx += 26
    S.text(tx, y + 23, text, size, colour, bg=PANEL)
    return w


def banner(S, cx, text):
    """The reserved line at the top centre of a match screen (10.1)."""
    chip(S, cx, 64, text, anchor="middle")


# ---------------------------------------------------------------- 10.2


def main_menu():
    S = Svg("10.2", "Main menu and the Join panel", "Join panel open, the invite filled in from the clipboard, focus on Connect")
    x = 160
    for i, kind in enumerate(KINDS):
        neutral_unit(S, x + 14 + i * 44, 170, kind, KINDS[kind][0] * 0.8, MUTED)
    S.text(x, 270, "Mech Game Dev", 72, TEXT)
    # the message line under the title is empty in this state
    for i, name in enumerate(["Host match", "Join match", "Play against the AI", "Settings", "Quit"]):
        button(S, x, 350 + i * 68, 360, 52, name, align="left")
    S.text(x, 730, "Display name", 13, MUTED)
    field(S, x, 742, 360, 44, ME_NAME)
    S.text(W - 24, H - 24, "Version 0.1.0", 13, MUTED, anchor="end")

    px, py, pw, ph = 720, 330, 960, 330
    S.panel(px, py, pw, ph, outline=True, rx=6)
    S.text(px + 32, py + 52, "Join match", 22)
    S.text(px + 32, py + 100, "Invite code", 13, MUTED)
    invite_code(S, px + 32, py + 146)
    button(S, px + 788, py + 112, 120, 48, "Paste")
    # message line of the panel: empty until a connection fails (section 7.3)
    button(S, px + 32, py + 240, 200, 52, "Connect", "primary", focus=True)
    button(S, px + 252, py + 240, 160, 52, "Cancel")
    return "10-02-main-menu", S


# ---------------------------------------------------------------- 10.11 (shared)


CHAT_LINES = [(FOE, FOE_NAME, "hi, good luck"), (ME, ME_NAME, "you too"), (FOE, FOE_NAME, "two pillars again?"), (ME, ME_NAME, "random picked it last time, I liked it")]


def chat_open(S, x, y, w, h, typed="nice shields", focus=True, title=True):
    S.panel(x, y, w, h, outline=True, rx=6)
    yy = y + 34
    if title:
        S.text(x + 16, yy, "Chat", 22)
        yy += 36
    tag(S, x + 16, yy, ME, ME_NAME)
    yy += 38
    tag(S, x + 16, yy, FOE, FOE_NAME)
    mute_button(S, x + w - 56, yy - 22)
    yy += 22
    S.line(x + 16, yy, x + w - 16, yy, DIVIDER)
    my = y + h - 76 - (len(CHAT_LINES) - 1) * 30
    for team, name, text in CHAT_LINES:
        nx = tag(S, x + 16, my, team, name, 13, MUTED)
        S.text(nx + 8, my, text, 16)
        my += 30
    field(S, x + 16, y + h - 56, w - 32, 40, typed or "Type a message", focus=focus, placeholder=not typed)
    S.bg = BG


def chat_closed(S, x, y, lines):
    """New messages at the lower left: swatch, name and text (10.11, closed)."""
    for i, (team, name, text) in enumerate(lines):
        w = text_width(name, 13) + text_width(text, 16) + 16 + 8 + 8 + 24
        yy = y - (len(lines) - 1 - i) * 40
        S.rect(x, yy, w, 34, PANEL, stroke=DIVIDER, rx=4)
        S.bg = PANEL
        nx = tag(S, x + 12, yy + 23, team, name, 13, MUTED)
        S.text(nx + 8, yy + 23, text, 16)
    S.bg = BG


# ---------------------------------------------------------------- 10.3


def lobby():
    S = Svg("10.3", "Lobby", "host's view, online, both seats filled, the other player ready, the host not yet")
    button(S, 40, 32, 120, 40, "Leave")
    S.text(200, 62, "Lobby", 22)
    x = 200
    S.text(x, 128, "Invite code", 13, MUTED)
    invite_code(S, x, 170)
    S.text(x, 206, "Share this code", 13, MUTED)
    button(S, x + 756, 140, 100, 44, "Copy")
    icon_check(S, x + 876, 153, 16)
    S.text(x + 902, 168, "Copied to clipboard", 16, GOOD)

    S.text(x, 248, "Players", 22)
    for i, (team, name, host, ready) in enumerate([(ME, ME_NAME, True, False), (FOE, FOE_NAME, False, True)]):
        y = 264 + i * 68
        S.panel(x, y, 1040, 60, rx=4)
        S.text(x + 20, y + 37, f"Seat {i + 1}", 13, MUTED)
        nx = tag(S, x + 90, y + 37, team, name)
        if host:
            S.text(nx + 14, y + 37, "host", 13, MUTED)
        if ready:
            icon_check(S, x + 880, y + 21, 18)
            S.text(x + 910, y + 37, "READY", 16, GOOD)
        else:
            S.text(x + 910, y + 37, ". . .", 16, MUTED)
        S.bg = BG

    S.text(x, 460, "Match settings", 22)
    S.text(x, 508, "Terrain walls", 16)
    chooser(S, x + 240, 486, 300, 36, "Two pillars")
    S.text(x, 560, "Draft/ban", 16)
    toggle(S, x + 240, 538, True)

    S.text(x, 648, "Team colour and pattern", 22)
    for n in range(1, 9):
        sx = x + (n - 1) * 130
        swatch(S, sx, 668, n, 56)
        S.text(sx, 746, TEAMS[n][0], 13, TEXT)
        if n == ME:
            S.rect(sx - 5, 663, 66, 66, "none", stroke=TEXT, sw=2, rx=3)
            icon_check(S, sx, 754, 12, TEXT)
            S.text(sx + 18, 766, "yours", 13, TEXT)
        elif n == FOE:
            icon_padlock(S, sx, 753, 11, MUTED)
            S.text(sx + 18, 766, "taken", 13, MUTED)

    button(S, x, 860, 200, 56, "Ready", focus=True)
    button(S, x + 224, 860, 220, 56, "Start match", "disabled", note="Waiting for all players to be ready")
    button(S, x + 880, 860, 160, 56, "Settings")

    chat_open(S, 1340, 232, 520, 684, typed="", focus=False)
    return "10-03-lobby", S


# ---------------------------------------------------------------- 10.4

ROLE = {
    "Chaff": "Swarm, melee", "Skirmisher": "Swarm, bullet", "Scout": "Swarm, bullet", "Sniper": "Ranged, laser",
    "Striker": "Ranged, bullet", "Bruiser": "Frontline, melee, splash", "Sentinel": "Frontline, melee, splash",
    "Ranger": "Ranged, laser", "Dragoon": "Frontline, bullet", "Berserker": "Swarm, melee, splash",
    "Interceptor": "Support, bullet, shoots down rockets", "Artillery": "Ranged, rocket, splash", "Shield": "Support, melee, barrier",
}


def draft_ban():
    S = Svg("10.4", "Draft/ban", "choosing: one kind banned, focus on a second card")
    S.text(W / 2, 110, "Choose up to 2 kinds to ban", 22, anchor="middle")
    S.text(W / 2, 156, "0:18", 32, anchor="middle")
    cw, ch, gap, x0 = 200, 172, 16, 212
    rows = {1: 214, 2: 446, 3: 678}
    col = {1: 0, 2: 0, 3: 0}
    for name, kind, r_, c_, cost in PACKS:
        tier = cost // 100
        if col[tier] == 0:
            S.text(x0, rows[tier] - 12, f"Tier {tier}", 13, MUTED)
        x, y = x0 + col[tier] * (cw + gap), rows[tier]
        col[tier] += 1
        S.panel(x, y, cw, ch, rx=6)
        banned = name == "Skirmishers"
        neutral_unit(S, x + cw / 2, y + 66, kind, KINDS[kind][0] * 2.2, MUTED if banned else TEXT)
        S.text(x + cw / 2, y + 134, name, 16, anchor="middle")
        if banned:
            icon_cross(S, x + cw / 2 - 34, y + 32, 68, WARN, 6)
            S.text(x + cw / 2, y + 156, "BANNED", 13, WARN, anchor="middle")
        else:
            S.text(x + cw / 2, y + 156, f"Tier {tier}", 13, MUTED, anchor="middle")
        if name == "Berserkers":
            focus_ring(S, x, y, cw, ch, 6)
        S.bg = BG
    S.panel(x0, 884, 1496, 52, rx=4)
    S.text(x0 + 20, 916, "Berserker", 16)
    S.text(x0 + 130, 916, "Swarm, melee, splash   ·   HP 1,000   ·   Damage 200   ·   Range 60   ·   1.0 attacks per second   ·   Pack of 3   ·   200 gold", 16, MUTED)
    S.bg = BG
    S.text(x0, 992, "Your bans: 1 / 2", 22)
    button(S, x0 + 1496 - 240, 960, 240, 52, "Confirm bans")
    return "10-04-draft-ban", S


# ---------------------------------------------------------------- 10.5

BUILD_VIEW = (300, 40, 1220, 1000)  # with the pack panel showing
BUILD_VIEW_WIDE = (300, 40, 1620, 1000)  # nothing selected: the panel is hidden and the view grows
HIDDEN = {"Skirmishers", "Berserkers", "Interceptors", "Dragoons"}  # banned in this match


def top_bar_build(S, timer, gold, packs, army):
    S.panel(0, 0, W, 40)  # the bars are one line high (section 10.1)
    S.text(24, 26, "Round 3", 16)
    x = label_value(S, 130, 26, "Build time", timer, 16)
    x = label_value(S, x + 44, 26, "Gold", gold, 16)
    x = label_value(S, x + 44, 26, "Packs", packs, 16)
    label_value(S, x + 44, 26, "Army value", army, 16)
    x = tag(S, 1400, 26, ME, ME_NAME)
    S.text(x + 10, 26, "2,602 LP", 16)
    x = tag(S, 1660, 26, FOE, FOE_NAME)
    S.text(x + 10, 26, "2,868 LP", 16)
    S.bg = BG


def shop(S, disabled=()):
    S.panel(0, 40, 300, H - 40)
    S.text(20, 92, "Shop", 22)
    y = 112
    last = 0
    for name, kind, rows, cols, cost in PACKS:
        if name in HIDDEN:
            continue
        tier = cost // 100
        if tier != last:
            S.text(20, y + 22, f"Tier {tier}", 13, MUTED)
            S.text(280, y + 22, f"{cost} gold each", 13, MUTED, anchor="end")
            y += 32
            last = tier
        off = name in disabled
        if off:
            S.rect(12.5, y + 0.5, 275, 55, "none", stroke=DIVIDER, rx=4, dash="4 3")
            bg = PANEL
        else:
            S.rect(12, y, 276, 56, RAISED, stroke=LINE, rx=4)
            bg = RAISED
        # the tier stripe of the old prototype; the tier heading names the tier too
        S.rect(12, y + 1, 4, 54, TIER_STRIPE[tier], opacity=0.5 if off else None)
        unit(S, 44, y + 28, kind, ME, min(KINDS[kind][0] * 0.95, 16), opacity=0.5 if off else None)
        S.text(72, y + 24, name, 16, MUTED if off else TEXT, bg=bg)
        n = rows * cols
        S.text(72, y + 44, disabled[name] if off else (f"{n} units" if n > 1 else "1 unit"), 13, MUTED, bg=bg)
        S.text(276, y + 24, str(cost), 16, MUTED if off else TEXT, anchor="end", bg=bg)
        y += 64
    S.bg = BG


def toolbar(S, right=1520):
    S.panel(300, 1040, right - 300, 40)
    for i, name in enumerate(["Undo", "Grid", "Rotate", "Sell"]):
        button(S, 316 + i * 112, 1044, 100, 32, name)
    S.text(316 + 4 * 112 + 8, 1065, HINTS, 13, MUTED)
    button(S, right - 16 - 180, 1044, 180, 32, "Lock in", "primary")
    S.bg = BG


def stat(S, x, y, label, value, base=None):
    S.text(x, y, label, 13, MUTED)
    w = S.text(x + 96, y, value, 16)
    if base:
        S.text(x + 96 + w + 6, y, base, 13, MUTED)


TECHS_STRIKER = [
    ("Range", "Attack range +40.", "owned"),
    ("Armour", "Armour +30.", "buy"),
    ("Hardened Frame", "Maximum HP x 6/5.", "buy"),
    ("High-Caliber", "Damage x 23/20.", "buy"),
    ("Rapid Fire", "Attacks per second +0.4.", "buy"),
    ("Armour Pierce", "Its projectiles ignore armour.", "buy"),
]


def pack_panel(S):
    x, w = 1520, 400
    S.panel(x, 40, w, H - 40)
    unit(S, x + 40, 92, "Striker", ME, 14)
    S.text(x + 68, 100, "Strikers", 22)
    S.text(x + 164, 100, "3 units", 13, MUTED)
    rows = [("HP", "600", None, "Damage", "220", None), ("Range", "240", "base 200", "Attacks/s", "1.5", None), ("Move speed", "120", None, "Armour", "0", None)]
    for i, (a, b, c, d, e, g) in enumerate(rows):
        stat(S, x + 24, 142 + i * 28, a, b, c)
        stat(S, x + 220, 142 + i * 28, d, e, g)
    S.line(x + 24, 216, x + w - 24, 216, DIVIDER)
    S.text(x + 24, 244, "Statistics", 16)
    S.text(x + 268, 244, "Last round", 13, MUTED, anchor="end")
    S.text(x + w - 24, 244, "Match", 13, MUTED, anchor="end")
    for i, (a, b, c) in enumerate([("Damage dealt", "1,980", "3,740"), ("Damage soaked", "1,210", "1,800"), ("Kills", "7", "12")]):
        S.text(x + 24, 272 + i * 26, a, 13, MUTED)
        S.text(x + 268, 272 + i * 26, b, 16, anchor="end")
        S.text(x + w - 24, 272 + i * 26, c, 16, anchor="end")
    S.line(x + 24, 344, x + w - 24, 344, DIVIDER)
    S.text(x + 24, 374, "Techs for Striker", 16)
    y = 390
    for name, effect, state in TECHS_STRIKER:
        S.rect(x + 16, y, w - 32, 96, RAISED, stroke=LINE, rx=4)
        S.bg = RAISED
        S.text(x + 32, y + 30, name, 16)
        S.text(x + 32, y + 54, effect, 13, MUTED)
        if state == "owned":
            icon_check(S, x + 32, y + 68, 14)
            S.text(x + 54, y + 81, "Owned", 13, GOOD)
        else:
            S.text(x + 32, y + 81, "400 gold", 13, TEXT)
            S.bg = RAISED
            S.rect(x + w - 32 - 88, y + 50, 88, 34, PANEL, stroke=TEXT, rx=4)
            S.text(x + w - 32 - 44, y + 73, "Buy", 16, TEXT, anchor="middle", bg=PANEL)
        y += 104
    S.bg = BG


def build_field(S, placing=False):
    # the camera's start (section 10.12): the focus is the centre of the local deploy zone, zoomed to the zone fit
    rect = BUILD_VIEW_WIDE if placing else BUILD_VIEW
    v = View(rect, (CENTRE_X / 2, ARENA_H / 2), View.fit(rect, 0, CENTRE_X, 0, ARENA_H))
    arena(S, v)
    for pack, wx, wy, rnd in [("Chaff", 545, 660, 1), ("Scouts", 600, 1020, 1), ("Artillery", 700, 830, 2)]:
        draw_pack(S, v, pack, wx, wy, FOE, facing=180, label=rnd)
    sel = draw_pack(S, v, "Strikers", 240, 740, ME, label=1)
    draw_pack(S, v, "Rangers", 70, 960, ME, label=2)
    draw_pack(S, v, "Bruisers", 340, 900, ME, "movable", label=3)
    if placing:
        draw_pack(S, v, "Sentinels", 280, 1120, ME, "movable", label=3)
        draw_pack(S, v, "Chaff", 85, 1000, ME, ghost=True, invalid=True)
    else:
        selection_outline(S, *sel)
    end_arena(S)
    return v


def build(placing=False):
    if placing:
        S = Svg("10.5", "Build", "placing: the ghost of a Chaff pack on an invalid spot (warning colour and a cross), two packs bought, tier 3 too dear, nothing selected so the pack panel is hidden")
        top_bar_build(S, "0:27", "200", "2 / 3", "800")
        shop(S, disabled={"Artillery": "Not enough gold", "Shields": "Not enough gold"})
        build_field(S, True)
        toolbar(S, W)
    else:
        S = Svg("10.5", "Build", "planning: a locked pack selected (brackets), the pack bought this round marked as movable (outline and ground tint)")
        top_bar_build(S, "0:41", "400", "1 / 3", "600")
        shop(S)
        build_field(S)
        pack_panel(S)
        toolbar(S)
    chat_closed(S, 316, 990, [(FOE, FOE_NAME, "two pillars again?")])
    return ("10-05-build-placing" if placing else "10-05-build"), S


# ---------------------------------------------------------------- 10.6

BATTLE_VIEW = (0, 40, W, 1000)


def top_bar_battle(S, clock, me_units, foe_units):
    S.panel(0, 0, W, 40)
    S.text(24, 26, "Round 3", 16)
    label_value(S, 130, 26, "Battle clock", clock, 16)
    x = tag(S, 1400, 26, ME, ME_NAME)
    S.text(x + 10, 26, "2,602 LP", 16)
    x = tag(S, 1660, 26, FOE, FOE_NAME)
    S.text(x + 10, 26, "2,868 LP", 16)
    S.bg = BG
    # the counts of living units sit at the lower left of the arena view (section 10.6)
    x = tag(S, 16, 1024, ME, ME_NAME, 13, MUTED)
    x += 8 + S.text(x + 8, 1024, me_units, 16)
    x = tag(S, x + 36, 1024, FOE, FOE_NAME, 13, MUTED)
    S.text(x + 8, 1024, foe_units, 16)


def status_row(S, tick="690"):
    S.panel(0, 1040, W, 40)
    icon_check(S, 24, 1051, 16)
    S.text(50, 1066, f"In sync (tick {tick})", 16)
    x = 1180
    S.text(x, 1066, "Speed", 13, MUTED)
    for i, sp in enumerate(["1x", "2x", "4x"]):
        button(S, x + 56 + i * 64, 1044, 56, 32, sp, "chosen" if sp == "2x" else "normal")
    icon_check(S, x + 56 + 64 + 40, 1046, 9, TEXT)
    S.text(x + 264, 1066, "Your choice: 2x.  In use: 1x.  Halcyon chose 1x.", 16)
    S.bg = BG


def battle_field(S, ended=False, card=True):
    # the whole field (camera.recentre, section 10.12): the focus is the arena's centre, zoomed to the arena fit
    v = View(BATTLE_VIEW, (CENTRE_X, ARENA_H / 2), View.fit(BATTLE_VIEW, 0, ARENA_W, 0, ARENA_H))
    arena(S, v, zone=False)
    rnd = random.Random(3)
    s = v.s

    def u(kind, team, wx, wy, hp=1.0, facing=None, flash=False):
        x, y = v.p(wx, wy)
        r = KINDS[kind][0] * s
        unit(S, x, y, kind, team, r, facing if facing is not None else (0 if team == ME else 180), lighten=flash)
        if hp < 1:
            health_bar(S, x, y, r, hp)
        return x, y, r

    def death(wx, wy, kind):
        x, y = v.p(wx, wy)
        r = KINDS[kind][0] * s
        icon_cross(S, x - r, y - r, 2 * r, DEATH, max(r / 4, 1.5))

    def dmg(x, y, r, n, rise=0):
        S.text(x, y - r * 1.5 - max(r / 4, 3) - 8 - rise, n, 16, TEXT, anchor="middle", bg=GROUND, halo=INK)

    # the barrier of the two Shields: a ring at its radius, a second arc for its remaining HP
    shields = [(615, 790, 0.66), (615, 920, 1.0 if ended else 0.4)]
    for wx, wy, frac in shields:
        x, y = v.p(wx, wy)
        R = 80 * s
        S.circle(x, y, R, stroke=TEAMS[FOE][1], sw=1.5, dash="3 5")
        import math as _m
        a = 2 * _m.pi * frac
        ex, ey = x + (R + 5) * _m.sin(a), y - (R + 5) * _m.cos(a)
        S.path(f"M{f(x)} {f(y - R - 5)} A{f(R + 5)} {f(R + 5)} 0 {1 if frac > 0.5 else 0} 1 {f(ex)} {f(ey)}", stroke=TEXT, sw=3)

    foe_chaff = [(492 + rnd.uniform(0, 62), 728 + rnd.uniform(0, 228)) for _ in range(11)]
    if ended:
        for i, (wx, wy) in enumerate(foe_chaff[:6]):
            u("Chaff", FOE, 400 - i * 9 + rnd.uniform(-20, 20), 740 + i * 42, facing=180 + rnd.uniform(-30, 30))
        u("Shield", FOE, 615, 790, 0.67)
        u("Shield", FOE, 615, 920)
        u("Artillery", FOE, 730, 780)
        u("Artillery", FOE, 730, 890)
        u("Sniper", FOE, 775, 1000)
        end_arena(S)
        return v

    # the local army (bottom): Sentinels and Bruisers in front, Strikers and Rangers behind
    sen = u("Sentinel", ME, 440, 755, 0.34, facing=12)
    u("Sentinel", ME, 445, 835, 0.62, facing=-8)
    u("Bruiser", ME, 435, 908, 0.81, facing=20)
    bru = u("Bruiser", ME, 422, 970, 0.45, facing=-15, flash=True)
    u("Striker", ME, 355, 732, facing=8)
    stk = u("Striker", ME, 348, 880, 0.7, facing=-4)
    u("Ranger", ME, 280, 830, facing=10)
    u("Ranger", ME, 286, 960, facing=-12)
    death(352, 800, "Striker")
    death(290, 895, "Ranger")
    # the other army (top)
    for wx, wy in foe_chaff:
        u("Chaff", FOE, wx, wy, facing=180 + rnd.uniform(-35, 35))
    for wx, wy in [(528, 660), (542, 686), (526, 710), (545, 1020)]:
        u("Scout", FOE, wx, wy, 0.57 if wy == 326 else 1.0)
    fb = u("Bruiser", FOE, 490, 938, 0.52, facing=170)
    u("Bruiser", FOE, 538, 990, 0.9, facing=195)
    sh = u("Shield", FOE, 615, 790, 0.67)
    u("Shield", FOE, 615, 920)
    u("Artillery", FOE, 740, 780)
    u("Artillery", FOE, 740, 890)
    u("Sniper", FOE, 780, 1000)
    for wx, wy, k in [(524, 732, "Scout"), (500, 752, "Scout"), (482, 812, "Chaff"), (478, 865, "Chaff"), (472, 890, "Chaff"), (468, 950, "Chaff")]:
        death(wx, wy, k)

    # projectiles (12.9): bullets are dots, lasers lines, rockets diamonds, tinted with the team colour
    oc, bc = TEAMS[ME][1], TEAMS[FOE][1]
    for wx, wy in [(400, 740), (445, 748), (410, 882), (466, 890)]:
        x, y = v.p(wx, wy)
        S.circle(x, y, 2 * s, oc)
    for wx, wy in [(360, 838), (385, 952)]:
        x, y = v.p(wx, wy)
        S.line(x, y, x + 3, y - 12 * s, oc, 1.5 * s, cap="butt")
    for wx, wy in [(625, 784), (540, 872)]:
        x, y = v.p(wx, wy)
        S.path(f"M{f(x)} {f(y + 4 * s)} L{f(x + 2 * s)} {f(y)} L{f(x)} {f(y - 4 * s)} L{f(x - 2 * s)} {f(y)} Z", fill=bc, stroke=INK, sw=1)
    x, y = v.p(640, 970)
    S.line(x, y, x - 4, y + 12 * s, bc, 1.5 * s)
    for wx, wy in [(520, 740), (512, 960)]:
        x, y = v.p(wx - 40, wy + 4)
        S.circle(x, y, 2 * s, bc)
    # a splash ring where a shell just landed, at the Artillery's splash radius of 45
    x, y = v.p(430, 780)
    S.circle(x, y, 45 * s, stroke=TEXT, sw=1.5)
    # damage numbers (the setting is on in this image)
    dmg(*sen, "390")
    dmg(*bru, "135", 4)
    dmg(*fb, "160")
    dmg(*stk, "100", 8)

    if card:
        cx, cy = sh[0] + 34, sh[1] - 150
        S.path(f"M{f(sh[0] + 8)} {f(sh[1] - 26)} L{f(cx + 20)} {f(cy + 132)}", stroke=MUTED, sw=1)
        S.panel(cx, cy, 330, 132, outline=True, rx=6)
        unit(S, cx + 28, cy + 30, "Shield", FOE, 13, 180)
        S.text(cx + 52, cy + 37, "Shield", 22)
        tag(S, cx + 200, cy + 36, FOE, FOE_NAME, 13, MUTED)
        S.text(cx + 16, cy + 68, "HP 870 of 1,300", 16)
        S.text(cx + 170, cy + 68, "Barrier 1,640 of 2,500", 13, MUTED)
        S.text(cx + 16, cy + 94, "This round", 13, MUTED)
        S.text(cx + 16, cy + 116, "dealt 120   ·   soaked 2,930   ·   kills 0", 16)
        S.bg = BG
    end_arena(S)
    return v


def battle():
    S = Svg("10.6", "Battle", "fighting, in sync, a unit hovered; drawn with Health bars on \"when damaged\" and Damage numbers on")
    battle_field(S)
    top_bar_battle(S, "1:07", "8 units", "22 units")
    status_row(S)
    chat_closed(S, 16, 958, [(FOE, FOE_NAME, "nice wall of Sentinels")])
    return "10-06-battle", S


# ---------------------------------------------------------------- 10.7


DAMAGE_ROWS = [  # owner, kind, damage of each pack of that kind
    (FOE, "Artillery", [5850]),
    (ME, "Striker", [2010, 1110]),
    (FOE, "Chaff", [2460]),
    (ME, "Sentinel", [1980]),
    (ME, "Ranger", [1870]),
    (FOE, "Bruiser", [1640]),
    (ME, "Bruiser", [1290]),
    (FOE, "Sniper", [800]),
]


def round_result():
    S = Svg("10.7", "Round result", "a verified round: no status line; the damage chart; the countdown is running, focus on Continue")
    battle_field(S, ended=True)
    top_bar_battle(S, "0:38", "0 units", "11 units")
    status_row(S, "1,560")
    x, y, w, h = 580, 110, 760, 800
    S.panel(x, y, w, h, outline=True, rx=6)
    S.text(x + 32, y + 46, "Round 3 result", 16, MUTED)
    nx = tag(S, x + 32, y + 92, FOE, FOE_NAME, 16)
    S.text(nx + 10, y + 94, "wins the round", 28)
    S.line(x + 32, y + 120, x + w - 32, y + 120, DIVIDER)
    for hd in (("Before", 420), ("Change", 560), ("After", 700)):
        S.text(x + hd[1], y + 150, hd[0], 13, MUTED, anchor="end")
    tag(S, x + 32, y + 184, ME, ME_NAME)
    S.text(x + 420, y + 184, "2,602", 16, anchor="end")
    S.text(x + 560, y + 184, "-730", 16, anchor="end")
    S.text(x + 700, y + 184, "1,872", 22, anchor="end")
    S.text(x + 60, y + 208, "survivors worth 730", 13, MUTED)
    tag(S, x + 32, y + 250, FOE, FOE_NAME)
    S.text(x + 420, y + 250, "2,868", 16, anchor="end")
    S.text(x + 560, y + 250, "no change", 16, MUTED, anchor="end")
    S.text(x + 700, y + 250, "2,868", 22, anchor="end")
    S.line(x + 32, y + 282, x + w - 32, y + 282, DIVIDER)
    S.text(x + 32, y + 322, "Damage this round", 16)
    top = max(sum(p) for _o, _k, p in DAMAGE_ROWS)
    bar_x, bar_w = x + 230, 380
    for i, (owner, kind, packs) in enumerate(DAMAGE_ROWS):
        ry = y + 346 + i * 40
        swatch(S, x + 32, ry + 6, owner, 20)
        unit(S, x + 78, ry + 16, kind, owner, min(KINDS[kind][0] * 0.9, 13), 0)
        S.text(x + 102, ry + 22, kind, 16)
        bx = bar_x
        for dmg in packs:
            seg = bar_w * dmg / top - (2 if len(packs) > 1 else 0)
            pattern_fill(S, bx, ry + 6, seg, 20, owner)
            bx += seg + 4
        S.text(x + w - 44, ry + 22, f"{sum(packs):,}", 16, anchor="end")
    scrollbar(S, x + w - 26, y + 346, 316, 0.0, 0.8)
    button(S, x + 32, y + h - 88, 240, 56, "Continue", "primary", focus=True)
    S.text(x + 296, y + h - 54, "Next round in 0:03", 16, MUTED)
    S.bg = BG
    return "10-07-round-result", S


# ---------------------------------------------------------------- 10.8


ARMY = {ME: [200, 400, 800, 1300, 1700, 2300, 2900, 3500, 4200], FOE: [200, 500, 1100, 1500, 2000, 2400, 3000, 3400, 3900]}
TECH = {ME: [0, 33, 20, 24, 29, 26, 25, 28, 26], FOE: [0, 0, 0, 12, 9, 17, 14, 19, 17]}
KIND_DAMAGE = [  # the local player's kinds, damage dealt per round (None: not yet bought)
    ("Striker", [1320, 1980, 3120, 2740, 0, 3410, 3960, 4480, 5210]),
    ("Sentinel", [None, None, 1980, 2210, 0, 2650, 2380, 3040, 2870]),
    ("Ranger", [None, 1410, 1870, 2260, 0, 2590, 3170, 2930, 3620]),
    ("Bruiser", [None, None, 1290, 1730, 0, 1540, 2110, 2460, 2380]),
    ("Artillery", [None, None, None, None, 0, 2900, 4350, 5800, 6250]),
    ("Shield", [None, None, None, None, None, None, 240, 180, 300]),
]


def line_chart(S, x, y, w, h, title, series, top, unit_label, ticks):
    S.text(x, y - 14, title, 16)
    px0, px1, py0, py1 = x + 44, x + w - 8, y + 8, y + h - 24
    for t in ticks:
        ty = py1 - (py1 - py0) * t / top
        S.line(px0, ty, px1, ty, DIVIDER)
        S.text(px0 - 8, ty + 4, f"{t:,}{unit_label}", 13, MUTED, anchor="end")
    n = 9
    for i in range(n):
        S.text(px0 + (px1 - px0) * i / (n - 1), y + h - 4, str(i + 1), 13, MUTED, anchor="middle")
    for team, values in series.items():
        col = TEAMS[team][1]
        pts = [(px0 + (px1 - px0) * i / (n - 1), py1 - (py1 - py0) * v / top) for i, v in enumerate(values)]
        d = "M" + " L".join(f"{f(a)} {f(b)}" for a, b in pts)
        S.path(d, stroke=col, sw=2, extra='stroke-dasharray="7 5"' if team == FOE else "")
        for a, b in pts:
            if team == ME:
                S.circle(a, b, 4.5, col, stroke=INK, sw=1)
            else:
                S.rect(a - 4, b - 4, 8, 8, col, stroke=INK, sw=1)


def chart_legend(S, x, y):
    for i, (team, name) in enumerate(((ME, ME_NAME), (FOE, FOE_NAME))):
        lx = x + i * 190
        col = TEAMS[team][1]
        S.line(lx, y - 5, lx + 34, y - 5, col, 2, dash="7 5" if team == FOE else None)
        if team == ME:
            S.circle(lx + 17, y - 5, 4.5, col, stroke=INK, sw=1)
        else:
            S.rect(lx + 13, y - 9, 8, 8, col, stroke=INK, sw=1)
        tag(S, lx + 44, y, team, name, 13, TEXT)


def game_over():
    S = Svg("10.8", "Game over", "decided on life points, every round verified (so nothing says so), the other player has asked for a rematch")
    banner(S, W / 2, "Halcyon wants a rematch")
    S.text(W / 2, 140, "Match over", 22, MUTED, anchor="middle")
    S.text(W / 2, 208, "You win", 64, anchor="middle")
    w = text_width("Halcyon reached 0 LP in round 9", 16) + 28
    tag(S, W / 2 - w / 2, 250, FOE, "Halcyon reached 0 LP in round 9")

    y, h = 290, 590
    x = 60
    S.panel(x, y, 330, h, rx=6)
    S.text(x + 24, y + 38, "Rounds", 22)
    S.text(x + 24, y + 72, "Round", 13, MUTED)
    S.text(x + 110, y + 72, "Winner", 13, MUTED)
    winners = [ME, FOE, FOE, ME, None, ME, ME, ME, ME]
    for i, wnr in enumerate(winners):
        ry = y + 108 + i * 40
        S.text(x + 24, ry, str(i + 1), 16)
        if wnr:
            tag(S, x + 110, ry, wnr, ME_NAME if wnr == ME else FOE_NAME)
        else:
            S.text(x + 110, ry, "Draw", 16, MUTED)
    S.bg = BG
    x = 410
    S.panel(x, y, 430, h, rx=6)
    S.text(x + 24, y + 38, "Best packs of the match", 22)
    best = [("Most damage dealt", FOE, "Artillery", FOE_NAME, "21,450"), ("Most damage soaked", ME, "Sentinels", ME_NAME, "18,900"), ("Most kills", ME, "Strikers", ME_NAME, "64")]
    for i, (lab, team, pack, who, val) in enumerate(best):
        ry = y + 100 + i * 120
        S.text(x + 24, ry, lab, 13, MUTED)
        unit(S, x + 44, ry + 42, PACK[pack][1], team, 16, 0)
        S.text(x + 80, ry + 38, pack, 22)
        tag(S, x + 80, ry + 66, team, who, 13, MUTED)
        S.text(x + 406, ry + 44, val, 28, anchor="end")
    S.bg = BG
    x, w = 860, 1000
    S.panel(x, y, w, h, rx=6)
    S.text(x + 24, y + 38, "Match statistics", 22)
    chart_legend(S, x + 560, y + 36)
    line_chart(S, x + 24, y + 96, 460, 190, "Army value", ARMY, 4500, "", (0, 1500, 3000, 4500))
    line_chart(S, x + 516, y + 96, 460, 190, "Tech share", TECH, 40, "%", (0, 20, 40))
    gy = y + 340
    S.text(x + 24, gy, "Damage by unit kind", 16)
    S.text(x + 250, gy, "by round", 13, MUTED)
    S.bg = PANEL
    chooser(S, x + w - 24 - 240, gy - 24, 240, 34, ME_NAME)
    top = max(v for _k, vals in KIND_DAMAGE for v in vals if v)
    cw, chh = 82, 30
    gx = x + 170
    for i, (kind, vals) in enumerate(KIND_DAMAGE):
        ry = gy + 22 + i * (chh + 6)
        unit(S, x + 38, ry + chh / 2, kind, ME, min(KINDS[kind][0] * 0.8, 12), 0)
        S.text(x + 60, ry + chh / 2 + 5, kind, 13, TEXT)
        for r, v in enumerate(vals):
            cx = gx + r * (cw + 6)
            S.rect(cx, ry, cw, chh, BG, rx=2)
            if v:
                bh = max(chh * v / top, 2)
                S.rect(cx + 8, ry + chh - bh, cw - 16, bh, TEXT)
    for r in range(9):
        S.text(gx + r * (cw + 6) + cw / 2, gy + 22 + len(KIND_DAMAGE) * (chh + 6) + 12, str(r + 1), 13, MUTED, anchor="middle")
    S.bg = BG
    bx = 60
    for i, name in enumerate(["Rematch", "Save match file", "Settings", "Main menu"]):
        button(S, bx + i * 340, 908, 300, 56, name, "primary" if i == 0 else "normal", focus=i == 0)
    return "10-08-game-over", S


# ---------------------------------------------------------------- 10.9

BINDINGS = [
    ("Pan camera up", "W"), ("Pan camera down", "S"), ("Pan camera left", "A"), ("Pan camera right", "D"),
    ("Rotate camera left", "Q"), ("Rotate camera right", "E"), ("Zoom in", "="), ("Zoom out", "-"),
    ("Recentre camera", "Home"), ("Reset camera rotation", "End"), ("Rotate pack", "F"), ("Sell pack", "Delete"),
    ("Undo", "Ctrl+Z"), ("Show or hide grid", "G"), ("Next pack", "."), ("Previous pack", ","),
]


def settings():
    S = Svg("10.9", "Settings and display modes", "Controls page, one key binding changed and not yet applied, focus on its Change button")
    S.text(80, 92, "Settings", 22)
    for i, name in enumerate(["Display", "Controls", "Interface", "Network", "Logging"]):
        y = 140 + i * 56
        if name == "Controls":
            S.rect(80, y, 240, 48, RAISED, stroke=TEXT, sw=2, rx=4)
            S.rect(80, y, 6, 48, TEXT)
            S.text(108, y + 31, name, 16, TEXT, bg=RAISED)
            icon_dot(S, 296, y + 24, ACCENT)
        else:
            S.text(108, y + 31, name, 16, MUTED)
    x, y, w, h = 360, 120, 1300, 800
    S.panel(x, y, w, h, rx=6)
    S.text(x + 32, y + 46, "Controls", 22)
    S.text(x + 32, y + 86, "Action", 13, MUTED)
    S.text(x + 420, y + 86, "First key", 13, MUTED)
    S.text(x + 820, y + 86, "Second key", 13, MUTED)
    ry = y + 100
    for name, key in BINDINGS:
        changed = name == "Rotate pack"
        S.text(x + 32, ry + 28, name, 16)
        if changed:
            icon_dot(S, x + 250, ry + 22, ACCENT)
            S.text(x + 262, ry + 27, "changed", 13, ACCENT)
        for col, k in ((420, key), (820, None)):
            S.rect(x + col, ry + 4, 130, 34, BG, stroke=LINE, rx=4)
            S.text(x + col + 65, ry + 27, k or "none", 16, TEXT if k else MUTED, anchor="middle", bg=BG, mono=bool(k))
            button(S, x + col + 142, ry + 4, 96, 34, "Change", focus=changed and col == 420)
            button(S, x + col + 250, ry + 4, 80, 34, "Clear", "normal" if k else "disabled")
        ry += 43
    scrollbar(S, x + w - 22, y + 100, 688, 0.0, 0.52)
    S.bg = BG
    button(S, 360, 948, 200, 52, "Reset this page")
    button(S, 580, 948, 200, 52, "Reset everything")
    button(S, 1260, 948, 190, 52, "Apply", "primary")
    button(S, 1470, 948, 190, 52, "Back")
    return "10-09-settings", S


# ---------------------------------------------------------------- 10.10


def escape_menu():
    S = Svg("10.10", "Escape menu", "open over the Build screen in an online match, focus on Resume")
    top_bar_build(S, "0:31", "400", "1 / 3", "600")
    shop(S)
    build_field(S)
    pack_panel(S)
    toolbar(S)
    S.rect(0, 0, W, H, BG, opacity=0.72)
    x, y, w, h = 730, 300, 460, 470
    S.panel(x, y, w, h, outline=True, rx=6)
    S.text(x + 40, y + 60, "Menu", 22)
    for i, name in enumerate(["Resume", "Settings", "Surrender", "Leave match"]):
        button(S, x + 40, y + 92 + i * 72, w - 80, 56, name, focus=i == 0, align="left")
    S.line(x + 40, y + 392, x + w - 40, y + 392, DIVIDER)
    S.text(x + 40, y + 428, "Build timer still running: 0:31", 16, MUTED)
    S.bg = BG
    return "10-10-escape-menu", S


# ---------------------------------------------------------------- 10.11


def chat():
    S = Svg("10.11", "Chat", "open over the Battle screen, focus in the input field")
    battle_field(S, card=False)
    top_bar_battle(S, "1:07", "8 units", "22 units")
    status_row(S)
    chat_open(S, 16, 566, 500, 424)  # above the unit counts
    return "10-11-chat", S


# ---------------------------------------------------------------- look sheet


def look_sheet():
    S = Svg("12.6 and 12.9", "Look sheet: team entries and unit shapes", "reference sheet, not a screen; as decided on 2026-12-10")
    S.rect(0, 0, W, H, GROUND)
    S.bg = GROUND
    S.text(40, 52, "Look sheet: unit shapes (12.9) and team entries (12.6) on the arena ground", 22)
    x = 60
    S.text(40, 96, "The 13 kinds, three times their size, in entries 1 and 2. Below each: true size at 1.0 and 1.5 pixels per arena unit (the Build and Battle mockups).", 13, MUTED)
    for kind, (r, _shape) in KINDS.items():
        cx = x + max(r * 3, 44)
        unit(S, cx, 172, kind, 1, r * 3)
        unit(S, cx, 312, kind, 2, r * 3)
        S.text(cx, 400, kind, 13, TEXT, anchor="middle")
        S.text(cx, 418, f"radius {r}", 13, MUTED, anchor="middle")
        unit(S, cx - 34, 452, kind, 1, r * 1.0)
        unit(S, cx + 34, 452, kind, 2, r * 1.0)
        unit(S, cx - 34, 512, kind, 1, r * 1.5)
        unit(S, cx + 34, 512, kind, 2, r * 1.5)
        x += max(r * 6, 88) + 30
    S.text(40, 584, "The eight team entries: swatch, then a Bruiser at 2 pixels per unit: Team patterns \"normal\", \"bold\", and \"normal\" turned 60 degrees. The pattern turns with the unit; no two differ by direction alone.", 13, MUTED)
    for n in range(1, 9):
        bx = 50 + (n - 1) * 232
        swatch(S, bx, 604, n, 40)
        S.text(bx + 52, 622, f"{n}  {TEAMS[n][0]}", 16)
        names = {"crosshatch": "cross-hatch", "band": "one band"}
        S.text(bx + 52, 642, names.get(TEAMS[n][2], TEAMS[n][2]), 13, MUTED)
        unit(S, bx + 30, 700, "Bruiser", n, 30)
        unit(S, bx + 100, 700, "Bruiser", n, 30, bold=True)
        unit(S, bx + 170, 700, "Bruiser", n, 30, facing=60)
    S.text(40, 778, "No two kinds are the same shape turned: Sentinel and Ranger, Sniper and Interceptor, at 0, 22 and 45 degrees.", 13, MUTED)
    for j, kind in enumerate(("Sentinel", "Ranger", "Sniper", "Interceptor")):
        bx = 60 + j * 230
        for i, a in enumerate((0, 22, 45)):
            unit(S, bx + 30 + i * 64, 836, kind, 1, 24 if kind == "Sentinel" else 20, a)
        S.text(bx + 94, 890, kind, 13, TEXT, anchor="middle")
    S.text(1010, 778, "Thin shapes keep their outline in every pattern: the rim in the team colour (entries 2, 5, 6, 7).", 13, MUTED)
    for j, kind in enumerate(("Sniper", "Interceptor", "Skirmisher", "Scout")):
        for i, team in enumerate((2, 5, 6, 7)):
            unit(S, 1040 + j * 220 + i * 48, 836, kind, team, 14 if kind == "Skirmisher" else 18, facing=i * 25)
        S.text(1040 + j * 220 + 72, 890, kind, 13, TEXT, anchor="middle")
    S.text(40, 940, "Health bar: full outline above half, notched below half.", 13, MUTED)
    unit(S, 100, 1030, "Bruiser", 2, 26)
    health_bar(S, 100, 1030, 26, 0.8)
    unit(S, 220, 1030, "Bruiser", 2, 26)
    health_bar(S, 220, 1030, 26, 0.3)
    S.text(450, 940, "Projectiles at 1.5 pixels per unit: bullet, laser, rocket.", 13, MUTED)
    for i, team in enumerate((1, 2)):
        c = TEAMS[team][1]
        bx = 480 + i * 140
        S.circle(bx, 1024, 3, c)
        S.line(bx + 40, 1033, bx + 40, 1015, c, 2.25)
        S.path(f"M{bx + 80} {1030} L{bx + 83} {1024} L{bx + 80} {1018} L{bx + 77} {1024} Z", fill=c, stroke=INK, sw=1)
    S.text(840, 940, "Build marks: a locked pack (no mark), a pack that can still be moved, the selection, an invalid ghost.", 13, MUTED)
    v = View((840, 960, 800, 110), (0, 0), 1.2)
    draw_pack(S, v, "Strikers", -15, -260, 1)
    draw_pack(S, v, "Strikers", -15, -120, 1, "movable")
    sel = draw_pack(S, v, "Strikers", -15, 20, 1)
    selection_outline(S, *sel)
    draw_pack(S, v, "Strikers", -15, 160, 1, ghost=True, invalid=True)
    S.text(1560, 940, "Mute button: off, and muted.", 13, MUTED)
    S.rect(1560, 990, 200, 64, PANEL, rx=4)
    S.bg = PANEL
    mute_button(S, 1590, 1006)
    mute_button(S, 1680, 1006, muted=True)
    S.bg = GROUND
    return "12-look-sheet", S


# ---------------------------------------------------------------- main

SCREENS = [main_menu, lobby, draft_ban, build, lambda: build(True), battle, round_result, game_over, settings, escape_menu, chat, look_sheet]

# Section 12.12's list of pairs for R11.8, checked here for the palette itself.
PALETTE_PAIRS = (
    [(n, c, b, 4.5) for n, c in (("Text", TEXT), ("Muted text", MUTED), ("Accent", ACCENT), ("Focus ring", FOCUS), ("Warning", WARN), ("Success", GOOD)) for b in (BG, PANEL, RAISED)]
    + [("Text on the accent fill", INK, ACCENT, 4.5)]
    + [("Tier 3 stripe", TIER_STRIPE[3], RAISED, 3)]
    + [(f"Team {n} {TEAMS[n][0]}", TEAMS[n][1], b, 3.0) for n in TEAMS for b in (GROUND, BG, PANEL, RAISED)]
    + [("Walls", WALL, GROUND, 3.0), ("Deploy-zone line", ZONE, GROUND, 3.0), ("Control outline", LINE, PANEL, 3.0), ("Control outline", LINE, BG, 3.0)]
)


def main():
    failures = []
    report = ["# Contrast check of the mockups", "", "Written by `make_mockups.py`; do not edit by hand. Ratios by the WCAG formula.", ""]
    report += ["## Text in each mockup (R11.3)", "", "Every text colour on the surface it is drawn on. The rule is 4.5 : 1, or 3 : 1 for text of 24 pixels or more.", "", "| Mockup | Text colour | Surface | Smallest size | Ratio | Rule | Result |", "| --- | --- | --- | --- | --- | --- | --- |"]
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
    report += ["", "## The palette (section 12.12's pairs, and the control outline the mockups add)", "", "| What | Colour | On | Ratio | Rule | Result |", "| --- | --- | --- | --- | --- | --- |"]
    for what, fg, bg, need in PALETTE_PAIRS:
        ratio = contrast(fg, bg)
        ok = ratio >= need
        if not ok:
            failures.append(f"palette: {what} {fg} on {bg} is {ratio:.2f}")
        report.append(f"| {what} | `{fg}` | `{bg}` | {ratio:.1f} : 1 | {need:g} : 1 | {'pass' if ok else 'FAIL'} |")
    with open(os.path.join(HERE, "contrast.md"), "w") as fh:
        fh.write("\n".join(report) + "\n")
    if failures:
        print("CONTRAST FAILURES:")
        for line in failures:
            print("  " + line)
        sys.exit(1)
    print(f"OK: {len(SCREENS)} mockups written, every text and palette pair passes")


if __name__ == "__main__":
    main()
