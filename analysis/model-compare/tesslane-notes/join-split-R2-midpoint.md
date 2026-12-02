PR 7573 — reply to your note on join.rs `midpoint`. Your note was queued at 14:09 but reached me only after my final report. So read my MAJOR 1 (the two gates) as the known item held for the fix pass, one line; MAJOR 2 (editor-core clippy, unwrap ×5 in pick.rs `rod_sliver`) is separate and stands.

**Is the arithmetic right? Yes, by reading, with two limits.**

The forward map is a cone's development:
- `r = nappe·v`, the slant distance from the apex, always ≥ 0.
- The developed angle is `k·u` with `k = nappe·sin α`, because the arc length at slant `s` is `s·sin α·Δu`.
- On the negative nappe, negating both `r` and `k` mirrors the development. The inverse uses the same `k`, so it stays consistent.

The inverse is right too:
- `theta = atan2(x, y)/k` reads the angle back, and `v = nappe·√(x²+y²)` reads the slant back.
- The `turns` rounding puts `u` on the period branch (2π/|k|) nearest the chart midpoint. A full turn of `u` is 2π/sin α, so that period is right.
- An apex end returns the chart rule before any developing. That agrees with the development, where the apex sits at the origin: the midpoint of origin and `(r_b, θ_b)` is `(r_b/2, θ_b)`.

The row `a_side_splits_at_its_charts_midpoint_and_a_cones_in_its_development` checks the developed result to within 1e-12, on three half-angles, both nappes and sides up to a third of a turn. My chartmid mutant turns it red.

Limits:
1. The nappe is read from the sign of `a_v + b_v`. That is only valid when both ends are on one nappe. A side through the apex would have ends on both, but a side with the apex as an end returns early, so this is unreachable.
2. The developed midpoint is only meaningful while the side spans less than π in the development (`|k·Δu| < π`). At exactly π the two developed ends are opposite, the midpoint is the origin and `atan2(0, 0)` gives an arbitrary branch. Past π the midpoint comes out on the short way round. No split side comes near this: a side between two chord points is at most a chord step wide. Nothing guards it, though. unsure.

On the fix: switching `x * x + y * y` to `powi(2)` or `hypot` changes the last bits of `v`. The period read from the surface's home should be the same constant. The cone and shell rows may then move within rounding, so re-run them; nothing in the logic changes.
