REVIEW of PR 11896 at 5a7becb0bc. Verdict: **APPROVE-WITH-FIXES**. No MAJOR. No false certificate found.
The fixes are one vacuous test row, one row and several docs that the PR made false, and a decision on the quarter turn's dial. The cost regression is as the body says; whether to land before the walk's cure is yours to weigh.
Probes: branch `review/arcsine-folds-1`, `probe/review-11896/` (README there). Base = merge base 883445cd422. Optimised builds at opt-level 1, so my seconds are not the body's.

## MINOR

**M1. The origin row's headline case cannot fail.** DEMONSTRATED, sure. `rule_d_folds_no_angle_whose_direction_may_have_no_length` (sym.rs:9247) asks `cos(atan2(λ²b, λ²)) − 1/√(1+b²)` and wants "numeric". The tier cannot prove that identity at any λ, 0.5 included, for `direction_angle` either: `√(λ⁴(1+b²))` does not lose its λ². With the premise deleted from `whole_angle` both λ²b rows stay green; only the `atan2(l, b)` row reds. The body cites this example. Asked SQUARED (`cos² − 1/(1+b²)`) it is a real test: proven for `direction_angle` at every λ; not for the bare `atan2`, and proven there under the mutant. (The premise itself is held by two other rows.)

**M2. A geom-brep row and its doc are now false.** DEMONSTRATED, sure. `pcurve_cache/radial_reader_rows.rs:168-170`: "Along `±cv` the angle is `atan2(±1, 0)`, no form the tier folds". The quarter turn folds exactly that. I asked the row's own reading: at `cv` and `−cv`, all three parameters, the azimuth less π/2 (3π/2) is a PROVEN zero and the image maps back onto the line as a PROVEN zero. The `folds = false` arm still checks only a 1e-14 bracket, so a real gain is unpinned and the text says it does not exist.

**M3. The quarter turn can lose an identity that main proves, and no retry gets it back.** DEMONSTRATED, sure; reach in documents unsure. It sits under `trig_of_atan`, so the kept-atom attempts keep it. Seed 1 case 398, at the structural question's own budget (64/128): main proves at Early/0; the head nothing on any attempt; with the quarter turn alone off, Early/0 again. Counts over 4,593 drawn identities at four budgets, main's ladder:
| budget | head alone proves | main alone proves |
|---|---|---|
| 4096/128 (the drive's) | 37 | 0 |
| 256/128 | 35 | 0 |
| 64/128 (the question's) | 42 | 1 |
| 24/32 (nobody's) | 41 | 2 |
One of the two at 24/32 (seed 2 case 499) is an arcsine's: it closes with `trig_of_asin` shut and rules A and G ON. No attempt of the head's ladder runs that set, which is main's first attempt. So "too long a closed form leaves the atom" holds at the node, not for what is built over it. Claim 6 as briefed is therefore not strictly true, though nothing was lost at the drive's budget.

**M4. A fold tried and thrown away can cost a minute.** DEMONSTRATED, sure; reach in documents unlikely. An inverse function inside an inverse:
- `sin(3/2·asin(cos(5/4·asin(r/(1+p²)))))`: 2.9 s and 230 MB on the first attempt, 0 ms with the dial shut, and the result is one atom, so nothing came of it.
- Seed 2 case 1070 (such a term beside `4·asin(p·sin p)`): 50 to 67 s against 0; proven both ways.
- 11 of 4,593 asks passed 1 s here (worst 67 s), against 7 of about 35,000 on main (worst 5.7 s).
Nothing bounds the first attempt's work: `RING_WORK` is the wide ring's alone. Ordinary shapes are free: `cos(q + 2·asin √((p + r·sin q)/2r))`, `16·asin p + 16·asin q`, three arcsines at 3/4 (41 ms).

**M5. The split's reason for ending is false as written.** BY-INSPECTION, sure. turn.rs:257 "The closed form holds no `sin` or `cos` atom, so the product rewrite finds no pair": X may hold one (`asin(p·sin q)`), and then there are pairs. The recursion does end, since the rest has a term fewer. What bounds the product rewrite after it is `STEPS` and the budget. The module doc's own termination argument (turn.rs:68, "its atom is one symbolic atom") is false for a sum that folds. No draw failed to end, and none was wrong.

## NOTE

**N1. Cost claim 7: CONFIRMED, one correction.** 1 leaf, 4.6 GB, 80 to 100 s allowed:
| | main | head |
|---|---|---|
| ball and square tube, z off 0.3, bore ±1e-3, − | refused 0.9 s | no answer |
| the same through the middle, ±1e-6, − | refused 69 s | no answer |
| the same, z off 0.3, ±1e-6 | no answer | no answer |
| rod across a rounded corner, ±1e-3, − | out of memory | out of memory |
| cone frustum in a block, ±1e-3 / ±1e-6 | 73 s / 6.4 s, refused | 50 s / 6.5 s, refused |
Five stack samples of the first (0.5 to 2 GB): four stand in `place_by_runs` → `between_ends` as you say, the fifth in `rehome_rings`; three pass through rule H's `turn::linearise`. **I found no document that main certifies and the head does not finish.**
The body's "one document … dearer by more than a twentieth" is of its own set. A plate with a filleted corner less a bar (±1e-6, certifies on both) is a second: 1.19 → 1.32 s, +11 %, mean of 4 run alone (first run 1.51). The flared rod reads 15.0 → 18.6 s here, +24 %, one run each at opt-level 1.

**N2. A structural proof does exist at a box that holds the origin** (`proves_zero` on the squared identity, λ in [−0.01, 0.01]). DEMONSTRATED. Every other door I asked refuses there: decide, select (either way), min, max, abs, copysign, `0·c`, `x − x`, `same_number`, `ends`. The `proves_zero` readers in src (extrude's `spelled`, seg's `axis_of`, nurbs' `one_quantity`) take the proof without asking for a value, but main has that for `x/x − 1`, and `azimuth_at` writes the length only past a decided side. BY-INSPECTION, likely: no hole from this PR.

**N3.** The branch has moved on to 9b99973ccd (only `work/`, checked).

## Claims
1. HOLDS. Own search: 10,526 drawn early forms, each written out beside its expression and both valued in mpmath at 80 digits, 125,181 valued points, 0 mismatches. Not a proof search: it checks every form built, so no closed form was written by hand. Operands: roots, quotients, sin/cos of parameters, nested asin/atan/atan2, constants 0 and ±1. In 14 points of two files the form alone lacked a value; all are at ±1e-9, where high powers fall under my own zero threshold. That cause is inferred: the third file, drawn with 1/64 instead, has none.
2. Right and ends; cost M4, reason M5.
3. HOLDS, see N2. `Posed::number` read, not run at a third scalar.
4. HOLDS (in the search; every arm of `positive` read).
5. HOLDS. Digests of `principal_in` (three windows, two bands) and `near` over 17,956 directions, with ±0, subnormals, NaN, ∞, the cut and in-band lengths: the same on both trees at f64, Interval (4 widths) and Dual64. A decided side implies a length: by inspection.
6. Holds at the drive's budget; not strictly below it (M3).
7. See N1.
8. HOLDS. 17 members a box (both ends, middle, drawn), whole certifying vectors, no difference at ±1e-6: sunk ball −, ∩; ball over the block's edge −, ∪; rod in a block −, ∩; notch −; rounded corner −, ∩ (− at ±1e-3 too); flared rod ∪ at ±1e-6 and ±5e-6. On the merge: ball ∪, ball at the edge ∩, rod ∪, notch ∩. The ball at the edge certifies on the head alone, so the gain is wider than the body says.
9. Rows can fail. Mutants over geom-core's `sym::`, clean run green, all red:
   - halves (arcsine's cosine negated): `…multiples_of_an_arcsine`
   - split (cosine's sign): `…circles_root_on_its_plane`, the drawn search
   - split off: `…circles_root…`, `…angle_of_a_direction`
   - premise dropped: `…no_angle_whose_direction…`, `…nothing_at_any_other_argument`, the drawn search
   - mine, `nonneg` dropped for even multiples: `…multiples_of_an_arcsine`, the drawn search
   - quarter turn at `nonneg`, and off: its own row each
   - a direction halved: `trig::tests::the_argument_reader_is_exact` alone
10. HOLDS. origin/main merged clean at 1b73f94d32 (scratch). geom-core and geom built with tests; geom-brep, topo, editor-core by `cargo check --tests`. Green there: 12 `rule_d*`, 13 azimuth rows, the ball's three rows, the flared rod's.

## Deviations from the tracker row
- The row asked for the magnitude `u − |u|` too; not done, said in the body and argued in the row.
- The quarter turn was not in the row: said. That it is outside the new dial is said; that it can therefore lose a proof is not (M3).
- "A zero that needs a fold and a kept atom together is not proved": said.

## Scores
- Idiom and structure 4: the length is written by whoever decided it, and no value is read; one dial does two unrelated folds.
- Test quality 4: the drawn search and circle-root row pin the contract and red under mutants; M1's headline case does not.
- Honesty of docs 3: the body is candid about cost and limits; M2, M5 and S1 are now false in the tree.

## Style
Exercised: Q1, Q2, Q3 (M1), Q4, Q5, Q6, Q7, Q8.

**The ones that matter most: S1, S2, S3.**

- **S1 (Q4, sure). Text that still says only `atan` folds.** A class; I grepped `q·atan`, "nothing folds", "opaque", "stays an atom". sym.rs:1006 (`mod trig`'s doc); :230 and :1667 "Nothing folds at any other argument shape", the second on `trig_of_atan`, which also never says that it holds the quarter turn; :9467, a row titled "Nothing folds at an argument that is not `q·atan(X)`"; `combine`'s comment before the atan2 fold (:4338), "a non-zero first argument … never folds, and every other atan2 stays an atom", a few lines above the code that folds one; turn.rs:48; docs/ERROR-DESIGN.md:513. My pattern cannot match a claim that names no function: look at rows whose table has a `folds: bool`, as M2's.
- **S2 (Q7, likely). `trig_of_asin` is a patch more than a question.** Its doc gives cost as the only reason it exists. It bundles the arcsine and the direction's angle, which are independent, and leaves out the quarter turn, which came with them. The third attempt needs it shut too, by its own row, and cannot shut it. As a name it says one of the two things it does.
- **S3 (Q7, likely). The retry ladder no longer contains main's first attempt.** Every attempt now either has the folds or lacks rule A or rule G. `SymRetry`'s doc argues that a ladder cannot lose what the first attempt gave; the argument is about adding attempts, and this PR changed the first.
- **S4 (Q1, likely). Angle addition is written four times**: rule H's `mint` (ω + qπ), `by_parts` (the same two lines, with rest and part), `build_closed_forms`' recurrence, and `product`. `by_parts` and the tail of `mint` are one function over two (sin, cos) pairs.
- **S5 (Q1, unsure). `split` proves a term foldable by building its closed forms and dropping them**, then `by_parts` asks `fold` for them again; the memo is what makes that cheap. Returning the pair would say it once.
- **S6 (Q1, unsure). `whole_angle` returns `(Poly, Poly, Poly)`**, cos, sin, denominator, beside `Closed`, which is those three with names. A swapped pair compiles.
- **S7 (Q7, unsure). `Multiple.y: Option`** is `Some` exactly when `of` is `Direction`; the variant could carry it, and the `?` in `whole_angle` go.
- **S8 (Q8, sure). trig.rs's module doc** is about 190 lines, with "second fold", "its twin" and "third fold" set among three families; the quarter turn is found only by reading to it. sym.rs's rule D paragraph is one sentence of some 15 lines now.
- **S9 (Q6, likely).** The body's cost table and +12 % have no register. The follow-up row holds the rod's; nothing holds the rest.

## Ran, and only read
Ran: everything marked DEMONSTRATED, and the claims' figures above. Only read: ERROR-DESIGN E6/E12 in part, `Posed::number`, nextest.toml, the hosted figures, the widths table past the sunk ball at ±1e-6 and ±1e-3 and the rod at ±1e-6 and ±5e-6. Not run: `sweep`, topo's tests (type-checked only), whole suites, ε other than 1e-9, clippy, the source gates.

# Decisions of the orchestrator

No MAJOR, so by the protocol (letter M, sequential) there is no second
review. The fix pass is read by the orchestrator.

- **M1 TAKEN.** The headline case is asked squared. The body's example says
  the same as the row.
- **M2 TAKEN.** The row pins the two proven zeros, and its text says what is
  folded.
- **M3 TAKEN in part.** The quarter turn goes under the new dial, so that the
  kept-atom attempts run main's folds and nothing else. Whether seed 1 case
  398 and seed 2 case 499 come back by that is read and said. If they do not,
  no fourth attempt is added (0 of 4,593 are lost at the drive's budget): the
  dial's doc and the body state the loss with its count.
- **M4: a P2 row** with the two expressions, their times and the 11 of 4,593
  asks past a second, unless a bound that is read before the closed forms are
  built takes ten lines or fewer and loses none of the 37, 35 and 42 proofs.
- **M5 TAKEN**, both comments.
- **N1 TAKEN**: the body names the filleted plate (+11 %), and says that its
  "one document" is of its own set.
- **N2 no change** (main has the same at `x/x − 1`): one sentence in the body.
- **S1 TAKEN** as a class, the tables with a `folds: bool` read too.
- **S2 TAKEN**: one dial for the folds that this PR adds, all three, named for
  what it does.
- **S3 TAKEN in the text**: `SymRetry`'s doc says what the ladder keeps and
  what it does not.
- **S4, S5, S6, S7 TAKEN**, each where it makes the code shorter; a line back
  on any that does not.
- **S8 TAKEN**: the module doc gives one paragraph a family, the quarter turn
  among them; reasons for a rule stand beside it.
- **S9 TAKEN**: the cost table goes in the follow-up row of the walk.
