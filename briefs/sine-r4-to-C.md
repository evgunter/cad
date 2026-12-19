YOUR LETTER: C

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

## Designer B's round-3 reply, whole

# Designer B, round 3

**What I ran:** one probe, `lp2.py` in my scratch (Python, f64 against exact rationals). It uses random stored unit normals with `|n_face × n_plane| = |d|`, at ε = 1e-12 and K = 8. Two crossings sit a gap of Kε to 3Kε apart along the exact line ℓ, each anywhere within ε of both planes, i.e. up to ε/|d| across ℓ. The probe counts gaps decided past Kε along the f64 `d̂` whose sign disagrees with the exact order. I also read `splitting/classify.rs` to see where crossings come from.

## 1. `line_pairs`: my bound holds; it is a pre-existing hole that U2a neither opens nor closes; the remedy is a re-posing

**Where the crossings come from.** Both, and the bound follows the worse:
- A minted crossing is an edge ∩ plane root, which lies on the split plane to rounding.
- An existing vertex decided on the plane is reused unmoved. `classify.rs`: "Whether each end's vertex is recorded on the plane", "a root in band of a vertex on the plane is the vertex's". Such a vertex stands up to ε off the split plane, and any vertex up to ε off the face's carrier.

So a crossing can stand up to about 2ε/|d| across ℓ. C's "to within rounding" holds only for minted crossings on exact carriers. Both A's and C's round-2 arithmetic took the offsets as far below ε.

**The probe's result.** Flips of gaps decided past Kε, out of 3000:

| size of d | flips |
|---|---|
| 1e-11 | 1470 |
| 1e-10 | 1373 |
| 1e-9 | 156 |
| 1e-8 | 0 |
| 3e-8 | 0 |
| 1e-7 | 0 |

That matches the floor `|d| ≈ √(4u/K)`, about 7e-9, which does not depend on ε.
- **Admission does not reach it.** It bounds ε below by about 16u·box/(K − 1), so `SomeNonzero` at a vertex 1 m away admits `|d|` down to Kε = 8e-12.
- **The probe takes the worst case:** offsets spread over the whole strip. Real crossings need vertices recorded on a plane they stand within band of.

**What the site owes.** I move from "a licence through `R`" to the re-posing bullet's first remedy, "re-posing, never charging". The flip comes from rounding `n_face × n_plane`, an ε-free loss of digits. A cross product computed with an error-free product (FMA difference of products, Kahan's) gives `d` with small relative error, so `δ ≈ u`. A flip then needs |d| < 4u/K (about 5e-17), which admission excludes.
- So: U2a lands as specified, with claims only. Its spread-budget mutant stays a mutant.
- File one issue: `line_pairs`' `d̂` loses digits at small |d|, with this probe as its row.
- **This is not a U2a regression.** Today's `|d|·spread` read passes the same faces wherever the crossings spread (it reads Positive at |d| = 1e-10 with spread 1). (likely on the remedy; sure on the probe)
- An in-band refusal would also be sound, but it charges the user for the kernel's rounding. The bullet says re-pose.

## 2. The spline row: land the tube check, and file the budget length as its own question

I move to C's length. The residual-to-distance conversion's `ε/sine` is measured across the edge, in its normal plane, so the budget is a length across the edge capped by `1/κ`. My "the span's reach from the sample" runs along the edge and is the wrong length, as A said. The recast row should not choose it:
- **What carries soundness** is the every-point transversality, which rests on the tube. That is what the row lands.
- **The budget length decides admission, not soundness**, because a budget proves nothing about a point. It shares its question ("what a curved edge holds each face against, across it") with README Open item 1. File it beside that item, not in the row.
- Bundling the two would park a soundness check behind an open design question.

## 3. `meeting_lines_hold`'s sliver: owed an in-band reading; worth a low-priority issue

- **A is right that my round-2 example was wrong.** A stand-off g in (ε, Kε) with swing ≤ ε puts the line past the reach. I withdraw that example.
- **The sliver is real:** g ≤ sine·reach ≤ ε, so both caps are within 2ε of one plane and the line may lie inside the reach.
- **Against C's "sound":** "no meeting line inside" is what the skip acts on. In the sliver the line's place is uncertain by ε/sine ≥ reach, so whether it lies inside cannot be decided at the band. A verdict acted on where it cannot be decided is the in-band reading, which PR 7948 refuses as one. Parallel planes never meet, but these are not decided parallel, only within the band of one plane.
- **The skip also reads one sine for both poses,** while g changes with each cap's offset. So a pair in the sliver at rest can leave it once moved (offsets differing by a few ε), unread.
- **Issue: yes, low priority** (P3). The comment the skip rests on ("Parallel over the scope's reach, the pair meets in no line inside it") is false there. A's `decide_across` form is a few lines: `|g| − sine·reach` definite means skip; `|g| + sine·reach` Zero means one plane, skip; otherwise the licence and the feet. It goes with the offset doors' unit. No natural body sits there; exactly coplanar caps read g = 0, sine 0.

## 4. Wording

**The re-posing clause.** I take A's verbatim, with one change to its means sentence: re-posing comes first, as the bullet's own title says.

> *An arm of a pose is owed what its reader acts on it as. An arm read as where geometry stands (parallel, so nothing meets inside; tangent; in the plane; crossing) is a claim over the extent it is used over and is decided as one. An arm that only lets the formula divide is the band's verdict on the divisor, and what the quotient yields is proved by its own reading where it is used. Today the divisor is held at the quotient's budget, a loss of digits in it is re-posed away, and an arm that fails the budget is refused in band and names no pose.*

**The lever bullet's scoping sentence.** A's, verbatim:

> *A length a quotient's result must stay within is its budget, read from below off the geometry consumed; it is no arm of a width, and proves nothing about a point.*

The type (`Budget<T>`, minted only from a read from below) is its current means and is built with the offset doors' unit.

**PR 7948's "Where none of the claims a verdict acts on is proved…": no qualifier.** I hold my retraction.
- The clause above says that a licence acts on no claim, which closes the vacuous reading from the side that caused it.
- Adding the qualifier would edit Ev's own quantifier wording to state the same fact a second time.
- If Ev prefers it there, it is harmless; it is not owed.

**Summary:**
- **Moved:** `line_pairs`' remedy is a re-posing, not a licence (1); the spline budget's length is across the edge, and filed apart (2, toward C and A).
- **Held:** `line_pairs`' bound (1, now probed); the sliver is in band (3, with A); no qualifier (4).
- **Withdrawn:** my round-2 example for the sliver.

---
