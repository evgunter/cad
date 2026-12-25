# Review of PR 11169 at 61a343ac7

**Verdict: NOT-MERGEABLE-AS-IS.** There are two MAJORs, and MAJOR 2 is a regression against main. The idea is right and the gain is large, and both faults sit in `nearer` / `covering`.
Probes: `review/tied-feet` at c427b0d1b, in `crates/geom/src/curves/on_carrier/review_rows.rs`. Base for every comparison: 375b0d436, the merge base with main.

## MAJOR

**M1. A tie followed by a DECIDED pick drops the tie's reach. DEMONSTRATED, sure.** (Sent early.)
- `Foot::nearer`, on `Pick::Positive`, returns `other` with its own reach. If `self` stood for a tied foot B, B is lost: the box decided gC < gA and never gC < gB.
- Pose: a cubic zigzag with branches at A=0, B=6e-10, C=3e-10, three pieces folded A, B, C by `least`, box y in [2.2e-10, 5e-10]. The box is On(Own) at 0.92597 with reach 8.2e-15. The member y=4.9e-10 is On(Own) at 0.07585.
- Main reads this pose the same way, so it is the PR's own defect surviving. The doc on `covering` ("every foot taken in lies within the last reach") is false for this order.
- Random three-piece folds: main 1,928 of 4,299 boxes on at their foot miss a member. Head: 10 of 2,046, and 58 of 8,432 in a longer draw. I did not trace those 10 and 58 one by one to this cause.
- `unbounded()` is lost by the same path (BY-INSPECTION, likely): it leaves `Held::Admitted(NaN)`, so a later foot decided nearer no longer sees a `Held::Seed`, and is kept clean.
- Real callers that fold more than two: `PairSection::witness` (tube pieces), `offset_derive::passes_nearest` (knot spans), and `held` itself (seed, lo, hi). My one `held` pose of this shape answered `OnRestarted` on both trees, so the fault is not demonstrated through `held`.

**M2. A closed clamped spline that moves with its point is no longer on at its join, at any box size. DEMONSTRATED at `Sym<Interval>`, sure. Regression.**
- The point is the join at every member, and net and point are translated by one parameter. Boxes ±1e-2, 1e-4, 1e-6, 1e-8, 1e-9, 1e-10, 1e-11, 1e-13: main is On(Own) at all eight, head is `OnRestarted` at all eight, through both `foot_within` and `foot`. The three members tried per box are On(Own) at t=0.
- So the box and its members part on the record at every leaf size. An open spline with the same first six control points stays On(Own) on both trees.
- Cause: the ends Lo and Hi tie. `covering` asks `jump.point_value() == Some(0.0)`, which at `Sym` reads the value channel, so a zero that holds in the symbols has a width there. The way is then the whole length.
- BY-INSPECTION, likely: recognising the closure is not enough by itself. A way of 0 still gives `Some(Reach(0))`, and `decide_lengthened` says that over a bound no distance is proved zero, so a wide box would still lose On.
- The body says this loss is right for "a box that holds the pose of the tie itself". Here the tie is two names of one point, at every member.
- Reach: `Span::read` is protected, since the end rule answers first. `PairSection::witness` (first and last tube piece of a closed clamped carrier) and `edge_join`'s `Station::on` (whole-carrier `foot`) have no such guard. I did not build a body that reaches it.

## MINOR

**m1. "Goes to either branch from one seed" is not confined to a hairpin's tip. DEMONSTRATED, sure.** Same on main. The body's "Not covered" and the filed row say the seed sits exactly at the tip. Two other ways have positive measure:
- *An ellipse.* `param_near` replaces the caller's seed by the point's own angle, and a box across the long axis takes the middle. With a=1, b=2e-8 (twenty zeros), near the tip: box y in [-1e-12, 1.1e-12] is On(Own) at +0.0075 with reach 1.7e-15, and its member at -0.9e-12 is On(Own) at -0.0075. No choice of seed avoids it. With b under 2e-9: 216 of 1,093 boxes that are on miss a member.
- *A seed with a width.* `search_foot` starts from the seed's middle. Seeds ±0.02 to ±0.3 wide: rational hairpins 216 of 768, zigzags 486 of 920. I did not check how wide the callers' seeds get in a real drive.
- The row should be widened to "the search's start is chosen over the box". The F55 text ("two feet that a box ties are one with a reach over both") does not cover it.

**m2. Five of my six mutants of `nearer` / `covering` / `held` survive geom's 66 `on_carrier` and `one_foot` rows. DEMONSTRATED, sure.** Survivors:
- the other foot's own reach dropped from `there`;
- the kept foot's own reach dropped (`there` alone);
- the clamped-closure arm removed (no row closes a clamped spline here, which is how M2 got through);
- the "one stated parameter" guard removed;
- the `Held::End(a) == Held::End(b)` guard removed.
Killed: no covering at all (2 rows red).

## NOTE

- **n1.** `held` compares each end with the box's kept foot only. Where `open` and `Positive` meet, a member that never read `next` holds a larger gap, so it may search from `hi` where the box skipped it. The window looks to be rounding-wide. BY-INSPECTION, unsure.
- **n2.** `passes_nearest` hands out `seed()` and `gap()` of a `least` with no reach, and `feet_of_span` makes a section's span from them. It is outside this reach, and older than the PR. BY-INSPECTION, unsure whether it matters.

## The claims

1. **False**: M1, m1. `settle`'s `farther`: where the box is On its gap is within the zero, so no member drops its admitted foot there. No fault found by reading.
2. The bound held wherever I read it: `speed_sup` is over the whole carrier, and `|turn - apart|` stays a bound past one turn. It fails to *recognise* a closure (M2). A shorter way that leaves the hold crosses both ends, which `Span::place_on` has already decided apart.
3. Holds for one step: infinity becomes NaN in `Reach::metres`, and a margin under it reads no sign. `nearest()` ignores the reach, but answers only on a line or circle. `Span::read` and `return_steps` hand `t` on without the reach; `place_on` argues why that is safe for the first. Lost in a chain (M1).
4. Holds by reading. My hunts drew no Off box, so they say nothing here.
5. Holds by reading: `Probe` and `f64` are Inexact, and a dual and `Sym<T>` inherit T's.
6. **False**: M2. Plain `Interval` joins read the same on both trees in 24 poses.
7. Held in the draws: 674 restarted boxes, up to 12 members each, no restarted member more than 3.5e-9 away.
8. See m2.

With one point seed, zigzags, rational hairpins and flat closed loops gave 0 misses in 2,569 boxes on at their foot. Main's tallies were identical there, so those three draws do not exercise the change.

## Style

Exercised: Q1, Q2, Q3, Q5, Q7. Q4 and Q6 only in passing.

- **Q1, matters most.** `on_carrier.rs` `covering`: "greatest speed over the parameters' distance" is a looser second spelling of `carrier_speed::length_hi(c, a, b)`, which bounds the same length piece by piece. *sure*
- **Q1.** `covering` decides for itself whether a clamped spline closes, by evaluating both ends. "Is this carrier closed" deserves one home; I would look for others that compare a domain's two ends. *likely*
- **Q1.** `pair_pose`'s `arc_from` also takes "the shorter way round" at the greatest speed, for conics (half a turn). Parallel, not a copy. *unsure*
- **Q2/Q7, matters.** "Stands for others" is encoded by overwriting `Held` with `Admitted(Some(reach))`. A closed form or a held end then claims that a search admitted it, and `nearer` cannot tell a widened foot from a found one. That is what lets M1 happen. A type could carry it. *sure*
- **Q2.** `Held::End` was split from `Model` for one guard in `held`, which no row pins. *likely*
- **Q5.** F32 now says that the kept foot "stands for every member's" and rests "by construction". M1 makes both untrue. *sure*
- **Q3.** `a_tie_at_one_place_stays_on` says that it covers "a turn's ends", but only on an ellipse. *sure*
- **Q7.** `nearer(self, other, open: bool)` takes a bare flag whose meaning lives in the doc. *unsure*

## Rubric

- Idiom and structure: **3**. Small and well placed, but the widening is not visible in the type.
- Test quality: **2**. The poses are real, but five of six mutants live, and no row has three feet or a closed clamped spline.
- Honesty of docs and comments: **3**. The body is candid about costs and gaps. The fold sentence, F32 and "exactly at the tip" claim too much.

## Deviations from the body

- "The kept one now stands for both": not across a later decided pick (M1). Silent.
- "Lasts at every size ... which is right": not right at a join (M2). Silent.
- "Not covered: a hairpin's very tip": disclosed, too narrow (m1).

## Run and read

- Ran, geom only: my rows on both trees (six families of 1,500 boxes, 4,500 and 18,000 three-piece folds), the join poses at `Interval` and `Sym<Interval>`, and six mutants against 66 rows.
- `review_a_third_foot_...` is red on purpose. The join, `held` and slender-ellipse probes print and assert nothing. The mutants are not on the branch.
- Read only: the callers in geom-brep and topo, `solved.rs`, `steer`, and F32 and F55 as the diff shows them. I did not read `docs/ERROR-DESIGN.md` E6/E12, or `one_foot.rs` whole, or grep editor-core and sweep beyond their calls. No suites run.
