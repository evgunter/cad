//! **A bar tangent to a pipe is read at its horns**: the pipe of radius 1
//! about `z`, `z ∈ [−2, 2]`, and the bar `[−3, 3] × [−1, 1] × [−0.3,
//! 0.3]`, whose faces `y = ±1` touch the pipe's wall along its rulings
//! through `(0, ±1)`. In their union the pipe's circle cuts each of the
//! bar's faces `z = ±0.3` into plane faces with horns: at each point where
//! the circle meets a side line of the bar, tangent, a line ends and an
//! arc leaves it along the line's own ray, doubling back. Each such arc is
//! shared with the pipe's wall, so a cell of the plane beside the
//! vertex holds the line and the arc, which no order of contact decides;
//! tier 3's tie reads the plane from its curve there (`topo`'s
//! `horn_graph`). Asked pair by pair, every cylinder face against every
//! plane face is embedded: the eight that meet across such an arc
//! (`4v1 × 10v3` across `13v3`, as built, among them) refuse `Departure`
//! without that reading.
//!
//! The whole body still refuses, at a vertex two of the bar's coplanar
//! faces share alone, their horns meeting tip to tip
//! (`work/embedcorner/two-plane-horns-meeting-tip-to-tip-at-a-vertex-shared-alone-are-not-parted.md`):
//! as built, `10v3 × 16v1` at `14v1` and `14v1 × 15v1` at `18v1`, the two
//! pairs that refuse. Pinned refusing there, `Uncertified` by the
//! departure, every other pair embedded: in the program's five poses, at
//! `f64` and at `Interval`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{
    Affine3, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol, Vec3,
};
use profile::{Profile, SketchPlane};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::LeafBody as _;
use topo::clearance::{Budgets, CertificateArm, Embedding, EngineRefusal, SharedCell};
use topo::{AtRestBody, Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// The scalars the row builds its body at.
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

/// The pipe: radius 1 about `z`, `z ∈ [−2, 2]`.
fn pipe<T: Scalar>() -> AtRestBody<T> {
    let lp = profile::circle(Point2::new(T::zero(), T::zero()), T::one(), tol()).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, -2.0).map(T::from_f64));
    let profile = Profile::new(plane, vec![lp.into()])
        .validate(tol())
        .unwrap();
    let body = extrude(
        &profile,
        Extrusion::Distance {
            depth: T::from_f64(4.0),
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body;
    finished("the pipe", body.into_body(), tol())
}

/// The pipe ∪ the bar.
fn union<T: Scalar>() -> AtRestBody<T> {
    let bar = finished(
        "the bar",
        brick::<T>((-3.0, 3.0), (-1.0, 1.0), (-0.3, 0.3), tol()),
        tol(),
    );
    match topo::union(&pipe::<T>(), &bar, tol()) {
        Ok(topo::BooleanResult::Body(out)) => out.body,
        other => panic!("pipe ∪ bar builds: {other:?}"),
    }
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

/// Whether `body`'s face `f` lies on a plane.
fn plane<T: Real>(body: &Body<T>, f: FaceKey) -> bool {
    matches!(body.face_surface(f), Ok(geom::Surface::Plane { .. }))
}

/// A pair of plane faces refused `Uncertified` by the departure at a
/// vertex they share alone.
fn tip_to_tip<T: Real>(body: &Body<T>, verdict: &Embedding) -> bool {
    matches!(verdict, Embedding::Refused(EngineRefusal::Uncertified {
        a,
        b,
        shared: SharedCell::Vertex(_),
        arm: CertificateArm::Departure,
    }) if plane(body, *a) && plane(body, *b))
}

/// The pipe ∪ the bar in every pose at `T`: the whole body refuses at two
/// coplanar faces' horns tip to tip, and of its pairs asked alone, two
/// such pairs refuse there and every other is embedded, every cylinder
/// face against every plane face among them.
fn read_at_its_horns<T: Scalar>(scalar: &str) {
    let band = geom_core::Band::linear(tol()).unwrap();
    let budgets = || Budgets {
        max_cell_pairs: 1 << 16,
        ..Budgets::MIN_SEPARATION
    };
    for (pose, body) in poses(&union::<T>()) {
        let what = format!("pipe ∪ bar, {pose}, at {scalar}");
        let of = topo::geometric(&body, tol())
            .unwrap_or_else(|findings| panic!("{what}: tier 3 passes it: {findings:?}"));
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let whole = topo::clearance::embedded(&of, faces.clone(), band, budgets()).verdict;
        assert!(
            tip_to_tip(&body, &whole),
            "{what}: the whole body refuses at two horns tip to tip: {whole:?}"
        );
        let (mut refused, mut across) = (0, 0);
        for (i, &a) in faces.iter().enumerate() {
            for &b in &faces[i + 1..] {
                let got = topo::clearance::embedded(&of, vec![a, b], band, budgets()).verdict;
                if plane(&body, a) != plane(&body, b) {
                    across += 1;
                }
                if got == Embedding::Embedded {
                    continue;
                }
                assert!(
                    tip_to_tip(&body, &got),
                    "{what}: {a:?} × {b:?} is embedded or refuses at horns tip to tip: {got:?}"
                );
                refused += 1;
            }
        }
        assert_eq!(refused, 2, "{what}: the pairs that refuse tip to tip");
        assert_eq!(
            across, 40,
            "{what}: four cylinder faces against ten plane faces"
        );
    }
}

#[test]
fn a_bar_tangent_to_a_pipe_is_read_at_its_horns_at_f64() {
    read_at_its_horns::<f64>("f64");
}

#[test]
fn a_bar_tangent_to_a_pipe_is_read_at_its_horns_at_interval() {
    read_at_its_horns::<Interval>("Interval");
}

/// MEASUREMENT ONLY: the two tip-to-tip pairs as built at `f64`, traced.
#[test]
fn cct_trace_tip_to_tip_pairs() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let budgets = || Budgets {
        max_cell_pairs: 1 << 16,
        ..Budgets::MIN_SEPARATION
    };
    let body = union::<f64>().into_body();
    let of = topo::geometric(&body, tol()).unwrap();
    let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
    for &f in &faces {
        eprintln!("CCT face {f:?} plane {}", plane(&body, f));
    }
    let named: Vec<String> = std::env::var("CCT_PAIRS")
        .unwrap_or_else(|_| "10v3:16v1,14v1:15v1".into())
        .split(',')
        .map(String::from)
        .collect();
    for pair in named {
        let (a, b) = pair.split_once(':').unwrap();
        let key = |s: &str| {
            *faces
                .iter()
                .find(|f| format!("{f:?}") == format!("FaceKey({s})"))
                .unwrap()
        };
        let (a, b) = (key(a), key(b));
        topo::clearance::cct_set(format!("{a:?},{b:?}"));
        let got = topo::clearance::embedded(&of, vec![a, b], band, budgets()).verdict;
        eprintln!("CCT verdict {a:?} x {b:?}: {got:?}");
    }
    panic!("CCT: the trace above is the measurement");
}
