"""`Pose2Def`: the line a revolve turns its profile about, a line of the
profile (DESIGN `[variables.poses]`).

Each row writes one of the two forms, a line along a straight piece or an
axis moved, and holds what reads back, through a save as well; that the
line follows its piece and is never pointed at another; and the word each
door refuses in.
"""

import math
import unittest

from pncad import (
    Bulge,
    Doc,
    DocEdit,
    EditError,
    EvaluationError,
    Formula,
    Node,
    Open,
    PersistError,
    Pose2Def,
    Start,
    SurfaceKind,
    deg,
    evaluate,
    load,
    m,
)

from measuring import pinned

TURN = Formula.angle_in(360, deg)


def half_disc(at, to):
    """The half disc on the segment `at`..`to`, and its steps in order:
    the straight side is the second, the arc the third."""
    opened = Open.at((at[0] * m, at[1] * m))
    side = opened.line_to((to[0] * m, to[1] * m))
    closed = side.arc_to(Bulge(Start, 1.0))
    return closed, [opened.step, side.step, closed.step]


def ball():
    """A half disc of radius 0.25 turned about its own leaning side:
    `(doc, profile, steps, revolve)`."""
    doc = Doc()
    outline, steps = half_disc((0.1, 0.2), (0.4, 0.6))
    profile = doc.insert(Node.profile(outline))
    side = doc.piece(profile, 0, steps[1].leg)
    turned = doc.insert(Node.revolve(profile, Pose2Def.along(side), TURN))
    return doc, profile, steps, turned


def volume(doc, node):
    return pinned(evaluate(doc).value(node).body()).volume


class TestALineAlongAPiece(unittest.TestCase):
    def test_a_half_disc_about_its_straight_side_is_a_ball(self):
        doc, _, _, turned = ball()
        ev = evaluate(doc)
        self.assertEqual(
            {ev.face_carrier_kind(turned, f) for f in ev.all_faces(turned)},
            {SurfaceKind.Sphere},
        )
        self.assertAlmostEqual(volume(doc, turned), 4 / 3 * math.pi * 0.25**3, places=9)

    def test_it_reads_back_as_written_and_through_a_save(self):
        doc, profile, steps, turned = ball()
        side = doc.piece(profile, 0, steps[1].leg)
        for held in (doc, load(doc.save())):
            line = held.axis_line(turned)
            self.assertEqual(line, Pose2Def.along(side))
            self.assertEqual(line.kind, "along")
            self.assertEqual(line.piece, side)
            self.assertIsNone(line.axis)
            self.assertIsNone(line.slides)
            self.assertIsNone(line.spin)
        self.assertIsNone(doc.axis_line(profile), "a profile turns about nothing")

    def test_it_follows_the_piece_through_an_edit(self):
        doc, profile, _, turned = ball()
        moved, new = half_disc((1.0, 2.0), (1.6, 2.8))
        keep = dict(zip(new, doc.step_ids(profile)[0], strict=True))
        doc.apply(DocEdit.set_program(profile, moved, [keep]))
        self.assertAlmostEqual(volume(doc, turned), 4 / 3 * math.pi * 0.5**3, places=9)

    def test_a_dropped_piece_is_reported_and_refuses(self):
        doc, profile, _, turned = ball()
        same, new = half_disc((0.1, 0.2), (0.4, 0.6))
        keep = dict(zip(new, doc.step_ids(profile)[0], strict=True))
        del keep[new[1]]
        doc.apply(DocEdit.set_program(profile, same, [keep]))
        stranded = [r.node for r in doc.last_maintenance if r.variant == "stranded_axis"]
        self.assertEqual(stranded, [turned])
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(turned)
        self.assertEqual(caught.exception.kind, "axis_piece")

    def test_an_arc_and_another_profiles_piece_refuse_at_the_edit(self):
        doc, profile, steps, turned = ball()
        other_outline, other_steps = half_disc((0.1, 0.2), (0.4, 0.6))
        other = doc.insert(Node.profile(other_outline))
        for piece, why in (
            (doc.piece(profile, 0, steps[2].leg), "arc"),
            (doc.piece(other, 0, other_steps[1].leg), "other_coordinates"),
        ):
            with self.subTest(piece=str(piece)):
                with self.assertRaises(EditError) as caught:
                    doc.apply(DocEdit.set_param(turned, "axis_line", Pose2Def.along(piece)))
                self.assertEqual(caught.exception.variant, "axis_line")
                self.assertEqual(caught.exception.inner_variant, why)


class TestAMovedAxis(unittest.TestCase):
    def ring(self, axis):
        doc = Doc()
        square = doc.insert(
            Node.polygon(
                [
                    (Formula.length_in(x, m), Formula.length_in(y, m))
                    for x, y in ((2, 0), (3, 0), (3, 1), (2, 1))
                ]
            )
        )
        return doc, doc.insert(Node.revolve(square, axis, TURN))

    def test_it_reads_back_as_written_and_through_a_save(self):
        slide = Formula.length_in(1, m)
        doc, turned = self.ring(Pose2Def.moved("y", (slide, Formula.length_in(0, m))))
        for held in (doc, load(doc.save())):
            line = held.axis_line(turned)
            self.assertEqual((line.kind, line.axis, line.piece), ("moved", "y", None))
            self.assertEqual(len(line.slides), 2)
            self.assertIsNotNone(line.spin)
            self.assertAlmostEqual(volume(held, turned), 3 * math.pi, places=8)

    def test_its_numbers_are_the_revolves_slots(self):
        doc, turned = self.ring(Pose2Def.moved("y"))
        self.assertAlmostEqual(volume(doc, turned), 5 * math.pi, places=8)
        doc.apply(DocEdit.set_param(turned, "axis_slide_x", Formula.length_in(1, m)))
        self.assertAlmostEqual(volume(doc, turned), 3 * math.pi, places=8)

    def test_an_x_axis_spun_a_quarter_turn_is_the_y_axis(self):
        doc, turned = self.ring(
            Pose2Def.moved("x", spin=Formula.angle_in(90, deg))
        )
        self.assertAlmostEqual(volume(doc, turned), 5 * math.pi, places=8)

    def test_an_axis_across_the_profile_refuses_at_evaluation(self):
        doc, turned = self.ring(
            Pose2Def.moved("y", (Formula.length_in(2.5, m), Formula.length_in(0, m)))
        )
        with self.assertRaises(EvaluationError):
            evaluate(doc).value(turned)

    def test_an_unknown_axis_is_no_axis(self):
        with self.assertRaises(ValueError):
            Pose2Def.moved("z")


class TestAnOlderFile(unittest.TestCase):
    def test_a_revolve_written_as_a_point_and_a_heading_refuses_naming_it(self):
        """Nothing is migrated at load: the refusal names the field it
        could not place."""
        doc, _, _, _ = ball()
        text = doc.save()
        self.assertIn('"axis"', text)
        older = text.replace('"axis"', '"axis_through"', 1)
        with self.assertRaises(PersistError) as caught:
            load(older)
        self.assertIn("axis_through", str(caught.exception))


if __name__ == "__main__":
    unittest.main()
