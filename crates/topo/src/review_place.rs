//! Review only: fans whose rays move, needles, and readings over a slack.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::super::{Place, Reading, Sector};
use crate::review_trial::{WIDTHS, both, by};
use geom_core::test_support::members::{self, Off, off};
use geom_core::{Decide, Point3, Tol, Vec3};

#[derive(Debug)]
struct Pose {
    /// Each ray: its turn, its reach, and how far it moves across.
    rays: Vec<(f64, f64, Off)>,
    closed: bool,
    at: (f64, f64, Off, Off),
    slack: Option<Off>,
}

fn read<T: Decide>(p: T, pose: &Pose) -> Option<Place> {
    let put = |turn: f64, reach: T, across: T| {
        let (sin, cos) = turn.sin_cos();
        let along = Vec3::new(T::from_f64(cos), T::from_f64(sin), T::zero());
        let left = Vec3::new(T::from_f64(-sin), T::from_f64(cos), T::zero());
        Point3::origin() + along * reach + left * across
    };
    let ray = |&(turn, reach, across): &(f64, f64, Off)| put(turn, T::from_f64(reach), off(p, across));
    let sector = Sector {
        outward: Vec3::unit_z(),
        apex: Point3::origin(),
        wedges: pose.rays.windows(2).map(|w| (ray(&w[0]), ray(&w[1]))).collect(),
        closed: pose.closed,
    };
    let (turn, reach, across, ahead) = pose.at;
    let at = put(turn, T::from_f64(reach) + off(p, ahead), off(p, across));
    let band = members::band(Tol::witness());
    let rd = match pose.slack {
        Some(s) => Reading::apart(band, off(p, s).abs()),
        None => Reading::plain(band),
    };
    sector.place(Point3::origin(), at, rd).ok()
}

fn rows(slacked: bool, seed: u64) {
    let sides = both(
        if slacked { "place over a slack" } else { "place" },
        (seed, 30_000),
        &WIDTHS,
        |draw, _| {
            let fans: [&[f64]; 7] = [
                &[0.0, 1.0],
                &[0.0, 0.7, 2.0],
                &[0.0, 1.5, 3.0, 4.0],
                &[0.0, 2.0, 4.0, 6.5],
                &[0.0, 1e-9],
                &[0.0, 3.0, 3.000_000_01],
                &[0.0, 2.1, 4.2, core::f64::consts::TAU],
            ];
            let which = draw.pick(&[0usize, 1, 2, 3, 4, 5, 6]);
            let still = (0.0, 0.0, 0.0);
            let rays: Vec<_> = fans[which]
                .iter()
                .map(|&t| {
                    let m = if draw.pick(&[true, false]) { by(draw, 0.0) } else { still };
                    (t, draw.pick(&[1.0, 0.5, 3.0]), if which == 6 { still } else { m })
                })
                .collect();
            let turns: Vec<f64> = rays.iter().map(|r| r.0).collect();
            let at = draw.pick(&turns) + draw.pick(&[0.0, 0.0, 0.0, core::f64::consts::PI]);
            let near = draw.pick(&[1.0, 1.0, 0.3, 0.0]);
            let ahead = if near == 0.0 { by(draw, 0.0) } else { still };
            Pose {
                rays,
                closed: which == 6,
                at: (at, near, by(draw, 0.0), ahead),
                slack: slacked.then(|| by(draw, 0.0)),
            }
        },
        read,
        read,
    );
    let new = &sides[0];
    assert_eq!((new.wrong, new.refused, new.parted, new.silent), (0, 0, 0, 0), "{:?}", new.shown);
}

#[test]
fn review_place_plain() {
    rows(false, 11);
}

#[test]
fn review_place_slack() {
    rows(true, 12);
}
