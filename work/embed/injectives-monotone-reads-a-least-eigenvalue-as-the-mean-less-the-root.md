---
id: injectives-monotone-reads-a-least-eigenvalue-as-the-mean-less-the-root
kind: issue
title: injective::monotone reads the least eigenvalue of a symmetric 2×2 as the mean less the root, at Interval, decided positive: the cancelling form geom::cover dropped
status: open
opened: 2026-12-06
priority: P4
cost: E
---

Found by the review of PR 8493 (`embed/cover-gauge`), 2026-12-06; filed by
its lane. Not fixed there: two lanes are mid-flight in `injective.rs`.

## What

`topo::injective::monotone` (`crates/topo/src/injective.rs`, the
monotone arm) decides the least eigenvalue of the symmetric part
`[[m11, p12], [p12, m22]]` of `J(L∘S)` positive, and reads it as
`(m11 + m22)/2 − √(((m11 − m22)/2)² + p12²)`: the mean less the
discriminant's root, the form `geom::cover` dropped (`gram_low`) because it
cancels when the least eigenvalue is small against the greatest. At
`Interval` the enclosure stays sound, so it loses power near a singular
part and certifies nothing wrongly. The matrix is not a Gram of two
vectors in hand, so `geom::cover::semi_axes`'s `|x × y|` form does not
apply.

## Owed

The form is not chosen. What `embed/cover-gauge` measured of the
candidates, on Gram matrices of two vectors (decimal-exact oracle, the
unit row's table), is evidence and not a verdict for this matrix:
- the mean less the root (this site's form): cancels when the least
  eigenvalue is small against the greatest, at any angle (`+2.4·10⁻³`
  relative at a ratio of semi-axes `10⁻⁷`, zero at `10⁻⁹`);
- the determinant off the entries over the greatest
  (`(m11·m22 − p12²)/((m11 + m22)/2 + √(((m11 − m22)/2)² + p12²))`):
  exact to an ulp where the off-diagonal is zero, but `×59` off on a
  sheared pair, where the determinant itself cancels;
- `|x × y|` over the greatest: does not apply, as the matrix is not a
  Gram of two vectors in hand.

First step: measure. Read the symmetric parts `monotone` actually meets
(its rows' rectangles, and the bodies whose arm refuses), and the
candidates' error on them against an exact oracle, before choosing one.
Mutant rows then go beside the arm's existing rows in `injective.rs`'s
tests (those pinning `SELF_INTERSECTION_MONOTONE`): the chosen form's
predecessor restored, red on a rectangle whose part has a small least
eigenvalue the chosen form decides positive.
