---
id: two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget
kind: issue
title: Two lunes of one ball's sphere, sharing meridians and a pole, spend the pair budget: their cells overlap on the one carrier, distance reads zero, and no separator parts the two presented sides
status: open
opened: 2026-12-10
priority: P1
---


## Finding

From EMBEDWALK's second residue trace of
`budget-refusals-on-valid-bodies-at-the-merged-gate` (2026-12-11). The
harness is `embedwalk/umbrella-trace-2-probe` (MEASUREMENT ONLY): the
gate's ask logged and passed on main `7a8a776386`, each refused pair
traced (both cells, their regions, the shared set and `Local`s, what
`parted_on_faces` read, the carriers sampled 9 × 9 over the cells, the
support gap of the cells' carrier hulls along the walk's five directions
and along the samples' nearest-points direction), and each departure
split's presentation states. Hosted `probe.yml` runs 48704418242 and
48707744177 (`sweep`, slow set, default ε).

**The bodies.** `sweep` `the_door_reads_seam_regions_as_tier_3_does`:
the union of `lunes_poled(1.0, origin, z)` and
`lunes_poled(0.8, (0.9, 0.3, 0.2), (0, 0.6, 0.8))`, finished, and its
difference. Both tests ask the gate of these valid bodies before they
make the corrupt or over-covered copies they test:
- `a_corrupt_body_does_not_finish_and_the_raw_door_panics_only_where_it_did`:
  `Budget(Pairs)` on Sphere `3v5` / Sphere `6v5` (68 s);
- `an_over_cover_whose_region_encodes_its_side_is_refused_by_the_census`:
  the same, twice, and `Uncertified { Departure }` at a vertex on Sphere
  `1v3` / Sphere `2v1`, twice.

**The pair.** `3v5` and `6v5` are two lunes of one ball's sphere: both
windows are the whole chart, and the carriers sampled over the refused
cells coincide (the same point at the same `(u, v)`, normals 0° apart).
They share three meridian edges and four vertices, the poles among
them. The refusing ask's receipt: 65,526 splits, 48,597 discharged,
18,428 outside, 10,686 certified. Its splits on `3v5` / `6v5`, by
reason:

| exit | splits |
|---|---:|
| departure, both sides presented by a side (`P-side`), no certificate | 18,848 |
| departure, a side at `present_chart`'s `beside_line` fallback (`Local(None)`) | 10,894 |
| distance, lower bound at or below zero, the cells sharing a cell of the carrier | 10,075 |

and the other ball's lunes `1v3` / `2v1` add 9,885 departure and 6,804
distance splits of the same kinds.

**The cell pair at the budget** (depth 39): `3v5`'s cell
`u ∈ [2.63845, 2.64458]`, `v ∈ [−1.56773, −1.56466]`, `Inside`, holding
nothing shared; `6v5`'s cell the same `u` and `v ∈ [−π/2, −1.56466]`,
`Undecided`, holding two of the shared meridians and the pole `7v3`.
The cells overlap on the one carrier, so the box distance is `0` and the
best of the five support directions reads `−9.4e-7`. The faces meet
only at the pole: `6v5`'s part of its cell is the pole and its two
meridians there, which `3v5`'s cell, `3.1e-3` rad off the pole, does
not hold. `parted_on_faces` reads no part of either (both are curved).

On `1v3` / `2v1` the refused cells are the pole's own, both
`Undecided`, both holding the pole `2v1` and two meridians, presented
`P-corner` and `P-side`; the departure arm certifies neither at the
depth floor (`Budget(Depth)` in run 48704418242, `Uncertified` at the
vertex in run 48707744177's other ask).

## Reading

Two faces of one carrier that share a meridian are read as two
carriers. Neither path reads that they are one sphere's disjoint
regions: the distance test cannot part two cells of one carrier that
overlap in its chart, and the departure arm finds no separator between
two sides that continue each other with no fold. A cell that holds its
face only at the pole is read whole.

## Not determined

- Whether reading the pole cell's face part (the pole and its meridians)
  parts the pair on the distance path, as
  `curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`
  would read it.
- Why the union refuses where each ball does not: each finished ball
  (two lunes) is `Embedded` in 0.14 s in the same run, and the union's
  four faces are those lunes cut. Not traced.

## Traced (2026-12-11, validity, cause and PR 8948, `embedwalk/three-p1-probe-*`, MEASUREMENT ONLY)

**Harness.** A probe test file, `sweep`'s `three_p1_probe`, on main
`80588231f1`: each witness body built as its test builds it and asked
`topo::clearance::embedded` at the gate's budgets (depth 40, 65,536
pairs), verdict and receipt logged. The same file on four heads, hosted
`probe.yml`, `sweep`, slow set, default ε:

| head | run |
|---|---|
| main | 48828295598 |
| main + PR 8948's head `2f7c18cc1b` (merge `07fe1b3546`, `clearance.rs`'s two conflicts kept both sides) | 48828514529 |
| main, `injective::monotone` decided as a sign (`Margin::sign_of`, `Band::enclosure_sign()`) instead of at the band | 48828301448 |
| the same, and two cells of one face that do not meet in the chart read by `monotone` over their chart hull first | 48828308184 |
| main, `TURN_FLOOR` raised to 1.1 quarter turns | 48828315455 |

**The asks.**

| body | main | 8948 | the three mutants |
|---|---|---|---|
| unit ball, two lunes, alone | `Embedded`, 127 splits, 0.07 s | the same | the same |
| off ball, two lunes, alone | `Embedded`, 131 splits, 0.07 s | the same | the same |
| union | `Budget(Pairs)` Sphere `3v5` / `6v5`: 65,526 splits, 48,597 discharged, 10,686 certified, 35.6 s | the same, 48,596 discharged | the same |
| unit − off | `Budget(Pairs)` Sphere `1v3` / `2v1`: 65,530 splits, 43,196 discharged, 6,434 certified, 87 s | the same | the same |

The union's receipt is the residue trace's, number for number.

**The body is valid.** `two_lunes` cuts a ball's sphere along one great
circle through its poles, so each ball's two faces are the sphere's two
halves. In the boolean each half is cut again by the other ball. Two faces
of one sphere on either side of a great circle meet only on that
circle, which is their shared meridians and the poles on it. They do not
meet elsewhere. `[topology.tiers]`'s three face-level distances are met
by far. No boundary piece is unshared within a band of the other face
except at what they share, and each lune has points a radius from the
other. Each ball alone is `Embedded` at a coarse cell. Nothing in the
geometry is near the band.

**Why the pole is not read as shared.** The pair at the budget (the
residue trace's): `3v5`'s cell `u ∈ [2.63845, 2.64458]`,
`v ∈ [−1.56773, −1.56466]`, is `Inside` and holds nothing shared. `6v5`'s
cell is the same `u` with `v ∈ [−π/2, −1.56466]`, which holds the pole
line `v = −π/2`. At that `u`, `6v5`'s face is not present except at the
pole, because its lune is the other half. So the cell is `Undecided`
only because the pole vertex is in it, and its whole rectangle
contains `3v5`'s rectangle in the chart. The walk asks the pair on the
distance path, since `3v5`'s cell shares nothing. Two cells of one
carrier that overlap in the chart are at distance 0, and the
supports read `−9.4e-7`. `parted_on_faces` reads plane faces' parts
only. So `6v5`'s cell is read whole, not as what its face holds there,
which is the pole point, `3.07e-3 · R` from `3v5`'s cell. Halving
`6v5`'s cell along `v` leaves a pole cell whose chart rectangle shares a
side with `3v5`'s next cell down. On one carrier that is distance 0
again, so, read off the geometry (the probe does not log the
subtree), the distance path never parts the pair at any depth.
Neither is it a touching pair, because `3v5`'s cell holds no shared
point. The pole is shared by the faces, but neither cell presents it as
shared. It is the vertex of one cell and absent from the other.

The departure splits on the same pair (`P-side` both, 18,848; `Local(None)`
10,894) are the cells along the shared meridians. There the two faces
continue each other across the meridian with no fold. The separator that
parts them is the great circle's plane, which is not a separator the
arms propose (a face's own surface is the other face's carrier too).

**Cause, by arm.** (1) The distance path: a curved cell that holds its
face only at a chart singularity is read whole, and on one carrier
that is zero distance. (2) The departure arm: two faces of one carrier
across a shared meridian have no proposed separator. (1) is what the
pair at the budget meets.

**Proposed fix, by ground.**
- EMBEDWALK, `crates/topo/src/clearance.rs` (`parted_on_faces` /
  `LocalMemo::part`): read a curved cell whose face is present in it only
  at a pole vertex as that vertex's point. Such a cell is `Undecided` only
  for holding the pole, and the rest of its rectangle is outside the face.
  The pole is then a point hull against the partner's cell, and the
  distance arm parts this pair at once (`3e-3` m against the band's
  `1e-8`). This is the curved-part reading
  `curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`
  names, narrowed to the pole case, which needs no trim reading.
- The meridian pairs, a design question: two faces on one carrier are one
  surface's disjoint regions. Read with the chart's injectivity over the
  two cells' hull, as a face against itself is (the `meet` arm's
  `monotone`), they need no separator off the pole. At the pole the chart
  is singular, so the pole cells still need (1) or the straight-angle
  corner reading. Not measured here.

**PR 8948 moves nothing here.** Both carriers are one sphere, so the
depth about its centre is the radius for both cells and the radial gap
is 0 (run 48828514529, receipts as on main).

**Not verified.** Neither fix was built. Why the `a − b` body refuses
on the off ball's pole pair (`1v3` / `2v1`, both cells holding the pole,
`P-corner` / `P-side`) while the off ball alone is `Embedded` in 131
splits was not traced past its receipt.

## The pole cell read as its pole (2026-12-12, `embedwalk/lune-pole`)

Arm (1) is built. `clearance`'s `cell_hulls` reads a sphere face's cell
that holds the face at most at its poles as the cover over its slivers
there (`injective::sphere_pole_slivers`, through `LocalMemo::poles`). It
reads that where the cell's band strictly between the polar latitudes
holds no chart point of the face: no chart box of the face's boundary
(joints, and rows read piece by piece or as latitude lines) meets any
whole-turn copy of the band, and the band's station is off the face.
The proof is in the reader's docs. The extent alone could not read the
witness: the union's `6v5` has the extent `u ∈ [1.574, 2π]`, a hull of
its rows that covers the refused cell's `u = 2.638`, while the face is
absent there. After review, the reader asks the boxes and the station
in every case and does not read the extent's `u`. The pair at the budget is now discharged at
once, pinned on the lune sheet by
`clearance::pole_part_rows::the_two_lunes_pair_at_the_budget_is_discharged_unsplit`,
which splits on main.

**The witnesses still refuse `Budget(Pairs)`, now mostly on the departure
arm.** Split counts by face pair and arm, logged on main `4e91ffa08a` and
on the branch (hosted `probe.yml`, `sweep`, slow set, default ε, runs
48905368123 and 48908902251, MEASUREMENT ONLY). `PP` means both cells
reach a pole, `-P` / `P-` one, and `--` neither. A count under 54 is one
the log's top 14 did not show.

| ask | pair, arm | main | branch |
|---|---|---:|---:|
| union | `3v5` / `6v5`, distance (`-P`, `P-`, `--`) | 4,577 + 3,864 + 1,639 | under 54, under 54, 1,087 |
| union | `1v3` / `2v1`, distance (`-P`, `P-`, `--`) | 2,371 + 2,467 + 1,966 | under 54, under 54, 1,168 |
| union | `3v5` / `6v5`, departure `PP` | 28,465 | 33,963 |
| union | `1v3` / `2v1`, departure `PP` | 9,899 | 13,084 |
| unit − off | `1v3` / `2v1`, distance (`-P`, `P-`, `--`) | 8,841 + 6,535 + 5,614 | 54 + 42 + 3,687 |
| unit − off | `1v3` / `2v1`, departure `PP` | 25,056 | 35,548 |
| unit − off | `1v3` / `2v1`, departure `--` | 10,289 | 15,149 |

The union now refuses on `1v3` / `2v1` (65,526 splits, 47,698
discharged, 69.6 s; main: `3v5` / `6v5`, 48,596, 41.3 s). Unit − off
still refuses on `1v3` / `2v1` (65,530, 41,790, 153.8 s; main 43,196,
140.7 s). The distance splits at a pole are gone. The budget they used
now goes to the departure arm, mostly on pairs of pole cells that both
hold their face at the pole they share, and the rest on cells along the
shared meridians. Those are arm (2) and the pole cells' corner reading,
which this row's design question covers, so the row stays open.

The `--` distance splits that remain are cells beside a pole that do
not reach it. The reader reads only cells that reach a pole. The same
proof reads a cell short of the pole as holding none of its face where
its column is clear and its station is off the face. Run 48905375089
read those cells that way, before that limit was added, and took these
counts, in the table's order, to under 54, 236 and 236. That reading was not kept, because
its cost on bodies that embed was not measured.

Not covered: a cone's apex, a spindle sheet's apexes and a spline
chart's collapsed side, which are the chart's other singular points.
Their cells are read whole, as before. These, and the cells beside a
pole above, are scheduled on
`the-pole-sliver-reading-stops-at-a-sphere-cell-reaching-its-pole`.

## Two faces of one sphere read as one chart (2026-12-14, `embedwalk/lune-meridian`)

**Corrected 2026-12-22 (PR 9774):** the reading is asked of two faces that
wear one surface record (one `SurfaceKey`, in one body). It no longer
compares the carriers' values, as the next paragraph says it does.

Arm (2) is built, narrowed to a sphere. `clearance::one_sphere` reads a
pair of cells of two distinct faces whose carriers are one sphere as
values (one frame, one radius, bit for bit) through their one chart
(`injective::one_sphere_meets_on_shared`, the argument in its docs). It
is tried on the touching path after the departure would split, and on
the distance path after `parted_on_faces`. Off the poles the sphere's
chart is one to one up to whole turns, so a common point of the two
cells lies in `ra ∩ (rb + kτ)`. There every mark of either face's
boundary must be the row of an edge both faces bound, read as a
meridian spanning the band, and each column between those meridians
has one face's station placed off it. What it concedes is a few ulps
of the chart beside a shared meridian, and a pole's sliver where the
pole is a vertex of both faces. That is modulo premise P: the rows lie
on their edges only within the joint concession's `4ε`, which is the
worst case. Not used: `monotone` over the hull.
On a sphere the chart's injectivity is the carrier's own (`by_kind`),
and `monotone` cannot hold over a hull that reaches a pole.

**Superseded (2026-12-16).** The table below was measured before PR
9355's fix pass, and does not hold of what merged: that pass asks the two
carriers to be point enclosures, which this sphere's are not, so the
reading is not asked of these bodies and `union` and `unit − off` refuse
`Budget(Pairs)` again, as in the `main` column. That is the row
`the-one-chart-reading-is-never-asked-of-the-lune-witnesses-whose-sphere-axis-is-no-point`,
which the unit `sphere-key` closes. The column the table's refusal
stopped at is placed since PR 9479.

**The witnesses now refuse at the depth floor, not on the pair budget.**
Hosted `probe.yml`, `sweep`, a measurement test asking
`clearance::embedded` at the gate's budgets (depth 40, 65,536 pairs),
default ε, main `d210aafd09` against the branch (runs 49469728242 and
49475165820, MEASUREMENT ONLY):

| ask | main | branch |
|---|---|---|
| union | `Budget(Pairs)` `1v3` / `2v1`: 65,526 splits, 47,698 discharged, 11,266 certified, 59.4 s | `Uncertified { Departure }` `1v3` / `2v1` at edge `3v1`: 18,033 splits, 9,090 discharged, 1,779 certified, 37.8 s |
| unit − off | `Budget(Pairs)` `1v3` / `2v1`: 65,530 splits, 41,790 discharged, 9,908 certified, 130.4 s | `Uncertified { Departure }` `1v3` / `2v1` at edge `3v1`: 6,081 splits, 3,006 discharged, 718 certified, 13.1 s |
| unit ball alone | `Embedded`, 127 splits | `Embedded`, 63 splits |
| off ball alone | `Embedded`, 131 splits | `Embedded`, 65 splits |

**What still refuses.** The pair at the floor (run 49478543773, the
same probe with the refusal traced): `1v3`'s cell
`u ∈ [−5e−324, 1.198e−5]` from the window's south end to
`v = −1.5707903`, holding the pole, against `2v1`'s cell
`u ∈ [1.198e−5, 1.798e−5]`, `v ∈ [−1.5707933, −1.5707903]`. The cells
meet along one side, beside the shared meridian at `u = 0`, `4.5e−6`
rad from the pole. The reading's one column there is that side, and its
station lies about `5e−11` R from the meridian, within the band, so neither
face's point door places it off the face and the reading declines. The
departure does not part the pair either. Every cell that near the pole
and the meridian is within the band of the meridian, so no smaller cell
helps.

**Owed.** A reading that places a column off a face by the chart rather
than by the point door in space, filed as its own row:
`a-column-beside-a-shared-meridian-near-a-pole-is-placed-only-by-the-point-door`.
This row stays open until the witnesses embed.

## Measured on the gate's landing census (2026-12-15)

The EMBEDGATE landing census of the at-rest gate covered the `sweep::all`
tests that PR 9341's closure run (run 49464544852) never reached. Each
test below is green on main `adb627477f` and red on `embedgate/gate`
`9c2e89f274`, run in CI's closure config (`--profile ci`, opt-level 1).
So each one is a **gate-landing blocker**. The pair was read off the
refusal. Kinds and edges come from a probe that was measurement only,
at the gate's refusal, on the first refusing body. This row's priority
is left as it is.

- The row's two tests refuse at the union of the two `lunes_poled`
  balls:
  - `the_door_reads_seam_regions_as_tier_3_does::an_over_cover_whose_region_encodes_its_side_is_refused_by_the_census`
    (`crates/sweep/tests/the_door_reads_seam_regions_as_tier_3_does.rs:541`)
    is refused `Budget(Pairs)` on `1v3`/`2v1`.
  - `a_corrupt_body_does_not_finish_and_the_raw_door_panics_only_where_it_did`
    is the same union. Its `g()` turns the refusal into `None`, which
    panics at `:607`.
- **Three more tests, of the same shape:**
  `seam_siblings_flipped_together::a_chain_of_three_siblings_reads_one_side`,
  `::a_flip_of_one_seam_sibling_is_named_by_the_regions_side` and
  `::seam_siblings_flipped_together_are_refused_by_name`. Their
  "#1 union" of two `two_lunes` balls
  (`crates/sweep/tests/seam_siblings_flipped_together.rs:147-165`) is
  refused `Budget(Pairs)` on Sphere `4v3` / Sphere `5v3`. Those two
  faces share three circle edges, `3v5`, `5v3` and `8v3`, and the body
  is four sphere faces. The ask takes 180 s at opt-level 1.

**The three `seam_siblings_flipped_together` tests are traced
(2026-12-22).** With the two faces read as one sphere, the one-chart
reading declines them at the north pole they share, whose joints round
short of its latitude:
`the-one-chart-reading-misses-a-shared-pole-whose-joints-round-an-ulp-short-of-the-poles-latitude`.
