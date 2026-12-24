---
id: the-forced-ladder-fuzz-row-is-red-at-seed-0x7d7430277ef8ff75
kind: issue
title: the_forced_ladder_contradicts_no_oracle is red at seed 0x7d7430277ef8ff75 (a count on an extreme in the zero band)
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

Found by the ONEROUND delta review of PR 9825 (`review/PR-9825/delta-2.md`,
n5, on `oneround/review-main-reds-aeff7ab9`).

`geom-brep` `curve_face::conic_quadric::ladder_lane_fuzz::the_forced_ladder_contradicts_no_oracle`
(`crates/geom-brep/src/curve_face/conic_quadric/ladder_lane_fuzz.rs:233`)
failed in 2 of about 190 runs with varying seeds. Seed
`0x7d7430277ef8ff75` fails it on PR 9825's head and alike with main's
walk of an end run switched in, so it is main's, not that PR's: "a count
on an extreme in the zero band", radius 80.2, at ε 1e-12. No item named
it.

## Reproduce

`CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=0x7d7430277ef8ff75 cargo nextest run --profile ci -p geom-brep -E 'test(the_forced_ladder_contradicts_no_oracle)'`
