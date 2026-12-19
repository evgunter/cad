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
