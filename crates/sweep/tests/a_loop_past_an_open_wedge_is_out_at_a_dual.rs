//! **A loop of two walls' carriers that a wedge's gap lets through is
//! read out of the wedge's wall at a dual as at `f64`.** A rod with a
//! sector of `120°` taken out, and a thinner rod that crosses the gap
//! touching nothing: the two walls' carriers meet in one loop, which winds
//! about neither axis and lies wholly over the gap. No claim of the
//! certificate's clears it but its witness, placed against the wedge's
//! face, so the row is one where a dual places a witness, on a ruling the
//! sweep chose.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Bounds, Decide, Dual64, Point2, Point3, Real, RigidMotion, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};
use topo::{Body, FinishedBody as _, LeafBody as _};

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

/// Red where a dual's witness is placed anywhere but over the gap, or not
/// at all: the pair then refuses undecided.
#[test]
fn a_rod_through_a_wedges_gap_leaves_the_wedge_at_a_dual_as_at_f64() {
    let plain = cut::<f64>();
    assert_eq!(plain, Ok(wedge::<f64>().faces().count()), "f64");
    assert_eq!(cut::<Dual64>(), plain, "Dual64");
}
