---
id: a-circle-tangency-whose-faces-do-not-meet-is-not-handed-to-an-n-ary-fold-step
kind: issue
title: A coaxial tangency whose two faces do not meet is not handed to an n-ary fold step, which then refuses the pair on R-tan
status: open
opened: 2026-12-01
priority: P2
cost: M
---


## What

A ball `r = 2` about `(0, 0, 1.5)` resting on the torus `R = 2, r = 0.5`
unions at its closed form as a pair. In an n-ary union with a far cube as
a third member, every member order refuses at the fold step that joins
the ball and the torus: `FallbackExtentUnsupported` naming the torus's
lower face. Pinned by
`crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs`
`a_touch_along_the_circle_unions_through_the_nary_fold`, beside a ball in
an equal bore and a torus on a plate, which build through the fold.

## Trace

- **The pairwise judgement glues two pairs.** The glue door glues the
  ball's face `Tangent` to both torus faces, the upper (`3v1`, holding
  the circle) and the lower (`4v1`), since both lie on the one torus
  carrier.
- **Only one row survives.** `glue::touched` (read in
  `boolean/mod.rs`, the reduction's `kept`) keeps a decision's row only
  where the two faces meet. The ball never meets the lower face, so
  that row is dropped, and the judgement's `verdicts` (`GlueVerdict::of_rows`
  over the kept rows) carry only the upper pair.
- **The step reads the lower pair unglued.** The fold step decides no
  carrier pair itself (`Verdicts::Given`), so it has no glue for the
  ball against the lower face. Their boxes overlap, so the no-crossings
  section pass reads the pair, finds the carriers' tangent parallel, and
  refuses it on R-tan. As a pair, that pair was answered by the glue's
  own coaxial circle (`Exempt::NoCrossings`).
- **Why a line does not meet this.** A tangent ruling's component is
  unbounded and W1 clears it, so a line pair whose faces do not meet
  never needs the glue.

## The work

The fold step needs the judgement's coaxial tangency on every face pair
over the two carriers, not only on the pair whose faces meet. Two
routes, each with a cost:
- hand a tangent row whose faces do not meet across the fold, against
  `touched`'s purpose (a frame-independent decision set);
- answer the pair by its carriers, as the exemption's own argument is a
  carrier fact. That needs an identity of carriers the bit-identity gate
  guards.

## 2026-12-24: the fold builds, the pair still unglued

The no-crossings section pass now asks two implicit faces themselves
whether a loop can lie inside both (`sectarms/guard-two-implicit-faces`).
The ball never comes to the torus's lower face, so that clears the pair
which the step meets unglued, and all six orders build at the summed volume
(`a_touch_along_the_circle_unions_through_the_nary_fold`). The step is
still handed no glue for it, as traced above.
