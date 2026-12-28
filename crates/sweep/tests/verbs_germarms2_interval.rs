//! The cyl×cyl germ arm's BODY-LEVEL poses at the CERTIFIED scalar
//!.
//!
//! **What this file pins, and what it does NOT.** Every row here drives
//! whole BODIES through the public union door, so a row reaches a
//! predicate only if the layers ahead of it admit the pose. The
//! meeting-axes pose does reach the join and builds there, its nodes
//! minted as rings, and the skew pose reaches the frame dispatch's
//! no-arm door.
//!
//! The new predicate's two-arm pin is still not here. It is
//! `topo::boolean::join`'s `frame_dispatch_interval_tests`, which calls
//! `pair_section_straight` at `Interval` directly and reaches both arms —
//! meeting axes to `Zero`/the nodes, skew axes to a definite sign/`NoArm`.
//! That is the certified-scalar statement about the frame's coplanarity
//! row (`geom_brep::CcDecision::AxesMeet`, the section table's, which the frame asks);
//! what this file adds is that the
//! BODY-level poses behave at `Interval` as they do at `f64`.
//!
//! The poses are the `f64` suite's, built through the same public
//! doors, so the two lanes differ in the SCALAR and in nothing else.
//! At the intersecting poses the axis-to-axis displacement is near zero
//! by construction — both operands are built centred on the origin, and
//! the seam-clearing spins are rotations ABOUT those axes, so what
//! reaches the margin is rotation crumbs rather than an exactly zero
//! vector. What was measured is the VERDICT: the coplanarity split
//! answers `Zero` at every ε row this suite is sampled at, down to the
//! 1e-12 band. The skew row's displacement is the dyadic `0.375` along
//! `â₁ × â₂`.
//!
//! The re-posed twins are held to the `f64` suite's own EQUALITY at
//! every ε row but the narrowest, and to a narrowly-shaped escape only
//! at `1e-12`, where a general rotation makes the fixture's enclosures
//! wider than the zero band and the certified lane refuses the FIXTURE
//! rather than disagreeing about the geometry.
//! [`same_door_or_escalated`] carries the measurement and both
//! narrowings.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use sweep::ExtrudeSide;

use crate::common::interval::{iv, p2, p3, v3};
use geom_core::test_support::RawEnds as _;
use geom_core::{Affine3, Interval, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::test_support::finished;
use sweep::{Extrusion, extrude};
use topo::{Body, BooleanError};

// NOT `common::germ_pair`: the `Interval`-typed twin of that fixture,
// lifted at every literal — see that module's list.
fn cyl(r: f64, h: f64) -> Body<Interval> {
    let tol = Tol::witness();
    let lp = profile::circle(p2(0.0, 0.0), iv(r), tol).unwrap();
    let plane = SketchPlane::xy_at(p3(0.0, 0.0, -h));
    let vp = Profile::new(plane, vec![lp.into()]).validate(tol).unwrap();
    extrude(
        &vp,
        Extrusion::straight(iv(2.0 * h), ExtrudeSide::Along),
        tol,
    )
    .unwrap()
    .body
    .into_body()
}

fn spin(b: &Body<Interval>, axis: Vec3<Interval>, angle: f64) -> Body<Interval> {
    topo::transform_rigid(
        b,
        &geom_core::RigidMotion::rotation_about_normalized_axis(p3(0.0, 0.0, 0.0), axis, iv(angle))
            .unwrap(),
    )
    .unwrap()
}

fn x_axis() -> Vec3<Interval> {
    v3(1.0, 0.0, 0.0)
}

fn y_axis() -> Vec3<Interval> {
    v3(0.0, 1.0, 0.0)
}

fn z_axis() -> Vec3<Interval> {
    v3(0.0, 0.0, 1.0)
}

fn repose(b: &Body<Interval>) -> Body<Interval> {
    let r = geom_core::RigidMotion::rotation_about_normalized_axis(
        p3(0.0, 0.0, 0.0),
        v3(1.0, 2.0, 3.0).normalize(),
        iv(0.7),
    )
    .and_then(|r| r.translated(v3(0.3, -0.45, 0.6)))
    .unwrap();
    topo::transform_rigid(b, &r).unwrap()
}

fn union_err(a: &Body<Interval>, b: &Body<Interval>) -> BooleanError {
    let tol = Tol::witness();
    let (a, b) = (
        finished("operand A", a.clone(), tol),
        finished("operand B", b.clone(), tol),
    );
    topo::union(&a, &b, tol).expect_err("this pose refuses")
}

/// **The re-posed twin's obligation at the CERTIFIED scalar**, which is
/// the `f64` suite's EQUALITY at every ε row but the narrowest, and a
/// narrowly-shaped escape only there.
///
/// The re-pose is a general rotation, so the transformed operand's
/// coordinates are irrational and its enclosures are intervals rather
/// than points. At `eps = 1e-9` (the compiled default) and `eps = 1e-6`
/// those enclosures are far inside the zero band and the twin answers
/// the direct pose's door key for key — measured, so it is asserted as
/// an equality rather than assumed away. At `eps = 1e-12` the
/// enclosures are wider than the band itself, and the certified lane
/// refuses the FIXTURE before the geometry is ever in question: an
/// edge's certification escalates, at the crossing insertion or at the
/// join's edge — measured, on the meeting-axes pose:
///
/// ```text
/// Join(BooleanJoin(Euler(Certification { error: Escalated {
///   check: EndpointStart, sample: 0, cause: Indeterminate {
///     margin: Enclosure { lo: 0.0, hi: 1.5324803774465046e-12 },
///     band: Band { zero: 1e-12, escalate: 1e-11 },
///     predicate: Some("carrier_endpoint_start") } } })))
/// ```
///
/// **Both narrowings matter, and neither is cosmetic.**
///
/// - The escape is gated on the BAND, read from the run's own
///   tolerance, so at the two wider rows an escalation is a FAILURE.
///   A blanket "or escalates" would have accepted an escalation where
///   the measurement says the door is answered exactly.
/// - The escape matches the escalation's SHAPE, not a substring of its
///   rendering. It admits an edge certification escalation like the
///   one above, at the crossing insertion or the join's edge, and it
///   explicitly refuses an
///   escalation of either germ-frame predicate, because those are the
///   very predicates this unit's rows exist to pin: a substring test
///   would have greened a `geom_brep::CcDecision::AxesMeet` escalation,
///   i.e. the arm going indeterminate, as if it were noise.
fn same_door_or_escalated(direct: &BooleanError, reposed: &BooleanError, what: &str) {
    if crate::common::germ_pair::same_door(direct, reposed) {
        return;
    }
    assert_the_fixture_escape(&format!("{direct:?}"), reposed, what);
}

/// The escapes [`same_door_or_escalated`] admits, against the direct
/// pose's answer `d`, at the narrowest band and of no germ-frame
/// predicate: an edge certification escalation at the crossing insertion
/// or the join's edge, or the sector side read one decision on
/// (`geom_brep::EntersRead::Enters`), its enclosure inside the band's escalation.
fn assert_the_fixture_escape(d: &str, reposed: &BooleanError, what: &str) {
    let r = format!("{reposed:?}");
    let band = geom_core::Band::linear(Tol::witness()).expect("a linear band");
    assert!(
        band.zero() <= test_utils::least_eps(),
        "{what}: at eps with zero band {:e} the re-posed twin must answer the direct \
         pose's door key for key; direct {d}, re-posed {r}",
        band.zero()
    );
    // Each site's own predicate, as measured: the crossing insertion's
    // mapped source, the join edge's start. The certification reads the
    // carrier's incidence first, at the line's span ends and its foot on
    // the axis, where the skew pose's re-posed line reads inside the zero
    // band at ε 1e-12; the mapped source then reads `[0, 1.06e-12]`, the
    // rounding fringe.
    // Read about the line's closest approach, the edge door clears the
    // incidence it read in band from the line's start, and the twin
    // refuses one decision on: whether a sector enters material, its
    // enclosure measured at `[−4.03e-12, 4.02e-12]`, inside the band's
    // escalation, the rounding fringe again.
    if let Some((topo::BooleanDecision::Coincidence(topo::Coincide::SectorSide, _), diag)) =
        reposed.escalated()
    {
        assert_eq!(
            diag.predicate,
            Some(geom_brep::EntersRead::Enters.erased()),
            "{what}: the escape admits its site's measured predicate alone; direct {d}, re-posed {r}"
        );
        let text = format!("{:?}", diag.margin);
        let bound = |key: &str| -> f64 {
            let at = text.find(key).map(|i| i + key.len());
            let tail = at
                .map(|i| &text[i..])
                .unwrap_or_else(|| panic!("{what}: no `{key}` in {text}"));
            let end = tail.find([',', ' ', '}']).unwrap_or(tail.len());
            tail[..end]
                .parse()
                .unwrap_or_else(|e| panic!("{what}: `{key}` in {text}: {e}"))
        };
        let (lo, hi) = (bound("lo: "), bound("hi: "));
        assert!(
            -band.escalate() <= lo && lo <= 0.0 && 0.0 <= hi && hi <= band.escalate(),
            "{what}: the sector side's enclosure [{lo:e}, {hi:e}] straddles zero inside the \
             band's escalation; direct {d}, re-posed {r}"
        );
        return;
    }
    let (source, site_predicate) = match reposed {
        BooleanError::CrossingInsertion { source, .. } => {
            (source, geom_brep::CertifyRead::MappedSource.erased())
        }
        BooleanError::Join(j) => match j.error() {
            topo::JoinError::Euler(source) => {
                (source, geom_brep::CertifyRead::EndpointStart.erased())
            }
            _ => panic!("{what}: the only admitted escape is a certification escalation; got {r}"),
        },
        _ => panic!(
            "{what}: the admitted escapes are a crossing-insertion, a join edge's \
             or the sector side's \
             escalation; got {r}"
        ),
    };
    let topo::EulerOpError::DescriptionUncertified { error, .. } = source else {
        panic!("{what}: the only admitted escape is a certification refusal; got {r}");
    };
    // At the least ε (1.37e-12) the skew pose's crossing insertion is
    // refused one step earlier, at the carrier's incidence on its line
    // chart, `[0, 1.48e-12]` undecided (`geom_brep::ChartIncidence::Line`),
    // as on main at that ε (measured); the refusal has no public cause,
    // so its shape is read off its rendering.
    if let geom_brep::CertifyError::Incidence(_) = error {
        assert!(
            site_predicate == geom_brep::CertifyRead::MappedSource.erased()
                && r.contains("Incidence(IncidenceRefusal(Undecided")
                && r.contains("predicate: Some(\"geom_brep::ChartIncidence::Line\")"),
            "{what}: the only admitted incidence escape is the crossing insertion's line \
             chart, undecided; direct {d}, re-posed {r}"
        );
        return;
    }
    let geom_brep::CertifyError::Escalated { cause, .. } = error else {
        panic!("{what}: the only admitted escape is an ESCALATION; got {r}");
    };
    assert!(
        !matches!(
            cause.decided::<geom_brep::CcDecision>(),
            // The frame asks the section table's own rows,
            // `geom_brep::CcDecision::AxesMeet` and `geom_brep::CcDecision::Parallel`
            // (`geom_brep::cylinder_axes_coplanar` / `_parallel`).
            Some(geom_brep::CcDecision::AxesMeet | geom_brep::CcDecision::Parallel)
        ),
        "{what}: a germ-frame predicate going indeterminate is the defect this unit \
         pins, never an accepted escape; direct {d}, re-posed {r}"
    );
    assert_eq!(
        cause.predicate,
        Some(site_predicate),
        "{what}: the escape admits its site's measured predicate alone; direct {d}, re-posed {r}"
    );
}

/// **The meeting-axes arm.** The pose whose seams sit off the nodes
/// reaches the join at the certified scalar too, and builds there as
/// the `f64` lane does: both nodes are minted as rings and the union
/// comes out. At ε 1e-9 and 1e-6 a refusal on the DIRECT pose would say
/// the enclosures decided the lane rather than the geometry, so that half
/// is an equality; the re-posed twin builds too, or takes the fixture
/// escape [`same_door_or_escalated`] writes the reason for. At ε 1e-12
/// the direct union builds too: the spun walls' frames, squared at
/// `Interval` from bracket inputs (fork 274), take the centered form
/// (`Real::square_frame`), where the plain squaring escalated the
/// result's `geom_brep::EnvelopeRead::Envelope` (1.284e-12).
#[test]
fn the_meeting_axes_pose_builds_at_the_certified_scalar() {
    let a = spin(&cyl(1.0, 1.2), z_axis(), PI / 4.0);
    let b = spin(
        &spin(&cyl(1.0, 1.2), x_axis(), PI / 2.0),
        y_axis(),
        PI / 4.0,
    );
    let tol = Tol::witness();
    let union = |a: &Body<Interval>, b: &Body<Interval>| {
        topo::union(
            &finished("operand A", a.clone(), tol),
            &finished("operand B", b.clone(), tol),
            tol,
        )
    };
    // Two walls of half-height 1.2 less the bicylinder `16/3`, whole
    // inside both; each node `±x̂` (the re-pose moves them) one vertex
    // where the union's four faces meet.
    let want = 2.0 * PI * 2.4 - 16.0 / 3.0;
    let assert_union = |out: &topo::BooleanBody<Interval>, nodes: [Point3<f64>; 2], what: &str| {
        let m = topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
            .expect("interval props");
        let bracket = m.enclosure.volume_bracket();
        let (lo, hi) = (bracket.lo(), bracket.hi());
        // The closed-form faces' sum to rounding. The quadrature's share is
        // allowed what the question allows: a resolution is a length, the
        // mean displacement of the surface that the volume may be out by,
        // so its half-width is that length times the area. A walk that
        // stops short of its resolution is red here.
        let closed = m.enclosure.closed.volume;
        let asked = topo::test_support::pinned_len(tol) * m.enclosure.surface_area;
        assert!(
            lo <= want
                && want <= hi
                && closed.hi() - closed.lo() <= 1e-9 * want.abs().max(1.0)
                && m.enclosure.volume_pad <= asked,
            "{what}: volume [{lo}, {hi}] brackets {want}, its closed sum {closed:?} no wider than \
             1e-9 of it and its quadrature's ± {} within {asked:e}",
            m.enclosure.volume_pad
        );
        for node in nodes {
            let at: Vec<_> = out
                .body
                .vertex_points()
                .filter(|(_, p)| {
                    let mid = |x: Interval| 0.5 * (x.lo() + x.hi());
                    (Point3::new(mid(p.x), mid(p.y), mid(p.z)) - node).norm() < 1e-9
                })
                .map(|(v, _)| out.body.half_edges().filter(|(_, h)| h.start == v).count())
                .collect();
            assert_eq!(
                at,
                vec![4],
                "{what}: the node {node:?} is one vertex of valence 4"
            );
        }
    };
    let direct = union(&a, &b);
    let Ok(topo::BooleanResult::Body(out)) = &direct else {
        panic!("the meeting-axes pose builds: {direct:?}");
    };
    assert_union(
        out,
        [Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0)],
        "direct",
    );
    match union(&repose(&a), &repose(&b)) {
        Ok(topo::BooleanResult::Body(out)) => {
            // [`repose`]'s motion, at `f64`.
            let r = Affine3::rotation_about_axis(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 2.0, 3.0).normalize(),
                0.7,
            );
            let moved =
                |x: f64| r.transform_point(Point3::new(x, 0.0, 0.0)) + Vec3::new(0.3, -0.45, 0.6);
            assert_union(&out, [moved(1.0), moved(-1.0)], "re-posed");
        }
        Err(e) => assert_the_fixture_escape("a built body", &e, "the meeting-axes pose"),
        Ok(other) => panic!("the re-posed meeting-axes pose: {other:?}"),
    }
}

/// **The skew pose at the BODY level, at the certified scalar.** Slide
/// the pair along the common perpendicular `â₁ × â₂` by the dyadic
/// `0.375`: the crossings are found, the germ pair is minted, and the
/// join reads the pair on its section value, whose skew components are
/// marched. The march is written at `f64` alone, so at the certified
/// scalar the pair refuses as a section with no march lane, never the
/// nodes.
#[test]
fn a_skew_pair_stays_off_the_nodes_at_the_certified_scalar() {
    let a = cyl(1.0, 2.0);
    let skew = topo::transform_rigid(
        &spin(&cyl(1.0, 2.0), x_axis(), PI / 2.0),
        &geom_core::RigidMotion::translation(v3(0.375, 0.0, 0.0)).unwrap(),
    )
    .unwrap();
    let err = union_err(&a, &skew);
    assert!(
        matches!(
            err,
            BooleanError::GermSectionUnbuilt {
                a_kind: geom::SurfaceKind::Cylinder,
                b_kind: geom::SurfaceKind::Cylinder,
                why: topo::SectionUnbuilt::Carry(geom_brep::CarryRefusal::NoLane { .. }),
                ..
            }
        ),
        "a skew pair must reach the section's no-lane refusal, never the nodes: {err:?}"
    );
    // The re-posed twin, on the same obligation as every other row
    // here: a rigid motion moves no contact, so a pose whose direct and
    // re-posed copies disagree is a defect by construction.
    same_door_or_escalated(
        &err,
        &union_err(&repose(&a), &repose(&skew)),
        "the skew pose",
    );
}

/// The Steinmetz pose builds at the certified scalar as it does at
/// `f64`: its seams pass through the nodes, each split there once, and
/// the union comes out at the two rods less the bicylinder, `8π − 16/3`.
/// The direct pose builds at every ε row. Its re-posed twin builds at ε
/// 1e-9 and 1e-6. At the least ε its seam stations' wedges are decided
/// (the widest encloses `[0, 1.1359e-12]`, under ε) and the join runs, and
/// the finish refuses the body it made, each finding a pcurve envelope
/// whose enclosure is wider than ε: `[0, 1.85e-12]` to `[0, 2.43e-12]`.
/// That cell is pinned: at the narrowest band the twin takes exactly
/// that refusal, every finding of it, and at the two wider ones it builds.
#[test]
fn the_steinmetz_pose_builds_at_the_certified_scalar() {
    let (a, b) = (cyl(1.0, 2.0), spin(&cyl(1.0, 2.0), x_axis(), PI / 2.0));
    let tol = Tol::witness();
    let union = |a: &Body<Interval>, b: &Body<Interval>| {
        topo::union(
            &finished("operand A", a.clone(), tol),
            &finished("operand B", b.clone(), tol),
            tol,
        )
    };
    let want = 8.0 * PI - 16.0 / 3.0;
    let assert_union = |out: &topo::BooleanBody<Interval>, what: &str| {
        let m = topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
            .expect("interval props");
        let bracket = m.enclosure.volume_bracket();
        let (lo, hi) = (bracket.lo(), bracket.hi());
        assert!(
            lo <= want && want <= hi,
            "{what}: volume {:?} ± {} brackets {want}",
            m.enclosure.volume,
            m.enclosure.volume_pad
        );
    };
    match union(&a, &b) {
        Ok(topo::BooleanResult::Body(out)) => assert_union(&out, "the Steinmetz pose"),
        other => panic!("the Steinmetz pose builds, got {other:?}"),
    }
    let narrowest =
        geom_core::Band::linear(tol).expect("a linear band").zero() <= test_utils::least_eps();
    match union(&repose(&a), &repose(&b)) {
        Ok(topo::BooleanResult::Body(out)) => {
            assert!(
                !narrowest,
                "at the narrowest band the re-posed twin's envelopes escalate, and it built"
            );
            assert_union(&out, "the re-posed Steinmetz pose");
        }
        Err(BooleanError::ResultInvalid { findings }) => {
            assert!(
                narrowest,
                "wider than the narrowest band the re-posed Steinmetz pose builds, got {findings:?}"
            );
            for finding in findings.as_slice() {
                assert!(
                    matches!(
                        finding,
                        topo::ValidationError::Pcurve {
                            finding: topo::PcurveMintError::Certify {
                                error: geom_brep::PcurveCertifyError::Escalated { cause, .. },
                                ..
                            },
                        } if crate::common::frame_cost::escalated(
                            cause,
                            geom_brep::EnvelopeRead::Envelope.erased(),
                            (1.8e-12, 2.5e-12),
                        )
                    ),
                    "the finish admits pcurve envelopes in (1.8e-12, 2.5e-12] alone; got {finding:?}"
                );
            }
        }
        other => {
            panic!("the re-posed Steinmetz pose builds or refuses its envelopes, got {other:?}")
        }
    }
}
