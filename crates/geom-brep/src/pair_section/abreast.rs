//! **Two cylinders on parallel axes, either of them elliptic**: the rulings
//! they meet in, through the common points of their two sections.
//!
//! In the plane square to the axes each wall is a conic, and along the first
//! wall's the second wall's form is a trigonometric polynomial of degree two,
//! so the two have four common points at most. **The count is the certified
//! walk's** (`crate::conic_distance::walk`), which shows each stretch of the
//! turn clear of the second wall, or monotone with one meeting. It never tells
//! two near meetings from a touch by their distance: a stretch it settles
//! neither way refuses the pose, as a tangency where the section stands on the
//! wall there ([`SectionError::Pinched`]) and by its margin where it is
//! undecided. And between two meetings that follow each other the first section
//! is decided past the band from the second wall, on some point of the arc, so
//! that no two are one crossing's reading twice.
//!
//! **The axes are parallel across the region to within the band's zero**, so
//! at another station the sections stand by as much off where the plane has
//! them. An arc's margin is read across that swing, and the walk shows a
//! stretch clear past the band's escalation alone, which is wider.
//!
//! A meeting's place is read again at the caller's scalar: one step of the
//! residual over its slope along the section, from a point of the bracket that
//! the walk closed. At an enclosure the slope is read over the whole bracket,
//! so the step encloses every member's meeting; at a dual the step carries the
//! meeting's own derivative.
//!
//! *Not yet*: a touch has no ruling listed, where two round walls' has
//! (`work/lathe/two-elliptic-cylinders-on-parallel-axes-have-no-section.md`).

use geom::{Conic, Surface};
use geom_core::k_stats::{decide_across_reported, decide_reported, one_sided};
use geom_core::{Band, Decide, Margin, Point3, Sign, SizedPass};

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

/// **The common points of two parallel walls' sections**, one a ruling,
/// `swing` how far the sections move against each other over the region (module
/// docs). None where the walls stand clear or one inside the other.
///
/// # Errors
///
/// [`SectionError::CoincidentSurfaces`] for one surface;
/// [`SectionError::Pinched`] where the walls touch;
/// [`SectionError::Escalated`] for a question in the band.
pub(super) fn rulings<T: Decide>(
    (first, one): Cut<'_, T>,
    (second, two): Cut<'_, T>,
    swing: T,
    band: Band,
) -> Result<Vec<Point3<T>>, SectionError> {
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
    // A stretch the walk settled neither way is undecided where the section
    // stands in the band's gap off the wall, and a touch where it stands on it.
    if let Some(left) = walked.refused.into_iter().next() {
        let at = geom::mid_param(left.window.0, left.window.1);
        let why = left.why;
        left.left().rests();
        return Err(match read(CcDecision::ParallelTurn, residual(at), band)? {
            Sign::Zero => touch(),
            Sign::Positive | Sign::Negative => unread(why, touch()),
        });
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
    brackets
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
        .collect()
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
