//! Rows of the lever that a line's wedges are read at ([`sheet_reach`]): how
//! far a planar face runs from the line, and not how long the line is.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// Two plates with outlines `first` and `second` in `(y, z)`, 0.5 thick, on
/// the two sides of `x = 0`; the second leans into the first by `lean` zeros
/// of the band per unit of `y`, and is made ahead of it where `swapped`.
fn plates(first: &[(f64, f64)], second: &[(f64, f64)], lean: f64, swapped: bool) -> Body<f64> {
    let slope = lean * band().zero();
    let mut body = Body::<f64>::new();
    let mut sides = [(first, (-0.5, 0.0), 0.0), (second, (0.0, 0.5), slope)];
    if swapped {
        sides.reverse();
    }
    for (outline, xs, slope) in sides {
        let mut plate = Body::<f64>::new();
        prism_ops(
            &mut plate,
            outline,
            xs,
            |y, z, x| Point3::new(x - slope * y, y, z),
            FaceGeometry::Certified,
            Tol::witness(),
        );
        describe_as_intersections(&mut plate, Tol::witness());
        crate::instance::graft_disjoint(&mut body, &plate).unwrap();
    }
    body
}

/// The outline from `before` ahead of the seam to `run` past it, `height` up.
fn upright(before: f64, run: f64, height: f64) -> Vec<(f64, f64)> {
    vec![(-before, 0.0), (run, 0.0), (run, height), (-before, height)]
}

/// The line edges of `body` up the seam, `x = y = 0`.
fn up_the_seam(geo: &Geo<f64>) -> Vec<&EdgeGeo<f64>> {
    let on = |p: Point3<f64>| p.x.abs() < 1e-12 && p.y.abs() < 1e-12;
    let edges = geo.edges.iter();
    edges.filter(|e| on(e.p0) && on(e.p1)).collect()
}

/// What a line reading says of two materials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Says {
    Rest,
    Crossing,
    InBand,
}

/// Pass 5's reading of the two plates' edges up the seam.
fn edges_say(body: &Body<f64>) -> Says {
    let geo = snapshot(body);
    let edges = up_the_seam(&geo);
    let [a, b] = edges[..] else {
        panic!("two edges: {}", edges.len())
    };
    match ee_overlap_sides(body, (a, b), ee_overlap_span(a, b), band()) {
        None => Says::Rest,
        Some(ValidationError::CoincidentWedgesOverlap { .. }) => Says::Crossing,
        Some(ValidationError::CoincidentWedgesOverlapUndecided { .. }) => Says::InBand,
        Some(other) => panic!("no reading of two wedges: {other:?}"),
    }
}

/// Pass 4's reading of the second plate's edge up the seam, inside the first
/// plate's side.
fn edge_in_side_says(body: &Body<f64>) -> Says {
    let geo = snapshot(body);
    let edges = up_the_seam(&geo);
    let [edge] = edges[..] else {
        panic!("one edge: {}", edges.len())
    };
    let mut faces = geo.faces.iter().filter(|f| {
        let on_side = |p: &Point3<f64>| p.x.abs() < 1e-12;
        f.normal.x > 0.5 && f.boundary.iter().all(|v| on_side(&geo.vmap[v]))
    });
    let side = faces.find(|f| ![edge.f_plus, edge.f_minus].contains(&f.key));
    let p = edge.p0 + edge.dir.get() * (edge.len / 2.0);
    match edge_in_face_sides(body, edge, side.unwrap().key, p, band()) {
        TouchSides::Rest(_) => Says::Rest,
        TouchSides::Crossing => Says::Crossing,
        TouchSides::Unread(TouchUnread::InBand) => Says::InBand,
        unread => panic!("no reading of a wedge in a face: {unread:?}"),
    }
}

/// **Two plates side by side are read by how deep one leans into the other
/// over the run they share**, the narrower one's, on a tall seam and on a
/// short one, by pass 5 on an edge of both and by pass 4 inside a side. A gap
/// between them is a rest however wide, in the band's reach too. Red where the
/// angle is weighed over the seam, or over the wider plate's run, or where an
/// undecided gap refuses.
#[test]
fn a_lean_is_weighed_over_the_narrower_faces_run() {
    for (height, runs) in [
        (20.0, [0.5, 0.5]),
        (20.0, [0.5, 5.0]),
        (20.0, [5.0, 0.5]),
        (1.0, [1e-3, 1e-3]),
        (1.0, [1.5, 1.0]),
        (1.0, [1.0, 1.5]),
        (0.02, [2.0, 2.0]),
        (0.02, [0.02, 2.0]),
        (0.02, [2.0, 0.02]),
    ] {
        let [first, second] = runs;
        let run = f64::min(first, second);
        for (deep, says) in [
            (-1e3, Says::Rest),
            (-11.0, Says::Rest),
            (-9.6, Says::Rest),
            (-5.0, Says::Rest),
            (-1.2, Says::Rest),
            (-0.9, Says::Rest),
            (0.0, Says::Rest),
            (0.1, Says::Rest),
            (0.24, Says::Rest),
            (0.9, Says::Rest),
            (1.5, Says::InBand),
            (9.0, Says::InBand),
            (11.0, Says::Crossing),
            (1e3, Says::Crossing),
        ] {
            for swapped in [false, true] {
                let pose = format!("{height} tall, {runs:?} wide, {deep} deep, {swapped}");
                let leaning = upright(0.0, second, height);
                let edges = plates(&upright(0.0, first, height), &leaning, deep / run, swapped);
                assert_eq!(edges_say(&edges), says, "{pose}, on an edge");
                let side = upright(run, first, height);
                let inside = plates(&side, &leaning, deep / run, swapped);
                assert_eq!(edge_in_side_says(&inside), says, "{pose}, in a side");
            }
        }
    }
}

/// An L-plate up the seam, 1 tall: 0.02 wide but for an arm 1 long and 0.02
/// tall, at the seam's foot or at its top.
fn ell(arm_at_the_foot: bool) -> Vec<(f64, f64)> {
    let w = 0.02;
    if arm_at_the_foot {
        vec![
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, w),
            (w, w),
            (w, 1.0),
            (0.0, 1.0),
        ]
    } else {
        vec![
            (0.0, 0.0),
            (w, 0.0),
            (w, 1.0 - w),
            (1.0, 1.0 - w),
            (1.0, 1.0),
            (0.0, 1.0),
        ]
    }
}

/// **Two L-plates whose arms lie on each other are read as deep as the arms
/// run**: 12 zeros at the arms' ends is a crossing, though the plates are
/// 0.24 deep beside the rest of the seam.
#[test]
fn two_l_plates_with_their_arms_together_cross_at_the_arms_ends() {
    let foot = ell(true);
    for (deep, says) in [(0.9, Says::Rest), (12.0, Says::Crossing)] {
        assert_eq!(
            edges_say(&plates(&foot, &foot, deep, false)),
            says,
            "{deep} zeros"
        );
    }
}

/// **A face's run is read whole, and not beside the part of the seam where
/// the other runs too.** With the arms at the seam's two ends the plates lie
/// on each other over 0.02 alone, 0.24 zeros deep there, and are read as
/// crossing at the arms' run
/// (`work/honeone/a-line-wedge-weighs-a-face-beyond-the-part-beside-the-span.md`).
#[test]
fn two_l_plates_with_their_arms_apart_are_read_at_the_arms_run() {
    let body = plates(&ell(true), &ell(false), 12.0, false);
    assert_eq!(edges_say(&body), Says::Crossing);
}
