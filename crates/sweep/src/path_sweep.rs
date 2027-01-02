//! **The exact path sweep**: a validated profile carried rigidly along a
//! planar chain of legs, without turning about the path (DESIGN
//! `[variables.kinds]`, `Path`), built as one body by one Euler
//! construction.
//!
//! The legs are written in the section's own coordinates, so a leg
//! reads the same at whatever station the chain has carried the section
//! to. A **line** leg is an extrude along the station's normal by its
//! length. A **turn** is a partial revolve about an axis in the
//! station's plane by a signed angle (right-hand about the axis's
//! direction): an arc leg's axis runs through its centre along the
//! path plane's normal, and a **corner** is a turn whose axis runs
//! through the path itself, the section's origin — an arc of radius
//! zero, about which the section pivots.
//!
//! # The construction
//!
//! 1. **Runs.** The section's wall runs are collapsed as extrude
//!    collapses them (`extrude::loop_runs`): a run is one wall on every
//!    leg, and a station inside it has no entity. A turn classifies its
//!    runs against its axis as a partial revolve does, and holds the
//!    same partition.
//! 2. **Slabs.** Consecutive line legs are one slab (one extrude), and
//!    consecutive turns about one axis are one slab (one revolve), so no
//!    two walls of consecutive slabs lie on one cylinder, cone, sphere or
//!    torus. Every authored leg is classified on its own first, so a
//!    refusal names the leg that causes it.
//! 3. **One lamina** at the start station (`swept::lay_lamina`): per
//!    region, a start cap and a seed face, which holds every ring of the
//!    region's loops.
//! 4. **One sweep per slab**, from the ring the previous slab left:
//!    struts and walls as extrude or the partial revolve mints them
//!    (`extrude::LineLeg`, `revolve::leg::TurnLeg`). The seed face is
//!    carried to the slab's far station, and the far-side edges of its
//!    walls are the next slab's ring.
//! 5. **Walls collapse along the path as well as around the section.**
//!    A line segment of the section sweeps a plane on a line leg, and on
//!    a turn a plane annulus where it is perpendicular to the axis. Two
//!    such walls of consecutive slabs both hold the segment and the
//!    station's normal, so they are one plane: the first slab does not
//!    split its wall off, and the stretch it leaves in the seed face is
//!    closed by the next slab's wall, so the joint between them is never
//!    minted. A plane wall runs on for as long as each slab's wall of
//!    the segment is a plane.
//! 6. **The end caps** are the seed faces, on the last station's frame.
//! 7. **Descriptions**, once every wall exists: each strut rests where
//!    its walls' wedge says (`swept::rest_join`), as its verb's struts
//!    do; each joint ring edge between two slabs is a row of both its
//!    walls' charts by construction — the near row of the later wall
//!    and the far row of the earlier one — and is stated as that shared
//!    row (`swept::rest_shared_row`); the cap rims rest by their wedge
//!    (`swept::rest_cap_rims`).
//!
//! # The joints between slabs
//!
//! Every joint is G1: both walls hold the section's segment and the
//! station's normal, which is the direction a line moves the section in
//! and the one a turn starts it moving in. A joint's carrier is the
//! segment at the station, a line or a circular arc about the station's
//! normal; the walls are a plane or a cylinder on a line leg and a
//! plane, cylinder, cone, sphere or torus on a turn. On a turn the
//! joint is a meridian of the wall, off the axis of a torus or a cone,
//! where the tangent jet certificate's drift bound has no argument
//! (`geom_brep::TangentSpanBounds::argued_drift`). The joint is not
//! described by measuring its contact: it is a row of both charts by
//! construction, and the shared row's certificate reads its contact
//! class over the whole row. A joint whose images do not certify as one
//! row refuses ([`PathSweepError::JointUnstated`]).
//!
//! # What does not build
//!
//! A turn whose axis the section crosses refuses with the revolve's
//! own refusal, labelled with the leg ([`PathSweepError::Turn`]); a turn
//! that carries the section backward refuses
//! ([`PathSweepError::TurnsBack`]); a section that touches a turn's
//! axis ([`PathSweepError::TouchesAxis`]) and a one-segment loop
//! ([`PathSweepError::FullTurnLoop`]) are not built yet; a turn whose
//! axis is not parallel to the first turn's leaves the plane a path
//! lies in ([`PathSweepError::NotPlanar`]).
//!
//! **A body whose distant legs meet builds.** No tier of the finish
//! reads one solid's walls crossing each other, so a chain that comes
//! back through itself returns a body that overlaps itself, as a loft
//! along a spine past a full turn does
//! (`work/lathe/self-overlapping-spines-build-and-validate.md` owns the
//! gap); the suite's row of such a chain is pinned at that.

use crate::swept::SweptKind;
use geom_brep::WedgeRefusal;
use geom_core::{Band, BandError, Decide, Indeterminate, Point3, Real, RigidMotion, Tol};
use profile::{RegionLoops, ValidatedProfile};
use topo::construction::{Construct, FaceSurface, MevCreated};
use topo::{Body, EdgeKey, EulerOpError, FaceKey, HalfEdgeKey, ShellKey, SolidKey};

use crate::extrude::{self, ExtrudeError, LineLeg, WallSeg};
use crate::revolve::leg::{Heading, Section, TurnLeg};
use crate::revolve::{self, RevolveAxis, RevolveError};
use crate::swept::{self, CapEnd, Collapsed, cap_plane};

/// One leg of a path sweep, in the section's own coordinates
/// ([module docs](self)).
#[derive(Clone, Copy, Debug)]
pub enum PathLeg<T: Real> {
    /// The section carried along its normal by `length` (meters,
    /// definitely positive).
    Line {
        /// How far.
        length: T,
    },
    /// The section turned by the signed `angle` (radians, right-hand
    /// about `axis.dir`) about `axis`, a line in the section's plane. The
    /// turn must carry the section along its normal, and `|angle|` must
    /// be definitely inside `(0, 2π)`. A corner is a turn whose axis
    /// passes through the section's origin.
    Turn {
        /// The axis, in section coordinates.
        axis: RevolveAxis<T>,
        /// The signed angle.
        angle: T,
    },
}

/// Everything [`path_sweep`] built, keyed. Loops are the profile's
/// canonical ones ([`ValidatedProfile::loops`]), and runs per loop in swept
/// order of their first segment, as [`crate::Extruded::walls`] are.
#[derive(Debug)]
pub struct PathSwept<T: topo::AtRestPolicy> {
    /// The built body, the door's leaf ([`topo::AtRestPolicy::leaf`]):
    /// finished at `f64` and `Probe`, tier 2 alone at the box scalars.
    pub body: T::Leaf,
    /// Per region of the profile ([`ValidatedProfile::regions`]), the
    /// solid it swept.
    pub regions: Vec<PathSweptRegion>,
    /// The start caps' rims, per loop, per run.
    pub start_rims: Vec<Vec<EdgeKey>>,
    /// The slabs, in path order.
    pub slabs: Vec<PathSlab>,
}

/// The solid one region of the profile swept along the path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathSweptRegion {
    /// The canonical loops that bound the region.
    pub loops: RegionLoops,
    /// The solid.
    pub solid: SolidKey,
    /// Its single shell.
    pub shell: ShellKey,
    /// The cap at the path's start, on the profile's own plane, its
    /// outward normal against the start tangent.
    pub start_cap: FaceKey,
    /// The cap at the path's end, its outward normal along the end
    /// tangent.
    pub end_cap: FaceKey,
}

impl<T: topo::AtRestPolicy> PathSwept<T> {
    /// The slab authored leg `leg` was built into, or `None` where `leg`
    /// is no leg of the sweep.
    #[must_use]
    pub fn slab_of(&self, leg: usize) -> Option<usize> {
        self.slabs.iter().position(|slab| slab.legs.contains(&leg))
    }
}

/// One slab of a path sweep: one extrude or one partial revolve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathSlab {
    /// The authored legs it sweeps, in order: one leg, or a run of
    /// consecutive line legs, or of consecutive turns about one axis.
    pub legs: Vec<usize>,
    /// Per loop, per run: the slab's wall. A plane wall that runs on
    /// across a joint is one face, named by each slab it spans.
    pub walls: Vec<Vec<PathWall>>,
    /// Per loop, per run: the edge the slab's wall ends at on its far
    /// side — the joint ring edge into the next slab, or on the last
    /// slab the end cap's rim. `None` where the wall runs on into the
    /// next slab.
    pub far_rims: Vec<Vec<Option<EdgeKey>>>,
}

/// One wall of a slab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathWall {
    /// The wall face.
    pub face: FaceKey,
    /// The slab's strut at the run's leading vertex, joining this wall
    /// to the previous run's.
    pub strut: EdgeKey,
    /// The canonical segments the run holds, in swept order.
    pub segments: Vec<usize>,
}

/// Typed failure of [`path_sweep`] (closed enum, D4 ¶3). Legs are
/// indexed as authored; loop, vertex and segment indices are the
/// canonical profile's.
#[derive(Debug)]
pub enum PathSweepError {
    /// The tolerance forms no band.
    Band(BandError),
    /// The profile has no loops: the empty region sweeps nothing.
    EmptyProfile,
    /// The path has no legs.
    NoLegs,
    /// The section's own wall runs could not be read: a cosurface
    /// verdict between two of its segments lands in band.
    Section {
        /// Extrude's refusal of the runs.
        source: ExtrudeError,
    },
    /// A line leg refused as an extrude refuses.
    Line {
        /// The authored leg.
        leg: usize,
        /// The extrude's refusal.
        source: ExtrudeError,
    },
    /// A turn refused as a partial revolve refuses: among them, an axis
    /// the section crosses ([`RevolveError::VertexCrossesAxis`],
    /// [`RevolveError::ArcCrossesAxis`]) or comes within the band of
    /// ([`RevolveError::SliverRadius`]).
    Turn {
        /// The authored leg.
        leg: usize,
        /// The revolve's refusal.
        source: RevolveError,
    },
    /// A turn carries the section against its normal, back over the
    /// path it came along: the section lies on the inner side of the
    /// bend, all of it, as at a corner turned the other way.
    TurnsBack {
        /// The authored leg.
        leg: usize,
    },
    /// The section touches a turn's axis at a vertex, which the turn
    /// fixes: the slabs either side would share an edge there, which
    /// this sweep does not build.
    TouchesAxis {
        /// The authored leg.
        leg: usize,
        /// The loop.
        loop_index: usize,
        /// The vertex on the axis.
        vertex_index: usize,
    },
    /// A turn's axis is not parallel to the chain's first turn's, so
    /// the path leaves the plane its first turn set: a path here is
    /// planar.
    NotPlanar {
        /// The authored leg.
        leg: usize,
    },
    /// Whether a turn's axis is parallel to the chain's first turn's is
    /// undecided.
    PlanarUndecided {
        /// The authored leg.
        leg: usize,
        /// The decision's escalation.
        source: Indeterminate,
    },
    /// Whether two consecutive turns turn about one axis is undecided.
    CoaxialUndecided {
        /// The later turn.
        leg: usize,
        /// The decision's escalation.
        source: Indeterminate,
    },
    /// A loop of one segment (a whole circle) is not swept along a path
    /// yet.
    FullTurnLoop {
        /// The loop.
        loop_index: usize,
    },
    /// A joint between two slabs is not read as a row of both its walls'
    /// charts at this tolerance (the pick). A row that is read and whose
    /// certificate refuses is the restating door's refusal instead.
    JointUnstated {
        /// The first authored leg after the joint.
        leg: usize,
        /// The loop.
        loop_index: usize,
        /// The first canonical segment of the joint's run.
        segment_index: usize,
    },
    /// A cap rim's wedge reads in band.
    SliverRim {
        /// The loop.
        loop_index: usize,
        /// The first canonical segment of the rim's run.
        segment_index: usize,
        /// The rim's wedge's escalation, whole.
        escalation: geom_brep::WedgeEscalation,
    },
    /// A cap rim reads a crease at one station and smooth at its
    /// neighbour.
    SmoothJoinRefuted {
        /// The rim.
        edge: EdgeKey,
        /// The readings that disagree ([`geom_brep::MixedStations`]).
        mixed: geom_brep::MixedStations,
    },
    /// The built body is not a finished body at its scalar.
    NotFinished {
        /// The finish's findings.
        findings: topo::NotFinished,
    },
    /// An Euler operator or attachment gate refused.
    Op {
        /// The operator-layer failure.
        source: EulerOpError,
    },
}

impl PathSweepError {
    /// **The same refusal, each loop it names at `at` of its canonical
    /// index**: for a reader who counts the loops in another order, as a
    /// document counts the ones it writes.
    #[must_use]
    pub fn renumbered(mut self, at: &dyn Fn(usize) -> usize) -> Self {
        match &mut self {
            Self::Section { source } | Self::Line { source, .. } => {
                *source = source.clone().renumbered(at);
            }
            Self::Turn { source, .. } => *source = source.clone().renumbered(at),
            Self::TouchesAxis { loop_index, .. }
            | Self::FullTurnLoop { loop_index }
            | Self::JointUnstated { loop_index, .. }
            | Self::SliverRim { loop_index, .. } => *loop_index = at(*loop_index),
            Self::Band(_)
            | Self::EmptyProfile
            | Self::NoLegs
            | Self::TurnsBack { .. }
            | Self::NotPlanar { .. }
            | Self::PlanarUndecided { .. }
            | Self::CoaxialUndecided { .. }
            | Self::SmoothJoinRefuted { .. }
            | Self::NotFinished { .. }
            | Self::Op { .. } => {}
        }
        self
    }

    /// The authored leg this refusal is about, where it is about one.
    #[must_use]
    pub fn leg(&self) -> Option<usize> {
        match self {
            Self::Line { leg, .. }
            | Self::Turn { leg, .. }
            | Self::TurnsBack { leg }
            | Self::TouchesAxis { leg, .. }
            | Self::NotPlanar { leg }
            | Self::PlanarUndecided { leg, .. }
            | Self::CoaxialUndecided { leg, .. }
            | Self::JointUnstated { leg, .. } => Some(*leg),
            Self::Band(_)
            | Self::EmptyProfile
            | Self::NoLegs
            | Self::Section { .. }
            | Self::FullTurnLoop { .. }
            | Self::SliverRim { .. }
            | Self::SmoothJoinRefuted { .. }
            | Self::NotFinished { .. }
            | Self::Op { .. } => None,
        }
    }

    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        self.write_labelled(f, at, &|leg| format!("leg {leg}"))
    }

    /// **This refusal's text with its leg spelled by `label`**: the
    /// refusal [`Self::write`] renders, each mention of its authored leg
    /// (`leg k`, counted from zero over the slice the chain sweep was
    /// handed) replaced by `label(k)`, so a door that drew the legs in
    /// another count can name the leg in its own. `at` reads the ending
    /// as `render` does; `None` is the payload alone.
    ///
    /// # Errors
    ///
    /// What `f` returns.
    pub fn write_labelled(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
        label: &dyn Fn(usize) -> String,
    ) -> core::fmt::Result {
        match self {
            Self::Band(e) => write!(f, "{e}"),
            Self::EmptyProfile => f.write_str(crate::EMPTY_PROFILE),
            Self::NoLegs => f.write_str(
                "the path has no legs, so the section sweeps nothing. Recourse: give the \
                 path a leg",
            ),
            Self::Section { source } => match at {
                Some(at) => write!(f, "the section: {}", source.render(at)),
                None => write!(f, "the section: {source}"),
            },
            Self::Line { leg, source } => match at {
                Some(at) => write!(f, "{}: {}", label(*leg), source.render(at)),
                None => write!(f, "{}: {source}", label(*leg)),
            },
            Self::Turn { leg, source } => match at {
                Some(at) => write!(f, "{}: {}", label(*leg), source.render(at)),
                None => write!(f, "{}: {source}", label(*leg)),
            },
            Self::TurnsBack { leg } => write!(
                f,
                "{} turns the section back against its direction of travel: the \
                 whole section lies on the inner side of the bend. Recourse: turn the \
                 other way, or move the axis past the section",
                label(*leg)
            ),
            Self::TouchesAxis {
                leg,
                loop_index,
                vertex_index,
            } => write!(
                f,
                "{}'s axis passes through loop {loop_index} vertex {vertex_index}, which \
                 the turn holds fixed; a section touching a turn's axis is not swept along a \
                 path yet. Recourse: move the axis clear of the section",
                label(*leg)
            ),
            Self::NotPlanar { leg } => write!(
                f,
                "{} turns about an axis not parallel to the first turn's, so the path \
                 leaves its plane; a path is planar. Recourse: give every turn an axis \
                 parallel to the first turn's",
                label(*leg)
            ),
            Self::PlanarUndecided { leg, source } => write!(
                f,
                "{}",
                source.undecided(
                    format_args!(
                        "whether {}'s axis is parallel to the first turn's",
                        label(*leg)
                    ),
                    source.lever_ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
            Self::CoaxialUndecided { leg, source } => write!(
                f,
                "{}",
                source.undecided(
                    format_args!(
                        "whether {} turns about the previous leg's axis",
                        label(*leg)
                    ),
                    source.lever_ending(geom_core::COINCIDENCE_RECOURSE),
                )
            ),
            Self::FullTurnLoop { loop_index } => write!(
                f,
                "loop {loop_index} is one segment, a whole circle, which is not swept along a \
                 path yet. Recourse: cut the circle into two arcs"
            ),
            Self::JointUnstated {
                leg,
                loop_index,
                segment_index,
            } => write!(
                f,
                "the joint before {} along loop {loop_index} segment {segment_index} \
                 is not read as a row of both walls it joins. {}",
                label(*leg),
                geom_core::MOVE_RECOURSE
            ),
            Self::SliverRim {
                loop_index,
                segment_index,
                escalation,
            } => {
                let rim = format!(
                    "the rim where loop {loop_index} segment {segment_index}'s wall meets a cap"
                );
                swept::sliver_text(f, &rim, *escalation, None, at)
            }
            Self::SmoothJoinRefuted { edge, mixed } => write!(
                f,
                "along the rim {edge}, {mixed}. {}",
                mixed.ending(geom_core::MOVE_RECOURSE, geom_core::KERNEL_DEFECT_ENDING)
            ),
            Self::NotFinished { findings } => {
                write!(
                    f,
                    "the swept body is not a finished body: {}",
                    geom_brep::recourse::read_at(findings, at)
                )
            }
            Self::Op { source } => write!(
                f,
                "an Euler operation refused: {}",
                geom_brep::recourse::read_at(source, at)
            ),
        }
    }
}

geom_brep::ended_by_write!(PathSweepError);

impl std::error::Error for PathSweepError {}

impl From<EulerOpError> for PathSweepError {
    fn from(source: EulerOpError) -> Self {
        Self::Op {
            source: source.from_driver(),
        }
    }
}

/// What a slab sweeps by: one extrude or one partial revolve.
enum SlabSweep<T: Decide + topo::AtRestPolicy> {
    Line { leg: LineLeg<T>, length: T },
    Turn(TurnLeg<T>),
}

/// A slab before it is built: its legs, where it starts, and how.
struct Slab<T: Decide + topo::AtRestPolicy> {
    legs: Vec<usize>,
    station: RigidMotion<T>,
    sweep: SlabSweep<T>,
}

impl<T: Decide + topo::AtRestPolicy> Slab<T> {
    /// The station the slab ends at.
    fn far(&self) -> RigidMotion<T> {
        match &self.sweep {
            SlabSweep::Line { leg, .. } => leg.far(),
            SlabSweep::Turn(leg) => leg.far(),
        }
    }

    /// The refusal of a strut of this slab ([`swept::rest_join`]), as its
    /// verb's, labelled with the slab's first leg.
    fn join_refused(
        &self,
        edge: EdgeKey,
        loop_index: usize,
        vertex_index: usize,
        refusal: WedgeRefusal,
    ) -> PathSweepError {
        let leg = self.legs[0];
        match &self.sweep {
            SlabSweep::Line { .. } => PathSweepError::Line {
                leg,
                source: extrude::join_refused(edge, (loop_index, vertex_index), None, refusal),
            },
            SlabSweep::Turn(_) => PathSweepError::Turn {
                leg,
                source: revolve::leg::join_refused(edge, loop_index, vertex_index, refusal),
            },
        }
    }
}

/// **The legs grouped into slabs** (module docs, step 2), each authored
/// leg classified on its own at the station the chain carries the
/// section to.
fn slabs_of<T: Decide + topo::AtRestPolicy>(
    section: Section<'_, T>,
    legs: &[PathLeg<T>],
    band: Band,
    tol: Tol,
) -> Result<Vec<Slab<T>>, PathSweepError> {
    let mut slabs: Vec<Slab<T>> = Vec::with_capacity(legs.len());
    let mut station = section.0.plane().frame();
    let mut plane: Option<Heading<T>> = None;
    for (leg, &authored) in legs.iter().enumerate() {
        match authored {
            PathLeg::Line { length } => {
                let line = |at, length| {
                    LineLeg::new(at, length, band, tol)
                        .map_err(|source| PathSweepError::Line { leg, source })
                };
                let own = line(station, length)?;
                match slabs.last_mut() {
                    Some(Slab {
                        legs,
                        station: from,
                        sweep:
                            SlabSweep::Line {
                                leg: run,
                                length: run_length,
                            },
                    }) => {
                        let total = *run_length + length;
                        *run = line(*from, total)?;
                        *run_length = total;
                        legs.push(leg);
                    }
                    _ => slabs.push(Slab {
                        legs: vec![leg],
                        station,
                        sweep: SlabSweep::Line { leg: own, length },
                    }),
                }
            }
            PathLeg::Turn { axis, angle } => {
                let turn = |at, axis: &RevolveAxis<T>, angle| {
                    TurnLeg::new(section, at, axis, angle, band)
                        .map_err(|source| PathSweepError::Turn { leg, source })
                };
                let own = turn(station, &axis, angle)?;
                if own.backward() {
                    return Err(PathSweepError::TurnsBack { leg });
                }
                if let Some((loop_index, vertex_index)) = own.pinned() {
                    return Err(PathSweepError::TouchesAxis {
                        leg,
                        loop_index,
                        vertex_index,
                    });
                }
                match plane {
                    None => plane = Some(own.heading()),
                    Some(first) => {
                        if !first
                            .parallel(&own, band)
                            .map_err(|source| PathSweepError::PlanarUndecided { leg, source })?
                        {
                            return Err(PathSweepError::NotPlanar { leg });
                        }
                    }
                }
                let continues = match slabs.last_mut() {
                    Some(Slab {
                        legs,
                        sweep: SlabSweep::Turn(run),
                        ..
                    }) => run
                        .coaxial(&own, band)
                        .map_err(|source| PathSweepError::CoaxialUndecided { leg, source })?
                        .map(|coaxial| (legs, run, coaxial)),
                    _ => None,
                };
                match continues {
                    Some((legs, run, coaxial)) => {
                        *run = run
                            .continued(&own, coaxial, section, band)
                            .map_err(|source| PathSweepError::Turn { leg, source })?;
                        legs.push(leg);
                    }
                    None => slabs.push(Slab {
                        legs: vec![leg],
                        station,
                        sweep: SlabSweep::Turn(own),
                    }),
                }
            }
        }
        if let Some(slab) = slabs.last() {
            station = slab.far();
        }
    }
    Ok(slabs)
}

/// What one slab's sweep of one loop minted, per run.
struct LoopSlab {
    struts: Vec<EdgeKey>,
    faces: Vec<Option<FaceKey>>,
    tops: Vec<Option<EdgeKey>>,
}

/// Sweeps a validated profile along a planar chain of legs into one
/// body, a closed solid per region ([module docs](self)).
///
/// The section starts on the profile's own plane, and every leg is read
/// in its coordinates. The door runs its operators under one surgery
/// scope (`topo::surgery`) and ends in its scalar's leaf
/// ([`topo::AtRestPolicy::leaf`]): finished at `f64` and `Probe`, tier 2
/// alone at the box scalars; a body the leaf refuses is
/// [`PathSweepError::NotFinished`].
///
/// # Errors
///
/// [`PathSweepError`], closed and typed.
///
/// # Panics
///
/// On a kernel bug: a turn whose runs part from the section's, or an
/// edge the sweep stored whose own span or winding reads certainly
/// refused where it is re-described.
pub fn path_sweep<T: Decide + topo::AtRestPolicy>(
    profile: &ValidatedProfile<T>,
    legs: &[PathLeg<T>],
    tol: Tol,
) -> Result<PathSwept<T>, PathSweepError> {
    let band = Band::linear(tol).map_err(PathSweepError::Band)?;
    if profile.regions().is_empty() {
        return Err(PathSweepError::EmptyProfile);
    }
    if legs.is_empty() {
        return Err(PathSweepError::NoLegs);
    }
    let runs = extrude::loop_runs(profile, false, band)
        .map_err(|source| PathSweepError::Section { source })?;
    if let Some(loop_index) = runs
        .iter()
        .position(|r| profile::validate::is_full_turn(&r.segs))
    {
        return Err(PathSweepError::FullTurnLoop { loop_index });
    }
    let loops = (profile.loops().enumerate())
        .map(|(li, lp)| {
            swept::swept_segments(lp, false).map_err(|arc| PathSweepError::Section {
                source: extrude::ellipse_unbuilt(li)(arc),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let slabs = slabs_of((profile, &loops), legs, band, tol)?;
    for slab in &slabs {
        if let SlabSweep::Turn(turn) = &slab.sweep {
            for (li, run) in runs.iter().enumerate() {
                assert_eq!(
                    turn.members(li),
                    &run.canonical[..],
                    "leg {}'s turn reads loop {li}'s runs apart from the section's",
                    slab.legs[0]
                );
            }
        }
    }
    let plane = plane_walls(&slabs, &runs);
    let last = slabs.len() - 1;
    // A wall that continues into the next slab's is not split off.
    let walled =
        |s: usize, li: usize, j: usize| s == last || !(plane[s][li][j] && plane[s + 1][li][j]);

    // ---- The start lamina (module docs, step 3). ----
    let start = profile.plane().frame();
    let mut built = Body::<T>::new();
    let mut body = built.begin_surgery();
    let loops: Vec<&[WallSeg<T>]> = runs.iter().map(|r| &r.segs[..]).collect();
    let regions = profile.region_loops();
    let mut points: Vec<Vec<Point3<T>>> = runs
        .iter()
        .map(|r| {
            r.segs
                .iter()
                .map(|s| start.transform_point(Point3::new(s.chord.a.x, s.chord.a.y, T::zero())))
                .collect()
        })
        .collect();
    let lamina = swept::lay_lamina(
        &mut body,
        start,
        &regions,
        &loops,
        &points,
        &|_, cell| swept::no_gaps(cell),
        |li| unreachable!("loop {li} is no one-segment loop: those refused above"),
        || FaceSurface::New {
            surface: cap_plane(start, false, CapEnd::Start),
            sense: geom_brep::FaceSense::ALONG,
        },
        |_, li, _, _| -> Result<(swept::FullTurn, ()), PathSweepError> {
            unreachable!("loop {li} is no one-segment loop: those refused above")
        },
        tol,
    )?;
    let edge_of = |body: &Body<T>, he: HalfEdgeKey| {
        body.get_half_edge(he)
            .unwrap_or_else(|| unreachable!("half-edge {he:?} was minted by this sweep"))
            .edge
    };
    let start_rims: Vec<Vec<EdgeKey>> = lamina
        .hes
        .iter()
        .map(|hes| hes.iter().map(|&he| edge_of(&body, he)).collect())
        .collect();
    let mut ring = lamina.hes;

    // ---- One sweep per slab (module docs, steps 4–5). ----
    let mut swept_slabs: Vec<Vec<LoopSlab>> = Vec::with_capacity(slabs.len());
    for (s, slab) in slabs.iter().enumerate() {
        let mut loops = Vec::with_capacity(runs.len());
        for (li, run) in runs.iter().enumerate() {
            let is_walled = |j: usize| walled(s, li, j);
            let (struts, walls, far): (Vec<MevCreated>, swept::Walls, Vec<Point3<T>>) =
                match &slab.sweep {
                    SlabSweep::Line { leg, .. } => {
                        let minted = leg
                            .mint(&mut body, li, run, &ring[li], &points[li], is_walled)
                            .map_err(|source| PathSweepError::Line {
                                leg: slab.legs[0],
                                source,
                            })?;
                        let far = points[li].iter().map(|&q| q + leg.offset()).collect();
                        (minted.struts, minted.walls, far)
                    }
                    SlabSweep::Turn(leg) => {
                        let far = leg.far_points(li);
                        let minted = leg
                            .mint(&mut body, li, &ring[li], &far, tol, is_walled)
                            .map_err(|source| PathSweepError::Turn {
                                leg: slab.legs[0],
                                source,
                            })?;
                        let struts = minted
                            .struts
                            .into_iter()
                            .map(|strut| {
                                strut.unwrap_or_else(|| {
                                    unreachable!("a turn whose axis touches the section refused")
                                })
                            })
                            .collect();
                        (struts, minted.walls, far)
                    }
                };
            // The next slab's ring: each wall's far rim, or where a wall
            // runs on, the stretch its strut left in the seed face.
            ring[li] = (0..run.segs.len())
                .map(|j| walls.top_hes[j].unwrap_or(struts[j].he_minus))
                .collect();
            points[li] = far;
            loops.push(LoopSlab {
                struts: struts.iter().map(|m| m.edge).collect(),
                faces: walls.faces,
                tops: walls.tops,
            });
        }
        swept_slabs.push(loops);
    }

    // ---- The end caps (module docs, step 6). ----
    let end = slabs[last].far();
    for sheet in &lamina.sheets {
        body.set_face_surface(
            sheet.seed.face,
            FaceSurface::New {
                surface: cap_plane(end, false, CapEnd::End),
                sense: geom_brep::FaceSense::ALONG,
            },
        )?;
    }

    // Each slab's wall of each run: the face its sweep split off, or the
    // one a later slab closed where it ran on.
    let mut faces: Vec<Vec<Vec<FaceKey>>> = vec![Vec::new(); slabs.len()];
    for s in (0..slabs.len()).rev() {
        faces[s] = swept_slabs[s]
            .iter()
            .enumerate()
            .map(|(li, lp)| {
                lp.faces
                    .iter()
                    .enumerate()
                    .map(|(j, face)| {
                        face.unwrap_or_else(|| {
                            if s == last {
                                unreachable!("the last slab splits off every wall")
                            }
                            faces[s + 1][li][j]
                        })
                    })
                    .collect()
            })
            .collect();
    }

    // ---- Descriptions (module docs, step 7): struts, joints, rims. ----
    for (s, slab) in slabs.iter().enumerate() {
        for (li, lp) in swept_slabs[s].iter().enumerate() {
            let n = lp.struts.len();
            for (j, &edge) in lp.struts.iter().enumerate() {
                let vertex = runs[li].segs[j].chord.canonical_vertex;
                swept::rest_join(
                    &mut body,
                    edge,
                    [faces[s][li][(j + n - 1) % n], faces[s][li][j]],
                    band,
                    tol,
                    |refusal| slab.join_refused(edge, li, vertex, refusal),
                )?;
            }
        }
    }
    for s in 0..last {
        for (li, lp) in swept_slabs[s].iter().enumerate() {
            for (j, top) in lp.tops.iter().enumerate() {
                let Some(edge) = *top else { continue };
                if !swept::rest_shared_row(&mut body, edge, band, tol)? {
                    return Err(PathSweepError::JointUnstated {
                        leg: slabs[s + 1].legs[0],
                        loop_index: li,
                        segment_index: runs[li].canonical[j][0],
                    });
                }
            }
        }
    }
    let rims: Vec<Vec<Option<swept::CapRims>>> = start_rims
        .iter()
        .zip(&swept_slabs[last])
        .map(|(near, lp)| {
            near.iter()
                .zip(&lp.tops)
                .map(|(&near, &far)| Some(swept::CapRims { near, far }))
                .collect()
        })
        .collect();
    swept::rest_cap_rims(
        &mut body,
        &rims,
        band,
        tol,
        |li, j, edge, refusal| match refusal {
            WedgeRefusal::InBand(escalation) => PathSweepError::SliverRim {
                loop_index: li,
                segment_index: runs[li].canonical[j][0],
                escalation,
            },
            WedgeRefusal::Mixed(mixed) => PathSweepError::SmoothJoinRefuted { edge, mixed },
        },
        |_, li, j| unreachable!("loop {li} run {j} sweeps a wall on every slab"),
    )?;

    body.close_already_checked();
    let slabs = slabs
        .iter()
        .enumerate()
        .map(|(s, slab)| PathSlab {
            legs: slab.legs.clone(),
            walls: swept_slabs[s]
                .iter()
                .enumerate()
                .map(|(li, lp)| {
                    (0..lp.struts.len())
                        .map(|j| PathWall {
                            face: faces[s][li][j],
                            strut: lp.struts[j],
                            segments: runs[li].canonical[j].clone(),
                        })
                        .collect()
                })
                .collect(),
            far_rims: swept_slabs[s].iter().map(|lp| lp.tops.clone()).collect(),
        })
        .collect();
    Ok(PathSwept {
        body: T::leaf(topo::Built::of(built), tol)
            .map_err(|findings| PathSweepError::NotFinished { findings })?,
        regions: regions
            .into_iter()
            .zip(&lamina.sheets)
            .map(|(loops, sheet)| PathSweptRegion {
                loops,
                solid: sheet.seed.solid,
                shell: sheet.seed.shell,
                start_cap: sheet.start_face,
                end_cap: sheet.seed.face,
            })
            .collect(),
        start_rims,
        slabs,
    })
}

/// Per slab, per loop, per run: whether the slab's wall of the run is a
/// plane (module docs, step 5) — a line segment on a line leg, and on a
/// turn a line perpendicular to its axis.
fn plane_walls<T: Decide + topo::AtRestPolicy>(
    slabs: &[Slab<T>],
    runs: &[Collapsed<WallSeg<T>>],
) -> Vec<Vec<Vec<bool>>> {
    slabs
        .iter()
        .map(|slab| {
            runs.iter()
                .enumerate()
                .map(|(li, run)| {
                    (0..run.segs.len())
                        .map(|j| match &slab.sweep {
                            SlabSweep::Line { .. } => {
                                matches!(run.segs[j].chord.kind.get(), SweptKind::Line { .. })
                            }
                            SlabSweep::Turn(turn) => turn.plane_wall(li, j),
                        })
                        .collect()
                })
                .collect()
        })
        .collect()
}
