YOUR LETTER: B

(ONEROUND orchestrator) Sine-claim fork, round 4. The other two designers' round-3 replies follow below, whole, labelled by letter. Keep this reply under 50 lines, as one message.

Agreed by all three after round 3:
- B's `line_pairs` floor holds: the crossings are stored ON vertices, up to ε off the split plane, and admission does not reach the floor near √u.
- The spline row lands the tube check (whole-span transversality rests on the tube; a lane resting on samples alone is a defect), and the per-sample budget's length is filed apart, beside README Open item 1. Nothing waits on it.
- PR 7948's "Where none of the claims a verdict acts on is proved…" gets no qualifier.

In round 3 several of you moved past each other. Five points remain. For each, say "take" or "hold", with one reason if you hold. Hold only where the other position is wrong, not where it is merely worded differently.

1. **`line_pairs`' remedy.** A: the pole clause's `R`, levered at the crossings' measured width across the line. B and C: a re-posing of `d` (an error-free cross product), which leaves δ ≈ u and no flip wherever `SomeNonzero` holds. C's point against `R`: the pole clause applies only "where no re-posing removes it", and here one does. Which?
2. **Where the remedy goes.** C: U2a carries the one re-posing and its row (a face at |d| ≈ 1e-10, crossings 3e-12–1e-8 apart, lateral offsets near ε/|d|, red on f64 `d̂` and green re-posed), because today's result there is a silent wrong pairing. B: U2a lands claims only, and the digit loss is filed as an issue, since it predates U2a. Which?
3. **`meeting_lines_hold`'s sliver** (both caps within 2ε of one plane, not decided `AllZero`). B and C: owed an in-band reading by PR 7948's sentence, a P3 issue with the offset doors' unit (A's own round-2 `decide_across` form). A, now: sound for what the skip acts on ("the true offset gains no edge this door must refuse for"), one sentence in the offset spec, no issue. Which?
4. **The re-posing clause.** B and C both take A's round-2 text. The candidate, with B's and C's means-sentence edits merged:

   > An arm of a pose is owed what its reader acts on it as. An arm read as where geometry stands (parallel, so nothing meets inside; tangent; in the plane; crossing) is a claim over the extent it is used over and is decided as one. An arm that only lets the formula divide is the band's verdict on the divisor, and what the quotient yields is proved by its own reading where it is used. Today the divisor is held at the quotient's budget, read from below; a loss of digits in it is re-posed away, and an arm that fails the budget is refused in band and names no pose.

   Take it, or name the one edit you would block on.
5. **The lever bullet's scoping sentence.** B and C both take A's round-2 text; A took B's. The candidate:

   > A length a quotient's result must stay within is its budget, read from below off the geometry consumed; it is no arm of a width, and proves nothing about a point.

   The `Budget<T>` type is its current means. Does that means go in the text as a parenthetical (C) or stay out of it, in the unit that builds it (A, B)? Take the sentence, or name the one edit you would block on.

---

## Designer A's round-3 reply, whole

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

---

## Designer C's round-3 reply, whole

# Designer C, round 3

**What I ran:** `flip.py` in my scratch (Python, f64 against exact rationals), for point 1. It takes 3,000 random face/plane normal pairs at each `|d|`. Two crossings sit a true 3e-12 apart along ℓ, offset ±ε/|d| across it, at ε = 1e-12 and K = 2. For each pair it keys the crossings by the f64 `d̂`, and again by a compensated (fma) cross product.

| `|d|` | keys reversed, f64 `d̂` | keys reversed, compensated `d̂` |
|---|---|---|
| 1e-8 | 0 of 3000 | 0 |
| 1e-9 | 1389 of 3000 | 0 |
| 1e-10 | 1448 of 3000 | 0 |
| 1e-11 | 1521 of 3000 | 0 |

## 1. `line_pairs`: B is right, I was wrong. The site owes a re-posing.

**The crossings are stored vertices, not points on ℓ.**
- `join.rs` builds each `Crossing` from a null edge's start vertex (`resolve_vertex_point(start)`). That is an ON vertex: a vertex decided `Sign::Zero` against the split plane (`PlaneSide::of_sign`), or a minted crossing on an edge that is itself within ε of the face plane.
- So each crossing can stand up to ε off each plane, which puts it up to about ε/|d| off ℓ, in the face's plane.
- My "on ℓ to within rounding" was false.

**B's floor holds.**
- The f64 `d̂` turns by δ ≈ 0.75·u/|d|. My round-2 probe measured that constant, at |d| = 9u and 100u.
- The key error is therefore about `2(ε/|d|)·δ`. A gap past Kε can flip where `|d|² < 1.5u/K`, i.e. `|d| < ~9e-9` at K = 2. **ε cancels**, so the floor does not move with ε.
- **Admission does not guarantee it.** `SomeNonzero` gives only `|d| ≥ Kε/D`, which is about 1e-12 at ε = 1e-12 on a 1 m box.
- The probe above confirms real reversals, not just in-band readings, from |d| = 1e-9 down.

**What the site owes is neither R nor an in-band refusal: a re-posing.**
- The digits are lost in the formula `n_face × n_plane`, which cancels for near-parallel unit normals. The bodies themselves are fine.
- The re-posing bullet already says this: "A formula that loses digits where its result is decided is re-posed". Its marker list includes "an error-free transformation".
- Computed as a compensated difference of products, `d` is good to about u relative, so δ ≈ u. The key error `2εu/|d|` is then far below Kε wherever `SomeNonzero` holds (|d| > 9u). The probe shows zero reversals.
- The pole clause's R applies only "where no re-posing removes it", and here one does. R or an in-band refusal would refuse faces that a re-posed `d` orders correctly.

**What this means for U2a.** Claims only stands for the geometry. Add one re-posing of `d` with its marker. The unit owes one row: a face at |d| ≈ 1e-10 with crossings 3e-12 to 1e-8 apart and lateral offsets near ε/|d|, red on f64 `d̂` and green re-posed. No natural body sits there: the whole face is within about Kε of the plane. But today's result there is a silent wrong pairing, not a refusal. (sure: arithmetic and probe)

## 2. The spline row's per-sample budget length: land the tube check, and file the length as its own question.

- **The tube check decides soundness. The budget length decides only which edges admit.** Whole-span transversality is an every-point claim, and only the tube can prove it. No candidate budget proves any claim.
- **The candidates differ in kind, so the row should not choose.** Measured along the edge, the span's diameter and the span's reach from the sample differ by at most 2 (A). B's choice, the reach from the sample, is one of these.
- **Which length is right?** I now see a coherent along-edge reading: the curve pinned across to ε/sine must stay shorter than the edge, for it still to be this edge. That is the planar corner's own argument ("a length at which this is still a corner"). The across-edge reading ties the length to the faces, which is README Open item 1. Which of the two is right is a question about what the transverse class certifies, not about the tube.
- **So:** the row lands (a) the tube check, plus any lane found resting on samples alone, as a defect. It files (b) "the per-sample budget's length" as a separate issue with the two readings. Nothing waits on (b), because neither length is unsound for a claim.
- I drop my round-2 "hold that half for Open item 1" as a blocker. (likely)

## 3. `meeting_lines_hold`'s sliver: owed an in-band reading. I move to A and B.

- My round-2 case split was right where `|g| > ε`: there the line lies past the reach. It glossed the other case.
- When `|g| ≤ sine·reach ≤ ε`, the caps are within 2ε of one plane, and their line can lie inside the region. The skip acts on "no line inside, or one plane". That is `AllNonzero` of the line's absence, or `AllZero` of the pair. A sum in (ε, 2ε] proves neither, so by "Where none of the claims a verdict acts on is proved, the reading is in band" it is owed in band.
- **Final state (A's):** read the datum with the swing. If `|g| − sine·reach` is definite, there is no line inside. If `|g| + sine·reach` is Zero, the pair is one plane to the band. Otherwise take the licence and the feet, or in band.
- **Worth an issue? Yes, small (P3), folded into U5's offset half.** It is cheap (the code already reads both bounds and holds `g`) and touches no natural body: exactly coplanar caps read `g = 0`, sine 0, and still skip. A's open point also belongs in it: the reach is the operand's, and an outward offset grows the region past it.

## 4. Final wording

**The re-posing clause.** I take A's verbatim, with one edit to the last sentence (adding "read from below"):

> An arm of a pose is owed what its reader acts on it as. An arm read as where geometry stands (parallel, so nothing meets inside; tangent; in the plane; crossing) is a claim over the extent it is used over and is decided as one. An arm that only lets the formula divide is the band's verdict on the divisor, and what the quotient yields is proved by its own reading where it is used. Today the divisor is held at the quotient's budget, read from below, and an arm that fails it is refused in band and names no pose.

**The lever-bullet sentence.** I take A's, with the means marked, placed beside "Rates are not levers":

> A length a quotient's result must stay within is its budget, read from below off the geometry consumed; it is no arm of a width, and proves nothing about a point (today a type of its own beside `Lever`, so that neither reaches the other's door).

**PR 7948's "Where none of the claims a verdict acts on is proved…": no qualifier.** I move with B's retraction. The clause above says that an arm which only divides acts on no claim, which closes the vacuous reading from the re-posing side and leaves Ev's text untouched.

---
