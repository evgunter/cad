//! [`lowest`] on a wall written down by its height, and [`CELLS`] beside what
//! the walls that touch take.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::super::rows::{band, floor};
use super::*;
use crate::spline_trim::{CellSide, bezier_cells};
use geom_core::spline::KnotVector;

/// `(t − at)²` as a quadratic Bézier form on `[0, 1]`.
fn square(at: f64) -> [f64; 3] {
    [at * at, at * at - at, (1.0 - at) * (1.0 - at)]
}

/// The wall over the unit square at height `a·(u − at)² + b·(v − at)² + c`.
fn bowl([a, b]: [f64; 2], at: f64, c: f64) -> Vec<Cell<f64>> {
    let along = square(at);
    let control = (0..9)
        .map(|k| {
            let (i, j) = (k / 3, k % 3);
            let height = a * along[i] + b * along[j] + c;
            Point3::new(i as f64 / 2.0, j as f64 / 2.0, height)
        })
        .collect();
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let chart = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 9]).unwrap();
    let patches = bezier_cells(&chart).unwrap().into_iter();
    let sides = [CellSide::End; 4];
    patches.map(|patch| Cell { patch, sides }).collect()
}

/// Cells enough for a wall that touches along a line, and no more.
const FEW: Cap = Cap::new(
    &Counted {
        name: "few",
        unit: "cells of a spline",
    },
    250,
);

fn read_whole(wall: Vec<Cell<f64>>, ends: f64) -> Reading<f64> {
    lowest(wall, (floor(), ends), |_| Some(true), (FEW, band())).unwrap()
}

/// **A wall that touches the plane along a line, or at a point, is held in few
/// cells**, by the bits of the tolerance: halving both ways would take a cell
/// for each `√ε` of the line. Its net is past the plane, as a control
/// point is no point of the wall.
#[test]
fn a_wall_that_touches_along_a_line_takes_few_cells() {
    for at in [0.3, 0.5, 0.71] {
        for bend in [[1.0, 0.0], [0.0, 1.0], [1.0, 1.0]] {
            let wall = bowl(bend, at, 0.0);
            assert!(Net::of(wall[0].clone(), floor()).least < -0.1);
            let read = read_whole(wall, 0.0);
            assert!(
                matches!(read, Reading::Held(_)),
                "{bend:?} at {at}: {read:?}"
            );
        }
    }
}

/// **How far past the plane a wall may stand and be held is the band's
/// zero**: at half of it, held; in the gap, not read; clear of the band, past.
#[test]
fn a_wall_is_held_to_the_bands_zero() {
    let z = band().zero();
    let read = |past: f64| read_whole(bowl([1.0, 1.0], 0.3, -past * z), 0.0);
    assert!(matches!(read(0.5), Reading::Held(low) if low >= -z));
    assert_eq!(read(3.0), Reading::Unread);
    assert_eq!(read(100.0), Reading::Past);
}

/// **Only the part of a wall that is in the face counts.** The bowl's bottom
/// is past the plane at `(3/4, 3/4)`, and the face is the wall's triangle
/// `u + v < 1`, which is clear of it: held. A face of the other triangle is
/// past. With the place of a cell not read, nothing is shown.
#[test]
fn a_wall_past_the_plane_off_its_face_is_held() {
    let read = |place: &dyn Fn(Rect) -> Option<bool>| {
        let wall = bowl([1.0, 1.0], 0.75, -0.04);
        lowest(wall, (floor(), 0.04), place, (FEW, band())).unwrap()
    };
    let under = |r: Rect| match (r.u.0 + r.v.0, r.u.1 + r.v.1) {
        (_, high) if high < 1.0 => Some(true),
        (low, _) if low > 1.0 => Some(false),
        _ => None,
    };
    assert!(matches!(read(&under), Reading::Held(_)));
    assert_eq!(read(&|r| under(r).map(|inside| !inside)), Reading::Past);
    assert_eq!(read(&|_| None), Reading::Unread);
}

/// **A bound that runs out is said to**, and never a wall that is not held.
#[test]
fn a_spent_bound_is_neither_reading() {
    const TWO: Cap = Cap::new(
        &Counted {
            name: "two",
            unit: "cells of a spline",
        },
        2,
    );
    let wall = bowl([1.0, 0.0], 0.3, 0.0);
    let out = lowest(wall, (floor(), 0.0), |_| Some(true), (TWO, band())).unwrap_err();
    assert_eq!((out.cap().name(), out.spent()), ("two", 2));
}
