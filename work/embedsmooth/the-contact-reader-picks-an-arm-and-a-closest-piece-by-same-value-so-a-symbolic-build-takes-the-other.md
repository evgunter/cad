---
id: the-contact-reader-picks-an-arm-and-a-closest-piece-by-same-value-so-a-symbolic-build-takes-the-other
kind: issue
title: The contact reader picks a verdict's closest piece by Real::same_value, so a symbolic build records the last one
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: embedsmooth/contact-asks-the-tier-once
---


Found by the review of PR 9898, which swept `Real::same_value`'s callers.
`same_value` answers `false` at `Sym` and at the recording scalar for any
two values, one and itself included.

**What happens.** `closest` (`crates/geom-brep/src/contact.rs`) folds the
verdict's least crossing or greatest touch over the pieces with
`if kept.same_value(a.2) { a } else { b }`, so at `Sym` the piece kept is
the last one, not the closest (read, not run). It chooses the margin the
verdict records, so the two lanes record different numbers of one edge.

A ruling's arm was picked the same way and is not: it is read off both
ends' radii (`a_rulings_arm_is_its_farther_ends_at_every_scalar` in the
module's tests).

**What would close it.** Pick by the comparison itself, not by asking
which operand the minimum equals, or carry a reading that holds for every
piece kept.
