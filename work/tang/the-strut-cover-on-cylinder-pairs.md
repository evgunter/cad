---
id: the-strut-cover-on-cylinder-pairs
kind: issue
title: The strut source of the one-sided cover admits plane x cylinder only; the cylinder x cylinder row has a measured witness and waits on INTENT stage 4, and sphere x cylinder stops at later doors
status: closed
opened: 2026-10-02
closed: 2026-11-30
priority: P1
cost: M
---


## What

`tangency_certifies_side` (`crates/topo/src/boolean/mod.rs`) is the one
table for which tangencies along a curve give the one-sided cover a
global side. Its seam column admits plane × cylinder, two cylinders,
sphere × cylinder, and sphere or plane × torus. Its strut column (an
operand edge described `TangentIntersection`) admits plane × cylinder
only.

PR 3849's first fix pass widened the strut column to the whole table.
Its delta review restored the old strut table and measured the effect:
zero outcomes changed over 3,992 tests. The reviewer's two probes, a
strut between two cylinder walls and a strut between a sphere and a
cylinder (the one-profile capsule's joint), refuse with and without the
widening. So the widening was unproven and unexercised, and it was
reverted (fix pass 2).

## The cylinder × cylinder witness (measured, PR 4400)

Two plates stacked `z ∈ [0, 1]` and `[1, 2]`, with every flush finding
declared (the mating plane `Rest`, the walls continuations), as
`reach_continuation`'s rounded stack is. The lower outline is a big arc
(r 2 about the origin, −60° to 60°) running into a small arc (r 0.5)
tangent to it. The small arc is authored as the big one's tangent
continuation (`.tangent().tangent_arc_to`), so the ruling between the
two walls is `TangentIntersection`. There are three stacks:

| Stack | Main, declared, both orders | With the row | Closed-form volume |
|---|---|---|---|
| small arc inside the big circle, on itself | `CurvedPierceUnsupported` | builds, tier 3/3′ | 18.30553352911589 |
| small arc outside it (an S), on itself | `CurvedPierceUnsupported` | builds, tier 3/3′ | 21.234236980856195 |
| inside joint under a plate cut back to the big arc (no strut of its own) | `CurvedPierceUnsupported` | builds, tier 3/3′ | 18.17168398826653 |

- Each build matches its closed form to 1e-12 relative, at ε default,
  1e-6 and 1e-12. It also meets about 900 point probes per stack and
  order: the winding number of its watertight mesh, checked against the
  outline's own polyline.
- Subtract and intersect: `CurvedPierceUnsupported` on main. With the
  row they give `FallbackExtentUnsupported`, the rounded stack's door
  (`reachhold/rounded-stack-subtract-and-intersect-refuse-fallback-extent`).
- Undeclared, every stack refuses `UndeclaredCoincidence`
  (`carrier_cyl_axis_parallel`) before any cover is built.
- The cut-back stack needs both directions the row certifies. Each
  direction dropped alone reds it. The stacks of one outline build on
  either direction alone, because each plate's strut covers the other's.

`crates/sweep/tests/strut_cover_on_cylinder_pairs.rs` pins main's
outcome (`the_arc_joint_stacks_refuse_at_the_crossing_layer`). It also
holds the witness as `#[ignore]`d rows, which pass with this diff
applied:

```diff
             TangencySource::Strut => {
-                matches!((parent, partner), (Plane, Cylinder) | (Cylinder, Plane))
+                matches!(
+                    (parent, partner),
+                    (Plane, Cylinder) | (Cylinder, Plane | Cylinder)
+                )
             }
```

The same change rewords the table's doc, its unit row
(`only_tangencies_that_are_a_global_side_certify_one`: the strut list
gains `(Cylinder, Cylinder)`) and `crates/topo/README.md`'s "Which
tangencies count". With the row applied, the pin goes red and the
ignored rows pass: `cargo nextest run -p sweep --run-ignored all -E
'test(strut_cover_on_cylinder_pairs)'`.

## Why it waits (D10)

- The strut certificate itself reads no declaration: `tangent_struts`
  reads an edge's `TangentIntersection` description and its faces'
  kinds.
- But `DeclaredPairs::build` consults the strut column only for a
  partner face in `verified.one_carrier`. Only
  `verify_declared_contacts` fills that set, from a declared `Rest` or
  continuation pair.
- So the row would widen what the declared path builds, and the D10
  hold forbids that. The existing plane × cylinder row predates the hold
  and does not license extending it (TANG orchestrator's ruling on PR
  4400).
- Stage 4 replaces the declared seat with Zero glue
  (`booleans-glue-on-zero`, `declared-pairs-retire`). The row lands with
  or after it, read from a value-decided one-carrier verdict, and the
  pin flips to the build.

## Where the sphere × cylinder probes stop

The one-profile capsule (tube `z ∈ [0, 2]`, radius 0.5, half ball on
it, the joint authored as the side's tangent continuation), unioned with
a coaxial rod of its radius whose wall is declared a continuation of
the capsule's, in both member orders:

| Rod | Main | Strut column with the sphere row |
|---|---|---|
| `z ∈ [−1, 2]`, ending on the joint | `CurvedPierceUnsupported` | `Escalated { Coincidence(Sectors, Moot) }` (capsule first), `CurvedPairUnsupported { site: InteriorLoopGuard }` cylinder × sphere (rod first) |
| `z ∈ [−1, 2.25]`, into the half ball | `CurvedPierceUnsupported` | `CurvedBooleanUnsupported` (the join's lane dispatch) |
| `z ∈ [1, 3]`, over the half ball | `CurvedPierceUnsupported` | `CurvedBooleanUnsupported` |
| `z ∈ [2, 3]`, from the joint | `CurvedPierceUnsupported` | `CurvedBooleanUnsupported` |
| `z ∈ [−1, 1]`, short of the joint | builds | builds |

- Undeclared, each refuses `UndeclaredCoincidence`.
- `CurvedBooleanUnsupported` is
  `join/cylinder-sphere-germ-pair-has-no-join-lane`'s door.
- Pinned by `the_capsules_strut_waits_at_the_crossing_layer`. The torus
  rows were not probed.

## With INTENT stage 4 PR E

PR E glues Zero rests and continuations by value. Since then, each
cylinder × cylinder stack unions without the strut row's diff, at its
closed form, in both orders and declared or not. Subtract and
intersect stop at `FallbackExtentUnsupported`.
`the_arc_joint_stacks_union_and_stop_at_the_fallback_extent` pins
this, and `two_cylinders_tangent_along_a_ruling_cover_the_stack`
meters it. The point-probe row,
`the_covered_stack_meets_its_point_probes`, is still `#[ignore]`d,
because the stack's tessellation refuses `CertificateExceeded` on the
lower plate's wall.

On the capsule, the rod that ends on the joint now builds in one
member order and escalates in the other
(`work/tang/the-capsule-rod-ending-on-the-joint-parts-by-member-order.md`).
The other three rods refuse `CurvedPierceUnsupported` as before.

## The work

- Find out which read now covers the cylinder stacks without the strut
  row. Then either admit the row as the certificate that read stands
  on, or retire the row as unneeded.
- For the sphere row, find a union that needs the strut cover on
  sphere × cylinder once the doors above move, and widen the row with
  it as its witness.

## With the side certificate (`splitdoor/rods-two-lengths`)

The stacks' subtract and intersect now build: the difference is its
minuend at its outline's closed-form area (tier 3 and 3′), and the
intersection is nothing, in every stack and both member orders. The
continued walls' settled pairs are answered by the plates' sides
(`boolean::ops` `OnDeferred::sided`). `the_arc_joint_stacks_build_every_op`
pins this, replacing
`the_arc_joint_stacks_union_and_stop_at_the_fallback_extent` and
`the_stacks_subtract_and_intersect_stop_at_the_fallback_extent`.

## 2026-11-01 — `OnDeferred::sided` is gone (SPLITDOOR, `splitdoor/sided-followups`)

The section above cites `OnDeferred::sided`. That method was the
condition that one operand has no edge strictly inside the other's
deferred faces, and it is now removed. The fallback runs with no null
pair, and the side certificate rests on that alone
(`OnDeferred::answered` gives the argument). `the_arc_joint_stacks_build_every_op`
still passes, with the same answers.

## 2026-11-30 — closed: the strut source is retired (`tang/strut-cover-cylinders`)

**Which read covers the stacks.** It is the glue door's tangency along
a line: `verify_glued_contacts` records a `Tangent` whose locus is a
line from the witness lane (`TangentCert { line: true }`), and
`GluedPairs::index` admits both directions from it. That is the
witness lane's separation contract (`geom_brep::tangent_locus`,
parallel cylinders along a ruling). I instrumented the strut loop in
`GluedPairs::build` on `two_cylinders_tangent_along_a_ruling_cover_the_stack`.
All 18 cylinder × cylinder strut candidates found both directions
already in the cover, each from that line `Tangent`. None came from a
one-carrier pair or a junction. So the strut column is not the
certificate the read stands on, and admitting cylinder × cylinder
would add nothing.

**Nothing needs the strut source.** I ran a probe over `topo` and
`sweep` (release profile, fast and slow sets, 8,688 tests, with a
180 s cap per test) that panics wherever the strut loop would add a
cover entry nothing else gave, for any kind pair the rim table admits:

- plane × cylinder, in `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound`,
  `reach_continuation::a_tangency_in_the_middle_of_an_edge_builds_in_either_operand_order`
  and `rest_zip_admission::the_tangent_site_keeps_building_pure_contacts`.
  A second probe panics when `GluedPairs::cover` reads such an entry.
  It never fired in these tests. With the column dropped, all three
  pass.
- plane × torus (`germ_torus_doors`, `germ_coplanar_conic`) and
  sphere × cylinder (the capsule, `shell_general_door`'s spline-capped
  box). The strut column never admitted these.

The strut column widened to every kind pair the rim table admits is read
on the capsule alone. There it moves the rods' refusals from the
crossing layer to the join's `CurvedBooleanUnsupported`, and builds
nothing, so it has no witness. That gap is filed as
`a-rod-reaching-past-a-capsules-joint-has-no-circle-cover`, whose
source is the glue door. The blind spot is the 28 tests the cap
stopped, all ball, cone, torus or spline-wall fixtures, and 7 tests
that failed on their own assertions before reaching the probe. Two of
those 7 are filed main reds in `work/green/`.

**Retired**: `TangencySource`, the strut loop in `GluedPairs::build`
and `tangent_struts`. The pins' file is now
`crates/sweep/tests/tangent_cover_on_cylinder_pairs.rs`, and
`reach_continuation`'s
`a_rod_continuing_a_fillet_is_covered_by_the_glued_line_touch` guards
the claim the retirement rests on: wherever a face across a tangent
edge meets a fillet glued one carrier with the other operand, the
glue door glues its line touch. The table reads one kind pair, and
`crates/topo/README.md`'s sources and "Which tangencies count" say so.

**The point probes** (`the_covered_stack_meets_its_point_probes`) pass
now. The stack's tessellation no longer refuses, so the row is no
longer ignored.

**The capsule table** is as the pin
`the_capsules_joint_refuses_at_the_crossing_layer` states. The rod
ending on the joint builds in both orders at its closed form. Past the
joint, the capsule-first order escalates `ArcCylinderRoots` and the
rod-first order refuses `CurvedPierceUnsupported`.
