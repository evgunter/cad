# PR 8033 — the second delta report's findings, ruled (2026-12-05 03:08Z)

Both delta reports are now in (both APPROVE-WITH-FIXES). This file
holds only what the second adds to
`briefs/PR-8033-delta-first-report-ruled.md` and to finding 1's
cure. Same one push.

What held, executed by this reviewer: 61,539 answered asks (weights
to 1e-6..1e6, breaks an ulp either side of a knot), 0 under the true
speed; 29,708 asks on minted conics, 0 under; `mesh` ci set 476/476
and `sweep` ci set 3,027/3,027 with every base digest line on the
head.

## Fix

10. **Two refusal arms have no row** (demonstrated; the first report
    found one of them too). Deleting
    `if !(sup.is_certified() && sup.hi().is_finite())` in
    `net_stretches`, and emptying the arm for a restricted control
    that does not certify (added at 8ca6a0e4cd), each leave every row
    green. For each arm: try to reach it with a hand-built net
    (controls or weights at the ends of f64's range). If a net
    reaches it, that net is its row. If no net the constructors admit
    reaches it, one sentence at the arm says so and says why it is
    kept, and the mutant table lists the two as surviving with that
    reason. Do not leave them out of the table.

11. **Mutant table line 3, "a part's box is its neighbour's"**
    (demonstrated in the reviewer's spelling: each stretch given the
    NEXT stretch's levers). Only the search reds; the kink row, the
    through-the-axis row and
    `a_projected_images_bound_dominates_it_on_every_chart` stay
    green. Re-run it in that spelling on the cured tree and make the
    line name what catches it. If only the search does, say so; a
    static row is better if one of the existing rows can hold it by
    asserting each part's bound apart.

12. **The seven `spline_section_trims` rows say nothing to the
    runner about memory.** The PR's own text says more than two at
    once is killed; reviewers measured 6.3 GB and 3.9 GB on two such
    bodies at ε 1e-12 and 3.6 GB on one row. The nightly runs each
    1e-12 shard at default parallelism (`nightly.yml`, the
    `full-suite` job). Put the seven in a nextest test group in the
    `ci` profile with `max-threads = 2`, and state at the site the
    measured peak and the runner's memory the 2 rests on. If your
    final-tree peak is over 7 GB, make it 1 and say so.
    **The rows stay at every ε in this unit.** No row here stands
    down at one ε: the repo has no way for a row to do that, and
    making one is a decision about the nightly, which is not this
    unit's. I will send the nightly's owner the cost. For that I need
    from you, on the final tree at 1e-12: each row's time and peak,
    and how the time splits between the build, `tessellate` and the
    row's own checks. The two reviewers split it differently (one:
    booleans 138 s, checks 415 s on the thin rod round the pole; the
    other: the build is over 99.5% on a ball round a cylinder's
    axis), so measure, do not quote either.

13. **Why the build is 20 times slower and larger at 1e-12** (43 s
    and 0.29 GB at 1e-9 against 937 s and 6.3 GB, one reviewer's
    body). You filed a ×100 row on `sectarms` that says it is
    unreproduced. If this is that, add both reviewers' numbers and
    yours to it and take "unreproduced" out. If it is something else,
    file it (`--kind issue`, the program that owns the boolean) with
    the numbers.

14. **The class, not the instance** (the reviewer is sure on the
    azimuth, unsure on the tube). Finding 1 was a box in the chart's
    fixed frame standing in for a hull's distance from an axis. The
    cure removes it for ρ. `Levers::tube` and `norm` read the same
    boxes: the torus's core circle and the cone's apex. Measure the
    turn-spread family for each on the cured tree: minted arcs on a
    torus turned about its axis and placed round the tube, and on a
    cone near its apex; report the loosest bound over true for each
    lever. If either is loose by the same mechanism, say what the
    cure does for it (the hull lever may already cover it) and stop
    for a ruling before building more. Neither reviewer drew
    torus-minted arcs, so this is not covered by their runs.

15. **PR body, the closed overlap.** Drop "is wrong" and the sentence
    about the other review. Say which statement each form is true of:
    for the chord rule on a span of nonzero width open and closed
    agree; pointwise, with the derivative read on the far side at a
    knot, and on a zero-width ask, only closed holds; the documented
    contract is the pointwise one.

16. **The tracker row
    `a-coarse-spline-round-a-chart-axis-has-no-speed-bound.md`** is
    `closed` and the PR body's "answers each" bullet overstated item
    6. Both state the cure as it now is, with the turn family's
    number.

## Already covered, no second action

- Finding 1 itself, `QUARTER_SLACK` 1.6 fitted to one pose (the rows
  over turns at 1.2 replace it), the third chart table (item 5),
  `ThroughPole`'s doc (item 8), the search's one-piece images
  (item 1).
- The timing table in `.config/nextest.toml`: it is that file's
  convention for the slow set and stays, trued (item 2).

## Your judgement

- `net_stretches` is about 70 lines doing five things, with
  `NetUnbounded` returned for three causes. The cure rewrites it;
  split it if the halves read better apart. The refusal's doc lists
  every cause that returns it.
- The unproved lemma in `net_stretches`' doc ("that the restricted
  box of a part inherits that at every scalar is not proved here").
  The reviewer's argument: a box straddling 0 in both x and y fails
  the mint in every quarter frame, so a certified piece's box has a
  gap in one. If, on the cured tree, that is a proof you have checked
  line by line, write it in place of the admission. If the cure makes
  the lemma unnecessary, the paragraph goes. Otherwise it stays as it
  is, naming the row that stands for it.

Report with the rest, one line per item 10 to 16.
