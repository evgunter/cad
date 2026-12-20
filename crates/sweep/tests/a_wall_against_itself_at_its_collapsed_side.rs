//! **A loft wall against itself at its collapsed side** touches through
//! the vertex the side is, never crosses there. A pinned corner's wall
//! and a lune's are spline faces whose chart holds a whole side at one
//! point, the vertex tier 3 places on the chart's singular set, with no
//! null edge in the loop there. Two cells of the wall that both reach
//! the side hold that one point of M at two chart points, so the pair
//! touches, and the question reads it by a certificate at the side (the
//! blow-up `S − x = t·D`: a plane through the side's point parts cells
//! apart along it, and the blown-up chart is one-to-one over cells that
//! meet), not by the distance test, whose verifier would read the two
//! chart points as two points at distance zero, a crossing. So each body
//! is embedded.
//!
//! Each body in the program's five poses, at `f64` and `Interval`; the
//! lune at `Interval` is refused at the loft door, its arc's rational
//! weight an enclosure wider than a point (`CarrierWeightNotAPoint`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{
    Affine3, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol, Vec3,
};
use sweep::test_support::{pinned_square, rigid_places, turn_about};
use topo::Body;
use topo::LeafBody as _;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

/// The scalars the rows run at.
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

/// The document door's pair budget.
const BUDGET: usize = 65_536;

fn tol() -> Tol {
    Tol::witness()
}

/// The pinned square lofted to its image turned half a radian about the
/// diagonal through its corner (−1, −1): that corner is pinned.
fn pinned_corner<T: Scalar>() -> Body<T> {
    let ms = [
        Affine3::identity(),
        turn_about([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], 0.5),
    ];
    loft::<T>(&pinned_square(), &ms).unwrap_or_else(|e| panic!("the loft builds: {e}"))
}

/// A segment of a disc on the chord from (−1, 0) to (1, 0), its arc a
/// quarter turn, lofted to its image turned 0.8 about the chord: one
/// wall, collapsed at both ends of its `u`.
fn lune<T: Scalar>() -> Result<Body<T>, sweep::LoftError> {
    let section = vec![profile::test_support::bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), core::f64::consts::FRAC_PI_8.tan()),
    ])];
    let ms = [
        Affine3::identity(),
        turn_about([0.0; 3], [1.0, 0.0, 0.0], 0.8),
    ];
    loft::<T>(&section, &ms)
}

fn loft<T: Scalar>(
    section: &sweep::Section,
    ms: &[Affine3<f64>],
) -> Result<Body<T>, sweep::LoftError> {
    let sections = sweep::test_support::lift_sections::<T>(&vec![section.clone(); ms.len()]);
    let places = sweep::test_support::lift_places::<T>(&rigid_places(ms, tol()), tol());
    sweep::loft_body::<T>(&sections, &places, 1, tol()).map(|l| l.body.into_body())
}

/// `b` moved rigidly by `m`, stated at `f64`.
fn moved<T: Scalar>(b: &Body<T>, m: &Affine3<f64>) -> Body<T> {
    let rigid = geom_core::test_support::rigid(m, tol()).map_scalar(T::from_f64);
    topo::transform_rigid(b, &rigid).unwrap()
}

/// `body` in the program's five poses, a mirror image's rows completed.
fn poses<T: Scalar>(body: &Body<T>) -> Vec<(&'static str, Body<T>)> {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    let across = topo::Reflection::across(
        Point3::new(0.1, -0.2, 0.4).map(T::from_f64),
        Vec3::new(1.0, 2.0, 3.0).map(T::from_f64),
        tol(),
    )
    .unwrap();
    vec![
        ("as built", body.clone()),
        ("turned about a generic axis", moved(body, &turn)),
        (
            "a hundred units out",
            moved(body, &Affine3::translation(Vec3::new(60.0, -80.0, 0.0))),
        ),
        (
            "on non-dyadic coordinates",
            moved(body, &Affine3::translation(Vec3::new(0.1, 0.2, 0.3))),
        ),
        (
            "mirrored across a generic plane",
            topo::test_support::completed(topo::mirror_body(body, &across).unwrap(), tol())
                .expect("the mirror image's rows complete"),
        ),
    ]
}

/// The door's verdict on every face of `body`.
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

/// The vertices of `body` at the points `at`, read within the band.
fn vertices_at<T: Scalar>(body: &Body<T>, at: &[Point3<f64>]) -> Vec<topo::VertexKey> {
    body.vertex_points()
        .filter(|&(_, p)| {
            let p = p.map(|c| 0.5 * (c.lo() + c.hi()));
            at.iter().any(|q| (p - *q).norm() < 1e-9)
        })
        .map(|(v, _)| v)
        .collect()
}

/// Every pose of `body` is embedded. `body` holds a vertex at each of
/// `collapse`'s points as built, so the row reads a collapsed side.
fn embedded_at_its_side<T: Scalar>(shape: &str, body: &Body<T>, collapse: &[Point3<f64>]) {
    assert_eq!(
        vertices_at(body, collapse).len(),
        collapse.len(),
        "{shape}: the loft holds its collapse vertices"
    );
    for (pose, posed) in poses(body) {
        let what = format!("{shape}, {pose}");
        let got = verdict(&what, &posed);
        assert!(
            matches!(got, Embedding::Embedded),
            "{what}: a wall against itself at its collapsed side is embedded: {got:?}"
        );
    }
}

#[test]
fn a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_f64() {
    embedded_at_its_side(
        "a pinned corner",
        &pinned_corner::<f64>(),
        &[Point3::new(-1.0, -1.0, 0.0)],
    );
}

/// Pinned red at every ε: turned about a generic axis, the pinned
/// corner's two walls at the pole refuse `Uncertified` on the departure
/// arm (`work/embedsmooth/the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it.md`).
#[test]
fn a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_interval() {
    test_utils::pinned_red::row(
        tol().eps(),
        &test_utils::pinned_red::EVERY_ROW,
        "a pinned corner's wall at Interval",
        &[
            "a pinned corner, turned about a generic axis:",
            "Refused(Uncertified { a: FaceKey(3v1), b: FaceKey(6v1), \
             shared: Vertex(VertexKey(1v1)), arm: Departure })",
        ],
        || {
            embedded_at_its_side(
                "a pinned corner",
                &pinned_corner::<Interval>(),
                &[Point3::new(-1.0, -1.0, 0.0)],
            );
        },
    );
}

#[test]
fn a_lunes_wall_is_embedded_at_its_collapsed_sides_at_f64() {
    embedded_at_its_side(
        "a lune",
        &lune::<f64>().unwrap_or_else(|e| panic!("the loft builds: {e}")),
        &[Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
    );
}

#[test]
fn a_lune_is_refused_at_the_loft_door_at_interval() {
    use sweep::{LoftError, ProfileRefusal, SegmentError, SkinError};
    match lune::<Interval>() {
        Err(LoftError::Skin(SkinError::Section {
            source: ProfileRefusal::Segment(SegmentError::Structure(built)),
            ..
        })) => assert!(
            matches!(
                built.refusal(),
                geom_core::SplineError::CarrierWeightNotAPoint { .. }
            ),
            "the lune's arc refuses its weight wider than a point: {built:?}"
        ),
        Err(e) => panic!("the lune refuses at its arc's weight, not: {e:?}"),
        Ok(_) => panic!("the lune lofts at Interval: ask it in its five poses"),
    }
}

/// REVIEW PROBE (PR 9654): each pose alone, its verdict and its time.
#[test]
fn review_probe_each_pose_alone() {
    let t = std::time::Instant::now();
    for (pose, posed) in poses(&pinned_corner::<f64>()) {
        let t = std::time::Instant::now();
        let got = verdict(pose, &posed);
        eprintln!("PROBE f64 pinned corner, {pose}: {got:?} ({:?})", t.elapsed());
    }
    for (pose, posed) in poses(&pinned_corner::<Interval>()) {
        let t = std::time::Instant::now();
        let got = verdict(pose, &posed);
        eprintln!("PROBE Interval pinned corner, {pose}: {got:?} ({:?})", t.elapsed());
    }
    for (pose, posed) in poses(&lune::<f64>().unwrap()) {
        let t = std::time::Instant::now();
        let got = verdict(pose, &posed);
        eprintln!("PROBE f64 lune, {pose}: {got:?} ({:?})", t.elapsed());
    }
    eprintln!("PROBE all poses: {:?}", t.elapsed());
}

/// REVIEW PROBE (PR 9654): the f64 lune with its wall re-charted so that
/// it folds onto itself. The wall is raised one degree along the loft and
/// its one inner control point moved to `A0 + k·(A2 − A0)`, on the line
/// through its neighbours on the two section arcs: for `k` in `[0, 1]`
/// the middle control point's path `A0 + (A2 − A0)·(2k·v(1 − v) + v²)`
/// is one-to-one (`k = 0.5` is the wall as lofted), and for `k > 1` it
/// runs past `A2` and back, so the wall covers a sheet twice. The two
/// section arcs and both poles are as lofted. Printed: what tier 3 and
/// the gate say of each.
#[test]
fn review_probe_a_folded_lune_at_the_gate() {
    use geom::Surface;
    use topo::construction::Construct as _;
    for k in [0.5, 0.9, 1.0001, 1.01, 1.1, 1.5, 3.0] {
        let mut body = lune::<f64>().unwrap();
        let (fk, key, sense) = body
            .faces()
            .find_map(|(fk, f)| {
                matches!(body.get_surface(f.surface), Ok(Surface::Nurbs(_)))
                    .then_some((fk, f.surface, f.sense))
            })
            .expect("the lune has a spline wall");
        let net = match body.get_surface(key) {
            Ok(Surface::Nurbs(n)) => (**n).clone(),
            other => panic!("a spline wall: {other:?}"),
        };
        let (nu, nv) = net.control_counts();
        eprintln!("PROBE folded lune k={k}: the wall's net is {nu} x {nv}, weights {:?}", net.weights());
        // Raise the axis that has two rows (the loft's).
        let raised = if nv == 2 {
            net.elevate_degree_v(1).unwrap()
        } else {
            net.elevate_degree_u(1).unwrap().transposed()
        };
        let (nu, nv) = raised.control_counts();
        assert_eq!((nu, nv), (3, 3), "an arc by a raised ruling");
        let c = raised.control().to_vec();
        let (a0, a2) = (c[3], c[5]);
        let folded = raised.map_points_indexed(|i, p| if i == 4 { a0 + (a2 - a0) * k } else { p });
        let folded = if net.control_counts().1 == 2 { folded } else { folded.transposed() };
        // Lifts RechartStrandsDescriptions: the wall's replaced chart is the probe's subject.
        let set = body.set_face_surface_unvouched_for_tests(
            fk,
            topo::construction::FaceSurface::New { surface: Surface::Nurbs(std::sync::Arc::new(folded)), sense },
        );
        if let Err(e) = set {
            eprintln!("PROBE folded lune k={k}: the re-chart is refused: {e:?}");
            continue;
        }
        let body = match topo::test_support::completed(body, tol()) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("PROBE folded lune k={k}: its rows do not complete: {e:?}");
                continue;
            }
        };
        match topo::geometric(&body, tol()) {
            Err(findings) => eprintln!("PROBE folded lune k={k}: tier 3 refuses: {findings:?}"),
            Ok(of) => {
                let got = topo::clearance::embedded(
                    &of,
                    body.faces().map(|(k, _)| k).collect(),
                    geom_core::Band::linear(tol()).unwrap(),
                    Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: BUDGET },
                )
                .verdict;
                eprintln!("PROBE folded lune k={k}: tier 3 passes; the gate says {got:?}");
                assert!(
                    k <= 1.0 || !matches!(got, Embedding::Embedded),
                    "k={k}: a wall folded onto itself is Embedded"
                );
            }
        }
    }
}
