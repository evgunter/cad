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
use geom_core::{Band, Decide, bracket_mid};

/// The review's run-time mutant.
#[cfg(test)]
pub(super) fn mutant() -> u32 {
    std::env::var("B5_MUT").ok().and_then(|s| s.parse().ok()).unwrap_or(0)
}
#[cfg(not(test))]
pub(super) fn mutant() -> u32 {
    0
}

/// How far apart two touching curves stand where they are read as parted
/// ([`super::Parting::ends`]): twice the band's escalation, so that a decision
/// of the gap there is clear of the band's edge.
pub(super) fn clear_of_a_touch<T: Decide>(band: Band) -> T {
    band.escalate_width().at::<T>() * T::integer(2)
}

/// The most of a run between two meetings that one step of the search takes.
const STRIDE: f64 = 1.0 / 32.0;

/// The halvings that a place is closed on by.
const HALVINGS: usize = 60;

/// **Where `k`, which touches `other` at its angle `at`, stands `clear` of
/// it**, before the touch and after: on each side the first place that the
/// search finds, and where it stands nowhere so far off, as far as it gets
/// ([`first_clear`]). `outside` says which side of `other` it runs on, and `others` are its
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
    let clear = number(clear) * match mutant() { 10 => 0.5, 11 => 1.5, 16 => 0.9, 17 => 1.05, _ => 1.0 };
    // No place nearer than this along `k` can stand so far off.
    let least = clear / number(k.speed_hi());
    let after = first_clear(&off, clear, (least, free(&|o| turn.run_from(at, o))));
    let behind = free(&|o| turn.run_from(o, at));
    let behind = if mutant() == 1 { behind } else { behind.min(number(turn.length()) - after) };
    let behind = if mutant() == 9 { number(turn.length()) - after } else { behind };
    let before = first_clear(&|run| off(-run), clear, (least, behind));
    #[cfg(test)]
    if std::env::var("B5_SAY").is_ok() {
        println!("CLEAR at {from:?} outside {outside} others {:?} runs {:?} {:?} least {least:e} clear {clear:e} -> {before:e} {after:e}", others.iter().map(|&o| number(o)).collect::<Vec<_>>(), free(&|o| turn.run_from(o, at)), free(&|o| turn.run_from(at, o)));
    }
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
    let beside = if mutant() == 5 { scaled } else { beside };
    f.select_le_zero(scaled.min(beside), scaled.max(beside))
}

/// **The first run past zero at which `off` reaches `clear`**, looked for
/// from `least` up to `whole`, and where it does not, the run at which it is
/// greatest of those looked at.
///
/// Along a conic `off` is a level of degree two in the angle, so between two
/// meetings it rises and falls once or twice. The strides double from
/// `least`, so a rise about the touch is found at its own size, and are held
/// to [`STRIDE`] of the run, so the greatest looked at falls short of the
/// greatest there is by less than a hundredth.
fn first_clear(off: &dyn Fn(f64) -> f64, clear: f64, (least, whole): (f64, f64)) -> f64 {
    let mut run = 0.0;
    let stride = match mutant() { 2 => 0.25, 3 => 1.0 / 2048.0, 12 => 1.0, _ => STRIDE };
    let least = if mutant() == 6 { least * 8.0 } else { least };
    let grow = if mutant() == 14 { 4.0 } else { 1.0 };
    let mut most = (f64::NEG_INFINITY, 0.0);
    while run < whole {
        let next = (run + (run * grow).max(least).min(whole * stride)).min(whole);
        let here = off(next);
        if here >= clear {
            return closed(off, clear, (run, next));
        }
        if here > most.0 {
            most = (here, next);
        }
        // Also where a side is no number.
        if next.partial_cmp(&run) != Some(core::cmp::Ordering::Greater) {
            break;
        }
        run = next;
    }
    if mutant() == 8 { run } else { most.1 }
}

/// The crossing of `clear` between a run short of it and one that reaches it,
/// from the side that reaches it.
fn closed(off: &dyn Fn(f64) -> f64, clear: f64, (mut short, mut far): (f64, f64)) -> f64 {
    for _ in 0..(if mutant() == 4 { 4 } else { HALVINGS }) {
        let middle = bracket_mid((short, far));
        if off(middle) >= clear {
            far = middle;
        } else {
            short = middle;
        }
    }
    if mutant() == 7 { short } else { far }
}
