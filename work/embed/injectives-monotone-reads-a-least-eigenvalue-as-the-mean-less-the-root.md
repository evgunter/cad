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

The stable form: the least eigenvalue as the determinant over the
greatest, `(m11·m22 − p12²) / ((m11 + m22)/2 + √(((m11 − m22)/2)² + p12²))`,
with the greatest decided positive first (it is, where the arm holds: the
part is near the identity). Mutant rows beside the arm's existing rows in
`injective.rs`'s tests (the rows that pin `SELF_INTERSECTION_MONOTONE`):
the old form restored, red on a rectangle whose part has a small least
eigenvalue that the stable form decides positive.
