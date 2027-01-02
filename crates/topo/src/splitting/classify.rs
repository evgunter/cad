//! Reduction step (ch. 14 `splitgenerate`, re-derived): the operand
//! gate (F5 → the C5 table, M5 PR 5), the cached vertex-vs-plane
//! trilean sweep (F6), and crossing insertion through the certified
//! `split_edge` lane, at the meetings the curve × face crossing reading
//! finds.

use geom_brep::curve_face::{CrossWhy, OnSpan, Pose, cross};
use geom_brep::curve_pair::{MeetFault, Span};
use geom_core::{Band, BandWidth, Decide, DistanceFloor, Margin, Sign, Tol};
use slotmap::SecondaryMap;
use std::collections::BTreeMap;

use super::{SplitPlane, SplitReduceError};
use crate::PlaneSide;
use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::geometry::PointKey;
use crate::null::CurveGeom;
use crate::validate::{decide, shown_apart};
use crate::vertex_section::VertexRefusal;

geom_core::decisions! {
    /// Which side of a split plane each part of a body is on.
    pub enum SplitClassifyRead {
        /// An entity's reach stands off the plane.
        GateBoxSide,
        /// A finished side's face stays on its side.
        SideFaceReach,
        /// Which side of the plane a vertex is on.
        VertexSide,
        /// Which side of the plane the middle of a screw's wall is on.
        ScrewSide,
    }
}

/// **The carrier gate, scoped to what the plane can reach** (C12.1:
/// the gate retires per arm, never wholesale).
///
/// A face passes if the split pipeline executes its `(kind × plane)`
/// arm — `Plane`, `Cylinder`, `EllipticCylinder`, `Cone` and `Nurbs`
/// ([`armed`]). A face of any other kind (`Sphere`, `Torus`, `Spindle`,
/// `Approx`) refuses typed only when the plane MAY meet it: when its reach
/// along the plane's normal (`census::face_reach_toward`, the face's cover at this body's
/// scalar, met with the face's own support along the normal), less that
/// reading's own error, is not definitely on one side of the plane
/// ([`reach_clears`]), nor, where it is a screw's wall, is the wall by its own
/// stand to the plane ([`off_a_screw`]). Behind a reach that clears, the face has no
/// vertex on or across the plane, no edge crossing it and no section
/// through it, so every later stage carries it through whole. The
/// reach is the face's STORED locus, so an `Approx` face clears by its
/// fit, which is the geometry there is to cut; one the plane may meet
/// refuses by kind, since an arm executed against the fit would cut
/// the approximation, not the surface the modeller described.
///
/// The reach is read along the plane's normal, never in the world's
/// axes, so whether a cut clears a face is a fact about the two of
/// them and not about how the body is turned.
///
/// `near` says whether a screw's wall that ends at the plane passes: it does
/// until the body is read for lying all on one side ([`on_one_side`]), and a
/// body that does not is gated again without.
///
/// Every edge carrier passes: the crossing reading answers for each. A
/// face whose surface key, or an edge whose curve key, does not resolve is
/// a torn body and panics (the operand is a
/// public body, at rest), and so does a null edge: every door that
/// reaches here holds its body tier-2 clean first (a finished operand,
/// or a test-support door's own read), and tier 2 refuses one.
pub(super) fn carrier_gate<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    near: Near,
    band: Band,
) -> Result<(), SplitReduceError> {
    for face in body.face_views() {
        let face_key = face.key();
        // The split's one read of every face's surface: a pending slot
        // is refused here, so no reader past the gate meets one.
        let surface = face
            .surface()
            .map_err(|crate::Pending| SplitReduceError::PendingFace { face: face_key })?;
        let kind = surface.kind();
        if !armed(kind)
            && !reach_clears(body, face_key, plane, band)
            && off_a_screw(body, face_key, plane, near, band).is_none()
        {
            return Err(SplitReduceError::CurvedBooleanUnsupported {
                face: face_key,
                kind,
            });
        }
    }
    for view in body.edge_views() {
        let edge_key = view.key();
        if let CurveGeom::NoCarrier(_) = view.curve() {
            unreachable!(
                "{edge_key:?} is a null edge, and every door reaching here holds its body tier-2 \
                 clean, which refuses a null edge at rest"
            );
        }
    }
    Ok(())
}

/// **Whether the split executes a face's `(kind × plane)` arm**: a
/// plane, a cylinder of either section, a cone or a spline wall, which [`carrier_gate`]
/// lets the plane cut. Every other kind passes the gate only clear of the
/// plane.
///
/// The finish's half-space postcondition
/// (`super::finish::held_in_half_space`) reads a face of each armed kind
/// by its boundary, so a kind armed here owes that read its reason.
pub(super) const fn armed(kind: geom::SurfaceKind) -> bool {
    match kind {
        geom::SurfaceKind::Plane
        | geom::SurfaceKind::Cylinder
        | geom::SurfaceKind::EllipticCylinder
        | geom::SurfaceKind::Cone
        | geom::SurfaceKind::Nurbs => true,
        geom::SurfaceKind::Sphere
        | geom::SurfaceKind::Spheroid
        | geom::SurfaceKind::Torus
        | geom::SurfaceKind::Spindle
        | geom::SurfaceKind::Approx => false,
    }
}

/// How near a plane may come to a screw's wall that is on one side of it
/// ([`off_a_screw`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::splitting) enum Near {
    /// Past the band.
    Off,
    /// At an end of the wall too, whose rim then lies in the plane.
    AtAnEnd,
}

/// **How far from the plane, with its sign, the middle of a screw's wall is
/// that is all on one side of it**: by its own
/// stand to the plane ([`geom_brep::screw_stand::screw_stand`]), which charges it
/// with what its net is known to be off and not with a pad that holds for any
/// kind. A plane square to the axis is read against the heights that the face
/// keeps, so one where a cut took the rest of the wall off passes too. `None`
/// for any other face, and where the plane cuts the wall or nothing tells.
///
/// The axis is on the same side as the wall and farther off, so the wall's side
/// is that of the middle of its axis.
///
/// # Panics
///
/// As [`crate::cover::boundary_cover`].
fn off_a_screw<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    plane: &SplitPlane<T>,
    near: Near,
    band: Band,
) -> Option<T> {
    use geom_brep::screw_stand::{Heights, ScrewStand, screw_parts, screw_stand};
    let view = body.proven_face(face);
    let surface = view.surface().ok()?;
    let frame = &surface.screw()?.screw.frame;
    let (from, up) = (frame.origin(), frame.axis());
    // cover-reader: refuses — a screw's wall's boundary's cover's heights along its axis: looser closes the gap between the wall and a square plane, refusing the cut by kind
    let (low, high) = (crate::cover::boundary_cover(body, view).ok()?).range_along(from, up);
    match screw_stand(surface, &plane.surface(), band)?.ok()? {
        ScrewStand::Clear => {}
        ScrewStand::Row { .. } => {
            let square = plane.normal.get();
            let at = (plane.origin - from).dot(square) / up.dot(square);
            match screw_parts(surface, (low, high), (at, at), band)?.ok()? {
                Heights::Apart => {}
                Heights::Touch if near == Near::AtAnEnd => {}
                Heights::Touch | Heights::Shared => return None,
            }
        }
        ScrewStand::Columns(_) | ScrewStand::Along | ScrewStand::Crosses | ScrewStand::Untold => {
            return None;
        }
    }
    let middle = from + up * ((low + high) * T::from_f64(0.5));
    Some((middle - plane.origin).dot(plane.normal.get()))
}

/// Whether `face` is a screw's wall that is all on `side` of the plane
/// ([`off_a_screw`]). `On` holds none.
fn screw_on<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    plane: &SplitPlane<T>,
    (side, near): (PlaneSide, Near),
    band: Band,
) -> bool {
    let off = off_a_screw(body, face, plane, near, band).and_then(|off| match side {
        PlaneSide::Above => Some(off),
        PlaneSide::Below => Some(-off),
        PlaneSide::On => None,
    });
    off.is_some_and(|off| shown_apart(SplitClassifyRead::ScrewSide, DistanceFloor::of(off), band))
}

/// Whether the plane certainly misses `face`: the gap between the plane and
/// the face's reach along its normal, less what the reading may be off by
/// ([`face_error`]), decided definitely positive. A face the reach lane cannot
/// bound answers `false`.
///
/// # Panics
///
/// As [`crate::census::face_reach_toward`].
pub(super) fn reach_clears<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    plane: &SplitPlane<T>,
    band: Band,
) -> bool {
    face_gaps(body, face, plane, band).is_some_and(|(above, below)| {
        shown_apart(
            SplitClassifyRead::GateBoxSide,
            DistanceFloor::of(above.max(below)),
            band,
        )
    })
}

/// Whether the plane certainly misses `face` on `side`, the face lying
/// wholly there: [`reach_clears`] read toward that side alone, or, of a screw's
/// wall, its own stand to the plane ([`screw_on`]). `On` clears nothing.
///
/// # Panics
///
/// As [`reach_clears`].
pub(super) fn reach_clears_on<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    plane: &SplitPlane<T>,
    side: PlaneSide,
    band: Band,
) -> bool {
    let gap = face_gaps(body, face, plane, band).and_then(|(above, below)| match side {
        PlaneSide::Above => Some(above),
        PlaneSide::Below => Some(below),
        PlaneSide::On => None,
    });
    gap.is_some_and(|gap| {
        shown_apart(
            SplitClassifyRead::SideFaceReach,
            DistanceFloor::of(gap),
            band,
        )
    }) || screw_on(body, face, plane, (side, Near::Off), band)
}

/// `face`'s gaps from the plane above and below it, each less
/// [`face_error`].
fn face_gaps<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    plane: &SplitPlane<T>,
    band: Band,
) -> Option<(T, T)> {
    let reach = crate::census::face_reach_toward(body, face, plane.origin, plane.normal, band)?;
    Some(reach_gaps(reach, face_error(body, face, band)))
}

/// **How far a face's gap from the split plane may differ from what its reach
/// says** (`docs/DESIGN.md` `[verdicts.apart]`): the face's own error, 2ε where
/// it is derived ([`crate::census::face_own_error`]), and nothing for the plane.
///
/// - **The face.** A reach is a bound on the distance along the plane's normal,
///   a coordinate along a unit direction, which is what that error is argued
///   for. It rests on tier 3's local checks. The gate's operand is a finished
///   body, and a sphere or a torus face that the finish reads is one the gate
///   cleared, which the split carries whole with its certificates.
/// - **The plane.** It is the caller's own and stands for nothing else, so it
///   has no true position to be off from. Every later reading, which side a
///   vertex is on, where an edge crosses and which half is kept, is taken
///   against the same origin and normal.
///
/// A kind of which the error is not derived keeps the boolean sweep's pad
/// (`work/ciw/the-solids-separation-keeps-the-sweeps-pad-on-a-cone-and-three-other-kinds.md`).
fn face_error<T: geom_brep::ScalarLanes>(body: &Body<T>, face: FaceKey, band: Band) -> BandWidth {
    crate::census::face_own_error(body, face, band)
        .unwrap_or_else(|| crate::boxes::sweep_pad_width(band))
}

/// Whether a reach is decided not to run across the plane from `side`,
/// wholly there or on the plane. No reach, or a poison one, answers
/// `false`.
///
/// # Errors
///
/// The reading's own escalation, where the band cannot tell.
pub(super) fn reach_not_across<T: Decide>(
    reach: Option<(T, T)>,
    side: PlaneSide,
    band: Band,
) -> Result<bool, geom_core::Escalation<SplitClassifyRead>> {
    let width = crate::boxes::sweep_pad_width(band);
    let pad = width.at::<T>();
    let gap = reach
        .map(|reach| reach_gaps(reach, width))
        .and_then(|(above, below)| match side {
            PlaneSide::Above => Some(above + pad),
            PlaneSide::Below => Some(below + pad),
            PlaneSide::On => None,
        });
    let Some(gap) = gap.filter(|gap| !gap.is_poison()) else {
        return Ok(false);
    };
    let sign = decide(SplitClassifyRead::SideFaceReach, Margin::of(gap), band)?;
    Ok(sign != Sign::Negative)
}

/// A reach's gaps from the plane above and below it, each less `width`.
fn reach_gaps<T: Decide>((lo, hi): (T, T), width: BandWidth) -> (T, T) {
    let width = width.at::<T>();
    (lo - width, T::zero() - hi - width)
}

/// **The side of the plane the whole body is on**, nowhere past it by more
/// than the band's zero ([`crate::census::stands_on::one_side`]). The split
/// then answers the whole of it there and nothing on the other side, whatever
/// it touches the plane at. `None` where that is not shown, and the split
/// reads on what the plane cuts.
///
/// # Errors
///
/// [`SplitReduceError::SideSpent`]: a bound ran out, which says nothing of
/// which it is.
pub(super) fn on_one_side<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    offsets: &Offsets<T>,
    band: Band,
) -> Result<Option<PlaneSide>, SplitReduceError> {
    use crate::census::stands_on::one_side::read;
    for side in [PlaneSide::Above, PlaneSide::Below] {
        if offsets.sides.values().any(|&at| at == side.opposite()) {
            continue;
        }
        let clear = |face| {
            reach_clears_on(body, face, plane, side, band)
                || screw_on(body, face, plane, (side, Near::AtAnEnd), band)
        };
        // question-mark: not-a-search — a bound that ran out refuses the split,
        // which must not go on as for a body shown on both sides.
        let shown = read(body, (plane.origin, plane.normal), side, clear, band)
            .map_err(|(at, out)| SplitReduceError::SideSpent { at, out })?;
        if shown {
            return Ok(Some(side));
        }
    }
    Ok(None)
}

/// F6: classify every vertex against the plane through the
/// `SplitClassifyRead::VertexSide` trilean (margin = signed distance in meters,
/// linear band), then each vertex that reads ON against the sections
/// the plane ends at it ([`crate::vertex_section`]), its walk reading
/// the far vertices' offset verdicts. One offset evaluation per vertex
/// (the book recomputes per incident edge). In-band ⇒ typed
/// [`SplitReduceError::SliverVertex`] (the offset) or
/// [`SplitReduceError::SliverSection`] (the section), never a snap.
pub(super) fn classify_vertices<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    band: Band,
) -> Result<RecordedSides, SplitReduceError> {
    let tips = crate::sector_shape::SlitTips::of(body);
    let offsets = vertex_offsets(body, plane, band)?;
    classify_vertices_margined(body, plane, offsets, &tips, band)
        .map(|(sides, on, _, on_plane)| (sides, on, on_plane))
}

/// Each vertex's side, the ON vertices in arena order, and the vertices
/// whose offset from the plane was decided Zero ([`classify_vertices`]).
pub(super) type RecordedSides = (
    SecondaryMap<VertexKey, PlaneSide>,
    Vec<VertexKey>,
    SecondaryMap<VertexKey, ()>,
);

/// Each vertex's side, the ON vertices in arena order, the margin each
/// ON vertex was decided Zero on, and the vertices whose offset from the
/// plane was decided Zero, the record [`insert_crossings`] reads ahead of
/// the crossing reading ([`classify_vertices_margined`]).
pub(super) type MarginedSides = (
    SecondaryMap<VertexKey, PlaneSide>,
    Vec<VertexKey>,
    SecondaryMap<VertexKey, geom_core::MarginDiag>,
    SecondaryMap<VertexKey, ()>,
);

/// Each vertex's offset from the plane, decided.
pub(super) struct Offsets<T: geom_core::Real> {
    /// The side each vertex's own point is on.
    pub(super) sides: SecondaryMap<VertexKey, PlaneSide>,
    /// Each vertex whose point is on the plane, its point and its offset, in
    /// arena order.
    zero: Vec<(VertexKey, geom_core::Point3<T>, T, geom_core::Decided)>,
}

impl<T: geom_core::Real> Offsets<T> {
    /// The vertices whose points are on the plane, in arena order.
    pub(super) fn on_plane(&self) -> impl Iterator<Item = VertexKey> {
        self.zero.iter().map(|z| z.0)
    }
}

/// The first reading of [`classify_vertices`]: each vertex's own point.
pub(super) fn vertex_offsets<T: Decide>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    band: Band,
) -> Result<Offsets<T>, SplitReduceError> {
    let mut sides = SecondaryMap::new();
    let mut zero = Vec::new();
    for (vertex_key, p) in body.vertex_points() {
        let offset = geom::plane_offset(plane.origin, plane.normal.get(), p);
        let decided = crate::validate::decide_reported(
            SplitClassifyRead::VertexSide,
            geom_core::Margin::of(offset),
            band,
        )
        .map_err(|diag| SplitReduceError::SliverVertex {
            vertex: vertex_key,
            diag: diag.erased(),
        })?;
        if decided.sign == Sign::Zero {
            zero.push((vertex_key, p, offset, decided));
        }
        sides.insert(vertex_key, PlaneSide::of_sign(decided.sign));
    }
    Ok(Offsets { sides, zero })
}

/// [`classify_vertices`] past its `offsets`, with the margin each ON vertex was
/// decided Zero on: the coincidence a pinch records ([`crate::coincidence`]) —
/// its section reading where one was read, else its offset. `tips` are
/// `body`'s slit tips.
pub(super) fn classify_vertices_margined<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    offsets: Offsets<T>,
    tips: &crate::sector_shape::SlitTips,
    band: Band,
) -> Result<MarginedSides, SplitReduceError> {
    let on_plane: SecondaryMap<VertexKey, ()> = offsets.on_plane().map(|v| (v, ())).collect();
    let Offsets {
        sides: offsets,
        zero,
    } = offsets;
    let mut sides = offsets.clone();
    let mut on_vertices = Vec::new();
    let mut on_margins = SecondaryMap::new();
    let section_plane = || {
        Ok(crate::vertex_section::SectionPlane {
            origin: plane.origin,
            normal: plane.normal,
            reference: geom_brep::ReferenceNormal::of_split_plane(plane.normal.get()),
        })
    };
    for (vertex_key, p, offset, on_plane) in zero {
        let far =
            |far| {
                offsets.get(far).copied().ok_or(VertexRefusal::Walk(
                    SplitReduceError::UnrecordedSide { vertex: far },
                ))
            };
        let decided = crate::vertex_section::read_sections::<SplitClassifyRead, _>(
            (body, tips),
            (vertex_key, p),
            section_plane,
            (
                crate::vertex_section::Offset {
                    value: offset,
                    normal: plane.normal.get(),
                },
                on_plane,
                far,
            ),
            band,
        )
        .map_err(|refusal| match refusal {
            VertexRefusal::Offset(diag) => SplitReduceError::SliverVertex {
                vertex: vertex_key,
                diag: diag.erased(),
            },
            VertexRefusal::Section(diag) => SplitReduceError::SliverSection {
                vertex: vertex_key,
                diag: diag.erased(),
            },
            VertexRefusal::Walk(e) => e,
            VertexRefusal::Tangent { face, .. } => SplitReduceError::TangencyUnsupported {
                face,
                vertex: vertex_key,
            },
            VertexRefusal::TangencyUndecided(diag) => SplitReduceError::SliverSection {
                vertex: vertex_key,
                diag: diag.erased(),
            },
            VertexRefusal::Reach { face, why } => SplitReduceError::UncoveredFace { face, why },
            VertexRefusal::Star(fault) => fault.split_refusal(vertex_key, band),
            VertexRefusal::Side { face, diag } => SplitReduceError::SliverSector {
                vertex: vertex_key,
                face,
                reading: crate::splitting::SectorReading::Escalated(diag),
            },
            VertexRefusal::Plane(what) => unreachable!(
                "{vertex_key:?}: the split plane reads into the table whole, yet {what}"
            ),
        })?;
        if decided.sign == Sign::Zero {
            on_vertices.push(vertex_key);
            on_margins.insert(vertex_key, decided.margin);
        }
        sides.insert(vertex_key, PlaneSide::of_sign(decided.sign));
    }
    Ok((sides, on_vertices, on_margins, on_plane))
}

/// What [`insert_crossings`] split, and what it found in the plane.
#[derive(Debug)]
pub(super) struct CrossingSplits {
    /// Each edge a crossing split, with the vertex and the piece it minted,
    /// in mint order, checked as each was minted.
    pub(super) pieces: crate::lineage::EdgeSplits,
    /// Each edge the reading found lying in the plane, with the margin
    /// that decided it (`Pose::Lies`), which the split's row of the edge
    /// carries (`super::edge_in_plane`).
    pub(super) lies: BTreeMap<crate::entity::EdgeKey, geom_core::MarginDiag>,
}

impl CrossingSplits {
    /// No edge split, and none in the plane.
    pub(super) fn none() -> Self {
        let tag = crate::lineage::LineageRows::EdgeDivisions(None);
        Self {
            pieces: crate::lineage::EdgeSplits::new(tag),
            lies: BTreeMap::new(),
        }
    }
}

/// **Crossing insertion**: every edge's carrier read against the plane
/// by the curve × face crossing reading ([`cross()`]), independent of the
/// vertex sides:
///
/// - `Lies` and `Apart` insert nothing: an edge in the plane has its
///   ends ON through the vertex sides.
/// - Each meeting strictly inside the span, a crossing or the pose's
///   touch, splits the edge, ascending: the first split leaves the parent
///   with `[t₀, tₐ]` and mints the trailing child `[tₐ, t₁]`, on which
///   the next lies. A touch leaves a same-side ON contact for the sector
///   classification (the graze net).
/// - The vertex sides are a record ([`classify_vertices`]), read ahead of
///   the crossing reading and checked against it
///   ([`geom_brep::curve_face::ends_agree`]): a meeting the reading gives
///   an end, or the edge lying in the plane, stands on that end's vertex
///   recorded on it (every vertex is recorded on the plane or decided
///   past the band, so one not recorded is decided off). Nothing is
///   inserted at an end.
/// - Vertex sides decided opposite past the band, while the reading
///   finds no meeting inside the span and none at an end, contradict
///   each other ([`MeetFault::Contradiction`]): a kernel fault, never a
///   pose.
/// - A spline carrier's span is read by the table's ring composite, and
///   each crossing it stores is admitted at the store
///   ([`stored_crossing`]).
/// - Any window is [`SplitReduceError::CrossingEscalated`].
/// - Two line edges ending on one pair of point keys are one segment by
///   structure, so they cross the plane at one point: the later crossing
///   lands on the earlier's point and shares its key, as an op's copies
///   of one vertex do. Each half-pair then ends on one key at both
///   bounds, and the census infers no record from shared bounds, so the
///   operand's `EdgeEdge` record of the pair is owed on both half-pairs,
///   carried through the split's lineage.
///
/// Every split is certified by `split_edge` itself (the span's place of
/// the parameter and the children's re-certification). New vertices are
/// ON by the decision that placed them: a crossing root lies on the
/// plane, and a touch within the band of it by the pose's `Tangent`.
/// Their verdicts are cached without re-measuring. A piece that an
/// earlier split names refuses [`SplitReduceError::LineageRow`].
pub(super) fn insert_crossings<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    plane: &SplitPlane<T>,
    (sides, on_vertices, on_plane): (
        &mut SecondaryMap<VertexKey, PlaneSide>,
        &mut Vec<VertexKey>,
        &SecondaryMap<VertexKey, ()>,
    ),
    tol: Tol,
) -> Result<CrossingSplits, SplitReduceError> {
    let CrossingSplits {
        mut pieces,
        mut lies,
    } = CrossingSplits::none();
    let band = geom_core::Band::linear(tol)?;
    let surface = plane.surface();
    // Snapshot: splitting adds edges; only operand edges can cross (a
    // split child's remaining crossing is handled through the parent's
    // root list below).
    let snapshot: Vec<_> = body.edges().map(|(k, e)| (k, e.clone())).collect();
    // The crossing minted on each segment, by its two ends' point keys:
    // a later line edge on the segment lands its crossing on that
    // vertex's point key.
    let mut segment_crossings: BTreeMap<[PointKey; 2], VertexKey> = BTreeMap::new();
    for (edge_key, edge) in snapshot {
        let start = |body: &Body<T>, he, slot| {
            crate::live::linked(
                &body.half_edges,
                he,
                crate::entity::EntityId::HalfEdge,
                crate::entity::EntityId::Edge(edge_key),
                slot,
            )
            .start
        };
        let u = start(body, edge.he_plus, "he_plus");
        let v = start(body, edge.he_minus, "he_minus");
        // The snapshot's record is the live one: no `split_edge` before
        // this one touched this edge. So the edge resolves and its curve
        // is a link, and a miss panics (`live::OPERATORS_KEEP_LINKS`).
        let curve = match body.proven_edge(edge_key).curve() {
            CurveGeom::Certified(c) => c.clone(),
            CurveGeom::NoCarrier(_) => unreachable!(
                "{edge_key:?} is a null edge, and every door reaching here holds its body tier-2 \
                 clean, which refuses a null edge at rest"
            ),
        };
        let params = curve.params();
        // An end of the edge in the band's gap is its vertex's question.
        let refused = |fault| match fault {
            CrossWhy::End { end, diag, .. } => SplitReduceError::SliverVertex {
                vertex: match end {
                    geom_brep::curve_pair::SpanEnd::Start => u,
                    geom_brep::curve_pair::SpanEnd::Stop => v,
                },
                diag,
            },
            fault => SplitReduceError::CrossingEscalated {
                edge: edge_key,
                fault,
            },
        };
        // Whether each end's vertex is recorded on the plane, the start's
        // first, and whether either is.
        let ends_recorded = (on_plane.contains_key(u), on_plane.contains_key(v));
        let recorded = ends_recorded.0 || ends_recorded.1;
        let opposite_sides = matches!(
            (sides[u], sides[v]),
            (PlaneSide::Above, PlaneSide::Below) | (PlaneSide::Below, PlaneSide::Above)
        );
        let (roots, at_end) = match edge_roots(
            curve.carrier(),
            params,
            &surface,
            (ends_recorded, u == v),
            band,
        ) {
            Ok(Err(margin)) => {
                lies.insert(edge_key, margin);
                continue;
            }
            Ok(Ok(found)) => found,
            Err(fault) => return Err(refused(fault)),
        };
        // Sides decided opposite past the band: both offsets read off the
        // plane, not a section's side of a vertex on it.
        let opposite = !recorded && opposite_sides;
        if opposite && roots.is_empty() && !at_end {
            return Err(refused(CrossWhy::Method {
                door: geom_brep::curve_face::Door::PlaneCrossing,
                fault: MeetFault::Contradiction {
                    readings: "an edge's vertices decided on opposite sides of the split plane, \
                               and its carrier meeting the plane nowhere on its span",
                },
            }));
        }
        // A line edge's two ends' point keys, where it crosses once and
        // they are two.
        let segment = match (curve.carrier(), roots.len()) {
            (geom::Curve3::Line(_), 1) => {
                let key = |vk: VertexKey| {
                    body.get_vertex(vk)
                        .unwrap_or_else(|| unreachable!("{vk:?} ends a live edge"))
                        .point
                };
                let mut ends = [key(u), key(v)];
                ends.sort();
                (ends[0] != ends[1]).then_some(ends)
            }
            _ => None,
        };
        let mut target = edge_key;
        let span = Span::new(curve.carrier(), params);
        for place in roots {
            let t = stored_crossing(&place, &span, &surface, band).map_err(refused)?;
            // Any refusal here (in practice the certification lane's
            // strict-row ResidualExceeded) gets the crossing site
            // attached; the typed Euler error stays nested whole.
            let landing = segment.and_then(|ends| segment_crossings.get(&ends).copied());
            let created = match landing {
                Some(onto) => body.split_edge_onto(target, t, onto, tol),
                None => body.split_edge(target, t, tol),
            }
            .map_err(|source| SplitReduceError::CrossingInsertion {
                edge: target,
                endpoints: (u, v),
                source: Box::new(source.from_driver()),
            })?;
            if let (None, Some(ends)) = (landing, segment) {
                segment_crossings.insert(ends, created.vertex);
            }
            sides.insert(created.vertex, PlaneSide::On);
            on_vertices.push(created.vertex);
            pieces
                .push((target, created.vertex, created.new_edge))
                .map_err(SplitReduceError::LineageRow)?;
            target = created.new_edge;
        }
    }
    Ok(CrossingSplits { pieces, lies })
}

/// **A crossing the split stores**: a solved root as the table read it,
/// and a proposed one through the storing door
/// ([`geom_brep::curve_face::StoresCrossing`], DUAL-DESIGN DL5.2):
/// admitted by the scalar's own check where it certifies, and at a dual
/// by its base's on the value channel, with the tangent of the equation
/// the root solves. Which it is is
/// the place's shape, whatever the carrier's kind.
fn stored_crossing<T: Decide + geom_brep::curve_face::StoresCrossing>(
    place: &geom_brep::curve_face::Place<T>,
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<T, CrossWhy> {
    use geom_brep::curve_face::{Place, StoreRefusal};
    use geom_core::solved::Unadmitted;
    let fault = |door, fault| CrossWhy::Method { door, fault };
    place
        .stored(span, surface, band)
        // Inside the span at every candidate within its reach, by the
        // table's placement: the split's interiority follows, and the
        // bound is dropped.
        .map(|stored| stored.into_parts().0)
        .map_err(|why| {
            let door = match place {
                Place::Proposed(found) => found.door(),
                // A solved place is stored as it is.
                Place::Solved { .. } => geom_brep::curve_face::Door::PlaneCrossing,
            };
            match why {
                StoreRefusal::Unadmitted(Unadmitted::Undecided(diag))
                | StoreRefusal::FlatSlope(Some(diag))
                | StoreRefusal::Unbracketed(Some(diag)) => fault(door, MeetFault::Escalated(diag)),
                StoreRefusal::FlatSlope(None) => fault(
                    door,
                    MeetFault::Unsettled(geom_brep::roots::Unsettled::Tangency),
                ),
                StoreRefusal::Unadmitted(Unadmitted::Off { row, .. }) => fault(
                    door,
                    MeetFault::Unsettled(geom_brep::roots::Unsettled::Meter { row }),
                ),
                StoreRefusal::Unadmitted(Unadmitted::Unbounded { .. }) => fault(
                    door,
                    MeetFault::Unsettled(geom_brep::roots::Unsettled::Reach),
                ),
                StoreRefusal::NoFoot | StoreRefusal::NotBuilt { .. } => fault(
                    door,
                    MeetFault::Unsupported {
                        pose: "a searched crossing is not stored at this scalar: its side of \
                               the storing door is not built",
                    },
                ),
                StoreRefusal::Desync => fault(door, MeetFault::Desync),
                StoreRefusal::Unadmitted(Unadmitted::Outside { .. })
                | StoreRefusal::Unbracketed(None) => fault(
                    door,
                    MeetFault::Contradiction {
                        readings: StoreRefusal::UNHELD,
                    },
                ),
            }
        })
}

/// [`edge_roots`]'s answer: each meeting strictly inside the span at its
/// place, and whether a meeting sits at an end.
type EdgeRoots<T> = (Vec<geom_brep::curve_face::Place<T>>, bool);

/// **An edge's meetings with the split plane** ([`insert_crossings`]):
/// `Err` of the deciding margin where the carrier lies in the plane; else
/// the parameters strictly inside the span, ascending, and whether a
/// meeting sits at an end. What an end owns is [`cross()`]'s answer, and
/// whether its vertex is on the plane is its record (`ends_recorded`, the
/// start's first; `one_vertex` where both ends are one vertex): the two
/// are checked against each other ([`geom_brep::curve_face::ends_agree`])
/// and neither decides the other. Any window refuses.
fn edge_roots<T: geom_brep::ScalarLanes>(
    carrier: &geom::Curve3<T>,
    params: (T, T),
    surface: &geom::Surface<T>,
    (ends_recorded, one_vertex): ((bool, bool), bool),
    band: Band,
) -> Result<Result<EdgeRoots<T>, geom_core::MarginDiag>, CrossWhy> {
    let span = Span::new(carrier, params);
    let answer = cross(&span, surface, band);
    geom_brep::curve_face::ends_agree(
        &span,
        surface,
        &answer,
        ([!ends_recorded.0, !ends_recorded.1], one_vertex),
        band,
    )?;
    let found = answer.map_err(|refusal| refusal.leading().why)?;
    if let Pose::Lies(margin) = found.pose {
        return Ok(Err(margin));
    }
    let mut roots = Vec::new();
    let mut at_end = false;
    for m in found.meetings {
        match m.on_span {
            OnSpan::Inside => roots.push(m.place),
            OnSpan::End(_) | OnSpan::Joined { .. } => at_end = true,
        }
    }
    Ok(Ok((roots, at_end)))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_brep::curve_face::{CrossWhy, PoseRefusal, PoseRung, cross};
    use geom_brep::curve_pair::Span;
    use geom_core::{Band, Point3, Vec3};

    /// **A run-joined end is its own vertex's, by that vertex's record.**
    /// A line whose start stands `0.5ε` off a plane it crosses `K/2·ε`
    /// along: the crossing is the start's meeting, by its run. With the
    /// start's vertex recorded on the plane it is that vertex's, and
    /// nothing is inserted. With only the stop's recorded, the run's end
    /// has no record, and the two readings contradict. Red where any
    /// recorded end stands for the joined one.
    #[test]
    fn a_joined_end_is_read_by_its_own_vertexs_record() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let (zero, k) = (band.zero(), band.k());
        let along = 0.5 * k * zero;
        let sin = 0.5 * zero / along;
        let line = geom::Curve3::line(
            Point3::new(0.0, 0.0, 0.5 * zero),
            geom_core::UnitVec3::along(Vec3::new(f64::sqrt(1.0 - sin * sin), 0.0, -sin)),
        );
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let read = |recorded| super::edge_roots(&line, (0.0, 1.0), &plane, (recorded, false), band);
        let own = read((true, false));
        assert!(
            matches!(&own, Ok(Ok((roots, true))) if roots.is_empty()),
            "the start's vertex recorded: {own:?}"
        );
        for recorded in [(false, true), (false, false)] {
            let other = read(recorded);
            assert!(
                matches!(
                    other,
                    Err(CrossWhy::Method {
                        fault: geom_brep::curve_pair::MeetFault::Contradiction { .. },
                        ..
                    })
                ),
                "the ends recorded {recorded:?}: {other:?}"
            );
        }
    }

    /// **The ring composite's in-band meeting is no ordering question at
    /// the split** ([`super::super::window_reading`]): its `Touch` is a
    /// stretch where a spline edge meets the plane in band, not two roots
    /// the band cannot order, so the split asks whether the plane cuts the
    /// edge, grazes it or misses it and ends on its own lever, with no
    /// declaration. The same fault at the plane-crossing door stays the
    /// ordering question.
    #[test]
    fn the_composites_in_band_meeting_asks_the_graze_at_the_split() {
        use geom_core::Decide;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let diag = 3e-9_f64
            .sign_within(band)
            .unwrap_err()
            .named(geom_core::test_support::StandIn::Reading.erased());
        let render = |door| {
            super::SplitReduceError::CrossingEscalated {
                edge: crate::entity::EdgeKey::default(),
                fault: CrossWhy::Method {
                    door,
                    fault: geom_brep::curve_pair::MeetFault::Touch(diag),
                },
            }
            .render(geom_brep::recourse::Reading::Build)
        };
        let composite = render(geom_brep::curve_face::Door::SplineComposite);
        assert!(
            composite.starts_with(&format!(
                "whether a plane cuts a curved edge, grazes it or misses it is undecided: {}. ",
                diag.payload()
            )) && composite.ends_with(&format!("Recourse: {}", geom_core::SPLIT_PLANE_RECOURSE))
                && !composite.contains("declare"),
            "{composite}"
        );
        let plane = render(geom_brep::curve_face::Door::PlaneCrossing);
        assert!(
            plane.starts_with("which of two crossings on an edge comes first is undecided: "),
            "{plane}"
        );
    }

    /// **Vertex sides decided opposite where the carrier meets the plane
    /// nowhere contradict.** A unit cube with one top corner's point moved
    /// up to `z = 2`, off its edges' carriers, against the plane
    /// `z = 1.5`: each edge at that corner has its ends decided either side
    /// of the plane, while its stored line stays below it, a root past the
    /// span or parallel to the plane. The split refuses
    /// [`MeetFault::Contradiction`](geom_brep::curve_pair::MeetFault::Contradiction),
    /// a kernel fault; reading the sides' interpolation instead would
    /// split the edge at a root its carrier does not have.
    #[test]
    fn sides_opposite_with_no_crossing_contradict() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        let top = body
            .vertices
            .iter()
            .map(|(_, v)| v.point)
            .find(|&k| {
                let p = body.points[k];
                p.x > 0.5 && p.y > 0.5 && p.z > 0.5
            })
            .unwrap();
        body.points[top].z = 2.0;
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, 1.5),
            Vec3::unit_z(),
            tol,
        );
        let (mut sides, mut on, on_plane) = super::classify_vertices(&body, &plane, band).unwrap();
        let got = super::insert_crossings(&mut body, &plane, (&mut sides, &mut on, &on_plane), tol);
        assert!(
            matches!(
                got,
                Err(crate::SplitReduceError::CrossingEscalated {
                    fault: CrossWhy::Method {
                        fault: geom_brep::curve_pair::MeetFault::Contradiction { .. },
                        ..
                    },
                    ..
                })
            ),
            "the sides contradict the carrier: {got:?}"
        );
    }

    /// **Sides decided opposite across a carrier apart from the plane
    /// contradict.** A unit cube with both ends of its edge over `(1, 1)`
    /// moved to `z = 1.2`, against the plane `z = 1.1`: that edge has both
    /// ends above and its line below, apart and on one side. Each of the
    /// four edges leaving those corners keeps its line in `z = 0` or
    /// `z = 1`, apart from the plane, with one end above it and one below.
    /// Those are the only edges whose sides are opposite, and their pose is
    /// `Apart`: [`MeetFault::Contradiction`](geom_brep::curve_pair::MeetFault::Contradiction),
    /// on an edge whose line is parallel to the plane, never an edge passed
    /// over.
    #[test]
    fn sides_opposite_across_an_apart_carrier_contradict() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        let moved: Vec<_> = body
            .vertices
            .iter()
            .map(|(_, v)| v.point)
            .filter(|&k| {
                let p = body.points[k];
                p.x > 0.5 && p.y > 0.5
            })
            .collect();
        assert_eq!(moved.len(), 2, "the edge over (1, 1)");
        for k in moved {
            body.points[k].z = 1.2;
        }
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, 1.1),
            Vec3::unit_z(),
            tol,
        );
        let (mut sides, mut on, on_plane) = super::classify_vertices(&body, &plane, band).unwrap();
        let lines: Vec<_> = body
            .edge_views()
            .map(|e| (e.key(), e.certified().map(|c| c.carrier().clone())))
            .collect();
        let got = super::insert_crossings(&mut body, &plane, (&mut sides, &mut on, &on_plane), tol);
        let Err(crate::SplitReduceError::CrossingEscalated {
            edge,
            fault:
                CrossWhy::Method {
                    fault: geom_brep::curve_pair::MeetFault::Contradiction { .. },
                    ..
                },
        }) = got
        else {
            panic!("the sides contradict the apart carrier: {got:?}")
        };
        let Some((_, Some(geom::Curve3::Line(line)))) = lines.iter().find(|(k, _)| *k == edge)
        else {
            panic!("{edge:?} is a line edge of the cube")
        };
        assert!(
            line.dir.get().z.abs() < 1e-12,
            "{edge:?} lies parallel to the plane"
        );
    }

    /// **A line whose two ends lie on the plane lies in it, however its
    /// drift reads.** A unit cube against a plane through the middle of
    /// its top, tilted along `x` so the top's offset runs `k` zeros of the
    /// band across it, from `−k/2` to `k/2` zeros: each top vertex is on
    /// the plane, each top edge along `y` has no drift, and each along `x`
    /// drifts `k` zeros, in the band's gap at `1.2` and `1.6`. A line's
    /// offset is affine, so both ends within the zero put every point
    /// between within it: the four top edges lie in the plane, and nothing
    /// is inserted. Red where a line's pose reads its drift in the gap
    /// with both ends on the plane (`CrossingEscalated` on the
    /// axis-parallel rung).
    #[test]
    fn a_line_with_both_ends_on_the_plane_lies_in_it() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).unwrap();
        for k in [0.6, 1.2, 1.6] {
            let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
            let plane = crate::test_support_fixtures::split_plane(
                Point3::new(0.5, 0.5, 1.0),
                Vec3::new(-k * band.zero(), 0.0, 1.0),
                tol,
            );
            let (mut sides, mut on, on_plane) =
                super::classify_vertices(&body, &plane, band).unwrap();
            assert_eq!(
                on.len(),
                4,
                "{k} zeros: the top's four vertices are on the plane"
            );
            let got =
                super::insert_crossings(&mut body, &plane, (&mut sides, &mut on, &on_plane), tol);
            let Ok(super::CrossingSplits { lies, .. }) = &got else {
                panic!("{k} zeros: the split inserts its crossings: {got:?}")
            };
            assert_eq!(
                lies.len(),
                4,
                "{k} zeros: the top's four edges lie in the plane"
            );
            assert_eq!(body.edges().count(), 12, "{k} zeros: no edge is split");
        }
    }

    /// **A root the end rule joins to a vertex on the plane is that end's;
    /// beside a vertex off the plane it contradicts.** A unit cylinder-wall sheet over
    /// `u ∈ [4.2, 4.4]`, and a plane through `0.5ε` off its corner `P` at
    /// `u = 4.2`, at a slope of `0.15` along the rim there: each rim
    /// crosses the plane about `3.3ε` from `P` by its chord, in the band's
    /// gap, along a run from the rim's start that is on the plane
    /// throughout: the start's meeting, by the span's end rule. With `P`
    /// on the plane by its offset the meeting is `P`'s record and nothing
    /// is inserted. With `P`'s point moved `100Kε` off the plane (so its
    /// offset is decided off it) and the carrier left where it was, the
    /// run's end has no record on the plane, and the split refuses the
    /// two readings as a contradiction.
    #[test]
    fn a_joined_root_beside_a_vertex_on_the_plane_is_its_ends_and_off_it_contradicts() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).unwrap();
        let u0: f64 = 4.2;
        let p = Point3::new(u0.cos(), u0.sin(), 0.0);
        let n = (Vec3::new(-u0.sin(), u0.cos(), 0.0) * 0.15
            + Vec3::new(u0.cos(), u0.sin(), 0.0) * (1.0f64 - 0.15 * 0.15).sqrt())
        .normalize();
        let plane = crate::test_support_fixtures::split_plane(p + n * (0.5 * band.zero()), n, tol);
        let read = |moved: bool| {
            let mut body = crate::body::Body::<f64>::new();
            crate::test_support_fixtures::unit_cyl_sheet(
                &mut body,
                None,
                (u0, u0 + 0.2),
                (0.0, 1.0),
                geom_brep::FaceSense::ALONG,
                tol,
            );
            if moved {
                let k = body
                    .vertices
                    .iter()
                    .map(|(_, v)| v.point)
                    .find(|&k| (body.points[k] - p).norm() < 1e-9)
                    .unwrap();
                body.points[k] = p + n * (100.0 * band.escalate());
            }
            let (mut sides, mut on, on_plane) =
                super::classify_vertices(&body, &plane, band).unwrap();
            let edges = body.edges().count();
            super::insert_crossings(&mut body, &plane, (&mut sides, &mut on, &on_plane), tol)
                .map(|_| body.edges().count() - edges)
        };
        let on = read(false);
        assert!(matches!(on, Ok(0)), "P on the plane: {on:?}");
        let off = read(true);
        assert!(
            matches!(
                off,
                Err(crate::SplitReduceError::CrossingEscalated {
                    fault: CrossWhy::Method {
                        fault: geom_brep::curve_pair::MeetFault::Contradiction { .. },
                        ..
                    },
                    ..
                })
            ),
            "P off the plane: {off:?}"
        );
    }

    /// **A dip beside a vertex on the plane is that vertex's only where
    /// the end rule gives it the vertex's end; past the band it refuses
    /// the split.** An ellipse square to the split plane, semi-axis `1`
    /// along the plane's normal, its centre the dip's depth short of the
    /// axis's length above the plane, so its belly dips that far across
    /// the plane, the other semi-axis set so its two roots stand `0.6Kε`
    /// apart, in the band's gap. The edge runs from `V`, recorded on the
    /// plane at the first root, through the dip to past the second.
    ///
    /// - A dip of `0.5ε`: the belly in the zero band is a touch, `V`'s by
    ///   its chord. Nothing is inserted, at `V`'s end. With the edge
    ///   stopped where it stands `4ε` off the plane, in the band's gap,
    ///   the touch's run to that end is read neither on nor off: whether
    ///   the touch is that end's turns on it, and the pose refuses (C5: a
    ///   run with a point in the gap, an end included, joins neither way).
    /// - `4ε`: the belly in the gap refuses at the pose.
    /// - `K + 2` bands: the belly decided across. The second root's chord
    ///   to `V` is in the gap, and its run back to `V` passes the dip, so
    ///   no end owns it: the split refuses on that chord. Red where a
    ///   window at an end with its vertex recorded is that vertex's (the
    ///   dip's crossings lost, nothing inserted).
    #[test]
    fn a_dip_beside_a_vertex_on_the_plane_is_its_only_by_the_end_rule() {
        use geom_brep::curve_face::{Door, PoseRefusal, PoseRung};
        use geom_brep::curve_pair::MeetFault;
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let e = band.zero();
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let read = |dip: f64, far: f64| {
            let delta = (1.0 - dip * e).acos();
            let across = 0.6 * band.escalate() / (2.0 * delta.sin());
            let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, 1.0 - dip * e),
                    Vec3::unit_x(),
                    Vec3::unit_z(),
                ),
                geom_core::Size::fixture(1.0),
                geom_core::Size::fixture(across),
            ));
            let pi = core::f64::consts::PI;
            let span = (pi - delta, pi + far * delta);
            assert!(
                ellipse.eval(span.0).z.abs() <= 1e-3 * e,
                "dip {dip}: V on the plane, at {:?}",
                ellipse.eval(span.0)
            );
            super::edge_roots(&ellipse, span, &plane, ((true, false), false), band)
        };
        let touch = read(0.5, 5.0);
        assert!(
            matches!(&touch, Ok(Ok((roots, true))) if roots.is_empty()),
            "a dip in the zero band is V's: {touch:?}"
        );
        let touch = read(0.5, 3.0);
        assert!(
            matches!(
                touch,
                Err(CrossWhy::Pose(PoseRefusal::InBand {
                    rung: PoseRung::Kappa,
                    diag,
                })) if diag.predicate == geom_brep::EndRunRead::Off.erased()
            ),
            "a dip in the zero band beside a far end in the gap refuses on its run: {touch:?}"
        );
        let gap = read(4.0, 3.0);
        assert!(
            matches!(
                gap,
                Err(CrossWhy::Pose(PoseRefusal::InBand {
                    rung: PoseRung::BellyGraze,
                    ..
                }))
            ),
            "a dip in the gap refuses at the pose: {gap:?}"
        );
        let past = read(band.k() + 2.0, 3.0);
        assert!(
            matches!(
                past,
                Err(CrossWhy::Method {
                    door: Door::PlaneCrossing,
                    fault: MeetFault::Escalated(_),
                })
            ),
            "a dip past the band beside V refuses on the second root's chord: {past:?}"
        );
    }

    /// **A graze's side is read on its far extreme, and a belly in the
    /// gap keeps its margin, each door that reads the fault ending on it.**
    /// A circle in a plane square to the query plane, at K just above 2.
    ///
    /// - Radius 2.2ε, its centre 1.3ε off: the parallel gate passes
    ///   `R = 2.2ε`, the belly decides the graze (`R − |D| = 0.9ε`), and
    ///   its side is the far extreme's sign, `±3.5ε`, past the band: one
    ///   touch at the nearer extreme, `0.9ε` the other side of the plane.
    ///   Red where the side is read on the centre's height `D`, in the
    ///   gap.
    /// - Radius 4ε, its centre 2.5ε off: the belly `R − |D| = 1.5ε` lies in
    ///   the gap and refuses, carrying it. Read as a margin, it ends as one:
    ///   the split's lever; the census's coincidence menu, not the defect
    ///   ending a poisoned margin takes. The Boolean's ending is its own
    ///   row's (`the_conic_root_lane_ends_alike_at_the_split_and_the_boolean`).
    ///
    /// Either side, either normal, over the ε a run at that K admits.
    #[test]
    fn a_graze_side_is_read_on_its_far_extreme_and_a_belly_in_the_gap_keeps_its_margin() {
        let circle = |radius: f64, centre: f64| {
            geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, centre),
                    Vec3::unit_x(),
                    Vec3::unit_z(),
                ),
                geom_core::Size::fixture(radius),
                geom_core::Size::fixture(radius),
            ))
        };
        for e in [1e-3, 1e-6, 1e-9, 2e-11] {
            let band = Band::new(e, 2.1 * e).unwrap();
            for (off, nz) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let label = format!("ε = {e:e}, centre {off}·ε, normal {nz}·z");
                let plane = crate::test_support_fixtures::split_plane(
                    Point3::origin(),
                    Vec3::new(0.0, 0.0, nz),
                    geom_core::Tol::witness(),
                );
                // The graze: one touch, at the extreme nearer the plane.
                let carrier = circle(2.2 * e, 1.3 * off * e);
                let got = cross(
                    &Span::new(&carrier, (0.0, core::f64::consts::TAU)),
                    &plane.surface(),
                    band,
                )
                .unwrap_or_else(|r| panic!("{label}: the graze refused, {:?}", r.windows[0].why));
                let [touch] = got.meetings.as_slice() else {
                    panic!("{label}: {got:?}");
                };
                assert!(
                    (touch.place.point().z + 0.9 * off * e).abs() <= 1e-6 * e,
                    "{label}: the touch at {:?}, not at the nearer extreme {:e}",
                    touch.place.point(),
                    -0.9 * off * e
                );
                // The belly in the gap.
                let carrier = circle(4.0 * e, 2.5 * off * e);
                let got = cross(
                    &Span::new(&carrier, (0.0, core::f64::consts::TAU)),
                    &plane.surface(),
                    band,
                );
                let fault = match &got {
                    Err(refusal) => refusal.windows[0].why,
                    Ok(read) => panic!("{label}: {read:?}"),
                };
                let CrossWhy::Pose(PoseRefusal::InBand {
                    rung: PoseRung::BellyGraze,
                    diag,
                }) = fault
                else {
                    panic!("{label}: {got:?}");
                };
                let diag = diag.reading();
                assert_eq!(
                    diag.predicate,
                    geom_brep::EdgeFacePose::BellyGraze.erased(),
                    "{label}"
                );
                let geom_core::ErrorTextReading::Value(belly) =
                    diag.margin.diagnostic_f64_for_error_text()
                else {
                    panic!("{label}: {diag:?}");
                };
                assert!(
                    (belly - 1.5 * e).abs() <= 1e-6 * e,
                    "{label}: the belly {belly:e}"
                );
                let split = crate::SplitReduceError::CrossingEscalated {
                    edge: crate::EdgeKey::default(),
                    fault,
                }
                .render(geom_brep::recourse::Reading::Build);
                assert!(
                    split.contains("inside the ambiguity band")
                        && split
                            .ends_with(&format!(". Recourse: {}", geom_core::SPLIT_PLANE_RECOURSE)),
                    "{label}: the split's lever: {split}"
                );
                let null = crate::EntityId::Face(crate::FaceKey::default());
                let census = crate::ValidationError::CensusEscalated {
                    a: null,
                    b: null,
                    cause: diag,
                }
                .render(geom_brep::recourse::Reading::AtRest);
                assert!(
                    census.ends_with(&format!("Recourse: {}", geom_core::COINCIDENCE_RECOURSE))
                        && !census.contains("defect"),
                    "{label}: the census's coincidence menu: {census}"
                );
            }
        }
    }
}

/// **A crossing past the band of a thin ellipse's fast end splits**
/// (`work/onecopy/a-plane-crossing-past-the-band-of-a-thin-ellipses-fast-end-read-at-the-end.md`,
/// `work/onecopy/the-euler-splits-interiority-gate-meters-an-end-gap-at-the-speed-floor.md`).
/// A planar cap on the half of a 1000 × 1 ellipse (the unit cylinder cut
/// by a plane `cos φ = 10⁻³` off its axis) from one minor vertex to the
/// other, through its major end: its two ends are its fast ends, where it
/// runs 1000 m/rad. A plane square to the major axis, `s` along it from
/// the ends (50, 500 and 5000 zeros), crosses the arc `s` (by chord) from
/// each end. Three readings of the speed floor (1 m/rad), which reads
/// `s/1000` at the end or in band, stood between the crossing and its
/// split, one after the other:
/// - main's plane door placed the root at the end and dropped it;
/// - PR 6687's door placed it inside, and `split_edge`'s interiority gate
///   refused;
/// - with that gate on the span's reading, certification's check 2
///   refused the child from the end to the root (`IntervalNotForward`).
///
/// Each now reads the chord. A cut 10⁵ zeros in splits too, as a control.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod thin_ellipse_rows {
    use geom::{Curve3, Surface};
    use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
    use geom_core::{Band, Point3, Tol, Vec3};

    use crate::body::Body;
    use crate::construction::FaceSurface;
    use crate::euler::{MefSite, MevSite};

    /// The cap, and the ellipse's major direction.
    fn thin_cap(tol: Tol) -> (Body<f64>, Vec3<f64>) {
        let c = 1e-3_f64;
        let s = (1.0 - c * c).sqrt();
        let (axis, major) = (Vec3::new(-s, 0.0, c), Vec3::new(c, 0.0, s));
        let carrier = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), axis, major),
            geom_core::Size::fixture(1.0 / c),
            geom_core::Size::fixture(1.0),
        ));
        let half = core::f64::consts::FRAC_PI_2;
        let span = (half, 3.0 * half);
        let (p0, p1) = (carrier.eval(span.0), carrier.eval(span.1));
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p0, geom_brep::FaceSense::ALONG).unwrap();
        let wall = body.add_surface(Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        });
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), axis, major),
        });
        let arc = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p1,
                EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(wall, plane),
                        selector: CurveSelector::Witness(carrier.eval(2.0 * half)),
                    },
                    carrier: geom_brep::StatedCurve::new(carrier),
                    param_start: span.0,
                    param_end: span.1,
                },
                tol,
            )
            .unwrap();
        body.mef(
            MefSite::Chords {
                he1: arc.he_minus,
                he2: arc.he_plus,
            },
            EdgeCurveSpec::line_between(p1, p0),
            FaceSurface::Shared {
                key: plane,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap();
        (body, major)
    }

    #[test]
    fn a_crossing_at_a_thin_ellipses_fast_end_splits() {
        splits_at_this_runs_band();
    }

    /// The row at the least ε and at 1e-6 whatever ε this run reads: each in a
    /// child process of this test binary at that ε (the child row
    /// [`a_crossing_at_a_thin_ellipses_fast_end_splits_child`]), so a run
    /// at the default ε holds the band's two ends too.
    #[test]
    fn a_crossing_at_a_thin_ellipses_fast_end_splits_at_the_bands_ends() {
        let row = "splitting::classify::thin_ellipse_rows::a_crossing_at_a_thin_ellipses_fast_end_splits_child";
        for eps in [test_utils::least_eps(), 1e-6] {
            let exe = std::env::current_exe().expect("a running test binary has a path");
            let out = std::process::Command::new(&exe)
                .args([row, "--exact", "--ignored", "--test-threads=1"])
                .env(geom_core::tolerance::ENV_EPS, format!("{eps:e}"))
                .env_remove("CAD_AMBIGUITY_K")
                .output()
                .expect("the child row spawns");
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert!(
                out.status.success() && stdout.contains("1 passed"),
                "at ε = {eps:e} the child row failed or did not run:\n{stdout}\n{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }

    /// The child the row above runs at each ε: the row itself.
    #[test]
    #[ignore = "child row: run at a stated ε by a_crossing_at_a_thin_ellipses_fast_end_splits_at_the_bands_ends"]
    fn a_crossing_at_a_thin_ellipses_fast_end_splits_child() {
        splits_at_this_runs_band();
    }

    /// The cuts and the control at the run's own band.
    fn splits_at_this_runs_band() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let cut = |s: f64| {
            let (mut body, major) = thin_cap(tol);
            let plane = crate::test_support_fixtures::split_plane(
                Point3::origin() + major * (-s),
                major,
                tol,
            );
            let (mut sides, mut on, on_plane) =
                super::classify_vertices(&body, &plane, band).unwrap();
            let edges = body.edges().count();
            super::insert_crossings(&mut body, &plane, (&mut sides, &mut on, &on_plane), tol)
                .map(|_| body.edges().count() - edges)
        };
        // The chord past the band; its gap at the floor, `s/1000`, at a
        // twentieth of the zero, half of it, and in the band's gap.
        for s in [50.0, 500.0, 5000.0].map(|k| k * band.zero()) {
            match cut(s) {
                Ok(pieces) => assert_eq!(pieces, 2, "s = {s:e}: both crossings split"),
                Err(e) => panic!("s = {s:e}: both crossings split, not {e:?}"),
            }
        }
        assert_eq!(
            cut(1e5 * band.zero()).unwrap(),
            2,
            "a hundred thousand zeros in, both crossings split"
        );
    }
}

/// **A level plane under `face`**, the gap that the gate reads between the
/// two, less the face's error, standing at `gap`; and the gap as read.
///
/// # Panics
///
/// Where the face has no reach.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(super) fn plane_under(
    body: &Body<f64>,
    face: crate::entity::FaceKey,
    gap: f64,
    tol: Tol,
) -> (SplitPlane<f64>, f64) {
    let band = Band::linear(tol).unwrap();
    let at = |z: f64| {
        let origin = geom_core::Point3::new(0.0, 0.0, z);
        let up = geom_core::Vec3::unit_z();
        let plane = crate::test_support_fixtures::split_plane(origin, up, tol);
        let reach =
            crate::census::face_reach_toward(body, face, plane.origin, plane.normal, band).unwrap();
        (plane, reach.0 - face_error(body, face, band).get())
    };
    let (_, from) = at(-2.0);
    at(-2.0 + from - gap)
}

/// **A torn curve panics at the split gate and at the crossing
/// insertion**: the miss is a kernel defect, never an operand's
/// scaffolding.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torn_rows {
    use geom_core::{Band, Point3, Tol, Vec3};

    use crate::entity::EntityId;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};

    #[test]
    fn a_torn_curve_panics_at_the_gate_and_the_crossing_insertion() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::unit_z(),
            tol,
        );
        let (edge, curve) = body.edges().next().map(|(k, e)| (k, e.curve)).unwrap();
        let (mut sides, mut on, on_plane) = super::classify_vertices(&body, &plane, band).unwrap();
        body.curves.remove(curve);
        let named = format!("{}'s curve names", EntityId::Edge(edge));
        assert_torn_op_panics("carrier_gate", &mut body, &[&named, ROW_FOUR], |b| {
            super::carrier_gate(b, &plane, super::Near::Off, band)
        });
        assert_torn_op_panics("insert_crossings", &mut body, &[&named, ROW_FOUR], |b| {
            super::insert_crossings(b, &plane, (&mut sides, &mut on, &on_plane), tol)
        });
    }

    /// **A ball's gap from the plane in the band does not clear the gate.**
    /// The unit ball's south cap over a level plane, its reach's gap from the
    /// plane less its error between ε and Kε: the gate refuses the cap by its
    /// kind, and no escalation is left. Past the band it clears. Red where a
    /// gap in the band clears a face.
    #[test]
    fn a_gap_in_the_band_does_not_clear_the_gate() {
        use crate::splitting::SplitReduceError;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (eps, far) = (band.zero(), band.escalate());
        let (body, cap) = crate::test_support_fixtures::sphere_cap(0.3, tol);
        for (gap, clears) in [((eps * far).sqrt(), false), (4.0 * far, true)] {
            let (plane, read) = super::plane_under(&body, cap, gap, tol);
            assert!((read - gap).abs() < 0.1 * gap, "a gap of {gap:e}: {read:e}");
            let run = geom_core::k_stats::Bracket::open();
            let got = super::carrier_gate(&body, &plane, super::Near::Off, band);
            let left = run.finish();
            assert!(left.escalations.is_empty(), "{:?}", left.escalations);
            match got {
                Ok(()) => assert!(clears, "a gap of {gap:e} clears"),
                Err(SplitReduceError::CurvedBooleanUnsupported { face, .. }) => {
                    assert!(!clears && face == cap, "a gap of {gap:e} refuses {face:?}");
                }
                other => panic!("a gap of {gap:e}: {other:?}"),
            }
        }
    }

    /// **The gate's reads past a face it walked panic on a torn link.**
    /// The gate's face reach (`census::face_reach_toward`) reads the
    /// face's surface, and a dropped one panics naming it, where a read
    /// of the miss as no claim to make would clear the face.
    #[test]
    fn the_gate_panics_on_a_torn_surface() {
        use crate::live::OPERATORS_KEEP_LINKS;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let fresh = || crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::unit_z(),
            tol,
        );
        let mut body = fresh();
        let (face, surface) = body.faces().next().map(|(k, f)| (k, f.surface)).unwrap();
        assert!(
            crate::census::face_reach_toward(&body, face, plane.origin, plane.normal, band)
                .is_some(),
            "a sound face has a reach"
        );
        body.surfaces.remove(surface);
        let named = format!("{}'s surface names", EntityId::Face(face));
        assert_torn_op_panics(
            "face_reach_toward",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| crate::census::face_reach_toward(b, face, plane.origin, plane.normal, band),
        );
    }
}

/// **A ring composite's end is the end's meeting where `cross` gives it
/// one, and a refusal where it refuses**: an end the walk reads ON is the
/// end's meeting with its run carried (DL5.2), checked against the end's
/// record ([`geom_brep::curve_face::ends_agree`]), and a window at an end
/// refuses typed, whatever the record. Carriers and the exact oracle are
/// geom-brep's (`curve_face::composite::test_support_end_window`).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod end_window_rows {
    use geom::{NurbsCurve3, Surface};
    use geom_brep::curve_face::composite::test_support_end_window::{
        NEAR, THIN_RING_LEN, exact_root, stepped, straight, thin_ring,
    };
    use geom_brep::curve_face::{CrossWhy, Door, OnSpan, Place, cross};
    use geom_brep::curve_pair::{MeetFault, Span, SpanEnd};
    use geom_core::{Band, Tol};

    fn carrier(net: &NurbsCurve3<f64>) -> geom::Curve3<f64> {
        geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()))
    }

    /// Whether a meeting `edge_roots` read stands for the exact root
    /// `root`: a proposal whose reach along a straight carrier `len`
    /// long holds it.
    fn reads(place: &Place<f64>, root: (f64, f64), len: f64) -> bool {
        let Place::Proposed(found) = place else {
            return false;
        };
        let reach = found.along().metres().unwrap_or(0.0);
        let t = found.candidate();
        (root.0 - t).abs() * len <= reach && (root.1 - t).abs() * len <= reach
    }

    /// **The thin ring's crossing, read from every float step about
    /// `t = 0.37` with the start's vertex recorded, is read where it
    /// stands or refused typed, never dropped.** A meeting inside the
    /// span is the oracle's crossing. The start's meeting with nothing
    /// inside stands only where `cross` answers it (the end rule), or
    /// where the oracle's root lies within the band of the start. Where
    /// `cross` refuses, the answer is that refusal. At `2·10⁻¹³` the
    /// root stands 2.4 bands inside every span, and no start refuses: each
    /// read ON is the start's meeting though the root is past its band; at
    /// `10⁻⁹` it stands `5·10⁻⁴` bands from every start: there every
    /// start is read as the start's meeting.
    #[test]
    fn a_crossing_bands_inside_a_refused_start_is_read_or_refused_never_dropped() {
        let (net, ring) = thin_ring(Tol::witness());
        let root = exact_root(&net, &ring, (0.369, 0.371)).expect("the oracle's crossing");
        let carrier = carrier(&net);
        for zero in [1e-9, 1e-12, 2e-13] {
            let band = Band::linear_at(Tol::witness(), zero).unwrap();
            let (mut refused, mut at_start) = (0, 0);
            for t0 in (-40..40).map(|k| stepped(0.37, k)) {
                let crossed = cross(&Span::new(&carrier, (t0, 1.0)), &ring, band);
                let answer =
                    super::edge_roots(&carrier, (t0, 1.0), &ring, ((true, false), false), band);
                let within = (root.0 - t0) * THIN_RING_LEN <= zero;
                match &answer {
                    Ok(Ok((roots, end))) => {
                        for place in roots {
                            assert!(
                                reads(place, root, THIN_RING_LEN),
                                "ε {zero:e}, start {t0}: {place:?} is not the crossing {root:?}"
                            );
                        }
                        assert!(
                            !roots.is_empty() || (*end && (crossed.is_ok() || within)),
                            "ε {zero:e}, start {t0}: the crossing {root:?} inside the span is \
                             answered {answer:?}"
                        );
                        if roots.is_empty() {
                            at_start += 1;
                        }
                    }
                    Err(CrossWhy::Method {
                        door: Door::SplineComposite,
                        ..
                    }) if crossed.is_err() => refused += 1,
                    other => panic!("ε {zero:e}, start {t0}: answered {other:?}"),
                }
            }
            if zero == 1e-9 {
                assert_eq!(at_start, 80, "ε {zero:e}: the start's meeting, read");
            }
            if zero == 2e-13 {
                assert_eq!(refused, 0, "ε {zero:e}: a start read ON refuses");
            }
        }
    }

    /// **A recorded stop a float step from its shallow crossing is its
    /// meeting**: a straight cubic `0.002` long meeting a 1 km cylinder at
    /// the sine `10⁻⁴`, at `10⁻⁹`, from the six stops review PR 9249 read
    /// it at. Each is within three float steps of the oracle's crossing,
    /// `10⁻⁷` bands by the chord, and the walk reads the stop ON, so
    /// `cross` answers the stop's meeting, its run carried as its arc
    /// (geom-brep's `end_window_rows`), and nothing inside. With the
    /// stop's vertex recorded on the plane `edge_roots` reads that meeting
    /// and inserts nothing; with it decided off, the record and the
    /// stop's meeting contradict. Red where the stop's reading refuses
    /// (its continuation's reach in the band's gap), or where the record
    /// decides the stop's meeting.
    #[test]
    fn a_recorded_stop_a_float_step_from_its_shallow_crossing_is_its_meeting() {
        let len = 0.002;
        let (net, wall): (NurbsCurve3<f64>, Surface<f64>) = straight(
            ("cylinder", (1000.0, 0.0)),
            1e-4,
            (3, len, 0.37),
            (NEAR, Tol::witness()),
        );
        let root = exact_root(&net, &wall, (0.369, 0.371)).expect("the oracle's crossing");
        let carrier = carrier(&net);
        let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        for t1 in [
            0.369_998_620_083_513_2,
            0.369_998_620_083_513_4,
            0.369_998_620_083_513_64,
            0.369_998_620_083_513_86,
            0.369_998_620_083_514_1,
            0.369_998_620_083_514_3,
        ] {
            assert!(
                (t1 - root.0).abs() * len <= 1e-7 * band.zero(),
                "the stop {t1} is the crossing's"
            );
            let crossed = cross(&Span::new(&carrier, (0.0, t1)), &wall, band);
            assert!(
                matches!(&crossed, Ok(found) if matches!(
                    &found.meetings[..],
                    [m] if m.on_span == OnSpan::End(SpanEnd::Stop)
                )),
                "stop {t1}: cross answers the stop's meeting: {crossed:?}"
            );
            let answer =
                super::edge_roots(&carrier, (0.0, t1), &wall, ((false, true), false), band);
            assert!(
                matches!(&answer, Ok(Ok((roots, true))) if roots.is_empty()),
                "stop {t1}, its vertex recorded: {answer:?}"
            );
            let off = super::edge_roots(&carrier, (0.0, t1), &wall, ((false, false), false), band);
            assert!(
                matches!(
                    off,
                    Err(CrossWhy::Method {
                        door: Door::SplineComposite,
                        fault: MeetFault::Contradiction { .. },
                    })
                ),
                "stop {t1}, its vertex decided off: {off:?}"
            );
        }
    }
}
