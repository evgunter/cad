# Blind coding of the two delta reviews of PR 8362 (frozen head `42a1aecdf4`)

Read: `delta-A.md` (report A), `delta-B.md` (report B), and rules 5 and 6 of `docs/DUAL-REVIEW-PROTOCOL.md`. Nothing else: no code, no git history, no other file. No attribution of either report was attempted.

Verdicts (rule 5 ladder; findings are weighed, not labels): A = APPROVE-WITH-FIXES ("There is no MAJOR"), B = NOT-MERGEABLE-AS-IS (two MAJORs).

Conventions:
- One row per underlying defect (rule 6c). An item bundling separate defects is split (B M1 into rows 2 and 3, B m1 into 7 and 8, B m3 by bullet). A style item restating a MINOR or NOTE of the same report is folded into that row.
- Severity is the report's own. A heads its claims walk "NOTE: claims answered", so a residue raised there is recorded as NOTE ("NOTE-walk cN"). B heads its walk "Claims", so its walk items are "unlabelled", as is anything raised only in a mutant list or table.
- BILATERAL = both reports mention the defect at any severity. "Same" = both give it an own item at one severity; "divergent" = both give it an own item, at different severities; "in passing" = one side has only an unlabelled mention or a clause inside another item.
- "Demonstrated" = the report ran something that showed it (red probe, surviving mutant, measured value, red CI row); "inspection" = raised by reading. The report's own label takes precedence.
- Class: code / test-gap / contract-API / doc-or-claim-only / observational.

## 1. Findings table

| # | Finding | In A | In B | Coding | Class | A demo | B demo |
|---|---|---|---|---|---|---|---|
| 1 | The new centre (`Lift::joints`, `runs`, `LiftJoints`, `JointKind`, `JointWhole`, `surface`) has no production reader; `runs` lost its one reader | MINOR-1 (MINOR); also walk c4, c6 | M2 (MAJOR); also claims 4, 6 | BILATERAL (divergent: A MINOR, B MAJOR) | contract-API | inspection | inspection |
| 2 | `.expect` on `surface: Option` in `Lift::joints` (`lift.rs:606-609`): hosted clippy `expect_used` gate red; panics on an empty lift read on a pending chart; "# Panics" doc omits that state | NOTE-walk c2 (panic path, "may be unreachable") + S2 (style, the `expect`); the red gate itself not mentioned | M1 (MAJOR) + m3 bullet 6 | BILATERAL (divergent: B MAJOR, A NOTE/style; the gate-red symptom is in B only) | code | inspection | demonstrated (red hosted lint job) for the gate; inspection for the panic |
| 3 | Hosted job `mesh budget meter + certificate falsifier` red (exit 101), cause not found | not mentioned | parenthetical inside M1 (MAJOR section) | UNILATERAL-B | observational | n/a | demonstrated (red CI row), no cause |
| 4 | `Lift::read`/`decided` clone a `Surface` into a field only tests read | clause in MINOR-1 + S2 (style) | n4 (NOTE) + S8 (style) | BILATERAL (one side in passing: A) | code | inspection | inspection |
| 5 | Measured claim "vertices move by at most 8.9e-16" is false (3.55e-15, 8 ulp; row doc says "4 ulp") | MINOR-2 (MINOR) | not mentioned (claim 11: vertex coordinates "not compared") | UNILATERAL-A | doc-or-claim-only | demonstrated | n/a |
| 6 | Equal-length joints of another lift are accepted by `runs`; the type does not tie joints to their lift | MINOR-3 (MINOR) | claim 3 (unlabelled, "Demonstrated, unreachable") | BILATERAL (one side in passing: B unlabelled) | contract-API | demonstrated | demonstrated |
| 7 | Mutant "`joints` reads the face's stored chart, not the lift's surface" survives | MINOR-4 (MINOR), X2 | m1/c2 (MINOR) | BILATERAL (same) | test-gap | demonstrated | demonstrated |
| 8 | Mutant "structural shortcut widened to every chart with no singular points (E4 undone)" survives | not mentioned (walk c2: "E4 holds by construction") | m1/c4 (MINOR) | UNILATERAL-B | test-gap | n/a | demonstrated |
| 9 | Sweep row's `SKIPPED` arm: keyed on error prose, bare `println!` hidden by nextest, not a loud skip (B adds: refusal undocumented and not reproducible) | MINOR-5 (MINOR) + S4 | m2 (MINOR) | BILATERAL (same) | test-gap | inspection | demonstrated in part (ran 1e-12 and 1e-6; arm never fired) |
| 10 | Two deciders of a joint's point: `corner()`/`joint_point` against `JointWhole::point`; production reads only the old accessors (B adds a dead `map_or` fallback and `joint_point`'s "stated once" doc) | NOTE-walk c2 + S1 (style) | m4 (MINOR) + S3 (style) | BILATERAL (divergent: A NOTE, B MINOR) | contract-API | inspection | inspection |
| 11 | Unit row's "What else moved: nothing measured… against main" is ahead of its evidence | NOTE-walk c10 | m3 bullet 4 (MINOR) | BILATERAL (divergent: A NOTE, B MINOR) | doc-or-claim-only | inspection | inspection |
| 12 | Bare `{ … }` block left in `trim_rectangle` | NOTE-walk c5 + S3 (style) | claim 5 (unlabelled) | BILATERAL (one side in passing: B) | code | inspection | inspection |
| 13 | Stale "run" vocabulary in the comment near `quad_lane.rs:1513` and the docs of `Piece` and `side` | NOTE-walk c5 + S3 (style) | not mentioned (S4 is other lines; possibly adjacent) | UNILATERAL-A | doc-or-claim-only | inspection | n/a |
| 14 | `quad_lane.rs:1445-1448`, `:1486-1491`: a doc clause and comment argue for the fix | not mentioned | S4 (style) + claim 5 | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 15 | SELECT filing line 24 keeps "the plain constant zero, certified at `Interval`" | not mentioned (walk c1 reports the grep clean) | m3 bullet 1 (MINOR) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 16 | `held-runs-doc-…` names `Lift::joint` and `Lift::singular_joints`, which do not exist | not mentioned | m3 bullet 2 (MINOR) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 17 | `two-definitions-…` line 51 says "the one verdict that turned"; later says two | not mentioned (table: "Fixed everywhere") | m3 bullet 3 (MINOR) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 18 | `JointWhole::point` doc false: `joint_defect` reads `joint_point` at every scalar | not mentioned (walk c2: "The `JointWhole` doc says so") | m3 bullet 5 (MINOR) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 19 | Mutant table has eleven rows against the brief's twelve; a1 is wider than its name | not mentioned | m3 bullet 7 (MINOR) | UNILATERAL-B | doc-or-claim-only | n/a | demonstrated (a1 as B defines it leaves the named row green) |
| 20 | `LiftJoints` derives `Clone`; `joints(body, band)` takes any body | not mentioned | n1 (NOTE) | UNILATERAL-B | contract-API | n/a | inspection |
| 21 | PCERT filing names `runs` as what differs at the symbolic scalar; the production difference is elsewhere | not mentioned | n2 (NOTE) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 22 | PR body leaves sweep's two default-ε reds and seven at 1e-12 unnamed | not mentioned | n3 (NOTE) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 23 | SCALAR filing's sentence on the dual is muddled | not mentioned (walk c1: held) | claim 1 (unlabelled) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 24 | "Once" is once per `joints` call; nothing caches the kinds on the lift | not mentioned | claim 2 (unlabelled) | UNILATERAL-B | observational | n/a | inspection |
| 25 | Two run groupings: `trim_rectangle` keeps a private copy of main's, `Lift::runs` means something else, and they disagree on a doubled-back side | not mentioned as a defect (walk c5: "Nothing reads both"; rubric: "main's single grouping") | S2 (style) + claim 5 | UNILATERAL-B | code | n/a | inspection (not labelled) |
| 26 | `topo::pcurves::JointKind` beside the public `profile::JointKind`, each with a `Corner` | not mentioned | S1 (style) | UNILATERAL-B | contract-API | n/a | inspection |
| 27 | `off` in `joint_kind_rows.rs:67` is `pub(crate)` with no outside user | not mentioned | S5 (style) | UNILATERAL-B | code | n/a | inspection |
| 28 | Redundancy among the pole rows of `joint_kind_rows.rs` (A: three fixture spellings, "not a restatement"; B: rows restate others, `off` called twice) | S5 (style, unsure) | S6 (style, likely) | BILATERAL (same; conclusions differ) | code | inspection | inspection |
| 29 | `the_lift_reads_one_held_line.rs` builds the four posed discs three times | not mentioned | S7 (style) | UNILATERAL-B | code | n/a | inspection |
| 30 | `Reverses` doc still names a way not shown | not mentioned (walk c10 reads it as fixed) | S9 (style, unsure) | UNILATERAL-B | doc-or-claim-only | n/a | inspection |
| 31 | `joints` doc paragraph argues for the construction instead of stating the invariant | S6 (style, unsure) | not mentioned | UNILATERAL-A | doc-or-claim-only | inspection | n/a |
| 32 | `LiftJoints` exposes only `as_slice`; `runs` re-checks the length on every call | S7 (style, unsure) | not mentioned | UNILATERAL-A | contract-API | inspection | n/a |

## 2. Counts

- Distinct findings: 32.
- Bilateral: 10. Same 3 (rows 7, 9, 28); divergent 4 (rows 1, 2, 10, 11); in passing 3 (rows 4, 6, 12).
- Unilateral A: 4. MAJOR 0, MINOR 1 (row 5), NOTE 1 (row 13), style 2 (rows 31, 32), unlabelled 0.
- Unilateral B: 18. MAJOR 1 (row 3, a parenthetical inside M1 that B does not argue as a MAJOR), MINOR 6 (rows 8, 15-19), NOTE 3 (rows 20-22), style 6 (rows 14, 25, 26, 27, 29, 30), unlabelled 2 (rows 23, 24).

## 3. Tally under rule 6 (a)-(d)

Tally: none (0). A raises no MAJOR. B raises two, and each corresponds to something A mentions.
- B M1, row 2. Meets (b) code, (c), and (d): "DEMONSTRATED by hosted run 47666530504, job `lint (fmt, clippy, gates)`". Fails (a) on the strict reading. A mentions the same `expect` on the same field (S2: "`expect` turns that into a panic. An invariant held by convention") and the same panic path (walk c2: "`joints()` on a `Lift::read` of an empty loop on a pending chart panics… by inspection only; that state may be unreachable"). A never says the lint gate is red and lists "hosted CI" under not run. I coded one defect (the `expect`), so BILATERAL. See section 4.
- B M2, row 1. Fails (a): A MINOR-1 is the same finding ("No production reader of the new centre"). Fails (d): B labels it "BY-INSPECTION, grep". Meets (b) contract-API and (c).
- Row 3 (the second red hosted job). Meets (a) only if a parenthetical inside M1 counts as raised as MAJOR; meets (c) and (d) (red CI row). Fails (b): "I did not find its cause", so it is not placed as a code, test or contract defect of this unit.

## 4. Near misses

Unilateral, failing exactly one of (a)-(d):
- Row 8 (B m1/c4, the E4 mutant survives): unilateral, test-gap, deduplicated, demonstrated. Fails (a) only, because B raised it as MINOR.
- Row 3: fails (b) only, with the caveat in section 3.

Bilateral, severity diverging by a whole level or more:
- Row 2: B MAJOR against A NOTE-walk plus style, two levels. This is the one that turns on a coding choice. If the adjudicator rules that "the lint gate is red" is a defect separate from "the `expect` can panic", the gate half is UNILATERAL-B, MAJOR, class code, demonstrated by a red CI row, and it enters the tally as 1.
- Row 1: B MAJOR against A MINOR, one level. Same facts and same grep on both sides; A calls it "a decision about scope, not a correctness defect", B reports it "at the weight claim 6 gives it".
- Rows 10 and 11: B MINOR against A NOTE, one level each.
- Row 6: A MINOR against B unlabelled; both probed it and both call it unreachable today.

## 5. Rule 6(e)

Neither report shows signs of an interrupted or truncated review. Both run through every section to a closing executed-against-read list and a wall-clock line (A 15:28 to 15:56 UTC, B 15:27 to 15:56 UTC), and both answer all twelve claims. Each declares scope limits, which are not truncation: A did not run hosted CI, a main build or a volume-certificate log, and read `joint_kind_rows.rs` rows 270-413 and helpers but not rows 100-270; B did not run a main build or compare vertex coordinates, and left one red hosted job uncaused. I read only rules 5 and 6, so I make no finding on the item-4 half of rule 6(e).
