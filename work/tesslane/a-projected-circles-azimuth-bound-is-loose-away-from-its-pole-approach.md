---
id: a-projected-circles-azimuth-bound-is-loose-away-from-its-pole-approach
kind: issue
title: a projected circle's azimuth speed bound reads its full speed over its least lever, loose by about x/d away from its approach to a pole
status: closed
opened: 2026-12-05
closed: 2026-12-24
priority: P2
---


Found by PR 8331's review (TESSLANE, branch `tesslane/near-pole-circle`, MAJOR 1).

**Measured.** `geom_brep::Pcurve::speed_bound` reads a projected conic's azimuth speed over a piece as `|C′|max / ρ_min`: the conic's whole speed (the Gram bound, the same on every piece) over its least distance from the axis on the piece (`pcurve_cache/speed.rs`, `projected_speeds`, `conic_speed` and the conic's levers). A circle passing a pole at distance `d` crosses the axis at its full speed only at the approach; a parameter distance `x` away it moves mostly radially, and its azimuth turns at about `d·|C′|/ρ²`. So away from the approach the bound stands about `x/d` above the true rate.
- On the tilted pair of `sweep`'s `tilted_sphere_pair` (`mesh`'s `chords::tests::tilted_pair`), the leaves of the chord schedule's search read count / floor (the floor is the chart displacement, the true turn over the step) at 20 to 800.
- The least partition under the bound is the log-shaped chain `chords::tests::near_a_pole_the_count_grows_as_the_log_of_the_distance` holds: +64 to +68 chords a decade of `d` at δ 10⁻² (its busiest edge holds 144, 212, 276, 344 and 412 chords at `d` 10⁻² to 10⁻⁶). The true turn (about 2π over the arc) asks some 50 to 60 at any `d`.
- So the schedule carries about `log(1/d)` times the chords the true turn needs: at δ 10⁻⁴, 3,828 (d 10⁻⁵) and 4,557 (d 10⁻⁶) where a bound tight to the true turn asks about 300.

**What it costs.** Chords, not soundness: every chord keeps the rule. The search's work is bounded (`schedule::MAX_PIECE_ASKS`, best first) and the counts stay in the thousands to δ 10⁻⁶, so nothing refuses for it.

**What a tight bound would read.** The azimuth's own rate rather than the whole speed over the lever: `|u′| = |(C − c)⊥ × C′| / ρ²` with `⊥` the component across the axis, bounded over a piece by an upper bound on the across-axis moment `|(C − c)⊥ × C′|` over a lower bound on `ρ²`. For a circle that moment is a closed-form trigonometric polynomial in `t`, so its sup over a piece reads as a harmonic's does.

Not built: the ground is PR 8033's (`speed.rs`), and the unit that found it ships without it.

## Closed (2026-12-24, tracker clean-up): merged into `a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed`

Both are the lever form of `speed::projected_speeds`, on a conic and on a spline, and one tighter bound per chart serves both.
