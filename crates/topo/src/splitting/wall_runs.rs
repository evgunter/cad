//! **The section's runs on the operand's spline walls**: which arc of
//! which component of the plane's section each null-edge half leaves
//! along, and which half ends that arc.
//!
//! A spline wall's section with the plane is `geom-brep`'s section value
//! ([`geom_brep::pair_section()`]), read once per wall surface and
//! carried, so the pieces of one wall read one set of carriers and every
//! chord along a component is cut from the same bits (the chords
//! themselves are [`crate::chord_join::JoinLane::Carried`]'s). Each
//! null-edge half on a wall stands at a site of the section and leaves
//! it along its germ ([`super::insert`]); its foot on the carried section
//! names its component, and its germ against the carrier's tangent the
//! way it runs along it.
//!
//! # Pairing
//!
//! An arc of the section inside a face leaves the face's boundary at one
//! site and meets it again at the next one along the component, so each
//! half that leaves its site forward is paired with the next half on the
//! same face, which must leave backward ([`pair_along`]). Two halves of
//! one face at one site (a seam crossed, a wall touched from inside) take
//! the arc arriving before the arc leaving: a germ points into its
//! sector, so no arc between them has no length.
//!
//! # Components no crossing stands on
//!
//! A component with no crossing of a face on it meets the face's boundary
//! nowhere transversally, so it lies whole inside the face, outside it,
//! or along edges of it that lie in the plane. Inside, the section has a
//! loop no null edge is minted for, and the split would leave the wall
//! uncut: it refuses ([`WallSectionFault::InnerLoop`]). One witness point
//! of the component, placed in the face, says which.

use std::collections::BTreeMap;

use geom_core::{Band, Decide, Margin, Point3, Real, Sign, Vec3};
use slotmap::SecondaryMap;

use super::join::SplitJoinRead;
use super::{NullEdgeRecord, SplitPlane, SplitReduceError};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment, placement_on_carrier};
use crate::entity::{FaceKey, HalfEdgeKey, VertexKey};
use crate::geometry::SurfaceKey;
use geom_brep::recourse::read_at;
use geom_brep::{CarriedComponent, CarriedSection, PairSection, SectionNode};

/// Why the section of a spline wall could not be cut along.
#[derive(Clone, Debug)]
pub enum WallSectionFault {
    /// The plane's section of the wall was not read.
    Section(geom_brep::SectionError),
    /// The section was read and one of its components has no carrier to
    /// cut along, or a crossing's place on it was not read.
    Carry(geom_brep::CarryError),
    /// Which way the section leaves a crossing along its component, or
    /// which of two crossings comes first on it, is undecided.
    Undecided(geom_core::Indeterminate),
    /// The section crosses itself on the wall, at a node.
    Node,
    /// The wall has no one normal at a corner on the plane, or its chart
    /// there was not read.
    NoNormal,
    /// The section runs in a closed loop inside the face, meeting none of
    /// its edges.
    InnerLoop,
    /// Whether a loop of the section lies inside the face is not read.
    LoopUnplaced,
    /// Taken along the section, the face's crossings do not alternate
    /// between entering the face and leaving it.
    Unpaired,
}

impl WallSectionFault {
    pub(super) fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use core::fmt::Display as _;
        const SUBJECT: &str = "the split plane's section of a spline face could not be cut along";
        let what = match self {
            Self::Section(e) => return write!(f, "{SUBJECT}: {}", read_at(e, at)),
            Self::Carry(e) => return write!(f, "{SUBJECT}: {}", read_at(e, at)),
            Self::Undecided(diag) => {
                return diag
                    .undecided(
                        "the order of two places where the split plane crosses the edges of a \
                         spline face",
                        diag.lever_ending(super::SPLIT_COINCIDENCE_RECOURSE),
                    )
                    .fmt(f);
            }
            Self::Node => "the split plane touches the face at a point where it also cuts it",
            Self::NoNormal => {
                "a spline face has no one normal at a corner of it on the split plane, so how \
                 the plane leaves that corner cannot be read"
            }
            Self::InnerLoop => {
                "the split plane cuts a spline face in a closed loop that meets none of the \
                 face's edges, and the split cannot cut such a loop yet"
            }
            Self::LoopUnplaced => {
                "whether the split plane cuts a loop inside a spline face could not be read"
            }
            Self::Unpaired => {
                "the places where the split plane crosses the edges of a spline face do not \
                 pair off along the cut"
            }
        };
        write!(f, "{what}. Recourse: {}", super::SPLIT_COINCIDENCE_RECOURSE)
    }
}

/// One component of a wall's section, as the join cuts chords from it.
#[derive(Debug)]
pub(super) struct SeatedRun<T: Real> {
    /// The component, seated at the least foot of a crossing on it.
    pub(super) component: CarriedComponent<T>,
    /// The section's own scale ([`CarriedSection::lever`]).
    pub(super) lever: geom_core::Lever<T>,
    /// The section's nodes.
    pub(super) nodes: Vec<SectionNode<T>>,
}

/// A null-edge half's arc: the half that ends it, and the component both
/// stand on, an index of [`WallRuns::seated`].
#[derive(Clone, Copy, Debug)]
struct Run {
    partner: HalfEdgeKey,
    component: usize,
}

/// **The runs of a reduction** (module docs).
#[derive(Debug)]
pub(crate) struct WallRuns<T: Real> {
    seated: Vec<SeatedRun<T>>,
    runs: SecondaryMap<HalfEdgeKey, Run>,
}

impl<T: Real> Default for WallRuns<T> {
    fn default() -> Self {
        Self {
            seated: Vec::new(),
            runs: SecondaryMap::new(),
        }
    }
}

impl<T: Real> WallRuns<T> {
    /// Every half on a spline wall with the half that ends its arc.
    pub(super) fn partners(&self) -> impl Iterator<Item = (HalfEdgeKey, HalfEdgeKey)> + '_ {
        self.runs.iter().map(|(he, run)| (he, run.partner))
    }

    /// The component the arc between `a` and `b` runs along; `None` where
    /// they are not one arc's two halves.
    pub(super) fn between(&self, a: HalfEdgeKey, b: HalfEdgeKey) -> Option<&SeatedRun<T>> {
        let run = self.runs.get(a).filter(|run| run.partner == b)?;
        Some(&self.seated[run.component])
    }
}

/// A null-edge half on a face.
struct Crossing<T: Real> {
    half: HalfEdgeKey,
    at: Point3<T>,
    germ: Vec3<T>,
    /// Starts at its null edge's above end.
    down: bool,
}

/// A crossing's place on the section.
struct Foot<T: Real> {
    half: HalfEdgeKey,
    down: bool,
    component: usize,
    t: T,
    /// Whether its arc runs toward rising parameter.
    up: bool,
}

/// Reads the runs of every spline wall the plane may reach (module docs),
/// on the reduced `body` with `null_edges` inserted, each half's germ in
/// `germs`.
///
/// # Errors
///
/// [`SplitReduceError::WallSection`], naming the face.
pub(super) fn read<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    null_edges: &[NullEdgeRecord],
    germs: &SecondaryMap<HalfEdgeKey, Vec3<T>>,
    band: Band,
) -> Result<WallRuns<T>, SplitReduceError> {
    let mut walls: BTreeMap<SurfaceKey, Vec<FaceKey>> = BTreeMap::new();
    for face in body.face_views() {
        if face.expect_described().kind() == geom::SurfaceKind::Nurbs {
            walls
                .entry(face.record().surface)
                .or_default()
                .push(face.key());
        }
    }
    let mut out = WallRuns::default();
    if walls.is_empty() {
        return Ok(out);
    }
    let on_walls = crossings_on_walls(body, null_edges, germs);
    for faces in walls.into_values() {
        let reached: Vec<FaceKey> = faces
            .into_iter()
            .filter(|&f| {
                on_walls.contains_key(f)
                    || !super::classify::reach_clears(
                        crate::census::face_reach_toward(body, f, band, plane.normal),
                        plane,
                        band,
                    )
            })
            .collect();
        if !reached.is_empty() {
            read_wall(body, plane, &reached, &on_walls, &mut out, band)?;
        }
    }
    Ok(out)
}

/// Each spline wall's null-edge halves, in record order. A half on one
/// has its germ: the mint reads one for every cut of a spline sector.
fn crossings_on_walls<T: Decide>(
    body: &Body<T>,
    null_edges: &[NullEdgeRecord],
    germs: &SecondaryMap<HalfEdgeKey, Vec3<T>>,
) -> SecondaryMap<FaceKey, Vec<Crossing<T>>> {
    let above: SecondaryMap<VertexKey, ()> =
        null_edges.iter().map(|r| (r.attr.above_end, ())).collect();
    let mut on: SecondaryMap<FaceKey, Vec<Crossing<T>>> = SecondaryMap::new();
    for record in null_edges {
        let edge = body.proven_edge(record.edge).record();
        for half in [edge.he_plus, edge.he_minus] {
            let face = body.face_of_linked(half);
            if body.proven_face(face).expect_described().kind() != geom::SurfaceKind::Nurbs {
                continue;
            }
            let start =
                crate::live::proven(&body.half_edges, half, crate::entity::EntityId::HalfEdge)
                    .start;
            let Some(&germ) = germs.get(half) else {
                unreachable!("null-edge half {half:?} on the spline wall {face:?} has no germ")
            };
            let crossing = Crossing {
                half,
                at: body.resolve_vertex_point(start, crate::live::Proven),
                germ,
                down: above.contains_key(start),
            };
            match on.get_mut(face) {
                Some(list) => list.push(crossing),
                None => {
                    on.insert(face, vec![crossing]);
                }
            }
        }
    }
    on
}

/// Reads one wall surface's section and the runs of `faces`, the faces on
/// it the plane may reach.
fn read_wall<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    faces: &[FaceKey],
    on_walls: &SecondaryMap<FaceKey, Vec<Crossing<T>>>,
    out: &mut WallRuns<T>,
    band: Band,
) -> Result<(), SplitReduceError> {
    let refuse = |face, why| SplitReduceError::WallSection { face, why };
    let whole = |why| refuse(faces[0], why);
    let wall = body.proven_face(faces[0]).expect_described();
    let (section, carried) = carried_section(&plane.surface(), wall, band).map_err(whole)?;
    let mut feet: Vec<Vec<Foot<T>>> = Vec::with_capacity(faces.len());
    for &face in faces {
        let crossings = on_walls.get(face).map_or(&[][..], Vec::as_slice);
        feet.push(
            crossings
                .iter()
                .map(|c| foot(&carried, c, band))
                .collect::<Result<_, _>>()
                .map_err(|why| refuse(face, why))?,
        );
    }
    // A closed component is opened at the least foot of any crossing of
    // the surface's faces on it, so no arc straddles the seat.
    let mut seats: BTreeMap<usize, T> = BTreeMap::new();
    for foot in feet.iter().flatten() {
        seats
            .entry(foot.component)
            .and_modify(|seat| *seat = seat.min(foot.t))
            .or_insert(foot.t);
    }
    let mut index = BTreeMap::new();
    for (&k, &at) in &seats {
        let component = section
            .seat(&carried.components()[k], at)
            .map_err(|e| whole(WallSectionFault::Carry(e)))?;
        index.insert(k, out.seated.len());
        out.seated.push(SeatedRun {
            component,
            lever: carried.lever(),
            nodes: carried.nodes().to_vec(),
        });
    }
    for (&face, feet) in faces.iter().zip(&feet) {
        for (k, component) in carried.components().iter().enumerate() {
            let on: Vec<&Foot<T>> = feet.iter().filter(|f| f.component == k).collect();
            if on.is_empty() {
                clear_of(body, face, component.witness, band).map_err(|why| refuse(face, why))?;
                continue;
            }
            let at = index[&k];
            for [a, b] in
                pair_along(&out.seated[at].component, &on, band).map_err(|why| refuse(face, why))?
            {
                for (half, partner) in [(a, b), (b, a)] {
                    out.runs.insert(
                        half,
                        Run {
                            partner,
                            component: at,
                        },
                    );
                }
            }
        }
        // Arcs meeting at a node inside the face could close a loop in it
        // that no witness above names.
        for node in carried.nodes() {
            clear_of(body, face, node.point, band)
                .map_err(|_| refuse(face, WallSectionFault::Node))?;
        }
    }
    Ok(())
}

/// The plane's section of the spline surface `wall`, listed whole, and
/// carried.
fn carried_section<T: Decide + crate::props::AtRestPolicy>(
    plane: &geom::Surface<T>,
    wall: &geom::Surface<T>,
    band: Band,
) -> Result<(PairSection<T>, CarriedSection<T>), WallSectionFault> {
    let lane = T::ssi_lane();
    let classified = match geom_brep::pair_section(plane, wall, None, lane, band) {
        Ok(geom_brep::SectionRead::Built(section)) => section,
        Ok(geom_brep::SectionRead::Elsewhere(_)) => {
            unreachable!("the section value builds a plane against a spline wall")
        }
        Err(e) => return Err(WallSectionFault::Section(e)),
    };
    let section = classified
        .read_whole(lane, band)
        .map_err(WallSectionFault::Section)?;
    let carried = section.carry(lane, band).map_err(WallSectionFault::Carry)?;
    Ok((section, carried))
}

/// A crossing's place on the carried section, and the way it leaves it.
fn foot<T: Decide + crate::props::AtRestPolicy>(
    carried: &CarriedSection<T>,
    crossing: &Crossing<T>,
    band: Band,
) -> Result<Foot<T>, WallSectionFault> {
    let foot = match carried
        .site(crossing.at, band)
        .map_err(|e| WallSectionFault::Carry(e.into()))?
    {
        geom_brep::SiteReading::OnArc(foot) => foot,
        geom_brep::SiteReading::AtNode(_) => return Err(WallSectionFault::Node),
    };
    let germ = crossing.germ.map(Real::without_tangent);
    let up = match carried
        .heading(SplitJoinRead::WallHeading, &foot, germ, band)
        .map_err(|e| WallSectionFault::Undecided(e.erased()))?
    {
        Sign::Positive => true,
        Sign::Negative => false,
        Sign::Zero => {
            return Err(WallSectionFault::Carry(geom_brep::CarryError::Desync(
                "a crossing's germ leaves its site across its section's component",
            )));
        }
    };
    Ok(Foot {
        half: crossing.half,
        down: crossing.down,
        component: foot.component,
        t: foot.t,
        up,
    })
}

/// **One face's crossings on one component, paired along it** (module
/// docs, "Pairing"): `component` is seated, so every foot is read in the
/// turn its seat starts.
fn pair_along<T: Decide>(
    component: &CarriedComponent<T>,
    feet: &[&Foot<T>],
    band: Band,
) -> Result<Vec<[HalfEdgeKey; 2]>, WallSectionFault> {
    let undecided = WallSectionFault::Undecided;
    let turn = component.carrier.period().filter(|_| component.closed());
    let along: Vec<T> = feet
        .iter()
        .map(|f| match turn {
            Some(turn) => turn.at_or_above(f.t, component.span.0),
            None => f.t,
        })
        .collect();
    // The arc between two feet, at the carrier's speed halfway: its
    // length to second order, and a verdict is close only where the gap
    // is a few bands wide.
    let gap = |a: T, b: T| (a - b) * component.carrier.deriv(geom::mid_param(a, b)).norm();
    let runs = super::order::sort_along_runs(feet.len(), |a, b| gap(along[a], along[b]), band)
        .map_err(undecided)?;
    if let (Some(turn), Some(&first), Some(&last)) = (
        turn,
        runs.first().and_then(|r| r.first()),
        runs.last().and_then(|r| r.last()),
    ) && runs.len() > 1
        && crate::validate::decide(
            SplitJoinRead::LineGap,
            Margin::of(gap(along[first] + turn.length(), along[last])),
            band,
        )
        .map_err(|e| undecided(e.erased()))?
            == Sign::Zero
    {
        // A crossing at the seat's far end is at the seat.
        return Err(WallSectionFault::Unpaired);
    }
    let order: Vec<usize> = runs
        .into_iter()
        .flat_map(|mut run| {
            run.sort_by_key(|&i| feet[i].up);
            run
        })
        .collect();
    let n = order.len();
    let mut pairs = Vec::with_capacity(n / 2);
    for k in 0..n {
        let from = feet[order[k]];
        if !from.up {
            continue;
        }
        if k + 1 == n && !component.closed() {
            return Err(WallSectionFault::Unpaired);
        }
        let to = feet[order[(k + 1) % n]];
        if to.up || to.down == from.down {
            return Err(WallSectionFault::Unpaired);
        }
        pairs.push([from.half, to.half]);
    }
    if 2 * pairs.len() != n {
        return Err(WallSectionFault::Unpaired);
    }
    Ok(pairs)
}

/// **Whether `at`, a point of a component no crossing of `face` stands
/// on, says the component is clear of the face's interior** (module
/// docs): outside the face, or on an edge of it, which lies in the plane,
/// since the crossing insertion cut every edge that crosses.
fn clear_of<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    at: Point3<T>,
    band: Band,
) -> Result<(), WallSectionFault> {
    match placement_on_carrier(body, face, crate::held::Held::in_band(at), band) {
        Ok((
            CurvedPlacement::Trim(Some(FaceContainment::Out | FaceContainment::OnEdge(_))),
            ..,
        )) => Ok(()),
        Ok((CurvedPlacement::Trim(Some(FaceContainment::In)), ..)) => {
            Err(WallSectionFault::InnerLoop)
        }
        _ => Err(WallSectionFault::LoopUnplaced),
    }
}
