---
id: a-ring-stopped-by-the-kernels-constant-does-not-name-the-cap
kind: issue
title: A ring still undecided when its rounds reach the kernel's constant refuses as undecided, and not as a cap reached
status: open
opened: 2026-12-26
priority: P4
cost: E
---

Found by the review of PR 11587, by reading.

A face's first reading goes on until its rings are decided, a face at a time
within `KERNEL_QUESTION_WORK` (`RoundWindow::first_enclosure`,
`crates/geom-brep/src/props/quad/run.rs`). Where that ends it,
`Run::ringed` hands back the ring's own escalation (`FaceRead::RingWinding`).
DESIGN `[failure]` asks that a cap reached be named, since what helps is another
budget and not another tolerance.

No face is known to reach it. The dearest that the review found took 8 rounds
and 9% of the constant, and a ring at the band's edge stops at its lane's floor
well before.

**To fix.** `PropsError` has no word for a lane's work spent. Either it gains
one, which `ringed` gives where the stop is `LaneStop::Wall`, or the escalation
carries it.
