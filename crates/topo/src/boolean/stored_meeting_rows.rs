//! **A meeting a body stores keeps its tangent, a touch included**: each
//! arm of the sweep that splits an edge where `geom_brep::curve_pair::meet`
//! met it, run at a dual over either base, and the parameters read off the
//! split bodies against their closed forms.
//!
//! The operands are cylinder wall sheets, one of them moved. No Boolean
//! reaches the covered arms ([`super::interior`] off the carrier and
//! [`super::touch_on_glued_locus`]) at a dual, whose glue certifies no
//! tangency there, so these rows state the glue and call the arms. The
//! parted edge's crossing (`super::super::slit`) is reached by a whole
//! Boolean, and its row is `sweep/tests/a_parted_edge_keeps_its_tangent.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::curved_lane_spline_rows::{CHORD_ON_Y, against_a_spline_face, spline_sheet_at};
use super::{Coincide, ContactAcc, CurvedEvent};
use crate::boolean::{CoverSide, GluedPairs, Operand, tagged};
use crate::contain::FaceContainment;
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};
use crate::{Body, EdgeKey, FaceKey};
use geom_core::test_support::RawEnds;
use geom_core::{
    Affine3, Band, Bounds, Decide, Dual, Interval, Point3, Real, Sign, TangentSlot, Tol, Vec3,
};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The wall of radius `radius` about the vertical through the origin, over
/// the azimuths `us` and the heights `vs`, moved by `by`.
fn wall<T: Decide + AtRestPolicy>(
    radius: f64,
    us: (f64, f64),
    vs: (f64, f64),
    by: &Affine3<T>,
) -> (Body<T>, FaceKey) {
    let mut body = Body::new();
    let face = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(radius),
        us,
        vs,
        Tol::witness(),
    );
    set_sheet_sense(
        &mut body,
        face,
        geom_brep::FaceSense::AGAINST,
        Tol::witness(),
    );
    let motion = geom_core::test_support::rigid(by, Tol::witness());
    let moved = crate::transform_rigid(&body, &motion).unwrap();
    let kept = moved.faces().any(|(f, _)| f == face);
    assert!(kept, "a motion keeps the keys");
    (moved, face)
}

fn shift<T: Real>(x: T, y: T, z: T) -> Affine3<T> {
    Affine3::translation(Vec3::new(x, y, z))
}

/// The edge of `body` a point `at` picks: the one whose middle is nearest.
fn edge_near<T: Decide + AtRestPolicy>(body: &Body<T>, at: [f64; 3]) -> EdgeKey {
    let far = |e: EdgeKey| {
        let curve = super::certified(body.proven_edge(e)).unwrap();
        let (t0, t1) = curve.params();
        let p = curve.carrier().eval((t0 + t1) / T::from_f64(2.0));
        [p.x, p.y, p.z]
            .iter()
            .zip(at)
            .map(|(x, want)| (RawEnds::lo(*x) - want).abs())
            .sum::<f64>()
    };
    body.edges()
        .map(|(e, _)| e)
        .min_by(|&x, &y| far(x).total_cmp(&far(y)))
        .unwrap()
}

/// The parameter of `body`'s edge `edge` its first piece was cut at.
fn cut<T: Decide + AtRestPolicy>(body: &Body<T>, edge: EdgeKey) -> T {
    super::certified(body.proven_edge(edge)).unwrap().params().1
}

/// The pierce `event` of `edge` of `a`, split into the body as the sweep
/// splits it, and into the boundary edge of `b` it lands on where it lands
/// on one: the parameters the bodies store.
fn stored<T: Decide + AtRestPolicy>(
    event: CurvedEvent<T>,
    (a, edge): (&mut Body<T>, EdgeKey),
    b: &mut Body<T>,
) -> Vec<T> {
    let CurvedEvent::Pierce {
        t, p, at, on_edge, ..
    } = event
    else {
        panic!("a meeting inside the edge: {event:?}");
    };
    let (tol, acc) = (Tol::witness(), &mut ContactAcc::default());
    let by = crate::boolean::Cell::Edge(edge);
    super::split_logged(a, Operand::A, edge, t, Some(p), by, tol, acc).unwrap();
    let mut out = vec![cut(a, edge)];
    if let FaceContainment::OnEdge(on) = at {
        assert!(on_edge.is_some(), "the boundary edge's own parameter");
        let held = (p, on_edge);
        super::split_other_at_point(b, Operand::B, on, held, by, band(), tol, acc).unwrap();
        out.push(cut(b, on));
    }
    out
}

/// `arm`'s stored parameters are `want`'s, each with its rate, at a dual
/// over either base.
macro_rules! stores {
    ($arm:ident, $want:expr) => {{
        let slot = TangentSlot(0);
        let over_f64 = $arm(Dual::<f64>::variable(0.0));
        let over_interval = $arm(Dual::variable(Interval::from_f64(0.0)));
        let want: &[(f64, f64)] = &$want;
        assert_eq!(
            (over_f64.len(), over_interval.len()),
            (want.len(), want.len())
        );
        for (k, &(t, dt)) in want.iter().enumerate() {
            let near = |x: f64, y: f64| (x - y).abs() < 1e-7;
            let (at, moved) = (over_f64[k].value, over_f64[k].slot(slot).unwrap());
            assert!(
                near(at, t) && near(moved, dt),
                "parameter {k} over f64: {at} moving at {moved}, for {t} at {dt}"
            );
            let (at, moved) = (over_interval[k].value, over_interval[k].slot(slot).unwrap());
            assert!(
                [at.lo(), at.hi()].iter().all(|&x| near(x, t))
                    && [moved.lo(), moved.hi()].iter().all(|&x| near(x, dt)),
                "parameter {k} over Interval: {at:?} moving at {moved:?}, for {t} at {dt}"
            );
        }
    }};
}

/// An edge lying on a face's carrier: the ruling at azimuth `0.4 + p` of a
/// unit wall raised by `p`, crossing the bottom rim of a unit wall on the
/// same axis.
fn lying<T: Decide + AtRestPolicy>(p: T) -> Vec<T> {
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), p);
    let (turned, _) = wall(1.0, (0.4, 1.4), (-0.5, 0.5), &turn);
    let motion = geom_core::test_support::rigid(&shift(T::zero(), T::zero(), p), Tol::witness());
    let mut a = crate::transform_rigid(&turned, &motion).unwrap();
    let (mut b, face) = wall(1.0, (0.0, 1.0), (0.0, 1.0), &Affine3::identity());
    let edge = edge_near(&a, [0.4_f64.cos(), 0.4_f64.sin(), 0.0]);
    let ends = super::edge_ends(&a, edge).unwrap();
    let ends = [ends.0, ends.1].map(|(w, at)| (w, crate::held::Held::in_band(at)));
    let arc = super::ArcOnCarrier {
        x: &a,
        x_is: Operand::A,
        edge_key: edge,
        ends,
        face,
        side: Coincide::Sectors,
        band: band(),
        tol: Tol::witness(),
    };
    let event = super::lying_on(&arc, &mut b, &mut ContactAcc::default());
    stored(event.unwrap().unwrap(), (&mut a, edge), &mut b)
}

/// **An edge lying on the face's carrier** ([`super::lying_on`]): the
/// ruling is cut half way up, `p` lower as its wall rises by `p`, and the
/// rim at the ruling's azimuth. The ruling runs down its wall. Red where
/// `carrier_cross::boundary_crossing` hands on either parameter with no
/// tangent, or `meet` does.
#[test]
fn an_edge_on_the_carrier_keeps_its_crossings_tangents() {
    stores!(lying, [(0.5, 1.0), (0.4, 1.0)]);
}

/// A unit wall and a wall of radius 2 it touches from within, along the
/// ruling at azimuth `0.4 + p`; the second over the heights `vs`. With the
/// unit wall's bottom rim, and the glue that says so.
#[allow(clippy::type_complexity)]
fn kissing<T: Decide + AtRestPolicy>(
    p: T,
    vs: (f64, f64),
) -> ((Body<T>, EdgeKey), (Body<T>, FaceKey), GluedPairs<T>) {
    let f = T::from_f64(0.4) + p;
    let (a, inner) = wall(1.0, (0.0, 1.0), (0.0, 1.0), &Affine3::identity());
    let (b, outer) = wall(2.0, (0.1, 0.8), vs, &shift(-f.cos(), -f.sin(), T::zero()));
    let mut glue = GluedPairs::default();
    glue.one_sided.insert(
        (tagged(Operand::A, inner), tagged(Operand::B, outer)),
        CoverSide::Off(Sign::Negative),
    );
    let locus = geom::Line {
        origin: Point3::new(f.cos(), f.sin(), T::zero()),
        dir: geom_core::UnitVec3::exact_z(),
    };
    glue.verified
        .loci
        .insert((inner, outer), crate::rim_wedge::Locus::Line(locus));
    let edge = edge_near(&a, [0.5_f64.cos(), 0.5_f64.sin(), 0.0]);
    ((a, edge), (b, outer), glue)
}

/// The covered edge where its carrier meets the locus, inside the face.
fn on_the_locus<T: Decide + AtRestPolicy>(p: T) -> Vec<T> {
    let ((mut a, edge), (mut b, face), glue) = kissing(p, (-0.5, 0.5));
    let event = super::touch_on_glued_locus((&a, Operand::A, edge), (&b, face), &glue, band());
    stored(event.unwrap().unwrap(), (&mut a, edge), &mut b)
}

/// **A covered edge meeting a glued locus** ([`super::touch_on_glued_locus`]):
/// the rim is cut at the locus's azimuth and moves with it. Red where the
/// arm hands on the parameter with no tangent, or `meet` does.
#[test]
fn a_touch_on_a_glued_locus_keeps_its_tangent() {
    stores!(on_the_locus, [(0.4, 1.0)]);
}

/// The covered edge where it touches the face's own rim, the two walls
/// leaving their rims to either side.
fn rims_touching<T: Decide + AtRestPolicy>(p: T) -> Vec<T> {
    let ((mut a, edge), (mut b, face), glue) = kissing(p, (-0.5, 0.0));
    let refused = || panic!("the boundary reads");
    let read = {
        let record = a.edge(edge).unwrap();
        super::interior(
            false,
            (&a, edge, record.record()),
            &b,
            Operand::A,
            face,
            record.certified().unwrap(),
            &glue,
            band(),
            (refused, &|_, diag| panic!("the boundary reads: {diag:?}")),
        )
        .unwrap()
    };
    let super::Interior::Crossing(event) = read else {
        panic!("the sheets part at the touch");
    };
    stored(event, (&mut a, edge), &mut b)
}

/// **A covered edge touching the face's rim** ([`super::interior`] off the
/// carrier): two circles tangent in one plane, their contact at azimuth
/// `0.4 + p` of both. The second rim runs down in azimuth from `0.8`. Red
/// where a contact is read by a crossing's equations, which has no tangent
/// here, and where the arm hands on either parameter with none.
#[test]
fn a_touch_of_two_rims_keeps_its_tangents() {
    stores!(rims_touching, [(0.4, 1.0), (0.4, -1.0)]);
}

/// The bottom rim of a unit wall about `(−1, p, 0)`, which touches the line
/// `x = 0`, against a spline face that line bounds.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls curved_face_arm, which
// carries the bound; reads no bracket of its own
fn touching_a_spline_face<T: Bounds + AtRestPolicy>(p: T) -> Vec<T> {
    let by = shift(-T::one(), p, T::zero());
    let (mut a, _) = wall(1.0, (-0.4, 0.5), (0.0, 1.0), &by);
    let (mut b, face, _) = spline_sheet_at::<T>(
        &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        &CHORD_ON_Y,
        &[1.0; 3],
        Vec3::unit_z(),
    );
    let edge = edge_near(&a, [0.0, 0.0, 0.0]);
    let event = against_a_spline_face((&a, edge), (&mut b, face)).unwrap();
    stored(event, (&mut a, edge), &mut b)
}

/// **An edge that touches a spline face's boundary is split there at a
/// dual as it is at `f64`** ([`super::spline_face`]): the circle at its
/// azimuth 0, which stays, and the line at `y + 1`, which moves with the
/// circle. Red where the arm refuses a pair of parallel tangents, or a
/// contact is read by a crossing's equations.
#[test]
fn a_touch_on_a_spline_faces_boundary_keeps_its_tangents() {
    stores!(touching_a_spline_face, [(0.0, 0.0), (1.0, 1.0)]);
    let plain = touching_a_spline_face(0.0_f64);
    assert!(
        plain[0].abs() < 1e-9 && (plain[1] - 1.0).abs() < 1e-9,
        "{plain:?}"
    );
}

/// Every number the body's edges and vertices store, on the value channel.
fn stored_values<T: Decide + AtRestPolicy>(body: &Body<T>) -> Vec<[u64; 2]> {
    let bits = |x: T| {
        let (lo, hi) = (RawEnds::lo(x), RawEnds::hi(x));
        assert!(lo <= hi, "a stored number is a number: {x:?}");
        [lo.to_bits(), hi.to_bits()]
    };
    let mut out = Vec::new();
    for (e, _) in body.edges() {
        let curve = super::certified(body.proven_edge(e)).unwrap();
        let (t0, t1) = curve.params();
        let (p, q) = (curve.carrier().eval(t0), curve.carrier().eval(t1));
        out.extend([t0, t1, p.x, p.y, p.z, q.x, q.y, q.z].map(bits));
    }
    for (v, _) in body.vertices() {
        let p = crate::readback::vertex_point(body, v).unwrap();
        out.extend([p.x, p.y, p.z].map(bits));
    }
    out
}

/// **A parameter whose tangent is not real is stored as any other**: a rim
/// split at one, and its body turned, hold the numbers they hold where the
/// tangent is real, bit for bit. Red where a reader on the way refuses for the tangent or lets
/// it into a value.
#[test]
fn a_tangent_that_is_not_real_moves_no_value() {
    fn split<T: Decide + AtRestPolicy>(t: T) -> Body<T> {
        let (mut a, _) = wall(1.0, (0.0, 1.0), (0.0, 1.0), &Affine3::identity());
        let edge = edge_near(&a, [0.5_f64.cos(), 0.5_f64.sin(), 0.0]);
        let p = super::certified(a.proven_edge(edge))
            .unwrap()
            .carrier()
            .eval(t);
        let by = crate::boolean::Cell::Edge(edge);
        let (tol, acc) = (Tol::witness(), &mut ContactAcc::default());
        super::split_logged(&mut a, Operand::A, edge, t, Some(p), by, tol, acc).unwrap();
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), T::one());
        let turn = geom_core::test_support::rigid(&turn, Tol::witness());
        crate::transform_rigid(&a, &turn).unwrap()
    }
    // The root's slope at zero has no bound. The control is the same scalar
    // with a real tangent.
    macro_rules! at {
        ($base:ty) => {{
            let zero = <$base as Real>::from_f64(0.0);
            let root = Dual::variable(zero).sqrt();
            let t = Dual::constant(<$base as Real>::from_f64(0.4)) + root;
            let slope = t.slot(TangentSlot(0)).unwrap();
            assert!(!RawEnds::hi(slope).is_finite(), "the premise: {t:?}");
            let real = Dual::constant(t.value);
            assert_eq!(stored_values(&split(t)), stored_values(&split(real)));
        }};
    }
    at!(f64);
    at!(Interval);
}
