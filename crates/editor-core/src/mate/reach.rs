//! **A mated part's extent, as a lever reads it** — the part's REACH,
//! the body term of the lever a mate's angular decisions turn on.
//!
//! A parallelism verdict is consumed as "the separation is constant
//! across the parts", so its margin is `sin θ · L` where `L` is the
//! length the two parts span together from the datum. [`body_reach`]
//! answers the body term, and [`part_reach`] the solve's reading of it
//! over an evaluated body (the fold reads the copy's own geometry), in
//! the part's own coordinates.
//!
//! # What "reach" is
//!
//! [`body_reach`] answers `R`, an UPPER bound on the distance from the
//! part-local origin to any point of the body, at the body's own
//! scalar `T` — the evaluation reads it back as an `f64` upper bound
//! where it holds the ratified compound (`eval`'s `EvalScalar`, the
//! bracket's `hi`). It is the maximum over the body's faces of each
//! face's farthest distance from the origin as its cover reads it
//! (`topo`'s reading of the region a face can occupy,
//! [`topo::face_cover`]), the measure site's own [`reach_of`].
//!
//! Over-refusal is the safe direction, so every bound is an upper
//! one and none is dropped: a face with no cover refuses typed
//! ([`ReachRefusal::FaceUnbounded`]), never a guess; a face whose
//! surface key does not resolve is a malformed body and refuses in
//! that voice ([`ReachRefusal::MalformedBody`]); a bound that reads
//! back non-finite refuses where it is read.

use crate::Said;
use crate::say;
use geom_core::{Affine3, Band, Decide, Point3};
use topo::Body;
use topo::entity::FaceKey;

use crate::eval::measure::{far_from, reach_of};

/// Why a part's reach is not in hand. Named
/// against the part alone; the solve carries it beside the instance
/// it was asking for ([`super::LeverRefusal::Reach`]).
///
/// Displayed as a predicate of the part, after the subject the
/// carrier names (`instance 6's part …`): each sentence ends on its
/// recourse, on the kernel-defect ending where only a malformed body
/// reaches the arm, or on "no way through" where the kernel has no
/// bound to state.
#[derive(Debug, Clone, PartialEq)]
pub enum ReachRefusal {
    /// The part does not resolve: the evaluation layer's own typed
    /// cause, unaltered.
    PartUnresolved {
        /// The resolver's fault.
        fault: crate::eval::PartFault,
    },
    /// The body has a face with no cover ([`topo::face_cover`]), so its
    /// reach cannot be bounded.
    FaceUnbounded {
        /// The face, in the part body's own arena.
        face: FaceKey,
        /// Its surface kind.
        kind: SurfaceKind,
    },
    /// The body has a face with no surface yet (a body mid-construction,
    /// [`topo::SurfaceMiss::Pending`]), so its reach cannot be bounded.
    FacePending {
        /// The face, in the part body's own arena.
        face: FaceKey,
    },
    /// The body has a face whose surface key resolves to no surface
    /// in its own arena: not a face this module cannot bound but a
    /// body that is not well formed, refused in that voice.
    MalformedBody {
        /// The face whose surface is missing.
        face: FaceKey,
    },
    /// The body has no faces, so it has no extent to lever over.
    NoExtent,
    /// The body's reach read back non-finite — a coordinate out of the
    /// format's range somewhere in the walk — so no bound can be
    /// stated.
    NoFiniteBound,
}

impl crate::Say for ReachRefusal {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::PartUnresolved { fault } => say!(
                f,
                "is not in hand, so the mate has no extent to lever a verdict over: ",
                Said(&fault, by)
            ),
            Self::FaceUnbounded { kind, .. } => write!(
                f,
                "has {} {} face whose reach from the part's origin cannot be bounded, so no \
                 bound on the part's extent can be stated. There is no way through for a \
                 mate on this part",
                crate::sentence::article(kind.name()),
                kind.name()
            ),
            Self::FacePending { .. } => f.write_str(
                "has a face with no surface yet, so no bound on the part's extent can be \
                 stated. Recourse: describe every face's surface before mating the part",
            ),
            Self::MalformedBody { .. } => write!(
                f,
                "has a face whose surface resolves to nothing, so the body is not well \
                 formed. {}",
                geom_core::KERNEL_DEFECT_ENDING
            ),
            Self::NoExtent => f.write_str(
                "has no faces, so it has no extent to lever a verdict over. Recourse: mate a \
                 part that has a body",
            ),
            Self::NoFiniteBound => write!(
                f,
                "has a reach that reads back non-finite, so no bound on its extent can be \
                 stated. {}",
                geom_core::RANGE_ENDING
            ),
        }
    }
}

/// Its sentence, each node said by tag.
impl core::fmt::Display for ReachRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// The kind a refusal names a face's surface by — `geom`'s closed
/// mirror of [`geom::Surface`], with its one name table
/// ([`SurfaceKind::name`]), so no second string table stands beside
/// it and a caller branches on the value.
pub use geom::SurfaceKind;

/// **A part's reach as the solve reads it**: [`body_reach`] with a
/// faceless body refused ([`ReachRefusal::NoExtent`]) — the one
/// answer the fold reads over an evaluated body. Each face's cover is
/// read under `band`.
///
/// # Errors
///
/// [`ReachRefusal::FaceUnbounded`], [`ReachRefusal::MalformedBody`],
/// [`ReachRefusal::NoExtent`].
pub fn part_reach<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
) -> Result<T, ReachRefusal> {
    part_reach_from(body, Point3::origin(), band)
}

/// [`part_reach`] about `about` rather than the body's own origin: a
/// framed body's reach in its space, `about` being its space's origin
/// in the body's coordinates.
///
/// # Errors
///
/// As [`part_reach`].
pub fn part_reach_from<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    about: Point3<T>,
    band: Band,
) -> Result<T, ReachRefusal> {
    reach_from(body, about, band)?.ok_or(ReachRefusal::NoExtent)
}

/// **An upper bound on the distance from the body's own origin to any
/// point of it** — the reach `R` of a part (module docs), at the
/// body's own scalar, each face's cover read under `band`.
///
/// `Ok(None)` for a body with no faces, which has no extent to lever
/// over; the caller says what that means for it (the solve refuses,
/// because a lever formed over nothing is vacuous rather than wrong).
///
/// # Errors
///
/// [`ReachRefusal::FaceUnbounded`], naming the first face with no
/// cover — in the body's own face order, so the answer is
/// deterministic; [`ReachRefusal::MalformedBody`] for a face whose
/// surface key resolves to nothing, which is a fault of the body and
/// not of this table.
pub fn body_reach<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
) -> Result<Option<T>, ReachRefusal> {
    reach_from(body, Point3::origin(), band)
}

/// [`body_reach`] about `origin`.
fn reach_from<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    origin: Point3<T>,
    band: Band,
) -> Result<Option<T>, ReachRefusal> {
    faces_reach_from(body, body.faces().map(|(key, _)| key), origin, band)
}

/// **The farthest any of `faces` of `body` stands from `origin`**, each
/// as its cover reads it ([`reach_of`]); `None` for no face.
///
/// # Errors
///
/// As [`part_reach`], for the first of `faces` that refuses.
pub(crate) fn faces_reach_from<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: impl IntoIterator<Item = FaceKey>,
    origin: Point3<T>,
    band: Band,
) -> Result<Option<T>, ReachRefusal> {
    let mut reach: Option<T> = None;
    for key in faces {
        let surface = body.face_surface(key).map_err(|miss| match miss {
            topo::SurfaceMiss::Stale => ReachRefusal::MalformedBody { face: key },
            topo::SurfaceMiss::Pending => ReachRefusal::FacePending { face: key },
        })?;
        let bound = reach_of(body, key, origin, band).ok_or(ReachRefusal::FaceUnbounded {
            face: key,
            kind: surface.kind(),
        })?;
        reach = Some(reach.map_or(bound, |r| r.max(bound)));
    }
    Ok(reach)
}

/// **How far a profile's loops stand from `origin`**, in its own
/// coordinates: each segment as its cover reads it ([`far_from`]), a
/// chord's, or a circular or elliptic arc's over the window it spans.
/// `None` for no loop.
///
/// # Errors
///
/// [`ReachRefusal::NoFiniteBound`] for a segment with no finite cover.
#[expect(
    clippy::disallowed_methods,
    reason = "a conic restated on a frame the caller holds, or a point read about a centre an arc-held ellipse derives: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub(crate) fn loops_reach_from<T: Decide>(
    validated: &profile::ValidatedProfile<T>,
    origin: Point3<T>,
) -> Result<Option<T>, ReachRefusal> {
    use geom::cover::{Cover, CoverSpan, ParamWindow};
    let lift = |p: geom_core::Point2<T>| Point3::new(p.x, p.y, T::zero());
    let mut reach: Option<T> = None;
    for s in validated
        .loops()
        .iter()
        .flat_map(profile::ValidatedLoop::segments)
    {
        let cover = match s.kind {
            profile::SegmentKind::Arc {
                arc,
                turn,
                radials: [start, _],
            } => {
                // The arc's plane normal, `±ẑ` exactly, and its start
                // radial, a sketch radial square to it: squared about the
                // normal, nothing decided.
                let up = geom_core::UnitVec3::exact_z();
                let axis = match turn {
                    geom_core::ArcSweep::Cw => -up,
                    geom_core::ArcSweep::Ccw => up,
                };
                let start = geom_core::Vec3::new(start.get().x, start.get().y, T::zero());
                debug_assert!(
                    geom_core::RigidMotion::square_to_rounding(axis, start),
                    "a sketch radial lies in the sketch plane"
                );
                let frame = geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                    lift(arc.centre),
                    axis,
                    start,
                ));
                Cover::arc(
                    &frame,
                    (arc.radius, arc.radius),
                    ParamWindow::new(T::zero(), arc.angle_swept(turn)),
                )
            }
            profile::SegmentKind::Ellipse {
                ellipse,
                turn,
                phases: [start, _],
            } => {
                // The arc read through its points bulges past them, so
                // it is met with its whole ellipse, read on its centre
                // and its principal frame, as a circular arc's cover is.
                let u = ellipse.principal.get();
                let frame = geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                    lift(ellipse.centre),
                    geom_core::UnitVec3::exact_z(),
                    geom_core::Vec3::new(u.x, u.y, T::zero()),
                ));
                let whole = Cover::arc(&frame, (ellipse.semi_u, ellipse.semi_v), CoverSpan::Whole);
                let placed =
                    geom_brep::placed_ellipse(s.start, ellipse, turn, start, Affine3::identity());
                (placed.ok())
                    .and_then(|(carrier, span)| {
                        carrier.cover_over(ParamWindow::new(T::zero(), span)).ok()
                    })
                    .zip(whole)
                    .map(|(arc, whole)| arc.meet(whole))
            }
            profile::SegmentKind::Line { .. } => Cover::segment(lift(s.start), lift(s.end)),
        }
        .ok_or(ReachRefusal::NoFiniteBound)?;
        let bound = far_from(&cover, origin);
        reach = Some(reach.map_or(bound, |r| r.max(bound)));
    }
    Ok(reach)
}

/// **How far something reaches, over a box**: the least of any member and
/// the farthest, one number at `f64`. A lever formed over it claims a
/// definite sign at the least and a zero at the farthest
/// ([`geom_core::ArmEnds`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Reached {
    /// The least reach of any member.
    pub(crate) least: f64,
    /// The farthest.
    pub(crate) farthest: f64,
}

impl Reached {
    /// No reach at all.
    pub(crate) const NOWHERE: Self = Self::exactly(0.0);

    /// One reach for every member.
    pub(crate) const fn exactly(reach: f64) -> Self {
        Self {
            least: reach,
            farthest: reach,
        }
    }

    /// The two ends of a length measured at a scalar.
    pub(crate) fn of<T: super::SolveScalar>(length: T) -> Self {
        Self {
            least: length.lower(),
            farthest: length.upper(),
        }
    }

    /// `f` of each end, for an `f` that never falls as its argument grows.
    pub(crate) fn map(self, f: impl Fn(f64) -> f64) -> Self {
        Self {
            least: f(self.least),
            farthest: f(self.farthest),
        }
    }

    /// The farther of two reaches at each member.
    pub(crate) fn max(self, other: Self) -> Self {
        Self {
            least: self.least.max(other.least),
            farthest: self.farthest.max(other.farthest),
        }
    }
}

impl core::ops::Add for Reached {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            least: self.least + other.least,
            farthest: self.farthest + other.farthest,
        }
    }
}

/// **A reach as a lever reads it**: its two ends, refused where the upper
/// is not finite. The one reading every carried extent's lever takes (a
/// placed copy, a sweep, a profile's loops, a traced face).
///
/// # Errors
///
/// The reach's own refusal; [`ReachRefusal::NoFiniteBound`].
pub(crate) fn lever_reach<T: super::SolveScalar>(
    reach: Result<T, ReachRefusal>,
) -> Result<Reached, ReachRefusal> {
    reach.map(Reached::of).and_then(|reach| {
        if reach.farthest.is_finite() {
            Ok(reach)
        } else {
            Err(ReachRefusal::NoFiniteBound)
        }
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::loops_reach_from;
    use geom_core::{Point2, Point3, RigidMotion, Tol};

    /// **An arc's reach is read from its own start radial**: a D of a
    /// sixty-degree arc of radius 1 about `(10, 0)`, from `-30°` to `+30°`,
    /// closed by its chord. The arc's farthest point from the origin is
    /// `(11, 0)`, inside its own window; a window opened from its END
    /// radial runs from `+30°` to `+90°` (or, read clockwise, from `-30°`
    /// to `-90°`), whose farthest point stands
    /// `√((10 + cos 30°)² + sin² 30°) ≈ 10.877` off the origin. *Breaks
    /// if* the cover's frame is laid on the end radial (`radials: [_,
    /// start]`), or the window misses the arc's own far point.
    #[test]
    fn an_arcs_reach_is_read_from_its_start_radial() {
        let (c, s) = (3.0_f64.sqrt() / 2.0, 0.5);
        let bulge = 2.0 - 3.0_f64.sqrt();
        let d = profile::test_support::bulge_loop(vec![
            (Point2::new(10.0 + c, -s), bulge),
            (Point2::new(10.0 + c, s), 0.0),
        ]);
        let plane = profile::SketchPlane::from_frame(RigidMotion::axes_xy(Point3::origin()));
        let validated = profile::Profile::new(plane, vec![d])
            .validate(Tol::witness())
            .expect("a D of an arc and its chord validates");
        let reach = loops_reach_from(&validated, Point3::origin())
            .expect("a D's reach reads")
            .expect("a D has an extent");
        assert!(
            (reach - 11.0).abs() < 1e-6,
            "the D's reach is its arc's far point, 11 from the origin: {reach}"
        );
    }

    /// **A whole ellipse's reach holds its far point**: 3:1 about `(10, 0)`,
    /// its long axis along y, from its vertex at `(11, 0)`. From its centre
    /// it is the long semi-axis. From the origin the square of a point's
    /// distance is `(10 + cos E)² + 9·sin² E`, which grows with `cos E` up
    /// to 10/8, so `(11, 0)` is farthest, and the cover bounds it past that
    /// by at most a quarter piece's bulge, `(1 − cos 45°)·3`.
    ///
    /// Red where the arc is read through its points alone (3.63 from the
    /// centre) or with its semi-axes exchanged.
    #[test]
    fn a_whole_ellipses_reach_holds_its_far_point() {
        let ellipse = geom_core::Ellipse2 {
            centre: Point2::new(10.0, 0.0),
            principal: geom_core::UnitVec2::exact_y(),
            semi_u: 3.0,
            semi_v: 1.0,
            sweep: core::f64::consts::TAU,
        };
        let lp =
            profile::RawLoop::new([(Point2::new(11.0, 0.0), profile::Segment::Ellipse(ellipse))]);
        let validated = profile::Profile::new(profile::SketchPlane::xy(), vec![lp])
            .validate(Tol::witness())
            .unwrap();
        for (origin, want, past) in [(10.0, 3.0, 1e-9), (0.0, 11.0, 0.88)] {
            let origin = Point3::new(origin, 0.0, 0.0);
            let reach = loops_reach_from::<f64>(&validated, origin)
                .unwrap()
                .unwrap();
            assert!(
                (want - 1e-9..want + past).contains(&reach),
                "from {origin:?}: {reach}, the far point at {want}"
            );
        }
    }
}
