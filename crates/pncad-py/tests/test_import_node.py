"""`Node.import_step`: a STEP part in a document, through the public
Python doors only. The Python mirror of
`crates/editor-core/tests/an_import_is_a_document_node.rs`.

The oracle of the drafted part is its section. A wall drafted by `a` from
the plane `z = z0` stands at height `z` by `(z - z0) tan a` further into its
material, so a unit cube with one wall drafted from its floor loses
`tan(a) / 2`.
"""

import math
import tempfile
import unittest
from pathlib import Path

from pncad import (
    Doc,
    DocEdit,
    EditError,
    EvaluationError,
    Node,
    RoleRead,
    deg,
    evaluate,
    import_step,
    load,
    m,
)
from measuring import pinned
from placing import plane_on

FIXTURES = Path(__file__).resolve().parents[2] / "step-export" / "tests" / "fixtures"
UP = (0.0, 0.0, 1.0)
DEGREES = 3.0


def outward(ev, node, face):
    pose = ev.face_frame(node, face)
    return tuple(c if pose.sense else -c for c in pose.axis)


def facing(ev, node, way):
    """The one face of `node` that looks along `way`."""
    faces = [
        f
        for f in ev.all_faces(node)
        if sum(a * b for a, b in zip(outward(ev, node, f), way, strict=True)) > 1 - 1e-12
    ]
    assert len(faces) == 1, faces
    return faces[0]


def rim(ev, node, walls):
    """The edges of `node` between the two planes `walls`."""

    def off(edge, face):
        at, pose = ev.edge_frame(node, edge), ev.face_frame(node, face)
        along = sum(a * b for a, b in zip(at.axis, pose.axis, strict=True))
        apart = sum(
            (p.meters - q.meters) * a
            for p, q, a in zip(at.origin, pose.origin, pose.axis, strict=True)
        )
        return max(abs(along), abs(apart))

    return [e for e in ev.all_edges(node) if all(off(e, f) < 1e-9 for f in walls)]


def bytes_of(doc, node):
    """`node`'s body as it is written out: every number of it."""
    return evaluate(doc).step_string(node)


class TestImportNode(unittest.TestCase):
    def modelled(self):
        """A cube read from a file that is then deleted, with one wall
        drafted and the rim between that wall and the top rounded: the
        document, the import, the draft, the fillet and the wall."""
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "part.step"
            path.write_bytes((FIXTURES / "cube.step").read_bytes())
            doc = Doc()
            part = doc.insert(Node.import_step(path.read_bytes()))
        self.assertFalse(path.exists())
        ev = evaluate(doc)
        wall, top = facing(ev, part, (1, 0, 0)), facing(ev, part, UP)
        floor = plane_on(doc, part, (0.0, 0.0, 0.0), UP)
        draft = doc.insert(
            Node.draft(part, [wall], floor, RoleRead(floor, "normal"), DEGREES * deg)
        )
        # The drafted cube's faces have the names that the file gave them.
        edges = rim(evaluate(doc), draft, [wall, top])
        self.assertEqual(len(edges), 1)
        return doc, part, draft, doc.insert(Node.fillet(draft, 0.05 * m, edges)), wall

    def test_a_part_is_modelled_on_and_outlives_its_file(self):
        doc, part, draft, fillet, _ = self.modelled()
        self.assertEqual(doc.node_kind(part), "import")
        self.assertIsNone(doc.import_file(draft))
        volume = pinned(evaluate(doc).value(draft).body()).volume
        self.assertAlmostEqual(volume, 1 - math.tan(math.radians(DEGREES)) / 2, delta=1e-9)
        # A right dihedral opened by the draft, so the bead of a radius `r`
        # leaves `r**2 (cot(d/2) - (pi - d)/2)` per length of the rim.
        evaluate(doc).value(fillet).body().validate()
        d, r = math.radians(90 + DEGREES), 0.05
        lost = r * r * (1 / math.tan(d / 2) - (math.pi - d) / 2)
        rounded = pinned(evaluate(doc).value(fillet).body()).volume
        self.assertAlmostEqual(rounded, volume - lost, delta=1e-9)

        again = load(doc.save())
        self.assertEqual(again.import_file(part), (FIXTURES / "cube.step").read_bytes())
        self.assertEqual(bytes_of(again, fillet), bytes_of(doc, fillet))
        self.assertEqual(again.save(), doc.save())

    def test_a_file_put_in_its_place_keeps_no_name(self):
        """`voided.step` states a face at each of the cube's face numbers."""
        doc, part, draft, fillet, wall = self.modelled()
        old = set(evaluate(doc).all_faces(part))
        doc.apply(
            DocEdit.replace_import_file(part, (FIXTURES / "voided.step").read_bytes())
        )
        ev = evaluate(doc)
        self.assertEqual(len(ev.all_faces(part)), 12)
        self.assertEqual(old & set(ev.all_faces(part)), set())
        # The edit reports every name that a selection held, and what reads
        # one refuses.
        rows = [r for r in doc.last_maintenance if r.variant == "stranded_selection"]
        self.assertEqual({row.node for row in rows}, {draft, fillet})
        self.assertIn((draft, wall), [(row.node, row.name) for row in rows])
        with self.assertRaises(EvaluationError):
            ev.value(fillet)
        with self.assertRaises(EvaluationError) as caught:
            ev.value(draft)
        self.assertEqual(
            (caught.exception.kind, caught.exception.inner_kind), ("select_resolve", "vanished")
        )

    def test_a_file_that_does_not_read_is_a_document(self):
        doc = Doc()
        part = doc.insert(Node.import_step(b"not a STEP file"))
        self.assertEqual(load(doc.save()).import_file(part), b"not a STEP file")
        with self.assertRaises(EvaluationError):
            evaluate(doc).value(part)

    def test_how_a_file_is_read_keeps_its_names(self):
        doc, part, _, fillet, _ = self.modelled()
        names = evaluate(doc).all_faces(part)
        doc.apply(DocEdit.set_import_uncertainty(part, 1e-5 * m))
        ev = evaluate(doc)
        self.assertEqual(ev.value(part).import_record.eps_in, 1e-5)
        self.assertEqual(ev.all_faces(part), names)
        ev.value(fillet).body().validate()

    def test_an_import_edit_wants_an_import(self):
        doc, _, draft, _, _ = self.modelled()
        with self.assertRaises(EditError) as caught:
            doc.apply(DocEdit.replace_import_file(draft, b""))
        self.assertEqual(caught.exception.variant, "import_edit_on_non_import")

    def test_the_record_is_the_reports(self):
        """The node's value says what `import_step` reports of the file."""
        file = (FIXTURES / "cube.step").read_text()
        # A plane of construction geometry, which the reader passes over.
        end = file.rindex("ENDSEC;")
        file = (
            file[:end]
            + "#900001 = CONSTRUCTIVE_GEOMETRY_REPRESENTATION('',(#900002),#900003);\n"
            + "#900002 = PLANE('',#900004);\n"
            + "#900003 = GEOMETRIC_REPRESENTATION_CONTEXT('','',3);\n"
            + "#900004 = AXIS2_PLACEMENT_3D('',#900005,$,$);\n"
            + "#900005 = CARTESIAN_POINT('',(0.,0.,5.));\n"
            + file[end:]
        )
        doc = Doc()
        part = doc.insert(Node.import_step(file))
        ev = evaluate(doc)
        record, report = ev.value(part).import_record, import_step(file)
        self.assertEqual(record.eps_in, report.eps_in)
        self.assertEqual(record.instance.solid, report.instances[0].solid)
        self.assertEqual(
            [(n.face, n.kind) for n in record.normalizations],
            [(n.face, n.kind) for n in report.normalizations],
        )
        self.assertEqual([p.id for p in report.passed_over], [900002])
        self.assertEqual(
            [(p.id, p.why) for p in record.passed_over],
            [(p.id, p.why) for p in report.passed_over],
        )


if __name__ == "__main__":
    unittest.main()
