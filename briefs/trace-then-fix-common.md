# EMBEDCHART — common terms for a trace-then-fix unit

Read first, in full: `docs/prompts/implementer-discipline.md` (binding),
`CLAUDE.md`, `work/embedchart/program.md`, your unit's rows (whole
bodies, including their 2026-12-02 re-measure sections), and the module
docs of `crates/topo/src/injective.rs`.

**Trace first, then fix.** The re-measure named where each witness
exits, not why. Trace each refusing pair to the site and the quantity
that decides it (the cell, each face's presentation, the separator
offered or why none is, its signs on each face, the band, the cell's
width), and put the table in the PR body. Then fix where the defect
starts, so the class cannot recur, not where it shows. An answer is
justified by being semantically right, never by what it re-baselines.
If the trace shows the bodies are not owed a certificate (a contact
genuinely beyond what can be certified), the fix is a refusal with its
own named reason, argued. If a genuine design question surfaces (two
defensible answers that change what is certified, or a change to text
in `docs/DESIGN.md` or a crate README's design page), finish what is
unambiguous and report the question rather than deciding it.

**Harness.** The census door (`TMP_GATE`), the departure trace
(`TMP_TRACE`, `TMP_TRACE_ALL`) and per-site stamps for every `Local` and
`Structural` are on `origin/embedchart/remeasure-main-a` and
`origin/embedchart/remeasure-main-b` (main), results in
`measure/remeasure-main-*.md` there; the stuck-typing tree's on
`origin/embedchart/remeasure-stuck-a`. Take what you need into a
`MEASUREMENT ONLY` branch of your own (`<your branch>-measure`), never
your unit's branch.

**Base.** Branch from `origin/main`. Merge (never rebase) main in as it
moves. Coupled ground, live now on `crates/topo/src/injective.rs`:
EMBED's `embed/stuck-typing` (PR 7974: `departure`'s both-stuck return,
`present_curved`), and EMBEDCORNER's `embedcorner/reach-preamble` (PR
8024), `embedcorner/curve-corner`, `embedcorner/converging-walls`
(`present_corner`, `beside_curve`, the corner presentations' reach
preamble). Your sibling on this track is named in your brief. If your
fix changes a contract any of those read — how `present_chart_in`,
`present_corner`, `beside_curve` or a separator chooses among its
arms, or what a `Zero` / presentation type promises — say so in the PR
body and your report.

**What must hold.**
- A red unit row for each way the fix could certify too much: a mutant
  dropping the test that makes it sound, run and reported red.
- The census door's verdicts never move from `Crosses` or a pinned
  refusal to `Embedded`, on your witnesses and on the tour walk
  (`cargo run --release --example embed_walk` in `demos/tour`); before
  and after through the door, what moved.
- Body rows for each witness shape in the program's five poses (as
  built, turned about a generic axis, a hundred units out, mirrored
  across a generic plane, non-dyadic coordinates) at both scalars, or
  pinned refusing at a named exit (`program.md`; a mirrored fixture
  completes its image's rows).
- A pinned-refusing unit row your fix turns is re-pinned to the new
  truth, and says so in the PR body.
- §5 of the discipline: the sweep, its blind spot, the hit list.
- `scripts/conic_centre_census.py --check` (fed the gate's clippy JSON
  as `ci.yml` does) on your merge list; `scripts/run-gates.sh` does not
  run it.

**Mechanics.** You run alone in a cloud session. Release builds of
`sweep`'s and `editor-core`'s `all` test crates were OOM-killed in such
a container even at `-j1`: use the dev profile (opt-level 1 worked for
the re-measure lanes), or build only the tests you need; quote timings
with their profile. Foreground rule, both halves: never end your turn
while a build, test or CI wait of yours is unfinished; a job over 600 s
goes `setsid`-detached with its PID recorded and is polled in the
foreground. Hosted CI is the verification of record: push, mark the PR
ready, poll its jobs in the foreground until `gate ok` concludes. Run
`python3 scripts/work.py territory --base origin/main` and state
couplings in the PR body. **No Co-Authored-By trailer in lane commits;
if one lands in a pushed commit, note it in the PR body and carry on —
never rewrite history.** PR title `<your branch>: <what it makes
true>`; end the body with your harness's PR attribution lines. Do not
merge. Push after every coherent step. File what you find outside your
fence (§6) in the same PR.

**Report** (≤150 lines, your final message): PR and head sha; the
trace table; the fix and why it is sound; the mutants; what moved; the
sweep; rows filed; CI state; any design question.
