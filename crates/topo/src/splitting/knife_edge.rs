//! **Whether the cut leaves a knife edge at a vertex** ([`knife_edge`];
//! `crates/topo/README.md`, `[topo.split-face]`): the wedge of material
//! between the split plane and a face, of angle zero there.
//!
//! It is the reading tier 3 makes of an edge
//! ([`geom_brep::classify_dihedral`]), taken across the edge the cut
//! leaves, which does not exist yet: at a vertex with a tangent plane,
//! along the line the two planes meet in; at a cone's apex, along a
//! ruling on the plane. Only a cylinder or a cone with its material
//! outside is asked: the one kind of face the split cuts that bends away
//! from its material.
//!
//! # A lean along the ruling, and one across it
//!
//! The face's normal is constant along a ruling and turns across it. So a
//! lean along the ruling opens over the ruling's length, and one across
//! it over the run across, no farther than the radius, past which an
//! angle at the vertex says nothing. The two are read apart, each over its
//! own run: one lever for both would measure a lean along a long narrow
//! bore over the bore's radius.
//!
//! # What is asked, in order
//!
//! 1. A plane that leans along the ruling past the band at a point known
//!    on the face leaves no knife edge (`Cut::leans_along`).
//! 2. A plane that parts from the face by neither lean, over the farthest
//!    the face reaches either way, is tangent to it: a knife edge
//!    (`Cut::parts_from_above`). A tangency is acted on, so it is read
//!    from above. It is asked before the next, since a plane can touch the
//!    face along a ruling between two bounds that both leave it one way.
//! 3. Between two bounds read off the plane on one side, the plane leaves
//!    the face at the vertex, and no edge is there to read.
//! 4. Otherwise the wedge has to read a corner, from below, over the
//!    points known on it (`Cut::corner_on`). The wedge's part of the face
//!    is what stands on its side of the plane. It is the plane that parts
//!    the points, and not the line the edge leaves the vertex along: under
//!    a slanted rim all of a hole's wall can stand past that line on one
//!    side.
//!
//! The thin wedge stands on one side of the plane only, the side the
//! face's outward normal points to. Which side that is is asked last, and
//! only where the wedge is not a corner on both: a plane square to the
//! face has no thin side, and both its wedges are corners.
//!
//! Where the wedge is neither, it refuses in band; where no point is
//! known to read it at, it is unread ([`SectorReading::KnifeEdgeUnread`]).
//!
//! At an apex the reading from above is made at the face's reach along
//! the ruling, where the cone's radius is widest, and the reading from
//! below at a point known on the ruling: the far end of an edge that runs
//! along it, or, on a ruling the cut makes, a point decided to lie in the
//! face ([`crate::face_reach::inside_on_ruling`]).

use geom_brep::{Dihedral, OutwardNormal, ReachBounds};
use geom_core::k_stats::{
    AttemptEnd, Ended, Magnitude, decide_magnitude, decide_magnitude_reported, read_in_turn,
    straddle,
};
use geom_core::{Band, Decided, Indeterminate, Lever, Margin, MarginDiag, Point3, Sign, UnitVec3};

use super::parallel_face::SectorReach;
use super::{PlaneSide, SectorReading, SplitPlane};
use crate::body::Body;
use crate::live::Proven;
use crate::star::{Bound, Star, StarFace};
use crate::validate::decide;

/// The row a sector's bound is read on the thin wedge's side on.
const SIDE: &str = "split_knife_edge_side";

/// The row a point known on the face is read on the thin wedge's side on.
const POINT: &str = "split_knife_edge_point";

/// The row the plane's lean along a ruling is read on, over the ruling's
/// length on the face.
const LEAN_ALONG: &str = "split_knife_edge_lean_along";

/// The row the plane's lean along a ruling is read on over the points
/// known on the face.
const LEAN_KNOWN: &str = "split_knife_edge_lean_known";

/// The row the wedge is read a corner on, over the points known on its side
/// in turn.
const FROM_BELOW: &str = "split_knife_edge_from_below";

/// The row a wedge refuses on that reads a tangency at the points known
/// on the face and a corner at the face's reach.
const STRADDLE: &str = "split_knife_edge_straddle";

/// **Whether the cut leaves a knife edge at `star`'s vertex in sector
/// `k`** (module docs), whose face reaches `reach`. `sides` holds each
/// bound's side of the plane as it was read, before rule (a) moved any.
///
/// # Errors
///
/// [`SectorReading::Escalated`] where the wedge reads neither a corner
/// nor a tangency, or whether the sector extends to its side is in band;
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
        sector: bounds.map(|j| (&star.bounds[j], sides[j])),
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
    /// The sector's bounds, each with its side of the plane.
    sector: [(&'a Bound<T>, PlaneSide); 2],
    band: Band,
}

impl<T: geom_brep::ScalarLanes> Cut<'_, T> {
    /// Whether the wedge along the edge the cut would leave is a tangency
    /// (module docs, "What is asked"): read from above at `far`, and from
    /// below at `known`, a point of the face on that edge. The face's
    /// outward normal is `normal` at both, and `ruling` the face's through
    /// them; `along` is the edge's direction, asked only once the plane is
    /// not read tangent.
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
        let above = self.parts_from_above(far, ruling);
        if matches!(above, Ok(None)) {
            return Ok(true);
        }
        let [(_, first), (_, second)] = self.sector;
        if first == second && first != PlaneSide::On {
            return Ok(false);
        }
        let edge = known.map(|at| (at, along()));
        for side in [PlaneSide::Above, PlaneSide::Below] {
            let Err(reading) = self.corner_on(side, normal, edge, above) else {
                continue;
            };
            // The thin wedge is on the side the face's outward normal
            // points to.
            let facing = self.plane.normal.get().dot(normal.vec());
            let thin = self.side(Margin::levered(facing, self.reach.above()))?;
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
        let along = decide_magnitude_reported(LEAN_ALONG, Margin::levered(lean, along), self.band);
        if let Ok((Magnitude::Positive, margin)) = along {
            return Ok(Some(margin));
        }
        match (self.dihedral(p, across)?, along?) {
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
        let run = |p: &geom_brep::KnownPoint<T>| (p.point() - at).dot(ruling.get()).abs();
        let known = self.reach.region().known().iter().map(run);
        let far = Lever::of_consumed_extent(known.fold(T::zero(), T::max));
        let lean = decide_magnitude(LEAN_KNOWN, Margin::levered(lean.abs(), far), self.band);
        matches!(lean, Ok(Magnitude::Positive))
    }

    /// **The wedge on `side` of the plane, a corner or none there**: none
    /// where the sector does not extend to that side, and otherwise read
    /// from below at `edge`, a point known on the edge the cut would
    /// leave and that edge's direction.
    ///
    /// # Errors
    ///
    /// What the split refuses with where `side` holds the thin wedge.
    fn corner_on(
        &self,
        side: PlaneSide,
        normal: OutwardNormal<T>,
        edge: Option<(Point3<T>, UnitVec3<T>)>,
        above: Result<Option<MarginDiag>, Indeterminate>,
    ) -> Result<(), SectorReading> {
        let up = match side {
            PlaneSide::Below => self.plane.normal.reversed(),
            PlaneSide::Above | PlaneSide::On => self.plane.normal,
        };
        if !self.extends_to(side, up, normal)? {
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
                    SectorReading::Escalated(straddle(
                        STRADDLE,
                        read(Sign::Zero, below),
                        read(Sign::Positive, above),
                        self.band,
                    ))
                }
            })
    }

    /// **The wedge at `at`, read a corner from below** over the run of the
    /// wedge's part of the face from the edge through `at` along `along`:
    /// the points known on the face that stand off the plane on the side
    /// `up` points to. It is the run tier 3 reads of an edge
    /// ([`crate::wedge_reach::WedgeReach::run_from_edge`]), for one that is
    /// not there yet.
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
            if decide(POINT, off, self.band).map_err(in_band)? != Sign::Positive {
                return Err(unread(None));
            }
            match self.dihedral(at, run).map_err(in_band)? {
                (Dihedral::Corner(_), _) => Ok(Sign::Positive),
                (Dihedral::Tangent(_), below) => Err(unread(Some(below))),
            }
        };
        let read = read_in_turn(FROM_BELOW, runs, |run| {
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

    /// Whether the sector extends to the `thin` side of the plane, the one
    /// `up` points to: where one of its bounds is read there. Between two
    /// bounds on the plane it does where one leaves the other's tangent
    /// line that way, along the face: `normal` is the face's at the edge.
    fn extends_to(
        &self,
        thin: PlaneSide,
        up: UnitVec3<T>,
        normal: OutwardNormal<T>,
    ) -> Result<bool, SectorReading> {
        let [(first, a), (second, b)] = self.sector;
        if (a, b) != (PlaneSide::On, PlaneSide::On) {
            return Ok(a == thin || b == thin);
        }
        let (up, n) = (up.get(), normal.vec());
        let across = UnitVec3::squared(up - n * up.dot(n)).get();
        let leaves = |bound: &Bound<T>| {
            let margin = Margin::levered(bound.dir.get().dot(across), bound.support().lever());
            self.side(margin).map(|sign| sign == Sign::Positive)
        };
        Ok(leaves(first)? || leaves(second)?)
    }

    /// A reading of which side of the plane the wedge is on, or a bound.
    fn side(&self, margin: Margin<T>) -> Result<Sign, SectorReading> {
        decide(SIDE, margin, self.band).map_err(SectorReading::Escalated)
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
