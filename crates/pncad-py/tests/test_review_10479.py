"""Review of PR 10479: a run that ran out of budget, read from Python."""

import unittest

from pncad import Doc, DocEdit, EvaluationError, Formula, VarName, evaluate, m, solve_document

from test_pattern import row_of
from test_resolve import unit_cube


class TestAStoppedRun(unittest.TestCase):
    def setUp(self):
        self.doc = Doc()
        self.cube = unit_cube(self.doc)
        self.gone = unit_cube(self.doc, at=(20.0, 0.0))
        whole = evaluate(self.doc)
        self.face = whole.all_faces(self.cube)[0]
        self.lost = whole.all_faces(self.gone)[0]
        self.row = row_of(self.doc, self.cube, 3)

    def test_a_name_on_a_settled_node_resolves(self):
        """The run settled the cube, `value` hands it out, and its faces
        are there to be found."""
        ev = evaluate(self.doc, member_budget=0)
        self.assertTrue(ev.exhausted)
        ev.value(self.cube)
        self.assertEqual(ev.resolve(self.cube, self.face).status, "resolved")

    def test_a_name_whose_node_is_deleted_says_so(self):
        self.doc.apply(DocEdit.delete_node(self.gone))
        whole = evaluate(self.doc).resolve(self.cube, self.lost)
        self.assertEqual(whole.variant, "node_gone")
        ev = evaluate(self.doc, member_budget=0)
        self.assertTrue(ev.exhausted)
        self.assertEqual(ev.resolve(self.cube, self.lost).variant, "node_gone")

    def test_solve_document_never_raises(self):
        """What its stub says, of a document past the default budget."""
        self.doc.linear_pattern(
            70_000,
            self.cube,
            self.doc.space(self.cube),
            [("x", Formula.length_in(3.0, m))],
            name=VarName("many"),
        )
        try:
            solve_document(self.doc)
        except EvaluationError as stopped:
            self.fail(f"raised {stopped.reason}: {stopped}")


if __name__ == "__main__":
    unittest.main()
