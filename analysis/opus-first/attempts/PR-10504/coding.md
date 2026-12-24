# Coding of reports A and B, PR 10504

"exec" = demonstrated by execution as the report says; "insp" = by inspection.

## 1. Bilateral

| # | A | B | Finding | Class | Severity A / B | Demonstrated A / B |
|---|---|---|---|---|---|---|
| 1 | F1 | MINOR 1, style Q3 (scalar row) | `WithinBand::is_zero` and `rests_on_its_sign` differ from `decide` at the symbolic scalar, though their docs promise the same; the PR's own row cannot see it | contract-API | MINOR / MINOR | exec (red row) / exec (red row) |
| 2 | F3, S1 | MINOR 2, style Q1 (`decide_past` doc) | "No evidence about K" is false for `decide_past`: a length just short of K·ε leaves the K statistics unseen; no k-lint row for the door | doc | MINOR / MINOR | exec (measured) / exec (k-lint) |
| 3 | F4 | MINOR 3 | The change at `represents` is pinned by no row | test-gap | MINOR / MINOR | exec (two surviving mutants) / exec (one surviving mutant) |
| 4 | F5 | MINOR 4, style Q4 | Five test comments name mutants that can no longer be written (`Reach::escalated`, `.or(Ok(Magnitude::Zero))`) | doc | NOTE / MINOR | insp / insp |
| 5 | F7 | Verdict paragraph (unnumbered) | Hosted gate is green but its jobs are skipped on this head | none fits (process) | NOTE / NOTE | insp / insp |
| 6 | "Shape of the door", S5 | "The shape", style Q2/Q7 | `rests_on_its_sign` can be forgotten, held only by doc or convention, and reads like a query while it writes the record | contract-API | NOTE / NOTE | insp / insp |
| 7 | S2 | style Q1 (`Within`) | One wedge has two spellings: `Mark::Wedge` and `Mark::SetAside(MarkKind::Wedge, …)` | code | style / style | insp / insp |
| 8 | S4 | style Q7 (`Gap::mark`) | `unreachable!` arm for `OnCarrier` that a different shape would not need | code | style / style | insp / insp |
| 9 | S7 | style Q5 | "Reach" is overloaded (`Asked::Reach` / `a_reach` against the ray's `Reach`), while the door is called "past" | code | style / style | insp / insp |

## 2. Unilateral

### A only

| # | A | B | Finding | Class | Severity A / B | Demonstrated A / B |
|---|---|---|---|---|---|---|
| A1 | F2, S3 | - | A decision is taken on the reporting margin (`MarginDiag::placement`, "for composing error text only"), against a quoted ruling; the gate cannot see it | code | MINOR / - | insp / - |
| A2 | F6 | - | The count of 43 in the filed curved-edge row does not reproduce (61 of 153 measured) | doc | NOTE / - | exec / - |
| A3 | F8 | - | Three slow-set `topo` rows are red at the head in untouched files, one with no main-red row found; not run on the merge base | code | NOTE / - | exec / - |
| A4 | S6 | - | `Placed` and `WithinBand` collide with existing names | code | style / - | insp / - |
| A5 | S8 | - | A test's `rule` function restates the implementation's comparison; no negative margin is covered | test-gap | style / - | insp / - |
| A6 | S9 | - | `fold`'s doc narrates its branch order, to be kept in step by hand | doc | style / - | insp / - |
| A7 | S10 | - | `edge_gap::shown` reads 2 ε to 20 ε as unplaced; filed, but not under a title that a search would find | doc | style / - | insp / - |
| A8 | S11 | - | Two `reader_door` markers name an older row, not the one this PR files | doc | style / - | insp / - |

### B only

| # | A | B | Finding | Class | Severity A / B | Demonstrated A / B |
|---|---|---|---|---|---|---|
| B1 | - | MINOR 5 | The PR body overstates the third measurement ("it is none"); the row says it is a partial lower bound | doc | - / MINOR | - / insp |
| B2 | - | NOTE 1 | A wedge whose gap lies across ε is refused as one to split, though no member answers (same on main) | code | - / NOTE | - / insp |
| B3 | - | NOTE 2 | `fold` asks the start before the spread, so it can add an `Advance` escalation | code | - / NOTE | - / insp |
| B4 | - | NOTE 3 | The filed curved-edge row is `open` but may need to be `parked` with a blocker | doc | - / NOTE | - / insp |
| B5 | - | NOTE 4 | `decide_past`'s nonnegative precondition holds only mathematically for `fold`'s `hi − lo` (safe) | contract-API | - / NOTE | - / insp |
| B6 | - | Departures, 4th bullet | The rider's rim-over-a-leaf comparison was replaced by a direct `fold` row, and the PR body does not say so | doc | - / NOTE | - / insp |
| B7 | - | "The shape" | The name `decide_past` sits near `geom_brep::decide_past_a_zero` | code | - / NOTE | - / insp |
| B8 | - | style Q1 (panic text) | `decide_past`'s panic text is a second copy of `decide_magnitude_reported`'s | code | - / style | - / insp |
| B9 | - | style Q2 (`record_escalation`) | Hand-kept list of who mints, extended by hand again | doc | - / style | - / insp |
| B10 | - | style Q8 (module doc) | Doors are listed by hand in the module doc, the gate script and the dimension audit | doc | - / style | - / insp |
| B11 | - | style Q6 | Nothing re-takes the 96 / 356 / 0 counts, and the table compares unlike totals | doc | - / style | - / insp |
| B12 | - | style Q8 (`ray_crossings`) | `near` folds past and undecided together silently | code | - / style | - / insp |

## 3. Counts

- Bilateral: 9
- Unilateral to A: 8 (MAJOR 0, MINOR 1, NOTE 2, style 5)
- Unilateral to B: 12 (MAJOR 0, MINOR 1, NOTE 6, style 5)

## 4. Tally candidates

None. Neither report raises a MAJOR.

## 5. Judgement calls and contradictions

Judgement calls:
- #1 is classed contract-API (the docs promise what the code does not do); "code" is defensible.
- #2 is classed doc. Both also describe a real change in what k-lint sees, and both note the missing k-lint row; these are kept inside #2.
- A1 is kept apart from #1. A calls #1 a consequence of it, but it is a separate numbered finding, on a rule about the margin's use. B names the stored margin as part of #1's cause and does not raise the rule. Folding A1 into #1 would leave A with no unilateral MINOR.
- #6 joins remarks made both in "shape" and in Style, so its severity is NOTE. B adds that the handle is `Copy` and can log twice.
- #7: B also says `Within` spells zero-or-sliver twice; A does not. Kept as part of #7.
- #5 matches none of the four classes.
- B1 and B11 are kept apart: one is what the PR body says, the other is that the counts are not re-taken. A mentions that the row calls them partial, but not as a defect.
- B9 and B10 are kept apart (different lists). Merging them would make B's style count 4.
- B6 and B7 are unnumbered remarks outside Style, so NOTE.
- B's praise of the editor-core fixture is not a finding. Neither are remarks on the reviewers' own runs.

Contradictions:
- **Departures.** A: all are stated in the PR body, apart from the K-signal effect. B: the replaced rim comparison is not in the PR body (B6).

Tensions, not strict contradictions:
- **Power of the box probes.** A says its boxed rays have little power (a straddling gap read as met makes none go wrong). B says its probe can fail (a length across K·ε read as within parts 2,573 members). The mutants and the comparisons differ.
- **Record against the merge base.** A reports identical answers and refusal texts, but `SolidPointRead::Edge` leaving the record (382 to 0). B reports byte-identical readings and mentions no change in the record.
- **Asking twice.** A: a ray cannot ask twice (`FnOnce`). B: the method can be called twice. A speaks of the call site, B of the type.
- **Filed curved-edge row.** A accepts it apart from its count; B questions its `open` status.
- **Severity.** The stale mutant notes are NOTE in A and MINOR in B. Test quality is 4 in A and 3 in B.
