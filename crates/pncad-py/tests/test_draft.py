"""`Node.draft`: tilting walls for a mould, through the public
Python doors only. The Python mirror of
`crates/editor-core/tests/a_draft_is_a_document_node.rs`.

The oracles are the parts' sections. A wall drafted by `a` from the
plane `z = z0` stands at height `z` by `(z - z0) tan a` further into its
material, so a drafted box's section is its rectangle less twice that on
each side, and a pocket's its rectangle plus twice that.
"""

import math
import unittest

from pncad import (
    CapEnd,
    Doc,
    DocEdit,
    EditError,
    EntityKind,
    EvaluationError,
    Formula,
    Frame,
    FreeValue,
    FreeVar,
    NamePat,
    Node,
    PoseDef,
    RoleRead,
    SegPat,
    SegTag,
    Selector,
    SurfaceKind,
    VarName,
    circle,
    deg,
    evaluate,
    load,
    m,
)
from measuring import pinned
from placing import against, plane_on

FACES = NamePat.of_kind(EntityKind.Face)
UP = (0.0, 0.0, 1.0)


def slab(doc, x, y, h):
    """`x` by `y` (each a range, metres) extruded `h` up its own z."""
    corners = [(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])]
    outline = doc.insert(
        Node.polygon([(Formula.length_in(a, m), Formula.length_in(b, m)) for a, b in corners])
    )
    return doc.insert(Node.extrude(outline, Formula.length_in(h, m)))


def block(doc):
    """`[0,4] x [0,3] x [0,2]`."""
    return slab(doc, (0, 4), (0, 3), 2)


def pocketed(doc, x=(1, 3)):
    """The block with a pocket `x` by `[1,2]` cut from its top to
    `z = 0.5`."""
    base = block(doc)
    tool = slab(doc, x, (1, 2), 2.5)
    at = Frame.translation((0 * m, 0 * m, 0.5 * m))
    return doc.insert(Node.subtract(base, against(doc, base, tool, at)))


def normal(ev, node, face):
    pose = ev.face_frame(node, face)
    return tuple(c if pose.sense else -c for c in pose.axis)


def normal_x(ev, node, face):
    """How far `face` looks along x: nothing for a round one."""
    if ev.face_carrier_kind(node, face) != SurfaceKind.Plane:
        return 0.0
    return normal(ev, node, face)[0]


def upright(doc, node):
    """The names of `node`'s faces that stand along z."""
    ev = evaluate(doc)
    return [f for f in ev.all_faces(node) if abs(normal(ev, node, f)[2]) < 0.5]


def level(doc, node, z):
    return plane_on(doc, node, (0.0, 0.0, z), UP)


def draft(doc, node, walls, z0, angle):
    """`walls` of `node` drafted along its z from its level plane at
    `z0`."""
    plane = level(doc, node, z0)
    return doc.insert(Node.draft(node, walls, plane, RoleRead(level(doc, node, 0.0), "normal"), angle))


def volume(doc, node):
    body = evaluate(doc).value(node).body()
    body.validate()
    return pinned(body).volume


def frustum(a, b, p, lo, hi):
    """The integral of `(a + p s)(b + p s)` over `s` in `lo..hi`."""

    def at(s):
        return a * b * s + (a + b) * p * s * s / 2 + p * p * s**3 / 3

    return at(hi) - at(lo)


def box_volume(z0, degrees):
    return frustum(4, 3, -2 * math.tan(math.radians(degrees)), -z0, 2 - z0)


def pocket_volume(z0, degrees):
    return frustum(2, 1, 2 * math.tan(math.radians(degrees)), 0.5 - z0, 2 - z0)


class TestDraft(unittest.TestCase):
    def refusal(self, doc, node):
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(node)
        return caught.exception

    def test_a_box_is_drafted_by_its_walls(self):
        doc = Doc()
        box = block(doc)
        walls = evaluate(doc).select(box, Selector.of(FACES.seg(SegPat.tag(SegTag.Lateral))))
        self.assertEqual(len(walls), 4)
        for z0, degrees in [(0.0, 2.0), (1.0, 2.0), (2.0, -2.0)]:
            with self.subTest(z0=z0, degrees=degrees):
                node = draft(doc, box, walls, z0, degrees * deg)
                self.assertEqual(doc.node_kind(node), "draft")
                self.assertAlmostEqual(volume(doc, node), box_volume(z0, degrees), delta=1e-9)

    def test_every_name_of_the_box_names_the_drafted_box(self):
        doc = Doc()
        box = block(doc)
        node = draft(doc, box, upright(doc, box), 1.0, 2 * deg)
        ev = evaluate(doc)
        self.assertEqual(sorted(ev.all_faces(node)), sorted(ev.all_faces(box)))
        self.assertEqual(sorted(ev.all_edges(node)), sorted(ev.all_edges(box)))
        self.assertEqual(sorted(ev.all_vertices(node)), sorted(ev.all_vertices(box)))
        # Every wall faces the pull at the angle, by the sine.
        for face in upright(doc, box):
            self.assertAlmostEqual(
                normal(ev, node, face)[2], math.sin(math.radians(2)), delta=1e-12
            )

    def test_a_wall_with_a_round_hole_is_drafted(self):
        """The hole keeps its bore, whose axis meets the wall at height
        `h`: it is as much shorter as the wall is in there."""
        doc = Doc()
        box = block(doc)
        disc = doc.insert(Node.profile(circle((0 * m, 0 * m), 0.5 * m)))
        rod = doc.insert(Node.extrude(disc, Formula.length_in(6, m)))
        along_x = Frame.rotate_by_turns_then_translate(
            (0.0, 1.0, 0.0), 1, 4, (-1 * m, 1.5 * m, 1.2 * m)
        )
        part = doc.insert(Node.subtract(box, against(doc, box, rod, along_x)))
        ev = evaluate(doc)
        [wall] = [f for f in ev.all_faces(part) if normal_x(ev, part, f) > 0.9]
        node = draft(doc, part, [wall], 0.0, 5 * deg)
        lean = math.tan(math.radians(5))
        hole = math.pi * 0.25 * (4 - 1.2 * lean)
        self.assertAlmostEqual(volume(doc, node), 24 - 6 * lean - hole, delta=1e-5)

    def test_a_box_is_drafted_with_the_rounds_on_its_edges(self):
        """Each round loses as much radius as the walls move in. Without
        the rounds the draft refuses, and says to select them."""
        doc = Doc()
        box = block(doc)
        ev = evaluate(doc)
        edges = [e for e in ev.all_edges(box) if abs(ev.edge_frame(box, e).axis[2]) > 0.5]
        self.assertEqual(len(edges), 4)
        part = doc.insert(Node.fillet(box, Formula.length_in(0.5, m), edges))
        ev = evaluate(doc)
        rounds = [
            f
            for f in ev.all_faces(part)
            if ev.face_carrier_kind(part, f) == SurfaceKind.Cylinder
        ]
        flat = [
            f
            for f in ev.all_faces(part)
            if f not in rounds and abs(normal(ev, part, f)[2]) < 0.5
        ]
        self.assertEqual((len(rounds), len(flat)), (4, 4))
        node = draft(doc, part, flat + rounds, 0.0, 2 * deg)
        lean = math.tan(math.radians(2))
        # The integral over the height of (0.5 - z lean)^2.
        squares = (0.5**3 - (0.5 - 2 * lean) ** 3) / (3 * lean)
        want = box_volume(0.0, 2) - (4 - math.pi) * squares
        self.assertAlmostEqual(volume(doc, node), want, delta=1e-5)
        refused = self.refusal(doc, draft(doc, part, flat, 0.0, 2 * deg))
        self.assertEqual((refused.kind, refused.inner_kind), ("draft", "neighbour_tangent"))
        self.assertIn("select it too", str(refused))

    def test_a_box_with_a_pocket_saves_loads_and_replays_its_angle(self):
        doc = Doc()
        part = pocketed(doc)
        walls = upright(doc, part)
        self.assertEqual(len(walls), 8)
        doc.apply(DocEdit.declare_var(VarName("lean"), FreeVar.angle(2 * deg)))
        node = draft(doc, part, walls, 2.0, doc.parse_formula("lean"))

        def want(degrees):
            return box_volume(2.0, degrees) - pocket_volume(2.0, degrees)

        self.assertAlmostEqual(volume(doc, node), want(2), delta=1e-9)
        text = doc.save()
        back = load(text)
        self.assertEqual(back.save(), text)
        self.assertAlmostEqual(volume(back, node), want(2), delta=1e-9)
        back.apply(DocEdit.set_var_value(VarName("lean"), FreeValue.angle(3 * deg)))
        self.assertAlmostEqual(volume(back, node), want(3), delta=1e-9)
        back.apply(DocEdit.set_param(node, "draft_angle", back.parse_formula("1 deg")))
        self.assertAlmostEqual(volume(back, node), want(1), delta=1e-9)

    def test_the_plane_and_the_pull_are_slots(self):
        doc = Doc()
        box = block(doc)
        node = draft(doc, box, upright(doc, box), 1.0, 2 * deg)
        # Another draft holds the top's plane and an axis down the box: a
        # slot moves to a named pose of the document, by its `Var`.
        ev = evaluate(doc)
        edge = next(e for e in ev.all_edges(box) if abs(ev.edge_frame(box, e).axis[2]) > 0.5)
        down = PoseDef.axis(box, edge)
        if ev.edge_frame(box, edge).axis[2] > 0:
            down = PoseDef.flip(down)
        other = doc.insert(
            Node.draft(box, upright(doc, box), level(doc, box, 2.0), down, 2 * deg)
        )
        plane, axis = doc.slot(other, "neutral"), doc.slot(other, "pull")
        doc.apply(DocEdit.rename_var(plane, VarName("parting")))
        doc.apply(DocEdit.rename_var(axis, VarName("release")))
        doc.apply(DocEdit.set_param(node, "neutral", plane))
        self.assertAlmostEqual(volume(doc, node), box_volume(2.0, 2), delta=1e-9)
        # Pulled the other way, the walls lean the other way.
        doc.apply(DocEdit.set_param(node, "pull", axis))
        self.assertAlmostEqual(volume(doc, node), box_volume(2.0, -2), delta=1e-9)
        # The pull admits a heading, and a plane is none.
        with self.assertRaises(EditError) as caught:
            doc.apply(DocEdit.set_param(node, "pull", plane))
        self.assertEqual(caught.exception.variant, "slot_var_kind")
        self.assertEqual(caught.exception.slot, "pull")

    def test_a_slot_is_written_with_what_the_constructor_takes_there(self):
        doc = Doc()
        box = block(doc)
        node = draft(doc, box, upright(doc, box), 1.0, 2 * deg)
        # A pose defined at the slot, which no other node holds or names.
        doc.apply(DocEdit.set_param(node, "neutral", level(doc, box, 2.0)))
        self.assertAlmostEqual(volume(doc, node), box_volume(2.0, 2), delta=1e-9)
        # A plane read through its normal: the way the box's floor looks.
        ev = evaluate(doc)
        floor = next(f for f in ev.all_faces(box) if normal(ev, box, f)[2] < -0.5)
        down = RoleRead(PoseDef.plane(box, floor), "normal")
        doc.apply(DocEdit.set_param(node, "pull", down))
        self.assertAlmostEqual(volume(doc, node), box_volume(2.0, -2), delta=1e-9)
        # The role goes with the read that is replaced: a plane is no way.
        with self.assertRaises(EditError) as caught:
            doc.apply(DocEdit.set_param(node, "pull", PoseDef.plane(box, floor)))
        self.assertEqual(caught.exception.variant, "slot_var_kind")

    def test_a_wall_that_runs_into_another_refuses_naming_both(self):
        doc = Doc()
        # The pocket stands 0.1 inside the block's x = 4 wall, and its
        # wall reaches it by the top where 1.5 tan a = 0.1.
        part = pocketed(doc, x=(1, 3.9))
        ev = evaluate(doc)

        def facing(x, at):
            found = [
                f
                for f in upright(doc, part)
                if abs(normal(ev, part, f)[0] - x) < 1e-9
                and abs(ev.face_frame(part, f).origin[0].meters - at) < 1e-9
            ]
            self.assertEqual(len(found), 1)
            return found[0]

        inside = facing(-1.0, 3.9)
        meets = math.degrees(math.atan(0.1 / 1.5))
        node = draft(doc, part, [inside], 0.5, (meets + 0.1) * deg)
        refusal = self.refusal(doc, node)
        self.assertEqual((refusal.kind, refusal.inner_kind), ("draft", "interfere"))
        # The wall carries the pocket's side into the block's wall.
        self.assertRegex(str(refusal), " carries .* into ")
        # All three are said as the document says them, and no kernel
        # key is.
        self.assertEqual(str(refusal).count("side wall"), 3)
        self.assertNotRegex(str(refusal), r"Key|\d+v\d+")
        self.assertIn("Recourse: use an angle nearer to zero", str(refusal))
        doc.apply(
            DocEdit.set_param(node, "draft_angle", Formula.angle_in(meets - 0.1, deg))
        )
        evaluate(doc).value(node).body().validate()

    def test_the_kernels_refusals_cross_with_their_own_words(self):
        doc = Doc()
        box = block(doc)
        walls = upright(doc, box)
        top = evaluate(doc).select(
            box, Selector.of(FACES.seg(SegPat.tag(SegTag.Cap).side(CapEnd.End)))
        )
        for name, faces, z0, degrees, said in [
            ("no_walls", [], 1.0, 2, "no wall was selected to draft"),
            ("pivot_misses_wall", walls[:1], 2.5, 2, "the neutral plane does not cross the side wall"),
            ("parallel_to_neutral", top, 1.0, 2, "the end cap"),
            ("angle", walls[:1], 1.0, 90, "is not below 90 degrees"),
        ]:
            with self.subTest(refusal=name):
                refusal = self.refusal(doc, draft(doc, box, faces, z0, degrees * deg))
                self.assertEqual((refusal.kind, refusal.inner_kind), ("draft", name))
                self.assertIn(said, str(refusal))
                self.assertIn("Recourse: ", str(refusal))

    def test_a_stale_wall_and_a_name_of_no_face_refuse_as_for_any_verb(self):
        doc = Doc()
        box, other = block(doc), block(doc)
        plane = level(doc, box, 1.0)
        pull = RoleRead(plane, "normal")
        node = doc.insert(Node.draft(box, upright(doc, other)[:1], plane, pull, 2 * deg))
        self.assertEqual(self.refusal(doc, node).kind, "select_resolve")
        edge = evaluate(doc).all_edges(box)[0]
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.draft(box, [edge], plane, pull, 2 * deg))
        self.assertEqual(caught.exception.variant, "selection_name_kind")


if __name__ == "__main__":
    unittest.main()
