# EMBEDCORNER — re-measure the slate (measurement lane brief)

You are a **measurement lane** for the EMBEDCORNER program
(`work/embedcorner/`). You change no production code that lands. Your
deliverable is a per-row account of where each row's bodies exit
*today*, on one named tree, so the orchestrator can tell which rows
still need a new reading, which already hold, and which now exit
somewhere else.

Read first, in full: `docs/prompts/implementer-discipline.md` (its
verification, local-run and shared-box rules bind you; §3–§8 mostly do
not apply to a measurement), then `work/embedcorner/program.md`,
`work/embedcorner/plan.md`, and each row named below.

## Your tree

The dispatch message names your tree: **MAIN** (`origin/main`, at
`cff2be1fe6` or later) or **STUCK** (`origin/embed/stuck-typing`, head
`e8d3e2cd5f`: EMBED's unit that replaces `departure`'s both-stuck
return with a split where the two parts are stuck at different points,
with verdict-read merged; its base is EMBED's landing branch
`66370b338c`, not current main — measure it as it stands, do not merge
main into it, and say so in the report). Another lane is measuring the
other tree at the same time with this same brief; you do not see each
other's results.

## The rows

Measure each of these, on your tree:

1. `a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving` (P0)
2. `a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes` (P0)
3. `a-vertex-alone-quadrant-a-cell-holds-along-one-edge-has-no-width-to-depart-across` (P0)
4. `a-corner-of-two-curves-is-read-as-no-run` (P0)
5. `a-lunes-cavity-refuses-its-shell-at-interval` (P0)
6. `a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth` (P0)
7. `a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local` (unbanded)
8. `two-plane-faces-on-one-line-through-a-vertex-they-share-alone-refuse-at-interval` (P1)
9. `the-line-edges-plane-bisects-by-headings-read-off-the-rectangles-middle` (P1)

Each row names its witnesses: tests, census buckets, fixtures, a
body. Where a row names a bucket by module and count rather than by
test, measure the whole bucket as the row's own latest measurement
section scoped it, and say how you enumerated it. Where a row's
witness is a unit row in `injective.rs`'s own tests or the embedding
suite (`crates/sweep/tests/self_intersection_proves_injectivity.rs`),
run it directly.

## How to ask the question

Most witnesses are op tests whose bodies are valid; on main nothing
refuses them at the door, because the at-rest gate has not landed
(`work/embedgate/`). So a witness is measured by asking the embedding
question of every solid it builds, **logged and never acted on**. The
newest harness for that is EMBED's census door on
`origin/embed/both-stuck-probe`, commit `d06731f949` (`tmp_gate` in
`crates/topo/src/clearance.rs`, called from `AtRestBody::validate` in
`crates/topo/src/validate.rs` under `TMP_GATE`), and the departure
trace of `3eba5ca7ca` (`TMP_TRACE`, `TMP_TRACE_ALL`) on the same
branch. Port the door, and the trace if you need it, onto your tree as
a `MEASUREMENT ONLY:` commit (it will not merge as-is: adapt it). The
rows' own instruments (`CV_TRACE`, `CV_ZW`, ...) are on the `-measure`
branches each row cites; take what you need. Older harnesses
(`origin/embed/gate-measure`) are far behind main; use them only for
reading.

For each witness record: the test; pass/fail of the test itself; for
each solid the door asks, scalar (`f64` / `Interval`), verdict, and
for a refusal its exit (refusal type, arm, the pair of faces, depth or
split count where the trace gives it). Then, per row, **does the
row's stated cause still describe the exit?** Trace a refusal only as
far as it takes to answer that (the refused cell, its presentation,
the site that refused). A refusal now at a different site is the
finding; name the site by function. A refusal that is `departure`'s
both-stuck return (both parts `Structural`, no split) is said to be
that, by name: EMBED's log of 2026-12-01 explains why that matters.

Do not fix anything, build any reading, or open a PR. If something on
your tree is broken in a way that stops the measurement (a compile
break, a panic), report it with its first failing site and carry on
with the rest.

## Mechanics

- Lane name: `embedcorner-remeasure-<tree>` (lowercase: `main`,
  `stuck`). Worktree: `~/.local/share/cad-work/<lane>/` (create it
  with `local-scripts/new-lane.sh` where it exists in your checkout,
  else `git worktree add`); `CARGO_TARGET_DIR=/home/user/<lane>-target`,
  yours alone. Private scratch: `~/.local/share/cad-work/<lane>-scratch/`
  — never the session scratchpad.
- Heavy cargo goes through `local-scripts/with-build-slot.sh`. Never
  pipe a slot-wrapped command through `head`/`tail`; write to a file
  and read it afterwards.
- **Foreground rule, both halves.** Never arm waiters or background
  chains for your own builds or tests and then end your turn. A job
  that outlives a 600 s foreground call is launched `setsid`-detached
  with its PID recorded, output to a file, and polled in the
  foreground (an until-loop inside one call) until it ends.
- Release builds are fine and likely faster for the census; quote
  every timing with its build profile.
- Push your harness and results to branch
  `embedcorner/remeasure-<tree>` (never merged): the harness as its
  `MEASUREMENT ONLY:` commit(s), the results as
  `measure/remeasure-<tree>.md` — per row, a table of witnesses and
  exits, then two or three sentences on the row's cause. Push after
  each row so nothing is lost.

## The report

≤150 lines. Per row, in the order above: one status word —
**HOLDS** (every witness's solids certify), **SAME** (refuses where
and why the row says), **MOVED** (refuses, elsewhere: name it),
**PARTIAL** (some witnesses hold, the rest SAME or MOVED: counts) or
**UNMEASURED** (and why) — then its counts and a line of evidence.
Then: what your tree's harness port needed, anything broken, the
branch and the sha of the results file, and total wall time. Say
which witnesses you could not enumerate exactly.
