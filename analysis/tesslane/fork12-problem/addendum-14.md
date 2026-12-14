# Fork 12 — addendum 14: R4 on the guarded probe (the first folded triangle on the two regressed controls)

To both designers at once, the same text; fold it into your round 13 reply. The implementer ran it before my message dropping it reached it. Its report follows word for word; the orchestrator has checked none of it. It is on the count's run (columns + cut, removal off, seam guard ON), which R3 showed is the probe's caution: with the guard lifted neither cell folds. It bears on the two predictions each of you made (no fold with its chord on the v 180° rim; whether a corner is an end vertex imported from another rim) and belongs, as both of you said, to the PR body and not the least set.

---

> (lattice-node-out) R4, measured. The count run (columns + cut, removal off, seam guard ON), δ 1, the first attempt's polygon and lattice dumped (`LANE_DUMP_POLY`, committed with the next push). In both cells face 1v7 sat behind the seam guard, so its columns are the BUILT lattice: 45° steps at −45, −90, …, −315; rows v 135°, 180°, 225°.
> 
> (i) r 0.1 c 0.95:
> - The cut adds nothing to this face: its v 90° rim (edge 7v5) and v 270° rim (5v3) carry the same azimuths bitwise before the cut: −18.195, −64.425, −110.655, −156.885, −203.115, −249.345, −295.575, −341.805 (7 chords of 46.23°).
> - First fold: B16 (−203.115°, 90°) and B15 (−249.345°, 90°), both on the v 90° rim 7v5, a polygon side (one rim chord), with lattice node N2 (−225.000°, 135°), a built column.
> - The node stands INSIDE that chord's span, 1.23° from its middle (−226.23°).
> - Its column's distance to the nearest chord point: v 90° rim 21.885° (−203.115), v 270° rim the same, the section curves x = c (edges 13v3, 11v3, 23v1, 21v1, which run from v 90° to 120° and 240° to 270° near u 0 / −360) far away.
> - Reading: a column missing, because the guard kept the built lattice. That is the PROBE's defect. With the guard lifted, the columns are the rim points and this cell meshes at every δ with no round (R3).
> 
> (ii) the two-rim body, r 0.05 c 0.8:
> - First fold: N20 (−45.000°, 225°), lattice node, a built column; B7 (−32.637°, 180°), the y = 0 arc's own END vertex (edge 13v5, the v 180° rim, one chord from −32.637° to 0°); B9 (0.000°, 225°), an interior point of the seam ruling 1v1 (a u-holding edge, u = 0, v 180° to 270°).
> - The fold's three sides: B7–B9 is a diagonal across the polygon corner B1 (0°, 180°), not a rim chord; B9–N20 and N20–B7 are interior.
> - So the fold's chord is NOT on the v 180° rim. The first designer's prediction holds here: no folded triangle in either cell has its chord on the v 180° rim.
> - The node's column −45° IS a chord point of the v 90° rim (B40) and of the v 270° rim (B16), and lies outside the v 180° arc's single span (−32.637° to 0°). So it is not "a node inside some rim chord's span". It is a built column the guard kept, standing 12.4° from the arc's end vertex B7, against the seam.
> - The other reading (a corner at an END vertex imported from another rim): NO. B7 is the y = 0 arc's own end vertex. Its imported copies on the other rims (u −32.637° on v 270°: B27; on v 90°: none at that u) are not corners of the fold.
> - The four rims' chord u (degrees, after the cut):
>   - v 90° (7v5): −323.130 … −36.870, 15 points.
>   - v 180°, the y = 0 arcs (13v5 and its mirror 21v1/24v1 at −327.363): ends only.
>   - v 270° (3v1): 0, −32.637, −36.870, −40.368, −45, −84.580, −90, −132.290, −135, −180, −225, −227.710, −270, −275.420, −315, −319.632, −323.130, −327.363, −360.
>   - (before the cut: v 270° 8 chords of 45°; v 90° 6 chords of 49.40° between ±36.870°)
>   - The imported −32.637 / −327.363 on v 270° are the y = 0 arc's end vertices.
> - With the guard lifted this cell meshes at every δ, with no round (R3).
> 
> One line, asked: the probe takes the y = 0 section only where it is a coordinate line of the face. The cut reads only rows whose pcurve is a coordinate line holding v: the v 180° arcs on 1v7, the v 0° arc on 2v5. Nowhere else.
> 
> Not run, as your 21:43Z list dropped them unless step 3 fails: the two cut re-runs (the y = 0 arc left out, interior points only). Under the guard they would test the cut against built columns, which R3 shows is the probe's caution.
> 
> Building step 3 (one division) now.
