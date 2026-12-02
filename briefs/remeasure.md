# EMBEDCHART — re-measure the slate (measurement lane brief)

You are a **measurement lane** for the EMBEDCHART program
(`work/embedchart/`). You change no production code that lands. Your
deliverable is a per-row account of where each row's bodies exit
*today*, on one named tree, so the orchestrator can tell which rows
still need a new reading, which already hold, and which now exit
somewhere else.

Read first, in full: `docs/prompts/implementer-discipline.md` (its
verification, local-run and shared-box rules bind you; §3–§8 mostly do
not apply to a measurement), `CLAUDE.md`, then
`work/embedchart/program.md`, `work/embedchart/plan.md`, the tail of
`work/embedchart/log.md` (its 2026-12-01 note from EMBED on the
both-stuck return matters), and each row named in your dispatch
message, whole body.

## Your tree

The dispatch message names your tree:

- **MAIN** — `origin/main`, at the commit your dispatch names or later.
- **STUCK** — `origin/embed/stuck-typing`, head `e8d3e2cd5f`: EMBED's
  unit (PR 7974, in review) that replaces `departure`'s both-stuck
  return with a split where the two parts are stuck at different
  points, with verdict-read merged. Its base is EMBED's landing branch
  `66370b338c`, not current main — measure it as it stands, do not
  merge main into it, and say so in the report.

Another lane measures the same rows on the other tree with this same
brief, and further lanes measure the other rows of the slate; you do
not see each other's results.

## How to ask the question

Most witnesses are op tests whose bodies are valid; on main nothing
refuses them at the door, because the at-rest gate has not landed
(`work/embedgate/`). So a witness is measured by asking the embedding
question of every solid it builds, **logged and never acted on**.

The harness is already ported for both trees by EMBEDCORNER's
measurement lanes: `origin/embedcorner/remeasure-main` (on main as of
`cff2be1fe6`; merge current `origin/main` into your own copy of it, by
merge, never rebase) and `origin/embedcorner/remeasure-stuck` (on
stuck-typing's head). Each carries EMBED's census door (`TMP_GATE`,
`tmp_gate` in `crates/topo/src/clearance.rs`, called from
`AtRestBody::validate` under `TMP_GATE`), the departure trace
(`TMP_TRACE`, `TMP_TRACE_ALL`) and per-site stamps for a `Local` or
`Structural`. Their `measure/remeasure-*.md` show how they were used.
Build your branch from the matching one. The rows' own instruments
(cited in each row body, on `-measure` branches) are yours to take
where you need them.

For each witness record: the test; pass/fail of the test itself; for
each solid the door asks, scalar (`f64` / `Interval`), verdict, and
for a refusal its exit (refusal type, arm, the pair of faces, depth or
split count where the trace gives it). Then, per row, **does the
row's stated cause still describe the exit?** Trace a refusal only as
far as it takes to answer that (the refused cell, its presentation,
the site that refused). A refusal now at a different site is the
finding; name the site by function. A refusal that is `departure`'s
both-stuck return (both parts `Structural`, no split) is said to be
that, by name.

Where a row names a bucket by module and count rather than by test,
measure the bucket as the row's latest measurement section scoped it,
and say how you enumerated it. Where a witness is a unit row in
`injective.rs`'s own tests or the embedding suite
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`), run it
directly; a row pinned refusing there that now passes is a finding.

Do not fix anything, build any reading, or open a PR. If something on
your tree is broken in a way that stops the measurement (a compile
break, a panic), report it with its first failing site and carry on
with the rest.

## Mechanics

- You run alone in a cloud session. Lane name:
  `embedchart-remeasure-<tree>-<letter>` (your dispatch gives both).
  `CARGO_TARGET_DIR` outside the checkout, yours alone.
- **Release builds of `sweep`'s and `editor-core`'s `all` test crates
  were OOM-killed in such a container even at `-j1`**: use the dev
  profile for those, or build only the tests you need. Quote every
  timing with its build profile.
- **Foreground rule, both halves.** Never arm waiters or background
  chains for your own builds or tests and then end your turn. A job
  that outlives a 600 s foreground call is launched `setsid`-detached
  with its PID recorded, output to a file, and polled in the
  foreground (an until-loop inside one call) until it ends.
- Push your harness and results to branch
  `embedchart/remeasure-<tree>-<letter>` (never merged): the harness
  as its `MEASUREMENT ONLY:` commit(s), the results as
  `measure/remeasure-<tree>-<letter>.md` — per row, a table of
  witnesses and exits, then two or three sentences on the row's
  cause. Push after each row so nothing is lost. No Co-Authored-By
  trailer is needed on these commits.

## The report

≤150 lines, as your final message. Per row, in your dispatch's order:
one status word — **HOLDS** (every witness's solids certify), **SAME**
(refuses where and why the row says), **MOVED** (refuses, elsewhere:
name it), **PARTIAL** (some witnesses hold, the rest SAME or MOVED:
counts) or **UNMEASURED** (and why) — then its counts and a line of
evidence. Then: what your harness needed, anything broken, the branch
and the sha of the results file, and total wall time. Say which
witnesses you could not enumerate exactly.
