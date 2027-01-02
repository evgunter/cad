//! **A window that the walk refused, read at the distance's one turning
//! point** ([`turned`]), on a sphere or a round wall, where the walk steps the
//! distance `δ` itself.
//!
//! The walk refuses a piece that it shows neither clear nor monotone at its
//! least width, so a window is a stretch of the conic where `δ` turns beside
//! zero: a graze, two crossings near each other, or a near miss. Which of them
//! it is, is one reading, of `δ` where it turns.
//!
//! # One turning point
//!
//! The window is cut into cells until each is shown to **bend** to one side
//! over its whole length (`δ″` keeps its sign) or to **slope** to one (`δ′`
//! does). Both are Taylor's theorem about the cell's middle, from the jet there
//! and the fourth derivative's bound over the cell
//! ([`ConicDistance::fourth`]). Of the two sides that a distance can bend to,
//! take the one where the cells read, in order along the conic: those that
//! slope down into the bend, then those that bend, then those that slope up out
//! of it, any of the three perhaps empty. `δ′`, faced the way of the bend, is
//! negative over the first, rises over the second and is positive over the
//! third. **So it changes its sign once at most over the window**, and `δ` falls
//! to one lowest point and rises from it, or is lowest at an end.
//!
//! A conic whose distance swings by metres bends one way over the whole window.
//! One whose swing is a few ε, a circle almost square to a wall and almost on
//! its axis, is within the band over more than a quarter turn, where `δ″`
//! changes its sign and `δ′` keeps its own.
//!
//! # What the turning point's distance says
//!
//! Faced the way of the bend, with `d` the distance there, its least over the
//! window. It is read at the middle of the bracket that the turning point was
//! closed on, and over a box each member turns at its own place in that bracket.
//! So `d` is at most what the middle reads, and at least that less what the
//! distance can fall by within the bracket (Taylor's theorem again):
//!
//! - **past the band's escalation, positive**: no point of the window meets the
//!   surface;
//! - **past it, negative**: `δ` is monotone to either side, so it is zero once
//!   on a side whose end reads the other sign, and nowhere on one whose end
//!   reads the same;
//! - **within the band's zero**: a touch. The stretch of the window within the
//!   zero is one run about it;
//! - **in the gap**: undecided, over the stretch within the escalation.

use super::{ConicDistance, Surface};
use crate::piece::{Side, sign_change};
use geom::Conic;
use geom_core::decision::Escalation;
use geom_core::k_stats::{Wanting, decide, prove, step};
use geom_core::{Band, Decide, Indeterminate, Margin, Sign};

geom_core::decisions! {
    /// What a window of a conic's distance is settled by.
    pub enum TurnedRead {
        /// The distance bends to one side over a cell.
        Bends,
        /// The distance slopes to one side over a cell.
        Slopes,
        /// The side of its turning point that the distance's slope puts a
        /// parameter on.
        TurnSlope,
        /// The distance where it turns.
        TurningPoint,
        /// The distance at a window's end.
        WindowEnd,
        /// The side of the band's edge that a parameter's distance is on.
        RunEdge,
    }
}

/// The most times that a window is halved for its cells. A cell of a window
/// with one turning point settles in one or two; one that holds more is left to
/// the walk's refusal.
// work-bound: cap — the window stays refused as the walk left it
const HALVINGS: u32 = 8;

/// **What a window holds** (module docs).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Turned<T> {
    /// No meeting.
    Clear,
    /// A crossing on each of these stretches: where it starts, the distance's
    /// sign there, and where it ends, past which it is the other.
    Across([Option<((T, Sign), T)>; 2]),
    /// A touch.
    Touch {
        /// Where the distance turns.
        at: T,
        /// The bracket that `at` was closed on.
        ends: (T, T),
        /// The run about `at` within the band's zero.
        run: (T, T),
    },
    /// The turning point is in the band's gap.
    Gap {
        /// Its reading.
        why: Indeterminate,
        /// The same, off the record until a refusal rests on it.
        open: Wanting,
        /// The run about it within the band's escalation.
        run: (T, T),
    },
}

/// A sign read on the way, which leaves nothing: the answer rests on the
/// distance where it turns, and on the walk's refusal where the turn is not
/// shown, and not on the places that the turn was sought at.
fn read<T: Decide>(name: TurnedRead, x: T) -> Result<Sign, Indeterminate> {
    step(
        "the answer rests on the distance at the turn, and not on where it was sought",
        || prove(name, Margin::sign_of(x)).map_err(Escalation::erased),
        |_| true,
    )
}

/// The bracket about the change of `side` on `(l, r)`, which leaves nothing, as
/// [`read`] does.
fn closed<T: Decide>(side: &impl Fn(T) -> Side, (l, r): (T, T)) -> (T, T) {
    step(
        "the answer rests on the distance at the turn, and not on where it was sought",
        || sign_change(side, (l, r)),
        |_| true,
    )
}

/// A proved sign.
fn proved<T: Decide>(name: TurnedRead, x: T) -> Option<Sign> {
    read(name, x).ok()
}

/// The side of a change that `x` proves a parameter to be on, `start` the sign
/// where the bracket starts.
fn side<T: Decide>(name: TurnedRead, x: T, start: Sign) -> Side {
    Side::of(read(name, x), start)
}

/// What a cell of the window is shown to do over its whole length, each by
/// the sign that it keeps.
struct Cell {
    bends: Option<Sign>,
    slopes: Option<Sign>,
}

impl<T: Decide> ConicDistance<'_, T> {
    /// The cell `[m − w, m + w]` (module docs, "One turning point").
    fn cell(&self, m: T, w: T) -> Cell {
        let Some(top) = self.fourth(m, w) else {
            return Cell {
                bends: None,
                slopes: None,
            };
        };
        let (half, sixth) = (T::from_f64(0.5), T::from_f64(1.0 / 6.0));
        let [_, d1, d2, d3] = self.jet(m);
        // The middle's sign, where the value moves less than its size.
        let keeps = |name: TurnedRead, value: T, moves: T| {
            (proved(name, value.abs() - moves) == Some(Sign::Positive))
                .then(|| proved(name, value))
                .flatten()
        };
        Cell {
            bends: keeps(TurnedRead::Bends, d2, d3.abs() * w + top * w.powi(2) * half),
            slopes: keeps(
                TurnedRead::Slopes,
                d1,
                d2.abs() * w + d3.abs() * w.powi(2) * half + top * w.powi(3) * sixth,
            ),
        }
    }

    /// The most that the distance moves by within `w` of `m`, `None` where the
    /// fourth derivative has no bound there.
    fn moves(&self, m: T, w: T) -> Option<T> {
        let top = self.fourth(m, w)?;
        let [_, d1, d2, d3] = self.jet(m);
        let over = |n: f64| T::one() / T::from_f64(n);
        let most = d2.abs() * over(2.0) + d3.abs() * w * over(6.0) + top * w.powi(2) * over(24.0);
        Some(d1.abs() * w + most * w.powi(2))
    }

    /// The window's cells in order, `None` where one is shown neither.
    fn cells(&self, (l, r): (T, T)) -> Option<Vec<Cell>> {
        let mut cells = Vec::new();
        let mut left = vec![(l, r, 0)];
        while let Some((a, b, depth)) = left.pop() {
            let m = geom::mid_param(a, b);
            let cell = self.cell(m, (b - a) * T::from_f64(0.5));
            if cell.bends.is_some() || cell.slopes.is_some() {
                cells.push(cell);
            } else if depth < HALVINGS {
                // The nearer half is read first.
                left.extend([(m, b, depth + 1), (a, m, depth + 1)]);
            } else {
                return None;
            }
        }
        Some(cells)
    }
}

/// Whether `cells` slope down into a bend to `bend`, bend, and slope up out of
/// it, in that order (module docs, "One turning point").
fn turn_once(cells: &[Cell], bend: Sign) -> bool {
    #[derive(PartialEq, PartialOrd)]
    enum Stage {
        Falling,
        Bending,
        Rising,
    }
    let mut stage = Stage::Falling;
    cells.iter().all(|cell| {
        let falls = cell.slopes.is_some_and(|slope| slope != bend);
        let rises = cell.slopes == Some(bend);
        let bends = cell.bends == Some(bend);
        if falls && stage == Stage::Falling {
            return true;
        }
        if bends && stage <= Stage::Bending {
            stage = Stage::Bending;
            return true;
        }
        stage = Stage::Rising;
        rises
    })
}

/// **What the window `(l, r)` of `conic` against `surface` holds** (module
/// docs), `residual` the surface's residual at the conic's point,
/// `δ·(1 + δ/2r)` on a sphere or a round wall: zero, and turning, where `δ` is
/// and does.
///
/// `None` where the window is not shown to turn once, where an end that a
/// crossing would be told by is undecided, and on a surface of another kind: a
/// spheroid's walk steps its image's distance, which is less than `δ`, and every
/// other walk another function.
pub(crate) fn turned<T: Decide>(
    conic: &dyn Conic<T>,
    surface: Surface<T>,
    residual: &impl Fn(T) -> T,
    (l, r): (T, T),
    band: Band,
) -> Option<Turned<T>> {
    let (Surface::Sphere(_, radius) | Surface::Wall(_, radius)) = surface else {
        return None;
    };
    let d = ConicDistance::new(conic, surface);
    let cells = d.cells((l, r))?;
    let bend = [Sign::Positive, Sign::Negative]
        .into_iter()
        .find(|&bend| turn_once(&cells, bend))?;
    let facing = |x: T| if bend == Sign::Positive { x } else { -x };
    let slope = |t: T| facing(d.jet(t)[1]);
    let at_end = |t: T| proved(TurnedRead::TurnSlope, slope(t));
    let ends = match (at_end(l), at_end(r)) {
        (Some(Sign::Positive), _) => (l, l),
        (_, Some(Sign::Negative)) => (r, r),
        _ => closed(
            &|t| side(TurnedRead::TurnSlope, slope(t), Sign::Negative),
            (l, r),
        ),
    };
    let at = geom::mid_param(ends.0, ends.1);
    let off = |t: T| facing(residual(t));
    let falls = d.moves(at, (ends.1 - ends.0) * T::from_f64(0.5))?;
    // `δ·(1 + δ/2r)` has the slope `1 + δ/r` in `δ`.
    let steepest = T::one() + (d.jet(at)[0].abs() + falls) / radius;
    let least = T::between(off(at) - falls * steepest, off(at));
    // The run about the turning point that is at most `level` off, each end
    // the last parameter that is not.
    let run = |level: T| {
        let past = |t: T, start| side(TurnedRead::RunEdge, off(t) - level, start);
        (
            closed(&|t| past(t, Sign::Positive), (l, at)).0,
            closed(&|t| past(t, Sign::Negative), (at, r)).1,
        )
    };
    let turning = step(
        "a meeting says which it is, one off the span is no answer's, and the refused window \
         carries what was not decided",
        || decide(TurnedRead::TurningPoint, Margin::of(least), band).map_err(Escalation::erased),
        |_| true,
    );
    let mut open = Wanting::default();
    open.note_undecided(&turning);
    Some(match turning {
        Ok(Sign::Positive) => Turned::Clear,
        Ok(Sign::Zero) => Turned::Touch {
            at,
            ends,
            run: run(band.zero_width().at::<T>()),
        },
        Ok(Sign::Negative) => {
            let inside = if bend == Sign::Positive {
                Sign::Negative
            } else {
                Sign::Positive
            };
            let end = |t: T| {
                let read = step(
                    "the crossings that it tells say so, and the window is the walk's again \
                     where it tells none",
                    || decide(TurnedRead::WindowEnd, Margin::of(off(t)), band),
                    |_| true,
                );
                match read {
                    Ok(Sign::Positive) => Some(true),
                    Ok(Sign::Negative) => Some(false),
                    Ok(Sign::Zero) | Err(_) => None,
                }
            };
            let (before, after) = (end(l)?, end(r)?);
            Turned::Across([
                before.then_some(((l, bend), at)),
                after.then_some(((at, inside), r)),
            ])
        }
        Err(why) => Turned::Gap {
            why,
            open,
            run: run(band.escalate_width().at::<T>()),
        },
    })
}
