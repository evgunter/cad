//! Rows of the reading along one direction ([`super::apart`]): a span beside
//! a leaning wall's foot, clear of it by less than any box along it is long.
//! The gaps scale with the run's band, and each pose is read as drawn and
//! turned to no axis.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, NurbsSurface};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Band, Interval, Point3, Tol, Vec3};

use super::apart::along;
use super::{Cell, Pair, Path, SpanCarrier};
use crate::krawczyk::norm;
use crate::ssi::enclose::NurbsBoxes;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// As drawn, and turned by 0.7 and by 2 about a line along no axis.
fn turns() -> [Affine3<f64>; 3] {
    [0.0, 0.7, 2.0].map(|by| {
        Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.3, -0.5, 0.81), by)
    })
}

/// A loft's wall over `y = -w(z)`, `w` from 1 at `z` 0 and 1 to 1.2 between,
/// from `x = -w` to `x = w`: it leans out over its foot, `y = -1`, `z = 0`.
fn wall(turn: &Affine3<f64>) -> NurbsSurface<f64> {
    let along = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let up = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = [-1.0, 1.0]
        .into_iter()
        .flat_map(|side| {
            [(1.0, 0.0), (1.4, 0.5), (1.0, 1.0)].map(|(w, z)| Point3::new(side * w, -w, z))
        })
        .map(|p| turn.transform_point(p))
        .collect();
    NurbsSurface::new(along, up, control, vec![1.0; 6]).unwrap()
}

/// The span from `p` to `q`, turned, and its parameters.
fn edge(turn: &Affine3<f64>, p: [f64; 3], q: [f64; 3]) -> (Curve3<f64>, (f64, f64)) {
    let [p, q] = [p, q].map(|[x, y, z]| turn.transform_point(Point3::new(x, y, z)));
    let line = Curve3::Line(geom::Line {
        origin: p,
        dir: geom::stated_direction(q - p),
    });
    (line, (0.0, (q - p).norm()))
}

/// The gaps read, in metres: from a little over what the lean leaves clear of
/// the band to far past it.
fn gaps() -> impl Iterator<Item = f64> {
    [3.0, 10.0, 1e2, 1e3, 1e5]
        .into_iter()
        .map(|of| of * band().escalate())
        .filter(|gap| *gap < 1e-2)
}

/// **An edge beside a wall's foot, or ending beside its corner, is clear of
/// it.** The first runs along the whole foot at the gap; the second stops at
/// the foot's height a gap short of the corner, coming from below, and the
/// third starts there and runs on beside the wall's end.
///
/// *Breaks if* a box is read by the axes alone: the first runs out of boxes.
#[test]
fn an_edge_beside_a_walls_foot_is_clear_of_it() {
    for turn in turns() {
        for gap in gaps() {
            let y = -1.0 - gap;
            for (what, p, q) in [
                ("along the foot", [-1.0, y, 0.0], [1.0, y, 0.0]),
                ("up to the corner", [-1.0, y, -1.0], [-1.0, y, 0.0]),
                (
                    "past the side",
                    [-1.0 - gap, -1.5, 0.0],
                    [-1.0 - gap, 0.5, 0.0],
                ),
            ] {
                let (line, span) = edge(&turn, p, q);
                let got = crate::NurbsLane::<f64>::certified().chart_meetings(
                    &line,
                    span,
                    &wall(&turn),
                    band(),
                );
                assert!(
                    matches!(&got, Ok(found) if found.is_empty()),
                    "{what}, {gap:e} m off: {got:?}"
                );
            }
        }
    }
}

/// **A short span off the wall's corner has that end's meeting and no other**,
/// down to three escalations long.
///
/// *Breaks if* the largest sector an end is tried at is a share of the span
/// alone: on a short one that is less than the ball no box is clear in.
#[test]
fn a_short_span_off_a_walls_corner_keeps_its_end() {
    for turn in turns() {
        for length in gaps() {
            for (what, to) in [
                ("on down the side", [-1.0, -1.0 - length, 0.0]),
                ("off the side", [-1.0 - length, -1.0, 0.0]),
            ] {
                let (line, span) = edge(&turn, [-1.0, -1.0, 0.0], to);
                let got = crate::NurbsLane::<f64>::certified().chart_meetings(
                    &line,
                    span,
                    &wall(&turn),
                    band(),
                );
                assert!(got.is_ok(), "{what}, {length:e} m long: {got:?}");
            }
        }
    }
}

/// **Within the band the same edge refuses**, however its boxes are read.
#[test]
fn an_edge_in_the_band_of_a_walls_foot_refuses() {
    for turn in turns() {
        for of in [0.0, 0.5, 5.0] {
            let y = -1.0 - of * band().zero();
            let (line, span) = edge(&turn, [-1.0, y, 0.0], [1.0, y, 0.0]);
            let got = crate::NurbsLane::<f64>::certified().chart_meetings(
                &line,
                span,
                &wall(&turn),
                band(),
            );
            assert!(got.is_err(), "{of} zeros off: {got:?}");
        }
    }
}

/// **What the reading says is off zero is**: over boxes of the state, from
/// the whole of it to a thousandth, no state's `|F|` is less than its bound.
///
/// *Breaks if* the reading is not taken over its direction's own length, or a
/// column of `J` is left out of it.
#[test]
fn no_state_is_nearer_than_the_reading_says() {
    let mut cleared = 0;
    for turn in turns() {
        let chart = wall(&turn);
        for (p, q) in [
            ([-1.0, -1.1, 0.0], [1.0, -1.1, 0.0]),
            ([-0.4, -2.0, 0.1], [0.7, 0.3, 0.9]),
            ([-1.1, -1.0, -1.0], [-1.1, -1.3, 1.5]),
        ] {
            let (line, (_, end)) = edge(&turn, p, q);
            let carrier = SpanCarrier::of(&line);
            let pair = Pair {
                path: Path::of(&carrier).unwrap(),
                boxes: NurbsBoxes::new(&chart),
                cover: None,
                speeds: [1.0; 3],
            };
            for size in [1.0, 0.25, 1e-3] {
                for at in 0..27_u32 {
                    let side = |k: u32, whole: f64| {
                        let from = f64::from(at / 3_u32.pow(k) % 3) * 0.5 * (1.0 - size) * whole;
                        (from, from + size * whole)
                    };
                    let x = Cell([side(0, end), side(1, 1.0), side(2, 1.0)]);
                    let Some(read) = along(x, &pair.jacobian(x), pair.at(x.mid()), 1e-8) else {
                        continue;
                    };
                    cleared += u32::from(read.off > 0.0);
                    for state in 0..27_u32 {
                        let m = core::array::from_fn(|k| {
                            let (lo, hi) = x.0[k];
                            let step = 3_u32.pow(u32::try_from(k).unwrap());
                            lo + (hi - lo) * f64::from(state / step % 3) / 2.0
                        });
                        let f = geom_core::interval::certified_hi(norm(pair.at(m)));
                        assert!(
                            f >= read.off,
                            "{x:?} reads {:e} off, and {m:?} is nearer",
                            read.off
                        );
                    }
                }
            }
        }
    }
    assert!(cleared > 100, "the reading clears boxes: {cleared}");
}

/// **A bend under what is asked for proposes no cut**, though it is more than
/// the box's linear part sweeps: it hides no gap the reading could show. Past
/// that, the side that bends most is cut, whichever it is.
///
/// Red against: the bend held against the sweep alone.
#[test]
fn a_bend_under_what_is_asked_for_proposes_no_cut() {
    let clear = band().escalate();
    // Over a unit box on the span's middle: a linear part a tenth of `clear`
    // along each axis, and slopes that vary by `bend` along `side`, and by a
    // tenth of that along the others.
    let read = |side: usize, bend: f64| {
        let jac: [[Interval; 3]; 3] = core::array::from_fn(|r| {
            core::array::from_fn(|k| {
                let slope = if r == k { 0.1 * clear } else { 0.0 };
                let half = 0.5 * bend * if k == side { 1.0 } else { 0.1 };
                Interval::from_bounds(slope - half, slope + half)
            })
        });
        let x = Cell([(-1.0, 1.0); 3]);
        along(x, &jac, [super::exact(0.0); 3], clear).unwrap()
    };
    for side in 0..3 {
        let under = read(side, 0.5 * clear);
        assert_eq!(under.cut, None, "{side}, under");
        let over = read(side, 2.0 * clear);
        assert_eq!(over.cut, Some(side), "{side}, over");
        // Zero is in the box, and neither reading says otherwise.
        assert!(under.off < 0.0 && over.off < 0.0, "{side}");
    }
}
