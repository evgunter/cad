# Review: a spline joint's gap, and a boundary row, are held from both sides

A single review, **full**: falsify the claims below, and run what a reading does not settle. Read `briefs/reviewer-common.md` first. The PR number, the frozen head and the merge base are in your prompt.

Row: `work/scalar/a-margin-less-a-bound-answers-the-side-the-bound-does-not-show.md` (P1). Its last section says what was done at each site. Earlier parts of the row are merged; review this PR's change alone.

## What changed

A margin that is an *upper* bound on a length was decided on both sides, so "past the band" was said where only the bound is past it. Two sites could be told:

- **A spline chart's joint** (`crates/topo/src/pcurves/decision.rs`, `JointStep`, `spline_gap_closes`). The gap was a parameter difference times the chart's sup stretch. Now the sup stretch can only close a joint, and what parts it is the distance from the exit to an evaluated point of the straight chart step, in one decision (`k_stats::decide_measured`). A fit on the joint is asked for an open gap too, and not for a definite one alone.
- **A chart's row at a domain end** (`crates/geom-brep/src/nurbs_iso.rs`, `iso_boundary_row`): the same, over the points of the two rows.

Beside them: two sentences on sites where a definite answer misleads nobody, a doc of `MAX_REFINE` that was false, and a new P2 row for the cap that it is.

## Claims to falsify

1. **No refusal turned into a pass, and no pass into a refusal.** The first by the argument that a joint closes by the same bound as before. For the second, follow each reader of `PinMiss::{Discontinuity, FitGap, Escalated}` and of `IsoRowError::{Interior, Escalated}` to its last caller. **Is there one that goes on to another lift, branch, end or candidate after a definite answer, and gives up at an escalated one?** A sound body that passed that way on main is refused now. Look for `or_else`, `.ok()`, a `match` with a wildcard, and a search over lifts. This matters most here.
2. **A definite gap is one.** Build charts where `reach` is past the escalate threshold and the two images do meet as a joint should: a closed net whose period the chart states, one whose closing was not decided, a step that a lift carries past an end, a free channel, a fold. A gap called definite is a defect of the body at rest (`LoopDiscontinuity`) and a torn face to a Boolean, so a wrong one is a wrong answer about a sound body.
3. **`on_domain`**: the copies of a point "a period back". Both copies of a value at an end lie on the domain, and at a corner there are four: is each a point of the same step? A copy a period off is the same model point only where the net closes there to within what?
4. **The lower bound at each scalar.** At `Interval` a box that straddles a domain end is read at no copy, and `reach` falls. At a dual, `structure_ends` may answer nothing: is `reach` then nought, and the joint undecided where `f64` calls it open? Run the slow-side rows at every scalar the lane has.
5. **`iso_boundary_row` evaluates the net at a parameter outside its domain** where the asked one is past the end, and `JointStep::reach` says that a chart "bounds nothing off" its domain. Does `eval` extrapolate or clamp there, at `f64` and at `Interval`? Is the distance between the two rows' points then what the refusal says it is, and is the upper bound (the sup stretch, over the domain) still one? Take rational nets too, where a weight can vanish off the domain.
6. **One question, one decision.** `JointStep::decide` asks each channel, and each asks the whole step's reach. Is there an input where one channel answers definite and the other is asked no more, though asked first it would have answered otherwise? Do two duals or a re-valuation read a different number of margins than before (`crates/editor-core`'s re-valuation rows; `tools/k-lint`)?
7. **The fits.** With the joint's own read open and a fit on it, the refusal is now `FitGap` where the fits' read is within, else the joint's own escalation. Does any case that escalated on main now claim the body's defect?
8. **Counts and sizes.** Four parts of a step and four of a row: name a chart where more parts would change the *side*, and say whether the answer there is only an escalation. Is the evaluation's own rounding under the band for a part some thousands of metres from the origin at the least admitted ε?

Take the lengths beside ε at the default, at 1e-6 and at 1.37e-12.

The mutants are named at the head of `slow_side_joint_rows.rs`. Try one of your own on each of: the period shift, the `free` channel, the clamp to the domain, `moved`.

The style lane is the other half: are the docs of `JointStep` and `spline_gap_closes` plain, true, and no longer than they need be?
