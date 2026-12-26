//! **A trimmed spheroid face's region**, read as a sphere face's
//! ([`crate::sphere_region`]).
//!
//! The map [`Shrink`] takes a spheroid onto the sphere of its lesser
//! radius about its centre: the lengths across its axis and the heights
//! along it are each scaled, by a factor of at most one. A boundary edge is
//! a plane's section of the spheroid, so its image is a plane's section of
//! the sphere, a circle, at the edge's own parameter; and a point is on the
//! face's side of an edge exactly where its image is on the image's side.
//! So the side is the sphere reader's, of the images.
//!
//! **No margin read on the images is more than the body's own.** The map
//! draws any two points together or leaves their distance as it is, so a
//! crossing decided apart from another there is as far apart on the body,
//! and what an edge stands off the spheroid by is no more there. What the map
//! does shrink is the room: a point past the band from every edge may stand in
//! band of an image, where the reader refuses.
//!
//! The boundary comes first and is metric, so it is read on the body: a point
//! is asked against each edge's own carrier ([`Region::on_edge`]).

use std::sync::OnceLock;

use geom::Curve3;
use geom_brep::curve_pair::on_surface::Charted;
use geom_core::{Band, Decide, Point3, Size, UnitVec3, Vec3};

use crate::body::Body;
use crate::entity::FaceKey;
use crate::read_as::ReadAs;
use crate::region::{self, Placed, Region, RegionEdge, RegionRefusal, circle_edge_hit};
use crate::solid_contain::PointInSolidError;
use crate::sphere_region::{SphereFaceRegion, SphereRegionRead};

/// **The map of a spheroid onto the sphere of its lesser radius** (module
/// docs).
#[derive(Clone, Copy, Debug)]
struct Shrink<T: geom_core::Real> {
    frame: geom::Frame<T>,
    /// The factor of the lengths across the axis, and of the heights along
    /// it.
    across: T,
    along: T,
}

impl<T: Decide> Shrink<T> {
    fn of(frame: geom::Frame<T>, radii: geom::SpheroidRadii<T>) -> Self {
        let least = radii.least();
        Self {
            frame,
            across: least / radii.equatorial_radius(),
            along: least / radii.polar_radius(),
        }
    }

    /// `v` with its part across the axis and its part along it scaled.
    fn scaled(&self, v: Vec3<T>, (across, along): (T, T)) -> Vec3<T> {
        let axis = self.frame.axis();
        let up = v.dot(axis);
        (v - axis * up) * across + axis * (up * along)
    }

    fn vec(&self, v: Vec3<T>) -> Vec3<T> {
        self.scaled(v, (self.across, self.along))
    }

    fn point(&self, p: Point3<T>) -> Point3<T> {
        let centre = self.frame.origin();
        centre + self.vec(p - centre)
    }

    /// **The image of a conic of the spheroid**, a circle run at the conic's
    /// own parameter. `None` for a carrier that is no conic.
    ///
    /// # Panics
    ///
    /// Where the image's radius is no size, which a size scaled by a
    /// quotient of two sizes is.
    fn conic(&self, carrier: &Curve3<T>) -> Option<Curve3<T>> {
        let conic = carrier.conic()?;
        let toward_start = self.vec(conic.semi_diameters().0);
        let centre = self.point(conic.point_at(T::zero())) - toward_start;
        // A plane's normal goes by the inverse of the map.
        let normal = self.scaled(conic.axis(), (T::one() / self.across, T::one() / self.along));
        let frame = geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            centre,
            UnitVec3::chord(normal).0,
            toward_start,
        ));
        let Ok(radius) = Size::new(toward_start.norm()) else {
            unreachable!("a semi-axis scaled by a quotient of two sizes is a size")
        };
        Some(Curve3::Circle(geom::Circle::new(frame, radius)))
    }

    /// `edge` on its image.
    fn edge(&self, edge: &RegionEdge<T>) -> Option<RegionEdge<T>> {
        Some(RegionEdge {
            carrier: self.conic(&edge.carrier)?,
            covered: OnceLock::new(),
            ..edge.clone()
        })
    }
}

/// A trimmed spheroid face's boundary, and its image's region (module docs).
#[derive(Clone, Debug)]
pub(crate) struct SpheroidFaceRegion<T: geom_core::Real> {
    shrink: Shrink<T>,
    /// The boundary on the body's own carriers.
    edges: Vec<RegionEdge<T>>,
    /// The region the edges' images bound on the sphere.
    image: SphereFaceRegion<T>,
}

/// `face`'s region on its own spheroid, or `None` where an edge of it is no
/// conic, or is a gap in the boundary ([`region::boundary`]). Read as `A`
/// takes the body.
///
/// # Errors
///
/// [`PointInSolidError::CorruptFace`] for a key that does not resolve or a
/// surface that is no spheroid; a face with no outline as
/// [`region::boundary`] refuses it.
///
/// # Panics
///
/// As [`crate::sphere_region::sphere_face_region`].
pub(crate) fn spheroid_face_region_as<A: ReadAs<T, At: Decide>, T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Option<SpheroidFaceRegion<A::At>>, PointInSolidError> {
    let f = body
        .get_face(face)
        .ok_or(PointInSolidError::CorruptFace { face })?;
    let admits = &[geom::CurveKind::Circle, geom::CurveKind::Ellipse];
    let Some(edges) = region::boundary::<A, T>(body, face, admits)? else {
        return Ok(None);
    };
    let surface = body
        .proven_face(face)
        .surface()
        .map_err(|_| PointInSolidError::PendingFace { face })?;
    let &geom::Surface::Spheroid { frame, radii } = &*A::surface(surface) else {
        return Err(PointInSolidError::CorruptFace { face });
    };
    Ok(SpheroidFaceRegion::on(
        (f.surface, frame, radii),
        f.sense,
        edges,
    ))
}

impl<T: Decide> SpheroidFaceRegion<T> {
    /// The region on the record `key`'s spheroid bounded by `edges`; `None`
    /// where one is no conic.
    fn on(
        (key, frame, radii): (geom_brep::SurfaceKey, geom::Frame<T>, geom::SpheroidRadii<T>),
        sense: geom_brep::FaceSense,
        edges: Vec<RegionEdge<T>>,
    ) -> Option<Self> {
        let shrink = Shrink::of(frame, radii);
        // The sphere carries the edges' images: they are the record's
        // sections, mapped with it.
        let sphere = Charted::held(
            key,
            geom::Surface::Sphere {
                frame,
                radius: radii.least_radius(),
            },
        );
        let images: Option<Vec<_>> = edges.iter().map(|e| shrink.edge(e)).collect();
        Some(Self {
            shrink,
            edges,
            image: SphereFaceRegion::on(sphere, sense, images?),
        })
    }

    /// Is `p`, a point on the spheroid, in the face: `Some(true)` inside,
    /// `Some(false)` outside, `None` on its boundary, beside points of the
    /// spheroid this region has `placed`.
    ///
    /// # Errors
    ///
    /// As [`SphereFaceRegion::contains`].
    pub(crate) fn contains_beside(
        &self,
        p: Point3<T>,
        placed: &[Placed<T>],
        band: Band,
    ) -> Result<Option<bool>, RegionRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        if self.on_boundary(SphereRegionRead::OnBoundary, p, band)? {
            return Ok(None);
        }
        let placed: Vec<_> = placed
            .iter()
            .map(|&Placed { at, side }| Placed {
                at: self.shrink.point(at),
                side,
            })
            .collect();
        self.image
            .contains_beside(self.shrink.point(p), &placed, band)
    }
}

impl<T: geom::StoresFoot> Region<T> for SpheroidFaceRegion<T> {
    fn edges(&self) -> &[RegionEdge<T>] {
        &self.edges
    }

    fn edges_mut(&mut self) -> &mut Vec<RegionEdge<T>> {
        &mut self.edges
    }

    fn keep_cycles(mut self, keep: &[usize]) -> Self {
        self.edges.retain(|e| keep.contains(&e.cycle));
        self.image = self.image.keep_cycles(keep);
        self
    }

    fn on_edge(
        &self,
        edge: &RegionEdge<T>,
        p: Point3<T>,
        band: Band,
    ) -> Result<bool, RegionRefusal> {
        circle_edge_hit(
            &edge.carrier,
            edge.turn.as_ref(),
            crate::rows::SPHERE_REGION_CONIC,
            p,
            band,
        )
    }
}
