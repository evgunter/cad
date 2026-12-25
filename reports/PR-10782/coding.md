# Correspondence of reviews A and B

| # | Defect | A: no., severity | B: no., severity | Code | Class | Demonstrated | Tally |
|---|---|---|---|---|---|---|---|
| 1 | A flip inside a cut's first plane is not walked: `flip(cut(a,b))` and `cut(flip(a),b)` slide opposite ways, and the second passes the odd-flip refusal. A's S1 (`kept` answers two questions) is folded in as the structural cause at the same lines; arguable, it could be a style row of its own | 1, S1, MINOR | 2, MINOR | BILATERAL | code | A DEMONSTRATED; B DEMONSTRATED | no |
| 2 | `INTENT-STAGE3-SPEC.md:187` still says that a flag mate carries an orientation, and omits it from the identity sentence | 2, MINOR | 4, MINOR | BILATERAL | doc-or-claim | A BY-INSPECTION; B BY-INSPECTION | no |
| 3 | The guide's values section and the Python `Coord` docs do not say that a flag leaves `Coord.slide()` | 3, MINOR | 3, MINOR | BILATERAL | doc-or-claim | A BY-INSPECTION; B BY-INSPECTION | no |
| 4 | `Coord.slide("x")` on a flag mate refuses as "delete one" and never names `Coord.slide()` (A labels its whole finding by inspection, but says that it ran this) | 3, MINOR | 5(c), MINOR | BILATERAL | contract-API | A DEMONSTRATED; B DEMONSTRATED | no |
| 5 | The enclosure row runs `Interval` with no box, so it encloses only a point or rounding, and it never varies the target | 7, NOTE | 7, MINOR | BILATERAL | test-gap | A BY-INSPECTION; B BY-INSPECTION | no |
| 6 | A flag's slide is a separate path beside the chart (`slid_along_a_flag` and early branches in seat and solve or read-back) | S3, style | Style Q1 (first), style | BILATERAL | style | A BY-INSPECTION; B BY-INSPECTION | no |
| 7 | Edited doc comments run past the wrap. Arguable: the examples differ, `pose.rs` being the only file in common; matched as one general defect | S7, style | Style, Small, style | BILATERAL | style | A BY-INSPECTION; B BY-INSPECTION | no |
| 8 | The direction in which a flag's slide runs ("face on its left") is nowhere that a Python user reads. Arguable: B 4 says that DESIGN does not state which line the slide runs along, which is another text and another point | 3, MINOR | none | UNILATERAL A | doc-or-claim | A BY-INSPECTION | no |
| 9 | The PR body's list of moved ratified text omits `ASSEMBLY.md` (B's claim 13 says that the body names the clauses it changed) | 4, NOTE | none | UNILATERAL A | doc-or-claim | A BY-INSPECTION | no |
| 10 | The `mate_backwards` recourse on the bolt example stands the bolt upside down and does not mention the sense | 5, NOTE | none | UNILATERAL A | contract-API | A DEMONSTRATED | no |
| 11 | `mate/value.rs:1770` takes off an along-line part that is never there, and its comment claims the need (6 and S4, one defect) | 6 (first), S4, NOTE | none | UNILATERAL A | code | A DEMONSTRATED | no |
| 12 | `eval/wire/pose.rs:874` brings the edge's line onto the plane with no reachable effect | 6 (second), NOTE | none | UNILATERAL A | code | A DEMONSTRATED | no |
| 13 | The prose list "plane, axis, pivot or direction" is written out about 25 times. Arguable against B 3, which is about value lists left stale and not about this repetition | S2, style | none | UNILATERAL A | style | A BY-INSPECTION | no |
| 14 | Hand lists over kinds at `measure.rs:383` and `eval/wire.rs:3666` omit the new kinds silently. Arguable against B's `leaves` item: same class, other sites | S5, style | none | UNILATERAL A | style | A BY-INSPECTION | no |
| 15 | The test helper `values` reads a pose through an unrelated split | S6, style | none | UNILATERAL A | style | A BY-INSPECTION | no |
| 16 | The docs say that two flags mated "rest" the faces; without a flip the part is buried and nothing refuses. B marks it "docs only", so the class is doc-or-claim. Arguable: read as contract-API it would enter the tally | none | 1, MAJOR | UNILATERAL B | doc-or-claim | B DEMONSTRATED | no |
| 17 | The other texts on what each mate leaves omit the new kinds (`ASSEMBLY.md:115`, `mate.rs:786`, the `mate/value.rs` header), and a pivot's `Coord.spin()` is unnamed. Arguable: B gives this and row 3 as one finding; split because A named only the guide, the stub and the flag | none | 3, MINOR | UNILATERAL B | doc-or-claim | B BY-INSPECTION | no |
| 18 | DESIGN `[placement.values]` says that a placement writes an orientation where mates fix a direction; a flag writes none, and the PR body is silent on it | none | 4, MINOR | UNILATERAL B | doc-or-claim | B BY-INSPECTION | no |
| 19 | The refusal for an edge that does not bound the face gives the wrong recourse | none | 5(a), MINOR | UNILATERAL B | contract-API | B DEMONSTRATED | no |
| 20 | The refusal for a read slide off the line offers a target axis, which a flag mate does not admit | none | 5(b), MINOR | UNILATERAL B | contract-API | B DEMONSTRATED | no |
| 21 | No row catches `Slide` or `Spin` of a pivot or a flag made a no-op (four mutants, one gap) | none | 6 (first), MINOR | UNILATERAL B | test-gap | B DEMONSTRATED | no |
| 22 | No row catches `flip_reverses` answering "no" for a pivot's axis and a flag's plane and line | none | 6 (second), MINOR | UNILATERAL B | test-gap | B DEMONSTRATED | no |
| 23 | No row catches a pivot's `point` role giving the axis's foot | none | 6 (third), MINOR | UNILATERAL B | test-gap | B DEMONSTRATED | no |
| 24 | No row catches a fault in the pivot arm of `unobservable.rs` | none | 6 (fourth), MINOR | UNILATERAL B | test-gap | B DEMONSTRATED | no |
| 25 | No row runs a pivot mate at a dual or an interval scalar. Arguable: B puts it inside its finding 7; split because A's finding 7 is on the flag row alone | none | 7, MINOR | UNILATERAL B | test-gap | B BY-INSPECTION | no |
| 26 | A pivot mate's box is much wider than that of the equivalent axis mate | none | 8, MINOR | UNILATERAL B | code | B DEMONSTRATED | no |
| 27 | One new row is over the 0.25 s bar (0.257 s). Arguable: A timed the same row at 138 ms and reported no defect, so A did not raise it. Test-gap is the nearest class | none | 9, NOTE | UNILATERAL B | test-gap | B DEMONSTRATED | no |
| 28 | No row saves and loads one of the four new roles | none | 10, NOTE | UNILATERAL B | test-gap | B BY-INSPECTION | no |
| 29 | The "0 findings" and drafted-wall rows moved with the split without being reported (B's deviations section, no severity) | none | Deviations, Silent, unrated | UNILATERAL B | doc-or-claim | B BY-INSPECTION | no |
| 30 | `read_off_face_with` is two functions in one, joined by a wildcard | none | Style Q7, style | UNILATERAL B | style | B BY-INSPECTION | no |
| 31 | `leaves` (`mate/solve.rs:794`) still lists three families by hand. Arguable against A's S5: other sites | none | Style Q1 (second), style | UNILATERAL B | style | B BY-INSPECTION | no |
| 32 | The comment "Two axes kept keep the third" (`mate/coset.rs:954`) now stands over the flag arm and says nothing of its line | none | Style Q2, style | UNILATERAL B | style | B BY-INSPECTION | no |
| 33 | `PoseValue::Flag`'s doc "no reader sees a slide along it" promises more than the type shows | none | Style Q5, style | UNILATERAL B | style | B BY-INSPECTION | no |

## Counts

- Rows: 33
- Bilateral: 7
- Unilateral to A: 8 (MAJOR 0, MINOR 1, NOTE 4, unrated 0, style 3)
- Unilateral to B: 18 (MAJOR 1, MINOR 10, NOTE 2, unrated 1, style 4)
- Demonstrated unilateral: 12 (A: rows 10, 11, 12; B: rows 16, 19, 20, 21, 22, 23, 24, 26, 27)
- Tally rows: 0 

## Not coded as findings

- Limits that a report calls disclosed or true, such as the findings a flush seat still carries (both reports).
- B's claim 9: two rows already red on the merge base, one with no open tracker row found. Not a defect of this PR.
- B's claim 8: the wildcard in `SeatReads::read`, which B says a viewer row covers.
- B's finding 6: the five surviving mutants that B judges equivalent or invisible, and its remark that the body does not say the group is unheld (part of rows 21 to 24).
