---
id: a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners
kind: issue
title: A body built over a document box at Sym<Interval> spends the pair budget at its plane corners: present_plane's frame coordinates are uncertified at an enclosure vertex, or both sides present and no separator certifies
status: closed
opened: 2026-12-10
priority: P1
branch: embed/docbox-pair-chart
closed: 2026-12-20
pr: 9639
---


## Finding

From EMBEDWALK's second residue trace of
`embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`
(2026-12-11), harness `embedwalk/umbrella-trace-2-probe` (MEASUREMENT
ONLY: the gate's ask logged and passed on main `7a8a776386`, each
refused pair traced, each departure split's presentation states named
with the `injective.rs` line of its `Unpresented::Local`). Hosted
`probe.yml` runs 48704418242 and 48707744177 (`editor-core`, slow set,
default ε).

Two `editor-core` tests build bodies at `Sym<Interval>` over a
document box, and their vertices are enclosures up to 0.09 m wide:
- `a_taken_slab_over_a_box_is_never_refused_as_a_flip::a_slab_under_a_taker_over_wider_boxes_is_never_refused_as_a_flip`:
  1 of 24 asks refuses `Budget(Pairs)`, on Plane `5v1` / Plane `6v1`,
  which share an edge (receipt 65,518 splits, 29,986 discharged, 430
  certified).
- `witness_premises_rows::a_flip_on_a_body_with_a_round_hole_is_refused_named`:
  8 of 20 asks refuse `Budget(Pairs)` and 2 refuse
  `Uncertified { Departure }` at an edge, all on Plane `1v1` /
  Plane `4v1` (for example 65,507 splits, 2,091 discharged).

**Where the splits go.** Nearly all are departure splits at plane
corners:
- On the slab, the four plane pairs at the shared corner (`4v1`/`5v1`,
  `3v1`/`4v1`, `3v1`/`6v1`, `5v1`/`6v1`) spend 12,882 to 14,919 splits
  each with a side `Local` at `present_plane`'s frame-coordinate check
  (the cell's coordinates `x` and `y` in the corner's frame are not
  certified: `present_plane`'s `is_certified` check on them).
- On the round hole, the plane pairs `1v1`/`3v3`, `2v1`/`3v3`,
  `1v1`/`4v1` and `2v1`/`4v1` spend 42,002, 23,447, 20,987 and 20,048
  splits with the first side presented as two pieces (`P2`, a side and
  a point). At the refused pair the other side is `Local` at the same
  frame-coordinate check.

**The cell pairs at the budget.** On the slab, at depth 31, the cells
are about 0.1 m across. The planes meet at 90°, and their carriers
sampled over the cells come within `1.9e-2`. The best of the five
support directions reads `0`. On the round hole, at depth 25, the cells
are 0.29 m and 0.21 m, and the samples come within `1.8e-2` at 90°.

## Reading

A corner whose vertex is an enclosure several centimetres wide gives
`present_plane` a frame whose coordinates for a smaller cell are no
better certified than for a larger one. Halving does not narrow the
vertex, so the arm stays `Local` at every depth and the pair spends the
budget.

## Not determined

- Whether these bodies are embedded over the whole box: the gate asks
  one question of the box's enclosures, and a vertex 0.09 m wide may
  admit members that cross.
- Whether the same shape refuses at `f64` for any member: these are
  asked only at `Sym<Interval>`.

## Re-measured (2026-12-20, EMBED measurement lane)

On `origin/main` `faae27bf1b` (near-run in), gate profile (dev,
opt-level 1). Main's finish does not ask the embedding question, so the
witness is read through `embedwalk/budget-remeasure-instrument`'s
log-and-pass gate ask, ported onto main. Where `CAD_GATE_LOG` is set,
`AtRestBody::validate` asks `clearance::embedded` of each solid of a
record-free body at depth 40 and 65,536 pairs, and logs the verdict. A
scratch split trace was added in `clearance.rs`. Neither is committed.

**(1) The witness**, default ε (1e-9):
- `a_taken_slab_over_a_box_is_never_refused_as_a_flip::a_slab_under_a_taker_over_wider_boxes_is_never_refused_as_a_flip`:
  1 of 24 asks refuses `Budget { Pairs 65536 }` on Plane `5v1` /
  Plane `6v1`, at `Sym<Interval>`, in 2.7 s. The other 23 (16 at f64,
  7 at `Sym<Interval>`) are `Embedded`. Unchanged from the filing.
- `witness_premises_rows::a_flip_on_a_body_with_a_round_hole_is_refused_named`:
  10 of 20 asks refuse `Budget { Pairs 65536 }`, all at
  `Sym<Interval>`, all Plane/Plane: `1v1`/`3v3` six times, `1v1`/`4v1`
  twice, `2v1`/`3v3` twice. The five f64 asks and five `Sym<Interval>`
  asks are `Embedded`. The filing's 8 `Budget` and 2
  `Uncertified{Departure}` became 10 `Budget`. Not traced.

**(2) What moved.** For the slab, nothing. For the round hole, the two
`Departure` refusals now run to the pair budget instead. Not bisected.

**(3) Cause (the slab's refusing ask).** Of its 65,533 splits, 16,997 to
14,653 each go to the four plane pairs at the shared corner (`3v1`/`4v1`,
`4v1`/`5v1`, `3v1`/`6v1`, `5v1`/`6v1`), a few dozen to the rest. Every one
is a certificate split on the departure arm at the pair's shared edge
(`routed=false`), none a distance split, at pair depth 27 to 31. At the
refusing pair `5v1`/`6v1`, the depth-31 cells lie along the whole shared
edge `8v1` (`5v1`'s `u ∈ [0.496, 0.5]`, `6v1`'s `u ∈ [−0.5, −0.492]`,
`v` from 0.05 to 0.35), 4e-3 to 8e-3 wide, not only at the corner
vertex. The filing put the arm `Local` at `present_plane`'s
frame-coordinate check (`injective.rs`), because the edge's vertices are
enclosures up to 0.09 m wide. That reading is consistent with cells
along an edge whose position is known only to the box's width. The
presentation state was not re-logged here. I stopped at the arm.

**(4) Class (d), a design question.** At a box scalar a body's shared
edges and vertices are enclosures over the document box, here
centimetres wide. The question certifies cells by reading which side of
a separator through what the faces share each piece lies on. No cell
narrower than the shared edge's own enclosure decides that side, so
splitting cannot finish. What the embedding question certifies for a
family whose shared cells are wider than the band, and whether the gate
asks it once over the box or per member, is not stated
(`[topology.tiers]`'s gate runs at `Sym`; `[scalars]` says a value over a
parameter box is read through its expression). Whether these bodies are
embedded at every member remains undetermined, as filed. The nearest
programme is BOXFINISH: its
`the-embedding-census-is-undecided-on-a-tilted-moving-cap` is the
census's side of the same family question.

## After BOXFINISH's read door (2026-12-20, EMBED measurement lane)

On `origin/main` `79b9c10515`, which includes PR 8459 (`38b58a5266`),
with the same log-and-pass gate ask and split trace. A log was added at
`present_plane`'s frame-coordinate check (`injective.rs`, the acute
corner on one shared edge: `if !(x.is_certified() && y.is_certified())`).
Gate profile. Nothing is committed.

- **The counts do not move.** The slab: 1 of 24 asks refuses `Budget { Pairs 65536 }`
  on Plane `5v1`/`6v1` (`Sym<Interval>`), with 65,868 certificate splits
  logged, as before. The round hole: 10 of 20 refuse `Budget { Pairs 65536 }`
  (`1v1`/`3v3` six times, `1v1`/`4v1` twice, `2v1`/`3v3` twice), the
  same as on `faae27bf1b`.
- **The frame-coordinate check is not the refusing reading.** On the slab
  no piece reaches it: the corners are right angles, and the check
  serves only the acute branch. On the round hole it is reached 8 times
  and certifies all 8. So the arm that stays undecided along the shared
  edges is elsewhere in the departure, and the filing's attribution to
  that check does not hold on main. Which reading it is was not traced.

**The refusing reading (2026-12-20, main `583a141e76`).** I traced one
depth-31 cell pair of the slab's refusing `5v1`/`6v1`: `5v1`
`u ∈ [0.496, 0.5]`, `v ∈ [0.05, 0.055]` and `6v1` `u ∈ [−0.5, −0.492]`,
the same `v`. The scratch log covered `first_order`'s presentation
states and every `Unpresented::Local` return in `present_plane`.
Both faces are unpresented, `Err(Local(None))`, so the departure splits
before any separator is read. The `extent` lever is `[1, 1]`, so it is not
involved.
- **`6v1`: `present_plane`'s `along`** (one line edge, the strip's
  middle). The reading is the cell's reach inside the edge's two ends,
  `inside = min(x·len, (1 − x)·len)`, which must be decided positive
  past the band at `SELF_INTERSECTION_SPAN`. Its enclosure is
  `[−0.15, 1.003]`, with `x ∈ [0.164, 1.125]` and `len ∈ [0.8, 1.2]`.
  The edge's two end points in the chart are box enclosures,
  `(−0.5, [0.35, 0.65])` and `(−0.5, [−0.55, −0.45])`. So the width comes
  from the ends, not from the cell, and no halving narrows it.
- **`5v1`: the corner's `short_of_the_far_end`** (the cell is read at a
  two-line corner whose origin `o = (0.5, [0.35, 0.65])` is the same
  enclosed vertex). The reading is `l − along` past the band at
  `SELF_INTERSECTION_SPAN`, which encloses `[−0.10, 1.003]`
  (`l ∈ [0.8, 1.2]`, `along ∈ [0.197, 0.9]`).

So the first reading that cannot decide is the planar presentation's
span along the shared edge, measured from the edge's own ends. Over this
box those ends are 0.1 to 0.3 wide in the chart. The departure's sines
are never reached. This is the (d) question above in concrete form: a
cell narrower than the shared edge's end enclosures cannot be placed
inside the edge.

## Lost correlation on the slab, real spread on the round hole (2026-12-20)

Measured on `embed/document-box-measure` (`docbox-measure/REPORT.md`),
main `3c66131e17`, gate profile, default ε.

- **The slab.** The leaf has one parameter, `δ ∈ [−0.1, 0.1]`, depth
  `1 + δ`, and each wall's plane has its origin at mid-depth. The
  shared edge's top end reads chart `v ∈ [0.35, 0.65]` on the value
  channel, `[0.45, 0.55]` through its expression, `0.45 … 0.55` at five
  members: `d − d/2`, the vertex and the plane's origin each lifted
  with the depth on them and subtracted at `present_plane`'s chart
  (`injective.rs`, `let d = p - origin;`). The refusing ask's 234
  distinct `along` refusals and 278 corner `short_of_the_far_end`
  refusals decide at every member (least margins `0.325` m and `0.5` m),
  and with the ends read through the expression. Lifting each value
  through the door's bracket (a scratch switch on the clearance
  engine's lift) moves nothing: the width re-forms at the subtraction.
- **The round hole** is not the same reading and is its own row now:
  `a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners`.

## The slab's half, built (2026-12-20)

`embed/docbox-pair-chart`: each plane line edge's chart ends, and each
plane face's vertices' chart coordinates, are computed in the body's
scalar, `(p − origin)·u_ref` and `·v_ref`, and read through the read
door (`CertifiedEnclosure::door_bracket`, `sym::read::bracket`) where
they move; `present_plane`, `straight`, `chart_line`, `strip_rect` and
`wall_paths` meet the lifted carrier's chart image with that reading.
At a scalar with no door the reading is today's. The slab's 24 asks are
all `Embedded`; the round hole is still 10 of 20 (its row).

## Correction to "the slab's half, built" (2026-12-20)

That section says each plane face's vertices' chart coordinates are
read at the pair. They were not: `Boundary::pair_vertices` was never
written (both reviewers of PR 9639), and the slab certifies without
it. The field and its reader are removed in the fix pass. The
convex-face arm reads its vertices through the one chart map
(`injective::plane_point`), with no pair reading. Only the line edges'
ends are read at the pair (`Rim::pair_chart`).

## Closed (2026-12-20, EMBED orchestrator)

PR 9639 lands the slab's half. A plane line edge's chart ends are
computed in the body's scalar and read through the read door
(`CertifiedEnclosure::door_bracket`, which declines across a moved
bracket and which every scalar now declares), and `injective::plane_point`
is the one chart-map spelling, meeting the lifted image with that reading
through `Real::meet_readings`. All 24 of editor-core's slab asks are
`Embedded`; at f64 and `Interval` no pair reading is taken.

What still refuses on the pair budget: the round hole's moving V notch,
and the notch and slot plates the review built, whose corner moves across
the box by more than the band. That is the moving-corner unit,
`a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners`.
The residue the review raised is filed:
`present-planes-along-span-reads-a-moving-end-twice` (P2),
`chord-on-place-and-the-harmonic-plane-map-chart-plane-points-off-the-one-spelling`
(P3) and READREACH's
`door-bracket-and-bracket-read-are-two-reads-of-one-boxed-value` (P2).

## The corner off its own edge, read in three parts (embed/moving-corner-order-zero, 2026-12-20)

Built from the means three designers agreed: the order-zero read of
`a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners`
(on `embed/round-hole-notch-measure`), in its line-plane case (S1).

- A plane built through one line edge is one value with that edge
  (`injective::anchored::Anchored`, `Anchor::Through`). Only the
  constructor that forms its normal square to the edge and its point on
  the edge's line mints it.
- A plane face's corner presentation (`present_plane`'s two-line corner
  and quadrant) carries the edge whose chart end is its origin, and
  whether tier 3's check 5 read that edge on the face's plane. That is a
  new fact, `Tier3Facts::on_plane`.
- `sign_on`'s `Zero::Point` arm reads such a corner in parts
  (`injective::corner_on_its_anchor`) where the two edges are one. The
  along-part is not read. The edge's offset off its face is check 5's.
  The frame's departure from orthonormal, `A·(I − G⁻¹)·o`, is decided
  within ε. Elsewhere the corner is read by its value, as before.
- `docs/DESIGN.md`'s order-zero "Today's means" is reworded to say so.

**Asks 11 and 17 on main (`27fb180960`) do not certify with it.** Gate
profile, the measurement lane's gate-ask harness (`instrument3/4.patch`)
ported onto this branch, with the read on and off. The harness is not
committed, so nothing here re-takes these numbers:

| leaf | read off | read on |
|---|---|---|
| ask 11, `h ∈ [−0.03125, −0.0078]` | `Budget` on `1v1`/`3v3`, 8.0 s and 8.4 s, 2,904 and 3,339 discharged | `Budget` on `1v1`/`3v3`, 8.4 s and 8.5 s, 2,058 and 2,493 |
| ask 17, `h ∈ [−0.0078, −0.0020]` | `Budget` on `2v1`/`3v3`, 24.5 s and 22.3 s | `Budget` on `2v1`/`3v3`, 23.2 s and 24.7 s |

The f64 asks are `Embedded` with the read on and off, with identical
receipts. Main lacks the pair chart (`embed/docbox-pair-chart`) and the
placement mend that the measurement branch had merged; there these
asks refused on `1v1`/`4v1`.

**Where the read is asked, in ask 11's leaf** (counts per refusing
`Sym` ask):
- about 183k of the corner reads under separators not built through one
  line (the vertex-alone plane, the graph);
- about 51k under a line plane, with the corner read off the corner's
  other edge;
- about 37k read zero in parts;
- about 19k refused on the frame's departure. Only the refusing reading
  was counted, not why the frame's enclosure reads off orthonormal.

**The `where_it_meets` blow-up** found on the way is filed:
`shown-to-cross-halves-a-path-without-end-where-a-familys-value-never-narrows`.

## Asks 11 and 17 certify with part 2 (2026-12-21)

The line-plane read above (S1) alone does not certify asks 11 and 17. The moving corner's part 2 (`embed/moving-corner-anchored`, PR 9706) adds the vertex-alone plane's anchor and the composed read of a corner spelled from the shared edge's end under the vertex's plane; with them both asks read `Embedded` at `Sym<Interval>` in 0.16 s. The measurement, what was not measured, where its harness lives and what re-takes it are on the open round-hole row, `a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners`.
