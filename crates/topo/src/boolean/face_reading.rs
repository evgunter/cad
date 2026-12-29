//! **The face reading** (C5's curve × face clause; GERM U4 §2.3): the
//! crossing reading `curve_face::cross` answers for a span against a
//! face's carrier, read through the face's trim, once, for both of the
//! sweep's lanes, a plane face's and a curved face's ([`place_meeting`]).
//!
//! - **A found meeting** strictly inside the span is placed in the trim:
//!   on a plane by the planar door (`contain::contfp_decided`, its
//!   refusals carried typed with the face), and on a curved face by
//!   `reduce::place_crossing` (a cone's far nappe told off first, then
//!   `contain::placement_on_carrier`).
//! - **A meeting the end rule gives an end of the span**
//!   (`geom_brep::curve_pair::Span::place_root`), by its chord or its run,
//!   is that end's, and the vertex rows read it. No meeting is made at its
//!   root. A run is read against the boundary first: where the span meets a
//!   member of the face's boundary on it, apart from the end, it meets that
//!   member there ([`on_the_stretch`]).
//! - **A window** holds no point of the face when none of its meetings
//!   with the carrier can be: they are localized into clusters, each read
//!   by its ball, or where the face's boundary reaches the ball by the
//!   stretch reading ([`window_off_face`], the off-face reading's one
//!   localization, `carrier_touch::off_face`). A window any cluster of
//!   which the face may hold, or that does not localize, refuses the
//!   reading, naming the window and its why. A carrier with no distance
//!   and foot (a cone, a spline) refuses every window.
//! - **A window whose why is a fault** fails loud
//!   ([`BooleanError::ClassificationInvariant`]) and is never set aside.
//! - **A touch** is one meeting, its in-band arc: read as a window, and
//!   off the face it is no meeting here. On the face it is the lane's
//!   touch treatment. A touch at an end
//!   of the span is the end vertex's at its point, but its arc's stretch
//!   inside the span is the span's: that stretch is read as an inside
//!   touch's arc is, and only then is the meeting the vertex's. A touch the
//!   face may hold carries its point to the lane's touch treatment: on a
//!   plane it is split there (the graze net), on a curved face it is the
//!   typed frontier.
//!
//! ρ is the carrier's reach, the distance from it to its medial axis: a
//! sphere's or a cylinder's radius, a ring torus's `min(r, R − r)`, and no
//! bound on a plane. A ball about a point of the carrier with radius below
//! ρ meets the carrier in one disc. With no vertex or edge of the face
//! inside the ball, the face holds all of that disc or none of it, and the
//! foot, placed `Out` of the face by its door
//! ([`crate::contain::curved_face_placement`]), says none. Every edge is
//! decided clear by a lower bound on its distance from the foot
//! ([`edge_clear_of_ball`]).

use geom_brep::curve_face::carrier_distance::Between;
use geom_brep::curve_face::{
    CrossRefusal, CrossWhy, Crossings, Meeting, MeetingKind, OnSpan, Place, Pose, StoreRefusal,
    Stored, StoresCrossing, Undecided,
};
use geom_brep::curve_pair::{Span, SpanEnd};
use geom_core::interval::certified_hi;
use geom_core::k_stats::{SearchSite, mark_search, screen_candidate};
use geom_core::ladder::{climb_any_found, climb_every};
use geom_core::{Band, Bounds, Decide, Indeterminate, Margin, Point3, Real, Sign};

pub(super) use geom_brep::curve_face::carrier_distance::{MedialDistance, foot, reach, reach_over};

use super::BooleanError;
use super::TrimUnread;
use super::carrier_touch::{edge_clear_of_ball, gap_clears};
use super::stretch_reading::before;
use crate::body::Body;
use crate::contain::{ContainError, CurvedPlacement, FaceContainment};
use crate::entity::{EdgeKey, FaceKey};
use crate::live::BoundaryMember;
use crate::validate::decide;
use geom_brep::curve_face::BoundaryRefusal;

geom_core::decisions! {
    /// Whether a face's carrier holds one disc of a ball about a point of it.
    pub enum FaceReadingRead {
        /// Every member of a face's boundary is clear of a ball, asked of
        /// them together.
        BallClear,
        /// The ball's radius is within the carrier's reach.
        BallInReach,
        /// A span is past the band's zero from the surface by the time it
        /// stands the band's escalation from its end.
        EndLeft,
        /// The face may hold some crossing of an edge with its surface,
        /// asked of all of them together: of each stretch that nothing
        /// placed on the surface or off it, and on a curved face of each
        /// crossing that was placed as well (`super::reduce`,
        /// `wall_crossing`).
        WindowHeld,
    }
}

/// **What the face reading made of `cross`'s answer** ([`face_crossings`]).
pub(super) enum FaceCrossings<T: Real> {
    /// The pose's `Lies`: the span lies on the carrier.
    Lies,
    /// The pose's `Apart`: the span meets the carrier nowhere.
    Apart,
    /// Every window read off the face: the meetings in order, each
    /// placed, up to and including the first the face holds or that no
    /// placement reads. `windowed` says some window was read off.
    Met {
        /// The meetings.
        meetings: Vec<FaceMeeting<T>>,
        /// Whether some window was read off the face.
        windowed: bool,
    },
    /// A window the face may hold: the reading refuses it, by its why,
    /// on the value channel (a joined end's run is there).
    Refused(Undecided<T::Value, CrossWhy>),
    /// A crossing whose side of the face's trim is unresolved.
    BesideTrim(TrimWhy),
    /// A crossing the reading reached and placed, which the storing door
    /// did not store ([`Store`]).
    Unstored(StoreRefusal),
}

/// **One meeting of the span with the carrier, read against the face.**
pub(super) enum FaceMeeting<T: Real> {
    /// At an end of the span: the end vertex's.
    End,
    /// A crossing strictly inside the span, at `t` and `p`, placed.
    Inside {
        /// Its parameter.
        t: T,
        /// Its point.
        p: Point3<T>,
        /// Where it stands against the face.
        placed: super::reduce::Placed,
    },
    /// A touch whose in-band arc's ball the face may hold: at its
    /// parameter and point where it is strictly inside the span, `None`
    /// at an end of it.
    TouchOnFace(Option<(T, Point3<T>)>),
}

/// **The door a crossing the face reading places is stored through**
/// ([`face_crossings`]'s `store`): a solved place as it is, a proposed
/// one through the storing door
/// ([`geom_brep::curve_face::StoresCrossing`]). The reading stores a
/// crossing where it places it, and only those it reaches: a crossing past
/// the first the face holds, or one a window's reading never reaches, is
/// never stored, so its refusal refuses nothing.
pub(super) type Store<'a, T> =
    &'a dyn Fn(&Place<T>) -> Result<geom_brep::curve_face::Stored<T>, StoreRefusal>;

/// **The face reading of `cross`'s answer for `span` against `face`**
/// (module docs), each meeting strictly inside the span stored by `store`
/// where the reading places it ([`Store`]).
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for a window whose why is a
/// fault; a placement's or a ball's escalation; a stale face.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the crossing layer's touch reading,
// carrying the bound to call Walk and the edge prune
pub(super) fn face_crossings<T: geom_brep::ScalarLanes + StoresCrossing + Bounds>(
    (y, face_is): (&Body<T>, super::Operand),
    face: FaceKey,
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    answer: Result<Crossings<T>, CrossRefusal<T>>,
    store: Store<'_, T>,
    band: Band,
) -> Result<FaceCrossings<T>, BooleanError> {
    let (pose, mut meetings, windows) = match answer {
        Ok(Crossings {
            pose: Pose::Lies(_),
            ..
        }) => return Ok(FaceCrossings::Lies),
        Ok(Crossings {
            pose: Pose::Apart, ..
        }) => return Ok(FaceCrossings::Apart),
        Ok(Crossings { pose, meetings }) => (Some(pose), meetings, Vec::new()),
        Err(refusal) => (None, refusal.found, refusal.windows),
    };
    // A fault is never set aside, whichever window holds it.
    if let Some(what) = windows.iter().find_map(|w| w.why.fault()) {
        return Err(BooleanError::ClassificationInvariant { what });
    }
    let carrier = span.carrier();
    // The first window the face may hold refuses. Asked only where there is
    // one, so that this reading's record of a span with a window is never
    // that of a span with none (`windowed`, below). `wall_crossing` leaves one
    // record for both, to callers that go on alike from both.
    if !windows.is_empty() {
        let read = |w: &Undecided<T, CrossWhy>| {
            window_off_face(y, face, surface, span, w.window, band).map(|off| !off)
        };
        if let Some(w) = first_held(windows.iter().copied(), read)? {
            return Ok(FaceCrossings::Refused(Undecided {
                window: (w.window.0.without_tangent(), w.window.1.without_tangent()),
                why: w.why,
            }));
        }
    }
    // The pose's singular point: `cross` answers the meetings other than the
    // apex, which the span crosses too where it holds it.
    if let Some(Pose::Through(apex)) = pose {
        // A root of the carrier on this surface, placed as `cross` places
        // every root: by the span's end rule, its run read on the surface.
        // A run that joins it to an end is carried as one, so the trim's
        // guard below reads it like any other.
        use geom_brep::curve_pair::{RootGap, RootPlace, RootUnplaced};
        let on = |_, run| {
            geom_brep::curve_face::carrier_distance::run_reading(surface, carrier, run, band)
        };
        let (t0, t1) = span.params();
        let refused = |(lo, hi): (T, T), gap| {
            let door = geom_brep::curve_face::route(carrier.kind(), surface.kind()).door;
            Ok(FaceCrossings::Refused(Undecided {
                window: (lo.without_tangent(), hi.without_tangent()),
                why: CrossWhy::unplaced(door, gap),
            }))
        };
        let on_span: Vec<_> = match span.place_root(apex.at, on, band) {
            Ok(RootPlace::Inside) => vec![OnSpan::Inside],
            Ok(RootPlace::End(end)) => vec![OnSpan::End(end)],
            Ok(RootPlace::Joined(joins)) => joins
                .ends()
                .map(|(end, run)| OnSpan::Joined {
                    end,
                    run: (run.run.0.without_tangent(), run.run.1.without_tangent()),
                    several: false,
                })
                .collect(),
            Ok(RootPlace::Past) => Vec::new(),
            // The apex's place turns on a run read neither on nor off:
            // a window over the run, as `cross` refuses such a root.
            Err(RootUnplaced::Run(gap, run)) => return refused(run, gap),
            // Its chord to an end in the gap beside that end's own point
            // there: the end's refusal.
            Err(RootUnplaced::Band(gap @ RootGap::End(..))) => {
                return refused((apex.at, apex.at), Some(gap));
            }
            Err(RootUnplaced::Band(gap @ RootGap::Root(_))) => {
                return Err(super::refusal_routes::AskedReading::held(
                    super::refusal_routes::AskedReading::of_apex_root(&gap),
                ));
            }
        };
        // In span order among the others, as `cross` answers them.
        for on_span in on_span {
            let apex = Meeting {
                place: Place::Solved {
                    t: apex.at,
                    point: carrier.eval(apex.at),
                },
                on_span,
                kind: MeetingKind::Cross,
                chart: None,
            };
            // Whether the meeting at `b` comes after the one at `a` along
            // the span from its start: an end before or after every inside
            // meeting, two inside ones by their parameters in the span's
            // direction.
            // Two inside meetings are ordered by a decision on their places
            // ([`Place::decide`]), which stores neither. Under a `Through`
            // pose the conic's door answers in closed form, so each
            // meeting beside the apex is solved and its parameter is the
            // one every reader has. The apex is this reading's own: the
            // table's placement never saw it.
            let after = |a: &Meeting<T>, b: &Meeting<T>| -> bool {
                use geom_brep::curve_pair::SpanEnd::{Start, Stop};
                let descending = certified_hi(t1) < certified_hi(t0);
                match (a.on_span, b.on_span) {
                    (OnSpan::Inside, OnSpan::Inside) => a.place.decide(|ta, _| {
                        b.place.decide(|tb, _| {
                            if descending {
                                certified_hi(tb) < certified_hi(ta)
                            } else {
                                certified_hi(ta) < certified_hi(tb)
                            }
                        })
                    }),
                    // A meeting at an end, by its chord or its run.
                    (a, b) => match (a.end(), b.end()) {
                        (_, Some(Start)) | (Some(Stop), _) => false,
                        (Some(Start), _) | (_, Some(Stop)) => true,
                        (None, None) => unreachable!("two inside meetings are read above"),
                    },
                }
            };
            let mut at = meetings.len();
            for (k, m) in meetings.iter().enumerate() {
                if after(&apex, m) {
                    at = k;
                    break;
                }
            }
            meetings.insert(at, apex);
        }
    }
    let nappe = super::reduce::cone_nappe(y, face, surface, band)?;
    let windowed = !windows.is_empty();
    let mut out = Vec::with_capacity(meetings.len());
    for m in meetings {
        // The boundary before the end rule (C5): the stretch that an end is on
        // the surface by is read against it before the end has the meeting.
        if let Some(end) = m.on_span.end() {
            // question-mark: which — an end's stretch against the boundary: which meeting the
            // face holds first is the event.
            let run = match m.on_span {
                OnSpan::Joined { run, several, .. } => {
                    // Of several roots the place is none, and no way ends at it.
                    let root = (!several).then(|| m.place.stored(span, surface, band));
                    let root = root.and_then(Result::ok).map(|root| root.at());
                    Some(ToRoot { run, root })
                }
                OnSpan::End(_) | OnSpan::Inside => None,
            };
            match past_an_end(y, (face_is, face), surface, span, (end, run), band)? {
                OnTheTrim::At(t, p, placed) => {
                    out.push(FaceMeeting::Inside { t, p, placed });
                    break;
                }
                OnTheTrim::Unstored(why) => return Ok(FaceCrossings::Unstored(why)),
                OnTheTrim::Unread(why) => return Ok(FaceCrossings::BesideTrim(why)),
                OnTheTrim::Apart => {}
            }
        }
        match (m.on_span, m.kind) {
            (OnSpan::End(_) | OnSpan::Joined { .. }, MeetingKind::Cross) => {
                out.push(FaceMeeting::End)
            }
            // The arc's stretch inside the span is the span's: the end's
            // point is the vertex's only once that stretch is off the face.
            (OnSpan::End(_) | OnSpan::Joined { .. }, MeetingKind::Touch { arc }) => {
                // `arc` is ascending: the pose builds it as
                // `(at − half, at + half)`, `half` a nonnegative reach
                // (`geom_brep::curve_face::pose`'s `Touch`), so the clamp
                // below is the arc's part inside the span.
                debug_assert!(
                    certified_hi(arc.0).partial_cmp(&certified_hi(arc.1))
                        != Some(core::cmp::Ordering::Greater),
                    "a touch's arc is ascending: {arc:?}"
                );
                let (a, b) = span.params();
                let inside = (arc.0.max(a.min(b)), arc.1.min(a.max(b)));
                // question-mark: which — a touch's arc inside the span: which meeting the face
                // holds first is the event.
                // One that does not certify is not certified empty.
                if matches!(
                    certified_hi(inside.0).partial_cmp(&certified_hi(inside.1)),
                    None | Some(core::cmp::Ordering::Less)
                ) && !window_off_face(y, face, surface, span, inside, band)?
                {
                    out.push(FaceMeeting::TouchOnFace(None));
                    break;
                }
                out.push(FaceMeeting::End);
            }
            (OnSpan::Inside, MeetingKind::Touch { arc }) => {
                // question-mark: which — an end-touch's arc's stretch inside the span: which
                // meeting the face holds first is the event.
                if !window_off_face(y, face, surface, span, arc, band)? {
                    match store(&m.place) {
                        // A touch is the pose's closed form: it has no
                        // other candidate.
                        Ok(at) => {
                            let (t, p, _) = at.into_parts();
                            out.push(FaceMeeting::TouchOnFace(Some((t, p))));
                        }
                        Err(why) => return Ok(FaceCrossings::Unstored(why)),
                    }
                    break;
                }
            }
            (OnSpan::Inside, MeetingKind::Cross) => {
                let stored = match store(&m.place) {
                    Ok(at) => at,
                    Err(why) => return Ok(FaceCrossings::Unstored(why)),
                };
                // question-mark: which — a crossing's side of the trim: which meeting the face
                // holds first is the event.
                let read = trim_side(y, (face_is, face), surface, span, (stored, nappe), band)?;
                let (t, p, placed) = match read {
                    TrimSide::Placed(t, p, placed) => (t, p, placed),
                    TrimSide::Unresolved(why) => return Ok(FaceCrossings::BesideTrim(why)),
                    TrimSide::Unstored(why) => return Ok(FaceCrossings::Unstored(why)),
                };
                let decisive = matches!(
                    placed,
                    super::reduce::Placed::At(..)
                        | super::reduce::Placed::Unplaced
                        | super::reduce::Placed::NappeGap(_)
                );
                out.push(FaceMeeting::Inside { t, p, placed });
                if decisive {
                    break;
                }
            }
        }
    }
    Ok(FaceCrossings::Met {
        meetings: out,
        windowed,
    })
}

/// **A crossing read against a face's trim** ([`trim_side`]).
enum TrimSide<T: Real> {
    /// Its parameter, its point, and where that stands: the crossing's own,
    /// or the boundary meeting it is one with.
    Placed(T, Point3<T>, super::reduce::Placed),
    /// Neither one with a boundary member nor shown apart from every one.
    Unresolved(TrimWhy),
    /// One with a member, at a parameter this scalar does not store
    /// ([`geom_brep::curve_face::stored_beside`]).
    Unstored(StoreRefusal),
}

/// Why a crossing's side of a face's trim is unresolved ([`trim_side`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum TrimWhy {
    /// A reading in the band's gap.
    InBand(Indeterminate),
    /// This end of the span stands in the band's gap of the boundary, and no
    /// member is read against the run that joins a root to it until that is
    /// decided.
    End(SpanEnd, Indeterminate),
    /// Anything else.
    Unread(TrimUnread),
}

/// **The side of `face`'s trim a crossing strictly inside `span` stands
/// on**, asked of the span against the boundary (`geom-core`'s README,
/// DL5.2), in this order:
///
/// 1. **The crossing's point reads on a boundary member**: that is the
///    meeting. The point is the span's, so the span is within the band of
///    the member there.
/// 2. **The span meets a member without leaving the surface on the way
///    from the crossing** ([`on_the_trim`]): the crossing and the member are
///    one meeting, at the point found there.
/// 3. **The span is shown to meet none so**: the crossing's own point is
///    every candidate's side.
/// 4. **Otherwise** it is unresolved.
///
/// A point off the face's own nappe, or one the containment door cannot
/// read, keeps that answer.
///
/// # Errors
///
/// The placement's, where the span shows the crossing apart or cannot be
/// read; [`on_the_trim`]'s.
// bounds: driver — the trim side's seam: `Bounds` for the boundary prune
// ([`edge_clear_of_ball`]) and for where an unread member's window stands
fn trim_side<T: geom_brep::ScalarLanes + StoresCrossing + Bounds>(
    y: &Body<T>,
    (face_is, face): (super::Operand, FaceKey),
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    (stored, nappe): (Stored<T>, Option<super::reduce::ConeNappe<T>>),
    band: Band,
) -> Result<TrimSide<T>, BooleanError> {
    use super::reduce::Placed;
    // The other candidates are not read: 1 is the span's own point, and 2
    // and 3 rest on the span about the crossing, which holds them all.
    let (t, p, _) = stored.into_parts();
    let own = place_meeting(y, face_is, face, surface, p, nappe, band);
    match own {
        Err(e) if e.refusal().is_err() => return Err(e),
        Ok(
            placed @ (Placed::OffNappe
            | Placed::Unplaced
            | Placed::NappeGap(_)
            | Placed::At(FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_), _)),
        ) => return Ok(TrimSide::Placed(t, p, placed)),
        _ => {}
    }
    match on_the_trim(y, (face_is, face), surface, span, &stored, band)? {
        OnTheTrim::At(t, p, placed) => Ok(TrimSide::Placed(t, p, placed)),
        OnTheTrim::Unstored(why) => Ok(TrimSide::Unstored(why)),
        // The placement's own refusal names the member it read in band.
        OnTheTrim::Unread(why) => own.map(|_| TrimSide::Unresolved(why)),
        OnTheTrim::Apart => own.map(|placed| TrimSide::Placed(t, p, placed)),
    }
}

/// **Where a crossing's span meets a face's trim, on the crossing's own
/// stretch** ([`on_the_trim`]).
enum OnTheTrim<T: Real> {
    /// At this one place: its parameter, its point, and the member there.
    At(T, Point3<T>, super::reduce::Placed),
    /// At one whose parameter this scalar does not store
    /// ([`geom_brep::curve_face::stored_beside`]).
    Unstored(StoreRefusal),
    /// At none.
    Apart,
    /// The span does not say.
    Unread(TrimWhy),
}

/// The run that joins an end to a root of its meeting ([`OnSpan::Joined`]).
#[derive(Clone, Copy)]
struct ToRoot<T: Real> {
    /// From the end to the farthest root, on the value channel.
    run: (T::Value, T::Value),
    /// The root, where the run joins one and this scalar stores it.
    root: Option<T>,
}

/// **[`on_the_stretch`] of `end`**, and of the span's other end too where the
/// span is closed: its two ends are one point, and a meeting there is listed at
/// one of them.
///
/// A surface with no distance here (a spline) has no stretch to read, and an
/// end there is given a root by its chord alone.
///
/// # Errors
///
/// [`on_the_stretch`]'s.
// bounds: driver — the trim side's seam: `Bounds` for the boundary prune
// ([`edge_clear_of_ball`]) and for where an unread member's window stands
fn past_an_end<T: geom_brep::ScalarLanes + StoresCrossing + Bounds>(
    y: &Body<T>,
    (face_is, face): (super::Operand, FaceKey),
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    (end, run): (SpanEnd, Option<ToRoot<T>>),
    band: Band,
) -> Result<OnTheTrim<T>, BooleanError> {
    let from = |end| Stored::at_end(span, end);
    let point = |end| span.carrier().eval(from(end).at());
    if foot(surface, point(end)).is_none() {
        return Ok(OnTheTrim::Apart);
    }
    let other = match end {
        SpanEnd::Start => SpanEnd::Stop,
        SpanEnd::Stop => SpanEnd::Start,
    };
    let closed = !gap_clears((point(end) - point(other)).norm(), T::zero(), band);
    // A run is the listed end's, and its twin's meeting is the root itself.
    let ends = [Some((end, run)), closed.then_some((other, None))];
    for end in ends.into_iter().flatten() {
        // question-mark: which — the end the span was listed at, then its twin: the one point's
        // stretches, either of which may hold the event.
        let read = on_the_stretch(y, (face_is, face), surface, span, end, band)?;
        if !matches!(read, OnTheTrim::Apart) {
            return Ok(read);
        }
    }
    Ok(OnTheTrim::Apart)
}

/// **Whether `span` is proved past the band's zero from `surface` by the
/// time it stands the band's escalation from its end `from`**, the nearest a
/// point decided apart from the end stands: the end's stretch then holds no
/// such point, and no member of a boundary is met on it. So for every end
/// that the span leaves the surface from at more than a shallow angle, and no
/// member is asked. Where it is not proved so, the stretch is read, and what was
/// not proved is superseded by its answer ([`decided_past`]).
///
/// The distance along the span is metred at the end's own speed; a span with
/// none there is read.
fn leaves_at_the_end<T: Decide>(
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    from: &Stored<T>,
    band: Band,
) -> bool {
    let (t0, t1) = geom_brep::curve_face::ascending(span.params());
    let step = band.escalate_width().at::<T>() / span.carrier().deriv(from.at()).norm();
    if !step.is_bounded() {
        return false;
    }
    // One of the two is past the span, and is held to the end itself.
    [from.at() - step, from.at() + step].into_iter().any(|s| {
        let at = span.carrier().eval(s.max(t0).min(t1));
        foot(surface, at)
            .is_some_and(|near| past_the_zero(near.least.abs(), band) == Ok(Sign::Positive))
    })
}

/// How a distance `off` a surface stands to the band's zero, read exactly.
fn past_the_zero<T: Decide>(off: T, band: Band) -> Result<Sign, Indeterminate> {
    let past = Margin::of(off - band.zero_width().at::<T>());
    geom_core::k_stats::prove(FaceReadingRead::EndLeft, past)
        .map_err(geom_core::decision::Escalation::erased)
}

/// **The nearest place to `end` where `span` meets `face`'s boundary on the
/// stretch by which that end is on the surface, apart from the end** (C5's
/// crossing-side clause): the span meets that member there, and is split
/// there. The rest of the stretch is the pieces', each read again with an end
/// at the split.
///
/// It is read from the end, whose place the body has, and not from a root of
/// the carrier: where on the stretch the root stands changes nothing, and a
/// searched root is never stored. The end has the meeting wherever the span
/// meets the boundary, so each place on the stretch is a meeting of its own,
/// where a crossing strictly inside the span is one meeting with at most one
/// ([`on_the_trim`]). Past the root, one with a member that the end is on too is
/// the end's, unless the span leaves that member between
/// ([`Beside::is_the_ends`]).
///
/// The places are gathered as a crossing's are ([`Beside`]). A member that the
/// pass leaves open is read by whether the span misses it
/// ([`Beside::unread_past_misses`]) or where it comes closest
/// ([`Beside::search`]), and then over the way to the nearest place alone
/// ([`Beside::unread_to`]): what it does farther on is no part of this answer.
/// The member that the place is on, or the end, is read clear of them
/// ([`Beside::misses`]). The cell the place is on is asked last, of the nearest
/// alone.
///
/// What would leave a piece read against no member is not an answer: a member
/// still not read, places in no decided order from the end, one in the band's
/// gap of the nearest, and one that the span is not shown to stay on the surface
/// to, unless it is decided farther than the nearest. As far as the root that
/// `run` joins to the end it refuses, since the end has that root only where no
/// boundary parts the two. **Past the root it leaves the end its meeting**,
/// which the end has whatever stands there: a boundary that runs beside the span
/// from the end on, as a rim beside a chord near its tangent, is often not read,
/// and is no reason to refuse the vertex that is there.
///
/// # Errors
///
/// [`Beside`]'s, and a place's cell in band as far as the root.
// bounds: driver — the trim side's seam: `Bounds` for the boundary prune
// ([`edge_clear_of_ball`]) and for where an unread member's window stands
fn on_the_stretch<T: geom_brep::ScalarLanes + StoresCrossing + Bounds>(
    y: &Body<T>,
    (face_is, face): (super::Operand, FaceKey),
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    (end, run): (SpanEnd, Option<ToRoot<T>>),
    band: Band,
) -> Result<OnTheTrim<T>, BooleanError> {
    let from = Stored::at_end(span, end);
    let from_end = |s: T| (s - from.at()).abs();
    // Whether a parameter is decided apart from the way to the root.
    let carrier = span.carrier();
    let past_root = |s: T| {
        let Some(ToRoot { run: (lo, hi), .. }) = run else {
            return true;
        };
        let (carrier, s) = (carrier.value_view(), s.without_tangent());
        let apart = |to| {
            let gap = (carrier.eval(s) - carrier.eval(to)).norm();
            gap_clears(gap, <T::Value as Real>::zero(), band)
        };
        before(s, lo) && apart(lo) || before(hi, s) && apart(hi)
    };
    decided_past(|| {
        if leaves_at_the_end(surface, span, &from, band) {
            return Ok(OnTheTrim::Apart);
        }
        let stretch = from.part_about(span, surface, band);
        let Some(beside) = Beside::of(y, (face_is, face), surface, (span, &from, stretch), band)?
        else {
            return Ok(OnTheTrim::Apart);
        };
        let mut found = beside.places();
        let (unread, owed) = beside.unread_past_misses(past_root)?;
        // One left open on the whole stretch may be read as far as the root.
        let owed = match (owed, run.and_then(|to| to.root)) {
            (Some(_), Some(root)) => beside.unread_on_the_way(root, (None, None))?,
            (owed, _) => owed,
        };
        let mut searched = Places::none();
        if unread {
            beside.search(&mut searched);
        }
        // A member left open beside the end is the end's to decide.
        let open = |why| {
            let in_gap = beside.in_gap(from.at());
            in_gap.map_or_else(|| boundary_why(why), |diag| TrimWhy::End(end, diag))
        };
        let closest = searched.in_gap;
        found.add(searched, band);
        found
            .places
            .retain(|place| !past_root(place.t) || !beside.is_the_ends(place));
        let nearest = found.places.iter().position(|a| {
            let nearer = |b: &OnMember<T, Option<super::reduce::Placed>>| {
                before(from_end(a.t), from_end(b.t))
            };
            found
                .places
                .iter()
                .all(|b| !a.apart_from(b, band) || nearer(b))
        });
        // Past the root, what is not decided leaves the end its meeting, where
        // every member is read as far as the root.
        let or_the_ends = |s: T, why| {
            if past_root(s) && owed.is_none() {
                OnTheTrim::Apart
            } else {
                OnTheTrim::Unread(why)
            }
        };
        let order = TrimWhy::Unread(TrimUnread::Order);
        if nearest.is_none()
            && let Some(first) = found.places.first()
        {
            let near = found.places.iter().find(|p| !past_root(p.t));
            return Ok(or_the_ends(near.unwrap_or(first).t, order));
        }
        let nearest = nearest.map(|i| found.places.swap_remove(i));
        // Nor is one in the band's gap of the nearest told apart from it, and
        // the piece from there on would start in the gap of its member.
        let in_gap = nearest.iter().find_map(|n| {
            let mut others = found.places.iter();
            others.find_map(|b| n.stands_from(b, band).err())
        });
        if let (Some(diag), Some(n)) = (in_gap, &nearest) {
            return Ok(or_the_ends(n.t, TrimWhy::InBand(diag)));
        }
        // One left out that is decided farther is no part of the answer.
        let farther = |s| {
            nearest
                .as_ref()
                .is_some_and(|n| before(from_end(n.t), from_end(s)))
        };
        if let Some(why) = found.left_out(|s| farther(s) || past_root(s)) {
            return Ok(OnTheTrim::Unread(why));
        }
        let left = found.left_out(farther).is_some();
        let nearest = nearest.filter(|_| !left);
        let Some(place) = nearest else {
            // With no place, a member in the gap where the span comes closest to
            // it is that point's to name.
            return Ok(owed.map_or(OnTheTrim::Apart, |why| {
                OnTheTrim::Unread(match open(why) {
                    end @ TrimWhy::End(..) => end,
                    member => closest.map_or(member, TrimWhy::InBand),
                })
            }));
        };
        let at = place.t;
        let place = match beside.placed(place) {
            Err(e) if e.escalated().is_some() && past_root(at) && owed.is_none() => {
                return Ok(OnTheTrim::Apart);
            }
            place => place?,
        };
        match beside.unread_to(&place)? {
            Some(why) => Ok(or_the_ends(at, open(why))),
            None => beside.stored(place),
        }
    })
}

/// How many points [`Beside::misses`] asks at most towards an end of the way.
/// Where the last is still clear of the edge, more of the way is read than
/// need be, and the answer is the same.
// work-bound: construction — the way is taken up at the last point asked, farther from its end
const WAY_HALVINGS: usize = 40;

/// How many balls [`Beside::clears`] asks at most: enough for a way sixteen
/// times as long as the edge is far. Past them the pair's own pass is asked.
// work-bound: construction — the edge is asked of the pair's own pass instead
const WAY_BALLS: usize = 64;

/// **An end's stretch as `read` reads it**, its undecided readings
/// superseded where it answers: a member not decided clear of it is
/// read against it, and a member's own reading that is left open refuses.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: an end's stretch read to an answer, past members not decided clear of it"
)]
fn decided_past<T: Real>(
    read: impl FnOnce() -> Result<OnTheTrim<T>, BooleanError>,
) -> Result<OnTheTrim<T>, BooleanError> {
    let (read, log) = geom_core::k_stats::detached(read);
    if matches!(read, Ok(OnTheTrim::At(..) | OnTheTrim::Apart)) {
        geom_core::k_stats::splice_superseded(log);
    } else {
        geom_core::k_stats::splice(log);
    }
    read
}

/// A point of a crossing's span on a face's boundary: its parameter, the
/// point, the cell it is placed on, and where a search put it. The cell of a
/// place that is gathered and not yet the answer is `None` until it is asked
/// ([`Beside::placed`]).
struct OnMember<T: Real, P = super::reduce::Placed> {
    t: T,
    p: Point3<T>,
    placed: P,
    /// `None` at a meeting of the boundary pass, which has the tangent of
    /// what it solves (`geom_brep::curve_pair::Meeting`). A search's own
    /// pair ([`Span::beside`]) is a selection: `t` and `p` are read and not
    /// stored, and what is stored comes from here
    /// ([`super::carrier_cross::stored_at`]).
    beside: Option<Closest<T>>,
}

/// A search's closest pair of a crossing's span and a boundary edge.
struct Closest<T: Real> {
    /// The parameter on the span.
    t: T::Value,
    /// The edge.
    edge: EdgeKey,
    /// The parameter on it.
    u: T::Value,
}

impl<T: Decide, P> OnMember<T, P> {
    /// Whether the two places are decided apart.
    fn apart_from(&self, other: &Self, band: Band) -> bool {
        self.stands_from(other, band) == Ok(Sign::Positive)
    }

    /// How the two places stand: apart, or one place, or in band.
    fn stands_from(&self, other: &Self, band: Band) -> Result<Sign, Indeterminate> {
        super::carrier_touch::gap_reads((self.p - other.p).norm(), T::zero(), band)
    }
}

/// **The boundary member of `face` the crossing `stored` is one meeting
/// with** (`geom-core`'s README, DL5.2): one the span comes within the band
/// of, at a point of the crossing's own stretch, which is the part of the
/// span about it nowhere decided off the surface
/// ([`geom_brep::curve_face::Stored::until`]). A member the span meets past
/// that stretch is another crossing's.
///
/// The span is read over a part that holds every such point
/// ([`geom_brep::curve_face::Stored::part_about`]), so that few of another
/// crossing's members are asked.
///
/// One answer is read off the places gathered ([`Beside`]):
///
/// - two places decided apart cannot both be the crossing, nor can a place
///   whose stretch is undecided be left out: the span does not say;
/// - one place is the meeting, **whatever another member reads in the
///   band's gap**. The crossing is one meeting with the member the span
///   comes within the band of; the span is split there, and its fragments
///   are read against the boundary again, so the other member is theirs;
/// - with no place, a member the pass could not read, on a stretch not
///   shown to be another crossing's, leaves the span saying nothing, and
///   otherwise the crossing is apart from every member.
///
/// # Errors
///
/// [`Beside`]'s.
// bounds: driver — the trim side's seam: `Bounds` for the boundary prune
// ([`edge_clear_of_ball`]) and for where an unread member's window stands
fn on_the_trim<T: geom_brep::ScalarLanes + StoresCrossing + Bounds>(
    y: &Body<T>,
    (face_is, face): (super::Operand, FaceKey),
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    stored: &Stored<T>,
    band: Band,
) -> Result<OnTheTrim<T>, BooleanError> {
    let part = stored.part_about(span, surface, band);
    let Some(beside) = Beside::of(y, (face_is, face), surface, (span, stored, part), band)? else {
        return Ok(OnTheTrim::Apart);
    };
    let none = |_| false;
    let mut found = beside.places();
    let unread = beside.unread(none);
    if unread.is_some() {
        beside.search(&mut found);
    }
    // Every one of them is the crossing's place, or the span does not say
    // which is, so each is asked for its cell.
    let left_out = found.left_out(none);
    let places = found.places.into_iter().map(|p| beside.placed(p));
    let places = places.collect::<Result<Vec<OnMember<T>>, _>>()?;
    let apart = |(i, a): (usize, &OnMember<T>)| places[..i].iter().any(|b| a.apart_from(b, band));
    if places.iter().enumerate().any(apart) {
        return Ok(OnTheTrim::Unread(TrimWhy::Unread(TrimUnread::TwoPlaces)));
    }
    if let Some(why) = left_out {
        return Ok(OnTheTrim::Unread(why));
    }
    match places.into_iter().next() {
        Some(place) => beside.stored(place),
        None => Ok(unread.map_or(OnTheTrim::Apart, |why| OnTheTrim::Unread(boundary_why(why)))),
    }
}

/// **A part of a span beside a face's boundary**, about a meeting of the span
/// with the face's surface: the places on the meeting's own stretch where the
/// span meets the boundary.
///
/// They are the boundary pass's meetings ([`Self::places`]) and, where the
/// pass could not read a member, the span's closest to each edge, where the
/// edge's own closest point there is not decided apart from it
/// ([`Self::search`]). Each is asked the same two questions: is it on the
/// stretch, and which member holds it.
///
/// A meeting at an end of the span is not in the list: the end has it.
///
/// The list needs no entry for an edge the span runs along
/// (`curve_pair::Meetings::shared`). The two are then within the zero of
/// each other wherever they lie beside each other, so the crossing's
/// point is on the edge, where [`trim_side`] has already answered, or past
/// an end of the edge, whose vertex the span meets on the way.
///
/// # Errors
///
/// A kernel fault of the pass, before any meeting is read; the containment
/// door's at a meeting of the pass;
/// [`super::reduce::disagree`] where the pass puts a point on a member and
/// the containment door puts it on none.
struct Beside<'a, T: Real> {
    y: &'a Body<T>,
    face_is: super::Operand,
    face: FaceKey,
    surface: &'a geom::Surface<T>,
    span: &'a Span<'a, T>,
    /// The meeting.
    from: &'a Stored<T>,
    part: Span<'a, T>,
    boundary: crate::face_boundary::FaceBoundary<'a, T>,
    located: geom_brep::curve_face::Located<T>,
    band: Band,
}

/// The places [`Beside`] gathers.
struct Places<T: Real> {
    places: Vec<OnMember<T, Option<super::reduce::Placed>>>,
    /// Where the span meets the boundary and is not shown to stay on the
    /// surface to there, each with why.
    left_out: Vec<(T, Option<Indeterminate>)>,
    /// The first closest point of a search that stands in the band's gap of
    /// the boundary, by its reading.
    in_gap: Option<Indeterminate>,
}

impl<T: Decide> Places<T> {
    const fn none() -> Self {
        Self {
            places: Vec::new(),
            left_out: Vec::new(),
            in_gap: None,
        }
    }

    /// Adds another reading's places, but one that is not decided apart from
    /// a place here is that place.
    fn add(&mut self, more: Self, band: Band) {
        for place in more.places {
            if self.places.iter().all(|had| place.apart_from(had, band)) {
                self.places.push(place);
            }
        }
        self.left_out.extend(more.left_out);
    }

    /// Why the span does not say, where a place is left out that is not
    /// `aside`.
    fn left_out(&self, aside: impl Fn(T) -> bool) -> Option<TrimWhy> {
        let left = self.left_out.iter().find(|&&(s, _)| !aside(s))?;
        Some(
            left.1
                .map_or(TrimWhy::Unread(TrimUnread::Stretch), TrimWhy::InBand),
        )
    }
}

// bounds: driver — the trim side's seam: `Bounds` for the boundary prune
// ([`edge_clear_of_ball`]) and for where an unread member's window stands
impl<'a, T: geom_brep::ScalarLanes + StoresCrossing + Bounds> Beside<'a, T> {
    /// The boundary pass over `part` of `span`; `None` where it comes near no
    /// member.
    fn of(
        y: &'a Body<T>,
        (face_is, face): (super::Operand, FaceKey),
        surface: &'a geom::Surface<T>,
        (span, from, part): (&'a Span<'a, T>, &'a Stored<T>, (T, T)),
        band: Band,
    ) -> Result<Option<Self>, BooleanError> {
        let part = Span::new(span.carrier(), part);
        let Some(boundary) = boundary_near(y, face, &part, band)? else {
            return Ok(None);
        };
        let located = located(&boundary, &part, band)?;
        Ok(Some(Self {
            y,
            face_is,
            face,
            surface,
            span,
            from,
            part,
            boundary,
            located,
            band,
        }))
    }

    /// Whether the span stays on the surface from the meeting to `s`.
    fn until(&self, s: T) -> Between {
        self.from.until(self.span, self.surface, s, self.band)
    }

    /// The member a point of the span reads on. The point stands beside the
    /// meeting and may be off the face's carrier, by as much as the band's
    /// zero, so it is asked of the boundary alone, on a plane as on any other
    /// carrier. A crossing's own point is on the carrier, and
    /// [`place_meeting`] asks it of the whole face, on a plane by the planar
    /// door.
    fn on_member(&self, p: Point3<T>) -> Result<Option<super::reduce::Placed>, BooleanError> {
        crate::contain::curved_boundary_containment(self.y, self.face, p, self.band)
            .map(|on| on.map(|(at, margin)| super::reduce::Placed::At(at, Some(margin))))
            .map_err(|e| super::reduce::esc(e, self.face_is, self.face))
    }

    /// The reading of the span's point at `s` against the boundary, where it
    /// is in the band's gap.
    fn in_gap(&self, s: T) -> Option<Indeterminate> {
        let p = self.span.carrier().eval(s);
        match crate::contain::curved_boundary_containment(self.y, self.face, p, self.band) {
            Err(ContainError::Escalated { diag, .. }) => Some(diag),
            _ => None,
        }
    }

    /// The pass's meetings on the stretch.
    fn places(&self) -> Places<T> {
        let mut found = Places::none();
        for m in self.located.meetings() {
            let geom_brep::curve_pair::Hit::On { t, .. } = m.on_span else {
                continue;
            };
            match self.until(t) {
                Between::Leaves => {}
                Between::Undecided(diag) => found.left_out.push((t, diag)),
                Between::Stays => found.places.push(OnMember {
                    t,
                    p: self.span.carrier().eval(t),
                    placed: None,
                    beside: None,
                }),
            }
        }
        found
    }

    /// `place` with the cell of the boundary it is on.
    fn placed(
        &self,
        place: OnMember<T, Option<super::reduce::Placed>>,
    ) -> Result<OnMember<T>, BooleanError> {
        let placed = match place.placed {
            Some(placed) => placed,
            None => self
                .on_member(place.p)?
                .ok_or_else(super::reduce::disagree)?,
        };
        Ok(OnMember {
            t: place.t,
            p: place.p,
            placed,
            beside: place.beside,
        })
    }

    /// **Whether a place is the end's own meeting with the member there**: the
    /// end is on that edge too, and at none of three points between is the span
    /// shown clear of it. A corner on a rim stands a rounding off it, and an edge
    /// that leaves near the rim's tangent crosses it again beside the corner,
    /// having never left it. Where the span is shown clear between, as a chord of
    /// a rim is, the place is a meeting of its own.
    fn is_the_ends(&self, place: &OnMember<T, Option<super::reduce::Placed>>) -> bool {
        use super::reduce::Placed;
        let read;
        let placed = match &place.placed {
            Some(placed) => placed,
            None => match self.on_member(place.p) {
                Ok(Some(placed)) => {
                    read = placed;
                    &read
                }
                _ => return false,
            },
        };
        let Placed::At(FaceContainment::OnEdge(on), _) = placed else {
            return false;
        };
        let Some(edge) = self.boundary.edges.iter().find(|edge| edge.key == *on) else {
            return false;
        };
        let (from, carrier) = (self.from.at(), self.span.carrier());
        let contact = |s: T| edge.contact(carrier.eval(s), self.band);
        let mid = geom::mid_param(from, place.t);
        let between = [
            mid,
            geom::mid_param(from, mid),
            geom::mid_param(mid, place.t),
        ];
        contact(from) == Some(true) && between.into_iter().all(|s| contact(s) != Some(false))
    }

    /// Why a member is not read, unless the span leaves the surface, or is
    /// `past`, before it can come near it.
    fn unread(&self, past: impl Fn(T) -> bool) -> Option<BoundaryRefusal> {
        self.unread_of(&self.located, past)
    }

    /// [`Self::unread`] of what `located` read.
    fn unread_of(
        &self,
        located: &geom_brep::curve_face::Located<T>,
        past: impl Fn(T) -> bool,
    ) -> Option<BoundaryRefusal> {
        let near = |(lo, hi): (T, T)| self.from.at().max(lo).min(hi);
        located
            .undecided()
            .iter()
            .find(|u| {
                let s = near(u.window);
                !past(s) && self.until(s) != Between::Leaves
            })
            .map(|u| u.why)
    }

    /// [`Self::unread`], of the members but each edge the span is shown to
    /// miss on its way from the meeting, at one end of the part, to the other
    /// ([`Self::misses`]).
    ///
    /// Whether one is left at all, and why the first is that is not `past`.
    fn unread_past_misses(
        &self,
        past: impl Fn(T) -> bool,
    ) -> Result<(bool, Option<BoundaryRefusal>), BooleanError> {
        let any = |_| false;
        if self.unread(any).is_none() {
            return Ok((false, None));
        }
        let (lo, hi) = self.part.params();
        let far = if before(lo, self.from.at()) { lo } else { hi };
        let missed = self.edges_that(|edge| self.misses(edge, far, false))?;
        let rest = self.boundary.located_but(
            |edge| missed.contains(&edge.key),
            None,
            &self.part,
            self.band,
        );
        let rest = faultless(rest)?;
        Ok((
            self.unread_of(&rest, any).is_some(),
            self.unread_of(&rest, past),
        ))
    }

    /// Why a member is not read between the meeting and `place`, by the pass
    /// over that part of the span alone.
    ///
    /// The part ends at the place, in the band of the edge it is on, so that
    /// edge is left out where the span is shown to miss it on the way
    /// ([`Self::misses`]), as any other edge is.
    fn unread_to(&self, place: &OnMember<T>) -> Result<Option<BoundaryRefusal>, BooleanError> {
        let from_end = |s: T| (s - self.from.at()).abs();
        let farther = |s| !before(from_end(s), from_end(place.t));
        if self.unread(farther).is_none() {
            return Ok(None);
        }
        let (on, vertex) = match place.placed {
            super::reduce::Placed::At(FaceContainment::OnEdge(e), _) => (Some(e), None),
            super::reduce::Placed::At(FaceContainment::OnVertex(v), _) => (None, Some(v)),
            _ => (None, None),
        };
        self.unread_on_the_way(place.t, (on, vertex))
    }

    /// Why a member is not read between the meeting and `to`, by the pass over
    /// that way alone: past each edge that the span is shown to miss on it, and
    /// where `to` is a place of the boundary, past what it is `on` there.
    fn unread_on_the_way(
        &self,
        to: T,
        (on, vertex): (Option<crate::EdgeKey>, Option<crate::entity::VertexKey>),
    ) -> Result<Option<BoundaryRefusal>, BooleanError> {
        let missed = self.edges_that(|edge| {
            let holds = Some(edge.key) == on || vertex.is_some_and(|v| edge.ends.contains(&v));
            self.misses(edge, to, holds)
        })?;
        let way = geom_brep::curve_face::ascending((self.from.at(), to));
        let way = Span::new(self.span.carrier(), way);
        let rest =
            self.boundary
                .located_but(|edge| missed.contains(&edge.key), vertex, &way, self.band);
        Ok(faultless(rest)?.undecided().first().map(|u| u.why))
    }

    /// The edges of which `this` holds.
    fn edges_that(
        &self,
        this: impl Fn(&crate::face_boundary::BoundaryEdge<'_, T>) -> Result<bool, BooleanError>,
    ) -> Result<Vec<crate::EdgeKey>, BooleanError> {
        let mut those = Vec::new();
        for edge in &self.boundary.edges {
            if this(edge)? {
                those.push(edge.key);
            }
        }
        Ok(those)
    }

    /// **Whether the span is shown to meet `edge` nowhere on its way from the
    /// meeting to `to`**, told apart from the way's own ends where they are on
    /// it: the meeting where its point is, and `to` where it is a place of the
    /// edge (`at_to`).
    ///
    /// A way that runs away from the edge from the meeting on
    /// ([`Self::parts`]) holds no meeting but that end's, however little of it
    /// is decided clear. Else, from an end that is on the edge, the way is
    /// taken up at the nearest point
    /// decided clear of it, of those halfway to that end from the other and
    /// halfway again, and the stretch between is shown to run away from the
    /// edge ([`Self::parts`]), so that it holds no meeting but that end's. The
    /// rest is shown clear ball by ball ([`Self::clears`]), or read by the
    /// pair's own pass.
    fn misses(
        &self,
        edge: &crate::face_boundary::BoundaryEdge<'_, T>,
        to: T,
        at_to: bool,
    ) -> Result<bool, BooleanError> {
        let carrier = self.span.carrier();
        let contact = |s: T| edge.contact(carrier.eval(s), self.band);
        let leaves = |end: T, far: T| {
            let halves = std::iter::successors(Some(far), |&s| Some(geom::mid_param(end, s)));
            let halves: Vec<T> = halves.take(WAY_HALVINGS).collect();
            let clear = halves.into_iter().rfind(|&s| contact(s) == Some(false))?;
            self.parts(edge, end, clear).then_some(clear)
        };
        let from = self.from.at();
        let mid = geom::mid_param(from, to);
        let (at_from, there) = (contact(from), contact(to));
        if at_from == Some(true) && !at_to && self.parts(edge, from, to) {
            return Ok(true);
        }
        let start = match at_from {
            Some(false) => Some(from),
            Some(true) => leaves(from, if there == Some(false) { to } else { mid }),
            None => None,
        };
        let stop = match there {
            Some(false) => Some(to),
            _ if at_to => leaves(to, if at_from == Some(false) { from } else { mid }),
            _ => None,
        };
        let (Some(start), Some(stop)) = (start, stop) else {
            return Ok(false);
        };
        let way = geom_brep::curve_face::ascending((start, stop));
        Ok(self.clears(edge.key, way)?
            || edge.meets(&Span::new(carrier, way), self.band) == Some(false))
    }

    /// Whether the span is shown to run away from a straight `edge` all the way
    /// from `end`, which is on it, to `far`: square to the edge, towards the
    /// point at `far`, its rate is positive throughout. The rate at the middle
    /// of each of at most [`WAY_BALLS`] pieces, less what the carrier's second
    /// derivative can take off it there, is decided, as the length it makes
    /// over the whole span. `false` for an edge that is not straight
    /// within the band's zero ([`crate::face_boundary::BoundaryEdge::chord`]).
    fn parts(&self, edge: &crate::face_boundary::BoundaryEdge<'_, T>, end: T, far: T) -> bool {
        let carrier = self.span.carrier();
        let (origin, along, sag) = edge.chord();
        if super::carrier_touch::gap_reads(sag, T::zero(), self.band) != Ok(Sign::Zero) {
            return false;
        }
        let off = carrier.eval(far) - origin;
        let away = along.cross(off.cross(along)).normalize();
        let (first, last) = self.span.params();
        let whole = (last - first).abs();
        let toward = (far - end) / (far - end).abs();
        let mut pieces = vec![geom_brep::curve_face::ascending((end, far))];
        for _ in 0..WAY_BALLS {
            let Some(piece) = pieces.pop() else {
                return true;
            };
            let mid = geom::mid_param(piece.0, piece.1);
            let turn = geom::carrier_speed::accel_hi_over(carrier, piece) * (piece.1 - mid);
            let run = (carrier.deriv(mid).dot(away) * toward - turn) * whole;
            if !gap_clears(run, T::zero(), self.band) {
                pieces.extend([(piece.0, mid), (mid, piece.1)]);
            }
        }
        pieces.is_empty()
    }

    /// Whether `edge` is decided clear of the span over `way`, by the ball
    /// about each of at most [`WAY_BALLS`] pieces of it.
    fn clears(&self, edge: crate::EdgeKey, way: (T, T)) -> Result<bool, BooleanError> {
        let carrier = self.span.carrier();
        let speed = geom::carrier_speed::speed_sup(carrier);
        let mut pieces = vec![way];
        for _ in 0..WAY_BALLS {
            let Some(piece) = pieces.pop() else {
                return Ok(true);
            };
            let mid = geom::mid_param(piece.0, piece.1);
            let radius = geom_core::bisect::reach(speed, piece);
            let at = carrier.eval(mid);
            // question-mark: not-a-search — every piece is read, and an edge with no certified
            // curve is a fault.
            if edge_clear_of_ball(self.y, edge, at, radius, self.band)? != Some(true) {
                pieces.extend([(piece.0, mid), (mid, piece.1)]);
            }
        }
        Ok(pieces.is_empty())
    }

    /// The span's closest point to each edge, where the two meet there.
    fn search(&self, found: &mut Places<T>) {
        let band = self.band;
        for member in &self.boundary.edges {
            // On the line the edge stores: the body keeps what is solved from
            // the parameter found here ([`super::carrier_cross::stored_at`]).
            let edge = Span::new(member.curve.carrier(), member.curve.params());
            let pair = self.part.beside(&edge, self.from.at(), band);
            let [t, u] = geom_brep::curve_pair::placed(pair);
            let p = self.span.carrier().eval(t);
            let inside = geom_brep::curve_pair::Place::Inside;
            if self.span.place_param(t, band).ok() != Some(inside) {
                continue;
            }
            let placed = match self.on_member(p) {
                Ok(Some(placed)) => placed,
                Ok(None) => continue,
                Err(refused) => {
                    if self.until(t) != Between::Leaves {
                        let diag = refused.escalated().map(|(_, diag)| diag);
                        found.in_gap = found.in_gap.or(diag);
                    }
                    continue;
                }
            };
            // On the boundary, but by another point than the pair's.
            if gap_clears((p - edge.carrier().eval(u)).norm(), T::zero(), band) {
                continue;
            }
            match self.until(t) {
                Between::Leaves => {}
                Between::Undecided(diag) => found.left_out.push((t, diag)),
                Between::Stays => found.places.push(OnMember {
                    t,
                    p,
                    placed: Some(placed),
                    beside: Some(Closest {
                        t: pair[0],
                        edge: member.key,
                        u: pair[1],
                    }),
                }),
            }
        }
    }

    /// `place` as the body stores it.
    fn stored(&self, place: OnMember<T>) -> Result<OnTheTrim<T>, BooleanError> {
        let OnMember {
            t,
            p,
            placed,
            beside,
        } = place;
        let Some(Closest { t, edge, u }) = beside else {
            return Ok(OnTheTrim::At(t, p, placed));
        };
        // The body stores this parameter, so it leaves with the tangent of
        // the member's equation.
        let super::reduce::Placed::At(at, _) = placed else {
            return Err(super::reduce::disagree());
        };
        Ok(
            match super::carrier_cross::stored_at(self.y, self.span, (t, at), (edge, u))? {
                Ok(t) => OnTheTrim::At(t, self.span.carrier().eval(t), placed),
                Err(why) => OnTheTrim::Unstored(why),
            },
        )
    }
}

/// The boundary pass over `part`, its fault failing loud.
fn located<T: geom_brep::ScalarLanes>(
    boundary: &crate::face_boundary::FaceBoundary<'_, T>,
    part: &Span<'_, T>,
    band: Band,
) -> Result<geom_brep::curve_face::Located<T>, BooleanError> {
    faultless(boundary.located(part, band))
}

/// `read`, its fault failing loud.
fn faultless<T: Decide>(
    read: geom_brep::curve_face::Located<T>,
) -> Result<geom_brep::curve_face::Located<T>, BooleanError> {
    match read.fault() {
        Some(BoundaryRefusal::Met(geom_brep::curve_pair::MeetKind::Fault { what })) => {
            Err(BooleanError::ClassificationInvariant { what })
        }
        _ => Ok(read),
    }
}

/// **The boundary members of `face` the span may come near**, as the
/// boundary pass reads them; `None` where it comes near none. A member is
/// left out only where it is decided farther than the band's escalation
/// from every point of the span: it is decided clear, which is past the
/// escalation, of the ball about the span's middle that holds the span at
/// its carrier's greatest speed.
///
/// The greatest speed is a computed one: `geom`'s `carrier_speed::speed_range`
/// says a rational spline's floating spread is no bound at extreme weights,
/// and there the ball may fall short of the span and a member be left out
/// (`work/scalar/a-rational-splines-speed-bound-prunes-a-crossings-trim-members-uncertified.md`).
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for an edge with no certified
/// curve.
// bounds: driver — the edge prune's bracket ([`edge_clear_of_ball`])
fn boundary_near<'y, T: Decide + Bounds>(
    y: &'y Body<T>,
    face: FaceKey,
    span: &Span<'_, T>,
    band: Band,
) -> Result<Option<crate::face_boundary::FaceBoundary<'y, T>>, BooleanError> {
    let (carrier, run) = (
        span.carrier(),
        geom_brep::curve_face::ascending(span.params()),
    );
    let speed = geom::carrier_speed::speed_sup(carrier);
    let centre = carrier.eval(geom::mid_param(run.0, run.1));
    let radius = geom_core::bisect::reach(speed, run);
    let (mut edges, mut lone) = (Vec::new(), Vec::new());
    mark_search(BALL_BOUNDARY);
    for (at, member) in y.proven_face(face).boundary().enumerate() {
        let clear = read_member(at, || match &member {
            BoundaryMember::Isolated { point, .. } => {
                Ok(Some(gap_clears((*point - centre).norm(), radius, band)))
            }
            BoundaryMember::Edge { edge, .. } => {
                edge_clear_of_ball(y, edge.key(), centre, radius, band)
            }
        })?;
        match member {
            _ if clear => {}
            BoundaryMember::Isolated { vertex, .. } => lone.push(vertex),
            BoundaryMember::Edge { edge, .. } => edges.push(edge.key()),
        }
    }
    if edges.is_empty() && lone.is_empty() {
        return Ok(None);
    }
    let mut boundary = crate::face_boundary::face_boundary(y, face)?.ok_or(
        BooleanError::ClassificationInvariant {
            what: "a crossed face's boundary edge with no certified curve",
        },
    )?;
    boundary.edges.retain(|e| edges.contains(&e.key));
    boundary.lone.retain(|(v, _)| lone.contains(v));
    Ok(Some(boundary))
}

/// Why a member the boundary pass did not read leaves a crossing's side
/// unresolved.
fn boundary_why(why: BoundaryRefusal) -> TrimWhy {
    use geom_brep::curve_pair::MeetKind;
    match why {
        BoundaryRefusal::Escalated(diag)
        | BoundaryRefusal::Met(MeetKind::Escalated(diag) | MeetKind::Touch(diag)) => {
            TrimWhy::InBand(diag)
        }
        // A fault is read before any meeting ([`on_the_trim`]).
        BoundaryRefusal::Met(MeetKind::Unread(_) | MeetKind::Fault { .. }) => {
            TrimWhy::Unread(TrimUnread::Member)
        }
    }
}

/// **Where a meeting at `p` stands against `face`**, a face of
/// `face_is`: on a plane by the planar door ([`crate::contain::contfp_decided`],
/// its refusals carried typed with the face, [`super::reduce::esc`]), on
/// any other carrier by [`super::reduce::place_crossing`].
///
/// # Errors
///
/// The planar door's refusal, or [`super::reduce::place_crossing`]'s.
pub(super) fn place_meeting<T: geom_brep::ScalarLanes>(
    y: &Body<T>,
    face_is: super::Operand,
    face: FaceKey,
    surface: &geom::Surface<T>,
    p: Point3<T>,
    nappe: Option<super::reduce::ConeNappe<T>>,
    band: Band,
) -> Result<super::reduce::Placed, BooleanError> {
    let &geom::Surface::Plane { frame, .. } = surface else {
        return super::reduce::place_crossing(y, face, p, nappe, band);
    };
    let (at, on) = crate::contain::contfp_decided(y, face, frame.axis(), p, band)
        .map_err(|e| super::reduce::esc(e, face_is, face))?;
    Ok(match at {
        FaceContainment::Out => super::reduce::Placed::Out,
        at => super::reduce::Placed::At(at, on),
    })
}

/// **The first of `windows` that `held` says the face may hold**, past any
/// read in band ahead of it, which is kept by its standing
/// ([`climb_any_found`]). One question, [`FaceReadingRead::WindowHeld`]:
/// whether the face may hold one, on which [`face_crossings`] answers
/// [`FaceCrossings::Refused`]. Which one is on no record, and only says why it
/// does. That is not always the operation's refusal: on an edge that a glue
/// covers, the curved lane reads it as a touch not settled, puts it off, and
/// goes on.
///
/// A yes says that a window is not certified off the face, which over a box is
/// no statement of any member: one may certify it off. So a yes is no theorem
/// here, and what holds the box's record to its members' is measured, over
/// windows of three widths about a chord, a near touch and a touch
/// (`window_question_rows`).
///
/// # Errors
///
/// `held`'s, where the face holds none and one did not decide.
fn first_held<W: Copy>(
    windows: impl IntoIterator<Item = W>,
    held: impl Fn(&W) -> Result<bool, BooleanError>,
) -> Result<Option<W>, BooleanError> {
    // any-climb: pin — a_window_the_face_holds_answers_past_one_in_band
    climb_any_found(
        FaceReadingRead::WindowHeld,
        windows,
        |w| held(&w).map(|held| held.then_some(w)),
        BooleanError::refusal,
    )
}

/// **Whether the window `(lo, hi)` of `span` holds no point of `face`**
/// ([`super::carrier_touch::off_face`], the one localization of a span's
/// meetings with a carrier into clusters, each read by its ball, or where
/// the boundary reaches the ball by the stretch reading).
///
/// # Errors
///
/// [`super::carrier_touch::off_face`]'s.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the crossing layer's touch reading,
// carrying the bound to call Walk and the edge prune
pub(super) fn window_off_face<T: geom_brep::ScalarLanes + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    window: (T, T),
    band: Band,
) -> Result<bool, BooleanError> {
    super::carrier_touch::off_face(y, face, surface, span, window, band)
}

/// **Whether a cluster of `span` holds no point of `face`**: by its ball
/// (`foot`, `radius`) where every boundary member of the face is decided
/// clear of it ([`ball_off_face`]), and otherwise by the stretch reading
/// over the cluster ([`super::carrier_touch::Walk::read_run`]), which
/// reads the face's side of the run at its meetings with the boundary.
///
/// # Errors
///
/// [`ball_off_face`]'s and the stretch reading's.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the crossing layer's touch reading,
// carrying the bound to call Walk and the edge prune
pub(super) fn cluster_off_face<T: geom_brep::ScalarLanes + Bounds>(
    y: &Body<T>,
    (face, surface): (FaceKey, &geom::Surface<T>),
    span: &Span<'_, T>,
    cluster: (T, T),
    (foot, radius, rho): (Point3<T>, T, MedialDistance<T>),
    band: Band,
) -> Result<bool, BooleanError> {
    match ball_clear_of_boundary(y, face, foot, radius, rho, band) {
        Ok(true) => ball_off_face(y, face, foot, radius, rho, band),
        // An unread or held run may hold a point of the face, and the
        // caller's own why stands.
        Ok(false) => Ok(super::carrier_touch::Walk::read_run(
            y, face, surface, span, cluster, band,
        )?
        .off_face()),
        Err(e) if e.refusal().is_ok() => Ok(super::carrier_touch::Walk::read_run(
            y, face, surface, span, cluster, band,
        )?
        .off_face()),
        Err(e) => Err(e),
    }
}

/// Whether the ball of `radius` about `foot`, on the carrier, holds no
/// point of `face` (module docs).
///
/// The face's boundary is read against the ball before the foot is
/// placed, by the plane's door on a plane and the curved one elsewhere. The ball's radius is at least `escalate`, so a vertex or
/// edge the placement could not tell from the foot lies inside it and
/// answers `false`; the placement is asked only of a foot every member
/// stands clear of.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the crossing layer's touch reading,
// carrying the bound to call Walk and the edge prune
pub(super) fn ball_off_face<T: geom_brep::ScalarLanes + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    foot: Point3<T>,
    radius: T,
    rho: MedialDistance<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    if !ball_clear_of_boundary(y, face, foot, radius, rho, band)? {
        return Ok(false);
    }
    // OffCarrier → not clear (the foot is on the carrier by construction).
    let foot = crate::held::Held::constructed(foot, "the foot of the ball on the face's carrier");
    match crate::contain::placement_on_carrier(y, face, foot, band).map(|(at, _, _)| at) {
        Ok(CurvedPlacement::Trim(Some(FaceContainment::Out))) => Ok(true),
        Ok(_)
        | Err(
            ContainError::EmptyLoop(_)
            | ContainError::LoopUnreadable(_)
            | ContainError::Curved(_)
            | ContainError::RayExhausted(_)
            | ContainError::Uncrossable(_),
        ) => Ok(false),
        // The foot is placed only where every boundary edge's whole
        // carrier (a segment, a circle, an ellipse's annulus) stands
        // clear of a ball of at least `escalate` about it, so the
        // boundary pass reads it definitely off every carrier, and an
        // arc's end is read only at a point on its carrier.
        Err(ContainError::ArcEndClearOfCorners(gaps)) => unreachable!(
            "face {face:?} placed a foot at an arc's end ({gaps:?}), though every boundary \
             carrier stands clear of the ball of radius {radius:?} about it"
        ),
        Err(why @ ContainError::Escalated { .. }) => {
            Err(super::refusal_routes::AskedReading::held(
                super::refusal_routes::AskedReading::of_contain(&why),
            ))
        }
        Err(ContainError::StaleFace(face)) => crate::contain::driver_face_stale(face),
    }
}

/// The search of a face's boundary for the members a ball reaches
/// ([`ball_clear_of_boundary`], [`boundary_near`]).
const BALL_BOUNDARY: SearchSite = SearchSite::new(
    "bool_ball_boundary",
    "a face's boundary members that a ball reaches",
);

/// **Whether the `at`-th boundary member is clear of the ball**, as
/// `clear` reads it. An edge whose box misses the ball's is clear unread,
/// and one read clear on its floor is the same answer, so neither leaves
/// anything on the record ([`screen_candidate`]). `clear`'s `None` is a
/// member that no reading was taken of, which is not clear either.
fn read_member(
    at: usize,
    clear: impl FnOnce() -> Result<Option<bool>, BooleanError>,
) -> Result<bool, BooleanError> {
    screen_candidate(BALL_BOUNDARY, [0, at], || {
        let clear = clear();
        let read = clear.as_ref().ok().copied().flatten();
        (read, clear.map(|clear| clear == Some(true)))
    })
}

/// **Whether the ball of `radius` about `foot`, on the carrier, meets
/// the carrier in one disc that no boundary member of `face` reaches**
/// (module docs): the radius decided below the carrier's reach
/// (`FaceReadingRead::BallInReach`), and every boundary vertex and edge
/// decided clear of the ball. The face then holds all of that disc or
/// none of it.
///
/// # Errors
///
/// A member's clearance in the band's gap, where no member is decided
/// inside the ball.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the crossing layer's touch reading,
// carrying the bound to call Walk and the edge prune
pub(super) fn ball_clear_of_boundary<T: Decide + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    foot: Point3<T>,
    radius: T,
    rho: MedialDistance<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    if let MedialDistance::Bounded(rho) = rho
        && !matches!(
            decide(FaceReadingRead::BallInReach, Margin::of(rho - radius), band),
            Ok(Sign::Positive)
        )
    {
        return Ok(false);
    }
    let f = y.proven_face(face);
    mark_search(BALL_BOUNDARY);
    // Every boundary member clear of the ball, an identity: any member not
    // clear answers `false`, whatever an earlier member read; a member in
    // band is kept by its standing.
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    // The question holds the answer and not the member's name, but a member
    // left unread keeps it there ([`k_stats::read_in_turn_with`]): its "not
    // clear" is no reading.
    climb_every(
        FaceReadingRead::BallClear,
        f.boundary().enumerate(),
        |(k, member)| {
            read_member(k, || match member {
                BoundaryMember::Isolated { point, .. } => {
                    Ok(Some(gap_clears((point - foot).norm(), radius, band)))
                }
                BoundaryMember::Edge { edge, .. } => {
                    edge_clear_of_ball(y, edge.key(), foot, radius, band)
                }
            })
        },
        BooleanError::refusal,
    )
}

#[cfg(test)]
#[path = "face_reading_rows.rs"]
mod face_reading_rows;

#[cfg(test)]
#[path = "window_question_rows.rs"]
mod window_question_rows;
