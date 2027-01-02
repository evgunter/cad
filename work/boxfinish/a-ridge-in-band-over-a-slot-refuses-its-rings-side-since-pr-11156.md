---
id: a-ridge-in-band-over-a-slot-refuses-its-rings-side-since-pr-11156
kind: issue
title: A ridge in band over a narrow slot or two notches built before PR 11156 and refuses a ring's side in band since
status: open
opened: 2026-12-29
priority: P2
cost: M
---


Found by SPLICE's lane on PR 11300 and bisected, 2026-12-29. Of about 20,000
results of SPLITDOOR's families at ε 1e-9, six that main built before PR 11156
refuse since; none is a wrong body.

**The two mains.** `0baf723a35c` builds all eight operations of the two poses at
the right volume. `bd104e0bf97`, the merge of PR 11156 and the next commit on
main, refuses `A ∪ B`, `A ∖ B` and `A ∩ B` of each, and builds `B ∖ A`. Main at
`c1501b05d47` (2026-12-29) refuses the same six, in the same words:

```
Join(BooleanJoin(RingHoming(Escalated { loop, decision: Plane, escalation: Margin, .. })))
```

The predicate is `topo::LoopRead::Query`, at a margin of -1.65e-9 in the first
pose and -1.28e-9 in the second. Which reading of the merge moved was not
traced. `B ∖ A` builds in both, so the geometry can be read.

**The poses.** A triangular bar whose ridge runs in the band's gap over a block's
top face. In the first the block has a slot through it, 6 to 160 zeros wide. In
the second it has two such notches side by side. Exactly:
`analysis/splitdoor/germ-in-band/bars.rs` on branch `splitdoor/germ-in-band`.
Copy it to `crates/topo/src/boolean/`, declare it at the end of `reduce.rs` as a
`#[cfg(test)]` module, and run its test `bars` in `cargo test -p topo --lib` with
`--nocapture` and

- `RV_SEED=5 RV_FAM=4 RV_ONLY=99` (the slot), and
- `RV_SEED=5 RV_FAM=5 RV_ONLY=825` (the notches).

P2, since both poses are features of tens of ε under a ridge in band. The same
merge's loss on an everyday shape is
`a-loft-cut-by-a-leaning-rod-refuses-its-ring-since-pr-11156`, and one cure may
serve both: ask after it lands.
