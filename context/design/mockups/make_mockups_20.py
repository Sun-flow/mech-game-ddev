#!/usr/bin/env python3
"""Writes the mockups of the reinforcement cards' screens (SPECS.md 20.10) as SVG.

    python3 context/design/mockups/make_mockups_20.py       # writes 20-*.svg and contrast-20.md
    node context/design/mockups/render_png.js 20-           # renders those SVGs to PNG

Package 71. Unlike the earlier mockups, each image is drawn over a picture of
the game as built (`20-base/`, version 0.6.1 with packages 54 to 60 merged),
so only what the cards add is drawn here. Card names, costs, first rounds and
texts are read from the tables of section 20.4, never typed here.
Where a look could go two ways, a second image (suffix -b) shows the other.
"""

import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import mocklib  # noqa: E402
from mocklib import *  # noqa: E402,F403

mocklib.FONT = "Ubuntu, 'Ubuntu Light', Inter, 'DejaVu Sans', sans-serif"
KINDS["Echo"] = (10, "echo")
KINDS["Seeder"] = (10, "dome")
_shape_path = mocklib.shape_path


def shape_path(shape, r):
    if shape == "echo":  # a ring with a filled centre
        i, c = r * 0.78, r * 0.45
        ring = lambda q, s: f"M{f(-q)} 0 A{f(q)} {f(q)} 0 1 {s} {f(q)} 0 A{f(q)} {f(q)} 0 1 {s} {f(-q)} 0 Z"  # noqa: E731
        return ring(r, 0) + " " + ring(i, 1) + " " + ring(c, 0)
    if shape == "dome":
        return f"M{f(-r)} {f(r * 0.4)} A{f(r)} {f(r)} 0 0 1 {f(r)} {f(r * 0.4)} Z"
    return _shape_path(shape, r)


mocklib.shape_path = shape_path

ME, FOE = 1, 2
ME_NAME, FOE_NAME = "Kestrel", "Anvil"
PLURAL = {p[1]: p[0] for p in PACKS}
PLURAL.update({"Echo": "Echoes", "Seeder": "Seeders"})
TIER2 = ["Striker", "Bruiser", "Sentinel", "Ranger", "Dragoon", "Berserker", "Interceptor", "Echo", "Seeder"]
CATEGORIES = ["Unit drops", "Kind upgrades", "Economy", "Deployment", "Army-wide", "Variants", "Tech and veterancy"]


# ------------------------------------------------------------------ the cards, from SPECS.md 20.4


def read_cards():
    spec = open(os.path.join(HERE, "..", "..", "..", "SPECS.md"), encoding="utf-8").read()
    part = spec[spec.index("### 20.4 The cards"): spec.index("### 20.5 Unit drops")]
    cards, category, head = {}, None, None
    for line in part.splitlines():
        m = re.match(r"\*\*([^*]+)\*\*", line)
        if m:
            category = m.group(1)
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if cells[0] == "#":
            head = cells
        elif cells[0].isdigit():
            row = dict(zip(head, cells))
            name = re.sub(r" \(template.*\)", "", row["Name"])
            cost = row["Cost"]
            cards[name] = {
                "name": name, "category": category, "text": row["Text"], "round": int(row["First round"]),
                "cost": "Free" if cost == "free" else cost if cost.isdigit() else "by packs",
                "kind": row.get("Kind"), "template": category == "Kind upgrades" or "(template" in row["Name"],
                "again": row.get("Again") == "yes",
            }
    assert len(cards) == 72, len(cards)
    return cards


CARDS = read_cards()


def card(name, kind=None, cost=None):
    c = dict(CARDS[name])
    c["kind"] = kind or c["kind"]
    c["title"] = f"{name} {PLURAL[kind]}" if kind and c["template"] else name
    if cost is not None:
        c["cost"] = cost
    return c


# ------------------------------------------------------------------ pieces


def base(S, name):
    """The picture of the built game the image is drawn over."""
    S.add(f'<image href="20-base/{name}.png" x="0" y="0" width="{W}" height="{H}"/>')


def crop(S, name, sx, sy, w, h, x, y):
    """A part of a base picture, moved."""
    S.add(f'<svg x="{f(x)}" y="{f(y)}" width="{f(w)}" height="{f(h)}" viewBox="{f(sx)} {f(sy)} {f(w)} {f(h)}">'
          f'<image href="20-base/{name}.png" x="0" y="0" width="{W}" height="{H}"/></svg>')


def wrap(s, size, width):
    lines, cur = [], ""
    for word in s.split():
        trial = (cur + " " + word).strip()
        if text_width(trial, size) > width and cur:
            lines.append(cur)
            cur = word
        else:
            cur = trial
    return lines + [cur]


def paragraph(S, x, y, s, size, width, fill=TEXT, lead=None):
    lines = wrap(s, size, width)
    for i, ln in enumerate(lines):
        S.text(x, y + i * (lead or size + 4), ln, size, fill)
    return y + len(lines) * (lead or size + 4)


def category_icon(S, x, y, category, s=14, col=TEXT):
    """One icon per category, in the text colour."""
    sw = 1.7
    P = lambda d: S.path(d, stroke=col, sw=sw, extra='stroke-linecap="round" stroke-linejoin="round"')  # noqa: E731
    a = lambda u, v: f"{f(x + u * s)} {f(y + v * s)}"  # noqa: E731
    if category == "Unit drops":  # an arrow down onto a line
        P(f"M{a(.5, 0)} L{a(.5, .68)} M{a(.2, .4)} L{a(.5, .7)} L{a(.8, .4)} M{a(.08, 1)} L{a(.92, 1)}")
    elif category == "Kind upgrades":  # two chevrons up
        P(f"M{a(.12, .5)} L{a(.5, .12)} L{a(.88, .5)} M{a(.12, .92)} L{a(.5, .54)} L{a(.88, .92)}")
    elif category == "Economy":  # a coin
        S.circle(x + s / 2, y + s / 2, s * .46, "none", col, sw)
        P(f"M{a(.5, .28)} L{a(.5, .72)}")
    elif category == "Deployment":  # a flag
        P(f"M{a(.2, 1)} L{a(.2, .04)} L{a(.9, .28)} L{a(.2, .55)}")
    elif category == "Army-wide":  # three units
        for u, v in ((.5, .2), (.18, .78), (.82, .78)):
            S.circle(x + u * s, y + v * s, s * .17, col)
    elif category == "Variants":  # a drop
        P(f"M{a(.5, .02)} L{a(.82, .5)} A{f(s * .36)} {f(s * .36)} 0 1 1 {a(.18, .5)} Z")
    else:  # Tech and veterancy: a diamond with a centre
        P(f"M{a(.5, 0)} L{a(1, .5)} L{a(.5, 1)} L{a(0, .5)} Z")
        S.circle(x + s / 2, y + s / 2, s * .13, col)


def category_line(c):
    """The category, and the kind's name where the title does not hold it."""
    return c["category"] + (f" \u00b7 {PLURAL[c['kind']]}" if c["kind"] and not c["template"] else "")


def tile_width(c):
    return 46 if c["kind"] else 26


def held_tile(S, x, y, c, team=ME, hover=False, h=26):
    """A held card's tile: the icon of its category, after the kind's shape for a card about one kind."""
    w = tile_width(c)
    was = S.bg
    S.rect(x + .5, y + .5, w - 1, h - 1, RAISED, stroke=TEXT if hover else LINE, sw=1, rx=4)
    lx = x + 13
    if c["kind"]:
        unit(S, x + 13, y + h / 2, c["kind"], team, 8)
        lx = x + 32
    category_icon(S, lx - 7, y + h / 2 - 7, c["category"])
    S.bg = was
    return w


def held_row(S, x, y, cards, team=ME, hover=None):
    for i, c in enumerate(cards):
        x += held_tile(S, x, y, c, team, hover == i) + 3
    return x


def held_width(cards):
    return sum(tile_width(c) + 3 for c in cards)


def card_face(S, x, y, w, h, c, state="plain", focus=False, team=ME):
    """An offered card. state: plain, taken, asking (clicked, its choice still open), faded (cannot be paid)."""
    was = S.bg
    faded = state == "faded"
    heavy = state in ("taken", "asking")
    if faded:
        S.add('<g opacity="0.5">')
    S.rect(x + .5, y + .5, w - 1, h - 1, RAISED, stroke=TEXT if heavy else LINE, sw=2 if heavy else 1, rx=5)
    S.bg = RAISED
    tx = x + 12
    if c["kind"]:
        unit(S, x + 20, y + 21, c["kind"], team, 9)
        tx = x + 36
    S.text(tx, y + 27, c["title"], 16)
    S.text(x + w - 12, y + 27, c["cost"], 16, anchor="end")
    S.text(x + 12, y + 48, category_line(c), 13, MUTED)
    if state == "taken":
        S.text(x + w - 12, y + 48, "Taken", 13, GOOD, anchor="end")
        icon_check(S, x + w - 12 - text_width("Taken", 13) - 18, y + 37, 12, GOOD)
    if state == "asking":
        S.text(x + w - 12, y + 48, "Choose below", 13, MUTED, anchor="end")
    paragraph(S, x + 12, y + 72, c["text"], 13, w - 24, TEXT, 17)
    if faded:
        S.add("</g>")
    if focus:
        focus_ring(S, x, y, w, h)
    S.bg = was


def skip_card(S, x, y, w, h, chosen=False, focus=False):
    was = S.bg
    S.rect(x + .5, y + .5, w - 1, h - 1, RAISED, stroke=TEXT if chosen else LINE, sw=2 if chosen else 1, rx=5)
    S.bg = RAISED
    if chosen:
        icon_check(S, x + w / 2 - 53, y + h / 2 - 9, 14, GOOD)
    S.text(x + w / 2 + (9 if chosen else 0), y + h / 2 + 5, "Skip \u00b7 +50", 16, anchor="middle")
    if focus:
        focus_ring(S, x, y, w, h)
    S.bg = was


CARD_H = 128


def offer_panel(S, cards, taken=None, faded=(), focus=None, ask=None, x=290, y=48, w=1620, note=None, locked=False, skipped=False):
    """The offer: heading, four cards in a row, Skip; `ask` draws the line for a choice and gives its height."""
    ask_h = ask(S, None, None, None) if ask else 0
    h = 40 + CARD_H + 12 + ask_h
    S.rect(x + .5, y + .5, w - 1, h - 1, PANEL, stroke=LINE, rx=6)
    S.bg = PANEL
    S.text(x + 12, y + 27, "Reinforcements", 22)
    S.text(x + 12 + text_width("Reinforcements", 22) + 14, y + 26, note or "Take one card, or skip.", 13, MUTED)
    d = -7
    S.path(f"M{f(x + w - 28)} {f(y + 20 - d / 2)} L{f(x + w - 21)} {f(y + 20 + d / 2)} L{f(x + w - 14)} {f(y + 20 - d / 2)}", stroke=TEXT, sw=2, extra='stroke-linecap="round" stroke-linejoin="round"')
    sw = 130
    cw = (w - 24 - sw - 4 * 10) / 4
    for i, c in enumerate(cards):
        cx = x + 12 + i * (cw + 10)
        card_face(S, cx, y + 40, cw, CARD_H, c, ("asking" if ask else "taken") if taken == i else "faded" if i in faded else "plain", focus == i)
    if locked:
        S.add('<g opacity="0.5">')
    skip_card(S, x + w - 12 - sw, y + 40, sw, CARD_H, chosen=skipped, focus=focus == "skip")
    if locked:
        S.add("</g>")
    if ask:
        ask(S, x + 12, y + 40 + CARD_H + 10, w - 24)
    S.bg = BG
    return h


def folded_tab(S, c, kind=None, x=290, y=48):
    """The offer folded: a tab naming the card taken."""
    label = c["name"] + (f": {PLURAL[kind]}" if kind else "")
    w = 12 + text_width("Reinforcements", 13) + 12 + 20 + text_width(label, 16) + 12 + text_width(c["cost"], 16) + 40
    S.rect(x + .5, y + .5, w, 33, PANEL, stroke=LINE, rx=6)
    S.bg = PANEL
    S.text(x + 12, y + 22, "Reinforcements", 13, MUTED)
    cx = x + 12 + text_width("Reinforcements", 13) + 12
    icon_check(S, cx, y + 11, 13, GOOD)
    S.text(cx + 20, y + 23, label, 16)
    S.text(cx + 20 + text_width(label, 16) + 12, y + 23, c["cost"], 16, MUTED)
    S.path(f"M{f(x + w - 26)} {f(y + 14)} L{f(x + w - 19)} {f(y + 21)} L{f(x + w - 12)} {f(y + 14)}", stroke=TEXT, sw=2, extra='stroke-linecap="round" stroke-linejoin="round"')
    S.bg = BG


def top_bar(S, round_n, gold, packs, army, lp, held, sells=None, moves=None, beacon=None):
    """The Build screen's top bar with what the cards add: the sells and moves left, the Beacon button and the held cards."""
    S.rect(0, 0, W, 40, PANEL)
    S.bg = PANEL
    S.text(16, 26, f"Round {round_n}", 16)
    x = 99
    items = [("Gold", gold), ("Packs", packs), ("Army value", army)]
    if sells is not None:
        items.append(("Sell", sells))
    if moves is not None:
        items.append(("Move", moves))
    for label, value in items:
        S.text(x, 25, label, 13, MUTED)
        x += text_width(label, 13) + 8
        S.text(x, 26, value, 16)
        x += text_width(value, 16) + 24
    if beacon:
        w = 78
        S.rect(x + .5, 5.5, w, 29, BG if beacon == "pressed" else RAISED, stroke=TEXT if beacon == "pressed" else LINE, sw=2 if beacon == "pressed" else 1, rx=4)
        S.text(x + w / 2, 26, "Beacon", 16, anchor="middle", bg=BG if beacon == "pressed" else RAISED)
    crop(S, "build-r5", 1868, 0, 52, 40, 1868, 0)
    players = [(ME, ME_NAME, lp[0], held[0]), (FOE, FOE_NAME, lp[1], held[1])]
    x = 1858
    spots = []
    for team, name, pts, cards in reversed(players):
        x -= held_width(cards) + (4 if cards else 0)
        spots.append((x, cards, team))
        t = f"{name}  {pts} LP"
        x -= text_width(name, 16) + 8 + text_width(f"{pts} LP", 16) + 8
        S.text(x, 26, name, 16)
        S.text(x + text_width(name, 16) + 8, 26, f"{pts} LP", 16)
        x -= 24
        swatch(S, x, 12, team, 16)
        x -= 30
        del t
    out = {}
    for sx, cards, team in spots:
        out[team] = sx
        held_row(S, sx + 4, 7, cards, team)
    S.bg = BG
    return out


def hud_sell(S, pressed=False, left="1 / 1"):
    """The Sell button over the field, in its lower left corner, with stacked coins."""
    x, y, w, h = 290, 994, 122, 36
    fill = BG if pressed else RAISED
    S.rect(x + .5, y + .5, w - 1, h - 1, fill, stroke=TEXT if pressed else LINE, sw=2 if pressed else 1, rx=5)
    cx, rx, ry = x + 23, 9, 3.6
    for cy in (y + 24.5, y + 19, y + 13.5):  # three coins, the top one last
        S.add(f'<ellipse cx="{f(cx)}" cy="{f(cy)}" rx="{rx}" ry="{ry}" fill="{fill}" stroke="{TEXT}" stroke-width="1.6"/>')
    S.text(x + 42, y + 23, "Sell", 16, bg=fill)
    S.text(x + 42 + text_width("Sell", 16) + 10, y + 23, left, 13, MUTED, bg=fill)


def hint(S, s, warn=False, live=False, selling=False):
    """The toolbar's hint line, the toolbar's Sell renamed Refund, and the Sell button over the field."""
    hud_sell(S, selling)
    S.rect(212, 1040, 1500, 40, PANEL)
    S.bg = PANEL
    x = 220
    if live:  # a pack of this round is selected: Rotate and Refund can be used
        for bx, bw, label in ((140, 72, "Rotate"), (x, 76, "Refund")):
            S.rect(bx + .5, 1044.5, bw - 1, 31, RAISED, stroke=LINE, rx=4)
            S.text(bx + bw / 2, 1066, label, 16, anchor="middle", bg=RAISED)
    else:
        S.add('<g opacity="0.5">')
        S.rect(x + .5, 1044.5, 75, 31, RAISED, stroke=LINE, rx=4)
        S.text(x + 38, 1066, "Refund", 16, anchor="middle", bg=RAISED)
        S.add("</g>")
    S.text(x + 90, 1065, s, 13, WARN if warn else MUTED)
    S.bg = BG


HINT = "Click twice or drag: move \u00b7 R: rotate \u00b7 Z: refund \u00b7 X: sell \u00b7 G: grid \u00b7 Ctrl+Z: undo \u00b7 Right drag: pan \u00b7 Wheel: zoom"

# The picture's scale: the duel's 2,520 across fill 1,476 pixels.
PX = 1476 / 2520


def field_pack(S, pack, kind, n, x, y, label=None, mark=None, selected=False, team=ME, opacity=None, arrow=False):
    """A pack drawn over the picture. mark: None, "movable" (this round's), "moved" or "drop"."""
    r = KINDS[kind][0] * PX
    sp = 2.5 * r
    w, h = (n - 1) * sp + 2 * r + 10, 2 * r + 10
    if mark:
        S.rect(x - w / 2, y - h / 2, w, h, GOOD, opacity=0.16)
        S.rect(x - w / 2, y - h / 2, w, h, "none", stroke=GOOD, sw=2)
    for i in range(n):
        unit(S, x + (i - (n - 1) / 2) * sp, y, kind, team, r, opacity=opacity)
    if label:
        ly = y - h / 2 - 4
        tw = text_width(label, 13)
        S.text(x, ly, label, 13, MUTED, anchor="middle", bg=GROUND)
        if mark == "drop":  # the drop mark: the category's icon before the name
            category_icon(S, x - tw / 2 - 17, ly - 11, "Unit drops", 12, GOOD)
    if selected:
        selection_outline(S, x - w / 2, y - h / 2, w, h)
    return w, h


def range_circle(S, x, y, r):
    S.circle(x, y, r * PX, "none", TEXT, 1.2, dash="6 5")


# ------------------------------------------------------------------ the offer

OFFER = [card("Improved", "Ranger"), card("Line Drop"), card("Supply Line"), card("Opening Volley")]


def offer():
    S = Svg("20.10", "The offer on the Build screen", "Round 3 opens: four cards, nothing chosen yet; Gold gains the 50 of a skip once Skip is clicked")
    base(S, "build-r3")
    top_bar(S, 3, "600", "0 / 3", "700", ("2,490", "3,000"), (HELD5[0][:1], HELD5[1][:1]), sells="1 / 1")
    hint(S, HINT)
    offer_panel(S, OFFER)
    return "20-build-offer", S


def kinds_line(kinds, chosen=None, label="Choose a tier 2 kind", focus=None):
    def draw(S, x, y, w):
        if x is None:
            return 50
        S.text(x, y + 26, label, 16)
        x += text_width(label, 16) + 16
        for i, k in enumerate(kinds):
            tw = 34 + text_width(k, 16) + 12
            S.rect(x + .5, y + 3.5, tw, 33, RAISED, stroke=TEXT if chosen == k else LINE, sw=2 if chosen == k else 1, rx=4)
            unit(S, x + 18, y + 20, k, ME, 9)
            S.text(x + 34, y + 26, k, 16, bg=RAISED)
            if focus == i:
                focus_ring(S, x, y + 3, tw + 1, 34)
            x += tw + 8
        return 50
    return draw


def offer_kind():
    S = Svg("20.10", "A card that asks for a kind", "Line Drop clicked: the line under the row asks for a tier 2 kind; until one is chosen nothing is taken")
    base(S, "build-r3")
    top_bar(S, 3, "600", "0 / 3", "700", ("2,490", "3,000"), (HELD5[0][:1], HELD5[1][:1]), sells="1 / 1")
    hint(S, HINT)
    offer_panel(S, OFFER, taken=1, ask=kinds_line(TIER2, focus=4), note="Line Drop is taken once you choose a kind.")
    return "20-build-offer-kind", S


TECHS_ARTILLERY = [("Armour", "Armour"), ("Splash", "Splash radius"), ("Hardened Frame", "HP"), ("Overdrive", "Move speed"), ("Blast Radius", "Br"), ("Slow Shells", "Ss")]


def tech_line(S, x, y, w):
    if x is None:
        return 98
    kinds_line(["Artillery", "Shield"], chosen="Artillery", label="Choose a tier 3 kind")(S, x, y, w)
    y += 46
    S.text(x, y + 26, "Choose its tech", 16)
    x += text_width("Choose a tier 3 kind", 16) + 16
    for i, (name, _icon) in enumerate(TECHS_ARTILLERY):
        tw = 24 + text_width(name, 16)
        S.rect(x + .5, y + 3.5, tw, 33, RAISED, stroke=LINE, rx=4)
        S.text(x + 12, y + 26, name, 16, bg=RAISED)
        if i == 1:
            focus_ring(S, x, y + 3, tw + 1, 34)
            S.text(1896, y + 26, "Splash radius +15.", 13, MUTED, anchor="end")
        x += tw + 8
    return 98


# The duel's story, so that gold and offers add up. Kestrel: Reinforced Rangers (round 2, free), Opening Volley (3, free),
# Frost Bolts (4, 100), and in round 5 whichever card the image shows. Anvil: Swift Strikers (2, free), a skip, Drill (4, free), a skip.
# Gold counts the 50 of a skip only once Skip is clicked (R20.8).
HELD5 = ([card("Reinforced", "Ranger"), card("Opening Volley"), card("Frost Bolts")], [card("Swift", "Striker"), card("Drill")])
LP5 = ("1,158", "3,000")
OFFER5 = [card("Heavy Drop"), card("Mobile Command"), card("Command Beacon"), card("Line Drop")]


def offer_tech():
    S = Svg("20.10", "A card that asks for a kind and a tech", "Heavy Drop clicked, Artillery chosen: a second line asks for its tech, each named, the focused one with its text")
    base(S, "build-r5")
    top_bar(S, 5, "1,100", "0 / 3", "1,900", LP5, HELD5, sells="1 / 1")
    hint(S, HINT)
    offer_panel(S, OFFER5, taken=0, ask=tech_line, note="Heavy Drop is taken once you choose a kind and a tech.")
    return "20-build-offer-tech", S


OWN_R4 = [("Rangers", 1000, 620, 54, 20), ("Rangers", 880, 650, 54, 20), ("Bruisers", 960, 440, 44, 26), ("Strikers", 1220, 610, 54, 20),
          ("Sentinels", 1060, 385, 56, 26), ("Chaff", 1100, 420, 48, 26), ("Berserkers", 1290, 430, 66, 26)]


def offer_pack():
    S = Svg("20.10", "A card that asks for a pack", "Battlefield Promotion clicked: the packs that can be chosen are ringed on the field, the pointer on one of them")
    base(S, "build-r4")
    cards = [card("Drill"), card("Battlefield Promotion"), card("Frost Bolts"), card("Salvage Rights")]
    top_bar(S, 4, "800", "0 / 3", "1,300", ("1,970", "3,000"), (HELD5[0][:2], HELD5[1][:1]), sells="1 / 1")

    def ask(S, x, y, w):
        if x is None:
            return 34
        S.text(x, y + 18, "Choose a pack: click one of yours on the field.", 16)
        S.text(x + text_width("Choose a pack: click one of yours on the field.", 16) + 16, y + 18, "The keys of next and previous pack step through them, Enter chooses.", 13, MUTED)
        return 34

    for _n, x, y, w, h in OWN_R4:
        S.rect(x - w / 2 - 7, y - h / 2 - 17, w + 14, h + 23, "none", stroke=ACCENT, sw=2, rx=4, dash="7 4")
    n, x, y, w, h = OWN_R4[3]
    S.rect(x - w / 2 - 7, y - h / 2 - 17, w + 14, h + 23, ACCENT, opacity=0.25, rx=4)
    S.rect(x - w / 2 - 7, y - h / 2 - 17, w + 14, h + 23, "none", stroke=ACCENT, sw=3, rx=4)
    pointer(S, x + 12, y + 6)
    tip(S, x + 40, y + 16, "Strikers: level 1 to 2")
    offer_panel(S, cards, taken=1, ask=ask, note="Battlefield Promotion is taken once you choose a pack.")
    hint(S, HINT)
    return "20-build-offer-pack", S


def pointer(S, x, y):
    S.path(f"M{f(x)} {f(y)} L{f(x)} {f(y + 19)} L{f(x + 5)} {f(y + 15)} L{f(x + 9)} {f(y + 23)} L{f(x + 12)} {f(y + 21)} L{f(x + 8)} {f(y + 14)} L{f(x + 14)} {f(y + 13)} Z", fill=TEXT, stroke=INK, sw=1.2)


def tip(S, x, y, s):
    w = text_width(s, 13) + 16
    S.rect(x + .5, y + .5, w, 24, PANEL, stroke=LINE, rx=4)
    S.text(x + 8, y + 17, s, 13, bg=PANEL)


# ------------------------------------------------------------------ the info box

BX, BY, BW, BB = 1610, 760, 300, 1030  # the info box of the picture `build-r5-old`


def box_button(S, x, y, w, label, faded=False):
    S.rect(x + .5, y + .5, w - 1, 25, "none" if faded else RAISED, stroke=DIVIDER if faded else LINE, rx=4)
    S.text(x + w / 2, y + 18, label, 13, MUTED if faded else TEXT, anchor="middle", bg=PANEL if faded else RAISED)


def box_with_buttons(S, name, top, extra, buttons, variant=None):
    """The picture's info box, taller by a row of buttons under the heading's XP row, and a tile for the kind's variant."""
    y = top - extra
    S.rect(BX - 1, y - 1, BW + 2, BB - y + 2, GROUND if False else BG)
    S.rect(BX + .5, y + .5, BW - 1, BB - y - 1, PANEL, stroke=LINE, rx=6)
    S.bg = PANEL
    split = 335 - 260  # the box's heading, bar and XP row, in the picture
    crop(S, name, BX + 2, top + 2, BW - 4, split - 2, BX + 2, y + 2)
    by = y + split + 2
    bw = (BW - 20 - 8 * (len(buttons) - 1)) / len(buttons)
    for i, (label, faded) in enumerate(buttons):
        box_button(S, BX + 10 + i * (bw + 8), by, bw, label, faded)
    crop(S, name, BX + 2, top + split, BW - 4, BB - top - split - 2, BX + 2, by + 34)
    S.bg = BG
    return y, by + 34 - (top + split)


def stat_over(S, x, y, value, basev):
    S.rect(x, y - 15, 70, 20, PANEL)
    S.text(x, y, value, 16, bg=PANEL)
    S.text(x + text_width(value, 16) + 5, y, basev, 13, MUTED, bg=PANEL)


def drop():
    S = Svg("20.10", "A drop, the folded offer, and Refund and Sell on a pack of this round",
            "Line Drop taken with Dragoons; the offer folded after the first purchase; a pack bought this round selected")
    base(S, "build-r5-placed")
    held = (HELD5[0] + [card("Line Drop")], HELD5[1])
    top_bar(S, 5, "500", "2 / 3", "2,600", LP5, held, sells="1 / 1")
    folded_tab(S, card("Line Drop"), "Dragoon")
    field_pack(S, "Dragoons", "Dragoon", 4, 1460, 430, "Dragoons", "drop")
    selection_outline(S, 1304, 588, 52, 24)
    box_with_buttons(S, "box-striker", 760, 34, [("Refund \u00b7 200", False), ("Sell \u00b7 200", False)])
    hint(S, HINT, live=True)
    return "20-build-drop", S


def sell_and_move():
    S = Svg("20.10", "Sell on a pack of an earlier round, and moving one",
            "Mobile Command taken: the Artillery of round 4 was moved, its old place dashed; Rangers of round 1 selected, with stats after cards and the variant's tile; the tile of Frost Bolts hovered")
    base(S, "build-r5-old")
    held = (HELD5[0] + [card("Mobile Command")], HELD5[1])
    top_bar(S, 5, "200", "2 / 3", "2,400", LP5, held, sells="1 / 1", moves="0 / 1")
    folded_tab(S, card("Mobile Command"))
    # the moved pack: its old place, a line, and the pack where it stands now
    ox, oy, nx, ny = 1120, 710, 1500, 640
    S.rect(ox - 32, oy - 38, 64, 58, GROUND)
    S.rect(ox - 26, oy - 14, 52, 28, "none", stroke=ZONE, sw=1.5, dash="5 4")
    S.line(ox + 30, oy - 5, nx - 32, ny + 6, ZONE, 1.5, dash="3 5")
    field_pack(S, "Artillery", "Artillery", 2, nx, ny, "Artillery", "moved")
    # The Techs grid gains a second row for the variant's tile
    y, shift = box_with_buttons(S, "build-r5-old", 760, 34 + 40, [("Sell \u00b7 200", False)])
    ty = BB - 44
    S.rect(BX + 50, ty - 40, 245, 36, PANEL, opacity=0.5)
    S.rect(8, 894, 264, 104, PANEL, opacity=0.5)
    S.rect(BX + 10.5, ty + .5, 33, 33, RAISED, stroke=GOOD, rx=4)
    category_icon(S, BX + 19, ty + 9, "Variants", 16)
    S.text(BX + 52, ty + 14, "Frost Bolts", 13, bg=PANEL)
    S.text(BX + 52, ty + 29, "Card", 13, MUTED, bg=PANEL)
    stat_over(S, BX + 28, y + 106 + 6 + 36, "935", "850")
    # the variant's card, left of the box, where the picture has a tech's
    S.rect(1338, 900, 270, 138, BG)
    cx, cy, cw = BX - 312, BB - 84, 300
    S.rect(cx + .5, cy + .5, cw, 83, PANEL, stroke=LINE, rx=5)
    S.bg = PANEL
    S.text(cx + 10, cy + 23, "Frost Bolts", 16)
    S.text(cx + cw - 10, cy + 23, "Variant card", 13, MUTED, anchor="end")
    paragraph(S, cx + 10, cy + 46, CARDS["Frost Bolts"]["text"], 13, cw - 20, TEXT, 17)
    S.bg = BG
    hint(S, HINT)
    return "20-build-sell-move", S


PAID_R5 = [("Rangers", 1000, 620, 200), ("Rangers", 880, 650, 200), ("Bruisers", 960, 440, 200), ("Strikers", 1220, 610, 200), ("Sentinels", 1060, 385, 200),
           ("Chaff", 1100, 420, 100), ("Berserkers", 1290, 430, 200), ("Dragoons", 800, 440, 200), ("Chaff", 1200, 400, 100), ("Artillery", 1120, 710, 300)]


def sell_mode():
    S = Svg("20.10", "Sell pressed over the field", "Every pack of the player's shows the gold a sell returns; a click on one sells it; the pointer on the Bruisers")
    base(S, "build-r5")
    top_bar(S, 5, "1,100", "0 / 3", "1,900", LP5, HELD5, sells="1 / 1")
    S.rect(290.5, 48.5, 258, 33, PANEL, stroke=LINE, rx=6)
    S.bg = PANEL
    S.text(302, 70, "Reinforcements", 13, MUTED)
    S.text(406, 71, "Choose a card", 16)
    S.path("M522 62 L 529 69 L 536 62", stroke=TEXT, sw=2)
    S.bg = BG
    for name, x, y, paid in PAID_R5:
        hot = name == "Bruisers"
        if hot:
            S.rect(x - 34, y - 32, 68, 50, ACCENT, opacity=0.25, rx=4)
            S.rect(x - 34, y - 32, 68, 50, "none", stroke=ACCENT, sw=3, rx=4)
        cx, cy = x, y - 44
        if (name, x) == ("Sentinels", 1060):  # two packs close together: the values stand beside their names
            cx, cy = x - 50, y - 22
        elif (name, x) == ("Chaff", 1100):
            cx, cy = x + 42, y - 20
        tw = text_width(str(paid), 16) + 12
        S.rect(cx - tw / 2, cy - 11, tw, 22, PANEL, stroke=TEXT if hot else LINE, rx=4)
        S.text(cx, cy + 6, str(paid), 16, anchor="middle", bg=PANEL)
    pointer(S, 968, 448)
    hint(S, "Sell: click a pack to sell it for the gold above it \u00b7 Esc or X: stop", selling=True)
    return "20-build-sell-mode", S


def arrowheads(S, points, col, size=9, step=64, edge=INK, opacity=1):
    """Arrowheads along a path, pointing the way the units go."""
    for (x1, y1), (x2, y2) in zip(points, points[1:]):
        length = math.hypot(x2 - x1, y2 - y1)
        n = max(1, int((length - 40) / step))
        for k in range(1, n + 1):
            t = k / (n + 1)
            x, y = x1 + (x2 - x1) * t, y1 + (y2 - y1) * t
            a = math.degrees(math.atan2(y2 - y1, x2 - x1))
            S.add(f'<g transform="translate({f(x)} {f(y)}) rotate({f(a)})" opacity="{opacity}"><path d="M{f(-size * 1.3)} {f(-size * .9)} L {f(size * 1.5)} 0 L {f(-size * 1.3)} {f(size * .9)} L {f(-size * .5)} 0 Z" fill="{col}" stroke="{edge}" stroke-width="1.5"/></g>')


def chevrons(S, points, r, col, step=26, sw=9, opacity=0.2):
    """Whole chevrons across the band, pointing along each leg; the circles at the start and the bend stay plain."""
    last = len(points) - 2
    for i, ((x1, y1), (x2, y2)) in enumerate(zip(points, points[1:])):
        length = math.hypot(x2 - x1, y2 - y1)
        ux, uy = (x2 - x1) / length, (y2 - y1) / length
        cut = ""
        for j, (bx, by), sign in ((i - 1, (x1, y1), 1), (i + 1, (x2, y2), -1)):
            if 0 <= j <= last:  # where two legs overlap, each keeps the side nearer its own line
                (ox1, oy1), (ox2, oy2) = points[j], points[j + 1]
                ol = math.hypot(ox2 - ox1, oy2 - oy1)
                nx, ny = sign * (ux + (ox2 - ox1) / ol), sign * (uy + (oy2 - oy1) / ol)
                n = math.hypot(nx, ny) / 400
                nx, ny = nx / n, ny / n
                corners = ((bx - ny, by + nx), (bx + ny, by - nx), (bx + ny - nx, by - nx - ny), (bx - ny - nx, by + nx - ny))
                cut += '<polygon points="' + " ".join(f"{f(x)},{f(y)}" for x, y in corners) + '" fill="#000"/>'
        a = math.degrees(math.atan2(uy, ux))
        end = f'<circle cx="{f(length)}" cy="0" r="{f(r)}" fill="#fff"/>' if i == last else ""
        S.add(f'<mask id="leg{i}" maskUnits="userSpaceOnUse" x="0" y="0" width="1920" height="1080"><g transform="translate({f(x1)} {f(y1)}) rotate({f(a)})">'
              f'<rect x="0" y="{f(-r)}" width="{f(length)}" height="{f(2 * r)}" fill="#fff"/>{end}</g>{cut}</mask>')
        first = r * 1.12 + sw * .7
        stop = length - r - sw * .7 if i < last else length + r * .8
        # the arms run past the band's edge, so that the mask cuts them along it
        d, t = [], first
        while t <= stop:
            d.append(f"M {f(t - r * .6)} {f(-r * 1.2)} L {f(t)} 0 L {f(t - r * .6)} {f(r * 1.2)}")
            t += step
        S.add(f'<g mask="url(#leg{i})"><g transform="translate({f(x1)} {f(y1)}) rotate({f(a)})"><path d="{" ".join(d)}" fill="none" stroke="{col}" stroke-width="{sw}" opacity="{opacity}"/></g></g>')


def beacon():
    S = Svg("20.10", "Drawing a beacon", "Command Beacon held: Beacon pressed, the circle and the bend set, the end following the pointer; the band shows how wide the units walk; units that start inside the circle are ringed")
    base(S, "build-r5")
    held = (HELD5[0] + [card("Command Beacon")], HELD5[1])
    top_bar(S, 5, "900", "0 / 3", "1,900", LP5, held, sells="1 / 1", beacon="pressed")
    folded_tab(S, card("Command Beacon"))
    S.rect(8.5, 1044.5, 62, 31, RAISED, stroke=LINE, rx=4)  # taking the card can be undone
    S.text(39, 1066, "Undo", 16, anchor="middle", bg=RAISED)
    c, b, e = (800, 440), (520, 262), (770, 130)
    r = 80 * PX
    col = TEAMS[ME][1]
    band = f"M{f(c[0])} {f(c[1])} L{f(b[0])} {f(b[1])} L{f(e[0])} {f(e[1])}"
    S.path(band, stroke=col, sw=2 * r, extra='opacity="0.16" stroke-linecap="round" stroke-linejoin="round"')
    chevrons(S, (c, b, e), r, col)
    S.circle(*c, r, col + "26", None)
    S.circle(*c, r, "none", TEXT, 4)
    S.circle(*c, r, "none", col, 2.5)
    for p, q, dash in ((c, b, None), (b, e, "10 7")):
        S.line(*p, *q, INK, 6)
        S.line(*p, *q, col, 3, dash=dash, cap="round")
    S.rect(b[0] - 6, b[1] - 6, 12, 12, col, stroke=TEXT, sw=1.5)
    S.add(f'<g transform="translate({e[0]} {e[1]}) rotate(62)"><path d="M0 -18 L 11 14 L 0 6 L -11 14 Z" fill="{col}" stroke="{TEXT}" stroke-width="1.5"/></g>')
    pointer(S, e[0] + 10, e[1] + 10)
    tip(S, c[0] - 46, c[1] + r + 10, "4 units follow")
    hint(S, "Beacon: click to set the end \u00b7 Esc: drop the last point \u00b7 a leg cannot cross a wall")
    return "20-build-beacon", S


# ------------------------------------------------------------------ battle, result, game over


def big_card(S, x, y, c, w=300, note=None, team=ME):
    lines = wrap(c["text"], 13, w - 24)
    h = 62 + 17 * len(lines) + (20 if note else 0)
    S.rect(x + .5, y + .5, w, h, PANEL, stroke=LINE, rx=5)
    S.bg = PANEL
    tx = x + 12
    if c["kind"]:
        unit(S, x + 20, y + 21, c["kind"], team, 9)
        tx = x + 36
    S.text(tx, y + 27, c["title"], 16)
    S.text(x + w - 12, y + 27, c["cost"], 16, anchor="end")
    S.text(x + 12, y + 46, category_line(c), 13, MUTED)
    yy = paragraph(S, x + 12, y + 68, c["text"], 13, w - 24, TEXT, 17)
    if note:
        S.text(x + 12, yy + 3, note, 13, MUTED)
    S.bg = BG
    return h


def play_bar(S, round_n, clock, lp, held, hover=None):
    """The Battle and Result top bar with the held cards."""
    S.rect(0, 0, W, 40, PANEL)
    S.bg = PANEL
    S.text(16, 26, f"Round {round_n}", 16)
    S.text(99, 25, "Battle clock", 13, MUTED)
    S.text(175, 26, clock, 16)
    x = 1908
    at = {}
    for team, name, pts, cards in reversed([(ME, ME_NAME, lp[0], held[0]), (FOE, FOE_NAME, lp[1], held[1])]):
        x -= held_width(cards)
        at[team] = x
        held_row(S, x, 7, cards, team, hover[1] if hover and hover[0] == team else None)
        x -= 12 + text_width(f"{pts} LP", 16)
        S.text(x, 26, f"{pts} LP", 16)
        x -= 8 + text_width(name, 16)
        S.text(x, 26, name, 16)
        x -= 24
        swatch(S, x, 12, team, 16)
        x -= 30
    S.bg = BG
    return at


BATTLE_HELD = (HELD5[0] + [card("Command Beacon")], HELD5[1])


def battle():
    S = Svg("20.10", "Held cards on the Battle screen",
            "A tile hovered: its card opens under it")
    base(S, "battle-r5")
    at = play_bar(S, 5, BATTLE_CLOCK, LP5, BATTLE_HELD, hover=(ME, 2))
    x = at[ME] + 46 + 3 + 29
    pointer(S, x + 22, 24)
    big_card(S, x - 20, 48, BATTLE_HELD[0][2], note="Taken in round 4")
    return "20-battle-held", S


BATTLE_CLOCK = "1:26"


def battle_beacon():
    S = Svg("20.10", "A beacon during the battle", "The band and its arrowheads, fainter, on the lowest layer of the field: walls, units, health bars and marks are drawn over it")
    base(S, "battle-r5")
    play_bar(S, 5, BATTLE_CLOCK, LP5, BATTLE_HELD)
    k = 1728 / 1476  # from the Build picture's scale to this one's
    at = [(95.5 + (x - 361.5) * k, 293 + (y - 329) * k) for x, y in ((800, 440), (520, 262), (770, 130))]
    col = TEAMS[ME][1]
    S.add('<clipPath id="arena"><rect x="96" y="41" width="1727" height="745"/></clipPath>')
    S.add('<g clip-path="url(#arena)" style="mix-blend-mode:lighten">')  # stands for the lowest layer: what is brighter in the picture stays on top
    d = " ".join(("M" if i == 0 else "L") + f"{f(x)} {f(y)}" for i, (x, y) in enumerate(at))
    S.path(d, stroke="#33291A", sw=160 * PX * k, extra='stroke-linecap="round" stroke-linejoin="round"')
    arrowheads(S, at, "#6B5220", edge="#6B5220")
    S.add("</g>")
    return "20-battle-beacon", S


def result():
    S = Svg("20.10", "Round result with cards", "What each player spent on cards, and the gold cards and skips brought, under each player's line")
    base(S, "result-r5")
    play_bar(S, 5, "1:18", ("-284", "3,000"), BATTLE_HELD)
    S.bg = PANEL
    for y, spent, income in ((459, "Spent: units 500 \u00b7 techs 200 \u00b7 levels 0 \u00b7 reinforcements 200", ""),
                             (531, "Spent: units 600 \u00b7 techs 0 \u00b7 levels 400 \u00b7 reinforcements 0", "From reinforcements: +50")):
        S.rect(650, y - 10, 600, 22, PANEL)
        S.text(656, y + 4, spent, 13, MUTED)
        S.text(656 + text_width(spent, 13) + 22, y + 4, income, 13, MUTED)
    S.bg = BG
    return "20-result", S


def dots(S, x, y, w, h):
    cid = S.uid()
    S.defs.append(f'<clipPath id="{cid}"><rect x="{f(x)}" y="{f(y)}" width="{f(w)}" height="{f(h)}"/></clipPath>')
    S.add(f'<g clip-path="url(#{cid})">')
    for i in range(int(w / 5) + 1):
        for j in range(int(h / 5) + 1):
            S.circle(x + 2.5 + i * 5, y + 2.5 + j * 5, 1.2, TEXT)
    S.add("</g>")
    S.rect(x + .5, y + .5, w - 1, h - 1, "none", stroke=TEXT)


def stacked(S, x, base_y, w, parts, scale):
    """Units, techs, levels, cards from the bottom: filled, crossed, outline, dotted."""
    y = base_y
    for i, v in enumerate(parts):
        h = v * scale
        if h <= 0:
            continue
        y -= h
        if i == 0:
            S.rect(x, y, w, h, TEXT)
        elif i == 1:
            cid = S.uid()
            S.defs.append(f'<clipPath id="{cid}"><rect x="{f(x)}" y="{f(y)}" width="{f(w)}" height="{f(h)}"/></clipPath>')
            S.add(f'<g clip-path="url(#{cid})">')
            for k in range(-40, 80, 5):
                S.line(x + k, y + h, x + k + h, y, TEXT, 2)
            S.add("</g>")
            S.rect(x + .5, y + .5, w - 1, h - 1, "none", stroke=TEXT)
        elif i == 2:
            S.rect(x + .5, y + .5, w - 1, h - 1, "none", stroke=TEXT)
        else:
            dots(S, x, y, w, h)


SPEND = {  # sums up to each round: units, techs, levels, cards
    ME: [(300, 0, 0, 0), (700, 0, 0, 0), (1300, 0, 0, 0), (1900, 0, 0, 100), (2400, 200, 0, 300)],
    FOE: [(300, 0, 0, 0), (700, 0, 0, 0), (1200, 0, 0, 0), (1700, 400, 0, 0), (2300, 400, 400, 0)],
}
INCOME = {ME: "", FOE: "From reinforcements: +100"}


def game_over():
    S = Svg("20.10", "Game over: spending with cards", "The Spending chart with cards as its fourth part, and what cards and skips brought beside each name")
    base(S, "game-over")
    x0, w = 1264, 624
    S.rect(1256, 284, 640, 236, PANEL)
    S.bg = PANEL
    S.text(x0, 303, "Spending", 16)
    lx = 1347
    for i, n in enumerate(["Units", "Techs", "Levels", "Reinforcements"]):
        parts = [0, 0, 0, 0]
        parts[i] = 12
        stacked(S, lx, 303, 20, parts, 1)
        lx += 28 + S.text(lx + 28, 302, n, 13, MUTED) + 16
    scale = 60 / 4000
    for row, team in enumerate((ME, FOE)):
        base_y = 403 + row * 88
        for v in (0, 2000, 4000):
            yy = base_y - v * scale
            S.line(x0 + 52, yy, x0 + w, yy, DIVIDER, 1)
            S.text(x0 + 46, yy + 4, f"{v:,}", 13, MUTED, anchor="end")
        swatch(S, x0 + 52, base_y - 79, team, 16)
        nw = S.text(x0 + 76, base_y - 65, ME_NAME if team == ME else FOE_NAME, 16)
        S.text(x0 + 76 + nw + 16, base_y - 66, INCOME[team], 13, MUTED)
        for i, parts in enumerate(SPEND[team]):
            stacked(S, 1359 + i * 114.5, base_y, 28, parts, scale)
            if row == 1:
                S.text(1373 + i * 114.5, base_y + 20, str(i + 1), 13, MUTED, anchor="middle")
    top = 403 - sum(SPEND[ME][4]) * scale  # the hovered bar and its text
    S.rect(1359 + 4 * 114.5 - 3, top - 3, 34, 403 - top + 6, "none", stroke=FOCUS, sw=2, rx=3)
    s = "Round 5 \u00b7 Kestrel: units 2,400 (83%), techs 200 (7%), levels 0 (0%), reinforcements 300 (10%)"
    S.rect(x0 + .5, 520.5, w, 25, PANEL)
    S.text(x0 + w, 538, s, 13, anchor="end")
    S.bg = BG
    return "20-game-over", S


# ------------------------------------------------------------------ lobby, guide, four players


def lobby():
    S = Svg("20.10", "The lobby's setting", "More settings open; Reinforcement cards on, with focus")
    base(S, "lobby")
    # everything under the last setting moves down by one row
    S.rect(0, 800, W, 280, "#1B1E24")
    crop(S, "lobby", 0, 822, 1000, 170, 0, 822 + 67)
    S.line(615.5, 800, 615.5, 872, DIVIDER, 1)
    S.bg = "#1B1E24"
    S.text(625, 818, "Reinforcement cards", 13, MUTED)
    crop(S, "lobby", 624, 427, 362, 34, 624, 829)
    S.rect(760, 834, 90, 24, RAISED)
    S.text(805, 852, "On", 16, anchor="middle", bg=RAISED)
    focus_ring(S, 625, 830, 360, 32)
    S.bg = BG
    return "20-lobby", S


WALLS = ["Off", "Random", "Centre block", "Two pillars", "Three blocks", "Offset pair", "Two bars"]


def lobby_list():
    S = Svg("10.3", "A setting's list of values", "Terrain walls clicked: every value in a list under the bar, the current one marked, the pointer on another")
    base(S, "lobby")
    x, y, w = 607, 290, 360
    S.rect(x + .5, y + .5, w - 1, 8 + 34 * len(WALLS), PANEL, stroke=LINE, rx=5)
    for i, name in enumerate(WALLS):
        yy = y + 4 + i * 34
        if i == 4:
            S.rect(x + 4, yy, w - 8, 34, RAISED, rx=4)
        if name == "Two pillars":
            icon_check(S, x + 16, yy + 10, 14, GOOD)
        S.text(x + 42, yy + 22, name, 16, bg=RAISED if i == 4 else PANEL)
    pointer(S, x + 200, y + 4 + 4 * 34 + 16)
    focus_ring(S, 607, 254, 360, 32)
    return "20-lobby-list", S


GX, GY, GW = 920, -2, 984


def guide():
    S = Svg("20.10", "The Units guide's Cards page", "Opened from the Build screen: the Cards page, the category Variants chosen")
    base(S, "guide")
    S.defs.append(f'<clipPath id="behind"><rect x="0" y="0" width="918" height="{H}"/></clipPath>')
    S.add('<g clip-path="url(#behind)">')
    top_bar(S, 5, "200", "2 / 3", "2,400", LP5, HELD5, sells="1 / 1")
    hint(S, HINT)
    folded_tab(S, card("Mobile Command"))
    for a, b, c, d in ((0, 0, 918, 40), (212, 1040, 706, 40), (285, 45, 370, 40), (289, 993, 124, 38)):
        S.rect(a, b, c, d, "#000000", opacity=0.45)
    S.rect(8, 894, 264, 104, PANEL, opacity=0.5)
    S.add("</g>")
    S.rect(GX + 2, 46, GW - 4, 1066 - 48, PANEL)
    S.rect(GX + 2, 3, 900, 44, PANEL)
    S.bg = PANEL
    # two pages in the header
    x = GX + 14
    for name, on in (("Units", False), ("Cards", True)):
        w = text_width(name, 16) + 32
        S.rect(x + .5, GY + 6.5, w, 31, RAISED, stroke=TEXT if on else LINE, sw=2 if on else 1, rx=4)
        S.text(x + w / 2, GY + 27, name, 16, anchor="middle", bg=RAISED)
        x += w + 8
    S.text(x + 8, GY + 27, "Every reinforcement card; one is offered from its first round on", 13, MUTED)
    y = 74
    for c in CATEGORIES:
        n = sum(1 for k in CARDS.values() if k["category"] == c)
        on = c == "Variants"
        if on:
            S.rect(GX + 18.5, y + .5, 213, 35, RAISED, stroke=TEXT, sw=2, rx=4)
        category_icon(S, GX + 30, y + 11, c, 14)
        S.text(GX + 54, y + 24, c, 16, bg=RAISED if on else PANEL)
        S.text(GX + 222, y + 23, str(n), 13, MUTED, anchor="end", bg=RAISED if on else PANEL)
        y += 44
    cx, cw = GX + 254, GW - 254 - 26
    S.text(cx, 96, "Variants", 22)
    S.text(cx + 100, 95, "Each changes what one kind does. Shown to everyone, also for a kind you do not own yet.", 13, MUTED)
    S.text(cx + cw - 96, 122, "Cost", 13, MUTED, anchor="end")
    S.text(cx + cw, 122, "From round", 13, MUTED, anchor="end")
    y = 132
    for c in [c for c in CARDS.values() if c["category"] == "Variants"]:
        lines = wrap(c["text"], 13, cw - 200)
        S.line(cx, y, cx + cw, y, DIVIDER, 1)
        unit(S, cx + 14, y + 20, c["kind"], ME, 9)
        w = S.text(cx + 34, y + 25, c["name"], 16)
        S.text(cx + 34 + w + 10, y + 24, c["kind"], 13, MUTED)
        for i, ln in enumerate(lines):
            S.text(cx + 34, y + 44 + i * 17, ln, 13)
        S.text(cx + cw - 96, y + 25, c["cost"], 16, anchor="end")
        S.text(cx + cw - 30, y + 25, str(c["round"]), 16, anchor="end")
        y += 58 + (len(lines) - 1) * 17
    S.bg = BG
    return "20-guide-cards", S


FFA_PLAYERS = [
    (2, "Anvil", [card("Skirmish Drop"), card("Rapid", "Dragoon"), card("Salvage Rights"), card("Munitions"), card("Toxic Swarm")]),
    (1, "Kestrel", [card("Reinforced", "Ranger"), card("Opening Volley"), card("Frost Bolts"), card("Mobile Command"), card("Line Drop")]),
    (4, "Cinder", [card("Swift", "Berserker"), card("Rending Blades"), card("Adrenaline"), card("Hardened Army")]),
    (3, "Bastion", [card("Recon Drop"), card("Deployment Shields"), card("Static Barrier"), card("Field Repairs")]),
]


def standings_ffa():
    S = Svg("20.10", "Held cards with four players", "Free-for-all, Battle screen: the tiles in the standings list, where the top bar has no room")
    base(S, "battle-ffa")
    ffa_bar(S)
    x, y, w = STAND
    S.rect(10, 50, 340, 220, BG)  # the list of the picture
    h = 44 + 36 * 4 + 8
    S.rect(x + .5, y + .5, w, h, PANEL, stroke=LINE, rx=5)
    S.bg = PANEL
    S.path(f"M{f(x + 14)} {f(y + 18)} L{f(x + 20)} {f(y + 24)} L{f(x + 26)} {f(y + 18)}", stroke=TEXT, sw=2)
    S.text(x + 36, y + 27, "Standings", 16)
    S.text(x + 330, y + 26, "Reinforcements", 13, MUTED)
    for i, (team, name, cards) in enumerate(FFA_PLAYERS):
        yy = y + 44 + i * 36
        swatch(S, x + 14, yy + 6, team, 16)
        S.text(x + 38, yy + 20, name, 16)
        if team == ME:
            S.text(x + 38 + text_width(name, 16) + 8, yy + 19, "you", 13, MUTED)
        S.text(x + 310, yy + 20, FFA_POINTS[team], 16, anchor="end")
        held_row(S, x + 330, yy, cards, team)
    S.bg = BG
    return "20-battle-ffa", S


STAND = (16, 56, 560)
FFA_POINTS = {2: "1,580", 1: "1,240", 4: "1,060", 3: "730"}


def ffa_bar(S):
    """The free-for-all's top bar as built, with the points of the round shown."""
    S.rect(0, 0, W, 40, PANEL)
    S.bg = PANEL
    S.text(16, 26, "Round 6", 16)
    S.text(99, 25, "Battle clock", 13, MUTED)
    S.text(175, 26, "1:13", 16)
    x = 1905 - text_width("of 3,000", 13)
    S.text(x, 25, "of 3,000", 13, MUTED)
    for team, name in ((4, "Cinder"), (3, "Bastion"), (2, "Anvil"), (1, "Kestrel")):
        x -= 24 + 46
        reinforcements_icon(S, x, 7, next(len(c) for t, _n, c in FFA_PLAYERS if t == team))
        x -= 10 + text_width(FFA_POINTS[team], 16)
        S.text(x, 26, FFA_POINTS[team], 16)
        x -= 8 + text_width(name, 16)
        S.text(x, 26, name, 16)
        x -= 24
        swatch(S, x, 12, team, 16)
    S.bg = BG


def reinforcements_icon(S, x, y, n, hot=False):
    """The icon beside a player's name: two cards, and how many the player holds."""
    S.rect(x + .5, y + .5, 45, 25, RAISED, stroke=TEXT if hot else LINE, rx=4)
    S.rect(x + 12.5, y + 5.5, 10, 13, RAISED, stroke=TEXT, sw=1.4, rx=1.5)
    S.rect(x + 7.5, y + 8.5, 10, 13, RAISED, stroke=TEXT, sw=1.4, rx=1.5)
    S.text(x + 34, y + 18, str(n), 13, anchor="middle", bg=RAISED)


def card_list(S, x, y, team, name, cards, first=2, w=440):
    """What the icon and the "+N" tile open: every card a player holds, with its text."""
    rows = [(c, wrap(c["text"], 13, w - 88)) for c in cards]
    h = 44 + sum(34 + 17 * len(lines) for _c, lines in rows) + 6
    S.rect(x + .5, y + .5, w, h, PANEL, stroke=LINE, rx=5)
    S.bg = PANEL
    swatch(S, x + 14, y + 14, team, 16)
    S.text(x + 38, y + 28, name, 16)
    S.text(x + 38 + text_width(name, 16) + 10, y + 27, "Reinforcements", 13, MUTED)
    yy = y + 44
    for i, (c, lines) in enumerate(rows):
        held_tile(S, x + 60 - tile_width(c), yy + 2, c, team)
        S.bg = PANEL
        S.text(x + 72, yy + 16, c["title"], 16)
        S.text(x + 72 + text_width(c["title"], 16) + 12, yy + 15, f"round {first + i}", 13, MUTED)
        S.text(x + w - 14, yy + 16, c["cost"], 16, anchor="end")
        for k, ln in enumerate(lines):
            S.text(x + 72, yy + 34 + k * 17, ln, 13)
        yy += 34 + 17 * len(lines)
    S.bg = BG


def build_ffa():
    S = Svg("20.10", "Every player's reinforcements on the Build screen", "Free-for-all, round 5: an icon beside each player in the top bar; the one of Anvil hovered, which lists the cards with their texts")
    base(S, "build-ffa")
    S.rect(0, 0, 1864, 40, PANEL)
    S.bg = PANEL
    S.text(16, 26, "Round 5", 16)
    x = 99
    for label, value in (("Gold", "1,100"), ("Packs", "0 / 3"), ("Army value", "1,900"), ("Sell", "1 / 1")):
        S.text(x, 25, label, 13, MUTED)
        x += text_width(label, 13) + 8
        S.text(x, 26, value, 16)
        x += text_width(value, 16) + 24
    held = {team: cards[:3] for team, _n, cards in FFA_PLAYERS}
    held[3] = held[3][:2]
    x = 1857 - text_width("of 3,000", 13)
    S.text(x, 25, "of 3,000", 13, MUTED)
    spot = 0
    for team, name, pts in ((4, "Cinder", "640"), (3, "Bastion", "410"), (2, "Anvil", "980"), (1, "Kestrel", "720")):
        x -= 24 + 46
        reinforcements_icon(S, x, 7, len(held[team]), team == 2)
        spot = x if team == 2 else spot
        x -= 10 + text_width(pts, 16)
        S.text(x, 26, pts, 16)
        x -= 8 + text_width(name, 16)
        S.text(x, 26, name, 16)
        x -= 24
        swatch(S, x, 12, team, 16)
    global PX
    was, PX = PX, 1476 / 2880
    for name, kind, n, px, py in (("Artillery", "Artillery", 2, 1100, 940), ("Dragoons", "Dragoon", 4, 860, 740), ("Shields", "Shield", 2, 1100, 800),
                                  ("Sentinels", "Sentinel", 2, 1200, 720), ("Strikers", "Striker", 3, 940, 860)):
        field_pack(S, name, kind, n, px, py, name)
    PX = was
    S.rect(640.5, 56.5, 258, 33, PANEL, stroke=LINE, rx=6)
    S.bg = PANEL
    S.text(652, 78, "Reinforcements", 13, MUTED)
    S.text(756, 79, "Choose a card", 16)
    S.path("M872 70 L 879 77 L 886 70", stroke=TEXT, sw=2)
    hint(S, HINT)
    card_list(S, spot - 200, 48, 2, "Anvil", held[2])
    pointer(S, spot + 24, 22)
    return "20-build-ffa", S


# ------------------------------------------------------------------ look sheet


def look_sheet():
    S = Svg("20.10", "Look sheet: cards, tiles and marks", "Reference sheet, not a screen: a card of each category, the held tiles, and the marks of section 20.9")
    S.rect(0, 0, W, H, PANEL)
    S.bg = PANEL
    S.text(40, 48, "One card of each category", 22)
    picks = [card("Wild Drop", "Dragoon"), card("Veteran", "Dragoon", "300"), card("War Chest"), card("Redeploy"), card("Combined Arms"), card("Toxic Swarm"), card("Standardized Manufacturing")]
    for i, c in enumerate(picks):
        card_face(S, 40 + (i % 4) * 375, 66 + (i // 4) * 142, 360, CARD_H, c)
    y = 390
    S.text(40, y, "States of a card", 22)
    for i, (st, label) in enumerate((("plain", "Can be taken"), ("taken", "Taken: heavier frame, a tick and the word"), ("faded", "Too expensive: faded, the reason shown on a try"))):
        card_face(S, 40 + i * 375, y + 18, 360, CARD_H, card("Supply Line"), st)
        S.text(40 + i * 375, y + 18 + CARD_H + 20, label, 13, MUTED)
    skip_card(S, 40 + 3 * 375, y + 18, 130, CARD_H, chosen=True)
    S.text(40 + 3 * 375, y + 18 + CARD_H + 20, "Skip, once clicked", 13, MUTED)
    y = 620
    S.text(40, y, "Held tiles", 22)
    row = [card("Reinforced", "Ranger"), card("Supply Line"), card("Interest"), card("Frost Bolts"), card("Munitions"), card("Redeploy"), card("Wild Drop"), card("War College")]
    held_row(S, 40, y + 22, row, ME)
    S.text(330, y + 40, "The icon of the card's category, after the kind's shape for a card about one kind", 16)
    S.text(980, y, "Category icons", 22)
    for i, c in enumerate(CATEGORIES):
        category_icon(S, 980 + (i % 4) * 220, y + 26 + (i // 4) * 40, c, 18)
        S.text(1008 + (i % 4) * 220, y + 41 + (i // 4) * 40, c, 16)
    y = 790
    S.text(40, y, "Marks in battle (section 20.9), drawn four times as large", 22)
    S.rect(40, y + 20, 1500, 240, GROUND)
    S.bg = GROUND
    big = 40
    for i, (label, kind) in enumerate((("Marked: a ring above the health bar", "Bruiser"), ("Armour lost: a broken chevron at the bar's middle", "Sentinel"), ("Both, on a worn unit", "Dragoon"))):
        x, yy = 170 + i * 300, y + 160
        unit(S, x, yy, kind, FOE, big)
        health_bar(S, x, yy, big, 0.8 if i < 2 else 0.4)
        bar = yy - big * 1.5 - 5
        if i in (0, 2):
            S.circle(x, bar - 20, 9, "none", TEXT, 3)
        if i in (1, 2):
            S.path(f"M{f(x - 12)} {f(bar + 5)} L{f(x - 3)} {f(bar + 15)} M{f(x + 3)} {f(bar + 15)} L{f(x + 12)} {f(bar + 5)}", stroke=INK, sw=7)
            S.path(f"M{f(x - 12)} {f(bar + 5)} L{f(x - 3)} {f(bar + 15)} M{f(x + 3)} {f(bar + 15)} L{f(x + 12)} {f(bar + 5)}", stroke=TEXT, sw=3.5)
        S.text(x, y + 246, label, 13, MUTED, anchor="middle")
    x, yy = 1130, y + 130
    S.circle(x, yy, 78, TEAMS[FOE][1] + "22")
    S.add(f'<circle cx="{x}" cy="{yy}" r="78" fill="none" stroke="{TEXT}" stroke-width="5" stroke-dasharray="0.1 13" stroke-linecap="round"/>')
    unit(S, x - 10, yy + 6, "Striker", ME, 28)
    S.text(x, y + 246, "Toxic ground: a dotted edge", 13, MUTED, anchor="middle")
    x = 1400
    S.rect(x - 125, y + 40, 250, 98, PANEL, stroke=LINE, rx=5)
    S.bg = PANEL
    S.text(x - 113, y + 64, "Bruiser  Lv 2", 16)
    S.text(x - 113, y + 86, "HP 1,940 of 3,000", 13)
    S.text(x - 113, y + 106, "Marked \u00b7 Armour -15 \u00b7 Chilled", 13)
    S.text(x - 113, y + 126, "Anvil", 13, MUTED)
    S.bg = GROUND
    S.text(x, y + 246, "The unit card names them", 13, MUTED, anchor="middle")
    S.bg = BG
    return "20-look-sheet", S


def states():
    S = Svg("20.10", "Look sheet: states of the panel and the buttons", "Reference sheet, not a screen: the folded tabs, the panel after Lock in, a card that cannot be paid, Refund and Sell in each case, many held cards")
    S.rect(0, 0, W, H, GROUND)
    S.bg = GROUND

    def head(x, y, s, sub=None):
        S.bg = GROUND
        S.text(x, y, s, 22)
        if sub:
            S.text(x, y + 22, sub, 13, MUTED)

    head(40, 44, "The folded tab")
    folded_tab(S, card("Mobile Command"), x=40, y=62)
    S.bg = GROUND
    S.text(420, 85, "a card is taken", 13, MUTED)
    S.rect(560.5, 62.5, 262, 33, PANEL, stroke=LINE, rx=6)
    S.bg = PANEL
    S.text(572, 84, "Reinforcements", 13, MUTED)
    icon_check(S, 676, 73, 13, GOOD)
    S.text(696, 85, "Skip \u00b7 +50", 16)
    S.path("M796 76 L 803 83 L 810 76", stroke=TEXT, sw=2)
    S.bg = GROUND
    S.text(840, 85, "Skip was clicked", 13, MUTED)
    S.rect(1000.5, 62.5, 258, 33, PANEL, stroke=LINE, rx=6)
    S.bg = PANEL
    S.text(1012, 84, "Reinforcements", 13, MUTED)
    S.text(1116, 85, "Choose a card", 16)
    S.path("M1232 76 L 1239 83 L 1246 76", stroke=TEXT, sw=2)
    S.bg = GROUND
    S.text(1276, 85, "nothing is chosen", 13, MUTED)

    head(40, 144, "The panel after Lock in", "What was chosen stays marked; nothing can be changed, and a click says \"Locked in\" in the hint line.")
    offer_panel(S, OFFER5, taken=1, faded=(0, 2, 3), x=40, y=182, w=1620, note="Locked in", locked=True)

    head(40, 412, "A card that cannot be paid", "Faded; a click changes nothing and the hint line says why for 5 seconds.")
    card_face(S, 40, 450, 360, CARD_H, card("War Chest"), "faded")
    icon_warning(S, 424, 500, 16)
    S.text(448, 514, "Not enough gold", 13, WARN, bg=GROUND)

    head(640, 412, "Refund and Sell in the info box")
    rows = [("A pack bought this round", [("Refund \u00b7 200", False), ("Sell \u00b7 200", False)]),
            ("A pack of an earlier round", [("Sell \u00b7 200", False)]),
            ("A drop of this round: it can only be sold", [("Sell \u00b7 200", False)]),
            ("No sell left: faded, says \"No sell left this round\" when tried", [("Sell \u00b7 200", True)])]
    for i, (label, buttons) in enumerate(rows):
        x, y = 640, 434 + i * 38
        S.rect(x + .5, y + .5, 299, 33, PANEL, stroke=DIVIDER, rx=4)
        S.bg = PANEL
        bw = (280 - 8 * (len(buttons) - 1)) / len(buttons)
        for j, (t, faded) in enumerate(buttons):
            box_button(S, x + 10 + j * (bw + 8), y + 4, bw, t, faded)
        S.bg = GROUND
        S.text(x + 316, y + 22, label, 13, MUTED)

    head(1400, 412, "Refund of a tech or a level")
    S.rect(1400.5, 434.5, 330, 100, PANEL, stroke=LINE, rx=5)
    S.bg = PANEL
    S.text(1412, 458, "Range II", 16)
    S.text(1412, 478, "Attack range +20.", 13)
    S.text(1412, 500, "400 gold", 16)
    S.text(1412, 522, "Bought this round. Right click to refund: +200 gold", 13, MUTED)
    S.rect(1400.5, 546.5, 330, 30, PANEL, stroke=LINE, rx=5)
    S.text(1412, 566, "Right click to refund the level: +200 gold", 13)

    head(40, 640, "Many held cards", "The duel's top bar shows a player's newest eight; the tile before them counts the rest and opens the list of all of them, with their texts.")
    many = [card("Frost Bolts"), card("Mobile Command"), card("Munitions"), card("Interest"), card("Rapid", "Striker"), card("War College"), card("Line Drop"), card("Combined Arms")]
    S.rect(40, 678, 900, 40, PANEL)
    S.bg = PANEL
    swatch(S, 52, 690, ME, 16)
    S.text(76, 704, "Kestrel  1,158 LP", 16)
    S.rect(214.5, 685.5, 33, 25, RAISED, stroke=TEXT, rx=4)
    S.text(231, 703, "+4", 13, anchor="middle", bg=RAISED)
    held_row(S, 251, 685, many)
    S.bg = BG
    return "20-state-sheet", S


SCREENS = [offer, offer_kind, offer_tech, offer_pack, drop, sell_and_move, sell_mode, beacon, build_ffa,
           battle, battle_beacon, standings_ffa, result, game_over, lobby, lobby_list, guide, look_sheet, states]


def main():
    only = sys.argv[1:]
    failures = []
    report = ["# Contrast check of the reinforcement cards' mockups", "", "Written by `make_mockups_20.py`; do not edit by hand. Only what is drawn over the pictures of the game is checked. Ratios by the WCAG formula; the palette's own pairs are in [contrast.md](contrast.md).", ""]
    report += ["| Mockup | Text colour | Surface | Smallest size | Ratio | Rule | Result |", "| --- | --- | --- | --- | --- | --- | --- |"]
    for make in SCREENS:
        name, S = make()
        if only and not any(o in name for o in only):
            continue
        with open(os.path.join(HERE, name + ".svg"), "w") as fh:
            fh.write(S.render().replace("Generated by make_mockups.py", "Generated by make_mockups_20.py"))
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
    if not only:
        with open(os.path.join(HERE, "contrast-20.md"), "w") as fh:
            fh.write("\n".join(report) + "\n")
    if failures:
        print("CONTRAST FAILURES:")
        for line in failures:
            print("  " + line)
        sys.exit(1)
    print("OK: mockups written, every text pair passes")


if __name__ == "__main__":
    main()
