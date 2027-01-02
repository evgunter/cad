---
id: a-plate-whose-round-hole-moves-and-grows-splits-into-four-leaves-at-1e-6
kind: issue
title: At ε 1e-6 a plate whose round hole moves and grows certifies in four leaves, where one held the whole box before PR 11713
status: open
opened: 2026-12-27
priority: P2
---

`editor-core::all a_hole_that_moves_or_grows_certifies_once_the_plate_is_cut::a_plate_whose_hole_moves_or_grows_certifies_whole_once_cut`
asks each hole's plate to certify over its whole box in one leaf. At ε 1e-6,
since **PR 11713** (`57c015e2e1b`, "a stored direction is a unit vector"), the
round hole that moves and grows certifies, but in 4 leaves with 3 splits:

    a round hole that moves and grows: Receipt { certified: 4, refused: 0, splits: 3 }, refused []

It passes on the merge before (`44d334ab7a0`, #11753) and fails on the merge,
each run alone (GREEN, lane A, round 13); main `8f146354bcb` reads the same.
At the default ε and the least it passes. Nothing is refused, so the box is
still certified; what moved is that one leaf no longer holds it. Not traced:
which reading splits the box.

GREEN pins the row at that stop at 1e-6
(`work/green/main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa.md`).

**Done when** the plate certifies in one leaf at 1e-6 again, or the split is
shown needed and the row re-pinned to it, and the pin comes out.

**Band.** P2: no answer is wrong and nothing is refused; the cost is extra
leaves.
