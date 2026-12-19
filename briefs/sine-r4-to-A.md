YOUR LETTER: A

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
