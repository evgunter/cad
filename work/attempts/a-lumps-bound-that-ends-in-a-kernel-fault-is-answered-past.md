---
id: a-lumps-bound-that-ends-in-a-kernel-fault-is-answered-past
kind: issue
title: A tangent sector's lump keeps every refusal of a bound as in band, so a kernel fault on one bound is answered past on the other's side
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Found by the outside read of PR 11494. By reading; no body is known that shows it.

`tangent_lump` (`crates/topo/src/boolean/sectors.rs`) reads a tangent sector's two
bounds as an agreeing ladder, and every refusal of a bound is a rung in band
(`Err(escalation) => Rung::InBand(escalation)`). `tangent_relative_side`, which reads
a bound, refuses in three ways, and only the first is a reading left in band:

| Refusal | What it says |
|---|---|
| a margin in the band | the bound is undecided |
| `BooleanError::TangencyUnsupported` | nothing was read (`SideArm::Unread`) |
| `BooleanError::ClassificationInvariant` | the side reads apart at the two ends of the run: the kernel's readings contradict one another |

At a point the ladder answers past every kept rung, so where one bound ends in the
last of these and the other shows a side, the sector is classed by that side and the
fault is never said. Over a box the rung is not passed, since it leaves no margin.

It was so before PR 11053 and is so after PR 11494; neither made it.

**The cure**: a bound that ends in `ClassificationInvariant` ends the whole lump
with it (`Rung::Aborts`, or read before the ladder), and an unread one is kept as
unread (`Rung::Blocked`).

**Done** when a fast row has a bound whose two ends disagree beside one that shows a
side, and the lump refuses with the fault.
