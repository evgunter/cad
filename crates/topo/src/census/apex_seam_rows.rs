//! **A cone's apex is read on the half its face lies on, whatever slope its
//! seam's spline leaves it by** (`rest::apex`). See this directory's README.
//!
//! Two solids of one shell each, whose one touch is a cone's apex on the
//! block's own bottom face. The cone is wide, 80° at the half-angle, so a seam
//! that leaves the apex 14° off its ruling points at the other half of the
//! double cone. It is back on its ruling within some ε, and stays within ε of
//! it, which is all that its certificate says.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::euler::MevSite;
use crate::test_support_fixtures::{brick, cone_cap_in, seamless_cone_band_on};
use geom::{Curve3, NurbsCurve2, NurbsCurve3};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, StatedCurve};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Affine3, Point2, Tol, Vec3};
use std::sync::Arc;

type P = Point3<f64>;

/// A scalar the bodies are built at, and its value as a float, by which a
/// face or a corner is found.
trait Scalar:
    crate::props::CertifiedPolicy + geom_core::CertifiedBounds + geom_brep::ScalarLanes
{
    fn near(self) -> f64;
}

impl Scalar for f64 {
    fn near(self) -> f64 {
        self
    }
}

impl Scalar for geom_core::Interval {
    fn near(self) -> f64 {
        use geom_core::test_support::RawEnds;
        f64::midpoint(RawEnds::lo(self), RawEnds::hi(self))
    }
}

/// Clamped knots at any scalar.
fn clamped<T: Scalar>(knots: &[f64], degree: usize) -> Knots<T> {
    let knots = KnotVector::clamped(knots.to_vec(), degree).unwrap();
    Knots::<f64>::from(knots).fixture_at(T::from_f64)
}

/// A point of the body, as floats.
fn floats<T: Scalar>(p: Point3<T>) -> P {
    P::new(p.x.near(), p.y.near(), p.z.near())
}

/// The cone's half-angle, and its height.
const WIDE: f64 = 1.4;
const HIGH: f64 = 0.1;
/// Where the apex stands.
const TIP: P = P::new(2.0, 0.0, 0.0);

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

fn at<T: Scalar>(body: &Body<T>, v: VertexKey) -> Point3<T> {
    *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
}

fn moved<T: Scalar>(body: &Body<T>, by: &Affine3<T>) -> Body<T> {
    crate::transform_rigid(body, &geom_core::test_support::rigid(by, tol())).unwrap()
}

/// The face at height `z` that looks up (`up` 1) or down (−1), of those not
/// in `but`.
fn level<T: Scalar>(body: &Body<T>, z: f64, up: f64, but: &[FaceKey]) -> FaceKey {
    let holds = |f: FaceKey| {
        let normal = crate::face_normal::face_outward_normal(body, f)?;
        let outer = body.get_face(f)?.outer;
        let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer)?.boundary else {
            return None;
        };
        let start = floats(at(body, body.get_half_edge(first)?.start));
        (normal.vec().z.near() * up > 0.99 && (start.z - z).abs() < 1e-9).then_some(())
    };
    body.faces()
        .map(|(f, _)| f)
        .find(|&f| !but.contains(&f) && holds(f).is_some())
        .unwrap()
}

/// `part` made one with `body` through its face at `z` that looks against
/// `body`'s there, which looks `up`.
fn glue<T: Scalar>(body: &mut Body<T>, part: &Body<T>, z: f64, up: f64) {
    let own: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
    let on = level(body, z, up, &[]);
    super::self_touch_curved::graft_in(body, part);
    let foot = level(body, z, -up, &own);
    let carried = body.kfmrh_carried_redescriptions(on, foot).unwrap();
    body.kfmrh_describing(on, foot, &carried, tol()).unwrap();
}

/// The cone, apex at the origin and base at `z = HIGH`, with one seam from
/// its rim to the apex, which leaves the apex `off` from its ruling.
fn cone<T: Scalar>(off: f64) -> Body<T> {
    let k = T::from_f64;
    let (mut body, wall) = cone_cap_in::<T>(WIDE, HIGH, tol());
    let outer = body.get_face(wall).unwrap().outer;
    let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
    else {
        panic!("the wall has a rim")
    };
    let rim = at(&body, body.get_half_edge(first).unwrap().start);
    let surface = body.get_face(wall).unwrap().surface;
    let long = (rim - Point3::origin()).norm();
    let ruling = (rim - Point3::origin()) * (T::one() / long);
    let spec = |description, carrier| EdgeCurveSpec {
        description,
        carrier: StatedCurve::new(carrier),
        param_start: T::zero(),
        param_end: long,
    };
    let straight = Curve3::line(rim, geom_core::UnitVec3::along(-ruling));
    let site = MevSite::Fan {
        he1: first,
        he2: first,
    };
    let seam = body
        .mev(
            site,
            Point3::origin(),
            spec(EdgeDescriptionSpec::wrap(surface), straight),
            tol(),
        )
        .unwrap()
        .edge;
    if off != 0.0 {
        // Two cubics joined with one tangent, the last over a stretch so short
        // that the spline strays 0.4 ε from the ruling at most.
        let down = (ruling * ruling.z - Vec3::unit_z()).normalize();
        let leaves = ruling * k(off.cos()) + down * k(off.sin());
        let last = 0.4 * tol().eps() / (4.0 / 27.0 * off.tan());
        let on = |s: T| Point3::origin() + ruling * s;
        let (length, third) = (long.near(), k(1.0 / 3.0));
        let first = long - k(last);
        let poles = vec![
            rim,
            on(long - first * third),
            on(long - first * third - first * third),
            on(k(last * 2.0 / 3.0)),
            Point3::origin() + leaves * k(last / 3.0),
            Point3::origin(),
        ];
        let join = length - last;
        let knots = [
            0.0, 0.0, 0.0, 0.0, join, join, length, length, length, length,
        ];
        let knots = clamped::<T>(&knots, 3);
        let curve = NurbsCurve3::new(knots, poles, vec![T::one(); 6]).unwrap();
        // The ruling's own image, stated as a net: none is derived at an apex.
        crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
        let half = body.get_edge(seam).unwrap().he_plus;
        let image = body.pcurve(half).unwrap().pcurve().clone();
        let ends: Vec<Point2<T>> = vec![image.eval(T::zero()), image.eval(long)];
        let knots = clamped::<T>(&[0.0, 0.0, length, length], 1);
        let image = NurbsCurve2::new(knots, ends, vec![T::one(); 2]).unwrap();
        let description = EdgeDescriptionSpec::Chart {
            surface,
            image: Some(Box::new(geom_brep::Pcurve::General(Arc::new(image)))),
            wrap: true,
            declared: None,
        };
        let spec = spec(description, Curve3::Nurbs(Arc::new(curve)));
        body.set_edge_curve(seam, spec, tol()).unwrap();
    }
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    body.join_edges(band(), tol()).unwrap();
    body
}

/// Tier 3 passes `body` turned by `pose`; what tier 3′ says, the apex on the
/// bottom on record.
fn read<T: Scalar>(mut body: Body<T>, pose: &Affine3<T>) -> Result<(), Vec<ValidationError>> {
    let bottom = level(&body, 0.0, -1.0, &[]);
    let tip = body
        .vertices()
        .map(|(v, _)| v)
        .find(|&v| (floats(at(&body, v)) - TIP).norm() < 1e-9)
        .unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    let body = moved(&body, pose);
    crate::validate_geometric(&body, tol()).unwrap();
    assert_eq!((body.solids().count(), body.shells().count()), (1, 1));
    let pair = (crate::Cell::Vertex(tip), crate::Cell::Face(bottom));
    let records = crate::test_support::records(&body, [pair]);
    crate::validate_pseudomanifold(&body, &records, tol()).map(|_| ())
}

fn block<T: Scalar>(high: f64) -> Body<T> {
    brick::<T>((-1.0, 3.5), (-1.5, 1.5), (0.0, high), tol())
}

fn to_tip<T: Scalar>() -> Affine3<T> {
    Affine3::translation(Point3::new(T::from_f64(TIP.x), T::zero(), T::zero()) - Point3::origin())
}

/// Along the axes, and turned off all three.
fn poses<T: Scalar>() -> [Affine3<T>; 2] {
    let k = T::from_f64;
    let about = Vec3::new(k(0.3), k(0.7), k(0.4)).normalize();
    let about = geom_core::UnitVec3::along(about);
    [
        Affine3::identity(),
        Affine3::rotation_about_axis(Point3::origin(), about.get(), k(0.9)),
    ]
}

/// How far off its ruling the seam leaves: not at all; 6°, on its own half;
/// just either side of `90° − 80.2°`, where its slope changes halves; and
/// 14°, on the other half's side.
fn offs() -> [f64; 5] {
    let turns = core::f64::consts::FRAC_PI_2 - WIDE;
    [
        0.0,
        6_f64.to_radians(),
        turns - 1e-3,
        turns + 1e-3,
        14_f64.to_radians(),
    ]
}

/// A block with a conical pit from its top down to its bottom.
fn pit<T: Scalar>(off: f64) -> Body<T> {
    let mut body = block(HIGH);
    glue(
        &mut body,
        &moved(&cone(off), &to_tip()).reverted(),
        HIGH,
        1.0,
    );
    body
}

/// A block whose chamber hangs out through its bottom by a neck, wide below,
/// with a spire up from there to the bottom, if it has one.
fn hanging(spire: Option<f64>) -> Body<f64> {
    let (neck, _) = seamless_cone_band_on((-3.1, 0.1), -HIGH, 1.0, tol());
    let mut chamber = brick::<f64>((-0.8, 3.2), (-1.2, 1.2), (-1.0, -HIGH), tol());
    glue(&mut chamber, &neck, -HIGH, 1.0);
    if let Some(off) = spire {
        let over = Affine3::rotation_about_axis(P::origin(), Vec3::unit_x(), core::f64::consts::PI);
        let spire = moved(&moved(&cone(off), &over), &to_tip());
        glue(&mut chamber, &spire, -HIGH, 1.0);
    }
    let mut body = block(1.0);
    glue(&mut body, &chamber.reverted(), 1.0, 1.0);
    body
}

/// **A conical pit whose apex stands on its block's bottom passes**: the two
/// touch there and nowhere else.
#[test]
fn a_pit_that_touches_its_blocks_bottom_with_its_apex_passes() {
    for (off, pose) in offs()
        .into_iter()
        .flat_map(|off| poses().map(|pose| (off, pose)))
    {
        let read = read::<f64>(pit(off), &pose);
        assert!(read.is_ok(), "the seam {off} off: {read:?}");
    }
}

/// The same at `Interval`.
#[test]
fn a_pit_that_touches_its_blocks_bottom_passes_over_intervals() {
    for off in offs() {
        let read = read::<geom_core::Interval>(pit(off), &Affine3::identity());
        assert!(read.is_ok(), "the seam {off} off: {read:?}");
    }
}

/// **A chamber that hangs out through its block's bottom, with a spire back up
/// to it, does not pass**: the spire's void lies against the bottom from
/// outside the block. No edge pierces the bottom, since the wall that leaves
/// through it has no seam, so of tier 3′ the apex alone tells.
#[test]
fn a_spire_that_comes_back_to_its_blocks_bottom_does_not_pass() {
    for (off, pose) in offs()
        .into_iter()
        .flat_map(|off| poses().map(|pose| (off, pose)))
    {
        let got = read(hanging(Some(off)), &pose).expect_err("it passes");
        let crossed =
            |e: &ValidationError| matches!(e, ValidationError::BoundaryCrossesItself { .. });
        assert!(got.iter().any(crossed), "the seam {off} off: {got:?}");
    }
}
