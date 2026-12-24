FEET ONCE REVIEW
**Verdict: NOT-MERGEABLE-AS-IS**, for M1 alone. evgunter/cad#10430 at 77255ea4cd7. I found no part that touches a face and reads clear. What is wrong is the budget, not the reading: parts that need 257 to 2,048 pieces exist, main clears them, and this head refuses them.

Probes are on `embed/a-part-is-read-by-its-feet-once-review-1209` (572f43f906): main's two readings beside the one in one build, mutants picked by `PROBE_MUT`. "Main" below means those two readings re-made on this head, not a build of main.

## MAJOR

**M1. The 256 budget loses clears that main gives, and the part ends as a refusal.** DEMONSTRATED at the engine's own `ask`. Class: code, plus claim (claim 2 falsified).

A patch of the torus R = 2k, r = k/2, and a strip on the same torus past its side: two faces of one `Body`, sharing that side. Asked by `AsksOf::asks_of`, turned and moved out:

| k | strip | main | this head | this head, budget 2,048 |
|---|---|---|---|---|
| 1 mm | 65 nm | clear, 2.1 s | `BracketBudget`, 6.1 s | clear, 2.5 s |
| 1 m | 4 µm | clear, 2.7 s | `BracketBudget`, 5.5 s | clear, 6.6 s |
| 1 mm | 250 nm | clear, 0.4 s | clear, 0.7 s | clear, 0.7 s |

- ε is 1e-9. At `CAD_TOLERANCE_EPS=1e-12` the same two rows refuse and the third clears.
- The gaps are 6.5 and 400 bands, so these are not parts at the edge of the band.
- For single tube circles beside the patch, the feet alone, main clears and this head hands on at: k = 1 mm, gaps 16, 32, 65 nm (an arc beside the patch) and 250 nm (the whole circle); k = 1 m, 4 µm; k = 100 m, 0.4 mm. Main takes 1,015 to 2,043 pieces. In each the cells then end `Undecided(Cuts)`, after about 5 s.
- With the budget at 2,048 the one reading clears all four 1 mm cases, in 333 to 1,019 pieces. Dropping `will_fit` alone does not help: they need more than 256.
- The PR's count over the tour and `topo`'s rows did not contain this family. It is `a_part_of_too_many_pieces_is_handed_on_by_its_first_few`'s own shape at other gaps.

**What I could not show: a finished body that main accepts and this head refuses.** By your brief's wording that is the condition for a MAJOR, so the grade is yours to check. I tried G1 tube chains by `topo::union` at tube radii 0.5 mm, 0.5, 5 and 50 m. In this regime the union refuses first, the same on both forms (`JunctionEndUnread`, or `Escalated` on `VertexOnCurvedFace`). My strip shares its neighbour's carrier, and I did not put it through `finish`. I grade it MAJOR because `ask` is live on main and its answer goes from clear to a refusal.

**The plain fix has a cost.** At 2,048, `a_part_of_too_many_pieces...` goes red: 4,276 asks where it allows 200.

## MINOR

**m1. "A choice, on which only cost rests" is untrue of `FEET_PIECES`** (`part_distance.rs:399-401`). DEMONSTRATED by M1: past it a part goes to cells that may refuse. `will_fit`'s doc says the same of its estimate; that sentence predates the PR. Class: doc.

**m2. "Nothing that either reading cleared is lost"** (PR body, tracker row) holds for a set and not for a part. "So the budget stays the second's" rests on a count of two corpora. Class: claim only.

**m3. No row holds a part that needs 257 to 2,048 pieces.** M1 passes every row I ran. Class: test gap.

**m4. The new `apart` of a projection has no row for what it saves.** With it set to 0 (nothing known), all 99 rows I ran stay green. The unsound direction is well held (claim 7). Class: test gap.

## The claims

1. **Held.** `farthest_from_carrier` is from above, `trim_low` from below, and `next_down` covers the one subtraction. The set's own reach is then taken off too, so it clears where the old one did but for roundings. Random segments beside a cube's top, at 1 mm, 1 m and 100 m, two poses: 6,608 reads at 1e-9 and 7,976 at 1e-12, none lost, none wrongly clear.
2. **Falsified**: M1. For arcs and cubics beside a disc's rim (242 reads; 1 mm and 1 m at 1e-9, 1 mm at 1e-12) none was lost; two took main past 256 pieces, and the one took at most 223. A small sample.
3. **Falsified as worded.** `will_fit` hands on at piece 16 most of the parts in M1. It is right that 256 will not do; the budget is what is wrong.
4. **Held.** The box gets 0. The projection's bound is of the true projection, also where `NearPiece::chord` falls back to a hull: the feet are the connected set, and the hull only encloses them. Giving the box `trim_low - far` changes no row, and by the same argument I think it is sound.
5. **Held.** The other caller, `path_on_face`, and every non-test `Reach::of` already asked for runs. `runs: false` had one user, the first reading.
6. **Mostly held, one case dearer.** A plate with 40 square holes: a part far off it, one along its side, and one over a hole cost the same. A line rising across all the holes goes from 22-27 to 45-49 ms: 15 pieces both ways, but 36 to 53 near runs where main made none, spent on pieces that then fail and are cut. Not run: round holes, and the turned pipes.
7. **Held for soundness.** Mutants, on 99 rows or on `feet_rows` and `margin_rows` (32):
   - no subtraction: 2 red, and 48 wrong clears in my random segments;
   - `trim_low + far`: 2 red;
   - the box given `trim_low`: 1 red;
   - no ball: 2 red;
   - two readings restored: the new row is red, at 550 asks as the body says;
   - no `will_fit`: 1 red; budget 2,048: 1 red;
   - green: `apart` 0 (m4), and the box given `trim_low - far` (claim 4).
8. **Mostly held**, but for m1, m2 and the style notes. `near_run.rs`'s bound follows from the code. The body says checks "are running"; the check runs I read on this head are skipped but for the filter, `merge ref` and `gate ok`, so no hosted test ran there.
9. **Yes, one reading is the better shape**, and `StopsBy` and `runs` are well gone. What is left over from two readings is the budget: 256 was set for the dear reading when a cheap one with 2,048 stood before it.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `part_distance.rs` and `cell_region.rs`, near the change.

- **S1 (matters most), `part_distance.rs:399-407`, sure.** One count of pieces stands for two prices: a piece cleared by a comparison and one that makes near runs both cost 1 of 256. That is why neither 256 nor 2,048 suits. Q4, Q7.
- **S2 (matters), PR body and tracker, sure.** "Most pieces 83" sets a constant, and nothing goes red when it stops being true, nor is it counted again on a schedule. Q6.
- **S3, `part_distance.rs:477-480`, likely.** "So a near run is made only beside the trim": the 40-hole line makes 36 to 53 runs at 4.5e5 bands from the trim, because the ball of a long piece holds stops far from it. Q2, Q5.
- **S4, `part_distance.rs:462-468` and the module header's item 4 (`:32-34`), likely.** The header's list of what the feet hand on says "a part too long beside a curved trim". After M1 that is a wider class than when it was written, and nothing says that the cells may refuse it. Q4.
- **S5, `cell_region.rs:1035-1039`, likely.** "is one from this piece only less the way between the two" took me three readings. Q7.
- **S6, `part_distance.rs:765-777` and `:805-810`, sure.** The argument for the projection's `apart` is written at the use and again on `FeetSet`. Q1, Q2.
- **S7, `feet_rows.rs:871-873`, unsure.** "Five hundred of them or more" is asserted by nothing; the row asserts the count of asks. Q3.
- **S8, `by_feet`'s doc, unsure.** About 80 lines, longer than the function. The last paragraph is about cost and stands apart from "What it costs" above it. Q2.

## Spec deviations

Reported: none in the body. Unreported: the row's own condition, "a clear that it gave must not be lost", is not met (M1).

## Rubric

- **Idiom and structure: 4.** A type, a flag and a loop gone, and one path through `feet_of`.
- **Test quality: 3.** The unsound mutants go red; the budget and the saving are not held.
- **Doc and comment honesty: 3.** Careful and mostly right, but "only cost" and "nothing is lost" are not true.

## Executed and read

**Executed**: `topo`'s lib binary at the dev profile. 99 rows of `part_distance`, `cell_region`, `path_rows` and `rest_rows` pass on my probe branch with no mutant on (3 ignored). The mutants, the probes above, and the tube chains through a `sweep` example. The k = 1 m and 100 m sweeps of tube circles hit my time limit and are partial.
**Only read**: the soundness argument for connected sets, the callers, and the PR's own timings and counts, none of which I took again but the 550 asks.
**Not run**: clippy, fmt, the gates, the rest of `topo` and `sweep`, the tour, any slow row, hosted CI.
**Wall-clock**: about 26 minutes.
