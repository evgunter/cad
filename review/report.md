# Review of PR 12474: a root's bracket stops near the undecided stretch, and a turn is walked once

Frozen head `6a79578bc1a4`, change `git diff 1f0510fcfa26..6a79578bc1a4`. The PR body was read again at 18:40 UTC, just before this was finished.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 5 MINOR, 7 NOTE. The mathematics holds: I found no decided answer that is false at a member, here or on
the base. What needs fixing is what the PR says: it is silent on curve × face, where answers do change, and its
"byte for byte" claim about the single walk is false on real ellipse pairs.

## MAJOR

None.

## MINOR

**M1. The change also moves curve × face readings, some of them from answered to refused or the reverse. Nothing in
the PR says so.** DEMONSTRATED. `crates/geom-brep/src/half_angle.rs:808` (`placed_between`) also serves
`curve_face/cross.rs:1584`, and the walk serves `conic_distance.rs` through `certified_subdivision_past`. The body speaks of
"the root finder's own four bisections" and measured sketch joints only. I drew conics over a box against a sphere, a cylinder and
a torus, with closed ends and with near ends, 8,000 draws at each of three ε at `Interval` (about a million decisions at each ε):

| ε | readings whose sequence of decisions differs | record or kind differs | answer class differs |
|---|---|---|---|
| 1e-9 | 386 | 25 | 2 |
| 1e-6 | 191 | 44 | 5 |
| 1.37e-12 | 532 | 9 | 1 |

- Answered to refused: `faces_both_ways`, `X3_SEED=4 X3_EPS=1e-6`, draw 6763. Two meetings become one window and one
  meeting, `EndRunRead::Run` going from 9.945e-7 (`Zero`) to 1.00296e-6 (in the gap).
- Refused to answered: draws 2621 and 4240 at 1e-6, and 4240 at 1.37e-12. `SpanRead::EndChord` leaves the zero,
  and the run rule then joins the root to the end.
- A found meeting lost to a second window: draws 6023 and 6030, at 1e-9 and at 1e-6 (`ConicQuadricRead::SubSide`).
- The commonest flip is `EndRunRead::At`, undecided to off (2,089 logged flips, some of them misaligned after a dropped decision).
  A closed end's height touches zero; a near end's does not.
- `Sym<Interval>`, 1,500 draws: one `Ok 1` became a refusal.

None of these is a wrong answer (claim 1). But "No answer, refusal or reading changes its kind" holds of the 252 sketch
readings and not of the change, and the title and the tracker row give no sign of the wider reach.

**M2. "This alone leaves every answer and record the same, byte for byte" is false.** DEMONSTRATED.
`half_angle.rs:1194-1204`. Where the first refused piece is followed by one that may be on the arc, and the rest of the turn
then spends the piece budget, the base answers `Unsettled::Exhausted` and the head gives the first piece's reason.

- Ellipse pairs over a box, 12,000 draws at each ε: 14, 14 and 13 readings differ at 1e-9, 1e-6 and 1.37e-12. For example
  `pairs_both_ways`, `X3_SEED=3 X3_EPS=1e-9`: draw 2166 goes from `Unsettled(Exhausted)` to `Touch(Indeterminate …)`, draw
  7868 from `Exhausted` to `Tangency`.
- By hand, `a_walk_read_past_a_refusal_on_the_arc_spends_its_pieces`: 11,573 jets and `Exhausted`, against 693 jets and
  `Touch`.

The new answer is the better one: it names the place. But a caller told `Exhausted` is now told a touch or a tangency, and the body, the
tracker row's table ("identical, byte for byte") and the commit all say otherwise.

**M3. No row holds the change at its four call sites.** DEMONSTRATED. Putting `Ends::Closed` back at `:808`, at `:1633`, or at
`:1666` and `:1668`, one place at a time, leaves the `half_angle`, `piece` and `curve_pair` rows green (and `curve_face` for the first).
The same is true of `Ends::Near` in `pair_section/gap.rs:704`. "Undoing either change turns its own new row red" is true only of
an undoing inside `sign_change`. The whole saving, or its spread to a caller that must not have it, could go unnoticed.

**M4. The tracker row says what the body now denies.** BY-INSPECTION, with the numbers under claim 1.
`work/ovoid/a-boxed-ellipse-arc-beside-an-arc-takes-up-to-a-minute-to-read.md:108-110` still says that the root reported "is the
end of its bracket whose residual is nearer zero" and "is one place in the bracket". The body now says that over a box the
root is the whole bracket. The doc comment at `half_angle.rs:769-771` has the row's wording too.

**M5. Two uncharged readings are disclosed, and the row that they are to get is not in the diff.** BY-INSPECTION. The body says that
a touch's distance in the ring (`MeetRead::Same`) and the two places against a span's ends (`SpanRead::EndChord`, `EndSide`) "gets a row of its own".
I found none on this branch. The gap is main's, but this change moves the numbers that go uncharged.

## NOTE

- **N1. A decision does change among the PR's own sketch joints.** DEMONSTRATED. `CAD_FUZZ_SEED=90125`, one reading: five
  `EdgePairPose::CoplanarSubSide` margins go from undecided (lower end 9.5476e-9 m) to `Positive` (lower ends 1.0098e-8 to
  1.1534e-8 m). That is 5 of 88,839 decisions over 395 readings, and no answer changed. The body allows for this ("could be decided before…"), and says none was seen.
- **N2. The place of a crossing over `Sym<Interval>` is not always the whole bracket.** DEMONSTRATED. On functions of my own, 96 of 165 wide roots
  at ε 1e-6 were placed at one end, the other end being shown farther from zero. None missed a member's root, and the placing was
  the same with either kind of end. The body's "neither end is shown nearer" is true of its counted roots.
- **N3. Nothing pins which refusal is handed out.** DEMONSTRATED. Giving the last refused piece's reason in place of the first's (`:1201`)
  turns nothing red, though the doc at `:1167` promises the first's.
- **N4. The reason given may be a piece's off the arc.** BY-INSPECTION. `read.refused.first()` need not be the piece that ended the walk.
  It was so before.
- **N5. `store.rs:37-38`** calls the bracket at an enclosure scalar "the least and greatest parameter the members' roots lie
  between". It is now wider than that by up to a 63rd a side.
- **N6. The body's caveat on merging main is right, and CI has not run.** The checks at this head are all skipped, the PR
  being a draft. The tests must run before the merge.
- **N7. `curve_pair::arc_held_rows::two_arc_held_ellipses_through_one_point_meet` is red here, and is not this PR's.** DEMONSTRATED. It is
  red at opt 0 and opt 1, and also with both changes switched off. It is filed: `work/green/main-red-two-arc-held-ellipses-refuse-a-pose-their-list-does-not-hold.md`.

## The claims

1. **Numbers from a bracket enclose the truth: held, for what I drew.**
   - Ellipse and arc pairs, 36,000 boxes at three ε: 31,781 member crossings asked. None was lost and none was declared apart,
     by either version. 31,309 places enclosed the member's own parameter, the same count either way, which the meeting contract does not promise.
   - Conic × face: every box answered by either version was asked at 12 members, 124,872 in all. Every member gave the same
     number of meetings at the same ends. Some were called `End` at the member and `Joined` over the box: the same end by another rule.
   - By reading: a touch's middle charges `|G′(at)|/c`, sound wherever the bracket stops, and a clear end is proved past
     the level where it stops. `MeetRead::Same`, `Order`, `PeriodRow`, `RefusedOffArc`, `CoplanarSubSide` and `TouchAlike` were
     tested through those members' answers, not each against a true value of its own.
2. **The new bracket holds the old: held.** 4,112 brackets a run (`Interval` and `Sym`), with double, nearly double and end
   roots and residual scales from about 1e-3 to 700. Of these 1,388 moved and the widest was 1.0145 times the old. All of them hold the closed bracket; one
   fails my check of the true root, at denormal parameters (1e-312), where the closed one fails too.
3. **No decision changes: broken.** See M1 and N1. On ellipse pairs, 11.5 million decisions gave 88 flips and no changed kind. Nearly all were
   `FootRead::Bracket` at 1e-13 and under, most of them near 1e-20, which is rounding. One `PeriodRow::WindowEnd` changed side (−3.8e-8 to 7.6e-9).
4. **One walk is the restarted one: broken in the budget case (M2), held otherwise.** 781 sketch readings had the same answer, record and decisions.
   The stop is at the first refused piece that may be on the arc, and the mutants that drop either check are caught. The budget is counted by the same
   loop (by reading).
5. **Other callers as they were: held, by reading and by mutant.** `walk.rs` and `gap.rs` pass `Ends::Closed`, whose path is the
   base's. Near ends in `walk.rs` turn two `crossing_parameter_rows` red; in `gap.rs`, nothing (M3).
6. **Nothing moves at `f64` or `Dual`: held.** 96,000 readings the same, 68,292 of them with a bisection, and the near test never asked.
   `Probe` was not run.
7. **A 64th: a reasonable choice, not a derived one.** Readings of the residual over 3,745 `Interval` brackets, closed against near:

   | share left | readings saved | widest |
   |---|---|---|
   | 1/1024 | 13% | 1.0009 |
   | 1/64 | 18% | 1.014 |
   | 1/16 | 20% | 1.06 |
   | 1/4 | 22% | 1.29 |
   | 1/2 | 23% | 1.91 |

   Past a 64th there is little left to save, so the choice is sound. The doc's "sixty-third" is right. It gives no reason for 64.
8. **The time: a saving, smaller than stated.** `boxed_joint_fuzz`, one process, opt 1, a loaded box, with my logging on: 234 to 186 s (seed
   90125) and 98 to 65 s (424242), so 20% and 34%. Ellipse pairs save about a quarter, `Sym` pairs 44%, conic × face about 30%.
   The slowest reading gains nothing, as the body says.
9. **The tests can go red: partly.** Twelve mutants:

   | mutant | caught |
   |---|---|
   | walk does not stop on the arc; off-arc check dropped; first's readings not rested on | yes |
   | near end returned unproved; near on the first side only; share 1/2 | yes |
   | near ends in `composite/walk.rs` | yes |
   | closed ends at each of the three call-site groups; near ends in `gap.rs`; last refusal for the first | **no** |

## Spec deviations

Reported by the PR: the shifted margins, the two uncharged readings, the slowest reading not helped. Not reported: M1, M2.

## Rubric

- **Idiom and structure: 4.** `Ends` and `Past` are small, well-named enums that replace a `bool`; `off_arc` is asked twice.
- **Test quality: 3.** Both new rows fail for the right reason, but neither holds a call site (M3).
- **Honesty of docs and comments: 3.** The body is candid about its limits and was corrected during the review. M1 and M2 are overclaims, and M4 is stale.

## Style

Questions exercised: Q1 to Q8. The ones that matter most are marked **(!)**.

- **(!) Q4, `curve_face/store.rs:32-38`, `half_angle.rs:694-700`.** Likely. Both describe the bracket as where the bisection "closed". Over a box
  it no longer closes. This is a class: `topo/src/replace_face.rs:10448` and `topo/src/boolean/face_reading_rows.rs:1332` lean on "two adjacent scalars" as
  well. Those are at `f64` and still true, but nothing says so.
- **(!) Q5, `half_angle.rs:1213-1223`, `Past::Where`.** Likely. It is used once, and that caller asks the same predicate of every piece again at
  `:1200`. The walk knows why it stopped and throws that away. A reader has to work out that the second asking is for the record.
- **(!) Q2, `piece.rs:44-49`, `STOPPED`.** Likely. The constant argues soundness and the comment above it points at a test in another crate. That test
  draws sketch joints, so it does not cover the conic × face readings that the same test of nearness now serves.
- **Q2, `half_angle.rs:1199`.** Sure. "Asked again, in the walk's order, since an answer rests on it" is the only thing that stops a later reader from deleting
  a loop that looks redundant.
- **Q7, `half_angle.rs:1717-1741`.** Unsure. The walk's stop is now `Option<Box<(RootRefusal, Left)>>`, where `None` means "stopped, but not
  refused", and the match below reads `Ok(None | Some(None))`. A named outcome would read more easily.
- **Q7, `half_angle.rs:1182-1194`.** Sure. `past` is a closure, is then shadowed by a `Past` value, and is a parameter name elsewhere in the file.
- **Q1, `piece.rs:131-149`.** Unsure. The two halves of the bisection are the same loop with the ends exchanged, and the near test now has to be kept
  alike in both. The mutant on one side only is caught.
- **Q3, `piece.rs:384`.** Sure. The row allows `2h/63`, the whole width, where the doc at `:40` promises a 63rd of the part on the end's side. So
  the row is up to twice as loose as the doc.
- **Q3, `half_angle.rs:2130`.** Likely. The row checks how far the jet was asked and that the answer is an error, and not which error or what it rests on
  (N3).
- **Q6, the tracker row's table.** Likely. Times, counts and largest shifts are given with no register that takes them again and no reason why there
  is none. The row's 742 brackets and 1.4% were measured before PR 11952, as it says.
- **Q8, `half_angle.rs`.** Unsure. The file is near 2,900 lines, and a reader of `placed_between` cannot see from it that curve × face
  depends on it. That is probably how M1 was missed.

## What I ran, and what I did not

Ran, on this branch, with probes in `crates/geom-brep/tests/x3_probe.rs` and switches in the source (none of it for merging):

- the five drawn probes named above, at ε 1e-9, 1e-6 and 1.37e-12 (`Sym` pairs and faces at 1e-9 only, 400 and 1,500 draws);
- `boxed_joint_fuzz` three ways for two seeds. A third seed was stopped for time;
- the twelve mutants, over the modules that each could reach. Not every mutant ran over every module;
- the unmutated rows of `half_angle`, `piece`, `curve_pair`, `curve_face` and `pair_section`. One red, N7. Eight rows that run past a minute were left out
  of the second pass and of the mutants. I stopped both passes near their end: the first with one of those rows unfinished,
  the second after 1,730 rows had passed.

Not run: the whole `geom-brep` suite, `profile` beyond `boxed_joint_fuzz`, `topo`, `sweep`, `editor-core`, clippy, the gates, `Probe`, a
release build, and the merge with today's main. The base was run as switches inside the head's build, and not as a build of its own.
