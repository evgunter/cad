"""Review of PR 10479: a run that ran out of budget, read from Python."""

import unittest

from pncad import (
    CancelToken,
    ChecksError,
    Doc,
    DocEdit,
    EntityKind,
    EvaluationError,
    Formula,
    NamePat,
    Node,
    Placed,
    Selector,
    VarName,
    evaluate,
    m,
    product,
    product_named,
    solve_document,
    subject_body,
)

from test_cancellation import slab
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

    def test_a_name_the_run_owes_is_indeterminate_at_its_own_node(self):
        """What was asked about is what is named, though another node is
        the first that the run owes."""
        copy = self.doc.insert(
            Node.place(self.cube, self.doc.world, Placed.unmated([]).bundle())
        )
        name = evaluate(self.doc).all_faces(copy)[0]
        self.doc.apply(DocEdit.set_label(copy, "asked about"))
        ev = evaluate(self.doc, member_budget=0)
        found = ev.resolve(copy, name)
        self.assertEqual(
            (found.status, found.variant), ("indeterminate", "target_not_evaluated")
        )
        self.assertIn("asked about", found.detail)

    def test_a_settled_node_answers_as_in_a_whole_run(self):
        """Every door that reads one node: what it says of the cube does
        not turn on the row after it."""
        whole = evaluate(self.doc)
        ev = evaluate(self.doc, member_budget=0)
        self.assertTrue(ev.exhausted)
        edge = whole.all_edges(self.cube)[0]
        corner = whole.all_vertices(self.cube)[0]
        for door, *args in [
            ("all_faces",),
            ("all_edges",),
            ("all_vertices",),
            ("all_bodies",),
            ("select", Selector.of(NamePat.of_kind(EntityKind.Face))),
            ("select_where", Selector.of(NamePat.of_kind(EntityKind.Face)), []),
            ("denotation", self.face),
            ("face_frame", self.face),
            ("edge_frame", edge),
            ("vertex_position", corner),
            ("face_carrier_kind", self.face),
            ("coincidences",),
            ("unfinished",),
            ("step_string",),
        ]:
            with self.subTest(door):
                was = getattr(whole, door)(self.cube, *args)
                now = getattr(ev, door)(self.cube, *args)
                self.assertEqual(repr(now), repr(was))

    def test_an_owed_node_raises_by_its_own_name(self):
        """No empty list for a node that has not run, and not the first
        node owed for the one that was asked about."""
        second = row_of(self.doc, self.gone, 3, name="j")
        ev = evaluate(self.doc, member_budget=0)
        for door, *args in [
            ("all_faces",),
            ("all_edges",),
            ("all_vertices",),
            ("all_bodies",),
            ("select", Selector.of(NamePat.of_kind(EntityKind.Face))),
            ("denotation", self.face),
            ("face_frame", self.face),
            ("face_carrier_kind", self.face),
            ("coincidences",),
            ("unfinished",),
            ("step_string",),
        ]:
            with self.subTest(door):
                with self.assertRaises(EvaluationError) as raised:
                    getattr(ev, door)(second, *args)
                self.assertEqual(raised.exception.reason, "node_not_evaluated")
                self.assertEqual(raised.exception.node, second)

    def test_a_canceled_token_stops_the_replay_and_nothing_that_settled(self):
        """`coincidences` asks a replay of its own, which the token stops
        in the checks' words. What the run settled is still handed out,
        and what it owes is still owed."""
        self.doc = Doc()
        side = (0 * m, 1 * m)
        lower = slab(self.doc, side, side, side)
        upper = slab(self.doc, side, side, (1 * m, 2 * m), on=lower)
        fused = self.doc.insert(Node.union([lower, upper]))
        row = row_of(self.doc, fused, 3)
        whole = evaluate(self.doc)
        token = CancelToken()
        ev = evaluate(self.doc, cancel=token, member_budget=0)
        self.assertTrue(ev.exhausted)

        def rows(run):
            return [repr(row) for row in run.coincidences(fused)]

        self.assertTrue(rows(ev), "the shared wall is recorded")
        self.assertEqual(rows(ev), rows(whole))
        token.cancel()
        with self.assertRaises(ChecksError) as raised:
            ev.coincidences(fused)
        self.assertEqual(raised.exception.variant, "canceled")
        self.assertEqual(ev.all_faces(fused), whole.all_faces(fused))
        ev.value(fused)
        with self.assertRaises(EvaluationError) as raised:
            ev.all_faces(row)
        self.assertEqual(raised.exception.reason, "node_not_evaluated")
        self.assertEqual(raised.exception.node, row)

    def test_solve_document_answers_every_placement_the_run_settled(self):
        """`solve_document` never raises; a placement past where its run
        ran out does when it is asked for, and a larger budget reaches
        it."""
        first = self.doc.insert(
            Node.place(self.cube, self.doc.world, Placed.unmated([]).bundle())
        )
        many = self.doc.linear_pattern(
            70_000,
            self.cube,
            self.doc.space(self.cube),
            [("x", Formula.length_in(3.0, m))],
            name=VarName("many"),
        )
        solved = solve_document(self.doc)
        self.assertIsNotNone(solved.pose(first))
        self.assertIsNone(solved.fault(first))
        self.assertIsNotNone(solved.placement(self.doc, first))
        for ask in (
            solved.pose,
            solved.fault,
            lambda node: solved.placement(self.doc, node),
        ):
            with self.assertRaises(EvaluationError) as raised:
                ask(many)
            self.assertEqual(raised.exception.reason, "node_not_evaluated")
            self.assertEqual(raised.exception.node, many)

    def test_the_product_that_settled_is_handed_out(self):
        """`product` reads the slot's one node. Red if a row that the
        product does not read keeps it back."""
        self.doc = Doc()
        cube = unit_cube(self.doc)
        part = self.doc.insert(
            Node.place(cube, self.doc.world, Placed.unmated([]).bundle())
        )
        self.doc.set_product(part)
        row_of(self.doc, cube, 3)
        ev = evaluate(self.doc, member_budget=0)
        self.assertTrue(ev.exhausted and ev.succeeded(part))
        whole = evaluate(self.doc)
        names = product_named(self.doc, whole)[1]
        self.assertEqual(product_named(self.doc, ev)[1], names)
        for body in (
            lambda run: product(self.doc, run),
            lambda run: subject_body(run, self.doc.output(part)),
        ):
            self.assertEqual(
                body(ev).tessellate(0.1 * m).positions,
                body(whole).tessellate(0.1 * m).positions,
            )

    def test_the_product_that_is_owed_raises_by_its_own_name(self):
        """Not the first node owed, which the slot does not read."""
        fused = self.doc.insert(Node.union(self.row))
        late = self.doc.insert(
            Node.place(fused, self.doc.world, Placed.unmated([]).bundle())
        )
        self.doc.set_product(late)
        evaluate(self.doc).value(late)
        ev = evaluate(self.doc, member_budget=0)
        for ask in (
            lambda: product(self.doc, ev),
            lambda: product_named(self.doc, ev),
            lambda: subject_body(ev, self.doc.output(late)),
        ):
            with self.assertRaises(EvaluationError) as raised:
                ask()
            self.assertEqual(raised.exception.reason, "node_not_evaluated")
            self.assertEqual(raised.exception.node, late)

    def test_solve_document_takes_the_budget_its_refusal_names(self):
        few = solve_document(self.doc, member_budget=0)
        with self.assertRaises(EvaluationError):
            few.fault(self.row)
        self.assertIsNone(solve_document(self.doc, member_budget=10).fault(self.row))


if __name__ == "__main__":
    unittest.main()
