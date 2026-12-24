//! **Whether a point is in a found meeting's ring, a box against its
//! members** ([`super::ringed_by`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::ringed_by;
use geom_core::test_support::members::{Draw, Tally, trial};
use geom_core::{Band, Decide, Point3, Tol};

fn read<T: Decide>(p: T, found: &[(f64, f64)]) -> Option<bool> {
    let at = |x: T| Point3::new(x, T::zero(), T::zero());
    let met: Vec<_> = found
        .iter()
        .map(|&(c, k)| at(T::from_f64(c) + T::from_f64(k) * p))
        .collect();
    let band = Band::linear(Tol::witness()).unwrap();
    Some(ringed_by(met, at(T::zero()), band))
}

#[test]
fn a_ringed_point_records_what_every_member_records() {
    let mut draw = Draw(0x1050_7001);
    let mut tally = Tally::default();
    for _ in 0..12_000 {
        let n = draw.pick(&[1usize, 2, 3]);
        let found: Vec<(f64, f64)> = (0..n)
            .map(|_| (draw.near(Tol::witness()), draw.pick(&[0.0, 0.0, 1.0, -1.0])))
            .collect();
        let half = draw.pick(&[1e-10, 1e-8, 1e-6, 1e-4]);
        trial(
            &mut tally,
            half,
            |p| read(p, &found),
            |p| read(p, &found),
            || format!("{found:?} ±{half:e}"),
        );
    }
    eprintln!("ringed_by: {tally:?}");
    tally.holds("ringed_by", 1000);
}
