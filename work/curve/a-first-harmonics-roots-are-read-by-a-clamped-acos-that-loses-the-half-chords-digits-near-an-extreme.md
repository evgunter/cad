---
id: a-first-harmonics-roots-are-read-by-a-clamped-acos-that-loses-the-half-chords-digits-near-an-extreme
kind: issue
title: Two readers solve a first harmonic's roots as φ ± acos(−k/A), which loses the half-chord's digits near an extreme
status: open
opened: 2026-12-13
priority: P3
cost: E
---



Filed by `conic/poly-topo` (PR 9144) at the CONIC orchestrator's direction (its review's S6).

Two readers still solve where a first harmonic `k + A·cos(θ − φ)` crosses zero as `φ ± acos(−k/A)`, clamped to `[−1, 1]`:

- `crates/sweep/src/blend/surgery.rs`, the arc clip about line 3982 (`let alpha = (-k / reach).max(-T::one()).min(T::one()).acos();`), with `k` read from `c.frame().origin()`. Sweep's ground (program `band` by territory); lane `conic/poly-sweep` moves the sweep readers onto the polynomial, so this is a seam with it.
- `crates/geom-brep/src/curve_face/conic_quadric.rs` about line 686 (`let spin = (T::zero() - k / r).max(-T::one()).min(T::one()).acos();`), on the deflated harmonic.

Near an extreme (`|k| → A`) `acos` reads the root from a difference of two terms of the swing's size and loses the half-chord's digits. PR 9144 moved `topo::shell`'s `cut_counting` off the same form onto `ConicPoly::roots_from`, with the extreme nearer zero read through `Conic::belly_along`; against a 60-digit oracle (the reviewer's `review_9144_oracle3.py` on `conic/review-9144`) that keeps the root to 4e-10 rad where the acos form misses by 1.4e-8 on a circle of radius 1e3 crossed 1e-8 rad from its crest. Each site here should read its roots the same way (`geom::crest_roots`, or the polynomial's `roots_from` where it holds one).
