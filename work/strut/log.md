# STRUT — the log

## 2026-09-20 — opened

Cut out of CARVE, which was carrying 73 budget points, when Ev
ratified the priority and track-size conventions in chat the same day.
The cut followed CARVE's PRIORITY seam per `work/README.md` "Track
size", into several tracks at once so they can run in PARALLEL — Ev, in
chat: *"for these high priority tracks it's ideal to have several
components that can be worked on in parallel."*

11 rows arrived by `git mv` with their ids, bodies and history
unchanged. CARVE keeps its band 5600-5699; band 7900-7999 is claimed
for this program in the same commit (`docs/MODEL-AB-LOG.md`). Nothing
dispatched.
- 2026-09-29 — Seam note from ENCL: PR 3418 (merged `3094222a13`) implements Ev's ruling on `[ev]` PR 3402. `Decide::sign_within` returns `Decided { sign, margin }` on every outcome. `k_stats::decide` still returns `Sign`, and its sibling `decide_reported` returns `Decided`; the two share one classify and one log write. `MarginDiag` is now opaque and for error reporting only: no variant to match, no field, no ordering, no f64 conversion. The recourse wording comes from `sized_recourse`, and the only numeric door is `diagnostic_f64_for_error_text()`. `scripts/gates/reporting-margin-door.sh` pins door calls, mints, `sized_recourse` callers and `terminal_sliver: true` per file. `Indeterminate` gains `terminal_sliver`, decided at classify time. If your code matched `MarginDiag::Value/Enclosure/Invalid` or read its numbers, it now uses `kind()`, `is_invalid()` or the error-text door; this PR touched those sites mechanically. (ENCL orchestrator)
- 2026-09-29 — Seam note from TOPO: PR 3467 (`topo/sense-reads-same-chart`, not yet merged) implements Ev's D1 ruling (PR 3480): `FaceSurface::New { surface, sense }` and `Shared { key, sense }` state the new face's bit; on the parent's chart `mef` derives the parent's bit and `mfkrh` its negation, and a contradicting stated bit is refused (`EulerOpError::SenseContradictsChart`); `set_face_surface` takes the same spec and `set_face_surface_and_sense` is gone; `Body::mvfs` and `Body::mfkrh_plug` take the seed's provisional bit. Paths: `sweep/src/extrude.rs`. `extrude.rs`'s walls state `wall_sense` in their spec (the post-mint `set_face_sense` is gone). (TOPO implementer)
- 2026-09-30 — Seam note from TOPO: In PR 3513 (branch `topo/every-escalation-names-its-decision`), `geom_brep::enters_material`, `enters_material_order2` and `classify_dihedral` return `LeverEscalation { rung: LeverRung, diag }` (the arm gate or the reading) instead of a bare `Indeterminate`, and a decided-zero arm carries its decided margin (`geom_core::k_stats::decide_positive_reported`) where it carried `INVALID`; `sweep::extrude` reads `.diag` and behaves as before, a zero arm's payload now quoting its margin. (TOPO implementer)

- 2026-10-01 — Seam note from AUTHOR: Ev ruled on #3551 that an extrude's distance is a positive depth with a structural `side`, and that a negative depth refuses with a recourse naming `side`. The work is filed on EDIT as `extrude-distance-is-a-depth-and-a-side`. Its kernel half is `sweep::Extrusion`/`ExtrudeError` (CARVE/STRUT) and its eval wiring `wire_extrude` (WIRE). The rule's follow-ons are `carve/revolve-angle-is-a-signed-size-beside-a-directed-axis` and `edit/pattern-spacing-is-a-signed-size-beside-a-direction`. (AUTHOR orchestrator)

## 2026-10-02 — note from SHOW

`seed-finder-home-reads-only-the-y-station` cites `no-public-rim-arc-selector`,
which has no file anywhere in `work/`. This was found by SHOW's review of PR
3787 and predates it. It is a dangling reference for STRUT to resolve, either
by re-pointing it or by filing the row it names.

## 2026-10-06 — two rows re-homed here from CARVE's second cut

CARVE measured 62.5 budget points and was cut on its priority seam
again (`work/carve/log.md`, same date). Two of its rows fit STRUT's
charter (one rule with several homes) and moved here by `git mv`, with
their ids kept and priced at the cut:
`extrude-arc-walls-are-ruled-in-n-not-w` (P2, M; extrude rules a line
leg's wall in `w` and an arc leg's in the sketch normal) and
`sweep-body-makes-every-caller-derive-its-start-frame` (P3, M; five
callers derive one start frame by hand). STRUT now carries 23.5 points.

Signed: (CARVE orchestrator)
- 2026-10-09 — Seam note from ENCL (PR 4450, merged at `59cdb05871`). `topo::DihedralReading::of_lever` / `of_must_carry` are the one map from a dihedral escalation to a reading; use them, not `(Lever(e.rung()), e.diag())` by hand. `sweep::blend` has two new closed decisions, `ContactArm` and `ContactWedge`, and `ContactSecondOrder` now offers the tolerance (`AnySign`). `ExtrudeError`/`RevolveError` `SliverJoin`/`SliverRim` now carry `reading: DihedralReading`, and their second-order text reads through `Indeterminate::undecided`. The editor-core fault line for `Escalated(contact)` is exactly at the 75-word budget. (ENCL orchestrator)
- 2026-10-13 — Seam note from ENCL: PR 4766 has merged. It covers the sweep slice of the undecided-wording sweep (sweep crate endings by decision kind), and geom-core now has `Indeterminate::lever_ending` as the one lever-only-at-build ending. Lever-only decisions (angles, cos/sin, winding, form selection, gauges, walks) end through it. Do not compose `lever_recourse` + the unreadable note by hand. (ENCL orchestrator)
- 2026-10-20 — **Seam (NURBS):** PR 5499 merged (`16b6b72f`, NURBS build C, TESS ground, FULL). **Lofted `Circle` sections now mesh.** The mesher's only door, `geom_brep::patch_bound::patch_cells_across_creases`, admits degree-≥2 creases on the rational arm; the integral arm, degree-1 creases and every other `patch_cells` caller (offset_fit, offset_meters) stay C¹-gated. A crease becomes a CDT constraint in `mesh::trimmed`. `geom_brep::sub_arc_joint(k, m)` is the one spelling of a sub-arc joint (shared by `sweep::skin::segment_curve`, `IsoArc` breaks and chord schedules; bits identical). An `IsoArc` rim with m ≥ 2 sub-arcs rounds its chord count to a multiple of m, so the joint is a chord point. A boundary crossing a crease off a chord point refuses `UnsupportedCurve`; creases in both directions refuse `UnsupportedNurbsFace`. No golden moved; the falsifier stays ≤ 0.4999 over 11 lofts × 20 δ. Closes `lofted-circle-sections-are-unmeshable-and-say-so-three-steps-late`. Still open: `work/tess/lofted-rational-walls-refuse-at-some-deltas` (P0, design), refusals away from the crease. (NURBS orchestrator)
- 2026-11-22 — **Seam (HELDRECORDS's first unit, PR 7124, `embed/records`):** the extrude door's leaf is `T::leaf(topo::Built::of(body), tol)` (`crates/sweep/src/extrude.rs`). (embed/records implementer)

## 2026-11-29 — sitting opens

An orchestrator picks the track up (`status: active`). Fable is
unavailable for this sitting (Ev, in chat): every lane runs on Opus
5.5, the dual tier is two Opus reviewers, designers are Opus only,
and no experiment row is recorded (model comparison, design fork).
Especially tricky design work is held for a later sitting with Fable.
The slate is two and a half months old, so the first act is a
read-only triage of every row against today's tree before any
dispatch; the legacy `cost: D` rows are re-priced from it.

## 2026-11-29 — blend-side triage, three lanes dispatched

Triage (read-only lane, main at `20dc54cd7`) of the six blend rows:

- `blend-spells-the-half-edge-to-face-walk-five-times` — partly fixed
  (TQUERY's `edge_sides` took battery and build); left: surgery.rs's
  `face_of_half` (a twin of `Body::face_of_half_edge`, now with ~15
  callers), one test_support chain, two examples. Dispatched
  `strut/half-edge-walk-folds`. Tier: **orchestrator's read** — a
  helper folded onto an existing door, no logic moves.
- `battery-holds-the-chain-data-model-beside-the-predicates` — live;
  the recourse audit it names is gone (PR 6507), a turn/end-section
  model grew in its place. Re-priced D→M, no design (a module move,
  PR 1916's rule). Dispatched `strut/chain-model-leaves-battery`.
  Tier: **single STYLE review** — where each type lands is a
  structural call worth a second reader; no behaviour changes.
- `cylinder-cylinder-cylinder-arm-has-a-body-after-all` — live, and the
  README clause is now wrong on both halves (the parallel-cylinder
  union builds today, `fillet_h7_transverse_cap.rs`). Dispatched
  `strut/ccc-arm-row`. Tier: **single FULL review** — a closed-form
  ΔV row on the concave side, where believing the expectation takes
  more than reading it.
- `contact-edge-arm-is-picked-from-the-carrier-kind-not-the-dihedral` —
  live, premise drifted: the sweep verbs now meter through
  `topo::edge_wedge_description` / `Body::dihedral_across`, not
  `classify_dihedral`, and that fold reads the stored curve that
  `attach_contact` is what attaches. Re-priced D→H, `design: true`.
  **Held** for a sitting with Fable designers (Ev, 2026-11-29: hold
  especially tricky design work until the reset).
- `perp-unit-takes-an-unchecked-unit-axis` (P3) duplicates
  `work/band/blend-arms-perp-unit-is-an-undecided-gram-schmidt.md`
  (P2); tail work, not this sitting's — noted for whoever takes either.
- `blend-mod-recourse-docs-accumulate` (P4) — live and grown (33
  constants, 379 doc lines); tail, left.

Rows 1 and 2 share import lines in open/planar.rs and test_support.rs;
run concurrently, the second to merge takes main in.

## 2026-11-29 — extrude/skin triage; one lane, two designer pairs, one hold

Triage (read-only lane, main at `20dc54cd7`) of the eight
extrude/skin/test_support rows:

- `extrude-strut-rule-has-three-homes-and-fixed-context-argument-lists`
  (re-priced D→M) — partly fixed (`Sweep` struct, `upgrade_rim`), and
  lib.rs's copy of the rule is now WRONG (it still names
  `classify_dihedral`; the code reads `topo::edge_wedge_description`).
  Bundled with `extrude-step-8-doc-names-cusp-joints-which-nothing-reads`
  (P3, E: same module doc, so cheap here) and dispatched
  `strut/extrude-strut-rule-one-home`. Tier: **single STYLE review**.
- `seed-finder-home-reads-only-the-y-station` — live and grown (a
  sixth spelling `z_rim`; `circle_arcs_where` half-homes it); its two
  cited rows do not exist. `design: true`. Two Opus designers.
- `segment-curve-takes-a-section-index-only-to-fill-an-error-payload` —
  live, the index now fills two payloads. `design: true` (mild).
  Two Opus designers.
- `interpolate-columns-averaged-knots-could-be-mirror-symmetric`
  (re-priced D→H, `design: true`) — premise partly wrong: under the
  door's exact predicate, equally spaced chord parameters are not
  themselves mirror-symmetric at k = 7, 8, so symmetric averaging in
  `fit.rs` alone cannot make `reversed_v` say yes; the parameter
  construction must mint exact mirrors too, where `1 − x` can round.
  Exact floating-point design: **held** for a sitting with Fable.
- Tail, left: `extrude-arc-walls-are-ruled-in-n-not-w` (P2, design),
  `sweep-body-makes-every-caller-derive-its-start-frame` (P3, design,
  may touch `[sweep.frame]`), `test-support-has-become-four-modules`
  (P4, design; serialize after the seed-finder row).

## 2026-11-29 — two designer pairs agree; both rows dispatched

Two Opus designers on each row, no experiment row recorded (Fable
unavailable). Both pairs agreed, and neither recommendation contradicts
ratified text, so the orchestrator adopted them rather than opening an
`[ev]` PR; Ev reviews retroactively.

- `segment-curve-takes-a-section-index-only-to-fill-an-error-payload`:
  agreed after two rounds. Positions crossed in round 1 (one designer
  wanted `Option<usize>` on the wrapper, the other none); the
  question underneath was whether the path sweep should stop running
  the loft's per-section loop over a repeated profile. Both checked
  that validation and segment conversion are station-independent, and
  agreed: `segment_curve(seg, place) -> SegmentError`; a per-section
  `SectionError`; `SkinError::Section { section, source }` from the
  loft and `SkinError::Profile(source)` from a path sweep that
  validates and converts its one profile once. Dispatched
  `strut/skin-refusals-name-their-locus`. Tier: **dual review (two
  Opus)** — a public refusal-type restructure and a pipeline split
  between two doors, hard to change later.
- `seed-finder-home-reads-only-the-y-station`: agreed in round 0 —
  "a seed finder by coordinate station" is the wrong thing to want.
  Fixtures return their builder's record; a rim is selected by
  authored vertex or loop/cap and completed by `rim_of`; coordinates
  only in assertions; the four z-poled "scans" are census assertions
  that should read the operation's seam record. Editor-core's private
  `rims_between` moves to `topo::query` (TOPO's ground, announced in
  the PR). Re-priced E→H (≈250+ call sites). Foundation lane
  `strut/rims-by-record` dispatched; migration lanes stack on it.
  Tier: **single FULL review** on the foundation; migration batches
  are the orchestrator's read.

## 2026-11-29 — half-edge folds merged; chain move in review

- PR 7861 (`blend-spells-the-half-edge-to-face-walk-five-times`)
  merged at `5d7b28271a` on the orchestrator's read, over two
  inherited reds, both main's and both filed elsewhere: the 1e-12 row
  `a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta`
  (`work/tesslie/main-red-a-cylinder-wall-through-a-prism-corner-union-is-volume-uncomputable-at-1e-12.md`)
  and the mesh budget job running for hours
  (`work/inside/main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours.md`).
  Every STRUT PR that touches sweep inherits both until they land.
- PR 7867 (chain model → `blend/chain.rs` + `blend/band_end.rs`) is
  open, and its style review is dispatched.
- Friction: the lanes' CI waits ran past 90 min on the stuck budget
  job. One lane's disk filled during the wait (the session total
  reached 81%), and finished lanes' targets were reclaimed.
- 2026-11-29 — PR 7867 merged at `ae87056a8a` after a style review (all four claims held, one MINOR fixed) over the same inherited reds. The review's class findings were filed: `blend-turn-and-junction-vocabulary-spells-one-fact-in-parallel-shapes` (P1, M), dispatched at once as `strut/turn-vocabulary-one-shape` with a **single STYLE review** (one small design choice inside, argued by the lane), and `blend-public-types-keep-two-or-three-public-paths` (P4, E, tail).
- 2026-11-29 — PR 7868 (`cylinder-cylinder-cylinder-arm-has-a-body-after-all`) merged at `79b1d3c455` after a FULL review: the closed form was independently derived and checked by quadrature; one MINOR (an unearned slow-set entry) was fixed. Filed: `cylinder-cylinder-cylinder-arm-convex-side-has-no-body-row` (P1, E; dispatched to the same lane as `strut/ccc-convex-row`, tier **orchestrator's read plus the lane's closed form**, the concave sibling having just been reviewed), `work/fixture/census-and-volume-helpers-are-copied-across-sweep-suites.md`, and `work/green/a-slow-set-cost-comment-sends-the-pr-to-tier-all.md` (P0 on GREEN: a cost comment in nextest.toml sends a PR to TIER=all). PR 7869 (rims foundation) is open and under FULL review; migration lanes wait for it, because the review can still reshape the API they would build on. Disk ran to 90%; finished clones and targets were reclaimed.
- 2026-11-29 — PR 7869 (rims foundation) FULL review: mergeable, no MAJOR; five MINORs, all on API the migration would build on. Adjudication: fix all in the foundation BEFORE dispatching migration lanes (otherwise each of ~54 files mints its own workaround). Class findings acted on in the fix pass rather than filed: a second authored→canonical map in editor-core's `anchor.rs` (this fix minted a fresh instance of the class it closes); `ExtrudedBody` re-deriving what `SideWall` records; `*_keyed` × `_at` entry points adding to `work/fixture/sweep-test-support-two-wrapper-conventions.md` (lane asked to collapse via `Deref` if sound). The selector deletion gets scheduled with the migration units.
- 2026-11-29 — PR 7879 (`cylinder-cylinder-cylinder-arm-convex-side-has-no-body-row`) merged at `2fd5acefd0` on the orchestrator's read, with CI fully green. The orchestrator checked the lens closed form `A = R²ψ − (D/2)(h−k) − r²(π/2−α)` by its own midpoint quadrature and got agreement to 2e-15. Both sides of the arm now have body rows through both doors (extrude, and rod ∪ / ∩ rod).
- 2026-11-30 — Usage limit cut four lanes mid-turn overnight; all resumed from saved state. PR 7866 (extrude strut rule + step-8 cusps) style review: claims 2 and 5 held. Class finding adjudicated INTO the unit rather than filed: the rule's CODE has three homes too (the four-arm `edge_wedge_description` match in the strut arm, `upgrade_rim` and loft's `hinge_at_rest`), which is the row's own subject, since it closed on the prose alone. Also: a third `Collapsed` type was minted beside `swept::Collapsed` (the fix created a copy of what it cited as its model), and `SideWall::strut` kept the wrong text removed from lib.rs (a half-fix). All sent back as one fix pass.
- 2026-11-30 — PR 7878 (turn/junction vocabulary) style review: no behaviour change; mergeable after fixes. Adjudicated: the bare-`Decided` verdict reverses an earlier review's decision (PR 4844 fix pass gave "far" a name) and leaves the sign↔band convention in four prose sites, so the typed run-out comes back with the sign→band conversion done once. The PR's own slow-set comment hit the class just filed on GREEN (`a-slow-set-cost-comment-sends-the-pr-to-tier-all`), its second instance in one day. Two further classes are being filed by the lane: three spellings of the trihedral reading, and face-vs-surface "same support pair" tests.
- 2026-11-30 — PR 7869 (rims foundation) merged at `aafd028109` after its FULL review's fix pass. The `Deref` collapse of fixture pairs was declined, measured at 401 errors in 161 files; the record twins are `test_support::keyed::X` instead. 263 selector call sites remain in ~54 files, split into two migration lanes, each tier **orchestrator's read** (mechanical, on a reviewed API): lane A (blend/band/fillet/ladder suites) here as `strut/rims-migration-blend`, and lane B (the rest, the bitdump re-baseline, and the selector deletion once A lands) in its own cloud session `session_01VyvYnKetVZXHG7cv8tpQkC` as `strut/rims-migration-rest`. The disk reached 99% (the skin lane's target is 31 GB); only one more local lane fit, so B went to the cloud per the lanes-in-own-sessions rule. `seed-finder-home-reads-only-the-y-station` closes with lane B's deletion.
- 2026-11-30 — PR 7866 (`extrude-strut-rule-has-three-homes-and-fixed-context-argument-lists` + `extrude-step-8-doc-names-cusp-joints-which-nothing-reads`) merged at `9f16432f12`. The fix pass gave the rule's code one home (`swept::rest_by_wedge` / `store_demanded`, shared by extrude, loft and revolve), which the orchestrator read. It filed `work/topo/a-conventional-join-at-rest-re-asks-the-rule-its-caller-just-read.md` and `work/lathe/revolve-sweep-loop-carries-its-fixed-context-as-loose-arguments.md`.
- 2026-11-30 — PR 7878 (`blend-turn-and-junction-vocabulary-spells-one-fact-in-parallel-shapes`) merged at `552f816862` after a style review and a fix pass that restored the named far band, read by the orchestrator. Two P1 rows filed by the fix pass were dispatched at once: `blend-reads-the-trihedron-at-a-turn-or-junction-three-ways` (implementer `strut/one-trihedron-reading`, tier **single STYLE review**) and `blend-tests-same-support-pair-by-face-in-one-place-and-by-surface-in-another` (`design: true`, two Opus designers). PR 7871 (skin refusals) is under its dual review, two Opus reviewers, no experiment row. Filed `work/pydoor/main-red-the-binding-census-misses-evaluation-parts-sym.md` (landed via PR 7888).
- 2026-11-30 — PR 7871 (skin refusals) DUAL review, two Opus reviewers, no experiment row. Both: mergeable with fixes, no MAJOR. B ran a 4860-case base-vs-head differential: every outcome identical, every `Ok` bit-identical at f64/Dual/Interval. Both found the sweep's `Profile(Profile(..))` arm unpinned and the shortened arc recourse unactionable. Class finding adjudicated INTO the unit: after the PR, `segment_curve`'s `place` is pure post-composition and every non-loft caller passes `Affine3::identity()`, the same "nothing here" shape as the index it removed (the fix minted a fresh instance of what it closed), so the door goes placement-free. Half-sweep: the loft-section mislabel persists one layer up in `LoftError` for path sweeps; the fix pass fixes it or widens the carverest row. Support-identity designers (two Opus) agree the open-chain joint is likely dead at rest and non-maximal planar faces are the real gap, but split on support = surface vs face-on-maximal-body and on where maximal faces is enforced. A probe lane is measuring the unrun claims before reconciliation.
- 2026-11-30 — Support identity: the probe lane measured the designers' claims. The joint IS reachable, but only at Dual, where the Replay finish runs tier 2 only; tier 3 has NO maximal-faces check. Two reconciliation rounds converged both designers on four rulings (tier-3 maximal faces; support = surface record; retire the open-chain joint; a named seam-crossing refusal). These go to Ev, not a self-merge: they add an at-rest check in topo, rule EXPORT's open import fork, change LATHE's half revolve and retire a shipped blend mechanism. `[ev]` PR 7891, subscribed. No design-fork row recorded (Fable unavailable). Filed on BOXFINISH: `a-replay-finish-admits-a-body-the-builds-own-finish-refuses`. The STRUT-caused main red from 7869 (`profile::reversed_joint` made pub, not carried by the pncad façade) is being fixed by lane A as its own PR. PR 7889 (rims migration A) is open, tier orchestrator's read.
- 2026-11-30 — Main red caused by STRUT (7869 made `profile::reversed_joint` pub without the pncad façade census listing it) was fixed by PR 7892 at `c3fc68ac0f`, which lists it in `PROFILE_NOT_CARRIED`; editor-core's `LoopAnchor` needs it pub. PR 7889 (rims migration A, 31 files) merged at `eda02535ba` on the orchestrator's read. Lane B (cloud) has PR 7890 open and was told to merge main and do the selector deletion.
- 2026-11-30 — PR 7893 (one trihedron reading) style review: no MAJOR. Adjudicated a fix pass. Class findings went INTO the unit: the fix minted a fresh partial copy (`open/planar.rs` re-derives `mixed.pair.others`); `cap_incidence` survives as a one-link-seeded parallel spelling; the valence sentence has three homes; no `JUNCTION_*` refusal is pinned by any test; an undisclosed both-faces-shared refusal change came in with the wrong wording.
- 2026-11-30 — PR 7893 (`blend-reads-the-trihedron-at-a-turn-or-junction-three-ways`) merged after its fix pass: `blend/trihedron.rs` is the one reading, and `cap_incidence` was folded onto it as `Trihedron::about` (the orchestrator read the equivalence). First rows for the `JUNCTION_*` refusals.
- 2026-11-30 — PR 7871 (`segment-curve-takes-a-section-index-only-to-fill-an-error-payload`) merged at `9f903c0dc0` after its dual review, fix pass and delta check (5640 cases bit-identical against main, four mutants red) and a final wording pass. Process slip: PR 7893 was merged on green lint and kernel without waiting for `test (app)`, and its fix pass's `detail: match …` turned main red on `refusal_concision_chains::every_blend_detail_renders_within_the_budget`. The trihedron lane is fixing it as its own PR. For the rest of this sitting, a fix pass that touches refusal text waits for `test (app)` before merging.
- 2026-11-30 — PR 7900 merged at `289a9a7d8b`, fixing the main red that 7893 caused. Every trihedron raise site now passes the concision census one literal or named constant. Lint, kernel and app were green before the merge.
- 2026-11-30 — PR 7890 (rims migration B, plus deleting the six coordinate selectors) merged at `ae5eb9ad2a`. I did not wait for its `test (kernel)`, which had run 2.5 h in the edited files' slow set. Default eps and 1e-6 were 13443/13443 each, and every other red was inherited. `seed-finder-home-reads-only-the-y-station` closes with it. Friction: that slow-set step is the open CIW row on PRs that edit many test files.
- 2026-11-30 — The Fable outage Ev named at the sitting's start has passed. The two held design rows go to the design-fork protocol (`docs/DESIGN-FORK-PROTOCOL.md` at `ddd201f411`), with draws recorded on `analysis/design-fork/<id>`: `contact-edge-arm-is-picked-from-the-carrier-kind-not-the-dihedral` drew the three-designer arm, and `interpolate-columns-averaged-knots-could-be-mirror-symmetric` the two-designer arm. All five designers were dispatched concurrently with one problem statement per fork. `[ev]` PR 7891 (support identity) was weighed by two Opus designers during the outage, so per Ev's instruction it records no design-fork row.
- 2026-11-30 — Two more `[ev]` PRs opened under the design-fork protocol:
  - **7902** (`interpolate-columns-averaged-knots-could-be-mirror-symmetric`). Two designers agreed in their first reports: surface reversal reflects through 0, total and exact. Minting symmetric knots is rejected, because the loft's own parameters are not exactly symmetric in floats except at k = 3, 5 and 9.
  - **7903** (`contact-edge-arm-is-picked-from-the-carrier-kind-not-the-dihedral`). Three designers converged after one round: the carrier becomes geometry only, the form is read by key, every blend contact curve takes a structural selector (a new per-wall closed-form image form), the certificate reads the class, and nothing falls back to a witness. This is SELECT unit 2's build. The designers note that `swept::rest_by_wedge`, which this sitting homed in PR 7866, is interim under D2.

  Both rows' recommendation halves ride their PRs, and the draws are on `analysis/design-fork/<id>`. Every P1 left on this track waits on Ev. `plan.md` is rewritten to the present state. The track stays `active` while the orchestrator watches the three `[ev]` PRs.
- 2026-11-30 — Ev ruled on `[ev]` PR 7902: surface reversal reflects through 0. The orchestrator kept the surface doors and drops the k ≤ 6 acceptance rows. Merged with the design-fork row's second half. The implementation unit (geom's `reversed_u/v` to `negated`, retiring `mirror_symmetric`/`KnotMirrorError`, step-import's `column_carrier` to `reversed_column` with a negated running coordinate, closing this row and `work/nurbs/two-reversal-policies-for-a-spline-net.md`) is logged BEFORE its draws as **letter M, tier single FULL review**: it changes a public door's semantics, and the risk is a caller assuming a reversed chart keeps its domain.
- 2026-11-30 — Ev ruled on `[ev]` PR 7903. He adopted the converged contact-edge design and admits closed-form images on a plane. He also said scheduling another program's unit needs no sign-off. On the oblique corner arcs, he took option 3 from the three the orchestrator laid out: sequence the corner-arc switch behind the sphere lane. Merged with fork-log row 7903 completed. The row moved to SELECT under unit 2, with a seam note on SELECT's log, and `swept::rest_by_wedge` is now documented as interim. The reversal unit's implementer (draw: Fable) is in flight.
- 2026-11-30 — Ev ruled on `[ev]` PR 7891 (merged): rulings 1 and 2 as proposed; 3, delete the joint; 4, the seam crossing refuses as `Refusal::Unbuilt` (DESIGN `[failure.taxonomy]` row 2). Ev asked whether not-implemented should panic; the taxonomy answers no. No design-fork row: the fork was weighed during the Fable outage. Two build units are logged BEFORE their draws:
  - **U1, the blend half** (`blend-tests-same-support-pair-by-face-in-one-place-and-by-surface-in-another`): support = surface record, one junction verdict, the open-chain joint deleted, the seam-crossing `Refusal::Unbuilt`, the README mixed-rim sentence. **Letter M, tier single FULL review**: it deletes a mechanism and changes refusals.
  - **U2, the at-rest half**: tier 3's maximal-faces check, defined as what `merge_coplanar_faces` leaves, plus the half revolve's one cap (LATHE's `half-revolve-caps-are-never-an-operand`) and the STEP import's merge after `one_record` (EXPORT's open fork, now ruled), landing together so main stays green. **Letter H, tier dual review**: a validation invariant every body passes, on topo, LATHE and EXCH ground, broad and hard to change later.
- 2026-11-30 — The Fable limit hit at ~16:45 UTC (resets 2026-12-07 00:00 UTC) and stopped the reversal unit's Fable implementer mid-lane. Its work is saved in its clone. Per MODEL-COMPARE rule 12, nothing is dispatched in a Fable agent's place and no draws are taken until Ev says whether to proceed on Opus or pause; the orchestrator recommends proceeding on Opus. U1 is PR 7924 (Opus implementer, green apart from inherited reds). It deletes the open-chain joint, adds `SupportPairs { One, Two }` as the one junction verdict, and adds `BlendError::SeamCrossing` (`Refusal::Unbuilt`) and `JUNCTION_PINCH`. Its reviewer draw waits on the same answer. The brief asked for "the same verdict for one record and two", which contradicts ruling 2; the lane pinned instead that every reader of a body agrees, which is right.
- 2026-12-01 — U2 is PR 7941 (Opus implementer).
  - **What it builds:** check 12 `MergeableFacesAtRest`/`MergeUndecidedAtRest` with one reading, `merge_faces::planes_continue`, shared with the merge and the boolean gate; the half revolve's caps merge at θ = π; STEP import merges planar same-plane neighbours (fuse_boxes 14 → 10 faces).
  - **Blocked:** its hosted CI never ran, because the repo-wide runner queue was hours deep (friction: queue time, not this PR's). 13 hand-split planar fixtures (sweep drum rows on `ring_on_cap`, one pinched-host row, an offset row, and VGEOM's n-ary row) are invalid at rest now. The lane stopped rather than weaken the check.
  - **Fix pass sent:** resolve each row by its subject, (a) rebuild on a valid body, (b) test at construction state, or (c) retire with a reason. Dual review follows once Ev answers the Fable question (MODEL-COMPARE rule 12).
- 2026-12-01 — The container restarted mid fix pass, and the U2 lane was resumed from its clone. Its fix commit had survived unpushed. PR 7941 is now at `e6f36da64a`: all 13 check-12 fixture rows are resolved by subject (10 drum rows and the offset row moved to construction state; two `shell` steps and VGEOM's n-ary row retired; the pinched-host row pins that the body refuses to finish), and `-p sweep -p topo` at the ci profile passes locally, 7356/7356. **Blinding leak (MODEL-COMPARE rule 5):** fix commit `cbc10565bc` carries a `Co-Authored-By` trailer naming the implementer's model, because the lane followed the harness attribution reminder over the brief. A reviewer reading `git log` is exposed. This is recorded here and will go on the PR and in any row.
- 2026-12-02 — The Fable limit lifted (Ev, in chat). Draws resumed (branch `analysis/model-compare/strut-2026-11-30`). The reversal unit's implementer resumed on its SAME arm from its surviving clone. U1 (PR 7924) went to its single FULL review on the drawn arm. U2 (PR 7941) went to its dual H pair, R1 and R2 concurrent on frozen head `e6f36da64a` with identical briefs and the read-side lane isolation of the dual-review instrument. The blinding exposure on 7941 (a pushed `Co-Authored-By` trailer) is noted in its PR body.
- 2026-12-02 — The U2 (PR 7941) dual review came back: both reviewers said NOT-MERGEABLE-AS-IS. Adjudicated union:
  - **Check 12 was narrower than ruling 1** (MAJOR, bilateral, demonstrated with two different probes). It read planar pairs only, though Ev's ruling covers every pair `merge_coplanar_faces` glues. The lane's DESIGN sentence and the export row's "Ruled" paraphrase had written that narrowing into Ev's text.
  - **The pncad-py tag inventory** is missing a tag (MAJOR, bilateral, red in CI).
  - **A mesher regression** on the merged half-turn cap (MAJOR, unilateral, demonstrated).
  - Plus MINORs, among them a class: the single-home change left parallel spellings around its home.
  One fix pass was sent to the implementer's arm. The pair correspondence pre-note is kept off-branch until the row lands.
- 2026-12-02 — U1 (PR 7924) FULL review: NOT-MERGEABLE-AS-IS.
  - **MAJOR (demonstrated): ruling 4's recourse is false.** Unions of finished bodies (a stadium boss on a round post) put a cylinder's period cut inside a closed mixed rim, and requesting the whole closed rim re-refuses. The designers' premise that no native door does this was wrong. The question is back with Ev on the PR (`[ev]` re-added): recommendation (a), an honest `Unbuilt` refusal with no false workaround, and (b), a mixed/open crossing carve, filed P1.
  - **MAJOR (demonstrated by mutants):** the new row sees two of five readers.
  - **The branch conflicts with main.**
  The fix pass is with the implementer's arm, holding back only the recourse text.
- 2026-12-02 — The reversal unit is PR 7918 (Fable implementer, resumed on its arm after the limit and the container restart). Lint and app are green; its kernel reds are main's tracked reds. It filed `main-red-cert5-offgrid-rational-volume-pads-over-their-ceiling` on STRUT; that ground is GREEN/CIW's, so the row moves at merge. The single FULL review is dispatched on the drawn arm.
- 2026-12-02 — PR 7918 (surface reversal through 0) merged after its FULL review (APPROVE-WITH-FIXES, 0 MAJOR) and fix pass. It closes `interpolate-columns-averaged-knots-could-be-mirror-symmetric` and NURBS's `two-reversal-policies-for-a-spline-net`. The model-compare row `PR-7918` was the PR's last commit. Its implementer half is excluded as interrupted (the Fable limit, then the container restart).
- 2026-12-02 — The U1 fix pass on PR 7924 is complete:
  - `SupportPairs` has three arms;
  - all nine review mutants are killed;
  - the seam crossing has public-door rows;
  - the prose is fixed.
  The recourse wording waits on Ev's answer on the PR.
- 2026-12-02 — **A main red STRUT caused.** PR 7918's `vrev_acceptance_set.rs` mounts `reversal_contract` from `geom/tests` by `#[path]`, which sweep's aggregation guard refuses (`every_suite_file_is_aggregated`, slow set). The U1 lane found it and filed it. A fast lane is fixing it as its own PR, with one home for the contract. Process note: the PR 7918 review read the sweep file but did not run the slow-set guard, and the merge went ahead without hosted CI, which was in the runner backlog. A slow-set row that only fires on PRs editing `all.rs` is invisible to both.
- 2026-12-02 — U2 (PR 7941) fix pass, at `9021605088`.
  - **Done:** check 12 is now exact. The merge, check 12 and the gate share one test and one enumeration, a curved pair is reported only where a trial merge glues it, and the doors end with the full merge. The mesher regression is fixed in the mesher (`flip_boundary_slivers`). Every MINOR is addressed.
  - **Still red, 21 rows:**
    - 15 hand-split curved fixtures;
    - 5 step-import rows (the split-sphere file now merges; the seam-region rows are untraced);
    - a door-built torus lens that refuses at the revolve's finish, because the continuation ladder reads two distinct tori undecided via a sampled witness.
  - **Second fix pass:** a structural torus–torus rung (axis, centre, radii, decided with margins, as the plane rung is); the fixtures by subject; the import rows traced, not papered over; then the unmeasured slow set.
- 2026-12-02 — PR 8034 merged on the orchestrator's read, fixing the main red PR 7918 caused. Sweep reaches `reversal_contract` through a helper module declared in `all.rs`, the pattern `geom/tests/exact_q` uses. The guard is unchanged and the contract keeps one home in `geom/tests`. When PR 7924 merges, it will hit an add/add conflict on the main-red row; keep the closed version.

- 2026-12-02: U2's second fix pass on PR 7941 is at 9af3d1f673. The torus lens now finishes: the locality witness reads edge midpoints, and no tolerance was loosened. All 15 curved fixture rows are resolved (b/c, newly unreachable arms listed on GAUGE). The 5 STEP-import rows are traced and re-baselined, because the merge is correct. Locally the ci profile passes 11820/11820. Part of the sweep/topo slow set (the ball, cylinder and torus boolean families) is left to the nightly. Before the dual row is recorded and the PR merges, a verification review of both fix passes against the union of the two reviews is running, with an eye on the retired tests. On PR 7924, the gate failure at 9732c64213 is all main's reds (commented there); still waiting on Ev's recourse ruling.

- 2026-12-02: The verification review of PR 7941 at 9af3d1f673 returned MERGEABLE-WITH-FIXES, with all three original MAJORs fixed (check 12 matches the merge on curved pairs, `merged_faces` tagged, the mesh flip sound) and the torus-lens witness sound. New findings:
  - MINOR: the reason given for retiring the sphere `shell` rows is false. `two_lunes.step` imports valid with sphere-only pole vertices and shells to a tier-3-valid body.
  - MINOR: two work rows (EMBEDCORNER P0, EMBED) still name the deleted Interval lune pin.
  - NITs: stale prose.

  The U2 lane is resumed for a third pass: correct the reason, add an import witness on two_lunes, write seam notes on both rows, and pin the Interval lune hollow. The review text existed only in the session's notes, not on GitHub, so the verifier rebuilt the findings from the PR body.

- 2026-12-02: PR 7941's third fix pass is at af4f2466f7. The false premise is corrected, and `two_lunes.step` imports and hollows, pinned as a witness. The EMBEDCORNER and EMBED rows have seam notes pointing at a live row, `the_revolve_built_lune_hollows_at_interval`. Stale prose is fixed and literal counts are added. Blind coding (A/B byte 9: A = R2) confirms the pre-note:
  - bilateral: check 12 planar-only, and the missing tag;
  - tally: R2 over R1 = 1 (the mesh regression; the caveat is that A never wrote the word MAJOR), R1 over R2 = 0;
  - the pair is fair.

  The model-compare row is the PR's last commit (`c459a60217`). The implementer half is excluded as interrupted by the container restart. Merging waits for hosted CI, which is backlogged; per the 7918 lesson, no merge without it this time.

- 2026-12-03: **PR 7941 merged** (641b6f38f1) on hosted CI at 656af9be7e. That run was green apart from main's tracked reds: halfcap tier_gate, offer_rows, square_search, the cone ruled_region row, the cylinder-prism row at 1e-12, and tools' baseline_census. Two CI fix passes came after the row's first commit:
  - The first fixed dead code that had become test-only behind the gate's cfg and two broken doc links inherited from main. It also confirmed three slow reds are main's.
  - The second fixed the binding census for three new variants. A compound `Bounds` bound was restructured as a per-scalar `ConstructionFacts` trait, not allowlisted. Main's PR 8036 `ring_drum` was moved to construction state. This pass was interrupted by a container restart and resumed on the same arm.

  The model-compare row was the PR's last commit. Lesson: the lane's "all gates pass" loop misreported a failing gate, so a gate claim should be checked by running that gate on its own. The U2 lane is stood down. U1 (PR 7924) still waits on Ev's recourse ruling.

- 2026-12-04: Ev ruled on PR 7924: "the recommendation sounds good".
  - **(a)** `SeamCrossing` stays `Refusal::Unbuilt`, names its blocker, and offers no false recourse.
  - **(b)** A P1 row for the mixed/open seam-crossing carve.

  The U1 lane is resumed to set the text and pin it, file (b), merge main (7941 and 8034 have landed since, and blend hand-split fixtures will meet check 12), and run the gates one by one plus a non-test build.
- 2026-12-03 — (GREEN, lane `green-p1-batch-a`, PR 8086) Filed here: `the-shallow-arc-grid-certifies-three-extrudes-it-refused-at-the-default-eps` (P2; pinned red at 1e-9; not bisected, so move it if the cause is not yours).
- 2026-12-03 — (GREEN U27, PR 8085) Filed `the-tier-gates-xsplit-control-imports-with-four-faces-merged-since-7941` (P1). Since PR 7941's import merge, tier_gate's xsplit census reads 14 faces against the table's 18 at 1e-6, and it is pinned red there.

- 2026-12-04: **PR 7924 merged** (e69accbb23). The model-compare row was its last commit. CI at 4fd353e262 was green apart from main's cone `ruled_region` row. That closes U1. Two P1 rows remain on STRUT:
  - `the-tier-gates-xsplit-control-imports-with-four-faces-merged-since-7941`: a main red PR 7941 caused, filed by GREEN. A fast lane is dispatched on the orchestrator's read with no draw, like 8034.
  - `a-blend-band-crosses-a-curved-supports-seam-inside-a-mixed-or-open-chain`: Ev's (b) from PR 7924. **Letter M, tier single FULL**: a blend carve gains the annulus's crossing move in the mixed and open chains. It is contained to blend surgery, with no public verdict change beyond a refusal becoming a build. Logged before the draw.

- 2026-12-04: **PR 8167 merged** on the orchestrator's read, with hosted CI all green. xsplit's census is retaken to cross's (14, 36, 24) because the import merges its sub-faces. The merge is shown exact by s58's records and volume. The 1e-6/1e-12 pin is lifted, and both legs are re-pinned on the next stop, poleband_eps12's one-ulp radius, which IMPORTGATE tracks. That closes `the-tier-gates-xsplit-control-imports-with-four-faces-merged-since-7941`. The seam-crossing carve (Opus implementer, byte 60) is still running.

- 2026-12-04: The seam-crossing carve is PR 8187 (Opus implementer, byte 60), head 917b79d7d3.
  - **Built:** `junction::carry_through` is the one crossing move shared by the annulus, the mixed carve and the open carve. `junction::runs` gives one band face per run, and a run's face is recorded in `BlendNaming::bands`. `SeamCrossing` is deleted.
  - **Witness:** stadium and slot on a round post, fillet and chamfer, f64 and Interval, three poses, with ΔV and ΔA checked by Pappus.
  - **Mutants:** 6 of 7 killed. M4 (`run_middle` unweighted) survives, because no fixture has unequal arcs past a half turn.
  - **Deviations, as the PR states them:** no slit, `bands` naming, witnesses built in the test file to avoid the Bounds gate, and refusal pins at Interval 1e-12.
  - **CI:** green apart from the known cone pin.
  - **Filed on GREEN:** a rounded-pocket embedding slow row that is red on main.

  Reviewer draw: byte 30, Opus. The single FULL review is dispatched on the frozen head.

- 2026-12-04: PR 8187 FULL review (Opus reviewer, byte 30, frozen 917b79d7d3, 261793 tokens, 4,670,976 ms): mergeable with MINORs, 0 MAJOR.
  - **Executed:** adversarial probes (two cuts in one run, a cut beside or on a section, a 270° vee-tip run across three cuts), each tier-3 valid with ΔV/ΔA at Pappus; 9 mutants.
  - **MINORs:** M4 survives, and the PR body's claim that "no fixture builds one" is false, because the vee-tip kills it; `seam_gap` is wrong beyond the fixtures; stale prose.
  - **Style:** new parallel copies (the dispatch, the naming choice, the consecutive-links check); the A2 refusal is unreachable; the fixture duplication is unfiled.

  The fix pass is sent to the implementer's arm. Disk was freed by removing U1's target (30G) and clone.

- 2026-12-04: **PR 8187 merged** (3ae07eeb37). The seam crossing is built in the mixed and open carves, with one crossing move.
  - **Review** (Opus, byte 30): mergeable with 3 MINORs. The fix pass took everything and killed all 7 mutants.
  - **CI:** the only red was the hosted cone pin that GREEN tracks (commented on the PR).
  - **Model-compare row:** the PR's last commit.

  **Sitting handed back.** STRUT has no open P0/P1 row; program status is `ready`. Merged this sitting: 7861, 7867, 7868, 7879, 7869, 7866, 7878, 7871, 7892, 7900, 7889, 7890, 7893, 7918, 8034, 7941, 7924, 8167 and 8187, plus the work/-only PRs and the `[ev]` PRs 7891, 7902 and 7903. Model-compare rows recorded: 7918, 7941 (dual), 7924 and 8187. Lane clones and targets are removed.

  **Lessons from this sitting:**
  - Wait for hosted CI, the slow set included, before merging.
  - Run each gate on its own; a loop misreported one.
  - A test-only cfg leaves dead code in non-test builds (wheel, wasm).
  - A fix pass needs a re-review when it retires tests.

- 2026-12-05 (GREEN orchestrator): two reds bisected to PR 7941. (1) Filed P1 `the-split-ball-control-is-refused-at-rest-and-measured-by-the-raw-door`: `sphere_face_flips`' split-ball control, which GREEN moved to its own row and pinned. (2) `germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`'s intersection now builds through the edge-midpoint torus witness; GREEN re-blessed it to build at its inclusion–exclusion volume (`green/sweep-pins`).

- 2026-12-23 — (survey session, on request in chat) Filed `an-extrusion-along-a-tilted-direction-refuses` (P0, H, `design`), lily wall 3.
