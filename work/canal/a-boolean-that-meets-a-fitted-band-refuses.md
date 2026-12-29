---
id: a-boolean-that-meets-a-fitted-band-refuses
kind: issue
title: A boolean or a split of a body with a fitted band refuses on the band's kind, even where the cut is clear of it
status: open
opened: 2026-12-28
priority: P1
cost: H
---

A body with a fitted band is refused as an operand on the band's kind
(`CurvedPairUnsupported` at a boolean and `CurvedBooleanUnsupported` at a
split, both `kind: Approx`, from `wants_an_arm`,
`crates/topo/src/boolean/reduce.rs`), wherever a face of the other operand
may meet the band's box. On a pipe tee whose root is filleted at 1 mm:

- a split through the band refuses, and one 20 mm along the branch or the
  pipe, away from it, builds;
- so does a bore along the branch's axis that is clear of the band but
  within its reach, though no part of the band is cut.

A cut that is made before the fillet is not refused, so the order of the
recipe decides.
`work/cleavetail/boolean-arm-exists-cites-a-retired-approx-composition-rule.md`
is about the reason the arm's doc gives, and asks for no arm.

P1 and not P0: the solid can be made, by filleting last.

## Done when

An operand's fitted band is met as its fit, as a `Nurbs` face is, or at
least a cut whose faces are clear of the band is not refused for it.
