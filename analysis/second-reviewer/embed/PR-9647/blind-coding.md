# Blind coding of reviews A and B, PR 9647 at head 44f4ac769d (rule 6)

Sources read: `rules-5-6.md`, `A.md`, `B.md` only. Both verdicts: NOT-MERGEABLE-AS-IS.

Columns: **Side** = BILATERAL / UNI-A / UNI-B. **Sev** = as each report labels it. **Demo** = exec (demonstrated by execution) or insp (inspection only).

## Findings

| # | Finding | Side | A sev | B sev | Divergence | Class | A demo | B demo |
|---|---------|------|-------|-------|------------|-------|--------|--------|
| 1 | Closed form read through its join: `lapped` moves a lap by the chart's span, `params` by `Pieces::width` (1 + 1/32 turns); body's "as before" is false | BILATERAL | MAJOR (M1) | MAJOR (M1) | none | code (+ claim) | exec: probe green on base, red on head; 161 runs turn back | exec: red probe, 480 of 512 members off; 684 differing `advance` in slow rows |
| 2 | `Ends::of` sign (`k + n·wind`) pinned by no row | BILATERAL | MINOR (m1, part) | MINOR (m1) | none | test-gap | exec: mutant survives | exec: mutant survives; own probe red on it |
| 3 | Deck shift pinned by one unit assertion: `lapped` ignoring n red on row (a) only; rows cover one case | BILATERAL | MINOR (m1, part) | MINOR (m2) | none | test-gap | exec: mutant | exec: mutant |
| 4 | `params` rounded to nearest: mutant survives every row | BILATERAL | MINOR (m1, part) | NOTE | MINOR vs NOTE | test-gap | exec: mutant survives | exec: mutant survives |
| 5 | `params` is not a strict outward enclosure (float width treated as exact) | BILATERAL | MINOR (m2); claim 3 "falsified as stated" | NOTE "harmless"; claim 3 "held, not new" | MINOR vs NOTE | code / doc | exec: measured one-ulp gap | insp |
| 6 | Sliver still reachable downstream of `narrowed` (`Graph.t` rate undecided, [−16, 48]) | UNI-A | MINOR (m3) | not raised | n/a | code | exec: measured rate | n/a |
| 7 | Root cause left in geom-brep (`net2_rate_box` wide over a one-ulp stretch) | BILATERAL | style (`unsure`) | NOTE | style vs NOTE | code (layering) | insp | insp |
| 8 | `reaches_end` as `laps ≤ 0` survives; equivalent where called | BILATERAL | NOTE (n3) | NOTE | none | test-gap (declared not a gap) | exec: mutant | exec: mutant |
| 9 | No committed body reads the NURBS / deck-row lap; no body-level true-crossing companion (claim 5 "could not tell" on both sides) | BILATERAL | MINOR (m5) | MINOR (m4) | none | test-gap | exec: lap-read log | exec: recorder |
| 10 | Stuck-pair row stale against its own PR; classifies on a premise marked not measured | BILATERAL | MINOR (m4) | MINOR (m5) | none | doc-or-claim | insp | insp (table re-run) |
| 11 | Only hand-made `General` nets go through `lapped` in the rows; `Projected` and `Fitted` unread | UNI-B | not raised | MINOR (m3) | n/a | test-gap | n/a | insp (own probe passes) |
| 12 | Ring row says "unbounded by construction"; measured box is [−10.9, 19.9] | UNI-A | NOTE (n1) | not raised (B only says it did not re-measure the number) | n/a | doc-or-claim | exec: measured | n/a |
| 13 | Rows cite `≈` line numbers from two different trees | UNI-A | NOTE (n2) | not raised | n/a | doc-or-claim | insp | n/a |
| 14 | Body's 63 (A: and the row's 35) not reproduced | BILATERAL | claim note (8) | claim note (8) | none | doc-or-claim | exec | exec |
| 15 | Graph gap in deep pairs is not this change's; why `graphs_of` declines is untraced | BILATERAL | claim note (8) | claim note (8) | none | observation | exec | exec |
| 16 | `on_lap` / `rate_lap` duplicate `raw` / `derivative` | BILATERAL | style | style | none | code (structure) | insp | insp |
| 17 | Free `advance` beside `Pieces::advance`; docs still cite the free one (A adds two `on`s) | BILATERAL | style | style | none | code / doc | insp | insp |
| 18 | `reaches_end` doc keeps "offset" vocabulary (A adds an untrue `through_of` aside) | BILATERAL | style | style | none | doc-or-claim | insp | insp |
| 19 | `lapped`'s doc carries no argument | BILATERAL | style | style | none | doc-or-claim | insp | insp |
| 20 | `closed_row` duplicates an existing test builder | BILATERAL | style | style | none | test code | insp | insp |
| 21 | Row (c2) is weak: doc claims more than it tests (A); restates the sign loop, red under no mutant (B) | BILATERAL | style | style | none | test-gap / doc | insp (green under (d)) | exec: green under all six mutants |
| 22 | `ChartCurve::over` naming, a fifth `fn over` | UNI-A | style | not raised | n/a | code (naming) | insp | n/a |
| 23 | Two new `#[allow(clippy::cast_precision_loss)]` with no reason | UNI-A | style | not raised | n/a | code (lint) | insp | n/a |
| 24 | Ring row holds three dated sections that partly supersede each other | UNI-A | style | not raised | n/a | doc-or-claim | insp | n/a |
| 25 | `Run`'s doc says no reading re-enters a lap by rounding; `params` still does | UNI-B | not raised | style | n/a | doc-or-claim | n/a | insp |
| 26 | `SPAN` is a measured constant with nothing re-taking it | UNI-B | not raised | style | n/a | test code | n/a | insp |
| 27 | Row (a)'s premise reads `params(&on).lo()`, a value no production reader reads | UNI-B | not raised | style | n/a | test code | n/a | insp |
| 28 | Five slow rows fail at head and under base emulation alike; `review_cleave_nurbs_lane` ×2 not on the author's list, not checked on a clean base | UNI-B | not raised | unlabelled (execution log) | n/a | observation | n/a | exec |
| 29 | Same two tilted-cap rows fail at head and base (pre-existing) | BILATERAL | claim note (7) | claim note (7) | none | observation | exec | exec |

Grouping notes:
- A's m1 bundles four mutants; it is split across 2, 3, 4 and 8 by the line each mutant touches.
- A's style items "two spellings of a lap's width", "row (a) pins the shape" and "rows cover one case" fold into 1, 3 and 3 (with 2). B's style items "two spellings", "closed-form branch rewritten without need" and "class: other two-width laps" fold into 1.
- Findings 4 and 5 are kept apart: 4 is the missing pin on the rounding, 5 is the enclosure itself.

## Tally under rule 6

**A 0, B 0.**

- (a) The only MAJOR in either report is finding 1, and it is BILATERAL at MAJOR on both sides, so it does not enter. No unilateral finding is labelled MAJOR.
- (e) Fair pair: nothing in either report shows an interruption or truncation. Both run through every section to an "Executed" log with a wall clock (A about 84 min, B about 1 h 40 min). Both declare scope limits (Q8 not done, hosted CI not read, slow sets not run whole); those are stated limits, not truncation. "Item 4" of the rules is not in the file I was given, so I could not check the pair against it.

Close calls (none changes the tally, since none involves a MAJOR):
- **6 vs 7.** A ties m3 to the geom-brep root ("m3 is a second caller"), and B's NOTE says "any other reader that hands it a sliver still gets it". Merged, they are one BILATERAL finding at MINOR vs NOTE, and A-only MINORs drop to 0. I kept them apart because B names no such reader and its claim 3 says no rounded join-side end is ever read.
- **Reach of finding 1.** A found no body reading the path and no reach at a door; B found 8,026 such reads in committed slow rows but no changed verdict, and says it would be MINOR on verdicts alone. Same defect, same label; recorded as no severity divergence.
- **21.** A and B fault (c2) for different things. Split, it becomes one A-only style and one B-only style.
- **12.** B quotes the ring row's number without re-measuring and never faults the "unbounded" wording; coded UNI-A.

## Summary counts

- Total distinct findings: **29**.
- BILATERAL: **18**. Same severity: 15. Diverging: 3.
  - Same-severity breakdown: MAJOR 1 (1); MINOR 4 (2, 3, 9, 10); NOTE 1 (8); style 6 (16–21); claim notes 3 (14, 15, 29).
  - Divergences: 4 (A MINOR, B NOTE); 5 (A MINOR, B NOTE; A by execution, B by inspection; opposite readings of claim 3); 7 (A style, B NOTE).
- UNI-A: **6**: MINOR 1 (6), NOTE 2 (12, 13), style 3 (22, 23, 24).
- UNI-B: **5**: MINOR 1 (11), style 3 (25, 26, 27), unlabelled observation 1 (28).
