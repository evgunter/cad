---
id: main-red-spiric-arc-interval-fuzz-sets-aside-31-of-44-rays
kind: issue
title: main-red (ε 1e-6): topo's splitting::spiric_arc::fuzz::random_arcs_at_interval sets aside 31 of 44 rays at seed 0xeae65a327c6e4602
status: closed
opened: 2026-11-23
priority: P1
cost: M
closed: 2027-01-02
pr: 12486
---

Found by LATHE's `lathe/skin-sub-arc-walls` on PR 7478's gate (run 45189986017, `test (kernel)`, the ε 1e-6 leg), and reproduced on `main`.

## Measured

    CAD_FUZZ_SEED=0xeae65a327c6e4602 CAD_TOLERANCE_EPS=1e-6 \
      cargo nextest run -p topo -E 'test(=splitting::spiric_arc::fuzz::random_arcs_at_interval)'

On `origin/main` at `e0f688549b` (local debug build) it fails as on the PR:

    panicked at crates/topo/src/splitting/spiric_arc/fuzz.rs:409:5:
    Interval: 31 of 44 rays set aside

The PR changes nothing under `crates/topo` against its merge base, and the fuzzer builds tori, not lofts. The seed is CI's (`effort=1`), drawn per run, so other runs pass and this is intermittent on `main`.

## Lead

The last change under `crates/topo/src/splitting/spiric_arc/` is GERM's `fef5755439` (2026-11-23, "review fix pass: P ∩ Q read in the spiric's plane with its rounding metered; a near miss in the band refuses; … witnesses for … the fuzz"). A near miss that now refuses in band would raise the set-aside count at the interval scalar. Not bisected.

## Owed (GERM)

Bisect at this seed. Either the rays set aside are honest refusals and the fuzz's bound on them is wrong at the interval scalar, or the read refuses where it should decide; fix whichever, and pin this seed as a fixture (`test_utils::fuzz::pinned_sweep`).


## Read 2026-12-26 (nothing run)

- The assertion this row quotes (`Interval: 31 of 44 rays set aside`) is no
  longer in the code. The fuzz moved to `crates/topo/src/spiric_arc/fuzz.rs`,
  and its ceiling is now `clear_abandoned * 3 <= clear_asked`, over the clear
  rays alone (the clearance is `√(ε·R)`-scaled, per the doc there).
- That is the repair recorded in the closed sibling
  `main-red-spiric-arc-interval-fuzz-fails-at-1e-6-on-seed-0x139cdf42d954efca`,
  which traced the set-aside rays to the documented band of
  `line_torus_roots`. It names two other seeds, not this one.
- So this row is likely the same failure and already repaired. Seed
  `0xeae65a327c6e4602` is not named in that file.
- Next step: one replay of the seed at ε 1e-6 at the new path, then close.

## Closed 2027-01-02

A line's crossings of a torus are now read on the line's own distance to the
tube (`crates/geom-brep/src/curve_face/torus_turns.rs`): the places where it
turns, three at most, and the side of the tube at each, a decided length. No
quartic is formed.
At this row's seed, at ε 1e-6, 4 of the 44 rays are set aside, where 31 were. The
rays were refused by the quartic's wide band, and the ceiling had been put right
before (`main-red-spiric-arc-interval-fuzz-fails-at-1e-6-on-seed-0x139cdf42d954efca`).
