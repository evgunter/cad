//! **Whether two faces' own points say that they lie on two carriers**
//! ([`carriers_part`]): what a reader of the area two faces may share asks
//! where the face-pair door answers two carriers.
//!
//! That answer is of the carriers. Two carriers of one kind are read apart
//! by one point known on one face, and two of two kinds compare nothing
//! ([`crate::carrier_pair::PairVerdict`]), so both hold of two faces that
//! stay within the band of each other over the area they share: a short coin
//! on a long plate turned a few `ε` under it, or a washer in a slow taper,
//! whose apex is far off and moves by the rounding of its radii. Two faces
//! that rest so are a rest.

use geom::Surface;
use geom_core::{Band, Decide, Margin, Point3, Share, Sign, Vec3};

use super::{CensusRead, decide};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment, placement_unheld};
use crate::entity::FaceKey;
use crate::face_regions::FaceRegions;
use crate::live::BoundaryMember;

/// What two faces' points say of their two carriers ([`carriers_part`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Parting {
    /// Each face has a point past the band from the other's carrier.
    Each,
    /// No point read of one face is past the band from the other's carrier,
    /// and there the two face the same way.
    OneWay,
    /// No point read of one face is past the band from the other's carrier.
    Neither,
}

/// **Whether each of two faces leaves the other's carrier**: holds a point
/// decided past the band from it. The two may still lie within the band of
/// each other over a strip: two carriers that meet along a line open from it
/// as a wedge does, and the strip is where the wedge is thinner than the
/// band. That is a contact along a line, and no rest.
///
/// Each face is asked, since the area they share is part of both: a block that
/// stands on a long plate tilted under it stays in the band of the plate,
/// whatever the plate's far corner does.
///
/// The points of a face are its boundary's ([`stations`]) and, where none of
/// those is past the band, points inside it ([`inside`]): a disc and a cap on
/// one rim share their whole boundary. A face none of whose points is past
/// the band is not shown to lie on the other's carrier, only not shown to
/// leave it. A spline's carrier has no distance read here, so a face is never
/// shown to leave one.
///
/// The face-pair door answers two carriers by a point known on either face,
/// which need not be one of the area they share.
pub(super) fn carriers_part<T: geom_brep::ScalarLanes>(
    regions: &mut FaceRegions<'_, T>,
    (fa, fb): (FaceKey, FaceKey),
    band: Band,
) -> Parting {
    let body = regions.body();
    for (x, y) in [(fa, fb), (fb, fa)] {
        let Some(reach) = regions.region(x).ok().map(|region| region.ball().radius()) else {
            return Parting::Neither;
        };
        let (Ok(on), Ok(other)) = (body.proven_face(x).surface(), body.proven_face(y).surface())
        else {
            return Parting::Neither;
        };
        let known = stations(body, x);
        let leaves = |p| {
            stand_off(other, p).is_some_and(|off| {
                decide(CensusRead::OffSurface, Margin::of(off.abs()), band) == Ok(Sign::Positive)
            })
        };
        if known.iter().any(|&(p, _)| leaves(p))
            || inside(body, x, on, &known, reach, band).any(leaves)
        {
            continue;
        }
        let normal = |f: FaceKey, surface, p| {
            geom_brep::implicit_outward_normal(surface, body.proven_face(f).sense(), p).vec()
        };
        // The normals' cosine over the face's reach. One that does not read
        // is on a carrier's degenerate locus, where the others speak.
        let same = known
            .iter()
            .map(|&(p, _)| normal(x, on, p).dot(normal(y, other, p)))
            .filter(|cos| !cos.is_poison())
            .reduce(T::min)
            .is_some_and(|least| {
                decide(CensusRead::OneWay, Margin::of(least * reach), band) == Ok(Sign::Positive)
            });
        return if same {
            Parting::OneWay
        } else {
            Parting::Neither
        };
    }
    Parting::Each
}

/// Points known on `face`, each with the directions its boundary runs in
/// there: each edge at every eighth of its span, and each vertex that stands
/// alone. A circle's farthest point from a plane is within a sixteenth of a
/// turn of one of them, so what they read of it is at least `cos 22.5°` of
/// what it reaches.
fn stations<T: Decide>(body: &Body<T>, face: FaceKey) -> Vec<(Point3<T>, Vec<Vec3<T>>)> {
    let mut out = Vec::new();
    for member in body.proven_face(face).boundary() {
        match member {
            BoundaryMember::Edge { edge, .. } => {
                let Some(curve) = edge.certified() else {
                    continue;
                };
                let (t0, t1) = curve.params();
                out.extend((0..=8_u32).map(|k| {
                    let t = T::station(t0, t1, k, 8_u32);
                    let along = curve.carrier().deriv(t).normalize();
                    (curve.carrier().eval(t), vec![along])
                }));
            }
            BoundaryMember::Isolated { point, .. } => {
                let axes = [
                    Vec3::new(T::one(), T::zero(), T::zero()),
                    Vec3::new(T::zero(), T::one(), T::zero()),
                    Vec3::new(T::zero(), T::zero(), T::one()),
                ];
                out.push((point, axes.to_vec()));
            }
        }
    }
    out
}

/// Points placed strictly inside `face`, past the band from its boundary:
/// from each of its boundary's points `known`, steps along its surface to
/// either side of the boundary, from the face's reach down by halves.
fn inside<'a, T: geom_brep::ScalarLanes>(
    body: &'a Body<T>,
    face: FaceKey,
    on: &'a Surface<T>,
    known: &'a [(Point3<T>, Vec<Vec3<T>>)],
    reach: T,
    band: Band,
) -> impl Iterator<Item = Point3<T>> + 'a {
    let ways = known.iter().flat_map(move |(p, along)| {
        along.iter().flat_map(move |&t| {
            let way = geom_brep::implicit_gradient(on, *p).cross(t).normalize();
            [(*p, way), (*p, -way)]
        })
    });
    ways.flat_map(move |(p, way)| {
        (0..12_u32).filter_map(move |k| {
            let step = reach * T::share(Share::of(1_u32, 1_u32 << k));
            let q = p + way * step;
            let q = onto(on, q)?;
            matches!(
                placement_unheld(body, face, q, band),
                Ok((CurvedPlacement::Trim(Some(FaceContainment::In)), ..))
            )
            .then_some(q)
        })
    })
}

/// How far `p` stands off `surface`, signed along its gradient there; for a
/// cone, off the nearer nappe's line, which no point of it is nearer than,
/// and for an elliptic cylinder a floor on it.
/// A spheroid's is its residual: its sign on the band is the distance's, which
/// it agrees with to first order beside the surface, and past the band it is
/// no measure of how far. `None` for a surface with no implicit form.
fn stand_off<T: Decide>(surface: &Surface<T>, p: Point3<T>) -> Option<T> {
    let axis = surface.axis_line();
    let off_axis = axis.map(|axis| axis.distance(p));
    Some(match *surface {
        Surface::Plane { .. } | Surface::Cone(_) | Surface::Spheroid { .. } => {
            geom_brep::implicit_residual(surface, p)
        }
        Surface::Sphere { frame, radius, .. } => (p - frame.origin()).norm() - radius.get(),
        Surface::Cylinder { radius, .. } => off_axis? - radius.get(),
        Surface::EllipticCylinder { frame, section } => {
            geom_brep::elliptic_stand_off(frame, section, p)
        }
        Surface::Torus { .. } | Surface::Spindle { .. } => {
            let (major, minor) = surface.revolved_radii();
            crate::solid_contain::torus_elevation(axis?, major, minor, p)
        }
        Surface::Nurbs(_) | Surface::Approx(_) => return None,
    })
}

/// A point of `surface` beside `q`: its foot, and on a spheroid the point on
/// the ray to `q` from its centre. `None` for a surface with no implicit form.
fn onto<T: Decide>(surface: &Surface<T>, q: Point3<T>) -> Option<Point3<T>> {
    if let Surface::Spheroid { frame, radii } = *surface {
        let (x, y, h) = frame.local(q);
        let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
        let out = ((x / a).powi(2) + (y / a).powi(2) + (h / c).powi(2)).sqrt();
        return Some(frame.origin() + (q - frame.origin()) / out);
    }
    let up = geom_brep::implicit_gradient(surface, q).normalize();
    Some(q - up * stand_off(surface, q)?)
}
