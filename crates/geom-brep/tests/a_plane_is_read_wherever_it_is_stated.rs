//! **A plane's stand-off from a point is one reading, wherever the plane
//! is stated.** Each plane×carrier arm but the cylinder's ruled lane reads
//! the stand-off of a point of its carrier (a cone's apex, a sphere's or
//! torus's centre, a cylinder's origin on its rim lane, the point a plane
//! pair's line is placed nearest) through the plane's one reading of it
//! ([`geom_brep::PlaneSite::offset`]), so a plane stated through a point
//! far along itself is read as the plane stated near: the same verdict,
//! and a section sized from the exact gap of the stored numbers. The
//! exact gap is the oracle's ([`crate::shared::stand_off`]). The ruled
//! lane's pivot height is read by hand from the stated origin, and has
//! no row here
//! (`work/oneround/the-ruled-pivot-lever-reads-a-planes-stand-off-from-its-stated-origin.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/intersect.rs",
    "crates/geom-brep/src/intersect/",
    "crates/geom-brep/tests/shared/"
];

use crate::shared::stand_off::{self, from_frame as exact_offset};
use crate::shared::surf::at_apex;
use crate::shared::tol::band;
use geom::{Curve3, Frame, Surface};
use geom_brep::intersect::{
    PlaneConeSection, PlanePlaneSection, PlaneTorusSection, plane_cone_section,
    plane_plane_section, plane_sphere_section, plane_torus_section,
};
use geom_brep::{
    PlaneCylinderSection, PlaneSite, PlaneSphereSection, Reach, SectionError,
    plane_cylinder_section,
};
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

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
    let surface = Surface::Cone(geom::Cone::at_apex(
        Frame::new(Point3::origin(), axis, radial),
        geom::ConeSlope::fixture_half_angle(alpha),
    ));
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
/// one stated at the apex, bit for bit. These statements are exact by
/// construction, so the plain dot product reads them zero too: what this
/// row pins is that no charge rides on the reading. The rows below state
/// planes inexactly and pin the reading itself.
#[test]
fn the_same_plane_through_the_apex_is_served_the_same_outcome_wherever_it_is_stated() {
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
            }
        }
    }
}

/// **A point of the needle's grazing plane 1 km along it, moved by whole
/// ulps of two of its coordinates until the stored plane misses the apex
/// by `want`**: the stored plane and its exact gap, the first lattice
/// point within `[0.5, 2]·want` of the gap, by the oracle. Moving the
/// stated origin a few ulps resolves gaps far finer than the coordinates'
/// own ulp, which `q + n·off` rounds away.
fn needle_graze_missing_by(alpha: f64, want: f64) -> (Surface<f64>, f64) {
    let (_, axis, radial) = cone(alpha);
    let plane = plane_leaning(alpha, 0.0, (axis, radial));
    let n = plane.axis();
    let q0 = Point3::new(1024.0 * n.y, -1024.0 * n.x, 0.0);
    let ulp = |x: f64| f64::from_bits(x.abs().to_bits() + 1) - x.abs();
    let (a, b) = (ulp(q0.x) * n.x, ulp(q0.y) * n.y);
    for kx in (0..=4000_i32).flat_map(|k| [k, -k]) {
        let ky = ((want - f64::from(kx) * a) / b).round();
        let q = Point3::new(q0.x + f64::from(kx) * ulp(q0.x), q0.y + ky * ulp(q0.y), 0.0);
        let frame = plane.with_origin(q);
        let gap = exact_offset(&frame, Point3::origin());
        if gap.abs() >= 0.5 * want && gap.abs() <= 2.0 * want {
            return (Surface::Plane { frame }, gap);
        }
    }
    panic!("no stated point 1 km out misses the apex by {want:e}");
}

/// **A far-stated plane truly off the apex is refused where its section's
/// start is in band, at the run's ε**: the needle's grazing plane, stated
/// 1 km along with its origin moved by whole ulps until the stored plane
/// misses the apex by `√K` zero bands of the grazing sine `M = sin 2α`,
/// so by the oracle's gap its section starts in the band from the apex.
/// The door escalates on `geom_brep::SectionPoseRead::PlaneConeApexTangent`; the same plane stated
/// exactly through the apex, 1 km out, is served the generator.
#[test]
fn a_far_stated_plane_off_the_apex_by_a_start_in_band_escalates() {
    let alpha = 1e-4_f64;
    let (cone, axis, radial) = cone(alpha);
    let m = (2.0 * alpha).sin();
    let (eps, k) = (Tol::witness().eps(), Tol::witness().k());
    let (plane, gap) = needle_graze_missing_by(alpha, k.sqrt() * eps * m);
    let start = gap.abs() / m;
    assert!(
        start > eps && start < k * eps,
        "the fixture's start {start:e} lies in the band of ε = {eps:e}"
    );
    let got = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band());
    assert!(
        matches!(
            got,
            Err(SectionError::ApexStandOff(ref d)) if d.predicate == Some(geom_brep::SectionPoseRead::PlaneConeApexTangent.erased())
        ),
        "a start {start:e} in band: {got:?}"
    );
    let n = plane_leaning(alpha, 0.0, (axis, radial)).axis();
    let exact = through(
        &plane_leaning(alpha, 0.0, (axis, radial)),
        Point3::new(1024.0 * n.y, -1024.0 * n.x, 0.0),
    );
    let got = plane_cone_section(&exact, &cone, &at_apex(&cone, 1.0), band());
    assert_eq!(kind(&got), "tangent", "the plane stated exactly 1 km out");
}

/// The cone of half-angle `1e-4` with its apex at the origin, its frame
/// as stored.
fn needle(axis: [f64; 3], radial: [f64; 3]) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        Frame::new(
            Point3::origin(),
            Vec3::new(axis[0], axis[1], axis[2]),
            Vec3::new(radial[0], radial[1], radial[2]),
        ),
        geom::ConeSlope::fixture_half_angle(1e-4),
    ))
}

/// The plane through `q` with the stored unit normal `n`, its bits kept.
fn site(q: [f64; 3], n: [f64; 3]) -> PlaneSite<f64> {
    let normal = UnitVec3::along(Vec3::new(n[0], n[1], n[2]));
    let kept = normal.get();
    assert_eq!([kept.x, kept.y, kept.z], n, "the fixture's normal is kept");
    PlaneSite::new(Point3::new(q[0], q[1], q[2]), normal)
}

/// **A grazing plane stated 1 km along itself with rounded coordinates
/// refuses at the 1e-12 row where its stored numbers put the section's
/// start in band**: the stored plane misses the apex by `4.3e-16 m`,
/// which over `M = sin 2α = 2e-4` is a start `2.15e-12 m` out, in
/// `(1e-12, 1e-11)`.
#[test]
fn a_grazing_plane_stated_a_kilometre_out_refuses_in_band_at_1e_12() {
    let q: [f64; 3] = [-631.7773158180614, 666.3859090397177, 395.9636895613466];
    let n: [f64; 3] = [-0.2985309790167537, 0.2622450809241072, -0.9176637576467794];
    let cone = needle(
        [
            -0.8306785671117028,
            -0.5448204589817033,
            0.11464635020886771,
        ],
        [0.5525665091586505, -0.7815617589853812, 0.2895366468133181],
    );
    let band = Band::new(1e-12, 1e-11).unwrap();
    let start = stand_off::exact([0.0; 3], q, n).abs() / 2e-4_f64.sin();
    assert!(
        start > 1.5e-12 && start < 5e-12,
        "the fixture's start {start:e} is in band"
    );
    let got = plane_cone_section(
        &site(q, n),
        &cone,
        &Reach::fixture(Point3::origin(), 100.0),
        band,
    );
    assert!(
        matches!(got, Err(SectionError::ApexStandOff(ref d)) if d.predicate == Some(geom_brep::SectionPoseRead::PlaneConeApexTangent.erased())),
        "{got:?}"
    );
}

/// **A plane stated one metre from a needle's apex is refused in band
/// at 1e-12**: it clears the cone by `D = −5e-5`, its stored numbers miss
/// the apex by `1.0e-16 m`, and the ellipse would reach `2.0e-12 m`.
#[test]
fn a_clearing_plane_stated_a_metre_out_refuses_in_band_at_1e_12() {
    let q = [
        -0.17305247937071547,
        0.7958978723731172,
        -0.5801718849923645,
    ];
    let n = [
        0.15546636360680566,
        -0.5596007236627043,
        -0.8140499001062861,
    ];
    let cone = needle(
        [0.9096852651684706, -0.24002227494372314, 0.3389130063396934],
        [0.362183124871633, 0.059190601066275, -0.9302257020764542],
    );
    let band = Band::new(1e-12, 1e-11).unwrap();
    let reach = stand_off::exact([0.0; 3], q, n).abs() / 5e-5;
    assert!(
        reach > 1.5e-12 && reach < 5e-12,
        "the fixture's reach {reach:e} is in band"
    );
    let got = plane_cone_section(
        &site(q, n),
        &cone,
        &Reach::fixture(Point3::origin(), 1.0),
        band,
    );
    assert!(
        matches!(got, Err(SectionError::ApexStandOff(ref d)) if d.predicate == Some(geom_brep::SectionPoseRead::PlaneConeApexPoint.erased())),
        "{got:?}"
    );
}

/// **The verdict, not only the size, is read off the exact gap**: a
/// plane stated 1 km along itself whose plain dot product
/// `(apex − q)·n` reads exactly zero while the stored numbers put the
/// apex `1.9e-14 m` off it, a reach `|δ|/|D| = 1.9e-7 m`, 188 zero bands
/// at ε 1e-9: the tilted ellipse, where the plain reading (with or
/// without its charge) serves the apex point or refuses.
#[test]
fn a_far_stated_plane_is_decided_on_its_exact_gap() {
    let q: [f64; 3] = [-491.50408275481277, 845.6312023245594, 208.16245168250316];
    let n = [
        -0.7504551416905149,
        -0.2899879837734196,
        -0.5939057581614245,
    ];
    let cone = needle(
        [
            -0.23255210334896562,
            0.9570251745886893,
            -0.1732695427115239,
        ],
        [-0.26264670171795357, 0.1097385770055635, 0.9586313967284162],
    );
    let band = Band::new(1e-9, 1e-8).unwrap();
    let plain: f64 = (0.0 - q[0]) * n[0] + (0.0 - q[1]) * n[1] + (0.0 - q[2]) * n[2];
    assert!(
        plain.abs() < 1e-15,
        "the plain reading {plain:e} is rounding"
    );
    let reach = stand_off::exact([0.0; 3], q, n).abs() / 1e-7;
    assert!(
        reach > 1e-7,
        "the exact reach {reach:e} is far past the band"
    );
    let got = plane_cone_section(
        &site(q, n),
        &cone,
        &Reach::fixture(Point3::origin(), 100.0),
        band,
    );
    assert!(
        matches!(got, Ok(PlaneConeSection::TiltedEllipse(_))),
        "{got:?}"
    );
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
/// along itself. Each oval's stored offset is the oracle's stand-off to
/// `10⁻¹⁵ m`.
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
        let meridian = geom_brep::PlaneTorusMeridian::new(
            (Point3::origin(), axis.axis(), [2.0, 0.5]),
            PlaneSite::new(q, frame.axis_unit()),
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

/// The needle's grazing plane stated 1 km out and missing the apex so
/// its section starts `start` from it, refused in `band`: the plane, the
/// cone, and the refusal's words read at a build.
fn graze_refused(start: f64, band: Band) -> (Surface<f64>, Surface<f64>, String) {
    let alpha = 1e-4_f64;
    let (cone, ..) = cone(alpha);
    let m = (2.0 * alpha).sin();
    let (plane, gap) = needle_graze_missing_by(alpha, start * m);
    let got = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band);
    let Err(e @ SectionError::ApexStandOff(_)) = got else {
        panic!(
            "a start {:e} in ({:e}, {:e}): {got:?}",
            gap.abs() / m,
            band.zero(),
            band.escalate()
        );
    };
    let words = geom_brep::recourse::Ended::ended(
        &e,
        geom_brep::recourse::ReadAt::Run(geom_brep::recourse::Reading::Build),
    );
    (plane, cone, words)
}

/// **The apex stand-off's lever is the plane stated through the apex**:
/// the far-stated grazing plane whose start is in band names it, and the
/// same plane stated through the apex is served the apex outcome, the
/// tangent generator.
#[test]
fn an_apex_stand_off_refusal_names_the_plane_stated_at_the_apex_and_that_serves_the_generator() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let (plane, cone, words) = graze_refused(3e-9, band);
    assert!(
        words.contains("Recourse: state the plane through a point at or near the cone's apex"),
        "the refusal names the restatement: {words}"
    );
    let Surface::Plane { frame, .. } = plane else {
        unreachable!()
    };
    let at_apex_stated = through(&frame, Point3::origin());
    let got = plane_cone_section(&at_apex_stated, &cone, &at_apex(&cone, 1.0), band);
    assert_eq!(kind(&got), "tangent", "the plane restated through the apex");
}

/// **The apex stand-off's tolerance, where a run admits it, serves the
/// stored plane's conic**: the far-stated grazing plane whose start is
/// `3e-9` in a band of `(1e-9, 1e-8)` is quoted a tolerance below
/// `3e-10`; read at 0.99 of the quoted one, past the edge of the band
/// the margin shows, it is served the parabola of the plane as stored.
#[test]
fn an_apex_stand_off_refusal_quotes_an_admitted_tolerance_that_serves_the_stored_planes_conic() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let (plane, cone, words) = graze_refused(3e-9, band);
    let quoted: f64 = words
        .split("tighten the tolerance below ")
        .nth(1)
        .and_then(|rest| rest.split(' ').next())
        .and_then(|x| x.parse().ok())
        .unwrap_or_else(|| panic!("the refusal quotes a tolerance: {words}"));
    assert!(
        quoted > geom_core::tolerance::EPS_MIN,
        "the quoted {quoted:e} is admitted"
    );
    let k = band.escalate() / band.zero();
    let tighter = Band::new(0.99 * quoted, 0.99 * quoted * k).unwrap();
    let got = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), tighter);
    assert!(
        matches!(got, Ok(PlaneConeSection::OpenConic(_))),
        "at 0.99 of the quoted {quoted:e}: {got:?}"
    );
}

/// **Where only a tolerance below the admission floor would decide the
/// apex stand-off, the refusal quotes none**: the far-stated grazing
/// plane whose start is near `0.9e-12` (at most `1.8e-12`) in a band of
/// `(2e-13, 2e-12)` would need a tolerance under `1.8e-13`, below
/// `EPS_MIN` (`1.97e-13`), and the ending says no admitted tolerance
/// decides it.
#[test]
fn an_apex_stand_off_past_the_admission_floor_quotes_no_tolerance() {
    let band = Band::new(2e-13, 2e-12).unwrap();
    let (_, _, words) = graze_refused(0.9e-12, band);
    assert!(
        words.contains(
            "no tolerance a run admits decides this distance of the section from the apex"
        ),
        "the floor note: {words}"
    );
    assert!(
        !words.contains("tighten the tolerance"),
        "no tolerance quoted: {words}"
    );
}
