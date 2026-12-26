//! **An edge off its spline wall ends as its incidence read, whichever
//! lane refuses it** (D3, D4 ¶1 (iv)). The spline lanes read a carrier
//! against a spline wall through an image of it, by upper bounds, and
//! their own refusals end as a limit of the kernel ("loosen the
//! tolerance"). The edge door reads the carrier's distance from the wall
//! where a lane refuses: past the band the edge is off its wall, the
//! kernel's defect at a build and the damaged file at the import door,
//! whatever the file's coincidence distance; in band it ends in the lever
//! that moves the geometry.
//!
//! Each row states one edge on a pair with a spline wall, its carrier a
//! distance `off` outside the wall and on the pair's other surface, so the
//! wall alone refuses it. Every lane of the door has a row: the plane pair
//! (`Intersection`), a cylinder's pair, two spline walls', `OnPair` over a
//! net and over an arc, with the wall's image derived and stated, and a
//! shared row. Read at `f64` and at `Interval`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::shared::fixture::{kv1, quarter_cylinder_wall, segment, transverse_plane};
use crate::shared::surf::table;
use crate::shared::tol::{band, eps};
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::recourse::{INCIDENCE_UNSHOWN, Reading};
use geom_brep::{
    CertCheck, CertifyError, CurveSelector, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec,
    IncidenceRead, NurbsLane, PlaneNurbsRefusal, SharedRow, SsiLimb, StatedImage, Structural,
    SurfacePair, pick_arc_rim,
};
use geom_core::lift::Embed;
use geom_core::{CertifiedBounds, Certifies, FileCoincidence, Interval, Point3, Vec3};

const QUARTER: f64 = core::f64::consts::FRAC_PI_2;

/// The unit quarter cylinder `x² + y² = 1`, `z ∈ [0, 1]`.
fn wall() -> Surface<f64> {
    Surface::Nurbs(Arc::new(quarter_cylinder_wall()))
}

/// The plane through the origin with normal `n`.
fn plane(n: Vec3<f64>, u: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), n, u),
    }
}

/// The wall's ruling at 45°, moved `off` out along its radius.
fn slant(off: f64) -> Curve3<f64> {
    let r = (1.0 + off) * core::f64::consts::FRAC_1_SQRT_2;
    let at = |z| Point3::new(r, r, z);
    Curve3::Nurbs(Arc::new(segment(at(0.0), at(1.0))))
}

/// The wall's ruling at `y = 0`, moved `off` out along `x`.
fn ruling(off: f64) -> Curve3<f64> {
    let at = |z| Point3::new(1.0 + off, 0.0, z);
    Curve3::Nurbs(Arc::new(segment(at(0.0), at(1.0))))
}

/// The wall's rim at `z = 0`, its radius `off` more than the wall's.
fn rim(off: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0 + off),
        Vec3::unit_x(),
    )
}

/// The flat patch over the unit square, its corners `p`'s.
fn flat(p: impl Fn(f64, f64) -> Point3<f64>) -> Surface<f64> {
    let control = vec![p(0.0, 0.0), p(0.0, 1.0), p(1.0, 0.0), p(1.0, 1.0)];
    let net = NurbsSurface::new(kv1(), kv1(), control, vec![1.0; 4]).unwrap();
    Surface::Nurbs(Arc::new(net))
}

/// The quarter annulus `r ∈ [1, 2]` in `z = 0`: its `v = 0` row is the
/// wall's rim.
fn annulus() -> Surface<f64> {
    let wall = quarter_cylinder_wall();
    let net = wall.map_points_indexed(|i, p| {
        let r = if i % 2 == 0 { 1.0 } else { 2.0 };
        Point3::new(r * p.x, r * p.y, 0.0)
    });
    Surface::Nurbs(Arc::new(net))
}

/// How an edge is stated on its pair.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    /// The pair's crossing, picked by a witness point.
    Crossing,
    /// On both, the wall's image derived.
    OnPair,
    /// On both, the wall's image stated: the true rim's.
    OnPairStated,
    /// One row of both walls' charts: the true rim's.
    SharedRow,
}

/// `carrier` over `[0, end]`, stated as `form` on `pair`, whose second
/// surface is [`wall`], through the edge door at `T`.
fn door<T: Certifies + CertifiedBounds>(
    form: Form,
    pair: [Surface<f64>; 2],
    carrier: &Curve3<f64>,
    end: f64,
) -> Result<EdgeCurve<T>, CertifyError> {
    let f = T::from_f64;
    let pair = pair.map(|s| s.fixture_at(Embed));
    let carrier: Curve3<T> = carrier.fixture_at(Embed);
    let row = |s: &Surface<T>| {
        pick_arc_rim(&rim(0.0).fixture_at(Embed), (f(0.0), f(end)), s, band())
            .expect("the pick decides")
            .expect("the rim is a row of the wall")
    };
    let (keys, lookup) = table(pair.to_vec());
    let named = SurfacePair::new(keys[0], keys[1]);
    let crossing = |selector| EdgeDescriptionSpec::Intersection {
        pair: named,
        selector,
    };
    let (mid, ends) = (f(0.5 * end), [f(0.0), f(end)].map(|t| carrier.eval(t)));
    let description = match form {
        Form::Crossing => crossing(CurveSelector::Witness(carrier.eval(mid))),
        Form::OnPair | Form::OnPairStated => EdgeDescriptionSpec::on_pair(named),
        Form::SharedRow => crossing(CurveSelector::Structural(Structural::SharedRow(
            SharedRow::new(named, (keys[0], row(&pair[0])), (keys[1], row(&pair[1])))
                .expect("two rows make a shared row"),
        ))),
    };
    let stated = (form == Form::OnPairStated).then(|| StatedImage {
        surface: keys[1],
        pcurve: row(&pair[1]),
    });
    EdgeCurve::certify_stated(
        EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: f(0.0),
            param_end: f(end),
        },
        ends[0],
        ends[1],
        lookup,
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(f(1.0))),
        band(),
        NurbsLane::certified(),
        stated.as_ref(),
    )
}

/// The lanes: a name, the form, the other surface at a carrier `off` the
/// wall, the carrier and its end.
type Lane = (
    &'static str,
    Form,
    fn(f64) -> Surface<f64>,
    fn(f64) -> Curve3<f64>,
    f64,
);

const LANES: [Lane; 7] = [
    (
        "a plane's crossing",
        Form::Crossing,
        |_| transverse_plane(),
        ruling,
        1.0,
    ),
    // The cylinder of radius 1/2 whose axis stands beside the ruling, which
    // it crosses the wall along squarely.
    ("a cylinder's crossing", Form::Crossing, beside, ruling, 1.0),
    (
        "two spline walls' crossing",
        Form::Crossing,
        |_| fin(),
        slant,
        1.0,
    ),
    (
        "a net on a pair",
        Form::OnPair,
        |_| transverse_plane(),
        ruling,
        1.0,
    ),
    ("an arc on a pair", Form::OnPair, |_| cap(), rim, QUARTER),
    (
        "a stated arc on a pair",
        Form::OnPairStated,
        |_| cap(),
        rim,
        QUARTER,
    ),
    ("a shared row", Form::SharedRow, |_| annulus(), rim, QUARTER),
];

fn cap() -> Surface<f64> {
    plane(Vec3::new(0.0, 0.0, -1.0), Vec3::unit_x())
}

/// The flat patch through the `z` axis at 45°, `r ∈ [1/2, 3/2]`, past the
/// wall's ends in `z`.
fn fin() -> Surface<f64> {
    flat(|a, b| {
        let r = (0.5 + a) * core::f64::consts::FRAC_1_SQRT_2;
        Point3::new(r, r, 3.0 * b - 1.0)
    })
}

fn beside(off: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(1.0 + off, 0.5, 0.0),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
        radius: geom::Radius::fixture_at(0.5, geom_core::Tol::witness()),
    }
}

/// What the door's refusal reads and how it ends, at each door.
fn ends_as_its_read(what: &str, refusal: &CertifyError, in_band: bool) {
    match refusal.incidence_read() {
        Some(IncidenceRead::Undecided(_)) if in_band => {}
        Some(IncidenceRead::Off(_)) if !in_band => {}
        _ => panic!("{what}: {refusal:?}"),
    }
    assert_eq!(
        refusal.decision().map(|(check, _)| check),
        Some(CertCheck::ChartIncidence),
        "{what}"
    );
    let build = refusal.ending(Reading::Build).unwrap();
    let rest = refusal.ending(Reading::AtRest).unwrap();
    let import = |eps_in| refusal.ending(FileCoincidence::new(eps_in)).unwrap();
    if in_band {
        for text in [&build, &rest] {
            assert!(text.contains(INCIDENCE_UNSHOWN.lever), "{what}: {text}");
            assert!(!text.contains("loosen"), "{what}: {text}");
        }
    } else {
        assert_eq!(build, geom_core::KERNEL_DEFECT_ENDING, "{what}");
        assert_eq!(rest, geom_core::KERNEL_OR_FILE_DEFECT_ENDING, "{what}");
        // A coincidence distance under the miss and one past it.
        for eps_in in [2.0 * eps(), 10.0] {
            assert_eq!(import(eps_in), geom_core::DAMAGED_FILE_ENDING, "{what}");
        }
    }
}

fn every_lane<T: Certifies + CertifiedBounds>() {
    let b = band();
    for (what, form, other, carrier, end) in LANES {
        let at = |off: f64| door::<T>(form, [other(off), wall()], &carrier(off), end);
        at(0.0).unwrap_or_else(|e| panic!("{what}: on its wall it certifies: {e:?}"));
        for (off, in_band) in [
            (0.5 * (b.zero() + b.escalate()), true),
            (1.01 * b.escalate(), false),
            (1e3 * eps(), false),
            (0.1, false),
        ] {
            let what = format!("{what}, {off:e} off, at {}", T::NAME);
            let refusal = at(off).expect_err(&what);
            println!("{what}: {refusal:?}");
            ends_as_its_read(&what, &refusal, in_band);
        }
    }
}

#[test]
fn an_edge_off_its_spline_wall_ends_as_its_incidence_read_at_f64() {
    every_lane::<f64>();
}

#[test]
fn an_edge_off_its_spline_wall_ends_as_its_incidence_read_at_interval() {
    every_lane::<Interval>();
}

/// **The lane's own refusal stands where the wall is not what refuses.**
/// A carrier in band of its wall and far off its plane is off the plane,
/// which limb 1 measures: the in-band read says less. A net that leaves
/// the wall only past the edge's end is on the wall where the edge is, and
/// the lane, which proves over the whole net, says so of the net.
#[test]
fn a_refusal_the_wall_does_not_make_stands() {
    let b = band();
    let on_plane = [transverse_plane(), wall()];
    let (side, out) = (1e-3_f64, 0.5 * (b.zero() + b.escalate()));
    let x = (1.0 - side * side).sqrt() + out;
    let at = |z| Point3::new(x, side, z);
    let beside = Curve3::Nurbs(Arc::new(segment(at(0.0), at(1.0))));
    let refusal = door::<f64>(Form::Crossing, on_plane.clone(), &beside, 1.0)
        .expect_err("the carrier is off the plane");
    assert!(
        matches!(
            refusal,
            CertifyError::PlaneNurbs(PlaneNurbsRefusal::Limb {
                limb: SsiLimb::OnLocus,
                ..
            })
        ),
        "{refusal:?}"
    );

    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let bent = vec![
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.5),
        Point3::new(1.1, 0.0, 1.0),
    ];
    let bent = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(knots, bent, vec![1.0; 3]).unwrap(),
    ));
    let refusal = door::<f64>(Form::Crossing, on_plane, &bent, 0.5)
        .expect_err("the lane proves over the whole net");
    assert!(refusal.incidence_read().is_none(), "{refusal:?}");
}
