//! **A loft that cannot pair its sections says so in its author's
//! counts, and what it advises builds.** The skin joins vertex `j` of
//! every section to vertex `j` of every other, so sections of different
//! counts refuse (`SkinError::SectionShapeMismatch`). The sentence
//! numbers sections from one, counts vertices the author wrote, and
//! says a circle has none.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::stacked_at;
use sweep::{LoftError, SectionMismatch, SkinError, loft_body};

type Section = Vec<ProfileLoop<f64>>;

fn polygon(pts: &[(f64, f64)]) -> ProfileLoop<f64> {
    ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)))
}

/// A 20 × 10 rectangle from its lower-left corner.
fn rectangle() -> ProfileLoop<f64> {
    polygon(&[(-10.0, -5.0), (10.0, -5.0), (10.0, 5.0), (-10.0, 5.0)])
}

/// The rectangle with its corners rounded at radius 2: eight written
/// joints, from the lower side's left end.
fn rounded() -> ProfileLoop<f64> {
    let corner = (core::f64::consts::PI / 8.0).tan();
    bulge_loop(
        [
            (-8.0, -5.0, 0.0),
            (8.0, -5.0, corner),
            (10.0, -3.0, 0.0),
            (10.0, 3.0, corner),
            (8.0, 5.0, 0.0),
            (-8.0, 5.0, corner),
            (-10.0, 3.0, 0.0),
            (-10.0, -3.0, corner),
        ]
        .into_iter()
        .map(|(x, y, bulge)| (Point2::new(x, y), bulge))
        .collect(),
    )
}

fn circle(r: f64) -> ProfileLoop<f64> {
    profile::circle(Point2::new(0.0, 0.0), r, Tol::witness())
        .unwrap()
        .into()
}

/// Two arcs that meet at two corners: no circle.
fn lens() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-4.0, 0.0), 0.5),
        (Point2::new(4.0, 0.0), 0.5),
    ])
}

/// The refusal of a loft through `sections`, as its text.
fn refused(sections: &[Section]) -> String {
    let z: Vec<f64> = (0u8..)
        .take(sections.len())
        .map(|k| 10.0 * f64::from(k))
        .collect();
    match loft_body::<f64>(sections, &stacked_at(&z), 1, Tol::witness()) {
        Err(LoftError::Skin(e @ SkinError::SectionShapeMismatch { .. })) => e.to_string(),
        other => panic!("expected the shape refusal, got {:?}", other.map(|_| ())),
    }
}

/// Red where a section is numbered from zero, a circle is given a count,
/// a rounded rectangle's joints are not counted, or a hole is not told
/// from the outer loop.
#[test]
fn the_refusal_counts_what_the_author_wrote() {
    const PAIRED: &str = "a loft joins its sections vertex by vertex, in order from where each \
                          outline starts, but ";
    let rect = || vec![rectangle()];
    let round = || vec![circle(5.0)];
    let holed = |hole| vec![rectangle(), hole];
    for (sections, says) in [
        (
            vec![rect(), round()],
            "section 1 has 4 vertices and section 2 is a circle, which has no \
             vertices, so it cannot join them. There is no way through yet for a circle",
        ),
        (
            vec![round(), rect()],
            "section 1 is a circle, which has no vertices, and section 2 has 4 vertices, so it \
             cannot join them. There is no way through yet for a circle",
        ),
        (
            vec![rect(), vec![rounded()]],
            "section 1 has 4 vertices and section 2 has 8. Recourse: add 4 points to \
             section 1 where the extra vertices of section 2 should join, and start both at \
             vertices that should join",
        ),
        (
            vec![vec![lens()], rect()],
            "section 1 has 2 vertices and section 2 has 4. Recourse: add 2 points to \
             section 1 where the extra vertices of section 2 should join, and start both at \
             vertices that should join",
        ),
        (
            vec![
                rect(),
                rect(),
                vec![polygon(&[(-9.0, -4.0), (9.0, -4.0), (0.0, 4.0)])],
            ],
            "section 1 has 4 vertices and section 3 has 3. Recourse: add 1 point to \
             section 3 where the extra vertex of section 1 should join, and start both at \
             vertices that should join",
        ),
        (
            vec![
                holed(circle(2.0)),
                holed(polygon(&[(-1.0, -1.0), (1.0, -1.0), (0.0, 1.0)])),
            ],
            "hole 1 of section 1 is a circle, which has no vertices, and hole 1 of section 2 has 3 \
             vertices, so it cannot join them. There is no way through yet for a circle",
        ),
    ] {
        assert_eq!(refused(&sections), format!("{PAIRED}{says}"));
    }
    assert_eq!(
        refused(&[holed(circle(2.0)), rect()]),
        "a loft joins its sections loop by loop, but section 1 has 2 loops and section 2 has 1. \
         Recourse: give both the same number of loops"
    );
}

/// **What the refusal advises builds, and joins what it says it joins.**
/// Each poorer section gains its points where the richer one's extra
/// vertices should join. Red where the count the refusal asks for is not
/// the count that builds, or where a strut turns more than an eighth
/// turn about the axis (the four-arc circle this refusal's advice used
/// to end in turned 135°).
#[test]
fn the_advised_points_build_a_loft_that_does_not_twist() {
    let square = [(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)];
    let triangle = [(-10.0, -8.0), (10.0, -8.0), (0.0, 8.0)];
    let hexagon = [
        (-10.0, -8.0),
        (0.0, -10.0),
        (10.0, -8.0),
        (8.0, 2.0),
        (0.0, 8.0),
        (-8.0, 2.0),
    ];
    let cases: [(&str, Section, Section, Section); 3] = [
        (
            "a square and a pentagon",
            vec![polygon(&square)],
            vec![polygon(&[
                (-10.0, -10.0),
                (10.0, -10.0),
                (10.0, 5.0),
                (0.0, 12.0),
                (-10.0, 5.0),
            ])],
            vec![polygon(&[
                square[0],
                square[1],
                square[2],
                (0.0, 10.0),
                square[3],
            ])],
        ),
        (
            "a triangle and a hexagon",
            vec![polygon(&triangle)],
            vec![polygon(&hexagon)],
            vec![polygon(&[
                triangle[0],
                (0.0, -8.0),
                triangle[1],
                (5.0, 0.0),
                triangle[2],
                (-5.0, 0.0),
            ])],
        ),
        (
            "a rectangle and a rounded one",
            vec![rectangle()],
            vec![rounded()],
            vec![polygon(&[
                (-10.0, -5.0),
                (8.0, -5.0),
                (10.0, -5.0),
                (10.0, 3.0),
                (10.0, 5.0),
                (-8.0, 5.0),
                (-10.0, 5.0),
                (-10.0, -3.0),
            ])],
        ),
    ];
    let tol = Tol::witness();
    let places = stacked_at(&[0.0, 10.0]);
    for (name, poorer, richer, advised) in cases {
        let Err(LoftError::Skin(SkinError::SectionShapeMismatch {
            section: 1,
            mismatch: SectionMismatch::Vertices { this: b, .. },
        })) = loft_body::<f64>(&[poorer.clone(), richer.clone()], &places, 1, tol)
        else {
            panic!("{name}: the vertex counts refuse")
        };
        let vertices = |s: &Section| s[0].vertices().to_vec();
        assert_eq!(
            vertices(&advised).len(),
            b.vertices,
            "{name}: the count the refusal asks for"
        );
        let built = loft_body::<f64>(&[advised.clone(), richer.clone()], &places, 1, tol);
        assert!(built.is_ok(), "{name}: {:?}", built.err());
        for (p, q) in vertices(&advised).iter().zip(vertices(&richer)) {
            let turn = (p.x * q.y - p.y * q.x).atan2(p.x * q.x + p.y * q.y).abs();
            assert!(
                turn < core::f64::consts::FRAC_PI_4,
                "{name}: the strut from {p:?} to {q:?} turns {turn} rad"
            );
        }
    }
}

/// A placement short is a refusal about placements, not a section's
/// shape.
#[test]
fn a_missing_placement_is_said_as_one() {
    let sections = vec![vec![rectangle()], vec![rectangle()]];
    match loft_body::<f64>(&sections, &stacked_at(&[0.0]), 1, Tol::witness()) {
        Err(LoftError::Skin(e)) => assert_eq!(
            e.to_string(),
            "the loft was given 2 sections and 1 placement, and each section stands on one of \
             its own. Recourse: give one placement per section"
        ),
        other => panic!("expected a refusal, got {:?}", other.map(|_| ())),
    }
}
