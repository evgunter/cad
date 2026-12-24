//! **Where a conic that touches another has parted from it**
//! ([`super::Parting::ends`]), solved along that conic.
//!
//! Each curve of a pair has its own two places. The foot on one of a place
//! that stands clear on the other need not stand clear itself: a slanted
//! ellipse comes round, so its far end's foot can fall short of its own
//! curve's or past the touch, and a circle smaller than the band parts by
//! its whole width and has the touch for its far side's foot.
//!
//! **The answer is a place, and the search for it is `f64` structure**: any
//! place that stands clear serves, with nothing but the touch on the way.
//! What is on the way is not left to the search. The pose found every
//! meeting of the two conics, and the search stops short of the next one.

use geom::Conic;
use geom_core::period::Period;
use geom_core::{Band, Decide};

/// How far apart two touching curves stand where they are read as parted
/// ([`super::Parting::ends`]): twice the band's escalation, so that a decision
/// of the gap there is clear of the band's edge.
pub(super) fn clear_of_a_touch<T: Decide>(band: Band) -> T {
    band.escalate_width().at::<T>() * T::integer(2)
}

/// The most of a run between two meetings that one step of the search takes.
const STRIDE: f64 = 1.0 / 32.0;

/// The halvings, and the thirds, that a place is closed on by.
const CLOSINGS: usize = 60;

/// **Where `k`, which touches `other` at its angle `at`, stands `clear` of
/// it**, before the touch and after: on each side the first place that the
/// search finds, and where it stands nowhere so far off, as far as it gets.
/// `outside` says which side of `other` it runs on, and `others` are its
/// angles at the pair's other meetings, which neither place lies past. The
/// two are at most a turn apart.
pub(super) fn clear_about<T: Decide>(
    k: &dyn Conic<T>,
    other: &dyn Conic<T>,
    (at, outside): (T, bool),
    others: &[T],
    clear: T,
) -> [T; 2] {
    let number = |x: T| x.middle().unwrap_or(f64::NAN);
    let (big_a, big_b) = other.semi_axes();
    let small = big_a.abs().min(big_b.abs());
    let from = number(at);
    let off = |run: f64| {
        let off = stands_off(k, other, small, placed(from + run));
        number(if outside { off } else { T::zero() - off })
    };
    let turn = Period::<T>::angle();
    let free = |run: &dyn Fn(T) -> T| {
        let runs = others.iter().map(|&o| number(run(o)));
        runs.fold(number(turn.length()), f64::min)
    };
    let clear = number(clear);
    // No place nearer than this along `k` can stand so far off.
    let least = clear / number(k.speed_hi());
    let after = first_clear(&off, clear, (least, free(&|o| turn.run_from(at, o))));
    let behind = free(&|o| turn.run_from(o, at)).min(number(turn.length()) - after);
    let before = first_clear(&|run| off(-run), clear, (least, behind));
    [at - placed(before), at + placed(after)]
}

/// **The step from a place to the scalar**, private to the search: the
/// number is one that it chose to read at.
fn placed<T: Decide>(x: f64) -> T {
    T::from_place(x)
}

/// **A lower bound on `k`'s distance from `other` at its angle `theta`**,
/// signed positive outside, `small` the smaller semi-axis `s` of `other`: the
/// greater of two.
///
/// - [`geom::level_clearance`], which is the distance to first order beside
///   the curve.
/// - `s·|λ − 1|`, `λ = √(1 + F)` the scaling of `other` about its centre that
///   the point lies on. Every support line of `other` stands `s` or more from
///   its centre, and the scaling moves it by `|λ − 1|` of that. On a circle
///   this is the distance.
fn stands_off<T: Decide>(k: &dyn Conic<T>, other: &dyn Conic<T>, small: T, theta: T) -> T {
    let (f, gradient) = other.level_at(k.point_at(theta));
    let scaled = small * f / (T::one() + (T::one() + f).max(T::zero()).sqrt());
    let beside = geom::level_clearance((f, gradient), small);
    f.select_le_zero(scaled.min(beside), scaled.max(beside))
}

/// **The first run past zero at which `off` reaches `clear`**, looked for
/// from `least` up to `whole`, and where it does not, the run at which it is
/// greatest.
///
/// Along a conic `off` is a level of degree two in the angle, so between two
/// meetings it rises and falls once or twice. The strides double from
/// `least`, so a rise about the touch is found at its own size, and are held
/// to [`STRIDE`] of the run.
fn first_clear(off: &dyn Fn(f64) -> f64, clear: f64, (least, whole): (f64, f64)) -> f64 {
    let stride = |run: f64| run.max(least).min(whole * STRIDE);
    let closed = |mut short: f64, mut far: f64| {
        for _ in 0..CLOSINGS {
            let middle = short + (far - short) / 2.0;
            if off(middle) >= clear {
                far = middle;
            } else {
                short = middle;
            }
        }
        far
    };
    let mut run = 0.0;
    // The greatest so far, with the strides either side of it.
    let mut most = (f64::NEG_INFINITY, (0.0, 0.0, whole));
    while run < whole {
        let next = (run + stride(run)).min(whole);
        let here = off(next);
        if here >= clear {
            return closed(run, next);
        }
        if here > most.0 {
            most = (here, (run, next, (next + stride(next)).min(whole)));
        }
        if next <= run {
            break;
        }
        run = next;
    }
    let (_, (mut lo, mut at, mut hi)) = most;
    let short = lo;
    for _ in 0..CLOSINGS {
        let third = (hi - lo) / 3.0;
        let (a, b) = (lo + third, hi - third);
        if off(a) < off(b) {
            lo = a;
        } else {
            hi = b;
        }
    }
    let top = lo + (hi - lo) / 2.0;
    if off(top) >= clear {
        return closed(short, top);
    }
    if off(top) > most.0 {
        at = top;
    }
    at
}
