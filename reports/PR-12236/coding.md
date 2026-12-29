# Coding of A against B, PR 12236

A blank side means that the report never mentioned the defect. A severity in 'style' means that it was raised in the style section; 'unrated' means outside the numbered findings.

| # | Defect | A: number, severity | B: number, severity | Code | Class | Demonstrated | Tally | Note |
|---|---|---|---|---|---|---|---|---|
| 1 | sweep row `a_recorded_pair_that_stays_unread_is_not_called_stale` is red at head: assertion and header still pin the old `NonPlanarTrim` refusal | 1; MAJOR | 1 (first bullet), style Q4; MAJOR | BILATERAL | test-gap | A: DEMONSTRATED; B: DEMONSTRATED | no |  |
| 2 | Seven further sweep rows red at head for the same reason (curved_copies:431; an_op_never_joins:1449; point_touch_records:833, :881; cross_solid_apart:993, :1239, :1305) |  | 1 (the rest); MAJOR | UNILATERAL B | test-gap | B: DEMONSTRATED | YES | ARGUABLE: A names the class (tests outside topo/src pinning the old refusal) but says 'I found only this one'. Narrower reading: only the named test matches. On the wider reading this merges into row 1 and leaves the tally. The ninth red row is row 3's symptom. |
| 3 | `confirm_patch` (census.rs:21111) takes the door's new `TouchingBoundary` as final, so a record's carry is refused where main reached `face_interiors_meet`; the Boolean's refusal gets worse |  | 2; MAJOR | UNILATERAL B | code | B: DEMONSTRATED | YES | ARGUABLE only slightly: A2 says record carrying now gets a different answer from the door, but never that this reader mishandles it. |
| 4 | End discs of two cylinder copies in band now read `SameSideInterference`; the PR does not mention it, and a tracker row needs a look |  | 1 (second bullet), Deviations; MAJOR (inside 1) | UNILATERAL B | doc-or-claim | B: DEMONSTRATED | no | Undisclosed change; B thinks the answer itself right. Its red test is counted in row 2. |
| 5 | PR body understates what was not run: the fast sets of dependents were not run either |  | 1 (last para), Ratings; MAJOR (inside 1) | UNILATERAL B | doc-or-claim | B: BY-INSPECTION | no | ARGUABLE: A1 notes that the PR ran only three crates, but does not call the body wrong. Narrower reading taken. |
| 6 | Claim 'only the check at rest asks the region door' is false: Boolean, flush door and record carrying ask it too | 2, claim 12; MINOR | 3, claim 12; MINOR | BILATERAL | doc-or-claim | A: BY-INSPECTION; B: BY-INSPECTION (and by its finding 2) | no |  |
| 7 | No row in the PR exercises those three other consumers | 2; MINOR |  | UNILATERAL A | test-gap | A: BY-INSPECTION | no | ARGUABLE: B's 'untested dependents' is about existing rows not run. Narrower reading taken. |
| 8 | What stays loud is understated in the body and the new P1 row: many ordinary scenes, chiefly touches ending where an arc of either part starts | 3, claim 10; MINOR | 4, claim 10; MINOR | BILATERAL | doc-or-claim | A: DEMONSTRATED; B: DEMONSTRATED | no | Scene lists overlap without being equal (B adds a wall across a hole, of neither class). |
| 9 | Guard F2: `ArcsClear` checking one face's arcs only (in_plane.rs:265) turns no row red | 4; MINOR |  | UNILATERAL A | test-gap | A: DEMONSTRATED | no |  |
| 10 | Guard F3: a flat pair decided to meet with arcs not in sight, cleared anyway (census.rs:16557), turns no row red | 4; MINOR |  | UNILATERAL A | test-gap | A: DEMONSTRATED | no | B planted a like fault (claim 3) but reports it as support for the claim, not as a gap. |
| 11 | F4: an unread opposed coplanar pair told as `apart` (census.rs:10869) turns no row red, and nothing says it is redundancy | 4; MINOR |  | UNILATERAL A | test-gap | A: DEMONSTRATED | no |  |
| 12 | Document (editor) rows cannot see `arcs_in_sight` being unsound: none of seven faults turns one red | 4; MINOR |  | UNILATERAL A | test-gap | A: DEMONSTRATED | no |  |
| 13 | The branch that asks the faces' own edges after any door refusal (census.rs:12010) is held by no test | 5, claim 11; MINOR | claim 11; unrated | BILATERAL | test-gap | A: BY-INSPECTION; B: DEMONSTRATED | no | ARGUABLE: same branch, opposite advice (A keep it, B drop or file it). |
| 14 | That branch's widening beyond `NonPlanarTrim` is unreported, its comment (12016-12020) is false for arc pairs, and its reliance on `face_interiors_meet` is unwritten | 5, Deviations; MINOR |  | UNILATERAL A | doc-or-claim | A: BY-INSPECTION | no |  |
| 15 | The variable `arcs` with `refused(\|_\| true)` (census.rs:12010) is misnamed | 5; MINOR | style Q7; style | BILATERAL | style | A: BY-INSPECTION; B: BY-INSPECTION | no |  |
| 16 | `on_one_plane` drops coplanar pairs from two comparisons unchecked; 'no pose leaves one unread' is asserted nowhere | 6; MINOR | 5, claim 9; MINOR | BILATERAL | test-gap | A: BY-INSPECTION; B: BY-INSPECTION | no |  |
| 17 | The second decided-meeting test's copy of arm 1's skips has no `InSight` skip | 6; MINOR |  | UNILATERAL A | test-gap | A: BY-INSPECTION | no |  |
| 18 | Honejoin line-edge row rests its P4 on a census refusal that may no longer hold | 7; NOTE |  | UNILATERAL A | doc-or-claim | A: BY-INSPECTION | no | B's claim 14 passes the closings but does not mention this row. |
| 19 | in_plane.rs:53-56 'the verdict, and the only one' is stale | 8; NOTE | style Q5; style | BILATERAL | doc-or-claim | A: BY-INSPECTION; B: BY-INSPECTION | no |  |
| 20 | blend_carries_contacts.rs:272-274 is stale | 8; NOTE | style Q4; style | BILATERAL | doc-or-claim | A: BY-INSPECTION; B: BY-INSPECTION | no |  |
| 21 | Tracker row a-crescent-seat-a-thousand-bands-deep is stale | 8; NOTE | claim 14; unrated | BILATERAL | doc-or-claim | A: BY-INSPECTION; B: BY-INSPECTION | no |  |
| 22 | Other stale text: link.rs:75, :1025; census.rs:11727, 11879, ~19639; curved-copies row; charttail program | 8; NOTE |  | UNILATERAL A | doc-or-claim | A: BY-INSPECTION | no | Same class as rows 19-21 and 23, different places. |
| 23 | Stale prose at census.rs:16000 and :16039 contradicts the new paragraph between them |  | style Q4; style | UNILATERAL B | doc-or-claim | B: BY-INSPECTION | no |  |
| 24 | PR body misplaces the point reader and the interiors rule in outline.rs | 9; NOTE |  | UNILATERAL A | doc-or-claim | A: BY-INSPECTION | no |  |
| 25 | A flat pair with an arc is refused as 'a curved face of one is within reach', though both are flat |  | 6; NOTE | UNILATERAL B | contract-API | B: BY-INSPECTION | no | ARGUABLE against row 26. Narrower reading: a wrong message is not a missing reason. |
| 26 | The 'not decided' findings do not say that the fillet is the reason | Newcomer; unrated |  | UNILATERAL A | contract-API | A: DEMONSTRATED | no | ARGUABLE: see row 25. |
| 27 | The advice 'move the geometry so the faces clearly touch' is given for seats that clearly do |  | Newcomer; unrated | UNILATERAL B | contract-API | B: DEMONSTRATED | no | Main says it too. |
| 28 | `ArcUnread` is reached by no geometry, yet has seven wiring sites | claim 11; unrated |  | UNILATERAL A | code | A: BY-INSPECTION | no |  |
| 29 | `ray_walk::on_boundary` is `#[cfg(test)]`, alive only for its own rows | claim 9; unrated |  | UNILATERAL A | style | A: BY-INSPECTION | no |  |
| 30 | `Outline::measures` is a further holder of the arc-area formula and arc shape | style Q1 *; style |  | UNILATERAL A | style | A: BY-INSPECTION | no |  |
| 31 | `point_in_outline` repeats the loop walk of containment.rs | style Q1 *; style |  | UNILATERAL A | style | A: BY-INSPECTION | no |  |
| 32 | The arc pair is mapped twice with different tables | style Q1 *; style |  | UNILATERAL A | style | A: BY-INSPECTION | no |  |
| 33 | The outline's `map` must be the identity for arcs, and nothing enforces it (outline.rs:345-354) | style Q2 *; style | style Q2; style | BILATERAL | style | A: BY-INSPECTION; B: BY-INSPECTION | no |  |
| 34 | chart_region_arc_rows.rs:745-761 asserts only `wrong == 0`, so a door that always refuses passes | style Q3 *; style |  | UNILATERAL A | test-gap | A: BY-INSPECTION | no |  |
| 35 | in_sight_rows.rs:218-305: 'held' is met by any nearby finding, short runs skipped, three scenes by default | style Q3 *; style |  | UNILATERAL A | test-gap | A: BY-INSPECTION | no |  |
| 36 | `two_discs_that_touch_at_their_rims_stay_loud` also passes with no finding |  | style Q3; style | UNILATERAL B | test-gap | B: BY-INSPECTION | no |  |
| 37 | `length_hi` is one name for two different numbers on an ellipse arc | style Q1; style |  | UNILATERAL A | style | A: BY-INSPECTION | no |  |
| 38 | `outline_apart::Edge` carries a `line` that is not read for an arc | style Q2/Q7; style |  | UNILATERAL A | style | A: BY-INSPECTION | no | ARGUABLE against row 39: same struct, different complaint. Narrower reading taken. |
| 39 | `outline_apart::Edge` nearly repeats `OutlineEdge`, and its `arc` holds an edge whose own `arc` must be Some by convention |  | style Q1; style | UNILATERAL B | style | B: BY-INSPECTION | no | ARGUABLE: see row 38. |
| 40 | `feet_on` returns a nested Option used only for `is_some()` | style Q7; style |  | UNILATERAL A | style | A: BY-INSPECTION | no |  |
| 41 | `PartedBy::InSight` sits in a ladder of separations and parts nothing; `arcs_in_sight` mapped two ways | style Q7; style |  | UNILATERAL A | style | A: BY-INSPECTION | no |  |
| 42 | `mod of_polygons` keeps old names and a trait alive for tests alone | style Q7; style | style Q1; style | BILATERAL | style | A: BY-INSPECTION; B: BY-INSPECTION | no |  |
| 43 | chart_region.rs says polygon where it holds outlines (3725, 3711, header) | style Q5; style |  | UNILATERAL A | style | A: BY-INSPECTION | no | ARGUABLE against row 44: both old vocabulary, different places. Narrower reading taken. |
| 44 | chart_region.rs:1894, 2291, 7804 name functions that are gone or test shims |  | style Q4; style | UNILATERAL B | style | B: BY-INSPECTION | no | ARGUABLE: see row 43. |
| 45 | chart_region.rs is overgrown and should shed code | style Q8; style | style Q8; style | BILATERAL | style | A: BY-INSPECTION; B: BY-INSPECTION | no | ARGUABLE: same defect, different code to move. |

## Counts

- Rows: 45
- Bilateral: 12
- Unilateral to A: 23 (MINOR 7, NOTE 3, unrated 3, style 10)
- Unilateral to B: 10 (MAJOR 4, NOTE 1, unrated 1, style 4)
- Demonstrated unilateral: 9 (A 5, B 4): rows 2 (B, MAJOR), 3 (B, MAJOR), 4 (B, MAJOR (inside 1)), 9 (A, MINOR), 10 (A, MINOR), 11 (A, MINOR), 12 (A, MINOR), 26 (A, unrated), 27 (B, unrated)
- Tally rows: 2: 2, 3
