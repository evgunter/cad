//! **A REST union whose seam ends at a nested strut's site, on a pinch
//! apex.** A block notched from its apex at the origin holds a wedge in
//! the notch, the two touching only along the apex line, so the apex is
//! two vertices at one point. A prism rests on the block's top with its
//! corner on the apex and its two edges from there reaching the block's
//! filleted top corners, at the arcs' tangent joints. In the prism's
//! corner the wedge pair's strut hangs at the tip of the notch pair's,
//! and the fillets' tangency puts a germ on each joint's edge.
//!
//! **And the same prism on the same block with no notch**, asked of the
//! embedding door: at each fillet's joint the prism's bottom, a horn, and
//! the block's top, a two-line sector, lie on one plane and share the
//! joint alone.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{Affine3, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, sketch_at};
use topo::clearance::{Budgets, Embedding};
use topo::{AtRestBody, Body, BooleanBody, BooleanResult, FaceKey};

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

/// The prism over `pts` (`(x, y, bulge)`) over z ∈ [z0, z0 + 1], as
/// built.
fn prism<T: Scalar>(pts: &[(f64, f64, f64)], z0: f64) -> AtRestBody<T> {
    posed_prism(pts, z0, Pose::AsBuilt)
}

/// [`prism`] in `pose`.
fn posed_prism<T: Scalar>(pts: &[(f64, f64, f64)], z0: f64, pose: Pose) -> AtRestBody<T> {
    let at = T::from_f64;
    let chain = pts
        .iter()
        .map(|&(x, y, b)| (Point2::new(at(x), at(y)), at(b)))
        .collect();
    let body: Body<T> = extruded(sketch_at(at(z0)), vec![bulge_loop(chain)], at(1.0), tol());
    pose.of(&sweep::test_support::finished("an operand", body, tol()))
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
    posed_resting(Pose::AsBuilt)
}

/// [`resting`], built in `pose`.
fn posed_resting<T: Scalar>(pose: Pose) -> AtRestBody<T> {
    let y = 1.5 - 0.1 * (1.0 - core::f64::consts::FRAC_1_SQRT_2);
    posed_prism(
        &[
            (0.0, 0.0, 0.0),
            (1.0, 1.4, 0.0),
            (1.0, y, 0.0),
            (-1.0, y, 0.0),
            (-1.0, 1.4, 0.0),
        ],
        1.0,
        pose,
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

/// The program's five poses.
#[derive(Clone, Copy, Debug)]
enum Pose {
    AsBuilt,
    /// Turned 0.7 rad about the axis `(2, 3, 6)/7` through a point off
    /// every face.
    Turned,
    /// A hundred units out.
    Out,
    /// On non-dyadic coordinates.
    NonDyadic,
    /// Mirrored across the plane through `(0.1, −0.2, 0.4)` normal to
    /// `(1, 2, 3)`.
    Mirrored,
}

impl Pose {
    const ALL: [Pose; 5] = [
        Pose::AsBuilt,
        Pose::Turned,
        Pose::Out,
        Pose::NonDyadic,
        Pose::Mirrored,
    ];

    /// The plane mirrored across: a point on it and its normal.
    const MIRROR: ((f64, f64, f64), (f64, f64, f64)) = ((0.1, -0.2, 0.4), (1.0, 2.0, 3.0));

    /// The rigid motion of this pose, stated at `f64`; `None` mirrored.
    fn motion(self) -> Option<Affine3<f64>> {
        match self {
            Pose::AsBuilt => Some(Affine3::identity()),
            Pose::Mirrored => None,
            Pose::Turned => Some(Affine3::rotation_about_axis(
                Point3::new(0.3, -0.2, 0.1),
                Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
                0.7,
            )),
            Pose::Out => Some(Affine3::translation(Vec3::new(60.0, -80.0, 0.0))),
            Pose::NonDyadic => Some(Affine3::translation(Vec3::new(0.1, 0.2, 0.3))),
        }
    }

    /// Where the point `p` as built lies in this pose, at `f64`.
    fn place(self, p: Point3<f64>) -> Point3<f64> {
        match self.motion() {
            Some(m) => m.transform_point(p),
            None => {
                let ((cx, cy, cz), (nx, ny, nz)) = Self::MIRROR;
                let n = Vec3::new(nx, ny, nz).normalize();
                p - n * (2.0 * (p - Point3::new(cx, cy, cz)).dot(n))
            }
        }
    }

    /// `b` in this pose, at rest: as it is, moved rigidly by
    /// [`Pose::motion`], or mirrored with its rows re-minted.
    fn of<T: Scalar>(self, b: &AtRestBody<T>) -> AtRestBody<T> {
        use sweep::test_support::finished;
        if let Pose::AsBuilt = self {
            return b.clone();
        }
        let Some(m) = self.motion() else {
            let ((cx, cy, cz), (nx, ny, nz)) = Self::MIRROR;
            let across = topo::Reflection::across(
                Point3::new(cx, cy, cz).map(T::from_f64),
                Vec3::new(nx, ny, nz).map(T::from_f64),
                tol(),
            )
            .unwrap();
            return finished(
                "mirrored",
                topo::mirror_body(b, &across, tol()).unwrap(),
                tol(),
            );
        };
        let rigid = geom_core::test_support::rigid(&m, tol()).fixture_at(T::from_f64);
        finished("moved", topo::transform_rigid(b, &rigid).unwrap(), tol())
    }
}

/// The block of [`pinch`] with no notch: `[−1, 1] × [−1, 1.5]`, its top
/// corners filleted at radius 0.1, built in `pose`.
fn filleted_block<T: Scalar>(pose: Pose) -> AtRestBody<T> {
    posed_prism(
        &[
            (-1.0, -1.0, 0.0),
            (1.0, -1.0, 0.0),
            (1.0, 1.4, Q),
            (0.9, 1.5, 0.0),
            (-0.9, 1.5, Q),
            (-1.0, 1.4, 0.0),
        ],
        0.0,
        pose,
    )
}

/// The union of [`filleted_block`] and [`resting`], the block first,
/// each operand built in `pose`; the boolean's refusal where it refuses.
fn union<T: Scalar>(pose: Pose) -> Result<AtRestBody<T>, topo::BooleanError> {
    match topo::boolean_op_with(
        topo::BooleanOp::Union,
        &filleted_block::<T>(pose),
        &posed_resting::<T>(pose),
        topo::SweepStrategy::Realized,
        tol(),
    )? {
        BooleanResult::Body(bb) => Ok(bb.body),
        _ => panic!("{pose:?}: the union is a body"),
    }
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
            max_cell_pairs: 1 << 16,
            ..Budgets::MIN_SEPARATION
        },
    )
    .verdict
}

/// What [`union`] built in `pose` at `T` came to, pinned
/// ([`Pinned::of`]), and the door's verdict or the boolean's refusal.
fn cell<T: Scalar>(pose: Pose) -> (Option<Pinned>, String) {
    let body = match union::<T>(pose) {
        Ok(body) => body.into_body(),
        Err(e) => return (None, format!("{e:?}")),
    };
    let got = verdict(&format!("{pose:?}"), &body);
    let at = |v| {
        body.vertex_points()
            .find(|&(k, _)| k == v)
            .map(|(_, p)| Point3::new(p.x.lo(), p.y.lo(), p.z.lo()))
    };
    let near = |p: Option<Point3<f64>>, q| p.is_some_and(|p| (p - pose.place(q)).norm() < 1e-6);
    let back_at = |e| {
        let (a, b) = body.edge_vertices(e)?;
        let (a, b) = (at(a), at(b));
        [-1.0, 1.0].into_iter().find(|&x| {
            let [p, q] = horn_back(x);
            (near(a, p) && near(b, q)) || (near(a, q) && near(b, p))
        })
    };
    let walls_at = |v, faces: [FaceKey; 2]| {
        let [round, flat] = [0, 1].map(|i| body.face_surface(faces[i]));
        let walls = matches!(round, Ok(geom::Surface::Cylinder { .. }))
            && matches!(flat, Ok(geom::Surface::Plane { .. }));
        [-1.0, 1.0]
            .into_iter()
            .find(|&x| walls && near(at(v), Point3::new(x, 1.4, 1.0)))
    };
    (Pinned::of(&got, back_at, walls_at), format!("{got:?}"))
}

/// The ends as built of the horn's edge at the joint `(x, 1.4, 1)`,
/// `x = ±1`, along the prism's back face: from the line `x = ±1` to the
/// fillet's arc, at 45° on it.
fn horn_back(x: f64) -> [Point3<f64>; 2] {
    let s = 0.1 * core::f64::consts::FRAC_1_SQRT_2;
    [
        Point3::new(x, 1.4 + s, 1.0),
        Point3::new(x * (0.9 + s), 1.4 + s, 1.0),
    ]
}

/// What a cell of `a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose`
/// is pinned at.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pinned {
    Embedded,
    /// `Uncertified` by the departure across [`horn_back`]`(x)`, the horn's
    /// edge along the prism's back face at the joint on `x = ±1` as built.
    AcrossHornBack(f64),
    /// `Uncertified` by the departure between the fillet's wall and the
    /// prism's wall on `x = ±1` as built, tangent there, which share the
    /// joint `(±1, 1.4, 1)` alone, one under it and one over.
    WallsAtJoint(f64),
}

impl Pinned {
    /// The door's verdict `got`, `back_at` telling at which joint's horn
    /// an edge runs along the prism's back face ([`horn_back`]), if at
    /// either, and `walls_at` at which joint a vertex lies that a
    /// cylinder and a plane share.
    fn of(
        got: &Embedding,
        back_at: impl Fn(topo::EdgeKey) -> Option<f64>,
        walls_at: impl Fn(topo::VertexKey, [FaceKey; 2]) -> Option<f64>,
    ) -> Option<Self> {
        use topo::clearance::{CertificateArm, EngineRefusal, SharedCell};
        match got {
            Embedding::Embedded => Some(Pinned::Embedded),
            Embedding::Refused(EngineRefusal::Uncertified {
                shared: SharedCell::Edge(e),
                arm: CertificateArm::Departure,
                ..
            }) => back_at(*e).map(Pinned::AcrossHornBack),
            Embedding::Refused(EngineRefusal::Uncertified {
                a,
                b,
                shared: SharedCell::Vertex(v),
                arm: CertificateArm::Departure,
                ..
            }) => walls_at(*v, [*a, *b]).map(Pinned::WallsAtJoint),
            _ => None,
        }
    }
}

/// **Two coplanar faces meeting at a fillet's joint, a vertex alone, are
/// parted** (EMBEDCORNER `sectors-at-a-vertex`, the shape of
/// `a_pinch_apex_meeting_one_vertex_builds_in_either_order` at its
/// joints, on a block with no notch). The prism of [`resting`] stands on
/// [`filleted_block`]'s top, its corner at the origin and its edges to
/// the fillets' joints `(±1, 1.4, 1)`. At each joint the prism's bottom
/// between the line `x = ±1` and the fillet's arc, a horn, and the
/// block's top between that line and the prism's edge from the origin, a
/// two-line sector, lie on one plane `z = 1` and share the joint and no
/// edge. The horn leaves the joint forward along its line, so it is read
/// as its quadrant at the joint, which the sector's pieces lie off, and
/// the wedges' plane parts them.
///
/// Embedded through the door in the program's five poses at both
/// scalars. As built and a hundred units out at `Interval` the horn is
/// read only in its face's root cell, which holds its line whole, its
/// line's far corner in reach; the edge leaving that corner lies past the
/// joint's line across the horn's, so the cut is made there too. Either
/// change alone embeds those two cells: without the cut there, its
/// corner, whose quadrant side a rounding reads across its line, is left
/// to the line's reading from the tie (`present_vertex_corner`), and with
/// the horn presented as its wedge the walk parts the pair in a smaller
/// cell. Measured with the wedge on in both runs, not with the tie's
/// reading alone. At the
/// least ε, at `Interval`, three cells are pinned, none this pair's:
/// turned and a hundred units out, the right fillet's wall and the
/// prism's wall over it, tangent at the joint they share, refuse
/// `Uncertified` there; mirrored, the right horn and the prism's back
/// face do, across their edge ([`horn_back`])
/// (`work/embedcorner/a-turned-horn-and-a-face-across-its-edge-refuse-across-it-at-interval-at-1e-12.md`).
/// Red on `8bb750d9d5` in every `f64` cell and every `Interval` cell
/// pinned embedded, where the horn is read as its line's whole face
/// side through the joint, which the sector overlaps; and on `89ff4c4324`
/// as built and a hundred units out at `Interval`, where a far corner in
/// reach keeps the horn's reach past the joint and the tied corner's
/// rounding is refused `Structural`.
#[test]
fn a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose() {
    // At the least ε three cells refuse, none by this pair.
    let fine = tol().eps() < 1e-9;
    for pose in Pose::ALL {
        let (got, what) = cell::<f64>(pose);
        assert_eq!(got, Some(Pinned::Embedded), "f64, {pose:?}: {what}");
        let want = match pose {
            Pose::Turned | Pose::Out if fine => Pinned::WallsAtJoint(1.0),
            Pose::Mirrored if fine => Pinned::AcrossHornBack(1.0),
            _ => Pinned::Embedded,
        };
        let (got, what) = cell::<Interval>(pose);
        assert_eq!(got, Some(want), "Interval, {pose:?}: {what}");
    }
}
