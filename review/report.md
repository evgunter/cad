# Review of PR 10332, the kind on a meeting

Frozen head `108c4161cf147e606cc03beba43d2609d3cfd06a`, against merge base
`0e1abbc94e`. Every `file:line` below is at the frozen head. My probes and
mutants are on this branch only, in the commit before this report.

## Verdict: NOT-MERGEABLE-AS-IS

1 MAJOR, 6 MINOR, 6 NOTE.

The kind itself holds up. I could not make a touch in the band read
`Crossing`, and on conics I found
one wrong `Crossing`, on a degenerate shape, and no wrong `Touch`. What fails is one reader of the
touch's arc. On a small arc, `touch_shares` calls a kiss shared material where
main answers rightly, and the census then says `SameSideInterference` and
drops the contact. That is the wrong answer without a word that this row
exists to remove.

## MAJOR

### M1. On a curve of radius under about 20ε, a kiss reads as shared material (a regression). DEMONSTRATED

`crates/topo/src/census.rs:2686-2744` (`touch_shares`), with
`crates/geom-brep/src/curve_pair/kind.rs:91` (`arc_level`).

The arc's ends stand where the curves are 20ε apart (twice the escalation),
whatever size the curves are. On a circle of radius `r` below about 20ε, that
place is round the circle's side, where its inward normal has turned away from
the touch. `touch_shares` takes the sign of `w` along that turned normal, and
reads a kiss as one edge running in the other's face.

**Input** (`w9_whole_census_of_a_kiss`): `census::arc_interiors`' frame and
`add_piece`. The upper half circle of radius `r₁` about `c`, and the lower half
circle of radius `r₂` about `c + (r₁ + r₂)·v`, each closed by its diameter.
They touch from outside and share no material. The whole census runs with
`RegionLane::certified()`, the lane that `validate_pseudomanifold` hands it.
"Main" is main's reading (the cones at the point), run in the same binary
through a switch.

| `r₁`; `r₂ = r₁` and `1.7·r₁` | This PR | Main's reading |
|---|---|---|
| 12ε, 14ε | **`SameSideInterference` alone. The `UnrecordedContact` is gone** | `UnrecordedContact`, and three typed `CensusUndecidable` |
| 17ε to 1000ε | as main | the same four |

The answers are the same at ε = 1e-4, 1e-6 and 1e-9. At ε = 1e-4 the arcs have
radii of 1.2 and 1.4 mm.

**One level down** (`w9_a_kiss_of_a_small_arc`), two equal arcs of radius
10.5ε, 12ε and 15ε at ε = 1e-4:

- `in_overlap_closure` gives `Some(true)` with no error, and
  `face_interiors_meet` gives `Ok(true)`. Main's reading gives `Some(false)`,
  right at every size.
- With the pair confirmed, pass 5′ reports **nothing**: the contact is dropped
  in silence.

Around it, on the same probe:

- **About 19.7ε to 21ε, the small arc first against a unit arc: a finding
  vanishes with no error.** The edges read Zero apart along the normal at an
  arc's end, so line 2738 returns `ConesUnread::Escalated` with nothing pushed.
  `in_overlap_closure` (line 2490) takes `Escalated` as already reported and
  returns `None`, and pass 5′ then reports nothing. The function's own doc
  (line 2680) records that this case pushes nothing.
- **About 15ε to 40ε:** some pairs escalate, by name, where main answered.
- **From 100ε up:** right everywhere I ran.

It is not only circles. The arc of a touch on an ellipse of 1.26 cm by 1.13 mm
at ε = 1e-4 also ends past the ellipse's side. For that shape I looked at the
arc only, and did not run the side reading.

Two sentences that this PR adds are false for the same reason: the audit row's
"a length of twice the band's escalation by the arc's construction, so its
sign is definite" (`docs/predicate-dimension-audit.md:708`), and `kind.rs:52-60`,
"Whatever the arc could straddle is asked here".

## MINOR

### m1. A fourth residue, in a function that the PR lists as fixed. DEMONSTRATED

`crates/topo/src/census.rs:15925-15932`, in `shared_interior_witness`.

Beside its `Pair` probes, which this PR mends, the search probes the **plain
midpoint of every edge** and reads the cones there (`WitnessProbe::At`, then
`meets_at`). Where that midpoint lies inside a touch's arc and off the
extremum, a kiss reads as shared interior.

Input (`w9_a_kiss_near_an_arcs_middle`): the unit arc over `(0.3, π − 0.4)`,
and an `r = 0.4` arc kissing it from outside, turned so that its middle stands
a gap `z` off the unit circle.

| `z` | `face_interiors_meet` | whole census |
|---|---|---|
| 0 | `Ok(false)` | `UnrecordedContact`, three `CensusUndecidable` |
| 0.1ε, 0.9ε | **`Ok(true)`** | **`SameSideInterference`**, `UnrecordedContact` |
| 30ε and more (census at 50ε) | `Ok(false)` | as at 0 |

`z` = 0.01ε and 0.5ε also give `Ok(true)`. Either order and either side agree,
and the census answers are the same at ε 1e-4, 1e-6 and 1e-9.

The code is unchanged from main, so this is no regression, and it does not
block on its own. But it is at ordinary sizes and reaches the census's verdict,
and the body says "Three places near it stay open, all filed". The filed row on
midpoints names `arc_interiors_meet` and `piece_witness`, where another cut
must be close by. Here no other cut is needed. The vertex row beside it has the
same effect and is P0.

### m2. A touch's arc can be given a turn away from its touch. DEMONSTRATED

`crates/geom-brep/src/curve_pair/pose.rs:1927-1934` (`line_conic`).

A unit circle over `(0, 2π)` with a line touching at `θ = 0.5`: the meeting has
`on_a.t = 0.5`, and its arc ends at 6.78299 and 6.78339. The same happens at
`θ = 2.0`. At 4.0 and 6.0 the arc is about the touch. Today's reader evaluates
the carrier, so nothing goes wrong yet. The filed midpoint row tells the next
reader to ask whether "a piece whose midpoint lies between those ends", which
is a comparison of parameters and would misread this arc. `TouchArc`'s doc does
not say on which turn the ends are.

### m3. Two crossings come out as one meeting called `Crossing`. DEMONSTRATED

`crates/geom-brep/src/curve_pair/kind.rs:106`, `pose.rs:3115`.

A line across the tip of an ellipse with `a = 1`, `b = 3e-6`, 11ε in from the
vertex, at ε = 1e-9, crosses it twice within ε. `meet` gives one point, of kind
`Crossing`. So does `b = 2e-6` at 30ε. A reader that counts parity counts one
where there are two. At `b = 1e-5` and `1e-4` the pair escalates, and at `1e-2`
both crossings are given. The single meeting is older than this PR. That the
one meeting says "they cross" is new, and it is what `crossings_of` now trusts.

### m4. `spline_crossings` loses more than "a sine between the two readings". DEMONSTRATED

`crates/topo/src/ring_path.rs:2205-2225`.

The PR's example is right: on the old cubic (`K = 100`, band `(1e-3, 1e-2)`),
the sine 6e-3 was `Some(1)` and is now `Ok(None)`. But at that band **every**
sine I tried up to 0.8 now reads `Ok(None)`, and main counted each one from
6e-3 up. At ε = 1e-6 with `K = 100`, sines 0.03 and 0.05 are lost, and with
`K = 1`, 3e-3 and 6e-3. The answer is sound, since the path says nothing and
the next is tried. The loss is about how fast the curve bends against ε, and
not about a sine near the band, so "Verdicts that move" understates it.

### m5. Six parts of the change can be removed and no row goes red. DEMONSTRATED

The mutants that survive:

| What is changed | Where |
|---|---|
| Pass 5′ hands on the meeting's bare point, so a touch is read by the cones again | `census.rs:7383` |
| `shared_interior_witness` does the same | `census.rs:15955` |
| Only whether the second edge runs in the first face is asked, and never the reverse | `census.rs:2730` |
| A face on both sides of its edge shares nothing, and not everything | `census.rs:2704` |
| `beside` returns the angle as it came | `pose.rs:2551` |
| `crosses` leaves the slack `σ` out of `r` | `walk.rs:622` |

The first two undo the fix at two of its three readers. The four census ones
ran over every `census::` and `validate::` unit row of topo (548 rows). For the
first two, the fast suites could not catch them either: with both readings
logged, old and new agreed at every touch outside the PR's own rows and my
probes. The other two ran over the `curve_pair` rows named at the end.

Killed: any undecided pair taken as a crossing; every such
pair left undecided; `r`'s constant at 1 and at 2; the arc not swapped; its ends
in the band's gap; the subdivision's side of the level; the facing ignored; the
half ignored; only the reverse asked; both asked for; an undecided
kiss read by the cones; an undecided meeting counted; a touch passed over.

### m6. The row for "no verdict depends on the point" does not run the readers. BY-INSPECTION, with the mutants of m5

`crates/topo/src/census.rs:26693`. The spec's *Done when* asks for a row that
injects an off-extremum point "for each reader above". This row builds the
`Spot` itself and hands it to `in_overlap_closure` and `materials_meet`. Pass 5′
(`:7383`) and `shared_interior_witness` (`:15955`) are where the meeting has to
be handed on, and neither is run. The parity row is the same: it hands
`crossings_of` meetings made by hand.

## NOTE

- **n1.** "No other suite row changed its verdict" holds on what I ran. In the
  fast sets of topo, sweep and step-import, with both readings logged at every
  call, the only disagreements were in the PR's own rows. (DEMONSTRATED)
- **n2.** Almost no suite reaches the new code. Outside this PR's own rows and
  my probes, `materials_meet` read a touch about 26 times in 9,522 tests, and
  every one read `false`. So a green suite says little about `touch_shares`.
  (DEMONSTRATED)
- **n3.** An arc from the bisection can end at 10 to 15ε, where its piece ends,
  and not at 20ε. It was never in the band. (DEMONSTRATED)
- **n4.** Where a side escalates in `touch_shares`, main gave an answer. That is
  fair in principle, but the band of sizes (about 15ε to 40ε) is not in
  "Verdicts that move". (DEMONSTRATED)
- **n5.** `spline_crossings` used to escalate by name where the sine was in the
  band, and now gives `Ok(None)`. The PR says so. A path that no longer decides
  leaves less behind to say why. (BY-INSPECTION)
- **n6.** For the slack `σ` that no row holds (m5), I did not search for a
  touch that reads as a crossing without it. The search for claim 1 ran on the
  code as it is.

## The claims

| # | Claim | Finding | What I ran |
|---|---|---|---|
| 1 | No touch in the band is `Crossing` | **Held** | Random splines (degree 2 to 4, knots, creases, rational, folded) against lines and circles near tangency, ε 1e-3 to 1e-9. About 58,800 in-band pairs on true touches: none read `Crossing`. Both orders agreed. About 14,850 real shallow crossings read undecided, on the safe side. I also read the proof, and it is sound. Not searched: spline with spline, pairs across planes, NaN inputs |
| 2 | No crossing is `Touch` | **Held** on conics | 60,000 circle and ellipse pairs with lines, circles and ellipses, both orders, against a separate oracle: every `Touch` was one, wherever the oracle decided. Inflection tangents ran only as splines, which never give `Touch` |
| 3 | `Root::Crossing` is a crossing wherever it is said | **Broken in one shape** (m3) | The same sweep, and `w9_two_crossings_as_one` |
| 4 | An arc ends where it says | **Broken** (M1, m2) | The same sweep, `w9_arc_turn`, `w9_a_kiss_of_a_small_arc`. No other meeting ever lay between an arc's ends |
| 5 | `touch_shares` reads the sides rightly | **Broken** (M1) | Right for both facings, inside and outside, both orders, at ordinary sizes. `axis` at the point is right at the ends in practice, since `Touch` comes only from arms in one plane. Seam edges and curved faces: read only |
| 6 | The swap is complete | **Held** | Read every swap (`flip`, `swapped`, the walk's, `curve_pair.rs`'s) and both `Spot`s. The mutant that leaves the arc unswapped is killed |
| 7 | Undecided is refused or left unsaid, and no ordinary model refuses | **Held**, but for the silent case in M1 | Both readings logged over 9,522 tests: one undecided at the census and two at `spline_crossings`, all in the PR's rows. Lines at 0.15 rad to 90° across seven spline shapes, 400 each at two ε: no `Undecided` |
| 8 | The moved verdict is sound | **Held**, understated (m4) | `w9_the_old_cubic`, with main's reading logged beside it |
| 9 | The reader audit is complete | **Broken** (m1) | My own sweep of the callers. The vertex residue is shown (claim 10). The other two I read and agree with, and have no pose for |
| 10 | The ATREST row is right | **Held** | The six poses at `0.1ε` and `0.9ε`, at ε 1e-4, 1e-6 and 1e-9, both orders: "stops past" and "starts before" read wrong, the other four right. I did not check out main. Its cones gave the same in my binary, and the diff leaves `cones_meet` and the vertex lanes alone |
| 11 | The rows can go red | **Partly** (m5) | 20 mutants. `crossing_reach_rows.rs` held the lever and the escalation of a reading that is gone. I found no surviving contract that went with it |
| 12 | The merge is mechanical, and the scalars agree | **Held** | `git show --remerge-diff 2e0fef358f`: typed predicates, and the deleted rows file. 1,500 line, circle and ellipse poses at `f64` and `Interval`: no disagreement |

## Spec deviations

Reported by the PR:

- `sheets_part` is left reading a direction at the point. I agree: it reads
  only a cosine near ±1.
- Three residues are filed and not fixed.

Not reported:

- The *Done when* asks for a row per reader, and the rows run the functions
  below the readers (m6).
- "No reader outside `meet` decides crossing-or-touch from tangents at a
  meeting's point" is met to the letter. Ev's aim, that no verdict depends on
  the choice of point, is missed in one more place than the PR says (m1).

## Rubric

- **Idiom and structure: 4.** The kind follows from `Root` in one short
  exhaustive match, and each reader matches it whole. The level at which an arc
  ends is written in two places.
- **Test quality: 2.** The kind's rows are strong, and run three ε and both
  orders. The side reading is tested only at sizes of 0.25 m and more, so it
  cannot see M1, and the wiring of two of the three readers is not run.
- **Honesty of docs and comments: 3.** The body is open about its residues and
  about what was not run. But "its sign is definite", "whatever the arc could
  straddle is asked here" and "three places … all filed" are each false.

## Style

I exercised Q1 to Q8. Those marked ★ matter most.

1. ★ **Two homes for the level of an arc's end** (Q1, `sure`).
   `crates/geom-brep/src/half_angle.rs:1199` writes the escalation times
   `T::integer(2)`, and `kind.rs:91` (`arc_level`) writes the same times
   `from_f64(2.0)` with the reason. Neither names the other. If the level comes
   to depend on the curve's size, as M1 suggests it must somewhere, one will
   move without the other.
2. ★ **Two public `MeetingKind`s whose `arc` means opposite things** (Q1,
   `sure`). `curve_face/cross.rs:971` has `Cross | Touch { arc }`, where `arc`
   is the in-band stretch and is never understated. `curve_pair/kind.rs:28` has
   `Crossing | Touch { arc }`, where `arc` is two places past the band.
   `ring_path.rs` and `reduce.rs` import one each under the same name. The class
   is the curve-with-curve and curve-with-face tables growing the same words
   apart: `Hit` against `OnSpan` is another.
3. ★ **A doc that records a broken contract** (Q2 and Q5, `sure`).
   `census.rs:2680-2682` says `Escalated` is returned "where a side is in the
   band's gap (pushed), or the edges stand no further apart than the zero
   there". `ConesUnread::Escalated`'s own doc says "(pushed)", and its caller
   relies on that. The missing word was noticed, and written down in place of
   being mended. I would look for other `Err(…Escalated)` with no push in
   `census.rs`.
4. **`AtEnd` says again what `Hit::End` says** (Q1, `likely`).
   `kind.rs:103` makes it exactly where either hit is not `On`, and
   `crossings_of` (`ring_path.rs:2205`) then has to match the kind and the hits
   together. Nothing stops a hand-made `Meeting` in which they disagree.
5. **`Spot` is a point with an optional meeting, and leaving the meeting out
   gives the old, unsound reading** (Q7, `likely`). `impl Into<Spot<T>>` lets a
   bare point through at `in_overlap_closure` (`census.rs:2402`), so a caller
   that forgets the meeting compiles and reads the cones. Mutants 26 and 27 are
   that mistake.
6. **An end of an arc is worked out by intersecting and then thrown to a reader
   that only wants a side** (Q7, `unsure`). The sides of a kiss are known where
   the pose is decided: the curvatures and which way each circle bends. Two
   far-off places stand in for that, and M1 comes from the stand-in. I could not
   tell whether the pose could say it for every arm.
7. **A comment longer than its code** (Q2, `likely`). `walk::crosses` has 21
   lines of argument over 8 of code, and `kind.rs`'s module doc argues against
   the reading that was replaced. The first is a real proof, and I found it
   useful. The second ("The tangents at a meeting's point decide no kind") will
   age into history.
8. **An assertion that cannot see its failure** (Q3, `sure`).
   `kind_rows.rs:96` asserts that the ends are 15ε to 80ε apart and that the
   second curve is on one side **of the first**. It never asks the same with
   the roles as `touch_shares` reads them on the small curve, and its smallest
   circle has a radius of 0.25. The row's name promises more.
9. **A parity row that tests a `match`** (Q3, `sure`).
   `spline_crossing_rows.rs:136` gives `crossings_of` a `Touch` and asserts
   `None`. The point it moves is read by nothing in that function, so the loop
   over `x` cannot go red whatever the point is. Its assertion that the sine is
   definite is about the row and not about the code.
10. **The spline rows sit far from the threshold** (Q3, `sure`). Sines 0.5, 0.2
    and 0.01 straddle it by a factor of 20, so a much looser or stricter proof
    passes. The geom-brep row at 0.05 and 0.02 is the one that pins it.
11. **`ends` kept alive for tests** (Q7, `likely`).
    `ring_path/spline_wall.rs:326` turns a production function into a
    `#[cfg(test)]` one, since its only production caller went.
12. **A claim worked out and not run** (Q6, `sure`). The body says of the sine
    6e-3 "that is worked out, and not run yet". No row holds it, and m4 is what
    running it showed. The two `spline_crossing_rows` constants (`K = 10`,
    `1e-6`) replaced the old ones without a word on why.
13. **Two filed rows have no pose** (Q6, `likely`). Both say so plainly, which
    is right. But neither has a priority, while the third has P0 for the same
    effect.
14. **A stale record made longer** (Q4 and Q8, `unsure`).
    `work/oneround/diameter-levers-of-a-datum-read-at-a-point.md` closes the arc
    arm and then keeps the whole finding about it. I could not tell what a
    reader is now meant to do with it.
15. **Eight arguments and `allow(too_many_arguments)` three times over** (Q7,
    `likely`). `materials_meet`, `touch_shares` and `cones_meet`
    (`census.rs:2639, 2686, 2765`) pass the same
    `(body, geo, pair, axis, facing, band, errors)`. The new functions repeat
    the shape.
16. **`census.rs` is 28,600 lines** (Q8, `sure`). The side reading, its error
    type and its rows are 24,000 lines apart. That is part of why the `At` probe
    22 lines above the edited `Pair` probe was missed.

## What I ran

- geom-brep: `review_w9.rs` (eight probes), and the rows of `kind_rows`,
  `tangent`, `touch_spread`, `order_rows` and `polish` under nine mutants.
- topo: five probes, at ε 1e-9 and 1e-4, and the census and ATREST ones at
  1e-6 as well. `census::` and `validate::` under the surviving mutants, and
  the arc, curve, same-side and spline rows under eleven.
- The fast (`ci` profile) sets of topo, sweep and step-import, with both
  readings logged: 9,522 passed, none failed, 2,817 skipped.

## What I did not run

- The slow sets, clippy, the gates, the doc gate, `demos/`, and the Python
  layer.
- The suites at any ε but the default, except for my own probes.
- Main itself. "Main's reading" is main's code path run beside the new one in
  my binary: the cones at the point, and the sine reading without its rounding
  charge.
- `touch_shares` on seam edges and curved faces, and spline pairs with splines
  in the search for claim 1.
- My own reading of `region.rs` and `sheets_part` was quick.

I saw no other review of this PR, and read no comments on it.

# Second read

Head `13eda1b0dc`, with main merged at `509263778a`. Every `file:line` here is
at that head. The probes and the mutants are on this branch, in the commit
before this one. I looked at no other review branch and read no PR comments.

## Verdict: APPROVE-WITH-FIXES

**The MAJOR is settled.** 0 MAJOR, 1 MINOR, 4 NOTE are new. The MINOR leaves
one wrong reading of the kind that this PR says it ends. It is on main too, so
it is no regression, and I would take either a fix or a tracker row with the
PR's sentences corrected.

## 1. The MAJOR: settled

- **The sides.** `w9_second_a` and `_b`: 50,000 poses of a circle or an ellipse
  with a line, a circle or an ellipse. Sizes run from ε to 200ε and from 0.01
  to 10, at ε 1e-4, 1e-6 and 1e-9, inside and outside, each curve either way
  round, each span on a random turn. Counting each order as a reading, about
  23,400 touches had their sides checked against the curvatures of the pose.
  **None was wrong.** No touch read `Crossing`, and no crossing read `Touch`.
  Clean crossings read `Undecided` 12 times. **The table refused about half of the
  readings**, most often an ellipse with another conic, and those poses test
  nothing.
- **The census.** `w9_whole_census_again`: kisses of arcs of 10.5ε to 1e6ε, with
  an equal arc, one 1.7 times as large and one of radius 1, both orders, at
  ε 1e-4, 1e-6 and 1e-9. All 78 poses that build give the `UnrecordedContact`,
  and pass 5′ with a confirmed pair never drops it. No finding vanishes near
  20ε. `face_interiors_meet` says `Ok(false)` for 32 and refuses 46.
  (Below about 10ε the pieces do not build.)
- **Lengths at the arc's ends.** I found no other in the census. `ends` is read
  only by `inside_first_by` (`census.rs:16445`), which is where s1 below is.

## 2. The midpoint: settled for arcs, and not for a line beside a slanted ellipse

`w9_sweep_a`, `_b` and `_c`: 4,500 random pairs of pieces of circles and
ellipses that nearly touch, both orders, against the depth of their overlap
worked out apart from the kernel.

- Pairs that share material: **no `Ok(false)`** in about 4,260 readings. Two
  are refused as unbuilt.
- I compared with `touch_answers` switched off, in sweeps `_a` and `_c`. For
  pairs that are apart, 386 readings move from a wrong `Ok(true)` to `Ok(false)`,
  and 114 from a wrong `Ok(true)` to a refusal. **No right answer was lost**, and
  none moved the other way. The rest that moved are in the band, where either
  answer is fair.
- Seven pairs that are apart still read `Ok(true)`. In each, an arc ends within
  0.8ε of the other piece, which is the P0 row already filed
  (`an-edge-that-stops-inside-a-kisss-arc-reads-shared-material`).

### s1 (MINOR). The ends on the line can both lie on one side of the touch, and the midpoint is then read by its tangents again. DEMONSTRATED

`crates/geom-brep/src/curve_pair/pose.rs:1929-1931` (`line_conic`), read at
`crates/topo/src/census.rs:16445`; the contract is `kind.rs:105`.

The ends are found on the conic, and the line's are their feet. An ellipse that
touches the line near its tip comes round, so the place 20ε up on the short
side stands over the line on the *far* side of the touch. Then the line's two
ends do not hold the touch between them, `inside_first_by` says that a midpoint
beside the touch is out of its arc, and `cones_meet` reads the tangents.

**Input** (`w9_a_chords_midpoint_by_a_small_ellipse`): the unit upper half disc,
and a piece of an ellipse that kisses its diameter from below. The diameter's
middle stands a gap of 0.05ε to 0.9ε off the ellipse. For instance `a = 1342ε`,
`b = 34ε`, where the ends on the line are 18.3ε and 51.3ε from the touch, both
on one side.

**What happened**: of 1,062 pairs that touch and are apart, 72 give
`face_interiors_meet = Ok(true)`, both orders, and the whole census says
`SameSideInterference` for each. In 64 the ends do not hold the touch, and in 8
they hold it and miss the midpoint. The counts are the same at ε 1e-9 and 1e-4.
At 1e-4 the largest failing ellipse has semi-axes of 37 cm and 8.8 mm.

So `kind.rs:105` ("On each carrier they lie either side of the meeting's own
parameter") is false for the line, and so is the body's "A kiss near the middle
of an edge reads as a touch and not as shared interior, at every size". In the
sweep of section 1 the line's ends missed the touch in 252 of 7,506 readings of
an ellipse and a line. On a large circle beside a circle of radius below 10ε,
the two ends can also fall on one place (36 readings). I saw it on no other
pair. `a_small_circles_touch_keeps_
its_sides` checks this property with circles only, where it cannot fail.

Main gives the same wrong answer, and it is loud.

## 3. "The witness need not read a touch": held

I found no counterexample.

- In the sweeps, every pair that touches and shares material still has a
  witness: about 2,600 readings.
- `w9_only_witness_is_a_touch`: 2,500 ellipses with a circle inside them that
  touches the top and then crosses twice, spans at random. The witness is found
  each time, both orders.
- The danger that I looked for is that the search takes only the **first**
  meeting of two edges (`census.rs:16047`), so that a touch listed before a
  crossing would hide it. With two ellipses the crossings are always listed
  before the touches (`subdivided`), so this does not arise today. Nothing says
  that the search depends on that order.
- By inspection: where two boundaries only touch, one loop lies wholly in the
  other's closed face, so each vertex and midpoint of it is inside, or at a
  touch, where `touch_answers` says that they share. And `arc_interiors_meet`
  still runs after the search. The comment at `census.rs:16046` gives "a
  crossing or a vertex" as the reason. The midpoints belong in it too.

## 4. The three proofs: none is reached undecided by a right body, as far as I can find

- **`TouchAlike`**: the cosine is ±1 to rounding at a touch. In the sweep of section 1 no touch was
  lost to it that I saw. `f64` and `Interval` agreed, sides included, on every
  one of about 1,300 poses that both decide.
- **`TouchNormal`**: two different curves in one plane that touch, on one face's
  carrier, need a flat carrier. The plane sections that I went through on a
  sphere, a cylinder, a cone and a torus cross or are one curve. By inspection.
- **`InTouchArc`**: at `f64` it is undecided only at exactly 0. It can be decided
  **wrongly**, which is s1.

## 5. The earlier findings

| Finding | Now |
|---|---|
| M1 | Settled |
| m1, the edges' plain midpoints | Settled for arcs. The line beside a slanted ellipse is left (s1) |
| m2, the arc on another turn | Settled: at 0.5, 2, 4 and 6 the ends hold the touch, and a mutant is killed |
| m3, two crossings as one | Settled: `Undecided`, both poses |
| m4, how much `spline_crossings` loses | Settled: the body gives it in full |
| m5, six unpinned parts | Settled: the six, or what now stands in their place, are each killed on this head |
| m6, the rows do not run the readers | Settled: `small_pieces_touch_as_large_ones_do` runs pass 5′ and the witness |
| n1 to n6 | Nothing left to do. n4's band of sizes no longer escalates |

**Style.** Settled: 1 (one home for the level), 3, 5 (`Spot::Corner` has to be
written), 6 (the pose says the sides), 8, 9, 11, 12, 13. Better in part: 2, 7 and
15. Left as they were: 4, 10, 14 and 16.

**The body that I read does not hold the five declined points or the reasons**
(PR last changed 10:29 UTC), so I cannot say whether I agree with
the reasons. On the merits I would let what is left stand. 2 now has a sentence at
the type that tells the two apart, which was the need. The one I would press is
10: the spline rows still step from 0.2 to 0.01, though
`a_gap_along_the_tangents_is_part_of_the_way_out` now pins the proof itself.

## New notes

- **s2.** In `touch_answers`, two of the three ways to leave a point unread have
  no row. Dropping `!settled` (`census.rs:16439`), or the `unread` where
  neither side of the arc is proved, leaves the arc and curved rows green.
  (DEMONSTRATED)
- **s3.** `touch_answers` refuses a midpoint whenever the two edges have an
  undecided meeting *anywhere*, or a list cut short, though the point may be far
  from it and its cones readable. I found no right answer lost by it.
  (BY-INSPECTION, and the sweeps)
- **s4.** The PR re-words C5 in `crates/geom-brep/README.md:390-396`, a page in
  DESIGN's companion table, and the body does not say so. It adds "or the
  meeting says that it is not decided". The orchestrator should judge whether
  that is a design choice that waits for Ev or a description that lands with the
  change. The sentence before it, "A question that the arc could straddle is
  asked at its ends", is no longer how a side is read. (BY-INSPECTION)
- **s5.** `kind.rs:87`, "The curves lie on opposite sides of their one tangent",
  is false of a nested touch, where both lie on one side of it. The conclusion
  that it is given for is right, and the sweep bears it out. (BY-INSPECTION)

## What I ran, and what I did not

- geom-brep `curve_pair` and `half_angle`: 412 passed, 2 ignored.
- topo `census::` and `validate::` all passed. `ring_path::`: all passed too. Together
  625 passed, 4 ignored.
- My probes above, and eleven mutants (`W9_MUT` 1 to 11), run over `kind_rows`
  and the `census::arc_interiors` and `census::curved` rows. Nine are killed, and
  the two that live are s2.
- **Not run**: the full fast suites, the other slow sets, clippy, the gates and
  the rows at another ε. The "main" of section 2 is `touch_answers` switched off
  in this build, and not a checkout of main.
- Not covered: a face that fills the outside of its arc (the PR's own rows hold
  it at one size), a seam beyond its row, and touches of edges on curved faces.

# Last read

Head `65de560705`, narrow by request: `line_clear_of`, the merged parts of
`pose.rs`, and the listing row with C5. Every `file:line` is at that head. The
probes are on this branch.

## Verdict: APPROVE-WITH-FIXES

**The line is mended, and the merge is right.** One MINOR is new (t1): s1 is
still there with a circle in the line's place. The tracker row that covers it
says that no wrong answer was found, and there is one.

## 1. `line_clear_of`: held

- **The argument is sound.** `b` times the unit disc lies in the conic, so the
  conic scaled by `1 + clear/b` holds every point within `clear` of it.
- **s1's probe**, `w9_a_chords_midpoint_by_a_small_ellipse`: 0 of 1,062 pairs
  that touch and are apart read `Ok(true)`, where 72 did. The same at ε 1e-9,
  1e-6 and 1e-4, both orders.
- **The 252 of 7,506**: now 0, the same poses.
- **New**, `w9_third_a` and `_b`: about 6,850 readings of an ellipse and a line
  that touch, and 3,350 of a circle and a line, flat, lifted and tilted inside
  the band, both orders, three ε. Distances are taken in space, apart from the
  kernel. The line's ends always held the touch, none stood in the band, and
  none of the places sampled outside the arc was within ε.

## 2. The merge: right

- **Against the PR's parent**: at no offset (`along = 0`) the new `excess` over
  the swing is the old `(x - rim)(x + rim)` over it. **Against main**: at level
  zero `rim` is `rb`, and `excess`, `metres` and the range are main's. The
  touch's arm in `line_conic` takes main's guard and the PR's body.
- **The offset belongs in the harmonic.** `|C₁(θ) − c₂|` is a length in space
  and holds the offset, so a point `level` past `rb` by it is at least `level`
  from the second circle.
- **Run**: `w9_third`, about 15,000 readings of two circles that touch, a third
  of the poses flat, a third lifted and a third tilted. No side was wrong. The
  ends on the curve asked first always held the touch and stood 20ε off, or as
  far as the circle gets. Lifted and tilted circles did no worse than flat ones.

### t1 (MINOR). A circle by a slanted ellipse has the ellipse's feet for its ends, and a kiss reads as shared material. DEMONSTRATED

`crates/geom-brep/src/curve_pair/pose.rs:1166` (`Arm::CircleEllipse`) and
`contact` (`:2788`); the row is
`work/ovoid/a-tiny-circles-far-side-gives-its-neighbour-a-short-arc.md`.

Of two conics, the second's ends are the feet of the first's. For two circles
the census never reads those, because it asks with the midpoint's own edge
first. For a circle and an ellipse the pose always solves on the **ellipse** and
swaps the answer, so the circle's ends are feet whichever is asked first.

**Input** (`w9_an_arcs_midpoint_by_a_small_ellipse`): a unit arc whose middle is
0.05ε to 0.9ε off a small ellipse that kisses it from outside.

| a | b | touch at | middle off the touch |
|---|---|---|---|
| 3036.6ε | 101.9ε | 0.0312 | 2.888ε |
| 558.0ε | 26.4ε | 2.8055 | -17.476ε |
| 199.6ε | 18.6ε | 0.4078 | 11.719ε |

**What happened**: of 1,164 pairs that are apart, 12 give
`face_interiors_meet = Ok(true)` in both orders at ε 1e-9, and 10 at 1e-4. The
census says `SameSideInterference` for each that I asked it of. In
`w9_fourth_a_circle_by_a_slanted_ellipse` the circle's arc leaves out places that
are within ε of the ellipse: 27 of 584 touches.

The answer is loud, and by the old reading main gives it too. So it is no
regression, and I would not hold the PR for the code. What has to change before
merging, unless the circle gets its own ends:

- **The row.** "No wrong answer was found" is false. Its title and its cause
  name a radius near the escalation, and an ellipse of 3037ε by 102ε does it.
  Its priority should be weighed again: its two neighbours with this effect
  are P0.
- **`kind.rs:112-117`** says the same of the radius.
- **The body**: "A chord beside a small slanted ellipse was the case left, and
  is fixed since" leaves this case out.

The row's *Done when* is right as it is. For two circles, the second's ends stood
inside the band beside a circle of up to 41ε, and places within ε of the first
were left out up to 11.6ε. The row says "a little short" just above `e`.

## 3. The listing row, and C5

- `crossings_are_listed_before_touches` **holds its claim**: with the touches
  listed first in `subdivided` it goes red. That is the only place that I know of
  that lists both.
- **C5 reads well**, and the body now says what changed and why no choice in it
  is new. I agree with that reading. Whether Ev has to see it is still the
  orchestrator's to judge.
- **t2 (NOTE).** C5 says "The curves stand clear at the arc's ends". That is not
  so yet for the second of two conics, and the page does not mark it. CLAUDE.md
  asks for a *Not yet* beside the rule, with a link to the row. (BY-INSPECTION)

## What I ran, and what I did not reach

- geom-brep `curve_pair` and `half_angle`: 451 passed, 2 ignored. topo
  `census::`: 401 passed, 3 ignored.
- **Not reached**: `ring_path` on this head, the other parts of the merge, a
  build of either parent (I compared them by reading), `Interval` on tilted
  circles, tilted pairs with an ellipse and a circle, the slow sets, clippy and
  the gates.
