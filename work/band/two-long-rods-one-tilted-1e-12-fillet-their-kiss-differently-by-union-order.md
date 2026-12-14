---
id: two-long-rods-one-tilted-1e-12-fillet-their-kiss-differently-by-union-order
kind: issue
title: the kiss of two height-1000 rods, one tilted 1e-12 rad, refuses NotFinished in one union order and Escalated in the other
status: open
opened: 2026-12-14
priority: P2
cost: M
---

Found by the review of PR 9275 (BAND), the reviewer's probe `rv_p3_long_rods`, uncommitted. It is the same on main.

**What.** Two rods of height 1000 kissing, about `(0, 0)` and `(2, 0)`, the second turned 1e-12 rad about the y axis. The union builds in either order (four z caps on two stored planes), and the kiss's fillet at r = 0.05 refuses differently by order: `NotFinished { VolumeUncomputable { … Escalated … } }` (a defect-class refusal, at finish) in one, and `Escalated { site: Chain, decision: SupportCoaxiality, … margin 1.0000000827e-9 }` in the other. At 1e-13 both build to the closed form. At 1e-11 and 1e-10 the union itself refuses.

**Reading.** The tilt levered at the rods' length (1e-12 × 1000 = 1e-9) sits at the band's zero width, so an in-band coaxiality reading is honest, but the first order gets past it and fails at finish instead. The union order should not decide whether the refusal is typed.
