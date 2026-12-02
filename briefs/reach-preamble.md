# EMBEDCORNER — one spelling of the corner presentations' reach preamble (implementer brief)

Unit: `work/embedcorner/the-corner-presentations-each-spell-their-reach-preamble.md`
(P1, M). Branch `embedcorner/reach-preamble`. Review tier: single FULL
review (a refactor of three corner readers, where a unification that is
not exact changes what a reading reads).

Read first, in full: `docs/prompts/implementer-discipline.md` (binding),
`CLAUDE.md`, `work/embedcorner/program.md`, the unit's row (the whole
body: it is the spec), and the module docs at the top of
`crates/topo/src/injective.rs`.

## Base: stacked on EMBED's stuck-typing

`crates/topo/src/injective.rs` is shared with EMBED, whose PR 7974
(`embed/stuck-typing`, head `e8d3e2cd5f`, with PR 7666 verdict-read
merged into it) rewrites the same corner presentations: every
`Structural` they return now says where the part is stuck. It is in its
last fix pass and lands before this unit. **Branch from
`origin/embed/stuck-typing`**, not main, and open the PR with base
`embed/stuck-typing`. When that branch moves, merge it in (merge only,
never rebase); when it merges to main, merge main and retarget the PR to
main (`gh api -X PATCH repos/evgunter/cad/pulls/<n> -f base=main`). The
locus `Structural` carries is EMBED's: carry it through unchanged.

## What to build

One spelling of each piece of logic the row lists as spelled more than
once, among `present_plane_corner`, `present_vertex_corner` and
`present_line_corner`:

- `present_line_corner`'s hand-built reach ball against
  `reach_holds_only`. The row notes one difference (a point evaluation
  where the helper encloses a degenerate rectangle). Decide which is
  right on the semantics, not on which keeps output, and make the one
  spelling that.
- The `leaves_line` call and its speeds, computed three ways. Where the
  three compute one quantity, one home; where they genuinely compute
  different things, say so in the PR and leave them, named so that the
  difference is visible.
- `leaves_graph`'s segment scan beside `copy_misses` and
  `present_vertex_corner`'s copy rule: the row says the hull scan is
  fine. Confirm or refute; change only if there is one rule underneath.
- The row's "Further evidence" sections (three vertex-alone spellings,
  per-arm vertex lists of the separators): assess each. Where each
  spelling accepts something the others do not, keep it and name the
  difference at the site in one line; where they are one rule, give it
  one home.

**If a genuine design question surfaces** (two defensible answers that
change what a reading certifies), do not decide it: finish what is
unambiguous, and report the question in your final report with the
evidence. The orchestrator weighs it.

## What must hold

- Every unification is argued as semantically right in the PR body;
  output staying the same is not the argument
  (`memories/output-stability-as-justification.md`).
- Where a unification moves what a reading reads, measure it: the
  embedding suite (`crates/sweep/tests/self_intersection_proves_injectivity.rs`)
  and `injective.rs`'s own rows, both scalars, and the tour walk
  (`cargo run --release --example embed_walk` in `demos/tour`, or as the
  program's measure says) before and after, verdicts and receipts. Say
  what moved and why it is right.
- §5 of the discipline: the sweep's pattern, its blind spot, and the
  hit list with dispositions, in the PR body.
- Comments state invariants; cut restating commentary in the functions
  you touch.

## Mechanics

- You run in your own cloud session; still follow the foreground rule
  in full: never end your turn while a build or test of yours runs; a
  job longer than 600 s goes `setsid`-detached with its PID recorded and
  is polled in the foreground until it ends.
- Hosted CI is the verification of record: push, mark the PR ready (not
  draft), and poll its run's jobs in the foreground until `gate ok`
  concludes. A PR against a non-main base runs the gate too.
- Run `python3 scripts/work.py territory --base origin/embed/stuck-typing`
  on your branch and state the coupling with PR 7974 and PR 7666 in the
  PR body.
- PR title `embedcorner/reach-preamble: <what it makes true>`. The body
  documents the change (this repo's PR body is the record). End it with
  the attribution lines your harness gives you.
- Push after every coherent step.

## Report

≤150 lines: PR number and head sha; what was unified and what was kept
apart and why; what moved under measurement; the sweep; rows filed (if
any, with paths); CI state on the head; any design question.
