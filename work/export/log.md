# EXPORT — the log

## 2026-09-20 — opened

Cut out of EXCH, which was carrying 44.5 budget points, when Ev
ratified the priority and track-size conventions in chat the same day.
The cut followed EXCH's PRIORITY seam per `work/README.md` "Track
size", into several tracks at once so they can run in PARALLEL — Ev, in
chat: *"for these high priority tracks it's ideal to have several
components that can be worked on in parallel."*

10 rows arrived by `git mv` with their ids, bodies and history
unchanged. EXCH keeps its band 2100-2199; band 9200-9299 is claimed
for this program in the same commit (`docs/MODEL-AB-LOG.md`). Nothing
dispatched.
- 2026-10-23 — Closed `step-import-source-debug-in-prose-panics-the-binding`. It was already fixed by D343 (PR 1854, `4f1f257c6b`), on the day the row was split out.
- 2026-10-25 — Seam: PRED S18 (PR 5684) edits `crates/step-export/src/{lib,writer}.rs`, deletes `volume.rs`, and closes `step-export-reclassifies-shell-roles-with-its-own-planar-flux`. The writer reads multi-shell roles off `topo::classify_shells_of`, so hollow curved bodies now refuse `VoidShellUnsupported`. (PRED orchestrator)
- 2026-10-26 — **Seam (QUAD):** measure door unit C (`quad/measure-c-no-default`, PR 5741) touches this program's ground. Every public number door takes a required predicate (`topo::Settle`: `Sign`, `AtMost`, `AtLeast`, `Contains`, `Resolution`) and answers `topo::MassMeasurement { enclosure, stop }`; a number is read through `MassMeasurement::met()`, which answers the enclosure where the resolution was met and a typed `Unmet` where it was not, and an unmet resolution is a bracket with `stop` `Floor`/`Wall`, not a refusal. A deciding predicate still undecided where no face can refine is the one quadrature refusal, `MassPropsError::Undecided { volume: (lo, hi), stop }`. An import hands out `StepImport::Solid { body: topo::CertifiedBody, .. }`: the body held with the gate's certificate of it (`body()`, `into_body()`, `measure(settle)`). `PropsError::QuadratureBudget`, `TargetUnreached`, `HeldCertificate`, `PropsCheck::Converged` and `QUAD_TARGET_LEN_FACTOR` are gone. Tests reading a number use `topo::test_support::pinned_volume(what, body, tol)` (1024·ε, asserting the resolution met). (QUAD unit C lane)
- 2026-11-02 — **REIMPORT merged into EXPORT.** Under the budget rule of 2026-11-02 (only dispatchable P0, P1 and unbanded rows count) REIMPORT had fallen far under budget, and its charter is one story with EXPORT's. Its 9 item files moved here by `git mv`, ids and bodies unchanged, each with a dated note; its plan is folded into `plan.md` and its charter, `paths` and `keep_out` into `program.md`, and its directory left the tracker (`docs/doc-ledger/reimport-leaves-the-tracker.md`, which names the SHA its log is recoverable at).
- 2026-11-17 — `main-red-swept-elbows-step-fixture-drifted-in-five-cap-directions` closed: `swept_elbow.step`'s five end-cap direction lines moved 3 ulps of a 6.1e-17 component when PR 6988 put the sweep's station step on the least turn's W1 (Rodrigues) spelling; judged rounding by A/B (the quaternion spelling restores every fixture), fixture regenerated. (EXPORT fixture-drift lane)
- 2026-11-17 — **Sitting opened (EXPORT orchestrator); track `active`.** Slate: the P0 and the five P1 rows. Dispatch plan, each unit's letter and review tier decided before the model draws (the draws were taken the same minute; this entry was committed just after them, which is the order slip to know of):
  - `export/fixture-drift` — `main-red-swept-elbows-step-fixture-drifted-in-five-cap-directions` (P0, E). **Orchestrator's read**: trace the move to its commit, judge it rounding or not, regenerate the fixtures deliberately; nothing in it is code. Outside the model comparison.
  - `export/void-shells` — `step-export-refuses-every-hollow-body` (P1, M). Letter M, **single FULL review**: a writer arm plus the import side reading `BREP_WITH_VOIDS` back, with a round-trip contract to falsify.
  - `export/smooth-join` — `step-import-adopts-a-smooth-join-without-the-must-carry-rule` (P1, M). Letter M, **dual review**: a new certification rung in the adoption ladder, where a wrong candidate that certifies is silent wrong geometry.
  - `export/walks-and-zeros` — `step-lanes-spell-the-half-edge-to-face-walk`, `three-crates-fold-signed-zero-with-one-body-and-three-unlinked-arguments` (re-priced `E` from legacy `D`: its filer's reading, disclosure not one home, is the fix and no fork stands open on it), with `signed-zero-module-hand-counts-the-bitwise-readers-it-exists-for` (P4, E) riding along on the same module. Letter S, **single STYLE review**.
  - `step-import-discards-the-entity-ids-that-are-its-identity-channel` (P1, legacy D, re-priced `M` with `design: true`): **a design fork** (how an import's source partitions from a recipe's, and what the per-evaluation scope claim means for an imported body). Designers first, per `docs/DESIGN-FORK-PROTOCOL.md`.
- 2026-11-17 — **Draws and dispatches.** Implementer draws (on `analysis/model-compare/export-2026-11-17`): `void-shells` Fable, `smooth-join` Fable, `walks-and-zeros` Opus. The design fork drew three designers. **Fable was unavailable** (the account's Fable limit, resetting 2026-11-21 15:00 UTC; the fork's Fable designer died on dispatch with HTTP 429), so `void-shells` and `smooth-join` were dispatched on **Opus 5.5** instead of waiting four days (latency first): each is a re-dispatch on the other model, so its implementer half is recorded and excluded from the comparison's counts (MODEL-COMPARE rule 8). Both run as their own cloud sessions (this container is 4 vCPUs); `fixture-drift` and `walks-and-zeros` run here as subagents. The fork's two Opus designers run now; its Fable designer resumes once the limit resets, so the `[ev]` PR waits on it (the protocol needs one Fable designer).
- 2026-11-17 — **Fork `an-imported-body-names-its-source` (the entity-ids row): two of three first reports in.** Both designers delivered so far reject the row's framing: the stamp channel it would extend was retired (INTENT stage 4 E, PR 4322) and `[import]` makes imported bodies indistinguishable by intent. They split on the remedy: close as superseded, keeping the importer's bitwise surface dedup, against sharing surfaces by the file's entity references (import) and one surface entity per surface key (export), with a sentence added to `[import]`. The protocol forbids reconciliation until the third (Fable) report, which waits on the limit's reset (2026-11-21). An off-question finding was filed: `step-import-surface-sig-signs-every-approx-surface-with-one-tag`. A second, the bit-identity gate's blindness to hand-rolled `to_bits`, is held until the fork settles, since one answer deletes the hand-rolled site.
- 2026-11-17 — **Fable outage: Ev's ruling (in chat).** Proceed on Opus. Under the new model-compare rule 12 (PR 7070, at Ev's request), a unit with an Opus agent standing where Fable was drawn records **no** row, rather than a row recorded and excluded: so `void-shells` and `smooth-join` record none. Reviewer draws for the rest are taken as usual. A Fable-drawn reviewer during the outage runs on Opus, and its unit records no row.
- 2026-11-17 — **Ev's outage ruling, clarified (in chat):** proceed with new work too, and record no new Opus rows at all, since they would be unmatched. Rule 12 as merged (PR 7070) says this. All three units dispatched today record no model-compare row, and their reviews run on Opus with no draw. This supersedes the previous entry's reading.
- 2026-11-17 — **P0 merged (PR 7066)**, on the orchestrator's read: green CI, and the lane's local run of the slow-set golden. **Friction:** the mesh-budget job spent 10.5 min in `actions/checkout` alone (18:26:50 to 18:37:18, run 44147674544), while the other jobs' checkouts took 8 to 45 s. That is one observation, not yet a pattern.
- 2026-11-17 — **`walks-and-zeros` review adjudicated** (PR 7067, single STYLE review, APPROVE-WITH-FIXES, no MAJOR). Taken: the review showed the row's premise against one home was false (the consuming crates already reach `geom-core`, which holds a copy itself, and three copies serve one hash contract), and that the disclosure fix minted a hand-kept cross-reference set. So the fix pass gives the fold one home in `geom-core`, and the bind row the lane filed closes with it. Also taken: S8/S9 (the remaining inline half-edge-to-loop walks fold onto `body_loop`), the door doc's rule restated, S11, and the PR-body corrections. Skipped: S10 (it predates the PR, and the review was unsure).
- 2026-11-17 — **`smooth-join` review adjudicated** (PR 7081, dual tier, letter M). The first review (Opus 5.5, no draw under rule 12) on frozen head `8f9eab0`: APPROVE-WITH-FIXES, no MAJOR, so it is the unit's only review. DEMONSTRATED: the rule is read through `geom_brep::reask_pair`; the offered `OnPair` is certified, and an axis shift that keeps the ruling within ε of both cylinders refuses through the rule; five mutants are caught; TAIL_TURBINE's new 1e-6 pass is right (it matches the one-record control to a relative 3.3e-16). Taken into the fix pass: M1, M2/S1 (the M7-2 coincidence gate duplicates the rule rung's offer; measure, then delete or keep with a filed remainder), S2, S3, S4, S5, S6, the reviewer's probe as a test, and a resolution note on the item. Filed rather than fixed: S7. Skipped: S8 and N2.
- 2026-11-17 — **`void-shells` review adjudicated** (PR 7077, single FULL review by Opus 5.5, no draw under rule 12): NOT-MERGEABLE-AS-IS on one MAJOR (DEMONSTRATED). Adding `voided` to the shared fixture lists reddens two slow-set rows the PR gate never ran: `perf12_census_goldens` and `m5_pr13_curved`'s BOUND/exactness law. The core held:
  - the void orientation was checked against ISO 10303-42 and against OCCT's own writer's output;
  - twelve adversarial imports refused;
  - non-hollow bytes are unchanged.

  Taken into the fix pass: M1, plus a sweep for that class; m1 (the external oracle could not fail, so add the mutant row and committed OCCT-written fixtures); m2–m4; the loose prose; S1–S4, S7, S8 and S11. Filed: S5. Skipped: S9, S10, S12.

  **Class to watch**: a PR that adds to a shared fixture list must run the slow-set rows that iterate that list, because the PR gate does not.
- 2026-11-17 — **`walks-and-zeros` merged (PR 7067)**: single STYLE review (Opus 5.5, no draw under rule 12, so no model-compare row) and a fix pass that took one home over disclosure. `geom_core::fold_signed_zero` now replaces six production copies and six test copies; `adopt.rs`'s walks go through `first_he`/`body_loop`/`loop_face`/the topo door; `face_of_half_edge`'s doc states the rule callers follow. Closed: `step-lanes-spell-the-half-edge-to-face-walk`, `three-crates-fold-signed-zero-…`, `signed-zero-module-hand-counts-…`, and bind's `pncad-py-spells-the-hash-signed-zero-fold-twice`.
- 2026-11-17 — **`smooth-join` merged (PR 7081).** It had a dual tier with letter M, and one review, since the first raised no MAJOR. That review was by Opus 5.5, with no draw under rule 12, so no model-compare row is recorded. A fix pass followed:
  - the M7-2 coincidence rung was removed, since the rule rung subsumes it;
  - `geom_brep::must_carry_reads` is now one predicate;
  - the band is built once;
  - TAIL_TURBINE is pinned once, with its probe kept as a slow row;
  - the S7 label row was filed (P4).

  Closed: `step-import-adopts-a-smooth-join-without-the-must-carry-rule`.
- 2026-11-18 — **`void-shells` merged (PR 7077).** Single FULL review by Opus 5.5, no draw under rule 12, so no model-compare row. The fix pass covered:
  - the census goldens re-blessed at every ε;
  - the bound law restated for voids;
  - OCCT-written hollow fixtures;
  - unreversed-void mutant rows;
  - stale narration and docs, the exhaustive solid keyword, and the S5 helper row filed.

  The class it exposed (a shared-fixture-list diff skips the slow rows that iterate the list) is filed on GREEN as `a-diff-to-a-shared-fixture-list-skips-the-slow-rows-that-iterate-it`. Closed: `step-export-refuses-every-hollow-body`.
- 2026-11-18 — **Sitting handed back; track `ready`.** P0 done (PR 7066), and four of the five P1s done (7067, 7077, 7081). The fifth, the entity-ids row, is the held design fork: two of three first reports are in, and the third waits on the Fable reset (2026-11-21) or on Ev ruling that the outage rule covers forks. It is asked in chat, and its state is on the item. Filed this sitting: `step-import-surface-sig-signs-every-approx-surface-with-one-tag` (P3; one fork answer deletes its subject); GREEN's `a-diff-to-a-shared-fixture-list-skips-the-slow-rows-that-iterate-it`; the S5/S7 rows from the reviews. Process: model-compare rule 12 (Fable outage) landed at Ev's request (PR 7070).
- 2026-11-22 — **Fork ruled (PR 7331, row 297): an imported body's surface records follow the file.** The Fable designer ran on 2026-11-22, once the limit had reset. Three rounds:
  - first reports: A to close as superseded; B and C to records-by-reference;
  - round 1: A moved to B and C;
  - rounds 2 and 3: Ev's concern "imported files can reach states that native files cannot", answered no.

  Two probes: a native union leaves one record worn both ways in a solid; a native π revolve leaves non-maximal caps that no boolean takes. Ev approved. `step-import-discards-the-entity-ids-that-are-its-identity-channel` is now that unit (P1, H): records keyed per shell from the file's references, `surface_sig` deleted, export writing one entity per key, and pins per sharing pattern against native twins. `[import]` gains "Records follow the file". ORIGIN's `axis-source-lowered-bytes-carry-no-minter-namespace` closed as moot.

  Filed from the probes (PR 7343): `an-imported-union-ships-coplanar-same-record-neighbours-no-boolean-takes` (P2, design); LATHE's `a-u-profile-touching-the-axis-twice-panics-the-half-revolve` (P1); LATHE's half-revolve row re-measured. Relaxation recorded: B read the item's summary of the split before its first report.
- 2026-11-22 — **Sitting resumed for the ruled unit; track `active`.** `export/import-records` implements `step-import-discards-the-entity-ids-that-are-its-identity-channel` as ruled on PR 7331: letter H; **dual review** (it replaces the importer's identity decision at six readers and the exporter's surface emission, and a wrong record is silent wrong geometry), so a concurrent Opus + Fable pair on one frozen head. `step-import-surface-sig-signs-every-approx-surface-with-one-tag` rides with it.
- 2026-11-22 — **`import-records` at review.** PR 7361 went green on `ef96928`. The dual review (letter H, a concurrent Fable and Opus pair) was dispatched on that frozen head at 06:23 UTC. **Friction:** the lane's CI sat queued behind a runner backlog for most of an hour before it started (lane report, around 05:58 UTC). Time queued for a runner counts against neither CI bar, but is a finding in itself.
- 2026-11-22 — **`import-records` dual review adjudicated** (PR 7361, letter H; R1 and R2 concurrent on `ef96928`). Both returned APPROVE-WITH-FIXES with no MAJOR. Both ran a base-vs-head corpus differential, byte-identical across 114 files × ε_in × ambient ε.
  - **Bilateral:** the knot-split memo is path-dependent (one sub-patch, two records, silently; probed); `composed_die.step`'s regeneration absorbed a drift already on main (the slow golden is red at the merge base); claim 7 (the shell scope) holds but is unpinned.
  - **R1 only:** the memo and no-in-place-narrowing are unpinned (two mutants stay green); stale bitwise prose in `lib.rs` and `freecad.rs`; no golden-ledger entry; the pinch arm can't go red.
  - **R2 only:** the pins compare multisets, not partitions; a possible `one_record` split of one entity's wearers (unsure); DESIGN's paragraph omits minted records.

  All taken into the fix pass, plus a selection of style items; the refusal-lane deviation is fixed or scheduled.
- 2026-11-22 — **`import-records` merged (PR 7361).** Dual review (letter H, R1 and R2 concurrent, both APPROVE-WITH-FIXES, no MAJOR, no tally candidate after blind coding), then a fix pass. Its model-compare row is `docs/model-compare-log/rows/PR-7361.md`. Closed: `step-import-discards-the-entity-ids-that-are-its-identity-channel` and `step-import-surface-sig-signs-every-approx-surface-with-one-tag`. The duplicate-spline refusal's recovery lane is cited to an open row. `nist_ftc_09`'s refusals at snap are main's own red (`work/germ/main-red-axis-normal-snap-refuses-nist-ftc-09.md`).
- 2026-11-22 — **Sitting handed back; track `ready`.** This sitting's P0 and P1 rows are all closed. LATHE carries the U-profile panic (P1) that came out of the fork's probes.
- 2026-11-23 — (CIW) `step-import`'s `perf12_census_goldens` header now points at `editor-core`'s `perf12_census_bvh_diff`, since the editor-core census golden it cited is deleted (PR `ciw: digest and count goldens narrowed...`). The step-import golden is unchanged.
- 2026-12-05 — **Sitting picked up; track `active`** (one orchestrator holds EXPORT and IMPORTGATE). Closed `main-red-one-record-folds-the-face-sense-by-hand`: CIW fixed it on 11-23. The 12-05 nightly's census red names two sites in sweep and topo, not step-import. The one other red on this ground in that nightly, `spiric_roundtrip::a_spiric_rim_exports_as_a_spline_and_reimports_at_its_volume` (the native cavity's spiric faces come back `Pcurve Unminted`), already has a row: `work/walks/main-red-the-finish-completes-merge-reds-the-spiric-reimport-and-the-seam-split-census.md`. With no other P0 or P1 row, EXPORT has nothing left for this sitting.
- 2026-12-05 — **Sitting handed back; track `ready`.** No P0 or P1 row remains. The P2s are next: the one-segment loft, the pinch half's shared point, the off-iso line, and dm1's rational-patch flux.
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) Pins on this ground moved with the curved mesh lane's retirement: `crates/step-import/tests/poleguard.rs` with `fixtures/poleguard/gen_poleguard.py` carry the counts the chart lane gives. `wrap_tip_review_witnesses.rs` (its pole-graze row was re-pinned on main by PR 8725), `split_iso_side.rs` and `tier_gate.rs` changed in comments only.
- 2026-12-07 — (TESSLANE orchestrator, PR 8686) `mesh::sizing::MAX_ANGULAR_STEP` (π/4, applied inside the step functions) is gone: the angular cap is `MAX_ANGULAR_TURNS`, 9/64 of a turn (9π/32), applied once in `sizing::turn_step`, and `spiric_step` returns its theorem's step uncapped. `spiric-step-spline-bound-is-second-order` cites the old name and value ("`MAX_ANGULAR_STEP = π/4` does not clip it"). Not edited by this PR.
- 2026-12-09 — (EMBEDSMOOTH, lane `embedsmooth/spline-image`, PR 8822) `crates/step-import/tests/an_off_iso_line_on_a_spline_wall_imports_its_general_row.rs`'s `the_tetrahedron_imports_and_its_diagonal_takes_a_general_row` now also asks the at-rest gate (`topo::clearance::embedded`, band `Band::linear(Tol::witness())`, default depth, 65 536 pairs) and asserts `Embedded`: a spline face's general row is read by its enclosures and a spline chart's iso line corner is read. A change on this ground that moves that body may now red the row at the gate, not only at its earlier asserts.
- 2026-12-10 — (EMBEDSMOOTH, lane `embedsmooth/iso-mint`, PR 8898) `crates/step-import/src/build.rs`: `spline_pair` now states a plane × spline-wall section that `topo::plane_wall_level_row` (`level_row`) answers as the wall's iso (`Description::Iso` with an `IsoMap`, carrier the wall's uncut row or column, `level_iso`), before the straight-section recognition; a straight row still takes the line. Every plane × wall rim on a patch boundary and every seam on a level row now arrives as the wall's iso (`EdgeDescription::Chart`), not a cut `Intersection`. Re-pinned on this ground: `recognize_pins::the_integral_mixed_body_imports_first_class_with_a_charted_seam` (the one-ULP restated seam is the wall's iso like our own bytes'; its ε-fine refusal arm was unreachable, under the coordinate floor, and is removed), `placed_m7_8_instance` (the class counts chart-stated rims; the cap offset goes through SHELL's `replace_face` restatement), and `a_foreign_carrier_splits_at_each_c0_knot`'s c_prism row now asks the at-rest gate (`Embedded`) and that every half-edge is an `IsoLine`.
- 2026-12-24 — (OVOID, PR 10328 `ovoid/spheroid-kind`) **Notice, no behaviour change for a surface that exists today:** `Surface::Spheroid` is a surface kind that nothing builds outside tests. the writer refuses it as `StepExportError::UnsupportedSurface`.
- 2026-12-24 — (LATHE, PR 10460 `lathe/elliptic-cylinder`) **Notice, no behaviour change for a surface that exists today:** `Surface::EllipticCylinder` is a surface kind that STEP import alone builds, from a conic's `SURFACE_OF_LINEAR_EXTRUSION`; the extrusion will. The writer writes it as an ELLIPSE swept along a VECTOR.
- 2026-12-24 — (NEWVERBS orchestrator) Threads are coming as fitted walls
  that carry a screw (`crates/sweep/README.md` `[sweep.screw]`). A STEP file
  gets the fitted surface with its bound stated. Whether an export may leave
  threads out is part of `a-thread-may-be-written-without-its-geometry`,
  which is open.
- 2026-12-26 — **Sitting picked up; track `active`.** Two P1 rows, both started at once:
  - `spiric-step-spline-bound-is-second-order`, on `export/spiric-fourth-order`. Tier: **single, full** — one certified bound with one caller, which takes more than reading to believe. The item's old note that this is an `[ev]` question "only if the export is ever wanted at the kernel's own ε" is settled: the design page promises it and marks it *Not yet*.
  - `a-document-cannot-hold-an-imported-body` is a design fork, and is with two designers. The draw is on `analysis/design-fork/imported-body-in-a-document`.

  Beside them, `export/easy-stl` and `export/easy-step` carry seven small P3 and P4 rows. Tier: **my own read**, or a single style review where a change proves more than mechanical. `stl-writes-a-solid-for-a-mesh-with-no-triangles` is decided as a typed refusal ([loud-failure]); the alternative was to document that an empty mesh writes an empty file.
- 2026-12-26 — **The imported-body fork is with Ev (PR 11360).** Two designers, two rounds, and they agree. Its means are chosen on the row, `a-document-cannot-hold-an-imported-body`. The one that the designers left to me is a name's scope: an id minted by the edit, because then one name on two cells cannot be written; the file's hash was the alternative, and would restore the old names when an old file is put back. The row waits for the answer before any of it is built.
- 2026-12-26 — **Ev approved the imported-body design (PR 11360), both questions.** The first unit is two PRs on one lane: the importer's table of what states each cell (`an-imported-cell-does-not-say-which-entity-of-the-file-states-it`, single and full), and then the node (`a-document-cannot-hold-an-imported-body`, dual, letter H). The STL rows merged as PR 11367 on my own read.
- 2026-12-26 — **The STEP rows merged as PR 11428 on my own read, and the elbow's fixture as PR 11508** (PR 10790's frame step had moved its last digits, and they are as near the exact elbow as before). Closure is red on PR 11508 with main's own viewer row, `main-red-closure-yml-is-red-after-pr-11449-merged`.
- 2026-12-26 — **The spiric's bound (PR 11425): one full review, approve with fixes, and I read the fix pass.** The review compared 2138 fits with extended-precision truth and none was above its bound. What it changed: a row that goes red when the sixth derivative is read at a point instead of over the cell (nothing did), the certificate's slack far from the origin stated and filed, and the derivative now comes from `carrier_net`'s expansion, not from a third one. A class to look for in the next certificate: an enclosure over a range that every test's fixture happens to peak at the middle of.
- 2026-12-26 — **PR 11425 merged: a spiric exports at the kernel's own ε, and the row is closed.** Its last run was red for two reasons that were main's: the elbow fixture, since repaired, and two `step-import` tests from today over the gate's time bar, which are now in the slow set. What is left at P1 is the imported body: the importer's table is in review (PR 11553), and the document node is being built on it.
- 2026-12-26 — **PR 11553's full review: changes asked, one MAJOR.** An edge that import divides and joins again answered as its pieces, and so named a neighbour's face. The ruling: an answer is what the cell is, in one canonical form, so pieces that meet again are one piece, and all of an edge's pieces are the edge. The alternative was to keep the pieces and document it, which goes against names README N1. Nothing newly refuses over 221 files compared with the merge base. A class to look for: a judge in a test that checks that each thing in an answer is right, and not that the answer holds all of them.

**2026-12-26 — PR 11553 is merged** (`d8bd816c2f49`): every cell of an
imported body says what it is of the file. The fix pass took all of the
review's findings, and I read it whole. Merged with the viewer's build job
still running: the viewer names none of the changed types. Next is the
document's node (`export/import-node`), dual, letter H.
- 2026-12-26 — (OVOID, `ovoid/spheroid-step`) **A spheroid face writes exact STEP**, as a `SURFACE_OF_REVOLUTION` over its half meridian, one rational cubic B-spline span (`Writer::spheroid_surface` in `crates/step-export/src/writer.rs`), and no longer refuses as `StepExportError::UnsupportedSurface`. A cavity walled by a spheroid still refuses, as `ShellUnclassified`, until such a face has a volume (`a-spheroid-face-measures-its-closed-form-volume-and-area`). The crate's docs say why no `ELLIPSE` is written. Three fixtures join `tests/fixtures` outside `fixture_corpus`, since the at-rest gate does not read a spheroid yet.

- 2026-12-26 — (CURVE orchestrator) PR 11604, in review, touches ground of this program: an oblique end face and the section of two equal cylinders hold a point of their arc and not a far centre, `geom_brep::TiltedSection` is the one mint of a plane's tilted section of a cylinder, and clippy disallows `Curve3::ellipse` and `Ellipse::new` in production. The parameter's zero of those ellipses moves to the anchor.

- 2026-12-26 — **From IMPORTGATE:** `a-spindle-sheet-exports-as-degenerate-toroidal-surface` stops 77 bodies of a round-trip survey, a pointed dome the smallest, more than any other cause. I propose P0 for it, and leave the band to you. Its import twin on EXCH is now P0. (IMPORTGATE, survey lane)

## 2027-01-02: PR 11679's two reviews, and what the fix pass does

- Both reviews of the import node came back approve-with-fixes, on one
  frozen head. The behaviour held in about 900 reads. The tests did not:
  of 16 and 20 planted faults, 15 and 12 passed the tests that hold an
  import, because every fixture is a file whose cells are all stated
  whole.
- **A class worth knowing**: where a type is mirrored so that a saved
  spelling cannot move, the compiler catches a missing variant and
  nothing catches a wrong one. Such a seam owes a test that writes the
  spelling out, cell by cell.
- The reviews differed once. One held that leaving the cell or the file
  id out of the content key changes nothing; the other showed a stale
  body and stale names, given a prior evaluation. The second is right.
- The fix pass works from one list. It settles the saved form of a
  cell's placement now, since that is file data.
- `the-viewer-cannot-place-a-step-file` stays P1: reading another tool's
  file is interop and not authoring.

## 2027-01-02: PR 11679's fixes read, and the file's saved form

- The fix pass is read and approved. Each planted fault now reds a named
  test, apart from two that change nothing: the file's hash and the
  written uncertainty in the node's key, which the file id and the slot
  cover.
- **An imported file will be held as a font's file is**: named by its
  hash, its bytes once. `[import.document]` asks for that already, so it
  is no design question. It is a unit of its own, stacked on PR 11679
  (`export/import-file-by-hash`), because that PR is reviewed and every
  week of main costs it a hard merge. The alternative was to grow PR 11679
  so that no pin moves later; no document is saved yet outside this
  repository, so nothing is owed. Tier: single, full.
- EXPORT takes the store row from VERSIONS with it.
