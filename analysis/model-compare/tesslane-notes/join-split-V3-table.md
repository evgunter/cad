PR 7573: V3's table. **V3 FAILS rule 3 (overhead)**, so per the file I'm stopping. Nothing is changed or pushed since the outage push (c94f09ebc6). My local head is the merge of today's main, cd36a9bf2c, plus 9960d74807, which updates the rows for main's `RingTorus`/`SpindleSheet`/`HalfAngle`.

Tree: merge of main 080fefddfe. V3 sits behind a local switch on top of the committed V2 census. V3 = V2 (curved faces only, in place of the pair trigger) restricted to sides of a triangle all of whose corners are shared ids. Base: origin/main 080fefddfe. "Off": the split rule off.

1. FAMILY (246 bodies, 1,968 cells, ε 1e-9, against main's own mesh at δ 1e-3):

| | <0.02 | <0.05 | <0.10 | <0.25 | <½ main | least/body | least/main | refused, ≤0 |
|---|---|---|---|---|---|---|---|---|
| main | 0 | 0 | 0 | 21 | – | 0.197 | – | 0, 0 |
| off | 3 | 21 | 28 | 149 | 145 | 0.014 | 0.018 | 0, 0 |
| V2 | 0 | 0 | 0 | 21 | 34 | 0.197 | 0.381 | 0, 0 |
| V3 | 0 | 0 | 0 | 21 | 34 | 0.197 | 0.381 | 0, 0 |

   V3 equals V2 on every cell.

2. CLASS, 480 + 21 cells:
   - V3 and V2: 0 refused, 0 flat, 0 negative; least/main 0.782 and 0.872; none under half.
   - Off: 16+12 flat, 13+12 negative.
   - Bored ball (90 cells): V3 = V2 cell for cell. 0 refused, 0 non-positive where off is positive. 90 cells move, up to 33% (no truth there).
   - Rule 1 passes on every line.

3. OVERHEAD against off, per-call digests, ε default, 5-min nextest cap alike on both sides:
   - `mesh` whole: **+0.02%** of triangles (cylinder +1.0%, the walked bores). 0 outcome flips. 19 rows move.
     - With V3, every `mesh` row passes on the committed V2 pins: the walked bores, the band, the shell, the three main re-pins.
   - `sweep`'s meshing modules: **+7.07%** (sphere +13.0%, cylinder +4.6%). 0 outcome flips. 19 rows move, the same rows as V2:
     - `spheres_crossing_off_every_edge`: +588,648 triangles, +22.2% of the module. `a_circle_beside_a_pole…` 15,998→47,992 and 31,427→94,279; `a_trimmed_face_cut_beside_its_pole…` 1,598→4,792. These big sphere patches are laid on their rim points alone (a split tripling a patch means every triangle had three shared corners), so V3's restriction keeps them in. They have no thin region.
     - `bisector_nodes`, 11 rows: +15,020 (+5.5%). Trimmed cylinders 118→178, 143→217, 173→389; the rowless arm lays boundary points only.
     - `snowman`: +522, the intended caps.
     - Without `spheres_crossing_off_every_edge` the `sweep` overhead is +0.26%.
   - `a_pierce_held_in_a_curved_face::a_wall_the_ruling_pierces_twice…`, uncapped: passes in 232 s off and 242 s under V3. The earlier red was the 5-min cap only.
   - Reds: none that is V3's alone. One red is off's alone: the snowman cap row, as designed.

4. READING: "all three corners shared" does not tell a thin cap from a large patch laid on its rim, because main's trimmed sphere and rowless cylinder arms lay such patches with no thin region. By the file, the pair trigger as reviewed stays and the family goes to the owner with V2's and V3's numbers. I'm building no fourth form.

5. AWAITING your word on the next step. Restoring the pair trigger means:
   - superseding the V2 commit e8f4d0b640 with a commit that puts the pair trigger back into the census, keeping `CensusFace`'s curved flag unused or removing it;
   - re-taking the pins V2 moved: the walked bores, the band, the 0.04 digest, the snowman three-face cell, the quarter-turn funnel's 1220→1214, and the collapsed digests;
   - then the rest of the delta-fix list, the integration, one push and the report.

   The V3 switch is saved as a patch and not committed; the tree is clean at 9960d74807.
