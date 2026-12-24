---
id: a-slender-cones-ellipse-is-held-at-its-vertex-by-the-apex
kind: issue
title: A plane cutting a slender cone nearly along its wall stores its ellipse at the vertex by the apex
status: open
opened: 2026-12-23
priority: P2
cost: M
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

**Where it stands, by a reader's arithmetic** (PR 9580, delta read 2,
`7ccd20cb`). For a cone of radius `r` at the piece and half-angle `α`, cut
by a plane leaning `θ > α` from the axis, the vertex is `r/(θ + α)` up the
axis. It passes a bound `B` only where the apex stands more than `2B` off
and `α < θ < r/B − α`: a cut within about 1e-6 rad of a generator at the
731 km of ε = 1e-9, by the other reader (`a872c582`). At the site, the
section asked at a ball of radius `2r + 10` about the piece:

| ε | radius | apex off | lean | the door |
|---|---|---|---|---|
| 1e-9 | 10 m | 2,000 km | 7e-6 rad | refuses, 102 km past |
| 1e-9 | 10 m | 1,000 km | 1.5e-5 rad | admits |
| 1.37e-12 | 0.5 m | 2,500 m | 2.5e-4 rad | refuses, 109 m past |
| 1.37e-12 | 5 m | 5,000 m | 3e-3 rad | refuses, 248 m past |
| 1.37e-12 | 0.5 m | 1,250 m | 5e-4 rad | admits |

**Neither reader built a body that reaches it.** One tried 26 leaning cuts
(13 poses, intersect and subtract, both ε, vertices from 227 m to 1,667 km
off): each was refused before this door, not compared with main. The other
cut the tank, the tube and the column thirteen ways each: every outcome is
the same with the door off.

**Beside it, two equal cylinders' ellipse**
(`crates/geom-brep/src/pair_section/cylinders.rs`) is held at its centre,
the axes' crossing, with a larger semi-axis of `r/sin(φ/2)` at a crossing
angle `φ`. Two rods of radius 1 m pass the least ε's 1,002 m under about
2 mrad by the semi-axis alone, and 731 km at 1e-9 under about 3 µrad. The
probe of crossing rods (`analysis/oneround/admission-floor/COUNT.md`) found
none that main builds and the door refuses, at angles from 1e-6 to 0.5; it
was not aimed at that angle and radius.

## What would close it

The focal chart image reading a cone's ellipse from a general anchor as
tightly as from its vertex, and then the anchor held level with the reach
as on a cylinder; or a body found that main finishes and the door refuses,
which makes it urgent.
