"""An extrude that leans, written in Python.

`Node.extrude`'s `slide` is how far the far end stands sideways of the
profile along the profile's x and y; left out, the extrude is straight.
Each row reads its closed form off the body: the corners are the
profile's and its slid copy's, and the volume is the area times the
depth's size whatever the slide.
"""

import math
import unittest

from pncad import (
    Doc,
    DocEdit,
    EditError,
    EvaluationError,
    FreeValue,
    FreeVar,
    Node,
    VarName,
    circle,
    deg,
    evaluate,
    load,
    m,
)
from measuring import pinned

FOOT = [(0.0, 0.0), (3.0, 0.0), (1.0, 2.0)]


class LeaningExtrude(unittest.TestCase):
    def foot(self, doc):
        return doc.insert(Node.polygon([(x * m, y * m) for x, y in FOOT]))

    def stands(self, doc, node, by):
        ev = evaluate(doc)
        corners = [
            tuple(c.meters for c in ev.vertex_position(node, v))
            for v in ev.all_vertices(node)
        ]
        due = [(x, y, 0.0) for x, y in FOOT]
        due += [(x + by[0], y + by[1], by[2]) for x, y in FOOT]
        for corner in corners:
            held = [d for d in due if math.dist(corner, d) < 1e-12]
            self.assertEqual(len(held), 1, f"{corner} of {due}")
            due.remove(held[0])
        self.assertEqual(due, [])
        self.assertAlmostEqual(
            pinned(ev.value(node).body()).volume, 3.0 * abs(by[2]), delta=1e-12
        )

    def test_the_far_end_stands_where_the_slide_says(self):
        for by in [(0.5, -0.25, 1.5), (0.5, -0.25, -1.5)]:
            doc = Doc()
            slide = (by[0] * m, by[1] * m)
            node = doc.insert(Node.extrude(self.foot(doc), by[2] * m, slide=slide))
            self.stands(doc, node, by)

    def test_a_slide_left_out_is_written_later(self):
        for word, by in [("slide_x", (0.75, 0.0, 1.0)), ("slide_y", (0.0, 0.75, 1.0))]:
            doc = Doc()
            node = doc.insert(Node.extrude(self.foot(doc), 1.0 * m))
            self.stands(doc, node, (0.0, 0.0, 1.0))
            doc.apply(DocEdit.set_param(node, word, 0.75 * m))
            self.stands(doc, node, by)
            with self.assertRaises(EditError):
                doc.apply(DocEdit.set_param(node, word, 5 * deg))

    def test_a_lean_by_an_angle_follows_its_variables(self):
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("depth"), FreeVar.length(1.5 * m)))
        doc.apply(DocEdit.declare_var(VarName("lean"), FreeVar.angle(20 * deg)))
        depth = doc.parse_formula("depth")
        across = doc.parse_formula("depth * tan(lean)")
        node = doc.insert(Node.extrude(self.foot(doc), depth, slide=(across, 0 * m)))
        self.stands(doc, node, (1.5 * math.tan(math.radians(20)), 0.0, 1.5))
        doc.apply(DocEdit.set_var_value(VarName("depth"), FreeValue.length(2.0 * m)))
        loaded = load(doc.save())
        self.stands(loaded, node, (2.0 * math.tan(math.radians(20)), 0.0, 2.0))

    def test_a_leaning_disc_builds_and_one_too_flat_names_its_slide(self):
        doc = Doc()
        disc = doc.insert(Node.profile(circle((0 * m, 0 * m), 1 * m)))
        node = doc.insert(Node.extrude(disc, 1 * m, slide=(0.5 * m, 0 * m)))
        evaluate(doc).value(node)
        flat = doc.insert(Node.extrude(disc, 1e-6 * m, slide=(100 * m, 0 * m)))
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(flat)
        self.assertIn("slide the far end less or extrude deeper", str(caught.exception))


if __name__ == "__main__":
    unittest.main()
