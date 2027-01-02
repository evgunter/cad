"""The PATHS authoring lattice, from Python.

Three things are asserted here, and they are the three halves of the
§L4 type story that a runtime can see:

1. The lattice WALKS — every verb of the current Rust vocabulary is
   reachable from the state that owns it, and the loop it lowers has
   the vertices the algebra says it has. That the set is COMPLETE is
   not this file's claim and cannot be: a corpus walk stays green
   whatever the kernel gains. The crate's `surface_census` is what
   holds the claim, keyed on `Verb::ALL` and `ArcMode::ALL`; what
   lives here is that each verb, once reachable, does what it says.
2. The off-lattice states are ABSENT. This file is the Python analog
   of the Rust E0599 compile-fail probes: a double director,
   `.tangent()` on a plain point, a leading `.fillet`, a leg from a
   half-bound tip, and `close()` are not methods that refuse — they
   are methods that do not exist.
3. Geometry refusals fire AT THE CALL SITE, as `pncad.PathError`
   carrying the kernel's own stable `variant` tag. Nothing is
   pre-checked in Python, so these are the kernel's refusals arriving
   unmodified, one stack frame from the verb that caused them.
"""

import math
import unittest

import pncad
from pncad import (
    Ahead,
    Arc,
    ArcLen,
    ArcSide,
    ArcSweep,
    Bulge,
    Center,
    Doc,
    DocEdit,
    End,
    Formula,
    Frame,
    FreeVar,
    Line,
    Node,
    Open,
    Radius,
    Role,
    Start,
    Stretched,
    Sweep,
    VarName,
    Via,
    angle,
    circle,
    circle_split,
    ellipse,
    deg,
    evaluate,
    load,
    m,
    rad,
    rectangle,
    start,
    toward,
)

from placing import against
from measuring import pinned

ORIGIN = (0 * m, 0 * m)


class TestTheLatticeWalks(unittest.TestCase):
    """Each state's legal continuations, exercised."""

    def test_a_polygon_is_the_straight_run(self):
        loop = (
            start(ORIGIN)
            .line_to((3 * m, 0 * m))
            .line_to((3 * m, 2 * m))
            .line_to((0 * m, 2 * m))
            .line_to(Start)
        )
        self.assertEqual(loop.vertex_count, 4)
        # One step per verb: four binders plus the closing one.
        self.assertEqual(loop.step_count, 5)

    def test_the_fillet_trims_its_two_carriers(self):
        loop = (
            start(ORIGIN)
            .line_to((3 * m, 0 * m))
            .toward(0.0, 1.0)
            .fillet(0.5 * m)
            .toward(-1.0, 0.0)
            .to((0 * m, 2 * m))
            .line_to(Start)
        )
        # Three sharp corners survive; the fourth is replaced by the
        # arc's two tangent points. The virtual corner is never a
        # vertex, because it is never authored.
        self.assertEqual(loop.vertex_count, 5)

    def test_the_tangent_seam_closes_with_an_arc(self):
        loop = (
            start(ORIGIN)
            .line_to((2 * m, 0 * m))
            .turn(90 * deg)
            .line(1 * m)
            .tangent()
            .arc_to(End(Start))
        )
        self.assertEqual(loop.vertex_count, 3)

    def test_a_line_to_after_a_direction_runs_along_it(self):
        """A slot: each side leaves its arc along the tangent and names
        where it ends, and the close arrives there. A target off the ray
        refuses at the call, and so does one a turn away."""
        arc_end = (
            start(ORIGIN)
            .angle(0 * deg)
            .line_to((3 * m, 0 * m))
            .tangent()
            .arc_to(End((3 * m, 2 * m)))
            .tangent()
        )
        slot = arc_end.line_to((0 * m, 2 * m)).tangent().arc_to(End(Start.arrives_tangent()))
        self.assertEqual(slot.vertex_count, 4)
        with self.assertRaises(pncad.PathError) as raised:
            arc_end.line_to((0 * m, 2.5 * m))
        self.assertEqual(raised.exception.variant, "continuation_target_off_ray")
        square = (
            start(ORIGIN)
            .line_to((2 * m, 0 * m))
            .line_to((2 * m, 2 * m))
            .line_to((0 * m, 2 * m))
            .toward(0.0, -1.0)
        )
        self.assertEqual(square.line_to(Start).vertex_count, 4)

    def test_the_cusp_verb_authors_the_reverse_tangent_joint(self):
        """Evaluating clean, with nothing decided from values, is the
        assertion that the CONSTRUCTION crossed, not merely that a loop
        lowered: the same table no constructor built is decided tangent
        and recorded (the Rust twin, `tangent_joints.rs`). The same
        figure with `turn(180 * deg)` where `cusp()` stands refuses
        `junction_cusp` at the call: the geometry is identical and only
        the construction differs.
        """
        # The lune between two internally tangent circles, cut on the
        # y axis — the wedge-0/2π figure. `cusp()` is `tangent()`'s
        # mirror: it departs along the NEGATED incoming ray, so the
        # kiss is exact by construction.
        lune = (
            start((0 * m, 4 * m))
            .angle(-90 * deg)
            .line(2 * m)
            .turn(90 * deg)
            .arc_to(End(ORIGIN))
            .cusp()
            .arc_to(End(Start))
        )
        self.assertEqual(lune.vertex_count, 3)
        doc = Doc()
        node = doc.insert(Node.profile(lune))
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(node))
        self.assertEqual(ev.coincidences(node), [])

    def test_the_three_arc_binding_modes(self):
        # One leg verb, three spec MODES: the mode is the binding, and
        # which modes a state admits is the admissibility matrix.
        via = (
            start((1 * m, 0 * m))
            .arc_to(Via((0 * m, 1 * m), (-1 * m, 0 * m)))
            .line_to(Start)
        )
        centre = (
            start((1 * m, 0 * m))
            .arc_to(Center(ORIGIN, ArcSweep.Ccw, (-1 * m, 0 * m)))
            .line_to(Start)
        )
        bulge = start((1 * m, 0 * m)).arc_to(Bulge((-1 * m, 0 * m), 1.0)).line_to(Start)
        for name, loop in [("via", via), ("centre", centre), ("bulge", bulge)]:
            with self.subTest(mode=name):
                self.assertEqual(loop.vertex_count, 2)

    def test_an_arc_that_fixes_its_departure_runs_from_a_bound_direction(self):
        # The unit circle about (0, 1), a quarter at a time: from its foot
        # along +x to (1, 1), and home from (-1, 1) along -y.
        centre, b = (0 * m, 1 * m), math.tan(math.pi / 8)
        half = math.sqrt(0.5)
        foot = start(ORIGIN).angle(0 * deg)
        # `Start` takes a corner at the seam, and a smooth one declared.
        corner = (
            start(ORIGIN)
            .line_to((0 * m, 1 * m))
            .line_to((-1 * m, 1 * m))
            .angle(-90 * deg)
        )
        smooth = (
            foot.arc_to(End((1 * m, 1 * m)))
            .tangent()
            .arc_to(End((-1 * m, 1 * m)))
            .tangent()
        )

        def modes(mid, p):
            return {
                "Bulge": Bulge(p, b),
                "Via": Via(mid, p),
                "Center": Center(centre, ArcSweep.Ccw, p),
            }

        for name, spec in modes(
            (half * m, (1 - half) * m), (1 * m, 1 * m)
        ).items():
            with self.subTest(mode=name, target="point"):
                loop = foot.arc_to(spec).line_to((0 * m, 1 * m)).line_to(Start)
                self.assertEqual(loop.vertex_count, 3)
                with self.assertRaises(pncad.PathError) as caught:
                    start(ORIGIN).angle(20 * deg).arc_to(spec)
                self.assertEqual(caught.exception.variant, "departure_off_direction")
        for tip, target in ((corner, Start), (smooth, Start.arrives_tangent())):
            for name, spec in modes((-half * m, (1 - half) * m), target).items():
                with self.subTest(mode=name, target=target):
                    self.assertEqual(tip.arc_to(spec).vertex_count, 3)

    def test_an_ellipse_arc_is_a_leg_of_its_own(self):
        # The 2:1 head from its pole down to the wall, whose departure is
        # the arc's own end tangent.
        head = Stretched((0 * m, 5 * m), (1.0, 0.0), 2.0, ArcSweep.Cw, (2 * m, 5 * m))
        loop = (
            start((0 * m, 6 * m))
            .ellipse_to(head)
            .tangent()
            .line(5 * m)
            .line_to(ORIGIN)
            .line_to(Start)
        )
        self.assertEqual(loop.vertex_count, 4)

        # Seamed at the wall's top, the closer is what declares the joint.
        up = Stretched((0 * m, 5 * m), (1.0, 0.0), 2.0, ArcSweep.Ccw, (0 * m, 6 * m))
        loop = (
            start((2 * m, 5 * m))
            .ellipse_to(up)
            .line_to(ORIGIN)
            .line_to((2 * m, 0 * m))
            .line_to(Start.arrives_tangent())
        )
        self.assertEqual(loop.vertex_count, 4)

        # From the wall up, `.tangent()` declares it.
        wall = start((2 * m, 0 * m)).line_to((2 * m, 5 * m))
        with self.assertRaises(pncad.PathError) as caught:
            wall.ellipse_to(up)
        self.assertEqual(caught.exception.variant, "junction_turn_within_tolerance")
        loop = wall.tangent().ellipse_to(up).line_to(ORIGIN).line_to(Start)
        self.assertEqual(loop.vertex_count, 4)
        with self.assertRaises(pncad.PathError) as caught:
            wall.turn(0.5 * rad).ellipse_to(up)
        self.assertEqual(caught.exception.variant, "departure_off_direction")

    def test_an_ellipse_arc_refuses_by_name(self):
        def variant(along, factor, p):
            with self.assertRaises(pncad.PathError) as caught:
                start((2 * m, 0 * m)).ellipse_to(
                    Stretched(ORIGIN, along, factor, ArcSweep.Ccw, p)
                )
            return caught.exception.variant

        pole, x = (0 * m, 1 * m), (1.0, 0.0)
        self.assertEqual(variant((0.0, 0.0), 2.0, pole), "zero_direction")
        self.assertEqual(variant(x, 0.0, pole), "nonpositive_stretch_factor")
        # A factor of 1 draws a circle's arc.
        start((2 * m, 0 * m)).ellipse_to(
            Stretched(ORIGIN, x, 1.0, ArcSweep.Ccw, (0 * m, 2 * m))
        )
        self.assertEqual(variant(x, 2.0, (0 * m, 2 * m)), "stretch_end_off_ellipse")
        self.assertEqual(variant(x, 2.0, Start), "degenerate_ellipse_chord")

    def test_two_arcs_on_one_carrier_meet_at_a_constructed_tangent_joint(self):
        # The half-disc equator's shape at the +y pole: the second arc
        # leaves along the first's tangent (a CONSTRUCTED tangent joint —
        # the sixth round's spelling for adjacent same-carrier arcs)
        # and is derived from that tangent and its target. The verb
        # `arc_continue` this shape used to need is removed (BOOL-10).
        loop = (
            start((1 * m, 0 * m))
            .arc_to(Center(ORIGIN, ArcSweep.Ccw, (0 * m, 1 * m)))
            .tangent()
            .arc_to(End((-1 * m, 0 * m)))
            .line_to(Start)
        )
        self.assertEqual(loop.vertex_count, 3)

    def test_the_fused_verb_authors_both_carriers_and_closes(self):
        # The rocker eye's lens: the entry side rides the left lobe's
        # carrier, one fillet rounds the tip, and the arrival rides the
        # right lobe's carrier back to the entry — ONE authoring act,
        # because an arc and the fillet that trims it are one decision.
        tip = math.sqrt(0.75)
        loop = Open.arc_fillet_arc(
            Center((-0.5 * m, 0 * m), ArcSweep.Ccw, (0 * m, -tip * m)),
            0.25 * m,
            Center((0.5 * m, 0 * m), ArcSweep.Ccw, Start),
        )
        self.assertEqual(loop.vertex_count, 3)

    def test_a_straight_arrival_off_a_fused_arc_incoming(self):
        # The entry side rides the R = 5 circle, the fillet opens
        # against that carrier, and the arrival is the ordinary
        # straight pair. The corner is DERIVED (the ray meets the
        # circle at (±4, 3)); the reach gate discards the root the
        # anchor never came from.
        loop = (
            Open.arc_fillet(Center(ORIGIN, ArcSweep.Ccw, (5 * m, 0 * m)), 0.5 * m)
            .at((0 * m, 3 * m))
            .toward(-1.0, 0.0)
            .line(3 * m)
            .line_to(Start)
        )
        self.assertEqual(loop.vertex_count, 4)

    def test_the_on_carrier_tip_re_authors_its_carrier_by_radius(self):
        # An on-carrier tip carries position and tangent and nothing
        # else, so the verb that continues it AUTHORS the carrier:
        # `Radius` re-derives the centre from those two bits, which is
        # why tangency there needs nothing value-matched. Here the
        # derived centre IS the authored boss centre, exactly, and the
        # tip stays a vertex: entry, trim, fillet arc, tip, trim,
        # fillet arc, leg end.
        loop = (
            start((5.05 * m, -1.6 * m))
            .toward(2.1, 0.8)
            .fillet_arc(0.5 * m, Center((7 * m, 0 * m), ArcSweep.Ccw, (8.5 * m, 0 * m)))
            .tangent().arc_fillet(Radius(1.5 * m, ArcSide.Left), 0.5 * m)
            .at((4.05 * m, 1.35 * m))
            .toward(-4.1, 0.3)
            .line(1 * m)
            .line_to(Start)
        )
        self.assertEqual(loop.vertex_count, 7)

    def rounded_onto_the_line(self, directed, spec, radius):
        """`spec`'s side off `directed`, a fillet, and an arrival along
        `y = 1.5`."""
        return (
            directed.arc_fillet(spec, radius)
            .toward(-1.0, 0.0)
            .to((-1 * m, 1.5 * m))
            .line_to(Start)
        )

    def test_a_directed_tip_rounds_the_arc_known_by_its_end(self):
        # The quarter of the unit circle about (0, 1). At radius 0.4 the
        # run passes its point (1, 1), at 0.5 it ends there, and at 0.6
        # it would have to end before it.
        spec = End((1 * m, 1 * m))
        entry = start(ORIGIN).toward(1.0, 0.0)
        joined = start((-2 * m, 0 * m)).line_to(ORIGIN).tangent()
        for tip, before in ((entry, 0), (joined, 1)):
            for radius in (0.4 * m, 0.5 * m):
                loop = self.rounded_onto_the_line(tip, spec, radius)
                self.assertEqual(loop.vertex_count, before + 4)
            with self.assertRaises(pncad.PathError):
                self.rounded_onto_the_line(tip, spec, 0.6 * m)
            loop = tip.arc_fillet_arc(
                spec, 0.1 * m, Center((-1 * m, 0.5 * m), ArcSweep.Ccw, (-1 * m, 2.5 * m))
            ).line_to(Start)
            self.assertEqual(loop.vertex_count, before + 4)
            for closing in (Start, Start.arrives_tangent()):
                with self.assertRaises(TypeError):
                    tip.arc_fillet(End(closing), 0.1 * m)

    def test_a_directed_tip_rounds_the_circle_tangent_to_it(self):
        # `Radius` anchors at the tip, so the 0.6 fillet that `End`
        # refuses above is drawn here.
        spec = Radius(1 * m, ArcSide.Left)
        tip = start((-2 * m, 0 * m)).line_to(ORIGIN)
        for directed in (tip.tangent(), tip.angle(0.5 * rad)):
            loop = self.rounded_onto_the_line(directed, spec, 0.1 * m)
            self.assertEqual(loop.vertex_count, 5)
        self.rounded_onto_the_line(tip.tangent(), spec, 0.6 * m)
        loop = (
            tip.tangent()
            .arc_fillet_arc(
                spec, 0.1 * m, Center((-1 * m, 0.5 * m), ArcSweep.Ccw, (-1 * m, 2.5 * m))
            )
            .line_to(Start)
        )
        self.assertEqual(loop.vertex_count, 5)

    def test_sharp_after_an_arc_arrival_takes_an_ordinary_director(self):
        # The interior arc arrival lands on an ordinary directed point
        # (the run to the hard anchor is emitted at the verb), so a
        # SHARP continuation is an ordinary director + leg — the
        # spelling the retired on-carrier state made unrepresentable.
        loop = (
            start((5.05 * m, -1.6 * m))
            .toward(2.1, 0.8)
            .fillet_arc(0.5 * m, Center((7 * m, 0 * m), ArcSweep.Ccw, (8.5 * m, 0 * m)))
            .angle(2.6 * rad)
            .line(1 * m)
            .line_to(Start)
        )
        # Entry, trim, fillet arc, hard anchor, leg end: five vertices,
        # the authored anchor among them as a genuine sharp corner.
        self.assertEqual(loop.vertex_count, 5)

    def test_the_complete_loop_carrier_forms_are_one_step(self):
        self.assertEqual(circle(ORIGIN, 1 * m).step_count, 1)
        self.assertEqual(circle(ORIGIN, 1 * m).vertex_count, 2)
        split = circle_split(ORIGIN, 1 * m, 3, 0 * rad)
        self.assertEqual(split.step_count, 1)
        self.assertEqual(split.vertex_count, 3)
        oval = ellipse((1 * m, 2 * m), (3, 4), 2 * m, 1 * m)
        self.assertEqual((oval.step_count, oval.vertex_count), (1, 1))
        self.assertEqual(oval.step.piece(0).role, Role.piece(0))
        with self.assertRaises(pncad.StepHandleError):
            oval.step.piece(1)
        box = rectangle((1 * m, 2 * m), 3 * m, 1 * m)
        self.assertEqual((box.step_count, box.vertex_count), (1, 4))
        # Its four sides are the one step's pieces 0..3, and no more.
        self.assertEqual(box.step.piece(3).role, Role.piece(3))
        with self.assertRaises(pncad.StepHandleError):
            box.step.piece(4)

    def test_a_tip_forks_for_motif_exploration(self):
        tip = start(ORIGIN).line_to((2 * m, 0 * m))
        short = tip.line_to((2 * m, 1 * m)).line_to(Start)
        tall = tip.line_to((2 * m, 3 * m)).line_to(Start)
        self.assertEqual((short.vertex_count, tall.vertex_count), (3, 3))


class TestTheOneFillet(unittest.TestCase):
    """`fillet_one` writes both of its sides, and the round between them."""

    def side(self, x, y, dx, dy):
        return Line.along(((x * m, y * m), toward(dx, dy)))

    def test_a_rounded_square_is_one_step_a_corner(self):
        r = 0.5 * m
        square = (
            start((0 * m, -2 * m))
            .toward(1.0, 0.0)
            .fillet_one(Ahead, r, self.side(2, 0, 0.0, 1.0))
            .tangent()
            .fillet_one(Ahead, r, self.side(0, 2, -1.0, 0.0))
            .tangent()
            .fillet_one(Ahead, r, self.side(-2, 0, 0.0, -1.0))
            .tangent()
            .fillet_one(Ahead, r, Line.ends_at(Start.arrives_tangent()))
        )
        self.assertEqual(square.vertex_count, 9)
        self.assertEqual(square.step_count, 9)

    def test_every_side_is_arrived_on_from_ahead(self):
        # East from the origin: a line up x = 4, and the circle of radius 2
        # about (4, 2), met going in at (4, 0)'s left.
        east = start((0 * m, 0 * m)).toward(1.0, 0.0)
        up = ((4 * m, 3 * m), toward(0.0, 1.0))
        left = Radius(0.2 * m, ArcSide.Left)
        about = (0 * m, 0 * m)
        quarter = 2 * math.sqrt(0.5) * m
        end = (0 * m, 2 * m)
        west = toward(-1.0, 0.0)
        for round_, to in [
            (0.5 * m, Line.along(up)),
            (0.5 * m, Line.ends_at(up)),
            (left, Arc.center(about, ArcSweep.Ccw, end)),
            (left, Arc.radius(2 * m, ArcSide.Left, end, west)),
            (left, Arc.via((quarter, quarter), (end, west))),
        ]:
            with self.subTest(to=type(to).__name__):
                tip = east.fillet_one(Ahead, round_, to)
                self.assertIsInstance(tip, pncad.PathDirectedPoint)
                self.assertGreaterEqual(tip.end().leg_count, 2)

    def test_the_side_names_the_corner(self):
        # The circle of radius 2 meets x = 1 going in and coming out.
        arc = Center((0 * m, 0 * m), ArcSweep.Ccw, (0.2 * m, -math.sqrt(3.96) * m))
        end = ((1 * m, 5 * m), toward(0.0, 1.0))
        for side in (ArcSide.Left, ArcSide.Right):
            tip = start((0 * m, -2 * m)).fillet_one(
                arc, Radius(0.1 * m, side), Line.ends_at(end)
            )
            self.assertEqual(tip.end().leg_count, 3)
        between = Line.ends_at(((1 * m, 0 * m), toward(0.0, 1.0)))
        with self.assertRaises(pncad.PathError) as caught:
            start((0 * m, -2 * m)).fillet_one(arc, Radius(0.1 * m, ArcSide.Right), between)
        self.assertEqual(caught.exception.variant, "no_corner_of_pair")
        self.assertEqual(len(caught.exception.corners), 1)
        self.assertIn("turns right", str(caught.exception))

    def test_the_round_is_typed_by_the_sides(self):
        east = start((0 * m, 0 * m)).toward(1.0, 0.0)
        line = self.side(4, 0, 0.0, 1.0)
        onto = Arc.center((0 * m, 0 * m), ArcSweep.Ccw, (0 * m, 2 * m))
        sided = Radius(0.2 * m, ArcSide.Left)
        with self.assertRaisesRegex(TypeError, "no side"):
            east.fillet_one(Ahead, sided, line)
        off = Sweep(2 * m, ArcSide.Left, 1 * rad)
        for from_, to in [(Ahead, onto), (off, line), (off, onto)]:
            with self.assertRaisesRegex(TypeError, "Radius"):
                east.fillet_one(from_, 0.2 * m, to)

    def test_ahead_needs_a_direction(self):
        with self.assertRaisesRegex(TypeError, "angle"):
            start((0 * m, 0 * m)).fillet_one(Ahead, 1 * m, self.side(4, 0, 0.0, 1.0))

    def test_it_is_a_step_of_a_document(self):
        outline = (
            start((0 * m, 0 * m))
            .toward(1.0, 0.0)
            .fillet_one(Ahead, 0.5 * m, Line.ends_at(((4 * m, 3 * m), toward(0.0, 1.0))))
            .line_to(Start)
        )
        doc = Doc()
        doc.insert(Node.profile([outline]))
        self.assertTrue(doc.bit_eq(load(doc.save())))


class TestTheOffLatticeStatesAreAbsent(unittest.TestCase):
    """The Python analog of the Rust E0599 probes.

    An off-lattice call is an `AttributeError` because the method does
    not exist on that state's class — not a runtime flag check, and not
    a refusal the geometry layer had to be asked about.
    """

    def test_a_second_director_is_not_a_method(self):
        directed = start(ORIGIN).angle(45 * deg)
        for director in ["angle", "toward", "tangent", "turn"]:
            with self.subTest(director=director):
                self.assertFalse(hasattr(directed, director))

    def test_tangent_needs_a_leg_end_to_inherit_from(self):
        plain = start(ORIGIN)
        self.assertFalse(hasattr(plain, "tangent"))
        self.assertFalse(hasattr(plain, "turn"))
        # A leg end has one, and that asymmetry is the whole point.
        self.assertTrue(hasattr(start(ORIGIN).line_to((1 * m, 0 * m)), "tangent"))

    def test_a_leading_fillet_is_not_a_method(self):
        self.assertFalse(hasattr(Open, "fillet"))
        self.assertFalse(hasattr(start(ORIGIN), "fillet"))

    def test_no_leg_departs_a_half_bound_tip(self):
        for state, name in [
            (Open, "Open"),
            (start(ORIGIN), "PathPoint"),
            (start(ORIGIN).angle(0 * deg).fillet(1 * m).angle(90 * deg), "PathAngle"),
        ]:
            with self.subTest(state=name):
                self.assertFalse(hasattr(state, "line"))
        # A position-only tip can still target: `line_to` needs no
        # bound departure, because the target supplies it.
        self.assertTrue(hasattr(start(ORIGIN), "line_to"))

    def test_a_leg_end_takes_no_bearing_before_tangent(self):
        # A verb that takes a bearing follows the step that writes one.
        end = start(ORIGIN).line_to((1 * m, 0 * m))
        for verb in ["line", "fillet", "fillet_arc"]:
            with self.subTest(verb=verb):
                self.assertFalse(hasattr(end, verb))
                self.assertTrue(hasattr(end.tangent(), verb))
        spec = Radius(2 * m, ArcSide.Left)
        with self.assertRaisesRegex(TypeError, r"first continue smoothly \(`tangent`\)"):
            end.arc_fillet(spec, 0.1 * m)
        end.tangent().arc_fillet(spec, 0.1 * m)
        with self.assertRaisesRegex(TypeError, r"\(`arc_fillet`\)"):
            end.arc_to(spec)

    def test_an_arc_that_takes_a_direction_says_how_to_give_one(self):
        # Each refusal's remedy, followed, writes the same arc.
        def at_the_start():
            return start(ORIGIN)

        def at_a_leg_end():
            return start(ORIGIN).line_to((1 * m, 0 * m))

        corner = End((2 * m, 1 * m))
        specs = [
            corner,
            Sweep(1 * m, ArcSide.Left, 1.0 * rad),
            ArcLen(1 * m, ArcSide.Left, 1 * m),
        ]
        arrival = Center((2 * m, 2 * m), ArcSweep.Ccw, (3 * m, 2 * m))
        writes = {
            "arc_to": lambda tip, spec: tip.arc_to(spec),
            "arc_fillet": lambda tip, spec: tip.arc_fillet(spec, 0.1 * m),
        }
        for tip, smooth in [(at_the_start, False), (at_a_leg_end, True)]:
            for verb, write in writes.items():
                for spec in specs:
                    with self.subTest(tip=tip.__name__, verb=verb, spec=spec):
                        with self.assertRaises(TypeError) as caught:
                            write(tip(), spec)
                        said = str(caught.exception)
                        self.assertIn("give a direction (`angle`", said)
                        self.assertEqual("continue smoothly (`tangent`)" in said, smooth)
                        write(tip().angle(0 * deg if not smooth else 90 * deg), spec)
                        if smooth:
                            write(tip().tangent(), spec)
            with self.assertRaisesRegex(TypeError, r"give a direction \(`angle`"):
                tip().arc_fillet_arc(corner, 0.1 * m, arrival)

    def test_there_is_no_close(self):
        states = [
            Open,
            start(ORIGIN),
            start(ORIGIN).angle(0 * deg),
            start(ORIGIN).line_to((1 * m, 0 * m)),
        ]
        for state in states:
            with self.subTest(state=type(state).__name__):
                self.assertFalse(hasattr(state, "close"))

    def test_the_entry_cannot_close_on_a_start_that_does_not_exist_yet(self):
        self.assertFalse(hasattr(Open, "to"))


class TestRefusalsFireAtTheCallSite(unittest.TestCase):
    """The kernel's typed refusals, raised where the verb was written."""

    def refuses(self, variant, thunk):
        with self.assertRaises(pncad.PathError) as caught:
            thunk()
        self.assertEqual(caught.exception.variant, variant)
        self.assertIsInstance(caught.exception, pncad.PncadError)

    def test_the_junction_checks(self):
        east = start(ORIGIN).line_to((1 * m, 0 * m))
        self.refuses("junction_turn_within_tolerance", lambda: east.angle(0 * deg))
        self.refuses("junction_cusp", lambda: east.angle(180 * deg))
        # `turn(0)` lands in the tangent band by construction.
        self.refuses("junction_turn_within_tolerance", lambda: east.turn(0 * deg))

    def test_the_collinear_tangent_arc_close_refuses(self):
        # Carrier identity is no longer the reason (ruled 2026-09-02:
        # every zero-turn joint is a tangent joint). What
        # refuses is the geometry: Start is collinear with the declared
        # departure and BEHIND it, so the tangent-chord angle is pi and
        # no arc spans the chord.
        self.refuses(
            "degenerate_arc_chord",
            lambda: start(ORIGIN)
            .line_to((1 * m, 0 * m))
            .tangent()
            .arc_to(End(Start)),
        )

    def test_a_fillet_needs_a_corner(self):
        self.refuses(
            "no_corner_for_fillet",
            lambda: start(ORIGIN)
            .line_to((1 * m, 0 * m))
            .toward(0.0, 1.0)
            .fillet(0.2 * m)
            .toward(0.0, 1.0)
            .to((0 * m, 3 * m)),
        )

    def test_a_fillet_refusal_names_every_corner_it_tried(self):
        # The envelope: a refusal about a carrier PAIR reports every
        # corner that refused at the answering stage, each with its own
        # reason and its own point. A straight pair derives one corner,
        # so the list is one row; the reason is reachable without
        # parsing the sentence.
        with self.assertRaises(pncad.PathError) as caught:
            (
                start(ORIGIN)
                .toward(1.0, 0.0)
                .fillet(2.5 * m)
                .toward(0.0, 1.0)
                .to((3 * m, 2 * m))
            )
        err = caught.exception
        self.assertEqual(err.variant, "no_corner_of_pair")
        self.assertEqual(len(err.corners), 1)
        (x, y, reason) = err.corners[0]
        self.assertEqual(reason, "anchor_outside_trimmed_extent")
        self.assertAlmostEqual(x, 3.0)
        self.assertAlmostEqual(y, 0.0)
        # The sentence names the corner it is about.
        self.assertIn("at corner (", str(err))
        # Every other refusal carries the attribute too, empty.
        with self.assertRaises(pncad.PathError) as other:
            circle(ORIGIN, 0 * m)
        self.assertIsNone(other.exception.corners)

    def test_the_sign_gates(self):
        self.refuses("nonpositive_circle_radius", lambda: circle(ORIGIN, 0 * m))
        self.refuses("circle_split_count", lambda: circle_split(ORIGIN, 1 * m, 1, 0 * rad))
        self.refuses("nonpositive_rectangle_side", lambda: rectangle(ORIGIN, 0 * m, 1 * m))
        self.refuses("nonpositive_rectangle_side", lambda: rectangle(ORIGIN, 1 * m, -1 * m))
        x, flat = (1.0, 0.0), "nonpositive_ellipse_semi_axis"
        self.refuses(flat, lambda: ellipse(ORIGIN, x, 0 * m, 1 * m))
        self.refuses(flat, lambda: ellipse(ORIGIN, x, 1 * m, -1 * m))
        self.refuses("zero_direction", lambda: ellipse(ORIGIN, (0, 0), 2 * m, 1 * m))
        self.refuses("zero_direction", lambda: start(ORIGIN).toward(0.0, 0.0))
        # A director past the ~1e154 overflow band is NOT a zero
        # direction and does not get that word: the norm overflows to
        # infinity, which reads maximally definite to the sign gate,
        # and the door used to return a stored ray of (0, 0) through
        # this very call.
        self.refuses("non_finite_direction", lambda: start(ORIGIN).toward(1e200, 0.0))
        self.refuses(
            "nonpositive_fillet_radius",
            lambda: start(ORIGIN)
            .line_to((1 * m, 0 * m))
            .toward(0.0, 1.0)
            .fillet(0 * m),
        )

    def test_coordinates_are_typed_quantities(self):
        # A bare number is a boundary refusal, not an ambiguous unit.
        with self.assertRaises(TypeError):
            start((0.0, 0.0))
        with self.assertRaises(TypeError):
            start(ORIGIN).line_to((1 * m, 0 * m)).turn(1.0)

    def test_an_arc_known_by_its_end_needs_a_bound_direction(self):
        # A bare point and a leg end bind none, and an arrival is never
        # known by its end: each a boundary refusal, no kernel call made.
        corner = End((1 * m, 1 * m))
        tip = start(ORIGIN).line_to((1 * m, 0 * m))
        for write in (
            lambda: start(ORIGIN).arc_to(corner),
            lambda: tip.arc_to(corner),
            lambda: tip.tangent().fillet_arc(0.1 * m, corner),
        ):
            with self.assertRaises(TypeError):
                write()


class TestTheSeamArrival(unittest.TestCase):
    """`Start.arrives_tangent()`: the seam's joint DECLARED tangent.

    The seam is the one joint whose arriving leg is authored last, so
    its declaration rides the target. Each closer below is shown in a
    pair: the undeclared close of the same figure refuses
    `seam_turn_within_tolerance` at the call, and the declared one closes and
    evaluates — the declaration, not the geometry, is what differs.
    """

    def closes_only_declared(self, close):
        with self.assertRaises(pncad.PathError) as caught:
            close(Start)
        self.assertEqual(caught.exception.variant, "seam_turn_within_tolerance")
        loop = close(Start.arrives_tangent())
        doc = Doc()
        node = doc.insert(Node.profile(loop))
        self.assertTrue(evaluate(doc).succeeded(node))
        return loop

    def test_a_straight_closer_declares_the_seam(self):
        # A D: the straight closing leg runs up the entry's own line.
        d = (
            start(ORIGIN)
            .angle(90 * deg)
            .line(2 * m)
            .arc_to(Bulge((0 * m, -2 * m), 1.0))
        )
        loop = self.closes_only_declared(d.line_to)
        self.assertEqual(loop.vertex_count, 3)

    def test_an_arc_known_by_its_end_declares_the_seam(self):
        stadium = (
            start(ORIGIN)
            .angle(0 * deg)
            .line(2 * m)
            .tangent()
            .arc_to(End((2 * m, 2 * m)))
            .tangent()
            .line(2 * m)
            .tangent()
        )
        loop = self.closes_only_declared(lambda target: stadium.arc_to(End(target)))
        self.assertEqual(loop.vertex_count, 4)

    def test_a_bulge_closer_declares_the_seam(self):
        # Three sides of a square, then a quarter-bulge arc whose end
        # tangent lands on the entry's outgoing direction.
        tip = (
            start(ORIGIN)
            .angle(0 * deg)
            .line(2 * m)
            .turn(90 * deg)
            .line(2 * m)
            .turn(90 * deg)
            .line(2 * m)
            .turn(90 * deg)
            .line(1 * m)
        )
        loop = self.closes_only_declared(lambda target: tip.arc_to(Bulge(target, 1.0)))
        self.assertEqual(loop.vertex_count, 5)

    def test_the_declaration_is_checked(self):
        # A square's seam is a right angle; declaring it tangent is
        # contradicted by the geometry, and the kernel says so.
        tip = (
            start(ORIGIN)
            .line_to((1 * m, 0 * m))
            .line_to((1 * m, 1 * m))
            .line_to((0 * m, 1 * m))
        )
        with self.assertRaises(pncad.PathError) as caught:
            tip.line_to(Start.arrives_tangent())
        self.assertEqual(caught.exception.variant, "seam_arrival_off_direction")

    def up_the_side(self):
        # A +x side, then up to (2, 1): the circle about (0, 2.5)
        # through that tip arrives along +x at the entry.
        return (
            start(ORIGIN)
            .toward(1.0, 0.0)
            .line(2 * m)
            .line_to((2 * m, 1 * m))
        )

    def test_a_via_closer_declares_the_seam(self):
        tip = self.up_the_side()
        loop = self.closes_only_declared(
            lambda target: tip.arc_to(Via((-2.5 * m, 2.5 * m), target))
        )
        self.assertEqual(loop.vertex_count, 3)

    def test_a_center_closer_declares_the_seam(self):
        tip = self.up_the_side()
        loop = self.closes_only_declared(
            lambda target: tip.arc_to(Center((0 * m, 2.5 * m), ArcSweep.Ccw, target))
        )
        self.assertEqual(loop.vertex_count, 3)

    def test_the_via_arrival_takes_its_direction_from_the_declaration(self):
        # The `Via` arrival's director is free, so the declaration
        # supplies `Start`'s own direction and the close completes at
        # the verb.
        corner = start(ORIGIN).toward(1.0, 0.0).line(2 * m).toward(-1.0, 1.0)
        loop = corner.fillet_arc(
            0.2 * m, Via((0 * m, 4 * m), Start.arrives_tangent())
        )
        self.assertIsInstance(loop, pncad.ClosedLoop)

    def test_arc_onto_closes_the_b_at_a_sharp_seam(self):
        # Ev's B, entered at the spine's foot: the lower bump's arrival
        # is known, its departure is not.
        b = (
            start(ORIGIN)
            .toward(0.0, 1.0)
            .line(2 * m)
            .toward(1.0, 0.0)
            .arc_to(End((0.25 * m, 1 * m)))
            .arc_onto(Start(toward(-1.0, 0.0)))
        )
        self.assertEqual(b.vertex_count, 3)

    def test_arc_onto_supplies_the_declared_arrival(self):
        # A D whose cap leaves a corner and arrives along the entry's
        # own direction: undeclared it is a tangent seam and refuses.
        tip = start(ORIGIN).toward(0.0, 1.0).line(2 * m).line_to((1 * m, 2 * m))
        with self.assertRaises(pncad.PathError) as caught:
            tip.arc_onto(Start(toward(0.0, 1.0)))
        self.assertEqual(caught.exception.variant, "seam_turn_within_tolerance")
        loop = tip.arc_onto(Start.arrives_tangent())
        self.assertEqual(loop.vertex_count, 3)

    def test_arc_onto_checks_its_derived_departure(self):
        # Off a +x leg end, the arc to (3, 1) arriving north leaves
        # along +x: a tangent departure, refused with its spelling.
        tip = start(ORIGIN).line_to((2 * m, 0 * m))
        with self.assertRaises(pncad.PathError) as caught:
            tip.arc_onto(((3 * m, 1 * m), toward(0.0, 1.0)))
        self.assertEqual(caught.exception.variant, "junction_turn_within_tolerance")
        landed = tip.arc_onto(((3 * m, 2 * m), toward(0.0, 1.0)))
        self.assertIsInstance(landed, pncad.PathDirectedPoint)

    def test_arc_onto_from_a_bound_direction_checks_its_departure(self):
        # The same arc with its departure declared: `.tangent()` agrees
        # with it, a written direction that does not is refused, and one
        # it reverses is a cusp.
        end = start(ORIGIN).line_to((2 * m, 0 * m))
        north = ((3 * m, 1 * m), toward(0.0, 1.0))
        self.assertIsInstance(end.tangent().arc_onto(north), pncad.PathDirectedPoint)
        for tip, target, variant in [
            (end.toward(1.0, 1.0), north, "departure_off_direction"),
            (end.toward(1.0, -1.0), north, "departure_off_direction"),
            (end.tangent(), ((3 * m, 1 * m), toward(0.0, -1.0)), "junction_cusp"),
        ]:
            with self.assertRaises(pncad.PathError) as caught:
                tip.arc_onto(target)
            self.assertEqual(caught.exception.variant, variant)

    def test_the_stadium_closes_on_a_declared_arrival(self):
        stadium = (
            start(ORIGIN)
            .toward(1.0, 0.0)
            .line(2 * m)
            .tangent()
            .arc_to(End((2 * m, 2 * m)))
            .tangent()
            .line(2 * m)
            .tangent()
            .arc_onto(Start.arrives_tangent())
        )
        self.assertEqual(stadium.vertex_count, 4)

    def test_the_targets_spell_themselves(self):
        self.assertEqual(repr(Start.arrives_tangent()), "Start.arrives_tangent()")
        self.assertEqual(repr(Start(toward(-1, 0))), "Start(toward(-1.0, 0.0))")
        self.assertEqual(repr(angle(0.5 * rad)), "angle(0.5 * rad)")


class TestTheProfileNode(unittest.TestCase):
    """`Node.profile` builds the document node from the RECORDED
    program, so authoring and replay are one program."""

    def rounded(self):
        return (
            start(ORIGIN)
            .line_to((3 * m, 0 * m))
            .toward(0.0, 1.0)
            .fillet(0.5 * m)
            .toward(-1.0, 0.0)
            .to((0 * m, 2 * m))
            .line_to(Start)
        )

    def test_an_arc_bearing_profile_evaluates(self):
        doc = Doc()
        solid = doc.insert(Node.extrude(doc.insert(Node.profile(self.rounded())), Formula.length_in(1, m)))
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(solid))
        body = ev.value(solid).body()
        body.validate()
        # 3 x 2 rectangle, one r = 0.5 corner rounded away.
        expected = 6.0 - (0.25 - math.pi / 16.0)
        self.assertAlmostEqual(pinned(body).volume, expected, delta=1e-12)

    def test_the_carrier_form_lands_as_its_own_program_arm(self):
        doc = Doc()
        solid = doc.insert(
            Node.extrude(doc.insert(Node.profile(circle((0 * m, 0 * m), 0.5 * m))), Formula.length_in(2, m))
        )
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(solid))
        volume = pinned(ev.value(solid).body()).volume
        self.assertAlmostEqual(volume, math.pi * 0.25 * 2.0, delta=1e-12)

    def test_a_boss_placed_half_up_fuses_where_it_stands(self):
        # A boss on a plate, placed half its own height up: the fused
        # volume names where the placement put the boss — at z = 0 the
        # boss would be swallowed whole and the union would be 4.0.
        def rect(x0, x1, y0, y1):
            return (
                start((x0 * m, y0 * m))
                .line_to((x1 * m, y0 * m))
                .line_to((x1 * m, y1 * m))
                .line_to((x0 * m, y1 * m))
                .line_to(Start)
            )

        doc = Doc()
        plate = doc.insert(
            Node.extrude(doc.insert(Node.profile(rect(0, 2, 0, 2))), Formula.length_in(1, m))
        )
        boss = doc.insert(
            Node.extrude(
                doc.insert(Node.profile(rect(0.5, 1.5, 0.5, 1.5))),
                Formula.length_in(1, m),
            )
        )
        boss = against(doc, plate, boss, Frame.translation((0 * m, 0 * m, 0.5 * m)))
        fused = doc.insert(Node.union([plate, boss]))
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(fused))
        volume = pinned(ev.value(fused).body()).volume
        self.assertAlmostEqual(volume, 4.5, delta=1e-12)

    def test_the_program_survives_persistence_bit_for_bit(self):
        doc = Doc()
        doc.insert(Node.extrude(doc.insert(Node.profile(self.rounded())), Formula.length_in(1, m)))
        replayed = load(doc.save())
        self.assertTrue(doc.bit_eq(replayed), "replay is bit-identical, not merely close")

    def test_an_ellipse_arc_survives_persistence_bit_for_bit(self):
        lid = Stretched(ORIGIN, (0.6, 0.8), 1.6, ArcSweep.Ccw, (-0.6 * m, -0.8 * m))
        half = start((0.6 * m, 0.8 * m)).ellipse_to(lid).line_to(Start)
        doc = Doc()
        doc.insert(Node.profile(half))
        self.assertTrue(doc.bit_eq(load(doc.save())))

    def test_an_ellipse_of_two_equal_semi_axes_is_a_circle(self):
        # Drawn as an ellipse and kept as one in the document, it sweeps to
        # a circle's wall.
        doc = Doc()
        sketch = doc.insert(Node.profile(ellipse(ORIGIN, (1, 0), 1 * m, 1 * m)))
        body = doc.insert(Node.extrude(sketch, Formula.length_in(1, m)))
        built = evaluate(doc)
        self.assertTrue(built.succeeded(sketch))
        self.assertTrue(built.succeeded(body))
        self.assertTrue(doc.bit_eq(load(doc.save())))

    def test_a_whole_ellipse_survives_persistence_and_reads_variables(self):
        doc = Doc()
        doc.insert(Node.profile(ellipse(ORIGIN, (3, 4), 2 * m, 1 * m)))
        doc.apply(DocEdit.declare_var(VarName("w"), FreeVar.length(0.5 * m)))
        read = doc.insert(Node.profile(ellipse(ORIGIN, (3, 4.0), doc.var(VarName("w")), 1 * m)))
        self.assertTrue(evaluate(doc).succeeded(read))
        self.assertTrue(doc.bit_eq(load(doc.save())))
        # A length at the direction's slot is refused where the loop
        # enters a profile.
        with self.assertRaises(pncad.PncadError):
            doc.insert(Node.profile(ellipse(ORIGIN, (1 * m, 0 * m), 2 * m, 1 * m)))


class TestTheWorkedExample(unittest.TestCase):
    """`examples/bracket.py` is the front-door script; running it is
    the only way it cannot rot."""

    def test_the_bracket_example_runs(self):
        import contextlib
        import io
        import runpy
        from pathlib import Path

        script = (
            Path(__file__).resolve().parents[1] / "examples" / "bracket.py"
        )
        self.assertTrue(script.is_file(), f"missing example: {script}")
        # The script asserts its own oracles and its own STEP
        # round-trip; this only has to let it speak.
        with contextlib.redirect_stdout(io.StringIO()) as out:
            runpy.run_path(str(script), run_name="__main__")
        self.assertIn("re-imported OK", out.getvalue())


if __name__ == "__main__":
    unittest.main()
