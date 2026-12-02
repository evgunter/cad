# EMBEDCORNER — a corner of two curves read as one run (implementer brief)

Unit: `work/embedcorner/a-corner-of-two-curves-is-read-as-no-run.md`
(P0, M). Branch `embedcorner/curve-corner`. Review tier: **dual** (two
reviewers): the reading's first attempt (PR 7320's `curve_onward`) was
unsound in a way no suite row caught, so the logic is especially tricky.

Read first, in full: `docs/prompts/implementer-discipline.md` (binding),
`CLAUDE.md`, `work/embedcorner/program.md`, the unit's row (its whole
body is the spec: "What is needed" and "Acceptance, scope and what the
build must hold" bind you), and the module docs of
`crates/topo/src/injective.rs`.

## Re-measured on main (2026-12-02)

Still as the row says: the four-arc barrel refuses at `f64` and
`Interval`, the compound corner at `f64`, both plane × torus across an
arc, the plane `Structural` at `beside_curve`'s unread-corner arm at
depth 40 with the torus presented (so this is not `departure`'s
both-stuck return). The three `presentation_rows` unit rows still pin the
corner unread. Measurement harness (census door `TMP_GATE`, per-site
`Structural`/`Local` stamps): branch `origin/embedcorner/remeasure-main`,
results `measure/remeasure-main.md`; take what you need into a
`MEASUREMENT ONLY` branch of your own, never into the unit's branch.

## Base

Branch from `origin/embedcorner/reach-preamble` (PR 8024, in review): it
gives the corner presentations one spelling of their reach preamble, and
it stacks on EMBED's `embed/stuck-typing` (PR 7974), which rewrites the
same functions and lands first. Open your PR with base
`embedcorner/reach-preamble`. Merge (never rebase) that branch in as it
moves; when it lands, merge its successor base and retarget
(`gh api -X PATCH repos/evgunter/cad/pulls/<n> -f base=<base>`).

**A sibling lane is live on the same ground**:
`embedcorner/converging-walls`
(`a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes`)
extends the corner presentation to a corner with a third edge in reach,
and reads two converging walls in `beside_curve`'s last arm. Your change
is the curved next edge of a corner. Keep yours to the reading of the
next edge; if you find you must change how `present_corner` or
`beside_curve` chooses among its arms, say so in the PR body and in your
report, since the two changes are then coupled.

## What must hold

- The acceptance list in the row, every item: the unsound fixture stays
  unread; the barrel as a body row, `Embedded` at `f64` in the row's
  poses; the two conic rows re-pinned to the run; the mutant (the next
  edge read with no test that its other runs and lifts are apart from
  `R`) goes red on `a_curved_next_edge_that_comes_back_into_r`, run and
  reported; the periodic chart out of scope and refused; `graph_run`'s
  `closed = false` for a closed-conic next edge handled as the row says.
- Body rows ask the program's five poses (as built, turned about a
  generic axis, a hundred units out, mirrored across a generic plane,
  non-dyadic coordinates) at both scalars, or pin the refusal at its
  named exit (`program.md`; mirrored fixtures complete their image's
  rows).
- Measure the census tests the row names, and the 42 plane × cylinder
  tests of `a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving`
  (the compound corner is among them), before and after, through the
  census door; and the tour walk (`demos/tour`, `embed_walk`) before and
  after. Report what moved.
- §5: the sweep, its blind spot, the hit list.

## Mechanics

- Lane `embedcorner-curve-corner`. Worktree
  `~/.local/share/cad-work/embedcorner-curve-corner/` (via
  `local-scripts/new-lane.sh` if you are in a shared container, else
  `git worktree add`); `CARGO_TARGET_DIR=/home/user/embedcorner-curve-corner-target`;
  private scratch `~/.local/share/cad-work/embedcorner-curve-corner-scratch/`.
  Heavy cargo through `local-scripts/with-build-slot.sh` where another
  lane shares the box; never pipe a slot-wrapped command through
  `head`/`tail`.
- Foreground rule, both halves: never end your turn while a build, test
  or CI wait of yours is unfinished; a job over 600 s goes
  `setsid`-detached with its PID recorded and is polled in the
  foreground.
- Hosted CI is the verification of record: push, mark the PR ready, poll
  its jobs in the foreground until `gate ok` concludes. A red that is
  already red on your base is inherited: show it red on the base's own
  run and carry on.
- `python3 scripts/work.py territory --base origin/embedcorner/reach-preamble`;
  state the couplings in the PR body. PR title
  `embedcorner/curve-corner: <what it makes true>`; the body is the
  record of the change; end it with your harness's attribution lines.
- Do not merge. Push after every coherent step.

## Report

≤150 lines: PR and head sha; what the reading is and why it is sound
where the removed ladder was not; acceptance item by item; the mutant's
result; what moved in the census and the tour; the sweep; rows filed;
CI state.
