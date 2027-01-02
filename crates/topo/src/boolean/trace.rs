//! **A face's carrier read along a sketch piece** (D10 `[coincidence]`,
//! "Constructing a coincidence"): where a line or a circle in a sketch's
//! plane crosses a face's carrier, in which sense, and the carrier's
//! outward normal there.
//!
//! A trace is the carrier cut by the sketch's plane, in closed form; a
//! piece of the sketch lies in that plane, so where the piece meets the
//! trace is where it meets the carrier. This door reads the piece
//! against the carrier itself, through the curve × face crossing
//! reading ([`geom_brep::curve_face::cross()`]): the pose first (the piece
//! lies on the carrier, passes through a cone's apex, or grazes it), then
//! its meetings, each read for its sense. It reads no face boundary: the
//! trace is the carrier's, past the face's edges.
//!
//! **A cone's carrier is a double cone, and a cone face holds one
//! nappe** of it: the door reads only the nappe the caller names, the
//! face's own ([`face_held`], from the face's corner stations), and drops
//! every meeting decided on the other. A crossing within the band of the
//! apex, where the nappes meet, is on neither alone and refuses
//! [`TraceFault::Apex`]. A face whose corners do not name one nappe is
//! read on the whole double cone.
//!
//! The sense of a crossing is the face's: a piece ENTERS the face's
//! material where it runs against the face's outward normal, and LEAVES
//! where it runs along it. A crossing whose sense the band cannot call,
//! a tangency, or two crossings the band cannot order graze the carrier,
//! and refuse.

use geom::{Curve3, Surface, SurfaceKind};
use geom_brep::Nappe;
use geom_brep::curve_face::{CrossRefusal, CrossWhy, OnSpan, Pose, PoseRefusal, cross};
use geom_brep::curve_pair::{MeetKind, Span, SpanEnd};
use geom_brep::roots::Unsettled;
use geom_core::k_stats::{Pick, steer_at};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, Vec3};

use crate::validate::decide;

geom_core::decisions! {
    /// How a section's piece crosses the planes of its cells.
    pub enum TraceRead {
        /// Which way a piece crosses.
        CrossingSense,
        /// A circle's frame has a length.
        CircleFrame,
        /// A plane misses the carrier.
        PlaneMisses,
        /// Which side of a cone's apex a meeting lies.
        ConeNappe,
    }
}

/// Which way a piece passes a face's carrier at a crossing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Passage {
    /// Into the face's material: against its outward normal.
    Enter,
    /// Out of the face's material: along its outward normal.
    Leave,
}

/// **One crossing of a piece with a face's carrier.**
#[derive(Debug, Clone, Copy)]
pub struct Crossing<T: Real> {
    /// How far along the piece: a length along a line, an angle along
    /// a circle, from the pen.
    pub along: T,
    /// The point.
    pub point: Point3<T>,
    /// Its sense.
    pub passage: Passage,
    /// The face's outward gradient there: the carrier's implicit
    /// gradient with the face's sense folded in, the outward normal's
    /// direction, unnormalized. The trace's tangent there is it turned a
    /// quarter turn in the sketch's plane, and its ratio is all a
    /// heading reads, so no reader divides by its length.
    pub outward: Vec3<T>,
}

/// **Why a piece cannot be read against a carrier.**
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TraceFault {
    /// A carrier with no closed-form section: a spline, an
    /// approximating surface.
    Unsupported {
        /// The carrier's kind.
        carrier: SurfaceKind,
    },
    /// A closed-form carrier whose data bounds no region
    /// ([`Surface::cover`]'s refusal): a datum that is not a finite
    /// number.
    Unbounded {
        /// The carrier's kind.
        carrier: SurfaceKind,
        /// What its cover did not know.
        what: geom::cover::Unknown,
    },
    /// The piece grazes the carrier: a tangency, or a double root.
    Grazing,
    /// The piece crosses the carrier at a cone's apex, where it has no
    /// tangent plane, or within the band of it on a face holding one
    /// nappe, where the band cannot say which nappe the crossing is on.
    Apex,
    /// The piece lies on the carrier.
    OnCarrier,
    /// A sign the band cannot call: the sliver band.
    Escalated(Indeterminate),
    /// A circle whose stated axis and seam name no frame: an axis, or a
    /// seam's part square to it, decided zero or not a finite direction
    /// ([`geom_core::RigidMotion::from_axis_and_reference`]). A length in
    /// the band is [`Self::Escalated`].
    Frame(geom_core::OrthonormalizeError),
    /// A root count the door cannot certify: a root door's own
    /// `Unsettled`, past the two this door names itself (a double root
    /// is [`Self::Grazing`], a root at a cone's apex [`Self::Apex`]).
    /// No document row reaches it: those doors' suites exercise each
    /// cause on the pairs that raise it (a meter or a budget refused, a
    /// count the residual cannot have), and no line or circle in a
    /// sketch plane against a closed-form carrier lands on one.
    Unsettled(Unsettled),
}

impl core::fmt::Display for TraceFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unsupported { carrier } => {
                write!(f, "a {} carrier has no closed-form trace", carrier.name())
            }
            Self::Unbounded { carrier, what } => write!(
                f,
                "the {} carrier bounds no region ({})",
                carrier.name(),
                match what {
                    geom::cover::Unknown::Unbounded => "its locus is unbounded",
                    geom::cover::Unknown::PoisonedNet => "its control net carries poison",
                    geom::cover::Unknown::NonFinite => "a datum of it is not a finite number",
                }
            ),
            Self::Grazing => f.write_str("the piece grazes the carrier"),
            Self::Apex => f.write_str("the piece crosses the cone at its apex"),
            Self::OnCarrier => f.write_str("the piece lies on the carrier"),
            Self::Escalated(diag) => write!(f, "a crossing in the sliver band ({diag})"),
            Self::Unsettled(why) => write!(
                f,
                "a root count the door cannot certify ({})",
                why.sentence()
            ),
            Self::Frame(refusal) => write!(f, "the circle names no frame ({refusal})"),
        }
    }
}

impl core::error::Error for TraceFault {}

/// **A crossing reading's refusal, as the trace's**: its first window's.
/// A pose in band escalates, an unbuilt or a spline arm has no closed-form trace, a
/// meeting reading in band grazes, and a limit is the door's own
/// (a tangency grazes, a root at a cone's apex is the apex's).
///
/// # Panics
///
/// On a kernel fault: the pose's or the method's readings contradict.
fn refused<T: Real>(surface: &Surface<T>, refusal: &CrossRefusal<T>) -> TraceFault {
    use geom_brep::curve_pair::MeetFault;
    let window = refusal.leading();
    match window.why {
        CrossWhy::Pose(PoseRefusal::InBand { diag, .. }) => TraceFault::Escalated(diag.reading()),
        CrossWhy::Pose(PoseRefusal::Unbuilt(_)) => TraceFault::Unsupported {
            carrier: surface.kind(),
        },
        CrossWhy::Pose(PoseRefusal::Meter { row, .. }) => {
            TraceFault::Unsettled(Unsettled::Meter { row })
        }
        // The within-band reader's kernel limit: nothing decides whether
        // the piece lies on the carrier.
        CrossWhy::Pose(PoseRefusal::KernelLimit(_)) => {
            TraceFault::Unsettled(Unsettled::KernelLimit)
        }
        CrossWhy::Pose(PoseRefusal::Fault(what)) => {
            unreachable!("the curve × face pose faulted: {what}")
        }
        CrossWhy::End { diag, .. } => TraceFault::Escalated(diag),
        CrossWhy::Method { fault, .. } => match (fault, fault.kind()) {
            (_, MeetKind::Escalated(diag)) => TraceFault::Escalated(diag),
            (_, MeetKind::Touch(_)) | (MeetFault::Unsettled(Unsettled::Tangency), _) => {
                TraceFault::Grazing
            }
            (MeetFault::Unsettled(Unsettled::AtApex), _) => TraceFault::Apex,
            (MeetFault::Unsettled(why), _) => TraceFault::Unsettled(why),
            (_, MeetKind::Unread(_)) => unreachable!("an unread meeting reading of no limit"),
            (_, MeetKind::Fault { what }) => {
                unreachable!("a curve × face method faulted: {what}")
            }
        },
    }
}

/// **The piece's meetings with the carrier, by the pose first**: one
/// lying on it, through a cone's apex or grazing it refuses; apart, none;
/// otherwise each meeting's parameter and point, ascending, past the
/// ends `skip` names, on the cone's `nappe` where it names one
/// ([`on_nappe`]). A touch decided on the other nappe grazes nothing the
/// face holds.
///
/// A spline carrier refuses [`TraceFault::Unsupported`] before the
/// reading: a crossing's sense is read off the carrier's closed-form
/// outward normal ([`crossing`]), which a spline has none of. C5's line
/// arm reads a line's crossings of a chart with their incidence
/// (`curve_face::OnChart`), which a trace may read the sense off once it
/// reads a spline section at all; until then the trace refuses a spline
/// as it did before the arm.
fn meetings<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
    span: &Span<'_, T>,
    (surface, nappe): (&Surface<T>, Option<Nappe>),
    skip: &[SpanEnd],
    band: Band,
) -> Result<Vec<(T, Point3<T>)>, TraceFault> {
    if matches!(surface, Surface::Nurbs(_) | Surface::Approx(_)) {
        return Err(TraceFault::Unsupported {
            carrier: surface.kind(),
        });
    }
    let found = cross(span, surface, band).map_err(|refusal| refused(surface, &refusal))?;
    let held = |point: Point3<T>| on_nappe((surface, nappe), point, band);
    // A touch is no crossing: it grazes the piece where it is on the
    // span read, and is no meeting there where it is not (at an end the
    // read skips, or a solved one on the nappe the face does not hold).
    let mut grazes = false;
    for m in &found.meetings {
        if matches!(m.kind, geom_brep::curve_face::MeetingKind::Touch { .. })
            && !m.on_span.end().is_some_and(|end| skip.contains(&end))
        {
            grazes |= match m.place.solved() {
                Some((_, point)) => held(point)?,
                None => true,
            };
        }
    }
    match found.pose {
        Pose::Lies(_) => return Err(TraceFault::OnCarrier),
        Pose::Through(_) => return Err(TraceFault::Apex),
        // A spline's touch is one of its isolated meetings.
        Pose::Tangent(_) | Pose::Isolated(_) if grazes => return Err(TraceFault::Grazing),
        // A `Tangent` holds its one touch and no other meeting (C5's
        // curve × face pose, `curve_face::cross::Crossings`): a touch at an
        // end the read skips, which the filter below drops, and anything
        // else the reading held is kept, not dropped here.
        Pose::Tangent(_) | Pose::Apart | Pose::Isolated(_) => {}
    }
    let (t0, t1) = span.params();
    // A piece is cut at the crossing it takes, so each crossing inside the
    // span is read as it is stored: a solved root as it is, a searched one
    // through the storing door. One at an end is at the end's own
    // parameter, with the root's point where it is solved and the end's
    // where it is proposed.
    let at_end = |t: T, place: &geom_brep::curve_face::Place<T>| {
        (
            t,
            place
                .solved()
                .map_or_else(|| span.carrier().eval(t), |(_, point)| point),
        )
    };
    let met: Vec<(T, Point3<T>)> = found
        .meetings
        .into_iter()
        .filter_map(|m| match m.on_span {
            // The placement decided the crossing inside the piece for
            // every candidate within its reach, so the cut reads no more
            // and drops the bound.
            OnSpan::Inside => Some(
                m.place
                    .stored(span, surface, band)
                    .map(|stored| {
                        let (t, p, _) = stored.into_parts();
                        (t, p)
                    })
                    .map_err(|why| unstored(surface, why)),
            ),
            OnSpan::End(end) if skip.contains(&end) => None,
            OnSpan::End(SpanEnd::Stop) => Some(Ok(at_end(t1, &m.place))),
            OnSpan::End(SpanEnd::Start) => Some(Ok(at_end(t0, &m.place))),
            // An end's meeting by a run on the carrier (which is no face):
            // the piece's end stands on the carrier, whether the root the
            // run joins to it lies inside the piece or past that end. It is
            // at the end's own point.
            OnSpan::Joined { end, .. } => match end {
                end if skip.contains(&end) => None,
                SpanEnd::Stop => Some(Ok((t1, span.carrier().eval(t1)))),
                SpanEnd::Start => Some(Ok((t0, span.carrier().eval(t0)))),
            },
        })
        .collect::<Result<_, _>>()?;
    met.into_iter()
        .filter_map(|(t, point)| match held(point) {
            Ok(true) => Some(Ok((t, point))),
            Ok(false) => None,
            Err(fault) => Some(Err(fault)),
        })
        .collect()
}

/// **Whether `point`, a meeting with `surface`, is on the nappe a cone
/// face holds**: its station along the axis from the apex decided at
/// [`TraceRead::ConeNappe`], positive on [`Nappe::Opening`] and negative on
/// [`Nappe::Mirror`]. Every point of any other carrier, or of a cone
/// whose face names no nappe, is held.
///
/// # Errors
///
/// [`TraceFault::Apex`] where the station decides zero: the meeting is
/// within the band of the apex, on both nappes to the band.
/// [`TraceFault::Escalated`] where it is in the sliver band.
fn on_nappe<T: Decide>(
    (surface, nappe): (&Surface<T>, Option<Nappe>),
    point: Point3<T>,
    band: Band,
) -> Result<bool, TraceFault> {
    let (Surface::Cone(cone), Some(nappe)) = (surface, nappe) else {
        return Ok(true);
    };
    let station = (point - cone.apex()).dot(cone.axis());
    match sign_as(TraceRead::ConeNappe, Margin::of(station), band)? {
        Sign::Zero => Err(TraceFault::Apex),
        Sign::Positive => Ok(nappe == Nappe::Opening),
        Sign::Negative => Ok(nappe == Nappe::Mirror),
    }
}

/// **The nappe of its carrier that `face` holds, where the trace reads
/// less than the whole carrier**: a cone face's own nappe, read off its
/// corner stations ([`crate::face_nappe`]), and `None` for every other
/// carrier, which the trace reads whole. A cone face whose corners stand
/// strictly on both sides of its apex holds both nappes, and one whose
/// every corner is at the apex names neither: both read the whole double
/// cone (`None`).
///
/// # Errors
///
/// [`TraceFault::Escalated`] where a corner's station is in the sliver
/// band.
///
/// # Panics
///
/// Where `face` does not resolve in `body`: its caller holds the face it
/// reads.
pub fn face_held<T: Decide>(
    body: &crate::Body<T>,
    face: crate::FaceKey,
    band: Band,
) -> Result<Option<Nappe>, TraceFault> {
    use crate::offset_nappe::NappeRefusal;
    let Some(view) = body.face(face) else {
        #[allow(clippy::panic)]
        {
            panic!("face_held: {face:?} does not resolve")
        }
    };
    if !matches!(view.surface(), Ok(Surface::Cone(_))) {
        return Ok(None);
    }
    match crate::offset_nappe::face_nappe_reading(body, face, band) {
        Ok(nappe) => Ok(Some(nappe)),
        Err(NappeRefusal::Straddles { .. }) => Ok(None),
        Err(NappeRefusal::Escalated(diag)) => Err(TraceFault::Escalated(diag)),
        Err(NappeRefusal::Stale) => unreachable!("{face:?} resolved above"),
    }
}

/// **The storing door's refusal, as the trace's**: a candidate read in
/// the band escalates, one read off its carrier is the door's own limit,
/// and a side of the door that is not built is a carrier the trace does
/// not read at this scalar.
///
/// # Panics
///
/// On a kernel fault: a proposal handed to the door with a span or a
/// surface its searched door does not read.
fn unstored<T: Real>(surface: &Surface<T>, why: geom_brep::curve_face::StoreRefusal) -> TraceFault {
    use geom_brep::curve_face::StoreRefusal;
    use geom_core::solved::Unadmitted;
    match why {
        StoreRefusal::Unadmitted(Unadmitted::Undecided(diag))
        | StoreRefusal::FlatSlope(Some(diag))
        | StoreRefusal::Unbracketed(Some(diag)) => TraceFault::Escalated(diag),
        StoreRefusal::FlatSlope(None) => TraceFault::Unsettled(Unsettled::Tangency),
        StoreRefusal::Unadmitted(Unadmitted::Off { row, .. }) => {
            TraceFault::Unsettled(Unsettled::Meter { row })
        }
        StoreRefusal::Unadmitted(Unadmitted::Unbounded { .. }) => {
            TraceFault::Unsettled(Unsettled::Reach)
        }
        StoreRefusal::NoFoot | StoreRefusal::NotBuilt { .. } => TraceFault::Unsupported {
            carrier: surface.kind(),
        },
        StoreRefusal::Desync => {
            unreachable!("a crossing's proposal was stored against another span or surface")
        }
        StoreRefusal::Unadmitted(Unadmitted::Outside { .. }) | StoreRefusal::Unbracketed(None) => {
            unreachable!("{}", StoreRefusal::UNHELD)
        }
    }
}

fn sign_as<N: geom_core::decision::Names>(
    name: N,
    margin: Margin<impl Decide>,
    band: Band,
) -> Result<Sign, TraceFault> {
    decide(name, margin, band).map_err(|e| TraceFault::Escalated(N::erase(e)))
}

/// **The crossings of `ray` with `surface`**, nearest first, each ahead of
/// its start. Its `dir` is unit; `reach` is a length the size of the
/// scene the piece runs through, the run the crossing reading reads, and
/// each crossing's sense is levered at that run's reach from it.
/// `sense` is the face's orientation sense, and `nappe` the nappe of a
/// cone the face holds ([`face_held`]; `None` reads the whole carrier).
///
/// # Errors
///
/// [`TraceFault`].
pub fn ray_crossings<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
    surface: &Surface<T>,
    sense: geom_brep::FaceSense,
    nappe: Option<Nappe>,
    ray: &geom::Ray<T>,
    reach: T,
    band: Band,
) -> Result<Vec<Crossing<T>>, TraceFault> {
    let dir = ray.line().dir.get();
    let carrier = Curve3::Line(ray.line());
    let params = (ray.start(), ray.from_start(reach));
    let ends = (ray.start_point(), ray.start_point() + dir * reach);
    let span = Span::new(&carrier, params);
    meetings(&span, (surface, nappe), &[SpanEnd::Start], band)?
        .into_iter()
        .map(|(t, point)| {
            // cover-reader: two-sided — the scene run's reach from a crossing, read from below, levers the crossing sense, a definite sign the passage and Zero a refused graze: a segment's cover is exact, so a looser one could only lengthen the arm and read a passage sooner
            let arm = crate::cover::piece_reach_bounds(&carrier, params, ends, point).below();
            crossing(surface, sense, t, point, dir, arm, band)
        })
        .collect()
}

/// The halvings of a run a piece's taken crossing is searched past a
/// refusal over ([`taken_over`]): enough to close a run of the session
/// box to well under the band.
///
/// All of them run, and the longest prefix they reach a reading at is the
/// one the crossing is taken from.
// work-bound: unspendable — every halving is made, and the prefix that the crossing is taken from turns on how many
const TAKEN_HALVINGS: u32 = 64;

/// **The crossings a piece reads up to the one it takes, and no
/// further** (DESIGN `[placement]`: a trace decides nothing past the
/// crossing a piece takes): `read(run, whole)` reads the piece's
/// crossings over its first `run`, `whole` where that is all of it, and
/// `taken` names the one the piece takes among them.
///
/// The run is read whole first, for where the crossings are. Where it
/// refuses, the longest prefix of it found to read is: a refusal past the
/// crossing the piece takes refuses nothing. Where the piece takes one,
/// the answer is the read over the run to halfway to the next crossing
/// (or to the run's end): every decision it makes is one the piece takes,
/// plus the one order decision separating it from the next, levered over
/// the run drawn plus that gap. Where it takes none, the whole run's
/// crossings, for their count.
///
/// Two known limits; neither moves the crossing a piece takes:
///
/// - **The halving assumes the readable prefixes are nested**: that a
///   prefix reads wherever a longer one does. A short prefix whose stop
///   end falls in band of a crossing can refuse where a longer one reads,
///   and the halving then settles on a shorter prefix than the longest,
///   or none, and refuses the whole run's fault where a longer prefix
///   held the crossing taken.
/// - **The separating read skips its stop end**, as every prefix read
///   does: a crossing exactly at the midpoint between the taken one and
///   the next is not a meeting of that read. The two reads place their
///   crossings on the same carrier with the same method, so the midpoint
///   stands half a decided gap from each; a crossing there would be one
///   the whole read did not place between them.
///
/// # Errors
///
/// The whole run's refusal, where no prefix holds the crossing the piece
/// takes; the final read's own.
fn taken_over<T: Decide>(
    run: T,
    read: impl Fn(T, bool) -> Result<Vec<Crossing<T>>, TraceFault>,
    taken: impl Fn(&[Crossing<T>]) -> Option<usize>,
) -> Result<Vec<Crossing<T>>, TraceFault> {
    let two = T::one() + T::one();
    let (found, read_to, whole) = match read(run, true) {
        Ok(all) => (all, run, true),
        Err(fault) => {
            let (mut lo, mut hi, mut best) = (T::zero(), run, None);
            for _ in 0..TAKEN_HALVINGS {
                let mid = (lo + hi) / two;
                match read(mid, false) {
                    Ok(found) => {
                        best = Some((found, mid));
                        lo = mid;
                    }
                    Err(_) => hi = mid,
                }
            }
            match best {
                Some((found, at)) if taken(&found).is_some() => (found, at, false),
                _ => return Err(fault),
            }
        }
    };
    let Some(k) = taken(&found) else {
        return Ok(found);
    };
    match found.get(k + 1) {
        Some(next) => read((found[k].along + next.along) / two, false),
        None => read(read_to, whole),
    }
}

/// **[`ray_crossings`] up to the crossing the piece takes**
/// ([`taken_over`]): `reach` the run it reads for where its crossings
/// are, and each crossing levered at its read run's reach from it.
///
/// # Errors
///
/// [`TraceFault`], past no crossing the piece takes.
pub fn ray_crossings_to<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
    surface: &Surface<T>,
    sense: geom_brep::FaceSense,
    nappe: Option<Nappe>,
    ray: &geom::Ray<T>,
    reach: T,
    band: Band,
    taken: impl Fn(&[Crossing<T>]) -> Option<usize>,
) -> Result<Vec<Crossing<T>>, TraceFault> {
    let dir = ray.line().dir.get();
    let carrier = Curve3::Line(ray.line());
    let read = |run: T, whole: bool| {
        let params = (ray.start(), ray.from_start(run));
        let ends = (ray.start_point(), ray.start_point() + dir * run);
        // cover-reader: two-sided — the read run's reach from a crossing, read from below, levers the crossing sense, a definite sign the passage and Zero a refused graze: a segment's cover is exact, so a looser one could only lengthen the arm and read a passage sooner
        let arm = |point| crate::cover::piece_reach_bounds(&carrier, params, ends, point).below();
        let span = Span::new(&carrier, params);
        let skip: &[SpanEnd] = if whole {
            &[SpanEnd::Start]
        } else {
            &[SpanEnd::Start, SpanEnd::Stop]
        };
        meetings(&span, (surface, nappe), skip, band)?
            .into_iter()
            .map(|(t, point)| crossing(surface, sense, t, point, dir, arm(point), band))
            .collect()
    };
    taken_over(reach, read, taken)
}

/// **The frame a circle's stated axis and seam name, decided**: each is
/// decided a direction at `TraceRead::CircleFrame`, the axis over its length
/// and the seam's part square to it over its own, and the frame is the
/// one they state ([`geom_core::RigidMotion::from_axis_and_reference`]):
/// where both are certified points it is minted at `f64` and read by
/// its enclosure (DESIGN `[scalars]`).
///
/// # Errors
///
/// [`TraceFault::Frame`] where either is decided to name no direction
/// (a length decided zero, past the format, or not finite);
/// [`TraceFault::Escalated`] where a length is in the band.
fn circle_frame<T: Decide>(
    (center, axis, u_ref): (Point3<T>, Vec3<T>, Vec3<T>),
    band: Band,
) -> Result<geom::Frame<T>, TraceFault> {
    geom_core::RigidMotion::from_axis_and_reference(
        center,
        axis,
        u_ref,
        TraceRead::CircleFrame,
        band,
    )
    .map(|motion| geom::Frame::of_motion(&motion))
    .map_err(|refusal| match refusal.error {
        // An in-band length is the band's, as every other sign the trace
        // cannot call is: one spelling of undecided.
        geom_core::UnitVec3Error::Escalated(diag) => TraceFault::Escalated(diag),
        _ => TraceFault::Frame(refusal),
    })
}

/// **The crossings of the circle about `center` in the plane normal to
/// `axis`, starting at `center + radial` and turning right-handed about
/// `axis`, with `surface`, up to the crossing the piece takes**
/// ([`taken_over`]): each strictly past the start and short of a whole
/// turn on, nearest first, the whole turn read for where they are, and
/// each crossing levered at its read arc's reach from it. `radial` is
/// square to `axis`, and its length is the radius. A `taken` that takes
/// none reads the whole turn's crossings. `sense` and `nappe` are
/// [`ray_crossings`]'s.
///
/// The frame is decided first ([`circle_frame`]), so a seam on the
/// centre, or one whose length the format cannot square, refuses there,
/// as no frame. The radius is minted after it ([`geom_core::Size::new`])
/// as `radial`'s reach along the seam the frame decided, `radial · û`:
/// in the plane, whatever part of `radial` lies along the axis.
///
/// # Errors
///
/// [`TraceFault`], past no crossing the piece takes.
///
/// # Panics
///
/// Where the radius's mint refuses: the frame decided `radial`'s part
/// in the plane a finite direction whose square neither overflows nor
/// underflows, and `radial · û` is that part's length, so it is finite
/// and positive at a point, and an enclosure of it reaches zero
/// throughout only if the frame's decision did not hold. A refusal is a
/// kernel defect.
pub fn circle_crossings_to<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
    surface: &Surface<T>,
    sense: geom_brep::FaceSense,
    nappe: Option<Nappe>,
    (center, axis, radial): (Point3<T>, Vec3<T>, Vec3<T>),
    band: Band,
    taken: impl Fn(&[Crossing<T>]) -> Option<usize>,
) -> Result<Vec<Crossing<T>>, TraceFault> {
    let frame = circle_frame((center, axis, radial), band)?;
    let radius = match geom_core::Size::new(radial.dot(frame.u_ref())) {
        Ok(radius) => radius,
        #[allow(clippy::panic)]
        Err(refusal) => panic!(
            "circle_crossings_to: the seam the frame decided a direction reaches no size \
             along it ({refusal}): the frame refuses a seam it cannot square"
        ),
    };
    let (u_ref, v_ref) = (frame.u_ref(), frame.v_ref());
    let tau = geom::conic_period::<T>().length();
    let carrier = Curve3::Circle(geom::Circle::new(frame, radius));
    let read = |run: T, _whole: bool| {
        let span = Span::new(&carrier, (T::zero(), run));
        meetings(
            &span,
            (surface, nappe),
            &[SpanEnd::Start, SpanEnd::Stop],
            band,
        )?
        .into_iter()
        .map(|(theta, point)| {
            let (s, c) = theta.sin_cos();
            let velocity = v_ref * c - u_ref * s;
            crossing(
                surface,
                sense,
                theta,
                point,
                velocity,
                arc_reach(&span, point),
                band,
            )
        })
        .collect()
    };
    taken_over(tau, read, taken)
}

/// **The lever a crossing on an arc is read at: the read arc's reach
/// from the crossing**, from below ([`crate::cover::piece_reach_bounds`]).
/// Never more: a lever past the reach (the circle's diameter, or the
/// arc's reach from its start) would read a definite passage the arc's
/// own run does not carry. The pose screens of a circle against an
/// analytic surface refuse every pose found where that would move a
/// verdict through the door, so this lever has its own row.
fn arc_reach<T: Decide>(arc: &Span<'_, T>, point: Point3<T>) -> geom_core::Lever<T> {
    let (t0, t1) = arc.params();
    let ends = (arc.carrier().eval(t0), arc.carrier().eval(t1));
    // cover-reader: two-sided — circle_crossings_to's lever: the read arc's reach from a crossing, read from below, levers the crossing sense, a definite sign the passage and Zero a refused graze: a circle arc's cover is exact, so a looser one could only lengthen the arm and read a passage sooner
    crate::cover::piece_reach_bounds(arc.carrier(), (t0, t1), ends, point).below()
}

/// One crossing at `point`, `along` the piece, its sense read off the
/// piece's unit `velocity` against the outward normal: the cosine
/// between them, the outward gradient's component along the velocity
/// over its length. The cosine is read at `point`, and its definite
/// sign is the passage (a Zero refuses as a graze), so `lever` is the
/// piece's reach from `point`, from below
/// ([`crate::cover::piece_reach_bounds`]).
fn crossing<T: Decide>(
    surface: &Surface<T>,
    sense: geom_brep::FaceSense,
    along: T,
    point: Point3<T>,
    velocity: Vec3<T>,
    lever: geom_core::Lever<T>,
    band: Band,
) -> Result<Crossing<T>, TraceFault> {
    let outward = crate::face_normal::surface_outward_normal(surface, point, sense).vec();
    let passage = match sign_as(
        TraceRead::CrossingSense,
        Margin::levered(outward.dot(velocity) / outward.norm(), lever),
        band,
    )? {
        Sign::Negative => Passage::Enter,
        Sign::Positive => Passage::Leave,
        Sign::Zero => return Err(TraceFault::Grazing),
    };
    Ok(Crossing {
        along,
        point,
        passage,
        outward,
    })
}

/// **By how much a plane is past any meeting with a plane carrier in the
/// session box**: the carrier through `frame`'s origin `o` with normal `n`,
/// against the plane through `point` with unit `normal`.
///
/// If the two meet at `x`, then `(o − point)·n = (x − point)·n`, and
/// `x − point` is square to `normal`, so only the part of `n` square to
/// `normal`, `|n × normal|` long, counts in it:
/// `|(o − point)·n| ≤ |n × normal|·|x − point|`. For an `x` in the box
/// `|x − point|` is at most [`swing`]'s arm, so past that the two do not
/// meet there. Positive is past it.
///
/// It does not move with where the carrier stores `o` along itself, for
/// `(o − point)·n` does not.
fn past_plane<T: Decide>(frame: &geom::Frame<T>, point: Point3<T>, normal: Vec3<T>) -> T {
    let n = frame.axis();
    geom::plane_offset(frame.origin(), n, point).abs() - swing(n.cross(normal).norm(), point)
}

/// **[`past_plane`], of a cylinder** of radius `r` about the line through
/// `frame`'s origin along its axis `a`.
///
/// A point of it is `x = point + q + t a + r u`, where `q` runs from
/// `point` to the axis square to it and `u` is a unit vector square to
/// `a`. Both are square to `a`, so `t = (x − point)·a` and
/// `|t| ≤ |x − point|`. If the plane holds `x`, then
/// `q·normal = −t(a·normal) − r(u·normal)`, so
/// `|q·normal| ≤ |a·normal|·|x − point| + r`.
fn past_cylinder<T: Decide>(
    frame: &geom::Frame<T>,
    radius: geom::Radius<T>,
    point: Point3<T>,
    normal: Vec3<T>,
) -> T {
    let (origin, axis) = (frame.origin(), frame.axis());
    let lean = axis.dot(normal);
    let foot = geom::plane_offset(point, normal, origin) - (origin - point).dot(axis) * lean;
    foot.abs() - radius.get() - swing(lean.abs(), point)
}

/// What a lean of sine `lean` about `point` covers over the session box:
/// it, over the farthest any point of the box is from `point`
/// ([`geom_core::Lever::session_box_from`]).
fn swing<T: Decide>(lean: T, point: Point3<T>) -> T {
    Margin::levered(lean, geom_core::Lever::session_box_from(point)).value()
}

/// **Whether the plane through `point` with unit `normal` is shown to
/// miss `surface`**: `true` grants that they do not meet in the session
/// box, and `false` grants nothing.
///
/// It is asked for the reason of a refusal, once a piece is read to take no
/// crossing of the carrier, and never in place of that reading. So it is
/// read off the log ([`geom_core::k_stats::steer_at`], ledger row F90).
///
/// A plane or a cylinder is missed past every meeting the box could hold
/// ([`past_plane`], [`past_cylinder`]), and a sphere or a torus where the
/// plane stands past the carrier's cover ([`Surface::cover`]) along the
/// normal. A cone is never shown to be missed: its carrier is double
/// whichever nappe the face holds.
///
/// **The box is the one of the coordinates `surface` and `point` are
/// written in**, a body's own, which a map may carry elsewhere in its
/// space. That is enough for what it words: a piece is certified in its
/// sketch's own coordinates, inside the box there, so it ends within `√2`
/// of the box's half side of the sketch's origin, which is `point`. The
/// arm here is at least `√3` of it, wherever `point` is.
///
/// # Errors
///
/// [`TraceFault::Unsupported`] for a carrier with no closed form, and
/// [`TraceFault::Unbounded`] for a sphere or a torus whose data bounds no
/// region.
pub fn plane_misses<T: Decide>(
    surface: &Surface<T>,
    point: Point3<T>,
    normal: Vec3<T>,
    band: Band,
) -> Result<bool, TraceFault> {
    let past = match surface {
        Surface::Plane { frame } => past_plane(frame, point, normal),
        Surface::Cylinder { frame, radius } => past_cylinder(frame, *radius, point, normal),
        Surface::Sphere { .. } | Surface::Torus { .. } => {
            let cover = surface.cover().map_err(|refusal| {
                let (_, what) = refusal.unknowns()[0];
                TraceFault::Unbounded {
                    carrier: surface.kind(),
                    what,
                }
            })?;
            let (lo, hi) = cover.range_along(point, normal);
            (T::zero() - hi).max(lo)
        }
        Surface::Cone(_) => return Ok(false),
        Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => {
            return Err(TraceFault::Unsupported {
                carrier: surface.kind(),
            });
        }
    };
    Ok(steer_at(TraceRead::PlaneMisses, Margin::of(past), "F90", band) == Pick::Positive)
}

#[cfg(test)]
mod past_meeting_rows {
    //! The admission floor's family at a plane's distance past a
    //! meeting (the geom-core
    //! README, "Float rounding"), on the harness and draws of
    //! [`crate::admission_family_rows`].
    use super::{past_cylinder, past_plane};
    use crate::admission_family_rows::{admits, floor, point, vector};
    use geom::Surface;
    use geom_core::test_support::RawEnds;
    use geom_core::{Decide, Interval, Vec3};
    use test_utils::admission::{
        Draw, Held, Reading, at_corners, family, in_the_box, up_to_the_box,
    };

    /// **By how much a sketch's plane is past any meeting with a plane and
    /// with a cylinder** ([`past_plane`], [`past_cylinder`]): the carrier
    /// through `q` along `b` (the cylinder of radius `l0`), the plane
    /// through `p` with normal `a`.
    fn past_meetings<T: Decide>(d: &Draw) -> Vec<T> {
        let axis = Vec3::new(d.b[0], d.b[1], d.b[2]);
        let frame = geom::Frame::new(point::<f64>(d.q), axis, axis.orthonormal_basis().0);
        let wall: Surface<T> = Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(d.lengths[0], geom_core::Tol::witness()),
        }
        .fixture_at(geom_core::lift::Stated(T::from_f64));
        let Surface::Cylinder { frame, radius } = &wall else {
            unreachable!("a cylinder restated is one")
        };
        let (at, normal) = (point(d.p), vector(d.a));
        vec![
            past_plane(frame, at, normal),
            past_cylinder(frame, *radius, at, normal),
        ]
    }

    /// **The family holds the floor at the diagonal**, so a far cylinder's
    /// distance less its radius, two lengths of the carrier's own size that
    /// cancel where the plane grazes the wall, is read on the right side of
    /// the band for every carrier the session-box door admits.
    #[test]
    fn the_past_meeting_family_holds_its_reading_within_the_floor_at_the_diagonal() {
        let f = floor();
        let lengths = |rng: &mut test_utils::fuzz::Rng| [rng.log_uniform(1e-3, 1e3), 0.0, 0.0];
        let radii = |[radius, _, _]: [f64; 3]| [0.0, radius];
        let held = |d: &Draw| -> Vec<Reading> {
            past_meetings::<f64>(d)
                .into_iter()
                .zip(past_meetings::<Interval>(d))
                .map(|(value, e)| Reading {
                    value,
                    lo: e.lo(),
                    hi: e.hi(),
                })
                .collect()
        };
        family(
            &f,
            "past a meeting in the box",
            Held::ToTheBudget,
            lengths,
            |rng, l| at_corners(&f, &admits, rng, l, radii(l)),
            held,
        );
        family(
            &f,
            "past a meeting in the box, in the box",
            Held::ToTheBudget,
            up_to_the_box(lengths),
            |rng, l| in_the_box(&f, &admits, rng, l, radii(l)),
            held,
        );
    }
}

#[cfg(test)]
mod arc_reach_rows {
    use super::arc_reach;
    use geom::Curve3;
    use geom_core::{Point3, Vec3};

    /// **An arc's lever is its reach from the crossing, not more.** A
    /// circle of radius 10 read from `θ = −1` over `π/2 + 1`, to the top,
    /// with a crossing at `θ = 0`: the arc reaches `10·√2` from the
    /// crossing (its top), against `19.2` from its start and `20` across
    /// the circle. The lever is read from below, so it stands at or under
    /// the densely sampled reach, and on a circle within a part in 10⁶ of
    /// it.
    #[test]
    fn an_arcs_lever_is_its_reach_from_the_crossing() {
        let r = 10.0_f64;
        let start = -1.0_f64;
        let u = Vec3::new(start.cos(), start.sin(), 0.0);
        let carrier = Curve3::Circle(geom::Circle::new(
            geom::Frame::new(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), u),
            geom_core::Size::fixture(r),
        ));
        let run = core::f64::consts::FRAC_PI_2 + 1.0;
        let arc = geom_brep::curve_pair::Span::new(&carrier, (0.0, run));
        let crossing = Point3::new(r, 0.0, 0.0);
        assert!(carrier.eval(1.0).distance(crossing) < 1e-12);
        let sampled = (0..=100_000)
            .map(|k| {
                carrier
                    .eval(run * f64::from(k) / 100_000.0)
                    .distance(crossing)
            })
            .fold(0.0, f64::max);
        assert!((sampled - r * 2.0_f64.sqrt()).abs() < 1e-6, "{sampled}");
        let lever = arc_reach(&arc, crossing).length();
        assert!(
            lever <= sampled + 1e-12 && lever > sampled * (1.0 - 1e-6),
            "the lever {lever} is the reach from the crossing, {sampled}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod nappe_rows {
    //! **A cone face's trace is its own nappe's**: the probe of a triangle
    //! `(0,0)-(1,1)-(0,1)` revolved about `y`, read on the plane through
    //! its axis, its apex at the origin and its half-angle `π/4`, so its
    //! trace is the lines `y = ±x`, the face's nappe the half `y > 0`.
    use super::{
        Crossing, Passage, TraceFault, circle_crossings_to, face_held, on_nappe, ray_crossings,
    };
    use geom::Surface;
    use geom_brep::{FaceSense, Nappe};
    use geom_core::{Band, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn cone() -> Surface<f64> {
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ))
    }

    /// A line from `(-2, y, z)` along `+x`, read 4 long on the cone's
    /// `nappe`.
    fn along_x(nappe: Option<Nappe>, y: f64, z: f64) -> Result<Vec<Crossing<f64>>, TraceFault> {
        ray_crossings(
            &cone(),
            FaceSense::ALONG,
            nappe,
            &geom::Ray::new(
                Point3::new(-2.0, y, z),
                geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
            ),
            4.0,
            band(),
        )
    }

    fn xs(found: &[Crossing<f64>]) -> Vec<f64> {
        found.iter().map(|c| c.point.x).collect()
    }

    fn near(got: &[f64], want: &[f64], what: &str) {
        assert!(
            got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() <= 1e-12),
            "{what}: {got:?} against {want:?}"
        );
    }

    /// **A line past the apex finds none; the face's own nappe still
    /// finds its two.** Above the apex the line enters at `x = −1/2` and
    /// leaves at `1/2`; below it, on the nappe the face does not hold, it
    /// finds nothing. A face on the other nappe reads the mirror image,
    /// and one naming no nappe reads the whole double cone.
    #[test]
    fn a_line_past_a_cones_apex_crosses_no_phantom_nappe() {
        let above = along_x(Some(Nappe::Opening), 0.5, 0.0).expect("above the apex");
        near(&xs(&above), &[-0.5, 0.5], "the face's nappe");
        assert_eq!(
            above.iter().map(|c| c.passage).collect::<Vec<_>>(),
            [Passage::Enter, Passage::Leave],
            "into the cone's material and out"
        );
        let past = along_x(Some(Nappe::Opening), -0.5, 0.0).expect("past the apex");
        assert!(past.is_empty(), "the phantom nappe: {past:?}");
        let mirror_above = along_x(Some(Nappe::Mirror), 0.5, 0.0).expect("a mirror face");
        assert!(mirror_above.is_empty(), "{mirror_above:?}");
        let mirror_below = along_x(Some(Nappe::Mirror), -0.5, 0.0).expect("a mirror face");
        near(&xs(&mirror_below), &[-0.5, 0.5], "the mirror face's nappe");
        for y in [0.5, -0.5] {
            let whole = along_x(None, y, 0.0).expect("the whole carrier");
            near(&xs(&whole), &[-0.5, 0.5], "the double cone");
        }
    }

    /// **A circle crossing only the other nappe finds none**: about
    /// `(0, −2)` of radius `3/2`, it crosses each line of the mirror
    /// nappe's trace twice, at `|x| = (4 ± √2)/4`, and the opening nappe's
    /// not at all.
    #[test]
    fn a_circle_on_the_other_nappe_finds_none() {
        let turn = |nappe| {
            circle_crossings_to(
                &cone(),
                FaceSense::ALONG,
                nappe,
                (
                    Point3::new(0.0, -2.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.5, 0.0, 0.0),
                ),
                band(),
                |_| None,
            )
        };
        let opening = turn(Some(Nappe::Opening)).expect("the opening face");
        assert!(opening.is_empty(), "{opening:?}");
        let mirror = turn(Some(Nappe::Mirror)).expect("the mirror face");
        let mut got: Vec<f64> = xs(&mirror).iter().map(|x| x.abs()).collect();
        got.sort_by(f64::total_cmp);
        let (lo, hi) = ((4.0 - 2.0_f64.sqrt()) / 4.0, (4.0 + 2.0_f64.sqrt()) / 4.0);
        near(&got, &[lo, lo, hi, hi], "the mirror nappe's four");
    }

    /// **A graze of the other nappe grazes nothing the face holds.** On
    /// the plane `z = 1/2` the trace is the hyperbola `x² + 1/4 = y²`,
    /// one branch on each nappe, and the line `y = −1/2` touches the
    /// mirror's at `x = 0`: the opening face finds none there, and the
    /// mirror face refuses the graze, as the opening face does at
    /// `y = 1/2`.
    #[test]
    fn a_graze_of_the_other_nappe_is_no_graze() {
        let past = along_x(Some(Nappe::Opening), -0.5, 0.5).expect("past the apex");
        assert!(past.is_empty(), "{past:?}");
        let mirror = along_x(Some(Nappe::Mirror), -0.5, 0.5);
        assert!(matches!(mirror, Err(TraceFault::Grazing)), "{mirror:?}");
        let above = along_x(Some(Nappe::Opening), 0.5, 0.5);
        assert!(matches!(above, Err(TraceFault::Grazing)), "{above:?}");
    }

    /// **A meeting within the band of the apex is on neither nappe
    /// alone**, and refuses as the apex. A line a quarter of the
    /// coincidence band above it is refused there by the crossing
    /// reading's own apex screen, ahead of the nappe's: the nappe's rule
    /// is read on such a point directly, and a point off the band on
    /// either side is placed.
    #[test]
    fn a_crossing_at_the_apex_refuses_on_a_nappe() {
        let eta = band().zero() / 4.0;
        let got = along_x(Some(Nappe::Opening), eta, 0.0);
        assert!(matches!(got, Err(TraceFault::Apex)), "{got:?}");
        let on = |y: f64| {
            on_nappe(
                (&cone(), Some(Nappe::Opening)),
                Point3::new(y, y, 0.0),
                band(),
            )
        };
        assert_eq!(on(eta), Err(TraceFault::Apex), "within the band");
        assert_eq!(on(0.5), Ok(true), "the face's nappe");
        assert_eq!(on(-0.5), Ok(false), "the other nappe");
    }

    /// **A cone face's nappe is read off its corners**: a cap above its
    /// apex and a frustum band above it hold the opening nappe, and a
    /// plane face reads its whole carrier.
    #[test]
    fn a_cone_faces_held_nappe_is_its_own() {
        let tol = Tol::witness();
        let (cap, cone) = crate::test_support_fixtures::cone_cap(0.4, 1.0, tol);
        assert_eq!(face_held(&cap, cone, band()), Ok(Some(Nappe::Opening)));
        let (frustum, band_face) = crate::test_support_fixtures::seamless_cone_band(1.0, 2.0, tol);
        assert_eq!(
            face_held(&frustum, band_face, band()),
            Ok(Some(Nappe::Opening))
        );
        let disc = cap
            .faces()
            .map(|(f, _)| f)
            .find(|&f| f != cone)
            .expect("the cap's disc");
        assert_eq!(face_held(&cap, disc, band()), Ok(None));
    }
}
