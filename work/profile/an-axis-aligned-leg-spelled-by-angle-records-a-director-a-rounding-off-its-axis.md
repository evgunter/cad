---
id: an-axis-aligned-leg-spelled-by-angle-records-a-director-a-rounding-off-its-axis
kind: issue
title: An axis-aligned leg spelled by angle records UnitVec2::of_angle(θ), a rounding off its axis ((6.1e-17, 1) at π/2), where a minted director was the axis
status: open
opened: 2026-12-13
cost: E
priority: P3
---

The `angle` verb records `UnitVec2::of_angle(θ)` as the leg's director
(`crates/profile/src/path/program.rs:858` and `:889`, through
`PartialPath::director`), and `of_angle` is `(cos θ, sin θ)` of one
`sin_cos` (`crates/geom-core/src/linalg/unit_vec2.rs:160`). At `f64`,
`π/2` is not the axis's angle, so a leg authored `.angle(π/2)` records
`(6.123e-17, 1)`, and `.angle(π)` records `(−1, 1.22e-16)`. A director
minted from the leg's two vertices (`UnitVec2::normalized` of an
axis-aligned chord) is the axis exactly.

Since `boxfinish/fillet-radials` (PR 9119) the line×line fillet reads
its run in's recorded director: its radials are that director turned,
and its tangent points are the corner moved along it. So the residue
reaches stored geometry: on the rounded square of
`crates/profile/tests/recorded_directions.rs` a fillet's radial is
`(1, −6.1e-17)`, and in `fillet_stored_tangency`'s corpus
(`shared coverage corpus 3`) a tangent point's x is `3.06e-17` where it
was `0.0` (the corpus golden re-derived in that PR says so). Nothing
reads it as an error; it is a rounding of the authored angle, carried
faithfully.

Whether `of_angle` at an angle that is a multiple of `π/2` to the
rounding should give the axis is the question: an exact-axis spelling
(`UnitVec2::exact_x_sensed` and its kin exist) chosen where `θ` is
that multiple at `f64` would make the recorded director, the fillet's
radials and its tangent points exact on axis-aligned legs. Over a box
`θ` is an interval and no such choice is decided. Ruled "named and
filed" in BOXFINISH's review of fillet-radials (item C2).

**2026-12-24, tracker clean-up.** Banded P3, cost E: a rounding nothing reads as an error.
