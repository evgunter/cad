//! **A plane's stand-off from a point is one reading, wherever the plane
//! is stated.** Each plane×carrier arm reads the stand-off of a point of
//! its carrier (a cone's apex, a sphere's or torus's centre, a cylinder's
//! origin, the point a plane pair's line is placed nearest) through the
//! plane's one reading of it ([`geom_brep::PlaneSite::offset`]), so a
//! plane stated through a point far along itself is the plane stated
//! near: the same verdict, and a section sized from the exact gap of the
//! stored numbers. The exact gap is the oracle's
//! ([`geom_core::exact::Expansion::difference_dot`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/intersect.rs",
    "crates/geom-brep/src/intersect/",
    "crates/geom-brep/tests/shared/"
];

use crate::shared::surf::at_apex;
use crate::shared::tol::band;
use geom::{Curve3, Frame, Surface};
use geom_brep::intersect::{
    PlaneConeSection, PlanePlaneSection, PlaneTorusSection, plane_cone_section,
    plane_plane_section, plane_sphere_section, plane_torus_section,
};
use geom_brep::{PlaneCylinderSection, PlaneSphereSection, SectionError, plane_cylinder_section};
use geom_core::exact::Expansion;
use geom_core::test_support::fixture_lever;
use geom_core::{Point3, Tol, Vec3};

/// The exact stand-off of `p` from `plane` as stored, rounded once.
fn exact_offset(plane: &Frame<f64>, p: Point3<f64>) -> f64 {
    let (q, n) = (plane.origin(), plane.axis());
    Expansion::difference_dot([p.x, p.y, p.z], [q.x, q.y, q.z], [n.x, n.y, n.z]).estimate()
}

/// `frame` stated through `q`: the same normal and seam, bit for bit.
fn through(frame: &Frame<f64>, q: Point3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: frame.with_origin(q),
    }
}

/// Points of the plane through the origin of normal `n`, each `t` along
/// an in-plane direction spelled from `n`'s own components: exact at a
/// power-of-two `t`, so each states the same real plane.
fn on_the_plane_through_the_origin(n: Vec3<f64>) -> [(&'static str, Point3<f64>); 5] {
    let at = |t: f64, w: [f64; 3]| Point3::new(t * w[0], t * w[1], t * w[2]);
    [
        ("at the apex", Point3::origin()),
        ("1 m along", at(1.0, [n.y, -n.x, 0.0])),
        ("1 km along", at(1024.0, [n.y, -n.x, 0.0])),
        ("1 km skew", at(1024.0, [n.z, 0.0, -n.x])),
        ("1 km skew, the other way", at(-1024.0, [0.0, n.z, -n.y])),
    ]
}

/// Points far along the plane `frame`, each rounded: a generic stated
/// origin, whose stand-off from any point the oracle reads.
fn far_along(frame: &Frame<f64>) -> [Point3<f64>; 3] {
    let (o, u, v) = (frame.origin(), frame.u_ref(), frame.v_ref());
    [
        o + u * 1000.3 + v * 7.1,
        o + u * -613.7 + v * 811.9,
        o + v * -997.13,
    ]
}

/// The cone of half-angle `alpha` with its apex at the origin about a
/// tilted axis; the unit radial square to it.
fn cone(alpha: f64) -> (Surface<f64>, Vec3<f64>, Vec3<f64>) {
    let axis = Vec3::new(0.3, -0.5, 0.8).normalize();
    let radial = (Vec3::unit_x() - axis * axis.x).normalize();
    let surface = Surface::Cone {
        frame: Frame::new(Point3::origin(), axis, radial),
        half_angle: geom::HalfAngle::fixture(alpha),
    };
    (surface, axis, radial)
}

/// The plane through the apex whose normal leans `alpha + tau` off the
/// radial toward `−axis`: `tau = 0` grazes, `tau < 0` dips in.
fn plane_leaning(alpha: f64, tau: f64, (axis, radial): (Vec3<f64>, Vec3<f64>)) -> Frame<f64> {
    let n = radial * (alpha + tau).cos() - axis * (alpha + tau).sin();
    Frame::new(Point3::origin(), n, axis.cross(radial))
}

/// The apex outcome's kind, or the answer whole where it is another.
fn kind(got: &Result<PlaneConeSection<f64>, SectionError>) -> String {
    match got {
        Ok(PlaneConeSection::ApexPoint(_)) => "point".into(),
        Ok(PlaneConeSection::ApexTangentLine(_)) => "tangent".into(),
        Ok(PlaneConeSection::ApexLinePair { .. }) => "pair".into(),
        other => format!("{other:?}"),
    }
}

const NEEDLES_AND_ORDINARY: [f64; 6] = [
    1e-4,
    1e-3,
    1e-2,
    1e-1,
    core::f64::consts::FRAC_PI_6,
    core::f64::consts::FRAC_PI_4,
];

/// **The same plane through a cone's apex, stated at the apex, 1 m and
/// 1 km along itself and 1 km along two skew directions, is served the
/// same apex outcome**: the point, the tangent generator and the line
/// pair, on needle cones and ordinary ones. Each statement holds the
/// apex exactly (the oracle's gap is zero), so the served answer is the
/// one stated at the apex, bit for bit.
#[test]
fn the_same_plane_through_the_apex_is_served_the_same_outcome_wherever_it_is_stated() {
    let mut rows = 0;
    for alpha in NEEDLES_AND_ORDINARY {
        let (cone, axis, radial) = cone(alpha);
        for (want, tau) in [
            ("point", 0.5 * alpha),
            ("tangent", 0.0),
            ("pair", -0.5 * alpha),
        ] {
            let plane = plane_leaning(alpha, tau, (axis, radial));
            let section =
                |s: &Surface<f64>| plane_cone_section(s, &cone, &at_apex(&cone, 1.0), band());
            let at_apex = section(&through(&plane, Point3::origin()));
            assert_eq!(kind(&at_apex), want, "α = {alpha:e}, stated at the apex");
            for (name, q) in on_the_plane_through_the_origin(plane.axis()) {
                let stated = through(&plane, q);
                let Surface::Plane { frame, .. } = stated else {
                    unreachable!()
                };
                assert_eq!(
                    exact_offset(&frame, Point3::origin()),
                    0.0,
                    "α = {alpha:e} {want}, {name}: the fixture states the plane through the apex"
                );
                let got = section(&stated);
                assert_eq!(
                    format!("{got:?}"),
                    format!("{at_apex:?}"),
                    "α = {alpha:e} {want}, {name}: served otherwise than stated at the apex"
                );
                rows += 1;
            }
        }
    }
    assert_eq!(rows, 90, "every row ran");
}

/// The needle's grazing plane, stated 1 km along itself, then moved off
/// the apex along its normal by `off`: the plane as stored and its exact
/// gap from the apex.
fn needle_graze_moved(alpha: f64, off: f64) -> (Surface<f64>, f64) {
    let (_, axis, radial) = cone(alpha);
    let plane = plane_leaning(alpha, 0.0, (axis, radial));
    let n = plane.axis();
    let q = Point3::new(1024.0 * n.y, -1024.0 * n.x, 0.0) + n * off;
    let frame = plane.with_origin(q);
    (
        Surface::Plane { frame },
        exact_offset(&frame, Point3::origin()),
    )
}

/// **A far-stated plane truly off the apex is refused where its section's
/// start is in band**: the needle's grazing plane, stated 1 km along and
/// moved off the apex by `3` zero bands of the grazing sine
/// `M = sin 2α`, so by the oracle's gap its section starts in the band
/// from the apex. The door escalates on `pn_apex_tangent_reach`; the
/// same plane moved by a tenth of the band's zero is served the
/// generator. The band is pinned at `(10⁻⁹, 10⁻⁸)`: a gap of a few zero
/// bands times `M` is a few `10⁻¹³ m`, which a point stated 1 km out
/// resolves at that band and not at a narrower one.
#[test]
fn a_far_stated_plane_off_the_apex_by_a_start_in_band_escalates() {
    let alpha = 1e-4_f64;
    let (cone, ..) = cone(alpha);
    let m = (2.0 * alpha).sin();
    let (zero, escalate) = (1e-9, 1e-8);
    let band = geom_core::Band::new(zero, escalate).unwrap();
    for (off, in_band) in [(3.0 * zero * m, true), (0.1 * zero * m, false)] {
        let (plane, gap) = needle_graze_moved(alpha, off);
        let start = gap.abs() / m;
        let got = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band);
        if in_band {
            assert!(
                start > zero && start < escalate,
                "the fixture's start {start:e} lies in the band"
            );
            assert!(
                matches!(
                    got,
                    Err(SectionError::Escalated(ref d)) if d.predicate == Some("pn_apex_tangent_reach")
                ),
                "a start {start:e} in band: {got:?}"
            );
        } else {
            assert!(
                start < zero,
                "the fixture's start {start:e} lies in the zero band"
            );
            assert_eq!(kind(&got), "tangent", "a start {start:e} in the zero band");
        }
    }
}

/// **A far-stated plane decidedly off the apex is served its real
/// section, sized from its exact gap**: a needle cone (`α = 1e-4`) cut
/// by a plane that clears it at the apex (`τ = α/2`, an ellipse), moved
/// off the apex by `10⁻³`, stated near the apex and at three points
/// some 1 km along itself. The ellipse's semi-axes are the gap times a
/// factor of the tilt alone, so each over the oracle's gap is the same
/// for every statement, to the rounding of its own few operations. The
/// plain dot product `(apex − origin)·n` from the far statements is off
/// by some `10⁻¹³ m`, which this reads as a relative `10⁻⁷`.
#[test]
fn a_far_stated_plane_off_the_apex_is_served_its_section_sized_from_its_exact_gap() {
    let alpha = 1e-4_f64;
    let (cone, axis, radial) = cone(alpha);
    let plane = plane_leaning(alpha, 0.5 * alpha, (axis, radial));
    let off = 1e-3;
    let near = plane.with_origin(Point3::origin() - plane.axis() * off);
    let per_gap = |frame: &Frame<f64>| {
        let got = plane_cone_section(
            &Surface::Plane { frame: *frame },
            &cone,
            &at_apex(&cone, 1.0),
            band(),
        );
        let Ok(PlaneConeSection::TiltedEllipse(Curve3::Ellipse(e))) = got else {
            panic!("a plane {off:e} off the needle's apex: {got:?}");
        };
        let (a, b) = e.semi_axes();
        let gap = exact_offset(frame, Point3::origin()).abs();
        (a / gap, b / gap)
    };
    let want = per_gap(&near);
    for q in far_along(&near) {
        let frame = near.with_origin(q);
        let got = per_gap(&frame);
        for (what, g, w) in [("major", got.0, want.0), ("minor", got.1, want.1)] {
            assert!(
                ((g - w) / w).abs() < 1e-12,
                "stated at {q:?}: the {what} semi-axis per unit of exact gap reads {g:e}, \
                 {w:e} stated near"
            );
        }
    }
}

/// **A far-stated plane along a generator, off the apex, is served its
/// parabola placed from its exact gap**: the needle's grazing plane
/// moved off the apex by `10⁻³`, stated at three points some 1 km
/// along itself. The parabola's vertex stands from the apex along a
/// direction of the tilt alone, at a distance that is the gap times a
/// factor of it, so the vertex's offset from the apex over the oracle's
/// gap is the same for every statement, to a relative `10⁻¹²`.
#[test]
fn a_far_stated_plane_along_a_generator_is_served_its_parabola_from_its_exact_gap() {
    let alpha = 1e-4_f64;
    let (cone, axis, radial) = cone(alpha);
    let plane = plane_leaning(alpha, 0.0, (axis, radial));
    let off = 1e-3;
    let near = plane.with_origin(Point3::origin() - plane.axis() * off);
    let per_gap = |frame: &Frame<f64>| {
        let got = plane_cone_section(
            &Surface::Plane { frame: *frame },
            &cone,
            &at_apex(&cone, 1.0),
            band(),
        );
        let Ok(PlaneConeSection::OpenConic(conic)) = got else {
            panic!("a plane {off:e} off the needle's apex along a generator: {got:?}");
        };
        let vertex = conic.branch_at(Point3::origin(), band()).unwrap().vertex();
        (vertex - Point3::origin()) / exact_offset(frame, Point3::origin())
    };
    let want = per_gap(&near);
    for q in far_along(&near) {
        let got = per_gap(&near.with_origin(q));
        assert!(
            (got - want).norm() < 1e-12 * want.norm(),
            "stated at {q:?}: the vertex per unit of exact gap reads {got:?}, {want:?} stated near"
        );
    }
}

/// **A sphere's section by a far-stated plane is sized from the centre's
/// exact stand-off**: a unit sphere and a skew plane `10⁻³` short of
/// tangency, stated at three points some 1 km along itself. The circle's
/// radius `√((r − |s|)(r + |s|))` read from the oracle's `s` is served
/// to a relative `10⁻¹²`; the plain dot product's `10⁻¹³ m` would move it
/// by a relative `10⁻¹⁰` or more.
#[test]
fn a_far_stated_plane_cuts_a_sphere_on_its_exact_stand_off() {
    let sphere = crate::shared::surf::sphere::<f64>(1.0);
    let n = Vec3::new(0.48, 0.6, -0.64).normalize();
    let s0 = 1.0 - 1e-3;
    let plane = Frame::new(
        Point3::origin() + n * s0,
        n,
        n.cross(Vec3::unit_z()).normalize(),
    );
    for q in far_along(&plane) {
        let frame = plane.with_origin(q);
        let s = exact_offset(&frame, Point3::origin()).abs();
        let want = ((1.0 - s) * (1.0 + s)).sqrt();
        let got = plane_sphere_section(&Surface::Plane { frame }, &sphere, band());
        let Ok(PlaneSphereSection::Circle(Curve3::Circle(c))) = got else {
            panic!("stated at {q:?}: {got:?}");
        };
        assert!(
            ((c.radius() - want) / want).abs() < 1e-12,
            "stated at {q:?}: radius {:e}, {want:e} from the exact stand-off",
            c.radius()
        );
    }
}

/// A unit-ish frame about a skew axis through the origin.
fn skew_frame() -> Frame<f64> {
    let a = Vec3::new(-0.36, 0.48, 0.8).normalize();
    Frame::new(Point3::origin(), a, a.cross(Vec3::unit_x()).normalize())
}

/// **A torus's axis-normal section by a far-stated plane is sized from
/// the centre's exact stand-off**: a ring torus (`R = 2`, `r = 0.5`)
/// about a skew axis and the plane square to it `10⁻³` short of its
/// cap, stated at three points some 1 km along itself. The circles'
/// half-width `√((r − |h|)(r + |h|))` from the oracle's `h` is served to
/// a relative `10⁻¹²`.
#[test]
fn a_far_stated_plane_cuts_a_torus_on_its_exact_stand_off() {
    let (big, small) = (2.0, 0.5);
    let axis = skew_frame();
    let torus = Surface::Torus {
        frame: axis,
        ring: geom::RingTorus::fixture_at(big, small, Tol::witness()),
    };
    let h0 = small - 1e-3;
    let plane = axis.with_origin(Point3::origin() + axis.axis() * h0);
    for q in far_along(&plane) {
        let frame = plane.with_origin(q);
        let h = exact_offset(&frame, Point3::origin()).abs();
        let want = ((small - h) * (small + h)).sqrt();
        let got = plane_torus_section(
            &Surface::Plane { frame },
            &torus,
            fixture_lever(3.0),
            band(),
        );
        let Ok(PlaneTorusSection::ConcentricCircles {
            c1: Curve3::Circle(outer),
            ..
        }) = got
        else {
            panic!("stated at {q:?}: {got:?}");
        };
        let w = outer.radius() - big;
        assert!(
            ((w - want) / want).abs() < 1e-12,
            "stated at {q:?}: half-width {w:e}, {want:e} from the exact stand-off"
        );
    }
}

/// **A torus's spiric section by a far-stated plane stands at the
/// centre's exact stand-off**: the ring torus about a skew axis and a
/// plane along its axis `0.7` off it, stated at three points some 1 km
/// along itself. Each oval's stored offset is the oracle's stand-off,
/// rounded once, to `10⁻¹⁵ m`.
#[test]
fn a_far_stated_plane_along_a_torus_axis_cuts_its_ovals_at_its_exact_stand_off() {
    let axis = skew_frame();
    let torus = Surface::Torus {
        frame: axis,
        ring: geom::RingTorus::fixture_at(2.0, 0.5, Tol::witness()),
    };
    let n = axis.u_ref();
    let plane = Frame::new(Point3::origin() + n * 0.7, n, axis.axis());
    for q in far_along(&plane) {
        let frame = plane.with_origin(q);
        let want = exact_offset(&frame, Point3::origin()).abs();
        let got = plane_torus_section(
            &Surface::Plane { frame },
            &torus,
            fixture_lever(3.0),
            band(),
        );
        let Ok(PlaneTorusSection::SpiricOvals {
            s1: Curve3::Spiric { offset, .. },
            ..
        }) = got
        else {
            panic!("stated at {q:?}: {got:?}");
        };
        assert!(
            (offset.abs() - want).abs() < 1e-15,
            "stated at {q:?}: the oval stands {offset:e} off the centre, {want:e} by the oracle"
        );
    }
}

/// **A tilted plane's meridian reading of a torus stands on the plane as
/// stored**: the ring torus about a skew axis and a plane tilted `0.3`
/// off it through the near tube, stated at three points some 1 km along
/// itself. The null loop's witness point, built from the centre's
/// stand-off, stands off the stored plane by no more than `2·10⁻¹⁵ m`
/// (some `2·10⁻¹⁶ m`), by the oracle; the plain dot product from the far
/// statements stands it some `10⁻¹⁴ m` off.
#[test]
fn a_far_stated_tilted_plane_reads_a_torus_meridian_on_the_plane() {
    let axis = skew_frame();
    let n = (axis.u_ref() * 0.3_f64.cos() + axis.axis() * 0.3_f64.sin()).normalize();
    let plane = Frame::new(Point3::origin() + n * 1.6, n, axis.v_ref());
    for q in far_along(&plane) {
        let frame = plane.with_origin(q);
        let meridian = geom_brep::PlaneTorusMeridian::of_site(
            (Point3::origin(), axis.axis(), [2.0, 0.5]),
            geom_brep::PlaneSite::new(q, n),
        );
        let witness = meridian.null_witness(true).unwrap();
        let off = exact_offset(&frame, witness);
        assert!(
            off.abs() < 2e-15,
            "stated at {q:?}: the null loop's witness stands {off:e} off the plane"
        );
    }
}

/// **A cylinder's rim by a far-stated plane is centred where the axis
/// meets the plane as stored**: a unit cylinder about a skew axis and
/// the plane square to it `0.5` up, stated at three points some 1 km
/// along itself. The rim's centre stands off the stored plane by no more
/// than its own rounding, `10⁻¹⁵ m`, by the oracle; the plain dot
/// product's `10⁻¹³ m` would stand it off by that.
#[test]
fn a_far_stated_plane_centres_a_cylinders_rim_on_the_plane() {
    let axis = skew_frame();
    let cylinder = Surface::Cylinder {
        frame: axis,
        radius: geom::Radius::fixture_at(1.0, Tol::witness()),
    };
    let plane = axis.with_origin(Point3::origin() + axis.axis() * 0.5);
    for q in far_along(&plane) {
        let frame = plane.with_origin(q);
        let got = plane_cylinder_section(
            &Surface::Plane { frame },
            &cylinder,
            &geom_brep::Reach::fixture(Point3::origin(), 2.0),
            band(),
        );
        let Ok(PlaneCylinderSection::Rim(Curve3::Circle(c))) = got else {
            panic!("stated at {q:?}: {got:?}");
        };
        let off = exact_offset(&frame, c.frame().origin());
        assert!(
            off.abs() < 1e-15,
            "stated at {q:?}: the rim's centre stands {off:e} off the plane"
        );
    }
}

/// **Two far-stated planes cut in a line on both**: two planes `0.1`
/// apart in tilt through a point near the origin, each stated at points
/// some 1 km along itself; the line is placed at its point nearest the
/// origin, which stands off each plane as stored by no more than
/// `4·10⁻¹⁶ m` (some `3·10⁻¹⁷ m`), by the oracle. The plain dot product
/// from the far statements stands it some `2·10⁻¹⁵ m` off.
#[test]
fn two_far_stated_planes_cut_in_a_line_on_both() {
    let first = Frame::new(
        Point3::new(0.1, 0.2, 0.3),
        Vec3::new(0.48, 0.6, -0.64).normalize(),
        Vec3::new(0.8, -0.6, 0.0),
    );
    let lean = Vec3::new(0.8, -0.6, 0.0) * 0.1;
    let n2 = (first.axis() + lean).normalize();
    let second = Frame::new(
        Point3::new(0.1, 0.2, 0.3),
        n2,
        n2.cross(Vec3::unit_z()).normalize(),
    );
    for (q1, q2) in far_along(&first).into_iter().zip(far_along(&second)) {
        let (f1, f2) = (first.with_origin(q1), second.with_origin(q2));
        let got = plane_plane_section(
            &Surface::Plane { frame: f1 },
            &Surface::Plane { frame: f2 },
            fixture_lever(1.0),
            Point3::origin(),
            band(),
        );
        let Ok(PlanePlaneSection::Line(Curve3::Line(line))) = got else {
            panic!("stated at {q1:?}, {q2:?}: {got:?}");
        };
        for (which, f) in [("first", f1), ("second", f2)] {
            let off = exact_offset(&f, line.origin);
            assert!(
                off.abs() < 4e-16,
                "stated at {q1:?}, {q2:?}: the line's point stands {off:e} off the {which} plane"
            );
        }
    }
}
