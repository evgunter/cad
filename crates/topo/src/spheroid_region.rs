//! **A trimmed spheroid face's region**, read as a sphere face's
//! ([`crate::sphere_region`]).
//!
//! [`geom::ToSphere`] maps a spheroid onto the sphere of its lesser radius
//! about its centre. A boundary edge is a plane's section of the spheroid to
//! within the band, so its image is a circle of the sphere to within it, at the
//! edge's own parameter ([`ConicImage::miss`]); and a point is on the face's
//! side of an edge exactly where its image is on the image's side. So the side is the sphere reader's, of the
//! images.
//!
//! **No margin read on the images is more than the body's own**, since the
//! map draws points together: a crossing decided apart from another there is
//! as far apart on the body, and what an edge stands off the spheroid by is
//! no more there. What the map does shrink is the room: a point past the band
//! from every edge may have its image in band of an edge's.
//!
//! So what lies near an edge is read on the body. The boundary comes first: a
//! point is asked against each edge's own carrier ([`Region::on_edge`]). Then
//! the side of the nearest edge ([`SpheroidFaceRegion::beside_an_edge`]),
//! where that edge alone is near. A point that neither reads, and whose image
//! the image reader places on the boundary, is refused in the band: it is on
//! no edge of the body.

use geom_core::work::OnceShared;

use geom::Curve3;
use geom_brep::curve_pair::on_surface::Charted;
use geom_core::k_stats::decide_positive;
use geom_core::{Band, Decide, Margin, Point3, Sign, Size, UnitVec3};

use crate::body::Body;
use crate::entity::FaceKey;
use crate::read_as::ReadAs;
use crate::region::{self, Placed, Region, RegionEdge, RegionRefusal, circle_edge_hit};
use crate::solid_contain::PointInSolidError;
use crate::sphere_region::{SphereFaceRegion, SphereRegionRead};

/// **The image of a conic of the spheroid**, a circle run at the conic's own
/// parameter: a plane's section of the spheroid goes to the sphere's by the
/// mapped plane, and one semi-diameter's image is a radius of it. `None` for
/// a carrier that is no conic. A conic that is no section of the spheroid by
/// a plane has no circle for an image; what the circle given for one misses it
/// by is stated with it ([`ConicImage::miss`]), and is the caller's to decide.
///
/// # Panics
///
/// Where the image's radius is no size, which a size scaled by a quotient of
/// two sizes is.
pub(crate) fn conic_image<T: Decide>(
    onto: &geom::ToSphere<T>,
    carrier: &Curve3<T>,
) -> Option<ConicImage<T>> {
    let conic = carrier.conic()?;
    let (start, quarter) = conic.semi_diameters();
    let toward_start = onto.vector(start);
    let centre = onto.point(conic.point_at(T::zero())) - toward_start;
    let frame = geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
        centre,
        UnitVec3::chord(onto.normal(conic.axis())).0,
        toward_start,
    ));
    let Ok(radius) = Size::new(toward_start.norm()) else {
        unreachable!("a semi-axis scaled by a quotient of two sizes is a size")
    };
    // The circle's own radius a quarter turn on.
    let turned = frame.v_ref() * radius.get();
    Some(ConicImage {
        circle: Curve3::Circle(geom::Circle::new(frame, radius)),
        miss: (onto.vector(quarter) - turned).norm(),
    })
}

/// [`conic_image`]'s circle.
pub(crate) struct ConicImage<T: geom_core::Real> {
    pub(crate) circle: Curve3<T>,
    /// The most that the circle is from the image of the conic at one
    /// parameter: what it misses the image of the conic's other
    /// semi-diameter by, at a quarter turn from the one that it is built on.
    /// Zero for a section of the spheroid. A conic that stands off the
    /// spheroid by `δ` misses by about `δ·r/ρ`, `r` the sphere's radius and
    /// `ρ` the circle's, so an edge in band of its face near a pole or a
    /// touch may miss by more than the band.
    pub(crate) miss: T,
}

/// `edge` on its image, and what that misses it by ([`conic_image`]).
fn edge_image<T: Decide>(
    onto: &geom::ToSphere<T>,
    edge: &RegionEdge<T>,
) -> Option<(RegionEdge<T>, T)> {
    let ConicImage { circle, miss } = conic_image(onto, &edge.carrier)?;
    let edge = RegionEdge {
        carrier: circle,
        covered: OnceShared::new(),
        ..edge.clone()
    };
    Some((edge, miss))
}

/// A trimmed spheroid face's boundary, and its image's region (module docs).
#[derive(Clone, Debug)]
pub(crate) struct SpheroidFaceRegion<T: geom_core::Real> {
    onto: geom::ToSphere<T>,
    /// The face's surface, a spheroid, and its least radius of curvature.
    surface: geom::Surface<T>,
    bend: T,
    sense: geom_brep::FaceSense,
    /// The boundary on the body's own carriers.
    edges: Vec<RegionEdge<T>>,
    /// The region the edges' images bound on the sphere, and the most that
    /// one of them misses its edge's by.
    image: SphereFaceRegion<T>,
    miss: T,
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
    /// A placed point's image, on the side that the point is on.
    fn placed_image(&self, Placed { at, side }: Placed<T>) -> Placed<T> {
        Placed {
            at: self.onto.point(at),
            side,
        }
    }

    /// The region on the record `key`'s spheroid bounded by `edges`; `None`
    /// where one is no conic.
    fn on(
        (key, frame, radii): (
            geom_brep::SurfaceKey,
            geom::Frame<T>,
            geom::SpheroidRadii<T>,
        ),
        sense: geom_brep::FaceSense,
        edges: Vec<RegionEdge<T>>,
    ) -> Option<Self> {
        let onto = geom::ToSphere::of(frame, radii);
        // The sphere carries the edges' images: they are the record's
        // sections, mapped with it.
        let sphere = Charted::held(key, onto.sphere());
        let images: Option<Vec<_>> = edges.iter().map(|e| edge_image(&onto, e)).collect();
        let (images, misses): (Vec<_>, Vec<_>) = images?.into_iter().unzip();
        Some(Self {
            onto,
            surface: geom::Surface::Spheroid { frame, radii },
            bend: radii.least_curvature_radius(),
            sense,
            edges,
            image: SphereFaceRegion::on(sphere, sense, images),
            miss: misses.into_iter().reduce(T::max).unwrap_or_else(T::zero),
        })
    }

    /// Is `p`, a point on the spheroid, in the face: `Some(true)` inside,
    /// `Some(false)` outside, `None` on its boundary.
    ///
    /// # Errors
    ///
    /// As [`Self::contains_beside`].
    pub(crate) fn contains(&self, p: Point3<T>, band: Band) -> Result<Option<bool>, RegionRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        self.contains_beside(p, &[], band)
    }

    /// [`Self::contains`], beside points of the spheroid this region has
    /// `placed`.
    ///
    /// # Errors
    ///
    /// As [`SphereFaceRegion::contains`]; and [`RegionRefusal::Escalated`]
    /// for a point clear of every edge that the image reader places on the
    /// images of one (module docs), or that would be read by an image that
    /// is its edge's only in the band, and [`RegionRefusal::RayExhausted`]
    /// where one is decided not to be.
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
        if let Some(inside) = self.beside_an_edge(p, band) {
            return Ok(Some(inside));
        }
        self.images_are_the_edges(band)?;
        let placed: Vec<_> = placed.iter().map(|&p| self.placed_image(p)).collect();
        let q = self.onto.point(p);
        match self.image.contains_beside(q, &placed, band)? {
            Some(inside) => Ok(Some(inside)),
            None => self.image_on_an_edge(q, band),
        }
    }

    /// **The side of the one edge that `p` is near**, read on the body; `None`
    /// where no edge is shown to be the only one near, which says nothing.
    ///
    /// With `q` the edge's point by `p`, `d = |p − q|`, `N` the face's outward
    /// normal at `q` and `ν = N × τ` the unit direction into the face there,
    /// the side is the sign of `x = ν·(p − q)`, where all of these are shown:
    /// - `4d` is under the spheroid's least radius of curvature and the
    ///   edge's, so over the ball about `p` that holds what follows the surface
    ///   is a graph over the tangent plane at `q`, and the edge there a graph
    ///   over `τ`. It stands off `τ` by at most `d²` over that radius.
    /// - `|x|` is more than that stand-off, twice over, so `p` is off the edge
    ///   on `x`'s side, and the way from `p` along `ν` to the edge is no longer
    ///   than `2d`.
    /// - Every other edge is farther from `p` than `2d`, so that way meets
    ///   none.
    fn beside_an_edge(&self, p: Point3<T>, band: Band) -> Option<bool>
    where
        T: geom_brep::ScalarLanes,
    {
        const WHY: &str = "a proof: where the edge is shown the only one near, its side is the \
                           face's, which the image reader finds too or refuses";
        let positive = |margin: T| {
            geom_core::k_stats::one_sided(SphereRegionRead::Beside, Margin::of(margin), band, WHY)
                .prunes(geom_core::SizedPass::Positive)
                .is_some()
        };
        let two = T::from_f64(2.0);
        self.edges.iter().enumerate().find_map(|(k, edge)| {
            let conic = edge.carrier.conic()?;
            let near = geom::mid_param(edge.t0, edge.t1);
            let span = (edge.t0, edge.t1);
            let foot = edge.carrier.foot_within(p, span, near, band);
            #[expect(
                clippy::disallowed_methods,
                reason = "a foot's seed: it picks the edge's point by `p`, and the proof holds of any point of the edge"
            )]
            let t = foot.seed().max(edge.t0).min(edge.t1);
            let (q, w) = (edge.at(t), p - edge.at(t));
            let d = w.norm();
            // A conic's least radius of curvature `m²/M`, from below: `m·M` is
            // the area of its semi-diameters, and `M` at most their diagonal.
            let (u, v) = conic.semi_diameters();
            let diagonal = (u.norm_squared() + v.norm_squared()).sqrt();
            let bend = self.bend.min(u.cross(v).norm_squared() / diagonal.powi(3));
            if !positive(bend - d * T::from_f64(4.0)) {
                return None;
            }
            let alone = self.edges.iter().enumerate().all(|(j, other)| {
                let span = (other.t0, other.t1);
                j == k
                    // cover-reader: prunes — an edge a looser cover brings near leaves the point to the image reader, and gives no side
                    || crate::cover::arc_nearest(&other.carrier, span, p)
                        .is_some_and(|off| positive(off - d * two))
            });
            if !alone {
                return None;
            }
            if edge.slit {
                return Some(true);
            }
            let outward = geom_brep::implicit_outward_normal(&self.surface, self.sense, q).vec();
            let x = w.dot(outward.cross(edge.traversal(t)).normalize());
            let off = two * d.powi(2) / bend;
            if positive(x - off) {
                return Some(true);
            }
            positive(T::zero() - x - off).then_some(false)
        })
    }

    /// The images read the point only where each is its edge's to within the
    /// band ([`ConicImage::miss`]).
    fn images_are_the_edges(&self, band: Band) -> Result<(), RegionRefusal> {
        let miss = Margin::of(self.miss);
        match crate::validate::decide(SphereRegionRead::ImageRound, miss, band) {
            Ok(Sign::Zero) => Ok(()),
            Ok(_) => Err(RegionRefusal::RayExhausted),
            Err(escalation) => Err(RegionRefusal::Escalated(escalation.erased())),
        }
    }

    /// The refusal of a point clear of every edge whose image `q` is read on
    /// the images' boundary: how near the images come to it, which is less
    /// than the edges come to the point, and in the band.
    fn image_on_an_edge(&self, q: Point3<T>, band: Band) -> Result<Option<bool>, RegionRefusal>
    where
        T: geom::StoresFoot,
    {
        let near = |e: &RegionEdge<T>| {
            // cover-reader: refuses — the point is refused whatever the distance reads, and a looser cover quotes a smaller one
            crate::cover::arc_nearest(&e.carrier, (e.t0, e.t1), q).unwrap_or_else(T::zero)
        };
        let least = self.image.edges().iter().map(near).reduce(T::min);
        let margin = Margin::of(least.unwrap_or_else(T::zero));
        decide_positive(SphereRegionRead::ImageClear, margin, band)
            .map_err(|diag| RegionRefusal::Escalated(diag.erased()))?;
        // The image reader's boundary and this distance part by rounding.
        Err(RegionRefusal::RayExhausted)
    }

    /// A point of the face, or near it, that a ray may be aimed at: the image
    /// face's own aim ([`SphereFaceRegion::aim`]), drawn back onto the
    /// spheroid.
    pub(crate) fn aim(&self) -> Option<Point3<T>>
    where
        T: geom::StoresFoot,
    {
        Some(self.onto.point_back(self.image.aim()?))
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::entity::{EdgeKey, LoopKey};
    use crate::stands::Strict;
    use core::f64::consts::{PI, TAU};
    use geom_core::Vec3;
    use slotmap::KeyData;

    /// A spheroid of the radii given, on a slanted frame off the origin.
    struct Fixture {
        frame: geom::Frame<f64>,
        a: f64,
        c: f64,
    }

    const RADII: [(f64, f64); 4] = [(1.0, 10.0), (10.0, 1.0), (1.0, 100.0), (100.0, 1.0)];

    impl Fixture {
        fn new((a, c): (f64, f64)) -> Self {
            let axis = Vec3::new(0.3, -0.4, 0.8).normalize();
            let frame = geom::Frame::new(
                Point3::new(0.4, -0.7, 0.3),
                axis,
                axis.cross(Vec3::new(1.0, 0.2, 0.1)).normalize(),
            );
            Self { frame, a, c }
        }

        /// The vector of `s`'s stretch, `s` in the frame's own axes.
        fn stretched(&self, s: Vec3<f64>) -> Vec3<f64> {
            let f = &self.frame;
            (f.u_ref() * s.x + f.v_ref() * s.y) * self.a + f.axis() * (s.z * self.c)
        }

        /// The spheroid's point that the unit sphere's `s` is stretched to.
        fn at(&self, s: Vec3<f64>) -> Point3<f64> {
            self.frame.origin() + self.stretched(s)
        }

        /// The face on one side of the section that is the stretch of the
        /// unit sphere's circle `s·n = k`: the side `s·n > k` run
        /// `forward`, and the other run back.
        fn carved(&self, n: Vec3<f64>, k: f64, forward: bool) -> SpheroidFaceRegion<f64> {
            self.bounded(vec![self.section(n, k, forward)])
        }

        /// The edge of [`Self::carved`].
        fn section(&self, n: Vec3<f64>, k: f64, forward: bool) -> RegionEdge<f64> {
            // Of the circle's diameters the one square to the spheroid's
            // axis and the one square to it stay square, so they are the
            // ellipse's.
            let across = n.cross(Vec3::new(0.0, 0.0, 1.0)).normalize();
            let up = n.cross(across);
            let r = (1.0 - k * k).sqrt();
            let (p, q) = (self.stretched(across * r), self.stretched(up * r));
            let carrier = Curve3::ellipse(
                self.at(n * k),
                p.cross(q).normalize(),
                Size::fixture(p.norm()),
                Size::fixture(q.norm()),
                p.normalize(),
            )
            .expect("an ellipse");
            RegionEdge {
                edge: EdgeKey::from(KeyData::from_ffi(1)),
                r#loop: LoopKey::default(),
                cycle: 0,
                carrier,
                t0: 0.0,
                t1: TAU,
                turn: region::fixture_turn(0.0, TAU),
                forward,
                slit: false,
                covered: OnceShared::default(),
            }
        }

        /// The face that `edges` bound.
        fn bounded(&self, edges: Vec<RegionEdge<f64>>) -> SpheroidFaceRegion<f64> {
            let radii = geom::SpheroidRadii::fixture(self.a, self.c, geom_core::Tol::witness());
            SpheroidFaceRegion::on(
                (Default::default(), self.frame, radii),
                geom_brep::FaceSense::ALONG,
                edges,
            )
            .expect("an ellipse is a conic")
        }
    }

    /// Points about the unit sphere, none at a pole.
    fn directions() -> Vec<Vec3<f64>> {
        let mut out = Vec::new();
        for i in 0..8 {
            for j in 0..6 {
                let (u, v) = (
                    TAU * (f64::from(i) + 0.3) / 8.0,
                    PI * (f64::from(j) + 0.4) / 6.0,
                );
                out.push(Vec3::new(v.sin() * u.cos(), v.sin() * u.sin(), v.cos()));
            }
        }
        out
    }

    /// The planes the rows cut by: slanted to the axis, near along it and
    /// near square to it, through the centre and off it.
    fn cuts() -> [(Vec3<f64>, f64); 4] {
        [
            (Vec3::new(0.6, 0.0, 0.8), 0.3),
            (Vec3::new(0.1, 0.2, 1.0).normalize(), -0.6),
            (Vec3::new(1.0, 0.3, 0.05).normalize(), 0.0),
            (Vec3::new(-0.4, 0.8, -0.5).normalize(), 0.7),
        ]
    }

    /// **A point is on the side of a slanted section its plane says**, on
    /// spheroids of ten and a hundred to one either way: the truth is read off the
    /// section's plane, and no point the band holds clear of the section is
    /// refused.
    ///
    /// Mutants: the images' normal mapped as a vector and not by the
    /// inverse; the query read unmapped.
    #[test]
    fn a_point_is_on_the_side_its_plane_says() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for radii in RADII {
            let on = Fixture::new(radii);
            for (n, k) in cuts() {
                for forward in [true, false] {
                    let region = on.carved(n, k, forward);
                    for s in directions() {
                        let gap = s.dot(n) - k;
                        if gap.abs() < 1e-3 {
                            continue;
                        }
                        assert_eq!(
                            region.contains_beside(on.at(s), &[], band).ok(),
                            Some(Some((gap > 0.0) == forward)),
                            "{radii:?}, {n:?} at {k}, forward {forward}: {s:?}"
                        );
                    }
                }
            }
        }
    }

    /// **Beside its section a point is read on the body, and never on the
    /// wrong side**: on the section it is on the boundary, within the band
    /// of it in metres it is refused or on the boundary, and past the band
    /// it reads its own side, though its image may be in band of the edge's.
    ///
    /// Mutants: the boundary read on the images alone, which calls a point of
    /// a ten to one spheroid on an edge that it stands clear of the zero band
    /// from; the near edge's side unread, which refuses there.
    #[test]
    fn beside_a_section_no_point_reads_the_wrong_side() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for radii in RADII {
            let on = Fixture::new(radii);
            for (n, k) in cuts() {
                let region = on.carved(n, k, true);
                let across = n.cross(Vec3::new(0.0, 0.0, 1.0)).normalize();
                let up = n.cross(across);
                for i in 0..8 {
                    let (sin, cos) = (TAU * f64::from(i) / 8.0 + 1e-2).sin_cos();
                    let round = across * cos + up * sin;
                    // The point `turned` past the section round the great
                    // circle square to it, on the unit sphere.
                    let past = |turned: f64| {
                        let (sin, cos) = (k.asin() + turned).sin_cos();
                        on.at(n * sin + round * cos)
                    };
                    let edge = past(0.0);
                    let along = on.stretched(up * cos - across * sin).normalize();
                    assert_eq!(region.contains_beside(edge, &[], band), Ok(None));
                    for turned in [1e-10, 7e-10, 3e-9, 3e-8, 3e-7, 1e-5] {
                        for turned in [turned, -turned] {
                            let p = past(turned);
                            let got = region.contains_beside(p, &[], band);
                            // The section is straight to `turned²` this near.
                            let off = (p - edge).cross(along).norm();
                            let what = format!(
                                "{radii:?}, {n:?} at {k}, {i}, {turned:e}, {off:e}: {got:?}"
                            );
                            match got {
                                Ok(Some(side)) => {
                                    assert_eq!(side, turned > 0.0, "{what}");
                                    assert!(off > band.zero(), "{what}");
                                }
                                Ok(None) => assert!(off <= 1.001 * band.zero(), "{what}"),
                                Err(_) => assert!(off < 1.05 * band.escalate(), "{what}"),
                            }
                        }
                    }
                }
            }
        }
    }

    /// **A point off every edge whose image is on one's is refused in the
    /// band**, and never put on the boundary: in the middle of a strip of
    /// sixty bands between two sections, near the equator of a long
    /// spheroid, no edge is alone near it, and its image is within the band
    /// of both.
    ///
    /// Mutant: the image reader's answer handed on.
    #[test]
    fn a_point_between_two_edges_is_refused_and_not_on_them() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let on = Fixture::new((1.0, 100.0));
        // A section a hundredth of a radian off a parallel, so an ellipse.
        let n = Vec3::new(0.01, 0.0, 1.0).normalize();
        let half = 3e-10;
        let region = on.bounded(vec![
            on.section(n, 0.1 - half, true),
            on.section(n, 0.1 + half, false),
        ]);
        let across = (1.0 - 0.01f64).sqrt();
        let p = on.at(n * 0.1 + Vec3::new(0.0, 1.0, 0.0) * across);
        assert_eq!(
            region.on_boundary(SphereRegionRead::OnBoundary, p, band),
            Ok(false),
            "the point is thirty bands off each"
        );
        let got = region.contains_beside(p, &[], band);
        assert!(matches!(got, Err(RegionRefusal::Escalated(_))), "{got:?}");
    }

    /// **A point placed beside its query answers for it**, its image taken
    /// with the query's: each point reads as it does alone, and the path to
    /// the placed point is itself read on most of the pairs on one side.
    ///
    /// Mutant: the placed points handed on unmapped. The path to a point off
    /// the image is not read, so only the count shows it.
    #[test]
    fn a_placed_point_is_mapped_with_its_query() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for radii in RADII {
            let on = Fixture::new(radii);
            // The spheroid less a small cap: a path's circles are whole, so
            // the cap has to be small for one to clear it.
            let (n, k) = (Vec3::new(1.0, 0.3, 0.05).normalize(), 0.985);
            let region = on.carved(n, k, false);
            let away: Vec<_> = directions()
                .into_iter()
                .filter(|s| (s.dot(n) - k).abs() > 1e-3)
                .step_by(3)
                .collect();
            let (mut joined, mut pairs) = (0, 0);
            for &s in &away {
                let within = s.dot(n) < k;
                let foot = region::QueryFoot::read(
                    region::Legs::charted(&region.image).surface(),
                    region.onto.point(on.at(s)),
                    band,
                );
                for &beside in &away {
                    let there = beside.dot(n) < k;
                    let placed = Placed {
                        at: on.at(beside),
                        side: if there { Strict::In } else { Strict::Out },
                    };
                    assert_eq!(
                        region.contains_beside(on.at(s), &[placed], band).ok(),
                        Some(Some(within)),
                        "{radii:?}: {s:?} beside {beside:?}"
                    );
                    if within == there {
                        let path = region::Path::Joined(region.placed_image(placed));
                        let read = region::read_path(&region.image, foot, path, band);
                        joined += usize::from(read.is_ok());
                        pairs += 1;
                    }
                }
            }
            assert!(2 * joined > pairs, "{radii:?}: {joined} of {pairs}");
        }
    }

    /// **An edge that is no plane section places a point only where its image
    /// is a circle to within the band**: a section with one semi-axis longer
    /// by `δ` has an image that misses a circle by `δ` shortened, and a point
    /// far from it is placed below `ε`, undecided between `ε` and `Kε`, and
    /// refused past that.
    ///
    /// Mutant: the miss not asked.
    #[test]
    fn a_point_is_placed_by_no_image_that_misses_its_edge() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for (a, c) in RADII {
            let on = Fixture::new((a, c));
            // About the axis, so its semi-axes are level and up a meridian.
            let (n, k) = (Vec3::new(0.6, 0.0, 0.8), 0.3);
            let far = on.at(Vec3::new(-0.6, 0.0, -0.8));
            let read = |miss: f64| {
                let edge = on.section(n, k, true);
                let onto = geom::ToSphere::of(
                    on.frame,
                    geom::SpheroidRadii::fixture(a, c, geom_core::Tol::witness()),
                );
                let conic = edge.carrier.conic().unwrap();
                let (p, q) = conic.semi_diameters();
                let longer = q.normalize() * (miss / onto.vector(q.normalize()).norm());
                let carrier = Curve3::ellipse(
                    conic.point_at(0.0) - p,
                    p.cross(q).normalize(),
                    Size::fixture(p.norm()),
                    Size::fixture((q + longer).norm()),
                    p.normalize(),
                )
                .unwrap();
                on.bounded(vec![RegionEdge { carrier, ..edge }])
                    .contains_beside(far, &[], band)
            };
            for miss in [0.0, 0.5e-9] {
                assert!(
                    matches!(read(miss), Ok(Some(false))),
                    "({a}, {c}), {miss:e}"
                );
            }
            let got = read(4e-9);
            assert!(
                matches!(got, Err(RegionRefusal::Escalated(_))),
                "({a}, {c}): {got:?}"
            );
            let got = read(1e-7);
            assert!(
                matches!(got, Err(RegionRefusal::RayExhausted)),
                "({a}, {c}): {got:?}"
            );
        }
    }
}
