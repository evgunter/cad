Review report, PR 10353 (frozen head 58579b9c1d; merge base 99b8b2679d)

**Verdict: APPROVE-WITH-FIXES.** I found no false certificate, by argument or by search. The fixes are test coverage and docs.

## Findings

**MINOR 1. The tie row does not cover what it says.** `quadric/rows.rs:1096` says "Red for each condition dropped". Sure, demonstrated. Each of these mutants leaves all 31 rows green at ε 1e-9:
- `rims_tied` accepts a tie at any vertex.
- `rims_tied` does not ask that the tied edges belong to `x`'s and `y`'s faces, so another pair's tie serves.
- Only `x`'s cell is asked to hold the vertex (`injective.rs:3315`). The row drops it for `x` alone.
- `classes` may hold more than one edge.
- `!closed(rim)`, the `Nurbs` check, and `lone_side_on`'s "no other edge" and "no vertex" are dropped, one at a time.

So claim 5's "another vertex, another pair" holds in the code by inspection, but no row guards it. The body's "a crease and nothing else" is red only for the class, not for a second edge. None of these is a soundness hole: the tie is no term of the bound, and a non-spline face is refused later by `smooth`.

**MINOR 2. The one list of separators omits this one.** `injective.rs:23294` (`departure`) says "The separators, in the order tried (the one place they are listed)", and stops at `arc_pencil`. `closing_crease` runs between `seam_parted` and `arc_pencil`. The module docs at `:44` still give the quadric only "across an end". `InjectiveRead::EndDepth` at `:505` still says "beside a tangent edge", though the matching row of `predicate-dimension-audit.md` was updated. Sure, inspection.

**MINOR 3. "What it does not read" is incomplete.** Sure that these are unread, by inspection; unsure that any body reaches them. The body and the new P3 row name only rims on different rays and rims with no tie. `sided`/`lone_side_on` also leave unread:
- a crease that is a curve of either chart (`Zero::Curve`);
- a cell whose zero is the vertex alone, or a corner with a second shared edge.

`closed` also reads nothing where neither end of the side is the vertex. The first two shapes are filed for an *end* (`the-quadric-between-two-splines-reads-an-end-only-along-a-side`), and nothing extends that row to a closing crease. Here they split rather than refuse at once, so they can spend the pair budget.

**NOTE 4. The end reader also narrowed.** `second_order_edge` (`:3265`) now answers `Never` where one face uses the edge twice. Two different faces of a solid cannot trigger that, so it reaches only a face against itself. The body lists the function as changed, but says only that one row of 22 changed. If a single spline wall closing on itself at a cusp was parted before, it now refuses. Unsure, inspection; I built no such body.

**NOTE 5. The `s ≥ 0` argument is sound but over-argued** (`quadric.rs:37`). It needs only that the rectangle holds the face's part and that `Z` is one of its sides. The `Past` and two-uses exclusions are given as part of the reason, yet neither enters the inequality, since `δ` and `r` are measured over all of `Z`. Likely.

**NOTE 6.** README `:754` ("(the first derivative left over)²") and `order_two.rs`'s module docs ("taken at the first derivative's larger magnitude") describe the rate by its size. The second is still true of `depth_within`, but not of this caller. Sure, inspection.

**NOTE 7.** `work/embedgate/a-planar-corner-of-two-straight-nets-…` has nothing to do with this change. The body mentions it only as "a tracker row". Sure.

## Claims

1. **Depth: holds.** I checked `ψ` directly on 747 cells that `Quadric::off` read: random bicubic charts, all four sides, random quadrics, tilted normals, and read-off points at an end or the middle. `ψ` was never below `−(δ+d)`. The closest came to 0.29 of the bound, so this is a search for errors, not a test of tightness.
2. **Sign: holds.** In the same run, 249 cells had a rate that changed sign along the edge, and all were charged. All side pairs, both operand orders and two poses were covered. Face sense and edge direction do not enter `closed` (inspection).
3. **Crossings: none certified.** 3,000 graph pairs at ε 1e-9: 1,290 certified, 693 crossing, deepest wrong-side overlap among the certified 0.92 ε. 600 more at 1e-6: 0.36 ε. 6,000 pairs of swept, folding walls: 1,613 certified, 576 meeting, no overlap between the two sets. With the depth ignored, or the inward sign dropped, the graph oracle fails at once. I did not build a body with three faces at the vertex to attack.
4. **Concessions: as stated** (inspection). Summing only one face's height, or not deciding the heights, each goes red.
5. **Tie:** see MINOR 1. Nothing needs the crease's closing end.
6. **Asked last:** `arc_pencil` runs after it but needs carriers, which splines lack, so no spline pair loses a reading. Exception: NOTE 4.
7. **Mutants:** I reran the body's table with my own versions, and each guard in it goes red apart from the gap in MINOR 1. "Six rows or more" is right (6, 7 and 10).
8. **Docs:** MINOR 2 and 3, NOTE 5 to 7.

**Bodies.** The new row passes. With `closing_crease` off it is refused on its 65,536-pair budget, as the body says. My six corner positions, each lofted both ways up, were all embedded, in 0.9 to 9 s.

**Suites.** The 31 quadric rows pass at 1e-9, 1e-6 and 1e-12, and `a_swept_cusp_is_legal_at_rest` passes at 1e-9. On topo's lib tests, a default-profile run was cut off by my time limit at 3,603 of 5,287. It had passed all 917 `injective` tests it selected. A `ci`-profile run over most of the remaining modules passed 2,022 of 2,022. **Five reds, all also red on the merge base:** `live::tests::a_faces_loops_are_walked_in_one_place`, `every_withdrawn_tolerance_stays_withdrawn`, and three `torus_ring_rows` winding rows. The `ci` profile skips all five, so the body's 5,990 of 5,990 is consistent with them.

## Ratings

- **Idiom and structure: 4.** `sided` is shared by both readers, and the new arm is a thin gate over one quadric; small duplications below.
- **Test quality: 4.** Thresholds sit at 0.999 and 1.001 of a derived length, and the geometric mutants all die. The gate row overclaims.
- **Honesty of docs and comments: 4.** Limits and unrun suites are stated. The separator list and two scope sentences are stale.

## Style

Matter most:
- **Q4/Q5, sure:** the `departure` list (MINOR 2). It calls itself the only list and nothing keeps it so, so other late arms may be missing too.
- **Q2/Q3, sure:** "Red for each condition dropped" is a claim that nothing checks. Other rows' "Red if…" sentences deserve the same sampling.

Others:
- **Q1, likely:** `lone_side_on` (`:4364`) restates the `on` closure of `Zero::along` in a second `impl Zero` block just below it.
- **Q1, likely:** `closing_crease` finds the rim, then `both_sides` searches the same edges for it again.
- **Q1, sure:** `Beside::middle` was added, but `common`'s `stops` still computes the same middle itself.
- **Q7, likely:** `closed(rim)` (a closed edge) and `quadric::closed(…)` (a closing crease) are called 14 lines apart in one function and mean different things.
- **Q7, unsure:** `off` holds the bend's side as `toward: f64` and then turns it back into a `Sign`.
- **Q6, likely:** the unread shapes in MINOR 3 have no scheduled row.

Exercised: Q1 to Q8. Q1 by reading, without the prose sweep.

## Not checked

The `embedgate` branch results and the editor twin; topo's integration tests and slow set; `sweep` beyond that one module; `sweep` at other ε; clippy, fmt and `run-gates.sh` (`work.py lint` passes); trimmed faces and clipped cells through the real presenter, beyond the loft bodies; rational weights; the timings in `nextest.toml`.
