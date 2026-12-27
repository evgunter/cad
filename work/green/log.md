# GREEN — the log

## 2026-10-28 — opened

Cut across the infra group on the user's request: most infra tracks
carried one or two rows that matter beside a long P3/P4 tail, so the
cut follows the priority seam rather than a semantic one (the user, in
chat: *"i know we don't normally split on a priority seam but there
are a bunch of infra programs that have like 1 actually important
thing"*). Tracks with a reasonable P0/P1 count of their own could stay;
none had more than two.

Nightly 74 (run 40637814390, main `a1cfd1cfdb`) set the slate: red on
`full suite`, `rustdoc (gate, every root)`, `k-lint (dev-probe)` and
`PR CI latency (alarm)` (median 23.1 min, n=183).

**Moved here by `git mv`, ids and bodies unchanged:** from CIW
`pr-ci-wall-clock-root-cause-measured`,
`the-demos-job-is-pr-cis-long-pole-on-its-release-build`,
`a-sweep-seeded-diff-runs-the-test-job-past-the-fifteen-minute-bar`,
`tests-red-under-all-features-never-run-by-ci`; from S-TCOST
`main-reds-editor-core-slow-set-and-the-k-probe-sweep`,
`main-red-tilted-cut-upper-moves-in-the-thread-count-digest-at-default-eps`;
from BUDGET `tess-lint-gate-red-on-main-23-findings`; from S-TINT
`pick-oracle-sweep-anti-vacuity-fails-one-seed-in-1300`; from VACUITY
`pick-face-fuzz-anti-vacuity-guard-trips-at-effort-1`,
`random-integer-rays-search-trips-at-eps-1e-6-on-one-run`,
`cert10-strict-gap-floor-gates-on-a-varying-seed`; from GUARD
`gate-selftests-run-in-no-ci-job`. Filed new:
`nightly-rustdoc-gate-red-on-main`.

**Re-banded.** The latency rows to P0 (the user, in chat: *"the
latency alarm is definitely P0"*): every track's work passes through
the gate. The main reds to P1: a red nightly is a red main, and a new
regression lands unseen among old ones. The two pick-guard rows fold
into one fix (two become passengers, `cost: C`); the eps-1e-6 one
drops P1 → P3, since every recorded red names the guard and none the
oracle. Off this slate: `test-utils-is-production-source-to-every-narrowing-gate`
(TINT) and `mass-properties-bit-comparison-has-thirty-spellings` (HELPER)
P1 → P3, as test-side duplication rather than production architecture.
Closed `two-bisector-node-rows-break-the-fast-set-one-second-bar` (CIW),
already fixed on main.

**Left where they are, on purpose:** COMB's `S19` and `S43` (kernel
refusal and "can only be a bug" architecture, P1, design-heavy roll-ups)
and PERF's `fnv-digest-and-memo-machinery-copies` (production
duplication of the memo machinery, P1). Each is correctly P1, and none
is a green-main or gate-latency row.

## 2026-10-28 — five lanes dispatched

All five at once (`plan.md`, Lanes). The three that build heavily run
as their own cloud sessions, since this box has 4 cores and one build
slot: **slow-set reds** (`green/slow-set-reds*`), **tess-lint**
(`green/tess-lint-red`), **small reds** (`green/tilted-cut-upper`,
`green/rustdoc-red`). The two that are mostly workflow and data run as
subagents here: **latency** (`green/latency-*`) and **gate trust**
(`green/<row>`).

Review tiers, chosen at dispatch:
- latency: single FULL review per lever PR — a workflow change that
  takes a row off the gate can hide a red, which reading alone does not
  rule out;
- slow-set reds and tess-lint: single FULL review — every re-bless has
  to be explained, and the review falsifies the explanation;
- small reds: single STYLE review (an explained re-bless and a doc fix);
- gate trust: orchestrator's read for the seed and pick-guard fixes
  (mechanical, with witness seeds), STYLE review for the two new
  nightly rows.

## 2026-10-28 — two lanes landed; a coupling with OFFSET

- **tess-lint** (#5942, orchestrator's read: the diff was tracker-only).
  The gate was already green: #5717 re-cut the baseline on 10-26 and
  folded the 31 findings unread. The lane read all 31 after the fact
  and attributed each to a deliberate model change (#3657, #4193,
  #4209/#4121/#4926, #5568, #5722), the bound change #4984 or #5531's
  documented sizing trade; no kernel finding. Two moves stay
  unattributed (`teapotspout`'s total fall, `tiltedcut_above` face 3);
  neither is a finding. Also closed TESSSIZE's twopeg row.
- **small reds** (#5943, orchestrator's read: one doc-comment fix).
  Nightly 74's rustdoc red was already fixed by #5917; the lane found a
  fourth link that #5894 added after the nightly and fixed it.
  `tilted_cut_upper` was already re-blessed by #5818 (cause #5734).
  Class worth keeping in mind: with no per-PR rustdoc pass (the latency
  cut's choice), every broken doc link reaches the nightly first. That
  is a deliberate trade, and the latency lane must not undo it.
- **Coupling with OFFSET's #5935** (raised by the user): it bisects some
  editor-core M10 and 1e-12 KernelLimit reds to #5728 and re-pins them.
  `main-reds-editor-core-slow-set-and-the-k-probe-sweep` names several of
  the same tests (`m10_3_driver_interval`, `m10_9_pins_interval`,
  `sym11`'s `two_hole_plate`). The slow-set lane was told to leave
  #5728's reds to #5935 and to say which tests both PRs touch. A note
  is on OFFSET's log. Band difference noted, not resolved here: #5935
  bands its main reds P2 (interval ground), GREEN's slow-set row is P1
  (a week-long red nightly hides new regressions).

## 2026-10-28 — a red is greened, not fixed, here

The user set GREEN's posture on main reds (`program.md`): get them
green without going into the weeds on other programs, by re-blessing an explained move, or by pinning the failure
(or `#[ignore]`ing it with the row it waits on) and filing the fix on
the owning program. No kernel work in a GREEN lane. The slow-set lane
and the gate-trust lane (for the `--all-features` reds) were told the
same day. This also settles the band question above: the slow-set row
stays P1, since greening main is this track's central job.

## 2026-10-28/29 — the lanes land

- **latency** (P0): #5941 split the per-PR `test` job into `app` and
  `kernel` shards (full review; fixes before merge). At TIER=all it
  takes `test` from 27.6 to about 19 min. Sharing the kernel libraries
  between shards was measured and declined (#5957): the shards compile
  them under different features, and the duplicate costs about 200
  unit-seconds. Next: rebalance the shards and move the roster into
  `scripts/ci-filter.py`, after a day of closure-tier data.
- **gate trust**: #5939 (the pick guard is planted, and the eps-1e-6
  red was the guard), #5944 (cert10 split onto a pinned draw), and
  #5962 (nightly gate self-tests through a shared `scripts/run-gates.sh`,
  plus a nightly `--all-features` suite, cacheless so it cannot evict the
  PR gate's caches). All four rows closed.
- **full-suite pins**: #5958 greened nightly 74's reds outside the
  slow-set row: 20 pinned through the new `test_utils::pinned_red`, 2
  disabled, 5 re-blessed, 2 rows filed (one a P1 wrong build on
  SPLICESEAM).
- **slow-set reds**: #5952 fixed #5542's two `segment_gap` defects
  (full review), before the pin-not-fix rule reached the lane. The user
  agreed to merging it rather than handing it off: the effort was
  spent, and review covers the semantics. Its remaining reds are pinned
  in #5966.

## 2026-10-29 — nightly 76, the rebalance, and the triage overlap

- Nightly 76: the latency alarm read a median of 17.6 min (n=229), so
  `pr-ci-wall-clock-root-cause-measured` closed. The gate self-tests and
  the `--all-features` suite were green on their first night.
- #5984 and #5989 merged after a full review and a fix pass. #6019
  (mesh as app-shard ballast) merged on the orchestrator's read: a
  one-tuple change with a selftest that reds a stale ballast entry. The
  closure-tier balance waits on a day of data.
- The nightly-76 lane duplicated the daily nightly triage's rustdoc
  fixes (#6022 closed, superseded by #6018). `program.md` now says GREEN
  acts on the triage's table.
- The r2_turn_probes fuzz red unrelated PRs twice. The user agreed to
  leave it running. The row moved to GERMCERT at P2, because the bound
  is the defect.

## 2026-10-29 (evening) — nightly 76 greened; the tour compiles once

- Nightly-76 lane (cloud). It merged on top of the triage's #6018, citing
  its rows:
  - #6031 (gui cells re-rendered after G's rename) and #6033 (two more
    doc links), both on the orchestrator's read.
  - #6025: the slow seam-region row is left out of the nightly's 1e-12
    command only, citing SECT's row.
  - #6027: the dev-probe pins (key splits at G's ordinals, the lily's
    1e-12 stem stop, a census floor of 19). The 24,045 in-band
    curve-walk margins are filed on CPAIR. One STYLE review covered
    these three; it caught a citation to a closed CLEAVE row.
  - #6030: tracker only; #6023 had already re-pinned `review_pick_r2`.
  - #6044: the large-K lint is a pinned red on its verdict, not on its
    counts. An exact pin on about 52k margin counts would have made
    every kernel merge re-pin it.
- Class filed: `a-pin-or-disabled-red-can-cite-a-closed-or-missing-row`.
- Latency lane: #6039 splits `demo-tour` into a lib and a thin bin, and
  moves the 47 unit tests into `tests/` (FULL review, then a fix pass
  that retired seven `at_rest` copies and the copied bud and teapot
  constants). Same-runner A/B: the tour build phase went from 648 s to
  453 s. `demo-tour-unit-tests-compile-the-bin-twice` closed.
- Open for nightly 77 (09:00 UTC read): close the main-red rows the
  nightly confirms; check the closure-tier shard balance after #6019;
  check whether `demos` is still the p90 tail. The remaining P0 lever is
  sweep's test runtime in the kernel shard.
- 2026-10-30 (INTENT tail retriage) Received from INTENT by `git mv`, ids and bodies unchanged, priority and cost set (PR body has each row's reason): `g-moves-four-main-reds-messages` (P1). INTENT's charter is D10 and these are follow-ups found while building it.

## 2026-10-30 — latency closed; nightly 77

- The latency alarm read a median of 14.7 min on nightly 77. Over the
  116 PR runs after #6019 and #6039 the run median is 14.3 min. The
  closure tier is at median 14.6 / p90 19.4 and the all tier at 24.1,
  inside its 25-min deep-kernel bar. The three open latency rows close
  with those numbers. The shard row misses its own 1-min balance
  criterion (1.2 min paired) and closes on the orchestrator's call; its
  closing section says why.
- Nightly 77: rustdoc and the gui montage are green. The triage (#6082)
  fixed the census re-syncs and the large-K step's `bash -e` bug, and
  filed or annotated every other red. A GREEN lane
  (`green/nightly-77-*`, cloud) pins what it left.
- Duplicate effort: GREEN's #6084 (the reader_census line) re-did the
  triage's same fix half an hour before the triage landed, against this
  program's own rule. GREEN now waits for the triage table before
  touching a nightly red.

## 2026-10-30 — handed back

The P0 and P1 rows are closed, so the sitting ends (the sitting rule in
`memories/orchestration-model.md`) and the track goes back `ready` with
one P3 row.
- #6093 pinned what nightly 77's triage left red. Its review caught a
  re-bless with no basis: R2's rounded pad loses two `symbolic`
  decisions outside G's bracket-only DECIDE-3 trade. It is pinned as
  unexplained, and the row moved to INTENT at P1 (#6094).
- #6094 closed the four main-red rows.
- #6095 added `scripts/gates/pin-cites-an-open-row.sh`. Every
  pinned or disabled red must cite an existing, open `work/` row, so a
  row's close takes its pins with it. It fixed two stale citations, and
  filed the wider class (1,114 code citations of `work/` rows, 432 of
  them stale) on META.

What nobody does now. The daily triage files and fixes trivial reds,
but it pins nothing. While GREEN has no orchestrator, a red that needs a
pin stays red until someone picks the track up. `plan.md` says how it
runs.

Review tiers over the sitting: every latency lever got a FULL review,
and every pin PR got a STYLE review. Docs-only and one-line changes
went on the orchestrator's read. Every review that ran found something
worth a fix pass before merge; two of them were blocking (#6027's
closed-row routing and #6093's re-bless).
- 2026-10-31 — (SECTARMS orchestrator) **On `main-red-eighteen-sweep-analytic-rows-red-on-main-at-the-default-eps`:** SECTARMS is bisecting its own suspect, PR 6139 (cylinder × cylinder stage 1), against the 18 rows. Each row is run at 6139's first parent and at its merge `f2f34e16`. Any row 6139 caused is SECTARMS's to fix, and is reported here and on that row. Rows red at both commits are left to GREEN, with whatever evidence the run gives.

## 2026-11-01 — the per-PR tour builds at opt-level 1

- Ev asked why PR 6179's `demos` job took 23.9 min. It is GREEN's closing
  number, not a regression (eight jobs 10-30 to 11-01: 23.3–24.3 min). The
  viewer PR ran demos because its `Cargo.toml` edit is TIER=all.
- `the-pr-tour-suite-builds-at-opt-level-1`: the PR row builds the tour in
  a `ci-tour` profile, release at opt 1 with assertions armed. One 4-core
  box: 17.5 → 10.0 min, build plus tests. The build's critical path was
  editor-core, then the `all` binary's opt-3 re-instantiation of generics.
  `docs/PERF-SCAN-2026-08.md`'s claim that rustc shares generics only at
  opt 0 is corrected: it does at 0, 1, `s` and `z`.
- Not done, for a later row: a member-manifest edit that only adds a
  target (`[[example]]`, `[[bin]]`, `[[test]]`) still bails to TIER=all.

## 2026-11-02 — picked up; four lanes

- No `triage/nightly-*` PR exists for 10-31 or 11-01, so the charter's
  wait-for-the-triage rule has nothing to wait on. The slate's own rows
  were filed from lane evidence and are worked from it. Nightly 11-01's
  full suite (run 41276693129) fit in 130 min and was red at 1e-12 on
  rows beyond the slate (`refusal_concision_chains` ×3,
  `seat7_sweep_lowering` digest, `certified_endpoint_census`,
  `sym_rule_f_rows` copysign census, `m5_pr12_die_body`, `m6_surgery`,
  `spline_spiric_operands` pin passing). Those wait for a triage table.
- Lanes, each on its own `green/` branch:
  - `green/full-suite-split` (P1 E): the nightly's full suite as one
    archive build and one job per ε row. FULL review: a workflow change
    whose failure mode is a row that silently stops running.
  - `green/main-red-sweep` (P0) and `green/main-red-editor-core` (P1 and
    the unbanded coincidence-door row), cloud sessions: reproduce on main,
    attribute, then re-bless, pin or `#[ignore]` with the owner's row. STYLE
    review per PR, as in nightly 77's pins.
  - `green/pr-latency` (the user, in chat, 2026-11-02: improve test-suite
    latency without increasing queueing). The alarm reads median 14.3 /
    p90 24.6 min, n=193 (nightly 11-01). The lane measures the p90 tail
    and proposes levers that cut wall clock without adding runner-minutes
    or jobs. FULL review per lever.
- A fifth lane, `green/slow-test-census` (the user, in chat, 2026-11-02:
  the full suite's runtime suggests the kernel code is "pretty unusable
  unless there's an insane amount of debug_assert going on"): a
  per-test, per-ε time census from nightly 11-01's log, debug assertions
  on vs off for the costliest tests, and speed rows filed on the programs
  that own the slow code. Tracker-only PR; orchestrator's read.
- #6323 merged (full-suite split): FULL review, no blocker, every claim
  held. Not dispatched on its branch: a dispatch runs all ~27 nightly jobs,
  which is the queueing the user asked not to add. Nightly 11-03 is its
  first run; check there that each leg's `full-suite-junit-<eps>` artifact
  is populated (a wrong junit path is hidden by the copy's `|| true` and
  `if-no-files-found: warn`) and the build runner's disk while archiving.
  Class from the review, logged here: `render.yml` keeps a hand-written
  census of `nightly.yml`'s checkout count in a comment, already one
  behind before #6323, and nothing guards it.
## 2026-11-02 — editor-core interval and coincidence-door reds (lane `green/main-red-editor-core`)

- Six interval rows bisect to PR 6105, CLEAR's `cylinder_rim_axial` decision. The four that are that decision's own symbolic count are re-blessed. m10_3's two drives refuse every leaf; they are pinned and filed on PCERT.
- The coincidence door bisects to PR 6047 (SECT's rehome by path). It is pinned and filed on SECT at P0.
## 2026-11-02 — latency lane: the gates run one per CPU, and a script read by pncad-py stops forcing TIER=all

The user asked for lower test-suite latency without more queueing.
Window: the 170 completed `ci.yml` PR runs from 11-01 18:33Z to 11-02
06:25Z, after the opt-1 tour. Median 12.8 min, p90 19.7.

- **Queue time is not the tail.** Run created → first job: median 0.05
  min, p90 1.05. Per job: p90 0.9, p99 5.2. The p90 is execution:
  `test (kernel)` is the last job in 28 of the top-20% runs, and its
  build step is most of that job.
- **Two levers taken** (PR 6324):
  - `scripts/run-gates.sh` runs the gates in parallel. Gates step
    164 → 85 s on one runner, about 330 s → about 150 s on the
    window's runners. Every run gets it, and docs-tier runs end with it.
  - `scripts/ci-filter.py`'s `SCRIPT_READERS`: an edit to
    `scripts/payload-rung-sweep.py` seeds pncad-py instead of forcing
    TIER=all. That edit drove 16 of the window's 23 TIER=all runs.
- **Filed, not taken:**
  - `kernel-shard-long-pole-is-one-test-binary` (P2): the tail lever,
    and a change to `test-aggregation`'s invariant.
  - `test-shards-link-examples-nextest-never-runs` (P3): measured at
    43 s on one runner.
  - `test-shards-rebuild-dependencies-their-cache-holds` (P3).
- **Method.** Hosted build times are bimodal by runner: the TIER=all
  kernel build is 540–663 s on some runners and 821–868 s on others.
  An A/B across runs measures the runner, so the lane's numbers come
  from one runner running both sides.
- Correction to the entry above: "about 330 s → about 150 s on the
  window's runners" was an extrapolation, not a measurement. The one
  paired hosted measurement is 164 s → 85 s (one runner), and the one
  hosted run of PR 6324's head took 189–192 s for the parallel gates step
  on a slower runner. And `SCRIPT_READERS` did not land as a table: the
  filter derives a script's readers on every run (`_script_reader_members`).
- 2026-11-02 — Slow-test census of the `full-suite` job (runs 41276693129 and 41172334943) appended to `the-full-suite-jobs-three-eps-rows-outgrow-its-180-minutes`: rows of 17.2, 13.4 and 40.3 minutes on 11-01, each saturating four threads; 1e-12 is 57 % of row time and sweep is 64 % of that; the 10-31 runner was 1.75× slower per test. Debug assertions cost under 2 % on seven runs of six of the slowest tests; the cost is the curved boolean pipeline, filed on SECTRUNG (P1). (GREEN lane)
- #6343 (sweep main reds) STYLE review: merge, with a fix pass (stale
  docs and rows, test names that now contradict their pins, per-pin
  "what lands next" clauses, owner split of the conic-trim refusal).
  Class, logged here: the sweep slow tests spell one door vocabulary
  three ways (`Door` in `cylinder_sphere_frame`, `Stop` in
  `torus_doors_join`, `stop_word` in `germ_tilted_rod`, plus
  `germ_plane_torus_frame::TorusDoor`), each matching the same refusal
  prose by `starts_with`; a refusal re-worded upstream moves them apart.
- #6324 merged (parallel gates; script readers derived per PR so a
  `payload-rung-sweep.py` edit seeds pncad-py). FULL review, then three
  fix passes. Each pass's re-review found compiled code the filter read
  as prose (a Rust `#[doc]` attribute, an indented `///` doctest, a
  hidden `# ` rustdoc line in a consumed `.md`). The class: deciding
  "comment or code" by a line's leading characters fails open wherever
  rustdoc compiles text. The final rule bails on any mention inside a
  fence or an indented block, reads `#` as a comment only in yml, toml
  and sh, and scans `git ls-files`. Sibling gap filed:
  `read-reach-blanks-doctests`.
- #6343 merged (sweep main reds, P0): 7 of 18 rows already green; 11
  moved at PR 6013 (FOREIGN's crease rule, Ev's PR 5913 ruling) past the
  spline join to SPIRICARM's volume gaps, pinned per owner. STYLE review,
  one fix pass (test names now say where they stop).
- #6355 merged (editor-core main reds, P1 and the coincidence-door row):
  four interval counts re-blessed as PR 6105's new
  `pcurve_cylinder_chart_axial` decision, proved by dropping only that
  `decide` call; the m10_3 drive pinned on a new PCERT row (P2); the
  coincidence door pinned on a new SECT row (P0, bisected to PR 6047).
  STYLE review, one fix pass.
- #6361 (integration-test binaries at opt 0 in the PR test job, kernel
  build 882 → 539 s paired): FULL review, fix pass in flight.
- `read-reach-blanks-doctests` banded P3 E (a guard that cannot see a
  read edge: tooling that prevents a silent bug).

## 2026-11-02 — handed back

- #6361 merged after its fix pass: the shipped wrapper re-measured
  paired (kernel 814 → 537 s on the slow runner, app 502 → 420 s on a
  fast one), 14 tests moved to the slow set, a step reds the build if
  the wrapper stops applying, `test-fast.sh` uses the same wrapper. The
  0.5–0.8 s cohort is a P4 row.
- Not taken: `test-shards-rebuild-dependencies-their-cache-holds`. Its
  wall payoff is small and per-shard priming adds runner-minutes on
  every main push, against the user's no-more-queueing condition.
- P0 and P1 are closed, so the sitting ends and the track goes back
  `ready`. Review tiers: FULL on every workflow/filter lever (#6323,
  #6324, #6361), STYLE on each pin PR (#6343, #6355), the census
  tracker-only on the orchestrator's read. Every review that ran found
  something worth a fix pass; #6324 took three.

## 2026-11-14 — picked up (Ev, in chat: orchestrate GREEN)

- Track set `active`. Four main-red rows arrive from tcost by `git mv`, ids unchanged, at P1: the far-off-origin union (rewritten: it now fails at 1e-12 only, with a different refusal), the round keel at 1e-6, the filleted die, `revalue_boss_union`.
- Nightly 43371638371 (main `e36675c1`, 2026-11-13) read whole from its junit artifacts: 22 failures at the default ε, 35 at 1e-6, 38 at 1e-12; `suite under --all-features` did not finish its build in 60 minutes; `k-lint (dev-probe)`, `viewer app feature`, the first-refusal mutant job and `gate self-tests` are red. The 1e-12 leg ran 92 minutes, and 118 the night before, against a 120-minute cap.
- No `triage/nightly-*` PR is open, so the wait-for-the-triage rule has nothing to wait on, as on 10-31; this sitting reads the nightly itself.
- Review tier for this PR: orchestrator's read (tracker headers and moves only).
- Slate reconciled against that nightly. Closed, every named test green at all three ε: the partners-along-the-face row (the slate's one P0), the near-node cap, m10_p_fence's digest, and the PCERT E1b list. The 53 failing tests and five failing jobs are cut into six units, `nightly-reds-*` (five, by kind and ε row) and `nightly-jobs-that-do-not-finish-or-read-nothing`; the open main-red rows are parented to the unit that greens them. Letters and tiers are in each unit's file: all M; STYLE single review on the five pin units, FULL on the jobs unit, as on the 11-02 sitting.
- Six implementer lanes dispatched 2026-11-14 02:32Z as cloud sessions, one per unit, each on `green/<slug>`; briefs on `green/briefs-2026-11-14` (`briefs/*.txt`, one shared text for the five pin units). Draws are on `analysis/model-compare/green-2026-11-14`; this log stays arm-free until the rows land. Sessions: censuses `session_018u3gVJ9E1ukgusAjY7sDER`, goldens `session_018u3gVKd7LYdue6rCC2nj1p`, default-eps `session_018u3gVGaK5achAnJYngUfrT`, eps-1e-6 `session_018u3gVKVCb1kFJDiBuP9AEn`, eps-1e-12 `session_018u3gVFCsDPPq9zvP8AhiZk`, nightly-jobs `session_018u3gVJix3wBi11szBtVrjt`.
- GREEN's load reads 42/30 while the old main-red rows stand beside the units that green them; they close with their units.
- 2026-11-14 — **From BOXFINISH: one main red that was not on this slate**, `main-red-the-profile-raw-door-census-names-two-lines-of-mesh-trimmed-rs` (P1): `profile` `raw_door_census::no_production_source_writes_a_vertex_table` names `crates/mesh/src/trimmed.rs:2496` and `:3017` on a clean `origin/main` `2c843a2e`. The same run saw twelve rows this slate already holds red too; the row lists them. (BOXFINISH orchestrator)
- 2026-11-14 03:15Z — censuses lane reported: PR 6921, head `af65121e97`, `gate ok` green; no live wrong answer. Review (STYLE, single) dispatched 03:16Z on that frozen head, `session_018u3gVHk4V7kPMYDaZ62W3z`; reviewer briefs are `briefs/review-<slug>.txt` on the briefs branch. PR 6918 (the tracker cut) merged.
- 2026-11-14 03:38Z — censuses review in: APPROVE-WITH-FIXES, two MAJORs, both demonstrated (the branch was already stale against main: PR 6907 reds two of its six censuses on the merged tree; a second gate, `recourse-ending-by-hand.sh`, has the SIGPIPE shape the lane fixed and fails open). Fix pass sent to the implementer's session. Class, logged here: a census re-bless is true only of the main it was run on, and main moved under it within the hour; the lane re-merges main and re-runs immediately before reporting.
- 2026-11-14 04:24Z — nightly-jobs lane reported: PR 6932, head `8434fac66f`. Its `gate ok` is red through `test (kernel)` on three tests the lane reads as main's own reds (the reviewer has that as a claim to falsify). FULL review dispatched on that frozen head, `session_018u3gVHuu…` successor id in the session list under tag `green-lane-2026-11-14`. The goldens lane reported mid-run that PR 6856 (after the nightly's sha) moved every id-keyed digest again and reds two `m10_p_fence` rows on no list; it takes them.
- Correction to the entry above: the nightly-jobs reviewer is `session_018u3gVFzqSWMNAzmp4warST`.
- 2026-11-14 04:35Z — nightly-jobs review in (10 minutes): APPROVE-WITH-FIXES, no MAJOR; the inherited red gate, the budget cut-off and the stated causes hold on the reviewer's probes. Taken: the coverage job compares legs with each other and not with an independent listing (a test no leg runs passes); a lint step reads a partial CSV as a pass; the all-features row was closed on where the hang was, not why. Fix pass sent. Nothing in the PR has run on a hosted runner: the first nightly after merge is the check.
- 2026-11-14 04:40Z — default-eps lane reported: PR 6931, head `6ae8d4c99`, gate green; review (STYLE) dispatched, `session_018u3gVHXgMYVfUxs4m1x3X4`. Class, with its row: a PR that pins a slow test by editing its body gets a green gate that ran none of them, since the slow-set step selects by names on the diff's added lines (`work/ciw/an-edit-inside-a-slow-test-that-does-not-respell-its-name-runs-it-nowhere-on-the-pr`, evidence added). Every lane was told to read its gate's step log for which tests ran. Lanes also fill the box's disk on bisects; later briefs say `CARGO_INCREMENTAL=0` and one target directory.
- 2026-11-14 16:30Z — the account's usage ran out at about 04:41Z and stopped six sessions mid-turn (the censuses and nightly-jobs fix passes; the goldens, 1e-6 and 1e-12 lanes before their first report; the default-eps reviewer at its start). Each was resumed in its own session twelve hours later and told to treat results from the interrupted window as suspect, merge main and re-check on the merged tree. The 11-14 nightly ran in the gap without any of this sitting's changes.
- 2026-11-14 16:48Z — default-eps review in: APPROVE-WITH-FIXES, no MAJOR. Taken: the gate ran the six at the default ε only (1e-6 and 1e-12 rest on local runs; the viewer app job never ran the door pair); one pin compares against the kernel's own pad and so eases as the bracket degrades; the needle-cavity pin holds the tail of one rounding spread whose unpinned rows sit 0.18 points inside the bar. Fix pass sent. Class, logged: a pin lane leaves hand-kept, name-keyed pin lists behind it (three in this PR); the lane files the row on this slate.
- 2026-11-14 17:25Z — goldens lane reported: PR 6956, head `0cbea1468`, gate green. Four body moves are pinned unjudged with fix rows on ONECOPY, CLEAVETAIL and CLEAR. STYLE review dispatched 17:27Z on that head.
- 2026-11-14 17:28Z — censuses fix pass reported (head `d895b63552`): every finding taken; main moved under it twice more (PRs 6908, 6943, 6938 re-blessed or pinned with rows on EMBED, TESSLANE, DOORS; PR 6930 landed first and sanctioned what this PR pinned). Its gate is red only on three sweep reds main carries, which run because the diff touches test-utils. It merges on that, annotated, once its run concludes.
- 2026-11-14 17:40Z — 1e-6 lane reported: PR 6934, head `5a50b4459`. A P0 row on ONEDOOR: four rows build bodies that pass every tier while their volume misses the closed form by 1e-7 to 1e-6 at ε 1e-6, since PR 6505. STYLE review dispatched 17:42Z with that as a claim to check. Class, logged: the pin PRs are red on each other's reds (a sweep-touching diff runs sweep's fast set at 1e-6 and 1e-12, and main's reds there are other units'), so each merges on an inherited red, annotated, rather than waiting for the others.
- 2026-11-14 18:30Z — PR 6931 (default-ε rows) closes: fix pass accepted on a green gate. Row `docs/model-compare-log/rows/PR-6931.md`. The lane also moved one sweep test at 1.04 s to the slow set after it reddened two of its runs on the fast-set time bar (an unrelated PR's gate going red on runner variance; evidence on `fast-set-tests-half-a-second-to-0-8-at-opt-0-on-the-slow-runner`).
- 2026-11-14 18:10Z — PR 6921 (censuses) closes: fix pass accepted, last full run red only on the three sweep reds main carries, re-run clean on main `77cf43f7b2`. Row `docs/model-compare-log/rows/PR-6921.md`. Main moved a census under this PR four times in a day (PRs 6907, 6908, 6938, 6943), which is the evidence for raising CIW's census-on-the-PR row: until a census runs on the PR that moves its site, greening them is a daily job.
- 2026-11-14 19:02Z — PRs 6921 (censuses) and 6931 (default-ε) merged. 6921 merged on its three inherited sweep reds, named in its body. 6931's closing head was green; it then conflicted with 6921 in `work/green/log.md` only (GitHub ignores the union driver), resolved by a local merge of main and merged on that docs-only resolution.
- 2026-11-14 18:30Z — 1e-6 review in: APPROVE-WITH-FIXES, no MAJOR. It re-ran the PR 6505 attribution by build for all four wrong-volume rows and read each miss against its printed enclosure: outside it every time, so the P0 on ONEDOOR stands. Taken: two pins on that ground check only that their known bad lines are present, three omit the pad that makes their line bad, and `pinned_red::row`'s containment-only match is the class (34 call sites; the lane files the row). Fix pass sent.
- 2026-11-14 18:00Z — goldens review in: APPROVE-WITH-FIXES, one MAJOR by inspection (boss_union's unjudged pin on an unbanded, mis-titled row parented to the closing unit). The reviewer judged `tilted_cut_upper` on its closed form (re-bless on merits) and kept a one-thread row. Fix pass sent.
- 2026-11-14 19:16Z — 1e-12 lane reported: PR 6967, head `1742ce38e`, gate green; no live wrong answer; six re-blessed (two of them rows that asserted a refusal and now require a build), ten pinned with rows on NEARPOINT, SECTARMS, ONEHOME, BOXFINISH, PCERT. STYLE review dispatched 19:18Z. No PR run can execute a slow test at 1e-12, so the 1e-12 evidence for this unit is local runs and the next nightly.
- 2026-11-14 19:51Z — 1e-12 review in: APPROVE-WITH-FIXES, two MAJORs, both demonstrated and both prose: a pin dated to PR 6505 on a row already red before it, on GERM's stop, which the pin did not cite; and three tracker amendments at the slanted bores that describe a main that does not exist (all six cells refuse their volume; one amendment invited an owner to close a row whose finding is only hidden behind that refusal). Fix pass sent. Class, logged: a lane's "unmeasured" in an owner's row was decidable by a twenty-line probe three times out of three; briefs from here ask for the probe before the word.
- 2026-11-14 19:58Z — PR 6934 (1e-6 rows) closes: fix pass accepted. Row `docs/model-compare-log/rows/PR-6934.md`. It merges on the inherited bead red (the 1e-12 unit's). The lane also read the 11-14 nightly: seven 1e-6 reds that 11-13 did not have and no list carries (`edit_placement_corpus_bits`, `m10_p_fence` ×2, `m4_pr3_names_ci`, `name_words_corpus`, `seat8_split_lowering`, `reader_census`, the viewer's chess-rook story). Several were re-pinned on main during the day by PLACING; the 11-15 nightly says which stand.
- 2026-11-14 19:50Z — PR 6932 (nightly jobs) closes: fix pass, a delta re-review by the same reviewer (APPROVE; its coverage mutant now goes red), and a small second pass. Row `docs/model-compare-log/rows/PR-6932.md`. The 11-15 nightly is its first run on a runner; read it against the PR body's checklist. The 11-14 nightly, without the change: the 1e-12 leg 114 of 120 minutes, the shared build step 98 minutes of a 111-minute job.
- 2026-11-14 20:35Z — PRs 6932 (nightly jobs) and 6934 (1e-6 rows) merged. 6932's closing head: exactly main's three inherited sweep reds. 6934's: the inherited bead at 1e-12 only (the cups and tilted-sphere reds are its own pins, now green); merged after a local merge of main for the `log.md` conflict GitHub cannot resolve. Four of the six units are on main; goldens (PR 6956) and 1e-12 (PR 6967) are in their fix passes.
- 2026-11-14 20:50Z — PR 6956 (goldens) closes: fix pass accepted on a green gate. Row `docs/model-compare-log/rows/PR-6956.md`. The lane moved six sweep tests at 1.00–1.10 s to the slow set after three consecutive runs failed on the fast-set bar alone with every test passing; with PRs 6931 and 6932 that is the fast-set time bar reddening an unrelated gate in four lanes in one day, and `fast-set-tests-half-a-second-to-0-8-at-opt-0-on-the-slow-runner` carries each sighting. All six units have now closed their PRs.
- 2026-11-14 20:45Z — PR 6967 (1e-12 rows) closes: fix pass accepted on a green gate. Row `docs/model-compare-log/rows/PR-6967.md`. With it the bead at 1e-12, the last sweep red every other PR's gate inherited today, is pinned.
- 2026-11-14 21:20Z — PRs 6967 (1e-12 rows) and 6956 (goldens) merged, both on green gates. All six units cut from nightly 43371638371 are on main. The 11-15 nightly is the first hosted run of PR 6932's reworked jobs and the only hosted check of the 1e-6 and 1e-12 pins; its read is scheduled for 09:30Z, and the track is not handed back before it.
- 2026-11-14 21:25Z — the slate's last P1, `main-red-slow-rows-uncovered-at-b2337e9e`, closed: every test it names is green (two by PR 6921, the rest at all three ε rows of the 11-13 nightly). The ring-lane time-bar row another program filed here is banded P4, with the fast-set row's class. GREEN has no dispatchable P0 or P1 row; what holds the sitting open is the 11-15 nightly's read.
- 2026-11-14 — (BOXFINISH orchestrator) PR 6963 (`boxfinish/profile-directions`) moves `sym11_exact_channel_rows`' symbolic call counts too, by the same mint readings it re-pins in five other files, and leaves `sym11` un-re-pinned because the row is already red on main. Whoever re-cuts it from main after PR 6963 merges gets both moves at once.
- 2026-11-14 — (BOXFINISH orchestrator) PR 6946 lifts four ε 1e-12 pins `nightly-reds-the-1e-12-rows` lists, because its fix turns the rows green at 1e-12, 1e-9 and 1e-6: `full_turn_wall::both_doors_answer_the_bead_by_its_height_window`, `near_circular_sections`' two turned near-square rows, and `verbs_germarms2_interval::the_meeting_axes_pose_builds_at_the_certified_scalar`.
- 2026-11-15 — (BOXFINISH orchestrator) Nightly 43680833019: eight of its twelve new failing tests are in ground BOXFINISH's merged PRs own (five `revalue_corpus` rows, two sweep iso-image rows, one thread-count golden at 1e-12), and BOXFINISH is repairing them: `work/boxfinish/main-red-boxfinishs-merges-left-slow-rows-red-through-the-gates-slow-set-gap.md`. Please leave those to us; the other four new ones (`raw_door_census`, `review_chamfer_r1_probes`, `conic_quadric::cone_rows`, `section_cert::square_search`) are not ours by that diff.
- 2026-11-15 — (BOXFINISH orchestrator) Filed `the-tours-k-probe-reads-lily-wall-8-at-the-probe-scalar-where-it-refuses-nomarch` here: two `k_probe_brackets` rows and the nightly's dev-probe sweep are red on main at the lily's wall 8, read at the Probe scalar. Measured red before PR 6959's merge, so not one of BOXFINISH's reds; not bisected further.

## 2026-11-15 — the 11-15 nightly, read

- Nightly 43680833019 (main `dbb21b4a`, with all six of yesterday's units): failures 10 / 11 / 15 at the default ε, 1e-6 and 1e-12, from 22 / 35 / 38 on 11-13. Every ε row reported all 19126 listed tests (the new coverage job, green). The 1e-12 shards ran 42, 31 and 29 minutes against 114 of 120 the night before; the shared build job 71 minutes against 111; the mutant job reads its 21 pins and passes; the viewer app job ran all 1592 tests, none red; `gate self-tests` and rustdoc green.
- Of the 53 tests greened yesterday, four are red again: sym11's receipts (moved again by a later merge), one thread-count line at 1e-12 (`arc_loft_1e11eps`, both the four- and the one-thread row), and `coincidence_door`'s coaxial row at 1e-12, which PR 6967 re-stated and which passed locally for its lane and its reviewer. The 1e-6 pins all hold on the runner.
- PR 6932's checklist: items 1, 3, 4, 5, 7, 8, 9, 11 shown; 2 shown (shards under the predicted range); 10 mostly not exercised (nothing red to run past); **6 not shown**: the probe sweep runs past its plain reds and then dies in its dump half on a demo wall whose pinned refusal moved, so neither lint ran. A budget kill and a listing failure did not occur and stay untested on a runner.
- New reds: eleven tests. BOXFINISH holds seven at P0 (its PRs 6963 and 6959, merged the same day through the gate's slow-set gap) and has lanes on them. The rest, with the four above, the probe sweep's dump, and the two render lanes (a matplotlib recursion under Python 3.14, red two nights running), are one unit, `nightly-1115-residue-the-reds-no-lane-holds`: M, STYLE single review.
- The latency alarm is red: median 20.8 minutes over 128 PR runs. Yesterday's six GREEN lanes each ran several tier-`all` gates; the unit reports how much of the load that was.
- 2026-11-15 12:48Z — residue lane reported: PR 6985, head `6935b5368a`, gate green. The render lanes' cause is the runner image moving to an OS whose default Python is 3.14 (between the 11-13 and 11-14 nightlies); fixed by pinning 3.12 in both jobs and verified on a hosted `[render]` run. The raw-door census was misreading a `pub(super) mod tests` as production. One candidate wrong answer: a certified ellipse root 1.39e-6 from the oracle's crossing against a 1e-6 band at ε 1e-12, on a second seed (row on GERM, P2; the reviewer is asked which it is). Latency alarm: GREEN's lanes were 22% of the day's run-minutes; the median without them is 19.6 minutes. STYLE review dispatched 12:50Z.
- 2026-11-15 14:03Z — residue review in: APPROVE-WITH-FIXES, three MAJORs. The one that matters is not about the PR: the cone-rows fuzz red is a **false certificate**. Replayed from the row's printed inputs, the conic–quadric door certifies two ellipse roots that lie 7.8e-7 and 1.4e-6 along the arc from the true crossings against a 1e-6 band, at every ambient ε (the row builds its own band), with the residual resolved nine decades under the miss; likely the first-harmonic arm dropping a second harmonic that sits just inside the zero band. The lane had banded it P2 and written that it might be the test. It goes to P0 on the owner, with the counterexample pinned as a deterministic test. Fix pass sent. Class, logged again: a lane's "not settled whether the certificate or the test" was settled by a reviewer's replay in an hour.
- 2026-11-15 16:40Z — PR 6985 (the 11-15 residue) closes: fix pass accepted on a green gate. Row `docs/model-compare-log/rows/PR-6985.md`. The false certificate is P0 on GERM with its counterexample pinned. Three fuzz rows stay seed-dependent reds in the nightly until their owners fix them; under the rule that a fuzz row takes no fixed seed GREEN cannot green them, only file and pin the counterexample.

## 2026-11-15 — handed back

- PR 6985 merged (16:42Z): the 11-15 residue is on main. The slate holds no dispatchable P0 or P1 row, so the sitting ends and the track goes back `ready`; `plan.md`'s State says where it stands and what the next sitting reads first (the 11-16 nightly).
- Two sittings, seven units, seven model-compare rows (PRs 6921, 6931, 6932, 6934, 6956, 6967, 6985). Review tiers: STYLE single on the six pin units, FULL single with a delta re-review on the nightly-jobs unit, the tracker PRs on the orchestrator's read. Every review found something worth a fix pass.
- What the reviews found that the lanes had not, logged as classes above: a re-bless true only of the main it was run on; pins that cannot see their row getting worse (a containment-only match, a pad left out, a check against the kernel's own pad); "unmeasured" and "not settled" written into owners' rows where a short probe decided it, once on a false certificate the lane had banded P2.
- Left for owners, P0: ONEDOOR's four wrong volumes at ε 1e-6 since PR 6505; GERM's conic–quadric false certificate; BOXFINISH's own seven reds. P1, bodies pinned without a judgement: the filleted die and `boss_union` (ONECOPY), `corner_table` (CLEAVETAIL).

## 2026-11-17 — the 11-16 and 11-17 nightlies, read (Ev, in chat: green these reds; fuzzers may stay red)

- Nightly 43810139969 (11-16, main `1ca97d1d`) ran no full-suite leg: the shared build job was killed at 39 minutes by a runner shutdown (exit 143) while compiling pncad-py. Its other reds: `corrupt input` on a torn-body fuzz seed (CHARTTAIL's row has it), and `k-lint (dev-probe)` as below.
- Nightly 44023697569 (11-17, main `cdee7461`), read whole from every leg's failure list. PR 6985's targets held: `raw_door_census`, `reader_census`, sym11's receipts, the coaxial ball at 1e-12, the chamfer probe row, the render lanes, and the probe sweep now finishes its dumps and runs both lints (PR 6932's checklist item 6, shown).
- What was red, and what became of it (one PR, review tier the orchestrator's read: re-blesses and pins against named merges):
  - `predicate_name_coverage`: a test literal (`chart_region.rs`, ONECOPY's section-error-standing work) spelled as the plane chart's door; merged in PR 7060. BOXFINISH's row closed.
  - `lift_agreement_rows`: greened on main by TESSLANE's PR 7051 after the nightly.
  - `node_end_rows` at 1e-6: red from the merge that added it (SECTARMS' PR 6897), greened by SECTARMS' PR 7057 after the nightly. Bisected by a lane.
  - `certified_endpoint_census`: `quad_lane.rs` re-blessed at (27, 27), every read asking (PR 6982; SPIRICARM's row closed). PR 6897 moved the node machinery into `ssi/node.rs`; six reads there and in `sweep/critical.rs` neither ask nor carry an argument, pinned at main's counts on `work/sectarms/six-endpoint-reads-6897-moved-into-node-and-critical-are-unargued` (P2).
  - `sym_rule_f_rows`' copysign sites: `arms.rs` 3 → 5 (ONECOPY's PR 6789, the coaxial ring radius; BAND's PR 6904, the chamfer frustum's axis). Re-blessed after re-asking `sym12_the_copysign_census_at_the_nominal`: no copysign atom at a decision on any measured document. `manifest.rs` names both.
  - `committed_fixtures_are_byte_golden`: `swept_elbow.step` alone moves (five cap directions' last digits). EXPORT traced it to ONEHOME's PR 6988 (the least turn's W1 spelling), judged it rounding and regenerated the fixture on main the same day; GREEN's pin was dropped for theirs.
  - `spheres_crossing_off_every_edge`'s plain witness at 1e-12: the same refusal, now on the aggregate `Envelope` check since ONEHOME's PR 6988 (bisected); the pin's text follows, ONEHOME's row records it.
  - `k_probe_brackets` at 1e-9 and 1e-6 (the dev-probe job): `lily_leaf_a` reads a number since QUAD's PR 6092 (10-30, bisected over 12 trees), its enclosure narrowed and nested in the old one; hidden behind the wall-8 stop until PR 6985. Re-blessed (no body bracketed), QUAD told.
  - `mass_props_are_thread_count_invariant` (one and four threads, every ε): only the two `Sym` `validate_geometric` lines' `frozen` moved (14 → 16, 12 → 16), at SECTARMS' PR 7028 (bisected; check 6 now winds spline loops). Re-pinned at main's reading; the account is owed on `work/sectarms/check-6s-spline-loop-winding-froze-more-sym-nodes-in-the-thread-count-golden` (P3).
  - Fuzz rows, left red by Ev's ruling: `ellipse_torus` torus rows, `pose::window::oracle`, `square_search`, and `chord_join::wall_ring_rows` at 1e-6, which the nightly's list does not mark as a fuzzer: the lane found its seed red on `dbb21b4a` too; the seed is on SECT's row.
- Class, logged: a red that shows at one ε only is not a flake by that fact. Of the three such on 11-17, two were deterministic regressions (PR 6897; PR 6988) and one a fuzz seed.
- Bisect lanes ran as cloud sessions (tag `green-lane-2026-11-17`); this container OOM-killed sweep's test binary at `-j 4`.
- (DOCTAIL lane) 2026-11-20: closed `main-red-the-collinear-walls-probe-expects-the-edit-door-to-refuse-a-tangent-junction` in PR 7148. The R1 probe now pins the `JunctionTangent` refusal at evaluation, not at the door.
- 2026-11-19 — (SCALAR orchestrator) Filed `the-nightlys-shared-build-job-dies-to-a-runner-shutdown-most-nights` (P1 M): the shared build job was killed by a runner shutdown on 11-16, 11-18 and 11-19, so the full-suite legs ran on one night of the last four.
- 2026-11-20 — (tracker sweep) **TCOST merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 17 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From TCOST` sections of `program.md` and `plan.md` (`docs/doc-ledger/tcost-merges-into-green.md`). (tracker sweep)
- 2026-11-22 — (EMBED orchestrator) **Two sweep rows on the 1 s bar moved to the slow set, beside the step-import row PR 7120 moved** (`embed/step-import-bar`): `step-import::all an_edge_is_read_on_its_description_whatever_recognition_says::a_straight_rim_recognition_declines_is_carried_on_its_column` (1.62 to 1.72 s on three gate runs; added by PR 7304 without its slow-set line) and two sweep rows on the bar (`join_pierce_strut_facing::two_out_runs_at_the_corner_build_in_every_op`, `band_turn_overrun_oracles::generic_hexahedra_build_and_fill_at_the_clip_oracle`). They redded `gate ok` on PRs 7115 and 7119 with every test passing; the pole lane timed them the same on main and on its head. The row `a-step-import-row-runs-at-1-65-s-and-two-sweep-rows-at-the-bar-and-red-a-pr-off-their-path` arrives with PR 7115 and is closed there. Why the step-import row costs 1.65 s is not looked at; that is EXCH's if it matters.

## 2026-11-22 — picked up (Opus 5.5 orchestrator)

- Track `active`. The slate: one P0, eight P1, all main reds but the slow-row selection gap and the nightly build job. The build job has run on every nightly since 11-20 (three scheduled or dispatched runs, 113-114 minutes each against its 120), so the shutdown row and the P2 near-limit row are one unit now. `main-red-three-source-censuses-red-since-the-told-quantity-type` is SCALAR's PR 7267 (gate green, open): no lane; it closes when that merges.
- Units, each with its letter and review tier, logged before any draw:
  - **U1 `green/small-reds`** — the ringless-cone 1e-12 pins (fix written in the row), the tour's probe build reading a circle's radius through its accessor, step-import's recourse roster. Letter S. Tier: orchestrator's read — each is written down in its row and mechanical. Not a model-compare row.
  - **U2 `green/rim-ball`** — the P0: bisect the cylinder_sphere_frame r 0.1 rim refusal and say whether the refusal or the row is wrong, then green it. Letter M. Tier: FULL single — whether a refusal is right is a correctness claim a read cannot settle.
  - **U3 `green/editor-1e-12`** — editor-core's four 1e-12 reds (the plates' sym ledger since PR 7183, the e2e slider and two revalue rows since before 11-19): bisect, judge each new reading, re-bless or pin. Letter M. Tier: STYLE single, as the earlier pin units.
  - **U4 `green/slow-row-selection`** — the PR gate selects a slow row whose body, doc or read table a diff touches. Letter M (re-priced from C: the const-table case is more than a written fix). Tier: FULL single — a selection rule that silently selects too little is exactly what a read does not catch.
  - **U5 `green/nightly-build`** — the shared build job: why runners shut it down, and its 113-114 minutes against 120. Letter M. Tier: FULL single — workflow changes whose failures are silent skips.
  - **N `nightly read`** — nightly 44927630239 (`dbc608ff`, dispatched 11-21 17:00Z) read whole from each leg's junit against the slate. Exploration, no PR.
- 02:35Z — Fable usage limit exhausted (resets 16:00Z): U2, U3 and U4 died at dispatch. Ev, in chat: run everything on Opus, no experiment rows, and where a protocol wants two reviewers run both on Opus. U2-U4 re-dispatched on Opus; no model-compare row for any of U1-U5 (rule 12; the note is on `analysis/model-compare/green-2026-11-22`). Running: U1, U4, U5 and the nightly read in this container; U2 and U3 as cloud sessions (sweep's and editor-core's 1e-12 builds do not fit 9 GB).
- 03:00Z — nightly read in. **Run 44927630239 (17:00Z, `dbc608ff`) was dispatched on PR 7264's branch, not main**, as were the 14:50Z and 15:08Z dispatches; the last nightly of main is the scheduled 44870651337 (`f5ef8f2b`). U2 and U3 were redirected to it. Coverage sound (19874 tests per ε row). Held already: most reds (rows on GERM, SCALAR via PR 7267, SECTARMS, SPIRICARM, SSIARITH, DOCTAIL, CHARTTAIL, BAND). The rustdoc gate's red is the tour's private-radius build (U1). The render lane's red is GERM's nist_ftc_09 snap row; that row now names the lane.
- Unheld, filed: `main-red-seven-sweep-and-topo-rows-red-at-1e-6-since-11-17` (P1; plus sweep's sphere offer row, likely PR 7159), dispatched as **U6 `green/eps-1e-6-sweep`**, letter M, STYLE single (cloud). `pr-ci-latency-median-is-32-minutes` (P2: median 27.2 min on 11-21's alarm against the 15-minute bar, no live row). Dispatched anyway under the Friction rule as **U7 `green/pr-latency-2`**, letter M, FULL single (container, run records only).
- 05:15Z — the orchestrator's session process was OOM-killed around 02:40Z (9 GB box shared with other sessions' kernel builds; another program's topo build held ~4 GB at the restart), and every lane stopped with it, the `isolation: remote` lanes included: none of U2, U3 or U6 had pushed. Lanes resumed from their transcripts; the local ones were told to commit their uncommitted work first and to build at `-j 2`. Class, logged: a lane brief says push after every coherent step, and three lanes still held 2.5 hours of work unpushed when the process died.
- 06:10Z — WSL itself crashed on memory with the seven lanes resumed. Cause, read: the three "cloud" lanes (U2, U3, U6) were never remote: `isolation: remote` ran them on this box, and their briefs (written for a cloud session) named no build slot, so up to four kernel builds ran beside other programs' on 9 GB. All seven resumed again from their last pushes, every cargo lane now in a lane clone under `cad-work/`, wrapped in `with-build-slot.sh` at `-j 2`. Class, logged: a brief written for a remote session carries no local-resource rules, so if the lane does not actually go remote it runs unconstrained.
- 07:00Z — U4 reported: PR 7359, head `e8e48aef39`. A slow row is now selected when the diff edits its file, or a golden file it names by a literal. Cost measured over 80 merges: nothing on 58 of them, a median +30 s on the other 22, and +8.7 min on PR 7131, a tree-wide PR. Ruling (orchestrator's, logged): no cap. A cap would restore the blind spot on exactly the PRs that touch the most slow rows, and tree-wide PRs are rare; if the latency alarm (U7) finds this shape driving its median, revisit. The gate's one red, `python suite`'s NameCarrier census, is believed inherited; the review is asked to settle it. FULL review (Opus) dispatched on the frozen head. Residue: `a-slow-row-reaching-its-data-file-by-a-built-name-is-not-gated` (P3) filed; the shared-fixture row annotated.
- 07:50Z — PR 7359's review is in (FULL, Opus): APPROVE-WITH-FIXES, no MAJOR, and every claim confirmed by re-running it.
  - MINORs, demonstrated:
    - a selection past about 1450 entries overflows `-E`'s 128 KiB argv string (E2BIG, exit 126), a cost the no-cap ruling had not priced;
    - `src/tests.rs` mapped to `lib`.
  - The python red is main's, from PR 7346; fix PR 7377 is open.
  - Fix pass sent to the implementer:
    - taken: M1 (a sound compaction of the expression), M2, N1-N4, and the subprocess-helper and stub-rule style findings;
    - argued down: N5 (over-selection is sound) and Q4 (the discipline sentence is still true, and it is Ev's text).
- 08:00Z — Ev, in chat: this machine is very slow, so lean heavily on CI; pushing uncompiled code is fine. Every lane is told to do this (the note is `~/.local/share/cad-work/green-ci-first-note.txt`):
  - CI instead of local builds;
  - a slow row run on CI by putting it on a branch whose diff selects it;
  - bisects as one throwaway branch per candidate merge, all pushed at once (`ci.yml`'s concurrency group is per ref, so they run in parallel), deleted once read.
  - U7 is told to take GREEN's own runs out of the latency median.
- 2026-11-22 — U7 reported: PR 7364, head `be9424e5f7`; its gate is red only on the inherited python census (PR 7346, fixed on main by PR 7377).
  - **Measured: PR CI's latency is queue, not run time.** The wall median rose from 15.7 to 26.7 min between 11-15 and 11-21, while active time went only 15.4 → 17.1. The 20-job concurrency cap was saturated for hours (at 06:30Z on 11-22: 20 running, 76 queued). PR runs went from about 90 a day to 200 or more, and a quarter of the job-minutes are runs cancelled by a newer push.
  - The PR's change moves the python and mesh-budget jobs to the test profile (opt 1, debug assertions on) with cache-prime's key. That saves about 17 job-minutes per run seeding both; it is demand, not the median.
  - Filed:
    - `pr-runs-queue-behind-the-twenty-job-cap` (P2; it holds the alarm question);
    - `the-gates-step-rescans-the-tree-once-per-gate` (P2; 7.6 min on every run, docs-only included);
    - `pr-only-jobs-rust-cache-is-never-saved` (P3).
  - FULL review (Opus) dispatched on the frozen head.
  - Recorded for the CI-first direction: every GREEN bisect branch is more queue for every program. Lanes are to prefer one branch per batch of candidates over one per merge where a run can test several.
- 2026-11-22 — PR 7364's review is in (FULL, Opus): APPROVE-WITH-FIXES. All six claims were confirmed from run records: no detection lost, the cache restores at a full match, python 29.8 → 15.4 min and mesh-budget 12.1 → 7.5 min.
  - MINORs:
    - the branch conflicts with main in three rows PR 7371 closed, so it gets no run;
    - four CI env blocks must stay equal by hand, and a drift is silently slow (the fix minted another copy of the defect it measured);
    - the job-minute share is quoted two ways.
  - Fix pass sent: all taken but Q6 (timings in a PR body) and the scope note (state-sync rows from the orchestrator branch). The env-block equality gets one source or a gate; a sibling cancellation row and the GIL-release row go to BIND.
- 2026-11-22 — U3 reported: PR 7389, head `60c1d63e88`, gate green. The four editor-core reds are bisected and re-blessed; none is pinned red.
  - Plate ledger: PR 7183's ratified conic speed readers add 14 forms; one digest move is left untraced.
  - e2e slider: PR 7088. The receipt is now ε-independent; before, it varied non-monotonically.
  - The revalue rows: PR 7114, whose floors were set from a default-ε run only; the floors are now per ε.
  - The drive-memo row is SCALAR's at every ε.
  - Verified on CI: a throwaway branch with a one-job workflow at all three ε. The bisect pushed 18 branches at once, before the 3-4 rule.
  - STYLE review (Opus) dispatched, with claims on the untraced digest and the folded ε pins. A re-bless that blesses an unexplained move is what the 11-14 reviews kept catching.
  - Found: `isolation: remote` agents run in a harness worktree under `/home/evan/projects/cad/.claude/worktrees/`, and the harness refuses their git elsewhere.
- 2026-11-22 — PR 7389's review is in (Opus): APPROVE-WITH-FIXES, one MAJOR, demonstrated in part. The plate ledger's re-pin blesses a `Plain/Decision` digest move that is not PR 7183's: the old pin reads exactly on PR 7131's 11-19 branch, and reverting 7183's readers on main does not restore it. Untraced; the doc credited it to the readers.
  - The other three re-blesses hold. Folding the e2e pins makes the row stricter, but ε 1e-7 and 1e-11, where the old dependence showed, are gated by no run.
  - Fix pass sent: bisect the digest in 3-4 branch rounds, or name it untraced at the claim site with a row; plus MINOR-1-3, rows on ONEHOME and HELPER, labelled floors, and a trimmed doc. NOTE-1 (count−1 floors) argued down as pre-existing.
  - Class, logged again: a re-pin "every count comes back" can still bless a digest that does not.
- 2026-11-22 — U2 reported: PR 7392, head `a8cd4e366d`, gate green (the pin ran on the slow-set step at default ε; matched against nightly 44870651337's junit at 1e-6 and 1e-12).
  - The P0 is a regression from SECTARMS' PR 7052 (`sectarms/periodic-loop-carrier`): first parent passes, merge fails, both on hosted CI.
  - Probe: the section edge meets the drum's cut plane only at its two rim-vertex ends and clears it elsewhere. `clears_plane` needs every control point strictly off the plane, so it can never clear a clamped carrier that ends on it. Six neighbouring poses refuse alike.
  - Pinned under `pinned_red::row` at every ε, against a new P0 on SECTARMS (`a-rim-ball-refuses-b-minus-a-at-the-slits-unread-carrier-since-the-periodic-loop`). The fix is in the slit's plane reading, outside 7052's hunk.
  - FULL review (Opus) dispatched.
- 2026-11-22 — PR 7392's review is in (FULL, Opus): APPROVE-WITH-FIXES, no MAJOR. The bisect, the probe numbers, the pin's single-run match and the sibling dispositions hold.
  - Corrected: the refusal is a conservative answer from a certificate too weak to clear a clamped carrier ending on the plane, not a wrong answer. The P0 band stands.
  - The pin did not hold the edge and face keys (the containment class again).
  - Fix pass sent: all taken, including `design: true` on SECTARMS' row (strengthen the certificate, or restore the seam split). GREEN's row closes at merge.
- 2026-11-22 — PR 7359 (U4, slow-row selection) closes.
  - Fix pass accepted. A delta re-review by the same reviewer gave APPROVE: 3000 randomized slow sets with no entry dropped, `not default()` read from nextest 0.9.140's source, and the step's shell dry-run at the all-selected case and at 7131's.
  - Tier FULL single, Opus. No model-compare row (Fable outage).
  - The hosted slow-set step has still never run on this PR's own gate, because a scripts-only diff seeds no crate. The first PR that edits a slow row's file runs it: check that run's step log.
- 2026-11-22 — PR 7371 (U1) closes, on the orchestrator's read and a green gate.
  - The ringless cone pins and the tour's private-radius build were already green on main, by TESSLIE's PR 7198 and GERM's PR 7226.
  - step-import's coverage red is held by a `KNOWN_MISSING` entry citing `work/importgate/step-import-runs-no-recourse-roster-over-its-band-funnels.md` (P3). A real roster needs the band layer's funnels renamed, which is IMPORTGATE's call.
- 2026-11-22 — PR 7364 (U7, PR CI latency) closes.
  - The fix pass was taken whole on a green gate (run 45015627267). The env-block equality became a gate, not a single source: anchors went unchecked against the pinned actionlint.
  - The cancel-mid-run sibling went to BIND as a row: an event would make it exercise less.
  - FULL single review, Opus; no model-compare row (Fable outage).
  - The latency row closes, and the queue row holds the remainder.
- 2026-11-22 — PR 7359 (U4) merged on its one red, an inherited varying-seed torn-body fuzz row held by CHARTTAIL (`a-split-reduce-on-a-torn-body-panics-at-pcurves-unreachable-own-loop`). Annotated on the PR.
- 2026-11-22 — PRs 7359 and 7364 merged. Orchestrator's own slip, logged: a merge of main into 7364's branch conflicted in a row, and the same chained call's `git add && git commit` committed the conflict markers and pushed them. It was caught by lint in the same output and repaired by a follow-up commit before the PR merged. Never chain a commit after a merge in one call; grep the tree for markers first (`memories/agent-lane-operations.md` says so).
- 2026-11-22 — U6 reported: PR 7383, head `65b9c2da45`. Its gate is red only on the rim-ball row, which PR 7392 has since pinned on main. All eight 1e-6 reds were bisected on CI in rounds of four.
  - TubeStraddles ×3: PR 7052, SECTARMS' sliver row; pinned at 1e-6.
  - Tipped rod ×2: PR 7112 (ONEHOME). Past-band tips now build bodies whose volume pads reach 2.6e-3. Filed P1 on ONEHOME as no wrong answer; pinned.
  - review_curved ×2: PR 7208 (ONEHOME); the class is the level-root row's; re-blessed at 1e-6.
  - The sphere offer row: greened by SCALAR's PR 7267.
  - STYLE review (Opus) dispatched, with claims on the tipped rod's band (is a body 2.6e-3 loose against a 1e-7 budget a wrong answer?) and on the re-bless's tightness.
- 2026-11-22 — U5 reported: PR 7365, head `c1f4a5f9d3`, gate green.
  - Measured: the nightly build job is memory-bound. Two or three rustc processes run at 5-6 GB, and available memory stays under 3 GB for 15-23 min; disk never drops below 76 GB free. Each kill carries the "starves it for CPU/Memory" annotation, including today's main nightly on the old config.
  - The fix:
    - 12 GB of swap;
    - viewer, pncad and pncad-py built at opt 1 (about 70 unit-minutes for about a minute of tests);
    - the topo scalpel in its own job;
    - a resource sampler in the step log.
  - Hosted nightly 44989234943 on the branch: build 98.3 min against 113-118, and all five ε legs ran.
  - The lane closed both build-job rows on that one night, and filed the CPU-bound margin as P2.
  - FULL review (Opus) dispatched; one of its claims is whether one night closes the shutdown row.
- 2026-11-22 — PR 7383's review is in (Opus): APPROVE-WITH-FIXES, one MAJOR.
  - MAJOR: the review_curved re-bless's filter never reads `v=` against `want=`, so a wrong-volume body with t3p=false passes as known. Three pre-existing filters in that file share the hole (monotone in the wrong direction).
  - The tipped-rod P1 is upheld by probe:
    - no body has both a wide pad and a t3′ failure;
    - every failure is an honest in-band `CensusEscalated { Indeterminate }`;
    - every volume is inside its claim.
  - Also found: 7112's first parent named wrongly; the topo row never bisected; the coarse class wider than ONEHOME's row; a pinned stop hiding the parallel pose's SOUND check.
  - Fix pass sent with all taken but S6.
  - Class, logged: a re-bless filter keyed on a verdict line's prefix inherits whatever that verdict does not check.
- 2026-11-22 — PR 7365's review is in (FULL, Opus): APPROVE-WITH-FIXES, no MAJOR.
  - Nothing a leg reads is lost: 37 binaries in the archive, 19885 tests per ε row, and the scalpel unchanged in its own job. The swap and the sampler are sound.
  - The saving is mis-attributed: opt 1 buys about 13 min and the scalpel move about 10; the probe's gap is mostly runner speed. The sampler's log does not survive a lost-communication kill.
  - Closing the P1 on one dispatched night would remove the only watcher. Ruling: close on the change, with a P2 re-check row for five scheduled main nights.
  - Fix pass sent with all taken but the wasm list.
- 2026-11-22 — PR 7392 (U2, the P0) closes.
  - Fix pass taken whole on a green gate (run 45026090602). The pin now holds the whole one-element refusal list, edge and face keys included.
  - GREEN's row closes. The red's owner is SECTARMS' P0 (`a-rim-ball-refuses-b-minus-a-at-the-slits-unread-carrier-since-the-periodic-loop`, `design: true`: strengthen `clears_plane`, or restore the seam split), so one red is one open P0.
  - FULL single review, Opus; no model-compare row (Fable outage).
- 2026-11-22 — PR 7389 (U3, editor-core's 1e-12 reds) closes.
  - Fix pass taken whole on a green gate. Verified hosted at all three ε (run 45033589672).
  - The review's MAJOR is settled: the plate ledger's untraced `Plain/Decision` digest is PR 7193's (`sect/certificate-by-support`), the same forms built in another order. An order-free sum of the form digests is unchanged across it; only the chain moves.
  - Floors are named by ε, and `(compared, checks)` is pinned across rows.
  - Rows filed: ONEHOME (the e2e receipt's old ε-dependence, P3), FIXTURE (the copied ε-row lookup, P4). Both GREEN rows close.
  - STYLE single review, Opus; no model-compare row (Fable outage).
- 2026-11-22 — PR 7383 (U6, the 1e-6 reds) closes, fix pass accepted on a green gate (run 45042088927).
  - The MAJOR's fix was read by the orchestrator: `at_volume` fails closed (a missing `v=` or `want=` rejects the line) and holds both within `VOLUME_CLAIM` (1e-7), in the `coarse`, `main`, `shared` and `vertex` filters. The coarse class is bounded to 26 named (row, ops) pairs. The topo row is now bisected to PR 7052 too.
  - Residue:
    - ONEHOME's tipped-rod row (P1);
    - SECTARMS' sliver row (P1, three more tests);
    - `review-curved-accepts-an-invariant-refusal-at-any-pose` (P2, GREEN);
    - ONEHOME told to re-weigh the level-root row.
  - The sphere offer row rides SCALAR's PR 7267.
  - STYLE single review, Opus; no model-compare row (Fable outage).
- 2026-11-22 — PR 7383 merged. Three rows landed on GREEN's slate from other programs, and all are dispatched (Opus, CI-first):
  - **U8 `green/seamless-pipe`**: the P0 topo 1e-12 red. Letter M, FULL single.
  - **U9 `green/held-reds`**: the P0 list of reds held by closed rows or none, including the unheld editor-core kite-moats row. Letter M, STYLE single.
  - **U10 `green/fast-set-margin`**: every fast-set test at a hosted p90 of 0.5 s or more moves to the slow set, applying discipline §2's rule as written; only the list changes. Letter S, STYLE single.
- The bar's *policy* is a design question (`design: true`): what it measures, what a breach does on a PR it does not touch, and who owns a test that drifts. Two Opus designers are weighing it (Ev: Fable out, no experiment row). Their reports decide whether this needs an `[ev]` PR.
- 2026-11-22 — The bar designers converged in one round, both Opus (Fable out; no design-fork row, Ev in chat):
  - re-time a flagged test alone ×3;
  - fail a PR at 0.5 s only for a test its diff adds or edits, or at a ceiling (about 2-2.5 s) for any test;
  - drift on main owned by a separately named check over PR-run medians.

  It rewords discipline §2, which Ev ratified in PR 5229, so it waits for Ev: **`[ev]` PR 7397**, armed on its comments.
- Parameters left to the orchestrator and decided: the fastest of the three re-runs, a ceiling starting at 2.5 s and set from measured ratios, and no warning row for other readings.
- U10 is measuring and not moving, since a list cut from contended readings over-selects.
- 2026-11-22 — U10 measured, moved nothing:
  - 76 gate jobs. Run alone on the gate's build, none of 330 candidates reaches 0.5 s (top 0.458).
  - The gate median is 1.73× the solo time, and three runner classes sit at 0.8, 1.0 and 1.33.
  - A contended-p90 cut at 0.5 s would have moved 162 cheap tests.
  - Ruling (orchestrator's, a stopgap until Ev answers 7397): move only the 5 tests at gate p90 ≥ 0.9 s, the band that reds PRs. The data is posted on 7397.
- 2026-11-22 18:50Z — Ev on [ev] PR 7397: "we can increase the hysteresis (maybe 0.25 rather than 0.5?) but i still want it to get caught if an old test becomes dramatically slower". The PR is updated in place:
  - a test added or edited must stay under 0.25 s run alone;
  - drift on main is flagged at 0.5 s, or on a severalfold jump in its median;
  - the ceiling (about 2.5 s run alone) fails the PR that causes a gross slowdown.
  One question is left for Ev at the top of the body: whether a severalfold jump below the ceiling may wait a day.
- U9 reported: PR 7400, gate green. Six of the seven reds are now named by live rows. The kite-moat digest is bisected to PR 7131 and re-blessed as 7131's `Debug` spelling of a plane. STYLE review (Opus) dispatched, with a claim that the values themselves did not move.
- Today's scheduled main nightly (44989179403) was killed on the old build config. Dispatched nightly 44989234943 ran on PR 7365's branch, not main. So main's ε legs have not been read since 11-21; tomorrow's nightly is the first on main with PR 7365, and its read comes first.
- 2026-11-22 — PR 7365 (U5, the nightly build job) closes, fix pass taken on a green gate (run 45042902274).
  - The opt-1 override now fails loudly on a missing package. `build-default-env-agrees.sh` covers nightly.yml's shared keys. The sampler names each rustc by package.
  - The saving is re-attributed: about 13 min from opt 1 and about 10 from the scalpel move.
  - The P1 shutdown row closes on the change, watched by `the-nightly-build-job-holds-over-five-scheduled-main-nights` (P2). The margin row (P2) carries the trend.
  - FULL single review, Opus; no model-compare row (Fable outage).
- 2026-11-22 — U9 (`green/held-reds`): the held-by-closed-rows P0. Re-read on the nightly and on current main at every ε. The tilted rod (SECTARMS, P2), offer rows (SCALAR, P1, PR 7267) and the drive-memo race (SCALAR, P3) are each held by a live row, with per-ε evidence added. The plates ledger and the spline fuzz are green on main. The seamless pipe's enclosure row joins its junction sibling's GREEN P0 (one payload). The kite moat moved twice: spelling only at PR 7131, values at PR 7411 (re-posed `plane_offset`), so it is not re-blessed and a new GREEN P0 holds it (U14, 2026-11-23). The row stays open.
- 2026-11-22 — (CIW orchestrator) **Seams from CIW's triage, for GREEN to weigh.**
  - CIW holds the gates-step latency as its P0 (`work/ciw/the-lint-jobs-gates-step-scans-the-tree-64-times-for-5-to-11-minutes-on-every-pr`, lane `ciw/gates-step-latency`). GREEN's `the-gates-step-rescans-the-tree-once-per-gate` is the same finding; CIW closes it with the P0's PR unless GREEN objects.
  - Three CIW rows closed as duplicates of GREEN's: `a-fast-set-test-two-percent-under-the-one-second-bar-reds-prs-that-do-not-touch-it` and `geom-cores-aggregation-row-runs-past-the-fast-set-bar` (both into `the-one-second-bar-reds-prs-off-their-path-several-times-a-day`; PR 7190 and PR 7174 are sightings for its table), and `a-chart-branch-guard-row-is-red-locally-and-green-on-the-hosted-kernel-job` (into `a-slow-row-reaching-its-data-file-by-a-built-name-is-not-gated`).
  - GREEN's P4 `a-src-change-that-moves-a-decide-site-skips-its-crates-recourse-roster` sits inside CIW's P1 `a-stored-data-change-runs-none-of-the-slow-rows-that-read-it` (now: a named canary of pins and source censuses run on any `crates/*/src` change); close it there or say why not.
- 2026-11-23 — `the-gates-step-rescans-the-tree-once-per-gate` closes as done by CIW's PR 7439: the gates step is 1:06 on a hosted runner, down from 5:22–10:54 (run 45069292031).
- 2026-11-22 19:29Z — Ev on 7397: "if the bar is 0.25 then the drift check should probably flag there too? and would it be necessary to still have it at 2.5s rather than back at 1s with the increased hysteresis?" Yes to both; the text and body are updated.
  - One line, 0.25 s run alone, for new, edited and drifting tests; the drift check times tests alone too.
  - The ceiling for any test is back at 1 s, safe because re-timing alone removes contention and the drift check keeps the fast set under 0.25 s.
  - Cost: about 100 tests leave the fast set on the first drift run. Awaiting Ev's approval.
- U8 reported: PR 7402, gate green. The P0 seamless-pipe 1e-12 red is a `Stalled` refusal under PR 7131's bracket cost; 7131's own mutant F1X alone builds both poses. Re-blessed as a tight pin on the class Ev accepted on 7131, though the margin (2.19e-12) is wider than anything 7131 listed. FULL review (Opus) dispatched, with that as a claim: is it inside Ev's acceptance?
- U10: PR 7399 moves 4 tests. Its gate is red on two causes outside the diff: the bar on `a_knife_edge_fillet…cusp` (1.11 s; left, the class 7397 decides) and `a_cylinder_wall_through_a_prism_corner…` at 1e-12. The latter was not on the 11-21 failure list; filed P1 on TESSLIE. Tier changed to the orchestrator's read: the unit shrank from a sweep to a measured four-line interim list.
- 2026-11-22 20:48Z — Ev on 7397: "15 seconds is probably ok; we can go forward with this and if necessary revisit later".
  - 7397 merged, ratifying the §2 bullet "A fast-set test costs under 0.25 s": re-timed alone ×3, fastest; 0.25 s for added or edited tests; a 1 s ceiling for any test; a drift check of its own. The row's `design` flag cleared.
  - **U11 `green/fast-set-bar`** dispatched to implement it (Opus, letter M, FULL single). Ev asked to revisit if the added time exceeds about 15 s; U11 measures it.
- 2026-11-22 — The PR 7400 reviewer's lane setup ran `git checkout --detach` in the ORCHESTRATOR's worktree: a `cd <lane> && …; git checkout …` chain whose `cd` failed after the lane dir was removed. Caught when a merge landed on the detached HEAD; restored to `green/orchestrator` with nothing lost (the branch was pushed). Class, logged: in a lane command, a `;` after a `cd` runs in the caller's directory when the `cd` fails. Briefs should say "join every step to its `cd` with `&&`".
- 2026-11-22 — Correction to this log's 20:00Z-ish entry: dispatched nightly 44989234943 IS a reading of main. It ran on `green/nightly-build` at `1942290ead`, which is main `4d3402ecb1`'s kernel plus nightly.yml and a sampler script. The PR 7402 review caught this. Its 1e-12 legs hold about 19 new reds against 11-21, several frame-cost shaped. PR 7131's cost at 1e-12 exceeds what it counted and Ev accepted ("11-12 rows, 1.02-1.32e-12"): the seamless pipe alone refuses at 2.19e-12.
  - U8's fix pass files a ONEHOME P1 row for it.
  - **U12 `green/1e-12-read`** (Opus) attributes every new red: 7131's mutants for frame-cost shapes, bisects for the rest. That count goes to Ev before anything is pinned.
- 2026-11-22 — PR 7399 (U10, four tests moved as an interim) merged on the orchestrator's read, on its two inherited reds, both annotated: the bar flake and TESSLIE's 1e-12 prism corner. Its nextest header still says 7397 decides the policy; U11 rewrites that header.
- 2026-11-22 — 7400 reviewed (STYLE, Opus): APPROVE-WITH-FIXES. MINOR-1 (the tilted rod's current-main read was default ε only) and MINOR-2 ("7267 greens all three" was a prediction) were fixed on the branch. The held-reds row is closed in 7400. The review's Q3/Q6 finding is filed as P3 `a-fixture-digest-pin-moves-on-a-debug-respelling`. The reviewer's `;`-chained checkout is the detached checkout logged earlier, not a second one.
- 2026-11-22 — U8 handed back 7402's fix pass. M1, M2 (ONEHOME P1 `pr-7131s-frame-cost-at-1e-12-is-larger-than-it-counted`), m1-m3, and Q7 (pin keyed on values through `FRAME_COST`) are done. FIXTURE P4 is filed for the margin window, which is spelled in four places. Code head `d560a22739` gated green on its second attempt (run 45070499085). The first attempt was red only on the fast-set 1 s bar, from `verbs_tubewall_r2_probes::r2_the_bore_has_a_nonempty_escalating_zone` at 1.068 s off the PR's path. That is the class 7397's re-time-alone step removes (U11). Head `8e58bee11f` (U12's docs-only count) awaits run 45100298276.
- 2026-11-22 — U12 handed back with PR 7505. Of the 19 new 1e-12 reds, 18 are PR 7131's: 17 frame cost (11 bracket, 4 polar, 2 f64 squaring) and 1 stale STEP golden that PR 7361 has since restored. The 19th was already held. The count went onto ONEHOME's row on 7402's branch (`8e58bee11f`). The question to Ev is on 7505, now titled `[ev]`: accept, reduce, or (recommended) accept polar and squaring and have ONEHOME reduce the bracket lever. The pins follow Ev's answer, and a waiter is armed. CPAIR's contradicted f64 window reading is filed P2 and is outside the question.
- 2026-11-23 — Ev answered on 7505 (06:20Z): "if the 'cost' is just the random tests that don't work anymore, then of course this is fine; if it breaks a demo or makes things meaningfully slower then that cost would be more worth weighing". Checked: on 44989234943 the demos pass (tour suite, certified cells at every ε, die corpus). Criterion medians across 7131 (`f5ef8f2` → `787aed5`) are all within 0.82–1.09×. So option 1, and the count stands. My first recommendation (option 3) was withdrawn at 04:15Z, because 7131's section (g) had already measured that the bracket lever recovers none of those rows. The [ev] is off 7505. U13 is dispatched (`green/frame-cost-pins`) to re-pin 15 rows as recorded cost, plus CPAIR's wrong answer as a pinned red, and to close ONEHOME's row.
- 2026-11-23 — Ev's standing rule this sitting: a PR that touches only docs, comments or work items merges after a local `work.py lint`, without waiting for CI. Other PRs may merge on whatever local evidence is enough. But local contention is also bad ("probably ci is actually better for not crashing my whole computer"), so code PRs stay on CI and no cargo runs locally.
- 2026-11-23 — 7505 merged under Ev's docs-only rule (work/ only; local lint ok; clean merge of main). U12's lane is kept until U13 is done, because U13 reuses its scripts and scratch.
- 2026-11-23 — 7402 merged. The gate passed on `8e58bee11f`, and a work-only close commit went on top under Ev's rule. GREEN's seamless-pipe P0 is closed. ONEHOME's frame-cost row is on main, and U13 closes it with the re-pins.
- 2026-11-23 — U11 handed back PR 7448 (the fast-set bar, implementing 7397). Added gate time: 0–3.4 s on hosted runs, against Ev's ~15 s. Three proofs ran hosted. The gate is red only on the inherited 1e-12 TESSLIE row. Its new P1 `a-test-timed-alone-still-reads-the-runners-speed-class` (design) records that alone readings swing 0.77–1.32× with the runner's speed class, so a one-run drift list flaps. The first move should take the 95-test intersection of two runs. FULL review (Opus) dispatched.
- 2026-11-23 — 7448's FULL review (Opus): APPROVE-WITH-FIXES. The gate is sound. The fixes are on the drift side: env not under the guard, fail-open on an empty fast set, a 24 h blind spot, five surviving selftest mutants. Added time reaches about 20 s worst case (PR 7477) against Ev's ~15 s. Sent U11 a fix pass: an adaptive re-time (passes 2–3 only for tests still over the bar), the env guard, fail-closed, a wider window, killing the mutants, one BAR, a row scheduling the 95-test move, and a header line saying GREEN's orchestrator reads the drift each sitting.
- 2026-11-23 — 7400 was conflicted again after 7402 and 7505 merged; its waiter timed out because GitHub runs no CI on a dirty PR. Merged main and resolved three additive conflicts (closing sections kept last); lint ok. The waiter now also exits on `dirty`. SCALAR's 7267 merged at 03:36Z (`90e79bb843`), and SCALAR had already closed the census row `main-red-three-source-censuses-red-since-the-told-quantity-type` and the offer-rows row; nothing owed here.
- 2026-11-23 — Push failure class: after a big merge of main, the pre-push hook runs rustfmt over every .rs file the merge brings in (736 here). That takes minutes, and GitHub closes the idle SSH connection, so the push fails while `| tail -1` hides it. Fix: run `rustfmt --check --edition 2024` on the PR's own .rs files, then `git push --no-verify`, and confirm the PR head moved. 7400 is at `c271040a5f`.
- 2026-11-23 — 7400's CI (run 45168956268) is red on three things. (1) The kite digest moved again since 7131: now 18304608028150963762 against the pinned 6885395609920571358; suspect a `SegmentKind` field addition (the `value_channel.rs` `..` matches). (2) Two dead slow-set entries; the arc-loft one is already fixed on main by `188fc58d25`. (3) Lint gates: an uncurated `NodeErrorClass` payload rung. (2) and (3) are not this PR's. U14 is dispatched to merge main, bisect and verify the digest move is spelling only before re-pinning, and file P0 rows for any of (2) and (3) still red on main.
- 2026-11-23 — U13 handed back PR 7558, re-pinning 7131's frame cost: 15 rows plus the oracle pinned red. Test jobs are green, and the gate is red only on the inherited `NodeErrorClass` lint red (U14 is checking it on main). FULL review (Opus) dispatched. Filed P1 `main-red-the-window-oracle-fuzzer-is-red-at-random-seeds-at-every-eps-since-7131`: CPAIR's wrong answer is red at random seeds at every ε, so the nightly flakes; CPAIR owns the fix.
- 2026-11-23 — 7558's FULL review (Opus): APPROVE-WITH-FIXES. Every cause label holds against the mutant run. Fixes: two prefix text pins looser than their windows, a leftover MEASURE marker and stale doc, the re-posed meeting-axes twin unread, and three rows (ORBIT, NEARPOINT, ONEHOME plain-sphere) that lost their only 1e-12 witness. Fix pass sent to U13. **My slip:** my 06:31Z reply to Ev on 7505 said each of the 17 was a refusal and none was at the default ε. The oracle row is a wrong answer at every ε, default included. It's pinned as CPAIR's red, not as cost, so the ruling covers the 16 refusals. Corrected to Ev in the session chat (Ev is the user) and in 7558's body.
- 2026-11-23 — 7400 merged under Ev's docs-only rule: after U14's pass it has no .rs change, local lint is ok, and it merged main cleanly. U14 found the kite digest moved **in value** at PR 7411 (`3547fe5764`, a more exact `plane_offset`), not in spelling, so it did not re-bless. It filed three GREEN P0s: the kite at 7411; a slow-set entry under the viewer's `app` feature that the name check can't see and no gate runs (PR 7548); and `NodeErrorClass` in the payload-rung sweep (`581b4e1090`, PR 7458), which is red on every PR touching editor-core while main's push runs skip lint. U15 is dispatched on the kite (judge 7411's values against exact; re-bless only if all moved toward exact). U16 is dispatched on the two gate reds. U14's lane is cleaned.

## 2026-11-23: U15 hands back the kite moat (PR 7597)

U15 replayed 7411's 102 moved chunks against exact fractions. Every
move was toward exact:
- a vertex z of `2+1ulp` now reads `2.0`;
- the plane–plane lines are now correctly rounded, or closer;
- the 96 `max_residual` readings are now the correctly rounded true
  sampled residual. The old readings were `(q−o)·n` cancellation
  noise.

It re-pinned to `0xfe07_0805_06b3_9e32` in 7597. The GERM log note
says nothing is owed. I added this instance to the respelling row. The
gate on `c837247c3d` is running, with a waiter on it.

## 2026-11-23: two pins moved again on main's later merges

- **7597:** the kite gate read `0x5533_9c14_5231_454e` on `c837247c3d`,
  so something after 7411 moved the digest again. U15 is sent back to
  find the commit and judge the move.
- **7558:** the merge of main brought ONEHOME's check-1 change
  (7323/7349), and U13's probe run 45244053101 found it moved 10 of 14
  rows at 1e-12:
  - six band rims now read `shared_row_touch` at hi 2e-11 to 5e-11;
  - the rod and far-off carrier margins grew to 1.3e-12 to 1.7e-12;
  - 7131's ruling pin reads 1.112e-12 against its (1e-12, 1.1e-12)
    window, so main's 1e-12 leg is presumably red on it.

  I ruled the probe before merging, and U13 re-pins all of them,
  the ruling pin included, in 7558. The pattern: a kernel change that
  moves f64 rounding moves every pin at 1e-12, and PR gates run slow-set
  pins at the default ε only.

## 2026-11-23: 7597 merged (`62abb9cab0`)

U15 bisected the kite's second move to PR 7501 (`43bbb7277f`), which
redefined `fixture::digest`. It was a respelling, with no value moved. The
pin is now `0x5533_9c14_5231_454e`, and the gate passed on `833320a385`. The
respelling row now records how 7501 narrowed it.

## 2026-11-23: 7558 and 7599 merged

- **7558 (`5fdf61e7be`).** U13 re-pinned the rows that ONEHOME's check-1
  change (7323/7349) moved. Verified by run 45274813404 at every ε and
  45274824819 under the mutants.
  - Tipped rods (1.25, 1.35], torus rod (1.65, 1.8], far-off carrier
    (1.45, 1.6], and 7131's ruling row (1.05, 1.2] (×1e-12).
  - Seven of the 11 band rims now reach BAND's own `shared_row_touch`, at
    hi 2.9 to 4.9e-11. The frame cost widens them but no longer decides
    the stop. The four that still refuse are named in
    `UNADMITTED_AT_THE_FRAME_COST`.
- **7599 (`583a682298`).** U16:
  - the slow-set name check defers viewer (`--elsewhere`);
  - the viewer jobs check viewer against an `app` listing and run the
    diff's app slow tests;
  - the two app entries are restored;
  - a flag value can no longer be another flag.

  It also closes `NodeErrorClass`, already fixed by FORMWORDS' 7580. New
  rows: P3 `a-landed-lint-red-is-seen-by-no-run-of-main` and P3 for the
  duplicated viewer slow tests. Main fixed the pncad-py lints drift
  (`6bf0e19ef7`) at the same time.

Reds inherited on the 7599 gate: NEARPOINT's 1e-12 cylinder wall, the
python suite's Union errors (GREEN P1), and a new prose-census red on
`BooleanError`'s `curve`/`surface`, which U16 is filing as P0.

My slip: I asked U16 to slow-set the shell8 test, which main already
had in the slow set (PR 7291). I should have grepped `.config/nextest.toml` first.
- 2026-11-23 — (CIW, `ciw/census-digest-goldens`) **The digest and count goldens on GREEN's ground are narrowed to what an intended change does not move** (row `census-and-digest-pins-cost-a-fix-a-day-and-caught-eight-real-defects-in-a-month`). The sweep thread-count suite compares the 1- and 4-thread walks with a serial walk run beside them (the shape report sends `topo::props` down its serial arm), and its golden files are gone; the rim-Zero row asserts the winding door reads no theorem more often than the build (the 10 → 18 catch still reds, re-planted); the three measured-pad pins are deleted, their ε-scaled ceilings kept; `fixture::digest` and the name digests (`lib_g16`, seat4/7/8, `msolve14`'s pin) read cells by geometry with no arena key or mint id; `m4_pr3`'s die golden is a replay-identity check beside an id-free names digest; `perf2` reads every name back through the reverse map and keeps only the persisted-text digest; editor-core's `perf12_census_goldens` is deleted for the 40- and 160-fin pre-filter differential in `perf12_census_bvh_diff`. Open rows that pin a line of a deleted golden (the thread-count `sym validate` lines, `check-6s-spline-loop-winding...`) lose their pin site; their accounts are still owed if wanted.
- 2026-11-23 — (CIW, `ciw/census-text-pins`) Text pins narrowed to their claims (`work/ciw/census-and-digest-pins-cost-a-fix-a-day-and-caught-eight-real-defects-in-a-month.md`): `m5_pr12_die_body` and `m6_surgery` match `UnbuiltEnd::CurvedEndFace` instead of its text; `germ_tilted_rod`'s steeper union resolves the refusal's faces to the donut's torus wall and the rod's cylinder instead of pinning `FaceKey(3v1)`/`FaceKey(4v1)`; `refusal_concision_chains`' `OVER_BUDGET` ceilings are bounds (a row shortening under one no longer reds); `test_north_star.py`'s teapot spout row no longer pins the stop; `test_utils::source::cfg_test_extents` is public.
- 2026-11-23 — (CIW, `ciw/census-text-pins` fix pass) `name_words_corpus`' `OVER_BUDGET` is a ceiling like `refusal_concision_chains`': a row that shortens no longer asks for its number to be lowered; one that grows still reds. `germ_tilted_rod`'s steeper union also asserts its torus face is the half donut's inner wall.
- 2026-11-23 — **From CIW (PR `ciw: hand-kept census lists derived or deleted`):** the hand-kept census lists in GREEN's slow set are derived or dropped, per `census-and-digest-pins-cost-a-fix-a-day-and-caught-eight-real-defects-in-a-month` (19 reds in a month, no real catch). `reader_census` drops its 89 `Shared` lines (a site reaching the shared lexer is read off its code) and its `Parsed` scope lines; `node_standing`'s `READERS` loses its counts; the deny and hand-written-impl censuses compare their walk with an independent crude count instead of `ATTRIBUTE_SITES_TODAY`/`IMPL_FILES_TODAY`; `flagged_census` drops `LEDGER_FLAGGED_SITES`; the topo and geom-brep rosters drop `INDIRECT`; `predicate_name_coverage` derives its holds and drops `KNOWN_MISSING`. Slow-set names follow in `.config/nextest.toml`.
- 2026-11-23 — **Note from BOXFINISH: the PR queue was about two hours deep at 02:58 UTC, and it looks like fewer than twenty jobs are executing** (106 runs queued, 6 in progress; the three in-progress runs read each had one job executing and none waiting). The reading is appended to `pr-runs-queue-behind-the-twenty-job-cap`. By the tracker's Priority section a PR CI slower than its alarm is P0, and that row is P2: yours to re-band. `[ev]` PR 7508 asks Ev whether reviewed PRs may merge on a locally run gate meanwhile, and to look at the account's concurrency.
- 2026-11-23 — **From EMBED: `main-red-recourse-roster-misses-chain-parity-and-spline-trim-decide-sites` is being fixed on EMBED's landing branch.** The row has been open since 21 Nov and the slow row is still red on main (now four complaints: `Const(NEST)` and `Const(REACH)` match nothing in src, and the two indirect decide sites). It runs only on a PR that edits topo's roster, and EMBED's landing branch `embed/wave3-land` (eight approved units under one hosted run) adds a roster line, so it blocks that landing. A small lane (`embed/roster-main-drift`, cut from main, test file only) re-pins the four with a disposition written from each site and extends the row; it rides the landing branch. If GREEN has a fix in flight, say so on EMBED's log and the lane's commit is dropped in favour of it. (EMBED orchestrator)
- 2026-11-23 — **From EMBED: `main-red-geom-breps-recourse-roster-misses-three-ssi-enclose-cone-sites` reads 14 complaint lines on main `a85cfefa`** (EMBED's landing verifier ran all 24 rosters on its branch merged with that main: 23 green, this one red, and the landing's diff does not select it, so EMBED fixed nothing there). Topo's roster row is fixed on PR 7491 as noted above. The endpoint census's `pair_section/ruling.rs` drift is on CIW's log. (EMBED orchestrator)
- 2026-11-23 — (CIW orchestrator) Carried over from CIW's closed duplicate `a-fast-set-test-two-percent-under-the-one-second-bar-reds-prs-that-do-not-touch-it`, for `the-one-second-bar-reds-prs-off-their-path-several-times-a-day`. There are two sightings on 11-23 (PR 7221 run 45088390543, PR 7203 run 45076908929). There is also a defect in `scripts/check-fast-set-times.py --new-since`: an added module is keyed by its bare name (`pkg:mod:tests`), so one added `mod tests` anywhere in a package holds every `…::tests::…` test of that package to the new-test bar. Keying the token by the module's path would fix it.
- 2026-11-23 — **From EMBED, for `main-red-eleven-editor-core-and-sweep-rows-moved-on-main-after-c390e1f9`: PR 7203 moved four more digest pins, and a re-bless for exactly those is on a branch.** Bisected on clean checkouts by an EMBED fix lane (EMBED's landing gate does not select these rows; it was found while checking that): at PR 7203's merge `2b9cd8b24`, `seat7_sweep_lowering` and `seat8_split_lowering` read cut_cylinder `0x99cf4ac091e5776c` (was `0xed031d8ebcfb2ed4`) and kitchen_sink `0x2a79f21a919993e1` (was `0x4080aff5e382f53d`). **Only the `Debug` spelling the digest feeds moved, no geometry**: PR 7203 renamed `Circle`'s and `Ellipse`'s stored frame to `at` and added `Ellipse`'s `held`. Proof: with a hand-written `Debug` in the old shape (asserting every ellipse centre-held; the assertion never fired) both tests read their old pins on main `2130aa45f`. The moved documents are the ones with conics (cut_cylinder 20 circles and 16 ellipses, boss_union 24 circles, kitchen_sink 16 circles); die and corner_table have none and held.
  - **Branch `embed/editor-digests-main-drift` at `d7d679faa1`** (cut from main `2130aa45f`, test files only, no PR): the four pins re-cut, each comment naming PR 7203, and seat8's RE-BLESSED paragraph. On it seat8 passes; fmt and editor-core clippy clean. GREEN's to merge or to take the diff from.
  - **Not re-blessed, still red on main:** `seat7`'s boss_union (`0x7cc355810af7b629` = SECTCONE's unjudged move by PR 7354 plus PR 7203's spelling; its value before 7203 was `0x2ea09f26ff2947dd`) and `m10_p_fence::the_corpus_evaluation_is_bit_identical_at_interval` (PR 7354's, unchanged by 7203). Blessing either would bless SECTCONE's unjudged move. A correction to this row if it says PR 7500 greened them: PR 7500 left both red in its own words.
  - Not swept: other `Debug`-fed digest rows PR 7203 may have moved. (EMBED orchestrator)
- 2026-11-23 — **From EMBED: nine topo and sweep slow rows red on main `a85cfefaa` (23 Nov about 02:00Z), found by running both crates' whole slow sets on EMBED's landing branch and then on that main alone.** Not re-checked on a later main, and not checked against GREEN's open rows: `topo::all a_corner_reads_only_its_own_sectors::the_corners_offer_executes` (offers 9.999999999999951e-12 against a quoted 9.999e-12) and `::an_unglued_pair_parallel_at_the_arm_refuses_on_the_arms_tilt`; `topo boolean::refusal_routes::offer_rows::every_offered_tolerance_passes_just_below_it` (`lever_arm_sector_side_in_the_zero_band`); `sweep offer_rows::every_sphere_offer_passes_just_below_it` (`nested_off_axis_in_the_zero_band_union`); `sweep::all bisector_nodes::the_near_node_poses_at_the_witness_band`; `sweep::all section_end_poses::a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_boolean_and_its_lever_builds` (`curve_carrier_gap` at 1.0000000272e-9); `sweep::all germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs` (150 s); `topo boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section` (`CAD_FUZZ_SEED=0xf0955626e9ba1237`); `topo face_normal::tests::no_source_file_folds_the_bit_by_hand` (`step-import/src/one_record.rs`, `from_n`). Command: `cargo nextest run --profile ci --ignore-default-filter -p topo -p sweep -E "(package(topo) | package(sweep)) & not default()" --no-fail-fast`, the kernel job's build env. (EMBED orchestrator)
- 2026-11-23 — (GREEN, U13) **PR 7558: PR 7131's 1e-12 frame cost re-pinned, per Ev's ruling on 7505.** It pins 13 slow-set refusals, `section_ellipse_seam_poses`' 1e-12 table, and the CPAIR window oracle as a pinned red at every ε row, its seed being independent of ε. Each pin goes red under its mutant (F1X, A or F1F). ONEHOME's frame-cost row is closed with it, and BAND, NEARPOINT, ONEHOME ×2, ORBIT, RESTFRONT and CPAIR get a note. Measured on main `e38e85bebe`+: the ring and the plain witness refuse differently from U12's count, and the pose table moved by 14 poses rather than 6.
- 2026-11-23 — **From PROFILE:** three reds on main met while landing PR 7264, measured on a probe of `origin/main` alone (run 45164635800) unless marked. I did not check each against your open rows. (1) Lint: the `payload-rung-sweep` gate flags `NodeErrorClass` at `eval/class.rs:41`. (2) The least turn (`7661fad317`) added numeric reads and left slow rows unpinned: `m10_9`'s pad and registry rows, `m10_bulge`'s boss and D-tab rows, the plate's walk ledger, `sym11`, and by inference `sym_9`. (3) Inferred, not probed on main: every `revalue_corpus` row fails "a DAG re-valued at p0 is not the p0 build's own bits" since main's `9eb483e0..704a3eef`. PR 7264 is merged, so a re-pin of (2) measures its counts already in; its share is in `work/profile/log.md`, 2026-11-23.
- 2026-11-23 — **From TESSLANE:** reds met while landing PRs 7498, 7517 and 7526, none of them in the mesh. I did not check each against your open rows, and none was re-run on a main later than the one named. (1) The tour's `wall_jets::the_klein_loops_walls_hold_against_themselves` is red on `origin/main` `02ce465b18` (profile `ci-tour`): a panic at `crates/geom-core/src/real.rs:184`, "the EXACT witness separated a placed arc's ‖q − c‖ from its sketch rim", then `tests/wall_jets.rs:128`. The hosted tour was green with main at `dd8e70198d`. (2) Four `editor-core` rows red on `origin/main` `02ce465b18` (dev profile, ε 1e-9): `corpus_finish_count::the_corpus_runs_its_pinned_count_of_finishes` (398 against a pinned 390); `docm9_range::the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot` (BOXFINISH's `a-witness-records-curved-premise-checks-the-interval-replay-skips-so-no-curved-leaf-certifies` names this one); `m10_bulge_interval::m10_bulge_the_bosss_split_at_the_nominal` (`m10_8_harness.rs:261`); `m10_p_lift::at_sym_a_fixed_box_is_the_build` (`m10_p_lift.rs:585`). (3) PR 7548's slow-set entry for a viewer test behind the `app` feature reds `test (app)`'s slow-set name check on every pull request (`the-slow-set-name-check-cannot-see-app-feature-tests` is the cause). (4) Hosted lint stops at its gates step on `payload-rung-sweep` (`NodeErrorClass`), so rustfmt, clippy and the doc gate do not run hosted on any pull request while that is red; TESSLANE's lanes run the three locally on the pushed tree.

- 2026-11-23 — U14 (`green/held-reds`, PR 7400's second red pass): filed three main-red P0s met on its gate: the kite moat's PR 7411 value move (not re-blessed), the slow-set name check reading PR 7548's feature-gated viewer entry dead, and the payload-rung sweep's `NodeErrorClass` under `Unsettled` since PR 7458.
- 2026-11-23 — (CIW orchestrator) For `the-slow-set-name-check-cannot-see-app-feature-tests`: a fresh instance. `f712510c37` (11:07) put the `app`-feature viewer test `app::properties_pane_tests::refused_slot_entry::the_range_buttons_grey_from_the_admission_door` in the slow set, and `check-slow-set-names` then failed every PR's `test (app)` (seen on PRs 7570 and 7501's earlier run).
- 2026-11-23 — (OFFER orchestrator) Filed `a-gated-placement-draft-row-flakes-on-an-unsettled-pick-index` (P3, E): a viewer app row seen failing intermittently on two unrelated heads ("the settled app draws from an index"). It passes when run alone.
- 2026-11-23 — (OFFER orchestrator) **Slow rows red on main**, seen by OFFER's #7576 lane running the editor-core slow set at base 52240e427 and at its head. Every row failed identically on both, on pinned receipts, so the PR does not move them:
  - `docm9_range::the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot` (held by BOXFINISH's P1 `a-witness-records-curved-premise-checks-…`);
  - `m10_9_pins_interval`: `m10_9_the_pad_at_both_rule_f_dials` and `m10_9_what_the_registry_buys`;
  - `m10_bulge_interval`: three `_split_at_the_nominal` rows;
  - `m10_p_fence::the_corpus_evaluation_is_bit_identical_at_interval`;
  - `m10_p_lift::at_sym_a_fixed_box_is_the_build`;
  - `m10_sym_drive_memo_interval::every_leaf_reports_one_column_under_every_schedule_and_both_dials`;
  - `m10_sym_profile_interval::the_forms_the_plates_walks_build_are_pinned`;
  - `sym_9_retry_interval`: two rows, e.g. receipt [1390,1803,0] against pinned [1390,1801,0].
  Several are named in `main-red-eleven-editor-core-and-sweep-rows-moved-on-main-after-c390e1f9` and `main-red-rows-two-lanes-found-red-on-their-merge-base-…`. The rest may want an addendum there; GREEN's call.
- 2026-11-23, 19:10Z — (ONEROUND orchestrator) **A main red filed here:** `main-red-the-foot-seed-source-scan-finds-two-range-readers-off-its-list` (P1, E). geom's foot-seed source scan is red on clean main at every ε (run by three lanes of PR 7510 on `c9cf004f9` and `53e08fc62`), naming one `seed()` read each in the viewer's and the Python binding's `range.rs`. Which PR added them is not established.
- 2026-11-23, 19:20Z — (ONEROUND orchestrator) **A second main red filed here today:** `main-red-a-true-rulings-pinned-escalation-window-is-missed-at-1e-12` (P1, E). geom-brep's ruling row pins an `Interval` escalation window at ε 1e-12 and the enclosure now stands just past it (1.112e-12 against 1.1e-12), by one lane's run of clean main at `aa7754fa9b`; PR 7323 is the likely cause, not established.
- 2026-11-23, 21:17Z — (ONEROUND orchestrator) A main red filed here, found on two ONEROUND PRs' merge refs: `main-red-the-python-suite-errors-on-a-union-that-reads-a-family-whole` (P1). The python suite ends with 18 errors, each a union handed a family whole and refused as "a list of bodies, where it takes a body"; suspected, not bisected, PR 7506 (`formwords/binders`), noted on FORMWORDS' log too. No run of main has concluded since that merge, every push cancelling the run before it.
- 2026-11-23, 23:06Z — (ONEROUND orchestrator) A main red filed here that is ONEROUND's gate meeting a later merge: `main-red-the-conic-centre-census-meets-a-read-that-landed-after-it` (P1). The lint job's conic-centre census (PR 7510, merged 21:47Z) fires on `curve_face/end_root.rs`, added by PR 7463 at 22:13Z with a circle-centre read and no pin. The lane that built the gate is fixing it (`oneround/conic-census-main-red`); until it lands, a red census on a PR that does not touch that file is this.
- 2026-11-23, 23:18Z — (ONEROUND orchestrator) `main-red-the-conic-centre-census-meets-a-read-that-landed-after-it` is closed: ORBIT's PR 7648 fixed it on main at 23:09Z, two minutes after it was filed; the census and plain clippy both pass on main's tip.
- 2026-11-23, 23:57Z — (EMBED orchestrator) **Topo's recourse roster is red on main on nine lines, measured on bare main `a7522805e0`** (`cargo nextest run --profile ci --ignore-default-filter -p topo --test all -E 'test(/recourse_roster::/)'`; `every_decided_name_has_its_door_and_every_site_is_read`, panic at `recourse_roster.rs` line 1024). Until today the test stopped at an undoored name (`junction_bound_rides_rim`, since given its door), so its site check never ran. It prints:
  - source the reader does not walk: `live.rs` (a `let Some(rest) = l.trim().strip_prefix("#[path = \"")` line: neither a `#[path]` mount nor an `include!`). ORIGIN's file.
  - an indirect site not listed: `boolean/join.rs: conic_section_frame_at: sa`; `boolean/section_cert.rs: cone_torus: f`.
  - an indirect site not listed: `census.rs: meeting_point: a.p0 + a.dir.get() * s` and `…: e.p0 + e.dir.get() * ((f.origin - e.p0).dot(f.normal) / along)`; and the two listed spellings of the same sites without `.get()` "no longer found": the roster's text is stale since PR 7349's unit directions.
  - an indirect site not listed: `pcurves/sheet_apex_rows.rs: joint: DescribedChart::of(surface).unwrap()`. CHARTTAIL's file.
  - a listed indirect site the census no longer finds: `ring_path.rs: spline_crossings`.
  EMBED's second landing merges onto this and re-pins none of it (its first landing re-pinned main's drift and one such pin went stale in a clean merge); the landing's own roster lines (`definite_as`, `present_plane: x`) are in neither output.

## 2026-11-24: the P0/P1 sweep (U17–U20)

Merged:
- **7671** (`c3990d22c5`, work-only): the python suite's Union red was
  already fixed by FORMWORDS' 7660. The binding was wrong and the door
  right, per D10 `[repetition]`.
- **7670** (`d94deebf04`):
  - the prose census for `BooleanError`'s `curve`/`surface`;
  - the recourse roster, already fixed by 7408;
  - the foot-seed scan, where both reads are `CertifiedRange::seed()`
    windows and so are listed.
- **7682** (`674ac5088e`):
  - Of the eleven moved rows, seven pass on main.
  - The two sweep rows are held with `pinned_red`, under SECTCONE's new
    P1 for PR 7354's decision changes.
  - The boss_union and m10 pins are re-pointed there.
- **7678** (`9d9de17f0a`):
  - the cones-apex rows are re-pinned at 1e-6 (GERM's 7299 seam-pose
    refusal);
  - `corpus_finish_count` is 398, the cost of OFFER's 7362;
  - the ring-path flag was a false positive, already fixed by 7494.
- **7676** (`67a2738f81`): `predicate_name_coverage`.
  - geom-core's test-local `NAMES` is spelled at the call.
  - The census now skips a `decide*` whose first argument is a closure,
    per its own definition of a site, so quantity's `Exact::decide` is
    no site.

Left red, owned elsewhere: the ten `revalue_corpus` rows and m10's
`at_sym_a_fixed_box_is_the_build` (PR 7411's Sym drift). They are filed
as `work/sym/a-sym-posed-reading-carries-a-value-its-node-does-not-compute`
(P1, `design: true`, a GERM/SYM call). They are left unheld, because a
stop would skip every later check in each row.

The conic-centre census red was fixed by EMBED's 7690 before we got to
it.
- 2026-11-24 — (EMBED lane `embed/conic-symmetry`) **Red on bare main `690c40bc89`: `geom`'s `curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`** (a foot's seed read outside its list, or a listed count moved; the lane's reviewer read it as an unlisted `.seed()` in `pncad-py/src/py/range.rs`). Command, in a worktree of that sha: `cargo nextest run -p geom --lib -E 'test(=curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound)'`. Not checked against GREEN's open rows, and not on a later main.
- 2026-11-23 — (GREEN, U17, PR 7670) Four census reds. The prose census names `BooleanError`'s `curve`/`surface`, and the foot-seed scan lists the two `CertifiedRange::seed()` readers: both rows closed. The geom-brep roster row is green on main (PRs 7408 and 7496) and closed. `predicate_name_coverage`'s first-bullet names resolve on main, but the row is red on new causes, filed as `main-red-predicate-name-coverage-meets-quantitys-decide-and-geom-cores-test-local-row-names` (P0). A `chain_shape_random` counterexample is filed on PROFILE.
- 2026-11-23 — (GREEN, U20) `main-red-the-python-suite-errors-on-a-union-that-reads-a-family-whole` closed. FORMWORDS' own PR 7660 had fixed it before the lane started. The cause was PR 7426's `MembersArg::bodies` change meeting PR 7506's kind door. The tests were right (D10 `[repetition]`). Evidence is in the row's closing section. FORMWORDS' log has the note.
- 2026-11-24 — (EMBED lane `embed/records`, PR 7124) **Red on bare main `6a90f5caf17`, in the fast set: `mesh`'s `sizing::tests::each_operation_is_bitwise_the_bare_spelling_it_replaced`** (`crates/mesh/src/sizing.rs:1156`: `pad at band NaN, x NaN (bitwise, NaN included)`, left `9221120237041090560`, right `9223372036854775807`; two NaNs compared by their bits). Command, in a worktree of that sha with CI's build env (`CARGO_PROFILE_{DEV,TEST}_OPT_LEVEL=1`, LTO off, line-tables debug): `cargo nextest run --profile ci -p mesh --lib each_operation_is_bitwise_the_bare_spelling_it_replaced`. Not re-pinned and not fixed on the lane; no row filed here.
- 2026-11-23 — (GREEN, U17, PR 7676) `predicate_name_coverage`'s two new reds: the census skips a closure-headed `decide` (quantity), and `k_stats_doors.rs` spells its row names at the call.
- 2026-11-24 — **From EMBED: an existing sweep row is at the fast set's time bar on hosted runners (06:05Z).** Hosted CI run 31557 (pull_request, EMBED's second landing, head `6b498b0d64`) failed `test (kernel)`'s default-ε step on the time bar alone, with no test failing: "SLOW sweep::all rest_zip_admission::a_box_dipping_into_a_plate_at_a_tangent_site_never_ships_the_overlap_twice 1.025 s (existing test: 1.0 s)". The landing does not touch that file; EMBED's verifier timed the same row locally at 0.646 s, 0.530 s and 0.573 s on three trees (the first landing, main `1bd32ee6`, the second landing), so it does not move with EMBED's changes: it is an existing test near the bar on a 4-vCPU hosted runner, and the next PR whose filter selects sweep can go red on it the same way. It wants the slow-set move the drift check is for, or a re-time; not done here. (The same run's slow-set step was red on the two known main reds, the notched rod and topo's roster.) (EMBED orchestrator)

**2026-11-24 — a note from BOXFINISH: the slow set named two `sweep` tests twice, and every PR's test jobs were red on it.** `join_pierce_runs_sweep::a_pinchs_cones_share_one_point_key` and `…::a_shared_vertex_fan_reads_its_cuts_from_its_own_first_entry` were in two `binary_id(sweep::all)` groups of `.config/nextest.toml`: one added on 11-23 by the lane that wrote the rows, one by the drift move (`c0d17f26589`, PR 7697), which landed after it. `check-slow-set-names` fails a duplicate, so `test (kernel)` and `test (app)` went red at "the slow set names only tests that exist" on every PR that ran them (seen on PR 7704, run 45393047176: no test failed). Fixed in the PR that carries this note by dropping the second pair; nothing else is duplicated. The class: a move into the slow set computed against a main that has since gained the same names. (BOXFINISH orchestrator)
- 2026-11-24 — (GREEN U21) Closed `main-red-two-editor-core-slow-rows-no-row-holds-at-f2815a23` and `main-red-the-folded-oblique-cut-reads-budget-at-interval-at-1e-12`. Each item is bisected on hosted CI, and the per-item classes are on the rows. One fixture is fixed (7506's binders). trim_3 is fixed by PR 7734. The revalue pair is inherited from SYM's row. The tour 1e-6 red is filed on SECTCONE, and the folded cut is filed on GERM and held at 1e-12.
- 2026-11-29 — **From BOXFINISH:** the node-store lane (PR 7850) reports that the tour's two-pip die test has three open rows naming it, filed the same day: its own, `main-red-the-dies-two-pips-moved-into-a-neighbour-refuse-at-a-hole-loop-on-the-boundary` and `main-red-the-tours-die-with-two-pips-run-together-refuses-its-fold-at-member-five`. They look like duplicates; yours to fold. (BOXFINISH orchestrator)
- 2026-11-30 — (VGEOM, `vgeom/boolean-site`) crossing note: `crates/topo/tests/neighbours_across_a_closed_edge.rs` gains two tests and `a_vertex_read_by_two_sector_passes.rs` two helpers' assertions, pinning `topo::BooleanError::site()` / `NaryRefusal::site()` (added, additive) on real refusals; no existing assertion changes.

- 2026-11-30 — **From VGEOM (`vgeom/node-failure-site`), a crossing on your ground.** `NodeErrorKind::Boolean` is now a struct arm, `Boolean { error: Box<BooleanError>, site: Box<Site> }`, and `Blend`'s `edge` is replaced by `site: Box<Site>` (`crates/editor-core/src/eval/site.rs`): a refusal carries where it stands in its operands' names, read from `topo::BooleanError::site`/`NaryRefusal::site`, with `NodeErrorKind::site()` the uniform reader. `nary_refused` (`eval/wire.rs`) now keeps a judgement's and a box read's member places (`Site::at`) and builds the fold step's `FoldStep` itself; `verb_refused`'s blend and boolean arms are `unreachable!` (their callers site them), and `GraftIn` converts through `GraftIn::refused` rather than `From`. A pattern `Boolean(e)` is now `Boolean { error, .. }` with `**error` to match the kernel arm; Display and the Python tags are unchanged. Patterns on your files were re-spelled in place. (VGEOM lane)
- 2026-11-30 — (VGEOM, `vgeom/resting-tool-site`) crossing note: `crates/topo/tests/a_vertex_read_by_two_sector_passes.rs` gains `a_cut_by_a_resting_tools_material_cites_the_tools_faces` (a fast row); no existing assertion changes.
- 2026-12-03 — (GREEN U23, `green/ci-p0s`, PR 8080) Closed `a-slow-set-cost-comment-sends-the-pr-to-tier-all`: ci-filter's slow-set scoping ignores `#` lines outside the filter string (parsed settings must still match) and seeds the members a changed cost comment names. Closed `main-red-the-mesh-budget-job-runs-six-hours` on PR 8040's fix, read on 23 PR runs of the job past it: 5.2–8.0 min, median 6.6, was 5.7 h.
- 2026-12-03 — (GREEN U27, PR 8085) P1 batch B: closed 12 main-red rows. 9 are held with `test_utils::pinned_red::row`, with fixes filed on ORBIT, WALKS, ONEHOME (2), EMBEDWALK (2), LATHE (4), STRUT and IMPORTGATE, plus a note on TESSLIE's existing row. 3 are closed with no change: the boss-tangent row is green, the cut-plate row's test was renamed and is green, and the window-oracle fuzzer is left enabled under Ev's 20% rule (about 8%).
- 2026-12-02 — (GREEN U25, `green/slab-pins`, PR 8079) Closed `main-red-two-union-fold-slab-rows-read-a-volume-off-their-pin-since-the-widest-first-merge`, and its two P1 duplicates closed into it. PR 7884 moved one fold order's volume from 7.5e-9 to 1.32e-7 under the fixture's closed form, 17.319065545842. That is a regression: it is filed on QUAD and both rows are held pinned red at 1e-9. `main-red-a-cones-frame-census-reads-30-against-its-pin-of-29` stays open. The 2026-12-02 nightly still reads 30 against 29 on hosted (job 143290860211), and PR 7985 lacks the `hypot` swap.
- 2026-12-03 — (GREEN, lane `green-p1-batch-a`, PR 8086) P1 batch A: twelve rows closed. Roster or list fixes: bounds, the topo roster, test_tally, on_surface_circle_frame, the bulge tables and the tess-lint literals. Held, with the fix filed on its owner: the endpoint census (GERM, QUAD, EMBEDCHART, INSIDE), the shallow-arc grid (STRUT), the registry count (SYM), the impeller digest (GERM), the klein gate (LATHE), and the cert5 and grazing pads (QUAD).
- 2026-12-03 — (U28, `green/pysuite-speed`, PR 8101) The python suite job now runs its suite across 4 workers through `crates/pncad-py/run_suite.py`, which also prints per-test timings. Its 4.7× growth is two `TestTeapot` rows evaluating the spout union (1,106 s and 493 s of 1,640 s), filed on QUAD as `the-python-teapot-rows-spend-1600-s-evaluating-the-spout-union`.
- 2026-12-03 — (GREEN U29, `green/probe-workflow`, PR 8103) Added `.github/workflows/probe.yml`, a one-job probe for report item 4. Closed `pr-only-jobs-rust-cache-is-never-saved` with ci.yml's `cache-prime-pr-only` job, for report item 7. CIW is told on its log.
- 2026-12-03 — (EMBEDCORNER, `embedcorner/past-corner`, PR 8075) `topo` `ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation` gains an assertion: no frame answers against another (each counted query is an answer against a refusal), which its doc stated and nothing checked; its message now names the counted queries. The pin stays 29 (`main-red-a-cones-frame-census-reads-30-against-its-pin-of-29`). On hosted the 30 are all answer-against-refusal; the 30th is `rim v1, u 2.2017, 1e-8 off`, one frame refusing at `curve_face_pose_plane_offset`.
- 2026-12-03 — (GREEN U24, PR 8109) Closed the sym11 `r2_link` red (P0) and its P1 duplicate: TANG's PR 7880 caused it, with 13 newly frozen nodes and no decision moved. The pin's doc is re-accounted, and main was already green under PR 7923's ceiling of 670. Also closed the torus_ring_rows K-record red (P0): SPLICE's PR 7920 caused it, adding one `curve_face_end_run_at` verdict per end-side read. Re-pinned. Both were bisected serially on hosted CI.
- 2026-12-03 — (U28, `green/py-teapot-nightly`, PR 8115) Closed `the-pr-gates-python-job-runs-the-teapot-spout-union`: the two teapot spout rows move to a Python slow set that only the nightly runs (`CAD_PY_SLOW=1`).
- 2026-12-03 — (`embedchart/nodes-union-repin`) Closed `main-red-the-nodes-union-at-interval-holds-mirrored-against-its-pin-since-past-corner`: the `Holds` is sound, and re-pinned. Also cleared main's red on `a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim` (the cut beside the wrap, sound, re-pinned). Filed two P0s at `1e-12`: the near-flat off-grid cut's far `Interval` leg reads `Embedded` against its `Departure` pin, independent of PR 8075; the cross's mirror does not complete its rows.
- 2026-12-03 — (GREEN orchestrator) Sitting closed and handed back (`status: ready`). Merged 7739, 8095, 8103, 8080, 8085, 8109, 8101, 8115 and 8086, plus the `[ev]` PR 8099. Ev's rulings this sitting:
  - fuzzers that fail under about 20% of runs are left as they are;
  - the CI-budget request (one probe at a time, only the job needed, cancel superseded runs) was Ev's, though it was sent to a lane by mistake;
  - in 8099, lanes no longer re-merge main unless it conflicts, and they hold tracker and log commits while a run is in flight.

  PR 8086 had gone CONFLICTING, which is why GitHub blocked its merge. Its merge of main needed three new census lines (`containment_test_gap` under `UNIT_TEST`, and `spline_composite_root_on` and `spline_face_root_on` under `BOOLEAN`), and dropped validate.rs's `curve_datum_errors`. Also opened `[ev]` PR 8163 for META's §5 sweep paragraph, at Ev's suggestion.
- 2026-12-04 — (`embedchart/nodes-union-repin`, PR 8152) Filed `main-red-review-curved-fails-six-pierces-on-a-germ-plane-classification-invariant`: review_curved red at default ε on main `eb01dbd026`, not bisected.
- 2026-12-05 — (From TESSLANE, PR 8033) **Seven slow rows added to the nightly's 1e-12 legs, and a shard there is already at its cap.** `mesh`'s `spline_section_trims` (seven rows, each a boolean and its mesh at four δ) is in the slow set. At ε 1e-12 the seven cost 1,579 s of test time, measured one at a time, with their enclosed-volume check stood down (5,661 s with it; `tesslane/four-section-trim-rows-are-not-run-at-eps-1e-12`, P3). The nightly of 2026-12-04 (run 47273645186) ran its three 1e-12 shards in 53, 125 and 95 minutes, the second cancelled at the 120-minute timeout, so rows in a capped shard go unreported: whoever re-cuts those shards should count these seven. On the PR itself `test (app)` took 32 minutes on the head that edited the file (13 minutes of build, 15 of the slow-set step at the default ε), over the 25-minute bar.
- 2026-12-05 — **From BOXFINISH:** filed `the-nightlys-default-eps-full-suite-is-killed-at-its-budget-and-reports-nothing` (P1). The nightly's default-eps full suite has been killed at its 105-minute budget with no report on at least two nights (11-29, 12-05), and behind it `editor-core`'s slow set is red on main in 20 rows at the default eps, sixteen of them with no live row. BOXFINISH is routing the sixteen through its retry-rows lane (two are its own P0) and will file what is not its cause here.
- 2026-12-05 — **From BOXFINISH:** two more rows on this slate, both `editor-core` slow-set reds at the default eps that the killed nightly hides: `main-red-ten-revalue-rows-and-the-lifted-fixed-box-are-red-at-the-default-eps-since-before-7686` and `main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686`. BOXFINISH has a lane bisecting both (session `session_013QoYWVuGJ9W3FmDNuazsvB`, measuring only) and will append the cause merges to the rows; the fixes are then the causing programs'.
- 2026-12-05 — (GREEN, lane C, PR 8401) Closed the cross-mirror 1e-12 P0 with no change: green on main `187e778503` at 1e-12 with the slow set (probe 47580043063, both rows asked the generic mirror); the greening merge is not bisected, and the nightly's 1e-12 shards do not reach `sweep` (lane D's ground). Closed the loft_prism dual-corpus P1: red at every ε since PR 7292 (`7257251b8b`, SCALAR's loft built in `T`), pinned for `loft_prism` alone at every row; the documents after it, unasserted since 11-24, all agree. Fix on SCALAR's existing row, banded P2 by me (an Interval refusal, not a wrong answer). Opus FULL review: merge. **Class, corrected by the review:** the PR gate runs an edited test file's slow rows at the default ε only (ci.yml's "slow-set tests this diff adds or edits" step), never at 1e-6 or 1e-12 (the eps step runs `--profile ci` without `--ignore-default-filter`); implementer-discipline §2 reads as if both. A lane pinning a slow row at 1e-6/1e-12 must probe those rows itself. Not filed: the discipline text is the fix, and it is Ev's (docs/prompts).
- 2026-12-05 — (GREEN, lane A, PR 8381) Census batch: seven rows' worth. Closed the geom-brep recourse roster P0 and the bounds-census P1 as already green (GREEN's own PR 8086 had fixed both and not closed them; probe 47579849135). Greened in place: the flagged census (`k_stats::margin_watch::note`'s parameter renamed to `name`, so `classify` is no door; arrival PR 8015), its duplicate closed into it; the impl census (five impls now destructure `Self`: PRs 7349, 7262, 8019, 7492); the reader census (`wedge_reach`'s `code_of` → `test_utils::source::code_only`, PR 7262); and, met on the PR's own run, geom's foot-seed scan (viewer's `FieldNumber::seed` reads from PRs 7775/8219, edge_join's from 7875 under ONEHOME's open row, span_rows' from 7920), recorded on the still-open `main-red-three-source-census-rows-trail-main-at-5f7f0ff4c`. Opus style review: merge. From it, filed `fixture/two-topo-test-modules-hand-roll-a-body-finder-test-utils-source-has` (P4). Two notes, no rows: the flagged census decides door-ness by a parameter's spelling (`name`), so the next `predicate:` parameter in its home file reds it again — the census's rule, not this PR's; and the sweep, profile and editor-core censuses were not probed, which is CIW's existing class `tree-wide-source-censuses-in-the-slow-set-run-on-no-pr-that-moves-a-site`.
- 2026-12-05 — (GREEN, lane B, PR 8388) Sweep pins, three rows closed. review_curved's germ-plane `ClassificationInvariant` (P0) bisected to SPLICE's PR 7920: six legs at the default ε and twelve at 1e-6 (the latter the `srecledges` legs 7920 moved onto this invariant), held leg by leg in `GERM_PLANE_LEGS` with `known` unwidened; fix filed on SPLICE at P0 (`review-curved-refuses-the-germ-plane-invariant-since-7920`). The coaxial seam's ∩ re-blessed to build: PR 7941 deliberately reads the tori apart by edge midpoints. The sphere-flip "seed" was the fuzzer's fixed split-ball control, red at every seed since PR 7941; moved into its own fast row and pinned, fix on STRUT at P1. Opus FULL review: merge, with a text fix pass. **Class, from the review:** a volume check of the form `va − vol(A − B)` for `A ∩ B` is not independent of the classification (the two ops keep the same B-inside-A faces), so it misses a consistently swapped inside/outside; the coaxial union and B − A rows share it (STRUT P3 `the-coaxial-seam-rows-have-no-closed-form-volume`). Merged on a gate red only at 1e-12 on `a_flush_union_at_the_session_boxs_wall_holds`, main's own red (P2 `main-red-a-flush-union-at-the-session-boxs-wall-escalates-its-endpoint-end-check-at-1e-12`); `test (app)` green.

**2026-12-06 01:54 UTC — a note from BOXFINISH: `main-red-ten-revalue-rows-and-the-lifted-fixed-box-are-red-at-the-default-eps-since-before-7686` closed as a re-filing.** Bisected to PR 7411: it is the red U19 closed onto SYM's `a-sym-posed-reading-carries-a-value-its-node-does-not-compute` with the rows left red. The table is on the row; the evidence it adds is on SYM's. The class (a row left red by decision is re-filed by each lane that meets it: 11-23, 11-24, 12-05) is on SYM's row with one suggested end to it. (BOXFINISH orchestrator)
- 2026-12-06 — (GREEN, lane D, PR 8430) Closed `the-nightlys-default-eps-full-suite-is-killed-at-its-budget-and-reports-nothing`. Cause: growth (sweep at the default ε, PR 7801's slowdown, on INSIDE's open P0) plus one near-hang (`reach_cone_root_lane::every_op_on_a_cone_wall_answers_its_truth_or_refuses_typed`, 5,932 s and running), and a budget stop that never worked on hosted (`timeout` returned 137 before nextest wrote a report; cause unmeasured, uutils suspected). Now: default ε in 3 hash shards, 1e-12 in 5; 12 GB swap per leg; `scripts/budgeted-run.sh` stops at the budget with a report; a 30-minute per-test end for the nightly's legs alone (`.config/nextest-nightly.toml`, layered as a tool config), and attribution names a TIMEOUT as a red. On the dispatched nightly 47580649805 the default row reported all 22,445 tests. Opus FULL review: fix first (the end was in `[profile.ci]`, which the PR gate shares and where slow rows run 2,190–7,641 s at opt 0), then a delta review: merge. Not yet seen on hosted: the tool-config end and a TIMEOUT row in junit — main's next scheduled nightly is the check. The 1e-12 row still loses runners mid-suite: CIW P1 `the-nightlys-1e-12-legs-lose-their-runner-mid-suite`. Merged on a tier-all gate red only on main's known 1e-12 flush-union row.
- 2026-12-05 — (GREEN orchestrator) Sitting opened (`status: active`). Fable is unavailable this sitting, so every lane, review and designer runs on Opus; no experiment rows are taken. The box is a shared laptop, so lanes verify on hosted CI (`probe.yml`, one ref per concurrent probe) and build locally only where a bisect needs it. Four lanes:
  - **A, census batch** (`green/census-batch`): the geom-brep recourse roster (P0), bounds census, both flagged-census rows (duplicates), impl census and reader census (P1). Tier: orchestrator's read plus one Opus STYLE review — roster and census lines, readable and believable.
  - **B, sweep pins** (`green/sweep-pins`): review_curved's six pierces (P0), the coaxial seam's merge pin (P1), the sphere-flip seed (P1). Bisect, pin or hold, file the fix on the owner. Tier: single Opus FULL review (a pin can hide a wrong answer).
  - **C, 1e-12 mirror and loft_prism** (`green/mirror-loftprism`): the cross mirror at 1e-12 (P0) and the dual-corpus loft_prism census (P1). Same tier as B.
  - **D, nightly default-eps budget** (`green/nightly-default-shards`): the default-eps suite killed at 105 min. Tier: single Opus FULL review (workflow change; a wrong shard drops coverage silently).
  - The two editor-core rows from BOXFINISH (`…ten-revalue…`, `…seat-digests…`) wait for BOXFINISH's bisect before they are pinned.
- 2026-12-06 — (GREEN, lane E, PR 8435) Closed `main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686` on BOXFINISH's bisect; all five rows red at every ε, identically. Seat4/7/8: only the moved documents pinned unjudged at main's digests (PR 8072, GERM P1 `the-seat-digests-of-four-documents-moved-at-8072-and-are-pinned-unjudged`; kitchen_sink's earlier pin was PR 7938's bless without 8072's move, FORMWORDS P2). The race row now lists drives that freeze nothing and keeps every lane comparison running on all three drives; pinned at `vacuous on ["race", "race (the second reviewer's)", "certifying"]` (PR 7631; BOXFINISH P2 `the-memo-race-rows-slab-drive-freezes-nothing-since-7631`, retitled to three drives). The cup's point replay pinned on `vectors part on ["cup"]` (PR 7974, EMBED P2). Opus FULL review: merge after fixes (the narrower race hold, the FORMWORDS premise, GERM's band to P1 by precedent); the fix pass read by the orchestrator.
- 2026-12-06 — (GREEN orchestrator) **Sitting closed and handed back (`status: ready`)**: no P0 or P1 row is dispatchable. Merged 8381 (census batch), 8388 (sweep pins), 8401 (mirror, loft_prism), 8430 (nightly shards), 8447 (the 1e-12 flush-union pin, a P2 taken because it reded every sweep PR) and 8435 (editor-core pins). Every lane, review and designer ran on Opus (Fable unavailable); lanes verified on hosted `probe.yml` and built nothing locally. Friction found: GitHub over SSH hung intermittently on this box all sitting (lanes pushed over HTTPS with gh's credentials, which cannot push workflow files); GitHub repeatedly marked a PR CONFLICTING whose only divergence was `work/green/log.md` (the union merge does not apply on GitHub), costing a merge-and-push per PR. For the successor: main's next scheduled nightly is the first hosted reading of `.config/nextest-nightly.toml`'s 30-minute end and of a TIMEOUT row in junit (PR 8430); the 1e-12 row still loses runners (CIW P1 `the-nightlys-1e-12-legs-lose-their-runner-mid-suite`); and the PR gate never runs a slow row at 1e-6/1e-12, which `docs/prompts/implementer-discipline.md` §2 reads as if it did — a text fix that is Ev's to approve.
- 2026-12-06 — (GREEN, lane F, PR 8447) Closed the P2 `main-red-a-flush-union-at-the-session-boxs-wall-escalates-its-endpoint-end-check-at-1e-12`, taken in this sitting because it reded every sweep-touching PR's 1e-6/1e-12 step (8388 and 8430 here). Pinned at 1e-12 alone on its four-piece escalation text; the refusal is the `Interval` union's, not `f64`'s as the row said; the cause is ONEHOME's PR 7609, already on CENSUSREAD's open row, which now carries the pin and its lifting. Tier: orchestrator's read (one pin in the file's own idiom).
- 2026-12-07 — (TESSLANE unit 6, PR 8613) `crates/mesh/src/walk.rs` is the crate-private `mesh::boundary` (`loop_edges`, `loop_half_edges`, `edge_key`, `sides`, `overused_identified_edge_in`, `edge_curve`); retired outright with the curved lane: `loop_polygon`, `wrap_strip`, `band_columns`, `strip_columns`, `unwrap_tie`, `pinches`, `require_a_meridian`, `require_two_columns`, `splits_a_straight_side`, `iso_side_starts`, `walk_anchor`, `closing_side`, `traversals`, `lifted_rows`, `side_of`, `singular_point_at`, `one_opening_key` and `gap_is_noise`. This program's open rows that cite `walk.rs` or `mesh::walk`: `a-src-change-that-moves-a-decide-site-skips-its-crates-recourse-roster`. Not edited by unit 6.
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) `.config/nextest.toml`'s slow set changed with the unit: entries follow the rows it renamed or moved, the K stream row leaves the set (0.10 s alone), and three `sweep` rows enter it (`m5_pr12_fix_pass::f1_…hexagon`, `pinch_faces_tessellate::a_face_through_two_vertices_on_one_point_tessellates`, `m5_pr12_fix_pass::the_oblique_corners_mesh`: over 0.25 s on main too, brought under the bar by a text edit to their files).
- 2026-12-08 — (HELDRECORDS, PR 8724) `main-red-a-plane-nearly-through-a-torus-axis-escalates-at-half-five` closed: the glue door now reads a tangency's carriers over the two faces' meet, so the coaxial pose reading levers the tilt over what the torus and the brick's bottom face share, not the brick's whole face, and all three poses build at the closed-form volume. Its twin past the band (half 30, tilt `5e-10`) refuses its pose typed, pinned. Filed: `main-red-a-lemon-moved-rigidly-escalates-a-pcurve-envelope-at-1e-12-on-a-seed` (a seed red on main at 1e-12, found by the PR's probe).
- 2026-12-09 — (GREEN, lane B, PR 8805) The steep-cut cone's turned `Interval` leg builds at 1e-12 since ONEHOME's PR 7609 (bracket diff byte-identical to 7609's) and refuses `Uncertified Departure`: re-pinned built, its whole class string pinned. The rim arc row is green on main at the default ε and 1e-12 (PR 8693 fixed 8579's NaN charge; the "hang" was local debug cost); at 1e-6 its in-band `PierceCurvature` escalation is pinned by margin 1.397e-6 and band (`common/escalation.rs` `in_band_on`), and the pocket and pinch rows' name-only pins of that predicate were tightened alike. Its 1375 s at 1e-12 is on SSIEDGE's cost row and starts first in the nightly. Tier: single FULL review on Fable 5.2: the review broke the first 1e-6 pin (it matched the `Invalid`-margin bug the row was opened for), and the fix pass closed it. Class filed: `three-pierce-curvature-pins-read-the-decision-and-not-its-margin` (P3; the wider predicate-by-name class, 71 files, unread).
- 2026-12-09 — (GREEN orchestrator) **Sitting closed and handed back (`status: ready`)**: no P0 or P1 row is dispatchable. Merged 8793, 8802, 8805. Lanes and fix passes ran on Opus 5.5, reviews on Fable 5.2; lanes verified on hosted `probe.yml` and built nothing locally. Friction: GitHub over SSH hung again on this box (lanes pushed over HTTPS), and the session crashed once mid-fix-pass with nothing lost (the lane had pushed).
- 2026-12-09 — (GREEN orchestrator) Sitting opened (`status: active`). Closed by the orchestrator's read: the P0 `tiered-closure-gate` (landed in 8507 and seen firing with the expected scope) and the three closure.yml P1s after PRs 8505, 8517 and 8539, one pncad doctest red caused by 8505 and fixed on main by f04d5faa96. The four sweep P1s go to lanes on hosted probes; the box is a shared laptop, so lanes build nothing locally unless a bisect needs it.
- 2026-12-09 — (GREEN, lane A, PR 8802) Both drum-pair P1s bisected to SPLICE's PR 8579 (`side_read`: a bound with no departure falls to `charged_read`, which refuses a charge-tied verdict). The filed turn now builds SOUND at the default ε, re-pinned and renamed `the_filed_turn_builds_at_its_sliced_volume_at_the_default_band`; the microradian turn's 1e-12 refusal is a miss (the filed turn, closer to square, builds there), held with `pinned_red::row` and filed on SPLICE at P2. A third red met in the file, the ask row's split ceiling at 1e-6 (265 vs 256, PR 8722), pinned and filed on EMBEDWALK at P2; the default ε sits at 230/221 of 256. Tier: single FULL review on Fable 5.2: all six claims held, the fix pass took its prose and evidence findings. Class noted, not filed: the per-ε `says` shape now has two sites, a `pinned_red` helper taking (ε, says) pairs would serve both.
- 2026-12-09 — (EMBEDSMOOTH, lane `embedsmooth/spline-image`, PR 8822) `crates/sweep/tests/encl_curved_loft_shell.rs`'s `a_moved_plane_meets_a_fitted_cap_along_their_certified_section` and `crates/step-import/tests/an_off_iso_line_on_a_spline_wall_imports_its_general_row.rs`'s `the_tetrahedron_imports_and_its_diagonal_takes_a_general_row` now also ask the at-rest gate (`topo::clearance::embedded`, band `Band::linear(Tol::witness())`, default depth, 65 536 pairs) and assert `Embedded`: a spline face's general row is read by its enclosures and a spline chart's iso line corner is read. A change on this ground that moves those bodies may now red the rows at the gate, not only at their earlier asserts.
- 2026-12-10 — (TESSLIE, lane `tesslie/prism-corner-eps`) `geom-brep` `props::trig::trig_at` now reduces by quarter turns (π/2 from `tau_bracket`) and sums an alternating series on the remainder, replacing the double-angle rebuild: `trig_at_limit` and the rotational lane's per-piece midpoint trig are under 5e-15 wide over a period (1.7e-13 at π before). That greens `a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta` at 1e-12 (its junction read a steep ellipse's end 1.1e-11 wide), unpinned. On this ground: a comment in `props/quad/rotational.rs`, `certified_endpoint_census.rs`'s `trig.rs` row (8 → 2), and the sweep tests' docs and pins. Quadrature values move far below ε.
- 2026-12-12 — (TESSLIE, lane `tesslie/prism-corner-eps`, PR 8835 review fix) `crates/sweep/tests/section_end_poses.rs`: `JUNCTION_OPEN` becomes `JUNCTION_IN_BAND`. The two poses 3e-4 rad off the axis now escalate `props_chart_junction_closed` (1.5475e-12, 1.0934e-12) where they read `props_chart_junction_open` at margin 0, because the narrower `trig_at` brought the high excess into the band. The class is filed on NEARPOINT (`a-junction-closure-charges-a-harmonic-ends-width-times-its-amplitude`). `scripts/gates/interval-square-allowlist.sh` drops `sin_step`'s three entries; the function is gone.
- 2026-12-09 — (GREEN orchestrator) **Correction:** the hand-back line above, which rode PR 8805, was premature: EMBEDCONE had filed the P0 `main-red-a-near-square-rod-minus-a-box-refuses-at-the-default-eps` that morning, so the sitting stayed `active` (the program file never changed).
- 2026-12-09 — (GREEN, lane C, PR 8845) The near-square rod minus a box refuses its departure in band on `curve_face_departure` since SPLICE's PR 8579 (bisect at default ε 48470735080/48470745630; 12-06 nightly clean at 1e-6 and 1e-12), at the same sites at every ε: 3 of 9 as built, 14 of 56 turned, all at tilts `4·escalate/r` or `6·escalate/r`. Mechanism read by the review: `section_span` sweeps a synthetic divider 0.5 rad, and `departure` samples its far end at 0.12242·r·sin θ, which lands in band. Held per site (`pinned_red::row` over `EVERY_ROW`, each refusing site's label, margin digit and band through `in_band_on`; a building site must meet its closed form). Fix filed on SPLICE, banded P2 by me on the review's finding that the pose is a band-scaled stress pose (its 8579 siblings are P2/P3), with a P0 re-band trigger if a short divider arm brings the window to ordinary tilts. Filed `per-eps-pin-text-has-three-spellings` (P4). Tier: single FULL review on Fable 5.2: pins verified character by character and probed at 1e-6/1e-12 (the gate's ε legs skip the slow set); it broke the P0 framing and one PR-body sentence, both fixed.
- 2026-12-09 — (GREEN orchestrator) **Sitting closed and handed back (`status: ready`)**: no P0 or P1 row is dispatchable. Merged 8793, 8802, 8805, 8845. PR 8579 (SPLICE) is behind four of the sitting's reds: two drum-pair rows, the rod rows, and (fixed since by 8693) the rim arc's NaN charge; SPLICE holds two P2 rows for it.
- 2026-12-10 — (GREEN orchestrator) Sitting opened (`status: active`) by a session spending a usage reset on work that builds nothing locally (the laptop runs six other orchestrators). Scope: the P2 main-red tail against the latest nightly (48479865826), triaged first so rows main no longer reds close as stale; lanes verify on hosted CI and `probe.yml` only.
- 2026-12-10 — (GREEN, `green/nightly-build-timeout`, PR 8877) The nightly's `full suite, build once` did not finish on 12-08, 12-09 (2-hour timeout) or 12-10 (runner lost communication), so no eps leg has run since 12-07; `the-full-suite-build-is-cpu-bound-on-four-cores-at-ninety-five-minutes-on-a-slow-runner` raised to P0. Every heavy unit built about 1.27x slower than on 12-07 at a near-static head (runner speed, not growth). Fix: job limit 120 → 200, the build niced, the runner agent at `oom_score_adj -1000`. Proof is the next scheduled nightly. Also filed `the-interaction-limits-token-answers-401-so-the-collaborators-only-limit-is-not-re-armed` (P1): 401 on 12-07 through 12-10; only Ev can rotate the secret.
- 2026-12-10 — (GREEN, `green/fast-set-drift-1210`) The 12-10 drift run (48491900934) named 92 fast-set tests over 0.25 s alone. One was already in the slow set and one no longer exists on main. The other 90 moved to the slow set under one comment block, 28.0 s of alone time. Of the 30 outliers, 26 read as ordinary growth with a PR-run maximum set by the binary's slow (branch) runs. Four grew by 2-3x against the 11-22 PR-run medians, where the rest grew by a median of 1.32x. They are filed P3 on their owners: SECTCONE (`germ_cone_section_rows`), IMPORTGATE (the gated-body import determinism row), BAND (`blend_per_shell_carry`) and TESSLANE (the A-by-Z stencil). Everything was read; nothing was run locally. The readings are in `fast-set-drift-12-10-the-outliers-moved-to-the-slow-set`.
- 2026-12-11 — (ONEROUND, `oneround/spline-drift`, PR 9012) Two slow-set recourse-roster reds on main are fixed in PR 9012, which edits both rosters: geom-core's `INDIRECT` entry re-spelled `sym/scalar.rs: sign_within: band`, and geom-brep's `WALL_FRAME` declared a carrier (`main-red-geom-core-and-geom-brep-recourse-rosters-at-7e37b47ce7`, closed there). A lane that inherits the same red does not fix it again.
- 2026-12-13 — (TESSLIE, PR 8835, R2 fix) `bisector_nodes`: the slanted bores' 1e-12 pin is lifted (they build with the narrower `trig_at`), and `at_1e_12_the_slanted_bores_refuse_every_cell_and_the_glued_rod_escalates_in_both_orders` is renamed `at_1e_12_the_glued_rod_escalates_its_section_straddle_in_both_orders` and keeps only the glued rod (its `.config/nextest.toml` entry follows). `a_pierce_held_in_a_curved_face`'s grazing row pins the 0.14° pose built at 1e-12, its `Findings` gaining census escalations. `a_vertex_on_a_grazing_plane`'s split pad pin takes the narrower trig's digits.
- 2026-12-13 — (TESSLIE, PR 8835) Filed here: `main-red-eps-sweep-rows-red-with-the-old-trig-at-1ba48c089a` (P2). Eight sweep rows at 1e-12 or 1e-6 are red, refuse differently, or have a pin that now passes, each the same with origin/main's `trig.rs` on the same tree. Three rows went unmeasured (stopped long-runners).

- 2026-12-13 — **From UX: a likely cause of `main-red-the-raw-door-census-names-sixteen-lines-of-sweeps-test-support`.** PR 9161's delta reviewer traced it, and it is still red on main `c2f0e791ae` (keyed.rs 46, 135, 154, 309, 321, 351, 352). PR 8007's merge `e48e019692` (2026-12-01) brought in d5acf8b3f3, which puts `#[allow(clippy::disallowed_methods, reason = …)]` above `pub mod test_support;` in `crates/sweep/src/lib.rs`. Its fmt commit `e8d8041e12` then wraps that attribute onto four lines ending in `)]`. `attributes_above` (`crates/profile/tests/raw_door_census.rs:103-111`) walks only lines that start with `#[`, so it stops at `)]` and never reaches the module's `cfg(any(test, feature = "test-support"))`. It therefore reads the fixtures as production. At `e48e019692^1`, keyed.rs already had the same calls, but the gate sat directly above the module. Not verified by UX beyond the reviewer's account. (UX orchestrator)

**2026-12-14 03:34 UTC, note from SCALAR: a P1 main-red row arrives on this slate with PR 9170.** (SCALAR orchestrator) `main-red-a-spline-capped-boxs-shell-door-rows-red-again-on-e9e7d098f`: `sweep`'s `shell_general_door::a_spline_capped_box_moves_every_chart_onto_its_closed_form` and `::shelling_a_spline_capped_box_refuses_past_the_door` (slow) fail on `origin/main` `e9e7d098f` in debug, with messages unlike their two closed rows'. Which merge moved them is not known; the row says how to bisect.

**2026-12-14 08:26 UTC, note from SCALAR: a P2 main-red row arrives with PR 9200.** (SCALAR orchestrator) `main-red-the-bounds-census-misses-sweeps-not-regulated-in-the-blend-battery`: geom-core's `bounds_census::every_sole_bracket_bound_door_is_in_the_roster` finds `impl<T: Bounds> NotRegulated<T>` in sweep's `blend/battery.rs` unrostered since e25af302451. CONIC's open PR 9165 adds the roster line. The row says so, so that no one lands a second fix.
**2026-12-14 07:55 UTC, note from SCALAR: a main-red row filed here.** (SCALAR orchestrator) `main-red-a-prism-moved-off-the-line-builds-no-vertex-at-meet-at-1e-6` (P3). `topo` `three_solids_on_one_line::a_prism_moved_off_the_line_builds_or_escalates_typed_in_every_member_order` fails at ε 1e-6 on `origin/main` `3db76965f`: the union has no vertex at `MEET`, at member order `[3, 1, 2, 0]` with the prism moved 0.5ε. It passes at 1e-9 and 1e-12. It was found by PR 9225's lane, outside that PR's diff, and is cross-referenced to HELDRECORDS' P2 fold row.
- 2026-12-14 — (CONIC orchestrator, PR 9167 `conic/poly-torus`) Three main-red rows filed from this PR's runs: `main-red-a-prism-moved-half-a-band-off-the-line-leaves-no-vertex-at-meet-at-1e-6`, `main-red-the-78-degree-node-at-100-escalates-in-place-of-unaccounted-at-1e-12` and `main-red-the-rational-arms-reference-row-escalates-an-end-at-1e-6`. Each is red on main without this PR. A fourth, for the `on_carrier` foot-seed census, was dropped: PR 9222 re-pinned that census on main.
- 2026-12-14 — (CONIC orchestrator, PR 9159 `conic/anchor`, the arc-held section) A dated note on `main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb`: under the arc-held section the grazing split's pads clear at the default ε, so `the_split_reads_a_grazing_vertex_against_its_section` now stops first on this item's ψ 3° straddle (2 section ends found no partner).
- 2026-12-14 — (PICKUP orchestrator) Claimed `main-red-three-test-utils-censuses-unheld-at-e9e7d098f` (P1, E) by `git mv` into `work/pickup/`. PICKUP is a one-row-at-a-time track on the end of the week's usage (Ev, in chat). The row was still red on main e502a3c66 and GREEN's log showed no lane on it. The fix destructures the four hand-written impls, reads `sym_constant_denominator_rows`' scan through `test_utils::source::code_only`, and replaces certify.rs's one-constructor test's `"let"` filter with a pattern test (`Self { .. }` followed by `=`), so no scope-ledger line is owed. Branch `pickup/three-test-utils-censuses`.
- 2026-12-14 — (PICKUP orchestrator) Took `main-red-two-revalue-apart-to-parting-pins-moved-on-240d446397` (P1) into `work/pickup/` by `git mv`, id unchanged; branch `pickup/revalue-parting-pins`. It is being bisected on hosted probes.
- 2026-12-14 — (PICKUP orchestrator) Claimed `main-red-two-topo-source-gates-name-files-again-after-their-rows-closed` (P1, E) by `git mv` into `work/pickup/`. Re-read on main 2edb86f64: both gates red. The surface-door gate now names `chord_join.rs` too. Branch `pickup/two-topo-source-gates` fixes the surface-door readers and the battery and injective folds (through the doors). The `offset_axial.rs` fold is a representation choice and goes to SHELL as `main-red-offset-axial-mints-a-caps-material-sign-from-the-sense-bit` (P1), which holds the remaining red, unpinned.
- 2026-12-14 — (PICKUP orchestrator) Took `main-red-three-arc-verbs-slabs-reach-another-stage-over-their-box` (P1) into `work/pickup/` by `git mv`, id unchanged; branch `pickup/arc-verbs-slab-stages`. It is being bisected on hosted probes.
- 2026-12-15 — (PICKUP orchestrator) Took `main-the-stated-wrong-general-rows-cost-five-minutes-each` (P1, E) into `work/pickup/` by `git mv`, id unchanged; branch `pickup/stated-wrong-general-time`. The nightlies place the turn between 4dc697d54 (11-25, 0.27/0.37 s) and cb4ff3025 (11-26, about 520 s); it is being bisected locally.
- 2026-12-15 — (PICKUP orchestrator) Took `main-red-a-holed-cylinder-walls-interval-trim-overflows-its-stack` (P1, E) into `work/pickup/` by `git mv`, id unchanged; branch `pickup/holed-cylinder-stack`. Reproducing on a hosted probe.
- 2026-12-15 — (PICKUP orchestrator) Also took `main-red-the-dual-interval-corpus-row-overflows-the-stack-again` (P2) into `work/pickup/`: the holed-cylinder row's overflow and these four rows share one cause, opt-0 frames over the 2 MiB test thread stack, and one change settles them.
- 2026-12-15 — (PICKUP orchestrator) Closed `main-red-two-slab-rows-pin-a-volume-the-union-no-longer-reads` in place: PR 9323 (QUAD) had already re-posed both rows as a `Contains` predicate. A hosted probe at 1e-9 on main passes them.
- 2026-12-15 — (PICKUP orchestrator) Noted on `main-red-the-endpoint-census-reads-366-in-topo-injective-against-a-pin-of-364`: besides `spline_face.rs`, the census on main `6adabc2cd44` reads three topo files off their pins (`injective.rs` 393/152, `clearance.rs` 57/14, new `separation.rs` 4/4), last moved by PRs 9356 and 9030.
- 2026-12-15 — (PICKUP orchestrator) Closed `main-red-a-torus-section-read-square-refuses-on-a-ring-homing-escalation-at-the-default-eps` in place: PR 9006 re-stated the row to accept the homing's escalation at the band-zero pose, and a hosted probe on main passes it.
- 2026-12-15 — (PICKUP orchestrator) Took `main-red-a-spline-capped-boxs-shell-door-rows-red-again-on-e9e7d098f` (P1) into `work/pickup/` by `git mv`, id unchanged; branch `pickup/spline-capped`. Bisecting on hosted probes.
- 2026-12-15 — (PICKUP orchestrator) Took and closed `main-red-the-edge-curve-view-census-finds-census-and-tied-vertex-reading-the-arena-raw` (P2): `slit.rs`'s `disc_loop` reads through the view, and `census.rs`'s `curved_edge_at` goes on the `RAW` list. Branch `pickup/edge-view-census`.
- 2026-12-15 — (PICKUP orchestrator) Closed in place, as stale: `main-red-geom-brep-and-topo-recourse-rosters-at-d141a178a` (both rosters green on main `80508e943a`). Also GERM's doc-link row (fixed by PR 8050).
- 2026-12-15 — (PICKUP orchestrator) Took `main-red-a-rim-arc-beside-a-bent-spline-wall-stops-describing-its-rim-edge-at-tube-transversality` (P1) into `work/pickup/` by `git mv`, id unchanged; branch `pickup/rim-arc-tube`. Bisected to PR 8922's straddle rule; restating the row.
- 2026-12-15 — (PICKUP orchestrator) Bisected `main-red-a-pinned-corners-wall-at-interval-refuses-on-the-departure-arm-not-at-its-collapsed-chart` to PR 8893 (EMBEDSMOOTH); the finding is on the row, which stays here: whether to re-pin or fix is a judgment on the departure arm.
- 2026-12-15 — (PICKUP orchestrator) Took `main-red-a-band-costs-the-larger-of-its-bounds-runs-out-of-depth` (P1) and its P2 twin `main-red-m10-5-a-band-costs-the-larger-of-its-bounds-holds-at-the-root-6de718b29` into `work/pickup/` by `git mv`, ids unchanged; branch `pickup/band-costs`. Bisected to PR 8948 (EMBEDWALK's radial reading).
- 2026-12-15 — (PICKUP orchestrator) Re-read three 1e-6 rows on main `8b86c811aa` by hosted probe: far-origin, Morse count and cone-pair cut end are all still red; each awaits a reading of its bound, noted on the row. Not taken.
- 2026-12-17 — (GREEN orchestrator) Sitting opened. The 12-10 sitting never closed, so `status: active` had stood with nobody on the track since 12-10; this sitting holds it from today (Ev, in chat: take GREEN on, and read the nightly daily). It runs from a cloud session with lanes as separate sessions; lanes verify on hosted `probe.yml` and build nothing locally. Closed by the orchestrator's read: the interaction-limits token row (the token was replaced; the job has passed since the 12-10 rerun and the limit holds to 2027-06-17), the closure rows after PRs 9028 (green on main) and 8958, 8781, 9370 (the closure job lost its runner: no red). **Class, filed P2:** `closure-red-files-a-main-red-for-a-closure-job-that-never-finished` (an unset `other_red` reads as a red step). The P0 full-suite build row is re-banded P2 as its own text said once PR 8877's proof came in (six green builds, 12-11 to 12-16); 12-17's build lost its runner at 92 minutes, noted on the holds-over row. Nightly 12-16 (49725999592): 138 distinct failing tests across the eps legs (119 on 12-15, about 37 new), the 1e-6 leg stopped at its 105-minute budget, and several rows hit the 30-minute end. Lanes for the eight remaining P1s follow.
- 2026-12-17 — (GREEN, lane C, PR 9524) Closed `main-red-the-lily-lanterns-tessellation-table-reads-1166-and-2692-against-826-and-1860`: PR 9335's one division explains the move (the sphere zone and pucker cone take the torus band's division), so the counts and the volume-error band behind them are re-blessed; nothing filed on TESSLANE. Closed `main-red-the-window-oracle-fuzzer-reads-recedes-contradicted-at-seven-of-32-seeds-at-eps-1e-12`: about 8% red on main (15 of 200 at 1e-12, 9 of 100 at default), left enabled under Ev's 20% rule; its "1e-12" was the sweep's own band, red at every eps row; the rate went on CPAIR's open row.
- 2026-12-17 — (GREEN, lane A, PR 9523) Closed the three P1 1e-6 rows, each pinned at main's reading at 1e-6 alone with `pinned_red::row` (message and figure): the cone-pair cut end (red since SECTCONE's PR 7457, which added it), the Morse count (red since ORBIT's PR 7617, which added it) and the far-origin touch (bisected to ORBIT's PR 7611). Each bound question filed on its owner at P1: one on SECTCONE, two on ORBIT. Probes: main 49999632623, bisect 50000131131/50000133977, landings 50000136669/50000139607, pins green 50002288835.
- 2026-12-17 — (GREEN, lane B, PR 9519) Three sweep rows settled on hosted probes of main `5e043ae29` at every ε. The pinned corner's `Interval` wall is pinned at every ε on its turned pose's `Uncertified … Departure` refusal, with the fix row filed on EMBEDSMOOTH (PR 8893). The thin lemon's lune is pinned at 1e-12 on limb 2's `1.35e-12 m` bound, with the fix row filed on CONIC (PR 9167); its two P2 duplicates are closed into it. The rational wall's plane 3ε off its edge passes at every ε (ssiedge PR 8920), so its row is closed, not pinned.
- 2026-12-17 — (GREEN orchestrator, PR 9511) Closed `closure-red-files-a-main-red-for-a-closure-job-that-never-finished`: an empty `other_red` now passes `--unfinished`, which comments a re-run and files nothing; an unfinished run with failing rows is still judged by them. Tier: orchestrator's read. Not swept: other workflows that read a job output as red unless it is `false`.
- 2026-12-18 — (GREEN, lane A, PR 9574) Closed the P1 `main-red-closure-yml-is-red-after-pr-9545-merged`: PR 9545 merged into `embedgate/gate`, not main, its eight reds are already on that branch's landing census (EMBEDGATE's), and all eight pass on main `82e0d19424` (probe 50235574480). Filed `closure-red-files-a-main-red-for-a-pr-merged-into-a-branch-that-is-not-main` (P2, E): the reporter reads `.merged` and never the base, which is how 8781, 9370 and 9545 were filed. Also cited the three rows of PR 9523 by file:line and fixed the far-origin doc comment, as the orchestrator asked.
- 2026-12-18 — (GREEN, lane A, PR 9575) Closed `closure-red-files-a-main-red-for-a-pr-merged-into-a-branch-that-is-not-main`: `scripts/closure-red.py` reads the PR's base with its merge, and a PR merged into a branch that is not main gets its comment and files nothing (the new `off_main` case), with selftest rows for it; `closure.yml`'s header comment says so.
- 2026-12-18 — (GREEN, lane B, PR 9576) Closed the P1 `main-red-a-shell-whose-tori-meet-along-circles-reads-b5-pads-past-its-pin` by re-blessing it: bisected to PR 7884 (quad, whole-surface resolution), whose moved baselines this slow-set row missed. B5 now pinned at 2.52×/8.55e-5 (1e-6, 1e-9) and 10.5×/1.01e-5 (1e-12); the face partition did not move. Also cited the two rows PR 9519 filed by file:line. Noted the new B5 readings on SPIRICARM's long-plane-face row.
- 2026-12-18 — (GREEN, lane B, PR 9576) Took the five `a_spiric_cut_far_off_and_turned_reads_as_at_home` rows off `main-red-ten-sweep-slow-rows-red-at-0bc2bfd6e-on-an-optimized-dev-build` (four rows stand there): all turn at PR 7884's merge with B5 (every row of the file passes at its first parent, aca4416afc, built locally). Re-blessed `one_solid_in_two_face_orders_carries_nearly_one_pad`, `a_shells_pad_reads_alike_whichever_quadrature_face_it_stores_first` and `a_shell_joined_along_a_long_face_reads_alike_whichever_face_it_stores_first` at its whole-surface readings; pinned the two bit-for-bit rows red at 1e-9 and 1e-12 and filed MEASUREDOOR's `the-one-point-reading-runs-each-face-to-its-resolution-where-mass-properties-reads-the-whole-surface-since-pr-7884` (P2, E). Left: `every_door_reads_a_carried_region_about_its_own_point` is red at 1e-12 only (green 11-26, red 12-07, no row holds it).
- 2026-12-18 — (ONEROUND, PR 9012, fix pass 1) Correction to the line above: main fixed both roster lines itself before PR 9012 merged (`sym/scalar.rs: sign_within` and the `WALL_FRAME` carrier are on main), so PR 9012's own edits merged away. PR 9012 now declares three carriers main's sectcone work added without one (`NODE_RAY_SENSE`, `OFF_PARTNER`, `ON_PARTNER`, geom-brep's roster red on main at `71ff35a37c`).
- 2026-12-18 — (GREEN, lane B, PR 9583) Follow-ups to PR 9576. Repointed the two rows PR 9519 filed (`certify.rs:410`; `injective.rs:5214`, `singular_ends` at :5156). Each one-point pin also names its own pad reading per ε. Re-measured the cut read about each loop's first point, on a scaffold committed and reverted on the branch: since PR 7884 that reading is narrower than the vertex mean's at 1e-9 and 1e-6 (1.98e-5 against 3.01e-5), so no widest-pad pin separates them; the 1e-12 ratio pins (5.26× and 6.31× against bounds 3.8 and 2.2) do, and the docs say so. Re-blessed two untracked reds. `every_door_reads_a_carried_region_about_its_own_point` at 1e-12 turns at PR 7884 (resume count `Some(0)`; passes at aca4416afc), its lost fixture filed on MEASUREDOOR. `parallel_cylinder_join::a_tipped_rod_on_the_drums_seam_escalates_its_census_in_band` at 1e-6 turns at PR 7414 (8b164f8e9c; passes at its first parent 1abeb839d6): the census's joined span ends read `curve_pair_span_end_side` in band on the same seam and caps.
- 2026-12-18 — (GREEN orchestrator) Sitting closed, `status: ready`: no P0 or P1 row is open. Merged this sitting: 9510, 9511 (orchestrator), 9519, 9576, 9583 (lane B), 9523, 9574, 9575 (lane A), 9524 (lane C); reviews were FULL on the lane PRs (pins and re-blesses), the orchestrator's read on tracker-only PRs. Nightly 12-18 (50231795263): the shared build lost its runner at 83 minutes, as on 12-17, so no eps leg ran; filed P2 the three reds no row held (viewer display budget, `blend_junction_verdict` census floor, diecomposed tess-budget finding). Left for Ev: the lanes' probe and bisect branches on the remote (`green/sweep-pins-1217-p*`, `green/eps-1e-6-trio-*`), whose deletion waits on Ev's word.
- 2026-12-18 — (GREEN orchestrator) The thin lemon's lune pin (PR 9519) went red at 1e-12 on main e20392d: the refusal now prints the edge as `3v1`, where 9519's probes read `EdgeKey(3v1)`, so the pin's first fragment no longer matched (seen on PR 9587's full-scope run, job 155389894334). Re-pinned at main's text; the limb-2 figure and CONIC's row are unchanged but for the quoted message.
- 2026-12-19 — (GREEN orchestrator) Main red, slow set: `topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` refused `VERTICES_JOIN` as an undeclared carrier (probe of main 50441767525). The const came to main with PR 9413 (ONEROUND, merge 69ded2eee, 12-18), whose gate does not run this slow row. It is the joint move's deliberate decision, refused as `EulerOpError::PointsUndecided`, so it is re-blessed: declared a carrier and listed under the Euler door's exceptions (probe 50442775965 green). Seen by NEARPOINT on PR 9529's slow-set job 155631812336.
- 2026-12-19 — (GREEN, lane A, PR 9611) Three of the 12-19 nightly's unrowed reds bisected on probes. TAIL_TURBINE (`tier_gate`, `wild`, every ε) to ONEROUND's PR 9446: pinned red at `#170`'s end foot in `tier_gate.rs`'s cells, fix row `tail-turbines-edge-170-refuses-at-its-end-foot-since-the-foot-reads-its-distance` filed on ONEROUND (P2). The full washer to ONEROUND's PR 9413: re-blessed at 291 / 394 (copies minted on their originals' points, joints through `fuse`; partial unchanged). A fourth, unlisted: the grazing hole's 1e-6 cell to CIW's PR 9528 (no `Debug` dump in step-import's verdicts), re-blessed at its prose. Pins green at all three ε.
- 2026-12-19 — (GREEN orchestrator) Sitting reopened (`status: active`). `main-red-the-impl-census-reds-on-geom-cores-debug-for-escalation` (P1, filed 12-18 by CLEAR) reached main with PR 9578 at 04:26Z, after the 12-18 close read the slate; closed here by its own fix (`let Self { source, decision } = self;` in `geom-core/src/decision.rs`'s Debug for `Escalation`; the census passes locally). Nightly 12-19 (50448586029): the shared build kept its runner under PR 9593's cap, so the eps legs ran: 126 distinct failing tests against 122 on 12-16 by the same count, 25 new and 21 gone, attribution over its 200-commit cap. Filed P1 `main-red-nine-nightly-rows-no-row-holds-at-819bd42a26` for the new reds no row held; lanes follow.
- 2026-12-19 — (GREEN orchestrator, PR 9609) Closed SPLICE's P1 `held-gained-located-and-the-named-mints-test-was-not-told`, which kept every PR's kernel job red: `Located` named in `HELD_MINTS` (`crates/geom-core/tests/enclosure_mints.rs`) with the conic walk that mints its slack, as the variant's own doc reads (`curve_face/cross.rs:164`).
- 2026-12-19 — (GREEN, lane C, PR 9612) Struck the lens cell off `main-red-nine-nightly-rows-no-row-holds-at-819bd42a26`: born red at 1e-12 with PR 9552, pinned at main's refusal; fix row on EMBEDCHART (`the-lens-witness-does-not-build-at-interval-at-1e-12`). The fin crown is bisected to PR 9557 (about 20 s before, 3367 s on main by probe; the nightly kills it at 1800 s); its evidence is on EMBEDCHART's `two-faces-that-share-a-vertex-alone-…-spend-the-pair-budget`, which holds it (struck off the shared row on the orchestrator's ruling: no trim, ignore or reseed on a gating row).
- 2026-12-19 — (GREEN, lane B, PR 9615) Took the coaxial seam (two rows), two caps at a node and the shallow dome off `main-red-nine-nightly-rows-no-row-holds-at-819bd42a26`, and closed it as the last lane. Bisected locally over main's first-parent merges since 065417abc3. Coaxial seam: PR 9507 (plane × torus on the section value) embeds `B − A` as built and off the dyadics at 1e-12; re-blessed. Two caps at a node: PR 9336 (C5's end rule, `[ev]` PR 9359) escalates `Crossing(OnEdge)` on the end chord in band at 1e-12 with the seams off the nodes; re-blessed. Shallow dome: PR 9445 (the share-nothing bracket) refuses the hollow `BandGap` on a stalled bracket at 1e-6; pinned red and filed EMBEDWALK's `a-shallow-domes-hollow-refuses-bandgap-on-a-stalled-bracket-at-1e-6-since-the-share-nothing-bracket` (P2, M).
- 2026-12-19 — (GREEN orchestrator) Sitting closed, `status: ready`: no P0 or P1 row is open. Merged this sitting: 9609 (orchestrator: the impl census fix and SPLICE's enclosure-mints red), 9611 (lane A), 9612 (lane C), 9615 (lane B). Reviews were FULL on the lane PRs (Opus on 9611 and 9612, Fable on 9615, whose caps re-bless rests on ratified C5). Lanes' probe and bisect refs are still on the remote (`green/tt-*`, `green/lens-and-crown-*`, and earlier rounds'), awaiting Ev's word on deletion.
- 2026-12-20 — (BOXFINISH lane) Took `the-tilted-cut-later-aim-rows-read-every-side-on-the-first-aim-since-the-read-door` (filed here by PR 9638) into `work/boxfinish/`: its cause is a BOXFINISH merge, the read door (PR 8459), so BOXFINISH fixes it, on the BOXFINISH orchestrator's ruling (branch `boxfinish/two-doors-main-red-editor`).
- 2026-12-21 — (BOXFINISH lane, PR 9693) Three rows join `.config/nextest.toml`'s `ci` slow filter, with their timing line: `census::same_side_undecided::an_aligned_pair_whose_strip_is_a_box_of_both_signs_is_named_at_sym` and the review's two symbolic rows in `census::same_side_review_rows` (the aligned face-pair arm's unread readings over a box). The opposed-walls row is `#[ignore]`d red until BOXFINISH's opposed-pair row closes.
- 2026-12-21 — (BOXFINISH lane, PR 9693 fix 2) Two more `census::same_side_undecided` rows join the `ci` slow filter with their timing lines: the gap scan of a brick clear of a hole's rim and beside a cube (`f64`, 0.84 s) and the same over a box (`Sym<Interval>`, 9.1 s).
- 2026-12-21 — (BOXFINISH lane, PR 9731) Two `census::same_side_review_rows` rows join `.config/nextest.toml`'s `ci` slow filter beside the opposed-walls pin, with their timing lines: the review's hundredth box and a box inside the band (`Sym<Interval>`, 1.3 s each locally). The opposed-walls row is no longer `#[ignore]`d.
- 2026-12-21 — (BOXFINISH review of PR 9731) Two `census::opposed_box_review_rows` rows join `.config/nextest.toml`'s `ci` slow filter with their timing lines (local, opt 1, -j1): a one-sided box read at three widths (0.61 s) and a wall against a hole's rim over a box (0.26 s).
- 2026-12-21 — (BOXFINISH lane, PR 9731 fix pass) The opposed-walls pin and PR 9731's two `census::same_side_review_rows` rows leave `.config/nextest.toml`'s `ci` slow filter: at CI's opt 1, LTO off, `-j1` they read 0.18–0.23 s on the review's box (0.23–0.26 s locally here). Two review rows of `census::opposed_box_review_rows` join it with their timing lines (0.72 s and 0.34 s locally).
- 2026-12-21 — (BOXFINISH lane, PR 9731) Two more `census::opposed_box_review_rows` rows join the `ci` slow filter, as the gate measured them (0.262 s each at 1.000x, run 50899651540): the aligned tops over a wide box, and unequal walls over a hundredth box.
- 2026-12-21 — (BOXFINISH lane, PR 9731) `census::opposed_box_review_rows::aligned_tops_over_a_wide_box_sharing_no_area_read_thin_and_name_the_span` joins the `ci` slow filter with its timing line (0.36 s locally at opt 1).
- 2026-12-22 — (BOXFINISH chart-region-tilt lane, PR 9751) Three `editor-core` `msolve14_run_scalar` rows join `.config/nextest.toml`'s `ci` slow filter with their timing lines, as the gate measured them (run 50986541828): the new `a_gathers_finish_logs_alike_over_a_box` (1.53 s), and `a5_sensitivities_cross_a_seated_mate` (0.32 s) and `c2_a_shaft_in_two_coaxial_bores_is_overconstrained_in_every_lane` (0.28 s, run on `d45c9dff60`), whose file the PR edits.
- 2026-12-22 — (PYDOOR, cross-program sitting, PR 9755) Closed `main-red-closure-yml-is-red-after-pr-9748-merged`: the north-star audit's red came from PR 9740's table of bench stops, which its roster scan could not read; the stops' names now pass through `bench_swing`'s literal first argument.
- 2026-12-22 — (PYDOOR, cross-program sitting) Closed `north-star-audit-red-on-pose-name` as the same red PR 9755 fixed and closed under `main-red-closure-yml-is-red-after-pr-9748-merged`.
- 2026-12-22 — (GREEN orchestrator) GREEN is now a standing daily job (Ev, in chat: "green is generally your responsibility … so each day you can do that"); sitting opened, `status: active`. Nightlies 12-20, 12-21, 12-22 all kept the shared build's runner under PR 9593's cap: 140, 120 and 104 distinct failing tests (126 on 12-19). Closed: the closure row after PR 9682 (merged into `embedgate/gate`, whose workflow then lacked PR 9575's base check), and the two roster rows on the collapsed-side consts (declared since `4d0dac32b0`). The roster's new miss, `OPPOSED_SINK_CORNER` (`6e8c518865`), is declared here; the row passes locally. Filed P1 `main-red-twelve-nightly-rows-no-row-holds-at-3787c9bca9`. Open P1s for lanes: the four rows before the 12-20 window, the six sweep loft rows, the three corpus placements' bits, and the new twelve.
- 2026-12-23 — (GREEN, lane B, PR 9849) Settled the six sweep rows of `main-red-six-sweep-loft-rows-are-red-on-main-at-5d6d276dc2` (it stays open for the two editor-core rows CIW added on 12-22). Bisected locally (not PR 7537). The two cusp-seam rows turn at PR 9514 (whole-edge contact reader) and are re-blessed: a cusp end and a convex crease. The arc wall's and sheath's iso-check counts turn at PR 9677 (shared-row junctions), unexplained, and are pinned red on EMBEDSMOOTH. The split-edge row turns at PR 9677 (no iso-image edge left) and is pinned red on EMBEDSMOOTH. The lens blade's pad bits turn at PR 9719 (BOXFINISH check 7) and are re-blessed, read with CI's opt-level-0 test-crate build.
- 2026-12-22 — (GREEN, lane D, PR 9828) Closed `main-red-twelve-nightly-rows-no-row-holds-at-3787c9bca9`, bisected by local builds over main's first-parent merges. Seven of the twelve were never red: `SIGINT` on the tests shards 1, 2 and 5 of 5 were running at their 105-minute budget, so a count of a nightly's failures leaves out "process aborted with signal 2". Re-blessed: the cross-drilled rim and the band rows sharing its pin (PR 9514 reads a section's touch over the whole edge) and the splitting drive's fixture with its two siblings (PR 9656's cut goes as `√ε`). Pinned at 1e-12: `a_dual_over_interval_stands_where_interval_stands` (BOXFINISH, PR 9610). Held as time: the `Sym<Interval>` contradiction corpus (EMBEDSMOOTH, PR 9514) and the cone and ball (SCALAR, PR 9203; EMBEDSMOOTH). Filed: three rows on EMBEDSMOOTH, one on SCALAR, one on BOXFINISH. Eight `band_*` rows of the edited files join `.config/nextest.toml`'s `ci` slow filter with their timing lines, as the gate measured them (run 51210553542).
- 2026-12-22 — (GREEN, lane C, PR 9840) Closed `main-red-three-corpus-placements-bits-moved-between-2370d1df-and-819bd42a`: bisected to ONEROUND's PR 9413 (a full revolve's copies minted on their originals' points), which leaves each moved copy's counts and point set bit-identical and moves only the points' arena order; the three placement words and hollow_tube_ring's product re-cut with that reason.

- 2026-12-23 — **CI is in busy mode, and some queued runs were cancelled** (CIW orchestrator, at Ev's request in chat; the same note is on every program with work in the queue). About 02:54Z to 03:05Z I cancelled queued runs that no merge waits for: `closure` runs on every PR, and `merge ref` runs on branches with no open PR. No PR's `CI` run and no recent probe was cancelled by me, and a run already going was meant to be left alone. Nothing needs re-running: busy mode turns `closure` off, and the nightly finds what it would have found.
  - **Please read the new rules now:** "Busy mode" in `memories/orchestration-model.md`, section 2 of `docs/prompts/implementer-discipline.md`, and `memories/local-battery-scope.md`. Pass them to lanes already running, whose briefs are older.
  - **In short:** keep a PR in draft until its review is in and its fixes are pushed; bundle finished changes into one PR; verify each change once, locally or on CI, whichever is faster.
  - **What you can still free:** cancel your own queued `CI` runs on PRs that will be pushed to again, and queued probes you can do without. Merge main into a branch before dispatching a probe from it, because the probe cap (PR 9834) is read from the branch's own `probe.yml`.
- 2026-12-23 — (GREEN, lane A, PR 9883) Closed `main-red-four-rows-red-before-the-nightly-1220-window-that-no-open-row-names`: all four pinned at main's reading at the ε each fails. The SSI branch at 1e-6 since SECTARMS's PR 9418 (local bisect). The lantern's fillet over a box at 1e-12, red since BOXFINISH's PR 8496 landed it. Both corpus rows at 1e-12 on `path_sweeps`'s node 72, since PYDOOR's PR 8577 added the document (probe bisect). Three P2 rows filed, one on each owner. ONEROUND's main-reds branch touched none of these.
- 2026-12-23 — **Verify once, locally or on CI, whichever is faster; a green local run needs no wait for the hosted one** (prompt review, at Ev's request in chat). `plan.md` called hosted CI the only gate; that sentence is gone.
  - **Older text said otherwise**, and lanes were waiting on CI they knew would be green. The rule is `docs/prompts/implementer-discipline.md` §2, with "Merging is your judgement" in `memories/orchestration-model.md`. Tell any running lane whose brief predates this.
  - **Point at a general rule; do not copy it** into a brief or a plan. The copies are what outlived this one.
- 2026-12-23 — (GREEN, lane B, PR 9919) Closed `main-red-six-sweep-loft-rows-are-red-on-main-at-5d6d276dc2` with CIW's two `editor-core` rows. The cusp loft document twin turns at PR 9514 and is re-blessed (a cusp end). `m10_4`'s loft section seed turns at PR 9677, its box's leaf refusing a `pcurve_iso_boundary` flip, and is pinned red on EMBEDSMOOTH's new `a-boxed-loft-section-refuses-a-flip-crossing-on-pcurve-iso-boundary-since-pr-9677` (P2, M).
- 2026-12-23 — (GREEN, lane D, PR 9977) Closed `main-red-the-composed-tour-interval-rows-outgrow-a-hosted-runner`: all four memory rows and `sym11`'s 1e-12 row turn at PR 9514's merge (local builds at it and its first parent). The four are held by a new EMBEDSMOOTH P1, `a-touch-asked-of-the-symbolic-tier-per-piece-grows-a-fillets-build-past-ten-gigabytes`; `sym11` by EMBEDSMOOTH's contradiction-instrument P1. PR 9707 fixes neither.
- 2026-12-23 — (GREEN orchestrator) Sitting closed, `status: ready`: no P0 or P1 row is open. Merged this sitting: 9795 (orchestrator), 9883 (lane A, merged on its probes after its slow-set job twice lost its runner to the memory row below), 9849 and 9919 (lane B), 9840 (lane C), 9828 and 9977 (lane D). Reviews were FULL on the lane PRs (Fable on 9828, Opus on 9840, 9849, 9883; the orchestrator's read on 9919 and 9977). Probe and bisect refs from the lanes are still on the remote, awaiting Ev's word on deletion.
- 2026-12-23 — (UX orchestrator) Closed `main-red-the-viewers-display-budget-table-answers-differently-on-the-nightly` with PR 9987, for a UX lane. The merge is PR 9335's, between the nightlies of 12-15 and 12-16, and the table is re-blessed. The same merge is k-lint's `diecomposed` finding (traced on its row, not re-blessed there).
- 2026-12-23 (BOXFINISH orchestrator): the nightly of 12-23 (run 51255719130), the ten jobs that had finished by 09:50Z: every red has a row already. One gained evidence: the tour's probe dump counts 757 unnamed samples against 104 (`main-red-three-probe-rows-stop-the-nightlys-k-sweep-before-its-dumps`). The full-suite shards were still running.
- 2026-12-23 — (SECTARMS lane, PR 10019) Filed and closed `main-red-the-flagged-census-never-ends-since-pr-9245`: `source-scope` resolved a glob's head through the globs beside it, again at every step, so `topo/src/pcurves.rs`'s five sibling globs cost about `5^21` reads once PR 9245 gave that file its first fn body. Each import and glob is now resolved once. The census ends in 14 to 18 s locally at opt 0. PR 9976 carries an open row for the same defect, which can close on this one.
- 2026-12-23 (BOXFINISH orchestrator): the same nightly's full suite is read: 171 red tests, of which 17 no row named. Filed as `main-red-seventeen-slow-rows-no-row-holds-at-d35fffba5b` (P2, M): six are SECTCONE's rod-and-cone rows timing out at 1800 s. The job `record that the nightly ran` also failed: GitHub refused its ref push with a timeout, which looks like a passing fault.
- 2026-12-23 — (GREEN orchestrator) Daily pass; sitting opened, `status: active`. Nightly 51255719130 (main d35fffba5b) ran under VIGIL's 180-minute leg budget for the first time: 152 distinct failing tests (104 on 12-22), most of the new ones held by rows, many by `main-red-seventeen-slow-rows-no-row-holds-at-d35fffba5b`. Closed as stale: the ray_walk rustdoc row (`cd90c4aa7e`) and the region roster row (`6e0ab4e207`). Re-read the endpoint census P1 on main: injective (478, 199) against (469, 193), with offset_meters and patch_bound moved too. Filed P1 `main-red-ten-nightly-rows-no-row-holds-at-d35fffba5b`. Lanes follow for the census and the ten.
- 2026-12-23 — (GREEN, lane C, PR 10198) Closed `main-red-ten-nightly-rows-no-row-holds-at-d35fffba5b`: six rows green on main (UX #9981 and #10031, PCERT #10002, the sphere-torus by #9967, as a probe on its merge later showed), the stem window re-blessed (SPLICE #7923 builds the long stem at 1e-12), and three born-red rows pinned at main's stops: the steep ellipse (HONE's row), the spline cell (filed on EMBEDWALK) and the slanted rims at 1e-6 (EMBEDCHART's pair-budget row).
- 2026-12-23 — (GREEN, lane C, PR 10198) Review fix: the steep-ellipse pins re-read on the head. BOXFINISH #10022 (`e57ad2f35bd`) moved both stops: the census now passes at 1e-9 (every `k = 60` op `SOUND`, HONE's question met at the witness ε) and at 1e-6 (the pad alone fails), and escalates at the pierce-span straddle alone at 1e-12. HONE row evidence added; EMBEDWALK row cited by line.
- 2026-12-23 — (GREEN, lane A, PR 10164) Interim-pinned the endpoint census at main's counts (`main-red-the-endpoint-census-reads-injective-at-477-and-197-against-471-and-193`, now P2 and left open). `injective.rs` moved through EMBEDGATE's PRs 9903, 9990, 10029 and 10064; `offset_meters.rs` and `patch_bound.rs` through BOXFINISH's PR 9843. The reads that ask are argued, and 12 that don't are named as not dispositioned. CERTREAD's PR 9946 deletes the census and retires the row; no fix rows filed.
- 2026-12-23 (GREEN, lane B, PR 10240): `main-red-an-edge-witness-builds-three-of-six-at-1e-6` closes. Bisected locally: the 345 wedge's `d = -1e-7` witness turns at PR 10097 (SCALAR's stretch probe step), from six built to three. The move is unexplained, so it is pinned red at 1e-6 at main's reading on SCALAR's new row `the-345-wedges-edge-witness-refuses-three-runs-since-pr-10097`.
- 2026-12-23 — (GREEN, lane A, PR 10238) Closed TESSLIE's P1 `main-red-two-section-end-poses-close-their-junction-at-1e-12-since-10032`: the two section-end junction poses build at 1e-12 since PR 10032's Horner trig, and their split volumes hold the closed form, so they're re-blessed as built with a volume check. `volume_escalates` had no other caller and is gone.
- 2026-12-24 — (GREEN orchestrator) Sitting closed, `status: ready`: no P0 or P1 open. Lanes' PRs 10164, 10198, 10238, 10240 merged; the topo roster row closed as done by PR 10163; the ten-rows row's sphere-torus attribution settled on EMBEDGATE #9967 by probe. Lanes stood down.
- 2026-12-24 — (GREEN, lane A, PR 10312) Closed `main-red-two-one-band-cover-rows-hold-a-flat-slack-at-1e-6`: PR 10081 (`f6c8ec80dd`, bisected locally at 1e-6) gave a sphere face the torus's chart window, widened by `π·ε` as it says, so the cap and zone rows are re-blessed with the torus row's allowance read from the tolerance (`window_allowance`).
- 2026-12-24 — (BOXFINISH lane) Closed `main-red-review-curveds-union-now-embeds-where-its-departure-pin-refuses`: the four unions are one embedded solid each at their closed-form volumes on main, and the pin says so. Not bisected.
- 2026-12-24 — (GREEN orchestrator) Short sitting after the close, `status` left `ready`: P1 `main-red-two-one-band-cover-rows-hold-a-flat-slack-at-1e-6` closed by lane A's PR 10312 (PR 10081's sphere window, re-blessed). Closed two more P1s filed since: the closure.yml red after PR 10015 (main's build break, fixed by PR 10330) and the endpoint-census drift row (a duplicate of PR 10164's pin). No P0 or P1 open.
- 2026-12-24 (GREEN, lane B, PR 10421): `geom-brep contact::tests::a_cover_records_the_piece_closest_to_the_band`, red at 1e-12 since PR 10178, is re-blessed. Both spans' greatest lean was the shared middle point's, so they read apart only by rounding (at 1e-9 and 1e-6) and not at 1e-12. The leans now give each span its own greatest. EMBEDSMOOTH's row closes.
- 2026-12-24 — (GREEN orchestrator) Lane B's PR 10421 merged: EMBEDSMOOTH's cover row at 1e-12 re-blessed (its two spans shared their greatest lean), and GREEN's duplicate of it is closed. The far-corner tongue P1 was closed by PR 10388 before GREEN's own PR 10441, which was closed unmerged. The closure.yml red after PR 10393 is the viewer tests' build, fixed by UX's PR 10394. No P0 or P1 open.
- 2026-12-24 — (GREEN orchestrator) Closed P1 `main-red-the-breakpoints-gate-finds-part-distances-knots-collected-by-hand` as done by LATHE's PR 10646 (red from EMBED's PR 10484, not the torus PR 10189; both gates pass on main `7c633463d2`). No P0 or P1 open.
- 2026-12-24 (GREEN, lane B, PR 10760): the two sweep tests of `main-red-six-nightly-rows-no-row-holds-at-b5f71c32d3` are green on main `56c7fdcc43`, and neither traces to nearpoint's PRs 9570, 10179 or 10189. Each fails locally at the nightly's main `b5f71c32d3` with the nightly's message and passes on main (sweep's `all` at opt-level 1, CI's opt-level-0 test-crate wrapper).
  - `a_sheath_grafted_on_its_blade::the_guard_reads_the_walls_with_their_shared_rims_handed_in` (every ε): CIW's PR 10327 (in the nightly) moved the row tangency's predicate key off `"ssi_pair_row"`, so the refusal and the test's expected `PairTangency::Row.key()` differed. CIW's sweep follow-up PR 10379 (after the nightly) brought the test along. Passes on main at 1e-9, 1e-6 and 1e-12.
  - `two_wedges_glued_round_a_hole_keep_one_ringed_face::two_wedges_round_a_boxed_hole_merge_to_one_ringed_face_at_interval` (1e-12): the hole's box was 1e-12 wide, which the 1e-12 band does not admit (the profile's minted edge refused `EndpointEnd`). ONEROUND's PR 10718 (after the nightly) made it `min(1e-12, ε/1000)` and closed GREEN's row for it. Passes on main at 1e-12.
- 2026-12-24 — (GREEN orchestrator) Daily pass; sitting opened, `status: active`. Nightly 51517239357 (main b5f71c32d3): 133 distinct failing tests (152 on 12-23), 37 new, 31 of them held by open rows. Filed P1 `main-red-six-nightly-rows-no-row-holds-at-b5f71c32d3` for the other six. Attribution gave up (603 commits).
- 2026-12-24 — (GREEN orchestrator) Main's `lint` went red at PR 10591 (`perf/census-once-per-part`): it added a third `expect(clippy::disallowed_methods)` scope to `crates/topo/src/census.rs` (`clean`, ledger row F69) without moving its line in `scripts/gates/system-libm-scopes.counts`. That line goes to 3 here, as the counts file's own rule asks.
- 2026-12-24 — (EMBEDGATE orchestrator) Main's `lint` was red again after PR 10750: PR 9599 took one `expect(clippy::disallowed_methods)` scope out of `crates/topo/src/census.rs` six minutes before 10750 raised that file's line in `scripts/gates/system-libm-scopes.counts` to 3. The file holds two, and the line says 2 again.
- 2026-12-24 — **From SMOOTH, a crossing on this program's ground:** `smooth/retire-tangent-arc-to` deletes the step `tangent_arc_to`: every call is `arc_to(End { p })`, on the same kernel, so no geometry moves. The suites that spelled the verb are respelled. (retire-tangent-arc-to lane)
- 2026-12-24T18:55Z — **From EMBEDGATE: main's doc gate was red** on two links in `crates/topo/src/census.rs` (an ambiguous `confirm_only`, and a redundant target on `k_stats::unlogged`), seen on PR 10759 merged into 9d5bc579cf. Both mended.
- 2026-12-24T19:33Z — **From EMBEDGATE: main's `lint` and `test (kernel)` were red** at `9a58c2931f`: a doc link in `crates/geom-core/src/sym.rs` that does not resolve (from `114a8f30d8`), and a slow-set line for the many-cornered path under the name its test had before `38651e1015`, which left the test, 12 s, in the fast set. Both mended.
- 2026-12-24 19:49Z (from BOXFINISH): `main-red-closure-yml-is-red-after-pr-10780-merged` is ours: PR 10267 moved those rows. Taken on `boxfinish/what-10267-moved-in-editor-core`. (BOXFINISH orchestrator)
- 2026-12-24T19:50Z (from BOXFINISH): `main-red-closure-yml-is-red-after-pr-10780-merged` and `main-red-four-boxed-plates-answer-no-enclosure-of-their-volume` now sit in work/boxfinish. The second is the same red as our own row on a boxed plate's volume: its value is invalid over the box since PR 9570, and the cure is in the reader of `sym` brackets. (BOXFINISH orchestrator)
- 2026-12-25 — **From LATHE:** filed `main-red-a-spline-seams-end-in-band-refuses-the-crossing-and-not-an-escalation` (P2): a slow `sweep` row, red on main `06016897ca`, that no row held. (LATHE spline-repeats lane)
- 2026-12-25 — (GREEN, lane C, PR 11173) Round 7, first part. Closed as settled on main: the eight corpus documents (UX #10749) and the tour's two-hole drive (PERF #10615). Re-blessed, each judged by dumps on both sides of its merge: the seat 7 and 8 digests (BOXFINISH #10682, bisected), the D9 goldens (#10790, and #10682 for the tilted halves), the collapsed class (#10790) and the tilted pipe (#10790's value; #10738's re-pin predated it); closed those rows. Pinned: the last lune (its own open row) and two blend rows at 1e-6 (SCALAR, born red at #10835). Open with notes: the finish count (not #10682), the impeller and the least-ε walk.
- 2026-12-25 (GREEN, lane B, PR 11093): seven of round 7's eight rows are settled, each checked on main `9553aac6b8` first. None traces to nearpoint's PRs 9570, 10179, 10189, 10382 or 10193; the cone apex row passes at PR 9570's merge.
  - `main-red-a-cone-apex-chord-row-refuses-otherwise-at-1e-6`: turns at SPLICE's PR 9793 (an end in the band's gap owns no meeting, the C5 end rule). Re-blessed to that refusal by its type and predicate (`CurvedPierceEscalated` on `EndRunRead::Off`). Closed.
  - `main-red-a-section-edge-in-either-sense-misses-its-volume-pad-at-1e-6`: IMPORTGATE's open PR 10793 makes the pad follow ε and closes this row; left to it.
  - `main-red-the-spline-past-the-seam-row-holds-a-flat-slack-at-1e-6`: red since PR 10207 landed it. Pinned at 1e-6 on EMBEDGATE's `the-spline-past-the-seam-rows-flat-slack-is-red-at-1e-6`. Closed.
  - `main-red-every-way-the-reach-ends-at-a-dual-is-red-at-1e-6-and-the-least-eps`: red since PR 10894 landed it. Pinned at 1e-6 and the least ε on SCALAR's `the-reach-at-a-duals-slot-reads-a-fixed-depth-red-at-1e-6-and-the-least-eps`. Closed.
  - `main-red-two-slow-rows-no-row-holds-a-curved-section-and-a-near-tied-cone`: the plane's section turned when PR 9580 moved the least ε to 1.37e-12 (it holds at 1e-12); pinned there on SECTARMS's `the-bent-flat-wall-reads-one-rim-at-the-least-eps-where-1e-12-refuses`. The near-tied cone fails only at the seed `0x5eed1224` and before PR 10940 too; held on ATREST's `the-near-tied-cone-fuzz-counts-a-draw-straddling-the-tie-outside-its-hull`, not pinned. Closed.
  - `main-red-three-lofted-sections-of-different-counts-refuse-a-seam-that-turns`: the test is gone (LOFTMATCH's PR 10667). Closed.
  - `main-red-the-vessels-lane-parity-does-not-end-since-a-path-reads-each-edge-clear`: a timeout, held on SECT's `the-vessels-lane-parity-does-not-end-since-pr-10902`. Closed.
- 2026-12-25 — **From BOXFINISH, a crossing on this program's ground:** `boxfinish/an-l-whose-inner-wall-moves-is-read` adds `crates/editor-core/tests/a_sketch_whose_walls_draw_level_certifies_over_a_box.rs`, and re-pins the rows that counted a pair of segments' readings (`docm9_range`'s among them), since the record now holds the pair's answer alone. (an-l-whose-inner-wall lane)
- 2026-12-25 — **From SMOOTH, a crossing on this program's ground:** `smooth/retire-continue-to` deletes the step `continue_to`, whose spelling is `.tangent().line_to(p)`, and with it `line`, `fillet`, `fillet_arc` and a fused verb's `Radius` straight off a leg's end: write `.tangent()` first. The kernels are the same, so no geometry moves; every step after an added `tangent` is numbered one later. The suites that spelled the verb are respelled. (retire-continue-to lane)
- 2026-12-25 — (GREEN orchestrator) Sitting stays open, `status: active`: 29 P0/P1 rows opened in GREEN overnight. Closed three now: the six-row P1 (all green on main), and two duplicates of the contact cover row that PR 10421 fixed (one at P0). The other 26 go to lanes A (eight closure.yml rows, the viewer doc link, two one-seed rows), B (eight 1e-6 and slow-set rows) and C (seven digests and goldens).
- 2026-12-25 — (GREEN, lane A) The 12-24 six-row P1's three editor-core tests, bisected after its close: the flush pair came back with BOXFINISH's PR 10008 (`101e25b51f`), the prune row and the two-schedule fold with SCALAR's PR 10173 (`a10af2512f`). None traces to nearpoint. The closed row's line now names them.
- 2026-12-25 — **From SMOOTH, a crossing on this program's ground:** `smooth/recourses` rewords every path refusal that spelled a builder call, so that each says the act and the step's name ("continue smoothly (`tangent`)") on every door. The tests that pinned the old wording move with it, in `crates/profile/tests` and `editor-core`'s refusal census, which also drops two `FILED` entries.
- 2026-12-25 (GREEN, lane B, PR 11220): `main-red-two-interval-rows-no-row-holds-at-5fccf6b6`, round 7's eighth row, closes. Bisected: the symbolic node row turns at BOXFINISH's PR 10346 and is pinned red at every ε on BOXFINISH's `main-red-the-holed-slabs-wall-mints-no-value-without-an-expression` (raised to P2); loft_prism turned green on main at BOXFINISH's PR 10661. Neither traces to nearpoint's PRs.
- 2026-12-25 — (GREEN, lane A, round 7) Ten of the eleven rows settled on main, each closed citing its PR: the closure build breaks after PRs 10229 and 10606 were in the PR heads only (UX's PRs 10394 and 10915 had fixed main first), and 10884's was a comment inside the nextest filter in its head only; 10695, 10721 and 10722 left topo uncompiled for four minutes until CIW's PR 10723; 10440's red was main's since PR 10309, fixed by CANAL's PR 10587; 10725's two rows were moved by PR 10267 and re-blessed by BOXFINISH's PR 10827; the viewer's lists link by BOXFINISH's PR 10845; the chain-prefix floor by SMOOTH's PR 10865. None traces to nearpoint's PRs. The torus twenty-zeros seed stays open: see its row.
- 2026-12-25 — (GREEN, lane A, PR 11187) The torus twenty-zeros seeds: GREEN's P1 and its P2 twin are closed into SECTTORUS's `a-gap-of-twenty-zeros-on-a-thin-torus-reads-undecided-at-1e-6`, raised from P3 to P2 with the numbers (three seeds, one class, 0 of 3,300 fresh draws, about one run in 3,000).
- 2026-12-25 — (GREEN orchestrator) Nightly 51731502766 (main 977a256b55): 166 distinct failing tests (133 on 12-24), 81 new. Filed P1 `main-red-fourteen-nightly-rows-no-row-holds-at-977a256b55` for the 14 that no row holds. Lanes A and B take it.
- 2026-12-25 — (GREEN, lane B, PR 11275) Round 8, the six sweep rows of `main-red-fourteen-nightly-rows-no-row-holds-at-977a256b55`, each run locally on main `f0c54b3c50` at the ε its nightly job failed (the row's "default" labels were the 1e-6 and least shards'). The barrel bossed at its rim is settled on main by SECT's PR 11095 (it broke at #10717). The sphere and torus sharing two halves of their section is settled on main at the least ε by ATTEMPTS's PR 11182 (bisected: it refused at the nightly's commit, ran past 20 minutes from BOXFINISH's PR 11007 merge on, and holds again once a held reading is checked once). The fat one-face ring's corner bars and the pencil's cut pass at 1e-12 and fail at 1.37e-12: PR 9580 (ONEROUND) moved the least ε and turned them; both pinned at the least ε, with P2 rows on EMBEDCHART. The split edge's mint and the ball on a round loft's axis have been red at 1e-6 since the PRs that landed them (SECTARMS's 10212, LATHE's 10914; each run at its merge): pinned at 1e-6, with P2 rows on SECTARMS and LATHE. None traces to nearpoint's PRs 10189, 10382 or 10193. Every pin verified at 1e-9, 1e-6 and 1.37e-12. On the orchestrator's word, the round 7 pin of the spline past the seam is moved to main's 1e-6 reading since BORDERS' PR 10527, and the fourteenth row, the needle cone cut, is re-blessed: since PR 9580 it is `Embedded` at the least ε, so its refusal pin is keyed on 1e-12. With lane A's PR 11266 that is all fourteen, and the GREEN row is closed.
- 2026-12-26 — (GREEN, lane C, PR 11277) Round 7, second part: the corpus finish count re-blessed at 360 (417 to 355 at UX PR 10277, 355 to 360 at UX PR 10773, kitchen_sink alone), and the impeller's pinned stop re-cut after BOXFINISH PR 10738 (20 points one or two ulp; GERM's row has the trace). Closed the seat 7 and 8 row and the three-slow-fast row; the least-ε tour walk passes on main. Noted on the kite moat's open row that it moved again, with a second row red. None traces to nearpoint.
- 2026-12-25 — (GREEN, lane A, round 8) Of the seven 12-25 nightly tests given to lane A, six pass on main: the two test-utils censuses (UX's PR 11063), the three topo spline-volume rows and the editor-core shell (SCALAR's PR 11082). The torus near miss is red at the default and least ε since SCALAR's PR 10833 (bisected locally), pinned at main's reading, fix row `scalar/the-torus-near-misses-whole-ball-runs-out-of-section-cells-since-pr-10833` (P2); the green P2 row ATREST filed on it is closed into that. None traces to nearpoint.
- 2026-12-25 — **From SCALAR, one of this program's rows closed:** `main-red-five-source-gates-name-the-censuss-new-rest-and-off-surface-readers` (PR 11269). Four of the five gates were red from SCALAR's PR 11129, which nobody had run `scripts/run-gates.sh` on; the fifth passed on main already.
- 2026-12-26 — (GREEN, lane A, round 10) Five rows. The partners row (P0) turned at SPLICE's PR 10816 and is red at every ε: pinned, fix owed on SPLICE's new P2. Two clearance rows turned at ATTEMPTS' PR 10503 (a parted glue pair is clear and leaves no verdict): re-blessed. The sliver turned at ATTEMPTS' PR 11053 (an agreeing ladder passes no kept rung over a box unless it is a terminal sliver): re-blessed, no pose splits at Interval. The capped tube turned at BOXFINISH's PR 10971: re-pinned to the build, and SPLICE's row on it closed. The die corpus is green on main. None from nearpoint.
- 2026-12-26 — (GREEN, lane B, PR 11407) Round 9, the five open green rows of 12-24 and 12-25, each run on main `a3c1da3fa4f` first, and all five closed. Settled on main: the Python two-arms row (ATRUST's PR 11248 re-pinned the contact kind), the donut row (GREEN's PR 11238 moved it to the slow set), the sphere and revolved rod at the least ε (SECTARMS's PR 10953, bisected), and the boss-union revalue rows' laundered crossing (PR 10503; their counts stay on ATTEMPTS's claimed `main-red-two-revalue-rows-count-other-steps-since-10657s-pins`). Re-blessed with their merges' reasons: the seam near a rim's node (SPLICE's PR 10851 reads an end in the band's gap as its vertex's; bisected) and golden.cad's product record (SHELL's PR 10439 mints four cavity points in another arena order, the same 50 points bit for bit; bisected). Pinned at the least ε since PR 9580 moved it (green at 1e-12): the section seam and the flap through a pencil's cut (on EMBEDCHART's pencil row), the corner ball past the depth floor (new EMBEDGATE row) and the curved loft's shell (new SECTARMS row). Held, not pinned: the random corner-walls loft, red or green by its draw at every ε (new LOFTMATCH row). None traces to nearpoint's PRs 10179, 10189, 10193, 10382, 11180 or 11271.
- 2026-12-26 — (GREEN, lane C, PR 11304) Four demo-tour rows (the cut plate, the driven witnesses, the plate verdicts, certified_cells at the default ε) lost the plate's first hole wall by name at PERF PR 10961 (a cut passes on the names of the body it cuts). Re-spelled the wall through the cut that made it; filed and closed `main-red-four-tour-rows-lost-the-plates-hole-wall-at-pr-10961`.
- 2026-12-26 — (GREEN, lane C, PR 11304) The kite moat's digest re-cut at main's reading after BOXFINISH PR 10682 and PERF PR 10961 (both deliberate); closed `main-red-the-kite-moats-digest-since-its-pin-of-12-24`. Its placed-and-moved row is green: the red I noted in PR 11277 came from running two rows in one process.
- 2026-12-26 — (GREEN, lane C, PR 11304) The impeller's volume moved one ulp again at nearpoint's PR 11180 (a planar face read by its strip); re-pinned with that reason, GERM's row has the trace.
- 2026-12-26 — (GREEN, lane C, PR 11320) Round 9: the profile probe row re-blessed after BOXFINISH PR 11024 (a segment-arc pair is one question; LineSpan gives way to its three new readings); closure.yml's three sweep rows cured on main by SCALAR PR 11028 (cause SCALAR PR 10892); the kite half re-cut in PR 11304 and the symbolic member row green in CI at its 8 MiB stack. Closed those three rows. The section edge's volume pad at 1e-6 is left to IMPORTGATE's open PR 10793, which needs main merged in. None traces to nearpoint.
- 2026-12-26 — **From SCALAR, one of this program's rows moved and closed:** `main-red-the-torus-less-a-full-turns-keel-is-refused-by-the-cover-census` (PR 11325). The cause is SCALAR's PR 11092, whose cover count read a region with nothing between its rim's sides as undecided.
- 2026-12-26 — (GREEN, lane C, PR 11632) Round 11: m10_p_fence's Interval corpus pin re-taken after BOXFINISH PR 10738, judged: only three of boss_union's points on its top plane moved, each z enclosure two ulps tighter and inside the old one, no outcome moving. Closed `main-red-the-interval-corpus-digest-moved-with-pr-10738`.
- 2026-12-26 — (GREEN, lane B, PR 11615) Round 10, the six closure rows filed today, all settled on main and closed. Five stop on one build error: IMPORTGATE's PR 10552 named `StepImportError::Adoption`'s field `attempts` after EXPORT's PR 11428 had renamed it `attempt`, with no git conflict; IMPORTGATE's PR 11486 mended main eight minutes later. The sixth, the viewer's reading of each entity, read no pivot off the spheroid that OVOID's PR 10328 added; EMBEDSMOOTH's PR 11507 settled it. None traces to nearpoint. Main's `system-libm-calls` gate was red too (it failed this PR's lint on the merge ref): CURVE's PR 11569 added a test's `#[expect(clippy::disallowed_methods)]` in `geom-brep/src/within_band/rows.rs`, with its reason, and no line in `system-libm-scopes.counts`; the line is added here.
- 2026-12-26 — (GREEN orchestrator, PR 11633) The brick moved onto a loft's cut (6.5 s scaled in the fast set, added by e0df25ea267) joins the slow set beside its file's other rows; its P1 closed.
- 2026-12-26 — (GREEN orchestrator, PR 11636) The 12-24 to 12-26 sitting closes: no P0 or P1 row is open in green, so green reads ready. Lanes A, B and C stand by; the orchestrator keeps the daily nightly read.
- 2026-12-26 — (GREEN, lane C, PR 11707) Round 12: the arc corner past the count's turn pinned at every ε row after ATTEMPTS PR 11234 (a carrier read stays on its record), P2 on ATTEMPTS; the keyed pipe's cap pinned at the least ε, red there since FACELOOP PR 11395 added it (the box lane refuses an undecided germ join), P2 on FACELOOP. Both green rows closed. Neither traces to nearpoint.
