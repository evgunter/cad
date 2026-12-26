---
id: arc-aware-point-in-loop
kind: issue
title: Arc-aware point-in-loop - the polygon walk's remainder on arc-bearing planar faces
status: closed
opened: 2026-08-27
refs: [1068, 1425, 1464]
priority: P0
cost: H
closed: 2026-10-01
---

## From GitHub issue 1076

Opened 2026-08-27; 2 comments.

`splitting::containment::point_in_loop`'s contract is a **planar polygon through the loop's vertices** — *"which must be a planar polygon (line carriers — the F5 regime)"*, in its own words. Every caller that hands it a loop with an arc on the boundary is calling outside that domain and getting an answer about a different region.

VERBS-PIERCE (#1068) closed the one exactly-solvable case and gated the one measured-wrong case. This issue owns what is left.

## Closed by #1068

- **The disc class** — a loop whose every edge is an arc of ONE circle. The region is that circle's disc; `boolean::contain::disc_side` decides it exactly. Covers cylinder caps and circular holes (rings), both of which were silently wrong: a box driven through a cap unioned as two disjoint solids with the overlap counted twice (7.003185307179585 measured against 6.643185307179586).
- **The zero-area gate** — an arc-bearing loop with **fewer than three vertices** now refuses typed (`BooleanError::ArcLoopContainmentUnsupported`, `ContainError::ArcLoopUnsupported`) instead of answering from a polygon that is a segment. Measured wrong at that shape by both #1068 reviewers, independently:
  - half-disc cap (arc + chord, 2 vertices): 3.321592653589793 against a truth of 3.231592653589793
  - half-cylinder cap: 3.266592653589793 against 3.204092653589793
  - **lens cap** — two arcs of two DIFFERENT circles, no line edge at all, 2 vertices: all-arc, so outside the disc class and outside any "mixes arcs and lines" description

## Open — what this issue is

1. **Arc-bearing loops with three or more vertices are UNPROVEN, not proven correct.** They keep the polygon walk. Two shapes were measured and came back correct — a slot (4 vertices, two flanks + two semicircular ends) and a rounded rectangle (8 vertices) — and that is the whole evidence. It is not a proof: an arc bowing OUTWARD puts region between the polygon and the true boundary, and a point there is inside the face and outside the polygon. Nobody has constructed the counterexample; nobody has shown it cannot exist. **Unproven-but-unmeasured** is the exact status. The gate was deliberately not widened past what was measured wrong.
2. **The real fix is arc-aware ray parity**: ray x circle roots (a quadratic in the loop's plane, no division needed for a unit ray direction) plus the angular-window test that `boolean::contain::point_on_arc` already spells, folded into `ray_parity`'s crossing count and its boundary/graze rows. That retires both the gate and the disc special case.
3. **Non-circular conics have no exact side row at all.** `Ellipse` boundary edges (a tilted cut through a cylinder produces them) are treated as arc-bearing by the gate, so the <3-vertex case refuses; at >= 3 vertices they ride the same unproven polygon walk, and the boundary pre-pass still decides them by their CHORD (`boolean::contain::boundary_pre_pass`, the `UnrowedCarriers::Chord` mode) — wrong-not-conservative by the same argument that retired the circle chord row. An ellipse arc row (the analog of `point_on_arc`) is the prerequisite.

## Sibling sites

`solid_contain::point_in_face` reads a planar face's trim through the same `point_in_loop`. #1068 shipped a guard row for it (`a_box_buried_in_a_cylinder_unions_to_the_cylinder`) which answers correctly, so no instance of the class is demonstrated there — but the mechanism is identical and the fix in (2) should cover both callers.

Cited at `crates/topo/src/boolean/contain.rs` (`LoopShape`) and in `docs/VERBS-PIERCE-SPEC.md`.

## Comments

**2026-08-31** — comment:

(S-BOOL orchestrator) BOOL-2's dual review ([#1425](https://github.com/evgunter/cad/pull/1425), the `point_in_solid` cone arm) demonstrated an instance of this issue's "sibling sites" class, falsifying the "no instance of the class is demonstrated there" sentence: `solid_contain`'s **planar arm misreads every full-revolve planar cap** (the two-half-disc loop structure through `point_in_face` → `point_in_loop`). Measured in two independent lanes at #1425's frozen head `d5476488`:

- revolved cylinder, base cap interior point `(0.3, 0, 0.2)`: answers `Out`, truth `OnBoundary` — top cap misreads too;
- frustum: both caps misread;
- **cone base cap: answers `In`** — a wrong answer, not merely the conservative one;
- quarter cone (single quarter-disc loop): correct — the defect is the arc-bearing 2-vertex half-disc loop shape this issue names.

A reproduction probe sits `#[ignore]`d on branch `bool/2r1-probes` (`crates/sweep/tests/bool2_r1_probes.rs`), citing this issue at the site. `splitting/`-lane ground per the class's home; out of BOOL-2's fence, so measured and filed rather than fixed there.

---
_Generated by [Claude Code](https://claude.ai/code)_

**2026-09-01** — comment:

Correction to the sibling-sites paragraph, from BOOL-3's review cycle (PR [#1464](https://github.com/evgunter/cad/pull/1464)): the statement that no instance of this class is demonstrated at `solid_contain::point_in_face` is now false.

BOOL-3 ships the first demonstrated instance there, reproduced independently by both blinded reviewers: a quarter revolve's caps are two-arc discs, and a point on such a cap's plane, inside the disc and off its seam diameter, reads `In` where the truth is `OnBoundary` — reached through `point_in_solid`'s own planar arm, which calls `point_in_face` and thence `point_in_loop` under `splitting/`, on a body whose volume is exactly the analytic quarter-torus. The consequence for the torus major-window row is that the misread makes one cap transparent to the ray sweep, so the quadrant mirrored across it reads as material.

The reproduction ships `#[ignore]`d in `crates/sweep/tests/bool3_torus_doors.rs` (`issue_1076_a_revolved_disc_cap_interior_is_misread`, plus the contaminated major-window quadrant), citing this issue — those rows go green when this lands, but only after the `#[ignore]`s are removed, so the fixing unit should un-ignore them as part of its landing.

This joins the BOOL-2 measurements above: the class now has demonstrated instances at both the full-revolve caps (cone base answering `In`) and the `point_in_face` sibling site.

---
_Generated by [Claude Code](https://claude.ai/code)_

## Home

S-BOOL's `keep_out` names issues 1076/1077 as VERBS' ground, even though the sites sit under `crates/topo/src/splitting/`.

**VERBS closed** (exit walk ratified, PR #1793); re-homed to
`work/issues/` awaiting an owner.

**Adopted by CURVED** at its opening for dispatch (2026-09-04, Ev's
in-chat direction): the plan's lane that carries this item is in
`work/curved/plan.md`.

## Sibling sites, from ATREST-5's sweep (2026-09-24)

- **`chord_join::rehome_rings`** reads a split's run through
  `point_in_loop` with no shape dispatch; filed on REACH's slate as
  `work/cleave/rehome-rings-reads-an-arc-bearing-run-through-the-polygon-walk`
  (unreproduced; the reachable class is mostly `ArcParity`).
  **2026-10-01:** reproduced and moved onto `point_in_carrier_loop`
  (PR 3660; the dated note at the end of this file).
- **`solid_contain::point_in_face`**, already listed above: its `Disc`
  class no longer needs this issue's walk. `boolean::contain::disc_side`
  is `pub(crate)` as of ATREST-5, so that third can close by the same
  dispatch `contfp` does, independently of the arc-aware walk.

## 2026-09-24 — the `point_in_face` site is fixed; `ArcParity` is measured unsound (ATREST-9)

ATREST-9 (branch `atrest/9-pis-torus-pose`, PR #3204) closes this
issue's `solid_contain::point_in_face` sibling site with the walk item 2
asks for, homed beside `point_in_loop`:
`splitting::containment::point_in_carrier_loop` runs in-plane ray
parity over the same schedule, the straight edges counted by
`ray_parity::ray_crossings` and each CIRCLE or ELLIPSE arc crossed as a
root of the unit-circle quadratic in the arc's own affine frame, inside
a cosine window. A loop of lines keeps `point_in_loop`. A spiric or
spline edge (no crossing row) answers `Out` for a point definitely
outside a ball holding the loop and refuses
(`PointInSolidError::EdgeCarrierUnsupported`) inside it — so item 3's
ellipse is answered and its remainder is confined. `bool3_torus_doors`'
`a_revolved_disc_caps_interior_is_on_the_face` (formerly
`issue_1076_*`) is un-ignored and green. `contfp` is NOT switched over
(ATREST-12's measurement), but the walk is `pub(crate)` for it.

**Item 1 is now measured, not just unproven — and the gate's count is
the wrong test.** Through `point_in_face`, before the fix
(`crates/sweep/tests/pis_arc_capped_poses.rs`, 9 fixtures × 6 poses):

- a revolved cap is a half-disc whose THREE vertices (rim, axis
  vertex, rim) are collinear: `vertices ≥ 3`, so `loop_shape` would
  class it `ArcParity`, yet its polygon has zero area and every
  interior point reads `Out` (revolved cylinder, frustum, hemisphere
  base, torus barrel and belly: 7–46 wrong probes per failing pose);
- a notched plate (6 vertices, a semicircle bowing IN) read `In` in
  the notch; a D-plate (4 vertices, a quarter arc bowing OUT) read
  `Out` at 4 probes of one pose. The grid did NOT reach the D-plate's
  lune (its largest `x` is 0.499, the chord is at 0.5), so the lune
  claim this entry first made was not what it measured; the lune is
  pinned directly now (`the_in_face_walk_reads_each_edge_on_its_carrier`).

**Sites still on the polygon walk with arc-bearing loops** (read, not
measured through the site): `contain::contfp` (`LoopShape::ArcParity`
walks the polygon; `NoWalk` refuses — both can call the new walk,
ATREST-12), and the half-disc-with-axis-vertex cap above reaches
`ArcParity` there; `chord_join::rehome_rings` (`point_in_loop` over the
new face's outer loop, whatever its carriers).

## A torus-free standalone fixture (GERM, 2026-09-25)

GERM's dumbbell measurement lane reproduced a `contain::contfp` `OnBoundary`
→ `Escalated{bool_contfp_boundary}` with no torus and no F7 in play:
a rectangle touching the axis, `Revolution::Partial(3π/2)`, unioned with a
box sitting on its top cap. The query point is the axis point, which is the
cap arcs' common centre and is collinear with the loop's straight edges.
(Its diag also reads `margin: Invalid`.) The same door stops the
longitudinal spelling of the revolved dumbbell.

## 2026-09-25 — check 9's nesting arm reads the walk (ATREST-12)

`validate::ring_nesting` places ring vertices with
`splitting::containment::point_in_carrier_loop` on every planar outer
loop, with no `loop_shape` dispatch in front of it; the `ArcParity` and
`NoWalk` silences there are closed (the lune, the slot, the half-disc
and the D-rod's cap are rows). **This site is closed.** Two sites are
left on the polygon walk with arc-bearing loops: `contain::contfp`
(CONTACT's ground; `ArcParity` walks the polygon, `NoWalk` refuses)
and `chord_join::rehome_rings` (REACH's row,
`work/cleave/rehome-rings-reads-an-arc-bearing-run-through-the-polygon-walk`).

## 2026-09-26 — the `contfp` site moves onto the carrier walk (CONTACT-4)

`boolean::contain::contfp` now reads its outer loop and every ring
through `point_in_carrier_loop`, and no longer consults `loop_shape`.
The `ArcParity` false `Out` is pinned on the bored D-rod's filleted
transverse cap: the lune point `(−0.3, 0)` reads `Out` on the base and
`In` at the head (`crates/sweep/tests/contfp_reads_arcs_on_their_carriers.rs`).
The `NoWalk` refusal (half-disc, lens) is answered. The walk's `None`
(a spiric or spline edge within reach of the point) is still a typed
refusal, `ContainError::ArcLoopUnsupported`.

Still on the polygon walk with an arc-bearing loop: `chord_join::rehome_rings`
(REACH's row, above) alone. Check 9's site closed first (ATREST-12,
above).

**2026-10-01 (CLEAVE, PR 3660):** `chord_join::rehome_rings` reads the
run through `point_in_carrier_loop` too, so no arc-bearing loop is left
on the polygon walk among the sites this row lists. Whether this row
can close is TANG's call.

## 2026-10-01 — re-measured on main (TANG)

Read at `origin/main` `6000ec92d`. **The row can close.** Every item is
answered in the tree. The one remainder (spiric and spline edges) is a
different capability, so it is filed as its own row:
`work/splice/carrier-walk-has-no-crossing-row-for-spline-edges.md`.

### Callers of the polygon walk

Sweep 1, by symbol, over `crates/`: `point_in_loop\b`, `polygon_walk(`,
`loop_points(`, `ray_parity::`, `ray_crossings(`.

| site | can it be handed an arc-bearing loop? |
|---|---|
| `splitting::containment::point_in_carrier_loop` → `point_in_loop` | **no**. Only when every `LoopEdge` is `Chord` (a line, or null scaffolding) |
| `splitting::containment::carrier_loop_side` → `polygon_walk` | **no**. The same all-`Chord` gate |
| `topo::point_in_loop` (the `pub` re-export in `lib.rs`) | **yes, by contract**. Its doc restricts the domain to "a planar polygon (line carriers)". In the workspace only tests call it: `topo/tests/review_m3_pr3_pil.rs` and `m3_pr3_split.rs` (box loops), and `validate.rs`'s test `an_arc_bearing_outer_loop_is_decided_on_its_own_region`, which calls it on the lune ON PURPOSE to show the polygon reads `Out`. An external caller can still hand it an arc loop and get the polygon's answer. Whether the export should stay `pub` is a contract question, not a defect on any path. |
| `chart_region::point_in_polygon` / `loop_uv_polygon` | **no**. A non-straight chart image refuses `NonPlanarTrim` before any polygon is built |
| `chart_bound::parity` | **no** wrong answer. Arcs carry `ChartEdge::Envelope` boxes, and its certified statement covers the lune between arc and chord with them (module docs) |
| `shell::encloses` (`loop_points`, mean radius) | not a point-in-loop. It orders two loops that one offset made concentric (its doc), so it is outside this class |
| `boolean::shell_witness::face_interior_point` (`face_loop_points`) | candidates only. Each is certified by `certified_in_face` → `point_in_face` → `point_in_carrier_loop` |
| `profile::validate::point_in_loop` | **no**. It runs per `Seg` through `seg::ray_crossings`, which has an arc arm |

**Blind spot of sweep 1**: a parity walk written by hand that calls none
of those names. Sweep 2 aimed at that gap with `% 2 == 1`, `% 2 != 0`,
`& 1 == 1` and `winding` over `crates/*/src`. Its hits were:

- `solid_contain` (`below % 2 == 1`): a curved-wall chart parity over
  azimuth pieces, not a planar polygon;
- `mesh::planar::classify_faces`: combinatorial, over a CDT;
- `profile::validate`: the per-`Seg` walk above;
- the rest are unrelated (geom-core arithmetic, step-import fixtures,
  pncad-py text scanning).

Neither sweep can see a walk that computes parity some other way, such
as a signed-area or winding sum over a vertex list.

### The gate, `loop_shape` and the disc special case

- **The `< 3`-vertex gate is gone as a refusal.** `contfp` reads every
  loop through `carrier_loop_side` and consults no `loop_shape`. The two
  names survive with a new meaning, the spiric or spline remainder below:
  - `ContainError::ArcLoopUnsupported`, whose doc says "the name is older
    than that meaning";
  - `BooleanError::ArcLoopContainmentUnsupported`, raised in
    `boolean::reduce` and `boolean::ops`.

  No refusal anywhere is keyed on a vertex count.
- **`boolean::contain::disc_side` no longer exists.** No hits in
  `crates/`.
- **`loop_shape` / `LoopShape` remain, with ONE production reader**:
  check 9's `validate::ring_outer_meeting`, Arm 4, which reads only
  `LoopShape::Disc`. It decides two whole-circle loops against each
  other from their centres and radii (`circle_pair`). That question is
  about a PAIR of loops, and no single point's walk answers it. Removing
  the `Disc` class would therefore be wrong: the arc-aware walk does not
  replace it.
  *(2026-12-26: PR 11199 took out that arm and `loop_circle`, which `loop_shape` had become. Check 9
  reads each arc of one loop against each of the other, with the same answers.)*
- **`LoopShape::{Polygon, ArcParity, NoWalk}` have no production
  reader.** They are produced on every call and read only by test rows
  that assert a fixture's class: `validate.rs`'s lune test, and
  `contain.rs`'s `LoopShape::Polygon` row. Shrinking `loop_shape` to a
  disc-class reader that returns `Option<LoopCircle>` would be correct.
  The doc paragraphs that argue the polygon walk's domain would go with
  it, and those test rows would have to name the class some other way.
  That is a cleanup, not a defect, and was not made here.

### Item 3: ellipse, spiric, spline

- **Ellipse is answered.** `carrier_loop` reads circles and ellipses
  alike as `ConicArc`, `carrier_walk` crosses them on their conic, and
  `boundary_pre_pass` reads them through `LoopEdge::contact`. The
  `UnrowedCarriers::Chord` mode the row cites no longer exists (no
  hits).
- **The remainder is a spiric or `Nurbs` edge.** It is held as
  `LoopEdge::Unrowed`, a ball. A point that every scheduled ray could
  carry into that ball gets `None`. Callers refuse it as
  `ContainError::ArcLoopUnsupported` (contfp) or
  `PointInSolidError::EdgeCarrierUnsupported` (`point_in_face`).
  Tier 3's `certified_in_face` discards it. `point_in_solid` into the
  join's role probe surfaces it as `BooleanError::Containment`.
- **Is that door reachable?** The body class is: the shelled vessel's
  cavity has a planar face bounded by a spiric, and
  `pis_arc_capped_poses::a_spiric_bounded_face_refuses_only_within_its_reach`
  pins the refusal there through `point_in_face`. Whether a public
  boolean lands a probe inside the ball is unmeasured. The new row
  carries it, and the naming of `None` is
  `work/cleave/carrier-walk-none-is-answered-four-ways.md`.

## Closed (2026-10-01, TANG)

Every site this row named reads arc-bearing loops on their carriers
(`splitting::containment::point_in_carrier_loop` and its walk), and no
production caller hands an arc-bearing loop to the polygon walk (TANG
re-measure, PR 3748). The `<3`-vertex gate and the disc special case
are gone. Two residues have their own files:
`work/splice/carrier-walk-has-no-crossing-row-for-spline-edges.md`
(the spiric/spline remainder) and
`work/tang/loop-shape-keeps-three-classes-nothing-reads.md` (the
`LoopShape` cleanup).
