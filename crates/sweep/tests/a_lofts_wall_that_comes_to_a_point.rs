//! **A loft whose wall comes to a point is embedded**: a strut each from two
//! corners of one section to one corner of the next, so the wall between them
//! narrows to nothing there. The strut and that point are the corner that the
//! embedding question reads under the strut's graph (`topo::injective`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use sweep::test_support::{loft_body_construction, vertex_struts};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};

type Corners = Vec<(f64, f64)>;

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];

/// The question asked of the loft through `sections`, a unit apart up an axis
/// that leans by `lean`, each corner of it going to the one that `ends` names
/// at that section.
fn asked<T: topo::AtRestPolicy + Decide + Bounds + CertifiedBounds>(
    sections: &[Corners],
    ends: &[&[usize]],
    v_degree: usize,
    lean: f64,
) -> Embedding {
    let tol = Tol::witness();
    let at = T::from_f64;
    let (sin, cos) = lean.sin_cos();
    let outlines: Vec<_> = sections
        .iter()
        .map(|s| {
            vec![ProfileLoop::polygon(
                s.iter().map(|&(x, y)| Point2::new(at(x), at(y))),
            )]
        })
        .collect();
    let places: Vec<_> = (0..sections.len())
        .map(|k| {
            let up = k as f64;
            let (axis, across) = (
                Vec3::new(at(sin), at(0.0), at(cos)),
                Vec3::new(at(cos), at(0.0), at(-sin)),
            );
            let origin = Point3::new(at(up * sin), at(0.0), at(up * cos));
            SketchPlane::from_frame(geom_core::RigidMotion::squared(origin, axis, across))
        })
        .collect();
    let ends: Vec<(usize, &[usize])> = sections.iter().map(Vec::len).zip(ends.to_vec()).collect();
    let struts = vertex_struts(&[&ends]);
    let loft = loft_body_construction::<T>(&outlines, &places, &struts, v_degree, tol)
        .unwrap_or_else(|e| panic!("it builds: {e}"));
    embedded(
        &topo::geometric(&loft.body, tol).unwrap(),
        loft.body.faces().map(|(face, _)| face).collect(),
        Band::linear(tol).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    )
    .verdict
}

/// Embedded at `f64`.
fn holds(what: &str, sections: &[Corners], ends: &[&[usize]], v_degree: usize, lean: f64) {
    let got = asked::<f64>(sections, ends, v_degree, lean);
    assert_eq!(got, Embedding::Embedded, "{what}, at f64");
}

/// Embedded at `f64` and at `Interval`, the axis upright.
fn holds_at_both(what: &str, sections: &[Corners], ends: &[&[usize]], v_degree: usize) {
    holds(what, sections, ends, v_degree, 0.0);
    let got = asked::<Interval>(sections, ends, v_degree, 0.0);
    assert_eq!(got, Embedding::Embedded, "{what}, at Interval");
}

/// The triangle over the square, its second corner at `y`, whose first corner
/// the square's first side goes to.
fn triangle(y: f64) -> Corners {
    vec![(0.5, 1.0), (1.5, y), (1.5, 2.0)]
}

/// **A square lofted to a triangle is embedded**: where no seam turns, and where
/// the strut beside the pointed wall does, or turns by too little to be told;
/// and with a pointed wall 4 mm wide at its foot. The untold ones are
/// asked at `f64` alone, since the loft refuses the turn at `Interval`, and the 4 mm
/// one not at ε 1e-6, where the walls either side of the pointed one spend the budget
/// (`work/embedgate/a-cell-beside-a-shared-vertex-is-grown-to-it-between-two-planes-that-share-no-edge-alone.md`).
///
/// Red if the corner at the point is read under a plane alone.
#[test]
fn a_square_lofted_to_a_triangle_is_embedded() {
    let ends: [&[usize]; 2] = [&[0, 1, 2, 3], &[0, 0, 1, 2]];
    for y in [1.5, 1.2, 0.0] {
        let sections = [SQUARE.to_vec(), triangle(y)];
        holds_at_both(&format!("a corner at {y}"), &sections, &ends, 1);
    }
    let by = 50.0 * Band::linear(Tol::witness()).unwrap().zero();
    let narrow = (by < 1e-6).then_some(0.004);
    for wide in [2.0].into_iter().chain(narrow) {
        let mut foot = SQUARE.to_vec();
        foot[1].0 = wide;
        let sections = [foot, triangle(1.0 - by)];
        holds(&format!("untold, {wide} wide"), &sections, &ends, 1, 0.0);
    }
}

/// **So is one leaning in space, one over two slabs, and one with two walls
/// to one point**, which meet at a strut each comes to a point on, and whose
/// neighbours share the point with them alone. The first two are asked at
/// `f64` alone. At `Interval` the leaning one's point is a bracket, and no one
/// collapsed side
/// (`work/embedsmooth/a-lunes-wall-refuses-at-its-tips-at-interval-where-its-pose-rounds.md`);
/// and the other's middle section has a side that turns between the
/// slabs, which is refused there
/// (`work/embedgate/a-loft-whose-inner-sections-side-turns-between-its-slabs-is-refused-at-the-turn.md`).
///
/// Red as the row above.
#[test]
fn other_lofts_with_a_pointed_wall_are_embedded() {
    let ends: [&[usize]; 2] = [&[0, 1, 2, 3], &[0, 0, 1, 2]];
    let sections = [SQUARE.to_vec(), triangle(1.5)];
    holds("leaning", &sections, &ends, 1, 0.7);

    let middle = vec![(0.2, 0.2), (1.8, 0.2), (1.8, 1.8), (0.2, 1.8)];
    let sections = [SQUARE.to_vec(), middle, triangle(1.5)];
    let ends: [&[usize]; 3] = [&[0, 1, 2, 3], &[0, 1, 2, 3], &[0, 0, 1, 2]];
    holds("two slabs", &sections, &ends, 1, 0.0);

    let foot = vec![(0.0, 0.0), (1.0, -0.5), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    let sections = [foot, vec![(1.0, 0.6), (1.5, 1.6), (0.5, 1.6)]];
    let ends: [&[usize]; 2] = [&[0, 1, 2, 3, 4], &[0, 0, 0, 1, 2]];
    holds_at_both("two pointed walls", &sections, &ends, 1);
}
