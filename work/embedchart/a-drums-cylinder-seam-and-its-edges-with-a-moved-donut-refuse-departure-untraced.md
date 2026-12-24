---
id: a-drums-cylinder-seam-and-its-edges-with-a-moved-donut-refuse-departure-untraced
kind: issue
title: A drum joined to a moved donut refuses Departure where its rim pierces the tube: the torus face's reflex corner of two section rows is read by no corner
status: open
opened: 2026-12-23
priority: P2
---

## Finding

From the torus-line lane (2026-12-23, f64, ε 1e-9), on
`germ_torus_components::a_drum_against_a_moved_donut_passes_the_germ_mint`,
on main with PRs 9967, 9971 and 10029 and the obtuse-corner change. Of the
11 bodies the test reaches in 15 minutes, 8 are `Embedded` and three refuse
`Uncertified`, `Departure`. **None of the pairs is traced**: what is below is
the walk's own count, asked pair by pair.

Two bodies of 8 faces refuse on the same three kinds, with equal counts:

| pair | faces | shared | splits | certified |
|---|---|---|---|---|
| `3v1`, `4v1` | cylinder, cylinder | edge 7v1 | 184 | 49 |
| `9v3`, `11v3` | plane, torus | edge 15v5 | 699 | 66 |
| `4v1`, `11v3` | cylinder, torus | edge 13v3 | 134 | 18 |

On the other body they are `1v9`, `11v1` at 21v3; `2v5`, `6v3` at 9v3; and
`1v9`, `2v5` at 10v3. The first pair is the drum's one cylinder either side
of its own seam.

A third body, of 12 faces, refuses on two torus/torus pairs: `4v3`, `14v1` at
vertex 25v3 (211 splits) and `10v9`, `12v1` at vertex 27v3 (290).

## What is next

The last cells of each pair: which presentation each face has there, and
what the corner is. The torus/torus pairs may be one of the two kinds
already filed for such pairs, a seam of two shared edges or an extent that
spills over its seam; that is not checked.

## Traced (2026-12-24)

On main at `99f141d992` or later with PRs 10151 and 10383 in, f64, ε 1e-9,
depth 40, 65,536 pairs. All twelve unions (six placements, both orders) were
asked. **Ten are `Embedded` whole; only placement 3 still refuses, in both
orders**, on two of its three pairs.

- **The drum's own seam** (`3v1`, `4v1`) and **placement 5's two torus pairs**
  are freed by PR 10207: with its reading switched off they refuse again, and
  with it on they do not. They were a section spline stored ending past its
  seam.
- **The two left have one cause**: the torus face's reflex corner of two
  section rows, at the two points where the drum's rim pierces the donut.

At `10v1` and `12v1` the torus, the drum's wall and its cap `z = 1` meet. Both
of the torus face's edges there are section splines (`13v3` or `20v1` with the
wall, `15v5` with the cap), so both are projected rows, neither a coordinate
line nor a wall image. The drum is convex there, so the face keeps the outside:

| vertex | the torus face's angle | with the cap | with the wall |
|---|---|---|---|
| `10v1` | 303.64 degrees | partner's corner 50.5, shared `15v5` | 29.4, shared `13v3` |
| `12v1` | 251.98 degrees | 115.2, shared `15v5` | 43.5, shared `20v1` |

- **`9v3` (the cap), `11v3`**: the cells split to the floor at both vertices.
  The cap reads its shared row and runs on through the vertex. The torus reads
  `Structural` at `10v1` and `Local` at `12v1`, at every depth.
- **`4v1` (the wall), `11v3`**: refused at a coarse cell holding `10v1`, as two
  parts stuck at one vertex. The wall reads its shared row alone, and the torus
  is `Structural` there. Its other vertices were not reached.

**Which readings decline.** The curve alone, since the next edge leaves onto
its far side. The notch (`present_notch`) needs the shared edge to go on past
the vertex, and a projected row has no form there: its spline's domain is the
edge's own span. The run is for one graph, not a reflex corner. `cut_apart`
cuts a corner into pieces, but only at a vertex shared alone.

This is the corner of
`a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner`
with a second row in the spiric's place. The shared edge is a row in both, and
that is the part no reading takes.

**A cut would part them, on paper.** Computed from the surfaces at the two
vertices, first order only: cut the corner by a ray into the face, so both
pieces are under a straight angle. The piece along the shared row leaves the
partner's own carrier at the ray (sine 0.28 to 0.77 at the bisector), and a
plane through the vertex parts the other piece from the partner's corner by a
margin of 0.20 to 0.45. No code was tried.
