# Review of PR 10256, head 610abdf34 (reviewer r1)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no input that builds a wrong solid. The fixes asked for are text, one untested branch and one refusal sentence.

I began on f4e61c30d and moved to 610abdf34 when told. The new head already closes two things I had on the old one: `nearest` called `foot_within`, which does not hold a line's or circle's foot to its span; and the `Interval` refusal was not disclosed.

## Findings

**MINOR 1. The conic branch of `line_crossing` is held by no row I ran** (`offset_derive.rs`). DEMONSTRATED, sure. With `carrier.conic()` forced to `None` (mutant M7), all 6 `shell_rounded_box` rows and all 258 topo lib rows matching `offset|replace_face|shell` stay green. My corner, pocket, pose and thickness probes give the same counts at 1e-9, as do corners and poses at 1e-12. The one difference I measured is at `Interval`: two bottom edges that meet refuse on `[0, 4.7e-9]` with the branch and on `[0, 2.4e-7]` without it (metres, ε = 1e-9). Both refuse. So the branch owes a row that needs it, or should go. I did not run the wide sweep suite under M7.

**MINOR 2. A flat that the wall uses up refuses with an untrue ending** (`shell`, through the axial and general doors). DEMONSTRATED, sure. A 60 x d x 30 mm block, d from 4.5 to 6.5 mm, rounds at 4 mm on six selections, `t > d - r`, closed: 54 of 54 refuse, which is right. 18 (the one-round selections) say "...so it has no forward span left. There is no way through yet"; 36 say "edge 12v1's description does not certify: this edge's parameter interval runs backwards by ...". But a thinner wall does build: all 66 cases with `t < d - r` came out right. The body discloses this for one creased bar only; the class is any flat shorter than `r + t`.

**MINOR 3. Two texts went stale with this change.** BY-INSPECTION, sure.
- `ring_path::conic_plane` says it is the one gated read "for the section arc's plane and the boolean join's edge plane". `line_crossing` is now a third reader. It also takes only the point and reads the normal elsewhere (`axis_unit`).
- `offset_derive`'s module doc says a moved corner is a root of a surface along an edge, and that each edge there carries all but at most two of the surfaces. The new corner is neither.

**MINOR 4. `solve_corner`'s fall-through never finds a corner for a real touch** (`offset_axial.rs`). DEMONSTRATED for the listed moves, argued in general, likely. The comment says that where the plane has left the ruling "the corner is the crossing solved below, if there is one", and the PR body says such a wall "still goes to the crossing solve". The old azimuth is the plane normal's own, so the two crossings stand symmetrically about it: the solve either misses or ties. On the block with one vertical round, moving that wall, or the round, by a different distance from the rest never built past the band. It refused as "does not cut ... transversally", "the two azimuths stand the same distance", or an escalation. Refusing is right; the comment and body suggest an answer.

**MINOR 5. At ε = 1e-12, rounds that end on an oblique wall refuse with a misleading sentence.** DEMONSTRATED, sure of the refusal, unsure of the cause. Prisms (triangle, hexagon, kite) with some bottom edges rounded at 4 mm: 24 of 24 refuse "two edges move one corner of the face to points 1e-11..1e-10 m apart". The same inputs are right at 1e-9 and 1e-6. This is not the new block: hexagon sides 0 and 2, which share no corner, refuse identically with the block disabled (M2). My guess is that a tangent root's noise reads as transversal at that band, so `points` is not empty. Not a regression that I know of; I did not run main. I did not find a row for it in a quick search of `work/shell`.

**NOTE 1.** The body's Verification section is unfinished for 610abdf34 ("The suites are running on it"). My partial substitute is below.
**NOTE 2.** The test's `mitred` is exactly `r³/3`: the `off` terms cancel. The expression is right, but `r³/3` could be checked by eye. DEMONSTRATED by quadrature, sure.
**NOTE 3.** `solve_corners`: with `line.foot(at)` not pushed (M2b), nothing I ran goes red, so no row holds "each crossing read on both". The check itself is worth having. DEMONSTRATED on the 6 + 258 rows, sure.

## Claims

1. **Held.** Spans come only from the equal-cylinder bisector (ellipse arcs) and region-cut lines, and every `whole` caller lists whole closed curves or lines. Dropping the span after the choice loses nothing: two arcs of one curve give the same carrier, and the corners fix the ends. The new unit rows cover the past-the-end and shared-node cases. BY-INSPECTION, plus every mitred probe.
2. **Held where tried.** Triangle, hexagon, kite and L (reflex corner included), and pockets with filled floor edges, at three walls each: 54 corner cases and 18 pocket cases right, 0 wrong. Counting both edges' surfaces as covered is sound: each surface holds one carrier, and the two points are compared pairwise. A `continue` that leaves a moved surface uncovered still refuses through `bare`. Order: BY-INSPECTION only. It can choose which point within ε is stored, or which escalation is reported; I found no way for it to choose a different corner.
3. **Held.** Moving one wall, the floor or the rounds by a different distance: every case past the band where the pair stops being tangent refuses. With the old witness (M3), certification refuses, so the description is still checked.
4. **Held, with MINOR 4.** A tangent pair naming another surface does no harm, because the point must still read zero on the plane, and the same azimuth is the nearest point of the moved circle. Bent sheet (two concentric rounds), half slot, round with a chord, and L with a concave round at `t` below, at and past `r`: 34 of 34 right.
5. **Held, with MINOR 2 on the sentence.** Thirteen selections beyond the PR's five built the right volume closed. Eleven also built open at the top; the other two have a round on the top edge, so they are the #10226 case. `t = r` and `t > r` refuse truthfully, `t` within 2e-9 of `r` escalates, `r - 1e-6` builds. Unequal radii: apart (4 and 7 mm) right; at one corner the blend itself refuses, as the body says.
6. **Held.** Turned, moved ~105 m, and both: 30 of 30 right at each of ε = 1e-6, 1e-9 and 1e-12. `Interval`: one bottom, one vertical and the eight-edge set build; two and four bottom edges refuse, as disclosed.
7. **Held for the four changes, not for the second head's addition (MINOR 1).** The closed form is independent of the code and right.
8. **Partly checked.** The disclosed `Interval` refusal, the known red row and the missing co-author trailers are true. `work.py lint` passes. I did not repeat the 8868-test run, clippy or the gates. The span sweep misses nothing in topo. I did not re-run the witness sweep.

| mutant | `shell_rounded_box` rows red | topo lib rows red |
|---|---|---|
| M1 span ignored | bottom; two bottom | both `branches` rows |
| M2 crossing block off | bottom; two bottom | none |
| M3 old witness kept | two bottom; vertical and bottom | none |
| M4 touch never carried | one bottom; one vertical; creased bar | none |
| M5 carried even off the plane | none | `scope_walks::the_two_hops_answer_differently` |
| M6 carried without asking for a tangent edge | none | none |
| M7 conic branch off | none | none |
| M2b foot on the line not compared | none | none |

The body credits the witness fix to "vertical and bottom"; "two bottom that meet" needs it too.

## Deviations
None silent on the new head beyond the scope of MINOR 2 and the unfinished Verification section.

## Rubric
- Idiom and structure: 4. Small changes in the right places; `line_crossing` now has two routes for one question.
- Test quality: 4. Closed-form volumes, and each original fix has rows that go red. The late conic branch has none.
- Doc and comment honesty: 4. Limits are disclosed well; two texts are stale and one promises an answer that never comes.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Not exercised: Q6 beyond the disclosed rows; Q8 only for the three touched files.

**Matter most:**
- **`line_crossing` beside `curve_pair::pose::line_conic`** (Q1; topo `offset_derive.rs`, geom-brep `curve_pair/pose.rs`). Both cut a conic's plane with a line, then take the conic's parameter there. `line_conic` also handles the in-plane pose. It is private, reached through `curve_pair::meet`. I could not tell whether `meet` would serve here. Confidence: likely.
- **Two routes in `line_crossing`** (Q7). The first falls through silently to the second when the line lies in the conic's plane, and nothing says why two are needed. Confidence: sure that it reads oddly.
- **The `touching` plumbing may be unnecessary** (Q7; `offset_axial.rs` `tangent_pairs`, the group's `touching`, the `(arms, touching)` parameter). If the carried azimuth reads zero on the plane, it is already the nearest answer, whether or not an edge states a tangency. M6 drops the condition and nothing I ran changed. Confidence: unsure, since a shallow crossing within the band would then also be carried.

Others:
- `foot_within` is a trap by name: for a line or circle it is not within. The first head fell into it. Its other callers are worth a sweep; I did not do one. Likely.
- `(arms, touching)` and `(line, line_span)` are tuples that look made to keep the argument count down. Unsure.
- `listed` still calls its list `carriers`, though it now holds branches. Sure.
- The new block sits five levels deep in `solve_corners`, already a very long function, and repeats the `covered` and `solved` bookkeeping of the loop above it. Likely.
- The azimuth comment in `solve_corner` is longer than its code, and its middle is what MINOR 4 questions. Likely.

## Executed
- Probes in `crates/sweep/tests/review_10256_r1_probes.rs`, mutants in `REVIEW-10256-MUTANTS.patch`, both on `shell/review-10256-r1`. Expected volumes come from rebuilding the cavity as its own rounded solid, or from the section's area; the outer and cavity volumes use the kernel's own mass properties.
- The creased bar at ten angles, three walls, with and without a second round: 24 of 24 vanished rounds refuse; the other 36 give 34 right and 2 escalations. My probe's first printout says WRONG on 23 of the 34: its threshold was an absolute 1e-15 on volumes near 10. All agree to 3e-15 relative, and I corrected the threshold.
- topo lib rows matching `offset|replace_face|shell`, unmutated, on 610abdf34: 258 passed.
- sweep rows matching `shell|offset|axial`, unmutated, on 610abdf34: of 442 rows, 4 are marked ignored, one failed and one (`encl_curved_loft_shell::shelling_the_curved_loft_refuses_at_a_walls_fit_or_at_tier_three`) had not finished when I wrote this; the other 436 passed. The failure is `a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`, the one the first body reported as red on main.
- Not run: main, the Python suite, clippy, the whole sweep and topo suites, the wide sweep rows under any mutant.
- Isolation: no other `shell/review-*` branch, `analysis/` or review log was opened.

Start 2026-12-23 23:06 UTC, end 2026-12-24 00:54 UTC, with about an hour lost to the usage limit.
Tokens, summed over 38 message ids just before sending: input 67, output 51436, cache write 477740, cache read 8070979.
