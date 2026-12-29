---
id: a-section-face-against-a-cap-across-their-straight-chord-refuses-at-interval-at-the-finest-eps
kind: issue
title: at eps 1e-12 at Interval, a plane section face against a cap or brick face across their straight chord refuses at the departure arm though both faces run far from the chord
status: open
opened: 2026-12-06
priority: P2
cost: M
---



## Finding

Found by EMBED's lane `embed/conic-run` (2026-12-06), running its body
rows at the ε rows the gate runs for an edited test file.

At `CAD_TOLERANCE_EPS=1e-12`, at `f64` both rows hold; at `Interval`:

- `split_section_rings::a_seam_corners_section_faces_are_embedded_beside_their_arcs_in_every_pose`,
  seams at 1, below, as built: `Refused(Budget { Depth { 40 }, a: 5v1, b: 9v1 })`.
  The census door's print names the refusing walk `arm=Departure` at
  depth 40, also `2v1 × 10v3`. `5v1` is a cap, `9v1` the section face;
  they share the cap's straight chord (a line over `[0, 0.474]`), and
  their kept runs from it are `1.97` and `2.54`.
- `band_planar_oblique_fillet::within_a_brick_the_steep_end_plane_is_embedded_beside_its_arc_in_every_pose`,
  off the grid, turned about a generic axis:
  `Refused(Uncertified { a: 6v1, b: 11v5, shared: Edge(22v1), arm: Departure })`.
  `22v1` is the end plane's short straight chord (`[0, 0.0666]`), and
  `6v1`'s run from it is `0.152`.

- The seam corner's other half, in all four poses:
  `Refused(Uncertified { a: 2v1, b: 10v3, shared: Edge(14v1), arm: Departure })`,
  `14v1` the section face's short straight chord on the cap `2v1`;
  and mirrored, the first half's `5v1 × 9v1` across `15v1`, its chord.
- `split_section_rings::a_block_through_a_seam_corners_section_face_beside_its_arc_reads_its_crossing`
  at `Interval` refuses on that same `2v1 × 10v3` before reaching its
  crossing's witness, and at `f64` on the pair budget.

Neither pair is across the ellipse's arcs, and the kept runs are not
short: the refusal is the departure's reading across a straight edge,
at `Interval` at the finest ε. Not traced further.

**Main's reading** (2026-12-06; `extent.rs` at `origin/main` under the
same rows, `ε = 1e-12`, `Interval`, four poses each):

| body | main | the unit's head |
|---|---|---|
| seam corner, seams at `π/2 + 0.05` | `Embedded` | `Embedded` |
| seam corner, seams at 1, above | `Uncertified { 2v1, 10v3, Edge(14v1), Departure }` | the same |
| seam corner, seams at 1, below | `Uncertified { 3v1, 9v1, Edge(18v1), Departure }`, across the ellipse's arc | `Budget(Depth) { 5v1, 9v1 }`, mirrored `Uncertified { 5v1, 9v1, Edge(15v1), Departure }`: the cap's chord |
| brick meet, on the grid | `Uncertified { 6v1, 7v5, Edge(17v3), Departure }`, across the arc | `Embedded` |
| brick meet, off the grid | the same, across the arc | `Embedded`; turned and mirrored `Uncertified { 6v1, 11v5, Edge(22v1), Departure }`: the end plane's chord |

No body main reads `Embedded` refuses on the unit's head. Where main
refuses across the arc, the unit's head passes it and refuses across a
straight chord behind it, which main does not reach.

The two rows assert, at `Interval` below `ε = 10⁻¹¹`, each pose
`Embedded` or refused across a straight chord
(`split_section_rings::refused_across_a_straight_chord`: the departure
arm across a line edge, or the depth floor on two faces whose shared
edges are lines). Any other refusal, one across the arc among them, is
red there.

**At `f64` too, on a body ten metres wide** (2026-12-27, PR 11690, at
`b45a151da6`, ε = 1.37e-12). A half bowl turned by 1 rad about its axis is
refused `Uncertified { 1v1, 3v1, Edge, Departure }` at depth 40: its end
plane against the plane of its rim, across the straight edge as long as the
wall is thick. The pair that stops is in the corner at that edge's inner
end, `u ∈ [9.899997, 9.900007]`, `v ∈ [-1e-5, 0]` on the end plane.

| outer radii, wall | wedge of 1 rad | full turn |
|---|---|---|
| sphere of 10, 0.1; sphere of 100, 1 | refused | embedded |
| 10 by 1, 0.1 and 0.02; 10 by 2 and 10 by 5, 0.1 | refused | embedded |
| 10 by 1, 0.5 | embedded | embedded |
| 5 by 0.5, 0.05; 3 by 0.3, 0.03; 1 by 0.1, 0.01 | embedded | embedded |

At ε = 1e-9 and 1e-6 the 10 by 1 bowl with a wall of 0.1 is embedded. The
kind of the curved wall plays no part: neither face of the pair is on it.
A sphere of 1 with a wall of 0.001 refuses the same way (that PR's second
reader). `an_ellipse_arc_centred_on_its_axis_revolves_to_a_spheroid::a_wedge_with_a_thin_rim_is_read_as_its_spheres`
pins the refusal on three of these, and goes red when they are embedded.

## What a fix needs

The departure's reading across a straight chord between two planar
or a planar and a cylindrical face, at `Interval` at `ε = 10⁻¹²`,
traced to which of the rate, the Lipschitz constant or the band
refuses.

**The wide bowls are embedded** (2026-12-29, EMBEDGATE, PR PRNUM). At 1.37e-12 on
main `aae50539f22` the three wedges that
`a_wedge_with_a_thin_rim_is_read_as_its_spheres` asks read `Embedded` at `f64`,
and the row asks that at every ε. A bowl's wall lies between two nested
spheroids and its ends are two half planes a radian apart, so the wedge is
valid. The table's other poses, and the two `Interval` rows this finding opened
with, were not run again.
