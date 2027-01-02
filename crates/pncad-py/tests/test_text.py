"""A text in a profile, from Python (DESIGN `[variables.text]`): a part
number cut into a plate and raised on one, held in the document with its
font and edited by its string.

The Python mirror of
`crates/editor-core/tests/a_profile_draws_a_text.rs`.
"""

import json
import unittest

from pncad import (
    Doc,
    DocEdit,
    EvaluationError,
    Font,
    Node,
    Text,
    VarDecl,
    VarName,
    evaluate,
    load,
    mm,
    rectangle,
)
from measuring import pinned

WORD = VarName("word")


def volume(doc, node):
    """`node`'s body's volume in cubic millimetres."""
    return pinned(evaluate(doc).value(node).body()).volume * 1e9


def plate(doc):
    """A plate of 70 x 20 x 5 mm, and the name of its top."""
    outline = doc.insert(Node.profile(rectangle((30 * mm, 3.5 * mm), 70 * mm, 20 * mm)))
    solid = doc.insert(Node.extrude(outline, 5 * mm))
    ev = evaluate(doc)
    top = max(ev.all_faces(solid), key=lambda f: ev.face_frame(solid, f).origin[2].meters)
    return solid, top


def raised(string, **said):
    """A document whose one body is the letters of `string`, 1 mm deep."""
    doc = Doc()
    doc.apply(DocEdit.declare_var(WORD, VarDecl.text(string)))
    sketch = doc.insert(Node.profile(Text(WORD, height=7 * mm, **said)))
    return doc, doc.insert(Node.extrude(sketch, 1 * mm))


class TextTest(unittest.TestCase):
    def test_a_part_number_is_cut_into_a_plate_and_raised_on_one(self):
        for depth, combine in (
            (-0.5, lambda solid, tool: Node.subtract(solid, tool)),
            (0.5, lambda solid, tool: Node.union([solid, tool])),
        ):
            with self.subTest(depth=depth):
                doc = Doc()
                solid, top = plate(doc)
                sketch = doc.draw_on_face(solid, top, Text("PN 104", height=7 * mm))
                letters = doc.insert(Node.extrude(sketch, depth * mm))
                whole = doc.insert(combine(solid, letters))
                inked = volume(doc, letters)
                self.assertGreater(inked, 1.0)
                sign = 1 if depth > 0 else -1
                self.assertAlmostEqual(volume(doc, whole), 7000 + sign * inked, delta=1e-5)

    def test_an_edit_of_the_string_keeps_the_names_of_the_letters_that_stay(self):
        doc, body = raised("B14")
        var = doc.var(WORD)
        self.assertEqual(doc.text(var), "B14")
        ids = doc.char_ids(var)
        before = set(evaluate(doc).all_faces(body))
        doc.apply(DocEdit.define_var(WORD, VarDecl.text("BX4")))
        self.assertEqual(doc.text(var), "BX4")
        new = doc.char_ids(var)
        self.assertEqual([new[0], new[2]], [ids[0], ids[2]])
        self.assertNotEqual(new[1], ids[1])
        kept = before & set(evaluate(doc).all_faces(body))
        # The two that stay have two caps and four sides each at least.
        self.assertGreaterEqual(len(kept), 12)
        # Said in so many words, the B and the 4 change places.
        doc.apply(DocEdit.define_var(WORD, VarDecl.text("4B", ids=[new[2], new[0]])))
        self.assertEqual(doc.char_ids(var), [new[2], new[0]])

    def test_a_document_saves_its_text_and_its_font(self):
        doc, body = raised("PN 104")
        font = VarName("font")
        doc.apply(DocEdit.declare_var(font, VarDecl.font(Font.straight())))
        again = load(doc.save())
        self.assertEqual(again.text(again.var(WORD)), "PN 104")
        self.assertIsNone(again.text(again.var(font)))
        self.assertIsNone(again.char_ids(again.var(font)))
        self.assertEqual(evaluate(again).all_faces(body), evaluate(doc).all_faces(body))

    def test_texts_that_leave_their_font_out_hold_one_file(self):
        doc = Doc()
        for string in ("PN", "104", "REV C"):
            doc.insert(Node.profile(Text(string, height=7 * mm)))
        self.assertEqual(len(json.loads(doc.save())["files"]), 1)

    def test_texts_share_a_font_that_is_a_variable(self):
        doc = Doc()
        font = VarName("lettering")
        doc.apply(DocEdit.declare_var(font, VarDecl.font(Font.straight())))
        for said in (font, doc.var(font)):
            with self.subTest(font=said):
                shared, alone = (
                    doc.insert(Node.extrude(doc.insert(Node.profile(text)), 1 * mm))
                    for text in (
                        Text("R2", height=7 * mm, font=said),
                        Text("R2", height=7 * mm),
                    )
                )
                self.assertEqual(volume(doc, shared), volume(doc, alone))

    def test_a_text_stands_where_its_anchor_says(self):
        def box(**said):
            doc, body = raised("HIH", **said)
            ev = evaluate(doc)
            at = [ev.vertex_position(body, v) for v in ev.all_vertices(body)]
            xs, ys = ([p[k].meters * 1e3 for p in at] for k in (0, 1))
            return min(xs), max(xs), min(ys), max(ys)

        left, right, bottom, top = box()
        self.assertAlmostEqual(bottom, 0, delta=1e-9)
        self.assertAlmostEqual(top, 7, delta=1e-9)
        _, _, low, high = box(anchor=("middle", "middle"), at=(1 * mm, 2 * mm))
        self.assertAlmostEqual(low + high, 4, delta=1e-9)
        # Along y, the capitals run to -x.
        turned = box(along=(0, 2))
        for got, want in zip(turned, (-7, 0, left, right)):
            self.assertAlmostEqual(got, want, delta=1e-9)

    def test_a_text_that_draws_nothing_says_why(self):
        for string, height, inner in (
            (" ", 7, "blank"),
            ("", 7, "blank"),
            ("PN☃", 7, "font_reader"),
            ("PN", 0, "height"),
            ("PN", -1, "height"),
        ):
            with self.subTest(string=string, height=height):
                doc = Doc()
                sketch = doc.insert(Node.profile(Text(string, height=height * mm)))
                with self.assertRaises(EvaluationError) as caught:
                    evaluate(doc).value(sketch)
                self.assertEqual(caught.exception.kind, "text")
                self.assertEqual(caught.exception.inner_kind, inner)

    def test_a_place_that_an_anchor_does_not_have_is_refused_as_it_is_written(self):
        for anchor in (("left", "baseline"), ("start", "bottom")):
            with self.subTest(anchor=anchor), self.assertRaises(ValueError) as caught:
                Text("PN", height=7 * mm, anchor=anchor)
            self.assertIn(anchor[0] if anchor[1] == "baseline" else anchor[1], str(caught.exception))


if __name__ == "__main__":
    unittest.main()
