---
id: chain-links-are-placed-by-written-out-kinematics
kind: unit
title: The chain and the turntable place their parts by written-out sines, where a placement on a read axis may do
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `demos/tour/src/chain.rs` stands link k at sums of `L·cos` and `L·sin`, under a header saying that nothing transcribes that sum, and `demos/tour/src/assembly.rs` (`swung`, `on_the_turntable`) does the pivot's trigonometry by hand.

Try, in this order: a mate to the parent link's pin with its spin; `Coord::SpinAbout` an axis read off a body; the stand in a space of its own whose origin is the pivot, placed by one spin. If one works, the scenes use it, and `work/doctail/a-placement-cannot-turn-about-a-point-or-an-axis.md` says so. If none does, that row gets the evidence and the scenes' headers say what is really written.
