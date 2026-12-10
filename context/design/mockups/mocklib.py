"""Drawing helpers for the screen mockups. See README.md in this folder.

Everything here writes plain SVG. Colours come from SPECS.md sections 12.6
and 12.12; unit shapes from section 12.9. Every piece of text is recorded with
the surface it sits on, so `make_mockups.py` can check its contrast (R11.3).
"""

import math
import re
from xml.sax.saxutils import escape

try:
    from PIL import ImageFont
except ImportError:  # widths are then estimated
    ImageFont = None

W, H = 1920, 1080

# Section 12.12: interface colours.
BG = "#14171C"
PANEL = "#1E232B"
RAISED = "#2A313B"
TEXT = "#E8ECF1"
MUTED = "#A9B4C2"
ACCENT = "#5AB0FF"
FOCUS = "#FFD23F"
WARN = "#FF8A80"
GOOD = "#7BD88F"
INK = "#14171C"
# Section 12.12: world colours.
GROUND = "#1B1E24"
WALL = "#6B7686"
ZONE = "#8FA3B8"
DEATH = "#A9B4C2"
# Outlines of controls and dividers (decoration, never the only signal).
LINE = "#6B7686"
DIVIDER = "#3A424E"

# Section 12.6: team colours and patterns, by entry number.
TEAMS = {
    1: ("Orange", "#E69F00", "solid"),
    2: ("Sky blue", "#56B4E9", "stripes"),
    3: ("Green", "#009E73", "dots"),
    4: ("Yellow", "#F0E442", "band"),
    5: ("Blue", "#3D7FE0", "crosshatch"),
    6: ("Vermilion", "#D55E00", "half"),
    7: ("Purple", "#CC79A7", "quarters"),
    8: ("Grey", "#BBBBBB", "rings"),
}

# Section 12.1 and 12.9: radius and shape of each kind.
KINDS = {
    "Striker": (10, "triangle"),
    "Sentinel": (20, "square"),
    "Ranger": (10, "narrow-diamond"),
    "Scout": (8, "ring"),
    "Bruiser": (15, "hexagon"),
    "Artillery": (15, "pentagon"),
    "Chaff": (5, "dot"),
    "Sniper": (10, "plus"),
    "Skirmisher": (5, "chevron"),
    "Dragoon": (15, "octagon"),
    "Berserker": (15, "star"),
    "Shield": (15, "trapezoid"),
    "Interceptor": (10, "tri-arm"),
}

# Section 12.2: pack name, kind, rows, columns, cost.
PACKS = [
    ("Chaff", "Chaff", 3, 6, 100),
    ("Skirmishers", "Skirmisher", 3, 4, 100),
    ("Scouts", "Scout", 2, 3, 100),
    ("Sniper", "Sniper", 1, 1, 100),
    ("Strikers", "Striker", 1, 3, 200),
    ("Bruisers", "Bruiser", 1, 2, 200),
    ("Sentinels", "Sentinel", 1, 2, 200),
    ("Rangers", "Ranger", 1, 3, 200),
    ("Dragoons", "Dragoon", 1, 4, 200),
    ("Berserkers", "Berserker", 1, 3, 200),
    ("Interceptors", "Interceptor", 1, 3, 200),
    ("Artillery", "Artillery", 1, 2, 300),
    ("Shields", "Shield", 1, 2, 300),
]
PACK = {p[0]: p for p in PACKS}

FONT = "Ubuntu, Inter, 'DejaVu Sans', sans-serif"
MONO = "Hack, 'DejaVu Sans Mono', monospace"
_fonts = {}


def text_width(s, size, mono=False):
    if ImageFont is None:
        return len(s) * size * (0.6 if mono else 0.55)
    path = (
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
        if mono
        else "/usr/share/fonts/opentype/inter/Inter-Regular.otf"
    )
    key = (path, size)
    if key not in _fonts:
        try:
            _fonts[key] = ImageFont.truetype(path, size)
        except OSError:
            return len(s) * size * (0.6 if mono else 0.55)
    return _fonts[key].getlength(s)


def f(v):
    return f"{v:.2f}".rstrip("0").rstrip(".")


class Svg:
    """One mockup. `bg` is the surface the next text is drawn on."""

    def __init__(self, section, title, state):
        self.section, self.title, self.state = section, title, state
        self.parts, self.defs = [], []
        self.pairs = set()  # (text colour, surface colour, size)
        self.bg = BG
        self.n = 0
        self.cache = {}
        self.rect(0, 0, W, H, BG)

    def uid(self):
        self.n += 1
        return f"m{self.n}"

    def add(self, s):
        self.parts.append(s)

    def rect(self, x, y, w, h, fill="none", stroke=None, sw=1, rx=0, opacity=None, dash=None):
        a = f'<rect x="{f(x)}" y="{f(y)}" width="{f(w)}" height="{f(h)}" fill="{fill}"'
        if rx:
            a += f' rx="{f(rx)}"'
        if stroke:
            a += f' stroke="{stroke}" stroke-width="{f(sw)}"'
        if dash:
            a += f' stroke-dasharray="{dash}"'
        if opacity is not None:
            a += f' opacity="{opacity}"'
        self.add(a + "/>")

    def line(self, x1, y1, x2, y2, stroke, sw=1, dash=None, cap=None):
        a = f'<line x1="{f(x1)}" y1="{f(y1)}" x2="{f(x2)}" y2="{f(y2)}" stroke="{stroke}" stroke-width="{f(sw)}"'
        if dash:
            a += f' stroke-dasharray="{dash}"'
        if cap:
            a += f' stroke-linecap="{cap}"'
        self.add(a + "/>")

    def circle(self, x, y, r, fill="none", stroke=None, sw=1, dash=None):
        a = f'<circle cx="{f(x)}" cy="{f(y)}" r="{f(r)}" fill="{fill}"'
        if stroke:
            a += f' stroke="{stroke}" stroke-width="{f(sw)}"'
        if dash:
            a += f' stroke-dasharray="{dash}"'
        self.add(a + "/>")

    def path(self, d, fill="none", stroke=None, sw=1, extra=""):
        a = f'<path d="{d}" fill="{fill}"'
        if stroke:
            a += f' stroke="{stroke}" stroke-width="{f(sw)}"'
        self.add(a + f" {extra}/>")

    def text(self, x, y, s, size=16, fill=TEXT, anchor="start", mono=False, bg=None, halo=None):
        """Text with its baseline at y. Records the pair for the contrast check."""
        self.pairs.add((fill, bg or self.bg, size))
        a = f'<text x="{f(x)}" y="{f(y)}" font-family="{MONO if mono else FONT}" font-size="{size}" fill="{fill}"'
        if anchor != "start":
            a += f' text-anchor="{anchor}"'
        if halo:
            a += f' stroke="{halo}" stroke-width="3" paint-order="stroke" stroke-linejoin="round"'
        self.add(a + f">{escape(s)}</text>")
        return text_width(s, size, mono)

    def panel(self, x, y, w, h, outline=False, rx=0):
        self.rect(x, y, w, h, PANEL, stroke=DIVIDER if outline else None, rx=rx)
        self.bg = PANEL

    def render(self):
        head = (
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">\n'
            f"<title>SPECS.md section {self.section}: {escape(self.title)}</title>\n"
            f"<desc>Mockup of SPECS.md section {self.section}, {escape(self.title)}. State shown: {escape(self.state)}. "
            f"Generated by make_mockups.py; guidance only, the spec wins.</desc>\n"
        )
        defs = "<defs>" + "".join(self.defs) + "</defs>\n" if self.defs else ""
        body = defs + "\n".join(self.parts)
        # a space after each path command, so a line-to command is never read as a legacy row ID by check.py
        body = re.sub(r' d="([^"]*)"', lambda m: ' d="' + re.sub(r"([MLAVHZ])(?=[-\d])", r"\1 ", m.group(1)) + '"', body)
        return head + body + "\n</svg>\n"


# ------------------------------------------------------------------ patterns


def pattern_elems(pattern, R, lw):
    """Ink marks of a team pattern (12.6) about the origin, for a unit of radius R facing up.

    The caller clips them to the shape and turns them with the unit. The eight
    patterns differ by what is drawn, not by direction, so each is known
    whichever way the unit is turned.
    """
    out = []
    E = R * 1.5  # reach, beyond any shape

    def ln(x1, y1, x2, y2, w=lw):
        out.append(f'<line x1="{f(x1)}" y1="{f(y1)}" x2="{f(x2)}" y2="{f(y2)}" stroke="{INK}" stroke-width="{f(w)}"/>')

    if pattern == "stripes":
        d = max(R / 2, lw * 2.2) * 1.414
        for i in range(-4, 5):
            ln(-E, i * d + E, E, i * d - E)
    elif pattern == "crosshatch":
        d = max(R * 0.75, lw * 3) * 1.414
        for i in range(-3, 4):
            ln(-E, i * d + E, E, i * d - E)
            ln(-E, -E - i * d, E, E - i * d)
    elif pattern == "band":
        ln(-E, E, E, -E, max(R / 2, lw * 2.5))
    elif pattern == "dots":
        sp = max(R / 2, lw * 2.5)
        for i in range(-3, 4):
            for j in range(-3, 4):
                out.append(f'<circle cx="{f(i * sp)}" cy="{f(j * sp)}" r="{f(lw * 0.8)}" fill="{INK}"/>')
    elif pattern == "half":
        out.append(f'<rect x="{f(-E)}" y="{f(-E)}" width="{f(E)}" height="{f(2 * E)}" fill="{INK}"/>')
    elif pattern == "quarters":
        out.append(f'<path d="M0 0 L{f(-E)} {f(-E)} L{f(E)} {f(-E)} Z M0 0 L{f(-E)} {f(E)} L{f(E)} {f(E)} Z" fill="{INK}"/>')
    elif pattern == "rings":
        for rr in (0.35, 0.75):
            out.append(f'<circle cx="0" cy="0" r="{f(R * rr)}" fill="none" stroke="{INK}" stroke-width="{f(lw)}"/>')
    return out


def pattern_fill(S, x, y, w, h, team):
    """A rectangle filled like a swatch: the team colour with its pattern, tiled in squares."""
    _name, colour, pattern = TEAMS[team]
    S.rect(x, y, w, h, colour)
    if pattern != "solid":
        cid = S.uid()
        S.defs.append(f'<clipPath id="{cid}"><rect x="{f(x)}" y="{f(y)}" width="{f(w)}" height="{f(h)}"/></clipPath>')
        cells = []
        n = int(w / h) + 1
        for i in range(n):
            cells.append(f'<g transform="translate({f(x + h / 2 + i * h)} {f(y + h / 2)})">' + "".join(pattern_elems(pattern, h / 2, h / 10)) + "</g>")
        S.add(f'<g clip-path="url(#{cid})">' + "".join(cells) + "</g>")
    S.rect(x + 0.5, y + 0.5, w - 1, h - 1, "none", stroke=TEXT, sw=1)


def swatch(S, x, y, team, size=20):
    """Team swatch: colour and pattern with a one-pixel outline in the text colour (12.6)."""
    pattern_fill(S, x, y, size, size, team)


# -------------------------------------------------------------------- shapes


def _poly(points):
    return "M" + " L".join(f"{f(x)} {f(y)}" for x, y in points) + " Z"


def _regular(n, r, start=-90):
    return [(r * math.cos(math.radians(start + i * 360 / n)), r * math.sin(math.radians(start + i * 360 / n))) for i in range(n)]


def _plus(r):
    a = r / 6
    return [(-a, -r), (a, -r), (a, -a), (r, -a), (r, a), (a, a), (a, r), (-a, r), (-a, a), (-r, a), (-r, -a), (-a, -a)]


def _rot(points, deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return [(x * c - y * s, x * s + y * c) for x, y in points]


def shape_path(shape, r):
    """Path of a look-table shape (12.9) about the origin, facing up the screen."""
    if shape == "triangle":
        return _poly(_regular(3, r))
    if shape == "square":
        return _poly(_regular(4, r, -45))
    if shape == "diamond":
        return _poly(_regular(4, r))
    if shape == "narrow-diamond":
        return _poly([(0, -r), (r * 0.55, 0), (0, r), (-r * 0.55, 0)])
    if shape == "hexagon":
        return _poly(_regular(6, r))
    if shape == "pentagon":
        return _poly(_regular(5, r))
    if shape == "octagon":
        return _poly(_regular(8, r, -67.5))
    if shape == "dot":
        return f"M{f(-r)} 0 A{f(r)} {f(r)} 0 1 0 {f(r)} 0 A{f(r)} {f(r)} 0 1 0 {f(-r)} 0 Z"
    if shape == "ring":
        h = r / 2
        return (
            f"M{f(-r)} 0 A{f(r)} {f(r)} 0 1 0 {f(r)} 0 A{f(r)} {f(r)} 0 1 0 {f(-r)} 0 Z "
            f"M{f(-h)} 0 A{f(h)} {f(h)} 0 1 1 {f(h)} 0 A{f(h)} {f(h)} 0 1 1 {f(-h)} 0 Z"
        )
    if shape == "plus":
        return _poly(_plus(r))
    if shape == "x":
        return _poly(_rot(_plus(r), 45))
    if shape == "tri-arm":
        a = r / 6
        arm = [(-a, 0), (-a, -r), (a, -r), (a, 0)]
        return " ".join(_poly(_rot(arm, d)) for d in (0, 120, 240))
    if shape == "chevron":
        p = _regular(3, r)
        return _poly([p[0], p[1], (0, 0), p[2]])
    if shape == "star":
        pts = []
        for i in range(5):
            a = math.radians(-90 + i * 72)
            b = math.radians(-90 + i * 72 + 36)
            pts.append((r * math.cos(a), r * math.sin(a)))
            pts.append((r / 2 * math.cos(b), r / 2 * math.sin(b)))
        return _poly(pts)
    if shape == "trapezoid":
        return _poly([(-0.435 * r, -0.9 * r), (0.435 * r, -0.9 * r), (0.87 * r, 0.5 * r), (-0.87 * r, 0.5 * r)])
    raise ValueError(shape)


def unit(S, x, y, kind, team, r_px, facing=0, bold=False, colour=None, pattern=None, shape=None, opacity=None, lighten=False, rim=True):
    """A unit (12.6, 12.9): its kind's shape in the team colour, the team pattern in ink
    inside it, and a rim in the team colour just inside its edge. Shape and pattern
    turn together with the facing.
    """
    _n, tcol, tpat = TEAMS[team] if team else ("", colour, pattern or "solid")
    col = colour or tcol
    pat = pattern or tpat
    if lighten:
        col = "#FFFFFF"
    d = shape_path(shape or KINDS[kind][1], r_px)
    op = f' opacity="{opacity}"' if opacity is not None else ""
    inner = f'<path d="{d}" fill="{col}" fill-rule="evenodd"/>'
    if pat != "solid" and not lighten:
        lw = max(r_px / 5 * (2 if bold else 1), 1)
        key = ("clip", d)
        if key not in S.cache:
            S.cache[key] = S.uid()
            S.defs.append(f'<clipPath id="{S.cache[key]}"><path d="{d}" clip-rule="evenodd"/></clipPath>')
        inner += f'<g clip-path="url(#{S.cache[key]})">' + "".join(pattern_elems(pat, r_px, lw))
        if rim:
            inner += f'<path d="{d}" fill="none" stroke="{col}" stroke-width="{f(max(r_px / 5, 2))}"/>'
        inner += "</g>"
    S.add(f'<g transform="translate({f(x)} {f(y)}) rotate({f(facing)})"{op}>{inner}</g>')


def neutral_unit(S, x, y, kind, r_px, colour=TEXT):
    S.add(f'<path d="{shape_path(KINDS[kind][1], r_px)}" transform="translate({f(x)} {f(y)})" fill="{colour}" fill-rule="evenodd"/>')


def health_bar(S, x, y, r_px, frac):
    """Section 10.6 and 12.9: 2r wide, r/4 high (3 px at least), r/2 above the shape.

    Length shows HP; the outline is full above half and notched below half.
    """
    w, h = 2 * r_px, max(r_px / 4, 3)
    top = y - r_px - r_px / 2 - h
    S.rect(x - w / 2, top, w, h, INK)
    S.rect(x - w / 2, top, w * frac, h, TEXT)
    S.rect(x - w / 2 - 0.5, top - 0.5, w + 1, h + 1, "none", stroke=TEXT, sw=1)
    if frac < 0.5:  # two notches cut out of the outline, top and bottom
        nw = max(w / 9, 2)
        for at in (1 / 3, 2 / 3):
            nx = x - w / 2 + w * at - nw / 2
            S.rect(nx, top - 1.5, nw, 2.5, GROUND)
            S.rect(nx, top + h - 1, nw, 2.5, GROUND)


# --------------------------------------------------------------------- icons


def icon_check(S, x, y, s=18, colour=GOOD):
    S.path(f"M{f(x)} {f(y + s * 0.55)} L{f(x + s * 0.38)} {f(y + s * 0.9)} L{f(x + s)} {f(y + s * 0.15)}", stroke=colour, sw=max(s / 7, 2), extra='stroke-linecap="round" stroke-linejoin="round"')


def icon_cross(S, x, y, s=18, colour=WARN, sw=None):
    sw = sw or max(s / 7, 2)
    S.line(x, y, x + s, y + s, colour, sw, cap="round")
    S.line(x + s, y, x, y + s, colour, sw, cap="round")


def icon_warning(S, x, y, s=18, colour=WARN):
    S.path(f"M{f(x + s / 2)} {f(y)} L{f(x + s)} {f(y + s)} L{f(x)} {f(y + s)} Z", stroke=colour, sw=2, extra='stroke-linejoin="round"')
    S.line(x + s / 2, y + s * 0.38, x + s / 2, y + s * 0.68, colour, 2, cap="round")
    S.circle(x + s / 2, y + s * 0.84, 1.3, colour)


def icon_padlock(S, x, y, s=12, colour=TEXT):
    S.rect(x, y + s * 0.45, s, s * 0.6, colour, rx=1.5)
    S.path(f"M{f(x + s * 0.2)} {f(y + s * 0.45)} V{f(y + s * 0.3)} A{f(s * 0.3)} {f(s * 0.3)} 0 0 1 {f(x + s * 0.8)} {f(y + s * 0.3)} V{f(y + s * 0.45)}", stroke=colour, sw=max(s / 7, 1.5))


def icon_dot(S, x, y, colour=ACCENT, r=4):
    S.circle(x, y, r, colour)


# ------------------------------------------------------------------- widgets


def focus_ring(S, x, y, w, h, rx=4):
    """2 px ring in the focus colour, one pixel away from the control (R11.2)."""
    S.rect(x - 2, y - 2, w + 4, h + 4, "none", stroke=FOCUS, sw=2, rx=rx + 2)


def button(S, x, y, w, h, label, kind="normal", focus=False, size=16, note=None, align="center"):
    """kind: normal, primary, disabled, chosen (a pressed toggle, with a tick mark)."""
    surface = S.bg
    if kind == "primary":
        S.rect(x, y, w, h, ACCENT, rx=4)
        fill, bg = INK, ACCENT
    elif kind == "disabled":
        S.rect(x + 0.5, y + 0.5, w - 1, h - 1, "none", stroke=DIVIDER, rx=4, dash="4 3")
        fill, bg = MUTED, surface
    else:
        S.rect(x, y, w, h, RAISED, stroke=TEXT if kind == "chosen" else LINE, sw=2 if kind == "chosen" else 1, rx=4)
        fill, bg = TEXT, RAISED
    tx = x + w / 2 if align == "center" else x + 16
    S.text(tx, y + h / 2 + size * 0.36, label, size, fill, anchor="middle" if align == "center" else "start", bg=bg)
    if focus:
        focus_ring(S, x, y, w, h)
    if note:
        S.text(x + w + 14, y + h / 2 + 5, note, 13, MUTED, bg=surface)
    S.bg = surface


def field(S, x, y, w, h, value, focus=False, mono=False, size=16, placeholder=False):
    surface = S.bg
    S.rect(x, y, w, h, BG, stroke=LINE, rx=4)
    S.text(x + 12, y + h / 2 + size * 0.36, value, size, MUTED if placeholder else TEXT, mono=mono, bg=BG)
    if focus:
        focus_ring(S, x, y, w, h)
        if not placeholder:
            cx = x + 12 + text_width(value, size, mono) + 2
            S.line(cx, y + 8, cx, y + h - 8, TEXT, 1.5)
    S.bg = surface


def chooser(S, x, y, w, h, value, focus=False, enabled=True):
    """A value with Left and Right arrows (the settings and the lobby's match settings)."""
    surface = S.bg
    if enabled:
        S.rect(x, y, w, h, RAISED, stroke=LINE, rx=4)
        col, bg = TEXT, RAISED
    else:
        S.rect(x + 0.5, y + 0.5, w - 1, h - 1, "none", stroke=DIVIDER, rx=4, dash="4 3")
        col, bg = MUTED, surface
    m = y + h / 2
    S.path(f"M{f(x + 18)} {f(m - 6)} L{f(x + 11)} {f(m)} L{f(x + 18)} {f(m + 6)}", stroke=col, sw=2, extra='stroke-linecap="round" stroke-linejoin="round"')
    S.path(f"M{f(x + w - 18)} {f(m - 6)} L{f(x + w - 11)} {f(m)} L{f(x + w - 18)} {f(m + 6)}", stroke=col, sw=2, extra='stroke-linecap="round" stroke-linejoin="round"')
    S.text(x + w / 2, m + 6, value, 16, col, anchor="middle", bg=bg)
    if focus:
        focus_ring(S, x, y, w, h)
    S.bg = surface


def slider(S, x, y, w, frac, label, focus=False):
    surface = S.bg
    S.rect(x, y + 14, w, 4, RAISED, stroke=LINE, rx=2)
    S.rect(x, y + 14, w * frac, 4, TEXT, rx=2)
    S.rect(x + w * frac - 5, y + 6, 10, 20, TEXT, rx=2)
    S.text(x + w + 16, y + 22, label, 16, TEXT, bg=surface)
    if focus:
        focus_ring(S, x - 6, y, w + 12, 32)


def toggle(S, x, y, on, focus=False):
    """On or off, always with the word (not by colour alone)."""
    surface = S.bg
    S.rect(x, y, 96, 32, RAISED, stroke=LINE, rx=4)
    S.rect(x + (50 if on else 3), y + 3, 43, 26, TEXT if on else PANEL, stroke=None if on else LINE, rx=3)
    S.text(x + (71.5 if on else 24.5), y + 22, "On" if on else "Off", 16, INK if on else TEXT, anchor="middle", bg=TEXT if on else PANEL)
    if on:
        pass
    if focus:
        focus_ring(S, x, y, 96, 32)
    S.bg = surface


def mute_button(S, x, y, muted=False, focus=False):
    """Mute in the chat panel (10.11): an icon button. Muted: pressed in, warning colour, a slash."""
    surface = S.bg
    w, h = 40, 32
    if muted:
        S.rect(x, y, w, h, BG, stroke=WARN, sw=2, rx=4)
        S.line(x + 3, y + 3, x + w - 3, y + 3, INK, 3)
        col, dy = WARN, 1.5
    else:
        S.rect(x, y, w, h, RAISED, stroke=LINE, rx=4)
        col, dy = TEXT, 0
    cx, cy = x + 15, y + h / 2 + dy
    S.path(f"M{f(cx - 7)} {f(cy - 3.5)} H{f(cx - 3)} L{f(cx + 3)} {f(cy - 8)} V{f(cy + 8)} L{f(cx - 3)} {f(cy + 3.5)} H{f(cx - 7)} Z", fill=col)
    if muted:
        S.line(x + 8, y + 6 + dy, x + w - 8, y + h - 6 + dy, WARN, 2.5, cap="round")
    else:
        for rr in (5, 9):
            S.path(f"M{f(cx + 6)} {f(cy - rr)} A{rr} {rr} 0 0 1 {f(cx + 6)} {f(cy + rr)}", stroke=col, sw=1.6, extra='stroke-linecap="round"')
    if focus:
        focus_ring(S, x, y, w, h)
    S.bg = surface


def scrollbar(S, x, y, h, frac_start, frac_len):
    S.rect(x, y, 6, h, RAISED, rx=3)
    S.rect(x, y + h * frac_start, 6, h * frac_len, MUTED, rx=3)


# --------------------------------------------------------------------- arena

ARENA_W, ARENA_H = 960, 1680  # section 12.5, layout `duel`: extent along x (towards the opponent), then along y (across)
CENTRE_X = ARENA_W // 2  # the centre line; seat 0 deploys below it
WALL_LAYOUTS = {2: [(480, 504, 30, 60), (480, 1176, 30, 60)]}  # "Two pillars"


class View:
    """The camera of section 10.12 for seat 0: world +x points up the screen.

    rect is the arena view (x, y, w, h); focus is drawn at its centre.
    """

    def __init__(self, rect, focus, scale):
        self.rect, self.focus, self.s = rect, focus, scale
        self.cx, self.cy = rect[0] + rect[2] / 2, rect[1] + rect[3] / 2

    @staticmethod
    def fit(rect, wx0, wx1, wy0, wy1):
        """The fit of section 10.12: the scale at which a world rectangle fits the view
        with a margin of 5% of the view's size on every side."""
        return min(rect[2] * 0.9 / (wy1 - wy0), rect[3] * 0.9 / (wx1 - wx0))

    def p(self, wx, wy):
        return (self.cx + (wy - self.focus[1]) * self.s, self.cy - (wx - self.focus[0]) * self.s)

    def box(self, wx0, wx1, wy0, wy1):
        x0, y0 = self.p(wx1, wy0)
        x1, y1 = self.p(wx0, wy1)
        return x0, y0, x1 - x0, y1 - y0


def arena(S, v, walls=2, grid=False, zone=True):
    """Ground, walls, centre line and the local deploy zone, clipped to the view."""
    x, y, w, h = v.rect
    cid = S.uid()
    S.defs.append(f'<clipPath id="{cid}"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath>')
    S.add(f'<g clip-path="url(#{cid})">')
    S.rect(x, y, w, h, BG)
    S.rect(*v.box(0, ARENA_W, 0, ARENA_H), GROUND, stroke=DIVIDER)
    if grid:
        for gx in range(0, ARENA_W + 1, 10):
            a, b = v.p(gx, 0), v.p(gx, ARENA_H)
            S.line(a[0], a[1], b[0], b[1], "#262B33", 1)
        for gy in range(0, ARENA_H + 1, 10):
            a, b = v.p(0, gy), v.p(ARENA_W, gy)
            S.line(a[0], a[1], b[0], b[1], "#262B33", 1)
    a, b = v.p(CENTRE_X, 0), v.p(CENTRE_X, ARENA_H)
    S.line(a[0], a[1], b[0], b[1], ZONE, 1.5, dash="14 8")
    if zone:
        S.rect(*v.box(0, CENTRE_X, 0, ARENA_H), "none", stroke=ZONE, sw=2)
    for wx, wy, hw, hh in WALL_LAYOUTS.get(walls, []):
        bx = v.box(wx - hw, wx + hw, wy - hh, wy + hh)
        S.rect(*bx, WALL)
        # walls carry a hatch as well as their colour
        hid = S.uid()
        S.defs.append(f'<clipPath id="{hid}"><rect x="{f(bx[0])}" y="{f(bx[1])}" width="{f(bx[2])}" height="{f(bx[3])}"/></clipPath>')
        S.add(f'<g clip-path="url(#{hid})">' + "".join(
            f'<line x1="{f(bx[0] + i)}" y1="{f(bx[1])}" x2="{f(bx[0] + i - bx[3])}" y2="{f(bx[1] + bx[3])}" stroke="{GROUND}" stroke-width="2"/>'
            for i in range(0, int(bx[2] + bx[3]) + 12, 12)
        ) + "</g>")
        S.rect(*bx, "none", stroke=TEXT, sw=1)
    return cid  # caller closes the group with end_arena


def end_arena(S):
    S.add("</g>")


def pack_units(pack, wx, wy):
    """World positions of a pack's units. The pack's width runs across the screen (world y)."""
    _name, kind, rows, cols, _cost = PACK[pack]
    r = KINDS[kind][0]
    sp = 2.5 * r
    out = []
    for i in range(rows):
        for j in range(cols):
            out.append((wx + (i - (rows - 1) / 2) * sp, wy + (j - (cols - 1) / 2) * sp))
    return out


def pack_box(pack, wx, wy):
    """World box (x0, x1, y0, y1) of a pack: section 12.2, width across the screen."""
    _name, kind, rows, cols, _cost = PACK[pack]
    r = KINDS[kind][0]
    sp = 2.5 * r
    hw = ((cols - 1) * sp + 2 * r) / 2
    hh = ((rows - 1) * sp + 2 * r) / 2
    return wx - hh, wx + hh, wy - hw, wy + hw


def draw_pack(S, v, pack, wx, wy, team, state="plain", facing=0, ghost=False, invalid=False, label=None):
    """state: plain (a locked pack or another player's: no mark), movable (a pack of this
    round: an outline in the success colour and a tint on the ground of its box).
    A ghost is translucent; an invalid one is in the warning colour with a cross.
    """
    kind = PACK[pack][1]
    r = KINDS[kind][0] * v.s
    bx = v.box(*pack_box(pack, wx, wy))
    pad = 5
    ox, oy, ow, oh = bx[0] - pad, bx[1] - pad, bx[2] + 2 * pad, bx[3] + 2 * pad
    if state == "movable" and not ghost:
        S.rect(ox, oy, ow, oh, GOOD, opacity=0.16, rx=2)
        S.rect(ox, oy, ow, oh, "none", stroke=GOOD, sw=2, rx=2)
    if ghost:
        S.rect(ox, oy, ow, oh, WARN if invalid else TEXT, opacity=0.14, rx=2)
        S.rect(ox, oy, ow, oh, "none", stroke=WARN if invalid else TEXT, sw=2, rx=2, dash="6 4")
    for ux, uy in pack_units(pack, wx, wy):
        px, py = v.p(ux, uy)
        if ghost and invalid:
            unit(S, px, py, kind, None, r, facing, colour=WARN, opacity=0.8)
        else:
            unit(S, px, py, kind, team, r, facing, opacity=0.6 if ghost else None)
    if invalid:
        icon_cross(S, ox + ow / 2 - 13, oy + oh / 2 - 13, 26, TEXT, 4)
    if label is not None:
        # the pack's name and the round it was bought (section 10.5)
        S.text(ox + ow / 2, oy - 12, f"{pack} · R{label}", 13, MUTED, anchor="middle", bg=GROUND)
    return ox, oy, ow, oh


def selection_outline(S, ox, oy, ow, oh):
    """Selection is an outline shape: corner brackets outside the pack's box (R11.4)."""
    g, L = 5, 12
    x0, y0, x1, y1 = ox - g, oy - g, ox + ow + g, oy + oh + g
    for (cx, cy, dx, dy) in ((x0, y0, 1, 1), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)):
        S.path(f"M{f(cx + dx * L)} {f(cy)} L{f(cx)} {f(cy)} L{f(cx)} {f(cy + dy * L)}", stroke=FOCUS, sw=3, extra='stroke-linejoin="miter"')


# ------------------------------------------------------------------ contrast


def _lum(hexcol):
    v = [int(hexcol[i : i + 2], 16) / 255 for i in (1, 3, 5)]
    v = [c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4 for c in v]
    return 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2]


def contrast(a, b):
    la, lb = _lum(a), _lum(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
