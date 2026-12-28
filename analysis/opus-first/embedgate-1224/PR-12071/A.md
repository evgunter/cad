# Review report, PR 12071

**Verdict: APPROVE-WITH-FIXES.** Nothing I ran or read breaks the fix. The fixes are one stale doc sentence, a gap in the tracker row's whole-body argument, and a cost that the row calls "not known" and that I could show.

## What was run

All on the frozen head 4ee0b60e78e, topo lib tests only, with scratch switches that select a broken variant at run time (`r12071-scratch.patch`).

- **An oracle over the fuzz row's random cylinder faces.** Each cell is read under the PR's rule and under main's. It checks containment, that all of the face in the cell is on the face side of each zero side's true line, and that the PR's reading equals main's or is `Local`. It also shares lone vertices, and in one run leaves shared edges' ends out of the near vertices.
  - **1,787,080 readings** over five runs: ε 1e-9, 1e-6 and 1.37e-12 at seed `0xe513d102c7bc1d51`, and two more seeds at 1e-9.
  - **The PR leaves out nothing, puts nothing on the wrong side, and differs from main only by 686 cells turned `Local`.** 577 cells are presented through `CutsNothing` alone, all clean.
  - **Positive control:** on the two-arms face with wide lines, main's rule shows 3 left out and 3 wrong side; the PR reads all six `Local`.
  - Random draws alone showed no wrong side under main's rule either, so the zero-side check's power rests on the controls.
- **The PR's fuzz row at its seed, ε 1e-9:** red under main's rule (the same 3.00e-8 by 4.58e-3 strip), green on the PR.
- **773 `presentation_rows` rows:** green on the PR. Under seven broken variants:

| broken variant | red rows |
|---|---|
| main's rule | 4 |
| `inside` made not strict | 1 |
| shared vertex asked at one end only | 1 |
| shared vertices not asked | 1 |
| `end_of_chart` given to a plain uncut side | 4 |
| `CutsNothing` never used | 2 |
| `shared` never asked | 4 |

## Findings

**MINOR 1. The whole-body argument misses a crossing with no ends.** `work/embedgate/a-line-that-reaches-across-a-cell-is-taken-to-have-none-of-the-face-behind-it.md:71-77`. Likely; by inspection, not run.
- The argument says each end of the crossing lies on an edge or at a shared vertex, and treats only the cylinder.
- A plane `z = c` near a torus's top meets it in two parallels as close as you like. One can be a shared edge along a `v` line, the other a closed crossing circle inside both faces.
- That crossing has no end, so no third face is asked, and I found no other pair that crosses in such a body.
- It needs a `v` line enclosed wider than the gap, so over a box only. "No body is known" stands; the reason given for P1 over P0 does not cover this.
- The gate still carries the fault until main is merged into it.

**MINOR 2. A stale sentence in `present_chart`'s doc.** `crates/topo/src/injective.rs:10848-10850`. Sure; by inspection.
- It still says a cell is not presented where a facing line may stand behind a clip. With `CutsNothing` it now is, when the line cuts nothing and is unshared.
- The older "cuts nothing" texts (`:129`, `:10515`, `:36079`, `:52888`) mean a line beside the cell, which is the first ground, and stay true.

**NOTE 3. The cost is real on a spline chart.** Sure; run.
- A valid pair, the flat face passing through the slot between the arms, with the slot narrower than its walls' enclosures (±1e-3 and ±2e-3).
- On the spline chart the PR answers `Split` in every cell that straddles the arm's end, down to 1e-7 wide; main answers `Certified`.
- On the cylinder the PR certifies once the cell is about ±1e-5; main certifies at every size.
- The closed row says whether such a cell settles "is not known". This answers it at the level of one pair, not of a body, and nothing schedules it.

**NOTE 4. Two mutant counts in the PR body are one row short.** Sure; run. Main's rule reds four rows, not three, and "`CutsNothing` never used" reds two. The extra one is `a_line_with_no_value_inside_a_cell_is_a_side_of_it_whatever_faces_it`, added after the table was taken.

**NOTE 5. A collapsed side merged onto a line clip keeps the line's `behind`.** `injective.rs:11211-11217`. Unsure; by inspection.
- `shared` is computed before `m.collapsed` is set, so an unshared `CutsNothing` clip can become a zero side through a shared pole (`zero_of`, `:12790`).
- The `CutsNothing` doc argues this is safe because the zero is the chart's end. No row reaches it, and my oracle has no collapsed sides.

**NOTE 6. `end_of_chart`'s doc overstates for a cone.** `joint.rs:176-180`. Likely; by inspection. The chart does not stop at the apex. What holds is `nappe()`, read from the vertices, and that predates the PR. Its only production caller is `injective.rs:11222`, which does what main did.

**The grounds and the facing list.** I found no hole by inspection.
- Both grounds of `Behind::of` are proofs given a complete facing list, and the new grant is a subset of main's.
- Equality at the cell's side grants only a set with no width.
- `beyond` is unchanged. A facing edge whose 3D arc is clear of the cell's ball is truly off the cell.
- A `Zero::Point` from `rect_corners` signs the whole rectangle, so it needs no side.
- The tied-rim arm reads `present_curved_as`, not these clips.

## Ratings

- **Idiom and structure: 4.** Proof-carrying `past_corner` is the right shape; the "never a zero" half is prose and a hand-written predicate.
- **Test quality: 4.** Every variant I broke went red, but three of them on one row only.
- **Honesty of docs and comments: 4.** Limits are stated openly; one stale sentence, one incomplete argument, a stale table.

## Style

- **S1 (matters most; Q2, Q7).** `injective.rs:11141-11148`, `joint.rs:194-204`. That a `CutsNothing` side never becomes a zero is held by a 12-line doc listing `zero_of`'s ways, and by a `shared` predicate that re-spells them. `zero_of` has its own notion of a shared vertex (`:12790`, near vertices plus the ends of near edges); `shared` asks near vertices only. Nothing goes red if `zero_of` gains a way. Likely.
- **S2 (Q1).** `joint.rs:160`, `:220`, `injective.rs:10612`, the outside test at about `:10990`, `cut_off`. Five spellings of where a line stands against a cell, with different strictness. `CutsNothing::widen` and `Behind::clip` have the same body. The class: bound comparisons written out at each reader. Likely.
- **S3 (Q2, Q5).** `joint.rs:10-15`, `:178`; `injective.rs:35556`. The module says no proof is had by leaving a check out, yet `end_of_chart` takes no evidence of a collapse. A row already uses it to forge a `Behind` for a plain side, in a variable named `none`. Sure.
- **S4 (Q6).** The PR body promises the two tongue rows' times "will be put here", and leaves the slow set at the other two ε and sweep on the merged head unrun. None is scheduled. NOTE 3's question sits in a closed row. Sure.
- **S5 (Q3).** `an_arm_inside_a_lines_enclosure_is_on_neither_side_of_it` asserts only `Local`, which a blanket refusal also gives. The liveness rows beside it carry the other half. Unsure.
- **S6 (Q5).** `Behind`'s doc says its holder "narrows" the rectangle. By the first ground, `clip` widens it. Likely.

Exercised: Q1 to Q7. Q8 only around `present_chart`, `zero_of`, `rect_corners`, `run_on` and the tied arm.

## Not checked

- Torus, cone, sphere and spline faces in the oracle (cylinder only); poses; collapsed sides.
- Any whole body: no sweep build, no shell or draft run. Item 7 is by reading.
- The slow set, `tests/all.rs`, clippy, and the gates.
- The cost table's numbers.
- `git blame` for comment age, since the brief forbids the log.

Tracked files are restored and `target` is deleted. A stray log I wrote to `/home` by mistake is removed. Logs and the scratch patch are left as `r12071-*`.
