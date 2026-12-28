---
id: a-screw-sweep-refuses-a-dual
kind: issue
title: A screw sweep refuses at a dual scalar, so nothing that a screw makes can be differentiated
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`sweep::screw_sweep` answers `ScrewSweepError::NotCertifying` at a dual
scalar, because a screw's wall is a fit and a dual certifies nothing
(`topo::AtRestPolicy`'s screw lane is `None` there). So how a spring's
volume answers to its pitch cannot be asked of the kernel.

The fit itself is made at any `Real` (`geom::surfaces::screw_fit`: the
poles of the section, the turn and the net are arithmetic in `T`), and
its count of spans is chosen at the value. What is missing is a slot for a
surface whose certificate was derived at the value and is carried beside
the dual's net.

## Done when

A screw sweep at `Dual64` builds the net that the `f64` one does, with the
derivatives of its poles, and either holds the value's certificate or says
that it holds none.
