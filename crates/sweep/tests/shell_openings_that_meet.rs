//! **Openings of faces that share an edge**: no wall stands along the edge,
//! and it is gone from the opened body.
//!
//! Each volume is the drawing's less its hollow's, and the hollow is the
//! drawing with every kept wall moved in by the thickness, and no opened one,
//! added up here by hand. Millimetres throughout.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Interval, Point2, Real, Tol};
use sweep::Revolution;
use sweep::blend::{chamfer_edges, fillet_edges};
use sweep::test_support::{finished, prism, revolved_about_y};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, Opening, OpeningMode, ShellError};

use crate::shell_openings_beside_risen_walls::{
    bar, block, bulged, face, less, open, opens, opens_in, rod, with,
};

/// Every choice of `count` of `0..n`.
fn choices(n: usize, count: u32) -> Vec<Vec<usize>> {
    let all = 0_u32..1 << n;
    all.filter(|bits| bits.count_ones() == count)
        .map(|bits| (0..n).filter(|&i| bits >> i & 1 == 1).collect())
        .collect()
}

/// **A box opens at any two, three or four of its faces that leave its walls
/// in one piece**, and a kept wall takes its thickness off the hollow. Where
/// four go round it, the two that are left stand apart.
#[test]
fn a_box_opens_at_any_of_its_faces() {
    let (size, t) = ([60.0, 40.0, 30.0], 2.0);
    let body = block((0.0, size[0]), (0.0, size[1]), (0.0, size[2]));
    // The faces low and high along x, then y, then z.
    let faces: [FaceKey; 6] = core::array::from_fn(|k| {
        let mut at = size.map(|s| s / 2.0);
        at[k / 2] = if k % 2 == 0 { 0.0 } else { size[k / 2] };
        let axis = core::array::from_fn(|i| if i == k / 2 { 1.0 } else { 0.0 });
        face(&body, at, axis)
    });
    for count in 2..=4 {
        for (turn, set) in choices(6, count).into_iter().enumerate() {
            let mut list: Vec<FaceKey> = set.iter().map(|&k| faces[k]).collect();
            // The order says which rim is cut first.
            list.rotate_left(turn % set.len());
            let kept = |axis: usize| 2 - set.iter().filter(|&&k| k / 2 == axis).count();
            let apart = count == 4 && (0..3).any(|axis| kept(axis) == 2);
            if apart {
                let refused = open(&body, &list, t).expect_err("two plates");
                assert!(
                    matches!(
                        refused,
                        ShellError::OpenFacesDisconnect { components: 2, .. }
                    ),
                    "{set:?}: {refused}"
                );
                continue;
            }
            let hollow: f64 = (0..3).map(|i| size[i] - t * kept(i) as f64).product();
            let want = size.iter().product::<f64>() - hollow;
            opens(&format!("the box at {set:?}"), &body, &list, t, want);
        }
    }
}

/// The outline with side `k`, from its corner `k` to the next, moved in by `t`
/// where it is not in `opened`: its area, and that of the drawing.
fn areas(outline: &[(f64, f64)], opened: &[usize], t: f64) -> (f64, f64) {
    let n = outline.len();
    let lines: Vec<(f64, f64, f64)> = (0..n)
        .map(|k| {
            let (a, b) = (outline[k], outline[(k + 1) % n]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let long = dx.hypot(dy);
            let (x, y) = (dy / long, -dx / long);
            let into = if opened.contains(&k) { 0.0 } else { t };
            (x, y, x * a.0 + y * a.1 - into)
        })
        .collect();
    let moved: Vec<(f64, f64)> = (0..n)
        .map(|k| {
            let (a, b) = (lines[(k + n - 1) % n], lines[k]);
            let det = a.0 * b.1 - a.1 * b.0;
            ((a.2 * b.1 - b.2 * a.1) / det, (a.0 * b.2 - b.0 * a.2) / det)
        })
        .collect();
    let area = |of: &[(f64, f64)]| {
        let twice = (0..n).map(|k| {
            let (a, b) = (of[k], of[(k + 1) % n]);
            a.0 * b.1 - a.1 * b.0
        });
        twice.sum::<f64>() / 2.0
    };
    (area(outline), area(&moved))
}

/// **Beside a re-entrant corner the hollow goes on past the edge's end**: the
/// wall that rises there ends beside the opened side, and the rim of the end of
/// the bar goes round that end. An L and a wedge with a notch, opened at sides
/// and ends in each order, a side and one end, a side and both, two sides.
#[test]
fn a_bar_with_a_re_entrant_corner_opens_at_a_side_and_an_end() {
    const L: [(f64, f64); 6] = [
        (0.0, 0.0),
        (40.0, 0.0),
        (40.0, 15.0),
        (15.0, 15.0),
        (15.0, 40.0),
        (0.0, 40.0),
    ];
    const NOTCHED: [(f64, f64); 5] = [
        (0.0, 0.0),
        (50.0, 4.0),
        (47.0, 31.0),
        (24.0, 17.0),
        (-3.0, 29.0),
    ];
    let (high, t) = (25.0, 2.0);
    let read = |what: &str, outline: &[(f64, f64)], sets: &[(&[usize], usize)]| {
        let body = bar(outline, (0.0, high));
        let n = outline.len();
        let ends: Vec<FaceKey> = [0.0, high]
            .map(|z| face(&body, [5.0, 5.0, z], [0.0, 0.0, 1.0]))
            .to_vec();
        let side = |k: usize| {
            let (a, b) = (outline[k], outline[(k + 1) % n]);
            let long = (b.0 - a.0).hypot(b.1 - a.1);
            let at = [(a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, high / 2.0];
            face(&body, at, [(b.1 - a.1) / long, (a.0 - b.0) / long, 0.0])
        };
        for &(sides, caps) in sets {
            let (whole, moved) = areas(outline, sides, t);
            let want = whole * high - moved * (high - t * (2 - caps) as f64);
            let mut list: Vec<FaceKey> = sides.iter().map(|&k| side(k)).collect();
            list.extend(&ends[..caps]);
            for order in 0..2 {
                let what = format!("{what} at sides {sides:?} and {caps} ends, order {order}");
                opens(&what, &body, &list, t, want);
                list.reverse();
            }
        }
    };
    let sets: [(&[usize], usize); 8] = [
        (&[3], 1),
        (&[2], 1),
        (&[3], 2),
        (&[2, 3], 0),
        (&[3, 4], 0),
        (&[2, 3], 1),
        (&[3, 4], 2),
        (&[4, 5], 1),
    ];
    read("the L", &L, &sets);
    let sets: [(&[usize], usize); 4] = [(&[2], 1), (&[2, 3], 1), (&[1, 2], 2), (&[0, 4], 1)];
    read("the notched bar", &NOTCHED, &sets);
}

/// Beside round walls: half a bar opened at its flat side and an end, a quarter
/// at its two flat sides, and a ball's quarter at the two flats that meet on
/// its axis.
#[test]
fn round_walls_stand_round_openings_that_meet() {
    let (r, high, t) = (20.0_f64, 25.0, 2.0);
    let half = bulged(&[(-r, 0.0, 0.0), (r, 0.0, 1.0)], (0.0, high));
    let flat = face(&half, [0.0, 0.0, 10.0], [0.0, 1.0, 0.0]);
    let end = face(&half, [0.0, 5.0, high], [0.0, 0.0, 1.0]);
    let want = PI / 2.0 * (r * r * high - (r - t).powi(2) * (high - t));
    opens("half a bar", &half, &[flat, end], t, want);

    let quarter = [(0.0, 0.0, 0.0), (r, 0.0, (PI / 8.0).tan()), (0.0, r, 0.0)];
    let quarter = bulged(&quarter, (0.0, high));
    let flats = [
        face(&quarter, [5.0, 0.0, 10.0], [0.0, 1.0, 0.0]),
        face(&quarter, [0.0, 5.0, 10.0], [1.0, 0.0, 0.0]),
    ];
    let want = PI / 4.0 * (r * r * high - (r - t).powi(2) * (high - 2.0 * t));
    opens("a quarter of a bar", &quarter, &flats, t, want);

    let tol = Tol::witness();
    let arc = vec![
        (Point2::new(0.0, -r * 1e-3), 1.0),
        (Point2::new(0.0, r * 1e-3), 0.0),
    ];
    let ball = revolved_about_y(arc, Revolution::Partial(PI / 2.0), tol);
    let ball = finished("a quarter of a ball", ball, tol);
    let flat = |&f: &FaceKey| matches!(ball.face_surface(f), Ok(geom::Surface::Plane { .. }));
    let flats: Vec<FaceKey> = ball.faces().map(|(f, _)| f).filter(flat).collect();
    assert_eq!(flats.len(), 2);
    let want = PI / 3.0 * (r.powi(3) - (r - t).powi(3));
    opens("a quarter of a ball", &ball, &flats, t, want);
}

/// The box of 60 x 40 x 30, and its upright edge at the origin.
fn box_and_edge() -> (AtRestBody<f64>, EdgeKey) {
    let body = block((0.0, 60.0), (0.0, 40.0), (0.0, 30.0));
    let on_the_axis = |&edge: &EdgeKey| {
        let curve = body.edge(edge).unwrap().certified().unwrap();
        let ends = <[f64; 2]>::from(curve.params()).map(|t| curve.carrier().eval(t));
        ends.iter().all(|p| p.x.hypot(p.y) < 1e-9)
    };
    let edge = body.edges().map(|(edge, _)| edge).find(on_the_axis);
    let edge = edge.expect("an upright edge at the origin");
    (body, edge)
}

/// **A box with an edge rounded opens at two faces that meet**: its top and the
/// side across from the round, and its top and the side behind. The hollow's
/// round is the wall's thickness smaller.
#[test]
fn a_rounded_box_opens_at_its_top_and_a_side() {
    let tol = Tol::witness();
    let (sharp, edge) = box_and_edge();
    let round = fillet_edges(&sharp, &[edge], 5e-3, tol).expect("the edge rounds");
    let body = finished("the rounded box", Body::clone(&round.body), tol);
    let t = 2.0;
    let gone = |r: f64| (1.0 - PI / 4.0) * r * r;
    let whole = (60.0 * 40.0 - gone(5.0)) * 30.0;
    let top = face(&body, [30.0, 20.0, 30.0], [0.0, 0.0, 1.0]);
    let across = face(&body, [60.0, 20.0, 15.0], [1.0, 0.0, 0.0]);
    let behind = face(&body, [30.0, 40.0, 15.0], [0.0, 1.0, 0.0]);
    for (what, side, flat) in [
        ("the side across", across, 58.0 * 36.0),
        ("the side behind", behind, 56.0 * 38.0),
    ] {
        let want = whole - (flat - gone(5.0 - t)) * (30.0 - t);
        opens(what, &body, &[top, side], t, want);
        opens(what, &body, &[side, top], t, want);
    }
}

/// **An opened chamfer that the wall beside it passes whole refuses**, the
/// front beside it opened too, and one wider than the wall opens. With both its
/// neighbours opened no wall passes it, and any width opens.
#[test]
fn a_chamfer_opens_with_the_front_where_it_is_wider_than_the_wall() {
    let (tol, t) = (Tol::witness(), 2.0);
    let (sharp, edge) = box_and_edge();
    let built = |c: f64| {
        let cut = chamfer_edges(&sharp, &[edge], c * 1e-3, tol).expect("the edge is cut");
        let body = finished("the chamfered box", Body::clone(&cut.body), tol);
        let half = core::f64::consts::FRAC_1_SQRT_2;
        let faces = [
            face(&body, [c / 2.0, c / 2.0, 15.0], [half, half, 0.0]),
            face(&body, [30.0, 0.0, 15.0], [0.0, 1.0, 0.0]),
            face(&body, [0.0, 20.0, 15.0], [1.0, 0.0, 0.0]),
        ];
        (body, faces, (60.0 * 40.0 - c * c / 2.0) * 30.0)
    };
    for c in [1.0, 1.9] {
        let (body, [chamfer, front, _], _) = built(c);
        for list in [[chamfer, front], [front, chamfer]] {
            let refused = open(&body, &list, t).expect_err("a wall passes the chamfer");
            assert!(
                matches!(refused, ShellError::Face { face, .. } if face == chamfer)
                    && refused.to_string().contains("no width"),
                "{c}: {refused}"
            );
        }
    }
    for c in [1.0, 2.1, 3.0, 5.0] {
        let (body, [chamfer, front, left], whole) = built(c);
        // The hollow in plan, its corner cut by the chamfer's own line.
        let both = 58.0 * 38.0 - c * c / 2.0;
        opens(
            "with both",
            &body,
            &[chamfer, front, left],
            t,
            whole - both * 26.0,
        );
        if c > t {
            let one = 56.0 * 38.0 - (c - t).powi(2) / 2.0;
            opens(
                "with the front",
                &body,
                &[front, chamfer],
                t,
                whole - one * 26.0,
            );
        }
    }
}

/// A plate with a boss nearer to its low edge than the wall is thick, opened at
/// its top and at the side across: the wall round the boss ends in part under
/// the plate's own. At exactly a wall's thickness the two touch, and the
/// refusal says that.
#[test]
fn a_top_round_a_boss_opens_with_a_side() {
    let built = |d: f64| {
        let plate = block((0.0, 40.0), (0.0, 40.0), (0.0, 10.0));
        let body = with(&plate, &rod((5.0 + d, 20.0), 5.0, (5.0, 25.0)));
        let faces = [
            face(&body, [38.0, 38.0, 10.0], [0.0, 0.0, 1.0]),
            face(&body, [40.0, 20.0, 5.0], [1.0, 0.0, 0.0]),
        ];
        (body, faces)
    };
    for (d, t) in [(0.4, 2.0), (0.98, 1.0)] {
        let (body, mut faces) = built(d);
        let boss = |r: f64, high: f64| PI * r * r * high;
        let hollow = (40.0 - t) * (40.0 - 2.0 * t) * (10.0 - t) + boss(5.0 - t, 15.0 - t);
        let want = 16_000.0 + boss(5.0, 15.0) - hollow;
        opens(&format!("a boss {d} in"), &body, &faces, t, want);
        faces.reverse();
        opens(&format!("a boss {d} in, reversed"), &body, &faces, t, want);
    }
    let (body, faces) = built(1.0);
    let refused = open(&body, &faces, 1.0).expect_err("a touch");
    assert!(
        matches!(refused, ShellError::OpeningTouched { thicker: true, .. }),
        "{refused}"
    );
}

/// A void opened at two sides that meet: the walls of the void and of the solid
/// round it are two solids.
#[test]
fn a_void_opens_at_two_sides_that_meet() {
    let t = 1.0;
    let whole = block((0.0, 60.0), (0.0, 60.0), (0.0, 60.0));
    let body = less(&whole, &block((20.0, 40.0), (15.0, 45.0), (20.0, 40.0)));
    let sides = [
        face(&body, [20.0, 30.0, 30.0], [1.0, 0.0, 0.0]),
        face(&body, [30.0, 30.0, 40.0], [0.0, 0.0, 1.0]),
    ];
    let solid = 60_f64.powi(3) - 58_f64.powi(3);
    let round = 21.0 * 32.0 * 21.0 - 20.0 * 30.0 * 20.0;
    opens_in("the void", &body, &sides, t, (solid + round, 3));
}

/// **A curved solid that is opened so is asked whether its walls cross**: a
/// round void 1 mm from the round wall leaves no room for two of 1 mm.
#[test]
fn a_round_void_too_near_a_round_wall_refuses() {
    let half = bulged(&[(-20.0, 0.0, 0.0), (20.0, 0.0, 1.0)], (0.0, 25.0));
    let body = less(&half, &rod((0.0, 12.0), 7.0, (6.0, 19.0)));
    let faces = [
        face(&body, [0.0, 0.0, 3.0], [0.0, 1.0, 0.0]),
        face(&body, [0.0, 2.0, 25.0], [0.0, 0.0, 1.0]),
    ];
    let refused = open(&body, &faces, 1.0).expect_err("no room");
    assert!(
        matches!(refused, ShellError::CavityCrosses { .. }),
        "{refused}"
    );
    open(&body, &faces, 0.4).expect("room for two walls");
}

/// **An edge that goes all the way round between two opened faces refuses by
/// name**: a bar's end and its round side, in each order.
#[test]
fn an_end_and_the_round_side_of_a_bar_refuse() {
    let body = rod((0.0, 0.0), 10.0, (0.0, 20.0));
    let end = face(&body, [0.0, 0.0, 20.0], [0.0, 0.0, 1.0]);
    let sides: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
    let round = |&f: &FaceKey| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. }));
    let mut list: Vec<FaceKey> = sides.into_iter().filter(round).collect();
    list.push(end);
    for _ in 0..2 {
        let refused = open(&body, &list, 1.0).expect_err("not built");
        assert!(
            matches!(refused, ShellError::OpenFaceRimNotExpressible { .. })
                && refused.to_string().contains("all the way round"),
            "{refused}"
        );
        list.reverse();
    }
}

/// The same over a box of numbers: half a bar at its flat side and an end.
#[test]
fn openings_that_meet_are_certified_over_a_box() {
    let tol = Tol::witness();
    let at = |x: f64, y: f64| Point2::new(Interval::from_f64(x), Interval::from_f64(y));
    let outline = vec![
        (at(-0.02, 0.0), Interval::zero()),
        (at(0.02, 0.0), Interval::one()),
    ];
    let half = prism(outline, Interval::from_f64(0.025), tol);
    let body: AtRestBody<Interval> = finished("half a bar", half, tol);
    let flat = |&f: &FaceKey| matches!(body.face_surface(f), Ok(geom::Surface::Plane { .. }));
    let flats: Vec<FaceKey> = body.faces().map(|(f, _)| f).filter(flat).collect();
    let mut opened = 0;
    for pair in choices(flats.len(), 2) {
        let list: Vec<FaceKey> = pair.iter().map(|&k| flats[k]).collect();
        let opening = Opening::of_list(list, OpeningMode::Flat).unwrap();
        let one = geom_core::WorkAllowance::ONE;
        match topo::shell_open(&body, Interval::from_f64(0.002), &opening, tol, one) {
            Ok(made) => {
                assert_eq!(topo::validate_geometric(&made.body, tol), Ok(()));
                opened += 1;
            }
            // The two ends share no edge, and leave the walls in one piece.
            Err(refused) => panic!("{pair:?}: {refused}"),
        }
    }
    assert_eq!(opened, 3);
}
