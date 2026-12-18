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

use geom_core::{Band, Decide, Tol};

use super::{BooleanError, Operand};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment};
use crate::entity::VertexKey;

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
/// The section puts the node on both walls of the equal pair only to
/// within the band (each wall's outward radial there is the node's
/// normal to within `band.escalate()`, as `geom_brep`'s bisector pose
/// asserts), so it is held in band ([`crate::held::Held::in_band`]). A
/// reading off a wall is a desync.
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
            what: "a node of an equal cylinder pair reads off a wall it lies on",
        }),
    }
}

/// Whether a face's surface is a cylinder wall: the faces whose
/// overlapping pairs [`mint_nodes`] reads.
pub(super) fn is_wall<T: Decide>(s: &geom::Surface<T>) -> bool {
    matches!(s, geom::Surface::Cylinder { .. })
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

/// **Every node of every equal cylinder pair of the two operands,
/// built** ([`super::vtxfac::mint_node`]), each with a site in each
/// operand.
///
/// A node the sweep recorded a vertex at (`claims`) takes that vertex as
/// the operand's site, and the other operand's where it has one; an
/// operand with none there holds the node inside its face, the sweep's
/// own record of the vertex on it. Each of its arcs is read on the face
/// pair it leaves between, on that pair's own section value.
///
/// Every other node the values list is placed in its two faces of the
/// unmutated operands, over `walls`, the face pairs of A's and B's
/// cylinder walls whose boxes overlap ([`is_wall`]): definitely outside
/// either face it is no point of the pair's section there; inside both it
/// is minted with a ring vertex in each. One germ per arc end the value
/// lists, in the rays' turn, the germs' order metered at the section's
/// scale.
///
/// # Errors
///
/// [`BooleanError::NodeUnbuilt`] for a node on the boundary of a face
/// that holds it with no vertex the sweep recorded there, or that a
/// face's trim cannot place, unless the other face holds it definitely
/// outside; a desync for a node whose arc ends are other than one along
/// each of its four rays, or whose recorded vertices name faces no one
/// section holds; the containment door's refusals;
/// [`super::vtxfac::mint_node`]'s. A pair whose reading refuses is
/// skipped here, not silently: a germ riding it refuses the reading's
/// refusal at the join's guard.
#[allow(clippy::too_many_arguments)]
pub(super) fn mint_nodes<T: Decide + crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (a, b): (&mut Body<T>, &mut Body<T>),
    (a_operand, b_operand): (&Body<T>, &Body<T>),
    walls: &[(crate::entity::FaceKey, crate::entity::FaceKey)],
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
    let trace = |(fa, fb), (la, lb), at, dir| {
        super::join::germ_branch(
            sections,
            (a_operand, fa),
            (b_operand, fb),
            (root(Operand::A, la), root(Operand::B, lb)),
            (at, dir),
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
                        "bool_node_ray",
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
    for &(fa, fb) in walls {
        // A refused section mints no node here and pre-empts nothing: the
        // pair keeps the route its germs take, and a germ that rides it
        // reads the same refusal at the join (`join::cylinder_read`), so
        // no node of a pair the boolean builds goes unminted. The table
        // holds every pair of served faces whose boxes overlap at the
        // sweep's pad (`glue::section_door`), the boxes `walls` was read
        // at, so a pair a glue door's table does not hold is a desync; a
        // sweep-only door's table holds none and mints no node.
        let held = match sections.held((a_operand, fa), (b_operand, fb)) {
            Some(Ok(held)) => held,
            Some(Err(_)) => continue,
            None if !sections.unheld_is_desync() => continue,
            None => {
                return Err(desync(
                    "two overlapping cylinder walls the section table does not hold",
                ));
            }
        };
        if held.nodes().is_empty() {
            continue;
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
                    up: node_side(planes, node.point, band)?,
                };
                if claims.groups.iter().any(|g| g.tags.contains(&tag)) {
                    continue;
                }
            }
            let here = (
                placed((Operand::A, a_operand), fa, node.point, band)?,
                placed((Operand::B, b_operand), fb, node.point, band)?,
            );
            match here {
                (Placed::Out, _) | (_, Placed::Out) => continue,
                (Placed::In, Placed::In) => {}
                (Placed::Unbuilt(why), _) | (_, Placed::Unbuilt(why)) => {
                    return Err(BooleanError::NodeUnbuilt {
                        a_face: fa,
                        b_face: fb,
                        why,
                    });
                }
            }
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
    }
    Ok(out)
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
            let ray = geom_brep::SectionNode::<f64>::ray_index(end.line, end.sense);
            if rays[ray].replace(k).is_some() {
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
        "bool_node_side",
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

/// **A wall's sense at a point of it where it is tangent to its
/// partner**: whether its outward normal `n` there points along `normal`
/// (`true`) or against it, `normal` unit, the margin levered at `arm`.
/// The one reading of the fact: at a node, `normal` is the node's common
/// normal and `arm` the section's scale (the node pass); at a pierce,
/// the radial, the point less its foot on the axis, at the wall's radius
/// (the pierce: `true` where the wall bounds a rod, `false` a bore).
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where the two read square,
/// which a wall tangent to its partner there never does (`n` is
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
        "bool_node_wall_sense",
        Margin::levered(n.dot(normal), arm),
        band,
    ) {
        Ok(Sign::Positive) => Ok(true),
        Ok(Sign::Negative) => Ok(false),
        Ok(Sign::Zero) => Err(BooleanError::ClassificationInvariant {
            what: "a wall reads its outward normal square to its partner's",
        }),
        Err(diag) => Err(BooleanError::coincidence(
            super::Coincide::Sectors,
            super::DeclarationRead::Moot,
            diag,
        )),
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
            super::reduce::factored_crossing::FACTORED_PLANE_SIDE,
            Margin::of(geom::plane_offset(origin, normal, p)),
            band,
        )
        .map_err(|diag| {
            BooleanError::coincidence(
                super::Coincide::VertexOnCurvedFace,
                super::DeclarationRead::Moot,
                diag,
            )
        })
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
        geom_brep::uniform_curvature_arm(pierced).without_tangent(),
        band,
    )?;
    let grows = (other == Sign::Positive) == (piercing == Operand::A);
    Ok(Some(geom_brep::OutwardNormal::from_chart(
        on.1,
        geom_brep::FaceSense::of_same_sense(grows == outward),
    )))
}

/// A face pair, operand `A`'s face first: each face with its body.
type FacePair<'b, T> = (
    (&'b Body<T>, crate::entity::FaceKey),
    (&'b Body<T>, crate::entity::FaceKey),
);

/// **The node a cone's apex on a curved face of the other operand is**
/// in a face pair's carried section: its index, where the section reads
/// the apex at one of its nodes (C5: the apex is a node where the cone's
/// quadratic form on the partner's tangent plane is indefinite), `None`
/// where the section lists the apex as a touch (`NoCarrier::ApexTouch`,
/// the form definite there) or reads it on a component: no node lists
/// it, so no arc leaves it.
///
/// # Errors
///
/// The table's refusal of the pair, carried; the site's reading; a
/// desync where the table holds no section of the pair.
pub(super) fn apex_node<T: Decide + crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    ((body_a, face_a), (body_b, face_b)): FacePair<'_, T>,
    apex: geom_core::Point3<T>,
    band: Band,
) -> Result<Option<usize>, BooleanError> {
    use super::section_table::Uncarried;
    use geom_brep::pair_section::{CarryError, CarryRefusal, NoCarrier};
    let section = match sections.carried((body_a, face_a), (body_b, face_b)) {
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
        Some(Err(why)) => {
            return Err(super::join::faces_section_unbuilt(
                why,
                (body_a, face_a),
                (body_b, face_b),
            ));
        }
        Some(Ok(section)) => section,
    };
    let refused = super::join::carried_site_refusal(
        (sections, section),
        (body_a, face_a),
        (body_b, face_b),
        band,
    );
    Ok(match section.site(apex, band).map_err(refused)? {
        geom_brep::SiteReading::AtNode(n) => Some(n),
        geom_brep::SiteReading::OnArc(_) => None,
    })
}

/// **The arc a germ leaving a cone's apex along `dir` rides**, where the
/// apex stands on a curved face of the other operand (C5: a germ leaving
/// a node is minted from its arc end). The pair's carried section lists
/// the apex as a node, its null lines the two rulings in the partner's
/// tangent plane, and each of its four rays is the end of one listed arc
/// (both nappes: the ball the section is read over holds the apex). The
/// germ's direction is the pierce's own reading of the ruling in its
/// sector (`chord_join::apex_section_ruling`, the tangent plane through
/// the apex), so it names the ray nearest it, decided along it at `arm`.
///
/// # Errors
///
/// The table's refusal of the pair, carried; the site's reading; a
/// desync where the table holds no section of the pair, the section
/// lists no node at the apex, its arc ends there are other than one per
/// ray, or the germ's ruling runs along none of its rays.
pub(super) fn apex_arc<T: Decide + crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    ((body_a, face_a), (body_b, face_b)): FacePair<'_, T>,
    (apex, dir): (geom_core::Point3<T>, geom_core::Vec3<T::Value>),
    arm: geom_core::Lever<T::Value>,
    band: Band,
) -> Result<(geom_brep::SectionPick, geom_core::Vec3<T::Value>), BooleanError> {
    use geom_core::{Margin, Sign};
    let desync = |what| BooleanError::JoinDesync { what };
    let n = apex_node(sections, ((body_a, face_a), (body_b, face_b)), apex, band)?.ok_or(
        desync("a cone's apex on a curved face is no node of their section"),
    )?;
    let Some(Ok(section)) = sections.carried((body_a, face_a), (body_b, face_b)) else {
        return Err(desync("a cone's apex node's section is not carried"));
    };
    let arcs = node_arcs(section.components().iter().map(|c| c.shape), n)?;
    let rays = section.nodes()[n]
        .rays()
        .map(|r| r.map(geom_core::Real::without_tangent));
    // The ray the germ runs along: its sine with the germ decided Zero
    // at `arm`, and its dot Positive (the line's other ray is the other
    // nappe's).
    let escalated = |diag| {
        BooleanError::coincidence(super::Coincide::Sectors, super::DeclarationRead::Moot, diag)
    };
    let mut along = None;
    for (j, ray) in rays.into_iter().enumerate() {
        let sine = crate::validate::decide(
            "bool_apex_arc_ray",
            Margin::levered(dir.cross(ray).norm(), arm),
            band,
        )
        .map_err(escalated)?;
        if sine != Sign::Zero {
            continue;
        }
        if crate::validate::decide(
            "bool_apex_arc_sense",
            Margin::levered(dir.dot(ray), arm),
            band,
        )
        .map_err(escalated)?
            == (if crate::review_9560::m() == 2 {
                Sign::Negative
            } else {
                Sign::Positive
            })
            && along.replace(j).is_some()
        {
            return Err(desync(
                "a germ at a cone's apex runs along two rays of its node",
            ));
        }
    }
    along
        .map(|j| match crate::review_9560::m() {
            7 => (
                geom_brep::SectionPick::Component(arcs[(j + 2) % 4]),
                rays[j],
            ),
            8 => (geom_brep::SectionPick::Component(arcs[j ^ 1]), rays[j]),
            9 => (geom_brep::SectionPick::Component(arcs[j ^ 1]), rays[j ^ 1]),
            _ => (geom_brep::SectionPick::Component(arcs[j]), rays[j]),
        })
        .ok_or(desync(
            "a germ at a cone's apex runs along no ray of the node its pair lists",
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
