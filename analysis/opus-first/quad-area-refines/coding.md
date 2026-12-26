# Correspondence coding, reviews A and B (rules 6(a) to 6(d))

Read: A.md, B.md and the protocol only. Nothing was checked against the code, so "same defect" rests on the reports' text and line references. One row is one underlying defect; a finding with several parts is split, and duplicates inside a report are folded in.
Verdicts: A NOT-MERGEABLE-AS-IS, B APPROVE-WITH-FIXES.

## Bilateral (13)

| # | Defect | A | B | Match |
|---|---|---|---|---|
| 1 | `ClaimRound::waits` (`props.rs:1255`) asks for flux alone where a narrower area would improve what an undetermined claim is told | MINOR m1, claim 5 | **MAJOR M1**, claims 5 and 9, Style Q5 | Full. Same function, symptom and kind of plant. Both say that main has it too. B adds that a closed row is unanswered |
| 2 | A batch wanted for its area still fills with flux; `worth_beside` works one way (`props.rs:1888`/`1898`, `run.rs:919`) | MINOR m2 | MINOR m1 | Full |
| 3 | A refused finer polygon falling back is unguarded; its test was deleted (`area_blocks.rs:707-722`) | MINOR m4, fault 14 | MINOR m3 (first), deviation | Full |
| 4 | The `2·off` lune term is unguarded | MINOR m3, fault 2 | MINOR m3 (fourth) | Full. Neither found a witness that needs it |
| 5 | The `fixed` lune/sweep term is unguarded | MINOR m3, fault 4 (`Sum::read`) | MINOR m3 (third, `trimmed.rs:3312`) | Partial: the same quantity, dropped at two sites |
| 6 | Topo's rows do not guard the walk's choices: `waits` always both, the resolution's area weight, the extent's own walk, areas taken at another round or moved | MINOR m3 (7 to 10, 13), Style Q3 | No label (M1's last bullet, claim 7, Plants), Style Q3 | Full on the class. Single plants pair by description |
| 7 | The area weights are fitted numbers whose only evidence is the PR body (`area_blocks.rs:33`) | MINOR m5, Style Q2 | Style Q6 | Full on provenance. They disagree on substance: A says that the charge is off by degree, B that the price is even across degrees |
| 8 | The density's derivative grids are written out at several sites | Style Q1 | Style Q1 | Full (four sites against six) |
| 9 | "Keeps the narrower" is not so when an area/block reading is taken unchecked (`props.rs:6497`/`6525`) | NOTE n2 | NOTE n1 | Full |
| 10 | A block of infinite width offers no step (`area_blocks.rs:550-561`) | NOTE n4 | MINOR m5 (part) | Partial: B's other parts are below |
| 11 | README O6's re-wording and Ev's authority | Deviation | NOTE n4 | Partial: A says that the sentence credited to Ev is a different one; B notes only the re-wording |
| 12 | The reading now carries the area pass, and a batch aims at what is spent, so batches reach further | **MAJOR** M2.2, Style Q4 | MINOR m2, deviation | Partial: one mechanism, two effects. A: a gate plus continuation is no longer one measurement (red row). B: about 35 % slower on one claim |
| 13 | The hosted run does not support the head | in MAJOR M2 | NOTE n3 | Partial: A says finished and red; B says pending, and on an older commit |

## Unilateral, A only (6)

| Finding | Severity | Class | Demonstrated by execution? |
|---|---|---|---|
| M1: a resolution that main meets ends at `Wall`, by buying area it did not need (`resolution_waits`, `props.rs:904-935`). Style Q5 and Q6 trace here | MAJOR | code | Yes: both trees run, `Met` on main and `Wall` on head, and `Met` again with the area weight at 0 (control) |
| M2.1 and M2.3: a public budget in readings buys about 9 times the work, so a fitted budget row fails; the blade's pinned volume and pad moved, undisclosed. Style Q4 and the first deviation trace here | MAJOR | contract-API, test-gap | Yes: rows run on both trees, green on main and red on head |
| m3, faults 6 and 12: `worth_beside` always true, and `rest` lost on a refine, leave the suites run green | MINOR | test-gap | Yes, surviving plants |
| n1: a trimmed face's flux is read twice when re-derived (`props.rs:2816`) | NOTE | code | No, read |
| n3: `settle.rs:102` says that a reading does not depend on the cut into faces | NOTE | doc | Yes, measured charges. B says that it did not test this |
| n5: the log says eleven rows, the PR twelve | NOTE | doc | No, read |

## Unilateral, B only (12)

| Finding | Severity | Class | Demonstrated by execution? |
|---|---|---|---|
| m4: the exactly integrated spline lane neither charges the area pass nor refines a straddling extent (`patch.rs:213`) | MINOR | code, claim | No, read; no body built |
| m5, the rest: an area with no upper end ranks last, counts as at its floor, and makes `resolution_waits` ask for flux alone | MINOR | code | In part: the helper values were run, the consequence read; no body ends there |
| m3 (second): `beside_the_chart` dropping what lies off the chart leaves `props::quad` green | MINOR | test-gap | Yes, surviving plant |
| m3 (fifth): polynomial grids always built as for a first reading | MINOR | test-gap (cost) | Yes, surviving plant; the effect is read |
| Claim 7: not keeping the narrower area passes topo's rows | none | test-gap | Yes, surviving plant |
| n2: small bodies cost slightly more | NOTE | code (cost) | Yes, timings. A mentions a 31 ms slowdown on `wave` in passing, not as a finding |
| Main's table was built at `4570df53a`, not at the merge base | deviation | claim | No |
| Style Q2: the bare 0.75 and one half (`area_blocks.rs:557`, `run.rs:920`) | Style | doc | No |
| Style Q7: `FaceState::Area` is a read's result kept in a state's type | Style | code | No |
| Style Q7: a polygon step is priced at twice its work (`area_blocks.rs:552`) | Style, unsure | code | No |
| Style Q1: `cell_face_extent` only forwards | Style, unsure | code | No |
| `a_face_entered_for_its_side…` fails now and then | aside | test | Seen once; not traced, nor run on main |

## Tally by 6(a) to 6(d): A only 2, B only 0

1. **A M1.** Unilateral MAJOR, code, shown by a measured outcome with a control. B reports no gap for resolutions and did not run this body. B's m2 is another mechanism: A shows that the dearer first reading plays no part in M1.
2. **A M2, less its second row.** Unilateral MAJOR, contract-API and test-gap, shown by rows green on main and red on head. Counted once, as A raised it: consumers of the reading as a unit, and pins, were not re-fitted.

Not tallied: B M1 is B's only MAJOR and is bilateral (#1). A M2.2 is bilateral in part (#12).

## Doubts

- **Entry 2 is the less certain.** If B's m2 is taken to cover the whole root cause (the reading's price grew), M2 is bilateral and the tally is 1. I kept it because B never mentions public budgets, moved pins or a red row. A gives no cause for the blade row (M2.3), so its tie to M2.1 is A's grouping; split by cause, the entry could be two.
- B n3 says that the slow sets were not run and matter. That points at where M2 lies, but does not raise it.
- #5 and A's fault 12 depend on what `fixed` and `rest` hold. Fault 12 may overlap B's `beside_the_chart` plant. All are MINOR test-gaps, so the tally does not move.
- A's fault 6 was run on topo's rows. B reports that taking blocks at any yield turns `a_steep_walls_area_narrows_as_it_is_refined` red, so that gap may be only in the suites that A ran.

## Bearing on 6(e), for the orchestrator

- **Glimpse:** B saw the other lane's directory name and build script names in a process list, and says that it opened nothing. No findings were seen. A discloses none.
- **Interference:** B says that about four compiles were killed for memory during its build, one probably the other lane's. A says that its `topo::all` build was killed for memory, and so did not run the rest of it. B's full topo test build was killed too. Neither report says that the review itself was cut short.
- **Method:** A ran rows of the sweep slow set on both trees; B ran neither `sweep` nor the slow sets. Neither report says whether that was B's choice, a relaxation or the memory kills. Entry 2 rests on those rows, so check the briefs and any nudges.
- **Timing:** A saw hosted run 51942251354 finished and red, B saw it pending. That may be how A came to M2's rows.
