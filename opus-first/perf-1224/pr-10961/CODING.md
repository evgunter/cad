# Correspondence coding: review A against review B

Sources: `instrument.md`, `A.md`, `B.md`. No code was read, so every fact below is as the reviews state it.

## Conventions

- **Match by defect.** Two findings are BILATERAL when they name the same underlying defect, whatever the severity, section or wording. A partial overlap is coded BILATERAL and the part that only one review has is named.
- **One row per defect.** A finding that a review repeats (in its claims, ratings or style section) is folded into its first row. A finding that bundles separate defects is split (B's MINOR 6, MINOR 7, NOTE 8, NOTE 10).
- **Severity** is the section that the finding is in. "claims" and "remark" mark those raised only there.
- **D** = shown by a run (probe, mutant, red row, measured wrong value). **I** = by inspection, or no run stated. **-** = not raised.
- An untested path is `test-gap`; the wrong behaviour on that path is its own `code` row.
- Not coded as findings: a claim reported as held, a limit of the reviewer's own run, a mutant that some row did catch, and ratings that add no new fact.

## Table

| # | finding | A's severity | B's severity | correspondence | class | A exec | B exec |
|---|---|---|---|---|---|---|---|
| 1 | Past a union, a selection of a divided edge resolves by the line to one of its two stretches, once a blend has renamed the other (A M1, B MAJOR 2). A also shows intersect and chamfer | MAJOR | MAJOR | BILATERAL | code | D | D |
| 2 | `Copy` and `PastStrut` share content-key tag 65; the injectivity row is red, and the body says nothing else is red (A M3, B MAJOR 1) | MAJOR | MAJOR | BILATERAL | code | D | D |
| 3 | A cut of a picked piece of a nested part marks names with the inner instance's id; a re-point to another copy resolves silently (A M2) | MAJOR | - | UNILATERAL A | code | D | - |
| 4 | A split half's record forgets a stretch that the plane divides, so the name resolves to one of two (B MAJOR 3) | - | MAJOR | UNILATERAL B | code | - | D |
| 5 | README N4 says the line cannot stand in for the record, then uses it past a gather (A in M1 and ratings, B in MAJOR 2 and style Q4) | MAJOR (part of M1) | MAJOR (part) / style | BILATERAL | doc | I | I |
| 6 | The suite counts the shape of row 1 as expected (`hidden`, `:498`) (A in M1 and ratings) | MAJOR (part of M1) | - | UNILATERAL A | test-gap | I | - |
| 7 | No row guards the record of a shortened edge where it is carried (A m1, ten places; B MINOR 6, the split half only). A alone: the other nine places | MINOR | MINOR | BILATERAL (partial) | test-gap | D | I |
| 8 | No row reads a shortened edge past a gatherer (A m2, by turning the fallback off; B MINOR 6) | MINOR | MINOR | BILATERAL | test-gap | D | I |
| 9 | The `ReadIn::within` arm has no row that goes red, against the body's "each has a row that was red" (A m3) | MINOR | - | UNILATERAL A | test-gap | D | - |
| 10 | Inline of a name citing a marked name, and of a part whose product is a copy, have no row that sees the mark (A m4) | MINOR | - | UNILATERAL A | test-gap | D | - |
| 11 | "An assembly takes the new version" has no row (A m5). The run showed the behaviour holds; the gap is by reading | MINOR | - | UNILATERAL A | test-gap | I | - |
| 12 | Further surviving mutants: joined edge or edge set, shell seam, kept edge of a join, a tie's candidate rows, `brings_up`, `passed_on`, the diagnosis path, bare record on a wrapped piece (A, "Mutants" and claim 6) | claims | - | UNILATERAL A | test-gap | D | - |
| 13 | The offers leave out a blended stretch (B MINOR 4) | - | MINOR | UNILATERAL B | code | - | D |
| 14 | The four order rows hold little and one asserts nothing; "both orders build" is false for 5 of 12 pairs (B MINOR 5, NOTE 10, style Q3/Q5) | - | MINOR | UNILATERAL B | test-gap | - | D |
| 15 | Mutant survives: a first cut by a list that marks nothing of a placed part (B MINOR 7a) | - | MINOR | UNILATERAL B | test-gap | - | D |
| 16 | Mutant survives: the record without its `Entry::Unique` filter, a tied name's edge taken as what is left (B MINOR 7b). A's "tie's candidate rows" in row 12 is a missing entry, not a wrong extra one; a near match | - | MINOR | UNILATERAL B | test-gap | - | D |
| 17 | The split that both made refuses with `Unnamed`, not the stated `Duplicate` (A) | NOTE | - | UNILATERAL A | claim | D | - |
| 18 | Red `m10` rows that are not in the body's list; base not run (A) | NOTE | - | UNILATERAL A | claim | D | - |
| 19 | The work item is closed with its "costs in proportion" condition unmet (A, B NOTE 10) | NOTE | NOTE | BILATERAL | process | I | I |
| 20 | The body's example of the tour names is stale (A) | NOTE | - | UNILATERAL A | doc | I | - |
| 21 | 17 of the suite's 22 rows are outside the default set, so an ordinary gate runs five (A) | NOTE | - | UNILATERAL A | process | I | - |
| 22 | A saved-before name's refusal gives a false cause, "definition differs" (A, B NOTE 8). B alone: the wording two wrappers deep | NOTE | NOTE | BILATERAL | code | D | D |
| 23 | That refusal does not offer the unwrapped name (B NOTE 8) | - | NOTE | UNILATERAL B | code | - | D |
| 24 | With no prior evaluation, a fillet on a divided edge blames the unchanged plate (B NOTE 9). Not compared with main | - | NOTE | UNILATERAL B | code | - | D |
| 25 | CI ran nothing on this head, a draft (A in its verdict, B NOTE 10) | remark | NOTE | BILATERAL | process | I | I |
| 26 | Ratified N1/N4/N5 text is rewritten on a chat answer; such a change waits for Ev (B NOTE 10) | - | NOTE | UNILATERAL B | process | - | I |
| 27 | The doc of `passed_on` omits cut, blend and shell (A style 1) | style | - | UNILATERAL A | doc | I | - |
| 28 | Stale comments at `wire.rs:4959`, `:4883` and `emit_union.rs:11` on what a cut's `from` enters under (A style 2) | style | - | UNILATERAL A | doc | I | - |
| 29 | Several walks down one path that must agree (A style 3, two walks; B style Q1/Q4, five walks) | style | style | BILATERAL (partial) | code | I | I |
| 30 | "Is this a continued edge" is written out in many places (A style 4, B style Q1/Q4) | style | style | BILATERAL | code | I | I |
| 31 | `emit_blend.rs` and `emit_shell.rs` hold the same tail (A style 5) | style | - | UNILATERAL A | code | I | - |
| 32 | Every table builder must carry the side fields by hand, and no type stops a drop (A style 6, B style Q7/Q1) | style | style | BILATERAL | code | I | I |
| 33 | `renamed_table` carries `left` and drops `bare` (B, in style Q7/Q1); its probe did not reach it | - | style | UNILATERAL B | code | - | I |
| 34 | `denotes` answers from three sources and its caller cannot tell which (A style 7) | style | - | UNILATERAL A | contract-API | I | - |
| 35 | Comments that tell the change's story (A style 8) | style | - | UNILATERAL A | doc | I | - |
| 36 | The callgrind figures have no committed row, harness or ceiling (A style 9, B style Q6) | style | style | BILATERAL | process | I | I |
| 37 | `role.rs:2900-2975` and `nest.rs:3-7` state premises that bare heads made stale (B style Q1/Q4). Same kind as rows 27 and 28, other sites | - | style | UNILATERAL B | doc | - | I |

## Counts

37 rows: **12 BILATERAL, 15 UNILATERAL A, 10 UNILATERAL B**.

| | MAJOR | part of a MAJOR | MINOR | NOTE | claims only | style |
|---|---|---|---|---|---|---|
| UNILATERAL A (15) | 1 (row 3) | 1 (row 6) | 3 | 4 | 1 | 5 |
| UNILATERAL B (10) | 1 (row 4) | 0 | 4 | 3 | 0 | 2 |

Each review has three MAJORs: two are shared and one is its own.

## Severity divergences

No bilateral defect is a MAJOR in one review and lower in the other. Two small ones:
- Row 5: inside a MAJOR in both, and B also lists it as a style item.
- Row 25: a remark in A's verdict, a NOTE in B.

## Facts on which the two disagree

1. **The mark (claim 4).** A: false for a pick of a nested part. B: held. B's listed probes include no picked piece of a nested part, so B did not test A's case.
2. **The record past a split (claim 3).** A: false only past a gatherer; "the code is right" and right through a split (T7). B: false in a split half when the plane divides a stretch. A states no test where the plane divides one of two stretches.
3. **The twelve order pairs.** A calls them good. B: 5 of 12 do not build in both orders, and one row asserts nothing.
4. **Whether the suite touches row 1's shape.** A: a row counts it as expected (`:498`). B: the suite has no `Union`. A's own m2 says that no row reads a shortened edge past a gatherer, so the two may be compatible.
5. **Disclosure of the unmet condition (row 19).** B: disclosed. A: the body states the remainder but not that this was the bar.
6. **Diagnosis (claim 6).** A: held as far as run. B: held but for rows 13 and 24. A difference of coverage.

## Tally (rule 6)

**Rows 3 and 4 meet (a) to (d). Criterion (e) is open for the pair, and it decides both.**

- **Row 3 (A M2).** Unilateral, MAJOR; code; its own cause (`wire.rs:4707`); demonstrated by a re-point that resolves on the wrong copy, and refuses on the base.
- **Row 4 (B MAJOR 3).** Unilateral, MAJOR; code; demonstrated by a probe where the name resolves to one of two stretches. On (c): it has the symptom of row 1 but another cause. Row 1 is a gatherer that publishes no record, with the line as fallback; row 4 is a record that is kept and incomplete (`keep_left_of_kept`). B says that its reach is narrower and that it found no single edit leaving a selection there; rule 6 has no reach test.
- **Criterion (e).** B writes that "the session was stopped with the rest queued" (rest of the fast set, viewer, pncad, Python, clippy) and that its 99-hole run was killed. Its report is complete in form. Whether that stop is an interruption under (e) cannot be settled from the text. Item 4, which (e) also cites, is not in the instrument given here. If the pair fails (e), the tally is missing data, not zero.

Nearly:

| row | fails |
|---|---|
| 1, 2 | (a): bilateral, MAJOR in both |
| 5 | (a) bilateral; (b) doc |
| 6 | (c) part of row 1; (d) by inspection |
| 9, 10, 12, 14, 15, 16 | (a): unilateral, demonstrated test-gaps, not MAJOR |
| 13, 23, 24 | (a): unilateral, demonstrated code findings, not MAJOR |
| 33 | (a) not MAJOR; (d) by inspection |
