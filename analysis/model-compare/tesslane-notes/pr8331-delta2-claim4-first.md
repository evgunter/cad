REVIEWER lane, PR 8331 delta 2 @ 91d8b9a9f27 — claim 4, first answer (the cause), ahead of the rest. The grids are running now.

**Why the rod's coarse cells changed: the merged fold read reads the through-axis pole triangle as a fold, a tie inside the normal's rounding, and the fold cure takes it apart before the join sees it. Your guess is right, and it is measured.**

Rod by the pole, gap 1e-2, A ∖ B, ε 1e-12, release, with uncommitted prints in `validate::folded`, the trimmed lane's fold round, `join::split` and `join::landing`:
```
δ 2e-1 (and 2e-2 alike):
FOLDED|dot 7.427748632766134e-17|bound 8.18667347019454e-17|normal 1.5362291495740886e-3|tri [[1.4905582109592283e-11, 0.28999999999999837, 0.07681145747869177], [0.0, 0.3, 0.0], [-1.490654912009783e-11, 0.2899999999999983, -0.07681145747869178]]
FOLD|FaceKey(2v1)|round 1|folds 1|[(4.188790204915764, 1.3981819654574028)]
MESH|rod:1e-2:a-b|2e-1|Ok|verts 41|tris 82|check true|open 0|dev/δ 0.204
MESH|rod:1e-2:a-b|2e-2|Ok|verts 101|tris 202|check true|open 0|dev/δ 0.797
```
- The triangle is the one of the first finding: the two section chord points 1.49e-11 either side of the axis and the pole vertex, standing in the plane through the axis. Its normal (length 1.5e-3) dotted with the sphere's outward normal at a corner is 7.4e-17, under `normal_bound` 8.2e-17: `folded` answers true for a dot that does not EXCEED the bound, so the tie is a fold. (On the previous head the fold was read at the centroid by sign and this triangle passed; "the face runs no fold round" in the closed item was true then and is not now.)
- The cap face then runs one fold round, one fold, one point inside that triangle (chart (4.1888, 1.3982)), and is rebuilt. After that `join::split` is not called for ANY face of the body at those cells: no side is overused or paired, so nothing is split, nothing lands, nothing is minted (41 and 101 vertices against 53 and 121 with the flip).
- Control, same tree, one switch: with `folded` reading a dot within the bound as no fold (folded only below −bound), the previous head's behaviour comes back exactly: the cap's patch holds the side across the axis, `split` is handed sides (12, 17), (12, 18), (13, 17) at δ 2e-1 and (19, 30), (19, 31), (20, 30) at 2e-2, the across side lands on apex 0 at 4.85e-16, and the cells mesh at 53/106 and 121/242. So the merged change that did it is the fold read's tie rule (`validate::folded`, `partial_cmp(&bound) != Greater`), and nothing else is needed to explain it.

What this says about the landing, so far: in the cells that reached it, it is now unreachable because the lane no longer emits the edge-on triangle whose apex the foot is. That is a property of this pose's tie (7.4e-17 against 8.2e-17, a margin of ten percent of the bound), not a structural exclusion: a through-axis pole triangle whose ends sit a little farther off the axis has a dot above the bound, is no fold, and still has its foot within the winding allowance of the pole only if the ends are symmetric to about 1e-15, which is tighter than the fold tie. I will say whether any cell of my 300 reaches the landing on this head, and whether anything changes with it switched off, in the report; soundness of the new meshes (closed, within δ, twelve δ, every op) comes with the same run.
