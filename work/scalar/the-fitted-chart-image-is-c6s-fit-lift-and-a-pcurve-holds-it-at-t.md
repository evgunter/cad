---
id: the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t
kind: unit
title: edge_nurbs::on_carrier_domain lifts a fitted chart image into T: C6 says a fit enters once through from_computed, and Pcurve<T> and the certificate's composite hull hold it at T
status: closed
opened: 2026-11-21
priority: P1
cost: M
refs: [f64-built-data-is-built-at-t, from-computed-claims-a-zero-tangent-at-a-dual]
closed: 2026-12-14
pr: 9209
branch: scalar/the-fitted-chart-image-enters-at-its-door
---


Filed by the `f64-built-data-is-built-at-t` lane, 2026-11-21. That unit lists this site as "a fitted pcurve image ... it stays `f64` data", and names as not checked "whether a `Pcurve<T>` consumer forces the fitted image into `T`". Traced: one does, twice, and the lift is the one C6 already describes. The site is left as it was.

## What the site is

`on_carrier_domain` (`crates/geom-brep/src/edge_nurbs.rs`) takes the image `NurbsCurve2::<f64>::interpolate_with_params` fitted to the schedule's measured feet, re-expresses it on the carrier's domain at `f64`, and enters its knots and poles through `Real::from_computed` and its unit weights through `from_f64`. Two callers, `chart_image` and `general_chart_image`'s `climb`, both bounded `CertifiedEnclosure`, so no dual reaches it: there is no zero tangent here. At `Sym` each knot and pole is an opaque unknown.

That is C6's own sentence (`crates/geom-brep/README.md`): "a numerical routine's output (a fit's knots, weights and poles) once, at the fit, through `Real::from_computed`". The unit file sets "C6's own lift" aside as "behind the fitted lanes and ... not this row's"; this site is that lift, not a second one beside it.

## Who holds the image at `T`

- **The body.** `topo::pcurves::mint` (`derive_general_image`, through `FittedLane::general_image` and `pcurve_cache::general_image_lane`) stores the image as `Pcurve<T>::General(Arc<NurbsCurve2<T>>)`, and the SSI trace's as `Pcurve<T>::Fitted`. `Pcurve<T>` is a body's stored description, `T` by type.
- **The certificate.** `ssi::certify::incidence_limbs` reads `IncidenceOperand::Chart(&NurbsSurface<T>, &NurbsCurve2<T>)`: limb 2 is the composite hull of `|S(P(t)) − C(t)|`, the wall composed with the image as two nets at one scalar. `edge_nurbs`'s own callers (`plane_nurbs_limbs`, the pair lane's `exact_chart_image`) hand the image to the same reader.

- **A candidate iso line.** `topo::pcurves::mint::computed_foot` lifts a measured chart foot a candidate `Pcurve::IsoLine` is built from; the candidate is judged whole at the probe (`probe_pick`). A fitted proposal, admitted by the image's door as this row's lift is; moved here from `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door`, whose design fork sorted it so. Reached only where `T::fitted_lane()` is `Some`, but bounded `Real`.

So an image typed `NurbsCurve2<f64>` would be lifted by each of those readers instead (the composition needs the image's poles at `T`), which moves the conversion downstream and multiplies it. Keeping it `f64` by type means `Pcurve<T>`'s two fitted arms hold `f64` nets and the composition takes a mixed pair: a redesign of the fitted lane, and a change to C6's sentence above, which is ratified text.

## The question

Which of these is meant:

- **A.** The fit's lift is C6's and stays where it is: one `from_computed` per fit, at the fit. Then `from_computed` has two callers by design (the solved-value door and the fit), and the gate of `a-solved-value-the-body-stores-is-admitted-by-its-check` counts this one as listed.
- **B.** The fitted image is `f64` data by type: `Pcurve<T>::Fitted`/`General` hold `NurbsCurve2<f64>`, and the certificate composes an `f64` image with a `T` wall. C6's sentence is re-worded, which waits for Ev.

Nothing in DL5.2's table settles it: the image is not "data built whole at `f64`" that could be built at `T` (the fit is a search over measured feet, structure by C6), and it is not a solved value the door admits by a residual (the certificate's limbs are its check, and they run after it is held).

## Ruled, 2026-11-25 (`[ev]` PR 7641, merged)

A fitted image is a proposal, the same kind of thing as a solved parameter: `f64` by type until the door of the check that admits it. DL5.2, C6 and `[scalars]` say so now. What this row asks is therefore settled and is a unit: the fit stays a `NurbsCurve2<f64>`; `PcurveCache::certify_general` / `certify_fitted` take that `f64` net, lift it inside and run their checks; `edge_nurbs::on_carrier_domain` stops lifting; `geom_core::solved` gains the net entry beside `decide_admit`; the two `on_carrier_domain` rows leave `from-computed-sites.tsv`. The door returns the certificate's envelope as what the check bounded (DL5.2's added paragraph). It follows the crossing-parameter unit (P0), which settles the shape of "the admitted value with its bound", and waits on `[ev]` PR 7719 where it meets the pcurve door's split.

## Measured, 2026-12-13 (implementer lane, base `origin/main` afcd414e08): stopped at the mint's walk

The ruling's shape assumes a fit goes from its producer straight to the door that checks it. On main one fit does not: the pcurve mint's. It is decided on at `T` before its door runs, and in one pass it is never admitted at all. Where the fit is admitted there is a design question the ruling and DL5.2 do not settle, so this lane stopped before writing code.

**Who lifts a fit, and who reads it at `T`.** `edge_nurbs::on_carrier_domain` is the one lift (knots and poles through `from_computed`, unit weights through `from_f64`). It is reached from `chart_image` and `general_chart_image`'s `climb`, both bounded `CertifiedEnclosure`. Their consumers:

- **The edge certificates**: `residual_nurbs_limbs` (`plane_nurbs_limbs` and `curved_nurbs_limbs`, through `Partner`), `plane_nurbs_incidence`, and `nurbs_pair_limbs` with `exact_chart_image`. Each one derives the image and hands it straight to `ssi::certify::certify_branch` or `incidence_limbs` in the same function. None stores it. The lift can move inside these unambiguously: the producer returns `NurbsCurve2<f64>`, and the certificate enters it through the net entry and composes it there.
- **The pcurve mint**: `FittedLane::general_image` → `pcurve_cache::general_image_lane` → `topo::pcurves::mint::derive_general_image`, called from `nurbs_iso_derive`'s `general` lane. The result is wrapped as `ChartImage::Image { pcurve: Pcurve::General(Arc<NurbsCurve2<T>>) }` and handed to `walk_cycle` as a walk item. `walk_cycle` decides every joint at `T` on it: `decide_joint(chart, image.pcurve(), …)`, `arrived.pcurve().eval(prev.exit)`, `ChartPeriods`, and the loop's winding. Only after the walk does pass 2 (`certify_walked` → `fitted_door` → `PcurveCache::certify_stated_image` → `certify_general`) run the image's check. So the image is read and decided on at `T` before its door admits it, which DL5.2 rules out ("`f64` by type until one door admits it").
- **The winding read**: `topo::pcurves::tier3::read_loop`, under `loop_windings` and the section certificate's W2 (`boolean::ops::ChartCache::describes`). It walks the same derivation (`walk_halves`). It certifies only the rows whose `certifying_door()` is not `Fitted`: a `General` fit is skipped. It then reads the fit for joint room (`Orbit::of(chart, w.pcurve())`, `joint_has_room`). This pass decides on the proposal at `T` and never admits it.

**The question.** Keeping the mint's fit `f64` until its door means one of the following:

- **(a) Admit at derivation.** `general` calls a net door (`certify_general` taking the `f64` net) and returns `ChartImage::Certified`, as the arc-rim lane already does with `PcurveCache::certify`. What moves: a `General` image's certificate refusal is then a walk item's refusal, raised in cycle order before later items are read, so a face with both a joint miss and a certificate refusal reports whichever comes first in the cycle rather than the miss. The winding read starts certifying `General` rows, so `loop_windings` and W2 can refuse where they read a winding today, and pay a fitted certificate per such row.
- **(b) The walk reads the proposal at `f64`.** `ChartImage` gains an `f64` proposal arm, and `walk_cycle`, `decide_joint`, `ChartPeriods` and `joint_has_room` read it as a place or as `f64` structure. That redesigns the walk's reader trait (`WalkImage::pcurve() -> &Pcurve<T>`), and the joint decisions would have to rest on something other than a `T` image.
- **(c) Something else**: for example, the winding read stops reading `General` rows, or refuses on them, as the dual's winding read refuses today for want of the lane.

DL5.2's text reads closest to (a) for the mint. It says nothing about a pass that reads a proposal without admitting it (the winding read), and (a) changes what that pass refuses. That is a decision for this row, not for an implementer.

**The brief's other measures**, for whoever builds this:

- Stated vs fitted at `certify_general`. The production fit is the mint's `derive_general_image` only. Every other `Pcurve::General` on main is stated at `T` by a construction or a description: `boolean/reduce.rs`, `merge_faces.rs`, `props/quad_lane.rs`, `step-import` adopt, `sweep` loft, the `injective.rs` rows. All of them reach the same door through `certify_stated_image`. Among the test callers, `general_climb_rows.rs` and `pair_section/spline_implicit/rest_rows.rs` hand it a fit (`general_image`). `spline_door_rows.rs`, `tests/stated_general_image_mint.rs` and `sweep/tests/r1_p2_probes.rs` hand it a stated net. `certify_fitted` has no production caller; `Pcurve::Fitted` is built only in tests (`clearance.rs`, `injective.rs`, `test_support_fixtures.rs`, `sweep/tests/split_edge_fitted_rows.rs`).
- No dual reaches a door with a fit. `derive_general_image` returns `FittedLaneUnsupported` where `T::fitted_lane()` is `None`, and the producers are bounded `CertifiedEnclosure`. A separate fit door taking `f64` therefore changes nothing a dual runs at the stated door (`RowDoor::Stated` with `lane: None`), so BOXFINISH's dual-door row is not touched.
- PR 9200 is open, not landed, so `mint::computed_foot`'s marker is still owed to `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door`. 9200's `decide_admit` takes an `Encloses`. A net entry beside it takes none: its check is the certificate.
- `geom-core` cannot name `NurbsCurve2` (it lives in `geom`). So the net entry in `geom_core::solved` is generic over the net: it hands the caller's builder the computed-value lift, runs the caller's check on what it built, and returns the built net as `Admitted` with the check's bound (the envelope). `Admitted`'s bound is `Reach` today, so it would need a bound parameter or a sibling type.

## Settled for this unit, 2026-12-13 (SCALAR orchestrator, both designers agreeing; DL5.2 and C4 decide it)

The fit is admitted where it is derived: `FittedLane::general_image` fits at `f64` and hands the net to `PcurveCache::certify_general` (the `f64` door, taking the lane itself), and the mint's general lane returns `ChartImage::Certified`. The walk and every other reader of the derivation read only the admitted row. The winding read (`tier3::read_loop`) certifies every walked row through the minting pass's second pass with the fitted door. Built in PR 9209. Measured movement: the in-band carriers' derivation now answers the general lane's in-band refusal where it answered the unadmitted image (seven rows in `topo` and `sweep`); W2 on a cylinder face with a fitted carrier reads its winding (`charttail`'s row closed); the editor-core corpus's node errors and check findings are unchanged.

Not this unit: an admitted fit as a variant of its own (`Fitted` holding `T::Admits`, `General` for stated nets only), which DL5.3 asks for and which changes PCURVE-UNIFY U2, goes to Ev. `mint::computed_foot` (PR 9200 moves its marker here) is the same class and is left while 9200 is open.

## Closed (2026-12-14, PR 9209)

A fitted chart image is a proposal, `f64` by type until the door of the check that admits it. `on_carrier_domain` is gone.
- **The net entry** `geom_core::solved::admit_net` is the one place a fitted net enters the scalar.
  - Its check's result must be a sealed `NetCertificate`.
  - Its builder takes a `NetLift` token that only the entry constructs.
  - `from-computed-sites.sh`'s `ENTRY` rule censuses its callers and certificates. The census's blind spots are named in its header and on `work/ciw/token-censuses-in-scripts-gates-are-blind-to-a-use-as-rename.md`.
- **The edge certificates** admit their fit through the entry: the residual, incidence and pair lanes.
- **The pcurve mint** fits and admits in one lane call (`FittedLane::general_image` → `PcurveCache::certify_general`). The walk sees `ChartImage::Certified`, and the winding read certifies every walked row through `certify_walked`.
- **No fit is lifted outside a door**, and this row's owed `from_computed` marker is gone.
- `Pcurve::Fitted` and `certify_fitted` were left as they were. Holding an admitted fit in `T::Admits` as an arm of its own is `an-admitted-fit-is-a-pcurve-arm-of-its-own`, on Ev's rulings on PRs 9208 and 9223.
