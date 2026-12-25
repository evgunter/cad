# Correspondence of reports A and B, PR 11074 at 3d82b8d6b5

Read: A.md, B.md, protocol rules 5 and 6, and the 10999 coding for form. DEM = DEMONSTRATED, INSP = BY-INSPECTION.
"Unlabelled" = raised in prose with no severity. Style-section items have severity "Style"; the class column says what they are about.

## 1. Findings

| # | Finding | A: label, severity | B: label, severity | Raised by | Class | Evidence |
|---|---|---|---|---|---|---|
| 1 | `(p ⊔ q) − t`: a silent wrong body where tool material lies in both target pieces; `held_once` returns at once unless `∩` | M1, MAJOR | MAJOR-1, MAJOR | BILATERAL (unsure, see 6) | code | A DEM (cause INSP), B DEM |
| 2 | A cut by two solids that only touch refuses `ToolFuseRefused` where the base built it right: `tool_parts` passes on the pair union's refusal | M2, MAJOR | never mentioned | ONLY A | code | A DEM |
| 3 | `BodyMaterial::place` gives a definite `OnBoundary` for a wide Interval point partly inside, nothing left in the record | M3, MAJOR | never mentioned (Style 11 is near) | ONLY A | code | A DEM |
| 4 | `ToolSeatUnread` where the base built right: a record to a third solid does not map after the overlapping pair's union | m2, MINOR | MINOR-1, MINOR | BILATERAL | code | A DEM, B DEM |
| 5 | In a document, many cuts refuse on `Naming(SharedRim NotAdjacent)`, which neither the PR body nor the row mentions | m4, MINOR | MINOR-2, MINOR (also Style 15) | BILATERAL | code | A DEM, B DEM |
| 6 | False `SolidsOverlap`: a piece that only touches `t` counts as holding it; right at base | m1, MINOR | never raised; claim 6 says "No over-refusal found" | ONLY A | code | A DEM |
| 7 | The answer depends on the order of the tool's pieces; the comment "No step decides a carrier pair of its own" is untrue | m3, MINOR; Style 1 | never raised (Style 9 is near) | ONLY A | code | A DEM |
| 8 | The drawn sweep will go red at random on main, as #1 lies in its space | m5, MINOR | never mentioned | ONLY A | test-gap | A INSP |
| 9 | `SolidsOverlap` covers less than its doc says; most such cases refuse `Join`, `JoinDesync` or `Pieces`, one documented as a kernel fault | never raised | MINOR-3, MINOR | ONLY B | contract-API | B DEM |
| 10 | Shared surviving mutants: undecided solid in `held_once` (B F6), target left out of the pair test (F2), undecided reads not stood (F3) | n1, NOTE | "Planted faults", unlabelled; Style 5, Style | BILATERAL | test-gap | A DEM, B DEM |
| 11 | Other surviving mutants: `lost` rows emptied, `On` ignoring an outside refusal, `turned_over` dropped | n1, NOTE | never mentioned | ONLY A | test-gap | A DEM |
| 12 | Hosted CI did not run at this head; the gate is a local run one commit earlier | n2, NOTE | "Gate", unlabelled | BILATERAL | doc or claim | A INSP, B INSP |
| 13 | The drawn sweep accepts any refusal for `∩` and for targets of several pieces | Style 2, Style | Style 3, Style | BILATERAL | test-gap | A INSP, B INSP |
| 14 | A union panics at `holdings.rs:336` (`unreachable!`), same at base | never mentioned | NOTE | ONLY B | code (not this PR's) | B DEM |
| 15 | `t ∪ (p ⊔ q)`, `t` inside both, returns the assembly as it stands; rule unstated | never mentioned | NOTE | ONLY B | contract-API | B DEM |
| 16 | Some lattice poses refuse `ClassificationInvariant`, same at base | never mentioned | NOTE | ONLY B | code (not this PR's) | B DEM |
| 17 | Every new integration row is in the slow set, so a PR's fast set skips them | never mentioned | NOTE | ONLY B | test-gap | B INSP |
| 18 | `a_section_of_overlapping_pieces_is_right_or_refuses` asserts nothing at head | never mentioned | Style 2, Style | ONLY B | test-gap | B DEM |
| 19 | The `near_rows` row named for pruning does not pin it (F4) | never mentioned | Style 4, Style | ONLY B | test-gap | B DEM |
| 20 | Touch-only joins (F9), seat-only refusal (F10) and the separation certificate (F11) unpinned | never mentioned | Style 6, Style; F11 unlabelled | ONLY B | test-gap | B DEM |
| 21 | `lost_after`/`lost_in` and `images`/`lies_in` are near-parallel | Style 3, Style | never mentioned | ONLY A | style | A INSP |
| 22 | `Through` holds over fifteen parallel maps with an unstated invariant | Style 4, Style | never mentioned | ONLY A | style | A INSP |
| 23 | Orphaned comment at `material.rs:556` | Style 5, Style | never mentioned | ONLY A | style | A INSP |
| 24 | `ToolFuseRefusal::Touch` is reached by no cut in a test | Style 6, Style | never mentioned | ONLY A | test-gap | A INSP |
| 25 | `SolidFaces::of_body` survives only as a test fixture | Style 7, Style | stated as a neutral fact in claim 2 | ONLY A (unsure) | style | A INSP |
| 26 | `tool_parts` is a second pair-judging loop, reusing the `HULLS_MEET` site | never mentioned | Style 1, Style | ONLY B | style | B INSP |
| 27 | `JudgedRow` index has no table behind it | never mentioned | Style 7, Style | ONLY B | style | B INSP |
| 28 | `member(k)` finishes a solid again for each pair | never mentioned | Style 8, Style | ONLY B | style | B INSP |
| 29 | In a group joined by a seat and an overlap, a lower record is spent silently | near #7, not the same | Style 9, Style | ONLY B (unsure) | code | B INSP |
| 30 | Lineage and lost-region logic in `material.rs` has no unit row | near #11, not the same | Style 10, Style | ONLY B | test-gap | B INSP |
| 31 | `Answering::Any` stretched: `place` answers `In` or `OnBoundary` by rung | near #3, not the same | Style 11, Style | ONLY B (unsure) | contract-API | B INSP |
| 32 | Stale text at `site.rs:15` | never mentioned | Style 12, Style | ONLY B | doc or claim | B INSP |
| 33 | The `SolidsOverlap` recourse "unite the pieces first" changes the answer | never mentioned | Style 13, Style | ONLY B | contract-API | B INSP |
| 34 | Timing comments in `nextest.toml` are never re-taken | never mentioned | Style 14, Style | ONLY B | style | B INSP |

Doc sides folded in: "cures the wrong answers" (both) into #1; the README's "not decided again" (A) into #2; "no deeper than the band" (A) into #3.

## 2. Counts (34 distinct)

- **Bilateral 6**: MAJOR in both 1 (#1); MINOR in both 2 (#4, #5); Style in both 1 (#13); mixed labels 2 (#10, #12).
- **Only A 11**: MAJOR 2 (#2, #3), MINOR 3 (#6-8), NOTE 1 (#11), Style 5 (#21-25).
- **Only B 17**: MAJOR 0, MINOR 1 (#9), NOTE 4 (#14-17), Style 12 (#18-20, #26-34).

## 3. Severity divergences among the bilateral

- #10: A NOTE, B Style or unlabelled. #12: A NOTE, B unlabelled. No MAJOR/MINOR divergence.
- #1 has one severity but a different weight: A calls it a regression (30 poses, all refused at base), B says it is not one (its pose is wrong at base too). Verdicts: A NOT-MERGEABLE-AS-IS, B APPROVE-WITH-FIXES.

## 4. Tally candidates (rule 6)

- **#2, A's M2**: unilateral, MAJOR, code, measured (base 10.9528 against the closed form 12 − π/3, head refuses; red row). B did not test curved operands, and says every transition but its MINOR-1 was from refused to right.
- **#3, A's M3**: unilateral, MAJOR, code, measured wrong value (`Ok(OnBoundary)`, empty record; red row). A found no Boolean that goes wrong from it; rule 6 does not ask for one.

Near misses:
- #1: bilateral. #4 and #5: bilateral, and MINOR.
- #6, #7 (A) and #9 (B): unilateral and demonstrated, but MINOR. #8 (A): MINOR, and by inspection.
- #14 (B): a demonstrated panic, but NOTE and not this PR's. #18 (B): demonstrated, but Style.

Rule 6(e), fair pair, is for the caller. Both reports read as complete. B reports a disk-full notice that failed one build (rerun) and made it drop the decision-log comparison. Each saw a process name of another lane, and says it read no content.

## 5. Summary

1. 34 findings: 6 bilateral, 11 only A, 17 only B.
2. Both found the silent wrong cut of an overlapping target, both MAJOR, by different scenes.
3. Tally candidates: 2, both A's (#2, #3); none for B.
4. B's unilateral findings are mostly test gaps and style; its one unilateral MINOR is the narrow `SolidsOverlap`.
5. The verdicts differ mainly by A's two unilateral MAJORs and by whether #1 is a regression.

## 6. Least sure

- **#1 as one defect.** Shared: the operation, the symptom (tool wall owed to both pieces), and the missing guard. Different: A's poses have target pieces whose outers cross, where B says `Pieces` saves the cut; B's needs a cavity, and one tool solid. A's cause is only "likely". Split, each half would be unilateral, MAJOR, code and demonstrated: one more candidate for each side.
- **#3 against B's Style 11.** Same function and same `In`/`OnBoundary` ladder, but B questions a declared contract, says it may be sound, and names no wrong answer. B's F3 (#10) is a test gap on the record, not this defect. If either were read as raising it, #3 would be bilateral and no candidate.
- **#7 against #29.** Both concern a pair put in one group by something else, with no verdict of its own. A shows order-dependent refusals, B suspects a silently spent record. No effect on the tally.
