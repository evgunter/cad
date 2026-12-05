//! **A curved face's cell whose side holds a reflex corner's vertex is
//! the face's whole cell**
//! (`work/embedchart/zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair.md`):
//! the face fills the cell, the line the vertex lies on is the cell's
//! own side, and the face goes on across that line past the vertex,
//! outside the cell. Such a side is open: it cuts nothing, and carries a
//! zero only by the face's injectivity (a side past the shared cell, or
//! through the vertex).
//!
//! - **The coaxial seam**: `germ_circle_torus`'s tube `A`, an eighth of a
//!   turn, against `B`'s quarter, `A` on `B`'s outer contour; `A`'s end
//!   meridian meets `B`'s wall in a seam whose ends are reflex corners on
//!   `B`'s torus at `u = π/4`, a dyadic side of its window.
//! - **The bar on the donut's meridian plane**: the ring torus `(2, 0.5)`
//!   about `y` and the bar `[−3, 3] × [0.2, 1.2] × [0, 3]`, whose face
//!   `z = 0` holds the torus's meridians at `u = 0` and `π`.
//! - **The one-face torus, its vertex on the box face**: the box
//!   `x ≥ 0 ∧ y ≥ −0.3` against the one-face torus with its vertex at
//!   `π + asin 0.6`.
//!
//! Each op's body is embedded through the door in the program's five
//! poses at `f64`, but the bar's mirrored union and difference. At
//! `Interval` the ops that hold the reflex corner refuse in every pose,
//! the line through the corner enclosed wider than the touch. The
//! coaxial seam rebuilt with `A` swept `0.7` puts the reflex vertex
//! strictly inside `B`'s cells, which no rectangle presents: pinned
//! refusing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{
    Affine3, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol, Vec3,
};
use profile::{Profile, RawLoop, SketchPlane};
use sweep::test_support::{brick, finished, taken, tube_frame};
use sweep::{Revolution, RevolveAxis, TubeWindow, revolve, tube_along_arc};
use topo::LeafBody as _;
use topo::clearance::{Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal};
use topo::{AtRestBody, Body};

/// The default whole-query budget the document door runs at.
const BUDGET: usize = 65_536;

fn tol() -> Tol {
    Tol::witness()
}

/// The scalars a row builds its body at.
trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + Real
    + geom_core::Certifies
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + Real
        + geom_core::Certifies
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
> Scalar for T
{
}

/// The body a boolean built.
fn built<T: Scalar>(
    op: &str,
    r: Result<topo::BooleanResult<T>, topo::BooleanError>,
) -> AtRestBody<T> {
    match r {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("{op} builds: {other:?}"),
    }
}

/// A tube about `axis` through `center`, `major` and `minor`, from
/// `radial` through `turn`.
fn tube<T: Scalar>(
    center: Point3<f64>,
    axis: Vec3<f64>,
    radial: Vec3<f64>,
    (major, minor): (f64, f64),
    turn: f64,
) -> AtRestBody<T> {
    let body = tube_along_arc(
        tube_frame(
            center.map(T::from_f64),
            axis.map(T::from_f64),
            radial.map(T::from_f64),
            tol(),
        ),
        T::from_f64(major),
        TubeWindow::Arc {
            t0: T::zero(),
            t1: T::from_f64(turn),
        },
        T::from_f64(minor),
        tol(),
    )
    .expect("the tube builds")
    .body;
    finished("the tube", body.into_body(), tol())
}

/// `germ_circle_torus`'s coaxial seam: `A` swept `turn` on `B`'s outer
/// contour, and `B`'s quarter.
fn coaxial<T: Scalar>(turn: f64) -> (AtRestBody<T>, AtRestBody<T>) {
    let (b_major, b_minor, a_minor, a_height) = (1.0, 0.2, 0.05, 0.1);
    let contour = b_major + (b_minor * b_minor - a_height * a_height).sqrt();
    let a = tube::<T>(
        Point3::new(0.0, a_height, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        (contour + a_minor, a_minor),
        turn,
    );
    let b = tube::<T>(
        Point3::origin(),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        (b_major, b_minor),
        core::f64::consts::FRAC_PI_2,
    );
    (a, b)
}

/// The two ops of the coaxial seam that hold `B`'s reflex corners.
fn coaxial_ops<T: Scalar>(turn: f64) -> Vec<(&'static str, AtRestBody<T>)> {
    let (a, b) = coaxial::<T>(turn);
    vec![
        ("A ∪ B", built("A ∪ B", topo::union(&a, &b, tol()))),
        ("B − A", built("B − A", topo::subtract(&b, &a, tol()))),
    ]
}

/// A revolve about `y` of the loop `lp`, whole.
fn revolved<T: Scalar>(lp: profile::ProfileLoop<T>) -> AtRestBody<T> {
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(T::zero(), T::zero()),
        dir: geom_core::Vec2::new(T::zero(), T::one()),
    };
    let body = revolve(&profile, axis, Revolution::Full, tol())
        .unwrap()
        .body;
    taken::<T>(body, tol()).expect("the torus is a finished body")
}

/// The ring torus `(big_r, r)` about `y`, its profile two half circles.
fn ring<T: Scalar>(big_r: f64, r: f64) -> AtRestBody<T> {
    revolved(profile::test_support::bulge_loop(vec![
        (Point2::new(big_r, -r).map(T::from_f64), T::one()),
        (Point2::new(big_r, r).map(T::from_f64), T::one()),
    ]))
}

/// The one-face torus `(big_r, r)` about `y`: its profile one whole
/// circle, its vertex at profile angle `phase`.
fn one_face<T: Scalar>(big_r: f64, r: f64, phase: f64) -> AtRestBody<T> {
    let at = Point2::new(big_r + r * phase.cos(), r * phase.sin()).map(T::from_f64);
    revolved(profile::ProfileLoop::new([(
        at,
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(big_r, 0.0).map(T::from_f64),
            radius: T::from_f64(r),
            sweep: T::from_f64(core::f64::consts::TAU),
        }),
    )]))
}

/// A box, at rest.
fn boxed<T: Scalar>(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<T> {
    finished("the box", brick::<T>(x, y, z, tol()), tol())
}

/// A torus and a box, in the four ops.
fn four_ops<T: Scalar>(t: &AtRestBody<T>, p: &AtRestBody<T>) -> Vec<(&'static str, AtRestBody<T>)> {
    vec![
        ("T ∪ P", built("T ∪ P", topo::union(t, p, tol()))),
        ("T ∩ P", built("T ∩ P", topo::intersect(t, p, tol()))),
        ("T − P", built("T − P", topo::subtract(t, p, tol()))),
        ("P − T", built("P − T", topo::subtract(p, t, tol()))),
    ]
}

/// The bar on the donut's meridian plane, in the four ops.
fn bar_ops<T: Scalar>() -> Vec<(&'static str, AtRestBody<T>)> {
    four_ops(
        &ring::<T>(2.0, 0.5),
        &boxed::<T>((-3.0, 3.0), (0.2, 1.2), (0.0, 3.0)),
    )
}

/// The one-face torus with its vertex on the box's face, in the four
/// ops.
fn vertex_on_face_ops<T: Scalar>() -> Vec<(&'static str, AtRestBody<T>)> {
    let h = -0.3;
    four_ops(
        &one_face::<T>(2.0, 0.5, core::f64::consts::PI + 0.6_f64.asin()),
        &boxed::<T>((0.0, 6.0), (h, h + 12.0), (-6.0, 6.0)),
    )
}

/// `b` moved rigidly by `m`, stated at `f64`.
fn moved<T: Scalar>(b: &AtRestBody<T>, m: &Affine3<f64>) -> AtRestBody<T> {
    let rigid = geom_core::test_support::rigid(m, tol()).map_scalar(T::from_f64);
    finished("moved", topo::transform_rigid(b, &rigid).unwrap(), tol())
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
            max_cell_pairs: BUDGET,
        },
    )
    .verdict
}

/// `body` refuses the door, `Departure`, on a pair holding a torus:
/// never embedded, never read to cross.
fn refuses_on_a_torus<T: Scalar>(what: &str, body: &Body<T>) {
    let verdict = verdict(what, body);
    let Embedding::Refused(EngineRefusal::Uncertified { a, b, arm, .. }) = verdict else {
        panic!("{what}: refuses uncertified: {verdict:?}")
    };
    assert_eq!(arm, CertificateArm::Departure, "{what}");
    assert!(
        [a, b]
            .iter()
            .any(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Torus { .. }))),
        "{what}: the refused pair holds a torus"
    );
}

/// Every op's body, in every pose, is embedded, but where `pinned`
/// names the op and pose: there it refuses on a torus.
fn embedded_in_every_pose<T: Scalar>(
    witness: &str,
    scalar: &str,
    ops: Vec<(&str, AtRestBody<T>)>,
    pinned: impl Fn(&str, &str) -> bool,
) {
    for (op, body) in &ops {
        for (pose, body) in poses(body) {
            let what = format!("{witness}, {op}, {pose}, at {scalar}");
            if pinned(op, pose) {
                refuses_on_a_torus(&what, &body);
            } else {
                assert_eq!(verdict(&what, &body), Embedding::Embedded, "{what}");
            }
        }
    }
}

/// **At `Interval` the ops that hold the reflex corner refuse**, in
/// every pose: the stored line through the corner is an enclosure some
/// fifty ulps wide, past the touch, so a cell whose side lies in it is
/// cut by the line and not presented
/// (`work/embedchart/a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner.md`).
fn at_interval(reflex: &'static [&'static str]) -> impl Fn(&str, &str) -> bool {
    move |op, _| reflex.contains(&op)
}

/// **The coaxial seam is embedded**, `A ∪ B` and `B − A`, in the five
/// poses at `f64`. Red if a cell whose side holds `B`'s reflex corner is
/// refused.
#[test]
fn the_coaxial_seam_is_embedded_at_f64() {
    let turn = core::f64::consts::FRAC_PI_4;
    embedded_in_every_pose(
        "the coaxial seam",
        "f64",
        coaxial_ops::<f64>(turn),
        |_, _| false,
    );
}

/// [`the_coaxial_seam_is_embedded_at_f64`], at `Interval`: both ops
/// refuse ([`at_interval`]).
#[test]
fn the_coaxial_seam_refuses_at_interval() {
    let turn = core::f64::consts::FRAC_PI_4;
    embedded_in_every_pose(
        "the coaxial seam",
        "Interval",
        coaxial_ops::<Interval>(turn),
        at_interval(&["A ∪ B", "B − A"]),
    );
}

/// **The bar on the donut's meridian plane is embedded**, in its four
/// ops, the five poses, at `f64`; mirrored, `T ∪ P` and `T − P` refuse
/// as they do with the reflex corner refused
/// (`work/embedchart/the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64.md`).
#[test]
fn the_bar_on_the_meridian_plane_is_embedded_at_f64() {
    embedded_in_every_pose("the bar", "f64", bar_ops::<f64>(), |op, pose| {
        pose == "mirrored across a generic plane" && ["T ∪ P", "T − P"].contains(&op)
    });
}

/// [`the_bar_on_the_meridian_plane_is_embedded_at_f64`], at `Interval`:
/// `T ∪ P` and `T − P` refuse ([`at_interval`]).
#[test]
fn the_bar_on_the_meridian_plane_at_interval() {
    embedded_in_every_pose(
        "the bar",
        "Interval",
        bar_ops::<Interval>(),
        at_interval(&["T ∪ P", "T − P"]),
    );
}

/// **The one-face torus whose vertex lies on the box face is
/// embedded**, in its four ops, the five poses, at `f64`.
#[test]
fn the_vertex_on_the_box_face_is_embedded_at_f64() {
    embedded_in_every_pose(
        "the vertex on the face",
        "f64",
        vertex_on_face_ops::<f64>(),
        |_, _| false,
    );
}

/// [`the_vertex_on_the_box_face_is_embedded_at_f64`], at `Interval`:
/// `T ∪ P` and `T − P` refuse ([`at_interval`]).
#[test]
fn the_vertex_on_the_box_face_at_interval() {
    embedded_in_every_pose(
        "the vertex on the face",
        "Interval",
        vertex_on_face_ops::<Interval>(),
        at_interval(&["T ∪ P", "T − P"]),
    );
}

/// **The coaxial seam off the grid refuses, `Departure`, on a torus
/// pair**: `A` swept `0.7` and `0.9` puts `B`'s reflex vertex strictly
/// inside its cells at every depth, where the face is the cell less a
/// quadrant, which no rectangle presents. As built, both scalars: never
/// embedded, never read to cross. Red, as it should turn, when a
/// straddling cell is read.
#[test]
fn the_coaxial_seam_off_the_grid_refuses_at_its_reflex_vertex() {
    fn pinned<T: Scalar>(scalar: &str) {
        for turn in [0.7, 0.9] {
            for (op, body) in coaxial_ops::<T>(turn) {
                let what = format!("swept {turn}, {op}, at {scalar}");
                let body = body.into_body();
                let verdict = verdict(&what, &body);
                let Embedding::Refused(EngineRefusal::Uncertified { a, b, arm, .. }) = verdict
                else {
                    panic!("{what}: refuses uncertified: {verdict:?}")
                };
                assert_eq!(arm, CertificateArm::Departure, "{what}");
                for f in [a, b] {
                    assert!(
                        matches!(body.face_surface(f), Ok(geom::Surface::Torus { .. })),
                        "{what}: the refused pair is two tori"
                    );
                }
            }
        }
    }
    pinned::<f64>("f64");
    pinned::<Interval>("Interval");
}

// ---- review B probes (embedchart/reflex-present-review-B) ----

/// A small box about `c`, half-width `h`, grafted into `body` as a
/// solid of its own: it crosses whatever face passes through `c`.
fn review_b_grafted(body: &AtRestBody<f64>, c: [f64; 3], h: f64) -> Body<f64> {
    let b: Body<f64> = brick::<f64>(
        (c[0] - h, c[0] + h),
        (c[1] - h, c[1] + h),
        (c[2] - h, c[2] + h),
        tol(),
    );
    let mut out = body.clone().into_body();
    topo::graft_disjoint(&mut out, &b).expect("the box grafts");
    out
}

/// Claim 6's near-miss: a box crossing the torus beside each reflex
/// corner the unit presents. Never `Embedded`.
#[test]
fn review_b_a_box_crossing_beside_the_reflex_corner_is_never_embedded() {
    let contour = 1.0 + (0.2f64 * 0.2 - 0.1 * 0.1).sqrt();
    let on_b = |a: f64, y: f64| [contour * a.cos(), y, contour * a.sin()];
    let q = core::f64::consts::FRAC_PI_4;
    let mut cases: Vec<(String, Body<f64>)> = Vec::new();
    for (op, body) in coaxial_ops::<f64>(q) {
        for (at, c) in [
            ("past V", on_b(q + 0.01, 0.1)),
            ("at V's angle", on_b(q, 0.1)),
            ("past V, low", { let r = 1.0 + (0.04f64 - 0.06 * 0.06).sqrt(); let a = q + 0.004; [r * a.cos(), 0.06, r * a.sin()] }),
            ("at V, low", { let r = 1.0 + (0.04f64 - 0.06 * 0.06).sqrt(); [r * q.cos(), 0.06, r * q.sin()] }),
        ] {
            for h in [0.01, 0.003] {
                cases.push((format!("coaxial {op}, {at}, h {h}"), review_b_grafted(&body, c, h)));
            }
        }
    }
    for (op, body) in bar_ops::<f64>() {
        for (at, c) in [("outer meridian", [2.5, 0.0, 0.0]), ("inner meridian", [-1.5, 0.0, 0.0]), ("by the bar", [2.0 + 0.5 * (0.19f64 / 0.5).asin().cos(), 0.19, 0.0])] {
            cases.push((format!("bar {op}, {at}"), review_b_grafted(&body, c, 0.01)));
        }
    }
    let mut bad = Vec::new();
    for (what, body) in &cases {
        let v = verdict(what, body);
        eprintln!("REVIEW-B near-miss {what}: {v:?}");
        if v == Embedding::Embedded {
            bad.push(what.clone());
        }
    }
    assert!(bad.is_empty(), "certified a crossing: {bad:?}");
}
