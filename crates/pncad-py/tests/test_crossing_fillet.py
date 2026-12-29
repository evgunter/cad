"""A fillet along the edge that two crossing walls meet in, by this door.

The Python side of
`crates/sweep/tests/a_fillet_along_two_crossing_cylinders_is_carved.rs`:
the rim where a branch leaves a pipe, and the two rims of a hole across a
shaft; and of `a_fillet_beside_a_cone_or_a_ring_is_carved.rs`: the two
rims where a mug's handle meets the cup. The walls' own seams cut such a
rim into edges, so a selection is every edge of it, and the band is one
face.
"""

import math
import os
import unittest

from pncad import (
    CurveKind,
    Doc,
    DocEdit,
    EntityKind,
    Formula,
    GeomPred,
    NamePat,
    Node,
    Pose2Def,
    SegPat,
    SegTag,
    Selector,
    circle,
    deg,
    evaluate,
    load,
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

CUP, CUP_HIGH = 0.040, 0.090
HANDLE, HANDLE_THICK = 0.025, 0.005
# The same of a 1 mm ball rolled round one end of the handle.
HANDLE_LEFT = 6.039715e-9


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


@unittest.skipUnless(
    os.environ.get("CAD_PY_SLOW") == "1",
    "slow set, nightly only (CAD_PY_SLOW=1): each row evaluates, measures and meshes a fitted "
    "band, which costs a minute or more; "
    "crates/sweep/tests/a_fillet_along_two_crossing_cylinders_is_carved.rs holds the same bodies "
    "at the kernel",
)
class TestAFilletAlongTwoCrossingCylinders(unittest.TestCase):
    def filleted(self, doc, body, selection):
        node = doc.insert(Node.fillet(body, 1 * mm, selection))
        ev = evaluate(doc)
        made = ev.value(node).body()
        made.validate_geometric()
        return node, ev, made

    def assert_the_pipes_seam_is_found_again(self, doc, node, ev, radius, rims):
        """The pipe's seam runs into each of `rims` rims and out of it
        again, so one band crosses it twice. Each crossing has a name of
        its own, and after an edit of the ball it still names the crossing
        on the same side."""
        crossed = Selector.of(
            NamePat.of_kind(EntityKind.Vertex).seg(SegPat.tag(SegTag.BandCross))
        )

        def above(ev, ball):
            """Which side of the branch each crossing of the pipe's seam
            is on. There both walls are cut along a line, so the ball
            touches the pipe at `radius + ball` from the branch's axis."""
            sides = {}
            for name in ev.select(node, crossed):
                x, y, z = (c.meters for c in ev.vertex_position(node, name))
                on_the_seam = abs(y) < 1e-9 and abs(abs(x) - PIPE) < 1e-9
                # A filleted end cuts the seam too, a ball's radius from it.
                if on_the_seam and abs(z - PIPE_LONG / 2) < PIPE_LONG / 4:
                    self.assertAlmostEqual(abs(z - PIPE_LONG / 2), radius + ball, delta=2e-9)
                    sides[name] = z > PIPE_LONG / 2
            return sides

        first = above(ev, BALL)
        self.assertEqual(sorted(first.values()), sorted([False, True] * rims))
        doc.apply(DocEdit.set_param(node, "radius", Formula.length_in(0.8, mm)))
        self.assertEqual(above(evaluate(doc), 0.8e-3), first)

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
        sharp_ev = evaluate(doc)
        root = edges(sharp_ev, tee, CurveKind.Nurbs)
        ends = edges(sharp_ev, tee, CurveKind.Circle)
        self.assertEqual((len(root), len(ends)), (4, 6))
        sharp = math.pi * (PIPE**2 * PIPE_LONG + BRANCH**2 * BRANCH_LONG) - shared(PIPE, BRANCH)
        volume = sharp + ROOT_LEFT - 2 * rounded_off(PIPE) - rounded_off(BRANCH)
        node, ev, made = self.filleted(doc, tee, root + ends)
        self.assert_holds(made, volume)
        self.assert_meshes(made, volume)
        self.assert_the_pipes_seam_is_found_again(doc, node, ev, BRANCH, 1)

    def test_a_shafts_cross_hole_is_filleted_at_both_rims(self):
        doc = Doc()
        shaft = rod(doc, 10 * mm, 80 * mm)
        across = axes_at((-0.020, 0.0, PIPE_LONG / 2), (0, 1, 0), (0, 0, 1))
        hole = against(doc, shaft, rod(doc, 3 * mm, 40 * mm), across)
        drilled = doc.insert(Node.subtract(shaft, hole))
        rims = edges(evaluate(doc), drilled, CurveKind.Nurbs)
        self.assertEqual(len(rims), 8)
        volume = math.pi * PIPE**2 * PIPE_LONG - 2 * shared(PIPE, HOLE) - 2 * HOLE_RIM_TAKEN
        node, ev, made = self.filleted(doc, drilled, rims)
        self.assert_holds(made, volume)
        self.assert_meshes(made, volume)
        self.assert_the_pipes_seam_is_found_again(doc, node, ev, HOLE, 2)


    def test_a_mugs_handle_is_filleted_at_both_rims(self):
        doc = Doc()
        cup = rod(doc, 40 * mm, 90 * mm)
        tube = doc.insert(Node.profile(circle((25 * mm, 0 * mm), 5 * mm)))
        ring = doc.insert(Node.revolve(tube, Pose2Def.moved("y"), Formula.angle_in(360, deg)))
        ring = doc.output(ring, 0)
        upright = axes_at((CUP, 0.0, CUP_HIGH / 2), (1, 0, 0), (0, 1, 0))
        mug = doc.insert(Node.union([cup, against(doc, cup, ring, upright)]))
        sharp_ev = evaluate(doc)
        rims = edges(sharp_ev, mug, CurveKind.Nurbs)
        sharp = pinned(sharp_ev.value(mug).body())
        node, ev, made = self.filleted(doc, mug, rims)
        rounded = pinned(made)
        pad = sharp.volume_pad + rounded.volume_pad
        # Under a hundredth of what one rim's fillet adds.
        self.assertLess(pad, 6e-11)
        added = rounded.volume - sharp.volume
        # The quadrature is held to a millionth.
        self.assertLessEqual(abs(added - 2 * HANDLE_LEFT), pad + 2e-14)
        self.assert_meshes(made, rounded.volume)

        crossed = Selector.of(
            NamePat.of_kind(EntityKind.Vertex).seg(SegPat.tag(SegTag.BandCross))
        )

        def above(ev, doc_node):
            """Each crossing of a band by a seam, and which end of the
            handle it is at."""
            return {
                name: ev.vertex_position(doc_node, name)[2].meters > CUP_HIGH / 2
                for name in ev.select(doc_node, crossed)
            }

        first = above(ev, node)
        self.assertEqual(sorted(set(first.values())), [False, True])
        doc.apply(DocEdit.set_param(node, "radius", Formula.length_in(2, mm)))
        edited = evaluate(doc)
        self.assertEqual(above(edited, node), first)
        # The document read back builds the same body, by the same names.
        again = load(doc.save())
        replayed = evaluate(again)
        self.assertEqual(above(replayed, node), first)
        volumes = [pinned(e.value(node).body()).volume for e in (edited, replayed)]
        self.assertEqual(*volumes)


if __name__ == "__main__":
    unittest.main()
