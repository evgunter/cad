---
id: a-parts-chamfers-refuse-together-at-interval-at-1e-12
kind: issue
title: At Interval and 1e-12, all rims of a part chamfered in one call refuse on a curve that cannot be certified
status: open
opened: 2026-12-24
priority: P3
cost: S
---


`a_parts_rims_chamfer_at_interval` (`crates/sweep/tests/coaxial_blends.rs`):
below ε = 1e-11 no part of the table builds when all its rims go in one
call at `Interval`. An edge's enclosure is wider than the band's zero, so
`PcurveCertifyError::Escalated` ends the finish, typed. The same rims build
at 1e-9, and at `f64` at 1e-12. The row accepts that refusal and no other.
Which edge's enclosure is wide, and why several rims in one call make it so,
was not looked at.

## Done when

The parts build at `Interval` at 1e-12, or the width is shown to be the
least that the carriers allow, and the row says so.
