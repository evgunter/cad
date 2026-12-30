//! **Where a point on a sector's plane lies against the sector, a box against
//! its members** ([`super::Sector::place`]): fans of one to three wedges, open
//! and closed, and a point about one of their rays.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Bracket;
use geom_core::test_support::members::{self, Draw, Off, draws, off};
use geom_core::{Decide, Interval, Point3, Tol, Vec3};

use super::{Place, Reading, Sector};

/// The turn of each of a fan's rays, whether it closes, the turn and the reach
/// of the point, moved across, and the slack it is read over.
type Pose = (Vec<f64>, bool, (f64, f64, Off), Option<Off>);

fn read<T: Decide>(p: T, (rays, closed, (turn, reach, across), slack): &Pose) -> Option<Place> {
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
    let band = members::band(Tol::witness());
    let rd = match slack {
        Some(slack) => Reading::apart(band, off(p, *slack).abs()),
        None => Reading::plain(band),
    };
    sector.place(Point3::origin(), at, rd).ok()
}

/// A fan and a point by a ray of it, ahead on it, behind the apex or at it.
fn pose(draw: &mut Draw) -> Pose {
    let tol = Tol::witness();
    let closed = draw.pick(&[true, false, false]);
    let rays: Vec<f64> = if closed {
        let third = core::f64::consts::TAU / 3.0;
        (0..4).map(|k| f64::from(k) * third).collect()
    } else {
        draw.pick(&[&[0.0, 1.0][..], &[0.0, 0.7, 2.0], &[0.0, 1.5, 3.0, 4.0]])
            .to_vec()
    };
    let behind = draw.pick(&[0.0, 0.0, 0.0, core::f64::consts::PI]);
    let at = (
        draw.pick(&rays) + behind,
        draw.pick(&[1.0, 0.4, 2.0, 0.0]),
        draw.beside(0.0, 0.3, tol),
    );
    let slack = draw.beside(0.0, 0.3, tol);
    let slack = draw.pick(&[None, None, Some(slack)]);
    (rays, closed, at, slack)
}

#[test]
fn a_points_place_in_a_sector_records_what_every_member_records() {
    let half = |draw: &mut Draw| draw.half(Tol::witness());
    let site = ("place", 0x1127_0004, 20_000);
    let tally = draws(site, Tol::witness(), half, pose, read, read);
    tally.holds_beside("place", 2_000);
}

/// **A box refused with nothing left open is refused at every member**
/// ([`super::Unsettled::lost_over_a_box`]), so a reader that goes past the
/// refusal and answers answers as each member does. The refusal is read here as
/// an answer of its own: red where a member answers a box so refused, and where
/// one says of its refusal what the box does not.
#[test]
fn a_box_refused_with_nothing_open_is_refused_at_every_member() {
    let half = |draw: &mut Draw| draw.half(Tol::witness());
    let refused = std::cell::Cell::new(0);
    let over = |p: Interval, at: &Pose| {
        let bracket = Bracket::open();
        let got = read(p, at);
        let log = bracket.finish();
        let nothing = got.is_none() && !log.left_open().any();
        refused.set(refused.get() + usize::from(nothing));
        // Only such boxes are compared.
        nothing.then_some(got)
    };
    let site = ("place refused", 0x1127_0007, 20_000);
    let tally = draws(site, Tol::witness(), half, pose, over, |p, at| {
        Some(read(p, at))
    });
    tally.holds_beside("place, refused", 300);
    assert_eq!(tally.answered, refused.get());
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
    use geom_core::k_stats::{AttemptEnd, Ended, read_in_turn};
    use geom_core::test_support::StandIn;
    let alone = |turn: f64| {
        let bracket = Bracket::open();
        let got = read::<f64>(
            0.0,
            &(vec![0.0, 1.0], false, (turn, 1.0, (0.0, 0.0, 0.0)), None),
        );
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
                let pose = (vec![0.0, 1.0], false, (turn, 1.0, (0.0, 0.0, 0.0)), None);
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
    let read = |rays: &[f64]| read::<f64>(0.0, &(rays.to_vec(), false, (0.0, 1.0, across), None));
    assert_eq!(read(&[0.0, 2.0]), None, "in band alone");
    assert_eq!(read(&[0.0, 2.0, 4.0, 6.5]), Some(Place::Inside));
}
