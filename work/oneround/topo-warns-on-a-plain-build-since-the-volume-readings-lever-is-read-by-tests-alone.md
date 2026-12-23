---
id: topo-warns-on-a-plain-build-since-the-volume-readings-lever-is-read-by-tests-alone
kind: issue
title: A plain build of topo warns: a volume reading's lever and its ends are read by test-support code alone
status: closed
opened: 2026-12-23
priority: P3
cost: E
closed: 2026-12-23
---

`cargo check -p topo` on main at `f36b0f0da82` warns twice in
`crates/topo/src/props.rs`: the field `lever` of `SignReading::Exact` is
never read, and the method `SignReading::ends` is never used. The one
caller of `ends` is `volume_role_door_reading`, which is
`#[cfg(any(test, feature = "test-support"))]`. With all features on,
clippy is clean, so no gate sees it.

**To do:** give `ends` the same `cfg`, or let the role read's callers drop
the lever, which "no read of the sign takes" by the field's own doc.

PR 9907 took out the last other caller. Found by SCALAR while
type-checking a merge.
