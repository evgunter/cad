---
id: a-gap-of-twenty-zeros-on-a-thin-torus-reads-undecided-at-1e-6
kind: issue
title: A torus and a cylinder twenty ε apart read undecided at 1e-6 on one seed of the near-tangent fuzz
status: open
opened: 2026-12-24
priority: P2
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

## Measured (2026-12-25, GREEN lane A): one class, about one run in 3,000

Raised from P3 to P2: the row is in the fast set and draws a fresh seed on
every run, so the class reds a PR's gate now and then. Three seeds are
recorded, and all three are red on main `24bc50b194e` the same way, at ε
1e-6: this row's `0x504d707845562cb5`, `0xcb6a8e5f7e8c86d4` and
`0x51934d1c1d5b3100` (GREEN's two rows, closed into this one). They are one
class: a cylinder whose radius is within about 0.1% of the torus's tube
radius, its true gap just over 20ε. 3,300 fresh seeds at
`CAD_FUZZ_EFFORT=1` on the same build drew none (0 of 3,300), so a run meets
the class about once in 3,000 or less. An ε pin cannot hold a seed, so GREEN
leaves the choice here: the gap decides the class, or the row says which
poses twenty zeros do not decide, and why.

2026-12-25: a torus and a cone read undecided too, on the seed `0x9f6a0e069eb1232d`
at effort 1 (pose 20 of the row, kind 2, at ε 1e-6, 0 m out, tilt 0.036), on main
`0c655141f8` and on PR 10814's `673b9dbd67`.

## Read 2026-12-26 (nothing run)

Question: which stop does the `None` stand for, and is the cone's seed the same class? Neither is shown by what is recorded.
- The test's `read` (`crates/geom-brep/tests/torus_gap_near_tangent.rs`) turns two refusals into one `None`: a gap undecided at the walk's floor, and the walk's cell cap spent (`GapRefusal::Undecided` and `GapRefusal::Spent`, `Sweep::run` in `pair_section/gap.rs`). The cap is `GAP_CELLS`, 2^14 cells. These call for different fixes, and the red's message does not say which it was.
- For the cylinder seeds, the level that is met is the difference of the radii. At pose 45 it is about 3e-5, so the core passes within some 1e-5 of the cylinder's axis. There `Sweep::cell` likely has no Taylor bound until its cells are finer than that distance, and clears on `D ± reach` alone.
- The cone's seed is not that class: a cone is its own spine, and its levels are both the torus's `r` (module docs of `gap.rs`), so no small difference of radii enters. "One class" covers the three cylinder seeds only.

Next step: print the refusal for one cylinder seed and for the cone's.

## 2026-12-26 (from SECTARMS): two tori, on the other fuzz row

`no_pose_beside_a_tangency_reads_a_side_its_gap_contradicts`, in the same file,
is red on `CAD_FUZZ_SEED=0x2775e13d279b3716 CAD_FUZZ_EFFORT=1`, drawn in a run
over main `c870849d76b` and replayed at `CAD_TOLERANCE_EPS` 1e-9 and 1.37e-12.
Pose 19 (kind 1, at ε 1e-6, 100 m out, tilt 4.8e-3) is two tori of tube radii
0.0084033 and 0.0084153, so within 0.15% of each other, with a true gap of
1.0886e-5. It reads `None`, where the row wants every gap past 1.01 of the
band's outer edge decided. Which refusal the `None` stands for was not read.
