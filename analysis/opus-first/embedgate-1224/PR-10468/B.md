**Verdict: APPROVE-WITH-FIXES.** I found no crossing pair certified past the conceded depth. No topo test is red because of this PR. The problems are an undisclosed cost on valid, near-equal rims, one false closure claim, and several texts and "Red if" lines that are not true.

I used one instrumented build at opt 1 with mutants switched at run time. "Arm off" below means the new separator is disabled in that build. I did not build the base branch.

## Findings

**1. MAJOR. A disc slightly narrower than its hole now spends the whole pair budget and still refuses. Sure, run.**
Sites: `injective.rs` `first_order` rim block and `rim_cylinder_read`. I used the PR's own `boss_over_a_rim` fixture, with the plate's top against the drum's floor and the gate's budgets:

| Boss radius (hole 1) | ε | On this head | Arm off |
|---|---|---|---|
| 0.5 | 1e-6 | 267 splits, embedded | 36 splits, refused |
| 0.95 | 1e-9 and 1e-6 | about 12,100 splits, embedded | 134 splits, 0.7 s |
| 0.98 | 1e-9 / 1e-6 | 36,265 / 38,423 splits, embedded | 133 splits |
| 0.99 | 1e-6 | not finished in 850 s | 133 splits, 1 s |
| 0.999 | 1e-9 and 1e-6 | **65,535 splits, `Budget`** | 133 splits, under 1 s |
| 0.9999 | 1e-9 | **65,535 splits, `Budget`** | 133 splits, 0.75 s |

- The 0.999 pose took 178 s with little else running, and 457 to 660 s under load.
- The separator itself is not what spends it. At 0.999 it answered `Parted` 4 times and `Smaller` 152 times. The rest goes to cells beside the vertex, which the old immediate refusal never reached.
- This falsifies claim 6 ("at the same cost as before"). The rows test a thousandth *wider* and never a thousandth *narrower*.
- The PR body discloses the 500 s boss tests at another pair, but not this. It needs at least a filed row and a line in the body.

**2. MINOR. `Smaller` is answered at every size where the other rim is two arcs of different radius joined at the vertex. Sure, run.**
Sites: `injective.rs:25150` ("every reading above is of an enclosure that closes") and `:24762`.
- I ran a disc of curvature 1 against holes with arc curvatures 0.8/0.7, 0.8/0.5, 0.8/0.79999 and 0.5/0.2. All read `Smaller` at half-widths from 5e-2 to 1e-7. Two arcs of one circle read `Parted`.
- Likely cause, by inspection: the next arc is read in `STRIPS` = 16 fixed pieces of its whole span, which do not shrink with the cell.
- On a body (hole arcs 0.8 and 1.0, boss 0.5) it takes 3,112 splits against 370 with the arm off. It then refuses `Departure` either way. All 256 of its reads were `Smaller`.
- DESIGN says such a pair "is refused at once". The valid body is still refused, and "Not covered, filed" names only ellipses.

**3. MINOR. Three "Red if" sentences are false for the row they sit on. Sure, run.**
- `injective.rs:42014`: with `run_zero` removed from `rim_cylinder_read`, `a_rims_cylinder_reads_a_face_bounded_by_its_circle_alone` stays green. The row calls `run_zero` itself (`:42075`) and so rebuilds the logic it says it guards.
- `record_ties.rs:4962` and `across_rows.rs:749`: with `t.side == flip(side)` removed, both body rows stay green.
- Other rows do kill these mutants, so the body's "each killed" is true overall.

**4. MINOR. Texts left stale. Sure, by inspection.**
- `clearance.rs:9773` and `:9935` still say every face of one closed edge leans past `LEAN`. The changed rule excludes cells that do not hold the shared vertex.
- `injective.rs:429` lists the readings that "concede one distance each", including tangency to the other face's *own* surface. The rim cylinder is neither listed nor covered by that wording.
- The closed row `two-faces-tangent-…-no-separator.md:26` gives a different cause for the two-arc refusals than the PR body. The body's row is not in this tree.
- The README sentence "The cylinder that one circular rim sweeps … does" part them is too strong, given finding 2.

**5. NOTE. The concessions do add at one point, up to about 2ε. Sure, run.**
- Certified pairs overlapped by up to 1.98ε at all three ε: one rim 0.99ε off the vertex one way, the other 0.99ε the other way.
- A common point there lies off the shared vertex but within about 2ε of both rims.
- The doc at `:25140` says "Two facts", the rim off the cylinder and the bend's depth. The case I hit is neither. It is the shared vertex's own error, taken once per face.
- The README holds that error separately, so I read this as consistent with the contract. The doc comment should name it.

**6. NOTE. The rim block returns `Split` before separators 2 to 6 are asked. Likely, by inspection.**
A pair they would certify at this cell now waits for a smaller one. I found no body that loses by it.

## Claims

- **1, own side: holds.** Covered by my cells and by the existing rows for a cell past the axis, a third edge and an off-image rim. Two arcs that are not one circle are declined, not misread.
- **2, other face: holds for circles**, on which both sides are read by geometry. A two-arc spline rim refuses at once, as `Structural`. A closed spline rim is not presented, and splits.
- **3, ties: holds.** One ray's tie, ties the other way and no tie are all refused. Every tangent edge end must be held. Separator 1 is asked first, so its named contradictions still come out.
- **4:** finding 5.
- **5, no crossing certified: holds.**
  - 4,000 random in-plane pairs per ε, scales 1e-3 to 1e3, frames tilted and charts turned, with ties also stated falsely in favour of a certificate. Of 269 to 344 certified per ε, none overlapped by more than 1.8ε.
  - 60 random bodies per ε, turned and moved up to 1e3 away: 0 wrong, 0 valid ones lost.
  - The narrower bosses in that body set stop at 0.8. Nearer radii are finding 1.
- **6:** falsified by findings 1 and 2. Two faces on one side do refuse without spending the budget.
- **The slow boss tests: confirmed.** At 1e-6, `a_boss_over_a_hole_by_pose` took 473 s and `a_crescents_…` 486 s. Both stop at a two-arc pose on `Budget`. With `Smaller` switched off the first still took 540 s, so the separator's splits are not the cause. I did not run the turned test.
- **7, `Refine::disc`: nothing found against it.** It only selects which cell is halved. The old rule turns `a_disc_is_embedded_…` red, so the change is guarded.
- **8, order: no verdict moved in what I ran.** Of topo's fast set at 1e-9, 5,241 of 5,483 tests ran before my time cap. 14 were red, and all 14 are also red with the arm off and the old disc rule. Two `tongue_rows` tests were cut by the cap; the one I reran is over 890 s either way.
- **9, rows:** findings 1 and 3. I ran 14 mutants, and each was killed by at least one row. They include my own: first face only, any vertex, no `Smaller`, each of `Smaller`'s three conditions, and the old disc rule.

## Ratings

- **Idiom and structure: 4.** `held_on` generalises `held_to_facts` without a copy, and `RimRead` is a clear three-way answer.
- **Test quality: 3.** Mutant cover is good and tests both orders, but one row rebuilds production logic and the narrow near-equal case is missing.
- **Honesty of docs and comments: 3.** The PR body is candid about slow tests and limits, but the closure claim is false and the texts in finding 4 are stale.

## Style

- **Q1 (parallel roles):** `a_rims_cylinder_reads_…`'s inner `read` is a second copy of the production sequence. Sure. The new rows also build three near-identical present-and-read harnesses (`rounds_part` and two closures). Likely.
- **Q2 (comments doing code's work):** `rim_cylinder_read`'s doc is about as long as its code, and its last paragraph is the false one. Sure. This one matters most.
- **Q3 (can it fail):** `assert_ne!(…, RimRead::Parted)` for the short extent and the off-image rim passes on `Smaller`. For the short extent I measured `Smaller` at every size, which is the behaviour to be wary of. Sure.
- **Q4 (stale premises):** the two `LEAN` comments and the module's concession list. Sure.
- **Q6 (unscheduled deviations):** arcs of unlike radius and near-equal radii have no tracker row in the PR. Sure.
- **Q7 (how I would do it):** I would ask for a smaller cell only after separators 2 to 6 fail. Unsure.

## Not checked

- The base branch as its own build.
- The PR's 899 slow tests, its split counts, and its timing of the trial.
- The ellipse test.
- The fast sets at 1e-6 and 1e-12, and sweep's fast set.
- Gate scripts and clippy.
- An ellipse as the other face's rim, and a chart face against a plane's rim, by run.
