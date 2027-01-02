"""A thread's size refers to a table that the document holds.

`VarDecl.threads` declares the table and `VarDecl.thread_size` a size in
it; a formula reads the size's lengths by text, `screw.pitch`, and M6
becomes M8 by one `define_var`.
"""

import unittest

from pncad import (
    Doc,
    DocEdit,
    EditError,
    EvalError,
    ParseError,
    ThreadTable,
    VarDecl,
    VarName,
    WrittenLength,
    load,
    mm,
)

THREADS = VarName("threads")
SCREW = VarName("screw")


def with_m6() -> Doc:
    """A document of the coarse table and the size `screw`, M6."""
    doc = Doc("threads")
    doc.apply(DocEdit.declare_var(THREADS, VarDecl.threads(ThreadTable.iso_metric_coarse())))
    doc.apply(DocEdit.declare_var(SCREW, VarDecl.thread_size(THREADS, "M6")))
    return doc


def lengths(doc: Doc) -> tuple[float, float]:
    """`screw`'s diameter and pitch, millimetres."""
    diameter, pitch = (
        doc.eval(doc.parse_formula(f"screw.{length}")).in_unit(mm)
        for length in ("diameter", "pitch")
    )
    return (round(diameter, 9), round(pitch, 9))


class AThreadsSize(unittest.TestCase):
    def test_a_size_changes_by_one_edit(self):
        doc = with_m6()
        self.assertEqual(lengths(doc), (6.0, 1.0))
        doc.apply(DocEdit.define_var(SCREW, VarDecl.thread_size(THREADS, "M8")))
        self.assertEqual(lengths(doc), (8.0, 1.25))
        fine = VarDecl.thread_size(
            THREADS,
            diameter=6.0 * mm,
            pitch=WrittenLength.in_unit(0.75, mm),
        )
        doc.apply(DocEdit.define_var(SCREW, fine))
        self.assertEqual(lengths(doc), (6.0, 0.75))

    def test_a_document_reads_back_what_it_holds(self):
        doc = with_m6()
        for held in (doc, load(doc.save())):
            threads, screw = held.var(THREADS), held.var(SCREW)
            self.assertEqual(held.thread_table(threads), ThreadTable.iso_metric_coarse())
            self.assertIsNone(held.thread_table(screw))
            size = held.thread_size(screw)
            self.assertEqual((size.table, size.name), (threads, "M6"))
            self.assertIsNone(size.pitch)
            self.assertIsNone(held.thread_size(threads))
            self.assertEqual((threads.kind, screw.kind), ("thread_table", "thread_size"))

    def test_a_name_the_table_lacks_is_refused_where_it_is_read(self):
        doc = with_m6()
        doc.apply(DocEdit.define_var(SCREW, VarDecl.thread_size(THREADS, "M6.5")))
        with self.assertRaises(EvalError) as caught:
            lengths(doc)
        self.assertEqual(
            (caught.exception.variant, caught.exception.name), ("no_thread", "M6.5")
        )
        said = str(caught.exception)
        self.assertIn("the table threads has no thread M6.5", said)
        self.assertIn("M6, M7 and M5", said)

    def test_a_size_of_no_width_is_refused_where_it_is_read(self):
        doc = with_m6()
        flat = VarDecl.thread_size(THREADS, diameter=6.0 * mm, pitch=0.0 * mm)
        doc.apply(DocEdit.define_var(SCREW, flat))
        with self.assertRaises(EvalError) as caught:
            lengths(doc)
        self.assertEqual(
            (caught.exception.variant, caught.exception.name),
            ("thread_length_not_positive", "screw"),
        )

    def test_a_table_is_checked_where_it_is_written(self):
        row = ("M6", WrittenLength.in_unit(6.0, mm), WrittenLength.in_unit(1.0, mm))
        flat = ("M6", row[1], WrittenLength.in_unit(0.0, mm))
        self.assertEqual(ThreadTable("a source", [row]).rows, [row])
        for source, rows, tag in [
            ("", [row], "no_source"),
            ("a source", [row, row], "twice"),
            ("a source", [flat], "not_positive"),
            ("a source", [("M6 ", row[1], row[2])], "name"),
            ("a source", [("M6\nM7", row[1], row[2])], "name"),
        ]:
            with self.assertRaises(EditError) as caught:
                ThreadTable(source, rows)
            self.assertEqual(caught.exception.variant, f"thread_table_{tag}")

    def test_what_is_no_size_is_refused(self):
        doc = with_m6()
        with self.assertRaises(ParseError) as caught:
            doc.parse_formula("screw.lead")
        self.assertEqual(
            (caught.exception.variant, caught.exception.name), ("unknown_size_length", "lead")
        )
        with self.assertRaises(ParseError) as caught:
            doc.parse_formula("2 * screw")
        self.assertEqual(
            (caught.exception.variant, caught.exception.name), ("no_number", "screw")
        )
        with self.assertRaises(TypeError):
            VarDecl.thread_size(THREADS)
        with self.assertRaises(EditError) as edit:
            doc.apply(
                DocEdit.declare_var(VarName("other"), VarDecl.thread_size(SCREW, "M6"))
            )
        self.assertEqual(edit.exception.variant, "definition_var_kind")


if __name__ == "__main__":
    unittest.main()
