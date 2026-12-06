---
id: a-cell-with-a-reflex-vertex-strictly-inside-is-cut-at-the-vertexs-line
kind: issue
title: A cell with a reflex vertex strictly inside it refuses at every depth: the walk should cut it at the vertex's line, not bisect
status: closed
opened: 2026-12-04
priority: P1
cost: M
branch: embedchart/grid-on-line
closed: 2026-12-05
pr: 8309
---


## Finding

From the reflex design pair (2026-12-04; probe branches
`embedchart/design-reflex-A` @ `c29d468d98`, `embedchart/design-reflex-B`),
on main `ac5aa95`.

The core unit (`embedchart/reflex-present`) presents a cell whose
**side** holds a reflex vertex V of face F. It does not reach a cell with V
strictly **inside** it: F's part is an L shape, both of V's lines clip the
cell, and the cell refuses at every depth. Bisection almost never puts V
on a side; the existing witnesses work only because V's coordinates sit on
the walk's dyadic grid (π/4 inside a 0..π/2 window).

Witness: the coaxial seam body of
`germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`
rebuilt with its sweep at 0.7 (and 0.9) instead of π/4. Designer A: 2 of
3 bodies refuse (A∪B, B−A) on main and under the core; designer B: 3 of
9 asks refused, at L-shaped cells straddling u = 0.7. The core unit pins
this body as a refusal. Sequencing: dispatch after the core unit lands; it builds on the core's atom reading.

## Design (both designers agreed after three rounds)

The walk cuts such a cell at V's coordinate line, on one axis, instead of
bisecting. The presentation carries the cut as a typed coordinate on
`Outcome::Split` (beside the existing `refine` hint); `clearance`'s split
stays ignorant of why. Every child then goes through `first_order`
unchanged: one atom (the core's reading) and one ordinary corner cell
read in the vertex path. The only new claim is the walk's own: the
children cover the parent cell.

- The cut value is the mid of V's stored enclosure; V then lies within
  ulps of the children's side, which the touch takes, as in the core.
- Cut only where the presentation names V as the straddling reflex corner
  (V's enclosure inside the cell); every other cell keeps bisection.
- Fall back to bisection where the cut does not strictly split the cell
  (`lo < mid < hi`).
- A split acts on one cell pair (`split_by` builds two child `CellPair`s),
  so no other pair's cells, verdicts or receipts change.
- Measure the 0.7 and 0.9 bodies before landing.

Rejected: a two-piece presentation (`Presentation::Pair`) in
`injective.rs`. It is sound under two conditions (the partner
re-presented against the same shared set as its piece; cut sides named no
zero), but it adds a standing per-piece-pair claim to `first_order` that
every later separator change must keep.

`clearance.rs` is EMBEDWALK's: note the unit in `work/embedwalk/log.md`.

Not this row: `a-cell-in-the-quadrant-opposite-a-reflex-chart-corner-names-no-zero`
(its own small unit: a `Point` zero named by the touch at a corner no
clip makes; a one-axis cut neither serves nor multiplies it).

## Redesigned under the one-sided touch (grid-on-line design pair, 2026-12-05)

PR 8275 landed the open-side reading **one-sided**, so the design above
("the mid of V's enclosure … which the touch takes", a cut the
presentation asks for on `Outcome::Split`) no longer holds. The design
pair (probe branches `embedchart/design-gridline-A-probe` @ `a2edd14dc`,
`embedchart/design-gridline-B` @ `2f37a6100`) converged in two rounds
on one unit that also closes
`a-chart-line-a-rounding-of-the-grid-inside-a-cell-at-a-reflex-corner-is-never-its-side`.

**The premise.** The bar's −3.49e-16 is the periodic chart window's
slack, π·envelope/(R−r) (`PeriodicChartWindow::finish`). It is added
to a u-channel whose stored hull is already exactly [0, 2π]. So row 1's
cell is row 2's L shape, with V strictly inside it by the slack.

**The design (both: likely; no new concession, count stays seven):**
- **K, the corner cut (the walk's own).** When a chart cell holds one
  of its face's chart corners strictly inside it (past the touch on both
  axes), the walk cuts the cell on **one** axis at that corner's stored
  line, instead of halving it. A chart corner is a vertex where two
  coordinate-line edges on different axes meet. The cut is at the
  line's bound on the face's side, which at `f64` is the stored value.
  The walk reads corners off the face's boundary; there is no
  `Outcome::Split` hint. The child then holds V on its side: the PR 8275
  atom.
- **W, the whole-turn window.** A periodic channel whose window spans a
  whole turn gets no slack. Its window is one turn, starting in the
  middle of the widest gap between the face's stored lines on that
  channel, so no stored line sits at a window end. It drops nothing.
- The open-side reading (`on_cell_side`) is **unchanged**. Reading at a
  line's outward bound ("O") only matters for enclosures wider than the
  touch, so it belongs with
  `a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner`.

**Rejected, measured:**
- a cut the presentation asks for: it never fired, because metric
  halving runs first and the sliver then trips `no_width`;
- cutting at every stored line, or both of V's lines: this puts V at a
  cell corner, the opposite quadrant (π/4 seam 0/10 → 10/10);
- the window started on the hull's low end: vertex-on-face 2/20 → 10/20;
- a snapped bisection: subsumed by K, and changes nothing measured;
- (b) a two-sided touch concession;
- reading the extent as one copy under the sheet-overlap concession: it
  stretches that concession past the strip it states.

**Measured on B's probe (`f64`, refused/asked):**

| witness | main | W + K |
|---|---|---|
| bar, body rows | 10/20 | 2/20 (mirrored only) |
| bar, census door | 12/26 | 0/26 |
| box edge, census door | 24/78 | 8/78 (few-ulps-short row, untraced) |
| vertex on face, body rows | 2/20 | 0/20 |
| coaxial seam π/4 | 0/10 | 0/10 |
| seam swept 0.7 / 0.9 | 4/4 | 0/4 |

`Interval`: nothing moves (that is the Interval row's).

**Mutants (each must go red):**

| mutant | red on |
|---|---|
| K off | 0.7 / 0.9 seam |
| K on both axes, or on every line | π/4 seam |
| W keeps its slack | bar |
| W anchored at the hull's low end | vertex on face |
| cut at V's enclosure mid, or at the outward bound | bar at the turn-shifted copy of u = 0 |

`clearance.rs` is EMBEDWALK's; note the unit in `work/embedwalk/log.md`.

## The fix (`embedchart/grid-on-line`, 2026-12-05)

Built as redesigned, no new concession (the count stays seven).

- **K** (`clearance::cut_at`, reading `injective::corner_cut`): every
  split of two cells the injectivity question makes (`split_by` on
  metric axes) cuts a cell that holds one of its face's reflex chart
  corners strictly inside, on the axis halving would take, at that corner's
  line on that axis, at the line's bound on the face's side; the
  corner nearest the cell's middle where it holds several; halving
  where it holds none or the cut does not split the cell. A chart
  corner is a vertex at which exactly two of the face's half-edges
  meet, coordinate lines on different axes, a seam's two halves not
  counted (the bar's corner at `u = 0` is on the torus's seam: with
  seams counted it is never found, and the bar stays 10/20).
- **W** (`cover::PeriodicChartWindow::finish`, `cover::turn_window`): a
  channel whose widened span reaches a turn is the turn from the middle
  of the widest gap between the steps' stored lines (from `0` with
  none), its high end `TURN_CEILING` past rounded up and one ulp more;
  `clearance::within_turn` keeps such a window as the turn from its low
  end.
- Not kept from B's probe: self-pairs. Switched off, no witness moves,
  and no row could show the cut there doing anything (review B), so
  `split_self` halves.
- Not kept: convex corners. Counted, the coaxial seam's mirrored
  `A ∪ B` at `Interval` moves from `Uncertified` to `Budget` at depth
  40: `A`'s convex corner at `u = −π/4` is its hull's end, `4.2e-13`
  inside the slacked window, so the cut leaves a cell of pure slack
  beside the shared edge (`u (−0.7853981633978551,
  −0.7853981633974318)`) that the distance lane splits to the floor. A
  convex corner strictly inside a cell is its quadrant, which a
  rectangle presents; a reflex one is never at the hull's end. Reflex
  only moves no other witness.

Measured (dev opt-level 1, refused/asked): the bar's `f64` rows 10/20 →
2/20 (the mirrored `T ∪ P` on two tori and `T − P` on a plane and a
torus: `the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64`,
unmasked); the bar's census door 12/26 → 0/26; the box edge 24/78 →
8/78 (the residue is
`a-cell-a-few-ulps-short-of-a-shared-edges-line-reads-its-end-with-no-zero`,
on the turn-shifted copy); the vertex on the face 2/20 → 0/20; the
coaxial seam 0/10 unchanged; swept 0.7 and 0.9 4/4 → 0/4 as built and
0/20 in the five poses. At `Interval` the bar and the seam are
unchanged, and the vertex on the face goes 10/20 → 2/20: traced, its
refusals were this row's cause (the window started at `u = −4.04e-14`,
the cell's side `3.9e-14` short of the line `π/2`, enclosed `1.7e-15`
wide, within the touch), not the enclosure's width. The bar's `T ∪ P`
at `Interval` still refuses in every pose, but in the four unmirrored
poses on its two tori across their shared parallel (`4v1`, `5v3`
across `4v1`), the mirrored row's pair, once the plane's pair is cut:
wide cells (`u` width `0.196`), zeros `Side(YLo)` and `Side(YHi)`,
the meridian's plane `None`/`None`, the graph `None`/`Negative`.
