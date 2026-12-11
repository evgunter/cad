//! **A line contact lowered to links** (`work/band/a-blend-names-a-line-contact-as-its-site.md`).
//!
//! A blend site is an edge or a recorded line contact: two cells of the
//! body, on two pieces of material or on one piece and itself, whose
//! interiors touch along a curve ([`topo::Contact`]). A blend of a
//! contact fills every void crescent at that line, and each crescent is
//! one [`Link`]: its two supports the faces that bound the crescent on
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
//! ends are where the touch leaves the two pieces' faces, and the body
//! records each as a touch of their boundary cells: the two records
//! whose cells bound one side's cell each. Each end runs into one plane
//! face per side, its cap, and the two caps lie on one stored plane:
//! the band is cut off there, as a ruled band is at its caps, and the
//! surgery merges the two caps across the line.

use geom::{Curve3, Surface};
use geom_core::{Band, Bounds, Point3, Size, UnitVec3, Vec3};
use topo::{Body, Cell, Contact, ContactRecords, EdgeKey, FaceKey};

use super::arms::{ArmRecord, Branch};
use super::battery::{classify_arm, decided_as, measured, support_axis_row};
use super::chain::{ContactEnd, Link, LinkAt, LinkEnds, Meet};
use super::{BlendError, BlendKind, ContactUnbuilt};
use geom_brep::Convexity;

/// One side of a contact: its cell, and the faces that meet the line on
/// that side (one, or the two of a seam).
struct Side {
    cell: Cell,
    faces: Vec<FaceKey>,
}

/// **Lower `contact` to one link per void crescent at its line**, in
/// crescent order (`+t` first, then `−t`).
///
/// # Errors
///
/// [`BlendError::ContactUnbuilt`] where `contact` is not one of the
/// body's records, is not a touch along a line, is transverse, has no
/// line the arms read, or does not end in one plane on both sides;
/// whatever [`classify_arm`] refuses at a crescent (the knife's room,
/// the chamfer's arm table).
pub(crate) fn lower<T: geom_brep::ScalarLanes + Bounds>(
    body: &Body<T>,
    records: &ContactRecords,
    contact: Contact,
    size: Size<T>,
    band: Band,
    kind: BlendKind,
) -> Result<Vec<Link<T, ArmRecord<T>>>, BlendError> {
    let unbuilt = |why| BlendError::ContactUnbuilt { contact, why };
    if !records.rows().iter().any(|r| r.record == contact) {
        return Err(unbuilt(ContactUnbuilt::Unrecorded));
    }
    let [c0, c1] = contact.cells();
    if matches!(c0, Cell::Vertex(_)) || matches!(c1, Cell::Vertex(_)) {
        return Err(unbuilt(ContactUnbuilt::NotALine));
    }
    let sides = [side(body, c0, contact)?, side(body, c1, contact)?];
    let surface = |f: FaceKey| {
        body.face_surface(f)
            .cloned()
            .map_err(|_| unbuilt(ContactUnbuilt::Line))
    };
    let sense = |f: FaceKey| {
        body.get_face(f)
            .map(|d| d.sense)
            .ok_or_else(|| unbuilt(ContactUnbuilt::Line))
    };
    let line = touch_line(body, &sides, &surface).ok_or_else(|| unbuilt(ContactUnbuilt::Line))?;
    let ends = contact_ends(body, records, contact, &sides, line)?;
    let (start, end) = (ends[0].point, ends[1].point);
    let length = (end - start).norm();
    let dir = UnitVec3::squared(end - start);
    let carrier = Curve3::Line(geom::Line { origin: start, dir });
    let extent = super::battery::extent_of(&carrier, T::zero(), length);
    let tau = dir.get();
    let p = start + tau * (length * T::from_f64(0.5));
    let normal = |f: FaceKey| -> Result<Vec3<T>, BlendError> {
        Ok(geom_brep::implicit_outward_normal(&surface(f)?, sense(f)?, p).vec())
    };
    let t = normal(sides[0].faces[0])?.cross(tau).normalize();
    let mut links = Vec::with_capacity(2);
    for (crescent, toward) in [(0u8, t), (1u8, -t)] {
        let at = LinkAt {
            meet: Meet::Contact(contact),
            crescent,
        };
        let face_a = facing(body, &sides[0], toward, tau, &normal)?;
        let face_b = facing(body, &sides[1], toward, tau, &normal)?;
        let (sa, sb) = (surface(face_a)?, surface(face_b)?);
        let (n_a, n_b) = (normal(face_a)?, normal(face_b)?);
        let senses = (sense(face_a)?, sense(face_b)?);
        // The material lies beyond each sheet, so the crescent between
        // them is void: a slit's side, read off the opposed normals.
        let convexity = Convexity::Concave;
        let convexity_margin = decided_as(
            geom_brep::MATERIAL_CUSP_SIDE,
            convexity,
            measured(n_a.dot(n_b)),
            band,
        );
        let (arm, blend, axis) = classify_arm(
            &sa,
            n_a,
            &sb,
            n_b,
            senses,
            &carrier,
            p,
            tau,
            extent,
            size,
            convexity,
            Branch::Knife(toward),
            (at, (face_a, face_b)),
            kind,
            band,
        )?;
        let support_axis =
            axis.map(|(relation, margin)| support_axis_row(face_a, face_b, relation, margin));
        links.push(Link {
            meet: Meet::Contact(contact),
            crescent,
            face_a,
            face_b,
            ends: LinkEnds::Contact(Box::new(ends)),
            arm,
            blend,
            convexity,
            convexity_margin,
            arm_len: extent,
            support_axis,
        });
    }
    Ok(links)
}

/// The side of `contact` its cell `cell` makes: the face, or a seam's
/// two faces.
fn side<T: geom_core::Decide>(
    body: &Body<T>,
    cell: Cell,
    contact: Contact,
) -> Result<Side, BlendError> {
    let unbuilt = |why| BlendError::ContactUnbuilt { contact, why };
    match cell {
        Cell::Face(f) => Ok(Side {
            cell,
            faces: vec![f],
        }),
        Cell::Edge(e) => {
            let sides =
                topo::readback::edge_sides(body, e).map_err(|_| unbuilt(ContactUnbuilt::Line))?;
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
fn touch_line<T: geom_core::Decide + Bounds>(
    body: &Body<T>,
    sides: &[Side; 2],
    surface: &impl Fn(FaceKey) -> Result<Surface<T>, BlendError>,
) -> Option<(Point3<T>, Vec3<T>)> {
    for s in sides {
        if let Cell::Edge(e) = s.cell {
            let (carrier, t0, _) = super::battery::carrier_of(body, e).ok()?;
            let Curve3::Line(l) = carrier else {
                return None;
            };
            return Some((l.origin + l.dir.get() * t0, l.dir.get()));
        }
    }
    let (sa, sb) = (
        surface(sides[0].faces[0]).ok()?,
        surface(sides[1].faces[0]).ok()?,
    );
    match (&sa, &sb) {
        (
            Surface::Cylinder {
                frame: f1,
                radius: r1,
            },
            Surface::Cylinder {
                frame: f2,
                radius: r2,
            },
        ) => {
            let (c1, a) = (f1.origin(), f1.axis());
            let d = f2.origin() - c1;
            let across = d - a * d.dot(a);
            let dist = across.norm();
            let u = across / dist;
            let (r1, r2) = (r1.get(), r2.get());
            // Outside each other the cylinders touch on the segment
            // between their axes; one inside the other, on the far side
            // of the inner one.
            let outside = (dist - (r1 + r2)).abs().lo() <= (dist - (r1 - r2).abs()).abs().lo();
            let foot = if outside || r1.lo() > r2.lo() {
                c1 + u * r1
            } else {
                c1 - u * r1
            };
            Some((foot, a))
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
fn bounds<T: geom_core::Decide>(body: &Body<T>, cell: Cell, x: Cell) -> bool {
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

/// **The contact's two ends**, in the line's direction: each a record of
/// the body whose two cells bound the contact's two cells, its point
/// where the line leaves them, and the plane face each side runs into
/// there.
fn contact_ends<T: geom_core::Decide + Bounds>(
    body: &Body<T>,
    records: &ContactRecords,
    contact: Contact,
    sides: &[Side; 2],
    (origin, dir): (Point3<T>, Vec3<T>),
) -> Result<[ContactEnd<T>; 2], BlendError> {
    let unbuilt = |why| BlendError::ContactUnbuilt { contact, why };
    let mut ends = Vec::new();
    for row in records.rows() {
        let [x, y] = row.record.cells();
        let placed = if bounds(body, sides[0].cell, x) && bounds(body, sides[1].cell, y) {
            [x, y]
        } else if bounds(body, sides[0].cell, y) && bounds(body, sides[1].cell, x) {
            [y, x]
        } else {
            continue;
        };
        let point = placed
            .iter()
            .find_map(|&c| end_point(body, c, (origin, dir)))
            .ok_or_else(|| unbuilt(ContactUnbuilt::Ends))?;
        let cap_of = |k: usize| {
            cap(body, placed[k], &sides[k].faces).ok_or_else(|| unbuilt(ContactUnbuilt::Caps))
        };
        let caps = [cap_of(0)?, cap_of(1)?];
        let one_plane = matches!(body.face_surface(caps[0]), Ok(Surface::Plane { .. }))
            && body.get_face(caps[0]).map(|f| f.surface)
                == body.get_face(caps[1]).map(|f| f.surface);
        if !one_plane {
            return Err(unbuilt(ContactUnbuilt::Caps));
        }
        ends.push(ContactEnd {
            record: row.record,
            point,
            caps,
        });
    }
    let [a, b] = <[ContactEnd<T>; 2]>::try_from(ends).map_err(|_| unbuilt(ContactUnbuilt::Ends))?;
    // Along the line's direction: the start first.
    let along = |e: &ContactEnd<T>| (e.point - origin).dot(dir);
    Ok(if along(&a).lo() <= along(&b).lo() {
        [a, b]
    } else {
        [b, a]
    })
}

/// Where the line `(origin, dir)` leaves `cell`: a vertex's point, or
/// where it crosses a circle's plane or meets a line.
fn end_point<T: geom_core::Decide + Bounds>(
    body: &Body<T>,
    cell: Cell,
    (origin, dir): (Point3<T>, Vec3<T>),
) -> Option<Point3<T>> {
    match cell {
        Cell::Vertex(v) => super::surgery::point_of(body, v),
        Cell::Edge(e) => {
            let (carrier, t0, _) = super::battery::carrier_of(body, e).ok()?;
            match carrier {
                Curve3::Circle(c) => {
                    let n = c.axis();
                    let t = (carrier.eval(t0) - origin).dot(n) / dir.dot(n);
                    Some(origin + dir * t)
                }
                Curve3::Line(l) => {
                    let d2 = l.dir.get();
                    let w = origin - l.origin;
                    let b = dir.dot(d2);
                    let t = (b * d2.dot(w) - dir.dot(w)) / (T::one() - b * b);
                    Some(origin + dir * t)
                }
                _ => None,
            }
        }
        Cell::Face(_) => None,
    }
}

/// The one face about the end cell `cell` that is not one of the
/// side's supports: the cap the side runs into.
fn cap<T: geom_core::Decide>(body: &Body<T>, cell: Cell, supports: &[FaceKey]) -> Option<FaceKey> {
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

/// The side's support facing `toward`: its one face, or the face of its
/// seam whose material leaves the line along `toward`.
fn facing<T: geom_core::Decide + Bounds>(
    body: &Body<T>,
    side: &Side,
    toward: Vec3<T>,
    tau: Vec3<T>,
    normal: &impl Fn(FaceKey) -> Result<Vec3<T>, BlendError>,
) -> Result<FaceKey, BlendError> {
    let [f] = side.faces[..] else {
        let Cell::Edge(e) = side.cell else {
            unreachable!("a side of two faces is a seam's")
        };
        let sides = topo::readback::edge_sides(body, e)
            .map_err(|_| super::surgery::unresolved(topo::EntityId::Edge(e), "a contact's seam"))?;
        let (plus, minus) = sides.faces();
        // The plus face leaves its edge along `n × τ` for `τ` its
        // half-edge's direction (`arms::inward_unit`); the seam's line
        // runs along `±τ`, and the minus face leaves the other way.
        let he_dir = he_direction(body, e).unwrap_or(tau);
        let inward = normal(plus)?.cross(he_dir);
        return Ok(if inward.dot(toward).lo() > T::zero().lo() {
            plus
        } else {
            minus
        });
    };
    Ok(f)
}

/// The direction of `edge`'s `he_plus` traversal along its line.
fn he_direction<T: geom_core::Decide + Bounds>(body: &Body<T>, edge: EdgeKey) -> Option<Vec3<T>> {
    let (carrier, _, _) = super::battery::carrier_of(body, edge).ok()?;
    let Curve3::Line(l) = carrier else {
        return None;
    };
    Some(l.dir.get())
}
