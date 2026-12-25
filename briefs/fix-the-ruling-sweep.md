# Fix pass: PR 11077, the ruling sweep on the value channel

The review is `briefs/reports/review-pr-11077.md` (APPROVE-WITH-FIXES, on `ca8adc54f8d`). Its main result is yours: over 6,000 runs at the four numeric scalars nothing moved to the bit, and the time is the same. I read F1 in the code, and it holds.

First merge PR 11072's head in (its `crossing` is now the double root, by `coefficients`), since F1 is mended with it.

## In this PR

1. **F1, the MAJOR. A touch is placed at the angle that the search happened to pick, and that angle decides for the whole box.** At a fixed angle each member has its own meeting for an arc or a loop, so a witness there is one of each member. A touch is not: at the fixed angle most members have no meeting at all. So `held(at)` in `cones.rs` answers "past the region" over a box some of whose members touch inside it.

   A touch and a crossing are one object, the double root of `Δ` at a core's middle, and the closed form of the ruling holds for both (your own doc says it: the shared tangent plane holds `w`, tangent from inside or from outside). So give the point one home:
   - part `RuledCone::crossing` in two: the ruling and the double root on it, for either kind of tangency (a name that says so, not "crossing"), and the slopes, the form and the rest, which only a crossing has. A touch has no real slopes, and `max(0).sqrt()` would invent a pair;
   - the loop over `swept.touches` in `cones.rs` asks the first for its point, for a touch and a crossing alike;
   - the docs of `crossing_azimuth` and of the `unreachable!` for a sphere speak of a tangency, not of a crossing.

   So the touch has a true tangent, and `Chosen::on` is the witnesses' alone. Correct the body and the witness row, which say that the touch goes the same way as the witness.

   **Rows**: the review's pose (its patch, at the end of the report) as a test. It is not told at ε 1e-6, so say what it does there. Pin the touch's enclosure too: the `f64` members' touches lie inside it.

   **Compare**, since the point moves at `f64` as well: random pairs that touch from outside, a cone against a cylinder and against a cone, the old point against the new and both against the point that the pair was built on; ω down to 1e-4 between the rulings; and a walk toward a touch along a whole ruling (the cylinder's axis closing on a ruling, a partner's apex closing on the touch), to see that no older answer becomes a refusal of the pick. You did this for the crossing. Three ε.

2. **F3. Nothing pins what the PR changes.** Two mutants stay green. Add:
   - for each kind of pair, `Chosen::on(&ruled)` at `f64` is `Chosen::at` bit for bit: red where `on` reads the other sheet;
   - one of the review's `Sym<Interval>` poses that the base refuses and this answers (its F2 has 58), with the members agreeing: red where a cell's end is an unknown again.

3. **F2. The body.** "Nothing moved" is not true at `Sym<Interval>`: of 754 random poses 58 are answered that were refused, and all agree with their members. That is what a place is for, so say it as a gain, with the review's table. None went the other way.

4. **F4. The witness row's open question has its answer.** A dual reaches `Chosen::on`: `topo::subtract` of two crossing rods (r 1 and 0.6, 0.05 off centre) at `Dual64`, twice, and then the Boolean refuses `NoLane`. Say so on the row.

5. **S2.** `SectionComponent::witness` and `pad` still say "in closed form" and "zero for a closed form". Say what a swept witness is. **S4**: an arc and its witness go in one list of pairs, not in two that are zipped. **S6**: the view of the branches is taken once, outside the loop. **S7**: one line that says when `Branches`' projection runs. **S9**: the wrap.

## Not to be done

- **S1** (a rule on `on`'s readers that nothing holds): after F1 only the witnesses are left, and the witness unit, next, takes the method away. If it does not, it comes back.
- **S5, S8**: as they are, unless you see a form that you like better.
- **F5**: main's, and each has a row.

## Before it merges

`geom-brep`'s fast set and the new rows at the three ε on the final head; then `topo` and `sweep`'s fast sets, since a touch's point moves by rounding; clippy, the gates and the doc gate. At the old head all is green here: `geom` 866, `topo` 6,670, `sweep` 3,133, clippy. I read the delta myself; no second review.
