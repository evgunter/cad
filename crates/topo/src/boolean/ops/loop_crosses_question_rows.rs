//! **Whether a loop crosses the meridian, a box against its members**
//! ([`super::read_loop_tube`]): tubes of two to four pieces, each a stretch
//! about the meridian's plane that moves with the box.
//!
//! Each member's stretches are points of the box's own, so a member's tube is
//! inside the box's by the pose. That the tube a member builds of its own loop is
//! so is not shown here.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::read_loop_tube;
use geom_core::test_support::RawEnds as _;
use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Interval, Tol};

/// The stretch `wide` past `(at, end)`, as a scalar's tube holds it: from
/// the least place to the greatest.
trait Holds: geom_core::Decide {
    /// Those two.
    fn ends(self) -> (f64, f64);
}
impl Holds for f64 {
    fn ends(self) -> (f64, f64) {
        (self, self)
    }
}
impl Holds for Interval {
    fn ends(self) -> (f64, f64) {
        (self.lo(), self.hi())
    }
}

/// The tube's reading, every piece well inside the half-plane.
fn read<T: Holds>(p: T, pieces: &[[Off; 2]]) -> Option<bool> {
    let band = members::band(Tol::witness());
    let along: Vec<(f64, f64)> = pieces
        .iter()
        .map(|&[one, other]| {
            let ((a, b), (c, d)) = (off(p, one).ends(), off(p, other).ends());
            (a.min(c), b.max(d))
        })
        .collect();
    read_loop_tube::<T>(&[(1.0, 2.0)], &along, band)
        .ok()
        .map(|crosses| crosses.is_ok())
}

#[test]
fn a_loop_across_the_meridian_records_what_every_member_records() {
    let tol = Tol::witness();
    let mut draw = Draw(0x1105_2002);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..6_000 {
        let pieces: Vec<[Off; 2]> = (0..draw.pick(&[2usize, 3, 4]))
            .map(|_| {
                // Its near end about the plane, or well to its own side.
                let side = draw.pick(&[-0.4, 0.4]);
                let near = draw.pick(&[0.0, 0.5 * side]);
                [draw.moved(near, tol), (side, 0.0, 0.0)]
            })
            .collect();
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = read(p, &pieces);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| read(p, &pieces),
            || format!("{pieces:?} ±{half:e}"),
        );
    }
    eprintln!("loop crosses: {said:?} {tally:?}");
    tally.holds("read_loop_tube", 1000);
}
