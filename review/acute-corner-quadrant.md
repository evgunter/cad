# Review B: the acute plane corner (PR 8644, frozen head `dcbdfe71bd`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. Two MINOR fixes, both text or rows: the function doc that
now contradicts the code (M-1), and a row that pins the quadrant's extents (M-2).

Probes are on this branch, never to merge. `crates/topo/src/injective.rs` carries the `REVIEW_MUT`
mutant switch in `pieces` and the rows `review_b_*` in `presentation_rows`. Evidence is in
`review/acute-corner-quadrant-b/`. The gate-on runs merged `origin/embedchart/departure-planar-edge-measure`
(1396c29519) into the head, taking the head's side of `pieces` in the four conflicts (the trial's
`TMP_RAY`/`TMP_QUAD` hunks). Dev profile, private target directories.

## Claims

1. **Superset. HOLDS (sure).** By inspection: a decided acute convex corner puts `to2` in the open
   quadrant `(e, n)`, so the sector lies in `[0,∞)²`. `x` and `y` are `d·e/|e|²` and `d·n/|e|²` over the
   cell, which are interval enclosures of the cell's orthogonal projections. By execution:
   `review_b_superset_rotated_charts` covers 16 angles (1e-8, 1e-6, 1e-4, 1e-2, 0.5, 1.2, π/2 ± 1e-6,
   π/2 ± 1e-12, π/2, 2, π ± 1e-9, 4, 2π − 1e-4) at 4 chart rotations of the edges (0°, 37°, 135°, 250°,
   with the frame ref off both rims), mirrored, both senses, and 6 cells. The cells are: about the
   vertex; straddling each rim's line at 0.5 m; on the bisector at 3 m; at 9 m along rim 1; and off
   the vertex. Each case runs with near `[0]`, `[1]`, `[]` and `[0,1]`. In every case each sampled
   sector point in the cell lies in some piece. Every quadrant's `x.hi` and `y.hi` equal the cell's
   corner projections to 1e-12 (1304 quadrants checked).
2. **Points off the face. HOLDS (likely).** Every arm of `sign_on` reads the rectangle as a whole:
   - `Zero::Side` reads `departs`, `psi.rate(p.whole(), leaving)`, over the whole rectangle;
   - `Zero::None` reads `centred` over `p.x × p.y`;
   - `curving` reads the second derivative over the rectangle.

   A larger rectangle only widens these enclosures. `tied_side` matches only `Zero::Point` and
   `Zero::Through` (injective.rs:1876, :1887). `through_read` and `past_read` gate `Zero::Through` and
   `Zero::Past`, which the quadrant never carries. `planes_through` and `wedges_apart` only choose a
   direction, and that direction is then signed.

   Constructing the probe: a partner that shares exactly one edge with the needle (the only case
   that presents the quadrant) meets the needle's plane, if planar, only on that line unless
   coplanar. If coplanar, it overlaps the needle at the edge, or lies on the edge's other side
   (`y < 0`, outside the quadrant). So no planar pair reaches the off-face part alone. A curved
   partner ruled on the edge could, and it would cost splits, not soundness. Built in
   `review_b_one_edge_shared_partners`:
   - a coplanar partner inside the needle is refused at every angle;
   - a flat continuation across the shared rim is certified at every angle, correctly (no crossing).
3. **Shared edge only. HOLDS (sure).** `shared` is `Some` only for `(true,false)`/`(false,true)`.
   - In the tally, every acute corner with near `[]` or `[0,1]` reads `Pair`.
   - Gate on, the control `a_near_coincident_pair_at_a_corner_refuses_typed` is green unmutated. Its
     test file is untouched by the diff. Under M1 (the quadrant at a vertex shared alone) it goes red
     (`control ∩`, Departure), as the body says.
   - Probe: one rim shared, the partner folded off it by φ = 1e-3 or 1e-6 and so near-coincident on
     its other rim. Certified both ways at 1e-2 for both φ, and at 1e-4 for φ = 1e-3. Refused from
     there down. The pair truly does not cross, so this is completeness only (NOTE N-1).
4. **The decide. HOLDS (sure).** Each of the four leans is `positive(…, SELF_INTERSECTION_CORNER)`,
   decided past the band.
   - In band near 0, the corner falls to the normals' guard, whose quantity is at most half the
     decide's. It refuses `Structural`/`Local` (rows and the tally).
   - Near π/2 (± 1e-12, π/2) it reads the sector.
   - Straight and reflex corners read the sector.

   The superset probe passes at all of them. The second `in_quadrant` is implied by a consistently
   oriented loop (Style S3).
5. **Three cancellations. HOLDS (sure).**
   - `u1 + u2` remains only on the not-decided-acute path (injective.rs `pieces`, the `else` arm of
     `ray`).
   - The oblique `coords` remains only there.
   - The sine, from `review_b_sine_every_angle`: θ ∈ {1e-2, 1e-4, 1e-6, 1e-7, 1e-8, 0.3, 1.2}, φ ∈
     {±0.5, ±1e-3}, shared rim either one, mirrored. `|sine|` equals `|sin φ|` within 1e-14 relative
     in all 112 cases. Rotated folds (37°, 135°, 250°) certify exactly where `acute_lean_clears`.
6. **The moved row. HOLDS (sure).**
   - At 1e-12 the five-band spike leg is decided acute: its lean is 10× the escalation, past the
     band. Cutting it is right.
   - The old leg pinned the normals' cancellation, not a sound refusal: the half-band legs still pin
     the refusal at every ε.
   - The new assertion (`Pair`) is stronger than the old (`Structural`). The slit keeps `Structural`.
   - Rows pass at 1e-6, 1e-9 and 1e-12 (365/365 with my probes, `presentation_rows` + `margin_rows`).
7. **Rows and mutants. HOLDS, with one gap (M-2).** At default ε (`mutants-default.txt`), every
   listed mutant goes red: M1 7 rows, M2 2, M3 2, M4 11, M5 14, M6 6.
   - The new mutants also go red. M7 (zero on the wrong side) reds `the_quadrant_holds…`. M8 (extents
     from the oblique `(e, to2)` hull) reds it too.
   - Pairs (M2+M3, M6+M7, M1+M2, M7+M8, M3+M9) red the union.
   - **M9 (the quadrant's `x`, `y` doubled) is red only by my probe.** No PR row asserts the
     quadrant's extents from above. The sector's are asserted (`…bounded_by_the_cells_projections`).
8. **Nothing certifies that should not. HOLDS (sure).** The census door was re-run, not re-read: the
   lane's files are not pushed. It is base 2970819785 against head dcbdfe71bd, `TMP_GATE`, opt-level
   1, 90 tests, both 90/90.
   - The tally is 2923 / 97 / 84 / 43 / 24 on both sides.
   - Crosses is byte-identical, and no verdict moves.
   - 8 lines differ, all Embedded → Embedded with fewer splits: `the_foot_inside_a_face…` 1298 → 1099,
     and `the_turn_recourse…` −1 on 7 asks.

   This matches the body exactly. Gate on: 5 witnesses are green. `a_pierce_reads…` and
   `a_vertex_pair_reads…` refuse `split Depth 40`, Departure, `Edge(17v1)`, faces 1v1/8v5 and 1v3/8v3,
   the P2 shape. `contact9_side_codes` + `sliver_shell_role` are otherwise 16/16, and
   `winding_rows` is 4/4.
9. **P3 rows. HOLDS (likely).**
   - The near-slit row is a real gap with a pinned witness (the slit leg at 1e-12), cold-lane ready.
   - The strip's-end row is a real shape (oblique `coords` in `corner`/`capped`, and a zero side left
     along `to2`) and cites its sites. It has no witness and no measured body.
   - Neither hides a case this unit's scope (the two-line corner) should close (S9).
10. **The texts. FALSIFIED in part (M-1).** The argument at the site is findable and says what the
    code does. `present_plane`'s own doc (injective.rs:6085–6093, unchanged) now contradicts it.
11. **CI. HOLDS (sure).** Every check-run on dcbdfe71bd succeeded or was skipped by path filter.

## Findings

- **M-1 (MINOR, DEMONSTRATED by reading).** injective.rs:6085–6093, the doc of `present_plane`, says:
  - "A two-line corner is two pieces";
  - the ray is "the sum of the two edges' unit toward-face normals";
  - "Which side of straight the corner lies on is never asked".

  At a decided acute corner with one shared edge it is now one piece, the ray is `t1 + t2`, and
  convexity is asked. The `pieces` header (injective.rs:6429, "two convex pieces, whatever its
  angle") is stale the same way. This is doc rot (the code is right), and it is the module's front
  door.
- **M-2 (MINOR, DEMONSTRATED).** No PR row bounds the quadrant's `x`/`y` from above: mutant M9
  (both doubled) survives all PR rows. A wide `x` past 1 would also let the zero side's `Along`,
  passed `on_edges = true` unconditionally, claim parameters past the edge's far end. Today
  `short_of_the_far_end` guards that, upstream.
- **N-1 (NOTE, completeness).** The quadrant covers a quarter turn where a needle covers θ. A
  partner touching the plane near the needle but off it costs splits there. A partner folded off the
  shared rim by 1e-3 refuses at θ ≤ 1e-6 (probe). Not measured on a body; the census shows only
  fewer splits.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `present_plane` end to end (≈600 lines),
not the 45k-line file.

- **S1 (Q1, sure).** injective.rs:6542–6585 (the quadrant) vs :6252–6290 (`along`) are almost the same
  reading. Both use the frame `(e, toward_face(e))`, `d·e/len2` and `d·n/len2`, and a `Zero::Side`
  on `YLo` via `Along::over(…, true, …)`. They differ in `x.lo` vs 0 and their vacuity rules. Two
  presentations of "one edge as `y = 0`" now drift independently. The class is worth sweeping:
  `corner` is the third frame-on-an-edge.
- **S2 (Q1, likely).** "Short of the far end" has four spellings, each with its own `Along::over`
  flag. `short_of_the_far_end` in metres (quadrant, then `true`), `(at(1)−x)·l` in `cone` (`true`),
  `(at(1)−x)·la` in `corner` (`hi <= 1.0`), and `along`'s `inside`. Elsewhere `x` is the side's own
  extent; in the quadrant it is checked once before `x` exists.
- **S3 (Q1, likely).** The convexity lean `lean(n1, bv)` is decided in `corner` (:6368) and again in
  `pieces`' `in_quadrant` (:6466), with different companions. `in_quadrant(bv, n2, a)` repeats
  `lean(n1, bv)`'s sign for any consistently oriented loop (`lean(n2,a)` is `|a|sin θ` to its
  `|bv|sin θ`). It is harmless, but it is a second spelling of one decide.
- **S4 (Q1, unsure).** `cone`'s `onto` divides by `length(w)*length(w)` (a sqrt squared) where the
  quadrant and `along` divide by `w·w`: two spellings of `|w|²`, the first enclosed wider.
- **S5 (Q3, sure).** The quadrant's extents are pinned from below only (containment), M-2's shape:
  an enclosure that degrades wider stays green. `…bounded_by_the_cells_projections` covers the
  sector only.
- **S6 (Q3, likely).** Every PR row builds the sector with `sector_of_reach`, whose chart frame ref is
  `d1`, so rim 1 always lies on the chart's `+x`. The decide's cross and dot products then never sum
  two O(1) terms to an O(θ) one. My rotated probes (37°, 135°, 250°) pass, but no PR row would red a
  decide that cancels off-axis.
- **S7 (Q2, likely).** The argument above `let shared` (~45 lines over ~35 of code) carries a
  hand-written list of separator kinds (`sign_on`, `curving`, `planes_through`, `partial_zero`,
  `through_read`, `tied_side`). It asserts "None reads the face's boundary inside the rectangle", an
  invariant nothing enforces, and a new separator kind will not update the list. The load-bearing
  sentence is the superset plus "each reads the whole rectangle". Its PR-body twin phrases the
  last bullet confusingly ("read zeros this piece never carries" while the piece carries
  `Zero::Side`).
- **S8 (Q4, likely).** The doc of `a_spike_or_a_slit_within_the_band_is_not_cut` (injective.rs:20834)
  still opens with "the two normals are opposed and the ray has no direction" as the spike's
  refusal. An in-band spike now refuses because the acute decide fails first and the normals' guard
  then refuses. "With the guard off" no longer says which of the two guards.
- **S9 (Q6, unsure).** The strip's-end row is filed P3 "not measured", yet it is cancellation 3's
  exact shape (a zero side left `θ` off its edge) at the same acute corners. A priority set by the
  absence of a witness rather than by the shape is worth a second look when P2 lands, since the row
  itself says P2's reading may land in this arm.
- **S10 (Q7, unsure).** The quadrant is an early `return` from the middle of `pieces`, and it hoists
  `zero` above it. A sibling closure (like `corner`) called from `pieces` would keep `pieces` the
  sector's. This is a matter of taste.
- **S11 (Q2, unsure).** `acute_lean_clears` (rows) re-derives the decide's threshold as
  `10·sin θ ≥ 4Kε`. `the_quadrant_holds…` re-derives it again inline, with `&& θ < π/2`: a third
  spelling of the decide, held in step by hand.
