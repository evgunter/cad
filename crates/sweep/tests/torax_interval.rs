//! **VERBS-TORAX, interval lane**: the axial door's TORUS arm
//! instantiated at the certified scalar.
//!
//! `sf2b_interval_probe` carries the axial door's other four fixtures
//! and states the law this file exists to keep: *every new decide site
//! the unit added executes at the scalar that can escalate rather than
//! at the one that cannot*. No fixture in that file hollows a torus, so
//! none of them instantiates this unit's arm — and its rows are inside
//! the spec's bit-identity block, so the arm's interval coverage is
//! added HERE rather than by moving them.
//!
//! **What this row reaches, and what it cannot.** The torus arm's two
//! new `decide` sites are `topo::OffsetAxialRead::SeamMeridian` and
//! `topo::OffsetAxialRead::PoleCentre`:
//!
//! - `topo::OffsetAxialRead::SeamMeridian` is on the only path a full revolve's
//!   torus wall has. `mint_carrier` has no other arm for a torus chart's
//!   single seam — without it the barrel refuses `TogetherAxialEdge`
//!   ("a seam whose carrier and chart are not one of the closed-form
//!   pairs"), which is how the arm was found to be needed at all — so a
//!   hollow that SUCCEEDS is a proof the site executed. This row is
//!   that hollow, at `T = Interval`.
//! - `topo::OffsetAxialRead::PoleCentre` is **not instantiable from a torus at
//!   any scalar**, and that is geometry rather than a fixture gap: it
//!   fires only where a single profile constraint at an axis pole is a
//!   CIRCLE, and a ring torus's meridian stands `R − r > 0` clear of the
//!   axis, so no vertex is ever both on a torus face and at `ρ = 0`.
//!   Reaching it needs a SPHERE whose own pole is a vertex, which is a
//!   sphere-side fixture and not this unit's to plant. The module docs
//!   in `offset_axial` list it among the arms written for correctness
//!   and unreached by any fixture; this file is where that claim is
//!   restated at the scalar it matters for.
//!
//! The comparison is the corner's own closed form as an ENCLOSURE
//! claim, not a volume: a torus wall's volume of revolution is not a
//! shorter statement than the corner it is here to check.
//!
//! **VERBS-RIMCAP's sites live here too**, under the same law: the
//! sphere lune row executes the meridian-pair arm and the off-axis rim
//! mint at the certified scalar, and the klein elbow row executes the
//! carried-datum arm on its way to the carrier mint's refusal — each
//! new `decide` site of that unit reached where escalation is real.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::test_support::RawEnds as _;
use geom_core::tolerance::DEFAULT_EPS;
use geom_core::{ErrorTextReading, Interval, Real, Tol};
use profile::{Profile, ProfileLoop, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve};
use test_utils::vacuity::stood_down;
use topo::{Body, ShellError, ValidationError};

use crate::common::charts::hollow_moves;
use crate::common::interval::{iv, p2, v2};
use crate::common::torus_walls::disc_cut_volume;
use sweep::test_support::finished;

/// The tour's own wall thickness, the one `torax_axial` hollows by.
const T: f64 = 1.0 / 128.0;

fn revolved(lp: ProfileLoop<Interval>, turn: Revolution<Interval>) -> Body<Interval> {
    let profile = Profile::new(SketchPlane::<Interval>::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("the meridian validates");
    revolve(
        &profile,
        RevolveAxis {
            origin: p2(0.0, 0.0),
            dir: v2(0.0, 1.0),
        },
        turn,
        Tol::witness(),
    )
    .expect("the meridian revolves")
    .body
    .into_body()
}

/// **The torus barrel at `T = Interval`** — `torax_axial`'s own first
/// fixture, built from the same dyadic numbers.
///
/// `R = 6/64`, `r = 5/64`, `h_c = 4/64`: a 3-4-5 at each junction, so
/// the operand's own residuals are exact and the only width in the
/// answer is the door's.
///
/// The wall moves the minor radius OUT to `r + T = 11/128` about the
/// UNMOVED tube centre `(12/128, 8/128)`. Each moved cap station stands
/// `7/128` from `h_c`, the circle's half-chord there is
/// `√(11² − 7²)/128 = 6√2/128`, and the root a small offset keeps is
/// the inner one:
///
/// ```text
/// ρ = (12 − 6√2)/128 = 3(2 − √2)/64     h ∈ {1/128, 15/128}
/// ```
///
/// Both stations are checked as enclosures that CONTAIN that number and
/// stay tight — containment alone gets easier as an enclosure degrades,
/// so a width bound goes with it, the `sf2b_interval_probe` rule.
/// MEASURED at this head: `ρ ∈ [0.02745873926376053,
/// 0.027458739263761793]`, width `1.26e-15` m, at both junctions; the
/// stations `h = 1/128` and `h = 15/128` come back with width EXACTLY
/// zero, which is what a dyadic cap offset should give. The bound is
/// `1e-9`, six decades of headroom, so it reds on a real widening and
/// not on a last-place wobble.
///
/// **Per band, honestly** (the issue-1356 practice). At ε = 1e-12 the
/// hollow does not build: its tier-3 pass cannot decide ONE sliver
/// dihedral — the margin's enclosure is `[0, ~1.2e-12]` against a
/// `1e-12` band — and the certified scalar escalates rather than
/// answers, which is exactly the law this file's header states. So the
/// row takes the band it is run at: where the hollow builds, the
/// corners are checked as enclosures; where it escalates, the
/// escalation's exact shape is pinned (one error, that class, that
/// predicate, the band the run committed to, a margin inside the
/// escalation band — a REAL widening clears `escalate` and reds here)
/// and the corner claims are stood down BY NAME. MEASURED at this
/// head: green at ε ∈ {1e-6, 1e-9}; at 1e-12 `EdgeKey(17v1)`,
/// `geom_brep::WedgeRead::SecondOrder`, enclosure `[0, 1.1625e-12]`.
#[test]
fn interval_the_torus_barrel_hollows_and_encloses_its_corners() {
    let tol = Tol::witness();
    // NOT `common::torus_walls::torus_barrel`: its `Interval` twin, the bulge enclosed.
    let c = p2(6.0 / 64.0, 1.0 / 16.0);
    let (lo, hi) = (p2(3.0 / 64.0, 0.0), p2(3.0 / 64.0, 8.0 / 64.0));
    let (u, v) = (lo - c, hi - c);
    let bulge = (u.perp_dot(v).atan2(u.dot(v)) / iv(4.0)).tan();
    let body = revolved(
        bulge_loop(vec![
            (p2(0.0, 0.0), iv(0.0)),
            (lo, bulge),
            (hi, iv(0.0)),
            (p2(0.0, 8.0 / 64.0), iv(0.0)),
        ]),
        Revolution::Full,
    );
    assert!(
        body.described_surfaces()
            .any(|(_, s)| matches!(s, Surface::Torus { .. })),
        "the barrel's wall is a torus at this scalar too"
    );

    let hollow = match topo::shell(
        &finished("the operand", body.clone(), tol),
        iv(T),
        tol,
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(hollow) => hollow.body,
        Err(ShellError::NotValid { findings: errors }) if tol.eps() < DEFAULT_EPS => {
            let [ValidationError::SliverDihedral { edge, check, cause }] = errors.as_slice() else {
                panic!(
                    "at ε = {:e} the hollow refused with something other than ONE sliver \
                     dihedral: {errors:?}",
                    tol.eps()
                );
            };
            assert_eq!(
                cause.predicate,
                Some(geom_brep::WedgeRead::SecondOrder.erased()),
                "the escalation at {edge:?} is not the dihedral classifier's own"
            );
            assert_eq!(
                *check,
                topo::WedgeCheck::SecondOrder,
                "the escalation at {edge:?} names another decision"
            );
            assert_eq!(
                cause.band.zero(),
                tol.eps(),
                "the band is the run's own ε, not a number the fixture carries"
            );
            let ErrorTextReading::Enclosure { lo, hi } =
                cause.margin.diagnostic_f64_for_error_text()
            else {
                panic!(
                    "the sliver margin at {edge:?} is not an enclosure: {:?}",
                    cause.margin
                );
            };
            assert!(
                lo <= cause.band.zero() && hi >= cause.band.zero() && hi < cause.band.escalate(),
                "the margin [{lo:e}, {hi:e}] at {edge:?} is not an in-band escalation against \
                 zero {:e} / escalate {:e} — a real widening would clear the escalation \
                 threshold, and this row must red on that",
                cause.band.zero(),
                cause.band.escalate()
            );
            stood_down(
                &format!("the torus barrel's interval hollow, eps = {:e}", tol.eps()),
                "the hollow escalated on one sliver dihedral before any corner was \
                 reachable, so THIS RUN ASSERTS NEITHER the two-shell count NOR the corner \
                 enclosures — only that the escalation is the certified scalar's honest \
                 one, at the run's own band, on a margin inside the escalation band",
            );
            return;
        }
        Err(e) => panic!("the torus barrel hollows at the certified scalar: {e:?}"),
    };
    assert_eq!(
        topo::validate_geometric(&hollow, tol),
        Ok(()),
        "the torus barrel's interval hollow: tier 3"
    );
    assert_eq!(hollow.shells().count(), 2, "outer + cavity");

    let rho = 3.0 * (2.0 - 2.0f64.sqrt()) / 64.0;
    encloses_corner(&hollow, rho, 1.0 / 128.0, "the barrel's base junction");
    encloses_corner(&hollow, rho, 15.0 / 128.0, "the barrel's mouth junction");
}

/// Some vertex of `body` encloses `(ρ, h)`, and its enclosure is tight.
///
/// The width bound is `1e-9` m ABSOLUTE on a body whose radii are
/// ~5e-2 m: the same shape of claim `sf2b_interval_probe::contains`
/// makes about a volume, written against a length here because a
/// station of `1/128` is a legitimate answer and a relative bound on it
/// would be a bound on a different quantity at each corner.
fn encloses_corner(body: &Body<Interval>, rho: f64, h: f64, what: &str) {
    let mut best: Option<(f64, f64, f64, f64, f64)> = None;
    for (_, p) in body.vertex_points() {
        let r = (p.x * p.x + p.z * p.z).sqrt();
        let (rlo, rhi, hlo, hhi) = (r.lo(), r.hi(), p.y.lo(), p.y.hi());
        if rlo <= rho && rho <= rhi && hlo <= h && h <= hhi {
            println!(
                "[torax-interval] {what}: ρ ∈ [{rlo}, {rhi}] (width {}), h ∈ [{hlo}, {hhi}] \
                 (width {})",
                rhi - rlo,
                hhi - hlo
            );
            assert!(
                rhi - rlo <= 1e-9 && hhi - hlo <= 1e-9,
                "{what}: the enclosure must stay TIGHT — ρ width {}, h width {}",
                rhi - rlo,
                hhi - hlo
            );
            return;
        }
        let miss = (rlo - rho).abs().min((rhi - rho).abs()) + (hlo - h).abs().min((hhi - h).abs());
        if best.is_none_or(|b| miss < b.0) {
            best = Some((miss, rlo, rhi, hlo, hhi));
        }
    }
    panic!(
        "{what}: no vertex encloses the closed form (ρ, h) = ({rho}, {h}); the nearest \
         was {best:?}"
    );
}

/// **The sphere lune's rim at `T = Interval`** — VERBS-RIMCAP's new
/// decide sites, executed at the scalar that can escalate (this file's
/// own law). The direct door is the row's subject for the same reason
/// it is at f64: `shell`'s closing tier 3 needs a volume the sphere
/// flux arm cannot yet give the CAVITY's lens face (its rims are the
/// moved caps' off-centre sections, `geom_brep::MeridianRead::Great`) — so the
/// door is asked directly and the corner enclosures are the claim.
///
/// One hollow executes the meridian-pair arm (`topo::OffsetAxialRead::CapPair`,
/// `topo::OffsetAxialRead::CapLine`, and the shared corner/concurrence/residual
/// meters at its new call sites) and the off-axis rim mint
/// (`offset_axial_rim_concentric` / `_great` / `_plane` / `_reach`).
/// The carried-datum site (`topo::OffsetAxialRead::DatumArm`) is the klein
/// elbow's and is executed by the refusal row below. Corners checked
/// as ENCLOSURES that contain the closed form and stay tight:
///
/// ```text
/// ρ = t·√2          h = ±√((r − t)² − 2t²)      (r, t) = (0.3, 0.05)
/// ```
///
/// Per band, honestly: where the certified scalar escalates instead of
/// answering, the escalation is pinned as the door's own typed
/// `Escalated` and the corner claims are stood down by name.
#[test]
fn interval_the_sphere_lune_rim_encloses_its_corners() {
    let tol = Tol::witness();
    let profile = Profile::new(
        SketchPlane::<Interval>::xy(),
        vec![bulge_loop(vec![
            (p2(0.0, -0.3), iv(0.0)),
            (p2(0.0, 0.3), iv(-1.0)),
        ])],
    )
    .validate(tol)
    .expect("the lune's cross-section validates");
    let body = revolve(
        &profile,
        RevolveAxis {
            origin: p2(0.0, 0.0),
            dir: v2(0.0, 1.0),
        },
        Revolution::Partial(iv(core::f64::consts::FRAC_PI_2)),
        tol,
    )
    .expect("the lune revolves")
    .body;

    let moves = hollow_moves(&body, iv(0.05));
    let mut cavity = body.clone().into_body();
    let band = geom_core::Band::linear(tol).expect("band");
    match topo::offset_charts_together(&mut cavity, &moves, band, tol) {
        Ok(_) => {}
        Err(e) => panic!("the lune's rim solves at the certified scalar: {e:?}"),
    }
    // The cavity's rows completed, as its finish completes them: that
    // certifies the lens face's general-circle rims too, and at a tight
    // band a fitted rim row's own map residual escalates — an enclosure
    // as wide as the offset's widened data, straddling the band
    // (`work/pcert/fitted-general-circle-rows-escalate-loop-continuity-at-the-interval-scalar.md`).
    let escalated = |finding: &topo::ValidationError| {
        matches!(
            finding,
            topo::ValidationError::Pcurve {
                finding: topo::pcurves::PcurveMintError::Certify {
                    error: geom_brep::PcurveCertifyError::Escalated {
                        cause: geom_core::Indeterminate {
                            predicate: Some(read),
                            ..
                        },
                        ..
                    },
                    ..
                },
            } if *read == geom_brep::EnvelopeRead::MapResidual.erased())
    };
    let cavity = match topo::test_support::completed(cavity, tol) {
        Ok(cavity) => cavity,
        Err(refused) if tol.eps() < DEFAULT_EPS && refused.iter().all(escalated) => {
            stood_down(
                &format!("the sphere lune's interval rim, eps = {:e}", tol.eps()),
                &format!(
                    "the certified scalar escalated ({refused:?}) completing the rows, so \
                     THIS RUN ASSERTS NO corner enclosure — only that the escalation is the \
                     completion's own typed one"
                ),
            );
            return;
        }
        Err(refused) => {
            panic!("the lune cavity's rows complete at the certified scalar: {refused:?}")
        }
    };
    let rho = 0.05 * 2.0f64.sqrt();
    let h = (0.25f64.powi(2) - 2.0 * 0.05 * 0.05).sqrt();
    encloses_corner(&cavity, rho, h, "the lune's upper rim corner");
    encloses_corner(&cavity, rho, -h, "the lune's lower rim corner");
}

/// **The klein elbow at `T = Interval`**: the carried-datum arm, the
/// kind-changing spiric mint (its six `decide` sites), both endpoint
/// meters, the rim window's forward read (`topo::OffsetAxialRead::EdgeWindow`)
/// and the equator seams' re-author — each end's out-of-plane decide
/// and the turned start's verification — execute at the certified
/// scalar, and the hollow passes tier 3 there: check 7 measures the
/// spiric caps and walls by the spiric quadrature lane, and the volume
/// enclosure holds the cut-revolve oracle (`disc_cut_volume`). The old
/// doors, verbatim: check 7's `VolumeUncomputable` at a spiric-bounded
/// cap (`Unimplemented`); before it `Face { error: Op { edge: None,
/// error: DescriptionUncertified { edge: Keyed(EdgeKey(2v1)), error:
/// IntervalNotForward { margin: Enclosure [−0.7068583470577047,
/// −0.7068583470577025] } } } }`, a rim window read backwards on
/// `atan2`'s branch cut. An escalation at a strict band is the
/// certified scalar's honest answer and is pinned as such.
#[test]
fn interval_the_klein_elbow_hollows_to_its_measured_volume() {
    let tol = Tol::witness();
    let r = 0.275_f64;
    let profile = Profile::new(
        SketchPlane::<Interval>::xy(),
        vec![bulge_loop(vec![
            (p2(-r, 0.0), iv(1.0)),
            (p2(r, 0.0), iv(1.0)),
        ])],
    )
    .validate(tol)
    .expect("the elbow's cross-section validates");
    let body = revolve(
        &profile,
        RevolveAxis {
            origin: p2(1.2, 0.0),
            dir: v2(0.0, -1.0),
        },
        Revolution::Partial(iv(-core::f64::consts::FRAC_PI_2)),
        tol,
    )
    .expect("the elbow revolves")
    .body;
    match topo::shell(
        &finished("the operand", body.clone(), tol),
        iv(0.05),
        tol,
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(hollow) => {
            let props = topo::mass_properties(
                &hollow.body,
                tol,
                topo::test_support::pinned_resolution(tol),
            )
            .unwrap_or_else(|e| panic!("the interval hollow measures, got {e:?}"));
            let theta = core::f64::consts::FRAC_PI_2;
            let want = disc_cut_volume(theta, 0.05, 0.0, 1.2, r)
                - disc_cut_volume(theta, 0.05, 2.0, 1.2, r - 0.05);
            let slack = props.enclosure.volume_pad + 1e-10 * want;
            println!(
                "[measured] the interval elbow: volume [{}, {}] ± {}, oracle {want}",
                props.enclosure.closed.volume.lo(),
                props.enclosure.closed.volume.hi(),
                props.enclosure.volume_pad
            );
            assert!(
                props.enclosure.closed.volume.lo() - slack <= want
                    && want <= props.enclosure.closed.volume.hi() + slack,
                "the interval elbow's volume [{}, {}] ± {} misses the oracle {want}",
                props.enclosure.closed.volume.lo(),
                props.enclosure.closed.volume.hi(),
                props.enclosure.volume_pad
            );
        }
        // At a strict band the certified scalar may escalate first: at
        // the door's own decides, or (measured at ε = 1e-12) at the
        // pcurve envelope of a spiric rim, whose enclosure is wider than
        // the band, where the finish completes the rows. The finding
        // names a half-edge of a body the refusal does not carry, so
        // which edge escalated is not read here: a loosened pin, any
        // `geom_brep::EnvelopeRead::Envelope` escalation stands down, not a derived rim's
        // alone (`work/shell/not-valids-pcurve-finding-names-no-edge-so-the-klein-elbow-stand-down-reads-any-rim.md`).
        Err(ShellError::Face { ref error, .. })
            if tol.eps() < DEFAULT_EPS
                && matches!(**error, topo::ReplaceFaceError::Escalated { .. }) =>
        {
            stood_down(
                &format!("the klein elbow's interval hollow, eps = {:e}", tol.eps()),
                "the certified scalar escalated before the hollow assembled, so THIS RUN \
                 ASSERTS ONLY a typed escalation",
            );
        }
        Err(ShellError::NotValid { ref findings })
            if tol.eps() < DEFAULT_EPS && findings.as_slice().iter().all(envelope_escalation) =>
        {
            stood_down(
                &format!("the klein elbow's interval hollow, eps = {:e}", tol.eps()),
                "the certified scalar escalated before the hollow assembled, so THIS RUN \
                 ASSERTS ONLY a typed escalation",
            );
        }
        Err(other) => panic!("expected the elbow to hollow and measure, got {other:?}"),
    }
}

/// Whether `finding` is a pcurve row's envelope escalating.
fn envelope_escalation(finding: &topo::ValidationError) -> bool {
    matches!(
        finding,
        topo::ValidationError::Pcurve {
            finding: topo::PcurveMintError::Certify {
                error: geom_brep::PcurveCertifyError::Escalated {
                    check: geom_brep::PcurveCheck::Envelope,
                    cause,
                    ..
                },
                ..
            },
        } if cause.predicate == Some(geom_brep::EnvelopeRead::Envelope.erased())
    )
}
