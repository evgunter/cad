near-pole-circle: PR 8331's fix pass is pushed, as ONE push. Head `45808492b7`, plus the render lane's `a470bcac6c`. Hosted CI is polled to its end: CI run 47614536668 is green, including both test jobs' ε 1e-6/1e-12 steps and their slow-set steps, and render run 47614673529 is green.

**Your one open question** (the ε 1e-12 cell): no ruling came, so I built option (1).
- `spline_section_trims::a_thin_rod_by_a_balls_pole_meshes`, A∖B at δ 2e-2, is pinned to the refusal at ε 1e-12 only and stood down loudly. The pin goes red once the cell meshes.
- The mechanism is now measured: the extra vertex is PR 7573's join split point. The side between two section chord points opposite each other across the pole axis is split at the foot of its midpoint, and that foot IS the pole. The split point lands 4.8e-16 from the pole vertex, and the triangle on both is inside the rounding.
- Filed as `work/tesslane/the-join-splits-a-side-through-a-pole-at-the-pole-vertex.md` (P2, M). If you want option (2), it is a join fix: a split whose foot is an existing vertex uses that vertex.

**The merges.** origin/main is merged twice:
- `ef8ec2442a`: brings PR 8033 final and PR 7615. Conflicts in speed.rs, README, trimmed.rs and route_rows, resolved.
- `23b86d3d7f` just before the push: the montage conflict was taken as main's. `mesh`, the touched `sweep` files and `geom-brep`'s speed rows were re-run there.
- Nothing came from `projected-spline-trims` separately. Item 21: `HALVING_DEPTH`'s doc on main no longer argues from a refusal, so it is left as merged.

**Per item:**
- A1/A3: built. A2: the ε legs are in the body; the 1e-12 leg was run from a clean tree.
- MAJOR 3: `MAX_FOLD_ROUNDS` is 32, and a refusal before the census reads a fold-cure rebuild returns `FoldedTriangle`.
  - With PR 7615 merged, the beside-a-pole map moved. 1e-3 and 1e-5 mesh all 48 cells (at most 12 and 11 rounds). At 1e-7, 15 cells mesh and 9 fold (δ 5e-2, 2e-2, 5e-3), diverging, 28 to 32 rounds. The rod takes 6 rounds at δ 1e-1 and 8 at 5e-2.
  - The doc and README read 12×2 → 32. A's row is filed (P2, H) with regimes (a) and (b), the rod, A1–A3, and both heads' cell maps.
  - The text `UnresolvedWinding` gives the caller: "a face's patch holds a triangle whose winding is inside the f64 rounding of its own corner positions, so its normal would be rounding noise and the face is refused: its height over its longest side …". Its doc says "It says what the triangle is, not why" and names no recourse. So the cure's debris now reads as the fold.
- 5: Sign-set and NaN steps refuse `StepNotPositive`, and a NaN speed refuses `ResolutionOverflow`. There is a row.
- 6: The dense premise row is in place: a spun pair, 25 samples a chord. The mirrored mutant goes red on it.
- 7: One frontier over the roots, with a row.
- 8: `PIECE_SLACK` is retired. Slack 1.0 moves 25 chords of 21.3M and costs 4% more asks (213,838 → 222,306), and no row or digest moves. A finished search is now the least partition, and the doc says so.
- 9: One sentence in the code and one in the README. `git log -S` shows `b17f584ba57` wrote the old README sentence.
- 10, 11, 12, 13, 14, 15: done as listed.
- 16: `checked_sub`. The budget-off-by-one mutant was GREEN; it is now red through a "not overspent" assertion.
- 17: Renamed.
- 18: The reviewer's rows.
  - The share row holds the `(0, 2π)`, `n = 13` case.
  - **The tilted pair at d 1e-5, δ 1e-4 with the budget not spent now holds** with main merged (3,471 asks).
  - At d 1e-6 the cap is reached (4,095 against a finished 4,141) and the schedule is identical.
  - The 1e-3 unions are in the δ-sweep row.
- 19: Not built. The body says why.
- 20: Grepped first, then filed:
  - cone∖ball refuses `PartialConeFace`, added to INSIDE's spline-bounded-ruled-face row;
  - the azimuth pose added to PCERT's row;
  - the ε 1e-6 cone refusals added to SSIARITH's row;
  - the 1.4e-6 vertex under a 1e-6 band is the band's honest answer, not filed;
  - "radius 1e3" is the operand outside the session box, not filed.
- 22: The sheave's radius-1.6 cylinder wall. Its circles ask n = 13 at δ 5e-2, and the first head gave 14. The render lane re-baselined `sheave.png` byte for byte back to the base frame.
- 23: 688/693; main alone fails the same 5.
- 24: The PR body is below.
- 25: Done.

**Mutants:** 19 run. 2 are equivalent; every other one is caught. Two were green before this pass and are now caught: the budget off by one, and the carrier share dropped on pieces.

The PR body is too long to repeat in full here. It is complete, and every sentence the review found false is corrected. I can send it as a second message; say the word, or I will send it next unless you stop me.
