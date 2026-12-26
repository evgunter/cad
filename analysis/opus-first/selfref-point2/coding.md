# Coding: reviews A and B of one PR

D = DEMONSTRATED by execution, I = BY-INSPECTION. "unlabelled" = raised only in a verdict, claim, rubric or usage line, with no severity given.

## Bilateral

| # | Finding | A: label, severity, evidence | B: label, severity, evidence | Coding | Class | Tally |
|---|---|---|---|---|---|---|
| 1 | Split/inline turns one shared point, read twice by one node, into two (merged: no PR test row for it; the body does not state it) | 1, claims 3 and 8, rubric; MAJOR; D (red probe) | 1, claim 3, rubric; MAJOR; D (red probe) | BILATERAL | code | no |
| 2 | Path editor's one-coordinate move of a named point is refused (merged: body and filed row misdescribe it) | 2, §4, rubric; MAJOR; D at the core door, I for the viewer | 2, §4, rubric; MAJOR; D in the viewer | BILATERAL | code | no |
| 3 | No hosted test evidence at the head (draft PR; body's suites predate it) | 3, verdict; MAJOR; I (CI status query) | verdict (7 partly fills the gap); unlabelled; I | BILATERAL | process | no |
| 4 | A coordinate write moves other readers and the edit does not report it | 8, §6; NOTE; D | claim 5(b) "not met", §6; unlabelled; I | BILATERAL | contract-API | no |
| 5 | SetProgram keep path not pinned by the PR's own tests | claim 8, rubric; unlabelled; I | claim 8 (`kept_none`, caught by B's probe); unlabelled; D (mutant) | BILATERAL | test-gap | no |
| 6 | Two addresses for one place (`TargetX` and `Target.x()`), bridged by `end_respelled` | S5; style; I | S1; style; I | BILATERAL | structure | no |
| 7 | Arrival/`twin` rule repeated in node.rs, program.rs and widgets.rs | S4; style; I | S2; style; I | BILATERAL | structure | no |
| 8 | "Line" names (`LineShape`, `LineFault`, `first_line_fault`) now report point faults | S6, rubric; style; I | S4; style; I | BILATERAL | structure | no |

## Unilateral A

| # | Finding | Label, severity | Evidence | Class | Tally |
|---|---|---|---|---|---|
| 9 | `written_operand` writing a named point by its variable is untested (mutant F survives) | 4, MINOR | D (mutant) | test-gap | no |
| 10 | Copy of a free profile reading a named point is refused; caller not told what it needs | 5, MINOR | D | contract-API | no |
| 11 | Wrong-arity point in a file refuses as a parse error, not a typed fault | 6, MINOR | D | contract-API | no |
| 12 | `the_slot_reading` is `None` for a shared or named point's coordinate; wants a doc line | 7, NOTE | D | doc or claim | no |
| 13 | Body claims with no test: source, sensitivity, range and content-key walks; condition (c) | 9, NOTE | I | test-gap | no |
| 14 | "A line is no point, and a point no line" tested in one direction only | rubric, unlabelled | I | test-gap | no |
| 15 | `lower_loops` hands points back by position; two walks must agree on order | S1, style | I | structure | no |
| 16 | Role table spelled in `*_roles!` and again in `try_map_slots` | S2, style | I | structure | no |
| 17 | Viewer `written_program` duplicates core `written_operand` with a different rule | S3, style | I | structure | no |
| 18 | `VarDecl::kind()` and `dim()` are two matches over the same variants | S7, style | I | structure | no |
| 19 | `repetition.rs` special-cases `Node::Profile` point seats (merged: claim 9's later-units note) | S8, style | I | structure | no |
| 20 | Stale role names in test comments; the `"CenterX"` forbidden word can no longer fail | S9, style | I | doc or claim | no |
| 21 | No *Not yet* marker for the unbuilt point forms (merged: §4, silent deviation) | S10, style | I | doc or claim | no |
| 22 | Python polygon door addresses every corner as `Point` (pre-existing); its issue text is stale | S11, style | I | contract-API | no |

## Unilateral B

| # | Finding | Label, severity | Evidence | Class | Tally |
|---|---|---|---|---|---|
| 23 | `SetProgram` accepts a deleted length as a point | 3, MINOR | D (red probe) | code | no |
| 24 | Fresh-table `Point2` refused as "a source", with a recourse that cannot be followed | 4, MINOR | D | contract-API | no |
| 25 | `PointElsewhere` offers a path a recourse it cannot take (merged: S6, `pose2.rs` header omits that paths share with nothing) | 5 and S6, MINOR | D (S6: I) | contract-API | no |
| 26 | Six planted faults survive (`check_definition`, `point_bit_eq`, `deleted_reads`, `arrival`, `resolve`, `node_exprs`) | 6 and claim 8, MINOR | D (mutants) | test-gap | no |
| 27 | `split_pinch_keeps::the_kite_moats…` fails in the full run, passes alone | 7, NOTE | D | test-gap | no |
| 28 | One unnamed number may be both x and y of a point; writing x also moves y, unannounced | 8, NOTE | D | contract-API | no |
| 29 | `ProfileProgram::reads` and `ProfilePayload::reads` removed, not in the body | 9, NOTE | I | doc or claim | no |
| 30 | Python `VarDecl.__repr__` prints a constructor that does not exist | 10, NOTE | I | contract-API | no |
| 31 | Parallel walks of points and numbers (`rows`, `args` and variants) | S3, style | I | structure | no |
| 32 | `SetProgram` comment on checking order no longer matches | S5, style | I | doc or claim | no |
| 33 | One recourse string in two places | S7, style | I | structure | no |
| 34 | `RefCell` threaded through two closures, written twice | S8, style | I | structure | no |

## Counts (34 rows)

- **Bilateral: 8.** MAJOR/MAJOR 2; MAJOR/unlabelled 1; NOTE/unlabelled 1; unlabelled/unlabelled 1; style/style 3.
- **Unilateral A: 14.** MAJOR 0, MINOR 3, NOTE 2, style 8, unlabelled 1.
- **Unilateral B: 12.** MAJOR 0, MINOR 4, NOTE 4, style 4.

**Tally list: empty (0).** Every MAJOR in either report (A 1, 2, 3; B 1, 2) is on a bilateral row.

## Severity divergences on bilateral rows

- Row 3: A MAJOR (process); B states it in the verdict, beside its two blockers, with no severity.
- Row 4: A NOTE ("a judgement for the author"); B gives no severity but codes the claim "not met".
- The verdicts also differ on the same two code MAJORs: A APPROVE-WITH-FIXES, B NOT-MERGEABLE-AS-IS.

## Unsure

- **Row 3:** B's mention is a verdict paragraph. If that did not count, the row would be UNILATERAL-A, and still not tallied (class process).
- **Row 5:** B names only the mutant `kept_none`; I read it as the keep path A calls unpinned. It may instead belong with row 9, making row 9 bilateral. Neither changes the tally.
- **Rows 10 and 25:** both concern `PointElsewhere` guidance, but A's case is a copied free profile and B's is a path. Kept apart.
- **Rows 15, 16 and 31:** one theme (parallel enumerations that must agree) at different sites. A looser reading would merge them as bilateral style.
- **Row 13:** B says it did not run range walks on a shared point, as its own limit and not as a PR gap. Kept unilateral.
- **Row 11:** B lists "three coordinates" among shapes refused typed, which conflicts with A. B raises no defect, so unilateral.
- **Row 26:** one numbered finding, so one row; it is six separate gaps if split, all MINOR. Its `arrival` survivor touches row 7.
- **Row 27:** B reads it as order dependence and does not say that the PR caused it; the class is a guess.
- Usage friction with no defect claimed (e.g. A: radius ids churn on restatement; B: slots vanish when `c` is deleted) is not coded.
