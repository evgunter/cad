(lattice-node-out) Step 3, the one-division arm: CONTROLS, measured. Probe arm `LANE_DIV` (new `lane_div.rs`) + `LANE_COLS` + `LANE_NOGUARD_SEAM`, no cut, no closure, no dedup tolerance; committed with the ci run that follows.

What it does:
- A rim is a boundary edge whose pcurve is a coordinate line holding v, with a nonzero u span.
- Runs are the analytic faces joined by shared rim edges, closed over the body.
- n = max over the run's rims of ⌈count·2π/span⌉, counts read after the chord pass's floors.
- Each rim edge is laid once, at u = 2πk/n strictly inside its arc, t solved exactly from the Harmonic angle channel (t = (u − phase)/w, w = ±1), plus its own two end vertices.
- An end's u comes from the u-holding edge joined to it on the face where there is one. A division point equal bitwise to an end is that vertex. Only an end with no u-holding edge is compared within ε (1e-9·max(1, |u|)).
- Columns: the division points inside the face's window. A face with no rim keeps its lattice.

RESULTS, δ 1e9, 1, 0.3, 0.2, 0.1, removal off / signed / wide:
- The 10 one-rim cells (r 0.1 c 0.54, 0.55, 0.56, 0.58, 0.8, 0.85, 0.95; r 0.05 c 0.58, 0.85; r 0.02 c 0.95): all 150 runs MESH and pass check_mesh. No fold, removal or correction round on any torus face. Off, signed and wide give identical triangle counts cell by cell (e.g. r 0.1 c 0.56: 108 / 108 / 108 / 124 / 172; c 0.95: 176 … 244).
- The 4 two-rim cells: all 60 runs mesh, no round on any face, identical across removal spellings.
- The δ row's sphere-pair body: meshes at every δ under all three. Its face 5v1 has no rim (no-rim, built lattice). It takes 2 fold rounds with removal off. Signed and wide take 1 removal round (2 nodes) and change triangles (222 → 208 at δ ≥ 0.3) but not the outcome.
- So the list "meshes with removal, refuses without" is EMPTY on every control under one division.

Per-rim log (DIVRIM), δ 1e9:
- One-rim body, inner face 5v1, both rims: n = 8 everywhere. Counts 5 → 6 at c 0.54–0.58, 6 → 8 at c 0.8 and 0.85, 7 → 8 at c 0.95. The shortest end piece as a fraction of the step is 0.181 (c 0.8) to 0.788 (c 0.58), and 0.294 at c 0.85.
  - Neither end is joined by a u-holding edge: the arc ends meet the section curve x = c.
  - 0 ends needed the ε comparison: the arm finds no division point within ε of any end; an unjoined end that is not near any division point needs none.
- Two-rim body, run {1v7, 2v5}: n = 12 (r 0.05 c 0.8), 14 (r 0.1 c 0.8, r 0.05 c 0.85), 19 (r 0.1 c 0.85).
  - n is driven up by the y = 0 section arcs (13v5, 24v1 on 1v7; 9v3, 26v1 on 2v5): each is ONE chord over a short arc, so its turn-equivalent count is large. Example r 0.1 c 0.85: the uncut rim 3v1 goes 8 → 19 chords and the cut rim 7v5 6 → 17.
  - Those short arcs get the shortest end pieces: 0.0127 of a step (r 0.1 c 0.85, edge 13v5), 0.0315, 0.0603, 0.0879. That is the new hazard, as the designer said. It meshed here with no round.
  - Ends joined by a u-holding edge (the seam ruling at u 0/−360): 3v1 at both ends, 13v5/24v1 and 26v1/9v3 at one end each. 0 ε comparisons, 0 ε drops, 0 non-affine rims, 0 origin mismatches (every face holding a rim edge reads the same u at the same t).
- Walked faces: none in these bodies (0 walked lines logged).

Next: the ci set and the pole map under the arm (removal off, signed, wide), outcomes against the baseline, real outcome changes apart from moved pins, rounds, triangles by surface kind, walked faces logged.
