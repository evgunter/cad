//! **An edge read against the line or circle two surfaces are tangent
//! along.** The two surfaces meet on that curve alone, so an edge on one
//! meets the other where it meets the curve. Read there it is two curves
//! that meet, where against the surface it would be a double root in
//! band.
//!
//! Two readers ask it: the boolean, of an edge whose face it glued
//! tangent to another, along a line or a circle, and the census, of the
//! record of such a touch along a line ([`at_rest`]).

use geom_brep::curve_pair::{Hit, MeetFault, MeetKind, Span, meet};
use geom_core::{Band, Decide, Point3, Real};

use crate::body::Body;
use crate::entity::FaceKey;
use crate::faces_meet::{faces_meet, meet_ball};

/// How an edge meets the curve two surfaces are tangent along
/// ([`span_on_locus`]).
pub(crate) enum LocusMeetings<T: Real> {
    /// Not read: there is no such curve, the edge has no window on it
    /// ([`window`]), or the meeting reader refused.
    Unread,
    /// The edge runs along the curve.
    Along,
    /// Every meeting, each at a point.
    Points {
        /// Those strictly inside the edge, each at its parameter, in the
        /// reader's order.
        inside: Vec<(T, Point3<T>)>,
        /// Whether one is at an end of the edge.
        at_an_end: bool,
    },
}

/// A meeting reader's kernel fault, which no pose accounts for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ReaderFault {
    /// What faulted.
    pub(crate) what: &'static str,
}

/// **The span of `view`'s edge read against `locus`**, as two curves
/// ([`geom_brep::curve_pair::meet`]), over the window of the curve the
/// edge reaches ([`window`]).
///
/// # Errors
///
/// The meeting reader's fault ([`fault_or_unread`]).
pub(crate) fn span_on_locus<T: Decide + geom::StoresFoot>(
    span: &Span<'_, T>,
    (x, view): (&Body<T>, crate::live::EdgeView<'_, T>),
    locus: &geom::Curve3<T>,
    band: Band,
) -> Result<LocusMeetings<T>, ReaderFault> {
    let Some(window) = window(locus, x, view) else {
        return Ok(LocusMeetings::Unread);
    };
    span_on_window(span, (locus, window), band)
}

/// **An edge's span read against a whole circle `rim`** two faces were glued
/// on, as [`span_on_locus`] reads it against a locus.
///
/// # Errors
///
/// As [`span_on_locus`].
pub(crate) fn span_on_rim<T: Decide + geom::StoresFoot>(
    span: &Span<'_, T>,
    rim: &geom::Curve3<T>,
    band: Band,
) -> Result<LocusMeetings<T>, ReaderFault> {
    match rim.period() {
        Some(period) => span_on_window(span, (rim, (T::zero(), period.length())), band),
        None => Ok(LocusMeetings::Unread),
    }
}

/// The meetings of `span` with `locus` over `window`.
fn span_on_window<T: Decide + geom::StoresFoot>(
    span: &Span<'_, T>,
    (locus, window): (&geom::Curve3<T>, (T, T)),
    band: Band,
) -> Result<LocusMeetings<T>, ReaderFault> {
    let meetings = match meet(span, &Span::new(locus, window), band) {
        Ok(meetings) => meetings,
        Err(refusal) => {
            return fault_or_unread(refusal.fault).map(|()| LocusMeetings::Unread);
        }
    };
    if meetings.shared.is_some() {
        return Ok(LocusMeetings::Along);
    }
    let mut inside = Vec::new();
    let mut at_an_end = false;
    for m in meetings.points {
        match m.on_a {
            Hit::On { t, .. } => inside.push((t, m.point)),
            Hit::End(_) => at_an_end = true,
        }
    }
    Ok(LocusMeetings::Points { inside, at_an_end })
}

/// A meeting reader's refusal, which leaves the meetings unread.
///
/// # Errors
///
/// [`ReaderFault`] where it is a kernel fault.
fn fault_or_unread(fault: MeetFault) -> Result<(), ReaderFault> {
    match fault.kind() {
        MeetKind::Fault { what } => Err(ReaderFault { what }),
        _ => Ok(()),
    }
}

/// **The parameter window of `locus` holding every point of `view`'s
/// edge**: a closed carrier's whole period; on a line, the range of the
/// edge's cover along it ([`crate::cover::edge_cover_linked`]), widened on
/// each side by the radius of the cover's ball, so that an edge square to
/// the line still spans a stretch of it. `None` for a locus that is neither, or
/// an edge with no cover.
fn window<T: Decide>(
    locus: &geom::Curve3<T>,
    x: &Body<T>,
    view: crate::live::EdgeView<'_, T>,
) -> Option<(T, T)> {
    if let Some(period) = locus.period() {
        return Some((T::zero(), period.length()));
    }
    let line = locus.as_line()?;
    let dir = line.dir.get();
    // cover-reader: examines — an edge cover's range along a glued tangent line, widened by its ball's radius, bounds the stretch of the line its meetings with the edge are read over: a bigger cover reads more of the line, where the edge has no point, and finds the same meetings
    let cover = crate::cover::edge_cover_linked(x, view).ok()?;
    let (lo, hi) = cover.range_along(line.origin, dir);
    let (_, radius) = cover.ball();
    Some((lo - radius, hi + radius))
}

/// The pad a face's reach along a direction or a witness line is widened
/// by: the band's sweep pad, a tolerance.
pub(crate) fn witness_pad<T: Real>(band: Band) -> T {
    crate::boxes::sweep_pad_width(band).at::<T>()
}

/// **The line two faces' carriers are tangent along**, `fa` on `a` and
/// `fb` on `b`, their surfaces given, the carriers read across `reach`
/// ([`geom_brep::tangent_locus_of_faces`]). Each face's padded reach is
/// read along a direction from a point of the locus, so a face that does
/// not reach the locus settles an in-band reading of the carriers.
///
/// # Errors
///
/// [`geom_brep::TangentLocusError`] where the carriers derive no line.
pub(crate) fn of_faces<T: geom_brep::ScalarLanes>(
    (a, fa, sa): (&Body<T>, FaceKey, &geom::Surface<T>),
    (b, fb, sb): (&Body<T>, FaceKey, &geom::Surface<T>),
    reach: geom_brep::ExtentBall<T>,
    band: Band,
) -> Result<geom_brep::TangentLocus<T>, geom_brep::TangentLocusError> {
    let pad = witness_pad::<T>(band);
    let extents = |at, across: geom_core::UnitVec3<T>| {
        [(a, fa), (b, fb)].map(|(body, face)| {
            // cover-reader: refuses — each face's cover's range across the locus reads a face clear of it only where it stands off: a looser range reaches the locus and leaves the carriers' escalation standing
            crate::cover::face_range_along(body, face, at, across.get(), band)
                .ok()
                .map(|(lo, hi)| (lo - pad, hi + pad))
        })
    };
    geom_brep::tangent_locus_of_faces(sa, sb, reach, band, extents)
}

/// **The line two faces of `body` are tangent along, as their surfaces
/// give it** ([`of_faces`]), read over the extent the two faces' own record is
/// ([`crate::faces_meet`]).
/// `None` where that does not read or the two derive no line. It says
/// nothing of whether either face holds a stretch of the line.
pub(crate) fn at_rest<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    [a, b]: [FaceKey; 2],
    band: Band,
) -> Option<geom::Curve3<T>> {
    let faces = faces_meet((body, a), (body, b), band).ok()?;
    let reach = meet_ball(&faces.meet).ok()?;
    let surface = |f| body.face(f)?.surface().ok();
    let (sa, sb) = (surface(a)?, surface(b)?);
    match of_faces((body, a, sa), (body, b, sb), reach, band) {
        Ok(geom_brep::TangentLocus::Line { line, .. }) => Some(geom::Curve3::Line(line)),
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{ReaderFault, fault_or_unread};
    use geom_brep::curve_pair::MeetFault;

    /// **A meeting reader's kernel fault is no unread meeting.** Every
    /// other refusal of it leaves the meetings unread, for the crossing
    /// reading to answer.
    #[test]
    fn a_meeting_readers_fault_goes_out_as_one() {
        let readings = "two";
        assert!(fault_or_unread(MeetFault::Desync).is_err());
        assert_eq!(
            fault_or_unread(MeetFault::Contradiction { readings }),
            Err(ReaderFault { what: readings })
        );
        let unread = MeetFault::Unsupported { pose: "the row's" };
        assert_eq!(fault_or_unread(unread), Ok(()));
    }
}
