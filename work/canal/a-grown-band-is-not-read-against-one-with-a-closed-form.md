---
id: a-grown-band-is-not-read-against-one-with-a-closed-form
kind: issue
title: A request with a grown band and one read in closed form has no reading of the one against the other
status: closed
opened: 2026-12-24
priority: P1
cost: M
parent: a-fillet-along-two-crossing-cylinders-refuses
closed: 2026-12-28
---

`grown_reach` (`crates/sweep/src/blend/reach/grown.rs`) reads the grown
bands of a request against each other. The reach of the bands that have a
closed form (`crates/sweep/src/blend/reach.rs`) reads those against each
other. Neither is handed the other's bands, so where a fillet along a pipe
tee's seam and one along a straight edge beside it are asked for at once,
nothing says whether the two run into each other. Found by the review of PR
10488. No blend is carved from a growth yet, so none is wrong today.

One way is an order: carve the bands with a closed form first, and read the
grown ones on the body that leaves. A closed-form band is then a face like
any other, and its trim an edge of the support.

## Done when

A request with one of each builds where they are clear, refuses where they
cross, and a row shows both.


## Closed

By the order that this row names. The bands with a closed form are carved
first, and `grown_reach` reads the grown ones on the body that they leave,
before any of those is carved (`crates/sweep/src/blend/fitted.rs`). The row
is
`a_fillet_along_two_crossing_cylinders_is_carved::a_root_and_the_ends_beside_it_are_filleted_where_they_are_clear`:
one request for a tee's root and its pipe's two ends builds where the bands
are 0.02 mm apart, and refuses `RingClearance` where they are 0.02 mm past
touching.
