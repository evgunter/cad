---
id: main-red-the-corners-bodies-just-under-its-offer-refuse-at-departure-not-depth
kind: issue
title: Main red: the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer reads its two unions refused at Departure where it pins Depth
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found by the boxed loft's lane (PR 9843), reading the reds of its hosted probe. Red on main in a clean
worktree on 2026-12-23, and on that PR's branch.

`topo::all a_thin_faces_middle_is_read_as_its_strip::the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`
(`crates/topo/tests/a_thin_faces_middle_is_read_as_its_strip.rs`) pins each ask's verdict at `ε = 8.9991e-12`. The
two 12-face unions, `A ∪ B` and `B ∪ A`, are pinned at `Depth` on `1v1`/`7v7` and `2v1`/`9v5`. In the probe they read
`Refused(Uncertified { …, arm: Departure })`. The four other asks read as pinned.

The merge that moved it was not bisected. EMBEDWALK's
`two-plane-faces-converging-on-the-lying-pyramids-corner-reach-the-depth-floor` holds the pair, and says its arm moves the depth stop to
a departure stop, so the pin may only want re-taking.
