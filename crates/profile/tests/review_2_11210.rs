//! **Review 2 of PR 11210**: `line_to` a written coordinate against an
//! oracle of its own (the leg solved at `Interval`), over random pens,
//! headings and coordinates of the whole box, and its derivative against
//! differences.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::tolerance::{SESSION_BOX_DIAGONAL, SESSION_BOX_EXTENT};
use geom_core::{Dual64, Interval, Point2, Real, Tol};
use profile::path::program::{Pen, pen};
use profile::path::{HasPos, NoAng, WithIncoming};
use profile::{
    ArcCarrierScalar, AtX, AtY, CoordinateAxis, CoordinateMissed, Open, PartialPath, PathError,
};
use test_utils::fuzz::Rng;

fn tol() -> Tol {
    Tol::witness()
}

/// The leg by the typed door, and where its pen stands after it.
fn run<T: ArcCarrierScalar>(
    axis: CoordinateAxis,
    from: [T; 2],
    way: [T; 2],
    at: T,
) -> Result<[T; 2], PathError<T>> {
    let tip = Open
        .at(Point2::new(from[0], from[1]))
        .toward(way[0], way[1], tol())?;
    let leg = match axis {
        CoordinateAxis::X => tip.line_to(AtX(at), tol())?,
        CoordinateAxis::Y => tip.line_to(AtY(at), tol())?,
    };
    let Ok(Some(Pen { at, .. })) = pen(leg.recorded(), None, tol()) else {
        panic!("a leg end has a pen")
    };
    Ok([at.x, at.y])
}

/// What one draw came to.
#[derive(Default, Debug)]
struct Tally {
    built: u32,
    behind: u32,
    past: u32,
    on_it: u32,
    undecided: u32,
}

#[test]
fn a_leg_is_refused_only_where_the_solved_leg_says_so() {
    let (eps, k) = (tol().eps(), tol().k());
    let mut r = Rng::from_seed(0x11210);
    let mut t = Tally::default();
    for draw in 0..60_000 {
        let size = 10f64.powf(r.range(-3.0, 3.0)).min(SESSION_BOX_EXTENT);
        let from = [r.range(-size, size), r.range(-size, size)];
        // A lean of any size across the coordinate, either way.
        let lean = 10f64.powf(r.range(-12.0, 1.0)) * if r.below(2) == 0 { 1.0 } else { -1.0 };
        let along = if r.below(2) == 0 { 1.0 } else { -1.0 };
        let axis = [CoordinateAxis::X, CoordinateAxis::Y][r.below(2)];
        let i = usize::from(axis == CoordinateAxis::Y);
        let mut way = [along, along];
        way[i] = lean;
        // The coordinate: anywhere, or near the pen, or where the leg is short.
        let gap = match r.below(3) {
            0 => r.range(-size, size),
            1 => lean * r.range(-1.0, 1.0) * size,
            _ => r.range(-20.0, 20.0) * k * eps,
        };
        let at = from[i] + gap;
        let iv = |x: f64| <Interval as Real>::from_f64(x);
        let gap = iv(at) - iv(from[i]);
        let norm = (iv(way[0]) * iv(way[0]) + iv(way[1]) * iv(way[1])).sqrt();
        let len = gap * norm / iv(way[i]);
        let gap = gap.lo().abs().min(gap.hi().abs());
        let what = || format!("draw {draw}: {from:?} along {way:?} to {axis} = {at}, len {len:?}");
        match run(axis, from, way, at) {
            Ok(end) => {
                t.built += 1;
                assert_eq!(end[i].to_bits(), at.to_bits(), "{}", what());
                assert!(gap > eps, "{}", what());
                assert!(len.hi() > 0.0, "{}", what());
                let o = 1 - i;
                let want = iv(from[o]) + gap_other(from[i], at, way, i);
                // The pen is exact here, so the end is within a few
                // roundoffs of the run's length.
                let slack = 1e-14 * (len.hi().abs() + size);
                assert!(
                    want.lo() - slack <= end[o] && end[o] <= want.hi() + slack,
                    "{} ends {end:?}, not {want:?}",
                    what()
                );
            }
            Err(PathError::CoordinateAtDeparture { .. }) => {
                t.on_it += 1;
                assert!(gap <= eps, "{}", what());
            }
            Err(PathError::CoordinateUnreached { missed, .. }) => match missed {
                CoordinateMissed::Behind => {
                    t.behind += 1;
                    assert!(len.hi() < 0.0, "{}", what());
                }
                CoordinateMissed::PastTheBox | CoordinateMissed::OutsideTheBox => {
                    t.past += 1;
                    let outside = missed == CoordinateMissed::OutsideTheBox;
                    assert!(!outside || gap > SESSION_BOX_DIAGONAL, "{}", what());
                    assert!(
                        len.lo() > SESSION_BOX_DIAGONAL || len.hi() < -SESSION_BOX_DIAGONAL,
                        "{}",
                        what()
                    );
                }
            },
            Err(e @ PathError::Escalated { .. }) => {
                t.undecided += 1;
                let near_gap = gap <= k * eps * 1.001;
                // How far the heading's cover of the coordinate over the
                // diagonal stands from the gap, in metres.
                let cover = gap * (SESSION_BOX_DIAGONAL / len.hi().abs() - 1.0);
                let near_box = cover.abs() <= k * eps * 1.001;
                assert!(near_gap || near_box, "{}: {e}", what());
            }
            Err(e) => panic!("{}: {e}", what()),
        }
    }
    let Tally {
        built,
        behind,
        past,
        on_it,
        undecided,
    } = t;
    for (n, what) in [
        (built, "built"),
        (behind, "behind"),
        (past, "past"),
        (on_it, "on it"),
        (undecided, "undecided"),
    ] {
        assert!(n > 100, "{what}: {n}");
    }
}

/// The run's other coordinate over the gap, at `Interval`.
fn gap_other(from: f64, at: f64, way: [f64; 2], i: usize) -> Interval {
    let iv = |x: f64| <Interval as Real>::from_f64(x);
    (iv(at) - iv(from)) * iv(way[1 - i]) / iv(way[i])
}

/// **The derivative in both coordinates is the difference quotient's**,
/// for the pen's two, the heading's two and the coordinate, on headings
/// of every quadrant and lean.
#[test]
fn a_dual_end_is_its_difference_quotient() {
    let mut r = Rng::from_seed(0xD0A1);
    let mut compared = 0;
    for _ in 0..4_000 {
        let axis = [CoordinateAxis::X, CoordinateAxis::Y][r.below(2)];
        let i = usize::from(axis == CoordinateAxis::Y);
        let from = [r.range(-3.0, 3.0), r.range(-3.0, 3.0)];
        let mut way = [r.range(-2.0, 2.0), r.range(-2.0, 2.0)];
        if way[i].abs() < 0.05 {
            way[i] = 0.05;
        }
        let at = from[i] + way[i] * r.range(0.2, 2.0);
        let args = [from[0], from[1], way[0], way[1], at];
        let f = |a: [f64; 5]| run(axis, [a[0], a[1]], [a[2], a[3]], a[4]).unwrap();
        for seed in 0..5 {
            let v = |j: usize| {
                if j == seed {
                    Dual64::variable(args[j])
                } else {
                    Dual64::from_f64(args[j])
                }
            };
            let got = run(axis, [v(0), v(1)], [v(2), v(3)], v(4)).unwrap();
            let h = 1e-6 * args[seed].abs().max(0.05);
            let (mut up, mut down) = (args, args);
            up[seed] += h;
            down[seed] -= h;
            let (up, down) = (f(up), f(down));
            for c in 0..2 {
                let fd = (up[c] - down[c]) / (2.0 * h);
                let d = got[c].deriv;
                assert!(
                    (fd - d).abs() <= 1e-5 * d.abs().max(1.0),
                    "{axis}, arg {seed}, coordinate {c}: {d} against {fd} at {args:?}"
                );
                compared += 1;
            }
            let own = if seed == 4 { 1.0 } else { 0.0 };
            assert_eq!(got[i].deriv, own, "{axis}, arg {seed}: exact");
        }
    }
    assert_eq!(compared, 40_000);
}

/// **A leg to a coordinate rides the straight run it continues.** One
/// target lands `0.8·ε` to one side of the run, and one past the leg `1.6·ε`:
/// undecided against the run's line, and within the band of a line begun at
/// the leg's own pen.
///
/// *Breaks if* `line_to_coordinate` begins a run at its own pen.
#[test]
fn a_leg_to_a_coordinate_hands_on_the_run_it_rides() {
    let off = 0.8 * tol().eps();
    let run = Open
        .at(Point2::new(0.0, 0.0))
        .toward(1.0, 0.0, tol())
        .unwrap()
        .line_to(Point2::new(1.0, off), tol())
        .unwrap()
        .tangent()
        .line_to(AtX(2.0), tol())
        .unwrap()
        .tangent();
    match run.line_to(Point2::new(3.0, 2.0 * off), tol()) {
        Err(PathError::Escalated { gate, .. }) => {
            assert_eq!(gate, profile::Gate::PathContinuationTargetOffset);
        }
        other => panic!("1.6·ε off the run's line, and taken: {other:?}"),
    }
}

/// **A slanted leg to a coordinate stores the stride it ran**, as
/// `line(len)`'s does, and not the chord read back from its ends. A leg
/// from the origin runs `(len·c)/c`, which is `len` to the bit in most
/// draws; there the two doors store one leg.
///
/// *Breaks if* `line_to_coordinate` hands no stride on.
#[test]
fn a_slanted_leg_stores_the_stride_it_ran() {
    let home = |tip: PartialPath<f64, HasPos<WithIncoming>, NoAng>| {
        let tip = tip.line_to(Point2::new(-3.0, 9.0), tol()).unwrap();
        format!("{:?}", tip.line_to(profile::Start, tol()).unwrap().loop_)
    };
    let mut r = Rng::from_seed(0x57);
    let (mut same, mut other) = (0, 0);
    for _ in 0..400 {
        let way = [r.range(0.1, 1.0), r.range(0.1, 1.0)];
        let len = r.range(0.5, 5.0);
        let off = || {
            Open.at(Point2::new(0.0, 0.0))
                .toward(way[0], way[1], tol())
                .unwrap()
        };
        let by_length = off().line(len, tol()).unwrap();
        let Ok(Some(Pen { at, .. })) = pen(by_length.recorded(), None, tol()) else {
            panic!("a leg end has a pen")
        };
        if home(off().line_to(AtX(at.x), tol()).unwrap()) == home(by_length) {
            same += 1;
        } else {
            other += 1;
        }
    }
    println!("same {same}, other {other}");
    assert!(same > 300, "{same} alike, {other} not");
}
