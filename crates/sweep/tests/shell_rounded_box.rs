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
    OneBottom,
    OneVertical,
}

impl Rounded {
    fn takes(self, [a, b]: [Point3<f64>; 2]) -> bool {
        let on = |at: [f64; 2]| at.iter().all(|c| c.abs() < 1e-9);
        let bottom = on([a.z, b.z]);
        let vertical = (a.z - b.z).abs() > 1e-9;
        let (front, left) = (on([a.y, b.y]), on([a.x, b.x]));
        match self {
            Self::VerticalAndBottom => vertical || bottom,
            Self::Bottom => bottom,
            Self::TwoBottomThatMeet => bottom && (front || left),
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
                Self::OneBottom => along(w, 0.0),
                Self::OneVertical => along(h, 0.0),
            }
    }

    /// The block with these edges rounded.
    fn body<T: topo::props::CertifiedPolicy + geom_core::CertifiedBounds>(
        self,
        tol: Tol,
    ) -> Body<T> {
        let [w, d, h] = BLOCK;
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
    let body = finished("the rounded block", rounded.body::<f64>(tol), tol);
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

/// The mitre's corner is a root of the ellipse that the two rounds meet
/// in, and the certifying scalar decides it by its closed form. At
/// ε = 1e-6 it is still undecided
/// (`work/shell/offset-corner-on-surface-escalates-at-interval-on-an-arc-necked-extrude.md`).
#[test]
fn rounds_that_meet_in_a_mitre_shell_closed_at_interval() {
    let tol = Tol::witness();
    for rounded in [Rounded::TwoBottomThatMeet, Rounded::Bottom] {
        let body = finished("the rounded block", rounded.body::<Interval>(tol), tol);
        let wall = Interval::from_f64(WALL);
        let shelled = topo::shell_open(&body, wall, &[], tol, geom_core::WorkAllowance::ONE);
        if tol.eps() == 1e-6 {
            let Err(topo::ShellError::Face { error, .. }) = &shelled else {
                panic!("{rounded:?}: {:?}", shelled.map(|_| ()));
            };
            assert!(
                matches!(**error, topo::ReplaceFaceError::Escalated { .. }),
                "{rounded:?}: {error:?}"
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
