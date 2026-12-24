# Blind coding, PR 10576: report A against report B

Inputs: `protocol.md`, `A.md`, `B.md` only. No code, PR or tracker was read, so nothing here says whether a finding is true, only what each report claims.

"Unranked" means the report states the point without a severity label. "Dem." = demonstrated, "insp." = by inspection.

## Findings table

| # | Finding | A severity | B severity | Side | A evidence | B evidence | Demonstrated or by inspection |
|---|---|---|---|---|---|---|---|
| 1 | Whether a face reads as beside or across the seam depends on its loop's anchor; a face over `[0.5, 1]` anchored on the seam generator still reads a false `Crosses` (`cover.rs` ~258-291) | MAJOR 1 | MAJOR 1 | bilateral | On the PR's `CORNERED` body, 3 of 4 anchors `Embedded`, 1 `Crosses`, 7.4e-10 apart. Unequal weights, period 1.1: same anchor refused (run) | Same 3-of-4 result and stations. Also built with public operators (`mvfs`/`mev`/`mef`), in `u` and `v`. The unequal-weights refusal is by inspection | Dem. by both |
| 2 | A closed wall with winding loops and no generator falls back to the whole domain and reads `Crosses` at (0,0)/(1,0); undisclosed (`clearance.rs` ~6356-6362) | MAJOR 2 | MAJOR 2 | bilateral | Barrel, tier 3 passes, both channels, both starting cuts. Adds: the same arm takes loops with no certified hull (insp.) | Barrel, tier 3 passes, both channels. Adds: the P1 row's wording is untrue here | Dem. by both |
| 3 | A face on an open spline chart can be newly refused, because `loops` holds a control box, not the curve (`cover.rs:259-261`) | MINOR 3 | - | A-only | Lamina with a control at -0.1: refused at head, `Embedded` on the base window. Tier 3 refuses the body. Effect on closed walls not run | None; B says open charts are unchanged (see Contradictions) | Dem. by A |
| 4 | A one-face, whole-turn wall cut off the seam gets no `Embedded` answer; undisclosed | MINOR 4 | MINOR 3 | bilateral | Cut at 0.3: refused at 2,000 pairs, no answer in 15 min at 65,536; base `Crosses` in 3 s | `[0.3, 1.3]`: `Uncertified { Departure }` at its own generator, both periods and channels | Dem. by both |
| 5 | `witness`'s point door (`cell_region.rs` ~254-265) can have a row, contrary to the PR body | MINOR 5 | MINOR 4 | bilateral | On #4's body, `Inside` at u = -0.5 and 1.1; `Undecided` with the change undone | On #4's body, `Inside` at (1.2, 0.4); `Undecided` with the change undone | Dem. by both |
| 6 | editor-core `closest_pair`'s change has no row, and the body undercounts the gaps | MINOR 6 | MINOR 5, second bullet | bilateral | Diff read; no closed-spline-wall fixture found | Same, by search | Insp. by both |
| 7 | All ten topo rows are slow-listed; cheap window-only rows are possible | MINOR 7 | unranked (claim 8) | bilateral | Slow list read | Slow list read; adds that a fast row over anchors would have caught #1 | Insp. by both |
| 8 | Docs still say "stored chart" with no word of the cover | NOTE 8 | NOTE 6, third bullet | bilateral | `clearance.rs:2785`, `:2872`; editor-core `a_uv`/`b_uv` | `cell_region`, `Stations` | Insp. by both |
| 9 | The half-gap makes no allowance for the image's error (`cover.rs:279`) | NOTE 9 | - | A-only | Reasoned; "unsure"; any loss inside the band | None | Insp. |
| 10 | The `lapped` branch of the motion path has no row (`clearance.rs:6487`) | - | MINOR 5, first bullet | B-only | None; A lists windows read through a motion as not checked | With the branch undone, all four across faces tried refuse; the missing row is by search | Dem. by B (mutant); absence of a row by search |
| 11 | `Window::record`'s doc says two windows on one record share one `surface`; now false (`clearance.rs:5836`) | - | NOTE 6, first bullet | B-only | None | Read; no effect today | Insp. |
| 12 | Reader lists out of date: `chart_cover/repeated.rs` header, `laps.rs` on `named` | - | NOTE 6, second bullet | B-only | None | Read | Insp. |
| 13 | `held_past`'s doc, "its partials are enclosed", fails between a rounded knot and its exact place at a C0/C1 knot; harmless | - | NOTE 7 | B-only | None; A found the partials enclosed (see Contradictions) | Reasoned | Insp. |
| 14 | CI on the head has three red jobs (lint, kernel cost bar, demos) | - | NOTE 8 | B-only | None; A lists CI as not checked | Job results read; demos job not traced | Observed CI result; cause partly by inspection |

### Style points with no severity (kept out of the counts)

| Point | Side | A | B |
|---|---|---|---|
| Two `repeated_u` nets with overlapping jobs | bilateral | Q1 | Q1 (its "matters most") |
| `face_in_cover`'s return folds several cases into `None`; name them | bilateral | Ratings, Q5 | Q7 |
| Hold the `Band` on `Side` rather than pass it through four doors | A-only | Q7 | B calls the argument reasonable |
| `windows` is `windows_at` with `None` | B-only | - | Q7 |

## Contradictions

1. **Whole-turn wall cut on the seam (#4).** A: `Embedded` in 1 s. B: refused, `Uncertified { Departure }`, "also cut at 0". A direct conflict unless the fixtures, budget or channel differ; neither report gives enough to tell. It decides whether the defect is limited to cuts off the seam.
2. **Open spline charts (#3).** A: a face on one can now be refused (demonstrated, on a body tier 3 refuses). B: open charts "unchanged by inspection". A's is the run result.
3. **`held_past`'s partials (#13), partial conflict.** A: S to S_vv all stayed enclosed with knots moved by 1e-3 and 1e-5. B: enclosure of the partials fails in a sliver at a C0/C1 knot. Both can hold if A did not sample there.

Differences that are not contradictions: the refusal in #4 is a pair budget or time-out in A and a named `Departure` in B, which may be one refusal described two ways. For crossings near a window's end, A got budget refusals or time limits and B got `Crosses`, on different bodies.

## Ratings

| | A | B |
|---|---|---|
| Verdict | NOT-MERGEABLE-AS-IS | NOT-MERGEABLE-AS-IS |
| Idiom and structure | 3/5 | 3/5 |
| Test quality | 3/5 | 3/5 |
| Honesty of docs and comments | 3/5 | 3/5 |
| MAJOR / MINOR / NOTE, as labelled | 2 / 5 / 2 | 2 / 3 / 3 |
| Executed anything | yes | yes |

## Counts

- Distinct findings: **14**
- Bilateral: **7** (#1, 2, 4, 5, 6, 7, 8)
- A-only: **2** (#3 MINOR, dem.; #9 NOTE, insp.)
- B-only: **5** (#10 MINOR, dem.; #11, 12, 13, 14 NOTE)
- MAJORs, A: **2**, both shared (#1, #2), both dem.
- MAJORs, B: **2**, both shared (#1, #2), both dem.
- Unilateral MAJORs: **0** on either side
- Style points, not counted above: 4 (2 bilateral, 1 A-only, 1 B-only)

## Judgement calls

- The protocol points to `docs/DUAL-REVIEW-PROTOCOL.md` rule 6 for the bilateral/unilateral criteria. That file was outside what I could read, so I used: same underlying defect, whatever the severity or symptom, is bilateral.
- **#4 is bilateral** though the reported refusals differ: same solid, same failure to answer, both undisclosed. Split by symptom, the counts would be 15 distinct, 6 bilateral, 3 A-only, 6 B-only.
- **#7 is bilateral** though B gives it no severity: B states the gap and the remedy. Requiring a label from both would make it A-only (6 bilateral, 3 A-only).
- **#8 is bilateral** as one class of stale wording, though the cited sites differ. By site it would be one A-only and one B-only.
- B's MINOR 5 is split into #6 and #10, and its NOTE 6 into #8, #11 and #12, because each part has its own fix.
- Points that restate #1 or #2 are folded in: single-anchor test rows, the test header, the lap's arbitrariness missing from the doc, the "fixed here" and "each such face" claims, the winding-loop comment, and A's no-hull remark.
- **#9 is A-only.** B mentions a strip under one band's zero at the window, but as existing behaviour, not as a missing allowance.
- **#14 is counted** because B labels it a NOTE, though B thinks part of it is main's.
- A's remark that no row has both channels closed at once is in its "What held" section, not raised as a finding, so it is not counted.
