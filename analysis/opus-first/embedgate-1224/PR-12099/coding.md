# Blind coding, PR 12099, reviews A and B

Basis. protocol.md gives the measures (severity, unilateral findings, demonstrated or not) but refers the detailed
bilateral/unilateral criteria to a dual-review protocol that was not in the read set; the dispatch's matching rule was used
(same defect, same place). protocol.md does not make style answers findings, so Q1 to Q8 are not coded; where one bears on
a row it is noted. Numbered findings that bundle several defects are split, each part keeping its parent's severity.
"Dem." = rests on a run the review reports.

## Findings table

| Id | Finding | A | B | Class | Dem. A / B |
|---|---|---|---|---|---|
| F1 | A split by a plane holding the leaning seam's ruling built rightly on main and now refuses (`NotAlternating`; A also `NoRulingInside`) | MAJOR (1) | MAJOR (1) | both | yes / yes |
| F2 | Booleans of a leaning-seam cone with a coaxial copy at another height, right on main, now refuse `NormalAtConeApex` | — | MAJOR (2) | B only | — / yes |
| F3 | In that pair `cupR` and `subR` record the leaning seam `Out` of the cone it lies on, via a point built from the slope (`vtxfac.rs:698`) | — | MINOR (3) | B only | — / yes |
| F4 | `fan.rs:188` still reads a direction's half from its slope | MINOR (2) | MINOR (4) | both | no / no |
| F5 | `fan.rs:155-156` and `:647` read a spline bound's side of a nappe at `apex + slope × reach` | MINOR (2) | — | A only | no / — |
| F6 | The closed row's claim that a bound's direction says its azimuth "and nothing more" is false | MINOR (2) | MINOR (3) | both | no / yes |
| F7 | The closed row's line 84, that the error is "no more than the spline strays", is false | MINOR (2) | MINOR (7) | both | no / yes |
| F8 | The `three-kinds-of-edge…` row still says the apex case is "Wrong, on main" | MINOR (3) | MINOR (7) | both | no / no |
| F9 | The "Left" item has no schedule: the row it points at is untouched and its "Done when" omits the case | MINOR (3) | — | A only | no / — |
| F10 | `ruling_at`'s doc hints at the remaining error but links no row | — | MINOR (7) | B only | — / no |
| F11 | The near-axis refusal's wording and variant docs (`ApexUndecided`, `VertexNearConeAxis`) describe another cause | MINOR (4) | MINOR (6) | both | no / no |
| F12 | The census now answers `NoSectorArm` where it said `NoTangentPlane` | MINOR (4) | MINOR (6) | both | no / no |
| F13 | `sectors.rs:869` drops the diag when it gives `VertexNearConeAxis` | MINOR (4) | — | A only | no / — |
| F14 | `Unsupported` reaches the split's user as "the split cannot cut such a face yet" | MINOR (4) | — | A only | no / — |
| F15 | `offset_nappe.rs:23-29` overclaims that every apex reader asks it, and its "four more places" list is incomplete (B notes the stale list under style Q4/Q5 only) | MINOR (5) | — | A only | no / — |
| F16 | `ruling_from` can go back to the slope with no body row going red | NOTE (11) | MINOR (5) | both | yes / yes |
| F17 | `ruling_at` can go back to the slope with no row going red | — | MINOR (5) | B only | — / yes |
| F18 | `normal_along` and `turn` are pinned only by a unit row | NOTE (11) | — | A only | yes / — |
| F19 | The `fan_meeting` axes and `apex_extrema_inside` are pinned by nothing | NOTE (11) | — | A only | yes / — |
| F20 | Swapping the two refusals turns only one direct row red | NOTE (11) | MINOR (5) | both | yes / yes |
| F21 | A split row sensitive to the half exists and is not in the suite (each review gives different normals) | NOTE (11) | MINOR (5) | both | yes / yes |
| F22 | `ruling_at` on a slope exactly along the axis gives NaN or an unbounded interval, and is refused | NOTE (7) | NOTE (8) | both | yes / yes |
| F23 | One rounding off the axis, `f64` gives an arbitrary azimuth that is decided as definite | — | NOTE (8) | B only | — / yes |

Confirmations: A numbers these as NOTEs, B mostly lists them unrated under "Claims that held". Kept out of the finding counts.

| Id | Confirmation | A | B | Class |
|---|---|---|---|---|
| C1 | `sweep` is right | NOTE (6) | held, unrated | both |
| C2 | Straight/line seams answer alike on both builds | NOTE (8) | held, unrated | both |
| C3 | Some operations go from a `Join` refusal to `ResultInvalid`, as the PR's table says | NOTE (9) | held, unrated | both |
| C4 | Very low cones (1.5 to 40 ε) give the same outcomes on both builds | NOTE (10) | — (1.5 to 5 ε not checked; 20 ε agrees) | A only |
| C5 | The fast fan row goes red against the old reading, which the PR did not run | NOTE (11) | in MINOR 5 | both |

## Contradictions

Direct:
1. **`ruling_from` put back on the slope.** A: red in "only the unit row `sector_face.rs:1530`". B: rows that go red, "none".

Conflicting conclusions, from different bodies or cases:
2. **Wrong records.** A: "No wrong volume, face count or record turned up", "the wrong record is mended on both halves". B: "A wrong record survives, of the kind this PR closes" (coaxial cone pair).
3. **Booleans that built on main.** A: "Built on main, now refuses: 0" (on its own bodies). B: 5 of 12 coaxial-copy operations now refuse.
4. **Whether a split can see the half.** A: "the PR is right that it cannot see the half"; its killing normal builds on main. B: normals that refuse on main and build at the head, so the comment that no such reading is known is wrong.
5. **Single-reader reversion and F1.** A: "`turn` alone restores one" of nine failing splits. B: "with any single one, it does not" build (its one case).
6. **Cause of F1.** A (untraced, offered as a reading): `ruling_at` snaps the slope so the section ruling reads a zero turn. B: `insert.rs:427-428` takes the raw slope as the germ and `ruling_pairs` picks the opposite ruling.
7. **Slope along the axis.** A: "refused, never compared". B: refused when exact, but one rounding off it is "decided as definite".

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 3 | 3 |
| Honesty of docs and comments | 3 | 3 |
| Verdict | NOT-MERGEABLE-AS-IS | NOT-MERGEABLE-AS-IS |

## Counts

Distinct findings F1 to F23:

| Class | Total | By severity |
|---|---|---|
| both | 11 | 1 MAJOR in both; 6 MINOR in both; 3 NOTE in A and MINOR in B; 1 NOTE in both |
| A only | 7 | 0 MAJOR, 5 MINOR, 2 NOTE |
| B only | 5 | 1 MAJOR, 3 MINOR, 1 NOTE |

Demonstrated by a run: A 7 of its 18 rows; B 11 of its 16 rows. Demonstrated MAJORs: A 1 of 1, B 2 of 2.
Unilateral and demonstrated: A 2 (both NOTE); B 4 (1 MAJOR, 2 MINOR, 1 NOTE).

Confirmations C1 to C5, apart: 4 both, 1 A only.

As the reviews number them: A 11 findings (1 MAJOR, 4 MINOR, 6 NOTE), 7 resting on runs (1, 6 to 11); B 8 findings
(2 MAJOR, 5 MINOR, 1 NOTE), 6 resting on runs (1, 2, 3, 5, 7, 8; it labels all of these but 7 "demonstrated").
