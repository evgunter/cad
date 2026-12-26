# CIW log

Newest entries at the bottom; the tail is the program's live status.
Plan: `work/ciw/plan.md`. A/B band 1500–1599
(`docs/MODEL-AB-LOG.md` owns every live experiment number).

## Opening state (2026-09-03)

Opened on Ev's direction (in-chat, 2026-09-03: "proceed to actually
creating these tracks with their own directories in work/") from the
2026-09 work-track proposal, `docs/WORK-TRACKS-2026-09.md`, whose CIW section is the
charter this plan restates. Opens now. Items re-homed into this
directory at opening, by header edit and `git mv` only (ids unchanged):

- `main-latently-red-at-tier-all` from `work/issues/`
- `render-lanes-red-at-missing-merge-ref` from `work/issues/`
- `retire-render-automatic-matplotlib-fallback` from `work/issues/`
- `hosted-renderer-announces-itself-preview-only` from `work/issues/`
- `nightly-pin-reading-idiom-four-copies` from `work/issues/`
- `mirror-parity-never-compares-flags` from `work/issues/`
- `python-suite-zero-test-guard-three-copies` from `work/issues/`
- `committed-conflict-markers-reach-main` from `work/issues/`
- `bounds-tripwire-blind-to-named-alias` from `work/issues/`
- `cache-rendered-cells-on-input-hash` from `work/issues/`
- `d107-release-profile-job-lives-in-nightly` from `work/issues/`
- `rustdoc-gate-disagrees-with-workspace-doc` from `work/issues/`
- `rustdoc-gate-private-intra-doc-links` from `work/issues/`
- `doc-gate-two-unread-axes` from `work/issues/`
- `sccache-trial-verdict-to-read` from `work/issues/`
- `geom-brep-test-unused-edgedescription-import` from `work/verbs/`
- `perf-history-cannot-identify-its-host` from `work/perf/`
- `facade-guards-defer-to-rustdoc-json` from `work/lib/`

LIB's clippy-row item (`the-python-feature-half-of-pncad-py-is-linted-by-no-ci-row`)
landed on main the same day and stays closed in `work/lib/`.

No unit is cut and no branch exists yet. The first dispatch claims its
ordinal from the band above and records it in `docs/MODEL-AB-LOG.md`.

## The opening re-read (2026-09-04)

The slate was built on 2026-09-03 out of items filed between 2026-08-09
and 2026-09-03. Before dispatching any of it, the orchestrator checked
all eighteen against the tree rather than against their own bodies. Six
moved. Ev then ruled on three of them in chat the same day.

**The finding that moved most of them.** `evgunter/cad` went **public**
on 2026-09-03 (`5cc16e81`…`483212ef`). Standard-runner minutes are free
and the runner is 4 vCPU / 16 GB, up from 2 / 7. That kills the premise
of `docs/CI-MINUTES-2026-08.md` — *"the Actions allowance was being
consumed faster than the work justified"* — and with it the stated cost
argument behind F3, this month's demotions to the nightly, and at least
two declines on this slate. Ev directed that CIW open the re-costing as
a unit rather than assume the answer:
`work/ciw/f3-recosting-on-a-public-repo`. Same day, before the
visibility change, the account's Actions spending limit denied job
starts for two and a half hours — the old regime's last data point, and
already closed in `work/issues/`.

**What the tree said about the slate.** Three items were closed as not
live. `main-latently-red-at-tier-all` was the plan's FIRST unit and has
nothing to fix: the pyo3 half was repaired at `5859c8c6` (its own
comment said so), and the viewer bin/lib doc collision turns out to be
a **cargo** diagnostic rather than a rustdoc one, so `-D warnings`
never reaches it — `scripts/doc-gate.sh --pr --scope '--workspace'` is
green on this tree and `cargo doc --bins -p viewer --all-features`
exits 0 with the warning printed. `rustdoc-gate-disagrees-with-workspace-doc`
was answered by running both sides: `SweepStrategy::Idealized` is
`#[cfg(feature = "sweep-testing")]`, the gate documents at
`--all-features` and resolves it, a plain `cargo doc` at default
features does not (exit 101 on both prose sites) — a feature selection,
not a misconfiguration. `sccache-trial-verdict-to-read`'s carrier, PR
1648, had merged.

Two more closed on Ev's call (2026-09-04):
`committed-conflict-markers-reach-main`, because a committed marker is
self-limiting — obvious, repairable later, nothing compounds on it, so
it is a poor subject for an absence detector; and
`python-suite-zero-test-guard-three-copies`, never observed and needing
a developer tool's contract plus a parity seam moved. The orchestrator
recorded the counter-evidence on the first before closing it.

Two were re-homed for being outside this program's fence, and one new
item filed to S-TCOST for the same reason:
`bounds-tripwire-blind-to-named-alias` (the tripwire is now
`scripts/gates/bounds-allowlist.sh`, whose ratified header argues
against the ask as KNOWN GAP 3, with a fixture pinning the gate to pass
on exactly those uses), `d107-release-profile-job-lives-in-nightly`
(the whole fix is an edit to a Track P finding), and
`rust-cache-never-restores-across-branches` (PR 1648's finding (d) —
five of seven build jobs restored nothing; caches are S-TCOST's knob).

`cache-rendered-cells-on-input-hash` is parked rather than dropped: its
staleness-window argument never rested on minutes and survives, but PR
1648 measured the Actions cache budget evicting a ~205 MB entry inside
the hour, and a render-cells cache would both miss and crowd out the
build lanes' entries.

**Two items got sharper rather than weaker.**
`nightly-pin-reading-idiom-four-copies` has a confirmed instance now —
`c5263958`, "the gated-suite re-take's pin-read step had unbalanced
quotes and never ran", the same idiom, found by a person reading a log.
`perf-history-cannot-identify-its-host` is now urgent rather than
tidy: the runner class changed on 2026-09-03, so a step change of
unknown size runs through all three histories at that date and the
`environment` block cannot name it.
`geom-brep-test-unused-edgedescription-import` grew from one unused
import to four, in files it does not name (measured, not assumed).

**Filed new, beyond the two above.**
`nightly-demotions-have-never-run`: TCOST-C1/C2/C3 moved three jobs
into `nightly.yml` on 2026-09-03, and none has executed — the last
completed nightly (run 33741400551) predates all three merges and its
job list does not contain them; the only run since was a cancelled
dispatch. `c5263958` is the class already firing once. Ev, 2026-09-04:
read tonight's scheduled run rather than forcing a dispatch.

Eighteen items to ten units plus one unscheduled reading. No branch
exists yet and no unit is cut. The first dispatch claims its ordinal
from the band and records it in `docs/MODEL-AB-LOG.md` — though on Ev's
direction (2026-09-04) this program runs **no A/B protocol at all**:
one subagent style review per unit, and a second reviewer for
correctness only where a unit earns it, named in its PR with the
reason.

## First three units dispatched (2026-09-04)

Three implementers ran concurrently in isolated worktrees, on
non-overlapping territory: `ciw/render-lane-merge-ref`,
`ciw/pin-reconciler`, `ciw/perf-host-identity`. One style review each,
per the posture Ev set; no A/B row and no dual on any of them. PRs 1724,
1723, 1722.

**PR 1723 merged** (`nightly-pin-reading-idiom-four-copies`): one
`scripts/ci-pin.py` replaces five `sed` sites, anchored to `ci.yml`'s
workflow-level `env:` block and refusing on ambiguity rather than
picking. The lane demonstrated the defect rather than asserting it —
with a job-level `NEXTEST_VERSION: "0.9.999"` planted above the
workflow block in a copy of the real `ci.yml`, the retired idiom
silently answers `0.9.999` and the reader refuses, naming both lines.

**What the reviews were worth.** Both style reviews found the same
species of defect, and it is worth naming because it is not a typo
class: **a true mechanism written up as a claim slightly stronger than
it supports.**

- 1723's `MIRROR_EXEMPT` entry, written to justify the new reader,
  claimed the local half "has no pin to read". It has five, as
  hand-restated literals — including `local-scripts/ci-local.sh:588-589`,
  an executable error message telling a developer to install
  `--version 0.9.140`. The exemption written to justify fixing five
  machine-read copies of a pin walked past five human-read ones, on the
  same PR. Filed as `local-half-restates-ci-pins-as-literals`; no site
  converted, because `ci-local.sh`'s error text may want its literal on
  purpose and that is a different unit's call.
- 1724's sweep receipt, committed into `render.yml`, said these two
  lanes were the only checkouts under `.github/workflows/` naming a
  `ref:`. Thirteen do; all twelve of nightly's name one, eleven spelled
  `${{ inputs.ref || github.sha }}`. The conclusion survived — every
  other one names an *object*, so none could produce the 103 reds — but
  a false receipt in the file is worse than none, because the next
  author trusts it.
- 1724 also claimed "a lane log exists ⇔ this lane had the tree",
  which is false in exactly the case the unit is about: a lane whose
  checkout fails has a log and no tree.
- 1722's `criterion/README.md` turned the PR's own hedge into a rule —
  "two samples whose `cpu_model` differs are not comparable at the ~10%
  resolution below" — with nothing measured behind it. The 21.6%
  excursion has an unknown host, which is why the unit exists.

All four were repaired in fix passes rather than waved through.

**Two lanes independently re-filed a tracked issue.** The `pncad-py`
`TAG_INVENTORY` red (`work/issues/pncad-py-tag-inventory-misses-two-measure-tags`,
filed 2026-09-03) was re-filed by unit 5 and unit 1 as new items;
`work.py lint` catches neither, because each file is individually
well-formed. Both copies were withdrawn and their new evidence folded
into the original, which now carries a triage guard telling the next
lane to append rather than file. The evidence that accumulated is worth
more than the duplicates cost: the red is **shard `2/2` only**, green on
`1/2` in every run, across both compile modes and all three tolerance
rows, on seven branches — and no run on `main` has drawn a point that
executes the test since the two tag values landed, because main's push
runs classify docs-tier. It is a merge-base property, not a draw.

That last fact is F3's accepted residue caught in the wild, and it is
now evidence in `f3-recosting-on-a-public-repo`: the compensating
control works, but it bills the cost to whichever unrelated lane draws
the point, and nothing routes it back.

**The charter was wrong about its own territory** and is corrected
above. `docs/perf-data/*` is PERF's and `crates/*/tests/*` is S-TCOST's;
"files no live program owns" was false for both. Found by unit 5's lane
reading `work.py territory`'s warning on its own diff rather than
ignoring it.

## 2026-09-04 — full configuration runs reinstated (`reinstate-full-configuration-runs`)

Ev authorised it in chat: *"feel free to reinstate full runs instead of
sampling"*, because *"CI is weakened right now because of sampling only
certain configurations to run"*. A hosted run gated one point of
{default, `interval`} x {default eps, 1e-6, 1e-12}, drawn from the head
SHA; it now gates all six, as two archives and twelve `test (…)` jobs.
`_forces_interval` — the `interval-transcendentals/` lane pin — is
deleted with the draw it existed to pre-empt.

**It is not a 6x multiplier and the measurement says so.** The nextest
archive is built per COMPILE MODE and eps is runtime env, so six points
are two builds and twelve test legs. Over 71 code-tier runs in one 3.9-h
window: **+15.4 job-minutes per run** (24.5 → ~40) and **+57 s of
critical path on the half of runs that would have drawn `default`**, +0
on the other half. That agrees with PR 1796's independent +15.6 to
within 0.2 job-minutes; the two lanes' per-HOUR figures differ (+283 vs
+161) only because their windows differ in busyness, and both are right
for their window. The block that supersedes
`docs/CI-MINUTES-2026-08.md`'s 2026-08-22 sampling section carries the
population and the derivation.

**The dispatch inputs and the `CI-Config:` trailer stay, repurposed.**
They no longer buy coverage for the lane or eps — a run has it — so they
NARROW a run instead, which is what a fast re-gate of one axis wants, and
they remain the only way to choose the k-lint row. Their neutral option
was renamed `sample` → `unset`: one input list cannot carry two
vocabularies once `lane: sample` names a draw that does not exist.

**Two residues, filed rather than disclosed in prose.**
`klint-row-still-sampled` — the third dimension is still drawn 1-in-5,
because five unifications are five compiles rather than one archive
replayed, and it was not re-costed. `interval-only-selection-premise-restored`
— the 2026-08-22 reversal of the interval-only selection was forced by
the lane draw, so its original premise holds again; restoring the
subtraction would REDUCE what a run gates and is a cost lever with its
own argument to make.

**`scripts/ci-filter.py` is S-TCOST's and the edit was made anyway**,
under Ev's authorisation and announced in the PR by name. No open
S-TCOST item assumed the draw; one parked one —
`skip-eps-battery-by-observing-oncelock` — has its premise RESTORED,
since "the ε battery runs the whole suite at three ambient ε values" is
true again.

### 2026-09-04, the style review's fix pass

Six findings, all taken. Two are the standing warning firing again on this
lane's own work.

**The wall-clock claim was wrong and it was the number that made the trade
look free.** "The added ε legs cost ~0 wall" reasoned from the legs starting
together; **wall follows their MAXIMUM**, and six legs have a larger maximum
than two. Measured on TIER=all runs: **+20 s** on a run that would have drawn
`interval` (the ε legs' own cost), **+172 s** on one that would have drawn
`default` (mostly the interval archive), **≈ +96 s in expectation** — not the
+28 s published. The last job on the path is
`test (interval, eps = default, 1/2)`, the first ε row's shard 1, at
156/151/135 s across three un-sampled runs, ending at each run's wall exactly.

**The trailer is now additive-only; the dispatch still narrows.** The review
found a cut neither this lane nor the orchestrator had: the two spellings were
one applier only while either could merely substitute one drawn point for
another. Once one can SUBTRACT they are opposites, and `ci-filter.py`'s own
argument decides which — a dispatch is typed by whoever is standing there, a
trailer is copied and rides one push. So a trailer may never gate less than no
trailer at all, and it keeps the k-lint row, which it never subtracted from. A
narrowed run also gets a `::warning::` run-page annotation, keyed on the VALUE
rather than on `CONFIG_SOURCE`.

**Two miscounts of this lane's own.** `ci-local.sh` said "three sampled
dimensions rather than two" where there is one — in a file this lane's own
disposition table listed as fixed, a hundred lines below a hunk it wrote. And
the stated sweep blind spot was wrong about itself: the survivors were not
prose "without any of those words", they were prose the two sweep passes never
crossed — one pass used a narrow phrase list over a broad path set, the other a
broad pattern over ONE file — and `drawn|the draw` never matched `draws` /
`drew` / `drawing`.

**Population re-derived on a closed window: 156 runs, 72 code-tier**, against
155/71 here and 154/72 from the review. Both were snapshots of a window still
open. Per-tier: **+14.9** job-min TIER=closure, **+19.4** TIER=all, **+15.6**
run-weighted — which is what the pooled figure had been measuring silently.

**Filed rather than reported**: `work/issues/fillet-specs-require-a-narrowing-ci-config`
— two live FILLET specs require `CI-Config: lane=interval` under `## Acceptance`,
which now narrows the gate AND, since the trailer became additive-only, reds
the classify step. Filed in `work/issues/` rather than on FILLET's slate,
which is that program's to claim by moving.

## Unit 8 — `f3-recosting-on-a-public-repo`, measured and asked (2026-09-04)

A measurement unit, so the deliverable is numbers and a question rather
than a diff. The full reading is in the item; the four that change how
this program talks:

- **A code-tier run is 7.4 minutes and 24.4 job-minutes** on the public
  4-vCPU runner (n=149 completed post-flip PR runs), against the
  13.75-minute critical path and ~87/62/40 billed minutes this program
  has been quoting. `--workspace` builds are **336 s / 388 s** against
  820 s / 840 s cold. The runner spec is read first-hand: run
  `33830873453`, job `100893490483`, `nproc` = 4, 15 GB.
- **This log's own explanation of the `TAG_INVENTORY` red was wrong.**
  It says *"no run on `main` has drawn a point that executes the test
  since the two tag values landed, because main's push runs classify
  docs-tier"*. The first clause holds; the reason does not. **45 % of
  main's push runs are code-tier** (90 of 200 ran `renders`, which needs
  `RUN_K_LINT=true`, set for every tier but `docs` —
  `scripts/ci-filter.py:1730`), and the test rows are skipped on all of
  them by F3's `github.event_name != 'push'` guard. The correction makes
  the instance *better* evidence about F3, not worse: nothing about the
  tier was involved.
- **The residue's cost is attribution, not latency.** The compensating
  control detected the composition in **11 m 41 s** (run `33788618577`,
  on `tcost/k2-unit`). What it could not do was say whose it was: **42
  red runs across 20 distinct branches** over the 8 h 11 m to the repair.
  The item's "seven branches" was an undercount of the same event.
- **Restoring the job set alone would have caught nothing.** The push
  run for the composing merge (`33787453014`) was cancelled after 246 s
  by the next push; a full run needs ~442 s. The proposal to Ev is
  therefore the job set **and** a per-SHA concurrency group for push
  runs, at +48 job-minutes an hour and $0.

Units 9 and 10 may now quote figures from
`docs/CI-MINUTES-2026-08.md`'s **2026-09-04 section** and only that one.

### Unit 8, fix pass after verification (2026-09-04)

A verification lane re-derived every load-bearing figure from 760
`ci.yml` runs and they reproduce, most to the digit. What did not
survive was prose, in the two shapes this program has been losing lanes
to all night:

- **A number stated backwards.** "PR runs still red first, by about four
  minutes" compared a run *creation* time (11 m 41 s) with a run
  *duration* (7.4 min). Measured: the PR run reds **17 m 29 s** after
  the merge (job `100761051102`, +348 s into run `33788618577`); a push
  run reaches the same offset **5 m 48 s** after it. **The push run reds
  first, by 11 m 41 s.** The error ran *against* the unit's own
  recommendation, which is why self-review missed it — a figure that
  weakens your case does not trigger the reflex that checks it. Worth
  keeping as a rule.
- **A scope stated too small.** The concurrency half was priced as "one
  line". It is three mechanisms: `render.yml:268–275`'s own gate-mode
  group on the caller's ref, which **starts** firing once the run-level
  group goes per-SHA and cancels `renders` on exactly the merges the
  change exists for; the `cache-on-failure: false` argument at
  ci.yml:1830–1840, argued *from* push runs being cancelled; and
  `renders`' `push_to` write to `main` at ci.yml:4203. The unit now says
  it does not price that and names it a second design pass.

Two more corrections, both self-inconsistencies rather than new facts:
"A without the concurrency half is measurably worthless" (it degrades to
burst-level attribution, ~2 merges — *better* than the ~4.4-merge window
the same document rejects option C for), and a population definition
that omitted the exclusion of cancelled runs, so nobody could rebuild
the frame (220/149 with them excluded, 268/195 with them in).

And one confirmation the unit had and did not use: **51 of 90 code-tier
push runs (57 %) are already cancelled**, at a 259 s median job set,
against 15 % of docs-tier pushes at 40 s. The aggregate 34 % was quoted
with its causality backwards.

Nothing in the measurement moved and the recommendation is unchanged.

### Unit 8 answers Ev, and changes its own recommendation (2026-09-04)

Ev's comment on 1796 asked two things, and the answers moved the unit
off the proposal it opened with.

**Q1 — full job set vs test rows only, on the record.** Two identified
composition instances (`TAG_INVENTORY` at `bdfa604b`; `MateFault::
Unleverable` at `50d9ba21`, filed as
`merge-order-semantic-break-reaches-main`). Measured clear air: 161 s
and **95 s** before the next push cancels; measured time-to-red:
`clippy` **+84…96 s**, the build +127…202 s, the test rows +348 s. So
the full set catches **1 of 2** as things stand (instance 2, by a 6–27 s
margin), the narrow variant **0 of 2**, and both catch 2 of 2 once push
runs stop being cancelled. **The row that catches instance 2 at all is
`clippy` — which the narrow variant does not restore.** The abstract
risk the unit named a revision earlier turned up in the record one night
later.

**Q2 — the configuration draw.** Priced: **+15.6 job-minutes per
code-tier run** (24.4 → ~40), **+161 job-min/h**, and **+22 s of wall
clock (~5 %)**, because six points are two builds and twelve 46–58 s
test jobs, not six builds. Filed as
`configuration-sampling-outlives-its-premise`; Ev has authorised the
change and a separate lane owns the edit. Attribution, stated carefully:
of five recorded main-reds, **zero** are the lane/eps draw's — but that
population is biased against exactly that class, so the record cannot
settle it and the argument has to rest on price. Note `k-lint`'s 1-of-5
sampler is a **second** sampler and is not in that price.

**And the unit now recommends against its own opening proposal.** Ev
authorised experimenting with a merge queue; priced against the same
two instances, a queue **prevents** them where the push gate only
**detects** them, at **the same runner cost** (44 vs 48 job-min/h,
simulated over the 200 observed merge arrivals). The throughput
objection does not survive contact: the median 308 s gap is not the
arrival rate — the mean inter-arrival is 826 s and utilisation is
**ρ ≈ 0.27**, so a serial queue is stable, and the cost is merge latency
(median 442 s, p90 676 s, max 857 s at batch ≤5) rather than backlog.

Two things that fell out of that and are worth keeping: ci.yml's
`!= 'push'` spelling means a `merge_group` event runs the full gate with
**no edit**, which is exactly the case its 2026-08-28 note argued for;
and required status checks are named, so **un-sampling is a
precondition** for a queue, which couples Q2 to the queue rather than
leaving them independent.

Nothing was enabled and no repository setting was touched: the queue is
a design put to Ev.

## Unit 10 — the façade-guards ruling, answered and landed (2026-09-04)

Ev ruled in chat: *"ok yeah no rustdoc json, your arguments are
convincing"* — disposition (2), the item's own recommendation. #696's
deferral is **closed permanently**: the three source-text scans in
`crates/pncad/tests/all.rs` are the enforcement, and no rustdoc-JSON
pass is to be built.

Two findings from this lane carried it. The multi-line `pub use` hole —
the strongest argument for the structural check — is **our scanner's
defect, not scanning's ceiling**, since `pub_use_names` in the same file
is already statement-based; and the classes rustdoc JSON uniquely
reaches (an `as`-aliased key, a key exposed as a public field or
associated type) have **zero live instances** and take a coordinated
two-crate edit whose second half already reds the completeness guard.
The nightly-vs-per-PR placement sub-question is **moot rather than
unanswered**: the nightly toolchain requirement follows the check
wherever it runs, so placement never disposed of the format-instability
cost, and per-PR would have put an unstable schema on the merge path.

What landed on PR 1841 beyond the record: all three guard doc comments
rewritten so they describe the permanent mechanism with its limits
named, instead of pointing at a check nobody will build — a sanctioned
drive-by into LIB's file, announced in the PR, doc comments only. The
logic half is filed as `work/lib/lb13-guards-are-line-local` for LIB,
carrying the line-locality hole and the stale `root_declared_pub_names`
module count.

Numbers re-derived rather than inherited, and two of the item's moved:
the façade has **74** `pub use` statements in code (the item's 77 was a
raw grep that counted three comment lines), **33** of them multi-line,
**17** of those naming an `editor_core::` path (the item's 15 counted
only the `editor_core::{` spelling and missed `mc::` and `report::`).
The 32/28 `pub mod` counts in `editor-core`'s root re-derived unchanged.

## 2026-09-04 — the merge queue trial, designed and prepared (`merge-queue-trial`)

Ev ruled for the queue after PR 1796. This unit is the design, the
workflow support and the runbook; **nothing is enabled and no repository
setting was touched.**

**The central fact holds and was re-checked at the site.** Every gated
job's `if:` was read out of the parsed workflow: fifteen read
`github.event_name != 'push' && …`, two carry no `if:` at all, the two
cache primers are `push`-or-`dispatch` only, and `renders` is
`!= 'workflow_dispatch'`. So `merge_group` needs the `on:` key and no
`if:` edit — which is what the 2026-08-28 spelling note was written for.

**Three things that enumeration missed**, none fatal, two of them
corrections to PR 1796: `renders` *would* have run under `merge_group`
(excluded here — no branch to re-baseline to, and the PR run and main's
push run both render the same tree); the change filter's `HEAD^1` basis
is **correct** under `merge_group` rather than the open question it was
left as, because a merge group's parent is the group before it; and the
two test-cost report steps degrade with a **stated skip**
(`scripts/base-test-listing.sh:86-88`), not silently.

**The numbers were re-derived and PR 1796's queue pricing does not
survive.** That document priced "merge queue, batch ≤5" at 44 job-min/h
from a simulation in which batching reduced the number of CI runs.
GitHub's documentation is explicit that *"merge limits do not combine
`merge_group` builds"* — a group is built per queued pull request — so
**batch size is not a CI-cost lever at all** and the queue costs one full
gate per PR. Post-un-sampling that gate is **44.8 job-minutes** (was
24.4) and the merge rate over 23.96 h is **5.76/h, 41 % code-tier**.
**A queue run is not a PR run**, though: it excludes the render lanes,
which are 330 of a code-tier run's 2686 job-seconds, so what a merge
group actually costs is **40.2 job-minutes** (median of the per-run
difference, n = 9) and the queue costs **99 job-min/h = +1.66 mean
concurrent jobs**, against a queue delay today of 3 s. (This entry said
110 and +1.84 when it was written, on the PR-run figure; the 11 job-min/h
of difference is render work no merge group will ever run.) The 528 s
service time needs no such correction, and that was measured rather than
assumed: dropping the render-lane jobs from each of the 9 runs' wall
clock moves the median not at all.

**The lever that matters is build concurrency, not batch size.**
Simulated on the 138 observed arrivals at the measured 528 s / 42 s
service times: concurrency 1 gives a code-tier PR a **1312 s median and a
3774 s worst case**; concurrency 4 and above gives **528 s flat**, which
is one run's wall clock with nothing queued. The observed peak of groups
in flight is **4**. Recommended: build concurrency 5, maximum-to-merge 1,
"only merge non-failing pull requests" on, merge-commit method (which
`CLAUDE.md` requires anyway, and which also keeps `CI-Config:` trailers
out of a group head).

**The required check is one name: `gate ok`**, a job this unit adds. It
runs on every event but `push`, `needs:` all twenty other jobs, and reads
the run's own job list through the Actions API: it reds if any job is
still running (which is how a stale `needs:` announces itself) or
concluded anything but success/skipped/neutral. **One name because two of
the twenty names are COMPUTED** — `test (eps = …)` interpolates
`eps_rows`, and a required-check list is shared with the pull-request
side where a `CI-Config:` trailer or a dispatch can still narrow the
matrix — **and because a hand-kept list goes stale silently.** Requiring
it gates pull requests too, which is a real tightening of `CLAUDE.md`'s
"agents merge their own PRs" and is called out as one.

**A third reason was led with and is withdrawn (2026-09-04, style
review).** It read: most jobs are *skipped* on a docs-tier merge and this
unit did not establish that a skipped check satisfies a required one.
GitHub documents that it does —
`content/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks.md`:
*"A job is skipped by a conditional | The job reports 'Success'"*, and
*"Successful check statuses are `success`, `skipped`, and `neutral`."*
The pending-and-blocking row is the WORKFLOW-level skip (path or branch
filtering, `[skip ci]`), which no job here is. The design stands on the
two reasons above; the withdrawn one was a documented non-problem
presented as an open question, and it was the one all three prose sites
led with. The same page earns the job its `always()` and is now cited for
it. Two more corrections out of the same review: the `neutral`
accept-list entry's reason was "that is how a render lane reports drift"
— false, and `rebaseline-lane/action.yml` says so (*"a workflow JOB
cannot conclude `neutral`"*; the drift signal is a CHECK RUN, which this
job's `/jobs` read cannot see) — the entry stays because those three are
GitHub's definition of a pass; and the reader came **out of the YAML**
into `scripts/check-run-jobs.py` with a `--selftest` over its seven
decision paths, because six of them never execute on a real run and
nothing in the tree re-drove them.

**And requiring `gate ok` makes a failed render lane block a pull
request**, which no render lane could do before. Kept deliberately, on a
re-measured rate: the 103-reds-in-89-runs population is **pre-fix** — PR
1724 landed as `a5d9f41a` — and since that merge there are **8 failed
render-lane jobs in 259 render-bearing runs (777 jobs), none of them at
checkout**, seven of the eight being one real break that also reddened
`main`. Dropping `renders` from `needs:` would not have removed the
blocking anyway: the sweep reads the run's job list, not `needs:`.

**The k-lint finding, resolved to an ordering dependency.** The obvious
version — "a sampled row cannot be a required check" — is **false**:
`k-lint (gate)` is one job with a fixed name and no matrix. The real
problem is that a merge group's head is a new SHA, so a queue run draws
its **own** row: a PR green on row X can be ejected by row Y, the author
cannot reproduce it by re-running, and re-queueing draws again. Ev has
authorised un-sampling k-lint; that lands first
(`klint-row-still-sampled`), then the switch.

## 2026-09-04 — the `CI-Config:` trailer deleted (`delete-config-trailer`)

**Ev, reading PR 1855:** *"i see in 1855 it's still talking about the ci
config trailer; that code should be deleted since it's no longer live"*. He
is right, and the reason is arithmetic rather than taste. `WHOLE_BY_DEFAULT`
gained `klint` in PR 1850, so it carried all three dimensions; `parse_config`'s
`additive_only` arm red any trailer value that was not the whole-dimension
value. That leaves a trailer exactly two possible effects — name the value
that is already the default and change nothing, or name anything else and red
the classify step. **There is no input that makes it useful**, which is
different from an input nobody happens to use.

The entry above (`reinstate-full-configuration-runs`) called the two
spellings *opposites* and kept the trailer as the half that can be read back
off the commit. That reading survived until the k-lint row went. Once every
dimension ran whole, "readable back off the commit" had nothing left to read:
the only thing a trailer could legally record is that its author asked for
what the run was already doing.

**What went.** `config_from_message`, `CONFIG_TRAILER`, `additive_only`, the
`WHOLE_BY_DEFAULT` table (nothing else read it), `--config-from-message` and
its call site; ci.yml's `HEAD_COMMIT` env and the `git log -1 --format=%B`
line that fed it; and every selftest case that exercised the trailer — the
regex near-misses, the case-insensitivity, the precedence pair, the
additive-only refusal loop and the CLI round-trip — **with the `--selftest`
prose that claimed them**, because a coverage sentence outliving its
assertions is the failure this program keeps meeting in other people's files.
Two assertions replaced them: `--config-from-message` reds rather than being
ignored (the `--seed` precedent, one lane over), and the invocation-narrows
loop that already walked every legal value of every dimension.

**`CONFIG_SOURCE` now has two words, not three.** `unsampled` and
`requested`. `commit-trailer` joins `sampled` and `pinned` as a value no run
can print, and both prose sites say so out loud — a source vocabulary that
names a thing that cannot happen is a reader's wrong turn.

**Nothing about what runs changed.** `LANE=both`, `EPS=all`,
`KLINT_ROW=all`, and `workflow_dispatch` still narrows.

**The sweep was most of the work.** `grep -rn "CI-Config"` found the spelling
taught as live in `memories/agent-lane-operations.md` (Ev's message is the
`CLAUDE.md` sign-off for that one bullet, and it is deleted rather than
rewritten — PR 1855 trimmed it once already and Ev's point is that the whole
thing goes), `docs/prompts/implementer-discipline.md`, `docs/K-REPORT.md`,
`local-scripts/ci-local.sh`, this program's merge-queue runbook, and **five
live specs** across FILLET, PCURVE, EXCH and TRIM. `work/issues/`'s
`fillet-specs-require-a-narrowing-ci-config` is closed by the same sweep,
with the correction that its central sentence — a narrowing trailer REDS the
classify step — is now false in the quieter direction: the line is inert, so
an implementer obeying a stale spec gets no error and no interval lane
either. Logs, `docs/CI-MINUTES-2026-08.md` and `docs/MODEL-AB-LOG.md` keep
their mentions: those are dated records of what was true, not instructions.

## 2026-09-05 — the merge queue is not available to this repository, and the unit closes (`merge-queue-trial`)

**The entry above this one is the story of a design that could never
have been enabled.** Ev went to turn the queue on after PR 1845 landed
and found no toggle. It is not a misconfiguration and not a plan tier:
`github/docs@main`, `data/reusables/gated-features/merge-queue.md`, says
in full that *"Pull request merge queues are available in any public
repository owned by an organization, or in private repositories owned by
organizations using GitHub Enterprise Cloud"* — and `evgunter/cad`
(repository id 1302372371) reports `"visibility": "public"` with
`"type": "User"` on its owner. A personal-account repository is outside
both arms of the grant.

**Going public on 2026-09-03 removed the BILLING gate on Actions
minutes. Merge queue is gated on OWNERSHIP.** Two different gates, and
this program conflated them — the whole re-costing arc was built on the
first and the queue needed the second.

**Ev has ruled** (2026-09-05): *"ok i don't plan to move this to an
organization"*. So the avenue is closed rather than blocked, and
`merge-queue-trial` is `closed`, not parked and not deferred: nothing is
waiting on anything.

**The process failure, named, because this program has been filing this
exact shape all day.** The unit costed the queue to two decimals — 99.5
job-min/h, ρ = 0.39, a latency simulation over 138 observed merge
arrivals — argued the required-check design, shipped a nine-setting
runbook, and wrote a section listing six things it could not
demonstrate. **Nobody, at any point — not the unit, not its style
review, not the orchestrator — asked whether the feature was available.**
It is a true mechanism carrying an unchecked premise, arriving at the
program that has been filing that pattern in other people's work.
**The lesson, actionable and one sentence: an availability/entitlement
check belongs BEFORE the costing, not after the design.**

**What survives and must not be swept up as residue.** `gate ok` is
live, green on every pull request run, and has nothing to do with a
queue; requiring it as a status check is still available, because branch
protection with required status checks works fine on a public
personal-account repository — a different feature from a merge queue.
`scripts/check-run-jobs.py` and its `--selftest` (in `discipline` and in
`ci-local.sh`), and the `page_is_whole` paging guard PR 1845 also put
into `scripts/opt-level-calibrate.py`, are all unaffected. Two facts
from the dead design are durable and should be quoted forward: GitHub
builds one merge group **per queued pull request**, so merge limits and
batch size are not a CI-cost lever (the mechanism error under PR 1796's
44 job-min/h figure — do not quote that number again), and the
2026-09-04 post-un-sampling measurements (44.8 job-min and 528 s wall
per code-tier run, 5.76 merges/h, 41 % code-tier) are real and reusable.

**The dead wiring in `ci.yml` is left in place and is not this unit's
call.** `on: merge_group` and the `merge_group` exclusion on `renders`
can never fire here; they cost no run and no minute, and removing them is
a workflow edit on a file several lanes touch. The trade is written up
for the orchestrator rather than acted on.

**The fallback for the defect class the queue was chosen over is open
again** — the full push job set plus the per-SHA concurrency design pass,
48 job-min/h, named in `work/ciw/f3-recosting-on-a-public-repo`. That is
not reopened here; it is a ruling for Ev whenever CIW asks it.

## 2026-09-05 — F3's residue, measured twice, and the mechanism is scope not event

`reader_census`'s tree-wide row
(`crates/test-utils/tests/reader_census.rs:538`) reddened `main` twice on
2026-09-04 — `fde85c50` (PR 1829) held for **3 h 00 m 50 s** until
`5a1317e5` (PR 1859); `2a924eb2` (PR 1871) held for **47 m 26 s** until
`5d711eea` (PR 1884). **5 red `pull_request` runs, 35 failed jobs, 4
innocent branches**, and two CIW lanes spent repairing it. Filed as
`tree-wide-guards-outside-the-change-closure`, `needs_ev`.

**The reading this was opened on is false and the item says so.** PR
1871 did not go green *on the census*: run **33927923370** was green on
all 37 checks and **never built the census**. Its job **101201002362**
logs `Extracting 8 binaries` / `808 tests run` where the red runs log 35
binaries and 3017 tests, and the real classifier
(`scripts/ci-filter.py --files` over `2a924eb2^1...2a924eb2`) returns
`CARGO_SCOPE=-p editor-core -p pncad -p pncad-py -p viewer`.
`test-utils` is scoped out of both breaking merges.

The closure is over **dependents**, so a crate is reachable only from
itself and what it depends on. `test-utils` has zero dependencies by
design (`crates/test-utils/Cargo.toml:10`), which makes it **1 of 18**
members — the repository's most tree-wide guard housed in its least
reachable crate. Four more rows share the shape; `geom-core`'s two are
at **2 of 18**.

**What that does to the F3 question.** `ci.yml:582` bases a push run on
`HEAD^1` and diffs `HEAD^1...HEAD`, so a restored `build` + `test` on
push re-draws the merge's own closure — **it would have caught neither
break**. Measured against that: a `test-utils`-only guard row forces no
workspace build at all (cold from an empty target dir: **2.69 s** to
compile, **4.86 s** end-to-end, 3.65 s to run; 0.477 s inside CI's
archive), because the crate depends on nothing. `main`'s push run today
compiles nothing either — `cache-prime`'s only build step is gated on a
cache miss (`ci.yml:2230`) — so the row is additive at ~40 s, not a new
build.

Three options are put to Ev with their real costs and no thumb on the
scale: add a row to the push run (measured ineffective for this class
without `--force-all`), leave F3 and price the fleet as the detector
(tonight's numbers), or a narrow unscoped guard row — which on the
**pull-request** side would have red both PRs before they merged.
Nothing about F3 was touched.

## 2026-09-05 — the change closure reaches tree-wide guards

Ev, in chat: *"oh yeah the closure should reach tree wide guards"*, and
*"don't hand the unit to tcost; you can take it"*. The measurement it rules
on is `work/ciw/tree-wide-guards-outside-the-change-closure.md` (PR #1889):
`scripts/ci-filter.py`'s TIER=closure scope is the dependent closure, so
`crates/test-utils/tests/reader_census.rs` — whose subject is every `.rs` file
in the repository — is in scope for 1 of 18 members, and reddened `main` twice
on 2026-09-04 from PRs that were fully green because the guard was never built
in them. Unit: `work/ciw/closure-reaches-tree-wide-guards.md`.

**Nothing is listed.** `PKGS` is now the dependent closure plus a READ REACH
derived from what each crate's sources open: a path that lands at the
repository root or at `crates/` pins its crate into every non-docs closure, a
path that lands in another member is a read edge keyed on that member's seeds,
and a `.md` a Rust suite opens joins `_consumed_markdown` and leaves the docs
tier. A hand-maintained roster was the alternative and is the one shape the
ruling exists to remove — the sweep in #1889 found five guards, the scanner
found a sixth (`crates/bvh/tests/aggregator_headers.rs`, whose own header says
*"its subject is workspace-wide, so no crate owns it and any home is
arbitrary"*) and a seventh instance one tier over
(`crates/geom-core/tests/flagged_census.rs` reading
`docs/predicate-dimension-audit.md`, which a docs-only PR could break and
never run).

**Derived here**: `bvh, editor-core, geom-core, pncad-py, test-utils`.

**Measured cost, cold, on a 4 vCPU / 16 GB box — the hosted runner's shape.**
The pins add almost no COMPILE, because a dependent closure already drags the
whole graph: 17 of 18 single-seed closures gain zero new crate builds and only
extra test BINARIES. `cargo nextest archive` on PR 1829's real diff: 145.4 s /
22 binaries -> 164.1 s / 28 binaries (**+18.7 s, +13 %**). The worst case is a
viewer-only change, the one closure that gains a compile (`pncad-py`): 43.1 s /
2 binaries -> 73.9 s / 14 (**+30.8 s**). The classifier itself: 0.99 s ->
1.82 s on a code diff, 0.86 s -> 1.70 s on a docs one. **A docs-tier PR run
still compiles nothing** — the reach is read in the closure branch and in
`_consumed_markdown`, both of which are python over `crates/**/*.rs`, and no
cargo invocation was added to the docs path.

**F3 is untouched**, and so is what a `main` push re-gates. `JOB_ROOTS` is
keyed on the dependent closure with the reach subtracted again, so pinning
`editor-core` does not silently switch four named job rows permanently on.

**Announced cross-fence change.** `scripts/ci-filter.py` is in S-TCOST's
`paths` and in CIW's `keep_out`; S-TCOST is open, no `program.md` was edited,
and the PR names it and invites S-TCOST to own the result. Residue:
`work/ciw/reach-cannot-follow-every-ascent.md`.

## 2026-09-06 — the orchestrator changed hands, and the slate was two days stale

CIW's previous orchestrator stopped after PR 1909 (merged 2026-09-05
04:06Z) without a handoff. Nothing was wrong with the work: **all ten
units of `plan.md`'s order had landed**, and unit 11 was closed on
2026-09-04 as an avenue that does not exist. What stopped was the
bookkeeping, and from outside the program that reads as a closed
program with files left behind — which is how the gap was found.

**Thirteen rows sat at `review` with their PRs merged.** Every one was
checked against `main` rather than against its PR body before being
closed, because a merged PR is evidence the diff landed and not that the
item is discharged:

| item | PR | what carries it on `main` |
| --- | --- | --- |
| `perf-history-cannot-identify-its-host` | 1722 | `criterion-emit.py:139` `cpu_identity()`, and the two copies |
| `nightly-pin-reading-idiom-four-copies` | 1723 | `nightly.yml:659`, `:660`, `:1091` call `scripts/ci-pin.py` |
| `hosted-renderer-announces-itself-preview-only` | 1739 | `hosted-render-guard.sh:56` |
| `retire-render-automatic-matplotlib-fallback` | 1745 | `render.sh:792` refuses and exits 1 |
| `mirror-parity-never-compares-flags` | 1759 | `check-ci-mirror-parity.py:284` `FLAG_EXEMPT` |
| `geom-brep-test-unused-edgedescription-import` | 1795 | `ci.yml:2109` `clippy-all-features` |
| `reinstate-full-configuration-runs` | 1823 | twelve `test (…)` jobs; `--selftest` asserts it |
| `doc-gate-two-unread-axes` | 1847 | `doc-gate.sh:348` and its two self-test arms |
| `klint-row-still-sampled` | 1850 | `ci.yml:460` fans five legs |
| `klint-memory-false-after-unsampling` | 1855 | `memories/agent-lane-operations.md` |
| `delete-config-trailer` | 1868 | no `CI-Config` reader survives |
| `closure-reaches-tree-wide-guards` | 1909 | `ci-filter.py:988` `_read_reach()` |
| `tree-wide-guards-outside-the-change-closure` | — | closed by 1909 under Ev's 2026-09-05 ruling |

`delete-config-trailer` carried no `pr:` at all; it has 1868 now.

**One row does not close, and it is the one the board was hiding.**
`f3-recosting-on-a-public-repo` delivered its measurement and merged
(PR 1796), and the three options it recommends were put to Ev on PR
1889 — which was then **merged, unanswered**. Ev does not scan merged
PRs (`memories/orchestration-model.md`), and the item never set
`needs_ev`, so the question is absent from `STATUS.md`'s needs-Ev queue
as well: asked in a place nobody reads, and invisible in the place that
lists what is waiting. It is `open` with `needs_ev: true` as of this
entry, and the question needs re-asking somewhere it can be answered.

**A finding, in passing.** `rustdoc-d-warnings-breakages-outside-the-doc-gate`
opens by saying `SweepStrategy::Idealized` "is gone or renamed". It is
not: it is at `reduce.rs:84` behind `#[cfg(feature = "sweep-testing")]`,
which makes both of its sites instances of the in-half broken link unit
9 accepted permanently, not documentation rot. The bullet list also
missed `reduce.rs:18`. Corrected in the item; six sites survive there as
a real `--document-private-items` question.

**Review posture is unchanged** (Ev, 2026-09-06, restating 2026-09-04):
no A/B protocol, one subagent style review per unit, and a correctness
reviewer only where a unit earns one — named in its PR with the reason.

## 2026-09-06 — the second slate, re-read against the tree

The 2026-09-04 re-read moved six rows by auditing them against the tree
rather than inheriting them. The same pass over the 21 rows the first
slate's own lanes filed moves four, and the reason is the same one every
time: the units landed **after** most of these were written, and an item
does not notice when its premise is fixed.

**Two are already discharged.**

- `closure-tier-scope-hides-whole-tree-census-tests` asked for exactly
  what PR 1909 built (its option (c)). Measured, not inferred: a
  `crates/profile/src/path/arc_fillet.rs` change now scopes in
  `geom-core` and `test-utils`, so `bounds_census.rs` builds and runs;
  the smallest closure in the tree (`crates/viewer/src/tree.rs` alone)
  still pins `bvh, editor-core, geom-core, pncad-py, test-utils`.
- `probe-interval-lane-has-no-clippy-row` asked for a clippy row over
  `--features probe,interval`. `clippy-all-features` (`ci.yml:2109`) is
  a superset of that point, `geom-brep` declares both features
  (`Cargo.toml:15,22`), and PR 1795 trimmed the same four imports this
  item names. **It and `geom-brep-test-unused-edgedescription-import`
  are one finding filed twice**, by two lanes that could not see each
  other — the duplicate shape `implementer-discipline.md` §6 describes,
  landing inside a single program's own slate. Unit 6 was dispatched
  from one of them and nobody noticed the other was discharged too. It
  cost two days of a phantom row; it could as easily have cost a second
  implementation.

**Two lost half their premise to the un-sampling**, which is the
un-sampling working. `ci-draw-can-hide-a-compile-break-on-main` is named
for a draw that no longer exists — PR 1823 and PR 1850 made both lanes,
all three eps rows and all five k-lint unifications unconditional, so
the instance it was filed on cannot recur on a PR run. What survives is
that a `main` push still compiles nothing, which is F3 and is Ev's.
`detached-demo-workspaces-are-gated-only-by-a-sampled-row` keeps half 1
(a detached root is invisible to the `--workspace` check a lane runs
locally) and loses half 2 (the demos step rides `dev-default`, which now
runs on every code-tier run). Both parked or re-scoped rather than
closed: a stale title is not a discharged finding.

**The nightly reading is taken, and nothing is red.** Ev's direction on
2026-09-04 was to read the scheduled run rather than force a dispatch.
Run `33957138686` (2026-09-05 09:07Z, `success`) executed all three
demoted rows, read at the STEP level because a green job over a skipped
step is this class's whole failure mode: `corrupt input (release
profile)` 09:08:40→09:09:38, `rustdoc (gate, every root)`
09:08:42→09:12:53, `python suite (ungated re-take)` 09:09:55→09:10:21.
No repair jumps the queue. What the item is actually for — a demotion
verified AT the demotion — is untouched and is now better evidenced:
three rows ran unattended two nights late and happened to be correct,
and nothing in the tree would have said so if they had not been.

**One live defect confirmed by measurement rather than by reading.** A
`crates/geom-core/src/lib.rs` change classifies `RUN_PNCAD_PY=false`
while `pncad-py` is in `PKGS` — the crate is built as a cargo target and
the suite that exercises it is skipped. This is not something 1909
changed: `JOB_ROOTS` is keyed on the dependent closure with the reach
subtracted again, deliberately, so the reach never switches a named job
row on. `implementer-discipline.md` §2 tells implementers the python
suite runs on every code-tier run. One of the two is wrong.

The second slate and its order are in `plan.md`. Seven units, the
posture unchanged, and units 2 and 4 are the two that look likely to
earn a correctness reviewer beside the style one.

**Addendum, same day.** `main` moved 74 commits under this re-read: Ev's
tracker-wide cut of 2026-09-06 routed `work/issues/` and opened BLEND,
EVAL, GATES and METER. Two of those touch CIW.

- **GATES takes `scripts/gates/*`**, and its `keep_out` leaves
  `.github/workflows/*` and `local-scripts/*` here, with a new gate's
  wiring row as one announced line. That changes unit 3's shape:
  `opt-level-selftest-runs-nowhere`'s fix is a widening of
  `gate-roster.sh`'s scope, which is now GATES' file and an announced
  seam rather than a CIW edit.
- **METER takes `tools/*` and the two instrument documents**, leaving
  `tess_budget_cut.sh`, `tess_budget_sweep.sh` and `k_probe_sweep.sh`
  here — all three are already in CIW's `paths`.

The cut also delivered **a third instance of today's duplicate class,
and this one crossed programs**: `dirty-pr-gets-no-actions-run` (SEAT,
from PR 1910) and `no-ci-run-on-a-conflicting-pr` (PROPS, from the
riders lane) are one finding, filed on 2026-09-05 by two orchestrators
who could not see each other, and routed onto one slate a day later.
Merged: SEAT's survives because it carries the measurement, PROPS' two
instances fold into it, and the population is now three occurrences in
one day — none of them a code conflict. All three were tail-append
conflicts in a `log.md` or `DOC-LEDGER.md`, which is the shape this
repository generates by construction, which is why the class recurs.

Three duplicate pairs in one day (two within CIW's own slate, one
across three programs) is not three accidents. The board is the only
instrument that can see them and only an orchestrator reads it whole.

## 2026-09-06 — unit 1 dispatched: one answer to what `ci.yml` pins

`local-half-restates-ci-pins-as-literals` and
`ruff-pin-read-shares-the-first-match-shape`, together on
`ciw/pin-reconciler`. (`ciw/one-pin-reader` is PR 1723's branch and is not reused.) They are
the two populations
`nightly-pin-reading-idiom-four-copies` did not reach — a value retyped
where nothing reconciles it, and a second first-match-at-any-indentation
reader — and both end at `scripts/ci-pin.py`, which that unit built.

They ride one branch because they are one question asked twice and
because the ruff item's own text hands the `.claude/hooks/session-start.sh`
sites to the other. Splitting them would make each PR argue half a
population.

**Style review only** (the posture Ev restated on 2026-09-06). Neither
moves kernel logic; the risk is in what a reconciler's population
derivation misses, and that is a reviewer question rather than a
correctness-dual one.

Two things the brief carries that the items do not settle, because they
are the judgements the unit exists to make: whether the reconciler
derives its population or writes a roster (the items argue derive, and
say why a roster is the thing this repo keeps learning not to write),
and whether `ci-local.sh:588-589`'s human-facing literal stays a literal
(the item argues it should, and that the check reconciles it rather than
the text reading the pin).

## 2026-09-06 — unit 1 in review: the pin has one reader and its copies have a check

PR #2070, branch `ciw/pin-reconciler`, code-tier run green (37 jobs, 12
`test (…)`, all five `k-lint (gate, …)`; the three skips are the two cache
primers and the nightly interval oracle).

**Both judgements the brief left open went the way the items argued, and both
cost something worth writing down.**

*Derive, do not enumerate.* Claim 11 in `check-ci-mirror-parity.py` walks
`local-scripts/` for every `x.y.z` and reads `ci.yml`'s block through a new
`ci_pin.read_pins`, which shares `read_pin`'s anchoring rather than
reimplementing it. What is still written by hand is the inverse table:
`PIN_FREE` declares the three literals that are NOT pins, so a version literal
added to that tree is an error until someone says what it is. That direction is
the whole difference — a roster of pin COPIES falls behind the tree silently,
a roster of exceptions fails closed and expires like `MIRROR_EXEMPT`. The
admesh floor the item warned about is its first entry.

*One arm was not enough.* A value-only reconciler is blind to a literal that
drifts onto some OTHER pin's value, and this tree has five pins to drift
between. So there is a second, name-anchored arm: a line naming a pinned tool
and carrying a version must carry that tool's current pin, with the tool token
derived from the pin's key. It has its own hole — `ci-local.sh:620`'s "against
the pinned 0.9.140" names no tool — which is exactly what arm A covers. Neither
arm subsumes the other and both are needed; that is written at `PIN_FREE` with
the other four disclosed holes.

*The human-facing literal stayed a literal*, as the item asked, and the reason
is now written where a bumper meets it: `ci-local.sh`'s prereq note says the
versions are checked and by what.

**The ruff reader** now loads `ci-pin.py` by path and calls `read_pin`. The
fixtures did not have to move — the planted ci.yml was already a column-0
`env:` block — and two cases were added at that caller for the shapes the
shared reader exists for.

**Residues, both filed rather than mentioned.**
`session-start-hook-restates-ci-pins` (the `.claude/` copies, which no hosted
claim can reach, and whose fix has to decide what the hook does when the read
refuses) and `seal-oracle-toolchain-read-first-match` (turned up by the
third-idiom arm of the sweep: `sed … | head -1` against `Cargo.toml`'s
`rust-version`, a different source of truth with the same shape).

**What the sweep could not match** is in the PR body and, for the part the next
author needs, in the two item files: a paraphrased pin, a version written in
another form, and every source of truth that is not `ci.yml`'s `env:` block —
`rust-toolchain.toml`, `Cargo.toml`'s MSRV, the FreeCAD AppImage pin. The
provenance prose in `scripts/` and the workflows ("verified against the pinned
0.9.140") was found and deliberately left alone: those sentences record what
was measured, and making them track a bump would falsify the record. That is
why claim 11's tree is `local-scripts/` and not `scripts/`.

## 2026-09-06 — unit 1's fix pass: the reconciler's own subject was escaping it

PR #2070 head `a08b32462`, code-tier run green (37 jobs, 12 `test (…)`, five
`k-lint (gate, …)`), verified at step level: `pin reader selftest`, `CI half
parity`, and `python lint` all green in the `mirror` job.

**No MAJOR from either review, and four MINORs that were all real.** Two of
them are worth keeping.

*The most literal restatement possible was escaping the check written to catch
restatements.* `NEXTEST_VERSION=0.16.0` in a local script passed arm A (0.16.0
is sccache's pin) and passed arm B (the derived token `nextest` was matched
with `_` as a word CHARACTER, so it did not match inside the key). Both
reviewers reached it independently from different directions. The fix is small
— every underscore-separated part of the key, case-insensitive, `_` a boundary
— and the lesson is not: the shape a check is written for is the shape its
author has stopped looking at.

*A silent truncation under a loud refusal.* `read_pins` was documented as
inheriting every refusal `read_pin` carries. It inherits the per-KEY ones; the
BLOCK's own edge was a flush-left `#`, where `read_pin` refuses and `read_pins`
just returned the entries above it — and claim 11 then issues a confident,
wrong arm-A red for every restatement of the dropped pin. The correctness lane
found five mutations of that anchoring surviving both self-tests, one of them
returning a job-level pin as the workflow's. Every fixture's block happened to
end at a blank line or EOF, so the edge was never exercised. **A fixture set
that agrees with itself about where the interesting line is will agree with the
code about it too.**

**Also done:** the population is git's index rather than a directory walk
(`*.local.*` is in this repo's `.gitignore` — a walk reds a developer's gate
over a file the repo told them was theirs); `PIN_FREE` gained an inversion
guard and now excuses arm B; the loader is one documented idiom with both
callers catching every exception; `check-python-lint.py`'s pin cases run before
`resolve_ruff` (below it they never ran on any box whose ruff differs from the
pin — which is the box this row exists for); `ci.yml:313` stops restating the
pin's value in the comment above it.

**The blind-spot list lost its count.** It said FIVE; a style lane planted ten
shapes and found four it did not contain, plus one it described wrongly. A
stated blind spot is a work order; a COUNTED one reads as completeness and is
worse than silence when it is short. It is now uncounted, corrected, longer,
and says so.

**Residues filed rather than mentioned:** `session-start-hook-restates-ci-pins`,
`seal-oracle-toolchain-read-first-match`, and now
`pinned-version-named-in-present-tense-prose` — the review was right that
"measured against THE PINNED 0.9.140" asserts what is pinned now, which is a
different sentence from a record of what was measured, and only the second is
correct to leave alone.

**One fence to route:** `scripts/ci-pin.py` is in `work/meta/program.md`'s
`paths` (META opened 2026-09-04, after this unit was dispatched). This PR
changes it, because a shared enumerating reader is what the reconciler stands
on. Announced in the PR body and named to the orchestrator; the file is META's.

## 2026-09-06 — unit 2 dispatched: the python suite on a closure run

`closure-tier-skips-python-suite-on-geom-core-changes`, on
`ciw/python-suite-closure`. Measured at the re-read rather than taken
from the filing: `crates/geom-core/src/lib.rs` classifies `TIER=closure`
with `RUN_PNCAD_PY=false` **while `pncad-py` is in `PKGS`**. So the
wheel crate is built as a cargo target and the suite that exercises it
is not run.

That reading matters for the fix, because it rules out the obvious one.
PR 1909's `JOB_ROOTS` subtracts the read reach again, deliberately, so
that pinning a crate into the closure never silently switches a named
job row permanently on. Widening the reach therefore cannot fix this and
should not be attempted: the seam is between the cargo scope and the
job-row signal, and the fix belongs on the signal.

**Style review plus a correctness reviewer** — the second one earned,
and the reason named in the PR: this changes what a hosted run executes,
on the file S-TCOST owns, and the failure mode of getting it wrong is a
gate that runs less than the tree says it does. That is the same class
as the defect.

**Announced cross-fence change**: `scripts/ci-filter.py` is S-TCOST's by
this program's `keep_out`. Precedent for how to do it is PRs 1868 and
1909 — the PR names the owner, says what moved, and invites S-TCOST to
own the result.

The unit may also conclude that the *doc* is what is wrong —
`docs/prompts/implementer-discipline.md` §2 asserts the python suite
runs on every code-tier run — but only with a cost number attached, and
not on the strength of the filter being harder to change than the
sentence.

## 2026-09-06 — unit 2 delivered: the python suite on a closure run (PR 2071)

The defect re-measured at merge base `e6e27e27b`: a
`crates/geom-core/src/lib.rs` change gives `TIER=closure`,
`PKGS` holding `pncad-py`, `RUN_PNCAD_PY=false`.

**The filter was the wrong half**, and the doc was stale beside it. The
axis keeps the seed shape Ev ruled on and its seed SET is widened from
`{pncad-py, pncad, editor-core}` by every workspace member the façade
names at the top of `crates/pncad/src/lib.rs` — derived there, `pub mod`
read as well as `pub use` so the narrowed `pncad::profile` is not lost.
Fails closed: a façade naming no member Bails and the suite runs.

**What decided it was the cost number the doc answer needed.** The
`python suite` job takes 115–125 s, needs only `filter`, and finishes
692–917 s before the run ends — 35 code-tier runs, jobs API, 2026-09-06;
run wall clock 856–1302 s, set by the serial build → test chain. It is
off the critical path, so turning it on adds zero wall clock, and wall
clock is the currency on a public repository. The C3 argument that a
compile break reds the ordinary rows survives — `clippy
(--all-features)` lints `-p pncad-py` at the `python` feature every
code-tier run — but the `crates/pncad-py/tests/*.py` assertions run in
no other job, and those are the suite's subject.

The reach was not widened, as the dispatch required: `_read_reach` and
`JOB_ROOTS` are untouched and the fix sits on the signal.

Two findings outside the fence went into the PR body, not into another
program's slate: ci.yml's `python-suite` clippy step still claims that
half was "linted by NO row" (`clippy (--all-features)` lints it), and
`work.py territory` reports zero cross-fence paths for a branch editing
a file named in its own program's `keep_out`, because it reads `paths`
only and `keep_out` is prose.

### 2026-09-06 — unit 2, fix pass: the seed set comes off the graph, not the façade

Both reviews landed the same MAJOR on the first attempt, and it was
right: deriving the seed set from the members the façade NAMES at its
top level shipped the original defect one re-export deeper. `bvh` is
named nowhere in `crates/pncad/src/lib.rs` and reaches Python anyway —
`crates/editor-core/src/lib.rs`'s `pub use bvh::Ray`,
`crates/pncad/src/select.rs`'s re-export of it, a `#[pyclass] Ray` in
`crates/pncad-py/src/py/pick.rs`, and 37 uses in
`crates/pncad-py/tests/test_picking.py`. Worse, the premise selftest
REQUIRED `bvh` to stay out, so the correction had to pay for the pin.
Top-level naming is sufficient for reach and not necessary; the
docstring promised reach and the code computed spelling.

**The set is now `pncad-py`'s non-dev dependency closure**, from
`cargo metadata`. No regex, no `FACADE_LIB`, no hand-list, and the
`pub use X as Y` / `pub use X::{…}` blind spot the style review found
disappears rather than being patched. `_member_graph` now returns two
edge maps: the change closure walks upward where dev edges count
(`cargo test -p X` builds them), and this walks downward where they do
not (`maturin build` compiles no test target), which is what keeps
`test-utils` out.

**This is C3's closure condition restored**, up to dev edges — `seed
under pncad-py` and `pncad-py in dependents(seed)` are one statement
read from two ends — and every site that describes the axis now says
so. The measurement is what licenses it and it has one home,
`docs/CI-MINUTES-2026-08.md`'s entry of 2026-09-06; the other sites
cite rather than restate.

**The failure arm has a test now.** Both mutations the correctness lane
found green — the arm answering `false`, and dropping the missing-member
`Bail` — red the new case, which sits in the viewer fixture because that
workspace has no `pncad-py` in it. The old blocks asserted only the
other key there, which is why the hole existed.

Verdicts after the fix: `geom-core`, `bvh`, `verbs`, `profile`,
`quantity` true; `viewer`, `test-utils` false.

Premise sweep (the class this repo keeps re-finding): the always-run
verdict step in `ci.yml`, its `python-suite` job header and its
clippy-siting note, two sites in `nightly.yml`, `ci-local.sh`, the
discipline doc and `docs/CI-MINUTES-2026-08.md` all carried the
three-name set or the "façade keeps `bvh` interior" reading. All
rewritten; the minutes ledger gets a new dated entry rather than an
edit to the 2026-09-03 one. `ci.yml`'s "that half was linted by NO row"
was stale in the other direction — `clippy (--all-features)` reaches it
— and now says what the `python`-alone row actually adds.

**Retraction from the first pass of this unit.** The claim that
`scripts/work.py territory` is blind to a `keep_out` fence is withdrawn:
the zero it returned was taken on an UNCOMMITTED tree, and `territory`
diffs `origin/main...HEAD`. On the committed branch it names both
cross-fence paths — `scripts/ci-filter.py` (tcost) and
`docs/prompts/implementer-discipline.md` (meta), the second of which the
first pass never announced because of the same false reading. Run it
after committing.

## 2026-09-06 — unit 2 reported; two findings placed, one held for the fix pass

Unit 2's lane took the filter answer, not the doc-only one, and the cost
number is what decided it: the `python suite` job is `needs: filter`
only, runs 115–125 s, and finishes 692–917 s before a code-tier run ends
(run wall clock 856–1302 s, set by the serial build → test chain), so
the wall clock it adds is **zero** and wall clock is the currency. The
doc moved too, because §2's sentence had stopped being true on
2026-09-03 either way.

Both reviews are out: the style lane, and the correctness lane this unit
earned — named in the PR with its reason, which is that the unit changes
what a hosted run executes, on S-TCOST's file, and a wrong answer here
fails silently in exactly the way the defect did.

**Filed on META's slate**: `work/meta/territory-is-blind-to-keep-out`.
`work.py territory` reported 0 cross-fence paths for a branch whose
subject is an edit to a file CIW's own `keep_out` gives to S-TCOST,
because `territory` reads `paths` globs and `keep_out` is prose. Every
implementer brief tells a lane to run that check and address what it
names; on a declared-fence crossing it names nothing. Filed straight
onto META's slate rather than routed — the owner is unambiguous
(`scripts/work.py` is in META's `paths`) and `work/README.md`'s
2026-09-04 rule says a finding goes where it belongs without the owner's
permission.

**Held for unit 2's own fix pass, not filed**: `ci.yml`'s comment block
above `clippy (pncad-py, python feature)` (`:3749-3757`) says *"on a PR
whose seeds miss {pncad-py, pncad, editor-core} the row does not run"*
and that a change reaching `src/py/` through `quantity` or the
re-exported kernel *"seeds nothing"*. **The lane's own diff falsifies
both sentences** — those crates seed the axis now. That is not a
follow-up item; it is reviewer question Q4 (did this change invalidate a
premise something else cites) landing on the diff that caused it, and it
goes back to the lane with the reviews.

## 2026-09-06 — unit 1 reported; both units under review, and one routing debt recorded

Unit 1 (PR 2070) took the reconciler shape the item argued for rather
than a substitution, and inverted the hand-written part: `PIN_FREE`
declares the three literals that are NOT pins (the admesh floor, a
rustfmt version in a hook, `0.0.0` crate versions), so an undeclared
literal is an error and a declaration whose literal disappears is also
an error. The population is an `os.walk`, not a roster. `ci-local.sh`'s
human-facing install line stays a literal, checked rather than
rewritten, which is what the item asked for.

**Both units are getting a correctness reviewer beside the style one,
and unit 1's is a departure from this program's default worth stating.**
The posture is style-only unless a unit earns more (Ev, 2026-09-06).
Unit 1 earns it not for complexity of logic but for **blast radius**: it
adds a gating claim whose population is derived by walking a directory,
so a false positive reds every PR in the repository and the surface is
every file anyone adds under `local-scripts/` in future. A checker that
is wrong in that direction is worse than the drift it detects.

**A routing debt, recorded now and payable at unit 2's merge.** Two OPEN
items on LIB's slate cite the python suite's three-name seed set as
current:

- `work/lib/pncad-py-python-feature-clippy-lane-is-red.md:104`
- `work/lib/the-python-feature-half-of-pncad-py-is-linted-by-no-ci-row.md:109`

Unit 2 moves that premise under them. One-file-one-item means CIW does
not edit them (META's `keep_out` states the rule: a stale citation in
another program's slate is routed to its owner, never fixed across the
fence). **This orchestrator runs on a remote box with no away-channel
monitor and no `gh`**, as PROPS, SHELL and TOPO record for themselves, so
the route available is the PR body plus this line — and neither is a
slate. Stated as a debt rather than as a discharge: if unit 2 merges and
nobody has told LIB, the citations are stale and the only record is
here.

## 2026-09-06 — two retractions, both this orchestrator's

**`work/meta/territory-is-blind-to-keep-out` is withdrawn and its file is
deleted before it ever reached `main`.** The premise was false.

The finding was that `work.py territory` reported 0 cross-fence paths for
a branch editing `scripts/ci-filter.py`, and my explanation was that
`territory` reads `paths` globs while `keep_out` is prose. The
explanation was plausible and the observation was an artefact: unit 2's
lane had run `territory` on an **uncommitted** tree, and `territory`
diffs `origin/main...HEAD`. The lane found this itself on the fix pass
and retracted it.

Re-taken here on the committed branch, and it is right about everything:

    scripts/ci-filter.py: owned by tcost
    docs/prompts/implementer-discipline.md: owned by meta
    .github/workflows/{ci,nightly}.yml, local-scripts/ci-local.sh: owned by ciw

`scripts/ci-filter.py` **is** in S-TCOST's `paths` — I asserted it was in
no program's `paths` and did not check. The check works; it also caught a
**second** cross-fence edge (`docs/prompts/*` is META's) that the unit's
first pass had missed entirely, which is the opposite of the failure I
filed. META already holds a real and different blindness in
`territory-cannot-see-a-path-two-programs-both-claim`; nothing here adds
to it.

**The mistake worth naming is mine, not the lane's.** I verified the
`bvh` finding hop by hop before acting on it and took the `territory`
finding on trust in the same adjudication, because one looked like a
claim about the kernel and the other looked like a claim about a tool. A
finding filed onto another program's slate is the one that most needs the
check: they cannot see the branch it came from.

**The LIB routing debt recorded above is also withdrawn.** Both items —
`work/lib/pncad-py-python-feature-clippy-lane-is-red` and
`work/lib/the-python-feature-half-of-pncad-py-is-linted-by-no-ci-row` —
are `status: closed`. A dated citation inside a closed item is a record
of what was true when the work was done, not a live thread, so there is
nothing to route and no debt to pay at unit 2's merge.

## 2026-09-07 — units 1 and 2 merged, and closed the same day

PR 2070 (`cd7f03a4`) and PR 2071 (`1cc774c9`). Both verified on `main`
rather than on their branches: `crates/bvh/src/lib.rs` classifies
`RUN_PNCAD_PY=true`, and `check-ci-mirror-parity.py` passes with claim 11
in its summary.

**Unit 2 needed `main` merged in first**, and the conflict was
`work/ciw/log.md` — a tail-append collision, both sides appending
same-day entries, no code involved. That is the third instance today of
the shape `dirty-pr-gets-no-actions-run` is about, and this one is on
this program's own log. Resolved by keeping both threads; the whole tree
was swept for markers and the battery re-run on the MERGED tree rather
than on either diff, which is where `check-ci-mirror-parity`'s claim 11
was seen passing over unit 2's edits to the file it now polices. A run
was confirmed to have STARTED on the resolved head before the merge —
the resolution came out of a conflict, and a conflicting PR gets no
retroactive run, so "no run" and "queued" look identical.

**Closed the same day, deliberately.** This program's slate was found
two days stale on 2026-09-06 because thirteen rows sat at `review` with
their PRs merged; leaving three more there would have been the same
failure by the same orchestrator inside one week. The disposition of
each is in its own file.

Residues the two units filed, all open on this slate and none of them
disclosed-only: `session-start-hook-restates-ci-pins`,
`seal-oracle-toolchain-read-first-match`,
`pinned-version-named-in-present-tense-prose`,
`python-suite-axis-skips-only-two-members`.

## 2026-09-07 — F3 ruled: no post-merge run, and three rows close on it

Ev, in chat: *"i'd be somewhat inclined to skip the post-merge run, just
because i don't think anyone would actually check it"*, confirmed as the
ruling. **F3 stands and the push job set is not restored.**

This closes what the 2026-09-04 ruling left dangling. That one declined
the push gate *in favour of* the merge queue; the queue turned out to be
unavailable to a user-owned repository, so the decline had to be re-taken
on its own terms, and it has been. The reason is a reader rather than a
cost — minutes are free, and the objection is that a detector nobody
reads is not a control.

**The program had already produced the evidence for Ev's argument while
the question was open**, which is worth recording because it is the
strongest thing said on either side: `nightly-demotions-have-never-run`
exists because three rows demoted to the nightly ran unattended for two
nights and nobody looked. Their first reading was taken on 2026-09-06 by
this orchestrator, going deliberately to the jobs API because an item
told it to. A red push run would land in exactly that place.

**Where the options table was arguing the wrong benefit, and this is the
part that survives the ruling.** It prices *detection*. Both 2026-09-04
instances were detected, quickly, by lanes tripping over a red `main` —
F3's stated compensating control working as written. What they cost was
**attribution**: 42 red runs on 20 branches, four innocent branches, and
two agents diagnosing the same one-line break in the same hour, each
paying the diagnosis independently because it is invisible from inside a
single PR. A push run's value was never that someone would watch it; it
was that the red would be attached to the merge that caused it.

Opened as `inherited-red-is-not-attributed-to-its-merge`: not a gate,
nothing on a green run, no watcher — it lands where a person is already
looking, which is why it survives the ruling rather than being closed by
it. It automates a convention that already exists by hand (Ev,
2026-08-31: an inherited red does not block the merge but must be
annotated with its issue, and the causing lane owes the fix), and it is
opened with three unmeasured numbers named — the cost of reproducing on
`main`'s tree, how much of the value the cheap "it is on the tip too"
version buys, and whether the class fires often enough to be worth
having. **Not dispatched until those are taken**; two samples in one day
is not a rate.

Closing three rows on one ruling tripped `work.py lint`'s fired-trigger
error, exactly as designed — two rows parked on a trigger that had just
closed. All three are this program's, so they close in the same PR,
which is the case the rule's accepted cost (Ev, 2026-09-04) is about.

## 2026-09-07 — unit 3 dispatched: a demotion verified at the demotion

`nightly-demotions-have-never-run` and `opt-level-selftest-runs-nowhere`
on `ciw/demotion-verified`. One class from two directions: a row that has
never been shown to execute, and a guard that has never been shown to
fire.

**Pre-dispatch checks, because the slate was written a day ago.**

- Both rows still open, and `scripts/gates/gate-roster.sh` still does not
  reach `scripts/opt-level-calibrate.py`.
- **PR 2077 (`gates/whole-file-skips`) is live on `gate-roster.sh`.**
  That changes the unit's shape: the systemic fix — widening the roster's
  scope so the "a guard that has never been shown to fire is not a
  guard" rule reaches the file it is about — is GATES' file AND is under
  an open PR, so it is not this unit's to take. The instance fix is
  entirely CIW's ground: nothing anywhere invokes `--selftest`, and the
  workflows are ours. The brief says take the instance, announce the
  systemic half to GATES, and do not touch their file.
- **Two more nightlies since the 2026-09-06 reading**, both `success`:
  run 16 (2026-09-06) and run 17 (2026-09-07). Run 16 concluded in
  **10 minutes** against run 17's 27, which is the shape of the `has main
  moved` gate skipping the body — on a day `main` certainly moved. That
  is not what this item was filed about and it may be nothing, but a
  scheduled workflow that skips a night is the same family as a demoted
  row nobody reads, so the brief asks for it to be read rather than
  assumed.

**Style review only.** Neither half moves logic; the deliverable is a
convention plus one invocation, and the risk is in what a parity claim
would over-reach into rather than in a subtle bug.

## 2026-09-07 — unit 3 delivered (PR 2124)

Both items to `review`. The unit is one class from two directions and it
lands as three things.

**One invocation.** `scripts/opt-level-calibrate.py --selftest` runs in
`ci.yml`'s `discipline`, mirrored in `ci-local.sh`. Sited **per-PR, not in
the nightly** — the item offered two nightly sites and neither survives the
unit's own sentence, that a guard sited only in a scheduled workflow is
exercised only on a schedule. Sited in `discipline` rather than `mirror`
because the script's inputs are `scripts/*.py`, which is not a docs-tier
class, so the change set that can break it is the change set that job runs
on. The path's `MIRROR_EXEMPT` entry expired and is deleted.

**One claim, and one refused.** The parity claim the item hoped for — a row
no schedule has ever fired — asks about run HISTORY and would need the
Actions API, so it is not built: a check that needs the network fails on a
fork, offline and in the local half, and an honest sentence beats a claim
that only works hosted. The tree question next to it IS built:
`check-ci-mirror-parity.py` CLAIM 12 refuses a `--selftest` mode outside
`scripts/gates/` that nothing invokes. Proven red by mutation on the real
tree, four selftest cases. `gate-roster.sh` untouched; the widening of ITS
scope is announced to GATES in the PR body with its citations.

**One convention.** `implementer-discipline.md` §2: a demotion is verified at
the demotion, and the same rule one level in for selftests. Announced to META
— CIW's standing clause is about §2's run-facts and this is a convention.

**The 10-minute nightly was not the gate skipping.** Read at the job list:
runs 16 and 17 both have 13 jobs and both ran the body. The whole 17-minute
delta is `opt-level calibration`'s weekly-or-on-drift cadence — on 09-06 the
measured arms skipped (job: 23 s), on 09-07 they ran 25 minutes. All three
demoted rows executed and passed at STEP level on 09-06 too. No item; the
finding is recorded in `nightly-demotions-have-never-run`'s disposition so the
next reader does not re-derive it.

**Residue filed**: `criterion-selftest-nightly-only` —
`scripts/criterion-emit.py --selftest` is invoked only from `nightly.yml`,
the same class one step milder, and its comment cites the calibrator as the
precedent for that siting.

## 2026-09-08 — unit 3 fix pass

Both reviews landed two MAJORs, both in the new claim and both reproduced on
the real tree; the rest of the unit held.

**The claim counted `local-scripts/` as a caller**, and every hosted job
prunes that tree — so a selftest running in NO CI passed, and the battery
pinned that shape as an `_ok_case`. **And it matched one physical line**, so a
`for` loop or a continuation in one `run:` block red two scripts with a false
message. Second unit running on this program to ship its own defect one level
in and pin it with a selftest; the rule taken from it is that a case pinning
the boundary a unit is about gets checked against the failure the unit exists
to prevent, not against the behaviour just written.

**Shape taken: folded into claim 4** rather than kept as claim 12 or dropped.
Fixing MAJOR-1 removes the caller population that made it a separate claim —
callers are workflow files, which claims 1 and 9 already read — so what is
left is claim 4's population, claim 4's `SCRIPT_RE`, claim 4's closure, and one
extra question. It is now claim 4's second arm, in claim 4's loop. That also
ends the contradiction with claim 11, which had landed the day before arguing
that a population must be git's index and not a filesystem walk: there is no
walk any more.

**Battery**: `.py`, `.sh` and `demos/` declarers (the first version could not
see the file class of the live defect), a caller commented out in place, a
local-only caller, a mode named in another script — and four accepted shapes,
including the loop and the continuation and a `scripts/gates/` member whose
uninvoked selftest is the roster's finding, not ours. Six mutations of the
checker itself, all killed.

`nightly.yml`'s criterion comment said this calibrator "sets the precedent
that those are not PR-gate rows" — false after this unit. Rewritten in place
to point at `criterion-selftest-nightly-only`.

## 2026-09-08 — unit 3 merged and closed; a pattern named

PR 2124 (`d5aba033`). The selftest that ran nowhere runs in `discipline`;
the demotion convention is prose in `implementer-discipline.md` §2 with
its own lack of enforcement stated at the paragraph; and the class got
**claim 4's second arm** rather than a claim 12.

**Both MAJORs were in the check built to prevent them, and that is the
finding worth keeping.** The first version of the arm treated a
`local-scripts/` line as a caller — and every hosted job deletes that
tree at checkout, so a selftest running in **no CI at all** passed it.
Worse, a selftest case pinned that as correct (`_ok_case`). The second:
a `for` loop over two scripts in one `run:` block red both with a false
message, on a matcher that required path and flag on one physical line,
in a file that already carries `_join_continuations` for exactly that.

**This is the second unit in a row on this program to ship its own
defect one level in and pin it with a selftest.** Unit 2's
`_selftest_facade_premise` REQUIRED `bvh` out of the python-suite seed
set, and `bvh` was the counterexample both reviews found. Here
`_ok_case(selftest_run_locally)` asserted the hole. The shape is the
same both times: a case written by asking *"does the checker do what I
just built"* rather than *"does this shape survive the failure the unit
exists to prevent"* — the lane's own words on the fix pass. It is not a
lane defect; two different lanes did it, so it is a property of how these
units are written, and the reviews are what caught it both times. Worth
saying plainly rather than filing: the correctness lane is earning its
place on units that build gating machinery, and this program should keep
assigning it on that trigger rather than on a guess about complexity.

**Verified by the orchestrator rather than taken from the report**,
because the MAJORs were serious: dropping the hosted row while keeping
the local one now reds with a message that says why local does not
count, and the `for`-loop refactor is silent. Both re-run by hand on the
merged head.

**The fold decided itself.** Fixing MAJOR-1 means a caller is a workflow
and nothing else, which deletes the `os.walk` of `local-scripts/` — and
with it the contradiction against claim 11's population rule, which had
landed in the same file two days earlier and argues the population must
be git's index. What was left was claim 4's loop with one more question
in it, so that is where it is written. No file in this repo now walks
`local-scripts/` outside git's index.

Where the lane went further than the review asked, with the trade stated:
matching is over the whole `run:` block rather than a joined line,
because joining continuations alone does not fix the `for`-loop repro.
Coarser, under-reports rather than false-reds, three blind spots
disclosed at the function — the right direction on `reachable`'s own
posture, since a check that reds a correct change gets routed around.

Residue: `work/ciw/criterion-selftest-nightly-only` — `criterion-emit.py
--selftest` is invoked only from `nightly.yml`, so a PR that breaks it
merges green. Same class, one step milder, and the `nightly.yml` comment
that cited this calibrator as its precedent for nightly siting is
rewritten, because that precedent moved today.

## 2026-09-09 — unit 3's close-out was a day late, and unit 4 dispatched

**The close-out of unit 3 sat unopened for a day.** PR 2124 merged
2026-09-08; the branch carrying its two rows' dispositions was pushed and
no PR was ever opened for it, so both sat at `review` with a merged PR
until 2026-09-09 (PR 2260). That is the same staleness this program was
found in on 2026-09-06, recurred at the hands of the orchestrator that
fixed it, and the lesson is narrower than "be careful": **pushing a
branch is not landing it, and this program's own board is the only thing
that says which**. A row at `review` whose PR has merged is the shape to
grep for at every session start, not just when taking a program over.

## Unit 4 dispatched: the roots a `--workspace` check cannot reach

`gui-wasm-build-is-not-gated-at-all` and the surviving half of
`detached-demo-workspaces-are-gated-only-by-a-sampled-row`, on
`ciw/unreachable-roots`. One shape twice: a cargo root that the check a
careful lane actually runs cannot see.

**Premises re-verified on today's tree** rather than inherited from the
2026-09-06 slate, because `main` moved ~1730 commits in a day:

- `ci.yml:2030` still carries `--exclude viewer` on the wasm row (the
  citation has moved twice now: `:1646` when filed, `:1936` on 09-06,
  `:2030` today — the finding is stable, the line number is not).
- `Cargo.toml:22` still excludes `demos` from the workspace, so
  `cargo clippy --workspace --all-targets` still cannot reach
  `demos/tour` or `demos/wild`.

**The `[ev]` shape question is settled in advance** (Ev, 2026-09-09, in
chat): take the seed-keyed treatment, not a flat row. Ev's
viewer-CI-posture ruling refuses a permanent per-PR bill for the
eframe/wgpu graph on every kernel change; `clippy-all-features`
(`ci.yml`) already does the seed-keyed thing and is the precedent to
follow. A flat row would need Ev and this one does not.

**Style review, plus a correctness reviewer if the unit builds a gate.**
That is the trigger this program is now using — named on 2026-09-08 after
two units in a row shipped their own defect one level in and pinned it
with a selftest. If the deliverable is workflow rows only, style is
enough; if it grows a check with a derived population, the second lane is
automatic rather than a judgement I make late.

## Unit 4 delivered: one row built, one finding that resolves to a sentence

PR 2263, on `ciw/unreachable-roots`. The two halves went different ways
and that is the unit's result rather than a shortfall in it.

**The wasm half is a row.** `ci.yml`'s `fmt` job grows
`wasm32 check (viewer app feature - the browser entry point)`,
seed-keyed on `run_viewer_toolkit` beside the three toolkit rows that
already read that axis, with its verdict printed in both branches of the
step that already prints one. Mirrored in `ci-local.sh` as
`wasm32 check (viewer app)`, unconditional there per that file's
standing asymmetry.

Reproduce-then-catch, on hosted CI and in that order:

- run `34373755002` on `ff658559` — PR 1741's `E0599` planted back into
  `run_web`, no new row: **green**, all 37 jobs, twelve `test (…)` and
  five `k-lint (gate, …)`. The viewer axis was TRUE on that run, so the
  app-feature clippy row ran `-D warnings` over the same crate and
  passed. The gate was not narrow; it was blind at that target.
- run `34375557117` on `121890d9` — same plant, row added: **red at
  exactly one step**, `E0599: JsValue doesn't implement Display`,
  `crates/viewer/src/app.rs:1990`.
- the plant is then removed and the branch is green again.

Cost when the key fires: the step is 53-57 s across four runs. No job
delta is quoted — the `fmt` job read 342 s without the row and 307 s
with it, because `rustdoc (gate)` in the same job moved 106-126 s over
the same four runs. Nothing at all on the runs the axis turns off.

**The demos half builds nothing, deliberately.** `ci-local.sh` already
runs `demos/tour` and `demos/wild` fmt+clippy (`demos_hygiene`), and the
hosted `k-lint` steps have run on every code-tier run since 1850. So the
tooling was right on both sides and the gap was a habit: a lane runs
`cargo clippy --workspace --all-targets`, which reaches none of the five
excluded cargo roots. The fix is one bullet in §2 of
`docs/prompts/implementer-discipline.md` naming those roots and the
two-line version of the check. A row would have been a third gate over
work two gates already do.

## Unit 4 fix pass: the row was right, four of its neighbours' claims were not

No MAJOR. The reviewer independently re-took the strong form of the
demonstration from the step records — `clippy (viewer app feature)` ran
`-D warnings` over that crate and passed while the plant was live — so
the sentence that justifies the row holds.

What the pass actually cost was **four premises the row falsified**, none
of which the lane found: `ci.yml`'s "WHAT IS NOW UNGUARDED" paragraph
(`pncad` is now conditionally guarded; fixed here), the `fmt` job header
(its shared property has not been "workspace-wide and filter-blind" for
two changes; restated here), `crates/viewer/README.md`'s "not CI-guarded"
sentence (CHROME's and VIEW's; reported), and — found while checking the
first — the repo's belief that
`RUSTFLAGS='--cfg getrandom_backend="wasm_js"'` is required at all. At
getrandom 0.3.4 the FEATURE alone selects the backend; the flag stays for
recipe-parity with `serve-wasm.sh`, whose own comment is corrected here,
but two viewer documents still assert it is load-bearing and are the
owners' to fix.

**A lesson this program should keep**: a row that compiles something
nothing compiled before is a claim-falsifier, and its diff should be read
as one. Every wrong sentence above was a *true* sentence about the tree
before the row landed.

Two counting defects, same shape. The discipline bullet named "five"
cargo roots against a derivation of seven, and asserted a coverage
uniformity that does not hold (`benches` clippy is nightly-only with no
local mirror; `interval-transcendentals`' is filter-gated). Chasing it
found "six" in five more places inside this program's fence, all stale
since `tools/tess-meter` landed. Every one is now a pointer to
`scripts/doc-gate.sh --print-roots` rather than a number. Filing a count
is filing a thing that goes stale silently — the same lesson unit 1 took
on its blind-spot list, and META's log now carries it too.

## The gate went red under the fix pass, and it is not the unit

Two consecutive runs on `ciw/unreachable-roots` failed at
`install a software Vulkan adapter (lavapipe)` and the two render lanes'
apt steps. **Not this branch.** `lib/loops`, which carries none of unit
4's diff and whose `fmt` job has no such step, fails identically in runs
`34383262029` and `34385213731`. The cause is a hash-sum mismatch on the
runner image's `google-chrome` apt list, which makes `apt-get update`
exit non-zero even though every package these steps need was fetched.
`main` is blocked by it, not one PR.

Filed as `work/ciw/apt-update-fails-on-the-runner-image-google-chrome-repo.md`
with the four sites, the cross-branch table, and the reason the render
lanes' existing three-attempt retry does not help. **Not taken in unit
4**: it is four steps in two workflows and wants a lane that can verify
against a red run rather than a green one.

It cleared on its own about 55 minutes in — run `34388201501` is fully
green, 37 jobs, twelve `test (…)`, five `k-lint (gate, …)`, the new wasm
row and the lavapipe step among them — and the item says so, because a
file arguing from a red run owes the reader the moment it went green.
The item stays open: an outage indistinguishable from a real red, for an
hour, on every branch at once, is worth removing whether or not this
instance ended.

Unit 4's own row is green at STEP level in both of those red runs
(54.36 s, 54.89 s) and in the green one.


## 2026-09-09 — unit 4 merged and closed; the slate re-ordered around a live flake

PR 2263 (`1d29a8ee`). The wasm row exists and is demonstrated in both
directions on hosted CI; the demos half built nothing, which was the
right answer and is recorded as such.

**Two claims this program made and then had to withdraw, both caught
inside the unit rather than after it.**

The lane's own: `RUSTFLAGS='--cfg getrandom_backend="wasm_js"'` was
asserted "required, not decoration" in the first PR body, and is not
required at the pinned getrandom — the final wasm32 arm takes
`cfg(feature = "wasm_js")` and the `compile_error!` claiming otherwise
sits in that arm's ELSE. Verified green with the cfg dropped. The flag
stays for a different and true reason (`serve-wasm.sh` sets it; the row
must not drift off it), and three documents asserting the false reason
were corrected or reported. **This orchestrator repeated the false claim
to Ev before the check happened**, which is the cost of relaying a lane's
mechanism sentence without asking what would falsify it.

And a smaller one: the fix-pass brief called `tools/tess-meter` "a
seventh root your five does not name". The lane's five said `tools/*`, so
it was named. The count was wrong (seven, not five) and the fix stands,
but the criticism was imprecise and the lane said so rather than
absorbing it.

**The reviewer's best finding belonged to a later unit and was not built
here.** `check-ci-mirror-parity.py:1304` slices `toks[toks.index("cargo")
+ 1:]`, discarding every env prefix, so the parity pass this PR cites
proves the `--features` value matches and nothing about the flag the row
depends on. Recorded on `mirror-pairs-env-divergence-unchecked` as its
measured instance, with the population counted (five in `ci-local.sh`
alone, plus hosted prefixes and `env:` blocks as two spellings of one
thing) — which also answers that item's own "count the population first"
clause before its unit opens.

**A live flake, found by the lane's own red runs and confirmed not to be
its diff.** `apt-get update` on the runner image exits non-zero on a
`google-chrome` list whose `Packages.gz` hash disagrees with its Release
file, although every needed package is fetched. Four sites across two
workflows; **the two in `ci.yml` carry no retry at all**. `lib/loops`,
carrying none of this diff, died at the same steps in the same window
(runs 34383262029, 34385213731). It cleared about 55 minutes later, which
disproved the lane's first-draft claim that re-running does not help —
corrected at the site rather than left standing.
`work/ciw/apt-update-fails-on-the-runner-image-google-chrome-repo`.

**It jumps the queue.** It reds other programs' PRs, it is
indistinguishable from a real failure while it lasts, and two of its four
sites have no retry — and `rerun-failed-jobs` answers 403 for a lane's
token, so a lane cannot even re-run past it. Units 5-7 (mirror parity
past argv, the PIPESTATUS sweep, the doc citations) are all cheaper to
delay than an hour of everyone's red runs.

## 2026-09-09 — the apt preamble dispatched, and a wake-up habit corrected

`apt-update-fails-on-the-runner-image-google-chrome-repo` on
`ciw/apt-preamble`, ahead of units 5-7 for the reason in the previous
entry: it reds every branch at once and no diff can fix it.

**An orchestrator process defect, recorded because it recurred.** Unit
4's close-out PR (2270) went green and this orchestrator did not merge
it, because the turn ended with *"I'll merge it when green"* and **no
watcher armed**. Ev noticed. This is the same shape as the close-out that
sat unopened for a day on 2026-09-08 — a PR whose next step depends on an
event nobody is listening for — and `memories/agent-lane-operations.md`
says the same thing about lanes: *"lost wake-on-completion events are
endemic"*, and the discipline doc's *"a hosted CI wait is the same case,
not an exception"*.

The fix is mechanical, not resolve: **when a turn ends with a PR waiting
on CI, arm the wake in that same turn** — `subscribe_pr_activity` on the
PR, which delivers check-suite rollups into this session, or a foreground
poll before the turn ends. Earlier in this program's run the poll was
armed every time and it worked; the habit lapsed exactly when the PRs
became routine.

Both of this program's process defects so far have the same shape: a
thing that was going to happen anyway, with nothing scheduled to make it
happen. That is also what half of its ITEMS are about — a demoted row
nobody reads, a selftest nothing invokes, a residue disclosed and not
filed. Worth noticing that the orchestrator keeps producing the defect
class its own program exists to close.

**The apt preamble (PR 2277).** Five call sites, not four: the sweep
found `nightly.yml`'s `install admesh` sharing the shape. All five now
run `scripts/apt-install.sh`, which narrows `apt-get update` to Ubuntu's
own archive for the duration of one transaction and puts the image's
third-party lists back on exit — so the hazard the shape carries (a list
a later step needs, silently dropped) is closed rather than declared.

**The verification is the interesting part.** The mirror recovered before
the lane started, so the red could not be waited for; it was
CONSTRUCTED, twice. Once as a `--selftest` that builds a repository whose
Release file disagrees with its own index and asserts the unnarrowed
update dies on it — sited in the tier-blind `mirror` job, so it re-runs
on every PR rather than being a claim in a merged PR body. Once end to
end, planting that same condition as a `google-chrome.list` in a real
`/etc/apt/sources.list.d/`: today's preamble exits 100, the script exits
0. The program's own recurring defect class is "a thing that was going to
happen anyway, with nothing scheduled to make it happen", and a one-off
demonstration in a PR body is exactly that; a selftest is the version
with something scheduled.

One residue filed rather than left in the PR body: nothing keeps the
sixth call site from being written inline
(`work/ciw/apt-preamble-bypass-is-unguarded.md`). The parity checker
reads workflows for INVOCATIONS, and a step that invokes no script is
outside its claims by construction.

**And a second residue from the same unit, which the discipline names and
the token refuses.** `nightly.yml`'s admesh row changed with the other
four, and `workflow_dispatch` on `nightly.yml` answers 403 for a lane's
token — the same refusal this program already recorded for
`rerun-failed-jobs`. So the rule that a nightly-only row is verified AT
the change has no remedy available to the lane it binds
(`work/ciw/nightly-rows-cannot-be-dispatched-by-a-lane.md`). Stated as a
gap rather than argued away: the row is the same one-liner as four rows
that did execute, and that is not the row running.

**The fix pass, and what it says about how selftests get written here.** The
review found one MAJOR (an unguarded `mktemp -d` whose empty result made the
`mv` target `/$name` — the image's lists to the filesystem root, nothing
restored, exit 0 over a log saying "restored on exit") and eleven mutations
the first selftest battery did not catch. The lane's battery had five rows and
every one of them observed a successful run, so the property the unit is
ABOUT — restores on any exit — had nothing pinning it. The reviewer's note
that this was the third unit in a row with that shape is the useful part: the
repair is not a longer battery but a different order of writing, name the
failure first and check the row reds when it is injected. The rewritten
battery is 31 rows and a 14-mutant harness that all 14 die under.

**A postscript worth more than the bug.** The `mktemp` guard was written
into the production half and the identical unguarded call was left in the
selftest harness forty lines below it, in the same diff — and the lane's own
fix note claimed the guard caught the class, which was true of the half it
had read. What that cost was not fixture litter: the harness writes a stub
`apt-get` to `$t/bin/apt-get`, so an empty `$t` wrote it to `/bin/apt-get`
and a review run on the shared box replaced the real binary. Restored from
the archive's own `.deb`. The repair in the file is the invariant stated
generally — no path built from a possibly-empty variable is ever a `mv`,
`mkdir` or redirection target — rather than a second guard beside the first;
the narrow spelling is exactly what let the second instance survive a fix
pass whose subject was the first.

## 2026-09-10 — the apt preamble merged and closed, and what its reviews cost to find

PR 2277 (`7b554d30`). Five sites, one script, a constructed failure that
re-runs on every PR. The unit is worth reading for what the review pair
found rather than for the fix.

**The first version of the fix was worse than the outage.** On a failed
`mktemp -d` it re-rooted every third-party source list at `/`, exited 0,
and logged "restored on exit". The outage it replaced at least turned a
job red.

**And the guard did not generalise, in the same diff.** `selftest_main`
had the identical unguarded `mktemp -d` forty lines down. This
orchestrator found it while verifying the MAJOR fix by hand — and the
finding escalated on contact: the battery writes its stub `apt-get` to
`$t/bin/apt-get`, so an empty `$t` made that `/bin/apt-get` and
**replaced this box's real `apt-get` with a shell stub**. Restored from
the `.deb`, verified ELF and functional. So the class was never "writes
junk to `/`"; it was "destroys an unrelated executable", and neither
review nor this orchestrator's own severity call had reasoned that far.

The lesson is in the header now as an invariant rather than a note about
one call site. It is the same failure the last three units made from the
other side: **a guard written against the incident rather than the
property**, exactly as their selftests were written against the
behaviour rather than the claim. Fix and test, same defect, opposite
ends.

**This unit broke that streak on the test side**, and deliberately: 31
rows against 5, every row written by naming the failure it must catch,
14 mutations injected and 14 killed, with the mutant table in the PR body
instead of an assertion that the rows are good. The row that had been
missing is the one that pins the headline — a narrowed update over a
broken OWN archive, which fails and must still restore. Every earlier
row observed a `return 0`.

**A finding the review could only get from a hosted log**: the runner's
real foreign set is `google-chrome.sources` (deb822) and
`microsoft-prod.list` — not the `.list` the fixture and the PR prose
assumed. The production classifier handled deb822 correctly, so it was
never a live defect, but the evidence had been built on a file shape the
image does not ship, and a mutation restricting the scrub to `*.list`
would have broken the runner while the battery stayed green.

**Process, twice.** Both reviewers ended a turn with a background waiter
armed and delivered nothing until nudged — and that one is this
orchestrator's brief, which asked for `SIGINT`/`SIGTERM` probes behind
120 s timeouts without saying how to run them. The rule now: **a probe
that cannot finish inside one foreground call is shortened or dropped,
and a dropped probe stated as dropped is a complete finding.** The
reviewer controls the stub; the property under test was the trap, not
the duration.

Two of this orchestrator's own dispatch premises were also wrong and the
lanes corrected both: "`set -e` mid-script" (the script has none, which
is precisely why the MAJOR was silent) and the non-`actions/*` `uses:`
inventory. A brief is a hypothesis; these were asserted as facts.

## 2026-09-10 — unit 5 dispatched: mirror parity past argv

`mirror-pairs-env-divergence-unchecked` on `ciw/mirror-env-parity`.

**It starts from an instance rather than a hypothetical**, which is what
the last unit bought it: `check-ci-mirror-parity.py:1304` slices
`toks[toks.index("cargo") + 1:]`, so unit 4's mirrored wasm pair passed
claim 10 with the checker reading none of its
`RUSTFLAGS='--cfg getrandom_backend="wasm_js"'` prefix — the one flag
that pair's own comment called load-bearing. Verified still true on
today's `main`.

**The item's own gate is already answered.** It said to count the
population first and close if the answer is one. It is not one:
`ci-local.sh` alone has env-prefixed cargo invocations at `:780`,
`:783`, `:806`, `:929` and `:1150`, and the hosted half spells its
equivalents both as prefixes and as `env:` blocks. So the unit is
authorised by its own clause.

**The difficulty is the two spellings, not the parsing.** A prefix and
an `env:` block are the same fact written two ways, and a claim that
reads one and not the other would pass exactly the divergence it was
built to catch. That is the vocabulary problem the item names and the
first thing the lane must settle.

**Both lanes**, by the trigger: this widens a gating claim over a
derived population, in a checker that is now ~2850 lines and has taken a
new claim in each of the last three units. Accumulation is a live
concern and the brief says so.


## 2026-09-10 — unit 5 delivered: the environment a pair runs under, in claim 10

PR 2295. The lane widened claim 10 rather than minting claim 13, and
settled the two-spellings question the brief flagged: a prefix and an
`env:` block are normalised into one map per half before anything is
compared, because the tree contains a pair that writes the same fact in
all three spellings at once (`oracle-certify`: job block, step block,
one local prefix). A prefix-only reader would have red that correct pair
— and the fix for a false red is an exemption, which is how the table
becomes a place to put things.

**The accumulation answer was one table, not a fifth.** `FLAG_EXEMPT`
is now `PAIR_EXEMPT`, keyed `(pair, token)` over flags and variables
alike, since the expiry arms are the same sentences for both. Its new
`both` side fixes a latent bug: claim 10 already told the reader to
"declare the pair in FLAG_EXEMPT with the reason it differs", and doing
so produced the *expired* error.

**The selftest lesson held, and was paid for once.** The lane published
a mutant table — nine ways to break the arm, each mapped to the row that
catches it — and the first pass showed *hosted inline prefixes not read*
SURVIVING with the selftest green: no case had planted a prefix on the
hosted half, which is precisely the shape the arm exists for. One row
added, mutant killed.

Residue filed in the same PR (`mirror-pairs-context-beyond-env`): three
mirrored pairs carry a `working-directory:` against a local `cd`, and
nothing compares them.


## 2026-09-10 — unit 5 fix pass: an empty map is not a reading

The review returned three MAJORs and they were one behaviour:
`env_prefixes` read as EMPTY whatever it could not classify, against
this file's own standing rule that an unreadable input is a refusal.
Every instance followed from a walk anchored at token 0 — a one-line
function's `{`, a loop's `do`, an `env NAME=v` wrapper. The fix moved
the anchor to the command word and made everything still unattributable
Bail; the three instances were then consequences rather than cases.

**The lesson the program keeps paying for held again**: the lane's own
selftest had nine rows and the review found seven mutants that survived
them. The gap was always the same kind — a case planted on ONE half, a
value with no inner quotes, a row whose argv sits in a function. The
answer was a row per mutant and a table published with the PR; 25 of 25
now die.

**Also caught by both lanes, and worth remembering as a shape**: the
advice in an error message is part of the contract. Claim 10 told the
reader to declare a pair with side `both`, and the table refused it —
the same invited-then-refused defect the PR body describes fixing, one
token class over, in the same diff.

## 2026-09-10 — unit 5 merged and closed; the pattern is now the program's own

PR 2295 (`36bdeb94`). Claim 10 reads the environment now, and the three
MAJORs its reviews found had one cause: `env_prefixes` read as an empty
map whatever it could not classify, in a file whose own rule is *a
refusal rather than a guess*. An empty map is what a half that sets
nothing looks like — so the reader could not tell "sets nothing" from
"I did not understand this line", which is the item's own defect
one level in.

**Verified by the orchestrator on the merged head rather than taken from
the report**: a variable planted in `rebuild_latency`'s one-line function
is caught, `env NAME=v cargo …` on one half does not false-red, and a
name added to `ci.yml`'s workflow-level block reds every affected pair.

**The thing worth carrying out of this week.** Five units, and the same
mistake in four of them, from both ends:

- units 2, 3 and the apt preamble shipped a selftest that asserted what
  the author had just built rather than the property the unit claimed;
- the apt preamble's fix guarded the `mktemp` that bit it, and the
  identical shape survived forty lines away in the same diff and
  destroyed a binary;
- unit 5 built a reader against the spellings that happened to be in
  front of it, and three live pairs used a fourth;
- and unit 5's own error text invited a `PAIR_EXEMPT` entry that its
  loader refused — **the invited-then-expired defect it was fixing,
  re-created in the same diff**.

Every one of those is one sentence: *the artifact was written against
the instance rather than the property*. That is also what most of this
program's ITEMS are about, which is the part worth noticing — a demoted
row nobody reads, a selftest nothing invokes, a guard outside the reach
of the rule that names it. The program keeps finding the defect it keeps
committing.

**What actually catches it is the mutant table**, not care. Every one of
these was found by injecting the failure and watching the row stay green
— never by reading. Unit 5 killed 25 of 25 in the end, and twice wrote a
row only after a mutant survived a pass. That is the practice to keep:
**write the row by naming the failure it must catch, inject it, and do
not trust the row until it reds.**

Also worth recording: `rerun-failed-jobs` answered 403 for the lane again
on an unrelated pip read-timeout, so it merged `origin/main` (owed
anyway) to get a fresh run. That is the third 403 of this class this
week, and `nightly-rows-cannot-be-dispatched-by-a-lane` now carries all
of them.

## 2026-09-10 — unit 6 dispatched: the PIPESTATUS sweep

`pipestatus-after-assignment-in-ci-yml` on `ciw/pipestatus-sweep`.

**Pre-dispatch reading, and it reshapes the unit.** The one instance was
fixed in PR 1725; a grep for the defect shape (`PIPESTATUS[0]` read after
an assignment) finds hits **only inside the tombstone comment** at
`ci.yml`'s k-lint driver step. The other live reads do not follow an
assignment.

So the sweep may well come back empty, and the discipline doc is explicit
that this is a real outcome: *a pattern with no hits recorded is a claim;
a hit list is a receipt*. The brief says to produce the receipt and not
to manufacture work if there is nothing to fix.

**Which makes the guard the deliverable, not the sweep.** A defect that
disarms a gate silently, was fixed once, and can return by being retyped
is exactly the shape this program has spent the week on. The brief asks
for a mechanical guard so the shape cannot come back — and, if a guard is
not worth its cost, for that argument in writing at the site rather than
an unstated absence.

**Style review**, unless the guard grows a derived population, in which
case the correctness lane attaches by the standing trigger.

## 2026-09-10 — unit 6 in review: the sweep is empty, the guard is built

`pipestatus-after-assignment-in-ci-yml` -> PR 2298, `status: review`.
Verified on hosted run 34500237390 (head `59031a6dd`), green at STEP
level in `mirror`.

**The sweep came back empty, as the dispatch expected, and the receipt
is the instrument rather than a grep.** `scripts/check-status-capture.py`
splits every shell body under `.github/workflows/` and every tracked
`*.sh`/`*.bash` into the commands it runs — respecting quotes, comments,
escapes, line continuations and heredoc bodies — and requires each
`PIPESTATUS` read to sit on the command immediately after a pipeline. On
this tree it reports **7 reads across 87 files, all correct**: `ci.yml`
`:669`, `:3135`, `:3626`, `:3661`, `:3671`, `:4835` and `render.yml`
`:1183` — re-derived on the head that merges unit 7, which moved every
one of them. The tombstone comment at `ci.yml:4797-4820` is prose and is
not counted, which is one of the guard's own mutant rows.

**The guard is the property, not the incident.** It does not look for
`status=$?`; it looks for *any* intervening command, so an `echo`, a
`[[ … ]]`, a `let`, a `local`, a function call, a `then`, or nothing at
all all red — and the index is not read, so `[1]` and `[@]` are covered.
Twenty-two `--selftest` rows name the failure each must catch, and the
historical defect re-injected into the real `ci.yml` reds at the right
line.

**It is a new script, not a claim in `check-ci-mirror-parity.py`.** The
first draft argued that on subject — the shell inside a row being outside
that checker — and that is FALSE: its claim 10 already reads argv out of
`run:` bodies, and its header marks the boundary at exactly that point.
The real reason is size and blast radius. The file is 4004 lines and has
taken a claim in each of the last four units; every claim shares one
tokenizer, so a change made for this property can move any other claim's
answer. A separate script fails alone. It gains one `TIER_BLIND`
membership entry and nothing else.

**And it is not shellcheck's job — measured, not assumed.** shellcheck
0.9.0 reports *nothing at all* on the five-line reproduction. It does
carry SC2319/SC2320 for the sibling `$?` shapes, and nothing in this repo
runs shellcheck at all; both facts are the residue
`shellcheck-is-not-run`, filed in the same PR with the 496-finding
measurement that says why turning it on is its own unit.

## Unit 6, second fix pass — the carriers were OR'd, so no row could name a route

The claim above that the guard's routes were each load-bearing was
**false, and it was reported without being injected**. On a pristine tree
at `7e49567b0`, `SHELL_SUFFIXES = (".zsh",)` — the mutant the PR body
named as newly dead — left every row green and the selftest at exit 0.
Two independent causes:

- **The verdict was aggregate.** Each mutant was planted into ONE tree
  holding every carrier at once, and `RED if failures else GREEN` over
  that tree answers "did SOME route red". Replacing the whole shell arm
  of `check_tree` with `for rel in []: pass` cost exactly two rows.
- **The one `*.sh` fixture carried a shebang**, so it rode the shebang
  branch of `shell_files` and the suffix branch had no fixture at all.
  That branch is not decoration: `demos/hosted-render-guard.sh` and
  `local-scripts/hosted-ci-guard.sh` open with `# shellcheck shell=bash`
  and are in the population by suffix alone.

Fixed by evaluating **each route on a tree of its own**, with the verdict
and the violation's `path:line` asserted per route and the route named in
the failure. The routes are now direct, workflow `run: |`, a tracked
`*.sh` with no shebang, and a tracked shebang file with no suffix — the
last folded in from what was a standalone population row, so both
branches of `shell_files` have a fixture that fails when that branch
alone is removed. A further row asserts the carrier set still covers one
branch each, which reds if a fixture regains the convenience shebang that
caused this.

The row count in the closing line and the PR body is re-derived rather
than carried: **43 mutants x 4 routes, plus 5 population and refusal
rows**. (The earlier entry's "twenty-two rows" is superseded twice over.)

Five mutants, each applied alone to a clean tree, all now die:
`SHELL_SUFFIXES = (".zsh",)`, `SHELL_SUFFIXES = ()`, a never-matching
`SHEBANG_RE`, the `check_tree` shell arm emptied, and a never-matching
`BLOCK_SCALAR` (which kills the workflow route alone, so the same
aggregation bug is not hiding on that side). Each names the route it
broke and leaves the other three red.

**The lesson is the one units 1-5 closed on, missed inside the unit that
wrote it down**: write the row by naming the failure it must catch,
inject that failure, and do not trust the row until you have watched it
red. A carrier built for convenience — a shebang, so the fixture "looks
like a script" — is a fixture written against the instance rather than
the branch it exists to pin.

### Third pass: the route COUNT was printed, not asserted

The blind spot the second pass disclosed was narrower and sharper than
disclosed. Deleting either `shell_files` carrier already red — the
branch-coverage row catches both. Deleting the **workflow** carrier did
not: it is not a `shell_files` branch, so that row cannot reach it, and
the run went green at `43 mutants x 3 routes … all as specified` while
specifying one route fewer than the header claims. The route that
disappeared silently was the one `ci.yml` itself is.

`ROUTE_NAMES` now pins the carrier set by NAME rather than by arithmetic,
so a route dropped, renamed or duplicated reds saying which. Deleting
`wf` reds `the carriers are ('shebang', 'suffix'), not ('shebang',
'suffix', 'wf')`; so does a rename; a duplicate dies on the tree it would
have shared, loudly but as a traceback rather than a named row.

The shape is the unit's own: **a fact printed in a log is not a fact
anything reds on.**

## Unit 7 — citations that do not resolve (2026-09-10, `ciw/citations`)

Both items closed; seven comments rewritten; nothing rewritten in
`crates/**`, `scripts/ci-filter.py` or `docs/`.

**Part A.** The item's twelve-across-nine holds on today's tree (26 raw
`git grep -o "GUI-LOG.md"` hits less the item's own 10, `STATUS.md`'s 1
and the ledger's 3). Six were CIW's and are fixed; the sweep was widened
by one string to `GUI-PLAN.md`, which added a seventh
(`ci.yml:2086`). Two sites route out — `scripts/ci-filter.py` ×2 to
S-TCOST, the sweep-5 rename note and `MODEL-AB-LOG.md` to META — and
both now have a file on the owning slate.

**The third class the item left unswept turned out to be the whole
sweep.** All five sweep-5 programs were renamed out of `docs/` before
their directories were deleted, and four of the five under a spelling
that is not the directory name (`S-BLEND`, `GAUTH`, `PCURVE`, `S-QA`).
Ten spellings, 51 citations before this unit, 44 after. The ledger's
Inbound-references paragraph says these "resolve here as before"; they
do not, and that sentence is what tells a reader not to check.

**Part B closed without a line of code.** Every site in it belongs to a
sibling that already holds the class: seven are `private_intra_doc_links`
that `scripts/doc-gate.sh:555` deliberately allows, and the eighth
(`crate::report`) is a feature-gated link read at the wrong feature
setting — the second such in one item, after `SweepStrategy::Idealized`,
and both are already inside `doc-gate-two-unread-axes`'s counted
`editor-core ×7`. Nothing re-filed there.

The sibling's population was stale by ~3.4x — 82 on 2026-08-15, **278 on
today's tree** (292 at `--all-features`, which is what the gate documents
under). Corrected in place with the command and the date. Option 1 is
unaffected and is stronger at 278 than at 82.

Two method notes worth keeping, both costing an orchestrator a wrong
number in this session alone: **a `-D warnings` rustdoc run reports a
floor, not a population** — it aborts at the first crate that fails — and
**a rustdoc reading is meaningless without its feature selection named**,
because every "dead link" in this item was alive under the gate's.

## Unit 6 third pass, and merged — the route set is pinned by name

The second pass's own disclosure was that "deleting a whole carrier entry
still leaves the selftest green with fewer routes; the closing line
prints the routes it ran, so the drop is visible in the log rather than
asserted". Measured, that turned out to be **narrower and worse than
described**: deleting the `suffix` or `shebang` carrier already red — the
branch-coverage row catches both — but deleting the **workflow** carrier
went green at exit 0, printing

```
selftest: 43 mutants x 3 routes (direct; tracked `*.sh`, no shebang;
tracked shebang file, no suffix), each asserted on its own tree, plus 5
population and refusal rows — all as specified.
```

"all as specified", one route fewer than the header specifies, and the
route dropped is the one `ci.yml` itself is. The branch-coverage row
reaches only the two `shell_files` branches, and the workflow route is
not one of them.

Fixed by `ROUTE_NAMES`, asserted against the carrier set: a route
dropped, renamed or duplicated reds **by name** rather than by
arithmetic. Rows 5 → 6. One residue stated rather than fixed: a
DUPLICATED carrier dies as a `FileExistsError` traceback from the tree it
would have shared, not as a named row — loud, so it cannot pass
silently, but not a clean message.

**Three passes, and the same sentence each time.** Pass 1 asserted a
tree's aggregate verdict; pass 2 asserted branch coverage but not the
route set; both were reported as done without the failing case being
injected. That is instances **seven and eight** of the program's
signature defect, inside the unit whose subject is a gate that cannot
fail — and pass 1's was reported to the orchestrator in the words "your
`SHELL_SUFFIXES = (\".zsh\",)` mutant now dies", which it did not.

**What actually caught all three was injection by the orchestrator, on a
pristine worktree, of the exact mutant the report named.** Not review.
The practice units 1-5 closed on is now load-bearing rather than
advisory: *do not trust a row until you have watched it red*, and a lane
report that a row reds is not that.

Merged as `50ac576d3` on run **34510036107** (head `52ddfe1e0`,
success). Unit 7 landed first, which moved every `PIPESTATUS` read this
unit cites; the citations were re-derived on the merged head rather than
carried — `ci.yml:669, :3135, :3626, :3661, :3671, :4835` and
`render.yml:1183` — and each was re-checked by the orchestrator to land
exactly on a read. The historical defect re-injected at `ci.yml:4835`
reds with the site and the clobbering line named, exit 1.

**The second slate is now complete**: units 1-7 all merged.

## 2026-09-11 — the third slate opened, and what the re-read moved

Twenty-one rows open at the start of it. The re-read was against `main`
at `c04546d` rather than against the item files, which is the discipline
the last two slates used and it earned its cost again in two places:

- **Unit 1's trigger has already fired, and half its subject is gone.**
  The `ci.yml` wasm-row comment says the row becomes `-D warnings` when
  `viewer-items-unreferenced-at-wasm32` closes; that item is closed
  (PR 2272) and PR 2278 then deleted `ViewerApp::deliver_status`
  outright, so the comment's *"two dead-code warnings today"* names one
  `cfg`-ed symbol and one that does not exist. `WINDOW_TITLE` survives
  at `crates/viewer/src/app.rs:129`.
- **Unit 4's population is five sites, not three pairs.**
  `working-directory:` appears at `ci.yml:1743` (`benches`) and four
  times under `interval-transcendentals`; the item counted the pairs
  that carry one, which is the smaller number and the right one for the
  claim, but a lane reading the item alone would have swept for three.

**One row arrived from outside and is on the slate as unit 6.** The
DEMOS lane wiring the GUI render lane found `render-hosted.sh` two lanes
behind, filed it into `work/ciw/` from its unit branch, **reverted that
in the same hour**, and re-filed it as its own PR (2319, merged here).
That is implementer-discipline §6 working as written — a cross-program
filing by diff withdrawn and routed through the owning program instead —
and it is the first time this program has been on the receiving end of
it as a correction rather than as a report.

**Four rows were read and not taken**, each for a reason that is about
what is missing rather than about priority: `shellcheck-is-not-run`
wants a severity decision before a lane; `doc-gate-error-sites-…` wants
GATES to agree to a population; `python-suite-axis-…` names an
unmeasured number and says to take it first; and
`inherited-red-is-not-attributed-to-its-merge` still forbids design
before its three. All four are in the plan's not-dispatched list with
those reasons, which is the difference between a decision and a backlog.

**Review posture, restated at the dispatcher's request and unchanged in
substance**: no A/B protocol on any unit, including the three that earn
a correctness lane. Style review per unit; units 1, 4 and 5 also get a
correctness reviewer, named in each PR with the reason. Unit 1 changes
what a gating row executes on every branch; units 4 and 5 each widen a
gating claim over a derived population in `check-ci-mirror-parity.py`,
which returned three MAJORs on unit 5 of the last slate and has taken a
claim in each of the last five units.

**One fence moved.** `.claude/hooks/session-start.sh` restates three
`ci.yml` pins as literals and installs from them, and the item left
ownership to the orchestrator because the path is outside CIW's
`paths`. CIW takes it (Ev's orchestrator, 2026-09-11); `paths` widens to
`.claude/hooks/*` in unit 7, the PR that first edits it.

## 2026-09-11 — unit 2 merged: the cut line's validator, anchored at both ends

PR 2324 (`372f37e0`), run `34558529737` green at STEP level in both places
that run the diff. Both items closed.

**The anchor is `[^ ]*$`, and both obvious choices are wrong in opposite
directions.** Verified by the orchestrator by injection rather than taken
from the report, four candidate anchors against five real line shapes:

| line | `[^ ]*$` | before | `$` | `[^[:space:]]*$` |
|---|---|---|---|---|
| `87edbba62 2026-09-10T20:56:22+00:00` (the committed baseline) | Y | Y | **N** | Y |
| `1a2b3c4 2026-08-30 extra` (the defect) | N | **Y** | N | N |
| `1a2b3c4 2026-08-30\textra` | Y | Y | N | **N** |

Plain `$` refuses the repository's own cut line. `[^[:space:]]*$`
refuses a line `split_cut` READS, which is the re-stamping direction —
the already-stamped test misses and the file is re-stamped from a
commit newer than its rows. `[^ ]*$` is `split_cut`'s letter
transcribed (`rest.split(' ')`, exactly two fields, every byte after the
calendar day admitted), so the two accepted sets are equal by
construction rather than by agreement over the cases anyone listed.

**The review found the unit committing its own sweep class, twice.**
`want`'s expected substring was `"cut: "`, and every diagnostic the
script writes begins `tess_budget_cut: ` — which CONTAINS it. So three
rows this unit ADDED were satisfied by every message the script can
emit, including both "no cut recorded" arms; and cases (1) and (7)
wanted a string both skip arms print, so they were interchangeable.
A partial match read as a whole verdict, inside the diff that fixes a
partial match read as a whole verdict. Both mutants were green on the
first push and red now.

**And the sweep's four spellings could not match the spelling that hid
a hit in its own file.** Each demanded an `-E`, a `VAR='^…'`, a `=~` or
a Python `re.`; `grep -v '^# tess-budget-cut:'` at `:127` carries none.
A blind-spot list that omits the spelling which hid a hit is not a
blind-spot statement, it is the finding.

**The mutant with no catcher was closed by the other language.**
`EXECUTABLE_SPELLINGS` was `4` against a live count this unit took to
`8`, so a `>=` floor was passing as four deletions of slack. Set to the
live count, a deleted selftest case reds by name across the language
boundary. Confirmed here on a pristine tree, deleting each new case
alone:

- case (5) deleted — **shell selftest rc=0, zero failures**; the pin
  reds `the script executes the cut record 7 times, and 8 of those
  spellings are what this pin is over — one has gone missing`.
- case (6) deleted — shell green again; the pin reds `… 5 times, and
  8 …`.

That asymmetry is the entry worth keeping: **a selftest cannot notice
its own row being deleted**, so the row that catches the deletion has to
live somewhere the deletion is visible. It is the same remedy as unit
6's `ROUTE_NAMES` one slate earlier, and the same sentence — *a fact
printed in a log is not a fact anything reds on*.

**Three fence corrections came out of this unit and two were the
orchestrator's.** `tools/*` is INSTR's, not code-quality Track K's, and
CIW's `keep_out` still said otherwise — the item filed for it is on the
slate, retitled after its first draft asserted that `work/code-quality/`
has no `program.md` (it does; `status: open`, `tag: (SMELL
orchestrator)`). **`scripts/gates/*` is code-quality's again**: GATES
closed 2026-09-08 (`docs/DOC-LEDGER.md` sweep 7, and `work/gates/` is
gone), so that half of the clause was right all along. The orchestrator
relayed the wrong version to another lane before checking it and had to
retract it mid-unit. The lane's own account of how it got there is the
useful part: `ls | head -20` stopped before `program.md` (uppercase ids
sort first) and `grep "^paths:"` returned nothing because the file
genuinely has no `paths:` key — **two commands, neither of which tests
existence**, and absence was read off both.

**Placed by the orchestrator, per implementer-discipline §6:**
`work/instr/pin-table-has-no-whitespace-tail-row` — the pin's `TABLE`
has no row whose date carries a non-space whitespace tail, so the
`[^[:space:]]*$` mutant passes it and the property is one-row-deep and
shell-only. INSTR's file, past the alarm's invitation.

## 2026-09-11 — unit 6 merged: the render helper reads its lanes, and a guard holds it

PR 2325 (`bc4cd8dd`), run `34559749871` green, 39 jobs. Item closed. Six
claims where the dispatch asked for a lane map and two prose counts.

**The unit was dispatched small and delivered large, and that is why it
got a correctness lane it was not promised.** The brief asked it to teach
`--lane` two missing lanes and replace three stale counts with a reading
of what `render.yml` declares. What landed is one `LANE_TABLE` five
derived lists read from, a new gating script, a per-PR row, a mirror and
a `TIER_BLIND` entry. The posture says a correctness reviewer is a
per-unit judgement, and the judgement here was made **after** delivery on
the standing trigger (a gating claim over a derived population) rather
than at dispatch. Worth repeating: a unit's shape at delivery is a fact
about the unit, not about the brief.

**The MAJOR is this program's signature defect, committed inside the unit
built to prevent it.** `--print-lane-table` printed three of the five
lists that derive from `LANE_TABLE`, and the two it missed were
`lanes_of` — the function that decides what `--lane all` means — and the
`--lane` validation loop. Re-hardcode `lanes_of` to the pre-PR four lanes
and the guard exited **0**, printing `render lane parity: 6 lanes
(freecad, gui, kernel, mc, uv, wild) … all as specified`. That is the
unit's own headline defect — *`--lane all` took four of six lanes and
said nothing* — coming back green under a success line naming six lanes.

It is word for word the failure recorded two days earlier on the second
slate's unit 6: *"all as specified", one route fewer than the header
specifies*. **Neither review found it by reading**; it took injecting the
mutant on a pristine tree. The remedy is the same one and it is now used
twice: `CLAIMS` is a roster asserted against the mutant table AND against
`check()`'s own source, and the success sentence is built from the roster
rather than from `len(MUTANTS)`.

**The lane refused one of the orchestrator's remedies, correctly.** The
fix pass said to read `ci.yml`'s job names so claim 4's over-match arm
would cover the default poll target. That cannot work: `ci.yml:4282` is
`name: k-lint (gate, ${{ matrix.row }})`, a template with no static name,
so the very job the injection used is unreadable from the file. The lane
turned claim 4 into a **roster comparison** instead — the regex's
alternatives must BE the jobs that upload lane artifacts, every one and
nothing else — which needs no job population from either workflow and is
strictly stronger. `workflow_job_names` was deleted, taking a separate
finding (it returned `on:` trigger keys as job names) with it.

**Verified by the orchestrator on a clean tree, each mutant applied alone
with an assertion that the edit took** — a precaution that earned itself
immediately, since two of the first attempts silently failed to apply and
a no-op edit is indistinguishable from a surviving mutant:

- `lanes_of all` re-hardcoded → `claim 5: --lane all expands to
  ['kernel','freecad','uv','wild'] …, not to its own lane table`
- the predicate stops accepting `all` → `claim 5: … does not accept
  --lane all`
- the predicate accepts anything → `claim 5: … accepts --lane
  __no_such_lane__`
- `gui` dropped from the table → `claim 1: render.yml declares lane(s)
  ['gui'] that … the lane table does not carry`
- `RENDER_JOBS_RE` widened to `k-lint (gate, dev-probe)` → `claim 4:
  RENDER_JOBS_RE names [...], which upload no lane artifact`

**The second defect was LATENT, not live, and the correction matters.**
The poll regex named neither job that draws the `gui` lane — real, and
`gui` genuinely is a third job. But on `main` `--lane gui` died at
validation and `lanes_of all` never yielded it, so nothing could reach
the mis-poll. **This PR is what would have made it live.** The first PR
body and the guard's docstring both said "live"; both corrected. A defect
a fix would activate is a better argument for the guard than a defect
already running, and it is a different sentence.

**Two orchestrator premises were wrong again.** `demos/*.sh` and
`demos/*.py` ARE in CIW's `paths`, so those edits were never a fence
crossing — only `demos/README.md` matches no program anywhere. And the
stale-count population was six sites, not three, two of them outside the
helper.

**A finding about this program's own instruments**, from the style lane:
`local-scripts/measured-claim-sweep.py:80-84` documents its blind spot as
*"a usage heredoc is invisible … `render-hosted.sh` carried one that this
instrument could not see"* — which is exactly where the stale lane list
lived. The unit hand-rolled greps and neither ran the tool nor said why
not. Run at the fix pass: the `.sh` heredoc hole has **two** instances in
this tree, `render-hosted.sh:237` (now derived) and
`setup-build-env.sh:89` (visible, its body is `#`-prefixed). That is the
whole hole on this surface, which is worth knowing rather than guessing.

Filed by the unit: `tier-blind-rationale-has-five-prose-spellings` and
`eps-klint-and-shard-counts-are-prose` (noting that `ci-filter.py`'s
`EPS_ROWS`/`KLINT_ROWS` already solve the roster half, so what is
unguarded is exactly the prose counts), plus
`verify-lane-set-is-a-property-nothing-declares` and
`provenance-lane-dirs-is-not-the-lane-roster` from the first pass.

## 2026-09-11 — unit 7 merged: the pins are read, and the hook stops guessing

PR 2327 (`f8b92f53`), run `34560908533` green, 38 jobs. Five items closed
(the three pin items, the debug-only step title riding along, and the
`keep_out` row). Six residues filed.

**The blocker was the unit's own subject, one layer in.** `ci_pin()`
captured the reader with `2>&1`, so any stderr on a **successful** read —
a deprecation warning, a pyenv shim banner, `PYTHONWARNINGS` — became the
version. Verified here by running the old and new function side by side
against four inputs:

| input | old | new |
|---|---|---|
| stderr noise + a correct pin | rc=0, value `DeprecationWarning: noise\n0.9.140` | rc=0, `0.9.140` |
| prints nothing, exit 0 | rc=1 refused | rc=1 refused |
| `0.9.140 extra` | rc=0, value `0.9.140 extra` | rc=1 refused |
| correct | rc=0 | rc=0 |

That is **an unreadable input becoming a value instead of a refusal, in
the file whose entire argument is that it must not** — the same sentence
as claim 10's env arm two units ago, and the third time this slate a unit
committed its own defect inside its own diff. Note the old value is
genuinely multi-line, which is what made the escalation real rather than
theoretical: `grep -qw "$multi_line"` is an OR across lines, and the lane
executed it — the pre-fix hook reported `already installed:
cargo-nextest-cli 0.9.140` on a pattern that is not the pin.

**The second finding is the same defect with the digits removed.** The
hook's cargo-fetch loop spelled five cargo roots; `scripts/doc-gate.sh
--print-roots` derives **eight** (`benches`, `tools/tess-lint`,
`tools/tess-meter` missing), and the comment above it claiming `tools/`
needs its own fetch was false of two thirds of `tools/`. The unit's sweep
instrument was digit-shaped and structurally could not see it — which is
the lesson, not the three roots. `implementer-discipline.md` names this
exact list as one not to carry in your head, and a root has landed before
with every prose count in the repo left saying the old number.

**Hosted CI covers none of it.** Every hosted job runs `rm -rf
local-scripts .claude`, so not one of the four hook changes has hosted
evidence; all of it is local injection, stated as such in the PR rather
than reported as green. That gap is now `session-start-hook-is-exercised-
by-nothing`, and it is the largest thing this unit found.

**A disagreement between the two review lanes, adjudicated.** The style
lane argued part C is the wrong repair — rewriting *"the pinned 0.9.140"*
to *"cargo-nextest 0.9.140"* changes the digit's grammar rather than
removing it, and a durable-looking record is less likely to be re-checked
than a visibly-false one. The correctness lane checked all seven sites
and found no record falsified. **Ruling: keep the edits** (the item's
position is ratified and no record was harmed) **and file the objection**,
because it names a real gap — `ci.yml:316` states the opposite convention
outright, *"The version is named once, here, rather than restated in the
sentence about it"*, while `:219`, `:322`, `:328` and `:334` each restate,
inside one 40-line block. Both lanes found `:316` independently. The
finding is the file arguing against itself, and it is
`prose-digits-are-records-nothing-reconciles`.

**The orchestrator's own error, recorded because it propagated.** Acting
on unit 2's first draft, this orchestrator told this lane to name GATES
for `scripts/gates/*` in CIW's `keep_out`. GATES closed 2026-09-08 and
that half had reverted to code-quality; the instruction would have
written a closed program into the header. Retracted before the lane acted
on it. The lane also caught a fence the dispatch missed entirely:
`scripts/ci-pin.py` is **META's**, so "widen `ci-pin.py` or write a second
reader" was never the purely technical choice the brief framed it as.

**And the machinery caught the lane in flight**, which is the best
evidence for it this program has: the lane's first refusal message in
`seal-oracle.sh` read `TOOLCHAIN=1.97.0 $0`, and
`check-ci-mirror-parity.py`'s pin-literal claim red with *"names version
1.97.0, and ci.yml pins no such version"* — the reconciler built by the
first slate's unit 1 catching a live instance of the defect this unit
exists to remove, inside the diff removing it. Reproduced at review.

## 2026-09-11 — unit 4 merged: the working directory a mirrored pair runs in

PR 2329 (`c89cc7f0`), run `34562766594` green. Item closed. Claim 10
grows a third arm; four residues filed.

**The dispatch's framing was wrong and the lane said so.** The brief
posed the defect as `working-directory:` (hosted) against a local `cd`.
It is symmetric: **both halves write both spellings, and hosted's inline
`cd` carries six of the nine rows.** An arm built to the brief would have
covered three pairs and missed two thirds of the live population. The
brief also said to reuse the env arm's command-word anchor — necessary
but not sufficient, because the live benches row is
`run_row "rustfmt (benches)" bash -c 'cd benches && …'`, whose command
word is the row *dispatcher*, so anchoring alone finds no `cd` on the one
row that most needs reading.

**Two MAJORs, both the named trap, both found only by injection.**

1. **An unreadable shell string returned the empty set** — which is what
   a half that stays put returns. The guard fired on token *identity*
   (`cd`/`pushd`/`popd`) and `SHELL_C` on an exact shell name; everything
   else fell through. Four spellings passed pairs whose halves ran in
   **different cargo roots**: `bash -lc`, `/bin/bash -c`, `eval "cd …"`,
   `env -C`. This also falsified a claim the PR body made — it said all
   three of those "would `Bail` if they were not" absent. They did not.
   The pre-existing comment was honest; the body had upgraded it.
2. **The `)` boundary test mis-grouped silently.** It tested the RAW line
   for a `)`, so a paren from `$(…)` or from inside quotes stood in for a
   subshell boundary. `cd demos/tour && … && echo $(pwd) && cd demos/wild`
   passed **reporting agreement**, while the row genuinely ran its second
   half in `demos/tour/demos/wild`. The lane had called this "the least
   principled thing in the diff" and said its failure direction was a
   loud Bail; it was a silent wrong answer, and its own words at the fix
   pass are the entry worth keeping: *"That was the least-examined thing
   in the diff and it was the one that mattered."*

Re-verified here on a clean clone, each mutation asserted to have
applied: all four BLOCKING-1 spellings refuse, the `$(pwd)` case refuses,
and the trailing-comment case — which was a **false red on the live
benches row** — is green again.

**What the review could not break, and it was the risk at dispatch.** The
shared refactor (`_command_word` extracted from `env_prefixes`,
`row_anchor` lifted from `marker_row`) is inert: a unit-level
differential over 36 inputs covering every rung of the walk moved **zero**
answers at base vs head, and a whole-checker differential with 14 of them
planted on a live mirrored row moved zero. All eight refusals are
reachable and name their site. The population was re-derived
independently and matched exactly: 9 rows, 13 pairs.

**A live hole in an existing gating claim, found while building another
one.** Adding an allowlisted flag INSIDE a `bash -c` string leaves the
checker at rc=0 — confirmed here on `main`, so it is live today and not
an artifact of the branch. The review then widened it: the lane's item
said an allowlisted *variable* in that position Bails loudly, which holds
only when the assignment is the **first** token; `bash -c 'cd benches &&
RUSTFLAGS=-Awarnings cargo fmt …'` is silent, and the live row begins
`cd benches &&`. So **both arms are blind through `bash -c`**, and the
item is renamed `mirror-readers-blind-through-bash-c`.

**The accumulation is now a filed row with numbers rather than a
recurring complaint.** `check-ci-mirror-parity.py`: 2983 lines at
`eb4bae11` (2026-09-09) → 3593 → 4016 → **4908** here, +892 in this PR
alone, with claim 10's block ~63% of a module docstring serving twelve
claims. The item this unit came from named accumulation as the
counter-argument to taking all three clauses at once, and nothing in the
PR measured it until review did. `mirror-parity-checker-growth` carries
those numbers and is a candidate for a unit of its own, not a line in
someone else's.

**One reviewer sub-point the lane refused, correctly.** `cd sub/..` and
`cd ../x` are not the same unknown: the first normalises to the row's own
root, which is knowable and correctly recorded as "no directory"; the
second normalises outside the tree, which the reader cannot resolve
because it does not know where the row started. The test runs on
`normpath`'s result, not on the spelling.

## 2026-09-11 — unit 1 merged: the wasm viewer row denies, spelled through clippy

PR 2326 (`1d5d6ff7`), run `34562914978` green, step 41 s under its new
name. Item closed; two rows filed.

**The unit inverted its own item, by measurement.** The item asserted
that `cargo clippy -p viewer … -- -D warnings` is *scoped to `viewer`*
while the `RUSTFLAGS` spelling denies across the whole path-dep graph —
and flagged, honestly, that it was asserting this *"from how cargo caps
lints, not from having run it."* Both lanes ran it. A dead item planted
in `crates/editor-core` (a path dep, not `viewer`) exits 101 under
**both** spellings; so does a `&Vec` param. The two differ on one axis
only — clippy's own lints — which makes clippy strictly wider at the same
cost (65 s vs 66 s cold, 4 vCPU). The clippy-only axis is real and
measured: a `needless_return` in a wasm-only arm reds clippy and exits
**0** under `RUSTFLAGS='-Dwarnings' cargo check` on the same probe.

That is the item's own hedge paying for itself, and the bullet has been
corrected where it stands rather than only in a `## Taken` section — a
file that contradicts itself in place is quotable as a falsehood.

**The flip's own fix was one spelling deep.** Both review lanes and this
orchestrator independently found that `-D` in `SEMANTIC_FLAGS` matched
only `-D warnings`; `-Dwarnings` is one token, never matched the key, and
is the spelling the repo itself prefers (`RUSTFLAGS='-Dwarnings'`).
Measured before the fix: both halves attached and the local half dropping
the deny entirely → **rc=0, silent**, in exactly the population the table
exists for. `ATTACHED_D_RE` now sits beside `ATTACHED_J_RE`. Re-verified
here across five cases: the silent drop reds, and neither attached/attached
nor attached-vs-spaced produces a false red.

**And the fix turned up the same defect one file over, pre-existing.**
The selftest derives one case per allowlisted flag and writes every
value-taking one **spaced** — so `ATTACHED_J_RE`, the precedent this fix
was modelled on, **had no case at all**. A guard for a guard, unguarded.
Three cases added, `-j` included.

**The blast radius was measured, not argued, and the seed key contains
it.** `VIEWER_TOOLKIT_SEEDS = {viewer, pncad, bvh}` keyed on members whose
own files changed: `editor-core` → false, `geom` → false, `bvh` → true,
`Cargo.lock`/`TIER=all` → true. So a lane touching only kernel crates
**cannot** be red on this viewer-named row. The second-order case is real
and disclosed at the site: such a lane can introduce a wasm-arm lint
nothing reads, and the next `bvh` or `TIER=all` lane eats the red for
someone else's change. **Ev's 2026-08-27 viewer-CI-posture ruling is about
cost — which changes fire — and this PR changes the verdict, not the
trigger; `run_viewer_toolkit` is untouched. Not an `[ev]` question.**

**The comment block, measured by both lanes.** 109 lines on `main` → 149
at first push → **128** after the fix pass, defending four YAML lines and
one command. Four consecutive paragraphs all saying "do not quote a
number from here" collapsed to one; three history sentences deleted per
§4; a three-line self-contradiction resolved (the block said the step
builds "from nothing" while its neighbour said `rust-cache` restores it —
a 17 s reading against a 66 s cold build settles that); a dangling
"the same four runs" removed with its antecedent; and the measurement now
prints its command and says RE-TAKE, which is the instrument its own
neighbour fifteen lines up already used.

The lane declined to get it to parity, and was right to: the remaining
+19 is a pre-existing paragraph it folded content into rather than
rewrote, and rewriting someone else's prose unasked is not this unit's
call. The `fmt` job is 615 comment lines over ~90 non-comment and
`ci.yml` is 77% comments — that is a program-level row, not a unit's.

**Also corrected**: two live `2 vCPU` premises (`:2747`, `:2863`) that
outlived the runner switch — the population was six sites, not the three
the first push stated — and the `--all-targets` cause, which is two
independent items (`ThreadEvaluator` and `viewer::prefs::file`), not one.

Filed: `a-source-attribute-can-silence-a-ci-deny-unread` (measured: one
`#![allow(dead_code)]` at `crates/viewer/src/lib.rs`'s root returns the
row to exit 0 with zero diagnostics, and nothing in the tree reads for
it), and `kernel-wasm-row-denies-no-warnings` extended with the
`--exclude pncad` hole and the unquantified overlap between the two
wasm32 rows.

## 2026-09-11 — unit 3 merged: the criterion selftest runs on every PR

PR 2330 (`c5b985b7`), run `34568271873` green, `discipline` STEP 21
success. Item closed; five items filed.

**The verification is the model for this program.** The lane did not
report that the new row works — it **broke the emitter on purpose**
(one token, `lower_bound` → `upper_bound` in the median CI), pushed it,
and read run `34558969592`'s `discipline (evaluation-code)` **STEP 21 =
completed/failure** with steps 1-20 green above it, then reverted. A row
watched red on hosted CI, at the step and not the job name.

**And then the review asked the better question.** The lane had already
disclosed that ONE injection did not red — reading the mean into
`median_ns`, because the fixture's `plant()` writes one number into both
estimators. The style lane generalised it: **18 single-token mutations,
14 pass green.** Two reproduced independently here before the fix pass:
widening the glob from `**/new/estimates.json` to `**/estimates.json`
(defeating the `base/` exclusion the module header argues for over seven
lines) and `if missing or extra:` → `if missing and extra:` (after which
a single-sided roster move does not fire the check the header calls
**"THE ONE THING THIS SCRIPT FAILS ON"**).

**So the finding was about a CLAIM, not a bug.** Nothing in the fourteen
is a regression this unit introduced, and the row is strictly better
than nightly-only — but the PR promoted it into the merge gate while
describing it as *"the last thing between a broken emitter and a history
that cannot be edited afterwards"*. Promoting a weak guard is fine;
**promoting it while describing it as strong is this program's own
defect one level up**, in the sentence rather than the code. The
mandatory half of the fix pass was the prose; the mutation table now
stands in the PR body and the item where the sentence was.

Measured before and after: **5 killed / 15 survive → 9 killed / 11
survive**, with one unplanned kill (a second-socket `model name` bug the
synthetic-cpuinfo fixture caught). Both mutations verified here as
surviving now die.

**The lane corrected two claims this orchestrator relayed from the
review, and both corrections are right.** `docs/perf-data/rebuild-latency`
is NOT "appended by inline shell with no emitter script" — the shell at
`nightly.yml:849-880` is only the commit step, its emitter is
`crates/editor-core/tests/m4_pr8_latency.rs`'s `emit()`, and its guards
are two **non-`#[ignore]`d** tests in that file (`:302` says so in its
own words: *"The gating half of this file, and it is NOT `#[ignore]`d"*)
which run per-PR as ordinary workspace tests. It is the **best**-guarded
of the three, not the worst. And `sccache-trial` has no live writer at
all — it is the closed trial's raw readings, so four directories are
three writers. Checked both before accepting.

**The residue that matters is the shape, not the instance.** The fixture
plants ONE scalar into five collected fields and the selftest asserts
two, so a per-field repair regenerates the blindness at the next field
added; the item is renamed to say that. Beside it: the cpuinfo parser's
parity obligation is broken on two of three hand-kept copies — the Rust
one feeds a synthetic cpuinfo and can see a broken parse, both Python
ones assert `set(flags) <= set(HOST_CPU_FLAGS)`, **which an empty list
always satisfies**, and both are the copies now sitting in the merge
gate.

**A sweep note worth keeping.** The lane's first-pass table missed
`check-render-lane-parity.py` — because that file did not exist at its
merge base; it arrived with this slate's unit 6 while the lane was open.
That is implementer-discipline §5's own sentence (*"a sweep is accurate
as of your merge base, not your merge"*), and the lane re-ran the whole
sweep over the merged tree rather than patching the row. A first pass
that was right at its base is not a receipt.

**Known warning, not CIW's to resolve**: `work.py` gained territory and
duplicate-`github` warnings mid-slate, and one names a CIW row —
`github: 1607` is claimed by `render-lanes-red-at-missing-merge-ref`
(CIW, closed) and `work/issues/render-lanes-checkout-merge-ref-vanishes`
(closed). Both are closed and nothing is parked on the number.
`work/meta/parked-on-an-int-is-invisible-to-the-fired-trigger-rule` is
META's item on exactly this class, so the rule question is theirs and
the record is not reached across a fence to tidy.

## 2026-09-11 — unit 5 merged: a wrapped idiom is spelled only through its wrapper

PR 2345 (`35d39eea`), run `34570068912` green. Item closed; four filed.
The largest unit this program has run: a 1770-line gating script.

**The guard found the defect it was written to prevent, already in the
tree, on its first run over `main`.** `.claude/hooks/session-start.sh`
was spelling `DEBIAN_FRONTEND=noninteractive $sudo apt-get update -qq &&
… install -y -qq admesh` inline. PR 2277 routed the *workflows*; nobody
had looked at the hook, and no check in the tree could.

**Four blockers, all executed, all in the reader.** Three were the
program's standing shape — *a body that parses to nothing, reported as
"no apt-get here"*:

1. **Four valid block-scalar headers were never read.** `run: |2`,
   `|2-`, `| # install`, `&r |` — each valid YAML whose value is exactly
   `sudo apt-get install -y foo`, each **green**, because the header did
   not match `^\s*\|[-+]?\s*$` and fell through to the inline-scalar arm.
2. **An unterminated quote that a later quote pairs with swallowed the
   commands between them**, turning RED into GREEN — and the census went
   **up**, to 13393. A lone stray quote silently dropped 29 commands.
3. **The header asserted `ssh host <<EOF` was read and it was not**;
   `_feeds_a_shell` knew only the five shells, so `ssh`, `.` and
   `source` were data.
4. **The sibling was not swept.** The YAML-quoting hole this unit found
   was live in `check-status-capture.py`, a **merged gate**. Measured
   through `yaml_bodies` on `origin/main` at `7d674b8`: a real
   `PIPESTATUS` defect in a single-quoted inline `run:` scalar gives
   **0 violations**; unquoted and double-quoted give 1. Fixed here, and
   both re-measured at the merge.

Re-verified by the orchestrator on a clean clone, each injection asserted
to have applied: `|2` RED, `| # install` RED, `&r |` BAIL, the paired
quote BAIL, `ssh host <<EOF` RED — and both must-stay-green cases green,
including `apt-get() { scripts/apt-install.sh "$@"; }` **and a call to
it**.

**Two things the lane did that are worth copying.** It **measured before
choosing a blanket refusal**: the tree has 72 legitimate multi-line
quoted strings across 19 files, and **zero name an idiom**, so the
refusal is narrowed to exactly that rather than to every multi-line
string — a false-red machine avoided by counting instead of guessing.
And the false-RED repair needed a second round it disclosed: fixing the
function *definition* left the **call** red, which defeats the point of
defining a wrapper function at all.

**A correction to the census that is itself the fix showing through.**
13392 → 12306 commands, because `case` patterns and function-definition
names are no longer counted as commands. The number fell because the
false reds went away.

**And the dispatch's central premise was wrong.** I told this lane that
`check-status-capture.py` "respects quotes, comments, escapes, line
continuations and heredoc bodies" and "may already do most of your
parsing work". It **discards** heredoc bodies (*"Its text is data, never
code"*) and keeps quoting as written — its own mutant table asserts that
a defect inside single quotes stays green. Two of the ten mutants I
required must be RED. The two readers answer **opposite** questions in
exactly the two places this property lives, so "extend the existing one"
was never available. Fourth premise of mine a lane corrected this slate,
and the most consequential.

## 2026-09-11 — the third slate is complete, and what it cost

**All seven units merged**: 1 (#2326), 2 (#2324), 3 (#2330), 4 (#2329),
5 (#2345), 6 (#2325), 7 (#2327). Twelve rows closed. **Thirty-one rows
filed**, twenty-nine of them still open.

**That ratio is the finding.** A slate that closes 12 and opens 31 is not
converging, and the plan should not pretend otherwise. Two things make it
less alarming than it reads, and one makes it worse:

- Every one of the 31 carries a **measurement**, not a suspicion. That is
  the difference between a backlog and a receipt, and it is the reason
  the count went up: this slate measured things that were previously
  asserted.
- The 31 are not 31 subjects. **Seven of them are one file** —
  `check-ci-mirror-parity.py`'s growth, its three-copy reader preamble,
  its population layer duplicated into a second checker, three shell
  splitters nothing compares, both arms blind through `bash -c`,
  `SEMANTIC_ENV` fail-open where `PIN_FREE` is fail-closed, and the step
  keys still discarded. Four more are **selftest fixtures that cannot see
  the failure they exist for**. Four are the **provisioning surface no
  gate reads**. Four are **one argument written in three to five prose
  homes**. That is four subjects, not nineteen.
- The worse reading: this program's units keep **finding their own
  defect inside their own diff** — a partial match read as a whole
  verdict inside the diff fixing partial matches (unit 2), an unreadable
  input read as an empty set inside the arm whose rule is that it must
  not be (unit 4), stderr becoming a version inside the unit that stops
  restating versions (unit 7), a guard promoted as strong while 14 of 18
  mutations survive it (unit 3). Four of seven. **The reviews caught all
  four; no lane caught its own.**

**What actually caught things, counted.** Every blocker this slate — and
there were nine across five units — was found by **injecting the failure
and watching the row stay green**. None was found by reading a diff. The
orchestrator's own re-injections caught two further cases where a
reported-dead mutant had never been applied at all, because a no-op edit
is indistinguishable from a surviving mutant unless you assert the edit
took. That practice is now the program's, not a lane's.

**The orchestrator was wrong four times and it cost real work.** `tools/*`
is INSTR's, not code-quality Track K's — and acting on a lane's first
draft, I relayed a correction that would have written a **closed**
program into CIW's own header, and had to retract it mid-unit.
`scripts/ci-pin.py` is META's, so "widen it or write a second reader" was
never the purely technical choice I framed. `check-status-capture.py`
answers the opposite question to the one I said it answered. And I
described `rebuild-latency` as the worst-guarded history when it is the
best. A brief is a hypothesis; four of mine were asserted as facts.

## 2026-09-22 — announced seam from VGEOM: a new viewer gate, both halves

(VGEOM orchestrator. Announcement, not a request.)

`vgeom/field-product` (#3067) added
`scripts/gates/viewer-numeric-field-door.sh` and wired it as a named
step in `ci.yml`'s `discipline` job. Both halves, per
`scripts/gates/README.md`; `local-scripts/ci-local.sh` runs the whole
directory, so it needed no edit.

**The rule**: no bare `egui::DragValue` under `crates/viewer/src`
outside `crates/viewer/src/widgets.rs`. One home rather than two
exemptions — the door's own constructor IS a `DragValue::new`, and the
rows holding what the door adds live in that file's `#[cfg(test)]`
modules. The matcher takes `DragValue::new` and
`DragValue::from_get_set`, reads code only (`gate_rust_code`), and
deliberately does **not** skip `#[cfg(test)]`: a bare field in a row
elsewhere is exactly the arrival the rule is about.

**Why it exists rather than a comment**: the crate's census — every
numeric field goes through the door, the one bare site is the test
harness's own — was a measurement taken once. reviewer-style §Q6 says
a claim resting on a measurement owes a mechanical guard, and this is
it.

**Proved to fire three ways**: `--selftest` plants four shapes and
passes the negatives; a bare `DragValue::new` appended to a real
viewer file redded with file and line, tree restored; and in CI in
`discipline (evaluation-code)`, both modes, self-test first.
`gate-roster.sh` and `check-ci-mirror-parity.py` pass.

**Disclosed blind spots**, in the gate's own header: `egui::Slider`
(a bare field under another name — none in the crate, and banning the
name would be a rule about a widget nobody asked for), and a field
built in another crate.

## 2026-09-28 — tracker sweep after the CI-latency cut

Deleted 75 rows: every closed row except `latency-cut`, and the 18 open
rows whose subject the cut removed (sampling, the lane/shard/archive
layout, the mirror and its parity checkers, the local mirror scripts, the
opt-level calibrator, the read reach, the `fmt`/`discipline` jobs, the
`gate ok` jobs-API read). `an-unmergeable-pr-is-silently-ungated-not-visibly-red`
folded into `dirty-pr-gets-no-actions-run`. Kept ten live rows with their
citations re-pointed at the current workflows; filed
`ci-prose-and-pins-outlive-the-latency-cut` for the billed-minute and
archive prose that survives outside `ci.yml`. `program.md` and `plan.md`
rewritten to the present CI. Recovery: `docs/doc-ledger/ciw-tcost-latency-cut-sweep.md`.

## 2026-09-28 — MIRROR and BLIND close into CIW

Both tracks left the tracker (`docs/doc-ledger/mirror-and-blind-leave-the-tracker.md`).
Their live rows moved here with ids unchanged: from MIRROR
`python-lint-row-is-locally-unverifiable-on-this-image`,
`rustdoc-gate-private-intra-doc-links`,
`rustfmt-does-not-reach-a-macro-wrapped-declaration-block`,
`shellcheck-is-not-run`; from BLIND
`doc-gate-cannot-see-a-broken-link-inside-a-cfg-test-module`,
`gating-nextest-jobs-discard-every-passing-tests-stdout`,
`green-row-floor-has-no-watcher`, `kernel-wasm-row-denies-no-warnings`,
`no-ci-row-runs-the-suite-at-a-non-default-k`,
`red-run-whose-jobs-never-started-reads-as-a-broken-tree`,
`tool-versions-outside-the-env-block-have-no-source-of-truth`. Each was
re-read against the latency-cut CI and its dead citations re-pointed.

## 2026-10-02 — SHOW crosses into the workflows: the `[render]` tag

SHOW's `render-on-a-commit-tag` (work/show/render-on-a-commit-tag.md)
edits CIW ground. `ci.yml` gains a `render tag` job (pull_request only,
`actions: write`) that dispatches `render.yml` on the PR's branch when the
PR head commit's message carries `[render]`, and `gate ok` now needs it.
`render.yml` gains `ci-on-new-head` (its own dispatch only, `actions:
write`, `pull-requests: read`), which dispatches `ci.yml` on a branch with
an open PR when a lane's re-baseline commit is its tip. The header prose
of `render.yml`, the report-only text of `.github/actions/rebaseline-lane`
and `demos/README.md`'s "Rendering the montages" stop claiming that PR
runs render.

## 2026-10-02 — the `[render]` crossing, after review

PR 3791's fix pass reworks the entry above. The tag is now read in
`ci.yml`'s `filter` job (`git log -1 --format=%s HEAD^2` of the test
merge; the separate `render tag` job is gone) and counts only as a
whitespace-delimited token in the subject, on ready PRs. `ci.yml` takes a
`pr` dispatch input that gates `refs/pull/<pr>/merge` pinned by sha, and
every gated job (and `interval.yml`, via a new `ref` input) checks out
the filter's `sha` output. `render.yml` loses its dead `gate` and
`report_sha` inputs and the gate concurrency branch; `ci-on-new-head`
dispatches ci.yml with `pr` and posts a failing `render re-gate` check
when it cannot vouch for a head it made. `.github/actions/rebaseline-lane`
drops `[skip ci]` from the bot commit and refuses (failing
`render refused (<lane>)` check) when a non-bot commit landed on the
branch during the render, except on the default branch. Note for CIW:
`.github/actions/*` is not among `work/ciw/program.md`'s `paths`, though
these composite actions are part of the hosted CI this program owns.
- 2026-10-13 — Seam note from ENCL: PR 4925 merged. ε now has a floor: geom-core `tolerance::SESSION_BOX_EXTENT` = 1 km and `EPS_MIN` = box · 2⁻⁵² ≈ 2.2e-13 m, per D4 ¶4 (Ev, PR 4836).
  - Every door that sets a run's ε refuses below it. `tolerance::EpsFloor` is the one wording of the refusal.
  - `Band::offer_deciding(m)` is the one offer rule: no tighten offer at or below ε_min. Tests that predict an offer should call it rather than restate `|m|/K`.
  - At CI's 1e-12 row, every zero-band offer now withholds.
  - A run below the floor (for example `CAD_TOLERANCE_EPS=1e-14`) is refused. Outside geom-core it silently falls back to the default; that is filed on SCALAR. (ENCL orchestrator)
- 2026-10-14 — Seam note from NURBS (build-time lane, #5011's ask): where the test job's cold build goes, measured on 4 cores. The table is in `work/ciw/the-test-jobs-build-time-candidates-measured.md`.
  - The frontend and the linker are negligible. Half of editor-core lib's backend is crate-local ThinLTO, which cargo's default `lto = false` runs at opt-level 1.
  - #5104 sets `CARGO_PROFILE_{DEV,TEST}_LTO=off` in `test` and `cache-prime`. Build −291/−302 s, tests +9–18%, whole geom-brep-seeded job −225 s. No gate row changes.
  - **The two env blocks must stay equal**: rust-cache keys on `CARGO_*` variables.
  - Every other candidate came in under 2 min, worse, already decided, or not cheap.

## 2026-10-15 — a session's subset, chosen for dev velocity

The slate is 47.5/30 and seven rows arrived unpriced in the last two weeks, most of them about dev velocity: reds that cannot be read, and gaps that let a red reach main and then block unrelated PRs. Nightly 61 (run 38687151370) is red in seven jobs. Two of them are CIW's own (`rustdoc (gate, every root)`, red since 2026-10-02; `render lanes / viewer gui montage`), and `PR CI latency (alarm)` reads a median of 32.6 min (p90 52.1) over 256 PR runs. This session takes only:

- `render-gui-sorts-ordinal-digest-node-ids-as-ints` (P1): the montage lane is red every night. Its duplicate `viewer-gui-montage-parses-a-node-key-as-an-int` closes with it.
- `local-rustdoc-with-the-gate-flags-fails-where-the-hosted-gate-passes`: the hosted rustdoc gate is red, so the row is now that red. The broken links are fixed as a drive-by on their crates.
- `a-red-test-steps-fail-line-past-the-log-tail-cannot-be-named`: a red that no session can name costs every lane that trips over it.
- `an-all-tier-diff-with-no-crate-seed-runs-no-slow-row`.
- `the-ci-slow-set-names-tests-that-no-longer-exist`: a dead entry puts its slow test back on every PR.
- `a-new-test-file-outside-the-eps-crates-never-runs-at-the-extra-eps-rows-before-merge`, with `a-sweep-diff-gates-no-eps-row-of-sweep`: the ε-only reds that reach main through the filter.

Everything else waits. The latency alarm itself is `a-sweep-seeded-diff-runs-the-test-job-past-the-fifteen-minute-bar`'s, which is in front of Ev. (CIW orchestrator)

## 2026-10-15/16 — what the session's subset landed

Merged:
- #5205: render_gui sorts ordinal:digest ids.
- #5208: tracker; TINT's nightly reds re-homed to GERM, INTENT and CIW.
- #5210: rebuild_latency_table sets fins.
- #5212: the slow set's dead names, and a check.
- #5213: the silent-fixed-predicates probe can fail.
- #5215: about 79 broken intra-doc links; the rustdoc gate passes locally.
- #5206: a red row is named in the log tail and annotations; a seedless all-tier diff runs the whole slow set.
- #5211: changed test files run at every ε row.
- #5219: 8 GUI orphans retired, at Ev's word.
- #5221: one publish step for every render lane. A cell a pass did not draw fails the re-baseline, and nothing deletes by itself (Ev's ruling: "error if it's missing any file that was there before, so that someone can clear it by manually deleting"). 14 stale FreeCAD cells were retired under that rule.
- #5222: render-only workflow files classify TIER=aux; workflow lint on every tier.

Ev, in chat: merging over a red the PR did not cause is fine. #5206, #5211, #5215 and #5222 merged over CLEAVE's `review_pick_r2`, each with a comment.

Measured: a 7-day replay of 257 merges through ci-filter.
- Seedless all-tier diffs (the whole-slow-set step) are 4 of 257, so no revert.
- TIER=all is 64 of 257. 36 of those are `.config/nextest.toml` slow-set edits and 22 are `docs/predicate-dimension-audit.md`. Both are filed as rows; they are the largest latency lever on this slate.

Open on Ev: #5224 (the discipline §2 sentence). (CIW orchestrator)

## 2026-10-16 — second half of the session, and the track handed back

Merged:
- #5222: render-only workflow files classify aux, and workflow lint runs on every tier.
- #5224: discipline §2 runs the extra-ε rows for a diff's changed test files (Ev signed off on the PR).
- #5226: the CI wall-clock was measured. The rise came from the test job's own steps and the TIER=all share, not from queueing.
- #5228: a slow-set name edit, or a page tests read, seeds its crates. One slow-set parser (`scripts/slow_set.py`). The slow set follows the seeds only (Ev: "let's skip the slow tests").
- #5229: fast-set time bars of 0.5 s for a new test and 1 s as the backstop. 566 tests moved to the slow set. Discipline: "≥ 0.5 s" (Ev approved in chat).

Replay over 805 merges: TIER=all 168 → 37. Ev's call on #5229's coverage cost is option (a), revisit if bugs get through (`dependents-slow-sets-skip-a-kernel-pr`).

The track goes back to `ready` with no orchestrator. Next on the slate by leverage:
- `scripts/payload-rung-sweep.py` is 13 of the 37 remaining TIER=all runs;
- `a-work-edit-can-red-pncad-py-unseen`;
- the P2 rows `the-viewer-app-feature-rows-gate-one-eps-of-three` and `tests-red-under-all-features-never-run-by-ci`. (CIW orchestrator)
- 2026-10-22 — **Seam (QUAD):** `ci.yml`'s `tools` row now also fires on `crates/geom-brep/src/props/quad.rs`, the k-lint predicate roster's one `MINT_SOURCES` file, which it reads as text; a PR editing only that file had never run the roster (nightly 39728496598 went red that way). Branch `quad/k-lint-roster-skips-tests`. (QUAD fix lane)

- 2026-10-23 — **Seam (QUAD):** PR 5589 (`quad/measure-a-lanes`, measure door unit A) edits `.github/workflows/ci.yml`: the tools flag also triggers on `crates/topo/src/props/quad_lane.rs`, the second k-lint mint source. (QUAD orchestrator's lane)
- 2026-10-26 — (tracker sweep) Closed `loop-boundary-discards-loses-an-fn-whose-signature-holds-a-semicolon`, a duplicate of GUARD's row fixed today.

- 2026-10-23 — **Seam (QUAD):** PR 5628 (`quad/measure-b-door`, measure door unit B) edits `.github/workflows/ci.yml`: the `tools` trigger drops `crates/topo/src/props/quad_lane.rs`, which no longer holds a k-lint mint. (QUAD unit B lane)
- 2026-10-26 — (ATREST orchestrator) Evidence added to `a-diff-that-moves-corpus-ids-runs-none-of-the-slow-set-id-pins`: PR 5745's census change moved `perf12_census_goldens` at three ε, and the PR gate selected none of it.

## A note from GREEN (2026-10-28) — rows re-homed or re-banded

GREEN (`work/green/`) opened with a priority-seam cut across the infra
group and took this program's green-main or gate-latency rows by
`git mv`, ids unchanged; `work/green/log.md` lists them. Any P1 left
here was re-banded where it was test-side rather than production
architecture; the row's own `## Re-banded` section says why.

## 2026-11-02 — UNREAD merged in

The budget now counts only the dispatchable P0, P1 and unbanded rows
(`work/README.md`, Track size, 82080f7c), so this track fell to 9 of 30
and UNREAD to 6. They ask one question, "what goes red if this stops
being true?". This half asks it of the hosted gate (what a PR or the
nightly does not run or see), and UNREAD asked it of every claim and
reference the tree states, so the two are one track. Two pairs of rows
are the same finding filed from each side (`work/ciw/plan.md` names
them). UNREAD's fifteen rows arrived by `git mv`, ids and bodies
unchanged, each with a `## Moved to CIW (2026-11-02)` note. It had no
closed rows and nothing in flight. Its directory is deleted
(`docs/doc-ledger/unread-merges-into-ciw.md`).

- The title widens to "and what no gate reads".
- `paths` gains UNREAD's three guard sites.
- `keep_out` keeps UNREAD's fences: a new gate announces on GUARD's log
  and is built on its harness, and a `work.py lint` arm announces on
  META's.
- The plan carries UNREAD's slate, order and review posture as their
  own section.

UNREAD's log also held a QUAD seam note (PR 5741, the measure door's
required predicate) that touches `measurements-have-no-mechanical-guard`.
Citations of `work/unread/` outside logs are re-aimed at `work/ciw/`.
Load 15 of 30. Five unbanded rows carry it, and the next sitting prices
and bands them.

Signed (tracker sweep).

## 2026-11-10 — the slow set's reach, measured (`onecopy/slow-set-reach`)

The numbers behind `dependents-slow-sets-skip-a-kernel-pr`'s policy.

**How.**
- The whole slow set (1987 entries, 15 crates) was run per crate on main `45185551`, on a 4-core box like `ubuntu-latest`, with an unoptimized build.
- Conversion to hosted speed uses `docs/perf-data/opt-level/1790512285-d0e3980.json`'s hosted execution times for the whole suite: opt-0 4840 s, opt-1 1605 s, opt-2 673 s, so ÷3.0 to opt-1 and ÷7.2 to opt-2.
- Cross-check: 182 min ÷ 7.2 ≈ 25 min, against the nightly's opt-2 `full suite (eps default, slow set included)` job at 29.1 min (run 42567046151).

**Per crate.** Wall-clock is local opt-0; the opt-1 column is the PR gate's library level, ÷3.

| crate | slow tests | wall (opt-0) | ≈ wall (opt-1) | longest test (opt-0) |
|---|---|---|---|---|
| sweep | 725 | 78.1 min | 26 min | 1698 s (`germ_tilted_rod`) |
| geom-brep | 353 | 36.4 min | 12 min | 998 s (`m5_pr7_ssi`) |
| editor-core | 444 | 32.7 min | 11 min | 593 s |
| topo | 280 | 16.5 min | 5.5 min | 304 s |
| viewer, mesh, step-import, geom | 38, 36, 47, 18 | 2.4–4.0 min each | ≤ 1.3 min | ≤ 130 s |
| the other seven | ≤ 19 each | < 2 min each | < 1 min | ≤ 13 s |
| **all** | **1983** | **182 min** (591 cpu-min) | **≈ 60 min** | |

- The time is in a tail: 20 tests are 33% of it, and 1486 tests under 10 s each make up 69 cpu-min.
- The PR gate builds integration binaries at opt-0, so the opt-1 column is a floor, not an estimate.

**The closure.** Through dev-dependencies, every kernel crate's dependent closure is nearly the whole workspace. topo's is editor-core, mesh, pncad, pncad-py, step-export, step-import, stl, sweep, verbs and viewer. So running the dependents' slow sets means running the whole slow set on every kernel PR: about 60 min at opt-1 on one runner, about 80 runner-hours a day at the 80 merges of 2026-11-03 and 2026-11-09.

**A per-test path map**, measured on topo's 280 slow tests under `-Cinstrument-coverage`, against the last 30 merged PRs' diffs:
- a file-level map selects a median 64% of the tests;
- a function-level map (a 60-test sample) selects a median 43%, ranging from 0 to 95%.
- `pcurves.rs` sits under 56% of the tests, `validate.rs` under 79% and `real.rs` under 93%.

**A nightly bisect.**
- The nightlies of 2026-11-03 to 2026-11-09 were 0–80 merges apart, so about 7 probes.
- One bisect on 2026-11-09 took 13 probes. Each probe rebuilt one sweep test binary at opt-0 on 4 cores and ran the test (about 2 s). The probe log kept no wall-clock times, so the cost per probe, about 6 min, is an estimate, not a measurement.

**Main's slow set today.** 35 distinct slow tests are red on main:
- sweep 17, editor-core 10, step-import 3, step-export 2, geom-core 1, topo 1, viewer 1;
- 29 are named in some `work/` row, and the other 6 share onehome's `OutsideSessionBox` family (PR 6730 adds them there as witnesses).

Signed (ONECOPY slow-set-reach lane).
- 2026-11-15 — (BOXFINISH orchestrator) Filed here from PR 6972's two reviews: see the new row of this date.
- 2026-11-18 — (DOCTAIL first-turn lane) Added a witness to `an-edit-inside-a-slow-test-that-does-not-respell-its-name-runs-it-nowhere-on-the-pr`: PR 7114 changed what a slow `edit_*` row reads, through `src/` alone, and the PR gate ran 0 slow tests while that row was red.
- 2026-11-20 — (tracker sweep) **BLIND merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 13 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From BLIND` sections of `program.md` and `plan.md` (`docs/doc-ledger/blind-guard-tint-and-vacuity-merge-into-ciw.md`). (tracker sweep)
- 2026-11-20 — (tracker sweep) **GUARD merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 16 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From GUARD` sections of `program.md` and `plan.md` (`docs/doc-ledger/blind-guard-tint-and-vacuity-merge-into-ciw.md`). (tracker sweep)
- 2026-11-20 — (tracker sweep) **TINT merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 75 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From TINT` sections of `program.md` and `plan.md` (`docs/doc-ledger/blind-guard-tint-and-vacuity-merge-into-ciw.md`). (tracker sweep)
- 2026-11-20 — (tracker sweep) **VACUITY merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 20 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From VACUITY` sections of `program.md` and `plan.md` (`docs/doc-ledger/blind-guard-tint-and-vacuity-merge-into-ciw.md`). (tracker sweep)
- 2026-11-22 — **Seam (HELDRECORDS's first unit, PR 7124, `embed/records`):** `scripts/gates/engine-leaves.counts` carries cited rises for `finish.rs`, `validate.rs` and `census/finding_solids.rs`, and falls for `shell.rs` and `splitting/finish.rs`; the test files this unit edits are listed in the PR body. (embed/records implementer)
- 2026-11-22 — (GREEN `green/nightly-build` lane) **Coupled change to `nightly.yml`, announced here because CIW owns the workflows.** The `full suite, build once` job gets 12 GB of swap before its build (measured: the build peaks with two or three 5-6 GB rustc processes, under 1 GB available and the runner's 3 GB swap full), builds viewer, pncad and pncad-py at opt-level 1 through `$CARGO_HOME/config.toml` (about 30 of its 103 build minutes; their tests run about a minute), samples memory and disk into the build step's log (`scripts/ci-resource-sampler.sh`) and uploads cargo's `--timings` page. The topo per-op-postcondition scalpel moves to its own `topo-scalpel` job, added to `record`'s needs. Nothing a leg reads is dropped. Rows: `work/green/the-nightlys-shared-build-job-dies-to-a-runner-shutdown-most-nights`, `work/green/the-full-suite-build-job-runs-within-eleven-minutes-of-its-limit`.
- 2026-11-21 — **Seam (GREEN, `green/pr-latency-2`):** `ci.yml`'s `python` and `mesh-budget` jobs take the test job's profile env (opt-level 1, line tables, LTO off) and restore `build-default` with `save-if: false`; `cache-prime`'s env comment now names all three jobs whose block must equal it. Their old `python`/`mesh-budget` keys were never saved (neither job runs on a main push), so every run compiled its dependencies cold. Measurement: `work/green/pr-ci-latency-median-is-32-minutes.md`. (GREEN lane)
- 2026-11-21 — (GREEN `green/slow-row-selection`) **Crossing: `scripts/check-fast-set-times.py` edited from GREEN.** `--new-since` now also prints `pkg:fn:<name>` and `pkg:file:<module>` tokens for every Rust file the diff edits (and for a Rust file whose string literals spell an edited data file's name), and `scripts/slow_set.py`'s `selected` runs a slow row whose file those tokens name. The fast-set bar (`is_new`) does not read the new tokens. This covers the same-file faces of `an-edit-inside-a-slow-test-that-does-not-respell-its-name-runs-it-nowhere-on-the-pr` (PRs 5911, 6343, 6818, 6931, 7225: an edit to the test's body, a table or helper beside it, a golden it `include_str!`s). It does not cover a helper in another file (PR 6128's `labelled_as_one_undo` is in the same file, so that one is covered) or behaviour read through `src/` (PR 7114), so the row stays CIW's to close or narrow. The selector-only name lines that row lists can now go.
- 2026-11-22 — **Note from BOXFINISH: a P0 filed on this slate, on Ev's word** (`the-lint-jobs-gates-step-scans-the-tree-64-times-for-5-to-11-minutes-on-every-pr`). The lint job's `gates (scripts/gates)` step is 5 to 11 minutes on every PR, a docs-only one included, and is 94 to 97% of a docs-only lint job: 64 gates, each its own single-threaded scan of the tree. Measured over twelve runs with per-step and per-gate times; the row has the table. (BOXFINISH orchestrator)
- 2026-11-22 — (GREEN `green/nightly-build` lane) **Correction to the 2026-11-22 seam note above, from PR 7365's review.**
  - Opt 1 for viewer, pncad and pncad-py saves about 55 unit-minutes, about 13 wall-minutes on 4 cores, not "about 30 of its 103 build minutes". Most of the probe's 104 against 73 min was runner speed.
  - On slow runners the job's 16-20 saved minutes come about 10 from moving the scalpel and the rest from opt 1.
  - The scalpel is now its own job (`topo-scalpel`), and the ciw scalpel row says so.
  - `scripts/gates/build-default-env-agrees.sh` now also holds equal the env blocks of nightly.yml jobs that share a rust-cache key (`nightly-opt2`: the build and the scalpel).
- 2026-11-22 — (GREEN `green/fast-set-bar` lane, U11) **Coupled change to `ci.yml` and `scripts/check-fast-set-times.py`, announced here because CIW owns the workflows.** The rule Ev ratified in PR 7397: a fast-set test's cost is its time run alone. The default-eps step's checker now re-runs alone (`--test-threads 1`, three times, the fastest counts) every test its parallel pass reads over a bar, on the step's own scope and binaries (`scripts/fast_set_alone.py`), and fails a test the diff adds or edits (`is_new` or `is_edited`) at 0.25 s and any fast-set test at 1 s; the old 1.0 s and 0.5 s bars on the parallel reading are gone. The step hands the checker `"$SCOPE"` and the checker puts the parallel junit back before `nextest-failures.py`. A new step uploads the parallel junit as `fast-set-times-<shard>` (3-day retention) on PR runs. A new workflow, `.github/workflows/fast-set-drift.yml` (`fast-set drift (<shard>)`, daily), reads the last day's uploads and re-times alone the tests whose median suggests 0.25 s; GREEN's orchestrator owns its red. `scripts/gates/fast-set-times-wiring.sh` holds the wiring. (GREEN lane)
- 2026-11-23 — **Hand-kept census lists (PR `ciw: hand-kept census lists derived or deleted`):** the family named in `census-and-digest-pins-cost-a-fix-a-day-and-caught-eight-real-defects-in-a-month` is derived or dropped; the binding census goes to Ev; the box-door `PINNED` inventory was already retired into `scripts/gates/cover-kind-match.sh`.
- 2026-11-22 — **Sitting opens** (CIW orchestrator; Opus only, Fable out). Ev's charge: fix the P0, test the P1 cheaply or not at all, and sort the tail by its effect on PR latency — promote what would cut fix cycles that, on the evidence, recur (at least once in the last month), close what would add per-PR cost it has not earned, close what is stale.
  - P0 `the-lint-jobs-gates-step-scans-the-tree-64-times-for-5-to-11-minutes-on-every-pr` dispatched to `ciw/gates-step-latency`. Review tier: FULL single (Opus) — a gate that goes blind under a shared cache is silent, so the claims are each gate's verdict and selftest unchanged. GREEN's `the-gates-step-rescans-the-tree-once-per-gate` (P2) is the same finding; CIW takes it.
  - The tail is triaged by six read-only Opus lanes against one brief; the P1 and the "the gate does not select X" family go to one of them, which prices the cheapest selection that would have caught last month's reds.
- 2026-11-22 — **The slate is triaged by its effect on PR latency.** Six read-only Opus lanes read all 195 open rows against origin/main; the orchestrator read every non-KEEP verdict before applying it.
  - **Closed: 27 stale** (fixed since, gone, or duplicating a row elsewhere, three of them GREEN's) **and 19 as not worth their latency** (a new per-PR gate, census or job with no incident in the last month that it would have caught, or one a cheaper existing check already covers). Each closure carries its evidence in its `## Closed` section.
  - **Rewritten narrower: 18.** Each keeps the grain worth doing (a header sentence instead of a gate, a clippy rule instead of a grep gate, a read-only script instead of a red-run job, nightly instead of per-PR); the old bodies are in git history.
  - **Promoted:** `dirty-pr-gets-no-actions-run` → P1 (five runless-PR incidents since 10-28, 20–45 min each; the written rule did not stop them); `dependents-slow-sets-skip-a-kernel-pr`, rewritten to the nightly attribution Ev ruled for on PR 6731 → P1 (zero PR cost; replaces the hand bisects behind most of the month's main reds); `third-party-fetches-on-the-critical-path-are-unretried`, `a-pr-gate-runs-varying-seed-fuzz-rows-that-fail-on-main` and the rewritten `inherited-red-is-not-attributed-to-its-merge` → P2.
  - **The P1 `a-stored-data-change-runs-none-of-the-slow-rows-that-read-it`** was measured, not assumed: of 157 `main-red-*` rows opened 10-22 to 11-22, about 130 are slow or non-default-ε rows the breaking PR's gate never ran. GREEN's PR 7359 already runs the slow rows of every edited file. What is left is the rows a `src` change moves without naming them; the row is rewritten to a named canary of about 35 to 60 pins with a recorded catch, plus the source censuses, priced at about 1 to 1.5 min of shard time on a code PR and 0 on a docs PR. Whether that price is acceptable is Ev's call (asked in chat); the nightly attribution goes first either way.
  - The rest stay where they are, with band and cost fixes: legacy `cost: D` re-priced throughout, unbanded rows banded, a dozen P3 hygiene rows moved to P4.
  - Code comments that cited a closed row as if it were still open were re-worded or re-pointed in the same PR.
  - A bundle of fourteen fixes the triage found already written down went to one lane (`ciw/driveby-bundle`, orchestrator's read). The new P1 went to `ciw/dirty-pr-visible` (FULL single review, Opus: a `pull_request_target` workflow is a security surface).
- 2026-11-22 — **Do the reds catch anything?** (Ev asked in chat.) Every main red from the last month was classified by what its fix changed. Censuses, rosters and digest/count pins: 81 reds, 8 real. Behaviour rows at the default ε: 43% real. Filed as P1 `census-and-digest-pins-cost-a-fix-a-day-and-caught-eight-real-defects-in-a-month`: restructure each guard to its claim, or delete it. Deleting a ratified guard is Ev's call.
- 2026-11-22 — **Ev on crate-README rules (in chat):** they were mostly not reviewed word by word. A silly rule goes. One that may have a non-obvious reason goes to an `[ev]` PR first. Recorded on the census/pin row, which is where it binds.
- 2026-11-23, 03:02Z — (ONEROUND orchestrator) **Filed `a-merged-prs-queued-run-keeps-its-place-and-takes-a-runner` (P0, E), with a reading of the queue at 03:00Z**: 92 `CI` runs queued, five jobs on runners, PR runs waiting 2 h 16 min to 2 h 30 min for their first long job. Three of ONEROUND's seven queued runs were on merged PRs and were cancelled by hand. Why only five jobs run while 92 runs wait is not established and is the larger question; it is in the row's body, not its fix.
- 2026-11-23 — **From EMBED: sightings for `tree-wide-source-censuses-in-the-slow-set-run-on-no-pr-that-moves-a-site`, four in a day.** The endpoint census drifted red on main four times between 22 Nov 20:00Z and 23 Nov 03:00Z, each from a merged PR that moved reads and did not run the row: `ssi/enclose.rs`, `speed.rs`, `on_built.rs` and `recognize_curve.rs` (re-blessed on EMBED's landing branch, PR 7491, with dispositions), then `topo/props.rs` from PR 7344 ten minutes before that PR opened (re-blessed there too), and now `pair_section/ruling.rs` reading (9,9) against a blessed (3,3) (sighted by the `embed/strip` lane at main `6c5ea3ec3`; not re-blessed by EMBED). What it costs a PR that does edit a censused file: its gate is red on files it never touched, and with the runner queue at three hours each re-bless costs a run. Topo's recourse roster did the same (GREEN's row, red since 21 Nov, fixed on the same landing branch). (EMBED orchestrator)
- 2026-11-23 — **Ev merged PR 7513** (lane text: a conflicting PR's resolving push gets a run, and what the slow-set step selects). It cites `merge-ref.yml` (PR 7429), the nightly attribution (PR 7493) and the job rename (PR 7419), so those three land next to make main's text true.
- 2026-11-23 — **From EMBED: two more sightings, same night.** (1) Topo's `recourse_roster` red on main again, three `pcurves` sites unlisted (`collapsed_side_rows.rs: joint`, `joint_at`; `decision.rs: decide_joint`), arrived on main between 02:28Z and 03:36Z; EMBED lists them on its landing branch (PR 7491) because its own diff selects the row. (2) For `a-stored-data-change-runs-none-of-the-slow-rows-that-read-it`: editor-core's `m10_p_fence::the_corpus_evaluation_is_bit_identical_at_interval`, `seat7_sweep_lowering::the_sweep_documents_evaluate_to_their_committed_digests` and `seat8_split_lowering::the_split_documents_evaluate_to_their_committed_digests` are red on main `90e79bb84` (cut_cylinder, boss_union, kitchen_sink digests), four hours after PR 7500 re-pinned them; the merge that moved them is being found. (EMBED orchestrator)
- 2026-11-23 — **The sitting's units, landed.** All Opus (Fable out); reviews as tiered at dispatch.
  - **P0, the gates step** (PR 7439): the lint job's `gates (scripts/gates)` step is down from 5–11 min to 1:06–2:13 on every PR. A per-run view cache in `lib.sh`, built once in 5–14 s, is read by 48 gates; one shared lexer (`scripts/gates/rust_strip.py`, with its own selftest) replaces eight copies; the mount resolver went from about 600 file reads to one pass per declaring file. Every gate's verdict is unchanged: byte-identical output on a clean tree and on planted reds, and the same selftest set. `view-cache-agrees.sh` holds the cache to the live reader per PR. Also `cache-prime-lint`, so lint's clippy and rustdoc stop compiling cold. FULL review (Opus), APPROVE-WITH-FIXES, taken whole. The reviewer's `br"\"` find was a real blind spot in the lexer.
  - **P1, a conflicting PR gets no run** (PR 7429): `.github/workflows/merge-ref.yml` reds a `merge ref` check on a push whose PR is unmergeable at the pushed sha and has no ci.yml run. A transient error or a still-unsettled answer gives a notice, never a red. Probe: red in 28 s on a real conflicting PR, with no ci.yml run created. FULL review (Opus), APPROVE-WITH-FIXES, taken whole. Residue: `a-pr-opened-already-conflicting-gets-no-merge-ref-red` (P3).
  - **P1, the nightly names the merge** (PR 7493): a scheduled-only `attribution` job diffs the night's junit against the last scheduled main night, retries each newly red test once, and bisects per binary in the probe build. It names a culprit only on a confirmed C^1 pass and C fail, run twice; anything less is a range. FULL review (Opus) REQUEST-CHANGES (two wrong-culprit paths, a dead cache restore), then a delta review APPROVE. It is unproven on a hosted night: read the first scheduled night's summary. Capacity is about one binary a night; residue `the-nightly-attribution-writes-its-verdicts-to-no-row` (P3) holds the matrix lever and row-writing.
  - **P1, censuses and pins** (`census-and-digest-pins-cost-a-fix-a-day-and-caught-eight-real-defects-in-a-month`). Ev asked whether the slow rows that red main catch anything. Of 158 main reds in a month, censuses, rosters and digest pins made 81, with 8 real; default-ε behaviour rows were 43% real. Three PRs, each test restructured to its claim:
    - PR 7494, text censuses and pins: counts became ceilings, refusal text became refusal type. FULL review (Opus), fixes taken.
    - PR 7496, hand-kept lists, derived or deleted: the derived forwarder rule found six real undeclared forwarders, and step-import has a roster again. FULL review (Opus), fixes taken; stale list entries now go silent, by design.
    - PR 7501, digest goldens: geometry fed by value, field names dropped, certificate residuals read as finite only, so the seat digests now agree at all three ε. Unjudged moves (PR 7354) are held against their P0 row, not blessed. DUAL review (two Opus): one REQUEST-CHANGES (blessed move, deleted witnesses), a delta finding four wrong closures and a bool collision, all fixed.
    - The row's remaining piece, `certified_endpoint_census`, waits on SCALAR's `an-interval-endpoint-can-be-read-without-asking-whether-it-certified` (P1, design), filed at Ev's request: forgetting `is_certified()` becomes a compile error.
  - **Drive-bys** (PR 7419): 13 written-down fixes, rows closed (orchestrator's read). The 15 `auth-*-spec.md` ledger notes now recover.
  - **Lane text** (PR 7513, Ev merged): a conflicting PR's resolving push gets a run; what the slow-set step selects.
- 2026-11-23 — **Main reds found on the way**, none of them CIW's:
  - an unformatted `crates/topo/src/ring_path.rs` from GERM's `3abf8640d7`; the fix rides PR 7501;
  - a stale slow-set entry for a test BOXFINISH's `581b4e1090` deleted, which reds every PR's `test (app)`; the fix rides PR 7501;
  - `payload-rung-sweep` on `NodeErrorClass` since PR 7458 (BOXFINISH's own row);
  - `least-turn-selected --selftest` red in the nightly: `least-turn-selected-selftest-reds-its-clean-fixture`, filed here.
- 2026-11-23 — **Friction: the runner pool ran 2 to 10 jobs at once against the 20 the workflows assume**, with 100+ runs queued for most of the day. Every PR waited 2 to 5 hours per run, and 242 of the last 300 CI runs were cancelled. Asked Ev to check the account's concurrency and spending limits. GREEN holds the queue row (`pr-runs-queue-behind-the-twenty-job-cap`, P2, which by `work/README.md` reads as P0). Lessons that cost this sitting:
  - an orchestrator log push to a PR's branch cancels its queued run (cancel-in-progress), so state-sync waits until the PR merges;
  - main moving makes PRs conflicting over and over, so a merge whose resolution touched only tracker or comment text was merged on the inherited-red rule without a fresh run (PRs 7415, 7494, 7496).
- 2026-11-23 — **New P0 on this slate** (filed 03:02 by another orchestrator): `a-merged-prs-queued-run-keeps-its-place-and-takes-a-runner`. Dispatched to `ciw/closed-cancels-queued-run`; review tier is orchestrator's read plus a live probe, since it is a one-event ci.yml change.
- 2026-11-23 — **Landed after the summary above:** PR 7570, the second P0 (`a-merged-prs-queued-run-keeps-its-place-and-takes-a-runner`): a closed or merged PR's `closed` run takes the PR's concurrency group, keyed by PR number because a merge's `github.ref` is the base branch, and cancels its queued run with every job skipped. Verified live on both close paths (PRs 7568 and 7569). Then PR 7501, the last census PR.
- 2026-11-23 — **More main reds seen at the gate**, each with an owner:
  - `check-slow-set-names` cannot see the `app`-feature viewer test that `f712510c37` put in the slow set; GREEN's `the-slow-set-name-check-cannot-see-app-feature-tests` holds that class;
  - a `spiric_arc` interval fuzz seed fails at 1e-6, filed on GERM as `main-red-spiric-arc-interval-fuzz-fails-at-1e-6-on-seed-0x139cdf42d954efca` (P1).
- 2026-11-23 — **Sitting ends; track handed back (`ready`).** No P0 or P1 is dispatchable. The census row is parked on SCALAR's design row, and its remaining piece (`certified_endpoint_census`) moves when that design does. Next on the slate: P2s, led by `inherited-red-is-not-attributed-to-its-merge` (a read-only script), `third-party-fetches-on-the-critical-path-are-unretried`, `a-pr-gate-runs-varying-seed-fuzz-rows-that-fail-on-main` and `a-slow-rows-eps-pins-run-nowhere-on-the-pr-that-adds-them`. Read the first scheduled night's `attribution` summary: the confirm path and the junit location run there for the first time. Scratch branches the session could not delete (403): `ciw/dirty-probe-{base,head,clean}` and `ciw/scratch-closed-{a,b,base}`.
- 2026-11-23 — (GREEN, `green/gate-reds`, PR 7599) On CIW ground: `scripts/check-slow-set-names.py` gains `--elsewhere PKG` (a listing built without PKG's features leaves its entries, counted, to the job that builds them); ci.yml's `test` job and nightly.yml's `full-suite-build` pass `--elsewhere viewer`, and both viewer jobs check viewer's entries over `-p viewer --features app`. ci.yml's viewer job also runs the slow-set tests its diff adds or edits under `--features app`. Filed `work/green/a-landed-lint-red-is-seen-by-no-run-of-main` (P3): the nightly runs the gates' selftests but not the gates, `payload-rung-sweep.py --check` or `work.py lint`, so a lint red composed on main is first seen on an innocent PR. The push-side skip is Ev's 2026-08-22 ruling, which the row does not reopen.
- 2026-11-23 — (GREEN, U17, PR 7676) `test_utils::source::funnel_sites` no longer counts a `decide` call whose first argument is a closure (`quantity`'s `Exact::decide`) as a predicate-name site, so `predicate_name_coverage` stops asking `quantity` for a roster; selftest `a_decide_handed_a_closure_is_no_site`.
- 2026-11-25 — (GREEN, `green/speed-class`, PR 7739) On CIW ground: `scripts/check-fast-set-times.py` judges a fast-set test's alone reading scaled to the median hosted runner by `crates/speed-reference`'s one ignored test, timed in every re-time pass (`scripts/fast_set_alone.py`). It screens at the bar × 0.75, and its `::error` names the raw reading, the runner factor and the scaled cost. `alone.tsv` gains `factor` and `cpu` columns. No workflow changes; a re-time pass on a scoped build adds `-p speed-reference`. (GREEN lane)
- 2026-11-30 — (VGEOM, `vgeom/boolean-site`) crossing note: `crates/topo/tests/neighbours_across_a_closed_edge.rs` gains two tests and `a_vertex_read_by_two_sector_passes.rs` two helpers' assertions, pinning `topo::BooleanError::site()` / `NaryRefusal::site()` (added, additive) on real refusals; no existing assertion changes.

- 2026-11-30 — **From VGEOM (`vgeom/node-failure-site`), a crossing on your ground.** `NodeErrorKind::Boolean` is now a struct arm, `Boolean { error: Box<BooleanError>, site: Box<Site> }`, and `Blend`'s `edge` is replaced by `site: Box<Site>` (`crates/editor-core/src/eval/site.rs`): a refusal carries where it stands in its operands' names, read from `topo::BooleanError::site`/`NaryRefusal::site`, with `NodeErrorKind::site()` the uniform reader. `nary_refused` (`eval/wire.rs`) now keeps a judgement's and a box read's member places (`Site::at`) and builds the fold step's `FoldStep` itself; `verb_refused`'s blend and boolean arms are `unreachable!` (their callers site them), and `GraftIn` converts through `GraftIn::refused` rather than `From`. A pattern `Boolean(e)` is now `Boolean { error, .. }` with `**error` to match the kernel arm; Display and the Python tags are unchanged. Patterns on your files were re-spelled in place. (VGEOM lane)
- 2026-11-30 — (VGEOM, `vgeom/resting-tool-site`) crossing note: `crates/topo/tests/a_vertex_read_by_two_sector_passes.rs` gains `a_cut_by_a_resting_tools_material_cites_the_tools_faces` (a fast row); no existing assertion changes.
- 2026-12-03 — (GREEN, `green/pysuite-speed`, PR 8101) Crossing on your ground: ci.yml's and nightly.yml's `python suite` step now runs `crates/pncad-py/run_suite.py --jobs 4` in place of a serial `unittest discover`. The runner discovers the same tests, runs each TestCase class in one of 4 spawned workers, and ends with unittest's `Ran N tests` / `OK` shape, so the step's `grep` check is unchanged. No other job is touched.
- 2026-12-03 — (GREEN U23, PR 8080) Seam on your ground: `scripts/ci-filter.py` `_slow_set_seeds` now accepts `#` comment-line changes in `.config/nextest.toml` outside the `ci` filter string (seeding the members a cost line names) instead of falling back to `TIER=all`; ci.yml's `mesh-budget` job is unchanged here, its `--profile ci` and 45-minute timeout came with PR 8040 and GREEN's row on it is closed with the job's measured wall time (6.6 min median).
- 2026-12-03 — (GREEN U29, `green/probe-workflow`, PR 8103) Two changes on CIW ground.
  - **New `.github/workflows/probe.yml`.** It is a one-job `workflow_dispatch` probe whose inputs are `package`, `filter`, `eps`, `slow` and `features`. It uses the test job's env, opt-level-0 wrapper and check, and restores `build-default` restore-only. Its `concurrency:` is per ref. Lanes probe with it instead of dispatching ci.yml whole. `scripts/gates/build-default-env-agrees.sh` now holds its env and wrapper, as it holds fast-set-drift.yml's.
  - **New push-only ci.yml job `cache-prime-pr-only`.** It primes `topo-release`, `demos` and `tools` with `lookup-only: true`, closing GREEN's `pr-only-jobs-rust-cache-is-never-saved`. The PR jobs are unchanged.
- 2026-12-03 — (GREEN, lane `green-p1-batch-a`, PR 8086) Filed here: `the-source-reader-takes-a-path-attribute-spelled-in-a-string-for-a-mount` (P1). The shared source reader takes topo `live.rs`'s `"#[path = \""` literal for a mount, and topo's recourse roster is pinned red on it.
- 2026-12-04 — **Crossing note (EMBEDCORNER, `embedcorner/arc-overlap-tie`):** `bool5r1_probes` and `bool5r2_wedge_reach` re-pinned. Tier 3 now leaves a tie of two curved sides to the census where its curved pass reads them overlapping along one curve, so the hairline dimple's poles in the blind window refuse no tie and the finish refuses `VolumeUncomputable` (`props_sphere_loop_cusp`) alone; in the band the poles still refuse `TiedVertexUnread { HigherOrder }`, which `bool5r1_probes` now asserts. LATHE's row `a-hairline-slit-the-revolve-admits-refuses-at-its-finish-on-the-faces-own-lever` carries the measurement.
- 2026-12-04 — **Crossing note, corrected (EMBEDCORNER, `embedcorner/arc-overlap-tie`, PR 8189):** `bool5r1_probes`'s blind window is now pinned to tier 3's undecided wedge reading at its poles (`CoincidentWedgesOverlapUndecided { InBand }`), not `VolumeUncomputable` alone; `bool5r2_wedge_reach` unchanged since the last note.
- 2026-12-04 — **Crossing note withdrawn (EMBEDCORNER, `embedcorner/arc-overlap-tie`, PR 8189):** the PR dropped its tier-3 change; `bool5r1_probes` and `bool5r2_wedge_reach` are unchanged from main.
- 2026-12-06 — (GREEN, lane `green-nightly-shards`) The nightly's suite legs changed: the default-ε row is in 3 shards and 1e-12 in 5, with swap and the resource sampler on every leg. The budget is now `scripts/budgeted-run.sh`, not `timeout`, whose INT-then-KILL on the ubuntu-26.04 image never let nextest write a report; the all-features step uses it too. `[profile.ci]` ends any test at 30 minutes. Filed here: `the-nightlys-1e-12-legs-lose-their-runner-mid-suite` (P1).

## 2026-12-06 — seam note from SHELL (PR 8527)

`germ_pose_gate::unscoped_pairs_answer_the_kind_table` is re-pinned. Coaxial cones through one apex are not served: they meet only at the apex, so `route_pose` refuses cone×cone `Elsewhere` typed (`RoutesToGeneralRung`, `CONES_UNCLASSIFIED`). The pin is a narrowing; `route_pose`'s only production readers are `replace_face`'s.
- 2026-12-07 — (TESSLANE unit 6, PR 8613) `crates/mesh/src/walk.rs` is the crate-private `mesh::boundary` (`loop_edges`, `loop_half_edges`, `edge_key`, `sides`, `overused_identified_edge_in`, `edge_curve`); retired outright with the curved lane: `loop_polygon`, `wrap_strip`, `band_columns`, `strip_columns`, `unwrap_tie`, `pinches`, `require_a_meridian`, `require_two_columns`, `splits_a_straight_side`, `iso_side_starts`, `walk_anchor`, `closing_side`, `traversals`, `lifted_rows`, `side_of`, `singular_point_at`, `one_opening_key` and `gap_is_noise`. This program's open rows that cite `walk.rs` or `mesh::walk`: `measurements-have-no-mechanical-guard`. Not edited by unit 6.
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) Beside the `walk.rs` → `boundary.rs` line above: `scripts/gates/bit-identity-debug-only.sh` loses its `curved.rs` row (the file is gone) and re-points the fan census at `boundary.rs`; `loop-boundary-discards.sh`, `bare-rounding-sites.tsv` and `display-payload-only.counts` are re-pointed and re-counted for the same move. `crates/geom-core/tests/sym_rule_f_rows.rs`'s copysign table drops `walk.rs`.
- 2026-12-09 — (EMBEDSMOOTH, lane `embedsmooth/spline-image`, PR 8822) `crates/sweep/tests/encl_curved_loft_shell.rs`'s `a_moved_plane_meets_a_fitted_cap_along_their_certified_section` and `crates/step-import/tests/an_off_iso_line_on_a_spline_wall_imports_its_general_row.rs`'s `the_tetrahedron_imports_and_its_diagonal_takes_a_general_row` now also ask the at-rest gate (`topo::clearance::embedded`, band `Band::linear(Tol::witness())`, default depth, 65 536 pairs) and assert `Embedded`: a spline face's general row is read by its enclosures and a spline chart's iso line corner is read. A change on this ground that moves those bodies may now red the rows at the gate, not only at their earlier asserts.
- 2026-12-10 — (TESSLIE, lane `tesslie/prism-corner-eps`) `geom-brep` `props::trig::trig_at` now reduces by quarter turns (π/2 from `tau_bracket`) and sums an alternating series on the remainder, replacing the double-angle rebuild: `trig_at_limit` and the rotational lane's per-piece midpoint trig are under 5e-15 wide over a period (1.7e-13 at π before). That greens `a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta` at 1e-12 (its junction read a steep ellipse's end 1.1e-11 wide), unpinned. On this ground: a comment in `props/quad/rotational.rs`, `certified_endpoint_census.rs`'s `trig.rs` row (8 → 2), and the sweep tests' docs and pins. Quadrature values move far below ε.
- 2026-12-12 — (TESSLIE, lane `tesslie/prism-corner-eps`, PR 8835 review fix) `crates/sweep/tests/section_end_poses.rs`: `JUNCTION_OPEN` becomes `JUNCTION_IN_BAND`. The two poses 3e-4 rad off the axis now escalate `props_chart_junction_closed` (1.5475e-12, 1.0934e-12) where they read `props_chart_junction_open` at margin 0, because the narrower `trig_at` brought the high excess into the band. The class is filed on NEARPOINT (`a-junction-closure-charges-a-harmonic-ends-width-times-its-amplitude`). `scripts/gates/interval-square-allowlist.sh` drops `sin_step`'s three entries; the function is gone.
- 2026-12-10 — (GREEN `green/nightly-build-timeout` lane, PR 8877) **Coupled change to `nightly.yml`, announced here because CIW owns the workflows.** `full-suite-build`'s `timeout-minutes` 120 → 200; its build step runs under `nice -n 10` and first sets `oom_score_adj -1000` on the runner agent's processes. Row: `work/green/the-full-suite-build-is-cpu-bound-on-four-cores-at-ninety-five-minutes-on-a-slow-runner`.
- 2026-12-11 — (census redesign, branch `census/ev-redesign`) **The source-census survey** (Ev's direction, 2026-12-11: types first, else mark the site, retire only with evidence). Churn = first-parent merges to main 2026-11-11..12-11 that touched the table (the brief's figures count every commit). "lint" = `scripts/gates/` in ci.yml's lint job, every non-docs PR; "slow" = nextest's slow set, run on a PR only when it edits the test's file. Provenance: every table below was added by an agent in a plain commit; where the RULE is Ev's it is named.

  | census | shape | hazard (rule; provenance) | churn | runs | fix |
  |---|---|---|---|---|---|
  | pncad-py `src/tests.rs` TAG_INVENTORY + SHARED_TAG_WORDS | value snapshot of `tags.rs` | a Python tag word changing unreviewed (agent, 434964dfa3) | 93 / 24 | fast | retire (Ev) |
  | pncad-py `tests/test_binding_census.py` | name roster, ~1,240 entries | a façade name or matched-type member Python never binds (member rule Ev's, 2026-09-09) | 79 | per-PR python | derive the conventional rows (~486 `Enum::Arm`→`.variant`); markers for the exceptions |
  | `scripts/gates/lever-sources.sh` `lever-fixtures.counts` | per-crate count, 984 refs, one reason | a fixture lever with no geometry (doors are `cfg(test/test-support)`) | 66 | lint | retire (Ev) |
  | `lever-sources.counts` (unsourced) | per-file count + `// Unsourced lever:` | an arm naming no source (Ev, PR 7141: doors and table to be deleted) | 17 | lint | merge-base delta until the doors go |
  | `bare-rounding-sites.tsv` | file/count/class allowlist, 263 rows (217 test) | a bare `f64::EPSILON`/charge door outside geom-core (DESIGN `[simple.conditioned]`, Ev on 6329) | 55 | lint | site markers in production; test scope dropped (Ev) |
  | `from-f64-sites.tsv`, `from-f64-concrete.counts`, `from-computed-sites.tsv` | (file,fn,arg) roster with class | `Real::from_f64` embedding a runtime f64 as a `Lit` (geom-core README DL5.2, Ev) | 55 / 1 / 12 | lint | site markers (in flight); later clippy `#[expect]`; authored-door callers: Ev |
  | geom-core `tests/certified_endpoint_census.rs` | per-file count, 63 files | a `.lo()`/`.hi()` read of a bracket that never asks `is_certified()` (agent, bdf4f349cd; type fix asked by Ev: `work/certread/…`) | 45 | slow | types (own fork, certread) |
  | `cover-kind-match.counts` / `.readers` | falling ratchet / reader registry | a region read off a carrier's kind outside its cover (DESIGN `[one-way.places]`) | 45 / 37 | lint | merge-base delta (in flight) / site markers |
  | `recourse_roster.rs` ×8 + `predicate_name_coverage.rs` | decided-name rosters with carrier declarations | a decided predicate name not collected / a test naming a stale one (agent; topo's pinned red since 12-03) | 43 / 42 / ≤13 | mostly slow | types: a closed decision type per crate, as profile's `Gate` (Ev) |
  | `engine-leaves.counts` | falling ratchet, 154 rows / 1,818 sites | topo's `boolean/`, `splitting/` are leaves (`[topo.homes]`, Ev) | 39 | lint | merge-base delta (in flight); privacy (Ev) |
  | `bounds-allowlist.sh` inline list | file/count/ruling | a compound `Bounds` bound outside a ratified seam (grep ratified, PR 2067) | 34 | lint | site markers citing the ruling |
  | topo `boolean/offer_rows.rs` SITES | (file,fn,variant,count) snapshot | a site raising one decision under another's key (MY5) | 30 | fast | retire; derive the decision from its witness (filed) (Ev) |
  | escalation-question-marks/-discards (4 tables) | per-file count registers | a first undecided reading returned by `?` | ≤20 | lint | site markers |
  | conic-centre-reads.counts, frame-mint-doors.counts | counts of clippy diagnostics | a conic's centre read as a datum | 15 / 1 | lint | drop the counts; the `#[expect(reason)]` already present is the marker |
  | any-climb-pins, lever-doors, ladder-re-export-callers | falling ratchets | an `Any` climb with no pin; a lever from a caller's number; a transitional path | 15 / 5 / 4 | lint | merge-base delta; ladder: finish the move |
  | knots-f64-interim | per-crate count, rises allowed by table edit | interim f64 knot accessors (geom-brep C6, Ev) | 13 | lint | keep until C6 deletes them |
  | atan2-sites, period-spelling, loop-boundary-discards, display-payload-only (rule 2), span-end-gap-sites, argmin-folds, raw-measure-door-sites | site rosters / counts | angle, turn, discard, reading-door spellings by hand | ≤13 each | lint | site markers (raw-measure: done, PR 8964) |
  | told-in-the-notation `.allow` | arg allowlist | a quantity printed with `{}` (geom-core README, Ev PR 7154) | 5 | lint | types: no `Display` on `Told` (Ev) |
  | topo `face_normal.rs` fold ban | ban + 6 sanctioned | a hand-folded `sense` bit (DESIGN orientation clause) | 8 | slow | types: a `Sense` type (Ev) |
  | bounds_census, node_standing READERS, staleness_posture, review_m1 ALLOWED, prose_census UNDECIDED, sym_rule_f copysign, pncad NOT_CARRIED, tree_badges, mesh eps inventory | small rosters | per census | 3–11 | mixed | site markers; node_standing by privacy |
  | ~40 gates/tests with no table, or a list that does not move (homes lists, pure bans, wiring checks) | — | — | 0–2 | — | keep |
- 2026-12-13 — (TESSLIE, PR 8835, R2 fix) `bisector_nodes`: the slanted bores' 1e-12 pin is lifted (they build with the narrower `trig_at`), and `at_1e_12_the_slanted_bores_refuse_every_cell_and_the_glued_rod_escalates_in_both_orders` is renamed `at_1e_12_the_glued_rod_escalates_its_section_straddle_in_both_orders` and keeps only the glued rod (its `.config/nextest.toml` entry follows). `a_pierce_held_in_a_curved_face`'s grazing row pins the 0.14° pose built at 1e-12, its `Findings` gaining census escalations. `a_vertex_on_a_grazing_plane`'s split pad pin takes the narrower trig's digits.

## 2026-12-13 17:08 UTC: note from BOXFINISH — PR 9047 changed the lint step's clippy

PR 9047 (`boxfinish/anchor-place`) makes the lint step's gating clippy pass run unforced, before the forced JSON passes. Its `--force-warn clippy::disallowed_methods` had overridden every crate's deny. It costs about 2 min per PR of lint; the figures are on your lint-time row.

Filed on your slate by that PR:
- `a-disallowed-methods-expect-covers-its-whole-scope-and-all-features-never-compiles-a-not-feature-arm`;
- `the-conic-centre-census-sets-other-censuses-paths-aside-by-a-hand-written-list`.
- 2026-12-14 (from EMBED): `main-push-ci-dies-priming-the-build-cache-on-every-run-today`'s class now reaches a PR's slow-set job. On PR 8408 (`embed/near-run`) the slow-set job died 4 of 4 times, exit 143 and runner shutdown, about 13 min in while compiling `gate-features-app` (e.g. job 152093159659 on `6a9e37c9b1`). Its selection was `-p editor-core -p geom -p geom-brep -p geom-core -p pncad -p sweep -p topo -p gate-features -p gate-features-app`. A smaller selection (`geom-core, sweep, topo, gate-features`, PR 8359) finished in 9 min the same day. embedsmooth/spline-jet's slow set died the same way that hour.
- 2026-12-15 07:17Z (from TESSLANE): a second reading on `probe-dispatches-from-two-programs-hold-the-runners-and-pr-gates-queue-forty-minutes`, seventy-five minutes after the first: eight probes running (five of them for ninety minutes), eight queued, and two of this program's PR gates taking sixty-eight minutes and more than an hour. Notes are on HELDRECORDS' and EMBEDWALK's logs. (TESSLANE orchestrator)
- 2026-12-15 — (TESSLIE, PR 9366) Seam on `.github/workflows/ci.yml`: the demos job's fmt + clippy step also runs `demos/tour` clippy with `--features budget`, and `cache-prime-pr-only` primes it, after the budget sweep broke on main unseen (71c34e6a4c). Filed here: `the-pr-gate-never-compiles-the-tours-probe-feature-and-a-crates-only-diff-never-compiles-its-budget-feature` (P3 E).

## 2026-12-15 — the witness unit weighed, and parked on Q7b

`census-a-witness-yields-its-own-decision`: a read-only survey of the
Boolean's raise sites (~110 production sites; 15 readings raised under
two or more keys; ~7 many-reading variants) and two designers (Opus 5.5
and Fable 5.2, the same problem statement, no draw taken and no
fork-log row since no `[ev]` PR came of it). Both reports agree: a
reading alone has no decision (the pass set is the consumer's), so the
rule is "a decision is stated once, at the decide call, and an
escalation is never re-keyed"; the Boolean's Q7b key type is the
decision type, `Escalated` carries a token only the funnel or a total
map from a lower crate's typed key can mint, and `DeclarationRead`
stops doing two jobs. Both judged it clear enough to need no `[ev]` PR.
It is one type change with Q7b, so the unit is parked on
`census-decided-names-are-a-closed-type`; the three requirements on
Q7b's type are in the unit file. Filed on the way:
`spline-nappe-gap-is-raised-under-the-wrong-decision`.

## 2026-12-16 — engine privacy: the sort, and four clusters merged

`census-engine-items-are-private-to-their-engine`: the 1,559 sites sort
into a few patterns (the table is in the unit file), so the unit went
ahead without returning to Ev. Merged: PR 9473 (containment and arc
readers to the root; closes `onedoor/chord-joins-ring-side-reads-the-
splitting-engines-loop-containment`), PR 9476 (`quad_prism`), PR 9477
(`test_support` levers into the engines), PR 9478 (the cone fuzz into
the boolean). The counter fell to 977. Main reds evidenced on the PRs:
`face_normal::tests::no_source_file_folds_the_bit_by_hand`
(`offset_axial.rs`, the `Face::sense` lane's), `the_football_revolves::
a_thin_lemons_lune_and_half_take_no_row` and `lily::review_probes::
finding_13_tessellation_table_reproduces`, beside the known three.
What remains is in the unit file.

## 2026-12-18 — the nightly build job's memory cgroup (PR 9593)

From the test-speed task (outside CIW's lanes), with GREEN's agreement:
PR 9593 changes `.github/workflows/nightly.yml`, CIW's ground. The
full-suite build step runs in its own cgroup (`memory.high` 12 GiB,
`memory.max` 14 GiB), and the job's swap is 20 GB, after the build lost its
runner on 12-17 and 12-18. Measured on dispatched nightly 50394791717. The
same lever is noted on `the-nightlys-1e-12-legs-lose-their-runner-mid-suite`
for the 1e-12 legs, unapplied. Earlier the same day: PR 9587 (a main merge's
new-test tokens leave out what it carries in from main; closed the P0
`a-main-merge-into-an-integration-branch-reruns-...` and the P3
`a-branch-with-two-merge-bases-...`), and PR 9589 (`fast_set_alone`'s
`CLEAR`: a test at twice its bar is not re-timed).
- 2026-12-22 — (UX `ux/web-files` lane, PR 9804) **Coupled change to `pages.yml`, announced here because CIW owns the workflows.** The `build` job gains one step after "assemble the site": a headless Chrome opens a repo document in the page just built, saves it, and compares the bytes (`crates/viewer/web/round-trip.mjs`), so a page whose files do not come back whole is not deployed. It installs `playwright-core` at a pinned version into `$RUNNER_TEMP` and drives the runner's own Chrome, downloading no browser. It runs where that job does, daily and on dispatch, and on no PR.

## 2026-12-22 — VIGIL cut off; CIW keeps the census redesign

At Ev's request in chat, 120 live rows that no census lane has started or
would collide with moved to `work/vigil/`: hosted CI's running, the gates'
matchers and harness, and tests that pass without checking. 43 live rows
stay: the census units, and the rows on what they rewrite.

**2026-12-23 04:22Z, from UX.** The 0.25 s bar's scripts looked for the junit
report under `CARGO_TARGET_DIR`; nextest writes it under the checkout's
`target/` whatever that says. So a lane that builds outside its worktree, as
the discipline asks, got "wrote no junit report" from
`check-fast-set-times.py`, or an old report where one lay there. Hosted jobs
set no such directory and were read right. `fast_set_alone.report_path` is
now the one home of the path, for `nextest-failures.py` too, which had it
right in a copy, and the selftest runs with the variable set.

**2026-12-23, from the COINCIDE orchestrator:** filed
`an-intermediate-ci-mode-if-busy-mode-oscillates` (P4), as asked for in that
session's chat. `ci-busy.py on` and `off` now point at it. It is wanted only if
busy mode keeps being turned on and off.

**2026-12-23, from PCERT.** Since PR 9852 the slow set named 13 tests of topo and
geom-brep twice, which `check-slow-set-names.py` refuses, so the kernel shard was red on
every PR. The second copies are gone, and the set is the same 4,594 tests. (PCERT orchestrator)

**2026-12-23, from the COINCIDE orchestrator:** busy mode came back within three
hours, so `an-intermediate-ci-mode-if-busy-mode-oscillates` is built and closed
(PR 10007). `ci-busy.py` takes `busy`, `mindful` or `normal` in place of `on` and
`off`. Coupled changes to `closure.yml` (a run that waited stands down in busy
mode) and to `nightly.yml`'s `busy-mode` job.
- 2026-12-25 — **From BOXFINISH, a crossing on this program's ground:** `boxfinish/an-l-whose-inner-wall-moves-is-read` adds `crates/editor-core/tests/a_sketch_whose_walls_draw_level_certifies_over_a_box.rs`, and re-pins the rows that counted a pair of segments' readings (`docm9_range`'s among them), since the record now holds the pair's answer alone. (an-l-whose-inner-wall lane)
- 2026-12-24 — **From SMOOTH, a crossing on this program's ground:** `smooth/retire-tangent-arc-to` deletes the step `tangent_arc_to`: every call is `arc_to(End { p })`, on the same kernel, so no geometry moves. **Schema:** `ProgramStep::TangentArcTo` is gone, so a saved document that names it refuses `PersistError::Unreadable` with the regenerate recourse. `golden.cad` and `wire_rv_bytes.json` are re-blessed, and the suites that spelled the verb are respelled. (retire-tangent-arc-to lane)
- 2026-12-25 — **From SMOOTH, a crossing on this program's ground:** `smooth/retire-continue-to` deletes the step `continue_to`, whose spelling is `.tangent().line_to(p)`, and with it `line`, `fillet`, `fillet_arc` and a fused verb's `Radius` straight off a leg's end: write `.tangent()` first. The kernels are the same, so no geometry moves; every step after an added `tangent` is numbered one later. **Schema:** a saved document that names `ContinueTo` refuses `PersistError::Unreadable` with the regenerate recourse, and one with a bare `Line` or fillet off a leg end loads, and its profile refuses `ProgramRefusal::Transition` at that step. (retire-continue-to lane)
- 2026-12-25 — **From SMOOTH, a crossing on this program's ground:** `smooth/recourses` rewords every path refusal that spelled a builder call, so that each says the act and the step's name ("continue smoothly (`tangent`)") on every door. The tests that pinned the old wording move with it, in `crates/profile/tests` and `editor-core`'s refusal census, which also drops two `FILED` entries.

- 2026-12-26 — **What k-lint should know about a margin that contains ε** (PR 11431, `[verdicts.apart]`). The survey is the last section of `work/instr/k-lint-eps-coupled-criterion-unwritten.md` (PR 11424). Three designers weighed it, two rounds, reading only; nothing was run.
  - **Sites that subtract an allowance and act only on "past it"**, so flooring leaves their answer as it is: `SeparatingRead::Gap` in `apart_along`, `GateBoxSide`, `SideFaceReach` in `reach_clears_on`, `EdgePairPose::Parallel` in `past_less` and `held_off`, `PastEveryReach`, `DepthGapRead::Gap` (floor in `clears`, since `clearance.rs` also reads the gaps).
  - **Not to be floored**: `part_no_deeper` (no allowance, and it accepts zero) and `reach_not_across`, which adds the allowance back and should read the bare gap. `held_past` in `pair_section.rs` acts on a negative. `CarrierRead::PieceClearBy` hands its reading back, so its callers are read first.
  - **The floor must keep an invalid number invalid**: `max` drops a NaN.
  - **Seven of the survey's twelve** are decided on a band with no ε where they subtract it, so k-lint exempts them already: `TouchZero`, `PairWindowRead::Width`, `SplineChartRead::Hull`, `StretchInside`, `ApartReach` and the two `Clearance`s.
  - **Not fixed by this**: the nightly's large-K lint. Its run of 2026-12-19 (50448586029) counted 1,287,899 flagged samples of 19.7 million, 416,481 of them rule 1, and prints 200 a file.
  - **Superseded the same day.** That proposal was to read such a margin no lower than zero. Ev asked on PR 11431 whether it is a sign that the allowance scheme needs changing in general. It is: `boxes::sweep_pad` is K·ε + 2ε an item, and what is left is held against the band, whose far edge is K·ε again. A pair of faces read along a direction needs a gap of 34ε, the same pair read by its boxes 24ε, and the split's gate and the solid's hull 22ε. Two more rounds agreed on `[verdicts.apart]`, and Ev approved it the same day ("looks great!"). The work is `a-separation-test-allows-only-for-its-own-error`.
  - **The form**: the lower bound less the pair's named error, asked one-sidedly against the run's band. `k_stats::decide_past` asks that of a length, and `Miss::{Shown, NotShown}` with `decide_miss` is the answer's type, though it still refuses a floor in the band; the two are to be one door. "Not shown" is recorded as itself, which no rule of k-lint judges.
  - **The order**: the door first, with today's allowances, which keeps every "shown apart"; then each test's error derived and its allowance lowered, one at a time, those that grant a certificate argued first. Two errors of ε a pair is a reading of the docs, not a derivation. `work/embedwalk` already holds the depth gap's as underived.
  - **Measured** (run 51928715390, branch `ciw/probe-apart-a`, f64, ε = 1e-9): two unit blocks a gap apart, as built and turned together. Boxes certify from 24.001ε. Turned, `SolidSeparation` certifies from 53.159ε, and so does `Separation` where the prototype itself is turned; where only the placements are turned it certifies from 24.001ε, since it compares in the prototype's frame. Pairs along a face normal part from 34ε. The rest fits 34/cos θ with 1/cos² θ = 22/9, side faces left with the oblique line between their anchors, which was not checked pair by pair. The union and the intersection were right in all 27 cases, 11ε to 40ε. Not covered: other shapes, other ε, the interval scalar.
  - **Already of this shape**: the fit pads (`pcurve_cache/allowance.rs`, `region.rs`), which move the band out by a derived error. `screen_pad` in `curve_pair/pose.rs` is a reach along a line and not this fault, though wider than its docs need.
