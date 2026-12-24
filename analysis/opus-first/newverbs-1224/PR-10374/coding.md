# Blind coding of reviews A and B, unit 58cbc227c8

Coded from the two reports and rules 5 and 6 only. No claim's code was checked, so "demonstrated" means that a report says it ran it.
"claim n" means raised in the report's line on that claim, with no severity label.

## 1. Findings

| # | Finding | A | B | Coding | Class | Demonstrated |
|---|---|---|---|---|---|---|
| 1 | The turns' gap is decided along the axis, so steep screws are served with walls inside ε; the self-crossing row states the same false step; a plain rectangle in the same poses is refused for an internal reason (B's m1, inside A's MAJOR 1) | MAJOR | MAJOR (M1), MINOR (m1) | BILATERAL | code | yes, both |
| 2 | The tests stay green under many mutants (certificate's terms, the turns' question, the mirrored climb, the guard; the `side_reader` fix is held by speed only) | MAJOR | MINOR (m9, claims 7 and 9, two style items) | BILATERAL | test-gap | yes, both |
| 3 | Refusals and comments call a screw's wall an offset (shell, copy-out, `ApproxLaneUnsupported`) | MINOR | MINOR (m2, style) | BILATERAL | contract/API | yes, both, for shell; the rest by inspection |
| 4 | The 2^14-span limit and the start at the axis' origin are not stated where a caller meets them | MINOR | MINOR (m8) | BILATERAL | contract/API | no |
| 5 | The 512-climb limit is refused as `TooManySpans`, an untrue reason | MINOR | MINOR (m5, style) | BILATERAL | contract/API | yes, B only |
| 6 | The general-route guard is silent for many readers, against its promise | MINOR | claim 4 (BROKEN), style | BILATERAL | code | B only, for some stages; the lists of readers by inspection |
| 7 | `certify_screw` does not charge the frame's skew | NOTE | NOTE (n1) | BILATERAL | code | no |
| 8 | STEP import of a screw is slow (7 to 35 s at about one turn) | NOTE | MINOR (m3, m7) | BILATERAL | code | yes, both |
| 9 | The PR body does not say that the mesh also grows with the turns | claim 10 | MINOR (m7) | BILATERAL | doc/claim | yes, both |
| 10 | The head does not merge into main, and its hosted gate has not run | NOTE | preamble, a condition on the verdict | BILATERAL | doc/claim (process) | yes, red CI row |
| 11 | Doc lines not wrapped | style | style | BILATERAL | doc/claim | no |
| 12 | A re-imported screw has no screw walls and a wider volume certificate | NOTE | - | UNILATERAL | contract/API | yes |
| 13 | The census cannot settle a shallow spring's gap just past the band | NOTE | - | UNILATERAL | code | yes |
| 14 | Two types called `ScrewRead` | style | - | UNILATERAL | code | no |
| 15 | Three separate eight-part constants, relation unstated | style | - | UNILATERAL | code | no |
| 16 | `spline_trim/loops.rs:90` reports the general route unconditionally | style | - | UNILATERAL | code | no |
| 17 | `NotFinite` answers a section whose height could not be read | style | - | UNILATERAL | contract/API | no |
| 18 | Missing blank line in `geom/src/surfaces/screw.rs` | style | - | UNILATERAL | doc/claim | no |
| 19 | STEP import refuses the kernel's own file at 2 turns and more | - | MINOR (m3) | UNILATERAL | code | yes |
| 20 | A section many climbs tall is slow (quadratic `slack`/`skew`), unreported | - | MINOR (m4, style) | UNILATERAL | code | yes |
| 21 | `ScrewFitError::recourse` gives one remedy for causes that it does not fit | - | MINOR (m6, style) | UNILATERAL | contract/API | yes |
| 22 | `point_in_solid` is slow and then refuses on a 40-turn spring | - | MINOR (m7) | UNILATERAL | code | yes |
| 23 | The census is exhausted on long rods and springs | - | MINOR (m7) | UNILATERAL | code | yes |
| 24 | An `Across` slot is served with walls 3.2 ε apart, and mass is refused | - | NOTE (n2) | UNILATERAL | code | yes |
| 25 | A V groove whose crests touch cannot be written `Beside` | - | NOTE (n3) | UNILATERAL | contract/API | yes |
| 26 | A split plane 14 µm clear is refused as "may meet" | - | NOTE (n4) | UNILATERAL | code | yes |
| 27 | One copy may decide what up to 512 copies do | - | NOTE (n5, style) | UNILATERAL | code | no |
| 28 | `reach`'s doc names an `end` that does not exist | - | style | UNILATERAL | doc/claim | no |
| 29 | `turn_strays`' doc explains a parameter that it lacks | - | style | UNILATERAL | doc/claim | no |
| 30 | Parallel certificate lanes for offset and screw in `validate.rs`/`props.rs` | - | style | UNILATERAL | code | no |
| 31 | The guard's list is process-wide and can blame the wrong test | - | style | UNILATERAL | code | no |

Totals: 31 distinct; 11 BILATERAL, 20 UNILATERAL (7 from A, 13 from B).

Judgement calls:
- **Row 1** holds B's m1: the pose reaches the chord only because the same question passed it. Coded apart, it would be bilateral too.
- **Row 2** is one finding. The reports' lists of survivors overlap (Taylor remainder, skew, slacks and pads, one copy, an outline against itself, the mirrored climb) and differ in part: only A lists the section's stray over the first span, the net's height and the unasked window, knots and weights; only B lists the 512 limit, `joined`/`beside` and arcs left out of the height. The defect, a suite that does not hold the certificate or the turns' question, is the same.
- **Rows 8, 12 and 19** are three things about one feature. On row 19 A says "re-import works" and names an import of one turn only, so A did not raise the refusal; at about one turn the reports agree.
- **Row 24** is kept from row 1. B relates the two, but `Across` rests on its own validation and not on `turns_apart`, and the walls there are past ε. Merged, it would be bilateral.
- **Row 27**: A lists the mutant "copies always one" as a gap in the tests (row 2) and does not suggest that one copy is enough.

## 2. Bilateral headline and divergences

Both reviews return APPROVE-WITH-FIXES and lead with the same demonstrated MAJOR: the gap between turns is measured along the axis, so a steep screw is handed back with walls inside ε of each other, and the next unit's row repeats the false step.

Severity divergences:
- Row 2: A MAJOR, B MINOR. The only divergence at the MAJOR line. B scores the tests 3 and A scores them 2.
- Row 8: A NOTE, B MINOR.
- Row 6: A MINOR; B unlabelled, but it calls the claim BROKEN.
- Row 9: A in a claim's line, B MINOR.
- Row 10: A NOTE; B unlabelled, but a condition on its verdict.

## 3. Unilateral findings

| | MAJOR | MINOR | NOTE | style | total |
|---|---|---|---|---|---|
| A only (12-18) | 0 | 0 | 2 | 5 | 7 |
| B only (19-31) | 0 | 5 | 4 | 4 | 13 |

Demonstrated: A's 2 NOTEs; B's 5 MINORs and 3 of its 4 NOTEs.

## 4. Tally candidates, rule 6 (a) to (e)

**None, either way.** Both MAJORs fail (a), since both are bilateral:
- Row 1 was raised as MAJOR by both.
- Row 2 was raised as MAJOR by A and as MINOR by B: bilateral with a divergence. It meets (b) and (d).

(c) is applied in the table. (e): neither report tells of an interruption or a truncation (A 16:00 to 16:49, B 16:00 to 17:06 UTC). Whether the pair meets item 4 cannot be told from the reports and is left to the caller.
