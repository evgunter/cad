"""Verification for the north-star audit's YES rows (LIB-U10).

`docs/guide/north-star-audit.md` claims that a handful of demo-tour
scenes are authorable through the Python bindings today. A claim like
that rots the moment the tour or the bindings move, so it is not left
as prose: every YES row is built here, in Python, and checked against
the same exact volume oracle the Rust scene asserts.

A row that stops being true fails this file. A gap that CLOSES makes
`test_the_named_gaps_are_still_gaps` fail, which is the intended
prompt to move a NO row to YES.
"""

import inspect
import itertools
import math
import os
import sys
import tempfile
import unittest
from pathlib import Path
from typing import ClassVar

from pncad import (
    Opening,
    OpeningMode,
    ArcSide,
    ArcSweep,
    AssertionRelation,
    Bulge,
    Center,
    Cmp,
    CurveKind,
    Doc,
    DocEdit,
    EdgeTurn,
    FreeVar,
    FreeValue,
    EditError,
    EntityKind,
    EvaluationError,
    Formula,
    Frame,
    GeomPred,
    Lean,
    MeasurePrimitive,
    NamePat,
    LoftMatch,
    Node,
    Open,
    VarDecl,
    VarName,
    Pose2Def,
    PoseDef,
    Radius,
    RoleRead,
    ScrewStance,
    SegPat,
    SegTag,
    Selector,
    Settle,
    Start,
    StationMove,
    SurfaceKind,
    SweepMotion,
    ThreadTable,
    TubeWindow,
    Via,
    circle,
    CapEnd,
    CheckId,
    DocRef,
    End,
    Workspace,
    content_pin,
    run_checks,
    band,
    band_rim,
    circle_split,
    deg,
    evaluate,
    import_step,
    load,
    m,
    mm,
    rad,
    rectangle,
    start,
)

import bench_scene
from placing import against as joined
from placing import axes_at, own_frame, placed, plane_on, slid
from measuring import BUDGET, met, pinned


SPINE_Z = (Formula.literal(0.0), Formula.literal(0.0), Formula.literal(1.0))


def against(doc, on, body, z0):
    """`body` placed against `on`, `z0` metres up `on`'s own z: a
    construction combined with another joins that one's coordinates."""
    return joined(doc, on, body, Frame.translation((0 * m, 0 * m, z0 * m)))


def slab(doc, x, y, z, on=None, base=0.0):
    """The axis-aligned box [x0,x1] x [y0,y1] x [z0,z1], in metres: in
    its own coordinates (from its own xy, `z1 - z0` tall) where it
    stands alone, placed against `on` where it is combined with it —
    `on`'s own xy standing at height `base` of the scene."""
    profile = doc.insert(
        Node.polygon(
            [
                (Formula.length_in(x[0], m), Formula.length_in(y[0], m)),
                (Formula.length_in(x[1], m), Formula.length_in(y[0], m)),
                (Formula.length_in(x[1], m), Formula.length_in(y[1], m)),
                (Formula.length_in(x[0], m), Formula.length_in(y[1], m)),
            ],
        )
    )
    body = doc.insert(Node.extrude(profile, Formula.length_in(z[1] - z[0], m)))
    return body if on is None else against(doc, on, body, z[0] - base)


# The projectbox's values, mirrored from demos/tour/src/projectbox.rs
# (`BOSS_AXES`, `BOSS_R`, `BOSS_Z`, `BORE_R`) and cutaway.rs (`THROUGH`,
# `NORMAL`): a mirror, so a change there is made here by hand.
PROJECTBOX_BOSS_AXES = [(0.625, 0.625), (0.625, 1.375), (2.375, 0.625), (2.375, 1.375)]
PROJECTBOX_BOSS_R = 0.1875
PROJECTBOX_BOSS_Z = (0.25, 0.875)
PROJECTBOX_BORE_R = 0.09375
PROJECTBOX_CUT_THROUGH = (2.375, 1.0, 0.53)
PROJECTBOX_CUT_NORMAL = (0.75, 0.1875, 1.0)


def rod(doc, cx, cy, r, z, on=None):
    """The vertical cylinder of radius `r` about `(cx, cy)`, `z[0]` to
    `z[1]`: placed against `on` as `slab` places a box."""
    sketch = doc.insert(Node.profile([circle((cx * m, cy * m), r * m)]))
    body = doc.insert(Node.extrude(sketch, Formula.length_in(z[1] - z[0], m)))
    return body if on is None else against(doc, on, body, z[0])


def projectbox(doc):
    """Tour scene `projectbox` (demos/tour/src/projectbox.rs): 15 ops
    — cavity, six vent slots, four round bosses standing on the floor
    (each union gluing the boss's rest on it), and a through-bore
    down each boss and out through the floor. Shared by the
    volume-oracle row and the `cutaway` row, which splits exactly
    this body."""
    root = slab(doc, (0, 3), (0, 2), (0, 1.5))
    body = doc.insert(
        Node.subtract(root, slab(doc, (0.25, 2.75), (0.25, 1.75), (0.25, 2.0), on=root))
    )
    for x in [(0.5, 0.875), (1.3125, 1.6875), (2.125, 2.5)]:
        for y in [(-0.25, 0.5), (1.5, 2.25)]:
            body = doc.insert(
                Node.subtract(body, slab(doc, x, y, (0.5, 1.25), on=root))
            )
    for cx, cy in PROJECTBOX_BOSS_AXES:
        boss = rod(doc, cx, cy, PROJECTBOX_BOSS_R, PROJECTBOX_BOSS_Z, on=root)
        body = doc.insert(Node.union([body, boss]))
    for cx, cy in PROJECTBOX_BOSS_AXES:
        bore = rod(doc, cx, cy, PROJECTBOX_BORE_R, (-0.125, PROJECTBOX_BOSS_Z[1] + 0.25), on=root)
        body = doc.insert(Node.subtract(body, bore))
    return body


def volume_of(doc, node):
    ev = evaluate(doc)
    assert ev.succeeded(node), "the scene evaluated"
    body = ev.value(node).body()
    body.validate()
    return pinned(body).volume


class TestChute(unittest.TestCase):
    """Tour scene `chute` (demos/tour/src/bodies.rs): a C-channel
    revolved 270 degrees about the world y axis. One profile, one op,
    no booleans — the cleanest authorable scene in the tour."""

    def test_chute_matches_the_scene_oracle(self):
        poly = [
            (1.0, 0.0), (1.75, 0.0), (1.75, 0.625), (1.5625, 0.625),
            (1.5625, 0.1875), (1.1875, 0.1875), (1.1875, 0.625), (1.0, 0.625),
        ]
        doc = Doc()
        profile = doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in poly]))
        # The axis is the profile's own +y.
        axis = Pose2Def.moved("y")
        chute = doc.insert(Node.revolve(profile, axis, Formula.angle_in(270, deg)))

        expected = (1287.0 / 2048.0) * math.pi
        self.assertAlmostEqual(volume_of(doc, chute), expected, delta=1e-12)


class TestDie(unittest.TestCase):
    """Tour scene `die` (demos/tour/src/bool_bodies.rs): a cube less 21
    pip pockets, 21 sequential subtracts. Every cutter overshoots its
    face and is strictly interior in the other two axes, so no operand
    pair shares a plane."""

    def test_die_matches_the_exact_dyadic_oracle(self):
        h, inn, out = 0.125, (0.875, 1.5), (-1.5, -0.875)
        n, z, p = -0.5, 0.0, 0.5
        doc = Doc()
        root = body = slab(doc, (-1, 1), (-1, 1), (-1, 1))

        faces = [
            ([(z, z)], lambda a, b: ((a - h, a + h), (b - h, b + h), inn)),
            ([(n, n), (n, z), (n, p), (p, n), (p, z), (p, p)],
             lambda a, b: ((a - h, a + h), (b - h, b + h), out)),
            ([(n, n), (p, p)], lambda a, b: (inn, (a - h, a + h), (b - h, b + h))),
            ([(n, n), (n, p), (p, n), (p, p), (z, z)],
             lambda a, b: (out, (a - h, a + h), (b - h, b + h))),
            ([(n, n), (z, z), (p, p)], lambda a, b: ((a - h, a + h), inn, (b - h, b + h))),
            ([(n, n), (n, p), (p, n), (p, p)],
             lambda a, b: ((a - h, a + h), out, (b - h, b + h))),
        ]

        pips = 0
        for centres, box in faces:
            for a, b in centres:
                cutter = slab(doc, *box(a, b), on=root, base=-1.0)
                body = doc.insert(Node.subtract(body, cutter))
                pips += 1

        self.assertEqual(pips, 21)
        expected = 8.0 - pips * 0.25 * 0.25 * 0.125
        self.assertEqual(expected, 7.8359375)
        self.assertAlmostEqual(volume_of(doc, body), expected, delta=1e-12)


class TestProjectbox(unittest.TestCase):
    """Tour scene `projectbox` (demos/tour/src/projectbox.rs): the
    longest boolean chain in the tour, 15 ops, the bosses' unions
    gluing their rests."""

    def test_projectbox_matches_the_closed_form_oracle(self):
        doc = Doc()
        body = projectbox(doc)

        # The scene's own running oracle, term for term:
        #   9 - 2.5*1.5*1.25                     the cavity
        #   - 6 * 0.375*0.25*0.75                the vent slots
        #   + 4 * pi*R^2*0.625                   the bosses, above the floor top
        #   - 4 * pi*r^2*0.875                   the bores, floor to boss top
        expected = (
            9.0
            - 2.5 * 1.5 * 1.25
            - 6 * 0.375 * 0.25 * 0.75
            + 4 * math.pi * PROJECTBOX_BOSS_R**2 * 0.625
            - 4 * math.pi * PROJECTBOX_BORE_R**2 * 0.875
        )
        self.assertAlmostEqual(volume_of(doc, body), expected, delta=1e-9)


class TestHeatsink(unittest.TestCase):
    """Tour scenes `heatsink5/7/9` (demos/tour/src/heatsink.rs): one
    fin seated on the plate and drafted about the plate's top face, a
    row of it under the document's `fins`, the row fused into the plate,
    and the plate's twelve edges rounded on the finished part. The
    document claims that the fin's four walls have a least draft, that
    the part releases along the pull, and that it is one solid. All three
    hold at every count. A draft under the least violates the first
    alone, and fins that widen upward the second alone."""

    R = 0.03125
    DRAFT = 3

    def build(self):
        doc = Doc()
        base = slab(doc, (0, 3), (0, 1), (0, 0.25))
        fin = slab(doc, (0.25, 0.4375), (0.125, 0.875), (0.1875, 1.0), on=base)

        ev = evaluate(doc)
        faces = NamePat.of_kind(EntityKind.Face)
        top = Selector.of(faces.seg(SegPat.tag(SegTag.Cap).side(CapEnd.End)))
        (tip,) = ev.select(fin, top)
        (deck,) = ev.select(base, top)
        walls = ev.select_where(fin, Selector.of(faces), [GeomPred.face_lean(tip, Lean.Parallel)])
        self.assertEqual(len(walls), 4)
        plane = PoseDef.plane(base, deck)
        doc.apply(DocEdit.declare_var(VarName("draft"), FreeVar.angle(self.DRAFT * deg)))
        draft = doc.parse_formula("draft")
        pull = RoleRead(plane, "normal")
        fin = doc.insert(Node.draft(fin, walls, plane, pull, draft))
        drafted = doc.insert(Node.least_draft(fin, walls, pull, Formula.angle_in(2, deg)))

        doc.apply(DocEdit.declare_var(VarName("fins"), FreeVar.count(5)))
        row = doc.linear_pattern(
            doc.parse_formula("fins"), fin, doc.space(fin), [("x", Formula.length_in(0.3125, m))]
        )
        fused = doc.insert(Node.union([base, row.less()]))
        edges = evaluate(doc).select(
            fused,
            Selector.of(
                NamePat.of_kind(EntityKind.Edge).seg(
                    SegPat.tag(SegTag.From).of([NamePat.any().node(base)])
                )
            ),
        )
        self.assertEqual(len(edges), 12)
        part = doc.insert(Node.fillet(fused, Formula.length_in(self.R, m), edges))

        releases = doc.insert(Node.releases(part, pull))
        (pieces,) = doc.measure([MeasurePrimitive.solids(part)]).outputs
        one = doc.insert(Node.assertion(pieces, AssertionRelation.Equal, Formula.count(1)))
        return doc, part, (drafted, releases, one)

    def volume(self, fins):
        """The rounded plate (the Steiner form of its core box), and
        each fin's section `s` above the plate, `(w - 2ts)(d - 2ts)`,
        over its height."""
        r, t = self.R, math.tan(math.radians(self.DRAFT))
        x, y, z = (side - 2 * r for side in (3, 1, 0.25))
        plate = (
            x * y * z
            + 2 * r * (x * y + y * z + z * x)
            + math.pi * r**2 * (x + y + z)
            + 4 / 3 * math.pi * r**3
        )
        w, d, h = 0.1875, 0.75, 0.75
        return plate + fins * (w * d * h - t * (w + d) * h**2 + 4 / 3 * t**2 * h**3)

    def test_each_fin_count_matches_the_scene_oracle(self):
        doc, part, claims = self.build()
        for fins in (5, 7, 9):
            with self.subTest(fins=fins):
                doc.apply(DocEdit.set_var_value(VarName("fins"), FreeValue.count(fins)))
                self.assertAlmostEqual(volume_of(doc, part), self.volume(fins), delta=1e-9)
                ev = evaluate(doc)
                self.assertEqual([ev.value(c).assertion().holds for c in claims], [True] * 3)

    def test_a_slight_draft_and_an_undercut_violate_one_claim_each(self):
        doc, _part, claims = self.build()

        def drafted_by(degrees):
            doc.apply(DocEdit.set_var_value(VarName("draft"), FreeValue.angle(degrees * deg)))
            ev = evaluate(doc)
            return [ev.value(claim).assertion() for claim in claims]

        slight = drafted_by(1)
        self.assertEqual([claim.holds for claim in slight], [False, True, True])
        self.assertAlmostEqual(slight[0].short.lean.radians, math.radians(1), delta=1e-12)
        overhung = drafted_by(-self.DRAFT)
        self.assertEqual([claim.holds for claim in overhung], [True, False, True])
        # The line leaves the plate's top beside a fin, and meets the
        # fin's wall where its lean has come as far out as the line is.
        undercut = overhung[1].undercut
        x, y, z = (c.meters for c in undercut.start)
        along = abs((x - 0.34375 + 0.3125 / 2) % 0.3125 - 0.3125 / 2)
        out = max(along - 0.1875 / 2, abs(y - 0.5) - 0.75 / 2)
        lean = math.tan(math.radians(self.DRAFT))
        self.assertAlmostEqual(z, 0.25, delta=1e-12)
        self.assertGreater(out, 0)
        self.assertAlmostEqual(out, undercut.gap.meters * lean, delta=1e-12)


class TestImpeller(unittest.TestCase):
    """Tour scenes `impeller6/8/12` (demos/tour/src/impeller.rs): a
    round hub, and one blade rung about the hub's axis, the count and
    the step both reading `blades`. The ring turns about the axis of the
    hub's wall."""

    R, H = 1.0, 0.75
    ROOT, TIP, HALF, Z = 0.85, 2.4, 0.11, (0.15, 0.6)

    def build(self):
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("blades"), FreeVar.count(6)))
        hub = rod(doc, 0, 0, self.R, (0, self.H))
        blade = slab(doc, (self.ROOT, self.TIP), (-self.HALF, self.HALF), self.Z, on=hub)
        wall = evaluate(doc).select_where(
            hub,
            Selector.of(NamePat.of_kind(EntityKind.Face)),
            [GeomPred.surface_kind(SurfaceKind.Cylinder)],
        )[0]
        ring = doc.bolt_circle(
            doc.parse_formula("blades"), blade, doc.space(hub), PoseDef.axis(hub, wall)
        )
        return doc, doc.insert(Node.union([hub, ring.less()]))

    def test_each_blade_count_matches_the_scene_oracle(self):
        """The hub's cylinder, and the strip each blade adds from the
        hub's circle out to its tip."""
        doc, solid = self.build()
        r, t = self.R, self.HALF
        in_the_hub = t * math.sqrt(r * r - t * t) + r * r * math.asin(t / r)
        blade = (2 * t * self.TIP - in_the_hub) * (self.Z[1] - self.Z[0])
        for blades in (6, 8, 12):
            with self.subTest(blades=blades):
                doc.apply(DocEdit.set_var_value(VarName("blades"), FreeValue.count(blades)))
                self.assertAlmostEqual(
                    volume_of(doc, solid),
                    math.pi * r * r * self.H + blades * blade,
                    delta=1e-9,
                )


class TestHeatsinkFins(unittest.TestCase):
    """The structural half of `heatsink5/7/9`, said structurally —
    the Python twin of corpus document `heat_sink_fins`.

    ONE row carries the whole fin family — a placement under the index
    `k = index(fins)`, `fins` the document parameter — fused by one
    union, and 5 -> 7 -> 9 is ONE `define_var` edit each.

    The BASE and the draft deliberately stay out, so this document says
    exactly what the row buys and no more.
    """

    #: `heat_sink`'s own constants: footprint 0.1875 x 0.75, extruded
    #: 0.8125, pitch 0.3125 — leaving 0.125 of
    #: clear air between neighbours, which is the clearance the
    #: disjointness certificate needs.
    FIN_VOLUME = 0.1875 * 0.75 * 0.8125
    FIN_AREA = 2 * 0.140625 + 2 * (0.1875 + 0.75) * 0.8125

    def build(self):
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("fins"), FreeVar.count(5)))
        profile = doc.insert(
            Node.polygon(
                [
                    (Formula.length_in(0.25, m), Formula.length_in(0.125, m)),
                    (Formula.length_in(0.4375, m), Formula.length_in(0.125, m)),
                    (Formula.length_in(0.4375, m), Formula.length_in(0.875, m)),
                    (Formula.length_in(0.25, m), Formula.length_in(0.875, m)),
                ],
            )
        )
        fin = doc.insert(Node.extrude(profile, Formula.length_in(0.8125, m)))
        row = doc.linear_pattern(
            doc.parse_formula("fins"),
            fin,
            doc.space(fin),
            [("x", Formula.length_in(0.3125, m))],
        )
        fins = doc.insert(Node.union(row), label="fins")
        return doc, row, fins

    def test_one_param_edit_recounts_the_whole_fin_family(self):
        doc, _row, fins = self.build()
        for count in (5, 7, 9):
            with self.subTest(fins=count):
                doc.apply(DocEdit.define_var(VarName("fins"), FreeVar.count(count)))
                ev = evaluate(doc)
                self.assertTrue(ev.succeeded(fins))
                body = ev.value(fins).body()
                body.validate()
                mass = pinned(body)
                # The corpus pins, exactly: both oracles are dyadic, so
                # the comparison is `==`, not a tolerance.
                self.assertEqual(mass.volume, count * self.FIN_VOLUME)
                self.assertEqual(mass.surface_area, count * self.FIN_AREA)

    def test_the_fin_family_is_one_row_fused_into_one_body(self):
        doc, row, fins = self.build()
        ev = evaluate(doc)
        # The row answers the plural family, and its union one body.
        self.assertEqual(ev.value(row).kind, "family")
        self.assertEqual(len(ev.value(row).bodies()), 5)
        self.assertEqual(ev.value(fins).kind, "boolean")
        self.assertEqual(len(ev.value(fins).bodies()), 1)


class TestSoapdish(unittest.TestCase):
    """Tour scene `soapdish` (demos/tour/src/soapdish.rs), a slotted
    plate with a grid of pegs.

    The pegs are the scene's own grid, over the same two counts. The
    slots are written out one by one, at numbers worked out here, where
    the scene repeats one loop inside the profile: Python has no door
    for that
    (`work/pydoor/python-writes-each-k-around-a-loop-or-a-run.md`). So
    the slots do not follow an edit to `slots`, as the scene's do, and
    each pair of counts is a document of its own."""

    LENGTH, WIDTH, THICKNESS = 110.0, 75.0, 4.0
    SLOT, RIM = 5.0, 8.0
    PEG, PEG_HEIGHT = 5.0, 6.0

    def slot(self, x):
        """One slot about the line at `x`, a tangent half-circle at each
        end."""
        left, right = (x - self.SLOT / 2) * mm, (x + self.SLOT / 2) * mm
        low = (self.RIM + self.SLOT / 2) * mm
        high = (self.WIDTH - self.RIM - self.SLOT / 2) * mm
        return (
            start((right, low))
            .line_to((right, high))
            .tangent()
            .arc_to(End((left, high)))
            .tangent()
            .line_to((left, low))
            .tangent()
            .arc_to(End(Start.arrives_tangent()))
        )

    def build(self, slots, rows):
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("slots"), FreeVar.count(slots)))
        doc.apply(DocEdit.declare_var(VarName("rows"), FreeVar.count(rows)))
        doc.apply(
            DocEdit.declare_var(
                VarName("pitch"),
                VarDecl.defined(
                    doc.parse_formula(f"{self.LENGTH + self.SLOT} mm / scalar(slots + 1)")
                ),
            )
        )
        pitch = (self.LENGTH + self.SLOT) / (slots + 1)
        outline = rectangle(
            (self.LENGTH / 2 * mm, self.WIDTH / 2 * mm), self.LENGTH * mm, self.WIDTH * mm
        )
        sketch = doc.insert(
            Node.profile([outline, *(self.slot(pitch * (k + 1) - self.SLOT / 2) for k in range(slots))])
        )
        plate = doc.insert(Node.extrude(sketch, -self.THICKNESS * mm))

        row_pitch = doc.parse_formula(f"{self.WIDTH} mm / scalar(rows)")
        centre = (
            doc.parse_formula(f"(pitch - {self.SLOT} mm) / 2"),
            doc.parse_formula(f"{self.WIDTH} mm / scalar(rows) / 2"),
        )
        foot = doc.insert(Node.profile(circle(centre, self.PEG / 2 * mm)))
        peg = doc.insert(Node.extrude(foot, self.PEG_HEIGHT * mm))
        pegs = doc.grid(
            (doc.parse_formula("slots + 1"), "x", doc.parse_formula("pitch")),
            (doc.parse_formula("rows"), "y", row_pitch),
            peg,
            doc.space(plate),
        )
        return doc, doc.insert(Node.union([plate, pegs.less()]))

    def test_the_dish_is_the_scenes_closed_form_in_its_two_counts(self):
        def disc(d):
            return math.pi * d**2 / 4

        cut = self.SLOT * (self.WIDTH - 2 * self.RIM - self.SLOT) + disc(self.SLOT)
        # The scene's own counts, and a cheaper pair that moves both.
        for slots, rows in ((4, 2), (2, 3)):
            with self.subTest(slots=slots, rows=rows):
                doc, dish = self.build(slots, rows)
                pegs = (slots + 1) * rows
                want = (
                    self.THICKNESS * (self.LENGTH * self.WIDTH - slots * cut)
                    + pegs * self.PEG_HEIGHT * disc(self.PEG)
                ) * 1e-9
                ev = evaluate(doc)
                body = ev.value(dish).body()
                body.validate()
                self.assertAlmostEqual(pinned(body).volume / want, 1.0, delta=1e-9)
                self.assertEqual(len(ev.all_faces(dish)), 6 + 4 * slots + 3 * pegs)


class TestPlateParam(unittest.TestCase):
    """Audit gap G10, CLOSED (R1-PARAMS): named document parameters.

    The corpus' parametric flagship `plate_param` — a plate whose two
    hole radii are ONE `FreeVar` — driven from Python: the
    `define_var` edit is authored here with the bound
    `VarName`/`FreeVar` vocabulary, and the result is checked
    against the same analytic oracle the Rust acceptance rows assert
    (`crates/editor-core/tests/switch_plate_param.rs`).

    Stated honestly: the DOCUMENT arrives through the persistence
    door, because plate_param's profile (three loops, two of them
    circles) is still behind gaps G1 and G9. The fixture cannot rot —
    `crates/pncad/tests/all.rs` re-authors the scene façade-only and
    pins the saved text line for line (all but the snapshot's epsilon
    line, which CI's tolerance sweep varies by design)."""

    FIXTURE = (
        Path(__file__).resolve().parents[3]
        / "crates" / "pncad" / "tests" / "plate_param.pncad"
    )

    # Insert order: profile, plate, tab profile, tab, the tab's
    # placement against the plate, union, its world placement, measure,
    # assertion. The union is index 5 and not the last insert — the
    # fixture places it and carries the measurement pair so the READ
    # doors below have a document to read.
    PROFILE = 0
    UNION = 5
    PLACED = 6
    MEASURE = 7
    ASSERTION = 8

    def plate(self):
        doc = load(self.FIXTURE.read_text(encoding="utf-8"))
        return doc, doc.order()[self.UNION]

    # Plate + tab − their overlap − two cylinders of radius r: the
    # closed form the Rust rows assert, tab included.
    @staticmethod
    def oracle(r):
        return 4.0 * 2.0 * 0.5 + 1.0 * 0.75 * 0.25 - 0.5 * 0.25 * 0.25 \
            - 2.0 * math.pi * r * r * 0.5

    def test_one_param_edit_moves_both_holes_to_the_scene_oracle(self):
        for r in (0.25, 0.4):
            with self.subTest(hole_r=r):
                doc, solid = self.plate()
                doc.apply(
                    DocEdit.define_var(
                        VarName("hole_r"), FreeVar.length(r * m)
                    )
                )
                self.assertAlmostEqual(
                    volume_of(doc, solid), self.oracle(r), delta=1e-6
                )

    def test_the_value_door_moves_the_holes_and_keeps_the_declaration(self):
        """`set_var_value` is the SAFE spelling of a value change.

        `define_var` replaces the whole definition: passing it a
        `FreeVar` rebuilt from a dimension and a number replaces it,
        and any distribution the parameter carried (ERROR-DESIGN E1/E2)
        is deleted with no refusal. The value door carries the
        declaration forward instead — it names no declaration, so it
        cannot replace one. Python can now spell an annotation and read
        one back (`tests/test_distributions.py` pins the edge from both
        sides), which makes the deletion visible; it does not make it
        stop happening. Here the door is doing the ordinary job as
        well: the same oracle, through the other one."""
        for r in (0.25, 0.4):
            with self.subTest(hole_r=r):
                doc, solid = self.plate()
                doc.apply(
                    DocEdit.set_var_value(
                        VarName("hole_r"), FreeValue.length(r * m)
                    )
                )
                self.assertAlmostEqual(
                    volume_of(doc, solid), self.oracle(r), delta=1e-6
                )

    def test_the_value_door_refuses_typed(self):
        """Its two refusals, both typed: there is no declaration to
        carry forward, and a kind change is a redeclaration."""
        import pncad

        doc, _solid = self.plate()
        with self.assertRaises(pncad.EditError) as ctx:
            doc.apply(
                DocEdit.set_var_value(
                    VarName("never_declared"), FreeValue.length(1 * m)
                )
            )
        self.assertEqual(ctx.exception.variant, "unknown_var")
        with self.assertRaises(pncad.EditError) as ctx:
            doc.apply(
                DocEdit.set_var_value(
                    VarName("hole_r"), FreeValue.count(3)
                )
            )
        self.assertEqual(
            ctx.exception.variant, "var_value_kind_mismatch"
        )

    def test_the_edit_is_legal_at_rest_and_replay_refuses_r_zero(self):
        """The acceptance suite's deliberate asymmetry: `define_var`
        itself applies cleanly even for a refusing value — the refusal
        belongs to REPLAY, which names the profile node."""
        doc, solid = self.plate()
        doc.apply(
            DocEdit.define_var(VarName("hole_r"), FreeVar.length(0 * m))
        )
        ev = evaluate(doc)
        self.assertFalse(ev.succeeded(solid))
        profile = doc.order()[self.PROFILE]
        import pncad

        with self.assertRaises(pncad.EvaluationError) as ctx:
            ev.value(profile)
        self.assertEqual(ctx.exception.reason, "node_failed")
        self.assertEqual(ctx.exception.kind, "profile_replay")

    # The holes sit at x = 1.0 and x = 2.2 (see `plate_profile` in
    # crates/pncad/tests/all.rs), so the axis separation the fixture's
    # measure reports is exactly 1.2 — the number the SCENE was
    # authored with, not one read off a previous run.
    WEB_ORACLE = 2.2 - 1.0

    def test_a_measure_and_its_verdict_read_back_from_python(self):
        """The READ half of the measurement vocabulary (ERROR-DESIGN
        E3/E10), which is what the binding census says SHOULD ship:
        Python cannot author a measure (`B-MEASURES`), but it can read
        one — and its assertion's verdict — off any evaluation,
        including this document, which was authored elsewhere and
        crossed through the persistence door."""
        doc, _ = self.plate()
        ev = evaluate(doc)

        measurement = ev.value(doc.order()[self.MEASURE]).measure()
        self.assertEqual(measurement.dimension, "Length")
        # The scene's own oracle. The row this replaces asserted only
        # `value >= 0.0`, which the fixture satisfied VACUOUSLY: it was
        # measuring one hole's two wall halves against each other and
        # reporting 0.0. Pinning the number caught that.
        self.assertAlmostEqual(measurement.value, self.WEB_ORACLE, places=9)
        self.assertIsNotNone(measurement.length)
        self.assertAlmostEqual(
            measurement.length.in_unit(m), measurement.value, places=12
        )

        verdict = ev.value(doc.order()[self.ASSERTION]).assertion()
        self.assertEqual(verdict.status, "Holds")
        self.assertIs(verdict.holds, True)
        # The verdict reports the measure's OWN number, and its flag
        # agrees with the relation it claims to have decided.
        self.assertAlmostEqual(verdict.measured, measurement.value, places=12)
        self.assertIsNotNone(verdict.bound)
        self.assertGreaterEqual(verdict.measured, verdict.bound)
        self.assertIsNone(verdict.reason)

    def test_reading_a_verdict_changes_nothing(self):
        """E10's report-only rule, from the consumer's seat.

        The claim is not "reading is a pure getter" — that is true of
        every property and cannot fail. It is that the ASSERTION'S
        PRESENCE changes no outcome: delete it, and the document's
        product and its measured value are bit-identical. That is what
        a gating assertion would break, so this is the row that would
        go red if one ever appeared."""
        import pncad

        doc, solid = self.plate()
        ev = evaluate(doc)
        with_volume = pinned(ev.value(solid).body()).volume
        with_web = ev.value(doc.order()[self.MEASURE]).measure().value
        verdict = ev.value(doc.order()[self.ASSERTION]).assertion()
        self.assertEqual(verdict.status, "Holds")

        # The SAME document with the assertion deleted. `Doc.apply`
        # edits in place, so this is a second load of the fixture.
        without, _ = self.plate()
        without.apply(DocEdit.delete_node(without.order()[self.ASSERTION]))
        ev2 = evaluate(without)
        self.assertEqual(
            pinned(ev2.value(solid).body()).volume,
            with_volume,
            "an assertion is report-only: the product cannot see it",
        )
        self.assertEqual(
            ev2.value(without.order()[self.MEASURE]).measure().value,
            with_web,
            "an assertion is report-only: the measure cannot see it either",
        )

        # And asking a non-assertion for a verdict is a typed refusal,
        # not a guess.
        with self.assertRaises(pncad.EvaluationError) as ctx:
            ev.value(solid).assertion()
        self.assertEqual(ctx.exception.reason, "wrong_kind")
        with self.assertRaises(pncad.EvaluationError) as ctx:
            ev.value(solid).measure()
        self.assertEqual(ctx.exception.reason, "wrong_kind")


# ------------------------------------------------------------------
# The rows G1 unblocked (LIB-PYG1). Each rebuilds the scene from the
# PATHS lattice — the same verbs, the same authored numbers as the
# Rust source — and asserts the scene's own oracle.
# ------------------------------------------------------------------


def y_axis():
    """The profile's own +y through its origin, as a revolve's axis:
    a line in the profile's own coordinates, which cannot leave its
    plane.
    """
    return Pose2Def.moved("y")


class TestBracket(unittest.TestCase):
    """Tour scene `bracket` (demos/tour/src/bracket.rs, row 1): an L
    outline with one r = 0.5 inner fillet, extruded 0.75, as a
    document.

    The oracle is the scene's own: the L's area is 5, and rounding the
    reflex corner ADDS the region between the corner and the arc,
    r^2 - pi*r^2/4.

    `toward` rather than `angle(PI)`: only the ratio of the components
    carries meaning, so the unit ray is stored verbatim and the two
    trim vertices are exact — `sin(PI)` is 1.22e-16, and it would
    perturb both by an ulp."""

    CUT = 2.75

    @staticmethod
    def outline():
        return (
            start((0 * m, 0 * m))
            .line_to((3 * m, 0 * m))
            .line_to((3 * m, 1 * m))
            .toward(-1.0, 0.0)  # west, exactly
            .fillet(0.5 * m)
            .toward(0.0, 1.0)  # north, exactly
            .to((1 * m, 3 * m))  # the filleted side ends at its far vertex
            .line_to((0 * m, 3 * m))
            .line_to(Start)
        )

    def build(self):
        doc = Doc()
        bracket = doc.insert(
            Node.extrude(doc.insert(Node.profile(self.outline())), Formula.length_in(0.75, m))
        )
        return doc, bracket

    def test_bracket_matches_the_derived_closed_form(self):
        # Five sharp corners plus the arc's two tangent points; the
        # virtual corner at (1, 1) is never a vertex.
        self.assertEqual(self.outline().vertex_count, 7)
        doc, bracket = self.build()
        expected = 0.75 * (5.25 - math.pi / 16.0)
        self.assertAlmostEqual(volume_of(doc, bracket), expected, delta=1e-12)

    def test_the_trimmed_leg_ends_are_broken_by_name(self):
        """The scene's document: split across both legs at x + y = 2.75,
        keep the corner piece, chamfer its four cap chords by name.

        The split partitions the body (each offcut is a trapezoid prism
        of area (3 - 2.75) + 1/2) and names each cap chord by its ends,
        because the plane crosses each cap twice. Each chord's band is cut
        off where it meets the leg's two side walls, a unit apart at 45
        degrees, so the corner piece loses 4 * (d^2 / 2) * sqrt(2)
        (work/band/a-plane-plane-blend-cannot-end-at-an-unrequested-corner.md)."""
        doc, bracket = self.build()
        # The plane x + y = CUT, read off the bracket: the end face of
        # its x leg (x = 3, outward +x) spun 45 degrees about the
        # leg's corner edge along +z, through (3, 0), so its normal is
        # (1, 1, 0)/sqrt(2) and it lies on x + y = 3, then slid along
        # that normal back to the cut.
        ev = evaluate(doc)
        (end,) = [
            f
            for f in ev.all_faces(bracket)
            if ev.face_carrier_kind(bracket, f) == SurfaceKind.Plane
            and ev.face_frame(bracket, f).origin[0].meters == 3.0
        ]
        corner = own_frame(doc, bracket, (3.0, 0.0, 0.0), (3.0, 1.0, 0.0))
        spun = PoseDef.spin(PoseDef.plane(bracket, end), RoleRead(corner, "z"), 45 * deg)
        tool = PoseDef.slide(spun, RoleRead(spun, "normal"), (self.CUT - 3.0) / math.sqrt(2.0) * m)
        split = doc.insert(Node.split(bracket, tool))
        offcuts, corner = evaluate(doc).value(split).split()
        assert offcuts is not None and corner is not None

        whole = volume_of(doc, bracket)
        off = pinned(offcuts).volume
        kept = pinned(corner).volume
        self.assertAlmostEqual(off, 2 * 0.75 * ((3 - self.CUT) + 0.5), delta=1e-12)
        self.assertAlmostEqual(off + kept, whole, delta=1e-12)

        # The lower half's own chords: a name tells apart only what its
        # variable holds, so the half is said by the read selected in.
        chords = evaluate(doc).select(
            doc.output(split, 1),
            Selector.of(
                NamePat.of_kind(EntityKind.Edge).path(
                    [SegPat.tag(SegTag.SectionEdge), SegPat.tag(SegTag.Fragment)]
                )
            ),
        )
        self.assertEqual(len(chords), 4, "two legs x two caps, each chord named by its ends")

        broken = doc.insert(Node.chamfer(doc.output(split, 1), Formula.length_in(0.1, m), chords))
        self.assertAlmostEqual(volume_of(doc, broken), kept - 4 * (0.1**2 / 2) * math.sqrt(2), delta=1e-12)


class TestVase(unittest.TestCase):
    """Tour scene `vase` (demos/tour/src/bodies.rs, row 4): a belly arc
    bound by a via point, revolved fully about the world y axis.

    Oracle, derived (the Rust scene asserts none): the belly runs on
    the circle of radius 1.3 centred at (0, 0.8) — on the axis — so
    the solid of revolution is pi * integral of x(y)^2 dy, which comes
    out at exactly 2.939 pi."""

    def test_vase_matches_the_derived_closed_form(self):
        outline = (
            start((0 * m, 0 * m))
            .line_to((1.2 * m, 0 * m))
            .line_to((1.2 * m, 0.3 * m))
            .arc_to(Via((1.3 * m, 0.8 * m), (0.5 * m, 2.0 * m)))
            .line_to((0.9 * m, 2.5 * m))
            .line_to((0 * m, 2.5 * m))
            .line_to(Start)
        )
        doc = Doc()
        vase = doc.insert(
            Node.revolve(
                doc.insert(Node.profile(outline)),
                y_axis(),
                Formula.angle_in(360, deg),
            )
        )
        self.assertAlmostEqual(volume_of(doc, vase), 2.939 * math.pi, delta=1e-12)


class TestSheave(unittest.TestCase):
    """Tour scene `sheave` (demos/tour/src/bodies.rs, row 5): a grooved
    pulley — planes, cylinders, two cone shoulders and one torus
    groove — revolved fully about the world y axis. The Rust scene's
    own closed form is asserted verbatim.

    Its STRUCTURAL oracle is not: the scene also names its surface
    census (one torus, two cones), and this row does not count them.
    The volume is what it checks. (Both doors that would — the
    selector's `surface_kind` filter and the mesh's per-face patches —
    have since been bound, by LIB-PYSEL and LIB-G11; asserting a
    surface census here is work this row has not done, not work the
    surface cannot express.)"""

    def test_sheave_matches_the_scene_oracle(self):
        tip = start((0.4 * m, 0 * m))
        for x, y in [(0.9, 0.0), (0.9, 0.25), (1.6, 0.25), (1.6, 0.0),
                     (2.0, 0.0), (2.1, 0.2)]:
            tip = tip.line_to((x * m, y * m))
        tip = tip.arc_to(Via((1.8 * m, 0.5 * m), (2.1 * m, 0.8 * m)))  # groove
        for x, y in [(2.0, 1.0), (1.6, 1.0), (1.6, 0.75), (0.9, 0.75),
                     (0.9, 1.0), (0.4, 1.0)]:
            tip = tip.line_to((x * m, y * m))
        outline = tip.line_to(Start)

        doc = Doc()
        sheave = doc.insert(
            Node.revolve(
                doc.insert(Node.profile(outline)),
                y_axis(),
                Formula.angle_in(360, deg),
            )
        )
        expected = 2.0 * (1997.0 / 1200.0) * math.pi - 0.189 * math.pi * math.pi
        volume = volume_of(doc, sheave)
        self.assertLess(abs((volume - expected) / expected), 1e-12)


class TestBossplate(unittest.TestCase):
    """Tour scene `bossplate` (demos/tour/src/bossplate.rs, row 17): a
    plate fused with a round boss whose rim is THREE arcs.

    The three-arc rim is the scene's point (the seam is three walls,
    not two), and it is `circle_split` — the declared-subdivision
    carrier — not the `circle` primitive, whose private lowering is
    two semicircles. The Rust scene's closed form is asserted
    verbatim, and its three-seam-arc census is not: the vertex count
    of the authored loop is checked instead, which is where the claim
    is actually made."""

    def test_bossplate_matches_the_scene_oracle(self):
        doc = Doc()
        plate_outline = (
            start((0 * m, 0 * m))
            .line_to((4 * m, 0 * m))
            .line_to((4 * m, 4 * m))
            .line_to((0 * m, 4 * m))
            .line_to(Start)
        )
        plate = doc.insert(
            Node.extrude(doc.insert(Node.profile(plate_outline)), Formula.length_in(1.0, m))
        )
        boss_outline = circle_split((2 * m, 2 * m), 0.5 * m, 3, 0 * rad)
        self.assertEqual(boss_outline.vertex_count, 3, "three arcs, three walls")
        boss = doc.insert(
            Node.extrude(doc.insert(Node.profile(boss_outline)), Formula.length_in(1.2, m))
        )
        boss = against(doc, plate, boss, 0.4)
        fused = doc.insert(Node.union([plate, boss]))

        expected = 16.0 + math.pi * 0.25 * 0.6
        self.assertAlmostEqual(volume_of(doc, fused), expected, delta=1e-6)


class TestSnowman(unittest.TestCase):
    """Tour scene `snowman` (demos/tour/src/snowman.rs, row 18): two
    coaxial balls, each a full revolve of a semicircle, under union,
    subtract and intersect, and the union's waist rolled into a torus
    band at r = 0.05.

    Every oracle is the scene's own closed form: spherical caps cut by
    the radical plane for the three booleans, and the union plus the
    band's Pappus delta-V for the fillet.

    The waist is said by description, as the scene says it: the union's
    concave edge."""

    R1: ClassVar[float] = 0.3
    R2: ClassVar[float] = 0.2
    D: ClassVar[float] = 0.4
    ROLL: ClassVar[float] = 0.05
    SLACK: ClassVar[float] = 1e-12

    def ball(self, doc, axis, r, y):
        semicircle = (
            start((0 * m, (y - r) * m))
            .arc_to(Center(c=(0 * m, y * m), winding=ArcSweep.Ccw, p=(0 * m, (y + r) * m)))
            .line_to(Start)
        )
        profile = doc.insert(Node.profile(semicircle))
        return doc.insert(Node.revolve(profile, axis, Formula.angle_in(2 * math.pi, rad)))

    def waist_height(self):
        return (self.D**2 + self.R1**2 - self.R2**2) / (2 * self.D)

    def lens_volume(self):
        def cap(r, h):
            return math.pi * h * h * (3 * r - h) / 3

        x = self.waist_height()
        return cap(self.R1, self.R1 - x) + cap(self.R2, self.R2 - (self.D - x))

    def roll_centre(self):
        y = ((self.R1 + self.ROLL) ** 2 - (self.R2 + self.ROLL) ** 2 + self.D**2) / (2 * self.D)
        return (math.sqrt((self.R1 + self.ROLL) ** 2 - y * y), y)

    def band_delta_v(self):
        """The scene's `band_delta_v`: Pappus over the meridian section
        between the two spheres' arcs and the rolling ball's, as
        `pi * (closed integral of rho^2 dy)` along its three arcs."""

        def arc(c, s, p, q):
            a = c[0]

            def f(t):
                return (
                    a * a * s * math.sin(t)
                    + a * s * s * (t + math.sin(t) * math.cos(t))
                    + s**3 * (math.sin(t) - math.sin(t) ** 3 / 3)
                )

            t0 = math.atan2(p[1] - c[1], p[0] - c[0])
            dt = math.atan2(q[1] - c[1], q[0] - c[0]) - t0
            if dt > math.pi:
                dt -= 2 * math.pi
            elif dt <= -math.pi:
                dt += 2 * math.pi
            return f(t0 + dt) - f(t0)

        r1, r2, d, s = self.R1, self.R2, self.D, self.ROLL
        x = self.waist_height()
        waist = (math.sqrt(r1 * r1 - x * x), x)
        c = self.roll_centre()
        t1 = (c[0] * r1 / (r1 + s), c[1] * r1 / (r1 + s))
        t2 = (c[0] * r2 / (r2 + s), d + (c[1] - d) * r2 / (r2 + s))
        return math.pi * (arc((0, 0), r1, waist, t1) + arc(c, s, t1, t2) + arc((0, d), r2, t2, waist))

    def assert_volume(self, ev, node, expected):
        body = ev.value(node).body()
        body.validate()
        volume = pinned(body).volume
        self.assertLess(abs(volume - expected) / expected, self.SLACK, f"{volume} against {expected}")

    def test_the_snowman_meets_its_closed_forms(self):
        doc = Doc()
        axis = y_axis()
        bottom = self.ball(doc, axis, self.R1, 0.0)
        head = self.ball(doc, axis, self.R2, self.D)
        # A revolve defines its body and its axis: each read names the
        # body. The head joins the bottom ball's coordinates on its own
        # axis, where it was drawn.
        a = doc.output(bottom, 0)
        b = joined(doc, bottom, doc.output(head, 0), Frame.translation((0 * m, 0 * m, 0 * m)))
        union = doc.insert(Node.union([a, b]))
        bitten = doc.insert(Node.subtract(a, b))
        lens = doc.insert(Node.intersect([a, b]))

        ev = evaluate(doc)
        va = 4 / 3 * math.pi * self.R1**3
        vb = 4 / 3 * math.pi * self.R2**3
        vl = self.lens_volume()
        self.assert_volume(ev, union, va + vb - vl)
        self.assert_volume(ev, bitten, va - vl)
        self.assert_volume(ev, lens, vl)

        edges = Selector.of(NamePat.of_kind(EntityKind.Edge))
        waist = ev.select_where(union, edges, [GeomPred.edge_turn(EdgeTurn.Concave)])
        self.assertEqual(len(waist), 1)
        # Every edge is the waist or a ball's own seam meridian, which is
        # smooth. A fillet leaves a smooth edge as it is, so a fillet of
        # them all rolls the waist and nothing more.
        every = ev.all_edges(union)
        self.assertEqual(len(every), 3)
        unsorted = doc.insert(Node.fillet(union, Formula.length_in(self.ROLL, m), every))
        rolled = doc.insert(Node.fillet(union, Formula.length_in(self.ROLL, m), waist))
        ev = evaluate(doc)
        for fillet in (unsorted, rolled):
            self.assert_volume(ev, fillet, va + vb - vl + self.band_delta_v())
        self.assertEqual(len(ev.all_faces(rolled)), len(ev.all_faces(union)) + 1)
        faces = Selector.of(NamePat.of_kind(EntityKind.Face))
        bands = ev.select_where(rolled, faces, [GeomPred.surface_kind(SurfaceKind.Torus)])
        self.assertEqual(len(bands), 1)
        pose = ev.face_frame(rolled, bands[0])
        ox, oy, oz = (c.meters for c in pose.origin)
        # The band's centre, at height `oy` on the axis, sits off it by at
        # most an ulp of `|oy|`: the profile's own y axis is exact.
        off = sys.float_info.epsilon * max(abs(oy), 1.0)
        for c in (ox, oz):
            self.assertAlmostEqual(c, 0.0, delta=off, msg="the band is centred on the axis")
        self.assertAlmostEqual(oy, self.roll_centre()[1], delta=1e-12)
        # The axis's direction is the profile's y axis, each component
        # within an ulp of 1.
        for got, want in zip((pose.axis[0], abs(pose.axis[1]), pose.axis[2]), (0.0, 1.0, 0.0), strict=True):
            self.assertAlmostEqual(got, want, delta=sys.float_info.epsilon)


# ------------------------------------------------------------------
# The rows LIB-PYG23A unblocked: G3 (non-xy sketch planes) entirely,
# and G2's LOFT half. Each rebuilds the scene from the same authored
# numbers as the Rust source and asserts the scene's own oracle.
# ------------------------------------------------------------------

# demos/tour/src/skinned.rs::PRISM_SQUARE / PRISM_TRAPEZOID, verbatim.
PRISM_SQUARE = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
PRISM_TRAPEZOID = [(-1.375, -1.0), (1.375, -1.0), (1.0, 1.0), (-1.0, 1.0)]


def prism_loft(doc, heights):
    """The square/trapezoid/square stack both loft scenes share, at
    `heights`, skinned at v-degree 2.

    Each later section's station is a slide up the first section's own
    z, so the spacing IS the three heights — which is exactly how the
    Rust scenes differ from one another."""
    # `strict=True`: a `heights` of the wrong length is a caller error, not a
    # shorter loft. Without it this helper would silently skin fewer sections
    # than the profile list names and every assertion below would still pass,
    # on a solid nobody asked for.
    sections = [
        (doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in pts])), z)
        for pts, z in zip([PRISM_SQUARE, PRISM_TRAPEZOID, PRISM_SQUARE], heights, strict=True)
    ]
    return doc.insert(Node.loft(*stacked(sections), LoftMatch.in_order(), Formula.count(2)))


def stacked(sections):
    """`(first, then)` for a loft through `(profile, height)` sections:
    each later section slid up the first's own z by its height above
    the first."""
    (first, z0), rest = sections[0], sections[1:]
    return first, [(p, [StationMove.slide("z", Formula.length_in(z - z0, m))]) for p, z in rest]


class TestLoftPrism(unittest.TestCase):
    """Tour scene `loft_prism` (demos/tour/src/skinned.rs, row 19; the
    document twin is editor-core/tests/corpus/loft_prism.rs): three
    polyline quad sections — squares at z = 0 and z = 2, a trapezoid at
    z = 1 — skinned at v-degree 2. The middle section is not an affine
    image of the squares, so the four walls are genuinely curved."""

    def test_loft_prism_matches_the_derived_closed_form(self):
        # The scene's own derivation: the degree-2 skin through
        # sections at (0, 1/2, 1) is the quadratic Lagrange
        # interpolant, corner paths S + lambda(v)*D with
        # lambda = 4v(1-v), z = 2v exactly, each slice a trapezoid of
        # area 4 + 2*d*lambda (d = 0.375) -> V = 8 + 8d/3 = 9 exactly.
        doc = Doc()
        prism = prism_loft(doc, [0.0, 1.0, 2.0])

        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(prism), "the loft evaluated")
        body = ev.value(prism).body()
        body.validate()
        props = pinned(body)
        # The Rust acceptance row's bracket (sweep/tests/
        # m6_loft_body.rs): a quadrature enclosure is not a closed
        # form, so 9 must lie inside the CERTIFIED pad, and the pad
        # must stay tight.
        self.assertLessEqual(abs(props.volume - 9.0), props.volume_pad + 1e-9)
        self.assertLess(props.volume_pad, 1e-6, "the exact per-span lane is tight")

    def test_the_v_degree_is_a_count_the_kernel_checks(self):
        """`1 <= v_degree <= len(profiles) - 1` is the kernel's rule,
        not the binding's: nothing is pre-checked here, and the degree
        is a value, so degree 3 through three sections is admitted and
        refused when the loft evaluates (`count_out_of_range`)."""
        doc = Doc()
        sections = [
            (doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in PRISM_SQUARE])), z)
            for z in (0.0, 1.0, 2.0)
        ]
        loft = doc.insert(Node.loft(*stacked(sections), LoftMatch.in_order(), Formula.count(3)))
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(loft)
        self.assertEqual(caught.exception.kind, "count_out_of_range")


class TestTheVDegreeParamBinding(unittest.TestCase):
    """`bind_v_degree_param` — the loft's own structural slot, bound.

    `TestLoftPrism`'s scene twice over, because the degree is what the
    scene is FOR: the same three sections skinned at degree 2 enclose
    9 m^3 (the quadratic Lagrange interpolant through the trapezoid),
    and at degree 1 they enclose 8.75 — two prismatoids ruled straight
    between consecutive sections, whose slice area is linear in the
    span parameter, giving 2 * (4 + 4.75) / 2 per span. So the
    parameter is not a round trip through a slot: moving it moves a
    measured quantity by a quarter of a cubic metre."""

    DEGREE_2 = 9.0
    DEGREE_1 = 8.75

    def volume(self, doc, node):
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(node), "the loft evaluated")
        return pinned(ev.value(node).body())

    def test_one_define_var_moves_the_skin(self):
        doc = Doc()
        prism = prism_loft(doc, [0.0, 1.0, 2.0])
        doc.apply(DocEdit.declare_var(VarName("skin"), FreeVar.count(2)))
        doc.apply(DocEdit.bind_v_degree_param(prism, VarName("skin")))

        bound = self.volume(doc, prism)
        self.assertLessEqual(
            abs(bound.volume - self.DEGREE_2), bound.volume_pad + 1e-9
        )

        # The whole point: ONE edit, and the solid is a different
        # solid. A literal degree would have been a re-authoring.
        doc.apply(DocEdit.define_var(VarName("skin"), FreeVar.count(1)))
        ruled = self.volume(doc, prism)
        self.assertLessEqual(
            abs(ruled.volume - self.DEGREE_1), ruled.volume_pad + 1e-9
        )
        self.assertLess(ruled.volume, bound.volume - 0.2)

    def test_the_kernel_still_checks_the_value(self):
        """Binding moves WHERE the degree comes from, not what the
        kernel will accept: degree 3 through three sections refuses at
        evaluation, bound exactly as it does literal."""
        doc = Doc()
        prism = prism_loft(doc, [0.0, 1.0, 2.0])
        doc.apply(DocEdit.declare_var(VarName("skin"), FreeVar.count(2)))
        doc.apply(DocEdit.bind_v_degree_param(prism, VarName("skin")))
        doc.apply(DocEdit.define_var(VarName("skin"), FreeVar.count(3)))
        self.assertFalse(evaluate(doc).succeeded(prism))

    def test_the_door_names_its_own_slot(self):
        """The v-degree door aimed at a node that has no skin says
        which slot it went looking for."""
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("skin"), FreeVar.count(2)))
        box = doc.insert(
            Node.extrude(
                doc.insert(
                    Node.polygon(
                        [(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in PRISM_SQUARE],
                    )
                ),
                Formula.length_in(1, m),
            )
        )
        with self.assertRaises(EditError) as absent:
            doc.apply(DocEdit.bind_v_degree_param(box, VarName("skin")))
        self.assertEqual(absent.exception.variant, "unknown_slot")
        self.assertEqual(absent.exception.slot, "v_degree")

class TestNonuniformLoft(unittest.TestCase):
    """Tour scene `nonuniform_loft` (demos/tour/src/skinned.rs, row
    19): `loft_prism`'s OWN sections and height with only the middle
    placement moved — z = 0, 0.15, 2. The degree-2 skin interpolates
    through the crowded spacing and overshoots.

    READ-BACK RESIDUE, stated plainly (spec deliverable 3, MEASURED):
    the scene's actual subject is the v-parameterization the skin
    CHOSE, and the Rust scene asks the kernel for it
    (`sweep::loft_parameters`, LIB-U5) rather than deriving it. That
    door is NOT reachable from Python and binding it is not cheap: it
    takes `&[Section]` and `&[Affine3]` — kernel-level values with no
    Python vocabulary — and the document layer cannot supply them
    either, because a Loft node evaluates to a `Body` and drops
    `LoftGeometry::section_params` on the way out. So this row asserts
    the VOLUME oracle and pins `t` as the tour's own constant; the
    read-back stays a named residue, the m3 precedent from LIB-PYG1."""

    # demos/tour/src/skinned.rs::NONUNIFORM_T — the middle section's
    # v-parameter at this spacing,
    # (3*sqrt(29)/(3*sqrt(29) + sqrt(5701)) + 3/40)/2 to within an ulp:
    # the kernel's answer, which the Rust scene pins against
    # `loft_parameters`.
    NONUNIFORM_T = 0.12562684454950904

    def test_nonuniform_loft_matches_the_derived_closed_form(self):
        # V = 4H + dH/(3t(1-t)) = 8 + 0.25/(t(1-t)), H = 2, d = 0.375.
        t = self.NONUNIFORM_T
        expected = 8.0 + 0.25 / (t * (1.0 - t))
        self.assertAlmostEqual(expected, 10.275939648198, delta=1e-11)

        doc = Doc()
        loft = prism_loft(doc, [0.0, 0.15, 2.0])
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(loft), "the non-uniform loft evaluated")
        body = ev.value(loft).body()
        body.validate()
        props = pinned(body)
        # The scene's claim is "quadrature agrees at pad ~1e-13".
        self.assertLessEqual(abs(props.volume - expected), props.volume_pad + 1e-9)
        self.assertLess(props.volume_pad, 1e-6)

    def test_the_two_lofts_are_a_minimal_pair(self):
        """The scenes' whole point: same sections, same degree, same
        height — only the middle placement moves, and the volume
        moves with it."""
        doc = Doc()
        prism = prism_loft(doc, [0.0, 1.0, 2.0])
        skewed = prism_loft(doc, [0.0, 0.15, 2.0])
        ev = evaluate(doc)
        prism_v = pinned(ev.value(prism).body()).volume
        skewed_v = pinned(ev.value(skewed).body()).volume
        self.assertGreater(skewed_v, prism_v, "the crowded spacing overshoots")


# The letterform silhouette family (demos/tour/src/letterforms.rs): three
# letters drawn in one block, x in [0, 2], y in [0, 3], z in [0, 3],
# meeting on shared planes that the scene DECLARES.
H_LETTER = [
    (0.0, 0.0), (0.5, 0.0), (0.5, 1.25), (1.5, 1.25), (1.5, 0.0),
    (2.0, 0.0), (2.0, 3.0), (1.5, 3.0), (1.5, 1.75), (0.5, 1.75),
    (0.5, 3.0), (0.0, 3.0),
]
T_LETTER = [
    (1.25, 0.0), (1.75, 0.0), (1.75, 2.5), (3.0, 2.5),
    (3.0, 3.0), (0.0, 3.0), (0.0, 2.5), (1.25, 2.5),
]
# (z, x), counterclockwise; the right-opening notch makes the C.
C_LETTER = [
    (0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (2.5, 2.0),
    (2.5, 0.5), (0.5, 0.5), (0.5, 2.0), (0.0, 2.0),
]
V_2WAY = 17 / 4
V_3WAY = 11 / 4


# The letterforms' frames: a polygon drawn on its own xy and extruded
# up its own z stands on the yz frame extruding +x, and on the zx frame
# extruding +y, exactly as the captions say (the cyclic x->y->z->x).
YZ = axes_at((0.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
ZX = axes_at((0.0, 0.0, 0.0), (0.0, 0.0, 1.0), (1.0, 0.0, 0.0))


def letter(doc, poly, frame, distance, on=None):
    """One letterform prism: a polygon on its own xy, extruded up its
    own z, standing on `frame` — placed against `on` where it is
    combined with it, in the world where it stands alone; `None` is
    the prism in its own coordinates."""
    sketch = doc.insert(Node.polygon([(Formula.length_in(a, m), Formula.length_in(b, m)) for a, b in poly]))
    body = doc.insert(Node.extrude(sketch, Formula.length_in(distance, m)))
    if frame is None:
        return body
    if on is None:
        return placed(doc, body, frame)
    return joined(doc, on, body, frame)


def silhouette3(doc):
    """The 3-way solid, and the 2-way it is built from — ONE
    construction, because the Rust scenes are one too. The 3-way is
    C ∩ (H x T), the order the scene builds."""
    h = letter(doc, H_LETTER, None, 3.0)
    t = letter(doc, T_LETTER, YZ, 2.0, on=h)
    c = letter(doc, C_LETTER, ZX, 3.0, on=h)
    two = doc.insert(Node.intersect([h, t]))
    three = doc.insert(Node.intersect([c, two]))
    return two, three


class TestSilhouette(unittest.TestCase):
    """Tour scenes `silhouette` (row 31), `silhouette3` (row 32) and
    its three shadow stops (rows 33-35), demos/tour/src/letterforms.rs:
    one solid whose orthographic shadows are an H (down z), a T (down
    x) and a C (down y). The H is an xy sketch extruded +z, the T a yz
    sketch extruded +x, the C a zx sketch extruded +y — the audit's G3
    scene family, and the tour's first intersect-of-intersect.

    ROW SHARING, mirrored honestly: the three shadow stops are the
    SAME body as `silhouette3` viewed down a different axis
    (`three.body.clone()` in the Rust), so they are one construction
    here too. The sharing is true BY CONSTRUCTION — one node id, read
    three times — not by a discriminating assertion; there is no body
    identity surface in Python that could make it one."""

    def test_silhouette_matches_the_scene_oracle(self):
        doc = Doc()
        two, _ = silhouette3(doc)
        self.assertAlmostEqual(volume_of(doc, two), V_2WAY, delta=1e-9)

    def test_silhouette3_matches_the_scene_oracle(self):
        doc = Doc()
        _, three = silhouette3(doc)
        self.assertAlmostEqual(volume_of(doc, three), V_3WAY, delta=1e-9)

    def test_the_shadow_rows_read_row_32s_body(self):
        """Rows 33-35 flip because row 32's body is theirs: the
        shadows are a CAMERA, not a construction.

        What this row shows, exactly: each shadow stop resolves to the
        SAME node id, so re-reading it yields row 32's oracle. It is
        not a discriminating check — one node read three times cannot
        disagree with itself — and it is not meant to be. The sharing
        is a property of the construction above (one `three`, exactly
        as the Rust scene clones one body); this row pins that the
        thing being shared is the oracle-bearing body."""
        doc = Doc()
        _, three = silhouette3(doc)
        ev = evaluate(doc)
        shadows = {axis: three for axis in ("z", "x", "y")}
        self.assertEqual(set(shadows.values()), {three}, "one node, three stops")
        for axis, node in shadows.items():
            with self.subTest(shadow=axis):
                volume = pinned(ev.value(node).body()).volume
                self.assertAlmostEqual(volume, V_3WAY, delta=1e-9)


class TestARigidFrame(unittest.TestCase):
    """The letterforms' frames, apart from any scene."""

    def test_a_rigid_frame_does_not_change_the_measure(self):
        """The same prism standing on each frame has the same SOLID
        measure — a rigid frame moves a body, it does not reshape one.
        (Which face of the world it lands on is the silhouette family's
        job to pin: that scene's oracle only comes out if the T really
        stands on yz and the C really on zx.)"""
        rect = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]
        for name, frame in (("xy", None), ("yz", YZ), ("zx", ZX)):
            with self.subTest(frame=name):
                doc = Doc()
                prism = letter(doc, rect, frame, 3.0)
                self.assertAlmostEqual(volume_of(doc, prism), 6.0, delta=1e-12)


# ------------------------------------------------------------------
# The rows LIB-PYBUNDLE unblocked: G4 (fillet), G6 (split), G7 (rigid
# placement) and G9 (multi-loop profiles). Each rebuilds the scene
# from the same authored numbers as the Rust source and asserts the
# scene's own oracle.
# ------------------------------------------------------------------


def loop_of(points):
    """A closed polygonal loop through `points`, in metres — the
    Python spelling of the Rust façade's `authoring::polygon` door,
    said one leg at a time because the lattice is what Python binds."""
    chain = start((points[0][0] * m, points[0][1] * m))
    for x, y in points[1:]:
        chain = chain.line_to((x * m, y * m))
    return chain.line_to(Start)


class TestPlate(unittest.TestCase):
    """Tour scene `plate` (demos/tour/src/bodies.rs, row 3): a
    6 x 3 x 0.6 slab with two r = 0.7 through-holes — genus 2, and the
    first multi-loop profile Python can say.

    Oracle, derived (the Rust scene asserts none — the tour holds it
    to the generic ladder): the loops are a rectangle and two disjoint
    circles, so the area is 6*3 - 2*pi*0.7^2 and the prism is that
    times 0.6."""

    def test_plate_matches_the_derived_closed_form(self):
        doc = Doc()
        sketch = doc.insert(
            Node.profile(
                [
                    loop_of([(-3, -1.5), (3, -1.5), (3, 1.5), (-3, 1.5)]),
                    circle((-1.5 * m, 0 * m), 0.7 * m),
                    circle((1.5 * m, 0 * m), 0.7 * m),
                ],
            )
        )
        plate = doc.insert(Node.extrude(sketch, Formula.length_in(0.6, m)))
        expected = 0.6 * (6.0 * 3.0 - 2.0 * math.pi * 0.7 * 0.7)
        self.assertAlmostEqual(volume_of(doc, plate), expected, delta=1e-12)

    def test_the_loop_set_is_validated_kernel_side(self):
        """Nothing about the loop SET is pre-checked at the boundary.
        Circles that cross bound no region, and the refusal is the
        kernel's own profile validation reaching Python typed, when the
        profile evaluates: the edit door reads no value."""
        doc = Doc()
        profile = doc.insert(
            Node.profile(
                [circle((0 * m, 0 * m), 1 * m), circle((1 * m, 0 * m), 1 * m)],
            )
        )
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(profile)
        self.assertEqual(caught.exception.kind, "profile")
        self.assertEqual(caught.exception.inner_kind, "non_simple")

    def test_circles_apart_are_regions_of_one_profile(self):
        """Circles that stand apart, and one inside a hole, are one
        profile: one extrude builds a solid of each region."""
        doc = Doc()
        profile = doc.insert(
            Node.profile(
                [
                    circle((0 * m, 0 * m), 1 * m),
                    circle((5 * m, 0 * m), 3 * m),
                    circle((5 * m, 0 * m), 2 * m),
                    circle((5 * m, 0 * m), 1 * m),
                ],
            )
        )
        pegs = doc.insert(Node.extrude(profile, Formula.length_in(0.5, m)))
        self.assertAlmostEqual(
            volume_of(doc, pegs), 0.5 * math.pi * (1 + 9 - 4 + 1), delta=1e-9
        )


class TestAz(unittest.TestCase):
    """Tour scene `az` (demos/tour/src/az.rs, row 36): the A prism and
    the Z prism, drawn in one block, intersected across their flush
    contacts. The A's counter is a true inner loop, so the
    scene needed multi-loop profiles; its yz frame came with G3.

    The scene's own exact oracle: 38627/14336."""

    A_OUTLINE: ClassVar = [
        (0.0, 0.0), (0.625, 0.0), (0.8125, 1.0), (1.1875, 1.0),
        (1.375, 0.0), (2.0, 0.0), (1.125, 2.5), (0.875, 2.5),
    ]
    A_COUNTER: ClassVar = [(0.90625, 1.4375), (1.09375, 1.4375), (1.0, 2.0)]
    Z_OUTLINE: ClassVar = [
        (0.0, 0.0), (2.5, 0.0), (2.5, 0.4375), (0.75, 0.4375),
        (2.5, 1.5625), (2.5, 2.0), (0.0, 2.0), (0.0, 1.5625),
        (1.75, 1.5625), (0.0, 0.4375),
    ]

    def test_az_matches_the_scene_oracle(self):
        doc = Doc()
        a = doc.insert(
            Node.extrude(
                doc.insert(
                    Node.profile(
                        [loop_of(self.A_OUTLINE), loop_of(self.A_COUNTER)],
                    )
                ),
                Formula.length_in(2.0, m),
            )
        )
        z = doc.insert(
            Node.extrude(
                doc.insert(Node.profile(loop_of(self.Z_OUTLINE))),
                Formula.length_in(2.0, m),
            )
        )
        z = joined(doc, a, z, YZ)
        az = doc.insert(Node.intersect([a, z]))
        # demos/tour/src/az.rs::V_AZ, at the scene's own 1e-9 gate.
        self.assertAlmostEqual(volume_of(doc, az), 38627.0 / 14336.0, delta=1e-9)


class TestDiefillet(unittest.TestCase):
    """Tour scene `diefillet`, the `blank` stop (row 8): a unit cube
    with all twelve edges filleted at r = 0.12.

    The selection is not "every edge" — there is no such spelling —
    it is the twelve names `all_edges` materialized off THIS
    evaluation, stored into the recipe and frozen there.

    The scene's own closed form (demos/tour/src/diefillet.rs::
    blank_volume, and crates/sweep/tests/m5_pr12_die.rs) at its own
    relative 1e-9 gate."""

    L, R = 1.0, 0.12

    def build(self):
        doc = Doc()
        sq = doc.insert(
            Node.polygon(
                [
                    (Formula.length_in(0, m), Formula.length_in(0, m)),
                    (Formula.length_in(self.L, m), Formula.length_in(0, m)),
                    (Formula.length_in(self.L, m), Formula.length_in(self.L, m)),
                    (Formula.length_in(0, m), Formula.length_in(self.L, m)),
                ],
            )
        )
        cube = doc.insert(Node.extrude(sq, Formula.length_in(self.L, m)))
        return doc, cube

    def test_diefillet_matches_the_scene_oracle(self):
        doc, cube = self.build()
        edges = evaluate(doc).all_edges(cube)
        self.assertEqual(len(edges), 12)
        blank = doc.insert(Node.fillet(cube, Formula.length_in(self.R, m), edges))

        core = self.L - 2.0 * self.R
        want = (
            core ** 3
            + 6.0 * self.R * core ** 2
            + 12.0 * (math.pi * self.R * self.R / 4.0) * core
            + (4.0 / 3.0) * math.pi * self.R ** 3
        )
        self.assertAlmostEqual(volume_of(doc, blank), want, delta=1e-9 * want)

    def test_an_empty_selection_refuses_at_the_insert(self):
        """Not pre-checked at the boundary: a set of edges holds at
        least one name, and the edit door says so."""
        doc, cube = self.build()
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.fillet(cube, Formula.length_in(self.R, m), []))
        refusal = caught.exception
        self.assertEqual((refusal.variant, refusal.inner_variant), ("selection_shape", "name_count"))
        self.assertEqual(refusal.count, 0)

    def test_a_name_is_carried_not_composed(self):
        """The text is a TOKEN. Something that is not a name at all is
        a boundary ValueError — there is no name grammar in Python to
        half-parse."""
        _doc, cube = self.build()
        with self.assertRaises(ValueError):
            Node.fillet(cube, Formula.length_in(self.R, m), ["the top edge"])

    def test_the_selection_is_canonical_whatever_order_it_arrives_in(self):
        """`Node.fillet` goes through Rust's one construction door, so
        two recipes that select the same edges are bit-identical."""
        doc, cube = self.build()
        edges = evaluate(doc).all_edges(cube)
        # `bit_eq` compares identity as well as recipe, so the two
        # spellings are authored as the SAME part — which is what the
        # labelled constructor says. The claim under test is about the
        # SELECTION being canonical, not about two parts colliding.
        forward = Doc(seed="canonical-fillet-selection")
        backward = Doc(seed="canonical-fillet-selection")
        for target, order in ((forward, edges), (backward, list(reversed(edges)))):
            sq = target.insert(
                Node.polygon(
                    [
                        (Formula.length_in(0, m), Formula.length_in(0, m)),
                        (Formula.length_in(self.L, m), Formula.length_in(0, m)),
                        (Formula.length_in(self.L, m), Formula.length_in(self.L, m)),
                        (Formula.length_in(0, m), Formula.length_in(self.L, m)),
                    ],
                    # The frame goes in the document being BUILT, not
                    # the one the edge names were read from.
                )
            )
            solid = target.insert(Node.extrude(sq, Formula.length_in(self.L, m)))
            target.insert(Node.fillet(solid, Formula.length_in(self.R, m), order))
        self.assertTrue(forward.bit_eq(backward))


class TestDiechamfer(unittest.TestCase):
    """Tour scenes `spacer` (row 2) and `diechamfer` (rows 11, 12),
    through the recipe door LIB-G16 opened: a unit cube with all
    twelve edges CHAMFERED at an equal setback.

    What this row is evidence of is the audit's own complaint. Before
    `Node.chamfer` the scenes had to take the body out of the
    document, call `chamfer_edges` beside it with ARENA keys, and hand
    back something the document could not name. Here the selection is
    the twelve names `all_edges` materialized off this evaluation —
    the same text `Node.fillet` takes — and the result is a node with
    a stable name of its own.

    The oracle is derived, not measured: a cube of side L chamfered at
    setback d is the cube cut by twelve edge planes and eight corner
    patches, which integrates to

        V = L**3 - 6*L*d**2 + (16/3)*d**3

    (`crates/editor-core/tests/lib_g16_chamfer_node.rs` carries the
    derivation and meters the surface area too)."""

    # `demos/tour/src/diefillet.rs`: L and the blend size the
    # chamfered pair sets as its SETBACK, so this IS the scene.
    L, D = 1.0, 0.12

    def build(self):
        doc = Doc()
        sq = doc.insert(
            Node.polygon(
                [
                    (Formula.length_in(0, m), Formula.length_in(0, m)),
                    (Formula.length_in(self.L, m), Formula.length_in(0, m)),
                    (Formula.length_in(self.L, m), Formula.length_in(self.L, m)),
                    (Formula.length_in(0, m), Formula.length_in(self.L, m)),
                ],
            )
        )
        cube = doc.insert(Node.extrude(sq, Formula.length_in(self.L, m)))
        return doc, cube

    def test_the_chamfered_cube_matches_the_derived_closed_form(self):
        doc, cube = self.build()
        edges = evaluate(doc).all_edges(cube)
        self.assertEqual(len(edges), 12)
        blank = doc.insert(Node.chamfer(cube, Formula.length_in(self.D, m), edges))
        want = self.L ** 3 - 6.0 * self.L * self.D ** 2 + (16.0 / 3.0) * self.D ** 3
        self.assertAlmostEqual(volume_of(doc, blank), want, delta=1e-9 * want)

    def test_the_chamfer_removes_more_than_the_fillet_of_the_same_size(self):
        """The twin recipes differ in one node kind, and the geometry
        says so: the flat strip cuts the corner the rolling ball rides
        around."""
        doc, cube = self.build()
        edges = evaluate(doc).all_edges(cube)
        ch = doc.insert(Node.chamfer(cube, Formula.length_in(self.D, m), edges))
        fi = doc.insert(Node.fillet(cube, Formula.length_in(self.D, m), edges))
        self.assertLess(volume_of(doc, ch), volume_of(doc, fi))

    def test_the_chamfered_body_carries_names_of_its_own(self):
        """The half `chamfer_edges` beside a document could never
        give: the result is a NODE, so its faces have stable names and
        a downstream selection can reach them."""
        doc, cube = self.build()
        edges = evaluate(doc).all_edges(cube)
        blank = doc.insert(Node.chamfer(cube, Formula.length_in(self.D, m), edges))
        ev = evaluate(doc)
        faces = ev.all_faces(blank)
        # 6 supports + 12 strips + 8 corner patches.
        self.assertEqual(len(faces), 26)
        self.assertEqual(len(set(faces)), 26, "every face is named once")
        # Euler on the same body: 8 triangular corner patches give 24
        # vertices, so V - E + F = 2 puts E at 48. Every one of them
        # is named and distinct, which is what makes a downstream
        # selection possible at all.
        edges_out = ev.all_edges(blank)
        self.assertEqual(len(edges_out), 48)
        self.assertEqual(len(set(edges_out)), 48, "every edge is named once")

    def test_an_empty_selection_refuses_at_the_insert(self):
        """The chamfer's edges are a set of edges too, held at the
        same door."""
        doc, cube = self.build()
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.chamfer(cube, Formula.length_in(self.D, m), []))
        refusal = caught.exception
        self.assertEqual((refusal.variant, refusal.inner_variant), ("selection_shape", "name_count"))
        self.assertEqual(refusal.count, 0)

    def test_a_name_is_carried_not_composed(self):
        _doc, cube = self.build()
        with self.assertRaises(ValueError):
            Node.chamfer(cube, Formula.length_in(self.D, m), ["the top edge"])

    def test_the_selection_is_canonical_whatever_order_it_arrives_in(self):
        doc, cube = self.build()
        edges = evaluate(doc).all_edges(cube)
        forward = Doc(seed="canonical-chamfer-selection")
        backward = Doc(seed="canonical-chamfer-selection")
        for target, order in ((forward, edges), (backward, list(reversed(edges)))):
            sq = target.insert(
                Node.polygon(
                    [
                        (Formula.length_in(0, m), Formula.length_in(0, m)),
                        (Formula.length_in(self.L, m), Formula.length_in(0, m)),
                        (Formula.length_in(self.L, m), Formula.length_in(self.L, m)),
                        (Formula.length_in(0, m), Formula.length_in(self.L, m)),
                    ],
                    # The frame goes in the document being BUILT, not
                    # the one the edge names were read from.
                )
            )
            solid = target.insert(Node.extrude(sq, Formula.length_in(self.L, m)))
            target.insert(Node.chamfer(solid, Formula.length_in(self.D, m), order))
        self.assertTrue(forward.bit_eq(backward))


def turned(axis, angle, v):
    """`v` turned by `angle` about the unit `axis`, right-handed
    (Rodrigues)."""
    c, s_ = math.cos(angle), math.sin(angle)
    k = axis
    dot = sum(a * b for a, b in zip(k, v, strict=True))
    cross = (k[1] * v[2] - k[2] * v[1], k[2] * v[0] - k[0] * v[2], k[0] * v[1] - k[1] * v[0])
    return tuple(v[i] * c + cross[i] * s_ + k[i] * dot * (1 - c) for i in range(3))


class DieScene:
    """The 21-pip die construction rows 9 and 10 share (a mixin, not a
    TestCase): one ball on the scene's own chart, twenty-one copies of
    it placed against the cube with their pole riding the face normal,
    the twenty-one balls fused into a single tool, ONE subtract."""

    L, PIP_R, PIP_H, PIP_D = 1.0, 0.09, 0.05, 0.22

    # (pip count, face normal, the two in-face axes, rotation carrying
    # +z to that normal) — demos/tour/src/diefillet.rs::placements.
    FACES: ClassVar = [
        (1, (0, 0, 1), (1, 0, 0), (0, 1, 0), (0.0, 0.0, 1.0), 0.0),
        (6, (0, 0, -1), (1, 0, 0), (0, 1, 0), (1.0, 0.0, 0.0), math.pi),
        (2, (1, 0, 0), (0, 1, 0), (0, 0, 1), (0.0, 1.0, 0.0), math.pi / 2),
        (5, (-1, 0, 0), (0, 1, 0), (0, 0, 1), (0.0, 1.0, 0.0), -math.pi / 2),
        (3, (0, 1, 0), (0, 0, 1), (1, 0, 0), (1.0, 0.0, 0.0), -math.pi / 2),
        (4, (0, -1, 0), (0, 0, 1), (1, 0, 0), (1.0, 0.0, 0.0), math.pi / 2),
    ]

    def layout(self, n):
        d = self.PIP_D
        diag = [(-d, -d), (d, d)]
        anti = [(-d, d), (d, -d)]
        return {
            1: [(0.0, 0.0)],
            2: diag,
            3: [*diag, (0.0, 0.0)],
            4: diag + anti,
            5: diag + anti + [(0.0, 0.0)],
            6: diag + anti + [(-d, 0.0), (d, 0.0)],
        }[n]

    def ball(self, doc):
        """A radius-PIP_R sphere at its own origin, pole along its own
        +y: the
        half-disc revolved fully — the SCENE's own chart, one bulge-1
        semicircular arc from pole to pole closed by its on-axis
        diameter (`demos/tour/src/diefillet.rs::ball` and the oracle
        test `sweep/tests/m5_pr12_die.rs::ball_at`, constant for
        constant).

        This row used to carry the EQUATOR WORKAROUND — two quarter
        arcs meeting at an off-axis equator vertex, the second's bulge
        derived from `tan(pi/8)` — because the revolve name emitter
        refused an all-on-axis two-pole loop ("revolve vertex
        resolution exceeded elimination"), so a pole-to-pole meridian
        reached no `Node.revolve` at all. The emitter grew its pole
        export and `7581fb65d` deleted the workaround from `die_pips`,
        `die_composed` and the tour on 2026-08-15; this copy outlived
        it, its note still asserting a refusal that no longer fires.
        LIB-DIETOOL executed the natural chart and retired it here
        too."""
        half = (
            start((0 * m, -self.PIP_R * m))
            .arc_to(Bulge((0 * m, self.PIP_R * m), 1.0))
            .line_to(Start)
        )
        sketch = doc.insert(Node.profile(half))
        # The pole axis is the profile's own +y.
        axis = Pose2Def.moved("y")
        return doc.insert(Node.revolve(sketch, axis, Formula.angle_in(2.0 * math.pi, rad)))

    def pipped_die(self, doc):
        """The pipped cube: cube ∖ (21 fused balls), one subtract."""
        sq = doc.insert(
            Node.polygon(
                [
                    (Formula.length_in(0, m), Formula.length_in(0, m)),
                    (Formula.length_in(self.L, m), Formula.length_in(0, m)),
                    (Formula.length_in(self.L, m), Formula.length_in(self.L, m)),
                    (Formula.length_in(0, m), Formula.length_in(self.L, m)),
                ],
            )
        )
        cube = doc.insert(Node.extrude(sq, Formula.length_in(self.L, m)))
        origin_ball = self.ball(doc)

        placed = []
        for n, nrm, ex, ey, axis, angle in self.FACES:
            # The ball centre sits PIP_R - PIP_H proud of the face, so
            # it dips exactly PIP_H in: an interpenetration, never a
            # tangency the kernel would refuse.
            base = [0.5 + nrm[i] * (0.5 + self.PIP_R - self.PIP_H) for i in range(3)]
            for u, w in self.layout(n):
                c = [base[i] + ex[i] * u + ey[i] * w for i in range(3)]
                # The ball's own xy stands on the cube's xz, so its pole
                # is the cube's +z, then turned onto the face normal and
                # carried to `c`.
                placed.append(
                    joined(
                        doc,
                        cube,
                        doc.output(origin_ball, 0),
                        axes_at(c, turned(axis, angle, (1, 0, 0)), turned(axis, angle, (0, 0, 1))),
                    )
                )
        assert len(placed) == 21

        tool = placed[0]
        for pip in placed[1:]:
            tool = doc.insert(Node.union([tool, pip]))
        return doc.insert(Node.subtract(cube, tool))


class TestDiepips(DieScene, unittest.TestCase):
    """Tour scene `diepips` (row 9): twenty-one spherical dimples on
    the six faces of a unit cube, cut in ONE group operation.

    The scene's STRUCTURE transfers whole — see `DieScene` — and so
    now does its CHART: the ball's meridian is the scene's own
    pole-to-pole semicircle, the re-chart having been retired at
    LIB-DIETOOL (`DieScene.ball` records what it used to dodge).
    The scene's oracle is crates/sweep/tests/m5_pr12_die.rs: the cube
    less twenty-one spherical caps."""

    def test_diepips_matches_the_scene_oracle(self):
        doc = Doc()
        die = self.pipped_die(doc)

        cap = math.pi * self.PIP_H ** 2 * (3.0 * self.PIP_R - self.PIP_H) / 3.0
        want = self.L ** 3 - 21.0 * cap
        self.assertAlmostEqual(volume_of(doc, die), want, delta=1e-9 * want)


class TestDiecomposed(DieScene, unittest.TestCase):
    """Tour scene `diecomposed` (row 10): the pipped cube filleted IN
    PLACE, twice — the twelve box edges at r = 0.12, then all 21 pip
    rims at r = 0.02 — one body carrying the blank's blends, the pip
    cavities, and the rim torus bands.

    This row was YES\\* until LIB-PYSEL closed G13: the two blends
    need the box edges and the pip rims SEPARATED, and with no
    selector bound the only Python route read inside the opaque name
    text — representation-dependence, not a selector (the ordinal-28
    ruling). Now the scene says what the Rust scene says: the SAME
    two geometric filters `lib_sel1_geoselect.rs` runs — carrier kind
    `Line` for the box edges, `Plane`/`Sphere` adjacency for the
    rims — executed by `select_where`, with no name text read.

    The oracle is the closed form the Rust scene meters
    (crates/sweep/tests/m6_surgery.rs, and the tour note's printed
    V = 0.952915 m³): Steiner blank − 21·(cap + rim-torus extra),
    the extra derived by Pappus below."""

    DIE_R = 0.12  # the box-edge blend radius
    RIM_R = 0.02  # the pip-rim blend radius

    def blank_volume(self):
        """The blank's Steiner closed form: shrunk core + 6 slabs +
        12 quarter-cylinders + 8 sphere octants."""
        core = self.L - 2.0 * self.DIE_R
        return (
            core ** 3
            + 6.0 * self.DIE_R * core ** 2
            + 12.0 * (math.pi * self.DIE_R ** 2 / 4.0) * core
            + (4.0 / 3.0) * math.pi * self.DIE_R ** 3
        )

    @staticmethod
    def spherical_cap(r, h):
        """A height-`h` cap off a radius-`r` ball."""
        return math.pi * h * h * (3.0 * r - h) / 3.0

    def rim_fillet_extra(self):
        """The material one rim-torus fillet removes beyond the pip
        cap itself — the Pappus derivation `m6_surgery.rs` documents,
        ported verbatim: first moments of the curvilinear triangle
        between the old rim, the rolling ball's plane tangency, and
        its pip-ball tangency, times 2π."""
        big_r, h, r = self.PIP_R, self.PIP_H, self.RIM_R
        d = big_r - h
        s = math.sqrt((big_r + r) ** 2 - (d + r) ** 2)
        rho_rim = math.sqrt(big_r * big_r - d * d)
        k = big_r / (big_r + r)
        t_s = (s * k, d - (d + r) * k)

        def tri_m(a, b, c):
            area2 = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
            return abs(area2) / 2.0 * ((a[0] + b[0] + c[0]) / 3.0)

        def seg_m(c, rad, p, q):
            a0 = math.atan2(p[1] - c[1], p[0] - c[0])
            a1 = math.atan2(q[1] - c[1], q[0] - c[0])
            if a1 - a0 > math.pi:
                a1 -= 2.0 * math.pi
            elif a0 - a1 > math.pi:
                a1 += 2.0 * math.pi
            lo, hi = min(a0, a1), max(a0, a1)
            sector = (
                c[0] * rad * rad * (hi - lo) / 2.0
                + rad ** 3 * (math.sin(hi) - math.sin(lo)) / 3.0
            )
            return sector - tri_m(c, p, q)

        p_rim = (rho_rim, 0.0)
        t_p = (s, 0.0)
        moment = (
            tri_m(p_rim, t_p, t_s)
            - seg_m((s, -r), r, t_p, t_s)
            - seg_m((0.0, d), big_r, p_rim, t_s)
        )
        return 2.0 * math.pi * moment

    def test_diecomposed_matches_the_scene_oracle(self):
        doc = Doc()
        die = self.pipped_die(doc)
        edges = Selector.of(NamePat.of_kind(EntityKind.Edge))

        # Blend 1 — the box edges, said by CARRIER KIND: of the pipped
        # cube's 96 edges (12 box lines + 21 pips × 4 circular arcs),
        # exactly the twelve lines. Materialized off THIS evaluation,
        # stored, frozen — and never read as text.
        straight = evaluate(doc).select_where(
            die, edges, [GeomPred.curve_kind(CurveKind.Line)]
        )
        self.assertEqual(len(straight), 12)
        blank = doc.insert(Node.fillet(die, Formula.length_in(self.DIE_R, m), straight))

        # Blend 2 — the pip rims, said by ADJACENT KINDS: the edges
        # whose two faces are a plane (the shrunk cap) and a sphere
        # (the pip cavity), unordered. A full revolve's band is one
        # face, so each rim is one closed edge: 21 names. The
        # cavity meridians (sphere on BOTH sides — no dihedral wedge,
        # unfilletable at any radius) match neither filter, exactly as
        # in the Rust scene.
        rims = evaluate(doc).select_where(
            blank,
            edges,
            [GeomPred.adjacent_kinds(SurfaceKind.Plane, SurfaceKind.Sphere)],
        )
        self.assertEqual(len(rims), 21)  # one closed rim a pip
        composed = doc.insert(Node.fillet(blank, Formula.length_in(self.RIM_R, m), rims))

        want = self.blank_volume() - 21.0 * (
            self.spherical_cap(self.PIP_R, self.PIP_H) + self.rim_fillet_extra()
        )
        # The tour note prints V to six figures; the derivation must
        # land on the same number, or it is not the scene's oracle.
        self.assertEqual(round(want, 6), 0.952915)
        self.assertAlmostEqual(volume_of(doc, composed), want, delta=1e-9 * want)


class TestDiechamferDie(DieScene, unittest.TestCase):
    """Tour scene `diechamfer`, the die stop (row 12): the pipped cube's
    twelve box edges CHAMFERED in place, the 21 pip cavities carried
    through as sharp rings.

    This row is what the scene's finding 2 asked for. The Rust scene
    has to say "the twelve box edges" as a hand-rolled carrier-kind
    loop over the kernel body, because `select_where` answers stable
    NAMES and `chamfer_edges` takes arena KEYS. Here the same
    `select_where` call feeds `Node.chamfer` directly — the identical
    line `TestDiecomposed` feeds `Node.fillet`, one verb over.

    The pip rims stay sharp on purpose: the request names the box
    edges alone."""

    DIE_D = 0.12  # the box-edge SETBACK, the filleted die's radius

    def test_the_box_edges_chamfer_through_select_where(self):
        doc = Doc()
        die = self.pipped_die(doc)
        edges = Selector.of(NamePat.of_kind(EntityKind.Edge))
        straight = evaluate(doc).select_where(
            die, edges, [GeomPred.curve_kind(CurveKind.Line)]
        )
        self.assertEqual(len(straight), 12)
        chamfered = doc.insert(Node.chamfer(die, Formula.length_in(self.DIE_D, m), straight))

        # It evaluates, and it is not the fillet: at the same size the
        # flat strip cuts the corner the ball rides around.
        filleted = doc.insert(Node.fillet(die, Formula.length_in(self.DIE_D, m), straight))
        self.assertLess(volume_of(doc, chamfered), volume_of(doc, filleted))

        # The scene's own census for the chamfered BOX, plus the 21
        # pip cavities carried through: the box contributes 26 faces
        # (6 shrunk supports + 12 strips + 8 corner patches) and each
        # pip cavity is one sphere face.
        faces = evaluate(doc).all_faces(chamfered)
        self.assertEqual(len(faces), 26 + 21)


class TestTiltedcut(unittest.TestCase):
    """Tour scene `tiltedcut` (demos/tour/src/curvedcut.rs, row 16): a
    r = 1, h = 2.5 cylinder cut by a plane through its mid-height,
    tilted 0.3 rad. Both halves are bodies.

    The scene's own oracle is a BRACKET, not an equality: each half's
    exact volume pi*r^2*h/2 must lie inside the certified enclosure
    [v - pad, v + pad] the mass-properties door answers with."""

    R, H, PHI = 1.0, 2.5, 0.3

    def test_both_halves_bracket_the_exact_half_volume(self):
        doc = Doc()
        disc = doc.insert(Node.profile(circle((0 * m, 0 * m), self.R * m)))
        cylinder = doc.insert(Node.extrude(disc, Formula.length_in(self.H, m)))
        # The cut plane, read off the cylinder: its floor's plane turned
        # to face up, spun PHI about the y axis of the frame through its
        # own axis and its seam vertex on +x, then slid up that axis to
        # mid-height — the plane through (0, 0, H/2) whose normal is
        # (sin PHI, 0, cos PHI), up to which way the spin turns it.
        ev = evaluate(doc)
        (wall,) = [
            f for f in ev.all_faces(cylinder) if ev.face_carrier_kind(cylinder, f) == SurfaceKind.Cylinder
        ][:1]
        (seam,) = [
            v
            for v in ev.all_vertices(cylinder)
            if [round(c.meters, 12) + 0.0 for c in ev.vertex_position(cylinder, v)] == [self.R, 0.0, 0.0]
        ]
        up = ev.face_frame(cylinder, wall).axis[2] > 0.0
        frame = PoseDef.through(PoseDef.axis(cylinder, wall), PoseDef.point(cylinder, seam))
        floor = plane_on(doc, cylinder, (0.0, 0.0, 0.0), (0.0, 0.0, 1.0))
        tilted = PoseDef.spin(floor, RoleRead(frame, "y"), self.PHI * rad)
        plane = PoseDef.slide(tilted, RoleRead(frame, "z"), (1 if up else -1) * self.H / 2.0 * m)
        cut = doc.insert(Node.split(cylinder, plane))

        above, below = evaluate(doc).value(cut).split()
        exact = math.pi * self.R * self.R * self.H / 2.0
        for name, half in (("above", above), ("below", below)):
            with self.subTest(half=name):
                self.assertIsNotNone(half)
                half.validate()
                props = pinned(half)
                # The pad bounds the wall's quadrature; the closed forms'
                # floating-point rounding, which no pad states, needs a
                # few ulps more.
                slack = props.volume_pad + 1e-12 * exact
                self.assertLessEqual(props.volume - slack, exact)
                self.assertLessEqual(exact, props.volume + slack)

    def test_a_split_value_is_not_a_body(self):
        """The value's KIND is the honest one: a split denotes two
        sides, so `body()` refuses rather than picking one."""
        doc = Doc()
        disc = doc.insert(Node.profile(circle((0 * m, 0 * m), self.R * m)))
        cylinder = doc.insert(Node.extrude(disc, Formula.length_in(self.H, m)))
        plane = plane_on(doc, cylinder, (0.0, 0.0, 1.0), (0.0, 0.0, 1.0))
        cut = doc.insert(Node.split(cylinder, plane))
        value = evaluate(doc).value(cut)
        self.assertEqual(value.kind, "split")
        with self.assertRaises(EvaluationError):
            value.body()


class TestRocker(unittest.TestCase):
    """Tour scene `rocker` (row 7): a plate whose every profile corner
    is a fillet — five between the hub circle, the boss circle and the
    three straight sides, plus the eye slot's arc-by-arc tip.

    G12's row, and the last one the PATHS surface owed. Two of the
    outline's five corners arrive ON a carrier the fillet verb itself
    authors (`fillet_arc` with the `Center` mode); two DEPART one the
    verb re-authors from the tip's own bits (`arc_fillet` with the
    `Radius` mode) and arrive straight; the keel knee is the
    line-by-line seam. Not one corner is written down — every one is
    DERIVED from the two carriers.

    The keyhole through the arm is the 3-D half: extruded sharp, its two
    convex disc/slot creases rounded by `Node.fillet` on the solid.

    Oracle, the scene's own and exact: the eye and the keyhole are
    HOLES, so the plate's volume is the outline's prism less theirs, and
    its census is 34 vertices, 51 edges and 19 faces. Each crease
    fillet removes the closed-form section `crease_cut(r)` along the
    plate's depth and adds 2 vertices, 3 edges and a face, so the
    rounded rocker is the tour's 38 / 57 / 21 at genus 2. A far-pocket
    S8 pick or a lost seam vertex moves the census; a corner off its
    carriers moves the volume identity."""

    HUB_C, HUB_R = (0 * m, 0 * m), 2.5
    BOSS_C, BOSS_R = (7 * m, 0 * m), 1.5
    BLEND, KNEE, EYE = 0.5 * m, 0.5 * m, 0.25 * m
    DEPTH = 0.5 * m
    KEY_C, KEY_R, KEY_W, KEY_SLOT = (3.5, -0.25), 0.5, 0.2, 0.8
    CREASE = BLEND.meters

    def outline(self):
        return (
            start((5.05 * m, -1.6 * m))
            .toward(2.1, 0.8)
            .fillet_arc(self.BLEND, Center(self.BOSS_C, ArcSweep.Ccw, (8.5 * m, 0 * m)))
            .tangent().arc_fillet(Radius(self.BOSS_R * m, ArcSide.Left), self.BLEND)
            .at((4.05 * m, 1.35 * m))
            .toward(-4.1, 0.3)
            .fillet_arc(self.BLEND, Center(self.HUB_C, ArcSweep.Ccw, (-2.5 * m, 0 * m)))
            .tangent().arc_fillet(Radius(self.HUB_R * m, ArcSide.Left), self.BLEND)
            .at((3.0 * m, -1.75 * m))
            .toward(2.0, -0.5)
            .fillet(self.KNEE)
            .to(Start)
        )

    def eye(self):
        tip = math.sqrt(0.75)
        return (
            Open.arc_fillet_arc(
                Center((-0.5 * m, 0 * m), ArcSweep.Ccw, (0 * m, -tip * m)),
                self.EYE,
                Center((0.5 * m, 0 * m), ArcSweep.Ccw, Start),
            )
        )

    def keyhole(self):
        kx, ky = self.KEY_C
        x0 = kx + math.sqrt(self.KEY_R**2 - self.KEY_W**2)
        x1 = kx + self.KEY_SLOT
        lo, hi = ky - self.KEY_W, ky + self.KEY_W
        return (
            start((x0 * m, hi * m))
            .arc_to(Center((kx * m, ky * m), ArcSweep.Ccw, (x0 * m, lo * m)))
            .line_to((x1 * m, lo * m))
            .line_to((x1 * m, hi * m))
            .line_to(Start)
        )

    def crease_cut(self, r):
        """The section one crease fillet removes: the quadrilateral
        crease → wall foot → ball centre → disc foot, less the ball's
        sector and the disc's segment between its feet.

        Ported step for step from the Rust test
        `review_band_ruled_ring_probes::keyhole_cut` (`crates/sweep/
        tests/`), its angle wrap and `|φ|` included; the tour's
        `rocker::crease_cut` is the other copy. A test file across a
        language boundary shares no code, so the copies are kept in
        step by hand."""
        big_r, w = self.KEY_R, self.KEY_W
        x0 = math.sqrt(big_r**2 - w**2)
        cy = w + r
        cx = math.sqrt((big_r + r) ** 2 - cy**2)
        s = big_r / (big_r + r)
        quad = [(x0, w), (cx, w), (cx, cy), (cx * s, cy * s)]
        twice = sum(
            p[0] * q[1] - q[0] * p[1] for p, q in zip(quad, quad[1:] + quad[:1], strict=True)
        )
        dth = abs(-math.pi / 2 - math.atan2(-cy, -cx))
        if dth > math.pi:
            dth = math.tau - dth
        sector = 0.5 * r * r * dth
        phi = abs(math.atan2(cy, cx) - math.atan2(w, x0))
        segment = 0.5 * big_r**2 * (phi - math.sin(phi))
        return 0.5 * abs(twice) - sector - segment

    def prism(self, doc, loops):
        return doc.insert(Node.extrude(doc.insert(Node.profile(loops)), Formula.literal(self.DEPTH)))

    def census(self, doc, node):
        ev = evaluate(doc)
        return (
            len(ev.all_vertices(node)),
            len(ev.all_edges(node)),
            len(ev.all_faces(node)),
        )

    def test_rocker_matches_the_scene_oracle(self):
        doc = Doc()
        plate = self.prism(doc, [self.outline(), self.eye(), self.keyhole()])
        plain = self.prism(doc, [self.outline()])
        slot = self.prism(doc, [self.eye()])
        key = self.prism(doc, [self.keyhole()])
        self.assertAlmostEqual(
            volume_of(doc, plate),
            volume_of(doc, plain) - volume_of(doc, slot) - volume_of(doc, key),
            delta=1e-12,
        )
        self.assertEqual(self.census(doc, plate), (34, 51, 19))

        # The creases said by description. The outline has lines between a
        # cylinder and a plane too, where a fillet runs into a straight
        # side, and those are smooth.
        edges = Selector.of(NamePat.of_kind(EntityKind.Edge))
        kinds = [
            GeomPred.curve_kind(CurveKind.Line),
            GeomPred.adjacent_kinds(SurfaceKind.Cylinder, SurfaceKind.Plane),
        ]
        ev = evaluate(doc)
        self.assertEqual(len(ev.select_where(plate, edges, kinds)), 8)
        convex = GeomPred.edge_turn(EdgeTurn.Convex)
        creases = ev.select_where(plate, edges, [*kinds, convex])
        self.assertEqual(len(creases), 2)

        rocker = doc.insert(Node.fillet(plate, Formula.length_in(self.CREASE, m), creases))
        self.assertAlmostEqual(
            volume_of(doc, rocker) - volume_of(doc, plate),
            -2.0 * self.crease_cut(self.CREASE) * self.DEPTH.meters,
            delta=1e-12,
        )
        self.assertEqual(self.census(doc, rocker), (38, 57, 21))

    def test_the_outline_is_twelve_vertices_and_no_authored_corner(self):
        """The LB5 topology, positively: twelve vertices — five fillet
        arcs, each with a trim point ahead of it, and the boss's and the
        hub's authored entry points, where each `arc_fillet(Radius)`
        starts its run on the same circle as a segment of its own — and
        the seam sits on the keel, where `.to(Start)` retrims the entry
        anchor away."""
        self.assertEqual(self.outline().vertex_count, 12)
        self.assertEqual(self.outline().step_count, 14)


class TestTable(unittest.TestCase):
    """Corpus scene `corner_table` (row 30): the corner-aligned
    four-leg table, authored from Python exactly as the Rust corpus
    authors it (`editor-core/tests/corpus/table.rs`): per leg, a union
    of the accumulated body and the new leg, which glues the leg's
    flush walls. Nothing parses a name.

    Exact oracles, derived as the corpus derives them (dyadic):
    volume = top 4·3·0.25 = 3, plus per leg 0.5·0.5·1.125 = 0.28125
    minus the slab overlap 0.5·0.5·0.125 = 0.03125 ⇒ +0.25 each ⇒
    4.0. Area = 27.5 + 4·2.75 − 4·0.625 (interior boundary removed
    per union) − 4·0.125 (double-counted coplanar wall overlap) =
    35.5. The coincident planes per leg are two corner wall planes,
    plus every earlier leg's floor plane, plus one inner-wall plane per
    same-side earlier leg — all flush walls, the merge-stage
    SameOriented flavor."""

    def test_table_builds_and_matches_the_oracles(self):
        doc = Doc()
        top = slab(doc, (0, 4), (0, 3), (1, 1.25))
        legs = [
            ((0.0, 0.5), (0.0, 0.5)),
            ((3.5, 4.0), (0.0, 0.5)),
            ((3.5, 4.0), (2.5, 3.0)),
            ((0.0, 0.5), (2.5, 3.0)),
        ]
        acc = top
        for x, y in legs:
            leg = slab(doc, x, y, (0, 1.125), on=top, base=1.0)
            acc = doc.insert(Node.union([acc, leg]))
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(acc))
        body = ev.value(acc).body()
        body.validate()
        props = pinned(body)
        # Dyadic scene: both oracles hold EXACTLY, as the Rust corpus
        # pins them (4.0 / 35.5).
        self.assertEqual(props.volume, 4.0)
        self.assertEqual(props.surface_area, 35.5)


class TestCrosslapGlued(unittest.TestCase):
    """Tour scene `crosslap` (row 37): the two notched beams UNIONED.
    The joint's contacts are the notch floor/ceiling and the four
    crossing walls, all `SameOpposite`, and the beams' tops and bottoms,
    which carry on into each other across the notch edges —
    continuations. The union glues them at the scene's exact oracle
    2·(BEAM_VOL − NOTCH_VOL) = 1.875 (`demos/tour/src/crosslap.rs`
    asserts it).

    The bottom plane merges beam A's bottom with both of beam B's
    coplanar bottom halves. The seam edges bordering that merged face
    are pieces of the operands' own edges, whose split lineage runs
    through edges the boolean's carve of its discarded material killed
    (`BooleanNaming::carved_lineage`), so they are named as those
    pieces, and no chord reads through to the merged face's several
    constituents (`a-merged-face-with-several-same-side-constituents-has-no-chord-rule` (closed with WIRE: `docs/doc-ledger/wire-leaves-the-tracker.md`))."""

    def beams(self, doc):
        a = slab(doc, (0, 4), (1.75, 2.25), (0, 0.5))
        beam_a = doc.insert(Node.subtract(a, slab(doc, (1.75, 2.25), (1.5, 2.5), (0.25, 0.75), on=a)))
        b = slab(doc, (1.75, 2.25), (0, 4), (0, 0.5), on=a)
        beam_b = doc.insert(
            Node.subtract(b, slab(doc, (1.5, 2.5), (1.75, 2.25), (-0.25, 0.25), on=a))
        )
        return beam_a, beam_b

    def test_the_glued_joint_meets_the_oracle(self):
        doc = Doc()
        beam_a, beam_b = self.beams(doc)
        glued = doc.insert(Node.union([beam_a, beam_b]))
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(glued))
        body = ev.value(glued).body()
        body.validate()
        # Dyadic scene: the oracle holds EXACTLY, as the tour pins it.
        self.assertEqual(pinned(body).volume, 1.875)


class TestCrosslapExploded(unittest.TestCase):
    """Tour scene `crosslap_exploded` (row 38): two notched beams, the
    second LIFTED clear so the joint reads. The lift was the whole
    reason this row was YES* — hand-authoring beam B a quarter-metre
    up said the same body and lost the placement — and a placement of
    it is what makes it the scene's own statement.

    The scene's oracle, per beam: BEAM_VOL - NOTCH_VOL = 0.9375,
    exactly (crates/stl/tests/crosslap_rest.rs asserts equality)."""

    def test_the_lift_is_a_placement_and_preserves_the_beam(self):
        doc = Doc()
        beam_a, beam_b = TestCrosslapGlued.beams(self, doc)
        lifted = placed(doc, beam_b, Frame.translation((0 * m, 0 * m, 1.25 * m)))
        expected = 4.0 * 0.5 * 0.5 - 0.5 * 0.5 * 0.25
        self.assertEqual(expected, 0.9375)
        self.assertAlmostEqual(volume_of(doc, beam_a), expected, delta=1e-12)
        self.assertAlmostEqual(volume_of(doc, lifted), expected, delta=1e-12)


# ------------------------------------------------------------------
# The rows the ROSTER RE-CUT added. The audit's table had drifted 13
# stops behind the tour (`crates/pncad/tests/all.rs::
# the_north_star_audit_has_a_row_for_every_tour_stop` is what now
# stops that happening); four of those stops graded YES, and these are
# their oracles.
#
# Each is held to whatever its scene actually pins. Two of the four
# scenes carry a closed form and are checked against it; the other two
# carry census and band pins instead, and those are what is asserted —
# never a number invented here to have one.
# ------------------------------------------------------------------


class TestHollowring(unittest.TestCase):
    """Tour scene `hollowring` (demos/tour/src/ring.rs, row 25): an
    annulus revolved a full turn — a tube bent into a closed circle,
    hollow all the way round, in ONE revolve of a HOLED profile.

    This is the easiest row in the tour to be sure of, because the
    Rust scene settles it itself: `ring::through_the_document` builds
    the same ring as a recipe — a two-loop `Profile` and a full
    `Revolve` about the profile's own `+y` — and the scene asserts the
    plain door and the recipe agree on volume EXACTLY, not merely on
    census. Those nodes are exactly what Python binds, so this rebuilds
    that recipe and checks the scene's own oracles.

    The torus closed forms, outer minus bore:
    V = 2π²R(rₒ² − rᵢ²) and A = 4π²R(rₒ + rᵢ). A body that had quietly
    built as a plain torus misses the volume by the bore and the area
    by the inner wall."""

    R: ClassVar[float] = 0.30
    RO: ClassVar[float] = 0.07
    RI: ClassVar[float] = 0.05

    def ring(self, doc):
        centre = (self.R * m, 0 * m)
        profile = doc.insert(
            Node.profile(
                [circle(centre, self.RO * m), circle(centre, self.RI * m)],
            )
        )
        # The axis is the profile's own +y.
        axis = Pose2Def.moved("y")
        return doc.insert(Node.revolve(profile, axis, Formula.angle_in(360, deg)))

    def test_hollowring_matches_the_torus_closed_forms(self):
        doc = Doc()
        ring = self.ring(doc)
        body = evaluate(doc).value(ring).body()
        body.validate()
        props = pinned(body)
        v_want = 2 * math.pi**2 * self.R * (self.RO**2 - self.RI**2)
        a_want = 4 * math.pi**2 * self.R * (self.RO + self.RI)
        self.assertLess(abs(props.volume - v_want) / v_want, 1e-12)
        self.assertLess(abs(props.surface_area - a_want) / a_want, 1e-12)
        # A plain torus of the outer radius would measure this much
        # more — the assertion above is discriminating, not a
        # coincidence of scale.
        v_solid = 2 * math.pi**2 * self.R * self.RO**2
        self.assertGreater(v_solid - v_want, 0.4 * v_want)

    def test_the_census_is_the_scenes_absolute_pin(self):
        """Two shells, each a two-arc profile fully revolved: 2
        half-tube walls, 2 seam meridians, 2 full-period rims, 2
        vertices — so the solid carries twice that. The scene pins
        (4, 8, 4) absolutely; a face appearing or vanishing moves it.

        What the Python row CANNOT see, stated rather than skipped:
        the shell decomposition itself. `all_bodies` answers one body
        (the ring is one solid), and there is no per-shell door in the
        bindings, so the scene's `classify_shells` reading of the
        cavity's own negated volume has no Python form. The census and
        the closed forms are what crosses."""
        doc = Doc()
        ring = self.ring(doc)
        ev = evaluate(doc)
        self.assertEqual(len(ev.all_vertices(ring)), 4)
        self.assertEqual(len(ev.all_edges(ring)), 8)
        self.assertEqual(len(ev.all_faces(ring)), 4)
        self.assertEqual(len(ev.all_bodies(ring)), 1)


class TestSDuct(unittest.TestCase):
    """Tour scene `s_duct` (demos/tour/src/skinned.rs, row 20): a
    0.5 m square swept through an S of two OPPOSED quarter arcs of
    radius 2.

    The scene's own document: the square, a path of two
    `arc_to(End(...))` legs, and the sweep along it. The path is planar
    and carries the section's centre, so by Pappus, leg by leg, the
    volume is A*L = (2h)^2 * 2R * pi/2."""

    H: ClassVar[float] = 0.25
    R: ClassVar[float] = 2.0

    def test_the_s_meets_the_scenes_a_times_l(self):
        h, r = self.H, self.R
        doc = Doc()
        square = doc.insert(Node.profile(rectangle((0 * m, 0 * m), 2 * h * m, 2 * h * m)))
        s = (
            start((0 * m, 0 * m))
            .angle(0 * deg)
            .arc_to(End((r * m, r * m)))
            .tangent()
            .arc_to(End((2 * r * m, 2 * r * m)))
            .end()
        )
        duct = doc.insert(
            Node.sweep(square, SweepMotion.path(doc.insert(Node.path(s)), Formula.turn_over(4)))
        )
        ev = evaluate(doc)
        body = ev.value(duct).body()
        body.validate()
        props = pinned(body)
        a_times_l = (2 * h) ** 2 * 2 * r * math.pi / 2
        self.assertLessEqual(abs(props.volume - a_times_l), props.volume_pad + 1e-9)
        # The far cap stands where the S ends: 2R along the start
        # tangent (+z) and 2R toward the path's left (+y, a quarter turn).
        at = [tuple(c.meters for c in ev.vertex_position(duct, v)) for v in ev.all_vertices(duct)]
        far = [p for p in at if abs(p[2] - 2 * r) < 1e-9]
        self.assertEqual(len(far), 4, at)
        for p in far:
            self.assertAlmostEqual(abs(p[0]), h, delta=1e-9)
            self.assertAlmostEqual(abs(p[1] - 2 * r), h, delta=1e-9)


class TestDuctAdapter(unittest.TestCase):
    """Tour scene `duct_adapter` (demos/tour/src/adapter.rs, row 57): a
    100 mm square duct joined to an 80 mm round pipe, its bore 3 mm in and
    open at both ends: one loft through four sections, each with its bore as a
    hole, joined by `LoftMatch.wrap`.

    The scene's closed form: a square of side a wrapped to a circle of
    radius r over a height h is h*(a^2 + 2ar + pi r^2)/3, the two collars
    are prisms, and the bore is the same part 3 mm in."""

    SIDE: ClassVar[float] = 0.1
    RADIUS: ClassVar[float] = 0.04
    WALL: ClassVar[float] = 0.003
    COLLAR: ClassVar[float] = 0.02
    HEIGHT: ClassVar[float] = 0.06

    def filled(self, a, r):
        collars = self.COLLAR * (a * a + math.pi * r * r)
        return collars + self.HEIGHT * (a * a + 2 * a * r + math.pi * r * r) / 3

    def test_the_adapter_meets_the_scenes_volume(self):
        a, r, t = self.SIDE, self.RADIUS, self.WALL
        doc = Doc()
        o = (0 * m, 0 * m)
        square = doc.insert(
            Node.profile([rectangle(o, s * m, s * m) for s in (a, a - 2 * t)])
        )
        round_ = doc.insert(Node.profile([circle(o, s * m) for s in (r, r - t)]))

        def up(z):
            return [StationMove.slide("z", z * m)]

        rise = self.COLLAR + self.HEIGHT
        then = [(square, up(self.COLLAR)), (round_, up(rise)), (round_, up(rise + self.COLLAR))]
        adapter = doc.insert(Node.loft(square, then, LoftMatch.wrap(), Formula.count(1)))
        ev = evaluate(doc)
        body = ev.value(adapter).body()
        body.validate()
        # A mean 10 nm over the walls, as the scene asks.
        props = met(body.mass_properties(Settle.resolution(1e-8 * m).within(BUDGET)))
        want = self.filled(a, r) - self.filled(a - 2 * t, r - t)
        self.assertLessEqual(abs(props.volume - want), props.volume_pad)
        self.assertLess(props.volume_pad, 1e-5 * want)
        # The two caps, and outside and in the bore four walls to the
        # square collar, eight to the transition and four to the round one.
        self.assertEqual(len(ev.all_faces(adapter)), 2 + 2 * 16)


class TestSprings(unittest.TestCase):
    """Tour scene `springs` (demos/tour/src/springs.rs, row 59 — NO, G2):
    the right one of its two, a square-wire spring of four turns swept
    along a screw. The left one follows a helix, a path that leaves its
    plane.

    The scene's closed form is Pappus's: the wire's section through the
    axis, times the way its middle goes round."""

    COIL_R: ClassVar[float] = 0.05
    WIRE_H: ClassVar[float] = 0.01
    PITCH: ClassVar[float] = 0.04
    TURNS: ClassVar[int] = 4

    def test_the_screwed_spring_meets_the_scenes_volume(self):
        side = 2 * self.WIRE_H
        doc = Doc()
        wire = doc.insert(Node.profile([rectangle((self.COIL_R * m, 0 * m), side * m, side * m)]))
        screw = SweepMotion.screw(
            ScrewStance.beside(Pose2Def.moved("y")), self.PITCH * m, self.TURNS
        )
        spring = doc.insert(Node.sweep(wire, screw))
        ev = evaluate(doc)
        body = ev.value(spring).body()
        body.validate()
        # A millionth of the wire's half-side over the walls, as the scene
        # asks.
        props = met(body.mass_properties(Settle.resolution(1e-8 * m).within(BUDGET)))
        want = side * side * math.tau * self.COIL_R * self.TURNS
        self.assertLessEqual(abs(props.volume - want), props.volume_pad + 1e-9 * props.surface_area)
        self.assertLess(props.volume_pad, 1e-5 * want)
        # The wire's four walls and its two flat ends.
        self.assertEqual(len(ev.all_faces(spring)), 6)


class TestStool(unittest.TestCase):
    """Tour scene `stool` (demos/tour/src/stool.rs, row 60): a round seat
    on a ring of leaning legs, its screw holes worked out from one
    thread's size, with a word cut into its top.

    The holes and the pockets are one circle to a leg, written out here
    at numbers worked out for the count, where the scene repeats one
    circle inside each profile: Python has no door for that
    (`work/pydoor/python-writes-each-k-around-a-loop-or-a-run.md`). So a
    count of legs is a document of its own, and the screw is one edit.
    The ring turns about the axis of the seat's rim, where the scene names
    its space's own `z` (`work/pydoor/pythons-ring-takes-no-target-axis.md`)."""

    SEAT, THICK, CIRCLE = 320.0, 30.0, 105.0
    LEG, HEIGHT, SPLAY = 34.0, 420.0, 10.0
    DEEP, UNIT, MIDDLE = 2.0, 9.0, (7.0, 2.5)
    # The O, the A and the K, each hole after its letter.
    MARK: ClassVar = [
        [(1, 0), (3, 0), (4, 1), (4, 4), (3, 5), (1, 5), (0, 4), (0, 1)],
        [(1.5, 1), (2.5, 1), (3, 1.5), (3, 3.5), (2.5, 4), (1.5, 4), (1, 3.5), (1, 1.5)],
        [
            (5, 0), (6, 0), (6, 1.5), (8, 1.5), (8, 0),
            (9, 0), (9, 4), (8, 5), (6, 5), (5, 4),
        ],
        [(6, 2.5), (8, 2.5), (8, 3.5), (7.5, 4), (6.5, 4), (6, 3.5)],
        [
            (10, 0), (11, 0), (11, 2), (12.7, 0), (14, 0), (11.9, 2.5),
            (14, 5), (12.7, 5), (11, 3), (11, 5), (10, 5),
        ],
    ]
    # Each letter's area in squares of the grid, its hole taken out.
    MARK_AREA = (18 - 5.5) + (16 - 2.75) + 11.35

    def build(self, legs):
        doc = Doc()
        threads, screw = VarName("threads"), VarName("screw")
        doc.apply(DocEdit.declare_var(threads, VarDecl.threads(ThreadTable.iso_metric_coarse())))
        doc.apply(DocEdit.declare_var(screw, VarDecl.thread_size(threads, "M8")))
        doc.apply(DocEdit.declare_var(VarName("legs"), FreeVar.count(legs)))
        doc.apply(DocEdit.declare_var(VarName("leg_height"), FreeVar.length(self.HEIGHT * mm)))
        doc.apply(DocEdit.declare_var(VarName("splay"), FreeVar.angle(self.SPLAY * deg)))
        formula = doc.parse_formula
        centre = (0 * mm, 0 * mm)

        def prism(loops, depth, slide=None):
            return doc.insert(Node.extrude(doc.insert(Node.profile(loops)), depth, slide))

        def polyline(points):
            path = start(points[0])
            for point in points[1:]:
                path = path.line_to(point)
            return path.line_to(Start)

        def over_each_leg(radius):
            turns = [math.tau * k / legs for k in range(legs)]
            return [
                circle((self.CIRCLE * math.cos(t) * mm, self.CIRCLE * math.sin(t) * mm), radius)
                for t in turns
            ]

        holes = over_each_leg(formula("0.55 * screw.diameter"))
        blank = prism([circle(centre, self.SEAT / 2 * mm), *holes], -self.THICK * mm)
        pockets = prism(
            over_each_leg(formula("0.9 * screw.diameter")), formula("-1.1 * screw.diameter")
        )
        (x0, y0), unit = self.MIDDLE, self.UNIT
        word = [
            polyline([((x - x0) * unit * mm, (y - y0) * unit * mm) for x, y in outline])
            for outline in self.MARK
        ]
        mark = prism(word, -self.DEEP * mm)
        seat = blank
        for tool in (pockets, mark):
            seat = doc.insert(Node.subtract(seat, against(doc, blank, tool, 0)))

        drawn = prism(
            [circle(centre, self.LEG / 2 * mm)],
            formula("-leg_height"),
            (formula("leg_height * tan(splay)"), 0 * mm),
        )
        hole = prism(
            [circle(centre, formula("(screw.diameter - screw.pitch) / 2"))],
            formula("-2.5 * screw.diameter"),
        )
        leg = doc.insert(Node.subtract(drawn, against(doc, drawn, hole, 0)))
        under = slid(self.CIRCLE * 1e-3, 0, -self.THICK * 1e-3)
        ev = evaluate(doc)
        walls = ev.select_where(
            blank,
            Selector.of(NamePat.of_kind(EntityKind.Face)),
            [GeomPred.surface_kind(SurfaceKind.Cylinder)],
        )
        rim = next(
            wall
            for wall in walls
            if math.hypot(*(c.meters for c in ev.face_frame(blank, wall).origin[:2])) < 1e-9
        )
        ring = doc.bolt_circle(
            formula("legs"), joined(doc, blank, leg, under), doc.space(blank),
            PoseDef.axis(blank, rim),
        )
        return doc, doc.assemble([seat, ring.less()])

    def stands(self, doc, stool, legs, d, pitch):
        """Every vertex in the plane where the seat rests on its legs, and
        every one on the floor: a circle's two half-arcs end a radius
        either side of its centre, along `x` for the seat's, and along the
        leg's own lean for a leg's."""

        def ends(x, y, along, diameter):
            return [
                (x + s * diameter / 2 * along[0], y + s * diameter / 2 * along[1]) for s in (-1, 1)
            ]

        foot = self.CIRCLE + self.HEIGHT * math.tan(math.radians(self.SPLAY))
        joint, floor = ends(0, 0, (1, 0), self.SEAT), []
        for k in range(legs):
            turn = math.tau * k / legs
            lean = (math.cos(turn), math.sin(turn))
            x, y = (self.CIRCLE * toward for toward in lean)
            joint += ends(x, y, (1, 0), 1.1 * d)
            joint += ends(x, y, lean, self.LEG) + ends(x, y, lean, d - pitch)
            floor += ends(foot * lean[0], foot * lean[1], lean, self.LEG)
        ev = evaluate(doc)
        places = [
            [c.meters * 1e3 for c in ev.vertex_position(stool, name)]
            for name in ev.all_vertices(stool)
        ]
        for z, wanted in ((-self.THICK, joint), (-self.THICK - self.HEIGHT, floor)):
            there = [(px, py) for px, py, pz in places if abs(pz - z) < 1e-9]
            self.assertEqual(len(there), len(wanted))
            for place in wanted:
                self.assertLess(min(math.dist(place, at) for at in there), 1e-9)

    def test_the_stool_follows_its_screw_and_its_legs(self):
        def disc(d):
            return math.pi * d**2 / 4

        for legs in (4, 3):
            doc, stool = self.build(legs)
            for name, d, pitch in (("M8", 8.0, 1.25), ("M10", 10.0, 1.5)):
                with self.subTest(legs=legs, screw=name):
                    size = VarDecl.thread_size(VarName("threads"), name)
                    doc.apply(DocEdit.define_var(VarName("screw"), size))
                    head = 1.1 * d
                    screw = disc(1.1 * d) * (self.THICK - head) + disc(1.8 * d) * head
                    seat = (
                        disc(self.SEAT) * self.THICK
                        - legs * screw
                        - self.MARK_AREA * self.UNIT**2 * self.DEEP
                    )
                    leg = disc(self.LEG) * self.HEIGHT - disc(d - pitch) * 2.5 * d
                    want = (seat + legs * leg) * 1e-9
                    self.assertAlmostEqual(volume_of(doc, stool) / want, 1.0, delta=1e-9)
                    self.stands(doc, stool, legs, d, pitch)


class TestKlein(unittest.TestCase):
    """Tour scene `klein` (demos/tour/src/klein.rs, row 15 — NO, G2):
    the non-orientable stop, as the honest 3-D stand-in — a thin
    3-manifold whose midsurface is the classic immersed Klein bottle.

    Both bodies are here. The scene's top loop is ONE `path_sweep` of
    an annulus along two tangent arcs; the document sweeps the same
    annulus along a `Node.path` of two `arc_to(End(...))` legs, so its
    walls are the same exact tori.

    The scene hollows its bulb out of one outline. Here the bulb is one
    FULL revolve of a band that draws both faces of the wall, and that
    band is the reason this row is interesting: it walks the neck down,
    blends, flares, turns through the wide rim, comes back up the
    inner tube and closes — `.toward`/`.fillet`/`.to`/`.tangent`/
    `.arc_to(End(...))`/`.line` — and every one of those verbs is on the
    bound lattice, in an order the lattice admits.

    This row asserts a discriminating pin: twelve faces, of which exactly
    four are cylinders: the neck wall and the inner tube wall are the
    SAME cylinder about the SAME axis, and the revolve's cosurface
    merge is a run-ADJACENCY decision, so each of the four runs keeps
    its own face."""

    R: ClassVar[float] = 0.25
    WALL: ClassVar[float] = 0.05
    ALPHA: ClassVar[float] = 30.0 * math.pi / 180.0
    ZTOP: ClassVar[float] = 3.0
    ZNECK: ClassVar[float] = 2.5
    RF: ClassVar[float] = 0.30
    RRIM: ClassVar[float] = 0.80
    RLOOP: ClassVar[float] = 1.20

    def meridian(self):
        """The band's derived geometry, in sketch coordinates
        (radius, height), at the scene's own proportions."""
        half = self.WALL / 2.0
        sa, ca = math.sin(self.ALPHA), math.cos(self.ALPHA)
        gx = self.R + self.RRIM * (1.0 + ca)
        gz = self.ZNECK - self.RRIM * (1.0 + ca) * ca / sa
        rim_z = gz - self.RRIM * sa
        return {
            "ro": self.R + half,
            "ri": self.R - half,
            "dir": (sa, -ca),
            "g_out": (gx + half * ca, gz + half * sa),
            "g_in": (gx - half * ca, gz - half * sa),
            "h_from_in": (self.R + half, rim_z),
            "h_from_out": (self.R - half, rim_z),
            "rim_z": rim_z,
            "z_tube": self.ZTOP - 2.0 * self.RLOOP,
        }

    def band(self, md):
        half = self.WALL / 2.0

        def p(xy):
            return (xy[0] * m, xy[1] * m)

        return (
            start((md["ri"] * m, self.ZTOP * m))
            .toward(0.0, -1.0)
            .fillet((self.RF + half) * m)
            .toward(md["dir"][0], md["dir"][1])
            .to(p(md["g_in"]))
            .tangent()
            .arc_to(End(p(md["h_from_in"])))
            .tangent()
            .line((md["z_tube"] - md["rim_z"]) * m)
            .line_to((md["ri"] * m, md["z_tube"] * m))
            .line_to(p(md["h_from_out"]))
            .tangent()
            .arc_to(End(p(md["g_out"])))
            .tangent()
            .fillet((self.RF - half) * m)
            .toward(0.0, 1.0)
            .to((md["ro"] * m, self.ZTOP * m))
            .line_to(Start)
        )

    def bulb(self, doc):
        """The bulb: one full revolve of the meridian band."""
        md = self.meridian()
        band = doc.insert(Node.profile(self.band(md)))
        # The axis is the profile's own +y.
        axis = Pose2Def.moved("y")
        return doc.insert(Node.revolve(band, axis, Formula.angle_in(2 * math.pi, rad)))

    def annulus(self, doc):
        md = self.meridian()
        return doc.insert(
            Node.profile([circle((0 * m, 0 * m), md["ro"] * m), circle((0 * m, 0 * m), md["ri"] * m)])
        )

    def spine(self, legs):
        """The loop's spine in its own plane, the start along x: over
        the top on a 270 degree tangent arc bending left, then back onto
        the bottle's axis on a 90 degree one bending right, each of
        radius RLOOP. `legs` is how many of the two to draw."""
        r = self.RLOOP
        over = start((0 * m, 0 * m)).angle(0 * deg).arc_to(End((-r * m, r * m)))
        return over.end() if legs == 1 else over.tangent().arc_to(End((-2 * r * m, 0 * m))).end()

    def loop(self, doc, legs=2):
        """The annulus swept along the spine. Heading `0` puts the
        path's left along the profile's +x, so the loop rises along the
        profile's +z and bends over toward +x."""
        path = doc.insert(Node.path(self.spine(legs)))
        return doc.insert(Node.sweep(self.annulus(doc), SweepMotion.path(path, 0 * deg)))

    def test_the_loop_sweeps_its_two_arcs_and_lands_on_the_bulbs_axis(self):
        md = self.meridian()
        self.assertEqual(self.spine(2).leg_count, 2)
        doc = Doc()
        bulb = self.bulb(doc)
        # The loop in the bulb's coordinates, whose axis is +y: its own
        # z along +y, its own x along +x, standing on the neck's top rim.
        swept = self.loop(doc)
        loop = joined(doc, bulb, swept, axes_at((0.0, self.ZTOP, 0.0), (1.0, 0.0, 0.0), (0.0, 0.0, -1.0)))
        one_arc = self.loop(doc, legs=1)
        ev = evaluate(doc)
        body = ev.value(loop).body()
        body.validate()
        # Pappus: the annulus's centroid runs the whole spine, 2*pi*RLOOP.
        props = pinned(body)
        exact = math.pi * (md["ro"] ** 2 - md["ri"] ** 2) * 2.0 * math.pi * self.RLOOP
        self.assertLessEqual(abs(props.volume - exact), props.volume_pad + 1e-9)
        # Each cap stands on a rim of the bulb's: the start on the neck's
        # top (y = ZTOP), the end on the inner tube's (y = z_tube), each
        # centred on the bottle's axis.
        at = [tuple(c.meters for c in ev.vertex_position(loop, v)) for v in ev.all_vertices(loop)]
        for height, what in ((self.ZTOP, "the neck's rim"), (md["z_tube"], "the inner tube's rim")):
            on = [p for p in at if abs(p[1] - height) < 1e-9]
            self.assertTrue(on, f"no cap vertex on {what}")
            for p in on:
                radius = math.hypot(p[0], p[2])
                self.assertTrue(
                    min(abs(radius - md["ro"]), abs(radius - md["ri"])) < 1e-9,
                    f"a cap vertex on {what} stands off the axis: {p}",
                )
        self.assertAlmostEqual(min(p[1] for p in at), md["z_tube"], delta=1e-9)
        # The 270 degree arc replays and sweeps as ONE leg: the two-arc
        # loop has exactly twice the leg walls of the one-arc sweep.
        walls = Selector.of(
            NamePat.of_kind(EntityKind.Face).path([SegPat.any(), SegPat.tag(SegTag.Leg)])
        )
        self.assertEqual(len(ev.select(swept, walls)), 2 * len(ev.select(one_arc, walls)))
        self.assertTrue(ev.select(one_arc, walls), "the one-arc sweep has leg walls")

    def test_the_bulb_is_the_scenes_twelve_faces_four_of_them_cylinders(self):
        doc = Doc()
        bulb = self.bulb(doc)
        ev = evaluate(doc)
        ev.value(bulb).body().validate()
        self.assertEqual(len(ev.all_faces(bulb)), 12)
        faces = Selector.of(NamePat.of_kind(EntityKind.Face))
        for kind, count, what in (
            (SurfaceKind.Cylinder, 4, "neck + inner tube, two walls each"),
            (SurfaceKind.Torus, 4, "the two blends and the rim, walled"),
            (SurfaceKind.Plane, 2, "the two annular rims"),
            (SurfaceKind.Cone, 2, "the flare, walled"),
        ):
            self.assertEqual(
                len(ev.select_where(bulb, faces, [GeomPred.surface_kind(kind)])),
                count,
                what,
            )


class TestBudfillet(unittest.TestCase):
    """Tour scene `budfillet` (demos/tour/src/bud.rs, row 14): the
    calochortus bud as a bored solid of revolution — sphere zone,
    conical pucker, lip disk, bore — with three latitude rims rolled
    through three different arms of the CURVED-support fillet family
    (sphere×cone, cone×plane, cylinder×plane).

    Two things had to be true for this row, and both are executed
    here. The document layer's `Node.fillet` reaches the curved arms
    unchanged, and the rims can be named the way the scene names
    them — BY DESCRIPTION. The Rust scene scans its own arena through
    two back-pointers because a directly revolved body has no
    selector; from Python the description IS the selector,
    `select_where(adjacent_kinds(...))`, plus a `plane_distance`
    station where the description is ambiguous: `(Cylinder, Plane)`
    names the bore's base rim and its top rim both.

    The scene's grain is per DISJOINT SET, not per rim — the mouth and
    the lip share the pucker cone, so they cannot roll in one call —
    and this row follows the same two calls the scene's recourse
    names. No closed form exists for the body, so the oracles are the
    scene's own: the census before and after, one torus band per rim,
    and the volume drop inside the scene's Pappus bracket."""

    BORE: ClassVar[float] = 0.2
    GLOBE: ClassVar[float] = 1.0
    MOUTH: ClassVar[tuple] = (0.8, 0.6)
    LIP_R: ClassVar[float] = 0.35
    TOP: ClassVar[float] = 0.75
    ROLL: ClassVar[float] = 0.05

    def sharp(self, doc):
        meridian = (
            start((self.BORE * m, 0 * m))
            .line_to((self.GLOBE * m, 0 * m))
            .arc_to(
                Center(
                    c=(0 * m, 0 * m),
                    winding=ArcSweep.Ccw,
                    p=(self.MOUTH[0] * m, self.MOUTH[1] * m),
                )
            )
            .line_to((self.LIP_R * m, self.TOP * m))
            .line_to((self.BORE * m, self.TOP * m))
            .line_to(Start)
        )
        profile = doc.insert(Node.profile(meridian))
        # The axis is the profile's own +y.
        axis = Pose2Def.moved("y")
        return doc.insert(Node.revolve(profile, axis, Formula.angle_in(2 * math.pi, rad)))

    def test_three_curved_rims_roll_in_the_scenes_two_calls(self):
        doc = Doc()
        sharp = self.sharp(doc)
        ev = evaluate(doc)
        # The unfilleted twin, built explicitly so the comparison
        # below is between two bodies and not against a remembered
        # number (the scene's own discipline).
        self.assertEqual(len(ev.all_vertices(sharp)), 5)
        self.assertEqual(len(ev.all_edges(sharp)), 8)
        self.assertEqual(len(ev.all_faces(sharp)), 5)
        sharp_volume = pinned(ev.value(sharp).body()).volume

        edges = Selector.of(NamePat.of_kind(EntityKind.Edge))
        mouth = ev.select_where(
            sharp,
            edges,
            [GeomPred.adjacent_kinds(SurfaceKind.Sphere, SurfaceKind.Cone)],
        )
        self.assertEqual(len(mouth), 1, "the description names one rim")
        first = doc.insert(Node.fillet(doc.output(sharp, 0), Formula.length_in(self.ROLL, m), mouth))

        ev = evaluate(doc)
        lip = ev.select_where(
            first,
            edges,
            [GeomPred.adjacent_kinds(SurfaceKind.Cone, SurfaceKind.Plane)],
        )
        self.assertEqual(len(lip), 1)
        # `(Cylinder, Plane)` is AMBIGUOUS at the bore — it names the
        # base rim and the top rim both — so the axial station picks
        # the one the scene rolls, exactly as its `rim_station` sort
        # does kernel-side.
        both = ev.select_where(
            first,
            edges,
            [GeomPred.adjacent_kinds(SurfaceKind.Cylinder, SurfaceKind.Plane)],
        )
        self.assertEqual(len(both), 2)
        # The station is read off the bud itself: its base annulus, the
        # plane face at height 0 on its own axis.
        (floor,) = [
            f
            for f in ev.all_faces(first)
            if ev.face_carrier_kind(first, f) == SurfaceKind.Plane
            and ev.face_frame(first, f).origin[1].meters == 0.0
        ]
        base = ev.select_where(
            first,
            edges,
            [
                GeomPred.adjacent_kinds(SurfaceKind.Cylinder, SurfaceKind.Plane),
                GeomPred.plane_distance(floor, Cmp.Approx, Formula.length_in(0, m)),
            ],
        )
        self.assertEqual(len(base), 1)

        rolled = doc.insert(Node.fillet(first, Formula.length_in(self.ROLL, m), lip + base))
        ev = evaluate(doc)
        body = ev.value(rolled).body()
        body.validate()

        # Proof 1: three annulus bands, each (+1 vertex, +2 edges,
        # +1 face) over the sharp bud.
        self.assertEqual(len(ev.all_vertices(rolled)), 8)
        self.assertEqual(len(ev.all_edges(rolled)), 14)
        self.assertEqual(len(ev.all_faces(rolled)), 8)

        # Proof 2: the band faces exist and are TORI — three of them,
        # over the two calls. A silhouette that did not move cannot
        # say this; three new revolution walls can only be there or
        # not.
        faces = Selector.of(NamePat.of_kind(EntityKind.Face))
        self.assertEqual(
            len(
                ev.select_where(
                    rolled, faces, [GeomPred.surface_kind(SurfaceKind.Torus)]
                )
            ),
            3,
        )

        # Proof 4: mass properties move, against the twin, inside the
        # scene's own bracket — a convex rim's roll REMOVES material,
        # and no more than Pappus over the three rims' own radii.
        removed = sharp_volume - pinned(body).volume
        cap = sum(
            2 * math.pi * r * self.ROLL**2
            for r in (self.MOUTH[0], self.LIP_R, self.BORE)
        )
        self.assertGreater(removed, 0.0)
        self.assertLess(removed, cap)


def teapot_axis():
    """The teapot's axis of revolution: its meridian's own +y, the
    radius along its own +x."""
    return y_axis()


def fully_revolved(doc, axis, meridian):
    """One full turn of `meridian` about `axis`."""
    profile = doc.insert(Node.profile(meridian))
    return doc.insert(Node.revolve(profile, axis, Formula.angle_in(2 * math.pi, rad)))


# The slow set: rows that run at the nightly (CAD_PY_SLOW=1) and not on
# the PR gate, as nextest's `ci` filter does for the Rust suite.
slow_set = unittest.skipUnless(
    os.environ.get("CAD_PY_SLOW") == "1",
    "slow set, nightly only (CAD_PY_SLOW=1): evaluating the teapot's spout union costs minutes, "
    "QUAD row the-python-teapot-rows-spend-1600-s-evaluating-the-spout-union",
)


class TestTeapot(unittest.TestCase):
    """Tour scene `teapot` (row 28, demos/tour/src/teapot.rs):
    `shell`'s designated demo, as ONE document — a revolved pot
    hollowed by `Node.shell` and OPENED at its mouth, a revolved lid
    whose three latitude rims roll through `Node.fillet`, a lofted
    spout placed against the pot, a `Node.tube` handle, and a union of
    the pot with each: the handle's builds and validates, the spout's
    builds or refuses typed
    (`test_the_handle_join_builds_and_the_spout_join_builds_or_refuses_typed`).

    Every selection here is a NAME the evaluation answered: the mouth
    is the pot's `Band` at the mouth-disc segment (a full revolve sweeps
    a planar wall whole, one face), the rims are the lid's `BandRim` edges at the meridian
    vertices they stand on, and nothing composes a name from text.
    Segment and vertex are read off the profile's canonical traversal
    (`Doc.pieces`), which the names the evaluation answered are ordered
    by.

    The oracles are the scene's own closed forms, restated here from
    the same dyadic constants — never a decimal copied out of a run.

    The Rust scene joins all three at once, and holds the joins to their
    operands (`demos/tour/tests/teapot.rs`). This row holds the binding's
    half: a refusal arrives as `EvaluationError` with `kind == "boolean"`
    carrying the kernel's own DISPLAY prose, never a `Debug` dump.
    """

    # ---- the vessel (dyadic metres, exactly the scene's) ----
    R_FOOT: ClassVar[float] = 4.0 / 64.0
    R_BELLY: ClassVar[float] = 5.0 / 64.0
    R_NECK: ClassVar[float] = 3.0 / 64.0
    Y_FOOT: ClassVar[float] = 1.0 / 64.0
    Y_BELLY_C: ClassVar[float] = 4.0 / 64.0
    Y_MOUTH: ClassVar[float] = 8.0 / 64.0
    WALL: ClassVar[float] = 1.0 / 128.0
    SEG_MOUTH: ClassVar[int] = 3

    # ---- the lid ----
    LIFT: ClassVar[float] = 1.0 / 32.0
    LID_BASE: ClassVar[float] = 8.0 / 64.0 + 1.0 / 32.0
    R_FLANGE: ClassVar[float] = 14.0 / 256.0
    Y_FLANGE: ClassVar[float] = 8.0 / 64.0 + 1.0 / 32.0 + 6.0 / 256.0
    DOME_R: ClassVar[float] = 13.0 / 256.0
    DOME_C: ClassVar[float] = 8.0 / 64.0 + 1.0 / 32.0 + 1.0 / 256.0
    R_KNOB: ClassVar[float] = 5.0 / 256.0
    Y_KNOB: ClassVar[float] = 8.0 / 64.0 + 1.0 / 32.0 + 13.0 / 256.0
    Y_TOP: ClassVar[float] = 8.0 / 64.0 + 1.0 / 32.0 + 18.0 / 256.0
    R_VENT: ClassVar[float] = 1.0 / 256.0
    ROLL: ClassVar[float] = 2.0 / 256.0
    #: Each rolled rim as `(meridian VERTEX, radius, station)` — a
    #: vertex `v` starts segment `v`, so these are the flange's rim,
    #: the dome's foot and the knob's top. All three are pinned below:
    #: a row that only counted bands could not tell which rims rolled.
    RIMS: ClassVar[tuple] = (
        (1, 14.0 / 256.0, 8.0 / 64.0 + 1.0 / 32.0),
        (2, 3.0 / 64.0, 8.0 / 64.0 + 1.0 / 32.0 + 6.0 / 256.0),
        (4, 5.0 / 256.0, 8.0 / 64.0 + 1.0 / 32.0 + 18.0 / 256.0),
    )

    # ---- the spout and the handle ----
    SPOUT_LEN: ClassVar[float] = 8.0 / 64.0
    SPOUT_R0: ClassVar[float] = 6.0 / 256.0
    SPOUT_R1: ClassVar[float] = 3.0 / 256.0
    #: The bore as a FRACTION of the outer radius, at every station —
    #: which is what keeps every section's centroid ON the spine, and
    #: a centred section is what makes the bend volume-neutral.
    SPOUT_BORE: ClassVar[float] = 3.0 / 4.0
    #: How many sections the skin is fitted through.
    SPOUT_STATIONS: ClassVar[int] = 7
    #: The spout's total bend, root tangent to tip tangent.
    SPOUT_BEND: ClassVar[float] = math.pi / 4
    SPOUT_ROOT: ClassVar[tuple] = (-1.0 / 32.0, 3.0 / 64.0, 0.0)
    SPOUT_DIR: ClassVar[tuple] = (-0.8, 0.6, 0.0)
    HANDLE_R: ClassVar[float] = 6.0 / 256.0
    #: Half the wall, so the roots end inside it (the Rust scene's
    #: `HANDLE_OVER` says why).
    HANDLE_TUBE: ClassVar[float] = 1.0 / 256.0
    HANDLE_C: ClassVar[tuple] = (5.0 / 64.0, 4.0 / 64.0, 0.0)
    HANDLE_OVER: ClassVar[float] = 0.24

    # ---- the closed forms, from the constants above ----

    def pot_junction(self, d):
        """Where the foot cylinder meets the belly sphere at inward
        offset `d`: the sphere shrinks concentrically and the cylinder
        radially, so their meeting slides ALONG the meridian."""
        rr, rf = self.R_BELLY - d, self.R_FOOT - d
        return self.Y_BELLY_C - math.sqrt(rr * rr - rf * rf)

    def belly_radius(self, y, d):
        rr = self.R_BELLY - d
        return math.sqrt(rr * rr - (y - self.Y_BELLY_C) ** 2)

    def pot_volume(self, d):
        """`π∫ρ²dy`: the foot's cylinder to the junction, then the
        spherical zone from there to the mouth."""
        rf, rr = self.R_FOOT - d, self.R_BELLY - d
        y0, y1 = self.pot_junction(d), self.Y_MOUTH - d

        def zone(y):
            u = y - self.Y_BELLY_C
            return rr * rr * u - u**3 / 3.0

        return math.pi * rf * rf * (y0 - d) + math.pi * (zone(y1) - zone(y0))

    def pot_area(self, d):
        """The base cap, the foot's wall, the zone's lateral area
        (`2πRh`, Archimedes) and the mouth cap."""
        rf, rr = self.R_FOOT - d, self.R_BELLY - d
        y0, y1 = self.pot_junction(d), self.Y_MOUTH - d
        return (
            math.pi * rf * rf
            + 2 * math.pi * rf * (y0 - d)
            + 2 * math.pi * rr * (y1 - y0)
            + math.pi * self.belly_radius(y1, d) ** 2
        )

    @staticmethod
    def sphere_zone(r, c, y0, y1):
        """`(∫π x² dy, Archimedes' 2πr·Δy)` over a zone of the sphere
        of radius `r` centred at station `c`."""
        a, b = y0 - c, y1 - c
        return (
            math.pi * (r * r * (b - a) - (b**3 - a**3) / 3.0),
            2 * math.pi * r * (y1 - y0),
        )

    @staticmethod
    def frustum_volume(r0, r1, h):
        return math.pi * h * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0

    @staticmethod
    def frustum_lateral(r0, r1, h):
        return math.pi * (r0 + r1) * math.hypot(r0 - r1, h)

    @staticmethod
    def annulus(ro, ri):
        return math.pi * (ro * ro - ri * ri)



    def placed(self, p):
        """`p` under the placement the authored DIRECTION states: the
        3-4-5 turn about +z written as the matrix whose columns are
        SPOUT_DIR's own components, then the translation. Independent
        of the angle the document stores, which is the point."""
        c0 = (self.SPOUT_DIR[1], -self.SPOUT_DIR[0], 0.0)
        c1 = self.SPOUT_DIR
        c2 = (0.0, 0.0, 1.0)
        return tuple(
            c0[i] * p[0] + c1[i] * p[1] + c2[i] * p[2] + self.SPOUT_ROOT[i]
            for i in range(3)
        )

    def placed_direction(self, d):
        """`placed` without the translation — a DIRECTION's image under
        the same turn, which is what a face normal takes."""
        c0 = (self.SPOUT_DIR[1], -self.SPOUT_DIR[0], 0.0)
        c1 = self.SPOUT_DIR
        c2 = (0.0, 0.0, 1.0)
        return tuple(
            c0[i] * d[0] + c1[i] * d[1] + c2[i] * d[2] for i in range(3)
        )

    def dome_foot_band_station(self):
        """Where the dome-foot band's spine rides: the flange cone's
        inward offset line meeting the dome sphere's offset circle —
        a line and a circle, one quadratic, the root inside the
        flange's span. The scene's own third closed form."""
        alpha = math.atan((self.R_FLANGE - self.R_NECK) / (self.Y_FLANGE - self.LID_BASE))
        sin_a, cos_a = math.sin(alpha), math.cos(alpha)
        off0 = (self.R_FLANGE - self.ROLL * cos_a, self.LID_BASE - self.ROLL * sin_a)
        direction = (-sin_a, cos_a)
        rho = self.DOME_R - self.ROLL
        px, py = off0[0], off0[1] - self.DOME_C
        b = px * direction[0] + py * direction[1]
        c = px * px + py * py - rho * rho
        u = -b + math.sqrt(b * b - c)
        return off0[1] + u * direction[1]

    def close(self, got, want, what):
        self.assertLess(abs((got - want) / want), 1e-12, f"{what}: {got} vs {want}")

    # ---- the document ----

    def vessel_meridian(self):
        """Base disc, foot, belly, mouth disc — the shoulders and the
        belly are ONE arc about a centre ON the axis, which makes the
        wall a sphere zone."""
        return (
            start((0 * m, 0 * m))
            .line_to((self.R_FOOT * m, 0 * m))
            .line_to((self.R_FOOT * m, self.Y_FOOT * m))
            .arc_to(
                Center(
                    c=(0 * m, self.Y_BELLY_C * m),
                    winding=ArcSweep.Ccw,
                    p=(self.R_NECK * m, self.Y_MOUTH * m),
                )
            )
            .line_to((0 * m, self.Y_MOUTH * m))
            .line_to(Start)
        )

    def lid_meridian(self):
        """Underside annulus, conical flange, dome, knob wall, knob top
        annulus, vent bore — ANNULAR, which is what makes its latitude
        rims closed edges."""
        return (
            start((self.R_VENT * m, self.LID_BASE * m))
            .line_to((self.R_FLANGE * m, self.LID_BASE * m))
            .line_to((self.R_NECK * m, self.Y_FLANGE * m))
            .arc_to(
                Center(
                    c=(0 * m, self.DOME_C * m),
                    winding=ArcSweep.Ccw,
                    p=(self.R_KNOB * m, self.Y_KNOB * m),
                )
            )
            .line_to((self.R_KNOB * m, self.Y_TOP * m))
            .line_to((self.R_VENT * m, self.Y_TOP * m))
            .line_to(Start)
        )

    #: The spout's own frame in the scene: its sections are drawn on
    #: their own xy, the first section's x along the scene's +z and its
    #: y along +x, so the spine leaves along the first section's own z,
    #: which is the scene's +y.
    SPOUT_FRAME: ClassVar = ((0.0, 0.0, 1.0), (1.0, 0.0, 0.0))

    def to_spout_frame(self, p):
        """A point (or direction) in the first section's own coordinates,
        as the scene sees the spout before it is placed: own (x, y, z)
        is the scene's (y, z, x)."""
        return (p[1], p[2], p[0])

    def spout_stations(self):
        """The spout's spine, as the stations of its sections in the
        first section's own axes: it leaves that section's origin along
        its own z and bends toward its own y through SPOUT_BEND, on a
        circular arc of radius `SPOUT_LEN / SPOUT_BEND` so the stations
        are equally spaced along it. Each section is spun `-a` about the
        first's own x (its normal is the tangent EXACTLY), then slid to
        its point of the spine. Returned with each station's outer
        radius.
        """
        r_spine = self.SPOUT_LEN / self.SPOUT_BEND
        out = []
        for i in range(self.SPOUT_STATIONS):
            t = i / (self.SPOUT_STATIONS - 1)
            a = t * self.SPOUT_BEND
            sa, ca = math.sin(a), math.cos(a)
            station = [
                StationMove.spin("x", Formula.angle_in(-a, rad)),
                StationMove.slide("y", Formula.length_in(r_spine * (1 - ca), m)),
                StationMove.slide("z", Formula.length_in(r_spine * sa, m)),
            ]
            out.append((station, self.SPOUT_R0 * (1 - t) + self.SPOUT_R1 * t))
        return out

    def spout_skin_volume(self):
        """The canal's volume, off its sections and the loft's rules and
        no quadrature of the kernel's.

        The sections are circles, so the skin at `v` is the ellipse
        `C(v) + X(v)*cos + Y(v)*sin`, each of `C`, `X` and `Y` the cubic
        spline through its sections' own. A disc's first moment about its
        centre is zero, so the skin holds `pi * integral of (X x Y) . C'`,
        and the bore, the same skin scaled about `C`, `SPOUT_BORE ** 2`
        of it. The integrand is a polynomial of degree 8 between knots,
        and five of Gauss's points read it exactly.
        """
        degree, count = 3, self.SPOUT_STATIONS
        r_spine = self.SPOUT_LEN / self.SPOUT_BEND
        rows = []
        for i in range(count):
            t = i / (count - 1)
            sa, ca = math.sin(t * self.SPOUT_BEND), math.cos(t * self.SPOUT_BEND)
            r = self.SPOUT_R0 * (1 - t) + self.SPOUT_R1 * t
            # The centre, and the two radii along the section's axes.
            rows.append((0.0, r_spine * (1 - ca), r_spine * sa, r, 0.0, 0.0, 0.0, r * ca, -r * sa))

        # The parameters: each of the outer rim's control points' chord
        # shares from section to section, averaged. Each half turn holds
        # five, so the points that the two halves meet at count twice.
        half = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)]
        shares = []
        for p, q in half + [(-p, -q) for p, q in half]:
            at = [[w[k] + p * w[3 + k] + q * w[6 + k] for k in range(3)] for w in rows]
            chords = [math.dist(a, b) for a, b in itertools.pairwise(at)]
            shares.append([math.fsum(chords[:j]) / math.fsum(chords) for j in range(count)])
        params = [math.fsum(share) / len(shares) for share in zip(*shares, strict=True)]
        params[-1] = 1.0
        inner = [math.fsum(params[j : j + degree]) / degree for j in range(1, count - degree)]
        knots = [0.0] * (degree + 1) + inner + [1.0] * (degree + 1)

        def basis(knots, degree, t):
            last = len(knots) - degree - 2
            if t >= 1.0:
                return [0.0] * last + [1.0]
            b = [float(lo <= t < hi) for lo, hi in itertools.pairwise(knots)]
            for d in range(1, degree + 1):

                def up(i, d=d):
                    width = knots[i + d] - knots[i]
                    return 0.0 if width == 0.0 else (t - knots[i]) / width

                b = [up(i) * b[i] + (1.0 - up(i + 1)) * b[i + 1] for i in range(len(b) - 1)]
            return b

        # The control points, by elimination.
        system = [basis(knots, degree, t) + list(row) for t, row in zip(params, rows, strict=True)]
        for i in range(count):
            pivot = max(range(i, count), key=lambda k: abs(system[k][i]))
            system[i], system[pivot] = system[pivot], system[i]
            system[i] = [x / system[i][i] for x in system[i]]
            for k in range(count):
                if k != i:
                    f = system[k][i]
                    system[k] = [x - f * y for x, y in zip(system[k], system[i], strict=True)]
        control = [row[count:] for row in system]
        slopes = [
            [degree * (b - a) / (knots[i + degree + 1] - knots[i + 1]) for a, b in zip(p, q, strict=True)]
            for i, (p, q) in enumerate(itertools.pairwise(control))
        ]

        def read(weights, points, channels):
            return [math.fsum(w * p[k] for w, p in zip(weights, points, strict=True)) for k in channels]

        near, far = (math.sqrt(5 + s * 2 * math.sqrt(10 / 7)) / 3 for s in (-1, 1))
        rule = [(0.0, 128 / 225)]
        for x, w in ((near, 322 + 13 * math.sqrt(70)), (far, 322 - 13 * math.sqrt(70))):
            rule += [(x, w / 900), (-x, w / 900)]
        terms = []
        breaks = sorted(set(knots))
        for lo, hi in itertools.pairwise(breaks):
            for x, w in rule:
                t = (lo + hi) / 2 + (hi - lo) / 2 * x
                at = basis(knots, degree, t)
                (x0, x1, x2), (y0, y1, y2) = read(at, control, (3, 4, 5)), read(at, control, (6, 7, 8))
                cross = (x1 * y2 - x2 * y1, x2 * y0 - x0 * y2, x0 * y1 - x1 * y0)
                along = read(basis(knots[1:-1], degree - 1, t), slopes, (0, 1, 2))
                terms += [w * (hi - lo) / 2 * a * b for a, b in zip(cross, along, strict=True)]
        return (1 - self.SPOUT_BORE**2) * math.pi * math.fsum(terms)

    def spout_loft(self, doc, stations):
        """The canal: one `Node.loft` through annular sections."""
        centre = (0 * m, 0 * m)
        profiles = []
        for station, outer in stations:
            ring = [circle(centre, r * m) for r in (outer, outer * self.SPOUT_BORE)]
            profiles.append((doc.insert(Node.profile(ring)), station))
        (first, _), then = profiles[0], profiles[1:]
        return doc.insert(Node.loft(first, then, LoftMatch.in_order(), Formula.count(3)))

    def mouth_segment(self, ev, node, bands):
        """The mouth disc's index among the revolve's `Band` faces,
        READ OFF the body rather than transcribed: it is the one whose
        carrier is a plane standing at the mouth's own station, and it
        has to be the only one."""
        hits = [
            i
            for i, name in enumerate(bands)
            if ev.face_carrier_kind(node, name) == SurfaceKind.Plane
            and abs(ev.face_frame(node, name).origin[1].meters - self.Y_MOUTH) < 1e-12
        ]
        self.assertEqual(len(hits), 1, "one band stands on the mouth plane")
        return hits[0]

    def seg_faces(self, ev, node, tag):
        """The revolve's faces of one band role, in the order `select`
        answers in (name order)."""
        return ev.select(
            node, Selector.of(NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(tag)))
        )

    def in_program_order(self, doc, profile, node, door, names):
        """`names`, answered by the evaluation, ordered by the meridian
        segment (or vertex) whose piece each spells — the profile's own
        canonical traversal, read through `Doc.pieces`. `select`
        answers in NAME order, which follows the minted step ids and
        not the program."""
        answered = set(names)
        ordered = [n for n in (door(node, p) for p in doc.pieces(profile)[0]) if n in answered]
        self.assertEqual(sorted(ordered), sorted(names), "every answered name spells a piece")
        return ordered

    def rim_edges(self, ev, node):
        """The revolve's closed latitude rims, in the order `select`
        answers in."""
        return ev.select(
            node,
            Selector.of(NamePat.of_kind(EntityKind.Edge).seg(SegPat.tag(SegTag.BandRim))),
        )

    def teapot(self, doc, attach=True):
        """The scene's four bodies and its two joins, as one
        document. Returns the nodes the rows below read; without
        `attach`, the pot and the lid alone (the spout, the handle and
        the joins `None`)."""
        axis = teapot_axis()

        # ---- the vessel: one revolve, two hollows ----
        vessel = doc.insert(Node.profile(self.vessel_meridian()))
        pot = doc.insert(Node.revolve(vessel, axis, Formula.angle_in(2 * math.pi, rad)))
        ev = evaluate(doc)
        bands = self.in_program_order(
            doc, vessel, pot, band, self.seg_faces(ev, pot, SegTag.Band)
        )
        self.assertEqual(len(bands), 4, "one band per meridian segment that sweeps")
        # The mouth is the mouth-disc segment's ONE face.
        seg_mouth = self.mouth_segment(ev, pot, bands)
        self.assertEqual(
            seg_mouth,
            self.SEG_MOUTH,
            "the mouth disc is the meridian's fourth segment in program order",
        )
        mouth = [bands[seg_mouth]]
        sealed = doc.insert(Node.shell(doc.output(pot, 0), Formula.length_in(self.WALL, m), None))
        cup = doc.insert(Node.shell(doc.output(pot, 0), Formula.length_in(self.WALL, m), Opening(mouth, OpeningMode.Flat)))

        # ---- the lid: three rims, by name ----
        lid_profile = doc.insert(Node.profile(self.lid_meridian()))
        sharp = doc.insert(Node.revolve(lid_profile, axis, Formula.angle_in(2 * math.pi, rad)))
        ev = evaluate(doc)
        rims = self.in_program_order(doc, lid_profile, sharp, band_rim, self.rim_edges(ev, sharp))
        self.assertEqual(len(rims), 6, "an annular profile mints one rim per vertex")
        # WHICH rims roll, pinned before they do: each selected name's
        # own circle stands at the station its meridian vertex was
        # authored at. A row that only counted bands afterwards could
        # not tell one rim from another — rolling vertex 3 instead of
        # 4 leaves the census, the torus count and the Pappus bound
        # untouched, because vertex 3 stands at R_KNOB too.
        for v, _radius, station in self.RIMS:
            got = ev.edge_frame(sharp, rims[v]).origin
            self.assertAlmostEqual(
                got[1].meters, station, delta=1e-12, msg=f"rim at vertex {v}"
            )
        lid = doc.insert(
            Node.fillet(doc.output(sharp, 0), Formula.length_in(self.ROLL, m), [rims[v] for v, _, _ in self.RIMS])
        )

        if not attach:
            return sealed, cup, sharp, lid, None, None, None, None

        # ---- the spout: built about its own axis, then placed ----
        # The document says a placement in AXIS-ANGLE; the 3-4-5 turn
        # is the rotation about +z whose cosine and sine ARE the
        # direction's own components.
        # The placement is the spout's own frame turned about +z by the
        # 3-4-5 turn and carried to its root, placed against the pot.
        turn = math.atan2(-self.SPOUT_DIR[0], self.SPOUT_DIR[1])
        spout_body = self.spout_loft(doc, self.spout_stations())
        u, v = self.SPOUT_FRAME
        ct, st = math.cos(turn), math.sin(turn)
        spout = joined(
            doc,
            pot,
            spout_body,
            axes_at(self.SPOUT_ROOT, u, (v[0] * ct - v[1] * st, v[0] * st + v[1] * ct, v[2])),
        )

        # ---- the handle ----
        half = math.pi / 2 + self.HANDLE_OVER
        handle = doc.insert(
            Node.tube(
                Formula.length_in(self.HANDLE_R, m),
                TubeWindow.arc(Formula.angle_in(-half, rad), Formula.angle_in(half, rad)),
                Formula.length_in(self.HANDLE_TUBE, m),
            )
        )
        handle = joined(doc, pot, handle, axes_at(self.HANDLE_C, (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)))

        # ---- the two joins: the handle's builds; the spout's is the frontier ----
        joins = [
            doc.insert(Node.union([cup, handle])),
            doc.insert(Node.union([cup, spout])),
        ]
        return sealed, cup, sharp, lid, spout_body, spout, handle, joins

    # ---- the rows ----

    def test_the_vessel_hollows_sealed_and_opens_at_its_named_mouth(self):
        doc = Doc()
        sealed, cup, *_ = self.teapot(doc, attach=False)
        ev = evaluate(doc)

        # The sealed hollow: the wall between two closed-form
        # boundaries, and the two boundaries' areas.
        body = ev.value(sealed).body()
        body.validate()
        props = pinned(body)
        v_out, v_cav = self.pot_volume(0.0), self.pot_volume(self.WALL)
        self.close(props.volume, v_out - v_cav, "sealed pot V")
        self.close(
            props.surface_area, self.pot_area(0.0) + self.pot_area(self.WALL), "sealed pot A"
        )
        self.assertEqual(props.volume_pad, 0.0, "closed forms need no pad")
        self.assertEqual(len(ev.all_faces(sealed)), 8, "the operand's 4 faces, twice")

        # The cup: the sealed wall LESS the plug the rim lift opens,
        # which over that slab is the belly SPHERE rather than a
        # cylinder.
        cup_body = ev.value(cup).body()
        cup_body.validate()
        rr = self.R_BELLY - self.WALL

        def zone(y):
            u = y - self.Y_BELLY_C
            return rr * rr * u - u**3 / 3.0

        plug = math.pi * (zone(self.Y_MOUTH) - zone(self.Y_MOUTH - self.WALL))
        self.close(pinned(cup_body).volume, v_out - v_cav - plug, "cup V")
        # ONE rim face: the mouth disc comes back as one annulus.
        rim = ev.select(
            cup, Selector.of(NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.Rim)))
        )
        self.assertEqual(len(rim), 1, "one designated chart, one rim")
        self.assertEqual(len(ev.all_faces(cup)), 7, "3 outer + the rim + 3 cavity")

    def test_the_mouths_designation_is_ONE_face_and_the_rim_wears_its_name(self):
        """A full revolve sweeps every wall whole, so the mouth's chart is
        ONE face, its `Band`. (The rows that measured a half-chart
        refusal and the meaning of the designation ORDER over two
        half-discs have no shape left to measure: there is one face to
        designate.)"""
        doc = Doc()
        pot = fully_revolved(doc, teapot_axis(), self.vessel_meridian())
        ev = evaluate(doc)
        bands = self.seg_faces(ev, pot, SegTag.Band)
        seg = self.mouth_segment(ev, pot, bands)
        mouth = bands[seg]

        node = doc.insert(Node.shell(doc.output(pot, 0), Formula.length_in(self.WALL, m), Opening([mouth], OpeningMode.Flat)))
        ev = evaluate(doc)
        body = ev.value(node).body()
        body.validate()
        faces = NamePat.of_kind(EntityKind.Face)
        rim = ev.select(node, Selector.of(faces.seg(SegPat.tag(SegTag.Rim))))
        self.assertEqual(len(rim), 1, "one designated chart, one rim")
        origin = ev.face_frame(node, rim[0]).origin
        self.assertAlmostEqual(origin[1].meters, self.Y_MOUTH, delta=1e-12)
        self.assertAlmostEqual(origin[0].meters, 0.0, delta=1e-12)
        # The rim wears the designated face's name.
        self.assertIn(mouth, rim[0])

    def test_the_lid_rolls_the_three_rims_it_names(self):
        doc = Doc()
        _sealed, _cup, sharp, lid, *_ = self.teapot(doc, attach=False)
        ev = evaluate(doc)

        # The sharp lid against its closed forms: the dome by
        # Archimedes, the rest by the stack, the vent bored through.
        flange_h = self.Y_FLANGE - self.LID_BASE
        v_dome, a_dome = self.sphere_zone(self.DOME_R, self.DOME_C, self.Y_FLANGE, self.Y_KNOB)
        v_lid = (
            v_dome
            + self.frustum_volume(self.R_FLANGE, self.R_NECK, flange_h)
            + math.pi * self.R_KNOB**2 * (self.Y_TOP - self.Y_KNOB)
            - math.pi * self.R_VENT**2 * (self.Y_TOP - self.LID_BASE)
        )
        a_lid = (
            a_dome
            + self.frustum_lateral(self.R_FLANGE, self.R_NECK, flange_h)
            + 2 * math.pi * self.R_KNOB * (self.Y_TOP - self.Y_KNOB)
            + self.annulus(self.R_KNOB, self.R_VENT)
            + self.annulus(self.R_FLANGE, self.R_VENT)
            + 2 * math.pi * self.R_VENT * (self.Y_TOP - self.LID_BASE)
        )
        sharp_body = ev.value(sharp).body()
        sharp_body.validate()
        sharp_props = pinned(sharp_body)
        self.close(sharp_props.volume, v_lid, "sharp lid V")
        self.close(sharp_props.surface_area, a_lid, "sharp lid A")
        self.assertEqual(len(ev.all_faces(sharp)), 6, "one full wall per segment")

        rolled = ev.value(lid).body()
        rolled.validate()
        # Three annulus bands, each (+1 vertex, +2 edges, +1 face).
        self.assertEqual(len(ev.all_vertices(lid)), 9)
        self.assertEqual(len(ev.all_edges(lid)), 16)
        self.assertEqual(len(ev.all_faces(lid)), 9)
        # Every band is a TORUS — what sharing an axis of revolution
        # buys — and there are exactly three.
        tori = ev.select_where(
            lid,
            Selector.of(NamePat.of_kind(EntityKind.Face)),
            [GeomPred.surface_kind(SurfaceKind.Torus)],
        )
        self.assertEqual(len(tori), 3, "three rims, three bands")
        # And they are the three bands the SCENE's rims carve, said by
        # their spine stations against the closed forms — the knob's
        # ball rides one roll below its top, the flange's one roll
        # above the underside, and the dome's foot where the cone's
        # offset line cuts the sphere's offset circle. A band count
        # alone cannot say WHICH rims rolled; these can.
        self.assertEqual(
            sorted(round(ev.face_frame(lid, n).origin[1].meters, 12) for n in tori),
            sorted(
                round(y, 12)
                for y in (
                    self.Y_TOP - self.ROLL,
                    self.LID_BASE + self.ROLL,
                    self.dome_foot_band_station(),
                )
            ),
        )
        # Each convex rim's roll REMOVES material, and less than the
        # corner square swept round its own rim (Pappus).
        removed = sharp_props.volume - pinned(rolled).volume
        cap = sum(
            2 * math.pi * r * self.ROLL**2
            for r in (self.R_KNOB, self.R_FLANGE, self.R_NECK)
        )
        self.assertGreater(removed, 0.0)
        self.assertLess(removed, cap)

    @slow_set
    def test_the_spout_is_placed_and_the_handle_is_a_tube(self):
        doc = Doc()
        _sealed, _cup, _sharp, _lid, spout_body, spout, handle, _joins = self.teapot(doc)
        ev = evaluate(doc)

        # WHERE the placement PUT it, measured off the placed body —
        # not re-derived from the same trigonometry the placement used,
        # and not read at a point the rotation fixes. A loft names its
        # two ends `Cap(Start)` and `Cap(End)` outright, which is a
        # better handle than a segment index: the name asks for the end
        # rather than for a position in a meridian a re-order could
        # move. Both are annuli, because the sections are. Read at the
        # placement, whose copy carries the loft's cap names verbatim.
        def one_cap(node, end):
            cap = NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.Cap).side(end))
            found = ev.select(node, Selector.of(cap))
            self.assertEqual(len(found), 1, "a loft has exactly one cap per end")
            return found[0]

        root, tip = one_cap(spout_body, CapEnd.Start), one_cap(spout_body, CapEnd.End)
        placed_root = one_cap(spout, CapEnd.Start)
        placed_tip = one_cap(spout, CapEnd.End)
        # The loft's own coordinates are its first section's; the
        # scene's view of the unplaced spout is `to_spout_frame` of them.
        before = self.to_spout_frame(ev.face_frame(spout_body, tip).origin)
        after = ev.face_frame(spout, placed_tip)
        exact = self.placed(tuple(c.meters for c in before))
        for got, want, axis in zip(after.origin, exact, "xyz", strict=True):
            self.assertAlmostEqual(
                got.meters, want, delta=1e-15, msg=f"the placed tip annulus's {axis}"
            )
        # POSITION evidence is the TIP's alone, and that is a change the
        # shape forced. The root cap is the section at station 0, whose
        # frame origin is the spine's start — and the spout is built
        # with that start AT its own origin, which is ON the rotation's
        # fixed axis, where `R*0 + t = t` for any angle whatsoever. So
        # the tip is asserted off-axis and the root carries ORIENTATION
        # evidence instead: a translation cannot rotate a normal.
        self.assertGreater(math.hypot(before[0].meters, before[1].meters), 1e-3)
        root_before = ev.face_frame(spout_body, root).origin
        self.assertLess(
            math.hypot(*(c.meters for c in root_before)),
            1e-15,
            "`Cap(Start)` is station 0, at the spout's own origin",
        )
        # The ROOT section's normal is the tangent at station 0, which
        # the stations put on the spout's own +y — so its image is
        # SPOUT_DIR.
        self.assertAlmostEqual(
            abs(
                sum(
                    a * b
                    for a, b in zip(
                        ev.face_frame(spout, placed_root).axis, self.SPOUT_DIR, strict=True
                    )
                )
            ),
            1.0,
            delta=1e-15,
            msg="the placed root annulus's normal is SPOUT_DIR",
        )
        # And the TIP's normal measures the BEND as well as the turn:
        # it is the tangent at SPOUT_BEND, so its image is a direction
        # neither the placement nor the spine determines alone.
        tip_exact = self.placed_direction(
            (math.sin(self.SPOUT_BEND), math.cos(self.SPOUT_BEND), 0.0)
        )
        self.assertAlmostEqual(
            abs(sum(a * b for a, b in zip(after.axis, tip_exact, strict=True))),
            1.0,
            delta=1e-15,
            msg="the placed tip annulus's normal is the bend under the turn",
        )
        # The angle's cosine and sine are a libm's answer, so they are
        # REPORTED and not asserted: on this platform they come back
        # as the direction's own components, and a bitwise pin here
        # would gate CI on one platform's last ulp.
        turn = math.atan2(-self.SPOUT_DIR[0], self.SPOUT_DIR[1])
        print(f"      spout turn: cos {math.cos(turn)!r}, sin {math.sin(turn)!r}")

        # **The closed form a BENT tube still has.** A bend about a
        # spine through the sections' own CENTRES is volume-neutral: the
        # volume element is `(1 - k*x) dA ds` with `x` toward the
        # curvature centre, and a centred section's first moment is zero.
        # So the tube is as large as the STRAIGHTENED one, and the same
        # cancellation runs over the lateral area. The fitted skin is not
        # quite that tube: its volume stands two parts per million off,
        # and the skin's own is `spout_skin_volume`.
        bore = self.SPOUT_BORE
        v_spout = (1 - bore * bore) * self.frustum_volume(
            self.SPOUT_R0, self.SPOUT_R1, self.SPOUT_LEN
        )
        a_spout = (
            self.frustum_lateral(self.SPOUT_R0, self.SPOUT_R1, self.SPOUT_LEN)
            + self.frustum_lateral(
                bore * self.SPOUT_R0, bore * self.SPOUT_R1, self.SPOUT_LEN
            )
            + self.annulus(self.SPOUT_R0, bore * self.SPOUT_R0)
            + self.annulus(self.SPOUT_R1, bore * self.SPOUT_R1)
        )
        placed = ev.value(spout).body()
        placed.validate()
        props = pinned(placed)

        # **These walls are RATIONAL, so they are QUADRATURE faces and
        # the answer is an ENCLOSURE**, where every analytic body on
        # this page publishes a pad of exactly 0. An uncut wall is read
        # once, to its rounding, so the volume's bracket is as narrow as
        # that, and what is asserted is that it holds the skin's own
        # volume, whose sums are themselves rounded.
        skin = self.spout_skin_volume()
        self.assertLessEqual(
            abs(props.volume - skin),
            props.volume_pad + 64 * math.ulp(skin),
            "the canal's V is inside the certified enclosure",
        )
        self.assertLess(abs(skin - v_spout), 1e-5 * v_spout, "the skin is a bent tube's")
        self.assertLessEqual(
            abs(props.surface_area - a_spout),
            props.area_pad,
            "the canal's A is inside the certified enclosure",
        )
        # The pads are not vacuous: an ANALYTIC body publishes exactly
        # 0, so a bracket claim on THIS body is a claim only because
        # these walls are quadrature faces.
        self.assertGreater(props.volume_pad, 0.0, "a fitted skin publishes a pad")
        self.assertGreater(props.area_pad, 0.0, "on both readings")

        # The handle by Pappus on its own disc.
        sweep = 2 * (math.pi / 2 + self.HANDLE_OVER)
        v_handle = sweep * self.HANDLE_R * math.pi * self.HANDLE_TUBE**2
        a_handle = (
            sweep * self.HANDLE_R * 2 * math.pi * self.HANDLE_TUBE
            + 2 * math.pi * self.HANDLE_TUBE**2
        )
        tube = ev.value(handle).body()
        tube.validate()
        self.close(pinned(tube).volume, v_handle, "handle V")
        self.close(pinned(tube).surface_area, a_handle, "handle A")

    @slow_set
    def test_the_handle_join_builds_and_the_spout_join_builds_or_refuses_typed(self):
        doc = Doc()
        _sealed, cup, _sharp, _lid, _spout_body, spout, handle, joins = self.teapot(doc)
        ev = evaluate(doc)
        handle_join, spout_join = joins

        # handle union vessel: PAST the operand gate, because the
        # handle's torus is on the union's kind roster; PAST the
        # maximal-faces precondition, since a full revolve sweeps the
        # vessel's planar walls whole; PAST the section, whose sphere x
        # torus loops are carried, matched and seated; and PAST the
        # result's validation, since the vessel's chorded sphere face
        # and the handle's chorded torus face measure through the
        # rotational lane.
        self.assertTrue(ev.succeeded(handle_join))
        joined_body = ev.value(handle_join).body()
        joined_body.validate()
        # Held to what a union must satisfy, from the operands' own
        # readings: no smaller than either, and short of their sum by
        # a real overlap (the handle's roots are set into the wall).
        v_join = pinned(joined_body).volume
        v_cup = pinned(ev.value(cup).body()).volume
        v_handle = pinned(ev.value(handle).body()).volume
        self.assertGreater(v_join, max(v_cup, v_handle))
        self.assertLess(v_join, v_cup + v_handle)

        # spout union vessel: the kernel's frontier, which moves as
        # the kernel grows. The row holds what the binding owes either way: a union that
        # builds is a valid body held to the bounds the handle's is,
        # and one that refuses arrives as a typed boolean `EvaluationError`
        # whose message is prose, never a panic or a `Debug` dump.
        if ev.succeeded(spout_join):
            spout_join_body = ev.value(spout_join).body()
            spout_join_body.validate()
            v_spout_join = pinned(spout_join_body).volume
            v_spout = pinned(ev.value(spout).body()).volume
            self.assertGreater(v_spout_join, max(v_cup, v_spout))
            self.assertLess(v_spout_join, v_cup + v_spout)
            return
        with self.assertRaises(EvaluationError) as caught:
            ev.value(spout_join)
        refusal = caught.exception
        self.assertEqual(refusal.kind, "boolean")
        self.assertNotIn(" { ", str(refusal))


class TestTorusvessel(unittest.TestCase):
    """Tour scene `torusvessel` (row 45, demos/tour/src/torusvessel.rs):
    the teapot's belly with its arc centre pushed OFF the axis, so the
    wall is a TORUS — the shape `teapot`'s wall 1 used to pin as
    unhollowable — hollowed by `Node.shell` with an EMPTY open list,
    which is the sealed hollow.

    It rides here with `TestTeapot` because it is that scene's own
    frontier said as a part, and because both rows were waiting on the
    same thing: the shell node, and a Python row that executes the
    scene (`docs/guide/north-star-audit.md`'s discipline). The
    document says it in the same five nodes the vessel corpus does —
    frame, in-plane axis, profile, revolve, shell — with `arc_to` about
    a centre the axis does not pass through.

    The oracle is the scene's own closed form at two thicknesses: the
    boundary moved inward by `t` is a foot cylinder, a torus band over
    `u ∈ [-a', a']` and a neck, so the wall is one form evaluated
    twice and differenced. A quarter of the same vessel (row 58) is held
    to a cavity summed by slices. Row 46 (`torusvesselcup`) has no test
    here.
    """

    R_FOOT: ClassVar[float] = 5.0 / 64.0
    R_BAND: ClassVar[float] = 9.0 / 64.0
    R_NECK: ClassVar[float] = 7.0 / 64.0
    Y_FOOT: ClassVar[float] = 4.0 / 64.0
    Y_SHOULDER: ClassVar[float] = 12.0 / 64.0
    Y_MOUTH: ClassVar[float] = 24.0 / 64.0
    R_TUBE: ClassVar[float] = 5.0 / 64.0
    A_HALF: ClassVar[float] = 4.0 / 64.0
    H_TUBE: ClassVar[float] = 8.0 / 64.0
    #: The BELLIED centre: 3/64 inside the junctions' radius, so the
    #: arc bulges AWAY from the axis and the material is the tube's own
    #: inside — the sense whose inward wall moves the minor radius IN.
    R_BELLIED: ClassVar[float] = 6.0 / 64.0
    WALL: ClassVar[float] = 1.0 / 128.0

    def junction_rho(self, t):
        """The shoulder x band corner in closed form: the moved
        shoulder plane stands `a - t` from the tube's centre and the
        moved profile circle has radius `r - t` about `(R, h_c)`."""
        r, a = self.R_TUBE - t, self.A_HALF - t
        return self.R_BELLIED + math.sqrt(r * r - a * a)

    def boundary(self, t):
        """`(volume, area)` of the solid the vessel's boundary bounds,
        moved inward by `t`.

        **This is `demos/tour/src/torusvessel.rs::boundary` restated at
        `sense = +1`, not an independent derivation.** The scene's form
        carries both senses of the band — bellied and waisted — and
        this row authors only the bellied vessel, so the sign is fixed
        and the `s` factors fall out. Restating rather than deriving is
        the same choice every row in this file makes: the oracle is the
        SCENE's, and what this row adds is that the Python document
        answers it.

        Every station moves along its own inward normal, so the three
        runs keep their heights and only the radii move; the band's
        volume is `pi∫rho^2 du` term by term and its area is Pappus on
        the arc, `4 pi r' (R theta0 + a')`."""
        big_r = self.R_BELLIED
        r, a = self.R_TUBE - t, self.A_HALF - t
        theta0 = math.asin(a / r)
        foot, neck = self.R_FOOT - t, self.R_NECK - t
        junction = self.junction_rho(t)

        v_band = math.pi * (
            2 * a * big_r * big_r
            + 2 * big_r * (a * math.sqrt(r * r - a * a) + r * r * theta0)
            + 2 * r * r * a
            - 2 * a**3 / 3.0
        )
        volume = (
            math.pi * foot * foot * self.Y_FOOT
            + v_band
            + math.pi * neck * neck * (self.Y_MOUTH - self.Y_SHOULDER)
        )
        a_band = 4 * math.pi * r * (big_r * theta0 + a)
        area = (
            math.pi * foot * foot
            + 2 * math.pi * foot * self.Y_FOOT
            + math.pi * (junction * junction - foot * foot)
            + a_band
            + math.pi * (junction * junction - neck * neck)
            + 2 * math.pi * neck * (self.Y_MOUTH - self.Y_SHOULDER)
            + math.pi * neck * neck
        )
        return volume, area

    def meridian(self):
        """Base disc, foot, lower shoulder, ONE ARC about a centre off
        the axis, upper shoulder, neck, mouth disc."""
        return (
            start((0 * m, 0 * m))
            .line_to((self.R_FOOT * m, 0 * m))
            .line_to((self.R_FOOT * m, self.Y_FOOT * m))
            .line_to((self.R_BAND * m, self.Y_FOOT * m))
            .arc_to(
                Center(
                    c=(self.R_BELLIED * m, self.H_TUBE * m),
                    winding=ArcSweep.Ccw,
                    p=(self.R_BAND * m, self.Y_SHOULDER * m),
                )
            )
            .line_to((self.R_NECK * m, self.Y_SHOULDER * m))
            .line_to((self.R_NECK * m, self.Y_MOUTH * m))
            .line_to((0 * m, self.Y_MOUTH * m))
            .line_to(Start)
        )

    def vessel(self, doc):
        """The meridian revolved, then the sealed hollow, which is
        `Node.shell` with nothing designated open."""
        operand = fully_revolved(doc, teapot_axis(), self.meridian())
        return operand, doc.insert(Node.shell(doc.output(operand, 0), Formula.length_in(self.WALL, m), None))

    def test_a_torus_walled_vessel_hollows_through_the_document(self):
        doc = Doc()
        operand, sealed = self.vessel(doc)
        ev = evaluate(doc)

        v_out, a_out = self.boundary(0.0)
        body = ev.value(operand).body()
        body.validate()
        props = pinned(body)
        self.assertLess(abs((props.volume - v_out) / v_out), 1e-12)
        self.assertLess(abs((props.surface_area - a_out) / a_out), 1e-12)
        self.assertEqual(props.volume_pad, 0.0, "closed forms need no pad")
        # The band IS a torus, which is the whole point of the row: the
        # same two junction stations about the other centre on their
        # perpendicular bisector.
        self.assertEqual(
            len(
                ev.select_where(
                    operand,
                    Selector.of(NamePat.of_kind(EntityKind.Face)),
                    [GeomPred.surface_kind(SurfaceKind.Torus)],
                )
            ),
            1,
            "one band, one face across its one seam meridian",
        )

        v_cav, a_cav = self.boundary(self.WALL)
        hollow = ev.value(sealed).body()
        hollow.validate()
        props_s = pinned(hollow)
        self.assertLess(abs((props_s.volume - (v_out - v_cav)) / (v_out - v_cav)), 1e-12)
        self.assertLess(
            abs((props_s.surface_area - (a_out + a_cav)) / (a_out + a_cav)), 1e-12
        )
        # The operand's 7 faces twice (every wall swept whole): the
        # cavity is that same boundary offset inward, inserted whole
        # through the shared void door.
        self.assertEqual(len(ev.all_faces(operand)), 7)
        self.assertEqual(len(ev.all_faces(sealed)), 14)
        self.assertEqual(len(ev.all_vertices(sealed)), 12)
        self.assertEqual(len(ev.all_edges(sealed)), 18)

    def quarter_cavity(self, t):
        """The scene's `quarter_cavity`: a slice is a quarter disc of the
        moved boundary's radius, less a strip `t` wide along each of its
        straight sides. The band's slices are summed by Simpson's rule."""

        def slice_area(rho):
            chord = math.sqrt(rho * rho - t * t)
            return rho * rho * (math.pi / 4 - math.asin(t / rho)) - t * (chord - t)

        def band(u):
            return slice_area(self.R_BELLIED + math.sqrt((self.R_TUBE - t) ** 2 - u * u))

        a, steps = self.A_HALF - t, 4096
        at = [band(2 * a * k / steps - a) for k in range(steps + 1)]
        summed = (at[0] + at[-1] + 4 * sum(at[1:-1:2]) + 2 * sum(at[2:-1:2])) * 2 * a / steps / 3
        return (
            slice_area(self.R_FOOT - t) * self.Y_FOOT
            + summed
            + slice_area(self.R_NECK - t) * (self.Y_MOUTH - self.Y_SHOULDER)
        )

    def test_a_quarter_of_the_vessel_hollows_with_a_wall_behind_its_flat_sides(self):
        """Tour scene `torusvesselquarter` (row 58)."""
        doc = Doc()
        profile = doc.insert(Node.profile(self.meridian()))
        quarter = doc.insert(Node.revolve(profile, teapot_axis(), Formula.angle_in(90, deg)))
        hollow = doc.insert(
            Node.shell(doc.output(quarter, 0), Formula.length_in(self.WALL, m), None)
        )
        ev = evaluate(doc)
        body = ev.value(hollow).body()
        body.validate()
        want = self.boundary(0.0)[0] / 4 - self.quarter_cavity(self.WALL)
        # The cavity's torus wall and its flat ones are bounded by spirics,
        # and are measured by quadrature: the closed form is in the
        # enclosure.
        props = pinned(body)
        self.assertLess(props.volume_pad, 1e-7 * want)
        self.assertLess(abs(props.volume - want), props.volume_pad + 1e-12 * want)
        self.assertEqual(len(ev.all_faces(hollow)), 2 * 9)
        self.assertEqual(len(ev.all_vertices(hollow)), 2 * 14)


class TestBench(unittest.TestCase):
    """Tour scenes `bench`, `bench60` and `bench90` (rows 44, 53 and 54),
    demos/tour/src/assembly.rs: a mated bench with a crate on its shelf,
    turned about a turntable's axis by one document parameter. The
    documents are `bench_scene.bench`'s; the flat-pack beside the first
    is `test_assembly_author.TestBenchLayout`'s.

    The oracle is the tour's: every corner is its part's own corner,
    carried by the translation the model's dimensions state and then
    turned about the pivot, composed here."""

    def test_the_bench_turns_about_its_pivot(self):
        scratch = tempfile.TemporaryDirectory(prefix="pncad-bench-")
        self.addCleanup(scratch.cleanup)
        store = Workspace(scratch.name)
        refs = []
        for part in (bench_scene.post(), bench_scene.shelf(), bench_scene.crate()):
            store.create(part, missing="refuse")
            refs.append(DocRef(part.id, content_pin(part)))
        doc, _, turned = bench_scene.bench(store, *refs)

        section, height = bench_scene.POST_SECTION, bench_scene.POST_HEIGHT
        length, depth = bench_scene.SHELF_LENGTH, bench_scene.SHELF_DEPTH
        width, crate_depth = bench_scene.CRATE_WIDTH, bench_scene.CRATE_DEPTH
        inset = (depth - section) / 2.0
        top = height + bench_scene.SHELF_THICKNESS
        # Each part's corner nearest the origin, and its size.
        parts = [
            ((0.0, inset, 0.0), (section, section, height)),
            ((0.0, 0.0, height), (length, depth, bench_scene.SHELF_THICKNESS)),
            ((length - section, inset, 0.0), (section, section, height)),
            (
                ((length - width) / 2.0 + bench_scene.CRATE_SLIDE, (depth - crate_depth) / 2.0, top),
                (width, crate_depth, bench_scene.CRATE_HEIGHT),
            ),
        ]
        square = [
            tuple(o + c * s for o, c, s in zip(origin, corner, size, strict=True))
            for origin, size in parts
            for corner in itertools.product((0, 1), repeat=3)
        ]
        material = 2 * bench_scene.POST_VOLUME + bench_scene.SHELF_VOLUME + bench_scene.CRATE_VOLUME

        prior = evaluate(doc, resolver=store)
        for degrees in bench_scene.SWINGS:
            with self.subTest(swing=degrees):
                swing = math.radians(degrees)
                doc.apply(DocEdit.set_var_value(VarName("swing"), FreeValue.angle(swing * rad)))
                ev = evaluate(doc, resolver=store, prior=prior)
                self.assertEqual(ev.recomputed, 1, "a swing re-runs the copy on the turntable alone")
                self.assertAlmostEqual(pinned(ev.value(turned).body()).volume, material, delta=1e-12)

                px, py, _ = bench_scene.PIVOT
                cos, sin = math.cos(swing), math.sin(swing)
                left = [
                    (px + cos * (x - px) - sin * (y - py), py + sin * (x - px) + cos * (y - py), z)
                    for x, y, z in square
                ]
                for name in ev.all_vertices(turned):
                    at = [c.meters for c in ev.vertex_position(turned, name)]
                    met = [q for q in left if math.dist(at, q) < 1e-12]
                    self.assertEqual(len(met), 1, f"{name} at {at}")
                    left.remove(met[0])
                self.assertEqual(left, [], "every corner is met")

                overlaps = [f for f in run_checks(doc, ev).findings if f.check == CheckId.AtRest]
                self.assertEqual(overlaps, [], "the seats touch and nothing overlaps")
                prior = ev


class TestTwopeg(unittest.TestCase):
    """Tour scene `twopeg` (row 39), demos/tour/src/twopeg.rs: two
    plates that locate on each other three ways at once — the mating
    plane, and each peg's wall against its own bore's wall.

    The two PARTS are ordinary work: plate P is a plate with two pegs
    unioned on (transverse curved booleans, `bossplate`'s lane), plate
    Q the same plate with two through-bores subtracted, both in plate
    P's coordinates, and the apart framing lifts Q by a rigid placement.

    The MATE is ordinary work too: its three contacts are one planar
    `Rest` and two CYLINDRICAL ones, and the union's margins decide
    each one carrier and glue it (D10), so the mate is one body."""

    PLATE: ClassVar[tuple] = (6.0, 4.0, 1.0)
    PEG_R: ClassVar[float] = 0.5
    PEG_X: ClassVar[tuple] = (2.0, 4.0)
    PEG_Y: ClassVar[float] = 2.0
    ENGAGE: ClassVar[float] = 1.0

    def plate(self, doc, z0, on=None):
        """The plate, standing `z0` up against `on` where it is
        combined with it."""
        x, y, _ = self.PLATE
        outline = (
            start((0 * m, 0 * m))
            .line_to((x * m, 0 * m))
            .line_to((x * m, y * m))
            .line_to((0 * m, y * m))
            .line_to(Start)
        )
        profile = doc.insert(Node.profile(outline))
        body = doc.insert(Node.extrude(profile, Formula.length_in(self.PLATE[2], m)))
        return body if on is None else against(doc, on, body, z0)

    def peg(self, doc, cx, z0, h, on):
        """The radius-0.5 rim as THREE 120° arcs of one carrier —
        `circle_split`, as the scene writes it, because the split
        count is part of what the seam looks like."""
        rim = circle_split((cx * m, self.PEG_Y * m), self.PEG_R * m, 3, 0 * deg)
        profile = doc.insert(Node.profile(rim))
        body = doc.insert(Node.extrude(profile, Formula.length_in(h, m)))
        return against(doc, on, body, z0)

    def parts(self, doc):
        plain = self.PLATE[0] * self.PLATE[1] * self.PLATE[2]
        stub = math.pi * self.PEG_R**2 * self.ENGAGE
        root = p = self.plate(doc, 0.0)
        for cx in self.PEG_X:
            boss = self.peg(
                doc, cx, 0.4, self.PLATE[2] - 0.4 + self.ENGAGE, root
            )
            p = doc.insert(Node.union([p, boss]))
        q = self.plate(doc, self.PLATE[2], on=root)
        for cx in self.PEG_X:
            cutter = self.peg(doc, cx, self.PLATE[2] - 0.2, self.PLATE[2] + 0.4, root)
            q = doc.insert(Node.subtract(q, cutter))
        return p, q, plain + 2 * stub, plain - 2 * stub

    def test_twopeg_apart_is_two_parts_and_a_rigid_lift(self):
        doc = Doc()
        p, q, v_p, v_q = self.parts(doc)
        lifted = placed(doc, q, Frame.translation((0 * m, 0 * m, 1.6 * m)))
        ev = evaluate(doc)
        for node, want in ((p, v_p), (q, v_q), (lifted, v_q)):
            body = ev.value(node).body()
            body.validate()
            self.assertAlmostEqual(
                pinned(body).volume, want, delta=1e-12
            )

    def test_the_mate_glues_at_the_additive_oracle(self):
        """Row 39's mate, through the curated surface, end to end: the
        union GLUES the mating plane, both peg fits and the six flush
        walls at the scene's own exactly-additive oracle,
        2·6·4·1 = 48."""
        doc = Doc()
        p, q, _, _ = self.parts(doc)
        mated = doc.insert(Node.union([p, q]))
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(mated))
        body = ev.value(mated).body()
        body.validate()
        self.assertAlmostEqual(pinned(body).volume, 48.0, delta=1e-12)


# ------------------------------------------------------------------
# The gap LIB-G11 closed: G11, the ladder's steps 4 and 5.
#
# G11 was never a STOP's blocker — it is the one gap this page
# anchors to the generic ladder every scene is held to (*author →
# validate → measure → tessellate → cross-check → export*), which is
# why closing it moves no mark. What it buys is that the ladder now
# runs whole from Python, so this class runs it whole on two scenes
# the page already grades YES, and cross-checks each against the
# oracle its row asserts.
#
# The mesh measure is the CALLER's own divergence-theorem sum over
# the bound triangles (`test_mesh.mesh_signed_volume`), and closure
# is decided on shared position INDICES
# (`test_mesh.unmatched_half_edges`) — two computations that touch no
# kernel measure, which is what makes agreeing with one evidence.
# ------------------------------------------------------------------

from test_mesh import mesh_signed_volume, unmatched_half_edges  # noqa: E402


class TestClevis(unittest.TestCase):
    """Tour scene `clevis` (row 52): half a foot, one ear standing on it
    and the ear's hub, mirrored across the foot's own mid-plane, unioned
    and bored through both ears, and its pin through the bore.

    The hub is sketched on the ear's outer face. The scene draws the ear
    down to the foot's top, and thins the foot in one edit, which the ear
    follows. A Python `Chain` cannot close on a smooth seam
    (`Start.arrives_tangent()`), and every corner of the ear that a chain
    could start at is on the trace
    (`work/pydoor/python-writes-no-formula-into-a-path-step.md`, option
    2). So here the ear repeats the foot's height as a number, and each
    height is a document of its own.

    Oracle, the scene's own (`part_volume`): two halves less the bore,
    `2.5 + 13π/256` at the height drawn, and `1.8 + 13π/256` at the
    thinner foot that the scene edits it to. A copy of the half slid
    across the mid-plane has that volume too, so each vertex's reflection
    is looked for as well.

    The document claims the pin's play in the bore, as the scene's does.
    Python has no door that decides the claim
    (`work/bind/certified-analysis-half-compiles-into-the-wheel-unbound.md`),
    so what is checked is that it is recorded, and where the pin stands."""

    GAP, EAR, EAR_R, PIN_Y = 0.5, 0.25, 0.5, 1.5
    HUB_R, HUB, BORE_R, PAST = 0.375, 0.125, 0.25, 0.125
    PIN_R, PROUD = 15 / 64, 0.25

    def about_the_pin(self, r):
        return circle((0 * m, self.PIN_Y * m), r * m)

    def clevis(self, foot_h):
        doc = Doc()
        foot = doc.insert(Node.profile(rectangle((0 * m, foot_h / 2 * m), 2 * m, foot_h * m)))
        foot = doc.insert(Node.extrude(foot, 1 * m))
        r, pin = self.EAR_R, self.PIN_Y
        ear = (
            start((-r * m, foot_h * m))
            .line_to((r * m, foot_h * m))
            .line_to((r * m, pin * m))
            .tangent()
            .arc_to(End((-r * m, pin * m)))
            .tangent()
            .line_to(Start)
        )
        ear = doc.insert(Node.extrude(doc.insert(Node.profile(ear)), self.EAR * m))
        ear = joined(doc, foot, ear, slid(0, 0, self.GAP))

        ev = evaluate(doc)
        outer = max(
            (f for f in ev.all_faces(ear) if ev.face_carrier_kind(ear, f) == SurfaceKind.Plane),
            key=lambda f: ev.face_frame(ear, f).origin[2].meters,
        )
        hub = doc.draw_on_face(ear, outer, self.about_the_pin(self.HUB_R))
        hub = doc.insert(Node.extrude(hub, self.HUB * m))
        half = doc.insert(Node.union([foot, ear, hub]))

        mid_plane = plane_on(doc, foot, (0.0, 0.0, 0.0), (0.0, 0.0, -1.0))
        whole = doc.insert(Node.union([half, doc.insert(Node.mirror(half, mid_plane))]))
        bore = self.bar(doc, foot, self.BORE_R, self.PAST)
        pin = self.bar(doc, foot, self.PIN_R, self.PROUD)
        return doc, doc.insert(Node.subtract(whole, bore)), pin

    def bar(self, doc, foot, r, past):
        """A round bar about the pin's axis, `past` each hub."""
        long = 2 * (self.GAP + self.EAR + self.HUB + past)
        bar = doc.insert(Node.profile(self.about_the_pin(r)))
        bar = doc.insert(Node.extrude(bar, long * m))
        return joined(doc, foot, bar, slid(0, 0, -long / 2))

    def test_it_builds_at_the_scenes_volume(self):
        for foot_h, straight in ((0.5, 2.5), (0.3, 1.8)):
            with self.subTest(foot_h=foot_h):
                doc, part, _ = self.clevis(foot_h)
                ev = evaluate(doc)
                body = ev.value(part).body()
                body.validate()
                want = straight + 13 * math.pi / 256
                self.assertAlmostEqual(pinned(body).volume, want, delta=1e-9)
                at = [
                    tuple(c.meters for c in ev.vertex_position(part, v))
                    for v in ev.all_vertices(part)
                ]
                for x, y, z in at:
                    self.assertTrue(
                        any(math.dist((x, y, -z), q) <= 1e-12 for q in at),
                        f"no vertex at the reflection of {(x, y, z)}",
                    )

    def test_its_pin_stands_in_the_bore_and_the_play_is_claimed(self):
        doc, part, pin = self.clevis(0.5)
        ev = evaluate(doc)
        end = self.GAP + self.EAR + self.HUB + self.PROUD
        body = ev.value(pin).body()
        body.validate()
        self.assertAlmostEqual(pinned(body).volume, math.pi * self.PIN_R**2 * 2 * end, delta=1e-9)
        at = sorted(
            tuple(c.meters for c in ev.vertex_position(pin, v)) for v in ev.all_vertices(pin)
        )
        want = [(x, self.PIN_Y, z) for x in (-self.PIN_R, self.PIN_R) for z in (-end, end)]
        for got, wanted in zip(at, want, strict=True):
            self.assertLess(math.dist(got, wanted), 1e-12)

        # As the pin and the part are, whole.
        seats = [(node, ev.all_bodies(node)[0]) for node in (pin, part)]
        play = doc.insert(Node.clearance(*seats, at_least=Formula.length_in(1 / 128, m)))
        verdict = evaluate(doc).value(play).assertion()
        self.assertEqual((verdict.status, verdict.refusal), ("Refused", "needs_certifying_lane"))


class TestMeshCrossCheck(unittest.TestCase):
    def test_chute_meshes_to_its_own_exact_volume(self):
        """Row 6's scene, all six rungs. `chute` is the page's own
        cleanest YES — one profile, one revolve, no booleans — and it
        is CURVED, so the mesh measure approaches the exact one from
        inside rather than reproducing it."""
        poly = [
            (1.0, 0.0), (1.75, 0.0), (1.75, 0.625), (1.5625, 0.625),
            (1.5625, 0.1875), (1.1875, 0.1875), (1.1875, 0.625), (1.0, 0.625),
        ]
        doc = Doc()
        profile = doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in poly]))
        # The axis is the profile's own +y.
        axis = Pose2Def.moved("y")
        chute = doc.insert(Node.revolve(profile, axis, Formula.angle_in(270, deg)))

        body = evaluate(doc).value(chute).body()
        body.validate()
        exact = pinned(body).volume
        self.assertAlmostEqual(exact, (1287 / 2048) * math.pi, delta=1e-12)

        # Measured: 1.2e-4 relative at 0.5 mm, 2.4e-5 at 0.1 mm —
        # first order in δ, as the chordal certificate says. The pin
        # is one significant figure clear of the measurement.
        mesh = body.tessellate(0.1 * mm)
        self.assertEqual(unmatched_half_edges(mesh), [])
        measured = mesh_signed_volume(mesh)
        self.assertGreater(measured, 0.0, "the winding is outward")
        self.assertLess(abs(measured - exact) / exact, 1e-4)

    def test_the_letterform_prism_meshes_exactly(self):
        """Row 32's `T` (`T_LETTER`): every face is planar, so the
        triangulation is EXACT and the two measures agree at rounding
        level. The prism's exact volume, (stem 0.5*2.5 + bar 3*0.5)
        times the 2 extrusion = 5.5, is asserted of both."""
        doc = Doc()
        prism = letter(doc, T_LETTER, YZ, 2.0)

        body = evaluate(doc).value(prism).body()
        body.validate()
        self.assertAlmostEqual(pinned(body).volume, 5.5, delta=1e-12)

        mesh = body.tessellate(1 * mm)
        self.assertEqual(unmatched_half_edges(mesh), [])
        self.assertLess(abs(mesh_signed_volume(mesh) - 5.5), 1e-12)

    def test_the_mesh_and_the_stl_agree_facet_for_facet(self):
        """Step 6 for the mesh half: the binary file's declared facet
        count is the mesh's own, so what was exported is what was
        cross-checked."""
        doc = Doc()
        profile = doc.insert(
            Node.polygon(
                [
                    (Formula.length_in(0, m), Formula.length_in(0, m)),
                    (Formula.length_in(1, m), Formula.length_in(0, m)),
                    (Formula.length_in(1, m), Formula.length_in(1, m)),
                    (Formula.length_in(0, m), Formula.length_in(1, m)),
                ],
            )
        )
        cube = doc.insert(Node.extrude(profile, Formula.length_in(1, m)))
        mesh = evaluate(doc).value(cube).body().tessellate(1 * mm)
        data = mesh.to_stl_binary(header="pncad north-star audit")
        self.assertEqual(
            int.from_bytes(data[80:84], "little"), mesh.triangle_count
        )
        self.assertEqual(
            mesh.to_stl_ascii(solid_name="cube").count("facet normal"),
            mesh.triangle_count,
        )


class TestTubeAndHollowTube(unittest.TestCase):
    """Tour scenes `tube_along_arc` (row 24), `hollowelbow` (row 26)
    and `hollowtorus` (row 27), through the recipe doors LIB-TUBE
    opened.

    Two doors, because a solid tube and a hollow one are different
    artifacts (the #1205 ruling): `Node.tube` and `Node.hollow_tube`,
    and the wall is a REQUIRED argument on the second rather than an
    optional one on a single door.

    The oracles are Pappus, the same forms the tour's `tubewall` scene
    states:

        solid ring    V = 2*pi**2*R*r**2        A = 4*pi**2*R*r
        hollow ring   V = 2*pi**2*R*(ro**2 - ri**2)
        hollow elbow  V = theta*R*pi*(ro**2 - ri**2)

    But volumes are NOT what rows 26/27 are about. Their subject is
    the STORAGE contract — the door holds the caller's numbers rather
    than reconstructing them — and a volume row would pass either way.
    Python cannot read a surface's stored `minor_radius` field (that
    is `lib_tube_node.rs`, which meters the bits directly), so what
    this suite pins from the outside is the OBSERVABLE consequence:
    the differential between the two doors over one document is the
    bore's own closed form, which is false unless each node reached
    its own kernel door.
    """

    R, OUTER, WALL = 2.0, 0.5, 0.125
    T0, T1 = 0.0, 1.5

    def test_the_solid_ring_meters_its_closed_form(self):
        doc = Doc()
        ring = doc.insert(
            Node.tube(
                Formula.length_in(self.R, m),
                TubeWindow.full(),
                Formula.length_in(self.OUTER, m),
            )
        )
        props = pinned(evaluate(doc).value(ring).body())
        self.assertAlmostEqual(
            props.volume, 2 * math.pi**2 * self.R * self.OUTER**2, places=9
        )
        self.assertAlmostEqual(
            props.surface_area, 4 * math.pi**2 * self.R * self.OUTER, places=9
        )

    def test_the_hollow_torus_meters_its_closed_form(self):
        """Row 27: the full window, which closes the inner wall into a
        CAVITY rather than leaving an open end."""
        doc = Doc()
        torus = doc.insert(
            Node.hollow_tube(
                Formula.length_in(self.R, m),
                TubeWindow.full(),
                Formula.length_in(self.OUTER, m),
                Formula.length_in(self.WALL, m),
            )
        )
        inner = self.OUTER - self.WALL
        props = pinned(evaluate(doc).value(torus).body())
        self.assertAlmostEqual(
            props.volume,
            2 * math.pi**2 * self.R * (self.OUTER**2 - inner**2),
            places=9,
        )
        self.assertAlmostEqual(
            props.surface_area,
            4 * math.pi**2 * self.R * (self.OUTER + inner),
            places=9,
        )

    def test_the_hollow_elbow_meters_its_closed_form(self):
        """Row 26: the windowed hollow tube, an open elbow of annular
        section."""
        doc = Doc()
        elbow = doc.insert(
            Node.hollow_tube(
                Formula.length_in(self.R, m),
                TubeWindow.arc(Formula.angle_in(self.T0, rad), Formula.angle_in(self.T1, rad)),
                Formula.length_in(self.OUTER, m),
                Formula.length_in(self.WALL, m),
            )
        )
        inner = self.OUTER - self.WALL
        theta = self.T1 - self.T0
        area = math.pi * (self.OUTER**2 - inner**2)
        props = pinned(evaluate(doc).value(elbow).body())
        self.assertAlmostEqual(props.volume, theta * self.R * area, places=9)
        self.assertAlmostEqual(
            props.surface_area,
            theta * self.R * 2 * math.pi * (self.OUTER + inner) + 2 * area,
            places=9,
        )

    def test_solid_minus_hollow_is_the_bore_in_one_document(self):
        """The row that DISCRIMINATES the two doors from outside.

        One document, one window, two nodes with identical
        radii. Their volume difference is the bore's Pappus form,
        which is only true if the second node reached the hollow
        kernel door — a single door with a mode flag could pass a
        volume row on either node alone, but not this one."""
        doc = Doc()
        window = TubeWindow.arc(Formula.angle_in(self.T0, rad), Formula.angle_in(self.T1, rad))
        solid = doc.insert(
            Node.tube(Formula.length_in(self.R, m), window, Formula.length_in(self.OUTER, m))
        )
        hollow = doc.insert(
            Node.hollow_tube(
                Formula.length_in(self.R, m),
                TubeWindow.arc(Formula.angle_in(self.T0, rad), Formula.angle_in(self.T1, rad)),
                Formula.length_in(self.OUTER, m),
                Formula.length_in(self.WALL, m),
            )
        )
        ev = evaluate(doc)
        inner = self.OUTER - self.WALL
        bore = (self.T1 - self.T0) * self.R * math.pi * inner**2
        self.assertAlmostEqual(
            pinned(ev.value(solid).body()).volume
            - pinned(ev.value(hollow).body()).volume,
            bore,
            places=9,
        )

    def test_both_kinds_name_their_own_entities(self):
        """Both name tables are reachable and PINNED by shape: the
        revolve emitter names a tube body, so every face, edge and
        vertex the materializers answer with is a name a later node
        could carry."""
        doc = Doc()
        ring = doc.insert(
            Node.tube(
                Formula.length_in(self.R, m), TubeWindow.full(), Formula.length_in(self.OUTER, m)
            )
        )
        elbow = doc.insert(
            Node.hollow_tube(
                Formula.length_in(self.R, m),
                TubeWindow.arc(Formula.angle_in(self.T0, rad), Formula.angle_in(self.T1, rad)),
                Formula.length_in(self.OUTER, m),
                Formula.length_in(self.WALL, m),
            )
        )
        ev = evaluate(doc)
        # A full solid ring: two half-wall faces, and no cap.
        self.assertEqual(len(ev.all_faces(ring)), 2)
        # A hollow elbow: two half-walls per circle plus two annular
        # caps.
        self.assertEqual(len(ev.all_faces(elbow)), 6)
        for node in (ring, elbow):
            for name in ev.all_faces(node):
                # Every materialized name resolves back to a frame,
                # which is what "the emitter named it" means from out
                # here.
                self.assertIsNotNone(ev.face_frame(node, name))

    def test_select_where_narrows_a_hollow_tubes_own_faces(self):
        """The selection surface DOES reach a hollow tube naturally,
        measured rather than assumed: a hollow elbow's boundary is
        torus walls and planar annular caps, which is exactly the
        distinction `GeomPred.surface_kind` draws, and the rim edges
        between them are what `adjacent_kinds` draws.

        Nothing is contrived to make this row exist — a tube node
        takes no selection of its own, so the natural flow is
        narrowing what it PRODUCES, and that is the same flow every
        other body node offers."""
        doc = Doc()
        elbow = doc.insert(
            Node.hollow_tube(
                Formula.length_in(self.R, m),
                TubeWindow.arc(Formula.angle_in(self.T0, rad), Formula.angle_in(self.T1, rad)),
                Formula.length_in(self.OUTER, m),
                Formula.length_in(self.WALL, m),
            )
        )
        ev = evaluate(doc)
        faces = Selector.of(NamePat.of_kind(EntityKind.Face))
        edges = Selector.of(NamePat.of_kind(EntityKind.Edge))
        walls = ev.select_where(
            elbow, faces, [GeomPred.surface_kind(SurfaceKind.Torus)]
        )
        caps = ev.select_where(
            elbow, faces, [GeomPred.surface_kind(SurfaceKind.Plane)]
        )
        self.assertEqual(len(walls), 4, "two half-walls per circle")
        self.assertEqual(len(caps), 2, "one annular cap per open end")
        self.assertEqual(
            sorted(walls + caps), sorted(ev.all_faces(elbow)),
            "the two filters partition the boundary",
        )
        rims = ev.select_where(
            elbow,
            edges,
            [GeomPred.adjacent_kinds(SurfaceKind.Plane, SurfaceKind.Torus)],
        )
        self.assertTrue(rims, "a cap meets a wall at a rim edge")

    def test_the_wall_is_required_and_the_three_wall_arms_refuse(self):
        """The wall has no default: `Node.tube` does not accept one and
        `Node.hollow_tube` does not do without one. And all three wall
        verdicts are reachable, tagged, through the hollow door only —
        the solid door has no wall to be wrong about."""
        with self.assertRaises(TypeError):
            Node.tube(
                Formula.length_in(self.R, m),
                TubeWindow.full(),
                Formula.length_in(self.OUTER, m),
                Formula.length_in(self.WALL, m),
            )

        def refuse(minor, wall):
            doc = Doc()
            node = doc.insert(
                Node.hollow_tube(
                    Formula.length_in(self.R, m),
                    TubeWindow.full(),
                    Formula.length_in(minor, m),
                    Formula.length_in(wall, m),
                )
            )
            with self.assertRaises(EvaluationError) as caught:
                evaluate(doc).value(node)
            self.assertEqual(caught.exception.kind, "tube")
            return str(caught.exception)

        # Not a wall at all; a wall that eats the bore; and a wall
        # under the outer radius's own ulp, which the first two cannot
        # see because it is a fact about the STORED radii.
        self.assertIn("wall is not definitely thicker", refuse(self.OUTER, 0.0))
        self.assertIn("wall leaves no bore", refuse(self.OUTER, self.OUTER))
        doc = Doc()
        collapsed = doc.insert(
            Node.hollow_tube(
                Formula.length_in(1e14, m), TubeWindow.full(),
                Formula.length_in(1e12, m), Formula.length_in(1e-6, m),
            )
        )
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(collapsed)
        self.assertIn("would be stored as one value", str(caught.exception))

    def test_a_window_is_a_value_with_two_spellings(self):
        """`TubeWindow.full()` is a CHOICE, not an omitted argument —
        there is no `window=None` — and an arc reaching one full period
        refuses rather than being read as the full ring."""
        with self.assertRaises(TypeError):
            Node.tube(
                Formula.length_in(self.R, m), None, Formula.length_in(self.OUTER, m)
            )
        doc = Doc()
        node = doc.insert(
            Node.tube(
                Formula.length_in(self.R, m),
                TubeWindow.arc(Formula.angle_in(0, rad), Formula.angle_in(7, rad)),
                Formula.length_in(self.OUTER, m),
            )
        )
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(node)
        self.assertEqual(caught.exception.kind, "tube")


class TestBearingplate(unittest.TestCase):
    """`bearingplate` (demos/tour/src/bearingplate.rs): a NEMA 17 bracket
    imported from its STEP file, and a bearing plate made to fit it."""

    BRACKET = (
        Path(__file__).resolve().parents[2]
        / "step-import/tests/fixtures/wild/occ-oss/b123d_nema17_bracket.step"
    )
    #: The bracket's volume (m^3) as Open CASCADE reads the same file
    #: (`b123d_nema17_bracket.step.expect`).
    BRACKET_VOLUME = 7061.1553017856795e-9

    def test_the_bracket_imports_and_the_plate_meets_its_closed_form(self):
        bracket = import_step(self.BRACKET.read_bytes()).body
        self.assertAlmostEqual(
            pinned(bracket).volume, self.BRACKET_VOLUME, delta=1e-17
        )

        # The plate, its spigot down: every size typed in, where the scene
        # reads the bracket's off the bracket. In metres.
        half, pitch, screw, dowel = 20.5e-3, 31e-3, 1.65e-3, 1e-3
        spigot, bearing, shaft = 15.9e-3, 11e-3, 7e-3
        flange, top, floor = 3e-3, 9e-3, 2e-3
        past = (-1e-3, 10e-3)

        doc = Doc()
        root = rod(doc, 0, 0, spigot, (0, flange))
        square = (-half, half)
        body = doc.insert(
            Node.union([root, slab(doc, square, square, (flange, top), on=root)])
        )
        rods = [(0, 0, bearing, (floor, past[1])), (0, 0, shaft, past)]
        rods += [
            (x, y, screw, past)
            for x in (-pitch / 2, pitch / 2)
            for y in (-pitch / 2, pitch / 2)
        ]
        between = (16e-3 + half) / 2
        rods += [(0, y, dowel, past) for y in (-between, between)]
        for cx, cy, r, z in rods:
            body = doc.insert(Node.subtract(body, rod(doc, cx, cy, r, z, on=root)))

        def disc(r):
            return math.pi * r * r

        plate = (4 * half**2 - 4 * disc(screw) - 2 * disc(dowel)) * (top - flange)
        expected = (
            plate + disc(spigot) * flange
            - disc(bearing) * (top - floor) - disc(shaft) * floor
        )
        self.assertAlmostEqual(volume_of(doc, body), expected, delta=1e-17)

    def test_an_imported_body_is_still_only_measured_and_meshed(self):
        """G20: no door of `Body` reads a face or takes a tool, so the
        bracket can be neither measured for its plate nor drilled.

        If this fails, a door has been built: change the audit's row."""
        body = import_step(self.BRACKET.read_bytes()).body
        self.assertEqual(
            sorted(n for n in dir(body) if not n.startswith("_")),
            [
                "mass_properties", "tessellate", "validate", "validate_closed",
                "validate_geometric", "validate_geometric_measured",
                "validate_pseudomanifold",
            ],
        )


class TestNamedGapsAreStillGaps(unittest.TestCase):
    """The NO rows' gaps, asserted as absences.

    If one of these fails, a door has been BUILT — good news, and the
    signal to promote the corresponding rows in the audit from NO to
    YES."""

    def test_the_bound_vocabulary_is_exactly_this(self):
        # `linear_pattern`, `grid`, `circular_pattern` and
        # `bolt_circle` are the pattern writers over an index (D10
        # `[repetition]`), each a `Node.place`; the positive form is
        # `tests/test_pattern.py`.
        #
        # `union` JOINED this list with `DocEdit.set_members` and
        # `DocEdit.bind_v_degree_param`, and the three are why this
        # roster exists: none of them is visible to
        # `test_binding_census.py`, which accounts `Node` and
        # `DocEdit` WHOLE under its rule 1 and so can never report a
        # missing ARM behind a bound name. `union` is the n-ary fold
        # over a member LIST, `set_members` the edit that rewrites
        # one, and `bind_v_degree_param` the third door naming a
        # structural slot. The positive forms are
        # `tests/test_union.py` and `TestTheVDegreeParamBinding`
        # above.
        #
        # `intersect` and `subtract` JOINED it at FORK-DM4 in place of
        # the one `boolean` constructor: the document has three boolean
        # nodes, `union`, `intersect` and `subtract`, and each has its
        # own constructor. The positive form is `tests/test_union.py`.
        #
        # `set_program` JOINED it at EDIT-PROGRAM: the whole-program
        # edit over a live profile, the fourth door this roster sees
        # that the census cannot. The positive form is
        # `TestTheWholeProgramEdit` in `tests/test_document.py`.
        #
        # `measure` and `assertion` JOINED it at LIB-B-MEASURES, which
        # closed B-MEASURES. They are the last two of the kernel's
        # twenty-five recipe node kinds to become constructible from
        # Python, and no audit row moves with them: both are arms of
        # the top-level `Node`, which the binding census accounts WHOLE
        # under its rule 1, so neither roster could ever have said they
        # were missing. `Doc.node_kind` has answered `"measure"` and
        # `"assertion"` since it was written, for nodes no Python
        # caller could author. The positive form is
        # `tests/test_measures.py`.
        #
        # `place` holds a placement's shapes, its target space and its
        # bundle of constraints, `space` is a target of its own, and
        # `mate` is no node: a mate is the `Mate` value a bundle holds
        # (INTENT stage 3). The positive form is
        # `tests/test_world_pins.py`.
        #
        # `assemble` JOINED it at D′3: the `⊔`, the fourth operator,
        # whose result the product slot reads (`Doc.set_product`). The
        # positive form is `tests/test_assembly_author.py`.
        #
        # `drawn_profile` JOINED it at INTENT stage 6 C: a profile drawn
        # on a frame of a body's space, tracing its faces. The positive
        # form is `tests/test_traced_profile.py`.
        #
        # `clearance` is the clearance requirement, an assertion whose
        # claim is a clearance between two seats rather than a value
        # against a bound. The positive form is `tests/test_measures.py`.
        #
        # `path` and `sweep` JOINED it at PYDOOR: an ended PATHS chain
        # as a node, and a profile carried along one. The positive
        # forms are `tests/test_path_sweep.py`, `TestKlein`'s loop and
        # `TestSDuct`.
        #
        # `releases` and `least_draft` are the two claims about a mould
        # (DRAFT-DESIGN DR6). The positive form is
        # `tests/test_mould_claims.py`.
        self.assertEqual(
            sorted(n for n in dir(Node) if not n.startswith("_")),
            [
                "assemble", "assertion", "bolt_circle", "chamfer",
                "circular_pattern", "clearance", "datum", "draft",
                "drawn_profile",
                "extrude",
                "fillet", "grid",
                "hollow_tube", "instantiate_part", "intersect",
                "least_draft", "linear_pattern", "loft", "measure", "mirror", "path", "place",
                "polygon", "profile", "releases", "revolve", "shell",
                "space", "split", "subtract", "sweep", "tube", "union",
            ],
        )
        #
        # `DocEdit.set_param` and `DocEdit.rebind` JOINED it at
        # LIB-EDITS: a node's continuous slot after the constructor
        # that minted its literal, and the one repair of a stored
        # name. They are two of `DocEdit`'s five unbuilt arms and the
        # other three are not oversights — the two witness edits carry
        # payloads the façade does not curate, and the expression-path
        # edit refuses at a bad address with a message the binding's
        # prose gate panics on. The positive form is
        # `tests/test_slot_edits.py`, and `TestCup`'s live rebuild is
        # what the continuous door bought a scene that had to
        # re-author a document to move a wall.
        #
        # `set_bound_shape` JOINED it when an assertion's bound shape
        # became a row on the requirement: the edit that rewrites how a
        # claim bounds, keeping the ends both shapes hold. The positive
        # form is `TestTheClearanceRequirement` in
        # `tests/test_measures.py`.
        self.assertEqual(
            sorted(n for n in dir(DocEdit) if not n.startswith("_")),
            [
                "add_constraint",
                "bind_v_degree_param", "declare_var", "define_var",
                "delete_node", "delete_var",
                "insert_node", "rebind", "remove_constraint",
                "rename_var",
                "set_bound_shape",
                "set_constraints", "set_drawn_on", "set_label", "set_loft_sections",
                "set_members",
                "set_param", "set_program",
                "set_shell_open", "set_tolerance", "set_var_distribution", "set_var_unit",
                "set_var_value", "set_yields", "update_reference",
            ],
        )

    def test_the_named_gaps_are_still_gaps(self):
        import pncad

        # `VarName`/`FreeVar` left this list when G10 closed
        # (R1-PARAMS) — `TestPlateParam` above is the positive form.
        # `Selector`/`select_where` left it when G13 closed
        # (LIB-PYSEL) — `TestDiecomposed` and
        # `test_the_selector_surface_narrows_without_reading_names`
        # are the positive forms; `select`/`select_where` are
        # `Evaluation` METHODS (the materializer posture `all_edges`
        # set), so the module-level absence below is shape, not gap.
        # `StableName` stays, and for a sharper reason than "nothing
        # spells it": a name is `str` on this side, so there is no
        # name TYPE and no grammar to half-parse. The four role-name
        # doors — `band`, `band_rim`, `meridian_vertex`, `carried` — do
        # not change that: each MINTS a name by naming
        # a ROLE and answers the same opaque text a materializer
        # answers, which is why they are module doors and not methods
        # on a name class.
        for door in [
            # `Mesh`/`TessellateError` left this list when G11 closed
            # (LIB-G11) — `TestMeshCrossCheck` below is the positive
            # form, and `tests/test_mesh.py` is the door's own suite.
            # `tessellate` and the two STL writers stay, as `select`
            # does: they are METHODS on the
            # value they take (`Body.tessellate`, `Mesh.to_stl_ascii`,
            # `Mesh.to_stl_binary`), so the module-level absence below
            # is shape, not gap.
            "tessellate", "write_ascii", "write_binary",
            "select", "select_where",                 # methods, not module doors
            "StableName",                             # names stay text
            # `Workspace`, `ContentPin`, `DocRef` and
            # `random_document_id` LEFT this list when G15 closed
            # (LIB-G15) — the positive form is `tests/test_workspace.py`,
            # which opens a directory of documents, resolves a
            # reference, and watches a version not held refuse. What the row's
            # sentence still cannot say is the half below: two
            # documents a workspace accepts side by side, and no way to
            # assemble them.
            # `Formula` LEFT this list at LIB-B-EXPR-READ, and it is
            # half of G1's residue that went with it: the TYPE
            # crosses, built by `Doc.parse_formula` and read by
            # `Doc.eval` / `Doc.eval_count`
            # (`tests/test_expressions.py` is the positive form). The
            # naming decision this entry flagged is made and recorded:
            # the expression layer's genuine dimension-mismatch arms
            # reach Python through the TEXT door as `ParseError` with
            # `variant == "dimension"` and the mismatch's own tag as
            # `kind` — not `LiteralError`, which has no position to
            # put the byte offset in, and not `QuantityOpMismatch`,
            # which is the quantity boundary's own check. `load`'s
            # route is the same shape: `PersistError` with `variant ==
            # "dimension"` and the mismatch's own tag as
            # `inner_variant`.
            #
            # What is left of G1 is the AUTHORING half, and it is a
            # SIGNATURE rather than a name — no door takes a `Formula`
            # INTO a document — so it is pinned below the loop with
            # the other signature gaps rather than here.
            # G18 LEFT this list at LIB-G18b, the series' second half:
            # `Mate` (now two poses, with `MateValue`),
            # `solve_document`, `update_references`, `mixed_pins` and
            # `Workspace.update_to_store` are all bound, and the
            # positive form is `tests/test_assembly_author.py`, which
            # authors the tour's two bench documents from nothing
            # (the stand pinned to the world, short of the tour's
            # turntable and crate) — two part documents into a store,
            # instances of them, the mates that seat one on the other,
            # the solve, the gather and the at-rest check. `update_to_store` is a Workspace METHOD
            # rather than a module door, which is why it is not tested
            # for here.
            # G17: the shipped kernel verb with no node. Absent as a
            # MODULE door too — the tour reaches it as
            # `pncad::topo::shell`, and it does not cross.
            #
            # `chamfer_edges` stays here for a DIFFERENT reason now
            # (LIB-G16): the recipe door crossed as `Node.chamfer`, the
            # plain-body kernel verb did not, exactly as `fillet_edges`
            # has never crossed beside `Node.fillet`. That is the
            # binding shape, not a gap — and `shell`/`shell_open`
            # joined it at LIB-G17 for the same reason: the recipe door
            # crossed as `Node.shell` (`tests/test_shell.py` is the
            # positive form), the two plain-body kernel verbs did not.
            #
            # `draft_faces` stands with them: the recipe door is
            # `Node.draft` (`tests/test_draft.py`), and the plain-body
            # verb does not cross.
            "chamfer_edges", "draft_faces", "shell", "shell_open",
        ]:
            with self.subTest(door=door):
                self.assertFalse(hasattr(pncad, door), f"{door} is now bound")

        # G18's structural door was a SIGNATURE and not a name, and
        # it is the half that CLOSED: `evaluate` takes the seam and
        # the memo, both keyword-only, so an `InstantiatePart` node
        # has a store to resolve its reference against. Pinned here as
        # the shape — `tests/test_assembly_eval.py` is what evaluates
        # the tour's own assembly documents through it — and by the
        # arity that stays refused, since a door named at the call
        # cannot be passed by position.
        #
        # `cancel` JOINED the list at LIB-B-CANCEL and belongs to no
        # audit gap: no tour scene interrupts an evaluation, so the
        # audit page never named this door and the census owned it as
        # family B-CANCEL instead. It is pinned in the same breath as
        # the other two because the property this line protects is the
        # door's WHOLE keyword-only shape — an argument arriving
        # unnoticed is the drift the assertion exists to catch, and the
        # right response is a reading recorded at the line, which is
        # what this comment is. `tests/test_cancellation.py` is its
        # positive form. `member_budget` joined with the run's member
        # budget, the one `EvalOptions` field besides the seam that a
        # caller states: running out is `Evaluation.exhausted`.
        # `work_factor` is what each question may spend, and a node
        # that ran out says so on `EvaluationError.capped`.
        self.assertEqual(
            list(inspect.signature(evaluate).parameters),
            ["doc", "resolver", "prior", "cancel", "member_budget", "work_factor"],
        )
        with self.assertRaises(TypeError):
            evaluate(Doc(), None)

        # **G1's residue, as the signature it actually is.** The
        # expression TYPE crosses now (LIB-B-EXPR-READ), so its
        # absence is no longer the measurement; what the row records
        # is that a profile step's argument cannot BE one, and that is
        # about which doors accept a `Formula`, not about whether the
        # word exists. The arc verbs take quantities, so a parametric
        # radius is still unsayable and the read side cannot make it
        # sayable.
        #
        # "An expression goes in through no door at all" was the
        # sentence here, and LIB-B-MEASURES made it false without
        # touching this row's claim: an assertion's value and its bound
        # both take a `Formula` INTO a document, because they are the
        # two expressions whose dimension an ADDRESS cannot fix. What this row is about is the profile
        # authoring lattice, where the two doors below still refuse —
        # the residue is narrower than it was, and it is still there.
        #
        # Executed at the verb the row names, and at the parameter
        # door beside it, because those are the two the row's sentence
        # is about. Both refuse at the boundary: a `Formula` is not a
        # `Length`, and `declare_var` writes a NUMBER, so a
        # parameter defined in terms of another is unsayable too.
        radius = Doc().parse_formula("3 mm")
        self.assertEqual(radius.dimension, "length")
        with self.assertRaises(TypeError):
            # Fully applied, so the refusal is about the ARGUMENT's
            # type and not about arity.
            pncad.Radius(radius, pncad.ArcSide.Left)
        with self.assertRaises(TypeError):
            pncad.FreeVar.length(radius)

        # `circle` left this list when G1 closed (LIB-PYG1): it is a
        # profile PRIMITIVE, `pncad.circle`, not a node kind, and the
        # positive form is `TestBossplate` plus `tests/test_paths.py`.
        # `loft` left it when LIB-PYG23A closed G2's loft half; the
        # positive form is `TestLoftPrism`/`TestNonuniformLoft`.
        # `fillet`, `split` and `transform` left it when LIB-PYBUNDLE
        # closed G4/G6/G7 — the positive forms are `TestDiefillet`,
        # `TestTiltedcut` and `TestCrosslapExploded`/`TestDiepips`.
        # `sweep` LEFT it with `path`: `Node.sweep` carries a profile
        # along a `Node.path`, and the positive form is `TestKlein`'s
        # loop and `TestSDuct`.
        # `tube` LEFT this list at LIB-TUBE — see the paragraph two
        # below. A pattern is not in it: a row is a placement under an
        # index (`Node.linear_pattern`), its plural value read one
        # member at a time (`row[i]`) or whole (`Node.union(row)`).
        #
        # `chamfer` LEFT this list at LIB-G16: `Node::Chamfer` is a
        # recipe node now (schema v16), so `Node.chamfer` binds it —
        # `Node.fillet`'s twin, same frozen text selection. `shell`
        # and `shell_open` (G17) stay, and stay for the reason G16 no
        # longer has: the kernel verb ships (#1048) and `Node` has no
        # variant for it, so the scene that uses it has no document.
        #
        # `tube` LEFT this list at LIB-TUBE, and it left as TWO
        # doors: `Node::Tube` and `Node::HollowTube` landed under the
        # #1205 split ruling, so `Node.tube` and
        # `Node.hollow_tube` bind one kernel door each and the wall is
        # required on the second. `hollow_tube` was never on this list
        # to leave — it never existed to be absent — which is why the
        # positive row above names both.
        #
        # `instantiate_part` LEFT this list at LIB-G18b. A mate is no
        # `Node`: it is a constraint of a placement's bundle (`Mate`,
        # `Doc.constrain`).
        #
        # `shell` LEFT this list at LIB-G17: `Node::Shell` landed and
        # `Node.shell` binds it, with the open faces as ORDERED names
        # (`tests/test_shell.py` is the positive form). `shell_open`
        # was never a second node to leave — an empty designation IS
        # the sealed hollow, one node kind and one door — so the one
        # name below it is what a caller would look for and must not
        # find.
        for node_kind in [
            "shell_open",
        ]:
            with self.subTest(node=node_kind):
                self.assertFalse(hasattr(Node, node_kind), f"Node.{node_kind} exists")

    def test_the_selector_surface_narrows_without_reading_names(self):
        """G13, CLOSED (LIB-PYSEL) — the flip of the absence this test
        used to pin.

        A selection could always be TAKEN (the four whole-kind
        materializers) and carried; what could not cross was anything
        that NARROWS one. Now `Evaluation.select` (role-path shape)
        and `Evaluation.select_where` (geometry: carrier kind,
        adjacency, distance from a face's plane) narrow — and the name text STAYS
        opaque by contract (the ordinal-28 ruling): both doors answer
        in the same alphabet the materializers speak, so nothing here
        reads inside a string. `TestDiecomposed` is the scene-scale
        positive form; this is the pocket-cube miniature the absence
        form used."""
        doc = Doc()
        cube = slab(doc, (0, 1), (0, 1), (0, 1))
        ev = evaluate(doc)
        self.assertEqual(len(ev.all_edges(cube)), 12)
        self.assertEqual(len(ev.all_faces(cube)), 6)
        self.assertEqual(len(ev.all_vertices(cube)), 8)
        self.assertEqual(len(ev.all_bodies(cube)), 1)

        # The pip's own body, and its copy placed on the cube: a copy
        # carries its source's names verbatim, so the pip's names are
        # the ones its extrude minted.
        pip_body = slab(doc, (0.4, 0.6), (0.4, 0.6), (0.9, 1.2))
        pip = against(doc, cube, pip_body, 0.9)
        pipped = doc.insert(Node.subtract(cube, pip))
        ev = evaluate(doc)
        every_edge = ev.all_edges(pipped)
        self.assertEqual(len(every_edge), 24)

        edges = Selector.of(NamePat.of_kind(EntityKind.Edge))
        # An empty conjunction is exactly `select`, which on the
        # whole-kind pattern is exactly the materializer: three doors,
        # one answer, name for name.
        self.assertEqual(ev.select(pipped, edges), every_edge)
        self.assertEqual(ev.select_where(pipped, edges, []), every_edge)

        # Structural narrowing: the pocket's own edges came in through
        # the subtraction's tool — names whose carried-in name the
        # pip's extrude minted — its 4 floor edges whole, and
        # its 4 wall edges, each cut by the cap and kept as its one
        # piece below it, named by its ends. The 4 edges of the OPENING
        # are `Seam` (minted where the cap crosses a pocket wall,
        # belonging to neither operand alone), and the cube kept its
        # 12: 8 + 4 + 12 = 24.
        from_tool = SegPat.tag(SegTag.From).of([NamePat.any().node(pip_body)])
        from_b = Selector.of(NamePat.of_kind(EntityKind.Edge).seg(from_tool))
        pocket = ev.select(pipped, from_b)
        self.assertEqual(len(pocket), 4)
        cut_walls = Selector.of(
            NamePat.of_kind(EntityKind.Edge).path(
                [from_tool, SegPat.tag(SegTag.Fragment)]
            )
        )
        self.assertEqual(len(ev.select(pipped, cut_walls)), 4)
        seam = Selector.of(
            NamePat.of_kind(EntityKind.Edge).seg(SegPat.tag(SegTag.Seam))
        )
        self.assertEqual(len(ev.select(pipped, seam)), 4)
        # ...and `matches` classifies the SAME materialized texts the
        # binding answered with, so the narrowing is checkable without
        # a second evaluation — or a single string read.
        self.assertEqual([n for n in every_edge if from_b.matches(n)], pocket)

        # Geometric narrowing: every edge of a box-minus-box is a
        # line, so the exact atom keeps all 24 — total, no refusal —
        # while an atom no edge satisfies keeps none.
        self.assertEqual(
            ev.select_where(
                pipped, edges, [GeomPred.curve_kind(CurveKind.Line)]
            ),
            every_edge,
        )
        self.assertEqual(
            ev.select_where(
                pipped,
                edges,
                [GeomPred.adjacent_kinds(SurfaceKind.Plane, SurfaceKind.Sphere)],
            ),
            [],
        )

    def test_a_split_whose_section_re_enters_one_face_now_names(self):
        """G14, CLOSED (LIB-G14) — and the diagnosis this test used to
        carry was WRONG, which is the more useful half of the finding.

        The name said "through boolean-minted faces"; measurement
        (cad-work/g14-survey.md) found TWO disjoint M4-era walls, and
        the one this scene hits has nothing to do with booleans. A
        split ACROSS boolean-minted faces named fine all along. What
        refused was a section line that re-enters ONE operand face —
        an inner loop, or any non-convex face — because
        `RoleSeg::SectionEdge{side, face}` names a chord only by the
        face it crosses, so a face crossed twice would mint one name
        twice. The walls read as one refusal because `NamingError` had
        no `Display` (#380).

        Both are gone: the chords become an N2 TIE (A2, ratified on
        #512), and a tied upstream entry PROPAGATES instead of
        refusing the whole op (B1)."""
        doc = Doc()
        box = slab(doc, (0, 3), (0, 2), (0, 1.5))
        cavity = slab(doc, (0.25, 0.75), (0.25, 0.75), (0.25, 2.0), on=box)
        hollow = doc.insert(Node.subtract(box, cavity))

        clear = plane_on(doc, box, (2.5, 0.0, 0.0), (1.0, 0.0, 0.0))
        through = plane_on(doc, box, (0.5, 0.0, 0.0), (1.0, 0.0, 0.0))
        ok = doc.insert(Node.split(hollow, clear))
        was_refused = doc.insert(Node.split(hollow, through))

        ev = evaluate(doc)
        for node in (ok, was_refused):
            above, below = ev.value(node).split()
            self.assertIsNotNone(above)
            self.assertIsNotNone(below)

    def test_the_cutaway_scene_has_a_document_spelling(self):
        """Tour scene `cutaway` (demos/tour/src/cutaway.rs), the sectioned
        half of audit row 40. LIB-G14 made this half sayable; the row is
        NO on G2 for the spring standing in the box, not for this cut.

        The scene runs `topo::split` KERNEL-level on the 15-op boolean
        project box with a tilted plane (normal (0.75, 0.1875, 1) — no
        axis alignment, through two bored bosses), then
        moves the halves apart. The geometry always worked; what did
        not exist was the DOCUMENT spelling, because `Node.split` on
        that boolean refused at name emission. Here is that spelling,
        with the scene's exact plane, and the names it now mints."""
        doc = Doc()
        box = projectbox(doc)
        # The scene's plane, read off the box's root slab: its floor's
        # plane turned to face up, spun about the root's own y and then
        # its own x until its normal is NORMAL, and slid along that
        # normal to THROUGH.
        root = doc.order()[1]
        frame = own_frame(doc, root, (0.0, 0.0, 0.0), (3.0, 0.0, 0.0))
        nx, ny, nz = PROJECTBOX_CUT_NORMAL
        length = math.sqrt(nx * nx + ny * ny + nz * nz)
        nx, ny, nz = nx / length, ny / length, nz / length
        floor = plane_on(doc, root, (0.0, 0.0, 0.0), (0.0, 0.0, 1.0))
        leaned = PoseDef.spin(floor, RoleRead(frame, "y"), math.atan2(nx, math.hypot(ny, nz)) * rad)
        turned = PoseDef.spin(leaned, RoleRead(frame, "x"), math.atan2(-ny, nz) * rad)
        offset = sum(c * p for c, p in zip((nx, ny, nz), PROJECTBOX_CUT_THROUGH, strict=True))
        tool = PoseDef.slide(turned, RoleRead(turned, "normal"), offset * m)
        cut = doc.insert(Node.split(box, tool))

        ev = evaluate(doc)
        above, below = ev.value(cut).split()
        self.assertIsNotNone(above)
        self.assertIsNotNone(below)

        # The split vocabulary is reachable from Python over the cut,
        # which is what "names end to end" means here: the emitter is
        # TOTAL, not merely non-refusing.
        # A split's halves are two reads, each its own table: a count
        # over the cut sums its halves.
        halves = (doc.output(cut, 0), doc.output(cut, 1))

        def count(kind, tag):
            sel = Selector.of(NamePat.of_kind(kind).seg(SegPat.tag(tag)))
            return sum(len(ev.select(h, sel)) for h in halves)

        def pieces(kind, tag):
            pat = NamePat.of_kind(kind).path([SegPat.tag(tag), SegPat.tag(SegTag.Fragment)])
            return sum(len(ev.select(h, Selector.of(pat))) for h in halves)

        self.assertEqual(count(EntityKind.Body, SegTag.SplitBody), 2)
        # Each half holds several pieces of the plane, each the plane
        # qualified by the walls it borders, so none is the bare plane.
        self.assertEqual(count(EntityKind.Face, SegTag.SectionFace), 0)
        self.assertEqual(pieces(EntityKind.Face, SegTag.SectionFace), 14)

        # A section line that re-enters one operand face cuts several
        # chords of it, each named by its ends.
        self.assertEqual(count(EntityKind.Edge, SegTag.SectionEdge), 40)
        self.assertEqual(pieces(EntityKind.Edge, SegTag.SectionEdge), 28)
        self.assertEqual(count(EntityKind.Face, SegTag.SplitFragment), 50)
        # Every piece of an edge the plane cuts is named by its ends, a
        # lone one included.
        self.assertEqual(count(EntityKind.Edge, SegTag.SplitFragment), 0)
        self.assertEqual(pieces(EntityKind.Edge, SegTag.SplitFragment), 68)

    def test_the_rocker_outline_is_authorable(self):
        """G12, CLOSED — the flip of the absence this test used to pin.

        The wall was PATHS-DESIGN §2b's third: a STRAIGHT arrival off
        an ARC departure was refused, so the rocker's arc-to-line
        corners could not migrate to the lattice in Rust either.
        `TestRocker` is the scene-scale positive form. What remains
        here is the smallest statement of the §2c axiom that replaced
        the wall: a fillet knows only the tangent ray its directed
        point defines, so there is no carrier for its arrival to be
        keyed on and NO spelling refusal — the same `.at().toward()`
        pair completes the arrival whatever the departure rode."""
        loop = (
            start((0 * m, 0 * m))
            .toward(1.0, 0.0)
            .fillet(0.5 * m)
            .at((3 * m, 3 * m))
            .toward(0.0, 1.0)
            .line(1 * m)
            .line_to(Start)
        )
        self.assertEqual(loop.vertex_count, 4)

    def test_a_family_feeds_a_boolean_member_by_member(self):
        """The operand rule, measured rather than assumed — and the
        reads that live on either side of it.

        A subtract's operand reads one body, and the door refuses a
        read that is either of two: a split named alone is either of
        its two halves. A row is not that: its members are a family
        (D10 `[repetition]`), and a subtract of `row[k]` inside the
        row's binder is evaluated once per member, so it yields a family
        too. One member, `row[i]`, is one body at any seat, and the
        row's union is the family fused into one."""
        doc = Doc()
        box = slab(doc, (0, 1), (0, 1), (0, 1))
        other = slab(doc, (2, 3), (0, 1), (0, 1), on=box)
        plane = plane_on(doc, box, (0.0, 0.0, 0.5), (0.0, 0.0, 1.0))
        halves = doc.insert(Node.split(box, plane))
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.subtract(halves, other))
        self.assertEqual(caught.exception.variant, "ambiguous_output")

        family = doc.linear_pattern(
            3, box, doc.space(box), [("x", Formula.length_in(4, m))]
        )
        self.assertEqual(evaluate(doc).value(family).kind, "family")
        grouped = doc.insert(Node.union(family))
        self.assertEqual(evaluate(doc).value(grouped).kind, "boolean")

        # The subtract of each member, `{k: row[k] - other}`, is
        # evaluated once per member and yielded beside the row...
        cut = doc.each(family, lambda k: doc.insert(Node.subtract(family[k], other)))
        value = evaluate(doc).value(cut)
        self.assertEqual([at for at, _ in value.members()], [[0], [1], [2]])

        # ...and one member is one ordinary operand. The middle copy
        # stands at x in [4, 5], and the box it fuses with runs INTO it
        # — a real union, and one with no flush wall to glue.
        joined = doc.insert(
            Node.union([family[1], slab(doc, (4.5, 5.5), (0.25, 0.75), (0.25, 0.75), on=box)])
        )
        self.assertTrue(evaluate(doc).succeeded(joined))

    def test_a_planar_sweep_and_both_tubes_are_in_reach(self):
        """G2's planar half and its tube half, closed: a profile swept
        along a planar path is `Node.sweep` reading a `Node.path`, and
        what G2 still holds is the out-of-plane spine no path carries.

        Both tube doors exist, and they are two, because a solid tube
        and a hollow one are different artifacts. A future edit that
        folded them back into one door with an optional wall fails here.
        """
        self.assertTrue(hasattr(Node, "sweep"))
        self.assertTrue(hasattr(Node, "path"))
        self.assertTrue(hasattr(Node, "tube"))
        self.assertTrue(hasattr(Node, "hollow_tube"))


if __name__ == "__main__":
    unittest.main()
