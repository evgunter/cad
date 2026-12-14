---
id: no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth
kind: issue
title: A tangent (Seam) ruling's heading-bisector plane leans off the common tangent plane in proportion to the cell, so no first-order separator signs the cylinder at any depth
status: closed
closed: 2026-12-13
opened: 2026-12-07
priority: P0
cost: M
pr: 8900
refs: [a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero, the-departure-arm-refuses-valid-bodies-at-the-merged-gate]
branch: embedsmooth/tangent-seam
---

## Finding

Traced by EMBEDCHART's lane `embedchart/reflex-unshared-clip`
(2026-12-06), on `origin/embedchart/reflex-unshared-clip-measure`
(`embedgate/gate-measure` with main `e5cb19f38b` merged, `TMP_TRACE`,
`TMP_DEPTH` overriding the gate's depth floor), dev profile at
opt-level 1, f64. Ground: `planes_through`, `graph_of` and `sign_on` in
`crates/topo/src/injective.rs`, the departure's reading across a `Seam`.

**Witnesses** (gate-only `editor-core::all` tests, the shared ruling
classed `Seam` by tier 3, the faces tangent along it):

- `intent_s6_d_tangency::a_boss_on_a_revolved_band_is_unproven`: the
  plane `3v3` against the cylinder `5v7` across the ruling `17v1`,
  vertex `9v1`.
- `intent_s6_e_traced_on_a_face::a_hole_parallel_to_the_face_by_value_only_asks_for_the_axis`:
  the cylinder `3v1` against the plane `9v1` across `12v5`, vertex
  `13v1`.

With the cylinder's cell beside its reflex chart corner presented by its
corner point (`Zero::Point`, EMBEDCHART's PR for
`a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero`;
on the first witness only with the corner line an ulp inside the cell
granted, which that row leaves unread), every separator offered reads
the plane's piece signed and the cylinder `None`: the plane through the
ruling `At(Positive, 1.8e-4)` / `None`, the graph `None` / `None`.

**Why, at any depth.** The plane through the ruling leans off the
common tangent plane by about an eighth of the cylinder's cell in `u`:

| witness | cylinder cell `Δu` | plane normal's lean |
|---|---:|---:|
| first, depth 40 | `2.0e-3` | `2.56e-4` |
| first, depth 48 | `5.1e-4` | `6.39e-5` |
| second, depth 40 | `1.5e-3` | `1.92e-4` |
| second, depth 48 | `3.8e-4` | `4.79e-5` |

Leaving the ruling into the face by `s` (radians of `u`), the cylinder
reads `ψ ≈ r(−θ·s + s²/2)` against a plane leaning `θ`. `∂ψ/∂u` is
then `r(s − θ)`, of one sign over `[0, Δu]` only where `Δu < θ`. With
`θ ≈ Δu/8` that never holds, so no depth signs the corner, and the
split runs to the floor (`Uncertified { Departure }` at depth 40, and at
48). A plane leaning a fixed angle `θ` across the tangent plane would
sign every cell narrower than `θ`. Whether that, or a second-order read
of the tangent plane itself (`the-second-order-arm-certifies-a-declared-wedge-0-edge`
reads `End` edges only), is the right reading is this row's question.

**Reach** (rebuilt from `editor-core::all` and `topo::all` only; lane
C's census lists were not committed): 19 of the 22 tests in the three
buckets Cylinder/Plane, Plane/Cylinder and Cylinder/Cylinder still
refuse `Uncertified Departure at edge` once the corner point is named,
10 Cylinder/Plane and 9 Plane/Cylinder:
`measure/reflex-unshared-clip/buckets.tsv` on
`origin/embedchart/reflex-unshared-clip-measure`.


## 2026-12-10: a third witness, the bracket turned and mirrored (EMBEDSMOOTH lane bracket)

This witness is [`band_mixed_corner`]'s bored bracket, every edge
filleted at `0.249`, read on `embedsmooth/bracket` with the bracket's
sphere windows capped at their poles (option A,
`three-fillet-bodies-embedded-at-f64-refuse-at-interval-on-pairs-untraced`),
at `f64`, in a release build. As built, a hundred units off and off
the dyadic grid, it is Embedded within the default budget; as built
the receipt is 6,067 discharged / 5,818 splits. Turned about a generic
axis and mirrored, it refuses:

| pose | budget | verdict | discharged / splits |
|---|---:|---|---|
| turned | 65,536 | `Budget(Pairs)` on plane 4v1 × band 31v1 | 45,127 / 65,126 |
| mirrored | 65,536 | `Budget(Pairs)` on 4v1 × 31v1 | 45,578 / 65,092 |
| turned | 1,048,576 | `Uncertified Departure`, plane 1v1 × cylinder 27v1 across the tangent line 46v1, depth 40 | 205,996 / 205,759 |
| mirrored | 1,048,576 | the same | 202,595 / 202,352 |

The 1M exit is this row's signature: a plane against a cylinder across
the ruling they are tangent along, refused by the departure arm at the
depth floor. The lean was not read on the bracket.

A probe in the turned pose counted the splits per pair. The pairs that
split most are, in the touching branch, the plate's side-wall planes
against their own fillet bands across their tangent lines:

| pair | touching-branch splits |
|---|---:|
| 5v1 × 35v1, 5v1 × 24v1, 3v1 × 27v1, 3v1 × 26v1 | ≈ 32,057 each |
| 4v1 × 31v1, 4v1 × 25v1 | 16,057 each |
| 7v5 × 62v1 | 13,597 |
| 7v5 × 47v1 | 9,069 |

The distance branch split only 13,654 times in all, on band pairs
`0.002` apart (25v1 × 31v1, 26v1 × 27v1, 24v1 × 35v1).

**As built against turned.** As built, the same seams discharge and
the whole bracket costs 5,818 splits. Turned or mirrored, each seam
pair runs to the floor. As built, the side walls are axis planes.
Why that frame discharges them was not traced. The bracket's row
`the_bracket_a_hair_short_of_its_bands_crossing_is_embedded_as_built_and_placed`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`) pins the
turned and mirrored poses at their `Budget(Pairs)` refusal and points
here.

[`band_mixed_corner`]: ../../crates/sweep/tests/band_mixed_corner.rs

## Measured on main (2026-12-10, the residue trace)

Evidence from the residue trace of
`embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`. The gate's
ask runs on main `e4ad0b1383`, logged and passed. Each refused pair carries
its trace: path and split reason, both cell regions, what `parted_on_faces`
read, the shared set and both cells' `Local`, and the two carriers sampled
over the cells (`embedwalk/residue-trace-probe`, MEASUREMENT ONLY).

Three `sweep` tests refuse `Budget(Pairs)` with this row's shape: a plane
and a cylinder tangent across their shared edge. The normals are parallel
there to 1e-4, and the sampled carriers meet to 1e-16. Each is a touching
pair (`Near` non-empty) with both faces presented
(`both-presented:no-undecided-margin`, plane `P-side`, cylinder `P-side`
or `P-none`), and its departure splits until the budget runs out. The
cylinder's cell keeps a whole quarter turn in `u` (`[5.4978, 6.2832]`)
while the pair is halved along the edge (`v`). The cells' diameters are
3.5e-4 and 2.4e-4.
Traced in run 48540071534:

- `review_d2_adv_probes::d2_no_input_reaches_a_panic`: Plane `5v1` / Cylinder `12v1`, depth 39.
- `review_d2_adv_probes::d2_reached_variants`: Plane `5v1` / Cylinder `22v1`, depth 39.
- `review_blend4_r2_probes::r2_no_sliver_wedge_pose_is_silently_wrong_on_the_corner_path`:
  Plane `5v1` / Cylinder `13v1`, depth 34, both `P-side`.

Whether tier 3 classes these shared edges `Seam` was not read.

## Measured at the gate's ask (2026-12-10, EMBEDWALK lane junction-trace)

This is `embedwalk/junction-trace-probe`, MEASUREMENT ONLY: main
`2ec87308a4` with the gate's ask logged and passed. Each refusing
ask's near-path pairs are logged at the floor, with the exit
`injective::first_order` took, both presentations, tier 3's class of
the shared edge, and the ties at the near vertices. Hosted probe runs
48578821480 and 48581642102 (`sweep`, default ε).

Two `sweep` tests have this row's shape: a plane and a cylinder sharing
a ruling that tier 3 classes `Seam`. These are the box face `y = 1`
and the wall of a fillet's arc tangent to it, where the arc meets `A`'s
straight side. Every refused pair is presented on both sides. The
carrier arm is not tried (`creased` is false across a `Seam`), and the
pair takes the final `Split { Departure }` at every depth, refusing at
40. Each refusing cell holds the ruling's end vertex, where tier 3 also
keeps a tie between the cylinder's arc and the plane's line (e.g.
`14v1: [28v1, 27v3]`):

- `a_box_along_a_fillets_line_arc_junction::a_box_along_the_junction_at_rest`:
  14 of its 36 refusing asks: `6v1`/`9v1`, `4v1`/`9v1`, `2v3`/`5v1`
  (two each) and `4v1`/`5v1`, `5v1`/`6v1` (four each).
- `…::a_box_along_an_inflection_ruling`: 20 asks at a `Seam` ruling,
  both poses: `8v3`/`12v3`, `3v3`/`5v1`, `2v3`/`5v1`, `6v3`/`7v5`,
  `1v3`/`6v1` (four each).

Whether the cells along the ruling away from its end would certify was
not read. The walk stops at its first refusal, and every one logged is
at the end vertex.

## 2026-12-10: read at second order (EMBEDSMOOTH lane tangent-seam)

**The trace.** On the first witness the cylinder's cell beside its
reflex corner is presented by no piece (`None`), and the plane's cell
is a `Pair`: a `Side` piece on the ruling and a `Point` piece at vertex
`9v1`. The plane through the ruling reads `At(Positive, 9.0e-5)` /
`None`. A plane leaning a fixed angle cannot help at this corner: the
cylinder's cell beside its reflex chart corner and the plane's face lie
over the same half of the common tangent plane, so no plane through
the ruling signs them oppositely. The cylinder's own carrier does: it
reads the plane's `Side` piece curving off at relative curvature about
`1.0`. That is the second-order arm (`second_order_edge`, E7), until
now read across `End` edges only.

**As built against turned (the bracket).** The plate's side walls are
strips `0.002` wide between two tangent lines (the seams to the top and
bottom fillet bands). Neither pose presents a wall's cell at the seam
(`Unpresented::Local`); as built such cells shrink to `2^-10` a few
hundred times per pair and some other separator parts them; turned,
the cells stall with one axis at `2^-9` (the strip's width), `Local` at
every depth, thousands of times per pair (3v1 × 27v1 7,827; 4v1 × 31v1
5,132), and the departure keeps refining the plane. Reading the seam
at second order needs no presentation of the plane: its carrier is the
separator, and the band's `Side` piece curves off it.

**The fix** (`crates/topo/src/injective.rs`): `first_order` reads a
pair across a shared edge tier 3 classed `Seam` at second order
(`seam_parted`) where no first-order separator parted it, and only
there; a crease or an unclassed edge is never read so. `Seam` and `End`
share tier 3's first-order tangency decision at the fold lever, so the
rate concession `curving` takes for `End` holds for `Seam`. A piece
whose zero is its corner at one of the edge's vertices is read too
(`cornered`): its relative curvature is bounded below over the corner's
quadrant by `min(g_aa, g_bb) + min(g_ab, 0)`, the cross term by
polarization, so a corner holding the ruling's line never parts.

**Verdicts, before → after.**

"Before" is main twice: `47fbdfc848`, where the lane started, and
`208b70aec4`, past main's centred linear rate (`rates_on`), whose pin
the bracket row carried until this branch.

| witness | before, `47fbdfc848` | before, `208b70aec4` (main's pin) | after |
|---|---|---|---|
| bracket as built (release) | Embedded, 3.35 s | Embedded | Embedded, 1.15 s |
| bracket turned | `Budget(Pairs)` 4v1 × 31v1, 7.4 s | `Uncertified Departure` cylinder × plane across an edge | Embedded, 3.7 s |
| bracket mirrored | `Budget(Pairs)` 4v1 × 31v1 | `Budget(Pairs)` 4v1 × 25v1 | Embedded, 3.8 s |
| bracket a hundred units off | Embedded | Embedded | Embedded, 1.16 s |
| s6_d/s6_e embedding probe (30 readings) | 14 refuse across a `Seam`, one at the depth floor | not read | none refuses across a `Seam` |

The s6_d/s6_e readings do not yet go Embedded: each now refuses
further on, across a `Crease(Concave)` between the cylinder and a
plane near the seam's vertex (filed on EMBEDCHART as
`a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure`),
or at a plane/plane vertex, or a `Crease(Convex)` plane/cylinder edge.
The gate is not merged, so those tests pass either way. The bracket
row is now `the_bracket_a_hair_short_of_its_bands_crossing_is_embedded_in_every_pose`.

**A fourth witness, the holed plate** (`a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose`):
the top plane `1v1` against the strip's fillet cylinder `33v1` across
the tangent ruling `69v1`. Embedded before and after; the pair's
deepest visit, read with a temporary probe on the walk's frontier
(removed), main merged at `208b70aec4`, release, with the seam reading
switched off and on:

| pose (both scalars alike) | deepest `1v1 × 33v1`, off → on | `discharged / splits` at `f64`, off → on | at `Interval`, off → on |
|---|---|---|---|
| as built, non-dyadic | 37 → 14 | 3,638 / 3,506 → 2,651 / 2,519 | 4,120 / 3,988 → 3,133 / 3,001 |
| turned, turned and 100 out | 38 → 17 | 5,168 / 4,999 → 3,634 / 3,465 | 5,168 / 4,999 → 3,634 / 3,465 |

The pair is now decided 23 levels or more above the floor, which closes
`the-holed-plates-plane-against-its-strip-is-decided-at-the-depth-floor`.

Since main's per-cell depth floor (PR 8930), the bracket's turned pose
holds on main without this reading; the mirrored pose still refuses
there, `Budget(Pairs)` on 4v1 × 25v1, and holds with it.

**Review fixes (PR 8900's dual review).** The second-order arm holds a
zero side or curve to the edges tier 3 read tangent: every edge its
`Along` names must be classed `End` or `Seam` (`tangent_along`), so a
side merged across a joint onto a crease concedes no rate, for an `End`
as for a `Seam`. The corner bound (`cornered`) is pinned at high corners
(the quadrant's sign on the mixed term), on a curved piece under an
affine frame read negative (the negative branch), and by value on a
plane corner, that curved corner and an obtuse sphere corner (both axes'
speeds, and the mixed term's chart derivative `2·Φ_xy`), and the corner's
vertex is read off the shared edge's rim in a row of its own.
