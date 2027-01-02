//! Rows of the reading of two parts, on the walls of two M6 x 1 threads, one
//! in the other: the outer is the inner drawn `FIT` farther from the axis. Its
//! flanks lean by 30 degrees off square, so they stand `FIT/√3` from the
//! inner's along the axis and touch where the one is moved or turned by that
//! much. What is asked of a body's flat ends is `sweep`'s
//! (`a_bolt_in_its_hole_is_told_from_one_that_crosses_it`).

use geom::ApproxSurface;
use geom_core::{RigidMotion, Vec3};

use super::super::rows::{Joined, P, Piece, band, leaning, m6, outline, swept, swept_about};
use super::*;

/// How much farther from the axis the outer thread is drawn.
const FIT: f64 = 0.1e-3;
/// How far its flanks stand from the inner's along the axis.
fn slack() -> f64 {
    FIT / 3.0_f64.sqrt()
}

fn wider() -> Vec<Piece> {
    let (r, low) = (3.0e-3 + FIT, 3.0e-3 - 0.541_265_877e-3 + FIT);
    let at = [(r, 0.0), (r, 0.125), (low, 0.4375), (low, 0.6875), (r, 1.0)];
    outline(&at.map(|(r, h)| (r, h * P)))
}

/// The motion that turns by `spin` about the world's `z`, leans by `lean` about
/// its `x`, and moves by `by`.
fn placed(spin: f64, lean: f64, by: (f64, f64, f64)) -> RigidMotion<Interval> {
    let i = |x: f64| Interval::from_f64(x);
    let (s, c) = i(spin).sin_cos();
    let (t, d) = i(lean).sin_cos();
    let zero = Interval::zero();
    RigidMotion::squared(
        Point3::new(i(by.0), i(by.1), i(by.2)),
        Vec3::new(zero, zero - t, d),
        Vec3::new(c, s * d, s * t),
    )
}

/// Whether every wall of the one stands apart from every wall of the other,
/// moved by `at`, whichever of the two is asked first.
fn all_apart(
    inner: &[ApproxSurface<f64>],
    outer: &[ApproxSurface<f64>],
    at: Option<&RigidMotion<Interval>>,
    least: f64,
) -> bool {
    inner.iter().all(|a| {
        let a = Swept::of(a, None).unwrap();
        outer.iter().all(|b| {
            let b = Swept::of(b, at).unwrap();
            let told = walls_apart(&a, &b, least, band());
            assert_eq!(told, walls_apart(&b, &a, least, band()));
            told
        })
    })
}

fn threads(climb: f64, turns: f64) -> [Vec<ApproxSurface<f64>>; 2] {
    [m6(), wider()].map(|section| swept(&section, climb, turns, Joined::Round))
}

/// **A bolt clears its hole until it is turned or moved by its slack**, either
/// hand, however many climbs the one is moved along the other by, and turned
/// past half a turn. Red where the turn between the two is not taken for a
/// climb, is taken by the wrong hand, or where the copies asked are not those
/// that the heights allow.
#[test]
fn a_bolt_clears_its_hole_until_it_is_moved_by_its_slack() {
    for climb in [P, -P] {
        let [bolt, hole] = threads(climb, 3.0);
        for whole in [-7.0, 0.0, 1.0, 4.0] {
            for spin in [0.0, 0.3, 2.9, 3.3, -1.7, 40.0] {
                // What the turn climbs is given back along the axis.
                let even = climb * spin / core::f64::consts::TAU + whole * P;
                for (share, clear) in [
                    (0.0, true),
                    (0.9, true),
                    (-0.9, true),
                    (1.1, false),
                    (-1.1, false),
                ] {
                    let at = placed(spin, 0.0, (0.0, 0.0, even + share * slack()));
                    assert_eq!(
                        all_apart(&bolt, &hole, Some(&at), 0.0),
                        clear,
                        "climb {climb:e}, {whole} climbs, turned {spin}, moved {share} of the slack"
                    );
                }
            }
        }
    }
}

/// **The distance that is asked for is the walls' own**: the flanks stand half
/// of the fit apart square to themselves. Red where it is not asked, or asked
/// of the section as if the walls stood as far apart as its curves.
#[test]
fn the_least_distance_asked_is_the_walls_own() {
    let [bolt, hole] = threads(P, 2.0);
    assert!(all_apart(&bolt, &hole, None, 0.45 * FIT));
    assert!(!all_apart(&bolt, &hole, None, 0.5 * FIT));
}

/// **An axis that is off, or leans, is charged by what it moves the wall**: a
/// bolt that lies to one side of its hole by less than the gap is clear, and by
/// more is not told. Red where either charge is left out, as the seated wall is
/// clear at any.
#[test]
fn an_axis_that_is_off_is_charged_by_how_far() {
    let [bolt, hole] = threads(P, 3.0);
    // The gap square to the flanks is half the fit.
    for (share, clear) in [(0.4, true), (0.55, false)] {
        for (x, y) in [(1.0, 0.0), (-0.6, 0.8)] {
            let by = share * FIT;
            let at = placed(0.0, 0.0, (x * by, y * by, 0.0));
            assert_eq!(
                all_apart(&bolt, &hole, Some(&at), 0.0),
                clear,
                "{share}, {x}"
            );
        }
        // About the middle of its heights, its far ends move by the lean.
        let far = (3.1e-3_f64.powi(2) + 1.5e-3_f64.powi(2)).sqrt();
        let lean = share * FIT / far / 2.0_f64.sqrt();
        let (s, c) = lean.sin_cos();
        let at = placed(0.0, lean, (0.0, 1.5e-3 * s, 1.5e-3 * (1.0 - c)));
        assert_eq!(
            all_apart(&bolt, &hole, Some(&at), 0.0),
            clear,
            "leans, {share}"
        );
    }
}

/// **A bolt put in from the other end stands as it did**: a screw is its own
/// image under a half turn of its axis. Red where the two axes are taken to
/// point one way.
#[test]
fn a_bolt_turned_end_for_end_is_read() {
    let [bolt, hole] = threads(P, 3.0);
    // The section is its own image about the middle of its crest, a sixteenth of
    // a climb up, and the half turn is about the world's `x`.
    for sixteenth in 0..16 {
        let up = f64::from(sixteenth) / 16.0 * P;
        let i = |x: f64| Interval::from_f64(x);
        let over = RigidMotion::squared(
            Point3::new(i(0.0), i(0.0), i(up)),
            Vec3::new(i(0.0), i(0.0), i(-1.0)),
            Vec3::new(i(1.0), i(0.0), i(0.0)),
        );
        let clear = (up - P / 8.0).abs() < slack();
        assert_eq!(all_apart(&bolt, &hole, Some(&over), 0.0), clear, "{up:e}");
    }
}

/// **Threads of another pitch or hand are parted by their distances from the
/// axis alone**: a hole that clears the crest is told clear, and one that the
/// crest reaches into is not. Red where the difference of the climbs is not
/// charged.
#[test]
fn another_pitch_or_hand_is_parted_by_the_radii_alone() {
    let bolt = swept(&m6(), P, 3.0, Joined::Round);
    for climb in [1.25 * P, 1.01 * P, -P] {
        let hole = swept(&wider(), climb, 3.0, Joined::Round);
        assert!(!all_apart(&bolt, &hole, None, 0.0), "{climb:e}");
        let out: Vec<Piece> = {
            let (r, low) = (4.0e-3, 3.1e-3);
            let at = [(r, 0.0), (r, 0.125), (low, 0.4375), (low, 0.6875), (r, 1.0)];
            outline(&at.map(|(r, h)| (r, h * climb.abs())))
        };
        let clear = swept(&out, climb, 3.0, Joined::Round);
        assert!(all_apart(&bolt, &clear, None, 0.0), "{climb:e}");
    }
}

/// **Each start of a thread of two starts is asked**: a bolt of two starts in a
/// hole of two, whose flanks come every half climb. Red where a wall is taken
/// to hold for its neighbour's start.
#[test]
fn two_starts_are_each_asked() {
    let two = |section: Vec<Piece>| {
        // The same outline twice over in one climb of twice the pitch.
        let up = |c: &Piece| {
            let geom::Curve3::Line(line) = &c.0 else {
                panic!("a line")
            };
            let origin = Point3::new(line.origin.x, line.origin.y, line.origin.z + P);
            (geom::Curve3::line(origin, line.dir), c.1)
        };
        let next: Vec<_> = section.iter().map(up).collect();
        let whole: Vec<_> = section.into_iter().chain(next).collect();
        swept(&whole, 2.0 * P, 1.5, Joined::Round)
    };
    let (bolt, hole) = (two(m6()), two(wider()));
    for (moved, clear) in [
        (0.0, true),
        (P, true),
        (0.5 * P, false),
        (1.1 * slack(), false),
    ] {
        let at = placed(0.0, 0.0, (0.0, 0.0, moved));
        assert_eq!(all_apart(&bolt, &hole, Some(&at), 0.0), clear, "{moved:e}");
    }
}

/// **About an axis that is no coordinate one, off the origin, it is the same
/// answer.** Red where the seating's own rounding is charged as a lean, or
/// where a frame's numbers are read in the other's.
#[test]
fn a_leaning_pair_is_answered_as_an_upright_one() {
    let (frame, section) = leaning(&m6());
    let (_, out) = leaning(&wider());
    let bolt = swept_about((frame, &section), P, 3.0, Joined::Round);
    let hole = swept_about((frame, &out), P, 3.0, Joined::Round);
    assert!(all_apart(&bolt, &hole, None, 0.45 * FIT));
    let by = frame.axis() * (1.1 * slack());
    let off = Vec3::new(by.x, by.y, by.z).map(Interval::from_f64);
    let moved = RigidMotion::identity().translated(off).unwrap();
    assert!(!all_apart(&bolt, &hole, Some(&moved), 0.0));
}
