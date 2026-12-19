(Designer A, sine-claim fork, round 2)

**Summary: I move on question 1 at the offset doors (B and C are right there), hold on `line_pairs` (claims only), and move halfway on the spline row (C's budget answers my hinge objection, but the row still should not go as written).** Ran: one arithmetic probe for question 2 (below). Read: `ScopeRegion::reach_from`, `ssi::point_arm`, `offset_axial::corner_arms`. Nothing built.

## 1. The definite arm where a formula divides

**I move: it is a licence (B) / budget (C), wherever what the quotient yields is then proved by its own reading.** The fact I can state without the question: my own exemption ("a selection: the result is re-decided with none of that sine in it") already covers every offset door, not only `meeting_lines_hold`. `solve_planar_corner` verifies its point by `offset_together_concurrence`; `cap_pair_corner` verifies against both full planes and `offset_axial_concurrence`; `analytic_root` verifies `offset_corner_on_surface`. Each is a length with no sine in it. I applied the exemption to one site and should have applied it to four.

**C's premise 2, against my position: it holds, and it corrects my first report.** I wrote that a `SomeNonzero` at `p` proves `sine ≥ Kε/|p − c|` and so serves the division. That bound is at the claim's own lever. A some-point claim passes up to a larger extent, never down, so a claim proved at a far vertex of the face says nothing at the crossings' spread. My "one decision serves both uses" is withdrawn.

**My strip, against B and C: it holds, and neither B nor C is hit by it.** It shows that a number read from below must never be *acted on as geometry*. Both of them decide `line_pairs`' geometry by claims, so on the strip no reader takes the crossing arm.

**The final state that survives both:**
- An arm read as where geometry stands is a claim over the extent it is used over, decided from the stand-off, never from divisor × lever.
- An arm that only lets the formula divide is the band's verdict on the divisor at the length the result is used at, and the result is proved by its own reading there.
- A licence that fails words no pose (B). Its refusal is in band or "not resolved against its edges".

**Where I still hold apart:** a site whose definite arm's result is consumed with no reading of its own does not have a licence; it has a claim. In the list that is `line_pairs`' pairing (question 2) and the spline class gate (question 3).

## 2. `line_pairs`: claims only

**B's second-order argument is right; I checked it.** The division there yields a direction, not a point. Two crossings lie within ε of the section line, a distance `s` apart along it. Projected on an axis off the line by `δ`, their key difference is at least `s·cos δ − 2ε·sin δ`.
- Probe (Python, ε = 1e-9): at δ = 0.1 rad the difference moves by 0.5% of `s` plus 0.2ε (s = 1e-8: 2.5e-10; s = 1: 5.0e-3 of 1). At δ = 0.3 rad, 4.5% plus 0.6ε. The order never flips for `s > 2ε·tan δ`.
- How large can δ be? The stored planes are exact, so only rounding turns `d̂`: about `u/|d|`. With `SomeNonzero` at any known point of the face, `|d| ≥ Kε/far`, so δ ≤ `u·far/(Kε)` = 1e-5 rad at far = 1 km and ε = 1e-9. Even C's own measure (move a plane by ε at the claim's lever) gives δ < 1/K = 0.1 rad.
- So the order needs `d` only as a direction, and the claim supplies that. C's retained budget on `|d|·spread` would refuse a face that crosses the plane with crossings close together, and it buys nothing. The lever it uses is also along the turn's own line. (sure for the arithmetic; likely that no other reader of `d̂` exists in `line_pairs`: I read `pair_along_line` and `sort_along_line`'s use only)

## 3. The spline lanes' parked row: recast, not dispatched as written

**What the per-sample read guards.** `feet_transversality` and its siblings decide `sin θ · point_arm(κ, extent)`, where `point_arm` is `min(1/κ, extent)`. A definite sign passes the sample through the transverse class's gate; `min_sin` is reported. Nothing is divided by it at the certificate.

**I move on what the length is.** I called the edge's extent a lever along the hinge. C's distinction answers that: as a budget (the length the curve's displacement `ε/sine` must stay under for it still to be this edge) it is no arm of a width, and the kinematic objection does not apply to it.

**I hold that the row's remedy should not go as written, for a different reason.** As a budget, the span's diameter and the span's reach from a sample differ by at most 2 (any point of a set reaches at least half its diameter). No claim is proved by either, so no soundness separates them. The row's reason was PR 7661's rule for a datum read at a point, which is a rule for a claim's lever. A P1, cost-H unit that newly refuses valid edges for a factor of at most 2 in a conventional length does not earn its place. C's "the old admission was unsound on its side" does not follow under C's own reading: a budget admits nothing about a point.

**What proves transversality over the span:** the uniqueness tube (limb 3), a bound from below on the crossing sine over its box chain, which is a bound over a cover. Seven samples prove it at seven points. Recast the row as that check: for each lane, does a tube run, and is any every-point use resting on samples alone. If one is, that is a claim about a function that is not a stand-off, and it goes to Ev with README Open item 1. (likely; I did not trace each lane's tube)

## 4. `meeting_lines_hold`'s Zero arm

- **C's open check: yes.** `ScopeRegion::reach_from` returns `LeverBounds::Between`. `above` is `ExtentBall::of_cover_from(hull of the scope's face covers, pivot)`, the cover's far distance; `below` is the farthest vertex. `decide_levered` serves Zero at `above`. (sure, read)
- **B's example is wrong; a narrower case is right.** Two caps standing off by `g` in (ε, Kε) with `sine·reach ≤ ε` meet at `g/sine ≥ g·reach/ε > reach` from the pivot. The line is outside the reach and the skip is correct. The skip under-proves only where `g ≤ sine·reach ≤ ε` in one of the two poses: the caps are within 2ε of one plane over the whole reach, and their line can lie inside it. The code never reads `g`. That is a pair within the band of coplanar, read as "no line" where the honest answer for a sum in (ε, 2ε] is in band.
- **Final state:** the skip reads the datum with the swing, as `decide_across` does: `|g| − sine·reach` definite (no line inside), or `|g| + sine·reach` Zero (one plane within the band); else the licence and the feet. No body someone writes naturally sits in the sliver: exactly coplanar caps (a 180° revolve) read `g = 0`, sine 0, and stay skipped. (sure, arithmetic; not reproduced)
- **Unchecked:** the reach is the operand's, and an offset outward grows the region past it.

## 5. Ratified text

**The lever sentence.** "A lever is never shorter than the region its verdict governs and no longer than the site's own measure of it" is on main as well as in PR 7948. Read literally it forbids every inexact from-below read: `corner_arms` (planar door), `piece_reach_bounds(..).below()`, and `point_arm` where the extent is `edge_extent_inf`. On a line or circle edge the bound is exact and nothing conflicts. So C is right, and the conflict is independent of this fork.

**Smallest change: scope the sentence by saying what a budget is; the type is its current means.** I agree with C's lean, with one argument beyond C's: the direction is the whole meaning. A width is sound from above and a budget from below, the code picks between them at each call by `.below()` or by the both-bounds pair, and one `Lever` type lets either be handed to the other's door. A `Budget<T>` minted only from a from-below read makes that a compile error (DESIGN `[unrepresentable]`). (likely)

Suggested sentence for the lever bullet: *A length a quotient's result must stay within is its budget, read from below off the geometry consumed; it is no arm of a width, and proves nothing about a point.*

**The clause the re-posing bullet gains** (after "divides only on the pose's definite arm"):

> *An arm of a pose is owed what its reader acts on it as. An arm read as where geometry stands (parallel, so nothing meets inside; tangent; in the plane; crossing) is a claim over the extent it is used over and is decided as one. An arm that only lets the formula divide is the band's verdict on the divisor, and what the quotient yields is proved by its own reading where it is used. Today the divisor is held at the quotient's budget, and an arm that fails it is refused in band and names no pose.*

The last sentence is the current means. I drop my first report's proposal to widen the selection sentence: this clause says the same thing without touching it.

**PR 7948's "Where none of the claims a verdict acts on is proved…"**: unchanged. B's vacuous reading is closed by the clause above, which says a licence acts on no claim.

## 6. `cap_pair_corner` on a meridian arc

**The arithmetic stands.** A point of a meridian arc at polar angle φ from the pole stands `r·sin φ` from the axis, the two caps' common line at rest, and its chord from the pole is `2r·sin(φ/2)`. The far chord of a pole-to-pole arc is `2r` and the greatest distance from the axis is `r`: a ratio of 2. For a quarter arc it is √2.

**No outcome moves, because the arm is a budget and I no longer ask it to be a claim.** `corner_arms` (axial door) holds each reach at both bounds, exact on a circle arc, so the decision is `sine · chord` exactly, today and after. Under my first report's claim reading the window `sine·r ≤ Kε < 2·sine·r` would have refused; that reading is withdrawn with question 1. One thing this arithmetic still shows: the same corner has the axis edge among its arms on a solid lune, and every point of that edge lies in both caps. A length that no point is displaced over is only coherent as a budget, which is the evidence for C's reading at this site.

## Where the three of us now stand, as I read it

- Agreed by all three: classify by arm; a geometry arm is a claim from the stand-off; a licence words no pose.
- A with B against C: `line_pairs` keeps no budget (settled by the arithmetic above, unless C finds another reader of `d̂`).
- A against C, B silent: the spline row is recast as the tube check, not dispatched as written.
- A with C, B silent: budgets are scoped out of the lever sentence, with a type as the means.
- B's `meeting_lines_hold` defect stands in a narrower form than B stated.

## Confidence

Question 1's final state: likely. Question 2: sure for the arithmetic. Question 3: likely. Question 4: sure for both readings of the code and the arithmetic. Question 5: likely. Question 6: sure.
