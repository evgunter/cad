---
id: a-corner-bound-just-past-the-band-draws-and-then-escalates-at-validation
kind: issue
title: A corner bound just past the band, with its leg a little off the bound direction, draws and then escalates at validation
status: open
opened: 2026-12-24
priority: P3
---

Found by the review of `ellipse_to` (PR 10480, N4), and measured at ε 1e-9.

A wall of 5, then `.turn(10.5ε)`, then an `ellipse_to` whose arm is 1 and
which leaves 0.9ε short of that direction. Each check passes: the bound
corner is 10.5ε, past the band, and the departure is 0.9ε off, which is
none. The turn that is drawn is 9.6ε, which validation cannot decide:
`Escalated` on `Gate::PathJunctionTurn`, naming the pair of segments and
not the step.

The joint is read at the direction that the author bound
(`Core::pend_junction`, `crates/profile/src/path.rs`), and validation reads
it at the leg's own tangent (`seg::joint_tangency`,
`crates/profile/src/seg.rs`). The two may differ by what the departure
check accepts. **It is a class, and not `ellipse_to`'s alone**: every
self-aiming leg that is checked against a bound direction has it, and
`line_to` will, once it is checked from a directed tip
(`work/smooth/a-tangent-tip-is-its-own-state-and-line-to-is-checked-from-it.md`).

A repair would read the junction again at the stored leg's own start
tangent, once the leg is there, so that the refusal comes from the step.
