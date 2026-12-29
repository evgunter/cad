//! **A sweep that builds no wall of an ellipse arc refuses it, typed and
//! as unbuilt**: every one but a revolve of an arc that sweeps a
//! spheroid. The profile is valid, so no door calls it a fault of the
//! input, and each names what it cannot make yet: the wall an ellipse
//! arc sweeps.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{ArcSweep, Decide, Ellipse2, Interval, Point2, Point3, Real, Tol, UnitVec2, Vec2};
use profile::{
    Profile, ProfileLoop, RawLoop, Segment, SketchPlane, Stretched, ValidatedProfile, start,
};
use sweep::{
    EllipseOffAxis, ExtrudeError, ExtrudeSide, Extrusion, LoftError, PathLeg, PathSweepError,
    ProfileRefusal, Revolution, RevolveAxis, RevolveError, ScrewSection, ScrewSweepError,
    SegmentError, SketchSegment, SkinError,
};

/// The whole 2:1 ellipse along x about `(x, 0)`.
fn oval(x: f64) -> ProfileLoop<f64> {
    let ellipse = Ellipse2 {
        centre: Point2::new(x, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u: 0.02,
        semi_v: 0.01,
        sweep: TAU,
    };
    RawLoop::new([(Point2::new(x + 0.02, 0.0), Segment::Ellipse(ellipse))])
}

fn validated<T: geom::StoresFoot>(lp: ProfileLoop<T>) -> ValidatedProfile<T> {
    Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("a whole ellipse is a valid profile")
}

/// Every refusal says that the kernel does not make this yet, and says
/// nothing against the profile.
fn honest(refused: &dyn core::fmt::Display) {
    let said = refused.to_string();
    assert!(said.contains("ellipse arc"), "{said}");
    assert!(said.contains("yet"), "it is unbuilt, and says so: {said}");
    assert!(said.contains("Recourse:"), "{said}");
    for blame in ["invalid", "inconsistent", "disagree", "degenerate", "wrong"] {
        assert!(
            !said.contains(blame),
            "{blame:?} blames the profile: {said}"
        );
    }
}

/// An arc too flat to bow, on an ellipse a hundred metres from its
/// vertices, is refused as a profile and so never reaches a sweep.
#[test]
fn a_flat_arc_off_its_vertices_never_reaches_a_sweep() {
    let elsewhere = Ellipse2 {
        centre: Point2::new(100.0, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u: 1.0,
        semi_v: 0.5,
        sweep: Tol::witness().eps().sqrt(),
    };
    let table = RawLoop::new([
        (Point2::new(1.0, 0.0), Segment::Ellipse(elsewhere)),
        (Point2::new(0.0, 5.0), Segment::Line),
        (Point2::new(-5.0, 0.0), Segment::Line),
    ]);
    let got = Profile::new(SketchPlane::xy(), vec![table]).validate(Tol::witness());
    assert!(
        matches!(got, Err(profile::ProfileError::InconsistentEllipse { .. })),
        "{:?}",
        got.map(|_| ())
    );
}

#[test]
fn an_extrusion_refuses() {
    fn read<T: Decide + topo::AtRestPolicy>(vp: &ValidatedProfile<T>) {
        let got = sweep::extrude(
            vp,
            Extrusion::straight(T::from_f64(0.1), ExtrudeSide::Along),
            Tol::witness(),
        );
        let Err(refused) = got else {
            panic!("an ellipse has no extruded wall");
        };
        assert!(
            matches!(
                refused,
                ExtrudeError::EllipseUnbuilt {
                    loop_index: 0,
                    segment_index: 0
                }
            ),
            "{refused:?}"
        );
        honest(&refused);
    }
    read(&validated(oval(0.1)));
    read(&validated(oval(0.1).fixture_at(Interval::from_f64)));
}

/// Whole, clear of the axis: refused for the wall that is not built, by
/// what keeps it from being a spheroid. Whole and across it, on centre and
/// off: refused as crossing it, whatever wall it would have.
#[test]
fn a_revolution_refuses_an_ellipse_off_its_axis() {
    let up = Vec2::new(0.0, 1.0);
    for (name, x, dir, off) in [
        ("clear of the axis", 0.1, up, Some(EllipseOffAxis::Centre)),
        ("across it", 0.005, up, None),
        ("centred on it and askew", 0.0, Vec2::new(1.0, 1.0), None),
    ] {
        for revolution in [Revolution::Full, Revolution::Partial(1.0)] {
            let axis = RevolveAxis {
                origin: Point2::new(0.0, 0.0),
                dir,
            };
            let got = sweep::revolve(&validated(oval(x)), axis, revolution, Tol::witness());
            let Err(refused) = got else {
                panic!("{name}, {revolution:?}: that ellipse has no revolved wall");
            };
            let said = match refused {
                RevolveError::EllipseUnbuilt {
                    loop_index: 0,
                    segment_index: 0,
                    off,
                } => Some(off),
                RevolveError::ArcCrossesAxis {
                    loop_index: 0,
                    segment_index: 0,
                } => None,
                _ => panic!("{name}, {revolution:?}: {refused:?}"),
            };
            assert_eq!(said, off, "{name}, {revolution:?}");
            if off.is_some() {
                honest(&refused);
            }
        }
    }
}

/// Beside the axis and across it, and centred on an axis it is drawn
/// beside: refused before anything is asked of where the section stands.
#[test]
fn a_screw_refuses_however_its_section_stands() {
    let beside = |profile| ScrewSection::Beside {
        profile,
        axis: RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
    };
    let across = |profile| ScrewSection::Across {
        profile,
        at: Point2::new(0.0, 0.0),
    };
    let (clear, centred) = (validated(oval(0.1)), validated(oval(0.0)));
    for section in [beside(&clear), beside(&centred), across(&centred)] {
        let got = sweep::screw_sweep(section, 0.1, sweep::ScrewExtent::Turns(1.0), Tol::witness());
        let Err(refused) = got else {
            panic!("an ellipse has no wall along a screw");
        };
        assert!(
            matches!(
                refused,
                ScrewSweepError::EllipseUnbuilt { segment }
                    if (segment.loop_index, segment.segment) == (0, 0)
            ),
            "{refused:?}"
        );
        honest(&refused);
    }

    // An outline is no profile, and its legs are read as they were drawn.
    let tol = Tol::witness();
    let outline = start(Point2::new(0.02, 0.0))
        .line_to(Point2::new(0.02, 0.01), tol)
        .unwrap()
        .ellipse_to(
            Stretched {
                c: Point2::new(0.02, 0.02),
                along: Vec2::new(1.0, 0.0),
                factor: 0.5,
                winding: ArcSweep::Ccw,
                p: Point2::new(0.02, 0.03),
            },
            tol,
        )
        .unwrap()
        .line_to(Point2::new(0.02, 0.05), tol)
        .unwrap()
        .end(tol)
        .unwrap()
        .chain;
    let around = ScrewSection::Around {
        outline: &outline,
        plane: SketchPlane::xy(),
        axis: RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
    };
    let refused = sweep::screw_sweep(around, 0.05, sweep::ScrewExtent::Turns(1.0), tol)
        .map(drop)
        .unwrap_err();
    assert!(
        matches!(
            refused,
            ScrewSweepError::EllipseUnbuilt { segment } if (segment.loop_index, segment.segment) == (0, 1)
        ),
        "{refused:?}"
    );
    honest(&refused);
}

/// Whether `refused` is a section's segment that has no curve yet.
fn is_unbuilt_section(refused: &SkinError) -> bool {
    let (SkinError::Section { source, .. } | SkinError::Profile(source)) = refused else {
        return false;
    };
    matches!(
        source,
        ProfileRefusal::Segment(SegmentError::EllipseUnbuilt)
    )
}

#[test]
fn a_loft_and_a_sweep_along_a_curve_refuse() {
    let tol = Tol::witness();
    let at = |z: f64| SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    let read = |name: &str, got: Result<(), LoftError>| {
        let Err(LoftError::Skin(refused)) = &got else {
            panic!("{name}: {got:?}");
        };
        assert!(is_unbuilt_section(refused), "{name}: {refused:?}");
        honest(refused);
    };
    let sections = [vec![oval(0.0)], vec![oval(0.0)]];
    let places = [at(0.0), at(0.1)];
    let lofted = sweep::loft_body(&sections, &places, &sweep::LoftMatch::InOrder, 1, tol);
    read("loft_body", lofted.map(|_| ()));
    let profiles = [validated(oval(0.0)), validated(oval(0.0))];
    let lofted = sweep::loft_profiles(
        &profiles,
        &sweep::LoftEnds::default(),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    );
    read("loft_profiles", lofted.map(|_| ()));

    let path = sweep::segment_curve(SketchSegment::Line(
        geom_brep::SketchLine::through(Point2::new(0.0, 0.0), Point2::new(1.0, 0.0))
            .expect("two distinct points"),
    ))
    .expect("a straight path");
    let swept = sweep::sweep_body(&[oval(0.0)], at(0.0), &path, 3, 1, tol);
    read("sweep_body", swept.map(|_| ()));
}

#[test]
fn a_sweep_along_a_chain_refuses() {
    let legs = [PathLeg::Line { length: 0.1 }];
    let got = sweep::path_sweep(&validated(oval(0.0)), &legs, Tol::witness());
    let Err(refused) = got else {
        panic!("an ellipse has no swept wall");
    };
    assert!(
        matches!(
            refused,
            PathSweepError::Section {
                source: ExtrudeError::EllipseUnbuilt { .. }
            }
        ),
        "{refused:?}"
    );
    honest(&refused);
}

/// The segment's own conversion to a curve, which a path or a section
/// reads it by.
#[test]
fn a_segments_curve_refuses() {
    let ellipse = Ellipse2 {
        centre: Point2::new(0.0, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u: 2.0,
        semi_v: 1.0,
        sweep: 1.0,
    };
    let a = Point2::new(2.0, 0.0);
    let b = ellipse.landing(a);
    let got = sweep::segment_curve(SketchSegment::Ellipse { a, b, ellipse });
    assert!(matches!(got, Err(SegmentError::EllipseUnbuilt)), "{got:?}");
}
