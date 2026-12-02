#!/usr/bin/env python3
"""Writes against_column.step beside this script.

The source is ../retimed-seam/seam_spline.step: a loft of three squares
whose walls are degree 1 x 2 B-spline surfaces with no interior knot,
and whose seam #93 lies on the two walls' shared column along the line
x = y = -1, re-timed (middle control at z = 0.6). Two edits:

1. Every wall, and every seam spline, gets the knot v = 0.3 inserted,
   so each wall's v knot vector is (0, 0, 0, 0.3, 1, 1, 1): not its own
   reflection about [0, 1].
2. The seam #93 is stated run back: its controls reversed on the knots
   (0, 0, 0, 0.7, 1, 1, 1), its two vertices swapped, and its two uses'
   senses flipped. fl(0.3) + fl(0.7) is not 1 in the reals, so those
   knots are not the column's reflected about its domain either.

Run from anywhere: python3 gen_against_column.py
"""
import pathlib
import re

HERE = pathlib.Path(__file__).resolve().parent
SOURCE = HERE.parent / "retimed-seam/seam_spline.step"
KNOT = 0.3
SEAM, SEAM_CURVE = 93, 92

lines = SOURCE.read_text().splitlines()
entity = re.compile(r"^#(\d+) = (.*);$")
data = {}
order = []
for line in lines:
    m = entity.match(line)
    if m:
        data[int(m.group(1))] = m.group(2)
        order.append(int(m.group(1)))
next_id = max(order) + 1
extra = []


def point(i):
    m = re.match(r"CARTESIAN_POINT\('', \((.*)\)\)$", data[i])
    return tuple(float(x) for x in m.group(1).split(", "))


def emit_point(p):
    global next_id
    i = next_id
    next_id += 1
    extra.append((i, "CARTESIAN_POINT('', (%s))" % ", ".join(repr(x) for x in p)))
    return i


def blend(a, b):
    return tuple((1.0 - KNOT) * x + KNOT * y for x, y in zip(a, b, strict=True))


def refined(ids):
    """A quadratic Bezier column with KNOT inserted: four control ids."""
    a, b, c = (point(i) for i in ids)
    return [ids[0], emit_point(blend(a, b)), emit_point(blend(b, c)), ids[2]]


def refs(ids):
    return "(" + ", ".join("#%d" % i for i in ids) + ")"


for i in order:
    body = data[i]
    if body.startswith("B_SPLINE_SURFACE_WITH_KNOTS"):
        m = re.match(r"(B_SPLINE_SURFACE_WITH_KNOTS\('', 1, 2, )\(\((.*?)\), \((.*?)\)\)(.*)$", body)
        cols = [[int(x[1:]) for x in g.split(", ")] for g in (m.group(2), m.group(3))]
        tail = m.group(4).replace("(2, 2), (3, 3), (0.0, 1.0), (0.0, 1.0)",
                                  "(2, 2), (3, 1, 3), (0.0, 1.0), (0.0, %r, 1.0)" % KNOT)
        assert tail != m.group(4)
        data[i] = m.group(1) + "(" + ", ".join(refs(refined(c)) for c in cols) + ")" + tail
    elif body.startswith("B_SPLINE_CURVE_WITH_KNOTS"):
        m = re.match(r"(B_SPLINE_CURVE_WITH_KNOTS\('', 2, )\((.*?)\)(.*)$", body)
        ids = refined([int(x[1:]) for x in m.group(2).split(", ")])
        knot = KNOT
        if i == SEAM_CURVE:
            ids.reverse()
            knot = 0.7
        tail = m.group(3).replace("(3, 3), (0.0, 1.0)", "(3, 1, 3), (0.0, %r, 1.0)" % knot)
        assert tail != m.group(3)
        data[i] = m.group(1) + refs(ids) + tail

m = re.match(r"EDGE_CURVE\('', #(\d+), #(\d+), #%d, \.T\.\)$" % SEAM_CURVE, data[SEAM])
data[SEAM] = "EDGE_CURVE('', #%s, #%s, #%d, .T.)" % (m.group(2), m.group(1), SEAM_CURVE)
flipped = 0
for i in order:
    m = re.match(r"ORIENTED_EDGE\('', \*, \*, #%d, \.([TF])\.\)$" % SEAM, data[i])
    if m:
        data[i] = "ORIENTED_EDGE('', *, *, #%d, .%s.)" % (SEAM, "F" if m.group(1) == "T" else "T")
        flipped += 1
assert flipped == 2

out = []
for line in lines:
    m = entity.match(line)
    if m:
        out.append("#%d = %s;" % (int(m.group(1)), data[int(m.group(1))]))
    elif line == "ENDSEC;" and out and out[-1].startswith("#"):
        out.extend("#%d = %s;" % e for e in extra)
        out.append(line)
    else:
        out.append(line)
(HERE / "against_column.step").write_text("\n".join(out) + "\n")
