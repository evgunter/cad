# Addendum 5 (2026-12-14T20:52Z): the implementer's measurement M-e, third corners

Asked: on thin cells that mesh, which point is each rim chord's third corner; and at r 0.05 after the first removal round, does every rim chord have an interior point that carries it unfolded? Its reply, verbatim (the orchestrator has checked none of it):

(lattice-node-out) M-e: third corners. Measured, probe uncommitted, δ 1e9, inner face 5v1.

(a) Each rim chord's triangle in the mesh, on main behaviour (removal off; neither cell takes a round). The lattice metric k the CDT ran in is 1 on both faces.
- r 0.05 c 0.5: 10 rim chords, w = 48.000° (rim points every 48° from 60° to 300°). Every third corner is a lattice node in the row beside its rim (v 135° for the v 90° rim, v 225° for the v 270° rim), at ρ = 0.96464. Its azimuth from the chord's middle is ±22.95°, ±23.65° or ±24.35°: always within 1.1° of the chord's half-width of 24°, so at a chord end's azimuth, never near the middle. None reads folded.
- r 0.02 c 0.85: 11 chords logged (one end chord is missed by my exact-v filter), w = 49.404°. Every third corner is a node at v 135° or 225°, ρ = 0.98586, ±23.41°, ±24.06° or ±24.70° off the middle (half-width 24.70°). None folded.
- So where chords = columns, the columns stand at, or within about 1.5° of, the rim's chord points. Where nu = chords + 1 (the refusing cells), a column falls near a chord's middle (the issue's c 0.56: a node at u −180°, under the middle of a 49.6° chord).

(b) r 0.05 at c 0.85 and c 0.58, under wide. Checked once on the face, after round 1's removal. The rim chords do not change between rounds, so the round does not matter. For each rim chord, I took a 401 × 199 grid over the face's (u, v) window, strictly between the rims, kept the points inside the trim polygon (even-odd), and read the triangle (chord, point) with `validate::folded`. It is wound counter-clockwise in the chart, flipped as the emit pass flips. Normals come from `resolved_normal`.
- c 0.85: all 11 chords read have unfolded interior points: 36,542 to 37,428 of 78,482 samples each (about 47%). The 12th chord was not read: my filter wants both ends exactly on v0/v1, and one end vertex is off by rounding.
- c 0.58: all 10 chords: 35,862 to 37,244 of 79,046 samples each.
- So every chord read has an interior point that carries it unfolded. The r 0.05 refusals under wide come from where the lattice's nodes and the cure's points land, not from a chord no interior point can carry. (The example points my log printed are the first in scan order, near the window's end. I did not locate the unfolded region per chord.)

M-f (the two rims chorded differently) next.
