# Correspondence of reports A and B, PR 10999 at f27812262

Read: A.md and B.md only. DEM = DEMONSTRATED, INSP = BY-INSPECTION. "Unlabelled" = raised in prose with no severity.
Style-section items have severity "Style"; their class column says what the content is.

## 1. Findings

| # | Finding | A: label, severity | B: label, severity | Raised by | Class | Evidence |
|---|---|---|---|---|---|---|
| 1 | A touch on a split's below side refuses the whole split (`reading_made` body index = port) | MAJOR 1, MAJOR | M1, MAJOR | BILATERAL | code | A DEM, B DEM |
| 2 | A real rest lost in silence where the `⊔` found the pair overlapping elsewhere | MAJOR 2, MAJOR | M2, MAJOR (also S4) | BILATERAL | code | A DEM, B DEM |
| 3 | Part-made, part-carried touch: triple-cited record, false could-not-look, touches missing | MAJOR 3, MAJOR | M3, MAJOR; m1, MINOR (also S4) | BILATERAL | code | A DEM, B DEM |
| 4 | A divided edge is never "carried", so its pairs are read again (`on_carrier_of`, README) | MINOR 4, MINOR | never mentioned | UNILATERAL A | code | A DEM |
| 5 | "Said once" / *Not yet* note omits false unread pairs between flat pieces | MINOR 5, MINOR | never mentioned | UNILATERAL A | doc or claim | A DEM |
| 6 | Touches now recorded between solids that still overlap; the two doors differ, unsaid | NOTE 6, NOTE | never mentioned | UNILATERAL A | contract or API | A DEM |
| 7 | `MadeCells::reads` answers false on an unread descent, unsaid at the kernel door | NOTE 7, NOTE | never mentioned | UNILATERAL A | contract or API | A INSP |
| 8 | Pre-existing `ContactCarry Unread` split refusals, same on the merge base | NOTE 8, NOTE | n1, NOTE | BILATERAL | code (not this PR's) | A DEM, B DEM |
| 9 | Verification section empty, no gate evidence for this head | "Gate" in the closing section, unlabelled | n3, NOTE | BILATERAL | doc or claim | A INSP, B INSP |
| 10 | Planted faults survive the PR's suite file | Style 4, Style (also MAJOR 1, last bullet) | m2, MINOR | BILATERAL | test gap | A DEM, B DEM (surviving mutants) |
| 11 | A made touch is tested only on port 0, never on the below side | Style 3, Style | M1 bullet and Ratings, unlabelled | BILATERAL | test gap | A INSP, B INSP |
| 12 | `census_of_made` is a second driver beside `census_with` | Style 1, Style | S1, Style | BILATERAL | style | A INSP, B INSP |
| 13 | Two pair-scoping mechanisms; `reads_faces` called by hand at four arms | Style 2, Style | S2, Style | BILATERAL | style | A INSP, B INSP |
| 14 | "Decided" spelled twice (`censused`, `groups`), two `retain`s, `grouped_past` between | Style 7, Style | S3, Style | BILATERAL | style | A INSP, B INSP |
| 15 | "The door adds no material" is a precondition held only by prose | Style 10, Style | S5, Style | BILATERAL | contract or API | A INSP, B INSP |
| 16 | `name_made` takes the body index from its caller | Style 6, Style | S6, Style | BILATERAL | style | A INSP, B INSP |
| 17 | Unwrapped doc-comment lines | Style 13, Style | S11, Style | BILATERAL | style | A INSP, B INSP |
| 18 | `Lineage::grown` removal may not be needed | Style 5, Style | never mentioned as such (its mutant is in m2) | UNILATERAL A | style | A DEM (no change in 32 unions) |
| 19 | `checks/at_rest.rs` header omits the split and shell groups | Style 8, Style | never mentioned | UNILATERAL A | doc or claim | A INSP |
| 20 | Parent work row, fact 4, contradicts itself | Style 9, Style | never mentioned | UNILATERAL A | doc or claim | A INSP |
| 21 | `Made::of` public with a panic; surface wider than its use | Style 11, Style | never mentioned | UNILATERAL A | contract or API | A INSP |
| 22 | Disclosed "said by door and product" case has no work row | Style 12, Style | never mentioned | UNILATERAL A | doc or claim | A INSP |
| 23 | `census.rs` is 31,096 lines and gains a third entry | Style 14, Style | never mentioned | UNILATERAL A | style | A INSP |
| 24 | A line touch costs the user three long `unproven-coincidence` findings | "What using it showed", unlabelled | never mentioned | UNILATERAL A | contract or API | A DEM (observed in use) |
| 25 | Stale premise at `census.rs:1066-1069` and `coincidence.rs` `CensusAtRest` | never mentioned | m3, MINOR | UNILATERAL B | doc or claim | B INSP |
| 26 | `a_part_instanced_twice_is_replayed_once` fails its premise at head and merge base | never mentioned | n2, NOTE | UNILATERAL B | test gap (perhaps environment) | B DEM |
| 27 | `door_rows` infers "this door gathers" from the carry | never mentioned | S7, Style | UNILATERAL B | style | B INSP |
| 28 | `grouped_past` maps a missing solid to group 0, a real group | never mentioned | S8, Style | UNILATERAL B | code | B INSP |
| 29 | `cells()` repeats `SourceGeometry::of`; `name_made` repeats `arrival_rows` | never mentioned | S9, Style | UNILATERAL B | style | B INSP |
| 30 | `groups_past` has a row for an unreached case, none for the overlapping pair that occurs | never mentioned | S10, Style | UNILATERAL B | test gap | B INSP |
| 31 | Both sides' findings sit on the split node with no hint of the side | never mentioned | "Using it", unlabelled | UNILATERAL B | contract or API | B INSP |

Merged:
- **Row 3**: B's M3 and m1 into A's MAJOR 3. A gives both scenes under one label: wedges on a shared line (B's M3) and, with index 0, a pegged lid with 18 rows and 4 could-not-look (the counts of B's m1).
- **Rows 2 and 3**: B's S4 (the "carried" argument is false and is repeated in the README and `groups_past`) is the doc side of these two. A says the same in MAJOR 2 and in its Ratings.
- **Row 1**: B's remarks that the message names an internal table, and that "refuses nothing" is false.
- **Row 10**: all planted faults of each report. Shared: `grown`, `on_carrier_of`/`holds_as` always true, `rows_before`, the bar unchanged, parts of one solid. A alone: groups dropped by a mirror and by a placement.

## 2. Tally candidates

None. Every MAJOR of either report is bilateral, and MAJOR in both.

## 3. Counts

- Distinct findings: 31. Bilateral: 13 (rows 1-3, 8-17).
- Unilateral A: 11. MAJOR 0, MINOR 2, NOTE 2, Style 6, unlabelled 1.
- Unilateral B: 7. MAJOR 0, MINOR 1, NOTE 1, Style 4, unlabelled 1.
- Bilateral with a different severity: 1 (row 10, A Style, B MINOR). Rows 9 and 11 are labelled in one report and unlabelled in the other, and are not counted.

## 4. Unsure

- **Row 3 is the one that could move the tally.** B's cause is that cells ON the split plane are misclassed as carried, checked by a trial fix. A gives the same scene and symptoms, but only a "likely" cause (carried vertex pairs filtered out, so the edge never settles), and its claim 1 says it found no made cell classed as carried. I coded the defect, not the diagnosis: bilateral. Coding the diagnosis as its own finding would make it UNILATERAL B, MAJOR, code, DEMONSTRATED: one candidate.
- **M3 and m1 as two defects** is defensible, since B's trial fix is reported for M3 only. Both would still be bilateral: 14 bilateral, and 2 with a different severity (m1 is MINOR in B, inside a MAJOR in A).
- **Row 5** follows from row 3 and might be folded into it. Kept, as it is about what the docs disclose.
- **Row 8**: A also lists an `UnsupportedJoin` refusal and a vertex-face record, which B does not. I matched on the `ContactCarry` refusal; neither report shows that the documents are the same.
- **Rows 11 and 16** are near row 1 (its missing test and its enabling signature). Kept apart, as fixing the index would leave both.
- **Rows 19 and 25** are the same kind of staleness (docs that predate a split's and a shell's census) at different places. Kept as two, as neither report names the other's place.
