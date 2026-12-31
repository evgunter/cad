---
id: a-cut-by-two-round-pieces-that-nearly-touch-refuses-unread
kind: issue
title: "A cut by two round pieces a few tolerances apart, or by a very slow cone in its hole at any gap, refuses because nothing reads that they do not overlap"
status: open
opened: 2026-12-26
priority: P2
---

A cut unites its tool's solids that overlap, so it asks of every two that the
target reaches how they stand (`crates/topo/src/boolean/solid_pairs.rs`). Where
nothing decides it the cut refuses `ToolFuseRefused`, `ToolFuseRefusal::Unread`.

Measured with a block about a round hole and what fills it, the two well inside
the target (`crates/sweep/tests/an_op_never_joins_two_pieces_that_rest_on_each_other.rs`,
`on_two_carriers`), at ε 1e-9:

| gap between the walls | what refuses |
|---|---|
| 20 ε | all eleven pairs |
| 50 ε | a coin turned 20 or 40 ε in a cone, and the two slow cones |
| 100 ε to 1e5 ε | the two slow cones: a taper of 3e-4 and one of 1e-5 against a cylinder |

**A union that straps such a pair together refuses too**, as `SolidsOverlap` with
what did not read: 8 of the 8 strapped pairs that main builds at 20 ε, and 2 of
those 8 at 50 ε.

Before the reading all of these built, and rightly.

- For the two slow cones that was luck: with the walls sunk 20, 100 or 1,000 ε
  **into** each other they built as well, one cavity whose walls cross, which
  `validate_pseudomanifold` refuses.
- For the other nine it was not. Sunk, they refused (a shell placed where the
  other shells leave no room), and at a gap they built. Their refusal is a loss.

## Why none of the readings decides

- the separation certificate does not part them. For the slow cones that holds
  at every gap tried, so its cover of such a cone is the likely place to look
  (not traced);
- the at-rest census leaves a curved face within reach of another undecided
  (`Undecidable::MayOverlap`);
- the two solids' own meet refuses: `CurvedPierceUnsupported`, or the ruling's
  cells run out.

The interlocking pair in the same file is the same: main reads that the two
faces share no area, and that does not say that their solids share nothing.

## Done when

The certificate parts a slow cone from its hole at a gap of 100 ε, and
`two_near_walls_on_two_carriers_are_joined` names no pair that is not read
there. At an ε of 1.37e-12 the tapers of 3e-3 and 1e-3 are among them at 100 ε.
The gap of 20 ε may stay a refusal.

## Two parts of one bend, far apart (2026-12-30, SPLICE's elbow lane)

A cut's target of two solids is asked the same, and the gap need not be small. The elbow
(0.25 on 1, a straight of 1 and a bend of 1 rad) less 1.0567 < z < 1.3841 is united with
the brick 0.18888 ≤ x ≤ 1.2, −0.6 ≤ y ≤ 0.0638, 1.0847 ≤ z ≤ 1.71782. That builds two
solids at the right volume to 2e-9. The box 0.15 ≤ x ≤ 0.35, −0.1 ≤ y ≤ 0.1,
0.93 ≤ z ≤ 1.07 taken from it refuses, at 1e-6 and 1e-9:

    SolidsOverlap { operand: A, unread: Some(FallbackExtentUnsupported {
        "a curved face and a face of the other solid have tangent or near-tangent carriers
         and no crossing layer saw an event" }) }

**The refusal is what is wrong, and no overlap is claimed**: `unread` says that the two
were not told apart, and their volumes add up to the whole's. Their walls are two parts
of one torus, so their carriers are tangent everywhere, which their own meet has no
reading for. The census leaves the same two undecided
(`work/sectarms/the-census-leaves-the-two-parts-of-a-holed-ball-less-its-middle-undecided.md`).
The other 23 unions of that draw take the box.
