//! **A REST union whose seam ends at a nested strut's site, on a pinch
//! apex.** A block notched from its apex at the origin holds a wedge in
//! the notch, the two touching only along the apex line, so the apex is
//! two vertices at one point. A prism rests on the block's top with its
//! corner on the apex and its two edges from there reaching the block's
//! filleted top corners, at the arcs' tangent joints. In the prism's
//! corner the wedge pair's strut hangs at the tip of the notch pair's,
//! and the fillets' tangency puts a germ on each joint's edge.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, sketch_at};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};
use topo::{AtRestBody, Body, BooleanBody, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// The scalars a body is built at.
trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
> Scalar for T
{
}

/// tan(π/8): a quarter-circle's bulge.
const Q: f64 = 0.414_213_562_373_095_03;

/// The prism over `pts` (`(x, y, bulge)`) over z ∈ [z0, z0 + 1].
fn prism<T: Scalar>(pts: &[(f64, f64, f64)], z0: f64) -> AtRestBody<T> {
    let at = T::from_f64;
    let chain = pts
        .iter()
        .map(|&(x, y, b)| (Point2::new(at(x), at(y)), at(b)))
        .collect();
    let body: Body<T> = extruded(sketch_at(at(z0)), vec![bulge_loop(chain)], at(1.0), tol());
    sweep::test_support::finished("an operand", body, tol())
}

/// The pinch: the block, notched from 60° to 120° up to y = 1.5 with
/// its top corners filleted at radius 0.1, and the wedge from 75° to
/// 105° in the notch, folded into one body holding its records.
fn pinch<T: Scalar>() -> BooleanBody<T> {
    let mx = 1.5 / 60f64.to_radians().tan();
    let block = prism(
        &[
            (-1.0, -1.0, 0.0),
            (1.0, -1.0, 0.0),
            (1.0, 1.4, Q),
            (0.9, 1.5, 0.0),
            (mx, 1.5, 0.0),
            (0.0, 0.0, 0.0),
            (-mx, 1.5, 0.0),
            (-0.9, 1.5, Q),
            (-1.0, 1.4, 0.0),
        ],
        0.0,
    );
    let at = |deg: f64| {
        let r = deg.to_radians();
        (1.6 * r.cos(), 1.6 * r.sin(), 0.0)
    };
    let wedge = prism(&[(0.0, 0.0, 0.0), at(75.0), at(105.0)], 0.0);
    let Ok(BooleanResult::Body(pinch)) = topo::union(&block, &wedge, tol()) else {
        panic!("the wedge folds into the notch");
    };
    pinch
}

/// The prism resting on the pinch: its corner on the apex, its edges
/// from there to the fillets' joints (1, 1.4) and (−1, 1.4), up the
/// lines x = ±1 past the arcs, and across at the height where it meets
/// each arc at 45°.
fn resting<T: Scalar>() -> AtRestBody<T> {
    let y = 1.5 - 0.1 * (1.0 - core::f64::consts::FRAC_1_SQRT_2);
    prism(
        &[
            (0.0, 0.0, 0.0),
            (1.0, 1.4, 0.0),
            (1.0, y, 0.0),
            (-1.0, y, 0.0),
            (-1.0, 1.4, 0.0),
        ],
        1.0,
    )
}

/// **A pinch apex meeting one vertex builds, in either order.** The
/// join connects both orders and the union is the two stacked solids'
/// volumes added: the interiors are disjoint, the prism resting on the
/// pinch's top. It passes tiers 2, 3 and 3′.
#[test]
fn a_pinch_apex_meeting_one_vertex_builds_in_either_order() {
    let pinch = pinch::<f64>();
    let pinch = pinch.body;
    let top = resting::<f64>();
    let vol = |b: &AtRestBody<f64>| {
        topo::test_support::pinned_volume("the measured body", b, tol()).volume
    };
    let want = vol(&pinch) + vol(&top);
    for pinch_first in [true, false] {
        let (a, b) = if pinch_first {
            (&pinch, &top)
        } else {
            (&top, &pinch)
        };
        let join = topo::test_support::boolean_join_refusal(topo::BooleanOp::Union, a, b, tol());
        assert!(
            matches!(join, Ok(None)),
            "pinch first: {pinch_first}: the join connects: {join:?}"
        );
        let Ok(BooleanResult::Body(bb)) = topo::boolean_op_with(
            topo::BooleanOp::Union,
            a,
            b,
            topo::SweepStrategy::Realized,
            tol(),
        ) else {
            panic!("pinch first: {pinch_first}: the union builds");
        };
        let got = vol(&bb.body);
        assert!(
            (got - want).abs() <= 1e-12 * want,
            "pinch first: {pinch_first}: volume {got} against {want}"
        );
        assert_eq!(
            topo::validate_closed(&bb.body),
            Ok(()),
            "pinch first: {pinch_first}: tier 2"
        );
        assert_eq!(
            topo::validate_geometric(&bb.body, tol()),
            Ok(()),
            "pinch first: {pinch_first}: tier 3"
        );
        assert_eq!(
            topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol()),
            Ok(()),
            "pinch first: {pinch_first}: tier 3′"
        );
    }
}

/// The union of [`pinch`] and [`resting`], pinch first, at rest.
fn union<T: Scalar>() -> AtRestBody<T> {
    let Ok(BooleanResult::Body(bb)) = topo::boolean_op_with(
        topo::BooleanOp::Union,
        &pinch::<T>().body,
        &resting::<T>(),
        topo::SweepStrategy::Realized,
        tol(),
    ) else {
        panic!("the union builds");
    };
    bb.body
}

/// `b` moved rigidly by `m`, stated at `f64`.
fn moved<T: Scalar>(b: &AtRestBody<T>, m: &Affine3<f64>) -> AtRestBody<T> {
    let rigid = geom_core::test_support::rigid(m, tol()).map_scalar(T::from_f64);
    sweep::test_support::finished("moved", topo::transform_rigid(b, &rigid).unwrap(), tol())
}

/// `b` mirrored across a generic plane, its image's rows completed.
fn mirrored<T: Scalar>(b: &AtRestBody<T>) -> Body<T> {
    let across = topo::Reflection::across(
        Point3::new(0.1, -0.2, 0.4).map(T::from_f64),
        Vec3::new(1.0, 2.0, 3.0).map(T::from_f64),
        tol(),
    )
    .unwrap();
    topo::test_support::completed(topo::mirror_body(b, &across).unwrap(), tol())
        .expect("the mirror image's rows complete")
}

/// `body` in the program's five poses.
fn poses<T: Scalar>(body: &AtRestBody<T>) -> Vec<(&'static str, Body<T>)> {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    vec![
        ("as built", body.clone().into_body()),
        (
            "turned about a generic axis",
            moved(body, &turn).into_body(),
        ),
        (
            "a hundred units out",
            moved(body, &Affine3::translation(Vec3::new(60.0, -80.0, 0.0))).into_body(),
        ),
        (
            "on non-dyadic coordinates",
            moved(body, &Affine3::translation(Vec3::new(0.1, 0.2, 0.3))).into_body(),
        ),
        ("mirrored across a generic plane", mirrored(body)),
    ]
}

/// The door's verdict on every face of `body`, at the document door's
/// budgets.
fn verdict<T: Scalar>(what: &str, body: &Body<T>) -> Embedding {
    let of = topo::geometric(body, tol())
        .unwrap_or_else(|findings| panic!("{what}: tier 3 passes it: {findings:?}"));
    topo::clearance::embedded(
        &of,
        body.faces().map(|(k, _)| k).collect(),
        geom_core::Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 1 << 16,
        },
    )
    .verdict
}

/// The door's verdict on [`union`] in each pose at `T`.
fn verdicts<T: Scalar>(scalar: &str) -> Vec<String> {
    poses(&union::<T>())
        .iter()
        .map(|(pose, body)| format!("{scalar}, {pose}: {:?}", verdict(pose, body)))
        .collect()
}

/// **Two coplanar faces meeting at the pinch apex's fillet joint, a
/// vertex alone, are parted** (EMBEDCORNER `sectors-at-a-vertex`): the
/// prism's bottom between the line `x = −1` and the fillet's arc, a horn
/// at the joint `(−1, 1.4, 1)`, and the block's top between that line
/// and the prism's edge from the apex, a two-line sector below the joint,
/// lie on one plane `z = 1` and share the joint and no edge. The horn
/// leaves the joint forward along its line, so it is read as its quadrant
/// at the joint, which the sector's pieces lie off, and the wedges' plane
/// parts them. The union is embedded through the door in the program's
/// five poses at both scalars. Red on `8bb750d9d5`, where the horn is
/// read as its line's whole face side through the joint, which the
/// sector overlaps, and the pair splits to the depth floor.
#[test]
fn a_horn_and_a_sector_at_the_pinch_joint_are_parted_in_every_pose() {
    let got: Vec<String> = verdicts::<f64>("f64")
        .into_iter()
        .chain(verdicts::<Interval>("Interval"))
        .collect();
    assert!(
        got.iter().all(|row| row.ends_with(": Embedded")),
        "{got:#?}"
    );
}
