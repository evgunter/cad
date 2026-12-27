//! **A round drill through a leaned post's wall combines with it**: the
//! elliptic wall and the round one cross in curves the march carries, and
//! each result holds the volume that a quadrature of the drill's chords in
//! the post gives.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::a_box_and_a_leaned_wall_combine_as_their_twins::{combine, held, same};
use crate::a_plane_splits_a_leaned_wall::{DISC, LEAN, both, tol};
use crate::a_round_wall_clear_of_a_leaned_one_combines::{Loop, solid};
use geom_core::{RigidMotion, UnitVec3, Vec3};
use sweep::test_support::finished;
use topo::{AtRestBody, BooleanError};

/// A round bar of radius `r` along `y`, its axis through `(x, z)` and its
/// ends at `y = ±3`.
fn bar(x: f64, z: f64, r: f64) -> AtRestBody<f64> {
    let loop_: &'static [_] = vec![(r, 0.0, 1.0), (-r, 0.0, 1.0)].leak();
    let [bar, _] = both::<f64>(&[loop_], [0.0, 0.0, 6.0]);
    let about_x = UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0));
    let down = RigidMotion::rotation(about_x, FRAC_PI_2).unwrap();
    let down = finished(
        "the bar",
        topo::transform_rigid(&bar, &down).unwrap(),
        tol(),
    );
    let to = RigidMotion::translation(Vec3::new(x, 3.0, z)).unwrap();
    finished("the bar", topo::transform_rigid(&down, &to).unwrap(), tol())
}

/// **What the post and a bar along `y` share**, the bar's ends and the
/// post's caps clear of it: over the bar's section, the length of its chord
/// in the post, whose section at the height `z` is the unit disc about
/// `(0.35z, −0.2z)`. Across the section the chord's integral is closed form;
/// up it, a trapezoid over the section's own angle, whose error falls faster
/// than any power where the bar's strip stays inside the post's.
fn shared(x: f64, z: f64, r: f64) -> f64 {
    let chords = |u: f64| {
        let u = u.clamp(-1.0, 1.0);
        u * (1.0 - u * u).sqrt() + u.asin()
    };
    let n = 1 << 16;
    (0..n)
        .map(|k| {
            let (s, c) = (PI * (f64::from(k) + 0.5) / f64::from(n)).sin_cos();
            let at = z + r * c;
            let mid = x - LEAN[0] / LEAN[2] * at;
            (chords(mid + r * s) - chords(mid - r * s)) * r * s
        })
        .sum::<f64>()
        * (TAU / 2.0)
        / f64::from(n)
}

/// **A drill through the post**: the post less it is the post less the
/// chords.
///
/// Mutant: the elliptic wall's spline chord left out of the ring lane's
/// image (`RingWall::spline_arc`), which refuses the ring.
#[test]
fn a_drill_through_a_leaned_post_holds_its_volume() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let (x, r) = (0.4, 0.3);
    let got = combine(2, &post, &bar(x, 1.0, r)).unwrap();
    let want = PI * LEAN[2] - shared(x, 1.0, r);
    same("drilled", held("drilled", got).volume, (want, 1e-9));
}

/// **One that breaks out of the post's flank**, whose one loop goes round
/// neither wall and crosses the seams of both: what the two share is the
/// chords.
#[test]
fn a_bar_off_a_leaned_posts_flank_holds_its_volume() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let (x, r) = (1.2, 0.35);
    let got = combine(1, &post, &bar(x, 1.0, r)).unwrap();
    same(
        "the flank",
        held("the flank", got).volume,
        (shared(x, 1.0, r), 1e-9),
    );
}

/// **A disc a hair inside a leaned post is told by the length it is in by**:
/// its upper rim comes within a few ε of the wall, too near for the faces to be
/// proved apart, so the rim is read against the wall itself. Forty ε in, it is
/// inside, in a post a hundred wide as in one of a twentieth; three ε in, the
/// rim is undecided in both.
///
/// Mutant: `conic_elliptic`'s floor left as the wall's form and not in metres,
/// which in the slender post reads three ε as sixty, and lets the disc in.
#[test]
fn a_disc_a_hair_inside_a_post_is_told_by_how_far_in_it_is() {
    for wide in [100.0, 0.05] {
        let lean = LEAN.map(|c| wide * c);
        let [post, _] = both::<f64>(&[vec![(wide, 0.0, 1.0), (-wide, 0.0, 1.0)].leak()], lean);
        let (r, z) = (0.5 * wide, (0.9 * wide, wide));
        // The post's section slides along the lean, so the rim at the height
        // the slide ends is the nearer one, on the side it slides from.
        let slide = [lean[0] / lean[2], lean[1] / lean[2]];
        let pace = slide[0].hypot(slide[1]);
        let meet = |hairs: f64| {
            let off = wide - r - hairs * tol().eps();
            let [x, y] = slide.map(|s| s * z.1 - s / pace * off);
            let disc = solid::<f64>(
                &[vec![(x + r, y, 1.0), (x - r, y, 1.0)]],
                z.0,
                [0.0, 0.0, z.1 - z.0],
            );
            combine(1, &post, &disc)
        };
        let what = format!("in a post {wide} wide");
        let want = PI * r * r * (z.1 - z.0);
        same(&what, held(&what, meet(40.0).unwrap()).volume, (want, 0.0));
        let near = meet(3.0);
        assert!(
            matches!(near, Err(BooleanError::CurvedPierceEscalated { .. })),
            "{what}: {near:?}"
        );
    }
}

/// **A pin run through a leaned post along the post's own lean**, and past both
/// its ends, is in it by its length there.
#[test]
fn a_pin_along_a_posts_own_lean_runs_through_it() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let loop_: Loop = vec![(0.5, -0.1, 1.0), (0.1, -0.1, 1.0)];
    let pin = solid::<f64>(&[loop_], -1.0, LEAN.map(|c| 2.0 * c));
    let got = combine(1, &post, &pin).unwrap();
    same(
        "the pin",
        held("the pin", got).volume,
        (PI * 0.04 * LEAN[2], 0.0),
    );
}

/// **Walls that are proved apart combine, whatever their section**: a leaned
/// post and an upright one as wide, whose axes meet far above them both, a pose
/// that has no section yet
/// (`work/lathe/an-elliptic-wall-of-its-partners-width-has-no-bisector.md`).
///
/// Mutant: the interior-loop guard asking the pair's section ahead of the proof
/// that the faces are apart (`ops::walk_pairs`), which refuses.
#[test]
fn a_post_beside_a_leaned_one_as_wide_combines() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let (x, y) = (5.0 * LEAN[0], 5.0 * LEAN[1]);
    let beside: Loop = vec![(x + 1.0, y, 1.0), (x - 1.0, y, 1.0)];
    let beside = solid::<f64>(&[beside], 0.0, [0.0, 0.0, LEAN[2]]);
    let got = combine(0, &post, &beside).unwrap_or_else(|e| panic!("{e}"));
    let want = 2.0 * PI * LEAN[2];
    same("the two", held("the two", got).volume, (want, 0.0));
}
