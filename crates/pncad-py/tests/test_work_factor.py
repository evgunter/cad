"""`evaluate(work_factor=)` and `EvaluationError.capped`: a node that ran
out of allowed work says so on one attribute, and a script that reads
nothing else raises the factor and asks again. The Python side of
`crates/editor-core/tests/a_capped_node_is_asked_again.rs`, whose
document this is: a shelled loft between a square and the same square
turned by 0.8, its walls saddles whose offset has to be fitted. A wall's
fit gets to 6.2e-9 m within the sample cap and to 2.5e-9 m within twice
it, against the default tolerance of 1e-9 m, still falling.

And `AtRestEvidence.capped`, the same attribute for a node that a part
refuses beside its product, and `Evaluation.needed_work_factor`: what the answers needed. Its document is
that of `crates/editor-core/tests/an_evaluation_reports_the_factor_it_needed.rs`,
a block cut out of a loft whose `x` wall bows, shelled, which needs 2.
"""

import math
import shutil
import tempfile
import unittest
from pathlib import Path

import pncad
from pncad import (
    CheckId,
    Doc,
    DocRef,
    EvaluationError,
    Formula,
    Frame,
    LoftMatch,
    Node,
    start,
    ReachedCap,
    Start,
    StationMove,
    Workspace,
    evaluate,
    m,
    run_checks,
)
from placing import against


def polygon(corners):
    at = [(x * m, y * m) for x, y in corners]
    path = start(at[0])
    for corner in at[1:]:
        path = path.line_to(corner)
    return path.line_to(Start)


def square(half, turn=0.0):
    c, s = math.cos(turn), math.sin(turn)
    corners = [(-half, -half), (half, -half), (half, half), (-half, half)]
    return polygon([(c * x - s * y, s * x + c * y) for x, y in corners])


def rectangle(left, right, half):
    return polygon([(left, -half), (right, -half), (right, half), (left, half)])


def lofted(half, turn):
    """The loft of a square to itself turned, `half` high."""
    doc = Doc()
    first = doc.insert(Node.profile(square(half)))
    second = doc.insert(Node.profile(square(half, turn)))
    up = [StationMove.slide("z", Formula.length_in(half, m))]
    return doc, doc.insert(Node.loft(first, [(second, up)], LoftMatch.in_order(), Formula.count(1)))


def shelled(half, turn, thickness):
    """That loft, shelled."""
    doc, loft = lofted(half, turn)
    return doc, doc.insert(Node.shell(loft, Formula.length_in(thickness, m), None))


def bowed():
    """The bowed block's shell, which needs 2, and a box's, which needs 1."""
    doc = Doc()
    first, middle, last = (
        doc.insert(Node.profile(rectangle(-0.5, right, 0.5))) for right in (0.5, 0.55, 0.5)
    )

    def up(height):
        return [StationMove.slide("z", Formula.length_in(height, m))]

    sections = [(middle, up(0.25)), (last, up(0.5))]
    loft = doc.insert(Node.loft(first, sections, LoftMatch.in_order(), Formula.count(2)))
    cutter, block = (
        doc.insert(
            Node.extrude(
                doc.insert(Node.profile(rectangle(0.25, 1.0, half))), Formula.length_in(0.2, m)
            )
        )
        for half in (0.1, 0.15)
    )
    cutter = against(doc, loft, cutter, Frame.translation((0 * m, 0 * m, 0.15 * m)))
    solid = doc.insert(Node.intersect([loft, cutter]))
    shells = [doc.insert(Node.shell(at, Formula.length_in(0.025, m), None)) for at in (solid, block)]
    return doc, *shells


def ask(doc, node, most):
    """What a script does: ask again with twice the factor for as long as
    the refusal says that a cap was reached, up to `most`. The refusals
    it met."""
    run, factor, met = None, 1, []
    while True:
        run = evaluate(doc, prior=run, work_factor=factor)
        try:
            run.value(node)
            return met
        except EvaluationError as refused:
            met.append(refused)
            if refused.capped is None or factor >= most:
                return met
        factor *= 2


class TestWorkFactor(unittest.TestCase):
    def test_a_script_retries_on_capped_alone(self):
        # Broken by a `work_factor=` that does not reach the shell (the
        # second refusal is at a factor of 1), or a refusal that loses
        # its cap (there is no second).
        doc, shell = shelled(0.5, 0.8, 0.025)
        met = ask(doc, shell, most=2)
        caps = [refused.capped for refused in met]
        self.assertEqual(len(caps), 2)
        for cap, factor in zip(caps, [1, 2], strict=True):
            self.assertIsInstance(cap, ReachedCap)
            self.assertEqual(
                (cap.cap, cap.unit, cap.allowed, cap.work_factor),
                ("offset_fit_sample_cap", "samples", 2304 * factor, factor),
            )
            self.assertTrue(0 < cap.spent <= cap.allowed)
        self.assertGreater(caps[1].spent, caps[0].spent)
        self.assertIn(
            "Recourse: allow more work, with a work factor above 1",
            str(met[0]),
        )

    def test_a_family_says_that_its_members_cap_was_reached(self):
        # Broken by a `capped` that reads the family's own refusal alone:
        # the script gives up at 1.
        doc, loft = lofted(0.5, 0.8)
        shell = doc.each(
            1,
            lambda k: doc.insert(
                Node.shell(loft, doc.parse_formula("scalar(k + 1) * 0.025 m"), None)
            ),
        )
        met = ask(doc, shell, most=2)
        self.assertEqual([refused.kind for refused in met], ["member_refused"] * 2)
        self.assertEqual([refused.capped.work_factor for refused in met], [1, 2])
        self.assertIn(
            "Recourse: allow more work, with a work factor above 2",
            str(met[1]),
        )

    def test_a_refusal_that_more_work_cannot_answer_is_not_asked_again(self):
        # Broken by a `capped` that is set wherever a shell refuses.
        doc = Doc()
        box = doc.insert(
            Node.extrude(doc.insert(Node.profile(square(0.5))), Formula.length_in(1.0, m))
        )
        shell = doc.insert(Node.shell(box, Formula.length_in(2.0, m), None))
        (refused,) = ask(doc, shell, most=64)
        self.assertIsNone(refused.capped)

    def test_a_run_says_what_factor_its_answers_needed(self):
        # Broken by a getter that reads the run's own factor (3), that
        # answers for the whole where a node is named, or that has no
        # answer for a run that stopped.
        doc, needs_2, needs_1 = bowed()
        run = evaluate(doc, work_factor=3)
        self.assertEqual(run.needed_work_factor(), 2)
        self.assertEqual(run.needed_work_factor(needs_2), 2)
        self.assertEqual(run.needed_work_factor(needs_1), 1)
        # A run that stops reports for the nodes that settled.
        profile = doc.insert(Node.profile(square(0.5)))
        doc.each(
            2,
            lambda k: doc.insert(Node.extrude(profile, doc.parse_formula("scalar(k + 1) * 1 m"))),
        )
        stopped = evaluate(doc, prior=run, member_budget=1)
        self.assertIsNotNone(stopped.exhausted)
        self.assertEqual(stopped.needed_work_factor(), 2)
        # A refused node has no need, and adds none to the whole.
        run = evaluate(doc)
        self.assertEqual(run.needed_work_factor(), 1)
        with self.assertRaises(EvaluationError) as refused:
            run.needed_work_factor(needs_2)
        self.assertEqual(refused.exception.node, needs_2)
        self.assertEqual(refused.exception.capped.work_factor, 1)

    def test_a_host_reads_the_cap_that_a_part_reached(self):
        # Broken by a `capped` that is `None` on `cap_reached`, or that the
        # carrying evidence answers as its own.
        part, needs_2, needs_1 = bowed()
        part.set_product(part.place(needs_1, part.world))
        directory = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, directory, ignore_errors=True)
        store = Workspace(str(directory))
        store.create(part, missing="refuse")
        doc = Doc("host-of-a-capped-part")
        ref = DocRef(part.id, pncad.content_pin(part))
        doc.set_product(doc.insert(Node.instantiate_part(ref, doc.world)))

        def at_rest(factor):
            report = run_checks(doc, evaluate(doc, resolver=store, work_factor=factor))
            return [f.evidence.at_rest for f in report.findings if f.check == CheckId.AtRest]

        (evidence,) = at_rest(1)
        self.assertEqual((evidence.variant, evidence.capped), ("carried", None))
        finding = evidence.carried.finding
        self.assertEqual(finding.variant, "cap_reached")
        self.assertIsNone(finding.carried)
        with self.assertRaises(EvaluationError) as refused:
            evaluate(part).value(needs_2)
        self.assertIsInstance(finding.capped, ReachedCap)
        self.assertEqual(finding.capped, refused.exception.capped)
        self.assertEqual(at_rest(finding.capped.work_factor * 2), [])

    def test_a_factor_is_a_whole_number_of_at_least_one(self):
        for error, given in [
            (ValueError, 0),
            (ValueError, -1),
            (ValueError, 2**32),
            (ValueError, 2**70),
            (TypeError, 1.5),
            (TypeError, "2"),
            (TypeError, True),
            (TypeError, False),
        ]:
            with self.subTest(given=given), self.assertRaises(error) as refused:
                evaluate(Doc(), work_factor=given)
            self.assertEqual(
                str(refused.exception),
                f"work_factor must be a whole number from 1 to 4294967295, not {given!r}",
            )
        evaluate(Doc(), work_factor=None)
        evaluate(Doc(), work_factor=2**32 - 1)


if __name__ == "__main__":
    unittest.main()
