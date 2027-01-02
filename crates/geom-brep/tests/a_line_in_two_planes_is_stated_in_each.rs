//! **A line in two planes is stored by its image in each** (DESIGN
//! `[edges]`), at whatever angle the two meet, however the spec asks for it.

#![allow(clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::{
    CertifyError, CurveSelector, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, RowRefusal,
    SharedRow, Structural, SurfaceKey, SurfacePair,
};
use geom_core::{Decide, Dual64, Interval, Point3, Real, Vec3};
use slotmap::SlotMap;

use crate::shared::tol::band;

fn eps() -> f64 {
    geom_core::Tol::witness().eps()
}

/// The plane through the line `x = at`, `z = 0` along `y`, leaning
/// `sin`, `cos` out of `z = 0`.
fn leaning<T: Real>(at: T, (sin, cos): (f64, f64)) -> Surface<T> {
    let num = T::from_f64;
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(at, T::zero(), T::zero()),
            Vec3::new(num(-sin), T::zero(), num(cos)),
            Vec3::unit_y(),
        ),
    }
}

struct Walls<T: Real> {
    arena: SlotMap<SurfaceKey, Surface<T>>,
    keys: [SurfaceKey; 2],
}

/// `z = 0`, charted about the world's origin, and `other`.
fn floor_and<T: Real>(other: Surface<T>) -> Walls<T> {
    let mut arena = SlotMap::with_key();
    let floor = arena.insert(Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    });
    let keys = [floor, arena.insert(other)];
    Walls { arena, keys }
}

/// The edge door on `y ∈ [0, 2]` of the line `x = at`, `z = 0`.
fn attach<T: Decide>(
    walls: &Walls<T>,
    at: T,
    selector: impl FnOnce(&Curve3<T>) -> CurveSelector<T>,
) -> Result<EdgeCurve<T>, CertifyError> {
    let carrier = Curve3::line(
        Point3::new(at, T::zero(), T::zero()),
        geom_core::UnitVec3::exact_y(),
    );
    attach_along(walls, carrier, selector)
}

/// The edge door on `[0, 2]` of `carrier`.
fn attach_along<T: Decide>(
    walls: &Walls<T>,
    carrier: Curve3<T>,
    selector: impl FnOnce(&Curve3<T>) -> CurveSelector<T>,
) -> Result<EdgeCurve<T>, CertifyError> {
    let (t0, t1) = (T::zero(), T::from_f64(2.0));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(walls.keys[0], walls.keys[1]),
            selector: selector(&carrier),
        },
        carrier: geom_brep::StatedCurve::new(carrier.clone()),
        param_start: t0,
        param_end: t1,
    };
    EdgeCurve::attach(
        spec,
        carrier.eval(t0),
        carrier.eval(t1),
        |k| {
            walls
                .arena
                .get(k)
                .cloned()
                .ok_or(geom_brep::SurfaceMiss::Stale)
        },
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(T::one())),
        band(),
        None,
        &[],
    )
}

fn through<T: Real + geom_core::SpanLocate>(carrier: &Curve3<T>) -> CurveSelector<T> {
    CurveSelector::Witness(carrier.mid_point(T::zero(), T::from_f64(2.0)))
}

/// The stored edge's point at `t` in each plane, through the image it stores.
fn stated_points<T: Real + geom_core::SpanLocate>(
    walls: &Walls<T>,
    edge: &EdgeCurve<T>,
    t: T,
) -> [Point3<T>; 2] {
    let (pair, row) = edge
        .description()
        .shared_row()
        .expect("a line in two planes is stored by its images");
    walls.keys.map(|key| {
        let Some(Surface::Plane { frame }) = walls.arena.get(key) else {
            panic!("a plane")
        };
        let at = row.image_on(pair, key).expect("an image in each").eval(t);
        let v_ref = frame.axis().cross(frame.u_ref());
        frame.origin() + frame.u_ref() * at.x + v_ref * at.y
    })
}

/// **No angle chooses the form.** Planes square to each other, leaning by a
/// thousandth and by `0.3ε`, and two records of one plane: asked for by a
/// point, the edge stores its images, and stating those again certifies.
/// Red where a pair of planes keeps the point.
#[test]
fn a_line_in_two_planes_stores_its_images_at_every_angle() {
    fn at<T: Decide>() {
        for (sin, cos) in [(1.0, 0.0), (1e-3, 1.0), (0.3 * eps(), 1.0), (0.0, 1.0)] {
            // A direction given to a few roundoffs of unit length.
            let long = f64::hypot(sin, cos);
            let walls = floor_and(leaning(T::one(), (sin / long, cos / long)));
            let edge = attach(&walls, T::one(), through)
                .unwrap_or_else(|e| panic!("leaning {sin}: {e:?}"));
            let (_, row) = edge.description().shared_row().expect("its images");
            let row = row.clone();
            let again = attach(&walls, T::one(), |_| {
                CurveSelector::Structural(Structural::SharedRow(row))
            })
            .unwrap_or_else(|e| panic!("leaning {sin}, stated: {e:?}"));
            assert_eq!(
                format!("{:?}", again.description()),
                format!("{:?}", edge.description())
            );
        }
    }
    at::<f64>();
    at::<Interval>();
    at::<Dual64>();
}

/// **The line is the one asked for, and not where the planes cross.** `z = 0`
/// and `z = 0.3ε·x` cross at `x = 0`, and the edge at `x = 1` lies on both to
/// within ε: both images are there.
#[test]
fn the_images_are_the_edges_and_not_the_planes_crossing() {
    let walls = floor_and(leaning(0.0, (0.3 * eps(), 1.0)));
    let edge = attach(&walls, 1.0, through).expect("on both planes");
    for p in stated_points(&walls, &edge, 1.0) {
        let off = (p - Point3::new(1.0, 1.0, 0.0)).norm();
        assert!(off < eps(), "the image is {off} from the edge");
    }
}

/// **Each image is read against the carrier.** A row drawn for the line ten
/// bands along `z = 0` is refused on that plane, by its image: the carrier
/// itself is on both.
#[test]
fn an_image_that_is_not_the_edge_is_refused_on_its_plane() {
    let walls = floor_and(leaning(1.0, (1.0, 0.0)));
    let edge = attach(&walls, 1.0, through).expect("on both planes");
    let (pair, row) = edge.description().shared_row().expect("its images");
    let [floor, wall] = walls.keys;
    let drawn = |at: f64| {
        let line = Curve3::line(Point3::new(at, 0.0, 0.0), geom_core::UnitVec3::exact_y());
        let plane = walls.arena.get(floor).expect("the floor");
        geom_brep::chart_pcurve_over(&line, 0.0, 2.0, plane, band()).expect("on the floor")
    };
    let stating = |at: f64| {
        let kept = row.image_on(pair, wall).expect("the wall's image").clone();
        let row = SharedRow::new(pair, (floor, drawn(at)), (wall, kept)).expect("a row");
        attach(&walls, 1.0, |_| {
            CurveSelector::Structural(Structural::SharedRow(row))
        })
    };
    assert!(stating(1.0).is_ok());
    let refused = stating(1.0 + 20.0 * eps());
    assert!(
        matches!(
            refused,
            Err(CertifyError::Row { surface, refusal: RowRefusal::Image(_) }) if surface == floor
        ),
        "{refused:?}"
    );
}

/// **A sensitivity through the edge moves with its planes.** The wall stands
/// at `x = p` and slides: the stored images, each read through its own
/// plane's moving frame, are the edge at its value and at its rate.
#[test]
fn the_images_carry_the_planes_rates() {
    let at = Dual64::variable(1.0);
    let walls = floor_and(leaning(at, (1.0, 0.0)));
    let edge = attach(&walls, at, through).expect("on both planes");
    let t = Dual64::from_f64(0.5);
    let carried = edge.carrier().eval(t);
    for p in stated_points(&walls, &edge, t) {
        assert_eq!((p.x.value, p.x.deriv), (1.0, 1.0));
        assert_eq!(
            [p.x.deriv, p.y.deriv, p.z.deriv],
            [carried.x.deriv, carried.y.deriv, carried.z.deriv]
        );
    }
}

/// **No spline is stored as two planes' crossing**, one that runs straight
/// along it included: the crossing is a line, and is asked for as one.
#[test]
fn a_straight_spline_on_both_planes_is_refused() {
    let walls = floor_and(leaning(1.0, (1.0, 0.0)));
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 2.0, 2.0], 1).expect("knots");
    let ends = [0.0, 2.0].map(|y| Point3::new(1.0, y, 0.0));
    let net = geom::NurbsCurve3::new(knots, ends.to_vec(), vec![1.0, 1.0]).expect("a net");
    let refused = attach_along(&walls, Curve3::Nurbs(std::sync::Arc::new(net)), through);
    assert!(
        matches!(
            refused,
            Err(CertifyError::PlanesCrossInALine {
                carrier: geom::CurveKind::Nurbs
            })
        ),
        "{refused:?}"
    );
}
