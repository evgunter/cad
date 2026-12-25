//! **The side of an analytic face, read at a point**: thin lenses on a
//! cylinder, a cone and a sphere, each between two plane sections through
//! one chord, and what check 6 says of them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Frame, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair};
use geom_core::{Band, Point3, Sign, Size, Tol, Vec3};

use super::super::super::{ChartSideUnread, CurvedSideWhy, chart_side};
use super::super::side_rows::{both_faces_refuse, check_6};
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::{Body, FaceKey, ValidationError};

/// Half the azimuth that a lens spans.
const HALF: f64 = 0.5;
/// The height of a lens's level section.
const AT: f64 = 0.6;
/// How far a cone's radius grows for each metre up its axis.
const SLOPE: f64 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    Cylinder,
    Cone,
    Sphere,
}

impl On {
    fn surface(self) -> Surface<f64> {
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let radius = geom::Radius::fixture(1.0, Tol::witness());
        match self {
            Self::Cylinder => Surface::Cylinder { frame, radius },
            Self::Cone => Surface::Cone {
                frame,
                slope: geom::ConeSlope::fixture_half_angle(SLOPE.atan()),
            },
            Self::Sphere => Surface::Sphere { frame, radius },
        }
    }

    /// The radius of its level section.
    fn radius(self) -> f64 {
        match self {
            Self::Cylinder => 1.0,
            Self::Cone => SLOPE * AT,
            Self::Sphere => (1.0 - AT * AT).sqrt(),
        }
    }

    fn corner(self, azimuth: f64) -> Point3<f64> {
        let (s, c) = azimuth.sin_cos();
        Point3::new(self.radius() * c, self.radius() * s, AT)
    }

    /// Its section by the plane through the lens's chord that climbs `by`
    /// for each metre along `x`, its half-turn at `x > 0` about its
    /// parameter's zero, and the parameter of the far corner.
    fn section(self, by: f64) -> (Curve3<f64>, f64) {
        let chord = self.radius() * HALF.cos();
        let over = |x: f64| Point3::new(x, 0.0, AT + by * (x - chord));
        // Where it meets the surface on either side of the axis.
        let level = AT - by * chord;
        let [near, far] = match self {
            Self::Cylinder => [1.0, -1.0],
            Self::Cone => {
                [1.0 / (1.0 - SLOPE * by), -1.0 / (1.0 + SLOPE * by)].map(|x| x * SLOPE * level)
            }
            Self::Sphere => {
                let (a, b) = (1.0 + by * by, by * level);
                let root = (b * b - a * (level * level - 1.0)).sqrt();
                [(root - b) / a, (-root - b) / a]
            }
        };
        let (near, far) = (over(near), over(far));
        let centre = near.mid(far);
        let along = (near - centre).normalize();
        let normal = along.cross(Vec3::unit_y());
        let a = (near - centre).norm();
        let corner = self.corner(HALF) - centre;
        if self == Self::Sphere {
            let end = corner.dot(Vec3::unit_y()).atan2(corner.dot(along));
            return (Curve3::circle(centre, normal, Size::fixture(a), along), end);
        }
        let rho = match self {
            Self::Cylinder => 1.0,
            _ => SLOPE * centre.z,
        };
        let b = (rho * rho - centre.x * centre.x).sqrt();
        let frame = Frame::new(centre, normal, along);
        let ellipse = geom::Ellipse::new(frame, Size::fixture(a), Size::fixture(b));
        let end = (corner.y / b).atan2(corner.dot(along) / a);
        (Curve3::Ellipse(ellipse), end)
    }

    /// The two faces of the lens `width` across, on one sheet of it, both
    /// senses along the chart: the one whose loop says so and its twin.
    fn lens(self, width: f64) -> Body<f64> {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(self.corner(-HALF), FaceSense::ALONG).unwrap();
        let surface = FaceSurface::New {
            surface: self.surface(),
            sense: FaceSense::ALONG,
        };
        let on = body.set_face_surface(seed.face, surface).unwrap();
        let cut = |body: &mut Body<f64>, carrier: Curve3<f64>, (t0, t1): (f64, f64)| {
            let [a, b, c] = [0.0, 1.0, 2.0].map(|t| carrier.eval(t));
            let frame = Frame::new(a, (b - a).cross(c - a).normalize(), (b - a).normalize());
            let plane = body.add_surface(Surface::Plane { frame });
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(on, plane),
                    selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
                },
                carrier,
                param_start: t0,
                param_end: t1,
            }
        };
        // What the sections stand apart in the middle, over the climb there.
        let climb = width / (self.radius() * (1.0 - HALF.cos()));
        let (tilted, end) = self.section(climb);
        let tilted = cut(&mut body, tilted, (-end, end));
        let lone = MevSite::Lone {
            r#loop: seed.r#loop,
        };
        let out = body.mev(lone, self.corner(HALF), tilted, tol).unwrap();
        let back = Curve3::circle(
            Point3::new(0.0, 0.0, AT),
            -Vec3::unit_z(),
            Size::fixture(self.radius()),
            Vec3::new(HALF.cos(), HALF.sin(), 0.0),
        );
        let back = cut(&mut body, back, (0.0, 2.0 * HALF));
        let ends = MefSite::Chords {
            he1: out.he_minus,
            he2: out.he_plus,
        };
        let shared = FaceSurface::Shared {
            key: on,
            sense: FaceSense::ALONG,
        };
        body.mef(ends, back, shared, tol).unwrap();
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        body
    }
}

fn faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces().map(|(face, _)| face).collect()
}

fn read(body: &Body<f64>) -> Vec<Result<Sign, ChartSideUnread>> {
    let band = Band::linear(Tol::witness()).unwrap();
    let sides = faces(body).into_iter();
    sides.map(|face| chart_side(body, face, band)).collect()
}

/// **The two faces of a lens are read on opposite sides, and check 6 names
/// the one whose bit is wrong**, a tenth of a metre across and at 2.5ε,
/// where a mean width is in the band and only the point decides. With the
/// other face turned as well, both are named; with the first turned,
/// neither is.
///
/// *Breaks if* a chart's normal or an image's direction is read the wrong
/// way, or the point's answer is not held against the bit.
#[test]
fn a_lens_is_read_on_each_analytic_chart() {
    for on in [On::Cylinder, On::Cone, On::Sphere] {
        for width in [
            0.1,
            100.0 * Tol::witness().get().eps,
            2.5 * Tol::witness().get().eps,
        ] {
            let body = on.lens(width);
            let sides = read(&body);
            assert!(
                matches!(sides[..], [Ok(a), Ok(b)] if a != b),
                "{on:?}, {width:e} across: {sides:?}"
            );
            let wrong = |want: &[FaceKey], body: &Body<f64>| {
                let found = check_6(body);
                let named: Vec<_> = found
                    .iter()
                    .filter_map(|e| match e {
                        ValidationError::CurvedSenseInverted { face } => Some(*face),
                        _ => None,
                    })
                    .collect();
                assert_eq!(named, want, "{on:?}, {width:e} across: {found:?}");
                assert_eq!(
                    found.len(),
                    want.len(),
                    "{on:?}, {width:e} across: {found:?}"
                );
            };
            let both = faces(&body);
            let (bad, good) = match sides[0] {
                Ok(Sign::Negative) => (both[0], both[1]),
                _ => (both[1], both[0]),
            };
            wrong(&[bad], &body);
            let turned = |body: &Body<f64>, face| {
                body.flipped_face_sense_for_tests(face, Tol::witness())
                    .unwrap()
            };
            wrong(&[], &turned(&body, bad));
            wrong(&both, &turned(&body, good));
        }
    }
}

/// **A cylinder or a cone face whose side is not read refuses as that**: a
/// lens 1.5ε across has no point clear of its edges. A sphere's is read
/// off the poles, whatever its width.
///
/// *Breaks if* an unread analytic side passes, or is refused as inverted.
#[test]
fn check_6_refuses_an_analytic_side_that_it_does_not_read() {
    let thin = 1.5 * Tol::witness().get().eps;
    for on in [On::Cylinder, On::Cone] {
        let body = on.lens(thin);
        assert!(
            both_faces_refuse(&body, |why| matches!(why, CurvedSideWhy::NotFound(_))),
            "{on:?}: {:?}",
            check_6(&body)
        );
    }
    let found = check_6(&On::Sphere.lens(thin));
    assert!(
        matches!(found[..], [ValidationError::CurvedSenseInverted { .. }]),
        "{found:?}"
    );
}

/// **The reader serves the interval scalar as it serves `f64`**: a drum's
/// wall, whose chart has no end along its axis, is read on the side its bit
/// says at both.
///
/// *Breaks if* an end of the chart is read off a value that an interval does
/// not have.
#[test]
fn a_drums_wall_is_read_at_both_scalars() {
    fn wall<T: geom_core::Decide + crate::props::AtRestPolicy>() {
        let tol = Tol::witness();
        let body = crate::test_support_fixtures::seamed_drum::<T>(1.5, 1.0, tol);
        let mut walls = 0;
        for (face, record) in body.faces() {
            if !matches!(body.face_surface(face), Ok(Surface::Cylinder { .. })) {
                continue;
            }
            walls += 1;
            let bit = if record.sense.same_sense() {
                Sign::Positive
            } else {
                Sign::Negative
            };
            let side = chart_side(&body, face, Band::linear(tol).unwrap());
            let at = core::any::type_name::<T>();
            assert!(side.as_ref().is_ok_and(|&s| s == bit), "{at}: {side:?}");
        }
        assert_eq!(walls, 1, "the drum's one wall");
    }
    wall::<f64>();
    wall::<geom_core::Interval>();
}
