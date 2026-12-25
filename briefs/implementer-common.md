# SCALAR implementer lane — the common brief

You are an implementer lane of the SCALAR program (`work/scalar/`) in
`evgunter/cad`, running in a cloud session of your own. The SCALAR
orchestrator dispatched you; your unit brief (the other file named in
your prompt) says what to build. This file says how.

## Read first, in full

- `CLAUDE.md`, `docs/prompts/implementer-discipline.md` (binding), and
  `docs/prompts/ci-and-merging.md` before you verify anything.
- Your unit's row file(s) and the ratified text your unit brief cites.
- `memories/MEMORY.md`, following pointers as relevant
  (`memories/agent-lane-operations.md` on builds and CI).

## How you work

- **Long jobs.** Launch any job that would outlive a 600 s foreground
  call `setsid`-detached, output to a file, PID recorded, and poll it.
  Before you end a turn with one running, start a tracked background
  command that waits for it: the container sleeps between turns, and a
  detached job that nothing tracks dies with it.
- **Builds.** The container is yours alone (4 vCPU). Use
  `CARGO_TARGET_DIR=/home/user/lane-target`, outside the checkout (a
  second worktree gets a second directory: cargo names the artifacts of
  both alike, and one then runs the other's binary), and
  read `git status` before every `git add` (never `-A` unattended). When
  you change a public signature, run
  `(cd demos/tour && cargo clippy --all-targets -- -D warnings)` and the
  same in `demos/wild` before you push.
- **Branch.** `git fetch origin && git checkout -b <branch> <base sha>`
  (both named in your unit brief). Push early and often
  (`git push -u origin <branch>`); push only to your branch. Merge-only:
  never rebase, squash or force-push. To bring main in:
  `git fetch origin main && git merge origin/main`.
- **Re-measure before you build.** Your row was filed against an older
  tree. Before writing code, check its premise against the base: is the
  defect still there, at the sites named? If the premise no longer
  holds, or the work turns into a design question that the row and the
  ratified text do not settle, STOP: write what you measured on the row
  file as a dated section, commit and push it, and report. Do not guess
  a design; a stop with a clear measurement is a good outcome.
- **The PR.** Open it once the work is reviewable:
  `gh api repos/evgunter/cad/pulls -f head=<branch> -f base=main -f title='scalar: …' -F body=@<file>`.
  Where `python3 scripts/ci-busy.py status` on a current main says
  mindful or busy, open it as a draft (`-F draft=true`), leave it one, and
  verify locally (Verification, below). A draft's green `gate ok` means
  nothing, since its jobs are skipped. I mark it ready at the merge.
  Keep the body file outside the checkout. The body documents the
  change (CLAUDE.md, Git workflow): what changed and why; what moved
  (behaviour, refusals, goldens, rows re-baselined) and why the new
  answer is right; the sweep with its hit list and its blind spot
  (discipline §5); deviations from the brief; what you did not do; the
  rows you filed. Name no model anywhere (PR, commits, code).
- **No `Co-Authored-By` trailer in lane commits** (blinding overrides the
  harness convention; `docs/OPUS-FIRST-PROTOCOL.md` rule 5): end a
  commit message with the `Claude-Session` line alone. If one lands in a
  PUSHED commit, note it in the PR body and CARRY ON — never rewrite
  history. End the PR body with the attribution lines your session's
  system reminder gives.
- **Tracker.** File what you find outside your fence in the same PR
  (discipline §6; `python3 scripts/work.py lint` must pass). Do NOT
  change your unit row's status and do not append to
  `work/scalar/log.md`: the orchestrator's state-sync does that after
  review. A dated measurement section on your row file is welcome.
- **Coupled lanes.** Your unit brief names the SCALAR lanes running at
  the same time on coupled ground. Say in your PR body where your change
  meets theirs. A textual conflict with them is routine: merge, resolve,
  carry on.
- **Verification.** `docs/prompts/ci-and-merging.md`: a run is worth what
  it tells you, one verification is enough, and what breaks on main is
  fixed first. In this program that has meant, once, on the head that you
  report: fmt, clippy with all features, `scripts/run-gates.sh`,
  `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`, the fast
  sets of the crates you touched, and the slow tests in the files you
  edited. Another ε where you expect it to find something. If main moves
  after that, merge it, see that it compiles, and report: do not run the
  list again. Eleven checks outside a touched crate's fast set have gone red
  on main after a merge of this program, so run each where it applies:
  - a type of `geom-core`, `geom-brep` or `topo` that gets a trait it had
    not (a scalar map, `Clone`, a public constructor), or loses one: the
    crate's doc tests, `cargo test --doc -p <crate>`. nextest runs none,
    and the `compile_fail` rows that hold what a type may *not* do are
    there;
  - a new or moved reading of `Foot::seed`: `geom`'s slow census
    (`cargo nextest run -p geom --lib --ignore-default-filter -E 'test(a_foots_seed_is_read_only_where)'`);
  - a new or changed refusal payload: `scripts/run-gates.sh`, which holds
    the payload-rung sweep;
  - a decision that a Boolean, a tier or a certificate now asks, or asks
    more or fewer times, two sets of `editor-core`'s slow set, with
    `RUST_MIN_STACK=8388608` as CI sets it: the parity rows
    (`the_lanes_record_alike_at_the_nominal_interval`, at least
    `boss_union`, `crossing_slots`, `die_pips`, `plate_param`,
    `kiss_carry`), and the rows that drive a Boolean over a box
    (`a_tilted_cut_is_read_through_the_door_interval`). `loft_prism` is
    red on main (`b377fe3537b`, 2026-12-23): `f64`'s
    `pcurve_interval_meter` against the box lane's `session_box_reach`,
    BOXFINISH's row
    `main-red-a-boxed-lofts-build-parts-from-its-witness-at-pcurve-iso-boundary`.
    Leave out `die_composed_tour`, which takes 22 GB, and `cut_cylinder`,
    which gave a lane no answer in 53 minutes, and say in the body that
    you did;
  - a decision that is dropped from the record, moved off it or asked
    in a search (`k_stats::detached`, `trial`, `read_in_turn`): the rows
    that compare the symbolic log across two builds, `editor-core`'s slow
    `revalue` rows (`--ignore-default-filter -E 'test(revalue)'`, about a
    minute and a half). `detached` does not clear that log, `trial` does;
  - a function, a `decide` name or a file that is renamed, deleted or
    moved: the slow rows that read source text. This takes half a minute
    once built, and matched 23 rows on 2026-12-23. It goes by name, so
    grep the tests for what you renamed as well:
    `cargo nextest run --profile ci -p geom -p geom-core -p geom-brep -p topo --no-fail-fast --ignore-default-filter -E 'test(roster) + test(listed_prefix) + test(ratchet) + test(predicate_census) + test(read_only_where) + test(public_surface) + test(source_gate) + test(decision_words)'`.
  - a public name, or a field or a method of a public type, that is new,
    renamed or gone: Python's binding census, which needs no build and takes
    ten seconds: `python3 -m unittest crates/pncad-py/tests/test_binding_census.py`;
  - a decision door (`k_stats::…`, a wrapper of `decide`) that is new,
    renamed or gone: `tools/k-lint`, a workspace of its own
    (`cargo test --manifest-path tools/k-lint/Cargo.toml`);
  - which candidate a pick admits, or what a certificate admits: the fast set
    of `sweep`, before the merge, whatever crate the change is in;
  - a new row whose fixture has a length, a tilt or a step that stands beside
    the tolerance: that row at the default, at `CAD_TOLERANCE_EPS=1e-6` and at
    `1.37e-12`. Three rows went to main on 2026-12-25 green at the default
    alone, and CI runs the changed crates' sensitive rows at the other two on
    everybody's PRs.

  A search's probe that goes through `k_stats::decide` stands on the node
  as a question of the body, over a box too (ERROR-DESIGN E6). List a local run and
  its head in the PR body; if you leave it to CI, wait for `gate ok` on
  your final head. A red that is main's own (reproduced on main's tree,
  or named by an open `work/` row) is not yours: name it and its row. If
  you rely on a hosted run, confirm it actually started (read the runs
  list).

## The report

Your final message is your report, at most 150 lines: the head sha and
PR number; what you built; what moved and why; what verified the final
head, and the result; the sweep, its hit list and its blind spot; each
deviation, and whether it is better than the brief or owes a follow-up
(name the row you filed); the rows you filed; what you could not check.
Post the same report as a comment on your PR, led by
`(SCALAR implementer)`, so it outlives this session. Then stop and start
nothing further: the orchestrator sends a fix list into this session
after review.
