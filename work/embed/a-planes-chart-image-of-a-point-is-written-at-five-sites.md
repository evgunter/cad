---
id: a-planes-chart-image-of-a-point-is-written-at-five-sites
kind: issue
title: a plane's chart image of a point (d·u_ref, d·v_ref) is written out at five sites in injective.rs, with no shared reading
status: open
opened: 2026-12-06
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
