# Coding of two reviews of PR 11099

"Unrated" = raised in a style, claims or deviations section with no severity. D = DEMONSTRATED, I = BY-INSPECTION. A4 and its Q3 bullet bundle ten surviving faults; each is a separate gap and has its own row. "Cn" = the report's claim n.

| # | Defect | A: no., severity | B: no., severity | Code | Class | Demonstrated | Tally |
|---|---|---|---|---|---|---|---|
| 1 | `stated.rs` `mated` calls `spelled` without regard to `read.role`, so a mate by `flag.plane` / `pivot.axis` / `.point` alone is joined to the whole pose: a false proof (A1), and a reachable `unreachable!` panic (A2). *Arguable: A numbers two MAJORs but says "one cause, one line to fix"; coded as one underlying defect.* B's C4 and C5 say the area held. | 1 and 2, MAJOR, MAJOR | none | UNILATERAL (A) | code | A: D (two red probes) | **yes** |
| 2 | The no-panic argument at `stated.rs:347` is stale prose, and nothing in types or `state` enforces the invariant. *Arguable: the style bullet adds the missing enforcement; coded as one.* | 3, MINOR; style Q4/Q2 | none | UNILATERAL (A) | doc-or-claim | A: I | no |
| 3 | No row pins the height off the pivot's point (`mated.rs:318`) | 4, MINOR | none | UNILATERAL (A) | test-gap | A: D (mutant, red row) | no |
| 4 | No row pins the `maps` comparison in "written alike" (`stated.rs:267`) | 4, MINOR | 2, MINOR | BILATERAL | test-gap | A: D (mutant, red row); B: D (mutant) | no |
| 5 | No row pins a cylinder's direction against the pivot's axis (`mated.rs:335`, `about`) | 4, MINOR | 1, MINOR | BILATERAL | test-gap | A: D (mutant); B: D (mutant) | no |
| 6 | No row pins the `whole` guard for picks and families (`mated.rs:168`) | 4, MINOR | 3, MINOR | BILATERAL | test-gap | A: D (mutant); B: D (mutant) | no |
| 7 | No row pins `settle` for `Against::Plane` (`replay.rs:474, 734`) | 4, MINOR | none | UNILATERAL (A) | test-gap | A: D (mutant) | no |
| 8 | No row pins the `Against::Axis` rests (`replay.rs:1015`) | 4, MINOR | none | UNILATERAL (A) | test-gap | A: D (mutant) | no |
| 9 | No row covers the cut-document case where only the second maker states "alike" | 4, MINOR | none | UNILATERAL (A) | test-gap | A: D (mutant) | no |
| 10 | The fault "a point reverses" survives (A: looks inert) | 4, MINOR | none | UNILATERAL (A) | test-gap | A: D (mutant) | no |
| 11 | The fault "roles only the pose holds are stated" survives (A: looks inert) | 4, MINOR | none | UNILATERAL (A) | test-gap | A: D (mutant) | no |
| 12 | `mated.rs:212` checks `across` of both walls where one suffices; the fault survives as an equivalent mutant | 4, MINOR; style Q2 | none | UNILATERAL (A) | style | A: D that it survives, I that it is equivalent | no |
| 13 | The rounded-corner result comes from an arc in the flat face's boundary, a cause the filed row does not name. *Arguable: they agree on the arc, but A places the loss at `glued_pair_overlap`, B at the `line_bounded` test in `census.rs:14015`.* | 5, MINOR | 5, NOTE | BILATERAL | doc-or-claim | A: D; B: I | no |
| 14 | The rounded-corner row's scope and title are too narrow: a plain round hole anywhere does the same. *Arguable against B5, which implies it but never says the row is too narrow; narrower reading taken.* | 5, MINOR | none | UNILATERAL (A) | doc-or-claim | A: D | no |
| 15 | The rounded-corner result does not depend on the turn or the radius (added evidence more than a defect) | none | 6, NOTE | UNILATERAL (B) | doc-or-claim | B: D | no |
| 16 | The P1 row misnames the faces: all five `CensusUndecidable` name the plate's flat top, not the fillet's face | none | 4, MINOR | UNILATERAL (B) | doc-or-claim | B: D | no |
| 17 | No hosted run has tested the change (draft at dd7937760, test jobs skipped). A alone adds that the frozen head is not on GitHub. | Correction to the brief, unrated | 7, NOTE | BILATERAL | doc-or-claim | A: I; B: I | no |
| 18 | The doc of `a_drafted_wall_is_no_part_of_the_seat` claims every draft; the row tries 0.05 only | 6, NOTE | none | UNILATERAL (A) | doc-or-claim | A: I | no |
| 19 | The test file's header says no row proves by where parts stand, but several bases are not turned | 7, NOTE | none | UNILATERAL (A) | doc-or-claim | A: I | no |
| 20 | `mated::against` returns the first proving pair; if it fails `settle`, no later pair is tried (errs loud) | 8, NOTE | none | UNILATERAL (A) | code | A: I | no |
| 21 | The "written alike" join exceeds the row's ask, and the PR body mentions it only among the faults | Deviations, unrated | none | UNILATERAL (A) | doc-or-claim | A: I | no |
| 22 | The row's third "Owed" item (state both planes of a cut flag) was not built, and the PR does not say so | none | 8, NOTE | UNILATERAL (B) | doc-or-claim | B: I | no |
| 23 | The text says "contains the flag's line"; the code also proves planes parallel to it. *A's C1 derives the same algebra but raises no mismatch.* | none | 9, NOTE | UNILATERAL (B) | doc-or-claim | B: I | no |
| 24 | The clause lists the wall under the first rung; the code reports `MarginIdentity` | none | C8, unrated | UNILATERAL (B) | doc-or-claim | B: I | no |
| 25 | The part-cut row describes a silent gap, so P2 may be too low. *Arguable: A's C11 considered that priority and found it right, so A did not raise it.* | none | C11, unrated | UNILATERAL (B) | doc-or-claim | B: I | no |
| 26 | `reverses` builds a fake `RoleRead` on `VarId::WORLD` | style Q7, unrated | style Q7, unrated | BILATERAL | style | A: I; B: I | no |
| 27 | `flag_and_pivot_mates.rs` made `pub(crate)` wholesale, `#[test]` functions included | style Q7, unrated | style Q7, unrated | BILATERAL | style | A: I; B: I | no |
| 28 | One loop in `mated` does two jobs, and its `role` is not the read's role | style Q7, unrated | none | UNILATERAL (A) | style | A: I | no |
| 29 | Five small structs for "a pose, and where it is held" | style Q1, unrated | none | UNILATERAL (A) | style | A: I | no |
| 30 | Unwrapped comment lines in the new test file (:242, :437) | style Q5, unrated | none | UNILATERAL (A) | style | A: I | no |
| 31 | Two assertions pin filed defects as the expected answer, and neither tracker row says so | none | style Q3, unrated | UNILATERAL (B) | style | B: I | no |
| 32 | `pose_at`'s `Cut` arm need has no tracker row; wildcard arms on `PoseDef` let a new case be misread silently | none | style Q6, unrated | UNILATERAL (B) | style | B: I | no |
| 33 | `against` zips two leans lists, so a mixed flag/pivot pair would truncate silently | none | style Q7, unrated | UNILATERAL (B) | style | B: I | no |
| 34 | A pivot's coaxiality has two routes, with unclear division | none | style Q1, unrated | UNILATERAL (B) | style | B: I | no |
| 35 | `mated.rs` header "No copy's placement is read" is untrue of the computation | none | style Q5, unrated | UNILATERAL (B) | style | B: I | no |
| 36 | `mated::of` runs `held_on` per row, so cost grows as rows × mates | none | style Q7, unrated | UNILATERAL (B) | style | B: I | no |
| 37 | All 12 rows are in the slow set, so only the nightly runs them after merge | none | style Q2, unrated | UNILATERAL (B) | style | B: I | no |

## Counts

- Rows: 37.
- Bilateral: 7 (rows 4, 5, 6, 13, 17, 26, 27).
- Unilateral to A: 17. MAJOR 1 (row 1); MINOR 9 (2, 3, 7-12, 14); NOTE 3 (18-20); unrated 4 (21, 28-30).
- Unilateral to B: 13. MAJOR 0; MINOR 1 (16); NOTE 3 (15, 22, 23); unrated 9 (24, 25, 31-37).
- Demonstrated unilateral: 11. A 9 (1, 3, 7-12, 14); B 2 (15, 16).
- **Tally rows: 1** (row 1, raised by A). If A1 and A2 were counted as two defects, it would be 2, both A's.
