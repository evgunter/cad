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

## Read 2026-12-26 (nothing run)

The false text is in `demos/tour/src/chain.rs`'s module header: it says link `k` is a copy placed against link `k-1`'s copy, its start cap mated to the parent's, slid and spun by `joint_k`. The code places every link in the world (`crate::world::in_world_by`) with `link_values`: a spin by `joint_1 + … + joint_k` and two slides that are the cosine and sine sums. The comment "The joints" beside it is correct. So the header is wrong whichever trial succeeds, also where it says that link `k`'s placement reads link `k-1`'s.
`Coord::SpinAbout` needs an axis read off a body in the target's space (`pattern::RingAxis::About` says so, and builds it with no mate). `chain` (`crates/editor-core/src/mate/value.rs`) turns about that line's foot when `on_lines` is set, which is the "turn about a point" that `swung` writes out in `assembly.rs`.
