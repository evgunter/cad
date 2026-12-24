---
id: a-rests-head-on-a-finely-fitted-spline-stops-inside-the-band
kind: issue
title: At the least ε the rest of a finely fitted edge that leaves the other face at 45° is asked from inside the band, so valid pairs refuse
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by EMBEDGATE on PR 10466, on the first main with PR 10220 in.

## Finding

The wavy loft united with a block
(`crates/sweep/tests/a_plane_across_a_spline_wall_is_read_along_their_edge.rs`,
`a_plane_cutting_a_swaying_wall_holds_with_it`), its two walls across `x`
against the plane `x = 1` that cuts them, at ε 1.37e-12
(`.config/least-eps`). Every cell of the four asks clears, as before PR 10220.
All four now refuse at `SelfGap` for a rest. At 1e-9 and 1e-6 all four hold.

| ask | refusal | bracket of the rest's distance, m | the rest, off the shared edge |
|---|---|---|---|
| as built, 4v1 / 14v9 | `BracketBudget` | 1.0598e-11 to 1.4984e-11 | Edge(34v1), off 37v1 |
| as built, 8v3 / 14v9 | `BandGap` | 1.0583e-11 to 1.4984e-11 | Edge(29v1), off 24v3 |
| turned, 4v1 / 14v9 | `BandGap` | 1.0592e-11 to 1.4984e-11 | Edge(34v1), off 37v1 |
| turned, 8v3 / 14v9 | `BandGap` | 1.0582e-11 to 1.4984e-11 | Edge(29v1), off 24v3 |

The band's edge, `10 ε`, is 1.37e-11, inside each bracket.

**Later the same day, on main `5ab24b01fe`,** all four asks refuse by
`Budget { stop: RunFloor }` for a rest instead, which carries no bracket. The rests
are the same but for the second ask's, now 34v1 and not 29v1. The table and what
follows are of the earlier reading, on `b3354a4a25`. Which change moved it is not
established: PRs 10538 and 10569 both changed this reading in between, and the
diff of neither shows it.

**The edges are well clear.** Measured at `f64` on the stored curves, each point
projected onto the wall's net: each leaves the wall at 45°, its distance 0.7071 of
its length from the shared corner.

| along the edge, m | from the wall, m |
|---|---|
| 1.0e-11 | 7.07e-12 |
| 2.0e-11 | 1.41e-11 |
| 1.0e-10 | 7.07e-11 |
| 1.0e-6 | 7.07e-7 |
| 1.0e-3 | 7.07e-4 |

So an edge is past `10 ε` from 1.94e-11 m on, and past the head's level, `11 ε` or
1.507e-11 (`head_level`, `crates/topo/src/clearance/part_distance.rs`), from
2.13e-11 on. A rest that began there would clear.

**Why it does not, as I read it (not traced).** The head goes as far as its points are
shown within `11 ε` from above. The rest starts there, and has to be shown past
`10 ε` from below. Between the two there is one ε. The brackets are 4.4e-12 wide,
3.2 ε, so the rest begins about where its upper end meets `11 ε` (1.498e-11 against
1.507e-11), at a distance whose lower end is inside the band.

The width is likely the curve's own evaluation. The edges are fitted sections of
1,649 and 271 control points at this ε (262 and 68 at 1e-9), and a parameter's
rounding is a large share of so short a knot span.
`crates/geom-brep/src/pcurve_cache.rs` met the same width on the same curves
(PR 10603), where a plane's distance is read from the control points instead.

## A second body: a circle's arc, far out

Measured by EMBEDGATE's shared-edge lane, and not looked at by the lane that
filed this row. The edge is no spline, so the cause above is likely not this one's.
What the two share is a distance read wider than ε beside the shared end.

- **Test:** sweep's
  `reach_split_gate_azimuth::flat_faces_on_a_line_that_ends_at_two_arcs_are_embedded`,
  on PR 10399's branch. A ball cut by three planes at the far scale, each pair of
  flat faces asked alone. All `Embedded` at 1e-9 and 1e-6.
- **At ε 1.37e-12,** 1v1 / 7v3 refuses
  `Budget { stop: RunFloor { of: First, stranger: Rest(8v1) } }`. Tier 3 passes the
  body.
- **The curves:** the shared edge 9v1 is a line 2.19 cm long from vertex 6v1 at
  (189.106, −175, −294.515). 8v1 is an arc of a circle of radius 437.5 m that ends
  there, at 127° to it.
- **The width:** on the cap's plane chart the arc's end is enclosed in a box of
  2.9e-12 by 4.0e-12 m, at chart coordinates near 350 and 175. Its true end is
  within 5e-14 m of the vertex.
- **As that lane reads it, not traced:** the bracket halves down to the `f64` grid
  while it can be told neither past the band nor within it.

## Done when

The four asks hold at the least ε. The row above then loses its exception
(`by_an_edges_rest`). The ball's pair is embedded there too, or has a row of its
own.
