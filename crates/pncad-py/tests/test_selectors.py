"""The selector surface's own behavior rows (LIB-PYSEL).

`test_north_star.py` executes the surface at scene scale (the
`diecomposed` flip); these are the door-level rows: the decided
predicate against a face's plane, the typed `SelectRefusal`, and the
boundary refusals on the pattern vocabulary. Everything here narrows
by VALUE — no test reads inside a name text, because that is the
contract the surface exists to keep.
"""

import json
import subprocess
import sys
import unittest
from pathlib import Path

from pncad import (
    ArcSweep,
    CapEnd,
    Center,
    Cmp,
    CurveKind,
    Doc,
    DocEdit,
    EdgeTurn,
    EntityKind,
    EvalError,
    Formula,
    FreeVar,
    LoftMatch,
    VarName,
    GeomPred,
    Lean,
    NamePat,
    Node,
    start,
    SegPat,
    SegTag,
    SelectRefusal,
    Selector,
    Start,
    StationMove,
    SurfaceKind,
    circle,
    evaluate,
    m,
    rad,
)


def unit_cube(doc):
    square = doc.insert(
        Node.polygon([
            (Formula.length_in(0, m), Formula.length_in(0, m)),
            (Formula.length_in(1, m), Formula.length_in(0, m)),
            (Formula.length_in(1, m), Formula.length_in(1, m)),
            (Formula.length_in(0, m), Formula.length_in(1, m)),
        ])
    )
    return doc.insert(Node.extrude(square, Formula.length_in(1, m)))


def floor_of(ev, cube):
    """The cube's floor: the face whose carrier sits at height 0."""
    (floor,) = [f for f in ev.all_faces(cube) if ev.face_frame(cube, f).origin[2].meters == 0.0]
    return floor


class TestOffset(unittest.TestCase):
    """The DECIDED atom: position is relative to one of the body's own
    faces (GS-Q6), signed along its outward normal, the comparison is
    the sign trilean, and the answer agrees with the structural
    description of the same face — the Rust module-docs example,
    crossed."""

    def test_the_top_cap_is_the_face_a_metre_behind_the_floor(self):
        doc = Doc()
        cube = unit_cube(doc)
        ev = evaluate(doc)
        floor = floor_of(ev, cube)

        faces = Selector.of(NamePat.of_kind(EntityKind.Face))
        by_position = ev.select_where(
            cube, faces, [GeomPred.offset(floor, Formula.length_in(-1, m))]
        )
        by_role = ev.select(
            cube,
            Selector.of(
                NamePat.of_kind(EntityKind.Face).seg(
                    SegPat.tag(SegTag.Cap).side(CapEnd.End)
                )
            ),
        )
        self.assertEqual(len(by_position), 1)
        self.assertEqual(by_position, by_role)

        # The walls reach a metre behind the floor and start on it, so
        # they are not at either offset, and each end says so.
        def ask(atom):
            return len(ev.select_where(cube, faces, [atom]))

        up_to, half = Formula.length_in(-1, m), Formula.length_in(-0.5, m)
        self.assertEqual(ask(GeomPred.offset(floor, half)), 0)
        self.assertEqual(ask(GeomPred.min_offset(floor, Cmp.Approx, up_to)), 5)
        self.assertEqual(ask(GeomPred.min_offset(floor, Cmp.Greater, up_to)), 1)
        self.assertEqual(ask(GeomPred.max_offset(floor, Cmp.Greater, up_to)), 5)
        self.assertEqual(ask(GeomPred.min_offset(floor, Cmp.Less, up_to)), 0)
        self.assertEqual(ask(GeomPred.max_offset(floor, Cmp.Less, half)), 1)

    def test_a_bare_offset_takes_no_comparison(self):
        """"Offset above" does not say whether all of the entity is meant
        or some of it, so it has no spelling."""
        with self.assertRaises(TypeError):
            GeomPred.offset("a face", Cmp.Greater, Formula.length_in(1, m))

    def test_a_face_that_is_no_plane_refuses_typed(self):
        """The refusal is the Rust door's own, crossing as the typed
        `SelectRefusal` — reason tag plus the offending face, never a
        silent empty answer: a curved face has no plane, and a name the
        body selected from does not hold names no face of it."""
        doc = Doc()
        cube = unit_cube(doc)
        disc = doc.insert(Node.profile(circle((3 * m, 0 * m), 0.5 * m)))
        rod = doc.insert(Node.extrude(disc, Formula.length_in(1, m)))
        ev = evaluate(doc)
        (wall,) = [
            f for f in ev.all_faces(rod) if ev.face_carrier_kind(rod, f) == SurfaceKind.Cylinder
        ][:1]
        faces = Selector.of(NamePat.of_kind(EntityKind.Face))
        with self.assertRaises(SelectRefusal) as caught:
            ev.select_where(
                rod, faces, [GeomPred.offset(wall, Formula.length_in(1, m))]
            )
        refusal = caught.exception
        self.assertEqual(refusal.reason, "not_a_plane")
        self.assertEqual(refusal.face, wall)
        # The stub-promised attributes are PRESENT and None, not
        # missing (the over-promising-stub rule).
        self.assertIsNone(refusal.name)
        self.assertIsNone(refusal.predicate)

        with self.assertRaises(SelectRefusal) as caught:
            ev.select_where(
                cube, faces, [GeomPred.offset(wall, Formula.length_in(1, m))]
            )
        self.assertEqual(caught.exception.reason, "face_unresolved")
        self.assertEqual(caught.exception.face, wall)

    def test_a_named_comparand_refuses_at_the_predicate(self):
        """The comparand is lowered where the predicate is built, and
        no document is in scope there: a formula that writes a name
        refuses at once, typed, rather than reaching a selection that
        could not read it."""
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("gap"), FreeVar.length(1 * m)))
        cube = unit_cube(doc)
        floor = floor_of(evaluate(doc), cube)
        with self.assertRaises(EvalError) as caught:
            GeomPred.offset(floor, doc.parse_formula("gap"))
        self.assertEqual(caught.exception.variant, "unlowered_name")
        self.assertEqual(caught.exception.name, "gap")

    def test_an_in_band_margin_refuses_rather_than_guessing(self):
        """The decided trilean's REFUSAL arm, end to end: a candidate
        whose margin lands strictly inside the ambiguity band
        (ε, K·ε) is neither included nor dropped — the query raises
        the typed refusal naming the funnel site (SELECT-DESIGN §2's
        razor-thin-selection-cliff rule, crossing exactly as Rust's
        `SelectRefusal::InBand`).

        The sliver: state the top face's offset off by
        ε·(1 + K)/2 — the band's midpoint (`DEFAULT_K` = 10; the ε is
        the document's own, so the row survives CI's tolerance
        sweep)."""
        doc = Doc()
        cube = unit_cube(doc)
        ev = evaluate(doc)
        floor = floor_of(ev, cube)

        sliver = doc.epsilon * (1.0 + 10.0) / 2.0
        with self.assertRaises(SelectRefusal) as caught:
            ev.select_where(
                cube,
                Selector.of(NamePat.of_kind(EntityKind.Face)),
                [GeomPred.offset(floor, Formula.length_in(-1.0 - sliver, m))],
            )
        refusal = caught.exception
        self.assertEqual(refusal.reason, "in_band")
        self.assertEqual(refusal.predicate, "editor_core::SelectionRead::Offset")
        # The candidate is NAMED — as opaque text, carried not read.
        self.assertIsInstance(refusal.name, str)
        self.assertIsNone(refusal.matched)
        self.assertIsNone(refusal.candidates)
        self.assertIsNone(refusal.face)
        self.assertIsNone(refusal.dim)


class TestEdgeTurn(unittest.TestCase):
    """The KEPT turn: how the two faces meet at an edge, by the angle the
    material fills there."""

    EDGES = Selector.of(NamePat.of_kind(EntityKind.Edge))

    def turning(self, ev, body, turns):
        return ev.select_where(body, self.EDGES, [GeomPred.edge_turn(turns)])

    def test_a_notch_is_concave_and_a_set_is_either(self):
        doc = Doc()
        corners = [(0, 0), (2, 0), (2, 1), (1, 1), (1, 2), (0, 2)]
        outline = doc.insert(
            Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners])
        )
        body = doc.insert(Node.extrude(outline, Formula.length_in(1, m)))
        ev = evaluate(doc)
        convex = self.turning(ev, body, EdgeTurn.Convex)
        concave = self.turning(ev, body, EdgeTurn.Concave)
        self.assertEqual((len(convex), len(concave)), (17, 1))
        self.assertEqual(self.turning(ev, body, EdgeTurn.Smooth), [])
        sharp = [EdgeTurn.Convex, EdgeTurn.Concave]
        self.assertEqual(self.turning(ev, body, sharp), ev.all_edges(body))
        self.assertIn("{Convex, Concave}", repr(GeomPred.edge_turn(sharp[::-1])))

        faces = Selector.of(NamePat.of_kind(EntityKind.Face))
        self.assertEqual(ev.select_where(body, faces, [GeomPred.edge_turn(sharp)]), [])

    def test_a_cylinders_seams_are_smooth(self):
        doc = Doc()
        disc = doc.insert(Node.profile(circle((0 * m, 0 * m), 1 * m)))
        rod = doc.insert(Node.extrude(disc, Formula.length_in(1, m)))
        ev = evaluate(doc)
        seams = ev.select_where(rod, self.EDGES, [GeomPred.curve_kind(CurveKind.Line)])
        self.assertTrue(seams)
        self.assertEqual(self.turning(ev, rod, EdgeTurn.Smooth), seams)

    def test_asking_for_no_turn_refuses(self):
        doc = Doc()
        cube = unit_cube(doc)
        with self.assertRaises(SelectRefusal) as caught:
            self.turning(evaluate(doc), cube, [])
        self.assertEqual(caught.exception.reason, "no_turn_asked")
        self.assertIsNone(caught.exception.name)

    def test_an_edge_with_no_answer_refuses_and_its_kinds_leave_it_out(self):
        """A square turned about a line that meets it in one corner alone:
        its rims run into that corner."""
        doc = Doc()
        corners = [(0, 0), (1, 1), (0, 2), (-1, 1)]
        first, *then = (
            doc.insert(
                Node.polygon([
                    (Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners
                ])
            )
            for _ in range(3)
        )
        wedge = doc.insert(
            Node.loft(
                first,
                [
                    (section, [StationMove.spin("x", Formula.angle_in(by, rad))])
                    for section, by in zip(then, (0.4, 0.8), strict=True)
                ],
                LoftMatch.in_order(),
                Formula.count(2),
            )
        )
        ev = evaluate(doc)
        with self.assertRaises(SelectRefusal) as caught:
            self.turning(ev, wedge, EdgeTurn.Convex)
        self.assertEqual(caught.exception.reason, "turn_unread")
        self.assertIn(caught.exception.name, ev.all_edges(wedge))
        walls = GeomPred.adjacent_kinds(SurfaceKind.Nurbs, SurfaceKind.Nurbs)
        rule = [walls, GeomPred.edge_turn([EdgeTurn.Convex, EdgeTurn.Concave])]
        self.assertEqual(len(ev.select_where(wedge, self.EDGES, rule)), 3)


class TestFaceLean(unittest.TestCase):
    """The DECIDED lean: which way a face leans against a pull, the way
    one of the body's own planar faces faces."""

    FACES = Selector.of(NamePat.of_kind(EntityKind.Face))

    def test_a_drafted_and_an_undercut_wall_are_told_from_a_straight_one(self):
        doc = Doc()
        corners = [(0, 0), (4, 0), (3, 1), (3.5, 2), (0, 2)]
        outline = doc.insert(
            Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners])
        )
        body = doc.insert(Node.extrude(outline, Formula.length_in(1, m)))
        ev = evaluate(doc)

        # Pulled along +z, every wall of an extrude is parallel.
        def cap_at(z):
            (cap,) = [
                f for f in ev.all_faces(body) if ev.face_frame(body, f).origin[2].meters == z
            ]
            return cap

        def leaning(pull, lean):
            return ev.select_where(body, self.FACES, [GeomPred.face_lean(pull, lean)])

        top, bottom = cap_at(1.0), cap_at(0.0)
        self.assertEqual(leaning(top, Lean.With), [top])
        self.assertEqual(leaning(top, Lean.Against), [bottom])
        self.assertEqual(len(leaning(top, Lean.Parallel)), 5)
        self.assertEqual(leaning(top, Lean.Both), [])

        # Pulled along +y, the first right wall narrows the body and the
        # second widens it again.
        (lid,) = [
            f
            for f in ev.all_faces(body)
            if ev.face_frame(body, f).origin[1].meters == 2.0
        ]
        with_, against = leaning(lid, Lean.With), leaning(lid, Lean.Against)
        self.assertEqual((len(with_), len(against)), (2, 2))
        self.assertIn(lid, with_)
        self.assertEqual(len(leaning(lid, Lean.Parallel)), 3)

        # A set is one question: what leans back anywhere is two leans,
        # and so is all that the pull releases.
        self.assertEqual(leaning(lid, [Lean.Against, Lean.Both]), against)
        self.assertIn(
            "{Against, Both}",
            repr(GeomPred.face_lean(lid, [Lean.Both, Lean.Against])),
        )
        self.assertEqual(
            leaning(lid, [Lean.With, Lean.Parallel]),
            [f for f in ev.all_faces(body) if f not in against],
        )
        self.assertEqual(leaning(lid, []), [])

    def test_a_rod_across_the_pull_leans_both_ways(self):
        """A round over a flat narrower than it overhangs the flat, and
        only the round leans each way."""
        doc = Doc()
        outline = doc.insert(
            Node.profile(
                start((-0.6 * m, -0.8 * m))
                .line_to((0.6 * m, -0.8 * m))
                .arc_to(Center((0 * m, 0 * m), ArcSweep.Ccw, Start))
            )
        )
        rod = doc.insert(Node.extrude(outline, Formula.length_in(1, m)))
        ev = evaluate(doc)
        (flat,) = [
            f
            for f in ev.all_faces(rod)
            if ev.face_carrier_kind(rod, f) == SurfaceKind.Plane
            and abs(ev.face_frame(rod, f).axis[1]) > 0.5
        ]
        both = ev.select_where(rod, self.FACES, [GeomPred.face_lean(flat, Lean.Both)])
        self.assertTrue(both)
        for face in both:
            self.assertEqual(ev.face_carrier_kind(rod, face), SurfaceKind.Cylinder)

    def test_a_sliver_of_draft_refuses_and_a_set_it_cannot_change_answers(self):
        """A wall 1 m high that runs in by the band's midpoint neither
        leans with the pull nor is parallel to it, and still is no
        undercut."""
        doc = Doc()
        sliver = doc.epsilon * (1.0 + 10.0) / 2.0
        corners = [(0, 0), (1, 0), (1 - sliver, 1), (0, 1)]
        outline = doc.insert(
            Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners])
        )
        block = doc.insert(Node.extrude(outline, Formula.length_in(0.5, m)))
        ev = evaluate(doc)
        (lid,) = [
            f
            for f in ev.all_faces(block)
            if ev.face_frame(block, f).origin[1].meters == 1.0
        ]

        def leaning(leans):
            return ev.select_where(block, self.FACES, [GeomPred.face_lean(lid, leans)])

        for undecided in (Lean.With, Lean.Parallel):
            with self.assertRaises(SelectRefusal) as caught:
                leaning(undecided)
            self.assertEqual(caught.exception.reason, "in_band")
            self.assertIn(caught.exception.name, ev.all_faces(block))
        self.assertEqual(len(leaning([Lean.Against, Lean.Both])), 1)
        self.assertEqual(len(leaning([Lean.With, Lean.Parallel])), 5)

    def test_a_lofted_wall_refuses_unread_and_its_kind_leaves_it_out(self):
        doc = Doc()
        wide, narrow = (
            doc.insert(
                Node.polygon([
                    (Formula.length_in(x * s, m), Formula.length_in(y * s, m))
                    for x, y in [(0, 0), (1, 0), (1, 1), (0, 1)]
                ])
            )
            for s in (1.0, 0.5)
        )
        loft = doc.insert(
            Node.loft(
                wide,
                [(narrow, [StationMove.slide("z", Formula.length_in(1, m))])],
                LoftMatch.in_order(),
                Formula.count(1),
            )
        )
        ev = evaluate(doc)
        planes = ev.select_where(loft, self.FACES, [GeomPred.surface_kind(SurfaceKind.Plane)])
        top = next(f for f in planes if ev.face_frame(loft, f).origin[2].meters == 1.0)
        rule = GeomPred.face_lean(top, Lean.With)
        with self.assertRaises(SelectRefusal) as caught:
            ev.select_where(loft, self.FACES, [rule])
        self.assertEqual(caught.exception.reason, "lean_unread")
        self.assertIn(caught.exception.name, ev.all_faces(loft))
        narrowed = [GeomPred.surface_kind(SurfaceKind.Plane), rule]
        self.assertEqual(ev.select_where(loft, self.FACES, narrowed), [top])

    def test_a_pull_that_is_no_plane_refuses_typed(self):
        doc = Doc()
        cube = unit_cube(doc)
        rod = doc.insert(
            Node.extrude(
                doc.insert(Node.profile(circle((3 * m, 0 * m), 0.5 * m))),
                Formula.length_in(1, m),
            )
        )
        ev = evaluate(doc)
        wall = next(
            f for f in ev.all_faces(rod) if ev.face_carrier_kind(rod, f) == SurfaceKind.Cylinder
        )
        with self.assertRaises(SelectRefusal) as caught:
            ev.select_where(rod, self.FACES, [GeomPred.face_lean(wall, Lean.With)])
        self.assertEqual(caught.exception.reason, "not_a_plane")
        self.assertEqual(caught.exception.face, wall)
        with self.assertRaises(SelectRefusal) as caught:
            ev.select_where(cube, self.FACES, [GeomPred.face_lean(wall, Lean.With)])
        self.assertEqual(caught.exception.reason, "face_unresolved")


class TestPatternBoundary(unittest.TestCase):
    """The pattern vocabulary's runtime boundary: the same shapes the
    ty fixtures pin statically, refused for interpreter-only users."""

    def test_an_empty_selector_matches_nothing(self):
        doc = Doc()
        cube = unit_cube(doc)
        self.assertEqual(evaluate(doc).select(cube, Selector.any_of([])), [])

    def test_matches_takes_a_name_not_prose(self):
        with self.assertRaises(ValueError):
            Selector.of(NamePat.any()).matches("the top edge")

    def test_the_side_argument_is_a_side_vocabulary_value(self):
        with self.assertRaises(TypeError):
            SegPat.tag(SegTag.Cap).side("top")

    def test_a_kind_set_holds_its_own_family(self):
        with self.assertRaises(TypeError):
            GeomPred.curve_kind(EntityKind.Edge)

    def test_builders_return_new_values(self):
        """Patterns are immutable: narrowing `any()` yields a NEW
        pattern; the original still matches everything it did."""
        doc = Doc()
        cube = unit_cube(doc)
        ev = evaluate(doc)
        base = NamePat.any()
        narrowed = base.seg(SegPat.tag(SegTag.Cap))
        self.assertEqual(len(ev.select(cube, Selector.of(narrowed))), 2)
        # 6 faces + 12 edges + 8 vertices + 1 body.
        self.assertEqual(len(ev.select(cube, Selector.of(base))), 27)

    def test_the_union_is_additive(self):
        doc = Doc()
        cube = unit_cube(doc)
        ev = evaluate(doc)
        caps = NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.Cap))
        rims = NamePat.of_kind(EntityKind.Edge).seg(SegPat.tag(SegTag.RimEdge))
        self.assertEqual(len(ev.select(cube, Selector.of(caps))), 2)
        self.assertEqual(len(ev.select(cube, Selector.of(caps).or_(rims))), 10)


# A chain of rows, each over a member of the one before, names its
# faces one level deeper per row; a pattern built by wrapping nests one level
# per wrap. Both are walked on a `threading.Thread` given the wasm32
# build's one-mebibyte stack, less than any thread the binding runs on.
_NESTED = r"""
import json
import sys
import threading

from pncad import Doc, Formula, NamePat, Node, SegPat, VarName, evaluate, m

copies, wraps = int(sys.argv[1]), int(sys.argv[2])
said = {}


def nest(pat, levels):
    for _ in range(levels):
        pat = NamePat.any().seg(SegPat.any().of([pat]))
    return pat


def run():
    doc = Doc()
    zero, one = Formula.length_in(0, m), Formula.length_in(1, m)
    square = doc.insert(
        Node.polygon(
            [(zero, zero), (one, zero), (one, one), (zero, one)],
        )
    )
    node = doc.insert(Node.extrude(square, one))
    source = node
    for level in range(copies):
        node = doc.linear_pattern(
            1,
            source,
            doc.space(node),
            [("x", Formula.length_in(2, m))],
            name=VarName(f"k{level}"),
        )
        source = node[0]
    face = evaluate(doc).all_faces(node)[0]
    try:
        said["as_deep"] = nest(NamePat.any(), copies).matches(face)
        said["one_deeper"] = nest(NamePat.any(), copies + 1).matches(face)
    except ValueError as refused:
        said["refused"] = str(refused)[-300:]
    deep = nest(NamePat.any(), wraps)
    said["levels_shown"] = repr(deep).count("NamePat {")
    said["kept"] = deep.matches(face)


threading.stack_size(1 << 20)
thread = threading.Thread(target=run)
thread.start()
thread.join()
print(json.dumps(said))
"""


class TestNestingPastEveryStack(unittest.TestCase):
    """A name and a pattern nested past every stack are read, matched,
    printed and dropped on a `threading.Thread`, in a child interpreter:
    the failure this row guards against is a dead process."""

    COPIES = 50
    WRAPS = 2_000

    def test_a_deep_name_and_a_deep_pattern_walk_on_a_thread(self):
        child = subprocess.run(
            [sys.executable, "-c", _NESTED, str(self.COPIES), str(self.WRAPS)],
            cwd=Path(__file__).resolve().parent,
            capture_output=True,
            text=True,
            timeout=600,
            check=False,
        )
        self.assertEqual(
            child.returncode,
            0,
            f"the interpreter survives the walks: {child.stderr[-2000:]}",
        )
        said = json.loads(child.stdout)
        self.assertNotIn("refused", said, "the name's own text reads back")
        self.assertTrue(
            said["as_deep"],
            "a name as deep as the chain reads back from its text and "
            "matches a pattern as deep",
        )
        self.assertFalse(said["one_deeper"], "and not one a level deeper")
        self.assertEqual(said["levels_shown"], self.WRAPS + 1, "repr shows every level")
        self.assertFalse(said["kept"], "a pattern deeper than the name does not match it")


if __name__ == "__main__":
    unittest.main()
