"""`Doc.thread` cuts a thread from a size in one call.

What is checked here is what the call writes and what a person is told.
`crates/pncad/tests/all.rs` builds the threads and holds their volumes.
"""

import unittest

from pncad import (
    Doc,
    DocEdit,
    EditError,
    EntityKind,
    GeomPred,
    NamePat,
    Node,
    Selector,
    SurfaceKind,
    ThreadTable,
    VarDecl,
    VarName,
    circle,
    evaluate,
    load,
    mm,
)

THREADS = VarName("threads")
SCREW = VarName("screw")


def shank(size="M6"):
    """A bar of the size's diameter, 12 mm long: the document, the bar,
    its far end and the rim of that end."""
    doc = Doc("a shank")
    doc.apply(DocEdit.declare_var(THREADS, VarDecl.threads(ThreadTable.iso_metric_coarse())))
    doc.apply(DocEdit.declare_var(SCREW, VarDecl.thread_size(THREADS, size)))
    round_ = doc.insert(Node.profile([circle((0 * mm, 0 * mm), 3 * mm)]))
    bar = doc.insert(Node.extrude(round_, 12 * mm))
    ev = evaluate(doc)

    def high(kind, *preds):
        names = ev.select_where(bar, Selector.of(NamePat.of_kind(kind)), list(preds))
        return [name for name in names if "End" in name]

    end = high(EntityKind.Face, GeomPred.surface_kind(SurfaceKind.Plane))
    rim = high(EntityKind.Edge, GeomPred.adjacent_kinds(SurfaceKind.Plane, SurfaceKind.Cylinder))
    return doc, bar, end[0], rim[0]


class ThreadCall(unittest.TestCase):
    def test_a_call_writes_its_lengths_once_each(self):
        doc, bar, end, rim = shank()
        cut = doc.thread(bar, end, rim, SCREW, length=5 * mm, fit=0.05 * mm, hole=False)
        length, fit = doc.var(VarName("screw_length")), doc.var(VarName("screw_fit"))
        self.assertEqual((length.kind, fit.kind), ("length", "length"))
        self.assertEqual(len(cut.checks), 5)
        again = doc.thread(cut.body, end, rim, SCREW, length=length, fit=fit, hole=False)
        self.assertNotEqual(again.body, cut.body)
        self.assertIsNone(doc.var(VarName("screw_length_2")))
        self.assertEqual(load(doc.save()).save(), doc.save())

    def test_a_refused_call_writes_nothing(self):
        doc, bar, end, rim = shank()
        before = doc.save()
        for size in (VarName("nothing"), THREADS):
            with self.assertRaises(EditError):
                doc.thread(bar, end, rim, size, length=5 * mm, fit=0.05 * mm, hole=False)
        with self.assertRaises(ValueError) as caught:
            doc.thread(bar, end, rim, SCREW, length=5 * mm, fit="6g", hole=False)
        self.assertIn("no table of threads lists the clearance", str(caught.exception))
        self.assertEqual(doc.save(), before)


if __name__ == "__main__":
    unittest.main()
