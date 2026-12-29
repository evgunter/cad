---
id: an-arm-tangent-at-a-vertex-is-unread-where-its-slope-rounds-off-zero
kind: issue
title: A wall tangent to the read edge at a vertex is not read at order two where its slope there rounds to an enclosure that misses zero
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

`bends_onto_face` (`crates/topo/src/injective.rs`) reads a wall at order two: its height off the read edge is
at least `r·s + b·s²/2`, `r` its slope at the vertex and `b` the least of its bend, so it dips by at most
`r²/(2b)`, a depth decided within ε. Its first line returns `false` unless the enclosure of `r` holds zero.

`r` is a point value at the vertex with a tight enclosure. Where a wall is exactly tangent, `r` is its own
rounding, and the enclosure can miss zero on either side. The wall is then unread, at every depth.

**Printed** (2026-12-23), on `embedgate/merge-main-2` `4f42b28a51` with PR 9967's change and the probe
`embedgate/pinched-run-probe`: `a_split_through_a_hole_walls_strut_vertex_…`, phase 0, sweep −2π, z = 0,
"pinched at the far rim's antipode", sense −1. Both faces were `Local` at every depth.

| face | slope at the vertex | signed | bend | depth within ε |
|---|---|---|---|---|
| wall, an ellipse arc | [−1.7e-15, −1.7e-16] | negative | about 1 | yes |
| cap, a line | [2.4493e-16, 2.4493e-16] | positive | not printed by row | yes |

Its mirror poses, whose enclosures happen to hold zero, were read.

## It only refuses

The guard only ever returns `false`. Nor can such a rounding certify a wrong side at order one: a wall is
signed there by its slope over a whole piece from the vertex, enclosed outward, so one that bends across the
edge turns negative along the piece and is signed at none.

## Ruling (the EMBEDGATE orchestrator, 2026-12-23)

**Drop the guard and let the depth decide.** The rule is `crates/topo/README.md`'s ("A side is read at the
order of contact"): what the lower orders leave is zero only as well as the stored data is, the most by which
it can win is one distance, conceded within ε, and at second order that is the depth, the first derivative
left over squared over twice the least second. It asks for no slope whose enclosure holds zero. Admitting only
slopes "zero but for rounding" was turned down: it needs a bound on that rounding which nobody can state.

A slope that is positive throughout concedes nothing, since the height then never goes below zero.

## Where it is fixed

On `embedgate/gate`, by `f0d4150a6e` (2026-12-23), which reads the rate by its size whichever way it
points, with rows for a rate decided either way. **This row closes when the gate lands on main**, and needs no
fix of its own there.

## What it needs

- The rows of corners at a straight angle, and those of PR 10028, whose horns call the same function, run
  again.
- Must-refuse rows at a depth of 1.001 ε for a slope decided negative.

## Read 2026-12-26 (nothing run)

Has the gate's fix reached main? No. On current main `bends_onto_face`
(`crates/topo/src/injective.rs`) still begins with
`if enclosure_sign_as(rate, InjectiveRead::CornerDeparts).is_some() { return false; }`,
and its doc still says it is "Asked only where `rate` holds zero". So the row
stays open by its own closing condition. The guard sits in the one function,
so its four call sites in that file all inherit it. When the gate lands, that
doc sentence has to go with the guard.
