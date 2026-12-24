---
id: a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure
kind: issue
title: An edge lying within the band of its partner sphere over its whole span refuses its departure (tilted_sphere_pair δ 1e-4), where the uncharged tangent read a side
status: closed
opened: 2026-12-06
priority: P3
cost: M
closed: 2026-12-06
pr: 8579
---


Found by `review-curved-refuses-the-germ-plane-invariant-since-7920`'s lane (branch `splice/germ-plane-since-7920`), which reads a bound's side at a shared vertex by where it goes past the vertex (`geom_brep::curve_face::carrier_distance::departure`).

## What

`sweep`'s `tilted_sphere_pair::a_section_passing_near_a_pole_or_through_it_builds`, at δ = 1e-4 (default ε), refuses `Escalated { Coincidence(SectorSide) }` on `curve_face_departure`, margin 9.61e-9 in the band (1e-9, 1e-8). It built before.

The edge is a circle arc of 1.4e-4 rad (parameters 1.57066 → 1.57080), read against a sphere from its vertex. Its distance from the sphere, at tenths of its span from the vertex: 0, 9.6e-11, 3.8e-10, 8.6e-10, 1.5e-9, 2.4e-9, 3.5e-9, 4.7e-9, 6.1e-9, 7.8e-9, 9.61e-9. So the whole edge stays inside the band. No point of it is decided off the sphere, and the run reading cannot certify it on the sphere either. The tangent-plane reading this replaced decided a side from the arc's first-order departure at its reach. That was a guess the row survived: the edge never stands clear of the sphere by the band.

## Closed: the refusal is right

Main built this row on a guess. Its first-order tangent read a side off a bound that never stands clear of the sphere by the band. The ratified end rule (C5, `crates/geom-brep/README.md`) joins to an end only a run decided *on* the partner. A run that stays in the band's gray zone, `(ε, Kε)`, is neither decided on nor decided off, so the bound has no side the band resolves, and the typed refusal (`Coincidence(SectorSide)`, with the recourse to tighten the tolerance) is the honest answer. Both designers weighing it agreed.

The row moved with the PR that read sides by departure. `tilted_sphere_pair::a_section_passing_near_a_pole_or_through_it_builds` now expects that refusal at δ 1e-4 at ε 1e-9. At ε 1e-6 the edge lies within the zero band, and at 1e-12 it is far past the band.

- 2026-12-07 — **Evidence (TESSLANE, PR 8331): four mesh rows now wait on this refusal.** A ball of radius 0.01 whose circle passes 1e-5 rad from the unit ball's pole refuses every op at ε 1e-9 (`Coincidence(SectorSide, Moot)`, margin 4.9997e-9, predicate `curve_face_departure`), against the whole ball and against the ball trimmed at x ≥ 0.9; so does the tilted pair at d 1e-4 unspun. `sweep`'s `spheres_crossing_off_every_edge` (three rows) and `mesh::chords`' `near_a_pole_the_count_grows_as_the_log_of_the_distance` pin those cells as this refusal and stand their meshing down loudly. At ε 1e-12 all twelve cells build and mesh closed. If the refusal is ever narrowed, those pins go red and the meshing assertions beside them (the 1e-3 and 1e-7 poses keep theirs) are what to restore.
- 2026-12-07 — **Evidence (HELDRECORDS `pi-seam-main-red`): the capped tube turned `√(R·escalate)` refuses alike.** `sweep`'s `the_sphere_capped_tube_turned_within_a_hair_of_aligned` builds no longer at `apart = ±√(R·escalate)`: ∪ refuses both orders `Coincidence(SectorSide, Moot)` on `curve_face_departure`, margin `escalate/2` at every ε (bisected to this PR). The row pins that refusal (`Expect::Departure`). ∖ and ∩ still part the pair there, filed as `the-turned-capped-tubes-union-refuses-a-ruling-side-its-subtract-and-intersect-part`. If the refusal is narrowed, that pin goes red too.

## Corrected (2026-12-24, SECTARMS, PR 10478): the bound was a divider, not an edge

The arc over parameters 1.57066 to 1.57080 is no edge of either ball. It is
the section of the unit ball's face by a corner's divider
(`crates/topo/src/boolean/sectors.rs`, `section_span`), at the pole, where
the meridian's last piece is 1.4e-4 long and the corner is cut square to
it. The kernel chose that direction, and its side of the partner ball says
nothing about the model. The refusal of an *edge* in band over its whole
span stands as ruled above; this pose never held one.

The corner is now cut clear of the partner (`topo::star::place`), and the
pose builds under every op at its closed form. The pins this row names in
`tilted_sphere_pair`, `spheres_crossing_off_every_edge` and `mesh::chords`
are gone, and the meshing assertions beside them are restored. The capped
tube's pin (`Expect::Departure`) is unchanged.
