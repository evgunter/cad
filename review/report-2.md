# Second reading of PR 10651, lane J4

Head `4f54eab5d0`, read by its first parents from `929b0f5a22`, against main at
`3ab60a022` (the main side of its last merge). `eps` is the band's zero; it
escalates at 10 eps. "hu" is a half-unit in the last place times the sum of the
radii and the corner's distance from the origin, the measure that the judge counts
its 18 in. Shapes in the inputs are written `L ax ay bx by` and
`A ax ay bx by cx cy r sweep`. Probes: `review/probes-2/`. Mutants:
`review/mutants-2.diff`. I read the other lane's report (S9) for this reading, and
no PR comment.

## Verdict: NOT-MERGEABLE-AS-IS

1 MAJOR, 4 MINOR, 5 NOTE.

**At `f64` the fix holds.** I found no corner that is excused and crosses more than
10 eps away, except a touch as the page defines it, or a crossing inside the
rounding charge. The reader in space is back to what it was.

**Over `Interval` the first report's M1 is still open.** The same kind of corner is
excused there, `seg` at `Interval` certifies the crossing, and the PR's own
`judge_pair` returns an error on it.

## MAJOR

### M1. Over a box, a corner still hides a crossing far from it. DEMONSTRATED

`crates/geom-brep/src/curve_pair/pose.rs:4118` (`not_at_the_found`) takes the
nearest root away on `ringed_by(..).ringed`. `ringed_by` answers `ringed: true` for
`Ring::Open` as well, and says so in `open`, which this caller does not read. So a
root whose distance from the corner is *not decided* is dropped, and nothing is said.

**Input**, eps 1e-9. The host arc is of plain numbers. The leg is a line whose far
end is known to 4e-13 m, which is 0.0004 eps:

```
A 0.0013621087225731293 -0.007447123775658756 0 0 0.19255156095978374 0.03137032113538151 0.1950902373140124 -0.03880840892485394
L 0 0 0.001330097182698452  -0.008191810882563837
L 0 0 0.0013300971823299566 -0.008191810882835665
```

The leg is the hull of the two lines. The corner is 0.049 eps off the arc.

- **The box decides it.** At every corner of the box the crossing is 91.095 eps from
  the vertex, by 50-digit arithmetic. The box moves it by 1e-5 eps.
- The reader, with the vertex shared: one point, `took_in` empty.
- `seg` at `Interval`: `NonSimple`, `Crossing`.
- The PR's `judge_pair` at `Interval`: `Err("the instance leaves out a crossing ..")`.
- The same reader at `f64`, on either line: the crossing is named, 9.1e-8 m off.

**With boxes of no width**, eps 1.37e-12:

```
L -3.8450452790581826 -1.8996610657295732 0.4770021646838378 -0.5746866646162327
A 0.4770021646838378 -0.5746866646162327 -6.273651572950724 -2.1832137371418483 -15.537095146624686 51.66334195821064 54.63755985670802 -0.1270978983092689
```

They cross 63,000 eps (8.6e-8 m) from the corner. `seg` at `Interval` says
`Crossing`. The reader excuses the corner. `judge_pair` lets this one pass as
`OneStretchNamedElsewhere` (m1 below says why).

**How often.**

- Of 976 excused corners of lines and arcs that cross more than 10 eps off, drawn at
  eps 1.37e-12 and read over boxes of no width, 31 are neither a touch nor
  within the judge's rounding. `seg` at `f64` calls 30 of them a crossing. The
  sketch door (`InOnePlane::in_sketch`) excuses 21 of the 31. None at 1e-9 or 1e-6.
- With the leg known to a width between 1e-5 and 1,000 eps, 3,000 draws a tolerance
  gave 28 (1e-6), 128 (1e-9) and 155 (1.37e-12) members of excused boxes that cross
  so and that `f64` does not excuse. The farthest at 1e-9 is 1.1e-2 m off.
- `seg` at `Interval` is often clear on the wide ones too (220 of the 311), so those
  are no step back from today. It is certain of the crossing on 24 and escalates on 55.
- **25 of those 311 refused at `929b0f5a22`**, on `MeetRead::PairGap`, and are
  excused now. The module docs' new paragraph "Over a box the roots are as wide .."
  replaced one that said that such a pair refuses.

**Why it blocks.** An answer over a box is supposed to hold of each member. This one
says "the corner alone" of a box all of whose members cross elsewhere. A caller that
validates by `took_in`, as PR 10614 does, then passes a profile that crosses, on the
scalar that is there to certify. The reason given is that a corner known only to a
box has to be on both curves. That is a reason to answer where the corner's own
wide root is undecided, and none to be silent about it: the ring knows that it was
left open. The body's Limits do not mention it, its table and its judge are of
`f64`, and nothing in the README's *Not yet* says it.

## MINOR

**m1. The fuzz comparison allows seven times the rounding that the judge does.
DEMONSTRATED.** The body says that it "now allows only the rounding". Its `slack` is
`64·EPSILON` of the larger size, 128 half-units
(`crates/profile/tests/common/plane_differential.rs:453`), used by `one_root`
(`:469`) and `crosses_by_rounding`. The judge derives 18. That width is what rules 18
of the 21 crossings of no-width boxes in M1 as "neither is wrong"; the other 3 pass
as agreement. The most that I measured is given in n1.

**m2. The judge runs at `f64` alone. BY-INSPECTION.**
`a_joint_that_the_instance_excuses_has_no_crossing_but_its_own` builds its segments
and reads the pair at `f64`. The reader's rule for a root that is not decided has no
effect there, so no draw reaches M1. One row does read corners over boxes
(`a_corner_off_its_arc_does_not_account_for_a_crossing_past_its_band`), at angles so
wide that the ring decides.

**m3. "Two ellipses read alike in both orders" is not so of the refusals.
DEMONSTRATED.** 1,500 pairs that pass each other within the zero, sharing no end,
judged by exact roots at `f64`:

| the flatter one's rise at the crossings | both orders alike | one order gives up, the other places what it finds | touch in one order, two crossings in the other |
|---|---|---|---|
| under 0.9 eps | 905 | 49 | 1 (at 0.82) |
| over 1.1 eps | 424 | 47 | 0 |

The rule itself is right against the oracle: no pair over 1.1 eps was a touch in
either order, and under 0.9 only 3 were read as two crossings, all over 0.8. What
moves with the order is which pairs refuse
(`EdgePairPose::CoplanarSubTouch`, `CoplanarSubSide`). Loud, but the body states the
symmetry without it. For corners the orders agree on 2,518 of 2,537 that are excused
at `f64`, and 17 of the other 19 refuse.

**m4. The row for `rise` holds one order by the edge of the band. DEMONSTRATED.**
`rise` read off the second conic alone survives every row that I ran (mutant 20),
though off the first alone it is caught (19).
`two_ellipses_within_the_zero_touch_by_the_flatter_ones_tangent`
(`in_one_plane_rows.rs:1953`) has bends 1 and 0.8 at a depth of 0.2 eps. There the
rounder's rise is exactly 1.0 eps, so asking the wrong conic can pass on the last
digit. A case with the rounder well past the zero and the flatter well inside it
would hold both orders.

## NOTE

- **n1. Eighteen is wider than its own sum, and far wider than the noise.** The doc
  derives `2·(3√2 + 2)` and four more, which is 16.5. I drew 18,000 corners tangent at
  a vertex on both, as the PR's sources do, and measured in exact arithmetic how far
  the stored carriers are off a touch: 1.6 hu at the most, 1.0 for 99%. So a crossing
  of 2 to 16 hu is not made by rounding, though the body's first class says that it
  is. In my draws at 1.37e-12 the deepest that `seg` calls a crossing is 12 hu
  (3.8e7 eps from the corner). The judge's 18 also holds the reader's own charge of 16
  whole, so it can fault the charge only from above: at 1.8 times it goes red.
  DEMONSTRATED.
- **n2. A touch hides crossings by the thousand, and I found none that a user would
  call wrong.** Of 9,635 excused corners that cross more than 10 eps off, in every
  pair of line, circle and ellipse, about 6,000 are deeper than 18 hu. All but M1's
  are touches: under eps deep, and within the zero of the flatter one's tangent, 0.99
  eps at the most. The farthest, at eps 1e-6, is 27 mm from the corner on an arc of
  636 m, and 0.5 mm on arcs of 0.12 to 0.2 m. **`seg` never calls one a crossing**: it
  is clear on all but 5 of 890 at `f64` at 1e-9 and 1.37e-12, which escalate or read a tangent
  contact. DEMONSTRATED.
- **n3. The sliver's row leaves the touch out.**
  `work/ovoid/a-meeting-does-not-say-how-far-its-stretch-runs.md` says that what still
  crosses is "in PR 10651's body, by class: the joint's own root, and crossings that
  the rounding .. makes". The largest class by count is the touch of n2, and the row's
  own "Owed" wants a stretch that changes sides refused as a crossing, which these do.
  BY-INSPECTION.
- **n4. C5 gains a rule.** "What cannot be told from the meeting is the meeting: a
  place within the band of its point, a touch, .." (`README.md:522`) binds what a
  reader may excuse. The body says that no decision changes. I could not tell whether
  that is a description or a choice for Ev, and S9's N8 raised it before.
  BY-INSPECTION.
- **n5. The touch's test measures from the extreme, the corner's from the corner.** A
  corner up to 10 eps behind the extreme is ringed onto it, so the two allowances add
  up. I saw no harm from it. BY-INSPECTION.

## Each item asked

**1. The findings are met?**

| finding | result |
|---|---|
| J4 M1, crossing beside a corner off its arc | **Met at `f64`**, on my inputs: the table's three turns now refuse on `MeetRead::Stretch`, with a line, a circle and an ellipse, at radius 1 and 10. **Not met over a box** (M1) |
| J4 M2, the reader in space | **Met.** See item 6 |
| J4 m1, fuzz failures | **Met.** My six seeds and S9's 2005 pass, both sources. 256 more runs over the four slow tests and three tolerances: no failure |
| J4 m2 and m5, the 10 eps ring | **Answered**: said in the field's doc, C5 and the body. The far end of a leg under 10 eps is still not named (123 of 5,000 draws) |
| J4 m3, `sharing` | **Answered** in its doc and the body |
| J4 m4, five surviving mutants | **Met**: all five are caught. One new one survives (m4) |
| J4 m6, the unit's row | **Answered**: CI time and what is left are in the body |
| S9 M1 | **Met at `f64`** by its own row, `a_line_that_crosses_the_next_arc_..`; not over a box |
| S9 m1, the judge blind to lines | **Met.** With mutant 5 it goes red |
| S9 m2 | **Met** (seed 2005) |
| S9 m3, the fuzz blind to an empty `took_in` | The body says that both go red. I did not rerun that mutant |
| S9 m4 | **Met**: its three kinds of mutant are caught (18, 19, 21) |
| S9 m5 | **Answered**, as my m2 |

**2. The corner rule.** 99,000 corners in every pair but two lines, the vertex on
both or up to 0.95 eps off either or both, at the three tolerances and both scalars,
judged by the roots of an exact quartic. At `f64`: held, up to n2's touches and the
rounding. Over a box: broken (M1). 4,500 two-leg loops with both corners shared: no
loop of no width is excused, and those that cross elsewhere all have radii near
10 km, where the rounding charge is wider than the zero, at 1e-9 and 1.37e-12.

**3. The two allowances.** The touch: n2. Eighteen: derived to 16.5, about ten times
what is drawn (n1).

**4. The two rows that ask less.** The reason is true: at 1.37e-12, of 8,000 corners,
28 that the first head excused are not excused now though nothing crosses them; at
1e-6 and 1e-9 there are none. What the rows gave up is held elsewhere: with no root
ever accounted for (mutant 6), the pair of centres 0.1 apart and
`an_end_of_each_that_is_one_vertex_is_a_meeting_unread` go red.

**5. Two ellipses.** `cut_deep` and `rise` agree with exact roots (m3's table), to 10%
in place. Only the refusals depend on the order.

**6. The reader in space.** Held. 24,000 corners of two arcs, the draws that moved
before: identical to main at `f64` and at `Interval`. 12,000 general pairs: identical
at `f64`, and 2 at `Interval` that refused and now answer, both two lines. 20,000 pairs
of lines that share an end: 507 refusals over a box and 1 at `f64` now answer, as the
body says.

**7. The numbers.** Of my draws at `f64`, `seg` says "crossing" of 17 excused corners
at 1.37e-12, 1 at 1e-9 and 0 at 1e-6. **The two classes hold**: 11 are the corner's own
root (under 1 hu deep), 7 are inside the charge, none is outside. "What it costs" has
the right size: nothing sound is lost at 1e-6 or 1e-9 in my draws. I did not rerun the
body's 37,000 draws, the reach fuzz's shares, or the cost.

## Rubric

- **Idiom and structure: 4.** One function now reads "at the corner" for every pair,
  and the reader in space is told apart in one place. It drops the ring's `open`.
- **Test quality: 4.** The judge has a rule of its own and draws the class that broke;
  18 of 19 mutants fall. It never runs over a box.
- **Honesty of docs and comments: 4.** The limits are frank and mostly measured. The
  box is missing from them, and "alike in both orders" says too much.

## Style

On what is new. Exercised: Q1 to Q7. **S1 and S2 matter most.**

- **S1 (Q7), `sure`.** `pose.rs:4118`. `ringed_by(..).ringed` throws away `open`, the
  one field that tells "at it" from "cannot tell". `Ringed` has the two as public
  fields, so a caller that forgets one compiles. An answer of three arms would have
  made this line choose.
- **S2 (Q1), `sure`.** Two rounding allowances for one question:
  `18·EPSILON/2` of the sum of sizes at `src/plane_differential.rs:433`, and
  `64·EPSILON` of the larger at `tests/common/plane_differential.rs:453`. A third,
  `16·EPSILON` of the largest coordinate, is `stored_to` in the same file. Only the
  first is derived, and nothing says why they differ.
- **S3 (Q1), `likely`.** `nearest_extreme` and `apart_at` in
  `src/plane_differential.rs`, and `crosses_by_rounding` and `one_root` in the common
  file, are four more pieces of line and circle geometry beside the kits that the new
  row `work/ovoid/profiles-tests-have-four-geometry-kits.md` counts. `nearest_extreme`
  and `crosses_by_rounding` compute the same extreme.
- **S4 (Q2), `likely`.** Class: hand-tuned rulings. `judge_kind` and `judge_pair` gained
  seven, each from a seed that failed. Each has a derived bound, but the shape is a
  chain that grows when the fuzz goes red, and the next hole will be ruled the same
  way. A paragraph of ruling on each variant of `Difference` makes it hard to see which
  arms overlap.
- **S5 (Q3), `likely`.** `in_one_plane_rows.rs`,
  `a_two_leg_loop_that_crosses_beside_each_vertex_..`: `right || (sound && !all)`. For
  the first pair of centres the two sound cases assert nothing at all, so they are
  only run. The label still reads as if they were checked.
- **S6 (Q2), `likely`.** The `took_in` doc in `curve_pair.rs` is now four paragraphs on
  one field: what is there, what is not, what the index means, who must read it. Two of
  them are rules for callers, held by nothing.
- **S7 (Q5), `unsure`.** "A meeting accounts for the root nearest it, unless that is
  decided to be past the band of it" (`pose.rs`) and "accounts for the root at it, and
  for no other" stand a few lines apart. The second is the promise, and the first is
  weaker over a box.

## What was executed, and what was not

**Executed**

- A stand-alone reader at this head, the first reviewed head, and main's side of the
  merge.
- `seg`, `judge_pair` and the reader through `in_sketch`, at `f64` and `Interval`, from
  an added test module (`review/probes-2/review_j4.rs`).
- The slow fuzz and the judge: 270 runs, none red.
- 19 mutants on `in_one_plane_rows`, `found_meeting_rows` and the short rows of
  profile's `plane_differential`, one seed.

**Not executed**

- The full suites of the changed crates, clippy, formatting, the gates.
- The slow rows against the mutants.
- `Sym` probes, records on tilted planes, a body in `topo`, PR 10614's own code.
- The body's own tables and its cost figures.

No limit or outage cut the work short.
