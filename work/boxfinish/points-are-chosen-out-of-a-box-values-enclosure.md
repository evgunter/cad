---
id: points-are-chosen-out-of-a-box-values-enclosure
kind: issue
title: Kin of Real::chosen_point pick a point or re-enter an opaque from a box value's enclosure
status: parked
opened: 2026-12-06
priority: P2
cost: M
blocked_on: [the-anchors-choice-is-read-inside-the-slide-and-chosen-point-goes]
refs: [7835]
---


Found by the reach census (PR 7852). The reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`, 2026-12-06; read or swept, nothing built) holds the site lists with file and line (B-geom, B-topo).

`Real::chosen_point` is gone (PR 9047): its one caller,
`geom_brep::surface_anchored_at`, reads its place inside itself under
DL5.2's ratified place-row sentence (Ev on `[ev]` PR 7835), which is the
test each kin below is read against. About
twenty kin pick a point, or re-enter an opaque value, from a box
value's enclosure: `SolveScalar::quoted`; `projection_policy::mid`'s
Newton steps; `certify::admit_stored`; `general_chart_image`;
`pcurve_end`; `limb2_twin`; eleven `from_computed` re-entries;
`boundary_segments`; `interior_witness`; `spline_trim`'s midpoints.

Ev asked on PR 7835 whether a fixed place is a one-case fix for a
general issue; this is the general list. It is weighed with that PR's
answer: which of these are an iteration's seed (any point serves, the
enclosure is certified afterwards), and which read a place off a
value as PR 7835's caller does.

Signed: (BOXFINISH orchestrator)
