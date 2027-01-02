//! **Whether the cut leaves a knife edge at a vertex** ([`knife_edge`];
//! `crates/topo/README.md`, `[topo.split-face]`): the wedge of material
//! between the split plane and a face, of angle zero there.
//!
//! It is the reading tier 3 makes of an edge
//! ([`geom_brep::classify_dihedral`]), taken across the edge the cut would
//! leave: at a vertex with a tangent plane, the line the two planes meet
//! in; at a cone's apex, a ruling on the plane. Only a cylinder, circular
//! or elliptic, or a cone with its material outside is asked: of the faces
//! the split cuts, they are the ones that bend away from their material and
//! whose tangent plane it reads (a spline wall's contact it refuses, in
//! `rules`).
//!
//! **Which edge.** The ruling through the vertex, each way it runs in the
//! sector: where the plane does not lean off it by the band over its own
//! length in the face, it is what the cut leaves there, to within the
//! band. Its length is known by the straight edge that runs along it, or
//! by the point where the boundary first meets it
//! ([`crate::face_reach::inside_on_ruling`]). Another ruling's length
//! shows nothing of it, since a slanted end makes one side of a wall
//! longer than the other. Where the plane does lean off it by more than
//! the band, no ruling is left on the plane, and no edge is read. Where
//! no ruling runs in the sector, the edge is the line the two planes meet
//! in.
//!
//! **A lean along the edge and one across it are read apart.** The face's
//! normal is constant along a ruling, of a cylinder and of a cone, and
//! turns across it, so the first opens over the ruling's length, and the
//! second over the run across, no farther than the radius. One lever for
//! both would measure a lean along a long narrow bore over its radius, or
//! one along a short wide bore over far more than its length. So the wedge
//! is read off the plane that holds the edge ([`Wedge`]): the split plane
//! with its lean along the edge taken out. A cone's radius grows along the
//! ruling, and the wedge is read at the vertex's; the edge's other end is
//! read at its own.
//!
//! **A tangency is acted on, so it is read from above**, over the farthest
//! the face reaches either way (`Cut::ruling_is_a_knife`). What is no
//! tangency has to be a corner, read from below over the points known on
//! the wedge's part of the face (`Wedge::corner_on`): what stands on its
//! side of the plane. It is the plane that parts the points, and not the
//! line the edge leaves the vertex along, since under a slanted rim all of
//! a hole's wall can stand past that line on one side. Between the two it
//! refuses in band. Where points are known and none stands on that side it
//! says so ([`SectorReading::KnifeEdgeSideUnread`]), and with no point
//! known to read it at it is unread ([`SectorReading::KnifeEdgeUnread`]).
//!
//! **The thin wedge is on the side of the plane the face's outward normal
//! points to**, and that is asked last, only where the wedge is not a
//! corner on both sides: where it is, no answer changes the act, and a
//! plane square to the face has none to give.

use geom_brep::{Dihedral, OutwardNormal, ReachBounds};
use geom_core::decision::Escalation;
use geom_core::k_stats::{
    AttemptEnd, Ended, Magnitude, decide_magnitude_reported, decide_reported, read_in_turn,
    straddle,
};
use geom_core::{
    Band, Indeterminate, Lever, Margin, MarginDiag, Point3, SettledSign, Sign, UnitVec3,
};

use super::parallel_face::SectorReach;
use super::{SectorReading, SplitPlane};
use crate::PlaneSide;
use crate::body::Body;
use crate::entity::{EntityId, FaceKey};
use crate::face_reach::OnRuling;
use crate::live::{Proven, proven};
use crate::star::{Bound, Star, StarFace};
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
        /// The plane leans along a ruling, over the length of it known in
        /// the face.
        LeanKnown,
        /// The ruling through the vertex runs in the sector, over the
        /// least the sector's arm can be.
        Ruling,
        /// The ruling through the vertex runs in the sector, over all the
        /// sector's arm can be.
        RulingStraddle,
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
/// [`SectorReading::KnifeEdgeSideUnread`] where points are known on the face
/// and none stands where the wedge would be;
/// [`SectorReading::KnifeEdgeUnread`] where none is known to read it at.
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
        geom::Surface::Cylinder { .. }
            | geom::Surface::EllipticCylinder { .. }
            | geom::Surface::Cone(_)
    );
    if !bends || face.sense().same_sense() {
        return Ok(false);
    }
    let bounds = [k, (k + 1) % star.bounds.len()];
    let cut = Cut {
        plane,
        wall,
        reach,
        sector: bounds.map(|j| sides[j]),
        band,
    };
    let vertex = body.resolve_vertex_point(star.vertex, Proven);
    let key = star.sectors[k].face;
    // The stretch of the ruling out of the vertex along `dir` known to lie
    // in the face: the straight edge along it, or what the face holds.
    let stretch = |edge: Option<&Bound<T>>, dir: UnitVec3<T>, normal: OutwardNormal<T>| match edge {
        Some(bound) => {
            let end = body.proven_half_edge_end(bound.he);
            let edge = proven(&body.half_edges, bound.he, EntityId::HalfEdge).edge;
            let curve = body.proven_edge(edge).certified()?;
            let end = body.resolve_vertex_point(end, Proven);
            Some(OnRuling::of_edge(end, curve.carrier(), curve.params()))
        }
        None => {
            crate::face_reach::inside_on_ruling(body, key, star.vertex, (dir, normal.vec()), band)
        }
    };
    match reach.at() {
        &StarFace::Tangent(normal) => {
            let ruling = ruling_through(wall, normal);
            let along = |dir: UnitVec3<T>| {
                let edge = edges_on(body, star, key)
                    .find(|b| b.dir.get().dot(dir.get()).structure_positive());
                stretch(edge, dir, normal)
            };
            let mut runs = false;
            for dir in [ruling, ruling.reversed()] {
                if !runs_in(star, k, (normal, dir), band) {
                    continue;
                }
                runs = true;
                let known = along(dir);
                let edge = Ruling {
                    dir,
                    normal,
                    far: vertex,
                    at: Some(vertex),
                    known: known.map(|known| known.run),
                };
                if cut.ruling_is_a_knife(edge)? {
                    return Ok(true);
                }
            }
            // A ruling the plane leans off in the sector next to this one
            // is this face's too.
            if runs
                || [ruling, ruling.reversed()]
                    .into_iter()
                    .any(|dir| along(dir).is_some_and(|known| cut.leans_off(dir, known.run)))
            {
                return Ok(false);
            }
            cut.line_is_a_knife(normal, vertex)
        }
        StarFace::Apex(apex) => {
            for j in bounds.into_iter().filter(|&j| sides[j] == PlaneSide::On) {
                let bound = &star.bounds[j];
                let normal = apex.normal_along(bound.dir.get());
                let known = stretch(bound.real().then_some(bound), bound.dir, normal);
                // From above at the face's reach, where the cone's radius
                // is widest; from below at a point known on the ruling, the
                // edge's far end or, on a ruling the cut makes, one decided
                // to lie in the face.
                let edge = Ruling {
                    dir: bound.dir,
                    normal,
                    far: vertex + bound.dir.get() * reach.above().length(),
                    at: known.map(|known| known.point),
                    known: known.map(|known| known.run),
                };
                // Each ruling is an edge the cut would leave, so what one
                // refuses stands whatever the other reads.
                if cut.ruling_is_a_knife(edge)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
    }
}

/// `star`'s bounds that are straight edges of `face`, a cylinder's or a
/// cone's: each a ruling of it, the only lines it holds.
fn edges_on<'a, T: geom_brep::ScalarLanes>(
    body: &'a Body<T>,
    star: &'a Star<T>,
    face: FaceKey,
) -> impl Iterator<Item = &'a Bound<T>> {
    let n = star.bounds.len();
    (0..n)
        .filter(move |&j| {
            [j, (j + n - 1) % n]
                .iter()
                .any(|&k| star.sectors[k].face == face)
        })
        .map(|j| &star.bounds[j])
        .filter(|bound| {
            let edge = || proven(&body.half_edges, bound.he, EntityId::HalfEdge).edge;
            bound.real() && super::rules::straight(body, edge())
        })
}

/// Whether the ruling along `dir` out of the vertex may run in sector `k`
/// or along a bound of it: not decided to stand past either bound.
fn runs_in<T: geom_brep::ScalarLanes>(
    star: &Star<T>,
    k: usize,
    (normal, dir): (OutwardNormal<T>, UnitVec3<T>),
    band: Band,
) -> bool {
    let names = (SplitKnifeRead::Ruling, SplitKnifeRead::RulingStraddle);
    let (n, d) = (normal.vec(), dir.get());
    let past = [
        star.start(k).dir.get().cross(d),
        d.cross(star.bounds[k].dir.get()),
    ];
    !past.into_iter().any(|turn| {
        let read = star.sectors[k].arm.decide_levered(names, turn.dot(n), band);
        matches!(read, Ok(Sign::Negative))
    })
}

/// The ruling of `wall`, a cylinder of either kind or a cone, through a
/// point where its outward normal is `normal`: the ruling lies in the plane of the axis
/// and the normal, square to the normal.
fn ruling_through<T: geom_brep::ScalarLanes>(
    wall: &geom::Surface<T>,
    normal: OutwardNormal<T>,
) -> UnitVec3<T> {
    let axis = match wall {
        geom::Surface::Cylinder { frame, .. } | geom::Surface::EllipticCylinder { frame, .. } => {
            frame.axis()
        }
        geom::Surface::Cone(cone) => cone.axis(),
        _ => unreachable!("only a cylinder's or a cone's face is asked for a knife edge"),
    };
    let n = normal.vec();
    UnitVec3::along(axis - n * axis.dot(n))
}

/// The split plane at one sector's face.
struct Cut<'a, T: geom_core::Real> {
    plane: &'a SplitPlane<T>,
    wall: &'a geom::Surface<T>,
    reach: &'a SectorReach<T>,
    /// The side of the plane each of the sector's bounds was read on.
    sector: [PlaneSide; 2],
    band: Band,
}

/// A ruling out of the vertex that the cut may leave as an edge.
struct Ruling<T: geom_core::Real> {
    dir: UnitVec3<T>,
    /// The face's outward normal along it.
    normal: OutwardNormal<T>,
    /// Where the wedge is read from above.
    far: Point3<T>,
    /// A point of the face on it, where the wedge is read from below.
    at: Option<Point3<T>>,
    /// How far it is known to run in the face from the vertex.
    known: Option<Lever<T>>,
}

impl<'a, T: geom_brep::ScalarLanes> Cut<'a, T> {
    /// Whether the cut leaves a knife edge along `ruling` (module docs).
    fn ruling_is_a_knife(&self, ruling: Ruling<T>) -> Result<bool, SectorReading> {
        let Ruling {
            dir,
            normal,
            far,
            at,
            known,
        } = ruling;
        if known.is_some_and(|run| self.leans_off(dir, run)) {
            return Ok(false);
        }
        let wedge = Wedge::about(self, normal, dir);
        let (across, along) = self.reach.cover_across_and_along(far, dir);
        let above = match self.lean(SplitKnifeRead::LeanAlong, dir, along) {
            Ok((Magnitude::Positive, margin)) => Ok(Some(margin)),
            zero_or_band => wedge
                .parts(far, across)
                .and_then(|parts| zero_or_band.map(|_| parts)),
        };
        if matches!(above, Ok(None)) {
            return Ok(true);
        }
        wedge.corners(at.map(|at| (at, dir)), above).map(|()| false)
    }

    /// Whether the cut leaves a knife edge along the line in which it meets
    /// the face's tangent plane at `vertex`, where no ruling runs in the
    /// sector (module docs).
    fn line_is_a_knife(
        &self,
        normal: OutwardNormal<T>,
        vertex: Point3<T>,
    ) -> Result<bool, SectorReading> {
        let wedge = Wedge::of(self, normal, self.plane.normal);
        // The lever folds in the radius.
        let above = wedge.parts(vertex, self.reach.above());
        if matches!(above, Ok(None)) {
            return Ok(true);
        }
        let [first, second] = self.sector;
        // The plane leaves the face at the vertex between two bounds read
        // off it on one side, so no edge is there to read.
        if first == second && first != PlaneSide::On {
            return Ok(false);
        }
        let line = UnitVec3::along(self.plane.normal.get().cross(normal.vec()));
        wedge.corners(Some((vertex, line)), above).map(|()| false)
    }

    /// **Whether the plane leans off the ruling along `dir` over `run`, read
    /// from below**: past the band out at its end, all of it known to lie in
    /// the face.
    fn leans_off(&self, dir: UnitVec3<T>, run: Lever<T>) -> bool {
        matches!(
            self.lean(SplitKnifeRead::LeanKnown, dir, run),
            Ok((Magnitude::Positive, _))
        )
    }

    /// The plane's lean along `dir`, over `run`.
    fn lean(
        &self,
        name: SplitKnifeRead,
        dir: UnitVec3<T>,
        run: Lever<T>,
    ) -> Result<(Magnitude, MarginDiag), Indeterminate> {
        let lean = self.plane.normal.get().dot(dir.get()).abs();
        decide_magnitude_reported(name, Margin::levered(lean, run), self.band)
            .map_err(Escalation::erased)
    }
}

/// **The wedge across one edge the cut would leave**: the plane that holds
/// the edge, against the face. The lean of the split plane along the edge
/// is not in it, and every reading across the edge, from above and from
/// below, is made of this plane.
struct Wedge<'a, T: geom_core::Real> {
    cut: &'a Cut<'a, T>,
    /// The plane's unit normal, toward Above.
    up: UnitVec3<T>,
    surface: geom::Surface<T>,
    /// The face's outward normal along the edge.
    normal: OutwardNormal<T>,
}

impl<'a, T: geom_brep::ScalarLanes> Wedge<'a, T> {
    /// The wedge across an edge along `dir`.
    fn about(cut: &'a Cut<'a, T>, normal: OutwardNormal<T>, dir: UnitVec3<T>) -> Self {
        let up = cut.plane.normal.get();
        let up = UnitVec3::along(up - dir.get() * up.dot(dir.get()));
        Self::of(cut, normal, up)
    }

    /// The wedge across an edge in the plane of unit normal `up`.
    fn of(cut: &'a Cut<'a, T>, normal: OutwardNormal<T>, up: UnitVec3<T>) -> Self {
        let origin = cut.plane.origin;
        let surface = SplitPlane { origin, normal: up }.surface();
        Self {
            cut,
            up,
            surface,
            normal,
        }
    }

    /// **Whether the wedge opens at `p` over `run`, read from above**:
    /// `None` where it is a tangency, else the margin it opens on.
    fn parts(&self, p: Point3<T>, run: Lever<T>) -> Result<Option<MarginDiag>, Indeterminate> {
        Ok(match self.dihedral(p, run)? {
            (Dihedral::Corner(_), margin) => Some(margin),
            (Dihedral::Tangent(_), _) => None,
        })
    }

    /// **The wedge a corner on both sides of the plane**, or on the side it
    /// is thin on (module docs): `edge` as [`Self::corner_on`] takes it.
    ///
    /// # Errors
    ///
    /// What the split refuses with where the thin wedge is no corner.
    fn corners(
        &self,
        edge: Option<(Point3<T>, UnitVec3<T>)>,
        above: Result<Option<MarginDiag>, Indeterminate>,
    ) -> Result<(), SectorReading> {
        for side in [PlaneSide::Above, PlaneSide::Below] {
            let Err(reading) = self.corner_on(side, edge, above) else {
                continue;
            };
            // The thin wedge is on the side the face's outward normal
            // points to.
            let facing = self.up.get().dot(self.normal.vec());
            let facing = Margin::levered(facing, self.cut.reach.above());
            // question-mark: which — the sign names which of the two wedges is
            // the thin one.
            let thin = decide(SplitKnifeRead::Side, facing, self.cut.band)
                .map_err(|e| SectorReading::Escalated(e.erased()))?;
            if PlaneSide::of_sign(thin) != side.opposite() {
                return Err(reading);
            }
        }
        Ok(())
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
            PlaneSide::Below => self.up.reversed(),
            PlaneSide::Above | PlaneSide::On => self.up,
        };
        // Between two bounds on the plane nothing read parts the sector
        // from either side.
        let sector = self.cut.sector;
        if sector != [PlaneSide::On; 2] && !sector.contains(&side) {
            return Ok(());
        }
        let edge = edge.ok_or(SectorReading::KnifeEdgeUnread)?;
        self.corner_from_below(up, edge)
            .map_err(|kept| match (kept, above) {
                (None, _) => SectorReading::KnifeEdgeUnread,
                (Some(Kept::OffSide(margin)), Ok(_)) => {
                    SectorReading::KnifeEdgeSideUnread { margin }
                }
                (Some(Kept::InBand(diag)), _) | (_, Err(diag)) => SectorReading::Escalated(diag),
                (Some(Kept::Tangent(below)), Ok(above)) => {
                    let read = |sign, margin| SettledSign { sign, margin };
                    let Some(above) = above else {
                        unreachable!("a tangency from above is acted on before a side is read")
                    };
                    SectorReading::Escalated(
                        straddle(
                            SplitKnifeRead::Straddle,
                            read(Sign::Zero, below),
                            read(Sign::Positive, above),
                            self.cut.band,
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
    /// Each such point is one the part reaches, and a corner over the run
    /// to any one of them is a corner, as it is on tier 3's run. Neither
    /// asks that the wall is whole between: one notched or ended on the way
    /// is read over the run to what lies past the gap. They are read in
    /// turn, the farthest first, and one in band ends nothing.
    ///
    /// # Errors
    ///
    /// Where none reads a corner, what the first that stands on that side
    /// or in band kept; where none does, the farthest's; `None` where no
    /// point is known off the edge's line.
    fn corner_from_below(
        &self,
        up: UnitVec3<T>,
        (at, along): (Point3<T>, UnitVec3<T>),
    ) -> Result<(), Option<Kept>> {
        let runs = self.cut.reach.region().known_points_off_line(at, along);
        let in_band = |diag: Indeterminate| Ended {
            ending: AttemptEnd::Undecided(diag),
            report: None,
        };
        let unread = |report| Ended {
            ending: AttemptEnd::Unread,
            report: Some(report),
        };
        let attempt = |(p, run): (Point3<T>, Lever<T>)| {
            let off = Margin::of((p - at).dot(up.get()));
            let off = decide_reported(SplitKnifeRead::Point, off, self.cut.band)
                .map_err(|e| in_band(e.erased()))?;
            if off.sign != Sign::Positive {
                return Err(unread(Kept::OffSide(off.margin)));
            }
            match self.dihedral(at, run).map_err(in_band)? {
                (Dihedral::Corner(_), _) => Ok(Sign::Positive),
                (Dihedral::Tangent(_), below) => Err(unread(Kept::Tangent(below))),
            }
        };
        let read = read_in_turn(SplitKnifeRead::FromBelow, runs, |run| {
            Ok::<_, core::convert::Infallible>(attempt(run))
        });
        match read {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(unanswered)) => {
                // reader_door: refusal — the endings and reports choose the refusal's words; no answer is read off them
                let kept: Vec<Kept> = unanswered
                    .into_attempts()
                    .into_iter()
                    .filter_map(|(ending, report)| match ending {
                        AttemptEnd::Undecided(diag) => Some(Kept::InBand(diag)),
                        AttemptEnd::Unsettled | AttemptEnd::Unread | AttemptEnd::Decided => report,
                    })
                    .collect();
                let on_side = |kept: &&Kept| !matches!(kept, Kept::OffSide(_));
                Err(kept.iter().find(on_side).or(kept.first()).copied())
            }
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
        geom_brep::classify_dihedral_reported(&self.surface, self.cut.wall, p, run, self.cut.band)
            .map_err(|escalation| escalation.diag())
    }
}

/// What a point known on the face keeps where it reads no corner.
#[derive(Clone, Copy)]
enum Kept {
    /// It stands on the plane or on its other side, on this margin.
    OffSide(MarginDiag),
    /// Its side of the plane, or the wedge over its run, is in band.
    InBand(Indeterminate),
    /// The wedge over its run is a tangency, on this margin.
    Tangent(MarginDiag),
}
