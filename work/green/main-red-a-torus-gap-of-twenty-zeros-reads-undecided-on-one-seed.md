---
id: main-red-a-torus-gap-of-twenty-zeros-reads-undecided-on-one-seed
kind: issue
title: Main red on one seed: a cylinder 100 m out, 20.4 zeros from tangency to a torus, reads undecided
status: open
opened: 2026-12-24
priority: P1
cost: M
---

## Finding

`crates/geom-brep/tests/torus_gap_near_tangent.rs`'s
`a_gap_of_twenty_zeros_reads_transverse_for_each_partner` draws its poses
from a new seed on every run and is in the fast set. On seed
`0xcb6a8e5f7e8c86d4`, effort 1, pose 45 is red at line 469: the reading is
undecided where the row wants transverse.

Reproduce, on main `05e52453b8`:
`CAD_FUZZ_SEED=0xcb6a8e5f7e8c86d4 CAD_FUZZ_EFFORT=1 cargo nextest run -p geom-brep --test all -E 'test(/a_gap_of_twenty_zeros/)'`.
It fails the same way at the default ε, at 1e-12 and at 1.37e-12, since
the row reads each pose at an ε of its own (1e-6 for this one).

The pose is a cylinder (radius 0.01396) against a torus (R 0.5738,
r 0.01394), 100 m from the origin, tilted 5.84e-3 rad off the core's
tangent, its true gap 2.04e-5. The two tubes are within 2.3e-5 of one
radius, so the pose is also near the coincident-tube case.

## Done when

Either the gap (`geom_brep::pair_section`'s `gap`) decides this pose, or
the row states which poses twenty zeros do not decide, and why.
