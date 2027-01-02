# GREEN — the plan

Main green and the per-PR gate fast. Opened 2026-10-28 by a
priority-seam cut across the infra group (`work/green/log.md`).

## State

GREEN is a standing daily job (Ev, 2026-12-22): the GREEN orchestrator
reads each night's nightly and opens a sitting whenever a P0 or P1 row is
open, closing it (`status: ready`) when none is. The 12-27 to 1-1 sitting closed every P0 and P1
then open, across six nightlies (194, 189, 182, 156, 108 and 100 failing
tests; the count fell by half over the week): 17, 23, 56, 35, 5 and 2
unrowed nightly reds (PRs 11925, 11944, 11953, 11976, 11990, 12052, 12054,
12062, 12110, 12262, 12278, 12339, 12356, 12358, 12365, 12376, 12393,
12394, 12398, 12403, 12404, 12406, 12407, 12408, 12409, 12410), the
teapot's Python red (the volume is right; the test's frustum oracle was
loose since LATHE's PR 11816), and twenty P1 rows other programs filed on
this slate (PRs 12079, 12080, 12261, 12401, 12400). Two reds judged as
wrong answers went to their owners at P1: BOXFINISH's laundered contact
read at the least eps (PR 11976) and NEWVERBS's draft seed that serves a
body wound twice (PR 12407). Main's fast gate went red once (geom-brep's
level-tilt row, from SHELL's PR 12328) and SHELL mended it (PR 12347). CI
went from mindful to normal on the nightly's alarm (PR 12402). The 12-24 to 12-26 sitting
closed every P0 and P1 then open, across three nightlies
(133, 166 and 157 failing tests): the six and fourteen unrowed nightly reds
(PRs 11054, 11198, 11266, 11275), the 29 rows filed overnight on 12-24/25
(PRs 11093, 11187, 11220, 11173, 11277, 11304), the fourteen filed during
12-25, the P0 among them pinned on SPLICE's PR 10816 (PRs 11320, 10793,
11407, 11598), and the seven filed 12-26 (PRs 11615, 11632, 11633). Three
sphere rows from NEARPOINT's PR 10193 were mended by NEARPOINT (PR 11271),
and the impeller's one-ulp move at its PR 11180 was re-pinned. Main's build
and lint broke several times on 12-25/26 between merges that never met each
other's gate; the owners mended most of them, and GREEN the slow-set and
libm-count drifts (PRs 11238, 11615). The 12-23 sitting closed
every P1 then open: two stale rows (PR 10157), the endpoint census
(PR 10164: interim pin until CERTREAD's PR 9946 retires it, row at P2),
ten unrowed nightly reds (PR 10198), TESSLIE's section-end poses at 1e-12
(PR 10238: PR 10032's trig re-blessed, the volumes checked), the edge
witness at 1e-6 (PR 10240: pinned on SCALAR's PR 10097) and the topo
roster after geom's enums (done by PR 10163, closed at handback). The
12-22 sitting before it closed the topo roster's `OPPOSED_SINK_CORNER`
(PR 9795), the four rows before the 12-20 window (PR 9883), the six sweep
loft rows (PRs 9849, 9919), the corpus placements' bits (PR 9840), twelve
unrowed nightly reds (PR 9828) and VIGIL's composed-tour memory row
(PR 9977, held on EMBEDSMOOTH's P1).

PR 9514 (EMBEDSMOOTH's whole-edge contact reader) is the largest single
source of moves this week: re-blessed verdicts, and the time and memory
costs that now take the nightly's runners (EMBEDSMOOTH's P1s).

The sitting before it (2026-12-09) closed every P0 and P1 row then open
(PRs 8793, 8802, 8805, 8845). What a pin of a typed escalation owes:
its margin and band, not the decision's name alone
(`crates/sweep/tests/common/escalation.rs`, `in_band_on`); the rows
still pinned by name are `three-pierce-curvature-pins-read-the-decision-and-not-its-margin`.

**Open at the 12-23 handback:**
- **P2 and below only.** The board has them; the nightly-health rows
  (`the-nightly-is-red-on-nineteen-of-twenty-scheduled-runs`, the full
  suite's build budget) are the ones that hide new reds.
- **The endpoint census:** pinned at main's counts (PR 10164) and moves
  with each EMBEDGATE or BOXFINISH merge; CERTREAD's PR 9946 deletes it.
- **Ev's 20% rule:** a fuzzer that fails under about 20% of its runs is
  left enabled (the window-oracle fuzzer reads about 8%).

The CI analysis behind the cuts is in
`~/.local/share/cad-work/green-ci-slowness-report.md`. Its untaken items:
- GitHub Pro: taken (Ev, 2026-12-04), so the cap is 40 concurrent jobs, not
  20. `docs/prompts/implementer-discipline.md`'s probe sentence still says
  20; it is binding text, so the fix rides Ev's next sign-off.
- Building once per code run: CIW's, medium risk.

## The slate

The board has it (`python3 scripts/work.py status --program green`):
P2 rows and below. `test-shards-rebuild-dependencies-their-cache-holds`
pays little wall clock (the rebuilds overlap the first workspace libs),
and its priming fix adds runner-minutes on every main push, so weigh it
against queueing before taking it.

## How the track runs when picked up

Each morning, read that night's `triage/nightly-<date>` PR and green
what it left red, under `program.md`'s two rules: a red is greened,
not fixed, here; and GREEN acts on the triage, not beside it. Wait for
the triage table before touching any red. No triage PR was open on
11-14 or 11-15, and the sittings read the nightly themselves: download
each leg's `full-suite-junit-*` artifact and read every failing test,
since a job's log tail shows a fraction of them.

What the 11-14 and 11-15 sittings learned about running the lanes:
one unit per kind of red and per ε row, each lane its own cloud
session; a pin PR's green gate says little (above), so each lane reads
the gate's step log for which tests ran and runs the rest locally at
the nightly's opt-level 2; a lane's "unmeasured" or "not settled" in
an owner's row is usually decided by a short probe, and reviewers
decided every one they tried; each pin PR merges on the reds it
inherits from main, named in its body, since the lanes are red on each
other's reds until all land.

## From TCOST (merged 2026-11-20)

Opened on Ev's direction (in-chat, 2026-09-02): speed up the test suite
"without too much cost to its power to detect defects", with the six
levers in the charter below named as in scope and Opus subagents
implementing. §Review carries what binds today. Live state is
`docs/doc-ledger/tcost-merges-into-green.md`'s tail, never this file.

Branch prefix (the #396 convention): **`tcost/`** — unit branches
`tcost/<unit>-<slug>`, orchestrator branch `tcost/orchestrator`.
Away-channel tag `(S-TCOST orchestrator)`. Unit names occupy
`TCOST-<n>`, kernel units `TCOST-K<n>`, build-side units `TCOST-B<n>`.
The A/B ordinal band **S-TCOST = 1400–1499** is claimed and closed —
three ordinals drawn (1400–1402) and no more, since the protocol is off
for this program (§Review).

### Charter (Ev, in-chat, 2026-09-02 — in substance)

Make the suite cheaper while keeping its detection power. In scope, by
name:

1. the history of CI — which tests have EVER been red, and what each
   red was;
2. per-test timing, read from hosted runs;
3. **gating tests that are specific to the logic of a few files to
   changes to THOSE files**, rather than to any ancestor of them (the
   change filter keys the build on the crate closure; `gated_to!`
   markers key a suite on its files);
4. combining tests that share initialization into one test that
   asserts several things;
5. deleting tests already covered by other tests;
6. making tests use simpler objects.

Ruled with the charter (Ev, in-chat, same day): units land as **their
own PRs**, merged to main by this orchestrator; **build-side levers are
in scope too** (what makes the test-binary build slow, under whatever
§Review binds); the per-file gate mechanism (lever 3) is **self-merged**
with a full writeup as an elaboration of the ratified gating rule,
reviewed retroactively.

### Ratified ground (cited, not re-litigated)

- `docs/prompts/implementer-discipline.md` §8 — the three shapes of a
  test and which wants a varying seed; the EFFORT dial; a fuzzer runs
  at EFFORT = 1 and its `gated_to!` marker names the paths whose change
  raises it; merge tests sharing an expensive fixture and LABEL every
  assertion; an assertion-free test never gates.
- `memories/review-and-dependency-policy.md` — **retirement is always
  permitted**: delete (naming the row that now owns the claim),
  `#[ignore]` a reporting row, or gate a sweep on the change filter.
  Reviewer tests are ordinary tests (Ev, 2026-09-04, 2026-09-27): a
  row keeps its own code only where that row's claim needs its own
  derivation, which is a per-row test-design question and not a
  question of who wrote the row.
- A run may skip a detector whose subject PERSISTS in the tree; it may
  not skip a detector of ABSENCE. A gated test's break persists, so
  gating is the persistence case, argued per row.
- `memories/perf-measurement-lane.md` / `memories/local-battery-scope.md`
  — committed numbers come from hosted CI only; local timings are
  iteration tools and are never quoted as the result.
- `memories/output-stability-as-justification.md` — a test that is
  kept only because its output has not changed has not been justified.
- The aggregation invariant (`scripts/gates/test-aggregation.sh`, one
  test target per crate) and `autotests = false` — a retired suite
  file leaves `tests/all.rs` in the same commit.

### Where the cost is

`work/ciw/latency-cut.md` carries the measurement the current CI is cut
on: the build is the floor, and test time is a Pareto tail — the tests
at ≥ 1 s hold most of it and form the slow set (`.config/nextest.toml`'s
`ci` profile), which the per-PR gate skips except for the crates a diff
seeds, and which the nightly runs at every eps row. So the two halves of
the bill are (a) the compile of the test targets, held by test-code
volume and its generic instantiations, and (b) the slow set's
execution, which moves nightly cost and a seeded PR's latency.

### Method

A unit is cut from a census, largest share first:

- **Red history** — which tests ever went red on hosted CI, how often,
  at which eps row, classified (defect caught / stale pin / eps-band
  sensitivity / infra / inherited red). An expensive test that has never
  been red is a deletion candidate only together with the question of
  what it would catch.
- **Timing** — per-test time from hosted runs' nextest output,
  aggregated by test and by suite file.
- **Build profile** — `cargo build --timings` under CI's profile env:
  lib-vs-test split, per-crate test-target compile time against test
  source lines and binary size.

Every unit's PR states its before/after from hosted runs and names, for
every retired or merged row, the row that now owns each claim.

### Levers and their units (live list in the log)

- **TCOST-1 — the per-file gate** (charter lever 3; spec at
  `work/tcost/TCOST-1.md`). An in-file `gated_to!` marker names the
  source paths a suite covers; `scripts/ci-filter.py` reads the markers
  and the diff and emits a nextest filterset (`TEST_FILTER`) that the
  per-PR `test` job applies; it fails OPEN (no filterset) on tier `all`,
  on any unresolvable marker, and on any parse error. The nightly's
  `full-suite` runs every gated suite, so a break a marker did not name
  surfaces within a day. `fuzz-depth-not-existence-run-everything-at-effort-1`
  turns the filter from existence into depth.
- **TCOST-2…** — content units per suite family (levers 4–6): merge
  rows that rebuild one fixture, delete rows another row owns, replace
  heavy objects with the smallest object that carries the claim, and
  gate what is file-specific.
- **TCOST-K<n>** — kernel-logic units: where a test is slow because the
  CODE it exercises is slow in a way the real program pays too, the fix
  is a kernel change. §Review decides the review track, on the unit's
  risk of being wrong.
- **TCOST-B<n> — build-side**: test-code volume, generic instantiations
  in test code, dev-dependency graph. Any change to CI's build knobs
  (profile, cache) is out of this program unless a unit's measurement
  makes the case, and then it is its own PR with its own hosted
  measurement.

### Review (Ev, in-chat, 2026-09-12)

**The A/B protocol is off for this program.** Ev, in-chat 2026-09-12:
*"don't use the AB protocol and just do style reviews unless it's a unit
with high risk of being wrong which deserves a full review"*. So there
is **one default and one exception**:

- **Default: a style review** (`docs/prompts/reviewer-style-lane.md` by
  path), plus the unit's own claims to falsify.
- **Exception: a full review**, where the unit carries a **high risk of
  being WRONG** — whether a defect could land and go unseen. What raises
  it here: a claim of bit-identical output that only a digest can check,
  a refusal class that must not move, a change to what CI RUNS (a gate
  or a partition can drop tests and read as a faster run), and a
  measurement whose conclusion inverts on the figure being right. A
  test-only diff can qualify on any of those, and a kernel diff can fail
  to.

The orchestrator names which track a unit gets **in its dispatch**, with
the reason, so a reviewer knows what standard is being applied to them.

Implementer dispatches point at `docs/prompts/implementer-discipline.md`
by path; reviewer dispatches point at
`docs/prompts/reviewer-style-lane.md` by path.

### Process

The orchestrator may run in a remote container: no persistent
`~/.local/share/cad-work`, no script monitors, GitHub through MCP; lanes
are worktrees under `~/tcost-work/`, each with its own
`CARGO_TARGET_DIR` outside the worktree, at most one heavy cargo build
at a time on the box. Decisions taken unilaterally are logged in
`docs/doc-ledger/tcost-merges-into-green.md`.

### Keep-outs

- No test is deleted for being slow alone: every deletion names the
  row that owns the claim, and a fuzz or property row keeps its
  detection power by being GATED or by its EFFORT dial, never by a
  cut count that leaves it running on every run at a weaker depth.
- No fixed seed is introduced; no `#[ignore]` on a row that gates
  (only on rows that report).
- A row keeps its own fixture code only where its claim needs its own
  derivation; who wrote the row does not enter into it
  (`memories/review-and-dependency-policy.md`).
- Nothing here gates on a millisecond: cost is reported, not
  thresholded.
