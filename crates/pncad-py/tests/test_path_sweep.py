"""A profile swept along a path, from Python: `Node.path` and
`Node.sweep`, and where their refusals cross.

The volumes are Pappus's, leg by leg: a line leg extrudes the section
by its length, and a turn revolves it about the turn's axis, so a
corner sweeps the section's area times its centroid's distance from the
corner times the turn.
"""

import math
import unittest

from pncad import (
    Doc,
    DocEdit,
    EditError,
    EvaluationError,
    Node,
    Open,
    PathPlace,
    Start,
    deg,
    evaluate,
    m,
)

from measuring import pinned


def square(doc, x, y):
    """The unit square `[x, x + 1] x [y, y + 1]`."""
    return doc.insert(
        Node.polygon([(a * m, b * m) for a, b in ((x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1))])
    )


def corner_path(first=2.0, second=2.0):
    """A line, a quarter-turn corner to the left, and a line."""
    return Open.at((0 * m, 0 * m)).angle(0 * deg).line(first * m).turn(90 * deg).line(second * m).end()


class TestPathSweep(unittest.TestCase):
    def test_a_corner_turns_a_section_outside_its_bend(self):
        """Heading `0` puts the path's left along the profile's +x, so a
        left corner bends toward +x and a section on the -x side is
        wholly outside the bend: the corner sweeps a quarter of the
        revolve about it."""
        doc = Doc()
        path = corner_path()
        self.assertEqual(path.leg_count, 2)
        body = doc.insert(Node.sweep(square(doc, -2.0, -0.5), doc.insert(Node.path(path)), 0 * deg))
        props = pinned(evaluate(doc).value(body).body())
        exact = 2.0 + 2.0 + 1.5 * math.pi / 2
        self.assertLessEqual(abs(props.volume - exact), props.volume_pad + 1e-9)

    def test_a_section_across_a_corner_refuses_at_the_corner(self):
        doc = Doc()
        body = doc.insert(Node.sweep(square(doc, -0.5, -0.5), doc.insert(Node.path(corner_path())), 0 * deg))
        with self.assertRaises(EvaluationError) as refused:
            evaluate(doc).value(body)
        err = refused.exception
        self.assertEqual((err.kind, err.inner_kind), ("path_sweep", "corner"))
        self.assertIsInstance(err.place, PathPlace)
        self.assertEqual((err.place.leg, err.place.corner_after), (None, 0))
        self.assertIn("fillet", str(err))

    def test_a_refusal_with_no_path_has_no_place(self):
        doc = Doc()
        body = doc.insert(Node.extrude(square(doc, 0.0, 0.0), 0 * m))
        with self.assertRaises(EvaluationError) as refused:
            evaluate(doc).value(body)
        self.assertIsNone(refused.exception.place)

    def test_a_paths_program_is_replaced_by_another_path_and_not_by_a_loop(self):
        doc = Doc()
        path = doc.insert(Node.path(corner_path()))
        body = doc.insert(Node.sweep(square(doc, -2.0, -0.5), path, 0 * deg))
        doc.apply(DocEdit.set_program(path, corner_path(second=3.0), [{}]))
        props = pinned(evaluate(doc).value(body).body())
        exact = 2.0 + 3.0 + 1.5 * math.pi / 2
        self.assertLessEqual(abs(props.volume - exact), props.volume_pad + 1e-9)

        closed = Open.at((0 * m, 0 * m)).line_to((1 * m, 0 * m)).line_to((1 * m, 1 * m)).line_to(Start)
        with self.assertRaises(EditError) as refused:
            doc.apply(DocEdit.set_program(path, closed, [{}]))
        self.assertEqual(
            (refused.exception.variant, refused.exception.inner_variant),
            ("profile_program_refused", "closes"),
        )


if __name__ == "__main__":
    unittest.main()
