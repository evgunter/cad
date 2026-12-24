//! **Whether two walls of one screw meet**, asked of the curves that they
//! are swept from.
//!
//! A screw moves its section rigidly, so what the section does in its own
//! plane its walls do in space. Where that plane holds the axis, the wall
//! of a curve passes through the plane again at each whole climb: two
//! walls meet exactly where one's curve meets the other's, moved along the
//! axis by some whole number of climbs, and a wall meets itself where its
//! curve does. Where the plane stands square to the axis, a wall passes
//! through it once, and the curves are compared as they stand.
//!
//! Each question here is one pair of curves and one such move. The curves
//! and the climb are what a wall carries (`geom::Surface::screw`), so a
//! reader of two finished walls asks it as the sweep that built them did,
//! over the moves that the two curves' heights allow.

use geom::Curve3;
use geom_brep::curve_pair::{self, Hit, MeetKind, Span, SpanEnd};
use geom_core::{Band, Indeterminate};

/// Why [`sections_meet`] gave no answer.
#[derive(Clone, Debug)]
pub enum SectionsUnread {
    /// It is not decided, with the escalation where a margin fell in the
    /// band.
    Undecided(Option<Indeterminate>),
    /// The readings contradict each other: a kernel fault.
    Fault(&'static str),
}

/// **Whether two curves of a screw's section share a point** other than an
/// end that they hold in common: each a curve in the section's plane with
/// its span, the second already moved. `joined` answers whether an end of
/// the first is that same end of the second by construction, and `beside`
/// whether the two hold one such end, where two lines may meet only by
/// running back over each other.
///
/// # Errors
///
/// [`SectionsUnread`].
pub fn sections_meet<T: geom::StoresFoot>(
    [(x, over_x), (y, over_y)]: [(&Curve3<T>, (T, T)); 2],
    beside: bool,
    joined: impl Fn(SpanEnd, SpanEnd) -> bool,
    band: Band,
) -> Result<bool, SectionsUnread> {
    let undecided = SectionsUnread::Undecided;
    if x.as_line().is_some() && y.as_line().is_some() {
        let a = (x.eval(over_x.0), x.eval(over_x.1));
        let b = (y.eval(over_y.0), y.eval(over_y.1));
        return if beside {
            crate::line_segments_overlap(a, b, band)
        } else {
            crate::line_segments_meet(a, b, band)
        }
        .map_err(|source| undecided(Some(source)));
    }
    let off_joint = |m: &curve_pair::Meeting<T>| match (m.on_a, m.on_b) {
        (Hit::End(a), Hit::End(b)) => !joined(a, b),
        _ => true,
    };
    match curve_pair::meet(&Span::new(x, over_x), &Span::new(y, over_y), band) {
        Ok(met) => Ok(met.points.iter().any(off_joint)),
        Err(refusal) if refusal.found.iter().any(off_joint) => Ok(true),
        Err(refusal) => Err(match refusal.fault.kind() {
            MeetKind::Fault { what } => SectionsUnread::Fault(what),
            MeetKind::Escalated(source) | MeetKind::Touch(source) => undecided(Some(source)),
            MeetKind::Unread(_) => undecided(None),
        }),
    }
}
