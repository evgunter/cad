one-exact-dyadic: your three messages reached me late, at 03:10Z, after I had built past your 01:40Z rulings. Head 6a6b14fe48.

THE RED ON cd561eb214: the test was wrong; `bounds()` was right.
- The row draws with a fresh seed on every pass, so the ε rows themselves played no part. Pass 2 and pass 3 each drew a counterexample.
- The failing assertion was the row's tightness claim, "at most two steps wide", not enclosure. Enclosure held both times.
  - `56650999087015318759145393326080778642·2^-1150` read [3.70435465896827e-309, 3.704354658968285e-309], 3 steps (CAD_FUZZ_SEED=0x88d9de13c806fa22).
  - `19082583331303211350805855609195913135·2^-1148`, 3 steps (0x6f5d372718d03833).
- Why three. Below the normal range each end rounds the scaled value to the nearest subnormal, then steps outward once. The lower end lands one or two steps below, the upper end mirrors it, so the width reaches 3. In the normal range it is 2.
  - Tightening `bounds()` would move mesh's reported `at` values: `HPoint::estimate` is the bounds' midpoint, and mesh has carried these same bounds since PR 9299. So I kept the bounds and corrected the claim to 2 steps in the normal range and 3 below it.
- Both seeds now pass, as does a 200-effort run. The first value is pinned as a deterministic row that asserts exactly 3 steps.

YOUR RULINGS, applied:
- B. I had already moved the test-only helpers and the rationals' decodes. They are restored, file for file, to their pre-move text in 6a6b14fe48: topo `segment_fuzz`, `cone_fuzz` and `the_fin_crown`; geom-core `blossom` tests, `certification_door_differential` and `tests/exact_q`; geom-brep `exact_q` and `polygon_orientation_rows`; geom `gauge_rows`; mesh `cert` tests.
  - Kept, as dyadic types: bvh `tests/ray.rs`'s i128 `Dyadic`, and geom `conic/polynomial_rows.rs`'s `Q`. Both are now `geom_core::exact::Dyadic`.
  - On `Q`: `to_f64_report` stays as that file's own reading. One of its rows asserts on that approximation (`ex <= fourth`, line ~174). I'll report that as a finding and leave its value unchanged.
- C. `of` answers `Option`, which you accepted. New rows:
  - `low_bit` on every class, with `None` for ±0, NaN and ±∞;
  - `Rat::of_f64` gains −∞ and −0.0;
  - `pow2` at both ends of its range and past them (0, and ∞);
  - one zero representation, with `of(±0)` returning `zero()`;
  - `gap` on a subnormal difference, which the old `to_f64` made 16× too large.
  - `gap`'s `(1 + 1e-12)` existed only to cover the truncation. It is gone, now that `gap` reads the bounds' upper end.
- Next: the orientation door as you ruled in A, the two items (line_side P3, and the helper-decodes P3), then the cost table.
