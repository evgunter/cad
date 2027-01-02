# PERF log

Newest entries at the bottom; the tail is the program's live status.
Plan: `work/perf/plan.md`. A/B band 3400–3499
(`docs/MODEL-AB-LOG.md` owns every live experiment number).

## Opening for work (2026-09-10)

PERF has been a register since 2026-07-21 (no orchestrator, no units).
Ev opened it for work in-chat on 2026-09-10 with these rulings, which
this entry is the record of:

- **Territory.** Few other orchestrators are running, so PERF lands
  fixes in whichever program's territory holds the cost and records the
  seam here; the owner's dispatched/review rows are checked first, and
  very new code is deprioritized (it will change anyway, and a perf
  change on it is work done twice).
- **Developer-side pain is in scope** (debug profile, CI, test wall
  time), not only the GUI and kernel-API seats.
- **"Stop doing this" beats "do this faster"** whenever both are
  viable — but a change of that kind that removes work a ratified
  clause asks for (D1's per-op tier-1 postcondition is the standing
  example) is an `[ev]` PR before it lands, not after.
- **Review posture: full v6 dual** on every kernel unit unless the
  orchestrator judges a unit unusually low-risk and says so in its row;
  measurement-only and instrument-only units record no row.
- **Merging.** The orchestrator merges its own units after the dual
  concludes (Ev, in-chat).
- **Ev's own pain point:** the GUI lags after edits, location unknown.
  That is the first thing the exploration wave measures.
- **Off-box measurement is allowed**: temporary GitHub Actions
  workflows may be used to take quiet timings while this 4-core box is
  running several lanes.

Opening commit: `prefix: perf/`, `tag`, band 3400–3499 claimed in
`docs/MODEL-AB-LOG.md`, this log. Exploration wave dispatched next
(Opus lanes, per Ev's budget steer): a GUI-seat lane on the edit→repaint
path, a kernel-seat lane over the demos and the Python binding, a
developer-seat lane over the debug/CI profile, and a static lane
re-verifying `plan.md` §1.3 against today's tree and the tracker's
already-filed perf findings. Each finding becomes one item file here.

## PERF-8: a composing door on the K-funnel (2026-09-12)

**Announcing a `geom-core` edit in PROPS' territory** (`work/README.md`:
the owner is told where the change lands, and this is that telling).
`crates/geom-core/src/k_stats.rs` gains two doors and the type between
them — `detached`, `splice`, `Detached` — and nothing else in that file
changes behaviour. `Bracket`'s semantics, nesting included, are
untouched; `detached` is built out of `Bracket` rather than beside it.

Why it had to be there: the funnel's recording is thread-local
(`FRAMES`, and `SINK` under `probe`), so a face decided on a rayon
worker records into that worker's frame and sink. `detached` runs a
closure on the current thread under a frame and sink of its own and
hands back what it recorded; `splice` appends such a recording to the
current thread's open frame and sink. A walk that maps faces onto
workers and splices in arena order therefore produces the serial walk's
verdict log, escalation log and sample population, element for element,
at any thread count.

`crates/topo/src/props.rs` is the first consumer (`mass_properties` and
`sign_certified`); `topo` gains the workspace `rayon`. The same door is
what the other four rayon maps in the tree need —
`work/perf/rayon-maps-outside-props-lose-the-funnels-recordings.md` and
`work/wire/parallel-node-map-loses-the-funnel-and-the-symbolic-session.md`.
## PERF-9 lands on GUI/VIEW ground (2026-09-12)

Unit `PERF-9` (branch `perf/9-per-face-bvh`) changes `editor-core`'s
index seam (`resolve/pick.rs`: the pick index is a tree per patch
under a tree over the patches, the per-patch trees memoised beside
the patch memo in `PickMemo`) and the viewer's seam report
(`evalseam.rs`: `MemoReport` gains the tree level), and adds two
read-only accessors to `crates/bvh` (`Bvh::boxes`, `Bvh::heap_bytes`;
no query or build changes). The pin is `viewer`'s `index_memo`
differential against a single-level reference, tie-break row
included. A finding on `docm`'s ground went to its slate:
`work/docm/pick-grazing-ray-answer-depends-on-candidate-order.md`.

## PERF-12 lands on TOPO ground (2026-09-13)

Unit `PERF-12` (branch `perf/12-census-bvh`) changes `topo`'s at-rest
census (`crates/topo/src/census.rs`, `curved`'s territory): the five
vertex-granular coincidence sweeps examine the candidates of a BVH
pre-filter (`census::Trees`, `census::Candidates`; one tree per entity
class over the boolean's own `face_box`/`edge_box` and padded vertex
points) instead of every pair, and both arms of the cross-solid
backstop take the same pre-filter over their reach and extent boxes;
an idealized/realized differential door (`census_traces`) rides on the
boolean sweep's terms. A pair the filter clears is decided apart by the
box answer (pad ≥ escalate + 2·zero), so the exact sweep's
escalations and refusals about the carriers of such a pair are not
raised — the boolean sweep's own named divergence, recorded at
`validate_pseudomanifold`, `CensusEscalated` and the README row. The three
`validate` doors that reach the census gain `Bounds`, ratified into the
bounds allowlist under the 2026-07-29 driver amendment beside
`separation`. Pins: verdict goldens per ε row over the corpus, the heat
sink at 10/40/160 fins and the STEP fixtures (cut on main first), and
the differential suites in `editor-core` and `topo`.

## PERF-11 lands on PROPS/TOPO ground (2026-09-13)

**Announcing a `crates/topo/src/props.rs` edit in PROPS' territory**
(`work/README.md`: the owner is told where the change lands). Unit
`PERF-11` (branch `perf/11-props-walks`) executed the continuation half
of `face-walks-outside-mass-properties-are-still-serial` and MEASURED
the census half into a ruling:

- `SignCertificate::refine_to_target` resumes its open faces as an
  indexed map into one slot per face, each under a detached K-funnel
  frame, and walks those slots sequentially in arena order — so the
  refusal it names is still the FIRST refusal in arena order, resumed
  or already outstanding. The map is bounded to the slots before that
  refusal and is skipped entirely when no face is open (58 of the
  tour's 61 gated stops); a symbolic session keeps the serial walk.
- `classify_shells_of`'s per-shell face loop **stays SERIAL**. It was
  mapped, measured, and reverted: the map costs about 3× at four
  threads on the corpus heat sink at 41 and 161 shells, 4.6× on a
  two-shell voided brick, 2× on a hollow box, and gains on no body in
  the corpus, because no corpus shell is many-faced on the quadrature
  lane. What it kept is the dedup — the hand-rolled per-shell sums are
  `fold_runs` now — and the serial walk has one home
  (`decide_faces_serially`), shared with `decide_faces`' session arm.
  The grain that could repay the price there is the loop over SHELLS,
  which measures at about break-even on the same document; that is the
  census's own question and PERF-12's ground.

Pins: thread-count goldens for the census
(`crates/sweep/tests/shell_census_is_thread_count_invariant.rs`, cut on
the merge base — on a serial walk they pin that its readings and its
recorded channels do not read the pool at all), the continuation's
refusal-parity, piece-evaluation and session-receipt rows at an
explicit one and four threads
(`continuation_is_thread_count_invariant.rs`), and the refusal ORDER
itself on a hand-built certificate in `props.rs`
(`continuation_refusal_order_tests`), where no fixture body can put an
outstanding refusal ahead of an outright one.

Measured: the round spout's continuation through the tour 16.2 s →
4.1 s at four threads (14.2 → 14.7 s at one — the width is the whole
of the saving), the whole tour 24.9 s → 12.5 s at four threads;
`quintic_prism`'s continuation 8.3 s → 2.1 s. Evidence added to two
open items rather than new rows:
`quadrature-setup-is-re-derived-per-round-window` (the open-face census
over the tour's 61 gated stops, and the setup term's 8–99% share) and
`parallel-map-costs-a-fixed-price-on-a-cheap-body` (the census's
measured regression, the ruling it forced, and the shell grain).
- 2026-10-18 — Seam note from FUSE, which closes (`docs/doc-ledger/fuse-leaves-the-tracker.md`): `a-two-void-shell-runs-six-percent-slower-at-four-threads-after-pr-4108` moved here by `git mv`, ids kept and bodies unchanged but for re-pointed `work/fuse/` citations. (FUSE close lane)

- 2026-10-24 — **Seam (QUAD):** PR 5628 (measure door unit B) moves `benches/Cargo.lock` only to add topo's new `quantity` dependency. A cost to watch: check 7's sign walk now refines every refinable face while the sign is open, past the number's `1024·ε` included. On thin strips the gate plus its continuation runs 1.4–2.2× one measurement's release time (the PR 5628 review's table). (QUAD unit B lane)

- 2026-10-26 — **Seam (QUAD):** measure door unit C (`quad/measure-c-no-default`) touches this program's ground. Every public number door now takes a required predicate and answers `topo::MassMeasurement { enclosure, stop }`: `topo::mass_properties(body, tol, settle)`, `SignCertificate::measure(settle)`, `HeldCertificate::measure(body, settle)` (step-import's `StepImport::Solid { certificate, .. }` replaces `enclosure`), and Python's `Body.mass_properties(settle)`, `validate_geometric_measured(settle)` and `ImportReport.measure(settle)` (`pncad.Settle`, `pncad.MassMeasurement`). `PropsError::QuadratureBudget`, `TargetUnreached`, `VolumeReading`, `refine_to_target`, `PropsCheck::Converged` and `QUAD_TARGET_LEN_FACTOR` are gone; an unmet resolution is a bracket with `stop` `Floor`/`Wall`, not a refusal. `ShellClassification`'s four number fields are one `enclosure: MassProperties`. Tests reading a number pass `topo::test_support::pinned_resolution(tol)` (1024·ε, where their pins were taken). (QUAD unit C lane)

- 2026-12-22 — **Daily speed-up opens** (Ev, in chat, 2026-12-22: a session a day finds and speeds up one thing in the kernel or in CI, one to three fixes a day, more only for a new regression or something egregious). Its measurements, method and day log live on the orphan branch `analysis/speed/daily`; its work is filed and landed here, or in CIW for CI. PERF is held `active` while a day's units are in flight and handed back `ready` after.
- 2026-12-22 — **First reading.** `validate`, `extrude` and `two_bricks` in the nightly rose by 1.8, 1.6 and 1.4 between Dec 18 and Dec 22 on one CPU model. Instruction counts place the whole rise at PR 9514's whole-edge contact reader (EMBEDSMOOTH), in how its polynomial products allocate, not in what it decides. Three rows filed:
  - `a-bernstein-product-allocates-ten-vectors-and-recomputes-its-binomials` (P1): the regression. Branch `perf/row-product`. Letter **M**. Tier **single review, FULL**: every spline certificate reads this product, so the claim that no bit moves at any scalar is worth trying to break.
  - `limb-twos-memo-key-is-rendered-as-text-on-every-call` (P2). Branch `perf/limb2-key`. Letter **M**. Tier **single review, FULL**: a key that conflates two inputs returns a wrong certificate.
  - `a-cylinder-rims-lever-is-computed-three-times` (P2). Branch `perf/rim-lever`. Tier **orchestrator's read**: one local binding per rim, no value or decision moved.
- 2026-12-22 — **Territory.** `perf/row-product` is in NURBS's `crates/geom-core/src/spline/` (ready) and in `Bern::zip`/`elevated` of `crates/geom-brep/src/contact.rs`, where EMBEDSMOOTH has PRs 9695 and 9707 open; neither touches those two functions. `perf/limb2-key` is in PCERT's `pcurve_cache.rs` (ready); PR 9806 (CERTREAD) edits the key's `end` helper, a three-line overlap whichever lands second takes. `perf/rim-lever` is in NEARPOINT's `props/curved.rs` (active); its PR 9570 rewrites the cylinder arm's shape term, not `cylinder_boundary`.
- 2026-12-23 — **Correction to the Territory line above.** The key's `end` helper that it says PR 9806 edits is gone on `perf/limb2-key`: every scalar limb 2's memos key is written by `crate::memo::Words::scalars`, so a change to what `certified_bracket` returns meets this unit there, once.
- 2026-12-22 — **Day one closes.** Landed: PR 9822 (Bernstein products), PR 9823 (rim levers), PR 9824 (limb 2's key, whose review found it left out a frame's stored third axis) and, on VIGIL's ground, PR 9834 (probes take fifteen shared slots). Together, in instructions per iteration: `validate` 16.98M to 10.76M, `extrude` 11.00M to 8.07M, the union of two bricks 27.68M to 23.72M, `revolve` 25.72M to 15.80M. Against Dec 20, before PR 9514: +5%, +7%, -2%, +30%.
  - Filed: `an-edges-contact-is-read-twice-at-each-check` (EMBEDSMOOTH; a fifth of `revolve`, the first thing to look at next), `a-cone-rims-lever-is-computed-twice` (NEARPOINT), `geom-brep-spells-a-third-bernstein-product-and-a-factorial-binomial` (NURBS), `four-memo-keys-are-spelled-by-four-writers` (here), `a-probe-that-hits-its-timeout-reports-nothing` (VIGIL).
  - PERF goes back to `ready`. The day's file is `days/2026-12-22.md` on `analysis/speed/daily`.

- 2026-12-22 — **P0, suggested by the CIW orchestrator and asked for here by Ev (in chat, 2026-12-22): limit how many `closure.yml` runs hold a runner at once.** The probe cap (PR 9834) takes one of the two loads off the runners that PR gates wait behind; this is the other. **VIGIL already has it dispatched**, on `closure-runs-hold-a-third-of-the-runners-while-the-gates-queue` (branch `vigil/closure-slots`), so nothing starts here; this entry is so the two halves are read together.
  - **Wait, beside VIGIL's counts** (Actions API, 2026-12-23 about 02:00Z): the 16 most recent successful PR `CI` runs took a median of about 115 minutes from creation to finish. The 16 most recent successful `closure` jobs ran for 10 minutes on average after waiting 34 for a runner.
  - **Suggested: a cap,** by a job-level concurrency group with a few slots and `queue: max`, as PR 9834 does for `probe.yml`. The per-PR workflow group stays, so a new push still cancels the old run, and no check is lost: failures reach the PR later than now.
  - **The alternative: run it only after the merge,** once per merged PR in place of once per push. It saves more, and it finds those failures only once they are on main.
  - **Worth checking with either:** eight of those 16 jobs ran for two minutes or less, which fits a run whose `CLOSURE_SCOPE` was empty. If so, deciding the scope before taking a slot would free them. (CIW orchestrator)

- 2026-12-23 — **CI is in busy mode, and some queued runs were cancelled** (CIW orchestrator, at Ev's request in chat; the same note is on every program with work in the queue). About 02:54Z to 03:05Z I cancelled queued runs that no merge waits for: `closure` runs on every PR, and `merge ref` runs on branches with no open PR. No PR's `CI` run and no recent probe was cancelled by me, and a run already going was meant to be left alone. Nothing needs re-running: busy mode turns `closure` off, and the nightly finds what it would have found.
  - **Please read the new rules now:** "Busy mode" in `memories/orchestration-model.md`, section 2 of `docs/prompts/implementer-discipline.md`, and `memories/local-battery-scope.md`. Pass them to lanes already running, whose briefs are older.
  - **In short:** keep a PR in draft until its review is in and its fixes are pushed; bundle finished changes into one PR; verify each change once, locally or on CI, whichever is faster.
  - **What you can still free:** cancel your own queued `CI` runs on PRs that will be pushed to again, and queued probes you can do without. Merge main into a branch before dispatching a probe from it, because the probe cap (PR 9834) is read from the branch's own `probe.yml`.

- 2026-12-23 — (survey session, on request in chat) Filed `a-chain-of-cuts-re-checks-the-whole-body-at-every-cut` (P0, X, `design`): 100 holes cut one by one take 47 s.

- 2026-12-24 — **A sitting opens** (PERF orchestrator). The slate is the P0 and the two P1s. What the first read found, and what it decided:
  - **Day two's two branches land first**, as one PR from `perf/cut-cost`. They were reviewed and corrected on 2026-12-23 and had waited for no question of Ev's: agents merge their own PRs. Work on the chain stacks on it.
  - **The carry is no fork for Ev.** `docs/DESIGN.md` `[one-way.places]` ("A body is finished once") already says that what a finish has shown is carried wherever its support is unchanged. Tier 3's per-entity checks and check 12's face-pair compare are more of that. What has to be worked out is what each check's support is. The comparison exists only on EMBEDGATE's unmerged `embedgate/gate` (`crates/topo/src/carry.rs`), so the unit puts that comparison on main with tier 3 as its first reader, and the gate branch then takes it from there.
  - **The grouping may be a fork** (names, and which operation refuses). It waits for what the carry leaves.
  - **`a-parts-verdicts-are-worked-out-again-for-every-copy-in-an-assembly`** has two halves. The connectedness half is `connectedness-counts-outer-shells-where-it-could-count-solids`, taken from COINCIDE today. The census half goes with the carry.
  - Dispatched: `perf/one-table-of-facts` (the memory row; letter **M**; tier **single review, FULL**: a fact filed at the wrong key is a wrong verdict), `perf/count-solids` (the connectedness row; letter **M**; tier **single review, FULL**: it retires a refusal, so whether anything still needs it is worth trying to break), and a read-only lane that specifies the carry.
- 2026-12-24 — **The carry's spec is in** (`analysis/perf/carry-spec`, `spec.md`; written from reading, nothing run), and it moves the plan:
  - The unit of a carry is one check at one edge and not an unchanged face: both caps of a plate change at every cut.
  - The carry, with the two scans removed, is worth at most about 1.9 times on the 99-hole cut. It does not meet the P0 row's "100 cuts in proportion to 10", since every operation still does work on the whole body.
  - So **the scaling question is weighed as a design fork now**, and not after the carry (draw and mapping on `analysis/design-fork/perf-chain`).
  - The spec's U1 and U2 (kinds before balls, a plan before a clone; the farthest-station read) are `perf/cut-quadratics`. Letter **M**; tier **single review, FULL**: a skipped station or an unread ball could change a verdict.
  - Its U6 is `perf/census-once-per-part`. Letter **M**; tier **single review, FULL**: it skips a search that nothing else makes today.
  - Its U3 to U5, the carry itself, wait for tier 3's cost by check, which `perf/cut-quadratics` is to post, and for RESTFRONT's PR 10099, which rewrites check 4's readings.
- 2026-12-23 — **Daily speed-up, day two: two units on a cut's cost.** Both start from a profile of `a-chain-of-cuts-re-checks-the-whole-body-at-every-cut`; that row stays open, with the profile on it.
  - `perf/face-extent-once`: the merge scan, check 12 and three census loops read each face's extent ball once a sweep, where they read both faces' whole boundaries at every pair. Letter **M**. Tier **single review, FULL**: a stale or misplaced ball would change which faces merge.
  - `perf/square-inlined`: an `f64` square is inlined, and `n == 2` is `self * self`. Closes `a-square-at-f64-is-an-uninlined-call-to-the-general-power-loop`. Letter **S**. Tier **single review, STYLE**: one function, and its two tests compare the bits.
  - **Territory.** `carrier_eq.rs`, `carrier_pair*` and `verdict.rs` are held by a dozen programs at rest, `merge_faces.rs` by TOPO, `real.rs` by SCALAR and READREACH. PRs 7948 (`carrier_pair`, `verdict`, `merge_faces`), 10021 and 10113 (`merge_faces`) are open drafts there; whichever lands second takes the overlap.
  - **Together,** instructions on `main` at `c060071bba`: one more hole in a plate with 99 costs 8.98G to 2.29G; the union of two bricks 24.3M to 18.7M, `extrude` 8.28M to 6.77M, `validate` 9.02M to 8.20M, `revolve` 14.29M to 13.22M. A chain of 100 holes, four threads: 33 s to 14 s.
  - **Left, on the row:** the whole-body copy for each curved merge group, and `BoundaryStations::run_from` reading every station of both faces for each edge. Both are quadratic, and next.
  - The day's file is `days/2026-12-23.md` on `analysis/speed/daily`.
- 2026-12-24 — **PR 10490 is merged** (`0a23bc65da`): day two's two units. 100 holes cut one by one take 14 s, from 33. It went in past three red checks that are not its own, each named on the PR.
- 2026-12-24 — **The scaling question is with Ev, PR 10510**: an operation does work only for what it changed, and one that continues a body passes on the names of what it keeps. The fork's reports are on `analysis/design-fork/perf-chain`. Decided here, and not asked:
  - **Grouping is not built.** It exists only because a door costs the whole body, and it would be a second way to compute what the chain defines.
  - **Narrowing the tier-1 check at a door's end is not proposed.** Both designers recommended it, and it is quadratic along a chain as the rest is. But it walks keys only, Ev chose it once per door (PR 2305), and nothing has measured it on a long chain. `perf/cut-quadratics` measures it, and the storage copy.
  - **The containers are means**: the index, and how storage is shared.
- 2026-12-24 — **For whoever takes `a-unions-fold-of-a-family-grows-faster-than-its-members` (DOCTAIL):** a designer read the same two candidates and adds that the fold finishes its whole accumulation at every step, which `[operations.local]` in PR 10510 would end.

- 2026-12-24 — **Ev, PR 10510, on question 1: "yes, absolutely!"** `[operations.local]` lands: an operation does work only for what it changed. Question 2, names, is still open, with a doubt of Ev's about eroding "the repointing [is] an explicit step". It is weighed again, and tried by experiment, before it is answered.

- 2026-12-24 — **PR 10517 is merged** (`3c43114fe1`): the connectedness check counts solids and decides nothing. It was 8 to 9 s for each body on a lofted spring. The time after was not measured. It went in past one red, `demo-tour`'s `certified_cells_run_green_at_default_eps` (215 certified leaves, 211 pinned), which main gives as well; `perf/tour-certifies-215` finds the cause, and whether each of the four is sound.
- 2026-12-24 — **Question 2 of PR 10510 is put to Ev again**, after an experiment (`perf/probe-insertion`): an early insertion loses every later selection, the edit does not say so, nothing is offered, and an assembly's mates on the part go too. Paint is out of the proposal. Two findings are filed on DOCTAIL (PR 10555).
- 2026-12-24 — **Where one cut's work goes at 99 holes**, after PR 10548 (1,932M instructions; the row's Profile has the table): describing old edges again 369M, eight questions of a point's side of the solid 326M, tier 3 623M of which checks 2 and 4 are 386M, the volume's sign 248M. Body copies are 0.3% and the tier-1 sweep 0.8%, so neither is worth a unit. Decided on it:
  - **`perf/a-points-side-reads-what-is-near`**: a finished body holds an index of its faces, the first piece of `[operations.local]`. Its risk is the decision log: a box's candidates are a superset of a point's, and a leaf that certifies today must still.
  - **`perf/describe-reads-each-face-once`**: one reader for the whole pass, with no change to a reading. Passing over an unchanged edge waits for the per-edge carry, since where a trim removes a face's farthest vertex, an edge corrected silently today could be refused at the gate.
  - **The carry of checks 2 and 4** waits for PR 10099, which rewrites check 4's lever.
- 2026-12-24 — **The tour's 215 certified leaves are right**, and the pin moved (PR 10615). The cause is SCALAR's PR 10173, which follows `[verdicts.bound]`: 34 boxes whose thinnest web is the floor itself now certify, each with its web at or above the floor in exact rationals, and none went from certified to refused. The gate does not run the demos, so the merge did not see it.
- 2026-12-24 — **One Subtract with a list of tools is no faster than a chain of cuts** (release, PR 10548's head, one run each): 1.1 to 1.3 s against 1.0 to 1.1 s at 25 holes, 3.7 to 4.1 s against 3.2 to 3.6 s at 50, 13.5 s against 13.0 s at 100. So a list is worth it for its names, which survive an insertion, and not for its speed: the cost per hole is the one to bring down.
- 2026-12-24 — **Reviews in**: PR 10526 (an assembly's memory; no MAJOR, facts and logs byte-identical to main over six scalar and body sets, 5.5 GB to 118 MB at 3,000 bricks) and PR 10548 (a cut's quadratic scans; no MAJOR). Both are in their fix passes. In 10548 the far-point walk could read 0 where stations stand off, and its hand-written room for rounding is against geom-core's "No site holds a rounding bound": the walk now starts from the reading reached and holds no room. PR 10591 (a part's own census once) and PR 10621 (describing edges walks a boundary once, stacked on 10548) are in review.
- 2026-12-24 — **PRs 10526 and 10548 are merged** (`0700ed7363`, `5bda9cfde3`). An assembly keeps one table of its parts' facts, and one more hole costs 7%, 22% and 32% less at 24, 99 and 199 holes.
- 2026-12-24 — **`a-points-side-reads-what-is-near` (PR 10657): letter H, tier DUAL**, decided before any draw. Which faces a point's side may leave out is decided by a prune, and an error there is a wrong inside or outside with nothing said; and the index it adds to every finished body is what the rest of `[operations.local]` is built on. A concurrent pair, on one frozen head.
- 2026-12-24: **BOXFINISH's PR 10267 narrows what PR 10591 calls clean.** A part's own pairs are passed by only where each is decided clear, where before a pair that stood and found nothing (a touch already on the part's records) left the part clean too. Its name is what the certificate compares, so such a part's pairs are read at every copy again.
- 2026-12-24 — **PRs 10621 and 10591 are merged** (`36d013e02df`, `9588018f26a`), with 10591's closings in PR 10764. Describing edges walks each boundary once: a cut is 1.7% cheaper at 24 holes and 6.0% at 99. A part's own pairs are asked for once and not once for each copy. **What went wrong:** I merged 10591 before its lint job had ended. It added a `disallowed_methods` scope to `census.rs` with no change of the pinned count, so main's lint was red until PR 10750. Read what a red gate names before calling it main's.
- 2026-12-24 — **The naming direction is weighed before the first unit is built** (Ev, PR 10510: "possibly they should run first, with an explicit direction to think out of the box"). The fork is on `analysis/design-fork/what-a-selection-means`. Also decided by Ev, in chat: "a shortened edge can keep its selection yes".
- 2026-12-24 — **`perf/mesh-serial-passes`: meshing does less on the calling thread** (the daily speed-up session; its numbers are on `analysis/speed/daily`). The nightly's washer and torus rows had slowed since mid November, at the same triangle counts and on several threads only: what `tessellate` does on the calling thread had gone from 5.4M to 27.5M instructions a call on the washer. A grid point enters emit's sort once, the join's census and check count sides in sorted runs, and the chord's lens reads a face through runs of its points. Against main at `15dcfae8ff8`, median of 11: washer −22% on one thread and −31% on four, torus −20%, a plate with 49 holes −22% to −24%. Every mesh byte and logged decision is the same over 1,206 lines of digests, at one and four threads.
  - **Tier: single, full review**, since a dropped point or side would change a mesh or a verdict. No MAJOR. Its two missing rows (an edge walked twice, a point that does not certify inside a run) are in.
  - **On TESSLANE's ground**, which nobody sits on. Its row on the chart lane's cost says what is left.
  - **Tried and dropped:** the lens's round over faces as a parallel map (`parallel-map-costs-a-fixed-price-on-a-cheap-body`).
  - **Found red on main:** three slow mesh rows, filed on GREEN.
- 2026-12-25 — **PR 10510 is merged** (`0a1c7ccad53`), Ev: "this sounds good!". A name says what made a face or an edge, which copy it is on and which piece of an assembly it is in, at every operation. Four builds follow, in this order: what continues one body (PR 10961, a draft, with an interim mark on a placed part); the instance's own mark (`an-instance-marks-the-names-of-its-own-copy`), then placements and mirrors; ids for the members of a `⊔`; and last what gathers bodies (`work/refs/a-union-renames-what-its-members-hold-when-one-is-re-pointed.md`).
- 2026-12-25 — **PR 10657 is merged** (`b4c94bf9d59`): a point's side is read off the faces near it, from boxes that a finished body holds. A cut is 15% cheaper at 24, 99 and 199 holes. The pair of reviews (OO) found no wrong side. It took eight hours from the reviews to the merge, most of it on main moving: five merges of main, each with a conflict in `.config/nextest.toml` or the ledger. **Next time:** the last merge of main is the orchestrator's, with a build and the suites of the crates that main touched.
- 2026-12-25 — **`an-operations-other-searches-box-every-face-again` is next: letter M, tier SINGLE, full review**. The index and its padding are reviewed. What is new is which searches start there, and each has the full scan to be compared with.
- 2026-12-25 — **The account's limit on cloud sessions is reached** (ATTEMPTS, 04:11Z). New lanes and reviews run as agents on a machine that already runs.
- 2026-12-25 — **PR 10961 is merged** (`5cced93e659`): a cut, a fillet, a chamfer and a shell pass on the names of what they keep. Naming grew with the square of a chain's holes and grows with the holes now; the last cut of 199 holes is 17.7% cheaper.
  - **The pair of reviews (OF) raised two shared MAJORs and one each**, all silent or red, all fixed. A second look after the fixes found one more, main's own: a divided face, like a divided seam, keeps its name on one piece. It is not a blocker, since main answers the same when a value moves, but an inserted cut that main refused now carries over. BORDERS holds the question (PR 11176) and both rows. Ev was told in chat before the merge.
  - **A content-key tag clashed twice with one that main had added**, and git saw no conflict in either. After a merge of main into a branch that adds a segment, run `seg_content_tags_are_injective`.
- 2026-12-25 — **`an-instance-marks-the-names-of-its-own-copy` is next, by the same author: letter H, tier DUAL.** It changes how every name on a placed part is spelled, and a name that reaches the wrong copy is silent.
- 2026-12-25 — **PR 11100** (the searches start at the boxes) is reviewed: approve with fixes, no wrong pair or body over some 1,200 random recipes. It merges after its fixes.
- 2026-12-26 — **PR 11100 is merged**: an operation's searches for face pairs descend the two trees that its operands hold. One more hole is 5% cheaper at 24, 99 and 199 holes; a finish that no operation follows costs about 1% more at `f64` and 2 to 4% at `Interval`. **Slow part:** the review's fixes and their runs took six hours, for one red pin and four gaps in the rows. Hosted CI had not run, since the PR was a draft, and its lint then named a clash with main that no local run had seen.
- 2026-12-26 — **`a-result-boxes-its-operands-unchanged-faces-again` is next: letter H, tier DUAL.** A stale box leaves out a face that is there, and nobody sees it; and what "the operand's, unchanged" means there is what later carries stand on. It starts with a design note.
- 2026-12-26 — **The carry of face boxes is not built now.** The design note measured it on main `65730a7e312`: 0.9% of a cut at 99 holes (12.2M of 1,376.7M), 2.6% on dimples, for letter H and a change to every door. Both caps change at every cut and hold half of the rim arcs, so half of the making stays linear in any case. The same finish reads the same covers again for its session box and twice for check 12, about 47M (3.5%) by the note's count, and sharing those needs no operand and so no stale box.
  - **Dispatched instead**: a finish reads each face's region once, on `perf/a-finish-reads-each-faces-region-once`. Letter M, tier SINGLE, full review: no box outlives its body, but it moves what is on the decision log and what the session box reads.
  - **The carry waits for the per-edge carry of checks 2 and 4**, which pays for the comparison that both need, and which waits for PR 10099.
- 2026-12-26 — **Copying the name table is measured and small**: 0.2% of a cut for the two maps and 1.8% for all of a cut's naming, at 99 holes. `an-operation-that-keeps-a-body-copies-its-whole-name-table` goes from P1 to P4, until the rest of a cut is local. Filed beside it: `a-placed-body-copies-every-name-it-holds` (P3, after PR 11250).
- 2026-12-26 — **The carry of checks 2 and 4 waits for nobody any more, and is another thing.** A design note measured that 84% of what check 2, check 4 and the description cost is one function that each asks again of the same edge, 39% of a cut at 99 holes. The edge will hold its answer with its support, as it holds its locus certificate, and a cut's clone takes it along: `an-edge-asks-three-times-how-its-faces-meet-and-holds-no-answer`, P0. **Letter M, tier DUAL**, decided before any draw. Correction to what was said here and on PR 10868: checks 2 and 4 are 28% of a cut, not 39%.
- 2026-12-26 — **PR 11331** (a finish reads each face's region once) saves 3.7% of a cut on plates, 8.5% on dimples and 6.2% at `Interval`. It is in review.
- 2026-12-26 — **`perf/sin-and-cos-reduce-once`: a sine and a cosine of one angle at `f64` come from one libm call** (the daily speed-up session; its numbers are on `analysis/speed/daily`). `sin_cos` made two calls, each with its own reduction of the angle, and its comment asked for evidence before the fused call: the bits are the same, by libm's source and under test on both sides of every cut-off where they could part. Instructions at main `0fba6315d2c`, before and after: `validate` 8,584,510 to 8,337,420 (−2.9%), `revolve` 13,875,984 to 13,507,089 (−2.7%), one more hole in a plate with 24 holes 360.5M to 344.3M (−4.5%) and with 99 1,371.6M to 1,308.5M (−4.6%). `extrude` and `union` have no curve and move by under 0.1%. Letter E, tier single, FULL.
- 2026-12-29 — **PR 11331 merged**: a finish makes the boxes of its faces first, and its session box, check 12's scan and the trial merge read them. One more hole at 99 costs 3.2% less (44.8M instructions, measured after the review's fixes), one more dimple about 8% less (at the first form). What it leaves is named in its row, `a-finish-reads-each-faces-region-again-for-its-own-checks`.
- 2026-12-29 — **Two thirds of what the contact of an edge's faces costs is arithmetic, and one third was the heap** (measured; the design note had guessed most of it was waste). The heap's part is PR 12135, 13.7% of a cut at 99 holes. The answer held on the edge saves about 19% more on top of it, for a first cut and a later one alike, at some 400 bytes an edge that copies share, so it goes on: `an-edge-asks-three-times-how-its-faces-meet-and-holds-no-answer`. Under about 5% it would have been shelved.
- 2026-12-29 — The account's weekly usage limit stopped every lane from 12-26 11:30Z to 12-29 05:00Z. Nothing was lost; both reviews of PR 11250 were resumed from their transcripts.
- 2026-12-29 — **PR 12135 merged**: a Bernstein row of eight coefficients or fewer is held in place, and `row_product` states its own fold. One more hole at 99 costs 13.7% less (measured before the review's fixes; 6.9M coefficients equal to the bit after them).
- 2026-12-29 — **PR 12200: an edge holds how its faces meet**, and check 2 and the description read it there. One more hole at 99 costs 20% less, a dimple 12%, a finish 16%, for some 400 bytes an edge. Its review found no held answer on a wrong support, over 812 lines of release logs and bodies; what it found next door is main's: the locus certificate leaves a loop's openings out of its compare, reached by a rounding (`a-held-certificate-does-not-compare-a-frames-stored-second-axis`, P3). **Next, by the same lane: that fix, then check 4**, which is 13% more. Check 4 is letter M, tier DUAL, decided before any draw: it asks with the faces in another order, so a held sign could be served the wrong way round.
- 2026-12-29 — **PR 11250: an instance marks every name of its copy** (`OfPart`), so a selection on a placed part survives a cut put in between, and two copies share no name. The pair of reviews (OO, both cut off by the usage limit and so not counted) found one silent regression, a picked assembly that lost the mark, cured at its cause. What stays wrong is main's: a boolean over a copy of an assembled part.
- 2026-12-29 — **That is the next unit, by the same author: `work/refs/a-boolean-over-a-copy-of-an-assembled-part-spells-the-parts-read.md`, P0. Letter M, tier DUAL**, decided before any draw: a name that reaches the wrong piece is silent, but the rule and the mark are built, and what is new is one address, written once. The spelling is the piece's address on what a cut makes, and not the names of what it borders, which change when a neighbour does.
- 2026-12-29 — **PRs 12275 and 11250 are merged** (`dbb4dc94644`, `dead738fa02`). 12275: a held locus or pcurve row is read only where every stored number is the same; it saves nothing and costs nothing measured. 11250 went in past four red rows of main's, each named on the PR. **Next here:** check 4 reads the held contact, and the boolean over a copy of an assembled part.
- 2026-12-29 — **`perf/a-foot-on-a-cut-line-is-read-once`: a foot that Newton lands beside its cell's edge no longer cuts the cell to the floor** (the daily speed-up session; its numbers are on `analysis/speed/daily`). The nightly's screw rows had gone from seconds to minutes in a day, with searches that new readers ask for. In `NurbsSurface::invert_within` a cell proved to hold one foot at most was cut again whenever Newton landed outside it, and where the foot lies on a line two cells share, or an ulp from it, that went down to `radius/1024`: up to 16,729 cells for one point. Such a cell now says where in it a foot can lie, by one interval Newton step on its own net, clamped feet included. Where that is only beside the foot reached, the rest of the cell is settled at once. The slowest searches of `a_plane_cuts_a_wall_at_any_height` go from 0.7 to 11 s to 42 to 64 ms, and no search of the thread wall takes over 119 Newton runs.
  - **Tier: single, FULL**, since a foot dropped in silence is a wall missed. The first form covered halving lines only and was reviewed so; it then left knot lines and sheared walls slow, so its replacement had a full review of its own. Approve with fixes, nothing blocking: some 640,000 constructed feet with none missed, and 56,300 random searches against main, where the feet are the same to what feet are told apart. Seven answers differ: an order at a crease, two last places, and four with fewer copies of one foot.
  - **`unsettled` is shorter in places, so a few refusals become answers.** A cell beside a foot was cut down and could be left unsettled on main; it is proved empty now. Three rows that the 12-29 nightly fails at the least ε pass with it, on one base: `a_plane_cuts_a_wall_at_any_height`, `a_tap_a_die_a_bar_and_a_join_keep_their_screw` and `a_thread_is_turned_bored_and_joined_between_root_and_crest` (GREEN's `main-red-fifty-six-new-nightly-rows-and-the-teapot-at-ea04d42367` lists them). Main refuses those bodies for a volume it cannot measure.
  - **The screw rows, main against the branch on one box:** 214 to 21 s, 292 to 46 s, 89 to 11 s, and the four `twenty_turns_are_cut…` 145 to 77 s. Those four are still two to three times what they were on 12-28.
  - **Filed, both main's own:** `work/curve/an-inversion-ending-on-a-crease-drops-the-foot-beside-it.md` and `work/curve/a-foot-just-inside-the-radius-is-rounded-past-it-and-dropped.md`.
- 2026-12-30 — **`speed/a-walls-overrun-is-metered-off-its-net`: two walls are asked whether they stand apart without cutting either whole** (the daily speed-up session; its numbers are on `analysis/speed/daily`). Since PR 12270 every pair of faces a boolean walks asks `census::spline_apart` whether a direction parts the two walls, and on a long thread (13 by 485 controls, 3,840 knot cells) that was seconds a pair. The overrun past the sheet, a rounding, was multiplied by `stretch_sup`, which forms a product a cell; and both parts were cut in every cell, for each pair.
  - **The overrun is multiplied by a bound off the control net**, `NurbsSurface::stretch_sup_of_net`: looser, one pass, and the one reading beside the quotient bound. `geom_core::spline::derivative` says so where the rule is.
  - **A part is cut only where it may reach farthest** (`NurbsSurface::rect_pieces`): a cell's own controls bound what its cut net reaches, so the farthest is cut first, and no more once the gap is shown or the two cross past the band.
  - **What may differ:** the line between the two middles is aimed to a thirty-second of each width, so of random pairs asked along that line alone, 8 in a thousand that were parted are not now and 6 are newly parted. Each is sound: a direction is a candidate. A gap that parts two walls is recorded where the narrowing stopped, which is at most the gap itself.
  - **Tier: single, FULL, twice**, because the first form metered the overrun alone and its slow rows then stood. Second review: approve with fixes, nothing blocking; 50,818 pairs against the old reading along the same lines, none lost and none that touch called apart.
  - **Closed with it:** `work/sectarms/a-thread-cut-square-takes-ten-times-as-long-since-the-spline-wall-question.md`. The row it names takes 0.43 s alone, and is off the slow list.
- 2026-12-30 — **`speed/a-cover-is-shared-not-copied`: a cover's chain holds its operands once, however many regions are built on it** (the daily speed-up session; its numbers are on `analysis/speed/daily`). Since PR 12113 gave each pair of a cut the pair's covers, one more hole costs 26% more instructions at 24 holes and 27% at 99: a face's cover was copied, operand by operand, into every meet, and its extent read afresh there. A chain's operands and the extent they come to are now behind one shared pointer. An operand joined to a chain whose copy still stands leaves the copy as it was.
  - **One more hole costs 11.6% less at 24 holes and 11.8% less at 99**, about half of what was lost. The rest is `support`, `range_along` and `farthest_from`, which walk every operand for every pair. The other counted scenarios move by 0.2% or less.
  - **Tier: single, FULL.** Approve with fixes, nothing blocking: no answer moves (51,505 random regions equal to main's, and the crate's rows).
- 2026-12-31 — **`speed/apex-asks-the-kinds-first`: a cut loft's halves join without their walls being marched for the apex, and a chart ladder reads a pcurve's chain once** (the daily speed-up session; its numbers are on `analysis/speed/daily`). Two repairs of slowdowns the nightlies of 12-29 to 12-31 show.
  - **The apex question asks the faces' kinds first.** Since PR 11582 holds a spline pair's section beside the analytic ones, `vtxfac::apex_line_pair`, asked at every germ, read the faces' section from the table, and that marches a pair held unread. Only a plane beside a cone can answer yes. The kinds are read first now (`join::plane_and_cone`), so no wall is marched for the question. `join::plane_cone_refused` asks in the same order; its pairs are read next anyway, so it saves little.
  - **What may differ:** a section's verdicts are recorded at its first reader, so for a pair that is no plane and cone they land at a later reader than the apex question, or nowhere where no other asks. The answer never rested on them. Row: `the_apex_question_marches_no_spline_wall`.
  - **The rows, one box, four at a time:** the square loft cut upright and united 39.4 to 5.5 s (36.4 to 2.9 s alone), the turned loft 46.9 to 5.9 s, a cut barrel's halves 80.3 to 15.8 s, the reunited square loft 45.9 to 11.4 s, the three notched ones 23.6 to 31.4 down to 4.5 to 11.2 s. `an_upright_edge_through_the_corner_meets_it_where_it_is_still_there` stays at about 100 s: its cost is spread over the harness and the section's own certificate.
  - **A ladder reads each piece's chain once** (`ssi::certify::Chain`). PR 11224's fitted spans made a pcurve's chain long, and every rung read its hulls again, twice once a window had been refused, though they are the pcurve's and its ends' alone. `ssi::ends::tests::what_passes_the_filter_is_refused_by_the_certificate` takes 148 s, from 268 s, the two run side by side.
  - **Not repaired:** `m5_pr7_ssi::a_sliver_the_march_could_step_through_refuses_as_near_tangent` (7 s before PR 11224, 347 s now). All of its time is in `ssi::refine::sampled_between`, which fits every sample again each round: 9,439 samples at one curve, some 15 more a round. `work/ssi/main-red-six-ssi-rows-pinned-before-the-fits-last-changes-since-pr-11224.md` has the row.
  - **Tier: single, FULL.** Approve with fixes, nothing blocking. 1,266 booleans of the crate's own rows, old order against new: the same bodies, errors and verdicts. At least 256 rungs read against a fresh chain, with equal hulls and windows. Filed: `work/perf/a-spline-junction-is-marched-to-ask-for-a-tangent-parallel.md`.
- 2027-01-01 — **`speed/apex-vertex-before-the-lift`: a cone face's cover asks whether a vertex is at the apex before it lifts a loop** (the daily speed-up session; its numbers are on `analysis/speed/daily`). `cover::cone_hull_may_miss_apex` says that the apex may lie outside the hull where any loop's lift is open, or any vertex is on the apex. It read a loop's lift first, which decides every joint of the loop through its pcurves, and the vertices after. Of a face with a vertex at the apex, a distance a vertex answers, up to the first there. Seconds on one box, `sweep::all` built as the PR gate builds it, main then the branch: two cones through one apex 85.2, 49.8; an edge along the axis 65.9, 29.7; a tilted plane through the apex 25.5, 13.4; an 80° cone's top 23.6, 11.8.
  - **What may differ:** the answer is the same: the apex may be missed where either reading says so, and the two are independent. The record is not. Where a vertex answers, the lift's verdicts are no longer there, nor a question a lift can leave open over a box, so such a box may be settled sooner. Where none does, every vertex's verdict stands before the first lift's, those of a loop whose lift then refuses among them, and the driver can end a box on a verdict of that kind (`work/leafrecord/a-box-flips-a-chart-singularitys-reading-at-a-vertex-where-no-member-does.md`).
  - **Tier: single, FULL.** Approve with fixes, nothing blocking: the answer was walked through every early return and every lane, and no count or golden file was found that reads these verdicts.
