Re-read of PR 11155 at 479aef104e (still the PR's head when I finished).

**Verdict: APPROVE-WITH-FIXES.** M1 to M4 are cured. What is left is one gap of M1's kind to close or file (R1), and three pieces of text (R2 to R4). I found no body that changes. My rows are at dedb75e7fc on `review/one-side`.

## New findings

**R1 (MINOR). An unread candidate does not always split the leaf. Sure of the rule; reach unsure.**
- The body says of a candidate left unread: "on which the leaf splits".
- The driver's own test says otherwise. `a_candidate_the_leaf_leaves_unread_is_split_and_one_it_answers_turns` (drive.rs): "Alike in both runs it is no difference, unread or not", and it wants `certified` for (Unread, Unread).
- So where the nominal ran out too, both records hold `NoSide` with `face_points[0,0]` unread, and the leaf certifies. A member that settles the point could read a side.
- An `f64` run can run out: the author's spline row reads `(None, 0)` at 1,000 spans.
- As for M1, I see no body that changes, by the same reading of the callers. I have no pose of a whole document, and I read the driver's rule rather than drove it.
- An escalation has no such exception, so this is the one open search that can still be certified over.

**R2 (MINOR, text). Two of the three premises are not proved by what the comment says. Sure.**

| caller | what the comment says | true? |
|---|---|---|
| `shell_verdict`, containment fallback | the boundaries were found to have no crossing | Yes: no null pair, then `no_crossings_pass`. Settled one-carrier pairs are held for `OnDeferred::answered`, as the module docs say |
| `resolve_roles_geometric` | "No crossing runs through a region: they are read once every polygon is cut" | Not by that. It gives the order, not that no crossing was missed |
| `shell_verdict`, from `setopfinish` | the component "met none of those that the join cut" | True, but it does not give "No crossing" |

- On the crossings path a crossing that the join never saw is `crossings_section_pairs`' to find. Its refusal, `interior_loops`, is held in `through_the_join` and raised only after `gate` (`interior_loops?;` in `boolean_pipeline`). So the sides ARE read while a region may be crossed.
- The result is still sound, because the op then refuses. That guard is the proof, and neither comment names it. Someone who moved or dropped it would not learn that `complex_side` rests on it.
- The same sentence in the module docs ("every crossing of the two boundaries was found and cut") was there before.

**R3 (text, sure).** The doc of `ShellWitnessRead::Side` still says "or that it lies on it". `Against::NoSide` says that it is no claim of that.

**R4 (text, sure).** `Against::NoSide` lists "a limit of the walk among them". `certified_in_face` now says that none of those refusals is a limit.

## 1. My findings

| | state |
|---|---|
| M1, M2 | cured, demonstrated below |
| M3 | cured, by reading: fixtures for what the draws only sometimes meet, no floors |
| M4 | cured but for R1 |
| N1 | answered by the comments, subject to R2 |
| N2 | answered, but for R3 |
| N3, N4 | gone with `PointRead` and with the search's own `open` |
| N5 | my note was wrong for a straddle, as I wrote to you. The doc of `across_edges` now agrees with what I measured |
| N6, N7 | the first three of N7 and N6 have rows, by your message. I did not check the two m7_8 tests |
| S1 | still standing as a shape: the premise is prose. No objection, if R2 is fixed |
| S2, S3, S4, S6, S7, S8 | answered |
| S5 | answered here |

- **S5, not extended to `ladder_question_rows.rs`: I agree.** It is another change's file, and its fixed seeds hide no fault that I know of. But neither the body nor a row in the diff says so. One line in the body is enough.
- **The row on a moved face's inward line: I agree with the reason, not with P1.**
  - By reading, straight-sided faces are served by a centroid or a diagonal, and the corner that a round leaves is not. An open search costs something only where no side is read.
  - By `work/README.md`'s bands this is a refusal to certify, with no wrong answer, no body refused and no document known to reach it. P2 names "Interval and error propagation" as its standing example. I would file it P2.
  - A detail: "At `f64` it is no number" holds for a face square to the axes. In a turned one the sine may be a rounding error, and the point proposed is then far away.

## 2. The probes, same seeds and draws

| | result |
|---|---|
| `on_rests_on_the_point_read` | rot 1 at ±1e-6 and ±1e-3: no side, 1 open. No box closed over another answer |
| `hunt_result_sort`, 1,260 | 0 parted (was 40); 46 open, as main's search does |
| `hunt_alone`, 2,090 | where the premise holds: 1,257 clean, 0 wrong, 0 parted |
| `hunt_cut_plates`, 216 | 216 clean, 0 wrong, 0 parted |
| `hunt_uncut_shells`, 740 | 354 clean, 0 with another body, 8 parted |
| premise probe over the whole booleans | about 84,000 sides, 0 disagreements, and no "no side" with a point off the boundary |

- **None refused with nothing open while the middle member answers.** I counted this over `hunt_alone` seeds 2 to 4, shells seeds 2 and 5, and 20 plates. Of 446 refused boxes, 428 have something open, and in the other 18 the middle member refuses too.
- The 8 parted are N6's. The 3 I looked at again first differ at `LinkRead`.
- 7 uncut-shell boxes that were clean before are open now. For the 5 of seed 2 the new superseding rule is not the cause: with every open search superseded, the counts are the same. I did not trace it further; main was merged in between.
- `hunt_alone` still fails its own last assertion, on faces that lie partly on the boundary and read no side. That is N2, which the docs now state.

## 3. The mutants

| mutant | result |
|---|---|
| (a) an open search superseded also where its point lies on the boundary | RED in `on_rests_on_the_point_read`: "closed over another answer" |
| (b) the unread candidate not recorded | RED in `an_open_search_on_no_margin` |

Both ran against MY rows. The author's `no_side_rests_on_every_point_the_search_tried` and `a_search_that_runs_out_with_no_escalation_...` pose the same cases and should go red by reading. I cannot build topo's unit tests here.

## 4. The other new sentences
R1 to R4 are the ones I found untrue or not proved. The rest of what is new in `stands.rs`, `shell_witness.rs`, `join.rs` and the body's "What it is now" reads true to me.

## Not checked
The `f64` comparison, the other ε, the seven-fault table beyond (a) and (b), the nine documents, the hosted counts, and editor-core and sweep.
