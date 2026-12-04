PR 7573, the three-face ruling: V2 FAILS a line of rule 3 (overhead), so I'm bringing it back as the file says. Nothing is pushed.

1. QUICK PROBES. V2 (held by one face, curved faces only, in place of the pair trigger) passes every line of rule 1:
   - Family: 0 cells under 0.05 of the body (also 0 under 0.25 beyond main's 21). Least/body 0.197, main's own. 0 refused, 0 non-positive.
   - Class: least 0.782 of main's, none under half.
   - Bored ball: none refused or non-positive where head is positive.
   - `held`: no refusals.
   - V1 gives the same cells, differing only in plane triangles.
   - The committed code (below) reproduces the V2 switch exactly on all three probes, cell for cell.

2. OVERHEAD against the merged tree with the split off (per-call digests, ε default, rows over 5 min stopped alike in each run):
   - `mesh` whole: +0.01% triangles, 0 outcome flips (against head too). Moves 17 rows, all bodies with two faces within δ or walked faces (boundary points alone).
   - `sweep`'s meshing modules: **+7.02% of triangles** (sphere +12.9%, cylinder +4.5%), 0 outcome flips, 19 rows move.
     - `spheres_crossing_off_every_edge`: +588,648 triangles, +22% of that module. Its trimmed sphere faces beside a pole: 31,427→94,279, 15,998→47,992, 1,598→4,792; also `a_ball_near_tangency…` and `a_ball_on_the_centre_line…`.
     - `bisector_nodes`: 11 rows, +15,532 (+5.4%). Trimmed cylinder faces 118→178, 143→217, 250→382; the rowless cylinder arm lays no lattice, so its inside sides join boundary points.
     - `snowman`: +522 (the caps, as intended).
   - Neither of the two big ones has a thin region. On those big patches, the CDT lays many inside sides between two points of the one circle the face shares with one neighbour, and V2 splits each.
   - Red only under V2: `a_pierce_held_in_a_curved_face::a_wall_the_ruling_pierces_twice…`, a 300 s timeout (it passes with the split off). I'll re-time it without the cap.
   - So V2 does not land by rule 3. The pair trigger's `sweep` overhead for comparison: head's run in the same setting finishes within the hour.

3. WHAT I'M MEASURING MEANWHILE (no ruling assumed): V3 = V2 restricted to sides of a triangle whose three corners are all shared points, i.e. a triangle laying no point of the face's own.
   - It contains the pair trigger: three F–G corners are all shared.
   - It reaches the three-face cells: a corner on the box's arc is a shared point, an F–K one.
   - It should leave out the lattice-backed sphere and cylinder patches above. The rowless cylinder arm has no lattice, so `bisector_nodes` may still move.
   - Running: family, class, bored ball, then the `sweep` and `mesh` overhead. Results in about 2 h, sent as a table.

4. ALREADY COMMITTED LOCALLY (not pushed): V2 as `join::census`' rule, with its rows and re-pins (`e8f4d0b640`). If you rule V3 or something else, the census changes in one place and the re-pins get re-taken. Also committed, independent of the rule:
   - delta-fix 3: corners travel whole; the corner-swap mutant reds 15 `mesh` rows; the wrong-row mutant reds 2.
   - delta-fix 4: the natural-body row (`join::tests::a_natural_body_holds_every_piece_its_split_makes`).
   - delta-fix 5: `point_at`'s range is a test. The old foot row's 2-rad torus side had its foot on the tube's far side; it now keeps the chart midpoint.
   - delta-fix 6: said at the site. Searched 2,616 family cells: no point outside its region.
   - delta-fix 8: a side used past twice by one face refuses `Triangulation` at the census.
   - delta-fix 9: 1.1% measured, said at the site.
   - delta-fixes 14, 15.
   - delta-fix 16: `r2_link` frozen 668 on origin/main and head alike.
   - Major-1, both orders.
   - The five head reds, all (b), each with a control and a base run:
     - k_stream: main's trimmed-lane shared-side insert put one point on that sphere. With that insert off, main refuses `FoldedTriangle` on the body; the split and the foot move nothing there.
   - `degree1_loft_slabs::an_interior_arc_refined_by_its_neighbours_lofts`: passes.

Answer for PR 7592:
- What the retired in-lane rule fired on: any CDT triangle of a trimmed face with a side joining two non-adjacent polygon points that one other face holds both of (`faces_holding_side`). It inserted a point inside that triangle and re-ran the CDT, round after round, until no such triangle was left. On that sphere it laid 570 interior points, up to 95% of the cap's height.
- Why the census does not do the same:
  - It runs once, after the lanes, on placed patches' shared ids, and splits a side in place at one point.
  - Each piece's new sides have a split point as an end, which is no shared point, so nothing qualifies again.
  - Iterating would mean re-entering the lane (its CDT, certificate and fold rounds) with the neighbour back in its inputs and memo key, which is what the unit retired.
