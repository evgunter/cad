//! **Tier 3′'s facts on a solid's recorded ties** (`[topology.tiers]`,
//! the finished body): each confirmed record between two cells of one
//! solid, read where it lies, kept for the injectivity question to read
//! as it reads a shared vertex or edge. A kind the question has no
//! reading for refuses, naming it.

use geom_core::{Band, Margin, Sign, Vec3};

use super::{EdgeAt, edge_geo, edge_is_line, wedge};
use crate::body::Body;
use crate::boolean::{ContactKind, ContactRecords};
use crate::entity::{EdgeKey, FaceKey, VertexKey};
use crate::rest_facts::{EdgeClass, EdgeTie, RecordTies};
use crate::validate::UnreadTie;

/// **What the gate read of a body's records inside its solids**: the
/// ties the question reads, and each record it cannot, with its solid,
/// cells and why.
#[derive(Debug, Default)]
pub(crate) struct SelfTies {
    pub(crate) ties: RecordTies,
    pub(crate) unread: Vec<(crate::SolidKey, [crate::Cell; 2], UnreadTie)>,
}

/// **The ties `records` make inside each solid of `body`**, read on
/// records the gate has confirmed. `held` says the census held some
/// record on its citation: every record inside a solid then refuses as
/// held, since which one the census held is not named
/// ([`super::confirm_only::Confirmation::no_lane`]).
///
/// - **Two vertices** at one point are one shared vertex.
/// - **Two line edges** whose ends are one vertex, one point key or two
///   vertices a record ties, at both ends, are one shared edge: the
///   segment. Each face of either is read against each face of the
///   other as across an edge, from its own side ([`across`]).
/// - Every other kind refuses, named ([`UnreadTie`]).
pub(crate) fn self_ties<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    records: &ContactRecords,
    held: bool,
    band: Band,
) -> SelfTies {
    let mut out = SelfTies::default();
    let own: Vec<_> = records
        .rows()
        .iter()
        .filter_map(|row| {
            let [a, b] = row.record.cells();
            let solid = super::census_cell_solid(body, a)?;
            (super::census_cell_solid(body, b) == Some(solid)).then_some((solid, row.record))
        })
        .collect();
    let pairs: Vec<[VertexKey; 2]> = own
        .iter()
        .filter_map(|(_, record)| match record.kind() {
            ContactKind::VertexVertex(a, b) => Some([a, b]),
            _ => None,
        })
        .collect();
    for (solid, record) in own {
        let unread = |kind| Some((solid, record.cells(), kind));
        let refused = if held {
            unread(UnreadTie::Held)
        } else {
            match record.kind() {
                ContactKind::VertexVertex(a, b) => {
                    out.ties.vertices.push([a, b]);
                    None
                }
                ContactKind::EdgeEdge(a, b) => match edge_tie(body, (a, b), &pairs, band) {
                    Ok(tie) => {
                        out.ties.edges.push(tie);
                        None
                    }
                    Err(kind) => unread(kind),
                },
                ContactKind::VertexEdge(..) => unread(UnreadTie::VertexEdge),
                ContactKind::VertexFace(..) => unread(UnreadTie::VertexFace),
                ContactKind::EdgeFace(..) => unread(UnreadTie::EdgeFace),
                ContactKind::FaceFace(..) => unread(UnreadTie::FaceFace),
            }
        };
        out.unread.extend(refused);
    }
    out
}

/// **Two line edges end to end on one segment, as a tie**: the second
/// reversed where it runs from the first's end to its start, and each
/// face of either read against each face of the other ([`across`]).
///
/// # Errors
///
/// [`UnreadTie::EdgeCrossing`] for two lines that cross at a point,
/// [`UnreadTie::EdgeSpan`] for any other pair not end to end on one
/// segment (part of either, or a curve), and [`UnreadTie::EdgeSides`]
/// where a face's side about the line does not read.
fn edge_tie<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (a, b): (EdgeKey, EdgeKey),
    pairs: &[[VertexKey; 2]],
    band: Band,
) -> Result<EdgeTie, UnreadTie> {
    let line = |e| edge_is_line(body, e).then(|| edge_geo(body, e)).flatten();
    let (Some(ga), Some(gb)) = (line(a), line(b)) else {
        return Err(UnreadTie::EdgeSpan);
    };
    let one = |v: VertexKey, w: VertexKey| {
        v == w
            || body.vertices.get(v).map(|x| x.point) == body.vertices.get(w).map(|x| x.point)
            || pairs.contains(&[v, w])
            || pairs.contains(&[w, v])
    };
    let reversed = if one(ga.v0, gb.v0) && one(ga.v1, gb.v1) {
        false
    } else if one(ga.v0, gb.v1) && one(ga.v1, gb.v0) {
        true
    } else {
        let mut errors = Vec::new();
        return Err(match super::ee_meeting(&ga, &gb, band, &mut errors) {
            Some(Some(super::Meeting::Cross(_))) => UnreadTie::EdgeCrossing,
            _ => UnreadTie::EdgeSpan,
        });
    };
    let at = ga.p0.mid(ga.p1);
    let sheets = |g: &super::EdgeGeo<T>| -> Result<[(FaceKey, Vec3<T>, Vec3<T>); 2], UnreadTie> {
        let e = EdgeAt::line(g);
        let w = wedge(body, &e, at, band).map_err(|_| UnreadTie::EdgeSides)?;
        // Each sheet is its face's outward normal crossed with its half's
        // direction ([`wedge`]), so the normal is the direction crossed
        // with the sheet.
        Ok([
            (e.f_plus, e.dir.cross(w.own), w.own),
            (e.f_minus, (-e.dir).cross(w.next), w.next),
        ])
    };
    let (sa, sb) = (sheets(&ga)?, sheets(&gb)?);
    let arm = ga.len.min(gb.len);
    let mut read = Vec::new();
    for &(fa, na, ra) in &sa {
        for &(fb, nb, rb) in &sb {
            if fa == fb {
                continue;
            }
            read.push(((fa, fb), across((na, ra), rb, arm, band)?));
            read.push(((fb, fa), across((nb, rb), ra, arm, band)?));
        }
    }
    Ok(EdgeTie {
        edges: [a, b],
        reversed,
        across: read,
    })
}

/// **How a face across a tie stands from another's side**, as tier 3's
/// class of an edge reads two faces that share it: the other face's
/// sheet `other` (its unit direction leaving the line, square to it)
/// against this face's outward normal `normal` and sheet `own`. Behind
/// the normal is this face's material, a convex turn; in front of it, a
/// concave one; in its tangent plane on the far side of the line, a
/// seam. Each sign is a length, levered at `arm`.
///
/// # Errors
///
/// [`UnreadTie::EdgeSides`] where a sign does not read, or the other
/// sheet leaves along this one's (the two faces on one side of the line
/// in one tangent plane: an area contact, never a tie).
fn across<T: geom_core::Decide>(
    (normal, own): (Vec3<T>, Vec3<T>),
    other: Vec3<T>,
    arm: T,
    band: Band,
) -> Result<EdgeClass, UnreadTie> {
    let sign = |name, x: T| {
        crate::validate::decide(name, Margin::of(x * arm), band).map_err(|_| UnreadTie::EdgeSides)
    };
    match sign(TIE_ACROSS_SIDE, normal.dot(other))? {
        Sign::Negative => Ok(EdgeClass::Crease(geom_brep::Convexity::Convex)),
        Sign::Positive => Ok(EdgeClass::Crease(geom_brep::Convexity::Concave)),
        Sign::Zero => match sign(TIE_ACROSS_RAY, own.dot(other))? {
            Sign::Negative => Ok(EdgeClass::Seam),
            Sign::Zero | Sign::Positive => Err(UnreadTie::EdgeSides),
        },
    }
}

/// [`across`]'s sign of the other sheet against the normal.
const TIE_ACROSS_SIDE: &str = "pm_tie_across_side";
/// [`across`]'s sign of the other sheet against this one, in one plane.
const TIE_ACROSS_RAY: &str = "pm_tie_across_ray";
