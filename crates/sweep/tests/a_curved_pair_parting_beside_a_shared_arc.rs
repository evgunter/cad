//! **A curved pair parting within the band beside the arc it shares is
//! read on the strip**: the witness shape of `embedchart/curved-strip`
//! in the program's five poses, at both scalars.
//!
//! The shape is `bisector_nodes`' seam test at `δ = 2e-4`: two unit rods
//! whose axes meet at right angles, `A` about `z` with its seam turned
//! `δ` off the node `(1, 0, 0)`, `B` about `y`, and `A ∖ B`. Its walls
//! meet in the two crease arcs on `y = ±z`, and beside a node they open
//! at a sine of about the distance along the arc, so a few `1e-4` out
//! they stay within the band of each other a few `1e-5` off the arc. A
//! pair of cells there that holds neither arc is routed, both faces
//! presented with no zero and read by value in the band, at every depth
//! down to the floor. Presented toward the arc they share
//! (`injective::strip`), each grows to the part of the arc beside its
//! cell, and the pair certifies by the arc's rate. Before that, both of
//! its solids refused `Departure` at a node in every pose (the seam
//! test's `6v3 × 7v3` and `3v1 × 10v9`). Turned and mirrored, two asks
//! still refuse, at lens cells the strip does not part ([`MID_LENS`]).
//!
//! The result is asked as built, turned about a generic
//! axis, a hundred units out, mirrored across a generic plane (its rows
//! completed: `topo::mirror_body` carries none), and on non-dyadic
//! coordinates. Each solid is asked the injectivity question alone, at
//! the census door's budgets.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::Body;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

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

fn at<T: Scalar>(x: f64) -> T {
    T::from_f64(x)
}

fn v3<T: Scalar>(x: f64, y: f64, z: f64) -> Vec3<T> {
    Vec3::new(at(x), at(y), at(z))
}

/// The unit rod about `z`, from `z = −2` to `2`.
fn rod<T: Scalar>() -> Body<T> {
    let lp = profile::circle(Point2::new(at(0.0), at(0.0)), at::<T>(1.0), tol()).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(at(0.0), at(0.0), at(-2.0)));
    let profile = Profile::new(plane, vec![lp.into()])
        .validate(tol())
        .unwrap();
    topo::LeafBody::into_body(
        extrude(
            &profile,
            Extrusion::Distance {
                depth: at(4.0),
                side: ExtrudeSide::Along,
            },
            tol(),
        )
        .unwrap()
        .body,
    )
}

/// `b` turned `angle` about `axis` through the origin, then moved by
/// `shift`.
fn moved<T: Scalar>(b: &Body<T>, axis: [f64; 3], angle: f64, shift: [f64; 3]) -> Body<T> {
    let motion = geom_core::RigidMotion::rotation_about_normalized_axis(
        Point3::new(at(0.0), at(0.0), at(0.0)),
        v3::<T>(axis[0], axis[1], axis[2]).normalize(),
        at(angle),
    )
    .and_then(|m| m.translated(v3(shift[0], shift[1], shift[2])))
    .unwrap();
    topo::transform_rigid(b, &motion).unwrap()
}

/// The two rods: `A` about `z`, its seam turned `2e-4` off the node
/// `(1, 0, 0)`; `B` about `y`, its seam turned `0.4`.
fn operands<T: Scalar>() -> (topo::AtRestBody<T>, topo::AtRestBody<T>) {
    let a = moved(&rod::<T>(), [0.0, 0.0, 1.0], 2e-4, [0.0; 3]);
    let b = moved(
        &moved(&rod::<T>(), [0.0, 0.0, 1.0], 0.4, [0.0; 3]),
        [1.0, 0.0, 0.0],
        -PI / 2.0,
        [0.0; 3],
    );
    (finished("A", a, tol()), finished("B", b, tol()))
}

/// The five poses of `body`.
fn posed<T: Scalar>(body: &topo::AtRestBody<T>) -> Vec<(&'static str, topo::AtRestBody<T>)> {
    let rigid = |what: &str, axis: [f64; 3], angle: f64, shift: [f64; 3]| {
        finished(what, moved(body, axis, angle, shift), tol())
    };
    let across = topo::Reflection::across(
        Point3::new(at(0.1), at(-0.2), at(0.4)),
        v3(1.0, 2.0, 3.0),
        tol(),
    )
    .unwrap();
    let mirrored = topo::test_support::completed(topo::mirror_body(body, &across).unwrap(), tol())
        .expect("the mirror image's rows complete");
    vec![
        ("as built", body.clone()),
        ("turned", rigid("turned", [2.0, 3.0, 6.0], 0.9, [0.0; 3])),
        (
            "a hundred units out",
            rigid(
                "a hundred units out",
                [0.0, 0.0, 1.0],
                0.0,
                [100.0, -100.0, 100.0],
            ),
        ),
        ("mirrored", finished("mirrored", mirrored, tol())),
        (
            "on non-dyadic coordinates",
            rigid(
                "on non-dyadic coordinates",
                [0.0, 0.0, 1.0],
                0.0,
                [0.1, 1.0 / 3.0, -0.7],
            ),
        ),
    ]
}

/// A verdict, as a row pins it: `Embedded`, or the refusal's two faces,
/// its shared cell and its arm.
fn read(verdict: &Embedding) -> String {
    match verdict {
        Embedding::Embedded => "Embedded".into(),
        other => format!("{other:?}"),
    }
}

/// Every solid of `A ∖ B` in every pose is `Embedded`, but for those
/// `pinned` names, `(pose, the refusal)`, which refuse as named.
fn every_pose_holds<T: Scalar>(scalar: &str, pinned: &[(&str, &str)]) {
    let (a, b) = operands::<T>();
    let got = topo::subtract(&a, &b, tol());
    let Ok(topo::BooleanResult::Body(res)) = got else {
        panic!("{scalar}: A ∖ B builds, got {got:?}");
    };
    let band = geom_core::Band::linear(tol()).unwrap();
    let mut refused: Vec<(&str, String)> = Vec::new();
    for (pose, body) in posed(&res.body) {
        let of = body.geometric();
        for (solid, _) in of.body().solids() {
            let faces = of.body().faces_of_solid(solid).unwrap_or_default();
            let budgets = Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1 << 16,
            };
            let verdict = read(&topo::clearance::embedded(&of, faces, band, budgets).verdict);
            if verdict != "Embedded" {
                refused.push((pose, verdict));
            }
        }
    }
    let want: Vec<(&str, String)> = pinned.iter().map(|&(p, v)| (p, v.to_string())).collect();
    assert_eq!(
        refused, want,
        "{scalar}: every solid in every pose is Embedded but those pinned"
    );
}

/// **The two asks the strip leaves**, turned and mirrored: lens cells
/// whose cross-section is within the band read no first-order separator
/// on any rectangle
/// (`work/embedchart/a-lens-cell-whose-cross-section-is-within-the-band-reads-no-first-order-separator-on-any-rectangle.md`).
const MID_LENS: [(&str, &str); 4] = [
    (
        "turned",
        "Refused(Uncertified { a: FaceKey(7v3), b: FaceKey(8v3), shared: Vertex(VertexKey(22v1)), arm: Departure })",
    ),
    (
        "turned",
        "Refused(Uncertified { a: FaceKey(4v1), b: FaceKey(10v9), shared: Vertex(VertexKey(25v1)), arm: Departure })",
    ),
    (
        "mirrored",
        "Refused(Uncertified { a: FaceKey(7v3), b: FaceKey(8v3), shared: Vertex(VertexKey(22v1)), arm: Departure })",
    ),
    (
        "mirrored",
        "Refused(Uncertified { a: FaceKey(4v1), b: FaceKey(10v9), shared: Vertex(VertexKey(25v1)), arm: Departure })",
    ),
];

#[test]
fn the_difference_holds_in_every_pose_but_two_mid_lens_asks_at_f64() {
    every_pose_holds::<f64>("f64", &MID_LENS);
}

#[test]
fn the_difference_holds_in_every_pose_but_two_mid_lens_asks_at_interval() {
    every_pose_holds::<Interval>("Interval", &MID_LENS);
}
