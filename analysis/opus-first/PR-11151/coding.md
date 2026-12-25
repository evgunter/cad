# Coding of reviews A and B, PR 11151

D = DEMONSTRATED by a run, I = BY-INSPECTION, "unl." = raised in prose with no severity label, STYLE = raised only in the style section.

## 1. Findings

| # | Finding | A | B | Coding | Class | A / B evidence |
|---|---|---|---|---|---|---|
| 1 | Two bands on two solids reaching one third piece: second overlap dropped (neighbours keyed by other solid only) | M2 MAJOR; Q2 | M1 MAJOR; Q5★, Q7 | BILATERAL, same | code | D / D |
| 2 | False certain overlap when the same request takes the other piece's corner out of the fill | M3 MAJOR | M2 MAJOR | BILATERAL, same | code | D / D |
| 3 | Existing slow-set `sweep` rows green at base, red at head (A nine, B eight of the same nine); not disclosed, no hosted job ran | M1 MAJOR | M4 MAJOR; Q4★ | BILATERAL, same | test gap | D / D |
| 4 | A piece resting flush in the fill's reach still refuses (`ContactCarry Stale`; B also `Unread`, `TouchInterference`), undisclosed | m1 MINOR | M3 MAJOR | BILATERAL, differs | code | D / D |
| 5 | Band-against-band branch has no test | m3 MINOR (part) | NOTE | BILATERAL, differs | test gap | D (planted fault) / I |
| 6 | Many true overlaps said only "undecided" (B adds: docs understate it) | unl. (Scope; claim 3; M1 last bullet) | m2 MINOR; Q5 README | BILATERAL, differs (A unl.) | code | D / D |
| 7 | Clear turned/slanted pieces said "undecided" | unl. (Scope) | NOTE | BILATERAL, differs (A unl.) | code | D / D |
| 8 | Viewer and Python arms have no test | m4 MINOR (part) | m6 MINOR (part) | BILATERAL, same | test gap | I / I |
| 9 | Docs of the finding (`.pyi` `faces`/`a`/`b`, "two copies"/"two arrivals") do not describe an added overlap, where `a == b` | m4 MINOR (part); Q1 | m6 MINOR (part); Q4 `at_rest.rs:1517`, `checks.rs:361` | BILATERAL, same | doc or claim | I / I |
| 10 | "Every door states the material it added" is overstated: Draft (A: and Boolean) does not; Draft refuses `Interfere` | NOTE; claim 6 | m5 MINOR | BILATERAL, differs | doc or claim | I plus one probe / D |
| 11 | Many repeated "undecided" lines near curved faces, more than the reference gives | NOTE | unl. ("What using it showed") | BILATERAL, differs (B unl.) | code | D / D |
| 12 | Pins given up and held nowhere: concave `WhollyInside`; four oracle rows weakened to `judge_beside` | m2 MINOR | - | UNILATERAL A | test gap | I |
| 13 | Other planted faults survive: dropped `OnBoundary`/`Err`, blended-face `In` said certain, `of_member` no-op, family overlaps emptied; two more caught only by sweep rows | m3 MINOR (rest) | - | UNILATERAL A | test gap | D |
| 14 | The new finding's text is pinned by no test | m4 MINOR (part) | - | UNILATERAL A | test gap | I |
| 15 | `checks.rs:440` `never_refuses` doc omits `Added` | m4 MINOR (part) | - | UNILATERAL A | doc or claim | I |
| 16 | The blend's undecided line names no pieces or faces, hard to act on | NOTE; Scope | - | UNILATERAL A | contract or API | D |
| 17 | Contact records differ from the reference in convex cases | NOTE | - | UNILATERAL A | code | D |
| 18 | `holding_whole` reads only the first link's mid-crease point; a corner-patch overlap names the first link's face | NOTE | - | UNILATERAL A | code | I |
| 19 | Second implementation: `beside`, and `corner_in_added` | STYLE (matters most) | - (claim 11 "held") | UNILATERAL A | style | I |
| 20 | `Reached` is incomplete until callers call `holding_whole` | STYLE (matters most) | - | UNILATERAL A | style | I |
| 21 | `REACH_UNREAD` is a prose constant matched by prefix | STYLE | - | UNILATERAL A | style | I |
| 22 | `FaceBoxes::of` built twice for one band | STYLE | - | UNILATERAL A | style | I |
| 23 | Test asserts only the presence of undecided lines, not which or how many | STYLE | - | UNILATERAL A | style | I |
| 24 | A band on another piece can still refuse a blend (`exacts`); behind it a `Naming(Emission)` refusal | - | m1 MINOR | UNILATERAL B | code | D |
| 25 | A convex fillet through an overlap adds undecided lines, against "the only finding"; the author's round row asserts less than its chamfer row | - (claim 4 "held") | m3 MINOR; Q3★ | UNILATERAL B | code | D |
| 26 | A recorded touch is also said undecided | - | m4 MINOR | UNILATERAL B | code | D |
| 27 | Python has no field that tells an added overlap from a bounded one | - | m6 MINOR (part) | UNILATERAL B | contract or API | I |
| 28 | The certain finding's advice omits "a smaller blend" | - | NOTE | UNILATERAL B | contract or API | D |
| 29 | "Adds material" spelled two ways in `read_cells` | - | NOTE; Q1 | UNILATERAL B | code | I |
| 30 | `finish_made` doc now false for the blend | - | STYLE | UNILATERAL B | doc or claim | I |
| 31 | "Every band against every face of the body" now inexact (three places) | - | STYLE | UNILATERAL B | doc or claim | I |
| 32 | `holding_whole` comment's premise is not established for skipped support faces | - | STYLE | UNILATERAL B | doc or claim | I |
| 33 | Boxing `Taken::Held` is unrelated to the change | - | STYLE | UNILATERAL B | style | I |

Merged:
- Row 1: both reports' style findings on the per-solid key, and B's on the "once" doc.
- Row 3: the ninth row (`two_rods_in_one_bore…`, A only), the pins B says fall with the rows, and B's stale test headers.
- Row 6: A's remark that the crescent and two-rods readings went from certain to undecided.
- Rows 4, 6, 24: B's README-table finding, which is their doc side.
- Row 25: B's Q3★. Row 29: B's NOTE and Q1.

Split: A m3 into 5 and 13; A m4 into 8, 9, 14, 15; B m6 into 8, 9, 27.

Not counted, since the report states no defect of the PR: A's `STATUS.md` note (expected); B's "reds that are not this PR's" and "reds not attributed"; both reports' mention that the finding cannot be quieted (by design, filed).

## 2. Tally candidates

None. The MAJORs are rows 1-4, and all four are bilateral.

## 3. Counts

- Distinct: 33.
- Bilateral: 11 (rows 1-11).
- Unilateral A: 12 = 0 MAJOR, 4 MINOR, 3 NOTE, 5 STYLE.
- Unilateral B: 10 = 0 MAJOR, 4 MINOR, 2 NOTE, 4 STYLE.
- Bilateral with a different severity: 6. Three have a label on both sides (4: A MINOR / B MAJOR; 5: A MINOR / B NOTE; 10: A NOTE / B MINOR); three have one side unlabelled (6, 7, 11).

## 4. Unsure

- **Row 4, the one that matters most.** B's M3 is wider than A's m1. A reports only `Stale` on a support, and cites an open row for touches on cap and end faces. If B's other symptoms are separate defects, `TouchInterference` (a block holding the fill, or taller) and perhaps `Unread` (butted on the end cap) become unilateral B, MAJOR, code, D: tally +1 or +2 for B.
- **Row 3, ninth red row.** Counted apart, it is unilateral A, MAJOR, test gap, D: tally +1 for A. Coded as the same defect with a different extent.
- **Row 6, certain became undecided (crescent, two rods).** A says it inside its MAJOR M1. Counted apart, it could be unilateral A, MAJOR, code, D: tally +1 for A. B lists the crescent as "builds, 1 undecided" but calls the new behaviour right.
- **Rows 11 and 25.** A's repeated lines and B's convex-fillet lines may be one cause. Merging gives 32 distinct; no tally change.
- **Row 11 as bilateral.** B's mention is one prose remark. Otherwise unilateral A NOTE; no tally change.
- **Row 9.** A and B name partly different docs. Splitting adds unilateral STYLE or MINOR rows only; no tally change.
- **Rows 23 and 25.** Both concern weak undecided assertions, possibly in the same test file; kept apart. No tally change.
