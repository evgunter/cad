# Blind coding, PR 11224 at 004f7ce526

Read: A.md (with its correction), B.md, the two protocols, and the reviewed commit read-only. Nothing was built or run. "Demonstrated" means the reviewer reports having run it; I did not reproduce it. "Checked" means I read the cited code or text at the reviewed commit.

Ids: `N1..` are a review's NOTE bullets in order, `cl` its numbered claims. B's style bullets are `Sa..Sk` in order (Sa winds.rs, Sb graded, Sc Greville, Sd constants, Se `<= 360`, Sf TubeStraddles, Sg cubic wording, Sh stored_knots, Si node_grades, Sj long lines, Sk COVERAGE).

Rule used for "mentioned": the other review names the same defect anywhere. Naming the same subject and reporting no defect in it is not a mention of the defect, but is noted in the table.

## 1. Every finding

| # | Underlying defect | A | B | Coding | Class | Evidence |
|---|---|---|---|---|---|---|
| 1 | No gate has run on the head; it conflicts with main; suites unclaimed | M1 MAJOR | M4 MAJOR | BILATERAL | process | DEMONSTRATED (both: red `merge ref` check, no CI run found) |
| 2 | Cost at ε 1e-6 beside spline walls is a class, worse than told, and the stated reason (repeated refusals) is wrong | M3 MAJOR | M3 MAJOR | BILATERAL | code (cost), with a false claim | DEMONSTRATED (both: timings; A refusal counts in a debugger, B callgrind). Named causes differ, see section 5 |
| 3 | Readings that are `Met` on main are `Wall` or `Floor` here: the pad is wider at the budget's end | M2 MAJOR | not raised. cl3 says the opposite: "No `Met` volume was lost in 548 compared operations". "Looser pads" is listed as a told deviation | UNILATERAL A | code (with a missing pin and a false claim) | DEMONSTRATED (both builds run, main repeated bit for bit) |
| 4 | Slim tori against spline walls refuse `Carry(Winds(Unseparated))` where main builds; the core channel has no long-piece reading | not raised. cl3 says the opposite: "No lost build" over 925 operations | M1 MAJOR, Sa sure | UNILATERAL B | code | DEMONSTRATED (seed 60, 12 jitters, 6 of 27 poses). Cause by inspection; checked, `Channel::beside` returns `false` for `Core` |
| 5 | Poses run out of cells (`CellBudget`) where main builds or carries, through limb 3's narrower tube | not raised. cl3 "No lost build". S6 and "Deviations" mention the thinner clearance, but no lost pose | M2 MAJOR | UNILATERAL B | code | DEMONSTRATED (one Boolean pose in all four operations; 9 of 350 and 11 of 480 sections; cells and tube widths measured) |
| 6 | At 1e-6 a spline-wall pose refuses `Escalated Coincidence(Section, Moot)`; not traced | N3 NOTE (barrel–torus, refused by main too, for another reason) | m1 MINOR (LoftCyl with a slim cylinder, main builds) | BILATERAL, provisional | code | DEMONSTRATED (both: runs) |
| 7 | An unsound winding comparison (`s.hi() > 0`) reds nothing | m1 MINOR | not raised. cl2 and cl7: other side faults go red | UNILATERAL A | test-gap | DEMONSTRATED (surviving mutant, geom-brep unit rows only) |
| 8 | The apex short-span row does not red for its own fault | m2 MINOR, S2 sure | none | UNILATERAL A | test-gap | DEMONSTRATED (surviving mutant). Cause by arithmetic |
| 9 | `CoverBase::shortened`, `NARROW_LINK` and `NARROW_PARTS` are held by no row | m3 MINOR, part of S5 | m7 MINOR | BILATERAL | test-gap | DEMONSTRATED (both: surviving mutant) |
| 10 | `CarriedComponent::runs` changed untold; prose still says "tube's pieces" | m4 MINOR, part of S3 | none | UNILATERAL A | claim / doc | BY-INSPECTION (the prose checked) |
| 11 | "At no more work than on main" is not met by the PR's own table at 1e-9, and the body does not say so | m5 MINOR | not raised. One 1e-9 row in M3's table is dearer (1.8×) | UNILATERAL A | claim | BY-INSPECTION (the PR's own figures) |
| 12 | `SSI_FIT_DEGREE`'s doc cites `fit::Shape` and a lower degree; neither exists | m6 MINOR, S4 sure | m2 MINOR | BILATERAL | doc | BY-INSPECTION (checked) |
| 13 | Volume guards no longer notice a pad that grows | N1 NOTE | cl7, a sentence | BILATERAL | test-gap | BY-INSPECTION (both) |
| 14 | No row bounds the injectivity widening from above | cl6, a sentence (million-fold, 42 rows) | m6 MINOR (1000 bands, 668 rows) | BILATERAL | test-gap | DEMONSTRATED (both: surviving mutant) |
| 15 | `graph_run` reads the unwidened box; told in a `work/` row, not in the body | N2 NOTE | none | UNILATERAL A | claim | BY-INSPECTION |
| 16 | Wording left from the cubic: `stated_curve.rs:31`; B adds `ssi.rs:649`, `:1288` | N4 NOTE, S3 sure | Sg sure / likely | BILATERAL | doc | BY-INSPECTION (checked) |
| 17 | `stored_knots`' doc describes one knot a sample | S3 sure | Sh likely | BILATERAL | doc | BY-INSPECTION (checked) |
| 18 | A `work/pcert` row still cites `MEASURED_PAD` | N4 NOTE | none | UNILATERAL A | doc | BY-INSPECTION (checked) |
| 19 | Reading samples off their place is not caught cleanly | cl7: `fit_noplace` green in the unit rows | cl7: caught only as a timeout | BILATERAL (no severity in either) | test-gap | DEMONSTRATED (both: mutant) |
| 20 | README C1 and C3 leave out that halving stops once the miss no longer falls | cl9, a clause | not raised. cl9: "accurate" | UNILATERAL A (no severity) | doc | BY-INSPECTION |
| 21 | `place_of` writes `Anchor::of`'s rule out again, with another ratio | S1 sure | none | UNILATERAL A | style (code) | BY-INSPECTION (checked) |
| 22 | Measured constants (`MISS_FALL`, `CUT_SPAN`, `LOOP_SPANS`, `FIT_MISS`) with nothing that measures them again | S5 likely | Sd likely | BILATERAL | style (process) | BY-INSPECTION |
| 23 | Limb 3's thinner clearance is "not read again", and nothing schedules it | S6 likely | not raised. "Told: limb 3's margin" | UNILATERAL A | style (process) | BY-INSPECTION |
| 24 | Long, unwrapped doc lines (`fit.rs:27` and others) | S7 unsure | Sj sure | BILATERAL | style (doc) | BY-INSPECTION |
| 25 | A test comment says 1.16e-8 m, its assertion holds 4.15e-8 | none | m3 MINOR | UNILATERAL B | doc | BY-INSPECTION (both figures checked) |
| 26 | `topo/tests/fixture/mod.rs:141` cites the deleted `fit_branch` | none | m4 MINOR | UNILATERAL B | doc | BY-INSPECTION (checked) |
| 27 | `misses` measures against the march's samples, at the samples; the row asked for both surfaces between the knots; untold | none | m5 MINOR | UNILATERAL B | claim (untold departure from the spec) | BY-INSPECTION (checked) |
| 28 | Older than the PR: `t1 − T` rounds short, then `DescriptionUncertified{PeriodicView}` | none | N1 NOTE | UNILATERAL B | code, pre-existing | DEMONSTRATED (runs on both builds). Cause by inspection |
| 29 | Some volume readings are 2 to 3× slower | not raised as a volume cost | N3 NOTE | UNILATERAL B | code (cost) | DEMONSTRATED weakly (loaded runs) |
| 30 | Two `graded` functions do one job | none | Sb sure | UNILATERAL B | style (code) | BY-INSPECTION (both exist) |
| 31 | Two Greville functions, two solvers, test copies | none | Sc likely | UNILATERAL B | style (code) | BY-INSPECTION |
| 32 | `node_rows` bound moved from 200 to 360 to follow the count | none | Se likely | UNILATERAL B | style (test-gap) | BY-INSPECTION |
| 33 | The hand-made `TubeStraddles` tests a mapping, not a pose | none | Sf likely | UNILATERAL B | style (test-gap) | BY-INSPECTION |
| 34 | `ends::node_grades` is hard to see as harmless | none | Si likely | UNILATERAL B | style (code) | BY-INSPECTION |
| 35 | `COVERAGE_CELLS_PER_BOX` should follow the box's length | not raised. cl5: the raised cap "hides nothing I could find" | Sk unsure | UNILATERAL B | style (code) | BY-INSPECTION |

Not coded as findings: gains (B N2, A cl3), checks that passed, and faults that gave no verdict (A cl5's 600 s run; B's plain-mean cut-in fault, in its unchecked list).

## 2. Bilateral headline

Both reviews say NOT-MERGEABLE-AS-IS, find no unsound certificate and no wrong volume, and share two MAJORs: no gate has run on the head, and the cost at ε 1e-6 beside spline walls is a wider class than the PR says, with a wrong reason given. Twelve of 35 defects are bilateral. Severity diverges on three: the `Coincidence(Section, Moot)` refusal (A NOTE, B MINOR, a provisional match), the unbounded injectivity widening (A a sentence, B MINOR) and the volume guards (A NOTE, B a sentence).

The reviews contradict each other on two claims. "No lost build": A held it over 925 operations, B broke it twice. "No lost `Met`": B found none lost in 548, A broke it in two poses. The samples differ, so both sets of runs can be true.

## 3. Unilateral findings

| | MAJOR | MINOR | NOTE | style only | no severity | total |
|---|---|---|---|---|---|---|
| A only | 1 (#3) | 4 (#7, 8, 10, 11) | 2 (#15, 18) | 2 (#21, 23) | 1 (#20) | 10 |
| B only | 2 (#4, 5) | 3 (#25, 26, 27) | 2 (#28, 29) | 6 (#30 to 35) | 0 | 13 |

Bilateral: 12 lines (#1, 2, 6, 9, 12, 13, 14, 16, 17, 19, 22, 24).

Unilateral MINORs that are demonstrated: A 2 (#7, #8, both test gaps), B 0 (all three are doc or claim).

## 4. Tally by item 6

| Candidate | (a) unilateral MAJOR | (b) class | (c) dedup | (d) run | (e) fair | Counts |
|---|---|---|---|---|---|---|
| #3, A-M2, lost `Met` | yes | code | two poses, one defect | yes: `Met` on main, `Wall` / `Floor` here | nothing against it in the reports | **YES, A** |
| #4, B-M1, slim tori | yes | code | with its style item Sa | yes: builds on main, refuses here | same | **YES, B** |
| #5, B-M2, cell budget | yes | code | Booleans and sections, one defect | yes: builds on main, refuses here | same | **YES, B** |
| #1, the gate | no, bilateral | no, process | | | | NO |
| #2, cost at 1e-6 | no, bilateral | code | | | | NO |

**Tally: 3. Raised by A only: 1. Raised by B only: 2.**

On (e): neither report shows an outage, a kill or a lost session. A's correction says its own time limit cut batches short; B also reports partial suites and timeouts. Those are limits that each reviewer set, not an interruption. Whether the briefs or relaxations differed cannot be seen from the reports; the orchestrator has to confirm it.

## 5. Close calls

1. **#5 as unilateral.** A mentions limb 3's thinner clearance twice (S6, Deviations). I went UNILATERAL: A's point is a figure not measured again, and A says no build is lost. Read the other way, #5 leaves the tally and it is 2 (A 1, B 1).
2. **#3 and #4 as unilateral although the other review tested the claim.** Each reports the claim as holding. Looking and missing is not raising, so UNILATERAL.
3. **#3's class.** It is argued as a false statement in the body, which alone would be excluded. I went code: the behaviour regressed, and the work row at this commit calls a stop that is no longer `Met` a regression.
4. **#2 as one defect.** A puts the price in limb 3's walk on long spans, B in `Enclosure::first_on`, which runs after the certificate. They measured different poses, and there may be two hot spots. I went one BILATERAL defect: same symptom, same false reason, same finding for the author. If split by cause, each half would be a unilateral demonstrated MAJOR and the tally would be 5 (A 2, B 3). Also, barrel ∪ torus is 1.80× in A and 0.82× in B, on different poses.
5. **#4 and #5 kept apart.** Both break "no lost build", but in different code, with different refusals and cures.
6. **#3 and #5 kept apart.** Both may come from longer spans, but one is a volume pad and the other a cell count. Neither report links them.
7. **#6 as bilateral.** Only the refusal's name, the ε and the kind of wall match, and neither reviewer traced it. If they are two defects, A gains a unilateral NOTE and B a unilateral MINOR. No effect on the tally.
8. **#11 apart from #2.** Both are cost, but #11 is about the PR's own 1e-9 table and what the body leaves out. No effect on the tally.
9. **#27's class.** Claim rather than code: B says it is no soundness fault. No effect on the tally.
