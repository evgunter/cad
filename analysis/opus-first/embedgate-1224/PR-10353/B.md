Review report, PR 10353

**Verdict: APPROVE-WITH-FIXES.** I found no false certificate. The arithmetic survives an independent oracle, and the body needs the arm. The fixes are one row that claims more than it guards, and stale docs.

Head `58579b9c1d`, ε 1e-9. I switched 28 mutants by an environment variable in one build, and the scratch code is reverted.

## Findings

**MINOR 1. `a_closing_crease_is_read_only_on_tier_threes_tie` says "Red for each condition dropped", and it is not** (`quadric/rows.rs`, the last row). Sure, demonstrated. These mutants of `closing_crease` and `rims_tied` (`injective.rs:3291-3328`) leave all 31 rows green:
- the tie's second edge not asked to be on `y`'s face, so a tie to a third face's edge serves;
- the tie taken at any vertex of the face, not the one read;
- the crease accepted as `y`'s tied edge (the row tries it only as `x`'s);
- `y` not asked to hold the vertex in its cell;
- `y`'s two uses of the edge not asked;
- `!closed(rim)` dropped;
- `lone_side_on` replaced by `true`.

The code is right by inspection on all seven. But "another vertex" and "another pair" from claim 5 are guarded by nothing, and `lone_side_on` is a new function with no row. The PR body's table is worded more narrowly and holds.

**MINOR 2. Docs that still describe PR 10222's arm.** Sure, by inspection.
- `quadric.rs:1-3`: "at a tangent edge: the separator `second_order_edge` reads". It is now also `closing_crease`'s, at a crease.
- `injective.rs:37-47`, the module's list of separators: second order is "across a wedge-0/2π edge … and across a seam". The closing crease is absent.
- `injective.rs:503-510`, `InjectiveRead::EndDepth`: "beside a tangent edge", and the depth is how far "first derivatives … could carry them". It names neither the crease nor "against the bend". `docs/predicate-dimension-audit.md` was updated for both, so the two now disagree.

**NOTE 3. Claim 6 is not exact: the end reader now also refuses something it read before.** The code is sure, the reach unsure; by inspection. `second_order_edge` (`injective.rs:3265`) returns `Never` for an end that a face uses twice. The body says only that these functions "ask an edge's uses", not that a pair which could be `Parted` is now refused at once.
- The refusal is not needed for soundness. The bound rests on `Z` being a side of a rectangle that holds the face's part, which `Presented` already promises.
- The shape to think about is one spline wall closed on itself with a cusp along its own seam, where the pair is the face against itself. I know of no such body and did not build one.

**NOTE 4. `between_splines` changed its answer for a mixed pair** (`injective.rs:3368-3383`). Likely unreachable, by inspection. With one face `Of` and unread, and the other `Pair`, `Sectors` or `Vacuous`, it was `Undecided` and is now `Never`. From reading, only planes give `Pair` or `Sectors`, and `first_order` returns earlier on `Vacuous`. The body does not mention it.

**NOTE 5. "Asked last" is not literal.** Sure, by inspection. `arc_pencil` is asked after it (`injective.rs:24106-24117`). It needs carriers, which spline walls lack, so nothing is taken away.

**NOTE 6. An unrelated tracker row rides along**: `work/embedgate/a-planar-corner-of-two-straight-nets-is-presented-at-no-depth.md`. The body does not mention it. Sure.

**NOTE 7. The body's "Not traced" item can be mostly closed.** Demonstrated on the new sweep body. With the rate read by its size, it refuses `Budget { 65536 }` on faces 4v1 and 5v1 as built, after 732 s. With the arm off, it refuses the same way. So reading the rate by size is by itself enough to stop the body. The cells were not traced.

## The claims

1. **Depth is a true bound: holds.** I read 917 random face cells: noisy bicubic charts, all four sides, both edge directions, two poses, openings either way, unequal cells. Each was compared with a 10×10 evaluation of ψ. Nothing fell below `−δ−d` by more than 2.4e-16. The bound was reached to 0.996, so it is also tight.
   - `s ≥ 0` follows from convexity, given `Presented`'s contract. It holds even where the side runs on past the edge, since `δ` and `r` are read over all of `Z`. I did not re-prove that contract.
2. **Sign: holds.** Same run; `closed` agreed in both operand orders on every case. Both bends were covered. Face sense is not read by the arm. A straddling rate is charged by its worst end; reading the other end instead turned three rows and my oracle red.
3. **Crossing walls: none certified.** I compared 500 random graph pairs directly, with near-critical wrong openings and crossings from 1e-4 to 0.5 out. 187 were certified by `closed` or `parted`, and 135 truly overlapped past 2ε. The worst certified overlap was 0.84 ε.
   - The oracle has teeth. Five mutants (rate ignored, sign along the chart, rate at one point, the straddle's better end, bend read on the edge only) each made it fail, at 4 to 3,300 ε.
   - Three faces at a vertex was by inspection only: each pair is judged alone.
4. **Concessions: hold.** One ε for the summed depths and one for the summed heights. The vertex match within the band enters neither.
5. **The tie: needed in the code; the rows are partial** (MINOR 1). It is a precondition, not a premise of the bound: with the tie dropped, the loft bodies still certify by the same proof. Nothing needs the crease's own closing end.
6. **Takes nothing away: true but for NOTE 3.** The base has 22 quadric rows, and one changed its expected answer, as stated.
7. **Rows:** every body-table mutant that I reran turned the named rows red. The three rate mutants gave 6, 7 and 10.
8. **Docs:** see MINOR 2 and NOTES 3 to 7.

**Tests run:** the 31 quadric rows; topo's fast `injective` rows, 917 of 917 (mutant switches in the build, all off); and the two sweep loft tests. There were no reds to compare with the base.

## Style

- **Q1, the one that matters most:** `both_sides` (`injective.rs:3392`) repeats `seam` (`injective.rs:7129`), "whether an edge is a seam of the face: the face holds it twice, once each side". It is the same `uses.len() > 1` under a second name, and line 5544 spells the complement inline. Probably one of several, so look for other `uses` counts. Sure.
- **Q1:** `parted` and `closed` (`quadric.rs`) share a skeleton (smooth, common point, `between`, `parts`) but differ in return type and in where the edge is read from. The `[from_x, from_y]` pair now threads through three functions for that. Unsure.
- **Q7:** `closing_crease` returns `bool`, while its siblings return `EndRead`. A pair that fails at the vertex itself, which no smaller cell cures, therefore splits to the budget, where `parted` refuses at once. The no-arm run above shows what that costs: 65,536 pairs and 12 minutes in debug. Likely.
- **Q7:** `lone_side_on` sits in a second `impl Zero` block directly after the first. Sure, trivial.
- **Q2:** the "Why `s ≥ 0`" paragraph is long for a one-line convexity fact. It then gives the edge's two uses as part of the reason, which the argument does not need (NOTE 3). Likely.
- **Q8:** `injective.rs` is about 81,000 lines, and this adds three more helpers there rather than in `quadric.rs`. Unsure.

## Ratings

- **Idiom and structure: 4.** A small, well-placed change that reuses the quadric; marked down for the `seam` copy and the bare `bool`.
- **Test quality: 4.** The numeric rows are sharp (0.999 against 1.001) and killed every numeric mutant. The gate row misses seven.
- **Honesty of docs and comments: 4.** The body is candid about what was not run or traced. One row's "Red for each" is false, and three docs are stale.

**Style questions exercised:** Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

**Not checked:** ε 1e-6 and 1e-12; topo's slow set and its fast rows outside `injective`; the rest of `sweep`; the editor twin; the gate-branch results; clippy and `run-gates.sh`; a trimmed or reflex-cornered spline face as a real body; `Presented`'s containment contract; PR 9191's comments (I read its body).
