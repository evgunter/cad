//! **The face-replacement door's questions over several readings, a box against
//! its members**: whether some gap is past ε ([`super::gaps_apart`]), and
//! whether an edge's image is one under both its sides' moves
//! ([`super::carried_alike`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Frame, Surface};
use geom_core::test_support::members::{self, Draw, Off, draws, off};
use geom_core::{Decide, Point3, Size, Tol, Vec3};

use super::{EdgeKey, MovedChart, Nappe, SurfaceKey, carried_alike, gaps_apart};

/// `at`, moved about the band's edges.
fn beside(draw: &mut Draw, at: f64) -> Off {
    draw.beside(at, 0.2, Tol::witness())
}

#[test]
fn a_gap_past_eps_records_what_every_member_records() {
    fn read<T: Decide>(p: T, gaps: &[Off]) -> Option<bool> {
        let tol = Tol::witness();
        let gaps = gaps.iter().map(|&o| (off(p, o).abs(), None));
        let past = gaps_apart(gaps, tol, members::band(tol)).ok()?;
        Some(past.is_some())
    }
    let eps = Tol::witness().eps();
    let tally = draws(
        ("gap past", 0x1127_0005, 10_000),
        Tol::witness(),
        |draw| draw.half(Tol::witness()),
        |draw| -> Vec<Off> {
            (0..draw.pick(&[1usize, 2, 3]))
                .map(|_| beside(draw, eps))
                .collect()
        },
        |p, gaps| read(p, gaps),
        |p, gaps| read(p, gaps),
    );
    tally.holds_beside("gaps_apart", 1_000);
}

/// How far two coaxial cylinders move that one circle lies on.
type Moves = [Off; 2];

/// A unit circle's image under both moves, inward to the axis or outward.
fn carried<T: Decide>(p: T, moves: &Moves) -> Option<bool> {
    let tol = Tol::witness();
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let wall = || Surface::Cylinder {
        frame,
        radius: geom::Radius::fixture(T::one(), tol),
    };
    let chart = |d: T| MovedChart {
        faces: &[],
        old_key: SurfaceKey::default(),
        old_surface: wall(),
        new_slot: crate::geometry::Described::plain(wall()).ok().unwrap(),
        nappe: Nappe::Opening,
        d,
        shift: T::zero(),
    };
    let [a, b] = moves.map(|o| chart(off(p, o)));
    let circle = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        Size::fixture(T::one()),
        Vec3::unit_x(),
    );
    let span = (T::zero(), T::pi());
    let image = carried_alike(
        EdgeKey::default(),
        &circle,
        span,
        (&a, &b),
        members::band(tol),
        tol,
    );
    Some(image.ok()?.is_some())
}

#[test]
fn an_edges_one_image_records_what_every_member_records() {
    let tally = draws(
        ("carried alike", 0x1127_0006, 6_000),
        Tol::witness(),
        |draw| draw.half(Tol::witness()),
        // Onto the axis, where a circle collapses, or to one place about.
        |draw| -> Moves {
            let at = draw.pick(&[-1.0, 0.5, 0.5]);
            let other = draw.pick(&[at, at, -1.0]);
            [beside(draw, at), beside(draw, other)]
        },
        carried,
        carried,
    );
    tally.holds_beside("carried_alike", 500);
}

/// One wall's move takes the circle to within the band of its axis, and is read
/// first and kept; the other's takes it onto the axis, where it has no image.
#[test]
fn a_side_with_no_image_answers_past_one_in_band() {
    let to = |by: f64| (-1.0, by * Tol::witness().eps(), 0.0);
    assert_eq!(carried(0.0_f64, &[to(5.0), to(5.0)]), None, "in band alone");
    assert_eq!(carried(0.0_f64, &[to(5.0), to(0.0)]), Some(false));
}
