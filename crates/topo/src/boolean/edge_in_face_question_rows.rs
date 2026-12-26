//! **Whether a face holds a piece of an edge, a box against its members**
//! ([`super::pieces_hold`]): two or three points of the plane of a square
//! face, about its edges and corners.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::super::ops::{DoorInBand, piece_reading};
use super::{Body, FaceKey, pieces_hold};
use crate::props::AtRestPolicy;
use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Decide, Interval, Point3, Tol};

/// The unit square of `z = 0` under a cube.
fn square<T: Decide + AtRestPolicy>() -> (Body<T>, FaceKey) {
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let cube = crate::test_support_fixtures::prism_z::<T>(&corners, 0.0, 1.0, Tol::witness());
    let face = cube.bottom_face;
    (cube.body, face)
}

fn read<T: geom_brep::ScalarLanes>(
    p: T,
    (body, face): &(Body<T>, FaceKey),
    points: &[[Off; 2]],
) -> Option<bool> {
    let band = members::band(Tol::witness());
    let at = points
        .iter()
        .map(|&[x, y]| Point3::new(off(p, x), off(p, y), T::zero()));
    pieces_hold(at, |mid| {
        piece_reading(body, *face, mid, band, DoorInBand::Containment)
    })
    .ok()
}

#[test]
fn a_held_piece_records_what_every_member_records() {
    let tol = Tol::witness();
    let (f, i) = (square::<f64>(), square::<Interval>());
    let mut draw = Draw(0x1105_2004);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..4_000 {
        let points: Vec<[Off; 2]> = (0..draw.pick(&[2usize, 3]))
            .map(|_| {
                let x = draw.pick(&[0.0, 1.0, 0.0, 1.0, 0.4, -0.3]);
                let y = draw.pick(&[0.0, 1.0, 0.37, 0.61]);
                [draw.moved(x, tol), draw.held_or_moved(y, tol)]
            })
            .collect();
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = read(p, &i, &points);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| read(p, &f, &points),
            || format!("{points:?} ±{half:e}"),
        );
    }
    eprintln!("pieces: {said:?} {tally:?}");
    tally.holds("pieces_hold", 500);
}
