Trace 6 (thin torus at N = 8): report. Branch tesslane/pieces-a-turn-traces @ 6a440e187 (origin/main merged in, tracker text only, lint ok). New: "### 6. A thin torus at N = 8", plus a new issue row work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md. I also corrected the earlier summary bullet that said the N = 5 torus "holds N above 5".

HYPOTHESIS OUTCOME
- As stated, its prediction FAILS. With the box at c = 0.5 (less_box), the thin torus meshes at N = 8: r = 0.25, 0.2, 0.15, 0.136, 0.12, 0.1, 0.05 × δ {1e9, 1}, 14 of 14 closed, with 0 fold rounds on both torus faces.
- Its MECHANISM holds once azimuth is in the inequality. The fold test is ρ·cos φ > R·cos(w/2), where φ is the third corner's azimuth from the chord's middle. It agreed with the fold read on every rim triangle of the inner face in every traced cell (N = 5 r 0.25: 6/6; N = 8 c 0.5: 10/10 at each of three r; N = 8 c 0.85: 12/12).
- ρ > R·cos(w/2) alone does not decide it. At N = 5 all six inner rim triangles satisfy it (0.7835 > 0.7660), and only the two with φ = 0 fold. The other four are 25.2° off: 0.709 < 0.766. At N = 8, c = 0.5, every inner rim triangle has ρ > R·cos(w/2), but the third corners sit about 23° off the middles, so none folds.
- MOVING THE BOX PLANE REACHES IT AT N = 8, a defect today. Brick x >= c, 17 c values from −0.6 to 0.95:
  - r 0.1 refuses FoldedTriangle (inner face 5v1, both δ) at c = 0.55, 0.8, 0.85.
  - r 0.05 refuses at c = 0.85. r 0.02 meshes everywhere.
  - c = 0.9 panics in my scratch unwrap of the boolean (not read). c = 0.95, r 0.1 refuses on face 1v7 (not traced).
- Traced r 0.1, c 0.85: raised by mid_cure after 18 rounds and 216 points. The cure's points walk onto both rims (within about 1e-8 by round 18), as at N = 5. First fold: w 49.4°, φ 1.7°, ρ 0.929 against R·cos(w/2) 0.909.
- So the N = 5 refusal is this class arriving sooner, not a width that holds N up.

Filing
- Its own row, not the frustum's. The geometry is shared (a point past a rim's chord), but the frustum refuses in walk_face with no cure, and this is the chart arm's cure not converging: a different site and a different fix.
- a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta (R 10, r 0.5, corner brick, rebuilt with join::tests::revolved): meshes on ecb3bc6ad at δ 30, 3 and 1 with 0 fold rounds. Its class is unconfirmed; I left that row alone.

Item 3 (bored ball, N = 4 join pieces): computed from the logged chart points, not run.
- Neither folded piece sits on a rim chord. Its opposite side joins two split feet on the inner equator (v = π, radius 0.95, 45° apart; R·cos(w/2) = 0.878). The third corner is at radius 1.00, 67.5° off that side's middle: ρ·cos φ = 0.383.
- The face's sense is reversed, so "past the chord" is the axis side, and 0.383 < 0.878 is on it. Consistent with the test with the sense folded in, but not checked triangle by triangle.

Caveats: local debug runs only; instrumentation and scratch tests not committed; worktree removed.
