"""Each slide word writes and reads its own axis.

`slide_x` and `slide_y` name an extrude's two slides in `set_param` and
in `Doc.slot`; swapped, a body leans along the other axis.
"""

import unittest

from pncad import Doc, DocEdit, EditError, Node, deg, evaluate, m


class SlideWords(unittest.TestCase):
    def reach(self, doc, node):
        """How far the body reaches along x and along y."""
        ev = evaluate(doc)
        corners = [ev.vertex_position(node, v) for v in ev.all_vertices(node)]
        return tuple(max(c[k].meters for c in corners) for k in (0, 1))

    def test_each_word_slides_its_own_axis(self):
        for word, reach in [("slide_x", (1.5, 1.0)), ("slide_y", (1.0, 1.5))]:
            doc = Doc()
            foot = doc.insert(
                Node.polygon([(0 * m, 0 * m), (1 * m, 0 * m), (1 * m, 1 * m), (0 * m, 1 * m)])
            )
            node = doc.insert(Node.extrude(foot, 2 * m))
            doc.apply(DocEdit.set_param(node, word, 0.5 * m))
            self.assertEqual(self.reach(doc, node), reach, word)
            with self.assertRaises(EditError):
                doc.apply(DocEdit.set_param(node, word, 5 * deg))


if __name__ == "__main__":
    unittest.main()
