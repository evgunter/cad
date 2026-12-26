"""The mesh door: tessellate, read the mesh back, cross-check, export STL.

Steps 4 and 5 of the guide's ladder, from Python (LIB-G11). The two
helpers at the top are what makes step 5 worth running: the mesh-vs-exact
cross-check is only evidence if the second measure is computed
INDEPENDENTLY of the first, so these re-derive volume and closure from
the mesh's own arrays rather than asking the kernel a second time.

`mesh::validate`'s `check_mesh` / `signed_volume` / `triangle_count` do
the same job in Rust and are deliberately NOT bound: they are not on the
façade's curated lists (only `pncad::mesh::validate::*` names them), so
binding them would reach past the curation — and a caller-written
divergence-theorem sum is the more honest cross-check anyway.
"""

import itertools
import math
import unittest
from types import SimpleNamespace

import pncad
from pncad import (
    Doc,
    Formula,
    Frame,
    Node,
    NodePick,
    Open,
    Pose2Def,
    Start,
    TubeWindow,
    Via,
    circle,
    deg,
    evaluate,
    m,
    mm,
)

from placing import against, axes_at, placed
from measuring import pinned


def mesh_signed_volume(mesh):
    """The divergence-theorem volume of the mesh, in m³.

    Sum of the tetrahedra (o, a, b, c) over every triangle, with `o`
    the positions' bounding-box centre: for a closed mesh the anchor
    cancels out over the reals, and a body-scale one keeps the products
    from cancelling against the body's distance from the world origin.
    Where the mesh bounds a region (what the STL doors ask) this is that
    region's volume, positive; it uses nothing but `positions` and `triangles` —
    no kernel measure, which is the whole point.
    """
    p = [tuple(q.meters for q in point) for point in mesh.positions]
    if not p:
        return 0.0
    lo = [min(q[d] for q in p) for d in range(3)]
    hi = [max(q[d] for q in p) for d in range(3)]
    o = [lo[d] + (hi[d] - lo[d]) * 0.5 for d in range(3)]
    total = 0.0
    for i, j, k in mesh.triangles:
        (ax, ay, az), (bx, by, bz), (cx, cy, cz) = (
            tuple(q[d] - o[d] for d in range(3)) for q in (p[i], p[j], p[k])
        )
        total += (
            ax * (by * cz - bz * cy)
            - ay * (bx * cz - bz * cx)
            + az * (bx * cy - by * cx)
        )
    return total / 6.0


def unmatched_half_edges(mesh):
    """Directed triangle edges with no opposite twin.

    A mesh `check_mesh` passes pairs its triangles up: every directed edge
    `(i, j)` is matched by exactly one `(j, i)`. Empty means watertight
    AND consistently oriented — and it is decided on INDICES, which is
    what the shared position buffer buys: two faces meeting along a
    boundary share the indices, so no coordinate comparison and no
    tolerance enters this check at all.

    A mesh with no triangles has no edge to be unmatched and is the mesh
    of no solid, so it fails here rather than answering empty.
    """
    triangles = mesh.triangles
    if not triangles:
        raise AssertionError("a mesh with no triangles is the mesh of no solid")
    seen = {}
    for tri in triangles:
        for a, b in ((tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])):
            seen[(a, b)] = seen.get((a, b), 0) + 1
    return sorted(e for e, n in seen.items() if n != 1 or seen.get(e[::-1], 0) != 1)


def box(doc, width, depth, height):
    """An axis-aligned box at the origin, in metres."""
    outline = (
        Open.at((0 * m, 0 * m))
        .line_to((width * m, 0 * m))
        .line_to((width * m, depth * m))
        .line_to((0 * m, depth * m))
        .line_to(Start)
    )
    return doc.insert(Node.extrude(doc.insert(Node.profile(outline)), Formula.length_in(height, m)))


def body_of(doc, node):
    return evaluate(doc).value(node).body()


class TestTessellateIsADistance(unittest.TestCase):
    """δ crosses as a `Length` and is refused, never clamped."""

    def setUp(self):
        self.doc = Doc()
        self.body = body_of(self.doc, box(self.doc, 2.0, 3.0, 1.0))

    def test_the_budget_is_a_length_not_a_float(self):
        self.body.tessellate(1 * mm)
        with self.assertRaises(TypeError):
            self.body.tessellate(0.001)

    def test_a_nonpositive_budget_refuses_typed(self):
        for bad in (0 * mm, -1 * mm):
            with self.subTest(budget=bad.meters):
                with self.assertRaises(pncad.TessellateError) as caught:
                    self.body.tessellate(bad)
                self.assertEqual(caught.exception.variant, "invalid_chordal_tolerance")
                self.assertEqual(caught.exception.value, bad.meters)
                # The payload attributes are ALWAYS present, `None`
                # where the arm has nothing to put there, so a
                # stub-guided read cannot `AttributeError`.
                self.assertIsNone(caught.exception.bound)
                self.assertIsNone(caught.exception.requested)
                self.assertIsNone(caught.exception.note)

    def test_a_nonfinite_budget_refuses_typed(self):
        with self.assertRaises(pncad.TessellateError) as caught:
            self.body.tessellate(float("inf") * m)
        self.assertEqual(caught.exception.variant, "invalid_chordal_tolerance")

    def test_the_message_is_the_tessellators_prose_not_a_struct_dump(self):
        """The message is the door's own sentence, not `Debug`.

        `variant` is the branchable part; the message is for a human,
        so it has to READ as one — the tessellator's vocabulary, and
        none of the fingerprints a struct dump leaves behind."""
        with self.assertRaises(pncad.TessellateError) as caught:
            self.body.tessellate(0 * mm)
        message = str(caught.exception)
        self.assertIn("tessellate", message)
        self.assertIn("chordal tolerance", message)
        # A struct dump would carry the variant's identifier and the
        # brace-and-field punctuation; prose carries neither.
        self.assertNotIn("{", message)
        self.assertNotIn("InvalidChordalTolerance", message)

    def test_the_refusal_is_a_pncad_error(self):
        self.assertTrue(issubclass(pncad.TessellateError, pncad.PncadError))
        self.assertTrue(issubclass(pncad.StlError, pncad.PncadError))


class TestMeshReadBack(unittest.TestCase):
    """The mesh's arrays, and the two contracts they carry across."""

    def setUp(self):
        self.doc = Doc()
        self.body = body_of(self.doc, box(self.doc, 2.0, 3.0, 1.0))
        self.mesh = self.body.tessellate(1 * mm)

    def test_a_box_is_six_patches_and_twelve_triangles(self):
        self.assertEqual(self.mesh.patch_count, 6)
        self.assertEqual(self.mesh.triangle_count, 12)
        self.assertEqual(len(self.mesh.triangles), 12)
        self.assertEqual(len(self.mesh.positions), 8)

    def test_the_patches_concatenate_to_the_triangle_list(self):
        """`triangles` IS the patches in export order — the walk the
        STL writers make, so the two cannot disagree about a facet."""
        joined = []
        for i in range(self.mesh.patch_count):
            joined.extend(self.mesh.patch(i))
        self.assertEqual(joined, self.mesh.triangles)

    def test_a_patch_past_the_end_is_an_index_error(self):
        with self.assertRaises(IndexError):
            self.mesh.patch(self.mesh.patch_count)

    def test_every_index_points_into_the_shared_buffer(self):
        n = len(self.mesh.positions)
        for tri in self.mesh.triangles:
            for i in tri:
                self.assertLess(i, n)

    def test_positions_are_lengths(self):
        x, y, z = self.mesh.positions[0]
        for q in (x, y, z):
            self.assertIsInstance(q, pncad.Length)
        corners = {
            tuple(round(q.meters, 12) for q in p) for p in self.mesh.positions
        }
        self.assertIn((2.0, 3.0, 1.0), corners)

    def test_the_same_budget_gives_the_same_mesh(self):
        """D9: the kernel is deterministic, so two tessellations of one
        body at one budget agree bitwise — including the minting ORDER
        of the shared buffer, which the indices depend on."""
        again = self.body.tessellate(1 * mm)
        self.assertEqual(self.mesh.triangles, again.triangles)
        self.assertEqual(
            [tuple(q.meters for q in p) for p in self.mesh.positions],
            [tuple(q.meters for q in p) for p in again.positions],
        )


class TestBoundaryPolylines(unittest.TestCase):
    """The MODEL's edges, in the same index alphabet the triangles
    speak — what a wireframe or a hidden-line view is drawn from."""

    def setUp(self):
        self.doc = Doc()
        self.node = box(self.doc, 2.0, 3.0, 1.0)
        self.body = body_of(self.doc, self.node)
        self.mesh = self.body.tessellate(1 * mm)

    def test_a_box_carries_one_polyline_per_edge(self):
        """Twelve edges, twelve polylines, and a planar edge is a
        single chord: two indices, and no interior chord point."""
        self.assertEqual(len(self.mesh.boundaries), 12)
        for line in self.mesh.boundaries:
            self.assertEqual(len(line), 2)

    def test_every_boundary_index_points_into_the_shared_buffer(self):
        """The same claim `triangles` makes, so the two can be drawn
        against one position array: a segment endpoint IS a mesh vertex,
        never a coordinate of its own."""
        n = len(self.mesh.positions)
        for line in self.mesh.boundaries:
            self.assertGreaterEqual(len(line), 2)
            for i in line:
                self.assertIsInstance(i, int)
                self.assertLess(i, n)
                self.assertGreaterEqual(i, 0)

    def test_a_boundary_segment_is_an_edge_of_some_triangle(self):
        """A polyline traces the model edge the patches meet along, so
        every segment is a triangle edge — decided on INDICES, which is
        what the shared buffer buys."""
        edges = set()
        for a, b, c in self.mesh.triangles:
            edges.update({(a, b), (b, c), (c, a), (b, a), (c, b), (a, c)})
        for line in self.mesh.boundaries:
            for seg in itertools.pairwise(line):
                self.assertIn(seg, edges)

    def test_a_closed_edge_closes_and_a_straight_one_does_not(self):
        """A full-period self-loop edge repeats its single vertex INDEX
        at both ends, so `line[0] == line[-1]` IS the closure — decided
        on indices, never on coordinates, exactly as watertightness is.

        A box's twelve straight edges are exactly the ones that do not
        close; a full torus's two seam circles are edges that do. A
        cylinder's rims are neither: the chart splits each into two
        half-period arcs, so they close as a CHAIN of two polylines and
        not as one."""
        for line in self.mesh.boundaries:
            self.assertNotEqual(line[0], line[-1])

        doc = Doc()
        ring = doc.insert(
            Node.tube(Formula.length_in(0.5, m), TubeWindow.full(), Formula.length_in(0.1, m))
        )
        lines = body_of(doc, ring).tessellate(20 * mm).boundaries
        closed = [line for line in lines if line[0] == line[-1]]
        self.assertEqual(len(closed), 2)
        for line in closed:
            # A circle is not a chord: closing takes interior points.
            self.assertGreater(len(line), 3)

    def test_the_polylines_pair_with_the_names_entry_for_entry(self):
        """A polyline's POSITION in the list is its handle: the pick
        door answers one selectable name per polyline in the same
        order, so a consumer that drew an edge can say which edge it
        drew without an arena key ever crossing."""
        ev = evaluate(self.doc)
        pick = NodePick.build(ev, self.node, 0, 1 * mm)
        names = pick.boundary_names(ev)
        self.assertEqual(len(names), len(pick.mesh.boundaries))
        self.assertTrue(all(isinstance(name, str) for name in names))


class TestWatertight(unittest.TestCase):
    """The closure contract, checked on indices."""

    def test_the_check_fails_on_a_mesh_with_no_triangles(self):
        with self.assertRaisesRegex(AssertionError, "no triangles"):
            unmatched_half_edges(SimpleNamespace(triangles=[]))

    def test_a_closed_body_has_no_unmatched_half_edge(self):
        doc = Doc()
        body = body_of(doc, box(doc, 2.0, 3.0, 1.0))
        self.assertEqual(unmatched_half_edges(body.tessellate(1 * mm)), [])

    def test_a_curved_body_is_watertight_too(self):
        """The cylinder's grid-sampled patches meet the planar caps'
        CDT along the same boundary indices — which is the property
        that makes a mesh watertight by construction rather than by a
        repair pass."""
        doc = Doc()
        disc = doc.insert(Node.profile(circle((0 * m, 0 * m), 1 * m)))
        cyl = doc.insert(Node.extrude(disc, Formula.length_in(2, m)))
        self.assertEqual(unmatched_half_edges(body_of(doc, cyl).tessellate(5 * mm)), [])

    def test_a_body_with_a_hole_is_watertight(self):
        doc = Doc()
        outer = (
            Open.at((-3 * m, -1.5 * m))
            .line_to((3 * m, -1.5 * m))
            .line_to((3 * m, 1.5 * m))
            .line_to((-3 * m, 1.5 * m))
            .line_to(Start)
        )
        hole = circle((0 * m, 0 * m), 0.7 * m)
        plate = doc.insert(
            Node.extrude(doc.insert(Node.profile([outer, hole])), Formula.length_in(0.6, m))
        )
        self.assertEqual(unmatched_half_edges(body_of(doc, plate).tessellate(5 * mm)), [])


class TestBudget(unittest.TestCase):
    """δ is a DISPLAY parameter: it changes the mesh, never the body."""

    def test_a_finer_budget_buys_more_triangles_on_a_curve(self):
        doc = Doc()
        disc = doc.insert(Node.profile(circle((0 * m, 0 * m), 1 * m)))
        body = body_of(doc, doc.insert(Node.extrude(disc, Formula.length_in(2, m))))
        coarse = body.tessellate(20 * mm)
        fine = body.tessellate(1 * mm)
        self.assertLess(coarse.triangle_count, fine.triangle_count)
        # Same body, both times: the exact measure does not move.
        self.assertEqual(pinned(body).volume, pinned(body).volume)

    def test_a_planar_body_is_the_same_mesh_at_any_budget(self):
        """A plane's chordal deviation is exactly zero, so there is
        nothing for a finer budget to buy."""
        doc = Doc()
        body = body_of(doc, box(doc, 2.0, 3.0, 1.0))
        self.assertEqual(
            body.tessellate(100 * mm).triangles,
            body.tessellate(0.001 * mm).triangles,
        )


class TestStlExport(unittest.TestCase):
    """The two writers, as doors that answer the bytes."""

    def setUp(self):
        doc = Doc()
        self.mesh = body_of(doc, box(doc, 2.0, 3.0, 1.0)).tessellate(1 * mm)

    def test_ascii_names_the_solid_and_carries_every_facet(self):
        text = self.mesh.to_stl_ascii(solid_name="brick")
        self.assertTrue(text.startswith("solid brick\n"))
        self.assertIn("endsolid brick", text)
        self.assertEqual(text.count("facet normal"), self.mesh.triangle_count)

    def test_binary_declares_the_facet_count_in_its_header(self):
        data = self.mesh.to_stl_binary(header="pncad, exported from Python")
        self.assertEqual(len(data), 84 + 50 * self.mesh.triangle_count)
        declared = int.from_bytes(data[80:84], "little")
        self.assertEqual(declared, self.mesh.triangle_count)
        self.assertTrue(data[:80].startswith(b"pncad, exported from Python"))

    def test_both_writers_default_to_the_kernels_own_options(self):
        """An omitted keyword IS the Rust default — the same file a
        Rust caller writing no options gets.

        Pinned the way `TestStepExport.test_the_defaults_are_the_rust_defaults`
        pins `step_string`'s: the no-argument call must equal the call
        that states the kernel's own value. Naming the two constants is
        what makes this an assertion about FORWARDING rather than about
        emptiness — a door that forwarded some other name would pass a
        "not empty" check and fails this one. They are the kernel's
        `SolidName::default()` and `BinaryHeader::default()`; if either
        moves, this test reds and is re-baselined with it.

        The emptiness rows stay underneath because they are the
        specific regression: both doors defaulted their keyword to
        `""`, so `solid <name>` came back a bare `solid ` and the
        header field 80 zero bytes."""
        self.assertEqual(
            self.mesh.to_stl_ascii(), self.mesh.to_stl_ascii(solid_name="part")
        )
        self.assertEqual(
            self.mesh.to_stl_binary(),
            self.mesh.to_stl_binary(
                header="binary STL; CAD kernel tessellation export"
            ),
        )
        first_line = self.mesh.to_stl_ascii().splitlines()[0]
        self.assertTrue(first_line.startswith("solid "))
        self.assertNotEqual(first_line, "solid ")
        self.assertEqual(self.mesh.to_stl_ascii().count("facet normal"),
                         self.mesh.triangle_count)
        self.assertNotEqual(self.mesh.to_stl_binary()[:80], b"\x00" * 80)

    def test_an_unwritable_solid_name_refuses_at_the_call(self):
        """Validated, not sanitized: a newline would make
        `endsolid <name>` unmatchable and the file unparseable."""
        with self.assertRaises(pncad.StlError) as caught:
            self.mesh.to_stl_ascii(solid_name="two\nlines")
        refusal = caught.exception
        self.assertEqual(refusal.variant, "solid_name_unrepresentable")
        # The arm's payload: WHICH character the grammar refused.
        self.assertEqual(refusal.character, "\n")
        for absent in ("triangle", "index", "count", "len", "detail"):
            self.assertIsNone(getattr(refusal, absent), absent)

    def test_a_header_that_sniffs_as_ascii_refuses(self):
        with self.assertRaises(pncad.StlError) as caught:
            self.mesh.to_stl_binary(header=" Solid v2")
        refusal = caught.exception
        self.assertEqual(refusal.variant, "binary_header_sniffs_ascii")
        # The arm carries nothing: the header itself is the caller's
        # own argument, and the fact is that it sniffs. Every
        # attribute is still present, so `getattr` never raises.
        for absent in (
            "triangle", "index", "count", "character", "len", "detail"
        ):
            self.assertIsNone(getattr(refusal, absent), absent)

    def test_a_header_that_does_not_fit_refuses_rather_than_truncating(self):
        with self.assertRaises(pncad.StlError) as caught:
            self.mesh.to_stl_binary(header="x" * 81)
        refusal = caught.exception
        self.assertEqual(refusal.variant, "binary_header_too_long")
        # The arm's payload: how long the header actually was, against
        # the format's 80 bytes.
        self.assertEqual(refusal.len, 81)
        self.assertIsNone(refusal.character)


class TestATriangleWithNoAreaInTheFileIsNotWritten(unittest.TestCase):
    """A file holds f32 coordinates, which stand 61 µm apart just inside
    the 1 km session box. A step 10 µm deep there has a wall with area in the
    mesh and none in the file, so it has no normal to write: the export
    refuses, naming the triangle and what to do."""

    def stepped(self, x):
        doc = Doc()
        outline = (
            Open.at((x * m, 0 * m))
            .line_to(((x + 1.0) * m, 0 * m))
            .line_to(((x + 1.0) * m, 1 * m))
            .line_to(((x + 1.0 - 1e-5) * m, 1 * m))
            .line_to(((x + 1.0 - 1e-5) * m, 2 * m))
            .line_to((x * m, 2 * m))
            .line_to(Start)
        )
        step = doc.insert(
            Node.extrude(doc.insert(Node.profile(outline)), Formula.length_in(1, m))
        )
        return body_of(doc, step).tessellate(1 * mm)

    def test_far_from_the_origin_refuses_naming_the_triangle(self):
        mesh = self.stepped(998.0)
        for write in (mesh.to_stl_binary, mesh.to_stl_ascii):
            with self.subTest(write=write.__name__):
                with self.assertRaises(pncad.StlError) as caught:
                    write()
                refusal = caught.exception
                self.assertEqual(refusal.variant, "degenerate_triangle")
                self.assertEqual(len(refusal.triangle), 3)
                self.assertIn("nearer the origin", str(refusal))
                for absent in ("index", "count", "character", "len", "detail"):
                    self.assertIsNone(getattr(refusal, absent), absent)

    def test_the_same_body_at_the_origin_writes(self):
        self.stepped(0.0).to_stl_binary()


class TestAMeshThatBoundsNoRegionIsNotWritten(unittest.TestCase):
    """The writers take a mesh only where each solid's mesh bounds a
    region on the coordinates the file holds. The unit ball's equatorial
    ring outside a rod of radius √0.99, 0.2 tall and 0.005 thick, meshed
    coarser than it is thick, lays its sphere's chords across its bore's:
    the export refuses, naming the budget and where it failed, and a
    fine budget writes."""

    def setUp(self):
        doc = Doc()
        r = math.sqrt(1.0 - 0.1 * 0.1)
        outline = (
            Open.at((r * m, -0.1 * m))
            .arc_to(Via((1.0 * m, 0 * m), (r * m, 0.1 * m)))
            .line_to(Start)
        )
        axis = Pose2Def.moved("y")
        ring = doc.insert(
            Node.revolve(doc.insert(Node.profile(outline)), axis, Formula.angle_in(360, deg))
        )
        self.body = body_of(doc, ring)

    def test_a_coarse_budget_refuses_naming_it(self):
        mesh = self.body.tessellate(0.1 * m)
        for write in (mesh.to_stl_binary, mesh.to_stl_ascii):
            with self.subTest(write=write.__name__):
                with self.assertRaises(pncad.StlError) as caught:
                    write()
                refusal = caught.exception
                self.assertIn(refusal.variant, ("winding", "triangle_side"))
                self.assertEqual(refusal.chordal.meters, 0.1)
                self.assertTrue(str(refusal).endswith("a finer δ may separate the faces"))
                self.assertEqual(len(refusal.at), 3)
                self.assertTrue(all(isinstance(x, pncad.Length) for x in refusal.at))
                self.assertTrue(refusal.patches)
                self.assertTrue(all(0 <= i < mesh.patch_count for i in refusal.patches))
                if refusal.variant == "winding":
                    self.assertNotIn(refusal.winding, (0, 1))
                else:
                    self.assertNotEqual((refusal.behind, refusal.front), (1, 0))
                for absent in ("triangle", "index", "count", "character", "len", "detail", "edge"):
                    self.assertIsNone(getattr(refusal, absent), absent)

    def test_a_fine_budget_writes(self):
        mesh = self.body.tessellate(1 * mm)
        self.assertEqual(mesh.chordal.meters, 0.001)
        data = mesh.to_stl_binary()
        self.assertEqual(len(data), 84 + 50 * mesh.triangle_count)


class TestCrossCheckOnBooleanGeometry(unittest.TestCase):
    """Step 5 on a body a boolean built, where the mesh and the exact
    measure have the least in common."""

    def test_a_subtracted_pocket_measures_the_same_both_ways(self):
        doc = Doc()
        base = box(doc, 4.0, 4.0, 1.0)
        tool_p = doc.insert(
            Node.polygon(
                [
                    (Formula.length_in(1, m), Formula.length_in(1, m)),
                    (Formula.length_in(3, m), Formula.length_in(1, m)),
                    (Formula.length_in(3, m), Formula.length_in(3, m)),
                    (Formula.length_in(1, m), Formula.length_in(3, m)),
                ],
            )
        )
        tool = against(
            doc,
            base,
            doc.insert(Node.extrude(tool_p, Formula.length_in(1, m))),
            Frame.translation((0 * m, 0 * m, 0.5 * m)),
        )
        cut = doc.insert(Node.subtract(base, tool))
        body = body_of(doc, cut)
        body.validate()

        exact = pinned(body).volume
        self.assertAlmostEqual(exact, 4.0 * 4.0 * 1.0 - 2.0 * 2.0 * 0.5, delta=1e-12)

        mesh = body.tessellate(1 * mm)
        self.assertEqual(unmatched_half_edges(mesh), [])
        self.assertLess(abs(mesh_signed_volume(mesh) - exact) / exact, 1e-12)


class TestCrossCheckOnATiltedPlacement(unittest.TestCase):
    """The same check on a body whose faces are not axis-aligned — a
    prism standing in the world on a general frame, where a winding
    mistake would not cancel."""

    def test_a_tilted_prism_measures_the_same_both_ways(self):
        s = math.sqrt(0.5)
        doc = Doc()
        sketch = doc.insert(
            Node.polygon(
                [
                    (Formula.length_in(0, m), Formula.length_in(0, m)),
                    (Formula.length_in(2, m), Formula.length_in(0, m)),
                    (Formula.length_in(2, m), Formula.length_in(1, m)),
                    (Formula.length_in(0, m), Formula.length_in(1, m)),
                ],
            )
        )
        prism = placed(
            doc,
            doc.insert(Node.extrude(sketch, Formula.length_in(3, m))),
            axes_at((0.0, 0.0, 0.0), (s, s, 0.0), (0.0, 0.0, 1.0)),
        )
        body = body_of(doc, prism)
        body.validate()

        exact = pinned(body).volume
        mesh = body.tessellate(1 * mm)
        self.assertEqual(unmatched_half_edges(mesh), [])
        self.assertGreater(mesh_signed_volume(mesh), 0.0)
        self.assertLess(abs(mesh_signed_volume(mesh) - exact) / exact, 1e-12)


class TestCrossCheckConverges(unittest.TestCase):
    """On a curved body the two measures differ BY THE BUDGET, and the
    difference shrinks with it — which is the statement the chordal
    certificate makes, seen from outside."""

    def test_the_error_shrinks_with_the_budget(self):
        doc = Doc()
        outline = (
            Open.at((0.5 * m, 0 * m))
            .line_to((1.5 * m, 0 * m))
            .line_to((1.5 * m, 2 * m))
            .line_to((0.5 * m, 2 * m))
            .line_to(Start)
        )
        # The axis in the profile's own coordinates: its own +y
        # through (0, 0).
        axis = Pose2Def.moved("y")
        ring = doc.insert(
            Node.revolve(doc.insert(Node.profile(outline)), axis, Formula.angle_in(360, deg))
        )
        body = body_of(doc, ring)
        body.validate()
        exact = pinned(body).volume
        self.assertAlmostEqual(exact, math.pi * (1.5**2 - 0.5**2) * 2.0, delta=1e-9)

        errors = []
        for budget in (20 * mm, 5 * mm, 1 * mm):
            mesh = body.tessellate(budget)
            self.assertEqual(unmatched_half_edges(mesh), [])
            errors.append(abs(mesh_signed_volume(mesh) - exact) / exact)
        # The chordal certificate is a bound on a SAGITTA, so the
        # volume error is first order in δ: quartering the budget
        # should buy roughly a quarter of the error. Measured
        # 6.2e-3 -> 1.6e-3 -> 3.3e-4 (ratios 3.8 and 4.9); the pin is
        # a factor of two, well clear of both, because what is being
        # asserted is CONVERGENCE and not a rate.
        self.assertGreater(errors[0], 2 * errors[1])
        self.assertGreater(errors[1], 2 * errors[2])
        self.assertLess(errors[-1], 1e-3)


if __name__ == "__main__":
    unittest.main()
