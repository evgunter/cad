//! The sides of two tall blocks up the seam that they share, whose narrow
//! faces lean by what is within the band as far as they run.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};

/// Prisms 20 tall over `sections`, each a solid of its own.
fn beside_each_other(sections: &[&[(f64, f64)]]) -> Body<f64> {
    let mut body = Body::<f64>::new();
    for section in sections {
        let mut block = Body::<f64>::new();
        prism_ops(
            &mut block,
            section,
            (0.0, 20.0),
            Point3::new,
            FaceGeometry::Certified,
            Tol::witness(),
        );
        describe_as_intersections(&mut block, Tol::witness());
        crate::instance::graft_disjoint(&mut body, &block).unwrap();
    }
    body
}

/// The first of two blocks side by side, its touching side on `x = 0` and
/// 0.5 wide, starting `before` ahead of the seam's foot.
fn first(before: f64) -> [(f64, f64); 4] {
    [(-0.5, -before), (0.0, -before), (0.0, 0.5), (-0.5, 0.5)]
}

/// The second, its side leaning by `lean` into the first at its far end.
fn second(lean: f64) -> [(f64, f64); 4] {
    [(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (-lean, 0.5)]
}

/// The two.
fn side_by_side(before: f64, lean: f64) -> Body<f64> {
    beside_each_other(&[&first(before), &second(lean)])
}

/// The line edges of `body` up the seam's foot.
fn up_the_foot(geo: &Geo<f64>) -> Vec<&EdgeGeo<f64>> {
    let near = |p: Point3<f64>| p.x.abs() < 1e-12 && p.y.abs() < 1e-12;
    let edges = geo.edges.iter();
    edges.filter(|e| near(e.p0) && near(e.p1)).collect()
}

/// What tier 3′ finds of the sides of the two blocks' edges up the foot.
fn foot_sides(lean: f64) -> Option<ValidationError> {
    let band = Band::linear(Tol::witness()).unwrap();
    let body = side_by_side(0.0, lean);
    let geo = snapshot(&body);
    let edges = up_the_foot(&geo);
    let [a, b] = edges[..] else {
        panic!("two edges: {}", edges.len())
    };
    ee_overlap_sides(&body, (a, b), (0.0, a.len), band)
}

/// What the second block's edge reads of the first's side that it lies in.
fn side_beside_the_foot(lean: f64) -> TouchSides {
    let band = Band::linear(Tol::witness()).unwrap();
    let body = side_by_side(0.5, lean);
    let geo = snapshot(&body);
    let edges = up_the_foot(&geo);
    let [edge] = edges[..] else {
        panic!("one edge: {}", edges.len())
    };
    let mut faces = geo.faces.iter().filter(|f| {
        let on_side = |p: &Point3<f64>| p.x.abs() < 1e-12;
        f.normal.x > 0.5 && f.boundary.iter().all(|v| on_side(&geo.vmap[v]))
    });
    let side = faces.find(|f| ![edge.f_plus, edge.f_minus].contains(&f.key));
    let p = Point3::new(0.0, 0.0, 10.0);
    edge_in_face_sides(&body, edge, side.unwrap().key, p, band)
}

/// **Two tall blocks whose narrow sides lean within the zero band as far as
/// they run rest on each other**, along the edges they share and where one's
/// edge lies in the other's side. Red where the sides are read by their
/// directions at the seam's length, over which the lean is 40 times as
/// far.
#[test]
fn a_narrow_side_that_leans_within_the_band_rests_up_a_tall_seam() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for lean in [0.0, 0.1, 0.3, 0.5, 0.9] {
        let sides = foot_sides(lean * zero);
        assert_eq!(sides, None, "{lean} zeros");
        let side = side_beside_the_foot(lean * zero);
        assert!(side.is_rest(), "{lean} zeros, in the side: {side:?}");
    }
}

/// **No lean past the zero band rests**: the second block's far corner in the
/// band's gap within the first, and past it. Red where a sheet is read at less
/// than its face runs.
#[test]
fn a_narrow_side_that_leans_past_the_band_is_no_rest() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for lean in [1.5, 3.0, 9.0, 11.0, 20.0, 1e3, 1e5] {
        assert!(foot_sides(lean * zero).is_some(), "{lean} zeros");
        let side = side_beside_the_foot(lean * zero);
        assert!(!side.is_rest(), "{lean} zeros, in the side: {side:?}");
    }
}

/// What tier 3′ finds of the sides up the foot, the first block
/// `widths[0]` wide and the second `widths[1]`, its side leaning into the first
/// by `lean` where the narrower of the two ends.
fn sides_of_widths(widths: [f64; 2], lean: f64, swapped: bool) -> Option<ValidationError> {
    let band = Band::linear(Tol::witness()).unwrap();
    let [w0, w1] = widths;
    let slope = lean / w0.min(w1);
    let first = [(-0.5, 0.0), (0.0, 0.0), (0.0, w0), (-0.5, w0)];
    let second = [(0.0, 0.0), (0.5, 0.0), (0.5, w1), (-slope * w1, w1)];
    let mut sections: [&[(f64, f64)]; 2] = [&first, &second];
    if swapped {
        sections.reverse();
    }
    let body = beside_each_other(&sections);
    let geo = snapshot(&body);
    let edges = up_the_foot(&geo);
    let [a, b] = edges[..] else {
        panic!("two edges: {}", edges.len())
    };
    ee_overlap_sides(&body, (a, b), (0.0, a.len), band)
}

/// **A narrow side beside a wide one is weighed where both run**: a lean within
/// the zero band at the narrower's end rests, however far past the band the
/// wide side leans beyond it, and a lean past the band there never rests. Red
/// where the sides are weighed over one block's side alone.
#[test]
fn a_narrow_side_beside_a_wide_one_is_weighed_where_both_run() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for widths in [[0.5, 4.0], [4.0, 0.5], [0.5, 40.0], [40.0, 0.5]] {
        for swapped in [false, true] {
            for lean in [0.0, 0.3, 0.9, -0.3, -0.9] {
                let sides = sides_of_widths(widths, lean * zero, swapped);
                assert_eq!(sides, None, "{widths:?} {lean} zeros, {swapped}");
            }
            for lean in [1.5, 3.0, 9.0, 11.0, 100.0, 1e4] {
                let sides = sides_of_widths(widths, lean * zero, swapped);
                assert!(sides.is_some(), "{widths:?} {lean} zeros, {swapped}");
            }
        }
    }
}

/// What tier 3′ finds of the sides up the seam of two blocks whose sides are
/// each two strips of one plane that meet there, 0.02 wide and `long`, the
/// second's side turned about the seam so that its long strip is `over` into the
/// first at its end. `down` runs each block's edges the other way.
fn strips_side_by_side(long: f64, over: f64, down: [bool; 2]) -> Option<ValidationError> {
    let band = Band::linear(Tol::witness()).unwrap();
    let slope = over / long;
    let first = [
        (-0.5, -0.02),
        (0.0, -0.02),
        (0.0, 0.0),
        (0.0, long),
        (-0.5, long),
    ];
    let second = [
        (0.02 * slope, -0.02),
        (0.5, -0.02),
        (0.5, long),
        (-over, long),
        (0.0, 0.0),
    ];
    let mut body = Body::<f64>::new();
    for (section, down) in [(first, down[0]), (second, down[1])] {
        let turned = |x: f64, y: f64, z: f64| {
            if down {
                Point3::new(x, -y, 20.0 - z)
            } else {
                Point3::new(x, y, z)
            }
        };
        let section = section.map(|(x, y)| (x, if down { -y } else { y }));
        let mut section = section.to_vec();
        if down {
            section.reverse();
        }
        let mut block = Body::<f64>::new();
        prism_ops(
            &mut block,
            &section,
            (0.0, 20.0),
            turned,
            FaceGeometry::Certified,
            Tol::witness(),
        );
        describe_as_intersections(&mut block, Tol::witness());
        crate::instance::graft_disjoint(&mut body, &block).unwrap();
    }
    let geo = snapshot(&body);
    let edges = up_the_foot(&geo);
    let [a, b] = edges[..] else {
        panic!("two edges: {}", edges.len())
    };
    ee_overlap_sides(&body, (a, b), (0.0, a.len), band)
}

/// **Two sides split into strips of one plane at the seam are weighed on both
/// strips**: an overlap past the band at the end of the long ones never rests,
/// whichever way the seam's edges run, though over the short ones the same turn
/// is within it. Red where a direction is weighed against one strip of the two.
#[test]
fn an_overlap_past_a_long_strip_beside_a_short_one_never_rests() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for down in [[false, false], [true, false], [false, true], [true, true]] {
        for long in [2.0, 0.5] {
            for over in [12.0, 40.0, 90.0, 1e4] {
                let sides = strips_side_by_side(long, over * zero, down);
                assert!(sides.is_some(), "{over} zeros over {long}, {down:?}");
            }
            for over in [0.0, 0.9] {
                let sides = strips_side_by_side(long, over * zero, down);
                assert_eq!(sides, None, "{over} zeros over {long}, {down:?}");
            }
        }
    }
}

/// **The sides at a seam answer for the materials beside it, and for nothing
/// else of the two solids**: the second block's sides rest at the foot, and an arm
/// of it that comes over the first's end and down into it is found by the
/// arm's own pairs. Red where the foot's rest answers for the two solids.
#[test]
fn an_arm_that_reaches_round_the_wall_is_found_by_its_own_pairs() {
    let band = Band::linear(Tol::witness()).unwrap();
    let arm = [
        (0.0, 0.0),
        (0.5, 0.0),
        (0.5, 0.8),
        (-0.3, 0.8),
        (-0.3, 0.25),
        (-0.1, 0.25),
        (-0.1, 0.6),
        (-0.9 * band.zero(), 0.6),
    ];
    let body = beside_each_other(&[&first(0.0), &arm]);
    let (sides, crossing) = foot_and_census(&body);
    assert_eq!(sides, None, "the foot rests");
    assert!(crossing, "the arm is in the first block");
}

/// **A third solid through the same place is found by its own pairs**, the
/// two that rest at the foot resting there still.
#[test]
fn a_third_solid_through_the_seam_is_found_by_its_own_pairs() {
    let band = Band::linear(Tol::witness()).unwrap();
    let third = [(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)];
    let body = beside_each_other(&[&first(0.0), &second(0.9 * band.zero()), &third]);
    let (sides, crossing) = foot_and_census(&body);
    assert_eq!(sides, None, "the foot rests");
    assert!(crossing, "the third is in both");
}

/// What tier 3′ finds of the sides up the foot, and whether the census finds
/// two of the solids' ends on one plane with their material on one side of it.
fn foot_and_census(body: &Body<f64>) -> (Option<ValidationError>, bool) {
    let band = Band::linear(Tol::witness()).unwrap();
    let geo = snapshot(body);
    let edges = up_the_foot(&geo);
    let [a, b] = edges[..] else {
        panic!("two edges: {}", edges.len())
    };
    let sides = ee_overlap_sides(body, (a, b), (0.0, a.len), band);
    let said = crate::validate_pseudomanifold(body, &ContactRecords::default(), Tol::witness());
    let crossing = said
        .unwrap_err()
        .iter()
        .any(|e| matches!(e, ValidationError::SameSideInterference { .. }));
    (sides, crossing)
}
