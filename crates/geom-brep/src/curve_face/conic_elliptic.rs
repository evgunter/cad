//! **A circle's or an ellipse's span against an elliptic cylinder's wall**
//! ([`Door::ConicQuadric`](super::Door::ConicQuadric)): the span lying on the wall, or shown clear of
//! it, or handed to the walk that finds where it meets it.
//!
//! With `x` and `y` a point's components along the section's axes, the wall
//! is the zero set of `G = (x²/a² + y²/b² − 1)/2`, and along a conic both
//! `G` and `|∇G|² = x²/a⁴ + y²/b⁴` are trigonometric polynomials of degree
//! two. `G` is no distance: where the wall is `a : b` slender, a metre off
//! it is worth `a/b` times as much of `G` beside the flat as beside the
//! sharp end. What stands for the distance is
//! [`crate::implicit::elliptic_reach`], a lower bound in metres that rises
//! with `|G|` and falls with `|∇G|`. So over a piece of the span the least
//! `|G|` and the greatest `|∇G|` bound the distance of every point of it,
//! and halving the piece brings the bound to the distance.
//!
//! **A span that is not shown clear is the walk's** (`crate::conic_distance`,
//! "The step on an elliptic wall"): the certified subdivision on `G` along the
//! conic, whose roots are the span's meetings with the wall, and which leaves
//! a touch unread as it does against a round wall.

use geom::{Conic, ConicPoly, Frame, SectionAxes, Surface};
use geom_core::k_stats::{OneSided, Wanting, one_sided};
use geom_core::work::{Allowed, Cap, Counted};
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, Sign, SizedPass};

use super::pose::{EdgeFacePose, Pose, PoseRefusal, PoseRung, Refused};
use crate::ScalarLanes;
use crate::curve_pair::Span;
use crate::implicit::elliptic_reach;

/// The most pieces of one span that [`clear`] reads. A span clear of the
/// wall settles in a few, and one that crosses it leaves two or three a
/// level about each crossing. What spends the budget is a span that keeps
/// within the band of the wall along a run, no piece of which is clear.
// work-bound: cap — the span is not shown clear of the wall, and the walk reads it
const CLEAR_BUDGET: Cap = Cap::new(
    &Counted {
        name: "clear_of_an_elliptic_wall",
        unit: "pieces of a round span against an elliptic wall",
    },
    512,
);

/// The most times a span is halved: a double's mantissa, past which a piece
/// has no middle of its own. A point a piece's length along a span that
/// crosses the wall is off it by about that length, so a piece speaks for its
/// points only where it is short beside the band, and a turn of some metres
/// takes over forty halvings to be that at the least `ε`.
// work-bound: floor — a piece this short has no point that was not asked
const HALVINGS: Cap = Cap::new(
    &Counted {
        name: "clear_of_an_elliptic_wall_halvings",
        unit: "halvings of a round span against an elliptic wall",
    },
    52,
);

/// `2G` and `|∇G|²` along a conic (module docs).
pub(super) struct Form<T: geom_core::Real> {
    twice: ConicPoly<T>,
    slope: ConicPoly<T>,
    least: T,
}

impl<T: Decide> Form<T> {
    pub(super) fn of(conic: &dyn Conic<T>, frame: &Frame<T>, section: SectionAxes<T>) -> Self {
        let position = conic.position();
        let along = |axis, semi: T| {
            let share = position.height(frame.origin(), axis).divided(semi).square();
            let slope = share.divided(semi).divided(semi);
            (share, slope)
        };
        let (x, sx) = along(frame.u_ref(), section.semi_u());
        let (y, sy) = along(frame.v_ref(), section.semi_v());
        Self {
            twice: x.sum(&y).shifted(-T::one()),
            slope: sx.sum(&sy),
            least: section.least(),
        }
    }

    /// The signed distance, positive outside, as [`elliptic_reach`] bounds
    /// it from below in size, of the conic's point at `t`.
    fn at(&self, t: T) -> T {
        let (twice, slope) = (self.twice.value_at(t).value, self.slope.value_at(t).value);
        let reach = elliptic_reach(twice.abs(), slope.max(T::zero()), self.least);
        twice.select_le_zero(-reach, reach)
    }

    /// **A lower bound in metres on the distance from the wall of every
    /// point of the piece**, where the piece keeps to one side of it, and
    /// zero or less where that is not shown.
    pub(super) fn floor(&self, piece: (T, T)) -> T {
        let over = |form: &ConicPoly<T>| {
            let ((lo, hi), (least, most)) = (form.range_over(piece), form.range_over_turn());
            (lo.max(least), hi.min(most))
        };
        let (lo, hi) = over(&self.twice);
        let (_, slope) = over(&self.slope);
        // One of the two is the least size of `2G` on a side, and the other
        // is under zero.
        let off = lo.max(-hi);
        let reach = elliptic_reach(off.max(T::zero()), slope.max(T::zero()), self.least);
        off.select_le_zero(off.min(T::zero()), reach)
    }
}

/// **Whether a round span lies on an elliptic wall**: the margin it is within
/// the band by over its whole length, or `None` where a point of it is off.
///
/// Off at a point is off along every piece: the wall's form along a conic is a
/// trigonometric polynomial of degree two, zero at four angles at most or at
/// all of them. So the span's quarter points are asked first, and a span with
/// none of them decided off goes to the within-band reader.
///
/// # Errors
///
/// The within-band reader's refusals (`pose::within`);
/// [`PoseRefusal::Fault`] for another pair of kinds.
pub fn rides<T: ScalarLanes>(
    span: &Span<'_, T>,
    wall: &Surface<T>,
    band: Band,
) -> Result<Option<MarginDiag>, PoseRefusal> {
    const WHY: &str = "a point not shown off leaves the span to the within-band reader";
    let (conic, frame, section) = pair(span, wall)?;
    let form = Form::of(conic, &frame, section);
    let (t0, t1) = span.params();
    let off = (1..4_u8).any(|i| {
        let dist = form.at(T::station(t0, t1, i, 4_u8));
        let read = one_sided(EdgeFacePose::Clearance, Margin::of(dist), band, WHY);
        read.prunes(SizedPass::NonZero).is_some()
    });
    if off {
        return Ok(None);
    }
    super::pose::within(span, wall, band)
}

/// A conic, and an elliptic wall by its frame and semi-axes.
type Pair<'s, T> = (&'s dyn Conic<T>, Frame<T>, SectionAxes<T>);

/// The conic and the wall of the pair.
fn pair<'s, T: Decide>(span: &Span<'s, T>, wall: &Surface<T>) -> Result<Pair<'s, T>, PoseRefusal> {
    match (span.carrier().conic(), wall) {
        (Some(conic), &Surface::EllipticCylinder { frame, section }) => Ok((conic, frame, section)),
        _ => Err(PoseRefusal::Fault(
            "a conic's lane against an elliptic wall was handed another pair of kinds",
        )),
    }
}

/// **A round span against an elliptic wall** ([`super::pose()`]): lying on it
/// ([`rides`]), clear of it ([`clear`]), or met at the roots of its form
/// along the conic, which the walk finds (`crate::conic_distance`, "The step
/// on an elliptic wall").
pub(super) fn read<T: ScalarLanes>(
    span: &Span<'_, T>,
    wall: &Surface<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    if let Some(margin) = rides(span, wall, band)? {
        return Ok(Pose::Lies(margin));
    }
    clear(span, pair(span, wall)?, band)
}

/// **Whether a round span is clear of an elliptic wall**: [`Pose::Apart`]
/// where every point of it is shown past the band's escalation `Kε`.
///
/// The span is halved level by level, and a piece leaves once its floor
/// ([`Form::floor`]) is decided past `Kε`. The pieces are one-signed and meet
/// at their ends, so a span whose pieces have all left keeps to one side.
///
/// # Errors
///
/// The stretch from the first piece that is not clear to the last, where a
/// point's distance is undecided in the band's gap ([`PoseRung::Extreme`]) and
/// no point is found on the wall or on both its sides. A span with such a
/// point, or none of the three, is the walk's
/// ([`Formed::Ladder`](super::pose::Formed)).
fn clear<T: Decide>(
    span: &Span<'_, T>,
    (conic, frame, section): Pair<'_, T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    const WHY: &str = "a piece not shown clear is halved, and one never shown clear refuses";
    let test = |margin: T| -> OneSided {
        one_sided(EdgeFacePose::Clearance, Margin::of(margin), band, WHY)
    };
    let form = Form::of(conic, &frame, section);
    let most = Allowed::fixed(CLEAR_BUDGET).limit();
    let mut read = 0;
    let mut level = vec![super::ascending(span.params())];
    let mut wanting = Wanting::default();
    let mut gap: Option<OneSided> = None;
    let (mut outside, mut inside, mut on) = (false, false, false);
    for halved in 0..=Allowed::fixed(HALVINGS).limit() {
        read += level.len();
        let mut next = Vec::new();
        for (a, b) in level {
            let shown = test(form.floor((a, b)));
            if shown.prunes(SizedPass::Positive).is_some() {
                continue;
            }
            wanting.note(&shown);
            let mid = geom::mid_param(a, b);
            // A cut edge ends on the wall, which no middle does.
            let ends = (halved == 0).then_some([a, b]);
            for t in ends.into_iter().flatten().chain([mid]) {
                let point = test(form.at(t));
                match point.prunes(SizedPass::AnySign) {
                    Some(Sign::Positive) => outside = true,
                    Some(Sign::Negative) => inside = true,
                    Some(Sign::Zero) => on = true,
                    None => gap = gap.or(Some(point)),
                }
            }
            next.extend([(a, mid), (mid, b)]);
        }
        level = next;
        if level.is_empty() {
            return Ok(Pose::Apart);
        }
        if on || (outside && inside) {
            break;
        }
        if read + level.len() > most {
            break;
        }
    }
    let window = match (level.first(), level.last()) {
        (Some(first), Some(last)) => Some((first.0, last.1)),
        _ => None,
    };
    let undecided: Option<Indeterminate> = if on || (outside && inside) {
        None
    } else if let Some(point) = gap {
        point.rests().err()
    } else {
        let _ = wanting.rests();
        None
    };
    undecided.map_or(Ok(super::pose::ladder()), |gap| {
        Err(Refused::over(
            PoseRefusal::in_band(PoseRung::Extreme)(gap),
            window,
        ))
    })
}
