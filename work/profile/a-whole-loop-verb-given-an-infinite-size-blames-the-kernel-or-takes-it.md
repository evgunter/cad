---
id: a-whole-loop-verb-given-an-infinite-size-blames-the-kernel-or-takes-it
kind: issue
title: circle, circle_split and ellipse refuse an infinite or overflowing size as a possible kernel defect, and rectangle accepts one
status: open
opened: 2026-12-24
priority: P3
---


Met in the review of PR 10553, on `ellipse`, and then tried on the other
whole-loop verbs. With a size of `inf`, `1e200` or `1e300` m:

- `circle`, `circle_split` and `ellipse` pass their size's gate
  (`gate_positive`, `crates/profile/src/path/verbs.rs`, which asks only for
  a sign) and refuse in the read-back: "whether an arc the path built starts
  on its own carrier is undecided … Recourse: move the profile nearer the
  origin … report it as a possible kernel defect". Neither is what is wrong.
- `rectangle` with such a width draws, and says nothing.

A size that is not a finite length, or whose square overflows, could refuse at
the gate by the size's name. Only a caller of the Rust or Python door can
write one.
