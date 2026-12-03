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
//!   root alike, or neither. Where the boundary may reach it, the trim is
//!   not read along the run, and the run's one root is read at its own
//!   place on the span, as it reads with no run ([`joined_on_face`]).
//! - **A window** holds no point of the face when none of its meetings
//!   with the carrier can be: they are localized into clusters by
//!   bisection (`localize`: a first- and a second-order bound on the
//!   distance over each piece, a piece its own ball reads off the face
//!   settled as it is read, halving to the tangency floor), and each
//!   cluster is read by its ball. Let `m` be the cluster's middle, `ℓ`
//!   its reach along the carrier at the carrier's speed bound
//!   (`geom_core::bisect::reach`), and `(dist, foot)` the surface's signed
//!   distance and foot at `C(m)` ([`distance`]). Every meeting the
//!   cluster can hold lies within `ℓ + |dist|` of the foot (the distance
//!   is 1-Lipschitz). That radius, widened by `escalate`, must decide
//!   below the carrier's reach ρ ([`reach`]), and then the ball meets the
//!   carrier in one disc; with every boundary vertex and edge of the face
//!   decided clear of the ball and its foot placed `Out`, the face holds
//!   none of that disc ([`ball_off_face`]). A window any cluster of which
//!   the face may hold, or that does not localize, refuses the reading,
//!   naming the window and its why. A carrier with no distance and foot
//!   (a cone, a spline) refuses every window.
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
    CrossRefusal, CrossWhy, Crossings, JoinedKind, Meeting, MeetingKind, OnSpan, Place, Pose,
    StoreRefusal, Undecided,
};
use geom_brep::curve_pair::Span;
use geom_core::ladder::{Answering, Climb, Rung, climb};
use geom_core::{Band, Bounds, Decide, Margin, Point3, Real, Sign};

pub(super) use geom_brep::curve_face::carrier_distance::{MedialDistance, distance, reach};
use geom_brep::curve_face::carrier_distance::{piece_curl, piece_range, slope_along};

use super::BooleanDecision;
use super::BooleanError;
use super::carrier_touch::{edge_clear_of_ball, gap_clears};
use crate::body::Body;
use crate::contain::{ContainError, CurvedPlacement, FaceContainment};
use crate::entity::FaceKey;
use crate::live::BoundaryMember;
use crate::validate::decide;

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
pub(super) type Store<'a, T> = &'a dyn Fn(&Place<T>) -> Result<(T, Point3<T>), StoreRefusal>;

/// **The face reading of `cross`'s answer for `span` against `face`**
/// (module docs), each meeting strictly inside the span stored by `store`
/// where the reading places it ([`Store`]).
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for a window whose why is a
/// fault; a placement's or a ball's escalation; a stale face.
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
            pose: Pose::Lies, ..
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
    let held = climb(Answering::Any, windows.iter().copied(), |w| {
        Rung::holds(
            window_off_face(y, face, surface, carrier, w.window, band).map(|off| !off),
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
        use geom_brep::curve_pair::{RootPlace, SpanEnd};
        let on =
            |_, run| geom_brep::curve_face::carrier_distance::run_on(surface, carrier, run, band);
        let (t0, t1) = span.params();
        let on_span = match span.place_root(apex.at, on, band) {
            Ok(RootPlace::Inside) => Some(OnSpan::Inside),
            Ok(RootPlace::End(end)) => Some(OnSpan::End(end)),
            Ok(RootPlace::Joined(end)) => {
                let at = match end {
                    SpanEnd::Start => t0,
                    SpanEnd::Stop => t1,
                };
                Some(OnSpan::Joined {
                    end,
                    run: (
                        at.min(apex.at).without_tangent(),
                        at.max(apex.at).without_tangent(),
                    ),
                    several: false,
                })
            }
            Ok(RootPlace::Past) => None,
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
        if let Some(on_span) = on_span {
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
            // ([`Place::decide`]), which stores neither.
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
    let mut windowed = !windows.is_empty();
    let mut out = Vec::with_capacity(meetings.len());
    for m in meetings {
        // An end's meeting by its run is the end vertex's only where the
        // trim reads one side over the whole run ([`joined_on_face`]).
        // Its one root, read at its own place, is a meeting at that place.
        let (on_span, m) = match m.on_span {
            OnSpan::Joined { end, run, several } => {
                let kind = JoinedKind::of(m.kind, pose.as_ref());
                match joined_on_face(y, face, surface, span, (run, several, &m.place), kind, band)?
                {
                    JoinedRead::Vertex => (OnSpan::End(end), m),
                    JoinedRead::Inside(place) => (OnSpan::Inside, Meeting { place, ..m }),
                    JoinedRead::Past => continue,
                    JoinedRead::OffFace => {
                        windowed = true;
                        continue;
                    }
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
                if inside.0.hi() < inside.1.hi()
                    && !window_off_face(y, face, surface, carrier, inside, band)?
                {
                    out.push(FaceMeeting::TouchOnFace(None));
                    break;
                }
                out.push(FaceMeeting::End);
            }
            (OnSpan::Inside, MeetingKind::Touch { arc }) => {
                if !window_off_face(y, face, surface, carrier, arc, band)? {
                    match store(&m.place) {
                        Ok(at) => out.push(FaceMeeting::TouchOnFace(Some(at))),
                        Err(why) => return Ok(FaceCrossings::Unstored(why)),
                    }
                    break;
                }
            }
            (OnSpan::Inside, MeetingKind::Cross) => {
                let (t, p) = match store(&m.place) {
                    Ok(at) => at,
                    Err(why) => return Ok(FaceCrossings::Unstored(why)),
                };
                let placed = place_meeting(y, face_is, face, surface, p, nappe, band)?;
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

/// **The most clusters a window localizes into** ([`window_off_face`]):
/// the most meetings a span of a line or a conic has with these
/// carriers. A conic against a torus is degree 8 in the conic's
/// half-angle tangent, and every other such pair (a line against a
/// torus, any of them against a quadric) is at most 4. A spiric or a
/// spline window meeting the carrier more often than that is not
/// localized, and the window is held. The cap counts clusters, runs of
/// adjacent pieces that do not clear; the halving itself stops at the
/// tangency floor ([`geom_core::bisect::tangency_floor`] of the carrier's
/// reach), and the walk reads within [`geom_core::bisect::PIECE_BUDGET`]
/// pieces, past which the window is held too.
const CLUSTER_BUDGET: usize = 8;

/// **Whether the window `(lo, hi)` of `carrier` holds no point of
/// `face`** (module docs): its meetings with the carrier localized into
/// clusters ([`localize`]), and each cluster read by its ball
/// ([`ball_off_face`]). A cluster reaching `ℓ` about its middle `m`
/// meets the carrier, if at all, within `ℓ + |dist(m)|` of `m`'s foot,
/// and that radius, widened by `escalate`, is its ball's. The window
/// holds no point of the face only when every cluster's ball does: the
/// meetings it can hold lie in the union of the clusters' discs, each off
/// the face. A cluster whose ball does not clear keeps the window
/// (`false`), whatever another read; one whose reading escalated keeps
/// it too, and its escalation is the answer only where no cluster is
/// kept outright. A window the walk cannot localize, and a carrier with
/// no distance and foot here, hold the window (`false`).
///
/// # Errors
///
/// [`ball_off_face`]'s, for a cluster whose ball escalated.
pub(super) fn window_off_face<T: geom_brep::ScalarLanes + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    (lo, hi): (T, T),
    band: Band,
) -> Result<bool, BooleanError> {
    let Some(rho) = reach(surface) else {
        return Ok(false);
    };
    let speed = geom::carrier_speed::speed_range(carrier).1;
    let bend = geom::carrier_speed::curvature_hi(carrier);
    let escalate = T::from_f64(band.escalate());
    // A piece certified off the face by its own ball as it is read, so a
    // stretch beside the carrier that runs off the face is read at its
    // own scale rather than cut to the floor. A refusal in band is no
    // verdict, and leaves the piece to be read finer; a fault stops.
    let piece_off = |(a, b): (T, T)| -> Result<bool, BooleanError> {
        let Some((dist, foot, _)) = distance(surface, carrier.eval(geom::mid_param(a, b))) else {
            return Ok(false);
        };
        let radius = geom_core::bisect::reach(speed, (a, b)) + dist.abs() + escalate;
        match ball_off_face(y, face, foot, radius, rho, band) {
            Ok(off) => Ok(off),
            Err(e) if e.refusal().is_ok() => Ok(false),
            Err(e) => Err(e),
        }
    };
    let Some(clusters) = localize(
        surface,
        carrier,
        (speed, bend),
        rho,
        (lo, hi),
        band,
        piece_off,
    )?
    else {
        return Ok(false);
    };
    // Every cluster off the face, an identity: any cluster not certified
    // off answers `false`, whatever an earlier cluster read ([`climb`],
    // [`Answering::Any`]). A cluster in band is kept by its standing
    // ([`BooleanError::refusal`]), refusing only where every other is off.
    let not_off = climb(Answering::Any, clusters, |(a, b)| {
        let Some((dist, foot, _)) = distance(surface, carrier.eval(geom::mid_param(a, b))) else {
            return Rung::Answers(Ok(()));
        };
        let radius = geom_core::bisect::reach(speed, (a, b)) + dist.abs() + escalate;
        Rung::holds(
            ball_off_face(y, face, foot, radius, rho, band).map(|off| !off),
            (),
            BooleanError::refusal,
        )
    });
    match not_off {
        Climb::Answered { answer, .. } => answer.map(|()| false),
        Climb::Passed => Ok(true),
        Climb::Undecided(e) => Err(e),
    }
}

/// Why a localization stopped before every piece settled.
enum Stopped {
    /// No clusters to answer: a piece with no distance, or more clusters
    /// than [`CLUSTER_BUDGET`].
    Unlocalized,
    /// A fault a piece's ball read.
    Fault(BooleanError),
}

/// **The parameter runs of `(lo, hi)` that may meet the carrier**, in
/// order, the curve's speed and curvature bounds and the carrier's reach
/// given; `None` past the budgets. The window is bisected. A piece
/// reaches at most `ℓ` metres along the curve from its middle `m`
/// ([`geom_core::bisect::reach`] at the speed bound), and it meets the
/// carrier nowhere within `escalate` when a lower bound on `|dist|` over
/// it, less `escalate`, decides positive (`curve_face_window_piece_clear`,
/// in metres): the least of `|dist|`'s range over the piece
/// (`geom_brep::curve_face::carrier_distance::piece_range`, the one home
/// of the bound), its second-order bound taken where the piece is
/// decided clear of the carrier's medial axis
/// (`curve_face_window_piece_off_axis`) and the curve's curvature
/// ([`geom::carrier_speed::curvature_hi`]) is finite: a spline with a
/// crease bounds none, and the 1-Lipschitz bound decides alone.
///
/// Near a tangency the first clears nothing finer than the band; the
/// second clears pieces in proportion to their distance from the touch.
/// A piece neither clears is settled too where `off` certifies it off
/// the face (its own ball's reading, [`window_off_face`]); otherwise it
/// is halved down to the tangency floor of the
/// radius the carrier's level sets part from the curve over (its reach,
/// or on a plane the curve's own radius of curvature; no finite bend sets
/// no floor, and the walk runs to its budget), and the pieces left at the
/// floor run together into clusters.
///
/// # Errors
///
/// `off`'s.
fn localize<T: Decide + Bounds>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    (speed, bend): (geom_core::SupSpeed<T>, T),
    rho: MedialDistance<T>,
    (lo, hi): (T, T),
    band: Band,
    mut off: impl FnMut((T, T)) -> Result<bool, BooleanError>,
) -> Result<Option<Vec<(T, T)>>, BooleanError> {
    use geom_core::bisect::Step;
    let parting = match rho {
        MedialDistance::Bounded(rho) => rho,
        MedialDistance::Unbounded if geom_core::is_finite_length(bend) => T::one() / bend,
        MedialDistance::Unbounded => T::zero(),
    };
    let floor = geom_core::bisect::tangency_floor(parting, band.escalate()).hi();
    let escalate = T::from_f64(band.escalate());
    let mut out: Vec<(T, T)> = Vec::new();
    // Whether a cleared piece came after the last open one: the next open
    // piece starts a cluster.
    let mut broken = true;
    let walk = geom_core::bisect::bisect([(lo, hi)], |(a, b)| {
        let mid = geom::mid_param(a, b);
        let ell = geom_core::bisect::reach(speed, (a, b));
        let Some((dist, _, normal)) = distance(surface, carrier.eval(mid)) else {
            return Step::Stop(Stopped::Unlocalized);
        };
        let curl = piece_curl(rho, bend, dist, ell, |axis_gap| {
            matches!(
                decide(
                    "curve_face_window_piece_off_axis",
                    Margin::of(axis_gap),
                    band
                ),
                Ok(Sign::Positive)
            )
        });
        let (bound, _) = piece_range(dist, slope_along(normal, carrier.deriv(mid)), ell, curl);
        if let Ok(Sign::Positive) = decide(
            "curve_face_window_piece_clear",
            Margin::of(bound - escalate),
            band,
        ) {
            broken = true;
            return Step::Settled;
        }
        match off((a, b)) {
            Ok(true) => {
                broken = true;
                return Step::Settled;
            }
            Ok(false) => {}
            Err(e) => return Step::Stop(Stopped::Fault(e)),
        }
        if ell.hi() > floor {
            return Step::Halve([(a, mid), (mid, b)]);
        }
        match out.last_mut() {
            Some(last) if !broken => last.1 = b,
            _ => {
                if out.len() == CLUSTER_BUDGET {
                    return Step::Stop(Stopped::Unlocalized);
                }
                out.push((a, b));
            }
        }
        broken = false;
        Step::Settled
    });
    match walk {
        Ok(None) => Ok(Some(out)),
        Ok(Some(Stopped::Fault(e))) => Err(e),
        Ok(Some(Stopped::Unlocalized)) | Err(_) => Ok(None),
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
pub(super) fn ball_off_face<T: geom_brep::ScalarLanes + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    foot: Point3<T>,
    radius: T,
    rho: MedialDistance<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    let clear_of = |edge| edge_clear_of_ball(y, edge, foot, radius, band);
    if !ball_clear_of_boundary(y, face, (foot, radius, rho), clear_of, |p| p, band)? {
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
///
/// The ball is at `S`: the face's scalar, or its value channel for a run
/// whose far end a search found ([`run_clear_of_boundary`]). `clear_of`
/// reads an edge against it, and `at` carries a point of the face there.
fn ball_clear_of_boundary<T: Decide, S: Decide>(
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
/// whose padded box (`boxed`, [`crate::boxes::edge_box`]) the ball's padded box is decided clear
/// of on one side is clear at once, with no certified curve read: each
/// side's gap is decided on the value channel less the box's `f64`
/// bound ([`Margin::less`]), and a gap not decided positive (a poison
/// box's infinite or NaN bound among them) leaves the floor to read.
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
        + <T::Value as Real>::from_f64(band.escalate());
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
    ball_clear_of_boundary(y, face, (foot, radius, rho), clear_of, at, band)
}

/// **What a face's reader makes of an end's meeting by its run**
/// ([`joined_on_face`]).
pub(super) enum JoinedRead<T: Real> {
    /// The end vertex's: the face holds the end and the root alike, or
    /// neither.
    Vertex,
    /// The run's one root, read at its own place: strictly inside the
    /// span, at that place, for the trim to place at its point. A reader
    /// that splits there stores it through the storing door
    /// ([`geom_brep::curve_face::StoresCrossing`]).
    Inside(Place<T>),
    /// The run's one root, past the span by its own place: no meeting.
    Past,
    /// The run's one root, unplaced, its window read off the face: no
    /// meeting of the face's, as a window of `cross`'s refusal read off.
    OffFace,
    /// Not read: its why.
    Refused(CrossWhy),
}

/// **An end's meeting by its run, read through `face`'s trim**
/// (`geom_brep::curve_face::OnSpan::Joined`, `run` and `several` its
/// fields, `place` the meeting's). The run is on the face's carrier, so the meeting is the end
/// vertex's wherever no boundary member of the face reaches it
/// ([`run_clear_of_boundary`]).
///
/// Where the boundary may reach the run, the trim is not read along a
/// stretch here, and the run's one root is read at its own place on the
/// span instead, as it reads with no run
/// ([`geom_brep::curve_face::own_place`]): inside the span it is a
/// meeting for the trim to place at its point; past it, none; a window
/// is read off the face ([`window_off_face`]) or refused by its why, as
/// any window of `cross`'s refusal is. A run that joins several roots
/// refuses as a limit: with no run each would read by its own chord, and
/// the run carries no one of them.
///
/// # Errors
///
/// [`run_clear_of_boundary`]'s and [`window_off_face`]'s.
pub(super) fn joined_on_face<T: geom_brep::ScalarLanes + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    (run, several, place): ((T::Value, T::Value), bool, &Place<T>),
    kind: JoinedKind<T>,
    band: Band,
) -> Result<JoinedRead<T>, BooleanError> {
    use geom_brep::curve_face::OwnPlace;
    let carrier = span.carrier();
    let boxed = |edge| crate::boxes::edge_box(y, edge, crate::boxes::sweep_pad(band));
    if run_clear_of_boundary(y, face, surface, carrier, run, boxed, band)? {
        return Ok(JoinedRead::Vertex);
    }
    let refused = |fault| {
        JoinedRead::Refused(CrossWhy::Method {
            door: geom_brep::curve_face::route(carrier.kind(), surface.kind()).door,
            fault,
        })
    };
    Ok(
        match geom_brep::curve_face::own_place(span, place, several, kind, band) {
            OwnPlace::Inside(place) => JoinedRead::Inside(place),
            OwnPlace::Past => JoinedRead::Past,
            OwnPlace::Window(windows, fault) => {
                // Every window off the face, an identity, as
                // `face_crossings` reads a refusal's windows: the first
                // the face may hold refuses, whatever an earlier one read.
                let held = climb(Answering::Any, windows, |window| {
                    Rung::holds(
                        window_off_face(y, face, surface, carrier, window, band).map(|off| !off),
                        (),
                        BooleanError::refusal,
                    )
                });
                match held {
                    Climb::Answered { answer, .. } => answer.map(|()| refused(fault))?,
                    Climb::Undecided(e) => return Err(e),
                    Climb::Passed => JoinedRead::OffFace,
                }
            }
            OwnPlace::Several => refused(geom_brep::curve_pair::MeetFault::Unsupported {
                pose: RUN_ACROSS_THE_TRIM,
            }),
        },
    )
}

/// What the face reading refuses a joined end's meeting as, where the
/// face's boundary may reach a run that joins several roots
/// ([`joined_on_face`]): the trim is not read along a stretch here.
const RUN_ACROSS_THE_TRIM: &str =
    "several roots joined to the span's end by a run the face's boundary may reach";

#[cfg(test)]
#[path = "face_reading_rows.rs"]
mod face_reading_rows;

#[cfg(test)]
#[path = "carrier_touch_rows.rs"]
mod carrier_touch_rows;
