Review report, PR 10234 (head e9df3ff6ee)

**Verdict: APPROVE-WITH-FIXES.** I found no kept tie naming the wrong side at its arm, and no false certificate. The fixes are one gap in the lune guard, one false sentence in the distance argument, and some docs.

## Findings

**1. MINOR, sure, demonstrated. A lune closed through a third vertex keeps its tie.**
- `crates/topo/src/tied_vertex.rs`, `ties_across`, closure `one_point`. It accepts one point key or one direct record, and does not follow a chain. The question's classes (`PointTies::of_tied`) do.
- I took the PR's own lune (`two_arcs_tied_at_both_ends_keep_no_tie`) and joined its far ends by records `far0–u` and `u–far1`, instead of `far0–far1`. One arc tie is kept (0 with the direct record), while `PointTies` names both far ends as one vertex.
- So "A lune is not kept" and the body's "keep none" are false there: the tie is decided by a sagitta where a width is owed. I did not show a false certificate from it.
- By inspection, a far end tied inside an edge or a face is missed the same way.

**2. MINOR, sure, demonstrated. The rays' angle is not counted, and the argument says more than holds.**
- The doc of `read_tie_off` (`tied_vertex.rs:393-396`) says a kept tie's second side "is past the band on the tie's own side with the offset counted". The body repeats this.
- `tied` admits rays whose sine at the arm is anything under Kε, and nothing subtracts that.
- Measured on two metre arcs (ε = 1e-9, K = 10), where "deepest" is how far the second runs on the wrong side before the arm:

| Sagitta | Turn at the arm | Offset | Kept | Apart at arm | Deepest |
|---|---|---|---|---|---|
| 11.05ε | 9.9ε | 0.95ε against | yes | 0.20ε | −3.17ε |
| 11.05ε | 9.9ε | 0.95ε with | yes | 2.10ε | −1.27ε |
| 10.5ε | 9.6ε | none | yes | 0.90ε | −2.19ε |

- The third pose is the control in the PR's own lune row.
- What does hold: the side at the arm is right, since sagitta less offset is at least Kε and the turn is less. The angle is already uncounted at one vertex, so it is not new. The offset deepens the wrong-side run by about 1ε.
- The sentence should claim the side only.

**3. MINOR, likely, by inspection. Pairs the question reads as one vertex keep no tie, and only one such case is disclosed.**
- With records v–w and v–u, the pair w–u is not read. Demonstrated: 4, 2 and 2 ties at v, w and u, against 4, 4 and 4 with all three records.
- A point-key mate of a recorded vertex is missed too, as are vertices tied inside an edge or a face.
- All of these can only refuse. "Not covered" and the filed row name only two vertices on one point key.

**4. MINOR, sure, by inspection. The body's table omits a reader.** `arc_pencil` (`injective.rs:26128`) also takes a tie between edges of two faces, through `ties_between(..).next()`. I think no across tie reaches it, because the two edges leave the shared arc's own end vertex. The table should say so.

**5. MINOR, sure, by inspection. Docs left stale:**
- `crates/topo/README.md:679`: what the gate keeps beside tier 3's facts "is each face's run from a tied vertex". It now keeps ties too.
- `rest_facts.rs:27`: the module doc's "A solid's recorded ties" lists only the runs.
- `carry.rs` module doc: a kept tie is "two edges leaving one vertex".
- `TiedVertex`'s type doc says "a vertex" throughout.

**6. NOTE, sure, demonstrated. Two halves of `one_point` are unguarded.** Dropping the point-key test, or the reversed-pair test, leaves the PR's rows green.

**7. NOTE, sure, demonstrated. The distance row is loose.** Counting half the distance also passes `a_parting_not_decided_past_the_vertices_distance_keeps_no_tie`. Its refusing pose sits exactly at that mutant's edge.

**8. NOTE, sure.** `a_tie_across_a_record_moves_with_the_body` does not compare edges, `from_start` or `parting_dir`, and mutants of each survive it. By reading, sweep's `wedge_end_doors` compares all three through the now-shared loop. I did not run it.

## Claims
1. **Distance:** holds for the side. 5,376 drum poses (partings 0.5 to 100 × Kε; offsets 0, 0.3, 0.9 and 0.999ε along, across, normal and diagonal; turns to 9ε) kept 7,344 ties, none with a wrong side. I used 0.999ε, not 1ε. See finding 2.
2. **Pairs:** each recorded pair is read once (`ContactRecords::push` dedupes; a pair passed twice directly doubles its ties). A closed edge with both ends there is read. See findings 1 and 3.
3. **Coincident edges:** no tie for equal circles (PR row). The census path is unchanged by inspection.
4. **Readers:** no false certificate in the poses that ran: near-equal rims, turned, sunk and offset, and a side drum tilted several ways. The near-threshold crossings, up to 2.6ε deep, all refused, also at 2,048 cell pairs. Many good poses refuse too, so this shows safety more than reach. My wider grid hit its time limit before its 100× and outside poses.
5. **Lifetime:** holds by reading. Turned and mirrored in one loop, dropped by a graft and re-read at the gate, and never carried (`faces_read` and `same_as`).
6. **No verdict moves:** `read_tie` passes no gap, which is the old path. Not measured.
7. **Rows:** all 10 green at default ε. My mutants: killed are order swapped, closed edge taken as a lune, the carry ignoring the other face, and the own-edge filter widened. Survivors are in findings 6 to 8. I did not rerun the body's list.
8. **Text:** see findings 2 to 5. The filed row is accurate as far as it goes; I did not run its witness. `work.py lint` passes.

## Ratings
- **Idiom and structure: 4.** Reuses `decide_at_lever_off`, and both motions share one loop. The question's vertex classes are restated, more weakly, in `one_point`.
- **Test quality: 4.** Controls and must-refuse rows are real; gaps in findings 6 and 7.
- **Honesty of docs and comments: 3.** Limits are mostly disclosed, but the central distance sentence is false in the PR's own control pose.

## Style
- **Q1, matters most, sure.** Two notions of "one point": `one_point` and `PointTies::of_tied`. Finding 1 is their drift. Look for others wherever code asks if two vertices are one.
- **Q3, sure.** `assert!(body.vertices.contains_key(v))` at `across_rows.rs:198` cannot fail, and seems to exist only to use `v`.
- **Q4, sure.** Finding 5.
- **Q5, sure.** `Tier3Facts::ties(vertex)` is public and says "`vertex`'s ties", but silently omits those across a record.
- **Q7, unsure.** `ties_across` drops every refusal cause, so a later refusal cannot say why a tie is missing.
- Q2, Q6 and Q8: exercised, nothing further.

## Not checked
- Topo's fast set to the end: stopped at your message after 3,911 passes. Its 8 reds so far are all in `reds.tsv`.
- The base's own run; the ε = 1e-6 and 1e-12 legs; any sweep test; clippy and the gate scripts.
- Posed bodies through a real boolean and `finish`. Mine ask the question directly, as the PR's rows do.
- A vertex of another shell on a real body: my drums are separate shells of one solid, grafted by the fixture.
