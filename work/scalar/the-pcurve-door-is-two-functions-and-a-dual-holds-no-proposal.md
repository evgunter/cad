---
id: the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal
kind: unit
title: The pcurve door is two functions (derive, certify); a dual derives determined images, holds no certificate and no proposal, and never reaches the incidence read
status: parked
opened: 2026-11-25
priority: P1
cost: H
parent: from-computed-claims-a-zero-tangent-at-a-dual
blocked_on: [a-sensitivity-request-is-one-gated-build-and-the-record-goes]
---


The rule is `crates/geom-core/README.md` DL5.3 as ruled by Ev on `[ev]` PR 7719 (2026-11-25), with `docs/DUAL-DESIGN.md` DL3's pcurve clause and `crates/geom-brep/README.md`'s edge-door paragraph, which that PR re-worded. It supersedes `spline-incidence-is-reached-from-incidence-readers-open-to-a-dual`, whose implementer stopped at the question that PR answers; that file's "Measured, 2026-11-24" section is this unit's starting measurement (who calls the incidence read, at which scalars, what consumes the verdict, the five dual rows that pin today's behaviour). It is the same work as `work/certread/the-certification-files-hold-body-data-beside-certification` items (a) and (c), seen from the dual's side: do them together and say on that row what is left of it.

## What must be true

1. **A pcurve door is two functions, as the edge door is (PR 5689).** Derive (choose the image's class, build the image) is construction, generic over every deciding scalar. Certify (checks 1–4, the envelope, the certificate object, and the rule that ends a door's refusal by the incidence read) is declared over `Certifies`. `PcurveCache::certify` builds a `PcurveCertificate<Dual64>` on the closed-form arms today; afterwards no dual holds a pcurve certificate, as none holds an edge certificate (`Real::Carries<…> = Uncertified`).
2. **The incidence read is `Certifies` end to end**, on spline and analytic charts: `incident_as`, `point_incident`, `read_edge_incidence`, `read_incidence`, `incidence_ended*`, the certify doors, `validate_pcurves`. No dual path reaches it, on its value view either: its verdict only refuses or certifies, and the base evaluation has made that finding (DL3). `spline_incidence.rs` and the `incidence` module are listed in `scripts/gates/certification-interiors.sh` as they are (the interior's `Decide<Value = T>` bound becomes `Certifies` by name). The analytic arms stop forming a rounding allowance in dual arithmetic.
3. **The `Pcurve` variants that hold a proposal have no values at a dual** (`General`, `Fitted`; a proposal is `f64` by type until the door of its check, DL5.2), and the door that admits one is `Certifies`. A face whose edge has only a proposal image holds no row for it at a dual; nothing is refused, excused or flagged at run time.
4. **The run-time route goes:** `FittedLaneUnsupported` at a dual, `AtRestPolicy::fitted_lane() -> Option` (and `offset_fit_lane`, `derive_chart_foot`'s `Ok(None)`: DL5.3's third bullet, "never an `Option` a dual answers `None` to"), and `not_owed`.
5. **Kept through the change:** a dual face keeps a determined row it already held when the row cannot be re-derived (`carry_rows`, reached today only through `not_owed`: a sub-edge left by a split of an iso edge is the case). Derive's return has to say "not derived here, keep what is held" before `not_owed` retires.

## Known consequences

- Five dual rows pin today's behaviour (named in the superseded file's measurement): the two `at_a_dual_an_off_carrier_*` rows cease to be expressible or become rows that the base build refuses; `spline_incidence::rows::at_a_dual_a_point_reads_…` becomes a compile-fail pin; the diagonal row's "no row stored" stays; `not_owed_rows` goes.
- `carry_rows` and the edit-time transport (`euler*.rs`, `mirror.rs`, `null.rs`) see fewer rows at a dual than at the base; they tolerate a half-edge with no row today (by their docs; not checked per file).
- A dual can certify the conic and line arms of a projected image today (`run_projected_checks<T: Decide>` reads no lane there; by inspection); the split closes that.

## Not this unit

`a-certificates-verdict-selects-what-is-built-at-three-sites` (the arc-rim fallback, `row_certifies`, the measured step): until it lands, a dual and its base can differ in one row at those sites; say in the PR where. `a-value-view-door-may-return-a-number-and-spline-walls-feet-do`. Moving the fit itself behind its door (`the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t`): this unit makes the proposal variants uninhabited at a dual and must leave that one a clean seam. The dual trim reader (`work/germ/a-duals-trim-reader-on-a-spline-face-with-a-proposal-edge`).

## Unmeasured

Whether the dual corpus (`editor-core` `m10_di_dual_corpus`, `loft_prism` at `Dual64` and `DualInterval`) reaches the incidence read at run time (two probes timed out in the build, at 2 h and 4 h). Whether any dual measurement reads a pcurve certificate field (`samples`, `max_residual`, `envelope`) as data. Whether any verb that runs at a dual (the `verbs` crate, face merges, chord joins were not swept) leaves an edge on a spline wall with only a proposal image.

## Dispatch, 2026-11-25

Letter **H**; tier **DUAL**: a door every pcurve row is built and certified through is split, a set of types loses its values at one scalar, and a run-time route four crates read is retired. Branch `scalar/the-pcurve-door-is-two-functions`, lane `scalar-certifies`.

**Held, 2026-11-25:** not dispatched. Ev asked in chat, as the implementer draw was taken, that nothing new be kicked off. The branch exists with no work on it; the letter, tier and draw stand for when it goes.

**Dispatched, 2026-12-02:** Ev lifted the hold in chat ("please resume from where you left off"; "yes go ahead!"). Implementer launched on the draw of 2026-11-25; brief `~/.local/share/cad-work/scalar-forks/impl-brief-pcurve-door.md`.

## Measured, 2026-12-02: stopped at how generic construction reaches the scalar's door

No code changed. What follows was read, or measured by type-check: a bound was written, `cargo check -p geom-brep --lib` and `-p topo --lib` were read, and the edit was thrown away. Test targets were not checked, and nothing was run.

**The probe.** `geom_core::Certifies` was written on the incidence readers (`incidence::incident_as`, `incidence::point_incident`, `read_shown`, `read_incidence`, `read_edge_incidence`, `read_point_incidence`, `incidence_ended`, `incidence_ended_unwitnessed`, `read_net_bound`, `net_sampled_incidence`), on the derivation that calls them (`chart_image` and its three public doors, `derive_class`, `derive_class_zero`, `derive_harmonic`, `spiric_chart_pcurve`, `torus_oblique_circle`, `chart_iso_family`), and on the four `impl<T: Decide> PcurveCache<T>` blocks (`held_for`, `restated`, `certify`, `certify_fitted`, `certify_general`, `certify_projected`, `recertify`, `door_checks`, and `stated.rs`'s `certify_stated_image`). Each refusal was then answered by writing the bound on the enclosing function, wave after wave.

**In `geom-brep` the certifying interior closes in three waves.** Nine functions take the bound and nothing else asks for it: `run_harmonic_checks`, `run_focal_section_checks`, `run_spiric_checks_as`, `periodic_envelope_shown`, `placement_terms`, `projected::check_4_terms`, `projected::run_projected_checks`, and `certify.rs`'s `stated_analytic_read` and `stated_analytic_bound`. Five construction sites, each `T: Decide`, are left calling certification:

- `certify.rs` `canonical_of`: the edge mint derives an analytic chart's image through `chart_pcurve_over`, which reads incidence.
- `certify.rs` `mint_checks`: the edge mint calls `stated_analytic_read` on a stated image's analytic chart. So `EdgeCurve::mint`, which a dual's `minting_attach` runs, reads pcurve incidence today, apart from any pcurve door.
- `certify.rs` `row_certifies` (with `pair_row_certifies`, `side_row_certifies`, `IntersectionDraft::shared_row`) and `row_contact.rs` `analytic_shared_row`: `PcurveCache::certify(..)` as a test, the second of the three certificate-selects sites.
- `edge_nurbs.rs` `exact_arc_rim` (with `exact_chart_image`): a pick, then `PcurveCache::certify` matched on.

**What both builds and certifies (measurement 1).** By reading, in `pcurve_cache.rs`:

- `chart_image` (`chart_pcurve`, `chart_pcurve_over`, `chart_pcurve_over_ends`), `T: Decide`. Derive: the class gates, the placement, the image. Certify: the incidence read, taken first in every arm of `derive_class_zero` (plane, cylinder, cone, sphere, torus and spindle), in `spiric_chart_pcurve` on a plane or torus, and by `net_sampled_incidence` for a spline carrier. The two separate with no decision reordered: before each read stand only structural tests (the carrier has a harmonic form, the chart is analytic, `projected::has_lane`), so the read can be taken ahead of the derivation and handed in as its witness (`incidence::Incident`, which `Placement::shown` already carries for check 4's re-derivation). The witness is also read as data: its margin goes into `IsoReading::zero`, which the boolean's edge join records (`topo/src/boolean/edge_join.rs`, `chart_iso_family`). A derivation that holds no read has no such margin, and `chart_iso_family` then answers `MarginDiag::INVALID` where no class gate decided Zero. What the join does with that at a dual was not read.
- `chart_iso_family`, `T: Decide`: a selection (the family) that stands on the same read.
- `PcurveCache::certify`, `certify_fitted`, `certify_general`, `certify_projected`, `recertify`, `restated`, `certify_stated_image`: handed an image, they certify only. `certify`, `certify_projected` (a circle's or a line's row) and `recertify` are `T: Decide` and build a `PcurveCertificate` in dual arithmetic.
- `projected::project`, `project_ending`, `pick_arc_rim`, `probe_pick`: derive only (the probe asked nothing of them).

In `topo/src/pcurves` (by type-check for `site.rs` and `lift.rs`, whose bodies were not read): `nurbs_iso_derive` derives, reads incidence twice (the general arm, the catch-all arm), certifies an arc rim and falls back on its refusal (the first certificate-selects site), and asks the fitted lane for a proposal; `derive_face` and `fill_face` walk (derive) and call `certify_walked` (certify), joined by `not_owed`; `certify_walked<T: Decide>`, `fitted_door`, `tier3::read_loop` and `pcurve_pass`, `site::site_rows`, `site::split_cache`, `lift.rs`'s `decided`, `mint::analytic_derive`, `side_image_of`, `seam_intersection` and `derived_pcurve_of` each reach a certify door or a reading derive door. `validate.rs`'s planar tier (`DatumVerdict`) calls `read_point_incidence` and `read_edge_incidence`.

**Certificate fields read outside certification (measurement 2).** Production readers of a pcurve certificate outside `pcurve_cache.rs`: `geom-brep` `edge_nurbs.rs` (`ExactRim::Certified`, `.limbs()`) and `certify.rs` (`.limbs()`), both the edge certificate's; `topo` `props/quad_lane.rs`, three reads of `.envelope` inside the quadrature lane; and `topo` `cover.rs`, `WindowSteps::step`: `self.envelope = self.envelope.max(cache.certificate().envelope)`. The last is data: a torus face's chart window is widened by its rows' envelopes (`torus_window_slack`), in cover code reached at `T: Decide` (`face_window_steps`) and `T: ScalarLanes` (`face_cover_in`), bounds a dual meets. With no certificate at a dual that window has no slack to read. Whether a dual build reaches the cover was not measured.

**Who reads the run-time route (measurement 3).** `FittedLaneUnsupported` is produced by `pcurve_cache.rs` `fitted_refusal_without_lane`, `projected.rs` (the net arm's `lane.ok_or`), `stated.rs` `certify_stated_image`, `topo` `decision.rs` `certify_walked` and `mint.rs` `derive_general_image`. It is matched by `mint.rs` `not_owed` (the excuse), `pcurve_cache.rs`'s decision table (`Lever::FittedDoor`) and `Display`, `certify.rs` (two arms) and `edge_nurbs.rs` (one) where a pcurve refusal is carried into an edge's, `topo` `validate.rs` (the at-rest sentence) and `boolean/ops.rs`. `not_owed` is read by `mint_rows`, `derive_face`, `first_owed`, `complete.rs` (`fill_faces`, `fill_face`) and `tier3.rs` `pcurve_pass`. `T::fitted_lane()` is read by `derive_general_image`, `derive_chart_foot`, `carry_rows`, `not_owed`, `fitted_door`, `pcurve_pass` and `site.rs`. `derive_chart_foot` has three callers, all in `nurbs_iso_derive`, each `.ok().flatten()`. `offset_fit_lane()` answers `None` at the probe, at `Interval` and at `Sym` as well as at a dual ("the fit is derived at `f64` only"), so its `Option` is not one only a dual answers `None` to: retiring it is a different change from retiring `fitted_lane()`'s, and DL5.3's third bullet does not say which is meant.

**More rows pin the route than the five named.** Besides the five: `sweep/tests/r1_p2_probes.rs` (a dual loft's detached spline seams answer `FittedLaneUnsupported { scalar: "dual" }`), `sweep/tests/a_wall_seam_takes_the_column_it_lies_on.rs` (a sub-seam at `Dual64`), `topo/src/pcurves/derive_without_a_door.rs`, `topo/tests/stated_general_image_mint.rs` (`T::fitted_lane().is_none()` rows), `topo/tests/m6_2_fitted_at_rest.rs`, `topo/src/test_support_samples.rs` (the sample roster), `geom-brep`'s `spline_door_rows` (two more matches).

**Measurement 4 was not taken.** The dual corpus was not built or run: its test binary did not link inside a four-hour hold for the superseded unit, and this lane did not try again. By reading, a dual build today holds a `PcurveCertificate<Dual64>` on every closed-form row.

**Measurement 5 is not settled.** Every lane a boolean, a split or an offset needs to cross a spline wall answers `None` at a dual by the policy's own impl (`spline_chart_meetings`, `ssi_lane`, `section_lane`, `spline_foot`), so those verbs refuse before they leave such an edge; that was read from the impl, not from each verb. The Euler doors are generic, and tests drive them at `Dual64` onto a spline wall (the diagonal row, the detached seams, the sub-seam). Whether `chord_join.rs` or `merge_faces.rs` reaches them on a spline wall at a dual was not read to the end, so "none does" is not shown.

**`spline_incidence.rs` is not one algorithm with private types.** `Cell`, `Cut`, `Control`, `Fraction` and `refined` are `pub(crate)` and read by `curve_face/line_patch.rs` and `curve_face/composite/walk.rs` at `SpanLocate` and `Decide`. Listing the file whole in `certification-interiors.sh` asks `Certifies` of those too; whether their readers certify was not measured.

### The question this stopped on

DL5.3 says a door that builds and certifies is two functions and a dual holds no certificate. It does not say how construction code that is generic at a bare deciding bound reaches the scalar's side of the door. The edge door (PR 5689) never met the question: every caller of `attach_edge` was already bounded on the policy. The pcurve doors are called from `T: Decide` and `T: Real` code.

- **(a) The edge door's shape: a per-scalar method on a policy trait** (`AtRestPolicy`, or `geom_brep::ScalarLanes`), a certifying impl that reads and certifies and a dual impl that derives. Every generic function between a door and a caller that knows the policy takes the policy bound. Measured in `topo`'s lib with the probe above: 74 function and `impl` headers rewritten in seven waves and the cascade not settled, reaching `impl<T: Real> Construct<T> for Body<T>`, `Body::loop_lift`, `finish.rs`, the boolean's join and the cover. Fourteen functions already bounded on a policy stop it; four headers the probe could not rewrite (`graft_staged`, `joinable_at_rest_errors`, the `Construct` impl, `DatumVerdict`) would carry it further. The count over-states (the probe wrote `Certifies`, and treated `EdgeCurve::mint` as certifying, which pulls in the edge doors' helpers) and under-states (an `impl` header counts once). It is bounds added so that sites compile, across the ground of PRs 7721 and 7746.
- **(b) A bridge on `Real`.** A door trait whose one method is declared `where T: Certifies`, and a per-scalar `Real` method that takes a door: a certifying scalar runs it and holds the record as `Carries<C>`; a dual holds `Uncertified` and cannot call it (shape-checked in a standalone file: the call at a dual fails `E0277`, `Dual: Certifies`). No bound moves. The derive doors keep their signatures, the generic callers of `PcurveCache::certify` change a callee name (about twenty first-order sites in `topo`'s lib), and the three certificate-selects sites compile as they stand, a dual taking the pick. The cost is a new required item on `Real`, five impls, and a general way for any construction code to say "certify this where the scalar certifies", which is the edge door's two bodies made available to every door.
- **(c) The reader passed as a value** down the same call paths: (a)'s cascade, in parameters.

Two things ride on the answer and are not settled by it. What a dual's torus chart window reads for its slack once its rows hold no envelope (`cover.rs`), and what `IsoReading::zero` is at a dual (`edge_join.rs`). And holding the certificate as `T::Carries<PcurveCertificate<T>>` needs `CertifiedEnclosure::carried` and `held` beside a deciding bound wherever the record is made or read, which `bounds-allowlist.sh` wants a ruling's marker for at each site, as the edge door's was ("2026-10-25, the edge door split as a BOUND").

No slice below the whole split leaves the tree consistent: the incidence readers cannot take `Certifies` while `PcurveCache::certify` and the derive doors are `T: Decide`, and those cannot take it until generic construction has a way to the scalar's door.

## First slice, 2026-12-03: the bridge, and the at-rest row door on it

Ev ruled the question above on `[ev]` PR 8100 (DL5.3's paragraphs after "holds no certificate"). The first slice lands the mechanism and one door on it.

**Landed.**

- `geom_core::CertifyHalf` (a certify half as a value, its `run` declared `where T: Certifies + CertifiedBounds`; `crates/geom-core/src/certify_half.rs`) and `Real::certified`, implemented once per scalar: a certifying scalar runs the half and holds its record as `Carries`, a dual runs nothing and holds `Uncertified`, `Sym<T>` hands the half to `T`.
- `Real::Admits` (the value in a wrapper whose field is `geom-core`'s, `Admission`, where the scalar certifies; `Unadmitted` with no values at a dual), `Real::admitted` (the reader, written for every scalar) and `CertifiedEnclosure::admit` (the one constructor, by type: a bare value is not an `Admits`). No variant holds one yet.
- `scripts/gates/certify-half-refusals-propagate.sh`: every production call of `Real::certified` ends in `?`.
- **The door:** tier 3's re-certification of a stored row. `geom_brep::RowAtRest` is the half (`PcurveCache::recertify` through the fitted door), and `topo`'s `pcurve_pass` hands it to the scalar (`row_at_rest`). `pcurve_pass` no longer reads `T::fitted_lane()`.

**What a dual holds and reads, before and after.** Before: a dual's at-rest pass ran `PcurveCache::recertify` on every stored row with no lane, so it ran the incidence read and checks 1–4 of every closed-form row in dual arithmetic, built a `PcurveCertificate<Dual64>` and dropped it, and reported a stored `Fitted` or `General` row as `FittedLaneUnsupported`. After: for a **stored** row it runs none of that and reports no `Certify` finding; what the pass decides (a row's interval, each joint's element, the windings, the wrap tips) is unchanged. This is true of stored rows only: on a face that is missing rows the same pass still derives and certifies them at a dual (`tier3.rs` `derive_face` → `certify_walked<T: Decide>` → `PcurveCache::certify`), until item 1 below. A consequence at the door above the pass: `validate_geometric_structural` answers `Ok` only on no findings, so on a body whose stored row the base evaluation refuses it answers `Err` at the base and can answer `Ok` at a dual. That is the ruled behaviour (DL5.3: a dual holds no certificate, the finding is the base evaluation's). No production code calls that door at a dual (its callers are test modules and the dual corpus, `editor-core/tests/m10_di_dual_corpus.rs`, which pins that no corpus body is refused there for anything but check 7's closed form). Nothing a dual body holds changed: its rows still carry the certificate their mint built. At `f64`, `Interval`, the probe and `Sym` over them the pass runs what it ran, with the same lane, in the same order.

**Why this door and not a mint door.** A mint door on the bridge returns `T::Carries<…>`, so `PcurveCache` must hold its certificate that way, and then nothing at a bare bound may read it. `topo/src/cover.rs` does (`WindowSteps::step` widens a torus chart window by its rows' envelopes): the first of the two rule-2 sites the designers named, which is its own row and not this unit's. Filed as `a-torus-chart-window-is-widened-by-envelopes-its-rows-certificates-measured`; **the rest of point 1 waits on it.** The second site (`IsoReading::zero`) stands in the way of taking the incidence read ahead of the derive doors as a half's witness: filed as `the-edge-joins-iso-reading-records-the-incidence-reads-measured-margin`.

**What is left of this unit, in the order it can land.**

1. After the cover row: `PcurveCache` holds `T::Carries<record>`; **the certification a dual still runs goes with it**: tier 3's `derive_face` path on a face missing rows (`certify_walked<T: Decide>` → `PcurveCache::certify`), and the mint's own. Then: `PcurveCache` holds `T::Carries<record>` (the certificate with its support), each certify door is a half (`certify`, `certify_projected`, `certify_fitted`, `certify_general`, `certify_stated_image`, `restated`), `certify_walked` and the other generic callers go through `T::certified(..)?`, and `certificate()` is read on a certifying trait. `Real::Carries` then has to take `Clone` records (the support is an `Arc`); it takes `Copy` ones today, which is all this slice's record needs.
2. After the iso-reading row: the derive doors (`chart_image`, `chart_iso_family`, `nurbs_iso_derive`) take no incidence read; the read is a half run ahead of them. Derive then has to be total on a carrier off its chart (it refuses typed, or builds an image the half refuses): pin that with a row.
3. `Pcurve::Fitted` and `Pcurve::General` hold their net as `T::Admits<…>`; `Pcurve::map_scalar` is no longer total onto a dual; the admitting door stores the row. With it the run-time route goes: `FittedLaneUnsupported` at a dual, `AtRestPolicy::fitted_lane() -> Option` (the policy method goes; until then `RowAtRest::run` names `FittedLane::certified()` itself and a `topo` row pins that the policy's holder at every certifying scalar is that one-valued type and answers `Some`), `derive_chart_foot`'s `Ok(None)`, `not_owed` (with `carry_rows` kept: point 5). `offset_fit_lane()` stays an `Option` under DL5.3's re-worded bullet (absent at `Interval` and `Sym` too: not built, a different fact).
4. The incidence readers and `spline_incidence.rs` take `Certifies` and are listed in `certification-interiors.sh`, once no bare-bound caller is left (the three certificate-selects sites included, which are not this unit's).
5. The dual rows: the five named above and the further ones PR 8089 listed are untouched by this slice (they run through the mint, `derive_face` and the doors called directly, not through the stored-row re-certification) and turn over with items 1–3. This slice adds `topo/tests/a_dual_runs_no_row_certification_at_rest.rs`: a stale stored row the base evaluation refuses and a dual pass does not re-certify, and a short stored row both decide against alike (`RowInterval`). Measurement 4 (the dual corpus, row for row) is still not taken.

`PcurveCache::recertify` itself is still `T: Decide` with an `Option` lane: `restated` (reached from `carry_rows`) calls it, and it closes with item 1.

6. **`docs/DUAL-DESIGN.md` DL3's "the tier-3 pcurve pass has no dual caller"** is false by type and by run (the dual corpus calls the pass through `validate_geometric_structural`). What is true today: a dual may run the pass; it re-certifies no stored row; it still derives and certifies a face's missing rows until items 1–3 land. The unit's last slice makes the sentence true or proposes its re-wording; DL3 is not edited here.

## Item 1, from `boxfinish/bare-fields` (2026-12-13)

Measured before it, on the dual corpus (35 documents, 311 node bodies at `Dual64`): 1861 rows, every one holding a `PcurveCertificate<Dual64>` with its schedule run; 1316 mint events, all through `PcurveCache::certify` (`certify_walked` from `derive_face`/`fill_face` and `site_rows`, `site::split_cache`, `tier3::read_loop`, and `row_certifies` from `sweep`'s `rest_shared_row`).

Landed there: `Real::Carries` takes `Clone` records; `PcurveCache` holds `T::Carries<RowCertificate<T>>` (certificate and support), so a dual row holds no record. Each row door (`certify`, `certify_fitted`, `certify_general`, `certify_projected`, `certify_stated_image`, `restated`) goes through `PcurveCache::through_the_door`: where the scalar certifies, its checks run in one certify half (`RowAtRest`, generalised; its run clause is the one PR 8100 ratified) and the record is held; at a dual the half runs nothing and the door runs the same checks itself on the value channel, refusing where its base does, and drops the record (the review of PR 9108 ruled this from DL3: no finish repeats a row door's checks). So the certification a dual ran at a row door is still run there, by ruling; what is gone is the certificate it held. `certificate()` is read at `CertifiedEnclosure`; `cover`'s allowance is handed its envelope reader by `window_of`.

Left of item 1: `PcurveCache::recertify` is still a public `T: Decide` reader that derives a certificate in the caller's arithmetic. It no longer reads the row's own record, and it has no production caller: the at-rest half calls the private `recertify_held`, which reads the record. Whether a dual should stop running a row door's checks waits on a finish that repeats them (DL3).

## 2026-12-13: what PR 9108 leaves of item 1

BOXFINISH's PR 9108 (`boxfinish/bare-fields`, landed 2026-12-13, above) makes `PcurveCache` hold `T::Carries<RowCertificate<T>>`, turns the six row doors into halves through the bridge, and changes `Real::Carries` to take `Clone` records. That is item 1's storage, so SCALAR's lane on it was stopped. Its work is kept as a record, not proposed: `scalar/pcurve-door-carries` at `d3114fb7c7`. The lane compared the two:

- **The doors' bound.** 9108 keeps `certify` and `certify_stated_image` at `T: Decide` with the bridge inside, so generic callers still name the door at a bare bound and branch on its `Result` (`row_certifies`' `.is_ok()`, the mint's arc-rim match). Item 1 wants each door declared over `Certifies`, a function at no dual, with generic callers spelling `T::certified(..)?`. The lane built that way, with compile-fail pins at `Dual64` and `f64` controls. Both shapes branch one level above the `?`, where the propagation gate does not look.
- **`recertify`.** 9108 keeps it a public `Decide` reader that always derives and no longer reads the held record. The lane declared it over `Certifies + CertifiedBounds`, reading the record.
- **Dual rows.** Where its doors are no functions at a dual, the lane deleted `spline_door_rows`' `at_a_dual_an_off_carrier_ends_off_the_chart_not_at_the_fitted_door`, and deleted the dual instance of `a_defective_general_row_refuses_as_its_defect_at_a_dual`. It also took `stated_general_image_mint`'s dual row off `certify_general`. And `topo`'s `a_spline_faces_stated_image_ends_by_its_carriers_incidence::at_a_dual_an_off_carrier_is_a_finding` goes red: the fitted door's refusal comes before any incidence read, so the dual makes no finding. That is DL5.3's outcome, and the row is to be rewritten to "the base finds, the dual does not".
- **Construction-time readers of a certificate.** The lane re-measured and found none outside certification. `clearance`'s `measured_allowance` and `edge_nurbs`' `.limbs()` reads sit at certifying bounds.

So after 9108 lands, item 1's remainder is the doors' bound: each door declared over `Certifies`, generic callers through `T::certified(..)?`, and `recertify` read on a certifying bound. The lane's record branch is the reference for that slice. Items 2–4 stand as written. Item 2 waits on PR 9136 (the iso reading). Item 3 goes with `the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t`.

## Parked, 2026-12-13: every item now waits on a finish that repeats a door's checks

The ruling in PR 9108's review (DUAL-DESIGN DL3) is that a finding the base makes at a door, and that no finish repeats, is also made at that door in a dual build, on the door's value channel. No finish repeats one today: `copy_out::copied_out` has no production caller. Each item here takes a dual off a door's checks:

- **Item 1's remainder:** each row door is declared over `Certifies`, so it is no function at a dual.
- **Item 2:** no dual path reaches the incidence read.
- **Item 3:** a proposal image holds no row at a dual.
- **Item 4:** the run-time route goes.

So each item waits until a finish repeats those checks. That finish is BOXFINISH's `a-sensitivity-request-is-one-gated-build-and-the-record-goes`; its edge-door sibling is `a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six`. Item 2 also waits on PR 9136 (the iso reading). The record branch `scalar/pcurve-door-carries` (`d3114fb7c7`) stays the reference for item 1's remainder. `the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t` no longer waits on this row: PR 9108 made its doors halves, and it was dispatched on 2026-12-13.

**Note, 2026-12-13 (PR 9170):** `row_certifies`, `pair_row_certifies` and `side_row_certifies` (cited above) are gone. The shared row's pick is `pair_rows` / `is_side_row` and certifies nothing; `IntersectionDraft::shared_row` and `analytic_shared_row` are checked by the shared row's description certificate where the edge is written; the boolean's known rows are checked by `certify_side_row`, the one certify call left at that site.

## `Carry` is deleted (2026-12-11, `oneround/spline-drift`, PR 9012)

Evidence for "`spline_incidence.rs` is not one algorithm with private
types": PR 9012 deletes `Carry` and its `Tracked` impl. `Cell<T>`,
`Cut<T>` and `Control<T> = [T; 4]` hold plain `T`, `blend` is
`SpanLocate::homogeneous_step`, `Fraction::At` holds an `f64`, and
`Net::floor` is the box or slab gap with no `f64` charge.
`curve_face/line_patch.rs` reads `Cell<T>` and `Cut::<T>::of` directly,
and `composite/walk.rs` reads `Control<T>` and `refined` unchanged. A
`Certifies` bound on the file meets those two readers at `SpanLocate` and
`Decide` as before, with no carry type between.
