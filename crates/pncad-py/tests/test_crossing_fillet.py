"""A fillet along the edge two crossing cylinders meet in, by this door.

The Python side of
`crates/sweep/tests/a_fillet_along_two_crossing_cylinders_is_carved.rs`:
the rim where a branch leaves a pipe, and the two rims of a hole across a
shaft. The walls' own seams cut such a rim into edges, so a selection is
every edge of it, and the band is one face.
"""

import math
import unittest

from pncad import (
    CurveKind,
    Doc,
    EntityKind,
    GeomPred,
    NamePat,
    Node,
    Selector,
    circle,
    evaluate,
    mm,
)

from measuring import pinned
from placing import against, axes_at
from test_mesh import mesh_signed_volume, unmatched_half_edges

# Metres.
PIPE, PIPE_LONG = 0.010, 0.080
BRANCH, BRANCH_LONG = 0.006, 0.040
HOLE = 0.003
BALL = 0.001

# What a 1 mm ball leaves between itself and the two walls, rolled round
# one rim: a quadrature from the definition, which the Rust rows write out
# (`between`). Cubic metres, to the last digit written.
ROOT_LEFT = 4.326043e-9
HOLE_RIM_TAKEN = 7.317201e-9


def rod(doc, radius, length):
    profile = doc.insert(Node.profile(circle((0 * mm, 0 * mm), radius)))
    return doc.insert(Node.extrude(profile, length))


def shared(big, small):
    """What two crossed cylinders share on one side of the wide one's
    axis."""
    n = 2000
    h = math.pi / n
    at = (-math.pi / 2 + h * (i + 0.5) for i in range(n))
    return sum(
        2 * (small * math.cos(a)) ** 2 * math.sqrt(big**2 - (small * math.sin(a)) ** 2) * h
        for a in at
    )


def rounded_off(radius):
    """What rounding a rod's end circle takes off."""
    area = (1 - math.pi / 4) * BALL**2
    return math.tau * ((radius - BALL) * area + BALL**3 / 6)


def edges(ev, node, kind):
    """`node`'s edges whose carrier is `kind`: `Nurbs` on a rim of two
    cylinders, `Circle` round an end."""
    named = Selector.of(NamePat.of_kind(EntityKind.Edge))
    return ev.select_where(node, named, [GeomPred.curve_kind(kind)])


class TestAFilletAlongTwoCrossingCylinders(unittest.TestCase):
    def filleted(self, doc, body, selection):
        node = doc.insert(Node.fillet(body, 1 * mm, selection))
        made = evaluate(doc).value(node).body()
        made.validate_geometric()
        return made

    def assert_holds(self, body, volume):
        props = pinned(body)
        self.assertLess(props.volume_pad, 1e-9)
        # 1e-14 m³ is the wanted figure's own last digits.
        self.assertLessEqual(abs(props.volume - volume), props.volume_pad + 1e-14)

    def assert_meshes(self, body, volume):
        mesh = body.tessellate(0.1 * mm)
        self.assertEqual(unmatched_half_edges(mesh), [])
        self.assertAlmostEqual(mesh_signed_volume(mesh) / volume, 1.0, delta=0.02)

    def test_a_tee_is_filleted_all_over(self):
        doc = Doc()
        pipe = rod(doc, 10 * mm, 80 * mm)
        out = axes_at((0.0, 0.0, PIPE_LONG / 2), (0, 1, 0), (0, 0, 1))
        branch = against(doc, pipe, rod(doc, 6 * mm, 40 * mm), out)
        tee = doc.insert(Node.union([pipe, branch]))
        ev = evaluate(doc)
        root, ends = edges(ev, tee, CurveKind.Nurbs), edges(ev, tee, CurveKind.Circle)
        self.assertEqual((len(root), len(ends)), (3, 3))
        sharp = math.pi * (PIPE**2 * PIPE_LONG + BRANCH**2 * BRANCH_LONG) - shared(PIPE, BRANCH)
        rooted = sharp + ROOT_LEFT
        volume = rooted - 2 * rounded_off(PIPE) - rounded_off(BRANCH)
        self.assert_holds(self.filleted(doc, tee, root + ends), volume)
        # The root alone is meshed: a cap inside a tee's filleted end circle
        # does not mesh
        # (`work/tesslane/a-filleted-rods-flat-cap-holds-its-closing-point-twice-and-does-not-mesh.md`).
        self.assert_meshes(self.filleted(doc, tee, root), rooted)

    def test_a_shafts_cross_hole_is_filleted_at_both_rims(self):
        doc = Doc()
        shaft = rod(doc, 10 * mm, 80 * mm)
        across = axes_at((-0.020, 0.0, PIPE_LONG / 2), (0, 1, 0), (0, 0, 1))
        hole = against(doc, shaft, rod(doc, 3 * mm, 40 * mm), across)
        drilled = doc.insert(Node.subtract(shaft, hole))
        rims = edges(evaluate(doc), drilled, CurveKind.Nurbs)
        self.assertEqual(len(rims), 4, "one rim is one closed edge, the other three")
        volume = math.pi * PIPE**2 * PIPE_LONG - 2 * shared(PIPE, HOLE) - 2 * HOLE_RIM_TAKEN
        made = self.filleted(doc, drilled, rims)
        self.assert_holds(made, volume)
        self.assert_meshes(made, volume)


if __name__ == "__main__":
    unittest.main()
