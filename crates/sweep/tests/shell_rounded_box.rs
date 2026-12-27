//! **A box with some of its edges rounded, then shelled**: blend, then
//! shell, as a person writes it, closed and open at the sharp top. The rounds
//! put a tangent edge on every flat they meet, and which edges are round
//! decides which corners the offset has to place: a tangent wall that
//! ends at a sharp cap, two rounds that meet on the floor with one
//! normal between them, or one round alone, whose solid is axial.
//!
//! Every volume is the block's less its cavity's, each a closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Interval, Point2, Point3, Real, Tol};
use sweep::blend::fillet_edges;
use sweep::test_support::{block, finished, prism};
use topo::{Body, EdgeKey, FaceKey};

/// The block and its rounds' radius, in metres.
const BLOCK: [f64; 3] = [0.06, 0.04, 0.03];
const ROUND: f64 = 0.004;
/// The wall's thickness: half the round.
const WALL: f64 = 0.002;

/// Which of the block's edges are round.
#[derive(Clone, Copy, Debug)]
enum Rounded {
    VerticalAndBottom,
    Bottom,
    TwoBottomThatMeet,
    ThreeBottom,
    OneBottom,
    OneVertical,
}

impl Rounded {
    fn takes(self, [a, b]: [Point3<f64>; 2]) -> bool {
        let on = |at: [f64; 2]| at.iter().all(|c| c.abs() < 1e-9);
        let bottom = on([a.z, b.z]);
        let vertical = (a.z - b.z).abs() > 1e-9;
        let (front, left) = (on([a.y, b.y]), on([a.x, b.x]));
        let along = (a.x - b.x).abs() < 1e-9;
        match self {
            Self::VerticalAndBottom => vertical || bottom,
            Self::Bottom => bottom,
            Self::TwoBottomThatMeet => bottom && (front || left),
            Self::ThreeBottom => bottom && (front || along),
            Self::OneBottom => bottom && front,
            Self::OneVertical => vertical && front && left,
        }
    }

    /// The volume of the block `[w, d, h]` with these edges rounded at
    /// `r`.
    fn volume(self, [w, d, h]: [f64; 3], r: f64) -> f64 {
        // What a round takes off a metre of a square edge.
        let off = r * r * (1.0 - PI / 4.0);
        // Of the square corner's cube of side `r`: what a ball leaves,
        // and what two rounds that meet at a sharp third edge take.
        let ball = PI / 6.0 * r.powi(3);
        let mitred = 2.0 * r * off - r.powi(3) * (5.0 / 3.0 - PI / 2.0);
        let cube = r.powi(3);
        let along = |l: f64, ends: f64| (l - ends * r) * off;
        w * d * h
            - match self {
                Self::VerticalAndBottom => {
                    2.0 * (along(w, 2.0) + along(d, 2.0))
                        + 4.0 * along(h, 1.0)
                        + 4.0 * (cube - ball)
                }
                Self::Bottom => 2.0 * (along(w, 2.0) + along(d, 2.0)) + 4.0 * mitred,
                Self::TwoBottomThatMeet => along(w, 1.0) + along(d, 1.0) + mitred,
                Self::ThreeBottom => along(w, 2.0) + 2.0 * along(d, 1.0) + 2.0 * mitred,
                Self::OneBottom => along(w, 0.0),
                Self::OneVertical => along(h, 0.0),
            }
    }

    /// The block `[w, d, h]` with these edges rounded at [`ROUND`].
    fn body<T: topo::props::CertifiedPolicy + geom_core::CertifiedBounds>(
        self,
        [w, d, h]: [f64; 3],
        tol: Tol,
    ) -> Body<T> {
        // The keys of the edges are read off the same block at `f64`.
        let plain = finished("the block", block::<f64>(w, d, h, tol), tol);
        let at = |v| plain.vertex_points().find(|(k, _)| *k == v).unwrap().1;
        let edges: Vec<EdgeKey> = plain
            .edges()
            .map(|(k, _)| k)
            .filter(|&e| {
                let (a, b) = plain.edge_vertices(e).unwrap();
                self.takes([at(a), at(b)])
            })
            .collect();
        let sharp = finished("the block", block::<T>(w, d, h, tol), tol);
        let round = fillet_edges(&sharp, &edges, T::from_f64(ROUND), tol)
            .unwrap_or_else(|e| panic!("{self:?} rounds: {e}"));
        topo::Body::clone(&round.body)
    }
}

/// The flat face of `body` on the block's top.
fn top(body: &Body<f64>) -> FaceKey {
    body.faces()
        .map(|(k, _)| k)
        .find(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().z - BLOCK[2]).abs() < 1e-9 && frame.axis().z.abs() > 0.5)
        })
        .expect("the block's top is flat")
}

/// `rounded` shelled closed and with its top open: valid at rest, its
/// volume the closed form's.
fn shells(rounded: Rounded) {
    let tol = Tol::witness();
    let body = finished("the rounded block", rounded.body::<f64>(BLOCK, tol), tol);
    let ([w, d, h], t) = (BLOCK, WALL);
    let within = |up: f64| [w - 2.0 * t, d - 2.0 * t, h - up];
    for (how, open, cavity) in [
        ("closed", Vec::new(), within(2.0 * t)),
        ("open at the top", vec![top(&body)], within(t)),
    ] {
        let at = format!("{rounded:?}, {how}");
        let shelled = topo::shell_open(&body, t, &open, tol, geom_core::WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("{at}: {e}"))
            .body;
        assert_eq!(topo::validate_geometric(&shelled, tol), Ok(()), "{at}");
        let props =
            topo::mass_properties(&shelled, tol, topo::test_support::pinned_resolution(tol))
                .unwrap_or_else(|e| panic!("{at}: {e:?}"))
                .enclosure;
        let want = rounded.volume(BLOCK, ROUND) - rounded.volume(cavity, ROUND - t);
        assert!(
            (props.volume - want).abs() <= 1e-15 + props.volume_pad,
            "{at}: volume {} (pad {}), want {want}",
            props.volume,
            props.volume_pad,
        );
    }
}

/// The walls touch the vertical rounds along lines that the sharp top
/// cuts short: each line's description follows its moved end.
#[test]
fn vertical_and_bottom_edges_rounded_shell_open() {
    shells(Rounded::VerticalAndBottom);
}

/// Two rounds meet along a quarter ellipse, one of the two their section
/// is, and end on the floor, where the three surfaces share one normal.
#[test]
fn bottom_edges_rounded_shell_open() {
    shells(Rounded::Bottom);
}

#[test]
fn two_bottom_edges_that_meet_rounded_shell_open() {
    shells(Rounded::TwoBottomThatMeet);
}

/// One round is the only axis the solid has: its two walls are planes
/// parallel to that axis that touch it.
#[test]
fn one_bottom_edge_rounded_shells_open() {
    shells(Rounded::OneBottom);
}

#[test]
fn one_vertical_edge_rounded_shells_open() {
    shells(Rounded::OneVertical);
}

/// One round that touches the wall at one end and meets the wall at its
/// other at a crease: the solid is axial about the round, and one of its
/// two walls touches it while the other cuts it.
#[test]
fn one_round_beside_a_creased_wall_shells_closed() {
    let tol = Tol::witness();
    let (l, d, h, t) = (3.0, 3.0, 2.0, 0.2);
    // The section `w` by `d` less what a round of radius `r`, starting at
    // `x = l` and running `u` along `x`, takes off its corner.
    let area = |w: f64, d: f64, r: f64, u: f64| {
        let turn = (u / r).asin();
        w * d - r * r * (turn.sin() - 0.5 * (turn + turn.sin() * turn.cos()))
    };
    for crease in [10.0_f64, 40.0, 60.0] {
        let turn = (90.0 - crease).to_radians();
        let (u, w) = (turn.sin(), l + turn.sin());
        let section = vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(l, 0.0), (turn / 4.0).tan()),
            (Point2::new(w, 1.0 - turn.cos()), 0.0),
            (Point2::new(w, d), 0.0),
            (Point2::new(0.0, d), 0.0),
        ];
        let body = finished("the bar", prism(section, h, tol), tol);
        let shelled = topo::shell_open(&body, t, &[], tol, geom_core::WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("a crease of {crease} degrees: {e}"))
            .body;
        assert_eq!(
            topo::validate_geometric(&shelled, tol),
            Ok(()),
            "a crease of {crease} degrees"
        );
        let props =
            topo::mass_properties(&shelled, tol, topo::test_support::pinned_resolution(tol))
                .unwrap_or_else(|e| panic!("a crease of {crease} degrees: {e:?}"))
                .enclosure;
        let cavity = area(w - 2.0 * t, d - 2.0 * t, 1.0 - t, u - t) * (h - 2.0 * t);
        let want = area(w, d, 1.0, u) * h - cavity;
        assert!(
            (props.volume - want).abs() <= 1e-13 + props.volume_pad,
            "a crease of {crease} degrees: volume {} (pad {}), want {want}",
            props.volume,
            props.volume_pad,
        );
    }
}

/// The face that `got` is about, where it refuses because the wall leaves
/// that face no width: the refusal calls it `named`, a kind and how far
/// across it is, and says to use a thinner wall.
fn used_up(
    got: Result<topo::Shelled<f64>, topo::ShellError<f64>>,
    named: &str,
    at: &str,
) -> FaceKey {
    let refused = got.map(|_| ()).expect_err(at);
    let says = refused.to_string();
    let topo::ShellError::Face { face, error } = refused else {
        panic!("{at}: {says}")
    };
    assert!(
        matches!(*error, topo::ReplaceFaceError::MovedCornersPass { cause: topo::PassCause::UsedUp(gone), .. } if gone.face == face),
        "{at}: {says}"
    );
    assert!(
        says.contains(named) && says.contains("no width") && says.contains("thinner wall"),
        "{at}: {says}"
    );
    face
}

/// The mean of `face`'s corners.
fn middle(body: &Body<f64>, face: FaceKey) -> Point3<f64> {
    let ring = body
        .loop_vertices(body.get_face(face).unwrap().outer)
        .unwrap();
    let share = 1.0 / ring.len() as f64;
    let o = Point3::new(0.0, 0.0, 0.0);
    ring.iter().fold(o, |sum, v| {
        let p = body.vertex_points().find(|(k, _)| k == v).unwrap().1;
        sum + (p - o) * share
    })
}

/// **A flat that the wall uses up is named, and a thinner wall builds.**
/// The block is `d` deep and rounded along its front, so the flat behind
/// the round is `d - ROUND` wide, and the far wall moves in across it.
#[test]
fn a_flat_beside_a_round_that_the_wall_uses_up_is_named() {
    let tol = Tol::witness();
    let [w, _, h] = BLOCK;
    for rounded in [
        Rounded::OneBottom,
        Rounded::OneVertical,
        Rounded::TwoBottomThatMeet,
        Rounded::ThreeBottom,
    ] {
        for d in [0.0045, 0.0055] {
            let block = [w, d, h];
            let body = finished("the rounded block", rounded.body::<f64>(block, tol), tol);
            let flat = d - ROUND;
            let shelled = |t| topo::shell_open(&body, t, &[], tol, geom_core::WorkAllowance::ONE);
            let t = 0.8 * flat;
            let at = format!("{rounded:?}, {d} deep, a wall of {t}");
            let built = shelled(t).unwrap_or_else(|e| panic!("{at}: {e}")).body;
            let props =
                topo::mass_properties(&built, tol, topo::test_support::pinned_resolution(tol))
                    .unwrap_or_else(|e| panic!("{at}: {e:?}"))
                    .enclosure;
            let cavity = block.map(|side| side - 2.0 * t);
            let want = rounded.volume(block, ROUND) - rounded.volume(cavity, ROUND - t);
            assert!(
                (props.volume - want).abs() <= 1e-15 + props.volume_pad,
                "{at}"
            );
            // As wide as the wall is thick, and narrower.
            let named = format!(
                "the flat face, {} m across",
                if d < 0.005 { 0.0005 } else { 0.0015 }
            );
            for t in [flat, 1.2 * flat] {
                let at = format!("{rounded:?}, {d} deep, a wall of {t}");
                let p = middle(&body, used_up(shelled(t), &named, &at));
                assert!((p.y - 0.5 * (ROUND + d)).abs() < 1e-9, "{at}: {p:?}");
            }
        }
    }
}

/// **A flat beside a chamfer that the wall uses up is named**: every face
/// is flat, and the chamfer moves in along the flat as the far wall does.
#[test]
fn a_flat_beside_a_chamfer_that_the_wall_uses_up_is_named() {
    let tol = Tol::witness();
    // The flat at `x = 0` runs from the chamfer, at `y = 1`, to `d`, and
    // `t` takes `t(√2 - 1)` off it at the one end and `t` at the other.
    let d = 1.2;
    let section = [[1.0, 0.0], [6.0, 0.0], [6.0, d], [0.0, d], [0.0, 1.0]]
        .map(|[x, y]| (Point2::new(x, y), 0.0));
    let body = finished("the bar", prism(section.to_vec(), 3.0, tol), tol);
    let gone = (d - 1.0) / 2.0_f64.sqrt();
    let shelled = |t| topo::shell_open(&body, t, &[], tol, geom_core::WorkAllowance::ONE);
    shelled(0.9 * gone).unwrap_or_else(|e| panic!("a thinner wall: {e}"));
    let p = middle(
        &body,
        used_up(
            shelled(1.1 * gone),
            "the flat face, 0.2 m across",
            "past the flat",
        ),
    );
    assert!(
        p.x.abs() < 1e-9 && (p.y - 0.5 * (1.0 + d)).abs() < 1e-9,
        "{p:?}"
    );
}

/// **A round that the wall uses up beside a crease is named**: it turns
/// through 10 degrees from the bottom wall and ends on a flat side, which
/// moves in past where the round starts from a wall of `sin 10°` on.
#[test]
fn a_round_beside_a_crease_that_the_wall_uses_up_is_named() {
    let tol = Tol::witness();
    let turn = 10.0_f64.to_radians();
    let side = 3.0 + turn.sin();
    let section = vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(3.0, 0.0), (turn / 4.0).tan()),
        (Point2::new(side, 1.0 - turn.cos()), 0.0),
        (Point2::new(side, 3.0), 0.0),
        (Point2::new(0.0, 3.0), 0.0),
    ];
    let body = finished("the bar", prism(section, 2.0, tol), tol);
    let shelled = |t| topo::shell_open(&body, t, &[], tol, geom_core::WorkAllowance::ONE);
    shelled(0.1).unwrap_or_else(|e| panic!("a thinner wall: {e}"));
    let face = used_up(
        shelled(0.2),
        "the cylindrical face, 0.174",
        "past the round",
    );
    assert!(matches!(
        body.face_surface(face),
        Ok(geom::Surface::Cylinder { .. })
    ));
}

/// The kind of cause and the sentence of a refusal where two corners pass.
fn passed(
    got: Result<topo::Shelled<f64>, topo::ShellError<f64>>,
    at: &str,
) -> (topo::PassCause<f64>, String) {
    let refused = got.map(|_| ()).expect_err(at);
    let says = refused.to_string();
    match refused {
        topo::ShellError::Face { error, .. } => match *error {
            topo::ReplaceFaceError::MovedCornersPass { cause, .. } => (cause, says),
            _ => panic!("{at}: {says}"),
        },
        _ => panic!("{at}: {says}"),
    }
}

/// **The side that runs out is named, and not the end face it shares its
/// short edge with**: a shaft of radius 10 cut to a D whose corner is cut
/// off, 4 long. The end's three corners go round the other way too, and
/// its long round side leaves it most of its area. Both orders of the two
/// cuts store the faces beside that edge either way round.
#[test]
fn a_cut_corner_of_a_d_shaft_is_named_and_not_its_end() {
    let tol = Tol::witness();
    let c = 40.0_f64.to_radians();
    let (x, y) = (10.0 * c.cos(), 10.0 * c.sin());
    // Slabs wide enough to hold what they cut off.
    let flat = [[-30.0, 8.0], [30.0, 8.0], [30.0, 30.0], [-30.0, 30.0]];
    let (dx, dy) = (x - 4.0, y - 8.0);
    let at = |k: f64, out: f64| [4.0 + k * dx - out * dy, 8.0 + k * dy + out * dx];
    let slant = [at(-4.0, 0.0), at(5.0, 0.0), at(5.0, 8.0), at(-4.0, 8.0)];
    let cutter = |ps: [[f64; 2]; 4]| {
        let ps = ps.map(|[x, y]| (Point2::new(x, y), 0.0)).to_vec();
        let bar = sweep::test_support::prism_at(ps, -10.0, 70.0, tol);
        finished("the cutter", bar, tol)
    };
    let cut = |body: &topo::AtRestBody<f64>, ps| match topo::subtract(body, &cutter(ps), tol) {
        Ok(topo::BooleanResult::Body(cut)) => cut.body,
        other => panic!("the cut builds: {other:?}"),
    };
    let rod = vec![
        (Point2::new(-10.0, 0.0), 1.0),
        (Point2::new(10.0, 0.0), 1.0),
    ];
    let rod = finished("the rod", prism(rod, 50.0, tol), tol);
    for (label, first, then) in [("flat first", flat, slant), ("slant first", slant, flat)] {
        let shaft = cut(&cut(&rod, first), then);
        let shelled = |t| topo::shell_open(&shaft, t, &[], tol, geom_core::WorkAllowance::ONE);
        shelled(7.4).unwrap_or_else(|e| panic!("{label}: a thinner wall: {e}"));
        let face = used_up(shelled(7.6), "the flat face, 3.98", label);
        let p = middle(&shaft, face);
        let want = [0.5 * (x + 4.0), 0.5 * (y + 8.0)];
        assert!(
            (p.x - want[0]).abs() < 1e-9 && (p.y - want[1]).abs() < 1e-9,
            "{label}: {p:?}"
        );
    }
}

/// **The width is the strip's own, though its ends lean**: a flat 2 wide
/// behind a chamfer, its ends at 45 degrees.
#[test]
fn a_leaning_flat_is_named_with_its_width() {
    let tol = Tol::witness();
    let section = [[0.0, 0.0], [60.0, 0.0], [72.0, 12.0], [12.0, 12.0]]
        .map(|[x, y]| (Point2::new(x, y), 0.0));
    let sharp = finished("the bar", prism(section.to_vec(), 30.0, tol), tol);
    let at = |v| sharp.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let edge = sharp.edges().map(|(k, _)| k).find(|&e| {
        let (a, b) = sharp.edge_vertices(e).unwrap();
        let (a, b) = (at(a), at(b));
        a.y.abs() + b.y.abs() + a.z.abs() + b.z.abs() < 1e-9
    });
    let body = sweep::blend::chamfer_edges(&sharp, &[edge.unwrap()], 10.0, tol).unwrap();
    let body = finished("the chamfered bar", topo::Body::clone(&body.body), tol);
    let shelled = |t| topo::shell_open(&body, t, &[], tol, geom_core::WorkAllowance::ONE);
    shelled(1.0).unwrap_or_else(|e| panic!("a thinner wall: {e}"));
    used_up(shelled(1.6), "the flat face, 2 m across", "past the flat");
}

/// **A top whose four walls all pass each other is named**, though its
/// corners go round it the same way as before: a square block's, its sides
/// drafted by 20 degrees. The one-face door says so of a top moved out,
/// where the sides stand.
#[test]
fn a_drafted_top_that_runs_out_both_ways_is_named() {
    use geom_core::{Angle, UnitVec3};
    use topo::{Draft, NeutralPlane};
    let tol = Tol::witness();
    let cube = finished("the cube", block::<f64>(40.0, 40.0, 40.0, tol), tol);
    let walls: Vec<FaceKey> = cube
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| matches!(cube.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if frame.axis().z.abs() < 0.5))
        .collect();
    let draft = Draft {
        pull: UnitVec3::exact_z(),
        neutral: NeutralPlane {
            origin: Point3::new(0.0, 0.0, 0.0),
            normal: UnitVec3::exact_z(),
        },
        angle: Angle::radians(20.0_f64.to_radians()),
    };
    let body = topo::draft_faces(&cube, &walls, draft, tol).unwrap().body;
    let shelled = |t| topo::shell_open(&body, t, &[], tol, geom_core::WorkAllowance::ONE);
    // The top is `40 - 80·tan 20°` wide, and the walls take
    // `2t(1/cos 20° - tan 20°)` off it.
    let (sin, cos) = 20.0_f64.to_radians().sin_cos();
    let gone = 0.5 * (40.0 - 80.0 * sin / cos) * cos / (1.0 - sin);
    shelled(0.9 * gone).unwrap_or_else(|e| panic!("a thinner wall: {e}"));
    let face = used_up(shelled(1.1 * gone), "the flat face, 10.88", "past the top");
    assert!((middle(&body, face).z - 40.0).abs() < 1e-9);
    // Moved out by itself, the top runs out where the sides meet.
    let mut alone = topo::Body::clone(&body);
    let far = 0.5 * (40.0 - 80.0 * sin / cos) * cos / sin;
    let got = topo::replace_face_offset(
        &mut alone,
        face,
        1.1 * far,
        tol,
        geom_core::WorkAllowance::ONE,
    );
    let says = got
        .map(|_| ())
        .expect_err("past where the sides meet")
        .to_string();
    assert!(
        says.contains("the flat face, 10.88")
            && says.contains("meet across it")
            && says.contains("Recourse: use a smaller offset"),
        "{says}"
    );
}

/// **A body with no seam is not told to turn one**: a flat that is wider
/// at one end runs out at the other first, which leaves it some width, so
/// no face is named, and a thinner wall is the way out.
#[test]
fn a_tapered_flat_is_not_told_to_turn_a_seam() {
    let tol = Tol::witness();
    let section =
        [[0.0, 0.0], [60.0, 0.0], [60.0, 6.0], [0.0, 5.5]].map(|[x, y]| (Point2::new(x, y), 0.0));
    let sharp = finished("the bar", prism(section.to_vec(), 30.0, tol), tol);
    let at = |v| sharp.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let edge = sharp.edges().map(|(k, _)| k).find(|&e| {
        let (a, b) = sharp.edge_vertices(e).unwrap();
        let (a, b) = (at(a), at(b));
        a.y.abs() + b.y.abs() + a.z.abs() + b.z.abs() < 1e-9
    });
    let body = fillet_edges(&sharp, &[edge.unwrap()], 4.0, tol).unwrap();
    let body = finished("the rounded bar", topo::Body::clone(&body.body), tol);
    let shelled = |t| topo::shell_open(&body, t, &[], tol, geom_core::WorkAllowance::ONE);
    shelled(1.45).unwrap_or_else(|e| panic!("a thinner wall: {e}"));
    let (cause, says) = passed(shelled(1.55), "past the narrow end");
    assert_eq!(cause, topo::PassCause::Unnamed, "{says}");
    assert!(
        says.contains("thinner wall") && !says.contains("seam"),
        "{says}"
    );
}

/// The mitre's corner is a root of the ellipse that the two rounds meet
/// in, and the certifying scalar decides it by its closed form. At
/// ε = 1e-6 the block with all four bottom edges rounded still refuses
/// (`work/shell/offset-corner-on-surface-escalates-at-interval-on-an-arc-necked-extrude.md`).
#[test]
fn rounds_that_meet_in_a_mitre_shell_closed_at_interval() {
    let tol = Tol::witness();
    for rounded in [Rounded::TwoBottomThatMeet, Rounded::Bottom] {
        let body = finished(
            "the rounded block",
            rounded.body::<Interval>(BLOCK, tol),
            tol,
        );
        let wall = Interval::from_f64(WALL);
        let shelled = topo::shell_open(&body, wall, &[], tol, geom_core::WorkAllowance::ONE);
        if tol.eps() == 1e-6 && matches!(rounded, Rounded::Bottom) {
            assert!(
                matches!(shelled, Err(topo::ShellError::Face { .. })),
                "{rounded:?}: {:?}",
                shelled.map(|_| ())
            );
            continue;
        }
        let shelled = shelled.unwrap_or_else(|e| panic!("{rounded:?}: {e}")).body;
        assert_eq!(
            topo::validate_geometric(&shelled, tol),
            Ok(()),
            "{rounded:?}"
        );
    }
}
