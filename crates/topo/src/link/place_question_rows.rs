//! **Where a point on a sector's plane lies against the sector, a box against
//! its members** ([`super::Sector::place`]): fans of one to three wedges, open
//! and closed, and a point about one of their rays.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Decide, Interval, Point3, Tol, Vec3};

use super::{Place, Reading, Sector};

/// The turn of each of a fan's rays, whether it closes, and the turn and the
/// reach of the point, moved across.
type Pose = (Vec<f64>, bool, (f64, f64, Off));

fn read<T: Decide>(p: T, (rays, closed, (turn, reach, across)): &Pose) -> Option<Place> {
    let ray = |turn: f64, reach: f64| {
        let (sin, cos) = turn.sin_cos();
        Point3::new(
            T::from_f64(reach * cos),
            T::from_f64(reach * sin),
            T::zero(),
        )
    };
    let sector = Sector {
        outward: Vec3::unit_z(),
        apex: Point3::origin(),
        wedges: (rays.windows(2))
            .map(|w| (ray(w[0], 1.0), ray(w[1], 1.0)))
            .collect(),
        closed: *closed,
    };
    let (sin, cos) = turn.sin_cos();
    let across = off(p, *across);
    let left = Vec3::new(T::from_f64(-sin), T::from_f64(cos), T::zero());
    let at = ray(*turn, *reach) + left * across;
    let rd = Reading::plain(members::band(Tol::witness()));
    sector.place(Point3::origin(), at, rd).ok()
}

#[test]
fn a_points_place_in_a_sector_records_what_every_member_records() {
    let tol = Tol::witness();
    let mut draw = Draw(0x1127_0004);
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..20_000 {
        let closed = draw.pick(&[true, false, false]);
        let rays: Vec<f64> = if closed {
            let third = core::f64::consts::TAU / 3.0;
            (0..4).map(|k| f64::from(k) * third).collect()
        } else {
            draw.pick(&[&[0.0, 1.0][..], &[0.0, 0.7, 2.0], &[0.0, 1.5, 3.0, 4.0]])
                .to_vec()
        };
        let by = [0.0, 0.3, 0.97, 1.03, 5.0, 9.95, 10.05, 30.0].map(|n| n * tol.eps());
        let near = draw.pick(&by);
        let by = draw.pick(&[near, near, near, 0.3]);
        let across = (
            0.0,
            draw.pick(&[-1.0, 1.0]) * by,
            draw.pick(&[0.0, 1.0, -1.0]),
        );
        // By a ray of the fan, ahead on it or behind the apex.
        let behind = draw.pick(&[0.0, 0.0, 0.0, core::f64::consts::PI]);
        let pose: Pose = (
            rays.clone(),
            closed,
            (
                draw.pick(&rays) + behind,
                draw.pick(&[1.0, 0.4, 2.0]),
                across,
            ),
        );
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = read::<Interval>(p, &pose);
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| read::<f64>(p, &pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("place: {said:?} {tally:?}");
    tally.holds_beside("place", 2_000);
}

/// **Each answer is a verdict of its own, and an outer question that gives the
/// attempt up keeps none of them**: a point inside, on a bound and outside, read
/// alone, and then read inside an attempt that ends undecided ahead of one that
/// answers.
///
/// Red where two of the three leave one record, and where the inner question's
/// verdict outlives the attempt that asked it.
#[test]
fn a_place_is_told_apart_and_goes_with_the_attempt_that_asked_it() {
    use geom_core::Sign;
    use geom_core::k_stats::{AttemptEnd, Bracket, Ended, read_in_turn};
    use geom_core::test_support::StandIn;
    let alone = |turn: f64| {
        let bracket = Bracket::open();
        let got = read::<f64>(0.0, &(vec![0.0, 1.0], false, (turn, 1.0, (0.0, 0.0, 0.0))));
        (got, bracket.finish().verdicts)
    };
    let mut said = Vec::new();
    for (turn, want) in [
        (0.5, Place::Inside),
        (0.0, Place::Bound),
        (2.0, Place::Outside),
    ] {
        let (got, verdicts) = alone(turn);
        assert_eq!(got, Some(want), "{turn}");
        assert_eq!(verdicts.len(), 1, "one verdict: {verdicts:?}");
        assert!(!said.contains(&verdicts), "told apart: {verdicts:?}");
        said.push(verdicts);

        let bracket = Bracket::open();
        let outer = read_in_turn(StandIn::Another, [true, false], |asks| {
            Ok::<_, core::convert::Infallible>(if asks {
                assert_eq!(alone(turn).0, Some(want));
                let pose = (vec![0.0, 1.0], false, (turn, 1.0, (0.0, 0.0, 0.0)));
                assert_eq!(read::<f64>(0.0, &pose), Some(want));
                Err(Ended {
                    ending: AttemptEnd::Unread,
                    report: (),
                })
            } else {
                Ok(Sign::Positive)
            })
        });
        assert!(matches!(outer, Ok(Ok(Sign::Positive))));
        let left = bracket.finish();
        assert_eq!(left.verdicts.len(), 1, "the outer answer alone: {left:?}");
        assert!(
            left.escalations.is_empty() && left.marks.is_empty(),
            "{left:?}"
        );
    }
}

/// A fan that goes more than once round: a point in band of its first ray, which
/// its first wedge leaves undecided, is inside its last.
#[test]
fn a_wedge_that_holds_a_point_answers_past_one_in_band() {
    let across = (0.0, 5.0 * Tol::witness().eps(), 0.0);
    let read = |rays: &[f64]| read::<f64>(0.0, &(rays.to_vec(), false, (0.0, 1.0, across)));
    assert_eq!(read(&[0.0, 2.0]), None, "in band alone");
    assert_eq!(read(&[0.0, 2.0, 4.0, 6.5]), Some(Place::Inside));
}

#[path = "../review_place.rs"]
mod review;
