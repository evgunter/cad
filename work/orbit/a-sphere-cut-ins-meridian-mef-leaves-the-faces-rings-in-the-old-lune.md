---
id: a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune
kind: issue
title: A one-band sphere's cut-in mef re-homes none of the face's rings, so a ring lying in the new lune stays on the old one
status: closed
opened: 2026-12-15
closed: 2026-12-26
priority: P0
cost: M
design: true
---


Found by LATHE's lane on `the-tours-die-with-a-pip-run-into-its-neighbour-refuses-its-fold-at-member-five-since-7414`
(LATHE's P1, pinned red at every ε since PR 7414), 2026-12-15, on main `f019fbdf14`.

## Main gave wrong bodies

Found by the review of the cure (PR 11398), 2026-12-26, and the reason this is a
P0. A ball with two square holes, one inside a flat's circle and one elsewhere,
less the flat, with the seam at 60 or 180 degrees: main fills the second hole in,
answers a volume of 4.177787 for 4.171434, and both validators pass it
(`drop_in+out` of `review-probes/ball-wedge-11306/gen12.py`, on the branch
`doors/lists-keep-their-entries-review`). 12 results of that review's random
scenes were wrong so on main, and none is with the cure.

## What

`topo::boolean::ops::apply_cut_ins` (`crates/topo/src/boolean/ops.rs`)
cuts a one-band ball along a half-meridian from pole to pole with
`body.mef(...)`; with the seam, that splits the face into two lunes.
The mef re-homes none of the face's rings, so a ring lying in the new
lune stays on the old face. Before PR 7414 the ball had two bands and
the ring sat in the band the cut did not touch.

In the tour's die (pip moved to 0.58, folding member 5): the moved
pip ball (centre (-0.22, -1.08, -0.08), chart axis -y, seam at azimuth
0) already holds the z=-0.15 hole ring from its 0.14 neighbour (one
vertex at azimuth 270°). `reenter_cut_in` for the 0.08 neighbour cuts
at azimuth 90°: the ring stays on the 0–90° lune (7v1) although it lies
in the 90–360° lune (4v3), checked by dumping both faces after the mef.
The next chord dividing 7v1 asks `ChordJoiner::rehome_rings` →
`path_ring_side` to place it, every reference lies on the great circle
x=-0.22, and the reading is `Undecided` → `RingHomingAmbiguous` (the
"no reading settles" clause; the "every vertex on the boundary" clause
is false here).

## Measured (prototypes, discarded)

- Re-homing the ring into `created.face` right after the cut-in mef (a
  pose-specific hack) turns the whole die row green at the default ε:
  both unions, the vertex count, the volume closed form, the fillets'
  doors. Unverified at 1e-6 and 1e-12.
- A sphere detour in `ring_path.rs` alone (SECT's
  `a-path-reading-offers-no-detour-on-a-sphere-…`) decides the
  re-homing `Out`, but the fold then refuses `SectionLoopMixed`
  because 7v1 still carries the misplaced ring. Not sufficient.

## Owed (the design question)

After the mef, move each ring of the face into the piece that holds it
(`ring_move_minting`, as `slit::close_cuts` does before its kef). Which
reading decides the piece is the fork: `path_ring_side` cannot (with
the seam shared, only the poles are outside references). A pole-to-pole
cut on a one-band face could read the ring vertex's chart azimuth
against the cut's; a cut between non-pole hits needs a general reading.
The ring never meets the open cut (the hit scan refuses a hit between
s₁ and s₂). Row: the die row green with the move, red under a no-op
mutant. Related: `a-chart-cut-kef-onto-a-ringed-piece-has-no-row` (the
kef side; this die is a body that reaches a ringed piece).

## What `path_ring_side` offers since the slot's cure (BORDERS)

It reads the new face's own boundary now and asks for no point outside it, so
the shared seam no longer leaves it without a reading: asked of the new lune
after the mef, it can place each ring. Not tried on the die; the move itself is
still owed here.

## Read 2026-12-26 (nothing run)

The gap stands: in `apply_cut_ins` (`boolean/ops.rs`) the `body.mef(..)` is
followed only by the bookkeeping (`pieces`, `divisions`, `edges`), and no
ring is read or moved.
The placing the row asks for exists as a ladder: `ChordJoiner::rehome_rings`
(`crates/topo/src/chord_join.rs`) reads each ring by `path_ring_side`, which
now climbs from paths to `newf`'s edges (`side_by_paths`: plain, then steered
detours) to the pieces' width (`LoopLegs::side`), and then places an
undecided pierce ring by its point (`strut_in_run`).
What the cut-in would have to answer itself: `path_ring_side` can return
`RingSide::Tied`, and its doc names a ball cut from pole to pole along its
seam as the case where two thin pieces tie. `rehome_rings` leaves such a ring
pending until a later division; `apply_cut_ins` has no joiner and no pending
list. `path_ring_side` is private to `chord_join`, so a call from the cut-in
needs a door there. Not read: which answer the die's ring gets.

## Done

Each ring goes to its piece right after the cut's `mef`, through
`ChordJoiner::home_after_cut`. The design question was which reading places the
ring, and `path_ring_side` answers it, so no clause is added. Where both ends of
the cut are on one ring, a hole that runs round the circle, the new face is the
piece that the ring's half closes off, by the rule a section's join follows
(`ChordJoiner::place_piece`). `loop_holds_outer` then reads the side at the loop's
other edges where the cut lies in the seam's own plane.

- The die row builds, and its pin is off.
- Rows: `sweep`'s `a_flat_on_a_ball_leaves_its_holes_alone` and
  `a_wedge_with_a_far_face_leaves_a_balls_hole_alone`, both red with the homing
  a no-op; `a_hole_touching_the_cut_of_a_ball_refuses`; and `topo`'s
  `a_ring_on_the_line_of_a_cut_refuses`, for a ring that no reading places.
- No other cut wants it: of the `mef`s that divide a face with rings, the
  joiner's and `boolean::fate`'s home their rings already, and the cut-ins are
  made on spheres alone.
  The split's fusion at a pinch divides a section face and homes none; it
  refuses at rest
  (`splitdoor/a-split-through-a-union-pinch-beside-a-hole-refuses-as-a-kernel-defect`).
  The boolean's zips divide through the same `fuse`, and no pose has been shown
  to reach one with a ring.
- The lost hole's pose is held by `a_flat_on_a_ball_leaves_its_holes_alone`, with the
  second hole on either side of the cut.
- Closing a cut that runs from a hole to itself takes the piece that lies in the
  hole, and not always the new one (`slit::close_cuts`,
  `a_bracket_round_a_wedges_far_face_closes_to_one_face`).
- What the reading above asks of a tie: no join follows the cut to settle one, so a
  hole left `RingSide::Tied` refuses typed (`ChordJoiner::finish`). The two pieces of
  a ball cut once are never both thin, and no scene met it.
