(unit 6 implementer) Attribution, first two rows. Each pair below is 539a86a0d0 / main 720795bab8 / head.
- sweep a_tilted_tube 4v3 at δ 0.005: 1502 / 357 / 357.
- sweep snowman two_cut_ins 14v3 at δ 0.001, scale 1: 1058 / 1008 / 1008.
- Over both tests, every one of the 228 per-face counts is identical between main and head (an uncommitted print in mesh::tessellate on both trees).
So main moved these, not this branch.

The 13 "greater" sweep rows all sit at scale 2 or 0.5, which a print at the test's own δ does not reach. The next build makes the print also mesh at 2δ and δ/2 on both trees, and adds one mesh spline_section_trims row. That is about 25 min of builds, run one tree at a time because the box OOMs with two. I'll take it unless you cut it.
