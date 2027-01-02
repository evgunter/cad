#!/usr/bin/env python3
"""Writes the fonts of this directory. Each letter is one case.

python3 make.py        needs fontTools (4.69.1 wrote what is here)
"""

import sys
from pathlib import Path

from fontTools.cffLib.CFFToCFF2 import convertCFFToCFF2
from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.misc.fixedTools import fixedToFloat
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib.tables.TupleVariation import TupleVariation

HERE = Path(__file__).parent
# No date, so that the same source gives the same bytes.
HEAD = {"created": 0, "modified": 0}


def closed(pen, points):
    pen.moveTo(points[0])
    for point in points[1:]:
        pen.lineTo(point)
    pen.closePath()


def drawn(*contours, parts=()):
    pen = TTGlyphPen(dict.fromkeys(name for name, _ in parts))
    for contour in contours:
        closed(pen, contour)
    for name, transform in parts:
        pen.addComponent(name, transform)
    return pen.glyph()


def box(left=100, right=500, top=500):
    return [(left, 0), (left, top), (right, top), (right, 0)]


SCALE = fixedToFloat(11469, 14)  # 0.7, as a font can say it
TWICE = fixedToFloat(32767, 14)  # the largest scale there is

CASES = {
    # Sound letters.
    "a": drawn(box()),
    "c": drawn(box()),
    "H": drawn(box(top=700)),
    "x": drawn(box(top=450)),
    # Its rule takes it out, and `d` has no shape besides.
    "b": drawn(box()),
    "d": drawn(),
    # Nothing shows of these: one point, one line, a line there and back by a
    # corner, a box and the same box backwards, and no contour.
    "p": drawn([(50, 50)] * 4),
    "q": drawn([(0, 0), (100, 50), (300, 150)]),
    "r": drawn([(0, 0), (100, 200), (300, 50), (100, 200)]),
    "s": drawn(box(), box()[::-1]),
    "t": drawn(),
    # These show: a figure of eight, whose halves have areas that cancel, and
    # a box beside a lone point.
    "u": drawn([(0, 0), (200, 200), (200, 0), (0, 200)]),
    "v": drawn(box(), [(700, 700)]),
    # Its rule gives it a blank, by itself, before `j`, and with `l`.
    "n": drawn(box()),
    "A": drawn(box()),
    "j": drawn(box()),
    "k": drawn(box()),
    "l": drawn(box()),
    "m": drawn(box()),
    # Blank by itself: its rule gives it a shape, and another blank.
    "w": drawn(),
    "y": drawn([(0, 0), (100, 50), (300, 150)]),
    # Blank by itself, and its rule gives it a blank and a shape.
    "e": drawn(),
    # A mark with no shape.
    "acute": drawn(),
    "space": drawn(),
    # `||>` is one arrow, drawn in the last cell alone.
    "bar": drawn(box(250, 350)),
    "greater": drawn(box()),
    # Scaled once, twice, and to more than a number can hold.
    "f": drawn(parts=[("a", (SCALE, 0, 0, SCALE, 10, 20))]),
    "g": drawn(parts=[("f", (SCALE, 0, 0, SCALE, 0, 0))]),
    "alpha": drawn(box()),
    "alef": drawn(box()),
    "bet": drawn(box()),
    "gimel": drawn(box()),
    "dalet": drawn(box()),
    "arabic": drawn(box()),
}
CHARACTERS = {"bar": "|", "greater": ">", "alpha": "α", "alef": "א", "bet": "ב"}
CHARACTERS |= {"gimel": "ג", "dalet": "ד", "arabic": "ا"}
CHARACTERS |= {"acute": "\u0301", "space": " "}
RESULTS = {
    "blank": drawn(),
    "narrow": drawn(),
    "joined": drawn(),
    "arrow": drawn(box(100, 550)),
    "shaped": drawn(box()),
    "beside": drawn(box(-400, 500)),
    "greek": drawn(box()),
}
# What the shaper splits, joins or swaps by itself: each line has what the font
# maps to a blank glyph, beside what it maps to a box.
SPLIT_BLANK = "\u0415\u0410\u11a8\u0e4d"
SPLIT = "\u0308\u1100\u1161\uac00\u0e01\u0e32"
JOINED_BLANK = "\u00ef\ufb2a\ufe91\u2010"
JOINED = "i\u05e9\u05c1\u0628\ufe8f\ufe90\ufe92"

RULES = """
languagesystem DFLT dflt;
languagesystem latn dflt;
languagesystem grek dflt;
languagesystem hebr dflt;
feature ccmp {
    sub b by NULL;
    sub d by NULL;
    sub e by blank shaped;
    sub n by blank;
    sub w by shaped;
    sub y by blank;
    sub A' j by narrow;
    script grek;
    sub alpha by greek;
} ccmp;
feature liga {
    sub k l by joined;
    sub bet gimel by joined;
} liga;
feature calt {
    lookup BARS {
        ignore sub bar bar' ;
        sub bar' bar greater by blank;
    } BARS;
    lookup LAST_BAR { sub blank bar' greater by blank; } LAST_BAR;
    lookup ARROW { sub blank blank greater' by arrow; } ARROW;
    lookup BESIDE { sub joined [m dalet]' by beside; } BESIDE;
} calt;
"""


def rules():
    cases = dict(CASES)
    # Each is twice the one before it.
    chain = [f"z{n}" for n in range(20)]
    cases |= {
        name: drawn(parts=[(part, (TWICE, 0, 0, TWICE, 0, 0))])
        for name, part in zip([*chain, "z"], ["a", *chain], strict=True)
    }
    glyphs = {".notdef": drawn(box()), **cases, **RESULTS}
    font = FontBuilder(1000, isTTF=True)
    font.setupGlyphOrder(list(glyphs))
    named = [name for name in cases if len(name) == 1 or name in CHARACTERS]
    font.setupCharacterMap({ord(CHARACTERS.get(name, name)): name for name in named})
    font.setupGlyf(glyphs)
    # The box around `z` is past what a font can say.
    font.font.recalcBBoxes = False
    table = font.font["glyf"]
    for name in glyphs:
        table[name].recalcBounds(table)
        for side in ("xMin", "yMin", "xMax", "yMax"):
            setattr(table[name], side, min(getattr(table[name], side), 32767))
    font.setupHorizontalMetrics(
        {name: (0 if name == "narrow" else 600, table[name].xMin) for name in glyphs}
    )
    finish(font, "Rules")
    addOpenTypeFeaturesFromString(font.font, RULES)
    font.save(HERE / "rules.ttf")


# One of each run of characters that may leave nothing.
BLANK = "\u00ad\u034f\u061c\u115f\u17b4\u180e\u200b\u202a\u2060\u2800"
BLANK += "\u3164\ufe0f\ufeff\uffa0\ufff0\U0001bca0\U0001d159\U0001d173\U000e0001"


def shaper():
    """A font with no rules, so that what is blank is the shaper's choice."""
    glyphs = {".notdef": drawn(box())}
    blanks = SPLIT_BLANK + JOINED_BLANK
    for character in blanks + SPLIT + JOINED:
        shape = drawn() if character in blanks else drawn(box())
        glyphs[f"u{ord(character):04X}"] = shape
    font = truetype(
        glyphs, {int(name[1:], 16): name for name in glyphs if name != ".notdef"}
    )
    finish(font, "Shaper")
    font.save(HERE / "shaper.ttf")


def truetype(glyphs, characters):
    font = FontBuilder(1000, isTTF=True)
    font.setupGlyphOrder(list(glyphs))
    font.setupCharacterMap(characters)
    font.setupGlyf(glyphs)
    table = font.font["glyf"]
    font.setupHorizontalMetrics({name: (600, table[name].xMin) for name in glyphs})
    return font


def curve():
    pen = TTGlyphPen(None)
    pen.moveTo((0, 0))
    pen.qCurveTo((0, 500), (300, 500))
    pen.lineTo((300, 0))
    pen.closePath()
    return pen.glyph()


def square(low, high):
    return [(low, low), (low, high), (high, high), (high, low)]


# How outlines stand to each other: one letter for each way.
OUTLINES = {
    "H": drawn(box(top=700)),
    # A ring of straight sides, and one whose hole is listed first.
    "O": drawn(square(0, 600), square(100, 500)[::-1]),
    "Q": drawn(square(100, 500)[::-1], square(0, 600)),
    # No advance, so that the letter after it stands inside. `M` runs one way
    # and `N` the other; `R` has a hole that `N` and `P` stand in.
    "M": drawn(square(0, 600)),
    "R": drawn(square(0, 600), square(100, 500)[::-1]),
    "N": drawn(square(200, 400)[::-1]),
    "P": drawn(square(200, 400)),
    # One outline in another that runs its way, two that touch, one that
    # crosses itself, and a curve.
    "D": drawn(square(0, 600), square(100, 500)),
    "T": drawn(square(0, 300), square(300, 600)),
    "X": drawn([(0, 0), (400, 400), (400, 0), (0, 400)]),
    "C": curve(),
    # `f` and `i` join. `s` before `t` has its dot above it, listed first.
    "f": drawn(box(0, 200, 700)),
    "i": drawn(box(0, 100), [(0, 600), (0, 700), (100, 700), (100, 600)]),
    "s": drawn(square(0, 300)),
    "t": drawn(square(0, 300)),
    # A side of two segments, which are in one line.
    "L": drawn([(0, 0), (0, 200), (0, 500), (300, 500), (300, 0)]),
    # A letter, and an accent that is a glyph of its own.
    "e": drawn(box(0, 400)),
    "acute": drawn([(100, 600), (100, 700), (300, 700), (300, 600)]),
}
MADE_OF = {
    "f_i": drawn(box(0, 200, 700), box(300, 400)),
    "s_dot": drawn([(0, 400), (0, 700), (300, 700), (300, 400)], square(0, 300)),
}


def outlines():
    glyphs = {".notdef": drawn(box()), **OUTLINES, **MADE_OF}
    characters = {ord(name): name for name in OUTLINES if len(name) == 1}
    font = truetype(glyphs, {**characters, 0x301: "acute"})
    table = font.font["glyf"]
    still = ("M", "R", "acute")
    font.setupHorizontalMetrics(
        {name: (0 if name in still else 1000, table[name].xMin) for name in glyphs}
    )
    finish(font, "Outlines", capitals=700)
    addOpenTypeFeaturesFromString(
        font.font,
        """
        languagesystem DFLT dflt;
        languagesystem latn dflt;
        feature liga { sub f i by f_i; } liga;
        feature calt { sub s' t by s_dot; } calt;
        """,
    )
    font.save(HERE / "outlines.ttf")


def variable():
    """A box that a heavier weight makes 200 wider, and its advance as well. Its
    default is between the ends of the axis."""
    font = truetype({".notdef": drawn(box()), "a": drawn(box())}, {ord("a"): "a"})
    finish(font, "Variable")
    font.setupFvar([("wght", 100, 400, 900, "Weight")], [])
    wider = [(0, 0), (0, 0), (200, 0), (200, 0), (0, 0), (200, 0), (0, 0), (0, 0)]
    lighter = [(-x // 2, y) for x, y in wider]
    ends = {(0, 1, 1): wider, (-1, -1, 0): lighter}
    font.setupGvar(
        {"a": [TupleVariation({"wght": end}, moves) for end, moves in ends.items()]}
    )
    font.save(HERE / "variable.ttf")


def postscript(name, matrix, capitals=0, shared=""):
    """A PostScript font whose `a` stands between whole units, and whose space
    stands for each character that may be blank as well, and for those `shared`."""
    font = FontBuilder(1000, isTTF=False)
    font.setupGlyphOrder([".notdef", "a", "H", "space"])
    characters = dict.fromkeys(map(ord, " " + BLANK + shared), "space")
    font.setupCharacterMap({ord("a"): "a", ord("H"): "H", **characters})
    glyphs = {}
    points = {
        ".notdef": [],
        "a": [(0.5, 0), (10.25, 400.75 + 1 / 65536), (300 + 1 / 65536, 0)],
        "H": box(top=700),
        "space": [],
    }
    for glyph, contour in points.items():
        pen = T2CharStringPen(600, None, roundTolerance=0)
        if contour:
            closed(pen, contour)
        glyphs[glyph] = pen.getCharString()
    font.setupCFF(name, {"FontMatrix": matrix}, glyphs, {})
    # `H` is so wide that a hundred of them pass 2^21 units.
    widths = {glyph: 30_000 if glyph == "H" else 600 for glyph in glyphs}
    font.setupHorizontalMetrics({glyph: (width, 0) for glyph, width in widths.items()})
    finish(font, name, capitals)
    font.save(HERE / f"{name.lower()}.otf")
    return font.font


def finish(font, name, capitals=0):
    font.setupHorizontalHeader(ascent=800, descent=-200)
    font.setupNameTable({"familyName": f"Made {name}", "styleName": "Regular"})
    # Zero states no height for a capital.
    font.setupOS2(sCapHeight=capitals)
    font.setupPost()
    font.updateHead(**HEAD)
    font.font.recalcTimestamp = False


def main():
    rules()
    shaper()
    outlines()
    variable()
    fractions = postscript("Fractions", [0.001, 0, 0, 0.001, 0, 0])
    # The same outlines in the format that came after.
    convertCFFToCFF2(fractions)
    fractions.save(HERE / "fractions-2.otf")
    postscript("Slanted", [0.001, 0, 0.00025, 0.001, 0, 0], shared="·")
    # A slant that no fraction coarser than 2^-32 says, and a stated height
    # that is not the top of its `H`.
    postscript("Fine", [0.001, 0, 0.00033, 0.001, 0, 0], capitals=650)


if __name__ == "__main__":
    sys.exit(main())
