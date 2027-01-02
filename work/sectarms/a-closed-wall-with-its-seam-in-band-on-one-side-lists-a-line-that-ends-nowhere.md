---
id: a-closed-wall-with-its-seam-in-band-on-one-side-lists-a-line-that-ends-nowhere
kind: issue
title: A closed wall whose seam lies within the band of the partner on one of its two sides lists a line that reaches that side alone
status: open
opened: 2026-12-26
priority: P3
---

Found by the review of PR 11613.

A closed net's first and last columns are one line of the wall only to the
band. With the first column 1.5 ε off a plane and the last 0.6 ε off it, the
boundary pass reports a `Side` region on the high side alone, and the listing
holds a line that reaches `u1` and no other side
(`on_the_wall`, `crates/geom-brep/src/pair_section/spline_implicit.rs`),
where the same line within the band on both sides reaches all four. It
carries, at ε 1e-9, 1e-6 and 1.37e-12. `a_seam_that_closes_within_the_band_is_one_line`
(`spline_implicit/seam_rows.rs`) holds the line listed.

No solid with such a wall was built, so what a Boolean makes of the line is
not known.

## Done when

The line says where its ends lie, or a solid shows that no reader asks.
