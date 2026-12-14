(lattice-node-out) Item D: on the one-rim controls, under (c) on DIV2, the top (v 90°) and bottom (v 270°) circles' ends on the inner face, compared bit for bit. MEASURED: the polygon's corner u, printed full precision.
- r 0.1 at c 0.54, 0.55, 0.58, 0.8: both ends of both circles bitwise EQUAL.
- r 0.1 c 0.56: one end pair differs by about 2 ulp: −0.9764105267938348 (v 270°) against −0.9764105267938343 (v 90°). The other pair is equal.
- r 0.1 c 0.85: one pair differs: −0.5548110329800715 against −0.5548110329800711.
- r 0.1 c 0.95 (face 1v7): one pair differs: −0.31756042929152184 against −0.31756042929152173.
- (r 0.05 and 0.02 not printed.)

What the arm did there (MEASURED counts, INFERRED reading):
- `cols_merged = 0` and `laid_once = 0` on all ten cells, so no column cluster held two different values.
- The lines (c) adds are each end's u read from the rim's PCURVE at the edge's end parameter. The polygon corners above come from the lift's joint points (`Lift::joint_point`), a different expression.
- So: the two circles' ends gave ONE line per end, with no merge needed. The polygon's two corners can stand 1 to 3 ulps either side of it, which is below the clearance the lattice keeps from the boundary.
- Not checked bit for bit: the pcurve end values themselves. That they agree is inferred from cols_merged = 0.
- So it is neither "two lines a rounding apart" nor a dedup by the arm. It is one line, with the boundary's own corners a rounding off it.

Next: what the wide tilted cylinder's correction round answered (plain arm only; it does not rise under (c)/(b)), the odd-n turned-chart control, B and C, `repeat_columns`' cell.
