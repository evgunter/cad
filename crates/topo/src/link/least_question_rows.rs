//! **The least of a link along a segment that touches it, a box against its
//! members** ([`Link::lowest_on`]): the reading goes past what no sector's place
//! says of a point at the apex ([`super::super::Sector::place`]) and answers by
//! the distance. That a member is refused there as the box is leaves nothing on
//! the record, so the least certifies.

use super::*;
use geom_core::k_stats::Bracket;
use geom_core::test_support::members::{self, Draw, Off, draws, off};

/// Whether the edge is a trough, a segment's half, and how far across the
/// edge's face its middle stands.
type Pose = (bool, [f64; 3], Off);

fn least<T: Decide + geom::StoresFoot>(p: T, (trough, half, by): &Pose) -> Option<T> {
    let link = edge::<T>(*trough, 0.0);
    let mid = pt::<T>(0.0, 0.0, 0.0) + vv::<T>(1.0, 0.0, 0.0) * off(p, *by);
    let half = vv::<T>(half[0], half[1], half[2]);
    link.lowest_on((mid + half, mid - half), band()).ok()
}

fn pose(draw: &mut Draw) -> Pose {
    let half = draw.pick(&[
        [-0.5, -0.5, -0.5],
        [0.0, -1.0, 0.0],
        [-1.0, 0.0, 0.0],
        [-1.0, 0.3, 1.0],
        [0.2, 0.4, 0.9],
    ]);
    let by = draw.beside(0.0, 0.3, geom_core::Tol::witness());
    let by = draw.pick(&[by, by, (0.0, 0.0, 0.0)]);
    (draw.pick(&[true, false]), half, by)
}

#[test]
fn a_least_through_an_edge_holds_every_members_and_records_as_they_do() {
    let over = std::cell::Cell::new(None);
    let tally = draws(
        ("least", 0x1127_0008, 3_000),
        |draw| draw.half(geom_core::Tol::witness()),
        pose,
        |p, at| {
            let got = least::<Interval>(p, at);
            over.set(got);
            got.map(|_| ())
        },
        |p, at| {
            let got = least::<f64>(p, at)?;
            let boxed = over.get().expect("a box that answered");
            let (lo, hi) = (boxed.lo(), boxed.hi());
            let slack = 1e-12;
            assert!(
                lo - slack <= got && got <= hi + slack,
                "{at:?}: {got} of {boxed:?}"
            );
            Some(())
        },
    );
    tally.answers_alike("lowest_on", 300);
}

/// At contact, a segment through the edge's own middle: the least is read, and
/// nothing is left open, at the point and over a box that it does not move in.
/// Red where the refusal that every member shares leaves a word.
#[test]
fn a_least_at_contact_leaves_nothing_open() {
    fn open<T: Decide + geom::StoresFoot>(at: &Pose) -> (bool, bool) {
        let bracket = Bracket::open();
        let got = least::<T>(T::zero(), at);
        (got.is_some(), bracket.finish().left_open().any())
    }
    for trough in [false, true] {
        for half in [[-0.5, -0.5, -0.5], [-1.0, 0.0, 0.0], [-1.0, 0.3, 1.0]] {
            let at = (trough, half, (0.0, 0.0, 0.0));
            assert_eq!(open::<f64>(&at), (true, false), "{at:?}");
            assert_eq!(open::<Interval>(&at), (true, false), "{at:?}");
        }
    }
    let _ = members::band(geom_core::Tol::witness());
}
