---
id: main-red-the-square-wall-search-runs-out-of-gap-cells-on-a-pipe-along-the-cores-tangent
kind: issue
title: Main red at a seed (slow set): the square-wall search runs out of gap cells on a pipe along the core's tangent
status: open
opened: 2026-12-25
priority: P2
cost: M
---


`topo`'s
`boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
(slow set, a random search) reports two mismatches at one seed:

    CAD_FUZZ_SEED=0x64dd4095bcbcf518 CAD_FUZZ_EFFORT=1 cargo nextest run -p topo --ignore-default-filter \
      -E 'test(=boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section)'

Drawn by the hosted slow set on PR 10706, whose diff does not touch the
section certificate, and replayed on clean main `703781cfcc` by the SECTARMS
orchestrator with the same two mismatches.

The pose, at the default ε 1e-9: a torus of R 4.189072705620713 and
r 1.8393109818343563 against a cylinder at (e, z0, rc) =
(4.189072711591879, -6.762659325647599e-9, 1.8393109818343563), tilt
1.163513884530308e-12. The pipe has the tube's own radius and lies along the
core's tangent, 6 to 7 ε off exact.

Both operand orders end in `Spent(RanOut)` on `gap_cells`, whose cap is 16,384
(`GAP_CELLS`, `crates/geom-brep/src/pair_section/gap.rs`), and the search
counts a spent budget as "not classified". A near-coincidence along the whole
tube may well need more cells than any cap allows, in which case the refusal
is right and the search's expectation is wrong. Not diagnosed.

Other causes behind the same test:
`the-square-wall-arm-reads-a-tangent-past-the-reach-its-row-allows-at-1e-12`
and `section-cert-square-wall-reads-its-trace-beside-the-square-tilt`
(`work/germ/`), and the closed
`main-red-the-square-wall-arm-search-mismatches-the-traced-section-at-a-seed`,
a strip crossing at a tube circle's top.

## Done when

The test is green at that seed.

2026-12-26 (SECTARMS, PR 11649's head `887b7a474b`, which touches no torus
code): the same family runs out of the same 16384 gap cells at
`CAD_FUZZ_SEED=0xf758df92580fe65a CAD_FUZZ_EFFORT=1`, 20 s. Its reviewer met the
test red at `0x8846baf9112c59ab`, not read further.

## 2027-01-02, at the least ε (IMPORTGATE)

Two seeds more, effort 1, each on a pipe along the core's tangent and the same on main `00023a7daf5` and
on `f4e1aa9ab2c`, the main before PR 12424: `0x897e4271fc54dbba` (1e-9, 1e-6 and 1.37e-12) and `0x525bc3fc70c4ca20` (1e-9 and
1.37e-12, green at 1e-6).
