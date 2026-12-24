//! **Whether the cut leaves a knife edge at a vertex** ([`knife_edge`];
//! `crates/topo/README.md`, `[topo.split-face]`): the wedge of material
//! between the split plane and a face, of angle zero there.
//!
//! It is the reading tier 3 makes of an edge
//! ([`geom_brep::classify_dihedral`]), taken across the edge the cut would
//! leave: at a vertex with a tangent plane, the line the two planes meet
//! in; at a cone's apex, a ruling on the plane. Only a cylinder or a cone
//! with its material outside is asked, the one kind of face the split cuts
//! that bends away from its material.
//!
//! **A lean along the ruling and one across it are read apart.** The
//! face's normal is constant along a ruling and turns across it, so the
//! first opens over the ruling's length, and the second over the run
//! across, no farther than the radius. One lever for both would measure a
//! lean along a long narrow bore over the bore's radius.
//!
//! **A tangency is acted on, so it is read from above**, over the farthest
//! the face reaches either way (`Cut::parts_from_above`). What is no
//! tangency has to be a corner, read from below over the points known on
//! the wedge's part of the face (`Cut::corner_on`): what stands on its
//! side of the plane. It is the plane that parts the points, and not the
//! line the edge leaves the vertex along, since under a slanted rim all of
//! a hole's wall can stand past that line on one side. Between the two it
//! refuses in band, and with no point known to read it at it is unread
//! ([`SectorReading::KnifeEdgeUnread`]).
//!
//! **The thin wedge is on the side of the plane the face's outward normal
//! points to**, and that is asked last, only where the wedge is not a
//! corner on both sides: where it is, no answer changes the act, and a
//! plane square to the face has none to give.

use geom_brep::{Dihedral, OutwardNormal, ReachBounds};
use geom_core::decision::Escalation;
use geom_core::k_stats::{
    AttemptEnd, Ended, Magnitude, decide_magnitude, decide_magnitude_reported, read_in_turn,
    straddle,
};
use geom_core::{Band, Decided, Indeterminate, Lever, Margin, MarginDiag, Point3, Sign, UnitVec3};

use super::parallel_face::SectorReach;
use super::{PlaneSide, SectorReading, SplitPlane};
use crate::body::Body;
use crate::live::Proven;
use crate::star::{Star, StarFace};
use crate::validate::decide;

geom_core::decisions! {
    /// Whether a split leaves a knife edge along the edge it would make.
    pub enum SplitKnifeRead {
        /// Which side of the plane the face's outward normal points to.
        Side,
        /// A point known on the face is on the wedge's side.
        Point,
        /// The plane leans along a ruling, over the ruling's length on the
        /// face.
        LeanAlong,
        /// The plane leans along a ruling, over the points known on the
        /// face.
        LeanKnown,
        /// The wedge is a corner, over the points known on its side in
        /// turn.
        FromBelow,
        /// The wedge reads a tangency at the points known on the face and
        /// a corner at the face's reach.
        Straddle,
    }
}

/// **Whether the cut leaves a knife edge at `star`'s vertex in sector
/// `k`** (module docs), whose face reaches `reach`. `sides` holds each
/// bound's side of the plane as it was read, before rule (a) moved any.
///
/// # Errors
///
/// [`SectorReading::Escalated`] where the wedge reads neither a corner
/// nor a tangency, or which side it stands on is in band;
/// [`SectorReading::KnifeEdgeUnread`] where no point known on the face
/// gives the run from below.
pub(super) fn knife_edge<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    (star, k): (&Star<T>, usize),
    reach: &SectorReach<T>,
    sides: &[PlaneSide],
    band: Band,
) -> Result<bool, SectorReading> {
    let face = body.proven_face(star.sectors[k].face);
    let wall = face.expect_described();
    let bends = matches!(
        wall,
        geom::Surface::Cylinder { .. } | geom::Surface::Cone { .. }
    );
    if !bends || face.sense().same_sense() {
        return Ok(false);
    }
    let bounds = [k, (k + 1) % star.bounds.len()];
    let cut = Cut {
        plane,
        surface: plane.surface(),
        wall,
        reach,
        sector: bounds.map(|j| sides[j]),
        band,
    };
    let vertex = body.resolve_vertex_point(star.vertex, Proven);
    match reach.at() {
        &StarFace::Tangent(normal) => cut.leaves_a_knife_along(
            (normal, ruling_through(wall, normal)),
            || UnitVec3::squared(plane.normal.get().cross(normal.vec())),
            vertex,
            Some(vertex),
        ),
        StarFace::Apex(apex) => {
            for j in bounds.into_iter().filter(|&j| sides[j] == PlaneSide::On) {
                let bound = &star.bounds[j];
                let ruling = bound.dir;
                // From above at the face's reach, where the cone's radius
                // is widest; from below at a point known on the ruling, the
                // edge's far end or, on a ruling the cut makes, one decided
                // to lie in the face.
                let far = vertex + ruling.get() * reach.above().length();
                let normal = apex.normal_along(ruling.get());
                let known = if bound.real() {
                    let end = body.proven_half_edge_end(bound.he);
                    Some(body.resolve_vertex_point(end, Proven))
                } else {
                    let across = ruling.get().cross(normal.vec());
                    let face = star.sectors[k].face;
                    let on = (ruling.get(), across);
                    crate::face_reach::inside_on_ruling(body, face, star.vertex, on, band)
                };
                // Each ruling is an edge the cut would leave, so what one
                // refuses stands whatever the other reads.
                if cut.leaves_a_knife_along((normal, ruling), || ruling, far, known)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
    }
}

/// The ruling of `wall`, a cylinder or a cone, through a point where its
/// outward normal is `normal`: the ruling lies in the plane of the axis
/// and the normal, square to the normal.
fn ruling_through<T: geom_brep::ScalarLanes>(
    wall: &geom::Surface<T>,
    normal: OutwardNormal<T>,
) -> UnitVec3<T> {
    let (geom::Surface::Cylinder { frame, .. } | geom::Surface::Cone { frame, .. }) = wall else {
        unreachable!("only a cylinder's or a cone's face is asked for a knife edge");
    };
    let (axis, n) = (frame.axis(), normal.vec());
    UnitVec3::squared(axis - n * axis.dot(n))
}

/// The split plane at one sector's face.
struct Cut<'a, T: geom_core::Real> {
    plane: &'a SplitPlane<T>,
    surface: geom::Surface<T>,
    wall: &'a geom::Surface<T>,
    reach: &'a SectorReach<T>,
    /// The side of the plane each of the sector's bounds was read on.
    sector: [PlaneSide; 2],
    band: Band,
}

impl<T: geom_brep::ScalarLanes> Cut<'_, T> {
    /// Whether the wedge along the edge the cut would leave is a tangency
    /// (module docs): read from above at `far`, and from below at `known`,
    /// a point of the face on that edge. The face's outward normal is
    /// `normal` at both, and `ruling` the face's through them; `along` is
    /// the edge's direction, asked only once the plane is not read tangent.
    fn leaves_a_knife_along(
        &self,
        (normal, ruling): (OutwardNormal<T>, UnitVec3<T>),
        along: impl FnOnce() -> UnitVec3<T>,
        far: Point3<T>,
        known: Option<Point3<T>>,
    ) -> Result<bool, SectorReading> {
        if let Some(at) = known
            && self.leans_along(ruling, at)
        {
            return Ok(false);
        }
        // Before the bounds' own sides, since a plane can touch the face
        // along a ruling between two bounds that both leave it one way.
        let above = self.parts_from_above(far, ruling);
        if matches!(above, Ok(None)) {
            return Ok(true);
        }
        let [first, second] = self.sector;
        // The plane leaves the face at the vertex between two bounds read
        // off it on one side, so no edge is there to read.
        if first == second && first != PlaneSide::On {
            return Ok(false);
        }
        let edge = known.map(|at| (at, along()));
        for side in [PlaneSide::Above, PlaneSide::Below] {
            let Err(reading) = self.corner_on(side, edge, above) else {
                continue;
            };
            // The thin wedge is on the side the face's outward normal
            // points to.
            let facing = self.plane.normal.get().dot(normal.vec());
            let facing = Margin::levered(facing, self.reach.above());
            // question-mark: which — the sign names which of the two wedges is
            // the thin one.
            let thin = decide(SplitKnifeRead::Side, facing, self.band)
                .map_err(|e| SectorReading::Escalated(e.erased()))?;
            if PlaneSide::of_sign(thin) != side.opposite() {
                return Err(reading);
            }
        }
        Ok(false)
    }

    /// **Whether the plane parts from the face, read from above**: `None`
    /// where it is tangent, else the margin it parts on. The lean along
    /// the ruling through `p` is read over the farthest the face reaches
    /// along it, and the dihedral, whose lever folds in the radius, over
    /// the farthest the face reaches across it.
    fn parts_from_above(
        &self,
        p: Point3<T>,
        ruling: UnitVec3<T>,
    ) -> Result<Option<MarginDiag>, Indeterminate> {
        let (across, along) = self.reach.across_and_along(p, ruling);
        let lean = self.plane.normal.get().dot(ruling.get()).abs();
        let along = decide_magnitude_reported(
            SplitKnifeRead::LeanAlong,
            Margin::levered(lean, along),
            self.band,
        );
        if let Ok((Magnitude::Positive, margin)) = along {
            return Ok(Some(margin));
        }
        match (
            self.dihedral(p, across)?,
            along.map_err(Escalation::erased)?,
        ) {
            ((Dihedral::Corner(_), margin), _) => Ok(Some(margin)),
            ((Dihedral::Tangent(_), _), _) => Ok(None),
        }
    }

    /// **Whether the plane leans along the ruling through `at`, read from
    /// below**: past the band out at a point known on the face. The lean is
    /// one number all along the ruling, so a point on either side of the
    /// plane shows it.
    fn leans_along(&self, ruling: UnitVec3<T>, at: Point3<T>) -> bool {
        let lean = self.plane.normal.get().dot(ruling.get());
        let far = self.reach.region().known_run_along(at, ruling);
        let lean = decide_magnitude(
            SplitKnifeRead::LeanKnown,
            Margin::levered(lean.abs(), far),
            self.band,
        );
        matches!(lean, Ok(Magnitude::Positive))
    }

    /// **The wedge on `side` of the plane, a corner or none there**: none
    /// where a bound is off the plane and neither is on `side`, and
    /// otherwise read from below at `edge`, a point known on the edge the
    /// cut would leave and that edge's direction.
    ///
    /// # Errors
    ///
    /// What the split refuses with where `side` holds the thin wedge.
    fn corner_on(
        &self,
        side: PlaneSide,
        edge: Option<(Point3<T>, UnitVec3<T>)>,
        above: Result<Option<MarginDiag>, Indeterminate>,
    ) -> Result<(), SectorReading> {
        let up = match side {
            PlaneSide::Below => self.plane.normal.reversed(),
            PlaneSide::Above | PlaneSide::On => self.plane.normal,
        };
        // Between two bounds on the plane nothing read parts the sector
        // from either side.
        if self.sector != [PlaneSide::On; 2] && !self.sector.contains(&side) {
            return Ok(());
        }
        let edge = edge.ok_or(SectorReading::KnifeEdgeUnread)?;
        self.corner_from_below(up, edge)
            .map_err(|kept| match (kept, above) {
                (None, _) => SectorReading::KnifeEdgeUnread,
                (Some(Kept::InBand(diag)), _) | (_, Err(diag)) => SectorReading::Escalated(diag),
                (Some(Kept::Tangent(below)), Ok(above)) => {
                    let read = |sign, margin| Decided { sign, margin };
                    let Some(above) = above else {
                        unreachable!("a tangency from above is acted on before a side is read")
                    };
                    SectorReading::Escalated(
                        straddle(
                            SplitKnifeRead::Straddle,
                            read(Sign::Zero, below),
                            read(Sign::Positive, above),
                            self.band,
                        )
                        .erased(),
                    )
                }
            })
    }

    /// **The wedge at `at`, read a corner from below** over the run of the
    /// wedge's part of the face from the edge through `at` along `along`:
    /// the points known on the face that stand off the plane on the side
    /// `up` points to. It is the run across the edge alone, since a wedge
    /// does not open along it; tier 3's own run of an edge
    /// ([`crate::wedge_reach::WedgeReach::run_from_edge`]) counts the run
    /// along it too.
    ///
    /// Each such point shows the part to run at least as far as itself, so
    /// a corner over any one of them is a corner. They are read in turn,
    /// the farthest first, and one in band ends nothing.
    ///
    /// # Errors
    ///
    /// Where none reads a corner, what the first that read anything kept;
    /// `None` where no point is known on that side.
    fn corner_from_below(
        &self,
        up: UnitVec3<T>,
        (at, along): (Point3<T>, UnitVec3<T>),
    ) -> Result<(), Option<Kept>> {
        let runs = self.reach.region().known_runs_from_line(at, along);
        let in_band = |diag: Indeterminate| Ended {
            ending: AttemptEnd::Undecided(diag),
            report: None,
        };
        let unread = |report| Ended {
            ending: AttemptEnd::Unread,
            report,
        };
        let attempt = |(p, run): (Point3<T>, Lever<T>)| {
            let off = Margin::of((p - at).dot(up.get()));
            if decide(SplitKnifeRead::Point, off, self.band).map_err(|e| in_band(e.erased()))?
                != Sign::Positive
            {
                return Err(unread(None));
            }
            match self.dihedral(at, run).map_err(in_band)? {
                (Dihedral::Corner(_), _) => Ok(Sign::Positive),
                (Dihedral::Tangent(_), below) => Err(unread(Some(below))),
            }
        };
        let read = read_in_turn(SplitKnifeRead::FromBelow, runs, |run| {
            Ok::<_, core::convert::Infallible>(attempt(run))
        });
        match read {
            Ok(Ok(_)) => Ok(()),
            // reader_door: refusal — the endings and reports choose the refusal's words; no answer is read off them
            Ok(Err(unanswered)) => Err(unanswered.into_attempts().into_iter().find_map(
                |(ending, tangent)| match ending {
                    AttemptEnd::Undecided(diag) => Some(Kept::InBand(diag)),
                    AttemptEnd::Unsettled | AttemptEnd::Unread => tangent.map(Kept::Tangent),
                },
            )),
            Err(never) => match never {},
        }
    }

    /// The plane against the face at `p`, over `run`.
    fn dihedral(
        &self,
        p: Point3<T>,
        run: Lever<T>,
    ) -> Result<(Dihedral<T>, MarginDiag), Indeterminate> {
        let run = ReachBounds::exact(run);
        geom_brep::classify_dihedral_reported(&self.surface, self.wall, p, run, self.band)
            .map_err(|escalation| escalation.diag())
    }
}

/// What a point known on the wedge's side keeps where it reads no corner.
enum Kept {
    /// Its side of the plane, or the wedge over its run, is in band.
    InBand(Indeterminate),
    /// The wedge over its run is a tangency, on this margin.
    Tangent(MarginDiag),
}
