---
id: the-mate-solve-reads-the-platform-atan2
kind: issue
title: The mate solve's two angle reads take the platform's atan2, not the kernel's libm door (D9)
status: open
opened: 2026-10-03
priority: P3
cost: E
---

Found by the MSOLVE-14 lane while making the solve generic.

## What

The coset fold solves two angles with `f64::atan2`, the platform's
libm: `candidate_rotation`'s two-axis reachability angle and
`clocking_about`'s free clocking (`crates/editor-core/src/mate/coset.rs`).
Every other transcendental in the kernel goes through `Real`, whose
`f64` `atan2` is the pure-Rust `libm` crate's, for D9's reason: a
system libm differs across platforms in the last ulp.

The two are not the same function. Measured on this box (glibc) over
twenty million random argument pairs in `[-1, 1]²` with a third of
each argument scaled by `1e-8`: 3,295,403 differ, by an ulp. So a solved
pose that reads either site is platform-dependent at `f64`.

## Why it was not changed in MSOLVE-14

The unit's fence is bit identity at `f64` with main. Moving to
`Real::atan2` would move a bit wherever the two disagree, so the unit
routes the angle through `SolveScalar::solve_atan2`. At `f64` that is
the platform's, as before. A dual's value channel reads the same one,
so the `Dual64` value channel stays the `f64` lane's bits, and its
tangent is the dual's own.

## What would close it

Make `f64`'s `solve_atan2` the `Real` one (libm). Then delete the
trait method, since every lane's would be `Real::atan2`. Re-baseline the
mate corpus fence
(`msolve14_run_scalar::a3_the_f64_solve_is_mains_bit_for_bit_on_the_mate_corpus`)
and any pose that moved, and say what moved.

## Released from the D10 hold (2026-10-08)

Nothing D10 changes gates this row, so it is open: SolveScalar::solve_atan2 for f64 is f64::atan2 in the coset construction; angle solving survives stage 3, so switching to Real::atan2 and re-baselining is kept work. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Re-read after stage 3 F (2026-10-18)

F retired both cited sites with the measured fold: `candidate_rotation`
and `clocking_about` are gone, and the fold is the structural meet
(`mate/coset.rs`'s `intersect`), which takes no angle. One read of
`SolveScalar::solve_atan2` is left: the spin chart's current angle
(`crates/editor-core/src/mate/value.rs`, `Chart::spin`), which a spin
value reads to turn the copy to its written angle. The work above stands
for that one site.

## The box lanes left the trait's branch rule (CHARTTAIL, 2026-11-20)

CHARTTAIL's `charttail/solve-atan2` deleted `Atan2Branch` and `SolveScalar::atan2_branch`. `Interval` and `Sym` implement `solve_atan2` as one call to `mate::solve::box_atan2`, the angle window's `geom::Azimuth` read (cut at `−1`, F31), and a dual over `Interval` reads it through its value channel (`analysis.rs`, `clearance.rs`).

Only `f64`, `Probe` and a dual over `f64` still read the platform `atan2`. If this row closes by moving `f64` onto `Real`, `f64` and `Probe` can read `box_atan2` too.

Weigh one thing first: at `f64` the spin is not read only through its sine and cosine. The gesture read-back quotes it (`mate/value.rs`, `Coord::Spin(None) => chart.spin(..)` over `Chart::<f64>`). Through `box_atan2` a read-back spin would leave `(−π, π]` for `(−1, τ − 1]`.

## The first half done by ONEROUND's system-libm unit (2026-12-04)

`f64`'s and `Probe`'s `solve_atan2` read `Real::atan2` (the pinned
`libm`) now, because `clippy.toml` disallows `f64::atan2` in every
library (`scripts/system_libm_census.py`). So every lane's `f64` value
channel is `libm`'s, and the `Sym` lane's value equals the `f64`
lane's. What is left of "What would close it" is the trait method
itself: deleting it moves `f64` and `Probe` onto `box_atan2`, which is
the read-back range question above.
