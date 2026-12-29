---
id: a-thin-curved-sliver-holding-both-shared-edges-is-halved-along-its-length-until-its-cells-are-as-short-as-it-is-wide
kind: issue
title: A thin curved sliver whose two faces share both its long edges is halved along its length until its cells are as short as it is wide, then across a departure that vanishes at its middle, and spends the pair budget
status: closed
opened: 2026-12-16
closed: 2026-12-24
priority: P2
cost: M
design: true
branch: embedgate/sliver-between-shared-edges
refs: [curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented, a-strip-sharing-both-long-sides-with-one-partner-is-read-by-no-presentation, a-straddling-rate-names-the-axis-to-halve-under-a-bound-the-walk-keeps, a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip]
---


## Finding

This is class 1 of
`curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`,
traced by EMBEDWALK's lane `curved-traces` on 2026-12-16 (MEASUREMENT
ONLY).

The instrument is main `3bd6ef169f` with the gate-log hook: the four
commits of `embedwalk/budget-remeasure-instrument`, plus PR 9474's
`Crossing` fix and split tally. On top of that it logs:
- what `injective::first_order` read: both presentations, the near
  edges and vertices, each carrier arm's sign and sine per piece, and
  the exit;
- the axis `split_by` halved;
- two sampled pairs per face pair, tag and depth, with their chart
  rectangles.

The witnesses ran alone on hosted `probe.yml` (`sweep`, slow set,
default ε):
- run 49920484658: `review_curved`, pose `r=0.05 c=-0.05 θ=0.001`, both
  boss lengths;
- run 49920616524: the torus cap at `δ = 5e-7`.

The probe branches are deleted.

**The body.** `review_curved`'s refusing solid is a four-face lens. Its
two long faces are:
- the disc's wall, Cylinder `2v1` (`r = 0.05`), over `u ∈ [−2e-3, 0]`
  and 0.3 m of `v`;
- the boss's face, Plane `3v3`, `1e-4` wide and 0.3 m long.

They share both long edges: the two rulings where the boss's plane cuts
the wall, `1e-4` apart. Two end faces `1e-4 × 1e-7` close the lens.

The wall leaves the plane at `θ = 1e-3` at each edge. The lens is
`r(1 − cos θ) = 2.5e-8` thick at its middle (the departure's extent
reads `2.5e-8` at the root). That is 2.5 Kε, so the body is valid and
past the band.

All 8 refusing asks are this solid. Each is `Budget(Pairs)` at 65,527
splits, and every split is on `2v1/3v3` or its mirror `10v5/11v1`.

**Phase 1: about 41,000 splits halve the length, never the width.**
While both cells' balls hold both shared edges (`ne=2`), neither face is
presented:
- The wall's cell is `Unpresented::Local(Some(U))`: `zero_of`'s two
  opposite zero sides, naming `u`.
- The plane's cell is `Local(None)`: the strip-middle return with both
  lines shared.

Both sides need a smaller cell, so `Refine::of` gives `None` and drops
the wall's named axis. PR 8901 built it that way: "where both faces are
unread no axis is carried". `split_axis`'s metric rule then halves the
longer side in metres, which is `v`.

Every sampled `ne=2` pair, from depth 0 to 24, is the full width on
both sides (`a.du = 2e-3`, `b.du = 1e-4`) and `0.3 / 2^k` long. A cell's
`Local` is read off the ball about its box (`cell_region::Ball::holding`),
whose reach is the box's half-diagonal. So whatever its width, a cell
holds both edges, and stays `ne=2`, until it is about as short as the
lens is wide. That is `7.3e-5` long at depth 24: 4,096 cells along
0.3 m on each face.

The tally splits this phase as follows:
- the wall halved along `v`: 16,332;
- the plane halved along `v`: 12,238;
- the plane halved along `u`: 12,284, every sampled one at depth 24,
  once `v` was no longer the longer side.

**Phase 2: about 24,600 splits read a departure whose sine reaches
zero.** Once a pair holds one edge (`ne=1`), both pieces are presented
as `Of(Zero::Side)`. Each carrier arm fails:
- **The plane's carrier against the wall.** It reads the wall's piece
  `u ∈ [−2e-3, −1e-3]` at the sine `[3.9e-17, 1.0e-3]`, so `parts` is
  false. At the lens's middle, `u = −1e-3`, the wall runs parallel to
  the chord, and the first `u` halving lands exactly there.
- **The wall's carrier against the plane.** It reads no sign
  (`nosign`) on the plane's half-strip, for the same reason along the
  chord.

Nothing else parts the pair: not `pieces_parted`, the vertex arms,
`notch_apart` or `seam_parted`. So it takes `first_order`'s final split
with `refine = None`.

A second `u` halving would part it: `[−2e-3, −1.5e-3]` reads the sine
`[5e-4, 1e-3]`. But each of the 4,096 cells along the length needs that
halving, and the budget runs out at pair depth 26.

**The torus cap.** This is phase 2 alone. Run 49920616524 timed out
at its 3,000 s cap in the `δ = 5e-7` pose, after 36 asks: 11
`Embedded` and 25 `Budget(Pairs)`.

The three-face asks are the cap above the plane: the torus faces `3v1`
and `4v1`, which meet at the tube's top circle `v = π/2`, and the plane
disc `8v3`. Each torus face shares one circle with the disc. Each of
these asks refuses `Budget(Pairs)` at 65,530 splits, about 211 s, on
`3v1/8v3` or `7v3/10v1`.

Every split is at the departure arm with one edge near (`ne=1`). The
torus piece is `Of(Side)`, and the disc's piece is `Of(Curve)` along
its circle. The disc's carrier reads the torus piece's sine as
`[6e-17, 1.41e-3]`, so `parts` is false. The torus's carrier reads no
sign on the disc's piece. The exit is the final split with
`refine = None`.

The torus cell is always the face's full width,
`v ∈ [1.569382, π/2]` (`1.41e-3` rad, `7e-4` m), and its top is the
circle where the tube runs parallel to the plane. The walk halves it
along the major circle instead, by metres: at pair depth 30–32 the
cells are `3e-3` rad by the full width, `2.7e-3`–`4.8e-3` m across.
The circle is about 12.6 m round, so cells as short as the strip is
wide would number about 18,000 per face.

The four two-face asks (`2v1/7v3` and `7v3/10v1`, about 202 s each)
are the cap as one torus face that shares both circles with the disc.
They read the same: both near (`ne=2`), still presented
(`Of(Side)` against `Of(Curve)`), and no sign or rate under either
carrier. Their three largest tags hold 52,370 of the splits, halving along the circle and across.

The 9-face asks of the same pose (`2v3/4v3`, `8v1/10v3`, `8v1/11v5`,
`4v1/12v1`) were not traced here. PR 9474 routed their share-nothing
pairs to
`a-slabs-two-caps-k-eps-apart-sharing-nothing-spend-the-pair-budget-in-the-distance-walk`.

## Phase 1 is gone; phase 2 stays

Candidate 3's first rule is built, by EMBEDGATE (PR 10333): where a smaller
cell would help both faces, the walk halves one whose reading names an axis,
on that axis (`Refine::of`). A slice `100 ε` thick and a metre long, cut off
a rod, is then embedded in 5 splits, where it spent the budget (`sweep`'s
`a_sliver_is_halved_across_before_its_length`).

It does more than this row guessed. One cut across the wall leaves each half
with one zero side, which is presented; the plane's cell, which names
nothing, is then the only one that fails, and is halved on its own. That
both edges stay near by the ball does not matter: the zeros are read off the
sides of the cell's rectangle.

Neither a width nor a count of shared edges stands in for the named axis.
Asked by the cell's width or its face's, a cut across refuses
four valid circle elbows, whose wall is a strip as much as this one but has
its shared edges on one side. Asked by a count of the shared edges near, it
refuses the tilted elbow once a rim is cut in two.

**Still open**: phase 2, the departure that vanishes at the lens's
middle beside one edge, and with it the torus cap above. The witnesses of
this row have not been run again.

**A strip whose sides are no chart lines names no axis**, and is halved by
metres as before: a sliver ten times as wide at one end takes about 730
splits, where a cut across first took 279.

One more body is stuck in phase 2, with a cut across first or without: a sliver ten times as
wide at one end, cut off a rod of radius 0.5 and length `3,000 √ε`, `100 ε`
deep at one end and `10,000 ε` at the other. At ε `1e-9` its flat against
its wall spends 6,000 pairs in 70 s, its cells cut to a few hundredths of
the sliver's width near its narrow end and still not read; at `1e-6` it is
embedded in 280 splits. At the gate's budget of 65,536 pairs the
test's memory grew past 15 GB in 12 minutes, before the budget was spent.

## What would decide it

Each candidate is a reading or a split rule, so the row carries
`design: true`. None is chosen here.

1. **A lens reading, the sliver whole.** This has two steps:
   - Present a face whose zero is two opposite sides. EMBEDCORNER's
     `a-strip-sharing-both-long-sides-with-one-partner-is-read-by-no-presentation`
     asks this for the plane.
   - Sign the other face's carrier across those sides at second order.
     `ψ∘Φ` vanishes on both sides, and where its second derivative
     across them has one sign over the rectangle, `ψ∘Φ` has the
     opposite sign strictly between.

   Here both faces read that way: the wall is concave against the
   chord, and the chord convex against the wall. The pair would
   certify near the root.

   The open part is the bar. The departure (`parts`) bands the opening
   at the run. A lens wants its own bar: the sagitta against Kε, or the
   opening levered at the run. That bar is the design question. The
   tangent case, a plane lying on a cylinder's tangent plane as that
   row names, must still refuse under it.
2. **A tighter `Local`.** Read a cell's local boundary off its box, or
   off its chart rectangle's distance to each edge, rather than off the
   circumscribed ball. A cut across the width then sheds the far edge
   at full length.

   This changes what every presentation is asked to hold. It is sound
   wherever the tighter set still holds the cell's image, but it
   changes the protocol's input everywhere.
3. **Axes only: cost, no new reading.** Three rules together:
   - carry the named axis where both sides fail (`Refine::of`'s
     `(Some, Some)` case): **built**, above;
   - have the plane's both-shared return name the axis between its
     lines;
   - name the axis across a zero side whose sine straddles zero. That
     is EMBEDCONE's P3 row
     `a-straddling-rate-names-the-axis-to-halve-under-a-bound-the-walk-keeps`,
     whose unbounded form starved other rows (its table).

   The first ends phase 1. The other two are not measured.

## Not traced

- `review_curved` at `1e-12`, poses `θ=1e-4` and `r=0.5 c=-0.5 θ=1e-4`.
- `review_curved` at `1e-6`, pose `r=0.5 c=0.5 θ=-1e-4` (and `-1e-3`).
  Its cells reach `3e-6`, three bands, so that pose is the band's
  question (PR 9474's section).
- Whether candidate 3's other two rules move any verdict.

## Closed (2026-12-24, EMBEDGATE, `embedgate/sliver-between-shared-edges`)

Candidate 1's second step is built, `injective`'s `bows_off`: each face is read
across its whole width between the two edges it shares, and `ψ`, zero on both,
is signed between them by one strict sign of its second derivative. Nothing is
presented for it, so the first step is not needed. The bar is DESIGN's
principle as `crates/topo/README.md` has it ("A side is read at the order of
contact"): a coefficient of one sign times a factor for each order. No length
is asked. A plane tangent to the cylinder along a shared ruling has no reading
there, since the wall leaves to the side it bends to, and a sliver wholly within
the band is still refused, by the ask that one face get clear of the other.

Measured with the reading and without it, `f64`, 65,536 pairs:

| body | without | with |
|---|---|---|
| `review_curved`'s lens, `r=0.05 c=-0.05 θ=1e-3`, both boss lengths | `Budget(Pairs)`, 65,527 splits | embedded, 2 splits |
| the torus cap against its plane, `δ` 5e-7 | `Budget(Pairs)`, 65,530 (this row's runs) | 0 splits |

All 24 poses of `review_curved`, four operations each, gain no refusal from it
at the default ε, and at 1e-12 none is refused.

The cap was asked pair by pair, as one torus face against the disc and in a
second pose of the bar; the seamed cap, two torus faces each sharing one
circle, was not asked again. Its top circle is an unshared edge clear of the
plane on the bend's side, which the reading takes.

Left to other rows: four unions of `review_curved` at ε 1e-6, two of them named
above as not traced, still spend the budget
(`embedgate/four-review-curved-unions-spend-the-pair-budget-at-1e-6`); and the length is still halved where a flat end cap meets the
cut (`embedgate/a-slivers-flat-end-cap-and-its-cut-share-a-chord-and-split-thousands-of-times-to-part`).
