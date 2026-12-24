Review: PR 10835 (part S), frozen head `07e343eb4`

**Verdict: APPROVE-WITH-FIXES.** No answer moved on anything I ran. The cap is a real cap. The fixes concern the second search (`leads_to_floor`): it costs far more than its docs say, and it calls some plain penetrations "the cap".

Two rows for the fix pass, both red at the head, are on `scalar/review-stop-says-sweep`. Default band throughout unless stated: zero 1e-9, escalate 1e-8.

## Findings

**1. MINOR, DEMONSTRATED, sure. The second search reads about 100,000 cells, not "at most 1,024".**
- `reach.rs`, `leads_to_floor`: `left.sort_by(|p, q| key(q).total_cmp(&key(p)))` evaluates `middle`, a full cell read, twice per comparison.
- Counted on the PR's own island at 100 µm clear: three walks left 1151, 3902 and 3163 pieces, and the sort alone read 24,812, 100,514 and 74,848 middles.
- The same refusal takes about 160 ms on the base and 1.2 to 1.6 s at the head (debug build). With each key computed once it takes about 0.3 s, with the same word at the five poses tried.
- It runs inside `metered`, before the crossing reading. A chamfer whose refusal is a *measured* crossing (`bounded: false`) goes from 62-78 ms to 499-576 ms for a word that is thrown away. By inspection, the tries (`Ask::Whether`) pay it too, though their refusal's words are not used.
- "in at most 1024 reads" (PR body) and "in at most `FLOOR_READS` reads" (tracker row) are therefore false.
- Row: `the_look_for_a_floor_reads_each_piece_it_is_left_with_once` ("104380 reads, of 6144").

**2. MINOR, DEMONSTRATED, sure. A ball that penetrates its band is told the cap, and the word is not monotone in depth.** This is the island of the PR's own row.

| Into the material | Said |
|---|---|
| 1 mm | floor |
| 10 µm (the PR's row) | floor |
| 9 µm | **cap** |
| 7, 5, 4 µm | floor |
| 3, 2, 1.5, 1, 0.5, 0.1 µm | **cap** |

- 9 µm is 900 `escalate`, so no cap certifies it. At ε = 1e-7, 10 µm in is told the cap as well.
- The PR discloses a miss only at exact contact. "A wall that crosses or touches the band has one under it" is true, but the search does not always find it. The PR's "across" pose sits 1 µm from a wrong answer.
- A larger `FLOOR_READS` does not mend it: 20,000 depth-first reads give the same words at all seven poses tried. Taking the lowest middle over all pieces mends 1 µm, but not 9 or 3 µm.
- What a person reads stays true ("the kernel's bound of 4096 cells … ran out with the reading unfinished") and the recourse is the same. What is wrong is the variant, the Python tag, and the docs of `BlendError::ReachSpent` ("on a reading that may still have certified it") and of README's table. Only the private `FLOOR_READS` doc admits a miss.
- Either find these floors, or say in the public docs that a floor may be told as the cap.
- Row: `an_island_across_its_band_is_at_the_floor_at_every_depth`, red with [9e-6, 3e-6, 1e-6]. Drop it if you choose the docs.

**3. MINOR, BY-INSPECTION, sure of the code, no body known. An in-band `ReachSpent` skips the rule "the floor is told first".**
- `band_reach` returns it at once through `clearance_sign(..)?`, at both call sites, before `Unclear` ranks anything. A later face at its floor, or crossing, is never read, so the word depends on face order.
- The crossing and inside readings of that same face are not tried either, though the variant's doc says "neither clear …, nor wholly inside it, nor crossing it".
- `Escalated` left the same way on the base, but it made no such promise.
- Routing it through `Unclear` could let the inside reading build the request, which would move an answer. The safe fix is to say it in the docs of `Unclear` and of the variant.

**4. MINOR, BY-INSPECTION, likely. `prism_inside` can say the cap where one of its edges is at its floor.** All of a face's edges must certify, but it returns the first failing edge's `Stop`. If the capped edge is walked first, a later edge at its floor is not seen. Likewise `told` keeps any edge's `open`, even when the least depth came from another, settled edge. Here the readings are ANDed, so the floor should win.

**5. NOTE, DEMONSTRATED, sure. Lines that no row pins.** Mutants run against `reach.rs`'s unit rows and the PR row's two body poses only, not the whole suite. Green with:
- `either` dropping the second walk's cap
- `told` not recording a cap
- `pending`'s stop replaced by the floor
- the other-band call site dropping its cap
- the sort removed
- the poisoned-key rule reversed
- both grid checks removed (`smaller`, `narrower`)
- `at_floor` dropped from the tightening test

Also green are the three collectors in `band_reach`, which the PR discloses. The others are not disclosed. Red as they should be: the floor-first rank in `Unclear::bound`, the order of the halves, `well_clear`, and `either` dropping the first walk's cap (on the body).

## The three questions

**(a) `leads_to_floor`**
- *Is its reason true?* Yes. Breadth first, 4096 cells do not reach `escalate`.
- *A floor found under a cell that more cells would certify?* No, by inspection. It cuts the same tree with the same thresholds, so the first walk with more cells would end on that same cell. `either` keeps the other walk's cap.
- *A floor missed?* Yes, and well beyond exact contact (finding 2).
- *Does its spending pick what is said, and do the docs say so?* Yes to both, but only in the private doc. It picks no answer.
- *A simpler way?* Not the first walk's order, as I tried it. With the space walk depth first, lowest middle first, 10 µm in turns into the cap and the reported bound loosens from about -0.002 to -0.043. Dropping the sort is simpler: the same words at the five poses tried, at close to the base's time.

**(b) Cap within a face, floor between faces.** Both are right, and they agree: any one reading may certify a face (OR), and every face must be clear (AND). Two-island bodies said the floor in either position. The exceptions are findings 3 and 4.

**(c) In-band `ReachSpent`, was `Escalated`**
- The subdivision driver reads the node's escalation *log* first (`drive.rs`, `classify_replay`), and the escalation is still logged, so it does what it did.
- No non-test code in `sweep`, `editor-core`, `viewer` or `pncad` matches `BlendError::Escalated` for this. Python's tag goes from `"escalated"` to `"reach_spent"`. The PR names the new tag, but not that this case changes tag.
- I could not reach it on a body. Pillars in band (gaps -1e-9 and 5e-9) still say `Escalated`, and bisecting the island to 1e-14 m jumps from a bound of -2e-4 to built.
- The log can still have the driver call a sliver what the refusal calls the cap.

## Claims

1. **No answer moved: held** on what I ran. Base against head: 8 island poses at the default ε and 8 each at 1e-7 and 1e-5, 6 chamfers, 15 pillars, 4 two-island bodies, and 28 void places under both verbs. Built or refused alike everywhere; only the class changed. By reading, the counts and marks of the first walks are the base's.
2. **The floor is a floor: held.** 10 µm in still refuses at 65,536 cells.
3. **The cap is a cap: held.** Clear by 100, 300 and 500 µm, it builds with 65,536 cells (300 and 500 µm already with 16,384). No bound picks a value further down.
4. **Floor first: falsified** in findings 2 and 4. `range.rs` asks the grid first, as the base did.
5. **Every consumer: held** by inspection. The one to watch is `demos/tour/src/klein.rs:959`, which accepts only `FaceClearance`. Its wall is crossed deeply, so I expect the floor, but I did not run it.
6. **The words: held.** The tag `reach_spent` is named in the PR.
7. **What was left: accepted.** `Unproven::Floor` can still hold a `Budget` by type; `Self::Depth`, `halves` and the remaining constructors make none.
8. **The rows can fail:** partly (finding 5).
9. **The tracker row: true**, except "in at most `FLOOR_READS` reads" and "every wall touching a band".

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. **Matters most: the first.**
- `leads_to_floor`, `box_leads_to_floor`, `piece_of`, `Piece`, `smaller`, `certain`, `at_floor` (Q1, Q7, likely). About 100 lines re-spell each walk's clear test and halving for a second pass, in four closures. Nothing but care keeps a closure equal to its walk, and if they drift, the floor claim goes quietly false.
- `Least` (Q7, likely). `floor` and `spent` are two bools beside a `Counter`, and `Stop::out_of(..).ran_out()` builds a `Stop` only to turn it back into an `Option`.
- `Result<Result<Depth<T>, Stop>, BlendError>` (Q7, unsure). Hard to read at `prism_inside`; a named outcome would help.
- `Stop::Floor` for "not the shape this reading takes" and "empty core" (Q5, likely). Nothing was searched, so "more work would certify nothing" is true but "floor" misleads.
- `pncad-py/src/py/range.rs`, `budget()` (Q4, sure). The arm for a `Budget` inside `Floor` can no longer be reached; the viewer keeps one too.
- "Measured: 40 refusals … all 40 say the floor" (Q6, likely). The recorder is gone and nothing takes the count again. The fast set holds no shallow penetration, so it could not show finding 2.
- `an_edge_out_of_pieces_…`'s doc comment has a line that was not re-wrapped (sure).

## Executed

- The PR's `blend::reach` rows (20 of 20) and the `blend_band_reach*` rows with the new island row (30 of 30).
- A probe binary at base, head and a patched build (adjustable cells, floor reads and orders), 16 mutants, the read counter, and my two rows.

**Not run:** the full fast suites, `editor-core`, `viewer` and Python tests, the slow rows, the interval lane beyond the rows above, and the tour (I started a release build and stopped it as too slow). `range.rs` was reviewed by reading only.

## Deviations

- The second search is disclosed. It is better than telling every crossing as the cap, but it owes findings 1 and 2.
- `Floor` still able to hold a budget is disclosed, and acceptable.
- The unpinned collectors are disclosed with nothing scheduled. They owe rows or a tracker line.
- Silent: the slowdown, and the misses past exact contact.

PR 10835, addendum: the sites judged by the corrected rule

Your correction reached me after I had sent the report. The rule used here: the floor where what stands at it refuses whatever the rest would say, else the cap. This is by reading only, with nothing new run. **The verdict stays APPROVE-WITH-FIXES, and no site follows the short rule wrongly**, except possibly one path in `prism_inside`.

| Site | A floor there refuses whatever the rest says? | Judgement |
|---|---|---|
| `Least` / `done` (one clearance walk) | Yes: one uncleared cell at its floor leaves that walk uncertified | floor is right |
| `metered`, `either` (space and sheet) | No: the other walk may still certify the face | says the cap, right |
| `inside_bound` | Yes: every cell must certify | floor is right |
| `curve_in_core`, certifying | Yes, for that edge's own reading | floor is right |
| `curve_in_core`, tightening | Yes: the shallowest piece sets the depth, and it has settled | right |
| The readings of one face in `band_reach` | No: any one may certify it | says the cap, right |
| `Unclear::bound`, between faces | Yes: every face must be clear | floor is right |
| `range.rs`, `halves` | Yes: at the grid no deeper search halves it | floor is right |

**This amends finding 4 (`prism_inside`), where I wrote "the floor should win".** That is too short in the same way:
- **A ring edge or a curved edge at its floor** refuses that reading whatever the others say. If a capped edge is walked first, the cap is told, and it should be the floor. The finding stands here.
- **A straight line at its floor** does not refuse by itself, because it is still taken if both its ends are certified by other edges. The `pending` loop returns the first uncertified line's stop. So a line at its floor can be told as the floor while another line, stopped by its cap, might with more pieces have certified the missing end. There the cap is right. I know of no body for either case (likely). If you count this under the short rule, list it as yours.

**Claim 4** now reads: falsified by finding 2 (floors not found) and by finding 4 as amended. Finding 3 is unchanged: a later face at its floor refuses the request whatever the in-band face would say, so the early `ReachSpent` tells the wrong stop there.
