//! **A line contact lowered to links** (`work/band/a-blend-names-a-line-contact-as-its-site.md`).
//!
//! A blend site is an edge or a recorded line contact: two cells of the
//! body, on two pieces of material or on one piece and itself, whose
//! interiors touch along a curve ([`topo::Contact`]). A blend of a
//! contact fills every void crescent at that line, and each crescent is
//! one [`Link`](super::chain::Link): its two supports the faces that bound the crescent on
//! either side of the touch, its ball resting in the void between them.
//! The arms, the predicates and the surgery read it as they read an
//! edge's link. Each such link stands alone, joined to no other link.
//!
//! **The touch.** A side of the contact is a face, or an edge whose two
//! faces lie on one surface (a seam of that surface): either way the
//! material on that side meets the line in one smooth sheet. Two such
//! sheets touching along a line from opposite sides are tangent there,
//! so the crescents open on both sides of it, along `±t` for `t` the
//! sheets' common tangent across the line, and each is a knife's
//! (`Branch::Knife`). A side whose edge is a crease of two surfaces
//! makes a transverse touch, whose notches are the rim arms' and whose
//! carve is not built ([`ContactUnbuilt::Transverse`]).
//!
//! **The line and its ends.** The line is a side's edge where one side
//! is an edge, and otherwise the ruling where the two sheets touch
//! (two cylinders on parallel axes, or a cylinder on a plane). Its two
//! ends are where the touch leaves a piece's face, and the body records
//! each as a touch of the two sides' cells there: the two records other
//! than the contact's own whose cells each bound one side's cell or are
//! that cell. Where both pieces stop at an end, its record's two cells
//! bound the two sides' cells, and the end runs into one plane face per
//! side, its cap. Where only one piece stops (a shorter piece, or one
//! offset along the line), the record pairs a boundary cell of the piece
//! that stops with the other side's own face, which runs on past the
//! end: the end runs into the one cap of the piece that stops, and the
//! band ends where that cap meets the other piece's wall. A side that
//! runs on as a seam of its surface (an edge) is not built there
//! ([`ContactUnbuilt::RunsOnASeam`]): the trim across its wall would
//! cross the seam at the touch.
//!
//! The caps of an end are one plane by geometry, not by surface key: the
//! battery decides each cap's plane through the touch and square to the
//! line over the end's extent, so every point of either cap lies within
//! the band of the other's plane (`battery::contact_caps_square`,
//! `BlendDecision::ContactCapsOnePlane`), so a union that left them on two
//! coplanar stored planes builds as one that left them on one, and two
//! caps that are not one plane refuse [`ContactUnbuilt::Caps`]. The band
//! is cut off there, as a ruled band is at its caps. Where both pieces
//! stop, the surgery fuses the two caps across the line, restating the
//! rims of the one that goes on the plane of the one that stays; where
//! one runs on, it ends the band in the one cap and trims the wall that
//! runs on along the cap's plane.

use geom::{Curve3, Surface};
use geom_core::{Decide, Point3, Real, UnitVec3, Vec3};
use topo::{Body, Cell, Contact, ContactRecords, FaceKey};

use super::chain::{ContactEnd, ContactSite, Crescent};
use super::{BlendError, ContactUnbuilt};

/// One side of a contact: its cell, and the faces that meet the line on
/// that side (one, or the two of a seam).
struct Side {
    cell: Cell,
    faces: Vec<FaceKey>,
}

/// **One void crescent of a contact, read before any arm**: its site,
/// its two supports (side 0's, then side 1's), and the line it runs
/// along. The battery reads the arm off it ([`super::battery`]).
pub(crate) struct CrescentRead<T: Real> {
    /// The crescent's site: the contact, its number, the line's ends.
    pub(crate) site: ContactSite<T>,
    /// The support on each side: `face_a` then `face_b`.
    pub(crate) faces: (FaceKey, FaceKey),
    /// The touch line, from the first end to the second.
    pub(crate) carrier: Curve3<T>,
    /// The line's length.
    pub(crate) length: T,
}

/// **Lower `contact` to its two void crescents**, in crescent order: the
/// first opens along `n × τ` for `n` the first side's outward normal and
/// `τ` the line's direction, the second the other way.
///
/// # Errors
///
/// [`BlendError::ContactUnbuilt`] where `contact` is not one of the
/// body's records, is not a touch along a line, is transverse, has no
/// line the arms read, or does not end in one plane on both sides.
pub(crate) fn crescents<T: Decide>(
    body: &Body<T>,
    records: &ContactRecords,
    contact: Contact,
) -> Result<[CrescentRead<T>; 2], BlendError> {
    let unbuilt = |why| BlendError::ContactUnbuilt { contact, why };
    if !records.rows().iter().any(|r| r.record == contact) {
        return Err(unbuilt(ContactUnbuilt::Unrecorded));
    }
    let [c0, c1] = contact.cells();
    if matches!(c0, Cell::Vertex(_)) || matches!(c1, Cell::Vertex(_)) {
        return Err(unbuilt(ContactUnbuilt::NotALine));
    }
    let sides = [side(body, c0, contact)?, side(body, c1, contact)?];
    let line = touch_line(body, &sides).ok_or_else(|| unbuilt(ContactUnbuilt::Line))?;
    let ends = contact_ends(body, records, contact, &sides, line)?;
    let (dir, length) = (ends[1].point - ends[0].point).direction_and_length();
    let carrier = Curve3::Line(geom::Line {
        origin: ends[0].point,
        dir: UnitVec3::squared(dir),
    });
    let read = |crescent| -> Result<CrescentRead<T>, BlendError> {
        Ok(CrescentRead {
            site: ContactSite {
                contact,
                crescent,
                ends,
            },
            faces: (
                facing(body, &sides[0], 0, crescent, &ends, contact)?,
                facing(body, &sides[1], 1, crescent, &ends, contact)?,
            ),
            carrier: carrier.clone(),
            length,
        })
    };
    let [first, second] = Crescent::BOTH.map(read);
    Ok([first?, second?])
}

/// The side of `contact` its cell `cell` makes: the face, or a seam's
/// two faces.
fn side<T: Decide>(body: &Body<T>, cell: Cell, contact: Contact) -> Result<Side, BlendError> {
    let unbuilt = |why| BlendError::ContactUnbuilt { contact, why };
    match cell {
        Cell::Face(f) => Ok(Side {
            cell,
            faces: vec![f],
        }),
        Cell::Edge(e) => {
            let sides = topo::readback::edge_sides(body, e).map_err(|_| {
                super::surgery::unresolved(topo::EntityId::Edge(e), "a contact side's two faces")
            })?;
            let (a, b) = sides.surfaces();
            if a != b {
                return Err(unbuilt(ContactUnbuilt::Transverse));
            }
            let (fa, fb) = sides.faces();
            Ok(Side {
                cell,
                faces: vec![fa, fb],
            })
        }
        Cell::Vertex(_) => Err(unbuilt(ContactUnbuilt::NotALine)),
    }
}

/// **The touch line**: a side's edge where a side is an edge, else the
/// ruling where the two sheets touch. A point on it and its direction.
///
/// Two cylinders touch where their axes' common normal meets them. Which
/// side of each axis is read off the sense bits, not off a distance: a
/// cylinder's implicit gradient points away from its axis
/// (`geom_brep::implicit_gradient`), so `sense` true puts its material
/// inside. Two rods (both inside) touch between their axes; a rod in a
/// bore (one inside) touches on the bore's wall, along the common normal
/// from the bore's axis through the rod's. Two cylinders whose material
/// is outside both meet in no line contact of material.
///
/// The axes are not checked parallel, nor a cylinder's axis parallel to
/// the plane: the line is read off the record's cells, and a skew pair
/// touches at a point. Where such a point is recorded as a touch of two
/// faces, no two records bound the pair at the line's ends, and the
/// contact refuses as [`ContactUnbuilt::Ends`].
fn touch_line<T: Decide>(body: &Body<T>, sides: &[Side; 2]) -> Option<(Point3<T>, Vec3<T>)> {
    for s in sides {
        if let Cell::Edge(e) = s.cell {
            let (carrier, t0, _) = super::battery::carrier_of(body, e).ok()?;
            let Curve3::Line(l) = carrier else {
                return None;
            };
            return Some((l.origin + l.dir.get() * t0, l.dir.get()));
        }
    }
    let read = |f: FaceKey| Some((body.face_surface(f).ok()?.clone(), body.get_face(f)?.sense));
    let ((sa, inside_a), (sb, inside_b)) = (read(sides[0].faces[0])?, read(sides[1].faces[0])?);
    match (&sa, &sb) {
        (
            Surface::Cylinder {
                frame: fa,
                radius: ra,
            },
            Surface::Cylinder {
                frame: fb,
                radius: rb,
            },
        ) => {
            let axis = fa.axis();
            let across = |from: Point3<T>, to: Point3<T>| {
                let d = to - from;
                (d - axis * d.dot(axis)).direction_and_length().0
            };
            let (ca, cb) = (fa.origin(), fb.origin());
            let foot = match (inside_a.same_sense(), inside_b.same_sense()) {
                (true, true) => ca + across(ca, cb) * ra.get(),
                (true, false) => cb + across(cb, ca) * rb.get(),
                (false, true) => ca + across(ca, cb) * ra.get(),
                (false, false) => return None,
            };
            Some((foot, axis))
        }
        (Surface::Cylinder { frame, .. }, Surface::Plane { frame: plane })
        | (Surface::Plane { frame: plane }, Surface::Cylinder { frame, .. }) => {
            let (c, m) = (frame.origin(), plane.axis());
            Some((c - m * (c - plane.origin()).dot(m), frame.axis()))
        }
        _ => None,
    }
}

/// Whether `x` is a cell of `cell`'s boundary.
fn bounds<T: Decide>(body: &Body<T>, cell: Cell, x: Cell) -> bool {
    match (cell, x) {
        (Cell::Face(f), Cell::Edge(e)) => topo::readback::edge_sides(body, e).is_ok_and(|s| {
            let (a, b) = s.faces();
            a == f || b == f
        }),
        (Cell::Face(f), Cell::Vertex(v)) => {
            body.faces_of_vertex(v).is_some_and(|fs| fs.contains(&f))
        }
        (Cell::Edge(e), Cell::Vertex(v)) => {
            body.edge_vertices(e).is_some_and(|(a, b)| a == v || b == v)
        }
        _ => false,
    }
}

/// Whether `x` is `cell` itself or a cell of its boundary: a side's
/// cell at an end of the touch, the side running on or stopping there.
fn meets<T: Decide>(body: &Body<T>, cell: Cell, x: Cell) -> bool {
    x == cell || bounds(body, cell, x)
}

/// **The contact's two ends**, in the body's record order: each a record
/// of the body, other than the contact's own, whose two cells each bound
/// one of the contact's two cells or are that cell, at least one bounding
/// it (that side stops there); its point where the line leaves the side
/// that stops; and the plane face each side runs into there. A side that
/// runs on past the end (its cell at the end is its own face) runs into
/// the cap of the side that stops, so both entries name that one cap.
fn contact_ends<T: Decide>(
    body: &Body<T>,
    records: &ContactRecords,
    contact: Contact,
    sides: &[Side; 2],
    (origin, dir): (Point3<T>, Vec3<T>),
) -> Result<[ContactEnd<T>; 2], BlendError> {
    let unbuilt = |why| BlendError::ContactUnbuilt { contact, why };
    let mut ends = Vec::new();
    for row in records.rows() {
        if row.record == contact {
            continue;
        }
        let [x, y] = row.record.cells();
        let placed = if meets(body, sides[0].cell, x) && meets(body, sides[1].cell, y) {
            [x, y]
        } else if meets(body, sides[0].cell, y) && meets(body, sides[1].cell, x) {
            [y, x]
        } else {
            continue;
        };
        let runs = [0, 1].map(|k| crate::blend::chain::runs_on(contact, placed, k));
        if runs[0] && runs[1] {
            continue;
        }
        // A side that runs on as a seam of its surface: its trim across
        // the wall would cross the seam at the touch, which the carve does
        // not build.
        if (0..2).any(|k| runs[k] && !matches!(sides[k].cell, Cell::Face(_))) {
            return Err(unbuilt(ContactUnbuilt::RunsOnASeam));
        }
        let point = (0..2)
            .filter(|&k| !runs[k])
            .find_map(|k| end_point(body, placed[k], (origin, dir)))
            .ok_or_else(|| unbuilt(ContactUnbuilt::Ends))?;
        let cap_of = |k: usize| {
            cap(body, placed[k], &sides[k].faces).ok_or_else(|| unbuilt(ContactUnbuilt::Caps))
        };
        let caps = match runs {
            [true, _] => {
                let cap = cap_of(1)?;
                [cap, cap]
            }
            [_, true] => {
                let cap = cap_of(0)?;
                [cap, cap]
            }
            _ => [cap_of(0)?, cap_of(1)?],
        };
        ends.push(ContactEnd {
            record: row.record,
            point,
            cells: placed,
            caps,
        });
    }
    <[ContactEnd<T>; 2]>::try_from(ends).map_err(|_| unbuilt(ContactUnbuilt::Ends))
}

/// Where the line `(origin, dir)` (`dir` a unit) leaves `cell`: a
/// vertex's point, or the foot on the line of an edge's start point.
///
/// The start point may stand far from the touch (a plate's rim runs the
/// plate's width), so the foot is the crossing only where the whole cap
/// the edge bounds lies in one plane square to the line through it. An
/// end that is built does: before the band is minted, the battery
/// decides one reading per end (`BlendDecision::ContactCapsOnePlane`) that
/// bounds every point of both caps, the far start point included, within
/// the band's zero width of the plane square to the line through this
/// point. It refuses [`ContactUnbuilt::Caps`] otherwise. So no crossing
/// is solved, and nothing divides by a cosine that could vanish.
fn end_point<T: Decide>(
    body: &Body<T>,
    cell: Cell,
    (origin, dir): (Point3<T>, Vec3<T>),
) -> Option<Point3<T>> {
    let on = match cell {
        Cell::Vertex(v) => return super::surgery::point_of(body, v),
        Cell::Edge(e) => {
            let (carrier, t0, _) = super::battery::carrier_of(body, e).ok()?;
            carrier.eval(t0)
        }
        Cell::Face(_) => return None,
    };
    Some(origin + dir * (on - origin).dot(dir))
}

/// The one face about the end cell `cell` that is not one of the
/// side's supports: the cap the side runs into.
fn cap<T: Decide>(body: &Body<T>, cell: Cell, supports: &[FaceKey]) -> Option<FaceKey> {
    let around = match cell {
        Cell::Edge(e) => {
            let (a, b) = topo::readback::edge_sides(body, e).ok()?.faces();
            vec![a, b]
        }
        Cell::Vertex(v) => body.faces_of_vertex(v)?,
        Cell::Face(_) => return None,
    };
    let mut caps = around.into_iter().filter(|f| !supports.contains(f));
    let cap = caps.next()?;
    caps.all(|f| f == cap).then_some(cap)
}

/// **Side `k`'s support for crescent `crescent`**: its one face, or the
/// face of its seam that leaves the line toward that crescent.
///
/// Read off the traversal, not a normal. A seam's plus face leaves its
/// edge along `n × τ_he` for `n` its outward normal and `τ_he` the
/// plus half-edge's direction (`arms::inward_unit`), its minus face the
/// other way. The first crescent opens along `n₀ × τ`, `n₀` the first
/// side's outward normal and `τ` the line's direction from its first end:
/// the touch is tangent, so the second side's normal there is `−n₀`.
/// So the plus face opens toward the first crescent exactly when its
/// edge runs along the line (its start vertex at the first end's record)
/// on the first side, or against it on the second.
fn facing<T: Decide>(
    body: &Body<T>,
    side: &Side,
    k: usize,
    crescent: Crescent,
    ends: &[ContactEnd<T>; 2],
    contact: Contact,
) -> Result<FaceKey, BlendError> {
    let [f] = side.faces[..] else {
        let Cell::Edge(e) = side.cell else {
            unreachable!("a side of two faces is a seam's")
        };
        let unbuilt = || BlendError::ContactUnbuilt {
            contact,
            why: ContactUnbuilt::Ends,
        };
        let sides = topo::readback::edge_sides(body, e).map_err(|_| {
            super::surgery::unresolved(topo::EntityId::Edge(e), "a contact side's seam faces")
        })?;
        let (plus, minus) = sides.faces();
        let start = body
            .get_half_edge(sides.plus.half_edge)
            .map(|h| h.start)
            .ok_or_else(|| {
                super::surgery::unresolved(
                    topo::EntityId::HalfEdge(sides.plus.half_edge),
                    "a contact side's seam half-edge",
                )
            })?;
        let at = |j: usize| ends[j].record.cells().contains(&Cell::Vertex(start));
        let along = match (at(0), at(1)) {
            (true, false) => true,
            (false, true) => false,
            _ => return Err(unbuilt()),
        };
        let plus_opens_first = along != (k == 1);
        return Ok(if plus_opens_first == (crescent == Crescent::First) {
            plus
        } else {
            minus
        });
    };
    Ok(f)
}
