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
//! An open component's parameter does not run past its ends, and a half
//! that leaves toward one with none after it refuses
//! ([`WallSectionFault::Unpaired`]). A closed one, a ring round a wall
//! closed on itself among them, is taken round: the half that the last one
//! runs to is the first. It is seated at its least crossing
//! ([`PairSection::seat`]), so no chord cut from it runs past its span.
//!
//! # Loops no crossing stands on
//!
//! On a body whose edges lie on its walls, a component inside a face that
//! is no loop leaves the face through its boundary, so a crossing of the
//! face stands on it. A loop with no
//! crossing of a face on it lies whole inside the face or outside it.
//! Inside, the section has a loop no null edge is minted for, and the
//! split would leave the wall uncut: it refuses
//! ([`WallSectionFault::InnerLoop`]). One witness point of the loop,
//! placed in the face, says which. A loop that crosses the seam of a wall
//! closed on itself more than once is listed as arcs that end there, and
//! each arc is placed so. A loop of arcs joined at nodes passes
//! through its nodes, and a node inside a face refuses alike
//! ([`WallSectionFault::Node`]).
//!
//! A wall surface no crossing stands on is asked for its loops alone, off
//! the section's classification, so a wall the plane only touches at a
//! corner carries nothing.

use std::collections::BTreeMap;

use geom_core::{Band, Decide, Point3, Real, Sign, Vec3};
use slotmap::SecondaryMap;

use super::join::SplitJoinRead;
use super::{NullEdgeRecord, SplitPlane, SplitReduceError};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment, on_carrier_by_value};
use crate::entity::{FaceKey, HalfEdgeKey, VertexKey};
use crate::geometry::SurfaceKey;
use geom_brep::recourse::read_at;
use geom_brep::{CarriedComponent, CarriedSection, ComponentShape, PairSection, SectionNode};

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
        let undecided =
            |diag: &geom_core::Indeterminate, f: &mut core::fmt::Formatter<'_>, what| {
                diag.undecided(what, diag.lever_ending(super::SPLIT_COINCIDENCE_RECOURSE))
                    .fmt(f)
            };
        const RUNS: &str = "how the split plane's section of a spline face runs";
        let what = match self {
            Self::Section(geom_brep::SectionError::Escalated(margin)) => {
                return undecided(margin, f, RUNS);
            }
            Self::Carry(geom_brep::CarryError::Escalated(margin)) => {
                return undecided(margin, f, RUNS);
            }
            Self::Section(e) => return write!(f, "{SUBJECT}: {}", read_at(e, at)),
            Self::Carry(e) => return write!(f, "{SUBJECT}: {}", read_at(e, at)),
            Self::Undecided(diag) => {
                return undecided(
                    diag,
                    f,
                    "the order of two places where the split plane crosses the edges of a \
                     spline face",
                );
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
pub(super) struct CarriedRun<T: Real> {
    /// The component.
    pub(super) component: CarriedComponent<T>,
    /// The section's own scale ([`CarriedSection::lever`]).
    pub(super) lever: geom_core::Lever<T>,
    /// The section's nodes.
    pub(super) nodes: Vec<SectionNode<T>>,
    /// The joints the component's start and its end stand at.
    pub(super) joints: geom_brep::EndJoints<T>,
}

/// A null-edge half's arc: the half that ends it, and the component both
/// stand on, an index of [`WallRuns::carried`].
#[derive(Clone, Copy, Debug)]
struct Run {
    partner: HalfEdgeKey,
    component: usize,
}

/// **The runs of a reduction** (module docs).
#[derive(Debug)]
pub(in crate::splitting) struct WallRuns<T: Real> {
    carried: Vec<CarriedRun<T>>,
    runs: SecondaryMap<HalfEdgeKey, Run>,
}

impl<T: Real> Default for WallRuns<T> {
    fn default() -> Self {
        Self {
            carried: Vec::new(),
            runs: SecondaryMap::new(),
        }
    }
}

impl<T: Real> WallRuns<T> {
    /// The arcs with both ends among `halves`, a spline face's, each once,
    /// in the order `halves` first reaches them.
    pub(super) fn pairs_of(&self, halves: &[HalfEdgeKey]) -> Vec<(HalfEdgeKey, HalfEdgeKey)> {
        let at = |he| halves.iter().position(|&h| h == he);
        halves
            .iter()
            .enumerate()
            .filter_map(|(k, &he)| {
                let end = self.runs.get(he)?.partner;
                (at(end)? > k).then_some((he, end))
            })
            .collect()
    }

    /// The component the arc between `a` and `b` runs along; `None` where
    /// they are not one arc's two halves.
    pub(super) fn between(&self, a: HalfEdgeKey, b: HalfEdgeKey) -> Option<&CarriedRun<T>> {
        let run = self.runs.get(a).filter(|run| run.partner == b)?;
        Some(&self.carried[run.component])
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
                on_walls.contains_key(f) || !super::classify::reach_clears(body, f, plane, band)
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
    let classified = classified(&plane.surface(), wall, band).map_err(whole)?;
    if !faces.iter().any(|&f| on_walls.contains_key(f)) {
        let read;
        let listed = match classified.components() {
            geom_brep::Components::Counted(listed) => listed,
            // Every component ends on these sides, and leaves the face
            // through its boundary where each of them bounds it. The seam
            // of a wall closed on itself does not: a face lies across it,
            // and may hold a ring there whole.
            geom_brep::Components::Reaching(reached) => {
                if bounds(wall, reached.rims()[1], band) {
                    return Ok(());
                }
                read = classified
                    .read_whole(T::ssi_lane(), band)
                    .map_err(|e| whole(WallSectionFault::Section(e)))?;
                read.counted()
                    .ok_or_else(|| whole(WallSectionFault::LoopUnplaced))?
            }
            // Closed branches no list names yet: none is placed. No row
            // reaches this: no pose of a plane and a spline wall is known
            // to be classified so.
            geom_brep::Components::Marched => return Err(whole(WallSectionFault::LoopUnplaced)),
        };
        for &face in faces {
            for part in listed.iter().filter(|c| may_be_inside(wall, c.shape, band)) {
                clear_of(body, face, part.witness, band).map_err(|why| refuse(face, why))?;
            }
            nodes_clear(body, face, classified.nodes(), band).map_err(|why| refuse(face, why))?;
        }
        return Ok(());
    }
    let carried = carried(&classified, band).map_err(whole)?;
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
    // Each component met, at its least foot.
    let mut seats: BTreeMap<usize, T> = BTreeMap::new();
    for foot in feet.iter().flatten() {
        seats
            .entry(foot.component)
            .and_modify(|seat| *seat = seat.min(foot.t))
            .or_insert(foot.t);
    }
    let mut index = BTreeMap::new();
    for (k, at) in seats {
        let component = classified
            .seat(&carried.components()[k], at)
            .map_err(|e| whole(WallSectionFault::Carry(e)))?;
        index.insert(k, out.carried.len());
        out.carried.push(CarriedRun {
            component,
            lever: carried.lever(),
            nodes: carried.nodes().to_vec(),
            joints: carried.joints_of(k),
        });
    }
    for (&face, feet) in faces.iter().zip(&feet) {
        for (k, component) in carried.components().iter().enumerate() {
            let on: Vec<&Foot<T>> = feet.iter().filter(|f| f.component == k).collect();
            if on.is_empty() {
                if may_be_inside(wall, component.shape, band) {
                    // One inside the face is a loop in the chart, which the
                    // carry mints no carrier for, so it refused above.
                    clear_of(
                        body,
                        face,
                        Some(component.witness.map(T::without_tangent)),
                        band,
                    )
                    .map_err(|why| refuse(face, why))?;
                }
                continue;
            }
            let at = index[&k];
            for [a, b] in pair_along(&out.carried[at].component, &on, band)
                .map_err(|why| refuse(face, why))?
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
        nodes_clear(body, face, carried.nodes(), band).map_err(|why| refuse(face, why))?;
    }
    Ok(())
}

/// The plane's section of the spline surface `wall`, classified.
fn classified<T: Decide + crate::props::AtRestPolicy>(
    plane: &geom::Surface<T>,
    wall: &geom::Surface<T>,
    band: Band,
) -> Result<PairSection<T>, WallSectionFault> {
    match geom_brep::pair_section(plane, wall, None, T::ssi_lane(), band) {
        Ok(geom_brep::SectionRead::Built(section)) => Ok(section),
        Ok(geom_brep::SectionRead::Elsewhere(_)) => {
            unreachable!("the section value builds a plane against a spline wall")
        }
        Err(e) => Err(WallSectionFault::Section(e)),
    }
}

/// A classified section listed whole, and carried.
fn carried<T: Decide + crate::props::AtRestPolicy>(
    classified: &PairSection<T>,
    band: Band,
) -> Result<CarriedSection<T>, WallSectionFault> {
    let lane = T::ssi_lane();
    classified
        .read_whole(lane, band)
        .map_err(WallSectionFault::Section)?
        .carry(lane, band)
        .map_err(WallSectionFault::Carry)
}

/// A crossing's place on the carried section, and the way it leaves it.
fn foot<T: Decide + crate::props::AtRestPolicy>(
    carried: &CarriedSection<T>,
    crossing: &Crossing<T>,
    band: Band,
) -> Result<Foot<T>, WallSectionFault> {
    let germ = crossing.germ.map(Real::without_tangent);
    let (foot, up) = match carried
        .left(crossing.at, germ, band)
        .map_err(|e| WallSectionFault::Carry(e.into()))?
    {
        geom_brep::LeftAlong::Arc { foot, up } => (foot, up),
        geom_brep::LeftAlong::Node(_) => return Err(WallSectionFault::Node),
    };
    let up = match up {
        Some(up) => up,
        None => match carried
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
        },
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
/// docs, "Pairing"), round it where it is closed.
fn pair_along<T: Decide>(
    component: &CarriedComponent<T>,
    feet: &[&Foot<T>],
    band: Band,
) -> Result<Vec<[HalfEdgeKey; 2]>, WallSectionFault> {
    let undecided = WallSectionFault::Undecided;
    // The arc between two feet, at the carrier's speed halfway: its
    // length to second order, and a verdict is close only where the gap
    // is a few bands wide.
    let gap = |a: T, b: T| (a - b) * component.carrier().deriv(geom::mid_param(a, b)).norm();
    let between = |a: usize, b: usize| gap(feet[a].t, feet[b].t);
    let runs = if component.closed() {
        let (lo, hi) = component.span();
        super::order::sort_round_runs(
            feet.len(),
            between,
            |first, last| gap(feet[first].t + (hi - lo), feet[last].t),
            band,
        )
    } else {
        super::order::sort_along_runs(feet.len(), between, band)
    }
    .map_err(undecided)?;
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
        let after = order
            .get(k + 1)
            .or(order.first().filter(|_| component.closed()));
        let Some(&next) = after else {
            return Err(WallSectionFault::Unpaired);
        };
        let to = feet[next];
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

/// Whether every side of `wall`'s chart that `reach` names bounds a face on
/// it ([`crate::pcurves::chart_side_bounds`]).
fn bounds<T: Decide>(wall: &geom::Surface<T>, reach: geom_brep::ChartReach, band: Band) -> bool {
    reach
        .sides()
        .all(|side| crate::pcurves::chart_side_bounds(wall, side, band))
}

/// **Whether a component that no crossing of a face stands on may lie inside
/// it** (module docs): one that is closed, or an arc of one, which ends
/// where it crosses the seam of a wall closed on itself.
fn may_be_inside<T: Decide>(wall: &geom::Surface<T>, shape: ComponentShape, band: Band) -> bool {
    match shape {
        ComponentShape::Loop => true,
        ComponentShape::Open { ends } => !bounds(wall, ends.rims[1], band),
        ComponentShape::Point => false,
    }
}

/// **Whether `at`, a point of a loop no crossing of `face` stands on, says
/// the loop is clear of the face's interior** (module docs): outside the
/// face, or on an edge of it, which lies in the plane, since the crossing
/// insertion cut every edge that crosses. A loop whose classification
/// names no point of it is not placed.
fn clear_of<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    at: Option<Point3<T::Value>>,
    band: Band,
) -> Result<(), WallSectionFault> {
    let at = at.ok_or(WallSectionFault::LoopUnplaced)?;
    match on_carrier_by_value(body, face, crate::held::Held::settled(at), band) {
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

/// Whether every node of the section is clear of `face`'s interior
/// ([`clear_of`]).
fn nodes_clear<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    nodes: &[SectionNode<T>],
    band: Band,
) -> Result<(), WallSectionFault> {
    nodes.iter().try_for_each(|node| {
        clear_of(body, face, Some(node.point.map(T::without_tangent)), band)
            .map_err(|_| WallSectionFault::Node)
    })
}

/// **A plane through a spline wall splits its body**, end to end: the unit
/// cube, its top a flat bilinear net, cut by `x = 0.25`. The net's kind is
/// what the split reads, so the row stays cheap; lofts whose walls curve are
/// split in `sweep`'s rows, on the slow list.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod cut_rows {
    use geom_core::spline::KnotVector;
    use geom_core::{Point3, Tol, Vec3};

    use crate::test_support::{finished, pinned_volume};
    use crate::test_support_fixtures::{cube_topped_by, split_plane};

    #[test]
    fn a_plane_through_a_spline_wall_splits_its_body() {
        let tol = Tol::witness();
        let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let corners = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];
        let flat = geom::NurbsSurface::new(
            knots(),
            knots(),
            corners.map(|(x, y)| Point3::new(x, y, 1.0)).to_vec(),
            vec![1.0; 4],
        )
        .unwrap();
        let (body, _) = cube_topped_by(flat);
        let operand = finished("the cube under a spline top", body, tol);
        let plane = split_plane(Point3::new(0.25, 0.0, 0.0), Vec3::unit_x(), tol);
        let split = crate::splitting::split(&operand, &plane, tol).unwrap();
        for (what, part, want) in [("above", &split.above, 0.75), ("below", &split.below, 0.25)] {
            let half = part.body().unwrap();
            let splines = half
                .face_views()
                .filter(|f| f.expect_described().kind() == geom::SurfaceKind::Nurbs)
                .count();
            assert_eq!(splines, 1, "{what} keeps its share of the top");
            let got = pinned_volume(what, half, tol);
            assert!(
                (got.volume - want).abs() <= got.volume_pad + 1e-12 && got.volume_pad < 1e-6,
                "{what}: {} ± {:e}",
                got.volume,
                got.volume_pad
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod pairing_rows {
    use super::*;
    use geom_core::Tol;

    /// **A node of the section inside the wall refuses, and one on its edge does
    /// not**: a flat spline face over the unit square, with a node at its
    /// middle and with one on its edge. Red where the nodes are not placed.
    #[test]
    fn a_node_inside_the_wall_refuses() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, wall) = crate::test_support_fixtures::cube_topped_by(
            crate::test_support_fixtures::raised_top(0.0),
        );
        let at = |x: f64| SectionNode {
            point: Point3::new(x, 0.5, 1.0),
            normal: Vec3::unit_z(),
            lines: [Vec3::unit_x(), Vec3::unit_y()],
            above: Some(geom_brep::PairSide::First),
        };
        assert!(matches!(
            nodes_clear(&body, wall, &[at(0.0), at(0.5)], band),
            Err(WallSectionFault::Node)
        ));
        assert!(nodes_clear(&body, wall, &[at(0.0)], band).is_ok());
    }

    /// **A face's crossings pair in their order along the section, and only
    /// where they alternate.** Each arc runs from a half that leaves forward
    /// to the next one, which leaves backward from its null edge's other
    /// end; at one point the arc arriving goes before the arc leaving, and
    /// on a loop the last crossing's arc runs to the first.
    #[test]
    fn crossings_pair_along_the_section_where_they_alternate() {
        let band = Band::linear(Tol::witness()).unwrap();
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let circle = geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(1.0)));
        let component = CarriedComponent::closed_loop(&circle, [false; 2]).unwrap();
        let mut keys = slotmap::SlotMap::<HalfEdgeKey, ()>::with_key();
        let halves: Vec<_> = (0..4).map(|_| keys.insert(())).collect();
        let pairs = |rows: &[(f64, bool, bool)]| {
            let feet: Vec<_> = rows
                .iter()
                .zip(&halves)
                .map(|(&(t, up, down), &half)| Foot {
                    half,
                    down,
                    component: 0,
                    t,
                    up,
                })
                .collect();
            pair_along(&component, &feet.iter().collect::<Vec<_>>(), band)
        };
        let [a, b, c, d] = halves[..] else {
            unreachable!("four halves")
        };
        // Out of order, two of them at one point.
        assert_eq!(
            pairs(&[
                (0.5, true, true),
                (0.5, false, false),
                (0.1, true, true),
                (0.9, false, false),
            ])
            .unwrap(),
            [[c, b], [a, d]]
        );
        // Round the loop from the last crossing to the first, and at one
        // point either side of where its parameter starts.
        let turn = core::f64::consts::TAU;
        assert_eq!(
            pairs(&[
                (0.0, false, false),
                (0.5, true, true),
                (2.0, false, false),
                (3.0, true, true),
            ])
            .unwrap(),
            [[b, c], [d, a]]
        );
        assert_eq!(
            pairs(&[
                (0.0, true, true),
                (2.0, false, false),
                (3.0, true, true),
                (turn - 1e-13, false, false),
            ])
            .unwrap(),
            [[a, b], [c, d]]
        );
        // One crossing of the loop: the arc is all of it.
        assert_eq!(
            pairs(&[(1.0, true, true), (1.0, false, false)]).unwrap(),
            [[a, b]]
        );
        for (what, rows) in [
            (
                "two leave forward in a row",
                [
                    (0.1, true, true),
                    (0.3, true, false),
                    (0.5, false, true),
                    (0.7, false, false),
                ],
            ),
            (
                "an arc's halves start at one end of their null edges",
                [
                    (0.1, true, true),
                    (0.3, false, true),
                    (0.5, true, true),
                    (0.7, false, false),
                ],
            ),
        ] {
            assert!(
                matches!(pairs(&rows), Err(WallSectionFault::Unpaired)),
                "{what}"
            );
        }
    }
}
