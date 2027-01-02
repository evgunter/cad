---
id: main-red-an-arc-two-skirts-share-with-a-rod-refuses-its-union
kind: issue
title: Main red: two skirts and a rod that share an arc refuse their union, and the slow row that holds it is red
status: open
opened: 2026-12-26
priority: P2
cost: E
---

`a_ring_through_a_wall_unites_and_names::an_arc_two_skirts_share_with_a_rod_loses_no_row_in_any_order`
(`crates/editor-core/tests/a_ring_through_a_wall_unites_and_names.rs`) is red
on main at 25dcae43e9f, at the default ε, run alone. It is in the slow set, so
no pull request runs it. The row expects the union to build and name in every
order, and the Boolean refuses:

> one line runs along the boundary of both solids at a point where they meet,
> and one solid's faces about it lie within ε_input of each other or of the
> other solid's, so which side of the other solid a face there leaves on is
> unread.

Found by FACELOOP's U2, whose branch fails it alike. No open row names the
test. `main-red-fourteen-tests-no-row-holds-at-the-nightly-of-2026-12-26`,
which lists what that nightly newly failed, does not. Neither the nightly's
own log nor the change that broke it was looked at.
