Review of PR 11155 at 5855fba949, against merge base 9d271fca74.

**Verdict: APPROVE-WITH-FIXES.** No MAJOR: I found no box that certifies over a member with another body. Two MINORs are regressions against main. Both come from `PointRead::Alike` being passed for every reader of `stands::ladder`.

Rows and probes are at c03391cd28 on `review/one-side`: `boolean/one_side_rows.rs`, `tests/one_side.rs`, a premise probe in `complex_side`, and mutants switched by `ONE_SIDE_MUTANT`. In what follows, "main's search" is the mutant `ladder-itself` and "main's record" is `no-door,ladder-itself`. I did not build main itself.

## MAJOR
None.

## MINOR

**M1. `On` can be recorded clean over a box where some members read `Out`. DEMONSTRATED, sure (claims 2 and 4).**
- Where: `stands::face_interior_point` under `Alike` (stands.rs:530), called from `ladder` (:351).
- Cause: the premise says every point OFF the boundary is on one side. It does not say that the point which certifies is off the boundary. A candidate left undecided is superseded by a later one that certifies and then reads `On`, but the first might have read a side.
- Pose (`on_rests_on_the_point_read`, rot 1): a plate's top face with a slot whose floor is at `y = 1 + p`, and a comb resting on it along ridges. It crosses nowhere. The first centroid is over a valley, the second under a ridge.
- At ±1e-6 and ±1e-3 the box says `On`: one verdict, nothing open. Members at p <= 0 say `On`, those at p > 0 say `Out`. The middle member has the box's answer and the same count of verdicts, so by E6 a leaf would certify.
- Main's search leaves one escalation on the same box, so it splits.
- It contradicts the PR body ("given only where every point is decided") and the doc of `complex_side` ("an answer only where each is decided").
- Reach: I found no body that changes. By reading, `loop_roles` gives the same roles for (On, x) as for (Out, x), a whole shell here is sided by its other vertices, and a shell read `On` needs settled pairs. Both booleans of this pose that leave a body, and the empty intersection, come out alike at p = -1e-3, 0 and 1e-3.
- The step that is unsound is superseding the candidate before the face's own probe has read a side.

**M2. The result sort now parts where it used to split. DEMONSTRATED at the function, sure; reach in a real document unsure.**
- `witness_insides` also gets `Alike`, but it is not one question: its route stays on the record. A superseded candidate loses its escalation, while a member's record holds that candidate's verdict.
- `hunt_result_sort`, two nested shells flush on every wall. Here: 1,200 boxes, all answered clean, 40 parted. Main's search, same seed: 1,000 boxes, 961 clean, 39 open, 0 parted.
- For the driver, open means bisect, and `Parted` means the leaf is refused at once.
- The body says that the candidate "is superseded there too", but not this consequence.
- A real result reaches it only if every vertex and edge middle of one shell lies on another shell, which I did not find in a valid body.

**M3. The section row does not catch the loss of what it is for. DEMONSTRATED, sure (claim 7).**
- With `Alike` taken back out of `ladder`, `a_section_read_inside_...` drops from 80 answered to 51 of 80 and stays GREEN, because its floor is 40.
- With the ladder's own `Answering::Any` made `First`, the brick row drops from 170 to 137 and stays green at its floor of 100.
- `a_candidate_in_band_...` pins the parameter, not that `ladder` passes `Alike`. Only the slow editor-core document can catch that. I did not run it under the mutant.

**M4. The body says a limit is never the `On` verdict. That is not so for a limit met while looking for the interior point. BY-INSPECTION, likely.**
- `point_in_face` can refuse `EdgeCarrierUnsupported` ("where p could land in it"). `certify` keeps it as `InBand(())`, the search ends `Ok(None)`, and the cell passes. With the other witnesses on the boundary the answer is `On`, with no escalation and no `Unanswered`.
- Main's callers did the same with it. What is new is that the record now states it as a decided `On`.

## NOTE

**N1. Claim 1: I could not break the premise, and the record really was a second guard.**
- The probe re-reads every vertex, four points an edge and up to 60 certified points a flat face after each answer. About 153,000 sides in topo's integration suite and 33,000 in my boolean hunts gave 0 disagreements, and no `On` with a point off the boundary.
- Handed 320 poses that DO cross, `complex_side` alone certifies wrongly on 61. With main's record it is 17. So 44 more now rest on the callers' premise alone. DEMONSTRATED, sure.
- These poses skip the reduction. Nothing at `complex_side` checks what the reduction proved.

**N2. `On` also covers a complex that offers no deciding point.** No witness at all, or a flat face none of whose candidates certifies, reads `On`. In the hunt, faces lying partly off the boundary read `On` too, box and members alike. The callers treated these alike on main. The docs of `Reading::Side` and `complex_side` do not say it. DEMONSTRATED for the partly-off face, by inspection for the rest; sure.

**N3. `Itself` is not needed for `side_reader::aim_at`.** Its own doc says that an aim off the face only steers the ray. It is conservative and unchanged from main. For check 10 it is right, but nothing I ran pins it: `agreeing-alike` turned none of 509 integration tests red. Sure on the doc, likely on the rest.

**N4. A second thing is "left as it was", and the body names only one.** `across_edges` runs inside the first across-candidate's rung. An undecided `AcrossMeeting` therefore stays live under `Alike` when that candidate passes or answers, and is superseded when it is kept. It errs towards splitting. BY-INSPECTION, likely.

**N5. Off the record, on main too:** `across_edges` drops a meeting that is not finite with no trace, so a box can be offered fewer points than a member. BY-INSPECTION, unsure that it matters.

**N6. Another reader parts in the uncut-shell hunt:** 8 of 358 clean boxes have members with another record (0 with another body). In the 5 I could read, the first difference is at `topo::LinkRead` (`Arc` in the box, `Wedge` at a member). Not this PR's. I did not look for a row.

**N7. Slow-set tests red here, and still red with main's record and search restored, so not this PR's:**
- `a_post_in_band_of_its_holes_wall_is_not_shown_apart`
- `members_that_answer_differently_hold_different_records`
- `caps_that_no_direction_parts_are_read_by_their_boundaries`
- `a_disjoint_union_with_the_m7_8_cube_grafts_its_carriers`
- `subtracting_an_enclosed_m7_8_cube_refuses_before_the_void_door`
- `no_production_file_reaches_the_numeric_target_routines`
- `asymmetric_keels_subtract_as_a_valid_slit`
- `every_door_s_slit_reads_crossing_its_floor`
- `the_slit_reads_crossing_its_floor_at_interval`

`work/green` has rows on the last four. A search of `work/` for the first three by name found no `work/green` row, and I did not search for the two m7_8 ones.

## The other claims
- **3 holds, by reading.** `asked_bare` keeps an answering attempt's live escalations. A face with an undecided candidate and none that certifies leaves its escalation beside `On`. The door's escalation is terminal only where everything left undecided was, so I see no new sliver. A refusal keeps its own payload, but the driver's reason now names `ShellWitnessRead::Side`. The exception on parting is M2.
- **5 holds, by reading.** Every pair out of In, Out, On, Undecided with a limit and Undecided in band goes where it went on main. The `unreachable!` stands: `Undecided` is built only where `kept` is not empty, and `Neither` means empty.
- **6 holds, by reading:** same candidate order, same first refusal, `across_edges` still lazy.
- **7:** the author's rows reproduce (170 of 200, 80 of 80, none parted). My mutants beyond the body's: `ladder-itself` and `ladder-first` (green, M3); `undecided-out`, which answers `Out` where undecided (green, since the door leaves those boxes open); `limit-on`, which reads a limit as `On` (green in the brick row and in 509 integration tests, so no row I ran pins it).

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 only for the body's "left as it was". The first three matter most.

- **S1 (Q2, sure).** shell_witness.rs:137-150. The premise is argued in prose and no caller hands in what proved it. N1 gives the price: 44 of 320 poses. `resolve_roles_geometric` and `shell_verdict` each have a different proof, and the signature shows neither.
- **S2 (Q1/Q7, sure).** shell_witness.rs:112 beside stands.rs:178: two types named `Reading`, one wrapping the other. `loop_roles` (join.rs:5972) then turns `Side(On)` back into an empty default `Tally`, and `undecided` (:5469) has a second arm for the same fact. The callers want three cases, and the type gives them two and a sentinel.
- **S3 (Q4, likely).** stands.rs:531 climbs `Answering::First` where several candidates can answer. The doc of `Answering::First` says such a site refuses at its first kept rung "and is not a climb". Either the use or the rule is off.
- **S4 (Q7, sure).** stands.rs:504-511. `candidates` is a chain of `Result`s with a `once_with`, a `flat_map` and an `Option<Err>`, only to carry one refusal of `across_edges` into the climb. It took me longer to read than the two loops it replaced, and it hides N4.
- **S5 (Q3, likely).** complex_side_rows.rs. Both rows are a search for a counterexample and a floor on one fixed seed, which the discipline says not to mix. The file does not say why the seed is fixed, and there is no override. Probably a class: `ladder_question_rows.rs` fixes its seed too.
- **S6 (Q4, sure).** Stale prose: join.rs:5934 (a loop lying on the boundary "reads undecided") and shell_witness.rs:7 ("the ladder leaves undecided with every witness ON"). Both now read `On`.
- **S7 (Q5, likely).** `PointRead` is named for a reading but is a policy on what is superseded, and "serves alike" is the claim M1 breaks.
- **S8 (sure).** stands.rs:486: a dangling `///` ends the doc of `face_interior_point`.

## What I ran
- The author's two rows, and four hunts: `complex_side` alone (2,090 poses), cut plates (216), uncut shells (740), the result sort (1,260). No member answered otherwise where the premise held. Of the 740 uncut-shell poses, 361 answered clean.
- topo's integration suite with the probe on: 1,405 of 1,442 passed before my 7-minute limit, 10 failed. Nine are N7's. The tenth is `every_suite_file_is_aggregated`, red from my added file.
- The mutants above; `agreeing-alike` and `limit-on` over 516 integration tests chosen by name.

## Not run
- topo's unit-test binary: it ran this box out of memory. So `a_candidate_in_band_...` and the lib rows are read only.
- editor-core and sweep, so the three documents are read only.
- Other ε: everything here is at the default.
- The f64 comparison of 2,920 searches and 5,054 sides was not repeated.
- The frozen head is a draft, so its CI jobs are skipped. The hosted topo and editor-core probe is green on d42b1c69d8, which differs from the head in `work/` files only.
