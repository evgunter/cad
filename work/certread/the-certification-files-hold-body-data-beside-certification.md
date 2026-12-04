---
id: the-certification-files-hold-body-data-beside-certification
kind: issue
title: pcurve_cache.rs, certify.rs, projected.rs and ssi/certify.rs hold a body's data beside its certification, so the Certifies gate cannot list them
status: open
opened: 2026-11-20
priority: P1
cost: H
parent: from-computed-claims-a-zero-tangent-at-a-dual
---


Found building `certification-interiors-are-closed-to-a-dual-by-a-marker-bound`, 2026-11-20. Measured by type-check, not by instantiation: the bound was written and `cargo check -p geom-brep` read.

## What

`scripts/gates/certification-interiors.sh` holds a listed file's every generic item to `Certifies`. The unit opened its list with five files. Four of them cannot be listed as they stand, because each declares types a dual body holds or names:

- `crates/geom-brep/src/pcurve_cache.rs`: `Pcurve`, `PcurveCache`, `ChartImage`, `Channel`, `ChartWindow`, `PcurveCertificate`, `FocalImage`, `SpiricImage`, `HeldLine` and their evaluation methods, beside the four checks and the incidence readers.
- `crates/geom-brep/src/certify.rs`: `EdgeCurve`, `EdgeCurveSpec`, `Certificate` and the minting doors, beside `run_checks` and the lane types.
- `crates/geom-brep/src/pcurve_cache/projected.rs`: `ProjectedImage` (a `Pcurve::Projected` payload) and its frame methods, beside `run_projected_checks` and the envelope.
- `crates/geom-brep/src/ssi/certify.rs`: `SsiTube`, `SsiCertificate`, beside the tube limbs. It also declares items generic over a parameter that is no scalar (`Hull<P>`, `subdivide<P, E>`), which the gate reads as unbounded (its KNOWN GAP 2).

With `Certifies` written on every generic item of the five files (types included), the first wave of refusals in `geom-brep` alone is 421 errors over `edge_nurbs.rs`, `pcurve_cache/closed_bound.rs`, `pcurve_cache/stated.rs`, `description.rs`, `row_contact.rs`, `dihedral_side.rs`, `dihedral.rs`, `pcurve_cache/patch.rs`, `pair_section.rs`, `fitted_lane.rs`, `props/curved.rs`, `props/quad/projected_edge.rs`, `ssi.rs`, `conic_bend.rs`: construction code reading `Pcurve::eval`, `PcurveCache::pcurve`, `EdgeCurve::carrier`, `EdgeCurve::params`, `Channel::winding`, `ChartImage::into_pcurve`, `ProjectedImage::chart`.

With `Certifies` written on the functions only of `projected.rs` and `ssi/certify.rs` (types left alone), the callers that do not already certify are, in `geom-brep`: `pcurve_cache::chart_image`, `chart_iso_family`, `PcurveCache::certify`, `PcurveCache::certify_projected`, `PcurveCache::recertify`, the `over` constructor beside them, `edge_nurbs::tube_image` and `edge_nurbs::edge_piece`, and `ProjectedImage`'s own methods (`piece_span`, `frame_box_on`, `tube_box`, `window`, `over`). The callers that already carry a certifying bracket door and would only gain the name: `residual_nurbs_limbs`, `plane_nurbs_incidence`, `nurbs_pair_limbs`, `analytic_rung3`, `twin_span_hulls`, `limb2_offset_sup`, `fitted_lane`, `ssi::certify_rung3`. `topo` was not read in this pass.

## What it asks

Each file apart into the data a body holds (bounded by what the data means, a dual included) and the certification that reads it (bounded `Certifies`, listed in the gate). The four are other programs' ground (`work.py territory`: `pcurve_cache.rs` PCERT, `certify.rs` SELECT, `ssi/certify.rs` SSIARITH and SSIEDGE), so the split is theirs to schedule or to hand over.

Not checked: which of the first-wave callers a dual instantiates today, as opposed to admits by bound.

## What is left, as of the fix pass on PR 7190 (2026-11-20)

Closed since this was filed: the lane traits are sealed, and a function that runs with a lane in hand is declared over `Certifies` and takes the lane type (`run_fitted_checks`, `PcurveCache::certify_fitted`, `certify_stated_bound`, `run_checks`; in topo the `rederive` family, `region_carries` and `enclosed_winding_with`). `scripts/gates/certification-interiors.sh` fails any function in any crate that takes a lane by value through its holder (`impl …Of<T>`, `T::…Lane`) at a bound a dual meets; its one argued exception is `verbs`' `Shell::run_shell`, the seat's door, whose fourth argument has no values at a dual. The gate credits a sole `CertifiedBounds` or `CertifiedEnclosure`, so a file closed that way can be listed whole.

Still open, and it is this row:

(a) **Certification that runs at a dual with no lane at all.** `PcurveCache::certify` and `PcurveCache::certify_projected` are `T: Decide` and build a certificate for a projected row on the plane and conic arms without asking for a lane ("a circle's projected row certifies here at every scalar", `pcurve_cache.rs`, `certify`'s doc); `projected::projected_envelope` builds the envelope terms on those arms the same way. One reviewer of PR 7190 built both doors at `Dual64`. The lane is asked only on the net arm (`projected_hull`). Closing it is a choice the row's owner makes: either those arms move behind the fitted lane (a dual then refuses a projected row it certifies today), or a dual's projected row is said to carry no certificate, as its edges do (`Real::Carries`).

(b) **Unmeasured: which of these a dual instantiates today.** Everything above is by bound. Nobody has built a dual test binary and read its mono items for `certify`, `certify_projected`, `projected_envelope`, `chart_image`, `chart_iso_family`, `edge_nurbs::{tube_image, edge_piece}` or `ProjectedImage`'s methods. It prices (a): a routine no dual build reaches takes the bound for free.

(c) The four files themselves, apart into data and certification, so each certification half is listed whole.

## What the pcurve-door unit measured, 2026-12-02

`work/scalar/the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal` took (a) and (c) as its own and stopped before changing code; its "Measured, 2026-12-02" section holds the detail. For this row:

- (b), by type-check and not by instantiation: with `Certifies` on the incidence readers, the derive doors and `PcurveCache`'s certify doors, `geom-brep`'s lib is left with five `T: Decide` construction sites calling them (`canonical_of`, `mint_checks`, `row_certifies`, `analytic_shared_row`, `exact_arc_rim`), and nine interior functions take the bound for free.
- (a) and (c) are unchanged. They wait on how generic construction reaches a scalar's certifying door, the question that unit stopped on.
- `pcurve_cache/spline_incidence.rs` cannot be listed whole as it stands: its `Carry`, `Cell`, `Cut` and `refined` are read by `curve_face/line_patch.rs` and `curve_face/composite/walk.rs`.

## What the pcurve-door unit's first slice did, 2026-12-03

`[ev]` PR 8100 answered how generic construction reaches a certify half: through the scalar (`geom_core::Real::certified`, `geom_core::Certification`). The first slice of `work/scalar/the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal` landed that bridge with one door on it, tier 3's re-certification of a stored row (`geom_brep::RowAtRest`). For this row:

- (a) is open as it was at the mint: `PcurveCache::certify` and `certify_projected` are still `T: Decide`, and a dual still builds a certificate through them. What closed is one caller: a dual's at-rest pass no longer runs `PcurveCache::recertify`, so it no longer certifies a projected (or any) row again at rest. The choice (a) left to its owner is made by DL5.3 as ruled: a dual's row carries no certificate, as its edges do.
- (b) is still unmeasured by instantiation.
- (c) is untouched: no file was split, and none of the four was listed. `RowAtRest` and its `impl Certification` sit in `pcurve_cache.rs` beside the door they call.

What is left, and what it waits on, is that unit's "First slice" section.
