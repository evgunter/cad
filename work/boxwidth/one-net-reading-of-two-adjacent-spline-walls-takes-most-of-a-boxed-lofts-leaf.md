---
id: one-net-reading-of-two-adjacent-spline-walls-takes-most-of-a-boxed-lofts-leaf
kind: issue
title: Over a box, whether two adjacent spline walls lie on one surface takes nearly all of a loft's leaf: 3 to 7 s, where the rest is 0.2 s
status: open
opened: 2026-12-28
priority: P2
cost: M
---

The corpus document `loft_prism`, one variable moved ± 1e-4 at a time (26 variables, ε 1e-9, a leaf each): 0.22 s a leaf on main
4a85bbddd08, where no loft is finished over a box unless something takes it, and 7.1 s with the sweep-leaf switch deleted, where
every loft finishes at its own door. At ± ε/16 it is 0.23 s against 5.7 s. Main pays the same wherever something takes a loft.

**Where it goes** (40 stack samples of one drive, 2026-12-28): 35 are inside `topo`'s `merge_faces::unmerged_pairs`, in the finish,
which asks of each two adjacent faces whether they lie on one surface (`carrier_pair::held_pair_decided`). For two spline walls that
is `geom_brep::one_net::hull_clearance`. The loft has four such pairs, and each takes some 1,300 to 1,500 choices of a control point
(`OneNetRead::Support`, counted at `f64`). In 33 of the 40 a choice that the interval left open is asked of the symbolic lane's read
door, which builds rational forms and their common divisors (`sym::read`, `sym::gcd`).

**What it may not need.** A choice of control point steers: any answer gives a sound bound ("Which is taken is open", at `GAIN`), so
an open one need not be decided by its form. Not tried. What has to be shown first is that a box still parts the walls it parts now,
since a worse choice gives a weaker bound.

**Done when** `loft_prism`'s leaf spends no more on this question than on the rest of its finish.
