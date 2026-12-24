//! **Limb 2 is owed by every `Intersection` carrier of every kind** (C2):
//! a line, circle, ellipse or spiric between two analytic surfaces owes
//! the composite hull bound between its samples, read through its
//! certified enclosing net, exactly as a spline carrier does.
//!
//! The teeth: a closed-form carrier whose stored fields put it off its
//! surface by more than the band's escalation threshold between two
//! schedule samples, while every one of the nine samples (and the
//! witness) reads inside the zero band on the certifier's own meter,
//! refuses on limb 2. The miss is placed between the two samples that
//! straddle the carrier's farthest point from the surface, so the
//! samples read it at a fraction of its peak. The band is chosen from
//! that fraction, measured here, so the row says what it tests rather
//! than leaning on a constant: the samples read under `zero`, the peak
//! lies past `escalate`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf::table;
use crate::shared::tol::band;
use core::f64::consts::PI;
use geom::{Curve3, Surface};
use geom_brep::intersect::{PlaneTorusSection, plane_torus_section};
use geom_brep::{
    AnalyticRung3Refusal, CERT_SAMPLES, CertifyError, EdgeCurve, EdgeCurveSpec,
    EdgeDescriptionSpec, NurbsLane, SurfacePair, implicit_residual, sample_param,
};
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Point3, Vec3};

/// The torus of the spiric rows: centre `(1, 2, 3)`, axis `y`.
fn torus() -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_y(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(0.75, 0.3, geom_core::Tol::witness()),
    }
}

/// The axis-parallel plane `x = 1.1`, off the torus's axis by `0.1`.
fn spiric_plane() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::new(1.1, 2.0, 3.0), Vec3::unit_x(), Vec3::unit_y()),
    }
}

/// One of the two exact ovals `x = 1.1` cuts from [`torus`].
fn spiric() -> Curve3<f64> {
    let section =
        plane_torus_section(&spiric_plane(), &torus(), fixture_lever(1.0), band()).unwrap();
    let PlaneTorusSection::SpiricOvals { s1, .. } = section else {
        panic!("expected the two spiric ovals, got {section:?}");
    };
    s1
}

/// The cylinder `x² + y² = 1` and the plane `z = y·tan φ` through it.
fn ellipse_pair(phi: f64) -> (Surface<f64>, Surface<f64>, Curve3<f64>) {
    let (s, c) = phi.sin_cos();
    let normal = Vec3::new(0.0, -s, c);
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), normal, Vec3::unit_x()),
    };
    let ellipse = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::origin(), normal, Vec3::unit_x()),
        geom_core::Size::fixture(1.0),
        geom_core::Size::fixture(1.0 / c),
    ));
    (cylinder, plane, ellipse)
}

/// The edge `carrier` over `[t0, t1]` as the intersection of `a` and
/// `b`, certified at `band` through the lane.
fn certify(
    a: &Surface<f64>,
    b: &Surface<f64>,
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    band: Band,
) -> Result<EdgeCurve<f64>, CertifyError> {
    let (keys, lookup) = table(vec![a.clone(), b.clone()]);
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(keys[0], keys[1]),
            selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
        },
        carrier: carrier.clone(),
        param_start: t0,
        param_end: t1,
    };
    EdgeCurve::certify(
        spec,
        carrier.eval(t0),
        carrier.eval(t1),
        &lookup,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band,
        NurbsLane::certified(),
    )
}

/// The worst reading the certifier's per-sample meter takes of
/// `carrier` against `a` and `b` over its schedule, the witness included.
fn sampled_max(
    a: &Surface<f64>,
    b: &Surface<f64>,
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
) -> f64 {
    (0..CERT_SAMPLES)
        .map(|i| carrier.eval(sample_param(t0, t1, i)))
        .chain([carrier.mid_point(t0, t1)])
        .map(|p| {
            implicit_residual(a, p)
                .abs()
                .max(implicit_residual(b, p).abs())
        })
        .fold(0.0, f64::max)
}

/// A span whose two middle samples straddle `t = 0`, the farthest
/// point of each perturbed row below, with both its ends well inside
/// the stretch where the miss is smaller than at those two samples.
const SPAN: (f64, f64) = (-7.0 * 1.5 * PI / 16.0, 9.0 * 1.5 * PI / 16.0);

/// The band the teeth rows read at: `zero` just above the samples'
/// worst reading, `escalate` halfway from it to the carrier's true
/// distance at `t = 0`, which the row asserts lies past it.
fn teeth_band(sampled: f64, peak: f64) -> Band {
    let zero = sampled * (1.0 + 1e-3);
    let escalate = 0.5 * (zero + peak);
    assert!(
        zero < escalate && escalate < peak,
        "the samples ({sampled:e}) read a fraction of the peak ({peak:e})"
    );
    Band::new(zero, escalate).unwrap()
}

/// Whether `got` is limb 2's definite refusal against the operand `kind`.
fn refused_on_limb2(got: &Result<EdgeCurve<f64>, CertifyError>, kind: geom::SurfaceKind) -> bool {
    matches!(
        got,
        Err(CertifyError::AnalyticRung3(AnalyticRung3Refusal::Limb {
            operand,
            ..
        })) if *operand == kind
    )
}

/// Every closed-form kind certifies through the lane on the pair that
/// mints it — plane × cylinder ruling, a plane × cone ruling from the
/// apex, plane × cone and plane × torus circles (the per-part axis
/// lever), the tilted plane × cylinder ellipse and the axis-parallel
/// plane × torus spiric.
#[test]
fn every_closed_form_kind_owes_limb_2_through_the_lane() {
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let side = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
    };
    let ruling = Curve3::line(Point3::new(1.0, 0.0, -1.0), geom_core::UnitVec3::exact_z());
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        slope: geom::ConeSlope::fixture_half_angle(PI / 6.0),
    };
    let level = |z: f64| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()),
    };
    let circle = |z: f64, radius: f64| {
        Curve3::circle(
            Point3::new(0.0, 0.0, z),
            Vec3::unit_z(),
            geom_core::Size::fixture(radius),
            Vec3::unit_x(),
        )
    };
    let cone_circle = circle(2.0, 2.0 * (PI / 6.0).tan());
    let flat_torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(0.75, 0.3, geom_core::Tol::witness()),
    };
    let equator = circle(0.0, 1.05);
    let (ecyl, eplane, ellipse) = ellipse_pair(PI / 5.0);
    // A ruling of the cone from its apex, where the cone's metre lever
    // vanishes: the parts near the apex read without it.
    let (sin, cos) = (PI / 6.0).sin_cos();
    let apex_ruling = Curve3::line(
        Point3::origin(),
        geom_core::UnitVec3::checked(Vec3::new(sin, 0.0, cos)),
    );
    let rows = [
        ("ruling", cylinder.clone(), side.clone(), ruling, (0.0, 2.0)),
        (
            "cone ruling from the apex",
            cone.clone(),
            side,
            apex_ruling,
            (0.0, 2.0),
        ),
        ("cone circle", cone, level(2.0), cone_circle, (0.3, 2.9)),
        (
            "torus circle",
            flat_torus,
            level(0.0),
            equator,
            (0.0, 1.5 * PI),
        ),
        ("ellipse", ecyl, eplane, ellipse, SPAN),
        ("spiric", torus(), spiric_plane(), spiric(), SPAN),
    ];
    for (name, a, b, carrier, span) in rows {
        let (keys, lookup) = table(vec![a.clone(), b.clone()]);
        let (t0, t1) = span;
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(keys[0], keys[1]),
                selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
            },
            carrier: carrier.clone(),
            param_start: t0,
            param_end: t1,
        };
        let (start, end) = (carrier.eval(t0), carrier.eval(t1));
        let lane = NurbsLane::certified();
        let edge = EdgeCurve::certify(
            spec,
            start,
            end,
            &lookup,
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            lane,
        )
        .unwrap_or_else(|e| panic!("{name}: the exact carrier certifies: {e:?}"));
        let at_rest = edge
            .recertify(
                start,
                end,
                &lookup,
                geom_brep::ReachBounds::exact(fixture_lever(1.0)),
                band(),
                lane,
            )
            .unwrap_or_else(|e| panic!("{name}: rest re-derives the certificate: {e:?}"));
        assert_eq!(
            format!("{at_rest:?}"),
            format!("{:?}", edge.certificate()),
            "{name}: rest re-derives the door's certificate"
        );
    }
}

/// A spiric whose stored major radius is `δ` past its torus's sits `δ·cos t`
/// off the torus (to second order) and exactly on its plane: the nine
/// samples straddle its farthest point, read inside the zero band, and
/// limb 2 refuses it against the torus.
#[test]
fn a_spiric_off_its_torus_between_samples_refuses_on_limb_2() {
    let Curve3::Spiric {
        frame: carrier_frame,
        ring,
        offset,
    } = spiric()
    else {
        unreachable!("the section's oval is a spiric")
    };
    let major_radius = ring.major_radius();
    let minor_radius = ring.minor_radius();
    let delta = 1e-4;
    let moved = Curve3::Spiric {
        frame: carrier_frame,
        ring: geom::RingTorus::fixture(
            major_radius + delta,
            minor_radius,
            geom_core::Tol::witness(),
        ),
        offset,
    };
    let (tor, plane) = (torus(), spiric_plane());
    let sampled = sampled_max(&tor, &plane, &moved, SPAN);
    let peak = implicit_residual(&tor, moved.eval(0.0)).abs();
    let got = certify(&tor, &plane, &moved, SPAN, teeth_band(sampled, peak));
    assert!(
        refused_on_limb2(&got, geom::SurfaceKind::Torus),
        "limb 2 against the torus refuses the moved spiric: {got:?}"
    );
}

/// An ellipse whose stored `semi_u` is `δ` past the cylinder's radius
/// sits `δ·cos² θ` off the cylinder and exactly on its plane: the same
/// teeth as the spiric's. The ellipse's residual against a quadric is a
/// trigonometric polynomial of degree 2, so the samples bound it up to
/// a fixed factor and no ellipse is far off between samples while near
/// on all nine; the factor is what the band reads past here.
#[test]
fn an_ellipse_off_its_cylinder_between_samples_refuses_on_limb_2() {
    let (cylinder, plane, ellipse) = ellipse_pair(PI / 5.0);
    let Curve3::Ellipse(conic_k) = ellipse else {
        unreachable!("built as an ellipse")
    };
    let frame = conic_k.frame();
    let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
    let moved = Curve3::Ellipse(geom::Ellipse::new(
        frame,
        geom_core::Size::fixture(semi_u + 1e-4),
        geom_core::Size::fixture(semi_v),
    ));
    let sampled = sampled_max(&cylinder, &plane, &moved, SPAN);
    let peak = implicit_residual(&cylinder, moved.eval(0.0)).abs();
    let got = certify(&cylinder, &plane, &moved, SPAN, teeth_band(sampled, peak));
    assert!(
        refused_on_limb2(&got, geom::SurfaceKind::Cylinder),
        "limb 2 against the cylinder refuses the moved ellipse: {got:?}"
    );
}

/// The band of a run at the configured least `ε`, the gate's finest
/// row (the session-box door reads a carrier's stored extent against
/// the box itself there, so a part at its edge is read).
fn fine_band() -> Band {
    let eps = test_utils::least_eps();
    Band::new(eps, 10.0 * eps).unwrap()
}

/// `p` moved by `d`.
fn moved(p: Point3<f64>, d: Vec3<f64>) -> Point3<f64> {
    p + d
}

/// **Limb 2 reads a part the same wherever it sits.** The net is framed
/// at each operand before anything is combined, so its controls round at
/// their distance from the operand's origin: a plane × cylinder circle,
/// ellipse and ruling certify at the gate's finest band at the origin
/// and moved 999 m along every axis, where each stands within the
/// session box by half a metre (and where a net enclosed in world
/// coordinates bounded about 1e-12 m and escalated). Moved 1 km, each
/// reaches half a metre past the box, and certification refuses it
/// there, by the box, before limb 2 reads anything.
#[test]
fn a_part_moved_to_the_boxs_edge_reads_as_at_the_origin() {
    for d in [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(999.0, -999.0, 999.0),
        Vec3::new(1000.0, -1000.0, 1000.0),
    ] {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(moved(Point3::origin(), d), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        let cap = Surface::Plane {
            frame: geom::Frame::new(
                moved(Point3::new(0.0, 0.0, 0.25), d),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
        };
        let rim = Curve3::circle(
            moved(Point3::new(0.0, 0.0, 0.25), d),
            Vec3::unit_z(),
            geom_core::Size::fixture(0.5),
            Vec3::unit_x(),
        );
        let side = Surface::Plane {
            frame: geom::Frame::new(moved(Point3::origin(), d), Vec3::unit_y(), Vec3::unit_x()),
        };
        let ruling = Curve3::line(
            moved(Point3::new(0.5, 0.0, 0.0), d),
            geom_core::UnitVec3::exact_z(),
        );
        let (s, c) = (PI / 5.0).sin_cos();
        let tilted = Surface::Plane {
            frame: geom::Frame::new(
                moved(Point3::origin(), d),
                Vec3::new(0.0, -s, c),
                Vec3::unit_x(),
            ),
        };
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                moved(Point3::origin(), d),
                Vec3::new(0.0, -s, c),
                Vec3::unit_x(),
            ),
            geom_core::Size::fixture(0.5),
            geom_core::Size::fixture(0.5 / c),
        ));
        let rows = [
            ("rim", &cylinder, &cap, &rim, (0.0, 1.5 * PI)),
            ("ruling", &cylinder, &side, &ruling, (0.0, 0.5)),
            ("ellipse", &cylinder, &tilted, &ellipse, SPAN),
        ];
        for (name, a, b, carrier, span) in rows {
            let got = certify(a, b, carrier, span, fine_band());
            let past = d.x == 1000.0;
            assert!(
                if past {
                    matches!(got, Err(CertifyError::OutsideSessionBox { .. }))
                } else {
                    got.is_ok()
                },
                "{name} moved by {d:?}: {got:?}"
            );
        }
    }
}

/// A band of `2e-13`, below the least `ε` a run admits: the rows below
/// read a stall the least admitted `ε` no longer meets (there both edges
/// certify). A `Band` is built past the run's doors
/// (`work/oneround/rows-construct-bands-below-the-admission-floor-directly.md`).
fn below_the_floor() -> Band {
    Band::new(2e-13, 2e-12).unwrap()
}

/// Limb 2's kernel limit on `got`: its operand, bound, stop and extent.
fn kernel_limit(
    got: &Result<EdgeCurve<f64>, CertifyError>,
) -> Option<(geom::SurfaceKind, f64, geom_brep::HullStop, f64)> {
    match got {
        Err(CertifyError::AnalyticRung3(AnalyticRung3Refusal::KernelLimit {
            operand,
            bound,
            stop,
            extent,
            ..
        })) => Some((*operand, *bound, *stop, *extent)),
        _ => None,
    }
}

/// `unit(v)`.
fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v / v.norm()
}

/// **A line between planes across the session box, at a band under the
/// least admitted `ε`, is the kernel's limit**: two skew planes cross on a line
/// through `(0.3, −0.2, 0.1)`, and the edge runs 1200 m either way along
/// it, every coordinate inside the box. Its distance from each plane is
/// affine along it, so the sup is at an end, and each end's distance is
/// measured in certification arithmetic, the data lifted through its
/// certified brackets. That enclosure reaches zero, so it is only an
/// upper bound, which says nothing about the input, and the composite's
/// stall stands: the kernel's limit
/// ([`AnalyticRung3Refusal::KernelLimit`]) on the stall, never the
/// measured escalation. Red under an ends rule read in round-to-nearest
/// `f64`, and under one that escalates on an end enclosure reaching
/// zero.
#[test]
fn a_line_across_the_box_between_planes_refuses_as_the_kernel_limit() {
    let at = Point3::new(0.3, -0.2, 0.1);
    let (n1, n2) = (
        unit(Vec3::new(1.0, 2.0, 3.0)),
        unit(Vec3::new(-2.0, 1.0, 0.5)),
    );
    let plane = |n: Vec3<f64>| Surface::Plane {
        frame: geom::Frame::new(at, n, unit(n.cross(Vec3::unit_z()))),
    };
    let line = Curve3::line(at, geom::stated_direction(unit(n1.cross(n2))));
    let got = certify(
        &plane(n1),
        &plane(n2),
        &line,
        (-1200.0, 1200.0),
        below_the_floor(),
    );
    let stop = kernel_limit(&got).map(|(_, _, stop, _)| stop);
    assert_eq!(stop, Some(geom_brep::HullStop::Stall), "{got:?}");
}

/// **An edge across the box stops on the stall, and its story names
/// that stop and claims no lever**: a ruling of a skew cylinder, where
/// a plane through its axis cuts it, 1200 m either way from
/// `(0.3, −0.2, 0.1)` at a band under the least admitted `ε`. Limb 2's bound cannot
/// clear the band against the plane, which the limbs read first; the
/// rounds stall, and the refusal is the kernel's approximation limit,
/// never a miss, read over the edge's extent. Its story says the
/// halving stopped lowering the bound and names loosening as the last
/// resort. The far half of the edge, a shorter edge, keeps the whole
/// edge's bound, so no story names shorter edges.
#[test]
fn an_edge_across_the_box_refuses_as_the_kernel_limit_on_the_stall() {
    let at = Point3::new(0.3, -0.2, 0.1);
    let axis = unit(Vec3::new(1.0, 2.0, 3.0));
    let across = unit(axis.cross(Vec3::unit_z()));
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(at, axis, across),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(at, unit(axis.cross(across)), axis),
    };
    let line = Curve3::line(at + across, geom::stated_direction(axis));
    let got = certify(
        &cylinder,
        &plane,
        &line,
        (-1200.0, 1200.0),
        below_the_floor(),
    );
    let Some((operand, bound, stop, extent)) = kernel_limit(&got) else {
        panic!("the kernel's limit: {got:?}");
    };
    assert_eq!(operand, geom::SurfaceKind::Plane);
    assert_eq!(stop, geom_brep::HullStop::Stall);
    assert!(
        bound > below_the_floor().zero(),
        "the bound does not clear the band: {bound:e}"
    );
    assert!((2399.0..2401.0).contains(&extent), "the extent: {extent}");
    let ending = got
        .unwrap_err()
        .ending(geom_brep::recourse::Reading::Build)
        .unwrap_or_default();
    assert!(
        ending.contains("stopped lowering the bound")
            && ending.contains(geom_core::KERNEL_LIMIT_RECOURSE)
            && !ending.contains("shorter"),
        "{ending}"
    );
    let half = certify(&cylinder, &plane, &line, (600.0, 1200.0), below_the_floor());
    let Some((_, half_bound, ..)) = kernel_limit(&half) else {
        panic!("the far half is the kernel's limit too: {half:?}");
    };
    assert!(
        half_bound >= bound,
        "the far half keeps the whole edge's bound: {half_bound:e} against {bound:e}"
    );
}

/// **A Villarceau arc the rounds cannot finish stops on the work, and its
/// story says so**: `R = 800`, `r = 0.05`, over `(0.25, 1.75)` at the
/// least admitted ε. The work budget (`SSI_HULL_WORK`) ends the rounds
/// before they stall, and the kernel limit carries that stop to its
/// story. Red if the payload drops the stop the rounds returned. Which
/// of the two stops ends a refused arc turns on its nets (`R = 500`
/// stalls), so a change to the nets may move this row to another arc.
#[test]
fn a_thin_torus_villarceau_arc_refuses_as_the_kernel_limit_on_the_work() {
    let (big, small) = (800.0_f64, 0.05_f64);
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
    };
    let tilt = (small / big).asin();
    let (m, u) = (
        Vec3::new(-tilt.sin(), 0.0, tilt.cos()),
        Vec3::new(tilt.cos(), 0.0, tilt.sin()),
    );
    let bitangent = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), m, u),
    };
    let outer = Curve3::circle(
        Point3::new(0.0, small, 0.0),
        m,
        geom_core::Size::fixture(big),
        u,
    );
    let got = certify(&torus, &bitangent, &outer, (0.25, 1.75), fine_band());
    let stop = kernel_limit(&got).map(|(_, _, stop, _)| stop);
    assert_eq!(stop, Some(geom_brep::HullStop::Work), "{got:?}");
    let ending = got
        .unwrap_err()
        .ending(geom_brep::recourse::Reading::Build)
        .unwrap_or_default();
    assert!(ending.contains("ran out of work"), "{ending}");
}

/// **A thin torus's circles certify through its composite**: on a torus
/// with `R/r = 50`, at the gate's finest band, a Villarceau arc, which no
/// closed form of the within-band reader reads, certifies through limb
/// 2's composite, posed about the tube's core. So does the circle where
/// a level plane cuts the same torus, coaxial with it.
#[test]
fn a_thin_torus_circle_certifies_through_its_composite() {
    let (big, small) = (10.0_f64, 0.2_f64);
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
    };
    let level = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.1), Vec3::unit_z(), Vec3::unit_x()),
    };
    let coaxial = Curve3::circle(
        Point3::new(0.0, 0.0, 0.1),
        Vec3::unit_z(),
        geom_core::Size::fixture(big + 0.03_f64.sqrt()),
        Vec3::unit_x(),
    );
    let read = certify(&torus, &level, &coaxial, (0.25, 1.75), fine_band());
    assert!(read.is_ok(), "the coaxial circle: {read:?}");
    let tilt = (small / big).asin();
    let (m, u) = (
        Vec3::new(-tilt.sin(), 0.0, tilt.cos()),
        Vec3::new(tilt.cos(), 0.0, tilt.sin()),
    );
    let bitangent = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), m, u),
    };
    let outer = Curve3::circle(
        Point3::new(0.0, small, 0.0),
        m,
        geom_core::Size::fixture(big),
        u,
    );
    let got = certify(&torus, &bitangent, &outer, (0.25, 1.75), fine_band());
    assert!(got.is_ok(), "the Villarceau arc: {got:?}");
}

/// The lemon sheet `R = −½, r = 1` about `z` through the origin, its
/// apexes at `(0, 0, ±√3/2)`, and the plane `y = 0` through its axis.
fn lemon_and_its_meridian_plane() -> (Surface<f64>, Surface<f64>) {
    let sheet = Surface::Spindle {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        sheet: geom::SpindleSheet::fixture(-0.5, 1.0, geom_core::Tol::witness()),
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
    };
    (sheet, plane)
}

/// The unit circle about `(c, 0, 0)` in `y = 0`, from `+x` toward `+z`.
fn meridian(c: f64) -> Curve3<f64> {
    Curve3::Circle(geom::Circle::new(
        geom::Frame::new(Point3::new(c, 0.0, 0.0), -Vec3::unit_y(), Vec3::unit_x()),
        geom_core::Size::fixture(1.0),
    ))
}

/// **Limb 2 against a sheet reads that sheet up to its apexes.** The
/// lemon's meridian from one apex to the other (the arc of the circle
/// about `(−½, 0, 0)` with `|t| ≤ π/3`) certifies, its parts at the
/// apexes read by their distance from the apex. The other sheet's
/// meridian through the same two apexes (the circle about `(½, 0, 0)`,
/// `|t| ≤ 2π/3`), and its last micro-radian before the upper apex, lie
/// on the torus's implicit form, where `|f|` reads zero; limb 2 refuses
/// them against the sheet, its bound the distance from an apex. It
/// reads no floor, as its floors are the implicit form's. Reading `|f|` at the apexes, as the cone's
/// reading does, passes both.
#[test]
fn limb_2_against_a_sheet_reads_that_sheet_up_to_its_apexes() {
    let (sheet, plane) = lemon_and_its_meridian_plane();
    let third = PI / 3.0;
    let limbs =
        |c: f64, span| geom_brep::analytic_edge_limbs(&meridian(c), span, &sheet, &plane, band());
    let own = limbs(-0.5, (-third, third));
    assert!(own.is_ok(), "the lemon's own meridian: {own:?}");
    for (what, span) in [
        ("the other sheet's meridian", (-2.0 * third, 2.0 * third)),
        ("its last micro-radian", (2.0 * third - 1e-6, 2.0 * third)),
    ] {
        let got = limbs(0.5, span);
        assert!(
            matches!(
                got,
                Err(AnalyticRung3Refusal::KernelLimit {
                    operand: geom::SurfaceKind::Spindle,
                    ..
                })
            ),
            "{what}: {got:?}"
        );
    }
}

/// **Past a thin lemon's apex, limb 2 reads the sheet, not its circle.**
/// The lemon `R = −0.999, r = 1` (apexes at `z = ±h`, `h ≈ 0.0447`), and
/// a segment of the line `x = 3·10⁻⁵, y = 0` from `z = h + 5·10⁻⁴` up
/// `10⁻⁵`, above the upper apex beside the axis. The lever is positive
/// there and the meridian circle passes within `6·10⁻⁵` of every point,
/// but the circle's nearest points lie across the axis, past the apex;
/// the sheet's nearest point is the apex itself, `5·10⁻⁴` away. At a band
/// whose zero is `10⁻⁴` and whose threshold is `3·10⁻⁴`, the side check
/// (`|m − r|·|R| ≤ r·ρ`) is what refuses it: without it, the circle's
/// distance would clear the band.
#[test]
fn past_a_thin_lemons_apex_limb_2_reads_the_sheet_not_its_circle() {
    let (major, minor) = (-0.999_f64, 1.0_f64);
    let h = geom::sheet_apex(major, minor).height;
    let sheet = Surface::Spindle {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        sheet: geom::SpindleSheet::fixture(major, minor, geom_core::Tol::witness()),
    };
    let (_, plane) = lemon_and_its_meridian_plane();
    let line = Curve3::Line(geom::Line {
        origin: Point3::new(3e-5, 0.0, h + 5e-4),
        dir: geom_core::UnitVec3::exact_z(),
    });
    let band = Band::new(1e-4, 3e-4).unwrap();
    let got = geom_brep::analytic_edge_limbs(&line, (0.0, 1e-5), &sheet, &plane, band);
    assert!(
        matches!(
            got,
            Err(AnalyticRung3Refusal::KernelLimit {
                operand: geom::SurfaceKind::Spindle,
                ..
            })
        ),
        "{got:?}"
    );
}

/// **Limb 2 against a horn reads the sheet up to its cusp.** The horn
/// `R = r = 1` (its cusp at the centre) and its meridian, the circle
/// about `(1, 0, 0)`, from its top to the cusp on either side
/// (`π/2 ≤ t ≤ π` and `−π ≤ t ≤ −π/2`), certify at a band whose zero
/// is `10⁻⁹` and at one whose zero is `10⁻¹²`. Beside the cusp the sheet
/// runs at `ρ ≈ z²/2`, tangent to the axis, and only the reading at a
/// part's own height (`Meters::certified`) reaches the band there. This
/// row holds that it reaches it; what pins the reading's tightness is
/// `envelope_lemma_fuzz`'s two static horn rows, and its soundness the
/// sheet fuzzes (a circle off the horn is refused by the distance floor
/// before any reading is asked).
#[test]
fn limb_2_against_a_horn_reads_the_sheet_up_to_its_cusp() {
    let horn = Surface::Spindle {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        sheet: geom::SpindleSheet::fixture(1.0, 1.0, geom_core::Tol::witness()),
    };
    let (_, plane) = lemon_and_its_meridian_plane();
    for band in [
        Band::new(1e-9, 3e-9).unwrap(),
        Band::new(1e-12, 3e-12).unwrap(),
    ] {
        for span in [(PI / 2.0, PI), (-PI, -PI / 2.0)] {
            let own = geom_brep::analytic_edge_limbs(&meridian(1.0), span, &horn, &plane, band);
            assert!(
                own.is_ok(),
                "band {band:?}, the horn's meridian over {span:?}: {own:?}"
            );
        }
    }
}

/// **A wide apple's pcurves name `v` as its chart does.** The apple
/// `R = 0.8, r = 1` (`v* ≈ 2.50`, past `π − 1`): each parallel's pcurve
/// and each meridian arc's, at its midpoint, reads the same `v` as
/// `chart_point` at the same point, below `1 − π` as above it. Both name a
/// sheet's tube angle in `Window::Sheet`.
#[test]
fn a_wide_apples_pcurves_name_v_as_its_chart_does() {
    let (major, minor) = (0.8_f64, 1.0_f64);
    let sheet = Surface::Spindle {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        sheet: geom::SpindleSheet::fixture(major, minor, geom_core::Tol::witness()),
    };
    let band = Band::new(1e-9, 3e-9).unwrap();
    let at = |v: f64| Point3::new(major + minor * v.cos(), 0.0, minor * v.sin());
    for v in [-2.45_f64, -2.4, -2.2, -2.0, -1.0, 1.0, 2.2, 2.4, 2.45] {
        let parallel = Curve3::circle(
            Point3::new(0.0, 0.0, minor * v.sin()),
            Vec3::unit_z(),
            geom_core::Size::fixture(major + minor * v.cos()),
            Vec3::unit_x(),
        );
        let pcurve = geom_brep::chart_pcurve(&parallel, &sheet, band)
            .unwrap_or_else(|e| panic!("the parallel at {v}: {e:?}"));
        let chart = sheet.chart_point(at(v), band).unwrap().uv.y;
        let placed = pcurve.eval(0.0).y;
        assert!(
            (placed - chart).abs() <= 1e-9,
            "the parallel at {v}: its pcurve names v = {placed}, the chart {chart}"
        );
    }
    for (t0, t1) in [
        (-2.45, -2.3),
        (-2.4, -1.0),
        (-2.4, -2.2),
        (-1.0, 1.0),
        (1.0, 2.4),
    ] {
        let pcurve = geom_brep::chart_pcurve_over(&meridian(major), t0, t1, &sheet, band)
            .unwrap_or_else(|e| panic!("the meridian over [{t0}, {t1}]: {e:?}"));
        let mid = 0.5 * (t0 + t1);
        let chart = sheet.chart_point(at(mid), band).unwrap().uv.y;
        let placed = pcurve.eval(mid).y;
        assert!(
            (placed - chart).abs() <= 1e-9,
            "the meridian over [{t0}, {t1}]: its pcurve names v = {placed} at {mid}, the chart {chart}"
        );
    }
}
