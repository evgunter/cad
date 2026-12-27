---
id: main-red-the-fat-rings-narrow-bar-notch-refuses-its-ring-winding
kind: issue
title: main red at 1e-9: the fat ring's narrow bar notch refuses as an undecided ring winding with an invalid margin
status: open
opened: 2026-12-27
priority: P2
cost: M
---

`sweep`'s
`a_torus_wall_corner_against_its_cutting_plane::the_fat_rings_narrow_bar_notch_is_embedded_in_every_pose`
(slow set) fails on main `221dbb2a461` (release profile, a local run, ε 1e-9, `--exact`) where it builds its body, before any pose:

    the op builds: Err(Escalated(AskedReading { decision: SelfCheck(RingWinding),
    diag: Indeterminate { margin: MarginDiag(Invalid), ...,
    band: Band { zero: 1e-9, escalate: 1e-8 },
    predicate: "topo::RingPathRead::SegmentSide" } }))

- **The margin is `Invalid`**, so the reading had no number to compare, rather
  than one too close to call.
- **Another cause than the open row's.**
  `main-red-the-torus-wall-rows-moved-poses-are-not-finished-bodies-at-1e-12`
  names this test for `CycleSideUndecided` in a moved pose at 1e-12, and says
  that the default ε builds every pose. It no longer does.
- **Not read:** which segment has no margin, when it turned red, and the other
  two ε.
- **Found by** IMPORTGATE while placing PR 11639's reds. That PR's branch
  refuses in the same words.
- **The lens refuses in the same words, at the same step.**
  `the_lens_holds_in_every_pose`, in the same file, fails so on main at
  `dec8c0dadbf` (2026-12-27, a local run, slow set, ε 1e-9), and on
  `c6b8f609291` with three branches merged that change a screw's sweep and
  the document, and no boolean. This contradicts the closed row
  `the-torus-wall-corner-body-rows-refuse-at-an-untraced-exit-since-the-plane-reads-its-spiric`,
  which says that the lens is embedded in all ten poses. The body is no
  longer built, so the verdict that the row records is not asked for.
