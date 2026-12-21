//! **The face reading** (C5's curve × face clause; GERM U4 §2.3): the
//! crossing reading `curve_face::cross` answers for a span against a
//! face's carrier, read through the face's trim, once, for both of the
//! sweep's lanes, a plane face's and a curved face's ([`place_meeting`]).
//!
//! - **A found meeting** strictly inside the span is placed in the trim:
//!   on a plane by the planar door (`contain::contfp_decided`, its
//!   refusals carried typed with the face), and on a curved face by
//!   `reduce::place_crossing` (a cone's far nappe told off first, then
//!   `contain::placement_on_carrier`). One at an end of the span, by the
//!   span's end rule (`geom_brep::curve_pair::Span::place_root`), is that
//!   end's: the vertex rows own it. One the rule gives its end by a run
//!   (`OnSpan::Joined`) is read on the carrier alone, so it is the end
//!   vertex's here only where no boundary member of the face reaches the
//!   run ([`run_clear_of_boundary`]): the face then holds the end and the
//!   root alike, or neither. Where the boundary may reach it, the stretch
//!   reading reads the run's side of the trim ([`joined_on_face`]).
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
    Undecided,
};
use geom_brep::curve_pair::Span;
use geom_core::ladder::{Answering, Climb, Rung, climb};
use geom_core::{Band, Bounds, Decide, Margin, Point3, Real, Sign};

pub(super) use geom_brep::curve_face::carrier_distance::{MedialDistance, distance, reach};

use super::BooleanDecision;
use super::BooleanError;
use super::carrier_touch::{edge_clear_of_ball, gap_clears};
use super::stretch_reading::RunOutcome;
use crate::body::Body;
use crate::contain::{ContainError, CurvedPlacement, FaceContainment};
use crate::entity::FaceKey;
use crate::live::BoundaryMember;
use crate::validate::decide;
use geom_brep::curve_face::BoundaryRefusal;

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
pub(super) fn face_crossings<T: geom_brep::ScalarLanes + Bounds>(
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
        use geom_brep::curve_pair::RootPlace;
        let on =
            |_, run| geom_brep::curve_face::carrier_distance::run_on(surface, carrier, run, band);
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
            Err(diag) => {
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
                let descending = t1.hi() < t0.hi();
                match (a.on_span, b.on_span) {
                    (OnSpan::Inside, OnSpan::Inside) => a.place.decide(|ta, _| {
                        b.place.decide(|tb, _| {
                            if descending {
                                tb.hi() < ta.hi()
                            } else {
                                ta.hi() < tb.hi()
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
        // An end's meeting by its run is the end vertex's only where the
        // trim reads one side over the whole run ([`joined_on_face`]); its
        // one root, a meeting inside the span, is a meeting at its place.
        let (on_span, m) = match m.on_span {
            OnSpan::Joined { end, run, several } => {
                // question-mark: which — a joined end's run against the boundary: which meeting the
                // face holds first is the event.
                match joined_on_face(y, face, surface, span, (end, run, several, &m.place), band)? {
                    JoinedRead::Vertex => (OnSpan::End(end), m),
                    JoinedRead::Inside(place) => (OnSpan::Inside, Meeting { place, ..m }),
                    JoinedRead::Refused(why) => {
                        return Ok(FaceCrossings::Refused(Undecided { window: run, why }));
                    }
                }
            }
            at @ (OnSpan::Inside | OnSpan::End(_)) => (at, m),
        };
        match (on_span, m.kind) {
            // Read above.
            (OnSpan::Joined { .. }, _) => unreachable!("a joined end is read as its end above"),
            (OnSpan::End(_), MeetingKind::Cross) => out.push(FaceMeeting::End),
            // The arc's stretch inside the span is the span's: the end's
            // point is the vertex's only once that stretch is off the face.
            (OnSpan::End(_), MeetingKind::Touch { arc }) => {
                // `arc` is ascending: the pose builds it as
                // `(at − half, at + half)`, `half` a nonnegative reach
                // (`geom_brep::curve_face::pose`'s `Touch`), so the clamp
                // below is the arc's part inside the span.
                debug_assert!(
                    arc.0.hi() <= arc.1.hi(),
                    "a touch's arc is ascending: {arc:?}"
                );
                let (a, b) = span.params();
                let inside = (arc.0.max(a.min(b)), arc.1.min(a.max(b)));
                // question-mark: which — a touch's arc inside the span: which meeting the face
                // holds first is the event.
                if inside.0.hi() < inside.1.hi()
                    && !window_off_face(y, face, surface, span, inside, band)?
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
                // A searched crossing is placed for every parameter its
                // check admits: a placement that is not all of theirs
                // refuses, as the crossing's own window.
                let window = stored.window(span, band);
                let (t, p, candidates) = stored.into_parts();
                let placed = crate::contain::placed_within_reach(
                    candidates,
                    band,
                    |band| place_meeting(y, face_is, face, surface, p, nappe, band),
                    |placed| match *placed {
                        super::reduce::Placed::At(
                            at @ (FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_)),
                            _,
                        ) => Some(at),
                        _ => None,
                    },
                )?;
                let Ok(placed) = placed else {
                    let Place::Proposed(found) = &m.place else {
                        unreachable!("a root in closed form is placed at the band")
                    };
                    // Over every candidate's parameter, as the placement
                    // records its own reach refusals.
                    return Ok(FaceCrossings::Refused(Undecided {
                        window: (window.0.without_tangent(), window.1.without_tangent()),
                        why: CrossWhy::Method {
                            door: found.door(),
                            fault: geom_brep::curve_pair::MeetFault::Unsettled(
                                geom_brep::roots::Unsettled::Reach,
                            ),
                        },
                    }));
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
/// (`bool_touch_ball_in_reach`), and every boundary vertex and edge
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
    let clear_of = |edge| edge_clear_of_ball(y, edge, foot, radius, band);
    ball_clear_at(y, face, (foot, radius, rho), clear_of, |p| p, band)
}

/// [`ball_clear_of_boundary`] with the ball at `S`: the face's scalar, or
/// its value channel for a run whose far end a search found
/// ([`run_clear_of_boundary`]). `clear_of` reads an edge against the
/// ball, and `at` carries a point of the face there.
///
/// # Errors
///
/// As [`ball_clear_of_boundary`].
fn ball_clear_at<T: Decide, S: Decide>(
    y: &Body<T>,
    face: FaceKey,
    (foot, radius, rho): (Point3<S>, S, MedialDistance<S>),
    clear_of: impl Fn(crate::entity::EdgeKey) -> Result<bool, BooleanError>,
    at: impl Fn(Point3<T>) -> Point3<S>,
    band: Band,
) -> Result<bool, BooleanError> {
    if let MedialDistance::Bounded(rho) = rho
        && !matches!(
            decide("bool_touch_ball_in_reach", Margin::of(rho - radius), band),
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
                Ok(gap_clears((at(point) - foot).norm(), radius, band))
            }
            BoundaryMember::Edge { edge, .. } => clear_of(edge.key()),
        };
        Rung::holds(clear_of_ball.map(|c| !c), (), BooleanError::refusal)
    });
    match not_clear {
        Climb::Answered { answer, .. } => answer.map(|()| false),
        Climb::Undecided(e) => Err(e),
        Climb::Passed => Ok(true),
    }
}

/// The run ball's box decided apart from a boundary edge's on one side
/// ([`run_clear_of_boundary`]).
pub(super) const RUN_BOX_APART: &str = "bool_touch_run_box_apart";

/// **Whether the run `(lo, hi)` of `carrier`, everywhere within the band
/// of the face's carrier (`geom_brep::curve_face::OnSpan::Joined`),
/// lies in a disc of that carrier no boundary member of `face` reaches**
/// ([`ball_clear_of_boundary`]): the ball about the foot of the run's
/// middle that holds the whole run, widened by `escalate`. The face then
/// holds every point of the run or none, so the span's end and the root
/// the run joins to it stand on one side of the trim, and the end
/// vertex's own placement reads both. `false` on a carrier with no
/// distance and foot here.
///
/// # Errors
///
/// [`ball_clear_of_boundary`]'s.
///
/// The run is on the value channel (its far end may be a searched
/// root's), so the ball is read there: the carrier and the surface
/// without their tangents, and each boundary edge by its arc's distance
/// floor ([`super::carrier_touch::arc_clear_of_ball`]) on its carrier
/// without its tangent. Ahead of it, as
/// [`super::carrier_touch::edge_clear_of_ball`] reads at `T`, an edge
/// whose padded box (`boxed`, [`crate::boxes::edge_box`]) the ball's
/// padded box is decided clear of on one side is clear at once, with no
/// certified curve read: each side's gap is decided on the value channel
/// less the box's `f64` bound ([`Margin::less`]), and a gap not decided
/// positive (a poison box's infinite or NaN bound among them) leaves the
/// floor to read.
fn run_clear_of_boundary<T: Decide>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    (lo, hi): (T::Value, T::Value),
    boxed: impl Fn(crate::entity::EdgeKey) -> bvh::Aabb,
    band: Band,
) -> Result<bool, BooleanError> {
    let (surface, carrier) = (surface.value_view(), carrier.value_view());
    let Some(rho) = reach(&surface) else {
        return Ok(false);
    };
    let Some((dist, foot, _)) = distance(&surface, carrier.eval(geom::mid_param(lo, hi))) else {
        return Ok(false);
    };
    let speed = geom::carrier_speed::speed_range(&carrier).1;
    let radius = geom_core::bisect::reach(speed, (lo, hi))
        + dist.abs()
        + band.escalate_width().at::<T::Value>();
    let pad = crate::boxes::sweep_pad(band);
    // The ball's box past the edge's on one side: its near face, less the
    // ball's own pad, beyond the edge box's far face.
    let apart = |gap: T::Value, past: f64| {
        matches!(
            geom_core::k_stats::decide(RUN_BOX_APART, Margin::of(gap).less(past + pad), band),
            Ok(Sign::Positive)
        )
    };
    let clear_of = |edge| {
        let b = boxed(edge);
        let off_box = apart(foot.x - radius, b.max_x)
            || apart(foot.y - radius, b.max_y)
            || apart(foot.z - radius, b.max_z)
            || apart(-(foot.x + radius), -b.min_x)
            || apart(-(foot.y + radius), -b.min_y)
            || apart(-(foot.z + radius), -b.min_z);
        if off_box {
            return Ok(true);
        }
        let curve = super::reduce::certified(y.proven_edge(edge))?;
        let (t0, t1) = curve.params();
        Ok(super::carrier_touch::arc_clear_of_ball(
            &curve.carrier().value_view(),
            (t0.without_tangent(), t1.without_tangent()),
            foot,
            radius,
            band,
        ))
    };
    let at = |p: Point3<T>| p.map(T::without_tangent);
    ball_clear_at(y, face, (foot, radius, rho), clear_of, at, band)
}

/// **What a face's reader makes of an end's meeting by its run**
/// ([`joined_on_face`]).
pub(super) enum JoinedRead<T: Real> {
    /// The end vertex's: the face holds the end and the root alike, or
    /// neither, or the root lies in the end's stretch or off the face.
    Vertex,
    /// The run's one root, strictly inside the span at its place, in a
    /// run of the span the face holds or inside the `within` of any
    /// meeting of the span with the boundary: a meeting there, for the
    /// trim to place. A reader that splits there stores it through the
    /// storing door ([`geom_brep::curve_face::StoresCrossing`]).
    Inside(Place<T>),
    /// Not read: its why.
    Refused(CrossWhy),
}

/// **A joined run the stretch reading cannot walk**: one joining several
/// roots, whose far end is a root the meeting does not carry (it carries
/// its first root's place). Where the ball guard does not clear it, the
/// reading refuses it typed, never answers it.
pub(super) const JOINED_RUN_UNWALKED: &str = "a span end's run on the face's carrier that \
     joins several roots has no stretch reading: the meeting carries its first root's place, \
     not the run's far end \
     (work/germ/a-joined-run-to-several-roots-is-not-walked-by-the-stretch-reading)";

/// A joined end's meeting as [`joined_on_face`] reads it: its end, its
/// run on the value channel, whether the run joins several roots, and its
/// one root's place.
pub(super) type JoinedEnd<'a, T> = (
    geom_brep::curve_pair::SpanEnd,
    (<T as Real>::Value, <T as Real>::Value),
    bool,
    &'a Place<T>,
);

/// **An end's meeting by its run, read through `face`'s trim**
/// (`geom_brep::curve_face::OnSpan::Joined`: `end`, `run` and `several`
/// its fields, `place` the meeting's, its one root's). The run is on the
/// face's carrier, so the meeting is the end vertex's wherever no boundary
/// member of the face reaches it ([`run_clear_of_boundary`]).
///
/// Where the boundary may reach the run, the stretch reading reads the
/// face's side of the run's part on the span ([`walk_joined`]), at every
/// parameter the root could be stored at
/// ([`Place::decide_each`]). A solved root is read at its one parameter.
/// A searched root (a ring composite's crossing, a bisected conic root, a
/// line's crossing of a spline chart closed on) is read at every scalar
/// of its bracket (at `f64` two adjacent scalars, or a few, for a steep
/// crossing): the reading they share is every candidate's, and two that
/// differ refuse ([`geom_brep::roots::Unsettled::Reach`],
/// [`every_candidates_walk`]). A root whose candidates lie along a
/// stretch (a ring composite's shallow crossing, its band bracket; a
/// line's cell the search could not close on; a bracket whose ends an
/// enclosure scalar does not order by a few scalars) is read whole
/// ([`Place::decide_bracket`]): it is the run's meeting where one piece
/// of the run holds the whole bracket and its ends stand inside the span
/// (never a joined bracket, whose end is the span's: it reads the vertex
/// or refuses), and otherwise refuses, since which side of the boundary
/// the root stands on is not the same at each candidate. The walk runs on parameters as the search computed them, and
/// only its verdict leaves, a selection that holds no `T`. A meeting
/// inside is handed back as its place, for a reader that splits there to
/// store through the door. A run joining several roots that the guard does not clear
/// refuses as unbuilt ([`JOINED_RUN_UNWALKED`]).
///
/// # Errors
///
/// [`run_clear_of_boundary`]'s and the stretch reading's.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the crossing layer's touch reading,
// carrying the bound to call Walk and the edge prune
pub(super) fn joined_on_face<T: geom_brep::ScalarLanes + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    (end, run, several, place): JoinedEnd<'_, T>,
    band: Band,
) -> Result<JoinedRead<T>, BooleanError> {
    let carrier = span.carrier();
    let ctr = |what: &str| {
        geom_brep::scratch_ctr(&format!(
            "JOINED\t{:?}\t{:?}\t{what}\t-",
            carrier.kind(),
            surface.kind()
        ));
    };
    // cover-reader: prunes — a boundary edge's box clear of the joined run's ball box on one side is clear at once (run_clear_of_boundary, edge_clear_of_ball's reject on the value channel), any other is decided on its arc's floor: a bigger box costs that floor, and refuses only where the edge has no certified curve
    let boxed = |edge| crate::boxes::edge_box(y, edge, crate::boxes::sweep_pad(band));
    if run_clear_of_boundary(y, face, surface, carrier, run, boxed, band)? {
        ctr("vertex-clear");
        return Ok(JoinedRead::Vertex);
    }
    if several {
        ctr("refused-several");
        return Ok(JoinedRead::Refused(CrossWhy::Pose(
            geom_brep::curve_face::PoseRefusal::Unbuilt(geom_brep::curve_face::Route {
                door: geom_brep::curve_face::route(carrier.kind(), surface.kind()).door,
                implemented: false,
                note: JOINED_RUN_UNWALKED,
            }),
        )));
    }
    let reach = |door| {
        Ok(JoinedRead::Refused(CrossWhy::Method {
            door,
            fault: geom_brep::curve_pair::MeetFault::Unsettled(geom_brep::roots::Unsettled::Reach),
        }))
    };
    let door = match place {
        Place::Proposed(found) => found.door(),
        Place::Solved { .. } => geom_brep::curve_face::route(carrier.kind(), surface.kind()).door,
    };
    let each = place.decide_each(|t| walk_joined(y, (face, surface), span, end, (t, t), band));
    // A bracket whose candidates lie along a stretch (a shallow crossing's
    // band bracket) is read whole: the run's piece that holds all of it.
    let walked = match each {
        geom_brep::curve_face::Each::Stretch => place
            .decide_bracket(|bracket| walk_joined(y, (face, surface), span, end, bracket, band)),
        each => every_candidates_walk(each),
    };
    let Some(walked) = walked else {
        ctr("refused-reach");
        return reach(door);
    };
    ctr(match &walked {
        Ok(Ok(true)) => "vertex-walked",
        Ok(Ok(false)) => "inside-walked",
        Ok(Err(_)) => "refused-walk",
        Err(_) => "fault",
    });
    match walked {
        Ok(Ok(true)) => Ok(JoinedRead::Vertex),
        Ok(Ok(false)) => Ok(JoinedRead::Inside(*place)),
        Ok(Err(why)) => Ok(JoinedRead::Refused(why)),
        Err(what) => Err(BooleanError::ClassificationInvariant { what }),
    }
}

/// A joined end's stretch reading as [`walk_joined`] answers it.
type Walked = Result<Result<bool, CrossWhy>, &'static str>;

/// **The one stretch reading every candidate of a joined end's root
/// shares** ([`joined_on_face`], [`geom_brep::curve_face::Each::shared`]),
/// or `None` where they share none.
///
/// A refusal at any candidate is the reading's own. Two definite
/// answers that differ are no answer, as is a root that stands anywhere
/// on a stretch the run holds: where the boundary may reach the run,
/// which side of it the root is on is not the same at every candidate,
/// and the end vertex's answer has no containment after it to refuse it.
fn every_candidates_walk(each: geom_brep::curve_face::Each<Walked>) -> Option<Walked> {
    use geom_brep::curve_face::Shared;
    match each.shared(|walked| match walked {
        Ok(Ok(at)) => Ok(at),
        refused => Err(refused),
    }) {
        Shared::Agreed(at) => Some(Ok(Ok(at))),
        Shared::Refused(refused) => Some(refused),
        Shared::Differ(_) | Shared::Stretch => None,
    }
}

/// **The stretch reading of a joined end's one root in `[lo, hi]`**
/// ([`joined_on_face`]): the run from the end's parameter past the
/// farther of the two, walked
/// ([`super::carrier_touch::Walk::read_run`]); `lo = hi` for a root at
/// one parameter. A root past the run's part on the span, in the end's
/// stretch, or in a piece off the face, is the end vertex's
/// (`Ok(Ok(true))`, the end rule); a root strictly inside the span in a
/// piece the face holds, or inside the `within` of any of the span's
/// meetings with the boundary, is a meeting there (`Ok(Ok(false))`).
/// Every parameter of `[lo, hi]` must stand so in one piece, and `lo` and
/// `hi` inside the span (so every parameter between them is), or the
/// root refuses. That holds of a bracket whose two ends a search decided
/// apart from the span's ends; a ring composite's joined bracket
/// (`Closing::Joined`) keeps the span end as one of its ends, which never
/// reads inside the span, so it reads the vertex's answer or refuses,
/// never a meeting inside
/// (`work/scalar/a-joined-shallow-bracket-wholly-inside-the-face-refuses.md`). A root in a run no placement reads, and a run the
/// reading holds, refuse by `door`'s typed limit; a member the pass
/// cannot read refuses with the pass's own why (`Ok(Err(why))`).
///
/// It answers in types that hold no `T` (a sealed
/// [`geom_brep::curve_face::Selection`]), so a searched root's parameter
/// is read here through its place's door and leaves only as a verdict.
///
/// # Errors
///
/// The walk's kernel fault, by its words (`Err(what)`): the stretch
/// reading refuses only as [`BooleanError::ClassificationInvariant`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the crossing layer's touch reading,
// carrying the bound to call Walk and the edge prune
fn walk_joined<T: geom_brep::ScalarLanes + Bounds>(
    y: &Body<T>,
    (face, surface): (FaceKey, &geom::Surface<T>),
    span: &Span<'_, T>,
    end: geom_brep::curve_pair::SpanEnd,
    (lo, hi): (T, T),
    band: Band,
) -> Result<Result<bool, CrossWhy>, &'static str> {
    use super::stretch_reading::{At, Side};
    let carrier = span.carrier();
    let door = geom_brep::curve_face::route(carrier.kind(), surface.kind()).door;
    let refused = |pose| {
        Ok(Err(CrossWhy::Method {
            door,
            fault: geom_brep::curve_pair::MeetFault::Unsupported { pose },
        }))
    };
    let at = match end {
        geom_brep::curve_pair::SpanEnd::Start => span.params().0,
        geom_brep::curve_pair::SpanEnd::Stop => span.params().1,
    };
    let walked = (at.min(lo), at.max(hi));
    let read = match super::carrier_touch::Walk::read_run(y, face, surface, span, walked, band) {
        Ok(RunOutcome::Read(read)) => read,
        Ok(RunOutcome::Held) => return refused(RUN_ACROSS_THE_TRIM),
        // The pass's own why: the pair reading's refusal of a member.
        Ok(RunOutcome::Unread(why)) => {
            use geom_brep::curve_pair::{MeetFault, MeetKind};
            return Ok(Err(CrossWhy::Method {
                door,
                fault: match why {
                    BoundaryRefusal::Escalated(diag)
                    | BoundaryRefusal::Met(MeetKind::Escalated(diag)) => MeetFault::Escalated(diag),
                    BoundaryRefusal::Met(MeetKind::Touch(diag)) => MeetFault::Touch(diag),
                    BoundaryRefusal::Met(MeetKind::Unread(unread)) => unread.fault(),
                    BoundaryRefusal::Met(MeetKind::Fault { what }) => {
                        MeetFault::Contradiction { readings: what }
                    }
                },
            }));
        }
        Err(BooleanError::ClassificationInvariant { what }) => return Err(what),
        Err(other) => unreachable!(
            "the stretch reading refuses only as a classification invariant: {other:?}"
        ),
    };
    // A root past the run's part on the span is the end's (the end rule),
    // as is one in the end's stretch or in a piece off the face.
    let inside = |t: T| {
        matches!(
            span.place_param(t, band),
            Ok(geom_brep::curve_pair::Place::Inside)
        )
    };
    let toward = read.toward_end((lo, hi), at);
    geom_brep::scratch_ctr(&format!(
        "TOWARD\t{:?}\t{:?}\t{toward:?}\t{:?}",
        carrier.kind(),
        surface.kind(),
        read.at_every((lo, hi))
    ));
    match read.at_every((lo, hi)) {
        At::Past | At::On(Side::End | Side::Out | Side::Clear) => Ok(Ok(true)),
        At::On(Side::In | Side::Meeting) if inside(lo) && inside(hi) => Ok(Ok(false)),
        At::On(Side::In | Side::Meeting) => refused(RUN_ACROSS_THE_TRIM),
        // A root the order cannot place in the run, or in a run no
        // placement reads: never the vertex's.
        At::Unproved | At::On(Side::Unplaced) => refused(RUN_ACROSS_THE_TRIM),
    }
}

/// What the face reading refuses a joined end's meeting as, where the
/// face's boundary reaches the run and the face may hold it
/// ([`joined_on_face`]).
const RUN_ACROSS_THE_TRIM: &str =
    "a span end's meeting by a run on the carrier that the face may hold past the end's stretch";

#[cfg(test)]
#[path = "face_reading_rows.rs"]
mod face_reading_rows;
