//! **The localization keeps every meeting, and an edge is cleared only
//! when it is clear, whatever order an ellipse's semi-axes are stored
//! in.**
//!
//! `geom::Curve3::Ellipse` certifies its semi-axes positive and not
//! ordered: an ellipse stored minor first names the same curve through
//! a `u_ref` along its minor axis, and STEP import stores the semi-axes
//! as written. Each ellipse row here runs the same geometric ellipse in
//! both storages, so a bound read off one field (the larger is `major`)
//! reds one of the pair whichever field it reads. The torus-axis row
//! pins a piece whose middle lies on the axis, where the closed-form
//! foot divides by zero.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom_core::scalar_map::Included as _;

use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::{Band, Point3, Tol, Vec3};

use super::{Walk, edge_clear_of_ball, parting, reach};
use crate::body::Body;
use crate::boolean::face_reading::{BallHolds, MedialDistance, ball_against_face};
use crate::boxes;
use crate::entity::EdgeKey;
use crate::euler::MevSite;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};

/// The localization alone: the span's clusters with no piece settled by
/// its ball, as the walk reads the carrier.
fn clusters(
    surface: &Surface<f64>,
    carrier: &Curve3<f64>,
    (speed, bend): (geom_core::SupSpeed<f64>, f64),
    rho: MedialDistance<f64>,
    span: (f64, f64),
    band: Band,
) -> Option<Vec<(f64, f64)>> {
    let walk = Walk {
        carrier,
        surface,
        speed,
        bend,
        rho,
        floor: geom_core::bisect::tangency_floor(parting(rho, bend), band.escalate_width()),
        ends: vec![carrier.eval(span.0), carrier.eval(span.1)],
        band,
    };
    walk.clusters(span, |_| Ok(BallHolds::Unsaid))
        .expect("no piece is read against a face")
}

/// The off-face reading of the span `carrier(span)` over its whole
/// length.
fn off_face(
    body: &Body<f64>,
    face: crate::entity::FaceKey,
    surface: &Surface<f64>,
    carrier: &Curve3<f64>,
    span: (f64, f64),
    band: Band,
) -> Result<bool, crate::boolean::BooleanError> {
    let whole = geom_brep::curve_pair::Span::new(carrier, span);
    super::off_face(body, face, surface, &whole, span, band)
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The rates [`clusters`] reads: the speed bound and the curvature bound.
fn rates(c: &Curve3<f64>) -> (geom_core::SupSpeed<f64>, f64) {
    (
        geom::carrier_speed::speed_sup(c),
        geom::carrier_speed::curvature_hi(c),
    )
}

/// The ellipse about `center` in the plane normal to the unit `axis`,
/// with semi-axis `a` along the unit `along` (square to `axis`) and `b`
/// along `axis × along`. It is stored with `a` in `major` (so `u_ref` is
/// `along`) or, `b_in_major`, with `b` there (so `u_ref` is
/// `axis × along`, and the parameter runs a quarter turn behind the
/// other storage's, [`param`]).
fn ellipse_in(
    center: Point3<f64>,
    axis: Vec3<f64>,
    along: Vec3<f64>,
    (a, b): (f64, f64),
    b_in_major: bool,
) -> Curve3<f64> {
    let (major, minor, u_ref) = if b_in_major {
        (b, a, axis.cross(along))
    } else {
        (a, b, along)
    };
    Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(center, axis, u_ref),
        geom_core::Size::fixture(major),
        geom_core::Size::fixture(minor),
    ))
}

/// [`ellipse_in`] in the plane `z = 0` about the origin, `a` along x.
fn ellipse(a: f64, b: f64, b_in_major: bool) -> Curve3<f64> {
    ellipse_in(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
        (a, b),
        b_in_major,
    )
}

/// The parameter of [`ellipse_in`]'s storage at the point the
/// `a`-in-`major` storage reaches at `t`.
fn param(t: f64, b_in_major: bool) -> f64 {
    if b_in_major { t - FRAC_PI_2 } else { t }
}

/// **A small sphere crossed twice by an ellipse keeps both crossings,
/// in either storage.** The sphere (radius 0.02) is centred 0.01 off
/// the curve, so the ellipse dips 0.01 into it and crosses it
/// transversally twice, one crossing either side of the point nearest
/// its centre: a sound localization holds a cluster on each side. The
/// ellipses are long (axis ratios up to 40), so a speed bound read off
/// the smaller semi-axis under-states arc length by that ratio and
/// clears pieces that hold the crossings.
#[test]
fn an_ellipse_keeps_its_crossings_in_either_storage() {
    for (a, b) in [(1.0, 0.1), (2.0, 0.05), (1.0, 0.3)] {
        for k in 0..20 {
            let tc = 0.3 + 0.12 * f64::from(k);
            let p = ellipse(a, b, false).eval(tc);
            let s = Surface::Sphere {
                frame: geom::Frame::new(
                    p + Vec3::new(0.0, 0.0, 0.01),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(0.02, geom_core::Tol::witness()),
            };
            for b_in_major in [false, true] {
                let c = ellipse(a, b, b_in_major);
                let t = param(tc, b_in_major);
                assert!((c.eval(t) - p).norm() < 1e-12, "the storages agree");
                let span = (param(0.0, b_in_major), param(3.0, b_in_major));
                let found = clusters(&s, &c, rates(&c), reach(&s).unwrap(), span, band())
                    .expect("localizes within the budgets");
                assert!(
                    found.iter().any(|&(_, hi)| hi <= t) && found.iter().any(|&(lo, _)| lo >= t),
                    "a = {a}, b = {b}, b_in_major = {b_in_major}, tc = {tc}: a crossing either \
                     side of {t}, got {found:?}"
                );
            }
        }
    }
}

/// **A line over a torus's axis, tangent to its top twice, localizes
/// both touches.** The span `x ∈ [−3, 3]` at height `r` over the
/// `R = 2, r = 1/2` torus has its middle on the axis, where the foot
/// is undefined: that piece decides nothing and is cut, and the touches
/// at `x = ±2` each keep a cluster.
#[test]
fn a_span_whose_middle_is_on_the_torus_axis_localizes_both_touches() {
    let s = Surface::Torus {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    };
    let c = Curve3::line(
        Point3::new(0.0, 0.0, 0.5),
        geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
    );
    let found = clusters(&s, &c, rates(&c), reach(&s).unwrap(), (-3.0, 3.0), band())
        .expect("localizes within the budgets");
    for touch in [-2.0, 2.0] {
        assert!(
            found.iter().any(|&(lo, hi)| lo <= touch && touch <= hi),
            "the touch at x = {touch} keeps a cluster: {found:?}"
        );
    }
}

/// The section of the unit cylinder about z by the plane through the
/// origin tilted π/3 from z towards x: the ellipse with semi-axis 2
/// along the plane's steepest descent and 1 along y.
fn section(b_in_major: bool) -> Curve3<f64> {
    let tilt = core::f64::consts::FRAC_PI_3;
    ellipse_in(
        Point3::origin(),
        Vec3::new(tilt.sin(), 0.0, tilt.cos()),
        Vec3::new(tilt.cos(), 0.0, -tilt.sin()),
        (2.0, 1.0),
        b_in_major,
    )
}

/// A body holding one elliptic edge: the arc `t ∈ [0.3, 1.2]` of the
/// `a`-in-`major` storage of [`section`], in the given storage,
/// described as the plane against the cylinder.
fn elliptic_edge(b_in_major: bool) -> (Body<f64>, EdgeKey) {
    let carrier = section(b_in_major);
    let (t0, t1) = (param(0.3, b_in_major), param(1.2, b_in_major));
    let (p0, p1) = (carrier.eval(t0), carrier.eval(t1));
    let Curve3::Ellipse(the_ellipse @ geom::Ellipse { .. }) = carrier else {
        unreachable!("a section is an ellipse")
    };
    let carrier_frame = the_ellipse.frame();
    let (axis, u_ref) = (carrier_frame.axis(), carrier_frame.u_ref());
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(p0, geom_brep::FaceSense::ALONG).unwrap();
    let plane = body.add_surface(Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), axis, u_ref),
    });
    let cyl = body.add_surface(Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    });
    let arc = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(plane, cyl),
            selector: geom_brep::CurveSelector::Witness(carrier.eval(0.5 * (t0 + t1))),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: t0,
        param_end: t1,
    };
    let e = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            p1,
            arc,
            Tol::witness(),
        )
        .unwrap();
    (body, e.edge)
}

/// **A ball about a point of an elliptic edge is not cleared of it, in
/// either storage; a ball off the annulus the ellipse lies in is.** The
/// ball centres on the arc's own points (inside the annulus between
/// the semi-axes, so a gap read with the semi-axes in the wrong order
/// is positive there); its radius, 1e-3, is far above the band and far
/// below the annulus. The control centres the same ball 0.05 off the
/// plane of the ellipse, where every storage must clear it.
#[test]
fn an_elliptic_edge_is_not_cleared_of_a_ball_on_it_in_either_storage() {
    for b_in_major in [false, true] {
        let (body, edge) = elliptic_edge(b_in_major);
        let reference = section(false);
        for k in 0..=8 {
            let at = reference.eval(0.3 + 0.9 * f64::from(k) / 8.0);
            assert!(
                edge_clear_of_ball(&body, edge, at, 1e-3, band()).unwrap() == Some(false),
                "b_in_major = {b_in_major}: the ball about {at:?} on the arc is cleared of it"
            );
            let Curve3::Ellipse(the_ellipse @ geom::Ellipse { .. }) = reference else {
                unreachable!("a section is an ellipse")
            };
            let frame = the_ellipse.frame();
            let axis = frame.axis();
            let above = at + axis * 0.05;
            assert!(
                edge_clear_of_ball(&body, edge, above, 1e-3, band()).unwrap() == Some(true),
                "b_in_major = {b_in_major}: the ball 0.05 above the plane is not cleared"
            );
        }
    }
}

/// **A ball holding a vertex of the face is not off it, wherever the
/// band puts the vertex against the foot.** The quarter sheet of the
/// unit cylinder about z over azimuths `[0, π/2]` and heights `[0, 1]`;
/// the foot sits on the carrier just past the sheet's corner `(1, 0, 0)`,
/// midway through the band from it, so the face's placement door cannot
/// tell the foot from that vertex. The ball (radius 1e-3) holds the
/// vertex, so it is not off the face, and the answer is `false`, not
/// the placement's escalation. Controls: the same ball half a radian
/// past the sheet is off it, and one in the sheet's middle is not.
#[test]
fn a_ball_holding_a_face_vertex_in_the_band_of_its_foot_is_not_off_the_face() {
    let tol = Tol::witness();
    let band = band();
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (0.0, FRAC_PI_2),
        (0.0, 1.0),
        tol,
    );
    crate::test_support_fixtures::set_sheet_sense(
        &mut body,
        face,
        geom_brep::FaceSense::ALONG,
        tol,
    );
    let on = |u: f64, v: f64| Point3::new(u.cos(), u.sin(), v);
    let in_band = -0.5 * (band.zero() + band.escalate());
    for (what, foot, off) in [
        ("in the band of the corner vertex", on(in_band, 0.0), false),
        ("half a radian past the sheet", on(-0.5, 0.5), true),
        ("in the sheet's middle", on(0.7, 0.5), false),
    ] {
        let got = ball_against_face(
            &body,
            face,
            foot,
            1e-3,
            super::MedialDistance::Bounded(1.0),
            band,
        );
        assert!(
            matches!(got, Ok(held) if (held == BallHolds::Nothing) == off),
            "a ball about a foot {what}: {got:?}"
        );
    }
}

/// The point of the unit cylinder about z at azimuth `u` and height
/// `1/2`, its outward normal and its tangent along the azimuth.
fn on_unit_cylinder(u: f64) -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    let (sin, cos) = u.sin_cos();
    (
        Point3::new(cos, sin, 0.5),
        Vec3::new(cos, sin, 0.0),
        Vec3::new(-sin, cos, 0.0),
    )
}

/// The spiric oval of the torus `R = 1/2, r = 1/5` cut at offset `1/10`,
/// placed in the plane `z = 1/2` so that its outer extreme `v = 0` is
/// the cylinder's point at azimuth `u`, its tangent along the azimuth
/// there and the oval on the far side of that tangent from the axis:
/// it touches the unit cylinder at `v = 0` from outside, and nowhere
/// else.
fn spiric_touching(u: f64) -> Curve3<f64> {
    let (p, n, t) = on_unit_cylinder(u);
    let z = Vec3::new(0.0, 0.0, 1.0);
    // `P(0)` lies along `axis × u_ref` from the oval's plane centre, so
    // `axis = −t` puts the oval's centre along `+n` from `p`.
    let at = |center| {
        Curve3::spiric(
            center,
            -t,
            z,
            geom::RingTorus::fixture(0.5, 0.2, geom_core::Tol::witness()),
            0.1,
            band(),
        )
        .unwrap()
    };
    let shift = p - at(Point3::origin()).eval(0.0);
    let c = at(Point3::origin() + shift);
    assert!(
        (c.eval(0.0) - p).norm() < 1e-12,
        "the oval's extreme is the touch"
    );
    assert!(
        (Point3::origin() + shift + z * 0.1 - p).dot(n) > 0.0,
        "the oval lies outside the cylinder's tangent there"
    );
    c
}

/// The quadratic Bézier in the plane `z = 1/2` from `p + n/10 − 3t/10`
/// through `p` at `s = 1/2` to `p + n/10 + 3t/10`, `(p, n, t)` the
/// cylinder's point at azimuth `u`: its offset along `n` is
/// `(2s − 1)²/10`, so it touches the unit cylinder at `s = 1/2` from
/// outside, and nowhere else.
fn spline_touching(u: f64) -> Curve3<f64> {
    use geom::NurbsCurve3;
    use geom_core::spline::{KnotVector, Knots};
    let (p, n, t) = on_unit_cylinder(u);
    let control = vec![p + n * 0.1 - t * 0.3, p - n * 0.1, p + n * 0.1 + t * 0.3];
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let c = Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(Knots::from(knots), control, vec![1.0; 3]).unwrap(),
    ));
    assert!((c.eval(0.5) - p).norm() < 1e-12, "the middle is the touch");
    c
}

/// **A spiric or spline span tangent to a wall is certified off the
/// face where the touch lies past it, and not where it lies in it.**
/// The face is [`a_ball_holding_a_face_vertex_in_the_band_of_its_foot_is_not_off_the_face`]'s
/// quarter sheet over azimuths `[0, π/2]`; each curve touches the
/// carrier once from outside, at azimuth `−1/2` (off the sheet) or
/// `7/10` (on it). The touch is a double root no root door certifies, so
/// whether the span crosses the face is the localization's to say: the
/// curve's speed and curvature bounds localize the touch into a ball
/// off the face.
#[test]
fn a_spiric_or_spline_touch_past_the_face_is_off_it() {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (0.0, FRAC_PI_2), (0.0, 1.0), tol);
    crate::test_support_fixtures::set_sheet_sense(
        &mut body,
        face,
        geom_brep::FaceSense::ALONG,
        tol,
    );
    let surface = frame.surface::<f64>(geom_core::Tol::witness());
    for (u, off) in [(-0.5, true), (0.7, false)] {
        for (what, curve, span) in [
            ("spiric", spiric_touching(u), (-0.4, 0.4)),
            ("spline", spline_touching(u), (0.0, 1.0)),
        ] {
            let got = off_face(&body, face, &surface, &curve, span, band());
            assert!(
                matches!(got, Ok(b) if b == off),
                "a {what} touching the wall at azimuth {u}: {got:?}"
            );
        }
    }
}

/// A body holding one edge on `carrier` over `span`, described as the
/// meeting of `a` and `b`.
fn edge_on(
    carrier: Curve3<f64>,
    (t0, t1): (f64, f64),
    (a, b): (Surface<f64>, Surface<f64>),
) -> (Body<f64>, EdgeKey) {
    let (p0, p1) = (carrier.eval(t0), carrier.eval(t1));
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(p0, geom_brep::FaceSense::ALONG).unwrap();
    let (a, b) = (body.add_surface(a), body.add_surface(b));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(a, b),
            selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: t0,
        param_end: t1,
    };
    let e = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            p1,
            spec,
            Tol::witness(),
        )
        .unwrap();
    (body, e.edge)
}

/// Whether the floor on `carrier`'s span `(0, 1)` clears a ball of radius
/// 1e-2 about `at`.
fn floor_clears(carrier: &Curve3<f64>, at: Point3<f64>) -> bool {
    floor_reads(carrier, (0.0, 1.0), at).1
}

/// Whether a ball of radius 1e-2 about `at` is cleared of `carrier`'s
/// `span` by the floor's first reading alone, its cover's nearest
/// distance (the cover door `arc_distance_floor` reads; the floor keeps
/// that reading to itself), and whether the floor clears it.
fn floor_reads(carrier: &Curve3<f64>, span: (f64, f64), at: Point3<f64>) -> (bool, bool) {
    let clear = |gap| super::gap_clears(gap, 1e-2, band());
    let cover = crate::cover::arc_cover(carrier, span).unwrap();
    let floor = crate::containment::arc_distance_floor(carrier, span, at).unwrap();
    (
        clear(cover.nearest_from(&geom::cover::Site::Point(at))),
        floor.clears(clear),
    )
}

/// **The touch gate clears an elliptic edge of a ball inside the ellipse
/// away from the arc, and not of a ball the arc enters**
/// ([`edge_clear_of_ball`]). The edge is [`elliptic_edge`]'s, the arc
/// `t ∈ [0.3, 1.2]` of [`section`] (semi-axes 2 and 1); in its plane the
/// arc runs from `(1.91, 0.30)` to `(0.72, 0.93)`. The ball of radius
/// 1e-2 about the plane's point `(1.830, 0.379)`, 0.016 inside the arc
/// beside its point at `t = 0.4`, lies in the edge's box, so the box
/// does not answer, and in the cover's annulus (polar radius 1.87
/// between 1 and 2, polar angle 0.20 within the arc's) where the
/// ellipse's gauge reads 0.0096 (near the major vertex it reads about
/// half the distance), so the cover does not either; the arc's pieces
/// clear it. About the ellipse's point at `t = 1.204`, past the arc's
/// end by 0.0045, the gate does not clear.
#[test]
fn the_touch_gate_clears_an_elliptic_edge_of_a_ball_inside_the_ellipse_away_from_it() {
    let (body, edge) = elliptic_edge(false);
    let carrier = section(false);
    let tilt = core::f64::consts::FRAC_PI_3;
    let at = Point3::origin()
        + Vec3::new(tilt.cos(), 0.0, -tilt.sin()) * 1.830
        + Vec3::new(0.0, 1.0, 0.0) * 0.379;
    assert!(
        boxes::edge_box(&body, edge, boxes::sweep_pad(band())).overlaps(&boxes::centred_box(
            at,
            1e-2,
            boxes::sweep_pad(band())
        )),
        "the ball inside the ellipse lies in the edge's box"
    );
    assert!(
        edge_clear_of_ball(&body, edge, at, 1e-2, band()).unwrap() == Some(true),
        "the gate does not clear the elliptic edge of the ball inside the ellipse"
    );
    assert_eq!(
        floor_reads(&carrier, (0.3, 1.2), at),
        (false, true),
        "the cover does not clear the ball inside the ellipse, and the pieces do"
    );
    let near = crate::cover::arc_cover(&carrier, (0.3, 1.2))
        .unwrap()
        .nearest_from(&geom::cover::Site::Point(at));
    assert!(
        (near - 0.0096).abs() < 1e-4,
        "the cover reads the ball inside the ellipse at {near}, not its gauge's 0.0096"
    );
    assert!(
        edge_clear_of_ball(&body, edge, carrier.eval(1.204), 1e-2, band()).unwrap() == Some(false),
        "the gate clears the elliptic edge of a ball its end enters"
    );
}

/// **The touch gate clears an elliptic edge of a ball inside the ellipse
/// by its cover alone** ([`edge_clear_of_ball`]): the edge of
/// [`the_touch_gate_clears_an_elliptic_edge_of_a_ball_inside_the_ellipse_away_from_it`]
/// and the ball of radius 1e-2 about the plane's point `(1.0, 0.45)`, in
/// the edge's box and in the cover's annulus (polar radius 1.10, polar
/// angle 0.42 within the arc's), about 0.4 inside the arc. The ellipse's
/// gauge reads it at `1 − √(0.5² + 0.45²) = 0.327`, so the cover's
/// nearest distance clears it before any piece is read, and the gate
/// clears. Red if the gauge leaves the cover (the reading falls to the
/// annulus's zero and the cover no longer clears).
#[test]
fn the_touch_gate_clears_an_elliptic_edge_of_a_ball_inside_the_ellipse_by_its_cover_alone() {
    let (body, edge) = elliptic_edge(false);
    let carrier = section(false);
    let tilt = core::f64::consts::FRAC_PI_3;
    let at = Point3::origin()
        + Vec3::new(tilt.cos(), 0.0, -tilt.sin()) * 1.0
        + Vec3::new(0.0, 1.0, 0.0) * 0.45;
    assert!(
        edge_clear_of_ball(&body, edge, at, 1e-2, band()).unwrap() == Some(true),
        "the gate does not clear the elliptic edge of the ball inside the ellipse"
    );
    assert_eq!(
        floor_reads(&carrier, (0.3, 1.2), at),
        (true, true),
        "the cover alone does not clear the ball inside the ellipse"
    );
}

/// **A ball beside a spline or spiric edge, inside the ball that holds
/// the whole edge, is cleared of it piece by piece; a ball on it is
/// not.** Each ball (radius 1e-2) stands 5e-2 off the edge, inside the
/// ball holding the whole edge, so that ball does not clear it; the
/// edge's pieces do. The controls centre the same ball on the edge.
///
/// The spiric is the arc `v ∈ [−1, 1]` of the torus `R = 1.2,
/// r = 0.225` about z cut at `x = 1/20`, read through the door: its
/// ball is its speed bound times its half-width about `P(0)`, and the
/// ball beside it lies inside the edge's box. The spline is the
/// quadratic from the origin through `(1/2, 1/2, 0)` (its `s = 1/2`
/// point) to `(1, 0, 0)`, read on its floor: its control ball is the
/// one about its control points' box centre.
#[test]
fn a_ball_beside_a_spline_or_spiric_edge_is_cleared_of_it() {
    use geom::NurbsCurve3;
    use geom_core::spline::{KnotVector, Knots};
    let (x, y, z) = (
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    let o = Point3::origin();
    let spiric = Curve3::spiric(
        o,
        z,
        x,
        geom::RingTorus::fixture(1.2, 0.225, geom_core::Tol::witness()),
        0.05,
        band(),
    )
    .unwrap();
    let torus = Surface::Torus {
        frame: geom::Frame::new(o, z, x),
        ring: geom::RingTorus::fixture(1.2, 0.225, geom_core::Tol::witness()),
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.05, 0.0, 0.0), x, y),
    };
    let (body, edge) = edge_on(spiric.clone(), (-1.0, 1.0), (plane, torus));
    // Square to the tangent in the oval's plane, towards its far side.
    let inward = |v: f64| {
        let n = x.cross(spiric.deriv(v)).normalize();
        if n.dot(spiric.eval(core::f64::consts::PI) - spiric.eval(v)) > 0.0 {
            n
        } else {
            -n
        }
    };
    let beside = spiric.eval(0.5) + inward(0.5) * 0.05;
    assert!(
        boxes::edge_box(&body, edge, boxes::sweep_pad(band())).overlaps(&boxes::centred_box(
            beside,
            1e-2,
            boxes::sweep_pad(band())
        )),
        "the ball beside the spiric lies inside its box"
    );
    assert!(
        edge_clear_of_ball(&body, edge, beside, 1e-2, band()).unwrap() == Some(true),
        "the ball beside the spiric edge is not cleared of it"
    );
    assert!(
        edge_clear_of_ball(&body, edge, spiric.eval(0.3), 1e-2, band()).unwrap() == Some(false),
        "the ball on the spiric edge is cleared of it"
    );
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let spline = Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(
            Knots::from(knots),
            vec![o, Point3::new(0.5, 1.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
            vec![1.0; 3],
        )
        .unwrap(),
    ));
    assert!(
        floor_clears(&spline, Point3::new(0.5, 0.45, 0.0)),
        "the ball beside the spline is not cleared of it"
    );
    assert!(
        !floor_clears(&spline, spline.eval(0.3)),
        "the ball on the spline is cleared of it"
    );
}

/// **A spline with a corner crosses the face past its corner, and is not
/// certified off it.** The degree-1 spline in the plane `z = 1/2` runs
/// along the tangent of the unit cylinder at azimuth `7/10` (on the
/// quarter sheet), `0.28` outside it, to a corner just past its middle
/// point, then turns straight in and ends `~0.008` inside the cylinder:
/// it crosses the sheet once, on the face. Each span is a segment, so a
/// bound read span by span is zero, though the curve's tangent turns a
/// right angle at the knot: the crease bounds no curvature.
#[test]
fn a_spline_with_a_corner_crossing_the_face_is_not_off_it() {
    use geom::NurbsCurve3;
    use geom_core::spline::{KnotVector, Knots};
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (0.0, FRAC_PI_2), (0.0, 1.0), tol);
    crate::test_support_fixtures::set_sheet_sense(
        &mut body,
        face,
        geom_brep::FaceSense::ALONG,
        tol,
    );
    let surface = frame.surface::<f64>(geom_core::Tol::witness());
    let (p, n, t) = on_unit_cylinder(0.7);
    let m = p + n * 0.28;
    let (a, k) = (m - t * 0.3, m + t * 0.012);
    let b = k - n * 0.288;
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.52, 1.0, 1.0], 1).unwrap();
    let c = Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(Knots::from(knots), vec![a, k, b], vec![1.0; 3]).unwrap(),
    ));
    assert!(
        (b - Point3::new(0.0, 0.0, 0.5)).norm() < 1.0,
        "the end lies inside the cylinder"
    );
    assert!(
        geom::carrier_speed::curvature_hi(&c).is_infinite(),
        "the corner is a crease, which bounds no curvature"
    );
    let got = off_face(&body, face, &surface, &c, (0.0, 1.0), band());
    assert!(
        matches!(got, Ok(false)),
        "the spline crosses the sheet at azimuth ~0.71, on the face: {got:?}"
    );
}

/// **A creased spline crossing the wall past the face is off it, at
/// `Interval`.** Two quadratic spans in the plane `z = 1/2`: the first
/// runs straight out through the unit cylinder at azimuth `−1/2`, past
/// the quarter sheet, crossing it once; the second turns a right angle
/// at the knot and runs along the azimuth, outside the cylinder. The
/// double knot is a crease, so the spline bounds no curvature: at
/// `Interval` its bound is poison, and a second-order bound read with it
/// would poison the first-order one it is maxed with. The crossing is
/// localized on the first bound alone, into a ball off the face.
#[test]
fn a_creased_spline_crossing_past_the_face_is_off_it_at_interval() {
    use geom::NurbsCurve3;
    use geom_core::Interval;
    use geom_core::spline::{KnotVector, Knots};
    let tol = Tol::witness();
    let mut body = Body::<Interval>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (0.0, FRAC_PI_2), (0.0, 1.0), tol);
    crate::test_support_fixtures::set_sheet_sense(
        &mut body,
        face,
        geom_brep::FaceSense::ALONG,
        tol,
    );
    let surface = frame.surface::<Interval>(geom_core::Tol::witness());
    let (p, n, t) = on_unit_cylinder(-0.5);
    let corner = p + n * 0.1;
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0], 2).unwrap();
    let net = NurbsCurve3::new(
        Knots::from(knots),
        vec![p - n * 0.1, p, corner, corner + t * 0.1, corner + t * 0.2],
        vec![1.0; 5],
    )
    .unwrap();
    let c = Curve3::Nurbs(std::sync::Arc::new(net.included::<geom_core::Interval>()));
    assert!(
        !geom_core::is_finite_length(geom::carrier_speed::curvature_hi(&c)),
        "the crease bounds no curvature"
    );
    let span = (
        Interval::from_bounds(0.0, 0.0),
        Interval::from_bounds(2.0, 2.0),
    );
    let got = super::off_face(
        &body,
        face,
        &surface,
        &geom_brep::curve_pair::Span::new(&c, span),
        span,
        band(),
    );
    assert!(
        matches!(got, Ok(true)),
        "the crossing lies past the sheet: {got:?}"
    );
}

/// The quarter sheet of the canonical unit cylinder, azimuths `[0, π/2]`
/// and heights `[0, 1]`, holding its sense-true side, and its carrier.
fn quarter_sheet() -> (Body<f64>, crate::entity::FaceKey, Surface<f64>) {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (0.0, FRAC_PI_2), (0.0, 1.0), tol);
    crate::test_support_fixtures::set_sheet_sense(
        &mut body,
        face,
        geom_brep::FaceSense::ALONG,
        tol,
    );
    (body, face, frame.surface::<f64>(geom_core::Tol::witness()))
}

/// The canonical unit cylinder's outward normal at `q`.
fn radial(q: Point3<f64>) -> Vec3<f64> {
    Vec3::new(q.x, q.y, 0.0).normalize()
}

/// A degree-1 spline through `points`, parameter `0..n−1`.
fn polyline(points: Vec<Point3<f64>>) -> Curve3<f64> {
    use geom::NurbsCurve3;
    use geom_core::spline::{KnotVector, Knots};
    let n = points.len();
    let mut knots = vec![0.0];
    knots.extend((0..n).map(|k| k as f64));
    knots.push((n - 1) as f64);
    let knots = KnotVector::clamped(knots, 1).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(Knots::from(knots), points, vec![1.0; n]).unwrap(),
    ))
}

/// **A long stretch in band beside the face, off it, is read at its own
/// scale.** The circle of the unit cylinder at height `1.3`, `0.3` above
/// the quarter sheet's rim, over azimuths `[0, 6]`: it lies on the
/// carrier, so no distance bound clears any piece of it, and cut to the
/// tangency floor (`√escalate/8`, its coarsest at ε 1e-6) it is over seven
/// thousand pieces, past the walk's budget at every ε. Each piece is
/// settled by its own ball, off the face, long before the floor.
#[test]
fn a_long_stretch_in_band_beside_the_face_is_read_by_its_balls() {
    let (body, face, surface) = quarter_sheet();
    let c = Curve3::circle(
        Point3::new(0.0, 0.0, 1.3),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let got = off_face(&body, face, &surface, &c, (0.0, 6.0), band());
    assert!(
        matches!(got, Ok(true)),
        "the arc lies above the face: {got:?}"
    );
}

/// **A span within the band of its ends is their meeting.** A segment
/// tangent to the quarter sheet's wall in its interior, `ε/4` long: every
/// point lies within the band of an end, so nothing of it is the face's,
/// whatever its ends read.
#[test]
fn a_span_within_the_band_of_its_ends_is_their_meeting() {
    let (body, face, surface) = quarter_sheet();
    let (p, _, t) = on_unit_cylinder(0.7);
    let c = Curve3::line(p, geom::stated_direction(t));
    let got = off_face(
        &body,
        face,
        &surface,
        &c,
        (0.0, 0.25 * band().zero()),
        band(),
    );
    assert!(
        matches!(got, Ok(true)),
        "a span inside the band of its ends: {got:?}"
    );
}

/// **The band's gap is not an end's.** The segment of
/// [`a_span_within_the_band_of_its_ends_is_their_meeting`], `3·ε` long:
/// its middle lies `1.5·ε` from either end, in the band's gap of both, so
/// it is no end's meeting, and it lies on the face.
#[test]
fn a_span_past_the_band_of_its_ends_keeps_its_middle() {
    let (body, face, surface) = quarter_sheet();
    let (p, _, t) = on_unit_cylinder(0.7);
    let c = Curve3::line(p, geom::stated_direction(t));
    let got = off_face(
        &body,
        face,
        &surface,
        &c,
        (0.0, 3.0 * band().zero()),
        band(),
    );
    assert!(
        matches!(got, Ok(false)),
        "its middle is in the gap of both ends: {got:?}"
    );
}

/// **A crossing within the band of the rim is the face's** (the PR 7876
/// review's probe, `splice/review-7876c-19cb`). On the quarter sheet, a
/// span from the top rim at azimuth `0.7` up off the wall, then down
/// through it `√escalate/10` along the rim and `δ` above it: within the
/// band of the rim the face's placement reads the point on its edge or
/// in band, and nothing reads the span off the face.
#[test]
fn a_crossing_within_the_band_of_the_rim_is_the_faces() {
    let (body, face, surface) = quarter_sheet();
    let frame = CylFrame::canonical(1.0);
    let r = band().escalate().sqrt();
    let zero = band().zero();
    let p = frame.at::<f64>(0.7, 1.0);
    let read: Vec<_> = [-0.5 * zero, 0.5 * zero, 5.0 * zero]
        .into_iter()
        .map(|delta| {
            let z = frame.at::<f64>(0.7 + 0.1 * r, 1.0 + delta);
            let lift = 0.3 * r;
            let (from, to) = (
                p + (radial(p) + Vec3::unit_z()) * lift,
                z + radial(z) * lift,
            );
            let mut points = vec![p];
            points.extend((0..=3).map(|k| from + (to - from) * (f64::from(k) / 3.0)));
            points.extend([z, z - radial(z) * lift]);
            let last = (points.len() - 1) as f64;
            let got = off_face(
                &body,
                face,
                &surface,
                &polyline(points),
                (0.0, last),
                band(),
            );
            (delta / zero, got)
        })
        .collect();
    assert!(
        read.iter().all(|(_, got)| matches!(got, Ok(false))),
        "a crossing within the band of the rim, by δ/ε: {read:?}"
    );
}

// ---- The stretch reading (C5's curve × face clause): a span ending on
// the face's boundary, read through the boundary pass and the placement.

/// The sheet of the canonical unit cylinder over azimuths `[0, π/2]`,
/// heights `[0, 1]` for azimuths below `uc` and `[0, 1 + h]` above: its
/// top a low rim, a riser at `uc` and a high rim. With `h = 0` there is no
/// riser, and the top is one rim split at `uc`.
fn stepped_sheet(uc: f64, h: f64) -> (Body<f64>, crate::entity::FaceKey) {
    use crate::euler::{FaceSurface, MefSite};
    let tol = Tol::witness();
    let frame = CylFrame::canonical(1.0);
    let big_u = FRAC_PI_2;
    let mut body = Body::<f64>::new();
    let a = frame.at::<f64>(0.0, 0.0);
    let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
    let cyl = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: frame.surface(tol),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let rim = |body: &mut Body<f64>, v: f64, (u0, u1): (f64, f64), ccw: bool| {
        let centre = Point3::new(0.0, 0.0, v);
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(centre, frame.axis, frame.u_ref),
        });
        let (axis, seam, t0, t1) = if ccw {
            (frame.axis, frame.u_ref, u0, u1)
        } else {
            (-frame.axis, frame.radial(u1), 0.0, u1 - u0)
        };
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(cyl, plane),
                selector: geom_brep::CurveSelector::Witness(frame.at((u0 + u1) * 0.5, v)),
            },
            carrier: geom_brep::StatedCurve::new(Curve3::circle(
                centre,
                axis,
                geom_core::Size::fixture(frame.radius),
                seam,
            )),
            param_start: t0,
            param_end: t1,
        }
    };
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let bottom = rim(&mut body, 0.0, (0.0, big_u), true);
    let e1 = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            frame.at(big_u, 0.0),
            bottom,
            tol,
        )
        .unwrap();
    let e2 = body
        .mev_line(fan(e1.he_minus), frame.at(big_u, 1.0 + h), tol)
        .unwrap();
    let top_hi = rim(&mut body, 1.0 + h, (uc, big_u), false);
    let e3 = body
        .mev(fan(e2.he_minus), frame.at(uc, 1.0 + h), top_hi, tol)
        .unwrap();
    let e4 = if h == 0.0 {
        e3
    } else {
        body.mev_line(fan(e3.he_minus), frame.at(uc, 1.0), tol)
            .unwrap()
    };
    let top_lo = rim(&mut body, 1.0, (0.0, uc), false);
    let e5 = body
        .mev(fan(e4.he_minus), frame.at(0.0, 1.0), top_lo, tol)
        .unwrap();
    let he = body
        .find_half_edge(seed.face, e5.vertex, e4.vertex)
        .unwrap();
    let face = body
        .mef(
            MefSite::Chords {
                he1: he,
                he2: e1.he_plus,
            },
            EdgeCurveSpec::line_between(frame.at(0.0, 1.0), a),
            FaceSurface::Shared {
                key: cyl,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap()
        .face;
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    crate::test_support_fixtures::set_sheet_sense(
        &mut body,
        face,
        geom_brep::FaceSense::ALONG,
        tol,
    );
    (body, face)
}

/// The lamina of the plane `z = 0` bounded by the line polygon `corners`,
/// counter-clockwise about `+z`.
fn lamina(corners: &[Point3<f64>]) -> (Body<f64>, crate::entity::FaceKey) {
    use crate::euler::{FaceSurface, MefSite};
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(corners[0], geom_brep::FaceSense::ALONG).unwrap();
    let plane = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Plane {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let first = body
        .mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            corners[1],
            tol,
        )
        .unwrap();
    let (mut last, mut prev) = (first, first.vertex);
    for &c in &corners[2..] {
        prev = last.vertex;
        last = body.mev_line(fan(last.he_minus), c, tol).unwrap();
    }
    let n = corners.len();
    let he = body.find_half_edge(seed.face, last.vertex, prev).unwrap();
    let face = body
        .mef(
            MefSite::Chords {
                he1: he,
                he2: first.he_plus,
            },
            EdgeCurveSpec::line_between(corners[n - 1], corners[0]),
            FaceSurface::Shared {
                key: plane,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap()
        .face;
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    (body, face)
}

/// The quadratic Bézier from the quarter sheet's top rim at azimuth `u`,
/// leaving it upward along the wall and turning along the azimuth
/// (`up`), or downward into the face and in off the wall: either way it
/// starts tangent to the wall, so it runs within the band of the carrier
/// over a stretch far longer than the band beside its start.
fn spline_from_the_rim(u: f64, up: bool) -> Curve3<f64> {
    use geom::NurbsCurve3;
    use geom_core::spline::{KnotVector, Knots};
    let (p, n, t) = on_unit_cylinder(u);
    let p = p + Vec3::new(0.0, 0.0, 0.5);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let control = if up {
        vec![p, p + z * 0.5, p + z + t * 0.5]
    } else {
        vec![p, p - z * 0.5, p - z - n * 0.5]
    };
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(Knots::from(knots), control, vec![1.0; 3]).unwrap(),
    ))
}

/// **A span leaving the face across its rim is off it, and one entering
/// it is not** (the designers' fixture, PR 7887). Each span starts on the
/// quarter sheet's top rim at azimuth `7/10`, tangent to the wall. The
/// boundary pass reads one meeting at its start, on the rim, whose
/// stretch is the start's; leaving, the run past it is placed once, `Out`;
/// entering, `In`, and the face holds it. A span only `3 nm` long, every
/// point of it in the start's stretch, is the start's alone.
#[test]
fn a_span_leaving_the_rim_is_off_the_face_and_one_entering_is_not() {
    let (body, face, surface) = quarter_sheet();
    for (up, want) in [(true, true), (false, false)] {
        let c = spline_from_the_rim(0.7, up);
        let got = off_face(&body, face, &surface, &c, (0.0, 1.0), band());
        assert!(
            matches!(got, Ok(off) if off == want),
            "{}: off the face is {want}: {got:?}",
            if up { "leaving" } else { "entering" }
        );
    }
    let c = spline_from_the_rim(0.7, true);
    for hi in [3e-9, 2e-8, 6e-8, 1e-6] {
        let got = off_face(&body, face, &surface, &c, (0.0, hi), band());
        assert!(
            matches!(got, Ok(true)),
            "a span {hi:e} long from the rim, leaving: {got:?}"
        );
    }
}

/// **At `Interval`**, the span leaving the rim is off the face and the
/// one entering it is not, as at `f64`.
#[test]
fn a_span_leaving_the_rim_is_off_the_face_at_interval() {
    use geom_core::Interval;
    let tol = Tol::witness();
    let mut body = Body::<Interval>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (0.0, FRAC_PI_2), (0.0, 1.0), tol);
    crate::test_support_fixtures::set_sheet_sense(
        &mut body,
        face,
        geom_brep::FaceSense::ALONG,
        tol,
    );
    let surface = frame.surface::<Interval>(tol);
    let span = (
        Interval::from_bounds(0.0, 0.0),
        Interval::from_bounds(1.0, 1.0),
    );
    for (up, want) in [(true, true), (false, false)] {
        let Curve3::Nurbs(net) = spline_from_the_rim(0.7, up) else {
            unreachable!("the row's span is a spline")
        };
        let c = Curve3::Nurbs(std::sync::Arc::new(net.included::<geom_core::Interval>()));
        let got = super::off_face(
            &body,
            face,
            &surface,
            &geom_brep::curve_pair::Span::new(&c, span),
            span,
            band(),
        );
        assert!(
            matches!(got, Ok(off) if off == want),
            "at Interval, {}: off the face is {want}: {got:?}",
            if up { "leaving" } else { "entering" }
        );
    }
}

/// **An end where the rim is split reads the same** (the designers'
/// fixture). The stepped sheet with no step: its top rim is two arcs
/// meeting at azimuth `7/10`, where each span starts. The pass reads three
/// meetings there, the vertex and each arc's end, each with its stretch;
/// leaving, the run past them is off the face, and entering it is not.
#[test]
fn an_end_where_the_rim_is_split_reads_the_same() {
    let (body, face) = stepped_sheet(0.7, 0.0);
    let surface = CylFrame::canonical(1.0).surface::<f64>(Tol::witness());
    for (up, want) in [(true, true), (false, false)] {
        let got = off_face(
            &body,
            face,
            &surface,
            &spline_from_the_rim(0.7, up),
            (0.0, 1.0),
            band(),
        );
        assert!(
            matches!(got, Ok(off) if off == want),
            "{}: off the face is {want}: {got:?}",
            if up { "leaving" } else { "entering" }
        );
    }
}

/// **A span leaving a straight edge at a grazing slope** (the designers'
/// fixture). The lamina's top edge runs along `+x` from the origin; a
/// span in its plane starts on it at `x = 1/2` and leaves above it at
/// slope `α`, curving away (`y = αx + x²/2` over `x = 0.4t`). Its stretch
/// against the edge is about `escalate/α` long, and past it the run is
/// placed once, `Out`, at slopes `1` and `10⁻²` at every ε row. At `10⁻⁶`
/// and `0` the span runs within the band of the edge past where it turns
/// away, so the curve-pair reading cannot part the start's stretch from
/// the rest (`geom_brep::MeetRead::Stretch`): the pass leaves the run unread,
/// with its own why, and the reading holds it. The run is also read whole
/// by the stretch reading to name what held it. `10⁻⁴` and `−10⁻⁴` read
/// differently at each ε row, as the row's table says.
#[test]
fn a_span_leaving_a_straight_edge_at_a_grazing_slope() {
    use crate::boolean::stretch_reading::RunOutcome;
    use geom::NurbsCurve3;
    use geom_brep::curve_face::BoundaryRefusal;
    use geom_brep::curve_pair::MeetKind;
    use geom_core::spline::{KnotVector, Knots};
    let theta = 0.5_f64;
    let corners = [
        Point3::new(1.0, -1.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::origin(),
        Point3::new(-1.0, theta.tan(), 0.0),
        Point3::new(-1.0, -1.0, 0.0),
    ];
    let (body, face) = lamina(&corners);
    let surface = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let p = Point3::new(0.5, 0.0, 0.0);
    let read = |alpha: f64| {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let c = Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(
                Knots::from(knots),
                vec![
                    p,
                    p + Vec3::new(0.2, 0.2 * alpha, 0.0),
                    p + Vec3::new(0.4, 0.4 * alpha + 0.08, 0.0),
                ],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let span = geom_brep::curve_pair::Span::new(&c, (0.0, 1.0));
        let run = super::Walk::read_run(&body, face, &surface, &span, (0.0, 1.0), band());
        // What held the run: the pass's own refusal by its predicate, the
        // walk's floor, or nothing.
        let why = match run {
            Ok(RunOutcome::Unread) => {
                let boundary = crate::face_boundary::face_boundary(&body, face)
                    .unwrap()
                    .unwrap();
                let (edges, lone) = (boundary.courses(), boundary.lone_points());
                let pass = geom_brep::curve_face::located_stretched(&span, &edges, &lone, band());
                match pass
                    .undecided_over(&span, (0.0, 1.0), band())
                    .map(|u| u.why)
                {
                    Some(BoundaryRefusal::Met(MeetKind::Escalated(diag))) => {
                        if diag.predicate == geom_brep::MeetRead::Stretch.erased() {
                            geom_brep::MeetRead::Stretch.key()
                        } else if diag.predicate == geom_brep::MeetRead::PairGap.erased() {
                            geom_brep::MeetRead::PairGap.key()
                        } else {
                            "another predicate"
                        }
                    }
                    _ => "an unread member",
                }
            }
            Ok(RunOutcome::Held) => "held",
            Ok(RunOutcome::Read(_)) => "read",
            Err(_) => "an error",
        };
        (off_face(&body, face, &surface, &c, (0.0, 1.0), band()), why)
    };
    let zero = band().zero();
    // The slopes whose answer moves with ε: `10⁻⁴` is off at ε `10⁻⁹`, the
    // pass refuses it at `10⁻⁶` and the walk holds it at `10⁻¹²`, its
    // piece budget spent on the long in-plane run; `−10⁻⁴` dips `5·10⁻⁹`
    // below the edge and comes back over it at `x = 2·10⁻⁴`: the pass
    // refuses it at `10⁻⁹`, where that depth is in the band's gap, and at
    // `10⁻⁶` by its stretch, and the walk holds at `10⁻¹²`
    // (`work/splice/a-span-grazing-a-faces-edge-at-slope-1e-4-is-off-it-at-one-eps-row-alone.md`).
    let (at_1e_4, at_minus_1e_4) = if zero > 1e-7 {
        (
            geom_brep::MeetRead::Stretch.key(),
            geom_brep::MeetRead::Stretch.key(),
        )
    } else if zero > 1e-10 {
        ("off", geom_brep::MeetRead::PairGap.key())
    } else {
        ("held", "held")
    };
    for (alpha, want) in [
        (1.0, "off"),
        (1e-2, "off"),
        (1e-4, at_1e_4),
        (1e-6, geom_brep::MeetRead::Stretch.key()),
        (0.0, geom_brep::MeetRead::Stretch.key()),
        (-1e-4, at_minus_1e_4),
    ] {
        let (got, why) = read(alpha);
        let ok = if want == "off" {
            matches!(got, Ok(true))
        } else {
            matches!(got, Ok(false)) && why == want
        };
        assert!(
            ok,
            "slope {alpha:e} at ε {zero:e}: off the face {got:?}, held by {why}; want {want}"
        );
    }
}

/// **A span into the face past its start's stretch is not off the face**
/// (the review of PR 8039, both reviewers' rows). On the lamina, a line
/// from the top edge into the face, lying on its plane, at a slope whose
/// stretch `escalate/sin θ` runs past the last doubling probe but stops
/// short of the span's end, `1.5·escalate` inside the edge; and a span
/// hovering in the band's gap beside the edge before it runs deep into
/// the face. Red where the stretch's `within` runs to the span's end
/// unprobed: the whole span reads the start's, and off the face.
#[test]
fn a_span_into_the_face_past_its_starts_stretch_is_not_off_it() {
    let theta = 0.5_f64;
    let corners = [
        Point3::new(1.0, -1.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::origin(),
        Point3::new(-1.0, theta.tan(), 0.0),
        Point3::new(-1.0, -1.0, 0.0),
    ];
    let (body, face) = lamina(&corners);
    let surface = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let esc = band().escalate();
    let mut read = Vec::new();
    for k in [4, 10, 16, 20] {
        let len = 1.9 * 0.25 * esc * f64::powi(2.0, k);
        let sin = 1.5 * esc / len;
        let d = Vec3::new(f64::sqrt(1.0 - sin * sin), -sin, 0.0);
        let line = Curve3::line(Point3::new(0.5, 0.0, 0.0), geom::stated_direction(d));
        read.push((
            len,
            off_face(&body, face, &surface, &line, (0.0, len), band()),
        ));
    }
    let h = 0.5 * esc;
    let hover = polyline(vec![
        Point3::new(0.5, 0.0, 0.0),
        Point3::new(0.5 + 1e-3, -h, 0.0),
        Point3::new(0.5 + 2e-3, -0.1, 0.0),
    ]);
    for i in 1..20 {
        let t1 = 1.0 + f64::from(i) * 0.05;
        read.push((
            t1,
            off_face(&body, face, &surface, &hover, (0.0, t1), band()),
        ));
    }
    let bad: Vec<_> = read
        .iter()
        .filter(|(_, got)| matches!(got, Ok(true)))
        .collect();
    assert!(
        bad.is_empty(),
        "spans lying on the face read off it: {bad:?}"
    );
}

/// **The reading holds at a band whose zero exceeds a quarter of its
/// escalation**: the soundness step needs `ε ≤ Kε/4`. The span leaving
/// the quarter sheet's rim, off the face at the witness band, is held at
/// a band of escalation twice its zero. Red where the band is not
/// checked: the run reads off.
#[test]
fn the_reading_holds_at_a_band_too_narrow_for_its_step() {
    let (body, face, surface) = quarter_sheet();
    let c = spline_from_the_rim(0.7, true);
    let zero = band().zero();
    let narrow = Band::new(zero, 2.0 * zero).unwrap();
    assert!(
        matches!(
            off_face(&body, face, &surface, &c, (0.0, 1.0), band()),
            Ok(true)
        ),
        "leaving the rim at the witness band is off the face"
    );
    let got = off_face(&body, face, &surface, &c, (0.0, 1.0), narrow);
    assert!(matches!(got, Ok(false)), "at a band of K = 2: {got:?}");
}

/// **The end's piece runs to its stretch's `within`, not its `reach`**:
/// on the lamina, a line from the top edge straight into the face, lying
/// on its plane. Between the start's `within` and its `reach` (at most
/// `escalate/4` apart) the line stands past the band of the edge by the
/// probe at `reach`, in the face: a run of its own, placed, never the
/// start's. Red where the end's piece runs to `reach`: the side there
/// reads the end's.
#[test]
fn the_ends_piece_runs_to_its_stretchs_within_not_its_reach() {
    use crate::boolean::stretch_reading::{RunOutcome, Side};
    let theta = 0.5_f64;
    let corners = [
        Point3::new(1.0, -1.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::origin(),
        Point3::new(-1.0, theta.tan(), 0.0),
        Point3::new(-1.0, -1.0, 0.0),
    ];
    let (body, face) = lamina(&corners);
    let surface = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let line = Curve3::line(
        Point3::new(0.5, 0.0, 0.0),
        geom::stated_direction(Vec3::new(0.0, -1.0, 0.0)),
    );
    let span = geom_brep::curve_pair::Span::new(&line, (0.0, 0.1));
    let boundary = crate::face_boundary::face_boundary(&body, face)
        .unwrap()
        .unwrap();
    let located = geom_brep::curve_face::located_stretched(
        &span,
        &boundary.courses(),
        &boundary.lone_points(),
        band(),
    );
    let s = located.meetings()[0].stretch.unwrap();
    assert!(
        s.within.1 < s.reach.1,
        "the start's stretch has a patch past its within: {s:?}"
    );
    let patch = 0.5 * (s.within.1 + s.reach.1);
    let Ok(RunOutcome::Read(run)) =
        super::Walk::read_run(&body, face, &surface, &span, (0.0, 0.1), band())
    else {
        panic!("the run is read")
    };
    let side = side_at(&run, patch);
    assert!(
        side.is_some_and(|s| s != Side::End),
        "past the start's within, at {patch:e}: {side:?}"
    );
}

/// The lamina whose top edge runs along `+x` from the origin, a reflex
/// kink there, as the grazing rows read it, and its plane.
fn kinked_lamina() -> (Body<f64>, crate::entity::FaceKey, Surface<f64>) {
    let theta = 0.5_f64;
    let corners = [
        Point3::new(1.0, -1.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::origin(),
        Point3::new(-1.0, theta.tan(), 0.0),
        Point3::new(-1.0, -1.0, 0.0),
    ];
    let (body, face) = lamina(&corners);
    let surface = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    (body, face, surface)
}

/// **An arc with both ends on the edge is no end's** (the second review
/// of PR 8039, its probe made a row). A circular arc in the lamina's
/// plane, both ends on the top edge, bulging `1.05`, `1.2` and `3` times
/// `escalate` into the face, at lengths between doubling probes. Each
/// end's stretch runs to the span's other end, where the other end's own
/// meeting stands: a second meeting of one stretch, so neither end owns
/// the arc, and the face holds its middle. Red where the reach's own end
/// is not read as inside it: both ends own the whole arc, off the face.
#[test]
fn an_arc_with_both_ends_on_the_edge_is_no_ends() {
    let (body, face, surface) = kinked_lamina();
    let esc = band().escalate();
    let mut read = Vec::new();
    for k in [12, 16] {
        for (frac, lift) in [
            (0.7, 1.05),
            (0.75, 1.05),
            (0.65, 1.05),
            (0.7, 1.2),
            (0.7, 3.0),
        ] {
            let len = 0.25 * esc * f64::powi(2.0, k) / frac;
            if len > 0.4 {
                continue;
            }
            let h = lift * esc;
            let r = len * len / (8.0 * h) + h / 2.0;
            let a = Point3::new(0.5, 0.0, 0.0);
            let centre = Point3::new(0.5 - len / 2.0, r - h, 0.0);
            let seam = (a - centre) * (1.0 / (a - centre).norm());
            let alpha = 2.0 * f64::asin(len / (2.0 * r));
            // The arc's sense whose middle bulges into the face.
            let Some(c) = [Vec3::unit_z(), -Vec3::unit_z()]
                .into_iter()
                .find_map(|axis| {
                    let c = Curve3::circle(centre, axis, geom_core::Size::fixture(r), seam);
                    (c.eval(alpha / 2.0).y < 0.0).then_some(c)
                })
            else {
                panic!("one sense of the arc bulges into the face")
            };
            read.push((
                (k, frac, lift),
                off_face(&body, face, &surface, &c, (0.0, alpha), band()),
            ));
        }
    }
    assert!(
        read.len() >= 5,
        "the row reads arcs at both scales: {read:?}"
    );
    let bad: Vec<_> = read
        .iter()
        .filter(|(_, got)| matches!(got, Ok(true)))
        .collect();
    assert!(
        bad.is_empty(),
        "arcs bulging into the face read off it: {bad:?}"
    );
}

/// **A short arc in the edge's zero from end to end is its end's, off the
/// face**: both ends of a circular arc on the lamina's top edge, bulging into
/// the face by less than the zero. It meets the edge once, along itself, so no
/// second meeting stands in that stretch. The same arc bulging past the
/// escalation is no end's ([`an_arc_with_both_ends_on_the_edge_is_no_ends`]).
/// Red where a meeting at the span's other end is not joined to this one: the
/// edge's reading then refuses, and nothing says the arc is off the face.
#[test]
fn a_short_arc_in_the_edges_zero_is_its_ends() {
    let (body, face, surface) = kinked_lamina();
    let (h, a) = (0.5 * band().zero(), Point3::new(0.5, 0.0, 0.0));
    for len in [60.0, 600.0, 6000.0].map(|n| n * band().zero()) {
        let r = len * len / (8.0 * h) + h / 2.0;
        let centre = Point3::new(0.5 - len / 2.0, r - h, 0.0);
        let seam = (a - centre) * (1.0 / (a - centre).norm());
        let alpha = 2.0 * f64::asin(len / (2.0 * r));
        let c = Curve3::circle(centre, -Vec3::unit_z(), geom_core::Size::fixture(r), seam);
        assert!(c.eval(alpha / 2.0).y < 0.0, "the arc bulges into the face");
        let read = off_face(&body, face, &surface, &c, (0.0, alpha), band());
        assert!(matches!(read, Ok(true)), "{len:e} long: {read:?}");
    }
}

/// The side of the piece of `run` that holds `t`, `None` past them all.
fn side_at(
    run: &crate::boolean::stretch_reading::RunRead<f64>,
    t: f64,
) -> Option<crate::boolean::stretch_reading::Side> {
    let mut pieces = run.pieces.iter();
    pieces.find_map(|&((lo, hi), side)| (lo <= t && t <= hi).then_some(side))
}

/// **A run the span shares with a boundary edge takes no side, and lends
/// none.** A line in the lamina's plane within the band's zero of the top
/// edge over their overlap, 20 mm, past the edge's end leaving its line:
/// into the face past the kink, and out of it past the corner. The boundary
/// pass reports the edge as shared and no meeting along it, so the run is
/// walked: unplaced, and parted from the side past the edge's end by that
/// vertex's meeting. Red where a foot on the trim is taken for a side.
#[test]
fn a_run_shared_with_a_boundary_edge_takes_no_side() {
    use crate::boolean::stretch_reading::{RunOutcome, Side};
    let (body, face, surface) = kinked_lamina();
    let eps = band().zero();
    for (x, along, past) in [(0.02, -1.0, Side::In), (0.98, 1.0, Side::Out)] {
        for off in [0.0, 0.9] {
            let from = Point3::new(x, off * eps, 0.0);
            let to = Point3::new(x + along * 0.9, (off - 40.0) * eps, 0.0);
            let line = Curve3::line(from, geom_core::UnitVec3::along(to - from));
            let params = (0.0, (to - from).norm());
            let span = geom_brep::curve_pair::Span::new(&line, params);
            let Ok(RunOutcome::Read(run)) =
                super::Walk::read_run(&body, face, &surface, &span, params, band())
            else {
                panic!("the run is read, from {x}, {off} ε off")
            };
            for t in [0.001, 0.01, 0.019] {
                assert!(
                    matches!(side_at(&run, t), Some(Side::Unplaced)),
                    "along the edge at {t}, from {x}, {off} ε off: {:?}",
                    side_at(&run, t)
                );
            }
            for t in [0.021, 0.1, 0.8] {
                assert_eq!(side_at(&run, t), Some(past), "past it at {t}, from {x}");
            }
            assert!(!run.off_face(), "a run on the edge is not off the face");
        }
    }
}

/// **A span crossing the edge is read on each side of its meeting, and
/// the meeting's stretch is its own** (the premise that a run's piece
/// stands past every meeting's `within`, and a root in a run placed `In`
/// apart from one in a meeting's stretch). A line in the lamina's plane
/// crosses the top edge at right angles, long outside the face and short
/// inside it. The run outside is `Out`, the edge's meeting owns its
/// `within`, and the run inside is `In`; read as one run, the longest
/// piece's placement, outside, would answer for both. Red where a piece
/// inside a meeting's `within` joins a run: the span reads off the face.
#[test]
fn a_span_crossing_the_edge_reads_each_side_and_the_meeting_apart() {
    use crate::boolean::stretch_reading::{RunOutcome, Side};
    let (body, face, surface) = kinked_lamina();
    let line = Curve3::line(
        Point3::new(0.5, 0.3, 0.0),
        geom::stated_direction(Vec3::new(0.0, -1.0, 0.0)),
    );
    let span = geom_brep::curve_pair::Span::new(&line, (0.0, 0.31));
    let Ok(RunOutcome::Read(run)) =
        super::Walk::read_run(&body, face, &surface, &span, (0.0, 0.31), band())
    else {
        panic!("the run is read")
    };
    let sides = (side_at(&run, 0.1), side_at(&run, 0.3), side_at(&run, 0.305));
    assert_eq!(
        sides,
        (Some(Side::Out), Some(Side::Meeting), Some(Side::In)),
        "outside, at the edge, inside"
    );
    assert!(!run.off_face(), "the span crosses into the face");
    // How far the meeting's `within` runs: a parameter just inside each of
    // its ends is the meeting's, and one between `within` and `reach` on
    // either side is the run's there, past the band of the edge.
    let boundary = crate::face_boundary::face_boundary(&body, face)
        .unwrap()
        .unwrap();
    let located = geom_brep::curve_face::located_stretched(
        &span,
        &boundary.courses(),
        &boundary.lone_points(),
        band(),
    );
    let [m] = located.meetings() else {
        panic!("one meeting, the edge's: {:?}", located.meetings())
    };
    let s = m
        .stretch
        .expect("the stretched pass reads every meeting's stretch");
    let ((w0, w1), (r0, r1)) = (s.within, s.reach);
    let inset = 0.05 * (w1 - w0);
    let ends = [
        (w0 + inset, Some(Side::Meeting)),
        (w1 - inset, Some(Side::Meeting)),
        (0.5 * (r0 + w0), Some(Side::Out)),
        (0.5 * (w1 + r1), Some(Side::In)),
    ];
    for (t, want) in ends {
        assert!(
            r0 < w0 && w1 < r1,
            "the meeting's stretch has a patch either side: {s:?}"
        );
        assert_eq!(side_at(&run, t), want, "at {t:e}, the stretch {s:?}");
    }
}
