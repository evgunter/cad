//! **The run of two arcs of one conic, read by its length.** Once the pose
//! has read two conics as one curve, what is left to ask is whether the two
//! spans lie along each other for a length, and where ([`read`]).
//!
//! **The length.** Both spans are taken in the first's parameter, whose
//! period is `P`: half-widths `h₁` and `h₂`, and `d` from the first's middle
//! to the second's. The copy of the second at `d` overlaps the first by
//! `min(2h₁, 2h₂, h₁ + h₂ − |d|)`, and the next nearest by the same with
//! `P − |d|` for `|d|`. No copy overlaps it by more than the longer. Middles and widths do not change when an arc is run
//! back, so the sense does not enter. A span with no ends is the whole turn,
//! and the overlap is all of the other.
//!
//! **Its two bounds, one question** (`EdgePairPose::ArcsRun`, by
//! `EdgePairPose::Overlap`). From below, the overlap on the one copy that `d`
//! names, at the least speed along it: past the band's escalation there is a run, and
//! the middle of that copy's overlap is inside both spans, at every member of
//! a box. From above, the longer of that copy's, at the greatest speed along
//! it, and the next one's, at the curve's: short of the
//! escalation at every member there is none, for by C5's stretch rule
//! (`crates/geom-brep/README.md`) the overlap's two ends are then one
//! meeting, and the ends are read already. Neither refuses. At a point on a
//! circle the two bounds are one number, so one of the two holds. Over a box
//! they part where the middles can stand opposite, by as far as `d` passes
//! half a turn: arcs whose ends overlap by less than that have a run at every
//! member and no one place for it, and refuse.
//!
//! **At a joint** (an end of one met at an end of the other, the two running
//! on from it opposite ways) one copy ends where the other begins, so the
//! overlap left is the other copy's: what the two widths make past a turn.
//! That reads no angle between the two, whose remainder would leave a joint
//! open over a wide box. Two joints are the turn's two, and the arcs fill it
//! once.

use geom::StoresFoot;
use geom_core::decision::Escalation;
use geom_core::k_stats::{
    Answer, Answered, AttemptEnd, Says, ask, decide_reported, step, straddle,
};
use geom_core::{Band, Decided, Indeterminate, Margin, MarginDiag, Real, Sign};

use super::pose::{Candidate, EdgePairPose, Root, Sense, conic_of, foot, speeds_within};
use super::{BandEdge, Hit, MeetFault, Meeting, Span, SpanEnd};

/// Whether `found`, the meetings of two spans' ends, holds the joint at the
/// first span's `end` (module docs).
fn joint<T: Real>(found: &[Meeting<T>], sense: Sense, end: SpanEnd) -> bool {
    found.iter().any(|m| match (m.on_a, m.on_b) {
        (Hit::End(x), Hit::End(y)) => x == end && (x == y) == (sense == Sense::Opposite),
        (Hit::On { .. }, _) | (_, Hit::On { .. }) => false,
    })
}

/// Whether two arcs share a run (`EdgePairPose::ArcsRun`), as it is recorded.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shares {
    /// A run, which carries its length.
    Run,
    /// Their ends alone.
    Ends,
}

impl Answer for Shares {
    fn says(self) -> Says {
        match self {
            Self::Run => Sign::Positive,
            Self::Ends => Sign::Zero,
        }
        .says()
    }

    fn carries(self) -> bool {
        matches!(self, Self::Run)
    }
}

/// **The run's length, from its bounds `(below, above)`** (module docs), or
/// `None` where there is no run.
fn run_length<T: StoresFoot>(
    (below, above): (T, T),
    band: Band,
) -> Result<Option<MarginDiag>, Indeterminate> {
    let read = |over: T| {
        decide_reported(EdgePairPose::Overlap, Margin::of(over), band).map_err(Escalation::erased)
    };
    let past = |read: Result<Decided, Indeterminate>| BandEdge::Far.parts(read.map(|r| r.sign));
    let readings = || {
        let (below, above) = (read(below), read(above));
        match (below, above) {
            (Ok(length), _) if length.sign == Sign::Positive => {
                Ok(Answered::with(Shares::Run, length.margin))
            }
            (_, above) if past(above) == Ok(false) => Ok(Answered::bare(Shares::Ends)),
            (Err(open), _) | (_, Err(open)) => Err(open),
            (Ok(below), Ok(above)) => {
                Err(straddle(EdgePairPose::Overlap, below, above, band).erased())
            }
        }
    };
    let why = "a bound past the escalation is a run at every member, and one short of it none";
    ask(
        EdgePairPose::ArcsRun,
        || step(why, readings, Result::is_ok),
        |&open| AttemptEnd::Undecided(open),
    )
    .map(|shares| shares.value)
}

/// **Where two arcs of one conic run along each other** (module docs),
/// `found` the meetings of their ends: a point inside both and the run's
/// length, or `None` where they share no more than those meetings.
///
/// # Errors
///
/// The length neither past the band's escalation at every member of a box nor
/// short of it at every one.
pub(super) fn read<T: StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    sense: Sense,
    found: &[Meeting<T>],
    band: Band,
) -> Result<Option<(Candidate<T>, MarginDiag)>, MeetFault> {
    let joints = [SpanEnd::Start, SpanEnd::Stop].map(|end| joint(found, sense, end));
    if joints == [true, true] {
        return Ok(None);
    }
    let k = conic_of(a.carrier())?;
    let ((a0, a1), (b0, b1)) = (a.params(), b.params());
    let (width_a, width_b) = (a1 - a0, b1 - b0);
    let half = |x: T| geom::mid_param(T::zero(), x);
    let (mid_a, mid_b) = (geom::mid_param(a0, a1), geom::mid_param(b0, b1));
    let d = k.azimuth(b.carrier().eval(mid_b)).near(mid_a) - mid_a;
    let (named, other, middle) = match (a.ended(), b.ended()) {
        (true, true) => {
            let whole = width_a.min(width_b);
            let sum = width_a + width_b;
            // How far a copy whose middle is `off` from the first's overlaps.
            let over = |off: T| {
                let copy = whole.min(half(sum) - off);
                if joints.contains(&true) {
                    copy.min(sum - T::tau())
                } else {
                    copy
                }
            };
            let (ha, hb) = (half(width_a), half(width_b));
            let lo = (T::zero() - ha).max(d - hb);
            let hi = ha.min(d + hb);
            let other = over(T::tau() - d.abs());
            (over(d.abs()), other, geom::mid_param(lo, hi))
        }
        (true, false) => (width_a, T::zero(), T::zero()),
        (false, true) => (width_b, T::zero(), d),
        (false, false) => (T::tau(), T::zero(), T::zero()),
    };
    // An overlap is no shorter than nothing.
    let (named, other) = (named.max(T::zero()), other.max(T::zero()));
    let ta = mid_a + middle;
    let (least, greatest) = match a.carrier() {
        geom::Curve3::Circle(_) => (k.speed_lo(), k.speed_hi()),
        _ => speeds_within(k, ta, half(named)),
    };
    let above = (named * greatest).max(other * k.speed_hi());
    let Some(length) = run_length((named * least, above), band)? else {
        return Ok(None);
    };
    let point = a.carrier().eval(ta);
    let at = Candidate {
        point,
        ta,
        tb: foot(b, point, band),
        bound: None,
        root: Root::Own,
    };
    Ok(Some((at, length)))
}
