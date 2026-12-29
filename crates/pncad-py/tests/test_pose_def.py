"""`PoseDef`: a pose defined at the seat that reads it (D10,
`docs/INTENT-STAGE3-SPEC.md` §2).

No pose is free and none is defined from nothing. Each row here reads
one off geometry, moves one by a length or an angle, or constructs one
from others, hands it to a split's tool, and reads what the split did:
a face reads as its plane with the OUTWARD normal, a curved face has no
plane, a frame through a point on its own axis has no roll to pick, a
finer pose is read through its role, and a seat holds its kind.
"""


import math
import unittest

import pncad
from pncad import (
    Coord,
    Doc,
    EditError,
    EvaluationError,
    Formula,
    Mate,
    MateSense,
    MateValue,
    Node,
    PoseDef,
    RoleRead,
    SurfaceKind,
    circle,
    evaluate,
    deg,
    m,
    solve_document,
)

from placing import own_frame
from measuring import pinned


def cube(doc):
    """A unit cube standing on the ground."""
    square = doc.insert(Node.polygon(
        [(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in ((0, 0), (1, 0), (1, 1), (0, 1))],
    ))
    return doc.insert(Node.extrude(square, Formula.length_in(1, m)))


def standoff(plane, by):
    """`plane` slid along its own normal by `by`."""
    return PoseDef.slide(plane, RoleRead(plane, "normal"), by)


def face_at(ev, node, height):
    """The cube's horizontal face at `height`, found by where it sits."""
    found = [
        f
        for f in ev.all_faces(node)
        if ev.face_carrier_kind(node, f) == SurfaceKind.Plane
        and abs(ev.face_frame(node, f).origin[2].meters - height) < 1e-12
    ]
    assert len(found) == 1, found
    return found[0]


class TestAFaceReadsAsItsPlane(unittest.TestCase):
    def test_each_cap_reads_with_its_outward_normal(self):
        """A standoff of −0.25 along each cap's normal lands INSIDE the
        cube on both caps, so the half along the normal is the quarter
        between the cut and the cap. An inward normal on either would
        put the cut outside and leave that half empty."""
        for height in (0.0, 1.0):
            doc = Doc()
            body = cube(doc)
            cap = face_at(evaluate(doc), body, height)
            cut = doc.insert(Node.split(
                body,
                standoff(PoseDef.plane(body, cap), Formula.length_in(-0.25, m)),
            ))
            above, _ = evaluate(doc).value(cut).split()
            self.assertIsNotNone(above, f"z = {height}")
            self.assertAlmostEqual(pinned(above).volume, 0.25, delta=1e-12, msg=f"z = {height}")

    def test_a_curved_face_has_no_plane(self):
        doc = Doc()
        profile = doc.insert(Node.profile(circle((0 * m, 0 * m), 1 * m)))
        rod = doc.insert(Node.extrude(profile, Formula.length_in(2, m)))
        ev = evaluate(doc)
        wall = [f for f in ev.all_faces(rod) if ev.face_carrier_kind(rod, f) == SurfaceKind.Cylinder]
        cut = doc.insert(Node.split(rod, PoseDef.plane(rod, wall[0])))
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(cut)
        self.assertEqual(caught.exception.kind, "pose_read")
        self.assertEqual(caught.exception.inner_kind, "not_planar")


class TestAConstructionRefusesItsDegenerateCase(unittest.TestCase):
    def test_a_frame_through_a_point_on_its_axis_refuses(self):
        """An edge's line and one of its own ends leave no direction
        towards the point, so no roll: `pose_degenerate`, `through`."""
        doc = Doc()
        body = cube(doc)
        ev = evaluate(doc)
        edge = ev.all_edges(body)[0]
        refusals = []
        for v in ev.all_vertices(body):
            cut = doc.insert(Node.split(body, RoleRead(
                PoseDef.through(PoseDef.axis(body, edge), PoseDef.point(body, v)), "xy",
            )))
            try:
                evaluate(doc).value(cut)
            except EvaluationError as err:
                refusals.append((err.kind, err.inner_kind))
        # Two of a box's eight corners lie on any one of its edges.
        self.assertEqual(refusals.count(("pose_degenerate", "through")), 2, refusals)


class TestASeatHoldsItsKind(unittest.TestCase):
    def test_a_split_refuses_an_axis_tool_at_the_door(self):
        doc = Doc()
        body = cube(doc)
        edge = evaluate(doc).all_edges(body)[0]
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.split(body, PoseDef.axis(body, edge)))
        self.assertEqual(caught.exception.variant, "slot_var_kind")

    def test_a_role_its_pose_does_not_offer_refuses_at_the_door(self):
        """A plane offers its normal, not a frame's xy plane."""
        doc = Doc()
        body = cube(doc)
        cap = face_at(evaluate(doc), body, 1.0)
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.split(body, RoleRead(PoseDef.plane(body, cap), "xy")))
        self.assertEqual(caught.exception.variant, "slot_var_kind")

    def test_a_slide_along_a_plane_refuses_at_the_door(self):
        """A slide is along a direction or an axis: a frame's xy plane
        is neither."""
        doc = Doc()
        body = cube(doc)
        frame = own_frame(doc, body)
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.split(body, PoseDef.slide(
                RoleRead(frame, "xy"), RoleRead(frame, "xy"), 0.5 * m,
            )))
        self.assertEqual(caught.exception.variant, "pose_shape")


class TestTheConstructors(unittest.TestCase):
    def test_a_flip_of_a_flip_is_the_pose_it_flips(self):
        """The edit door normalises the involution: a split by a cap's
        plane flipped twice cuts as the plane itself, and a point, which
        has no sense, refuses even flipped twice."""
        doc = Doc()
        body = cube(doc)
        ev = evaluate(doc)
        cap = face_at(ev, body, 1.0)
        once = standoff(PoseDef.plane(body, cap), Formula.length_in(-0.25, m))
        plain = doc.insert(Node.split(body, once))
        twice = doc.insert(Node.split(body, PoseDef.flip(PoseDef.flip(once))))
        halves = evaluate(doc)
        for cut in (plain, twice):
            above, _ = halves.value(cut).split()
            self.assertAlmostEqual(pinned(above).volume, 0.25, delta=1e-12)
        corner = ev.all_vertices(body)[0]
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.split(body, PoseDef.flip(PoseDef.flip(PoseDef.point(body, corner)))))
        self.assertEqual(caught.exception.variant, "slot_var_kind")

    def test_a_role_word_is_one_a_kind_offers(self):
        doc = Doc()
        with self.assertRaises(ValueError):
            RoleRead(cube(doc), "edge")

    def test_a_frames_plane_slid_along_its_axis_splits(self):
        """The cube's own frame's xy plane slid half a metre along its
        own z halves the cube."""
        doc = Doc()
        body = cube(doc)
        frame = own_frame(doc, body)
        cut = doc.insert(Node.split(body, PoseDef.slide(
            RoleRead(frame, "xy"), RoleRead(frame, "z"), 0.5 * m,
        )))
        above, below = evaluate(doc).value(cut).split()
        self.assertAlmostEqual(pinned(above).volume, 0.5, delta=1e-12)
        self.assertAlmostEqual(pinned(below).volume, 0.5, delta=1e-12)

    def test_a_plane_spun_about_a_line_in_it_tilts_the_cut(self):
        """The cube's mid-height plane spun 45° about the line through
        its centre along x stays through the centre, so half the cube
        lies on each side, whichever way it turns."""
        doc = Doc()
        body = cube(doc)
        frame = own_frame(doc, body)
        mid = PoseDef.slide(RoleRead(frame, "xy"), RoleRead(frame, "z"), 0.5 * m)
        line = PoseDef.slide(
            PoseDef.slide(RoleRead(frame, "x"), RoleRead(frame, "y"), 0.5 * m),
            RoleRead(frame, "z"),
            0.5 * m,
        )
        cut = doc.insert(Node.split(body, PoseDef.spin(mid, line, 45 * deg)))
        above, below = evaluate(doc).value(cut).split()
        for half in (above, below):
            self.assertAlmostEqual(pinned(half).volume, 0.5, delta=1e-9)

    def test_a_point_in_a_frame_is_its_origin_slid(self):
        """The plane through the cube's own frame's z axis and the point
        `(1, 0.5, 0)` in it cuts the cube's footprint along the line from
        the origin through `(1, 0.5)`, leaving a quarter on one side."""
        doc = Doc()
        body = cube(doc)
        frame = own_frame(doc, body)
        through = PoseDef.through(
            RoleRead(frame, "z"), PoseDef.point_in(frame, 1 * m, 0.5 * m, 0 * m),
        )
        cut = doc.insert(Node.split(body, RoleRead(through, "zx")))
        above, below = evaluate(doc).value(cut).split()
        volumes = sorted(pinned(half).volume for half in (above, below))
        self.assertAlmostEqual(volumes[0], 0.25, delta=1e-9)
        self.assertAlmostEqual(volumes[1], 0.75, delta=1e-9)

    def test_a_slide_length_must_be_a_length(self):
        doc = Doc()
        frame = own_frame(doc, cube(doc))
        with self.assertRaises((ValueError, TypeError, pncad.EditError)):
            PoseDef.slide(RoleRead(frame, "origin"), RoleRead(frame, "x"), Formula.literal(0.5))


class TestAFlagAndAPivot(unittest.TestCase):
    """Two cubes, one placed in the world and one mated to it."""

    def setUp(self):
        self.doc = Doc()
        self.body = cube(self.doc)
        self.base = self.doc.place(self.body, self.doc.world)
        self.ev = evaluate(self.doc)

    def face(self, normal):
        """The cube's face whose outward normal is `normal`."""
        for f in self.ev.all_faces(self.body):
            frame = self.ev.face_frame(self.body, f)
            axis = frame.axis if frame.sense else tuple(-c for c in frame.axis)
            if all(abs(a - n) < 1e-12 for a, n in zip(axis, normal, strict=True)):
                return f
        raise AssertionError(normal)

    def along(self, *at):
        """The edge along x at the height and depth `(y, z)`."""
        for e in self.ev.all_edges(self.body):
            frame = self.ev.edge_frame(self.body, e)
            origin = tuple(c.meters for c in frame.origin)
            if abs(abs(frame.axis[0]) - 1) < 1e-12 and all(
                abs(c - w) < 1e-12 for c, w in zip(origin[1:], at, strict=True)
            ):
                return e
        raise AssertionError(at)

    def corner(self, *at):
        for v in self.ev.all_vertices(self.body):
            point = self.ev.vertex_position(self.body, v)
            if all(abs(c.meters - w) < 1e-12 for c, w in zip(point, at, strict=True)):
                return v
        raise AssertionError(at)

    def box(self, copy):
        """The least and greatest corner of `copy`."""
        ev = evaluate(self.doc)
        points = [
            tuple(c.meters for c in ev.vertex_position(copy, v)) for v in ev.all_vertices(copy)
        ]
        return [tuple(round(f(c), 9) + 0.0 for c in zip(*points, strict=True)) for f in (min, max)]

    def test_a_flag_seats_a_cube_flush_on_a_cube(self):
        """The bottom on the top with the two fronts level, slid 0.25
        along the edge: written off the edges, and as each cube's plane
        cut by its front."""
        top, bottom, front = (self.face(n) for n in ((0, 0, 1), (0, 0, -1), (0, -1, 0)))
        by_edge = Mate(
            PoseDef.flag(self.body, bottom, self.along(0, 0)),
            PoseDef.flip(PoseDef.flag(self.base, top, self.along(0, 1))),
        )
        by_plane = Mate(
            PoseDef.cut(PoseDef.plane(self.body, bottom), PoseDef.plane(self.body, front)),
            PoseDef.flip(
                PoseDef.cut(PoseDef.plane(self.base, top), PoseDef.plane(self.base, front))
            ),
        )
        for mate in (by_edge, by_plane):
            copy = self.doc.place(
                self.body, self.doc.world, [mate, MateValue(Coord.slide(), 0.25 * m)]
            )
            self.assertIsNone(solve_document(self.doc).fault(copy))
            self.assertEqual(self.box(copy), [(0.25, 0.0, 1.0), (1.25, 1.0, 2.0)])

    def test_three_pairs_of_faces_place_a_cube_with_no_value_left(self):
        """Bottom on top, and two sides level: refused as three mates,
        naming the one mate that says them, which `finer_mate` writes as
        the cuts written by hand do."""
        top, bottom, front, right = (
            self.face(n) for n in ((0, 0, 1), (0, 0, -1), (0, -1, 0), (1, 0, 0))
        )
        plane = PoseDef.plane
        rest = Mate(plane(self.body, bottom), plane(self.base, top), sense=MateSense.Opposed)
        level = [
            Mate(plane(self.body, f), plane(self.base, f), sense=MateSense.Same)
            for f in (front, right)
        ]
        with self.assertRaises(pncad.EditError) as caught:
            self.doc.place(self.body, self.doc.world, [rest, *level])
        fault = caught.exception.fault
        self.assertEqual((fault.variant, fault.finer_kind), ("mate_overconstrained", "frame"))
        self.assertEqual(fault.finer_order, fault.constraints)

        flush = self.doc.finer_mate(rest, level[0])
        assert flush is not None
        one = self.doc.finer_mate(flush, level[1])
        assert one is not None
        by_hand = Mate(
            PoseDef.cut(
                PoseDef.cut(plane(self.body, bottom), plane(self.body, front)),
                plane(self.body, right),
            ),
            PoseDef.cut(
                PoseDef.cut(PoseDef.flip(plane(self.base, top)), plane(self.base, front)),
                plane(self.base, right),
            ),
        )
        for mate in (one, by_hand):
            copy = self.doc.place(self.body, self.doc.world, [mate])
            self.assertIsNone(solve_document(self.doc).fault(copy))
            self.assertEqual(self.box(copy), [(0.0, 0.0, 1.0), (1.0, 1.0, 2.0)])
        self.assertIsNone(self.doc.finer_mate(one, rest), "a frame leaves nothing")

    def test_two_mates_that_no_one_mate_says_are_told_why(self):
        """A mate the door would refuse is not completed, held or read for
        the rest, and two that do not cross say so."""
        plane = PoseDef.plane
        top, bottom, front = (self.face(n) for n in ((0, 0, 1), (0, 0, -1), (0, -1, 0)))
        on, to = plane(self.body, bottom), plane(self.base, top)
        rest = Mate(on, to, sense=MateSense.Opposed)
        unsensed = Mate(on, to)
        level = Mate(plane(self.body, front), plane(self.base, front), sense=MateSense.Same)
        for pair, which in (((unsensed, level), "held"), ((level, unsensed), "by")):
            with self.assertRaises(pncad.NoFinerMate) as caught:
                self.doc.finer_mate(*pair)
            refused = caught.exception
            self.assertEqual((refused.variant, refused.which), ("mate_unoriented", which))
            self.assertIn("Recourse: write its sense", str(refused))
        with self.assertRaises(pncad.NoFinerMate) as caught:
            self.doc.finer_mate(rest, rest)
        refused = caught.exception
        self.assertEqual((refused.variant, refused.which), ("one_mate_enough", "held"))
        under = Mate(plane(self.body, top), plane(self.base, bottom), sense=MateSense.Opposed)
        with self.assertRaises(pncad.NoFinerMate) as caught:
            self.doc.finer_mate(rest, under)
        refused = caught.exception
        self.assertEqual(
            (refused.variant, refused.which, refused.side, refused.error),
            ("no_finer_pose", None, pncad.MateSide.On, "pose_degenerate"),
        )
        self.assertIn("the planes are parallel", str(refused))

    def test_a_pivot_is_a_plane_cut_by_an_axis_or_an_axis_by_a_plane(self):
        top = self.face((0, 0, 1))
        upright = next(
            e
            for e in self.ev.all_edges(self.body)
            if abs(abs(self.ev.edge_frame(self.body, e).axis[2]) - 1) < 1e-12
        )
        for swap in (False, True):

            def seat(body, swap=swap):
                pair = (PoseDef.plane(body, top), PoseDef.axis(body, upright))
                return PoseDef.cut(*(reversed(pair) if swap else pair))

            mate = Mate(seat(self.body), seat(self.base), sense=MateSense.Same)
            copy = self.doc.place(self.body, self.doc.world, [mate, MateValue(Coord.spin(), 0)])
            self.assertIsNone(solve_document(self.doc).fault(copy))
            self.assertEqual(self.box(copy), [(0.0, 0.0, 0.0), (1.0, 1.0, 1.0)])
        with self.assertRaises(pncad.EditError) as caught:
            line = PoseDef.axis(self.base, upright)
            self.doc.place(
                self.body,
                self.doc.world,
                [Mate(seat(self.body), PoseDef.cut(line, line), sense=MateSense.Same)],
            )
        self.assertEqual(caught.exception.variant, "pose_shape")

    def test_a_direction_ends_the_turn_about_a_pivot_and_an_axis(self):
        """The cube set corner on corner turns until its right side looks
        the way the base's front does, or against it: a frame. By the
        upright alone it is a flag, whose slide is left. A direction along
        the axis is refused."""
        top, front, right = (self.face(n) for n in ((0, 0, 1), (0, -1, 0), (1, 0, 0)))
        upright = next(
            e
            for e in self.ev.all_edges(self.body)
            for frame in [self.ev.edge_frame(self.body, e)]
            if abs(abs(frame.axis[2]) - 1) < 1e-12
            and all(abs(c.meters) < 1e-12 for c in frame.origin[:2])
        )

        def looks(body, face):
            return RoleRead(PoseDef.plane(body, face), "normal")

        def on(read, *of):
            return Mate(read(self.body, *of), read(self.base, *of), sense=MateSense.Same)

        pivot = on(PoseDef.pivot_at, top, self.corner(0, 0, 1))
        axis = on(PoseDef.axis, upright)
        for sense, box in (
            (MateSense.Same, [(0.0, -1.0), (1.0, 0.0)]),
            (MateSense.Opposed, [(-1.0, 0.0), (0.0, 1.0)]),
        ):
            turn = Mate(looks(self.body, right), looks(self.base, front), sense=sense)
            for held, values, up in ((pivot, [], 0.0), (axis, [MateValue(Coord.slide(), 2 * m)], 2.0)):
                one = self.doc.finer_mate(held, turn)
                assert one is not None
                copy = self.doc.place(self.body, self.doc.world, [one, *values])
                self.assertIsNone(solve_document(self.doc).fault(copy))
                lo, hi = self.box(copy)
                self.assertEqual([lo[:2], hi[:2]], box)
                self.assertAlmostEqual(abs(lo[2]), up)
        for held in (pivot, axis):
            along = Mate(looks(self.body, right), looks(self.base, top), sense=MateSense.Same)
            with self.assertRaises(pncad.NoFinerMate) as caught:
                self.doc.finer_mate(held, along)
            refused = caught.exception
            self.assertEqual((refused.variant, refused.error), ("no_finer_pose", "pose_degenerate"))
            self.assertIsNone(refused.one)

    def test_parts_that_differ_are_refused_with_the_amount_and_the_mate(self):
        """A prism whose right side leans, and whose far edge stands twice
        as far back: the refusal says how far off the second is left, by an
        angle or a distance, and its `one` is a mate to place it by."""
        doc = self.doc
        outline = [(0, 0), (1, 0), (1.5, 1), (1.5, 2), (0, 2)]
        drawn = doc.insert(Node.polygon(
            [(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in outline],
        ))
        part = doc.insert(Node.extrude(drawn, Formula.length_in(1, m)))
        ev = evaluate(doc)

        def face(normal):
            for f in ev.all_faces(part):
                frame = ev.face_frame(part, f)
                axis = frame.axis if frame.sense else tuple(-c for c in frame.axis)
                if all(abs(a - n) < 1e-9 for a, n in zip(axis, normal, strict=True)):
                    return f
            raise AssertionError(normal)

        def upright(body, x, y):
            for e in ev.all_edges(body):
                frame = ev.edge_frame(body, e)
                at = [c.meters for c in frame.origin]
                if abs(abs(frame.axis[2]) - 1) < 1e-12 and abs(at[0] - x) + abs(at[1] - y) < 1e-12:
                    return e
            raise AssertionError((x, y))

        def level(on, to):
            return Mate(
                PoseDef.plane(part, on), PoseDef.plane(self.base, self.face(to)), sense=MateSense.Same
            )

        front = level(face((0, -1, 0)), (0, -1, 0))
        lean = math.atan(0.5)
        side = level(face((math.cos(lean), -math.sin(lean), 0)), (1, 0, 0))
        with self.assertRaises(pncad.NoFinerMate) as caught:
            doc.finer_mate(front, side)
        refused = caught.exception
        self.assertEqual((refused.variant, refused.distance), ("mates_misfit", None))
        self.assertAlmostEqual(refused.angle, lean, delta=1e-9)
        self.assertIn("26.57 deg apart", str(refused))
        copy = doc.place(part, doc.world, [refused.one, MateValue(Coord.slide(), 0)])
        self.assertIsNone(solve_document(doc).fault(copy))

        flush = doc.finer_mate(level(face((0, 0, 1)), (0, 0, 1)), front)
        far = Mate(
            PoseDef.axis(part, upright(part, 1.5, 2)),
            PoseDef.axis(self.base, upright(self.body, 1, 1)),
            sense=MateSense.Same,
        )
        with self.assertRaises(pncad.NoFinerMate) as caught:
            doc.finer_mate(flush, far)
        refused = caught.exception
        self.assertEqual((refused.variant, refused.angle), ("mates_misfit", None))
        self.assertAlmostEqual(refused.distance, 1.0, delta=1e-9)
        copy = doc.place(part, doc.world, [refused.one])
        self.assertIsNone(solve_document(doc).fault(copy))
        self.assertEqual(self.box(copy), [(-0.5, 0.0, 0.0), (1.0, 2.0, 1.0)])

    def test_a_pivot_puts_a_corner_on_a_corner_and_leaves_the_spin(self):
        top = self.face((0, 0, 1))
        near, far = self.corner(0, 0, 1), self.corner(1, 0, 1)
        mate = Mate(
            PoseDef.pivot_at(self.body, top, near),
            PoseDef.pivot_at(self.base, top, far),
            sense=MateSense.Same,
        )
        copy = self.doc.place(
            self.body, self.doc.world, [mate, MateValue(Coord.spin(), 90 * deg)]
        )
        self.assertIsNone(solve_document(self.doc).fault(copy))
        self.assertEqual(self.box(copy), [(0.0, 0.0, 0.0), (1.0, 1.0, 1.0)])

    def test_a_read_the_cells_do_not_give_refuses_by_name(self):
        """Read through a role by a split's tool: an edge of another
        face, a straight edge's pivot, and two parallel planes."""
        top, bottom = self.face((0, 0, 1)), self.face((0, 0, -1))
        planes = (PoseDef.plane(self.body, f) for f in (top, bottom))
        low = self.along(0, 0)
        for slid, along, want in (
            (PoseDef.flag(self.body, top, low), "line", ("pose_read", "not_of_the_face")),
            (PoseDef.pivot(self.body, low), "axis", ("pose_read", "no_pivot")),
            (PoseDef.cut(*planes), "line", ("pose_degenerate", "cut")),
        ):
            tool = PoseDef.slide(PoseDef.plane(self.body, top), RoleRead(slid, along), 0.5 * m)
            cut = self.doc.insert(Node.split(self.body, tool))
            with self.assertRaises(EvaluationError) as caught:
                evaluate(self.doc).value(cut)
            self.assertEqual((caught.exception.kind, caught.exception.inner_kind), want)


if __name__ == "__main__":
    unittest.main()
