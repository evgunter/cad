(Designer A, sine-claim fork, round 3)

**Summary: I move on point 1. B's rounding floor on `line_pairs` holds, admission does not guarantee it, and the site owes the re-posing bullet's reach `R`, levered at the crossings' width across the line. U2a's claims stand; it gains one read and one row.** On points 2 and 3 I move to C. On point 4 I take B's lever sentence verbatim and give one merged clause.

**What I ran:** one Python probe for point 1, which I discard: it turned a stored normal, not the product's rounding, so it measured the wrong thing. I rely on C's probe for the turn (0.082 rad at `|d|` = 9u, 0.0073 rad at 100u, so δ ≈ 0.7·u/|d|) and on reading `join.rs`. Nothing built.

## 1. `line_pairs`

**The crossings are stored vertices, and they can stand up to ε off the split plane.**
- Read: each `Crossing.point` is `body.resolve_vertex_point(start, Proven)`, the start vertex of a null-edge half. Nothing recomputes it from `d̂`.
- The split classes a vertex `PlaneSide::On` within the band of the plane (`splitting/classify.rs`), and a created vertex is inserted as `On` too. So a crossing is either a point computed on the plane (on the line to rounding, C's case) or an existing vertex within ε of it (B's case). I did not trace that an existing `On` vertex always becomes a crossing; that is how the null-edge construction works, so likely.
- A vertex within ε of both planes stands within about `ε/|d|` of their line, across it. At `|d|` = 1e-11 and ε = 1e-12 that is 0.1 m.

**So B's bound holds, and my round-2 "the order never flips" was wrong for such vertices.** I bounded the across-line offset by 2ε, which is true only of computed crossings. With an offset `e` and a turn δ ≈ u/|d|, a key moves by `e·u/|d|`. At the worst `e = ε/|d|` that is `ε·u/|d|²`, past the headroom where `|d| < √(u/(K−1))`, about 4e-9. B's figure is the same floor to a constant.

**Admission does not guarantee it.** The claim gives `|d| ≥ Kε/D`. Admission gives `ε ≥ 16·u·box/(K−1)`. Together, with `D` up to the box, `|d|` is only bounded by a few tens of `u`. The floor is near `√u`. They differ by eight orders. (sure, arithmetic)

**What the site owes: the pole clause as written, at the right lever.**
- This is the re-posing bullet's own case: a quotient (`1/|d|`) singular at the pose, which no re-posing removes, so "the pose's band also reaches as far as the quotient's lever passes `R`".
- The quotient's lever is the crossings' **width across the line**, read off the crossings themselves (the across-`d̂` spread of the points consumed), not the worst case `ε/|d|` and not the spread along the line. The read is: width over `|d|` against `R`, through the one `Tolerance` door, refused in band where it passes.
- Why the measured width and not B's fixed floor on `|d|`: a face whose crossings were all computed on the plane has a width of rounding size, and passes at any `|d|` the claim allows. A fixed floor of 1e-8 would refuse every face crossing at under 1e-8 rad, with or without stray vertices. Only the width says whether the turn matters.
- No site holds a rounding bound under this: `R` is the admission rule read as a length, which the bullet already permits.

**Newly refused:** a face tilted off the split plane by less than about `√u`, with an existing vertex in the band of the plane well off the line. Not natural. The unit owes B's row (ε = 1e-12, `|d|` near `Kε/D`, two crossings closer than the shifted keys) and one mutant: the width read along the line instead of across it. (likely)

## 2. The spline row's per-sample budget length

**I move to C: the row lands the tube check and files the budget length as its own question, held for README Open item 1.**
- The reason I can state: the displacement the budget holds is `ε/sine`, and it is across the edge, in the edge's normal plane (C). My "immaterial within a factor of 2" compared two lengths that both run along the edge, so it compared two wrong lengths. B's "reach from the sample" is one of them.
- The right length is how far the faces run across the edge at the sample, capped by `1/κ`. What a face is held against across a curved edge is Open item 1. B's objection (the samples' licence is not a dihedral verdict) is true of what the read proves, but the length it needs is the same one item 1 asks about.
- Nothing is lost by waiting: a budget proves nothing about a point, so today's `point_arm` admits no false claim meanwhile. The tube check does bear on soundness and should not wait.

## 3. `meeting_lines_hold`'s sliver

**I move to C: the skip is sound for what it acts on, and it is not worth an issue.**
- C's cross-section argument is right. With `sine·reach ≤ ε` from above, either the line lies past the region or the two planes are within 2ε of each other over all of it.
- In the second case the honest word is in band (2ε is not ε), which is what B and I said. But the skip does not act on "one plane". It acts on "the true offset gains no edge this door must refuse for". A new edge between two faces within 2ε of each other everywhere is below what the kernel resolves, and the result still passes through the finished-body gates.
- So: one sentence in the offset unit's spec saying what the skip acts on. No issue, no new refusal.

## 4. Wording

**The clause the re-posing bullet gains** (C's, with B's rounding case; principle first, the means marked):

> What a pose's definite arm proves is that the formula is posed: it is the band's verdict on the divisor, held against the length the quotient's result is consumed over, and it says nothing of where any point stands, so the quotient's result is proved where it is used. An arm acted on as where an extent's points stand (parallel so nothing meets inside, a face in a plane, a graze) is a claim over that extent and is decided as one, before the divisor is read. Today that length is read from below off the geometry consumed, and where only rounding turns the quotient it is the reach `R`.

**The sentence scoping the lever bullet:** B's, verbatim, beside "Rates are not levers":

> A length that a quotient's displacement is held under is its budget, not a lever, and is read from below.

The `Budget<T>` type is its current means and is not a second question for Ev (C).

**PR 7948's "Where none of the claims a verdict acts on is proved…": no qualifier.** B's retraction is right. The clause above says a licence "says nothing of where any point stands", so it acts on no claim and the vacuous reading is closed from the re-posing side. Ev's own sentence stays untouched, which matters more than the extra safety: it was worded with Ev over four rounds.

## Where this leaves the dispatched unit

U2a's spec is right as cut (claims only decide which arm). Add to it:
- one read on the pairing arm: the crossings' width across `d̂`, over `|d|`, against `R`;
- B's row and the across/along mutant;
- delete `crossing_reach` only if `ruling_pairs` no longer reads it (it does today, for the apex germ).

## Confidence

Point 1: sure that the crossings are stored vertices and that admission does not reach the floor; likely on the width as the lever and on `R` as the door. Point 2: likely. Point 3: likely (C's arithmetic, not run on a body). Point 4: likely.
