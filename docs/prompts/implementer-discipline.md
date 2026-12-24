# Implementer discipline — standing lane obligations

**Read this in full before you start.** It binds every implementer lane,
beside the unit's own spec or brief.

---

## 1. Output discipline

The final report is at most 150 lines. It names the rows that you filed,
and says how the change was verified.

## 2. Verification

**CI is a tool, not a ritual: it gives you information.** Where you
already have the information, you do not need the run. The points below
are how that is met today.

**Verify your change once, whichever way is faster, locally or on CI**
(Ev, 2026-12-23). Count the wait for a runner. Say which you did, and
never report a local run as a CI result.

- **A local run stands in for CI** when it covers what the gate would
  have run: the checks of the lint job, and the tests that your change
  selects. List in the PR body what ran and on which head. Once it is
  green, report the PR as ready to merge, and do not wait for the hosted
  run as well.
- **If you leave it to CI**, wait for `gate ok`, the one check to wait
  for, and do not run the same tests locally too. A quick run while you
  edit, or to reproduce a failure, is fine.

**The gate is sized for latency, and the nightly holds the rest.** So
the gate runs what your diff is likely to break, and a green PR is not a
green nightly.

| Where | What runs |
|---|---|
| the gate, `ci.yml` | over the crates that your diff touches (all of them, for a workspace-level diff): the suite at the default ε without the slow set, and lint (fmt, clippy with all features, `scripts/gates/`, rustdoc on the workspace). Then the slow tests that your diff names, or whose file, or a data file that they name, it edits (one that only your `src` change moves waits for the nightly), the 1e-6 and 1e-12 rows of the ε-sensitive crates and test files that it touches, and the rows whose subject it touches (viewer, Python, demos, tools and the like) |
| `closure.yml`, outside the gate | the same suite over the crates that depend on those |
| `nightly.yml` | everything: all ε rows, k-lint, renders, rustdoc on every root, wasm32 |

The `change filter` job's log says what a run selected.

- **Do not wait for `closure`.** If it is already red when you merge,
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

**When you run locally:**

- **Prefer the foreground, one run at a time.** Backgrounding is allowed
  but risky: the notice that a job has ended often does not come, so
  nothing wakes you. When the build queue is busy, a wait is the right
  state. If a call times out while it waits, kill its waiter (your own
  PID), and issue it again.
- **One target directory for each worktree, shared with nobody and
  outside the checkout** (`/home/user/<lane>-target`). Cargo gives a
  crate of this repo the same hash in every checkout, so a shared one
  hands you another lane's build. See a `Compiling <crate>` line before
  you trust a run. Inside the checkout it can be committed by accident,
  and history here is never rewritten. For the same reason read `git
  status` before each `git add`, and do not use `-A`.
- **Kill only a process that you know to be yours**, by its
  `CARGO_TARGET_DIR` in `/proc/<pid>/environ`, and never by a pattern:
  `pkill -f cargo` stops every lane.
- Put your lane's name in front of every file that you write to a shared
  scratchpad.
- **`--workspace` does not reach every cargo root.** `benches`, `demos`,
  `tools` and `interval-transcendentals` are outside it, and
  `scripts/doc-gate.sh --print-roots` lists the roots. `demos/tour` and
  `demos/wild` use the public API as a user does, so a changed public
  signature breaks them, and the gate checks them only when your diff
  touches them. Run `cargo clippy --all-targets -- -D warnings` in both
  before you push such a change.
- **A build is not a test.** It cannot see a broken
  `assert!(msg.contains(…))`. If you changed text that a test asserts,
  run the test.

## 3. Baselines, demos, and the status quo

**No baseline is a target to preserve.** A lint threshold, a committed
render, a golden file and a test expectation each report what the kernel
does. When one moves, the only question is whether the new behaviour is
right. That output stayed the same justifies no change
(`memories/output-stability-as-justification.md`). So:

- **k-lint** (nightly): if it fires, do not change geometry to silence
  it. Derive the baseline again by the runbook in `docs/K-REPORT.md`, or
  take it to the orchestrator.
- **A demo or its render**: never adjust a scene, a tolerance or a
  camera to bring a frame back. If the new output is wrong, fix the
  kernel. If it is right, re-baseline, and say in the PR what moved and
  why.

**Write a demo as a real user would**, through the public API
(`memories/demo-purpose.md`). One that reaches past it, or builds by
hand what a door should produce, shows nothing about the library, and
hides the friction that a user would meet.

**PRs do not render.** If your change should move frames, push a commit
with `[render]` in its subject. Once the PR is not a draft, CI then
commits the new frames to your branch. An agent's GitHub integration
cannot dispatch workflows (it gets a 403), so use the tag. Pull, and
look at them before you merge. They need no further verification
(`memories/freecad-render-lane.md`).

## 4. Comment style

**A comment states the invariant, and not the history.** No retired
types, no unit, milestone or PR tags. How the code used to work, and why
your change is right, belong in the PR description.

**Excess commentary is a defect, and cutting it is a drive-by.** In a
file that you are already editing, delete or shorten comments that
restate the code, argue at length for code that reads for itself, or say
a thing twice.

## 5. Sweeps

**When you fix a defect, look for its siblings.** Always search quickly
for the *shape*, and not the symbol. What turns up decides the rest:

- **No hits, and no shared rule changed**: one line in the PR
  description says what you searched for.
- **Hits, or a changed rule that other code relies on**: the PR
  description lists each hit, fixed or not and why. It says what the
  pattern *could not match*, and you search that gap a second way where
  you can. If the lane runs long, sweep again before it lands, since a
  sweep is only true of your merge base.

**Claim only what you checked.** If you checked "these modules", do not
write "at every write".

## 6. Filing what you find outside your fence

**File it on the slate of the program whose ground it lands on, in the
same PR**, with no permission asked (`work/README.md`, "Filing and
ownership"). A finding that is only in a PR body is lost.

`python3 scripts/work.py territory --files -` says who owns a path.
Search that program's directory first. If a row already covers your
finding, add your evidence to it.

## 7. Citations

**Cite by name, since line numbers rot.** A number may stand beside the
name, and may go stale. A bare `file.rs:NNN` is no citation.

## 8. Writing tests

**Tests and CI are tools, and no ritual.** Write, run and keep a test
because it can catch a defect that you care about. Never make the code
worse for a test or a debug check (DESIGN.md `[simple.checks]`): if a
check needs a representation, a stage or a hook that the code would not
otherwise have, change the check or drop it.

**Write assertions that a bug could break.** Name the runtime value that
would make one false. If there is none, because it is about what compile
time fixes or its neighbours already cover it, it is documentation:
delete it.

**A test that asserts nothing is no gate.** Drop it, or `#[ignore]` it
with its run command. The same goes for a one-time comparison, once it
has been made.

**A randomized test has one of three shapes, and only the first wants a
seed that varies:**

1. **A search for a counterexample** (*P holds for every sampled x*):
   vary the seed. A smaller count loses power to detect, and never
   correctness.
2. **A witness that you can write down** (*at least K of class C*): do
   not search. Build it as a fixture.
3. **A witness that you cannot write down** ("a walk that reaches every
   op kind"): fix the seed, which then names a fixture. Make K large
   enough that a lucky seed cannot pass.

Do not mix 1 and 3, as with an anti-vacuity floor on a sweep, or one
count serves two purposes: make the floor's witness a fixture, or split
the test. A sweep that is really a table of edge values is written as
the table. Any other fixed seed says in the file why it is fixed.

**A fuzzer** (shape 1) logs its seed on every run and in its messages,
takes an override for replay, and scales its counts by
`CAD_FUZZ_EFFORT`. It runs at effort 1 in the default suite, and its
`gated_to!` marker names the paths whose change raises that. A
counterexample that it finds is pinned as an ordinary test beside the
fix.

**Merge tests that build the same expensive fixture**, since nextest
runs each test in its own process, and each pays in full. Label the
assertions, so that the message alone says which property failed.

**No silent skips.** A bare `return` at some ε is green and has asserted
nothing. A row that cannot enter its mode says so with
`test_utils::vacuity::stood_down`, and a binary whose rows did not
compile has `test_utils::loud_skip_marker!`.
