"""`Node.releases` and `Node.least_draft`: what a document claims of a
part that comes out of a mould, through the public Python doors only. The
Python mirror of
`crates/editor-core/tests/a_document_claims_release_and_least_draft.rs`.

A block pulled along its height releases, a notch across the pull holds it
fast by the notch's own width, and a wall drafted by `a` leans by `a`.
"""

import math
import unittest

from pncad import (
    Doc,
    DocEdit,
    EditError,
    EntityKind,
    EvaluationError,
    Formula,
    FreeValue,
    FreeVar,
    NamePat,
    Node,
    RoleRead,
    SegPat,
    SegTag,
    Selector,
    VarName,
    deg,
    evaluate,
    load,
    m,
    rad,
)
from placing import plane_on

FACES = NamePat.of_kind(EntityKind.Face)
UP = (0.0, 0.0, 1.0)


def prism(doc, corners, h):
    """The outline `corners` (metres) extruded `h` up its own z."""
    outline = doc.insert(
        Node.polygon([(Formula.length_in(a, m), Formula.length_in(b, m)) for a, b in corners])
    )
    return doc.insert(Node.extrude(outline, Formula.length_in(h, m)))


def block(doc):
    """`[0,4] x [0,3] x [0,2]`."""
    return prism(doc, [(0, 0), (4, 0), (4, 3), (0, 3)], 2)


def notched(doc):
    """The block with a notch in its side `x = 0`: a V with its mouth over
    `y` in `[1, 2]` and its fold at `(1, 1.5)`, so `1 - x` across at `x`."""
    return prism(doc, [(0, 0), (4, 0), (4, 3), (0, 3), (0, 2), (1, 1.5), (0, 1)], 2)


def pull(doc, body, along=UP):
    """The direction `along`, read off `body`'s own faces."""
    return RoleRead(plane_on(doc, body, (0.0, 0.0, 0.0), along), "normal")


def walls(doc, node):
    lateral = Selector.of(FACES.seg(SegPat.tag(SegTag.Lateral)))
    return evaluate(doc).select(node, lateral)


def verdict(doc, claim):
    return evaluate(doc).value(claim).assertion()


def metres(point):
    return tuple(c.meters for c in point)


class TestRelease(unittest.TestCase):
    def test_a_block_releases(self):
        doc = Doc()
        part = block(doc)
        v = verdict(doc, doc.insert(Node.releases(part, pull(doc, part))))
        self.assertEqual((v.status, v.holds), ("Holds", True))
        self.assertIsNone(v.undercut)
        self.assertIsNone(v.reason)

    def test_a_notch_across_the_pull_is_told_by_its_line(self):
        doc = Doc()
        part = notched(doc)
        self.assertTrue(verdict(doc, doc.insert(Node.releases(part, pull(doc, part)))).holds)
        across = pull(doc, part, (0.0, 1.0, 0.0))
        v = verdict(doc, doc.insert(Node.releases(part, across)))
        self.assertEqual((v.status, v.holds), ("Violated", False))
        line = v.undercut
        start, end = metres(line.start), metres(line.end)
        self.assertAlmostEqual(line.gap.meters, 1 - start[0], places=9)
        self.assertAlmostEqual(abs(end[1] - start[1]), line.gap.meters, places=9)
        self.assertAlmostEqual(end[0], start[0], places=9)
        self.assertAlmostEqual(end[2], start[2], places=9)
        self.assertTrue(0 < line.reach.meters <= 1)
        # It runs along the pull: out of the notch's lower side and into its
        # upper one.
        self.assertLess(start[1], 1.5)
        self.assertGreater(end[1], 1.5)
        # Both ends are faces of the part, by the names it goes by.
        names = evaluate(doc).all_faces(part)
        self.assertIn(line.leaves, names)
        self.assertIn(line.enters, names)
        self.assertNotEqual(line.leaves, line.enters)


class TestTruth(unittest.TestCase):
    """A verdict has no truth value, whatever it is a verdict on and
    whatever it says: `assert verdict` is what an author writes first, and
    an object is true unless it says otherwise."""

    def refuses(self, v, status):
        self.assertEqual(v.status, status)
        for read in (bool, lambda v: not v, lambda v: 1 if v else 0):
            with self.assertRaisesRegex(TypeError, r"\.holds"):
                read(v)

    def test_a_claim_about_a_mould(self):
        doc = Doc()
        part = notched(doc)
        up, across = pull(doc, part), pull(doc, part, (0.0, 1.0, 0.0))
        self.refuses(verdict(doc, doc.insert(Node.releases(part, up))), "Holds")
        self.refuses(verdict(doc, doc.insert(Node.releases(part, across))), "Violated")
        hair = Node.least_draft(part, None, up, 1.5e-9 * rad)
        self.refuses(verdict(doc, doc.insert(hair)), "NotDecided")

    def test_a_clearance(self):
        doc = Doc()
        body = block(doc)
        first, second, *_ = walls(doc, body)
        bound = doc.parse_formula("1 mm")
        claim = doc.insert(Node.clearance((body, first), (body, second), at_least=bound))
        self.refuses(verdict(doc, claim), "Refused")


class TestLeastDraft(unittest.TestCase):
    def setUp(self):
        self.doc = Doc()
        self.block = block(self.doc)
        self.walls = walls(self.doc, self.block)

    def drafted(self, angle):
        base = plane_on(self.doc, self.block, (0.0, 0.0, 0.0), UP)
        along = pull(self.doc, self.block)
        return self.doc.insert(Node.draft(self.block, self.walls, base, along, angle))

    def claim(self, body, faces, angle):
        return self.doc.insert(Node.least_draft(body, faces, pull(self.doc, body), angle))

    def test_a_wall_has_the_draft_it_was_given_and_no_more(self):
        part = self.drafted(2 * deg)
        for faces in (self.walls, None):
            self.assertEqual(verdict(self.doc, self.claim(part, faces, 2 * deg)).status, "Holds")
            v = verdict(self.doc, self.claim(part, faces, 3 * deg))
            self.assertEqual((v.status, v.holds), ("Violated", False))
            self.assertIn(v.short.face, self.walls)
            self.assertAlmostEqual(v.short.lean.radians, math.radians(2), places=9)
            slant = 2 / math.cos(math.radians(2))
            behind = slant * math.sin(math.radians(1)) / math.cos(math.radians(3))
            low, high = (x.meters for x in v.short.behind)
            self.assertTrue(low <= behind + 1e-9 and behind <= high + 1e-9)
            self.assertAlmostEqual(v.short.tall[1].meters, 2.0, places=6)

    def test_a_short_faces_point_is_on_it(self):
        for wall in self.walls:
            frame = evaluate(self.doc).face_frame(self.block, wall)
            out = [abs(c) for c in frame.axis]
            if out[0] < 0.5:
                continue
            short = verdict(self.doc, self.claim(self.block, [wall], 2 * deg)).short
            self.assertEqual(short.face, wall)
            at = metres(short.at)
            # The walls square to x, over y in [0, 3] and z in [0, 2].
            self.assertTrue(abs(at[0]) < 1e-9 or abs(at[0] - 4) < 1e-9, at)
            self.assertTrue(-1e-9 <= at[1] <= 3 + 1e-9 and -1e-9 <= at[2] <= 2 + 1e-9, at)
            self.assertAlmostEqual(at[0], frame.origin[0].meters, places=9)

    def test_one_variable_is_the_draft_and_the_claim(self):
        self.doc.apply(DocEdit.declare_var(VarName("taper"), FreeVar.angle(2 * deg)))
        part = self.drafted(self.doc.parse_formula("taper"))
        claim = self.claim(part, None, self.doc.parse_formula("taper"))
        self.assertTrue(verdict(self.doc, claim).holds)
        self.doc.apply(DocEdit.set_var_value(VarName("taper"), FreeValue.angle(6 * deg)))
        self.assertTrue(verdict(self.doc, claim).holds)

    def test_the_angle_is_a_slot(self):
        claim = self.claim(self.drafted(2 * deg), None, 1 * deg)
        self.assertTrue(verdict(self.doc, claim).holds)
        self.doc.apply(DocEdit.set_param(claim, "least_draft", self.doc.parse_formula("3 deg")))
        self.assertFalse(verdict(self.doc, claim).holds)

    def test_what_was_not_decided_is_no_pass(self):
        """An upright wall two metres tall, asked for a draft that it is
        three tolerances short of: past one and within ten."""
        self.assertEqual(self.doc.epsilon, 1e-9)
        v = verdict(self.doc, self.claim(self.block, None, 1.5e-9 * rad))
        self.assertEqual(v.status, "NotDecided")
        self.assertIsNone(v.holds)
        self.assertIsNone(v.short)
        self.assertIn("not decided", v.reason)

    def test_a_claim_of_nothing_is_no_verdict(self):
        with self.assertRaises(EditError) as caught:
            self.claim(self.block, [], 1 * deg)
        self.assertEqual(caught.exception.variant, "selection_shape")
        claim = self.claim(self.block, None, 90 * deg)
        with self.assertRaises(EvaluationError) as caught:
            evaluate(self.doc).value(claim)
        self.assertEqual(caught.exception.kind, "least_draft")
        self.assertEqual(caught.exception.inner_kind, "angle")

    def test_a_claim_loads_as_it_was_saved(self):
        claim = self.claim(self.drafted(2 * deg), self.walls, 3 * deg)
        back = load(self.doc.save())
        self.assertEqual(verdict(back, claim).status, "Violated")

    def test_an_edge_is_no_face(self):
        edges = evaluate(self.doc).all_edges(self.block)
        with self.assertRaises(EditError):
            self.claim(self.block, edges[:1], 1 * deg)


if __name__ == "__main__":
    unittest.main()
