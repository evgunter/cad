# Review 9238 r2 (delta read at 4bf16e6ba): probes and output

Reviewer scratch, wired into no suite. `review_9238_r2.rs` mounts as `pcurve_cache::review_9238` with `probe-hooks-r2.patch`; `oracle.py` is r1's (`../review-9238-r1/`).

- `zz_r2_near_parabola` (`CAD_FUZZ_SEED=0x9238 REVIEW_N=300000`), `zz_r2_far_centre` (`0x2`, 150000), `zz_r2_wide` (`0x77`, 150000), all at `CAD_TOLERANCE_EPS=1e-12`: minted cone-section images, certified; kept where the certified envelope is at least 0.2 ε.
- Judged by the oracle: every kept certificate with envelope at least 0.5 ε, and 4,000 drawn from the rest, per hunt (`results/*.res`, their cases in `*_pick.txt.gz`).
- `zz_r2_kinds`: a `Free`, an `Angle` (winding 1 and 0) and a degree-two `Along` slant on a cone, at `f64` and `Interval`.
- Mutants, by hand: `kepler`'s `q` as `(1 − β²)/den`; the heights' `.error` term dropped from `focal_cone_vertex_envelope`.
