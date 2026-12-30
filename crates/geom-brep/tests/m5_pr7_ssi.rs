//! **M5 PR 7 acceptance** — rung 3 of the C1 ladder: march-then-certify
//! with in-op exhaustiveness (spec §6).
//!
//! The rows, in the spec's order:
//!
//! 1. **Shape (iv), the milestone's signature.** A planted fixture whose
//!    whole intersection is two *interior* loops that touch no domain
//!    boundary: boundary-curve seeding provably cannot reach either, and
//!    a marcher launched from one of them finds exactly one. Both are
//!    found — because the subdivision enumerated them — and both certify.
//! 2. **The found-AND-floor-refused variant.** The same fixture with the
//!    accounting floor clamped above the certified tube radius: the
//!    branches are still found, and the operation nonetheless refuses
//!    `SsiExhaustivenessInconclusive` rather than claim they are all of
//!    them. Never silence, in both directions.
//! 3. **Shape (iii) substrate.** A directly-authored NURBS wall cut by a
//!    plane: marched in ℝ⁴, fitted, all three limbs.
//! 4. **The OQ4 demonstration.** The ℝ⁴ trace's two pcurves are
//!    coordinate projections of one parameterized object, so
//!    `|S(P(t)) − C(t)| ≤ ε` holds on the **carrier's own parameter** at
//!    the PR 6 cache schedule — the parameter-identity contract, checked
//!    the way PR 6's door checks it.
//! 5. **The corrupted-cache limb rows.** Each limb refuses separately.
//! 6. **The σ₂-sliver row**, refusing toward C7.
//! 7. **The closure trio**, exercised as verdicts: a closed loop, a
//!    boundary-terminated branch, and the tangent-match arm.
//! 8. **Idealized vs realized**, the T4 differential pin.
//!
//! Beside them, and not in the spec: **the sweeps' never-silence
//! doors** — the refusal sites in `ssi/exhaust.rs` and the chart-speed
//! mint (`ssi/enclose.rs`) that makes the sweep's floor meaningful. Their own
//! block below carries the grid of doors, which rows sit in which cell,
//! and which cells still have none.
//!
//! # Two SSI operations, not ten (the test-cost audit)
//!
//! Rows 1, 5 and 8 — plus the fit-budget row, the accounting receipt and
//! the dedup row — are all questions about ONE `cylinder_sphere_ssi`
//! call on the planted fixture, and rows 3 and the corrupted-pcurve half
//! of row 5 are questions about ONE `plane_nurbs_ssi` call on the
//! substrate wall. nextest runs one process per test, so the `OnceLock`s
//! that claimed to compute each fixture "once per process" shared
//! nothing and the suite paid each operation once PER ROW. There is now
//! one test per fixture:
//! [`the_planted_fixture_is_found_certified_limbed_accounted_and_deduplicated`]
//! and
//! [`shape_iii_the_wall_cut_certifies_all_three_limbs_and_refuses_a_corrupted_pcurve`].
//! Each labels every assertion with the property it belongs to, so a
//! merged failure still names what broke; each retired row's name is
//! recorded on the merged row's doc comment. [`shape_iii_bit_replay`]
//! deliberately keeps its own test — it runs the operation TWICE and the
//! second run is its whole content.
//!
//! **What the never-silence block costs, since that audit binds
//! whoever adds to this file.** Six rows, nine SSI operations, four
//! of them on the substrate wall the audit merged rows to stop paying
//! for. They are not mergeable on that fixture, and the reason is the
//! audit's own criterion: the merged rows above are *several questions
//! about one outcome*, so one call answers them all, whereas each row
//! below is a question about **which door answered**, and a door
//! answers by ending the operation. Two rows cannot share a call when
//! each one's content is that the call stopped somewhere different.
//! The mode pins are the only genuinely shared work, and the two
//! cell-budget rows now share one helper rather than one call.
//!
//! A row whose numbers are measured at the battery's ε stands down at
//! any other ε through `test_utils::vacuity::stood_down`, which says so
//! by name; the retired `fixture_or_return!` / `carrier_or_return!`
//! macros returned green in silence, which is the honesty gap this suite
//! closes.
//!
//! **Planted quantities are stated in metres, not in multipliers.** The
//! accounting floor is `SSI_FLOOR · band.zero() · floor_scale`, so a
//! literal `floor_scale` names a different width at every ε. Every floor
//! fixture in this file states its width and converts through
//! [`SsiDomain::floor_scale_for`] — the inverse of `SsiDomain::floor`,
//! which is where the identity lives rather than in a comment.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use crate::shared::surf;
use crate::shared::tol::{band, eps};
use geom::{Curve3, NurbsCurve3};
use geom::{NurbsSurface, Surface};
use geom_brep::CERT_SAMPLES;
use geom_brep::ssi::BranchEnd;
use geom_brep::ssi::{
    self, ChartAxis, ChartCorner, ChartEnd, ChartSide, ChartSpeedRefusal, RefineStop, RefusedRound,
    ResidualTrend, RoundMargin, SSI_FLOOR, SSI_MAX_CELLS, SSI_MAX_STEPS, SSI_SEED_FLOOR,
    SSI_TUBE_RADIUS, SsiBoundaryContact, SsiDomain, SsiError, SsiLimb, SsiOperand, SsiTube,
};
use geom_core::spline::KnotVector;
use geom_core::test_support::fixture_lever;
use geom_core::test_support::upper;
use geom_core::{Margin, Point3, Vec3};
use test_utils::vacuity;

/// The accounting floor the floor-clamped fixture plants, **in metres**
/// — far wider than any certifiable tube radius on that pair, and the
/// same width at every ε of the battery.
const FLOOR_CLAMP_METRES: f64 = 0.1;

/// A margin the resolved band calls **definitely positive**, at any ε.
///
/// The battery runs this suite at ε ∈ {1e-6, 1e-9, 1e-12} and at the
/// interval scalar, so every probe value and every planted corruption
/// has to be placed *relative to the band the run resolved*, never at a
/// literal that happens to straddle the default one. `Band::linear(Tol::witness())`
/// puts `zero` at ε and `escalate` at K·ε; these three helpers name the
/// three regions.
fn definitely_positive() -> f64 {
    band().escalate() * 100.0
}

/// A margin inside the F6 escalation band at any ε — strictly between
/// `zero` and `escalate`, placed at their midpoint so no rounding of K
/// can push it out either side.
fn inside_the_band() -> f64 {
    0.5 * (band().zero() + band().escalate())
}

/// The distance from `p` to the carrier **as a set**, measured honestly
/// on a closed curve.
///
/// `NurbsCurve3::project` converges to a *stationary* point of the
/// distance and says so in its own docs; on a closed carrier a foot
/// near the seam can settle at the clamped domain end and report a
/// residual three orders too large (5.6e-4 m where the true distance is
/// ~0, observed at ε = 1e-6). That is the projection being honest, not
/// wrong — but a differential row that took it at face value would be
/// measuring the projection, not the two steppers. So: a fixed coarse
/// parameter scan picks the seed, Newton refines from there, and the
/// scan's own minimum is kept as the fallback bound. Where that seed is an
/// end of the domain Newton runs from the other end as well, since the foot
/// may lie on either side of a closed carrier's seam.
fn distance_to_carrier(carrier: &NurbsCurve3<f64>, p: Point3<f64>) -> f64 {
    let (t0, t1) = carrier.domain();
    let n = 8 * carrier.control().len();
    let mut best = (t0, f64::INFINITY);
    for i in 0..=n {
        #[allow(clippy::cast_precision_loss)]
        let t = t0 + (t1 - t0) * (i as f64 / n as f64);
        let d = (carrier.eval(t) - p).norm();
        if d < best.1 {
            best = (t, d);
        }
    }
    let seeds = if best.0 <= t0 || best.0 >= t1 {
        vec![t0, t1]
    } else {
        vec![best.0]
    };
    seeds
        .into_iter()
        .filter_map(|t| carrier.project_from_seed(p, t).best)
        .fold(best.1, |least, foot| least.min(foot.distance))
}

// ---------------------------------------------------------------------
// Shape (iv): the planted two-interior-loop fixture
// ---------------------------------------------------------------------

/// The unit sphere at the origin.
fn sphere() -> Surface<f64> {
    surf::sphere(1.0)
}

/// A thin cylinder threaded through the sphere, offset from the axis so
/// the locus is a genuine quartic and not a pair of exact circles.
///
/// Because `radius + offset = 0.11 < 1`, the cylinder wall never reaches
/// the sphere's equator: the intersection is **two disjoint small loops**
/// near the poles (`z ≈ ±0.996`, each about 0.5 m long), and *nothing*
/// else. Neither touches the session slab's boundary, so
/// boundary-curve×surface seeding — the only seeding a marcher gets for
/// free — finds nothing at all. This is the classic silent disaster the
/// banked principle names, planted deliberately.
fn threaded_cylinder() -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.03, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(0.08, geom_core::Tol::witness()),
    }
}

/// The ℝ³ arm's tube radius, in metres: the cylinder × sphere lane
/// proves a spatial tube, and a chart tube there is a routing defect.
fn spatial_radius(cert: &geom_brep::SsiCertificate) -> f64 {
    match cert.tube {
        SsiTube::Spatial { radius, .. } => radius,
        SsiTube::Chart { .. } | SsiTube::TwoChart { .. } | SsiTube::WholeChart => {
            panic!("the ℝ³ arm proved a chart tube: {cert:?}")
        }
    }
}

fn slab() -> SsiDomain {
    SsiDomain {
        center: Point3::new(0.0, 0.0, 0.0),
        half_extent: 1.5,
        extent: 2.0,
        floor_scale: 1.0,
    }
}

/// **The planted fixture, built ONCE, and every row that reads it.**
///
/// Seven rows until the test-cost audit, all of them questions about
/// the SAME `cylinder_sphere_ssi` call on the SAME planted shape:
///
/// | retired row | block below |
/// |---|---|
/// | `shape_iv_both_interior_loops_are_found_and_certified` | `SHAPE-IV` |
/// | `the_accounting_receipt_is_bounded_and_reported` | `RECEIPT` |
/// | `a_good_carrier_certifies_all_three_limbs` | `LIMBS` |
/// | `corrupting_a_carrier_grossly_fails_the_on_locus_limb` | `LIMB-1` |
/// | `a_between_samples_excursion_is_caught_by_the_hull_limb_alone` | `LIMB-2` |
/// | `a_seed_refining_onto_a_found_branch_does_not_mint_a_duplicate` | `DEDUP` |
/// | `idealized_and_realized_steppers_agree_on_the_locus_they_trace` | `DIFFERENTIAL` |
///
/// # Why one row and not eight
///
/// A rung-3 intersection at ε = 1e-9 legitimately produces a carrier
/// with several hundred control points (the geometry's own requirement:
/// a cubic needs that many spans to stay inside ε on a loop of 0.08 m
/// radius), and nextest runs ONE PROCESS PER TEST, so a memo shares
/// nothing across rows: seven rows paid the operation seven times per ε
/// row for one operation's worth of coverage.
///
/// What the split bought and a merged row cannot is failure ISOLATION:
/// seven independent properties now surface under one test id. So every
/// assertion NAMES its property — `SHAPE-IV`, `RECEIPT`,
/// `LIMBS`, `LIMB-1`, `LIMB-2`, `DEDUP`, `DIFFERENTIAL` — and the
/// message alone says which one broke. Keep that discipline when adding
/// assertions here.
///
/// The battery runs at ε ∈ {1e-6, 1e-9, 1e-12}. The step rule spaces
/// samples as `ε^{−1/4}`, so this 0.08 m loop wants ~126 samples at
/// 1e-6, ~570 at 1e-9 and ~4000 at 1e-12, every row inside the branch's
/// step budget, so every row certifies.
#[test]
fn the_planted_fixture_is_found_certified_limbed_accounted_and_deduplicated() {
    let (s, c) = (sphere(), threaded_cylinder());
    let out = match ssi::cylinder_sphere_ssi(&c, &s, slab(), band()) {
        Ok(o) => o,
        Err(e) => panic!("unexpected: {e}"),
    };
    println!(
        "EPS-ROW planted fixture @ eps = {:e}: CERTIFIED — {} branches, {} seeds",
        eps(),
        out.branches.len(),
        out.seeds
    );

    // ---- TUBE-LEVER: limb 3's clearance is a least sine over the tube,
    // levered by the feature extent alone. A sine levered by the
    // cylinder's radius, the pair's shorter curvature radius, could not
    // exceed that radius. Read at ε 1e-9, where the loops' spans are short
    // enough for the sine over the tube to tell the two apart: a longer
    // span's box holds more of the turn, so its least sine is less.
    let fine = ssi::cylinder_sphere_ssi(&c, &s, slab(), band_at(1e-9))
        .unwrap_or_else(|e| panic!("TUBE-LEVER: at ε 1e-9: {e}"));
    for b in fine.branches.iter() {
        assert!(
            b.certificate().tube_transversality > 0.08,
            "TUBE-LEVER: the tube's clearance {:e} m is no more than the cylinder's \
             radius, so a curvature radius levered it, not the extent",
            b.certificate().tube_transversality
        );
    }

    // ---- SHAPE-IV: both interior loops are found AND certified -----
    assert_eq!(
        out.branches.len(),
        2,
        "SHAPE-IV: expected two interior loops, got {} (exhaustiveness {:?})",
        out.branches.len(),
        out.exhaustiveness
    );
    for b in out.branches.iter() {
        assert_eq!(
            b.end,
            BranchEnd::Closed,
            "SHAPE-IV: an interior loop must close"
        );
        // The full three-limb certificate rode along.
        assert!(
            b.certificate().on_locus_max <= eps(),
            "SHAPE-IV: {:?}",
            b.certificate()
        );
        assert!(
            b.certificate().hull_sup <= eps(),
            "SHAPE-IV: {:?}",
            b.certificate()
        );
        assert!(
            b.certificate().tube_boxes >= 1,
            "SHAPE-IV: {:?}",
            b.certificate()
        );
        // MARCH-TOL: the tolerance the carrier was actually GENERATED
        // at, read off the branch the door returned.
        //
        // The end-to-end counterpart of the `MarchTol` unit rows. Those
        // test the derivation as a pure function; this one tests the
        // door, which is where the divergence would be reintroduced —
        // a certifying door minting its own decoupled generator
        // tolerance is one line, changes no public signature, and every
        // other assertion in this file stays green through it. This
        // receipt does not, and the seam refuses before it is even
        // reached.
        assert_eq!(
            b.march_tol,
            band().zero(),
            "MARCH-TOL: the carrier was generated at {:e} m while the run is banded \
             at {:e} m — the certificate and the generator disagree about ε",
            b.march_tol,
            band().zero()
        );
        // TUBE-FLOOR: the certified tube is stated in the RUN's ε.
        //
        // This row exists to go red when the *guarantee degrades*, not
        // only when it is violated. The tube ladder's floor is
        // `SSI_TUBE_RADIUS · ε`, and ε here means the band's — the same
        // number the limbs' trileans decide against. Feed the ladder a
        // tolerance finer than the run's and the floor drops with it:
        // a thinner tube certifies, the uniqueness theorem shipped
        // under `SsiCertificate` gets weaker, and every existing
        // assertion above still passes, because they are all monotone
        // in the easy direction. This one is not.
        assert!(
            spatial_radius(b.certificate()) >= SSI_TUBE_RADIUS * band().zero(),
            "TUBE-FLOOR: a tube of {:e} m is below the run band's own floor \
             ({} · {:e} m) — the certificate was obtained at a finer tolerance \
             than the one it is banded at: {:?}",
            spatial_radius(b.certificate()),
            SSI_TUBE_RADIUS,
            band().zero(),
            b.certificate()
        );
        assert!(
            b.certificate().tube_transversality > 0.0,
            "SHAPE-IV: the uniqueness tube must have positive headroom: {:?}",
            b.certificate()
        );
        // The witness is carrier(mid), unchanged from M2.
        let n = &*b.net();
        let (t0, t1) = n.domain();
        let mid = n.eval(0.5 * (t0 + t1));
        assert!(
            (b.witness - mid).norm() < 1e-15,
            "SHAPE-IV: the witness is carrier(mid)"
        );
    }
    // The two loops are near opposite poles, so they are genuinely
    // distinct components and not the same one found twice.
    let z: Vec<f64> = out.branches.iter().map(|b| b.witness.z).collect();
    assert!(
        z[0] * z[1] < 0.0,
        "SHAPE-IV: expected one loop per pole, got {z:?}"
    );
    // The never-silence receipt.
    assert!(
        out.exhaustiveness.excluded > 0,
        "SHAPE-IV: {:?}",
        out.exhaustiveness
    );
    assert!(
        out.exhaustiveness.accounted > 0,
        "SHAPE-IV: {:?}",
        out.exhaustiveness
    );
    assert!(out.seeds >= 2, "SHAPE-IV: seeds = {}", out.seeds);

    // ---- RECEIPT: the exhaustiveness contract is also AFFORDABLE ----
    //
    // A subdivision that must refine to ε along the whole locus is a
    // hang, not a proof. What makes it terminate is the certified tube
    // radius — cells are accounted at the geometry's own scale — so
    // this block pins both the accounting numbers and the radius they
    // depend on, and would fail loudly if the tube ladder ever started
    // bottoming out.
    let e = out.exhaustiveness;
    println!("exhaustiveness = {e:?}, seeds = {}", out.seeds);
    for b in out.branches.iter() {
        println!("certificate = {:?}", b.certificate());
    }
    assert!(e.examined > 0, "RECEIPT: {e:?}");
    assert_eq!(
        e.examined,
        e.excluded + e.accounted + e.refined,
        "RECEIPT: the receipt must add up: every cell excluded, accounted, or split"
    );
    assert!(
        e.excluded > 0 && e.accounted > 0,
        "RECEIPT: both terminal states must be exercised: {e:?}"
    );
    assert!(
        e.examined < 100_000,
        "RECEIPT: the accounting should terminate at the tube's scale, not at ε: {e:?}"
    );

    // ---- The corrupted-cache limb rows, on the fixture's own carrier
    let first = &*out.branches[0].net();
    let carrier: NurbsCurve3<f64> = first.clone();

    // LIMBS: the carrier the operation produced re-certifies, all three.
    let cert = certify_against(&carrier).expect("LIMBS: the branch this came from certified");
    assert_eq!(cert.samples, CERT_SAMPLES, "LIMBS: the PR 6 schedule");
    assert!(
        cert.hull_sup <= eps(),
        "LIMBS: hull sup {:e}",
        cert.hull_sup
    );
    assert!(
        cert.tube_transversality > 0.0,
        "LIMBS: tube margin {:e}",
        cert.tube_transversality
    );

    // LIMB-1: a gross corruption fails the on-locus limb.
    //
    // A hundred escalation-bands' worth of displacement: whatever ε the
    // run resolved, the schedule sees this immediately. A literal
    // (a micron, say) is definitely-outside only at the default ε and
    // silently *inside* limb 1 at ε = 1e-6, where the row would then be
    // asserting the kernel is wrong for being right.
    //
    // The whole carrier is moved, so every sample is off by all of it. One
    // control point's weight at the sample nearest it is what the knots
    // make it, and with few of them can be a hundredth.
    let up = Vec3::new(0.0, 0.0, definitely_positive());
    let bad = carrier.map_points(|p| p + up);
    match certify_against(&bad) {
        Err(SsiError::CertificateLimb { limb, margin }) => {
            assert_eq!(limb, SsiLimb::OnLocus, "LIMB-1: margin = {margin}");
        }
        other => panic!("LIMB-1: expected limb 1 to refuse, got {other:?}"),
    }

    // LIMB-2 (C2.2's whole reason to exist): a displacement small
    // enough that the nine-point schedule still passes, but large
    // enough that the certified control-hull bound does not. The
    // sampled max steers; the hull bound certifies.
    //
    // Deliberately NOT the middle: a control point at the parameter
    // midpoint sits on a schedule sample, so its bump would be seen by
    // limb 1 and the row would be testing nothing. Three sixteenths
    // lands between samples 1 and 2 of the nine.
    // The control point is the one that stands nearest there, by the
    // average of the knots it is weighed over: the spans are not even, so
    // its place in the list says nothing of where it is.
    let (t0, t1) = carrier.domain();
    let between = t0 + (t1 - t0) * 3.0 / 16.0;
    let (degree, knots) = (carrier.degree(), carrier.knot_values().values());
    let off = |i: &usize| {
        let over = &knots[i + 1..=i + degree];
        (over.iter().sum::<f64>() / over.len() as f64 - between).abs()
    };
    let n = (0..carrier.control().len())
        .min_by(|a, b| off(a).total_cmp(&off(b)))
        .unwrap();
    let mut found = None;
    // A deterministic ascending scan — the planted excursion is looked
    // for, not guessed at.
    for k in 1..=200u32 {
        let d = eps() * 0.05 * f64::from(k);
        let bad = displaced(&carrier, n, d);
        match certify_against(&bad) {
            // Limb 2 refuses on its bound, or on its composite's value
            // at a break against either operand, which subdividing the
            // bound reads past ε.
            Err(SsiError::CertificateLimb {
                limb:
                    SsiLimb::HullSup
                    | SsiLimb::HullSupChart
                    | SsiLimb::HullValue
                    | SsiLimb::HullValueChart,
                margin,
            }) => {
                found = Some((d, upper(margin)));
                break;
            }
            // A hull bound that lands just ABOVE ε is inside the
            // escalation band, so limb 2 speaks as an F6 escalation
            // rather than a definite refusal, naming the same limb.
            Err(SsiError::CertificateEscalated {
                limb:
                    SsiLimb::HullSup
                    | SsiLimb::HullSupChart
                    | SsiLimb::HullValue
                    | SsiLimb::HullValueChart,
                ref cause,
            }) if matches!(
                cause.decided::<geom_brep::SectionLimbRead>(),
                Some(
                    geom_brep::SectionLimbRead::HullSup
                        | geom_brep::SectionLimbRead::HullSupChart
                        | geom_brep::SectionLimbRead::HullValue
                        | geom_brep::SectionLimbRead::HullValueChart
                )
            ) =>
            {
                found = Some((d, f64::NAN));
                break;
            }
            // Still inside both limbs, or already gross enough to trip
            // limb 1 — keep scanning / stop.
            Ok(_) => {}
            Err(SsiError::CertificateLimb {
                limb: SsiLimb::OnLocus,
                ..
            }) => break,
            // The scan walks a displacement across ε, so the schedule's
            // own trilean legitimately lands in the escalation band on
            // the way past: that is limb 1 speaking, and the scan is
            // over.
            Err(SsiError::CertificateEscalated {
                limb: SsiLimb::OnLocus,
                ref cause,
            }) if cause.predicate == geom_brep::SectionLimbRead::OnLocus.erased() => {
                break;
            }
            Err(e) => panic!("LIMB-2: unexpected refusal while scanning: {e}"),
        }
    }
    let (d, value) = found.expect(
        "LIMB-2: no displacement made the hull bound refuse while the sampled schedule \
         still passed — either the hull bound is not tighter than the schedule, or the \
         scan range is wrong; both are defects worth failing on",
    );
    assert!(
        value.is_nan() || value > eps(),
        "LIMB-2: the hull bound must exceed ε: {value}"
    );
    // And the same displacement passes limb 1 on its own schedule.
    let bad = displaced(&carrier, n, d);
    let (t0, t1) = bad.domain();
    for i in 0..CERT_SAMPLES {
        let t = geom_brep::sample_param(t0, t1, i);
        let r = geom_brep::implicit_residual(&c, bad.eval(t)).abs();
        assert!(
            r <= eps(),
            "LIMB-2: the schedule must NOT see it: sample {i} = {r}"
        );
    }

    // ---- DEDUP: the dedup guards the LANDING point, not the seed ----
    //
    // This block builds the case that distinguishes them: a point well
    // outside every tube (so the old location test would have let it
    // through) whose Newton refinement lands squarely on a branch
    // already found.
    assert_eq!(
        out.branches.len(),
        2,
        "DEDUP: the fixture has two components"
    );
    let radius = spatial_radius(out.branches[0].certificate());
    // A point off the locus by several tube radii — a tube box is the
    // span hull padded by exactly `radius`, so nothing contains this.
    let off = out.branches[0].witness + Vec3::new(0.0, 0.0, 3.0 * radius);
    assert!(
        carrier.project(off).best.unwrap().distance > radius,
        "DEDUP: the probe must start outside every tube or the row proves nothing"
    );
    // Marched from there, it re-traces the branch that already exists:
    // Newton pulls the seed onto the locus first, and the component it
    // lands on is the one already found. Under the old seed-LOCATION
    // dedup this seed passed the filter and this trace became a second
    // `SsiBranch` for one component.
    let (pts, end) = ssi::idealized_trace_r3(&c, &s, off, slab(), band())
        .expect("DEDUP: the off-locus probe refines onto the locus");
    assert_eq!(
        end,
        BranchEnd::Closed,
        "DEDUP: it re-traced a closed component"
    );
    for (i, p) in pts.iter().enumerate() {
        assert!(
            carrier.project(*p).best.unwrap().distance <= radius,
            "DEDUP: sample {i} of the duplicate trace left the found branch's tube"
        );
    }
    // And the operation minted no duplicate: two components, two
    // branches, witnesses on opposite poles.
    let z: Vec<f64> = out.branches.iter().map(|b| b.witness.z).collect();
    assert!(
        z[0] * z[1] < 0.0,
        "DEDUP: one branch per component, got {z:?}"
    );

    // ---- DIFFERENTIAL: the T4 / PERF-PLAN §4.4 pin ------------------
    //
    // The two steppers place different samples at different arc lengths
    // by construction, so the pin is on the LOCUS: same branch
    // topology, and every idealized sample within the realized branch's
    // own certified band of the realized carrier.
    for b in out.branches.iter() {
        let realized = &*b.net();
        let seed = b.witness;
        let (pts, end) = ssi::idealized_trace_r3(&c, &s, seed, slab(), band())
            .expect("DIFFERENTIAL: the idealized trace");
        assert_eq!(
            end, b.end,
            "DIFFERENTIAL: the two steppers must agree on branch topology"
        );
        // The band the realized branch actually earned, plus a term for
        // the idealized stepper's own Newton residual — both scale with
        // the resolved ε, so this row means the same thing at every row
        // of the battery.
        let tol = b.certificate().hull_sup + 2.0 * eps();
        for (i, p) in pts.iter().enumerate() {
            let d = distance_to_carrier(realized, *p);
            assert!(
                d <= tol,
                "DIFFERENTIAL: idealized sample {i} is {d:e} m off the realized carrier \
                 (band {tol:e})"
            );
        }
    }
}

#[test]
fn a_single_seeded_march_finds_only_one_of_the_two_loops() {
    // The row that makes row 1 mean something: marching is a candidate
    // generator, and a candidate generator launched once returns one
    // candidate. Found-ness comes from the subdivision, not from luck.
    let (s, c) = (sphere(), threaded_cylinder());
    let seed = Point3::new(0.11, 0.0, 0.994);
    let (pts, end) = ssi::idealized_trace_r3(&c, &s, seed, slab(), band()).expect("a seeded trace");
    assert_eq!(end, BranchEnd::Closed);
    // Every sample of the single trace sits on ONE pole's loop.
    assert!(
        pts.iter().all(|p| p.z > 0.0),
        "one march cannot reach the other component"
    );
}

/// The planted fixture with the accounting floor clamped far above any
/// certifiable tube radius: cells along the locus can be neither
/// excluded nor accounted, so the operation refuses instead of
/// reporting an intersection it cannot prove complete.
///
/// **The name states only what the row checks.** It was
/// `..._even_though_branches_were_found`, whose premise the body never
/// verifies and structurally cannot: the row only ever holds an `Err`,
/// and a refusal carries no branch count. Branch-found and branch-free
/// runs reach the identical refusal, so from inside this row the
/// premise is not merely unchecked but undecidable — the reason the
/// all-seeds-fail mode needed its own fixture rather than a widening of
/// this one (see
/// [`an_unseeded_run_refuses_typed_rather_than_receipting_an_unprovable_domain`]).
#[test]
fn the_floor_clamped_planted_fixture_refuses_typed() {
    let (s, c) = (sphere(), threaded_cylinder());
    // One loop's neighbourhood: the row is about the floor, not about
    // finding both components, and a rung-3 op is not cheap.
    let mut d = SsiDomain {
        center: Point3::new(0.03, 0.0, 0.996),
        half_extent: 0.2,
        extent: 0.4,
        floor_scale: 1.0,
    };
    // The clamp is stated in METRES, through the same door as this
    // file's other three floor fixtures. A literal multiplier states a
    // different width at every ε: a fixed `1.0e8` reads 0.1 m only at
    // the compiled default, and at ε = 1e-12 it is 1e-4 m — under which
    // the same fixture, shrunk, returns `Ok` instead of refusing. The
    // premise this row rests on is the floor's width.
    d.floor_scale = SsiDomain::floor_scale_for(FLOOR_CLAMP_METRES, band());
    let err = ssi::cylinder_sphere_ssi(&c, &s, d, band()).expect_err("must refuse");
    let msg = format!("{err}");
    match err {
        SsiError::ExhaustivenessInconclusive(r) => {
            let (cell_width, floor) = (r.cell_width, r.floor);
            assert!(cell_width <= floor, "{cell_width} vs {floor}");
            // The accounting floor is stated in the RUN band's ε and
            // in nothing else — exact equality, so the row goes red the
            // moment a second tolerance is reachable here.
            let expect = SSI_FLOOR * band().zero() * d.floor_scale;
            assert!(
                (floor - expect).abs() <= f64::EPSILON * expect,
                "FLOOR-TIE: the accounting floor is {floor:e} m but the run band's \
                 own floor is {expect:e} m"
            );
            // The refusal says what it means and what to do.
            assert!(msg.contains("exhaustiveness inconclusive"), "{msg}");
            assert!(msg.contains("refuses"), "{msg}");
            // On this lane the two lengths are already meters, and the
            // text says so once — the chart twin's row asserts the
            // other half of the same claim.
            assert!(msg.contains("on the ℝ³ lane"), "{msg}");
            assert!(!msg.contains("chart"), "{msg}");
        }
        other => panic!("expected the exhaustiveness refusal, got {other}"),
    }
}

/// **The mode the row above cannot reach**: no branch is found at all,
/// so the accounting pass runs on an *empty* tube set.
///
/// The fixture is a near-miss pair — a cylinder whose wall clears the
/// unit sphere by 1 mm, so the locus is genuinely **empty** — run
/// TWICE, at two accounting floors.
///
/// 1. **At a healthy floor** the enclosures separate the two surfaces
///    and the run certifies the domain empty: `Ok`, with **zero
///    branches** and **zero accounted cells**, off a seed set that is
///    not itself empty. That is this row pinning its own mode. The
///    subdivision seeds, every seeded march fails to refine (there is
///    no root to refine onto), and no uniqueness tube is ever banked.
/// 2. **At a floor clamped two orders above the clearance** the same
///    seeding and the same marching happen — `floor_scale` feeds
///    `SsiDomain::floor` and nothing else, while the seed floor is a
///    fraction of the extent — so the accounting call is reached with
///    that same empty tube set, and now no enclosure at the floor can
///    separate the surfaces either. Nothing is proved about the domain,
///    so nothing may be claimed about it: the operation refuses.
///
/// Run 1 is what keeps run 2 honest. Post-fix a branch-FOUND run and a
/// branch-FREE run produce the identical `ExhaustivenessInconclusive`,
/// so without run 1 a fixture that drifted into finding a branch would
/// leave this row green as a second copy of the row above. Run 1 goes
/// red the moment that drift happens.
///
/// An `Ok` from run 2 is precisely the silent incompleteness this
/// module exists to prevent: zero branches reported *together with* an
/// exhaustiveness receipt.
///
/// **This row covers the ℝ³ lane only.** The chart lane reaches the
/// same empty tube set by its own road, off a fixture this pair of
/// surfaces cannot express, and has its own row:
/// [`an_unseeded_chart_run_refuses_typed_rather_than_receipting_an_unprovable_domain`].
#[test]
fn an_unseeded_run_refuses_typed_rather_than_receipting_an_unprovable_domain() {
    let s = sphere();
    // |d − r| = 1 + clearance > 1: the wall clears the unit sphere, so
    // the pair does not intersect at all. The clearance sits above the
    // escalation threshold at every battery ε, so the within-pair
    // tangency trilean passes and the run reaches the subdivision.
    let clearance = 1.0e-3;
    assert!(
        clearance > band().escalate(),
        "the fixture's clearance must be a definite sign at this ε"
    );
    let c = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(1.5 + clearance, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
    };
    // `floor_m` is the accounting floor in METRES, at every ε — the
    // width this fixture's premise is about, through the door that
    // states it (`SsiDomain::floor_scale_for`, the inverse of
    // `SsiDomain::floor`).
    let domain = |floor_m: f64| SsiDomain {
        center: Point3::new(1.0, 0.0, 0.0),
        half_extent: 0.2,
        extent: 0.4,
        floor_scale: SsiDomain::floor_scale_for(floor_m, band()),
    };

    // ---- Run 1, the MODE PIN: a floor an order finer than the
    // clearance, where the enclosures do separate the surfaces.
    let out = ssi::cylinder_sphere_ssi(&c, &s, domain(1.0e-4), band())
        .expect("MODE: the near-miss domain certifies empty at a healthy floor");
    assert_eq!(
        out.branches.len(),
        0,
        "MODE: the pair does not intersect, so nothing may be certified — and a \
         banked tube would take the accounting call out of the mode this row exists \
         to cover: {:?}",
        out.exhaustiveness
    );
    assert!(
        out.seeds > 0,
        "MODE: the subdivision must actually SEED here — a run with no seeds would \
         reach the accounting call by a different road than the all-seeds-fail one"
    );
    assert_eq!(
        out.exhaustiveness.accounted, 0,
        "MODE: no tube exists, so no cell can have been accounted by one: {:?}",
        out.exhaustiveness
    );
    let e = out.exhaustiveness;
    assert_eq!(
        e.examined,
        e.excluded + e.accounted + e.refined,
        "MODE RECEIPT: the receipt must add up even on the empty domain: {e:?}"
    );

    // ---- Run 2, the CLAIM: the same seeding, the same empty tube set,
    // a floor no enclosure can beat.
    match ssi::cylinder_sphere_ssi(&c, &s, domain(0.1), band()) {
        Err(ref e @ SsiError::ExhaustivenessInconclusive(r)) => {
            let (cell_width, floor) = (r.cell_width, r.floor);
            // As the floor-clamped row above: the width/floor relation
            // is `sweep`'s own guard read back out and can only catch a
            // mis-populated refusal, so the refusal's TEXT is the part
            // with content.
            assert!(cell_width <= floor, "{cell_width} vs {floor}");
            let msg = format!("{e}");
            assert!(msg.contains("exhaustiveness inconclusive"), "{msg}");
            assert!(msg.contains("refuses"), "{msg}");
        }
        Err(other) => panic!("expected the exhaustiveness refusal, got {other}"),
        Ok(out) => panic!(
            "SILENT: an unprovable domain returned Ok with {} branches \
             and an exhaustiveness receipt {:?}",
            out.branches.len(),
            out.exhaustiveness
        ),
    }
}

// ---------------------------------------------------------------------
// The σ₂-sliver row
// ---------------------------------------------------------------------

#[test]
fn a_tangent_pair_refuses_toward_the_c7_regime_and_never_desingularizes() {
    // A cylinder of the sphere's own radius, coaxial: the two surfaces
    // are TANGENT along the equator. Transversality dies on the whole
    // candidate locus, which is C7's construction, not a locus to march.
    let s = sphere();
    let c = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let err = ssi::cylinder_sphere_ssi(&c, &s, slab(), band()).expect_err("must refuse");
    let msg = format!("{err}");
    match err {
        // The pair's own tangency gap, decided before any rung.
        SsiError::PairTangent { .. } => {}
        SsiError::TransversalityBand { sin_theta, .. } => {
            assert!(sin_theta < 1.0e-6, "sin θ = {sin_theta}");
        }
        // The tube's own straddle is the same verdict reached one stage
        // later; either is a correct refusal toward C7.
        SsiError::TubeStraddles { .. } | SsiError::CertificateLimb { .. } => {}
        other => panic!("expected a tangency-shaped refusal, got {other}"),
    }
    // The refusal names the regime it points at.
    assert!(
        msg.contains("TangentIntersection") || msg.contains("tube"),
        "{msg}"
    );
}

#[test]
fn the_uniqueness_tube_margin_dies_on_a_tangent_pair() {
    // The limb-3 mechanism in isolation: on a tangent pair the graph
    // criterion's enclosure straddles zero at every box size, because
    // the gradients are parallel there. This is what makes the tube
    // refuse rather than certify a component it cannot separate.
    let s = sphere();
    let c = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    // A carrier that IS the tangency circle (the equator), a quarter
    // arc of it, interpolated: the row is about limb 3, so limbs 1 and 2
    // must pass on their own merits.
    //
    // The count is DERIVED from the resolved ε, not fixed: a cubic
    // interpolant's error is `h⁴/384` on a unit circle, and what limb 2
    // actually reports is the control-hull bound over it — conservative
    // by ~20× on these fixtures — so the design point is `ε/200`, not
    // `ε/10`: `n = ((π/2)⁴ / (384·0.005·ε))^{1/4}`.
    let need = (std::f64::consts::FRAC_PI_2.powi(4) / (384.0 * 0.005 * eps()))
        .sqrt()
        .sqrt()
        .ceil();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = (need as usize).max(64);
    let pts: Vec<Point3<f64>> = (0..=n)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let t = std::f64::consts::FRAC_PI_2 * (i as f64 / n as f64);
            Point3::new(t.cos(), t.sin(), 0.0)
        })
        .collect();
    let carrier =
        NurbsCurve3::<f64>::interpolate(&pts, 3).expect("a cubic interpolant of the equator");
    let err = ssi::certify_rung3(
        &carrier,
        None,
        &SsiOperand::Analytic(&c),
        &SsiOperand::Analytic(&s),
        2.0,
        band(),
    )
    .expect_err("a tangency cannot certify a uniqueness tube");
    match err {
        SsiError::TubeStraddles { .. } => {}
        SsiError::CertificateLimb { limb, .. } => {
            assert_eq!(limb, SsiLimb::Tube, "the tube limb is the one that dies");
        }
        ref e @ SsiError::CertificateEscalated { .. } => {
            assert!(
                e.tube_enclosure_undecided(),
                "the tube's enclosure is the one that dies: {e:?}"
            );
        }
        // A coarse fit of the equator may trip an earlier limb first;
        // that is still a refusal, but it is not the row's point, so
        // name it loudly if it happens.
        other => panic!("expected a limb-3 refusal, got {other}"),
    }
}

// ---------------------------------------------------------------------
// The corrupted-cache limb rows' helpers (the rows themselves are the
// `LIMBS` / `LIMB-1` / `LIMB-2` blocks of the planted-fixture row above,
// which already has the carrier they corrupt)
// ---------------------------------------------------------------------

/// The same carrier with control point `i` displaced by `d` metres in
/// `+z` — a planted corruption.
///
/// `+z` deliberately: the fixture's loops sit near the sphere's poles,
/// where the sphere normal is essentially `+z`, so this displacement is
/// *normal* to the locus and shows up in the residual at full size. An
/// `+x` displacement there is nearly tangent to the sphere and would
/// plant a corruption the certificate is right not to see.
fn displaced(curve: &NurbsCurve3<f64>, i: usize, d: f64) -> NurbsCurve3<f64> {
    let mut control = curve.control().to_vec();
    control[i] = control[i] + Vec3::new(0.0, 0.0, d);
    NurbsCurve3::new(
        curve.knots_f64_interim().clone(),
        control,
        curve.weights().to_vec(),
    )
    .expect("structure unchanged")
}

fn certify_against(carrier: &NurbsCurve3<f64>) -> Result<geom_brep::SsiCertificate, SsiError> {
    let (s, c) = (sphere(), threaded_cylinder());
    ssi::certify_rung3(
        carrier,
        None,
        &SsiOperand::Analytic(&c),
        &SsiOperand::Analytic(&s),
        2.0,
        band(),
    )
}

// ---------------------------------------------------------------------
// Shape (iii): the NURBS wall, the ℝ⁴ trace, and OQ4
// ---------------------------------------------------------------------

/// **The one wall builder.** Every directly-authored NURBS wall in this
/// file is the same patch — cubic × linear, four control columns in `u`
/// and two rows in `v`, extruded 0.8 m along `z` — and differs only in
/// its section, so the section is the only thing a caller states.
///
/// Loft/sweep *definitions* are PR 10; these are authored control nets.
fn wall_from_cols(cols: [(f64, f64); 4]) -> NurbsSurface<f64> {
    wall_from_cols_w(cols, [1.0; 8])
}

/// [`wall_from_cols`] with the weights stated too — for the one row
/// whose defect IS its weights (the D286 underflow fixture), so the
/// net literals live in exactly one place per section.
fn wall_from_cols_w(cols: [(f64, f64); 4], weights: [f64; 8]) -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut control = Vec::with_capacity(8);
    for (x, y) in cols {
        control.push(Point3::new(x, y, 0.0));
        control.push(Point3::new(x, y, 0.8));
    }
    NurbsSurface::new(ku, kv, control, weights.to_vec()).unwrap()
}

/// The section [`nurbs_wall`] and the D286 underflow fixture share —
/// one spelling, so the fixture's "no magnitude anywhere" claim is
/// pinned to the wall it actually copies.
const NURBS_WALL_COLS: [(f64, f64); 4] = [(0.0, 0.0), (0.35, 0.18), (0.70, -0.12), (1.05, 0.04)];

/// The wall the ℝ⁴ rows march: curved in `x`–`y`, extruded in `z`. The
/// cutting plane meets it in a single open branch that runs wall-edge to
/// wall-edge.
///
/// Gently curved: a wall whose curvature *swings* violently makes ‖C⁗‖
/// far exceed κ³ and the step rule's fit rung (which assumes
/// slowly-varying curvature) then understates what the fit needs. The
/// acceptance shape wants a NURBS wall, not a pathological one.
fn nurbs_wall() -> NurbsSurface<f64> {
    wall_from_cols(NURBS_WALL_COLS)
}

/// The wall the substrate row CERTIFIES: same construction, section
/// curvature one-signed and slowly varying. `nurbs_wall`'s section
/// inflects (y swings 0.18 → −0.12), and at an inflection the step
/// rule's fit rung `h_fit ∝ (ε/κ³)^¼` unbinds (κ → 0), so the realized
/// between-samples deviation of the two independent fits genuinely
/// exceeds ε there (~3.8ε measured) — which PR 7b's tight bound now
/// SEES and refuses honestly (its own row below). The certified
/// acceptance wall is the one the step rule's own documented
/// assumption (slowly-varying curvature) actually covers.
fn certifiable_wall() -> NurbsSurface<f64> {
    wall_from_cols(certifiable_cols())
}

/// [`certifiable_wall`]'s columns.
fn certifiable_cols() -> [(f64, f64); 4] {
    [(0.0, 0.0), (0.35, 0.14), (0.70, 0.24), (1.05, 0.30)]
}

/// A plane slicing the wall at mid height, tilted so the cut is not a
/// parameter line.
fn cutting_plane() -> Surface<f64> {
    let n = Vec3::new(0.0, 0.25, 1.0);
    let n = n / n.norm();
    // u_ref must be unit and ⊥ n.
    let u = Vec3::new(1.0, 0.0, 0.0);
    let u = (u - n * u.dot(n)) / (u - n * u.dot(n)).norm();
    Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.4), n, u),
    }
}

/// **Deliberately not shared with `review_m5_pr7b_ssi.rs`'s**, which
/// is this box character for character. That suite is the reviewer's
/// independent consumer of the same door: the box it marches in is
/// part of what it asserts for itself, and a shared one would make the
/// two agree about the search region by construction.
fn wall_domain() -> SsiDomain {
    SsiDomain {
        center: Point3::new(0.5, 0.0, 0.4),
        half_extent: 2.0,
        extent: 1.5,
        floor_scale: 1.0,
    }
}

/// The certified outcome for the substrate wall (the operation runs a
/// full march + exhaustiveness sweep), at every ε.
///
/// **No memo.** This was a `OnceLock` "once per process"; nextest is
/// process-per-test, so it shared nothing and each reader paid the
/// march. The two readers that only wanted the finished outcome are one
/// row now; `shape_iii_bit_replay` calls this AND re-runs the operation
/// independently, which is the content of its claim, not duplication.
fn wall_outcome() -> geom_brep::SsiOutcome {
    let (p, w) = (cutting_plane(), certifiable_wall());
    match ssi::plane_nurbs_ssi(&p, &w, wall_domain(), band()) {
        Ok(o) => o,
        Err(e) => panic!("shape (iii) substrate must certify: {e}"),
    }
}

/// **The shape-(iii) substrate, built ONCE, with both rows that read
/// it.** `a_corrupted_pcurve_is_caught_by_the_hull_limb_alone` is the
/// `CORRUPT-PCURVE` block below; it consumed the SAME `wall_outcome()`
/// march and, under nextest's process-per-test isolation, paid it a
/// second time. Every assertion NAMES its block — `SUBSTRATE`,
/// `TABLE`, `CORRUPT-PCURVE` — so a merged failure still says which
/// property broke. `shape_iii_bit_replay` deliberately stays out: it
/// runs the operation TWICE and the second run is its content.
#[test]
fn shape_iii_the_wall_cut_certifies_all_three_limbs_and_refuses_a_corrupted_pcurve() {
    // THE SUBSTRATE ROW (M5-PR7-SPEC §6, left unmet at PR 7 as its
    // deviation 1; exit-gating for shape (iii)): a directly-authored
    // NURBS wall cut by a plane — rung-3 marched + fitted + certified,
    // ALL THREE limbs, through the retired arm. Limb 2 is the tensor
    // composite bound; every pin scales from the resolved band.
    let out = wall_outcome();
    assert_eq!(
        out.branches.len(),
        1,
        "SUBSTRATE: one open branch, edge to edge"
    );
    // The receipt identity, on the chart lane's own accounting pass:
    // every leaf excluded or accounted, every interior node split.
    let e = out.exhaustiveness;
    assert_eq!(
        e.examined,
        e.excluded + e.accounted + e.refined,
        "SUBSTRATE RECEIPT: the receipt must add up: {e:?}"
    );
    // Deliberately no `excluded > 0 && accounted > 0` here, though the
    // ℝ³ receipt block demands exactly that of its own lane. On THIS
    // fixture both are already entailed and neither could go red: a
    // cell holding a locus point can never be excluded, so with no tube
    // banked it reaches the floor and the sweep refuses before this
    // line — `Ok` with one branch IS the statement that
    // `chart_tube` banked a rectangle and `UvRect::contained_in`
    // consumed it. The chart lane's tube arm has no
    // degraded-but-still-`Ok` regime, so an assertion here would
    // document rather than test.
    let b = &out.branches[0];
    let cert = &b.certificate();
    assert_eq!(cert.samples, CERT_SAMPLES, "SUBSTRATE: the PR 6 schedule");
    // Limb 1 and limb 2 certified within the band's zero region — and
    // limb 2 is the number that certifies (C2.2), so it is the pin
    // that matters: the composite bound reaches the fit's own scale.
    assert!(
        cert.on_locus_max <= eps(),
        "SUBSTRATE: {:e}",
        cert.on_locus_max
    );
    assert!(cert.hull_sup <= eps(), "SUBSTRATE: {:e}", cert.hull_sup);
    // The measured bound-improvement, order-of-magnitude (spec §5):
    // where the first-order enclosure reported span-width scale
    // (~1e-2 m at any ε), the composite lands ~1e-8·(ε/1e-9) — an
    // order above the certified fixture's measured 4.3e-11 at the
    // default ε, band-relative so the row means the same at 1e-6.
    assert!(
        cert.hull_sup <= 10.0 * eps(),
        "SUBSTRATE: the composite bound lost its tightness: {:e}",
        cert.hull_sup
    );
    // Limb 3: a real tube with a real margin.
    assert!(
        matches!(
            cert.tube,
            SsiTube::Chart { rung, pad_u, pad_v, .. } if rung > 0.0 && pad_u > 0.0 && pad_v > 0.0
        ) && cert.tube_boxes > 0,
        "SUBSTRATE: limb 3 has a real chart tube: {:?}",
        cert.tube
    );
    assert!(
        cert.tube_transversality > 0.0,
        "SUBSTRATE: limb 3 has a real margin"
    );
    // The 1×2 shape's product: the wall's pcurve, on the carrier's own
    // parameter (the OQ4 identity the certified path consumes), and none
    // on the plane, which the trace does not chart (the uncertified
    // door gives the plane's as the carrier's affine image).
    assert!(
        b.pcurve_a.is_none() && b.pcurve_b.is_some(),
        "SUBSTRATE: the 1×2 arm fits the wall's pcurve alone"
    );
    // And the table says RETIRED where a caller reads it (C12.1: the
    // arm retires WITH its proof, and the note records the date).
    assert_c5_plane_nurbs_retired();

    // ---- CORRUPT-PCURVE: exclusion-cannot-lie against the NEW bound,
    // and limb separation.
    //
    // A pcurve corruption leaves limb 1 clean — the foot-point check
    // re-projects from the corrupted warm start and converges to the
    // true foot, so the on-locus distance stays in band —
    // while limb 2, which consumes the pcurve AS the parameter map,
    // must see |S(P(t)) − C(t)| at the corruption's full size: measured
    // at a break of its composite, past the band, so it refuses on that
    // value rather than on its bound. The displacement scales from the
    // resolved band (definitely positive at any battery ε).
    let carrier = &*b.net();
    let pb = b
        .pcurve_b
        .as_ref()
        .expect("CORRUPT-PCURVE: the ℝ⁴ arm fits both pcurves");
    let mut control = pb.control().to_vec();
    let mid = control.len() / 2;
    let d = definitely_positive();
    control[mid] = geom_core::Point2::new(control[mid].x + d, control[mid].y);
    let bad = geom::NurbsCurve2::new(
        pb.knots_f64_interim().clone(),
        control,
        pb.weights().to_vec(),
    )
    .expect("structure unchanged");
    let (p, w) = (cutting_plane(), certifiable_wall());
    let err = ssi::certify_rung3(
        carrier,
        Some(&bad),
        &SsiOperand::Analytic(&p),
        &SsiOperand::nurbs(&w).expect("the wall's chart speeds mint"),
        wall_domain().extent,
        band(),
    )
    .expect_err("CORRUPT-PCURVE: a corrupted parameter map cannot certify");
    match err {
        SsiError::CertificateLimb {
            limb: SsiLimb::ImageMiss,
            margin,
        } => assert!(upper(margin) > eps(), "CORRUPT-PCURVE: {margin:e}"),
        other => panic!(
            "CORRUPT-PCURVE: expected limb 2's value at a break, where the carrier is on the \
             wall and the pcurve misses, got {other}"
        ),
    }
}

/// The routing table's plane×NURBS row, read the way a caller reads it.
/// Pure table lookup — no geometry, no ε — so it is stated whether or not
/// the wall fixture fitted at this ε.
fn assert_c5_plane_nurbs_retired() {
    let r = geom_brep::route(geom::SurfaceKind::Plane, geom::SurfaceKind::Nurbs);
    assert!(r.implemented, "TABLE: plane×NURBS is implemented");
    assert!(
        r.note.contains("certifies the whole chain"),
        "TABLE: the note must claim the FULL certificate, not a partial one: {}",
        r.note
    );
    assert!(
        r.note.contains("Bernstein composition"),
        "TABLE: {}",
        r.note
    );
}

#[test]
fn shape_iii_bit_replay() {
    // The same operation twice is the same certificate and the same
    // carrier to the BIT (D9) — the certified path includes the ring
    // composite, so this replays the whole PR 7b pipeline.
    let a = wall_outcome();
    let (p, w) = (cutting_plane(), certifiable_wall());
    let b = ssi::plane_nurbs_ssi(&p, &w, wall_domain(), band()).expect("replay");
    assert_eq!(a.branches.len(), b.branches.len());
    for (x, y) in a.branches.iter().zip(b.branches.iter()) {
        assert_eq!(
            x.certificate().hull_sup.to_bits(),
            y.certificate().hull_sup.to_bits()
        );
        assert_eq!(
            x.certificate().on_locus_max.to_bits(),
            y.certificate().on_locus_max.to_bits()
        );
        assert_eq!(
            x.certificate().tube_transversality.to_bits(),
            y.certificate().tube_transversality.to_bits()
        );
        let (Curve3::Nurbs(cx), Curve3::Nurbs(cy)) = (&x.carrier(), &y.carrier()) else {
            panic!("rung-3 carriers are NURBS curves");
        };
        for (u, v) in cx.control().iter().zip(cy.control().iter()) {
            assert_eq!(u.x.to_bits(), v.x.to_bits());
            assert_eq!(u.y.to_bits(), v.y.to_bits());
            assert_eq!(u.z.to_bits(), v.z.to_bits());
        }
    }
}

/// **An inflected wall is refined where the hull limb refused it.**
/// PR 7's original wall inflects (κ crosses zero along the section),
/// where the step rule's fit rung unbinds: the relative rungs price the
/// step there, and the marched fit pair carries a deviation at the
/// crossing, measured at ~4.5e-9 m at march-ε = 1e-9
/// (review_m5_pr7b_ssi.rs `deviation2a`), which limb 2 read in band.
/// Refined where limb 2 refused, the carrier certifies at every ε, its
/// hull bound within ε.
#[test]
fn an_inflected_wall_is_refined_where_the_hull_limb_refused() {
    let (p, w) = (cutting_plane(), nurbs_wall());
    match ssi::plane_nurbs_ssi(&p, &w, wall_domain(), band()) {
        Ok(out) => {
            assert_eq!(out.branches.len(), 1, "{out:?}");
            assert!(out.branches[0].certificate().hull_sup <= eps());
        }
        Err(other) => panic!("expected the refined carrier certified, got {other}"),
    }
}

#[test]
fn the_composite_bound_tracks_dense_scan_truth_on_the_pr7_fixture() {
    // THE MEASURED IMPROVEMENT ROW (spec §5): on the very fixture where
    // the first-order enclosure reported ~1e-2 m, the composite bound
    // is compared against a 1e5-sample dense scan of the true residual
    // |S(P(t)) − C(t)| on the SAME fitted triple: it must dominate it
    // (a bound) and track it (the cancellation) — measured 1.009× at
    // the default ε, asserted ≤ 2× for headroom. At the default ε the
    // spec's conservative order-of-magnitude ceiling (≤ 1e-8 m, seven
    // orders under the old report) is pinned literally.
    let (p, w) = (cutting_plane(), nurbs_wall());
    let (carrier, _pa, pb) = match ssi::trace_plane_nurbs_uncertified(
        &p,
        &w,
        (0.5, 0.5),
        wall_domain(),
        band().zero(),
        band(),
    ) {
        Ok(t) => t,
        Err(e) => panic!("the ℝ⁴ trace: {e}"),
    };
    use geom_core::spline::compose::{CurveCertData, tensor};
    let scoords = w.certified_coords();
    let sdata = tensor::SurfaceCertData::new(
        w.knots_u_f64_interim(),
        w.knots_v_f64_interim(),
        w.weights(),
        &scoords,
    )
    .unwrap();
    let ccoords = carrier.certified_coords();
    let cdata =
        CurveCertData::new(carrier.knots_f64_interim(), carrier.weights(), &ccoords).unwrap();
    let pcoords = pb.certified_coords();
    let pdata = CurveCertData::new(pb.knots_f64_interim(), pb.weights(), &pcoords).unwrap();
    let sup = tensor::surface_curve_residual(&sdata, &pdata, &cdata, &[])
        .unwrap()
        .sup_bound();
    let (t0, t1) = carrier.domain();
    let samples = 100_000u32;
    let mut max = 0.0f64;
    for i in 0..=samples {
        let t = t0 + (t1 - t0) * (f64::from(i) / f64::from(samples));
        let q = pb.eval(t);
        let r = (w.eval(q.x, q.y) - carrier.eval(t)).norm();
        if r > max {
            max = r;
        }
    }
    assert!(sup >= max, "not a bound: {sup:e} < dense max {max:e}");
    assert!(
        sup <= 2.0 * max,
        "the cancellation was lost: bound {sup:e} vs truth {max:e}"
    );
    if (eps() - 1e-9).abs() < f64::EPSILON {
        assert!(sup <= 1e-8, "the measured-improvement ceiling: {sup:e}");
    }
}

#[test]
fn oq4_the_two_pcurves_share_the_carriers_own_parameter() {
    // THE OQ4-discharge demonstration, and it does not depend on the
    // arm being retired: the ℝ⁴ trace yields the 3-D curve and both
    // pcurves as projections of ONE parameterized object, so
    // `S(P(t)) = C(t)` holds at the SAME t — the parameter-identity
    // contract PR 6 ratified for caches — by construction rather than
    // by coincidence. Checked on PR 6's own schedule (`CERT_SAMPLES`
    // over the carrier's interval), which is the statement
    // `PcurveCache::certify` makes.
    let (p, w) = (cutting_plane(), nurbs_wall());
    let (carrier, pa, pb) = match ssi::trace_plane_nurbs_uncertified(
        &p,
        &w,
        (0.5, 0.5),
        wall_domain(),
        band().zero(),
        band(),
    ) {
        Ok(t) => t,
        Err(e) => panic!("the ℝ⁴ trace: {e}"),
    };
    let (t0, t1) = carrier.domain();
    // Same parameter interval, not merely the same shape.
    assert!((pa.domain().0 - t0).abs() < 1e-15 && (pa.domain().1 - t1).abs() < 1e-15);
    assert!((pb.domain().0 - t0).abs() < 1e-15 && (pb.domain().1 - t1).abs() < 1e-15);
    let Surface::Plane { frame } = p else {
        unreachable!()
    };
    let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
    let v_ref = normal.cross(u_ref);
    for i in 0..CERT_SAMPLES {
        let t = geom_brep::sample_param(t0, t1, i);
        let c = carrier.eval(t);
        // The wall chart, through the NURBS map.
        let q = pb.eval(t);
        let on_wall = (w.eval(q.x, q.y) - c).norm();
        assert!(on_wall <= eps(), "wall pcurve, sample {i}: {on_wall:e}");
        // The plane chart, through the affine map.
        let a = pa.eval(t);
        let on_plane = ((origin + u_ref * a.x + v_ref * a.y) - c).norm();
        assert!(on_plane <= eps(), "plane pcurve, sample {i}: {on_plane:e}");
    }
    // And the identity is not vacuous: the pcurves genuinely move.
    let a0 = pb.eval(t0);
    let a1 = pb.eval(t1);
    assert!(
        (a1.x - a0.x).abs() > 0.5,
        "the wall pcurve must span its chart"
    );
}

// ---------------------------------------------------------------------
// The chart lane's empty-tube accounting
// ---------------------------------------------------------------------

/// A NURBS wall whose true surface **misses the cutting plane inside its
/// own control-net hull slack**.
///
/// Cubic in `u` across `x`, quadratic in `v` along `z`, cut by the plane
/// `y = 0`, so the signed distance to the plane is the net's `y`: the
/// section `s(u)` plus the trough `g(v)`, each a Bézier polynomial of
/// its own. The section values `[0.25604, −0.17063, −0.06396, 0.57604]`
/// are the parabola `4e−5 + 1.6·(u − 0.4)²` to five places, and the
/// trough values `[0.1, −0.1, 0.1]` are `0.1·(1 − 2v)²`. So the control
/// net reaches **0.27 m past** the plane while the surface itself comes
/// no closer than `4e−5 m`, at `(u, v) = (0.4, ½)`. The hull says the
/// wall may touch the plane; the surface does not. The trough holds the
/// near miss off the wall's four sides, which clear the plane by at
/// least 0.1 m, so the sides' own readings never see it.
///
/// That gap between hull and truth is the whole fixture, and both
/// halves of it are asserted in the row below rather than trusted here.
/// The chart lane's exclusion reads the wall's box over a cell met with
/// the hull of its net restricted to the cell. In `v` the trough's
/// least value sits on the cut at ½, so a cell beside it restricts to
/// a trough net no lower than zero; in `u` the near miss sits off every
/// dyadic cut, and a cell holding it restricts to a section net lower
/// than the curve's least value by about the section's curvature times
/// the square of the cell's reach past it. Such a cell stays
/// unexcludable while it is wider than about `2⁻⁶` in `u`, and is
/// excluded once it is narrower. The seed floor lands at 3.84e−2 and the
/// healthy accounting floor at 8.19e−4, either side of it, which is what
/// puts the two runs on opposite sides of one enclosure. That ordering
/// is a fact about lengths, not about ε.
///
/// [`certifiable_wall`] cannot serve: it genuinely meets its plane, and
/// its hull is tight exactly where the near miss would have to sit.
fn hull_slack_wall() -> NurbsSurface<f64> {
    let section = [
        (0.0, 0.25604),
        (0.35, -0.17063),
        (0.70, -0.06396),
        (1.05, 0.57604),
    ];
    let trough = [(0.0, 0.1), (0.4, -0.1), (0.8, 0.1)];
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = section
        .iter()
        .flat_map(|&(x, s)| trough.iter().map(move |&(z, g)| Point3::new(x, s + g, z)))
        .collect();
    NurbsSurface::new(ku, kv, control, vec![1.0; 12]).unwrap()
}

/// The plane [`hull_slack_wall`] grazes without touching: `y = 0`,
/// across the section the other walls' [`cutting_plane`] would cut.
fn grazing_plane() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    }
}

/// **The chart lane's twin of
/// [`an_unseeded_run_refuses_typed_rather_than_receipting_an_unprovable_domain`]**:
/// no branch is found at all, so the accounting pass runs on an *empty*
/// tube set — the ℝ⁴ arm's own road into the mode, not the ℝ³ one's.
///
/// [`hull_slack_wall`] misses its plane by 4e−5 m while its control
/// net crosses the plane by 0.27 m. The subdivision's enclosures over a
/// cell are no tighter than the net restricted to it, so cells
/// straddling the near miss survive exclusion all the way down to the
/// seed floor, and every seed
/// the subdivision then hands the marcher refuses to refine onto a
/// locus that does not exist. All seeds fail, no tube is banked, and
/// the accounting call is reached with `&[]`.
///
/// Run twice, at two accounting floors, in the ℝ³ row's shape:
///
/// 1. **At a healthy floor** the enclosures do separate wall from plane
///    and the run certifies the chart empty: `Ok`, zero branches, zero
///    accounted cells, off a seed set that is not empty. That `Ok` is
///    also the *certified* form of this fixture's premise — the sweep
///    proved every leaf solution-free by interval arithmetic, which the
///    sampled clearance above cannot do.
/// 2. **At a floor two orders coarser** the seeding and the marching
///    are unchanged — `floor_scale` feeds `SsiDomain::floor` and
///    nothing else, while the seed floor is a fraction of the extent —
///    so the accounting call is provably reached with that same empty
///    tube set, and now no enclosure at the floor separates the
///    surfaces either. Nothing is proved about the domain, so nothing
///    may be claimed about it: the operation refuses.
///
/// Run 1 is what keeps run 2 honest. A branch-found run and a
/// branch-free run reach the identical `ExhaustivenessInconclusive`, so
/// a refusal-only row whose fixture drifted into finding a branch would
/// stay green as a second spelling of the floor-clamped row rather than
/// covering this mode at all.
///
/// Neither run depends on ε: `floor_scale` comes from
/// [`SsiDomain::floor_scale_for`], the seed floor is a fraction of the
/// extent, and the clearance is checked against the resolved band.
#[test]
fn an_unseeded_chart_run_refuses_typed_rather_than_receipting_an_unprovable_domain() {
    let (p, w) = (grazing_plane(), hull_slack_wall());

    // ---- The fixture's two halves, asserted rather than described.
    // The hull must CROSS the plane, or nothing survives exclusion and
    // there are no seeds to fail; the surface must MISS it, or a branch
    // is found and the tube set is not empty. Both are this row's
    // premise, and either one drifting takes the run out of its mode.
    let dip = w
        .control()
        .iter()
        .map(|c| c.y)
        .fold(f64::INFINITY, f64::min);
    assert!(
        dip < 0.0,
        "FIXTURE: the control net must reach past the plane: {dip:e}"
    );
    let mut clearance = f64::INFINITY;
    for i in 0..=512 {
        for j in 0..=4 {
            let q = w.eval(f64::from(i) / 512.0, f64::from(j) / 4.0);
            clearance = clearance.min(q.y);
        }
    }
    // Against the top of the resolved band, the ℝ³ row's own threshold
    // for the same premise. What this guards is the MARCHER, which is
    // where the mode is ε-relative: a clearance the refinement could
    // close would find a branch and bank a tube. The enclosure ordering
    // that makes the two runs differ is a fact about lengths, not about
    // ε, and it is asserted behaviourally below — run 1's `Ok` says the
    // healthy floor is under the unexcludable width, run 1's seed count
    // says the seed floor is over it, run 2's refusal says the clamped
    // floor is over it.
    assert!(
        clearance > band().escalate(),
        "FIXTURE: the true surface must miss the plane by a definite margin at this \
         ε — sampled clearance {clearance:e} against a net dipping to {dip:e}"
    );

    // `floor_m` is the accounting floor in METRES, at every ε — the
    // width this fixture's premise is about, through the door that
    // states it (`SsiDomain::floor_scale_for`, the inverse of
    // `SsiDomain::floor`).
    let domain = |floor_m: f64| SsiDomain {
        center: Point3::new(0.5, 0.0, 0.4),
        half_extent: 2.0,
        extent: 3.0,
        floor_scale: SsiDomain::floor_scale_for(floor_m, band()),
    };

    // ---- Run 1, the MODE PIN: a floor fine enough that the enclosures
    // resolve the near miss.
    let out = ssi::plane_nurbs_ssi(&p, &w, domain(1.0e-3), band())
        .expect("MODE: the near-miss wall certifies its chart empty at a healthy floor");
    assert_eq!(
        out.branches.len(),
        0,
        "MODE: the wall does not meet the plane, so nothing may be certified — and a \
         banked tube would take the accounting call out of the mode this row exists \
         to cover: {:?}",
        out.exhaustiveness
    );
    assert!(
        out.seeds > 0,
        "MODE: the subdivision must actually SEED here — the hull slack is what keeps \
         cells alive to the seed floor, and a run with no seeds would reach the \
         accounting call by a different road than the all-seeds-fail one"
    );
    assert_eq!(
        out.exhaustiveness.accounted, 0,
        "MODE: no tube exists, so no cell can have been accounted by one: {:?}",
        out.exhaustiveness
    );
    let e = out.exhaustiveness;
    assert_eq!(
        e.examined,
        e.excluded + e.accounted + e.refined,
        "MODE RECEIPT: the receipt must add up even on the empty domain: {e:?}"
    );

    // ---- Run 2, the CLAIM: the same seeding, the same empty tube set,
    // a floor no enclosure can beat.
    match ssi::plane_nurbs_ssi(&p, &w, domain(0.1), band()) {
        Err(ref e @ SsiError::ExhaustivenessInconclusive(r)) => {
            let (cell_width, floor) = (r.cell_width, r.floor);
            // The width/floor relation is `sweep`'s own guard read back
            // out, so it can only catch a mis-populated refusal — the
            // content is the refusal's TEXT, which is what a caller
            // acts on. Same two phrases the ℝ³ floor rows demand.
            assert!(cell_width <= floor, "{cell_width} vs {floor}");
            let msg = format!("{e}");
            assert!(msg.contains("exhaustiveness inconclusive"), "{msg}");
            assert!(msg.contains("refuses"), "{msg}");
        }
        Err(other) => panic!("expected the exhaustiveness refusal, got {other}"),
        Ok(out) => panic!(
            "SILENT: an unprovable chart domain returned Ok with {} branches \
             and an exhaustiveness receipt {:?}",
            out.branches.len(),
            out.exhaustiveness
        ),
    }
}

// ---------------------------------------------------------------------
// The sweeps' other never-silence doors
// ---------------------------------------------------------------------

// **The grid these rows sit in, and the cells that still have none.**
//
// `exhaust.rs` has three refusal sites and `enclose.rs` one mint that
// makes the sweep's floor meaningful. What multiplies them is not the
// site count: the budget check and both refusal arms live in the ONE
// shared recursion, which runs under BOTH of `SweepDuty`'s values, on
// separate calls with separate floors. Duty is therefore an axis, and
// it is the axis the original bug lived on — `sweep` used to read its
// duty off `tubes.is_empty()`. The floor refusal is the one site that
// exists under one duty only (seeding banks the survivor where
// accounting refuses), and it is crossed with the tube set instead.
//
//     floor refusal   × lane × {empty, non-empty tubes}   4 cells
//     cell budget     × lane × {Seed, Account}            4 cells
//     refusal arm     × lane × {Seed, Account}            4 cells
//     chart-speed mint (pre-sweep, chart only)            1 cell
//                                                       13 cells
//
// Three had rows before this block: the floor refusal in ℝ³ with both
// tube sets, and in the chart lane with an empty one. Five more do
// now — the floor refusal's fourth cell, and the cell budget and the
// refusal arm in each lane under the **Seed** duty. Every row here
// names the duty it drives, because the duty is not visible in the
// call: it is which of the two `exhaust` entry points the operation
// reached first, and on both lanes seeding runs before accounting.
//
// **Four cells still have no row**, and this block does not close
// them:
//
//   - the cell budget and the refusal arm under the **Account** duty,
//     in both lanes (four cells). Reachable in principle — the
//     accounting floor is routinely orders finer than the seeding one
//     (measured on the substrate wall: 8.8e-10 against 2.1e-2 in chart
//     units) — but the naive road in does not get there: with
//     `floor_scale` at 0, 1e-12 and 1e-9 both fixtures' accounting
//     passes still terminate `Ok`, because exclusion and the banked
//     tubes between them resolve every cell above any floor. What is
//     needed is a fixture leaving a region neither excluded nor
//     accounted at every width — a new fixture, not a new assertion.
//     The negative result is written out here so the next taker does
//     not repeat the naive road in.
//
// Every cell here is a claim in `exhaust.rs`'s module docs — "a typed
// refusal, never a silent truncation of the search" — that no fixture
// drove.

/// **The fourth cell of the {lane} × {tube set} cross product**: the
/// chart lane refusing at the floor with a tube set that is NOT empty —
/// the twin of [`the_floor_clamped_planted_fixture_refuses_typed`], one
/// lane over.
///
/// The substrate wall genuinely meets its plane, so a branch is found,
/// certified, and its pcurve's span windows are banked as tubes. The
/// accounting floor is then clamped above the cell width at which the
/// sweep resolves the domain, and the operation refuses rather than
/// hand back a receipt for a domain it did not finish proving.
///
/// **What is new here is not the shared floor arm** — that is one
/// generic `sweep`, exercised by all three rows above. It is
/// `SweepDuty::accounts` running against a NON-empty chart tube set:
/// `UvRect::contained_in`, over the rectangles `chart_tube` builds.
/// Every other chart row reaches that predicate only in the direction
/// where accepting MORE cells keeps the run green — an
/// over-permissive containment turns cells nobody proved anything
/// about into "accounted", which is the silent completeness claim
/// `chart_tube`'s own doc warns about, and before this row no
/// assertion in the workspace went red when it did.
///
/// **The asymmetry, stated like for like.** Each lane's accounting
/// predicate reaches the sweep through one `SweepCell::contained_in`
/// forwarder, and those two forwarders are the comparable pair. Making
/// the chart one return `true` unconditionally reddens **one** row —
/// this one. Making the ℝ³ one return `true` unconditionally reddens
/// **three**: the two ℝ³ floor rows in this file and
/// `review_m5_pr7_adversarial`'s `the_tiny_pair_floor_variant_refuses_typed`.
/// One against three is the gap this row closes; a caller with no
/// guard at all is what it was.
///
/// Two runs, in the shape the two unseeded rows use:
///
/// 1. **The mode pin, at a healthy floor.** `Ok`, with a branch, and
///    with `accounted > 0` — so the tube set is non-empty AND the
///    accounting pass actually consumed it. Without this the row could
///    refuse for the empty-tube reason and read as a third spelling of
///    the rows above.
/// 2. **The claim, at a clamped floor.** Same seeding, same marching,
///    same tubes — `floor_scale` feeds `SsiDomain::floor` and nothing
///    else — and the operation refuses.
///
/// The two floors sit either side of a **dyadic** boundary, not a
/// tuned one: the sweep resolves this domain by cell width 0.125 in
/// chart units, so it is `Ok` for every floor below that and refuses
/// for every floor at or above the next admitted width, 0.25 — a
/// half-line in each direction rather than an interval. Stated in
/// meters through [`SsiDomain::floor_scale_for`], so both stay put at
/// every battery ε.
///
/// **No ε stand-down.** A stand-down would be an escape hatch on the
/// workspace's only guard for `UvRect::contained_in`, so a refusal at
/// any battery ε fails this row.
///
/// **The floor tie, in both runs.** The ℝ³ twin asserts its refusal
/// floor equals `SSI_FLOOR · ε · floor_scale` outright. Here a second
/// scale sits in the expression — the certified chart speed the floor
/// is divided by — and the receipt carries it, so both floors are read
/// back in meters through `floor_meters()` rather than through a speed
/// this file pins by hand. The tie is therefore a TOLERANCE, not an
/// equality; what it is a tolerance on is stated at each assertion. Run 1's receipt and run 2's
/// refusal each have to come out at the meters floor this row asked
/// for. A ratio between the two runs would NOT do: any scale shared by
/// both translations cancels out of it, which is the mutation that
/// showed the weaker form has no teeth.
#[test]
fn the_floor_clamped_chart_run_refuses_typed_with_a_banked_tube_set() {
    let (p, w) = (cutting_plane(), certifiable_wall());
    // `floor_m` is the accounting floor in METRES, at every ε — the
    // width this fixture's premise is about, through the door that
    // states it (`SsiDomain::floor_scale_for`, the inverse of
    // `SsiDomain::floor`).
    let domain = |floor_m: f64| SsiDomain {
        floor_scale: SsiDomain::floor_scale_for(floor_m, band()),
        ..wall_domain()
    };

    // ---- Run 1, the MODE PIN: a floor under the width at which the
    // sweep resolves this domain.
    // A refusal here is a failure, because this row is the only guard
    // on the predicate.
    let out = ssi::plane_nurbs_ssi(&p, &w, domain(0.05), band())
        .expect("the substrate wall must certify at a healthy floor");
    assert_eq!(
        out.branches.len(),
        1,
        "MODE: the wall meets the plane in one branch, whose pcurve windows are the \
         tube set this row exists to account against: {:?}",
        out.exhaustiveness
    );
    assert!(
        out.exhaustiveness.accounted > 0,
        "MODE: the accounting pass must actually CONSUME the banked tubes — with no \
         accounted cell this row would be covering the empty-tube mode the rows above \
         already cover: {:?}",
        out.exhaustiveness
    );
    let e = out.exhaustiveness;
    assert_eq!(
        e.examined,
        e.excluded + e.accounted + e.refined,
        "MODE RECEIPT: {e:?}"
    );
    // FLOOR-TIE, run 1: the receipt's floor, read back in meters
    // through the rate the receipt itself carries, is the meters floor
    // this row asked for and nothing else — no second SCALE entered
    // the translation.
    //
    // The budget is what the path's roundings cost, and the path is
    // five operations, not two: `floor_scale_for`'s divide, the two
    // multiplies in `SsiDomain::floor`, then `to_param` and
    // `to_meters`. That is ≤ 2.5 ε relative, so `4 · ε · meters` is
    // adequate with room to spare — and it is deliberately NOT tight.
    // A rate this row could not see (one ulp wrong, say) stays inside
    // it; the bit-for-bit rows in `exhaust_lane_meters.rs` are what
    // catch that, and this row's claim is only that no extra scale is
    // in the expression.
    let back = e.floor_meters();
    assert!(
        (back - 0.05).abs() <= 4.0 * f64::EPSILON * 0.05,
        "FLOOR-TIE (MODE RECEIPT): the receipt reads {back:e} m at its own lane's \
         rate, and the row asked for 5e-2 m, so a second scale entered the \
         translation: {e}"
    );

    // ---- Run 2, the CLAIM: the same branch, the same tubes, a floor
    // above the width at which the sweep resolves the domain.
    match ssi::plane_nurbs_ssi(&p, &w, domain(0.5), band()) {
        Err(ref err @ SsiError::ExhaustivenessInconclusive(r)) => {
            let (cell_width, floor) = (r.cell_width, r.floor);
            // As the rows above: the width/floor relation is `sweep`'s
            // own guard read back out, so the content is the refusal's
            // TEXT, which is what a caller acts on.
            assert!(cell_width <= floor, "{cell_width} vs {floor}");
            // FLOOR-TIE, run 2, on the same terms as run 1's.
            let back = r.floor_meters();
            assert!(
                (back - 0.5).abs() <= 4.0 * f64::EPSILON * 0.5,
                "FLOOR-TIE (CLAIM): the refusal reads {back:e} m at its own lane's \
                 rate, and the row asked for 5e-1 m, so a second scale entered the \
                 translation: {err}"
            );
            let msg = format!("{err}");
            assert!(msg.contains("exhaustiveness inconclusive"), "{msg}");
            assert!(msg.contains("refuses"), "{msg}");
            // The lane and its unit word are the refusal's claim, and
            // this fixture is the chart lane.
            assert!(msg.contains("on the chart lane"), "{msg}");
            assert!(msg.contains("chart units"), "{msg}");
        }
        Err(other) => panic!("expected the exhaustiveness refusal, got {other}"),
        Ok(out) => panic!(
            "SILENT: a domain the sweep could not finish proving returned Ok with {} \
             branches and an exhaustiveness receipt {:?}",
            out.branches.len(),
            out.exhaustiveness
        ),
    }
}

/// **The cell-budget claim, written once for both lanes.**
///
/// The two lanes reach `SSI_MAX_CELLS` through different exclusion
/// rules over differently shaped cells, but the shape of the row is
/// identical — a mode pin at a feature extent proportionate to the
/// slab, then the claim at an extent orders finer — so it is written
/// here rather than twice. `run` is the lane's whole operation as a
/// function of the caller's named feature extent; everything else the
/// two rows differ in is in `run`'s closure.
///
/// **This helper's contract is a claim about both callers.** It asserts
/// the mode is entered, that the refusal is the budget and not some
/// other typed door, that the budget it names is the module's own
/// constant, and that the message carries the recourse sentence — and
/// it panics with the receipt on `Ok`, which is the silence.
fn the_cell_budget_refuses_at_an_unaffordable_seed_floor(
    lane: &str,
    pin_extent: f64,
    claim_extent: f64,
    run: impl Fn(f64) -> Result<geom_brep::SsiOutcome, SsiError>,
) {
    // ---- The MODE PIN. Without it the row would stay green on a
    // fixture that had drifted into refusing for any reason at all.
    assert!(
        !matches!(run(pin_extent), Err(SsiError::CellBudget { .. })),
        "MODE ({lane}): at a feature extent proportionate to the slab this fixture \
         does not exhaust the budget — a row whose fixture refused here would be \
         pinning the fixture rather than the floor that drives it"
    );

    // ---- The CLAIM.
    match run(claim_extent) {
        Err(ref err @ SsiError::CellBudget { budget }) => {
            assert_eq!(
                budget, SSI_MAX_CELLS,
                "({lane}) the refusal must name the module's own budget"
            );
            let msg = format!("{err}");
            assert!(msg.contains("refused rather than truncated"), "{msg}");
        }
        Err(other) => panic!("({lane}) expected the cell-budget refusal, got {other}"),
        Ok(out) => panic!(
            "SILENT ({lane}): a subdivision that cannot afford its own floor returned \
             Ok with {} branches, {} seeds and a receipt {:?}",
            out.branches.len(),
            out.seeds,
            out.exhaustiveness
        ),
    }
}

/// **The cell budget under the Seed duty, ℝ³ lane** —
/// `SSI_MAX_CELLS`, whose whole docstring is *"exceeding it is a typed
/// refusal, never a silent truncation of the search"*, and which no
/// fixture reached.
///
/// The road in is the **seeding** floor, and that is the point twice
/// over. It is the caller's named feature `extent`, not ε, that sizes
/// it (`seed_floor = SSI_SEED_FLOOR · extent`) — and because seeding
/// runs before accounting on this lane (`seed_r3` precedes
/// `account_r3` in `cylinder_sphere_ssi`), an unaffordable seeding
/// floor is answered under the **Seed** duty and the accounting call is
/// never reached. Measured, by instrumenting both calls: the refusal
/// arrives from `seed_r3`. The Account-duty cell of this same door has
/// no row; the block header above says what stands in its way.
///
/// A caller who names a feature three orders finer than the slab it
/// asked to be searched asks the subdivision for a tree it cannot
/// afford, and the answer is the named budget rather than a truncated
/// seed set — which would be silence of the exact kind this module
/// exists to prevent, since a seed set truncated mid-enumeration loses
/// whole components and nothing downstream could tell.
///
/// **ε-free by construction**, unlike every other refusal row in this
/// file: the seeding floor is a fraction of the extent, the exclusion
/// rule is interval arithmetic over the operands, and neither reads
/// the band. Only the mode pin's outcome moves with ε.
#[test]
fn an_unaffordable_seed_floor_refuses_the_cell_budget_typed() {
    let (s, c) = (sphere(), threaded_cylinder());
    let domain = |extent: f64| SsiDomain {
        center: Point3::new(0.03, 0.0, 0.996),
        half_extent: 0.2,
        extent,
        floor_scale: 1.0,
    };
    // The slab is 0.4 m across and the claim's named feature is 1 mm,
    // so the seeding floor is 1.56e-5 m: the subdivision would have to
    // enumerate the locus at that width, and there are more such cells
    // than the budget allows.
    let claim_extent = 1.0e-3;
    assert!(
        2.0 * 0.2 / (SSI_SEED_FLOOR * claim_extent) > 1.0e4,
        "FIXTURE: the named feature must be orders finer than the slab, which is what \
         drives the seeding tree past what the budget can hold — the seeding floor is \
         {:e} m across a 0.4 m slab",
        SSI_SEED_FLOOR * claim_extent
    );
    the_cell_budget_refuses_at_an_unaffordable_seed_floor("ℝ³", 0.4, claim_extent, |extent| {
        ssi::cylinder_sphere_ssi(&c, &s, domain(extent), band())
    });
}

/// **The cell budget under the Seed duty, chart lane** — the same door
/// by the ℝ⁴ arm's own road, and not the same code above it: the
/// seeding floor is translated through the certified chart speed
/// (`domain.seed_floor() / speed`), and the cells being enumerated are
/// parameter rectangles enclosed by first-order boxes over the control
/// net rather than boxes in ℝ³.
///
/// Same duty and the same ε-freedom as
/// [`an_unaffordable_seed_floor_refuses_the_cell_budget_typed`] —
/// instrumented here too: `seed_chart_plane` refuses at
/// `seed_floor/speed = 1.38e-5` and `account_chart_plane` is never
/// called.
#[test]
fn an_unaffordable_chart_seed_floor_refuses_the_cell_budget_typed() {
    let (p, w) = (cutting_plane(), certifiable_wall());
    let domain = |extent: f64| SsiDomain {
        extent,
        ..wall_domain()
    };
    the_cell_budget_refuses_at_an_unaffordable_seed_floor("chart", 1.5, 1.0e-3, |extent| {
        ssi::plane_nurbs_ssi(&p, &w, domain(extent), band())
    });
}

/// **A zero-radius sphere is no operand**: a sphere's radius is its
/// witness's, whose mint decides a zero radius `Zero` and refuses it, so
/// the march never meets a sphere that is a point.
#[test]
fn a_degenerate_r3_operand_is_refused_where_it_is_minted() {
    assert_eq!(surf::unminted(0.0), Ok(geom_core::Sign::Zero));
}

/// **The chart sweep's refusal arm**: the same obligation in the ℝ⁴
/// lane, where the enclosure is a first-order box over the control net
/// rather than an implicit residual.
///
/// The fixture is a wall of **finite** control points with **finite**
/// weights whose homogeneous products are not finite: the net sits at
/// `1e308` m and the weights run 1, 2, 3, 4, so `w·P` overflows and the
/// enclosure of `S` over the first cell is refused. The distinction is the
/// one `projection.rs`'s `mid` doc already carries in this workspace —
/// **finite inputs, non-finite arithmetic** — and the row asserts the
/// input half rather than describing it, because a fixture that had
/// drifted into holding an infinity would be testing the constructor
/// instead of the sweep.
///
/// The wall is absurd as geometry and that is not a weakness of the
/// row: the arm is a certificate obligation, and a certificate that
/// cannot be formed must say so at any magnitude a caller can build.
///
/// **Which door answers**: this net also drives the certified chart
/// speed to `+∞`, and the chart-speed mint runs BEFORE the sweep — a
/// floor cannot be translated at all if the speed is not finite — so on
/// this fixture the mint answers and the sweep is never entered. Both
/// diagnoses are true of this wall. The row therefore accepts either
/// door and names which one fired; what it pins, at any magnitude a
/// caller can build, is that the operation refuses in the operation's
/// own terms rather than handing back a receipt.
///
/// The coupling is not a property of this fixture alone: a control-net
/// enclosure is refused only once `w·P` overflows, and the chart speed
/// squares the same magnitudes, so it is already `+∞` well below that.
/// A fixture that reaches the sweep's refusal arm from the public door
/// is still wanted.
#[test]
fn an_overflowing_control_net_refuses_the_enclosure_typed() {
    let h = 1.0e308;
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut control = Vec::with_capacity(8);
    let mut weights = Vec::with_capacity(8);
    for ((x, y), wt) in [(0.0, 0.0), (h, h), (h, h), (h, h)]
        .into_iter()
        .zip([1.0, 2.0, 3.0, 4.0])
    {
        control.push(Point3::new(x, y, 0.0));
        control.push(Point3::new(x, y, 0.8));
        weights.push(wt);
        weights.push(wt);
    }
    assert!(
        control
            .iter()
            .all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite())
            && weights.iter().all(|w: &f64| w.is_finite()),
        "FIXTURE: every input is finite — it is the ring arithmetic over them that is \
         not, and a fixture holding an infinity would be testing the constructor"
    );
    let w = NurbsSurface::new(ku, kv, control, weights).expect("a wall a caller can build");
    match ssi::plane_nurbs_ssi(&cutting_plane(), &w, wall_domain(), band()) {
        Err(SsiError::UnsupportedCertificate { what })
            if what.contains("control-net enclosure refused") =>
        {
            println!("the overflowing net was answered by the CHART SWEEP'S REFUSAL ARM");
        }
        Err(SsiError::ChartSpeed(ChartSpeedRefusal::NotFinite { axis })) => {
            println!("the overflowing net was answered by the CHART-SPEED MINT along {axis:?}");
        }
        Err(other) => {
            panic!("expected the enclosure refusal or the chart-speed refusal, got {other}")
        }
        Ok(out) => panic!(
            "SILENT: a chart domain no enclosure could be formed over returned Ok with \
             {} branches and a receipt {:?}",
            out.branches.len(),
            out.exhaustiveness
        ),
    }
}

/// **The chart sweep's refusal arm, reached with no magnitude at all** —
/// the row that says the arm is live code a caller can enter, not an
/// unreachable branch.
///
/// Its sibling above reaches the arm by overflow, and overflow alone
/// can no longer get there: the chart-speed mint refuses a non-finite
/// chart speed first, and the derivative bound a net of magnitude `m`
/// certifies is at best `ulp(m)` — the cancellation floor of the hull
/// differences — so `mag`, which squares before its `sqrt`, is already
/// `+∞` by `m ≈ 1e169`, four orders of magnitude BELOW the `1e308` at
/// which `w·P` first overflows. Every overflowing net is refused by
/// the mint before the sweep runs.
///
/// **Underflow is the open side, and it needs no magnitude.** This
/// fixture's control points are [`nurbs_wall`]'s own (the file's
/// ordinary ℝ⁴ wall — not [`certifiable_wall`], the one the substrate
/// row certifies), order 1; its
/// weights are finite, positive, and equal; its certified chart speed
/// is about 25 m per parameter unit, which the mint passes without
/// comment. What poisons is the RATIONAL's own denominator: the weight
/// is the smallest positive subnormal, so `N·w` rounds to exactly zero
/// for every basis value below 1, the partition of unity the rational
/// divides by evaluates to `0`, and the midpoint evaluation inside
/// `rect_box` — the one arithmetic there that is an evaluation rather
/// than hull algebra — is `0/0`.
///
/// The derivative box does not see it: it works on exact control
/// differences over a weight HULL of `[w, w]`, strictly positive and
/// never underflowing, which is why the mint reads a healthy speed
/// over a net whose values cannot be enclosed at all. A mint on the
/// derivative cannot stand in for the enclosure's own arm.
///
/// **ε-invariant on purpose**: the root cell's enclosure is refused, so the arm
/// answers before the first floor comparison and no tolerance the
/// battery runs can change which door fires.
#[test]
fn an_underflowing_weight_reaches_the_chart_refusal_arm_without_magnitude() {
    // The smallest positive subnormal: `w` survives as a weight, and
    // `N·w` for any `N < 1` does not.
    let tiny = f64::from_bits(1);
    assert!(
        tiny > 0.0 && tiny.is_finite(),
        "FIXTURE: a finite positive weight"
    );
    assert_eq!(
        0.5 * tiny,
        0.0,
        "FIXTURE: the product underflows, the weight does not"
    );
    assert!(
        NURBS_WALL_COLS
            .iter()
            .all(|(x, y)| x.abs() < 2.0 && y.abs() < 2.0),
        "FIXTURE: no magnitude anywhere — the net is nurbs_wall's own"
    );
    // The constructor accepts it — a wall a caller can build.
    let w = wall_from_cols_w(NURBS_WALL_COLS, [tiny; 8]);
    match ssi::plane_nurbs_ssi(&cutting_plane(), &w, wall_domain(), band()) {
        Err(SsiError::UnsupportedCertificate { what })
            if what.contains("control-net enclosure refused") => {}
        Err(err @ SsiError::ChartSpeed(_)) => {
            panic!("the chart-speed mint answered for a net whose speed is finite: {err}")
        }
        Err(other) => panic!(
            "expected the chart sweep's refusal arm, got {other} — the arm is what \
             must answer an enclosure that cannot be formed, and any other door \
             answering in its place is the wrong DIAGNOSIS"
        ),
        Ok(out) => panic!(
            "SILENT: a chart domain whose enclosure is refused returned Ok with {} \
             branches and a receipt {:?}",
            out.branches.len(),
            out.exhaustiveness
        ),
    }
}

/// **A non-finite operand is refused as itself, at every door.** A
/// plane whose origin or normal is not finite, cut against the ordinary
/// wall, reached the chart sweep's refusal arm, whose sentence can only
/// blame the wall's net; a wall with a NaN control point reached the
/// march as a seed that would not settle; a non-finite sphere reached
/// the pair's tangency trilean as an escalation. Each of the four SSI
/// doors now names the operand and the datum before any sweep or march
/// reads it. The healthy operand beside each is the file's own, so no
/// other operand can be at fault.
#[test]
fn a_non_finite_operand_is_refused_at_the_door_by_name() {
    use geom_brep::ssi::OperandDatum;
    let plane = |origin: Point3<f64>, normal: Vec3<f64>| {
        let Surface::Plane {
            frame: carrier_frame,
            ..
        } = cutting_plane()
        else {
            unreachable!("the cutting plane is a plane")
        };
        let u_ref = carrier_frame.u_ref();
        Surface::Plane {
            frame: geom::Frame::new(origin, normal, u_ref),
        }
    };
    let Surface::Plane { frame, .. } = cutting_plane() else {
        unreachable!("the cutting plane is a plane")
    };
    let (origin, normal) = (frame.origin(), frame.axis());
    let expect =
        |got: Result<(), SsiError>, operand: &str, datum: OperandDatum, row: &str| match got {
            Err(SsiError::OperandNotFinite {
                operand: o,
                datum: d,
            }) if o == operand && d == datum => {
                let msg = SsiError::OperandNotFinite { operand: o, datum }.to_string();
                assert!(
                    msg.contains(&format!("the {operand}'s {datum}")),
                    "{row}: {msg}"
                );
            }
            Err(other) => panic!("{row}: expected the {operand}'s own refusal, got {other}"),
            Ok(()) => panic!("{row}: a non-finite {operand} traced"),
        };
    let field = OperandDatum::Field;
    let wall = nurbs_wall();
    // The plane, at both plane × NURBS doors.
    for (row, p, datum) in [
        (
            "+inf origin",
            plane(Point3::new(f64::INFINITY, 0.0, 0.4), normal),
            field(geom::SurfaceDatum::Origin),
        ),
        (
            "NaN origin",
            plane(Point3::new(0.0, f64::NAN, 0.4), normal),
            field(geom::SurfaceDatum::Origin),
        ),
        (
            "NaN normal",
            plane(origin, Vec3::new(0.0, f64::NAN, 1.0)),
            field(geom::SurfaceDatum::Normal),
        ),
    ] {
        expect(
            ssi::plane_nurbs_ssi(&p, &wall, wall_domain(), band()).map(|_| ()),
            "plane",
            datum,
            &format!("{row}, plane_nurbs_ssi"),
        );
        expect(
            ssi::trace_plane_nurbs_uncertified(
                &p,
                &wall,
                (0.5, 0.5),
                wall_domain(),
                band().zero(),
                band(),
            )
            .map(|_| ()),
            "plane",
            datum,
            &format!("{row}, trace_plane_nurbs_uncertified"),
        );
    }
    // The wall: a NaN control point in its second column, whose first
    // point is the net's third (two rows per column).
    let mut cols = NURBS_WALL_COLS;
    cols[1].0 = f64::NAN;
    let bad_wall = wall_from_cols(cols);
    expect(
        ssi::plane_nurbs_ssi(&cutting_plane(), &bad_wall, wall_domain(), band()).map(|_| ()),
        "NURBS wall",
        OperandDatum::ControlPoint(2),
        "NaN control point, plane_nurbs_ssi",
    );
    expect(
        ssi::trace_plane_nurbs_uncertified(
            &cutting_plane(),
            &bad_wall,
            (0.5, 0.5),
            wall_domain(),
            band().zero(),
            band(),
        )
        .map(|_| ()),
        "NURBS wall",
        OperandDatum::ControlPoint(2),
        "NaN control point, trace_plane_nurbs_uncertified",
    );
    // The analytic pair, at both ℝ³ doors.
    let Surface::Sphere {
        frame: carrier_frame,
        radius,
        ..
    } = sphere()
    else {
        unreachable!("the sphere is a sphere")
    };
    let (axis, u_ref) = (carrier_frame.axis(), carrier_frame.u_ref());
    let bad_sphere = Surface::Sphere {
        frame: geom::Frame::new(Point3::new(f64::NAN, 0.0, 0.0), axis, u_ref),
        radius,
    };
    let centre = field(geom::SurfaceDatum::Center);
    expect(
        ssi::cylinder_sphere_ssi(&threaded_cylinder(), &bad_sphere, slab(), band()).map(|_| ()),
        "sphere",
        centre,
        "NaN sphere centre, cylinder_sphere_ssi",
    );
    expect(
        ssi::idealized_trace_r3(
            &threaded_cylinder(),
            &bad_sphere,
            Point3::new(0.11, 0.0, 0.99),
            slab(),
            band(),
        )
        .map(|_| ()),
        "second operand",
        centre,
        "NaN sphere centre, idealized_trace_r3",
    );
}

/// **Internal tangency still crosses, and the refusal does not say
/// otherwise.** Viviani's pose — a cylinder of half the sphere's radius
/// through its centre, touching it from inside at one point — meets the
/// sphere along a figure-eight that crosses itself at the tangency.
/// The pair's tangency decision refuses it, and its words must be true
/// of a pair that crosses.
#[test]
fn an_internally_tangent_pair_refuses_without_denying_the_crossing() {
    let viv = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.5, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
    };
    let e = ssi::cylinder_sphere_ssi(&viv, &surf::sphere(1.0), slab(), band()).unwrap_err();
    assert!(
        matches!(e, SsiError::PairTangent { .. }) && !e.to_string().contains("rather than cross"),
        "{e}"
    );
    let rendered = e.render(geom_brep::recourse::Reading::Build);
    assert!(!rendered.contains("rather than cross"), "{rendered}");
}

/// **The chart-speed mint**: a wall whose certified chart speed along an
/// axis is not a positive finite number is refused as itself, by axis.
///
/// `plane_nurbs_ssi` translates BOTH of its floors — seeding and
/// accounting — from metres into the wall's parameter domain by
/// dividing by the larger speed, and pads every tube per axis by the
/// rung over that axis's speed. A speed of `+∞` divides all of them to
/// exactly `0`: a floor no cell can reach and a tube of zero width.
/// Nothing downstream can then state the operation's own terms, so the
/// mint refuses before the first division rather than letting the sweep run
/// to its cell budget and answer in its place — the budget's sentence
/// ("your search exceeded the budget") would be the wrong DIAGNOSIS.
///
/// The fixture is a net at `1e200` m: every input is finite, the
/// derivative boxes are finite intervals, and their magnitudes overflow
/// when squared, so the speed along `u` comes out `+∞`.
#[test]
fn an_infinite_chart_speed_refuses_rather_than_receipting() {
    let m = 1.0e200;
    let w = wall_from_cols([
        (0.0, 0.0),
        (0.35 * m, 0.14 * m),
        (0.70 * m, 0.24 * m),
        (1.05 * m, 0.30 * m),
    ]);
    match ssi::plane_nurbs_ssi(&cutting_plane(), &w, wall_domain(), band()) {
        Err(SsiError::ChartSpeed(ChartSpeedRefusal::NotFinite { axis })) => {
            assert_eq!(
                axis,
                ChartAxis::U,
                "the net's magnitude is along u; v is the 0.8 m extrusion"
            );
        }
        Err(SsiError::CellBudget { budget }) => panic!(
            "WRONG DIAGNOSIS: the cell budget ({budget}) answered for a wall whose \
             chart speed is not finite — both floors translated to 0 and the sweep \
             ran until the budget stopped it"
        ),
        Err(other) => panic!("expected the chart-speed refusal, got {other}"),
        Ok(out) => panic!(
            "SILENT: a floor that translated to zero returned Ok with {} branches and \
             a receipt {:?}",
            out.branches.len(),
            out.exhaustiveness
        ),
    }
}

// ---------------------------------------------------------------------
// The closure trio and the differential pin
// ---------------------------------------------------------------------

#[test]
fn a_clipped_domain_ends_the_branch_on_the_boundary() {
    // The third closure trilean: `geom_brep::MarchRead::BranchOpenEnd`. The slab is
    // shrunk so the loop cannot stay inside it, and the branch ends
    // open on the named domain instead of closing. Its `x` faces cut the
    // cylinder (`x` from −0.05 to 0.11) rather than touch it: a face the
    // locus grazes holds a solution no box can isolate, and refuses.
    let (s, c) = (sphere(), threaded_cylinder());
    let mut d = slab();
    d.center = Point3::new(0.055, 0.0, 0.996);
    d.half_extent = 0.05;
    d.extent = 0.2;
    let out = ssi::cylinder_sphere_ssi(&c, &s, d, band());
    match out {
        Ok(o) => {
            assert!(!o.branches.is_empty());
            assert!(
                o.branches.iter().all(|b| b.end != BranchEnd::Closed),
                "a clipped slab cannot contain a closed loop"
            );
        }
        // A slab that clips this tightly may also fail to prove itself
        // exhausted; that is a typed refusal and equally acceptable —
        // what must never happen is a silently-closed loop.
        Err(SsiError::ExhaustivenessInconclusive(_)) => {}
        Err(e) => panic!("unexpected: {e}"),
    }
}

#[test]
fn the_c5_table_retires_the_arm_whose_proof_is_complete() {
    use geom::SurfaceKind;
    use geom_brep::{Rung, route};
    // Retired: all three C2 limbs certify.
    for (a, b) in [
        (SurfaceKind::Cylinder, SurfaceKind::Sphere),
        (SurfaceKind::Sphere, SurfaceKind::Cylinder),
    ] {
        let r = route(a, b);
        assert_eq!(r.rung, Rung::General);
        assert!(r.implemented, "{a:?}×{b:?} should be retired by PR 7");
        assert!(r.note.contains("IMPLICIT PAIR"), "{}", r.note);
    }
    // The plane × NURBS arm is live with all three limbs, and the note claims the
    // FULL certificate rather than a partial one — an arm goes
    // implemented only WITH its proof.
    for (a, b) in [
        (SurfaceKind::Plane, SurfaceKind::Nurbs),
        (SurfaceKind::Nurbs, SurfaceKind::Plane),
    ] {
        let r = route(a, b);
        assert_eq!(r.rung, Rung::General);
        assert!(r.implemented, "{a:?}×{b:?} is implemented");
        assert!(r.note.contains("IMPLICIT × CHART"), "{}", r.note);
        assert!(r.note.contains("certifies the whole chain"), "{}", r.note);
        assert!(r.note.contains("Bernstein composition"), "{}", r.note);
    }
    // Everything else on the general rung still refuses, and now names
    // its trace shape rather than a bare "unimplemented".
    // NURBS × NURBS retired with its own proof, the two-chart tube.
    let r = route(SurfaceKind::Nurbs, SurfaceKind::Nurbs);
    assert!(r.implemented, "Nurbs×Nurbs is implemented");
    assert!(r.note.contains("TWO-CHART"), "{}", r.note);
    // Cone × torus retired off the axis with its pose's apex and gap.
    let r = route(SurfaceKind::Cone, SurfaceKind::Torus);
    assert!(r.implemented, "Cone×Torus is implemented");
    assert!(r.note.contains("IMPLICIT PAIR"), "{}", r.note);
    // A cone against a cone or a sphere, marched from its ruling sweep's
    // witnesses.
    for (a, b) in [
        (SurfaceKind::Cone, SurfaceKind::Cone),
        (SurfaceKind::Cone, SurfaceKind::Sphere),
        (SurfaceKind::Sphere, SurfaceKind::Cone),
    ] {
        let r = route(a, b);
        assert!(r.implemented, "{a:?}×{b:?} is implemented");
        assert!(r.note.contains("IMPLICIT PAIR"), "{}", r.note);
    }
    let (a, b) = (SurfaceKind::Nurbs, SurfaceKind::Cylinder);
    let r = route(a, b);
    assert!(!r.implemented, "{a:?}×{b:?} must stay refused");
    assert!(
        r.note.contains("TRACE") || r.note.contains("trace shape"),
        "{a:?}×{b:?} must cite its trace shape: {}",
        r.note
    );
}

// ---------------------------------------------------------------------
// Per-predicate trios, the closure-tangent arm, and the K-funnel
// ---------------------------------------------------------------------

/// The three verdicts of one named predicate at a chosen margin — the
/// `intersect_table` trio convention, applied to the SSI funnel.
fn trio(name: impl geom_core::Decision) -> (geom_core::Sign, geom_core::Sign, bool) {
    let b = band();
    let definite = geom_core::k_stats::decide(name, Margin::of(definitely_positive()), b)
        .expect("definitely positive");
    let degenerate = geom_core::k_stats::decide(name, Margin::of(0.0), b).expect("exactly zero");
    // Between `zero` and `escalate`: the F6 band, placed relative to
    // the band this run resolved (module note on `inside_the_band`).
    let escalated = geom_core::k_stats::decide(name, Margin::of(inside_the_band()), b).is_err();
    (definite, degenerate, escalated)
}

#[test]
fn ssi_transversality_trio() {
    // Positive ⇒ march; Zero ⇒ the sliver band, refused toward C7
    // (`TransversalityBand`); in-band ⇒ F6 escalation. A definite
    // NEGATIVE is unreachable — the margin is `sin θ · arm`, a
    // magnitude — and the marcher folds it into the same refusal as
    // Zero rather than leaving an unhandled arm.
    let (d, z, e) = trio(geom_brep::MarchRead::Transversality);
    assert_eq!(d, geom_core::Sign::Positive);
    assert_eq!(z, geom_core::Sign::Zero);
    assert!(e, "the F6 band must escalate");
}

#[test]
fn ssi_closure_return_trio() {
    // Margin is how far the trace passes from its seed, past what their
    // residuals leave them apart: Zero ⇒ returned; Positive ⇒ another
    // strand, and the march goes on; in-band ⇒ escalation.
    let (d, z, e) = trio(geom_brep::MarchRead::ClosureReturn);
    assert_eq!(d, geom_core::Sign::Positive);
    assert_eq!(z, geom_core::Sign::Zero);
    assert!(e, "the F6 band must escalate");
}

#[test]
fn ssi_closure_sample_trio() {
    // Margin is `h − ‖x − x₀‖`: Positive ⇒ the sample stands within a step
    // of the seed; Negative ⇒ farther off. The march reads Zero and the
    // band as within, since the read only picks the samples a closed trace
    // keeps, and refuses on a poisoned margin.
    let (d, z, e) = trio(geom_brep::MarchRead::ClosureSample);
    assert_eq!(d, geom_core::Sign::Positive);
    assert_eq!(z, geom_core::Sign::Zero);
    assert!(e, "the predicate escalates in the band");
    let far = geom_core::k_stats::decide(
        geom_brep::MarchRead::ClosureSample,
        Margin::of(-definitely_positive()),
        band(),
    )
    .unwrap();
    assert_eq!(far, geom_core::Sign::Negative, "farther off than a step");
}

#[test]
fn ssi_tube_transversality_trio() {
    // Positive ⇒ the chain proves one arc; Zero ⇒ the enclosure
    // straddles, which is a genuine sliver (`TubeStraddles`, F6), not a
    // resolution to refine away; in-band ⇒ escalation.
    let (d, z, e) = trio(geom_brep::SectionLimbRead::TubeTransversality);
    assert_eq!(d, geom_core::Sign::Positive);
    assert_eq!(z, geom_core::Sign::Zero);
    assert!(e);
}

#[test]
fn the_closure_tangent_arm_that_refuses_a_cusp_or_crossing() {
    // `geom_brep::MarchRead::ClosureTangent`'s margin is `cos φ · arc`, and its
    // Zero/Negative arm is the one no end-to-end fixture reaches: from
    // the kinds this PR retires (cylinder × sphere) every closed
    // component is a smooth loop, so the trace always returns running
    // the way it left. The arm is exercised at the predicate, and the
    // refusal it produces is pinned by its payload and message — which
    // is what a consumer actually sees.
    let b = band();
    let closed = geom_core::k_stats::decide(
        geom_brep::MarchRead::ClosureTangent,
        Margin::of(definitely_positive()),
        b,
    )
    .unwrap();
    assert_eq!(closed, geom_core::Sign::Positive, "a genuine closure");
    let perpendicular =
        geom_core::k_stats::decide(geom_brep::MarchRead::ClosureTangent, Margin::of(0.0), b)
            .unwrap();
    assert_eq!(perpendicular, geom_core::Sign::Zero, "a crossing");
    let reversed = geom_core::k_stats::decide(
        geom_brep::MarchRead::ClosureTangent,
        Margin::of(-definitely_positive()),
        b,
    )
    .unwrap();
    assert_eq!(reversed, geom_core::Sign::Negative, "a cusp / retrace");
    // Both non-Positive arms produce this refusal, and it says so.
    let err = SsiError::SelfCrossingLocus {
        cos_phi: -0.87,
        arc_length: 0.42,
    };
    let msg = format!("{err}");
    assert!(msg.contains("wrong way"), "{msg}");
    assert!(msg.contains("cusps or crosses itself"), "{msg}");
}

#[test]
fn the_ssi_predicates_reach_the_k_funnel() {
    // Telemetry from birth (T5): every SSI decision goes through the
    // one funnel, so the verdict log — which records at f64, unlike the
    // `Probe` margin sink — sees them by name. This is the row that
    // would catch a raw comparison sneaking into the marcher.
    use geom_core::k_stats::Bracket;
    let (s, c) = (sphere(), threaded_cylinder());
    let mut d = SsiDomain {
        center: Point3::new(0.03, 0.0, 0.996),
        half_extent: 0.2,
        extent: 0.4,
        floor_scale: 1.0,
    };
    d.floor_scale = 1.0;
    let bracket = Bracket::open();
    let outcome = ssi::cylinder_sphere_ssi(&c, &s, d, band());
    let v = bracket.finish().verdicts;
    for name in [
        geom_brep::CsDecision::Coaxial.erased(),
        geom_brep::CsDecision::NearReach.erased(),
        geom_brep::CsDecision::FarReach.erased(),
        geom_brep::MarchRead::Transversality.erased(),
        geom_brep::MarchRead::StepProgress.erased(),
        geom_brep::SectionLimbRead::OnLocus.erased(),
        geom_brep::SectionLimbRead::HullSup.erased(),
        geom_brep::SectionLimbRead::TubeTransversality.erased(),
    ] {
        assert!(
            v.iter().any(|x| x.predicate == name),
            "{name} never reached the funnel ({outcome:?}; recorded: {:?})",
            v.iter()
                .map(|x| x.predicate)
                .collect::<std::collections::BTreeSet<_>>()
        );
    }
}

/// A clamped cubic × linear net of eight points collapsed to `spread`:
/// columns `spread·i` along `x`, rows `0` and `spread/2` along `z`.
fn collapsed_net(spread: f64) -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut control = Vec::with_capacity(8);
    for i in 0..4 {
        let x = spread * (i as f64);
        control.push(Point3::new(x, 0.0, 0.0));
        control.push(Point3::new(x, 0.0, 0.5 * spread));
    }
    NurbsSurface::new(ku, kv, control, vec![1.0; 8]).unwrap()
}

/// **A point net refuses on the zero-speed arm; a tiny net reads a
/// speed at or above its true one.**
///
/// A net whose spread is exactly zero has derivative boxes that are
/// exactly `[0, 0]`, so the outward norm reads `0` and the mint refuses
/// along `u`, the first axis it reads, before any floor is translated.
///
/// A net collapsed only to a tiny spread is not that wall. Its chart
/// speed along `u` at `u = 0` is exactly `3·‖P₁ − P₀‖`, read here off
/// the stored control points, so the certified sup must be at least
/// that. A round-to-nearest fold of the box's squares read below it at
/// `1e-160` (`2.99998e-160` against `3e-160`) and read exactly `0`
/// further down, where a tiny square underflows. The outward square
/// rounds UP, so the sup stays at or above the true speed, the zero
/// arm does not answer, and the sweep excludes the one cell, which the
/// cutting plane misses by ~0.39 m.
#[test]
fn a_point_net_refuses_on_the_zero_speed_arm_and_a_tiny_net_reads_at_least_its_true_speed() {
    match ssi::plane_nurbs_ssi(&cutting_plane(), &collapsed_net(0.0), wall_domain(), band()) {
        Err(SsiError::ChartSpeed(ChartSpeedRefusal::Zero { axis: ChartAxis::U })) => {}
        other => {
            panic!("a point net: expected the zero-speed arm to answer by name, got {other:?}")
        }
    }
    for spread in [1.0e-160f64, 1.0e-200, 1.0e-260, 1.0e-300, 1.0e-315] {
        let net = collapsed_net(spread);
        let c = net.control();
        // `S_u(0) = 3·(P₁ − P₀)` for a clamped cubic, with `P₁` the
        // next column (index 2: the net is column-major over `v`).
        // `3·Δ` rounds to nearest, so it steps one ulp down to stay a
        // lower bound on the true speed.
        let true_speed = (3.0 * (c[2] - c[0]).norm()).next_down();
        match ssi::plane_nurbs_ssi(&cutting_plane(), &net, wall_domain(), band()) {
            Ok(out) => {
                let speed = out.exhaustiveness.lane.speed().map(|s| s.get());
                assert!(
                    speed.is_some_and(|s| s >= true_speed),
                    "spread {spread:e}: the certified chart speed {speed:?} is below the \
                     true speed {true_speed:e}"
                );
                assert!(
                    out.branches.is_empty(),
                    "spread {spread:e}: the plane misses the net"
                );
            }
            other => panic!(
                "spread {spread:e}: expected a certified speed and an excluded cell, got \
                 {other:?}"
            ),
        }
    }
}

/// The certifiable wall's section with both rows at heights `z0` and
/// `z1`: the extrusion along `v` is `z1 − z0`.
fn wall_rows_at(z0: f64, z1: f64) -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut control = Vec::with_capacity(8);
    for (x, y) in [(0.0, 0.0), (0.35, 0.14), (0.70, 0.24), (1.05, 0.30)] {
        control.push(Point3::new(x, y, z0));
        control.push(Point3::new(x, y, z1));
    }
    NurbsSurface::new(ku, kv, control, vec![1.0; 8]).unwrap()
}

/// **A degenerate chart refuses by axis, at both doors.** Four walls, one
/// per arm of the mint: constant along `u` (a point net), constant along
/// `v` (no extrusion), no finite speed bound along `u` (a net at
/// `1e200` m) and along `v` (an extrusion `1e200` m tall). Each refuses
/// with the axis it lands on at `plane_nurbs_ssi` and at the edge lane's
/// `plane_nurbs_limbs`, which carries the same refusal in its own
/// vocabulary — before its schedule, whose foot points and normal sines
/// cannot be stated on such a wall and would otherwise answer in the
/// mint's place.
#[test]
fn a_degenerate_chart_refuses_by_axis_at_both_doors() {
    let m = 1.0e200;
    let cases = [
        (
            "point net",
            collapsed_net(0.0),
            ChartSpeedRefusal::Zero { axis: ChartAxis::U },
        ),
        (
            "no extrusion",
            wall_rows_at(0.4, 0.4),
            ChartSpeedRefusal::Zero { axis: ChartAxis::V },
        ),
        (
            "net at 1e200 m",
            wall_from_cols([
                (0.0, 0.0),
                (0.35 * m, 0.14 * m),
                (0.70 * m, 0.24 * m),
                (1.05 * m, 0.30 * m),
            ]),
            ChartSpeedRefusal::NotFinite { axis: ChartAxis::U },
        ),
        (
            "extrusion 1e200 m tall",
            wall_rows_at(0.0, m),
            ChartSpeedRefusal::NotFinite { axis: ChartAxis::V },
        ),
    ];
    let carrier = geom::NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![Point3::new(0.0, 0.0, 0.4), Point3::new(1.05, 0.30, 0.4)],
        vec![1.0, 1.0],
    )
    .unwrap();
    for (name, wall, want) in cases {
        match ssi::plane_nurbs_ssi(&cutting_plane(), &wall, wall_domain(), band()) {
            Err(ref err @ SsiError::ChartSpeed(got)) => {
                assert_eq!(
                    got, want,
                    "{name}: plane_nurbs_ssi refused on the wrong axis"
                );
                // The same fact of the face ends alike at both doors.
                let ending = err.ending(geom_brep::recourse::Reading::Build);
                let edge = geom_brep::PlaneNurbsRefusal::ChartSpeed(got)
                    .ending(geom_brep::recourse::Reading::Build);
                assert_eq!(ending, edge, "{name}: the two doors' endings");
            }
            other => panic!("{name}: plane_nurbs_ssi expected {want:?}, got {other:?}"),
        }
        match geom_brep::plane_nurbs_limbs::<f64>(
            &geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
            carrier.knot_values().domain(),
            &cutting_plane(),
            &wall,
            fixture_lever(1.0),
            band(),
        ) {
            Err(geom_brep::PlaneNurbsRefusal::ChartSpeed(got)) => {
                assert_eq!(
                    got, want,
                    "{name}: plane_nurbs_limbs refused on the wrong axis"
                );
            }
            other => panic!("{name}: plane_nurbs_limbs expected {want:?}, got {other:?}"),
        }
    }
}

/// **A tiny net the plane DOES meet traces, reports the region it lies
/// in, or refuses by the kind its size earns**, never `Ok` with nothing
/// in it. Paired with the row above, whose `Ok`-empty answers are honest
/// only because its plane misses.
///
/// The net is `3·spread` long and `spread/2` tall, and the plane runs
/// along it a quarter of the spread above its bottom edge. Three
/// regions, placed against ε so every ε of the battery reads the same
/// kinds:
///
/// - where that quarter spread is past ε, the locus is coincident with
///   neither long side, and the branch is traced and certified end to
///   end, between the crossings on the two short sides;
/// - where it is within ε, the locus is coincident with both long
///   sides, and the answer is the two sides' regions;
/// - from `1e-200` down, the chart speed's certified sup reads far above
///   the wall's true speed (its squares round up from below the
///   subnormal range), so the wall's slope across its side reads as
///   zero and the strip refuses as the surfaces' tangency along it, the
///   transversality decision's ending.
#[test]
fn a_tiny_net_the_plane_meets_traces_or_refuses_by_the_kind_its_size_earns() {
    let dom = SsiDomain {
        center: Point3::new(0.0, 0.0, 0.0),
        half_extent: 2.0,
        extent: 1.5,
        floor_scale: 1.0,
    };
    let bottom = ChartSide {
        fixed: ChartAxis::V,
        end: ChartEnd::Low,
    };
    let top = ChartSide {
        fixed: ChartAxis::V,
        end: ChartEnd::High,
    };
    for s in [
        1.0e-2f64, 1.0e-3, 1.0e-4, 1.0e-5, 1.0e-6, 1.0e-7, 1.0e-8, 1.0e-9, 1.0e-10, 1.0e-11,
        1.0e-12, 1.0e-100, 1.0e-160, 1.0e-200, 1.0e-260, 1.0e-300, 1.0e-315,
    ] {
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.25 * s),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let r = ssi::plane_nurbs_ssi(&plane, &collapsed_net(s), dom, band());
        let at = format!("spread {s:e} at ε {:e}", band().zero());
        if s <= 1.0e-200 {
            assert!(
                matches!(&r, Err(SsiError::BoundaryTangent { side, .. }) if *side == bottom),
                "{at}: {r:?}"
            );
        } else if 0.25 * s > band().zero() {
            let out = r.unwrap_or_else(|e| panic!("{at}: the branch is not traced: {e}"));
            assert_eq!(out.branches.len(), 1, "{at}");
            assert!(out.boundary.is_empty(), "{at}: {:?}", out.boundary);
            let b = &out.branches[0];
            let span = (b.carrier().eval(b.params().1) - b.carrier().eval(b.params().0)).norm();
            // The net's columns run from 0 to 3·spread along x.
            assert!(
                (span - 3.0 * s).abs() <= 1.0e-6 * s,
                "{at}: the carrier spans {span:e} m"
            );
        } else {
            let out = r.unwrap_or_else(|e| panic!("{at}: expected the regions: {e}"));
            assert!(out.branches.is_empty(), "{at}");
            let sides: Vec<ChartSide> = out
                .boundary
                .iter()
                .map(|c| match c {
                    SsiBoundaryContact::Side { side, .. } => *side,
                    SsiBoundaryContact::Corner { .. } => panic!("{at}: a corner: {c:?}"),
                })
                .collect();
            assert_eq!(sides, [bottom, top], "{at}");
        }
    }
}

/// **An unusable domain refuses at the door, by its knob**, at every
/// SSI door's rule (`SsiDomain::check`): never routed into the floor
/// door, where an unreadable slab used to read as a scale and end
/// "move the geometry nearer the origin". A zero half-extent is an
/// empty domain, and refuses too: an `Ok` with no branch over it would
/// be evidence of nothing.
#[test]
fn an_unusable_domain_refuses_by_its_knob_at_the_door() {
    use geom_brep::DomainField;
    use geom_brep::recourse::Reading;

    let rows = [
        (
            SsiDomain {
                half_extent: f64::NAN,
                ..slab()
            },
            DomainField::HalfExtent,
        ),
        (
            SsiDomain {
                half_extent: f64::INFINITY,
                ..slab()
            },
            DomainField::HalfExtent,
        ),
        (
            SsiDomain {
                half_extent: -1.0,
                ..slab()
            },
            DomainField::HalfExtent,
        ),
        (
            SsiDomain {
                half_extent: 0.0,
                ..slab()
            },
            DomainField::HalfExtent,
        ),
        (
            SsiDomain {
                center: Point3::new(f64::NAN, 0.0, 0.0),
                ..slab()
            },
            DomainField::Center,
        ),
        (
            SsiDomain {
                extent: 0.0,
                ..slab()
            },
            DomainField::Extent,
        ),
        (
            SsiDomain {
                floor_scale: f64::NAN,
                ..slab()
            },
            DomainField::FloorScale,
        ),
    ];
    for (d, want) in rows {
        let r3 = ssi::cylinder_sphere_ssi(&threaded_cylinder(), &sphere(), d, band());
        let chart = ssi::plane_nurbs_ssi(&cutting_plane(), &certifiable_wall(), d, band());
        for r in [r3, chart] {
            let Err(ref e @ SsiError::DomainUnusable { field, .. }) = r else {
                panic!("{d:?}: expected the domain door, got {r:?}");
            };
            assert_eq!(field, want, "{d:?}");
            let shown = e.render(Reading::Build);
            assert!(
                !shown.contains("nearer the origin") && shown.contains("Recourse: give the domain"),
                "{shown}"
            );
        }
    }
}

/// **A floor no bisection of its domain can reach refuses by name, on
/// both lanes, before any sweep runs.**
///
/// Chart lane: the certifiable wall scaled to `1e150` m has a finite
/// certified chart speed of about `1e150` m per chart unit, so the
/// accounting floor of ε metres is about `ε·1e-150` chart units, far
/// below the `[0, 1]` domain's finest cell. The sweep used to refine
/// toward it until the cell budget answered in the floor's place.
///
/// ℝ³ lane: D4 ¶1 claims micron-to-kilometre coverage with ~4 orders of
/// f64 headroom at km scale; this is that claim as a check. A slab at
/// `1e8` m with a `1e-8` m accounting floor (stated in metres, so the
/// same width at every ε of the battery) cannot be resolved, because
/// two adjacent floats there are `1.49e-8` m apart.
#[test]
fn a_floor_no_bisection_reaches_refuses_by_name_on_both_lanes() {
    use geom_brep::recourse::Reading;
    use geom_brep::{ExhaustLane, FloorFault, FloorKind};

    let m = 1.0e150;
    let wall = wall_from_cols([
        (0.0, 0.0),
        (0.35 * m, 0.14 * m),
        (0.70 * m, 0.24 * m),
        (1.05 * m, 0.30 * m),
    ]);
    let chart = ssi::plane_nurbs_ssi(&cutting_plane(), &wall, wall_domain(), band());
    let Err(ref err @ SsiError::FloorUnresolvable(r)) = chart else {
        panic!("the 1e150 m wall: expected the floor door, got {chart:?}");
    };
    assert_eq!(r.floor, FloorKind::Accounting);
    let ExhaustLane::Chart { speed } = r.lane else {
        panic!("the chart lane refused on the ℝ³ lane: {r:?}");
    };
    assert!(
        speed.get() > 1.0e150 && speed.get() < 1.0e151,
        "{:e}",
        speed.get()
    );
    assert_eq!(
        r.meters,
        SSI_FLOOR * band().zero(),
        "the caller's own metres"
    );
    let gap = 1.0 - 1.0f64.next_down();
    assert_eq!(
        r.fault,
        FloorFault::BelowResolution {
            resolution: gap,
            reach: 1.0
        }
    );
    let shown = err.render(Reading::Build);
    assert!(
        shown.contains(&format!(
            "m is {:e} chart units at a certified chart speed of {:e} m per chart unit, \
             which the domain cannot resolve",
            r.width,
            speed.get()
        )) && shown.contains("Recourse: bring the spline face within the model's size range"),
        "{shown}"
    );

    let at = Point3::new(1.0e8, 0.0, 0.0);
    let far = Surface::Sphere {
        frame: geom::Frame::new(at, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let cylinder = match threaded_cylinder() {
        Surface::Cylinder {
            frame: carrier_frame,
            radius,
        } => {
            let (origin, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(origin.x + at.x, origin.y, origin.z),
                    axis,
                    u_ref,
                ),
                radius,
            }
        }
        other => panic!("{other:?}"),
    };
    let domain = SsiDomain {
        center: at,
        floor_scale: SsiDomain::floor_scale_for(1.0e-8, band()),
        ..slab()
    };
    let r3 = ssi::cylinder_sphere_ssi(&cylinder, &far, domain, band());
    let Err(ref err @ SsiError::FloorUnresolvable(r)) = r3 else {
        panic!("the slab at 1e8 m: expected the floor door, got {r3:?}");
    };
    assert!(matches!(r.lane, ExhaustLane::R3), "{r:?}");
    assert_eq!(r.floor, FloorKind::Accounting);
    let reach = 1.0e8 + slab().half_extent;
    let FloorFault::BelowResolution {
        resolution,
        reach: got,
    } = r.fault
    else {
        panic!("{r:?}");
    };
    assert!(
        got >= reach && resolution > r.width && resolution < 2.0e-8,
        "{r:?}"
    );
    let shown = err.render(Reading::Build);
    assert!(
        shown.contains("Recourse: move the geometry nearer the origin"),
        "{shown}"
    );
}

/// The threaded cylinder × unit sphere, both translated to `x` along the
/// first axis, with the slab centred there.
fn far_cylinder_sphere(x: f64) -> (Surface<f64>, Surface<f64>, SsiDomain) {
    let at = Point3::new(x, 0.0, 0.0);
    let far = Surface::Sphere {
        frame: geom::Frame::new(at, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let cylinder = match threaded_cylinder() {
        Surface::Cylinder {
            frame: carrier_frame,
            radius,
        } => {
            let (origin, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Surface::Cylinder {
                frame: geom::Frame::new(Point3::new(origin.x + x, origin.y, origin.z), axis, u_ref),
                radius,
            }
        }
        other => panic!("{other:?}"),
    };
    let domain = SsiDomain {
        center: at,
        ..slab()
    };
    (cylinder, far, domain)
}

/// The cutting plane and the certifiable wall, both translated to `x`
/// along the first axis.
fn far_plane_wall(x: f64) -> (Surface<f64>, NurbsSurface<f64>) {
    let wall = wall_from_cols(certifiable_cols().map(|(u, v)| (u + x, v)));
    let plane = match cutting_plane() {
        Surface::Plane {
            frame: carrier_frame,
        } => {
            let (origin, normal, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(origin.x + x, origin.y, origin.z),
                    normal,
                    u_ref,
                ),
            }
        }
        other => panic!("{other:?}"),
    };
    (plane, wall)
}

/// The run's band shape at tolerance `eps`: the same `K`.
fn band_at(eps: f64) -> geom_core::Band {
    geom_core::Band::linear_at(geom_core::Tol::witness(), eps).unwrap()
}

/// **A quadric pair far from the origin certifies where the march keeps
/// its states within ε.** The march keeps its least-residual state, read
/// on the band ([`geom_brep::ssi::march`]), and no reach of the
/// coordinates refuses before it: at ε = `1e-9` both loops certify from
/// `1e5` to `2.2e6` m.
#[test]
fn a_far_quadric_pair_certifies_where_its_coordinates_resolve_the_march() {
    let b = band_at(1.0e-9);
    for x in [1.0e5, 1.3e5, 2.0e6, 2.2e6] {
        let (c, s, d) = far_cylinder_sphere(x);
        match ssi::cylinder_sphere_ssi(&c, &s, d, b) {
            Ok(o) => assert_eq!(o.branches.len(), 2, "at {x:e} m"),
            Err(e) => panic!("at {x:e} m: expected both loops certified, got {e:?}"),
        }
    }
}

/// **The same pair at `1e8` m, far outside the session box, refuses**,
/// and never by a reach of its coordinates: its curvature holds its steps
/// short against the tolerance, past the step budget. At `1e8` m the
/// accounting floor is stated as `1e-7` m so the floor door passes and the
/// march's own door is what refuses.
#[test]
fn a_far_quadric_pair_outside_the_box_refuses_by_its_step_budget() {
    // Pinned red since ONEROUND's PR 11605 gave the march's settle 64 corrections
    // and a target in place: the pair refuses on its step's progress, not its
    // step budget
    // (`work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`).
    test_utils::pinned_red::row(
        eps(),
        &test_utils::pinned_red::every_row(),
        "a far quadric pair outside the box refuses by its step budget",
        &["expected the step budget's refusal, got Err(Escalated { decision: StepProgress"],
        a_far_quadric_pair_outside_the_box_refuses_by_its_step_budget_row,
    );
}

/// The row [`a_far_quadric_pair_outside_the_box_refuses_by_its_step_budget`] runs, under its pin.
fn a_far_quadric_pair_outside_the_box_refuses_by_its_step_budget_row() {
    let b = band_at(1.0e-9);
    let (c, s, d) = far_cylinder_sphere(1.0e8);
    let d = SsiDomain {
        floor_scale: SsiDomain::floor_scale_for(1.0e-7, b),
        ..d
    };
    match ssi::cylinder_sphere_ssi(&c, &s, d, b) {
        Err(SsiError::StepBudget { .. }) => {}
        other => panic!("expected the step budget's refusal, got {other:?}"),
    }
}

/// **An oversized domain around geometry at the origin settles where
/// the geometry is**, not at the domain's far corner: the march's
/// states lie on the operands, and its settle is read there. Both loops
/// certified at the merge base with these half-extents.
#[test]
fn a_wide_slab_around_a_quadric_pair_at_the_origin_settles_where_the_pair_is() {
    let b = band_at(1.0e-9);
    for half_extent in [3.0e6, 6.0e6] {
        let d = SsiDomain {
            half_extent,
            ..slab()
        };
        let out = ssi::cylinder_sphere_ssi(&threaded_cylinder(), &sphere(), d, b)
            .unwrap_or_else(|e| panic!("half-extent {half_extent:e} m: {e:?}"));
        assert_eq!(out.branches.len(), 2, "half-extent {half_extent:e} m");
    }
}

/// The spline lane's twin: a wide window around a wall at the origin
/// settles on the wall.
#[test]
fn a_wide_window_around_a_wall_at_the_origin_settles_where_the_wall_is() {
    let b = band_at(1.0e-12);
    let d = SsiDomain {
        half_extent: 1000.0,
        ..wall_domain()
    };
    let out = ssi::plane_nurbs_ssi(&cutting_plane(), &certifiable_wall(), d, b)
        .expect("certified at the merge base: the wall sits at the origin");
    assert_eq!(out.branches.len(), 1);
}

/// **Where no operand is bounded, the march still keeps its states
/// within ε.** The threaded cylinder against a plane through it, both
/// unbounded, traced over a 3e6 m domain at ε = `1e-9`: the states lie on
/// the operands near the seed, so the trace certifies.
#[test]
fn a_domain_no_operand_bounds_traces_where_the_states_lie() {
    let b = band_at(1.0e-9);
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let d = SsiDomain {
        half_extent: 3.0e6,
        ..slab()
    };
    let r = ssi::idealized_trace_r3(
        &threaded_cylinder(),
        &plane,
        Point3::new(0.11, 0.0, 0.5),
        d,
        b,
    );
    assert!(r.is_ok(), "the trace certifies: {r:?}");
}

/// **A plane × NURBS wall far from the origin certifies wherever it sits
/// in the session box**: its door reads the pair about an anchor of their
/// own ([`geom_brep::ssi`]'s `pose`), so at each admitted ε
/// (`crate::shared::tol::ADMITTED_EPS`) the branch certifies at 20 to 900 m. At `1e8` m, far outside
/// the box, the world cannot store a carrier within ε (its coordinates
/// are 1.5e-8 m apart), and the carrier put on the world's grid fails
/// limb 1 until the step budget stops refinement.
#[test]
fn a_far_plane_wall_pair_certifies_wherever_it_sits_in_the_box() {
    for eps in crate::shared::tol::ADMITTED_EPS {
        let b = band_at(eps);
        for x in [20.0, 40.0, 60.0, 500.0, 520.0, 700.0, 900.0] {
            let (p, w) = far_plane_wall(x);
            match ssi::plane_nurbs_ssi(&p, &w, wall_domain(), b) {
                Ok(o) => assert_eq!(o.branches.len(), 1, "ε {eps:e} at {x} m"),
                Err(e) => panic!("ε {eps:e} at {x} m: expected the branch certified, got {e:?}"),
            }
        }
        let (p, w) = far_plane_wall(1.0e8);
        match ssi::plane_nurbs_ssi(&p, &w, wall_domain(), b) {
            Err(SsiError::RefinementExhausted { .. }) => {}
            other => panic!("ε {eps:e} at 1e8 m: expected refinement exhausted, got {other:?}"),
        }
    }
}

/// **A wall far larger than the session box refuses at its accounting.**
/// A wall near the origin scaled to a thousand times the session box
/// (1e6 m, at every ε): its exhaustiveness accounting refuses rather than
/// truncate. Which way depends on ε: up to 1e-10 the accounting floor,
/// ε over the chart's speed of 1.1e6 m per chart unit, is below the
/// chart's resolution, and the floor refuses before a cell is cut; from
/// 1e-9 the subdivision runs past its cell budget. Between the two either
/// refusal is the accounting's.
#[test]
fn a_wall_too_large_for_its_coordinates_refuses_at_its_accounting() {
    use geom_brep::FloorKind;
    let m = 1.0e3 * geom_core::tolerance::SESSION_BOX_EXTENT;
    let wide = wall_from_cols(certifiable_cols().map(|(u, v)| (u * m, v * m)));
    let e = eps();
    match ssi::plane_nurbs_ssi(&cutting_plane(), &wide, wall_domain(), band()) {
        Err(SsiError::CellBudget { .. }) if e > 1.0e-10 => {}
        Err(SsiError::FloorUnresolvable(r)) if r.floor == FloorKind::Accounting && e < 1.0e-9 => {}
        other => panic!("wide {m:e} at ε {e:e}: expected the accounting's refusal, got {other:?}"),
    }
}

/// **A short branch traces at the caller's extent.** The collapsed net
/// at spread `1e-2`, against a plane that meets it, has a branch 3 cm
/// long, in a domain of 1.5 m extent. Its two ends are the boundary
/// pass's crossings, so the branch is traced between them, the extent no
/// part of it, and certifies without the caller naming a smaller extent.
#[test]
fn a_short_branch_traces_at_the_callers_extent() {
    let spread = 1.0e-2;
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.25 * spread),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let dom = SsiDomain {
        center: Point3::new(0.0, 0.0, 0.0),
        half_extent: 2.0,
        extent: 1.5,
        floor_scale: 1.0,
    };
    let out = ssi::plane_nurbs_ssi(&plane, &collapsed_net(spread), dom, band())
        .unwrap_or_else(|e| panic!("the short branch is not traced: {e}"));
    assert_eq!(out.branches.len(), 1);
    let b = &out.branches[0];
    let span = (b.carrier().eval(b.params().1) - b.carrier().eval(b.params().0)).norm();
    assert!(
        (span - 3.0 * spread).abs() < 1.0e-6,
        "the carrier spans {span:e} m"
    );
}

/// A flat bilinear wall in `y = 0`, `width` wide along `x` and `height`
/// tall along `z`.
fn flat_wall(width: f64, height: f64) -> NurbsSurface<f64> {
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    NurbsSurface::new(
        knots(),
        knots(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 0.0, height),
            Point3::new(width, 0.0, 0.0),
            Point3::new(width, 0.0, height),
        ],
        vec![1.0; 4],
    )
    .unwrap()
}

/// **A plane clipping a wall's corner traces the clip, however short.**
/// A flat square wall of side `w` cut by the plane `x + z = d`: the
/// branch is the segment from `(d, 0, 0)` to `(0, 0, d)`, `d·√2` long.
///
/// On the 1 m wall, from `d = 0.01` (1.4 cm) to `0.2` (28 cm) at extents
/// of 1 m and 1.5 m, and on the 100 m wall at a 200 m extent, every clip
/// certifies as one branch end to end, traced between the two
/// crossings the boundary pass certifies. A boolean meets clips like these routinely, and no one
/// extent serves both them and the body they are cut from.
#[test]
fn a_plane_clipping_a_walls_corner_traces_the_clip_however_short() {
    let s2 = std::f64::consts::FRAC_1_SQRT_2;
    let mut rows = Vec::new();
    for d in [0.01, 0.02, 0.03, 0.05, 0.08, 0.1, 0.15, 0.2] {
        for extent in [1.0, 1.5] {
            rows.push((1.0, d, extent));
        }
    }
    rows.extend([(100.0, 1.0, 200.0), (100.0, 2.5, 200.0)]);
    for (w, d, extent) in rows {
        let clip = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(d, 0.0, 0.0),
                Vec3::new(s2, 0.0, s2),
                Vec3::new(s2, 0.0, -s2),
            ),
        };
        let dom = SsiDomain {
            center: Point3::new(0.0, 0.0, 0.0),
            half_extent: 2.0 * w,
            extent,
            floor_scale: 1.0,
        };
        let at = format!(
            "d = {d} on the {w} m wall at extent {extent} m, ε {:e}",
            band().zero()
        );
        let out = ssi::plane_nurbs_ssi(&clip, &flat_wall(w, w), dom, band())
            .unwrap_or_else(|e| panic!("{at}: the clip is not traced: {e}"));
        assert_eq!(out.branches.len(), 1, "{at}");
        let b = &out.branches[0];
        let span = (b.carrier().eval(b.params().1) - b.carrier().eval(b.params().0)).norm();
        assert!(
            (span - d * std::f64::consts::SQRT_2).abs() < 1.0e-6 * d,
            "{at}: the carrier spans {span:e} m"
        );
    }
}

/// A plane through the corner `(0, 0, 0)` of the flat `w` wall along
/// the normal `(1, 0, 1)/√2`, moved `d` into the wall (`x + z = d`).
fn corner_clip(d: f64) -> Surface<f64> {
    let s2 = std::f64::consts::FRAC_1_SQRT_2;
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(d, 0.0, 0.0),
            Vec3::new(s2, 0.0, s2),
            Vec3::new(s2, 0.0, -s2),
        ),
    }
}

/// The plane `x = off`, parallel to the flat wall's `u = 0` edge and
/// `off` inside it.
fn edge_plane(off: f64) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(off, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ),
    }
}

/// The domain around a `w` wall at the origin, at feature extent
/// `extent`.
fn wall_box(w: f64, extent: f64) -> SsiDomain {
    SsiDomain {
        center: Point3::new(0.0, 0.0, 0.0),
        half_extent: 2.0 * w,
        extent,
        floor_scale: 1.0,
    }
}

/// The one region an outcome reports and no branch, for a plane within
/// ε of a corner or side but off the wall: the region's reach is at
/// most `2ε`. The receipt excludes every cell, since no point of the
/// wall meets the plane exactly; the region is the boundary pass's.
fn one_region_off_the_wall(what: &str, r: Result<geom_brep::SsiOutcome, SsiError>) -> f64 {
    let out = r.unwrap_or_else(|e| panic!("{what}: expected a region, got {e}"));
    assert!(out.branches.is_empty(), "{what}: no branch: {out:?}");
    let [region] = out.boundary.as_slice() else {
        panic!("{what}: expected one region, got {:?}", out.boundary);
    };
    let reach = region_reach(*region);
    assert!(reach <= 2.0 * band().zero(), "{what}: reach {reach:e}");
    reach
}

/// The one region an outcome reports and no branch, with its rendered
/// text checked to say "region".
fn one_region(what: &str, r: Result<geom_brep::SsiOutcome, SsiError>) -> SsiBoundaryContact {
    let out = r.unwrap_or_else(|e| panic!("{what}: expected a region, got {e}"));
    assert!(out.branches.is_empty(), "{what}: no branch: {out:?}");
    let [region] = out.boundary.as_slice() else {
        panic!("{what}: expected one region, got {:?}", out.boundary);
    };
    assert!(
        out.exhaustiveness.contact > 0,
        "{what}: the receipt banks the region: {}",
        out.exhaustiveness
    );
    let shown = region.to_string();
    assert!(
        shown.contains("a region") && shown.contains("m of the"),
        "{what}: {shown}"
    );
    *region
}

/// **A plane through a wall's corner vertex reports the corner's
/// region.** The flat 1 m wall cut by `x + z = 0` meets the plane at
/// the corner `(0, 0, 0)` alone. The boundary pass reads the corner's
/// distance from the plane as zero and the plane distance's two inward
/// partials as one-signed and of one sign over a corner cell, so the
/// locus leaves the domain there: the answer is a `Corner` region
/// whose reach is the band, no branch, and the receipt banks the cell.
#[test]
fn a_plane_through_a_walls_corner_vertex_reports_a_corner_region() {
    let eps = band().zero();
    let r = ssi::plane_nurbs_ssi(
        &corner_clip(0.0),
        &flat_wall(1.0, 1.0),
        wall_box(1.0, 1.0),
        band(),
    );
    match one_region("the corner touch", r) {
        SsiBoundaryContact::Corner { corner, reach } => {
            assert_eq!(
                corner,
                ChartCorner {
                    u: ChartEnd::Low,
                    v: ChartEnd::Low
                }
            );
            assert!(reach >= eps && reach <= 2.0 * eps, "reach {reach:e}");
        }
        other => panic!("the corner touch: expected the corner, got {other:?}"),
    }
}

/// **A plane flush with a wall's edge reports the side's region.** The
/// flat 1 m wall meets the plane `z = 0` along its bottom edge, and the
/// plane `x = off` along its `u = 0` edge for `off` up to just under ε.
/// The side lies within the band of the plane, and the wall's slope
/// across it is one-signed over a strip beside it, so the answer is a
/// `Side` region, with no fitted copy of the wall's own edge.
#[test]
fn a_plane_flush_with_a_walls_edge_reports_a_side_region() {
    let eps = band().zero();
    let bottom = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.7, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let mut rows = vec![(
        "the bottom edge".to_owned(),
        bottom,
        ChartSide {
            fixed: ChartAxis::V,
            end: ChartEnd::Low,
        },
        0.0,
    )];
    for off in [0.0, 0.3 * eps, 0.9 * eps] {
        rows.push((
            format!("the u = 0 edge, offset {off:e} m"),
            edge_plane(off),
            ChartSide {
                fixed: ChartAxis::U,
                end: ChartEnd::Low,
            },
            off,
        ));
    }
    for (what, plane, want, off) in rows {
        let r = ssi::plane_nurbs_ssi(&plane, &flat_wall(1.0, 1.0), wall_box(1.0, 1.0), band());
        match one_region(&what, r) {
            SsiBoundaryContact::Side { side, reach } => {
                assert_eq!(side, want, "{what}");
                assert!(
                    reach >= off + eps && reach <= off + 2.0 * eps,
                    "{what}: reach {reach:e}"
                );
            }
            other => panic!("{what}: expected the side, got {other:?}"),
        }
    }
}

/// **No answer within ε forks on its sign, and a region is reported
/// only where the locus is within ε of the boundary.** The corner clip
/// `x + z = d` and the edge plane `x = d` on the 1 m wall, half an ε,
/// three ε and four fifths of `Kε` inside and outside it. Half an ε is
/// decided Zero (D4: within ε the distance is zero, whatever its sign),
/// so inside and outside alike the answer is the corner's or side's
/// region, with a reach that holds the crossings inside and the empty
/// strip outside. Three ε and `0.8Kε` are not Zero: inside, the answer
/// is the branch, the clip's `d·√2` between its crossings, the edge
/// plane's 1 m along the side; outside, the plane misses the domain, and
/// the exact empty answer stands. Every ε. Red under a distance within ε
/// read by its sign.
#[test]
fn an_offset_inside_the_band_answers_by_its_distance_never_by_its_sign() {
    let eps = band().zero();
    let wall = flat_wall(1.0, 1.0);
    for k in [0.5, 3.0, 0.8 * band().escalate() / eps] {
        let d = k * eps;
        for (what, plane, span) in [
            (
                format!("the corner clip {k}ε"),
                corner_clip(d),
                d * std::f64::consts::SQRT_2,
            ),
            (format!("the edge plane {k}ε"), edge_plane(d), 1.0),
        ] {
            let what = format!("{what} inside");
            let inside = ssi::plane_nurbs_ssi(&plane, &wall, wall_box(1.0, 1.0), band());
            if d <= eps {
                let reach = region_reach(one_region(&what, inside));
                // The crossings lie `d` from the corner, `d` from the side.
                assert!(
                    reach >= d && reach <= d + 2.0 * eps,
                    "{what}: reach {reach:e}"
                );
            } else {
                let (_, got) = one_branch(&what, inside);
                assert!((got - span).abs() <= 1.0e-2 * span, "{what}: spans {got:e}");
            }
        }
        for (what, plane) in [
            (format!("the corner clip −{k}ε"), corner_clip(-d)),
            (format!("the edge plane −{k}ε"), edge_plane(-d)),
        ] {
            let what = format!("{what} outside");
            let out = ssi::plane_nurbs_ssi(&plane, &wall, wall_box(1.0, 1.0), band());
            if d <= eps {
                one_region_off_the_wall(&what, out);
            } else {
                let out = out.unwrap_or_else(|e| panic!("{what}: {e}"));
                assert!(
                    out.branches.is_empty() && out.boundary.is_empty(),
                    "{what}: the empty answer, got {out:?}"
                );
                assert_eq!(out.exhaustiveness.contact, 0, "{what}");
            }
        }
    }
}

/// The flat `w` wall of [`flat_wall`] with the control weights `weights`
/// (in the net's order): the same square, reparametrised.
fn weighted_wall(w: f64, weights: [f64; 4]) -> NurbsSurface<f64> {
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    NurbsSurface::new(
        knots(),
        knots(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 0.0, w),
            Point3::new(w, 0.0, 0.0),
            Point3::new(w, 0.0, w),
        ],
        weights.to_vec(),
    )
    .unwrap()
}

/// The reach of the one region `out` reports.
fn region_reach(region: SsiBoundaryContact) -> f64 {
    match region {
        SsiBoundaryContact::Corner { reach, .. } | SsiBoundaryContact::Side { reach, .. } => reach,
    }
}

/// The one branch `out` reports, with no region, and its end-to-end span.
fn one_branch(
    what: &str,
    r: Result<geom_brep::SsiOutcome, SsiError>,
) -> (geom_brep::SsiOutcome, f64) {
    let out = r.unwrap_or_else(|e| panic!("{what}: expected a branch, got {e}"));
    assert!(
        out.boundary.is_empty(),
        "{what}: no region: {:?}",
        out.boundary
    );
    let [b] = out.branches.as_slice() else {
        panic!("{what}: expected one branch, got {}", out.branches.len());
    };
    let span = (b.carrier().eval(b.params().1) - b.carrier().eval(b.params().0)).norm();
    (out, span)
}

/// **A wall's weights move no answer.** The flat 1 m wall with uniform
/// weights ¼, 2, 4 and 8 and three mixed nets is the same square
/// reparametrised, so the truth is the unit-weight wall's, exactly: the
/// edge plane `x = d` meets it along the segment `d` from its `u = 0`
/// side, the corner clip `x + z = d` in the segment `d` from its
/// corner. Within ε of the corner or side the answer is its region,
/// with a reach that holds those crossings; past ε the clip is the
/// branch `d·√2` long, and on a uniform net the edge plane is the
/// branch a metre long; outside the wall, the region within ε and
/// nothing past it. Every ε.
///
/// A mixed net's edge plane past `0.3ε` is left out: its side's
/// certified distance reads loose with those weights, so it traces the
/// metre-long branch along the edge, which the certificate refuses as
/// it refuses the same branch mid-wall
/// (`a_rational_walls_plane_three_eps_off_its_edge_meets_the_certificate_limit`).
#[test]
fn a_walls_weights_move_no_answer() {
    let eps = band().zero();
    let k_eps = band().escalate();
    let nets: [(&str, [f64; 4]); 7] = [
        ("weights ¼", [0.25; 4]),
        ("weights 2", [2.0; 4]),
        ("weights 4", [4.0; 4]),
        ("weights 8", [8.0; 4]),
        ("weights 1, 3, ½, 2.5", [1.0, 3.0, 0.5, 2.5]),
        ("weights 2, ½, 1, 4", [2.0, 0.5, 1.0, 4.0]),
        ("weights 8, ¼, 1, 4", [8.0, 0.25, 1.0, 4.0]),
    ];
    for (net, weights) in nets {
        let wall = weighted_wall(1.0, weights);
        let mixed = weights.iter().any(|w| *w != weights[0]);
        for d in [0.3 * eps, 0.9 * eps, 3.0 * eps, 0.8 * k_eps] {
            let mut planes = vec![(
                format!("{net}: the corner clip at {d:e} m"),
                corner_clip(d),
                d * std::f64::consts::SQRT_2,
            )];
            if !mixed || d < 0.5 * eps {
                planes.push((
                    format!("{net}: the edge plane at {d:e} m"),
                    edge_plane(d),
                    1.0,
                ));
            }
            for (what, plane, span) in planes {
                let r = ssi::plane_nurbs_ssi(&plane, &wall, wall_box(1.0, 1.0), band());
                if d <= eps {
                    let reach = region_reach(one_region(&what, r));
                    assert!(
                        reach >= d && reach <= d + 2.0 * eps,
                        "{what}: reach {reach:e}"
                    );
                } else {
                    let (_, got) = one_branch(&what, r);
                    assert!((got - span).abs() <= 1.0e-2 * span, "{what}: spans {got:e}");
                }
            }
            for (what, plane) in [
                (format!("{net}: the edge plane at −{d:e} m"), edge_plane(-d)),
                (
                    format!("{net}: the corner clip at −{d:e} m"),
                    corner_clip(-d),
                ),
            ] {
                let r = ssi::plane_nurbs_ssi(&plane, &wall, wall_box(1.0, 1.0), band());
                if d <= eps {
                    one_region_off_the_wall(&what, r);
                    continue;
                }
                let out = r.unwrap_or_else(|e| panic!("{what}: {e}"));
                assert!(
                    out.branches.is_empty() && out.boundary.is_empty(),
                    "{what}: the empty answer, got {out:?}"
                );
            }
        }
        if mixed {
            continue;
        }
        for d in [3.0 * k_eps, 6.0 * k_eps] {
            let what = format!("{net}: the edge plane at {d:e} m");
            let r = ssi::plane_nurbs_ssi(&edge_plane(d), &wall, wall_box(1.0, 1.0), band());
            let (_, span) = one_branch(&what, r);
            assert!((span - 1.0).abs() < 1.0e-6, "{what}: spans {span:e}");
            let what = format!("{net}: the corner clip at {d:e} m");
            let r = ssi::plane_nurbs_ssi(&corner_clip(d), &wall, wall_box(1.0, 1.0), band());
            let (_, span) = one_branch(&what, r);
            let want = d * std::f64::consts::SQRT_2;
            assert!(
                (span - want).abs() < 1.0e-2 * want,
                "{what}: spans {span:e}"
            );
        }
    }
}

/// The plane through `at + off·n̂` normal to `n`.
fn plane_off(at: Point3<f64>, n: Vec3<f64>, off: f64) -> Surface<f64> {
    let n = n * (1.0 / n.norm());
    let seed = if n.x.abs() < 0.9 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    let u_ref = seed - n * seed.dot(n);
    Surface::Plane {
        frame: geom::Frame::new(at + n * off, n, u_ref * (1.0 / u_ref.norm())),
    }
}

/// **A corner decided Zero whose cover reads past ε answers the exact
/// branch cutting it, and one clear of the plane its region.** On the
/// flat 1 m wall in `y = 0`, the plane of normal `(1, 3, 1)` stands
/// `0.9ε` from the `(0, 0)` corner: decided Zero, its sign never read.
/// The wall's inward slopes against it are `1/√11` of its own, so the
/// corner cell's cover reaches `c = 0.9ε·√11 ≈ 3ε` along each side, past
/// ε, and no region is reported. Into the wall the answer is the one
/// branch cutting the cell, `x + z = c`: it ends on the corner's two
/// sides, one end on each, each at the cover's bound `c` from the
/// corner. Out of the wall the cell is clear and the corner is its
/// region, of reach ε. Every ε. Red under `Through` answering a branch
/// that does not cut the corner's cell, or none, and under a clear cell
/// of a corner decided Zero read empty.
#[test]
fn a_corner_within_eps_whose_cover_reads_past_eps_answers_the_branch_cutting_it() {
    let eps = band().zero();
    let wall = flat_wall(1.0, 1.0);
    let origin = Point3::new(0.0, 0.0, 0.0);
    let n = Vec3::new(1.0, 3.0, 1.0);
    let run = |off: f64| {
        ssi::plane_nurbs_ssi(
            &plane_off(origin, n, off),
            &wall,
            wall_box(1.0, 1.0),
            band(),
        )
    };
    let what = "the corner plane 0.9ε into the wall";
    let (out, _) = one_branch(what, run(0.9 * eps));
    let b = &out.branches[0];
    let cover = 0.9 * eps * n.norm();
    let ends = [
        b.carrier().eval(b.params().0),
        b.carrier().eval(b.params().1),
    ];
    for p in ends {
        let from = (p - origin).norm();
        assert!(
            (from - cover).abs() <= 1.0e-2 * cover,
            "{what}: the end {p:?} lies {from:e} from the corner, the cover {cover:e}"
        );
    }
    // On the `u = 0` side `x = 0`, on the `v = 0` side `z = 0`.
    let on = |p: Point3<f64>, x_side: bool| (if x_side { p.x } else { p.z }).abs() <= eps;
    assert!(
        (on(ends[0], true) && on(ends[1], false)) || (on(ends[0], false) && on(ends[1], true)),
        "{what}: one end on each side through the corner: {ends:?}"
    );
    let what = "the corner plane 0.9ε off the wall";
    let out = run(-0.9 * eps).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(out.branches.is_empty(), "{what}: no branch: {out:?}");
    let [SsiBoundaryContact::Corner { corner, reach }] = out.boundary.as_slice() else {
        panic!("{what}: the corner's region alone: {:?}", out.boundary);
    };
    assert_eq!(
        (corner.u, corner.v),
        (ChartEnd::Low, ChartEnd::Low),
        "{what}"
    );
    assert_eq!(*reach, eps, "{what}: a clear cell's reach is ε");
}

/// **A region is reported only where the locus is within ε of the
/// corner or side, and elsewhere the roots decide.** On the flat 1 m
/// wall in `y = 0`, each plane lies within the band of a corner or side
/// but its locus runs past ε from it, so no region is reported and the
/// branch between the roots is traced:
///
/// - `x + 100Kε·z = ½Kε` meets the `u = 0` side 5 mm up it; the
///   corner's cell is banked by the branch's tube, not as a contact.
/// - `sθ·x + y + 0.1Kε·z = 0.1Kε` for `sθ = 2Kε, 20Kε` lies within the
///   band along the whole `u = 0` side, whose slope across is `sθ`, and
///   meets it at the top corner: a branch a metre long.
/// - Planes of normal `(1, 2, 0.05)` and `(1, 0, 0.2)`, `0.3Kε` inside
///   the corner, cross the `u = 0` side `13Kε` and `1.5Kε` up it.
/// - A plane of normal `(0.02, 1, 0)` `0.3Kε` off the `u = 0` side lies
///   within the band along all of it, its locus `15Kε` in from it: the
///   metre-long branch across the wall.
///
/// Every ε.
#[test]
fn a_region_is_reported_only_where_the_locus_is_within_eps() {
    let k_eps = band().escalate();
    let wall = flat_wall(1.0, 1.0);
    let origin = Point3::new(0.0, 0.0, 0.0);
    let run = |plane: &Surface<f64>| ssi::plane_nurbs_ssi(plane, &wall, wall_box(1.0, 1.0), band());

    let what = "x + 100Kε·z = ½Kε";
    let plane = plane_off(
        Point3::new(0.5 * k_eps, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 100.0 * k_eps),
        0.0,
    );
    let (out, span) = one_branch(what, run(&plane));
    let want = (0.25 * k_eps * k_eps + 25.0e-6_f64).sqrt();
    assert!(
        (span - want).abs() < 1.0e-3 * want,
        "{what}: spans {span:e}"
    );
    assert!(
        out.exhaustiveness.contact == 0 && out.exhaustiveness.accounted > 0,
        "{what}: the corner's cell is the branch's tube's: {}",
        out.exhaustiveness
    );

    for s_theta in [2.0, 20.0] {
        let what = format!("{s_theta}Kε·x + y + 0.1Kε·z = 0.1Kε");
        let n = Vec3::new(s_theta * k_eps, 1.0, 0.1 * k_eps);
        let plane = plane_off(Point3::new(0.1 / s_theta, 0.0, 0.0), n, 0.0);
        let (_, span) = one_branch(&what, run(&plane));
        let want = (1.0 + (0.1 / s_theta) * (0.1 / s_theta)).sqrt();
        assert!((span - want).abs() < 1.0e-6, "{what}: spans {span:e}");
    }

    // On the wall: `x + a·z = 0.3Kε·|n|`, from `(c, 0)` to `(0, c/a)`.
    for (n, a) in [
        (Vec3::new(1.0, 2.0, 0.05), 0.05_f64),
        (Vec3::new(1.0, 0.0, 0.2), 0.2),
    ] {
        let what = format!("normal {n:?}, 0.3Kε inside the corner");
        let (_, span) = one_branch(&what, run(&plane_off(origin, n, 0.3 * k_eps)));
        let c = 0.3 * k_eps * n.norm();
        let want = c * (1.0 + 1.0 / (a * a)).sqrt();
        assert!(
            (span - want).abs() < 1.0e-2 * want,
            "{what}: spans {span:e}"
        );
    }

    let what = "normal (0.02, 1, 0), 0.3Kε off the u = 0 side";
    let n = Vec3::new(0.02, 1.0, 0.0);
    let (_, span) = one_branch(
        what,
        run(&plane_off(Point3::new(0.0, 0.0, 0.5), n, 0.3 * k_eps)),
    );
    assert!((span - 1.0).abs() < 1.0e-6, "{what}: spans {span:e}");
}

/// A rational biquadratic wall over the unit square in `x, z`, bulging
/// `b` along `y` at its middle, with control weights `weights`.
fn rational_biquad(b: f64, weights: [f64; 9]) -> NurbsSurface<f64> {
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let mut net = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            let y = match (i, j) {
                (1, 1) => b,
                (1, _) | (_, 1) => 0.5 * b,
                _ => 0.0,
            };
            net.push(Point3::new(0.5 * f64::from(i), y, 0.5 * f64::from(j)));
        }
    }
    NurbsSurface::new(knots(), knots(), net, weights.to_vec()).unwrap()
}

/// The twisted bilinear wall of weights `1, 3, ½, 2.5` and two rational
/// biquadratic walls, of centre weight ½ and 9, each with its `u = 0`
/// side straight in `x = 0`.
fn rational_walls() -> [(&'static str, NurbsSurface<f64>); 3] {
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let twisted = NurbsSurface::new(
        knots(),
        knots(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0e-3, 1.0),
            Point3::new(1.0, -1.0e-3, 0.0),
            Point3::new(1.0, 0.0, 1.0),
        ],
        vec![1.0, 3.0, 0.5, 2.5],
    )
    .unwrap();
    [
        ("the twisted wall", twisted),
        (
            "the biquadratic of centre weight ½",
            rational_biquad(0.01, [1.0, 0.7, 1.0, 0.7, 0.5, 0.7, 1.0, 0.7, 1.0]),
        ),
        (
            "the biquadratic of centre weight 9",
            rational_biquad(0.01, [1.0, 3.0, 1.0, 3.0, 9.0, 3.0, 1.0, 3.0, 1.0]),
        ),
    ]
}

/// **A rational wall's corner and side inside the band answer a region
/// only where coincident, and nothing outside.** On
/// [`rational_walls`], a plane of normal `(1, 0.2, 1)` through the
/// `(0, 0)` corner and the plane `x = off` along the `u = 0` side, each
/// moved `off` into the wall and out of it. Into the wall, a plane on
/// the corner or side or `0.3ε` from it is coincident, and the answer
/// is its region, whose reach holds the offset; the corner plane from
/// `0.9ε` is not, and the answer is the short branch between the
/// corner's crossings. Out of the wall, within ε the region too
/// (no answer within ε forks on its sign), and past it nothing, to `0.8Kε`.
/// Every ε. The side plane past `0.3ε` in is
/// `a_rational_walls_plane_three_eps_off_its_edge_meets_the_certificate_limit`'s.
#[test]
fn a_rational_walls_corner_and_side_in_band_answer_a_region_only_where_coincident() {
    let (eps, k_eps) = (band().zero(), band().escalate());
    let origin = Point3::new(0.0, 0.0, 0.0);
    for (name, wall) in &rational_walls() {
        for off in [0.0, 0.3 * eps, 0.9 * eps, 3.0 * eps, 0.8 * k_eps] {
            let corner = |o: f64| plane_off(origin, Vec3::new(1.0, 0.2, 1.0), o);
            let run = |plane: &Surface<f64>| {
                ssi::plane_nurbs_ssi(plane, wall, wall_box(1.0, 1.0), band())
            };
            if off > 0.0 {
                for (what, plane) in [
                    (format!("{name}, the corner plane −{off:e} m"), corner(-off)),
                    (
                        format!("{name}, the side plane −{off:e} m"),
                        edge_plane(-off),
                    ),
                ] {
                    if off <= eps {
                        one_region_off_the_wall(&what, run(&plane));
                        continue;
                    }
                    let out = run(&plane).unwrap_or_else(|e| panic!("{what}: {e}"));
                    assert!(
                        out.branches.is_empty() && out.boundary.is_empty(),
                        "{what}: the empty answer, got {out:?}"
                    );
                }
            }
            let what = format!("{name}, the corner plane +{off:e} m");
            if off <= 0.3 * eps {
                let region = one_region(&what, run(&corner(off)));
                assert!(
                    matches!(region, SsiBoundaryContact::Corner { .. }),
                    "{what}: {region:?}"
                );
                let reach = region_reach(region);
                assert!(
                    reach >= off && reach <= off + 2.0 * eps,
                    "{what}: reach {reach:e}"
                );
                let what = format!("{name}, the side plane +{off:e} m");
                let region = one_region(&what, run(&edge_plane(off)));
                assert!(
                    matches!(region, SsiBoundaryContact::Side { .. }),
                    "{what}: {region:?}"
                );
                let reach = region_reach(region);
                assert!(
                    reach >= off + eps && reach <= off + 2.0 * eps,
                    "{what}: reach {reach:e}"
                );
            } else {
                let (_, span) = one_branch(&what, run(&corner(off)));
                assert!(span < 10.0 * k_eps, "{what}: spans {span:e}");
            }
        }
    }
}

/// **A rational wall's plane three ε off its edge traces and certifies
/// the edge-long branch, as the plane a millimetre in does mid-wall.**
/// On [`rational_walls`] and the two mixed-weight squares of
/// [`weighted_wall`], the plane `x = 3ε` lies within the band along the
/// `u = 0` side, but no rung certifies its locus within ε of it, so no
/// region is reported and the metre-long branch along the edge is
/// traced. Refined where limbs 1 and 2 refuse it, every wall's carrier
/// certifies there and mid-wall at ε 1e-6, 1e-9 and 1e-12: one branch,
/// a metre long, never a boundary refusal. On the square of weights
/// `2, ½, 1, 4` the first fit's image dips about 2ε in `u` past the
/// `u = 0` side, so limb 2's hold of the image to the knot rectangle
/// refuses it first.
///
/// Red against: a refusal of that hold that does not locate the pieces
/// that escape, so refinement stops at the first fit.
#[test]
fn a_rational_walls_plane_three_eps_off_its_edge_certifies_as_mid_wall() {
    let eps = band().zero();
    let mut walls = Vec::from(rational_walls());
    walls.push((
        "weights 1, 3, ½, 2.5",
        weighted_wall(1.0, [1.0, 3.0, 0.5, 2.5]),
    ));
    walls.push((
        "weights 2, ½, 1, 4",
        weighted_wall(1.0, [2.0, 0.5, 1.0, 4.0]),
    ));
    for (name, wall) in &walls {
        let run = |x: f64| ssi::plane_nurbs_ssi(&edge_plane(x), wall, wall_box(1.0, 1.0), band());
        let at = format!("{name}, the plane 3ε off its edge at ε {eps:e}");
        let edge = run(3.0 * eps);
        let mid = run(1.0e-3);
        for (r, what) in [(edge, at.clone()), (mid, format!("{name}, mid-wall"))] {
            let (_, span) = one_branch(&what, r);
            assert!((span - 1.0).abs() < 1.0e-6, "{what}: spans {span:e}");
        }
    }
}

/// Whether `b`'s carrier is one cubic Bézier span: the Hermite
/// candidate's shape.
fn one_cubic_span(_at: &str, b: &geom_brep::SsiBranch) -> bool {
    let carrier = &*b.net();
    carrier.control().len() == 4 && carrier.knots_f64_interim().knots().len() == 8
}

/// **A straight branch is one Hermite span, at any length.** The
/// simplest candidate is tried first, and on a straight branch the
/// cubic through its two crossings and their tangents is the segment
/// itself, so the certificate takes it and nothing is marched. The
/// corner clip `x + z = d` on the 1 m wall, `|AB| = d·√2` swept from
/// `½Kε` to `6½Kε` across the length `5Kε` below which the march's step
/// of `|AB|/5` falls in the band, then a 0.42 m clip and the plane
/// `x = ½` across the wall, a metre long: every branch ends on two
/// sides, spans `|AB|`, and is one cubic Bézier span. Every ε.
#[test]
fn a_straight_branch_is_one_hermite_span_at_any_length() {
    let (eps, k_eps) = (band().zero(), band().escalate());
    let mut rows: Vec<(f64, Surface<f64>)> = (0..=24)
        .map(|i| {
            let length = (0.5 + 0.25 * f64::from(i)) * k_eps;
            (length, corner_clip(length / std::f64::consts::SQRT_2))
        })
        .collect();
    rows.push((0.3 * std::f64::consts::SQRT_2, corner_clip(0.3)));
    rows.push((1.0, edge_plane(0.5)));
    for (length, plane) in rows {
        let at = format!("|AB| = {length:e} m at ε {eps:e}");
        let r = ssi::plane_nurbs_ssi(&plane, &flat_wall(1.0, 1.0), wall_box(1.0, 1.0), band());
        let (out, span) = one_branch(&at, r);
        assert!(
            (span - length).abs() <= 1.0e-2 * length,
            "{at}: spans {span:e}"
        );
        let b = &out.branches[0];
        let BranchEnd::Rim { from, to } = b.end else {
            panic!("{at}: the branch ends at its crossings, got {:?}", b.end);
        };
        assert_ne!(from.side, to.side, "{at}: one end on each of two sides");
        assert!(one_cubic_span(&at, b), "{at}: the Hermite cubic");
    }
}

/// An eighth of the cylinder of radius ½ about `z`, from `(½, 0)` to
/// `½·(cos 45°, sin 45°)`, exact (rational quadratic in `u`), a metre
/// tall.
fn arc_wall() -> NurbsSurface<f64> {
    let (r, half) = (0.5, std::f64::consts::FRAC_PI_8);
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for (x, y, w) in [
        (r, 0.0, 1.0),
        (r, r * half.tan(), half.cos()),
        (r * (2.0 * half).cos(), r * (2.0 * half).sin(), 1.0),
    ] {
        for z in [0.0, 1.0] {
            control.push(Point3::new(x, y, z));
            weights.push(w);
        }
    }
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

/// **A curved branch the Hermite cannot certify is marched.** The plane
/// `z = ½` across the arc wall meets it in an eighth of the circle of
/// radius ½, which the cubic through its ends and their tangents misses
/// by far more than ε: the certificate refuses that candidate, and the
/// branch is marched, fitted and certified, more than one span, from
/// the `u = 0` side's crossing to the `u = 1` side's, on the circle.
/// Every ε.
#[test]
fn a_curved_branch_the_hermite_cannot_certify_is_marched() {
    let at = format!("the eighth circle at ε {:e}", band().zero());
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let dom = SsiDomain {
        center: Point3::new(0.25, 0.25, 0.5),
        half_extent: 2.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    let r = ssi::plane_nurbs_ssi(&plane, &arc_wall(), dom, band());
    let (out, span) = one_branch(&at, r);
    assert!(
        (span - std::f64::consts::FRAC_PI_8.sin()).abs() < 1.0e-6,
        "{at}: spans {span:e}"
    );
    let b = &out.branches[0];
    let BranchEnd::Rim { from, to } = b.end else {
        panic!("{at}: the branch ends at its crossings, got {:?}", b.end);
    };
    assert!(
        from.side.fixed == ChartAxis::U && to.side.fixed == ChartAxis::U && from.side != to.side,
        "{at}: from one end of the arc to the other: {from:?} → {to:?}"
    );
    assert!(!one_cubic_span(&at, b), "{at}: marched, not the Hermite");
    for i in 0..=16 {
        let t = b.params().0 + (b.params().1 - b.params().0) * f64::from(i) / 16.0;
        let p = b.carrier().eval(t);
        let off = (p.x.hypot(p.y) - 0.5).abs().max((p.z - 0.5).abs());
        assert!(
            off <= 1.0e-6,
            "{at}: the carrier at {t} is {off:e} off the circle"
        );
    }
}

/// The graph `z = (x − ½)² − (k·y + δ)²` over the unit square, `k = 0.2`
/// and `δ = 0.05`, exactly (a biquadratic Bézier patch, `x = u`,
/// `y = v`). The plane `z = 0` meets it in the two segments
/// `x = ½ ± (k·y + δ)`, converging on the `v = 0` side, a tenth apart
/// there and half a metre apart on the `v = 1` side.
fn converging_wall() -> NurbsSurface<f64> {
    let (k, d) = (0.2, 0.05);
    let g = [0.25, -0.25, 0.25];
    let h = [d * d, d * d + k * d, (k + d) * (k + d)];
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let mut control = Vec::new();
    for (x, gi) in [0.0, 0.5, 1.0].into_iter().zip(g) {
        for (y, hj) in [0.0, 0.5, 1.0].into_iter().zip(h) {
            control.push(Point3::new(x, y, gi - hj));
        }
    }
    NurbsSurface::new(knots(), knots(), control, vec![1.0; 9]).unwrap()
}

/// **No wrong pairing is certified where crossings converge.** The
/// Hermite candidate is the cubic from a crossing to the nearest one
/// not yet used, which where branches converge on a side is another
/// branch's crossing: the certificate must refuse it, and the march
/// carry the branch to its own far end. Two walls, each with every
/// branch's ends nearer another branch's crossing than its own far end:
///
/// - the graph whose two segments converge on its `v = 0` side, a tenth
///   apart there and half a metre on the `v = 1` side, branches a metre
///   long (`converging_wall`);
/// - the zigzag wall's construction over nine columns, cut by the plane
///   `y = 0.045` just inside the swing of its section's turns, so its
///   crossings come in pairs about a turn, under 2 cm apart on each of
///   the bottom and top sides, and every branch is a vertical segment
///   0.8 m long. The 41-column wall spends the cell budget at this cut.
///
/// Every branch runs from the `v = 0` side to the `v = 1` side, and at
/// 200 samples its carrier lies on the true segment its first end is on,
/// within the certificate's sup distance to the two surfaces over the
/// sine of their angle there, twice: a carrier to another branch's
/// crossing leaves that segment. Every ε.
#[test]
fn converging_crossings_certify_no_wrong_pairing() {
    let eps = band().zero();
    // The true segment through a branch's first end: the graph's
    // `x = ½ ± (k·y + δ)` on the side the end is on, the zigzag's
    // vertical through the section's root `y(u) = 0.045` nearest it.
    let graph_segment = |p: Point3<f64>, _: f64, _: &NurbsSurface<f64>| {
        let s = (p.x - 0.5).signum();
        (
            Point3::new(0.5 + s * 0.05, 0.0, 0.0),
            Point3::new(0.5 + s * 0.25, 1.0, 0.0),
        )
    };
    let zigzag_segment = |_: Point3<f64>, u: f64, wall: &NurbsSurface<f64>| {
        let f = |u: f64| wall.eval(u, 0.0).y - 0.045;
        let (mut lo, mut hi) = (u - 1.0e-3, u + 1.0e-3);
        assert!(
            f(lo) * f(hi) < 0.0,
            "FIXTURE: a root of the section within 1e-3 of {u}"
        );
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if f(mid) * f(lo) > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let x = wall.eval(0.5 * (lo + hi), 0.0).x;
        (Point3::new(x, 0.045, 0.0), Point3::new(x, 0.045, 0.8))
    };
    type Segment = fn(Point3<f64>, f64, &NurbsSurface<f64>) -> (Point3<f64>, Point3<f64>);
    let graph = (
        "the converging graph",
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        },
        converging_wall(),
        SsiDomain {
            center: Point3::new(0.5, 0.5, 0.0),
            half_extent: 2.0,
            extent: 1.0,
            floor_scale: 1.0,
        },
        graph_segment as Segment,
    );
    let zigzag = (
        "the zigzag wall at y = 0.045",
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.045, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        },
        zigzag_wall_of(9),
        SsiDomain {
            center: Point3::new(0.2, 0.0, 0.4),
            half_extent: 1.0,
            extent: 1.0,
            floor_scale: 1.0,
        },
        zigzag_segment as Segment,
    );
    for (what, plane, wall, dom, segment) in [graph, zigzag] {
        let Surface::Plane { frame, .. } = plane else {
            unreachable!("both cuts are planes")
        };
        let normal = frame.axis();
        let at = format!("{what} at ε {eps:e}");
        let out = ssi::plane_nurbs_ssi(&plane, &wall, dom, band())
            .unwrap_or_else(|e| panic!("{at}: expected its branches, got {e}"));
        assert!(
            out.branches.len() >= 2,
            "{at}: {} branches",
            out.branches.len()
        );
        let ends: Vec<(Point3<f64>, Point3<f64>)> = out
            .branches
            .iter()
            .map(|b| {
                (
                    b.carrier().eval(b.params().0),
                    b.carrier().eval(b.params().1),
                )
            })
            .collect();
        for (n, b) in out.branches.iter().enumerate() {
            let BranchEnd::Rim { from, to } = b.end else {
                panic!("{at}: branch {n} ends at its crossings, got {:?}", b.end);
            };
            assert!(
                from.side.fixed == ChartAxis::V
                    && to.side.fixed == ChartAxis::V
                    && from.side != to.side,
                "{at}: branch {n} from the v = 0 side to the v = 1: {from:?} → {to:?}"
            );
            // The premise: the nearest crossing to each of its ends is
            // another branch's, so the nearest-crossing pairing is wrong.
            let (p, q) = ends[n];
            let own = (q - p).norm();
            for (end, here) in [("first", p), ("last", q)] {
                let other = ends
                    .iter()
                    .enumerate()
                    .filter(|&(m, _)| m != n)
                    .flat_map(|(_, &(a, z))| [a, z])
                    .map(|e| (e - here).norm())
                    .fold(f64::INFINITY, f64::min);
                assert!(
                    other < own,
                    "{at}: branch {n}'s {end} end is {other:e} from another branch's, \
                     its own far end {own:e}"
                );
            }
            let pcurve = b.pcurve_b.as_ref().expect("a wall pcurve");
            let (a, z) = segment(p, pcurve.eval(b.params().0).x, &wall);
            let sup = b.certificate().hull_sup;
            for i in 0..=200 {
                let t = b.params().0 + (b.params().1 - b.params().0) * f64::from(i) / 200.0;
                let x = b.carrier().eval(t);
                let s = ((x - a).dot(z - a) / (z - a).norm_squared()).clamp(0.0, 1.0);
                let off = (x - (a + (z - a) * s)).norm();
                let uv = pcurve.eval(t);
                let jet = wall.ders(uv.x, uv.y);
                let n_wall = jet.du.cross(jet.dv);
                let sin = n_wall.cross(normal).norm() / (n_wall.norm() * normal.norm());
                let bound = 2.0 * sup / sin;
                assert!(
                    off <= bound,
                    "{at}: branch {n} at {t} is {off:e} off its true segment, the \
                     certificate's bound {bound:e}"
                );
            }
        }
    }
}

/// **A plane three ε off a flat wall's edge traces the edge-long
/// branch.** The plane `x = 3ε` lies within the band along the 1 m
/// wall's `u = 0` side, and the boundary pass certifies its locus inside
/// a strip beside the side but not within ε of it, so no region is
/// reported: the branch from the bottom side's crossing to the top
/// side's is traced, a metre long, and stays on `x = 3ε` to within ε
/// along its length. Every ε.
#[test]
fn a_plane_three_eps_off_a_flat_walls_edge_traces_the_edge_long_branch() {
    let eps = band().zero();
    let what = format!("x = 3ε at ε {eps:e}");
    let r = ssi::plane_nurbs_ssi(
        &edge_plane(3.0 * eps),
        &flat_wall(1.0, 1.0),
        wall_box(1.0, 1.0),
        band(),
    );
    let (out, span) = one_branch(&what, r);
    assert!((span - 1.0).abs() < 1.0e-6, "{what}: spans {span:e}");
    assert_eq!(out.exhaustiveness.contact, 0, "{what}: no region banked");
    let b = &out.branches[0];
    let BranchEnd::Rim { from, to } = b.end else {
        panic!("{what}: the branch ends at its crossings, got {:?}", b.end);
    };
    assert!(
        from.side.fixed == ChartAxis::V && to.side.fixed == ChartAxis::V && from.side != to.side,
        "{what}: from the bottom side to the top: {from:?} → {to:?}"
    );
    for i in 0..=16 {
        let t = b.params().0 + (b.params().1 - b.params().0) * f64::from(i) / 16.0;
        let p = b.carrier().eval(t);
        assert!(
            (p.x - 3.0 * eps).abs() <= eps && p.y.abs() <= eps,
            "{what}: the carrier at {t} is {p:?}"
        );
    }
}

/// **A line a tenth off a side's direction traces, however near the
/// band its side lies.** The plane of normal `(0.1, 1, 0)` through
/// `(r·Kε, 0, ½)`, `r` = 5 and 8, meets the flat 1 m wall in the line
/// `x = r·Kε`, while the wall's `u = 0` side lies `r·Kε/10` from it,
/// within the band along all of it. The side's strip certifies the
/// locus inside it but not within ε of the side, so no region is
/// reported, and the metre-long branch between the bottom and top
/// sides' crossings is traced. Every ε.
#[test]
fn a_line_a_tenth_off_a_sides_direction_traces_however_near_the_band() {
    let k_eps = band().escalate();
    for r in [5.0, 8.0] {
        let what = format!("the line x = {r}Kε");
        let plane = plane_off(
            Point3::new(r * k_eps, 0.0, 0.5),
            Vec3::new(0.1, 1.0, 0.0),
            0.0,
        );
        let out = ssi::plane_nurbs_ssi(&plane, &flat_wall(1.0, 1.0), wall_box(1.0, 1.0), band());
        let (out, span) = one_branch(&what, out);
        assert!((span - 1.0).abs() < 1.0e-6, "{what}: spans {span:e}");
        let mid = out.branches[0].witness;
        assert!(
            (mid.x - r * k_eps).abs() <= band().zero(),
            "{what}: the branch lies on the line: {mid:?}"
        );
    }
}

/// **A side the plane crosses inside the band ends its arc at its own
/// root.** The plane `x = c·(1 − 2z)` crosses the flat 1 m wall's
/// `u = 0` side at its middle, while the side lies within the band of
/// it along all its length and its locus within a strip beside it, not
/// within ε of it. The side's own root ends the arc: at `c = 3ε` the
/// locus meets the side at a sine of `6ε`, inside the band, and the
/// crossing refuses as a graze naming the side; at `c = 8ε` it clears
/// the band, and the branch from the bottom side to the `u = 0` side
/// is traced, half a metre long. Every ε.
#[test]
fn a_side_the_plane_crosses_inside_the_band_ends_its_arc_at_its_own_root() {
    let eps = band().zero();
    let u_low = ChartSide {
        fixed: ChartAxis::U,
        end: ChartEnd::Low,
    };
    let run = |c: f64| {
        let plane = plane_off(Point3::new(c, 0.0, 0.0), Vec3::new(1.0, 0.0, 2.0 * c), 0.0);
        ssi::plane_nurbs_ssi(&plane, &flat_wall(1.0, 1.0), wall_box(1.0, 1.0), band())
    };
    let r = run(3.0 * eps);
    let Err(SsiError::BoundaryGraze { side, bracket, .. }) = r else {
        panic!("c = 3ε: expected the graze, got {r:?}");
    };
    assert_eq!(side, Some(u_low), "c = 3ε");
    assert!(bracket.0 <= 0.5 && 0.5 <= bracket.1, "c = 3ε: {bracket:?}");
    let (out, span) = one_branch("c = 8ε", run(8.0 * eps));
    assert!((span - 0.5).abs() < 1.0e-6, "c = 8ε: spans {span:e}");
    let BranchEnd::Rim { from, to } = out.branches[0].end else {
        panic!("c = 8ε: the branch ends at its crossings");
    };
    assert!(
        from.side == u_low || to.side == u_low,
        "c = 8ε: one end on the u = 0 side: {from:?} → {to:?}"
    );
}

/// **A corner both of whose sides lie apart from the locus ends its
/// arc.** On a flat wall 5 cm square, at extent 1 m, the widest strip
/// spans the whole domain, so a nearly coplanar plane leaves every side
/// within the band and its locus inside each side's strip, not within
/// ε of it: every side is apart. The plane `y = a·(x − k·z)`, the
/// wall's least slope across a side `a·min(1, k)` from `2Kε` to `5Kε`
/// (so it clears the band) and its distance at most `Kε/2` over the
/// wall, meets the wall in the line `x = k·z` from the
/// `(0, 0)` corner, whose two sides are both apart; that corner is
/// classified as a corner on no decided side, a branch starts there,
/// and the branch to the far side's crossing is traced: for `k = ½` to
/// the top side, for `k = 2` to the `u = high` side, for `k = 1` along
/// the diagonal to the opposite corner. Every ε.
#[test]
fn a_corner_both_of_whose_sides_lie_apart_from_the_locus_ends_its_arc() {
    let k_eps = band().escalate();
    let w = 0.05;
    for slope in [2.0 * k_eps, 3.5 * k_eps, 5.0 * k_eps] {
        for k in [0.5_f64, 2.0, 1.0] {
            // The wall's least slope across a side, `a·min(1, k)`.
            let a = slope / k.min(1.0);
            let what = format!("least slope {:.1}Kε, k = {k}", slope / k_eps);
            let plane = plane_off(Point3::new(0.0, 0.0, 0.0), Vec3::new(-a, 1.0, a * k), 0.0);
            let r = ssi::plane_nurbs_ssi(&plane, &flat_wall(w, w), wall_box(w, 1.0), band());
            let (_, span) = one_branch(&what, r);
            let want = if k <= 1.0 {
                w * (1.0 + k * k).sqrt()
            } else {
                w * (1.0 + 1.0 / (k * k)).sqrt()
            };
            // Its ends are settled to within the band's zero.
            assert!(
                (span - want).abs() <= 2.0 * band().zero(),
                "{what}: spans {span:e}, want {want:e}"
            );
        }
    }
}

/// The half cylinder of radius `r` about the `z` axis, `x ≥ 0`, a
/// metre tall: two rational quadratic quarter arcs in `u`, its `u`
/// sides the lines `(0, ∓r, z)`.
fn half_cylinder(r: f64) -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (x, y, w) in [
        (0.0, -r, 1.0),
        (r, -r, s),
        (r, 0.0, 1.0),
        (r, r, s),
        (0.0, r, 1.0),
    ] {
        for z in [0.0, 1.0] {
            control.push(Point3::new(x, y, z));
            weights.push(w);
        }
    }
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

/// **A semicircle too short to march whose cubic misses it refuses by
/// its length.** The plane `z = ½` cuts the half cylinder of radius `r`
/// in a semicircle whose ends, on its two `u` sides, are `2r` apart. The
/// Hermite cubic through the ends and their antiparallel tangents runs
/// half a radius inside the arc at its middle, and limb 1 refuses it or
/// cannot call it. The march's step is `r/5`, the relative rung
/// `2·SSI_STEP_RELATIVE/κ` on the carrier. At `r = 1.25Kε` and `r = 2Kε`
/// it falls in the band, so the march cannot progress either, and the
/// ends' distance over five, `2r/5`, falls in the band too: the answer is
/// the sized refusal in the ends' distance `2r`, the Hermite's refusal in
/// it, whose ending names the wall's lever and the tolerance below which
/// that fifth clears the band. (A long branch whose march cannot step is
/// the step's own refusal:
/// `a_hyperbola_along_its_asymptote_pairs_its_branches_right`.) At
/// `r = 10Kε` the step clears the band, and the march traces the
/// semicircle in sixteen steps or more. Every ε.
#[test]
fn a_semicircle_too_short_to_march_whose_cubic_misses_refuses_by_its_length() {
    use geom_brep::recourse::Reading;
    use geom_brep::ssi::BranchBound;
    let k_eps = band().escalate();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let dom = SsiDomain {
        center: Point3::new(0.0, 0.0, 0.5),
        half_extent: 1.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    for k in [1.25, 2.0] {
        let at = format!("r = {k}Kε");
        let r = ssi::plane_nurbs_ssi(&plane, &half_cylinder(k * k_eps), dom, band());
        let Err(
            ref err @ SsiError::ShortBranchUncertified {
                length,
                limb: Some(ref limb),
                bounded_by: BranchBound::Wall,
                ..
            },
        ) = r
        else {
            panic!("{at}: expected the short branch's refusal, got {r:?}");
        };
        assert!(
            (length - 2.0 * k * k_eps).abs() <= 1.0e-6 * k_eps,
            "{at}: the ends' distance {length:e}"
        );
        assert!(
            matches!(
                **limb,
                SsiError::CertificateLimb {
                    limb: SsiLimb::OnLocus,
                    ..
                } | SsiError::CertificateEscalated {
                    limb: SsiLimb::OnLocus,
                    ..
                }
            ),
            "{at}: limb 1 refuses the cubic: {limb:?}"
        );
        let shown = err.render(Reading::Build);
        assert!(
            shown.contains(
                "Recourse: move the plane or the wall so the branch it clips is longer, or clear \
                 of the wall"
            ) && shown.contains("tolerance")
                && !shown.contains("bends less sharply"),
            "{at}: the length's lever: {shown}"
        );
    }
    let r = ssi::plane_nurbs_ssi(&plane, &half_cylinder(10.0 * k_eps), dom, band());
    let (out, span) = one_branch("r = 10Kε", r);
    assert!(
        (span - 20.0 * k_eps).abs() <= 1.0e-3 * k_eps,
        "r = 10Kε: spans {span:e}"
    );
    let mid = out.branches[0].witness;
    assert!(
        (mid.x - 10.0 * k_eps).abs() <= band().zero(),
        "r = 10Kε: the branch runs round the arc: {mid:?}"
    );
    let points = out.branches[0]
        .pcurve_b
        .as_ref()
        .map_or(0, |c| c.control().len());
    assert!(
        points > 6,
        "r = 10Kε: marched, and not the short branch's one span: {points} control points"
    );
}

/// **A wall turning back short of a plane within the band of its side
/// answers the certified empty.** The wall `y = s·u − c·u²` over the
/// unit square, `s = 6Kε`, `c = 16Kε`, rises off its `u = 0` side
/// toward the plane `y = 0.9Kε + 0.05Kε·z` and turns back at most
/// `0.5625Kε` from it. The side lies within the band of the plane, and
/// its strip's cover reaches past the widest rung, so the side is no
/// region and decides by its own roots, of which it has none; no side
/// is crossed. Nothing is traced, and the exhaustiveness sweep excludes
/// every cell: the exact empty answer. Every ε.
#[test]
fn a_wall_turning_back_short_of_a_plane_in_band_answers_empty() {
    let k_eps = band().escalate();
    let (slope, c) = (6.0 * k_eps, 16.0 * k_eps);
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut control = Vec::new();
    for (x, y) in [(0.0, 0.0), (0.5, 0.5 * slope), (1.0, slope - c)] {
        control.push(Point3::new(x, y, 0.0));
        control.push(Point3::new(x, y, 1.0));
    }
    let wall = NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap();
    let plane = plane_off(
        Point3::new(0.0, 0.9 * k_eps, 0.0),
        Vec3::new(0.0, 1.0, -0.05 * k_eps),
        0.0,
    );
    let out = ssi::plane_nurbs_ssi(&plane, &wall, wall_box(1.0, 1.0), band())
        .unwrap_or_else(|e| panic!("the turning wall: {e}"));
    assert!(
        out.branches.is_empty() && out.boundary.is_empty(),
        "the turning wall: the empty answer, got {out:?}"
    );
    assert!(
        out.exhaustiveness.excluded > 0 && out.exhaustiveness.contact == 0,
        "the turning wall: {}",
        out.exhaustiveness
    );
}

/// **A plane tangent to a wall's edge refuses as a graze naming the
/// side.** A planar wall in `y = 0` whose bottom edge is the parabola
/// `z = 0.4·(u − ½)²` touches the plane `z = 0` at `u = ½`: the plane
/// distance has a double root along the side while the surfaces cross
/// at right angles. The boundary pass refuses it, and its ending names
/// that side and the geometry, not the tangency regime.
#[test]
fn a_plane_tangent_to_a_walls_edge_refuses_as_a_graze_naming_the_side() {
    use geom_brep::recourse::Reading;
    let knots_u = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let knots_v = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.1),
        Point3::new(0.0, 0.0, 1.0),
        Point3::new(0.5, 0.0, -0.1),
        Point3::new(0.5, 0.0, 1.0),
        Point3::new(1.0, 0.0, 0.1),
        Point3::new(1.0, 0.0, 1.0),
    ];
    let wall = NurbsSurface::new(knots_u, knots_v, control, vec![1.0; 6]).unwrap();
    let floor = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.5, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let r = ssi::plane_nurbs_ssi(&floor, &wall, wall_box(1.0, 1.0), band());
    let Err(ref err @ SsiError::BoundaryGraze { side, bracket, .. }) = r else {
        panic!("expected the graze, got {r:?}");
    };
    assert_eq!(
        side,
        Some(ChartSide {
            fixed: ChartAxis::V,
            end: ChartEnd::Low
        })
    );
    assert!(bracket.0 <= 0.5 && 0.5 <= bracket.1, "{bracket:?}");
    let shown = err.render(Reading::Build);
    assert!(
        shown.contains("grazes the wall's v = low side")
            && shown.contains("crosses the wall's v = low side at a clear angle")
            && !shown.contains("TangentIntersection"),
        "{shown}"
    );
}

/// **A wall reaching past the domain's half-extent is read whole.** The
/// plane × NURBS march runs on the wall's chart alone (C3's 1×2 trace),
/// bounded by the wall's knot rectangle, so no plane window bounds it:
/// a corner of the 1 m wall a metre outside a 0.25 m half-extent is
/// traced to the wall's sides, where the plane lane's ℝ⁴ trace refused
/// it (`WindowShortOfWall`) rather than let its window clip a branch.
#[test]
fn a_wall_corner_outside_the_planes_window_is_read_whole() {
    let mut dom = wall_box(1.0, 1.0);
    dom.half_extent = 0.25;
    let r = ssi::plane_nurbs_ssi(&corner_clip(0.3), &flat_wall(1.0, 1.0), dom, band());
    let out = r.unwrap_or_else(|e| panic!("the corner's section: {e:?}"));
    assert_eq!(out.branches.len(), 1, "one branch across the corner");
}

/// **The ℝ³ lane drops a seed Newton settles outside the slab, and
/// still finds the branch.** The slab's top face `z = 0.996` cuts the
/// planted north loop, whose height runs from 0.9939 to 0.9988, at a
/// shallow angle. Near the crossing the curve runs almost along the
/// face, so min-norm Newton settles the subdivision's cell centre
/// `(0.0378125, −0.08046875, 0.9944375)` on the loop about 0.1 mm above
/// the face. That seed is no branch. A seed further in marches the arc
/// below the face, which certifies as the one branch, ending on the
/// boundary, but at ε 1e-6, where a march state lands in the band of
/// the face and the open end escalates.
#[test]
fn a_seed_settled_outside_the_slab_is_no_branch_and_the_arc_is_still_found() {
    let d = SsiDomain {
        center: Point3::new(0.03, 0.0, 0.896),
        half_extent: 0.1,
        extent: 0.2,
        floor_scale: 1.0,
    };
    let seed = Point3::new(0.0378125, -0.08046875, 0.9944375);
    match ssi::idealized_trace_r3(&threaded_cylinder(), &sphere(), seed, d, band()) {
        Err(SsiError::SeedOffDomain { margin, .. }) => assert!(
            margin < -1.0e-5,
            "the seed settles outside the slab: {margin:e} m"
        ),
        other => panic!("the seed at {seed:?} is no branch, got {other:?}"),
    }
    let out = match ssi::cylinder_sphere_ssi(&threaded_cylinder(), &sphere(), d, band()) {
        Ok(out) => out,
        Err(SsiError::Escalated {
            decision: geom_brep::ssi::TraceDecision::BranchOpenEnd,
            cause,
        }) if eps() == 1e-6 => {
            vacuity::stood_down(
                "ε 1e-6",
                "a march state lands within the band of the face, and the open end escalates \
                 (work/ssi/ssi-r3-a-state-landing-in-band-outside-the-slab-escalates-the-open-end.md)",
            );
            assert!(
                !cause.margin.is_invalid(),
                "a valid margin in the band: {cause:?}"
            );
            return;
        }
        Err(e) => panic!("the clipped north loop does not certify: {e:?}"),
    };
    assert_eq!(out.branches.len(), 1, "the arc below the face");
    assert_ne!(
        out.branches[0].end,
        BranchEnd::Closed,
        "the arc ends on the face"
    );
}

/// The dome `W(d)`: a clamped quadratic 3×3 net, weights 1, control
/// points `(i/2, 0, j/2)` with the centre one moved to `y = −d`. Its
/// surface is `x = s, z = t, y = −4d·s(1−s)·t(1−t)`, with section
/// curvature `2d` per metre at the centre.
fn dome_wall(d: f64) -> NurbsSurface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let mut control = Vec::with_capacity(9);
    for i in 0..3u8 {
        for j in 0..3u8 {
            let y = if i == 1 && j == 1 { -d } else { 0.0 };
            control.push(Point3::new(f64::from(i) / 2.0, y, f64::from(j) / 2.0));
        }
    }
    NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap()
}

/// The plane `x + y = 0.5 − d/8` across the dome's dip, and the domain
/// centred on it.
fn dome_tilt(d: f64) -> (Surface<f64>, SsiDomain) {
    let s2 = std::f64::consts::FRAC_1_SQRT_2;
    let at = Point3::new(0.5, -d / 8.0, 0.5);
    let plane = Surface::Plane {
        frame: geom::Frame::new(at, Vec3::new(s2, s2, 0.0), Vec3::new(0.0, 0.0, 1.0)),
    };
    let dom = SsiDomain {
        center: at,
        half_extent: 2.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    (plane, dom)
}

/// **A seed Newton settles off the wall's chart is no branch.** The
/// subdivision hands the tilt cut of the dome `W(d)` a seed one cell
/// from the wall's `t = 0` edge, at `(0.369, 0.00195)` for `d = 1` and
/// `(0.243, 0.00098)` for `d = 2`, and min-norm Newton settles it at
/// `t ≈ −1e-3`. Marched from there, the out-of-chart seed reached the
/// fit, and the cut refused limb 1 by millimetres (1.6 mm and 3.4 mm)
/// or as a trace of one sample. Settled outside, the seed is no
/// branch, and a seed further in marches the branch to the edge.
///
/// At 1e-6, 1e-9 and 1e-12 the cut certifies, one branch, refined where
/// limb 2 refused it, and none of them is a carrier off the wall.
#[test]
fn a_seed_settled_off_the_walls_chart_is_no_branch() {
    let b = band();
    for (d, seed) in [(1.0, (0.369, 0.00195)), (2.0, (0.243, 0.00098))] {
        let (plane, dom) = dome_tilt(d);
        let wall = dome_wall(d);
        match ssi::trace_plane_nurbs_uncertified(&plane, &wall, seed, dom, b.zero(), b) {
            Err(SsiError::SeedOffDomain { margin, .. }) => assert!(
                margin < -1.0e-4,
                "d = {d}: the seed settles a millimetre off the chart: {margin:e} m"
            ),
            other => panic!("d = {d}: the seed {seed:?} is no branch, got {other:?}"),
        }
        let r = ssi::plane_nurbs_ssi(&plane, &wall, dom, b);
        let at = format!("d = {d}, ε {:e}", eps());
        if let Err(
            SsiError::CertificateLimb {
                limb: SsiLimb::OnLocus,
                ..
            }
            | SsiError::TraceUnresolved { .. },
        ) = r
        {
            panic!("{at}: a carrier off the wall's chart: {r:?}");
        }
        let pinned = match test_utils::eps_row(eps()).as_str() {
            "1e-6" | "1e-9" | "least" => matches!(r, Ok(ref o) if o.branches.len() == 1),
            _ => {
                vacuity::stood_down(
                    &at,
                    "the cut's remaining refusal is measured at ε 1e-6, 1e-9 and the least only, \
                     so which cause refuses it here is not pinned",
                );
                true
            }
        };
        assert!(pinned, "{at}: the cut's outcome moved: {r:?}");
    }
}

/// **A curved dome's cuts prove their tube at the widest rung.** The
/// dome `W(d)` is one quadratic Bézier patch, so every tube window lies
/// in its one span cell. Limb 3 reads the wall's derivative over each
/// window cut to that window, and the plane's gradient along the chart
/// stays zero-free there: the tilt cut (an open arc) and the level cut
/// (an interior loop) certify at d = 1 and d = 3, each at the widest
/// rung, `SSI_TUBE_RADIUS_MAX` of the extent. Read off the whole cell
/// instead, `S_u.y` and `S_v.y` span `[−2d, 2d]`, and every rung down to
/// the floor straddles.
///
/// The band is the row's own 1e-6: the row is about limb 3, which reads
/// no ε of the run's.
#[test]
fn a_curved_domes_cuts_prove_their_tube_at_the_widest_rung() {
    let b = band_at(1e-6);
    for d in [1.0, 3.0] {
        let (tilt, dom) = dome_tilt(d);
        let level = Surface::Plane {
            frame: geom::Frame::new(
                dom.center,
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let wall = dome_wall(d);
        for (cut, plane) in [("tilt", tilt), ("level", level)] {
            let at = format!("{cut} cut, d = {d}");
            let out = match ssi::plane_nurbs_ssi(&plane, &wall, dom, b) {
                Ok(out) => out,
                Err(e) => panic!("{at}: expected one certified branch, got {e:?}"),
            };
            assert_eq!(out.branches.len(), 1, "{at}: {out:?}");
            let cert = &out.branches[0].certificate();
            match cert.tube {
                SsiTube::Chart { rung, .. } => assert_eq!(
                    rung,
                    geom_brep::ssi::certify::SSI_TUBE_RADIUS_MAX * dom.extent,
                    "{at}: the tube certified below the widest rung"
                ),
                SsiTube::Spatial { .. } | SsiTube::TwoChart { .. } | SsiTube::WholeChart => {
                    panic!("{at}: the chart arm proved another arm's tube")
                }
            }
        }
    }
}

/// **A curved dome's level loop certifies at ε 1e-6, 1e-9 and the
/// least.** The level cut of `W(d)` is the same loop at every `d`, of 3-D
/// curvature 1.4–4.7/m, and the wall's pcurve bends in its chart as much
/// as the plane's. The loop is stored on the knots its shape asks for,
/// and not on the march's samples (a thousand at 1e-9): 117, 280 and 992
/// at `d = 1`, by the fit's miss, `ε^{-1/6}` for a quintic. It certifies
/// as one closed branch.
/// Pinned red since SECT's PR 11224 at its own merge, the fit's count other than the row's: `work/sect/five-ssi-fit-rows-read-other-counts-at-their-own-merge-pr-11224.md`.
#[test]
fn a_curved_domes_level_loop_certifies_at_every_eps() {
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "a_curved_domes_level_loop_certifies_at_every_eps",
        &["d = 1, ε", "control points, against"],
        a_curved_domes_level_loop_certifies_at_every_eps_row,
    );
}

fn a_curved_domes_level_loop_certifies_at_every_eps_row() {
    let b = band();
    for d in [1.0, 3.0] {
        let (_, dom) = dome_tilt(d);
        let level = Surface::Plane {
            frame: geom::Frame::new(
                dom.center,
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let at = format!("d = {d}, ε {:e}", eps());
        let r = ssi::plane_nurbs_ssi(&level, &dome_wall(d), dom, b);
        let knots = match (d == 1.0, test_utils::eps_row(eps()).as_str()) {
            (true, "1e-6") => 111..123,
            (true, "1e-9") => 266..294,
            (true, "least") => 942..1042,
            (false, "1e-6") => 103..115,
            (false, "1e-9") => 262..290,
            (false, "least") => 866..958,
            _ => {
                vacuity::stood_down(
                    &at,
                    "the loop's knot count is measured at ε 1e-6, 1e-9 and the least only",
                );
                return;
            }
        };
        let out = r.unwrap_or_else(|e| panic!("{at}: expected the loop certified, got {e:?}"));
        let [branch] = out.branches.as_slice() else {
            panic!("{at}: expected one branch, got {}", out.branches.len());
        };
        assert_eq!(branch.end, BranchEnd::Closed, "{at}: a loop");
        let n = stored_points(branch.carrier());
        assert!(
            knots.contains(&n),
            "{at}: {n} control points, against {knots:?}"
        );
    }
}

/// **A curved dome's oblique arc certifies across its inflections, at ε
/// 1e-6, 1e-9 and the least.** The plane `x + z = 1` cuts the dome `W(½)`
/// (centre curvature 1/m) in the open arc `y = −2·(s(1−s))²` along the
/// diagonal, whose curvature is zero at `s = (3 ∓ √3)/6 ≈ 0.211, 0.789`.
/// The march's step rung prices the gap between samples by
/// `‖C⁗‖ ≈ κ³`, which vanishes there while `‖C⁗‖` does not, so the
/// curvature rungs would step across each inflection at the domain's
/// diagonal. The residual test keeps a step only where its predicted
/// state lies on the locus, so the march halves there, and the fit reads
/// the arc between the samples and stores it on 45, 194 and 899 control
/// points.
/// Pinned red since SECT's PR 11224 at its own merge, the fit's count other than the row's: `work/sect/five-ssi-fit-rows-read-other-counts-at-their-own-merge-pr-11224.md`.
#[test]
fn a_curved_domes_oblique_arc_certifies_across_its_inflections() {
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "a_curved_domes_oblique_arc_certifies_across_its_inflections",
        &["control points"],
        a_curved_domes_oblique_arc_certifies_across_its_inflections_row,
    );
}

fn a_curved_domes_oblique_arc_certifies_across_its_inflections_row() {
    let d = 0.5;
    let (_, dom) = dome_tilt(d);
    let s2 = std::f64::consts::FRAC_1_SQRT_2;
    let oblique = Surface::Plane {
        frame: geom::Frame::new(dom.center, Vec3::new(s2, 0.0, s2), Vec3::new(0.0, 1.0, 0.0)),
    };
    let at = format!("ε {:e}", eps());
    let r = ssi::plane_nurbs_ssi(&oblique, &dome_wall(d), dom, band());
    let points = match test_utils::eps_row(eps()).as_str() {
        "1e-6" => 43..47,
        "1e-9" => 184..204,
        "least" => 854..944,
        _ => {
            vacuity::stood_down(
                &at,
                "the arc's count of control points is measured at ε 1e-6, 1e-9 and the least only",
            );
            return;
        }
    };
    let out = r.unwrap_or_else(|e| panic!("{at}: the arc does not certify: {e:?}"));
    let [branch] = out.branches.as_slice() else {
        panic!("{at}: expected one branch, got {}", out.branches.len());
    };
    assert!(
        matches!(branch.end, BranchEnd::Rim { .. }),
        "{at}: an arc between two crossings: {:?}",
        branch.end
    );
    let n = stored_points(branch.carrier());
    assert!(points.contains(&n), "{at}: {n} control points");
}

/// **The `z = 0.2` arc across a dome of curvature 4/m certifies on the
/// knots its shape asks for, at ε 1e-9.** The march's step rung prices
/// the gap between samples by `‖C⁗‖ ≈ κ³`, and along this parabola
/// `‖C⁗‖/κ³` runs from 4 at the centre to 23 at the branch ends, so the
/// march takes 240 samples at `d = 1` and 346 at `d = 2`. The arc is a
/// polynomial's, which a quintic follows on few spans: 45 control points
/// at `d = 1` and 79 at `d = 2`.
/// Pinned red since SECT's PR 11224 at its own merge, the fit's count other than the row's: `work/sect/five-ssi-fit-rows-read-other-counts-at-their-own-merge-pr-11224.md`.
#[test]
fn a_curved_domes_open_arc_certifies_on_few_knots() {
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "a_curved_domes_open_arc_certifies_on_few_knots",
        &["d = 2: 73 control points"],
        a_curved_domes_open_arc_certifies_on_few_knots_row,
    );
}

fn a_curved_domes_open_arc_certifies_on_few_knots_row() {
    let b = band_at(1e-9);
    for (d, points) in [(1.0, 43..47), (2.0, 75..83)] {
        let (_, dom) = dome_tilt(d);
        let zcut = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.5, -d / 8.0, 0.2),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let out = ssi::plane_nurbs_ssi(&zcut, &dome_wall(d), dom, b)
            .unwrap_or_else(|e| panic!("d = {d}: the arc does not certify: {e}"));
        let [branch] = out.branches.as_slice() else {
            panic!("d = {d}: expected one branch, got {}", out.branches.len());
        };
        let n = stored_points(branch.carrier());
        assert!(points.contains(&n), "d = {d}: {n} control points");
    }
}

/// **A traced arc's certificate is rest's, bit for bit** (C2). The dome's
/// `z = 0.2` arc and its oblique one, each traced and then read again
/// from the carrier alone: the wall's image the trace certified is the
/// image the pcurve mint derives for that carrier, and the edge
/// certificate at rest reads the trace's three limbs to the bit, the
/// tube's pads and node boxes among them. So a body that holds the
/// carrier and nothing else of the trace (an imported copy, or a fresh
/// adoption of the same carriers) is certified as the traced one was.
///
/// Red against: the trace keeping a pcurve fitted through its own
/// marched chart points; the trace reading the wall's chart on its own
/// cells where rest reads the certificate's grid.
#[test]
fn a_traced_arcs_certificate_is_rests_bit_for_bit() {
    let d = 1.0;
    let (oblique, dom) = dome_tilt(d);
    let zcut = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.5, -d / 8.0, 0.2),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let wall = dome_wall(d);
    for (what, plane) in [("the z cut", zcut), ("the oblique cut", oblique)] {
        let out = ssi::plane_nurbs_ssi(&plane, &wall, dom, band())
            .unwrap_or_else(|e| panic!("{what}: the arc certifies: {e}"));
        let [branch] = out.branches.as_slice() else {
            panic!("{what}: expected one branch, got {}", out.branches.len());
        };
        let traced = branch.pcurve_b.as_ref().expect("the wall's image");
        let minted = geom_brep::FittedLane::<f64>::certified()
            .general_image(
                branch.carrier(),
                branch.params(),
                &Surface::Nurbs(std::sync::Arc::new(wall.clone())),
                band(),
            )
            .unwrap_or_else(|e| panic!("{what}: the mint images the carrier: {e:?}"));
        // The mint admits its fit (`Pcurve::Fitted`); the bits are the held net's.
        let minted = match minted.pcurve() {
            fit @ geom_brep::Pcurve::Fitted(_) => fit.net().expect("a fit holds its net"),
            _ => panic!("{what}: the mint's row is an admitted fit"),
        };
        let bits = |c: &geom::NurbsCurve2<f64>| -> Vec<u64> {
            c.knot_values()
                .runs()
                .flat_map(|(k, m)| core::iter::repeat_n(k, m))
                .chain(c.control().iter().flat_map(|p| [p.x, p.y]))
                .map(f64::to_bits)
                .collect()
        };
        assert!(
            bits(traced) == bits(minted),
            "{what}: the image the trace certified is the image the mint derives"
        );
        let rest = geom_brep::plane_nurbs_limbs(
            branch.carrier(),
            branch.params(),
            &plane,
            &wall,
            fixture_lever(dom.extent),
            band(),
        )
        .unwrap_or_else(|e| panic!("{what}: the arc certifies at rest: {e:?}"));
        let cert = &branch.certificate();
        assert_eq!(
            (
                cert.on_locus_max.to_bits(),
                cert.hull_sup.to_bits(),
                cert.tube_transversality.to_bits(),
                cert.tube_boxes,
                format!("{:?}", cert.tube),
            ),
            (
                rest.on_locus_max.to_bits(),
                rest.hull_sup.to_bits(),
                rest.tube_transversality.to_bits(),
                rest.tube_boxes,
                format!("{:?}", rest.tube),
            ),
            "{what}: rest reads the trace's certificate"
        );
    }
}

/// **A traced loop's certificate is rest's, bit for bit** (C2): the
/// dome's closed level loop at `d = 1` and `d = 3`, a carrier of about a
/// thousand spans that closes on itself, read as
/// [`a_traced_arcs_certificate_is_rests_bit_for_bit`] reads an arc. The
/// image the trace certified is the image the mint derives from the
/// carrier alone, read as an edge on a loop is, through its clamped view
/// (C11), and rest reads the trace's three limbs to the bit.
///
/// Red against: as the arc's row, on a carrier whose image starts and
/// ends at one point of the wall.
#[test]
fn a_traced_loops_certificate_is_rests_bit_for_bit() {
    for d in [1.0, 3.0] {
        let (_, dom) = dome_tilt(d);
        let level = Surface::Plane {
            frame: geom::Frame::new(
                dom.center,
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let wall = dome_wall(d);
        let out = ssi::plane_nurbs_ssi(&level, &wall, dom, band())
            .unwrap_or_else(|e| panic!("d = {d}: the loop certifies: {e}"));
        let [branch] = out.branches.as_slice() else {
            panic!("d = {d}: expected one branch, got {}", out.branches.len());
        };
        let carrier = geom::Curve3::Nurbs(branch.net());
        let traced = branch.pcurve_b.as_ref().expect("the wall's image");
        let minted = geom_brep::FittedLane::<f64>::certified()
            .general_image(
                &carrier,
                branch.params(),
                &Surface::Nurbs(std::sync::Arc::new(wall.clone())),
                band(),
            )
            .unwrap_or_else(|e| panic!("d = {d}: the mint images the loop: {e:?}"));
        // The mint admits its fit (`Pcurve::Fitted`); the bits are the held net's.
        let minted = match minted.pcurve() {
            fit @ geom_brep::Pcurve::Fitted(_) => fit.net().expect("a fit holds its net"),
            _ => panic!("d = {d}: the mint's row is an admitted fit"),
        };
        let bits = |c: &geom::NurbsCurve2<f64>| -> Vec<u64> {
            c.knot_values()
                .runs()
                .flat_map(|(k, m)| core::iter::repeat_n(k, m))
                .chain(c.control().iter().flat_map(|p| [p.x, p.y]))
                .map(f64::to_bits)
                .collect()
        };
        assert!(
            bits(traced) == bits(minted),
            "d = {d}: the image the trace certified is the image the mint derives ({} and {} \
             control points)",
            traced.control().len(),
            minted.control().len()
        );
        let rest = geom_brep::plane_nurbs_limbs(
            &carrier,
            branch.params(),
            &level,
            &wall,
            fixture_lever(dom.extent),
            band(),
        )
        .unwrap_or_else(|e| panic!("d = {d}: the loop certifies at rest: {e:?}"));
        let cert = &branch.certificate();
        assert_eq!(
            (
                cert.on_locus_max.to_bits(),
                cert.hull_sup.to_bits(),
                cert.tube_transversality.to_bits(),
                cert.tube_boxes,
                format!("{:?}", cert.tube),
            ),
            (
                rest.on_locus_max.to_bits(),
                rest.hull_sup.to_bits(),
                rest.tube_transversality.to_bits(),
                rest.tube_boxes,
                format!("{:?}", rest.tube),
            ),
            "d = {d}: rest reads the trace's certificate"
        );
    }
}

/// The control points a marched carrier is stored on: a clamped net's, and
/// a loop's over one turn, one a knot.
fn stored_points(carrier: &geom::Curve3<f64>) -> usize {
    match carrier {
        geom::Curve3::Nurbs(net) => net.control().len(),
        geom::Curve3::Periodic(turn) => turn.knot_count(),
        _ => 0,
    }
}

/// What a refinement stopped by the branch's step budget left in `r`:
/// the refused carrier's samples, every round's refusal (the earlier
/// rounds, then the refusal itself), and the rendered refusal.
fn rounds_at_the_wall(
    at: &str,
    r: &Result<geom_brep::SsiOutcome, SsiError>,
) -> (usize, Vec<RefusedRound>, String, ResidualTrend) {
    let Err(
        e @ SsiError::RefinementExhausted {
            stop: RefineStop::StepBudget { budget, trend },
            samples,
            spans,
            refusal,
            earlier,
        },
    ) = r
    else {
        panic!("{at}: expected refinement stopped by the step budget, got {r:?}");
    };
    assert_eq!(*budget, SSI_MAX_STEPS, "{at}: the branch's step budget");
    // A round adds at most one sample per gap, so the round the wall
    // refused would have overrun it only from past half of it.
    assert!(
        *samples - 1 <= *budget && 2 * (*samples - 1) > *budget,
        "{at}: refused at the round that would overrun it: {samples} samples"
    );
    let last = match **refusal {
        SsiError::CertificateLimb { limb, margin } => (limb, RoundMargin::Over(margin)),
        SsiError::CertificateEscalated { limb, cause } if cause.edge_reach().above => {
            (limb, RoundMargin::Over(cause.margin))
        }
        SsiError::CertificateEscalated { limb, cause } => (limb, RoundMargin::InBand(cause.margin)),
        ref other => panic!("{at}: a limb's refusal stands: {other:?}"),
    };
    let mut rounds = earlier.clone();
    rounds.push(RefusedRound {
        samples: *samples,
        spans: *spans,
        limb: last.0,
        margin: last.1,
    });
    (
        *samples,
        rounds,
        e.render(geom_brep::recourse::Reading::Build),
        *trend,
    )
}

/// **A loop past the step budget refuses typed at the wall.** At ε 8.2e-15
/// the dome's level loop takes about 19 230 marched samples, inside the
/// branch's 20 000 steps, and limb 2 reads it in band, at the rounding of
/// the wall's point through the composite (1.25e-14 m). Its carrier stands
/// on about 3 380 spans, some too short of samples to be halved without
/// new ones, so the wall refuses the next round. One round shows no stall,
/// and the refusal names none. A branch never grows
/// past the wall, and the refusal is the resource limit, not a verdict on
/// the carrier.
///
/// This ε is near that rounding too, so some settles hold their residual
/// within it and never reach the target on their place. Each of them spends
/// its count.
#[test]
fn a_loop_past_the_step_budget_refuses_typed_at_the_wall() {
    let d = 1.0;
    let (_, dom) = dome_tilt(d);
    let level = Surface::Plane {
        frame: geom::Frame::new(
            dom.center,
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    if !at_the_compiled_default("the level loop at 8.2e-15") {
        return;
    }
    let r = ssi::plane_nurbs_ssi(&level, &dome_wall(d), dom, band_at(8.2e-15));
    let (samples, rounds, shown, trend) = rounds_at_the_wall("the level loop at 8.2e-15", &r);
    assert_eq!(
        trend,
        ResidualTrend::Falling,
        "one refused round shows no stall: {rounds:?}"
    );
    assert!(
        (19_100..19_600).contains(&samples),
        "the march's samples: {samples}"
    );
    assert_eq!(rounds.len(), 1, "one refused round: {rounds:?}");
    assert!(
        !shown.contains("over two rounds") && !shown.contains("floor"),
        "no stall named, no cause claimed: {shown}"
    );
}

/// **Refinement whose margin does not fall meets the wall typed, with
/// the margin in its history.** At ε 8e-15 limb 2 reads the dome's `z =
/// 0.2` arc in band at 1.19–1.25e-14 m whatever its samples, so halving
/// every refused gap doubles the samples and leaves the margin where it
/// was: it is the rounding of the wall's point through a composite of
/// degree 35. The rounds run from about 4 490
/// samples until the next would overrun the branch's step budget, every
/// one in band: on limb 2 at the same width, or on limb 1 where the wall
/// image's own resolution, a few `f64` ulps of the wall's point and above
/// this ε, is what the foot reads. The refusal is the wall's, its ending
/// naming the stall.
///
/// "The same width" is read against what the alternative would show: a
/// between-sample error falls at least as fast as the gaps, so over a
/// sample growth `G ≥ 3` its spread `hi/lo` is at least `G`. The row
/// puts the line at `√G`, the geometric midpoint between flat (`1`) and
/// that (`G`); measured `hi/lo` is about 1.05 against `√G ≥ 1.73`.
#[test]
fn refinement_whose_margin_does_not_fall_meets_the_wall_typed() {
    let d = 1.0;
    let (_, dom) = dome_tilt(d);
    let zcut = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.5, -d / 8.0, 0.2),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    if !at_the_compiled_default("the zcut at 8e-15") {
        return;
    }
    let r = ssi::plane_nurbs_ssi(&zcut, &dome_wall(d), dom, band_at(8e-15));
    let (_, rounds, shown, trend) = rounds_at_the_wall("the zcut at 8e-15", &r);
    assert_eq!(
        trend,
        ResidualTrend::Stalled,
        "the flat margin stalled the residual"
    );
    assert!(
        shown.contains(
            "over two rounds the refused residual stayed in band or its bound never fell when \
             the step budget stopped refinement"
        ),
        "the ending names the stall: {shown}"
    );
    let (first, last) = (rounds[0].samples, rounds[rounds.len() - 1].samples);
    assert!(
        rounds.len() >= 4 && last > 3 * first,
        "the samples grew threefold or more: {rounds:?}"
    );
    let margins: Vec<f64> = rounds
        .iter()
        .filter_map(|round| match round.margin {
            RoundMargin::InBand(m) if round.limb == SsiLimb::HullSupChart => {
                match m.diagnostic_f64_for_error_text() {
                    geom_core::ErrorTextReading::Enclosure { lo: 0.0, hi } => Some(hi),
                    other => panic!("a bound's two ends: {other:?}"),
                }
            }
            RoundMargin::InBand(_) if round.limb == SsiLimb::OnLocus => None,
            _ => panic!("limb 1 or 2 in band every round: {rounds:?}"),
        })
        .collect();
    assert!(
        margins.len() >= 3,
        "limb 2 reads the floor in three rounds or more: {rounds:?}"
    );
    #[allow(clippy::cast_precision_loss)]
    let growth = last as f64 / first as f64;
    let (lo, hi) = margins.iter().fold((f64::INFINITY, 0.0f64), |(lo, hi), m| {
        (lo.min(*m), hi.max(*m))
    });
    assert!(
        (1.1e-14..1.3e-14).contains(&lo) && hi / lo < growth.sqrt(),
        "the margin flat at the enclosure's width while the samples grew: {rounds:?}"
    );
}

/// Whether this run is at the compiled default ε, where a row that fixes
/// its own band runs: its answer does not move with the run's ε, and it
/// costs minutes at the finest band. Said by name where it stands down.
fn at_the_compiled_default(row: &str) -> bool {
    let at = eps() == geom_core::tolerance::DEFAULT_EPS;
    if !at {
        vacuity::stood_down(
            &format!("{row}, run ε {:e}", eps()),
            "the row fixes its own band and runs at the compiled default ε only",
        );
    }
    at
}

/// **A seed is deduplicated where Newton lands it, so a loop is found
/// once.** The plane `y = −d/4 + δ` cuts the dome `W(1)` in a small
/// loop round its apex, radius about `√δ`. The cap inside the loop lies
/// within δ of the plane, so the subdivision seeds it, and those cell
/// centres lie outside the loop's chart tube while Newton carries them
/// onto the loop. Tested where it starts, each such seed re-marches the
/// loop: 499 closed branches at `δ = 0.005`, where the landing point
/// gives one.
///
/// The band is the row's own 1e-6, as for the dome's other cuts.
#[test]
fn a_loop_whose_seeds_newton_carries_into_its_tube_is_found_once() {
    let d = 1.0;
    let apex = Point3::new(0.5, -d / 4.0 + 0.005, 0.5);
    let level = Surface::Plane {
        frame: geom::Frame::new(apex, Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
    };
    let dom = SsiDomain {
        center: apex,
        half_extent: 2.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    let out = match ssi::plane_nurbs_ssi(&level, &dome_wall(d), dom, band_at(1e-6)) {
        Ok(out) => out,
        Err(e) => panic!("the apex loop does not certify: {e:?}"),
    };
    assert_eq!(
        out.branches.len(),
        1,
        "the apex loop, from {} seeds, is one branch",
        out.seeds
    );
    assert_eq!(
        out.branches[0].end,
        BranchEnd::Closed,
        "the apex loop is closed"
    );
}

/// **A spent step budget ends by the rung that held the steps short.**
/// The planted fixture at a thousand times its size, at ε = 1e-12: the
/// fit's between-sample rung `(ε/κ³)^¼` binds every step, which no
/// extent lengthens, so the ending names the domain, which cuts an open
/// branch's step count, and the tolerance as the last resort, and no
/// extent. The idealized step's cap has its own row
/// (`the_idealized_steppers_spent_budget_names_the_extent`), and the
/// domain's diagonal ends an open branch in one step, so no other cap
/// spends the budget. The row runs at a band of its own, so the rung
/// under test does not move with the run's ε.
#[test]
fn a_spent_step_budget_ends_by_the_rung_that_held_its_steps() {
    use geom_brep::recourse::Reading;
    use geom_brep::ssi::StepBound;
    let s = 1000.0;
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(s, geom_core::Tol::witness()),
    };
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.03 * s, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(0.08 * s, geom_core::Tol::witness()),
    };
    let domain = SsiDomain {
        center: Point3::new(0.0, 0.0, 0.0),
        half_extent: 1.5 * s,
        extent: 2.0 * s,
        floor_scale: 1.0,
    };
    match ssi::cylinder_sphere_ssi(&cylinder, &sphere, domain, band_at(1e-12)) {
        Err(ref err @ SsiError::StepBudget { bound, .. }) => {
            assert_eq!(bound, StepBound::Curvature, "{err}");
            let shown = err.render(Reading::Build);
            assert!(
                shown.contains("held short by the curvature against the tolerance")
                    && shown.contains(
                        "Recourse: name a domain around just the feature traced, or loosen \
                         the tolerance",
                    )
                    && shown.ends_with(geom_core::KERNEL_LIMIT_LAST_RESORT)
                    && !shown.contains("feature extent"),
                "{shown}"
            );
        }
        other => panic!("the scaled planted fixture: expected the step budget, got {other:?}"),
    }
}

/// The zigzag wall: `columns` columns 0.05 m apart along `x`,
/// alternating ±0.15 m in `y`, cubic in `u`, extruded 0.8 m along `z`.
fn zigzag_wall_of(columns: usize) -> NurbsSurface<f64> {
    let degree = 3;
    let mut knots = vec![0.0; degree + 1];
    let spans = columns - degree;
    #[allow(clippy::cast_precision_loss)]
    knots.extend((1..spans).map(|i| i as f64 / spans as f64));
    knots.extend(vec![1.0; degree + 1]);
    let ku = KnotVector::clamped(knots, degree).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut control = Vec::with_capacity(2 * columns);
    for i in 0..columns {
        #[allow(clippy::cast_precision_loss)]
        let x = 0.05 * i as f64;
        let y = if i % 2 == 0 { 0.15 } else { -0.15 };
        control.push(Point3::new(x, y, 0.0));
        control.push(Point3::new(x, y, 0.8));
    }
    NurbsSurface::new(ku, kv, control, vec![1.0; 2 * columns]).unwrap()
}

/// A wall whose plane `y = 0` cut is two straight branches up `z`, at
/// `x = ½ ∓ gap/2`: quadratic in `u`, `y = (u − a)(u − 1 + a)` with
/// `a = ½ − gap/2`, and linear in `v`, `height` tall.
fn close_crossings_wall(gap: f64, height: f64) -> NurbsSurface<f64> {
    let a = 0.5 - gap / 2.0;
    let ab = a * (1.0 - a);
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut control = Vec::with_capacity(6);
    for (x, y) in [(0.0, ab), (0.5, ab - 0.5), (1.0, ab)] {
        control.push(Point3::new(x, y, 0.0));
        control.push(Point3::new(x, y, height));
    }
    NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap()
}

/// The plane `y = 0`, which cuts [`close_crossings_wall`].
fn close_crossings_plane() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.5, 0.0, 0.5),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    }
}

/// A window around [`close_crossings_wall`].
fn close_crossings_domain() -> SsiDomain {
    SsiDomain {
        center: Point3::new(0.5, 0.0, 0.5),
        half_extent: 2.0,
        extent: 1.0,
        floor_scale: 1.0,
    }
}

/// **A straight marched branch is stored on one span.** The
/// close-crossings wall's two branches meet the bottom side 0.2 m apart,
/// so the first branch's Hermite runs to the other branch's crossing and
/// is refused, and the branch is marched. No curvature rung binds, so
/// the march leaves the wall in one step of the domain's diagonal, and
/// its two states are halved to the fit's four (`fit_minimum`), which
/// one quintic span passes: the marched branch certifies on its six
/// control points at every ε, nothing the other branch's crossing reads,
/// and the second branch is one Hermite span.
#[test]
fn a_straight_marched_branch_is_stored_on_one_span() {
    let at = format!("ε {:e}", band().zero());
    let out = ssi::plane_nurbs_ssi(
        &close_crossings_plane(),
        &close_crossings_wall(0.2, 1.0),
        close_crossings_domain(),
        band(),
    )
    .unwrap_or_else(|e| panic!("{at}: {e}"));
    let [first, second] = out.branches.as_slice() else {
        panic!("{at}: expected two branches, got {}", out.branches.len());
    };
    let n = stored_points(first.carrier());
    assert_eq!(n, 6, "{at}: the marched metre's control points");
    assert!(one_cubic_span(&at, second), "{at}: the second branch");
}

/// **The idealized stepper's spent budget names the extent.** The
/// idealized step is a thousandth of the caller's feature extent, so at
/// an extent of 0.015 m the threaded cylinder's north loop, about 0.5 m
/// round, takes some 33 000 steps of 15 µm, which clear the band at
/// every ε and spend the step budget, held by that step
/// (`StepCap::Idealized`); the ending names the extent. At the slab's
/// own 2 m extent the step is 2 mm and the loop is traced.
#[test]
fn the_idealized_steppers_spent_budget_names_the_extent() {
    use geom_brep::recourse::Reading;
    use geom_brep::ssi::{StepBound, StepCap};
    let (s, c) = (sphere(), threaded_cylinder());
    let seed = Point3::new(0.11, 0.0, 0.994);
    let dom = SsiDomain {
        extent: 0.015,
        ..slab()
    };
    match ssi::idealized_trace_r3(&c, &s, seed, dom, band()) {
        Err(ref err @ SsiError::StepBudget { bound, .. }) => {
            assert_eq!(bound, StepBound::Cap(StepCap::Idealized), "{err}");
            let shown = err.render(Reading::Build);
            assert!(
                shown.contains("held short by the idealized step")
                    && shown.contains("Recourse: name a feature extent near the size")
                    && !shown.contains("crossing"),
                "{shown}"
            );
        }
        other => panic!("extent 0.015: expected the step budget, got {other:?}"),
    }
    let (points, end) = ssi::idealized_trace_r3(&c, &s, seed, slab(), band())
        .unwrap_or_else(|e| panic!("the slab's extent: {e}"));
    assert_eq!(end, BranchEnd::Closed, "the north loop closes");
    assert!(points.len() > 100, "{} points", points.len());
}

/// **A branch cut short by its domain names a domain holding more of
/// it.** The threaded cylinder's north loop cut to a cube of side `L`
/// about `(0.11, 0, √(1 − 0.11²))`: the arc inside is about `L` long,
/// marched in a step of the cube's diagonal each way from its seed and
/// given the fit's samples by halving. At `L` = 30 µm and ε 1e-6 half a
/// gap, 7.5 µm, is too close to the band to call, so the arc is too
/// short to halve, and the sized refusal names a domain holding more of
/// the intersection, and no extent; the same arc in a 0.3 mm cube is
/// halved to the fit's samples and certifies.
#[test]
fn a_branch_cut_short_by_its_domain_names_a_domain_holding_more_of_it() {
    use geom_brep::recourse::Reading;
    let (s, c) = (sphere(), threaded_cylinder());
    let at = Point3::new(0.11, 0.0, (1.0f64 - 0.11 * 0.11).sqrt());
    let cube = |l: f64| SsiDomain {
        center: at,
        half_extent: l / 2.0,
        extent: 0.2,
        floor_scale: 1.0,
    };
    let b = band_at(1e-6);
    match ssi::cylinder_sphere_ssi(&c, &s, cube(3e-5), b) {
        Err(
            ref err @ SsiError::ShortBranchUncertified {
                length, limb: None, ..
            },
        ) => {
            assert!((length - 3e-5).abs() < 1e-6, "the arc's length {length:e}");
            let shown = err.render(Reading::Build);
            assert!(
                shown.contains("name a domain that holds more of the intersection")
                    && !shown.contains("feature extent"),
                "{shown}"
            );
        }
        other => panic!("a 30 µm cube: expected the short branch's refusal, got {other:?}"),
    }
    let out = ssi::cylinder_sphere_ssi(&c, &s, cube(3e-4), b)
        .unwrap_or_else(|e| panic!("a 0.3 mm cube: {e}"));
    assert_eq!(out.branches.len(), 1, "a 0.3 mm cube: {out:?}");
}

/// **A marched door reaches an empty tube ladder.** The ladder's widest
/// rung is an eighth of the feature extent and its floor 8ε, so it is
/// empty below an extent of 64ε, and the extent sizes no realized step:
/// a branch whose steps clear the band still reaches the certificate.
/// The plane `x = w/2` across a flat wall `w` = 0.2 µm square, at
/// ε 1e-9 and an extent of 5e-8 m, refuses `TubeLadderEmpty`; at 1e-7 m
/// the ladder has rungs and the branch certifies. (The seeding floor is
/// an extent's sixty-fourth too, so a branch many extents long spends
/// the cell budget before it is marched.)
#[test]
fn a_marched_door_reaches_an_empty_tube_ladder() {
    let w = 2e-7;
    let plane = edge_plane(w / 2.0);
    let dom = |extent: f64| SsiDomain {
        center: Point3::new(0.0, 0.0, 0.0),
        half_extent: 2.0 * w,
        extent,
        floor_scale: 1.0,
    };
    let b = band_at(1e-9);
    match ssi::plane_nurbs_ssi(&plane, &flat_wall(w, w), dom(5e-8), b) {
        Err(SsiError::TubeLadderEmpty { extent, floor }) => {
            assert_eq!(extent, 5e-8);
            assert!(
                floor > extent / 8.0,
                "floor {floor:e} above the widest rung"
            );
        }
        other => panic!("extent 5e-8: expected the empty ladder, got {other:?}"),
    }
    let out = ssi::plane_nurbs_ssi(&plane, &flat_wall(w, w), dom(1e-7), b)
        .unwrap_or_else(|e| panic!("extent 1e-7: {e}"));
    assert_eq!(out.branches.len(), 1, "extent 1e-7: {out:?}");
}

/// The flat wall `z = α·x` over `y ∈ [0, ½]`, its `u` lines parameterised
/// unevenly about the middle: `x = X·(s − ½) + X·κ·4t(1 − t)·2s(s − ½)²`
/// in the chart `(s, t)`, cubic in `s` and quadratic in `t`. The surface
/// is the plane; only its chart bends, and most at `t = ½`.
fn warped_flat_wall(alpha: f64, width: f64, kappa: f64) -> NurbsSurface<f64> {
    // Bernstein coefficients: `s − ½` and `2s(s − ½)²` in `s`, `4t(1 − t)`
    // in `t`; a tensor product's are the products of its factors'.
    let lin = [-0.5, -1.0 / 6.0, 1.0 / 6.0, 0.5];
    let bend = [0.0, 1.0 / 6.0, -1.0 / 3.0, 0.5];
    let hump = [0.0, 2.0, 0.0];
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let mut control = Vec::with_capacity(12);
    for i in 0..4 {
        for (j, h) in hump.iter().enumerate() {
            let x = width * lin[i] + width * kappa * h * bend[i];
            control.push(Point3::new(x, 0.25 * j as f64, alpha * x));
        }
    }
    NurbsSurface::new(ku, kv, control, vec![1.0; 12]).unwrap()
}

/// **A flat wall whose chart bends answers as the plane it is.** The
/// plane `z = 0` cuts [`warped_flat_wall`] in the line `x = z = 0`, from
/// the `v = 0` side to the `v = 1` side, at the shallow angle `α`. The
/// wall is flat, so the transversality decision at either end of the
/// Hermite candidate levers `sin θ` by the extent, however the `u` lines
/// bunch; the line is straight, so the candidate is the segment itself,
/// and the certificate takes it, its tube levered by the extent. Five
/// warps, each one branch on the line, one cubic span, at ε 1e-9 and
/// 1e-12. At 1e-6 the angle `α` is itself inside the band.
#[test]
fn a_flat_wall_whose_chart_bends_answers_as_the_plane_it_is() {
    let eps = band().zero();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let dom = SsiDomain {
        center: Point3::new(0.0, 0.0, 0.0),
        half_extent: 1.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    for (alpha, width, kappa) in [
        (1e-6, 0.04, 4.0),
        (1e-6, 0.04, 2.0),
        (1e-6, 0.06, 4.0),
        (2e-6, 0.03, 4.0),
        (1e-6, 0.1, 4.0),
    ] {
        let at = format!("α {alpha:e}, X {width}, κ {kappa} at ε {eps:e}");
        let r = ssi::plane_nurbs_ssi(&plane, &warped_flat_wall(alpha, width, kappa), dom, band());
        let out = match r {
            Ok(out) => out,
            Err(e) if eps >= 1e-6 => {
                vacuity::stood_down(&at, &format!("α is inside the band: {e}"));
                continue;
            }
            Err(e) => panic!("{at}: expected the line, got {e}"),
        };
        let [b] = out.branches.as_slice() else {
            panic!("{at}: expected one branch, got {}", out.branches.len());
        };
        let BranchEnd::Rim { from, to } = b.end else {
            panic!("{at}: the branch ends at its crossings, got {:?}", b.end);
        };
        assert!(
            from.side.fixed == ChartAxis::V
                && to.side.fixed == ChartAxis::V
                && from.side != to.side,
            "{at}: from the v = 0 side to the v = 1: {from:?} → {to:?}"
        );
        assert!(one_cubic_span(&at, b), "{at}: the Hermite span");
        // Within the certificate's distance to both surfaces, over the
        // sine of their angle, of the line.
        let sup = b.certificate().hull_sup;
        for k in 0..=200 {
            let x = b
                .carrier()
                .eval(b.params().0 + (b.params().1 - b.params().0) * f64::from(k) / 200.0);
            assert!(
                x.z.abs() <= sup && x.x.abs() <= 2.0 * sup / alpha,
                "{at}: the carrier at {x:?} is off the line x = z = 0 (sup {sup:e})"
            );
        }
    }
}

/// The two-arm wall `y = z/h + 2·gap² − 8(x − ½)²` on the unit square,
/// `h` tall in `z`: the plane `y = 0` cuts it in two parabola arms that
/// meet the bottom side `gap` apart, and `∂y/∂z = 1/h` keeps the wall
/// transversal to the plane everywhere.
fn arms_wall(gap: f64, h: f64) -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let g2 = 2.0 * gap * gap;
    let mut control = Vec::with_capacity(6);
    for (x, y) in [(0.0, g2 - 2.0), (0.5, g2 + 2.0), (1.0, g2 - 2.0)] {
        for j in 0..2 {
            control.push(Point3::new(x, y + f64::from(j), f64::from(j) * h));
        }
    }
    NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap()
}

/// **A branch beside a close crossing is sampled by its own curvature.**
/// The plane `y = 0` cuts [`arms_wall`] in two mirror-image arms whose
/// crossings on the bottom side lie `gap` apart. Each arm's Hermite runs
/// to the other's crossing, the nearest unused, and is refused, so each
/// is marched, its step the curvature's against ε and no longer than the
/// domain's diagonal: nothing the march reads belongs to the other arm.
/// At gaps 1e-4, 1e-3 and 0.2 m both arms certify, and the mirror
/// images take the same samples within a tenth, each its curvature's
/// count, however close the other arm's crossing, and each joins its own
/// two crossings, on its own side of the wall's middle. Every ε.
///
/// Pinned red at 1e-6, where gap 1e-4 is refused since SECTARMS's PR 9418:
/// limb 3 finds the chain joining the two arms along the side between them:
/// `work/sectarms/a-branch-beside-a-close-crossing-refuses-its-uniqueness-tube-at-1e-6-since-pr-9418.md`.
#[test]
fn a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature() {
    test_utils::pinned_red::row(
        eps(),
        &[1e-6],
        "the branch beside a close crossing",
        &["gap 1e-4 at ε 1e-6", "it joins two arcs of the"],
        a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature_row,
    );
}

/// The row [`a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature`]
/// runs, under its pin.
fn a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature_row() {
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.5, 0.0, 0.5),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let dom = SsiDomain {
        center: Point3::new(0.5, 0.0, 0.5),
        half_extent: 3.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    for gap in [1e-4, 1e-3, 0.2] {
        let at = format!("gap {gap:e} at ε {:e}", band().zero());
        let out = ssi::plane_nurbs_ssi(&plane, &arms_wall(gap, 1.0), dom, band())
            .unwrap_or_else(|e| panic!("{at}: {e}"));
        let n: Vec<usize> = out
            .branches
            .iter()
            .map(|b| stored_points(b.carrier()))
            .collect();
        let [a, b] = n[..] else {
            panic!("{at}: expected two branches, got {n:?}");
        };
        assert!(
            a.abs_diff(b) <= a.max(b) / 10,
            "{at}: the mirror arms' samples {n:?}"
        );
        // Each arm joins its own bottom crossing, `½ ± gap/2`, to its own
        // top one, `½ ± √((1 + 2gap²)/8)`, on the same side of `u = ½`.
        let top = ((1.0 + 2.0 * gap * gap) / 8.0).sqrt();
        let mut sides = Vec::new();
        for (k, br) in out.branches.iter().enumerate() {
            let pc = br.pcurve_b.as_ref().expect("the wall's pcurve");
            let mut ends = [pc.eval(br.params().0), pc.eval(br.params().1)];
            ends.sort_by(|p, q| p.y.total_cmp(&q.y));
            let side = (ends[0].x - 0.5).signum();
            for (end, v, du) in [(ends[0], 0.0, 0.5 * gap), (ends[1], 1.0, top)] {
                let want = (0.5 + side * du, v);
                assert!(
                    (end.x - want.0).abs() <= band().escalate()
                        && (end.y - want.1).abs() <= band().escalate(),
                    "{at}: arm {k} ends at ({}, {}), not its crossing {want:?}",
                    end.x,
                    end.y
                );
            }
            sides.push(side);
        }
        assert!(sides[0] != sides[1], "{at}: one arm each side: {sides:?}");
    }
}

/// **Two arms are never joined across the gap between them.** The plane
/// cuts [`arms_wall`] in two arms, and between their bottom crossings the
/// locus dips `2·gap²` past the side, within ε of it, so limb 3 holds the
/// side's stretch there as one piece. A chain from top to top through that
/// piece is within ε of the locus all along and joins two arms that the
/// locus does not. The section answers the two arms, or refuses; at the
/// gaps here it refuses.
///
/// Red at every ε with `one_arc::joins_two_arms` answering `false`.
#[test]
fn two_arms_are_not_joined_across_the_gap_between_them() {
    let gaps: &[f64] = match eps() {
        e if e >= 1e-6 => &[1e-4, 2e-4],
        e if e >= 1e-9 => &[3e-6, 6e-6],
        _ => &[1e-7, 2e-7],
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.5, 0.0, 0.5),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let dom = SsiDomain {
        center: Point3::new(0.5, 0.0, 0.5),
        half_extent: 3.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    for &gap in gaps {
        let at = format!("gap {gap:e} at ε {:e}", band().zero());
        let out = match ssi::plane_nurbs_ssi(&plane, &arms_wall(gap, 1.0), dom, band()) {
            Ok(out) => out,
            Err(e) => {
                assert!(e.to_string().contains("it joins two arcs"), "{at}: {e}");
                continue;
            }
        };
        for br in &out.branches {
            let pc = br.pcurve_b.as_ref().expect("the wall's pcurve");
            let [p, q] = [pc.eval(br.params().0), pc.eval(br.params().1)];
            assert!(
                (p.y - q.y).abs() > 0.5 && (p.x > 0.5) == (q.x > 0.5),
                "{at}: a branch joins ({}, {}) to ({}, {}), two arms' ends",
                p.x,
                p.y,
                q.x,
                q.y
            );
        }
    }
}

/// The wall `y = z − f(x)`, `x` from `−½` to `x1` along `u` and `z` over
/// `[0, 1]` along `v`, for the quadratic `f` of coefficients `c`: the plane
/// `y = 0` cuts it in `z = f(x)`, which leaves by the low side at each root.
fn dipping_wall([c0, c1, c2]: [f64; 3], x1: f64) -> NurbsSurface<f64> {
    let x0 = -0.5;
    let f = |x: f64| c0 + x * (c1 + x * c2);
    let w = x1 - x0;
    let rows = [
        (x0, f(x0)),
        (x0 + 0.5 * w, f(x0) + 0.5 * w * (c1 + 2.0 * c2 * x0)),
        (x1, f(x1)),
    ];
    let control = rows
        .into_iter()
        .flat_map(|(x, f)| [0.0, 1.0].map(|z| Point3::new(x, z - f, z)))
        .collect();
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap()
}

/// **Nor where the chain ends beside the side it passes along.** On
/// [`dipping_wall`] the right arm leaves by the wall's right side while it
/// is under ε above the low one, so a chain from the left arm's top past
/// both crossings ends on the low side's stretch, and no window of it past
/// them holds an arc. Two such walls refuse. On a third the arms stand far
/// enough apart to be read, each starts at its own crossing on the side, and
/// they are answered: what a chain passes past its own end is not read
/// against it. All at ε 1e-6, whatever the run's.
///
/// Red on the first two with `one_arc::joins_two_arms` reading only a run in
/// a chain's middle.
#[test]
fn an_arm_that_ends_beside_the_side_is_not_joined_to_the_other() {
    let band = geom_core::Band::new(1e-6, 1e-5).unwrap();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let dom = SsiDomain {
        center: Point3::new(0.0, 0.0, 0.5),
        half_extent: 3.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    let cut = |c, x1| ssi::plane_nurbs_ssi(&plane, &dipping_wall(c, x1), dom, band);
    for (c, x1) in [
        (
            [
                -6.237_883_148_239_444e-9,
                8.768_301_702_817_984e-5,
                0.738_762_503_642_055_4,
            ],
            0.000_924_910_296_487_415_3,
        ),
        (
            [
                9.248_871_071_233_908e-9,
                -8.623_133_806_031_213e-5,
                0.042_413_897_858_838_94,
            ],
            0.004_336_780_085_084_536,
        ),
    ] {
        let refused = cut(c, x1).map(|out| out.branches.len());
        assert!(
            matches!(&refused, Err(e) if e.to_string().contains("it joins two arcs")),
            "{c:?} to {x1}: {refused:?}"
        );
    }
    // `8x² − 2·gap²`, whose roots are `±gap/2`, at a gap of 1e-3.
    let out = cut([-2e-6, 0.0, 8.0], 0.5).expect("two arms");
    assert_eq!(out.branches.len(), 2);
    for br in &out.branches {
        let pc = br.pcurve_b.as_ref().expect("the wall's pcurve");
        let [p, q] = [pc.eval(br.params().0), pc.eval(br.params().1)];
        assert!(
            (p.x > 0.5) == (q.x > 0.5) && (p.y - q.y).abs() > 0.5,
            "({}, {}) to ({}, {})",
            p.x,
            p.y,
            q.x,
            q.y
        );
    }
}

// ---- graph walls against a truth tracer ----
//
// A graph wall `S(u, v) = (x(u, v), y(u, v), f(u, v))`, exact for a
// polynomial `f` of its degrees, cut by the plane `z = 0`: the locus in
// the wall's chart is `f = 0`, traced independently of the kernel by a
// contour tracer in the chart (tiny adaptive steps, re-traced at a
// quarter of the step to confirm) from every crossing a dense scan of
// the four sides finds.

/// A polynomial in two variables, `c[k][l]` the coefficient of `sᵏ·tˡ`.
type Poly2 = Vec<Vec<f64>>;

/// The polynomial `a + b·s + c·t`.
fn poly_lin(a: f64, b: f64, c: f64) -> Poly2 {
    vec![vec![a, c], vec![b, 0.0]]
}

/// `x·a + y·b`.
fn poly_comb(x: f64, a: &Poly2, y: f64, b: &Poly2) -> Poly2 {
    let rows = a.len().max(b.len());
    let cols = a.iter().chain(b).map(Vec::len).max().unwrap_or(0);
    let at =
        |p: &Poly2, k: usize, l: usize| p.get(k).and_then(|r| r.get(l)).copied().unwrap_or(0.0);
    (0..rows)
        .map(|k| {
            (0..cols)
                .map(|l| x * at(a, k, l) + y * at(b, k, l))
                .collect()
        })
        .collect()
}

/// `a·b`.
fn poly_mul(a: &Poly2, b: &Poly2) -> Poly2 {
    let cols = |p: &Poly2| p.iter().map(Vec::len).max().unwrap_or(0);
    let mut out = vec![vec![0.0; cols(a) + cols(b)]; a.len() + b.len()];
    for (k, ra) in a.iter().enumerate() {
        for (l, x) in ra.iter().enumerate() {
            for (m, rb) in b.iter().enumerate() {
                for (n, y) in rb.iter().enumerate() {
                    out[k + m][l + n] += x * y;
                }
            }
        }
    }
    out
}

/// The Bernstein coefficients on the unit square of degrees `(p, q)`
/// of `c`, of at most those degrees: `b[i][j] = Σ C(i,k)C(j,l) /
/// (C(p,k)C(q,l)) · c[k][l]`.
fn poly_bernstein(c: &Poly2, p: usize, q: usize) -> Vec<Vec<f64>> {
    let binom = geom_core::spline::pieces::binomial_rounded;
    let at = |k: usize, l: usize| c.get(k).and_then(|r| r.get(l)).copied().unwrap_or(0.0);
    for (k, row) in c.iter().enumerate() {
        for (l, x) in row.iter().enumerate() {
            assert!(
                *x == 0.0 || (k <= p && l <= q),
                "degree ({k}, {l}) past ({p}, {q})"
            );
        }
    }
    (0..=p)
        .map(|i| {
            (0..=q)
                .map(|j| {
                    let mut b = 0.0;
                    for k in 0..=i {
                        for l in 0..=j {
                            b += binom(i, k) / binom(p, k) * binom(j, l) / binom(q, l) * at(k, l);
                        }
                    }
                    b
                })
                .collect()
        })
        .collect()
}

/// Asserts `wall` is the graph of `f` over its unit chart.
fn exact_graph(wall: &NurbsSurface<f64>, f: &dyn Fn(f64, f64) -> f64) {
    for k in 0..=40 {
        for l in 0..=40 {
            let (u, v) = (f64::from(k) / 40.0, f64::from(l) / 40.0);
            let miss = (wall.eval(u, v).z - f(u, v)).abs();
            assert!(
                miss < 1e-12,
                "the graph wall is exact: {miss:e} at ({u}, {v})"
            );
        }
    }
}

/// The Bézier graph wall of `f` (`s = u`, `t = v`) of degrees `(p, q)`,
/// its `(x, y)` the image under the affine `warp` of `(u, v)`.
fn bezier_wall(
    f: &Poly2,
    p: usize,
    q: usize,
    warp: fn(f64, f64) -> (f64, f64),
) -> NurbsSurface<f64> {
    let b = poly_bernstein(f, p, q);
    let mut control = Vec::new();
    for (i, row) in b.iter().enumerate() {
        for (j, z) in row.iter().enumerate() {
            let (x, y) = warp(i as f64 / p as f64, j as f64 / q as f64);
            control.push(Point3::new(x, y, *z));
        }
    }
    let clamped = |d: usize| {
        let mut k = vec![0.0; d + 1];
        k.extend(vec![1.0; d + 1]);
        KnotVector::clamped(k, d).unwrap()
    };
    NurbsSurface::new(
        clamped(p),
        clamped(q),
        control,
        vec![1.0; (p + 1) * (q + 1)],
    )
    .unwrap()
}

/// The graph wall `(u, v, f)` whose `f` is the quartic `left` in
/// `s = u/k` for `u ≤ k` and `right` in `s = (u − k)/(1 − k)` after, each
/// of degree `q` in `t = v`, C¹ at `k`: degree 4 in `u` with a triple
/// knot at `k`.
fn bent_wall(left: &Poly2, right: &Poly2, k: f64, q: usize) -> NurbsSurface<f64> {
    let (bl, br) = (poly_bernstein(left, 4, q), poly_bernstein(right, 4, q));
    let xs = [0.0, k / 4.0, k / 2.0, 3.0 * k / 4.0];
    let xs_right = [1.0, 2.0, 3.0, 4.0].map(|i| k + i * (1.0 - k) / 4.0);
    let mut control = Vec::new();
    for (x, row) in xs.iter().zip(&bl).chain(xs_right.iter().zip(&br[1..])) {
        for (j, z) in row.iter().enumerate() {
            control.push(Point3::new(*x, j as f64 / q as f64, *z));
        }
    }
    let ku = [0.0, 0.0, 0.0, 0.0, 0.0, k, k, k, 1.0, 1.0, 1.0, 1.0, 1.0];
    let mut kv = vec![0.0; q + 1];
    kv.extend(vec![1.0; q + 1]);
    NurbsSurface::new(
        KnotVector::clamped(ku.to_vec(), 4).unwrap(),
        KnotVector::clamped(kv, q).unwrap(),
        control,
        vec![1.0; 8 * (q + 1)],
    )
    .unwrap()
}

/// A branch `v = c + ψ(u)`, straight for `u ≤ k` and bending by
/// `ψ = β(u − k)²` after, as the pieces of [`bent_wall`]: `v − c − ψ`.
fn bend_line(c: f64, beta: f64, k: f64) -> (Poly2, Poly2, impl Fn(f64, f64) -> f64) {
    let left = poly_lin(-c, 0.0, 1.0);
    let right = poly_comb(
        1.0,
        &left,
        -beta * (1.0 - k) * (1.0 - k),
        &vec![vec![0.0], vec![0.0], vec![1.0]],
    );
    let f = move |u: f64, v: f64| {
        v - c
            - if u <= k {
                0.0
            } else {
                beta * (u - k) * (u - k)
            }
    };
    (left, right, f)
}

/// The wall of the bending branch [`bend_line`], `v − c − ψ`.
fn bend_single(c: f64, beta: f64, k: f64) -> NurbsSurface<f64> {
    let (left, right, f) = bend_line(c, beta, k);
    let wall = bent_wall(&left, &right, k, 1);
    exact_graph(&wall, &f);
    wall
}

/// The wall `a·(a − g)` of two branches `g` apart, `a` the bending
/// branch [`bend_line`]: the wall's slope across each is `g`.
fn bend_pair(c: f64, beta: f64, k: f64, g: f64) -> NurbsSurface<f64> {
    let (left, right, f) = bend_line(c, beta, k);
    let pair = |a: &Poly2| poly_comb(1.0, &poly_mul(a, a), -g, a);
    let wall = bent_wall(&pair(&left), &pair(&right), k, 2);
    exact_graph(&wall, &move |u, v| f(u, v) * (f(u, v) - g));
    wall
}

/// The hyperbola `(v + u/10 − 0.55)² − s²(u − ½)² = c` on a
/// biquadratic wall under `warp`, its asymptotes of slopes `±s` off the
/// line `v = 0.55 − u/10`.
fn hyperbola_wall(c: f64, s: f64, warp: fn(f64, f64) -> (f64, f64)) -> NurbsSurface<f64> {
    let w = poly_lin(-0.55, 0.1, 1.0);
    let d = poly_lin(-0.5, 1.0, 0.0);
    let f = poly_comb(1.0, &poly_mul(&w, &w), -s * s, &poly_mul(&d, &d));
    let f = poly_comb(1.0, &f, -c, &vec![vec![1.0]]);
    bezier_wall(&f, 2, 2, warp)
}

/// The identity chart.
fn plain(u: f64, v: f64) -> (f64, f64) {
    (u, v)
}

/// A chart whose `v` axis lies nearly along its `u` axis.
fn near_degenerate(u: f64, v: f64) -> (f64, f64) {
    (u + 0.98 * v, 0.05 * v)
}

/// The locus's crossings with the chart's sides, which pairs of them
/// its branches join, and each branch's traced path.
struct ChartTruth {
    crossings: Vec<[f64; 2]>,
    pairs: std::collections::BTreeSet<(usize, usize)>,
    paths: std::collections::HashMap<(usize, usize), Vec<[f64; 2]>>,
}

fn chart_dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn chart_grad(f: &dyn Fn([f64; 2]) -> f64, p: [f64; 2]) -> [f64; 2] {
    let h = 1e-7;
    [
        (f([p[0] + h, p[1]]) - f([p[0] - h, p[1]])) / (2.0 * h),
        (f([p[0], p[1] + h]) - f([p[0], p[1] - h])) / (2.0 * h),
    ]
}

/// Newton onto `f = 0` along the gradient.
fn chart_settle(f: &dyn Fn([f64; 2]) -> f64, mut q: [f64; 2]) -> [f64; 2] {
    for _ in 0..8 {
        let g = chart_grad(f, q);
        let s = f(q) / (g[0] * g[0] + g[1] * g[1]);
        q = [q[0] - s * g[0], q[1] - s * g[1]];
    }
    q
}

fn in_chart(p: [f64; 2]) -> bool {
    (0.0..=1.0).contains(&p[0]) && (0.0..=1.0).contains(&p[1])
}

/// The truth tracer from crossing `i`: the crossing it ends at, and its
/// path.
fn chart_trace(
    f: &dyn Fn([f64; 2]) -> f64,
    cs: &[[f64; 2]],
    i: usize,
    s_max: f64,
) -> (usize, Vec<[f64; 2]>) {
    let unit = |g: [f64; 2]| {
        let n = g[0].hypot(g[1]);
        [-g[1] / n, g[0] / n]
    };
    let mut p = cs[i];
    let mut t = unit(chart_grad(f, p));
    if !in_chart([p[0] + 1e-6 * t[0], p[1] + 1e-6 * t[1]]) {
        t = [-t[0], -t[1]];
    }
    let mut path = vec![p];
    let mut s = s_max;
    for _ in 0..5_000_000 {
        let pred = [p[0] + s * t[0], p[1] + s * t[1]];
        let q = chart_settle(f, pred);
        let mut tn = unit(chart_grad(f, q));
        if tn[0] * t[0] + tn[1] * t[1] < 0.0 {
            tn = [-tn[0], -tn[1]];
        }
        let turn = 1.0 - (tn[0] * t[0] + tn[1] * t[1]);
        if (chart_dist(q, pred) > 1e-3 * s || turn > 5e-5 || f(q).abs() > 1e-12) && s > 1e-10 {
            s *= 0.5;
            continue;
        }
        if !in_chart(q) {
            let j = (0..cs.len())
                .filter(|&j| j != i)
                .min_by(|&a, &b| {
                    let d = |c: [f64; 2]| chart_dist(c, q).min(chart_dist(c, p));
                    d(cs[a]).total_cmp(&d(cs[b]))
                })
                .unwrap();
            path.push(cs[j]);
            return (j, path);
        }
        p = q;
        t = tn;
        path.push(p);
        s = (s * 1.5).min(s_max);
    }
    panic!("the truth trace from {:?} runs away", cs[i]);
}

/// The truth of `wall`'s locus against the plane `z = 0`.
fn chart_truth(wall: &NurbsSurface<f64>) -> ChartTruth {
    let f = |p: [f64; 2]| wall.eval(p[0], p[1]).z;
    let side = |k: usize, t: f64| match k {
        0 => [t, 0.0],
        1 => [1.0, t],
        2 => [t, 1.0],
        _ => [0.0, t],
    };
    let n = 40_000;
    let mut crossings: Vec<[f64; 2]> = Vec::new();
    for k in 0..4 {
        let mut prev = f(side(k, 0.0));
        for m in 1..=n {
            let t = f64::from(m) / f64::from(n);
            let cur = f(side(k, t));
            if prev == 0.0 || prev * cur < 0.0 {
                let (mut lo, mut hi) = (f64::from(m - 1) / f64::from(n), t);
                let flo = f(side(k, lo));
                for _ in 0..80 {
                    let mid = 0.5 * (lo + hi);
                    if f(side(k, mid)) * flo > 0.0 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let c = side(k, 0.5 * (lo + hi));
                if !crossings.iter().any(|q| chart_dist(*q, c) < 1e-12) {
                    crossings.push(c);
                }
            }
            prev = cur;
        }
    }
    let mut pairs = std::collections::BTreeSet::new();
    let mut paths = std::collections::HashMap::new();
    for i in 0..crossings.len() {
        let (j, path) = chart_trace(&f, &crossings, i, 1e-4);
        let (j2, _) = chart_trace(&f, &crossings, i, 2.5e-5);
        assert_eq!(
            j, j2,
            "the truth tracer is unstable from {:?}",
            crossings[i]
        );
        let key = (i.min(j), i.max(j));
        pairs.insert(key);
        paths.entry(key).or_insert(path);
    }
    ChartTruth {
        crossings,
        pairs,
        paths,
    }
}

/// The plane `z = 0` and a domain around the unit chart.
fn graph_cut() -> (Surface<f64>, SsiDomain) {
    (
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        },
        SsiDomain {
            center: Point3::new(0.5, 0.5, 0.0),
            half_extent: 3.0,
            extent: 1.0,
            floor_scale: 1.0,
        },
    )
}

/// Asserts every branch of `out` joins two crossings the truth pairs,
/// each truth pair once, and lies along its truth path within 1e-6 in
/// the chart.
fn pairs_as_the_truth(
    at: &str,
    wall: &NurbsSurface<f64>,
    tr: &ChartTruth,
    out: &geom_brep::SsiOutcome,
) {
    let f = |p: [f64; 2]| wall.eval(p[0], p[1]).z;
    let mut got = std::collections::BTreeSet::new();
    for (k, b) in out.branches.iter().enumerate() {
        assert!(
            !matches!(b.end, BranchEnd::Closed),
            "{at}: branch {k} is a loop"
        );
        let pc = b.pcurve_b.as_ref().expect("the wall's pcurve");
        let nearest = |e: geom_core::Point2<f64>| {
            (0..tr.crossings.len())
                .map(|j| (j, chart_dist(tr.crossings[j], [e.x, e.y])))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap()
        };
        let ((i, di), (j, dj)) = (
            nearest(pc.eval(b.params().0)),
            nearest(pc.eval(b.params().1)),
        );
        assert!(
            di <= 1e-6 && dj <= 1e-6,
            "{at}: branch {k} ends off the crossings ({di:e}, {dj:e})"
        );
        let key = (i.min(j), i.max(j));
        assert!(
            tr.pairs.contains(&key),
            "{at}: branch {k} pairs {key:?}; the truth {:?}",
            tr.pairs
        );
        assert!(got.insert(key), "{at}: branch {k} repeats {key:?}");
        let path = &tr.paths[&key];
        let seg = |p: [f64; 2], a: [f64; 2], b: [f64; 2]| {
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = d[0] * d[0] + d[1] * d[1];
            let t = if l > 0.0 {
                (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l).clamp(0.0, 1.0)
            } else {
                0.0
            };
            chart_dist(p, [a[0] + t * d[0], a[1] + t * d[1]])
        };
        for m in 0..=400 {
            let t = b.params().0 + (b.params().1 - b.params().0) * f64::from(m) / 400.0;
            let e = pc.eval(t);
            let q = chart_settle(&f, [e.x, e.y]);
            let off = path
                .windows(2)
                .map(|w| seg(q, w[0], w[1]))
                .fold(f64::INFINITY, f64::min);
            assert!(
                off <= 1e-6,
                "{at}: branch {k} strays {off:e} from its truth path"
            );
        }
    }
    assert_eq!(got, tr.pairs, "{at}: every truth pair once");
}

/// **A branch straight and then bending certifies.** The locus
/// `v = 0.3 + ψ(u)`, straight for `u ≤ ½` and bending down by `8(u − ½)²`
/// after, out through the bottom side. At a state on the straight part
/// every rung but the domain's diagonal is unbounded, and a step of it
/// would land past where the branch bends away; the step is kept only
/// where its predicted state lies on the locus, so the march follows the
/// bend to its exit at the bottom, and the branch pairs its crossings as
/// the truth does. Every ε.
#[test]
fn a_branch_straight_then_bending_certifies() {
    let at = format!("ε {:e}", band().zero());
    let wall = bend_single(0.3, -8.0, 0.5);
    let tr = chart_truth(&wall);
    assert_eq!(tr.crossings.len(), 2, "{at}: the left side and the bottom");
    let (plane, dom) = graph_cut();
    let out =
        ssi::plane_nurbs_ssi(&plane, &wall, dom, band()).unwrap_or_else(|e| panic!("{at}: {e}"));
    pairs_as_the_truth(&at, &wall, &tr, &out);
}

/// The flat wall `z = α·x` over `y ∈ [0, ½]`, its chart bunched in `s`
/// about the locus and its chart path bent:
/// `x = X·[(s − ½) − κh(s − ½)² − μh]`, `h = 4t(1 − t)`, biquadratic.
/// The plane `z = 0` cuts it in the straight line `x = z = 0`, whose
/// chart path is the parabola `s − ½ − κh(s − ½)² = μh`.
fn bent_path_flat_wall(alpha: f64, width: f64, kappa: f64, mu: f64) -> NurbsSurface<f64> {
    // Bernstein coefficients: `s − ½` and `(s − ½)²` in `s`, `4t(1 − t)`
    // in `t`.
    let lin = [-0.5, 0.0, 0.5];
    let square = [0.25, -0.25, 0.25];
    let hump = [0.0, 2.0, 0.0];
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let mut control = Vec::with_capacity(9);
    for i in 0..3 {
        for (j, h) in hump.iter().enumerate() {
            let x = width * (lin[i] - kappa * square[i] * h - mu * h);
            control.push(Point3::new(x, 0.25 * j as f64, alpha * x));
        }
    }
    NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap()
}

/// **A flat wall whose chart path bends answers as the plane it is,
/// marched.** [`bent_path_flat_wall`] at `α` 1e-6, `X` 1 cm, `κ` 0.8 and
/// `μ` 0.2, cut by `z = 0`. The chart path bends, so the Hermite cubic
/// misses the locus in the chart and the branch is marched, its
/// transversality decided at every state. The wall is flat, so each
/// state's arm is the extent, and the march answers the line; a
/// parameter line's own radius, about 9 mm here, would put `sin θ` times
/// it inside the band at ε 1e-9, where the chart's reading refuses. One
/// branch on the line at ε 1e-12. At 1e-6 the angle is itself inside the
/// band, and at 1e-9 the slope across the `v = 0` side is: the wall's
/// `v` direction runs along `y`, in the plane, and the strip's
/// derivative box reads that slope's margin exactly, `8e-9 m`, so the
/// side refuses as possibly tangent
/// (`work/ssi/a-tighter-strip-box-refuses-a-side-the-roots-decided.md`).
/// (`μ` 0.1 refuses on limb 3 at ε 1e-12:
/// `work/ssi/ssi-limb-three-refuses-a-bent-chart-path-line-at-eps-1e-12.md`.)
#[test]
fn a_flat_wall_whose_chart_path_bends_answers_as_the_plane_it_is() {
    let eps = band().zero();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let dom = SsiDomain {
        center: Point3::new(0.0, 0.0, 0.0),
        half_extent: 1.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    let alpha = 1e-6;
    let mu = 0.2;
    {
        let at = format!("μ {mu} at ε {eps:e}");
        let wall = bent_path_flat_wall(alpha, 0.01, 0.8, mu);
        let out = match ssi::plane_nurbs_ssi(&plane, &wall, dom, band()) {
            Ok(out) => out,
            Err(e) if eps >= 1e-6 => {
                vacuity::stood_down(&at, &format!("α is inside the band: {e}"));
                return;
            }
            // The side's slope margin, read exactly at `8e-9`, lies in
            // `(1e-9, 1e-8)`: the refusal names the `v = 0` side and that
            // margin, and any other refusal is red.
            Err(SsiError::BoundaryTangent {
                side:
                    ChartSide {
                        fixed: ChartAxis::V,
                        end: ChartEnd::Low,
                    },
                verdict: ssi::BandVerdict::Undecided(cause),
            }) if eps >= 1e-9 => {
                let geom_core::ErrorTextReading::Value(m) =
                    cause.margin.diagnostic_f64_for_error_text()
                else {
                    panic!("{at}: the side's margin was not read: {cause:?}");
                };
                assert!(
                    (1e-9..1e-8).contains(&m) && (m - 8e-9).abs() <= 1e-14,
                    "{at}: the v = 0 side's slope margin {m:e}, expected 8e-9 inside the band"
                );
                vacuity::stood_down(&at, "the slope across the v = 0 side is inside the band");
                return;
            }
            // At ε 1e-12 the 1×2 trace's carrier meets limb 3's one-arc
            // proof short of its end, as the ℝ⁴ trace's did at μ 0.1
            // (`work/ssi/ssi-limb-three-refuses-a-bent-chart-path-line-at-eps-1e-12.md`).
            // The ℝ⁴ trace read one branch here, from the v = 0 side to
            // the v = 1, within its certified sup of the line.
            Err(SsiError::TubeNotOneArc {
                cause: geom_brep::ssi::certify::OneArcRefusal::Short,
                ..
            }) if eps < 1e-9 => {
                vacuity::stood_down(&at, "limb 3's one-arc proof falls short of the end");
                return;
            }
            Err(e) => panic!("{at}: expected the line, got {e}"),
        };
        let [b] = out.branches.as_slice() else {
            panic!("{at}: expected one branch, got {}", out.branches.len());
        };
        let BranchEnd::Rim { from, to } = b.end else {
            panic!("{at}: the branch ends at its crossings, got {:?}", b.end);
        };
        assert!(
            from.side.fixed == ChartAxis::V
                && to.side.fixed == ChartAxis::V
                && from.side != to.side,
            "{at}: from the v = 0 side to the v = 1: {from:?} → {to:?}"
        );
        let sup = b.certificate().hull_sup;
        for k in 0..=200 {
            let x = b
                .carrier()
                .eval(b.params().0 + (b.params().1 - b.params().0) * f64::from(k) / 200.0);
            assert!(
                x.z.abs() <= sup && x.x.abs() <= 2.0 * sup / alpha,
                "{at}: the carrier at {x:?} is off the line x = z = 0 (sup {sup:e})"
            );
        }
    }
}

/// **The near-degenerate hyperbola answers at ε 1e-6, its tube levered
/// by the extent.** [`hyperbola_wall`] at `c = 1e-4` on the
/// near-degenerate chart, whose wall curves with a radius of about
/// 2.2 mm. Limb 3's clearance there is enclosure slack over the widest
/// rung (about 1e-4, where the sine on the locus is about 0.4); levered
/// by the extent it clears the band, and both branches certify paired as
/// the truth pairs them. The tube has always been levered by the extent
/// on this lane, so the row guards the region rule against a tube
/// levered by the wall's curvature radius, which puts that slack inside
/// the band; it witnesses no change. Run at its own band.
#[test]
fn the_near_degenerate_hyperbola_answers_at_a_coarse_eps() {
    let b = band_at(1e-6);
    let (plane, dom) = graph_cut();
    let at = "c = 1e-4 on the near-degenerate chart at ε 1e-6";
    let wall = hyperbola_wall(1e-4, 0.5, near_degenerate);
    let tr = chart_truth(&wall);
    assert_eq!(tr.crossings.len(), 4, "{at}: two branches' crossings");
    let out = ssi::plane_nurbs_ssi(&plane, &wall, dom, b).unwrap_or_else(|e| panic!("{at}: {e:?}"));
    pairs_as_the_truth(at, &wall, &tr, &out);
}

/// **A hyperbola along its asymptote pairs its branches right.** The
/// locus `(v + u/10 − 0.55)² − (u − ½)²/4 = c` on a biquadratic wall, at
/// `c = ±1e-4`: two branches within 0.02 of each other at the waist,
/// each running along its asymptote, so a march that kept steps the
/// jet allowed there would settle on the other branch. Each step is kept
/// only where its predicted state lies on the locus, and both branches
/// certify paired as the truth pairs them, on the plain chart and on one
/// whose `v` axis lies nearly along its `u` axis, at every ε, but one:
/// at ε 1e-6 on the near-degenerate chart at `c = −1e-4` the march's step
/// falls in the band at the vertex, whose radius in the chart is about
/// the band's width, and the refusal is the step's, carrying the
/// Hermite's: its lever the bend, its tolerance the one below which the
/// step clears the band, and no length.
#[test]
fn a_hyperbola_along_its_asymptote_pairs_its_branches_right() {
    use geom_brep::recourse::Reading;
    let (plane, dom) = graph_cut();
    for c in [1e-4, -1e-4] {
        for (chart, warp) in [
            ("plain", plain as fn(f64, f64) -> (f64, f64)),
            ("near-degenerate", near_degenerate),
        ] {
            let at = format!("c = {c:e} on the {chart} chart at ε {:e}", band().zero());
            let wall = hyperbola_wall(c, 0.5, warp);
            let tr = chart_truth(&wall);
            assert_eq!(tr.crossings.len(), 4, "{at}: two branches' crossings");
            let r = ssi::plane_nurbs_ssi(&plane, &wall, dom, band());
            if c < 0.0 && chart == "near-degenerate" && eps() == 1e-6 {
                let Err(ref e @ SsiError::MarchStepInBand { .. }) = r else {
                    panic!("{at}: expected the march's step in the band, got {r:?}");
                };
                let shown = e.render(Reading::Build);
                assert!(
                    shown.contains("bends less sharply")
                        && shown.contains("if this bend is intended, tighten the tolerance below")
                        && !shown.contains("longer")
                        && !shown.contains("m long"),
                    "{at}: the step's levers, no length: {shown}"
                );
                continue;
            }
            let out = r.unwrap_or_else(|e| panic!("{at}: {e:?}"));
            pairs_as_the_truth(&at, &wall, &tr, &out);
        }
    }
}

/// Whether `r` refuses with the near-tangent lever: the surfaces cross
/// at a clearer angle.
fn near_tangent(r: &Result<geom_brep::SsiOutcome, SsiError>) -> bool {
    r.as_ref().is_err_and(|e| {
        e.ending(geom_brep::recourse::Reading::Build)
            .contains("move the geometry so the surfaces cross at a clearer angle")
    })
}

/// **A sliver the march could step through refuses as near tangent.** At
/// ε 1e-6, walls lying within ε of the plane between two branches:
/// - the hyperbola of [`hyperbola_wall`] with asymptotes of slope ±⅕, at
///   waists `c = ±1e-7` and `3e-8`, its two branches meeting the plane's
///   band at the saddle, on the plain chart and the near-degenerate one;
/// - pairs `a·(a − g)`, `a = v − ½ − ψ`, `g = 1e-3`, whose residual midway
///   is `g²/4 = 2.5e-7`, straight to the knot at ¾ and bending by
///   `β(u − ¾)²`, `β = 1, 3, −3`.
///
/// A step's predicted state can land anywhere in the sliver with a
/// residual within ε, so the march can step from one branch to the
/// other. Each refuses with the transversality decision's lever, the
/// clearer angle, as main refused them on limb 3's tube, or, where a tube
/// is narrow enough to be a graph, with its box's count, both branches
/// within it: whether the
/// sample on the other branch reaches the certificate, or a midpoint
/// across the sliver does not settle and the decision at the gap's
/// chord midpoint reads the surfaces tangent there. Run at its own band.
#[test]
fn a_sliver_the_march_could_step_through_refuses_as_near_tangent() {
    // Pinned red since ONEROUND's PR 11605's settle: the pair β = 3, g = 1e-3
    // escalates on its uniqueness tube's straddle, not as the march's step in
    // the band
    // (`work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`).
    test_utils::pinned_red::row(
        eps(),
        &test_utils::pinned_red::every_row(),
        "a sliver the march could step through refuses as near tangent",
        &[
            "pair β = 3, g = 1e-3",
            "got Err(CertificateEscalated { limb: Tube",
        ],
        a_sliver_the_march_could_step_through_refuses_as_near_tangent_row,
    );
}

/// The row [`a_sliver_the_march_could_step_through_refuses_as_near_tangent`] runs, under its pin.
fn a_sliver_the_march_could_step_through_refuses_as_near_tangent_row() {
    let b = band_at(1e-6);
    let (plane, dom) = graph_cut();
    let mut walls: Vec<(String, NurbsSurface<f64>)> = Vec::new();
    for c in [1e-7, -1e-7, 3e-8] {
        for (chart, warp) in [
            ("plain", plain as fn(f64, f64) -> (f64, f64)),
            ("near-degenerate", near_degenerate),
        ] {
            walls.push((
                format!("hyperbola c = {c:e} on the {chart} chart"),
                hyperbola_wall(c, 0.2, warp),
            ));
        }
    }
    for beta in [1.0, 3.0, -3.0] {
        walls.push((
            format!("pair β = {beta}, g = 1e-3"),
            bend_pair(0.5, beta, 0.75, 1e-3),
        ));
    }
    for (what, wall) in &walls {
        let r = ssi::plane_nurbs_ssi(&plane, wall, dom, b);
        // The pairs bending by β = ±3: on the 1×2 trace the march from a
        // crossing keeps its own branch until the two converge past the
        // knot, where its step falls in the band, so the march's refusal
        // stands, the step's, carrying the Hermite's tube refused near
        // tangent (C3). (The plane's ℝ⁴ trace stepped onto the twin and
        // refused on the tube itself, `TubeStraddles`.)
        let step_over_tube = matches!(
            &r,
            Err(SsiError::MarchStepInBand { limb, .. })
                if matches!(**limb, SsiError::TubeStraddles { .. })
        );
        let bends_three = what == "pair β = 3, g = 1e-3" || what == "pair β = -3, g = 1e-3";
        if bends_three {
            assert!(
                step_over_tube,
                "{what}: the march's step in the band over the tube refused, got {r:?}"
            );
        } else {
            let two_in_a_box = matches!(
                &r,
                Err(SsiError::TubeNotOneArc {
                    cause: geom_brep::ssi::certify::OneArcRefusal::Count { solutions: 4 },
                    ..
                })
            );
            assert!(
                near_tangent(&r) || two_in_a_box,
                "{what}: the near-tangent lever, got {r:?}"
            );
        }
    }
}

/// **A pair bending late refuses on the tube once, without refining
/// toward the wall.** Two branches `a = v − ½ − ψ` and `a = g`,
/// `g = 1e-2`, straight to the knot at ¾ and bending by `β(u − ¾)²`
/// after, `β = −3, 1`, at ε 1e-6: the march on the straight part can keep
/// a step landing on the other branch, and its carrier, across the two,
/// fails limbs 1 and 2 at a margin halving does not lower. Refinement
/// asks limb 3 once where the refused residual stops falling, and the
/// tube escalates — its enclosure across both branches holds zero, which
/// proves no sliver and no transversality — where refining on would add
/// three samples a round to the step wall.
/// Run at its own band.
#[test]
fn a_pair_bending_late_refuses_on_limb_3_without_refining_to_the_wall() {
    let b = band_at(1e-6);
    let (plane, dom) = graph_cut();
    for beta in [-3.0, 1.0] {
        let at = format!("β = {beta}");
        let r = ssi::plane_nurbs_ssi(&plane, &bend_pair(0.5, beta, 0.75, 1e-2), dom, b);
        assert!(
            r.as_ref().is_err_and(SsiError::tube_enclosure_undecided) && near_tangent(&r),
            "{at}: limb 3's escalation on its enclosure, the clearer angle, got {r:?}: {}",
            r.as_ref()
                .err()
                .map(|e| e.ending(geom_brep::recourse::Reading::Build))
                .unwrap_or_default()
        );
    }
}

/// **The uncertified door refines as far as limbs 1 and 2 locate a
/// refusal**, and returns its last refused triple. The late-bend pair of
/// [`bend_pair`] 1e-3 apart, `β = −3`, traced through `(0.1, 0.5)` at a
/// march tolerance and band of 1e-9: the triple holds 183 control
/// points, limbs 1 and 2 pass it, and limb 3's tube enclosure straddles
/// zero, which escalates.
/// Pinned red since SECT's PR 11224 at its own merge, the fit's count other than the row's: `work/sect/five-ssi-fit-rows-read-other-counts-at-their-own-merge-pr-11224.md`.
#[test]
fn the_uncertified_door_refines_until_limbs_1_and_2_pass() {
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "the_uncertified_door_refines_until_limbs_1_and_2_pass",
        &["refined until limbs 1 and 2 pass", "left: 284"],
        the_uncertified_door_refines_until_limbs_1_and_2_pass_row,
    );
}

fn the_uncertified_door_refines_until_limbs_1_and_2_pass_row() {
    let (plane, dom) = graph_cut();
    let wall = bend_pair(0.5, -3.0, 0.75, 1e-3);
    let (carrier, _, pb) =
        ssi::trace_plane_nurbs_uncertified(&plane, &wall, (0.1, 0.5), dom, 1e-9, band_at(1e-9))
            .unwrap_or_else(|e| panic!("the uncertified trace: {e}"));
    assert_eq!(
        carrier.control().len(),
        183,
        "refined until limbs 1 and 2 pass"
    );
    let again = ssi::certify_rung3(
        &carrier,
        Some(&pb),
        &SsiOperand::Analytic(&plane),
        &SsiOperand::nurbs(&wall).expect("the wall's chart speeds mint"),
        dom.extent,
        band_at(1e-9),
    );
    assert!(
        again
            .as_ref()
            .is_err_and(SsiError::tube_enclosure_undecided),
        "limbs 1 and 2 pass the returned triple and limb 3's tube straddles: {again:?}"
    );
}

/// The plane × cubic wall pair moved by `d` along `y` and `z`.
fn moved_plane_wall(d: f64) -> (Surface<f64>, NurbsSurface<f64>) {
    let wall =
        wall_from_cols(certifiable_cols()).map_points(|p| Point3::new(p.x, p.y + d, p.z + d));
    let Surface::Plane { frame } = cutting_plane() else {
        unreachable!("the cutting plane is a plane")
    };
    let o = frame.origin();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(o.x, o.y + d, o.z + d),
            frame.axis(),
            frame.u_ref(),
        ),
    };
    (plane, wall)
}

/// **The carrier lies where the moved pair crosses**: at a tenth, a half
/// and nine tenths of its span, on the plane (its residual) and on the
/// wall (its foot's distance) within 2ε.
fn on_the_moved_pair(carrier: &Curve3<f64>, span: (f64, f64), d: f64, eps: f64, at: &str) {
    let (p, w) = moved_plane_wall(d);
    for t in [0.1, 0.5, 0.9] {
        let q = carrier.eval(span.0 + (span.1 - span.0) * t);
        let on_plane = geom_brep::implicit_residual(&p, q).abs();
        let on_wall = w.project(q).best.expect("the foot on the wall").distance;
        assert!(
            on_plane <= 2.0 * eps && on_wall <= 2.0 * eps,
            "{at}: the carrier is written back where the pair crosses, {on_plane:e} m off the \
             plane and {on_wall:e} m off the wall at {q:?}"
        );
    }
}

/// The seven in-box rows: the plane × cubic wall pair moved by `d` along
/// `y` and `z`, at the far rows' ε and distances
/// (`crate::shared::tol::FAR_ROWS`). Read in world coordinates both
/// plane × wall doors certify these seven too, as they do a plane grazing
/// the wall
/// ([`a_plane_grazing_a_far_wall_certifies_read_about_its_own_point`]) and
/// one across the far folded strip (`implicit_chart_section.rs`): no
/// plane × wall row in the session box is red under
/// `SSI_MARCH_MUTANT=world-coordinates`, and wall × wall ones are
/// (`nurbs_nurbs_section.rs`).
const SEVEN_ROWS: [(f64, f64); 7] = crate::shared::tol::FAR_ROWS;

/// **The seven in-box rows certify, read about a point of their own**
/// ([`SEVEN_ROWS`]). Its door reads the pair about an anchor of their own,
/// so each certifies, and its carrier is written back where the moved
/// pair crosses.
#[test]
fn the_seven_in_box_rows_near_the_least_eps_certify_read_about_their_own_point() {
    for (eps, d) in SEVEN_ROWS {
        let (p, w) = moved_plane_wall(d);
        let dom = SsiDomain {
            center: Point3::new(0.5, d, 0.4 + d),
            ..wall_domain()
        };
        let out = ssi::plane_nurbs_ssi(&p, &w, dom, band_at(eps))
            .unwrap_or_else(|e| panic!("ε {eps:e} at {d} m: expected certified, got {e:?}"));
        assert_eq!(out.branches.len(), 1, "ε {eps:e} at {d} m");
        let b = &out.branches[0];
        on_the_moved_pair(
            b.carrier(),
            b.params(),
            d,
            eps,
            &format!("ε {eps:e} at {d} m"),
        );
    }
}

/// **The seven rows read whole through `pair_section`'s spline ×
/// implicit door certify, written back where the pair is**
/// ([`SEVEN_ROWS`]). The door reads the pose about the pair's own point
/// (its classification, the boundary pass, the sweep, the whole reading
/// and each arc's cells) and writes the section back exactly: each row
/// lists one carried open arc, its carrier where the moved pair crosses.
#[test]
fn the_seven_rows_read_whole_through_pair_section_certify_where_the_pair_is() {
    use geom_brep::{ClassCarrier, Components, ExtentBall, SectionRead, SsiLane};
    for (eps, d) in SEVEN_ROWS {
        let (p, w) = moved_plane_wall(d);
        let s = Surface::Nurbs(std::sync::Arc::new(w));
        let ball = ExtentBall::fixture(Point3::new(0.5, d + 0.15, 0.4 + d), 2.0);
        let band = band_at(eps);
        let read = geom_brep::pair_section(&p, &s, Some(ball), Some(SsiLane::marched()), band)
            .unwrap_or_else(|e| panic!("ε {eps:e} at {d} m: the pair is classified, got {e:?}"));
        let SectionRead::Built(section) = read else {
            panic!("ε {eps:e} at {d} m: the spline × implicit arm builds the section")
        };
        let whole = section
            .read_whole(Some(SsiLane::marched()), band)
            .unwrap_or_else(|e| panic!("ε {eps:e} at {d} m: read whole, got {e:?}"));
        let Components::Counted(listed) = whole.components() else {
            panic!("ε {eps:e} at {d} m: the whole reading lists its components")
        };
        assert_eq!(listed.len(), 1, "ε {eps:e} at {d} m: one arc");
        let ClassCarrier::Fitted(fitted) = &listed[0].carrier else {
            panic!(
                "ε {eps:e} at {d} m: the arc is fitted: {:?}",
                listed[0].carrier
            )
        };
        let carried = fitted
            .as_ref()
            .as_ref()
            .unwrap_or_else(|e| panic!("ε {eps:e} at {d} m: the arc is carried, got {e:?}"));
        let carrier = carried.carrier().clone();
        on_the_moved_pair(
            &carrier,
            carried.span(),
            d,
            eps,
            &format!("ε {eps:e} at {d} m"),
        );
    }
}

/// **A plane grazing a far wall certifies, read about the pair's own
/// point.** A plane tilted toward the wall's own normal, `(−0.3, 1, 0.1)`,
/// through the wall's middle, with the pair moved by `(0, d, d)` at the
/// least ε at 900 m and `2e-12` at 990 m
/// (`crate::shared::tol::ADMITTED_EPS`): re-posed, each
/// certifies one branch whose carrier lies on both moved surfaces within
/// 2ε. They certify read in world coordinates too, so this row holds the
/// answer and not the re-posing.
#[test]
fn a_plane_grazing_a_far_wall_certifies_read_about_its_own_point() {
    let n = Vec3::new(-0.3, 1.0, 0.1);
    let n = n / n.norm();
    let a = Vec3::new(1.0, 0.0, 0.0);
    let u = (a - n * a.dot(n)) / (a - n * a.dot(n)).norm();
    let [least, above] = crate::shared::tol::ADMITTED_EPS;
    for (eps, d) in [(least, 900.0), (above, 990.0)] {
        let at = format!("ε {eps:e} at {d} m");
        let off = Vec3::new(0.0, d, d);
        let wall = wall_from_cols(certifiable_cols()).map_points(|p| p + off);
        let mid = Surface::Nurbs(std::sync::Arc::new(wall.clone())).eval(0.5, 0.5);
        let plane = Surface::Plane {
            frame: geom::Frame::new(mid, n, u),
        };
        let dom = SsiDomain {
            center: mid,
            ..wall_domain()
        };
        let out = ssi::plane_nurbs_ssi(&plane, &wall, dom, band_at(eps))
            .unwrap_or_else(|e| panic!("{at}: expected certified, got {e:?}"));
        assert_eq!(out.branches.len(), 1, "{at}");
        let b = &out.branches[0];
        for t in [0.1, 0.5, 0.9] {
            let q = b
                .carrier()
                .eval(b.params().0 + (b.params().1 - b.params().0) * t);
            let on_plane = geom_brep::implicit_residual(&plane, q).abs();
            let on_wall = wall.project(q).best.expect("the foot").distance;
            assert!(
                on_plane <= 2.0 * eps && on_wall <= 2.0 * eps,
                "{at}: {on_plane:e} m off the plane, {on_wall:e} m off the wall"
            );
        }
    }
}
