---
id: a-balls-two-halves-refuse-their-difference-and-their-meet
kind: issue
title: A cut ball's two halves refuse their difference and their meet (CoincidentShell)
status: closed
opened: 2026-12-25
closed: 2026-12-27
pr: 11872
priority: P0
---


Found while building the union of a cut ball's halves
(`a-ball-cut-by-a-plane-refuses-its-own-union`).

## What

The ball has radius 1, its centre at the origin and its poles on `y`. A
brick whose face is `x = c` cuts it into a near half (the ball less the
brick) and a far half (their intersection), which share the cut disc
alone. So near less far is near, far less near is far, and they meet in
nothing. At `c` = −0.999, −0.4, 0, 0.3 and 0.9 each of the four, both
orders of the meet included, refuses `BooleanError::CoincidentShell` with
a `Mixed` orientation, at ε 1e-6, 1e-9 and 1.37e-12. With the ball's
poles on `x`, all four answer.

## Where

What is seen: at each refused cut some half has a sphere face bounded by
the rim alone, and with the poles on `x` each half has a pole off the rim.
A shell the operation does not cut is placed by a witness of its own, and
the witness reads vertices, edge middles and points inside planar faces,
none inside a curved one
(`the-uncut-shell-witness-reads-no-curved-face-interior`). Whether that is
the whole cause has not been traced.

`crates/sweep/tests/a_body_cut_in_two_unites_again.rs` pins the refusal at
`c` = 0.3.

## Done when

The four operations answer at the five cuts, each difference with its
half's volume, or a cause that is left has its own row.

## Closed: the rim says the side

The cause was the witness alone. A half whose sphere face is bounded by the
rim has every witness on the other half's boundary, and its sphere leaves
that boundary at the rim. A shell with no witness off the other boundary is
now asked beside such lines (`shell_witness::beside_edges`), so the four
operations answer at the five cuts, each difference with its half's volume
(`crates/sweep/tests/a_body_cut_in_two_unites_again.rs`
`halves_with_the_rim_alone_share_nothing`).
