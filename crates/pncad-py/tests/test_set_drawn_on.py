"""`DocEdit.set_drawn_on`: a live profile put on a datum's frame, every
reader moving with it, and taken off again; and what the door refuses."""

import unittest

from pncad import Doc, DocEdit, EditError, Formula, Node, evaluate, m


def square(doc):
    corners = [(0, 0), (1, 0), (1, 1), (0, 1)]
    return doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners]))


class SetDrawnOnTest(unittest.TestCase):
    def test_a_free_profile_is_put_on_a_datum_and_taken_off(self):
        doc = Doc()
        profile = square(doc)
        boss = doc.insert(Node.extrude(profile, Formula.length_in(1.0, m)))
        datum = doc.insert(Node.datum(doc.world))
        world = doc.space(doc.world)
        self.assertNotEqual(doc.space(boss), world, "a free profile's extrude is in its own coordinates")
        doc.apply(DocEdit.set_drawn_on(profile, doc.output(datum)))
        self.assertEqual(doc.space(boss), world, "on the datum, the extrude is in the datum's space")
        self.assertIsNotNone(evaluate(doc).value(boss).body(), "and builds there")
        doc.apply(DocEdit.set_drawn_on(profile, None))
        self.assertNotEqual(doc.space(boss), world, "free again")

    def test_a_node_that_is_no_profile_refuses(self):
        doc = Doc()
        boss = doc.insert(Node.extrude(square(doc), Formula.length_in(1.0, m)))
        with self.assertRaises(EditError) as caught:
            doc.apply(DocEdit.set_drawn_on(boss, None))
        self.assertEqual(caught.exception.variant, "set_drawn_on_non_profile")
        self.assertEqual(caught.exception.node, boss)

    def test_faces_traced_with_no_frame_raise(self):
        doc = Doc()
        profile = square(doc)
        with self.assertRaises(ValueError):
            DocEdit.set_drawn_on(profile, None, [profile])


if __name__ == "__main__":
    unittest.main()
