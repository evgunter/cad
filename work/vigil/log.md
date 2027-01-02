# VIGIL: the log

## 2026-12-22: VIGIL opens

Opened at Ev's request (in chat, 2026-12-22: "split off any open work in
CIW you haven't started yet and that wouldn't conflict with what you're
doing into a new program"). 120 of CIW's 163 live rows moved from
`work/ciw/` by `git mv`, ids and bodies unchanged. CIW keeps the census
redesign, and every row on what it is rewriting: the count tables and
their gates, the recourse rosters and `test_utils::source`, the bracket
bounds, and the Boolean's error type. CIW's closed rows stay with it.

Path citations of the moved rows in `work/` were updated. Five code and
configuration files still cite a moved row under `work/ciw/`, in comments
only, and were left so that this change runs no slow tests: they are listed on
`tracker-paths-in-crate-doc-comments-rot-on-a-program-re-cut`. Older logs
and `docs/doc-ledger/` keep the paths they were written with.

## 2026-12-22 — probes are capped, across every branch

From PERF's daily speed job (outside VIGIL's lanes): `probe.yml`'s job takes
one of fifteen shared slots, five for slow-set probes and ten for the rest,
chosen by the run number's last digit, and `queue: max` keeps every waiting
probe. Probes were 46% of the runner-minutes of runs created 20:04Z to
23:08Z and held 14 to 24 of the account's 40 jobs, while a CI job's median
wait for a runner was 34 minutes. The alternative weighed was ten shared
slots, under which quick probes queued behind three-hour ones; the replay is
on the row. No actionlint release up to 1.7.12 knows `queue`, so `ci.yml`'s
workflow lint ignores that one message until one does. The P0
`probe-dispatches-from-two-programs-hold-the-runners-and-pr-gates-queue-forty-minutes`
stays open until the latency alarm reads green. Letter **S**. Tier **single
review, FULL**: a workflow key nobody here has used, and a wrong one cancels
other programs' probes. (PERF orchestrator)

## 2026-12-23: a daily orchestrator takes the track

At Ev's request (in chat, 2026-12-23) one session holds VIGIL from today and
returns to it daily, so `status` stays `active` between sittings. CIW is
picked up the same way only once its own orchestrator has finished, it reads
`ready`, and a P0 or P1 has been added.

**What is in flight and not this session's.** The P0's probe half is PR 9834
(PERF's daily speed job, branch `ciw/probe-slots`): it stays theirs to land.
GREEN and PERF each run a daily job too, so test-speed work here is checked
against both logs and `analysis/speed/daily` first.

**Dispatched.**
- `closure-runs-hold-a-third-of-the-runners-while-the-gates-queue` (P0, filed
  here), branch `vigil/closure-slots`. At 02:04Z, 39 jobs were running: 13
  probes, 12 `closure` and 11 `CI`, with 128 `CI` jobs queued. Letter **S**.
  Tier **single review, FULL**: a wrong concurrency key cancels other
  programs' runs.
- `a-census-ratchet-on-a-main-merge-reds-every-count-main-raised` (P1), branch
  `vigil/ratchet-carried`. Letter **M**. Tier **single review, FULL**: it
  changes what a gate accepts.
- `the-nightlys-1e-12-legs-lose-their-runner-mid-suite` (P1), branch
  `vigil/nightly-1e-12`. Letter **M**. Tier **single review, FULL**: a cap set
  wrong kills tests the leg used to finish.

**Banded** (the three rows that had no band): the tour walk a kernel diff
skips, P4 E (the walk is about 22 minutes, so the answer is to say plainly
that the nightly holds it); the README basename match, P4 E; no corpus
document holds a datum, P3 M (a node kind no corpus row reads).

- 2026-12-23 — **CI is in busy mode, and some queued runs were cancelled** (CIW orchestrator, at Ev's request in chat; the same note is on every program with work in the queue). About 02:54Z to 03:05Z I cancelled queued runs that no merge waits for: `closure` runs on every PR, and `merge ref` runs on branches with no open PR. No PR's `CI` run and no recent probe was cancelled by me, and a run already going was meant to be left alone. Nothing needs re-running: busy mode turns `closure` off, and the nightly finds what it would have found.
  - **Please read the new rules now:** "Busy mode" in `memories/orchestration-model.md`, section 2 of `docs/prompts/implementer-discipline.md`, and `memories/local-battery-scope.md`. Pass them to lanes already running, whose briefs are older.
  - **In short:** keep a PR in draft until its review is in and its fixes are pushed; bundle finished changes into one PR; verify each change once, locally or on CI, whichever is faster.
  - **What you can still free:** cancel your own queued `CI` runs on PRs that will be pushed to again, and queued probes you can do without. Merge main into a branch before dispatching a probe from it, because the probe cap (PR 9834) is read from the branch's own `probe.yml`.
- 2026-12-23 — (VIGIL orchestrator) PR 9865: a full-suite leg of the nightly runs under a 12 GB memory cap with 20 GB of swap, so a test that outgrows the runner ends as one named red and not as a lost leg; the budget goes from 105 to 180 minutes and the 1e-6 row runs as two shards. The scheduled night of 12-23 is its first measurement. The runaway rows themselves are GREEN's `main-red-the-composed-tour-interval-rows-outgrow-a-hosted-runner` (P1). Verified locally (actionlint, shellcheck, the scripts' selftests, two workflow gates), not on hosted CI.
- 2026-12-23 — (VIGIL orchestrator) PR 9874 closes `a-census-ratchet-on-a-main-merge-reds-every-count-main-raised`: a gate that holds a count against the base now allows a PR that merges main into another branch what main brought (main's count less the count where the two parted), so main's own raises no longer red it. The first form, "above the base and above main", was refuted in review from both sides, and the fork is what closed both. Beside it: `interval-square-allowlist --selftest` is red on main, which CIW's `the-square-gates-self-test-plants-two-register-entries-and-the-register-holds-one` already holds.
- 2026-12-23 — (VIGIL orchestrator) PR 9964 (`a-pr-gate-runs-twenty-minutes-before-any-queue`, filed P0): the change filter clones commits without their files and lexes only what it must, clippy, rustdoc and rustfmt stop repeating a pass, and `sym instrument` shares the test job's build. On hosted runners, at equal speed, the lint job is 22 to 30% shorter and the filter about 70 s shorter, with nothing a gate checks changed but a test's own `deny` of `disallowed_methods`, which no test writes. PRs 9985 and 10037 landed the rest of what the lane had found in another form. The row stays open for the alarm. Letter **M**, tier **single review, FULL**. Merged with one hosted red that is main's: `main-red-two-section-end-poses-close-their-junction-at-1e-12-since-10032` (TESSLIE).

## 2026-12-23: first sitting, the state at its end

- **Merged:** 9863 (adoption), 9864 (closure's slots), 9865 (the nightly's legs), 9874 (the gates' ratchet), 9964 (the change filter and the lint job). `closure-runs-hold-…` went in on Ev's word on the PR before its planned review: the tier becomes **orchestrator's read**, since its scheme is PR 9834's, which a FULL review had covered. No draw had been taken for it.
- **The nightly of 12-23** is the first with every eps row whole since 12-19: no leg lost, six runaway tests killed and named, no leg at its budget. The two P1 rows close after two more such nights. Its `record` job failed on GitHub's side (the tag push timed out), so the push is now retried; and two legs' step summaries were dropped for being over 1 MiB, one line of a panic holding a printed body, so `nextest-failures.py` clips a line at 2,000 characters (orchestrator's read, both).
- **The alarm's number** is 10.1 minutes over the last day, from over 20. The three P0 rows wait on the nightly's own reading.
- **Nothing at P0 or P1 is left to dispatch.** The next check reads that night's nightly first. Banded P2: `the-slow-set-job-builds-eleven-minutes-…`, since it saves runner minutes and none of the median.

## 2026-12-23: the daily check, 18:23Z

- **Rows:** nothing new at P0, P1 or unbanded; the five in review wait on the nightly. CIW is `active`, with nothing for this session. GREEN has an orchestrator again and holds the main reds.
- **Taken as the day's test improvement:** `the-corrupt-input-job-builds-topo-twice-at-release-to-run-a-few-tests` (P2). On a pull request the job builds at opt-level 0: 991 to 317 seconds on one box, the same 49 tests. Letter **S**. The orchestrator's own work, so outside the reviewer experiment. Tier **single review, FULL**: the change is ten lines, but it changes the profile that a pull request is tested at.
  Review (PR 10182): approve with fixes, all taken; five doc comments denied the nightly's copy, which is now the only optimized one. Hosted, 13.8 to 3.8 minutes.
- **For CIW and GREEN:** `.config/nextest.toml` lists `a_box_answers_as_its_members_or_escalates` twice on main, which reds the slow-set check of every PR that runs a test job. PR 10190 (CIW) mends it.

## 2026-12-24: the daily check, 18:23Z

- **Correction to the entries above:** the latency figures of 12-23 (10.1 minutes) and the alarm's green on 12-24 (5.5) counted draft PRs' runs, which run nothing. Runs that did work took 42.6 minutes at the median in the first of those days and 28.3 in the second. The three P0 rows stay open, and PR 10839 mends the alarm.
- **Nightly 51517239357** (main `b5f71c32d3`): night 2 of 3 for the two P1 rows; every leg whole, none near its budget. Its tag push was refused again, so the last night is read from the Actions API instead (PR 10839).
- **Taken:** the lint job's gates step (`the-lint-jobs-gates-step-is-back-at-three-minutes`, letter **M**, tier **single, FULL**: it changes the readers most gates share), and the mesh budget job, with the alarm and the tag in PR 10839 (letter **S**, tier **single, FULL**: an alarm that reads wrong is worse than none).
- CIW is `active`; its open P1 and unbanded rows are its orchestrator's. GREEN is `active` and holds the main reds.
  Reviews (both approve with fixes, all taken). Hosted: the mesh budget job 7.8 to 2.4 minutes (482 tests), the gates step 235 to 100 seconds (one run each, against the day's medians).
- **Main's reds in those runs:** three slow rows and the tour's impeller, filed on GREEN (`main-red-three-slow-fast-set-rows-and-the-impellers-digest-on-12-24`). The slow set named a renamed `editor-core` row, which reds `test (app)`; main has the new name since.
- 2026-12-25 — **From SMOOTH, a crossing on this program's ground:** `smooth/recourses` rewords every path refusal that spelled a builder call, so that each says the act and the step's name ("continue smoothly (`tangent`)") on every door. The tests that pinned the old wording move with it, in `crates/profile/tests` and `editor-core`'s refusal census, which also drops two `FILED` entries.
- 2026-12-25 — **From BOXFINISH, a crossing on this program's ground:** `boxfinish/an-l-whose-inner-wall-moves-is-read` adds `crates/editor-core/tests/a_sketch_whose_walls_draw_level_certifies_over_a_box.rs`, and re-pins the rows that counted a pair of segments' readings (`docm9_range`'s among them), since the record now holds the pair's answer alone. (an-l-whose-inner-wall lane)
- 2026-12-25 — **The slow set job leaves the tests it does not run out of its build** (`vigil/leave-tests-out`; the daily speed-up session, its numbers on `analysis/speed/daily`). `scripts/leave-tests-out.py` edits the job's checkout, as `cut-self-edges.py` does: a test the selection does not name starts with a panic, so what it calls is type-checked and generates nothing. The measured selection's build goes from 13m14 to 10m31, and its 144 tests give the same results in both builds.
  - **Tier: single, FULL**: an edit that reaches what a selected test runs or reads is a false red. The review found six slow tests that reach another by its name, in a child process or a table of functions (MAJOR), so a test named anywhere outside its own head and comments stays built. Nothing a gate rests on moves: the test job builds every test of the same packages.
  - **Tried and dropped:** the same for the whole slow set in the test jobs' builds. It gave 7% of a kernel build, and a slow test that no longer instantiates would then be found by the slow job alone, or on main.

## 2026-12-25: the daily check, 18:23Z

- **Nightly 51731502766** (main `977a256b55`): night 3 of 3, and the two P1 rows on its legs close. `full suite coverage` was red with every test reported; it now passes over nextest's setup script.
- **The gate's wait** reads 16.3 minutes at the median (p90 26.1, 145 runs) from 00:30Z to 18:25Z, a quiet day. The three P0 rows wait for the nightly of 12-26, the first whose 24 hours all follow the label.
- **Taken as the day's test improvement:** the nightly's `all-features` suite, whose build has lost its runner on every night with a log since 12-15 (GREEN's row, closed here). Letter **S**, tier **single, FULL**: it moves the shared build's step, and a mistake there costs a night. Review (PR 11196): approve with fixes, all taken. `memory.high` goes from both builds (`the-nightly-builds-memory-high-can-stall-it-short-of-its-kill`).
- The other nightly reds have rows: GREEN's on the font readers' doc link and the wasm32 check, CIW's on the square gate's self-test. The code-quality scan of 12-25 filed 18 P3 rows here.
- CIW is `active`, with nothing for this session.
- **Main's reds in PR 11196's run:** a Python row and a slow `sweep` row, filed on GREEN (`main-red-a-python-row-reads-conformal-patch-and-a-donut-row-is-slow-on-12-25`); the impeller's digest and two `sweep` rows at 1e-6 have rows already.

## 2026-12-26: `mesh`'s two test crates build at opt 0 (the daily speed-up session)

- **`vigil/mesh-test-crates-at-opt-0`** closes `mesh-builds-its-two-test-crates-at-opt-2-in-every-test-job`: the build of `test (app)`'s packages goes from 763 s to 673 s on one box, and what ends it is `editor-core`'s `tests/all.rs`. Letter **E**, tier **single, FULL**: the wrapper decides what every test job builds. The day's numbers are on `analysis/speed/daily`.
- **Merged:** PR 11374, the slow-set job's build without the tests it does not run.
- **Filed on GREEN:** two import rows over the one-second bar (`main-red-two-bent-pipe-import-rows-are-over-the-one-second-bar`), on main since PR 10588; every run that tests `step-import` is red by them.

## 2026-12-26: the daily check, 18:23Z

- **Nightly 51902506956** (main `8ac85a28f1`): every eps leg reported and `full suite coverage` is green. The `all-features` suite built and ran, its first run with a log since 12-15 (43m45s of build, 23,729 tests, three red). The shared build held under `memory.max` alone, with no kill and at least 2.7 GB available.
- **The alarm** reads 16.4 minutes at the median (p90 32.5, 199 runs), the first scheduled night whose 24 hours all follow the draft label. **The three P0 rows close.** The 24 hours to 18:28Z today read 19.3 (p90 53.3, 288 runs), so the margin under 20 is thin.
- **The shared build took 185 minutes of the job's 200**, against 111, 122 and 152 the three nights before. The runner was slow from the start (`topo`'s lib took 20 samples against 12, before memory was short), so it is not the new cap. The limit goes to 240.
- **Taken as the day's test improvement:** that build compiled 24 example programs at opt-level 2 that no test runs, 13 to 15% of the rustc processes its sampler saw on the last four nights. Side by side on two machines it saved no wall time as read (162 minutes with, 168 without); allowing for the second being 1.17 times as slow on the same units, 162 against 143. Letter **E**, tier **single, FULL**: nothing but the nightly reads this build, and a mistake there costs a night.
  Review (PR 11699): approve with fixes, all taken. The archive was the only build of eight examples at default features, so the nightly's watertight job, three minutes long, now runs `cargo check --workspace --examples`.
- **The nightly's viewer job was cancelled at its 45 minutes** with 2,917 of 3,581 tests reported and the listing check unrun; no row held it. Its suite was 2,477 tests on 12-23, and its test pass took 17, 21 and 28 minutes on the nights before. It now builds with the `all-features` job's settings: libraries and viewer's own unit-test harness at opt 1, `tests/all.rs` at 0. Letter **E**, tier **single, FULL**, in PR 11699. One hosted run each over all 3,619, external crates + build + tests: 1,958 seconds as it was (70 + 239 + 1,649), 1,142 with the change (133 + 763 + 246), and 1,705 with `tests/all.rs` at opt 1 too, on a slower machine. The PR's viewer job runs the fast set only and keeps opt 0: 829 against 989. Not tried: viewer's harness at opt 0 over the optimized libraries. Review: approve with fixes, all taken.
- **Filed on UX:** a viewer row that failed once in two passes of that build (`the-first-of-many-offered-acts-is-worked-out-again-at-its-press-on-a-fast-build`).
- GREEN's `main-red-fourteen-tests-no-row-holds-at-the-nightly-of-2026-12-26` and the rows it names hold the night's red tests. CIW is `active`, with nothing for this session.

## 2026-12-27: the daily check, from a check-in at 12-28 03:38Z

- **Nightly 52062352842** (main `654cfd53fa`), the first with PR 11699 in it. The shared build took 128 minutes, from 185, 111, 122 and 152 on the nights before; PR 11699 had put it near 143 at one speed. `editor_core`'s lib took 48 samples, between the 35 of a fast night and the 58 of 12-26's. The viewer job finished in 26 minutes with all 3,621 tests reported: build and tests 1,277 seconds, against the trial's 1,142. The watertight job's new step took 69 seconds.
- **That build used 19.9 GB of its 23 of swap**, from 15.3 the night before: without the examples between them, more of the large test binaries compile side by side. It gets 32 GB, on a disk with 65 free.
- **The alarm** read 20.0 minutes at the median, p90 55.1, over 266 runs, and passes at its limit. The 24 hours to 12-28 03:39Z read 19.0 (p90 38.6, 138 runs). The next check reads it first: past 20 it is a P0 here.
- **`Any pins under the first-refusal mutant` lost its runner** six minutes in, as on 12-26; no row held it. Taken as the day's test improvement (PR 11979): capped like the other two large builds, and one build in place of two, since the plan that aims the mutant is now a file that the test binaries read. Hosted, both versions capped, one run each: 22 minutes as it was, 13 with the change, and 11.1 and 6.3 GB of swap, where a bare runner has 3. On one box 1,879 seconds and 553, the first with a review's light load beside it. Letter **S**, tier **single, FULL**: a check that reads green while it checks nothing is worse than a lost one. Review: approve with fixes, all taken; one was a way for the new script to do just that.
- **It names three pins of 54 that pin nothing**, the same three in all four runs: the spline cylinder's (EMBEDSMOOTH's row), and two that no row named, filed on BOXFINISH and ONECOPY. So the job stays red until those are met.
- Its other reds have rows on GREEN, the seventeen new ones on `main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa`. Nothing here is open at P0, P1 or unbanded. CIW is `active`, with nothing for this session.

## 2026-12-28: rustdoc reads the check that clippy just made (the daily speed-up session)

- **`vigil/lint-rustdoc-reads-clippys-check`**: the lint job checked every crate twice, once for clippy and once for rustdoc, because cargo keeps a unit per compiler wrapper. The workspace pass now runs under clippy's wrapper and the first clippy pass's arguments, so it finds those units in `target`, and it runs beside the last two clippy passes, with `viewer`'s own pass beside it. On one 4-core box, from the third-party crates alone, clippy and rustdoc together go from 696 s to 502 s on the usual closure scope and from 861 s to 504 s at tier `all`. The same crates are documented under the same lints. Peak memory goes from 11.4 to 11.9 GB.
- **It needs `topo` in the scope.** `--all-features` reaches only the crates that are checked, so without `topo` everything above it has other features and rustdoc makes its own check, still beside the clippy passes: 734 s to 485 s for the closure of `editor-core`. Of 52 merges to main in four days that touch a crate's `src` or `tests`, 48 have `topo` in the closure (the review's count).
- Letter **E**, tier **single, FULL**: every pull request's lint job runs this. `cargo clippy`'s private spelling (`CLIPPY_ARGS`) is what lets the units match. If it moves, the pass checks and lints the crates again: slower, never green on a broken link, and the gate's self-test, which the nightly runs, says so.
- Review: approve with fixes. Taken: one spelling of the `cargo doc` command and a private item's link in the self-test under the new flags (a mutant that dropped `--document-private-items` had passed), the scope rule above, a rustdoc crash's own message printed, and four comments. Not taken: no arm fails if `viewer`'s pass ignores its own directory, which costs time alone; a red clippy pass is reported after rustdoc ends, not before.
- **Not a duplicate, and left:** `editor-core`'s documentation alone takes three minutes, because rustdoc works out the auto traits of its generic types one at a time. The day's numbers are on `analysis/speed/daily`.

## 2026-12-28: the daily check, 18:23Z

- **Nightly 52231440220** (main `2d867c8eb8`), the first with PR 11979 in it. `Any pins under the first-refusal mutant` reported in 13 minutes, red on the three pins already filed. The shared build took 125 minutes and used 18.2 GB of its swap, now 35. Every eps leg and the viewer job (25 minutes) reported.
- **The alarm** reads 17.1 minutes at the median, p90 33.5, over 118 runs in the 24 hours to 18:24Z, under its limit of 20.
- **Taken as the day's test improvement:** `k-lint (release-default)`, 148 minutes last night and the longest job outside the suites. It built the tour and the kernel twice, 51 minutes for the suite and 35 for `cargo run`, since the suite's dev-dependencies turn `test-support` on. The two `cargo run` steps now run the binary that the suite built. On one box at opt 1 the second build took 852 seconds and takes none, after a first of 919. Both binaries write the same corpus document and the same certified cells at the two other eps, wall times aside. Letter **S**, tier **single, FULL**: only the nightly runs these steps, so a mistake there costs a night. Review (PR 12058): approve with fixes, all taken. What it gives up: no run in CI now takes the certified cells without `test-support`.
  - **Tried and dropped:** the same for the K sweep, whose tour build `k-lint (dev-probe)` makes twice, at 4 minutes. It needs a crate's test feature spelled in a script, which `scripts/gates/test-support-self-edge.sh` rules out.
  - **Left for another day:** the suite step also compiles the tour's two examples at opt 3, and nothing in the nightly runs them. `--tests` would have to go on all of the job's nextest calls at once.
- The night's other reds have rows on GREEN, the 23 new ones on `main-red-twenty-three-new-nightly-rows-at-2d867c8eb8`. Nothing here is open at P0, P1 or unbanded. CIW is `active`, with nothing for this session.

## 2026-12-29: the daily check, 18:23Z

- **Nightly 52457101177** (main `ea04d42367`): every eps leg reported and `full suite coverage` is green. The shared build took 150 minutes (125 the night before) and 18.1 GB of its 35 of swap. The alarm reads 16.5 minutes at the median, p90 30.7, over 137 runs.
- **`k-lint (release-default)` lost its runner** eleven minutes in, in the tour suite's build, before the steps that PR 12058 changed: the first loss in its 24 runs since 12-08. A trial of the same build on main `51a276497a` lost its runner too, seven and a half minutes in. At that minute the capped build beside it held 19.4 GB of memory and swap, and a bare runner has 19. So main has outgrown a bare runner here, and most nights to come would lose the row.
- **Taken as the day's test improvement:** that build runs under `capped-build.sh`, as the nightly's other three large ones do. In the trial it finished in 2,379 seconds with 10.5 GB of swap, where a bare runner has 3. The three nights before took 2,324 to 3,066, bare. After it, a second `--no-run` built nothing, the corpus document came out the same, and the certified cells at 1e-6 took 135 seconds, so PR 12058's saving holds on a hosted runner. The tessellation sweep's build (`k-lint (release-budget)`) compiles the same crates at opt 3 and gets the same cap; it has not lost a runner. Letter **S**, tier **single, FULL**: only the nightly runs these steps. Review (PR 12274): approve with fixes, all taken; the steps after the build now wait on it, where each would have built bare.
  - **Tried and dropped:** `--tests`, to leave the tour's two examples out of the build (left for another day on 12-28). Side by side on two hosted runners, 2,441 seconds without them and 2,379 with. At opt 1, as a pull request builds it, 692 and 722 on one box.
  - **Not capped:** the render lanes' tour job, which builds the same crates at opt 3 on pull requests too. It has not lost a runner in the last ten nights.
- The night's red tests are GREEN's (`main-red-fifty-six-new-nightly-rows-and-the-teapot-at-ea04d42367`). Nothing here is open at P0, P1 or unbanded. CIW is `active`, with nothing for this session.

## 2026-12-30: the daily check, 18:23Z

- **Nightly 52686364831** (main `e530b1350b`), the first with PR 12274 in it. `k-lint (release-default)` finished in 76 minutes, from 148 on 12-28 (12-29 lost its runner). Its build took 45m38s under the cap with 7.0 GB of swap, and all seven later nextest calls and binaries reused it, so PR 12058's second build, 35 minutes on 12-28, is gone. The suite's own tests took 14 minutes, from 38, which neither PR explains. `k-lint (release-budget)` held its cap too, with 5.0 GB of swap.
- The shared build took 156 minutes with 21.8 GB of its 35 of swap, up from 18.1. Every eps leg reported and `full suite coverage` is green. The alarm reads 19.6 minutes at the median, p90 36.7, over 233 runs: under its limit of 20 by little, so the next check reads it first.
- **The render lanes' `scene inputs` job lost its runner**, the job that the entry of 12-29 left uncapped: its second build, the gallery probe's, ended with exit 143 while the kernel compiled at opt 3. No picture was drawn that night.
- **`rustdoc (gate, every root)` read nothing**: PR 12338 gave `doc-gate.sh` a self-test that greps cargo's output for `Checking clean`, and the nightly sets `CARGO_TERM_COLOR=always`, which puts a colour code between the words. No other job runs that self-test (`the-rustdoc-gates-selftest-runs-only-in-the-nightly`). It now asks cargo for plain text, and passes under `always` and `never`; before, it failed under `always`.
- **Taken as the day's test improvement:** `scene inputs` builds at opt 1. It compiled the kernel twice at opt 3, 36 and 42 minutes on 12-29, to run the tour for seven minutes and the probe for two. Side by side on two hosted runners, both builds, the tour, the gallery and the probe took 5,972 seconds at opt 3 and 2,996 at opt 1: builds 5,341 and 2,202, runs 631 and 794. Opt 3 needed up to 5.8 GB of swap where a bare runner has 3, and opt 1 none. All 2,018 files that the tour writes, the wild generator's nine and the probe's report are the same at both. Review (PR 12395): approve with fixes, all taken; the output caches' keys now name the level. What it gives up: no CI run now takes the gallery probe or the wild corpus at opt 3. Letter **S**, tier **single, FULL**: this job writes what the committed renders are drawn from.
  - **Left for another day:** the viewer's GUI lane builds the viewer at opt 3 in 33 minutes, and in 15 and 17 at opt 1. Its frames were not compared: they need the tour's output, which that trial lacked.
- The slow set named a test of `topo` that PRs since have renamed; main has the new name. The night's other red tests are not filed on GREEN yet. Nothing here is open at P0, P1 or unbanded. CIW is `active`, with nothing for this session.

## 2026-12-31: the daily check, 18:23Z

- **Nightly 52908211335** (main `aa5957bb76`), the first with PR 12395 in it. The render lanes' `scene inputs` finished in 38 minutes, from 90 on 12-29 (12-30 lost its runner), and every picture was drawn. `rustdoc (gate, every root)` reads again. The shared build took 179 minutes of the job's 240, from 156, with 20.7 GB of its 35 of swap: at that growth it meets its limit in about three nights. `full suite coverage` is green.
- **The alarm is red: 26.1 minutes at the median, p90 32.3, over 26 runs**, past its limit of 20. That is a P0 here: `the-pr-gate-is-back-past-twenty-minutes-behind-the-kernel-shard-and-the-slow-set`. `test (kernel)` ended 10 of 24 runs and the slow set 10, on runners with room to spare.
- **Taken as the day's work, both in `scripts/ci-filter.py`:** the test job has a third shard, `sweep`, which takes geom-brep's tests too, and a slow selection with 100 tests or more in one crate runs in parts, two runners for each such crate. Hosted, builds included: the kernel tests of a common diff take 914 seconds in the longer shard where they took 1,432 on one runner, and the slow set of four merged PRs 651 to 912 in the longest part where it took 1,080 to 1,701. Replayed on the 24 runs, the median goes from 26.3 to 18.3 or 19.1, by what is assumed of the scopes not measured. It costs runner minutes, which CI has: the row has the figures, and what was tried and dropped. Letter **S**, tier **single, FULL**: a part that drops a test would read green. Review (PR 12405): approve with fixes, all taken. It found no test that leaves the gate over 15,000 random scopes and 700 random selections. The self-tests didn't hold that, and do now; the drift check's request budget and one local reader had the old two shards.
- The mode alarm is red as well, for `normal`; GREEN's PR 12402 answers it. The night's red tests are GREEN's (`main-red-five-new-nightly-rows-at-aa5957bb76`). Nothing else here is open at P0, P1 or unbanded. CIW is `active` with its own orchestrator, so nothing for this session.

## 2027-01-01: the daily check, 18:23Z

- **Nightly 53094285099** (main `47484b3620`), the first with PR 12405 in it. The alarm reads 3.7 minutes at the median over 11 runs, a day of stopped programs, which says nothing for its P0. The drift check's new `sweep` job built and judged as it should, on three runs' readings. CI is in normal mode (GREEN's PR 12402) and that alarm is green.
- **The shared build of the full suite took 216 minutes of its 240**, from 179, and 27.1 GB of its 35 of swap. Every eps leg runs from its archive. Filed as P1, `the-nightlys-one-build-of-everything-is-a-night-from-its-limit`, and taken as the day's work: the gate's three test shards now build on a runner each, at the same settings, and the legs run each build's tests. Built at the same commit on GitHub, the three take 117, 66 and 43 minutes. The row has the lighter builds that were timed and dropped. Letter **S**, tier **single, FULL**: a shard that no leg runs must not read green; coverage holds the legs to the listings, and `fast-set-drift.py --selftest` the listings and legs to the gate's shards (the review's find).
- **The wasm32 check is green again**: it stopped every night since 12-24 at `dev-externals`, whose `getrandom` has no wasm32 backend (`main-red-the-nightlys-wasm32-check-stops-at-dev-externals`, GREEN's, closed with this). Run here, the kernel and `editor-core` check for wasm32. It has its own job now.
- The night's red tests are GREEN's, closed in its PR 12409. Nothing here is open at P0, P1 or unbanded but this row and the alarm's. CIW is `active` with its own orchestrator, so nothing for this session.

## 2027-01-02: the daily check, 18:23Z

- **Nightly 53253741203** (main `bc01f4d6e9`), the first with PR 12413 in it. The three builds took 96, 54 and 39 minutes of 240, the suite 3.2 hours to its coverage check for 5.8 the night before, and every row read all 36,327 tests. `the-nightlys-one-build-of-everything-is-a-night-from-its-limit` is closed. The wasm32 check is green, and the attribution retried nine of its ten reds from three archives.
- **The PR gate's alarm**: 13.3 minutes at the median over the night's 16 runs. Programs run again, and CI went to busy mode: read by hand at 18:30Z, 16.4 over 64 runs, p90 34.7, with a job's wait for a runner at 7 minutes at the median. The P0 asks for a scheduled nightly on such a day, so it stays open for the next one.
- **The criterion benchmarks ran out of their 30 minutes**, 28 of them the build. The measurement was committed, and the lint was not read. The limit is 60 now, and the clippy step goes back to the commit that was run, where it linted main's tip (`criterion-clippy-lints-mains-tip-after-the-measurement-commit`, CIW's, closed with this). Tried and dropped: `editor-core` at opt 0 in that root, since no row calls it. The build fell from 26 to 16 minutes on one runner and no row's time moved, but 3,731 of the symbols in the binary came from that unoptimized crate, the sorts and drops of `topo`'s own types among them, so a row could slow with no red to say why.
- **Taken as the day's test improvement:** the nightly's `all-features` suite built with crate-local ThinLTO, which every job of the PR gate turns off. ALLFEAT Letter **S**, tier **single, FULL**.
- The night's other reds are GREEN's to read: tests, rustdoc, three of the `Any` pins, and the demo tour, which panics at `demos/tour/src/world.rs:377`, so no picture was rendered. Nothing here is open at P0, P1 or unbanded but the alarm's row. CIW is `active` with its own orchestrator.
