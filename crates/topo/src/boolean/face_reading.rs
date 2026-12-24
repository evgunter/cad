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
//!   member there ([`on_the_run`]).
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

use geom_brep::curve_face::{
    CrossRefusal, CrossWhy, Crossings, Meeting, MeetingKind, OnSpan, Place, Pose, StoreRefusal,
    Stored, StoresCrossing, Undecided,
};
use geom_brep::curve_pair::{Span, SpanEnd};
use geom_core::interval::certified_hi;
use geom_core::ladder::{Answering, Climb, Rung, climb};
use geom_core::{Band, Bounds, Decide, Indeterminate, Margin, Point3, Real, Sign};

pub(super) use geom_brep::curve_face::carrier_distance::{
    MedialDistance, distance, foot, reach, reach_over,
};

use super::BooleanDecision;
use super::BooleanError;
use super::TrimUnread;
use super::carrier_cross::MetMember;
use super::carrier_touch::{edge_clear_of_ball, gap_clears};
use super::stretch_reading::before;
use crate::body::Body;
use crate::contain::{ContainError, CurvedPlacement, FaceContainment};
use crate::entity::FaceKey;
use crate::live::BoundaryMember;
use crate::validate::decide;
use geom_brep::curve_face::BoundaryRefusal;

geom_core::decisions! {
    /// Whether a touch is clear of a face's boundary.
    pub enum FaceReadingRead {
        /// A boundary edge is within the ball's reach.
        BallInReach,
        /// A span has left the face's surface near its end.
        EndLeft,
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
    // Every window off the face, an identity: the first the face may hold
    // refuses, whatever an earlier one read ([`climb`], [`Answering::Any`]);
    // a window whose ball reads in band is kept by its standing.
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    let held = climb(Answering::Any, windows.iter().copied(), |w| {
        Rung::holds(
            window_off_face(y, face, surface, span, w.window, band).map(|off| !off),
            w,
            BooleanError::refusal,
        )
    });
    match held {
        Climb::Answered { answer, .. } => {
            return answer.map(|w| {
                FaceCrossings::Refused(Undecided {
                    window: (w.window.0.without_tangent(), w.window.1.without_tangent()),
                    why: w.why,
                })
            });
        }
        Climb::Undecided(e) => return Err(e),
        Climb::Passed => {}
    }
    // The pose's singular point: `cross` answers the meetings other than the
    // apex, which the span crosses too where it holds it.
    if let Some(Pose::Through(apex)) = pose {
        // A root of the carrier on this surface, placed as `cross` places
        // every root: by the span's end rule, its run read on the surface.
        // A run that joins it to an end is carried as one, so the trim's
        // guard below reads it like any other.
        use geom_brep::curve_pair::{RootPlace, RootUnplaced};
        let on = |_, run| {
            geom_brep::curve_face::carrier_distance::run_reading(surface, carrier, run, band)
        };
        let (t0, t1) = span.params();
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
            Err(RootUnplaced::Run(diag, run)) => {
                return Ok(FaceCrossings::Refused(Undecided {
                    window: (run.0.without_tangent(), run.1.without_tangent()),
                    why: CrossWhy::Method {
                        door: geom_brep::curve_face::route(carrier.kind(), surface.kind()).door,
                        fault: geom_brep::curve_face::carrier_distance::uncertified_fault(diag),
                    },
                }));
            }
            Err(RootUnplaced::Band(diag)) => {
                return Err(BooleanError::Escalated {
                    decision: BooleanDecision::Crossing(
                        geom_brep::edge_crossing::CrossingDecision::OnEdge,
                    ),
                    diag,
                });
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
        // The boundary before the end rule (C5): the run that joins a root to
        // its end is read against it before the end has the root.
        if let OnSpan::Joined { end, run, .. } = m.on_span {
            // question-mark: which — a joined end's run against the boundary: which meeting the
            // face holds first is the event.
            match on_the_run(y, (face_is, face), surface, span, (end, run), band)? {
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
    let whose = Whose::Crossing::<T::Value>;
    match on_the_trim(y, (face_is, face), surface, span, (&stored, whose), band)? {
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

/// **Whose the meeting [`on_the_trim`] reads about is.**
#[derive(Clone, Copy)]
enum Whose<V> {
    /// A crossing's strictly inside the span: it is one meeting with at
    /// most one place on the boundary.
    Crossing,
    /// An end's of the span, by the run that joins its root to it, its
    /// parameters ascending: the end has the root wherever the span meets the
    /// boundary on the run, so each such place is a meeting of its own.
    End((V, V)),
}

/// **The nearest place to `end` where `span` meets `face`'s boundary on the
/// `run` that joins a root to that end, apart from the end** (C5's
/// crossing-side clause): the span meets that member there, and is split
/// there. The rest of the run is the pieces', each read again with an end at
/// the split.
///
/// It is read from the end, whose place the body has, and not from the
/// root: the run is on the surface throughout, so one that joins several
/// roots is read as one that joins one, and a searched root is never stored.
///
/// A place not decided apart from the root is on the run, at the root's
/// end of it. One past the root is not read
/// (`work/splice/a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface.md`).
///
/// # Errors
///
/// [`on_the_trim`]'s.
// bounds: driver — the trim side's seam: `Bounds` for the boundary prune
// ([`edge_clear_of_ball`]) and for where an unread member's window stands
fn on_the_run<T: geom_brep::ScalarLanes + StoresCrossing + Bounds>(
    y: &Body<T>,
    (face_is, face): (super::Operand, FaceKey),
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    (end, run): (SpanEnd, (T::Value, T::Value)),
    band: Band,
) -> Result<OnTheTrim<T>, BooleanError> {
    let from = Stored::at_end(span, end);
    decided_past(|| {
        if leaves_at_the_end(surface, span, &from, band) {
            return Ok(OnTheTrim::Apart);
        }
        let whose = Whose::End(run);
        on_the_trim(y, (face_is, face), surface, span, (&from, whose), band)
    })
}

/// Whether the point of `carrier` at `t` is decided apart from every point
/// of the ascending `run`, on the value channel, where the run is.
fn past_the_run<T: Decide>(
    carrier: &geom::Curve3<T>,
    (lo, hi): (T::Value, T::Value),
    t: T,
    band: Band,
) -> bool {
    let (carrier, t) = (carrier.value_view(), t.without_tangent());
    let apart = |end| {
        gap_clears(
            (carrier.eval(t) - carrier.eval(end)).norm(),
            <T::Value as Real>::zero(),
            band,
        )
    };
    before(t, lo) && apart(lo) || before(hi, t) && apart(hi)
}

/// **Whether `span` is proved past the band's zero from `surface` by the
/// time it stands the band's escalation from its end `from`**, the nearest a
/// point decided apart from the end stands: the end's stretch then holds no
/// such point, and no member of a boundary is met on it. So for every end
/// that the span leaves the surface from at more than a shallow angle, and no
/// member is asked. Where it is not proved so, the stretch is read.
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
        foot(surface, at).is_some_and(|(off, _, _)| {
            let past = Margin::of(off.abs() - band.zero_width().at::<T>());
            geom_core::k_stats::prove(FaceReadingRead::EndLeft, past) == Ok(Sign::Positive)
        })
    })
}

/// **An end's run as `read` reads it**, its undecided readings
/// superseded where it answers: a member not decided clear of it is
/// read against it, and a member's own reading that is left open refuses.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: an end's run read to an answer, past members not decided clear of it"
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
/// point, the cell it is placed on, and the member a search put it beside.
struct OnMember<T: Real> {
    t: T,
    p: Point3<T>,
    placed: super::reduce::Placed,
    /// `None` at a meeting of the boundary pass, which has the tangent of
    /// what it solves (`geom_brep::curve_pair::Meeting`); a search's own
    /// iterate ([`Span::beside`]) has none at a dual over an enclosure.
    beside: Option<MetMember<T>>,
}

/// **The boundary member of `face` the crossing `stored` is one meeting
/// with** (`geom-core`'s README, DL5.2), or, where `stored` is an end of the
/// span ([`Whose::End`]), the nearest the span meets on its run: one the span
/// comes within the band of, at a point of the crossing's own stretch, which
/// is the part of the span about it nowhere decided off the surface
/// ([`geom_brep::curve_face::Stored::until`]). A member the span meets past
/// that stretch is another crossing's.
///
/// The span is read over a part that holds every such point
/// ([`geom_brep::curve_face::Stored::part_about`]), so that few of another
/// crossing's members are asked.
///
/// The points are the boundary pass's meetings and, where the pass could not
/// read a member, the span's closest to each edge, where the edge's own
/// closest point there is not decided apart from it. They go in one list,
/// each with the member it was found on and asked the same two questions (is
/// it on the crossing's stretch, which member holds it), and one answer is
/// read off the list:
///
/// - two places decided apart cannot both be the crossing, nor can a place
///   whose stretch is undecided be left out: the span does not say. An end
///   is not placed by them, and each is a meeting whatever another reads:
///   the nearest to it is answered;
/// - one place is the meeting, **whatever another member reads in the
///   band's gap**. The crossing is one meeting with the member the span
///   comes within the band of; the span is split there, and its fragments
///   are read against the boundary again, so the other member is theirs;
/// - with no place, a member the pass could not read, on a stretch not
///   shown to be another crossing's, leaves the span saying nothing, and
///   otherwise the crossing is apart from every member.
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
// bounds: driver — the trim side's seam: `Bounds` for the boundary prune
// ([`edge_clear_of_ball`]) and for where an unread member's window stands
fn on_the_trim<T: geom_brep::ScalarLanes + StoresCrossing + Bounds>(
    y: &Body<T>,
    (face_is, face): (super::Operand, FaceKey),
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    (stored, whose): (&Stored<T>, Whose<T::Value>),
    band: Band,
) -> Result<OnTheTrim<T>, BooleanError> {
    use super::reduce::Placed;
    use geom_brep::curve_face::carrier_distance::Between;
    use geom_brep::curve_pair::{Hit, MeetKind, Place};
    let part = Span::new(span.carrier(), stored.part_about(span, surface, band));
    let Some(boundary) = boundary_near(y, face, &part, band)? else {
        return Ok(OnTheTrim::Apart);
    };
    let located = boundary.located(&part, band);
    if let Some(BoundaryRefusal::Met(MeetKind::Fault { what })) = located.fault() {
        return Err(BooleanError::ClassificationInvariant { what });
    }
    // A place past an end's root is not on its run.
    let until = |s| match whose {
        Whose::End(run) if past_the_run(span.carrier(), run, s, band) => Between::Leaves,
        Whose::End(_) | Whose::Crossing => stored.until(span, surface, s, band),
    };
    // The member a point of the span reads on. The point stands beside the
    // crossing and may be off the face's carrier, by as much as the band's
    // zero, so it is asked of the boundary alone, on a plane as on any other
    // carrier. The crossing's own point is on the carrier, and
    // [`place_meeting`] asks it of the whole face, on a plane by the planar
    // door.
    let on_member = |p| {
        crate::contain::curved_boundary_containment(y, face, p, band)
            .map(|on| on.map(|(at, margin)| Placed::At(at, Some(margin))))
            .map_err(|e| super::reduce::esc(e, face_is, face))
    };
    let mut places: Vec<OnMember<T>> = Vec::new();
    let mut stretch = None;
    for m in located.meetings() {
        let Hit::On { t, .. } = m.on_span else {
            continue;
        };
        match until(t) {
            Between::Leaves => continue,
            Between::Undecided(diag) => {
                stretch.get_or_insert(diag);
                continue;
            }
            Between::Stays => {}
        }
        let p = span.carrier().eval(t);
        match on_member(p)? {
            Some(placed) => places.push(OnMember {
                t,
                p,
                placed,
                beside: None,
            }),
            None => return Err(super::reduce::disagree()),
        }
    }
    // A member not read, unless the span leaves the surface before it can
    // come near it.
    let unread = located.undecided().iter().find(|u| {
        let (lo, hi) = u.window;
        !matches!(until(stored.at().max(lo).min(hi)), Between::Leaves)
    });
    if unread.is_some() {
        for member in &boundary.edges {
            let edge = Span::new(member.curve.carrier(), member.curve.params());
            let (t, u) = part.beside(&edge, stored.at(), band);
            let p = span.carrier().eval(t);
            if !matches!(span.place_param(t, band), Ok(Place::Inside)) {
                continue;
            }
            let Ok(Some(placed)) = on_member(p) else {
                continue;
            };
            // On the boundary, but by another point than the pair's.
            if gap_clears((p - edge.carrier().eval(u)).norm(), T::zero(), band) {
                continue;
            }
            match until(t) {
                Between::Leaves => {}
                Between::Undecided(diag) => {
                    stretch.get_or_insert(diag);
                }
                Between::Stays => places.push(OnMember {
                    t,
                    p,
                    placed,
                    beside: Some(MetMember::on(member, u)),
                }),
            }
        }
    }
    let apart = |a: &OnMember<T>, b: &OnMember<T>| gap_clears((a.p - b.p).norm(), T::zero(), band);
    let from = |a: &OnMember<T>| (a.t - stored.at()).abs();
    // The place every other is one with, or, from an end, the nearest.
    let first = places.iter().position(|a| {
        places.iter().all(|b| match whose {
            Whose::Crossing => places.iter().all(|c| !apart(b, c)),
            Whose::End(_) => !apart(a, b) || before(from(a), from(b)),
        })
    });
    if first.is_none() && !places.is_empty() {
        return Ok(OnTheTrim::Unread(TrimWhy::Unread(TrimUnread::TwoPlaces)));
    }
    if let Some(diag) = stretch
        && (matches!(whose, Whose::Crossing) || first.is_none())
    {
        return Ok(OnTheTrim::Unread(
            diag.map_or(TrimWhy::Unread(TrimUnread::Stretch), TrimWhy::InBand),
        ));
    }
    if let Some(OnMember {
        t,
        p,
        placed,
        beside,
    }) = first.map(|i| places.swap_remove(i))
    {
        let Some(met) = beside else {
            return Ok(OnTheTrim::At(t, p, placed));
        };
        // The body stores this parameter, so it leaves with the tangent of
        // the member's equation.
        let Placed::At(at, _) = placed else {
            return Err(super::reduce::disagree());
        };
        return Ok(
            match super::carrier_cross::stored_at(y, span, (t, at), met)? {
                Ok(t) => OnTheTrim::At(t, span.carrier().eval(t), placed),
                Err(why) => OnTheTrim::Unstored(why),
            },
        );
    }
    Ok(unread.map_or(OnTheTrim::Apart, |u| OnTheTrim::Unread(boundary_why(u.why))))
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
    for member in y.proven_face(face).boundary() {
        match member {
            BoundaryMember::Isolated { vertex, point } => {
                if !gap_clears((point - centre).norm(), radius, band) {
                    lone.push(vertex);
                }
            }
            BoundaryMember::Edge { edge, .. } => {
                if !edge_clear_of_ball(y, edge.key(), centre, radius, band)? {
                    edges.push(edge.key());
                }
            }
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
        Err(ContainError::Escalated {
            decision,
            escalation,
            diag,
        }) => Err(BooleanError::Escalated {
            decision: BooleanDecision::Containment {
                decision,
                escalation,
            },
            diag,
        }),
        Err(ContainError::StaleFace(face)) => crate::contain::driver_face_stale(face),
    }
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
    // Every boundary member clear of the ball, an identity: any member not
    // clear answers `false`, whatever an earlier member read ([`climb`],
    // [`Answering::Any`]); a member in band is kept by its standing.
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    let not_clear = climb(Answering::Any, f.boundary(), |member| {
        let clear_of_ball = match member {
            BoundaryMember::Isolated { point, .. } => {
                Ok(gap_clears((point - foot).norm(), radius, band))
            }
            BoundaryMember::Edge { edge, .. } => {
                edge_clear_of_ball(y, edge.key(), foot, radius, band)
            }
        };
        Rung::holds(clear_of_ball.map(|c| !c), (), BooleanError::refusal)
    });
    match not_clear {
        Climb::Answered { answer, .. } => answer.map(|()| false),
        Climb::Undecided(e) => Err(e),
        Climb::Passed => Ok(true),
    }
}

#[cfg(test)]
#[path = "face_reading_rows.rs"]
mod face_reading_rows;
