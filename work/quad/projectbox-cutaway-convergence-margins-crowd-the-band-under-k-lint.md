---
id: projectbox-cutaway-convergence-margins-crowd-the-band-under-k-lint
kind: issue
title: k-lint (dev-probe) flags projectbox_cutaway's props_quad_converged margins at 1e-9 and 1e-12 (eps-coupled headroom under 1.5e2·eps; one zero-classified near the coincidence threshold)
status: closed
opened: 2026-10-03
closed: 2026-12-24
priority: P3
cost: M
---


Found by the REACH lane `reach/lily-leaf-1e12`. Until that lane, the nightly
`k-lint (dev-probe)` row never reached its lint step: `scripts/k_probe_sweep.sh`
panicked in its 1e-12 demo pass (`lily-leaf-b-mass-exhausts-the-quadrature-budget-at-eps-1e-12` (REACH, closed by PR 3976)).
With the sweep exiting 0, `tools/k-lint` over the three fresh CSVs exits 2.
Most of its flags already have rows (`work/chart/chart-bound-outer-span-decides-a-poisoned-margin.md`,
`work/germ/circle-torus-root-slack-crowds-the-zero-band-at-1e-12.md`,
`work/cleave/lily-walls-curved-clearance-crowds-the-band-under-k-lint.md`); this is one that had none.
The flag is main's: the demo CSV built from `origin/main` 55ba6226 (whose
1e-6 and 1e-9 demo passes run) carries the same row.

## The flags

At 1e-9, six rows on `demo/projectbox_cutaway` (`props_quad_converged`):
margins 1.33e-7 and 9.91e-8 (eps-coupled headroom under 1.5e2·eps), and
3.86e-10 zero-classified within 10^2 of the coincidence threshold — each
twice, the cutaway building the same faces twice. At 1e-12, eight rows,
4.85e-11 to 1.32e-10, eps-coupled headroom under 1.5e2·eps. A face whose
convergence margin lands within a few band widths of the target is a
round that barely certified (or barely did not); which faces, and
whether the next round would have cleared them, is unmeasured.

## The same rule on `demo/lily` (CLEAVE, 2026-10-07)

The name flags on a second scene. A full `scripts/k_probe_sweep.sh` at
`origin/main` `1f27ea0881`, linted by `tools/k-lint`, gives two
`demo/lily` `props_quad_converged` rows at ε 1e-9: 3.613e-8 and
2.788e-8, ε-coupled headroom under 1.5e2·ε (1.5e-7), none at 1e-6 or
1e-12. The 2026-10-06 nightly (run 37460629022, head `d9bdfaf9`) read
3.626e-8 and 2.828e-8 on the same scene, so the headroom moved by
~1e-10 between those heads and the flags stayed. Which faces they are
is as unmeasured as the cutaway's.

## Rule 2's zero arm is a tally (Ev, PR 4567, 2026-10-10)

The zero-classified sample this row counts (3.86e-10 at 1e-9, twice on
main `f43f16b26`) no longer gates: rule 2's zero arm is tallied and
printed (`props_quad_converged: 2 … the margin uses 39% of eps here`),
built on `germ/klint-zero-arm-tally`. The eps-coupled headroom flags
(rule 4) still gate and are this row's subject.

Moved from QUADTAIL to QUAD on 2026-11-20, by `git mv`, when QUADTAIL merged into QUAD: QUADTAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one QUAD carries.

## Closed (2026-12-24, tracker clean-up): moot

`props_quad_converged` was retired on 2026-10-23, and k-lint's rule (4)
roster is empty since (`docs/K-REPORT.md`, "Retirement"): the target is
a resolution, a sizing is not recorded, and nothing mints the name. A
fresh sweep has no row that could raise these flags.
