---
id: two-names-for-one-place-on-a-turn-are-picked-by-a-sign-that-a-box-leaves-open
kind: issue
title: Two readings in curve_pair pick one of two names for one place on a closed curve by a sign, so over a box they answer the hull of a turn
status: open
opened: 2026-12-24
priority: P3
cost: E
---

The shape of `a-window-held-to-a-span-answers-the-hull-of-its-two-ends-over-a-box`,
looked for once in `curve_face*` and `curve_pair*` of `geom-brep`. By reading alone:
no document was seen to meet either.

- `curve_pair.rs`, the stretch over a closed span's seam: the parameter halfway from
  the last meeting to the first is named past the stop or past the start by
  `past.select_le_zero(..)`. Where the box holds the seam it is the hull of both, a
  whole turn, and the curve's point there is no point. A circle needs no renaming,
  since its evaluation repeats; a closed spline may.
- `curve_pair/pose.rs`, `speeds_within`: a conic's minor vertex is named a quarter
  turn below the major or above it. Both name one place, and the one reader reduces
  by a half turn, so the hull only makes the speeds' bounds the whole curve's: true,
  and loose. Either name alone would do.

The other selects there agree where their sign flips, or have it decided first.

**Done** when neither chooses, with a row over a box for each.
