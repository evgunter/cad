# Review of PR 10614: an ellipse arc's pairs, on the planar reader

Head `3b19c3d0209504abca12a9e67794f1f45010fcfb`. Line numbers are that head's.
Probes: `crates/profile/tests/review_ellipse_pairs_e2_probes.rs` and
`review_ellipse_pairs_e2_dump.rs` on this branch.

## Verdict

**NOT-MERGEABLE-AS-IS.** One MAJOR: a loop that crosses itself validates.
A leg folds back at its joint with an ellipse arc, runs within ε of the arc,
and crosses it. The reader reports one meeting, at the shared vertex, and
`meeting::shared_at` excuses it. This is what claim 2 asks for.

1 MAJOR, 6 MINOR, 8 NOTE. Everything else that I ran held: no false verdict on
a sound loop, no other loop that crosses itself and validates, and no change
for lines and circle arcs.

## MAJOR

### M1. A leg that crosses its neighbour inside the first stretch validates (DEMONSTRATED)

`crates/profile/src/meeting.rs:91-101` (`shared_at`), `:150` and `:167`.

**Input**, at ε = 1e-9:

- The ellipse is about the origin, u = 2 along x, v = 1. The arc runs from
  phase −0.1 to phase 0.7, which is the joint.
- A line leaves the joint, 0.8 m long. It passes through the point of the
  ellipse one chord back, where the chord is chosen so that the arc bows 0.5ε
  from it. That point is 8.2e-5 m from the joint.
- A line closes the loop.

**What happened.** `Ok` at `f64` and at `Interval`. The line crosses the arc
8.2e-5 m from the joint and ends about 4e8 ε past it. The reader answers

    Ok(Meetings { shared: None, points: [Meeting { on_a: End(Stop), on_b: End(Start), kind: AtEnd }] })

which says nothing of the crossing. `shared_at` tells the meeting by its ends'
names and drops it.

**How common it is** (`e2_fold_population`). Each loop is an arc and a leg that
folds back and crosses it again, with the hollow between them under ε. The
table gives how many validate.

| The leg on an ellipse arc | ε 1e-6 | ε 1e-9 | ε 1.37e-12 (f64 / Interval) |
|---|---|---|---|
| a line | 204 of 551 | 204 of 551 | 204 / 189 |
| a circle arc | 96 of about 502 | 97 at `f64`, 96 at `Interval` | 95 / 69 |
| an ellipse arc | 0 of about 530 | 0 of 534 | 0 / 0 |

The same folds on a circle's arc, which `seg` reads: 0 of 405 at
1e-9. They refuse as a crossing (91) or as `TangentialContact` (314). So an ellipse arc is accepted where a circle
arc is refused today.

**How far out it reaches.** At ε 1e-6 the furthest was a line crossing
4.2e-2 m from the joint and running 3.2e6 ε (3.2 m) past. The arc: centre the
origin, u = 40.5967, v = 126.2923, phase −0.7 to 0. The line runs from
(40.596697196059, 0) to (40.59405284631249, −49.99999993). At ε 1e-9 the
furthest was 1.3e-3 m.

**Other shapes of it.**

- An ellipse arc and a circle arc in a cusp that cross again: 4, 6 and 5 of the
  cases that I drew validate at the three ε (`e2_curves_that_cross_again`).
- A loop of two arcs that cross near one of their two vertices: 4 of 6 poses at
  a hollow of 0.1ε. At 0.5ε and 0.9ε they were undecided.
- Four-segment loops whose folded leg ends clear past the crossing: 32 of 48
  (`e2_folded_legs_and_two_segment_loops`).

Neither the direction nor the starting vertex matters.

**Whose fault it is.**

- *The reader (PR 10462), named apart.* It joins a whole stretch at a shared end
  into one `AtEnd` meeting (`joined_to_ends`, `run_joins`,
  `crates/geom-brep/src/curve_pair.rs:1382`, `:1465`) and does not say that the
  curves change sides in it. C5 ("Two curves",
  `crates/geom-brep/README.md`) says that whether the curves cross "is decided
  once, with the meeting", and that where no reading decides it "the meeting
  says so".
- *This PR.* It excuses the meeting without asking, and states that this is safe.
  The body says of its limits, "Each of these is a refusal; none lets a wrong
  profile pass", and does not list this one.

**Is it known?** The tracker on `ovoid/seg-differential` has a P0 row for it,
`a-meeting-does-not-say-how-far-its-stretch-runs`, and there the row for the
rest of the pairs excuses a shared end "only where it is a point, or a run in
which the two do not change sides". This PR's tree has neither, and its copy of
that row still says plainly "excused".

**Damage today.** No verb draws an ellipse arc and no sweep takes one, so the
damage stops at a `ValidatedProfile` that is false. `ellipse_to` and the
spheroid's mint are the next units, and they read that value.

## MINOR

- **m1. The row for a crossing at a whole ellipse's vertex does not test one**
  (DEMONSTRATED). `crates/profile/tests/ellipse_pairs.rs:318`,
  `a_crossing_at_a_whole_ellipses_vertex_is_a_crossing`. `whole` stores the
  vertex at phase 0.3 (`:86`), and the row's crossings are at (2, 0), phase 0.
  Its comment "The circle's own vertex is the ellipse's too" is false. Of the
  three cases only the circle's own seam is tested. My mutant that keeps a whole
  ellipse's ends (`meeting.rs:83`, `g.full_turn` → `false`) stays green. With
  the vertex moved to phase 0 the row passes at the head and that mutant goes
  red in four rows, so the code is right and the row is not. The body counts
  this row as catching a mutant.
- **m2. The kind that "no drawing I tried reaches" is reached** (DEMONSTRATED).
  `PairUnread::Kind` (`meeting.rs:24`, `:156-158`). M1's loop with a hollow of
  12ε, 20ε or 50ε gives `MeetingUnread { why: Kind }`; at 200ε it is a crossing.
  Dropping the arm stays green, and it is what refuses these self-crossing
  loops, so it needs a row.
- **m3. No row asks about neighbours that meet again** (DEMONSTRATED by M1).
  Every adjacent pair in `ellipse_pairs.rs` is sound but
  `two_ellipse_arcs_a_hair_apart_do_not_validate`, which asserts only `is_err()`.
- **m4. `seg`'s module header is stale** (BY-INSPECTION).
  `crates/profile/src/seg.rs:25-28`: "*Not yet*: a pair with an ellipse arc in
  it, and a ray against one, are read by neither; each answers that it is
  unbuilt". Pairs are read now, and the link is to this unit's own row.
- **m5. The containment recourse is stale** (BY-INSPECTION, text seen in a run).
  `crates/profile/src/validate.rs:1066-1068`: "use an ellipse only as a whole
  loop, alone in its profile". An ellipse arc in a loop with other segments now
  validates, so this sends an author away from a drawing that works.
- **m6. The cost is multiplied, and nothing schedules it** (measured, and
  BY-INSPECTION for the multiplication). My release build agrees with the body:
  161 ms at `Sym<Interval>` for a bud with an ellipse belly, 3.4 ms with a
  circle. In one symbolic session the circle's second validation costs 0.4 ms
  after 2.9, and the ellipse's costs 158 ms after 135, so nothing is reused.
  `wire_profile` calls `lane_profile`
  (`crates/editor-core/src/eval/wire.rs:2410`, `:2442`), which validates at the
  lane's scalar wherever the profile node runs. The drive serves a node that an
  earlier leaf already holds, and runs one whose inputs the leaf splits. The
  leaf limit is 65,536 (`drive.rs:163`), which at 150 ms is about 2.7 hours. The
  body gives the price of one validation, says nothing of the multiple, and I
  found no row. No document can reach it today.

## NOTE

- **n1.** `validate.rs:47-50` (module doc, step 3) says that an adjacent pair is
  read beyond its vertex, "at a tangent cusp, by its far ends". That is `seg`'s
  way, and is not so for a pair with an ellipse. The `judge_opposite` doc
  (`:2719-2721`), "it reads every end of each against the other, and how the two
  run between them", is false in M1's case. BY-INSPECTION.
- **n2.** The body names "a width on a range" as what stops at the landing check.
  **A whole shape that slides along y by 1e-9 or more stops there too**. So does
  a circle's (`ArcLanding`), so the behaviour is not new and only the sentence is
  narrow. DEMONSTRATED.
- **n3.** Five more of my mutants of `meeting.rs` stay green: `shared_at` with
  the `shared` test removed, and with one span's end being enough;
  `beside_shared` always false, and always true; and a crossing excused where it
  stands beside a shared vertex. The first seems equivalent for a loop, since a
  second pass through a vertex also has a stop on a stop. I did not prove any of
  them equivalent. DEMONSTRATED.
- **n4.** `an_arc_round_a_sharp_end_is_no_line` had its third vertex moved from
  (−2, 0) to (0, −2), and the body does not say so. The old table validates at
  ε 1e-9 and 1.37e-12 and escalates at a joint's turn at 1e-6, so the move is
  harmless. DEMONSTRATED.
- **n5.** `a_sound_arc_is_never_called_inconsistent`
  (`ellipse_segment.rs:553`, `:587`) lets a sound arc be undecided up to a bow of
  20ε. The body says "about 12ε". BY-INSPECTION.
- **n6.** The body's table row "a meeting at a shared vertex is told by the ends'
  names, not by a distance" is true of `End`–`End`. A `Touch` beside a shared
  vertex is still discounted by distance (`Gate::ContactAtSharedVertex`,
  `judge_pair`). BY-INSPECTION.
- **n7.** At 1.37e-12 and `Interval`, about 40% of the named sound shapes at
  100 m refuse, mostly at `Gate::EllipseLanding`, which is the base's. None is a
  false verdict. DEMONSTRATED.
- **n8.** An ellipse × ellipse fold that crosses twice can refuse as
  `TangentialContact`. That is the right outcome under the wrong name.
  DEMONSTRATED.

## Each claim

| # | Answer | What I ran |
|---|---|---|
| 1 No crossing, touch or overlap validates | **Broken, by M1 only** | Judged by distances computed outside the kernel: about 2,300 placed pairs of loops over the three ε and about 2,600 random loops, about 30% of those also at `Interval`, 0.5 mm to 50 m, some 1 km off. None wrong. |
| 2 A shared-vertex meeting is excused only where that is all it is | **Broken: M1** | The populations above; the reader's own answer printed. |
| 3 Sound profiles validate | Held | 14 shapes × 1 mm, 1 m, 100 m × origin, 1 km × two turns × both ways, three ε. All `Ok` at 1e-9. At 1e-6 one escalates, whose gap is 10ε. For 1.37e-12 see n7. |
| 4 Decided outranks refused, and is never false | Held | No clear loop above got a verdict of crossing, touch or overlap. The mutant that ignores what was found goes red. |
| 5 The new refusals are treated as undecided | Held for the code that I read; not run | `drive.rs` bisects on any refused profile. `validate.rs:2229` is the only special reader of `Escalated`, and no pair reaches it. Python's tags are updated. Search found no special reader in the viewer or the lint. The recourses are sensible, but I did not try each as a way out. |
| 6 Boxed vertices | Held, up to n2 | Height, width and slide, 1e-13 to 0.1, beside a circle's slide and width. |
| 7 No `NearFullArc` needed | Held | Gaps 11ε to 1e6ε, 5 phases, 3 ellipses, both senses. A loop cut through the arc never validates. |
| 8 Joints read the ellipse's own tangent and arm | Held | Smooth, cusp, and turned by 1e-3, 1e-6 and 1e-8 rad, onto a line, a circle and an ellipse, beside a circle's. |
| 9 Lines and circle arcs did not move | Held | 20,000 loops at ε 1e-6 and 1e-9, on the base and on the head. Digests of every answer, its text, and 1.17 million logged decisions are identical. |
| 10 The `Sym<Dual64>` narrowing | Held, read only | No production caller and no page that promises it. |
| 11 Costs | The single costs held; **the multiple is not stated: m6** | Release build, three scalars, twice in one session. I did not time a drive or the two whole ellipses. |
| 12 The lowering is exact | Held | 3,000 pairs with the ellipse stored four ways, run both ways: all answer alike. Vertices verbatim, read. |
| 13 The rows can go red | Partly: m1, m2, m3 | 20 mutants: 12 red, 7 green, 1 did not compile. |
| 14 Spec differences | Two are not in the body | Below. |

**The seven green mutants of claim 13**: the five in n3, a meeting of undecided
kind dropped (m2), and a whole ellipse keeping its ends (m1). The two that the
author names are among them.

## Spec deviations

**In the body, and sound:**

- `MeetingUndecided` in place of `Escalated`.
- A decided crossing answers ahead of the rest.
- No `NearFullArc` for an ellipse arc.
- Containment stays unbuilt. Its row exists. m5 is its text.
- `Sym<Dual64>` validates nothing.

**Not in the body:**

- **The lowering.** The row asks for one function from a profile's `Segment` to
  `geom_brep::SketchSegment`, and says "The differential uses the same one". The
  PR lowers the classified `Seg` to `SketchSpan` in a function private to
  `profile` (`meeting.rs:69`). A differential outside the crate cannot call it.
  It may well be the better function, but the row's reason for it is not met.
- **The rejection rows.** The row asks for "near-concentric ellipse × circle" at
  every lane scalar. No row is near-concentric; the nearest is a circle on the
  same centre with half the radius (`ellipse_pairs.rs`, `others`). The shallow
  crossings and all loops of neighbours but the bud run at `f64` and `Interval`
  only.

**Not in the row, and not in the body:** M1, a limit that does let a wrong
profile pass.

## Rubric

- **Idiom and structure: 4.** One dispatch and one mapping, both small and easy
  to read. Marked down for the arms that a convention keeps unreachable.
- **Test quality: 3.** Good rows at three scalars, and most mutants go red. The
  one shape that breaks is not tried, and one row does not test its own name.
- **Honesty of docs and comments: 3.** The costs and choices are stated plainly
  and mine agree. "None lets a wrong profile pass" is false, and two texts are
  stale.

## Style

Questions exercised: Q1 to Q7. For Q8 I gathered only what the others turned up.
The ones that matter most are marked **(first)**.

- **(first) Q5, `sure`.** `meeting.rs:122-124`: "A meeting at a shared vertex is
  every loop's, so it answers nothing". This is the assumption under M1, written
  as a fact. The reader's `AtEnd` stands for a whole stretch, and the comment
  treats it as a point. *The class: a caller that reads a kind as more than the
  reader promised.*
- **(first) Q3, `sure`.** `ellipse_pairs.rs:86` and `:318`. A helper fixes the
  stored vertex at phase 0.3, out of sight of the row whose premise is where the
  vertex is. See m1. *The class: a premise that a helper decides and no
  assertion checks.*
- **(first) Q4, `sure`.** `seg.rs:25-28` and `validate.rs:1066-1068` both state
  what this PR ended. The body sweeps the tag `EllipsePairUnbuilt`, and that
  pattern cannot match prose that says "unbuilt" or "only as a whole loop".
- **Q1, `sure`.** `crates/geom-brep/src/curve_pair/meridian_rows.rs:38` and
  `ellipse_pairs.rs:410` each build the bud's and the lantern's meridian from
  the same dimensions. Each can drift from the lily and from the other.
- **Q1, `likely`.** `meeting::PairUnread` (`meeting.rs:19`, `:183`) is close to `MeetFault`'s own kinds,
  and `refused` turns one into the other. A new kind in the reader needs a
  choice here, which the exhaustive match does at least force.
- **Q1, `sure`, disclosed.** Two readers of a pair stand side by side
  (`seg.rs`, `on_the_planar_reader`). The row
  that ends it exists.
- **Q7, `sure`.** `ellipse_pair_reached()` (`seg.rs:3308`) is a panic in three
  matches (`:2284`, `:3318`, `:3393`). Only `on_the_planar_reader` being asked
  first keeps them unreachable. The convention is stated and no type holds it.
- **Q7, `likely`.** `pair_contacts` (`seg.rs:2266`) takes `shared: &[SharedEnds]` and then makes
  `one` from it for the line pair. Two shapes of one fact travel through one
  function, and the `_ => None` quietly drops the two-vertex case.
- **Q7, `likely`.** `contacts` rebuilds a `Meetings` out of a refusal's three
  fields (`meeting.rs:131-141`) to share the loop below. A field added to
  `Meetings` has to be carried by hand.
- **Q2, `likely`.** `meeting.rs:147`: "`beside` is empty: no line or conic meets
  itself". A field that would carry a meeting is ignored on the word of a
  comment. An assertion would say the same and could fail.
- **Q7, `likely`.** Contacts are judged in two places. `contacts` (`meeting.rs:164-172`) drops, returns
  early or passes on, and `judge_pair` (`validate.rs:2680-2701`) then discounts what is left by distance.
  To learn when a touch beside a joint refuses, I had to read both.
- **Q7, `unsure`.** `beside_shared` (`meeting.rs:105`) always true or always false changes no row.
  I could not tell which outcome it is there to change, beyond which refusal is
  named.
- **Q7, `unsure`.** `impl PairRefusal { fn predicate }` sits in `meeting.rs:195`
  under `cfg(test)`, for a type and tests that are `seg`'s.
- **Q3, `sure`.** `two_ellipse_arcs_a_hair_apart_do_not_validate`
  (`ellipse_pairs.rs:465`) asserts
  `is_err()`. Any refusal passes, one from an earlier check included.
- **Q3, `likely`.** `a_shallow_crossing_is_never_clear` (`ellipse_pairs.rs:346`) ends in
  `assert!(unread > 0)`. It goes red when the reader improves, and it does not
  bound how much is left unread.
- **Q6, `likely`.** Containment is scheduled. The cost at `Sym<Interval>` (m6)
  and the shallow crossings that stay undecided past 10⁴ε at `Interval` are
  measured and disclosed, and I found no row for either.

## What I executed, and what I did not

**Ran**, dev build unless said:

- `profile`'s suite at the unmutated head: 922 passed and 2 skipped at each of
  ε 1e-6, 1e-9 and 1.37e-12, the rows over symbols included.
- All the probes named above. The costs in release.
- 20 mutants against 127 rows chosen by name (ellipse, meeting, rejection,
  one-segment, boxed and thin-loop rows), and not against the whole suite.
- m1's mutant again, with the vertex moved.
- The base-against-head comparison of claim 9, with `probe` on.

**Did not run:** the suites of `geom-brep`, `topo`, `sweep`, `editor-core`,
`pncad` and the viewer; clippy, the gates and the doc gate; hosted CI, of which
the body says that there is none; a drive over an ellipse, which no document can
hold; claim 9 at ε 1.37e-12; M1 at `Sym<Interval>`; and the body's build times.

**Lane isolation.** I read no other `ovoid/review-*` or `analysis/*` branch and
no comment on the PR. I did read `ovoid/seg-differential`, which holds the P0
row cited in M1.
