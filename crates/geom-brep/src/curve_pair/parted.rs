//! **Where a conic that touches another has parted from it**
//! ([`super::Parting::ends`]), solved along that conic.
//!
//! Each curve of a pair has its own two places, since the foot on one of a
//! place that stands clear on the other need not stand clear itself.
//!
//! # What ends a touch's arc
//!
//! A stretch in which the curve never leaves the band is one meeting
//! (`crates/geom-brep/README.md`, C5), so the arc runs on through all of it.
//! It ends at the first place that stands [`clear_of_a_touch`]. Where the
//! curve leaves the band and comes back into it before that, what it comes
//! back to is another meeting, and the arc ends between the two, where the
//! curve stood the farthest off.
//!
//! **What the pose found beside the touch ends nothing by itself.** Its roots
//! and touches are candidates that no distance has admitted: the other side
//! of an ellipse thinner than the band is this same touch found twice, and
//! off a thin tip the pose's bound can read a place several zeros off as a
//! root. They say where to look, so that a return into the band is not
//! stepped over.
//!
//! # A proposal, and its proof
//!
//! **The search is `f64` structure** (DESIGN `[scalars]`), by the distance at
//! one member of what the scalar holds. What it proposes is a place, and an
//! end only once the curve is proved there, at every member, past the band's
//! escalation off the other ([`RunsBeside::parted`]). A curve that is not so
//! proved on either side of the touch has no arc to give, and the touch is
//! undecided.

use geom::Conic;
use geom_core::k_stats::proved;
use geom_core::period::Period;
use geom_core::{Band, Decide, Margin, bracket_mid};

use super::pose::EdgePairPose;

/// How far apart two touching curves stand where they are read as parted
/// ([`super::Parting::ends`]): twice the band's escalation. A lower bound on
/// that distance is past the escalation by more than its own looseness
/// ([`RunsBeside::parted`]).
pub(super) fn clear_of_a_touch<T: Decide>(band: Band) -> T {
    band.escalate_width().at::<T>() * T::integer(2)
}

/// The most of the way round that one step of the search takes.
const STRIDE: f64 = 1.0 / 32.0;

/// The halvings that a place is closed on by: to a part in `2^40` of a step.
// work-bound: unspendable — it always runs in full, and the place's digits turn on it
const HALVINGS: usize = 40;

/// The thirds that a rise's top is closed on by: to a part in `10^4` of two
/// steps, so to one in `10^8` of its height where it is smooth.
// work-bound: unspendable — it always runs in full, and the top's digits turn on it
const THIRDS: usize = 24;

/// The most steps of Newton's method to a foot. It has converged from every
/// start by then, and a foot that has not is still a direction to bound the
/// distance along.
// work-bound: construction — the direction reached is taken, and the end is proved along it or not
const FOOT_STEPS: usize = 40;

/// **A conic that runs beside another**, outside it or inside.
#[derive(Clone, Copy)]
pub(super) struct RunsBeside<'c, T> {
    /// The conic that is run along.
    pub(super) along: &'c dyn Conic<T>,
    /// The one that it runs beside.
    pub(super) other: &'c dyn Conic<T>,
    /// Whether it runs outside that one.
    pub(super) outside: bool,
}

impl<T: Decide> RunsBeside<'_, T> {
    /// **Where it has parted from the touch at its angle `touch`**, before and
    /// after (module docs), at most a turn from each other. `candidates` are
    /// its angles at what else the pose found.
    ///
    /// `None` where it is not proved clear on either side: it stays in the
    /// band all the way round, it passes to the other's far side, a box is too
    /// wide to say, or a number is none.
    pub(super) fn clear_about(self, touch: T, candidates: &[T], band: Band) -> Option<[T; 2]> {
        let turn = Period::<T>::angle();
        let whole = turn.length().middle()?;
        let from = touch.middle()?;
        let widths = (
            band.escalate_width().at::<T>().middle()?,
            clear_of_a_touch::<T>(band).middle()?,
        );
        // No place nearer than this along it can stand so far off.
        let least = widths.1 / self.along.speed_hi().middle()?;
        let look = |run: &dyn Fn(T) -> T| {
            let mut runs: Vec<f64> = candidates.iter().filter_map(|&c| run(c).middle()).collect();
            runs.sort_by(f64::total_cmp);
            runs
        };
        let ahead = look(&|c| turn.run_from(touch, c));
        let behind = look(&|c| turn.run_from(c, touch));
        let off = |theta: f64| self.off(placed(theta), band);
        let after = first_clear(&|run| off(from + run), widths, (least, whole), &ahead)?;
        // The first end is clear from this side too, so the two never pass
        // each other and the arc is at most a turn.
        let rest = whole - after;
        let before = first_clear(&|run| off(from - run), widths, (least, rest), &behind)?;
        let ends = [touch - placed(before), touch + placed(after)];
        ends.iter()
            .all(|&end| self.parted(end, band))
            .then_some(ends)
    }

    /// Its distance from the other at its angle `theta`, on the side it runs
    /// and negative on the far one, at one member of what the scalar holds.
    /// `None` where that is no number.
    fn off(&self, theta: T, band: Band) -> Option<f64> {
        let level = Level::middle_of(
            self.other,
            self.other.level_at(self.along.point_at(theta)),
            band,
        )?;
        let distance = level.foot().distance;
        let outside = level.value > 0.0;
        let off = if outside == self.outside {
            distance
        } else {
            -distance
        };
        off.is_finite().then_some(off)
    }

    /// **Whether it stands past the band's escalation off the other at its
    /// angle `theta`**, on the side it runs, at every member
    /// (`EdgePairPose::Parted`): by a lower bound on the distance.
    ///
    /// - **Outside**, the other lies in a half-plane of any normal `n`, up to
    ///   its support line. A point past that line stands at least so far off,
    ///   and exactly so far where `n` is the normal at its foot, which the
    ///   search's own foot gives. With `u` the point and `m` the normal in the
    ///   other's unit coordinates (`m = (a·nₓ, b·n_y)`), it is past the line
    ///   by `(m·u − |m|)/|n|`, which is
    ///   `(|m|²F − (m × u)²)/((m·u + |m|)·|n|)`, `F = |u|² − 1` the level. The
    ///   first loses the digits of a point beside a conic whose size is far
    ///   past the band's, and over a box the second loses those of one beside
    ///   a thin tip, where `|m|²F` and `(m × u)²` are each large. So the
    ///   greater of the two is read.
    /// - **Inside**, [`geom::level_clearance`], `L`. The distance is at most
    ///   `φ·L`, `φ` the golden ratio: it is at most the way out along the
    ///   gradient, `x = |F|/g`, and across the narrow way, `y = s√|F|`, and
    ///   `1/L = (1/x + √(1/x² + 4/y²))/2`. So a point `2e` off is proved
    ///   `2e/φ`, which is past `e`.
    fn parted(&self, theta: T, band: Band) -> bool {
        let (a, b) = self.other.semi_axes();
        let (f, (gx, gy)) = self.other.level_at(self.along.point_at(theta));
        let off = if self.outside {
            let Some(level) = Level::middle_of(self.other, (f, (gx, gy)), band) else {
                return false;
            };
            let (nx, ny) = level.foot().normal;
            let (nx, ny) = (placed::<T>(nx), placed::<T>(ny));
            let half = T::from_f64(0.5);
            let (ux, uy) = (gx * a * half, gy * b * half);
            let (mx, my) = (a * nx, b * ny);
            let m2 = mx.powi(2) + my.powi(2);
            let cross = mx * uy - my * ux;
            let (past, support) = (mx * ux + my * uy, m2.sqrt());
            let by_level = (m2 * f - cross.powi(2)) / (past + support);
            by_level.max(past - support) / (nx.powi(2) + ny.powi(2)).sqrt()
        } else {
            T::zero() - geom::level_clearance((f, (gx, gy)), a.abs().min(b.abs()))
        };
        proved(
            EdgePairPose::Parted,
            Margin::of(off - band.escalate_width().at::<T>()),
            "the touch is undecided",
        )
    }
}

/// **The step from a place to the scalar**, private to the search: the
/// number is one that it chose to read at.
fn placed<T: Decide>(x: f64) -> T {
    T::from_place(x)
}

/// A point's level on a conic ([`Conic::level_at`]), as numbers: its value and
/// gradient, and the conic's semi-axes.
struct Level {
    value: f64,
    gradient: (f64, f64),
    axes: (f64, f64),
}

/// A point's foot on a conic: how far off it is, and the conic's outward
/// normal there, of no set length.
struct Foot {
    distance: f64,
    normal: (f64, f64),
}

impl Level {
    /// The level `(f, (gx, gy))` on `conic` at one member: the one at the
    /// middle of the gradient, which goes as the point does.
    ///
    /// Over a box the middle of `f` need be no member's: beside a thin tip,
    /// `f` runs up far faster on one side of its foot than it falls. So it is
    /// read, with the digits that a point beside a large conic needs, where
    /// all that `f` spreads over is a distance within the band's zero, and else
    /// the member's sum of squares is.
    fn middle_of<T: Decide>(
        conic: &dyn Conic<T>,
        (f, (gx, gy)): (T, (T, T)),
        band: Band,
    ) -> Option<Self> {
        let (a, b) = conic.semi_axes();
        let axes = (a.middle()?.abs(), b.middle()?.abs());
        let gradient = (gx.middle()?, gy.middle()?);
        // From zero to the spread, at its middle.
        let half = geom_core::width(f).abs().middle()?;
        let rise = (gradient.0.powi(2) + gradient.1.powi(2)).sqrt();
        let value = if 2.0 * half <= rise * band.zero() {
            f.middle()?
        } else {
            let (u, v) = (gradient.0 * axes.0 / 2.0, gradient.1 * axes.1 / 2.0);
            u.powi(2) + v.powi(2) - 1.0
        };
        Some(Self {
            value,
            gradient,
            axes,
        })
    }

    /// **The point's foot.** The foot is `(X/(1 + t/a²), Y/(1 + t/b²))` with
    /// `t` the greatest root of
    ///
    /// > `f(t) = (X/a)²/(1 + t/a²)² + (Y/b)²/(1 + t/b²)² − 1`,
    ///
    /// which falls and is convex past `−min(a, b)²`, so Newton's steps from
    /// the left of the root rise to it. They start where one term alone is 1.
    /// `f` is read as the level less what each term has fallen by, so a point
    /// beside the conic keeps its distance's own digits, however large the
    /// conic.
    fn foot(&self) -> Foot {
        let (a, b) = self.axes;
        let (gx, gy) = self.gradient;
        let (a2, b2) = (a.powi(2), b.powi(2));
        // The point in unit coordinates. On the long axis the foot of a point
        // near the centre is where the narrow term divides nothing by
        // nothing, so the point is taken a hair off that axis.
        const HAIR: f64 = 1e-9;
        let hair = |x: f64, narrow: bool| if narrow { x.max(HAIR) } else { x };
        let u = hair(gx.abs() * a / 2.0, a <= b);
        let v = hair(gy.abs() * b / 2.0, b <= a);
        let least = -a2.min(b2);
        let mut t = (a2 * (u - 1.0)).max(b2 * (v - 1.0));
        for _ in 0..FOOT_STEPS {
            let (sa, sb) = (t / a2, t / b2);
            let fallen = |w: f64, s: f64| (w / (1.0 + s)).powi(2) * s * (2.0 + s);
            let rate = |w: f64, s: f64, r2: f64| 2.0 * w.powi(2) / ((1.0 + s).powi(3) * r2);
            let f = self.value - fallen(u, sa) - fallen(v, sb);
            let step = f / (rate(u, sa, a2) + rate(v, sb, b2));
            let next = t + step;
            // A start past the root by its rounding can step back too far.
            let next = if next > least {
                next
            } else {
                bracket_mid((least, t))
            };
            let settled = (next - t).abs() <= 1e-15 * next.abs();
            t = next;
            if settled {
                break;
            }
        }
        let along = |g: f64, w: f64, r: f64| {
            let n = 2.0 * w / r / (1.0 + t / r.powi(2));
            if g < 0.0 { -n } else { n }
        };
        let normal = (along(gx, u, a), along(gy, v, b));
        Foot {
            distance: t.abs() / 2.0 * (normal.0.powi(2) + normal.1.powi(2)).sqrt(),
            normal,
        }
    }
}

/// **The first run past zero at which `off` reaches `clear`**, looked for from
/// `least` up to `whole` and at each of `look`, in order. Where `off` leaves
/// the band past `escalate` and comes back to it before that, the run at which
/// it was the greatest. `None` where it does neither, or passes the band on the
/// far side.
///
/// The strides double from `least`, so a rise about the touch is found at its
/// own size, and are held to [`STRIDE`] of the way. A rise that falls away
/// again between two looks is looked into ([`crest`]).
fn first_clear(
    off: &dyn Fn(f64) -> Option<f64>,
    (escalate, clear): (f64, f64),
    (least, whole): (f64, f64),
    look: &[f64],
) -> Option<f64> {
    let mut look = look.iter().copied().peekable();
    // The last two runs looked at, the later with how far off it is.
    let (mut before, mut last) = (0.0, (0.0, 0.0));
    // The greatest looked at past the band.
    let mut left: Option<(f64, f64)> = None;
    while last.0 < whole {
        let run = last.0;
        while look.next_if(|&at| at <= run).is_some() {}
        let next = run + run.max(least).min(whole * STRIDE);
        let next = look.peek().map_or(next, |&at| next.min(at)).min(whole);
        if next.partial_cmp(&run) != Some(core::cmp::Ordering::Greater) {
            return None;
        }
        let here = off(next)?;
        // A rise that has fallen away again, not seen clear.
        if here < last.1 && last.1 > 0.0 {
            let (at, top) = crest(off, (before, next), last)?;
            if top >= clear {
                return closed(off, clear, (before, at));
            }
            if top > left.map_or(escalate, |(most, _)| most) {
                left = Some((top, at));
            }
        }
        if here >= clear {
            return closed(off, clear, (run, next));
        }
        match left {
            Some((_, at)) if here <= escalate => return Some(at),
            None if here < -escalate => return None,
            _ => {}
        }
        if here > left.map_or(escalate, |(most, _)| most) {
            left = Some((here, next));
        }
        (before, last) = (run, (next, here));
    }
    left.map(|(_, at)| at)
}

/// **The top of a rise between two runs**, `seen` a run between them that is
/// higher than either, with how high: narrowed by thirds. The run and its
/// height.
fn crest(
    off: &dyn Fn(f64) -> Option<f64>,
    (mut short, mut far): (f64, f64),
    seen: (f64, f64),
) -> Option<(f64, f64)> {
    let mut top = seen;
    for _ in 0..THIRDS {
        let third = (far - short) / 3.0;
        let [x, y] = [short + third, far - third];
        let (at_x, at_y) = (off(x)?, off(y)?);
        for (run, height) in [(x, at_x), (y, at_y)] {
            if height > top.1 {
                top = (run, height);
            }
        }
        if at_x < at_y {
            short = x;
        } else {
            far = y;
        }
    }
    Some(top)
}

/// The crossing of `clear` between a run short of it and one that reaches it,
/// from the side that reaches it.
fn closed(
    off: &dyn Fn(f64) -> Option<f64>,
    clear: f64,
    (mut short, mut far): (f64, f64),
) -> Option<f64> {
    for _ in 0..HALVINGS {
        let middle = bracket_mid((short, far));
        if off(middle)? >= clear {
            far = middle;
        } else {
            short = middle;
        }
    }
    Some(far)
}
