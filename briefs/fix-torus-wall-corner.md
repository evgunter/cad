# EMBEDCHART — fix pass: torus-wall-corner (PR 8053)

You are the **fix-pass implementer** for PR evgunter/cad 8053, branch
`embedchart/torus-wall-corner`, reviewed at head `d9a75f535e`. Both
reviewers returned **APPROVE-WITH-FIXES**, with no false certificate
found.

Read first:
- `briefs/trace-then-fix-common.md` (same branch): mechanics, local-run
  limits (dev profile at opt-level 1; release builds run out of memory)
  and PR conventions;
- the PR body and its diff.

Reviewer probes, take what you need:
- `origin/embedchart/torus-wall-corner-review-A` (`3c7ff20938`): probes
  `review_a_p1..p3`, mutants under `REVIEW_A_MUT`;
- `origin/embedchart/torus-wall-corner-review-B` (`5a850ddeeb`; probes at
  `4816946515`): `review_b_*` rows, mutants under `RVB_MA`…`RVB_ME`,
  census in `measure/review-torus-wall-corner-B.md`.

Land probes as proper rows with names that say what they pin. Do not
land `probe_`/`review_` names or mutant switches.

## Fixes (all required)

1. **Merge `origin/main`** with a merge commit, never a rebase. PRs
   8028, 7974 and 8024 merged under you; `injective.rs` conflicts.
   - `present_curved`'s run arm is now a `match` on
     `GraphRun::{Line, Alone, Curve}` (`curve_onward`). Only
     `GraphRun::Line(share)` takes `run_params`.
   - `Unpresented::Structural` carries a `Stuck` site: retype every
     `Structural` in `present_walls` and `ran`, and the re-pinned rows'
     assertions.
   - With 8028 in, `reading` sends every wall/wall corner to
     `Reading::Walls` before `curve_onward` can try it, so a wedge is
     typed `Structural` and never offered to `curve_onward`. Do not
     change that here; append a dated note on the filed wedge row
     saying so, with the site.
2. **`run_params` reads the share in the wrong unit** (B, MINOR-1).
   `line_onward`'s `share` is a chart length (radians; `straight` gives
   a unit direction), but `run_params` treats it as a fraction of the
   edge. Measured: 0.010 rad held gives parameters 0.005 on a 0.5 rad
   parallel and 0.020 on a 2 rad one. Convert it, and rewrite
   `a_runs_share_of_a_parallel_has_the_parameters_of_its_range_from_the_vertex`
   to take its share from `line_onward` rather than hand it in. Show
   B's MC mutant now leaves rows green and the old reading red.
3. **`R` holds the run's `u` reach** (A, MINOR). Mutant `noxhull`
   (`x = cu`) leaves every PR row green. Land A's P2 (a tall thin cell)
   as a row that asserts `R` holds the run. Show it red under the
   mutant.
4. **The two-wall zero's parameters and `t`** (B, MD). Swapping which
   column is each edge's far one moves the zero's parameters out of
   `E`'s span and no row goes red. Pin them.
5. **`whole_turn(x) || whole_turn(a)`** (both). `whole_turn(a)` is
   implied by the copy check; delete it or label it a defence with the
   reason. `whole_turn(x)` is load-bearing in principle: build the row
   where it decides (two walls whose `u` ranges together pass a turn),
   or label it a defence if `only` always refuses first, with the
   argument.
6. **Docs that rotted** (both, sure):
   - `Pieces` (~:7275): walls now reach it through `present_curved`;
   - `monotone_run` (~:7661): the every-piece check is load-bearing for
     a wall (`u` turns at `t = 0, π`); say so;
   - `apart` (~:7792): the torus's `v` is now an other axis;
   - `wind` (~:5264);
   - `Form::of` (~:4713): "only through a corner" is dispatch order, not
     a type. Make it a checked fact or say what enforces it;
   - the `Reading::Wall` fallback (~:6045): it re-reads through
     `present_curved` on any `present_wall` error, `Local` included.
     Say so, and why that is sound.
   Sweep `graph_read`, `Ends` and `narrowed` for the same class.
7. **One home each:** `const REACH: u32 = 8` (~:5704 and ~:7448), and the
   `held` closure (~:5461 and ~:5676).
8. **`Reading::Line(ChartCurve, bool)`.** The bool is the torus kind
   decision, moved to stay under the cover-kind-match pin. Make it a
   named type that says what it decides, or argue in the PR body why
   the bool is the right shape. Do not raise the pin.
9. **Body rows.** `a_torus_wall_corner_waits_on_the_planes_side` and the
   pierced ring cannot see the two-wall reading. Either add a body row
   that reaches it, or say so in each row's doc and why it stays.
10. **The PR body's census claim.** "0 lines" of verdict diff is
    inexact: B measured four keys whose refused pair or receipt moved
    (all still `Refused`, same kinds, same counts). State it as
    measured.
11. **Name nit:** the test helper `presentation_rows::run_on` shares its
    name with the module-level `fn run_on`. Rename the helper.

Evidence only, no change: B's NOTE-5 (reflex `wall_corner` with small
`du` refuses `Structural` where the `u` column is `Local`) belongs to
`a-curved-cell-is-typed-structural-where-one-column-is-and-the-other-is-local`.
Append it there as a dated note.

## Done when

- Everything is pushed and CI is run.
- The PR body is updated in place: a "Review fixes" section, and the
  mutants table extended.
- `python3 scripts/work.py lint` passes.
- Your final message lists each fix with its commit and evidence. It
  does not name your model. Commits carry no Co-Authored-By trailer.

Do not merge.
