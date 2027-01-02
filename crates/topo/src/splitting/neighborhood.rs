//! The ON-vertex neighbourhood: the vertex's [`Star`] read against the
//! split plane, each bound's side before rules (a) and (b).
//!
//! The star is read with no corner cut ([`Star::undivided`]): its bounds
//! are the vertex's edges. What is the split's here is its reading of each
//! edge's side: a line edge's from its far vertex's record (a straight
//! edge's interior is its chord), a curved one's through the one
//! bound-side reading ([`crate::bound_side::read_plane_side`], with its
//! descent), its error vocabulary, and the carriers it cuts (plane,
//! cylinder of either section, cone, spline).
//!
//! What a corner passes between its two edges is read off the two
//! ([`crate::corner_pass`]), and a side that neither is on is an entry of the
//! neighbourhood of its own ([`Entry::Between`]), with no edge and no
//! direction.
//!
//! A corner at a cone's apex is a fan of rulings, and no plane's. Where its
//! two edges do not say that the plane crosses it once, its sides are those
//! of the plane's extremal rulings inside it
//! ([`crate::sector_shape::apex_extrema_inside`]): the side is monotone
//! between them. They are witnesses of that one answer, and no entry holds
//! one.
//!
//! # Sector geometry under OUR conventions (derived, mirror-checked)
//!
//! The orbit ([`crate::Body::vertex_orbit`], step `next(mate(he))`)
//! visits the half-edges leaving the base vertex `v` **clockwise viewed
//! from outside**. For orbit-consecutive `he_i`, `he_{i+1}`, the sector
//! between them is the corner of the face traversed
//! `… mate(he_i) → he_{i+1} …` — so the **sector's face is
//! `face(loop(mate(he_i)))`** (equivalently `face(loop(he_{i+1}))`),
//! an entry between the two edges among them. By the interior-left
//! rule the sector's interior directions sweep **from `dir(he_{i+1})`
//! counterclockwise (around the face's outward normal `n`) to
//! `dir(he_i)`** — the corner between the loop's incoming direction
//! reversed and its outgoing direction.

use geom_core::{Band, Decide, Lever, Margin, Vec3};
use slotmap::SecondaryMap;

use super::rules::{self, WallReading};
use super::{SectorReading, SplitPlane, SplitReduceError};
use crate::PlaneSide;
use crate::body::Body;
use crate::bound_side::BoundSupport;
use crate::corner_pass::{CornerStand, left_between, sides_passed};
use crate::entity::{HalfEdgeKey, VertexKey};
use crate::link::arc::{End, way_past};
use crate::plane_side::{EdgeSide, EntryFault, bound_side, side_of};
use crate::sector_face::{SectorCarrier, SectorFaceError};
use crate::sector_shape::SlitTips;
use crate::star::{Moved, Star, StarFace, StarFault};
use crate::validate::decide;
use geom_brep::sector_shape::{SectorFault, corner_turn};

impl SectorFaceError {
    /// The split's refusal of `vertex`, whose sector the walk could not
    /// resolve: a kind the split does not cut, or a cone's apex undecided.
    ///
    /// A spline wall with no one normal at the vertex, or whose image of
    /// the corner was not read, refuses as the section of that wall not
    /// read ([`super::WallSectionFault::NoNormal`]).
    pub(in crate::splitting) fn split_refusal(self, vertex: VertexKey) -> SplitReduceError {
        match self {
            Self::Pending { face } => SplitReduceError::PendingFace { face },
            Self::Crease {
                face,
                kind: geom::SurfaceKind::Nurbs,
                ..
            }
            | Self::Unplaced {
                face,
                kind: geom::SurfaceKind::Nurbs,
            } => SplitReduceError::WallSection {
                face,
                why: super::WallSectionFault::NoNormal,
            },
            Self::Unsupported { face, kind }
            | Self::Crease { face, kind, .. }
            | Self::Unplaced { face, kind } => {
                SplitReduceError::CurvedBooleanUnsupported { face, kind }
            }
            Self::ApexUndecided { face, diag } => {
                SplitReduceError::ApexUndecided { vertex, face, diag }
            }
        }
    }
}

impl StarFault {
    /// The split's refusal of `vertex`, whose star the walk did not read.
    pub(in crate::splitting) fn split_refusal(
        self,
        vertex: VertexKey,
        band: Band,
    ) -> SplitReduceError {
        let sliver = |face, diag| SplitReduceError::SliverSector {
            vertex,
            face,
            reading: SectorReading::Escalated(diag),
        };
        match self {
            Self::Lone => SplitReduceError::LoneVertex { vertex },
            Self::NoCarrier(edge) => SplitReduceError::NoCarrierAtVertex { vertex, edge },
            Self::Face(e) => e.split_refusal(vertex),
            Self::NearAxis(face) => SplitReduceError::VertexNearConeAxis { vertex, face, band },
            Self::Shape(face, SectorFault::NonFiniteChord) => {
                SplitReduceError::NonFiniteSectorChord { vertex, face }
            }
            Self::Shape(face, SectorFault::UnderflowedChord) => {
                SplitReduceError::UnderflowedSectorChord { vertex, face }
            }
            Self::Shape(face, SectorFault::Rung { diag, .. }) => sliver(face, diag),
            Self::Cut(face, why) => sliver(face, why.erased()),
        }
    }
}

/// **The split's star of `vertex`**: its edges and whole corners, every
/// sector's carrier one the split cuts (a sphere, a torus
/// and an approximated spline refuse here, C12.1, per arm: the shared
/// walk serves the Boolean's carriers, and the split's gate refuses those
/// kinds wherever the plane may meet them).
///
/// # Errors
///
/// [`StarFault::split_refusal`]'s, and the carrier refusals.
pub(super) fn split_star<T: Decide>(
    body: &Body<T>,
    vertex: VertexKey,
    band: Band,
) -> Result<Star<T>, SplitReduceError> {
    let star = Star::undivided(body, vertex, band)
        .map_err(|fault: StarFault| fault.split_refusal(vertex, band))?;
    for s in &star.sectors {
        let kind = match s.carrier {
            SectorCarrier::Plane
            | SectorCarrier::Cylinder
            | SectorCarrier::EllipticCylinder
            | SectorCarrier::Cone
            | SectorCarrier::Spline(geom::SurfaceKind::Nurbs) => continue,
            SectorCarrier::Sphere => geom::SurfaceKind::Sphere,
            SectorCarrier::Spheroid => geom::SurfaceKind::Spheroid,
            SectorCarrier::Torus => geom::SurfaceKind::Torus,
            SectorCarrier::Spline(kind) => kind,
        };
        return Err(SplitReduceError::CurvedBooleanUnsupported { face: s.face, kind });
    }
    Ok(star)
}

/// One entry of a vertex's neighbourhood against the plane, in the orbit's
/// order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Entry {
    /// The edge that is this bound of the star.
    Edge(usize),
    /// An arc inside the corner after this bound, on a side of the plane that
    /// neither edge beside it is on.
    Between(usize),
}

impl Entry {
    /// The sector that the directions after the entry lie in, up to the next.
    pub(super) fn sector(self) -> usize {
        match self {
            Self::Edge(k) | Self::Between(k) => k,
        }
    }

    /// The star's bound that the entry is; `None` of an arc between two.
    pub(super) fn edge(self) -> Option<usize> {
        match self {
            Self::Edge(k) => Some(k),
            Self::Between(_) => None,
        }
    }
}

/// One ON vertex's classified neighbourhood: its star, its entries with
/// each one's side (after rules (a) and (b)), and whether the plane held it
/// before the rules sent it to one; and per corner how far out its sides are read,
/// which is where the line that the plane cuts it along is.
pub(super) struct Classified<T: geom_core::Real> {
    pub star: Star<T>,
    pub entries: Vec<Entry>,
    pub classes: Vec<PlaneSide>,
    pub in_plane: Vec<bool>,
    pub reaches: Vec<Lever<T>>,
}

impl<T: geom_core::Real> Classified<T> {
    /// The entries as the split's runs read them, which move the Above side.
    pub(super) fn moved(&self) -> Vec<Moved> {
        moved(&self.star, &self.entries, &self.classes)
    }
}

/// The `entries` of `star` as the split's runs read them, which move the
/// Above side.
pub(super) fn moved<T: geom_core::Real>(
    star: &Star<T>,
    entries: &[Entry],
    classes: &[PlaneSide],
) -> Vec<Moved> {
    entries
        .iter()
        .zip(classes)
        .map(|(entry, &class)| {
            let he = star.bounds[entry.sector()].he;
            Moved::of(he, entry.edge().is_some(), class == PlaneSide::Above)
        })
        .collect()
}

/// One entry of a classified neighbourhood: its orbit half-edge, whether
/// it is an edge or an arc between two, and its side after rules (a) and
/// (b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundClass {
    /// The orbit half-edge (starts at the base vertex): the entry's own
    /// edge, or the edge before its arc.
    pub he: HalfEdgeKey,
    /// Whether the entry is an edge of the orbit, not an arc of a corner
    /// that no edge beside it shares the side of.
    pub real: bool,
    /// The entry's side after rules (a) and (b).
    pub class: PlaneSide,
}

/// Builds and fully classifies ON vertex `vertex`'s neighbourhood: its
/// star against the plane, each edge's side ([`crate::plane_side::bound_side`]), what its
/// corners pass between their edges ([`crate::corner_pass`]), then rule (a) and
/// rule (b) ([`rules`]). Public so tests and the joining step can inspect
/// classification independently of insertion.
///
/// # Errors
///
/// [`SplitReduceError`] — sliver escalations, the consecutive-ON
/// invariant, a `vertex` that does not resolve or is a lone vertex, a
/// far vertex `sides` holds no verdict for, a null edge at `vertex`
/// ([`SplitReduceError::NoCarrierAtVertex`]), or a vertex near a cone's
/// axis ([`SplitReduceError::VertexNearConeAxis`]).
pub fn classify_neighborhood<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    vertex: VertexKey,
    band: Band,
) -> Result<Vec<BoundClass>, SplitReduceError> {
    let hood = classify(body, plane, sides, vertex, &SlitTips::of(body), band)?;
    Ok(hood
        .entries
        .iter()
        .zip(&hood.classes)
        .map(|(entry, &class)| BoundClass {
            he: hood.star.bounds[entry.sector()].he,
            real: entry.edge().is_some(),
            class,
        })
        .collect())
}

/// [`classify_neighborhood`], keeping the star, `tips` the body's slit
/// tips.
pub(super) fn classify<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    vertex: VertexKey,
    tips: &SlitTips,
    band: Band,
) -> Result<Classified<T>, SplitReduceError> {
    if body.get_vertex(vertex).is_none() {
        return Err(SplitReduceError::StaleVertex { vertex });
    }
    let star = split_star(body, vertex, band)?;
    let reference = geom_brep::ReferenceNormal::of_split_plane(plane.normal.get());
    let n = star.bounds.len();
    let mut edges = Vec::with_capacity(n);
    for (k, bound) in star.bounds.iter().enumerate() {
        let far = |far| {
            sides
                .get(far)
                .copied()
                .ok_or(SplitReduceError::UnrecordedSide { vertex: far })
        };
        edges.push(
            bound_side(body, bound, reference, far, band).map_err(|fault| match fault {
                EntryFault::Far(e) => e,
                EntryFault::Undecided(diag) => SplitReduceError::SliverSector {
                    vertex,
                    face: star.sectors[k].face,
                    reading: SectorReading::Escalated(diag),
                },
            })?,
        );
    }
    let corner = |k: usize| [edges[k], edges[(k + 1) % n]];
    let rulings = (0..n)
        .map(|k| extremal_rulings(&star, k, corner(k), plane, tips, band))
        .collect::<Result<Vec<_>, _>>()?;
    let mut classes: Vec<PlaneSide> = edges.iter().map(|edge| edge.class()).collect();
    let readings = rules::apply_rule_a(body, plane, &star, &rulings, &mut classes, band)?;
    let (mut entries, mut all) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let mut in_plane = Vec::with_capacity(n);
    for k in 0..n {
        entries.push(Entry::Edge(k));
        all.push(classes[k]);
        in_plane.push(edges[k].class() == PlaneSide::On);
        let inside = match star.sectors[k].at {
            StarFace::Tangent(_) => {
                let lever = readings[k].clear_reach().unwrap_or(star.sectors[k].seam);
                corner_passes(
                    &star,
                    (k, corner(k)),
                    plane,
                    (&readings[k], lever),
                    tips,
                    band,
                )?
            }
            StarFace::Apex(_) => left_between(
                corner(k).map(EdgeSide::class),
                rulings[k]
                    .iter()
                    .map(|&(_, side)| side)
                    .filter(|&side| side != PlaneSide::On),
            ),
        };
        for side in inside {
            entries.push(Entry::Between(k));
            all.push(side);
            in_plane.push(false);
        }
    }
    let mut classes = all;
    rules::apply_rule_b(body, &star, (&entries, &mut classes), &readings, band)?;
    Ok(Classified {
        entries,
        classes,
        in_plane,
        reaches: (0..n)
            .map(|k| readings[k].clear_reach().unwrap_or_else(|| star.span(k)))
            .collect(),
        star,
    })
}

/// **The plane's extremal rulings inside corner `k` of `star`, with each
/// one's side**, in the orbit's order, where its face is a cone at its apex:
/// none of another, and none where its two edges, on opposite sides, say that
/// the plane crosses it once.
fn extremal_rulings<T: Decide>(
    star: &Star<T>,
    k: usize,
    [own, next]: [EdgeSide; 2],
    plane: &SplitPlane<T>,
    tips: &SlitTips,
    band: Band,
) -> Result<Vec<(Vec3<T>, PlaneSide)>, SplitReduceError> {
    let sector = &star.sectors[k];
    let StarFace::Apex(apex) = sector.at else {
        return Ok(Vec::new());
    };
    if crate::star::apart(own.class().strict(), next.class().strict()) {
        return Ok(Vec::new());
    }
    let refused = |fault| StarFault::Shape(sector.face, fault).split_refusal(star.vertex, band);
    let (end, start) = (star.bounds[k].dir, star.start(k).dir);
    let bounds = tips.bounds(star.vertex, sector.face, star.bounds.len() == 1);
    let read =
        crate::sector_shape::apex_corner_shape((end, start), sector.arm, &apex, bounds, band)
            .map_err(refused)?;
    let normal = plane.normal.get();
    let window = (start.get(), read.window);
    let inside = crate::sector_shape::apex_extrema_inside(&apex, window, normal, sector.arm, band)
        .map_err(refused)?;
    let reference = geom_brep::ReferenceNormal::of_split_plane(normal);
    let along = BoundSupport::Extent(sector.seam);
    inside
        .into_iter()
        .map(
            |ruling| match crate::bound_side::read_plane_side(ruling, along, reference, band) {
                Ok(read) => Ok((ruling, side_of(read))),
                Err(fault) => Err(SplitReduceError::SliverSector {
                    vertex: star.vertex,
                    face: sector.face,
                    reading: SectorReading::Escalated(fault.diag()),
                }),
            },
        )
        .collect()
}

/// **What corner `k` of `star`, of a face with a tangent plane at the vertex,
/// passes between its two edges** ([`sides_passed`]), `reading` what rule (a) read
/// of its face and `lever` the reach that the corner's points are read at: the
/// face's own, which an edge's need not be.
fn corner_passes<T: Decide>(
    star: &Star<T>,
    (k, edges): (usize, [EdgeSide; 2]),
    plane: &SplitPlane<T>,
    (reading, lever): (&WallReading<T>, Lever<T>),
    tips: &SlitTips,
    band: Band,
) -> Result<Vec<PlaneSide>, SplitReduceError> {
    let (vertex, sector) = (star.vertex, &star.sectors[k]);
    let StarFace::Tangent(normal) = sector.at else {
        unreachable!("a corner at a cone's apex is read by its rulings")
    };
    let sliver = |diag| SplitReduceError::SliverSector {
        vertex,
        face: sector.face,
        reading: SectorReading::Escalated(diag),
    };
    let dirs = (star.bounds[k].dir, star.start(k).dir);
    let edge = |end| match end {
        End::Out => dirs.1.get(),
        End::Back => dirs.0.get(),
    };
    let off = |direction: Vec3<T>| Margin::levered(direction.dot(plane.normal.get()), lever);
    // An edge that reads along the plane at its own length, at that reach.
    let bearing = |end| {
        decide(crate::rows::SplitRuleRead::Bearing, off(edge(end)), band)
            .map_err(|why| sliver(why.erased()))
    };
    let sweep = |end| {
        way_past(normal.vec(), edge(end), |on| {
            geom_core::k_stats::decide_nonzero(crate::rows::SplitRuleRead::Sweep, off(on), band)
                .map_err(|why| sliver(why.erased()))
        })
    };
    // A curved wall is its tangent plane to first order alone. Where the plane is not
    // told from that at an edge held in it, the wall's bend says which side it leaves
    // to, and no reading here does, however far the corner turns.
    // Two such edges of a wall that the plane grazes are read by the graze.
    let held = edges.map(|edge| matches!(edge, EdgeSide::Held(_)));
    let grazed = held == [true, true] && !matches!(reading, WallReading::Clear { .. });
    if sector.carrier != SectorCarrier::Plane && !grazed {
        for (held, end) in held.into_iter().zip([End::Back, End::Out]) {
            if held {
                sweep(end)?;
            }
        }
    }
    sides_passed(
        edges,
        || match reading {
            WallReading::Clear { .. } => Ok(CornerStand::Across),
            WallReading::InPlane => Ok(CornerStand::Along(PlaneSide::On)),
            WallReading::Grazed(graze) => {
                let (side, _) = graze.material_side().map_err(sliver)?;
                Ok(CornerStand::Along(side))
            }
        },
        bearing,
        sweep,
        || {
            let bounds = tips.bounds(vertex, sector.face, star.bounds.len() == 1);
            corner_turn(dirs, sector.arm, normal, bounds, band)
                .map_err(|why| StarFault::Shape(sector.face, why).split_refusal(vertex, band))
        },
    )
}

/// **The refusal of a side that lies in the plane only by its shortness**, one of
/// `body`'s whose ends and whose two faces are `asked` for: both its ends
/// are on the plane, `sides`' records, and its line leaves it at the reach of a plane
/// face beside it. Which of its two ends the plane goes by is then in the band, and a
/// corner under half a turn does not ask ([`crate::corner_pass`]), so the join may
/// find a crossing that has no partner, or a section with no area, and the finish a
/// shell that no section cut ([`changes_between`]). Asked only there.
/// `None` where there is no such side.
pub(super) fn short_side<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    asked: impl Fn([VertexKey; 2], [crate::entity::FaceKey; 2]) -> bool,
    band: Band,
) -> Option<SplitReduceError> {
    let normal = plane.normal.get();
    let on = |v| sides.get(v) == Some(&PlaneSide::On);
    body.half_edges().find_map(|(he, half)| {
        let vertex = half.start;
        let far = body.half_edge_end(he)?;
        if !on(vertex) || !on(far) {
            return None;
        }
        body.proven_edge(half.edge)
            .certified()?
            .carrier()
            .as_line()?;
        let leaves = crate::star::Departure::of(body, vertex, he).ok()?;
        let faces = [
            body.face_of_half_edge(he)?,
            body.face_of_half_edge(body.mate(he)?)?,
        ];
        if !asked([vertex, far], faces) {
            return None;
        }
        let rise = leaves.dir().get().dot(normal);
        let read = |lever| {
            let name = crate::rows::SplitRuleRead::Bearing;
            crate::validate::decide_reported(name, Margin::levered(rise, lever), band)
        };
        let short = read(leaves.reach().outside_the_arm().below()).ok()?;
        if short.sign != geom_core::Sign::Zero {
            return None;
        }
        let face = faces.into_iter().find(|&face| {
            crate::face_normal::face_outward_normal(body, face).is_some_and(|outward| {
                super::parallel_face::FaceReach::of(body, vertex, (face, outward), band)
                    .is_ok_and(|reach| read(reach.below()).is_ok_and(|far| !far.sign.is_zero()))
            })
        })?;
        let held = geom_core::k_stats::gate_rejection(
            crate::rows::SplitRuleRead::Bearing,
            short,
            band,
            geom_core::SizedPass::NonZero,
        );
        Some(SplitReduceError::SliverSector {
            vertex,
            face,
            reading: SectorReading::Escalated(held.erased()),
        })
    })
}

/// **Whether the side of the plane changes between `ends`, and at neither**: the two
/// ends of an edge of `body`, both on the plane in `sides`, where every other edge of
/// the one goes to a vertex over the plane, and of the other to one under it. The
/// section crosses the edge between them, and neither vertex has a crossing
/// (`link/README.md`, "An edge that a plane holds"). An edge to a third vertex on
/// the plane says nothing.
pub(super) fn changes_between<T: geom_core::Real>(
    body: &Body<T>,
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    ends: [VertexKey; 2],
) -> bool {
    let goes = |v: VertexKey| {
        let mut off = body
            .vertex_orbit_linked(v)
            .into_iter()
            .filter_map(|he| sides.get(body.half_edge_end(he)?).copied())
            .filter(|&side| side != PlaneSide::On);
        let first = off.next()?;
        off.all(|side| side == first).then_some(first)
    };
    matches!(ends.map(goes), [Some(a), Some(b)] if a != b)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{Tol, Vec3};

    /// **A wall tangent to the plane inside a corner passes the side that it
    /// bends to, and nothing where its edges are on that side.** The oblique
    /// rim's straight corner on the wall, a plane tangent to the wall there:
    /// the wall leaves it Below against its outward normal and Above against
    /// the reverse. Red where the corner is read as crossing the plane, or its
    /// material's side is taken the other way.
    #[test]
    fn a_wall_tangent_inside_a_corner_passes_the_side_it_leaves_to() {
        use PlaneSide::{Above, Below, On};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (body, wall, vertex) =
            crate::test_support_fixtures::oblique_rim_wall_from::<f64>(0.3, 1.0);
        let star = split_star(&body, vertex, band).unwrap();
        let k = (0..star.bounds.len())
            .find(|&k| star.sectors[k].face == wall)
            .expect("the wall stands at the vertex");
        let StarFace::Tangent(normal) = star.sectors[k].at else {
            panic!("the wall has a tangent plane at the rim")
        };
        for (sign, side) in [(1.0, Below), (-1.0, Above)] {
            let plane = crate::test_support_fixtures::split_plane(
                body.resolve_vertex_point(vertex, crate::live::Proven),
                normal.vec() * sign,
                tol,
            );
            let rulings = vec![Vec::new(); star.bounds.len()];
            let mut classes = vec![On; star.bounds.len()];
            let readings =
                rules::apply_rule_a(&body, &plane, &star, &rulings, &mut classes, band).unwrap();
            let passes = |class| {
                let edges = [EdgeSide::Held(class); 2];
                corner_passes(
                    &star,
                    (k, edges),
                    &plane,
                    (&readings[k], star.sectors[k].seam),
                    &SlitTips::default(),
                    band,
                )
                .unwrap()
            };
            assert_eq!(passes(On), vec![side], "edges along the plane, {sign}");
            assert_eq!(
                passes(side),
                vec![],
                "edges that bend with the wall, {sign}"
            );
        }
    }

    /// **A vertex near a cone's axis refuses, typed**: on a needle cone,
    /// a vertex a band's width off the axis and well off the apex has no
    /// tangent plane the split reads, and the star's fault is the split's
    /// [`SplitReduceError::VertexNearConeAxis`], naming the vertex, the
    /// face and the band.
    #[test]
    fn a_vertex_near_a_cones_axis_refuses_typed() {
        use crate::construction::{FaceSurface, MevSite};
        use geom_core::Point3;
        let alpha: f64 = 0.01;
        let at = |z: f64| Point3::new(z * alpha.tan(), 0.0, z);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(at(1e-5), geom_brep::FaceSense::ALONG).unwrap();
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
            at(1.0),
            Tol::witness(),
        )
        .unwrap();
        let band = Band::new(1e-6, 1e-5).unwrap();
        match split_star(&body, seed.vertex, band) {
            Err(SplitReduceError::VertexNearConeAxis {
                vertex,
                face,
                band: b,
            }) => {
                assert_eq!((vertex, face), (seed.vertex, seed.face));
                assert_eq!(b, band);
            }
            other => panic!("expected the typed near-axis refusal, got {other:?}"),
        }
    }

    /// The split lane has no sphere arm and no spheroid's, and names the
    /// kind that it met, on the shared walk's report rather than by
    /// re-matching the surface.
    ///
    /// Mutant: a spheroid named as a sphere.
    #[test]
    fn a_sphere_or_spheroid_carried_sector_refuses_by_name() {
        let frame = geom::Frame::new(
            geom_core::Point3::new(2.0, 2.0, 2.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let sphere = geom::Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(12f64.sqrt(), Tol::witness()),
        };
        // `(8 + 4/4)` is the square of its lesser radius, so it holds the
        // corner that the sphere does.
        let spheroid = geom::Surface::Spheroid {
            frame,
            radii: geom::SpheroidRadii::fixture(3.0, 6.0, Tol::witness()),
        };
        for surface in [sphere, spheroid] {
            refuses_by_name(surface);
        }
    }

    fn refuses_by_name(surface: geom::Surface<f64>) {
        let kind = surface.kind();
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let vertex = body
            .vertices()
            .map(|(k, _)| k)
            .find(|&v| {
                body.resolve_vertex_point(v, crate::live::Proven)
                    .equals_exactly(geom_core::Point3::origin())
            })
            .unwrap();
        let orbit_he = body.vertex_orbit_linked(vertex)[0];
        let face = crate::sector_face::face_of(&body, vertex, orbit_he);
        body.set_face_surface(
            face,
            crate::construction::FaceSurface::New {
                surface,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let band = Band::linear(Tol::witness()).unwrap();
        match split_star(&body, vertex, band) {
            Err(SplitReduceError::CurvedBooleanUnsupported {
                face: f,
                kind: named,
            }) => {
                assert_eq!(f, face);
                assert_eq!(named, kind);
            }
            other => panic!("expected the typed refusal of a {kind:?}, got {other:?}"),
        }
    }
}

/// **A spline leaves a vertex along its tangent, not its chord**: the
/// boolean sweep rows' Bézier sheet, whose arc leaves `(0, 0, 0)` along
/// `(1, 2, 0)` while its chord runs along `x̂`
/// (`boolean::sectors::spline_departure_rows`, the boolean walk's twin).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_departure_rows {
    use crate::test_support_fixtures::bezier_arc_sheet;
    use geom_core::Vec3;

    #[test]
    fn the_split_walk_reads_a_splines_tangent() {
        let (body, edge) = bezier_arc_sheet(1.0, 1.0, geom_core::Tol::witness());
        let he = body.get_edge(edge).unwrap().he_plus;
        let vertex = body.get_half_edge(he).unwrap().start;
        let departure = crate::star::Departure::of(&body, vertex, he).unwrap();
        let dir = departure.dir().get();
        let tangent = Vec3::new(1.0, 2.0, 0.0).normalize();
        assert!(
            (dir - tangent).norm() < 1e-12,
            "the arc leaves along its tangent (1, 2, 0)/√5, got {dir:?}"
        );
        // Its farthest point from the vertex is its end, 2 off: the
        // samples read that from below, its cover from above.
        let reach = departure.reach().outside_the_arm();
        assert!(
            (reach.below().length() - 2.0).abs() < 1e-12 && reach.above().length() >= 2.0,
            "its reach from the vertex is 2: {reach:?}"
        );
        assert!(
            matches!(departure.behind(), crate::star::Behind::CurvedEdge { .. }),
            "a curved edge carries its bend"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod star_refusal_rows {
    use super::*;
    use crate::entity::FaceKey;

    /// **A corner refusal keeps its kind through the split**: a star fault
    /// the section reading raises reaches the split as its own walk names
    /// it (the Boolean's half is
    /// `boolean::reduce::vertex_refusal_tests::a_star_fault_in_the_section_reading_is_the_booleans_own`).
    #[test]
    fn a_star_fault_in_the_section_reading_is_the_splits_own() {
        let (vertex, face) = (VertexKey::default(), FaceKey::default());
        let band = Band::new(1e-6, 1e-5).unwrap();
        let split = StarFault::NearAxis(face).split_refusal(vertex, band);
        assert!(
            matches!(
                split,
                SplitReduceError::VertexNearConeAxis { vertex: v, face: f, .. } if v == vertex && f == face
            ),
            "the split's: {split:?}"
        );
    }
}
