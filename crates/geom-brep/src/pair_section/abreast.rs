//! **Two cylinders on parallel axes, either of them elliptic**: the rulings
//! they meet in, through the common points of their two sections.
//!
//! In the plane square to the axes each wall is a conic, and along the first
//! wall's the second wall's form is a trigonometric polynomial of degree two,
//! so the two have four common points at most. **The count is the certified
//! walk's** (`crate::conic_distance::walk`), which shows each stretch of the
//! turn clear of the second wall, or monotone with one meeting. It never tells
//! two near meetings from a touch by their distance: a stretch it settles
//! neither way is a touch or refuses the pose. And between two meetings that follow each other the first section
//! is decided past the band from the second wall, on some point of the arc, so
//! that no two are one crossing's reading twice.
//!
//! **The axes are parallel across the region to within the band's zero**, so
//! at another station the sections stand by as much off where the plane has
//! them. An arc's margin and a touch's are read across that swing, and the walk
//! shows a stretch clear past the band's escalation alone, which is wider.
//!
//! **A touch is a stretch that the walk leaves, at whose turn the first section
//! stands on the second wall**: where the residual along the section is
//! stationary, decided `Zero` there. The stretch is first shown to turn at one
//! place alone: two sections that all but osculate turn at more, and refuse by
//! name. That is the round pair's rule, a gap of
//! nothing within the band, and it is decided before anything divides by the
//! distance between the two meetings that a hair's overlap has there. The
//! ruling is listed as a tangent one, beside whatever crossings there are.
//!
//! A meeting's place is read again at the caller's scalar: one step of the
//! residual over its slope along the section, from a point of the bracket that
//! the walk closed. At an enclosure the slope is read over the whole bracket,
//! so the step encloses every member's meeting; at a dual the step carries the
//! meeting's own derivative. A touch's is read alike, by steps of the
//! residual's slope over the slope's own.

use geom::{Conic, Surface};
use geom_core::k_stats::{decide_across_reported, decide_reported, one_sided};
use geom_core::{Band, Decide, Decided, Margin, Point3, Real, Sign, SizedPass, Vec3};

use super::cylinders::CcDecision;
use crate::intersect::SectionError;
use crate::roots::{RootRefusal, Unsettled};

/// How many points of the turn are asked for one that is off the second wall,
/// where the walk starts, and of an arc for one past the band. Four meetings
/// leave one of nine off.
// work-bound: cap — the pair is refused as a touch where none of them stands off the wall
const STATIONS: u8 = 9;

/// A wall's section in the plane square to the axes, and the wall.
pub(super) type Cut<'a, T> = (&'a dyn Conic<T>, &'a Surface<T>);

fn read<T: Decide>(decision: CcDecision, value: T, band: Band) -> Result<Sign, SectionError> {
    decide_reported(decision, Margin::of(value), band)
        .map(|d| d.sign)
        .map_err(SectionError::undecided)
}

/// **What two parallel walls' sections have in common**, a point for each
/// ruling.
#[derive(Clone, Debug)]
pub(super) struct Common<T: Real> {
    /// Where they cross.
    pub(super) crossings: Vec<Point3<T>>,
    /// Where they touch, each with the gap that decided it.
    pub(super) touches: Vec<(Point3<T>, Decided)>,
}

/// **The common points of two parallel walls' sections**, one a ruling,
/// `swing` how far the sections move against each other over the region (module
/// docs). None where the walls stand clear or one inside the other.
///
/// # Errors
///
/// [`SectionError::CoincidentSurfaces`] for one surface;
/// [`SectionError::Pinched`] where the walls keep within the band of each other
/// and no touch is read there;
/// [`SectionError::Escalated`] for a question in the band.
pub(super) fn rulings<T: Decide>(
    (first, one): Cut<'_, T>,
    (second, two): Cut<'_, T>,
    swing: T,
    band: Band,
) -> Result<Common<T>, SectionError> {
    if read(
        CcDecision::ParallelOval,
        farthest(first, second) + swing,
        band,
    )? == Sign::Zero
    {
        return Err(SectionError::CoincidentSurfaces);
    }
    let residual = |theta: T| crate::implicit_residual(two, first.point_at(theta));
    let touch = || SectionError::Pinched {
        predicate: CcDecision::ParallelTurn.erased(),
    };
    let tau = T::tau();
    let station = |k: u8| T::station(T::zero(), tau, k, STATIONS);
    let shown = |theta: T| {
        const WHY: &str = "a point that is not shown off the wall leaves the next to be asked";
        let off = Margin::of(residual(theta).abs() - swing);
        one_sided(CcDecision::ParallelTurn, off, band, WHY)
            .prunes(SizedPass::Positive)
            .is_some()
    };
    let Some(start) = (0..STATIONS).map(station).find(|&theta| shown(theta)) else {
        return Err(touch());
    };
    let walked = crate::conic_distance::walk(
        first,
        crate::conic_distance::Surface::of(two).unwrap_or_else(|| {
            unreachable!("a cylinder of either kind is a surface that the walk reads")
        }),
        &residual,
        (start, start + tau),
        (2, crate::rows::CONIC_QUADRIC_LADDER.verify()),
        band,
    )
    .map_err(|why| unread(why, touch()))?;
    // Two stretches with no clear run between them that the band sees are one:
    // a touch on their common end is one touch.
    let mut stretches: Vec<((T, T), RootRefusal)> = Vec::new();
    for left in walked.refused {
        let (window, why) = (left.window, left.why);
        left.left().rests();
        const WHY: &str = "stretches that are not shown apart are read as one";
        let parted = |last: &((T, T), RootRefusal)| {
            let between = Margin::of((window.0 - last.0.1) * first.speed_hi());
            one_sided(CcDecision::ParallelTurn, between, band, WHY)
                .prunes(SizedPass::Positive)
                .is_some()
        };
        match stretches.last_mut() {
            Some(last) if !parted(last) => last.0.1 = window.1,
            _ => stretches.push((window, why)),
        }
    }
    let along = Along::of(first, two);
    let mut touches = Vec::new();
    for (window, why) in stretches {
        const WHY: &str = "a stretch not shown to turn once is no touch, and refuses";
        let bend = Margin::of(along.least_bend(window));
        if !one_sided(CcDecision::ParallelTurn, bend, band, WHY)
            .prunes(SizedPass::Positive)
            .is_some()
        {
            return Err(unread(why, touch()));
        }
        let (p, gap) = along.turning(window);
        let turn = CcDecision::ParallelTurn;
        // question-mark: not-a-search — every stretch that the walk left must read as a touch.
        let (sign, margin) = decide_across_reported([turn, turn.floor()], gap, swing, band)
            .map_err(SectionError::undecided)?;
        if sign != Sign::Zero {
            return Err(unread(why, touch()));
        }
        touches.push((p, Decided { sign, margin }));
    }
    // In the walk's order, which is the turn's from its start.
    let brackets: Vec<(T, T)> = walked.brackets.iter().map(|b| b.ends()).collect();
    if brackets.len() % 2 == 1 {
        return Err(SectionError::Unaccounted {
            cause: format!(
                "a closed section crosses the other wall {} times",
                brackets.len()
            ),
        });
    }
    for (i, &(_, from)) in brackets.iter().enumerate() {
        let to = match brackets.get(i + 1) {
            Some(next) => next.0,
            None => brackets[0].0 + tau,
        };
        let inner = |k: u8| T::station(from, to, k, STATIONS);
        if (1..STATIONS).map(inner).any(shown) {
            continue;
        }
        let top = residual(geom::mid_param(from, to)).abs();
        let turn = CcDecision::ParallelTurn;
        // question-mark: not-a-search — every arc between two meetings must stand off the wall.
        let (sign, _) = decide_across_reported([turn, turn.floor()], top, swing, band)
            .map_err(SectionError::undecided)?;
        if sign != Sign::Positive {
            return Err(touch());
        }
    }
    let crossings = brackets
        .into_iter()
        .map(|(lo, hi)| {
            let slope = |theta: T| {
                crate::implicit_gradient(two, first.point_at(theta)).dot(first.derivative_at(theta))
            };
            let from = geom::mid_param(lo, hi);
            // A point scalar has no hull: its bracket's two ends are adjacent.
            let over = slope(lo.enclosure_hull(hi));
            let over = if over.is_poison() { slope(from) } else { over };
            let theta = from - residual(from) / over;
            let p = first.point_at(theta);
            let off = crate::implicit_residual(one, p)
                .abs()
                .max(crate::implicit_residual(two, p).abs());
            match read(CcDecision::ParallelRuling, off, band)? {
                Sign::Zero => Ok(p),
                Sign::Positive | Sign::Negative => Err(SectionError::Unaccounted {
                    cause: "a meeting of two parallel walls' sections reads off one of them"
                        .to_owned(),
                }),
            }
        })
        .collect::<Result<_, _>>()?;
    Ok(Common { crossings, touches })
}

/// How many steps place a touch at a point scalar: over a window that turns once
/// ([`Along::least_bend`]) each squares the last's error, and the third is at the
/// rounding.
// work-bound: construction — the last step's place is taken, whose own gap decides the touch
const TURN_STEPS: u8 = 3;

/// **The first section read by the second wall's form** `F = |X|² − 1`, `X` a
/// point's offset from the wall's axis over the semi-axes along each: zero on
/// the wall, and half the shorter semi-axis times it a distance from the wall
/// there at the least.
struct Along<'a, T: Real> {
    first: &'a dyn Conic<T>,
    two: &'a Surface<T>,
    frame: geom::Frame<T>,
    semi: [T; 2],
}

impl<'a, T: Decide> Along<'a, T> {
    fn of(first: &'a dyn Conic<T>, two: &'a Surface<T>) -> Self {
        let (frame, semi) = match *two {
            Surface::Cylinder { frame, radius } => (frame, [radius.get(); 2]),
            Surface::EllipticCylinder { frame, section } => {
                (frame, [section.semi_u(), section.semi_v()])
            }
            _ => unreachable!("a parallel wall is a cylinder of either kind"),
        };
        Self {
            first,
            two,
            frame,
            semi,
        }
    }

    fn least(&self) -> T {
        self.semi[0].min(self.semi[1])
    }

    /// `v` over the semi-axes, square to the axis.
    fn shrunk(&self, v: Vec3<T>) -> [T; 2] {
        [
            v.dot(self.frame.u_ref()) / self.semi[0],
            v.dot(self.frame.v_ref()) / self.semi[1],
        ]
    }

    /// `F′` and `F″` at `theta`, and `|X|` there.
    fn jet(&self, theta: T) -> [T; 3] {
        let x = self.shrunk(self.first.point_at(theta) - self.frame.origin());
        let d = self.shrunk(self.first.derivative_at(theta));
        let dd = self.shrunk(self.first.second_derivative_at(theta));
        let dot = |a: [T; 2], b: [T; 2]| a[0] * b[0] + a[1] * b[1];
        let two = T::from_f64(2.0);
        [
            two * dot(x, d),
            two * (dot(d, d) + dot(x, dd)),
            dot(x, x).sqrt(),
        ]
    }

    /// **The least that the section bends off the wall over `window`**, in
    /// metres a radian squared: `|F″|` at the middle less the most it moves to
    /// either end. Positive, `F″` keeps one sign over the stretch, so that `F`
    /// turns at one place in it at the most, and a touch there is of the second
    /// order. `F‴ = 2(3·X′·X″ + X·X‴)`, where each derivative of `X` is at most
    /// `s`, the section's speed over the shorter semi-axis.
    fn least_bend(&self, window: (T, T)) -> T {
        let of = T::from_f64;
        let half = (window.1 - window.0) * of(0.5);
        let [_, bend, x] = self.jet(geom::mid_param(window.0, window.1));
        let s = self.first.speed_hi() / self.least();
        let third = of(2.0) * s * (of(3.0) * s + x + s * half);
        (bend.abs() - third * half) * self.least() * of(0.5)
    }

    /// **Where `F` turns in `window`, and how far off the wall the section is
    /// there**: steps of `F′` over `F″` from the window's middle. At an
    /// enclosure one step over the whole window, which holds every member's
    /// place; and the residual by its slope from the middle to there, since the
    /// slope is all but nothing on that stretch, where the residual's own hull
    /// is as wide as the place's.
    fn turning(&self, window: (T, T)) -> (Point3<T>, T) {
        let at = |theta: T| self.first.point_at(theta);
        let residual = |theta: T| crate::implicit_residual(self.two, at(theta));
        let from = geom::mid_param(window.0, window.1);
        let over = self.jet(window.0.enclosure_hull(window.1))[1];
        if over.is_poison() {
            let theta = (0..TURN_STEPS).fold(from, |theta, _| {
                let [slope, bend, _] = self.jet(theta);
                theta - slope / bend
            });
            return (at(theta), residual(theta));
        }
        let theta = from - self.jet(from)[0] / over;
        let run = from.enclosure_hull(theta);
        let slope = crate::implicit_gradient(self.two, at(run)).dot(self.first.derivative_at(run));
        (at(theta), residual(from) + slope * (theta - from))
    }
}

/// **What a walk that did not settle says of the pose**: undecided by the
/// margin it met in the band, or `touch` where every point it tried reads on the
/// wall.
fn unread(why: RootRefusal, touch: SectionError) -> SectionError {
    match why {
        RootRefusal::Escalated(diag) | RootRefusal::Touch(diag) => SectionError::undecided_on(diag),
        RootRefusal::Unsettled(Unsettled::Spent(cap)) => SectionError::Spent(cap),
        RootRefusal::Unsettled(_) => touch,
        RootRefusal::Fault(fault) => SectionError::Unaccounted {
            cause: fault.readings().to_owned(),
        },
    }
}

/// **How far a point of the first section can stand from the second**, at the
/// most: with both written `c + α·cos θ + β·sin θ` from one direction, the
/// second's `α` and `β` its own at that direction and turned the first's way,
/// the distance between the two centres and the length of the two differences.
fn farthest<T: Decide>(first: &dyn Conic<T>, second: &dyn Conic<T>) -> T {
    let zero = T::zero();
    let centre = |conic: &dyn Conic<T>| {
        // `P + P″` at any angle.
        conic.point_at(zero) + conic.second_derivative_at(zero)
    };
    let (c1, c2) = (centre(first), centre(second));
    let (a1, b1) = (first.point_at(zero) - c1, first.derivative_at(zero));
    let at = second.azimuth(c2 + a1).near(zero);
    let (a2, b2) = (second.point_at(at) - c2, second.derivative_at(at));
    let turned = b1.dot(b2);
    let [same, other] = [b1 - b2, b1 + b2].map(|d| d.norm_squared());
    let across = turned.select_le_zero(other, same);
    (c1 - c2).norm() + ((a1 - a2).norm_squared() + across).sqrt()
}
