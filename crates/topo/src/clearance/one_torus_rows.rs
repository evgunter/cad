//! **Two faces on one torus record read apart round its tube** ([`one_torus`],
//! [`tube_chord`]).

use core::f64::consts::{PI, TAU};

use geom_core::{Tol, Vec3};

use super::*;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the run's band")
}

/// The ring torus `(2, minor)` in a frame along none of the world's axes, and
/// off its origin.
fn torus(minor: f64) -> Surface<f64> {
    let axis = Vec3::new(0.4, -0.7, 0.6).normalize();
    let across = axis.cross(Vec3::new(1.0, 0.0, 0.0)).normalize();
    Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.3, -1.2, 0.7), axis, across),
        ring: geom::RingTorus::fixture(2.0, minor, Tol::witness()),
    }
}

fn lifted(s: &Surface<f64>) -> Surface<Interval> {
    s.fixture_at(geom_core::lift::Embed)
}

/// The two cells' tube angles `a` and `b` read on the torus `(2, minor)`, from
/// below.
fn chord(minor: f64, a: (f64, f64), b: (f64, f64)) -> f64 {
    let gap = tube_chord(&lifted(&torus(minor)), a, b).expect("a ring torus");
    gap.ends().expect("a certified gap").lo()
}

/// **The chord is never past the distance, and is met where the azimuths meet**
/// ([`tube_chord`], a counterexample search: the seed varies and is logged, the
/// count rides `CAD_FUZZ_EFFORT`): random pairs of cells on tori from two bands
/// thin to nearly a horn, turned and moved, sampled at their corners and between. No two
/// sampled points stand closer than the chord; and of the two angles nearest each
/// other, at one azimuth, the points stand at it to a rounding. Red if the sine is
/// taken of the whole angle, or the chord of any circle but the tube's.
#[test]
fn a_tubes_chord_is_the_least_distance_of_two_cells_angles() {
    let mut rng = test_utils::fuzz::start("one_torus_chord");
    let mut apart = 0;
    for case in 0..test_utils::fuzz::scaled(300) {
        let minor = [2.0 * band().escalate(), 0.01, 0.5, 1.9][case % 4];
        let s = torus(minor);
        let mut span = |most: f64| {
            let (lo, wide) = (rng.range(-7.0, 7.0), rng.range(0.0, most));
            (lo, lo + wide)
        };
        let (ua, ub, a, b) = (span(0.5), span(0.5), span(1.5), span(1.5));
        let least = chord(minor, a, b);
        assert!(
            (0.0..=2.0 * minor * (1.0 + 1e-12)).contains(&least),
            "{least}"
        );
        let on = |(lo, hi): (f64, f64), k: i32| lo + (hi - lo) * f64::from(k) / 4.0;
        // The points are placed by adding numbers of the torus's own size.
        let rounding = 1e-14;
        let mut met = f64::INFINITY;
        for (i, j) in (0..=4).flat_map(|i| (0..=4).map(move |j| (i, j))) {
            let (va, vb) = (on(a, i), on(b, j));
            for (k, l) in [(0, 0), (4, 0), (0, 4), (2, 2)] {
                let d = (s.eval(on(ua, k), va) - s.eval(on(ub, l), vb)).norm();
                assert!(
                    d >= least - rounding,
                    "case {case}: {d} under {least}, angles {va} and {vb} ({})",
                    test_utils::fuzz::replay()
                );
            }
            met = met.min((s.eval(ua.0, va) - s.eval(ua.0, vb)).norm());
        }
        if least > 0.0 {
            apart += 1;
            // Between zeros of the sine its least is at the ends of the range,
            // which the corners are.
            assert!(
                met <= least + rounding,
                "case {case}: the nearest stand at {met}, read at {least} ({})",
                test_utils::fuzz::replay()
            );
        }
    }
    assert!(apart > 50, "cells apart: {apart}");
}

/// **Angles that meet read no gap, by whole turns too** ([`tube_chord`]): one
/// angle in both, two ranges that touch, that overlap, and either a turn or two
/// away; and a hair of a gap reads as one, across the join as within the turn. Red
/// if the difference is not taken round the tube.
#[test]
fn tube_angles_that_meet_by_whole_turns_read_no_gap() {
    for turns in [-2.0, -1.0, 0.0, 1.0, 2.0] {
        let by = |(lo, hi): (f64, f64)| (lo + turns * TAU, hi + turns * TAU);
        for (a, b) in [
            ((1.0, 1.0), (1.0, 1.0)),
            ((0.0, 1.0), (1.0, 2.0)),
            ((-0.2, 0.3), (0.1, 3.0)),
        ] {
            assert!(chord(0.5, a, by(b)) <= 1e-15, "{a:?}, {b:?}, {turns} turns");
            assert!(chord(0.5, by(b), a) <= 1e-15, "{b:?}, {a:?}, {turns} turns");
        }
        let gap = chord(0.5, (PI - 0.2, PI), by((-PI + 0.1, -PI + 0.3)));
        assert!(
            (gap - (0.05_f64).sin()).abs() < 1e-12,
            "{gap}, {turns} turns"
        );
    }
}

/// **Only a ring torus has a tube's chord** ([`tube_chord`]): a spindle's sheet,
/// where `ρ` falls to zero and two points of one angle may stand on two sides of
/// the axis, and a cylinder and a sphere, have none.
#[test]
fn a_spindle_a_cylinder_and_a_sphere_have_no_tube_chord() {
    let frame = geom::Frame::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let radius = geom::Radius::fixture(0.5, Tol::witness());
    let sheet = geom::SpindleSheet::fixture(0.3, 0.5, Tol::witness());
    for s in [
        Surface::Spindle { frame, sheet },
        Surface::Cylinder { frame, radius },
        Surface::Sphere { frame, radius },
    ] {
        let read = tube_chord(&lifted(&s), (0.0, 0.1), (1.0, 1.1));
        assert!(read.is_none(), "{:?}: {read:?}", s.kind());
    }
}

/// **The pair is read apart only past the band, on one record, of two faces read
/// at home** ([`one_torus`]): two windows of one face set on a torus, the second
/// given another face's key, since the reading takes of a window its surface, its
/// record and how it is read; and the cells' angles a gap apart. Past the band by a
/// tenth the pair is read; at the band and at half of it, whatever the azimuths,
/// it is not. And a pair read otherwise is not where the two are one face, the
/// record is another, or either cell is capped. Red if any one of those checks is
/// dropped.
#[test]
fn two_faces_on_one_torus_are_read_apart_only_past_the_band_and_on_one_record() {
    let sheet = crate::boxes::sphere_rect_rows::sphere_zone_sheet;
    let (body, face) = sheet((0.3, 1.9), (-0.5, 0.5), Tol::witness());
    let on_torus = |body| {
        let mut w =
            window_of(body, face, Which::First, None, super::witness_band()).expect("the window");
        w.surface = lifted(&torus(0.5));
        w
    };
    let window = || on_torus(&body);
    let x = window();
    let other = || {
        let mut y = window();
        y.face = FaceKey::default();
        y
    };
    let read = |x: &Window<'_, f64>, y: &Window<'_, f64>, a: Cell, b: Cell| {
        let task = |a, b| Task {
            k: 0,
            i: 0,
            j: 1,
            pair: CellPair {
                a,
                b,
                depth: 0,
                fresh: false,
            },
            open: Open {
                below: true,
                above: false,
            },
        };
        let first = one_torus(&task(a, b), (x, y), band());
        assert_eq!(
            first,
            one_torus(&task(b, a), (y, x), band()),
            "either face first"
        );
        first
    };
    let y = other();
    let cells = |gap: f64, u: (f64, f64)| {
        let past = 0.5 + 2.0 * (gap).asin();
        (
            Cell::on(&x, (0.2, 0.9), (0.3, 0.5)),
            Cell::on(&y, u, (past, 0.9)),
        )
    };
    let edge = band().escalate();
    for u in [(0.2, 0.9), (0.9, 1.2), (0.4, 0.5)] {
        for (bands, apart) in [(1.1, true), (0.99, false), (0.5, false), (0.0, false)] {
            let (a, b) = cells(bands * edge, u);
            assert_eq!(read(&x, &y, a, b), apart, "{bands} bands apart, {u:?}");
        }
    }
    let (a, b) = cells(0.1, (0.2, 0.9));
    assert!(read(&x, &y, a, b), "a tenth of a metre apart");
    assert!(!read(&x, &window(), a, b), "one face");
    let mut elsewhere = other();
    elsewhere.record = crate::SurfaceKey::default();
    assert!(!read(&x, &elsewhere, a, b), "two records");
    let clone = body.clone();
    let mut copied = on_torus(&clone);
    copied.face = FaceKey::default();
    assert!(!read(&x, &copied, a, b), "one key of two bodies");
    let mut capped = b;
    capped.capped = true;
    assert!(!read(&x, &y, a, capped), "a capped cell");
}
