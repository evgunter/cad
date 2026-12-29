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

- **Seen** in the slow-set job of PR 11922 (run 52465750008, main
  `18f1e90f9b5` in it), and by PR 11625 on main `14bc7989f62`, with main's own
  file in place of that PR's.
- **It passed** in the 12-28 nightly (run 52231440220, main `2d867c8eb8`), so
  the change came to main between that and `14bc7989f62`. Not bisected.
- **The assertion pins a refusal that was accepted once.**
  `main-red-the-sliver-as-built-refuses-its-split-at-interval` (closed
  2026-12-26) re-blessed the row when PR 11053 made both poses refuse. Before
  that they split, so this may be a gain that the row has not been told of.

**Done when** the merge that turned it is named, and the row reads the two
poses again or says why they should refuse.
