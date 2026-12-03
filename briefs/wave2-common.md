# EMBEDCORNER — common terms for the second wave (implementer lanes)

Read first, in full: `docs/prompts/implementer-discipline.md` (binding),
`CLAUDE.md`, `work/embedcorner/program.md`, your unit's row (the whole
body), and the module docs of `crates/topo/src/injective.rs`.

**Base: main** at `0dc976fb87` or later (the first wave — reach-preamble,
drum-rounding, curve-corner, converging-walls, tangent-pair, and EMBED's
stuck-typing with verdict-read — is all on main). Branch from
`origin/main`; open the PR against main. Other EMBEDCORNER lanes are live
on `injective.rs` at the same time (named in your brief); if your change
alters how `present_corner`, `beside_curve`, `graph_read` or a separator
chooses among its arms, say so in the PR body.

**Trace first.** Measure your witnesses through the census door (the
harness on `origin/embedcorner/converging-walls-measure` or
`origin/embedcorner/remeasure-main`; port it into your own
`<branch>-measure`, never the unit's branch) and confirm each refuses
where the row says before you build.

**The guards your soundness argument names are pinned before you
report.** Today's reviews found, four times, a guard that a soundness
argument rested on that no row could see (a monotone-advance test, a
reach, a strictness, a copy scan). So: write the argument; for each guard
it names, run a mutant that drops or weakens it (strict to non-strict,
copies dropped, a test skipped) and show a row red under it. Put the
mutant table in the PR body. A guard no row can red is a finding you
report, with why.

**What must hold.** No census-door verdict moves from `Crosses` or a
pinned refusal to `Embedded`; body rows in the program's poses at both
scalars, or pinned refusing at a named exit (`program.md`); before and
after through the census door and on the tour walk (`demos/tour`,
`embed_walk`); §5 of the discipline (the sweep, its blind spot, the hit
list).

**Mechanics.** You run alone in a cloud session. Release builds of
`sweep`'s and `editor-core`'s `all` test crates OOM in such a container:
use the dev profile for those, build one heavy crate at a time
(`-j 1` if needed). Foreground rule, both halves: never end your turn
while a build, test or CI wait of yours is unfinished; a job over 600 s
goes `setsid`-detached with its PID recorded and is polled in the
foreground. Hosted CI is the verification of record: push, mark the PR
ready, poll until kernel, app and corrupt input conclude. The mesh-budget
job does not finish on any branch (GREEN's six-hour row); do not wait on
it. A red also red on main is inherited: show it on main and carry on.
Re-roll CI with a real commit, never an empty one.
`python3 scripts/work.py territory --base origin/main`; state couplings
in the PR body. PR title `<your branch>: <what it makes true>`; end the
body with your harness's attribution lines. Do not merge. Push after
every coherent step.

**Report** (≤150 lines): PR and head sha; the trace; the reading and why
it is sound; the mutant table; what moved; the sweep; rows filed; CI
state; any design question.
