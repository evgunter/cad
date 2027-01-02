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

## 2026-12-29: the wide bar too, and at the least ε

The landing census's run at `2a4ce41365e` reads the same refusal, word for word
but for the band, in
`the_fat_rings_wide_bar_differences_are_pinned_in_every_pose` of the same file,
and in both tests at ε 1.37e-12 as at 1e-9. (EMBEDGATE)

## 2027-01-02, at the least ε (IMPORTGATE)

On main `00023a7daf5` and alike on `f4e1aa9ab2c`, the main before PR 12424, the wide bar's row no longer stops on its ring's winding. It is
red in a moved pose: `the bar less the ring a hundred units out at f64: Refused(Floor {
at: Run { of: First, stranger: Rest(26v1) }, a: 6v3, b: 9v1 })`, the stop that
`work/embedchart/the-fat-one-face-rings-far-union-refuses-floor-at-the-least-eps.md` has
for the union. The narrow notch's row passes.
