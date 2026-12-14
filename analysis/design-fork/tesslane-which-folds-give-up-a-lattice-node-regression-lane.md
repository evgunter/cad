A REGRESSION in the near-threshold sweep: the arm refuses a cell that main meshes. Probe 09e5497ae9, nothing new committed.

Cell: one-rim, r 0.1, LANE_YLO −2. The section end sits g inside the 45° division point; c = 0.7071067811865493 for g 2.5e-15, and 0.7071067811865497 for g 3e-15. f64 rounds both to the same realised piece: 3.393e-15 of a step (DIV2RIM), i.e. about 2.66e-15 m on the radius-1 rim. That is 1.5 times the laid-once allowance of 1.785e-15 m, so the division point is laid as its own point.

Outcomes (δ 1e9, 1, 0.1):
- main: meshes at all three δ (108, 108, 162 triangles);
- run-wide with end lines, with or without LANE_CLEAR_DIV: Triangulation { face: 8v1 } at δ 1e9 and 1; meshes at δ 0.1 (184 triangles);
- DIV2 with no end lines: the same, Triangulation at δ 1e9 and 1.
So it is the division point on the rim, not the end lines and not the clearance.

What happens on 8v1 (measured, FOLD dump), with 3 fold rounds before the refusal:
- The first-attempt folds are 4 mirror triangles. One is B37 (−45°, 90°), B25 (−48.669°, 45°), B3 (−45°, 90°).
- B3 is the rim 5v3's end vertex, the section corner, at u = −0.7853981633974456.
- B37 is the division point at u = −0.7853981633974483, 2.7e-15 rad from B3.
- B25 is a chord point of the section edge 18v1.
- So the triangle is the 2.7e-15 m rim piece joined to the section chord. It reads folded: dot ≤ normal_bound, a resolved normal pointing against the face.
- The centre cure then adds points A21, A25, … that fold again with B3. At the third round a point lands on a vertex or side, and the face refuses with Triangulation.
- The other three are the same shape at (−315°, ±90°) and (−45°, −90°).

The near-threshold dots for the gaps around it (least corner dot / normal_bound, LANE_CLEAR_DIV on, δ 1e9):
| g (m) | realised | outcome | least dot/bound | sliver side (m) | face |
|---|---|---|---|---|---|
| 2e-15 | merged (cols_merged) | meshes | none under 1e3 | — | — |
| 2.5e-15 / 3e-15, end inside | one cell | Triangulation (8v1) | — | — | — |
| 2.5e-15 / 3e-15, end past | — | meshes | 1.260 | 2.43e-15 | 5v1, lattice node pair |
| 4e-15 inside | — | meshes | 1.394 | 3.93e-15 | 8v1 |
| 4e-15 past | — | meshes | 2.113 | — | — |
| 5e-15 inside | — | meshes | 1.896 | — | — |
| 5e-15 past | — | meshes | 2.559 | — | — |
| 7e-15 inside | — | meshes | 2.509 | — | — |
| 7e-15 past | — | meshes | 3.413 | — | — |
| 1e-14 inside | — | meshes | 3.457 | — | — |

So between the laid-once allowance (8ε·scale) and about 3 times it, a laid division point next to a rim end makes a triangle the fold read calls folded. The cure cannot take it apart, because the cure adds points and does not remove the sliver. The end-past cells mesh only with dots of 1.26–1.4 times the bound, which is close.

What follows: "laid once within the fold read's resolution" is too tight a threshold. Measured: below about 3e-15 m (about 1.5 times the allowance) it fails; 4e-15 m meshes but at 1.39 times the bound. Inferred: a threshold set where the fold read resolves the triangle the sliver makes, which depends on the sliver's height to the third corner and not only on the gap, would serve. I have not tried any threshold.

Candidate row for the list: r 0.1, c 0.7071067811865493 (realised piece 3.393e-15 of a step) meshes at δ 1e9.

Waiting for your direction; next I can try a laid-once threshold (for example a multiple of the allowance, or the triangle's own resolution) if you want it measured.
