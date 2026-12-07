# Review B: the acute plane corner (PR 8644, frozen head `dcbdfe71bd`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. Two MINOR fixes, both text or rows:
- **M-1:** the function doc contradicts the code.
- **M-2:** no row pins the quadrant's extents from above.

**Setup.**
- The probes are on this branch and are never to merge. `injective.rs` gets a `REVIEW_MUT`
  switch in `pieces` and `review_b_*` rows; the evidence is in `review/acute-corner-quadrant-b/`.
- The gate-on runs merge EMBEDCHART's harness (1396c29519) into the head, taking the head's
  `pieces` in all four conflicts.
- Dev profile, private targets.

## Claims

1. **Superset: HOLDS (sure).**
   - **By inspection.** At a decided acute convex corner, `to2` lies in the open quadrant `(e, n)`.
     So the sector lies in `[0,∞)²`, and `d·e/|e|²` and `d·n/|e|²` enclose the cell's projections.
   - **By execution** (`review_b_superset_rotated_charts`):
     - 16 angles, from 1e-8 through π/2 ± 1e-12 and π ± 1e-9 to 2π − 1e-4;
     - edges rotated 0°/37°/135°/250° off the frame ref;
     - mirrored, both senses;
     - 6 cells: about the vertex, straddling either rim, on the bisector, at 9 m, and off the
       vertex;
     - near `[0]`, `[1]`, `[]` and `[0,1]`.

     Every sampled sector point in the cell is in a piece. All 1304 quadrants' `x.hi` and `y.hi`
     equal the projections to 1e-12.
2. **Off-face points: HOLDS (likely).**
   - **Every `sign_on` arm reads the rectangle whole.** `Zero::Side` reads
     `psi.rate(p.whole(), …)`, `Zero::None` reads `centred` over `p.x × p.y`, and `curving` reads
     over the rectangle. A larger rectangle only widens these.
   - **The rest.** `tied_side` takes `Point` and `Through` only (:1876, :1887). `past_read` and
     `through_read` gate kinds the quadrant never carries. `planes_through` and `wedges_apart` pick
     a direction that is then signed.
   - **The requested pair cannot be built from planes.** A planar partner on the one shared edge
     meets the plane only on that line, or is coplanar and overlaps at the edge or lies at `y < 0`.
     A curved partner ruled on the edge could reach the off-face part, which costs splits only
     (N-1).
   - **Probe** (`review_b_one_edge_shared_partners`, every angle): a coplanar partner inside the
     needle is refused. A flat continuation across the rim is certified, which is correct.
3. **Shared edge only: HOLDS (sure).**
   - `shared` is `Some` for exactly one near edge. Every acute `[]` or `[0,1]` case reads `Pair`.
   - The control's file is untouched. With the gate on it is green, and red under M1.
   - **Near-coincident probe:** one rim shared, the partner folded off it by φ = 1e-3 or 1e-6.
     It certifies at θ = 1e-2, and at θ = 1e-4 for φ = 1e-3, and refuses below. The pair does not
     cross (N-1).
4. **Decide: HOLDS (sure).** All four leans are `positive(…, SELF_INTERSECTION_CORNER)`.
   - **In band near 0:** the corner reaches the normals' guard, which refuses `Structural`/`Local`.
     Its quantity is at most half the decide's.
   - **At or near π/2, straight, and reflex:** these read the sector, and the probe passes.
5. **Cancellations: HOLDS (sure).**
   - `u1 + u2` and the oblique `coords` remain only off the decided-acute path.
   - **The sine** (`review_b_sine_every_angle`, 112 cases): θ in 1e-2…1e-8, 0.3 and 1.2; φ = ±0.5 and
     ±1e-3; either rim; mirrored. `|sine| = |sin φ|` to 1e-14 relative.
   - Rotated folds certify exactly where `acute_lean_clears`.
6. **Moved row: HOLDS (sure).**
   - At 1e-12 the spike's lean is 10 escalations, so it is decided and cutting it is right.
   - The old leg pinned the cancellation. The half-band legs still pin the refusal.
   - `Pair` is stronger than `Structural`, and the slit keeps `Structural`.
   - 365/365 pass at ε 1e-6, 1e-9 and 1e-12.
7. **Mutants: HOLDS, with the gap M-2.**
   - The PR's six are each red: M1 on 7 rows, M2 on 2, M3 on 2, M4 on 11, M5 on 14, M6 on 6.
   - **M7** (zero flipped) and **M8** (extents from the oblique hull) red `the_quadrant_holds…`.
   - **M9** (the quadrant's `x` and `y` doubled) is red only by my probe.
   - **Pairs** (M2+M3, M6+M7, M1+M2, M7+M8, M3+M9) red the union of their singles.
8. **Nothing certifies: HOLDS (sure).** The lane's files are unpushed, so I re-ran the door: base
   2970819785 against the head, 90/90 on both sides.
   - **Tallies:** 2923/97/84/43/24 on both sides. Crosses is byte-identical, and no verdict moves.
   - **Moves:** 8 lines go from Embedded to Embedded with fewer splits. `the_foot_inside_a_face…`
     goes 1298 → 1099, and `the_turn_recourse…` loses 1 on each of 7 asks. This matches the body.
   - **Witnesses (gate on):** 5 are green. `a_pierce_reads…` and `a_vertex_pair_reads…` refuse with
     `split Depth 40` on the Departure arm at `Edge(17v1)`: the P2 shape.
   - **Rows:** `contact9`/`sliver` 16/16 otherwise, `winding_rows` 4/4.
9. **P3 rows: HOLDS (likely).** The slit row is real and has a witness. The strip's-end row is a real
   shape with its sites cited but no witness. Neither hides a two-line case (S9).
10. **Texts: FALSIFIED in part (M-1).** The argument at the site is true; the function doc is not.
11. **CI: HOLDS (sure).** On dcbdfe71bd every check succeeded or was path-skipped.

## Findings

- **M-1 (MINOR, DEMONSTRATED by reading).** `present_plane`'s doc (injective.rs:6085–6093) still
  says:
  - "A two-line corner is two pieces";
  - the ray is the normals' sum;
  - "Which side of straight … is never asked".

  At an acute corner with one shared edge, all three are false. `pieces`' header at :6429 is stale
  the same way. The doc rotted; the code is right.
- **M-2 (MINOR, DEMONSTRATED).** No PR row bounds the quadrant's `x`/`y` from above, and M9 survives.
  A wide `x` would let the side's `Along` (passed `on_edges = true` unconditionally) claim
  parameters past the edge's far end. Only `short_of_the_far_end`, upstream, guards that.
- **N-1 (NOTE, completeness).** The quadrant spans a quarter turn where the needle spans θ. A partner
  near the plane costs splits: the 1e-3 fold refuses at θ ≤ 1e-6. The census shows no case.

## Style

Exercised Q1–Q7. Q8 only for `present_plane` end to end (~600 lines), not the 45k-line file.

- **S1 (Q1, sure).** The quadrant (:6542–6585) is nearly `along` (:6252–6290). They share the frame
  `(e, toward_face(e))`, the projections over `len2`, and `Zero::Side(YLo, Along::over(…, true, …))`.
  Only `x.lo` and vacuity differ, so two readings of "an edge as `y = 0`" will drift. `corner` is a
  third; sweep the class.
- **S2 (Q1, likely).** "Short of the far end" is spelled four ways, each with its own
  `Along::over` flag: `short_of_the_far_end`, `cone`'s `(1−x)·l`, `corner`'s `(1−x)·la` (flag
  `hi <= 1`), and `along`'s `inside`.
- **S3 (Q1, likely).** `lean(n1, bv)` is decided in `corner` (:6368) and again in `in_quadrant`
  (:6466). `in_quadrant(bv, n2, a)` repeats its sign on any consistently oriented loop.
- **S4 (Q1, unsure).** `cone`'s `onto` divides by `length(w)*length(w)`, a squared square root and so
  wider. Elsewhere the code divides by `w·w`.
- **S5 (Q3, sure).** The quadrant's extents are pinned from below only. A wider, degraded enclosure
  stays green (M-2).
- **S6 (Q3, likely).** Every PR row uses `sector_of_reach`, whose frame ref is `d1`, so rim 1 is
  always on `+x` and the decide never cancels two O(1) terms there. My rotated probes pass, but no
  PR row would red an off-axis cancellation.
- **S7 (Q2, likely).** The argument above `let shared` runs ~45 lines over ~35 of code. It keeps a
  hand-written list of separator kinds and asserts "None reads the face's boundary inside the
  rectangle", which nothing enforces, so a new separator will not update it. The body's "read
  zeros this piece never carries" is confusing beside the piece's `Zero::Side`.
- **S8 (Q4, likely).** The spike row's doc (:20834) still blames the opposed normals for the spike's
  refusal. An in-band spike now fails the acute decide first, and "with the guard off" no longer
  says which guard.
- **S9 (Q6, unsure).** The strip's-end row is P3 for want of a witness, yet it has cancellation 3's
  exact shape at the same corners. It says P2's reading may land there, so revisit its priority when
  P2 lands.
- **S10 (Q7, unsure).** The quadrant is an early `return` in the middle of `pieces`, and `zero` is
  hoisted above it. A sibling closure, like `corner`, would keep `pieces` the sector's. This is
  taste.
- **S11 (Q2, unsure).** The decide's threshold is held three times by hand: in the code, in
  `acute_lean_clears` (`10·sin θ ≥ 4Kε`), and inline in `the_quadrant_holds…` (with `θ < π/2`).
