
**Verdict: APPROVE-WITH-FIXES.** No crossing pair of a real or tier-3-valid body was certified. The mathematics of both readings is sound. The findings are one guard that is missing, concessions that are looser than stated, guards no row holds, and one wrong explanation in the PR body.

Line numbers are on the frozen head, in `crates/topo/src/injective.rs` unless stated.

## Correctness

**MINOR 1. The hull fallback drops a guard its sibling keeps. Demonstrated on a stated face; sure of the reading, unsure any body reaches it.**
- `bowed_across` (25883) takes the outer loop's hull when `closes` is true.
- `face_extent` trusts that hull only behind `on_nappe` and `on_canonical_sheet`, since a lift run through a pole has rows on the twin sheet.
- On a unit sphere, an unshared edge across the lines gives `Unread` when stored on the canonical sheet. The same edge stored as `(u+π, π−v)` gives `Off`: it is judged clear of the run and never seen.
- This is claim 1's hole. The fix pass should at least say why no body reaches it.

**MINOR 2. "One ε for the pair" is not what is held. Demonstrated on stated faces; likely for bodies.** (457, and `bows_off`'s "What is conceded")
- *The wrong object is measured.* Off a plane, `off_carrier` (26219) reads the stored curve. The line leaves the face at the edge's image on the face. The two may stand ε apart again, so up to 2ε is possible. The carrier arm decides `ψ` along the image.
- *Often nothing is measured.* `off_carrier` is called only when the slope reads the wrong sign.
  - Past one end with a clean slope, an arc stated 1.8ε, 30ε and 10⁴ε off all read `Off`.
  - Between two ends, rulings past the cut by the same amounts certify.
- Tier 3 rules out the large values. The text should say what rests on tier 3, and that both residuals count.

**MINOR 3. A tie's name is read when one own edge is common. Demonstrated by unit read, sure; two-ε consequence by inspection, unsure.** (26143)
- The docs and PR body say a tie is not read.
- With the wall owning {1, 11} and the cut {1}, or {1, 12}, the answer is `Off`. `named` returns `Common` for the first edge both hold.
- The rim's arc is then its class representative's, up to the tie's ε from the edge actually shared.

**NOTE 4. The split instead of the refusal moved nothing I could find. Demonstrated.**
- With `InSmaller` turned into `Unread`, 12 sweep tests of the PR's subject (new, re-pinned and formerly red) all pass at default ε.
- All 228 cuts of my cost sweep keep their verdict.
- Only two unit rows go red. The PR body presents it as needed at the tip. Either name a body that needs it or say none is known.
- It did not turn any cheap refusal into a spent budget.

**NOTE 5. No C¹ guard. By inspection, sure.** `bows_off` applies Taylor's theorem over a face's whole width. The second-order vertex reading guards the same step with `c1_chart` (24633). Validation refuses creased surfaces, so this is parity, not a hole.

**NOTE 6. The PR body explains the two lens rows wrongly. Demonstrated, sure.**
- It says convex and "zero at both ends, on the two arcs they share".
- With the between-two-ends reading off, the lens rows stay green. With the past-one-end reading off, both go red.
- The tree's comment (one arc, concave, falling) is the right one. The pins themselves turned rightly.

## Claims I tried and could not break

**Oracle (claims 3, 4, 6, 8).** Random cylinder, cone, sphere and torus walls against planes and large spheres.
- Covered: posed and unposed; sizes 1e-3 to 1e3 (capped at 100 at ε 1e-12); cuts from 0.1ε to 0.1 of the size deep; tilts up to about 40°; cones at and near the apex; periodic copies.
- 40,000 trials at 1e-9, then 50,000 at each of the three ε. A minority made a usable cell, about 10,900 of the first 40,000.
- No certificate was deeper than ε plus the evaluator's own rounding. The deepest at 1e-9 and 1e-6 was just under 1ε.
- It can go red: five mutants each gave 6 to 43 false certificates in 8,000 trials.
- Genuinely crossing cells were few. The barely-crossing range rests mostly on the PR's own rows.

**Copies (claim 2).** Overlapping parts are read in each copy and all must sign. Reading one copy only turns the round-wall row red.

**Bodies.** 114 cuts of a drum and a frustum all finish with the reading.
- I stopped the run without it at 103 cuts. By then 12 cuts had spent the pair budget: 3 drum and 9 frustum.
- The frustum gains are not in the PR body. Six of those nine still take 53 to 104 s (box shared) against 122 to 145 s refused, so they are not cheap.
- My ball and torus cuts refuse before this question is asked.

**Existing rows.**
- 19 of 19 named sweep rows pass at 1e-9. They include the changed tests, the cone cuts and the formerly slow reds.
- 8 of 8 sliver and graze rows pass at both 1e-6 and 1e-12.
- `injective::` and `clearance::`: 1,199 of 1,199.
- `work.py lint` is clean.

## Test quality: what my mutants show

Of 22 semantic mutants, 13 go red in the new unit rows, the lens rows or the lune row. Dropping the final "a line leaves by some edge" check is caught only by two older rows.

**MINOR 7. The tie row passes for another reason. Demonstrated, sure.** (56154)
- With the `Tie | Slit` check removed, the row and all 1,199 tests stay green. A tie also has no class, and that alone refuses past one end.
- Between two ends a missing class is allowed, so there the check is the only guard, and nothing tests it.
- The comment says "not signed, on either reading", and the PR body's table lists it as covered.

**MINOR 8. Three more guards are held by none of the 1,199. Demonstrated, sure; likely worth rows.**
- A collapsed vertex must be shared (26069).
- The cell must lie on the extent's own sheet along a periodic axis, i.e. a torus (26047).
- Curved edges are refused on such an axis.

**NOTE 9. The clip to the cone's nappe changes nothing. Demonstrated.** Without it the cone unit row, all 1,199 tests and the 19 sweep rows pass. The row's comment (55939) says it is red if the bend is read past `v = 0`. It is not, because the sign is already taken at the far end.

**NOTE 10. The chord arm is dead. No test reached it; likely unreachable.** (26164) A panic there never fired in the 1,199. Plane faces lift no chart image, and other faces' lines have an `iso`. As written it would trust a chord as a chart image.

## Style

- **Q1, matters most.** `bowed_across` hand-writes the ladder of whole turns that `turn_ladder` (5045) already is, with a different cap and margin. (sure)
- **Q7, matters most.** `Bowed::InSmaller(Option<Refine>)` is always `None` from `bowed_across` and always `Some` from `bowed`. That is two types in one, and callers match `InSmaller(_)`. (sure)
- **Q2.** `bows_off` carries well over 100 lines of argument for one function. The proof is good, but each caveat is an `if` far below its paragraph. A named edge-by-edge check would let each stand beside its reason. (likely)
- **Q2.** "It meets three copies at most" (25898) sits above a bound of 8. A closed hull may be longer than a turn, so the sentence is not why the code is safe. (likely)
- **Q5.** "Either face may be the one that bows": a plane face never reads, since it has no extent here. One clause would save the next reader the search. (likely)
- **Q7.** `face_extent` is recomputed on every `bows_off` call, several times per orientation and axis, at each pair left open. Not profiled. (unsure)
- **Q3.** `a_near_graze…` matches a refusal by searching its `Debug` text for `CrossingEscalated`. (sure)
- **Q6.** The timings table is from an older tip, and says so. The slow residues are filed.

## Ratings

- **Idiom and structure: 3/5.** Sound and well placed, but one long function, a second turn ladder and a two-meaning enum.
- **Test quality: 4/5.** Rows pair a certificate with a refusal, and most mutants die. The tie row, the torus-axis guards and the collapsed vertex are not held.
- **Honesty of docs and comments: 3/5.** Unusually open about limits. But "one ε", "a tie is not read", the cone row's "red if" and the lens explanation are each not so.

**Style questions exercised:** Q1 to Q8. Q4 was limited to `embedcone`, `embedgate`, `embedwalk` and the two lens comments.

## Not checked

- `topo`'s other library tests and its integration tests, and the rest of `sweep`.
- `editor-core`, `mesh`, `step-import`; clippy and the gate scripts.
- The 70-cut table, `review_curved` and the torus cap timings.
- `Interval` bodies, spline walls, a body with tied curved edges, and any body whose lift passes a pole.
- Tier 3's own bounds, which findings 2 and 3 lean on, were read from the docs and not run.
