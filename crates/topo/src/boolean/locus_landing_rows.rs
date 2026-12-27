//! **Where an edge touches a face, read off the curve the glue decided, over a
//! box** ([`super::first_landing`]): the face is asked of every place a member's
//! own touch can be. The rows call the arm and what settles its deferral, on two
//! walls tangent along a ruling, with the glue stated.

#![allow(clippy::unwrap_used, clippy::panic)]

use super::{ContactAcc, CurvedEvent, StandsOn};
use crate::boolean::{CoverSide, GluedPairs, Operand, tagged};
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{Left, left, steep_rim_beside_a_walls_end};
use geom_core::{Band, Bounds, Decide, Interval, Point3, Sign, Tol};

/// Where the edge touches the face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lands {
    Inside,
    OnItsEnd,
    Outside,
    /// The arm refused, or left the touch unsettled.
    Refused,
}

/// How the arm lands the steep rim on a wall that ends at the height `top`,
/// with a vertex there where the rim passes
/// ([`steep_rim_beside_a_walls_end`]), and what it leaves on the record.
// bounds: driver — a row that calls `curved_face_arm`, which carries the bound
fn lands<T: Decide + Bounds + AtRestPolicy>(p: T, slope: f64, top: f64) -> Left<Lands> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let walls = steep_rim_beside_a_walls_end(p, slope, top, true, tol);
    let (a, edge, inner) = (walls.inner, walls.rim, walls.wall);
    let (mut b, outer) = (walls.outer, walls.face);
    let mut glue = GluedPairs::default();
    glue.one_sided.insert(
        (tagged(Operand::A, inner), tagged(Operand::B, outer)),
        CoverSide::Off(Sign::Negative),
    );
    let at = T::from_f64(0.4) + p;
    let locus = geom::Line {
        origin: Point3::new(at.cos(), at.sin(), T::zero()),
        dir: geom_core::UnitVec3::exact_z(),
    };
    glue.verified
        .loci
        .insert((inner, outer), crate::rim_wedge::Locus::Line(locus));
    let mut contacts = ContactAcc::default();
    let view = a.proven_edge(edge);
    let x = (&a, Operand::A, edge);
    let mut arm = || {
        let event = super::curved_face_arm(
            x.0,
            &mut b,
            x.1,
            view,
            outer,
            &glue,
            &mut contacts,
            band,
            tol,
        )?;
        super::settled_on_locus(event, x, (&b, outer), &glue, band)
    };
    left(|| match arm() {
        Ok(CurvedEvent::None) => Lands::Outside,
        Ok(CurvedEvent::Pierce { at, .. }) => match at {
            StandsOn::In(_) => Lands::Inside,
            _ => Lands::OnItsEnd,
        },
        Ok(_) | Err(_) => Lands::Refused,
    })
}

/// **A box holds no member that lands otherwise, where a vertex of the face's
/// end lies among the places its members touch it at.** The rim meets that
/// vertex at every member, which leaves nothing open and says nothing of where
/// the touch is: at five members it is inside the face, at its end and outside
/// it, each with nothing open. Red where the face is asked of the one place
/// found: the box then answers as its middle does, with nothing open.
///
/// At 1e-9 alone, as `census::point`'s row on the same walls: at the least
/// tolerance the band cannot store so steep a rim.
#[test]
fn a_box_over_a_faces_end_is_left_open() {
    if Tol::witness().eps() != 1e-9 {
        test_utils::vacuity::stood_down(
            "eps is not 1e-9",
            "that a box is left open where a face's end is among its members' touches",
        );
        return;
    }
    use Lands::{Inside, OnItsEnd, Outside};
    let (half, slope) = (2.5e-10, 100.0);
    for (top, members) in [
        (1.25e-8, [Inside, Inside, Inside, OnItsEnd, Outside]),
        (-1.25e-8, [Inside, OnItsEnd, Outside, Outside, Outside]),
    ] {
        let one = |m: f64| lands(m * half, slope, top);
        let got = [-1.0, -0.5, 0.0, 0.5, 1.0].map(one);
        let said = got.map(|left| (left.read, left.open));
        assert_eq!(said, members.map(|m| (m, false)), "the end at {top:e}");
        let over = lands(Interval::from_bounds(-half, half), slope, top);
        assert!(over.open, "the end at {top:e}: {over:?}");
    }
}

/// **A box whose members all touch the face well clear of its end answers**, as
/// they do and with the record that each of them leaves: the touch slides by
/// `±2.5e-8` and the end is ten times that off, on either side. Red where every
/// box is left open, and where working out what places to ask leaves a verdict,
/// which no member has. The face's own reading of its boundary widens the places
/// it is asked of, so four times that off the box is still open.
#[test]
fn a_box_well_clear_of_a_faces_end_answers() {
    if Tol::witness().eps() != 1e-9 {
        test_utils::vacuity::stood_down(
            "eps is not 1e-9",
            "that a box answers where its members touch a face well clear of its end",
        );
        return;
    }
    let (half, slope) = (2.5e-10, 100.0);
    for (top, lands_at) in [(2.5e-7, Lands::Inside), (-2.5e-7, Lands::Outside)] {
        let over = lands(Interval::from_bounds(-half, half), slope, top);
        let said = (over.read, over.open);
        assert_eq!(said, (lands_at, false), "the end at {top:e}");
        for m in [-1.0, 0.0, 1.0] {
            let member = lands(m * half, slope, top);
            assert_eq!(member, over, "the end at {top:e}, the member at {m}");
        }
    }
}
