---
id: a-planes-chart-image-of-a-point-is-written-at-five-sites
kind: issue
title: a plane's chart image of a point (d·u_ref, d·v_ref) is written out at eight sites in injective.rs, with no shared reading
status: closed
opened: 2026-12-06
closed: 2026-12-24
priority: P4
cost: E
---


## Finding (embed/wedge-clears review, 2026-12-06)

`crates/topo/src/injective.rs` reads a point into a plane face's chart,
`((p − origin)·u_ref, (p − origin)·v_ref)`, inline at five sites:
`strip_rect` (an edge's ends), `present_plane` (its `chart` closure),
and three more corner and line readings (grep `dot(u_ref)`). None is a
function the others could call. One reading, `plane_chart(frame, p)`,
would serve all five; no behaviour changes.

## Count on embed/wedge-clears after the change of side (2026-12-15)

Eight sites, by enclosing function: `strip_rect`, `present_plane`,
`wall_paths`, `straight`, `present_plane_corner`, `chord_on`,
`corner_extreme` (a direction), and `chart_placement` (the change of
side's placement, which adds the eighth). The id keeps "five", the
count when the row was filed.

## Closed (2026-12-24, tracker clean-up): merged into `chord-on-place-and-the-harmonic-plane-map-chart-plane-points-off-the-one-spelling`

`chord-on-place-and-the-harmonic-plane-map-chart-plane-points-off-the-one-spelling` now carries this finding, its evidence and what its fix needs.
