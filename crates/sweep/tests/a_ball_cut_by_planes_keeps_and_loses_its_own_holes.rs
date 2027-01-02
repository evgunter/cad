//! **A ball cut by a plane keeps the holes on the side it keeps, and only
//! those.** The plane's circle crosses no edge of a ball whose seam runs
//! clear of it, so the ball is cut along a meridian first, and a hole that
//! the meridian's piece holds has to go with that piece. A hole left behind
//! goes away with the other side of the plane: the result is a sound body of
//! the wrong set, and no tier has anything to find in it.
//!
//! Each cut is asked at four poles, which place the ball's seam and no part of
//! the shape, and held to tier 3, tier 3′ and the closed-form volume.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled, brick, finished, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanResult};

use crate::common::oracles::{ball_lens, ball_volume, cap_volume};

type Solid = AtRestBody<f64>;

const X: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
const Y: Vec3<f64> = Vec3::new(0.0, 1.0, 0.0);
const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);

/// The poles of every ball here: three square to each other, two of them in
/// the cuts' planes and one square to those, and one aslant.
const POLES: [(&str, Vec3<f64>); 4] = [
    ("x", X),
    ("y", Y),
    ("z", Z),
    ("aslant", Vec3::new(0.48, 0.6, 0.64)),
];

/// The radius of a dimple's ball, whose middle is on the unit ball.
const DIMPLE: f64 = 0.2;
/// The radius of the blind hole.
const BORE: f64 = 0.15;

fn tol() -> Tol {
    Tol::witness()
}

/// One cut across `y`: what is kept.
#[derive(Clone, Copy, Debug)]
enum Keep {
    /// `y ≤ at`, by a difference.
    Below(f64),
    /// `y ≥ at`, by a meet.
    Above(f64),
}

/// `out` as a body at tiers 3 and 3′.
fn body_of(what: &str, out: Result<BooleanResult<f64>, BooleanError>) -> Solid {
    let out = match out {
        Ok(BooleanResult::Body(out)) => out,
        other => panic!("{what}: wanted a body, got {other:?}"),
    };
    topo::validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
    topo::validate_pseudomanifold(&out.body, out.contacts(), tol())
        .unwrap_or_else(|e| panic!("{what}: tier 3′: {e:?}"));
    out.body
}

/// A ball of radius [`DIMPLE`] about `(−0.48, y, 0.36)`, on the unit ball
/// for `y = ±0.8`.
fn dimple(y: f64, pole: Vec3<f64>) -> Solid {
    let ball = ball_poled(DIMPLE, Vec3::new(-0.48, y, 0.36), pole, tol());
    finished("a dimple", ball, tol())
}

/// The drum of radius [`BORE`] along `(−0.367, 0.878, 0.309)`, from 0.5 to
/// 1.5 of the origin: it bores a blind hole into the unit ball, all of it
/// above `y = 0.3`.
fn blind_hole() -> Solid {
    let p = |x, y| (Point2::new(x, y), 0.0);
    let drum = revolved_about_y(
        vec![p(0.0, 0.5), p(BORE, 0.5), p(BORE, 1.5), p(0.0, 1.5)],
        Revolution::Full,
        tol(),
    );
    let turn = |axis, by| Affine3::rotation_about_axis(Point3::origin(), axis, by);
    let place = geom_core::test_support::rigid(&(turn(Y, 0.7) * turn(Z, 0.5)), tol());
    let drum = finished("a drum", drum, tol());
    let placed = topo::transform_rigid(&drum, &place).expect("the drum turns");
    finished("a blind hole", placed, tol())
}

/// `ball` cut by each of `cuts` in turn holds `want`.
fn assert_cuts(what: &str, ball: &Solid, cuts: &[Keep], want: f64) {
    let kept = cuts.iter().fold(ball.clone(), |body, &cut| {
        let (Keep::Below(at) | Keep::Above(at)) = cut;
        let over = brick::<f64>((-6.0, 6.0), (at, 6.0), (-6.0, 6.0), tol());
        let over = finished("the space over a plane", over, tol());
        let what = format!("{what}, {cut:?} of {cuts:?}");
        match cut {
            Keep::Below(_) => body_of(&what, topo::subtract(&body, &over, tol())),
            Keep::Above(_) => body_of(&what, topo::intersect(&body, &over, tol())),
        }
    });
    let read = topo::test_support::pinned_volume(what, &kept, tol());
    let slack = read.volume_pad.min(1e-6) + 1e-9 * want;
    assert!(
        (read.volume - want).abs() <= slack,
        "{what}, {cuts:?}: volume {}, not {want} within {slack}",
        read.volume
    );
}

/// The unit ball poled along `pole`, less `holes`.
fn holed(what: &str, pole: Vec3<f64>, holes: &[Solid]) -> Solid {
    let ball = finished("a ball", ball_poled(1.0, Vec3::zero(), pole, tol()), tol());
    holes
        .iter()
        .fold(ball, |b, h| body_of(what, topo::subtract(&b, h, tol())))
}

/// The unit ball's part between `y = from` and `y = to`.
fn slice(from: f64, to: f64) -> f64 {
    ball_volume(1.0) - cap_volume(1.0, 1.0 + from) - cap_volume(1.0, 1.0 - to)
}

/// **A dimple above the cuts, one below them, and both**: one plane, or two in
/// either order. Red at the poles `x` and `z` where the meridian's
/// cut leaves a ring on the old piece: one plane at 0.2 then fills the lower
/// dimple in (2.714336 for 2.698838), and the slice from −0.2 to 0.2 comes out
/// as the ball below 0.2.
#[test]
fn a_dimpled_ball_cut_by_planes_keeps_the_dimples_on_its_side() {
    use Keep::{Above, Below};
    let bite = ball_lens(1.0, DIMPLE, 1.0);
    for (name, pole) in POLES {
        let (up, down) = (dimple(0.8, pole), dimple(-0.8, pole));
        let what = format!("dimples above and below, poled on {name}");
        let both = holed(&what, pole, &[up.clone(), down.clone()]);
        assert_cuts(&what, &both, &[Below(0.2)], slice(-1.0, 0.2) - bite);
        assert_cuts(&what, &both, &[Above(0.2)], slice(0.2, 1.0) - bite);
        for cuts in [[Above(-0.5), Below(0.5)], [Below(0.5), Above(-0.5)]] {
            assert_cuts(&what, &both, &cuts, slice(-0.5, 0.5));
        }

        let what = format!("a dimple above, poled on {name}");
        let above = holed(&what, pole, &[up]);
        let cuts = [Above(-0.2), Below(0.2)];
        assert_cuts(&what, &above, &cuts, slice(-0.2, 0.2));
        let cuts = [Above(-0.2), Above(0.2)];
        assert_cuts(&what, &above, &cuts, slice(0.2, 1.0) - bite);

        let what = format!("a dimple below, poled on {name}");
        let below = holed(&what, pole, &[down]);
        let cuts = [Below(0.2), Below(-0.2)];
        assert_cuts(&what, &below, &cuts, slice(-1.0, -0.2) - bite);
        let cuts = [Below(0.2), Above(-0.2)];
        assert_cuts(&what, &below, &cuts, slice(-0.2, 0.2));
    }
}

/// **A blind hole above the cuts.** Red at the pole `z` where the meridian's
/// cut leaves a ring on the old piece: the slice from −0.2 to 0.2 comes out as
/// the ball below 0.2.
#[test]
fn a_drilled_ball_cut_by_planes_keeps_the_hole_on_its_side() {
    use Keep::{Above, Below};
    // The hole's wall runs from 0.5 to where it meets the ball, and the
    // ball's own cap closes it there.
    let rim = (1.0 - BORE.powi(2)).sqrt();
    let bored = PI * BORE.powi(2) * (rim - 0.5) + cap_volume(1.0, 1.0 - rim);
    for (name, pole) in POLES {
        let what = format!("a blind hole above, poled on {name}");
        let ball = holed(&what, pole, &[blind_hole()]);
        assert_cuts(&what, &ball, &[Below(0.2)], slice(-1.0, 0.2));
        assert_cuts(&what, &ball, &[Above(0.2)], slice(0.2, 1.0) - bored);
        let cuts = [Above(-0.2), Below(0.2)];
        assert_cuts(&what, &ball, &cuts, slice(-0.2, 0.2));
        let cuts = [Above(-0.2), Above(0.2)];
        assert_cuts(&what, &ball, &cuts, slice(0.2, 1.0) - bored);
    }
}

/// **A ball with no hole, cut twice**: the first cut's rim is the ring the
/// second has to place. Red at the pole `z` where the meridian's cut leaves it
/// on the old piece: the cap above 0.2 refuses `SectionLoopMixed`.
#[test]
fn a_whole_ball_cut_twice_builds_every_part() {
    use Keep::{Above, Below};
    for (name, pole) in POLES {
        let what = format!("a whole ball, poled on {name}");
        let ball = holed(&what, pole, &[]);
        for (cuts, from, to) in [
            ([Above(-0.2), Below(0.2)], -0.2, 0.2),
            ([Below(0.2), Above(-0.2)], -0.2, 0.2),
            ([Above(-0.2), Above(0.2)], 0.2, 1.0),
            ([Below(0.2), Below(-0.2)], -1.0, -0.2),
        ] {
            assert_cuts(&what, &ball, &cuts, slice(from, to));
        }
    }
}
