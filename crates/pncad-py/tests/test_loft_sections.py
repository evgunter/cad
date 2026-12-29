"""`DocEdit.set_loft_sections`: a loft's sections written whole, each
with its station.

The Python side of `crates/editor-core/tests/intent_loft_set_sections.rs`:
a section added with its station evaluates through it, a node that is
not a loft refuses `set_loft_sections_on_non_loft`, and `set_members`
handed a different count refuses `loft_section_count`. The edit keeps
sections by their minted `SectionId`s (`Doc.section_ids`), so a kept
section's names survive it, and a `keep` that names an id twice refuses
`section_ids_refused`.

And the match a loft joins by: `LoftMatch.struts` lofts a rectangle to a
circle.
"""

import itertools
import math
import unittest

import pncad
from pncad import (
    Bulge,
    CapEnd,
    Doc,
    DocEdit,
    EditError,
    EntityKind,
    Formula,
    LoftMatch,
    LoftStrutEnd,
    NamePat,
    Node,
    start,
    Piece,
    Role,
    SegPat,
    SegTag,
    Selector,
    Start,
    StationMove,
    circle,
    evaluate,
    m,
    rectangle,
)

from measuring import pinned


def square(half):
    h = half * m
    return (
        start((-h, -h)).line_to((h, -h)).line_to((h, h)).line_to((-h, h)).line_to(Start)
    )


def up(z):
    return [StationMove.slide("z", Formula.length_in(z, m))]


class TestALoftsPieces(unittest.TestCase):
    def test_a_pattern_of_the_wall_selects_the_pieces_the_loft_cut(self):
        # Broken by a builder that holds a pattern to the name's exact
        # length. Four half discs, their bulges a rounding apart, so that
        # no one row holds them all exactly at a low degree and the half
        # turn's wall is cut in two at the joint of its sub-arcs.
        doc = Doc()
        discs = [
            doc.insert(
                Node.profile(
                    start((r * m, 0 * m))
                    .arc_to(Bulge((-r * m, 0 * m), 1.0 + k * 1e-14))
                    .line_to(Start)
                )
            )
            for k, r in enumerate((1.0, 0.9, 1.1, 0.8))
        ]
        then = [(p, up(float(z))) for z, p in enumerate(discs[1:], 1)]
        loft = doc.insert(
            Node.loft(discs[0], then, LoftMatch.in_order(), Formula.count(2))
        )
        run = evaluate(doc)

        def count(kind, *path):
            return len(
                run.select(loft, Selector.of(NamePat.of_kind(kind).path(list(path))))
            )

        wall, joint = SegPat.tag(SegTag.LoftWall), SegPat.tag(SegTag.SubArcJoint)
        rim = SegPat.tag(SegTag.RimEdge).side(CapEnd.Start)
        self.assertEqual(
            count(EntityKind.Face, wall), 3, "the arc's two and the diameter's"
        )
        self.assertEqual(count(EntityKind.Face, wall, SegPat.tag(SegTag.SubArc)), 2)
        self.assertEqual(count(EntityKind.Edge, rim), 3)
        self.assertEqual(count(EntityKind.Edge, wall), 0, "the joint seam is no wall")
        self.assertEqual(count(EntityKind.Edge, wall, joint), 1)
        walls = Selector.of(NamePat.of_kind(EntityKind.Face).seg(wall))
        self.assertEqual(len(run.select(loft, walls)), 3, "`seg` is a path of one")


class TestLoftToAPoint(unittest.TestCase):
    """A loft ends at a point, before its first section or after its last."""

    def setUp(self):
        self.doc = Doc()
        self.a = self.doc.insert(Node.profile(square(1.0)))
        self.b = self.doc.insert(Node.profile(square(0.5)))

    def holds(self, node, want):
        props = pinned(evaluate(self.doc).value(node).body())
        self.assertLessEqual(abs(props.volume - want), props.volume_pad + 1e-9)

    def count(self, node, kind, *path):
        path = [SegPat.tag(tag) for tag in path]
        return len(
            evaluate(self.doc).select(
                node, Selector.of(NamePat.of_kind(kind).path(path))
            )
        )

    def test_a_square_lofts_to_a_point_at_either_end(self):
        aside = [StationMove.slide("x", 3 * m), *up(3.0)]
        order, one = LoftMatch.in_order(), Formula.count(1)
        self.holds(self.doc.insert(Node.loft(self.a, [], order, one, end=aside)), 4.0)
        self.holds(
            self.doc.insert(Node.loft(self.a, [], order, one, start=up(-1.5))), 2.0
        )

    def test_the_point_is_named_by_its_end_and_a_pattern_of_the_wall_finds_its_walls(
        self,
    ):
        node = self.doc.insert(
            Node.loft(self.a, [], LoftMatch.in_order(), Formula.count(1), end=up(3.0))
        )
        self.assertEqual(self.count(node, EntityKind.Vertex, SegTag.LoftPoint), 1)
        self.assertEqual(self.count(node, EntityKind.Face, SegTag.LoftWall), 4)
        self.assertEqual(
            self.count(node, EntityKind.Face, SegTag.LoftWall, SegTag.LoftPoint), 4
        )
        self.assertEqual(self.count(node, EntityKind.Face, SegTag.Cap), 1)

    def test_an_edit_turns_an_end_to_a_point_and_back(self):
        node = self.doc.insert(
            Node.loft(
                self.a, [(self.b, up(2.0))], LoftMatch.in_order(), Formula.count(1)
            )
        )
        a, b = self.doc.section_ids(node)
        for end, caps in [(up(3.0), 1), (None, 2)]:
            self.doc.apply(
                DocEdit.set_loft_sections(
                    node,
                    (self.a, a),
                    [(self.b, up(2.0), b)],
                    LoftMatch.in_order(),
                    start=None,
                    end=end,
                )
            )
            self.assertEqual(self.count(node, EntityKind.Face, SegTag.Cap), caps)

    def test_the_edit_has_no_default_for_an_end(self):
        with self.assertRaises(TypeError):
            DocEdit.set_loft_sections(self.a, (self.a, None), [], LoftMatch.in_order())

    def test_a_point_with_no_station_and_one_on_the_wrong_side_refuse(self):
        order, one = LoftMatch.in_order(), Formula.count(1)
        with self.assertRaises(EditError) as caught:
            self.doc.insert(Node.loft(self.a, [], order, one, end=[]))
        self.assertEqual(caught.exception.variant, "loft_shape")
        self.assertEqual(caught.exception.inner_variant, "point_station")
        node = self.doc.insert(Node.loft(self.a, [], order, one, end=up(-1.0)))
        with self.assertRaises(pncad.EvaluationError) as caught:
            evaluate(self.doc).value(node)
        error = caught.exception
        self.assertEqual((error.kind, error.inner_kind), ("loft", "point_not_past"))


class TestSetLoftSections(unittest.TestCase):
    def setUp(self):
        self.doc = Doc()
        self.a = self.doc.insert(Node.profile(square(0.5)))
        self.b = self.doc.insert(Node.profile(square(0.4)))
        self.c = self.doc.insert(Node.profile(square(0.3)))
        self.loft = self.doc.insert(
            Node.loft(
                self.a, [(self.b, up(1.0))], LoftMatch.in_order(), Formula.count(1)
            )
        )

    def test_a_section_added_with_its_station_evaluates(self):
        # Broken by a binding that drops `then` or its stations: the
        # volume is the frusta through the sections at the stations
        # written.
        a, b = self.doc.section_ids(self.loft)
        self.doc.apply(
            DocEdit.set_loft_sections(
                self.loft,
                (self.a, a),
                [(self.b, up(1.0), b), (self.c, up(2.5), None)],
                LoftMatch.in_order(),
                start=None,
                end=None,
            )
        )
        kept = self.doc.section_ids(self.loft)
        self.assertEqual(kept[:2], [a, b], "the kept sections keep their ids")
        self.assertNotIn(kept[2], [a, b], "the added section's id is minted")
        run = evaluate(self.doc)
        self.assertTrue(run.succeeded(self.loft))
        volume = pinned(run.value(self.loft).body()).volume
        # A degree-1 loft is a frustum per pair of sections.
        frusta = 4 / 3 * (1.0 * (0.25 + 0.2 + 0.16) + 1.5 * (0.16 + 0.12 + 0.09))
        self.assertAlmostEqual(volume, frusta, places=9)

    def test_a_non_loft_refuses(self):
        # Broken by a tag that moved, or a door that writes sections
        # onto any node.
        with self.assertRaises(EditError) as caught:
            self.doc.apply(
                DocEdit.set_loft_sections(
                    self.b,
                    (self.a, None),
                    [(self.b, up(1.0), None)],
                    LoftMatch.in_order(),
                    start=None,
                    end=None,
                )
            )
        self.assertEqual(caught.exception.variant, "set_loft_sections_on_non_loft")
        self.assertEqual(caught.exception.node, self.b)

    def test_a_shape_refuses_at_both_doors_and_its_values_at_evaluation(self):
        # Broken by a shape check one door asks and the other does not,
        # or by a door that reads a value: one section and an empty
        # station refuse at `insert` and `set_loft_sections`; a station
        # that slides by nothing and degree 2 through two sections are
        # admitted by both and refused when the loft evaluates.
        for then, fault in [
            ([], "too_few_sections"),
            ([(self.b, [])], "empty_station"),
        ]:
            with self.subTest(fault=fault):
                with self.assertRaises(EditError) as inserted:
                    self.doc.insert(
                        Node.loft(self.a, then, LoftMatch.in_order(), Formula.count(1))
                    )
                self.assertEqual(inserted.exception.variant, "loft_shape")
                self.assertEqual(inserted.exception.inner_variant, fault)
                with self.assertRaises(EditError) as rewritten:
                    self.doc.apply(
                        DocEdit.set_loft_sections(
                            self.loft,
                            (self.a, None),
                            [(profile, station, None) for profile, station in then],
                            LoftMatch.in_order(),
                            start=None,
                            end=None,
                        )
                    )
                self.assertEqual(rewritten.exception.variant, "loft_shape")
                self.assertEqual(rewritten.exception.inner_variant, fault)

        def refused(doc, node):
            with self.assertRaises(pncad.EvaluationError) as caught:
                evaluate(doc).value(node)
            return caught.exception

        flat = self.doc.insert(
            Node.loft(
                self.a, [(self.b, up(0.0))], LoftMatch.in_order(), Formula.count(1)
            )
        )
        stacked = refused(self.doc, flat)
        self.assertEqual(
            (stacked.kind, stacked.inner_kind), ("loft", "degenerate_stacking")
        )
        steep = self.doc.insert(
            Node.loft(
                self.a, [(self.b, up(1.0))], LoftMatch.in_order(), Formula.count(2)
            )
        )
        self.assertEqual(refused(self.doc, steep).kind, "count_out_of_range")
        cubic = self.doc.insert(
            Node.loft(
                self.a,
                [(self.b, up(1.0)), (self.c, up(2.0))],
                LoftMatch.in_order(),
                Formula.count(2),
            )
        )
        self.doc.apply(
            DocEdit.set_loft_sections(
                cubic,
                (self.a, None),
                [(self.c, up(2.0), None)],
                LoftMatch.in_order(),
                start=None,
                end=None,
            )
        )
        self.assertEqual(refused(self.doc, cubic).kind, "count_out_of_range")

    def test_a_section_kept_twice_refuses(self):
        # Broken by a binding that drops `keep`, or a door that lets two
        # sections share one id (and so one name).
        a, _ = self.doc.section_ids(self.loft)
        with self.assertRaises(EditError) as caught:
            self.doc.apply(
                DocEdit.set_loft_sections(
                    self.loft,
                    (self.a, a),
                    [(self.b, up(1.0), a)],
                    LoftMatch.in_order(),
                    start=None,
                    end=None,
                )
            )
        self.assertEqual(caught.exception.variant, "section_ids_refused")
        self.assertEqual(caught.exception.inner_variant, "repeated")
        self.assertEqual(caught.exception.node, self.loft)

    def test_set_members_keeps_the_count(self):
        # Broken by a count check that is dropped: a third section
        # would have no station.
        with self.assertRaises(EditError) as caught:
            self.doc.apply(DocEdit.set_members(self.loft, [self.a, self.b, self.c]))
        self.assertEqual(caught.exception.variant, "loft_section_count")
        self.assertEqual((caught.exception.count, caught.exception.given), (2, 3))


def rectangle_to_circle_volume(half_width, half_height, r, h):
    """The volume between a rectangle and a circle of radius `r` a height
    `h` above it, with nothing of the kernel's: each wall blends a straight run of the rectangle with a
    rational-quadratic arc of the circle in homogeneous coordinates."""
    w, d = half_width, half_height
    corners = [
        ((-w, -d), (w, -d), 225, 315),
        ((w, -d), (w, 0), 315, 360),
        ((w, 0), (w, d), 0, 45),
    ]
    corners += [
        ((w, d), (-w, d), 45, 135),
        ((-w, d), (-w, 0), 135, 180),
        ((-w, 0), (-w, -d), 180, 225),
    ]

    def ring(v):
        """The walls' points at `v`, in order round the loft."""
        steps, points = 50, []
        for a, b, first, last in corners:
            half = math.radians((last - first) / 2)
            angles = [math.radians(t) for t in (first, (first + last) / 2, last)]
            for i in range(steps):
                u = i / steps
                basis = ((1 - u) ** 2, 2 * u * (1 - u), u * u)
                weights = (1.0, math.cos(half), 1.0)
                arc = [
                    r * sum(q * f(t) for q, t in zip(basis, angles, strict=True))
                    for f in (math.cos, math.sin)
                ]
                rim = sum(q * k for q, k in zip(basis, weights, strict=True))
                weight = (1 - v) + v * rim
                run = [a[k] + u * (b[k] - a[k]) for k in (0, 1)]
                # At one `v` the height varies along the wall.
                x, y = (((1 - v) * run[k] + v * arc[k]) / weight for k in (0, 1))
                points.append((x, y, h * v * rim / weight))
        return points

    # The divergence theorem over the walls' quadrilaterals and the top
    # disc; the bottom lies through the origin.
    layers = 50
    rings = [ring(k / layers) for k in range(layers + 1)]
    six = 0.0

    def triple(p, q, s):
        return (
            p[0] * (q[1] * s[2] - q[2] * s[1])
            - p[1] * (q[0] * s[2] - q[2] * s[0])
            + p[2] * (q[0] * s[1] - q[1] * s[0])
        )

    for low, high in itertools.pairwise(rings):
        for i in range(len(low)):
            j = (i + 1) % len(low)
            six += triple(low[i], low[j], high[j]) + triple(low[i], high[j], high[i])
    return six / 6 + h * math.pi * r * r / 3


class TestLoftMatch(unittest.TestCase):
    def setUp(self):
        self.doc = Doc()
        self.base = self.doc.insert(
            Node.profile(rectangle((0 * m, 0 * m), 20 * m, 10 * m))
        )
        self.neck = self.doc.insert(Node.profile(circle((0 * m, 0 * m), 5 * m)))

    def side(self, profile, k):
        return Piece(self.doc.step_ids(profile)[0][0], Role.piece(k))

    def struts(self):
        """Each corner to the middle of its quarter turn, and each end of
        the circle's level diameter to the middle of the side it faces."""

        def at(profile, k):
            return LoftStrutEnd.vertex(self.side(profile, k))

        def on(profile, k, f):
            return LoftStrutEnd.along(self.side(profile, k), f)

        base, neck = self.base, self.neck
        return [
            [at(base, 0), on(neck, 1, 0.25)],
            [at(base, 1), on(neck, 1, 0.75)],
            [on(base, 1, 0.5), at(neck, 0)],
            [at(base, 2), on(neck, 0, 0.25)],
            [at(base, 3), on(neck, 0, 0.75)],
            [on(base, 3, 0.5), at(neck, 1)],
        ]

    def loft(self, matching):
        return Node.loft(self.base, [(self.neck, up(10.0))], matching, Formula.count(1))

    def test_a_rectangle_lofts_to_a_circle(self):
        # Broken by a binding that drops a strut, or crosses its ends or
        # its fraction.
        loft = self.doc.insert(
            self.loft(LoftMatch.struts([(s, None) for s in self.struts()]))
        )
        ids = self.doc.strut_ids(loft)
        self.assertEqual(len(set(ids)), 6, "every strut has an id of its own")
        volume = pinned(evaluate(self.doc).value(loft).body()).volume
        want = rectangle_to_circle_volume(10.0, 5.0, 5.0, 10.0)
        self.assertLess(abs(volume - want), 1e-3 * want)

        # The struts kept by their ids, and one kept twice.
        a, b = self.doc.section_ids(loft)

        def write(keep):
            self.doc.apply(
                DocEdit.set_loft_sections(
                    loft,
                    (self.base, a),
                    [(self.neck, up(12.0), b)],
                    LoftMatch.struts(list(zip(self.struts(), keep, strict=True))),
                    start=None,
                    end=None,
                )
            )

        write(ids)
        self.assertEqual(self.doc.strut_ids(loft), ids)
        with self.assertRaises(EditError) as caught:
            write([ids[0], *ids[:5]])
        self.assertEqual(caught.exception.variant, "strut_ids_refused")
        self.assertEqual(caught.exception.inner_variant, "repeated")

    def test_a_match_that_does_not_decide_refuses(self):
        # Broken by a default match, or a tag that moved.
        with self.assertRaises(TypeError):
            Node.loft(self.base, [(self.neck, up(10.0))], v_degree=Formula.count(1))
        rows = [
            (LoftMatch.in_order(), "vertex_counts"),
            (
                LoftMatch.struts([(s, None) for s in self.struts()[:5]]),
                "vertex_without_strut",
            ),
        ]
        for matching, inner in rows:
            with self.subTest(inner=inner):
                loft = self.doc.insert(self.loft(matching))
                with self.assertRaises(pncad.EvaluationError) as caught:
                    evaluate(self.doc).value(loft)
                self.assertEqual(
                    (caught.exception.kind, caught.exception.inner_kind),
                    ("skin", inner),
                )
        short = [(s[:1], None) for s in self.struts()]
        with self.assertRaises(EditError) as caught:
            self.doc.insert(self.loft(LoftMatch.struts(short)))
        self.assertEqual(caught.exception.variant, "loft_shape")
        self.assertEqual(caught.exception.inner_variant, "strut_ends")
        self.assertEqual((caught.exception.index, caught.exception.count), (0, 1))
        # A rectangle draws no piece 7.
        undrawn = [
            *self.struts()[:5],
            [LoftStrutEnd.along(self.side(self.base, 7), 0.5), self.struts()[5][1]],
        ]
        with self.assertRaises(EditError) as caught:
            self.doc.insert(self.loft(LoftMatch.struts([(s, None) for s in undrawn])))
        self.assertEqual(caught.exception.inner_variant, "strut_undrawn")
        self.assertEqual(caught.exception.index, 5)

    def test_a_rectangle_wraps_to_a_circle(self):
        # Broken by a binding that lists struts for `wrap`, or that writes
        # another match.
        loft = self.doc.insert(self.loft(LoftMatch.wrap()))
        self.assertEqual(self.doc.strut_ids(loft), [])
        volume = pinned(evaluate(self.doc).value(loft).body()).volume
        want = 10.0 * (200.0 / 3.0 + 60.0 * 5.0 / 6.0 + math.pi * 25.0 / 3.0)
        self.assertLess(abs(volume - want), 1e-6 * want)
        self.assertEqual(LoftMatch.wrap(), LoftMatch.wrap())
        self.assertNotEqual(LoftMatch.wrap(), LoftMatch.in_order())
        self.assertEqual(repr(LoftMatch.wrap()), "LoftMatch.wrap()")

        # A part between two struts is one a pattern can ask for.
        walls = [SegPat.tag(SegTag.LoftWall), SegPat.tag(SegTag.Between)]
        past = Selector.of(NamePat.of_kind(EntityKind.Face).path(walls))
        found = evaluate(self.doc).select(loft, past)
        self.assertEqual(
            len(found), 6, "a side that meets an arc within it, and the cones beside it"
        )

        ell = [(0, 0), (4, 0), (4, 2), (2, 2), (2, 4), (0, 4)]
        bent = self.doc.insert(Node.polygon([(x * m, y * m) for x, y in ell]))
        loft = self.doc.insert(
            Node.loft(self.base, [(bent, up(1.0))], LoftMatch.wrap(), Formula.count(1))
        )
        with self.assertRaises(pncad.EvaluationError) as caught:
            evaluate(self.doc).value(loft)
        self.assertEqual(
            (caught.exception.kind, caught.exception.inner_kind),
            ("skin", "wrap_not_convex"),
        )

    def test_a_piece_an_edit_takes_strands_its_strut(self):
        # Broken by a report that looks only for a step that is gone: a
        # rectangle drawn again as a circle keeps its step and draws
        # pieces 0 and 1 alone.
        loft = self.doc.insert(
            self.loft(LoftMatch.struts([(s, None) for s in self.struts()]))
        )
        disc = circle((0 * m, 0 * m), 9 * m)
        keep = {disc.step: self.doc.step_ids(self.base)[0][0]}
        self.doc.apply(DocEdit.set_program(self.base, disc, [keep]))
        rows = [
            r.node for r in self.doc.last_maintenance if r.variant == "stranded_strut"
        ]
        self.assertEqual(rows, [loft] * 3, "the struts on pieces 2, 3 and 3")


if __name__ == "__main__":
    unittest.main()
