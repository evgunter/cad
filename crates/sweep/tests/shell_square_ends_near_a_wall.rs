//! **What a square end runs into, and what it leaves**
//! (`topo::OpeningMode::Square`): the walls across from it, a hole or a void
//! near it, the end on the other side of a narrow mouth, and the wall behind a
//! small chamfer. Each is opened a little on the one side of its limit, and
//! refused by name a little on the other. The rows of a mouth that goes all the
//! way round stand here too, and one for each reason there is no square end.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_z, block, finished, prism};
use topo::test_support::meeting::{Pose, posed_box};
use topo::{AtRestBody, Body, EntityId, FaceKey, OpeningMode, ShellError, SquareEndBar};

use crate::common::opened::{
    all_round, facing, open, opens, refuses, rounded, swept, turned, volume,
};

/// How far a wall of `T` at 45° reaches each way.
const T: f64 = 0.2;
const S: f64 = T * FRAC_1_SQRT_2;

fn less(body: &AtRestBody<f64>, tool: &AtRestBody<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let cut = topo::subtract(body, tool, tol).expect("the cut");
    let cut = &cut.body().expect("one body").body;
    finished("the cut body", Body::clone(cut), tol)
}

/// `body` where `pose` puts it.
fn put(body: &Body<f64>, pose: &Pose) -> Body<f64> {
    let from = pose.at([0.0; 3]);
    let [a, b, c] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(|p| pose.at(p) - from);
    let turn = geom_core::Mat3::from_cols(a, b, c);
    let map = geom_core::Affine3::from_parts(turn, from - Point3::origin());
    let to = geom_core::test_support::rigid(&map, Tol::witness());
    topo::transform_rigid(body, &to).expect("moved")
}

/// A bar of `outline` in `(x, y)`, `l` long.
fn bar(outline: &[(f64, f64)], l: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let outline = outline.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
    finished("the bar", prism(outline.collect(), l, tol), tol)
}

/// The area that `outline` goes round, its turn positive.
fn area(outline: &[(f64, f64)]) -> f64 {
    let next = outline.iter().cycle().skip(1);
    let cross = |(a, b): (&(f64, f64), &(f64, f64))| (a.0 * b.1 - a.1 * b.0) / 2.0;
    outline.iter().zip(next).map(cross).sum()
}

fn wearing(body: &AtRestBody<f64>, is: impl Fn(&geom::Surface<f64>) -> bool) -> Vec<FaceKey> {
    let faces = body.faces().map(|(face, _)| face);
    faces
        .filter(|&face| is(body.face_surface(face).unwrap()))
        .collect()
}

fn is_cone(surface: &geom::Surface<f64>) -> bool {
    matches!(surface, geom::Surface::Cone(_))
}

fn is_cylinder(surface: &geom::Surface<f64>) -> bool {
    matches!(surface, geom::Surface::Cylinder { .. })
}

/// `body` refuses to open square at `faces`, and what it says is so: it names
/// faces of the body, and offers to open it flat only where flat opens it.
fn refused(what: &str, body: &AtRestBody<f64>, faces: &[FaceKey], t: f64) -> ShellError<f64> {
    let error = open(body, faces, t, OpeningMode::Square).expect_err(what);
    let said = error.to_string();
    let named = error.site();
    assert!(!named.is_empty(), "{what}: {said}");
    for entity in named {
        let EntityId::Face(face) = entity else {
            panic!("{what}: {entity} in {said}")
        };
        assert!(body.get_face(face).is_some(), "{what}: {said}");
        assert!(said.contains(&entity.to_string()), "{what}: {said}");
    }
    let flat = open(body, faces, t, OpeningMode::Flat).is_ok();
    assert_eq!(said.contains("open it flat"), flat, "{what}: {said}");
    error
}

/// **A ring of a mouth between a rounded rim and a countersink**: the end
/// beside the round stands upright, and the countersink's leans under the
/// mouth, `S` across. They pass each other on a ring narrower than that.
#[test]
fn two_ends_across_a_narrow_mouth_may_not_pass() {
    let (r, h, b, round) = (3.0, 2.0, 1.0, 0.5);
    let bulge = (PI / 8.0).tan();
    for (wide, opens_there) in [(0.12, false), (0.16, true), (0.3, true)] {
        let a = r - round;
        let c = a - wide;
        let body = turned(&[
            (b, 0.0, 0.0),
            (r, 0.0, 0.0),
            (r, h - round, bulge),
            (a, h, 0.0),
            (c, h, 0.0),
            (b, h - (c - b), 0.0),
        ]);
        let mouth = facing(&body, Vec3::unit_y());
        let what = format!("a ring {wide} wide");
        if opens_there {
            let foot = (c + S, h - S);
            let q = round - T;
            let hollow = [
                (b + T, T),
                (r - T, T),
                (r - T, h - round),
                (a, h - round),
                (a, h),
                (c, h),
                foot,
                (b + T, foot.1 - (foot.0 - b - T)),
            ];
            let quarter = 2.0 * PI * (PI / 4.0 * q * q * a + q.powi(3) / 3.0);
            opens(
                &what,
                &body,
                &[mouth],
                T,
                swept(&hollow, 2.0 * PI) + quarter,
            );
        } else {
            let said = refused(&what, &body, &[mouth], T);
            assert!(matches!(said, ShellError::EndCrosses { .. }), "{said}");
        }
    }
}

/// **A mouth that goes all the way round**: a tapered bore, and a straight one
/// countersunk at one of its ends or at both. The end beside the opened wall is
/// square where the mouth narrows and flat where it does not, and no part of
/// the opened face is left at a square one.
#[test]
fn a_bore_opens_at_its_own_wall() {
    let (r, h, b) = (4.0, 2.0, 1.0);
    let (low, high) = (0.5, 1.5);
    // Tapered: outward and up, then the same turned over.
    let taper = [(b, 0.0), (r, 0.0), (r, h), (high, h)];
    let run = (high - b) / h;
    let tapered = [
        (b + run * T, T),
        (r - T, T),
        (r - T, h - T),
        (high, h - T),
        (high, h),
    ];
    let over = |outline: &[(f64, f64)]| -> Vec<(f64, f64)> {
        outline.iter().rev().map(|&(x, y)| (x, h - y)).collect()
    };
    // Countersunk above, and then below as well.
    let sunk = [(b, 0.0), (r, 0.0), (r, h), (b + h - high, h), (b, high)];
    let foot = (b + S, high - S);
    let inner_top = (foot.0 + h - T - foot.1, h - T);
    let sunk_hollow = [
        (b, T),
        (r - T, T),
        (r - T, h - T),
        inner_top,
        foot,
        (b, high),
    ];
    let mirrored = |(x, y): (f64, f64)| (x, h - y);
    let both = [
        (b, low),
        mirrored((b + h - high, h)),
        (r, 0.0),
        (r, h),
        (b + h - high, h),
        (b, high),
    ];
    let both_hollow = [
        (b, low),
        mirrored(foot),
        mirrored(inner_top),
        (r - T, T),
        (r - T, h - T),
        inner_top,
        foot,
        (b, high),
    ];
    let rows: [(&str, Vec<_>, Vec<_>, bool, usize, usize); 4] = [
        ("tapered", taper.to_vec(), tapered.to_vec(), true, 1, 1),
        ("turned over", over(&taper), over(&tapered), true, 1, 1),
        ("one sink", sunk.to_vec(), sunk_hollow.to_vec(), false, 1, 1),
        ("two", both.to_vec(), both_hollow.to_vec(), false, 2, 0),
    ];
    for (what, outline, hollow, cone, ends, parts) in rows {
        let outline: Vec<_> = outline.iter().map(|&(x, y)| (x, y, 0.0)).collect();
        let body = turned(&outline);
        let bores = wearing(&body, |s| {
            if cone {
                is_cone(s)
            } else {
                matches!(s, geom::Surface::Cylinder { radius, .. } if radius.get() < 1.5)
            }
        });
        assert_eq!(bores.len(), 1, "{what}");
        let made = opens(what, &body, &bores, T, swept(&hollow, 2.0 * PI));
        assert_eq!(made.naming.ends.faces.len(), ends, "{what}");
        assert_eq!(made.naming.rims[0].parts.len(), parts, "{what}");
        assert_eq!(made.body.get_face(bores[0]).is_some(), parts > 0, "{what}");
    }
}

/// **A hole and a void that stand near a mouth and clear of its ends** are no
/// bar to them. The hole goes through the floor of a box with rounded uprights,
/// `gap` from the side that is opened, and the void is a ball that comes within
/// `T` of a mouth that runs smoothly into its walls.
#[test]
fn what_stands_clear_of_the_ends_is_no_bar() {
    let tol = Tol::witness();
    let ([w, d, h], r) = ([6.0, 4.0, 2.0], 0.4);
    let sharp = finished("the block", block::<f64>(w, d, h, tol), tol);
    let hole = 0.5;
    let uprights = rounded(&sharp, r, |a, b| (a.z - b.z).abs() > 1.0);
    for gap in [0.25, 0.39] {
        let at = Point2::new(w / 2.0, gap + hole);
        let across = geom_core::Vec2::new(hole, 0.0);
        let rod = prism(vec![(at + across, 1.0), (at - across, 1.0)], 9.0, tol);
        let body = less(&uprights, &finished("the drill", rod, tol));
        let side = facing(&body, -Vec3::unit_y());
        let q = r - T;
        let section = (w - 2.0 * T) * (d - 2.0 * T) - (4.0 - PI) * q * q + (w - 2.0 * r) * T
            - PI * (hole + T).powi(2);
        let what = format!("a hole {gap} from the side");
        opens(&what, &body, &[side], T, section * (h - 2.0 * T));
    }
    let ([w, d, h], ball) = ([6.0, 4.0, 3.0], 0.6);
    let sharp = finished("the block", block::<f64>(w, d, h, tol), tol);
    let whole = rounded(&sharp, r, |_, _| true);
    let at = Vec3::new(w / 2.0, d / 2.0, h - 0.25 - ball);
    let body = less(
        &whole,
        &finished("the ball", ball_poled_z(ball, at, tol), tol),
    );
    let top = facing(&body, Vec3::unit_z());
    let mouth = (w - 2.0 * r) * (d - 2.0 * r) * T;
    let hollow = all_round([w, d, h].map(|x| x - 2.0 * T), r - T) + mouth
        - 4.0 / 3.0 * PI * (ball + T).powi(3);
    let made = open(&body, &[top], T, OpeningMode::Square).expect("the ball is clear of the ends");
    let (got, pad) = volume(&made.body, "the ball");
    let want = volume(&body, "the ball").0 - hollow;
    assert!(
        (got - want).abs() <= 1e-9 * want + pad,
        "{got} against {want}"
    );
    let mesh = mesh::tessellate(&made.body, 1e-3, tol).expect("it meshes");
    assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()));
}

/// **A wall behind a small chamfer at the mouth is left as thick as asked or
/// the opening refuses.** The chamfer's end cuts `T/√2` down and in from the
/// mouth. It leaves the wall behind whole where the chamfer is longer than
/// `T·sin 45°`; it runs through that wall where it is shorter, and past its
/// inner side where it is shorter than `T·tan 22.5°`.
#[test]
fn a_wall_behind_a_small_chamfer_is_never_thinned() {
    let (w, h, l) = (6.0, 3.0, 4.0);
    for leg in [0.03, 0.08, 0.12, 0.4] {
        let body = bar(
            &[(0.0, 0.0), (w, 0.0), (w, h - leg), (w - leg, h), (0.0, h)],
            l,
        );
        let mouth = facing(&body, Vec3::unit_y());
        let wall = facing(&body, Vec3::unit_x());
        let what = format!("a chamfer of {leg}");
        if leg > T / 2.0 {
            let foot = (w - leg - S, h - S);
            let hollow = [
                (T, T),
                (w - T, T),
                (w - T, foot.1 - (w - T - foot.0)),
                foot,
                (w - leg, h),
                (T, h),
            ];
            opens(&what, &body, &[mouth], T, area(&hollow) * (l - 2.0 * T));
            continue;
        }
        match refused(&what, &body, &[mouth], T) {
            ShellError::NoSquareEnd {
                wall: at,
                why: SquareEndBar::Thinned,
                ..
            } if leg == 0.08 => assert_eq!(at, wall),
            ShellError::EndCrosses { other, .. } if leg == 0.03 => assert_eq!(other, wall),
            other => panic!("{what}: {other}"),
        }
    }
}

/// **A wall round something thinner than itself** has no end: the pin's flat
/// top is `T/2` across the middle, and its cone's end comes `S` in from there.
#[test]
fn a_wall_round_a_thin_tip_has_no_square_end() {
    let (r, tip) = (2.0, T / 2.0);
    let body = turned(&[
        (0.0, 0.0, 0.0),
        (r, 0.0, 0.0),
        (tip, r - tip, 0.0),
        (0.0, r - tip, 0.0),
    ]);
    let top = facing(&body, Vec3::unit_y());
    refused("the tip", &body, &[top], T);
    refuses("the tip", &body, &[top], T, SquareEndBar::Round);
}

/// **A bore in two halves countersunk at one end** is a mouth of two faces that
/// goes all the way round, which square does not cut, and flat opens.
#[test]
fn a_countersunk_bore_in_two_halves_has_no_square_end() {
    let tol = Tol::witness();
    let (w, h, b) = (5.0, 2.0, 1.0);
    let slab = posed_box(
        "the slab",
        [(-w, w), (-w, w), (-h, 0.0)],
        &Pose::rest(),
        tol,
    );
    let rod = prism(
        vec![(Point2::new(b, 0.0), 1.0), (Point2::new(-b, 0.0), 1.0)],
        2.0 * h,
        tol,
    );
    let down = Pose::turn("down", [1.0, 0.0, 0.0], 0.0, [0.0, 0.0, -1.5 * h]);
    let rod = put(&rod, &down);
    let bored = less(&slab, &finished("the drill", rod, tol));
    let sink = turned(&[
        (0.0, -0.5 - b, 0.0),
        (1.0 + b + 0.5, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ]);
    let up = Pose::turn("up", [1.0, 0.0, 0.0], FRAC_PI_2, [0.0; 3]);
    let sink = put(&sink, &up);
    let body = less(&bored, &finished("the sink", sink, tol));
    let bore = wearing(&body, is_cylinder);
    assert_eq!(bore.len(), 2);
    refused("the bore", &body, &bore, T);
    refuses("the bore", &body, &bore, T, SquareEndBar::Wraps);
}

/// **An opened face beside another**, along an edge and at a corner alone.
#[test]
fn a_square_end_beside_another_opening_refuses() {
    let (w, h, l, lean) = (6.0, 3.0, 4.0, 0.3);
    let body = bar(&[(0.0, 0.0), (w, 0.0), (w - lean * h, h), (0.0, h)], l);
    let both = [facing(&body, Vec3::unit_y()), facing(&body, Vec3::unit_z())];
    refused("along an edge", &body, &both, T);
    refuses("along an edge", &body, &both, T, SquareEndBar::BesideOpen);
    let tol = Tol::witness();
    let sharp = finished("the block", block::<f64>(w, l, h, tol), tol);
    let body = rounded(&sharp, 0.4, |_, _| true);
    let top = facing(&body, Vec3::unit_z());
    let corners = |face: FaceKey| -> Vec<_> {
        let edges = body.edges().map(|(edge, _)| edge).filter(|&edge| {
            let sides = topo::readback::edge_sides(&body, edge).unwrap().faces();
            sides.0 == face || sides.1 == face
        });
        edges
            .flat_map(|edge| <[_; 2]>::from(body.edge_vertices(edge).unwrap()))
            .collect()
    };
    let near = wearing(&body, |s| matches!(s, geom::Surface::Sphere { .. }))
        .into_iter()
        .find(|&ball| corners(ball).iter().any(|at| corners(top).contains(at)))
        .expect("a corner of the block at its top");
    refused("at a corner", &body, &[top, near], T);
    refuses(
        "at a corner",
        &body,
        &[top, near],
        T,
        SquareEndBar::AtOpenCorner,
    );
}
