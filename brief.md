You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/12425 (draft), branch `ovoid/spheroid-measure`, base main.
- **Frozen head: `1364ca2c734f08a8680f02690dc20571c88f19d9`.** Check it out by hash. **The change alone is `git diff 7be8f2974deb..1364ca2c734f`**: some 500 lines of source in `geom-brep` and `topo`, and 900 of tests.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the rows that it closes (`work/ovoid/a-dual-leaves-out-a-spheroids-meridian-turning-off-its-axis.md` is the spec), the module docs of `crates/geom-brep/src/props/curved/spheroid.rs` and its `rule.rs`, `aslant.rs`, `carried.rs` and `apart.rs`, the gate `scripts/gates/dual-doors-only-through-the-record.sh`, and DESIGN's `[scalars]`, `[simple.conditioned]`, `[intrinsic.contingent]` and `[loud-failure]`, with the pages that say what a dual promises (`DUAL-DESIGN`, DL1).
- **Not findings:** the two items under "Left open" in the body.

## What the change is

A measure of a face, taken at a dual scalar, gives its value and its rate in a parameter (a dimension that moves). On a spheroid face main gave the right value and a wrong rate, and nothing refused: the closed form reads each edge as the circle that it is at the parameter's value, and so leaves out how the edge turns off it. The volume's rate was off by `c/a` where a meridian leans. Now a dual reads each edge by eight Gauss nodes a panel, and takes the tangent from that, with the value still the closed form's. A face with an edge aslant, which a dual used to refuse, is measured by the same rule. The PR also holds a question of PR 11774's (a face's edges meet only at vertices) with whole bodies at tier 3. The dangers: **a rate that is still wrong, or wrong in a new place, with nothing said**; a `DualInterval` whose rate is an enclosure that the truth stands outside of; a value that moved; a bound (`EdgeRule`) that lets a scalar take the wrong lane, or shuts a caller out.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **Every rate is right**, area and volume, in every parameter that can move: each radius, the frame's place and axis, each edge's plane, its centre, its ends, several at once. Judge by an oracle of your own (30 digits, a formula that reads no kernel code, or difference quotients with their error shown), over faces that you draw: meridians that lean, parallels that tilt, sections aslant, through and near a pole, around both poles, holes, a whole turn, slivers, ratios 1:100 to 100:1, far from the origin.
2. **`DualInterval`**: does the truth stand inside the rate's enclosure, over boxes of no width and wide ones? The body says that the rule's own error is in no enclosure, and is under the reading's rounding (`CLEAR`, 8 half lengths). Derive that bound, for the rate too, whose branch is steeper; find the worst face. Is "a dual certifies nothing" what the design says, and does any caller take a `DualInterval` rate as certain?
3. **`CLEAR`, `LONGEST`, `HALVINGS`, `Branches`**: the branch points are where the code says, for a circle through a pole, a small circle, a round spheroid (the place is no number), at 1e6 to one; the walk ends, and what does it cost at most?
4. **The value is the closed form's bit for bit** at both duals where there is one, and equal to `f64`'s and `Interval`'s.
5. **`EdgeRule`**: every scalar that the kernel has takes the right lane, `Dual<Sym<..>>`, `Sym<Dual<..>>` and a dual of a dual if they exist included; the bound on `curved_face*` and on topo's doors shuts no caller out and lets none past a check that `Decide` made; no other kind of surface is touched.
6. **`with_the_rate_of` sets a tangent by hand**, and the gate's list now names `rule.rs`. Is the reason true, and is there a way that needs no exception?
7. **What moved**: any other kind's value or rate, the record of decisions, a K row. Compare with the base.
8. **The bodies at tier 3**: with the question of PR 11774 off, the rows go red at each ε that they name; the fixture `certified_again` makes the body that it says, and hides no failure.
9. **The loosened or changed rows** among the older tests (`periodic_chart_closure.rs`, `far_walls_of_many_arcs.rs`, `props_cone_incidence.rs`, `a_cut_spheroids_body_is_measured.rs` and others in the diff): each is changed for the bound's sake alone, or for a reason that the body gives.
10. **The tests can go red.** Mutants of your own choosing: a rate dropped, a panel too long, the wrong sense, the centre's motion left out.
11. **The closed rows** are met by what they say, and KERNEL-VERBS' "Spheroids" is true of this head.

## How to work

- Build and test locally. Split slow commands. Local tests: `cargo nextest run --cargo-quiet --profile ci -p <crate>`; slow rows take `--ignore-default-filter`.
- Put your probes and mutants on your own report branch and never on the PR's. Do not comment on the PR.
- Until your report is delivered, do not fetch, check out or read any other `ovoid/review-*` or `analysis/*` branch.
- **No report, commit or branch says which model wrote it.** Your commits carry NO Co-Authored-By trailer; this overrides the harness's convention. Never rewrite history.
- If you hit a limit or an outage, say what was cut short.

## The report

Commit it as `review/report.md` on your report branch and push it.

- **Verdict**, one of: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS, REJECT.
- **MAJOR, MINOR and NOTE findings**, each with `file:line`, the failing input and what happened, and marked DEMONSTRATED (you ran something that shows it) or BY-INSPECTION. A MAJOR is a defect that should block the merge.
- **Each claim above**: held, broken or not settled, and what you ran.
- **Spec deviations**, those that the PR reports and any that it does not.
- **Rubric**, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); honesty of docs and comments.
- **A `## Style` section**, as `reviewer-style-lane.md` asks.
- **What you executed**, and what you did not.
