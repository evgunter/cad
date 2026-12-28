"""`Node.shell` — the hollowing door, through the public Python doors
only, mirroring `crates/editor-core/tests/lib_g17_shell_node.rs`.

The document is the `cup` corpus document re-authored in Python: a
box `L × L × H` hollowed to a wall `t` with its top opened into a rim.
The oracle is derived, not measured (the Rust module's docs carry the
derivation): the cavity is `(L−2t) × (L−2t) × (H−t)`, so

    V = L²H − (L−2t)²(H−t)
    A = 2L² + 4LH + 4(L−2t)(H−t)

and every dimension here is dyadic, so both are asserted EXACTLY.

The rebuild is spelled twice, because the two spellings say
different things. `DocEdit.set_param` moves the wall and the height on
the LIVE document, which is what a caller with a cup in hand does; the
row after it re-authors a second document at the bumped values and
asks the SAME name text of it, which is what a caller keeping names
across documents does. Both land on the closed form.
"""

import unittest

from pncad import (
    Opening,
    OpeningMode,
    CapEnd,
    Doc,
    DocEdit,
    EditError,
    EntityKind,
    EvaluationError,
    Formula,
    NamePat,
    Node,
    OpGroup,
    start,
    SegPat,
    SegTag,
    Selector,
    Start,
    evaluate,
    m,
)
from measuring import pinned

L, H, T = 1.0, 1.0, 0.125
H_BUMPED, T_BUMPED = 1.5, 0.25


def closed_forms(side, h, t):
    inner = side - 2 * t
    return (
        side * side * h - inner * inner * (h - t),
        2 * side * side + 4 * side * h + 4 * inner * (h - t),
    )


def blank(doc, side, h):
    """A box `side × side × h` on the document's sketch frame."""
    square = doc.insert(
        Node.polygon(
            [
                (Formula.length_in(0, m), Formula.length_in(0, m)),
                (Formula.length_in(side, m), Formula.length_in(0, m)),
                (Formula.length_in(side, m), Formula.length_in(side, m)),
                (Formula.length_in(0, m), Formula.length_in(side, m)),
            ],
        )
    )
    return doc.insert(Node.extrude(square, Formula.length_in(h, m)))


def top_of(doc, box):
    """The box's top face by ROLE: the extrude's end cap."""
    faces = evaluate(doc).select(
        box,
        Selector.of(
            NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.Cap).side(CapEnd.End))
        ),
    )
    assert len(faces) == 1
    return faces[0]


def cup(doc, side=L, h=H, t=T):
    box = blank(doc, side, h)
    return box, doc.insert(Node.shell(box, Formula.length_in(t, m), Opening([top_of(doc, box)], OpeningMode.Flat)))


def mass(doc, node):
    return pinned(evaluate(doc).value(node).body())


class TestCup(unittest.TestCase):
    def test_the_cup_is_exactly_its_closed_form(self):
        doc = Doc()
        _box, hollow = cup(doc)
        body = evaluate(doc).value(hollow).body()
        body.validate()
        want_v, want_a = closed_forms(L, H, T)
        props = pinned(body)
        self.assertEqual(props.volume, want_v)
        self.assertEqual(props.surface_area, want_a)
        # Five outer faces, the rim annulus, five cavity faces.
        self.assertEqual(len(evaluate(doc).all_faces(hollow)), 11)

    def test_no_opening_is_the_sealed_hollow(self):
        doc = Doc()
        box = blank(doc, L, H)
        sealed = doc.insert(Node.shell(box, Formula.length_in(T, m), None))
        body = evaluate(doc).value(sealed).body()
        body.validate()
        inner = L - 2 * T
        self.assertEqual(pinned(body).volume, L * L * H - inner * inner * (H - 2 * T))
        # Two complete boxes: no rim was minted.
        ev = evaluate(doc)
        self.assertEqual(len(ev.all_faces(sealed)), 12)
        rims = ev.select(
            sealed, Selector.of(NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.Rim)))
        )
        self.assertEqual(rims, [])

    def test_the_rim_inner_and_outer_names_resolve(self):
        doc = Doc()
        box, hollow = cup(doc)
        ev = evaluate(doc)
        faces = NamePat.of_kind(EntityKind.Face)
        rim = ev.select(hollow, Selector.of(faces.seg(SegPat.tag(SegTag.Rim))))
        self.assertEqual(len(rim), 1, "one designated chart, one rim")
        inner = ev.select(hollow, Selector.of(faces.seg(SegPat.tag(SegTag.Inner))))
        self.assertEqual(len(inner), 5, "the cavity floor and its four walls")
        outer = [name for name in ev.all_faces(hollow) if name not in rim + inner]
        self.assertEqual(len(outer), 5, "the bottom and the four sides")
        self.assertLessEqual(set(outer), set(ev.all_faces(box)), "under the names they had")
        # The shell's three roles group as the shell's.
        by_group = ev.select(hollow, Selector.of(faces.seg(SegPat.group(OpGroup.Shell))))
        self.assertEqual(sorted(by_group), sorted(rim + inner))
        # The rim wraps the top's own name, and the top's own name is
        # gone from the cup: what a selector says for the mouth is the
        # rim, never the top.
        top = top_of(doc, box)
        wrapped = ev.select(hollow, Selector.of(faces.seg(SegPat.tag(SegTag.Rim).of([NamePat.any()]))))
        self.assertEqual(wrapped, rim)
        self.assertIn(top, rim[0])
        self.assertTrue(all(top not in name for name in outer))
        for name in rim + inner + outer:
            self.assertEqual(ev.resolve(hollow, name).status, "resolved")

    def test_the_live_document_rebuilds_through_the_slot_edits(self):
        """The cup at bumped values without re-authoring anything: two
        `set_param` edits move the extrude's `distance` and the
        shell's `shell_thickness`, and the SAME document lands on the
        bumped closed form with its names still resolving."""
        doc = Doc()
        box, hollow = cup(doc)
        self.assertEqual(mass(doc, hollow).volume, closed_forms(L, H, T)[0])
        names = evaluate(doc).select(
            hollow,
            Selector.of(NamePat.of_kind(EntityKind.Face).seg(SegPat.group(OpGroup.Shell))),
        )

        doc.apply(DocEdit.set_param(box, "distance", doc.parse_formula(f"{H_BUMPED} m")))
        doc.apply(
            DocEdit.set_param(hollow, "shell_thickness", doc.parse_formula(f"{T_BUMPED} m"))
        )

        ev = evaluate(doc)
        props = pinned(ev.value(hollow).body())
        want_v, want_a = closed_forms(L, H_BUMPED, T_BUMPED)
        self.assertEqual(props.volume, want_v)
        self.assertEqual(props.surface_area, want_a)
        for name in names:
            self.assertEqual(ev.resolve(hollow, name).status, "resolved", name)

    def test_the_same_recipe_at_bumped_values_answers_the_same_names(self):
        doc = Doc()
        _box, hollow = cup(doc)
        ev = evaluate(doc)
        faces = NamePat.of_kind(EntityKind.Face)
        names = ev.select(hollow, Selector.of(faces.seg(SegPat.group(OpGroup.Shell))))
        # The same recipe authored afresh at the bumped height and wall:
        # its inserts state other values, so they mint other ids, and a
        # name from the first document answers nothing here. It
        # publishes as many names of its own. Keeping names across new
        # values is the slot edits' road (the row above).
        bumped = Doc()
        _box2, hollow2 = cup(bumped, L, H_BUMPED, T_BUMPED)
        ev2 = evaluate(bumped)
        names2 = ev2.select(hollow2, Selector.of(faces.seg(SegPat.group(OpGroup.Shell))))
        self.assertEqual(len(names2), len(names))
        for name in names:
            verdict = ev2.resolve(hollow, name)
            self.assertEqual(
                (verdict.status, verdict.variant), ("failed", "node_gone"), name
            )
        props = pinned(ev2.value(hollow2).body())
        want_v, want_a = closed_forms(L, H_BUMPED, T_BUMPED)
        self.assertEqual(props.volume, want_v)
        self.assertEqual(props.surface_area, want_a)


class TestRefusals(unittest.TestCase):
    def refusal(self, doc, node):
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(node)
        return caught.exception

    def test_an_unresolvable_open_name_refuses_typed(self):
        # A name the target no longer mints: the box's walls are read,
        # then its square is reshaped into a triangle that keeps every
        # step but the fourth corner's leg. That leg's wall keeps its
        # spelling — its step was minted, so the door admits the name —
        # and resolves to nothing on the reshaped box.
        doc = Doc()
        box = blank(doc, L, H)
        profile = doc.order()[-2]
        walls = evaluate(doc).select(
            box,
            Selector.of(NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.Lateral))),
        )
        self.assertEqual(len(walls), 4)
        (s,) = doc.step_ids(profile)
        entry = start((0 * m, 0 * m))
        base = entry.line_to((L * m, 0 * m))
        side = base.line_to((L * m, L * m))
        triangle = side.line_to(Start)
        keep = {entry.step: s[0], base.step: s[1], side.step: s[2], triangle.step: s[4]}
        doc.apply(DocEdit.set_program(profile, triangle, [keep]))
        gone = set(walls) - set(evaluate(doc).all_faces(box))
        self.assertEqual(len(gone), 1, "one wall the box lacks")
        (ghost,) = gone
        node = doc.insert(Node.shell(box, Formula.length_in(T, m), Opening([ghost], OpeningMode.Flat)))
        self.assertEqual(self.refusal(doc, node).kind, "select_resolve")

    def test_an_edge_in_the_open_list_refuses_at_the_insert(self):
        doc = Doc()
        box = blank(doc, L, H)
        edge = evaluate(doc).all_edges(box)[0]
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.shell(box, Formula.length_in(T, m), Opening([edge], OpeningMode.Flat)))
        refused = caught.exception
        self.assertEqual(refused.variant, "selection_name_kind")
        self.assertIsNone(refused.inner_variant)
        self.assertEqual(refused.first, 0)
        self.assertEqual(refused.found_kind, EntityKind.Edge)
        self.assertEqual(refused.expected_kind, EntityKind.Face)
        self.assertEqual(refused.slot, "open")
        self.assertIn("open face 0 names", str(refused))

    def test_a_non_positive_wall_is_the_kernels_refusal(self):
        doc = Doc()
        box = blank(doc, L, H)
        node = doc.insert(Node.shell(box, Formula.length_in(-0.125, m), Opening([top_of(doc, box)], OpeningMode.Flat)))
        refusal = self.refusal(doc, node)
        self.assertEqual(refusal.kind, "shell")
        self.assertIn("is negative. Recourse: supply a positive thickness", str(refusal))

    def test_a_name_is_carried_not_composed(self):
        doc = Doc()
        box = blank(doc, L, H)
        with self.assertRaises(ValueError):
            Node.shell(box, Formula.length_in(T, m), Opening(["the top face"], OpeningMode.Flat))

    def test_the_designation_order_is_kept_and_a_repeat_keeps_its_first(self):
        doc = Doc()
        box = blank(doc, L, H)
        ev = evaluate(doc)
        top = top_of(doc, box)
        bottom = ev.select(
            box,
            Selector.of(
                NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.Cap).side(CapEnd.Start))
            ),
        )[0]
        forward = Doc(seed="shell-order")
        backward = Doc(seed="shell-order")
        doubled = Doc(seed="shell-order")
        for target, order in (
            (forward, [top, bottom]),
            (backward, [bottom, top]),
            (doubled, [top, bottom, top]),
        ):
            target.insert(Node.shell(blank(target, L, H), Formula.length_in(T, m), Opening(order, OpeningMode.Flat)))
        # Order is meaning, so the two orders are two documents; a
        # repeat keeps its first occurrence, so the doubled list is the
        # forward one bit for bit.
        self.assertFalse(forward.bit_eq(backward))
        self.assertTrue(forward.bit_eq(doubled))

    def test_an_opening_states_its_faces_and_its_mode(self):
        doc = Doc()
        top = top_of(doc, blank(doc, L, H))
        opening = Opening([top], OpeningMode.Flat)
        self.assertEqual(opening.faces, [top])
        self.assertEqual(opening.mode, OpeningMode.Flat)
        self.assertNotEqual(opening, Opening([top], OpeningMode.Square))
        with self.assertRaises(TypeError):
            Opening([top])
        with self.assertRaisesRegex(ValueError, "at least one face"):
            Opening([], OpeningMode.Flat)
        with self.assertRaises(TypeError):
            Node.shell(0, Formula.length_in(T, m))

    def test_a_mode_not_built_refuses_by_name_and_an_edit_puts_it_back(self):
        doc = Doc()
        box, hollow = cup(doc)
        top = top_of(doc, box)
        names = evaluate(doc).all_faces(hollow)
        for mode, word in ((OpeningMode.Square, "square"), (OpeningMode.Mitred, "mitred")):
            doc.apply(DocEdit.set_shell_open(hollow, box, Opening([top], mode)))
            refusal = self.refusal(doc, hollow)
            self.assertEqual((refusal.kind, refusal.inner_kind), ("shell", "mode_not_built"))
            self.assertIn(word, str(refusal))
            self.assertIn("flat", str(refusal))
        doc.apply(DocEdit.set_shell_open(hollow, box, Opening([top], OpeningMode.Flat)))
        self.assertEqual(evaluate(doc).all_faces(hollow), names)

    def test_an_edit_closes_an_opened_shell(self):
        doc = Doc()
        box, hollow = cup(doc)
        doc.apply(DocEdit.set_shell_open(hollow, box, None))
        self.assertEqual(len(evaluate(doc).all_faces(hollow)), 12)

    def test_only_a_shell_takes_an_opening(self):
        doc = Doc()
        box = blank(doc, L, H)
        with self.assertRaises(EditError) as caught:
            doc.apply(DocEdit.set_shell_open(box, box, None))
        self.assertEqual(caught.exception.variant, "set_shell_open_on_non_shell")


if __name__ == "__main__":
    unittest.main()
