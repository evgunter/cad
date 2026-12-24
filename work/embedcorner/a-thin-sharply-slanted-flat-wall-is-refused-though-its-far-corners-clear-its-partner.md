---
id: a-thin-sharply-slanted-flat-wall-is-refused-though-its-far-corners-clear-its-partner
kind: issue
title: A thin flat wall whose side edges leave its shared edge at a sharp slant is refused, though its far corners clear the partner's plane: the departure is held at the slanted edges' sine over the pair's run
status: open
opened: 2026-12-24
priority: P3
---


## Finding

Seven valid bodies are refused at the at-rest gate (`fa3f767035`, with PRs
10399 and 10464 in). All are cases of `boolean::offer_rows`, run by
`every_offered_tolerance_passes_just_below_it`, whose verdict does not
show it. Each pair shares one straight edge, and every other corner of the
wall clears the partner's plane, on one side.

The wall is a parallelogram. Its 1 m side edges leave the shared edge at 5°
or 20°, so it runs only 0.087 m or 0.342 m square to that edge.
`flat_walls_part` holds the least sine any of its edges leaves the plane at,
over that run. A side edge rises the far corner's height over a whole metre.

| case | ε | far corner | planes' sine × run | least sine × run (past 10ε passes) | reach |
|---|---|---|---|---|---|
| `flat_wedge_sunk_at_20_degrees` | 1.539e-11 | 11.1ε | 11.1ε | 3.80ε | 90 mm |
| `flat_wedge_sunk_at_5_degrees` | 3.9213e-12 | 11.1ε | 11.1ε | 0.97ε | 90 mm |
| `flat_wedge_sunk_at_5_degrees` | 3.9213e-13 | 111ε | 111ε | 9.69ε | 9 mm |
| `wedge_tilted_into_a_block_subtract` | 4.3137e-11 | 11.1ε | 11.1ε | 0.97ε | 90 mm |
| `wedge_tilted_into_a_block_subtract` | 4.3137e-12 | 111ε | 111ε | 9.69ε | 9 mm |
| `wedge_tilted_into_a_block_intersect` | 4.3137e-11 | 11.1ε | 11.1ε | 0.97ε | 90 mm |
| `wedge_tilted_into_a_block_intersect` | 4.3137e-12 | 111ε | 111ε | 9.69ε | 9 mm |

The first five refuse `Budget(Pairs)`, the last two `OpensWithinBand` at a
vertex. The reach is how far along the side edge the wall may meet the plane
with ε of play at the shared edge's end.

## What was weighed

- **The pair's run as the lever**, as now. The face itself is clear; what is
  uncertain is a stretch beside the vertex, and it is refused. Kept (EMBEDGATE,
  2026-12-24).
- **Each side edge's own length.** It would pass all seven, and concede up to
  a tenth of that edge because the edge is long.

Two ways out were tried on paper, and neither is one:

- **A plane turned about the shared edge at each end.** A separator has to
  hold the shared edge, so it can only turn about it. In the two
  `…_intersect` pairs both faces lie over one side of the edge, so it has to
  stand between them. Turning it off the partner's plane toward the wall only
  lowers the wall's sine. In the other five the partner surrounds the wall's
  footprint, so its part at each end reaches onto the wall's side of any plane
  turned far enough to help. Cut off, that part lies along the wall's side
  edge, where the gap is the same shallow one.
- **Certifying only the cells past the reach, and leaving the rest to the
  corner's own reading.** That reading holds the same axis over the same run,
  so the refusal moves to the corner's cells.
