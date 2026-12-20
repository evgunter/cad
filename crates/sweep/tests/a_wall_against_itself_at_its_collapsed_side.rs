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

/// REVIEW PROBE: lofts that wrap past a full turn about their hinge, each
/// stage's answer printed. Asserts nothing but that none is Embedded.
#[test]
fn review_probe_walls_wrapping_past_a_full_turn() {
    let lune_section = vec![profile::test_support::bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), core::f64::consts::FRAC_PI_8.tan()),
    ])];
    let cases: Vec<(&str, sweep::Section, [f64; 3], [f64; 3], Vec<f64>)> = vec![
        ("lune 0,2.2,4.4,6.6", lune_section.clone(), [0.0; 3], [1.0, 0.0, 0.0], vec![0.0, 2.2, 4.4, 6.6]),
        ("lune 0,1.3,2.6,3.9,5.2,6.5", lune_section.clone(), [0.0; 3], [1.0, 0.0, 0.0], vec![0.0, 1.3, 2.6, 3.9, 5.2, 6.5]),
        ("lune 0,0.8,0.3 (swing back)", lune_section.clone(), [0.0; 3], [1.0, 0.0, 0.0], vec![0.0, 0.8, 0.3]),
        ("lune 0,3.3", lune_section.clone(), [0.0; 3], [1.0, 0.0, 0.0], vec![0.0, 3.3]),
        ("pinned 0,2.2,4.4,6.6", pinned_square(), [-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], vec![0.0, 2.2, 4.4, 6.6]),
        ("pinned 0,0.5,0.2 (swing back)", pinned_square(), [-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], vec![0.0, 0.5, 0.2]),
    ];
    let mut embedded = Vec::new();
    for (name, section, a, d, angles) in cases {
        let ms: Vec<Affine3<f64>> = angles
            .iter()
            .map(|&t| if t == 0.0 { Affine3::identity() } else { turn_about(a, d, t) })
            .collect();
        let body = match std::panic::catch_unwind(|| loft::<f64>(&section, &ms)) {
            Ok(Ok(b)) => b,
            Ok(Err(e)) => {
                println!("REVIEW {name}: loft refuses: {e}");
                continue;
            }
            Err(_) => {
                println!("REVIEW {name}: loft panicked");
                continue;
            }
        };
        let of = match topo::geometric(&body, tol()) {
            Ok(of) => of,
            Err(findings) => {
                println!("REVIEW {name}: tier 3 refuses: {:.300}", format!("{findings:?}"));
                continue;
            }
        };
        let got = topo::clearance::embedded(
            &of,
            body.faces().map(|(k, _)| k).collect(),
            geom_core::Band::linear(tol()).unwrap(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: BUDGET,
            },
        )
        .verdict;
        println!("REVIEW {name}: gate reached: {got:?}");
        if matches!(got, Embedding::Embedded) {
            embedded.push(name);
        }
    }
    assert!(embedded.is_empty(), "wrapped walls read Embedded: {embedded:?}");
}
