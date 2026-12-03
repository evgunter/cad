# Review B: PR 8126, short-shared-edge (frozen head `a76bfb7b57`)

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR. The line corner's `R` stops at the line, and `O` and `O′` are walked only within `R`. So an `O′` that loops round outside `R` and comes back into the cell's part across the line is never seen. The new far reading presents a cell with face points outside its `R`.
- The same hole is in main's one-ended reading for `O`. The far reading copies it.
- One change closes both: walk `O` and `O′` over hull(`R`, cell), the domain the walls already use. With that change all 366 `injective::` rows pass, so do the probes' controls, and the PR's band row still certifies.
- Everything else the brief asks holds. Every mutant reproduces, and M6's defence is real.

Probes are `presentation_rows::probe_b_*` on `embedcorner/review-short-shared-edge-b`. Mutants and the fix are env switches there (`REVIEW_M=<name>`, `REVIEW_FIX=1`), so one build serves all of them. That branch is never merged.

**What I ran** (debug):
- `cargo nextest -p topo` `injective::` at the head: 362/362.
- Mutants M1L/P, M2L/P, M4L/P, M5L/P, M6, M7, MV1, MV2, WOUT and WIN, each over `injective::`.
- About 30 constructed cells.
- The two inherited slow rows on main `14f4777fc`.
- `gh api` on CI run 47191490225 and its kernel log.
- The measure branch's census and walk files.

## Claims

**1. Admission is exactly {E, O, O′, V, F, V′, F′}: HOLDS.** Line corner, cell `(0.95,1)×(0.45,0.55)`, `Q=(1,0.52)`:
- A lone vertex in the cell: `Local`. The PR row's wall far end: `Local`.
- `F′ = F` (a triangle `E, O, O′`): `Of`, which is correct.
- `F′ = V`: `Structural`.
- `O = O′` (a bigon `V`→`Q`): `Local`. The first pass admits `Q` as `F`, and `leaves_line` sees `O` fall back to the line.
- Closed `E`: `corner_of` is the only constructor of `Corner` and refuses closed edges (`:7332`). M7 is green, so it is a defence.
- A second edge at `V′` (M6). In `probe_b_two_edges_at_q_real_arc` the second edge `W` is a parallel with a real 3D arc, so the near-ball pass sees it.
  - Head: `Local`. M6: `Local`. M6 + WOUT (non-strict wall test): `Of`.
  - So the strict wall test is all that stands under M6, and it stands. The PR's defence is true.
- `V′` on three or more edges: refused (`far_corner` → `None`).

**2. `leaves_line` from both ends over widened `R`: HOLDS over `R`** (but see claim 4). Each of these `O′` is `Local`:
- tangent to the line at `Q` (`u = 0.97 + 0.03 cos t`);
- dipping to `u = 1.0026` between `t`-samples (`dip(4..5)`);
- a helix whose copy a turn on lies on the line at `v = 0.545`;
- one leaving at slope `1e-15`, `1e-12`, `1e-9` or `1e-6`.

Slopes `1e-3` and above read `Of`. That is conservative rounding.

**3. Strict wall test past the near bound, over hull(`R`, cell): HOLDS.**
- A wall tangent to the line's continuation past `Q` and a wall tangent to `E` between `V` and `Q` are `Local`. A wall clear of the line by 0.005 is `Of`. Cell short of `Q`: the same.
- The bracketed ruling is the PR row's case, and it is red under MA.
- One-ulp mutants on `wall_past`:
  - WOUT (`≥`) reds 8 rows, including both new rows;
  - WIN (one ulp into the face) reds 2 rows, wall-strict's controls.

**4. Connectivity from both ends: FALSIFIED (MAJOR-1).** The PR argues over `R`. For the line corner, `R` on the held axis runs from the line to the cell's far side only (`:8506`). The cell's part across the line, `C⁻`, is outside `R`.
- Walls are asked over hull(`R`, cell), so they cover `C⁻`. `O` and `O′` are walked only over `R` (`:8572`, `:8584`), so nothing covers them in `C⁻`.
- Step 3's "every point of the face in the cell is in `R` off `D`" (`:7417`) needs `C⁻` empty of face, and nothing reads that.
- `O` and `O′` leaving on opposite sides: the existing `a_line_corner_refuses_its_lines_own_far_end_in_reach` is red under M1L and M2L.
- `O′` turning back across the continuation past `V` inside `R`: `Local`.

**5. Mutants reproduce: HOLDS.** Red rows, over 364 to 366 `injective::` rows:

| mutant | red rows |
|---|---|
| M1L, M2L | `a_line_corner_refuses_its_lines_own_far_end…` and `a_rulings_short_ruling…` |
| M1P | `a_planes_short_line…` |
| M2P | `a_line_corner_refuses…` |
| M4L, M5L | `a_rulings_short_ruling…` |
| M4P, M5P | `a_planes_short_line…` |
| M6, M7 | none (defences true, above) |
| MV1: admit `V′` bare on the first pass, `O′` unread | both new rows |
| MV2: take the far path for every corner | 25 rows |

MV2's 25 reds are coverage losses, not unsoundness. Reading the near end first, and the far end only where it refuses, keeps every old reading.

**6. Nothing certifies that should not: HOLDS on the evidence, not re-run on the head.**
- Census files: window 69 → 64 `Refused`, band 3 → 0, no `Crosses` on either side.
- The tour files differ only in split counts. The three benches are `Crosses (1v1, 8v1)` both times.
- In CI the oblique cut row passes at 10 and the band row passes in 78 s.
- The sphere triangle: the face lies at `z ≥ 0`, so `C⁻` holds no face and MAJOR-1 does not touch that row.
- All of these were measured at `c681b2cda`/`593d502e6`, before the main and wall-strict merge (NOTE-1).

**7. Rows filed: PARTLY.** The P0 row's finding matches the census. The out-of-scope `present_walls` instance has no row (MINOR-2), and the count disagrees with the PR body (MINOR-3).

**8. CI: HOLDS.** Run 47191490225 on `a76bfb7b57`:
- kernel reds are the cone-legs row at three eps rows, plus `a_cone_cut_out_through_its_base_…` and `a_nodes_corners_hold_and_its_lens_refuses` in the slow set;
- lint, app, corrupt input and the meter are green.
- On main `14f4777fc` (worktree, dev), both slow rows are red with the same panics: `AsBuilt: refuses uncertified: Embedded` and `… at Interval: refuses off the nodes: Holds`.

## Findings

- **MAJOR-1 (DEMONSTRATED at the presentation; BY-INSPECTION for a body). The line corner presents a cell whose face has points outside `R`.**
  - **`probe_b_far_edge_loops_into_the_cells_part_across_the_line`.** `E = (1,0.5)–(1,0.52)`, the face at `u < 1`. `O′` is the harmonic `u = 1 + 0.003t − 0.03 sin t`, `v = 0.67 − 0.15 cos t − 0.02t`. It leaves `Q` into the face, rises out of `R`, crosses `u = 1` at `v = 0.757`, and comes down through the cell at `u ≈ 1.04`. Traversed so, it has the face east of it.
    - Cell `(0.95,1.05)×(0.45,0.55)`: `Of((0.95,1.0),(0.45,0.55))`.
    - Face points at `u ∈ (1.044, 1.05)` lie in the cell, outside `R`. That breaks `Presented`'s contract: "a rectangle `R` whose image holds every point of the face in the cell".
  - **`probe_b_other_edge_loops_…`.** Main's one-ended reading with `O` looping the same way reads the same. So this predates the PR, and the PR copies it for `O′`.
  - **The plane corner is sound here.** Its `R` holds the cell's part across the line (`:8673`), and `probe_b_plane_far_loop` is `Local`.
  - **The fix.** With `REVIEW_FIX=1` (`leaves_line` for `O` and `O′` over hull(`R`, cell)), both loops are `Local`, every control still reads, and all 366 `injective::` rows pass. In `sweep` the band row still passes (all 20 asks `Embedded`, 230 s), and the oblique cut still holds at `cornered == 10`.
  - **A body.** A missed crossing needs a face across the shared ruling, within the cell, that another face of the pair crosses. One example is a cylinder face slit by a narrow slot whose far side is crossed. I did not build one.
  - **Class.** `leaves_curve` (the curve reading) and `present_vertex_corner` (`:9256`, whose `R` spans the cell) should be checked for the same domain.
- **MINOR-1.** The unit row is `status: dispatched` at the head, with no `closed:` date. It does not close on the branch, as the brief says it does.
- **MINOR-2.** The §5 sweep finds `present_walls` refusing `V′` with "the same shape", and leaves it with no row ("no witness reaches it"). The class rule wants it filed, with whatever priority.
- **MINOR-3.** The P0 row says "16 asks". The PR body and `measure/short-shared-edge.md` say 15 (7 `Uncertified`, 8 `Budget`).
- **MINOR-4.** The unit row's Resolution says the walls are "read strictly off the line (`wall_told` …)". Since the merge they are read through `wall_past`.
- **NOTE-1.** Census, walk and mutants were measured before the merge. The PR states this, and its census re-runs on the head are in flight.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6 and Q7 in full. Q5 only for the three doc headers the diff touches. Q8 partly: I read `present_line_corner`, `present_plane_corner`, `far_corner`, `corner_beside`, `walls_beside`, `leaves_line`, `walk_from_vertex`, `wall_past`, `wall_told`, `wall_paths` and `corner_of` whole, but not all 33k lines of `injective.rs`.

- **S1 (Q1, likely).** The far fallback is spelled twice, one copy per corner (`:8556–8570`, `:8697–8711`): `corner_beside`, then `far_corner`, a widened `rect`, `corner_beside` again, and the four-vertex list. That is one day after PR 8024 closed `the-corner-presentations-each-spell-their-reach-preamble`. It is the fix-mints-a-fresh-copy shape. The admission list `{V, F, V′, F′}` is also spelled in prose at `:7398`, `:8549`, `:8692` and in `far_corner`'s doc.
- **S2 (Q1, sure).** The two corners' `R` have drifted. The plane's and the vertex corner's `y` hold the cell (`:8673`, `:9256`). The line corner's `across` stops at the line (`:8506`). That drift is MAJOR-1. Nothing names it.
- **S3 (Q2/Q4, likely).** `present_corner`'s step 3 (`:7417`) concludes "every point of the face in the cell is in `R` off `D`". For the line corner that needs `C⁻ ⊂ D`, which nothing enforces. This is code that drifted from an invariant, not a doc that rotted: keep the sentence and fix the code.
- **S4 (Q7, sure).** `FarCorner::leaves` takes `copies_read`, and both callers pass `false`. It is a knob never varied.
- **S5 (Q7, likely).** The plane rebuilds `FarCorner { path: f.path.in_frame(..), ..f }` (`:8726`) to move a chart-frame path into its frame. The struct carries a frame only one caller wants.
- **S6 (Q3, likely).** In the PR's ruling rows, the wall-test cases build a cell that holds `Q` but lists no `O′` among its edges ("holding it in place of `O′`", `:23637`). `Local::of` cannot produce that, because `O′` meets the cell at `Q`.
  - With `O′` local, the cell has four local edges, no arm routes it, and it is `Local` (my C3 control).
  - So in a body the two-ended wall test is reached only by walls that are in reach of `R` but not in the cell.
- **S7 (Q6, unsure).** `far_corner`'s `.filter(|&v| v != c.vertex)` (`:9419`) restates `corner_of`'s closed-edge refusal: a second spelling of one premise, kept as defence (M7).
- **S8 (Q3, sure).** `a_kernel_built_oblique_cut_…` pins `cornered == 10`, a count that moves with any reading's reach. It went red once here and was re-pinned. Equality is the brittle direction.
