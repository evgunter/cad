# Coding of reviews A and B, change 10868

Rules applied: a finding is split where it packs separate defects; a claim that merely misreports a defect is folded into that defect; a Style entry that restates a graded finding counts once, at the graded severity. "-" means never mentioned.

| # | Finding | A | B | Code | Class | Evidence |
|---|---|---|---|---|---|---|
| 1 | Body cut across an undecided joint and joined again refuses in most cases (`Coincidence(SectorSide, Moot)`); the PR body's "cut, joined" overclaims (A M2; B MAJOR 1) | MAJOR | MAJOR | BILATERAL | code + claim | demonstrated, both |
| 2 | `a_joint_cut_across_and_joined_again_is_one_edge` meets only a decided crease, so the undecided arm of `joinable` is untested (A M3; B MAJOR 1) | MAJOR | MAJOR | BILATERAL | test gap | demonstrated, both (A also by mutant) |
| 3 | `validate.rs:1112`: the `Unmarked` doc omits an `Open` edge that reports nothing (A m1 part; B MINOR 3 part) | MINOR | MINOR | BILATERAL | doc | inspection |
| 4 | `rest_by_wedge` mixes two mechanisms by wall kind and has to be traced (A S2; B Style 6) | Style | Style | BILATERAL | style | inspection |
| 5 | `agrees_over` repeats the halving walk of `covers` (A S4; B Style 5) | Style | Style | BILATERAL | style | inspection |
| 6 | Test readers find tangent edges by the stored `TangentIntersection`, which a swept strut no longer stores: the `reach_continuation` guard is red; `review_m5_pr9_inband_at_rest.rs:71` is vacuous (A M1 part) | MAJOR | - | UNILATERAL-A | test gap | demonstrated (red test, green on parent); second site by inspection |
| 7 | Four count pins and floors are red: a revolve's decision counts, and three `revalue_corpus` rows, one under its floor (A M1 part) | MAJOR | - | UNILATERAL-A | test gap | demonstrated (red tests, green on parent) |
| 8 | The PR does not say that the rest of the slow set was not run (A M1 part) | MAJOR | - | UNILATERAL-A | claim | inspection |
| 9 | Nothing pins `edge_at_rest`'s use of `WedgeWalk::changes` (A M3 part) | MAJOR | - | UNILATERAL-A | test gap | demonstrated (surviving mutant, selected sets) |
| 10 | Nothing pins the `edge_faces_run_on` guard in `describe_edges`' row closure (A M3 part) | MAJOR | - | UNILATERAL-A | test gap | demonstrated (surviving mutant, selected sets) |
| 11 | Other docs state the retired rule: `certify.rs`, `validate.rs:7424`/`:7437`, `swept.rs`, `revolve/mod.rs`, `extrude.rs`, three test docs (A m1 rest, S1) | MINOR | - | UNILATERAL-A | doc | inspection |
| 12 | Files of some decided shallow joints, as exported, refuse on the STEP round trip (`VertexBuilt`) (A m2) | MINOR | - | UNILATERAL-A | code | demonstrated |
| 13 | `replace_face::derive_edge` still reads the stored variant, so one geometry has two refusals (A n1) | NOTE | - | UNILATERAL-A | code | demonstrated |
| 14 | `WedgeWalk::changes` fails open on unread stations (A n2) | NOTE | - | UNILATERAL-A | code | inspection |
| 15 | `runs_on` says no on spline-wall pairs whose normals agree (A n3) | NOTE | - | UNILATERAL-A | code | demonstrated |
| 16 | `joinable`'s five booleans form an unexplained lattice (A S3) | Style | - | UNILATERAL-A | style | inspection |
| 17 | Two tangency predicates, `states_or_reads_tangent` and `loop_joints::wedge_of` (A S5) | Style | - | UNILATERAL-A | style | inspection |
| 18 | `row_on_its_walls` is called at three doors, so a fourth could omit it (A S6) | Style | - | UNILATERAL-A | style | inspection |
| 19 | Ragged comment wrapping (A S7) | Style | - | UNILATERAL-A | style | inspection |
| 20 | Import takes the shared row only along a plane's chart axis, so re-import depends on the file's reference directions; the tracker row's "No file is known" is falsified by it (B MAJOR 2) | - | MAJOR | UNILATERAL-B | code | demonstrated (same geometry, turned frames, refuses); the wider class by inspection |
| 21 | `topo/README.md:591` says a cusp is stored as `TangentIntersection` (B MINOR 3 part) | - | MINOR | UNILATERAL-B | doc | demonstrated |
| 22 | `topo/README.md:563` "nothing more is asked" is untrue: the run-on read can fail to decide (B MINOR 3 part) | - | MINOR | UNILATERAL-B | doc | inspection |
| 23 | A test doc in `edge_wedge.rs:2186` names a plane/cylinder pair that its body lacks (B MINOR 4) | - | MINOR | UNILATERAL-B | test/doc | inspection |
| 24 | Revolved near-cylinder cones refuse (B NOTE 5) | - | NOTE | UNILATERAL-B | code | demonstrated |
| 25 | Near-collinear line/line body passes tier 3, but embedding and re-import refuse (B NOTE 5) | - | NOTE | UNILATERAL-B | code | demonstrated |
| 26 | Arc/arc revolved strut rests `InBand` with class `None` and no finding (B NOTE 5) | - | NOTE | UNILATERAL-B | code | demonstrated, cause unsure |
| 27 | A brick face through the strut refuses, open or decided (B NOTE 5) | - | NOTE | UNILATERAL-B | code | demonstrated |
| 28 | "Undecided" is defined three ways (B Style 1) | - | Style | UNILATERAL-B | style | inspection |
| 29 | The plane-pair test is re-spelled per crate (B Style 2 part) | - | Style | UNILATERAL-B | style | inspection |
| 30 | The stored-shared-row match is re-spelled per crate (B Style 2 part) | - | Style | UNILATERAL-B | style | inspection |
| 31 | `row_on_its_walls` re-describes a row as a witness silently (B Style 3) | - | Style | UNILATERAL-B | style | inspection |
| 32 | Four copies of the reader door with its lint exception (B Style 4) | - | Style | UNILATERAL-B | style | inspection |
| 33 | `FILLET3_WEDGE_RECOURSE` reads wrongly for a blade (B Style 7) | - | Style | UNILATERAL-B | style | inspection |
| 34 | `(_, End) => Cusp` carries an uncommented behaviour change (B Style 8) | - | Style | UNILATERAL-B | style | inspection |

## Tally candidates

- **#6 (A)**: a guard test is red at the head and green on the parent, because its reader misses the new stored form.
- **#7 (A)**: four pinned tests are red at the head and green on the parent, one of them a floor against lost comparisons.
- **#9 (A)**: a mutant of `edge_at_rest` that ignores `changes` survives the selected sets.
- **#10 (A)**: a mutant of `describe_edges` without its run-on guard survives the selected sets.
- **#20 (B)**: a file of the same geometry with turned plane frames refuses import, measured at two ε.

MAJORs that fail:

- #1 and #2 fail (a): bilateral.
- #8 fails (b), claim-only, and (d), by inspection.

## Totals

- Findings: 34.
- Bilateral: 5 (2 MAJOR/MAJOR, 1 MINOR/MINOR, 2 Style/Style).
- Unilateral-A: 14 (5 MAJOR, 2 MINOR, 3 NOTE, 4 Style).
- Unilateral-B: 15 (1 MAJOR, 3 MINOR, 4 NOTE, 7 Style).
- Tally candidates: 5 (4 from A, 1 from B).

## Close calls

- #9 and #10 sit inside A's M3 as "two more mutants". They are coded as MAJOR and apart from #2 because they are different guards. If M3 is held to be one defect, both leave the tally.
- #6 and #7 both come from A's M1. They are split because one is a blind reader and the other is moved counts. A says that the counts may only need new numbers.
- #12 and #20 are both import refusals. They are kept apart: #12 is the file as exported at a decided joint, #20 needs turned plane frames.
- #18 and #31 name one function. A's defect is an omittable call, B's is a silent re-description.
- #17 and #34 both touch `loop_joints`. A's is a duplicated predicate, B's an uncommented arm.
- #15 and #22 both concern a run-on read that does not say yes. A's is the behaviour near splines, B's the README sentence.
- #3 is split from #11: B cites only the `Unmarked` doc among A's sites.
