# Coding of reports A and B, PR 12084 at 9262d48e00d

Blind coding from `A.md` and `B.md`, with the source read at that commit. No builds run.
"S*n*" is the n-th Style bullet of a report, "N*n*" its n-th NOTE. "Shown" = demonstrated by execution, "read" = by inspection.

## Bilateral (6 distinct defects)

| # | Defect | A: place, severity | B: place, severity | Class | Evidence |
|---|---|---|---|---|---|
| 1 | The whole-edge (span) arm sums both faces' bends where stations use the relative bend, so sound creases lose their class (`Open`, `Folded` or none) and the body does not say so | M1, MAJOR | N2, NOTE (same cause, `crease_arm_over`); N3, NOTE (crescents `Crease` to `Folded`); MINOR 1, MINOR (ball and rod lenses left unmarked) | code | A shown; B shown (walk-level asks, lens class) |
| 2 | Refusals for thin width or thickness are worded as an angle, or as "no reading of the whole edge" | m1, MINOR | MINOR 2, MINOR (adds the cusp that comes out as `MaterialSide`) | contract-API | both shown (B's cusp part read) |
| 3 | A coin or round slab exactly 10 eps thick refuses in extrude | m3, MINOR | MINOR 2 third bullet, and Deviations "as described"; no severity of its own | code | both shown |
| 4 | Moved test pins got weaker: the sliver-corner row went from all findings, exactly two, to `any` | m4, MINOR; S7, Style | N8, NOTE | test-gap | both read |
| 5 | `Part::Stands` takes two independent greatest heights, so two faces wide in different places read as thick (disclosed *Not yet*) | N1, NOTE | Claim 2, no severity | code | both read |
| 6 | The bend bound is written three times, and `parts` restates the parting for its quote | S1 and S3, Style | S1, Style | style | both read |

## Unilateral, A only (12)

| # | Defect | Place, severity | Class | Evidence |
|---|---|---|---|---|
| 7 | README text changes what a ratified rule admits (second legality alternative), so it waits for Ev; body omits it | M2, MAJOR | doc (process) / claim | read |
| 8 | `TurnUnread::Undecided` worded for `Open` only, now also returned for `Folded(None)` | m2, MINOR | contract-API | read |
| 9 | `Folded`'s doc does not fit what gets the class (coin rim, rod sliver) | m5, MINOR | doc | class shown, doc read |
| 10 | Injectivity shortcuts match `Crease(_)` only, so `Folded` falls out of them | N2, NOTE | code | read |
| 11 | Beside a spline face the crease arm is not bounded between stations | N3, NOTE | code | read, unsure |
| 12 | Thin triangle refuses at 12 eps, and three Booleans say "classification invariant violated"; same on base | N4, NOTE | code (pre-existing) | shown |
| 13 | A cylinder's bend across an edge is derived in three places | S2, Style | style | read |
| 14 | `EdgeClass` restates `Parts` variant for variant | S4, Style | style | read |
| 15 | `stand()` returns `[T; 2]` with meaning by position | S5, Style | style | read |
| 16 | `(run, band)` and `(reach, band)` as anonymous tuples | S6, Style | style | read |
| 17 | The lever's own test covers no bend | S8, Style | style (test) | read |
| 18 | Reading counts moved with only arithmetic as the reason | S9, Style | style (test) | read |

## Unilateral, B only (13)

| # | Defect | Place, severity | Class | Evidence |
|---|---|---|---|---|
| 19 | `wound_run` reads no run for a face bounded by one closed spline loop with a narrow waist: ball and rod Booleans that main builds are refused, up to 1 mm of breakout | MAJOR 1, MAJOR | code | shown on base and head; cause read |
| 20 | Sheets passing, backward arcs and thick cusps have weak or no guards | MINOR 3, MINOR | test-gap | shown (surviving mutants) |
| 21 | Text still states the old reading (check 4, `SliverDihedral`, `dihedral.rs`, `WedgeCheck`) | MINOR 4, MINOR | doc | read |
| 22 | `a_question_answered_in_halves_is_recorded_once` deleted, its contract unpinned | MINOR 5, MINOR | test-gap | read |
| 23 | `EdgeReach::wound_run` gives up on any face with a second loop | N1, NOTE | code | read (no body shown to move) |
| 24 | `end_is_thick` holds the edge's curvature constant, overstating thickness beside a spline wall | N4, NOTE | code | read |
| 25 | `sharpest_bend_along` is titled "from above" but is no bound at an apex, and its doc withdraws the claim later | N5, NOTE; S6, Style | doc | read |
| 26 | `ReadRun::stand`'s doc allows negatives that never occur | N6, NOTE | doc | read |
| 27 | Public `wound_run` panics on empty `arcs` | N7, NOTE | contract-API | read |
| 28 | `parts_over` tries a wide ordered grid | S2, Style | style | read |
| 29 | Three walkers and two near-twin helpers repeat one shape | S3, Style | style | read |
| 30 | `EdgeAtRest::Open` and `keep_open` hold folded edges too | S4, Style | style | read |
| 31 | `ReadRun` has one production source | S5, Style | style | read |

## The MAJORs against the four tally conditions

| MAJOR | Unilateral | Raised as MAJOR | Class code / test-gap / contract-API | Demonstrated | Tally |
|---|---|---|---|---|---|
| A M1 (row 1) | **No**: B's N2 names the same cause, N3 the same crescents | Yes | Yes (code) | Yes (base/head probes; cause read) | **No** |
| A M2 (row 7) | Yes | Yes | **No** (doc / process) | **No** (inspection) | **No** |
| B MAJOR 1 (row 19) | Yes: A never raises it, and calls the run and claims 3 and 4 "held" | Yes | Yes (code) | Yes (refused on head, built on main; cause read) | **YES** |

**Tally: A 0, B 1.**

The source agrees with B's stated cause for row 19: off a centred oval, `wound_run` subtracts half of each piece's length bound from its distance to the line, and drops a run that is not positive. This is a reading, not a rerun.

## Totals, as each author labelled them

| | MAJOR | MINOR | NOTE | Style | All |
|---|---|---|---|---|---|
| A | 2 | 5 | 4 | 9 | 20 |
| B | 1 | 5 | 8 | 6 | 20 |

After dedup: 31 distinct defects, **6 bilateral**, 25 unilateral.

| Unilateral | MAJOR | MINOR | NOTE | Style | All |
|---|---|---|---|---|---|
| A only | 1 | 2 | 3 | 6 | 12 |
| B only | 1 | 3 | 5 | 4 | 13 |

Row 25 is counted once, at NOTE. Labelled items folded into bilateral rows: A 8 (M1, m1, m3, m4, N1, S1, S3, S7), B 6 (MINOR 1, MINOR 2, N2, N3, N8, S1).

## Close calls (none changes the tally)

- **Row 1, B MINOR 1.** B gives no cause, and the outcome is "no class", not `Open` or `Folded`. I folded it in because the symptom is the same (an undisclosed lost `Crease`) and the summed bend applies to a sphere and a cylinder, which have no relative-bend form. That cause is my inference. Split out, it is one more B-only MINOR; row 1 stays bilateral through N2 and N3.
- **Row 3.** B mentions the refusal only for its wording and calls it disclosed. A says the body names the wrong cause. Read strictly it is an A-only MINOR.
- **Row 4.** Only the sliver-corner pin is common. A's other weakened pins (`bool5r2_wedge_reach`, `TangentNotIntrinsic`, the `g = 0` row) are A's alone. Row 22 is the same theme on a different test, so it stays B-only.
- **Row 5.** B states it in a claim verdict, not as a finding. Read strictly it is an A-only NOTE.
- **Row 19.** A does discuss `wound_run` (claim 3), including the non-centred branch, but only to say it is sound from below. It does not mention that it can read nothing for a wide face, so this is not a mention of the defect.
- **Row 23.** A states that multi-loop faces return `None`, as a precondition for soundness and not as a shortfall. B calls it the same family as row 19; the code path is a different one, so it is its own row.
- **Row 13** overlaps row 6, but B speaks of the whole bound and not of the cylinder term.
