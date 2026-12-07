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
    let mut links: Vec<Link> = Vec::new();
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
                ContactKind::EdgeEdge(a, b) => match end_to_end(body, (a, b), &pairs, band) {
                    Ok(reversed) => {
                        links.push(Link {
                            edges: [a, b],
                            reversed,
                            solid,
                            cells: record.cells(),
                        });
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
    for class in edge_classes(&links) {
        match class_ties(body, &class, band) {
            Ok(ties) => out.ties.edges.extend(ties),
            Err(kind) => out.unread.extend(
                links
                    .iter()
                    .filter(|l| class.iter().any(|(e, _)| l.edges.contains(e)))
                    .map(|l| (l.solid, l.cells, kind)),
            ),
        }
    }
    out
}

/// Two line edges a record ties end to end, whether the second runs the
/// other way, and the record's solid and cells.
struct Link {
    edges: [EdgeKey; 2],
    reversed: bool,
    solid: crate::SolidKey,
    cells: [crate::Cell; 2],
}

/// One face of an edge at the line: the face, its outward normal there,
/// and its sheet (its unit direction leaving the line).
type Sheet<T> = (FaceKey, Vec3<T>, Vec3<T>);

/// **Whether two line edges lie end to end on one segment**: each end of
/// one is an end of the other, one vertex, one point key, or two vertices
/// a record ties (`pairs`); `true` where the second runs from the first's
/// end to its start.
///
/// # Errors
///
/// [`UnreadTie::EdgeCrossing`] for two lines that cross at a point, and
/// [`UnreadTie::EdgeSpan`] for any other pair not end to end on one
/// segment (part of either, or a curve).
fn end_to_end<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (a, b): (EdgeKey, EdgeKey),
    pairs: &[[VertexKey; 2]],
    band: Band,
) -> Result<bool, UnreadTie> {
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
    if one(ga.v0, gb.v0) && one(ga.v1, gb.v1) {
        Ok(false)
    } else if one(ga.v0, gb.v1) && one(ga.v1, gb.v0) {
        Ok(true)
    } else {
        let mut errors = Vec::new();
        Err(match super::ee_meeting(&ga, &gb, band, &mut errors) {
            Some(Some(super::Meeting::Cross(_))) => UnreadTie::EdgeCrossing,
            _ => UnreadTie::EdgeSpan,
        })
    }
}

/// **The edges the links tie into one segment**, each class with each
/// edge's sense against its least edge (`true` where it runs the other
/// way), the least first.
fn edge_classes(links: &[Link]) -> Vec<Vec<(EdgeKey, bool)>> {
    let mut classes: Vec<std::collections::BTreeMap<EdgeKey, bool>> = Vec::new();
    for &Link {
        edges: [a, b],
        reversed,
        ..
    } in links
    {
        let find = |classes: &[std::collections::BTreeMap<EdgeKey, bool>], e| {
            classes.iter().position(|c| c.contains_key(&e))
        };
        let (ia, ib) = (find(&classes, a), find(&classes, b));
        match (ia, ib) {
            (Some(i), Some(j)) if i == j => {}
            (Some(i), Some(j)) => {
                // `b` against `a`'s class: its sense there, and every edge
                // of its own class turned with it.
                let turn = classes[i][&a] ^ reversed ^ classes[j][&b];
                let moved = classes.remove(j);
                let i = if j < i { i - 1 } else { i };
                classes[i].extend(moved.into_iter().map(|(e, o)| (e, o ^ turn)));
            }
            (Some(i), None) => {
                let o = classes[i][&a] ^ reversed;
                classes[i].insert(b, o);
            }
            (None, Some(j)) => {
                let o = classes[j][&b] ^ reversed;
                classes[j].insert(a, o);
            }
            (None, None) => classes.push([(a, false), (b, reversed)].into_iter().collect()),
        }
    }
    classes
        .into_iter()
        .map(|c| {
            let least = c.first_key_value().is_some_and(|(_, &o)| o);
            c.into_iter().map(|(e, o)| (e, o ^ least)).collect()
        })
        .collect()
}

/// **Every pair of one class's edges as a tie** ([`EdgeTie`]): its sense,
/// and each face of either read against each face of the other
/// ([`across`]), every edge's sheets read at the middle of the least.
///
/// # Errors
///
/// [`UnreadTie::EdgeSides`] where a face's side about the line does not
/// read.
fn class_ties<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    class: &[(EdgeKey, bool)],
    band: Band,
) -> Result<Vec<EdgeTie>, UnreadTie> {
    let geo: Vec<_> = class
        .iter()
        .map(|&(e, o)| Some((edge_geo(body, e)?, o)))
        .collect::<Option<_>>()
        .ok_or(UnreadTie::EdgeSides)?;
    let Some((first, _)) = geo.first() else {
        return Ok(Vec::new());
    };
    let at = first.p0.mid(first.p1);
    let sheets = |g: &super::EdgeGeo<T>| -> Result<[Sheet<T>; 2], UnreadTie> {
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
    let read: Vec<_> = geo
        .iter()
        .map(|(g, o)| Ok((g.key, *o, g.len, sheets(g)?)))
        .collect::<Result<_, UnreadTie>>()?;
    let mut ties = Vec::new();
    for (i, &(a, oa, la, sa)) in read.iter().enumerate() {
        for &(b, ob, lb, sb) in &read[i + 1..] {
            let arm = la.min(lb);
            let mut across_ = Vec::new();
            for &(fa, na, ra) in &sa {
                for &(fb, nb, rb) in &sb {
                    if fa == fb {
                        continue;
                    }
                    across_.push(((fa, fb), across((na, ra), rb, arm, band)?));
                    across_.push(((fb, fa), across((nb, rb), ra, arm, band)?));
                }
            }
            ties.push(EdgeTie {
                edges: [a, b],
                reversed: oa != ob,
                across: across_,
            });
        }
    }
    Ok(ties)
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
        Sign::Negative if std::env::var("M1").is_ok() => Ok(EdgeClass::Crease(geom_brep::Convexity::Concave)),
        Sign::Positive if std::env::var("M1").is_ok() => Ok(EdgeClass::Crease(geom_brep::Convexity::Convex)),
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

#[cfg(test)]
mod kind_rows {
    #![allow(clippy::expect_used, clippy::panic)]

    use super::self_ties;
    use crate::boolean::{Contact, ContactRecords};
    use crate::coincidence::{Backing, Cited, Cites};
    use crate::validate::UnreadTie;
    use crate::{Body, Cell};
    use geom_core::{Band, Point3, Tol};

    /// **Each kind a record inside one solid names is read or refused,
    /// named**: on the unit cube, a record of two of its corners is a
    /// vertex tie; one of two edges not end to end on one segment refuses
    /// `EdgeSpan`; a corner on an edge, a corner on a face, an edge on a
    /// face and two faces each refuse naming its kind; and where the
    /// census held a record on its citation, every record refuses
    /// `Held`. The records are not confirmed here: this reads only what
    /// the gate does with a confirmed one.
    #[test]
    fn each_kind_inside_a_solid_is_read_or_refused_named() {
        let body: Body<f64> = crate::test_support::mapped_cube(Point3::new, Tol::witness());
        let band = Band::linear(Tol::witness()).expect("the witness tolerance has a band");
        let at = |p: [f64; 3]| {
            body.vertex_points()
                .find(|(_, q)| q.equals_exactly(Point3::from_array(p)))
                .map(|(v, _)| v)
                .expect("a corner of the cube")
        };
        let (o, x, xy, xyz) = (
            at([0.0, 0.0, 0.0]),
            at([1.0, 0.0, 0.0]),
            at([1.0, 1.0, 0.0]),
            at([1.0, 1.0, 1.0]),
        );
        let edge = |a, b| {
            body.edges()
                .map(|(k, _)| k)
                .find(|&k| {
                    let (s, e) = crate::query::edge_ends(&body, k);
                    (s, e) == (a, b) || (s, e) == (b, a)
                })
                .expect("an edge of the cube")
        };
        let face_off = |v| {
            body.faces()
                .map(|(k, _)| k)
                .find(|&f| {
                    !crate::boolean::records::incident(&body, [Cell::Vertex(v), Cell::Face(f)])
                })
                .expect("a face off the corner")
        };
        let (ox, top) = (edge(o, x), edge(xy, xyz));
        let far = face_off(o);
        let records = |pairs: &[(Cell, Cell)]| {
            let mut out = ContactRecords::default();
            for &(a, b) in pairs {
                let contact = Contact::new(&body, a, b).expect("two cells apart");
                out.push(Cited::new(contact, Cites::one(Backing::Decided(0))));
            }
            out
        };
        let rows = [
            (Cell::Vertex(o), Cell::Vertex(xyz), None),
            (Cell::Edge(ox), Cell::Edge(top), Some(UnreadTie::EdgeSpan)),
            (
                Cell::Vertex(xyz),
                Cell::Edge(ox),
                Some(UnreadTie::VertexEdge),
            ),
            (
                Cell::Vertex(o),
                Cell::Face(far),
                Some(UnreadTie::VertexFace),
            ),
            (Cell::Edge(ox), Cell::Face(far), Some(UnreadTie::EdgeFace)),
        ];
        for (a, b, want) in rows {
            let read = self_ties(&body, &records(&[(a, b)]), false, band);
            let got = read.unread.first().map(|&(_, _, kind)| kind);
            assert_eq!(got, want, "{a:?} against {b:?}: {read:?}");
            assert_eq!(
                read.ties.vertices.len(),
                usize::from(want.is_none()),
                "{a:?} against {b:?} ties a vertex only where it is two vertices: {read:?}"
            );
        }
        let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
        let opposite = faces
            .iter()
            .flat_map(|&f| faces.iter().map(move |&g| (f, g)))
            .find(|&(f, g)| f != g && Contact::new(&body, Cell::Face(f), Cell::Face(g)).is_ok())
            .expect("two faces apart");
        let read = self_ties(
            &body,
            &records(&[(Cell::Face(opposite.0), Cell::Face(opposite.1))]),
            false,
            band,
        );
        assert_eq!(
            read.unread.first().map(|&(_, _, kind)| kind),
            Some(UnreadTie::FaceFace),
            "two faces: {read:?}"
        );
        let held = self_ties(
            &body,
            &records(&[(Cell::Vertex(o), Cell::Vertex(xyz))]),
            true,
            band,
        );
        assert!(
            held.ties.vertices.is_empty()
                && held
                    .unread
                    .iter()
                    .all(|&(_, _, kind)| kind == UnreadTie::Held),
            "a held record is no tie: {held:?}"
        );
    }
}
