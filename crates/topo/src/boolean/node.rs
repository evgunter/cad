//! **The nodes of a pair's section** (C5: a branch may end at a node).
//! Two cylinder walls of one radius whose axes meet cut each other in
//! the two bisector-plane ellipses, which cross at two points where the
//! walls are tangent. This pass reads each node from the section value,
//! as the value lists it (`geom_brep::PairSection::nodes`), and mints it
//! ([`super::vtxfac::mint_node`]) before the join matches any germ. Where
//! the node lies inside a face of an operand, with no edge of it to mark
//! the crossing, that wall takes a ring vertex there. Where an edge of an
//! operand's wall passes through it (a seam, or the rim a cap ends the
//! wall at), the sweep has split the
//! edge at the node and tagged the vertex ([`NodeTag`]): this pass claims
//! every tagged vertex, which the vertex-on-face and vertex-pair passes
//! then skip, and mints the node at it. The node's germs are minted from the arc ends the
//! value lists there, one per end, each riding its arc's component; the
//! arcs then join like any others, on the carried lane.
//!
//! A cone face's crossing tangency with a cylinder, cone or sphere face
//! (C5, `geom_brep::pair_section::ConeStance::Sheets`) is read the same
//! way where it lies inside a face of each operand: the pair's value
//! lists it with its four rays and which surface lies on its normal's
//! side in each sector, decided (`geom_brep::RulingRead::CrossingTurn`,
//! `geom_brep::RulingRead::CrossingSide`), and each face takes a ring vertex there. No
//! vertex the sweep records is tagged at such a node, so one on an edge
//! or a vertex of either face refuses ([`super::NodeWhy::UntaggedBoundary`]).
//! No pose measured reaches that refusal: a crossing on a rim of either
//! face, or `10⁻⁶` from one, refuses earlier at the rim's pierce
//! (`CurvedPierceEscalated { conic_quadric_sub_side }`), and one `10⁻³`
//! inside `K`'s base rim refuses later, at a minted edge's description
//! (`work/sectcone/a-crossing-near-a-cone-faces-rim-refuses-at-the-minted-edges-description.md`).
//!
//! **A neutral point of a tangency** (C7, `geom_brep::NodeSides::Across`),
//! where the curve a cylinder's wall and a torus's cross along meets the
//! meridian they touch along, is listed as a node and is not minted. On
//! an edge of both bodies it is a point of a rim the glue door decided, and
//! this pass leaves it to that door; inside a face it refuses
//! ([`super::NodeWhy::Neutral`]). No pose measured reaches that refusal: an
//! edge that crosses the meridian inside a face is tangent to the other wall
//! there, and refuses earlier at its pierce (`CurvedPierceUnsupported`,
//! `CurvedPierceEscalated`).
//!
//! It also holds the readers of a cone's apex on a face of the other
//! operand, curved or a plane through it, which the vertex pierce calls
//! (`vtxfac`), not this pass: the node the pair's carried section reads the apex at
//! ([`apex_node`]), and the arc a germ leaving the apex rides
//! ([`apex_arc`]). There the apex is a vertex of the cone, so the
//! pierce mints the germs, each from the node's arc end it leaves along.

use crate::FactoredCrossingRead;
use geom_brep::SpanEnd;
use geom_core::k_stats::{CandidateRead, decide, sealed, try_candidate};
use geom_core::ladder::{FreeOf, Uncarried, Undecided, argmin_decided};
use geom_core::{Band, Decide, Margin, Tol};

use super::{BooleanError, Operand};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment};
use crate::entity::VertexKey;
use geom_core::scalar_map::MapScalar as _;

geom_core::decisions! {
    /// How a wall stands at a point it shares with its partner.
    pub enum NodeRead {
        /// Which way a wall faces there.
        WallSense,
    }
}

impl super::refusal_routes::OneQuestion for NodeRead {
    fn question(self) -> super::BooleanDecision {
        match self {
            Self::WallSense => super::BooleanDecision::Coincidence(
                super::Coincide::Sectors,
                super::DeclarationRead::Moot,
            ),
        }
    }
}

geom_core::decisions! {
    /// The node pass's readings that no site raises: an undecided one is
    /// taken as an answer or refused as the kernel's fault, so the family
    /// has no question.
    pub enum NodeUnraisedRead {
        /// A germ is along a ray of the node: undecided, it is not that
        /// ray, and a node with no one ray along the germ is a desync.
        Ray,
        /// Which of an equal pair's two nodes a point is: undecided, a
        /// broken invariant.
        Side,
    }
}

/// Where a node lies in one face, as the containment door places it.
enum Placed {
    /// Definitely outside the face: no point of the pair's section.
    Out,
    /// Inside it.
    In,
    /// On an edge of the face the sweep recorded no vertex at, or where
    /// its trim gives no verdict.
    Unbuilt(super::NodeWhy),
}

/// [`Placed`] of `node`, which the sweep recorded no vertex of the
/// operand at, in `face` of the unmutated operand `body`.
///
/// Its side of the face's boundary is the containment door's interior
/// walk ([`crate::contain::interior_placement_on_carrier`]), which reads
/// no distance from an edge: whether an edge of the wall passes through
/// the node is the sweep's reading, the separation of the edge's two
/// bisector-plane roots. Where the walk reads no side, the whole door
/// ([`crate::contain::placement_on_carrier`]), its distance from the
/// boundary included, says which refusal names the node:
/// `UntaggedBoundary` where it stands on an edge or a vertex, `Unplaced`
/// otherwise. That
/// reading chooses between two refusals and builds nothing.
///
/// The section puts the node on both faces only to within the band
/// (each wall's outward radial there is the node's normal to within
/// `band.escalate()`, as `geom_brep`'s bisector pose asserts; a
/// crossing is listed at the ruling sweep's point, which the march's
/// node cube about the tangency's Krawczyk zero held in every pose
/// measured, a measurement and no guard: under `2·10⁻³` of the band,
/// PR 9749), so it is held in band ([`crate::held::Held::in_band`]) and
/// the wall reads its carrier. A
/// reading off a face is a desync.
///
/// What holds a cone node near an edge is the pierce before this pass,
/// not this reading: a crossing on a rim, or `10⁻⁶` from one, refuses at
/// the rim's pierce, and none measured reaches `UntaggedBoundary` here
/// (module docs).
fn placed<T: geom_brep::ScalarLanes>(
    (operand, body): (Operand, &Body<T>),
    face: crate::entity::FaceKey,
    node: geom_core::Point3<T>,
    band: Band,
) -> Result<Placed, BooleanError> {
    let held = crate::held::Held::in_band(node);
    match crate::contain::interior_placement_on_carrier(body, face, held, band)
        .map_err(|e| super::reduce::esc(e, operand, face))?
    {
        CurvedPlacement::Trim(Some(FaceContainment::Out)) => Ok(Placed::Out),
        CurvedPlacement::Trim(Some(FaceContainment::In)) => Ok(Placed::In),
        CurvedPlacement::Trim(Some(FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_))) => {
            Ok(Placed::Unbuilt(super::NodeWhy::UntaggedBoundary(operand)))
        }
        // No side read: on an edge the sweep read no crossing of at the
        // node (one lying along a branch, or one no planar lane reads),
        // which the door's boundary pass names, or a trim with no verdict.
        CurvedPlacement::Trim(None) => {
            let on_boundary = matches!(
                crate::contain::placement_on_carrier(body, face, held, band)
                    .map_err(|e| super::reduce::esc(e, operand, face))?,
                (
                    CurvedPlacement::Trim(Some(
                        FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_)
                    )),
                    ..
                )
            );
            Ok(Placed::Unbuilt(if on_boundary {
                super::NodeWhy::UntaggedBoundary(operand)
            } else {
                super::NodeWhy::Unplaced(operand)
            }))
        }
        CurvedPlacement::OffCarrier => Err(BooleanError::JoinDesync {
            what: "a node of a pair's section reads off a face it lies on",
        }),
    }
}

/// [`placed`] of a neutral point `node`, the body's edges read first: a
/// neutral point of two rims is the glue door's, and there the boundary is
/// where the point stands. A point on an edge of any face of the body is
/// inside none of its faces, `face` among them, so this reads every face's
/// boundary and not `face`'s alone. A wall in two halves has the point on
/// the rim of one of them, and as near the corner of the other as the seam
/// is to the point, where no ray of that half's region settles it.
fn placed_neutral<T: geom_brep::ScalarLanes>(
    (operand, body): (Operand, &Body<T>),
    face: crate::entity::FaceKey,
    node: geom_core::Point3<T>,
    band: Band,
) -> Result<Placed, BooleanError> {
    let others = body.faces().map(|(key, _)| key).filter(|&key| key != face);
    for key in core::iter::once(face).chain(others) {
        // question-mark: not-a-search — the first edge at the point answers, and a boundary that
        // cannot be read near it is the pass's refusal.
        if crate::contain::curved_boundary_containment(body, key, node, band)
            .map_err(|e| super::reduce::esc(e, operand, key))?
            .is_some()
        {
            return Ok(Placed::Unbuilt(super::NodeWhy::UntaggedBoundary(operand)));
        }
    }
    placed((operand, body), face, node, band)
}

/// Whether a face's surface is a cylinder wall: the faces whose pairs
/// [`bisectors`] reads as the bisector pose. The faces whose
/// overlapping pairs [`mint_nodes`] reads are [`holds_nodes`]'.
pub(super) fn is_wall<T: Decide>(s: &geom::Surface<T>) -> bool {
    matches!(s, geom::Surface::Cylinder { .. })
}

/// Whether a face's surface is a side of some pair whose nodes
/// [`mint_nodes`] reads: a kind some [`NodePair::of`] names, either way
/// round (today a cylinder wall, a cone's side, a sphere or a torus). It is read
/// off that one list, so no node pair's face is filtered out before its
/// pair is asked.
pub(super) fn holds_nodes<T: Decide>(s: &geom::Surface<T>) -> bool {
    let kind = s.kind();
    geom::SurfaceKind::ALL.iter().any(|&other| {
        NodePair::of((kind, other)).is_some() || NodePair::of((other, kind)).is_some()
    })
}

/// **A face pair whose section's nodes [`mint_nodes`] reads, by its
/// kinds**: two cylinder walls (the bisector pose's two nodes), or a
/// cone's side against a cylinder, a cone or a sphere (its crossing
/// tangencies, C5), or a cylinder wall and a torus (the neutral points of
/// the meridian they share, C7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NodePair {
    Walls,
    Cone,
    Meridian,
}

impl NodePair {
    /// The kind of node pair A's face of kind `a` and B's of kind `b`
    /// form, if any.
    fn of((a, b): (geom::SurfaceKind, geom::SurfaceKind)) -> Option<Self> {
        use geom::SurfaceKind::{Cone, Cylinder, Sphere, Torus};
        match (a, b) {
            (Cylinder, Cylinder) => Some(Self::Walls),
            (Cone, Cylinder | Cone | Sphere) | (Cylinder | Sphere, Cone) => Some(Self::Cone),
            (Cylinder, Torus) | (Torus, Cylinder) => Some(Self::Meridian),
            _ => None,
        }
    }

    /// **Whether the pass reads the nodes `held` lists**: every node of a
    /// wall pair, and of a pair that shares a meridian ([`Self::Meridian`],
    /// which it places and never mints); a cone pair's where its pose stands on the rulings'
    /// sheets, its nodes the crossing tangencies. A cone pair's node at
    /// its apex (`ConeStance::Node`) is the pierce pass's (`vtxfac`,
    /// [`apex_node`]): the apex is a vertex of the cone's face, never a
    /// point inside it.
    ///
    /// # Errors
    ///
    /// A desync where a cone pair's section lists a node on a pose that
    /// is no cone pair's ruled pose, or on a touch at its apex.
    fn mints<T: crate::props::AtRestPolicy>(
        self,
        held: &geom_brep::PairSection<T>,
    ) -> Result<bool, BooleanError> {
        use geom_brep::pair_section::ConeStance;
        match self {
            Self::Walls | Self::Meridian => Ok(true),
            Self::Cone => match held.pose() {
                geom_brep::PairPose::ConeCylinder(pose)
                | geom_brep::PairPose::ConeCone(pose)
                | geom_brep::PairPose::ConeSphere(pose) => match pose.stance() {
                    ConeStance::Sheets => Ok(true),
                    ConeStance::Node { .. } => Ok(false),
                    ConeStance::Touch { .. } => Err(BooleanError::JoinDesync {
                        what: "a cone pair whose apex touches its partner lists a node",
                    }),
                },
                _ => Err(BooleanError::JoinDesync {
                    what: "a cone pair lists a node on no ruled pose",
                }),
            },
        }
    }
}

/// **One node the sweep recorded vertices at**: the tags of every face
/// pair of the two walls that meets there (a wall of several faces has
/// one node with each face of the partner's it meets at the point), and
/// the vertex of each operand standing at it, where it has one.
pub(super) struct NodeGroup {
    tags: std::collections::BTreeSet<NodeTag>,
    sites: (Option<VertexKey>, Option<VertexKey>),
}

/// **The vertices the node pass claims** ([`claims`]), by the node each
/// stands at.
#[derive(Default)]
pub(super) struct Claims {
    of: std::collections::BTreeMap<(Operand, VertexKey), usize>,
    groups: Vec<NodeGroup>,
}

impl Claims {
    /// Whether the node pass claims `vertex` of `operand`: the
    /// vertex-on-face and vertex-pair passes skip it.
    pub(super) fn holds(&self, operand: Operand, vertex: VertexKey) -> bool {
        self.of.contains_key(&(operand, vertex))
    }
}

/// **The vertices the node pass claims**: every vertex a contact the
/// sweep recorded at a node tags (`tags`), gathered by node. Two tags one
/// vertex carries are one node, read on two face pairs of its walls. A
/// vertex-vertex record holds a claimed vertex of A exactly where it
/// holds one of B, at the same node, so a reader that skips the records
/// of A's claimed vertices skips those of B's.
///
/// # Errors
///
/// [`BooleanError::NodeUnbuilt`]: `TwoVertices` for a node two vertices
/// of one operand stand at, and `ContactsPastNode` for a claimed vertex
/// whose contacts reach past its node: a face of the other operand that
/// is none of the node's, or a vertex the sweep did not tag at the same
/// node.
pub(super) fn claims(
    tags: &super::reduce::NodeTags,
    contacts: &super::ReductionContacts,
) -> Result<Claims, BooleanError> {
    let refuse = |why, tag: &NodeTag| BooleanError::NodeUnbuilt {
        a_face: tag.a_face,
        b_face: tag.b_face,
        why,
    };
    type Gathered = (
        std::collections::BTreeSet<NodeTag>,
        Vec<(Operand, VertexKey)>,
    );
    let mut gathered: Vec<Gathered> = Vec::new();
    for (&site, at) in tags {
        let (mut all, mut sites) = (at.clone(), vec![site]);
        let (joined, apart): (Vec<Gathered>, Vec<Gathered>) = gathered
            .into_iter()
            .partition(|(theirs, _)| theirs.iter().any(|t| at.contains(t)));
        for (theirs, their_sites) in joined {
            all.extend(theirs);
            sites.extend(their_sites);
        }
        gathered = apart;
        gathered.push((all, sites));
    }
    gathered.sort();
    let mut claims = Claims::default();
    for (k, (tags, sites)) in gathered.into_iter().enumerate() {
        let Some(lead) = tags.first() else {
            continue;
        };
        let site = |operand: Operand| {
            let mut at = sites.iter().filter(|s| s.0 == operand).map(|s| s.1);
            match (at.next(), at.next()) {
                (site, None) => Ok(site),
                (_, Some(_)) => Err(refuse(super::NodeWhy::TwoVertices(operand), lead)),
            }
        };
        let sites = (site(Operand::A)?, site(Operand::B)?);
        claims.of.extend(sites.0.map(|v| ((Operand::A, v), k)));
        claims.of.extend(sites.1.map(|v| ((Operand::B, v), k)));
        claims.groups.push(NodeGroup { tags, sites });
    }
    let group = |operand, vertex| {
        claims
            .of
            .get(&(operand, vertex))
            .map(|&k| (k, &claims.groups[k]))
    };
    for operand in Operand::BOTH {
        for c in contacts.on(operand) {
            let Some((_, at)) = group(operand, c.vertex) else {
                continue;
            };
            let held = at.tags.iter().find(|t| match operand {
                Operand::A => t.b_face == c.face,
                Operand::B => t.a_face == c.face,
            });
            if held.is_none()
                && let Some(lead) = at.tags.first()
            {
                return Err(refuse(super::NodeWhy::ContactsPastNode(operand), lead));
            }
        }
    }
    for c in contacts.vv() {
        match (group(Operand::A, c.a), group(Operand::B, c.b)) {
            (None, None) => {}
            (Some((i, _)), Some((j, _))) if i == j => {}
            (Some((_, at)), _) | (None, Some((_, at))) => {
                let operand = if group(Operand::A, c.a).is_some() {
                    Operand::A
                } else {
                    Operand::B
                };
                if let Some(lead) = at.tags.first() {
                    return Err(refuse(super::NodeWhy::ContactsPastNode(operand), lead));
                }
            }
        }
    }
    Ok(claims)
}

/// **Every node of every equal cylinder pair of the two operands, and
/// every crossing tangency of a cone face's pair, built**
/// ([`super::vtxfac::mint_node`]), each with a site in each operand.
///
/// A node the sweep recorded a vertex at (`claims`) takes that vertex as
/// the operand's site, and the other operand's where it has one; an
/// operand with none there holds the node inside its face, the sweep's
/// own record of the vertex on it. Each of its arcs is read on the face
/// pair it leaves between, on that pair's own section value.
///
/// Every other node the values list is placed in its two faces of the
/// unmutated operands, over `pairs`, the face pairs of A's and B's
/// cylinder, cone and sphere faces whose boxes overlap ([`holds_nodes`]),
/// read where they form a node pair ([`NodePair`]): two cylinder walls,
/// every node; a cone face and a cylinder, cone or sphere face, each
/// crossing tangency (the apex is the pierce's). Definitely outside
/// either face it is no point of the pair's section there; inside both it
/// is minted with a ring vertex in each. One germ per arc end the value
/// lists, in the rays' turn, the germs' order metered at the section's
/// scale.
///
/// # Errors
///
/// [`BooleanError::NodeUnbuilt`] for a neutral point inside a face
/// ([`super::NodeWhy::Neutral`]), and for a node on the boundary of a face
/// that holds it with no vertex the sweep recorded there, or that a
/// face's trim cannot place, unless the other face holds it definitely
/// outside; a desync for a node whose arc ends are other than one along
/// each of its four rays, whose recorded vertices name faces no one
/// section holds, or of a node pair a glue door's table neither holds
/// nor read elsewhere ([`NodePair::mints`]'s too); the containment door's refusals;
/// [`super::vtxfac::mint_node`]'s. A pair whose reading refuses is
/// skipped here, not silently: a germ riding it refuses the reading's
/// refusal at the join's guard.
#[allow(clippy::too_many_arguments)]
pub(super) fn mint_nodes<T: Decide + crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (a, b): (&mut Body<T>, &mut Body<T>),
    (a_operand, b_operand): (&Body<T>, &Body<T>),
    pairs: &[crate::face_boxes::OfferedPair],
    (claims, line_sides, mints): (&Claims, &super::reduce::LineSides, &super::Mints),
    tips: &[crate::sector_shape::SlitTips; 2],
    band: Band,
    tol: Tol,
) -> Result<Vec<super::vtxfac::NodeOut<T>>, BooleanError> {
    use super::vtxfac::NodeSide;
    let desync = |what| BooleanError::JoinDesync { what };
    let mut out = Vec::new();
    // The component of a cap's pair with the other operand's wall that a
    // germ leaving the node along `dir` rides: the one the node lies on.
    // The operands as given hold no edge the sweep split, so a germ along
    // a piece is read along the edge it was cut from, on its carrier.
    let root = |operand, locus: super::Locus| {
        locus.edge().map_or(locus, |e| {
            super::sectors::germ_along(mints.root(operand, e))
        })
    };
    let trace = |(fa, fb), (la, lb), at| {
        super::join::germ_branch(
            sections,
            (a_operand, fa),
            (b_operand, fb),
            (root(Operand::A, la), root(Operand::B, lb)),
            at,
            band,
        )
    };
    let held_of = |fa, fb| match sections.held((a_operand, fa), (b_operand, fb)) {
        Some(Ok(held)) => Ok(held),
        _ => Err(desync("a node's face pair holds no section")),
    };
    for group in &claims.groups {
        let lead = *group.tags.first().ok_or(desync("a node no contact tags"))?;
        let held = held_of(lead.a_face, lead.b_face)?;
        // question-mark: not-a-search — mint_nodes reads every recorded node, and every arc of it
        // is built.
        let (_, node) = listed_node(held, lead.up, band)?;
        let faces = |of: fn(&NodeTag) -> crate::entity::FaceKey| {
            group
                .tags
                .iter()
                .map(of)
                .collect::<std::collections::BTreeSet<_>>()
        };
        let side = |site: Option<VertexKey>, faces: std::collections::BTreeSet<_>| match site {
            Some(v) => Ok(NodeSide::Site(v, faces)),
            // The sweep recorded the other operand's vertex inside this
            // face.
            None => match (faces.first(), faces.len()) {
                (Some(&face), 1) => Ok(NodeSide::Lone(face)),
                _ => Err(desync("a node inside two faces of one wall")),
            },
        };
        let sides = (
            side(group.sites.0, faces(|t| t.a_face))?,
            side(group.sites.1, faces(|t| t.b_face))?,
        );
        // The arc leaving the node along `ray`, between `fa` and `fb`:
        // the arc end that pair's own value lists along it.
        let arc = |ray: usize, (fa, fb): (crate::entity::FaceKey, crate::entity::FaceKey)| {
            let tag = group
                .tags
                .iter()
                .find(|t| (t.a_face, t.b_face) == (fa, fb))
                .ok_or(desync(
                    "a node's arc leaves between two faces the sweep read no crossing of",
                ))?;
            let held = held_of(fa, fb)?;
            // question-mark: not-a-search — mint_nodes reads every recorded node, and every arc of
            // it is built.
            let (n, here) = listed_node(held, tag.up, band)?;
            let listed = held
                .counted()
                .ok_or(desync("a section listing nodes counts no components"))?;
            let arcs = node_arcs(listed.iter().map(|c| c.shape), n)?;
            if (fa, fb) == (lead.a_face, lead.b_face) {
                return Ok(geom_brep::SectionPick::Component(arcs[ray]));
            }
            // Faces of one wall share its carrier, so this pair's value
            // lists the same node, its rays the same four: the one along
            // `ray`, the bisector pose's rays being square to each other.
            let along = node.rays()[ray];
            let mut same = (0..4).filter(|&j| {
                matches!(
                    crate::validate::decide(
                        NodeUnraisedRead::Ray,
                        geom_core::Margin::levered(along.dot(here.rays()[j]), held.lever()),
                        band,
                    ),
                    Ok(geom_core::Sign::Positive)
                )
            });
            match (same.next(), same.next()) {
                (Some(j), None) => Ok(geom_brep::SectionPick::Component(arcs[j])),
                _ => Err(desync(
                    "two face pairs of one wall pair list a node with other rays",
                )),
            }
        };
        out.push(super::vtxfac::mint_node(
            (&mut *a, &mut *b),
            sides,
            tips,
            node,
            (&arc, &trace, (line_sides, mints)),
            held.lever(),
            band,
            tol,
        )?);
    }
    for &(place, (fa, fb)) in pairs {
        let kinds = (
            a_operand.proven_face(fa).expect_described().kind(),
            b_operand.proven_face(fb).expect_described().kind(),
        );
        let Some(pair) = NodePair::of(kinds) else {
            continue;
        };
        let mut examine = || {
            let mut read = CandidateRead::Clear;
            // A refused section mints no node here and pre-empts nothing: the
            // pair keeps the route its germs take, and a germ that rides it
            // reads the same refusal at the join (`join::cylinder_read`,
            // `join::germ_branch`), so no node of a pair the boolean builds
            // goes unminted. The table holds every pair of served faces whose
            // boxes overlap at the sweep's pad (`glue::section_door`), the
            // boxes `pairs` was read at, or keeps the key of one the value
            // reads elsewhere (a closed form, or none), so a pair a glue
            // door's table neither holds nor read elsewhere is a desync; a
            // sweep-only door's table holds none and mints no node.
            let held = match sections.held((a_operand, fa), (b_operand, fb)) {
                Some(Ok(held)) => held,
                Some(Err(why)) => return Ok(super::section_table::sectionless(why)),
                None if sections.read_elsewhere((a_operand, fa), (b_operand, fb)) => {
                    return Ok(read);
                }
                None if !sections.unheld_is_desync() => return Ok(read),
                None => {
                    return Err(desync(
                        "two overlapping faces of a node pair the section table does not hold",
                    ));
                }
            };
            if held.nodes().is_empty() || !pair.mints(held)? {
                return Ok(read);
            }
            let listed = held
                .counted()
                .ok_or(desync("a section listing nodes counts no components"))?;
            let planes = planes_of(held);
            for (n, node) in held.nodes().iter().enumerate() {
                let arcs = node_arcs(listed.iter().map(|c| c.shape), n)?;
                // A node the sweep recorded a vertex at is minted above.
                if let Some(planes) = planes {
                    let tag = NodeTag {
                        a_face: fa,
                        b_face: fb,
                        // question-mark: not-a-search — every node of the pair is minted or passed over by its own reading.
                        up: node_side(planes, node.point, band)?,
                    };
                    if claims.groups.iter().any(|g| g.tags.contains(&tag)) {
                        read = CandidateRead::Stands;
                        continue;
                    }
                }
                let place = match pair {
                    NodePair::Meridian => placed_neutral,
                    NodePair::Walls | NodePair::Cone => placed,
                };
                // question-mark: not-a-search — every node of the pair is minted or passed over by its own reading.
                let here = (
                    place((Operand::A, a_operand), fa, node.point, band)?,
                    place((Operand::B, b_operand), fb, node.point, band)?,
                );
                match here {
                    (Placed::Out, _) | (_, Placed::Out) => continue,
                    // A rim of each face runs through the point, and what
                    // the bodies do along it is the glue door's.
                    (
                        Placed::Unbuilt(super::NodeWhy::UntaggedBoundary(_)),
                        Placed::Unbuilt(super::NodeWhy::UntaggedBoundary(_)),
                    ) if pair == NodePair::Meridian => continue,
                    (Placed::In, _) | (_, Placed::In) if pair == NodePair::Meridian => {
                        return Err(BooleanError::NodeUnbuilt {
                            a_face: fa,
                            b_face: fb,
                            why: super::NodeWhy::Neutral,
                        });
                    }
                    (Placed::In, Placed::In) => {}
                    (Placed::Unbuilt(why), _) | (_, Placed::Unbuilt(why)) => {
                        return Err(BooleanError::NodeUnbuilt {
                            a_face: fa,
                            b_face: fb,
                            why,
                        });
                    }
                }
                read = CandidateRead::Stands;
                out.push(super::vtxfac::mint_node(
                    (&mut *a, &mut *b),
                    (NodeSide::Lone(fa), NodeSide::Lone(fb)),
                    tips,
                    node,
                    (
                        &|ray: usize, _| Ok(geom_brep::SectionPick::Component(arcs[ray])),
                        &trace,
                        (line_sides, mints),
                    ),
                    held.lever(),
                    band,
                    tol,
                )?);
            }
            Ok(read)
        };
        try_candidate(super::NODE_PAIRS, place, || {
            examine().map(|read| (read, ()))
        })?;
    }
    Ok(out)
}

/// [`mint_joints`]' face pairs.
pub(super) const JOINT_PAIRS: geom_core::k_stats::SearchSite = geom_core::k_stats::SearchSite::new(
    "bool_joint_pairs",
    "the face pairs with a spline wall whose boxes meet, read for their sections' joints",
);

/// Whether a face's surface may stand in a pair whose section lists
/// joints: a spline wall, or a partner whose section with one is read.
pub(super) fn holds_joints<T: Decide>(s: &geom::Surface<T>) -> bool {
    is_spline(s.kind()) || geom_brep::pair_section::builds(s.kind(), geom::SurfaceKind::Nurbs)
}

fn is_spline(kind: geom::SurfaceKind) -> bool {
    matches!(kind, geom::SurfaceKind::Nurbs | geom::SurfaceKind::Approx)
}

/// **Every joint of the two operands' sections that lies inside both its
/// faces, minted** ([`super::vtxfac::mint_joint`]), over `pairs`, the face
/// pairs whose boxes overlap ([`holds_joints`]). The section runs on
/// through a joint, on a seam of a wall's chart where the wall may have no
/// edge, so no crossing marks it and the arcs on its two sides would find
/// no germ there. Definitely outside either face it is no point of the
/// pair's section there, and on an edge or a vertex of either the sweep's
/// own site stands at it.
///
/// A section with no such joint is not read for them, and so not marched
/// here: one of walls that close in no channel, and one the two faces' own
/// reading clears ([`super::faces_first::clears`]). A section that passed
/// through a seam inside both faces would cross a side of the chart that
/// does not bound the wall's face, which leaves the pair uncleared. The
/// interior-loop guard asks `clears` of the pair again
/// (`ops::pair_verdict`): of the same two operands at the same band, neither
/// of them the copy that is minted in, so the two answers are one.
///
/// A joint in the band of a face's boundary has no placement and is minted
/// nowhere here: it is returned with its refusals ([`UnplacedJoint`]), which
/// stand where a chord wants it ([`refuse_wanted`]). Whether one does is read
/// off the germs, and a vertex pair's are minted after these.
///
/// # Errors
///
/// [`BooleanError::NodeUnbuilt`] for a point on the seam inside both faces
/// whose arc ends are not joined ([`geom_brep::Unjoined`]), and for a
/// joint that a face's trim cannot place, unless the other face does not
/// hold it; and [`super::vtxfac::mint_joint`]'s. A pair whose section refuses is
/// skipped: a germ riding it refuses the same at the join, and a loop of
/// it inside both faces, which no germ rides, is the interior-loop guard's
/// to refuse (`ops::pair_verdict`).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a joint's placement in each face, spliced where it answers; a refusal is superseded where the other face does not hold the joint, and where no chord wants it"
)]
pub(super) fn mint_joints<T: Decide + crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (a, b): (&mut Body<T>, &mut Body<T>),
    (a_indexed, b_indexed): (
        &crate::face_boxes::Indexed<'_, T>,
        &crate::face_boxes::Indexed<'_, T>,
    ),
    pairs: &[crate::face_boxes::OfferedPair],
    band: Band,
    tol: Tol,
) -> Result<JointsOut<T>, BooleanError> {
    let (a_operand, b_operand) = (a_indexed.body(), b_indexed.body());
    let mut out = Vec::new();
    let mut unplaced = Vec::new();
    for &(place, (fa, fb)) in pairs {
        let rows = (
            super::ops::FaceRow::of(a_indexed, fa),
            super::ops::FaceRow::of(b_indexed, fb),
        );
        let walls = [
            rows.0.surface().spline_chart(),
            rows.1.surface().spline_chart(),
        ];
        if walls.iter().all(Option::is_none) {
            continue;
        }
        let mut examine = || {
            let closes = |net| geom_brep::curve_face::spline_face::ClosedIn::of(net, band).any();
            if !walls.into_iter().flatten().any(closes)
                || super::faces_first::clears((a_operand, &rows.0), (b_operand, &rows.1), band)
            {
                return Ok(CandidateRead::Clear);
            }
            let section = match sections.listed((a_operand, fa), (b_operand, fb)) {
                Some(Ok(section)) => section,
                Some(Err(_)) => return Ok(CandidateRead::Unread),
                None => return Ok(CandidateRead::Clear),
            };
            let mut read = CandidateRead::Clear;
            for joint in section.joints() {
                let refuse = |why| {
                    Err(BooleanError::NodeUnbuilt {
                        a_face: fa,
                        b_face: fb,
                        why,
                    })
                };
                let placed = [((Operand::A, a_operand), fa), ((Operand::B, b_operand), fb)]
                    .map(|(of, face)| sealed(|| joint_in(of, face, joint.point, band)));
                // Either face without it settles the point, whatever the
                // other reads.
                if placed.iter().any(|h| matches!(h.look(), Ok(InJoint::Not))) {
                    for one in placed {
                        let _settled = one.splice_where(Result::is_ok);
                    }
                    continue;
                }
                if let Ok(ends) = &joint.joined
                    && placed.iter().any(|h| h.look().is_err())
                {
                    read = CandidateRead::Unread;
                    unplaced.push(UnplacedJoint {
                        faces: (fa, fb),
                        ends: *ends,
                        placed,
                    });
                    continue;
                }
                let mut normals = [None; 2];
                for (normal, stands) in normals.iter_mut().zip(placed) {
                    match stands.splice()? {
                        InJoint::In(n) => *normal = Some(n),
                        InJoint::Unplaced(why) => return refuse(why),
                        InJoint::Not => {}
                    }
                }
                let [Some(n_a), Some(n_b)] = normals else {
                    continue;
                };
                let ends = match &joint.joined {
                    Ok(ends) => ends,
                    Err(why) => return refuse(super::NodeWhy::SeamUnjoined(*why)),
                };
                read = CandidateRead::Stands;
                out.push(super::vtxfac::mint_joint(
                    (&mut *a, &mut *b),
                    (fa, fb),
                    (joint.point, ends),
                    [n_a, n_b],
                    section.lever(),
                    band,
                    tol,
                )?);
            }
            Ok(read)
        };
        try_candidate(JOINT_PAIRS, place, || examine().map(|read| (read, ())))?;
    }
    Ok((out, unplaced))
}

/// What [`mint_joints`] leaves: each joint minted, and those unplaced.
type JointsOut<T> = (Vec<super::vtxfac::NodeOut<T>>, Vec<UnplacedJoint<T>>);

/// A joint that a face's boundary leaves unplaced ([`mint_joints`]).
pub(super) struct UnplacedJoint<T: Decide> {
    /// The pair, A's face and B's.
    faces: (crate::entity::FaceKey, crate::entity::FaceKey),
    /// The arc ends joined there.
    ends: geom_brep::JoinedEnds<T>,
    /// Its placement in each face, off the record until a chord wants it.
    placed: [geom_core::k_stats::Sealed<Result<InJoint<T::Value>, BooleanError>>; 2],
}

/// **Refuses the first joint of `unplaced` that a chord wants**, by its
/// placement, once every germ is minted: a chord wants a joint where it ends
/// there, or runs through it from the one arc onto the other
/// ([`no_chord_reaches`]). One that no chord wants needs no vertex, wherever
/// the boundary stands to it, and its placement is no reading of the
/// Boolean's.
///
/// # Errors
///
/// The placement's refusal; a germ's site or its section, unread.
pub(super) fn refuse_wanted<T: Decide + crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (a, b): (&Body<T>, &Body<T>),
    germs: &[super::BoolNullEdgeRecord<T>],
    unplaced: Vec<UnplacedJoint<T>>,
    band: Band,
) -> Result<(), BooleanError> {
    for joint in unplaced {
        let wanted = !no_chord_reaches(sections, (a, b), germs, &joint, band)?;
        for placed in joint.placed {
            let read = placed.splice_where(|read| wanted || read.is_ok());
            if wanted {
                read?;
            }
        }
    }
    Ok(())
}

/// **Whether the germs show that no chord reaches the joint**: on one of its
/// two arcs the germ nearest it leaves away from it, and on neither does one
/// leave toward it.
///
/// The section goes in or out of the two faces only at a site, and a chord
/// through the joint would have to be on both its arcs, so one arc whose
/// nearest germ leaves away clears it. Between the joint and the first site
/// on an arc the section is inside both faces throughout or nowhere. A germ
/// there that leaves away from the joint has the chord on its far side, so
/// the stretch up to the joint is outside, and the joint with it; the other
/// arc's stretch from the joint is then outside too, up to a site whose germ
/// leaves away. A germ toward the joint has a chord that ends there. With no
/// germ on either arc the section passes whole, inside or out, and this says
/// nothing. Two sites that are not told apart along the arc
/// read as the one nearer that leaves toward the joint. No body known
/// reaches that: two sites of one face so near refuse the crossing pass first,
/// one read in the band of the other's vertex.
///
/// **What catches a joint wrongly cleared** is the join: it pairs a chord's
/// ends on one arc and never past the arc's end, so the ends of a chord that
/// runs through the joint are left over and refuse (`UnpairedLooseEnds`). A
/// mistake here is a refusal and no wrong body.
fn no_chord_reaches<T: Decide + crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (a, b): (&Body<T>, &Body<T>),
    germs: &[super::BoolNullEdgeRecord<T>],
    joint: &UnplacedJoint<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    let (fa, fb) = joint.faces;
    let Some(Ok(section)) = sections.carried((a, fa), (b, fb)) else {
        return Ok(false);
    };
    // Each arc's germs: the place of each, and whether it leaves toward the
    // joint. Both operands hold each germ, at one site.
    let mut on_arcs: [Vec<(T, bool)>; 2] = [Vec::new(), Vec::new()];
    let here = (germs.iter())
        .filter(|r| r.operand == Operand::A)
        .flat_map(|r| &r.germs)
        .filter(|g| (g.a_face, g.b_face) == (fa, fb));
    for germ in here {
        let geom_brep::SectionPick::Component(_) = germ.branch else {
            return Ok(false);
        };
        let site = a
            .half_edge_start_point(germ.he)
            .ok_or(BooleanError::JoinDesync {
                what: "germ site has no point",
            })?;
        // question-mark: not-a-search — the nearest is asked of every germ of the pair.
        let (foot, up) = super::join::carried_foot((sections, a, b), section, (germ, site), band)?;
        for (on_arc, (component, end)) in on_arcs.iter_mut().zip(joint.ends.ends) {
            if component == foot.component {
                on_arc.push((foot.t, up == (end == SpanEnd::End)));
            }
        }
    }
    let mut away = false;
    for (on_arc, (component, end)) in on_arcs.into_iter().zip(joint.ends.ends) {
        if on_arc.is_empty() {
            continue;
        }
        let c = &section.components()[component];
        // question-mark: not-a-search — each arc must show no germ toward the joint, so both are read.
        let speed = super::join::FootSpeed::of(c.carrier(), c.span(), band)?;
        let cmp = |&(x, _): &(T, bool), &(y, _): &(T, bool)| {
            let past = match end {
                SpanEnd::Start => x - y,
                SpanEnd::End => y - x,
            };
            let past = Margin::metered(past, speed.between(x, y));
            decide(super::GermJoinRead::FootAhead, past, band).map_err(|why| {
                Undecided::of(why.erased()).map(|_| Box::new(BooleanError::from(why)))
            })
        };
        // Free of nothing: of two that are tied, one that leaves toward the
        // joint is the answer.
        let toward = match argmin_decided(on_arc, cmp, FreeOf::Nothing) {
            Ok(nearest) => nearest.is_some_and(|(_, toward)| toward),
            Err(unpicked) => match unpicked.carried() {
                Ok(refused) => return Err(*refused),
                Err(Uncarried::Tied(tied)) => tied.iter().any(|&(_, toward)| toward),
                Err(Uncarried::Cyclic) => {
                    unreachable!("one parameter's difference ranks in no cycle")
                }
            },
        };
        if toward {
            return Ok(false);
        }
        away = true;
    }
    Ok(away)
}

/// Where a joint stands to one face ([`mint_joints`]).
enum InJoint<V: geom_core::Real> {
    /// Outside the face, or on its boundary, where the sweep has its site.
    Not,
    /// Inside it, where the face's outward normal is this.
    In(geom_core::Vec3<V>),
    /// The face's trim gives it no verdict.
    Unplaced(super::NodeWhy),
}

/// [`InJoint`] of the joint at `point` and `face`, a spline's normal read
/// at the foot its placement read the point at.
fn joint_in<T: geom_brep::ScalarLanes>(
    (operand, body): (Operand, &Body<T>),
    face: crate::entity::FaceKey,
    point: geom_core::Point3<T>,
    band: Band,
) -> Result<InJoint<T::Value>, BooleanError> {
    // Its section put it on both carriers, so a plane is not asked again.
    let (placed, _, foot) = crate::contain::placement_unheld(body, face, point, band)
        .map_err(|e| super::reduce::esc(e, operand, face))?;
    let normal = || -> Result<_, BooleanError> {
        let gone = BooleanError::JoinDesync {
            what: "a face a joint stands in no longer resolves",
        };
        if let Some(uv) = foot.map(|f| f.uv) {
            use crate::face_normal::SplineNormalError;
            return match crate::face_normal::spline_outward_normal_at(body, face, uv, point, band) {
                Ok(n) => Ok(n.vec()),
                Err(SplineNormalError::At(why)) => {
                    Err(BooleanError::of_pierced_normal(why, operand, face))
                }
                Err(_) => Err(gone),
            };
        }
        match crate::face_normal::face_outward_normal_or_why(body, face, point, band) {
            Ok(Ok(n)) => Ok(n.vec().map(geom_core::Real::without_tangent)),
            Ok(Err(why)) => Err(BooleanError::of_declined_normal(operand, face, why, gone)),
            Err(why) => Err(BooleanError::of_pierced_normal(why, operand, face)),
        }
    };
    Ok(match placed {
        CurvedPlacement::Trim(Some(FaceContainment::In)) => InJoint::In(normal()?),
        CurvedPlacement::Trim(Some(
            FaceContainment::Out | FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_),
        )) => InJoint::Not,
        CurvedPlacement::Trim(None) => InJoint::Unplaced(super::NodeWhy::Unplaced(operand)),
        CurvedPlacement::OffCarrier => {
            return Err(BooleanError::JoinDesync {
                what: "a joint of a pair's section reads off a face it lies on",
            });
        }
    })
}

/// **The component leaving the node `n` along each of its rays**, in
/// their turn ([`geom_brep::SectionNode::ray_index`]): the arc ends the
/// value lists there, one per ray.
///
/// # Errors
///
/// A desync where a ray has no arc end, or two.
fn node_arcs(
    shapes: impl IntoIterator<Item = geom_brep::ComponentShape>,
    n: usize,
) -> Result<[usize; 4], BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let mut rays = [None; 4];
    for (k, shape) in shapes.into_iter().enumerate() {
        let geom_brep::ComponentShape::Open { ends } = shape else {
            continue;
        };
        for end in ends.nodes.both().into_iter().flatten() {
            if end.node != n {
                continue;
            }
            if rays[end.ray()].replace(k).is_some() {
                return Err(desync("two arcs leave a node along one ray"));
            }
        }
    }
    match rays {
        [Some(r0), Some(r1), Some(r2), Some(r3)] => Ok([r0, r1, r2, r3]),
        _ => Err(desync("a node is listed with other than four arc ends")),
    }
}

/// One bisector plane of an equal cylinder pair with meeting axes:
/// through the axes' meeting point, with a unit normal.
pub(super) type Bisector<T> = (geom_core::Point3<T>, geom_core::Vec3<T>);

/// **The bisector planes of the pair `wall`, a cylinder wall of `x`,
/// makes with `face` of `y`**, normal to `â₁ − â₂` first, then
/// `â₁ + â₂`: on either wall the other's residual is the product of the
/// two planes' distances (`reduce::factored_crossing`). `None` where the
/// pair's section, held by the operation's table, is not the bisector
/// pose, or refused.
pub(super) fn bisectors<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (x, x_is, wall): (&Body<T>, Operand, crate::entity::FaceKey),
    (y, face): (&Body<T>, crate::entity::FaceKey),
) -> Result<Option<[Bisector<T>; 2]>, BooleanError> {
    let is_wall = |b: &Body<T>, f| is_wall(b.proven_face(f).expect_described());
    if !is_wall(x, wall) || !is_wall(y, face) {
        return Ok(None);
    }
    let (on_x, on_y) = ((x, wall), (y, face));
    let held = match x_is {
        Operand::A => sections.held(on_x, on_y),
        Operand::B => sections.held(on_y, on_x),
    };
    // A refused section is no bisector pair here: the pair keeps the
    // quadric's route, whose own reads then decide or refuse it, as the
    // node pass skips such a pair. Two walls an edge of one crosses the
    // other at overlap, so a glue door's table holds them: one it does
    // not is a desync. A sweep-only door's table holds none, and its
    // crossing keeps the quadric's route.
    match held {
        Some(Ok(held)) => Ok(planes_of(held)),
        Some(Err(_)) => Ok(None),
        None if !sections.unheld_is_desync() => Ok(None),
        None => Err(BooleanError::JoinDesync {
            what: "two cylinder walls a crossing meets the section table does not hold",
        }),
    }
}

/// **A node the sweep found an edge or a vertex at**: the face pair, A's
/// wall face then B's, and which of the pair's two nodes, by the side of the
/// axes' meeting point it stands on along the bisector planes' common
/// line ([`node_side`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct NodeTag {
    pub a_face: crate::entity::FaceKey,
    pub b_face: crate::entity::FaceKey,
    pub up: bool,
}

/// **Which node a point on both bisector planes stands at**: whether it
/// lies along `n̂₀ × n̂₁` from the axes' meeting point (`true`) or against
/// it. The planes meet in the line through that point along `n̂₀ × n̂₁`,
/// which leaves the walls at the two nodes, a radius either side.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where the point reads at the
/// meeting point, which lies on neither wall.
fn node_side<T: Decide>(
    [(centre, n0), (_, n1)]: [Bisector<T>; 2],
    p: geom_core::Point3<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    use geom_core::{Margin, Sign};
    match crate::validate::decide(
        NodeUnraisedRead::Side,
        Margin::of((p - centre).dot(n0.cross(n1))),
        band,
    ) {
        Ok(Sign::Positive) => Ok(true),
        Ok(Sign::Negative) => Ok(false),
        Ok(Sign::Zero) | Err(_) => Err(BooleanError::ClassificationInvariant {
            what: "a point on both bisector planes of an equal cylinder pair reads at the axes' \
                   meeting point",
        }),
    }
}

/// The bisector planes of a held section's pose, where it is the
/// bisector one ([`bisectors`]' order).
fn planes_of<T: crate::props::AtRestPolicy>(
    held: &geom_brep::PairSection<T>,
) -> Option<[Bisector<T>; 2]> {
    match held.pose() {
        geom_brep::PairPose::CylinderCylinder(pose) => pose
            .bisector_planes()
            .map(|(centre, [n1, n2])| [(centre, n1), (centre, n2)]),
        _ => None,
    }
}

/// The node on the `up` side among those `held` lists ([`node_side`]),
/// with its index.
fn listed_node<T: Decide + crate::props::AtRestPolicy>(
    held: &geom_brep::PairSection<T>,
    up: bool,
    band: Band,
) -> Result<(usize, &geom_brep::SectionNode<T>), BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let planes = planes_of(held).ok_or(desync(
        "a node is read on a pair that is not the bisector pose",
    ))?;
    for (n, node) in held.nodes().iter().enumerate() {
        // question-mark: which — names which listed node stands on a side of the axes' meeting
        // point, a radius off it; it refuses only an invariant, no band reading.
        if node_side(planes, node.point, band)? == up {
            return Ok((n, node));
        }
    }
    Err(desync(
        "a crossing at a node the section's value does not list",
    ))
}

/// **The node of the pair `wall` of `x` makes with `face` of `y` that
/// `p`, a point on both bisector planes, stands at**: its tag and the
/// point the section value lists for it.
///
/// # Errors
///
/// [`node_side`]'s; a desync where the pair is not the bisector pose or
/// its value lists no node on `p`'s side.
pub(super) fn node_at<T: Decide + crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (x, x_is, wall): (&Body<T>, Operand, crate::entity::FaceKey),
    (y, face): (&Body<T>, crate::entity::FaceKey),
    p: geom_core::Point3<T>,
    band: Band,
) -> Result<(NodeTag, geom_core::Point3<T>), BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let (on_a, on_b) = match x_is {
        Operand::A => ((x, wall), (y, face)),
        Operand::B => ((y, face), (x, wall)),
    };
    let Some(Ok(held)) = sections.held(on_a, on_b) else {
        return Err(desync("a bisector pair's section is not held"));
    };
    let planes = planes_of(held).ok_or(desync(
        "a node is read on a pair that is not the bisector pose",
    ))?;
    let up = node_side(planes, p, band)?;
    let (_, node) = listed_node(held, up, band)?;
    let tag = NodeTag {
        a_face: on_a.1,
        b_face: on_b.1,
        up,
    };
    Ok((tag, node.point))
}

/// **A face's sense at a point of it where it is tangent to its
/// partner**: whether its outward normal `n` there points along `normal`
/// (`true`) or against it, `normal` unit, the margin levered at `arm`.
/// The one reading of the fact: at a node, `normal` is the node's common
/// normal and `arm` the section's scale (the node pass, whose faces are
/// cylinder walls, cone sides and spheres, [`holds_nodes`]); at a pierce
/// of a cylinder wall,
/// the radial, the point less its foot on the axis, at the wall's radius
/// (the pierce: `true` where the wall bounds a rod, `false` a bore).
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where the two read square,
/// which a face tangent to its partner there never does (`n` is
/// `±normal`, the margin `±arm`); an undecided margin escalates
/// [`super::Coincide::Sectors`].
pub(super) fn wall_sense<T: Decide>(
    n: geom_core::Vec3<T>,
    normal: geom_core::Vec3<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    use geom_core::{Margin, Sign};
    match crate::validate::decide(
        NodeRead::WallSense,
        Margin::levered(n.dot(normal), arm),
        band,
    ) {
        Ok(Sign::Positive) => Ok(true),
        Ok(Sign::Negative) => Ok(false),
        Ok(Sign::Zero) => Err(BooleanError::ClassificationInvariant {
            what: "a face reads its outward normal square to its partner's",
        }),
        Err(undecided) => Err(undecided.into()),
    }
}

/// **The pierced wall's datum at a pierce point `p` on the bisector plane
/// `plane`** (its index in [`bisectors`]' order, the plane whose factor
/// the sweep found the pierce a root of), for what lies on the piercing
/// wall: that plane's unit
/// normal, signed to point the way the pierced face's outward normal
/// does. On the piercing wall the pierced wall's residual is `±c·d₀·d₁`
/// (`c > 0`, `+` where A pierces), so at `p`, where the branch's
/// distance `dᵢ` is zero, it grows along `±sign(dⱼ)·n̂ᵢ` across the
/// plane: a product of decided signs. `faces` are A's and B's.
///
/// `Ok(None)` keeps the tangent plane: a pair whose named plane `p` lies
/// definitely off, a sector on another wall of the piercing body than
/// the one the sweep read the pierce against (three equal walls meeting
/// at a vertex): `p`, on both of that pair's walls, lies on one of its
/// planes, and a record naming the other reads it off that one, so the
/// record says nothing of that pair.
///
/// # Errors
///
/// - [`BooleanError::NodeUnbuilt`] (`GermOnNode`) where `p` lies on both
///   planes, a node of the pair;
/// - either plane distance in band escalates
///   [`super::Coincide::VertexOnCurvedFace`], the sweep's own decision of it;
/// - the pierced wall's sense, as [`wall_sense`] refuses it;
/// - [`BooleanError::ClassificationInvariant`] for a pierced surface
///   that is no cylinder, which [`bisectors`] never serves.
#[allow(clippy::too_many_arguments)]
pub(super) fn bisector_datum<T: Decide>(
    planes: [Bisector<T>; 2],
    plane: usize,
    (piercing, faces): (Operand, (crate::entity::FaceKey, crate::entity::FaceKey)),
    p: geom_core::Point3<T>,
    (pierced, n_pierced): (&geom::Surface<T>, geom_brep::OutwardNormal<T::Value>),
    band: Band,
) -> Result<Option<geom_brep::OutwardNormal<T>>, BooleanError> {
    use geom_core::{Margin, Sign};
    let (on, other) = match plane {
        0 => (planes[0], planes[1]),
        1 => (planes[1], planes[0]),
        _ => {
            return Err(BooleanError::ClassificationInvariant {
                what: "a pierce's recorded bisector plane is neither of its pair's two",
            });
        }
    };
    let side = |(origin, normal): Bisector<T>| {
        crate::validate::decide(
            FactoredCrossingRead::PlaneSide,
            Margin::of(geom::plane_offset(origin, normal, p)),
            band,
        )
        .map_err(|undecided| BooleanError::with_read(undecided, None))
    };
    if side(on)? != Sign::Zero {
        return Ok(None);
    }
    let other = match side(other)? {
        sign @ (Sign::Positive | Sign::Negative) => sign,
        Sign::Zero => {
            return Err(BooleanError::NodeUnbuilt {
                a_face: faces.0,
                b_face: faces.1,
                why: super::NodeWhy::GermOnNode,
            });
        }
    };
    let &geom::Surface::Cylinder {
        frame: carrier_frame,
        ..
    } = pierced
    else {
        return Err(BooleanError::ClassificationInvariant {
            what: "an equal cylinder pair's pierced face is no cylinder",
        });
    };
    let (origin, axis) = (carrier_frame.origin(), carrier_frame.axis_unit());
    // The pierced wall's residual grows radially, away from its axis.
    let radial = geom::Line { origin, dir: axis }.offset(p);
    let (radial_hat, _) = radial.direction_and_length();
    let outward = wall_sense(
        n_pierced.vec(),
        radial_hat.map(geom_core::Real::without_tangent),
        geom_brep::uniform_curvature_arm(pierced).projected(),
        band,
    )?;
    let grows = (other == Sign::Positive) == (piercing == Operand::A);
    Ok(Some(geom_brep::OutwardNormal::from_chart(
        on.1,
        geom_brep::FaceSense::of_same_sense(grows == outward),
    )))
}

/// A face pair, operand `A`'s face first: each face with its body.
pub(super) type FacePair<'b, T> = (
    (&'b Body<T>, crate::entity::FaceKey),
    (&'b Body<T>, crate::entity::FaceKey),
);

/// **The node a cone's apex on a face of the other operand is** (a curved
/// face, or a plane cutting the cone in two generators through the apex)
/// in a face pair's carried section: the section and the node's index,
/// where the section reads the apex at one of its nodes (C5: the apex is
/// a node where the cone's quadratic form on the partner's tangent plane
/// is indefinite). `None` where no node of a carried section lists it,
/// which the pierce refuses typed: the section lists the apex as a touch
/// (`NoCarrier::ApexTouch`, the form definite there) or reads it on a
/// component (a sphere centred on the cone's axis through its apex, held
/// through its door, `geom_brep::ClosedDoor::on_the_value`, lists the
/// apex as a touch); or the table holds no section of the pair because
/// the value reads it elsewhere and its door lists nothing
/// ([`super::section_table::SectionTable::read_elsewhere`]: two cones
/// through one apex), or because no glue door read the table.
///
/// # Errors
///
/// The table's refusal of the pair, carried; the site's reading; a
/// desync where a glue door's table holds no section of the pair and
/// read it nowhere else.
pub(super) fn apex_node<'s, T: Decide + crate::props::AtRestPolicy>(
    sections: &'s super::section_table::SectionTable<T>,
    ((body_a, face_a), (body_b, face_b)): FacePair<'_, T>,
    apex: geom_core::Point3<T>,
    band: Band,
) -> Result<Option<(&'s geom_brep::CarriedSection<T>, usize)>, BooleanError> {
    use super::section_table::Uncarried;
    use geom_brep::pair_section::{CarryError, CarryRefusal, NoCarrier};
    let (a, b) = ((body_a, face_a), (body_b, face_b));
    let section = match sections.carried(a, b) {
        None if sections.read_elsewhere(a, b) || !sections.unheld_is_desync() => {
            return Ok(None);
        }
        None => {
            return Err(BooleanError::JoinDesync {
                what: "a cone's apex on a curved face whose pair the section table does not hold",
            });
        }
        // The cone has one apex, so the touch the section lists is this
        // one, and it carries no component.
        Some(Err(Uncarried::Carry(CarryError::Refused(CarryRefusal::Unminted(
            NoCarrier::ApexTouch,
        ))))) => return Ok(None),
        Some(Err(why)) => return Err(super::join::faces_section_unbuilt(why, a, b)),
        Some(Ok(section)) => section,
    };
    let refused = super::join::carried_site_refusal((sections, section), a, b, band);
    Ok(match section.site(apex, band).map_err(refused)? {
        geom_brep::SiteReading::AtNode(n) => Some((section, n)),
        geom_brep::SiteReading::OnArc(_) | geom_brep::SiteReading::AtJoint(_) => None,
    })
}

/// **The arc a germ leaving a cone's apex along `dir` rides**, and the
/// ray it leaves along, where the apex is node `n` of `section`
/// ([`apex_node`]), a face pair's carried section on a face of the other
/// operand (C5: a germ leaving a node is minted from its arc end). The node's null lines are the two rulings in the partner's
/// tangent plane, and each of its four rays is the end of one listed
/// arc (both nappes: the ball the section is read over holds the apex).
/// `dir` is the pierce's own reading of the ruling in its sector
/// (`chord_join::apex_section_ruling`, the tangent plane through the
/// apex), and names the ray it runs along, decided at `arm`
/// ([`geom_brep::SectionNode::ray_running`]).
///
/// # Errors
///
/// [`BooleanError::Escalated`] on [`super::Coincide::Sectors`] where a
/// ray reading is in band; a desync where the node's arc ends are other
/// than one per ray, or `dir` runs along two of its rays or none.
pub(super) fn apex_arc<T: Decide>(
    (section, n): (&geom_brep::CarriedSection<T>, usize),
    dir: geom_core::Vec3<T::Value>,
    arm: geom_core::Lever<T::Value>,
    band: Band,
) -> Result<(geom_brep::SectionPick, geom_core::Vec3<T::Value>), BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let node = section
        .nodes()
        .get(n)
        .ok_or(desync("a cone's apex node is not in its section"))?;
    let arcs = node_arcs(section.components().iter().map(|c| c.shape), n)?;
    let j = node
        .ray_running(dir, arm, band)
        .map_err(|refused| match refused {
            geom_brep::SiteRefusal::Escalated(margin) => {
                super::refusal_routes::AskedReading::of_apex_node(&margin).raise()
            }
            geom_brep::SiteRefusal::Desync(what) => desync(what),
            geom_brep::SiteRefusal::Unwalked(_) => desync("a node's ray reading walks no piece"),
        })?
        .ok_or(desync(
            "a germ at a cone's apex runs along no ray of the node its pair lists",
        ))?;
    Ok((
        geom_brep::SectionPick::Component(arcs[j]),
        node.rays()[j].map(geom_core::Real::without_tangent),
    ))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{Operand, bisector_datum};
    use crate::entity::FaceKey;

    /// Two unit walls, A's about `ẑ` and B's about `ŷ`, meeting at the
    /// origin: on A's wall B's residual is `z² − y² = 2·d₀·d₁`, `d₀` the
    /// distance from the `ẑ − ŷ` plane and `d₁` from the `ẑ + ŷ` one.
    fn pair() -> ([super::Bisector<f64>; 2], [geom::Surface<f64>; 2]) {
        let (a1, a2) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0));
        let o = Point3::new(0.0, 0.0, 0.0);
        let wall = |axis| geom::Surface::Cylinder {
            frame: geom::Frame::new(o, axis, Vec3::new(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        (
            [(o, (a1 - a2).normalize()), (o, (a1 + a2).normalize())],
            [wall(a1), wall(a2)],
        )
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The datum at `p`, a point of both walls, for `piercing`'s pierce
    /// of the other operand's wall, that wall bounding a rod or a bore.
    fn datum(
        plane: usize,
        piercing: Operand,
        rod: bool,
        p: Point3<f64>,
    ) -> Result<Option<Vec3<f64>>, crate::boolean::BooleanError> {
        let (planes, walls) = pair();
        let pierced = &walls[piercing.other().index()];
        let &geom::Surface::Cylinder { frame, .. } = pierced else {
            unreachable!()
        };
        let axis = frame.axis();
        let w = p - Point3::new(0.0, 0.0, 0.0);
        let radial = w - axis * w.dot(axis);
        let out =
            geom_brep::OutwardNormal::from_chart(radial, geom_brep::FaceSense::of_same_sense(rod));
        let faces = (FaceKey::default(), FaceKey::default());
        bisector_datum(planes, plane, (piercing, faces), p, (pierced, out), band())
            .map(|d| d.map(|d| d.vec()))
    }

    /// **The sign product.** At `p = (√0.99, 0.1, 0.1)`, on both walls and
    /// on the `ẑ − ŷ` plane with `d₁ > 0`, B's residual on A's wall grows
    /// along `+n̂₀ = (0, −1, 1)/√2` (`z² − y²` rises as `z` passes `y`),
    /// and A's on B's wall along `−n̂₀`. The datum points the way each
    /// pierced face's outward normal does: with the growth for a rod,
    /// against it for a bore.
    #[test]
    fn the_datum_points_as_the_pierced_residual_grows() {
        let p = Point3::new(0.99_f64.sqrt(), 0.1, 0.1);
        let n0 = Vec3::new(0.0, -1.0, 1.0) / 2.0_f64.sqrt();
        for (piercing, grows) in [(Operand::A, 1.0), (Operand::B, -1.0)] {
            for (rod, sense) in [(true, 1.0), (false, -1.0)] {
                let got = datum(0, piercing, rod, p).unwrap().unwrap();
                assert!(
                    (got - n0 * (grows * sense)).norm() < 1e-12,
                    "{piercing:?} piercing a {}: got {got:?}",
                    if rod { "rod" } else { "bore" }
                );
            }
        }
    }

    /// **A pierce no plane of its pair names keeps the tangent plane**: a
    /// record naming the plane `p` lies off (the record read against
    /// another pair) reads nothing; at a node, on both planes, the datum
    /// refuses as a node, never a guessed plane.
    #[test]
    fn a_pierce_no_plane_names_keeps_the_tangent_plane() {
        let p = Point3::new(0.99_f64.sqrt(), 0.1, 0.1);
        assert!(
            datum(1, Operand::A, true, p).unwrap().is_none(),
            "a record naming the plane the pierce lies off"
        );
        let node = Point3::new(1.0, 0.0, 0.0);
        assert!(
            matches!(
                datum(0, Operand::A, true, node),
                Err(crate::boolean::BooleanError::NodeUnbuilt {
                    why: crate::boolean::NodeWhy::GermOnNode,
                    ..
                })
            ),
            "a pierce at a node, on both planes"
        );
    }

    /// **A node's germs leave along its arc ends, and its runs are B's
    /// sectors inside A's material** (C5). Two unit walls whose axes meet
    /// at three angles, in both orders, read on the value: at each node
    /// each ray has exactly one arc end, the component a germ along it
    /// rides, and the ray is the way that component's carrier leaves the
    /// node (`+C′` at its span's first end, `−C′` at its last, the
    /// derivative as the oracle). For each pair of face senses the two
    /// runs are opposite sectors whose middle, stepped `h` along B's wall,
    /// lies inside A's material (inside A's cylinder for a rod, outside it
    /// for a bore), each starting at the bound counterclockwise of its end
    /// about B's outward normal.
    #[test]
    fn a_node_mints_a_germ_at_each_arc_end_and_runs_through_bs_sectors_inside_a() {
        let o = Point3::new(0.0, 0.0, 0.0);
        let wall = |axis: Vec3<f64>| geom::Surface::Cylinder {
            frame: geom::Frame::new(o, axis, axis.orthonormal_basis().0.normalize()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let axis_of = |s: &geom::Surface<f64>| match s {
            geom::Surface::Cylinder { frame, .. } => {
                let axis = frame.axis();
                axis.normalize()
            }
            _ => unreachable!(),
        };
        for angle in [0.5_f64, 1.2, 2.3] {
            let (wa, wb) = (
                wall(Vec3::new(0.0, 0.0, 1.0)),
                wall(Vec3::new(angle.sin(), 0.0, angle.cos())),
            );
            for (label, x, y) in [("a, b", &wa, &wb), ("b, a", &wb, &wa)] {
                let label = format!("{angle} rad, {label}");
                let region = geom_brep::ExtentBall::fixture(o, 3.0);
                let section = match geom_brep::pair_section(
                    x,
                    y,
                    Some(region),
                    None::<geom_core::NoLane>,
                    band(),
                ) {
                    Ok(geom_brep::SectionRead::Built(section)) => section,
                    other => panic!("{label}: {other:?}"),
                };
                let listed = section.counted().unwrap();
                assert_eq!(section.nodes().len(), 2, "{label}: two nodes");
                for (n, node) in section.nodes().iter().enumerate() {
                    let arcs = super::node_arcs(listed.iter().map(|c| c.shape), n).unwrap();
                    let rays = node.rays();
                    for (i, &k) in arcs.iter().enumerate() {
                        let geom_brep::ClassCarrier::Span { curve, span } = &listed[k].carrier
                        else {
                            panic!("{label}: an arc's carrier");
                        };
                        let leaves = [(span.0, 1.0), (span.1, -1.0)]
                            .into_iter()
                            .filter(|&(t, _)| (curve.eval(t) - node.point).norm() < 1e-9)
                            .map(|(t, sign)| curve.deriv(t) * sign)
                            .map(Vec3::normalize)
                            .collect::<Vec<_>>();
                        assert!(
                            leaves.iter().any(|d| (*d - rays[i]).norm() < 1e-9),
                            "{label}: node {n}, ray {i} leaves along arc {k}'s carrier"
                        );
                    }
                    let (ax, ay) = (axis_of(x), axis_of(y));
                    for (a_along, b_along) in
                        [(true, true), (true, false), (false, true), (false, false)]
                    {
                        let runs = super::super::vtxfac::node_runs(node, a_along, b_along);
                        assert_eq!(
                            (runs[1].0, runs[1].1),
                            ((runs[0].0 + 2) % 4, (runs[0].1 + 2) % 4),
                            "{label}: opposite sectors"
                        );
                        let n_b = if b_along { node.normal } else { -node.normal };
                        for (s0, e0) in runs {
                            let m = (rays[s0] + rays[e0]).normalize();
                            let h = 1e-2;
                            let q = node.point + m * h
                                - node.normal * ((1.0 - m.dot(ay).powi(2)) * h * h / 2.0);
                            let w = q - o;
                            let off_a = (w - ax * w.dot(ax)).norm() - 1.0;
                            assert!(
                                (off_a < 0.0) == a_along,
                                "{label}: node {n}, run ({s0}, {e0}), senses \
                                 ({a_along}, {b_along}): B's sector inside A's material, \
                                 {off_a:e} off A's wall"
                            );
                            assert!(
                                rays[e0].cross(rays[s0]).dot(n_b) > 0.1,
                                "{label}: node {n}, run ({s0}, {e0}): it starts \
                                 counterclockwise of its end about B's outward normal"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod crossing_rows {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use core::f64::consts::{FRAC_PI_3, FRAC_PI_4};
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::NodePair;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn cone(apex: Point3<f64>, axis: Vec3<f64>, alpha: f64) -> geom::Surface<f64> {
        let axis = axis.normalize();
        geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(apex, axis, axis.orthonormal_basis().0),
            geom::ConeSlope::fixture_half_angle(alpha),
        ))
    }

    fn cylinder(origin: Point3<f64>, axis: Vec3<f64>, r: f64) -> geom::Surface<f64> {
        let axis = axis.normalize();
        geom::Surface::Cylinder {
            frame: geom::Frame::new(origin, axis, axis.orthonormal_basis().0),
            radius: geom::Radius::fixture(r, Tol::witness()),
        }
    }

    /// `x` moved off every frame: turned `0.9` about `(1, 0.4, −0.7)`,
    /// then moved by `(0.3, −0.2, 0.5)`.
    fn moved(x: Point3<f64>) -> Point3<f64> {
        Point3::new(0.3, -0.2, 0.5) + turned(x - Point3::origin())
    }

    fn turned(v: Vec3<f64>) -> Vec3<f64> {
        let k = Vec3::new(1.0, 0.4, -0.7).normalize();
        let (s, c) = 0.9_f64.sin_cos();
        v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c))
    }

    /// The crossing poses: the 45° cone about `z` and, tangent to it from
    /// inside at `(0, ½, ½)`, a rod of radius `½` along `x` and turned
    /// `0.6` and `π/3` toward the generator, a narrow cone (half-angle
    /// `0.2`, apex two metres back along `−x`), and the rod along `x`
    /// with the cone, both moved off every frame.
    fn poses() -> Vec<(&'static str, geom::Surface<f64>, geom::Surface<f64>)> {
        let at = Point3::new(0.0, 0.5, 0.5);
        let n = Vec3::new(0.0, -1.0, 1.0).normalize();
        let g = Vec3::new(0.0, 1.0, 1.0).normalize();
        let k = || cone(Point3::origin(), Vec3::unit_z(), FRAC_PI_4);
        let rod = |theta: f64| {
            cylinder(
                at + n * 0.5,
                Vec3::unit_x() * theta.cos() + g * theta.sin(),
                0.5,
            )
        };
        let beta = 0.2_f64;
        vec![
            ("the rod along x", k(), rod(0.0)),
            ("the rod at 0.6", k(), rod(0.6)),
            ("the rod at 60°", k(), rod(FRAC_PI_3)),
            (
                "the narrow cone",
                k(),
                cone(
                    at - Vec3::unit_x() * 2.0,
                    Vec3::unit_x() * beta.cos() + n * beta.sin(),
                    beta,
                ),
            ),
            (
                "the moved rod",
                cone(moved(Point3::origin()), turned(Vec3::unit_z()), FRAC_PI_4),
                cylinder(moved(at + n * 0.5), turned(Vec3::unit_x()), 0.5),
            ),
        ]
    }

    /// The point `q + t·d` on `s`, `t` by Newton's steps from zero, the
    /// residual's derivative along `d` read by a central difference.
    fn onto(s: &geom::Surface<f64>, q: Point3<f64>, d: Vec3<f64>) -> f64 {
        let f = |t: f64| geom_brep::implicit_residual(s, q + d * t);
        let mut t = 0.0;
        for _ in 0..30 {
            let slope = (f(t + 1e-7) - f(t - 1e-7)) / 2e-7;
            t -= f(t) / slope;
        }
        assert!(f(t).abs() < 1e-12, "the step lands on the surface");
        t
    }

    /// **A crossing's runs are B's sectors inside A's material, in their
    /// turn** (C5, `geom_brep::RulingRead::CrossingTurn`, `geom_brep::RulingRead::CrossingSide`): every
    /// crossing pose above, in both orders, read on the value (the narrow
    /// cone at ε 1e-9 and 1e-12 only). For each
    /// pair of face senses the two runs `vtxfac::node_runs` reads off the
    /// node are opposite sectors whose middle, stepped `h` along B's
    /// surface, stands on A's material side of A (the step along the
    /// node's normal that lands it on A is positive where A's outward
    /// normal is the node's), each starting at the bound counterclockwise
    /// of its end about B's outward normal: the surfaces' own residuals
    /// the oracle. Red against `crossing_side` with its sides swapped
    /// (every run then reads the sectors outside), and against
    /// `crossing_turn` that never reverses the second line (a pose whose
    /// lines turn clockwise then reads its rays out of turn).
    #[test]
    fn a_crossings_runs_are_bs_sectors_inside_as_material() {
        let region = geom_brep::ExtentBall::fixture(Point3::origin(), 5.0);
        for (what, a, b) in poses() {
            // At ε 1e-6 the narrow cone's section escalates its ruling
            // tangency before listing the crossing
            // (`work/sectcone/a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band.md`).
            if what == "the narrow cone" && band().zero() > 1e-7 {
                continue;
            }
            for (label, x, y) in [("cone first", &a, &b), ("cone second", &b, &a)] {
                let label = format!("{what}, {label}");
                let section = match geom_brep::pair_section(
                    x,
                    y,
                    Some(region),
                    None::<geom_core::NoLane>,
                    band(),
                ) {
                    Ok(geom_brep::SectionRead::Built(section)) => section,
                    other => panic!("{label}: {other:?}"),
                };
                assert!(
                    matches!(NodePair::of((x.kind(), y.kind())), Some(NodePair::Cone)),
                    "{label}: a cone node pair"
                );
                assert!(NodePair::Cone.mints(&section).unwrap(), "{label}: minted");
                assert_eq!(section.nodes().len(), 1, "{label}: one crossing");
                let listed = section.counted().unwrap();
                for (n, node) in section.nodes().iter().enumerate() {
                    super::node_arcs(listed.iter().map(|c| c.shape), n).unwrap();
                    let rays = node.rays();
                    for (a_along, b_along) in
                        [(true, true), (true, false), (false, true), (false, false)]
                    {
                        let runs = super::super::vtxfac::node_runs(node, a_along, b_along);
                        assert_eq!(
                            (runs[1].0, runs[1].1),
                            ((runs[0].0 + 2) % 4, (runs[0].1 + 2) % 4),
                            "{label}: opposite sectors"
                        );
                        let n_b = if b_along { node.normal } else { -node.normal };
                        for (s0, e0) in runs {
                            let m = (rays[s0] + rays[e0]).normalize();
                            let h = 1e-2;
                            let q0 = node.point + m * h;
                            let q = q0 + node.normal * onto(y, q0, node.normal);
                            let up = onto(x, q, node.normal);
                            assert!(
                                (up > 0.0) == a_along,
                                "{label}: run ({s0}, {e0}), senses ({a_along}, {b_along}): \
                                 B's sector inside A's material, A {up:e} along the normal"
                            );
                            assert!(
                                rays[e0].cross(rays[s0]).dot(n_b) > 0.1,
                                "{label}: run ({s0}, {e0}): it starts counterclockwise of its \
                                 end about B's outward normal"
                            );
                        }
                    }
                }
            }
        }
    }

    /// **Which kinds' pairs the pass reads, and which of their nodes it
    /// mints** ([`NodePair`]): two cylinders, a cone with a cylinder,
    /// cone or sphere, and a cylinder with a torus, either way round, and
    /// no other pair; a cone
    /// pair's crossings, not its apex node. A wall through the 45° cone's
    /// apex crossing it there lists the apex as a node, which the pass
    /// leaves to the pierce. Red against a pass that mints the apex node
    /// here (`UntaggedBoundary` at the cone's apex vertex, in the
    /// boolean), or reads no cone pair.
    #[test]
    fn the_pass_reads_a_cone_pairs_crossings_and_leaves_its_apex() {
        use geom::SurfaceKind::{Cone, Cylinder, Nurbs, Plane, Sphere, Torus};
        for (kinds, want) in [
            ((Cylinder, Cylinder), Some(NodePair::Walls)),
            ((Cone, Cylinder), Some(NodePair::Cone)),
            ((Cylinder, Cone), Some(NodePair::Cone)),
            ((Cone, Cone), Some(NodePair::Cone)),
            ((Cone, Sphere), Some(NodePair::Cone)),
            ((Sphere, Cone), Some(NodePair::Cone)),
            ((Cylinder, Torus), Some(NodePair::Meridian)),
            ((Torus, Cylinder), Some(NodePair::Meridian)),
            ((Sphere, Sphere), None),
            ((Cylinder, Sphere), None),
            ((Cone, Plane), None),
            ((Cone, Torus), None),
            ((Cone, Nurbs), None),
        ] {
            assert_eq!(NodePair::of(kinds), want, "{kinds:?}");
        }
        let region = geom_brep::ExtentBall::fixture(Point3::origin(), 5.0);
        let k = cone(Point3::origin(), Vec3::unit_z(), FRAC_PI_4);
        // The wall of radius `0.3` about the line through `(0.3, 0, 0)`
        // along `y`, through the apex: its tangent plane there, `x = 0`,
        // meets the cone in the rulings `y = ±z`, the cone's form
        // indefinite on it.
        let wall = cylinder(Point3::new(0.3, 0.0, 0.0), Vec3::unit_y(), 0.3);
        for (x, y) in [(&k, &wall), (&wall, &k)] {
            let section = match geom_brep::pair_section(
                x,
                y,
                Some(region),
                None::<geom_core::NoLane>,
                band(),
            ) {
                Ok(geom_brep::SectionRead::Built(section)) => section,
                other => panic!("{other:?}"),
            };
            assert_eq!(section.nodes().len(), 1, "the apex node");
            assert!(
                !NodePair::Cone.mints(&section).unwrap(),
                "the apex is the pierce's"
            );
        }
    }
}

#[cfg(test)]
mod apex_rows {
    #![allow(clippy::unwrap_used, clippy::panic, clippy::expect_used)]
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::super::section_table::SectionTable;
    use crate::body::Body;
    use crate::entity::FaceKey;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A body and one of its faces, on a surface of its own: the table is
    /// keyed by the faces' surfaces, which these rows hand it.
    fn face() -> (Body<f64>, FaceKey) {
        let body = crate::fixtures::ops_genus2(Tol::witness());
        let f = body.faces().map(|(k, _)| k).next().unwrap();
        (body, f)
    }

    /// Two unit walls about `ẑ` and `x̂` through the origin, of one radius:
    /// their section is the two bisector-plane ellipses, crossing at the
    /// nodes `(0, ±1, 0)`.
    fn walls() -> (geom::Surface<f64>, geom::Surface<f64>) {
        let o = Point3::new(0.0, 0.0, 0.0);
        let wall = |axis: Vec3<f64>| geom::Surface::Cylinder {
            frame: geom::Frame::new(o, axis, axis.orthonormal_basis().0.normalize()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        (
            wall(Vec3::new(0.0, 0.0, 1.0)),
            wall(Vec3::new(1.0, 0.0, 0.0)),
        )
    }

    /// The door's table after reading `sa` of A's face against `sb` of
    /// B's, where `read` says to.
    fn table(
        (a, fa): (&Body<f64>, FaceKey),
        (b, fb): (&Body<f64>, FaceKey),
        read: Option<(&geom::Surface<f64>, &geom::Surface<f64>)>,
    ) -> SectionTable<f64> {
        let region = geom_brep::ExtentBall::fixture(Point3::new(0.0, 0.0, 0.0), 3.0);
        let mut reader = SectionTable::reader(None, Some(region), band());
        if let Some((sa, sb)) = read {
            let key = |body: &Body<f64>, f| body.get_face(f).unwrap().surface;
            reader.read(
                (key(a, fa), sa),
                (key(b, fb), sb),
                crate::boolean::section_table::PairRegion::Operation,
            );
        }
        reader.finish()
    }

    /// **A pair the table holds no section of reads no apex node, except
    /// where a glue door never read it** ([`super::apex_node`]): a
    /// sweep-only door's table reads none, and a pair the value reads
    /// elsewhere whose door lists nothing (two cones through one apex)
    /// holds none; both are `None`, the pierce's typed refusal. A door's
    /// table that never read the pair is a desync. A sphere centred on a
    /// cone's axis through its apex is held through its door
    /// (`geom_brep::ClosedDoor::on_the_value`), its section listing the
    /// apex as a touch, which carries nothing: `None` too. Red against an
    /// `apex_node` that desyncs on every pair the table does not hold (the
    /// shared apex then desyncs), against one that reads every such pair
    /// as `None` (the unread pair then passes), and against a door that
    /// lists the coaxial ball's circle and not its apex (the apex then
    /// reads on no component, a desync).
    #[test]
    fn a_pair_read_elsewhere_reads_no_apex_node_and_an_unread_one_desyncs() {
        let ((a, fa), (b, fb)) = (face(), face());
        let apex = Point3::new(0.0, 0.0, 0.0);
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(apex, Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.4),
        ));
        let through = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(apex, Vec3::unit_x(), Vec3::unit_y()),
            geom::ConeSlope::fixture_half_angle(0.3),
        ));
        let ball = geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, -0.4), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.4, Tol::witness()),
        };
        let ask = |table: &SectionTable<f64>| {
            super::apex_node(table, ((&a, fa), (&b, fb)), apex, band()).map(|n| n.map(|(_, n)| n))
        };
        assert!(
            matches!(ask(&SectionTable::default()), Ok(None)),
            "a sweep-only door's table"
        );
        let elsewhere = table((&a, fa), (&b, fb), Some((&cone, &through)));
        assert!(
            elsewhere.read_elsewhere((&a, fa), (&b, fb)),
            "two cones through one apex are read elsewhere"
        );
        assert!(matches!(ask(&elsewhere), Ok(None)), "the shared apex");
        let coaxial = table((&a, fa), (&b, fb), Some((&cone, &ball)));
        assert!(
            !coaxial.read_elsewhere((&a, fa), (&b, fb))
                && matches!(
                    coaxial.held((&a, fa), (&b, fb)),
                    Some(Ok(s)) if matches!(s.pose(), geom_brep::PairPose::Door(_))
                ),
            "the coaxial ball is held through its door"
        );
        assert!(
            matches!(ask(&coaxial), Ok(None)),
            "the coaxial ball's apex touch: {:?}",
            ask(&coaxial)
        );
        assert!(
            matches!(
                ask(&table((&a, fa), (&b, fb), None)),
                Err(crate::boolean::BooleanError::JoinDesync { .. })
            ),
            "a door's table that never read the pair"
        );
    }

    /// **A carried section's node is the apex's where the site stands at
    /// it, and none where it stands on an arc** ([`super::apex_node`]);
    /// **the arc a germ leaving it rides is the one leaving along the ray
    /// it runs along** ([`super::apex_arc`]), read on the two equal walls'
    /// nodes, each of whose four rays one arc leaves along: the arc's
    /// carrier leaves the node along the ray named (its derivative the
    /// oracle), and a direction between two rays names none. Red against
    /// an `apex_arc` that takes the ray's line's other ray (the other
    /// nappe's arc, the ray reversed), against one that reads the ray
    /// nearest (the bisector then names one), and against an `apex_node`
    /// that reads a site on an arc as a node.
    #[test]
    fn a_node_names_the_arc_leaving_along_the_germs_ray() {
        let ((a, fa), (b, fb)) = (face(), face());
        let (wa, wb) = walls();
        let table = table((&a, fa), (&b, fb), Some((&wa, &wb)));
        let pair = ((&a, fa), (&b, fb));
        let lever = geom_core::test_support::fixture_lever(1.0);
        let on_arc = Point3::new(1.0, 0.0, 1.0);
        assert!(
            matches!(super::apex_node(&table, pair, on_arc, band()), Ok(None)),
            "a site on an arc"
        );
        for p in [Point3::new(0.0, 1.0, 0.0), Point3::new(0.0, -1.0, 0.0)] {
            let (section, n) = super::apex_node(&table, pair, p, band())
                .unwrap()
                .unwrap_or_else(|| panic!("{p:?} is a node"));
            let node = section.nodes()[n];
            assert!((node.point - p).norm() < 1e-12, "{p:?}: the node read");
            let rays = node.rays();
            for (j, ray) in rays.into_iter().enumerate() {
                let (pick, along) = super::apex_arc((section, n), ray, lever, band()).unwrap();
                assert!((along - ray).norm() < 1e-12, "{p:?}, ray {j}: its ray");
                let geom_brep::SectionPick::Component(k) = pick else {
                    panic!("{p:?}, ray {j}: an arc");
                };
                let c = &section.components()[k];
                let leaves = [(c.span().0, 1.0), (c.span().1, -1.0)]
                    .into_iter()
                    .filter(|&(t, _)| (c.carrier().eval(t) - node.point).norm() < 1e-9)
                    .map(|(t, sign)| (c.carrier().deriv(t) * sign).normalize())
                    .any(|d| (d - ray).norm() < 1e-9);
                assert!(leaves, "{p:?}, ray {j}: arc {k} leaves along it");
            }
            let between = (rays[0] + rays[1]).normalize();
            assert!(
                matches!(
                    super::apex_arc((section, n), between, lever, band()),
                    Err(crate::boolean::BooleanError::JoinDesync { .. })
                ),
                "{p:?}: a direction between two rays"
            );
        }
    }
}

#[cfg(test)]
mod joint_rows;
