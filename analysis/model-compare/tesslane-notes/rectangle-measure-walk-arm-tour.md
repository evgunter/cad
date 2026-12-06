RECTANGLE-MEASURE addendum, final: arm A on the tour. Branch @ 47239f8870. Tables: walk-tour.md; data: tour-4way-partial and tour-budget-walk.csv.

1. **Shadow run** (release, median of 3).
   - The process stopped silently at "the project box" scene: no "wrote" line and no panic or allocation message. I have not found the cause. Up to that point it covered 477 cells.
   - Cylinder rectangles: 133 at each δ, 129 walked. All 129 equal the curved lane triangle for triangle. Max dev/δ 0.9985 on both lanes. Time, walk over curved: 0.52.
   - The 4 cylinders not walked carry no lane record in any run. They look like the body whose shadow was cut off; not confirmed.
   - Cone rectangles: 26, all walked, all equal to the curved lane. Max dev/δ is 0.78 on the curved lane against 0.80 on the walk (same counts, different triangles). Time 0.47.
   - No declines and no refusals.
2. **Whole tess-budget sheet** with both switches on (first switch plus CAD_MESH_RECTANGLES_WALK=1), run separately and to completion (1585 face rows):
   - 24 of 1585 rows move, all of them sphere pole faces (the pole-column rule), in 3 scenes.
   - No cone or cylinder row moves.
   - 414322 → 414370 triangles (+48).

Arm A in summary, measured on mesh, sweep and the tour:
- Every cylinder and cone rectangle the walk admits meshes exactly as the curved lane, at 0.3–0.5× its time.
- walkable declines one face: the one-seam cone, which the curved lane refuses too.
- 28 mesh pins fail, against 34 on the lattice arm.
- What still separates the chart lane from the curved lane on rectangles:
  - sphere poles (the count to use is 3, not 4);
  - the quarter-band torus, where the chart lane is coarser and within δ;
  - the thin lemon's wrap strip (no row);
  - the faces with no stored or valid lift.

Not measured: the tour shadow after the project box; the tour and wild test or render pins. Nothing is left running.
