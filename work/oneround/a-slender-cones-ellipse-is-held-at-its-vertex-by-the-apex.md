---
id: a-slender-cones-ellipse-is-held-at-its-vertex-by-the-apex
kind: issue
title: A plane cutting a slender cone nearly along its wall stores its ellipse at the vertex by the apex
status: open
opened: 2026-12-23
---

Filed by ONEROUND's admission-floor unit (PR 9580), from its sweep of
where a carrier the kernel makes stores its point.

`plane_cone_section_read` (`crates/geom-brep/src/intersect.rs`) holds a
tilted ellipse on its arc at the vertex nearer the apex
(`ConeTilt::near_vertex`). On a slender cone, cut by a plane leaning a
little more than the wall does, that vertex stands as far off as the
apex: up to 860 km from a tank of radius 10 m tapering 0.1 mm over 10 m.
The session-box door asks it, so such a piece is refused for its
ellipse's anchor. The plane x cylinder arm holds its ellipse level with
the reach instead (`tilted_section_anchor`).

**It costs no body today.** Over 1,680 splits of ten such tanks (slopes
1.02 to 10 times the wall's, seven offsets, both leans) main at
`d110898afe` and this branch finish the same ones: 956 at eps 1e-9, 266 at
the least eps. Where the door names the anchor (259 and 392 of them), main
refuses the same piece a step later, its boundary not mapping onto its
wall or its edge missing its vertex by 1e-11 to 1e-10 m, the rounding of
coordinates that size.

**Holding it level with the reach was tried and taken back.** The
section's chart image and its certificate are tight because the
parameter starts at a vertex: five rows went red at 1e-9, among them
`focal_cone_a_drifted_slant_pair_reads_once` and
`the_envelope_covers_an_admitted_slant_error` (check
`EnvelopeTerm(FidelityU)`), and
`a_section_turned_at_interval_certifies_at_its_enclosures_width`.

## What would close it

The focal chart image reading a cone's ellipse from a general anchor as
tightly as from its vertex, and then the anchor held level with the reach
as on a cylinder; or a body found that main finishes and the door refuses,
which makes it urgent.
