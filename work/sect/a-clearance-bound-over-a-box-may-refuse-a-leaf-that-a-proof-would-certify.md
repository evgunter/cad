---
id: a-clearance-bound-over-a-box-may-refuse-a-leaf-that-a-proof-would-certify
kind: issue
title: Region's clearance floor is a bound: over a box it may stay undecided where a proof would decide, and asking in full takes half a minute
status: open
opened: 2026-12-25
priority: P3
cost: M
---

`past_twice_the_band` (`crates/topo/src/region.rs`) decides the floor of an
edge's distance from a leg with `Margin::hull_bound` (PR 11078). Over a box the
bound may stay undecided where the question asked in full would show a sign.
The leaf's record then lacks a verdict that its `f64` witness has, and the
drive refuses the leaf as parted. The worst case is a certificate lost, and
never a wrong answer.

**No such leaf is known.** Main `0421eee51` was planted to ask in full every
region bound it leaves undecided, and run over the 802 rows of `editor-core`
whose names say interval, drive, box, leaf or clearance. 15 rows reach such a
bound, 1,741 times, and the full asking left each one undecided. Not covered:
a row past 60 s was read only up to there, the rows of `topo` and `sweep` were
not searched, and the run was at the default tolerance alone.

**Why it is not simply asked in full.** PR 11135 tried that, with
`Margin::zero_as_read`, which asks for a proof of everything but a zero already
read. `a_half_ball_on_a_rod_certifies_interval::a_half_ball_on_a_rod_certifies_in_one_leaf`
then took 110 s against 12 s (optimised build). Its four askings of
`SphereRegionRead::Component` took 26.7, 27.4, 31.3 and 14.4 s, and none of
them decided.

**A lead.** A cheaper proof of that floor, or a reading that does not clamp it
at zero: a clamped floor of a true zero is what stays undecided over a box.
With either, the site can ask in full and the risk is gone.
