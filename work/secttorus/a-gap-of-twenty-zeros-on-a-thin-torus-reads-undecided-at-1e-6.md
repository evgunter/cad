---
id: a-gap-of-twenty-zeros-on-a-thin-torus-reads-undecided-at-1e-6
kind: issue
title: A torus and a cylinder twenty ε apart read undecided at 1e-6 on one seed of the near-tangent fuzz
status: open
opened: 2026-12-24
priority: P3
cost: M
---


`torus_gap_near_tangent::a_gap_of_twenty_zeros_reads_transverse_for_each_partner`
(`crates/geom-brep/tests/torus_gap_near_tangent.rs`) is red at ε 1e-6 with
`CAD_FUZZ_SEED=0x504d707845562cb5 CAD_FUZZ_EFFORT=1`: pose 45, a torus of
radii 0.48683 and 0.02750 and a cylinder of radius 0.02753 whose true gap is
2.04e-5, reads `None` where the row asks `Some(false)`. It is red on main at
1e9c60aa11 with the same seed.

The answer is not wrong: nothing is decided. What is open is whether the
reading should decide a gap twenty times the band on so thin a tube, or the
row should ask less there.
