# Review of PR 11952: a moving foot's bracket is looked for from the width its residual asks for

Frozen head `4c15adccdee4`, base `dab1a49bef`. A usage outage interrupted the review
between 27 December and 2 January. Its state was kept, and nothing was cut short by it.

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR, three MINOR, six NOTE. The design is right and the saving is real (4 to 5 times here). On
the callers' own searches I also found no bracket that differs. But `settle_foot`, a public door, now
refuses feet that main admits, on ordinary ellipses and splines, at a point as well as over a box. In
some of them it says that the foot is a farthest point. The body says that the search gives the same
bracket, and names a lost answer for a held end only.

I found no caller that makes a wrong answer of it. Every case I have is near a centre of curvature, far
off the curve. Whoever weighs the MAJOR should know both.

## MAJOR

### M1. A foot that main proves is refused, or called a farthest point. DEMONSTRATED

`crates/geom/src/curves/one_foot.rs:549-563` (`bracket_about`), with `first_widening` at 604.

Where the first width is not proved, the search only goes up. Where the fall at the last iterate is
near zero, the first width is the last or nearly so. It can reach past the next root, where the sign
change is lost, and then nothing is left to try. Main finds a narrower one. Where the wide bracket is
"proved" but holds three roots, its ends can rise. The walk down then stops at a gap and the answer is
`Farthest`.

`Curve3::settle_foot` at `Interval`, built at both commits from one test file
(`one_foot/review_rA_door.rs`; outputs in `review/doors-{base,head}.txt`). The ellipse has semi-axes 1
and `b` about the origin, there is no box at all, and the answers are the same at ε 1e-6, 1e-9 and 1.37e-12:

| b | point | seed | base | head |
|---|---|---|---|---|
| 0.5 | (-0.74, 0) | 3.1 | admitted at 2.97811, reach 1.5e-14 | `Unproved { last: 3.0311 }` |
| 0.3 | (-0.33, -1.04) | 2.4 | admitted at 2.32543, reach 4.3e-14 | `Unproved { last: 2.3520 }` |
| 0.75 | (0, 0.582) | 4.74 | admitted at 4.71239, reach 1.8e-15 | `Farthest { last: 4.7393 }` |
| 0.5 | (-0.747, 0) | 3.12 | `Farthest` | admitted at 3.05212 (better than base) |

- The third is the plainest. The foot is the vertex at 3π/2, and the head's refusal reads "the only
  root about t is a farthest point of the carrier", which is false.
- At `f64` the first and third are admitted at the head too, so the two lanes now part there.
- The same holds with `x` moving by 1e-9, at `Interval` and at `Sym<Interval>`, where ε lets the base admit.
- A plain cubic spline does it with no box: population case i=46625, a point 7% past the centre of
  curvature, base reach 1.1e-12 m.

**How often.** My draws are crowded about centres of curvature on purpose, so these are no rates for models.

| draws at `Interval` | n | root lost | now `Farthest` | another foot | wider | found where main had none |
|---|---|---|---|---|---|---|
| ordinary shapes, parameters 0 to 2π or to the span count | 60,000 | 10 | 0 | 0 | 1 | 1 |
| hard shapes, parameters also about 1e6 and many turns off | 76,000 | 150 | 13 | 26 | 7 | 12 |

Of the 10 lost among the ordinary, the admission would have taken 9 at ε 1e-6, 7 at 1e-9 and 5 at 1.37e-12.
With the point anywhere between an ellipse and its centre of curvature and the seed within 0.05, a
plain `f64` model of the two searches loses 40 in 20,000 (`review/sim2.py`). With the seed within 1e-6 it
loses none.

**What callers make of it** (BY-INSPECTION but for the first):
- `Curve3::foot` on an ellipse takes the point's own angle as its seed. No loss in 47,000 points inside
  ellipses in the model, and about 1 in 600 where the points crowd about centres of curvature. Its
  reader falls back to the seed, whose gap is still an upper bound. All 123 `on_carrier` answers I
  compared are the same at both commits.
- `replace_face` holds the foot's gap to ε afterwards, so such a foot would be refused there anyway. The
  refusal is another one.
- `pair_section::polished`, `runs_along::end_along` and `offset_derive` keep another place or a longer
  charge. So the cost is a looser bound or a refusal.

## MINOR

### m1. No row goes red where a foot beside a held end is lost. DEMONSTRATED

The mutant is `end_open` (`one_foot.rs:539-545`) answering true at every held end, whatever its sign. It
passes all three new rows and all 563 tests of `geom`'s library. It does lose feet: in case i=3660 a
spline held to [0, 5] with the iterate at 5 has a proved foot with reach 8e-15, and the mutant refuses it.
`a_held_end_left_open_is_asked_once` tests the open sign only. The other half of the rule, that
a decided end still looks for its root, has no row.

### m2. The body's account of the three ways is wrong on two of them. DEMONSTRATED

- "A gap in the widths": the cost is not only a longer reach. The bisection runs in the wider bracket and
  can end at another foot. Case i=2075 of the first population: main's foot is at 1000000.6831, and the
  new one is at 1000000.0879. On an ellipse 15 turns along, case i=6566 of seed 2 lands 94 radians off.
- "The widest brackets": the body does not say what that costs. It costs M1's refusal.
- "None of the three can give a foot that is not one" is true. They can deny one that is.

13,055 brackets with no difference says that the suites do not go there, and the row's text rests on it.

### m3. The row that watches the widths excuses the refusals it should catch. BY-INSPECTION

`rows.rs:643`: a refusal is allowed for "a near-tangent foot" at every box, and that is the one case near
a centre of curvature. For the rest it is allowed past 0.03. The row never asks whether the search in
turn would have proved one there. The centre-of-curvature row has a residual with one root, `-2s³`, so
no width of it can reach a second.

## NOTE

- **n1. Gaps exist at a plain circle too**, a few units in the last place wide: i=1446, reach 1.6e-16 for
  0.8e-16. Harmless. DEMONSTRATED.
- **n2. `Dual<Interval>` takes the new search**, since its value channel is `Interval`. The brief's "at
  `Dual` nothing moved" holds for a dual over `f64`. BY-INSPECTION.
- **n3. At `Sym`, the name of the admitted foot's node moves** with the number of places read before it.
  It did so before. Three cases admitted at the same bits at both commits have different `SymId`s. DEMONSTRATED.
- **n4. A residual that straddles zero over a slope whose middle is zero starts at the last width**
  (`first_widening` of ([-1e-9, 1e-9], [-1, 1]) is 47). "The first of all where the number is none" covers
  0/0 and NaN only. DEMONSTRATED.
- **n5. `falls` is now proved at each width on the way down, outside the detached run** (531). Where a
  product is proved and its end's sign is not, which the body says can be, an intermediate width could
  leave an escalation that a final `Farthest` forwards. None in 300 draws at `Sym`. Row F55 argues this
  for "the first bracket" and "the re-bracket" only. BY-INSPECTION.
- **n6. Some searches do more work**, below at claim 7. DEMONSTRATED.

## The claims

1. **The same bracket: broken**, by M1 and m2. Held for every search that the suites I ran ask for:
25,056 searches and no difference, 1,534,043 reads before and 606,906 now. They are `geom`'s library
   and `profile`'s, whole, and 487 of the 1,229 rows of
   `geom-brep`'s library on curve pairs, sections, feet and certificates, which I stopped there for time.
   At `Sym<Interval>`, 300 draws: 92 the same root, 205 the same refusal, 3 differ (one lost, one
   another foot, one another refusal), all on splines whose parameters are about 1e6.
2. **The three ways are all, each at the stated cost: broken on the costs** (m2). I built the first two. I did
   not build the third: at `Interval` it cannot happen, since a product with an enclosure of zero encloses
   zero. At `Sym` it is not settled. No caller was found that turns a refusal into a wrong answer, by reading.
3. **`first_widening` only chooses the start: held in the code and broken in effect**, since where the
   search starts decides M1. Zero residual: 0. Zero slope: 47. Both zero, NaN in either, an unbounded
   slope: 0. An unbounded residual: 47. At `t` = 0 and 1e6 it is as it should be. At 1e6 the last width is
   ±16,384, which is why parameters far from zero lose more.
4. **`end_open`: held at `Interval`** by the argument above. At `Sym` not settled. Its proof is superseded
   and off the log, by reading.
5. **The record: held.** The live escalations of the two searches are equal in all 300 `Sym` draws, and
   `the_searchs_route_is_off_the_verdict_log` passes. What a guided run replays I only read. The K stream I
   ran, on a `probe` build: 200 searches at `Interval` leave no sample, and `Probe` is not a proving
   scalar, so it takes `posed`, which the diff does not touch.
6. **`f64`, `Dual`, `Probe`: held** by the witness check and the diff. All `f64` door answers are equal at both commits.
7. **Work: there are inputs for which it does more.** In reads of the carrier, the worst were 80 for 25
   (a spline about 1e6) and 172 for 134 (ordinary, a hold at a knot). At `Sym` the worst was 10 for 8.
   In total it is 1.08 M for 4.74 M over the 60,000, and 27.6 s for 139.7 s at `Sym`.
8. **The tests can go red: partly.** Of 16 mutants, each new row catches the one that its doc names.

   | mutant | rows |
   |---|---|
   | start at the first; at the last; three too wide | red |
   | no walk down; walk on past a gap; skip a width going up | red |
   | `end_open` never; `end_open` without the held test | red |
   | **`end_open` at every held end** | **green, and it loses feet (m1)** |
   | the nearer end of the residual; the slope without `abs`; three too narrow; NaN starts last | green: work only, in what I read |
   | a superseded record spliced live, at three sites | green: F55 says that no row reaches it |
9. **The body's tables, for a case of mine: held in kind.** I did not run the drives. `profile`'s library
   tests ask for 121 roots at `Sym`: 37.3 s before and 9.0 s now, none different.

## Spec deviations

- The row's "Done when ... with the brackets of today" is not met (M1). The body discloses a chance of
  difference, and not this one. The row's own text has the cause: "That is not so of the widest, which can reach past the next root."
- `end_open` is not in the row's sketch. The body and the row report it.

## Rubric

- **Idiom and structure: 4.** Small closures and one helper, and the start is kept apart from the proof.
- **Test quality: 2.** Good oracle (every width in turn), but it is not asked where the search refuses, and a mutant that loses feet is green.
- **Honesty of docs and comments: 3.** The body says that the order is not proved and that it compared instead. What it says a miss costs is wrong.

## Style

Questions exercised: Q1, Q2, rA, Q4, Q5, Q6, Q7, Q8. The first two matter most.

- **`one_foot.rs:549-563`, the search trusts a guess on one side only** (Q7, sure). It doubts a start that
  is proved, by walking down, and does not doubt one that is not. That asymmetry is M1, and no comment there says that it is a choice.
- **`BRACKET_TRIES`, 158-165, and the module docs, 17-19** (Q4, sure). "A foot that spends them has no proved
  bracket" was the one way to have none. Now a foot can have none after one try. "The narrowest ... that a
  proof holds for" is no longer what is found.
- **The doubling widths are written three times** (Q1, sure): `half_width`, and the loops of `posed` at
  774 and `outward` at 818, in the same file. `half_width` is the home that they lacked, and only one uses it.
- **A held end's sign is asked up to three times** (Q1, likely): by `held_end_proved` as `HeldEnd`, inside
  the first bracket's product, and by `end_open` as `Bracket`. The last is another question than the one
  that `FootRead::Bracket` documents. The row's name says "asked once".
- **The reason on `proved`'s `#[expect]`** (Q4, sure) says that each window that does not prove the foot is
  superseded by the next. Proved windows are superseded too now. Row F55's paragraph on `falls` has the
  same age (n5). I would look at other prose about "widening".
- **`first_widening`'s doc** (Q2, likely) calls it "the first widening that can hold the root of every
  member". It is a linear estimate. The next sentence gives two exceptions, and both are of brackets narrower than it, where the harm is in the wider.
- **The bound of 24 reads in the first row** (rA, unsure) is a margin over `REFINE_STEPS`, which a
  bisection seldom spends, so some tens of extra reads would pass.
- **The comparison is not kept** (Q6, likely). The claim of no difference rests on a measurement that nothing takes again.

## What I executed

- Both searches side by side at `Interval` (136,000 draws in the table, and 3,000 before them) and `Sym<Interval>` (300), `one_foot/review_rA.rs`; an `f64` model of both (`review/*.py`).
- One file of public doors built at base and head: 123 readings.
- 16 mutants against `one_foot`'s rows, and two of them against all of `geom`'s library.
- `geom`'s and `profile`'s library tests, and 487 rows of `geom-brep`'s, with both searches compared at each one.
  All pass but `curve_pair::arc_held_rows::two_arc_held_ellipses_through_one_point_meet`, of the slow set. It is
  red for another reason: its 243 brackets are the same by both searches, it is as red with the old start, and
  main has a row for it, `main-red-two-arc-held-ellipses-refuse-a-pose-their-list-does-not-hold`.
- A `probe` build for the K sink.

Not run: the drives of the body's table, `geom`'s integration tests, `sweep`, `topo`, `editor-core`, any slow
row, clippy and the gates. Periodic splines and spiric carriers were not drawn.

The source on this branch carries the probes and the mutant switches (`rA_MUT`, `rA_COMPARE`). It is not for merge.
