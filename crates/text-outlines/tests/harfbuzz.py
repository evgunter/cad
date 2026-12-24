#!/usr/bin/env python3
"""What HarfBuzz makes of some texts, for `src/tests/rules.rs` to hold the
newest reader to.

    python3 harfbuzz.py > harfbuzz.txt     needs uharfbuzz (HarfBuzz 15.0.0
                                           wrote what is here)

A row is a font, a text, and its glyphs: the glyph, the byte that it came
from, its place and its advance. In a row of outlines there follow the
numbers of each contour, its closing line left out where the font leaves it
unsaid.
"""

from pathlib import Path

import uharfbuzz as hb

FONTS = Path(__file__).parent / "fonts"
SHAPED = {
    "Caladea-Regular.ttf": ["AVATAR To We", "Größe", "R2 (Ø12.5)"],
    "Cantarell-Regular.otf": ["office fix", "e\u0301cole"],
    "NotoNaskhArabic-Regular.ttf": ["سلام", "بِسْمِ", "لا"],
    "NotoSansDevanagari-Regular.ttf": ["नमस्ते", "र्कि", "2 कि"],
    "JetBrainsMono-Regular-arrows.ttf": ["|||>", "->", "|-"],
    "made/rules.ttf": ["abc", "||>", "Aj", "klm", "בגד", "e"],
}
DRAWN = {
    "Caladea-Regular.ttf": "Z",
    "Cantarell-Regular.otf": "R",
    "made/rules.ttf": "fgv",
    "made/fractions.otf": "aH",
}


def say(number):
    return repr(int(number) if number == int(number) else number)


def outline(font, glyph):
    contours = []
    pen = hb.DrawFuncs()
    pen.set_move_to_func(lambda x, y, out: out.append([x, y]))
    pen.set_line_to_func(lambda x, y, out: out[-1].extend([x, y]))

    def curve(*points):
        points[-1][-1].extend(points[:-1])

    pen.set_quadratic_to_func(curve)
    pen.set_cubic_to_func(curve)
    pen.set_close_path_func(lambda out: None)
    font.draw_glyph(glyph, pen, contours)
    # HarfBuzz draws a lone point as a contour.
    contours = [c for c in contours if c != c[:2] * (len(c) // 2)]
    return [c[:-2] if c[-2:] == c[:2] else c for c in contours]


def main():
    for kind, rows in ("shaped", SHAPED), ("drawn", DRAWN):
        for name, texts in rows.items():
            font = hb.Font(hb.Face(hb.Blob.from_file_path(FONTS / name)))
            for text in texts:
                buffer = hb.Buffer()
                buffer.add_utf8(text.encode())
                buffer.guess_segment_properties()
                hb.shape(font, buffer)
                infos, positions = buffer.glyph_infos, buffer.glyph_positions
                placed = zip(infos, positions, strict=True)
                x = y = 0
                glyphs = []
                for info, at in placed:
                    place = [x + at.x_offset, y + at.y_offset]
                    glyph = [info.codepoint, info.cluster, *place]
                    glyph += [at.x_advance, at.y_advance]
                    said = [" ".join(map(say, glyph))]
                    if kind == "drawn":
                        for contour in outline(font, info.codepoint):
                            said.append(" ".join(map(say, contour)))
                    glyphs.append(" / ".join(said))
                    x += at.x_advance
                    y += at.y_advance
                print(kind, name, text, " ; ".join(glyphs), sep="\t")


if __name__ == "__main__":
    main()
