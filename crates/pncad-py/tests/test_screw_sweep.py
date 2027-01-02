"""A section swept along a screw, from Python: `Node.sweep` with
`SweepMotion.screw`, its `ScrewStance`s, and where its refusals cross.

The volumes are Pappus's: a section beside the axis sweeps its area
times the way its centroid goes round, and one across it sweeps its area
times the climb.
"""

import math
import unittest

from pncad import (
    Coord,
    Doc,
    DocEdit,
    EditError,
    EvaluationError,
    FreeVar,
    Formula,
    LiteralError,
    Mate,
    MateSense,
    MateValue,
    Node,
    Pose2Def,
    ScrewStance,
    SweepMotion,
    circle,
    evaluate,
    load,
    mm,
    rad,
    start,
)

from measuring import pinned

UPRIGHT = Pose2Def.moved("y")


def rectangle(doc, x, y):
    (a, b), (c, d) = x, y
    return doc.insert(Node.polygon([(u * mm, v * mm) for u, v in ((a, c), (b, c), (b, d), (a, d))]))


def spring(doc, climb=2.0, turns=1.25):
    """Square wire of a millimetre, its middle five from the axis."""
    wire = rectangle(doc, (4.5, 5.5), (-0.5, 0.5))
    return doc.insert(Node.sweep(wire, SweepMotion.screw(ScrewStance.beside(UPRIGHT), climb * mm, turns)))


def m6():
    """One climb of an M6 x 1 thread."""
    return (
        start((3 * mm, 0 * mm))
        .line_to((3 * mm, 0.125 * mm))
        .line_to((2.459 * mm, 0.4375 * mm))
        .line_to((2.459 * mm, 0.6875 * mm))
        .line_to((3 * mm, 1 * mm))
        .end()
    )


def m6_climb():
    """The volume of one climb of it, in cubic millimetres."""
    r, low = 3.0, 2.459
    flank = math.pi * 0.3125 * (r * r + r * low + low * low) / 3
    return math.pi * (0.125 * r * r + 0.25 * low * low) + 2 * flank


class TestScrewSweep(unittest.TestCase):
    def assertHolds(self, doc, node, cubic_mm):
        props = pinned(evaluate(doc).value(node).body())
        self.assertLessEqual(abs(props.volume * 1e9 - cubic_mm), 1e-6 * cubic_mm + props.volume_pad * 1e9)

    def refusal(self, doc, node):
        with self.assertRaises(EvaluationError) as refused:
            evaluate(doc).value(node)
        return refused.exception

    def test_a_square_wire_spring_of_either_hand(self):
        for climb in (2.0, -2.0):
            doc = Doc()
            self.assertHolds(doc, spring(doc, climb), 1.25 * math.tau * 5)

    def test_a_threaded_rod(self):
        doc = Doc()
        thread = doc.insert(Node.path(m6()))
        rod = doc.insert(Node.sweep(thread, SweepMotion.screw(ScrewStance.around(UPRIGHT), 1 * mm, 1.5)))
        self.assertHolds(doc, rod, 1.5 * m6_climb())

    def test_a_disc_is_mated_onto_a_rods_axis_and_cuts_it(self):
        doc = Doc()
        thread = doc.insert(Node.path(m6()))
        rod = doc.insert(Node.sweep(thread, SweepMotion.screw(ScrewStance.around(UPRIGHT), 1 * mm, 1.5)))
        self.assertEqual([doc.output(rod, port).kind for port in range(3)], ["body", "axis", "space"])
        # A disc drawn seven millimetres off, from 0.9 mm up.
        half = rectangle(doc, (7, 11), (0.9, 2))
        disc = doc.insert(Node.revolve(half, Pose2Def.moved("y", (7 * mm, 0 * mm)), Formula.angle_in(math.tau, rad)))
        onto = [
            Mate(doc.output(disc, 1), doc.output(rod, 1), sense=MateSense.Same),
            MateValue(Coord.slide(), Formula.zero("length")),
            MateValue(Coord.spin(), Formula.zero("angle")),
        ]
        cutter = doc.insert(Node.place(doc.output(disc, 0), doc.space(rod), onto))
        cut = doc.insert(Node.subtract(doc.output(rod, 0), cutter))
        self.assertHolds(doc, cut, 0.9 * m6_climb())
        with self.assertRaises(EditError) as refused:
            doc.insert(Node.subtract(rod, cutter))
        self.assertEqual(refused.exception.variant, "ambiguous_output")

    def test_a_sweep_along_a_path_has_no_axis(self):
        doc = Doc()
        wire = rectangle(doc, (-1, 1), (-1, 1))
        way = doc.insert(Node.path(start((0 * mm, 0 * mm)).line_to((9 * mm, 0 * mm)).end()))
        swept = doc.insert(Node.sweep(wire, SweepMotion.path(way, Formula.zero("angle"))))
        self.assertEqual([doc.output(swept, port).kind for port in range(2)], ["body", "space"])

    def test_a_twisted_bar(self):
        doc = Doc()
        section = rectangle(doc, (-4, 4), (-4, 4))
        stance = ScrewStance.across((1 * mm, 0.5 * mm))
        bar = doc.insert(Node.sweep(section, SweepMotion.screw(stance, 80 * mm, 0.25)))
        self.assertHolds(doc, bar, 64 * 20)
        doc.apply(DocEdit.set_param(bar, "across_x", 0 * mm))
        doc.apply(DocEdit.set_param(bar, "across_y", 0 * mm))
        self.assertHolds(doc, bar, 64 * 20)

    def test_a_round_wire(self):
        doc = Doc()
        wire = doc.insert(Node.profile([circle((5 * mm, 0 * mm), 0.5 * mm)]))
        body = doc.insert(Node.sweep(wire, SweepMotion.screw(ScrewStance.beside(UPRIGHT), 2 * mm, 0.25)))
        self.assertHolds(doc, body, math.pi / 4 * math.tau * 5 * 0.25)

    def test_the_climb_and_the_turns_are_edited_by_name(self):
        doc = Doc()
        body = spring(doc)
        doc.apply(DocEdit.set_param(body, "turns", 2))
        self.assertHolds(doc, body, 2 * math.tau * 5)
        doc.apply(DocEdit.set_param(body, "turns", 0.5))
        doc.apply(DocEdit.set_param(body, "climb", -3 * mm))
        self.assertHolds(doc, body, 0.5 * math.tau * 5)
        self.assertHolds(load(doc.save()), body, 0.5 * math.tau * 5)

    def test_a_rod_written_by_its_length_keeps_it(self):
        doc = Doc()
        thread = doc.insert(Node.path(m6()))
        around = ScrewStance.around(UPRIGHT)
        rod = doc.insert(Node.sweep(thread, SweepMotion.screw(around, 1 * mm, length=1.5 * mm)))
        self.assertHolds(doc, rod, 1.5 * m6_climb())
        self.assertIsNone(doc.slot(rod, "turns"))
        doc.apply(DocEdit.set_param(rod, "length", 1.25 * mm))
        self.assertHolds(load(doc.save()), rod, 1.25 * m6_climb())
        # A steeper spring of the same length makes fewer turns.
        doc = Doc()
        wire = rectangle(doc, (4.5, 5.5), (-0.5, 0.5))
        body = doc.insert(Node.sweep(wire, SweepMotion.screw(ScrewStance.beside(UPRIGHT), -2 * mm, length=3 * mm)))
        self.assertHolds(doc, body, 1.5 * math.tau * 5)
        doc.apply(DocEdit.set_param(body, "climb", 4 * mm))
        self.assertHolds(doc, body, 0.75 * math.tau * 5)
        for length in (0 * mm, -3 * mm):
            doc.apply(DocEdit.set_param(body, "length", length))
            self.assertEqual(self.refusal(doc, body).inner_kind, "no_length")

    def test_a_screw_goes_so_many_turns_or_so_far(self):
        for far in ({}, {"turns": 2, "length": 3 * mm}):
            with self.assertRaisesRegex(TypeError, "one of turns and length"):
                SweepMotion.screw(ScrewStance.beside(UPRIGHT), 2 * mm, **far)

    def test_each_refusal_is_told_apart(self):
        for slot, value, kind in (
            ("climb", 0 * mm, "no_climb"),
            ("turns", 0, "no_rise"),
            ("turns", -3, "no_rise"),
            ("climb", 1 * mm, "turns_meet"),
            ("axis_slide_x", 5 * mm, "meets_axis"),
        ):
            with self.subTest(slot=slot, kind=kind):
                doc = Doc()
                body = spring(doc)
                doc.apply(DocEdit.set_param(body, slot, value))
                err = self.refusal(doc, body)
                self.assertEqual((err.kind, err.inner_kind), ("screw_sweep", kind))

        doc = Doc()
        thread = doc.insert(Node.path(m6()))
        rod = doc.insert(Node.sweep(thread, SweepMotion.screw(ScrewStance.around(UPRIGHT), 1.1 * mm, 1)))
        self.assertEqual(self.refusal(doc, rod).inner_kind, "outline_open")

    def test_a_section_of_the_other_kind_is_refused_at_the_insert(self):
        doc = Doc()
        thread = doc.insert(Node.path(m6()))
        wire = rectangle(doc, (4.5, 5.5), (-0.5, 0.5))
        for section, stance in (
            (thread, ScrewStance.beside(UPRIGHT)),
            (thread, ScrewStance.across((0 * mm, 0 * mm))),
            (wire, ScrewStance.around(UPRIGHT)),
        ):
            with self.assertRaises(EditError) as refused:
                doc.insert(Node.sweep(section, SweepMotion.screw(stance, 1 * mm, 1)))
            self.assertEqual(refused.exception.variant, "slot_var_kind")

    def test_climb_is_a_length_and_turns_a_number(self):
        for climb, turns in ((2.0, 1.0), (2 * mm, 1 * mm)):
            doc = Doc()
            wire = rectangle(doc, (4.5, 5.5), (-0.5, 0.5))
            with self.assertRaises((TypeError, EditError)):
                doc.insert(Node.sweep(wire, SweepMotion.screw(ScrewStance.beside(UPRIGHT), climb, turns)))

    def test_a_whole_number_of_turns_is_that_number_or_is_refused(self):
        doc = Doc()
        body = spring(doc)
        for held in (2**53, -(2**63), 2**64):
            doc.apply(DocEdit.set_param(body, "turns", held))
            self.assertEqual(doc.vars[doc.slot(body, "turns")], FreeVar.scalar(float(held)))
        for lost in (2**53 + 1, 2**63 - 1, 2**64 + 1, 10**400):
            with self.subTest(lost=lost if lost < 10**30 else "10**400"):
                with self.assertRaises(LiteralError) as refused:
                    doc.apply(DocEdit.set_param(body, "turns", lost))
                self.assertEqual(refused.exception.kind, "constant_out_of_range")
                self.assertIn(f"{lost} is too large to hold exactly", str(refused.exception))

    def test_a_truth_value_is_no_number_of_turns(self):
        doc = Doc()
        body = spring(doc)
        with self.assertRaises(EditError):
            doc.apply(DocEdit.set_param(body, "turns", True))

    def test_a_side_of_the_wire_is_no_axis_of_its_screw(self):
        doc = Doc()
        wire = rectangle(doc, (4.5, 5.5), (-0.5, 0.5))
        side = doc.pieces(wire)[0][1]
        stance = ScrewStance.beside(Pose2Def.along(side))
        with self.assertRaises(EditError) as refused:
            doc.insert(Node.sweep(wire, SweepMotion.screw(stance, 2 * mm, 1)))
        self.assertEqual(refused.exception.inner_variant, "own_piece")
        self.assertIn("the profile's own x or y axis, moved clear of it", str(refused.exception))


if __name__ == "__main__":
    unittest.main()
