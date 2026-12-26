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
    /// all that `f` spreads over is within the band's zero as a distance, and
    /// else the member's sum of squares is. On the conic `f` rises by at least
    /// `2/L` a length, `L` its longer semi-axis, at the ends of that axis.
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
        let value = if half * axes.0.max(axes.1) <= band.zero() {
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
        let mut t = (a2 * (u - 1.0)).max(b2 * (v - 1.0));
        for _ in 0..FOOT_STEPS {
            let (sa, sb) = (t / a2, t / b2);
            let fallen = |w: f64, s: f64| (w / (1.0 + s)).powi(2) * s * (2.0 + s);
            let rate = |w: f64, s: f64, r2: f64| 2.0 * w.powi(2) / ((1.0 + s).powi(3) * r2);
            let f = self.value - fallen(u, sa) - fallen(v, sb);
            let step = f / (rate(u, sa, a2) + rate(v, sb, b2));
            let next = t + step;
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
/// it was the greatest. `None` where it does neither, or where it passes the
/// band on the far side first: a rise after that is past another meeting.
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod parted_rows {
    use core::f64::consts::TAU;

    use geom::Curve3;
    use geom_core::{Band, Interval, Point3, Real, Size, Vec3};

    use super::super::meet_rows::circle;
    use super::{RunsBeside, first_clear};

    const UP: [f64; 3] = [0.0, 0.0, 1.0];

    /// The height at `run` of the straight pieces through `points`.
    fn height(points: &[(f64, f64)], run: f64) -> f64 {
        let piece = points.windows(2).find(|p| run <= p[1].0).unwrap();
        let ((x, y), (z, w)) = (piece[0], piece[1]);
        y + (w - y) * (run - x) / (z - x)
    }

    /// The run that [`first_clear`] ends at, `off` the straight pieces through
    /// `points` with the band's escalation at 10 and clear at 20, and `off`
    /// there.
    fn ended(points: &[(f64, f64)], look: &[f64]) -> (f64, f64) {
        let off = |run| Some(height(points, run));
        let run = first_clear(&off, (10.0, 20.0), (0.01, TAU), look).unwrap();
        (run, height(points, run))
    }

    /// **A return into the band narrower than a stride ends the arc** where
    /// the pose found something there: the curve stands `15` off, comes back
    /// for a fiftieth of a radian at `3`, and is clear at `4`. Red where the
    /// places found are not looked at.
    #[test]
    fn a_return_narrower_than_a_stride_is_looked_for() {
        let dip = [
            (0.0, 0.0),
            (0.5, 15.0),
            (2.99, 15.0),
            (3.0, 5.0),
            (3.01, 15.0),
            (4.0, 25.0),
            (7.0, 25.0),
        ];
        let (run, off) = ended(&dip, &[3.0]);
        assert!(run < 2.991 && off > 14.9, "{off} off at {run}");
    }

    /// **A curve that leaves the band on the far side first has no end**: it is
    /// `15` off there, and then comes back through the band and gets clear on
    /// the side it should run. Red where the far side does not stop the search.
    #[test]
    fn a_rise_past_the_far_side_is_no_end() {
        let points = [(0.0, 0.0), (1.0, -15.0), (3.0, 25.0), (7.0, 25.0)];
        let off = |run| Some(height(&points, run));
        assert_eq!(first_clear(&off, (10.0, 20.0), (0.01, TAU), &[]), None);
    }

    /// **How far off a place is has its side's sign, and is a number on the
    /// conic's long axis**: a circle about the centre of an ellipse, inside it.
    /// Its place on that axis has two feet, one each way, and no slope to tell
    /// them apart by. Red where the far side is not negative, or where the foot
    /// is looked for on the axis itself.
    #[test]
    fn a_place_on_the_long_axis_is_off_by_a_signed_number() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (axis, u) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let frame = geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, u);
        let other = geom::Ellipse::new(frame, Size::fixture(1.0), Size::fixture(0.5));
        let own = circle([0.0; 3], UP, 0.1);
        // The foot of `(x, 0)` is at `x·a²/(a² − b²)`, off by this.
        let truth = 0.5 * (1.0_f64 - 0.01 / 0.75).sqrt();
        for (outside, truth) in [(false, truth), (true, -truth)] {
            let beside = RunsBeside {
                along: own.conic().unwrap(),
                other: &other,
                outside,
            };
            let off = beside.off(0.0, band).unwrap();
            assert!((off - truth).abs() < 1e-8, "{off} for {truth}");
        }
    }

    /// **An arc short of clear ends where its curve got farthest**, and not at
    /// a later rise that is less. Red where the last rise is taken.
    #[test]
    fn an_arc_short_of_clear_ends_at_its_greatest_rise() {
        let rises = [
            (0.0, 0.0),
            (1.0, 18.0),
            (2.0, 12.0),
            (3.0, 14.0),
            (4.0, 5.0),
            (7.0, 5.0),
        ];
        let (run, off) = ended(&rises, &[]);
        assert!(
            (run - 1.0).abs() < 1e-3 && off > 17.99,
            "{off} off at {run}"
        );
    }

    /// **A rise that is clear between two strides alone ends the arc there.**
    /// Red where the rise is not looked into.
    #[test]
    fn a_rise_clear_between_two_strides_is_found() {
        let rise = [(0.0, 0.0), (1.2, 20.5), (2.4, 0.0), (7.0, 0.0)];
        let (run, off) = ended(&rise, &[]);
        assert!(
            run < 1.2 && (20.0..20.001).contains(&off),
            "{off} off at {run}"
        );
    }

    /// **An end is proved over the box**: a circle outside another, its centre
    /// known to a hundredth of the zero, and to more than the escalation. Red
    /// where the place proposed is taken unproved.
    #[test]
    fn an_end_that_its_box_does_not_prove_is_none() {
        let eps = 1e-9;
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let ends = |wide: f64| {
            let lift = geom_core::lift::Stated(move |x: f64| {
                if x == 1.4 {
                    Interval::from_bounds(x - wide, x + wide)
                } else {
                    Interval::from_f64(x)
                }
            });
            let own = circle([1.4, 0.0, 0.0], UP, 0.4).fixture_at(lift);
            let other = circle([0.0; 3], UP, 1.0).fixture_at(lift);
            let beside = RunsBeside {
                along: own.conic().unwrap(),
                other: other.conic().unwrap(),
                outside: true,
            };
            beside.clear_about(Interval::pi(), &[], band)
        };
        assert!(ends(0.01 * eps).is_some());
        assert!(ends(15.0 * eps).is_none());
    }

    /// **The two ends are at most a turn apart**, a curve that gets clear
    /// nowhere ending at the one place where it is farthest off: circles from
    /// `11ε` to `20ε` across, outside a round one. Red where the way back is
    /// not held to what the way on left.
    #[test]
    fn two_ends_at_one_far_side_do_not_pass_each_other() {
        let eps = 1e-9;
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let other = circle([0.0; 3], UP, 1.0);
        for i in 0..40 {
            let r = (5.5 + 0.1 * f64::from(i)) * eps;
            let own = circle([1.0 + r, 0.0, 0.0], UP, r);
            let beside = RunsBeside {
                along: own.conic().unwrap(),
                other: other.conic().unwrap(),
                outside: true,
            };
            let touch = core::f64::consts::PI;
            let [before, after] = beside.clear_about(touch, &[], band).unwrap();
            let long = after - before;
            assert!(long <= TAU && long > TAU - 0.02, "{long}, {r:e}");
        }
    }

    /// **A point beside a far-centred conic is proved clear by the level's own
    /// digits**: an ellipse of a thousand kilometres held on its arc, and a
    /// metre's circle that touches it, at ε 1e-12. Red where the distance is
    /// read as the difference of two sizes, or the level as its squares less
    /// one.
    #[test]
    fn a_far_centred_conic_is_stood_clear_of() {
        let (u, axis) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let band = Band::new(1e-12, 1e-11).unwrap();
        let (a, b) = (1e6, 1e6 / 3.0);
        let touch = Point3::new(0.0, 0.0, 0.0);
        for i in 0..20 {
            let (s0, c0) = (0.3 * f64::from(i)).sin_cos();
            let far = geom::Ellipse::anchored_at(
                geom::Frame::new(touch, axis, u),
                (Size::fixture(a), Size::fixture(b)),
                (c0, s0),
            );
            let out = Vec3::new(b * c0, a * s0, 0.0).normalize();
            let own = Curve3::circle(touch + out, axis, Size::fixture(1.0), -out);
            let beside = RunsBeside {
                along: own.conic().unwrap(),
                other: &far,
                outside: true,
            };
            let [before, after] = beside.clear_about(0.0, &[], band).unwrap();
            // The circle's place at `x` is `x²/2` off the ellipse's tangent.
            for end in [before, after] {
                let off = end * end / 2.0;
                assert!((off / 2e-11 - 1.0).abs() < 0.05, "{off:e} off");
            }
        }
    }
}
