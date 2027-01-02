---
id: no-shell-certifies-over-a-box-since-its-cavity-gate-records-what-the-point-lane-never-asks
kind: issue
title: No shell certifies over a box: its cavity gate runs at the box lane alone, and leaves its readings on the node's record
status: closed
closed: 2026-12-27
branch: boxfinish/a-search-over-a-box-holds-no-more-than-it-reads
opened: 2026-12-27
priority: P1
cost: E
refs: [the-f64-cavity-gate-refuses-thirty-two-valid-shells]
pr: 11962
---

`crates/topo/src/shell.rs` `cavity_embedded` asks the moved clone whether it is
embedded. It asks where `CavityGate::at` says so: at `Interval` and `Sym` over
it, and not at `f64`. The question runs tier 3's battery over the cavity
(`topo::geometric`), whose verdicts went on the node's record. So every leaf
of every shell held a run that its nominal record lacks (889 steps on a shelled
frustum), and refused for good as `Parted`, though the two builds are one.
Measured on main `5ef91fa904f`: a shelled block, a rod, a pot, a dome and a drum
with a ring void certify at no width.

EMBEDGATE's row has the other cure, `f64` asking too, which waits on engine
rows. This one needs none of them: a cavity that passes builds nothing and
chooses nothing, so it leaves nothing.
