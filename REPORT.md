# Review of PR 10381 (head 042c89c69), reviewer r1

**Verdict: NOT-MERGEABLE-AS-IS.** The picked loop, its sense and the volumes held at every pose
I tried. But a drilled rod whose own seam stands just outside the hole now shells into a body that
is broken (an edge runs through the hole) and that validation passes. Before this PR a shell with
such an edge refused. Second to that, thin walls refuse falsely and often.

Everything below was run at opt level 1. "Pose" is R/r in mm, `t` the wall, `b` the azimuth of the
run's seam, `s` the turn of the branch's seams. Probes: `crates/sweep/tests/review_10381.rs`
(`review_10381 <filter>`). Mutants are named by `REVIEW_MUTANT` in the two topo files on this branch.

## MAJOR

**M1. A shell of a cross-drilled rod can return an invalid body, silently.** `replace_face.rs`,
`solve_corners`/`derive_edge` through `topo::shell`. DEMONSTRATED, sure.
- Rod R 10 mm, 60 mm long, less a through hole r 6 mm at 90°, `t` = 1 mm, `b` = 38, 40, 40.1, 43,
  45, 47 degrees: `shell` answers Ok, `validate_geometric` Ok, and the volume is right to 2e-12.
- The run's seam starts outside the hole (R·sin b > r) and is an edge from cap to cap. On the
  inset walls (R−t)·sin b < r+t, so the seam line crosses the hole's tunnel. No corner or edge joins
  the two, so nothing notices, and the edge is carried straight through the hole. I sampled each
  output edge against the exact solid. At b = 40.1° one stands 0.20 mm off every wall of the solid;
  b = 30, 35, 53, 60 and 90 give no such edge.
- The consequence is visible: `mesh::tessellate` refuses that body (`Triangulation`). At `b` = 0 the
  same solid meshes and passes `check_mesh`.
- At `b` = 50° (and R 10, r 7.9, b 1.3 rad) the finish does catch it: "a solid holds 2 separate
  pieces of material … this is a kernel defect or a damaged file; report it". So the door built a
  wrong cavity there too.
- With a square hole of the same half width (plane walls, closed forms) the finish refuses the same
  crossing ("a loop … lies outside the region another of its loops bounds"). So the silent
  answer comes with the marched loops this PR admits.
- It is not a rare pose: for 10/6 at 1 mm the bad azimuths are 36.9° to 51.1°, about 16% of a turn.
- The volume test cannot see it, and all of the PR's rows are unions with a volume and
  `validate_geometric`. A union of two rods cannot reach it: the inset moves a seam by at most `t`, and the other wall shrinks
  away from it by `t`. A concave marched edge can. No row or body text names it:
  `a-shell-that-slides-one-seam-past-another-refuses` covers only two vertices already on the loop.

## MINOR

**m1. `inside_its_reading` refuses valid thin-walled bodies.** `replace_face.rs`,
`MovedEdgeOffRegion { OffItsReading }`. DEMONSTRATED, sure.
- 112 poses of the PR's own 10/6 tee (16 seam turns, 7 walls from 0.05 to 0.7 mm): 15 refuse, 14 of
  them among the 32 at 0.2 and 0.3 mm (44%). At `s` 1.1, `b` 0.4 it refuses at 1 µm, 10 µm and 0.1 mm.
  Also at 1 mm on drilled rods (r 7.9 and 7.99), and at 0.2 mm on rods laid across each other.
- None of these moves a seam past anything (checked in closed form for each).
- The refusal is false. With the check removed (mutant 24) the 10/6 tee at 0.1 mm shells to a
  relative 2.3e-11, and the laid-across pair at 0.2 mm to 4.7e-12.
- Cause (likely): the finished edge's cover is looser than the old edge's (margin −0.57 mm of a
  6.96 mm ball), and the slack `moved_region` adds is only 2 × the slide, so it vanishes with `t`.
  The `region_width` ladder widens for a cut in the band, and never for this.
- The body's table and "What still refuses" do not list it, and the text says "There is no way
  through yet". It needs a fix or a row.

**m2. The refusal at a scalar with no march gives a false recourse.** `ReplaceFaceError`'s text for
`NurbsLaneUnsupported`: "offset the body at a certifying scalar". DEMONSTRATED, sure. The two-cone tube
of `verbs_offd` at `Interval`, one cone moved by 0.05: "the interval scalar this run uses cannot trace
one … Recourse: offset the body at a certifying scalar". `Interval` is the certifying scalar, and
`ssi_lane()` is `None` there. The way through is `f64`.

**m3. Four pieces that nothing holds.** DEMONSTRATED, sure; table under claim 9. The slide bound
(also with the bound at 1, not 2), the tie refusal, `node_near`, and the filter that drops components
running against the edge all come out with every row green. `place_on_pair`'s foot is held by no
committed row either, though it is needed: without it (mutant 18) an intersection or a difference of
two rods laid across each other (R 10, r 6, axes 12 apart) refuses. That is the row to add.

**m4. The `carried_alike` fix is unreachable.** DEMONSTRATED and by inspection, sure.
`plan_between_moved` passes `EdgeCurve::carrier()`, which is documented to answer a periodic cubic's
*clamped view* (`certify.rs`), so `old` is never `Periodic`: 0 of 2,530 traced reads. The body's "two
were wrong for a periodic one and are fixed" is not so for this one, and head commit 042c89c69 changes
no behaviour.

**m5. The filed cause of the mitre refusal is wrong, and the real one is simple.** See claim 10.
DEMONSTRATED, sure. The row `the-shell-of-two-mitred-half-rods-…` says "that reason does not carry over".
It does.

**m6. `the-offset-lane-marches-a-section-once-per-edge` states a false cost.** "A shell moves the walls
one chart at a time, so each loop is marched again when the second wall moves." `shell.rs` moves every
chart at once (`offset_surfaces_together_staged`), and the trace shows each edge read once. BY-INSPECTION
and traced, sure.

## NOTE

- **n1.** A run seam that *leaves* the loop also refuses, and the filed row names only seams that pass each
  other. Tee 10/6, b 0.4, t 5 mm: `NoRoot`. A 4 mm rod on a ball, 1 mm: "two edges move one corner … to
  points 0.0164 m apart", since the Newton root ran to the ball's far side. Safe, but the text
  misleads. DEMONSTRATED, sure (the ball's cause by hand calculation).
- **n2.** A drilled rod at 25°, 3 mm hole, t 2.5 mm, seams 0 refuses `VertexDisagreement` 4.7 mm with no seam
  sliding. I did not find the cause. DEMONSTRATED; likely a false refusal, in an extreme pose.
- **n3.** A wall within 0.1 µm of the branch's radius refuses with a raw certificate reading ("limb 3
  (uniqueness tube) … enclosure [−2.25e6, 2.25e6]"). Safe, and says nothing to do.
- **n4.** `feet_of_span` can put the edge's end the wrong way round. In 8 finished seeds of `follow` (random
  rod pairs, the two walls moved by *unequal* amounts), 9 of 698 judged picks had `over` running backwards. The
  moves there are large, and many change the loop's topology. In the door `turned_over` then refuses, but as
  "a wall … reaches the far end of an edge", which is untrue there. DEMONSTRATED at the unit, likely.

## Claims

1. **Held in the door; fell for the function taken alone.** The pick was right in every shell I
   built (below). Drilled rods whose inset flips which wall is the thicker (r 8 to 9.5, five seam poses each)
   all refused. Following the section point by point as the walls move, independent of the picker, over
   random pairs with unequal moves: 688 right and 10 wrong. Nine of the wrong ones are n4's backward span. The
   tenth (R 1, r 0.4496, angle 1.2945, moved −0.3154 and +0.3747) put a short edge on another loop, in a move
   that flips which wall is the thicker. In a whole body the other edges or corners refuse, by argument only.
   On 2: over 2,568 passing reads gap/slide had median 0.68, 99% 1.16, most 1.28. To first order the gap
   cannot exceed 1. So 2 is ample and 1 is not enough in general, but no row needs either.
2. **Held (by inspection).** `inside_its_reading` holds the *cover* of the whole finished span, not samples,
   inside the ball of the width that answered (`read_over` comes out of the ladder with the section).
   It is too strict, not too weak (m1).
3. **Held where reached.** The foot is reached by rods laid across each other, whose volumes are right. The
   node is right in the equal tee. Two such corners on one edge: not reached. The Boolean refuses
   to make a loop that no seam crosses, so I could not build a loop with nothing else on it.
4. **Held.** Prism, turned over, three-seamed, revolved and mirrored rods, as branch, run, both and
   through; bodies moved before and after the union, up to 1 km out; a branch glued from two; a
   tee chopped afterwards; a twig standing on the branch's own seam. All right to 2e-11 or better.
5. **Not as framed.** `carried_alike`: unreachable (m4). `edge_crossings`: 21 traced reads, none periodic;
   no input found, and skipping is harmless. A third reader: `plan_reanchors`' `Curve3::Periodic(_)` arm answers
   `NurbsLaneUnsupported` at `f64`, whose text would be false, but it too reads `carrier()` and is dead.
   At the wrap: `net_about` centred on the seed is needed (mutant 14, 6 rows red). The "whole turn from one vertex"
   arm of `read_ends` is held by no row, and two poses of one-vertex edges pass without it.
6. **Held for unions.** 526 runs over 507 distinct poses: 413 shelled, all at the reference volume (integrals
   over the thin rod's disc, or the union of inset operands for cones and balls; mostly 1e-10 relative or better, worst 3e-8), 113 refused, none with a wrong
   volume. Angles 30° to 80°, ratios 1:1.01 to 1:20, walls 1 µm to 5.99 mm of 6, scales 100 to 0.01,
   every choice of one, two and three open ends. The claim fell on "builds a right body or refuses with a true
   sentence": M1, m1, m2.
7. **Held.** Operands swapped: the tee and a 60° tee shell alike; a swapped cross refuses, its seams do pass. One wall at a time
   through `replace_faces_offset`, run first and branch first: 2.203529732556e-5 and …554e-5 against
   2.203529732550e-5. A shell itself has no "first" wall.
8. **Held.** By hand: on x = ½, y² = 1.05² − ¼ = 0.8525, z = √(1 − 0.8525) = 0.38406, gap 0.11594. The
   `verbs_offd` pair: 0.8 + 0.05·√(13/9) − 2z/3 = 0.75 − z/2 gives z = 0.66056, below the top at 0.7,
   and rim radius 0.4197. The row's frusta follow.
9. **Fell for several parts.** Rows run: `shell_pipe_tee`, `verbs_offd`, the mitre row, `shell_rounded_box`,
   `shell_general_door`, `shell_curved_mouth`, `pole_ball_shells`, `offset_restates…` (60 rows, ε 1e-9). The
   `pose_reach_rows` ran as plain functions, for the mutants marked *.

| mutant | red |
|---|---|
| turn test off* | 6 tee/cone/ball rows, 1 pose row |
| slide bound off*; at 1; at ½* | none; none; 9 rows |
| `BranchesPart` off*; middle point only* | the pose row `an_edge_no_one_loop_continues_refuses` |
| tie served as a pick* | none |
| filter for components running against the edge off* | none |
| run back not applied* | 5 rows, 1 pose row |
| `SPAN_STEPS` 1* | 2 rows |
| one width only | none at 1e-9; 3 of 7 tee rows at 1e-6 |
| `place_on_pair` off | the equal tee (its node) |
| node read as a foot | none |
| strut not moved; refused; other end moved | 6; 7; 6 rows |
| `turned_over` off | its own row |
| containment off* | 2 older pose rows |
| `net_about` at the base span | 6 rows |
| whole turn, `carried_alike`, `edge_crossings`, scalar refusal | none |
| `corner_of_root` `marched` off | the mitre row |

10. **Mitre: safe, and the cause is found.** The corner (½, √¾, ½) lies on four surfaces: both walls, the
    mitre plane z = x and the cap. Inset, the plane is z = x + √2·t, parallel to the ellipse's plane, and the
    cap is x = ½ + t. No point is on all four. The gap is the distance from cap ∩ plane ∩ wall,
    (½+t, √((1−t)² − (½+t)²), ½+t+√2t), to plane ∩ both walls, (−t/√2, √((1−t)² − t²/2), t/√2).
    That gives 0.84606 at t = 0.05 and 0.97517 at t = 0.1; the shell reported 0.846060065 and 0.975172533. It is
    the changed row's own reason. A true shell needs a new edge there, so the refusal is right and hides no silent
    defect. Scalars: safe, with a false recourse (m2).

## Deviations

- Silent: thin-wall refusals (m1); concave (drilled) pairs, which the PR enables and neither shows nor rules out (M1).
- Reported but wrong: the reach of the `carried_alike` fix (m4), the mitre's cause (m5), the per-chart cost (m6).
- Reported and right: no mutants made, no row for the two periodic fixes, the refused seam slide, the 1e-6 need
  for wider balls.

## Rubric

- Idiom and structure: **4**. One carry, no kind lists in the picker, typed verdicts; but coupled constants and
  a crowded `derive_edge`.
- Test quality: **2**. Good independent volumes, but volume and validity cannot see M1, and five parts are unheld.
- Doc and comment honesty: **3**. Careful, with several statements false on this head (m2, m4, m5, m6, S1).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part (I did not read all of `replace_face.rs`). **Bold** matters most.

- **S1 (Q4). `shell.rs` still says that a shell marches nothing.** The module docs ("No SSI runs, and that is
  pinned structurally", "the marching stack is reached only through that machinery") and `verbs_shell.rs`
  (`VALIDATOR_SHARED`'s comment) rest on a premise this PR removes: the shell now reaches the general
  rung's march through the offset door, not the boolean. The pin runs on a block, so it stays green. Sure.
- **S2 (Q1, Q2). The slide and its factor are written twice.** `(|r_a| + |r_b|) / sin θ` and the 2 stand in
  `offset_derive::continuing_at` (`SLIDE_REACH`) and in `replace_face::moved_region` (`T::from_f64(2.0) * slide`).
  `SLIDE_REACH`'s comment says it *is* the other's inflation. Nothing makes them agree, and one is read at three
  points, the other at the middle. Sure.
- **S3 (Q3). The tests check numbers that this defect does not move.** Volume by signed integration is blind to an
  edge in the wrong place. Any offset row judged so shares it; I would look at the other shell suites. Sure.
- **S4 (Q3).** `an_edge_no_one_loop_continues_refuses` accepts `BranchesTied | BranchesPart` for its tie, and only
  `is_err()` for the pair moved clear, which is why the tie and slide mutants live. Its name promises more. Sure.
- S5 (Q1). `region_width(k)` has a catch-all `_ => 3.0` beside `REGION_WIDTHS = 4`: one list held as a count and a
  match. An array would be both. Sure.
- S6 (Q7). `solve_corners` infers `marched` from "derived, and both sides analytic", though `Sectioned::over`
  already says so and is dropped in `derive_edge`. The comment carries the inference. Likely.
- S7 (Q7). `derive_edge` now holds two closures, a ladder, and three tuple destructurings, and rustfmt has given up on
  the `posed` closure (its body is indented as before the wrap). `cargo fmt` passing does not show that. Sure.
- S8 (Q1). `node_near`, `continuing_at` and `nearest` each repeat the same `argmin_decided` ending, with three
  wordings of the same `unreachable!`. Sure.
- S9 (Q5). `continuing_at` returns `SectionVerdict::Unsupported` with "the section crosses the old edge" where the
  best candidate's cosine is only not positive. Unsure that it is ever reached.
- S10 (Q2). `region_width`'s "The widest holds the whole loop of an edge that is a third of it or more" is stated as a
  fact and nothing checks it. I did not falsify it. Unsure.
- S11 (Q6). The nextest comment lists timings measured "four at a time" on one box, the slowest 154 s. No register
  takes them again; harmless, but the list is long. Unsure.

## Executed

- 507 shell poses, 24 mutants over 60 sweep rows, 13 of them over the 21 pose rows too; the tee rows at ε = 1e-6 with one
  width and four; an `Interval` offset; mesh and cuts after a shell.
- Not executed: ε = 1e-12; the topo library's own test binary (its build was killed for memory, so I ran
  `pose_reach_rows` as functions); the rest of the sweep, topo and dependents' suites; `main` itself at M1's pose
  (that it refused is from the PR body and the code: `section_closed` answers `GeneralRung`); the equal-radius seam
  sweep (one pose from the PR's rows only); a two-corner pair of feet on one edge.
- No other review's branch, log or transcript was opened. I saw the other reviewer's process lines in `ps`.
- 2026-12-24, 06:00 to 07:30 UTC. Tokens: input 176, output 94233, cache write 311029, cache read 22213454 (up to the writing of this file).
