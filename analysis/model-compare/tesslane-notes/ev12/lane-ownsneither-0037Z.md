(a) THE OWNS-NEITHER BRANCH: it runs, and it shows a FLAW in the rule as written. Measured, with an artificial threshold.

The cell: I could not build a run whose physical ends fall within 2^-20 of a step with a face owning neither. In every body I built (one-rim, the two-ends turn, the quarter-arc turned about z), each face owns one end of the pair. Turning the brick also tilts its other faces, and that destroys the v-rims I needed.
So instead I took cell A (quarter-arc torus, brick y > 0.3r, r 0.05, c 0.8798), where faces 3v1 and 6v1 hold only full-circle rims and own no end at all. I forced part 2's threshold to 0.03 rad (LANE_R2=U0.03) and set part 1 to 1/1000 of the step. That merges the end clusters {−333.198°, −331.620°, −330.160°} and {−29.840°, −28.380°, −26.802°}. This exercises the code path; it is not a physical threshold. δ 1e9 and 1; both mesh (162 triangles) with no round.

What the faces take:
- 3v1 and 6v1 (own neither): the lesser of each cluster, 330.1597° and 26.8019° in their charts (COLS), as the rule says.
- 1v11 and 2v5 (each owning some members): their own end, per the rule ("each rim's own end serving on its rim"). For example 1v11's line is its own end, not the lesser.

THE FLAW: rim 6v1 is held by 1v11 (an owner) and 3v1 (owns neither). It is a full circle, so it has no end of its own to serve. It is laid from the union of both faces' lines and gets BOTH positions from one cluster: on 3v1, B40 at 330.1597° (3v1's lesser) and B41 at 331.6198° (1v11's own end), 1.46° apart. Rim 8v1 (2v5 and 6v1) does the same: B51 330.1597° and B50 28.3802° beside B49 26.8019°.
So "one line" is not one point on a rim shared between a face that owns an end and a face that owns neither: the rim carries every face's choice.

Inferred, not run: at a physical threshold, two ends 1.5 allowances apart on such a run would leave a 1.5-allowance piece on the shared rim. That is the shape that refused in the regression (dot 0.948 of the bound).
Inferred fixes, not built (design is the designers'):
- the whole run takes one position for the merged line (for example the lesser everywhere), and each rim's own end still serves on its own rim;
- or the rim is laid from one face's choice only.

Not tested: a physical body with this topology. Unchecked: whether the two positions on 8v1 also leave a sliver triangle (here they are 1.5° apart, so no).

(b) Far rim under State 3 K 1024 at δ 1e9, 1 and 0.1, ε 1e-9, 1e-6 and 1e-12: the results are in, and I am reading them now; they follow next.
