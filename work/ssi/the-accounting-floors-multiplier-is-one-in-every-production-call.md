---
id: the-accounting-floors-multiplier-is-one-in-every-production-call
kind: issue
title: The accounting floor's multiplier is 1.0 in every production call, and only tests set it
status: open
opened: 2027-01-02
priority: P4
cost: E
---

Found by the review of PR 12517.

`SsiScale::floor_scale` (`crates/geom-brep/src/ssi.rs:2463`) multiplies the
width at which the search's accounting stops. Every production call passes 1.0:
`pair_section.rs:1755`, `topo/src/offset_derive.rs:2532` and `:2648`,
`step-import/src/build.rs:1404`. Only tests pass anything else, to show the
refusal at that floor. So each caller states a number that it never chooses, and
`SsiError::ScaleUnusable` carries an arm that no user can reach.

**Done when** a production call hands in the feature extent alone, and the tests
set the floor through a door of their own, or this row says why not.
