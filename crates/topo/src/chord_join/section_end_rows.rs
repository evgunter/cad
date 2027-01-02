//! **A section chord's refused pin is the input's only where its
//! carrier resolves the edge** ([`section_pin_refusal`]), in closed form
//! at ε = 1e-9, `K = 10`: the quarter of the unit circle about `z`, and
//! ellipses whose centre is stored `x` off the arc they serve, read
//! against the carrier's own resolution
//! ([`geom_brep::carrier_resolution::resolution`]). And the reading a
//! chord carries is the one the section table made of the plane
//! ([`section_end_reading`]).

use super::*;
use geom_brep::{CertCheck, CertifyError};
use geom_core::MarginDiag;

const EPS: f64 = 1e-9;

fn band() -> Band {
    Band::new(EPS, 10.0 * EPS).unwrap()
}

/// The quarter arc of the unit circle about `z` in `z = 0`.
fn arc() -> EdgeCurveSpec<f64> {
    EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )),
        0.0,
        core::f64::consts::FRAC_PI_2,
    )
    .unwrap()
}

/// The arc's ends, where its vertices stand.
fn arc_ends() -> (Point3<f64>, Point3<f64>) {
    (Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0))
}

/// An arc about the major vertex of the ellipse of semi-axes `x` along
/// `x` and 1 along `y`, its centre stored at `(−x, 0, 0)`, so the arc
/// passes the origin: the far-centre ellipse of a plane nearly along a
/// cylinder's axis, `x` about `r/θ`.
fn far_centre(x: f64) -> EdgeCurveSpec<f64> {
    EdgeCurveSpec {
        carrier: geom_brep::StatedCurve::new(geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(-x, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(x),
            geom_core::Size::fixture(1.0),
        ))),
        param_start: -1e-3,
        param_end: 1e-3,
        ..arc()
    }
}

/// [`far_centre`]'s ellipse held on its arc, as `plane_cylinder_section`
/// mints a far-centred section: the anchor at `at`, half a radian of
/// anomaly from the major vertex, and the parameter zero there.
fn far_held(x: f64, at: Point3<f64>) -> EdgeCurveSpec<f64> {
    let (s0, c0) = 0.45_f64.sin_cos();
    EdgeCurveSpec {
        carrier: geom_brep::StatedCurve::new(
            geom::Curve3::ellipse_anchored_at(
                at,
                Vec3::unit_z(),
                Vec3::unit_x(),
                (geom_core::Size::fixture(x), geom_core::Size::fixture(1.0)),
                (c0, s0),
            )
            .unwrap(),
        ),
        ..far_centre(x)
    }
}

/// The far-centre arc's ends as its carrier evaluates them.
fn far_ends(spec: &EdgeCurveSpec<f64>) -> (Point3<f64>, Point3<f64>) {
    (
        spec.carrier.eval(spec.param_start),
        spec.carrier.eval(spec.param_end),
    )
}

fn cause() -> Indeterminate {
    Indeterminate {
        margin: MarginDiag::value(1.2 * EPS),
        band: band(),
        predicate: geom_brep::CertifyRead::EndpointEnd.erased(),
        terminal_sliver: false,
    }
}

fn escalated(check: CertCheck) -> EulerOpError {
    EulerOpError::DescriptionUncertified {
        edge: crate::EdgeSubject::Minted,
        error: CertifyError::Escalated {
            check,
            sample: 8,
            cause: cause(),
        },
    }
}

fn past(margin: f64) -> EulerOpError {
    EulerOpError::DescriptionUncertified {
        edge: crate::EdgeSubject::Minted,
        error: CertifyError::ResidualExceeded {
            check: CertCheck::EndpointEnd,
            sample: 8,
            margin: MarginDiag::value(margin),
        },
    }
}

fn residual() -> CertCheck {
    CertCheck::SurfaceResidual {
        surface: SurfaceKey::default(),
    }
}

fn read(
    reading: impl Into<Option<SectionEndReading>>,
    spec: &EdgeCurveSpec<f64>,
    at: (Point3<f64>, Point3<f64>),
    refusal: EulerOpError,
) -> JoinError {
    read_off(reading, spec, at, None, refusal)
}

/// [`read`], each vertex standing `off` the curve its two faces meet in.
fn read_off(
    reading: impl Into<Option<SectionEndReading>>,
    spec: &EdgeCurveSpec<f64>,
    at: (Point3<f64>, Point3<f64>),
    off: Option<f64>,
    refusal: EulerOpError,
) -> JoinError {
    section_pin_refusal(
        reading.into(),
        FaceKey::default(),
        (spec, at),
        (1.0, 1.0),
        |_| off,
        refusal,
        band(),
    )
}

/// On a carrier that resolves the edge, an escalated end pin is the
/// input's, typed by how the table read the plane, at the start and the
/// end alike; a stood-in circle's surface residual is the plane read
/// square.
#[test]
fn a_resolved_carriers_pin_is_the_inputs_by_provenance() {
    for check in [CertCheck::EndpointStart, CertCheck::EndpointEnd] {
        for reading in [SectionEndReading::OnPlane, SectionEndReading::SquareToAxis] {
            let got = read(reading, &arc(), arc_ends(), escalated(check));
            assert!(
                matches!(
                    got,
                    JoinError::SectionEndEscalated { reading: r, diag, .. }
                        if r == reading && diag == cause()
                ),
                "{check:?}, {reading:?}: {got:?}"
            );
        }
    }
    let got = read(
        SectionEndReading::SquareToAxis,
        &arc(),
        arc_ends(),
        escalated(residual()),
    );
    assert!(
        matches!(
            got,
            JoinError::SectionEndEscalated {
                reading: SectionEndReading::SquareToAxis,
                ..
            }
        ),
        "stood-in residual: {got:?}"
    );
}

/// **The section's own rounding is never offered as the input's.** A
/// far centre resolves its arc only to `u` times its distance, so an
/// in-band pin is a kernel limitation exactly where that resolution
/// passes `ε/K`, whichever reading of the plane, and its words
/// name no lever and no defect. Both sides of the line are read:
/// `x = 1e4` resolves (`ρ ≈ 7e-11`), `x = 3e4` does not (`ρ ≈ 2e-10`).
/// The ellipse held on its arc ([`far_held`], a far-centred section as
/// the section table mints it) resolves at every size to `1e6`, its
/// anchor at the origin and 100 m off it alike: its pin is the gate's
/// own refusal.
#[test]
fn an_unresolved_carriers_pin_is_a_kernel_limitation() {
    let k = band().k();
    let far_off = Point3::new(0.0, 60.0, 80.0);
    for (x, held) in [1e4, 3e4, 1e5, 1e6]
        .into_iter()
        .flat_map(|x| [(x, None), (x, Some(Point3::origin())), (x, Some(far_off))])
    {
        let spec = held.map_or_else(|| far_centre(x), |at| far_held(x, at));
        let held = held.is_some();
        let rho = geom_brep::carrier_resolution::resolution(
            &spec.carrier,
            spec.param_start,
            spec.param_end,
        )
        .unwrap();
        let unresolved = rho > EPS / k;
        assert_eq!(
            unresolved,
            x > 2e4 && !held,
            "x {x:e}, held {held}: ρ {rho:e}"
        );
        for reading in [SectionEndReading::OnPlane, SectionEndReading::SquareToAxis] {
            let got = read(
                reading,
                &spec,
                far_ends(&spec),
                escalated(CertCheck::EndpointStart),
            );
            match (&got, unresolved) {
                (
                    JoinError::SectionUnresolved {
                        miss:
                            SectionPinMiss::Undecided {
                                check: CertCheck::EndpointStart,
                                diag,
                                resolution,
                            },
                        ..
                    },
                    true,
                ) => {
                    assert_eq!(*diag, cause(), "x {x:e}");
                    assert_eq!(*resolution, MarginDiag::value(rho), "x {x:e}");
                    let text = got.render(geom_brep::recourse::Reading::Build);
                    assert!(
                        text.starts_with(
                            "whether a section curve's end meets its vertex is undecided"
                        ) && text.contains(SECTION_UNRESOLVED_CAUSE)
                            && text.ends_with(geom_core::KERNEL_LIMIT_RECOURSE)
                            && !text.contains("Recourse: move")
                            && !text.contains(geom_core::KERNEL_DEFECT_ENDING),
                        "x {x:e}: {text}"
                    );
                }
                (JoinError::SectionEndEscalated { reading: r, .. }, false) => {
                    assert_eq!(*r, reading, "x {x:e}");
                }
                _ => panic!("x {x:e}, {reading:?}, unresolved {unresolved}: {got:?}"),
            }
        }
    }
}

/// **A definite end miss within the carrier's resolution is the
/// carrier's**, read from the end the carrier evaluates against the
/// vertex: the far centre's vertex `3ε` off the end it serves is within
/// `ρ ≈ 7e-9` at `x = 1e6`, and the miss ends as a kernel limitation in
/// exactly its words; the same vertex `100ρ` off is past it, and keeps
/// the gate's refusal, as does any definite miss on a resolved carrier.
#[test]
fn a_definite_miss_within_the_resolution_is_the_carriers() {
    let spec = far_centre(1e6);
    let (start, end) = far_ends(&spec);
    let rho =
        geom_brep::carrier_resolution::resolution(&spec.carrier, spec.param_start, spec.param_end)
            .unwrap();
    let off = |d: f64| (start, end + Vec3::unit_z() * d);
    let got = read(
        SectionEndReading::OnPlane,
        &spec,
        off(3.0 * EPS),
        past(20.0 * EPS),
    );
    let want = format!(
        "a section curve's end misses its vertex: {} at sample 8 is {:e}, definitely past the \
         tolerance. {SECTION_WITHIN_CAUSE} {}",
        CertCheck::EndpointEnd,
        MarginDiag::value(20.0 * EPS),
        geom_core::KERNEL_LIMIT_RECOURSE
    );
    assert!(
        matches!(
            got,
            JoinError::SectionUnresolved {
                miss: SectionPinMiss::Past {
                    check: CertCheck::EndpointEnd,
                    sample: 8,
                    ..
                },
                ..
            }
        ) && got.render(geom_brep::recourse::Reading::Build) == want,
        "within: {got:?}: {got_at}",
        got_at = got.render(geom_brep::recourse::Reading::Build)
    );
    for (what, spec, at) in [
        ("past the resolution", spec.clone(), off(100.0 * rho)),
        (
            "a resolved carrier",
            arc(),
            (arc_ends().0, arc_ends().1 + Vec3::unit_z() * (20.0 * EPS)),
        ),
    ] {
        let got = read(SectionEndReading::OnPlane, &spec, at, past(20.0 * EPS));
        assert!(matches!(got, JoinError::Euler(_)), "{what}: {got:?}");
    }
}

/// What no reading of the input explains keeps the gate's refusal on a
/// carrier that resolves it: a residual off the surfaces on the plane's
/// own section, a witness missed, and a definite residual. On one that
/// does not, an in-band residual or witness is the carrier's limitation.
/// A pin whose margin nobody could read, one whose enclosure straddles
/// the zero band's edge (subdividing may decide it), and any pin on a
/// carrier with no bound (a spiric), keep the gate's.
#[test]
fn what_no_reading_explains_stays_the_gates() {
    let gates = |got: &JoinError| matches!(got, JoinError::Euler(_));
    let far = far_centre(1e6);
    for check in [residual(), CertCheck::WitnessMidpoint] {
        let got = read(
            SectionEndReading::OnPlane,
            &arc(),
            arc_ends(),
            escalated(check),
        );
        assert!(gates(&got), "{check:?} on a resolved carrier: {got:?}");
        let got = read(
            SectionEndReading::OnPlane,
            &far,
            far_ends(&far),
            escalated(check),
        );
        assert!(
            matches!(
                got,
                JoinError::SectionUnresolved {
                    miss: SectionPinMiss::Undecided { check: c, .. },
                    ..
                } if c == check
            ),
            "{check:?} on an unresolved carrier: {got:?}"
        );
    }
    let definite_residual = EulerOpError::DescriptionUncertified {
        edge: crate::EdgeSubject::Minted,
        error: CertifyError::ResidualExceeded {
            check: residual(),
            sample: 8,
            margin: MarginDiag::value(20.0 * EPS),
        },
    };
    let got = read(
        SectionEndReading::SquareToAxis,
        &far,
        far_ends(&far),
        definite_residual,
    );
    assert!(gates(&got), "a definite residual: {got:?}");
    let unreadable = EulerOpError::DescriptionUncertified {
        edge: crate::EdgeSubject::Minted,
        error: CertifyError::Escalated {
            check: CertCheck::EndpointEnd,
            sample: 8,
            cause: Indeterminate {
                margin: MarginDiag::INVALID,
                ..cause()
            },
        },
    };
    let got = read(SectionEndReading::OnPlane, &far, far_ends(&far), unreadable);
    assert!(gates(&got), "an unreadable margin: {got:?}");
    let straddle = EulerOpError::DescriptionUncertified {
        edge: crate::EdgeSubject::Minted,
        error: CertifyError::Escalated {
            check: CertCheck::EndpointStart,
            sample: 0,
            cause: Indeterminate {
                margin: MarginDiag::enclosure(0.0, 2.0 * EPS),
                ..cause()
            },
        },
    };
    let got = read(SectionEndReading::OnPlane, &arc(), arc_ends(), straddle);
    assert!(gates(&got), "a straddling enclosure: {got:?}");
    let spiric = EdgeCurveSpec {
        carrier: geom_brep::StatedCurve::new(geom::Curve3::Spiric {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
            offset: 0.5,
        }),
        ..arc()
    };
    let got = read(
        SectionEndReading::OnPlane,
        &spiric,
        arc_ends(),
        escalated(CertCheck::EndpointEnd),
    );
    assert!(gates(&got), "spiric: {got:?}");
}

/// **A carried chord's end pin blames the input only for the vertex's own
/// distance from the curve.** On a closed form that resolves the edge, an
/// end in band stands by its margin; on one whose rounding passes the
/// band's share it is the carrier's; on a marched section's fitted carrier
/// the miss is the vertex's only where the vertex by itself stands in band
/// off the curve, and is refused by that distance. Where it is on the
/// curve, or its distance is not read, the miss is the fit's, and stays the
/// gate's fault. Past the band, a miss within a closed form's own rounding is the
/// carrier's, and any other is the gate's fault.
#[test]
fn a_carried_chords_pin_is_the_inputs_by_the_vertexs_own_distance() {
    let fitted = EdgeCurveSpec {
        carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::interpolate(
                &[0.0, 0.2, 0.5, 1.0].map(|x: f64| Point3::new(x, x * x, 0.0)),
                3,
            )
            .unwrap(),
        ))),
        ..arc()
    };
    let far = far_centre(1e6);
    for check in [CertCheck::EndpointStart, CertCheck::EndpointEnd] {
        let got = read(None, &arc(), arc_ends(), escalated(check));
        assert!(
            matches!(got, JoinError::Escalated { diag, .. } if diag == cause()),
            "{check:?} on a closed form: {got:?}"
        );
        let got = read(None, &far, far_ends(&far), escalated(check));
        assert!(
            matches!(got, JoinError::SectionUnresolved { .. }),
            "{check:?} on an unresolved closed form: {got:?}"
        );
        let got = read(None, &fitted, arc_ends(), escalated(check));
        assert!(
            matches!(got, JoinError::Euler(_)) && got.refusal().is_err(),
            "{check:?} on a fitted carrier: {got:?}"
        );
        // By the vertex's own distance off the curve.
        for (off, inputs) in [(0.01, false), (1.3, true), (9.0, true), (20.0, false)] {
            let off = off * EPS;
            let got = read_off(None, &fitted, arc_ends(), Some(off), escalated(check));
            assert!(
                match &got {
                    JoinError::Escalated { diag, .. } =>
                        inputs && diag.margin == MarginDiag::value(off) && got.refusal().is_ok(),
                    JoinError::Euler(_) => !inputs && got.refusal().is_err(),
                    _ => false,
                },
                "{check:?} on a fitted carrier, its vertex {off:e} off: {got:?}"
            );
        }
        // A definite miss is no distance of the input's.
        let got = read_off(None, &fitted, arc_ends(), Some(1.3 * EPS), past(20.0 * EPS));
        assert!(matches!(got, JoinError::Euler(_)), "past: {got:?}");
    }
    // Past the band, by the vertex the carrier's end is read against.
    let off = |(start, end): (Point3<f64>, Point3<f64>), d: f64| (start, end + Vec3::unit_z() * d);
    let miss = 20.0 * EPS;
    let got = read(None, &far, off(far_ends(&far), 3.0 * EPS), past(miss));
    assert!(
        matches!(
            got,
            JoinError::SectionUnresolved {
                miss: SectionPinMiss::Past { .. },
                ..
            }
        ),
        "past the band, within the carrier's rounding: {got:?}"
    );
    for (what, spec) in [("a closed form", arc()), ("a fitted carrier", fitted)] {
        let got = read(None, &spec, off(arc_ends(), miss), past(miss));
        assert!(
            matches!(got, JoinError::Euler(_)),
            "past the band on {what}: {got:?}"
        );
    }
}

/// **How far a point stands off the curve two surfaces meet in**, against
/// closed forms: two planes at a hair's angle, off both and off one, and a
/// plane against a unit cylinder and against a spline sheet of the same
/// plane. A point on the one plane and off the other is that over the sine
/// from their line, which a reading of the larger of the two offsets would
/// miss. Two parallel planes meet in no line.
#[test]
fn a_points_way_off_the_section_is_across_both_surfaces() {
    let plane = |n: Vec3<f64>| geom::Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), n.normalize(), Vec3::unit_y()),
    };
    let off = |a: &geom::Surface<f64>, b: &geom::Surface<f64>, p: Point3<f64>| {
        let read = off_the_section(&[a.clone(), b.clone()], p, band());
        let turned = off_the_section(&[b.clone(), a.clone()], p, band());
        match (read, turned) {
            (Some(x), Some(y)) => assert!((x - y).abs() <= 1e-6 * x, "{x:e} {y:e}"),
            (None, None) => {}
            other => panic!("{other:?}"),
        }
        read
    };
    let near = |got: Option<f64>, want: f64, what: &str| {
        let got = got.unwrap();
        assert!(
            (got - want).abs() <= 1e-5 * want,
            "{what}: {got:e}, {want:e}"
        );
    };
    let floor = plane(Vec3::unit_z());
    for angle in [1.2_f64, 0.3, 6e-3] {
        // Through the `y` axis, `angle` off the floor.
        let tilted = plane(Vec3::new(-angle.sin(), 0.0, angle.cos()));
        for (x, z) in [(3e-9, 0.0), (0.0, 2e-9), (-1e-9, 4e-9)] {
            let p = Point3::new(x, 0.7, z);
            near(off(&floor, &tilted, p), x.hypot(z), "two planes");
        }
    }
    let wall = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    // The floor turned about `y`: its section passes `(1, 0, 0.75)`.
    let cut = plane(Vec3::new(-0.6, 0.0, 0.8));
    // Across the section there, whose tangent is `y`.
    let p = Point3::new(1.0 + 3e-9, 0.0, 0.75 - 4e-9);
    near(off(&cut, &wall, p), 5e-9, "a plane and a wall");
    // The floor as a spline chart.
    let ends = || {
        geom_core::spline::Knots::<f64>::from(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        )
    };
    let corners = [(-2.0, -2.0), (-2.0, 2.0), (2.0, -2.0), (2.0, 2.0)];
    let sheet = geom::NurbsSurface::new(
        ends(),
        ends(),
        corners.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
        vec![1.0; 4],
    );
    let sheet = geom::Surface::Nurbs(std::sync::Arc::new(sheet.unwrap()));
    let tilted = plane(Vec3::new(-0.3_f64.sin(), 0.0, 0.3_f64.cos()));
    let p = Point3::new(-1e-9, 0.7, 4e-9);
    near(off(&sheet, &tilted, p), 1e-9_f64.hypot(4e-9), "a sheet");
    assert_eq!(off(&floor, &floor, p), None);
}

/// **A chord carries the reading the section table made of the plane.**
/// A frustum's cone cut square to its axis is the axis-normal circle
/// stood in for the section, read square; cut clearly off square, the
/// plane's own ellipse.
#[test]
fn a_chord_carries_the_tables_reading_of_the_plane() {
    let cone = geom::Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            Point3::new(0.0, 0.0, 2.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::unit_x(),
        ),
        geom::ConeSlope::fixture(0.5_f64),
    ));
    let reach = geom_brep::Reach::fixture(Point3::new(0.0, 0.0, 1.0), 1.0);
    for (tilt, want) in [
        (0.0, SectionEndReading::SquareToAxis),
        (0.3, SectionEndReading::OnPlane),
    ] {
        let n = Vec3::new(f64::sin(tilt), 0.0, f64::cos(tilt));
        let cut = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), n, Vec3::unit_y()),
        };
        let got = match section_case(
            FaceKey::default(),
            band(),
            &cut,
            &cone,
            SectionReach::Cone(reach.clone()),
        ) {
            Ok(SectionCase::Conic(c)) => section_end_reading(&SectionCurve::Conic(c)),
            other => panic!("tilt {tilt}: {:?}", other.err()),
        };
        assert_eq!(got, Some(want), "tilt {tilt}");
    }
}

/// **A torus's concentric circles are read square too.** The plane
/// square to a torus's axis is cut in two circles the table stands in for
/// it (`geom_brep::SectionPoseRead::PlaneTorusNormal`), as a cylinder's rim is, so a chord on either
/// carries the square reading. The meridian circles of a plane through
/// the axis carry the plane's own: no pose reaches their pins
/// (`work/honejoin/a-torus-meridian-circle-is-a-stood-in-section-read-on-its-own-plane.md`).
#[test]
fn a_torus_square_to_its_axis_is_read_square() {
    let torus = geom::Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    };
    for (origin, normal, u_ref, want) in [
        (
            Point3::new(0.0, 0.1, 0.0),
            Vec3::unit_y(),
            Vec3::unit_z(),
            SectionEndReading::SquareToAxis,
        ),
        (
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            SectionEndReading::OnPlane,
        ),
    ] {
        let cut = geom::Surface::Plane {
            frame: geom::Frame::new(origin, normal, u_ref),
        };
        match section_case(
            FaceKey::default(),
            band(),
            &cut,
            &torus,
            SectionReach::Unmeasured,
        ) {
            Ok(SectionCase::Loops { loops, .. }) => {
                for curve in &loops {
                    assert_eq!(section_end_reading(curve), Some(want), "{normal:?}");
                }
            }
            other => panic!("{normal:?}: {:?}", other.err()),
        }
    }
}
