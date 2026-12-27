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
use crate::validate::NoSide;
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
            Self::Cone => Surface::Cone(geom::Cone::at_apex(
                frame,
                geom::ConeSlope::fixture_half_angle(SLOPE.atan()),
            )),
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
        // What the sections stand apart in the middle, over the climb there.
        let climb = width / (self.radius() * (1.0 - HALF.cos()));
        let (tilted, end) = self.section(climb);
        let tilted = cut(&mut body, on, tilted, (-end, end));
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
        let back = cut(&mut body, on, back, (0.0, 2.0 * HALF));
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

/// `carrier` over a span as the section of the surface `on` by its plane.
fn cut(
    body: &mut Body<f64>,
    on: crate::SurfaceKey,
    carrier: Curve3<f64>,
    (t0, t1): (f64, f64),
) -> EdgeCurveSpec<f64> {
    let [a, b, c] = [0.0, 1.0, 2.0].map(|t| carrier.eval(t));
    let frame = Frame::new(a, (b - a).cross(c - a).normalize(), (b - a).normalize());
    let plane = body.add_surface(Surface::Plane { frame });
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(on, plane),
            selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: t0,
        param_end: t1,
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
/// the one whose bit is wrong**, two hundredths of a metre across and at 2.5ε,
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
            0.02,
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

/// **An analytic face whose side is not read refuses, once**: a lens 1.5ε
/// across has no point clear of its edges. A cylinder's face is refused as
/// that. A cone's and a sphere's are named by the chart-singularity arm, which
/// does not tell whether an apex or a pole is in them, and by it alone.
///
/// *Breaks if* an unread analytic side passes, is refused as inverted, or is
/// refused beside the finding that says why.
#[test]
fn check_6_refuses_an_analytic_side_that_it_does_not_read() {
    let thin = 1.5 * Tol::witness().get().eps;
    let body = On::Cylinder.lens(thin);
    assert!(
        both_faces_refuse(&body, |why| matches!(why, CurvedSideWhy::NotFound(_))),
        "{:?}",
        check_6(&body)
    );
    let unread = |side: &Result<Sign, ChartSideUnread>| {
        matches!(
            side,
            Err(ChartSideUnread::Refused(CurvedSideWhy::NotFound(_)))
        )
    };
    for on in [On::Cone, On::Sphere] {
        let body = on.lens(thin);
        let said = read(&body);
        assert!(said.iter().all(unread), "{on:?}: {said:?}");
        let found = crate::validate_geometric(&body, Tol::witness()).unwrap_err();
        for at in faces(&body) {
            let singular = found.iter().any(|e| {
                matches!(e, ValidationError::ChartSingularityUndecided { face, .. } if *face == at)
            });
            let sided = found.iter().any(|e| {
                matches!(
                    e,
                    ValidationError::CurvedSideUnread { face, .. }
                    | ValidationError::CurvedSenseInverted { face } if *face == at
                )
            });
            assert!(singular && !sided, "{on:?}, {at:?}: {found:?}");
        }
    }
}

/// **A face whose stored images do not lift is refused once, by the finding
/// that says why**: with one image gone, a cylinder's lens too thin for the
/// readers before the point is unread, the pcurve pass names the image, and
/// check 6 adds nothing.
///
/// *Breaks if* the face is passed by both, or named by both.
#[test]
fn a_face_with_an_image_gone_is_named_by_the_pcurve_pass_alone() {
    let mut body = On::Cylinder.lens(2.5 * Tol::witness().get().eps);
    let face = faces(&body)[0];
    let on_it = |body: &Body<f64>, half_edge| {
        let at: &crate::entity::HalfEdge = body.get_half_edge(half_edge).unwrap();
        body.get_loop(at.parent_loop).unwrap().face == face
    };
    let all: Vec<_> = body.half_edges().map(|(key, _)| key).collect();
    let gone = all.into_iter().find(|&key| on_it(&body, key)).unwrap();
    assert!(read(&body)[0].is_ok());
    assert!(body.detach_pcurve(gone).is_some());
    assert_eq!(
        read(&body)[0],
        Err(ChartSideUnread::Refused(CurvedSideWhy::Unlifted))
    );
    let found = crate::validate_geometric(&body, Tol::witness()).unwrap_err();
    let said: Vec<_> = found
        .iter()
        .filter(|e| match e {
            ValidationError::Pcurve { finding } => finding.on_face(&body) == Some(face),
            ValidationError::CurvedSideUnread { face: at, .. }
            | ValidationError::CurvedSenseInverted { face: at } => *at == face,
            _ => false,
        })
        .collect();
    assert!(
        matches!(said[..], [ValidationError::Pcurve { .. }]),
        "{said:?}"
    );
}

/// **A stretch cut as fine as its parts are counted gives the point up**: a
/// ray from a point on the image is never told from it, and the count ends
/// unread at the floor.
///
/// *Breaks if* a part is cut past the integers that an `f64` holds, where
/// the cut's place panics.
#[test]
fn a_cut_too_fine_to_count_gives_the_point_up() {
    use super::super::{Rect, crossings};
    use super::{Drawn, Image, Part, Stretch};
    let body = On::Cylinder.lens(0.02);
    let curved = body.half_edges().find_map(|(key, _)| {
        let pcurve = body.pcurve(key)?.pcurve().clone();
        let [a, b, c] = [-0.4, 0.0, 0.4].map(|t| pcurve.eval(t).y);
        ((a - 2.0 * b + c).abs() > 1e-6).then_some(pcurve)
    });
    let image = Image {
        pcurve: curved.expect("the tilted section's image bends"),
        span: (-0.4, 0.4),
    };
    // A third of the span is on no cut, and stays inside a part to the end.
    let [u, v] = image.at(-0.4 + 0.8 / 3.0);
    let stretch = Drawn::Image(std::sync::Arc::new(image), Part::WHOLE);
    let q = Rect {
        u: (u, u),
        v: (v, v),
    };
    let halved = <Drawn<f64> as Stretch<f64>>::HALVED;
    let count = crossings(&stretch, stretch.bbox().unwrap(), (q, u), 1, halved);
    assert_eq!(count, None);
}

/// **The reader serves the interval scalar as it serves `f64`**: a drum's
/// wall, whose chart has no end along its axis, is read on the side its bit
/// says at both.
///
/// *Breaks if* an end of the chart is read off a value that an interval does
/// not have.
#[test]
fn a_drums_wall_is_read_at_both_scalars() {
    fn wall<T: geom_core::Decide + crate::props::AtRestPolicy>(at: &str) {
        let tol = Tol::witness();
        let body = crate::test_support_fixtures::seamed_drum::<T>(1.5, 1.0, tol);
        let mut walls = 0;
        for (face, record) in body.faces() {
            if !matches!(
                body.face(face).unwrap().surface(),
                Ok(Surface::Cylinder { .. })
            ) {
                continue;
            }
            walls += 1;
            let bit = if record.sense.same_sense() {
                Sign::Positive
            } else {
                Sign::Negative
            };
            let side = chart_side(&body, face, Band::linear(tol).unwrap());
            assert!(side.as_ref().is_ok_and(|&s| s == bit), "{at}: {side:?}");
        }
        assert_eq!(walls, 1, "the drum's one wall");
    }
    wall::<f64>("f64");
    wall::<geom_core::Interval>("Interval");
}

// ---- Loops that pass both poles ----

/// The unit ball, a lemon's sheet, an apple's and a horn's, about `z`.
fn with_two_poles() -> [Surface<f64>; 4] {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let sheet = |major| Surface::Spindle {
        frame,
        sheet: geom::SpindleSheet::fixture(major, 1.0, Tol::witness()),
    };
    [On::Sphere.surface(), sheet(-0.5), sheet(0.4), horn()]
}

/// The latitude of `on`'s upper pole.
fn pole_of(on: &Surface<f64>) -> f64 {
    match on {
        Surface::Spindle { sheet, .. } => {
            let (major, minor) = sheet.radii();
            geom::sheet_apex(major, minor).v
        }
        _ => core::f64::consts::FRAC_PI_2,
    }
}

/// The arc of `circle` over `span`, stated in the chart `key`.
fn arc(circle: Curve3<f64>, span: (f64, f64), key: crate::SurfaceKey) -> EdgeCurveSpec<f64> {
    EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(circle), span.0, span.1)
        .unwrap()
        .at_rest_in_chart(key, false)
}

/// `on`'s meridian at the azimuth `u` from the latitude `from` to `to`.
fn meridian(
    on: &Surface<f64>,
    key: crate::SurfaceKey,
    u: f64,
    v: (f64, f64),
) -> EdgeCurveSpec<f64> {
    let major = match on {
        Surface::Spindle { sheet, .. } => sheet.radii().0,
        _ => 0.0,
    };
    let out = Vec3::new(u.cos(), u.sin(), 0.0);
    let up = if v.1 > v.0 { 1.0 } else { -1.0 };
    let normal = out.cross(Vec3::unit_z() * up);
    let centre = Point3::origin() + out * major;
    let circle = Curve3::circle(centre, normal, Size::fixture(1.0), out);
    arc(circle, (up * v.0, up * v.1), key)
}

/// `on`'s parallel at the latitude `v` from the azimuth `u.0` to `u.1`.
fn parallel(
    on: &Surface<f64>,
    key: crate::SurfaceKey,
    v: f64,
    u: (f64, f64),
) -> EdgeCurveSpec<f64> {
    let at = on.eval(0.0, v);
    let way = if u.1 > u.0 { 1.0 } else { -1.0 };
    let centre = Point3::new(0.0, 0.0, at.z);
    let normal = Vec3::unit_z() * way;
    let circle = Curve3::circle(centre, normal, Size::fixture(at.x), Vec3::unit_x());
    arc(circle, (way * u.0, way * u.1), key)
}

/// The pole that an edge ties a lune's hole to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tied {
    Upper,
    Lower,
}

/// `on` in three faces: the lune over the azimuths 0 to 2 with a hole in it,
/// first, the rest of the sheet, and what fills the hole. The hole's sides
/// are `size` metres along the parallel and along the meridian, and its loop
/// runs against the lune's, or with it where it is `alike`.
fn holed_lune(on: &Surface<f64>, size: [f64; 2], alike: bool) -> Body<f64> {
    lune_with_a_hole(on, size, alike, None)
}

/// [`holed_lune`], where `tied` the edge from that pole of the lune to the hole
/// kept, the upper or the lower, so that the lune has it on both sides and one
/// loop.
fn lune_with_a_hole(
    on: &Surface<f64>,
    size: [f64; 2],
    alike: bool,
    tied: Option<Tied>,
) -> Body<f64> {
    let tol = Tol::witness();
    let pole = pole_of(on);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(on.eval(0.0, pole), FaceSense::ALONG).unwrap();
    let sense = FaceSense::ALONG;
    let surface = FaceSurface::New {
        surface: on.clone(),
        sense,
    };
    let key = body.set_face_surface(seed.face, surface).unwrap();
    let on_it = || FaceSurface::Shared { key, sense };
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let down = meridian(on, key, 0.0, (pole, -pole));
    let down = body.mev(lone, on.eval(0.0, -pole), down, tol).unwrap();
    let ends = MefSite::Chords {
        he1: down.he_minus,
        he2: down.he_plus,
    };
    let up = meridian(on, key, 2.0, (-pole, pole));
    body.mef(ends, up, on_it(), tol).unwrap();
    // The hole's corners as its loop passes them, the face on its left.
    let round = size[0] / on.eval(0.0, 0.1).x;
    let (u, v) = ((1.0, 1.0 + round), (0.1, 0.1 + size[1]));
    let mut corners = [(u.0, v.1), (u.1, v.1), (u.1, v.0), (u.0, v.0)];
    // A tied hole's sides are built along the hole's own loop, and the lune's
    // runs back along them.
    let swapped = alike != tied.is_some();
    if swapped {
        corners.swap(1, 3);
    }
    let side = |a: (f64, f64), b: (f64, f64)| {
        if a.0 == b.0 {
            meridian(on, key, a.0, (a.1, b.1))
        } else {
            parallel(on, key, a.1, (a.0, b.0))
        }
    };
    let at = |(u, v): (f64, f64)| on.eval(u, v);
    // Out of the upper pole the lune's loop leaves along `down`, and out of
    // the lower one along the half that `down` hands on to.
    let (out_of, end) = match tied {
        Some(Tied::Lower) => {
            let next = body.get_half_edge(down.he_plus).unwrap().next;
            (next, -pole)
        }
        _ => (down.he_plus, pole),
    };
    if end < 0.0 {
        // The tie comes up from below, so it meets the hole's lower side.
        corners.rotate_left(if swapped { 1 } else { 3 });
    }
    let from = MevSite::Fan {
        he1: out_of,
        he2: out_of,
    };
    let bridge = meridian(on, key, 1.0, (end, corners[0].1));
    let bridge = body.mev(from, at(corners[0]), bridge, tol).unwrap();
    let mut site = match tied {
        Some(_) => MevSite::Fan {
            he1: bridge.he_minus,
            he2: bridge.he_minus,
        },
        None => MevSite::Lone {
            r#loop: body.kemr(bridge.he_plus, bridge.he_minus).unwrap().ring,
        },
    };
    let mut run = Vec::new();
    for pair in corners.windows(2) {
        let edge = side(pair[0], pair[1]);
        let made = body.mev(site, at(pair[1]), edge, tol).unwrap();
        site = MevSite::Fan {
            he1: made.he_minus,
            he2: made.he_minus,
        };
        run.push(made);
    }
    // The new face is the hole's, and the lune keeps its own.
    let (he1, he2, last) = match tied {
        Some(_) => (
            run[0].he_plus,
            run[2].he_minus,
            side(corners[0], corners[3]),
        ),
        None => (
            run[2].he_minus,
            run[0].he_plus,
            side(corners[3], corners[0]),
        ),
    };
    let ends = MefSite::Chords { he1, he2 };
    body.mef(ends, last, on_it(), tol).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// The unit ball in three faces: two caps, each the side of one circle
/// through its own pole, and first the band between the two circles, which
/// no edge joins.
fn band_between_two_caps() -> Body<f64> {
    let tol = Tol::witness();
    let on = On::Sphere.surface();
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(Point3::new(0.0, 0.0, 1.0), FaceSense::ALONG);
    let seed = seed.unwrap();
    let sense = FaceSense::ALONG;
    let surface = FaceSurface::New {
        surface: on.clone(),
        sense,
    };
    let key = body.set_face_surface(seed.face, surface).unwrap();
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let half = core::f64::consts::FRAC_PI_2;
    let bridge = meridian(&on, key, core::f64::consts::PI, (half, -half));
    let south = Point3::new(0.0, 0.0, -1.0);
    let bridge = body.mev(lone, south, bridge, tol).unwrap();
    let ring = body.kemr(bridge.he_plus, bridge.he_minus).unwrap().ring;
    for (r#loop, up) in [(seed.r#loop, 1.0), (ring, -1.0)] {
        // The cap's middle leans to `x`, and the band is on the circle's left.
        let middle = Vec3::new(0.4_f64.sin(), 0.0, up * 0.4_f64.cos());
        let centre = Point3::origin() + middle * 0.4_f64.cos();
        let out = (Point3::new(0.0, 0.0, up) - centre).normalize();
        let circle = Curve3::circle(centre, -middle, Size::fixture(0.4_f64.sin()), out);
        let circle = cut(&mut body, key, circle, (0.0, core::f64::consts::TAU));
        let site = MefSite::Lone { r#loop };
        let shared = FaceSurface::Shared { key, sense };
        body.mef(site, circle, shared, tol).unwrap();
    }
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// What the reader says of `body`'s first face, as built and turned.
fn first_both_ways(body: &Body<f64>) -> [Result<Sign, ChartSideUnread>; 2] {
    let first = faces(body)[0];
    let turned = body.flipped_face_sense_for_tests(first, Tol::witness());
    [read(body)[0], read(&turned.unwrap())[0]]
}

/// `body` with `face` turned and its images minted again, whatever tier 2 says
/// of an edge that ends inside a face.
fn turned(body: &Body<f64>, face: FaceKey) -> Body<f64> {
    let mut out = body.clone();
    let sense = out.get_face(face).unwrap().sense;
    out.set_face_sense(face, !sense).unwrap();
    crate::pcurves::mint_pcurves(&mut out, Tol::witness()).unwrap();
    out
}

/// What check 6 takes `face`'s boundary for, where it encodes no side.
fn encodes_none(body: &Body<f64>, face: FaceKey) -> Option<NoSide> {
    let view = body.face(face).unwrap();
    let images: Vec<_> = view
        .cycles()
        .map(|(_, cycle)| crate::props::image_with_tips(body, &cycle).unwrap().0.0)
        .collect();
    let loops: Vec<_> = images.iter().map(Vec::as_slice).collect();
    let band = Band::linear(Tol::witness()).unwrap();
    NoSide::of(body, face, view.surface().unwrap(), &loops, band)
}

/// **A horn's cusp is each of its chart's two ends, told apart**: a face that
/// reaches it from above passes one of them, so its loop encodes a side; the
/// lune from the one end to the other passes both.
///
/// *Breaks if* the ends are told apart by where they are, which on a horn is
/// one place.
#[test]
fn a_horns_cusp_is_two_ends_of_its_chart() {
    let tol = Tol::witness();
    let on = horn();
    let pole = pole_of(&on);
    let sense = FaceSense::ALONG;
    for (down_to, want) in [(1.0, None), (-pole, Some(NoSide::BothPoles))] {
        let mut body = Body::<f64>::new();
        let cusp = Point3::origin();
        let seed = body.mvfs(cusp, sense).unwrap();
        let surface = FaceSurface::New {
            surface: on.clone(),
            sense,
        };
        let key = body.set_face_surface(seed.face, surface).unwrap();
        let shared = FaceSurface::Shared { key, sense };
        // Down to the chart's other end the lune has a vertex at each end,
        // both at the cusp.
        let lone = MevSite::Lone {
            r#loop: seed.r#loop,
        };
        let down = meridian(&on, key, 0.0, (pole, down_to));
        let down = body.mev(lone, on.eval(0.0, down_to), down, tol).unwrap();
        let mut last = down.he_minus;
        if want.is_none() {
            let site = MevSite::Fan {
                he1: last,
                he2: last,
            };
            let along = parallel(&on, key, down_to, (0.0, 2.0));
            let along = body.mev(site, on.eval(2.0, down_to), along, tol).unwrap();
            last = along.he_minus;
        }
        let ends = MefSite::Chords {
            he1: last,
            he2: down.he_plus,
        };
        let up = meridian(&on, key, 2.0, (down_to, pole));
        body.mef(ends, up, shared, tol).unwrap();
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        assert_eq!(
            encodes_none(&body, faces(&body)[0]),
            want,
            "down to {down_to}"
        );
    }
}

/// The horn of radius 1 about `z`, whose two apexes are one cusp.
fn horn() -> Surface<f64> {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let sheet = geom::SpindleSheet::fixture(1.0, 1.0, Tol::witness());
    Surface::Spindle { frame, sheet }
}

/// The horn cut by whole parallels at the latitudes `rims`, which the meridian
/// at the azimuth 0 joins: what is above the first, first, then what is
/// between them, then what is below.
fn horn_between(rims: [f64; 2]) -> Body<f64> {
    let tol = Tol::witness();
    let (on, sense) = (horn(), FaceSense::ALONG);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(on.eval(0.0, rims[0]), sense).unwrap();
    let surface = FaceSurface::New {
        surface: on.clone(),
        sense,
    };
    let key = body.set_face_surface(seed.face, surface).unwrap();
    let on_it = || FaceSurface::Shared { key, sense };
    let round = |rim| parallel(&on, key, rim, (0.0, core::f64::consts::TAU));
    let site = MefSite::Lone {
        r#loop: seed.r#loop,
    };
    let first = body.mef(site, round(rims[0]), on_it(), tol).unwrap();
    let site = MevSite::Fan {
        he1: first.he_minus,
        he2: first.he_minus,
    };
    let down = meridian(&on, key, 0.0, (rims[0], rims[1]));
    let down = body.mev(site, on.eval(0.0, rims[1]), down, tol).unwrap();
    let site = MefSite::Chords {
        he1: down.he_minus,
        he2: down.he_minus,
    };
    body.mef(site, round(rims[1]), on_it(), tol).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// **A horn's band between two parallels is read with its cusp off it**, and
/// held by check 6; what is beyond each parallel holds the cusp at no vertex,
/// and is refused for that.
///
/// *Breaks if* the reader asks a face about a pole that it does not pass, or
/// the face beyond a rim passes.
#[test]
fn a_horns_band_is_read_with_its_cusp_off_it() {
    let body = horn_between([1.0, -1.0]);
    let [above, band, below] = faces(&body)[..] else {
        panic!("three faces");
    };
    assert_eq!(read(&body)[1], Ok(Sign::Positive));
    let named = |body: &Body<f64>, at: FaceKey| {
        let found = crate::validate_geometric(body, Tol::witness()).unwrap_err();
        let inverted = found.contains(&ValidationError::CurvedSenseInverted { face: at });
        let held = found.iter().any(|e| {
            matches!(e, ValidationError::ChartSingularityNotAVertex { face, .. } if *face == at)
        });
        (inverted, held)
    };
    assert_eq!(named(&body, band), (false, false));
    assert_eq!(named(&body, above), (false, true));
    assert_eq!(named(&body, below), (false, true));
    let turned = body.flipped_face_sense_for_tests(band, Tol::witness());
    assert_eq!(named(&turned.unwrap(), band), (true, false));
}

/// The horn's cap on one end of its chart: the meridian at the azimuth 0 from
/// the cusp to the parallel at `rim`, and that whole parallel. The second is
/// the cap.
fn horn_cap(rim: f64) -> (Body<f64>, FaceKey) {
    let (tol, sense) = (Tol::witness(), FaceSense::ALONG);
    let on = horn();
    let end = pole_of(&on).copysign(rim);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(Point3::origin(), sense).unwrap();
    let surface = FaceSurface::New {
        surface: on.clone(),
        sense,
    };
    let key = body.set_face_surface(seed.face, surface).unwrap();
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let seam = meridian(&on, key, 0.0, (end, rim));
    let seam = body.mev(lone, on.eval(0.0, rim), seam, tol).unwrap();
    let site = MefSite::Chords {
        he1: seam.he_minus,
        he2: seam.he_minus,
    };
    // The other way round below, so that the cap is on the left of it there too.
    let round = parallel(&on, key, rim, (0.0, core::f64::consts::TAU.copysign(rim)));
    let shared = FaceSurface::Shared { key, sense };
    body.mef(site, round, shared, tol).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    let on_seam = |face: &FaceKey| {
        let mut cycles = body.face(*face).unwrap().cycles();
        cycles.any(|(_, cycle)| cycle.contains(&seam.he_plus))
    };
    let cap = faces(&body).into_iter().find(on_seam).unwrap();
    (body, cap)
}

/// **A horn's cap is read, from above and from below, and one whose loop does
/// not lift is refused for that**, before a corner that is not told from a
/// pole. The stored image tells which end of the chart the cusp is, and the
/// turned cap has none: its images do not close, so none is stored.
///
/// *Breaks if* a corner not told from a pole is refused before the face's loops
/// are read: check 6 then names the turned cap beside what the pcurves say.
#[test]
fn a_horns_cap_turned_is_refused_for_its_loop_and_not_for_its_cusp() {
    for rim in [1.0, -1.0] {
        let (body, cap) = horn_cap(rim);
        let band = Band::linear(Tol::witness()).unwrap();
        assert_eq!(chart_side(&body, cap, band), Ok(Sign::Positive), "{rim}");
        let found = crate::validate_geometric(&body, Tol::witness()).unwrap_err();
        let side = |e: &ValidationError| {
            matches!(e, ValidationError::CurvedSideUnread { face, .. }
                | ValidationError::CurvedSenseInverted { face } if *face == cap)
        };
        assert!(!found.iter().any(side), "{rim}: {found:?}");
        let turned = body.flipped_face_sense_for_tests(cap, Tol::witness());
        let turned = turned.unwrap();
        let refused = Err(ChartSideUnread::Refused(CurvedSideWhy::Unlifted));
        assert_eq!(chart_side(&turned, cap, band), refused, "{rim}, turned");
    }
}

/// The holes tried: one wide, and one 12ε square.
fn holes() -> [[f64; 2]; 2] {
    [[0.3; 2], [12.0 * Tol::witness().get().eps; 2]]
}

const TWO_REGIONS: Result<Sign, ChartSideUnread> =
    Err(ChartSideUnread::Refused(CurvedSideWhy::NoOneRegion));

/// **Loops that pass both poles are read under the right bit alone**: a lune
/// with a hole, on a sphere, a lemon, an apple and a horn, the hole wide and 12ε
/// square, where its mean width is in the band; and a band between two circles, each through one pole. Under the
/// wrong bit each is two regions, and with the hole's loop turned it is none
/// under either.
///
/// *Breaks if* the reader takes the winding round one point for the face's
/// side where the turn at each pole follows the face's own bit.
#[test]
fn loops_through_both_poles_are_read_under_one_bit() {
    for on in &with_two_poles() {
        for size in holes() {
            let said = first_both_ways(&holed_lune(on, size, false));
            assert_eq!(said, [Ok(Sign::Positive), TWO_REGIONS], "{on:?}, {size:?}");
            let said = first_both_ways(&holed_lune(on, size, true));
            assert_eq!(said, [TWO_REGIONS; 2], "{on:?}, {size:?}, alike");
        }
    }
    let said = first_both_ways(&band_between_two_caps());
    assert_eq!(said, [Ok(Sign::Positive), TWO_REGIONS], "the band");
}

/// **An edge that a face has on both sides bounds nothing**: the lune with a
/// hole reads the same with the edge from either pole to the hole left in it,
/// though its one loop then passes that pole twice.
///
/// *Breaks if* a lone loop that passes both poles is refused for that, or its
/// turned bit passes.
#[test]
fn a_hole_tied_to_a_pole_is_a_hole() {
    for on in &with_two_poles() {
        for tied in [Tied::Upper, Tied::Lower] {
            let body = lune_with_a_hole(on, [0.3; 2], false, Some(tied));
            let lune = body.face(faces(&body)[0]).unwrap();
            assert_eq!(lune.cycles().count(), 1, "one loop");
            let said = first_both_ways(&body);
            assert_eq!(said[0], Ok(Sign::Positive), "{on:?}, {tied:?}");
            assert!(said[1].is_err(), "{on:?}, {tied:?}: turned");
            let named = |body: &Body<f64>| {
                let lune = faces(body)[0];
                check_6(body).iter().any(|e| {
                    matches!(e,
                    ValidationError::CurvedSenseInverted { face }
                    | ValidationError::CurvedSideUnread { face, .. } if *face == lune)
                })
            };
            assert!(!named(&body), "{on:?}, {tied:?}: {:?}", check_6(&body));
            let turned = body.flipped_face_sense_for_tests(faces(&body)[0], Tol::witness());
            assert!(named(&turned.unwrap()), "{on:?}, {tied:?}: turned");
        }
    }
}

/// **A spheroid's poles are passed as a ball's are**, long or flat: the lune
/// clear of the hole passes each once and encodes no side, and the lune with
/// the hole encodes one, whether nothing ties the hole or an edge to either
/// pole does, as built and turned. The point reader has no spheroid yet, so
/// the face is refused by its kind, or turned as wound against its sense.
///
/// *Breaks if* a spheroid's passes are not counted, or an unread side passes.
#[test]
fn a_spheroids_poles_are_passed_as_a_balls_are() {
    let axis = (Point3::origin(), Vec3::unit_z());
    let tol = Tol::witness();
    for tied in [None, Some(Tied::Upper), Some(Tied::Lower)] {
        let ball = lune_with_a_hole(&On::Sphere.surface(), [0.3; 2], false, tied);
        for ratio in [0.5, 2.0] {
            let long = crate::test_support_fixtures::stretched_along(&ball, axis, ratio, tol);
            for turned in [false, true] {
                let turn = |body: &Body<f64>| {
                    let turned = faces(body).into_iter().filter(|_| turned);
                    turned.fold(body.clone(), |body, face| {
                        body.flipped_face_sense_for_tests(face, tol).unwrap()
                    })
                };
                let what = format!("{tied:?}, {ratio}, turned {turned}");
                let (ball, long) = (turn(&ball), turn(&long));
                let [lune, rest, _] = faces(&long)[..] else {
                    panic!("three faces");
                };
                for body in [&ball, &long] {
                    let said = [lune, rest].map(|face| encodes_none(body, face));
                    assert_eq!(said, [None, Some(NoSide::BothPoles)], "{what}");
                }
                assert_eq!(read(&long)[0], Err(ChartSideUnread::NoChart), "{what}");
                let found = crate::validate_geometric(&long, tol).unwrap_err();
                let named = |e: &ValidationError| match e {
                    ValidationError::FaceRegionUnbuilt { face, .. } => *face == lune,
                    ValidationError::CurvedSenseInverted { face } => turned && *face == lune,
                    _ => false,
                };
                assert!(found.iter().any(named), "{what}: {found:?}");
            }
        }
    }
}

/// **Check 6 holds the bit of a lune with a hole**, on each sheet, however
/// small the hole: as built it says nothing of the lune, and turned it names
/// it.
///
/// *Breaks if* the lune passes as a loop that encodes no side, or its turned
/// bit passes.
#[test]
fn check_6_holds_a_lune_with_a_hole() {
    for on in &with_two_poles() {
        for size in holes() {
            let body = holed_lune(on, size, false);
            let lune = faces(&body)[0];
            let named = |body: &Body<f64>| {
                check_6(body).into_iter().any(|e| match e {
                    ValidationError::CurvedSenseInverted { face }
                    | ValidationError::CurvedSideUnread { face, .. } => face == lune,
                    _ => false,
                })
            };
            assert!(!named(&body), "{on:?}, {size:?}: {:?}", check_6(&body));
            let turned = body.flipped_face_sense_for_tests(lune, Tol::witness());
            assert!(named(&turned.unwrap()), "{on:?}, {size:?}: turned");
        }
    }
}

/// `on` in three faces, the lune over the azimuths 0 to 2 less a petal of its
/// upper pole, the rest of the sheet, and the petal; and the first of them,
/// whose one loop passes the upper pole twice and the lower once.
fn lune_less_a_petal(on: &Surface<f64>) -> (Body<f64>, FaceKey) {
    let (tol, pole) = (Tol::witness(), pole_of(on));
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(on.eval(0.0, pole), FaceSense::ALONG).unwrap();
    let sense = FaceSense::ALONG;
    let surface = FaceSurface::New {
        surface: on.clone(),
        sense,
    };
    let key = body.set_face_surface(seed.face, surface).unwrap();
    let on_it = || FaceSurface::Shared { key, sense };
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let down = meridian(on, key, 0.0, (pole, -pole));
    let down = body.mev(lone, on.eval(0.0, -pole), down, tol).unwrap();
    let ends = MefSite::Chords {
        he1: down.he_minus,
        he2: down.he_plus,
    };
    let up = meridian(on, key, 2.0, (-pole, pole));
    body.mef(ends, up, on_it(), tol).unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let foot = 0.4 * pole;
    let side = meridian(on, key, 0.8, (pole, foot));
    let at = on.eval(0.8, foot);
    let side = body.mev(fan(down.he_plus), at, side, tol).unwrap();
    let along = parallel(on, key, foot, (0.8, 1.2));
    let at = on.eval(1.2, foot);
    let along = body.mev(fan(side.he_minus), at, along, tol).unwrap();
    let ends = MefSite::Chords {
        he1: along.he_minus,
        he2: side.he_plus,
    };
    let back = meridian(on, key, 1.2, (foot, pole));
    body.mef(ends, back, on_it(), tol).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    let edges = |face: &FaceKey| {
        let outer = body.get_face(*face).unwrap().outer;
        let on_it = body.half_edges().filter(|(_, he)| he.parent_loop == outer);
        on_it.count()
    };
    let lune = faces(&body).into_iter().find(|face| edges(face) == 5);
    let lune = lune.unwrap();
    (body, lune)
}

/// **A lone loop that passes both poles, one of them twice, encodes a side**,
/// and is not passed as one that encodes none: as built nothing is said, and
/// turned it is named. On a sheet the closed form reads it, and on a ball the
/// point reader, by what the loop winds.
///
/// *Breaks if* a loop that passes each pole at least once is taken for one
/// that passes each just once, which passes with its bit unheld.
#[test]
fn a_loop_twice_at_a_pole_encodes_a_side() {
    for on in &with_two_poles() {
        let (body, lune) = lune_less_a_petal(on);
        let said = |body: &Body<f64>| {
            let of_it = check_6(body).into_iter().filter(|e| match e {
                ValidationError::CurvedSenseInverted { face }
                | ValidationError::CurvedSideUnread { face, .. } => *face == lune,
                _ => false,
            });
            of_it.collect::<Vec<_>>()
        };
        let turned = body.flipped_face_sense_for_tests(lune, Tol::witness());
        let (built, turned) = (said(&body), said(&turned.unwrap()));
        assert_eq!(built, [], "{on:?}");
        if matches!(on, Surface::Sphere { .. }) {
            assert!(
                matches!(turned[..], [ValidationError::CurvedSideUnread { .. }]),
                "{turned:?}"
            );
        } else {
            let named = ValidationError::CurvedSenseInverted { face: lune };
            assert_eq!(turned, [named], "{on:?}");
        }
    }
}

/// The lune over the azimuths 0 to 2 with an edge into it from its upper pole,
/// which is what it has on both sides.
fn lune_with_a_slit(on: &Surface<f64>) -> Body<f64> {
    let (tol, pole) = (Tol::witness(), pole_of(on));
    let sense = FaceSense::ALONG;
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(on.eval(0.0, pole), sense).unwrap();
    let surface = FaceSurface::New {
        surface: on.clone(),
        sense,
    };
    let key = body.set_face_surface(seed.face, surface).unwrap();
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let down = meridian(on, key, 0.0, (pole, -pole));
    let down = body.mev(lone, on.eval(0.0, -pole), down, tol).unwrap();
    let ends = MefSite::Chords {
        he1: down.he_minus,
        he2: down.he_plus,
    };
    let up = meridian(on, key, 2.0, (-pole, pole));
    let shared = FaceSurface::Shared { key, sense };
    body.mef(ends, up, shared, tol).unwrap();
    let out_of = MevSite::Fan {
        he1: down.he_plus,
        he2: down.he_plus,
    };
    let slit = meridian(on, key, 1.0, (pole, 0.1));
    body.mev(out_of, on.eval(1.0, 0.1), slit, tol).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// **An edge into a lune from its pole says which side the lune is**: its one
/// cycle passes each pole once and has two corners at the one, so it is read,
/// and turned it is refused. The lune beside it encodes no side.
///
/// *Breaks if* passes are counted and not corners, which passes the turned lune
/// as a face whose bit nothing says.
#[test]
fn a_lune_with_an_edge_into_it_encodes_a_side() {
    for on in &with_two_poles() {
        let body = lune_with_a_slit(on);
        let said = faces(&body)
            .into_iter()
            .map(|face| encodes_none(&body, face));
        let said: Vec<_> = said.collect();
        assert_eq!(said, [None, Some(NoSide::BothPoles)], "{on:?}");
        assert_eq!(read(&body)[0], Ok(Sign::Positive), "{on:?}");
        let turned = read(&turned(&body, faces(&body)[0]))[0];
        let gap = super::super::super::SplineTrimGap::NoClosedLift;
        let refused = Err(ChartSideUnread::Refused(CurvedSideWhy::Chain(gap)));
        assert_eq!(turned, refused, "{on:?}");
    }
}

/// **A corner that is not told from a pole leaves the side unread**, as built
/// and turned: how many corners stand at the pole is not known, and that is
/// what tells the bit. No public door builds one, so the pole's own vertex is
/// moved into the band off it.
///
/// *Breaks if* such a corner is counted as at the pole or as off it: a lune is
/// then read, and reads the same whatever its bit.
#[test]
fn a_corner_not_told_from_a_pole_leaves_the_side_unread() {
    let unread = Err(ChartSideUnread::Refused(CurvedSideWhy::PoleUntold));
    let sheet = On::Sphere.surface();
    let built = lune_with_a_slit(&sheet);
    let lune = faces(&built)[1];
    let turned = turned(&built, lune);
    for (what, mut body) in [("built", built), ("turned", turned)] {
        assert_eq!(encodes_none(&body, lune), Some(NoSide::BothPoles), "{what}");
        let top = sheet.eval(0.0, pole_of(&sheet));
        let mut points = body.points.iter();
        let (at, _) = points.find(|(_, p)| (**p - top).norm() < 0.5).unwrap();
        body.points.get_mut(at).unwrap().x += 3.0 * Tol::witness().get().eps;
        assert_eq!(encodes_none(&body, lune), None, "{what}, moved");
        assert_eq!(read(&body)[1], unread, "{what}, moved");
    }
}

/// The unit ball, cut along the azimuth 0 from pole to pole, less a hole of its
/// own loop: a crescent across the equator, `width` wide in its middle. The
/// second is the ball's face.
fn ball_with_a_crescent_hole(width: f64) -> (Body<f64>, FaceKey) {
    let (tol, sense) = (Tol::witness(), FaceSense::ALONG);
    let on = &On::Sphere.surface();
    let pole = pole_of(on);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(on.eval(0.0, pole), sense).unwrap();
    let surface = FaceSurface::New {
        surface: on.clone(),
        sense,
    };
    let key = body.set_face_surface(seed.face, surface).unwrap();
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let seam = meridian(on, key, 0.0, (pole, -pole));
    let seam = body.mev(lone, on.eval(0.0, -pole), seam, tol).unwrap();
    let (head, foot) = (on.eval(1.0, 0.3), on.eval(1.0, -0.3));
    let bridge = meridian(on, key, 1.0, (pole, 0.3));
    let bridge = body.mev(fan(seam.he_plus), head, bridge, tol).unwrap();
    let r#loop = body.kemr(bridge.he_plus, bridge.he_minus).unwrap().ring;
    // Down the bowed side and back up the meridian, the face on the left.
    let bowed = {
        let middle = on.eval(1.0 + width, 0.0);
        let normal = (middle - head).cross(foot - middle).normalize();
        let centre = Point3::origin() + normal * normal.dot(head - Point3::origin());
        let (from, to) = (head - centre, foot - centre);
        let angle = normal.dot(from.cross(to)).atan2(from.dot(to));
        let radius = Size::fixture(from.norm());
        let circle = Curve3::circle(centre, normal, radius, from.normalize());
        arc(circle, (0.0, angle), key)
    };
    let bowed = body
        .mev(MevSite::Lone { r#loop }, foot, bowed, tol)
        .unwrap();
    let ends = MefSite::Chords {
        he1: bowed.he_minus,
        he2: bowed.he_plus,
    };
    let up = meridian(on, key, 1.0, (-0.3, 0.3));
    let shared = FaceSurface::Shared { key, sense };
    body.mef(ends, up, shared, tol).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    let two_loops = |face: &FaceKey| body.face(*face).unwrap().cycles().count() == 2;
    let ball = faces(&body).into_iter().find(two_loops).unwrap();
    (body, ball)
}

/// **A ball with both poles inside its face and a thin hole of its own loop is
/// told from its turn by the count of its outlines**, where the points beside
/// the edges no longer find one in the hole, which is all that the face leaves.
///
/// *Breaks if* the outlines are not counted where a pole is inside the face:
/// the points off the hole agree on the turned bit.
#[test]
fn a_ball_with_a_thin_hole_is_told_from_its_turn_by_its_outlines() {
    let width = 1e-6;
    let (body, ball) = ball_with_a_crescent_hole(width);
    let turned = turned(&body, ball);
    for over in [1000.0, 10.0, 4.0, 3.0, 2.4, 2.1] {
        let band = Band::new(width / over, 10.0 * width / over).unwrap();
        let built = chart_side(&body, ball, band);
        assert_eq!(built, Ok(Sign::Positive), "{over} eps wide");
        let turned = chart_side(&turned, ball, band);
        let refused = Err(ChartSideUnread::Refused(CurvedSideWhy::NoOneRegion));
        assert_eq!(turned, refused, "{over} eps wide, turned");
    }
}

// ---- What the chart says of itself ----

/// **A box of a chart is held by the points that its hull is said to have**:
/// long round the axis and short along it, short and long, and long in both,
/// on each chart.
///
/// *Breaks if* the way round the axis is left out of the hull, or the way
/// along it.
#[test]
fn a_boxs_hull_holds_the_chart_over_it() {
    use super::super::Rect;
    use super::{Chart, Revolved};
    let mut charts: Vec<_> = [On::Cylinder, On::Cone, On::Sphere].map(On::surface).into();
    charts.extend(with_two_poles().into_iter().skip(1));
    for on in &charts {
        for (u, v) in [(1.2, 1e-3), (1e-3, 0.4), (1.2, 0.4)] {
            let over = Rect {
                u: (0.7 - u, 0.7 + u),
                v: (0.5 - v, 0.5 + v),
            };
            let hull = Revolved(on).hull(over).unwrap();
            let range = |of: fn(&Point3<f64>) -> f64| {
                let all = hull.iter().map(of);
                all.fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
            };
            let axes: [fn(&Point3<f64>) -> f64; 3] = [|p| p.x, |p| p.y, |p| p.z];
            for i in 0..=8 {
                for j in 0..=8 {
                    let [s, t] = [i, j].map(|k| f64::from(k) / 4.0 - 1.0);
                    let p = on.eval(0.7 + s * u, 0.5 + t * v);
                    for of in axes {
                        let (lo, hi) = range(of);
                        let x = of(&p);
                        assert!(lo <= x && x <= hi, "{on:?} over {over:?}: {p:?}");
                    }
                }
            }
        }
    }
}

/// **A stretch's box holds the points that it runs between**, to the last
/// bit, on each kind of image that these charts store.
///
/// *Breaks if* an end falls outside: a ray through a point that two stretches
/// share then meets both of them, or neither, and the side read is wrong.
#[test]
fn a_stretchs_box_holds_its_ends_to_the_last_bit() {
    use super::{Drawn, Image, Part, Stretch};
    let mut bodies: Vec<_> = [On::Cylinder, On::Cone, On::Sphere]
        .map(|on| on.lens(0.02))
        .into();
    bodies.push(band_between_two_caps());
    bodies.extend(with_two_poles().map(|on| holed_lune(&on, [0.3; 2], false)));
    for body in &bodies {
        for (key, _) in body.half_edges() {
            let stored = body.pcurve(key).unwrap();
            let image = Image {
                pcurve: stored.pcurve().clone(),
                span: stored.params(),
            };
            let mut stretches = vec![Drawn::Image(std::sync::Arc::new(image), Part::WHOLE)];
            for _ in 0..6 {
                let halves = stretches.iter().map(Stretch::halves);
                stretches = halves.flat_map(|(a, b)| [a, b]).collect();
            }
            for stretch in &stretches {
                let held = stretch.bbox().unwrap();
                for [u, v, _] in [stretch.first(), stretch.last()] {
                    let inside = |(lo, hi): (f64, f64), x: f64| lo <= x && x <= hi;
                    assert!(inside(held.u, u) && inside(held.v, v), "{stretch:?}");
                }
            }
        }
    }
}
