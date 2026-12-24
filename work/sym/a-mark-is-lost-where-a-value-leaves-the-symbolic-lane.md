---
id: a-mark-is-lost-where-a-value-leaves-the-symbolic-lane
kind: issue
title: A number that leaves the symbolic lane and re-enters it drops the Zeros it rests on
status: open
opened: 2026-12-23
priority: P3
cost: M
---

A number a construction chose on a Zero carries that Zero beside its node
(`crates/geom-core/src/sym/resting.rs`), and every number computed from it
inherits the mark. A value that leaves the lane as an `f64` and enters it
again (`T::from_f64` of a computed value, an opaque value, a place) is a new
input with no expression and no mark, so a proof that reads it answers for
none of the Zeros the value rested on. The module's docs say so in prose;
no code and no row does.

Each `// from_f64: owed(…)` marker (`scripts/gates/from-f64-allowlist.sh`)
names a site whose expression is lost, and the mark is lost at the same
sites. An opaque value is on no such list.

**Done when** a value that enters the lane from a marked one carries the
mark, or enters as one no proof may read (`Rests::LOST`), with a row for
each door into the lane; or each `owed` row says that it owes the mark too
and the opaque door is listed.
