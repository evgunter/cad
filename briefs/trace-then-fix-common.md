# EMBEDCORNER — common terms for a trace-then-fix unit

Read first, in full: `docs/prompts/implementer-discipline.md` (binding),
`CLAUDE.md`, `work/embedcorner/program.md`, your unit's row (whole body,
including its 2026-12-02 re-measure section), and the module docs of
`crates/topo/src/injective.rs`.

**Trace first, then fix.** The re-measure named where each witness
exits, not why. Trace each refusing pair to the site and the quantity
that decides it (the separator offered, its signs on each face, the
band, the cell's width), and put the table in the PR body. Then fix
where the defect starts, so the class cannot recur, not where it shows.
An answer is justified by being semantically right, never by what it
re-baselines. If the trace shows the bodies are not owed a certificate
(a contact genuinely beyond what can be certified), the fix is a
refusal with its own named reason, argued. If a genuine design question
surfaces (two defensible answers that change what is certified), finish
what is unambiguous and report it rather than deciding.

**Harness.** The census door (`TMP_GATE`) and per-site stamps are on
`origin/embedcorner/remeasure-main` (main) and
`origin/embedcorner/remeasure-stuck` (stuck-typing's tree, which is your
base's tree); the results are `measure/remeasure-*.md` there. Take what
you need into a `MEASUREMENT ONLY` branch of your own
(`<your branch>-measure`), never your unit's branch.

**Base.** Branch from `origin/embedcorner/reach-preamble` (PR 8024, in
review), which stacks on EMBED's `embed/stuck-typing` (PR 7974). Open
your PR with base `embedcorner/reach-preamble`; merge (never rebase) as
it moves; retarget when it lands
(`gh api -X PATCH repos/evgunter/cad/pulls/<n> -f base=<base>`).
Sibling lanes live on the same file: `embedcorner/curve-corner` (a
corner whose next edge is a curve), `embedcorner/converging-walls`
(`beside_curve`'s last arm, a corner with a third wall), and the other
trace-then-fix lane named in your brief. If your fix changes how
`present_corner`, `beside_curve` or a separator chooses among its arms,
say so in the PR body and your report.

**What must hold.** A red unit row for each way the fix could certify
too much (a mutant dropping the test that makes it sound, run and
reported); the census door's verdicts never move from `Crosses` or a
pinned refusal to `Embedded`; body rows for each witness shape in the
program's five poses at both scalars, or pinned refusing at a named
exit (`program.md`); before and after through the census door on your
witnesses and on the tour walk (`demos/tour`, `embed_walk`), what
moved. §5: the sweep, its blind spot, the hit list.

**Mechanics.** You run alone in a cloud session. Release builds of
`sweep`'s and `editor-core`'s `all` test crates were OOM-killed in such a
container even at `-j1`: use the dev profile for those, or build only
the test you need. Foreground rule, both halves: never end your turn
while a build, test or CI wait of yours is unfinished; a job over 600 s
goes `setsid`-detached with its PID recorded and is polled in the
foreground. Hosted CI is the verification of record: push, mark the PR
ready, poll its jobs in the foreground until `gate ok` concludes. A red
already red on your base (the `lint` job's `bit-identity-consumer.sh`
on `extent.rs` / `cover/tests.rs` is) is inherited: show it on the
base's run and carry on. `python3 scripts/work.py territory --base
origin/embedcorner/reach-preamble`; state couplings in the PR body. PR
title `<your branch>: <what it makes true>`; end the body with your
harness's attribution lines. Do not merge. Push after every coherent
step.

**Report** (≤150 lines): PR and head sha; the trace table; the fix and
why it is sound; the mutants; what moved; the sweep; rows filed; CI
state; any design question.
