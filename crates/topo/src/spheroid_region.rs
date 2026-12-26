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
            across: if geom_core::w5_mut(18) { least / radii.polar_radius() } else { least / radii.equatorial_radius() },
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
        let normal = self.scaled(
            conic.axis(),
            (T::one() / self.across, T::one() / self.along),
        );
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
        (key, frame, radii): (
            geom_brep::SurfaceKey,
            geom::Frame<T>,
            geom::SpheroidRadii<T>,
        ),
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::entity::{EdgeKey, LoopKey};
    use crate::stands::Strict;
    use core::f64::consts::{PI, TAU};
    use slotmap::KeyData;

    /// A spheroid of the radii given, on a slanted frame off the origin.
    struct Fixture {
        frame: geom::Frame<f64>,
        a: f64,
        c: f64,
    }

    const RADII: [(f64, f64); 2] = [(1.0, 10.0), (10.0, 1.0)];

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
            let edge = RegionEdge {
                edge: EdgeKey::from(KeyData::from_ffi(1)),
                r#loop: LoopKey::default(),
                cycle: 0,
                carrier,
                t0: 0.0,
                t1: TAU,
                turn: region::fixture_turn(0.0, TAU),
                forward,
                slit: false,
                covered: OnceLock::default(),
            };
            let radii = geom::SpheroidRadii::fixture(self.a, self.c, geom_core::Tol::witness());
            SpheroidFaceRegion::on(
                (Default::default(), self.frame, radii),
                geom_brep::FaceSense::ALONG,
                vec![edge],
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
    /// spheroids of ten to one either way: the truth is read off the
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
    /// it reads its own side or, where the image draws it into the band,
    /// refuses.
    ///
    /// Mutant: the boundary read on the images, which calls a point of a
    /// ten to one spheroid on an edge it stands ten bands off.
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
                    assert_eq!(region.contains_beside(edge, &[], band), Ok(None));
                    for turned in [1e-10, 3e-9, 3e-8, 3e-7, 1e-5] {
                        for turned in [turned, -turned] {
                            let p = past(turned);
                            let got = region.contains_beside(p, &[], band);
                            let what = format!("{radii:?}, {n:?} at {k}, {i}, {turned:e}: {got:?}");
                            match got {
                                Ok(Some(side)) => {
                                    assert_eq!(side, turned > 0.0, "{what}");
                                    assert!((p - edge).norm() > band.zero(), "{what}");
                                }
                                Ok(None) => {
                                    // The section leans on the way to the
                                    // point, so it may be nearer than `edge`.
                                    let lean = 20.0 * turned.abs();
                                    assert!((p - edge).norm() <= lean.max(band.zero()), "{what}");
                                    assert!(turned.abs() < 1e-7, "{what}");
                                }
                                Err(_) => assert!(turned.abs() < 1e-6, "{what}"),
                            }
                        }
                    }
                }
            }
        }
    }

    /// **A point placed beside its query answers for it**, its image taken
    /// with the query's: with the far side's points placed on their sides,
    /// each other point reads as it does alone.
    ///
    /// Mutant: the placed points handed on unmapped.
    #[test]
    fn a_placed_point_is_mapped_with_its_query() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for radii in RADII {
            let on = Fixture::new(radii);
            let (n, k) = cuts()[0];
            let region = on.carved(n, k, true);
            let away: Vec<_> = directions()
                .into_iter()
                .filter(|s| (s.dot(n) - k).abs() > 0.05)
                .collect();
            for (i, &s) in away.iter().enumerate().step_by(7) {
                let beside = away[(i + 1) % away.len()];
                let placed = Placed {
                    at: on.at(beside),
                    side: if beside.dot(n) > k {
                        Strict::In
                    } else {
                        Strict::Out
                    },
                };
                assert_eq!(
                    region.contains_beside(on.at(s), &[placed], band).ok(),
                    Some(Some(s.dot(n) > k)),
                    "{radii:?}: {s:?} beside {beside:?}"
                );
            }
        }
    }

    /// Review probe: a point the band holds clear of the edge on the body,
    /// and the reader's answer.
    #[test]
    #[allow(clippy::print_stdout)]
    fn probe_w5_off_the_edge_answered_as_on_it() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for radii in [(1.0, 1.0001), (1.0, 10.0), (10.0, 1.0), (1.0, 100.0), (100.0, 1.0)] {
            let on = Fixture::new(radii);
            // A parallel at the latitude the mid heights hold.
            for k in [1e-3, 0.6] {
                let n = Vec3::new(0.0, 0.0, 1.0);
                let r = (1.0f64 - k * k).sqrt();
                let s_at = |v: f64| Vec3::new(v.cos(), 0.0, v.sin());
                let v0 = f64::asin(k);
                let u = Vec3::new(1.0, 0.0, 0.0);
                let centre = on.at(n * k);
                let w = on.stretched(u) * r;
                let carrier = Curve3::circle(centre, on.frame.axis(), Size::fixture(w.norm()), w.normalize());
                let edge = RegionEdge {
                    edge: EdgeKey::from(KeyData::from_ffi(1)),
                    r#loop: LoopKey::default(),
                    cycle: 0,
                    carrier,
                    t0: 0.0,
                    t1: TAU,
                    turn: region::fixture_turn(0.0, TAU),
                    forward: true,
                    slit: false,
                    covered: OnceLock::default(),
                };
                let radii_ = geom::SpheroidRadii::fixture(on.a, on.c, geom_core::Tol::witness());
                let region = SpheroidFaceRegion::on((Default::default(), on.frame, radii_), geom_brep::FaceSense::ALONG, vec![edge]).unwrap();
                let speed = (on.a * v0.sin()).hypot(on.c * v0.cos());
                let mut row = String::new();
                for off in [0.5, 5.0, 12.0, 20.0, 50.0, 90.0, 200.0, 900.0, 1100.0, 5000.0] {
                    for way in [1.0, -1.0] {
                        let p = on.at(s_at(v0 + way * off * 1e-9 / speed));
                        let got = match region.contains_beside(p, &[], band) {
                            Ok(None) => "ON",
                            Ok(Some(true)) => "in",
                            Ok(Some(false)) => "out",
                            Err(_) => "refused",
                        };
                        row += &format!(" {:+}eps:{got}", way * off);
                    }
                }
                println!("W5 {radii:?} parallel at sin v = {k}:{row}");
            }
        }
    }

    /// Review probe: a cap whose pole is inside it and no vertex, its rim a
    /// few bands about the pole. Run at `CAD_TOLERANCE_EPS=1e-6`.
    #[test]
    #[allow(clippy::print_stdout)]
    fn probe_w5_a_pole_inside_a_small_cap() {
        let tol = geom_core::Tol::witness();
        let e = tol.eps();
        for c in [1.0, 0.1, 0.05, 0.01] {
            for k in [20.0, 50.0, 90.0, 200.0, 900.0, 5000.0, 1e5] {
                let r = k * e;
                let (cap, face) = crate::test_support_fixtures::sphere_cap(-(1.0 - r * r).sqrt(), tol);
                let mut body = crate::test_support_fixtures::stretched_along(&cap, (Point3::origin(), Vec3::new(0.0, 0.0, 1.0)), c, tol);
                let minted = crate::mint_pcurves(&mut body, tol).map_err(|e| e.to_string());
                let found = crate::validate_geometric(&body, tol).err().unwrap_or_default();
                let pole = found.iter().any(|e| matches!(e, crate::ValidationError::ChartSingularityNotAVertex { face: f, .. } if *f == face));
                let und = found.iter().any(|e| matches!(e, crate::ValidationError::ChartSingularityUndecided { .. }));
                let mut all: Vec<_> = found.iter().map(|e| format!("{e:?}").split([' ', '(', '{']).next().unwrap().to_owned()).collect();
                all.sort();
                all.dedup();
                println!("W5CAP c={c} rim {k}eps about its pole: pole found {pole}, undecided {und}; mint {minted:?}; all {all:?}");
            }
        }
    }
}
