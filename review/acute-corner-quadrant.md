# Review A: the acute plane corner (PR 8644, frozen head `dcbdfe71bd`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The fixes are texts (F1–F3) and one row gap (F4).
Probes, mutant switches (`REVIEW_MUT`) and traces (`REVIEW_TRACE`) are in `crates/topo/src/injective.rs`
on this branch (`review_probe_*`); logs and census lines in `review/acute-corner-quadrant-a/`.
Everything ran on the dev profile, with a private target dir.

## Claims
1. **Superset — HOLDS (sure).** `review_probe_superset` builds a 10 m needle at θ ∈ {1e-2, 1e-3, 1e-4, 1e-6,
   1e-8, 0.3, 1.0, 1.5}, both senses, mirrored, with the shared rim either one, the vertex near or not.
   It reads 28 cells: 4 hold the vertex (down to 4e-9 m), 24 do not, and these straddle the edge's line,
   sit on either side, or sit inside the needle. It found 2720 quadrants, and all 3,577,312 sampled face
   points in a cell lie in a piece. Each quadrant's `x`/`y` equals the exact max projection of the cell's
   corners to 1e-9 relative (enclosure, and tight). It is green at ε 1e-6, 1e-9 and 1e-12.
2. **Off-face points — HOLDS (likely).** Every arm reads a piece over its whole rectangle:
   - `sign_on` and `curving` read over the rectangle;
   - `planes_through`, `wedges_apart` and `heading` only choose a direction;
   - `tied_side` and `through_read` act only on `Zero::Point`/`Zero::Through`, and `partial_zero` only on
     clips. The quadrant carries a `Zero::Side`.

   A plane partner sharing the edge meets the face's plane only on that line, so with plane faces no
   valid pair reaches the off-face part. I forced one anyway (`review_probe_partner_in_the_off_face_part`):
   a coplanar wedge at 2θ–3θ, with rim 1 declared shared. Traced: no shared-cell separator
   (`planes_through`, graph, tied) parts the quadrant from it. The pair certifies only through the
   vertex-alone arm, on the two sector pieces, where it truly is disjoint. Base refuses it (`Split`),
   because the oblique solve reads `Local`. That is fix 2, correctly. Untested: a curved partner sharing
   the edge that re-enters the plane past e2. By inspection it can only refuse.
3. **Shared edge only — HOLDS (sure).**
   - `shared` is `Some` only for exactly one shared edge (:6537).
   - The control is green, gate on (gate-arm.log).
   - Mutant M1 (quadrant on unshared corners) reds 7 rows, including the wedge-plane rows.
   - Near-coincident, one edge shared (`review_probe_near_coincident_one_edge_shared`, θ 1e-2..1e-8,
     φ ±1e-12..0.3): every pair that certifies meets only along the shared rim, and φ = 0 overlapping
     reads `Cusp`, not certified.
4. **The decide — HOLDS (sure).** It takes four `positive(…, SELF_INTERSECTION_CORNER)` reads, each strict
   past the band. One lean already implies convex-acute; the second pair is a consistency check.
   - In band of 0: not acute, so the base sector; a spike refuses `Structural` (window probe).
   - Within 1e-12 of π/2 or π, and reflex at 4 rad: the sector, `Pair` as at base.
   - At 2π − 1e-3 (near-slit): `Local`.
5. **Cancellations — HOLDS (sure).** `u1 + u2` survives only when `!acute` (:6587). The oblique solve
   survives only when `!acute` (:6631). The sine is exact term by term (`review_probe_sine`): θ 1e-2..1e-8,
   φ ∈ {±0.5, ±1e-3, 1.5}, shared either, mirrored, both senses, sine = |sin φ| to 1e-9 relative.
6. **Moved row — HOLDS (sure).** A spike 5 bands wide (lean ≈ 10 bands) is decided, so cutting it is
   right. The old leg pinned the cancellation, not a sound refusal. The new leg is an exact `Read::Pair`
   match, as strong as the other ε's. The slit leg still pins `Structural`.
7. **Rows and mutants — HOLDS, with F4.** Each of the 6 author mutants is red, singly and in pairs (M2+M3,
   M1+M5, M2+M4, M3+M6, M4+M5); see `mutants.txt`. Mine:
   - M7 (zero on `XLo`) is red;
   - M8 (quadrant on the non-face side of the edge) is red;
   - M9 (extents from the oblique `(e, other)` hull) is red;
   - M11 (y extent ×1e-3) is red;
   - **M10 (extents ×4) reds no PR row** (F4).
8. **Nothing certifies that should not — HOLDS (sure).**
   - **Census door, re-run by me.** EMBED's `TMP_GATE`: the validate hunk, plus the `tmp_gate` fn appended
     to `clearance.rs`. Merge base `2970819785` against `dcbdfe71bd`, 90 tests, dev at opt-level 1.
     - Both sides: 3171 asks (2923 Embedded, 97 Crosses, 127 Uncertified, 24 Budget).
     - Crosses `cmp`-identical; every verdict identical in order.
     - 8 receipts differ, all Embedded with fewer splits (`blend_recourse_followability`: 1298→1099, and
       7 asks −1). This matches the body.
   - **Witnesses, gate on.** EMBEDCHART's `d8be60d279` merged with base, then with the head. Base: all 7
     refuse. Arm: 5 green. The other 2 refuse on the − at `split Depth 40` (`1v1/8v5` across `17v1` near
     `14v1`; `1v3/8v3` near `10v1`/`12v1`): the P2 shape. The other 11 `contact9_side_codes` and
     `sliver_shell_role` rows pass on both sides.
   - **Suites.** `presentation_rows` + `margin_rows`: 365/365 at ε 1e-6, 1e-9, 1e-12. Mesh
     `winding_rows`: 4/4.
9. **P3 rows — HOLDS (likely).** Both are real gaps left open:
   - The near-slit row has a witness (the spike row's slit leg at 1e-12) and a reading.
   - The strip's-end row names its two cancellations, is honest that it is unmeasured, and notes that
     P2's fix may land there.

   Neither hides a case this unit should have closed: the brief kept the unit to `pieces`.
10. **Texts — PARTLY.** The argument is stated once at :6498, is findable, and matches the code. Elsewhere
    it falls short: F1, F2 and F3.
11. **CI — HOLDS.** Every check on `dcbdfe71bd` is success or skipped. No red.

## Findings
- **F1 MINOR (DEMONSTRATED by the window probe): two spike tests for one decided corner.** At a
  decided-acute corner the sector still runs the ray guard, `lean(t1+t2, u)·|e|`. That is about
  `sin(θ/2)·|e|`, half the decide's `|e2|·sin θ`. At ε 1e-9 a 10 m needle 12–20ε wide is decided acute:
  the shared-edge quadrant reads it. Yet with the vertex shared alone, or nothing shared, it refuses
  `Structural(Stuck::at(vtx))`. Only from 25ε does it read `Pair`. The refusal is sound, but its stated
  reason ("neither a spike nor a slit" undecided) is false there, and `Structural` stops the walk.
  `review_probe_both_shared_and_windows`.
- **F2 MINOR (BY-INSPECTION): `present_plane`'s doc is stale.** At :6085–6100 it still says "A two-line
  corner is two pieces" and "the ray `m`… the sum of the two edges' unit toward-face normals". The site
  now presents one quadrant on a shared edge, and reads `t1 + t2` at an acute corner.
- **F3 MINOR (BY-INSPECTION): `SELF_INTERSECTION_CORNER`'s doc (:246–255) names only `ray_inside` at a
  two-line corner.** The PR body says that doc "already names this guard", but the decide's dot-product
  lean (`lean(e, w)`, forward along the other edge) is a new reading at that site.
- **F4 MINOR (DEMONSTRATED): no row pins the quadrant's extents from above.**
  `the_quadrant_holds_…` asserts containment only, which gets easier as the region grows. M10 (×4)
  survives every PR row and is red only on my probe. Inflation is sound but costs certificates. The
  sector's extents are pinned by `…bounded_by_the_cells_projections`.
- **F5 NOTE (sure):** unit row `status: dispatched` in review (contract: `review`); EMBEDCHART log: "Census door pending".
- **F6 NOTE (likely): the body's "Both edges shared would need two faces in one plane through two lines,
  which no valid pair is" holds for plane partners only.** A cone face can share two generator lines
  with a plane at its apex. That pair reads the sector, so it is not unsound; only the sentence is too
  broad.

## Style
Exercised Q1–Q5, Q7; Q8 only over `present_plane` (:6110–6700; 46k-line file); Q6: filed (P3 ×2).
- `injective.rs:6546-6575` vs `:6251-6290` (Q1, sure). The quadrant is `along` again: the same `len2`,
  `d`, `x`, `y` projections, the same `Affine {o, a, b: toward-face}` frame, and the same `Zero::Side`
  build. Only the `x.lo` clamp and the vertex origin differ. Nothing in the prose admits the copy.
  `cone`'s new `onto` (:6631) is a third spelling of "the cell's projection on an axis over its length²".
- `:6462` and `:6594` (Q1/Q7, likely). Two spike tests for one corner, with different levers (F1).
  I would have the decide be the acute corner's only spike test.
- `:6498-6536` (Q2, likely). The argument runs 38 lines over 30 lines of code. Its second bullet
  enumerates the separators in prose. Nothing makes a new separator kind come back to this list, so it
  is a hand-kept census of readers (the class to sweep: every "every separator signs …" comment).
- `:20694` (Q3, likely). The crossing control cannot red for any quadrant-region mutant (M8–M11 left it
  green). The coplanar leg refuses on the zero rate whatever the rectangle, and the pierced leg never
  reads the quadrant. With plane faces no other crossing at a shared edge exists. A curved partner would
  be needed.
- `:20333` `acute_lean_clears` (Q3, unsure). It gates on `4·K·ε` while the decide flips at about 12ε
  (window probe). Corners between them are asserted at their own ε only by `SKIPPED`/`None`, so F1's
  window is outside every row's premise.
- `:14055` (Q4, unsure). The carrier arm's "the piece off the shared edge…" comment still describes a
  convex corner's two pieces "to 170°". At an acute corner with a shared edge there is now no such piece.
  It still reads true for obtuse corners.
