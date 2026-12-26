---
id: main-red-two-skirts-round-a-rod-refuse-their-union-in-one-order
kind: issue
title: Main red (slow set): two skirts round a rod refuse their union on a line whose sides are unread
status: open
opened: 2026-12-26
---

`editor-core::all a_ring_through_a_wall_unites_and_names::an_arc_two_skirts_share_with_a_rod_loses_no_row_in_any_order`
(`crates/editor-core/tests/a_ring_through_a_wall_unites_and_names.rs:327`)
is red on clean main `1f77748d956` (hosted, slow set, ε 1e-9; run
51953163228). The union it asks for is refused: "one line runs along the
boundary of both solids at a point where they meet, and one solid's faces
about it lie within ε_input of each other or of the other solid's, so which
side of the other solid a face there leaves on is unread."

The full-turn bore reds
(`main-red-full-turn-bore-unions-refuse-line-material-unread`) are refused
on the same question, the material about a shared line. Whether one merge
turned both is not traced.
