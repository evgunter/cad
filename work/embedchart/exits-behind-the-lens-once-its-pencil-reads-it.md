---
id: exits-behind-the-lens-once-its-pencil-reads-it
kind: issue
title: Once the pencil parts the lens, 41 node asks exit elsewhere (Departure across an edge, the distance walk's depth floor) and 14 still refuse SecondOrder at a node
status: closed
opened: 2026-12-04
closed: 2026-12-24
priority: P2
cost: M
---


## Finding

Filed by `embedchart/lens-pencil` (PR 8236) on 2026-12-04, from its census
door (`TMP_GATE`, every solid at rest asked alone, dev opt-level 1) over
`bisector_nodes::`, `verbs_germarms2` and `node_probe_rows`, before (main
`d2ab214363`) and after. All moves are at `f64`:

- 288 asks `Uncertified { SecondOrder }` at a node → `Embedded`.
- 23 → `Uncertified { Departure }` at an edge: `a_rod_against_a_bore_builds_every_operation` 8,
  `an_oblique_seam_near_a_node_builds` 8, `a_seam_builds_from_twice_root_band_off_a_node` 5,
  `an_arc_beside_a_far_node_refuses_as_itself` 2.
- 17 → `Budget { Depth }` (the distance walk's floor): `a_rod_against_a_bore…` 6,
  `slanted_bores_build_every_operation_one_difference_pinched_to_itself` 6,
  `a_seam_builds_from_twice_root_band_off_a_node` 3, `an_arc_beside_a_far_node…` 2.
- 1 → `Uncertified { Departure }` at a vertex (`an_arc_beside_a_far_node…`).
- 14 still refuse `SecondOrder` at a node: `a_rod_against_a_bore…` 8,
  `verbs_germarms2::every_pose_of_the_family_builds_at_its_closed_form` 5,
  `seams_off_the_pinch_build_every_operation_at_the_closed_form` 1.

The 41 were hidden behind the lens's refusal at depth 0, which ended each
walk first. Not traced: which pair each exit is, and whether the 14 are lenses
the pencil does not read (a cell on the node's corner alone whose one-arc
presentation is structural, a residual or sagitta in the band) or lens pairs
split to the floor. No ask moved from `Crosses` or any other refusal to
`Embedded`.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

CHANGED. The seven tests the row names, through the census door of `embedchart/run-junction-measure-final` `a9195069a8` (clearance.rs and validate.rs only), dev opt-level 1, on `embedchart/p2-triage-measure`, `f64`. The
before column is the row's refusals, after PR 8236:

| test | before | now |
|---|---|---|
| `bisector_nodes::a_rod_against_a_bore_builds_every_operation` | 8 `Departure` (edge), 6 `Budget(Depth)`, 8 `SecondOrder` | 55 E, 6 `Budget(Depth 40)`, 4 `Crosses` |
| `bisector_nodes::an_oblique_seam_near_a_node_builds` | 8 `Departure` (edge) | 52 E, 4 `Departure` (vertex) |
| `bisector_nodes::a_seam_builds_from_twice_root_band_off_a_node` | 5 `Departure` (edge), 3 `Budget(Depth)` | 48 E, 8 `Departure` (vertex) |
| `bisector_nodes::an_arc_beside_a_far_node_refuses_as_itself` | 2 `Departure` (edge), 2 `Budget(Depth)`, 1 `Departure` (vertex) | 29 E, 1 `Departure` (vertex `26v1`) |
| `bisector_nodes::slanted_bores_build_every_operation_one_difference_pinched_to_itself` | 6 `Budget(Depth)` | 88 E, 5 `Budget(Depth 40)`, 1 `Crosses` |
| `verbs_germarms2::every_pose_of_the_family_builds_at_its_closed_form` | 5 `SecondOrder` | 358 E, 2 `SecondOrder` (vertices `17v1`, `20v1`) |
| `verbs_germarms2::seams_off_the_pinch_build_every_operation_at_the_closed_form` | 1 `SecondOrder` | 18 E |

Refusals across the seven: 55 before, 26 now. No `Departure` across an
edge is left. The `Departure` refusals now are at a vertex the pair
shares alone (`22v1`, `23v1`, `25v1`, `26v1`). The 4 `Crosses` on the rod
are `Coincidence` at 2.4e-13 (`3v1` × `16v5`, `8v9` × `12v11`). The before
column has no count of `Crosses` to compare them with. None of this was
traced to a pair or a cell. What moved it was not bisected. The other
`bisector_nodes` and `verbs_germarms2` tests behind the row's 288 were
not re-run.

## Traced 2026-12-17 (`embedchart/lens-exits`)

Main `e35386170d`, the seven tests through the same census door
(`TMP_GATE`, clearance.rs and validate.rs of `a9195069a8`), dev
opt-level 1, `f64`. The tally matches the table above: 26 refusals and
5 `Crosses`. Each first refusal was traced to its cell pair and its
site by measurement-only probes on `embedchart/lens-exits-measure`.
The 26 and the 5 fall into five causes.

| cause | asks | where | which reading refuses |
|---|---|---|---|
| A. Routed pairs beside a crowded lens node | 12 `Departure` (vertex) | `a_seam_builds_from_twice_root_band_off_a_node` 8 (`26v1`, `23v1`, `22v1`), `an_oblique_seam_near_a_node_builds` 4 (`25v1`, `22v1`) | the walk's depth floor (79–80) on a pair the first-order separators leave unparted |
| B. A cap and a wall that meet at a vertex alone, each read on through it | 1 `Departure` (vertex `26v1`) | `an_arc_beside_a_far_node_refuses_as_itself` | `stuck_together`, refused at once at depth 12 |
| C. The pencil refuses a cell it could split | 2 `SecondOrder` (`17v1`, `20v1`) | `every_pose_of_the_family_builds_at_its_closed_form` | `pencil`, `Unread` at depth 10 |
| D. A shell touching itself at a node, read by distance | 11 `Budget(Depth 40)` | rod 6, `slanted_bores_…` 5 | the distance walk's floor |
| E. The same touch, read as met | 5 `Crosses(Coincidence)` | rod 4, `slanted_bores_…` 1 | the verifier, at the node itself |

**A.** These are two cylinder walls of one lens (`6v3` × `7v3`, `3v1` ×
`10v9`, …). They share the node's two crease arcs, and the far rod's
seam lies near the node, 2·√escalate off it (3e-4 rad on the oblique
test). The cells holding the node reach the seam, so the pencil reads
them as `crowded` and answers `Smaller` on every cell from depth 0 down
to about 56. Only there does it part them (`Parted` at depths 56 and 58).
Its ball, `√(2·band/κ)`, is 5.48e-5. Meanwhile the halvings leave
sibling pairs about 2.4e-4 from the node, about 4.4 balls out. Each of
those cells is near the shared arcs but holds neither arc nor the node.
So `Near::of` is empty and the pair is routed on the faces' shared edges
(`clearance.rs:2827`). The pencil is never asked, since `lens` reads
`near.vertices`, which is empty. `first_order` presents both faces
(`Ok`), and no separator parts them. Every split ends the same way
(`presented-unparted`, the last `Split` of `first_order`), down to the
floor at depth 79–80. The refusal names `Vertex(node)` because
`near.cell` of the routed near set is the arcs' common end. Not traced:
which separator should part a pair 4.4 balls off the node, where the
second-order gap is about 19 times the band's zero, and why none does.
The cells hold the far rod's seam (`u = 2π`).

**B.** `3v1` is B's wall, a rod about `y`, and `15v3` is A's cap at
`z = 0`. They share the vertex `26v1` alone, where the cap's rim
touches B's ruling `x = 1`. Both are stuck at `26v1`. No lens is read,
because they share no edges. So `first_order` refuses `Departure` at
once (`stuck-together`, no lens). This is the first bullet of
`a-vertex-alone-pair-both-read-on-through-the-vertex-refuses` (P3), two
faces each read on through a vertex they share alone, as a measured
instance. It needs a reading of the two runs apart off the vertex.

**C.** Two cylinders (`5v3` × `6v3`, `7v9` × `11v3`) form a lens at a
node. The cells are about 0.64 and 0.75 of the radius in reach, the
ball is 5.48e-5, and neither cell is crowded. Each order's
`plane_side` reads its plane's rate across the arc over the whole
rectangle, and the rate straddles zero (`[−0.14, 1.26]`,
`[−0.21, 1.32]`). So no side is read. With `crowded` false the pencil
answered `Unread`, a refusal at once. But `Unread` means that no
smaller cell holding the node changes the answer, and a smaller cell
narrows that rate. **Fixed in this branch** (`injective.rs`):
`plane_side` now tells an undecided rate (`Unsided::Undecided`) from
a presentation it cannot read, and the pencil answers `Smaller` for an
undecided rate while a cell reaches past the ball. A split certifies
nothing, so this cannot make a false `Embedded`.

**D and E.** These are the rod's and the slanted bores' self-touching
shell. At each node `(±1, 0, 0)` it holds two distinct valence-2
vertices, for example `41v1` and `23v1`, or `50v1` and `34v1`
(`69v1`/`68v1` on the slanted test). The two faces asked share no
vertex. Each holds one of the two coincident vertices. The `Crosses`
stations are at the node itself: `(-1, 0, -2.3e-13)` against
`(-1, -4.6e-14, 0)`, and on the slanted test 8.5e-11 apart. That is the
touch, a true meeting of the faces. The `Budget` asks are the same
configuration where the distance walk reaches its floor at the node
before the verifier finds two stations within ε. **None is the class of
`two-walls-tangent-at-a-vertex-alone-read-crosses-by-distance-beside-the-vertex`**,
where the two faces do share a vertex and the stations are 3e-5 off
it. The door asks `embedded` over every face of the solid, and that
reads no contact record. The census proper backs a self-touch with the
op's record (`[topology.records]`). Whether the op records these
touches was not read here. Nothing in `injective.rs` reads these pairs.
They share nothing, so they never reach the certificate.

**Measured after the fix**, through the same door on
`embedchart/lens-exits-measure`. The tree is the branch plus the door
(`eb9db7e29e`). `verbs_germarms2::every_pose_of_the_family…` reads
360 E and 0 refused (it read 358 E and 2 `SecondOrder`), asked through
a marked copy of the test that names each pose. Every other count
matches the table above to the ask: rod 55 E, 6 `Budget`, 4 `Crosses`;
oblique 52 E, 4 `Departure`; seam 48 E, 8 `Departure`; arc 29 E, 1
`Departure`; slanted 88 E, 5 `Budget`, 1 `Crosses`; seams off the pinch
18 E. In all, 26 refusals and 5 `Crosses` became 24 and 5. The two that
moved are `B∖A` of the pose `h = 2`, 45°, re-posed, its two solids.
They are now pinned by
`verbs_germarms2::a_lens_cell_whose_plane_side_is_undecided_is_split_not_refused`,
a slow-set row.

Mutants, run on that row:

- The pencil never splits for an undecided side: red (`B∖A`,
  `SolidKey(1v1)`: `SecondOrder` at `17v1`).
- `plane_side` reports an undecided rate as `Shape`: red, the same
  refusal.
- The `wide` guard is dropped, so a cell inside the ball splits too:
  green. The guard bounds the walk's cost. Dropping it can move a
  refusal (a `SecondOrder` at once becomes a split to the floor,
  `Budget`), but it can never make a false `Embedded`, since `Smaller`
  certifies nothing. No row reaches an undecided side on a cell inside
  the ball.

After review (PR 9552), a topo row pins the fix too:
`clearance::lens_pencil_rows::a_plane_side_undecided_over_a_wide_cell_splits_the_lens`.
It reads `node_lens` at `θ = 0.5`, re-posed by the family's rigid
motion, over cells reaching 1.5 of the radius, one-sided off the node.
Arc 0's side there is `Undecided`, the pair splits `SecondOrder`, and
over cells half as wide the side is read. Its mutants: never splitting
is red, reporting Undecided as Shape is red, and dropping `wide` is
green.

After the second review, one rule (`narrows`) now decides whether an
order the cell leaves unread may be read in a smaller cell. Its arcs
must be unread only for reasons of the cell (a `Local` one-arc
presentation, an `Undecided` side), none may be unread for a reason no
smaller cell changes (`Fixed`: a `Shape`, any other unpresented arc),
and the cell must reach past the ball. A `Local` presentation used to
return `Smaller` at once, and now it is noted like an undecided side
and the answer waits for the loop's end. That makes one rule out of
three spellings. The row is
`injective::narrows_rows::an_order_narrows_only_past_the_ball_and_only_without_a_fixed_arc`:
dropping the `Fixed` stop is red, and dropping the reach guard is red.
Whether the second order can part a pair the first leaves undecided is
claimed by no text. The mutant that answers an undecided order at once
changed no outcome over 480 `node_lens` cells (`θ` of 0.5, π/4, 1 and
π/2; as built, and re-posed at 0.5; cells 0.3 to 1.8 r in all 16
quadrant pairs), so no pose pins it. As built, the same cells read the side. In the turned frame the
enclosure widens, and that is why only the re-posed germarms2 pose
refused. The witness shape is also asked in the program's five poses
at both scalars (`a_lens_cell_wide_past_its_ball`).

The pencil's residual check has the same shape and is not fixed: no
row reaches it. It is filed as
`the-pencils-residual-left-undecided-over-a-wide-cell-refuses-at-once`.

Left open, by cause: **A** (12) has this next step. Take one refusing
pair: seam test, `6v3` × `7v3` at depth 80, wall cell
`u ∈ [2π − 3e-6, 2π]`, `v ≈ 2.00024`. Ask it the separators of
`first_order` (`crates/topo/src/injective.rs:19427`), each with its sign
on each face, up to the last `Split` (`:19810`). That decides which of
two questions it is:
- **A reading question, EMBEDCHART's.** A separator that should part
  two faces about 19 bands apart misreads, for example because the cell
  holds the far rod's seam at `u = 2π`. The fix is in that separator.
- **A routing question.** The pair is beside a lens node without
  holding it, so it should be read by the pencil about the faces' shared
  node rather than by the first-order separators alone. Today the
  pencil is reached only through `near.vertices` (`lens`, `:20407`). A
  routed pair's near set is built in EMBEDWALK's `clearance.rs`
  (`Near::of` at `:2823`, the shared-edge route at `:2827`). Giving the
  pencil a node the cells do not hold is a new reading, so a design
  question for Ev before any code.

The section below traces cause A: it is neither question. **B** (1) is the vertex-alone row's first bullet. **D and E**
(16) are a self-touch read by a door that ignores records. They are
not this program's reading.

## Cause A traced 2026-12-18 (`embedchart/lens-cause-a`)

Main `b80710906e`, the seam and oblique seam tests through the census
door of `a9195069a8`, dev opt-level 1, `f64`. Probes on
`embedchart/lens-cause-a-measure` (never merges) print, for each
refusing pair, its near set, each face's presentation, and every
separator of `first_order` with its sign on each face. The tally
matches the table above: 8 and 4 `Departure` at a vertex.

**All 12 refuse in one way.** In each:
- Both cells are routed (`Near::of` is empty), so the near set is the
  faces' two shared crease arcs.
- Both faces are presented with no zero (`Zero::None`). Neither cell
  holds either arc.
- Separator 1 reads each face's carrier over the other face's cell by
  value. That value is the gap between the faces, and it reads 1.5e-9 to
  1.16e-8 (absolute value). That is inside the band's escalation zone
  `[1e-9, 1e-8]` (zero, escalate) or across its top. So no side is
  decided.
- The planes of the two arcs each sign both faces to the same side.
  This is right: the cells lie inside the lens, between the arcs'
  planes, 3e-5 off one and 3e-4 off the other.
- The graphs and the tie read nothing, and the cusp, the notch and the
  seam do not apply. The pair splits (`presented-unparted`).

| test | pair | depth | gap read by separator 1 | off the near arc's plane |
|---|---|---|---|---|
| seam | `6v3` × `7v3` (×2), `6v3` × `9v3` (×2), `3v1` × `10v9` (×2), `3v1` × `8v13` (×2) | 80 | 0.77e-8 to 1.16e-8 | 2.8e-5 to 4.4e-5 |
| oblique seam | `5v7` × `10v3` (×2), `3v1` × `8v5` (×2) | 79, 80 | 0.15e-8 to 1.12e-8 | 2.3e-5 to 6.0e-5 |

**The witness pair**: seam test, `6v3` × `7v3`, depth 80. `6v3` is A's
wall (`x² + y² = 1`, `u_ref` turned `δ = 2e-4` about `z`). Its cell is
`u ∈ [2π − 3e-6, 2π]`, `v ∈ [2.000244, 2.000248]`, about
`(1, 2.0e-4, 2.44e-4)`. `7v3` is B's wall (`x² + z² = 1`), and its cell
is beside it. The node `26v1` is at `(1, 0, 0)`. The lens's arcs lie on
`y = ±z`. A's seam meets the arc `y = z` at `9v1`, `(1, 2e-4, 2e-4)`.
There the shared arc runs on from `23v1` (`u < 2π`) to `33v1`, which on
`6v3`'s chart is at `u = 0⁺`. So the cell lies beside `33v1` in space,
3.3e-5 off it, but across `6v3`'s seam in the chart. It is 4e-5 off
`9v1` and 3e-4 off the node.
- Separator 1 (`6v3`'s carrier over `7v3`'s cell) reads
  `[−1.063e-8, −0.912e-8]`.
- Separator 1 (`7v3`'s carrier over `6v3`'s cell) reads
  `[0.980e-8, 1.134e-8]`.
- The arc planes read both faces at `[−3.6e-5, −2.9e-5]` and at
  `[3.12e-4, 3.17e-4]`.

**How the walk gets there.** These are the ancestors of the witness
pair (`TMP_TRACE` on `6v3` × `7v3`).
- At depths 0 to 53, every ancestor holds the node and `9v1`. The pencil
  reads it `crowded` and answers `Smaller`.
- At depth 54 the halving at `v = 2.000244` leaves `6v3`'s cell holding
  neither the node nor `9v1`. `7v3`'s cell keeps the node (presented
  `Structural` at `26v1`). The two cells hold no shared feature in
  common, so the pair is routed from there on.
- Each later halving keeps a child about 3e-5 off the arc. That child is
  never wide enough to hold the arc, and never far enough for the gap to
  clear the band.

**Why no separator parts it.** No separator misreads. Off the node the
faces open at a sine of about `κ·s ≈ 3e-4`, so they stay within `K·ε`
(1e-8) of each other out to about `K·ε / 3e-4 ≈ 3.3e-5` beside the arc.
A floor cell is 3e-6 wide, and no cell narrower than that strip both
holds the arc and lies inside the strip. A cell beside the arc that
does not hold it is read by value alone, so the gap sits in the
escalation band at every depth. A cell holding the arc would be read
by its rate instead, through separator 1's `Zero::Curve`. That rate is
about 3e-4, levered at the extent 1.47. This is about 4e4 times the
band's escalation threshold, so the pair is owed its certificate. The routed walk's second
reading, `injective::strip`, grows a piece to the shared edge only on a
plane face whose edge is a line (`strip_rect`). These are cylinders
and ellipse arcs, so it returns `None`.

**Outcome: stopped.** This is
`work/embedchart/a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip`
(then EMBED's, P2; moved and closed by PR 9676). These 12 are the first measured body for that row, which
had none. Its note on what a curved strip needs, "the copy nearest the
cell on a periodic axis", is this case: the arc the cell lies beside is
on the far copy of `6v3`'s seam. EMBED is active, so the evidence stays
here, for EMBED's orchestrator to pick up. It is not
a routing question about the node. The pair is 3e-4 off the node, past
the pencil's ball of 5.48e-5, and it is the arc, not the node, that
parts it. A fix is a new reading, the curved strip: where to grow a
curved piece (to the part of the arc beside the cell, not to the whole
arc, which reaches the node, where the pencil answers `Smaller`) and
across which copy of a periodic chart. So it is reported, not decided.
No code changed.

## Cause A read on the strip (`embedchart/curved-strip`, PR 9676, 2026-12-20)

On the user's ruling of 2026-12-18 EMBEDCHART took EMBED's curved-strip
row, and it is closed by PR 9676 (now
`work/embedchart/a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip.md`).
`injective::strip` presents both routed pieces toward each shared edge
that is not a line (`Piece::toward`), and `present_curved` grows each
cell to the part of the arc over its columns, on the copy nearest the
cell on the chart's cover. The witness pair then certifies by the arc's
rate.

Through the census door (`a9195069a8`'s, dev opt-level 1, `f64`),
main `51b3e7aa0e` before and with the branch after, ask by ask:

| test | before | after |
|---|---|---|
| `a_seam_builds_from_twice_root_band_off_a_node` | 48 E, 8 `Departure` (vertex) | 54 E, 2 `Departure` (vertex) |
| `an_oblique_seam_near_a_node_builds` | 52 E, 4 `Departure` (vertex) | 56 E |
| the other five | as the 2026-12-17 table | unchanged, ask for ask |

No `Crosses` and no `Budget` refusal moved. Of cause A's 12, 10 are
read there. The 2 left (`7v3 × 8v3` at `22v1`, `4v1 × 10v9` at `25v1`,
both `A ∖ B` turned or mirrored) hold on main `bd01af7b21` plus this branch:
with PR 9629's cylinder walk windows and the strip, the seam test reads
56 E and the oblique seam test 56 E, so cause A is read whole. They
were not traced. On that main the rod's 6 and the slanted bores' 5
`Budget(Depth)` asks (cause D) read `Crosses(Coincidence)`, like cause
E. On `51b3e7aa0e` the branch left them unchanged, and the strip does
not reach the distance walk, so the move is main's.
Left open here: B (1), D and E (16), as above.

## Closed (2026-12-24, tracker clean-up): merged into `a-vertex-alone-pair-both-read-on-through-the-vertex-refuses` and `the-bare-embedding-question-is-asked-without-the-bodys-point-ties`

Of the five causes traced above, A was closed by PR 9676's curved strip and C by PR 9552. B is the first of those two rows' shape, and D and E, a recorded self-touch read by a door that ignores records, are the second's. Each now carries its bodies.
