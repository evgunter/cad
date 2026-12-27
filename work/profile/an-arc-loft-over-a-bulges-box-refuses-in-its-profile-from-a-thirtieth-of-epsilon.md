---
id: an-arc-loft-over-a-bulges-box-refuses-in-its-profile-from-a-thirtieth-of-epsilon
kind: issue
title: An arc loft over a box of its bulges refuses in its profile's gates from a half width of a thirtieth of epsilon, where every member builds
status: open
opened: 2026-12-27
priority: P2
cost: H
---

Found by the review of PR 11808, in its notes. Main refused every such loft at the wall's door before that PR, so nothing that built is lost.

**Measured** by the review at plain `Interval`, ε 1e-9: 30 random lofts of two sections, three to five sides, some of them arcs, each arc's bulge a bracket of the half width given. Every member built at `f64` in every case.

| half width / ε | built |
|---|---|
| 0 | 6 of 6 |
| 1e-3 | 5 of 6 |
| 0.03 | 0 of 6 |
| 0.3 | 0 of 6 |
| 3 | 2 of 6, by their volumes' widths ones that drew no arc |

Most refusals are the profile's own gates, `ArcLanding` and `ArcStartOnCarrier`. So a box that is usable in a drive is far wider than one that builds here. The probe is `review-11808/probes/ra_wide_bodies.rs` on the branch `lathe/review-11808` (`ra_random_arc_lofts_over_their_boxes_hold_their_members`).

**One refusal is not a gate of the profile.** A four-sided loft 0.1 across, its bulges unlike and from 0.10 to 0.76, builds at a point and refuses `JoinUndecidedAtRest` for a half width of 1e-14. It has not been traced.

Not measured: where between 1e-3 and 0.03 the refusals begin, and the same lofts at `Sym<Interval>`. There `a_loft_of_arcs_over_their_own_box_certifies` (`crates/editor-core/tests/e6_drive_over_a_loft_at_interval.rs`) certifies one. `work/boxfinish/a-bulge-arc-beside-a-line-stops-in-validations-span-readers-over-a-box.md` holds what a bulge over a box of 0.02 does at that scalar, in other readers of the same validation.
