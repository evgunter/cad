---
id: main-red-the-sliver-beside-an-ellipse-splits-at-interval-again
kind: issue
title: Main red (slow set): the drum's sliver splits at Interval as built and far out, where its row says no pose does
status: open
opened: 2026-12-28
priority: P2
cost: E
---

`topo`'s `splitting::lens_rest_rows::every_rest_of_a_sliver_beside_an_ellipse_or_a_spline_holds_against_the_closed_form`
(slow set) fails at its last assertion at the default ε:
`no pose splits at Interval: [AsBuilt, FarOut]`
(`crates/topo/src/splitting/lens_rest_rows.rs`). The two unturned poses split
at `Interval` again, and every rest read on them holds.

- **What kind of red**: not a wrong answer that the row can see, nor a
  refusal, nor a time limit. A refusal is gone. Both poses pass the row's own
  checks before its last assertion: the piece has one vertex, two edges and
  three faces (`lens_fixture::sliver`), and its four rests clear and hold
  against the closed-form distance. The row reads no volume and no tier 3 of
  the piece, so those are unread. If either is wrong, this is P1.
- **Seen** on main `18f1e90f9b5` alone (run 52470948152), and in the
  slow-set job of PR 11922, which had that main in it (run 52465750008).
- **The range**: it passed at `2d867c8eb8` (the 12-28 nightly, run
  52231440220) and fails at `18f1e90f9b5`. Not bisected: 69 merges between
  them touch `topo`, `geom`, `geom-brep` or `geom-core`.
- **The assertion pins a refusal that was accepted once.**
  `main-red-the-sliver-as-built-refuses-its-split-at-interval` (closed
  2026-12-26) re-blessed the row when PR 11053 made both poses refuse. Before
  that they split, so this may be a gain that the row has not been told of.

**Done when** the merge that turned it is named, and the row reads the two
poses again or says why they should refuse.
