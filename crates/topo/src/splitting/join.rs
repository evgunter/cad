//! Joining of null edges (ch. 14 §14.7, `splitconnect`): pair loose
//! null-edge halves into section-polygon chains, connect them with
//! real on-plane edges, and close each chain into a 2-loop **null
//! face** — recorded as F9 data
//! ([`NullFacePair::Split`](crate::null::NullFacePair)) with the
//! above/below roles determined by **vertex-key membership**, never by
//! `floops` list position or he1/he2 slot convention.
//!
//! The chord `mef`/`mekr` insertion, the ring re-homing and the
//! null-edge retirement this sweep drives are NOT here: they are
//! [`crate::chord_join`], one implementation shared with the boolean
//! lane's joining. What is here is the split lane's
//! **sweep** — the order it visits null edges in, the loose-end
//! pairing, and the role resolution, area certification and spur
//! reading it layers on the core's side-agnostic outcome, with the one
//! Euler operation it runs itself: the `kev` of a section strut.
//!
//! # The sweep (Programs 14.9/14.10, re-derived)
//!
//! Null edges are processed in the total lexicographic order of their
//! (coincident-copy) points ([`super::order`] — the ε-banded book sort
//! engineered out). Each edge offers its two halves in a fixed data
//! order (**up half first** — the half starting at `below_end`; the
//! book's "he1 first" as data, not slot). A half either consumes a
//! **loose end** or becomes one (growable typed collection; the book's
//! `ends[30]` is gone).
//!
//! Which loose end a half consumes is decided two ways:
//!
//! - **On a face with more than two crossings, its partner, fixed
//!   before the sweep** ([`fixed_partners`]). A planar face's crossings
//!   are taken in order along the face's own section line
//!   ([`super::order::sort_along_line`]), each taking the first
//!   unpaired one before it of opposite sense: the sweep's global order
//!   is monotone along that line only for exact points, and computed
//!   crossings on a line parallel to the order's `v` axis come out in
//!   rounding order (`super::order`'s module docs). A curved face's
//!   crossings lie on a conic, which no lexicographic order follows:
//!   they are paired along the conic, each entry into the face with
//!   the exit that ends the arc inside it ([`conic_pairs`]), or, where
//!   the conic is a pair of rulings, along each ruling
//!   ([`ruling_pairs`]). The partner of such a half is consumed only by
//!   it, and it consumes only its partner.
//! - **Elsewhere, the book's rule**: the first registered half in the
//!   *same face* (at the time of the scan) with the *opposite* up/down
//!   sense, among the halves with no fixed partner.
//!
//! # What this lane adds to the core's `cut`
//!
//! When [`ChordJoiner::cut_core`] reports the polygon COMPLETE, the
//! 2-loop null face comes back with its roles unresolved. This lane
//! resolves them by membership of the null edges' above-end vertex set,
//! and reads each loop's **tree** from topology alone ([`Tree`]: the
//! edges it runs along both ways, and their slit on the other loop). A
//! polygon one loop of which is all tree is a **slit trace**
//! ([`SectionKind::Slit`]; the finish kills that loop whole and nests
//! the other as a zero-area ring). Every other polygon it certifies
//! definitely of positive area (**`SplitJoinRead::SectionArea`**, margin 2·A/P)
//! — a zero-area section polygon is refused typed,
//! [`JoinError::DegenerateSection`] — then kills its trees, the
//! zero-width spurs over each of which the other loop runs as a slit
//! (`Sweep::strip_spurs`), so the finish and the section query read one
//! loop. Last, it writes the F9 record.

use geom_core::NonzeroSign;
use geom_core::UnitVec3;
use geom_core::{Band, Decide, Margin, Point3, Sign};
use slotmap::SecondaryMap;

use super::order;
use super::{SplitPlane, SplitReduction};
use crate::body::Body;
use crate::chord_join::{
    ChordJoiner, ConicCrossingsCase, CutOutcome, Datum, FragmentRows, JoinError, JoinLane, Leave,
    SectionCase, SectionConic, SectionCtx, SegmentEdge, WallSection, corrupt_edge, corrupt_face,
    corrupt_he, corrupt_loop, he_face, wall_section,
};
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopBoundary, LoopKey, VertexKey};
use crate::live::NoArea;
use crate::null::{CurveGeom, NullFacePair};
use crate::unresolved::Unresolved;
use crate::validate::{decide, decide_nonzero};
use geom_core::Tol;

geom_core::decisions! {
    /// How a split pairs the ends of its section.
    pub enum SplitJoinRead {
        /// Every point of a plane face the split crosses is in the plane.
        FaceLine,
        /// Every point of that face stands clear of the plane.
        FaceLineFloor,
        /// A point known on that face stands clear of the plane.
        FaceLineClear,
        /// A crossing leaves along a ruling.
        RulingGerm,
        /// Which side of the apex a crossing is on.
        RulingSide,
        /// Which way a crossing leaves along its conic.
        ConicHeading,
        /// Two crossings are on one line.
        LineGap,
        /// The section has an area.
        SectionArea,
    }
}

/// One completed section polygon: the null face and its role loops
/// (mirrors the body's [`NullFacePair`] record; carried separately so
/// the finish step consumes explicit keys in completion order).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CompletedSection {
    /// The null face (two coincident loops).
    pub(crate) face: FaceKey,
    /// The loop through the null edges' above ends.
    pub(crate) above_loop: LoopKey,
    /// The loop through their below ends.
    pub(crate) below_loop: LoopKey,
    /// Whether the polygon bounds area or is a slit trace.
    pub(crate) kind: SectionKind,
}

/// What a completed section polygon is, read from its topology before
/// its area ([`Sweep::section_kind`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SectionKind {
    /// A polygon of positive area: both loops bound the section's region.
    /// `slit` is each loop's halves over the other's spurs
    /// ([`Sweep::strip_spurs`]), which lie inside the region.
    Area { slit: Vec<HalfEdgeKey> },
    /// The trace of a tree of edges of the operand lying in the
    /// plane, whose other side's material wraps round its every end.
    /// `strut` is the loop of the side that holds the tree, walking round
    /// it along each edge both ways, which bounds nothing on that side
    /// and dies whole; the other loop is a slit of that side's piece, two
    /// distinct edges over each of the tree's, which the finish nests as
    /// a zero-area ring of the section face that contains it.
    Slit {
        /// The loop that walks round the tree.
        strut: LoopKey,
    },
}

/// The joining sweep (module docs). Mutates `red.body` in place;
/// returns the completed section polygons in completion order, with
/// the F9 `NullFacePair::Split` records set on the body, and the
/// fragment and copy rows the core logged ([`JoinRows`]).
///
/// # Errors
///
/// [`JoinError`] — the body may be left mid-surgery on `Err`
/// (callers operate on a scratch clone; the public ops discard it).
pub(super) fn split_connect<T: Decide + crate::props::AtRestPolicy>(
    red: &mut SplitReduction<T>,
    band: Band,
    tol: Tol,
) -> Result<(Vec<CompletedSection>, JoinRows), JoinError> {
    let exact = order::exact_band().map_err(JoinError::Band)?;

    // The null edges' above ends (role resolution is key membership).
    let mut above_set: SecondaryMap<VertexKey, ()> = SecondaryMap::new();
    for r in &red.null_edges {
        above_set.insert(r.attr.above_end, ());
    }

    // Sort points: each null edge's coincident-copy position.
    let mut points = Vec::with_capacity(red.null_edges.len());
    for r in &red.null_edges {
        points.push(
            red.body
                .resolve_vertex_point(r.attr.below_end, crate::live::Proven),
        );
    }
    let sorted =
        order::sort_indices_by_point(&points, &red.plane, band, exact).map_err(|diag| {
            JoinError::OrderEscalated {
                decision: order::decision_of(&diag),
                diag,
            }
        })?;

    let partner = fixed_partners(red, &above_set, band)?;
    let mut st = Sweep {
        ends: Vec::new(),
        partner,
        joiner: ChordJoiner::new(band),
        completed: Vec::new(),
        above_set,
        plane: red.plane,
        band,
        section: SectionCtx {
            origin: red.plane.origin,
            normal: red.plane.normal,
            plane_key: None,
        },
    };

    for idx in sorted {
        let record = red.null_edges[idx];
        let edge = red
            .body
            .get_edge(record.edge)
            .ok_or_else(|| corrupt_edge(record.edge))?
            .clone();
        // Data order: the up half (starting at below_end) first — the
        // book's he1-first as data (module docs).
        let (up, down) = {
            let plus_start = red
                .body
                .get_half_edge(edge.he_plus)
                .ok_or_else(|| corrupt_he(edge.he_plus))?
                .start;
            if plus_start == record.attr.below_end {
                (edge.he_plus, edge.he_minus)
            } else {
                (edge.he_minus, edge.he_plus)
            }
        };
        let mut joined = [false, false];
        for (slot, half) in [(0, up), (1, down)] {
            if let Some(end) = st.take_neighbor(&red.body, half)? {
                // A site at a cone's apex has no outward normal there: its
                // section leaves along its germ, a ruling, which the chord
                // between the two sites runs along.
                let germ_of = |he| {
                    red.apex_germs
                        .get(he)
                        .map(|g| g.map(geom_core::Real::without_tangent))
                };
                let leave = match (germ_of(end), germ_of(half)) {
                    (None, None) => Leave {
                        at: [
                            (
                                end,
                                split_leave(&red.body, red.plane.normal, &st.above_set, end)?
                                    .map(geom_core::Real::without_tangent),
                            ),
                            (
                                half,
                                split_leave(&red.body, red.plane.normal, &st.above_set, half)?
                                    .map(geom_core::Real::without_tangent),
                            ),
                        ],
                        datum: Datum::Section,
                    },
                    (Some(g), None) => Leave {
                        at: [(end, g), (half, -g)],
                        datum: Datum::Germ,
                    },
                    (None, Some(g)) => Leave {
                        at: [(end, -g), (half, g)],
                        datum: Datum::Germ,
                    },
                    (Some(g), Some(h)) => Leave {
                        at: [(end, g), (half, h)],
                        datum: Datum::Germ,
                    },
                };
                let Sweep {
                    joiner, section, ..
                } = &mut st;
                joiner.place_pending(&mut red.body, (end, half), tol)?;
                let plan = joiner.plan(&red.body, (end, half), SegmentEdge::InPlane(section))?;
                let lane = JoinLane::Split(section);
                if let Some(curve) = joiner.segment_curve(&mut red.body, &plan, lane, leave)? {
                    joiner.join(&mut red.body, &plan, &curve, tol)?;
                }
                joined[slot] = true;
                // Retire the consumed end's edge if its other half is
                // no longer loose.
                let end_edge = he_edge(&red.body, end)?;
                let mate = red.body.mate(end).ok_or_else(|| corrupt_he(end))?;
                if !st.is_loose(mate) {
                    st.cut(&mut red.body, end_edge, tol)?;
                }
            }
        }
        if joined[0] && joined[1] {
            st.cut(&mut red.body, record.edge, tol)?;
        }
    }

    if !st.ends.is_empty() {
        return Err(JoinError::UnpairedLooseEnds {
            count: st.ends.len(),
        });
    }
    st.joiner.finish(&red.body)?;
    let rows = JoinRows {
        fragments: st.joiner.take_fragments(),
        absorbed: st.joiner.take_absorbed(),
        copies: st.joiner.take_copies(),
        chords: st.joiner.take_chords(),
    };
    Ok((st.completed, rows))
}

/// **What the split's join logged of what it minted**: each face its
/// chords divided off another, each such face it killed again, each
/// section chord with the face it divided, and each chord it minted as a copy of an
/// edge lying in the plane ([`ChordJoiner`]'s rows).
pub(in crate::splitting) struct JoinRows {
    /// `(new face, divided-from face)`, in mint order.
    pub(in crate::splitting) fragments: FragmentRows,
    /// `(killed face, face holding its region)`: each fragment the join
    /// unmade again.
    pub(in crate::splitting) absorbed: crate::lineage::Substitutions<FaceKey>,
    /// `(copy, edge it copies)`, in mint order.
    pub(in crate::splitting) copies: crate::lineage::EdgeCopies,
    /// `(section chord, face it divided)` for every other chord, in mint
    /// order.
    pub(in crate::splitting) chords: crate::lineage::SectionChords,
}

/// The edge of a half-edge.
fn he_edge<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> Result<EdgeKey, JoinError> {
    Ok(body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?.edge)
}

/// The fixed partners of the null-edge halves on faces with more than
/// two crossings (module docs), both ways round. A planar face's are
/// paired along its section line ([`line_pairs`]). A curved face's are
/// paired by what the C5 table makes of the plane against its wall
/// ([`wall_section`]): along a section conic ([`conic_pairs`]), or along
/// each of two rulings ([`ruling_pairs`]); a tangent ruling pairs
/// nothing here and keeps the book's rule.
///
/// A face's halves are taken in insertion order (null-edge record
/// order, up half first — the half starting at `below_end`, the order
/// the sweep offers them in), each at its start vertex's point.
///
/// The partners are fixed on the faces the sweep starts with. A chord
/// minted earlier in the sweep can divide a face so that two partners
/// end up in different faces; `Sweep::take_neighbor` re-checks the
/// pair's face at use and, where they parted, returns both halves to
/// the book's rule.
///
/// # Errors
///
/// [`wall_section`]'s, and [`line_pairs`]', [`conic_pairs`]' and
/// [`ruling_pairs`]', each naming the face.
///
/// # Panics
///
/// Where a face's surface does not resolve: the reduction's body is
/// mid-operation, where a face's surface is a link
/// ([`crate::live::OPERATORS_KEEP_LINKS`]), and a torn one is not
/// curved.
fn fixed_partners<T: geom_brep::ScalarLanes>(
    red: &SplitReduction<T>,
    above_set: &SecondaryMap<VertexKey, ()>,
    band: Band,
) -> Result<SecondaryMap<HalfEdgeKey, HalfEdgeKey>, JoinError> {
    let body = &red.body;
    let mut faces: Vec<(FaceKey, Vec<HalfEdgeKey>)> = Vec::new();
    for r in &red.null_edges {
        let edge = body.get_edge(r.edge).ok_or_else(|| corrupt_edge(r.edge))?;
        let plus_start = body
            .get_half_edge(edge.he_plus)
            .ok_or_else(|| corrupt_he(edge.he_plus))?
            .start;
        let up_first = if plus_start == r.attr.below_end {
            [edge.he_plus, edge.he_minus]
        } else {
            [edge.he_minus, edge.he_plus]
        };
        for half in up_first {
            let face = he_face(body, half)?;
            match faces.iter_mut().find(|(f, _)| *f == face) {
                Some((_, halves)) => halves.push(half),
                None => faces.push((face, vec![half])),
            }
        }
    }
    let mut partner = SecondaryMap::new();
    for (face, halves) in faces {
        if halves.len() <= 2 {
            continue;
        }
        let view = body.face(face).ok_or_else(|| corrupt_face(face))?;
        let wall = view.expect_described();
        let mut crossings = Vec::with_capacity(halves.len());
        for &h in &halves {
            let start = body.get_half_edge(h).ok_or_else(|| corrupt_he(h))?.start;
            let germ = red.apex_germs.get(h).copied();
            crossings.push(Crossing {
                half: h,
                point: body.resolve_vertex_point(start, crate::live::Proven),
                // The half's up/down sense, read as the sweep reads it
                // (`Sweep::is_down`).
                down: above_set.contains_key(start),
                // At a cone's apex the face has no outward normal, and the
                // section leaves along the half's germ.
                leave: match germ {
                    Some(germ) => germ,
                    None => leave_on(body, red.plane.normal, above_set, h, (wall, view.sense()))?,
                },
                germ,
            });
        }
        let pairs = match *wall {
            geom::Surface::Plane { frame, .. } => {
                let normal = frame.axis();
                line_pairs(red, face, normal, &crossings, band)?
            }
            _ => {
                let at = body
                    .get_half_edge(halves[0])
                    .ok_or_else(|| corrupt_he(halves[0]))?
                    .start;
                match wall_section(body, band, red.plane.origin, red.plane.normal, face, at)? {
                    Some(WallSection {
                        wall,
                        case: SectionCase::Conic(conic),
                    }) => conic_pairs(face, &wall, &conic, &crossings, band)?,
                    Some(WallSection {
                        case: SectionCase::Straight(rulings),
                        ..
                    }) => ruling_pairs(face, &rulings, &crossings, band)?,
                    Some(WallSection {
                        case: SectionCase::Loops { .. },
                        ..
                    }) => {
                        return Err(JoinError::SectionInvariant {
                            face,
                            what: "a split reached a torus face, which its reduce refuses",
                        });
                    }
                    Some(WallSection {
                        case: SectionCase::Tangent(_),
                        ..
                    })
                    | None => Vec::new(),
                }
            }
        };
        for (a, b) in pairs {
            partner.insert(a, b);
            partner.insert(b, a);
        }
    }
    Ok(partner)
}

/// The direction the section leaves a null-edge half's site in, into
/// the half's face: `n_plane × n_out` at a down half, where the face's
/// boundary runs down through the plane and the section enters the
/// face, and its reverse at an up half, where the section leaves it
/// ([`conic_pairs`]' walk). `n_out` is the face's outward normal at the
/// site, read off its carrier ([`geom_brep::implicit_outward_normal`]):
/// a crossing lies on the face's boundary, so on its carrier. Its length
/// is the sine between the plane and the carrier there.
///
/// One reading for both of its consumers, the pairing of a curved
/// face's crossings and the chord a join mints between two of them
/// ([`crate::chord_join::Leave`]), so the chord takes the arc the
/// pairing walked.
///
/// The face's surface is a link, mid-operation
/// ([`crate::live::OPERATORS_KEEP_LINKS`]), and its miss panics.
fn split_leave<T: Decide>(
    body: &Body<T>,
    plane_normal: geom_core::UnitVec3<T>,
    above_set: &SecondaryMap<VertexKey, ()>,
    half: HalfEdgeKey,
) -> Result<geom_core::Vec3<T>, JoinError> {
    let face = he_face(body, half)?;
    let view = body.face(face).ok_or_else(|| corrupt_face(face))?;
    let wall = view.expect_described();
    leave_on(body, plane_normal, above_set, half, (wall, view.sense()))
}

/// [`split_leave`] past its face's lookup: `wall` and `sense` are the
/// face's.
fn leave_on<T: Decide>(
    body: &Body<T>,
    plane_normal: geom_core::UnitVec3<T>,
    above_set: &SecondaryMap<VertexKey, ()>,
    half: HalfEdgeKey,
    (wall, sense): (&geom::Surface<T>, geom_brep::FaceSense),
) -> Result<geom_core::Vec3<T>, JoinError> {
    let start = body
        .get_half_edge(half)
        .ok_or_else(|| corrupt_he(half))?
        .start;
    let out = geom_brep::implicit_outward_normal(
        wall,
        sense,
        body.resolve_vertex_point(start, crate::live::Proven),
    );
    // A wall with no normal at the site (a cone's apex, where the half
    // carries its germ instead) has no direction to leave it in.
    let n = out.vec();
    if n.x.is_poison() || n.y.is_poison() || n.z.is_poison() {
        return Err(JoinError::SectionInvariant {
            face: he_face(body, half)?,
            what: "a null-edge half at a point where its wall has no normal carries no germ",
        });
    }
    let heading = plane_normal.get().cross(out.vec());
    Ok(if above_set.contains_key(start) {
        heading
    } else {
        -heading
    })
}

/// One null-edge half on a face, as the pairing reads it.
struct Crossing<T: Decide> {
    half: HalfEdgeKey,
    point: Point3<T>,
    /// Starts at an above end (`Sweep::is_down`).
    down: bool,
    /// The section's direction into the face there ([`split_leave`]).
    leave: geom_core::Vec3<T>,
    /// Where the half sits at its face's cone apex, the section ruling
    /// it leaves the apex along
    /// ([`SplitReduction::apex_germs`](super::SplitReduction)).
    germ: Option<geom_core::Vec3<T>>,
}

/// The farthest a face's crossings stand from `from`: a read of the
/// points they consume.
fn crossing_reach<T: Decide>(crossings: &[Crossing<T>], from: Point3<T>) -> geom_core::Lever<T> {
    crossings
        .iter()
        .fold(geom_brep::ExtentBall::point(from).lever(), |far, c| {
            far.max(geom_brep::ExtentBall::point(c.point).lever_from(from))
        })
}

/// A planar face's crossings paired along its section line, the face
/// read against the split plane over its region
/// ([`crate::face_reach::face_region`]) by the claims
/// (`geom_brep::claim`):
///
/// - **every point of it within the band of the plane** (the All door,
///   `SplitJoinRead::FaceLine` its far row): the crossings are the
///   plane's contact with the face rather than a section line, and keep
///   the book's rule, their pairing the sweep order's;
/// - **a point known on it past the band** (the Some door): the face
///   crosses the plane along a line, and its crossings are keyed by their
///   along-line coordinate `(p − origin)·d̂`, `d = n_face × n_plane`
///   ([`face_line`]), ordered by [`super::order::sort_along_line`], each
///   taking the first unpaired one before it of opposite sense. A
///   crossing left unpaired on its line keeps the book's rule;
/// - neither: in band, and refused.
///
/// # Errors
///
/// [`JoinError::Escalated`] naming the face, where it is in band or the
/// order of two of its crossings along its line is undecided;
/// [`JoinError::SectionInvariant`] where the face has no region, or is
/// read clear with a normal parallel to the plane's.
fn line_pairs<T: geom_brep::ScalarLanes>(
    red: &SplitReduction<T>,
    face: FaceKey,
    normal: geom_core::Vec3<T>,
    crossings: &[Crossing<T>],
    band: Band,
) -> Result<Vec<(HalfEdgeKey, HalfEdgeKey)>, JoinError> {
    let region = crate::face_reach::face_region(&red.body, face, band).map_err(|_| {
        JoinError::SectionInvariant {
            face,
            what: "a plane face the split crosses has no region",
        }
    })?;
    let against = red.plane.surface();
    match geom_brep::claim::all_points_as(
        &region,
        &against,
        [SplitJoinRead::FaceLine, SplitJoinRead::FaceLineFloor],
        band,
    ) {
        Ok(geom_brep::claim::All::Zero(_)) => return Ok(Vec::new()),
        Ok(geom_brep::claim::All::Nonzero(_)) => {}
        Err(geom_brep::claim::AllRefused::InBand(diag)) => {
            let clear = region.known().iter().find_map(|&point| {
                geom_brep::claim::some_point_as(
                    &region,
                    point,
                    &against,
                    SplitJoinRead::FaceLineClear,
                    band,
                )
                .ok()
            });
            if clear.is_none() {
                return Err(JoinError::Escalated { face, diag });
            }
        }
        Err(
            geom_brep::claim::AllRefused::MissInBand(_) | geom_brep::claim::AllRefused::Disjoint(_),
        ) => {
            unreachable!("all_points_as reads the cover's own range alone, with no tilt to miss it")
        }
        Err(geom_brep::claim::AllRefused::NoRegion | geom_brep::claim::AllRefused::NoBound) => {
            unreachable!(
                "a face's region holds its cover, and a plane's stand-off has a range over any \
                 cover"
            )
        }
    }
    let d = face_line(normal, red.plane.normal.get());
    if ![d.x, d.y, d.z]
        .into_iter()
        .any(geom_core::structure_nonzero)
    {
        return Err(JoinError::SectionInvariant {
            face,
            what: "a plane face read clear of the split plane has a normal parallel to its",
        });
    }
    let along: Vec<&Crossing<T>> = crossings.iter().collect();
    let line = geom::Line {
        origin: red.plane.origin,
        dir: UnitVec3::squared(d),
    };
    Ok(pair_along_line(face, &along, line, band)?.0)
}

/// **The direction of a plane face's line in the split plane**,
/// `a × b` for the face's normal `a` and the plane's `b`, each component
/// a difference of two products read to its own digits
/// ([`geom_core::Real::difference_dot`]: at a value scalar an error-free
/// transformation, each product exact and their sum compensated). The
/// plain products of two nearly parallel unit normals cancel to `|d|`,
/// turning `d̂` by about `u/|d|`, and a crossing standing up to `ε/|d|`
/// across the line would move its key along it by that turn times its
/// offset: past the band, for `|d|` below about `√(4u/K)`, where no
/// gap between two crossings decided apart is safe from it.
fn face_line<T: geom_core::Real>(
    a: geom_core::Vec3<T>,
    b: geom_core::Vec3<T>,
) -> geom_core::Vec3<T> {
    let z = T::zero();
    let difference = |p: T, q: T, r: T, s: T| T::difference_dot([p, z, z], [z, r, z], [q, s, z]);
    geom_core::Vec3::new(
        difference(a.y, b.z, a.z, b.y),
        difference(a.z, b.x, a.x, b.z),
        difference(a.x, b.y, a.y, b.x),
    )
}

/// Crossings on one line (its `dir` unit), paired along it: keyed by
/// their parameters on it, ordered by
/// [`super::order::sort_along_line`], each taking the first unpaired
/// one before it of opposite sense. Returns the pairs and the number
/// of crossings left unpaired.
///
/// # Errors
///
/// [`JoinError::Escalated`] naming the face, where the order of
/// two crossings along the line is undecided.
fn pair_along_line<T: Decide>(
    face: FaceKey,
    crossings: &[&Crossing<T>],
    line: geom::Line<T>,
    band: Band,
) -> Result<(Vec<(HalfEdgeKey, HalfEdgeKey)>, usize), JoinError> {
    let keys: Vec<T> = crossings.iter().map(|c| line.height(c.point)).collect();
    let order = super::order::sort_along_line(&keys, band)
        .map_err(|diag| JoinError::Escalated { face, diag })?;
    let mut pairs = Vec::new();
    let mut loose: Vec<&Crossing<T>> = Vec::new();
    for i in order {
        let c = crossings[i];
        match loose.iter().position(|e| e.down != c.down) {
            Some(j) => pairs.push((loose.remove(j).half, c.half)),
            None => loose.push(c),
        }
    }
    Ok((pairs, loose.len()))
}

/// A curved face's crossings paired where the plane meets its wall
/// along two rulings (a cylinder's parallel pair, a cone's pair through
/// the apex): each crossing goes to the ruling it lies on, by
/// **`SplitJoinRead::RulingSide`** (its distance from the other ruling
/// less its distance from this one, m), and each ruling's crossings
/// are paired along it ([`pair_along_line`]). An arc of the section
/// inside the face runs along one ruling, so no pair spans the two; the
/// sweep's lexicographic order interleaves two rulings' crossings
/// wherever the rulings are not parallel to its `v` axis. A crossing
/// left unpaired on its ruling refuses rather than falling to the
/// book's rule, which could pair it across to the other ruling.
///
/// **At a cone's apex** both rulings pass through the crossing, so its
/// position names neither: it goes to the ruling its section leaves the
/// apex along, its germ (**`SplitJoinRead::RulingGerm`**: the germ's sine
/// from the other ruling less its sine from this one, levered at the
/// face's farthest crossing from the apex). The germ was read off the
/// same section table at the reduction (`insert`).
///
/// **Unpinned**: no shipped fixture reaches either refusal. A side is
/// undecided where a crossing lies as near one ruling as the other; a
/// ruling with a crossing left over is a face whose sections along it
/// do not alternate in and out.
///
/// # Errors
///
/// [`JoinError::Escalated`] naming the face, where a crossing
/// lies as near one ruling as the other, or where [`pair_along_line`]
/// escalates; [`JoinError::SectionCrossings`] with
/// [`ConicCrossingsCase::NotAlternating`] where a ruling's crossings do
/// not pair off; [`JoinError::SectionInvariant`] where the
/// section's carrier is not a line.
fn ruling_pairs<T: Decide>(
    face: FaceKey,
    rulings: &[geom::Curve3<T>; 2],
    crossings: &[Crossing<T>],
    band: Band,
) -> Result<Vec<(HalfEdgeKey, HalfEdgeKey)>, JoinError> {
    // Each ruling runs along the cylinder's stored axis
    // (`PlaneCylinderSection::ParallelLines`, nonzero at rest by tier 3's
    // check 1) or a ruling of the cone's squared frame
    // (`PlaneConeSection::ApexLinePair`, never the zero vector), so its
    // direction normalizes with no decision.
    let mut lines = Vec::with_capacity(2);
    for ruling in rulings {
        let Some(geom::Line { origin, dir }) = ruling.as_line() else {
            return Err(JoinError::SectionInvariant {
                face,
                what: "a ruling section carried a non-line",
            });
        };
        lines.push(geom::Line {
            origin,
            dir: UnitVec3::squared(dir.get()),
        });
    }
    let off = |p: Point3<T>, line: geom::Line<T>| line.distance(p);
    let mut on: [Vec<&Crossing<T>>; 2] = [Vec::new(), Vec::new()];
    for c in crossings {
        let reading = match c.germ {
            // At the apex both rulings pass through the crossing: it lies
            // on the ruling its section leaves along, its germ's sine from
            // each levered at the face's farthest crossing from it.
            Some(germ) => decide_nonzero(
                SplitJoinRead::RulingGerm,
                Margin::levered(
                    germ.cross(lines[1].dir.get()).norm() - germ.cross(lines[0].dir.get()).norm(),
                    crossing_reach(crossings, c.point),
                ),
                band,
            ),
            None => decide_nonzero(
                SplitJoinRead::RulingSide,
                Margin::of(off(c.point, lines[1]) - off(c.point, lines[0])),
                band,
            ),
        };
        match reading.map_err(|diag| JoinError::Escalated {
            face,
            diag: diag.erased(),
        })? {
            NonzeroSign::Positive => on[0].push(c),
            NonzeroSign::Negative => on[1].push(c),
        }
    }
    let mut pairs = Vec::new();
    for (side, &line) in on.iter().zip(&lines) {
        let (along, loose) = pair_along_line(face, side, line, band)?;
        if loose > 0 {
            return Err(JoinError::SectionCrossings {
                face,
                case: ConicCrossingsCase::NotAlternating,
                band,
            });
        }
        pairs.extend(along);
    }
    Ok(pairs)
}

/// A curved face's crossings paired along its section conic.
///
/// Walk the conic in the direction `h = n_plane × n_out` (the face's
/// outward normal at the crossing). The face lies to the left of its
/// boundary's direction `b` about `n_out`, so the walk enters the face
/// where `h·(n_out × b) > 0`, and that is `−(n_plane·b)`: it enters
/// exactly where the boundary runs down through the plane — at a down
/// half — and leaves at an up half. So, in walk order, each down
/// crossing is paired with the next crossing, the end of the arc that
/// lies in the face. The book's rule, pairing by the sweep's
/// lexicographic order, can instead pair across an arc OUTSIDE the
/// face: both ends of an exit-then-entry arc are of opposite sense too.
///
/// **The heading** is read at every crossing, as the sign of
/// `h·Ĉ′(θ)` against the conic's unit tangent in its eccentric anomaly
/// (**`SplitJoinRead::ConicHeading`**: a sine, levered by the wall's
/// radius — [`geom_brep::curvature_lever_arm`], the chart's own length
/// scale — so the margin is how far the section runs from tangent to
/// the wall there; on a sphere it is the section circle's radius). On
/// the conics that reach here (a tilted ellipse or a rim circle on a
/// cylinder, a polar circle on a sphere, an ellipse or an axis-normal
/// circle on a cone) `h` vanishes nowhere, so one
/// sign holds all round; opposite definite signs are a broken
/// invariant. The outward normal is the wall's gradient at the
/// crossing ([`geom_brep::implicit_outward_normal`]): a crossing lies
/// on the face's boundary, so on its wall.
///
/// **The order** is along the walk coordinate `w = ±θ`, by
/// [`super::order::sort_along`] with the gap between two crossings read
/// as `Δw·|C′(w_mid)|` — the arc between them at the conic's speed
/// halfway, which is the arc length to second order in `Δw`. A verdict
/// is close only where that gap is a few band widths, so `Δw` is a few
/// band widths over the minor semi-axis and the reading's error is far
/// inside the band; a larger `Δw` is decided apart either way, since the
/// speed is at least the minor semi-axis. Neither reading understates
/// the arc the way a fixed semi-axis would near the other vertex.
///
/// **The cycle.** `θ` is read in `(−π, π]`, so the sorted order starts
/// at the conic's branch cut. A run of coincident crossings straddling
/// it would be split across both ends: where the gap across the cut
/// reads Zero, the cut moves to the first gap that does not, those
/// crossings' `w` take a period, and the runs are regrouped. The pairing
/// reads the order cyclically, so where the cycle starts changes no
/// pair.
///
/// **The touches.** A run of crossings at one point is where the section
/// touches the face's boundary, and [`touch_order`] orders it by the
/// alternation round it. The hole-rim and bore-rim tangent splits
/// reach it from inside (`a_split_through_a_wrap_edges_vertex.rs`,
/// `split_across_a_revolve_seam.rs`).
///
/// **Unpinned**: no shipped fixture reaches [`ConicCrossingsCase::Grazing`]
/// or [`ConicCrossingsCase::NotAlternating`]; both are typed and read
/// here only. The same heading read Zero at a chord's start is the
/// chord's own refusal, [`JoinError::SectionDepartureGrazes`],
/// which a needle cone cut near its apex reaches.
///
/// # Errors
///
/// [`JoinError::Escalated`] naming the face, where a heading or a
/// gap is undecided; [`JoinError::SectionCrossings`] where a
/// heading is in the band ([`ConicCrossingsCase::Grazing`]) or the
/// senses do not alternate in walk order
/// ([`ConicCrossingsCase::NotAlternating`]).
fn conic_pairs<T: Decide>(
    face: FaceKey,
    wall: &geom::Surface<T>,
    conic: &SectionConic<T>,
    crossings: &[Crossing<T>],
    band: Band,
) -> Result<Vec<(HalfEdgeKey, HalfEdgeKey)>, JoinError> {
    let refuse = |case| JoinError::SectionCrossings { face, case, band };
    let escalate = |diag| JoinError::Escalated { face, diag };
    let mut heading = None;
    let mut walk = Vec::with_capacity(crossings.len());
    for c in crossings {
        let theta = conic.param(c.point);
        let tangent = conic.tangent(theta);
        let h = if c.down { c.leave } else { -c.leave };
        let sine = h.dot(tangent) / tangent.norm();
        let arm = geom_brep::curvature_lever_arm(wall, c.point);
        let sign = match decide(
            SplitJoinRead::ConicHeading,
            Margin::levered(sine, arm),
            band,
        ) {
            Ok(Sign::Zero) => return Err(refuse(ConicCrossingsCase::Grazing)),
            Ok(sign) => sign,
            Err(diag) => return Err(escalate(diag.erased())),
        };
        if *heading.get_or_insert(sign) != sign {
            return Err(JoinError::SectionInvariant {
                face,
                what: "crossings of one curved face read opposite headings along a section \
                       conic the face meets transversally all round",
            });
        }
        walk.push(theta);
    }
    if heading == Some(Sign::Negative) {
        for w in &mut walk {
            *w = T::zero() - *w;
        }
    }
    // How far crossing `a` lies past `b` along the walk (fn docs). The
    // conic's speed is even and 2π-periodic in `θ`, so it reads the
    // same at `w` as at the `θ` it came from.
    let gap = |w: &[T], a: usize, b: usize| {
        (w[a] - w[b]) * conic.tangent(geom::mid_param(w[a], w[b])).norm()
    };
    let n = crossings.len();
    let runs = super::order::sort_along_runs(n, |a, b| gap(&walk, a, b), band).map_err(escalate)?;
    let order = runs.concat();
    let (lo, hi) = (order[0], order[n - 1]);
    let mut across = walk.clone();
    across[lo] = across[lo] + conic.period().length();
    let runs = if decide(
        SplitJoinRead::LineGap,
        Margin::of(gap(&across, lo, hi)),
        band,
    )
    .map_err(|e| escalate(e.erased()))?
        == Sign::Zero
    {
        // WHICH, not a search a later gap may answer past
        // ([`geom_core::ladder::Answering::First`]'s rule, several rungs may answer): the cut
        // `k` rotates the walk, and the pairing below reads which crossings it put past the
        // seam, so a gap in band ahead of a later one decided apart may be the true cut, and
        // its escalation refuses.
        let mut cut = None;
        for k in 1..n {
            let step = gap(&walk, order[k], order[k - 1]);
            // question-mark: which — the first cut rotates the pairing (PR 6553's place_off ruling;
            // the comment above the loop says so).
            if decide(SplitJoinRead::LineGap, Margin::of(step), band)
                .map_err(|e| escalate(e.erased()))?
                != Sign::Zero
            {
                cut = Some(k);
                break;
            }
        }
        // Every crossing of the face at one point: nothing alternates.
        let Some(k) = cut else {
            return Err(refuse(ConicCrossingsCase::NotAlternating));
        };
        for &i in &order[..k] {
            walk[i] = walk[i] + conic.period().length();
        }
        let mut cycled = order;
        cycled.rotate_left(k);
        super::order::coincident_runs(cycled, |a, b| gap(&walk, a, b), band).map_err(escalate)?
    } else {
        runs
    };
    let order = touch_order(&runs, |i| crossings[i].down);
    let down = |k: usize| crossings[order[k % n]].down;
    if (0..n).any(|k| down(k) == down(k + 1)) {
        return Err(refuse(ConicCrossingsCase::NotAlternating));
    }
    let entry = usize::from(!down(0));
    Ok((0..n / 2)
        .map(|m| {
            let k = entry + 2 * m;
            (
                crossings[order[k % n]].half,
                crossings[order[(k + 1) % n]].half,
            )
        })
        .collect())
}

/// [`conic_pairs`] over bare sites, each its point, whether it starts at
/// an above end, and the section's direction into the face there; the
/// pairs come back as site indices.
#[cfg(test)]
pub(crate) fn conic_pairs_of_sites<T: Decide>(
    wall: &geom::Surface<T>,
    conic: &SectionConic<T>,
    sites: &[(Point3<T>, bool, geom_core::Vec3<T>)],
    band: Band,
) -> Result<Vec<(usize, usize)>, JoinError> {
    let mut halves = slotmap::SlotMap::<HalfEdgeKey, usize>::with_key();
    let crossings: Vec<_> = sites
        .iter()
        .enumerate()
        .map(|(i, &(point, down, leave))| Crossing {
            half: halves.insert(i),
            point,
            down,
            leave,
            germ: None,
        })
        .collect();
    let pairs = conic_pairs(FaceKey::default(), wall, conic, &crossings, band)?;
    Ok(pairs
        .into_iter()
        .map(|(a, b)| (halves[a], halves[b]))
        .collect())
}

/// A cycle of crossings along a section, from its `runs` at one point
/// each, with each run of two or more put in the order its context
/// fixes. A run is where the section touches the face's boundary: from
/// inside, the arc arriving ends before the one leaving begins (exits
/// first); from outside, the section enters the face and leaves it
/// there, an arc of no length (entries first). Entries and exits
/// alternate round the section, so the sense of the crossing before a
/// run says which it is. The cycle is read from a run of one crossing;
/// where there is none, every crossing a touch, each run is read as a
/// touch from inside, the one of the two that leaves the face an arc of
/// the section. A run that cannot alternate keeps its order, for the
/// caller's alternation check to refuse.
fn touch_order(runs: &[Vec<usize>], down: impl Fn(usize) -> bool) -> Vec<usize> {
    let Some(lone) = runs.iter().position(|run| run.len() == 1) else {
        return runs
            .iter()
            .flat_map(|run| {
                let mut run = run.clone();
                run.sort_by_key(|&i| down(i));
                run
            })
            .collect();
    };
    let mut prev = runs[lone][0];
    let mut order = vec![prev];
    for k in 1..runs.len() {
        let mut run = runs[(lone + k) % runs.len()].clone();
        while !run.is_empty() {
            let j = run.iter().position(|&i| down(i) != down(prev)).unwrap_or(0);
            prev = run.remove(j);
            order.push(prev);
        }
    }
    order
}

/// The sweep state.
struct Sweep<T: Decide> {
    /// Loose ends, in registration order (growable — no `ends[30]`).
    ends: Vec<HalfEdgeKey>,
    /// Fixed partners of the halves on faces crossed more than twice
    /// ([`fixed_partners`]).
    partner: SecondaryMap<HalfEdgeKey, HalfEdgeKey>,
    /// The shared chord-join core.
    joiner: ChordJoiner,
    /// Completed polygons, in completion order.
    completed: Vec<CompletedSection>,
    /// The null edges' above ends (role membership).
    above_set: SecondaryMap<VertexKey, ()>,
    /// The split plane (section-area certification).
    plane: SplitPlane<T>,
    /// The run band.
    band: Band,
    /// The section-geometry context (M5 PR 5: the conic chord lane).
    section: SectionCtx<T>,
}

impl<T: Decide> Sweep<T> {
    /// Is `he` currently a loose end?
    fn is_loose(&self, he: HalfEdgeKey) -> bool {
        self.ends.contains(&he)
    }

    /// The up/down sense of a null-edge half — data from the vertex
    /// key (`start ∈ above_set` ⇒ down half).
    fn is_down<B: Decide>(&self, body: &Body<B>, he: HalfEdgeKey) -> Result<bool, JoinError> {
        let start = body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?.start;
        Ok(self.above_set.contains_key(start))
    }

    /// `canjoin`: consume and return `half`'s loose partner — its fixed
    /// one, or by the book's rule a loose end with no fixed partner in
    /// the same face with the opposite sense (module docs) — or register
    /// `half` as a new loose end and return `None`.
    fn take_neighbor(
        &mut self,
        body: &Body<T>,
        half: HalfEdgeKey,
    ) -> Result<Option<HalfEdgeKey>, JoinError> {
        let face = he_face(body, half)?;
        if let Some(&mate) = self.partner.get(half) {
            match self.ends.iter().position(|&e| e == mate) {
                // The partner waits in this half's face: the line's pair.
                Some(i) if he_face(body, mate)? == face => {
                    self.ends.remove(i);
                    return Ok(Some(mate));
                }
                // An earlier chord divided the face between them (the
                // fixed pairing is of the faces the sweep started with):
                // both return to the book's rule below.
                Some(_) => {
                    self.partner.remove(half);
                    self.partner.remove(mate);
                }
                None => {
                    self.ends.push(half);
                    return Ok(None);
                }
            }
        }
        let down = self.is_down(body, half)?;
        for i in 0..self.ends.len() {
            let end = self.ends[i];
            if !self.partner.contains_key(end)
                && he_face(body, end)? == face
                && self.is_down(body, end)? != down
            {
                self.ends.remove(i);
                return Ok(Some(end));
            }
        }
        self.ends.push(half);
        Ok(None)
    }
}

impl<T: Decide> Sweep<T> {
    /// `cut` with the split lane's role resolution, area certification,
    /// and F9 record-keeping layered on the shared core.
    fn cut(&mut self, body: &mut Body<T>, edge: EdgeKey, tol: Tol) -> Result<(), JoinError> {
        match self.joiner.cut_core(body, edge, tol)? {
            CutOutcome::Merged => Ok(()),
            CutOutcome::Completed { face, ring } => {
                let outer_loop = body.get_face(face).ok_or_else(|| corrupt_face(face))?.outer;
                let (above_loop, below_loop) = self.resolve_roles(body, face, outer_loop, ring)?;
                let kind = match self.section_kind(body, face, above_loop, below_loop)? {
                    Shape::Slit { strut } => SectionKind::Slit { strut },
                    Shape::Area { above, below } => {
                        self.certify_section_area(body, face, below_loop)?;
                        self.strip_spurs(body, face, [(above, above_loop), (below, below_loop)])?
                    }
                };
                body.set_null_face_pair(
                    face,
                    NullFacePair::Split {
                        above_loop,
                        below_loop,
                    },
                )?;
                self.completed.push(CompletedSection {
                    face,
                    above_loop,
                    below_loop,
                    kind,
                });
                Ok(())
            }
        }
    }

    /// Resolve which of the null face's two loops is the above loop —
    /// by membership of the minted-copy vertex set, uniform across the
    /// loop (mixed ⇒ typed kernel-bug error).
    fn resolve_roles(
        &self,
        body: &Body<T>,
        face: FaceKey,
        outer: LoopKey,
        ring: LoopKey,
    ) -> Result<(LoopKey, LoopKey), JoinError> {
        let classify = |l: LoopKey| -> Result<bool, JoinError> {
            let starts = loop_starts(body, l)?;
            let above = starts
                .iter()
                .filter(|v| self.above_set.contains_key(**v))
                .count();
            if above == starts.len() {
                Ok(true)
            } else if above == 0 {
                Ok(false)
            } else {
                Err(JoinError::SectionLoopMixed { face })
            }
        };
        match (classify(outer)?, classify(ring)?) {
            (true, false) => Ok((outer, ring)),
            (false, true) => Ok((ring, outer)),
            _ => Err(JoinError::SectionLoopMixed { face }),
        }
    }

    /// **What a completed polygon is, read from its topology alone**:
    /// each loop's tree ([`Tree`]). Where one loop's tree is the whole
    /// loop and the other's is not, the polygon is a slit trace, and the
    /// other loop must be its slit, run over each of the tree's edges
    /// twice and nothing else. Every other polygon is an area polygon,
    /// certified next ([`Self::certify_section_area`]), whose trees are
    /// spurs ([`Self::strip_spurs`]).
    ///
    /// # Errors
    ///
    /// Corruption on a torn loop; [`Tree::slit`]'s refusal.
    ///
    /// # Panics
    ///
    /// Where the other loop runs over more than the tree's slit, which the
    /// two coincident loops of one trace cannot.
    fn section_kind(
        &self,
        body: &Body<T>,
        face: FaceKey,
        above_loop: LoopKey,
        below_loop: LoopKey,
    ) -> Result<Shape, JoinError> {
        let (above, below) = (Tree::of(body, above_loop)?, Tree::of(body, below_loop)?);
        let (strut, tree, slit_loop) = match (above.whole, below.whole) {
            (true, false) => (above_loop, above, below_loop),
            (false, true) => (below_loop, below, above_loop),
            _ => return Ok(Shape::Area { above, below }),
        };
        let slit = tree.slit(body, face, slit_loop, self.joiner.copies())?;
        let cycle = loop_halves(body, slit_loop)?;
        if 2 * slit.len() != cycle.len() {
            unreachable!(
                "section polygon {face:?}: loop {strut:?} walks round the tree {:?}, and its \
                 coincident loop {slit_loop:?} runs along {cycle:?}, more than the tree's slit \
                 {slit:?}: the two loops of one trace trace one tree",
                tree.edges
            );
        }
        Ok(Shape::Slit { strut })
    }

    /// Certify the completed polygon's area definitely positive
    /// (margin 2·|A|/P — mean width in meters, profile's
    /// `profile::Gate::LoopOrientation` lever-arm story); Zero ⇒ a degenerate
    /// section, refused typed.
    ///
    /// **Conic boundary edges (M5 PR 5)**: the vertex shoelace below is
    /// exact for straight chords and stays BIT-IDENTICAL for all-planar
    /// sections; each circle/ellipse section edge then adds the segment
    /// between it and its chord, `s_a·s_b·(axis·n̂)·(Δt − sin Δt)`
    /// (`geom_brep::props::arc_segment_term`: a reading of the semi-axes
    /// and the span alone, so a centre far from the arc costs it
    /// nothing), and its
    /// perimeter contribution is raised from the chord to the
    /// conservative arc-length bound `s_a·|Δt|` (a larger perimeter
    /// only shrinks the mean-width margin — refuses more, never less).
    /// A spiric or spline section edge has no such term here, and its
    /// chord is not its area: it refuses
    /// ([`JoinError::RunEdgeCarrierUnsupported`]).
    ///
    /// The join's body is mid-operation, and an edge's curve is a link
    /// there ([`crate::live::OPERATORS_KEEP_LINKS`]): a torn one panics,
    /// where a null edge is read as its chord. What the loop is
    /// [`Body::area_cycle`] says: a point loop bounds no area, and one
    /// that holds a lone site's self-loop, which no lane has given a
    /// curve, bounds none that can be read. Both are degenerate sections.
    fn certify_section_area(
        &self,
        body: &Body<T>,
        face: FaceKey,
        below_loop: LoopKey,
    ) -> Result<(), JoinError> {
        let edges = match body.area_cycle(below_loop) {
            Ok(area) => area.cycle_loop().edges(),
            Err(NoArea::Point | NoArea::Undescribed) => {
                return Err(JoinError::DegenerateSection { face });
            }
            Err(NoArea::Torn) => return Err(corrupt_loop(below_loop)),
        };
        let points: Vec<_> = edges.iter().map(|m| m.point).collect();
        let origin = points[0];
        let mut twice_area = T::zero();
        let mut perimeter = T::zero();
        for i in 0..points.len() {
            let a = points[i] - origin;
            let b = points[(i + 1) % points.len()] - origin;
            twice_area = twice_area + a.cross(b).dot(self.plane.normal.get());
            perimeter = perimeter + (b - a).norm();
        }
        // The conic excess pass (adds nothing for all-planar loops).
        for (i, m) in edges.iter().enumerate() {
            // A null edge is its chord: the shoelace has it whole.
            let CurveGeom::Certified(curve) = m.edge.curve() else {
                continue;
            };
            let conic: &dyn geom::Conic<T> = match curve.carrier() {
                // A chord: the shoelace is exact.
                geom::Curve3::Line(_) => continue,
                geom::Curve3::Circle(c) => c,
                geom::Curve3::Ellipse(e) => e,
                geom::Curve3::Spiric { .. }
                | geom::Curve3::Nurbs(_)
                | geom::Curve3::Periodic(_) => {
                    return Err(JoinError::RunEdgeCarrierUnsupported {
                        face,
                        edge: body
                            .split_root(m.half.edge, |_| false)
                            .map_err(|_| corrupt_edge(m.half.edge))?,
                    });
                }
            };
            let ((sa, sb), reach) = (conic.semi_axes(), conic.speed_hi());
            let (t0, t1) = curve.params();
            let span = t1 - t0;
            let forward = m.edge.record().he_plus == m.he;
            let (a_pt, b_pt) = (points[i], points[(i + 1) % points.len()]);
            let dt_signed = if forward { span } else { T::zero() - span };
            let excess = geom_brep::props::arc_segment_term(conic.axis(), sa * sb, dt_signed)
                .dot(self.plane.normal.get());
            twice_area = twice_area + excess;
            // The arc's length over-stated by its larger semi-axis
            // (`reach`), whichever is stored first.
            perimeter = perimeter + (reach * span.abs() - (b_pt - a_pt).norm());
        }
        // `twice_area` IS 2A (shoelace), so dividing by the full
        // perimeter yields the documented margin 2·|A|/P — the mean
        // width in meters — the dimensional argument stated once at
        // `Margin::over_lever`'s door, and the factor itself held as
        // a contract by this module's head docs and by
        // `docs/predicate-dimension-audit.md`'s row for this
        // predicate. `ChartRegionRead::Area` asks the same question two
        // dimensions down through the same door; the accumulators
        // stay separate, for the reasons written at that site.
        let margin = Margin::over_lever(twice_area.abs(), perimeter);
        match decide(SplitJoinRead::SectionArea, margin, self.band) {
            Ok(Sign::Positive) => Ok(()),
            Ok(_) => Err(JoinError::DegenerateSection { face }),
            Err(diag) => Err(JoinError::Escalated {
                face,
                diag: diag.erased(),
            }),
        }
    }
}

impl<T: Decide> Sweep<T> {
    /// Reads an area polygon's **slits** and kills its **struts**: the
    /// two halves of each loop's [`Tree`]. Every tree of a polygon of
    /// positive area is the trace of edges of the operand lying in the
    /// plane, and comes as a pair, one on each loop:
    ///
    /// - on the loop of the side the edges belong to, the tree itself,
    ///   walked out along each edge and back along it. That side's
    ///   material lies under the edges, so its section runs on across
    ///   them: the tree is killed, strut by strut from its free ends
    ///   ([`Body::toward_free_end`]), and every
    ///   reader of the section (the finish, [`super::plane_section`]) reads
    ///   the loop without it.
    /// - on the other side's loop, its **slit**: two distinct edges over
    ///   each of the tree's, between copies of its vertices. That side's
    ///   material lies on both sides of the edges, and its piece touches
    ///   itself along them, through distinct entities. The slit stays in
    ///   that side's section face; the section query takes it out of the
    ///   region's outline, inside which it lies (`section::drop_slits`).
    ///
    /// The edge is one rule (b) reads reflex: both its faces leave it
    /// into one side, which holds material on both sides of it, and the
    /// edge goes to the other. Where that side's runs either side of it
    /// lie apart at both its ends, it bounds two polygons and is no
    /// spur. Where they join round one end, in one copy of the vertex
    /// there, it is a spur of one polygon. Where they join round every
    /// end of the tree, its trace is a polygon of its own, a slit trace
    /// ([`SectionKind::Slit`]), which never reaches this.
    ///
    /// A contact the plane only touches makes no tree, because none mints
    /// a null edge of its own: rule (b) sends an edge touched along a
    /// convex corner with its material, and one with no corner only to its
    /// neighbours' side; rule (a) refuses a knife edge the cut would leave
    /// ([`crate::SplitReduceError::KnifeEdge`]); and a cusp has a
    /// zero-width sector the neighbourhood classifier refuses first
    /// ([`crate::SplitReduceError::SliverSector`] on
    /// `geom_brep::SectorRead::Straight`).
    ///
    /// # Errors
    ///
    /// The strut kill's refusal; corruption on a torn loop;
    /// [`Tree::slit`]'s refusal.
    ///
    /// # Panics
    ///
    /// Where a tree edge left has no free end: a tree pruned from its free
    /// ends ends at the loop's cycle.
    fn strip_spurs(
        &self,
        body: &mut Body<T>,
        face: FaceKey,
        [above, below]: [(Tree, LoopKey); 2],
    ) -> Result<SectionKind, JoinError> {
        let copies = self.joiner.copies();
        let mut over = above.0.slit(body, face, below.1, copies)?;
        over.extend(below.0.slit(body, face, above.1, copies)?);
        let mut slit: Vec<HalfEdgeKey> = over.into_iter().flatten().collect();
        slit.extend(above.0.closed.iter().chain(&below.0.closed));
        let mut left: Vec<EdgeKey> = (above.0.edges.iter().chain(&below.0.edges))
            .copied()
            .collect();
        while !left.is_empty() {
            let Some((i, toward)) = left
                .iter()
                .enumerate()
                .find_map(|(i, &edge)| body.toward_free_end(edge).map(|he| (i, he)))
            else {
                unreachable!(
                    "section polygon {face:?}: its tree edges {left:?} have no free end left, \
                     where a tree hanging off a cycle is pruned to it from its free ends"
                );
            };
            body.kev(toward)?;
            left.remove(i);
        }
        Ok(SectionKind::Area { slit })
    }
}

/// What [`Sweep::section_kind`] reads a completed polygon as.
enum Shape {
    /// A slit trace: the loop `strut` is a tree.
    Slit { strut: LoopKey },
    /// An area polygon, with its loops' trees.
    Area { above: Tree, below: Tree },
}

/// **The tree a section loop walks round**: the edges its chart image
/// drops ([`crate::surface_boundary::chart_image`], the loop with every
/// half-edge followed by its own mate taken out, again until none is
/// left), which it runs out along and straight back. On a section loop
/// they are the trace of edges of the operand in the plane, on the loop
/// of the side that holds them. A loop whose chart image is empty is all
/// tree.
///
/// The same edges' slit lies on the polygon's other loop ([`Tree::slit`]).
///
/// An edge closed on one vertex is no tree edge: it has no free end to
/// prune it from, and no segment for a slit to run along. A loop running
/// one out and back is its own slit, a curved one with no strut under
/// it, which the join passes through and the section query takes out of
/// the outline (`closed`).
struct Tree {
    /// The tree's edges, in loop order.
    edges: Vec<EdgeKey>,
    /// The halves of each edge closed on one vertex that the loop runs
    /// out along and back.
    closed: Vec<HalfEdgeKey>,
    /// Whether the tree is the whole loop.
    whole: bool,
}

impl Tree {
    /// The tree of loop `l` (type docs).
    ///
    /// # Errors
    ///
    /// Corruption on a torn loop.
    fn of<T: Decide>(body: &Body<T>, l: LoopKey) -> Result<Self, JoinError> {
        let cycle = loop_halves(body, l)?;
        let image =
            crate::surface_boundary::chart_image(body, &cycle).ok_or_else(|| corrupt_loop(l))?;
        let mut tree = Self {
            edges: Vec::new(),
            closed: Vec::new(),
            whole: image.half_edges.is_empty() && !cycle.is_empty(),
        };
        for &he in &cycle {
            if image.half_edges.contains(&he) {
                continue;
            }
            let (edge, key) = edge_ends(body, he)?;
            if key[0] == key[1] {
                tree.closed.push(he);
                continue;
            }
            if tree.edges.contains(&edge) {
                continue;
            }
            tree.edges.push(edge);
        }
        Ok(tree)
    }

    /// **The tree's slit**: the halves of loop `l`, the polygon's other
    /// loop, over this tree, two distinct edges over each tree edge, each
    /// a copy the join minted of it with the tree edge standing in for
    /// its segment's other chord (`copies`, read through their roots, so
    /// a copy of a copy is over its root's edges), in the order of the
    /// tree's edges.
    ///
    /// # Errors
    ///
    /// Corruption on a torn loop; [`JoinError::SectionInvariant`] where
    /// the copy rows state other than two distinct copies of a tree edge
    /// on `l` (fewer, more, or two halves on one edge): the two coincident loops of one polygon trace one tree, the
    /// side holding it in its edges and the other in its slit, each slit
    /// edge a chord whose segment the tree edge already lay on, so a
    /// shortfall is a copy the join minted and did not state.
    fn slit<T: Decide>(
        &self,
        body: &Body<T>,
        face: FaceKey,
        l: LoopKey,
        copies: &crate::lineage::EdgeCopies,
    ) -> Result<Vec<[HalfEdgeKey; 2]>, JoinError> {
        let mut halves = Vec::new();
        for he in loop_halves(body, l)? {
            halves.push((he, he_edge(body, he)?));
        }
        let mut slit = Vec::with_capacity(self.edges.len());
        for &edge in &self.edges {
            let root = copies.root(edge);
            let over: Vec<(HalfEdgeKey, EdgeKey)> = halves
                .iter()
                .copied()
                .filter(|&(_, e)| e != edge && copies.root(e) == root)
                .collect();
            match over.as_slice() {
                [(a, ea), (b, eb)] if ea != eb => slit.push([*a, *b]),
                _ => {
                    return Err(JoinError::SectionInvariant {
                        face,
                        what: "a tree edge of a section loop has other than two distinct copies \
                               of it stated over it on the coincident loop",
                    });
                }
            }
        }
        Ok(slit)
    }
}

/// The edge of `he` and its segment key ([`crate::census::segment_key`]).
fn edge_ends<T: Decide>(
    body: &Body<T>,
    he: HalfEdgeKey,
) -> Result<(EdgeKey, [crate::PointKey; 2]), JoinError> {
    let data = body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?;
    let end = body.half_edge_end(he).ok_or_else(|| corrupt_he(he))?;
    let [Some(a), Some(b)] = [data.start, end].map(|v| body.get_vertex(v).map(|d| d.point)) else {
        return Err(corrupt_he(he));
    };
    Ok((data.edge, crate::census::segment_key([a, b])))
}

/// [`Body::loop_halves`], a torn loop refused as corruption.
fn loop_halves<T: Decide>(body: &Body<T>, l: LoopKey) -> Result<Vec<HalfEdgeKey>, JoinError> {
    body.loop_halves(l).ok_or_else(|| corrupt_loop(l))
}

/// Why a loop's start vertices could not be read.
#[derive(Clone, Copy, Debug)]
pub(super) enum LoopStartsFault {
    /// A record on the walk did not resolve.
    Unresolved(Unresolved),
    /// The loop resolved and holds a lone vertex, which has no starts to
    /// walk: a caller's invariant, not a torn arena.
    LoneVertex {
        /// The loop's face.
        face: FaceKey,
    },
}

impl From<LoopStartsFault> for JoinError {
    fn from(fault: LoopStartsFault) -> Self {
        match fault {
            LoopStartsFault::Unresolved(unresolved) => Self::Corrupt(unresolved),
            LoopStartsFault::LoneVertex { face } => Self::SectionInvariant {
                face,
                what: "a loop asked for its start vertices holds a lone vertex instead of \
                       a cycle",
            },
        }
    }
}

/// The start vertices of a cycle loop.
fn loop_starts<T: Decide>(body: &Body<T>, l: LoopKey) -> Result<Vec<VertexKey>, LoopStartsFault> {
    let record = |entity| LoopStartsFault::Unresolved(Unresolved::Record(entity));
    let loop_data = body.get_loop(l).ok_or(record(EntityId::Loop(l)))?;
    // loop-discard: unaudited — no arm that asks the same question of the same pair is named
    let LoopBoundary::Cycle { first } = loop_data.boundary else {
        return Err(LoopStartsFault::LoneVertex {
            face: loop_data.face,
        });
    };
    let mut out = Vec::new();
    let cycle = body
        .loop_cycle(first)
        .ok_or(LoopStartsFault::Unresolved(Unresolved::Walk(
            EntityId::Loop(l),
        )))?;
    for he in cycle {
        out.push(
            body.get_half_edge(he)
                .ok_or(record(EntityId::HalfEdge(he)))?
                .start,
        );
    }
    Ok(out)
}

/// The start points of a cycle loop, in cycle order.
pub(super) fn loop_points_of<T: Decide>(
    body: &Body<T>,
    l: LoopKey,
) -> Result<Vec<Point3<T>>, LoopStartsFault> {
    let starts = loop_starts(body, l)?;
    Ok(starts
        .into_iter()
        .map(|v| body.resolve_vertex_point(v, crate::live::Proven))
        .collect())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::EntityId;
    use crate::entity::LoopKey;
    use crate::fixtures::pillow;
    use geom_core::Tol;

    /// The refusal [`Body::face_of_half_edge`]'s docs reserve to a
    /// caller's own walk: the stale key named as data, per hop.
    #[test]
    fn he_face_names_the_key_that_went_stale() {
        let mut t = pillow(Tol::witness());
        let he = t.hes_a[0];
        assert_eq!(he_face(&t.body, he).ok(), Some(t.face_a));
        assert!(matches!(
            he_face(&t.body, HalfEdgeKey::default()),
            Err(JoinError::Corrupt(u)) if matches!(u.entity(), EntityId::HalfEdge(_))
        ));
        // A live half-edge with a dead loop back-pointer: the SECOND
        // hop fails, and the refusal is about the loop.
        t.body.get_half_edge_mut(he).unwrap().parent_loop = LoopKey::default();
        assert!(matches!(
            he_face(&t.body, he),
            Err(JoinError::Corrupt(u)) if matches!(u.entity(), EntityId::Loop(_))
        ));
    }

    /// **A touch is ordered by the crossing before it.** Crossings `0..`
    /// with `down` (an entry) as given; each case's runs are listed
    /// with the touch's pair in insertion order against the answer.
    #[test]
    fn a_touch_alternates_with_the_crossing_before_it() {
        let down = [true, false, true, false];
        let d = |i: usize| down[i];
        // Inside: an entry, then the touch (exit 1 and entry 2 at one
        // point, inserted entry first), then the exit.
        assert_eq!(
            touch_order(&[vec![0], vec![2, 1], vec![3]], d),
            [0, 1, 2, 3]
        );
        // Outside: an exit, then the touch (entry 0 and exit 3), then
        // the entry; the touch takes its entry first.
        assert_eq!(
            touch_order(&[vec![1], vec![3, 0], vec![2]], d),
            [1, 0, 3, 2]
        );
        // The cycle starts at a lone crossing wherever it lies.
        assert_eq!(
            touch_order(&[vec![3, 0], vec![2], vec![1]], d),
            [2, 1, 0, 3]
        );
        // Every crossing a touch: each from inside, exits first.
        assert_eq!(touch_order(&[vec![0, 1], vec![2, 3]], d), [1, 0, 3, 2]);
        // A run of two entries cannot alternate: it keeps its insertion
        // order, for the caller to refuse.
        assert_eq!(touch_order(&[vec![1], vec![2, 0]], d), [1, 2, 0]);
    }
}

/// **The sweep's reads past a face or a loop it resolved panic on a
/// torn link** (the split's body is mid-operation, so the panic names
/// `OPERATORS_KEEP_LINKS`). Each row reads the sound answer first, then
/// tears one record, and the body is deep-unchanged after the panic.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torn_hop_rows {
    use super::*;
    use crate::entity::{EntityId, GeomRef};
    use crate::live::OPERATORS_KEEP_LINKS;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};
    use geom_core::Vec3;

    pub(super) fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    pub(super) fn reduced(
        body: &Body<f64>,
        origin: Point3<f64>,
        normal: Vec3<f64>,
    ) -> SplitReduction<f64> {
        let tol = Tol::witness();
        let plane = crate::test_support_fixtures::split_plane(origin, normal, tol);
        let mut described = body.clone();
        crate::test_support_fixtures::describe_as_intersections(&mut described, tol);
        let operand = crate::test_support::finished("the operand", described, tol);
        crate::splitting::split_reduce(&operand, &plane, tol).unwrap()
    }

    pub(super) fn above_set(red: &SplitReduction<f64>) -> SecondaryMap<VertexKey, ()> {
        red.null_edges
            .iter()
            .map(|r| (r.attr.above_end, ()))
            .collect()
    }

    /// Drops `face`'s surface, and names the link that dangles.
    fn drop_surface(body: &mut Body<f64>, face: FaceKey) -> String {
        let surface = body.get_face(face).unwrap().surface;
        body.surfaces.remove(surface);
        format!(
            "{}'s surface names {}",
            EntityId::Face(face),
            GeomRef::Surface(surface)
        )
    }

    /// `fixed_partners`: a U prism cut across both arms, whose top face
    /// holds four crossings. Its torn surface panics, where it read as a
    /// curved face (and, first, refused `Corrupt` in the crossing's
    /// leaving direction).
    #[test]
    fn the_fixed_partners_panic_on_a_torn_surface() {
        let u = [
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 2.0),
            (2.0, 2.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ];
        let prism = crate::test_support_fixtures::prism::<f64>(&u, 1.0, Tol::witness());
        let mut red = reduced(&prism.body, Point3::new(0.0, 1.5, 0.0), Vec3::unit_y());
        let above = above_set(&red);
        assert_eq!(
            fixed_partners(&red, &above, band()).unwrap().len(),
            8,
            "the top and bottom faces' four crossings each pair along their lines"
        );
        let named = drop_surface(&mut red.body, prism.top_face);
        let (plane, null_edges) = (red.plane, red.null_edges.clone());
        assert_torn_op_panics(
            "fixed_partners",
            &mut red.body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| {
                let red = SplitReduction {
                    body: b.clone(),
                    plane,
                    sides: SecondaryMap::new(),
                    on_vertices: Vec::new(),
                    null_edges: null_edges.clone(),
                    apex_germs: SecondaryMap::new(),
                    coincidences: crate::splitting::ReducedRows {
                        rows: Vec::new(),
                        on_margins: SecondaryMap::new(),
                        lies: std::collections::BTreeMap::new(),
                        one_run: Vec::new(),
                    },
                    edge_pieces: crate::lineage::SplitEdgeDivisions::new(
                        crate::lineage::LineageRows::EdgeDivisions(None),
                    ),
                };
                fixed_partners(&red, &above, band()).map(|p| p.len())
            },
        );
    }

    /// `split_leave`: a crossing on a cube's side face, whose torn
    /// surface panics where it refused `Corrupt`.
    #[test]
    fn the_leaving_direction_panics_on_a_torn_surface() {
        let cube = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let mut red = reduced(&cube, Point3::new(0.0, 0.0, 0.5), Vec3::unit_z());
        let above = above_set(&red);
        let half = red.body.get_edge(red.null_edges[0].edge).unwrap().he_plus;
        let normal = red.plane.normal;
        let leave = |b: &Body<f64>| split_leave(b, normal, &above, half).map(|d| d.norm());
        assert!(
            (leave(&red.body).unwrap() - 1.0).abs() < 1e-12,
            "a side face's leaving direction is the unit in-plane one"
        );
        let face = he_face(&red.body, half).unwrap();
        let named = drop_surface(&mut red.body, face);
        assert_torn_op_panics(
            "split_leave",
            &mut red.body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| leave(b),
        );
    }

    /// `certify_section_area`: a torn curve on a completed section's
    /// below loop panics rather than being stepped over as null
    /// scaffolding.
    #[test]
    fn the_section_area_panics_on_a_torn_curve() {
        let tol = Tol::witness();
        let cube = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        let mut red = reduced(&cube, Point3::new(0.0, 0.0, 0.5), Vec3::unit_z());
        let (completed, _) = split_connect(&mut red, band(), tol).unwrap();
        let [section] = &completed[..] else {
            panic!("a cube cut through its middle has one section");
        };
        let sweep = Sweep {
            ends: Vec::new(),
            partner: SecondaryMap::new(),
            joiner: ChordJoiner::new(band()),
            completed: Vec::new(),
            above_set: above_set(&red),
            plane: red.plane,
            band: band(),
            section: SectionCtx {
                origin: red.plane.origin,
                normal: red.plane.normal,
                plane_key: None,
            },
        };
        let certify =
            |b: &Body<f64>| sweep.certify_section_area(b, section.face, section.below_loop);
        assert!(certify(&red.body).is_ok(), "the sound section certifies");
        let LoopBoundary::Cycle { first } = red.body.get_loop(section.below_loop).unwrap().boundary
        else {
            panic!("the below loop is a cycle");
        };
        let edge = red.body.get_half_edge(first).unwrap().edge;
        let curve = red.body.get_edge(edge).unwrap().curve;
        red.body.curves.remove(curve);
        let named = format!(
            "{}'s curve names {}",
            EntityId::Edge(edge),
            GeomRef::Curve(curve)
        );
        assert_torn_op_panics(
            "certify_section_area",
            &mut red.body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| certify(b),
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod placeholder_rows {
    use super::*;
    use geom_core::Vec3;

    /// **A loop of lone-site self-loops is no section in any plane.** The
    /// chord sugar at a lone site mints a self-loop whose curve has not
    /// arrived, so the loop's area is not drawn yet, and whatever the
    /// section plane the area check refuses it rather than read the
    /// self-loop as a zero-length chord.
    #[test]
    fn a_loop_of_carrierless_self_loops_is_a_degenerate_section_in_every_plane() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let lone = body
            .mef_chord(
                crate::euler::MefSite::Lone {
                    r#loop: seed.r#loop,
                },
                tol,
            )
            .unwrap();
        for normal in [Vec3::unit_z(), -Vec3::unit_z(), Vec3::unit_y()] {
            let plane =
                crate::test_support_fixtures::split_plane(Point3::new(0.0, 0.0, 0.0), normal, tol);
            let sweep = Sweep {
                ends: Vec::new(),
                partner: SecondaryMap::new(),
                joiner: ChordJoiner::new(band),
                completed: Vec::new(),
                above_set: SecondaryMap::new(),
                plane,
                band,
                section: SectionCtx {
                    origin: plane.origin,
                    normal: plane.normal,
                    plane_key: None,
                },
            };
            for (face, lp) in [(seed.face, seed.r#loop), (lone.face, lone.r#loop)] {
                let got = sweep.certify_section_area(&body, face, lp);
                assert!(
                    matches!(got, Err(JoinError::DegenerateSection { face: f }) if f == face),
                    "normal {normal:?}, loop {lp:?}: {got:?}"
                );
            }
        }
    }
}

/// **A spline section edge is not measured as its chord.** A cube cut
/// through its middle, one edge of its section's loop then put on a
/// straight NURBS through the same two points: its chord is its whole
/// area, so a certificate that read the shoelace alone would pass it, but
/// no term reads a spline's area past its chord, and the certificate
/// refuses it typed, naming the section face and the edge.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod curved_section_rows {
    use super::torn_hop_rows::{above_set, band, reduced};
    use super::*;
    use geom_core::Vec3;

    /// A certified straight NURBS from `p0` to `p1`, both at one height:
    /// the bottom rim edge between them of a prism standing on them,
    /// re-carried by a degree-one spline through its two ends.
    fn straight_spline(p0: Point3<f64>, p1: Point3<f64>, tol: Tol) -> geom_brep::EdgeCurve<f64> {
        let d = p1 - p0;
        let apex = p0 + d * 0.5 + Vec3::new(-d.y, d.x, 0.0);
        let mut prism = crate::test_support_fixtures::prism_z::<f64>(
            &[(p0.x, p0.y), (p1.x, p1.y), (apex.x, apex.y)],
            p0.z,
            p0.z + 1.0,
            tol,
        );
        let rim = prism
            .body
            .edges()
            .find(|&(e, _)| {
                let (a, b) = crate::query::edge_ends(&prism.body, e);
                [a, b] == [prism.bottom[0], prism.bottom[1]]
                    || [a, b] == [prism.bottom[1], prism.bottom[0]]
            })
            .map(|(e, _)| e)
            .unwrap();
        let read = |body: &Body<f64>| {
            body.get_curve_geom(body.get_edge(rim).unwrap().curve)
                .and_then(CurveGeom::certified)
                .unwrap()
                .clone()
        };
        let line = read(&prism.body);
        let (t0, t1) = line.params();
        let mut spec = line.restated_spec();
        spec.carrier = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                vec![line.carrier().eval(t0), line.carrier().eval(t1)],
                vec![1.0; 2],
            )
            .unwrap(),
        ));
        (spec.param_start, spec.param_end) = (0.0, 1.0);
        prism
            .body
            .set_edge_curve(rim, spec, tol)
            .expect("the straight NURBS certifies on the rim's two planes");
        read(&prism.body)
    }

    #[test]
    fn a_spline_section_edge_refuses_rather_than_read_as_its_chord() {
        let tol = Tol::witness();
        let cube = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        let mut red = reduced(&cube, Point3::new(0.0, 0.0, 0.5), Vec3::unit_z());
        let (completed, _) = split_connect(&mut red, band(), tol).unwrap();
        let [section] = &completed[..] else {
            panic!("a cube cut through its middle has one section");
        };
        let sweep = Sweep {
            ends: Vec::new(),
            partner: SecondaryMap::new(),
            joiner: ChordJoiner::new(band()),
            completed: Vec::new(),
            above_set: above_set(&red),
            plane: red.plane,
            band: band(),
            section: SectionCtx {
                origin: red.plane.origin,
                normal: red.plane.normal,
                plane_key: None,
            },
        };
        let certify =
            |b: &Body<f64>| sweep.certify_section_area(b, section.face, section.below_loop);
        assert!(certify(&red.body).is_ok(), "the sound section certifies");
        let LoopBoundary::Cycle { first } = red.body.get_loop(section.below_loop).unwrap().boundary
        else {
            panic!("the below loop is a cycle");
        };
        let edge = red.body.get_half_edge(first).unwrap().edge;
        let curve = red
            .body
            .get_curve_geom(red.body.get_edge(edge).unwrap().curve)
            .and_then(CurveGeom::certified)
            .expect("a section edge of the cut cube is certified")
            .clone();
        let (t0, t1) = curve.params();
        let (p0, p1) = (curve.carrier().eval(t0), curve.carrier().eval(t1));
        red.body
            .replace_edge_curve(edge, straight_spline(p0, p1, tol));
        let got = certify(&red.body);
        assert!(
            matches!(
                got,
                Err(JoinError::RunEdgeCarrierUnsupported { face, edge: e })
                    if face == section.face && e == edge
            ),
            "a spline section edge refuses, naming the section and the edge: {got:?}"
        );
    }

    /// The arc of `carrier` (a circle) over `span` and its chord: one
    /// face inside the two edges and one outside. The arc is stated as
    /// its start point turned about the circle's axis, so no wall is
    /// read to certify it.
    fn lens(carrier: geom::Curve3<f64>, span: (f64, f64), tol: Tol) -> Body<f64> {
        use geom_brep::EdgeCurveSpec;
        let (p0, p1) = (carrier.eval(span.0), carrier.eval(span.1));
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p0, geom_brep::FaceSense::ALONG).unwrap();
        let arc = body
            .mev(
                crate::euler::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p1,
                EdgeCurveSpec::arc_of_circle(carrier, span.0, span.1).unwrap(),
                tol,
            )
            .unwrap();
        body.mef(
            crate::euler::MefSite::Chords {
                he1: arc.he_minus,
                he2: arc.he_plus,
            },
            EdgeCurveSpec::line_between(p1, p0),
            crate::euler::FaceSurface::Inherit,
            tol,
        )
        .unwrap();
        body
    }

    /// The sweep of a section in `z = 0`, deciding at `band`.
    fn sweep_in_z0(band: Band, tol: Tol) -> Sweep<f64> {
        let plane =
            crate::test_support_fixtures::split_plane(Point3::origin(), Vec3::unit_z(), tol);
        Sweep {
            ends: Vec::new(),
            partner: SecondaryMap::new(),
            joiner: ChordJoiner::new(band),
            completed: Vec::new(),
            above_set: SecondaryMap::new(),
            plane,
            band,
            section: SectionCtx {
                origin: plane.origin,
                normal: plane.normal,
                plane_key: None,
            },
        }
    }

    /// **A far-centred arc's sliver is read at its own size.** A lens in
    /// `z = 0`: an arc of a circle of radius `far`, seamed at a point in
    /// the session box with its centre `far` away, closed by its chord.
    /// Its mean width `2A/P` is `far·Δ²/12` to a part in `Δ²` (the
    /// bracket below, from `Δ³/6·(1 − Δ²/20) ≤ Δ − sin Δ ≤ Δ³/6` and
    /// `Δ·(1 − Δ²/24) ≤ 2·sin(Δ/2) ≤ Δ`), so a lens a quarter of `ε` wide
    /// is a degenerate section and one forty `ε` wide is an area, on both
    /// of its loops. A reading that subtracts two areas of size
    /// `far·chord` about the far centre certifies the degenerate one.
    #[test]
    fn a_far_centred_arcs_sliver_is_read_at_its_own_size() {
        let tol = Tol::witness();
        let (sweep, eps) = (sweep_in_z0(band(), tol), tol.eps());
        // A far arc is an edge only where its points' spacing, about
        // `u·far`, is under ε: past that its certification refuses it
        // (`geom_brep::CertifyRead::MappedSource`), from `far = 1e4` at 1e-12.
        // And its circle stores its centre `far` off with its radius
        // `far`, an extent of `2·far` that must lie in the box the
        // session-box door reads (`stored_extent_bound`: about 731 km at
        // the default ε, the session box at the least; past it the arc's
        // certification refuses the centre by name).
        let fars = if eps < 1.0e-9 {
            [1.0e2, 2.0e2, 4.0e2]
        } else {
            [1.0e4, 1.0e5, 3.0e5]
        };
        for far in fars {
            for (widths, area) in [(0.25, false), (40.0, true)] {
                let turn = (12.0 * widths * eps / far).sqrt();
                let span = (-turn / 3.0, 2.0 * turn / 3.0);
                let carrier = geom::Curve3::circle(
                    Point3::new(3.0, 2.0 - far, 0.0),
                    Vec3::unit_z(),
                    geom_core::Size::fixture(far),
                    Vec3::unit_y(),
                );
                let body = lens(carrier, span, tol);
                let dt = span.1 - span.0;
                let lead = far * dt * dt / 12.0;
                let (lo, hi) = (lead * (1.0 - dt * dt / 20.0), lead / (1.0 - dt * dt / 48.0));
                assert!(
                    if area { lo >= 10.0 * eps } else { hi <= eps },
                    "far {far:e}, {widths} ε: the lens's own width [{lo:e}, {hi:e}] is not \
                     on the side of the band this row reads"
                );
                let mut loops = 0;
                for (lp, data) in body.loops() {
                    let got = sweep.certify_section_area(&body, data.face, lp);
                    assert!(
                        if area {
                            got.is_ok()
                        } else {
                            matches!(got, Err(JoinError::DegenerateSection { .. }))
                        },
                        "far {far:e}, {widths} ε, loop {lp:?} of {:?}: a lens [{lo:e}, {hi:e}] \
                         wide read {got:?}",
                        data.face
                    );
                    loops += 1;
                }
                assert_eq!(
                    loops, 2,
                    "the lens has its cap's loop and the loop outside it"
                );
            }
        }
    }

    /// **A section is measured past a null edge and not past a self-loop
    /// with no curve**: a half disc's loop keeps its area with a null
    /// strut on it, and with a self-loop on it whose curve has not
    /// arrived it has no area that can be read, so the section is
    /// degenerate. Red where the self-loop is stepped over.
    #[test]
    fn a_section_is_measured_past_a_null_strut_and_not_past_an_undescribed_self_loop() {
        let tol = Tol::witness();
        let sweep = sweep_in_z0(band(), tol);
        let circle = geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let bare = lens(circle, (0.0, core::f64::consts::PI), tol);
        let (lp, data) = bare.loops().next().unwrap();
        let face = data.face;
        assert!(sweep.certify_section_area(&bare, face, lp).is_ok());
        let he = bare.loop_halves(lp).unwrap()[0];

        let mut strut = bare.clone();
        strut
            .mev_null(
                crate::euler::MevSite::Fan { he1: he, he2: he },
                crate::construction::NewVertexSide::Above,
            )
            .unwrap();
        assert!(sweep.certify_section_area(&strut, face, lp).is_ok());

        let mut looped = bare;
        looped
            .mef_chord(crate::euler::MefSite::Chords { he1: he, he2: he }, tol)
            .unwrap();
        let mut read = 0;
        for (lp, data) in looped.loops() {
            let undescribed = looped.area_cycle(lp).is_err();
            let got = sweep.certify_section_area(&looped, data.face, lp);
            if undescribed {
                assert!(
                    matches!(got, Err(JoinError::DegenerateSection { .. })),
                    "{lp:?}: {got:?}"
                );
                read += looped.loop_halves(lp).unwrap().len();
            }
        }
        assert_eq!(read, 4, "the self-loop's loop, and the half disc's with it");
    }

    /// A deterministic stream in `[0, 1)` (xorshift): the pose list of
    /// the row below, an enumeration that is the same in every tree.
    struct Poses(u64);
    impl Poses {
        fn next(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    /// **A far-centred arc's sliver reads its own width to a part in a
    /// million.** Lenses of circles of radius `far`, their seams turned
    /// every way, arcs at the seam and far from it, widths across the
    /// band; each loop's margin is read through a band too wide to
    /// decide, so the reading itself is compared. The oracle is the
    /// two-term brackets of `Δ − sin Δ` and of the chord, which hold the
    /// true `2A/P` to a part in `Δ²`. A reading about the far centre is
    /// off by up to seven orders, and one that takes the difference
    /// `Δ − sin Δ` as written by up to 60%.
    #[test]
    fn a_far_centred_arcs_sliver_reads_its_own_width_to_a_part_in_a_million() {
        let tol = Tol::witness();
        let eps = tol.eps();
        let sweep = sweep_in_z0(Band::new(1.0e-300, 1.0e300).unwrap(), tol);
        let mut poses = Poses(0x9e37_79b9_7f4a_7c15);
        // Past these an arc's own certification refuses it
        // (`geom_brep::CertifyRead::MappedSource`), or the session-box door its
        // circle's extent, `2·far` and the seam's 5 m
        // (`stored_extent_bound`).
        let fars: &[f64] = if eps < 1.0e-9 {
            &[1.0e2, 2.0e2, 4.0e2]
        } else {
            &[1.0e2, 1.0e3, 1.0e4, 1.0e5, 3.0e5]
        };
        for &far in fars {
            for i in 0..40 {
                let width = eps * (0.1 + 11.9 * poses.next());
                let psi = core::f64::consts::TAU * poses.next();
                let t0 = [0.0, 1.7, -2.5, 3.0, 0.3][i % 5] + 0.01 * poses.next();
                let frac = poses.next();
                let turn = (12.0 * width / far).sqrt();
                let (ta, tb) = if i % 5 == 0 {
                    (t0 - frac * turn, t0 + (1.0 - frac) * turn)
                } else {
                    (t0, t0 + turn)
                };
                let q = Point3::new(10.0 * poses.next() - 5.0, 10.0 * poses.next() - 5.0, 0.0);
                let u = Vec3::new(psi.cos(), psi.sin(), 0.0);
                let v = Vec3::new(-psi.sin(), psi.cos(), 0.0);
                let tm = 0.5 * (ta + tb);
                let centre = q - (u * tm.cos() + v * tm.sin()) * far;
                let carrier =
                    geom::Curve3::circle(centre, Vec3::unit_z(), geom_core::Size::fixture(far), u);
                let body = lens(carrier, (ta, tb), tol);
                let dt = tb - ta;
                let (d2, lead) = (dt * dt, far * far * dt * dt * dt / 6.0);
                let (area_lo, area_hi) = (lead * (1.0 - d2 / 20.0), lead);
                let (per_lo, per_hi) = (far * dt * (2.0 - d2 / 24.0), 2.0 * far * dt);
                let (lo, hi) = (area_lo / per_hi, area_hi / per_lo);
                for (lp, data) in body.loops() {
                    let got = sweep.certify_section_area(&body, data.face, lp);
                    let Err(JoinError::Escalated { diag, .. }) = got else {
                        panic!(
                            "far {far:e}, pose {i}: a band of 1e-300 to 1e300 decides \
                             nothing, read {got:?}"
                        );
                    };
                    let read = diag
                        .margin
                        .diagnostic_f64_for_error_text()
                        .value()
                        .expect("a point margin at f64");
                    assert!(
                        lo * (1.0 - 1.0e-6) <= read && read <= hi * (1.0 + 1.0e-6),
                        "far {far:e}, pose {i}, span [{ta:e}, {tb:e}]: the lens's width is \
                         in [{lo:e}, {hi:e}] and the site read {read:e}"
                    );
                }
            }
        }
    }

    /// **The segment term re-values to its own bits.** A recording
    /// scalar keeps `Δ − sin Δ` as the one function it is, so the DAG of
    /// a curved area, re-valued at the point it was built at, is the
    /// build's value ([`crate::revalue_pin`]).
    #[test]
    fn the_segment_term_revalues_to_the_builds_own_bits() {
        let found = crate::revalue_pin::revalued([0.5, 0.5 + 1.0e-3], |_, p| {
            let span = p * <crate::revalue_pin::S as geom_core::Real>::from_f64(1.0e-3);
            vec![geom_brep::props::chord_bulge(span)]
        });
        assert_eq!(found.laundered, 0, "{found:?}");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod face_line_rows {
    use geom_core::exact::{Expansion, two_sum};
    use geom_core::{Point3, Vec3};

    use super::face_line;

    /// `v` over its length.
    fn unit(v: Vec3<f64>) -> Vec3<f64> {
        v / v.norm()
    }

    /// The exact `a × b` of the stored numbers, each component an
    /// expansion.
    fn exact_cross(a: Vec3<f64>, b: Vec3<f64>) -> [Expansion; 3] {
        let difference = |p: f64, q: f64, r: f64, s: f64| {
            let mut e = Expansion::product(p, q);
            e.add_expansion(&Expansion::product(r, s).negated());
            e
        };
        [
            difference(a.y, b.z, a.z, b.y),
            difference(a.z, b.x, a.x, b.z),
            difference(a.x, b.y, a.y, b.x),
        ]
    }

    /// The exact `(p − q)·d`, rounded once: its sign is the exact one.
    fn exact_gap(p: Point3<f64>, q: Point3<f64>, d: &[Expansion; 3]) -> f64 {
        let mut out = Expansion::default();
        for (k, dk) in [(p.x, q.x), (p.y, q.y), (p.z, q.z)].into_iter().zip(d) {
            let (hi, lo) = two_sum(k.0, -k.1);
            let mut w = Expansion::product(hi, 1.0);
            w.add(lo);
            out.add_expansion(&w.times(dk));
        }
        out.estimate()
    }

    /// **A plane face nearly parallel to the split plane keys its
    /// crossings along its line in their true order.** Eight poses of a
    /// face whose normal is `1e-10` off the plane's (`|d| ≈ 1e-10`), at
    /// ε = 1e-12 and K = 10. Its crossings lie on the line where the two
    /// planes meet, `3e-12` to `1e-8` apart along it, each standing ε off
    /// both planes: `ε/|d| = 1e-2` across the line in the face, on
    /// alternate sides. Every pair whose gap along the line is past `Kε`,
    /// read exactly from the stored numbers, is keyed in that order by
    /// [`face_line`] and [`geom::Line::height`], as `line_pairs` keys them.
    ///
    /// The plain cross product of the two normals turns `d̂` by about
    /// `u/|d| = 1e-6`, moving a key by that times `1e-2`: on these poses
    /// it reverses decided gaps, which the row also shows, so the poses
    /// reach what the posing is for. Red where `face_line` is the plain
    /// cross product.
    #[test]
    fn a_nearly_parallel_faces_crossings_are_keyed_in_their_true_order() {
        let (eps, k) = (1e-12, 10.0);
        let sine = 1e-10;
        let seeds = [
            ((0.3, -0.7, 0.648), (0.9, 0.2, -0.1)),
            ((-0.41, 0.123, 0.9), (0.05, 1.0, 0.3)),
            ((0.577, 0.577, 0.577), (1.0, -1.0, 0.0)),
            ((0.1, 0.2, -0.97), (0.7, -0.3, 0.2)),
            ((-0.8, -0.35, 0.2), (0.33, -0.9, 0.61)),
            ((0.25, 0.95, -0.15), (-0.6, 0.1, 0.8)),
            ((0.62, -0.13, -0.77), (0.2, 0.9, -0.4)),
            ((-0.05, 0.71, 0.70), (0.99, 0.02, 0.11)),
        ];
        let gaps = [3e-12, 1e-8, 2e-11, 4e-10, 7e-12, 3e-9, 1.5e-11, 6e-11];
        let (mut decided, mut plain_reversed) = (0, 0);
        for (pose, ((ax, ay, az), (bx, by, bz))) in seeds.into_iter().enumerate() {
            let e3 = unit(Vec3::new(ax, ay, az));
            let v = Vec3::new(bx, by, bz);
            let e1 = unit(v - e3 * v.dot(e3));
            let e2 = e3.cross(e1);
            let plane = e3;
            let face = unit(e3 + e2 * sine);
            let exact = exact_cross(face, plane);
            let d = Vec3::new(
                exact[0].estimate(),
                exact[1].estimate(),
                exact[2].estimate(),
            );
            let across = unit(face.cross(d));
            let lateral = eps / d.norm();
            let origin = Point3::new(0.31, -0.22, 0.17);
            let mut t = 0.0;
            let points: Vec<Point3<f64>> = (0..=gaps.len())
                .map(|i| {
                    if i > 0 {
                        t += gaps[i - 1];
                    }
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    origin + unit(d) * t + across * (side * lateral)
                })
                .collect();
            let posed = geom::Line {
                origin,
                dir: geom_core::UnitVec3::squared(face_line(face, plane)),
            };
            let plain = geom::Line {
                origin,
                dir: geom_core::UnitVec3::squared(face.cross(plane)),
            };
            for i in 0..points.len() {
                for j in 0..i {
                    let truth = exact_gap(points[i], points[j], &exact);
                    if truth.abs() <= k * eps * d.norm() {
                        continue;
                    }
                    decided += 1;
                    let key =
                        |line: &geom::Line<f64>| line.height(points[i]) - line.height(points[j]);
                    assert!(
                        key(&posed).signum() == truth.signum(),
                        "pose {pose}: crossings {j} and {i}, {:e} apart along the line, keyed \
                         {:e} apart",
                        truth / d.norm(),
                        key(&posed)
                    );
                    if key(&plain).signum() != truth.signum() {
                        plain_reversed += 1;
                    }
                }
            }
        }
        assert!(decided > 100, "the poses decide their gaps: {decided}");
        assert!(
            plain_reversed > 0,
            "the plain cross product reverses a decided gap on these poses ({decided} decided)"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod line_claim_rows {
    use super::*;
    use crate::splitting::parallel_face_rows::{BEND, bent_slab};
    use geom_core::{Tol, Vec3};

    /// The top face's crossings paired along its line by [`line_pairs`],
    /// for a slab `len` along its bent side and `deep` deep, against the
    /// plane hinged on that side through its middle vertex and turned
    /// `theta` per unit of depth: four crossings on the hinge line, at
    /// tenths of the side's length, in and out by turns.
    fn top_pairs(len: f64, deep: f64, theta: f64) -> Result<usize, JoinError> {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let fx = bent_slab(len, deep, tol);
        let top = fx.top_face;
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(len / 2.0, BEND, 1.0),
            Vec3::new(0.0, -theta, 1.0),
            tol,
        );
        let body = crate::test_support::finished("the slab", fx.body, tol);
        let body = Body::clone(&body);
        let halves: Vec<HalfEdgeKey> = body.half_edges.keys().take(4).collect();
        let crossings: Vec<Crossing<f64>> = [0.1, 0.4, 0.6, 0.9]
            .into_iter()
            .zip(halves)
            .enumerate()
            .map(|(i, (at, half))| Crossing {
                half,
                point: Point3::new(at * len, BEND, 1.0),
                down: i % 2 == 0,
                leave: Vec3::unit_x(),
                germ: None,
            })
            .collect();
        let red = SplitReduction {
            body,
            plane,
            sides: SecondaryMap::new(),
            on_vertices: Vec::new(),
            null_edges: Vec::new(),
            apex_germs: SecondaryMap::new(),
            coincidences: crate::splitting::ReducedRows {
                rows: Vec::new(),
                on_margins: SecondaryMap::new(),
                lies: std::collections::BTreeMap::new(),
                one_run: Vec::new(),
            },
            edge_pieces: crate::lineage::SplitEdgeDivisions::new(
                crate::lineage::LineageRows::EdgeDivisions(None),
            ),
        };
        line_pairs(&red, top, Vec3::unit_z(), &crossings, band).map(|pairs| pairs.len())
    }

    /// **A plane face's line is read off its region, not off its
    /// crossings' spread.** The plane hinged on a slab's side turned
    /// `0.5ε` per unit of depth:
    ///
    /// - the strip 100 along its side and 1 deep lies within `0.5ε` of the
    ///   plane at every point: the crossings are the plane's contact with
    ///   it, and keep the book's rule (no pair), though `|d|` times their
    ///   spread (`0.5ε × 80`) is past the band;
    /// - the slab 2 along its side and 100 deep stands `50ε` off at its
    ///   far corners: it crosses the plane along a line, and its crossings
    ///   pair along it, though `|d|` times their spread (`0.5ε × 1.6`) is
    ///   within the band.
    ///
    /// Red where the line is read off `|d|` levered at the crossings'
    /// spread.
    #[test]
    fn a_plane_faces_line_is_read_off_its_region_not_its_crossings_spread() {
        let eps = Band::linear(Tol::witness()).unwrap().zero();
        for k in [0.5, -0.5] {
            assert_eq!(
                top_pairs(100.0, 1.0, k * eps).ok(),
                Some(0),
                "the strip, {k}·ε per unit: in the plane, the book's rule"
            );
            assert_eq!(
                top_pairs(2.0, 100.0, k * eps).ok(),
                Some(2),
                "the slab, {k}·ε per unit: clear, paired along its line"
            );
        }
    }
}
