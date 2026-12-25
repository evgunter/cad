//! **A chart's nappe, read off faces on two cones about one apex**
//! ([`super::group_nappe`]), each corner put at a station of its own: at a
//! point, and over a box against its members.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::cell::Cell;

use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{Stored, cone_cap_into, restate_geometry};
use crate::{Body, FaceKey, Nappe, ReplaceFaceError, group_nappe};
use geom_core::test_support::members::{Draw, Tally, trial};
use geom_core::{Band, Decide, Interval, Tol};

type Cones<T> = (Body<T>, [FaceKey; 2]);

/// Two caps of two cones on one axis, their rims at height one, and their
/// walls.
fn cones<T: Decide + AtRestPolicy>() -> Cones<T> {
    let mut body = Body::<T>::new();
    let walls = [(); 2].map(|()| cone_cap_into(&mut body, 0.5, 1.0, Tol::witness()));
    (body, walls)
}

/// `body` with its four corners, two to a wall, at the stations `at`: every
/// vertex point is restated in arena order, its third coordinate the
/// station.
fn stood<T: Decide>((body, walls): &Cones<T>, at: [T; 4]) -> Cones<T> {
    let mut body = body.clone();
    let met = Cell::new(0);
    restate_geometry(&mut body, |stored, x| {
        if stored != Stored::Point {
            return x;
        }
        let n = met.replace(met.get() + 1);
        if n % 3 == 2 { at[n / 3] } else { x }
    });
    assert_eq!(met.get(), 12, "four corners");
    (body, *walls)
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// **A chart whose faces lie on two sides of its apex is refused wherever a
/// corner stands**: the near corner at the apex, in its band and past it.
#[test]
fn a_chart_across_its_apex_has_no_nappe_wherever_its_corner_stands() {
    let built = cones::<f64>();
    let eps = Tol::witness().eps();
    for near in [0.0, 0.5, 2.0, 5.0, 30.0] {
        let (body, [below, above]) = stood(&built, [-0.7, -0.5, near * eps, 0.7]);
        for faces in [[below, above], [above, below]] {
            let got = group_nappe(&body, &faces, band());
            let in_band = near == 2.0 || near == 5.0;
            assert!(
                match &got {
                    Err(ReplaceFaceError::Escalated { source }) => in_band && source.in_band(),
                    Err(ReplaceFaceError::NappeStraddles { .. }) => !in_band,
                    _ => false,
                },
                "near {near} eps, {faces:?}: {got:?}"
            );
        }
    }
}

/// **A chart on one side answers**, a corner of one face at the apex.
#[test]
fn a_chart_on_one_side_of_its_apex_answers_with_a_corner_at_it() {
    let built = cones::<f64>();
    for (sign, want) in [(1.0, Nappe::Opening), (-1.0, Nappe::Mirror)] {
        let (body, [one, other]) = stood(&built, [0.5, 0.7, 0.0, 0.7].map(|s| s * sign));
        for faces in [[one, other], [other, one]] {
            assert_eq!(group_nappe(&body, &faces, band()).unwrap(), want);
        }
    }
}

/// **A box that answers holds no member that answers otherwise or
/// refuses.** 783 of 2,051 did while a face left undecided was passed over.
#[test]
fn a_chart_read_over_a_box_is_read_so_at_every_member() {
    fn read<T: Decide>(p: T, built: &Cones<T>, at: [(f64, f64); 4]) -> Option<Nappe> {
        let at = at.map(|(c, k)| T::from_f64(c) + T::from_f64(k) * p);
        let (body, walls) = stood(built, at);
        group_nappe(&body, &walls, band()).ok()
    }
    let (f, i) = (cones::<f64>(), cones::<Interval>());
    let mut draw = Draw(0x1050_2007);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    let eps = Tol::witness().eps();
    for _ in 0..5_000 {
        let at = [(); 4].map(|()| (draw.near(Tol::witness()), draw.pick(&[0.0, 0.0, 1.0, -1.0])));
        let half = draw.pick(&[0.1 * eps, 0.6 * eps, 3.0 * eps, 10.0 * eps, 1e-6, 1e-4]);
        trial(
            &mut tally,
            half,
            |p| {
                let got = read(p, &i, at);
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| read(p, &f, at),
            || format!("{at:?} ±{half:e}"),
        );
    }
    eprintln!("group_nappe: {said:?} {tally:?}");
    assert!(
        tally.answered > 200 && said.len() == 3,
        "{said:?} {tally:?}"
    );
    assert_eq!((tally.wrong, tally.refused), (0, 0), "{:?}", tally.shown);
}
