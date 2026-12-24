//! **A crossing names places on the faces it is told of**
//! ([`Candidate::on_face_stations`]): on a spline wall that passes through
//! itself, the walk offers no station of a sheet that lies off the trim,
//! though the point it stands for is in the face by the sheet in it.

use super::{Ask, Candidate, Cell, RegionMemo, Side, Which, Windows};
use crate::test_support::{barrel_segment, speared_barrel, where_the_spear_meets};
use geom_core::{Band, Interval, Real as _, Tol};

/// How many stations of a cell about each of the two places that are one
/// point the walk offers for a crossing of the speared wall's face over
/// `cuts` with itself: the first place's, then the second's.
fn offered(cuts: (f64, f64)) -> [usize; 2] {
    let tol = Tol::witness();
    let body = barrel_segment(&speared_barrel(), cuts, tol);
    let of = crate::geometric(&body, tol).expect("tier 3 passes the segment");
    let wall = |k: &crate::FaceKey| {
        body.proven_face(*k)
            .surface()
            .is_ok_and(|s| s.spline_chart().is_some())
    };
    let faces: Vec<_> = body.faces().map(|(k, _)| k).filter(wall).collect();
    let Windows { of } = Side::windows_of(&of, faces, Which::First).expect("windows");
    let [w] = of.as_slice() else {
        panic!("the segment's wall is one face");
    };
    let (p, q) = where_the_spear_meets();
    // Cells whose middle stations are the meeting.
    let about = |u: f64| Cell::on(w, (u - 1e-3, u + 1e-3), (0.499, 0.501));
    let (a, b) = Candidate {
        x: w,
        ca: about(p),
        ia: 0,
        y: w,
        cb: about(q),
        ib: 0,
        region: &mut RegionMemo::at(Band::linear(tol).expect("a band")),
        meeting: None,
        ask: Ask::Below {
            bound: Interval::from_f64(0.0),
            strict: true,
        },
        box_dependent: &core::cell::Cell::new(None),
    }
    .on_face_stations();
    [a.len(), b.len()]
}

/// **A sheet of the wall off the trim offers the walk no station**, on the
/// face over `[0.5, 0.9]`; on the one over `[0.0625, 0.8]`, which holds both
/// sheets, each offers its nine and the common point the walk seeks.
///
/// *Breaks if* a station is admitted by its point of space: the face over
/// `[0.5, 0.9]` is then offered for a crossing at a `u` of 0.14.
#[test]
fn a_sheet_off_the_trim_offers_no_station() {
    assert_eq!(offered((0.5, 0.9)), [0, 9]);
    assert_eq!(offered((0.0625, 0.8)), [10, 10]);
}
