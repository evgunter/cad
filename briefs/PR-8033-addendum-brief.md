# PR 8033 — addendum review at `70bacbec5e89037d8894981aad62aea7dbcdb2eb` (your delta review was of `e9e285cdbf14`)

The same brief for both reviewers. You still work alone: read no branch
under `analysis/`, nothing of the other review, and of PR 8033's thread
only the description and what this brief names. Your report names no
model and no other lane.

Both delta reports were APPROVE-WITH-FIXES. Their adjudicated findings
went to the implementer as two lists, which did not say whose each was:
`briefs/PR-8033-delta-first-report-ruled.md` (items 1 to 9) and
`briefs/PR-8033-delta-second-report-ruled.md` (items 10 to 16), with four
later rulings beside them: `PR-8033-delta-finding-1-ruling.md`,
`PR-8033-item-14-ruling.md`, `PR-8033-halving-depth-ruling.md` and
`PR-8033-depth-20-additions-ruled.md`, then `PR-8033-merge-main-again.md`
and `PR-8033-1e-12-rows-ruled.md`. All are on this branch
(`tesslane/review-brief-ruled`). Some of it is yours and some you have
not seen. This addendum is the WHOLE of what changed since the head you
read, the merge of main included.

**The delta.** `git fetch origin tesslane/projected-spline-trims main &&
git checkout --detach 70bacbec5e89037d8894981aad62aea7dbcdb2eb`. The head
holds main at `56e1786ff69`; the unit alone is
`git diff 56e1786ff69 70bacbec5e8 -- crates demos .config work`
(40 files, +2,782 −383). First-parent since your head, oldest first:

- `7a7d591ff3b` merge of main (no conflicts)
- `b0ca9a693ac` **a wide part is halved and read on its hull lever**; the
  quarter at every turn, a turn-spread row, the search floor re-taken
- `c91180539a2` the first delta list: search images cut at non-knot
  breaks, one home for the charts, a static depth witness; the
  farthest-control refinement dropped (no row read it)
- `24cb41990c5` **the torus's tube lever: a part is halved against the
  core circle too**; a meridian quarter at phases, a meridian family's
  spread, a net at the float range's end
- `42a42e229f6` **the halving depth is 20** (it was 6); an arc a search
  drew 0.002 from a pole is a row; the spread rows' allowance; a test
  group of two for the section-trim rows
- `a8ea8453111` **a part's restrictions are budgeted (512)**; the spread
  residue filed
- `ebff4e8c045` the budget's and the allowance's docs; the
  budget-spending row
- `7d8748d4ffe` the section-trim rows' times, splits and peaks at three ε
- `7ebb57406d4` tracker
- `9703a2ac047` merge of main at `56e1786ff69` (two conflicts: the `ci`
  filter line of `.config/nextest.toml`, and a tracker row both sides
  appended to); two P4 rows filed
- `70bacbec5e8` four section-trim rows stand down at ε 1e-12; their
  schedule filed

## What changed in kind

One delta review found that the restricted lever is frame-dependent: a
one-span rational quarter of a parallel, turned by τ about the axis,
read a bound 1/τ times the true speed (sound, and up to thousands of
times loose; in the mesh a false "near a pole" cause on a sphere and
about that many times the chords on a cylinder). The cure, measured
before it was built and ruled by the orchestrator: **a part is halved
while its upper bound on ρ exceeds twice its lever, to depth 20, and the
lever is the hull's**; on a torus's tube the same against the core
circle. Depth 20 brought two additions: a budget of 512 restrictions a
part (`PART_RESTRICTIONS`), whose exhaustion does what the depth cap
does (the rest is read as it stands; no refusal of its own), and a
spread allowance of 2.0 in the turn-spread rows.

## Claims to falsify

1. **The halved bound is sound and its looseness is bounded.** No
   answered ask is under the image's true speed, at any turn of the chart
   frame, on any chart, on any admitted net. The implementer's survey:
   300 seeds at depth 20, 2.4 million asks, none refused, none under;
   bound over true at most 1.214 to 1.381 by sphere band, 1.306 cylinder,
   1.497 torus tube (1.582 bound/true), 1.335 cone tilted. Turn your own
   probe on it, and on what the survey does not draw: a part whose
   halving ends on the cap with the ratio still open, an image tangent to
   a parallel, a net whose weights or knots sit near the float range's
   ends, a meridian arc round the tube near the core circle.
2. **The budget.** Exhausting 512 restrictions reads the rest as it
   stands and stays sound: the row is
   `a_net_beside_a_torus_core_circle_spends_its_budget_and_is_bounded`
   (519 counted, azimuth bound within 1.2). The count has no reader
   without a seam, so the row is held BY THE CLOCK (2 s; 5 ms with the
   budget, 18.7 s without). Is a clock an honest holder here (what does
   it read on a slow runner; what would hold it without one)? Is 512 a
   margin or a fit (the most any surveyed part took: 93)? Does any
   admitted net spend the budget and come back loose enough to matter in
   the mesh?
3. **The allowance of 2.0 is the orchestrator's judgement: attack it.**
   The measured spread over 24 turns is at most 1.497; the docs give the
   halving factor as the reason for 2.0. Is 2.0 derived or fitted; is
   there a turn, a chart or a net where the spread passes it (one hosted
   seed passed the earlier 1.5 at depth 6: arc 58, now a static row)?
4. **The mutant table: 21, of which 19 are caught and 2 survive.** Check
   it as before (each caught mutant red on the rows named), then the two
   survivors: (a) "a restricted control that does not certify is boxed"
   (said unreachable by any admitted net); (b) NEW, **"the image's piece
   breaks not cut at"**: with parts halved to depth 20 no row, search or
   corpus cell reads the cut, and the corpus is bit-identical without
   it. The cut was NOT removed (the mint's sector condition is certified
   on those pieces; every number was taken with it) and a P4 row
   schedules its deletion
   (`tesslane/a-projected-nets-parts-are-cut-at-piece-breaks-no-row-reads`).
   Decide: is the cut dead, or does something sound rest on it that no
   row reads? Five mutants are held one row deep (the PR body lists
   them): is any of those rows one a refactor would plausibly drop?
5. **What moves.** Against `e9e285cdbf14`: four cells, the turned ball at
   δ 1e-3 (2830→2826, 2820→2818, 2910→2908, 2740→2736). Depth 6 → 20 and
   the tube halving move nothing on the fitted corpus (58 bounds
   bit-identical, 72 cells identical, cost unchanged). Against main
   `56e1786ff69`: only faces with a projected-spline boundary differ.
   `mesh` whole with its slow set is 590 of 590 on the head.
6. **The two merges of main.** No count of this unit's moved under
   either. In the second, the `ci` filter line is main's with this
   unit's one rename, nothing main removed came back, and both appended
   sections of the tracker row stand whole. PR 8301 (merged) changed
   `curved::grid_counts` and `walk::loop_polygon`'s return type: nothing
   of this unit reads either wrongly.
7. **The rows at ε 1e-12: the orchestrator's ruling, attack it.** The
   seven `spline_section_trims` rows cost 171 to 1,543 s each at 1e-12
   (a quarter the booleans, three quarters the row's own checks; peaks
   to 6.5 GB inside the booleans). Ruled: three run there in full (the
   turned ball, the ball centred outside the wall, the cone against a
   ball), four stand down at 1e-12 saying their measured time and the
   date they last passed, all seven run at 1e-9 and 1e-6, and a P3 row
   schedules the gap
   (`tesslane/four-section-trim-rows-are-not-run-at-eps-1e-12`). The
   implementer used `test_utils::vacuity::stood_down` with
   `kernel_limit::at_row` and not `loud_skip_marker!` (which is
   whole-binary and cannot key on ε): is that the right door, is the
   stand-down loud in the log, and does it stand down ONLY at 1e-12?
   Are the three kept rows the right three? The `section-trims` test
   group runs two at once on the basis of a 16 GB machine; the hosted
   runner's memory was not read. Read the hosted run on this head for
   what the 1e-12 job actually took.
8. **Items 1 to 16 as the two lists asked.** In particular the ones not
   done to the letter: item 7 (two comparisons kept apart, as sentences;
   the memo filed P3), item 9 (`rate_rows`' `slope` not unified, named),
   item 10's second arm (unreached, a sentence at the arm), item 11 (the
   next-stretch's-levers mutant caught by the nets search only), and the
   unproved-lemma paragraph, which STAYS naming
   `a_net_through_the_axis_refuses`.
9. **Seen and not cured.** A quadratic with subnormal weights refuses
   `ThroughSingularSet` half a unit off the axis (sound, a false cause;
   read at depth 6 and not re-read at 20; P4 row
   `tesslane/subnormal-weights-read-through-singular-set-off-the-axis`).
   Re-read it at depth 20 if cheap: can a user's body carry such a net?
10. **What ran on which tree is as the PR body says**, and the reds are
    main's: seven on the first merged tree, each red on `1c22b9c7ec`
    alone (geom-brep 2, geom 1, geom-core 3, test-utils 1). Hosted CI on
    this head: read the run record at the step level, not the job names.

Beside these, the style lane in full on the addendum
(`docs/prompts/reviewer-style-lane.md`): above all whether the cure
mints a second instance of what it cures (two halving loops, two levers,
two budgets kept in step by hand), and whether `speed.rs` read end to
end still tells one story.

## Report

Verdict (APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS); findings by
severity with names and `file:line`, each DEMONSTRATED or BY-INSPECTION;
per claim, what you ran and what it showed; what you did not run; the
rubric as before. An interim at 45 minutes, at once if anything is a
MAJOR. Keep builds in your own target directory outside the checkout and
your scratch files in a directory of your own.
