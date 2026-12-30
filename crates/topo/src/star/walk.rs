//! The star's walk: a vertex's bounds and the sectors between them, read
//! off the body with no side (the module docs of [`crate::star`],
//! "The walk").

use geom_brep::OutwardNormal;
use geom_brep::sector_shape::{
    CornerArm, CornerShape, SectorFault, SectorShape, TurnOrder, corner_shape,
};
use geom_core::{Band, Decide, Escalation, Lever, Real, UnitVec3, Vec3};

use crate::body::Body;
use crate::bound_side::{BoundSupport, DividerReach, FaceBend, NoReach};
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use crate::live::Proven;

use super::departure::Departure;
use super::place::{Around, Beside, dividers};
use super::run::{bounded_run, face_run};
use crate::sector_face::{ConeApex, SectorCarrier, SectorFaceError, VertexFace};
use crate::sector_shape::{
    SlitTips, WithinSectorRead, apex_corner_shape, apex_extrema_inside, apex_over_half_turn,
    tangent_extrema_inside,
};

/// One bound out of the star's vertex: an edge of its orbit, or a
/// divider the walk cut a sector at.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bound<T: Real> {
    /// The orbit half-edge whose corner the bound lies in: its own edge,
    /// or the edge a divider's corner follows.
    pub he: HalfEdgeKey,
    /// The unit direction the bound leaves the vertex along: a line's
    /// chord, a curved edge's tangent there, a divider's direction.
    pub dir: UnitVec3<T>,
    /// What the bound is: an edge's departure, or a divider.
    pub leaves: Leaves<T>,
}

/// What a star's bound is.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Leaves<T: Real> {
    /// The edge of the bound's half-edge, leaving the vertex.
    Edge(Departure<T>),
    /// A direction the walk cut a corner at, with no edge behind it.
    Divider(Divider<T>),
}

/// **A divider**: a direction a corner is cut at. It has no edge behind
/// it: the bound-side reading levers a verdict on it at the arm of the
/// corner it divides, which the sectors on either side of it hold
/// ([`Sector::arm`]); how the face bends along it is its face's normal
/// section there. A cone of directions reads it over the extent it is
/// drawn in ([`Divider::reach`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Divider<T: Real> {
    /// The corner's lever, a length from below: what a side read of the
    /// divider is levered at, by the bound-side reading, the boolean's
    /// sector passes ([`Sector::seam`]) and [`Around::doubts`]. A cone of
    /// directions takes [`Divider::reach`].
    seam: Lever<T>,
    /// The face's normal section's curvature vector along the divider,
    /// `None` on a spline face, whose bend is not certified.
    section: Option<Vec3<T>>,
    /// The extent the divider is read over, from below and from above:
    /// a corner's divider, wherever it stands in the corner, at the lesser
    /// of the corner's two edges' reaches; a cut strictly inside a piece of
    /// a tangent plane at the piece's far side along it, the segment joining
    /// its two bounds' far points ([`geom_brep::Spread::far_side`]). Without
    /// one at a cone's apex, whose rulings no cone of directions holds, and
    /// for a cut whose far side the walk cannot bound
    /// ([`crate::bound_side::NoReach`]).
    reach: DividerReach<T>,
    /// Whether [`super::place()`] cut the corner here, clear of every edge
    /// and plane read beside it.
    placed: bool,
    /// How far the face itself runs along the divider: along a corner's,
    /// which its edges say nothing of, its first exit
    /// ([`super::run::face_run`]); along a cut, as the runs of its piece's
    /// two bounds bound it. What bounds the face's run any way from the point,
    /// where a face that touches itself there is not read along the divider
    /// ([`Star::run_past`]). `None` where that is not known: a face
    /// `face_run` does not read, and a cone's apex.
    run: Option<geom_brep::LeverBounds<T>>,
}

impl<T: Decide> Divider<T> {
    /// A divider of a corner of `sector`'s along the unit `dir`, read
    /// over `reach`: on a tangent plane with outward unit normal `n` it
    /// bends as the face's normal section along it; at a cone's apex (`n`
    /// `None`) along a ruling, straight.
    fn of(
        placed: bool,
        sector: &Sector<T>,
        dir: Vec3<T>,
        n: Option<Vec3<T>>,
        (reach, run): (DividerReach<T>, Option<geom_brep::LeverBounds<T>>),
    ) -> Self {
        Self {
            seam: sector.seam,
            section: match n {
                Some(n) => sector.bend.section(dir, n).map(|a| n * a),
                None => Some(Vec3::zero()),
            },
            reach,
            placed,
            run,
        }
    }
}

impl<T: Real> Bound<T> {
    /// Whether the bound is a divider that [`super::place()`] put clear of
    /// every edge and plane read beside it.
    pub(crate) fn clear(&self) -> bool {
        matches!(self.leaves, Leaves::Divider(d) if d.placed)
    }

    /// Whether the bound is an edge, not a divider.
    pub(crate) fn real(&self) -> bool {
        matches!(self.leaves, Leaves::Edge(_))
    }

    /// **The seam to the bound-side reading and the boolean's sector
    /// passes**, which read a bound as a [`BoundSupport`] until their own
    /// unit gives them the departure record
    /// (`work/lever/the-bound-side-reading-takes-the-departure-record.md`):
    /// an edge's as [`Departure::support`], a divider as a bisector at
    /// its corner's lever as they read it before the record.
    pub(crate) fn support(&self) -> BoundSupport<T> {
        match self.leaves {
            Leaves::Edge(departure) => departure.support(),
            Leaves::Divider(d) => BoundSupport::Bisector {
                arm: d.seam,
                bend: d.section,
                reach: d.reach,
                run: d.run,
            },
        }
    }

    /// The extent the bound is read over in a cone of directions, from
    /// below and from above: an edge's reach from the vertex, a divider's
    /// ([`Divider::reach`]), or why it has none.
    fn reach(&self) -> Result<geom_brep::LeverBounds<T>, NoReach> {
        match self.leaves {
            Leaves::Edge(departure) => Ok(departure.reach().outside_the_arm()),
            Leaves::Divider(d) => d.reach.over(),
        }
    }

    /// How far the bound's face runs along it: an edge's reach, a
    /// divider's own ([`Divider::run`]).
    fn run(&self) -> Option<geom_brep::LeverBounds<T>> {
        match self.leaves {
            Leaves::Edge(departure) => Some(departure.reach().outside_the_arm()),
            Leaves::Divider(d) => d.run,
        }
    }
}

/// What a sector's face is at the star's vertex: a tangent plane, or a
/// cone's apex, whose directions there are its rulings. A vertex within
/// the band of a cone's axis but off its apex has neither decided, and
/// the walk refuses it ([`StarFault::NearAxis`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum StarFace<T: Real> {
    /// The face's outward unit normal at the vertex.
    Tangent(OutwardNormal<T>),
    /// The vertex is the apex of the face's cone.
    Apex(ConeApex<T>),
}

impl<T: Decide> StarFace<T> {
    /// The face's outward normal along the direction `d` out of the
    /// vertex: its tangent plane's, or at a cone's apex the normal along
    /// the ruling `d` lies on, which is constant along it
    /// ([`ConeApex::normal_along`]).
    pub(crate) fn normal_along(&self, d: Vec3<T>) -> OutwardNormal<T> {
        match self {
            Self::Tangent(normal) => *normal,
            Self::Apex(apex) => apex.normal_along(d),
        }
    }
}

#[cfg(test)]
impl<T: Real> StarFace<T> {
    /// The tangent plane's normal; a row that reads an apex panics.
    #[allow(clippy::panic)]
    pub(crate) fn tangent(&self) -> Vec3<T> {
        match self {
            Self::Tangent(normal) => normal.vec(),
            Self::Apex(apex) => panic!("a tangent plane, not {apex:?}"),
        }
    }
}

/// The sector between two consecutive bounds of a star.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sector<T: Real> {
    /// The sector's face.
    pub face: FaceKey,
    /// The arm the shared walk read the face by.
    pub carrier: SectorCarrier,
    /// What the face is at the vertex.
    pub at: StarFace<T>,
    /// How the face bends at the vertex.
    pub bend: FaceBend<T>,
    /// The arm of the corner the sector is part of.
    pub arm: CornerArm<T>,
    /// **The seam**: the corner's lever as the readers that have not taken
    /// [`CornerArm`] read it (the boolean's sector passes, the split's
    /// germ order, the apex germ), the shorter of the corner's two
    /// edges' lengths as [`BoundSupport::lever`] reads them
    /// (`work/lever/the-bound-side-reading-takes-the-departure-record.md`).
    pub seam: Lever<T>,
}

/// **A vertex's star**: its bounds in orbit order, and the sector after
/// each. Sector `k` is the corner between `bounds[k]`, its CCW-last
/// bound (its own, the end), and `bounds[k + 1]`, its CCW-first (the
/// start), cyclically; every sector is convex in its own geometry and,
/// once refined ([`Star::refine`]), every datum's side is monotone
/// across it.
#[derive(Clone, Debug)]
pub(crate) struct Star<T: Real> {
    /// The vertex.
    pub vertex: VertexKey,
    /// The bounds, in orbit order.
    pub bounds: Vec<Bound<T>>,
    /// `sectors[k]` follows `bounds[k]`.
    pub sectors: Vec<Sector<T>>,
}

/// A datum the star is refined against: a surface through the vertex
/// whose side a verb reads off the star's bounds.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Datum<T: Real> {
    /// A plane through the vertex, by its unit normal: a splitting plane,
    /// a pierced face's tangent plane, a partner's.
    Plane(Vec3<T>),
    /// A partner's cone with its apex at the vertex.
    Cone(ConeApex<T>),
}

/// Why the walk read no star at a vertex.
#[derive(Clone, Copy, Debug)]
pub(crate) enum StarFault {
    /// The vertex has no edges.
    Lone,
    /// An orbit edge has no carrier: no curve, no direction.
    NoCarrier(EdgeKey),
    /// The shared walk did not resolve a sector's face.
    Face(SectorFaceError),
    /// The vertex lies within the band of a cone face's axis but off its
    /// apex: neither the tangent plane nor the apex is decided there.
    NearAxis(FaceKey),
    /// A corner's shape refused at its rungs.
    Shape(FaceKey, SectorFault),
    /// Whether a datum's extremum lies inside a sector is in the band.
    Cut(FaceKey, Escalation<WithinSectorRead>),
}

impl<T: Decide> Sector<T> {
    /// The directions the corner from `end` to `start` is divided at,
    /// clear of `around` ([`dividers`]), from its end: turned from the
    /// start about the face's normal, or at a cone's apex round its axis.
    fn divided(
        &self,
        end: Vec3<T>,
        start: Vec3<T>,
        around: &Around,
        band: Band,
    ) -> Option<Vec<Vec3<T>>> {
        let reach = self.seam.length().middle()?;
        let ray = |angle: f64| {
            // A share of the whole turn, so that a quarter or an eighth of it is one exactly. At
            // `Sym` the tier knows their sine and cosine, and knows nothing of those of `f64`'s
            // π/2.
            // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
            //   place: the turn a divider was placed at, any of which divides the corner
            // period: angle — the whole turn the share is of, at f64 as `place` writes it
            let angle = T::tau() * T::from_f64(angle / core::f64::consts::TAU);
            match self.at {
                StarFace::Tangent(normal) => {
                    start * angle.cos() + normal.vec().cross(start) * angle.sin()
                }
                StarFace::Apex(apex) => apex.ruling_from(start, angle),
            }
        };
        Some(
            dividers(around, ray, end, (reach, band))?
                .into_iter()
                .map(ray)
                .collect(),
        )
    }
}

impl<T: Real> Star<T> {
    /// Sector `k`'s CCW-first bound, its start.
    pub(crate) fn start(&self, k: usize) -> &Bound<T> {
        &self.bounds[(k + 1) % self.bounds.len()]
    }
}

/// **A vertex's orbit, each edge with its departure**, before any corner
/// is read: what the walk reads every corner from, and what a reader that
/// needs only some corners ([`crate::vertex_section`]) reads them from
/// one at a time ([`Orbit::corner`]).
#[derive(Clone, Debug)]
pub(crate) struct Orbit<T: Real> {
    /// The vertex.
    pub vertex: VertexKey,
    /// Each orbit edge's bound, in orbit order.
    pub edges: Vec<Bound<T>>,
    /// Each edge's departure, in orbit order.
    departures: Vec<Departure<T>>,
}

/// One corner of a star ([`Orbit::corner`]): its bounds from its own
/// edge across its dividers, `sectors[j]` the sector after `bounds[j]`.
#[derive(Clone, Debug)]
pub(crate) struct Corner<T: Real> {
    pub bounds: Vec<Bound<T>>,
    pub sectors: Vec<Sector<T>>,
}

impl<T: Decide> Orbit<T> {
    /// The orbit of `vertex`.
    ///
    /// # Errors
    ///
    /// [`StarFault::Lone`], [`StarFault::NoCarrier`].
    pub(crate) fn of(body: &Body<T>, vertex: VertexKey) -> Result<Self, StarFault> {
        let orbit = body.vertex_orbit_linked(vertex);
        if orbit.is_empty() {
            return Err(StarFault::Lone);
        }
        let mut edges = Vec::with_capacity(orbit.len());
        let mut departures = Vec::with_capacity(orbit.len());
        for he in orbit {
            let departure = Departure::of(body, vertex, he)?;
            edges.push(Bound {
                he,
                dir: departure.dir(),
                leaves: Leaves::Edge(departure),
            });
            departures.push(departure);
        }
        Ok(Self {
            vertex,
            edges,
            departures,
        })
    }

    /// **Corner `i`, the one after edge `i`, convex in its own geometry**:
    /// its bounds from edge `i` across its dividers, each with the sector
    /// after it (module docs of [`crate::star`], "The walk").
    ///
    /// # Errors
    ///
    /// [`StarFault::Face`], [`StarFault::NearAxis`], [`StarFault::Shape`].
    pub(crate) fn corner(
        &self,
        body: &Body<T>,
        i: usize,
        tips: &SlitTips,
        band: Band,
    ) -> Result<Corner<T>, StarFault> {
        let (vertex, n) = (self.vertex, self.edges.len());
        let p = body.resolve_vertex_point(vertex, Proven);
        let edge = self.edges[i];
        let he = edge.he;
        let (own, next) = (self.departures[i], self.departures[(i + 1) % n]);
        let resolved =
            crate::sector_face::resolve(body, vertex, he, band).map_err(StarFault::Face)?;
        let face = resolved.face;
        let view = body.proven_face(face);
        // The star is read over a split's or a boolean's finished body.
        let bend = FaceBend::at(view.expect_described(), view.sense(), p);
        let corner_bounds = tips.bounds(vertex, face, n == 1);
        let shape = |fault| StarFault::Shape(face, fault);
        let dirs = (own.dir(), next.dir());
        let arm = CornerArm::of(own.reach(), next.reach());
        let seam = own.support().lever().min(next.support().lever());
        let sector = |at| Sector {
            face,
            carrier: resolved.carrier,
            at,
            bend,
            arm,
            seam,
        };
        let mut bounds = vec![edge];
        // A corner the walk divides is reflex, a whole turn, or straight
        // (within the band of half a turn on either side, just under it
        // included), and its dividers are read at the lesser of its two
        // edges' reaches; at an apex they are rulings, which no cone of
        // directions holds.
        let turned = own
            .reach()
            .outside_the_arm()
            .min(next.reach().outside_the_arm());
        let mut divide = |dir: Vec3<T>, n: Option<Vec3<T>>, run, at| {
            let dir = UnitVec3::along(dir);
            let reach = match n {
                Some(_) => DividerReach::Over(turned),
                None => DividerReach::Without(NoReach::ApexRuling),
            };
            bounds.push(Bound {
                he,
                dir,
                leaves: Leaves::Divider(Divider::of(
                    false,
                    &sector(at),
                    dir.get(),
                    n,
                    (reach, run),
                )),
            });
        };
        let at = match resolved.at_vertex {
            VertexFace::NearAxis(_) => return Err(StarFault::NearAxis(face)),
            VertexFace::Tangent(normal) => {
                let at = StarFace::Tangent(normal);
                match corner_shape(dirs, arm, normal, corner_bounds, band).map_err(shape)? {
                    CornerShape::Sector(SectorShape { bisector, .. }) => {
                        if let Some(b) = bisector {
                            let run =
                                face_run(body, (face, normal.vec()), (vertex, &[]), b.get(), band);
                            divide(b.get(), Some(normal.vec()), run, at);
                        }
                    }
                    CornerShape::FullTurn(turn) => {
                        for q in turn.quarters(TurnOrder::FromOwn) {
                            let run = face_run(body, (face, normal.vec()), (vertex, &[]), q, band);
                            divide(q, Some(normal.vec()), run, at);
                        }
                    }
                }
                at
            }
            VertexFace::Apex(apex) => {
                let at = StarFace::Apex(apex);
                let read =
                    apex_corner_shape(dirs, arm, &apex, corner_bounds, band).map_err(shape)?;
                // A whole turn is quartered, a window over a half-turn
                // halved; the fractions run from the own bound.
                const QUARTERS: [geom_core::Lit; 3] = [
                    geom_core::lit!(0.75),
                    geom_core::lit!(0.5),
                    geom_core::lit!(0.25),
                ];
                const HALF: [geom_core::Lit; 1] = [geom_core::lit!(0.5)];
                let fractions: &[geom_core::Lit] = if read.whole_turn {
                    &QUARTERS
                } else if apex_over_half_turn(&apex, read.window, arm, band).map_err(shape)? {
                    &HALF
                } else {
                    &[]
                };
                for &k in fractions {
                    let r = apex.ruling_from(next.dir().get(), read.window * T::lit(k));
                    divide(r, None, None, at);
                }
                at
            }
        };
        // Every piece of the corner is the corner's own sector.
        let sectors = vec![sector(at); bounds.len()];
        Ok(Corner { bounds, sectors })
    }
}

impl<T: geom_brep::ScalarLanes> Star<T> {
    /// **How far each divider's face runs, read again where the face passes the
    /// point at other vertices too.** `passes` says of a divider of a face's
    /// which vertices those are, and whether the face holds it: where it does, its
    /// run is the face's first exit past their edges, and where it does not, or
    /// that is not known, what bounds the face's run any way from the point
    /// ([`bounded_run`]). A divider that `passes` answers nothing for keeps the run
    /// that the walk read.
    pub(crate) fn run_past<'a>(
        &mut self,
        body: &Body<T>,
        passes: impl Fn(FaceKey, &Bound<T>) -> Option<(&'a [VertexKey], bool)>,
        band: Band,
    ) {
        use crate::rv;
        use std::sync::atomic::Ordering::Relaxed;
        if rv::is(rv::NOPAST) { return; }
        for (bound, sector) in self.bounds.iter_mut().zip(&self.sectors) {
            let Some((tied, held)) = (!bound.real())
                .then(|| passes(sector.face, bound))
                .flatten()
            else {
                continue;
            };
            let (Leaves::Divider(divider), StarFace::Tangent(normal)) =
                (&mut bound.leaves, sector.at)
            else {
                continue;
            };
            let (face, at) = (sector.face, (self.vertex, tied));
            let along = || face_run(body, (face, normal.vec()), at, bound.dir.get(), band);
            rv::PASSED.fetch_add(1, Relaxed);
            let exact = held.then(along).flatten();
            divider.run = exact.or_else(|| {
                rv::BOUNDED.fetch_add(1, Relaxed);
                let b = bounded_run(body, face, at, band);
                if b.is_none() { rv::BOUNDEDNONE.fetch_add(1, Relaxed); }
                b
            });
            if rv::is(rv::CHECK) {
                if let (Some(run), Some((brute, sides))) = (divider.run, super::run::rv_brute(body, face, normal.vec(), self.vertex, bound.dir.get())) {
                    rv::CHECKED.fetch_add(1, Relaxed);
                    let f = |x: T| -> f64 { format!("{x:?}").parse().unwrap_or(f64::NAN) };
                    let below = f(run.below().length());
                    let above = f(run.above().length());
                    if sides > 0 && (below > brute * (1.0 + 1e-3) || above < brute * (1.0 - 1e-3)) {
                        rv::LONG.lock().unwrap().push(format!("{} run [{below:.5}, {above:.5}] brute {brute:.5} on {sides} sides, held {held}", if exact.is_some() { "EXACT" } else { "bounded" }));
                    }
                }
            }
        }
    }
}

impl<T: Decide> Star<T> {
    /// **The star of `vertex`, convex in its own geometry** (module docs
    /// of [`crate::star`], "The walk"): every corner of its [`Orbit`].
    /// `tips` are the body's slit tips, read at rest.
    ///
    /// # Errors
    ///
    /// [`StarFault`].
    pub(crate) fn walk(
        body: &Body<T>,
        vertex: VertexKey,
        tips: &SlitTips,
        band: Band,
    ) -> Result<Self, StarFault> {
        let orbit = Orbit::of(body, vertex)?;
        let mut star = Self {
            vertex,
            bounds: Vec::with_capacity(orbit.edges.len() + 2),
            sectors: Vec::with_capacity(orbit.edges.len() + 2),
        };
        for i in 0..orbit.edges.len() {
            let corner = orbit.corner(body, i, tips, band)?;
            star.bounds.extend(corner.bounds);
            star.sectors.extend(corner.sectors);
        }
        Ok(star)
    }

    /// The star's dividers, each by the index of the edge before it, its
    /// corner's.
    pub(crate) fn dividers(&self) -> impl Iterator<Item = (usize, &Bound<T>)> {
        let mut corner = 0;
        self.bounds
            .iter()
            .enumerate()
            .filter_map(move |(k, bound)| {
                if bound.real() {
                    corner = k;
                }
                (!bound.real()).then_some((corner, bound))
            })
    }

    /// The corners with a divider in doubt ([`Around::doubts`]), as
    /// [`Self::dividers`] names them.
    pub(super) fn doubted(&self, around: &Around, band: Band) -> Vec<usize> {
        let doubts = |(corner, bound): (usize, &Bound<T>)| match bound.leaves {
            Leaves::Divider(d) => around
                .doubts(bound.dir.get(), d.section, d.seam, band)
                .then_some(corner),
            Leaves::Edge(_) => None,
        };
        let mut corners: Vec<usize> = self.dividers().filter_map(doubts).collect();
        corners.dedup();
        corners
    }

    /// The corners to cut again: `doubted`, and every divided one whose face
    /// lies along one of `planes`.
    pub(super) fn cut_again(&self, doubted: &[usize], planes: &[Beside], band: Band) -> Vec<usize> {
        let mut corners: Vec<usize> = self.dividers().map(|(corner, _)| corner).collect();
        corners.dedup();
        corners.retain(|&k| {
            let own = super::place::plane(&self.sectors[k]);
            let along = own.is_some_and(|own| planes.iter().any(|p| own.lies_along(p, band)));
            doubted.contains(&k) || along
        });
        corners
    }

    /// The corners `again` of this star of `body` cut again, clear of
    /// `around` ([`super::place()`]). A new cut is read as far out as the one
    /// it replaces, which its corner's edges give; how far the face runs is
    /// read along the new cut.
    pub(super) fn recut(&mut self, body: &Body<T>, around: &Around, again: &[usize], band: Band) {
        let vertex = self.vertex;
        let n = self.bounds.len();
        let (mut bounds, mut sectors) = (Vec::with_capacity(n), Vec::with_capacity(n));
        let mut k = 0;
        while k < n {
            let (own, sector) = (self.bounds[k], self.sectors[k]);
            let cuts = self.bounds[k + 1..]
                .iter()
                .take_while(|b| !b.real())
                .count();
            let next = self.start(k + cuts).dir;
            let placed = match self.bounds.get(k + 1).map(|b| b.leaves) {
                Some(Leaves::Divider(was)) if again.contains(&k) => sector
                    .divided(own.dir.get(), next.get(), around, band)
                    .map(|dirs| {
                        let n = match sector.at {
                            StarFace::Tangent(normal) => Some(normal.vec()),
                            StarFace::Apex(_) => None,
                        };
                        let bound = |dir: Vec3<T>| {
                            let unit = UnitVec3::along(dir);
                            let run = n.and_then(|n| {
                                let at = (vertex, &[][..]);
                                face_run(body, (sector.face, n), at, unit.get(), band)
                            });
                            let read = (was.reach, run);
                            Bound {
                                he: own.he,
                                dir: unit,
                                leaves: Leaves::Divider(Divider::of(true, &sector, dir, n, read)),
                            }
                        };
                        dirs.into_iter().map(bound).collect::<Vec<_>>()
                    }),
                _ => None,
            };
            bounds.push(own);
            // A corner no new divider reads clear in is left as it was.
            bounds.extend(placed.unwrap_or_else(|| self.bounds[k + 1..=k + cuts].to_vec()));
            sectors.resize(bounds.len(), sector);
            k += 1 + cuts;
        }
        (self.bounds, self.sectors) = (bounds, sectors);
    }

    /// **The star refined against `datums`** (module docs of
    /// [`crate::star`], "Refinement"): each sector is cut at every
    /// datum's extremum strictly inside it, so that every datum's side
    /// is monotone across every sector.
    ///
    /// # Errors
    ///
    /// [`StarFault::Shape`] or [`StarFault::Cut`] where whether an
    /// extremum lies inside a sector is in the band.
    pub(crate) fn refine(&mut self, datums: &[Datum<T>], band: Band) -> Result<(), StarFault> {
        self.refine_first(self.sectors.len(), datums, band)
    }

    /// [`Self::refine`] of the star's first `pieces` sectors alone: a
    /// reader that holds one corner and the bound after it
    /// ([`crate::vertex_section`]) refines that corner and nothing past it.
    ///
    /// # Errors
    ///
    /// As [`Self::refine`].
    pub(crate) fn refine_first(
        &mut self,
        mut pieces: usize,
        datums: &[Datum<T>],
        band: Band,
    ) -> Result<(), StarFault> {
        let mut k = 0;
        while k < pieces {
            let mut cut = None;
            for datum in datums {
                // question-mark: not-a-search — every datum's extremum inside a sector is cut, and
                // one in band stays in band of the bound it is near through every later cut.
                if let Some(dir) = self.extremum_inside(k, datum, band)? {
                    cut = Some(dir);
                    break;
                }
            }
            let Some(dir) = cut else {
                k += 1;
                continue;
            };
            let s = self.sectors[k];
            let n = match s.at {
                StarFace::Tangent(normal) => Some(normal.vec()),
                StarFace::Apex(_) => None,
            };
            let he = self.bounds[k].he;
            let reach = match n {
                Some(n) => self.cut_reach(k, dir, n),
                None => (DividerReach::Without(NoReach::ApexRuling), None),
            };
            self.bounds.insert(
                k + 1,
                Bound {
                    he,
                    dir: UnitVec3::along(dir),
                    leaves: Leaves::Divider(Divider::of(false, &s, dir, n, reach)),
                },
            );
            self.sectors.insert(k + 1, s);
            pieces += 1;
        }
        Ok(())
    }

    /// **The far side along `dir` of sector `k` of a tangent plane of
    /// unit normal `n`**, `dir` strictly inside it: `dir` is along
    /// `wₑ·ê + wₛ·ŝ` over the sector's end and start with
    /// `wₑ = (ŝ × dir)·n` and `wₛ = (dir × ê)·n`, the two readings that
    /// decided `dir` inside
    /// ([`tangent_extrema_inside`]), and it reads the segment joining the
    /// two bounds' far points ([`geom_brep::Spread::far_side`]).
    /// Without a reach where a bound has none, for that bound's reason,
    /// and [`NoReach::CutWithoutFarSide`] where the far side has none. It
    /// is the arithmetic of
    /// [`crate::link::Dir::drawn`] (the cone's `Picture::cut`), which the
    /// walk, below the cone, does not call;
    /// `star::walk::tests::a_curved_corners_divider_and_cuts_read_both_bounds_of_its_reach`
    /// holds the two together. Beside it, how far the face runs along the
    /// cut: the same over the two bounds' runs, where both are known.
    fn cut_reach(
        &self,
        k: usize,
        dir: Vec3<T>,
        n: Vec3<T>,
    ) -> (DividerReach<T>, Option<geom_brep::LeverBounds<T>>) {
        let (end, start) = (self.bounds[k], *self.start(k));
        let (e, s) = (end.dir.get(), start.dir.get());
        let (we, ws) = (s.cross(dir).dot(n), dir.cross(e).dot(n));
        let far = |re, rs| {
            geom_brep::Spread::of_reach(re)
                .weighted(we)
                .plus(geom_brep::Spread::of_reach(rs).weighted(ws))
                .far_side((e * we + s * ws).norm())
        };
        let run = end.run().zip(start.run()).and_then(|(re, rs)| far(re, rs));
        let reach = match (end.reach(), start.reach()) {
            (Err(why), _) | (_, Err(why)) => DividerReach::Without(why),
            (Ok(re), Ok(rs)) => far(re, rs).map_or(
                DividerReach::Without(NoReach::CutWithoutFarSide),
                DividerReach::Over,
            ),
        };
        (reach, run)
    }

    /// The first extremum of `datum`'s side strictly inside sector `k`,
    /// nearest its own bound, if any: one reading per sector kind, at the
    /// apex [`apex_extrema_inside`] and in a tangent plane
    /// [`tangent_extrema_inside`] (whose docs say why they are two).
    fn extremum_inside(
        &self,
        k: usize,
        datum: &Datum<T>,
        band: Band,
    ) -> Result<Option<Vec3<T>>, StarFault> {
        let s = &self.sectors[k];
        let (end, start) = (self.bounds[k].dir.get(), self.start(k).dir.get());
        match (&s.at, datum) {
            (StarFace::Tangent(_), Datum::Plane(_)) => Ok(None),
            (StarFace::Apex(apex), Datum::Plane(_) | Datum::Cone(_)) => {
                let across = match datum {
                    Datum::Plane(n) => *n,
                    Datum::Cone(other) => other.axis().get(),
                };
                let window = apex.azimuth_from(start, end);
                Ok(
                    apex_extrema_inside(apex, (start, window), across, s.arm, band)
                        .map_err(|fault| StarFault::Shape(s.face, fault))?
                        .into_iter()
                        .next(),
                )
            }
            (StarFace::Tangent(normal), Datum::Cone(other)) => {
                tangent_extrema_inside(normal.vec(), (start, end), other, s.arm, band)
                    .map_err(|raised| StarFault::Cut(s.face, raised))
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::construction::{FaceSurface, MevSite};
    use geom_core::{Point3, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A cone of half-angle `alpha` about `+z` from the origin carrying the
    /// one face of a body whose one edge, a ruling, runs from `from` on the
    /// cone to `to` on it: the face's loop walks the edge out and back.
    fn strut_on_cone(alpha: f64, from: Point3<f64>, to: Point3<f64>) -> (Body<f64>, VertexKey) {
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(from, geom_brep::FaceSense::ALONG).unwrap();
        body.set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: geom::Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    geom::ConeSlope::fixture_half_angle(alpha),
                )),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        body.mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            to,
            Tol::witness(),
        )
        .unwrap();
        (body, seed.vertex)
    }

    /// [`strut_on_cone`] from the apex with a second ruling from it to
    /// `second`: the face's two corners at the apex part its turn
    /// between the two rulings.
    fn two_rulings_on_cone(
        alpha: f64,
        first: Point3<f64>,
        second: Point3<f64>,
    ) -> (Body<f64>, VertexKey) {
        let (mut body, apex) = strut_on_cone(alpha, Point3::origin(), first);
        let out = body.vertex_orbit_linked(apex)[0];
        body.mev_line(MevSite::Fan { he1: out, he2: out }, second, Tol::witness())
            .unwrap();
        (body, apex)
    }

    /// The cone's point at azimuth `u` and height `z`.
    fn on_cone(alpha: f64, u: f64, z: f64) -> Point3<f64> {
        let r = z * alpha.tan();
        Point3::new(r * u.cos(), r * u.sin(), z)
    }

    /// The window a sector at an apex spans, from its start round to its
    /// end in the face's sweep.
    fn window(star: &Star<f64>, k: usize) -> f64 {
        let StarFace::Apex(apex) = star.sectors[k].at else {
            panic!("sector {k} is not at an apex")
        };
        apex.azimuth_from(star.start(k).dir.get(), star.bounds[k].dir.get())
    }

    /// **A whole-turn corner at a cone's apex reads four pieces**: a
    /// strut's one ruling from the apex walks the face's whole turn round
    /// it, which the walk quarters, each piece a quarter-turn.
    #[test]
    fn a_whole_turn_apex_corner_reads_four_pieces() {
        let alpha = 0.5;
        let (body, apex) = strut_on_cone(alpha, Point3::origin(), on_cone(alpha, 0.3, 1.0));
        let star = Star::walk(&body, apex, &SlitTips::of(&body), band()).unwrap();
        assert_eq!(star.bounds.len(), 4, "four pieces: {star:?}");
        assert_eq!(
            star.bounds.iter().filter(|b| b.real()).count(),
            1,
            "one real bound, the ruling, and three dividers"
        );
        for b in star.bounds.iter().filter(|b| !b.real()) {
            assert!(
                matches!(
                    b.support(),
                    crate::bound_side::BoundSupport::Bisector {
                        reach: DividerReach::Without(NoReach::ApexRuling),
                        ..
                    }
                ),
                "an apex's divider is a ruling, which no cone of directions holds: {:?}",
                b.support()
            );
        }
        for k in 0..4 {
            let w = window(&star, k);
            assert!(
                (w - core::f64::consts::FRAC_PI_2).abs() < 1e-9,
                "piece {k} spans a quarter-turn, not {w}"
            );
        }
    }

    /// **Placing can cut a corner in more pieces than the walk did**, so a
    /// reader that counts them counts after it: a corner a slit 15ε wide
    /// leaves open the walk cuts once, where the cut's line lies in band of
    /// both edges' own; nowhere near there reads clear, so it is cut in four.
    #[test]
    fn a_corner_a_slit_leaves_open_is_cut_again_in_four() {
        let eps = Tol::witness().eps();
        let outline = [
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, -15.0 * eps),
        ];
        let body = crate::test_support::prism_z::<f64>(&outline, 0.0, 1.0, Tol::witness()).body;
        let slit = body
            .vertices()
            .map(|(v, _)| v)
            .find(|&v| {
                body.resolve_vertex_point(v, Proven)
                    .equals_exactly(Point3::origin())
            })
            .unwrap();
        let mut star = Star::walk(&body, slit, &SlitTips::of(&body), band()).unwrap();
        let pieces = star.sectors.len();
        super::super::place(&mut [(&body, &mut star)], Around::default(), band());
        assert_eq!(star.sectors.len(), pieces + 2, "{star:?}");
        assert!(star.dividers().all(|(_, cut)| cut.clear()), "{star:?}");
    }

    /// **A straight corner cut again is cut square to its edges by
    /// identity**, not by value alone: the end face of a prism over symbolic
    /// scalars, at a vertex part way along a slanted side, with nothing
    /// beside it.
    #[test]
    fn a_straight_corner_is_cut_square_to_its_edges_as_an_identity() {
        use geom_core::{Expression as _, Interval, Real as _, Sym, sym};
        type S = Sym<Interval>;
        let zero = |x: S| x.expression().and_then(|e| e.proves_zero()).is_some();
        let outline = [(-3.0, -4.0), (0.0, 0.0), (6.0, 8.0), (-10.0, 8.0)];
        let budget = sym::SymBudget {
            max_terms: 4096,
            max_degree: 64,
        };
        let (square, _) = sym::with_session(budget, || {
            let body = crate::test_support::prism_z::<S>(&outline, 0.0, 1.0, Tol::witness()).body;
            let on_the_side = body
                .vertices()
                .map(|(v, _)| v)
                .find(|&v| {
                    let p = body.resolve_vertex_point(v, Proven);
                    [p.x, p.y, p.z].into_iter().all(zero)
                })
                .unwrap();
            let star = Star::walk(&body, on_the_side, &SlitTips::of(&body), band()).unwrap();
            let (corner, _) = star.dividers().next().unwrap();
            let edge = |k: usize| star.bounds[k % star.bounds.len()].dir.get();
            // The corner's own divider stands between its two edges.
            let (end, start) = (edge(corner), edge(corner + 2));
            star.sectors[corner]
                .divided(end, start, &Around::default(), band())
                .unwrap()
                .into_iter()
                .map(|cut| (zero(cut.dot(end)), zero(cut.dot(start))))
                .collect::<Vec<_>>()
        });
        assert_eq!(square, [(true, true)]);
    }

    /// **Every sector is convex, and every datum's side is monotone across
    /// it after refinement.** Two rulings at an apex three quarter-turns
    /// apart, alone and against a tilted plane (the wider corner's window
    /// lies between a half-turn and a whole turn, so only its halving keeps
    /// it under a half-turn); the strut's whole turn at the apex refined
    /// against tilted planes and a partner cone at the apex, and a cube's
    /// corner refined against tilted partner cones: each apex sector spans
    /// under a half-turn and each tangent sector under a half-turn about
    /// its normal, and along each sector, sampled at nine directions, every
    /// datum's side runs one way.
    #[test]
    fn every_sector_is_convex_and_every_datums_side_monotone_after_refinement() {
        let alpha = 0.5;
        let (cone, apex) = strut_on_cone(alpha, Point3::origin(), on_cone(alpha, 0.3, 1.0));
        // Two rulings three quarter-turns apart: one corner's window lies
        // strictly between a half-turn and a whole turn.
        let wide = core::f64::consts::PI * 1.5;
        let (fan, fan_apex) = two_rulings_on_cone(
            alpha,
            on_cone(alpha, 0.3, 1.0),
            on_cone(alpha, 0.3 + wide, 1.0),
        );
        let cube = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let corner = cube
            .vertices()
            .map(|(k, _)| k)
            .find(|&v| {
                cube.resolve_vertex_point(v, Proven)
                    .equals_exactly(Point3::origin())
            })
            .unwrap();
        let tilted = |x: f64, y: f64, z: f64| Vec3::new(x, y, z).normalize();
        let partner = |axis: Vec3<f64>| {
            ConeApex::stated(
                Point3::origin(),
                geom_core::UnitVec3::along(axis),
                0.3,
                axis.cross(Vec3::unit_x()).normalize(),
                geom_brep::FaceSense::ALONG,
            )
        };
        let rows = [
            (&fan, fan_apex, vec![]),
            (&fan, fan_apex, vec![Datum::Plane(tilted(0.3, 1.0, -0.2))]),
            (&cone, apex, vec![Datum::Plane(tilted(0.3, 1.0, -0.2))]),
            (&cone, apex, vec![Datum::Plane(tilted(1.0, 0.2, 0.4))]),
            (
                &cone,
                apex,
                vec![
                    Datum::Plane(tilted(0.3, 1.0, -0.2)),
                    Datum::Cone(partner(tilted(1.0, -0.5, 0.3))),
                ],
            ),
            (
                &cube,
                corner,
                vec![Datum::Cone(partner(tilted(1.0, 2.0, 3.0)))],
            ),
            (
                &cube,
                corner,
                vec![Datum::Cone(partner(tilted(-1.0, 0.5, 0.2)))],
            ),
        ];
        let mut cuts = 0;
        for (row, (body, vertex, datums)) in rows.iter().enumerate() {
            let mut star = Star::walk(body, *vertex, &SlitTips::of(body), band()).unwrap();
            let walked = star.bounds.len();
            star.refine(datums, band()).unwrap();
            cuts += star.bounds.len() - walked;
            for k in 0..star.sectors.len() {
                let (end, start) = (star.bounds[k].dir.get(), star.start(k).dir.get());
                // The sector's directions from its start to its end.
                let along: Vec<Vec3<f64>> = match star.sectors[k].at {
                    StarFace::Apex(apex) => {
                        let w = window(&star, k);
                        assert!(w < core::f64::consts::PI, "row {row}, sector {k}: {w}");
                        (0..9)
                            .map(|j| apex.ruling_from(start, w * f64::from(j) / 8.0))
                            .collect()
                    }
                    StarFace::Tangent(n) => {
                        let sweep = start.cross(end).dot(n.vec());
                        assert!(sweep > 0.0, "row {row}, sector {k}: convex, {sweep}");
                        (0..9)
                            .map(|j| {
                                let t = f64::from(j) / 8.0;
                                (start * (1.0 - t) + end * t).normalize()
                            })
                            .collect()
                    }
                };
                for datum in datums {
                    let across = match datum {
                        Datum::Plane(n) => *n,
                        Datum::Cone(c) => c.axis().get(),
                    };
                    let side: Vec<f64> = along.iter().map(|d| d.dot(across)).collect();
                    let steps: Vec<f64> = side.windows(2).map(|w| w[1] - w[0]).collect();
                    assert!(
                        steps.iter().all(|&s| s >= -1e-12) || steps.iter().all(|&s| s <= 1e-12),
                        "row {row}, sector {k}: {datum:?}'s side turns inside it: {side:?}"
                    );
                }
            }
        }
        assert!(cuts >= 4, "the rows cut at their datums' extrema: {cuts}");
    }

    /// **A reflex corner's bisector is read at the lesser of its two
    /// edges' reaches, whichever edge comes first in the orbit.** An
    /// L-shaped prism's reflex profile corner at `(1, 1)` leaves along
    /// edges of lengths 3 and 2; the top face's corner and the bottom
    /// face's there are turned past half a turn, and the two faces meet
    /// the two edges in opposite orders round their vertices. Each
    /// corner's bisector reads no farther than the shorter edge, 2.
    #[test]
    fn a_reflex_corners_bisector_reads_its_shorter_edges_reach() {
        let profile = [
            (0.0, 0.0),
            (4.0, 0.0),
            (4.0, 1.0),
            (1.0, 1.0),
            (1.0, 3.0),
            (0.0, 3.0),
        ];
        let prism = crate::test_support_fixtures::prism::<f64>(&profile, 0.5, Tol::witness());
        for (name, vertex) in [("top", prism.top[3]), ("bottom", prism.bottom[3])] {
            let star = Star::walk(&prism.body, vertex, &SlitTips::of(&prism.body), band()).unwrap();
            let reaches: Vec<_> = star
                .bounds
                .iter()
                .filter(|b| !b.real())
                .map(|b| match b.support() {
                    crate::bound_side::BoundSupport::Bisector { reach, .. } => reach,
                    other => panic!("{name}: a divider stands on its bisector: {other:?}"),
                })
                .collect();
            assert_eq!(
                reaches.len(),
                1,
                "{name}: the reflex corner holds one bisector: {star:?}"
            );
            let DividerReach::Over(geom_brep::LeverBounds::Exact(l)) = reaches[0] else {
                panic!("{name}: two chords' reach is exact: {reaches:?}")
            };
            assert!(
                (l.length() - 2.0).abs() < 1e-12,
                "{name}: the shorter edge's reach, 2: {l:?}"
            );
        }
    }

    /// **A straight corner's divider between two curved departures reads
    /// their lesser reach at both bounds, and a cut beside it the segment
    /// joining its bounds' far points at each bound.** The oblique rim
    /// ([`crate::test_support_fixtures::oblique_rim_wall_from`]) at
    /// `cos φ = 0.1`, its vertex the end of the ellipse's minor axis: the
    /// rim leaves it both ways, its reach from the vertex √101 from below
    /// and its cover's from above, under 11.5. The wall's and the cap's
    /// corners there are straight, so each holds a divider over that reach
    /// from below and from above, not one bound of it. Refined against
    /// tilted partner cones at the vertex, each cut in a piece between the rim and a divider
    /// reaches, at each bound, where its ray meets the chord joining the
    /// two bounds' far points at that bound.
    #[test]
    fn a_curved_corners_divider_and_cuts_read_both_bounds_of_its_reach() {
        let phi = 0.1_f64.acos();
        let (body, _, vertex) = crate::test_support_fixtures::oblique_rim_wall_from::<f64>(
            phi,
            core::f64::consts::FRAC_PI_2,
        );
        let walked = Star::walk(&body, vertex, &SlitTips::of(&body), band()).unwrap();
        let rim = walked
            .bounds
            .iter()
            .find_map(|b| match b.leaves {
                Leaves::Edge(d) => Some(d.reach().outside_the_arm()),
                Leaves::Divider(_) => None,
            })
            .expect("the rim leaves the vertex");
        assert!(
            rim.above().length() > rim.below().length() + 0.1,
            "the rim's reach is known between two bounds: {rim:?}"
        );
        let mut dividers = 0;
        for b in walked.bounds.iter().filter(|b| !b.real()) {
            let crate::bound_side::BoundSupport::Bisector {
                reach: DividerReach::Over(reach),
                ..
            } = b.support()
            else {
                panic!("a straight corner's divider has a reach: {:?}", b.support())
            };
            assert!(
                reach.below().length() == rim.below().length()
                    && reach.above().length() == rim.above().length(),
                "the divider reads the rim's reach at both bounds: {reach:?}, {rim:?}"
            );
            dividers += 1;
        }
        assert!(
            dividers >= 2,
            "the wall's and the cap's corners are straight: {walked:?}"
        );
        let reach_of = |b: &Bound<f64>| b.reach().expect("every bound here has a reach");
        let mut cuts = 0;
        let at = body.resolve_vertex_point(vertex, Proven);
        for n in [
            Vec3::new(1.0, 2.0, 0.5),
            Vec3::new(-0.5, 1.0, 1.0),
            Vec3::new(0.7, -2.0, -1.0),
            Vec3::new(0.3, 1.0, -0.4),
        ] {
            let axis = n.normalize();
            let partner = ConeApex::stated(
                at,
                geom_core::UnitVec3::along(axis),
                0.3,
                axis.cross(Vec3::unit_y()).normalize(),
                geom_brep::FaceSense::ALONG,
            );
            let mut star = walked.clone();
            star.refine(&[Datum::Cone(partner)], band()).unwrap();
            let count = star.bounds.len();
            for k in 0..star.sectors.len() {
                let (j, back, next) = (k, (k + count - 1) % count, (k + 1) % count);
                let cut = &star.bounds[j];
                let Leaves::Divider(_) = cut.leaves else {
                    continue;
                };
                // A cut stands between two bounds of the walk, each a rim
                // departure or a corner's divider.
                let (sb, eb) = (&star.bounds[back], &star.bounds[next]);
                if !walked
                    .bounds
                    .iter()
                    .any(|w| w.dir.get().equals_exactly(sb.dir.get()))
                    || !walked
                        .bounds
                        .iter()
                        .any(|w| w.dir.get().equals_exactly(eb.dir.get()))
                    || walked
                        .bounds
                        .iter()
                        .any(|w| w.dir.get().equals_exactly(cut.dir.get()))
                {
                    continue;
                }
                let d = cut.dir.get();
                let crate::bound_side::BoundSupport::Bisector {
                    reach: DividerReach::Over(reach),
                    ..
                } = cut.support()
                else {
                    panic!("a cut on a tangent plane has a reach: {:?}", cut.support())
                };
                // The cone draws the same far side between the two bounds
                // ([`crate::link::Dir::drawn`], as its `Picture::cut` weights it).
                let StarFace::Tangent(m) = star.sectors[j].at else {
                    panic!("the rim's pieces are tangent planes")
                };
                let m = m.vec();
                let a = crate::link::Dir::of_bound(sb.dir.get(), sb.support()).unwrap();
                let b = crate::link::Dir::of_bound(eb.dir.get(), eb.support()).unwrap();
                let (ua, ub) = (a.unit().get(), b.unit().get());
                let wedge = ua.cross(ub).dot(m);
                let drawn = crate::link::Dir::drawn(
                    a,
                    d.cross(ub).dot(m) / wedge / a.sum_norm(),
                    b,
                    ua.cross(d).dot(m) / wedge / b.sum_norm(),
                )
                .expect("a ray strictly inside the piece");
                for (cone, walk) in [
                    (drawn.arm().below(), reach.below()),
                    (drawn.arm().above(), reach.above()),
                ] {
                    assert!(
                        (cone.length() - walk.length()).abs() < 1e-12 * walk.length(),
                        "cone {n:?}, cut {j}: the cone draws {:?}, the walk {reach:?}",
                        drawn.arm()
                    );
                }
                let (rs, re) = (reach_of(sb), reach_of(eb));
                for (side, got) in [
                    (geom_brep::LeverSide::Below, reach.below()),
                    (geom_brep::LeverSide::Above, reach.above()),
                ] {
                    let s = sb.dir.get() * rs.at(side).length();
                    let e = eb.dir.get() * re.at(side).length();
                    let normal = s.cross(e);
                    let t = s.cross(e - s).dot(normal) / d.cross(e - s).dot(normal);
                    assert!(
                        (got.length() - t).abs() < 1e-9 * t,
                        "cone {n:?}, cut {j}, {side:?}: the chord's crossing {t}, read {got:?}"
                    );
                }
                cuts += 1;
            }
        }
        assert!(
            cuts >= 2,
            "the partner cones' extrema cut the rim's pieces: {cuts}"
        );
    }

    /// **A cut inside a piece reads the segment joining its bounds' far
    /// points.** A box's corner at the origin leaves along edges of lengths
    /// 1, 3 and 2; refined against a tilted partner cone at the corner, each
    /// cut lies strictly inside a face's quarter-turn and reaches as far as
    /// its ray meets the chord between the two edges' far vertices, not
    /// the lesser of the two edges' reaches.
    #[test]
    fn a_refine_cut_reaches_the_chord_between_its_bounds_far_points() {
        let profile = [(0.0, 0.0), (1.0, 0.0), (1.0, 3.0), (0.0, 3.0)];
        let prism = crate::test_support_fixtures::prism::<f64>(&profile, 2.0, Tol::witness());
        let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
        let partner = ConeApex::stated(
            Point3::origin(),
            geom_core::UnitVec3::along(axis),
            0.3,
            axis.cross(Vec3::unit_x()).normalize(),
            geom_brep::FaceSense::ALONG,
        );
        let mut star = Star::walk(
            &prism.body,
            prism.bottom[0],
            &SlitTips::of(&prism.body),
            band(),
        )
        .unwrap();
        assert!(
            star.bounds.iter().all(Bound::real),
            "a box's corners need no divider"
        );
        star.refine(&[Datum::Cone(partner)], band()).unwrap();
        let far = |b: &Bound<f64>| match b.leaves {
            Leaves::Edge(departure) => match departure.behind() {
                crate::star::Behind::LineEdge { base, far } => far - base,
                other => panic!("a box's edge is a line: {other:?}"),
            },
            Leaves::Divider(_) => panic!("only edges are asked for their far vertex"),
        };
        let n = star.bounds.len();
        let mut cuts = 0;
        for j in (0..n).filter(|&j| !star.bounds[j].real()) {
            let real = |i: &usize| star.bounds[*i].real();
            let back = (1..n).map(|i| (j + n - i) % n).find(real).unwrap();
            let next = (1..n).map(|i| (j + i) % n).find(real).unwrap();
            let (s, e) = (far(&star.bounds[back]), far(&star.bounds[next]));
            let d = star.bounds[j].dir.get();
            let normal = s.cross(e);
            let t = s.cross(e - s).dot(normal) / d.cross(e - s).dot(normal);
            let crate::bound_side::BoundSupport::Bisector {
                reach: DividerReach::Over(reach),
                ..
            } = star.bounds[j].support()
            else {
                panic!("a cut stands on its reach: {:?}", star.bounds[j].support())
            };
            let shorter = s.norm().min(e.norm());
            assert!(
                (t - shorter).abs() > 1e-3,
                "cut {j}: the chord's crossing is not the shorter edge's reach: {t}"
            );
            for l in [reach.below(), reach.above()] {
                assert!(
                    (l.length() - t).abs() < 1e-9 * t,
                    "cut {j} reaches {t}: {reach:?}"
                );
            }
            cuts += 1;
        }
        assert!(
            cuts >= 1,
            "the partner cone's extremum cuts a face: {star:?}"
        );
    }
}
