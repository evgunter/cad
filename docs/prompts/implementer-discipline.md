# Implementer discipline — standing lane obligations

**Read this in full before you start.** It is binding on every implementer
lane, alongside the unit's own spec or brief.

---

## 1. Output discipline

≤~150 lines per tool call. Chunked reads. Skeleton-first writes, then fill.
Final report ≤150 lines.

## 2. Verification

**Hosted CI is the verification of record.** Push and let it run. It runs on
hardware not shared with any other lane and its result is a durable artifact.

**The per-PR gate is sized for latency, and the nightly holds the rest.**
`.github/workflows/ci.yml` runs the default-eps suite minus the slow set (the
`ci` profile in `.config/nextest.toml`) over the crates your diff touches (a
workspace-level diff: over every crate), the slow tests whose name your
diff spells and those in every test file it edits (or whose string
literals name a data file it edits), the 1e-6 and 1e-12 rows of the eps-sensitive crates your diff touches
and of every test file it adds or edits, lint (fmt, clippy `--all-features`,
`scripts/gates/`), and the rows whose own subject you touched (viewer, python,
demos, tools, mesh budget, topo release, step export fixtures, interval).
A slow test that your `src` change moves without your diff naming it runs
only at the nightly, which names the merge that turned it red.
`.github/workflows/nightly.yml` runs everything else:
the whole suite at every eps row, the k-lint rows, the render lanes, rustdoc,
wasm32. The `change filter` job's log prints what this run selected, and
`gate ok` is the one check to wait for.

- **`closure` is the rest of your change's reach, outside the gate.**
  `.github/workflows/closure.yml` runs the same suite over the crates that
  depend on the ones you touched. Do not wait for it: merge on `gate ok`. If
  it has already finished red when you merge, read it first: a red your
  change caused is yours to fix before merging, and one already red on main
  (other PRs show it, or a `work/` item names it) is not. A red after you
  merge is filed for you on GREEN's slate and noted on the PR; if your change
  caused it, the fix is yours.

- **A green PR is not a green nightly.** Running more locally is your call,
  not a hoop: if a slow test, another eps row or a demo is directly relevant
  to your change and you think it has a good chance of catching a bug, you
  can run it (`cargo nextest run -p <crate>` includes the slow set;
  `CAD_TOLERANCE_EPS=1e-12` picks a row). To run it on hosted CI instead,
  dispatch the one-job `probe.yml` (`gh workflow run probe.yml --ref <branch>
  -f package=<pkg> [-f filter='<nextest expr>'] [-f eps=1e-12] [-f
  slow=true]`), not `ci.yml`: a `ci.yml` dispatch scopes from the diff rather
  than the question and takes 8+ of the account's 20 concurrent jobs.
  Otherwise let the nightly have it.
- **A red nightly is a red main, and the orchestrator owns it.** An
  implementer that notices one reports it to its orchestrator rather than
  fixing it; the orchestrator assigns the fix.
- **A fast-set test costs under 0.25 s.** Its cost is its time run alone on
  the gate's build, scaled to the median hosted runner by a reference
  workload timed beside it: the gate re-runs alone any test its full parallel
  pass reads near a bar, and that scaled reading is the one that counts. A test you add or
  edit that costs 0.25 s or more goes in `.config/nextest.toml`'s `ci` filter
  in that PR. A slow-set test runs on that PR, on any PR that edits its file,
  and every night after. The gate also fails any fast-set test that costs 1 s
  or more, so the PR that makes an old test dramatically slower is the one
  that goes red. A test that drifts past 0.25 s on main without reaching 1 s
  is not your PR's: a drift check of its own times it alone, names it, and
  the orchestrator moves it.

**Draft PRs do not run the gate at all.** Mark the PR ready for review when you
want it gated; undrafting triggers a full run on the same head.

**When CI is in busy mode** (`python3 scripts/ci-busy.py status`, on a
current main), runners are short and `closure` does not run. Keep your PR in
draft until its review is in and its fixes are pushed. Then get it verified
one way or the other, not both:

- **Locally, in place of CI**, in a cloud session of your own where that does
  not hold up your other work. Run what the gate would have (the lint job's
  checks and the tests of the crates you touched), and the tests of the
  dependents your change could reach. List in the PR body what ran and on
  which head. Once that is green, **do not wait for the hosted run**: report
  the PR as ready to merge.
- **On CI**, where a local run is not practical: undraft, wait for `gate ok`,
  and do not run the same tests locally as well.

**Run builds or tests locally only when it is genuinely faster for
development**: a tight edit-compile loop on one failing test, reproducing a
specific failure before you can fix it, or a case where a CI round trip would
cost more than the fix itself. That is an iteration tool, not verification — it
does not replace the CI result and it is not what you report green on (busy
mode, above, is the exception). If CI
cannot run at all, say so explicitly rather than substituting a local run
silently.

When you do run locally:

- **Prefer foreground, one at a time**, reading each result before the next.
  Backgrounding a build or test is not forbidden, but treat it as risky:
  harness bugs mean the completion notification often does not arrive, so a
  backgrounded row can finish with nothing waking you.
- **Never end your turn with background work still active.** That is the case
  where a lost notification costs you everything — nobody is waiting, nothing
  wakes, and the lane stalls completely rather than failing visibly. Finish or
  abandon the background row first.
  **A hosted CI wait is the same case, not an exception** — three lanes in one
  day parked on "the CI watcher will wake me" and had to be nudged awake.
  "Push and let CI run" means CI is the verification of record, not that you
  may sleep on it: poll the run's jobs API in the foreground (an until-loop
  inside one call) until it concludes, then report in the same turn.
- When the build queue is busy, a blocking foreground wait is the correct state
  — re-issue a timed-out call rather than parking.
- **Use one `CARGO_TARGET_DIR` per worktree, never one shared with another
  lane or with another of your own worktrees.** Cargo hashes a workspace
  member the same in every checkout of this repo, so a shared target directory
  will serve one worktree's build to another. Confirm a `Compiling <crate>`
  line appears before trusting any run.
- **Keep that target directory OUTSIDE the worktree** (`/home/user/<lane>-target`,
  not `.lane-target/` inside the checkout): the repo's `.gitignore` covers
  `/target` and a few named roots, not an arbitrary in-tree name, and a lane
  that `git add -A`'d its build directory pushed 114 files of incremental
  artefacts into its branch history — unfixable under merge-only rules except
  by abandoning the branch and re-landing the diff (CERT-M2, 2026-09-02). Read
  `git status` before every `git add`; never add with `-A` unattended.
- **Never kill processes by pattern on a shared box.** `pkill -f cargo` or
  `pkill -f nextest` matches every lane's build, not yours. Kill only a PID
  you have attributed to yourself — read `/proc/<pid>/environ` for your own
  `CARGO_TARGET_DIR`, which is the other reason that directory has to be
  yours alone.
- **Prefix every file you write to a shared scratchpad with your lane's name.**
- **`--workspace` is not every cargo root, and the roots outside it are
  not covered uniformly.** `Cargo.toml` `exclude`s `benches`, `demos`,
  `tools` and `interval-transcendentals`, so
  `cargo clippy --workspace --all-targets` — the natural check before a
  push — compiles nothing under them. **Do not carry a count in your
  head**, this bullet's included: `scripts/doc-gate.sh --print-roots`
  derives the list, and a root has landed before with every prose count
  in the repo left saying the old number. Two of those roots,
  `demos/tour` and `demos/wild`, are ordinary consumers of the public
  API, so a signature change breaks them the way it breaks a user: two
  lanes in one hour changed a return type, re-spelled every caller
  `--workspace` could see, and learned from CI that `demos/tour/tests/`
  was still red. The PR gate lints and tests those two and the `tools/*` roots only when
  the diff touches them; the nightly takes them every night. So when you
  change a public signature, run
  `(cd demos/tour && cargo clippy --all-targets -- -D warnings)` and the
  same in `demos/wild` before you push.
- **A build is not a test.** `cargo build` cannot see a broken
  `assert!(msg.contains(…))`. A lane that rewrote text asserted anywhere and ran
  only builds has verified nothing about it.

**Write assertions a bug could break.** Name the runtime value that would make
one false; where there is none — a predicate over things fixed at compile time,
or one its neighbours already subsume — it is documentation, and deleting it is
the repair.

## 3. Baselines, demos, and the status quo

**No baseline is a target to preserve.** A lint threshold, a committed render, a
golden file, a test expectation — each exists to report what the kernel actually
does. When one moves, the only question is whether the new behaviour is
correct. "How do I get the old number back" is never the question, and a change
whose justification is that output stayed identical has not been justified at
all (`memories/output-stability-as-justification.md`).

**k-lint** (nightly). If it fires, do **not** change geometry to silence it. A fired
lint is distribution evidence: re-derive the baseline per the K-REPORT runbook,
or escalate to the orchestrator.

**Demos.** The tour and the wild corpus render what the kernel produces through
the public API, from an outside consumer's seat — they are evidence, not
decoration. **Write them the way a real user would**: the natural spelling of
the task through the public doors, to the greatest extent possible. A demo that
reaches past the API, hand-builds what a door should produce, or leans on a
private path stops being evidence about the library and becomes evidence about
itself — and it stops showing the friction a user would actually hit. A frame
that changed is telling you the kernel changed. Never adjust
a scene, tolerance, or camera to restore a frame. Decide whether the new output
is right: if it is wrong, fix the kernel; if it is right, re-baseline and say in
the PR what moved and why. **PRs do not render**, so a change you expect to move
frames renders itself: push a commit whose subject line contains `[render]`. CI
dispatches `render.yml` on your branch alongside that commit's own CI, and the
render commits the re-baselined cells there with `[skip ci]`. Pull, and look
before you merge; the render commits merge on the tagged commit's green CI.
Where `gh` can dispatch workflows, `local-scripts/render-hosted.sh` does the
same from the command line; an agent's GitHub integration cannot (it gets a
403).

## 4. Comment style

Comments state the **invariant**, not the history. No retired-type archaeology,
no unit tags, no milestone or PR archaeology. An argument about how the code
used to work belongs in the PR description, which is where this repo documents
the logic of a change.

**Excess commentary is a defect, and cutting it is a drive-by.** When a file
you are already editing carries comments that restate what the code plainly
does, argue at length for code that reads for itself, or say the same thing
twice, delete or shorten them in the same PR. Do not add commentary to justify
your own change; that argument goes in the PR description.

## 5. Sweeps

If your unit fixes an instance of a class, say what pattern you swept with and
**what that pattern could not match** — then try to check that blind spot,
with a second pass shaped at the gap you just named, and report that one too.
A sweep whose blind spot is unstated is an unverified claim, not a negative
result; one stated and never looked into is where the next instance tends to
be. Where a gap genuinely cannot be searched, say that and say why. Note also
that a sweep is accurate as of your merge base, not your merge: a long-running
lane owes a re-sweep before it lands.

**Assume it is a class.** The trigger above is your own judgement that the
defect has siblings, and that judgement is where this rule misses. Before you
write the scope sentence, grep for the **shape** — not the symbol — and put
**the hit list and its disposition** in the PR description, one line per hit:
fixed, or not-this-unit and why. A pattern with no hits recorded is a claim; a
hit list is a receipt.

Scope sentences read as completeness even when the claim above them does not
share their scope. One euler-operator header asserts the universal — *"a
mutation phase announces a failed lookup rather than discarding it, at every
write"* — while its evidence is *"these modules"*; the same diff left three
silent discards in a sibling file, ten lines below two `unreachable!`
conversions it had just added.

## 6. Filing what you find outside your fence

A sweep that works turns up defects that are not yours. **File them, on the
slate of the program whose ground they land on, in the same PR that found
them** — no permission, no routing through anyone. `work/README.md` settles
it: *"a finding goes straight onto the slate of the program whose ground it
lands on"*, and *"a lane does not need the owner's permission to put a
finding where it belongs"* (Rules, "Filing and ownership").

`python3 scripts/work.py territory --files -` says who owns a path. Grep that
program's directory first: if a row already covers your finding, add your
evidence to it rather than opening a second — one file per item, so a
duplicate costs someone a merge conflict.

**Filing is not optional, and a PR body is not a slate.** *"Disclosing a
residue is therefore not scheduling it — give it its own file at the moment
you disclose it"* holds on every slate, not just your own. A finding left in
a PR body is gone once the owning program closes and its directory is
deleted.

Say in your report which rows you filed and where.

## 7. Citations

**Cite by name; line numbers rot.** A number may ride along beside the
name and is allowed to go stale; a bare `file.rs:NNN` is not a citation.

## 8. Writing tests

**Tests and CI are tools, not a ritual.** Write, run and keep a test because
it can catch a defect you care about, not because a change is expected to carry
one. Never make the code worse to support a test or a debug check
(DESIGN.md [simple.checks]): if a check needs a representation, stage or hook the
code would not otherwise have, change the check or drop it.

**First ask which SHAPE a randomized test is.** Three shapes; only the first
wants a varying seed:

1. **Counterexample search** (*for all sampled x, P(x)*): vary the seed. Cutting
   its count loses detection power, never correctness.
2. **A witness you can write down** (*at least K of class C*, C concisely
   constructible): do not search. Build it as a static fixture.
3. **A witness you cannot write down** ("a walk that reaches every op kind"):
   fix the seed. It is a fixture identifier, and it cannot flake — provided K is
   large enough that a lucky seed cannot pass it by accident.

Do not mix 1 and 3 in one test: an anti-vacuity floor bolted onto a property
sweep makes one count serve two obligations. Make the floor's witness static,
or split the test. A sweep whose real content is an edge-value table is an
enumeration; write it as one. Any other fixed seed says in-file why (a pinned
counterexample too big to write out: "this seed reproduces #N"; cross-process
byte-identical inputs).

**A fuzzer** (shape 1) logs its seed on every run and in its assertion
messages, takes an env override for exact replay, and scales its counts on
the shared EFFORT dial (`CAD_FUZZ_EFFORT`). It runs at EFFORT = 1 in the
default suite; its `gated_to!` marker names the paths whose change raises it.
A genuine counterexample it finds is pinned as an ordinary deterministic test
beside the fix.

**Merge tests that rebuild the same expensive fixture**: nextest is
process-per-test, so each pays in full. Label every assertion so the failing
property is clear from the message alone.

**A test that asserts nothing is never a gate.** It is evidence for a reviewer
at the time; drop it, or `#[ignore]` it with its run command. The same holds
for a one-shot comparison artefact once its comparison has been taken.

**No silent skips.** A bare `return` at some ε reports green having asserted
nothing. A row that runs and cannot enter its mode says so from inside with
`test_utils::vacuity::stood_down`; a binary whose rows did not compile carries
`test_utils::loud_skip_marker!`.
