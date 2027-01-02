#!/usr/bin/env python3
"""Writes `straight.ttf`, the font of straight lines that ships.

python3 make.py        needs fontTools and shapely (4.69.1 and 2.1.2 wrote it)

Each letter is a list of strokes, each a run of points along its middle. The
strokes of a letter are joined here into outlines that do not overlap, meet or
touch, since a sketch refuses two that do. `check` holds every letter to that.
"""

from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from shapely import LineString, box, unary_union
from shapely.geometry.polygon import orient

HERE = Path(__file__).parent
# No date, so that the same source gives the same bytes.
HEAD = {"created": 0, "modified": 0}

UNITS = 1000
CAPITAL = 700  # also how tall b, d, f, h, k, l and t stand
SMALL = 500  # how tall x stands
BELOW = -200  # how low g, j, p, q and y reach
WIDE = 90  # a stroke
SIDE = 60  # the space on each side of a letter
# No two outlines of a letter come nearer than this, and no side is shorter
# than SHORT.
GAP = 50
SHORT = 12

# A letter: its strokes. `o` closes a stroke. Strokes run along their
# middles, 45 inside the edge that they draw, and one that ends on a line that
# the letter is cut at ends beyond it.
CAPITALS = {
    "A": ["0,-150 260,700 520,-150", "100,205 420,205"],
    "B": ["45,45 45,655 315,655 405,565 405,455 315,365 45,365", "315,365 415,265 415,145 315,45 45,45 45,365"],
    "C": ["460,655 165,655 45,535 45,165 165,45 460,45"],
    "D": ["45,45 45,655 315,655 435,535 435,165 315,45 45,45 o"],
    "E": ["420,655 45,655 45,45 420,45", "45,365 360,365"],
    "F": ["420,655 45,655 45,0", "45,365 360,365"],
    "G": ["480,655 165,655 45,535 45,165 165,45 435,45 435,335 250,335"],
    "H": ["45,0 45,700", "435,0 435,700", "45,350 435,350"],
    "I": ["45,0 45,700"],
    "J": ["355,700 355,165 235,45 0,45"],
    "K": ["45,0 45,700", "45,230 560,745", "175,360 535,-0"],
    "L": ["45,700 45,45 400,45"],
    "M": ["45,0 45,700", "555,0 555,700", "45,655 300,300 555,655"],
    "N": ["45,0 45,700", "455,0 455,700", "45,640 455,60"],
    "O": ["45,165 45,535 165,655 335,655 455,535 455,165 335,45 165,45 o"],
    "P": ["45,0 45,655 305,655 405,555 405,385 305,285 45,285"],
    "Q": ["45,165 45,535 165,655 335,655 455,535 455,165 335,45 165,45 o", "300,200 520,-20"],
    "R": ["45,0 45,655 305,655 405,555 405,415 305,315 45,315", "225,315 430,-95"],
    "S": ["450,655 145,655 45,555 45,460 145,360 305,360 405,260 405,145 305,45 0,45"],
    "T": ["0,655 460,655", "230,655 230,0"],
    "U": ["45,700 45,165 165,45 315,45 435,165 435,700"],
    "V": ["0,850 250,0 500,850"],
    "W": ["0,850 190,-20 370,590 550,-20 740,850"],
    "X": ["0,-85 500,785", "0,785 500,-85"],
    "Y": ["-10,785 250,335 510,785", "250,335 250,0"],
    "Z": ["0,655 400,655 60,45 460,45"],
}
SMALLS = {
    "a": ["40,455 265,455 365,355 365,0", "365,275 145,275 45,205 45,115 115,45 365,45"],
    "b": ["45,700 45,45 275,45 375,145 375,355 275,455 45,455"],
    "c": ["370,455 145,455 45,355 45,145 145,45 370,45"],
    "d": ["375,700 375,45 145,45 45,145 45,355 145,455 375,455"],
    "e": ["400,45 145,45 45,145 45,355 145,455 275,455 375,355 375,235 45,235"],
    "f": ["320,655 215,655 125,565 125,0", "0,455 290,455"],
    "g": ["375,45 145,45 45,145 45,355 145,455 375,455 375,-65 285,-155 60,-155"],
    "h": ["45,0 45,700", "45,455 275,455 375,355 375,0"],
    "i": ["45,0 45,500", "45,600 45,700"],
    "j": ["135,500 135,-65 45,-155 0,-155", "135,600 135,700"],
    "k": ["45,0 45,700", "45,160 480,595", "150,265 455,-40"],
    "l": ["45,700 45,125 125,45 170,45"],
    "m": ["45,0 45,455 235,455 320,370 320,0", "245,455 510,455 595,370 595,0"],
    "n": ["45,0 45,455 275,455 375,355 375,0"],
    "o": ["45,145 45,355 145,455 275,455 375,355 375,145 275,45 145,45 o"],
    "p": ["45,-200 45,455 275,455 375,355 375,145 275,45 45,45"],
    "q": ["375,-200 375,455 145,455 45,355 45,145 145,45 375,45"],
    "r": ["45,0 45,455 310,455"],
    "s": ["370,455 145,455 45,365 145,250 235,250 335,145 235,45 0,45"],
    "t": ["125,700 125,135 215,45 320,45", "0,455 300,455"],
    "u": ["45,500 45,145 145,45 375,45", "375,500 375,0"],
    "v": ["0,630 210,0 420,630"],
    "w": ["0,650 160,0 310,420 460,0 620,650"],
    "x": ["0,-70 420,570", "0,570 420,-70"],
    "y": ["45,500 45,145 145,45 375,45", "375,500 375,-65 285,-155 60,-155"],
    "z": ["0,455 320,455 60,45 380,45"],
}
FIGURES = {
    "0": ["45,165 45,535 165,655 295,655 415,535 415,165 295,45 165,45 o"],
    "1": ["0,520 165,655 165,45", "0,45 300,45", "165,700 165,45"],
    "2": ["0,655 305,655 405,555 405,425 45,125 45,45 450,45"],
    "3": ["0,655 305,655 405,555 405,460 305,360 100,360", "305,360 405,260 405,145 305,45 0,45"],
    "4": ["355,700 355,0", "355,700 20,205 480,205"],
    "5": ["430,655 45,655 45,395 305,395 405,295 405,145 305,45 0,45"],
    "6": ["400,655 145,655 45,555 45,145 145,45 305,45 405,145 405,285 305,385 45,385"],
    "7": ["0,655 390,655 130,-50"],
    "8": ["145,360 55,450 55,565 145,655 315,655 405,565 405,450 315,360 o", "145,360 45,260 45,145 145,45 315,45 415,145 415,260 315,360 o"],
    "9": ["50,45 305,45 405,145 405,555 305,655 145,655 45,555 45,415 145,315 405,315"],
}
MARKS = {
    "!": ["45,220 45,700", "45,0 45,100"],
    '"': ["45,450 45,700", "225,450 225,700"],
    "#": ["150,0 150,700", "410,0 410,700", "0,220 560,220", "0,480 560,480"],
    "$": ["450,595 145,595 45,510 45,435 145,350 305,350 405,265 405,190 305,105 0,105", "225,595 225,730", "225,105 225,-30"],
    "%": ["45,455 45,655 215,655 215,455 o", "525,45 525,245 695,245 695,45 o", "130,-90 610,790"],
    "&": ["560,-105 105,460 105,585 175,655 265,655 335,585 335,490 45,235 45,125 125,45 305,45 500,240 500,330"],
    "'": ["45,450 45,700"],
    "(": ["240,740 45,545 45,85 240,-110"],
    ")": ["-30,740 165,545 165,85 -30,-110"],
    "*": ["190,330 190,700", "20,425 360,605", "20,605 360,425"],
    "+": ["220,130 220,570", "0,350 440,350"],
    ",": ["85,100 85,30 25,-110"],
    "-": ["0,350 300,350"],
    ".": ["50,0 50,100"],
    "/": ["-20,-145 400,845"],
    ":": ["50,0 50,100", "50,350 50,450"],
    ";": ["85,100 85,30 25,-110", "80,350 80,450"],
    "<": ["430,600 60,350 430,100"],
    "=": ["0,240 440,240", "0,460 440,460"],
    ">": ["-30,600 340,350 -30,100"],
    "?": ["0,655 265,655 355,565 355,455 195,310 195,200", "195,0 195,100"],
    "@": ["640,-45 145,-45 45,55 45,555 145,655 615,655 715,555 715,170 520,170 520,480 280,480 235,435 235,215 280,170 520,170"],
    "[": ["200,700 45,700 45,-60 200,-60"],
    "\\": ["-20,845 400,-145"],
    "]": ["0,700 155,700 155,-60 0,-60"],
    "^": ["0,380 200,660 400,380"],
    "_": ["0,-100 500,-100"],
    "`": ["0,730 180,570"],
    "{": ["260,700 185,700 130,645 130,400 60,320 130,240 130,-5 185,-60 260,-60"],
    "|": ["45,-110 45,750"],
    "}": ["0,700 75,700 130,645 130,400 200,320 130,240 130,-5 75,-60 0,-60"],
    "~": ["20,270 130,380 200,380 280,310 350,310 460,420"],
    "°": ["45,475 45,585 115,655 185,655 255,585 255,475 185,405 115,405 o"],
    "±": ["220,180 220,620", "0,400 440,400", "0,45 440,45"],
    "×": ["20,170 380,530", "20,530 380,170"],
    "Ø": ["45,165 45,535 165,655 335,655 455,535 455,165 335,45 165,45 o", "100,-120 400,820"],
    "µ": ["45,500 45,-200", "45,145 145,45 375,45", "375,500 375,0"],
}
# Where a letter's strokes are cut off: at its foot and its top.
CUT = {
    **dict.fromkeys(CAPITALS, (0, CAPITAL)),
    **dict.fromkeys(FIGURES, (0, CAPITAL)),
    **dict.fromkeys(SMALLS, (0, CAPITAL)),
    **dict.fromkeys("vwxz", (0, SMALL)),
    **dict.fromkeys("gjpqy", (BELOW, CAPITAL)),
    **dict.fromkeys("%&?/\\", (0, CAPITAL)),
    }


def drawn(middle):
    """What a stroke along `middle` covers."""
    return LineString(middle).buffer(
        WIDE / 2, cap_style="flat", join_style="mitre", mitre_limit=6
    )


def outlines(letter, strokes):
    """The letter's outlines in whole units, each once round, and the holes
    the other way."""
    middles = []
    for stroke in strokes:
        points = [tuple(map(float, p.split(","))) for p in stroke.split() if p != "o"]
        if stroke.endswith("o"):
            # Closed by a second lap of its first side, so that every corner
            # is one.
            points += points[:2]
        middles.append(points)
    foot, top = CUT.get(letter, (-1000, 2000))
    cut = box(-1000, foot, 3000, top)
    whole = unary_union([drawn(middle) for middle in middles]).intersection(cut)
    # Two flat ends at one point leave the corner between them out, which a
    # stroke that runs on through the point draws.
    ends = [end for middle in middles for end in (middle[:2], middle[:-3:-1])]
    for i, (at, come) in enumerate(ends):
        for other, go in ends[:i]:
            if at == other:
                corner = drawn([come, at, go]).intersection(cut)
                left_out = corner.difference(whole).area
                assert left_out < 1, f"{letter}: a corner at {at} is left out"
    parts = getattr(whole, "geoms", [whole])
    rings = []
    for part in parts:
        part = orient(part, sign=-1.0)
        rings += [part.exterior, *part.interiors]
    left = min(ring.bounds[0] for ring in rings)
    return [clean([(round(x - left), round(y)) for x, y in ring.coords[:-1]]) for ring in rings]


def clean(ring):
    """`ring` with no point twice, and none that lies on a straight line."""
    while True:
        n = len(ring)
        for i, (x, y) in enumerate(ring):
            (a, b), (c, d) = ring[i - 1], ring[(i + 1) % n]
            bend = (x - a) * (d - y) - (y - b) * (c - x)
            long = max(abs(x - a), abs(y - b)) * max(abs(c - x), abs(d - y))
            if abs(bend) * 200 <= long:
                del ring[i]
                break
        else:
            return ring


def check(letter, rings):
    lines = [LineString([*ring, ring[0]]) for ring in rings]
    for i, line in enumerate(lines):
        assert line.is_simple, f"{letter}: an outline crosses itself"
        sides = zip(rings[i], [*rings[i][1:], rings[i][0]], strict=True)
        short = min(LineString(side).length for side in sides)
        assert short >= SHORT, f"{letter}: a side of {short:.1f}"
        for other in lines[:i]:
            gap = line.distance(other)
            assert gap >= GAP, f"{letter}: outlines {gap:.1f} apart"


def main():
    letters = {**CAPITALS, **SMALLS, **FIGURES, **MARKS}
    asked = set(map(chr, range(33, 127))) | set("°±×Øµ")
    assert set(letters) == asked, asked ^ set(letters)
    glyphs, widths, characters = {}, {}, {0x20: "space"}
    pen = TTGlyphPen(None)
    glyphs[".notdef"] = pen.glyph()
    widths[".notdef"] = (UNITS // 2, 0)
    glyphs["space"] = TTGlyphPen(None).glyph()
    widths["space"] = (300, 0)
    for letter in sorted(letters):
        strokes = letters[letter]
        rings = outlines(letter, strokes)
        check(letter, rings)
        pen = TTGlyphPen(None)
        for ring in rings:
            ring = [(x + SIDE, y) for x, y in ring]
            pen.moveTo(ring[0])
            for point in ring[1:]:
                pen.lineTo(point)
            pen.closePath()
        name = f"uni{ord(letter):04X}"
        glyphs[name] = pen.glyph()
        right = max(x for ring in rings for x, _ in ring)
        widths[name] = (right + 2 * SIDE, SIDE)
        characters[ord(letter)] = name
    # The other sign for micro.
    characters[0x3BC] = characters[0xB5]

    font = FontBuilder(UNITS, isTTF=True)
    font.setupGlyphOrder(list(glyphs))
    font.setupCharacterMap(characters)
    font.setupGlyf(glyphs)
    font.setupHorizontalMetrics(widths)
    font.setupHorizontalHeader(ascent=800, descent=-300)
    font.setupNameTable(
        {
            "familyName": "Straight",
            "styleName": "Regular",
            "version": "Version 1.000",
            "licenseDescription": "MIT OR Apache-2.0",
        }
    )
    # `fsType` 0: it may be put in any document.
    font.setupOS2(
        fsType=0, sCapHeight=CAPITAL, sxHeight=SMALL, sTypoAscender=800, sTypoDescender=-300,
        usWinAscent=800, usWinDescent=300, version=4,
    )
    font.setupPost(keepGlyphNames=False)
    font.updateHead(**HEAD)
    font.font.recalcTimestamp = False
    font.save(HERE / "straight.ttf")


if __name__ == "__main__":
    main()
