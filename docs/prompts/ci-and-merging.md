# CI and merging

**Read this in full before you verify a change or merge one**, whether
you are an implementer or an orchestrator.

---

## CI is a tool, not a ritual

**It gives you information. Where you already have the information, or a
run would not give it to you, you do not need the run** (Ev, PR 10453,
2026-12-24). Everything below is how that is met today, and a case that
it does not list is decided from the principle.

- **Verify a change at most once, locally or on CI, whichever is faster**
  (Ev, 2026-12-23). Doing both pays twice for one check. A quick run
  while you edit, or to reproduce a failure, is fine.
- **If the tests are not paying, skip them, merge, and fix what breaks**
  (Ev, PR 10453, 2026-12-24). The usual case is a PR that keeps
  conflicting with main: each merge of main restarts its run, and main
  has moved again before the run ends. Resolve the conflict, see that it
  compiles, since a broken build on main stops everyone, and merge. Then
  look at main, and fix at once what is red because of you.
- **Merging is your judgement** (Ev, 2026-11-22 and 2026-11-23). You can
  always merge when you think that is right. A check that is running or
  queued is no reason to wait where the risk is low: a head that was
  green and has since gained only tests, text, a small reviewed change or
  a straightforward merge of main; a reviewed PR whose lane ran on that
  head what the gate would have. You may cancel a redundant run. Read
  the hosted run when it lands. A red in it that is the PR's is a red
  main, and that lane fixes it first.
- **A commit that touches only docs, comments or renders, on a head that
  is already green, merges at once** (Ev, 2026-08-27, 2026-09-21 and
  2026-10-02). That includes a merge commit whose conflict resolution
  touched only those. A render here is `render.yml`'s own `[skip ci]`
  commit, on a branch whose `[render]` commit is the green one. A commit
  that reaches code is verified again.

Whose sign-off a merge needs is in `CLAUDE.md` ("Git workflow").

## Verifying a change

**Say in the PR body what ran, where and on which head**, and what did
not run. Never report a local run as a CI result.

- **Which is faster changes.** Hosted jobs run in parallel, and one
  machine runs them one after another, so a cold local build can outlast
  the whole gate. Against that, count the wait for a runner (`python3
  scripts/ci-busy.py queue`), and whether the machine is otherwise idle,
  as a lane's own cloud session often is.
- **A local run tells you what the gate would** when it covers the
  checks of the lint job, and the tests that your change selects.
- **On CI, `gate ok` is the one check to look for.**
- **While iterating, run what is likely to fail for this kind of
  change** and shows it in minutes. For a feature: the touched crates'
  suites at the default ε, Interval rows included. For a mechanical
  sweep over many crates: `cargo check` on the workspace, the unit's own
  test, and one suite for each kind of site that was converted. A gate
  failure that you know of: reproduce it locally first.
- **Committed measurements come from hosted CI only.** A timing or a
  rendered frame means nothing without the machine that made it, so one
  kind of machine makes them all. A local run reads that history and is
  never committed (`memories/perf-measurement-lane.md`,
  `memories/freecad-render-lane.md`).

An implementer's brief names the scope to run while iterating, and says
which of the two verifies the finished change. How to run things locally
is in `docs/prompts/implementer-discipline.md` §2.

## What the gate runs

**The gate is sized for latency, and the nightly holds the rest.** So
the gate runs what your diff is likely to break, and a green PR is not a
green nightly.

| Where | What runs |
|---|---|
| the gate, `ci.yml` | over the crates that your diff touches (all of them, for a workspace-level diff): the suite at the default ε without the slow set, and lint (fmt, clippy with all features, `scripts/gates/`, rustdoc on the workspace). Then the slow tests that your diff names, or whose file, or a data file that they name, it edits (one that only your `src` change moves waits for the nightly), the 1e-6 and 1e-12 rows of the ε-sensitive crates and test files that it touches, and the rows whose subject it touches (viewer, Python, demos, tools and the like) |
| `closure.yml`, outside the gate | the same suite over the crates that depend on those |
| `nightly.yml` | everything: all ε rows, k-lint, renders, rustdoc on every root, wasm32 |

The `change filter` job's log says what a run selected.

- **`closure` is no reason to wait.** If it is already red when you merge,
  read it. A red that your change caused is yours to fix first. One that
  is red on main too is not. A red that comes after your merge is filed
  for you, and is yours if your change caused it.
- **Run more where you expect it to find something**: a slow test,
  another ε row (`CAD_TOLERANCE_EPS=1e-12`) or a demo that bears on your
  change. `cargo nextest run -p <crate>` includes the slow set. On
  hosted CI use the one-job `probe.yml` and not `ci.yml`, which picks
  its scope from the diff and takes many of the account's runners:

  ```
  gh workflow run probe.yml --ref <branch> -f package=<pkg> [-f filter='<nextest expr>'] [-f eps=1e-12] [-f slow=true]
  ```
- **A red nightly is a red main, and the orchestrator owns it.** Report
  it to your orchestrator, who assigns the fix.
- **A fast-set test costs under 0.25 s**, run alone and scaled to the
  median hosted runner. One that you add or edit and that costs 0.25 s
  or more goes into the `ci` filter of `.config/nextest.toml` in the
  same PR. A slow test still runs on each PR that edits its file, and
  every night. The gate fails any fast test of 1 s or more. One that
  drifts past 0.25 s on main is the orchestrator's to move.
- **A draft PR does not run the gate.** Mark it ready when you want it
  gated. In mindful and busy mode (`python3 scripts/ci-busy.py status`,
  on a current main) keep it in draft until its review is in and its
  fixes are pushed. In busy mode `closure` does not run, so a local run
  also takes the tests of the dependents that your change could reach.
  Do it in a cloud session of your own, where it holds up nothing else.

## CI that silently does not run

**The run's record says what ran, and the workflow file does not.**
After a push whose run you rely on, look at the list of workflow *runs*
and see that jobs are running. Judge coverage by the conclusions of the
*steps* (`gh api .../jobs`). The ways that it goes wrong:

| What you see | What happened |
|---|---|
| no run for a push | the PR conflicts with its base. GitHub starts no run then, and none later for those pushes. The push that resolves the conflict gets one. A red `merge ref` check marks the time between |
| a run with no jobs, on a clean PR | it is stuck behind a superseded run, and cancelling that does not free it |
| every job dead in seconds, no logs | the Actions spending limit, if unrelated PRs die in the same minutes. Nothing helps until Ev raises it. Then re-run the failed jobs once |
| jobs dead in seconds, with `${{ matrix.* }}` in their names | the run never expanded. A red `gate ok` on a `crates/` diff is the sign. `git merge-tree --write-tree origin/main origin/<branch>` says whether the branch conflicts |
| a green job | it may hold a skipped step, or a step that only compiles its tests (`cargo clippy` and `cargo check` with `--all-targets`) |

- Start a run again with a real code commit. An empty one is classed as
  docs only, and skips the code jobs.
- Every push cancels the run in progress. So push tracker and log
  commits with the code, or after the run ends.
- **A red step lists all its failures**, since the `ci` nextest profile
  sets `fail-fast = false`. Doc-tests are a separate step, so open every
  red one. A local `cargo nextest run` without `--profile ci` or
  `--no-fail-fast` stops at the first.

## Resolving conflicts, and reds that are not yours

- **A red inherited from main does not block** (Ev, 2026-08-31), if you
  reproduced it on main's own tree. Note it on the PR with its issue.
  The lane that caused it owes the fix, so tell that lane, and do not
  absorb the fix in passing.
- **Where both sides of a conflict deleted something, take both
  deletions**, worked out from `main`. Keeping both sides brings back
  what another lane removed, and looks clean.
- After you resolve a conflict, search the whole tree for conflict
  markers, since `git add -A` stages a conflicted file as it is. Then
  check the merged tree, and not your diff, which cannot show a row that
  you never touched.

## Runners

- **Runners are a budget** (Ev, 2026-09-28). When jobs queue for more
  than a few seconds, you may combine the work in flight into one PR,
  its body listing each part. What waits on Ev keeps its own PR, so that
  it holds up nothing else.
- **CI's mode: how sparing programs are with runners follows how short
  runners are** (Ev, 2026-12-23). `python3 scripts/ci-busy.py status`
  says which mode is on, `queue` measures the wait for a runner, and
  `demand` estimates the runners wanted with nobody holding back.
  - **Normal.** Mark a PR ready whenever its gate would tell you
    something.
  - **Mindful: stop what wastes a runner, and keep what finds breaks.**
    Keep a PR in draft until its review is in and its fixes are pushed,
    since each push to a ready PR throws away the run before it.
    `closure.yml` runs.
  - **Busy: runners go to gates and to little else.** As in mindful, and
    `closure.yml` runs nothing, so a break in a dependent crate is found
    by the nightly. Its runs already queued stand down by themselves.
    Prefer a local run, in the lane's own cloud session where that holds
    up nothing, and merge on it without waiting for the hosted one.
  - **Up by the queue, down one step at a time, and never down while
    anything queues** (Ev, 2026-12-23). Any orchestrator turns busy on
    when PR jobs wait a median of more than about 10 minutes for a
    runner (`queue`; the time they then run is not counted). Busy goes
    to mindful once nothing queues: nine jobs in ten get a runner within
    about 2 minutes, over two hours. Mindful goes to normal only when
    that holds and the runners would also have kept up with nobody
    holding back, since an empty queue may be what holding back bought.
    The nightly judges both over a day, and goes red on a mode left on
    that the day did not need. A change of mode is a one-word PR that
    merges at once.
