//! **A loop of two walls' carriers that a wedge's gap lets through is
//! read out of the wedge's wall at a dual as at `f64`.** A rod with a
//! sector of `120°` taken out, and a thinner rod that crosses the gap
//! touching nothing: the two walls' carriers meet in one loop, which winds
//! about neither axis and lies wholly over the gap. At a dual nothing
//! clears it but its witness, a point on a ruling the sweep chose, placed
//! on both walls. At `f64` the pair is answered without it too.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Bounds, Decide, Dual64, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};
use topo::{Body, FaceContainment, FinishedBody as _, LeafBody as _};

/// The gap's middle direction from the wedge's axis: the diagonal.
const GAP: f64 = core::f64::consts::FRAC_PI_4;

/// How far the thin rod's axis passes from the wedge's, and its radius:
/// past the wedge's radius of one together, so the carriers meet in one
/// loop, and clear of the gap's two walls, which reach half way out along
/// its middle.
const PASSES: f64 = 0.9;
const THIN: f64 = 0.3;

fn prism<T: Decide + topo::AtRestPolicy>(chain: Vec<(Point2<f64>, f64)>, h: f64) -> Body<T> {
    let tol = Tol::witness();
    let outline = bulge_loop(chain).fixture_at(T::from_f64);
    let profile = Profile::new(SketchPlane::xy(), vec![outline])
        .validate(tol)
        .unwrap();
    extrude(
        &profile,
        Extrusion::straight(T::from_f64(h), ExtrudeSide::Along),
        tol,
    )
    .unwrap()
    .body
    .into_body()
}

/// The unit rod along `z` over `[−1, 1]`, less the sector of `120°` about
/// [`GAP`].
fn wedge<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    let third = core::f64::consts::FRAC_PI_3;
    let at = |a: f64| Point2::new(a.cos(), a.sin());
    // One arc of `240°`, so one wall face whose box holds the loop: its
    // bulge is `tan(240°/4)`.
    let bulge = third.tan();
    let body = prism(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (at(GAP + third), bulge),
            (at(GAP + 5.0 * third), 0.0),
        ],
        2.0,
    );
    moved(
        &body,
        RigidMotion::translation(Vec3::new(T::zero(), T::zero(), T::from_f64(-1.0))).unwrap(),
    )
}

/// The thin rod across the gap, its axis square to the wedge's.
fn rod<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    let end = |x: f64| Point2::new(x, 0.0);
    let body = prism(vec![(end(-THIN), 1.0), (end(THIN), 1.0)], 2.4);
    // Its axis laid along `y`, middle at the origin, carried out along `x`
    // to `PASSES`, then turned so that `x` is the gap's middle.
    let lift = T::from_f64;
    let centred = moved(
        &body,
        RigidMotion::translation(Vec3::new(T::zero(), T::zero(), lift(-1.2))).unwrap(),
    );
    let laid = turned(
        &centred,
        Vec3::new(1.0, 0.0, 0.0),
        core::f64::consts::FRAC_PI_2,
    );
    let out = moved(
        &laid,
        RigidMotion::translation(Vec3::new(lift(PASSES), T::zero(), T::zero())).unwrap(),
    );
    turned(&out, Vec3::new(0.0, 0.0, 1.0), GAP)
}

fn moved<T: Decide + topo::AtRestPolicy>(body: &Body<T>, by: RigidMotion<T>) -> Body<T> {
    topo::transform_rigid(body, &by).unwrap()
}

fn turned<T: Decide + topo::AtRestPolicy>(body: &Body<T>, about: Vec3<f64>, by: f64) -> Body<T> {
    let turn =
        Affine3::rotation_about_axis(Point3::origin(), about.map(T::from_f64), T::from_f64(by));
    moved(body, geom_core::test_support::rigid(&turn, Tol::witness()))
}

fn finished<T: Decide + topo::AtRestPolicy>(body: &Body<T>) -> T::Finished {
    sweep::test_support::at_rest(body, Tol::witness())
}

/// The wedge less the rod: how many faces the answer has, or its refusal.
fn cut<T: Decide + Bounds + topo::AtRestPolicy>() -> Result<usize, String> {
    boolean_op_with(
        BooleanOp::Subtract,
        &finished(&wedge::<T>()),
        &finished(&rod::<T>()),
        SweepStrategy::Realized,
        Tol::witness(),
    )
    .map(|cut| {
        cut.body()
            .expect("the wedge")
            .body
            .clone()
            .into_body()
            .faces()
            .count()
    })
    .map_err(|e| format!("{e:?}"))
}

/// Red where a dual's witness is not placed: the pair then refuses. Red too
/// where the certificate clears the loop before it asks for the witness: the
/// row would then say nothing of the placement.
#[test]
fn a_rod_through_a_wedges_gap_leaves_the_wedge_at_a_dual_as_at_f64() {
    let plain = cut::<f64>();
    assert_eq!(plain, Ok(wedge::<f64>().faces().count()), "f64");
    let (placed, dual) = topo::test_support::witnesses_placed_during(cut::<Dual64>);
    assert!(placed > 0, "Dual64: the loop's witness is placed");
    assert_eq!(dual, plain, "Dual64");
}

/// **A point is placed at a dual as at `f64`, whichever way it falls**: in
/// a face, on an edge of it by name, and out of it, on the wedge's wall and
/// on a cap with a hole. Red where a face loses a loop, or an edge its
/// span, on the way to the value channel: the hole's middle is then in.
#[test]
fn a_point_is_in_on_or_out_of_a_face_at_a_dual_as_at_f64() {
    let (plain, dual) = (placed::<f64>(), placed::<Dual64>());
    assert_eq!(plain, dual);
    let kinds: Vec<_> = plain
        .iter()
        .map(|at| match at {
            FaceContainment::In => "in",
            FaceContainment::Out => "out",
            FaceContainment::OnEdge(_) => "on an edge",
            FaceContainment::OnVertex(_) => "on a vertex",
        })
        .collect();
    let each = ["in", "on an edge", "on a vertex", "out"];
    assert_eq!(kinds, [&each[..], &["in", "on an edge", "out"]].concat());
}

/// The wedge's wall at its middle, half way along an edge, at a corner and
/// over the gap; then a holed square's top in its material, on the hole's
/// rim and at the hole's middle.
fn placed<T: Decide + Bounds + topo::AtRestPolicy>() -> Vec<FaceContainment> {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let on_unit = |a: f64, z: f64| Point3::new(a.cos(), a.sin(), z).map(T::from_f64);
    let third = core::f64::consts::FRAC_PI_3;
    let wedge = wedge::<T>();
    let face_of = |body: &Body<T>, is: &dyn Fn(&geom::Surface<T>) -> bool| {
        let mut on = body
            .faces()
            .filter(|&(f, _)| body.face(f).and_then(|f| f.surface().ok()).is_some_and(is));
        let (face, _) = on.next().expect("the face");
        assert!(on.next().is_none(), "one such face");
        face
    };
    let wall = face_of(&wedge, &|s| matches!(s, geom::Surface::Cylinder { .. }));
    let on_wall = [
        on_unit(GAP + core::f64::consts::PI, 0.0),
        on_unit(GAP + third, 0.0),
        on_unit(GAP + third, 1.0),
        on_unit(GAP, 0.0),
    ]
    .map(|q| {
        topo::curved_face_containment(&wedge, wall, q, band)
            .unwrap()
            .expect("a wall's trim is read")
    });

    let tol = Tol::witness();
    let corner = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let square = bulge_loop(vec![
        corner(-2.0, -2.0),
        corner(2.0, -2.0),
        corner(2.0, 2.0),
        corner(-2.0, 2.0),
    ])
    .fixture_at(T::from_f64);
    // Clockwise: a hole.
    let hole = bulge_loop(vec![
        (Point2::new(-1.0, 0.0), -1.0),
        (Point2::new(1.0, 0.0), -1.0),
    ])
    .fixture_at(T::from_f64);
    let profile = Profile::new(SketchPlane::xy(), vec![square, hole])
        .validate(tol)
        .unwrap();
    let plate = extrude(
        &profile,
        Extrusion::straight(T::one(), ExtrudeSide::Along),
        tol,
    )
    .unwrap()
    .body
    .into_body();
    let up = Vec3::new(T::zero(), T::zero(), T::one());
    let top = face_of(&plate, &|s| match s {
        geom::Surface::Plane { frame } => {
            let (n, o) = (frame.axis(), frame.origin());
            let read = |x: T| x.ends().expect("a value").lo();
            read(n.dot(up)).abs() > 0.5 && read(o.z) > 0.5
        }
        _ => false,
    });
    let at = |x: f64, y: f64| Point3::new(x, y, 1.0).map(T::from_f64);
    let on_top = [at(1.5, 1.5), at(0.0, 1.0), at(0.0, 0.0)]
        .map(|q| topo::contfp(&plate, top, up, q, band).unwrap());
    on_wall.into_iter().chain(on_top).collect()
}
