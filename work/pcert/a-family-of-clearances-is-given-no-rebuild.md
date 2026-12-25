---
id: a-family-of-clearances-is-given-no-rebuild
kind: issue
title: A family of clearances is given no f64 rebuild, so its members refuse where one clearance answers
status: open
opened: 2026-12-25
priority: P2
---

Found while answering the review of PR 10917 (2026-12-25), and so on main too.

A clearance's near pairs are verified on an `f64` rebuild that the run builds
beside itself, and that is handed to an operation as `LaneEnv::witness`
(`crates/editor-core/src/eval/mod.rs`). The members of a family are run under a
`LaneEnv` whose `witness` is `None` (`crates/editor-core/src/eval/members.rs`,
the loop over the members). So each member that needs the rebuild refuses:
`WitnessUnverified { what: "no f64 rebuild stands beside this evaluation" }`.

**Scene.** At `Interval`, over a box: the two blocks of `facing(&[])`
(`crates/editor-core/tests/m10_6_clearance_assertion_interval.rs`) under one
clearance for each `k` of an index of 2, `at least 0.5 + k/100`, with the walls
as its seats. Both members refuse so. That one clearance of the same bound
answers there is read off the code, and not run.

**Repair shape.** Hand the members the run's witness. It must read a side that
is a member's own body. Then a member is held to the rebuild that it
read, as one clearance is.
