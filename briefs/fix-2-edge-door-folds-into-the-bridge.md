# Fix brief 2: PR 9142, the edge door folds into the certify bridge

Branch `scalar/edge-door-folds-into-the-bridge`, head `d684340a1` (the second review's frozen head). The second review (the whole unit, sequential) is APPROVE-WITH-FIXES with no MAJOR; it confirms all seven of the first review's findings fixed, with two residues. Its row is on `scalar/review-edge-door-r2` @ `1686680d1`. Every finding below is taken. The review, and its addendum on PR 9108, are appended verbatim.

Read `docs/prompts/implementer-discipline.md` again before you start. Foreground rule: never arm waiters or background chains for your own builds or tests; launch any job that outlives a 600 s foreground call `setsid`-detached with output to a file, then poll it in the foreground.

## First: main moved under you

BOXFINISH's PR 9108 (`boxfinish/bare-fields`) has merged to main, and 9142 now conflicts with main. 9108 makes `PcurveCache` hold `T::Carries<RowCertificate<T>>` and sends every chart-row door through `PcurveCache::through_the_door`: where the scalar certifies, the door's checks run in one certify half and the record is held; at a dual, the door runs the same checks itself on the value channel, refuses where its base does, and drops the record. Its review ruled that from DUAL-DESIGN DL3.

BOXFINISH also filed `work/boxfinish/a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six.md` (P1, design). It reports that on main a dual's edge door runs the mint alone (checks 1–2), the base runs checks 3–6 as well, and no finish repeats them, because `copy_out::copied_out` has test callers only.

1. **Merge main** (merge, no rebase) and reconcile with 9108. Keep 9142's shape: a dual's edge door mints, and runs nothing at rest; certification runs only where the scalar certifies, through `T::certified`. That is DL5.3 as Ev adopted it on `[ev]` PR 8100 ("one dual impl for every door"; the dual never enters the certify half). It is also DL3's own sentence for edges: "An edge that fails certification is refused at its node's finish, where a base-scalar build refuses it at the door that attached it." Do not adopt `through_the_door` for the edge door. If the merge forces a choice between the two shapes anywhere, STOP and tell me what and where.
2. **The interim gap, recorded rather than decided** (the reviewer's addendum; my ruling, a sequencing call). DL3 also says a finding the base makes at a door, which its finish does not repeat, is made at that door in a dual build too. Today's finish (`copy_out::copied_out`) has no production caller, so no finish repeats the edge door's checks 3–6. BOXFINISH's row is `design: true`, and its designers will weigh whether the dual's edge door runs those checks or a finish repeats them. 9142 neither closes that gap nor decides it, but widens it in two places: a dual's mint no longer runs the stated image's incidence read (finding C), and a dual's `reattach` no longer re-runs the mint. I am landing 9142 with the gap recorded, not held for that fork. Both points are code paths, not stored data, and whichever shape the fork picks restores them along with checks 3–6. So:
   - In the PR body, add a section "The dual's edge door and PR 9108". Say what a dual's edge door runs on this head (the mint: checks 1–2 and the canonical description; nothing at rest). Name the two widenings. Say why the shape follows 8100 and DL3's edge sentence. Point at the BOXFINISH row as where the long-term answer is decided.
   - The rows `the_edge_door_checks_only_where_the_scalar_certifies` and the ported r2 probe pin today's shape. Each row's doc says so and names the BOXFINISH row, so that a later inversion is read as that ruling's, not as a regression.
   - The README paragraph 9142 re-words ("a tangent-transport scalar runs nothing past the mint…"; "at rest… runs nothing") stays as 9142 words it. It describes the code. Add no forward-looking text there.
   - Append four or five lines to `work/boxfinish/log.md`, signed "(SCALAR, PR 9142)". Cover what a dual's edge door runs on 9142's head, the two widenings, that the row's citations (`minting_attach`, `minting_reattach`, `certify_carrying`) go stale when 9142 lands (name the new symbols), and the reconciliation the reviewer lists for a door-side answer: `run_checks` is closed to a dual by type, so the dual side would map to the base as copy-out does; and `EdgeChecks`/`AtRest` have no "did the half run" signal. Do not edit BOXFINISH's row file.
3. **Finding A (MINOR): a dual's mint still reads incidence on a chart image it derives.** `canonical_of` → `chart_pcurve_over` → `chart_image` → `derive_class_zero` runs `incidence::incident_as` first in every arm. Correct `MintedEdge::of`'s "nothing is certified" (`certify.rs` ~2551), the PR body's "reads nothing that is certification", and the report sentence that `chart_image` tests incidence only for a spline carrier. Point each at the pcurve-door row's item 2 (the derive doors take no incidence read), which schedules the removal. Main's behaviour, not a regression: no code change.
4. **Finding B (MINOR): pin "a dual's mint reads no stated image".** Port `crates/geom-brep/tests/r2_edge_door_probes.rs` from `scalar/review-edge-door-r2` @ `1686680d1` as an ordinary row with its `mod` line, run it after `cargo fmt`, and run mutant A1 (the mint runs `stated_analytic_read` before `canonical_of`) to see it go red.
5. **Finding C (NOTE): name the second refusal a dual loses.** On main, a dual's mint ran `stated_analytic_read` and so refused `Incidence` on an off-chart stated image; on the head it builds. Name it in the body's list of what moved, beside the span refusals, as DL5.3's ruled behaviour.
6. **Finding D (NOTE): `EdgeCurve::carried` now keeps the locus.** Add a row that a mapped edge's stale locus is not read (the carrier moves, the read derives), and run a mutant that reads it, to see the row go red.
7. **Style.**
   - `certify.rs` `stated_analytic_read`: one caller left and a `T: Decide` bound, though it is now certification only. Bound it where its caller is, and correct `StatedChart`'s doc and `mint_refusal`'s two-reader story ("The mint and a stated image's incidence read refuse through it alike", "The mint runs ONCE").
   - `policy_lane.rs`: the module doc's "`_via` and `_via_stated` forms" (no such symbols); the `NOT_DOORS` exemptions of `ChartedNurbs` and `one_record` for a `mint` that left `DOORS` (dead; remove them or re-explain them); the entries `certify_stated` / `recertify` / `recertify_stated` calling `attach` / `reattach`, and their `T: AtRestPolicy` bound where `Decide` is enough. Fold the names into one spelling of the door if the four-entries P3 row does not already own that; otherwise add these sites to that row.
   - `a_kept_locus_is_read_by_its_own_support…`: its "reads" half passes whether the door read or derived. Make it go red under the reviewer's mutant B, or say why it cannot.
8. **`editor-core`.** Its test build was OOM-killed twice on the reviewer's box, so claim 4 (no first refusal moved) and the `Certificate` `Debug` digest pins are unverified there. Run editor-core's fast set, including the dual corpus and the digest pins, on the merged head.
9. **Checks.** After the merge: the geom-brep, topo, sweep and editor-core fast sets, clippy, `scripts/run-gates.sh`, and the slow rows of every touched file. The slow-set red `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red` is red on the base too (main's): check whether a `work/green/` row names it, and file one if none does.

Push, then report to the orchestrator session `session_013mPGJ2tTi93avT9LQ3X7aF` with `send_message`: the head, how the merge with 9108 resolved, each item done or not and why, what moved, and what ran. Do not write the second-reviewer row or the state-sync; they are mine and go last.

## The second review, verbatim

# Review r2 — PR 9142, the edge door folds into the certify bridge, frozen head `d684340a1`

**Verdict: APPROVE-WITH-FIXES.** Nothing blocks the merge; the fixes are one unpinned guarantee (row supplied), one false sentence in the fix report / mint doc, and prose.

Row pushed: `scalar/review-edge-door-r2` @ `1686680d1` (`crates/geom-brep/tests/r2_edge_door_probes.rs`, mounted in `tests/all.rs`; no trailers). It passed on the head before `cargo fmt` reordered its `mod` line; not re-run after the format.

## Findings 1–7 of the earlier review

1. **Closure red — FIXED, demonstrated.** `sweep a_boxed_motion_moves_a_finished_body` (3 rows) passes on the head at default ε and 1e-12, as on base `df0ed08b5` (the merge base with main; both built and run here). Mutant A1 (the mint runs `stated_analytic_read` before `canonical_of`, as `2072dbd8` did) turns `a_later_finish_of_a_boxed_move_reports_only_undecided_findings` red with the earlier review's exact text ("the boxed translation: … whether it lies on its face is undecided … move the geometry"). I did not print the finding's variant; the row's own recourse assertion is what I ran. The panic names the translation; the row covers both motions and passes.
2. **The mint read certification — FIXED for the stated read; one residue (finding A below).** Traced: `MintedEdge::minted` (`certify.rs:2562`) calls `ReadSpec::of` → `decide_turn`, `reading_of`; `resolve_spec`; `ReadSpec::turn`; `canonical_of`. No `read_incidence`, no sample. `stated_analytic_read` / `stated_analytic_bound` / `read_net_bound` are byte-identical to base and are reached only from `run_checks` (`certify.rs:5824`), after the pins.
3. **Unpinned guarantees — FIXED for the dual's reattach; the mint guarantee is still unpinned at a dual (finding B).** The row on `scalar/review-edge-door-r1` @ `e48317e1` is ported verbatim (renamed `the_edge_door_checks_only_where_the_scalar_certifies`). Mutant A2 (`reattach` mints before `T::certified`) turns it red.
4. **Doubled sampled read — FIXED, by inspection.** One `read_incidence` per certification: `stated_analytic_read` for a non-spline carrier, `read_net_bound`'s for a net; the mint has none. Timing agrees: `a_stated_image_on_its_carrier_certifies` 0.134 s base vs 0.135–0.170 s head, `a_cone_image_at_a_steep_sample_certifies` 0.025–0.030 vs 0.027–0.038 (alone, noise-level). I did not re-take the counter measurement.
5. **Roster of endpoint-kind readers — FIXED.** The PR body lists `validate.rs` `classify_certify` / `certify_undecided`. My grep of `EndpointStart|EndpointEnd` finds no production matcher outside the roster (`chord_join.rs:970,2396,2424`, `euler.rs:2191`, `validate.rs:3998`, constructors in `split.rs:886`, `boolean/join.rs:8086`, `splitting/finish.rs:3696`).
6. **Copy-out follow-up — FIXED.** Filed P2 with 7 files, the sites and the 9108 reader choice. P2 is right or generous: carrier, interval, surfaces and band are still compared elsewhere, so what the compare lost is the locus's presence and its recorded decisions.
7. **`at_a_door` only on the mint — HOLDS, by inspection.** No span refusal (`IntervalNotForward`, `WindingExceeded`, `Escalated{ParamSpan|ParamWinding}`) is constructed in `run_checks` (5788–6556) or outside `decide_turn` in `geom-brep/src`; `mint_refusal` maps `PcurveCertifyError::IntervalNotForward` to `ChartImageUnavailable`.

Fix pass's extras: `read_net_bound` is the one home of "end only a definite read" (confirmed, `pcurve_cache.rs:11969`); the four-entries row is filed P3 (confirmed); `TangentTransport::uncertified` deleted, no caller left (confirmed by grep and build); the `kept` sentence is on `attach` and `NewCurve::Kept` (confirmed).

## New findings (not in the earlier review)

**A. MINOR, DEMONSTRATED — a dual's mint still reads incidence on a chart image it derives; the fix report's sentence saying otherwise is false.** `canonical_of` → `chart_pcurve_over` → `chart_image` → `derive_class_zero` runs `incidence::incident_as` first in every arm (`pcurve_cache.rs:12206` "Every arm reads incidence first", 12269, 12294). The report's "`chart_image` does an incidence test only for a spline carrier" is wrong, and `MintedEdge::of`'s "nothing is certified" (`certify.rs:2551`) and the PR body's "reads nothing that is certification" overstate. Probe: a quarter circle 0.5 m off the unit cylinder under `EdgeDescriptionSpec::chart(k)` is `Err(Incidence(Decided…))` from `EdgeCurve::attach` at `Dual64`, as at `f64` and `Interval`. This is main's behaviour, not a regression, and the pcurve-door row already schedules it (item 2 of "What is left": the derive doors take no incidence read). Owed here: correct the sentences and point at that row. sure.

**B. MINOR, DEMONSTRATED — "a dual's mint reads no stated image" is pinned by no geom-brep row.** Under mutant A1 the only reds were the sweep closure row (a certifying scalar, by refusal order) and my probe. The killed A1+A2 run had finished geom-brep's lib set and `all` through 2170/3382 with no other red from A1; I did not finish that run. The pushed row pins it: stated image, carrier off the chart, `Incidence` at `f64`/`Interval`, `Ok` at `Dual64`. likely.

**C. NOTE, DEMONSTRATED — versus main a dual loses a second refusal the PR body does not name.** On main the dual's mint (`mint_checks`) ran `stated_analytic_read`; on the head it does not (probe: dual, stated, off-chart → `Ok`). That is DL5.3's ruled behaviour. The body's "which rows pinned it" grep covered span refusals only (`StatedInterval`, `IntervalNotForward`, `WindingExceeded`), not `Incidence`. The three fast sets being green says no row in them pinned it. sure.

**D. NOTE, BY-INSPECTION — `EdgeCurve::carried` now keeps the locus (base set `locus: None`).** Safe: `LocusCertificate::reads` compares carrier, interval, both surfaces by content and the band, and the support holds the surfaces by value, so a moved edge misses and derives. No row I found pins that a mapped edge's stale locus is not read; I ran no mutant for it. unsure.

## Claims

1. **One derivation — held.** One `ReadSpec::of`, `resolve_spec`, `canonical_of` call, all in `MintedEdge::minted`; `decide_turn` once per edge (in `ReadSpec::of` for a loop, `ReadSpec::turn` otherwise); `run_checks` reads `minted.resolved` / `.description`. `EdgeCurve::carried`'s `reading_of` (`certify.rs:4083`) is on the mapped carrier. `a_minted_edge_has_one_constructor` passes; I did not mutate it.
2. **The mint reads nothing that is certification — held for the stated read, falsified for a derived analytic image** (finding A). `2072dbd8`'s filter is gone, so its question is moot; at the head a dual builds an edge on a stated reading its base refuses (finding C), by the ruling.
3. **A dual runs nothing at rest; no `Option` a dual answers `None` to — held.** Mutant A2 and the ported row. `Certificate` is built only in `run_checks` (`Certifies`); `locus` is `None` exactly off `Resolved::Intersection` of two analytic surfaces (`certify.rs:6408–6460`), the same at every certifying scalar.
4. **The order change moves nothing silently — held for geom-brep, topo, sweep.** `--profile ci` fast set: 10994 passed, 0 failed at default ε (415 s) and at 1e-12 (639 s, one row slow). No row's first refusal moved. At rest nothing can move: `restated_description` always states a `Chart` image, so `canonical_of` only clones. **Not settled for `editor-core`** (see below).
5. **The `2072dbd8` fix at a certifying scalar — moot at this head** (removed); cone rows pass at both ε; cost above.
6. **Locus compare lost — held as disclosed**; see fix 6.
7. **Gates and prose — held by inspection, gates not executed.** No removed name survives outside `work/` (grep of the six names plus `certifying_*`, `EdgeCurve::mint`, `mint_checks`, `T::uncertified`, `stored_numbers_equal` over `.rs/.md/.sh/.py/.toml`). `Certificate`'s hand-written `Debug` uses `debug_struct` with the derived form's name, fields and order, so `{:?}` and `{:#?}` are the same text; I ran no digest pin (they live in `editor-core`). The 7→9 pin and ledger sentence match the two new `run` clauses. I did not run `bounds-allowlist.sh`, the certify-half gate or clippy.

**Slow-set red:** `geom-brep curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red` fails on the head and identically on the base: not this PR's. I did not run topo's fan-mev row.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7; Q8 on `topo/src/policy_lane.rs` (whole) — not on `certify.rs` (11 500 lines; read the diff and the mint/engine/locus regions only).

- `certify.rs:5559` `stated_analytic_read` has one caller left (`stated_analytic_bound`, 5594) and a `T: Decide` bound, though it is now certification only; `StatedChart`'s doc (5349) and `mint_refusal`'s ("The mint and a stated image's incidence read refuse through it alike", "The mint runs ONCE") still tell the two-reader story. likely.
- `policy_lane.rs:133,150,165`: entries named `certify_stated` / `recertify` / `recertify_stated` now call `attach` / `reattach`: two spellings of one door, beside the four near-equal bodies already filed. Their `T: AtRestPolicy` bound is wider than the body needs (`Decide`). likely.
- `policy_lane.rs:1–4`: the module doc still names "`_via` and `_via_stated` forms"; no such symbol in the file. Pre-existing rot the PR edited around. sure.
- `policy_lane.rs` `NOT_DOORS`: `ChartedNurbs` and `one_record` are exempted for their `mint`, and `mint` left `DOORS`; neither has any of the six door names (grep). Dead exemptions; the comment still explains them by `mint`. likely.
- `a_minted_edge_has_one_constructor` is a hand-written source scan closing a duplication (the brief's own trap: a census added by a lane closing a hand-kept invariant). It cannot see a second derivation that builds no `MintedEdge` (a helper calling `canonical_of` directly). unsure.
- `a_kept_locus_is_read_by_its_own_support…`: its "reads" half passes whether the door read or derived (it stayed green under mutant B); only the "moved carrier" half can go red. Pre-existing. sure.
- `Certificate` has two public fields and one private one, so it is half-open: readable, not constructible. Not how I would have shaped it. unsure.
- `EdgeCurve::attach`'s doc on `kept` at a dual justifies an argument nothing reads at that scalar at some length. unsure.

## Executed
- Built head and base (`CARGO_TARGET_DIR` outside the checkouts), `geom-brep`, `topo`, `sweep`.
- Head: fast set of the three crates at default ε and 1e-12; the closure rows at both ε; the PR's two rows, the kept-locus rows, the cone rows; my probe.
- Base: closure rows at both ε, the cone and stated-image rows, the slow-set red.
- Mutant A1 (mint reads the stated image) → closure row, probe red. A2 (dual re-mints at rest) → ported row red. B1 (`EdgeChecks::run` drops `kept`) → `a_read_records_what_a_derivation_records` red. B2 (`recertify_stated` drops its own locus) → `rest_reads_a_locus_only_at_its_own_band_and_surfaces` red. Topo's fast set stayed green under B (5099/5101).

## Not executed
- **`editor-core`**: its test build was OOM-killed twice (15 GB box); none of its rows, the dual corpus or its digest pins ran. Claim 4 and the `Debug` pin are unverified there.
- `pncad-py`, demos, clippy, the gate scripts, the full slow set, the hosted CI runs (not read).

## Deviations
All five disclosed ones judged: `Resolved` on the minted edge and the private mint are better than the brief; `stored_differences` (P2 row) and the four entries (P3 row) are scheduled; deleting `TangentTransport::uncertified` is better. No silent deviation found beyond findings A and C, which are prose.

## Cost of the interruption
The first head build died with the turn (and had been OOM-killed); the base build never started. Worktrees, target and notes survived. Cost: about nine hours of wall time, one rebuild, and `editor-core` dropped from scope. A later full disk cut one comparison short; it was re-run.

## The reviewer's addendum on PR 9108, verbatim

Addendum to review r2 of PR 9142 (frozen head `d684340a1`), on your three questions. Read main's 9108 only at `PcurveCache::through_the_door` and the BOXFINISH row; 9108 not reviewed. Nothing new was run for this; it rests on the probes and mutants already in the report.

**1. What a dual's edge door runs on 9142's head: checks 1–2 and the canonical description only. Not 1–6 on the value channel, and not a refusal.**
- `EdgeCurve::attach` (`certify.rs`, `MintedEdge::of` then `T::certified(EdgeChecks{..})?`): at a dual `Real::certified` runs nothing and returns `Uncertified`, so checks 3–6 (pins, stated image, samples, locus limbs) do not run. Demonstrated: the ported row attaches at `Dual64` with the start a metre off the carrier (check 3's refusal at `f64`/`Interval`); my probe attaches at `Dual64` a stated image whose carrier is 0.5 m off its chart (`Incidence` at `f64`/`Interval`).
- `EdgeCurve::reattach` at a dual runs nothing at all, not even the mint (ported row: stale surfaces, `Ok` at `Dual64`). On main it re-ran the mint.
- The one certification-like read a dual still makes is inside the mint, on a *derived* analytic chart image (`derive_class_zero`'s `incident_as`; my finding A): there a dual refuses `Incidence` as its base does.

**2. Against the BOXFINISH row (`a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six`): 9142 leaves it open, and widens it in two places.**
- Leaves: the row's fact (a dual builds an edge its base refuses at checks 3–6, no finish repeating them) is exactly as true on the head; only the names moved (`minting_attach` → `attach` through the bridge). The row's citations of `minting_attach` / `minting_reattach` / `certify_carrying` go stale when 9142 lands.
- Widens (a): main's dual mint ran the stated image's incidence read on an analytic chart (`mint_checks` → `stated_analytic_read`); the head's does not (my finding C). That was one part of the stated-image check a dual did make on main.
- Widens (b): at rest a dual on main still made the mint's findings (checks 1–2, stale surface, span); on the head it makes none.
- Both were asked for by 9142's own row and brief ("a dual's reattach runs nothing", "the mint reads nothing that is certification"), written before the 9108 ruling. Under that ruling they point the wrong way: the unit's premise "the finding is the base evaluation's" holds only where a finish repeats the check, and the row says none does for the edge door.
- This changes my reading of the unit, not of the code against its brief: the brief is what the ruling overtakes. I would now call the verdict **NOT-MERGEABLE-AS-IS until the reconciliation below is decided**, rather than APPROVE-WITH-FIXES; the code findings stand as sent. The row is `design: true`, so which way it goes is Ev's.

**3. What a merge with 9108's `through_the_door` has to reconcile.**
- **Same bridge, opposite dual side.** `through_the_door` runs `T::certified(RowAtRest{door, ran})?`, and where the half did not run it runs the same checks itself in the dual's arithmetic (`door.on_the_value_channel()?`) and drops the record. 9142's `attach` / `reattach` stop at `T::certified(..)?`. After the merge the two doors in one crate would answer the same question two ways.
- **`run_checks` is closed to a dual by type.** It is bounded `Certifies + CertifiedBounds` and takes a `NurbsLane` whose one constructor carries the lane bound; `EdgeChecks::run` and `AtRest::run` name `NurbsLane::certified()` under the trait's clause. The row doors could run "the same checks" at a dual because their bodies are `T: Decide`; the edge engine cannot be called in dual arithmetic as written. So the edge door's value-channel side would have to run the *base scalar's* checks on the edge's value-channel data (a map to the base, as copy-out does), not the same function at `Dual64`. That is a different mechanism from `on_the_value_channel`, and it touches the ratified "edge door split as a BOUND" (PR 5689), which is why the row is a design question.
- **The README sentence 9142 re-words** ("a tangent-transport scalar runs nothing past the mint… and no code path at that scalar can call a certifying function"; "at rest… runs nothing") states the opposite of the 9108 ruling for this door. Whichever way the row is decided, that paragraph and `attach` / `reattach`'s docs are where it lands.
- **Rows that flip.** `the_edge_door_checks_only_where_the_scalar_certifies` (ported from r1) and my pushed probe both pin the dual attaching where the base refuses. If the door is made to refuse there, both rows invert; neither should be read as pinning ruled behaviour until the row is decided.
- **The `ran` flag.** If the edge door takes the row doors' shape, `EdgeChecks` / `AtRest` need the same "did the half run" signal, or the door must decide by scalar some other way; 9142 has none.
- Already listed in the PR body and unchanged: the locus inside `Certificate` versus 9108's separate `Option<HeldLocus<T>>`, `SpanTurn`, the copy-out compare's reader (the P2 row).

One caution on my own evidence: I have not read 9108's ruling text itself, only the BOXFINISH row's and `through_the_door`'s doc statement of it, so "points the wrong way" is as strong as those two sources.
