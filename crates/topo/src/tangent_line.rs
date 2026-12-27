//! **An edge read against the curve two faces have in common**: the line or
//! circle their surfaces are tangent along, or the rim of a junction that
//! parts them. They meet on that curve alone, so an edge on one meets the
//! other where it meets the curve. Read there it is two curves that meet,
//! where against the surface it would be a double root in band.
//!
//! Three readers ask it: the boolean's crossing layer, of an edge whose face
//! it glued to another, tangent along a line or a circle or on such a rim; its
//! sector readers, of whether an edge at a junction leaves the rim at the
//! vertex; and the census, of the record of a touch along a line
//! ([`at_rest`]).

use geom_brep::curve_pair::{Hit, MeetFault, MeetKind, Meeting, Span, SpanEnd, meet, own_meeting};
use geom_core::ladder::{Climb, Rung, climb_agreeing};
use geom_core::{Band, Decide, Indeterminate, Point3, Real};

use crate::body::Body;
use crate::entity::FaceKey;
use crate::faces_meet::{faces_meet, meet_ball};

/// How an edge meets the curve two faces have in common
/// ([`span_on_locus`]).
pub(crate) enum LocusMeetings<'a, T: Real> {
    /// Not read: there is no such curve, the edge has no window on it
    /// ([`window`]), or the meeting reader refused.
    Unread,
    /// The edge runs along the curve.
    Along,
    /// Every meeting, each at a point.
    Points(LocusPoints<'a, T>),
}

/// An edge's meetings with the curve, each at a point.
pub(crate) struct LocusPoints<'a, T: Real> {
    /// Those strictly inside the edge, each with its parameter there, in
    /// the reader's order. The edge is the meeting's first curve.
    pub(crate) inside: Vec<(T, Meeting<T>)>,
    /// The ends of the edge that one is at.
    pub(crate) ends: Vec<SpanEnd>,
    /// The edge and the stretch of the curve that they were read on.
    spans: (&'a Span<'a, T>, Span<'a, T>),
}

impl<T: Decide + geom::StoresFoot> LocusPoints<'_, T> {
    /// **What a face says of each meeting strictly inside the edge**, asked by
    /// `asks` of every place a member's own meeting can be
    /// ([`own_meeting`]), and not of the one point found: where the face's
    /// boundary runs among those places, some members meet inside it and others
    /// past it. Where no such place is known, `asks` is handed what left it open,
    /// and the meeting is unread. Each is asked as the iterator reaches it.
    pub(crate) fn asked<A>(
        &self,
        band: Band,
        mut asks: impl FnMut(Result<(T, Point3<T>), Indeterminate>) -> A,
    ) -> impl Iterator<Item = A> {
        let (edge, locus) = (self.spans.0, &self.spans.1);
        (self.inside.iter()).map(move |(_t, m)| {
            // REVIEW: mode 1 is plain main's question, the place found.
            #[cfg(test)]
            if review::MODE.get() == 1 {
                return asks(Ok((*_t, m.point)));
            }
            let own = own_meeting((edge, locus), m, band);
            #[cfg(test)]
            review::saw(&own, m.point);
            asks(own)
        })
    }
}

/// A meeting reader's kernel fault, which no pose accounts for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ReaderFault {
    /// What faulted.
    pub(crate) what: &'static str,
}

/// **What an edge's faces say of the rims they were glued on**: each of
/// `faces` the edge lies on, with its rim, is asked where the edge (`span`)
/// meets that rim. Of one whose meetings are all read, `says` gives the face's
/// answer, from the points strictly inside the edge and the ends that are on
/// the rim. `None` where no face answers.
///
/// **Which faces are asked, and what one says, are the caller's**: a place and
/// a side are not known to the same faces. The rest is here alone. A face
/// passes where the edge runs along its rim or `says` has nothing to say, and
/// one whose rim the edge is read against in vain is kept open
/// ([`climb_agreeing`]): answered past at a point, and over a box only where
/// no member could decide it.
///
/// # Errors
///
/// The meeting reader's fault, `says`' refusal, and `opposed` where two answers
/// do not `agree`.
pub(crate) fn ask_rims<T: Decide + geom::StoresFoot, F, A, E: From<ReaderFault>>(
    span: &Span<'_, T>,
    faces: impl IntoIterator<Item = (crate::rim_wedge::Rim<T>, F)>,
    band: Band,
    mut says: impl FnMut(F, &[(T, Meeting<T>)], &[SpanEnd]) -> Result<Option<A>, E>,
    agree: impl Fn(&A, &A) -> bool,
    opposed: impl FnOnce() -> E,
) -> Result<Option<A>, E> {
    let ask = |(rim, face): (crate::rim_wedge::Rim<T>, F)| {
        let rim = rim.circle();
        match span_on_locus(span, (&rim, whole_turn(&rim)), band) {
            Ok(LocusMeetings::Points(met)) => match says(face, &met.inside, &met.ends) {
                Ok(Some(answer)) => Rung::Answers(Ok(answer)),
                Ok(None) => Rung::Passes,
                Err(refusal) => Rung::Aborts(Err(refusal)),
            },
            Ok(LocusMeetings::Along) => Rung::Passes,
            Ok(LocusMeetings::Unread) => Rung::InBand(()),
            Err(fault) => Rung::Aborts(Err(fault.into())),
        }
    };
    let one = |a: &Result<A, E>, b: &Result<A, E>| matches!((a, b), (Ok(a), Ok(b)) if agree(a, b));
    // any-climb: pin — either_face_of_an_edge_says_where_it_leaves_a_rim
    match climb_agreeing::<T, _, _, _>(faces, ask, one) {
        Ok(Climb::Answered { answer, .. }) => answer.map(Some),
        Ok(Climb::Passed | Climb::Undecided(())) => Ok(None),
        Err(_) => Err(opposed()),
    }
}

/// **An edge's span read against `locus`**, as two curves
/// ([`geom_brep::curve_pair::meet`]), over `window`: the stretch of the
/// curve that holds every point the edge could meet ([`window`],
/// [`whole_turn`]). [`LocusMeetings::Unread`] where there is none.
///
/// # Errors
///
/// The meeting reader's fault ([`fault_or_unread`]).
pub(crate) fn span_on_locus<'a, T: Decide + geom::StoresFoot>(
    span: &'a Span<'a, T>,
    (locus, window): (&'a geom::Curve3<T>, Option<(T, T)>),
    band: Band,
) -> Result<LocusMeetings<'a, T>, ReaderFault> {
    let Some(window) = window else {
        return Ok(LocusMeetings::Unread);
    };
    let locus = Span::new(locus, window);
    let meetings = match meet(span, &locus, band) {
        Ok(meetings) => meetings,
        Err(refusal) => {
            return fault_or_unread(refusal.fault).map(|()| LocusMeetings::Unread);
        }
    };
    if meetings.shared.is_some() {
        return Ok(LocusMeetings::Along);
    }
    let mut inside = Vec::new();
    let mut ends = Vec::new();
    for m in meetings.points {
        match m.on_a {
            Hit::On { t, .. } => inside.push((t, m)),
            Hit::End(end) => ends.push(end),
        }
    }
    Ok(LocusMeetings::Points(LocusPoints {
        inside,
        ends,
        spans: (span, locus),
    }))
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

/// A closed carrier's whole period, which holds every point an edge could
/// meet; `None` for an open one.
pub(crate) fn whole_turn<T: Decide>(locus: &geom::Curve3<T>) -> Option<(T, T)> {
    Some((T::zero(), locus.period()?.length()))
}

/// **The parameter window of `locus` holding every point of `view`'s
/// edge**: a closed carrier's whole period; on a line, the range of the
/// edge's cover along it ([`crate::cover::edge_cover_linked`]), widened on
/// each side by the radius of the cover's ball, so that an edge square to
/// the line still spans a stretch of it. `None` for a locus that is neither, or
/// an edge with no cover.
pub(crate) fn window<T: Decide>(
    locus: &geom::Curve3<T>,
    x: &Body<T>,
    view: crate::live::EdgeView<'_, T>,
) -> Option<(T, T)> {
    if let Some(turn) = whole_turn(locus) {
        return Some(turn);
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

/// REVIEW PROBE of PR 11788, never merged.
#[cfg(test)]
pub(crate) mod review {
    use core::cell::{Cell, RefCell};
    use geom_core::{Decide, Indeterminate, Point3};
    pub(crate) type Boxed = [(f64, f64); 3];
    std::thread_local! {
        pub(crate) static MODE: Cell<u8> = const { Cell::new(0) };
        pub(crate) static SEEN: RefCell<Vec<(Option<Boxed>, Boxed)>> = const { RefCell::new(Vec::new()) };
    }
    fn boxed<T: Decide>(p: Point3<T>) -> Boxed {
        [p.x, p.y, p.z].map(|x| {
            x.structure_ends().map(geom_core::Ends::pair).unwrap_or((f64::NAN, f64::NAN))
        })
    }
    pub(crate) fn saw<T: Decide>(own: &Result<(T, Point3<T>), Indeterminate>, found: Point3<T>) {
        let own = own.as_ref().ok().map(|(_, p)| boxed(*p));
        SEEN.with_borrow_mut(|s| s.push((own, boxed(found))));
    }
}
