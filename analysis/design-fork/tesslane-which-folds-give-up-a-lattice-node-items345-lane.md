(lattice-node-out) Items 3, 4 and 5. Probe @ 5ed567fc84.

4. THE SEAM-WELD DUPLICATE, traced. It is MY PROBE'S defect, not the rule's, and the end rule plays no part.
- `lane_div` replaced a rim's whole parameter list and minted a NEW id for every division point, including those at a parameter the rim already had.
- On that body the full-circle rim 3v1 (face 3v1, u 0 → 2π, ends both id 0) already had its chord points at exactly the division points. So new ids 56–65 were minted at the same bits as the old chord points' ids 12–21. Example: new 56 at t = u = 0.2731819698773733, pos (1.9258345746955987, −0.5, −0.5395935423140485), same bits as id 12.
- The old ids stayed in `positions` as orphans, unreferenced by any triangle, and the audit row scans `positions` for bitwise duplicates. 44 such pairs in that body.
- Fix: reuse the existing id where the new t equals an old chord parameter bitwise. The row now PASSES.
- E-res is irrelevant to it: no two ids of the mesh's triangles share a position.
- This also explains one earlier "moved pin": route_rows::an_obliquely_placed_washer… now passes. Its bytes had moved only through orphan positions.

Re-run of the ci set with the fix (corrected n, removal off), red beyond the baseline's 2:
- moved pins: the pi6 cone wedge's triangle count, route_rows k_stream and bytes, the wrap-tip cap bytes;
- probe artifact: patch_memo's read count.
- NO real outcome change. Rounds rise only where reported before (the wide tilted cylinder's correction 0 → 1; the spindle face 0 → 2).

3. ORIGIN MISMATCH, measured. All 104 are a constant phase of EXACTLY π between the two faces' charts on the shared rim, with the same winding sense (+1 on both), and the v channel's sign flipped (v c −0.335 against +0.547, −2.828 against +2.828).
- The pairs: cone 5v1 ~ cone 4v1 (24 + 24), cone 4v1 ~ cylinder 3v1 (22 + 22), cone 6v1 ~ cone 5v1 (6 + 6).
- So they are mirror-nappe cones, and a cone next to a cylinder whose chart is turned half a turn: one axis, a different u origin. Not a reversed sense, not a different axis point.
- The division CAN be laid in one physical angle and read into each face by its own phase. Done in the arm (`LANE_DIV_PHASE`): each run face's offset against the run's first face is read once from a shared rim at its first parameter, carried along the run by a walk over shared rims. Division points and columns are laid at 2πk/n + offset.
- Re-counted: 0 mismatches over the ci set. The same reds and rounds as without it; no outcome changes.
- The designers' "the run's origin" then means: one face's chart origin, the others read through their phase against it. Its value is invisible to the mesh where n is even and the phase is π, which is every case here.

5. `repeat_columns` (#678), one paragraph, read in code (TRACED). It raises a face's column count past the step's until no mesh id the polygon holds at two u (a pole side's singular copies, or a seam vertex met from both sides) has EXACTLY ONE column strictly between its two u. One column there is the nearest point of both copies; the CDT fans both over it, and the side from the vertex to that column is used four times (`NonManifoldEdge`).
- A division face bypasses it, so it gives up that guarantee wherever its columns are the division's.
- For seam copies 2π apart the angular cap (n ≥ 8) already puts seven columns between them, so nothing is lost there.
- A pole side is not a rim under the arm's definition, but a face with a pole side AND a coordinate-line rim gets division columns. Nothing then keeps exactly one division column off a short pole-side span.
- On the ci set no row went red that this would have caught: no NonManifoldEdge, and no census panic of the 30 the unguarded hack produced.
- Composing it is cheap: after laying the division, check the same predicate and add division points (raise n for that face's run) until it clears. Not built.

Also owed from my last report: 60 rims get FEWER chords under the lattice-step n, because a rim's own sides or floors asked more than any run face's lattice. The fix is to take n over the rims' own steps and floors too. Not built; say if wanted.

Next: item 6, the E-res read (which resolution each read applies, by name), then the sliver cells.
