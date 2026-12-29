# Coding of reports A and B (head 89ed7a2ae88)

## 1. Findings

Evidence: D = demonstrated by a run, I = by inspection.

| # | Finding | A | B | Coding | Class | Evidence |
|---|---|---|---|---|---|---|
| 1 | `one_run` (`spline_known.rs:555`, used at `:256`) takes two runs with the same end points as one, so on a wall that closes in its chart a distinct shared row is dropped as already held. Outcome is a refusal, not a wrong body; it contradicts "takes them all". | NOTE 5 (+ STYLE Q7) | MINOR 1 (+ STYLE Q5) | BILATERAL, severity differs | code | A: I; B: D (unit probe) |
| 2 | No row in the PR's tests pins that the gathered shared rows, corners and stands reach the section read: the seven sweep rows stay green with the gathering, the door's answer or the landings disabled, and the topo rows stay green with `Held::read` handing in nothing. | MINOR 1 (+ STYLE Q3) | NOTE 5 | BILATERAL, severity differs | test gap | A: D (mutants); B: D (mutant) |
| 3 | Cost per operation is far above the body's "up to 11.4 s"; release times are unmeasured and the promised P1 row was not found. | MINOR 3 (+ STYLE Q6) | MINOR 2 | BILATERAL, same severity | doc or claim (and cost) | A: D; B: D |
| 4 | The body's refusal table is incomplete: typed refusals met in practice (a result used again with its own tool, near-equal cylinders, a loft and its copy, closed loops in a wall) are not listed. | MINOR 4 | NOTE 3 | BILATERAL, severity differs | doc or claim | A: D; B: D |
| 5 | `spline_known::shared` for the unheld arm (`ops.rs:3320-3327`) is a second route to what the table's gathering finds. | STYLE Q1 | STYLE Q1 | BILATERAL, same severity | style | A: I; B: I |
| 6 | Three sweep rows stand down at two of the three ε for cost (`asked_here`), leaving their poses unpinned there; A adds that the vacuity helper's doc rules this use out. | STYLE Q3 | unl. (question 10; called acceptable for cost) | BILATERAL, severity differs (STYLE / unl.) | test gap | A: D that the poses build at the other ε, I for the helper's rule; B: I |
| 7 | No row pins the guard's read of `uncertified` (`ops.rs:3288`): only the accessor is tested, so deleting the read would leave every row green. | MINOR 2 (+ STYLE Q2) | - | UNILATERAL A | test gap | A: D for the accessor, I for the guard line |
| 8 | "The order of asking decides nothing" overstates: which image is kept for a row, and which refusal is kept, are first-found. | NOTE 6 (+ STYLE Q5) | - | UNILATERAL A | doc or claim | A: I |
| 9 | `hold_landings`' early-read check looks unreached in production, is held only by call order, and fires for every spline pair when any landing exists. | NOTE 7 (+ STYLE Q2) | - | UNILATERAL A | code | A: I |
| 10 | `sweep_traces_with_pad`, a testing door, builds the table and never calls `hold_landings`. | NOTE 8 (+ STYLE Q8) | - | UNILATERAL A | code | A: I |
| 11 | The body's row "a pair turned off the axes: the search runs out of cells" holds for some poses only; two such poses build. | NOTE 9 | - | UNILATERAL A | doc or claim | A: D |
| 12 | Poses named in the body's table (two barrels, unlike degree, the report's poses 1/4/5/6) are not defined in the PR, so those rows cannot be checked. | unl. (Deviations, Ratings) | - | UNILATERAL A | doc or claim | A: I |
| 13 | The door's `one_carrier` list and the guard's coincident list are the same set, and nothing in the types says so. | STYLE Q1 | - | UNILATERAL A | style | A: I |
| 14 | `SplineSettled` is still threaded to guard arms that no longer read it, with prose that speaks as if the guard finds the rows. | STYLE Q4 (+ Ratings) | - | UNILATERAL A | style | A: I |
| 15 | The body discloses "walls that share a whole bottom side and cross above: not traced" with no tracker row found. | STYLE Q6 | - | UNILATERAL A | doc or claim | A: I |
| 16 | `Shared.faces` and `uncertified` are two collections over one key, one of them a list that can hold a pair twice. | STYLE Q7 | - | UNILATERAL A | style | A: I |
| 17 | `mod.rs` is past 14 000 lines and gained another door-side call. | STYLE Q8 | - | UNILATERAL A | style | A: I |
| 18 | The corners sort in `spline_pair.rs:258` is pinned by no topo row: removing it stays green. | - | NOTE 4 (+ STYLE Q3) | UNILATERAL B | test gap | B: D (surviving mutant; geom-brep rows not finished) |
| 19 | The header of `two_crossing_lofts_build.rs` says every shared volume is a closed form or a 1-D integral; two rows sum a 300 × 300 grid. | - | NOTE 6 (+ STYLE Q4) | UNILATERAL B | doc or claim | B: I |
| 20 | The PR body is behind the head: its "still running" list leaves checks open that need an answer before merge. | - | NOTE 7 | UNILATERAL B | doc or claim | B: I |
| 21 | The door now records decisions for pairs the guard would have parted, so an interval box may split more often; not measured. | - | unl. (question 6) | UNILATERAL B | code | B: I |
| 22 | The prose on `hold_splines` and `hold_landings` is longer than the code and repeats across two files. | - | STYLE Q2 | UNILATERAL B | style | B: I |
| 23 | `add_shared` nests three closures mutating `found`, `known` and `refused`, with index-aligned lists; hard to follow. | - | STYLE Q7 | UNILATERAL B | style | B: I |
| 24 | The doc of `every_op_builds` has a mis-wrapped line. | - | STYLE Q2 | UNILATERAL B | style | B: I |

**Merged**
- A NOTE 5, A STYLE Q7 (`one_run`), B MINOR 1, B STYLE Q5: one function, one cause (row 1).
- A MINOR 1, A STYLE Q3 (seven rows), B NOTE 5: different mutants, one gap (row 2).
- A MINOR 3, A STYLE Q6 (time, P1 row), B MINOR 2, B's "3 to 4 times base's time-to-refusal" (row 3).
- A MINOR 4 and B NOTE 3: the individual refusals are instances of one incomplete table (row 4).
- Within A: STYLE Q2 "never a row left out" into 7; STYLE Q5 into 8; STYLE Q2 `hold_landings` into 9; the `hold_landings` half of STYLE Q8 into 10.
- Within B: STYLE Q3 into 18; STYLE Q4 into 19.

**Split**
- A STYLE Q8: file size (17) from the testing door (10).
- A STYLE Q3: the gathering (2) from the stand-downs (6).
- A STYLE Q6: time (3) from the untraced pose (15).
- A's structure rating: second path (5) from `SplineSettled` (14).

**Not counted**
- Limits of coverage: both "Not covered" / "Not run" sections, A's "not exercised end to end" on carrier-less rows, B's timed-out `pair_limbs` mutant.
- Rating lines and Deviations bullets that restate a counted finding.
- Behaviour the body already lists, or that B gives as the same on base (B's `JoinedRestUnread` pose).
- A's remark that its barrels' volume differs from the table's: A says it is another pose, not a contradiction.

## 2. Tally candidates

None. Neither report raises a MAJOR.

## 3. Counts

- Distinct findings: 24
- Bilateral: 6 (rows 1-6)
- Unilateral A: 11 (MAJOR 0, MINOR 1, NOTE 4, STYLE 5, unl. 1)
- Unilateral B: 7 (MAJOR 0, MINOR 0, NOTE 3, STYLE 3, unl. 1)
- MAJORs: A 0, B 0
- Bilateral with differing severity: 4 (row 1 NOTE/MINOR, row 2 MINOR/NOTE, row 4 MINOR/NOTE, row 6 STYLE/unl.); same severity: 2 (rows 3, 5)

## 4. Unsure

- Row 2: could be two unilateral test gaps, since A's mutants are on the gathering against the sweep rows and B's is on the read against the topo rows.
- Row 4: could split by refusal; only the reuse-of-a-result family is in both reports.
- Row 6: could be UNILATERAL A, since B calls the stand-downs acceptable and only notes what they leave unpinned.
- Row 3: the unfiled P1 row could be its own (also bilateral) finding.
- Row 5: A's and B's wording match, but it could be folded with row 14 as one leftover of the old path.
- Row 7: B reports that ignoring `uncertified` reds two rows, which does not settle whether the guard line is pinned; coded as A raised it.
- Row 20: A also mentions the "still running" list, but as reported open, not as a defect; could be bilateral.
- Row 21: could be left out as an observation rather than a defect.
- Row 12: could be folded with row 11 as one imprecise table.
