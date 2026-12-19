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
