---
id: a-circle-of-radius-1500-certifies-miss-on-two-true-roots-at-eps-1e-12
kind: issue
title: The ρ = 1500 conic × quadric sweep certifies Miss on two true roots at ε 1e-12 (seed 0x8b36961a61c3e5d1)
status: open
opened: 2026-11-27
priority: P1
cost: M
---


Found by the LATHE teapot lane on PR 7824's hosted CI (run 45998636509,
`test (kernel)`, the ε 1e-12 step, 2026-11-27). PR 7824 does not touch
`geom`, `geom-core` or `geom-brep`, so this is a counterexample the
varying-seed fuzzer drew, not something that PR caused.

## What

`geom_brep::curve_face::conic_quadric::in_band_sweep`
`a_circle_of_radius_1500_places_its_roots_within_the_zero_band` drew
one wrong answer at ε 1e-12:

```
1 wrong answers (reproduce with CAD_FUZZ_SEED=0x8b36961a61c3e5d1 CAD_FUZZ_EFFORT=1):
ε 1e-12, depth 6.335210560086177e-4, g 3.9456287479666026, b 4.713041627663133: Miss on 2 true roots
```

A certified `Miss` where the oracle has two true roots is a wrong
answer, not a refusal. That is why this is P1. The depth, 6.3e-4 m, is
far outside the band, so it is not a pose at the band's edge. The
related rows are closed:
`oneround/a-conics-point-is-evaluated-from-its-far-centre-not-its-vertex`
and `germ/the-half-angle-ladder-certifies-in-band-configurations`.

## Reproduce

`CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=0x8b36961a61c3e5d1 CAD_FUZZ_EFFORT=1 cargo nextest run -p geom-brep -E 'test(a_circle_of_radius_1500_places_its_roots_within_the_zero_band)'`

This reproduces locally with that command (2026-11-27). Once the cause is known, pin the pose as a deterministic row beside the
fix.

## 2026-11-29 — another seed, red on main (TANG's `tang/tangent-witness-limb2` lane)

`CAD_FUZZ_SEED=0x0ca449810f9ad01d CAD_FUZZ_EFFORT=1 CAD_TOLERANCE_EPS=1e-12`:
`ε 1e-12, depth 1.0959665506195634e-5, g 2.1044984463162293, b
1.5682690432295958: Miss on 2 true roots`. Replayed red on `origin/main`
(`a597476cc7`'s base) and on the lane's branch alike, so the lane's limb-2
changes do not reach it.

Another seed red on clean `origin/main` (2026-11-30, TANG PR 7880's CI): `CAD_FUZZ_SEED=0x6038ba4ccdc8fbcd`, depth 9.226e-3, g 1.0055, b 1.5693, Miss on 2 true roots.

Another seed (2026-12-01, GERM S3a's local run of `germ/sizes-s3a` at process ε 1e-6): `CAD_FUZZ_SEED=0x291ac36f7167dc59`, the row's ε 1e-12, depth 1.371e-7, g 3.7585, b 4.7127, Miss on 2 true roots. The lane's change to the row is its wall's radius fixture, which leaves the value as it was.

## A second seed, at the default ε (2026-12-04)

Drawn by PR 7985's hosted `test (kernel)` job 145235225458, in the
default-ε step, on head `8be908a119`:

```
1 wrong answers (reproduce with CAD_FUZZ_SEED=0x64c3d6bafbc359ef CAD_FUZZ_EFFORT=1):
ε 1e-12, depth 1.6244965221785528e-2, g 5.38307346395387, b 4.713072814284509: Miss on 2 true roots
```

The case's own ε is 1e-12 though the run's `CAD_TOLERANCE_EPS` is the
default: the sweep draws its ε. With the seed pinned and no
`CAD_TOLERANCE_EPS` set, it fails identically on PR 7985's head and on
its merge base with main, `6bdd724c44` (the same line, both trees, the
gate's build profile), so it is main's and not that PR's (which moves
the belly's `hypot` in geom-core):

`CAD_FUZZ_SEED=0x64c3d6bafbc359ef CAD_FUZZ_EFFORT=1 cargo nextest run -p geom-brep --lib --ignore-default-filter -E 'test(=curve_face::conic_quadric::in_band_sweep::a_circle_of_radius_1500_places_its_roots_within_the_zero_band)'`

Both seeds have `b` within 7e-4 of 3π/2 (4.71304, 4.71307), and a depth
far outside the band.

## A third seed, an undercount (ONEHOME, 2026-12-04)

PR 7609's kernel job (head `7ad4bb8fe4`, 2026-12-01, default ε) drew a third case at the case's own ε 1e-12. It is not a `Miss` but a short count: two roots certified where the oracle has four.

```
1 wrong answers (reproduce with CAD_FUZZ_SEED=0x2f0dae5d6bae9e19 CAD_FUZZ_EFFORT=1):
ε 1e-12, depth -8.566984563088813e-4, g 3.9094239255328156, b 1.5703877127042927: 2 certified, 4 true
```

It reproduces locally, identically with and without PR 7609's change (`Real::square_frame` answering `None`), so it is main's.

    CAD_FUZZ_SEED=0x2f0dae5d6bae9e19 CAD_FUZZ_EFFORT=1 cargo nextest run -p geom-brep --lib \
      -E 'test(=curve_face::conic_quadric::in_band_sweep::a_circle_of_radius_1500_places_its_roots_within_the_zero_band)'

Here `b` is within 4e-4 of π/2 (1.57039), not 3π/2, and the depth is again far outside the band. A certified count that omits two true roots is a wrong answer, the same as a certified `Miss`, so this draw adds to the case for raising the row to P0.


## The fuzz draw changed under this row's seeds (2026-12-05)

From ONEROUND's system-libm unit (PR 8258). `test_utils::fuzz::Rng::log_uniform`
reads `libm::pow(10, range(libm::log10(lo), libm::log10(hi)))` from that PR
on, where it read std's `powf`/`log10` (the system libm); about one draw in
ten changes in its last bit, so a recorded seed can draw another input than
it did. Each seed this row records was replayed with the row's test on main
at `f7619cccd` (before) and on PR 8258's fix head (after), at the default ε,
1e-6 and 1e-12 (a test that sets its own band reads it at every row), on
glibc 2.39; red/green before → after, and whether the output is the same:

- `a_circle_of_radius_1500_places_its_roots_within_the_zero_band`, `CAD_FUZZ_SEED=0x8b36961a61c3e5d1` (effort 1): default, 1e-6 and 1e-12: red → red, on a drawn depth that differs in its last digit (below).
- `a_circle_of_radius_1500_places_its_roots_within_the_zero_band`, `CAD_FUZZ_SEED=0x0ca449810f9ad01d` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.
- `a_circle_of_radius_1500_places_its_roots_within_the_zero_band`, `CAD_FUZZ_SEED=0x6038ba4ccdc8fbcd` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.
- `a_circle_of_radius_1500_places_its_roots_within_the_zero_band`, `CAD_FUZZ_SEED=0x291ac36f7167dc59` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.
- `a_circle_of_radius_1500_places_its_roots_within_the_zero_band`, `CAD_FUZZ_SEED=0x64c3d6bafbc359ef` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.
- `a_circle_of_radius_1500_places_its_roots_within_the_zero_band`, `CAD_FUZZ_SEED=0x2f0dae5d6bae9e19` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.

Where a seed is red on both sides on a different input, the input as
main drew it, before the change, so the counterexample survives it (and
what the PR's head draws instead):

- `0x8b36961a61c3e5d1` at 1e-12, before: `ε 1e-12, depth 6.335210560086177e-4, g 3.9456287479666026, b 4.713041627663133: Miss on 2 true roots`
  after: `ε 1e-12, depth 6.335210560086178e-4, g 3.9456287479666026, b 4.713041627663133: Miss on 2 true roots`

Another seed (2026-12-06, SPLICE PR 8579's fast-set probe 47716659786, default process ε): `CAD_FUZZ_SEED=0x6d782c1841c2038c CAD_FUZZ_EFFORT=1`, the row's ε 1e-12, depth 3.435e-4, g 5.6309, b 1.5703, Miss on 2 true roots. The PR does not touch `curve_face::conic_quadric`; not replayed on main.

## Another seed at 1e-12 (2026-12-07)

PR 8613's hosted CI on `57dafdda579` (run 47746366704, `test (kernel)`, the ε 1e-12 step): `CAD_FUZZ_SEED=0x0796f6bb0d2976dc CAD_FUZZ_EFFORT=1`, 1 wrong answer: `ε 1e-12, depth -9.57200665501609e-3, g 3.7862612794338864, b 4.712463974375736: 2 certified, 4 true`. The PR touches geom-brep only in its README and one test's spelling.

PR 9054's hosted CI on `a7969ae01c` (`test (kernel)`, the ε 1e-12 step): `CAD_FUZZ_SEED=0x1a04283bfc4c2204 CAD_FUZZ_EFFORT=1`, 1 wrong answer: `ε 1e-12, depth -1.3639188187204376e-3, g 3.90514183466179, b 4.71241110979647: 2 certified, 4 true`. It reproduces locally. `crates/geom-brep` and `crates/geom-core` are identical to main at that merge.

**A second seed (CONIC, 2026-12-13).** `CAD_FUZZ_SEED=0xbc168ac50543a2b0 CAD_FUZZ_EFFORT=1 CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p geom-brep -E 'test(/a_circle_of_radius_1500_places_its_roots_within_the_zero_band/)'`: `ε 1e-12, depth 2.1784933445153118e-8, g 2.3494254017315646, b 1.5699743303190836: Miss on 2 true roots`, identically on `origin/main` at d106173a8b and on `conic/polynomial` (PR 9150), found by that branch's local ε 1e-12 run.

Another seed, red on clean `origin/main` (2026-12-14, SCALAR PR 9245's CI run 49262186614): `CAD_FUZZ_SEED=0x7d6cccf9e7067c18 CAD_FUZZ_EFFORT=1` fails with "1 wrong answers" on a worktree at main's `60b1bd355`, the same as on the PR's head. That diff touches nothing under `geom-brep/src/curve_face`.

Another seed (2026-12-14, a reviewer's local `--profile ci -p mesh -p geom-brep` run on PR 8777's head `f4a4370abf`, which touches nothing under `curve_face`): `CAD_FUZZ_SEED=0x904a08fed16366a8 CAD_FUZZ_EFFORT=1`, 1 wrong answer: `ε 1e-12, depth -8.74758417952279e-4, g 5.678803372497672, b 4.712763206567: 2 certified, 4 true`. It reproduced on every replay there and passed on three fresh seeds; not replayed on main alone.

- 2026-12-19 — Seen again on PR 9570's CI (job 155458803149), seed
  `0x46487a4f73f7286f` at ε 1e-12, "Miss on 2 true roots" at depth 1.10e-6.
  NEARPOINT's cylinder lane replayed it (`CAD_TOLERANCE_EPS=1e-12
  CAD_FUZZ_SEED=0x46487a4f73f7286f CAD_FUZZ_EFFORT=1`) on main `59a5012296`
  and on that PR's head, failing identically on both.

## Read 2026-12-26 (nothing run)

What the drawn poses share, and where a wrong answer can come from now:

- `graze_point` (`conic_quadric/in_band_sweep.rs`) sets the direction from the
  circle's centre to the graze point to `normal·cos b + (normal × tangent)·sin b`.
  At `b` = π/2 or 3π/2 that is perpendicular to the wall's normal, so the
  circle's plane is parallel to the wall's tangent plane. The recorded seeds all
  have `b` near one of the two: the case is a circle lying nearly flat along
  the wall.
- `conic_quadric_roots` is now `#[cfg(test)]`, but both halves of it are the
  kernel's: `pose::pose`, and `conic_quadric_method`, which
  `curve_face/cross.rs` calls too. So a wrong answer in the row can still
  reach a crossing the kernel reads.
- A `Miss` can come from two places: the pose reading `Pose::Apart`, or the
  method finding no root. On a wall the method is either the first-harmonic
  door or, for `Formed::Ladder`, `conic_distance::walk`; the half-angle ladder
  is no longer what `conic_quadric_method` calls there.
- Next step: replay one `Miss` seed and one "2 certified, 4 true" seed on
  today's main, and print the pose each reads. The short count cannot be
  `Pose::Apart`, so it is the method's.
- The method on a wall changed after the last replay recorded here: at main
  `59a5012296` (2026-12-19) `conic_quadric.rs` still called
  `half_angle_roots_past` and held no `conic_distance`. So no seed in this row
  is known to be red or green against the present walk.
