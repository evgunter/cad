//! **A depth with its far end slid sideways** (`Extrusion::Distance`): the
//! prism between the profile and its copy at the slid place, by closed
//! form, and one body with the vector that the depth and the slide come to.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::an_arc_extrudes_along_any_lean::{Bulges, OBROUND, ROUNDED, profile};
use geom_core::{Dual64, Point2, Point3, RigidMotion, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, ValidatedProfile};
use sweep::{ExtrudeError, ExtrudeSide, Extruded, Extrusion, extrude};

/// An L of area 3.
const L: [(f64, f64); 6] = [
    (0.0, 0.0),
    (2.0, 0.0),
    (2.0, 1.0),
    (1.0, 1.0),
    (1.0, 2.0),
    (0.0, 2.0),
];

fn the_l<T: geom::StoresFoot>(plane: SketchPlane<T>) -> ValidatedProfile<T> {
    let k = T::from_f64;
    Profile::new(
        plane,
        vec![ProfileLoop::polygon(
            L.map(|(x, y)| Point2::new(k(x), k(y))),
        )],
    )
    .validate(Tol::witness())
    .unwrap()
}

/// The disc of radius ½ about the origin.
fn a_disc<T: geom::StoresFoot + geom_core::Bounds>() -> ValidatedProfile<T> {
    let disc = profile::replay(
        &[profile::Step::Circle {
            centre: Point2::new(T::zero(), T::zero()),
            radius: T::from_f64(0.5),
        }],
        Tol::witness(),
    )
    .unwrap();
    profile::ConstructedProfile::new(SketchPlane::xy(), vec![disc])
        .validate(Tol::witness())
        .unwrap()
}

fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() < 1e-12, "{what}: {got} for {want}");
}

/// **Any slide leaves the volume the area times the depth, the near end
/// where the profile is, and the far end its copy at the slid place**,
/// on either side of the plane.
#[test]
fn a_slid_prism_stands_where_its_slide_says() {
    let vp = the_l(SketchPlane::<f64>::xy());
    for (depth, slide) in [
        (1.5, (0.0, 0.0)),
        (1.5, (0.7, 0.0)),
        (0.25, (-0.4, 1.1)),
        (0.5, (3.0, -4.0)),
    ] {
        for side in ExtrudeSide::ALL {
            let what = format!("{depth} by {slide:?} {side:?}");
            let built = extrude(
                &vp,
                Extrusion::Distance {
                    depth,
                    side,
                    slide: Some(Vec2::new(slide.0, slide.1)),
                },
                Tol::witness(),
            )
            .unwrap_or_else(|e| panic!("{what}: {e}"));
            let volume = crate::common::differential::body_volume(&built.body);
            near(&what, volume, 3.0 * depth);
            let z = match side {
                ExtrudeSide::Along => depth,
                ExtrudeSide::Against => -depth,
            };
            let mut want: Vec<[f64; 3]> = L
                .iter()
                .flat_map(|&(x, y)| [[x, y, 0.0], [x + slide.0, y + slide.1, z]])
                .collect();
            for (_, v) in built.body.vertices() {
                let p = built.body.get_point(v.point).unwrap();
                let at = want
                    .iter()
                    .position(|w| {
                        (w[0] - p.x).abs() + (w[1] - p.y).abs() + (w[2] - p.z).abs() < 1e-12
                    })
                    .unwrap_or_else(|| panic!("{what}: no corner is due at {p:?}"));
                want.swap_remove(at);
            }
            assert!(want.is_empty(), "{what}: no vertex at {want:?}");
        }
    }
}

/// **The depth is read as a size whatever the slide**: a sideways
/// vector has none, and a negative depth is told so.
#[test]
fn a_slide_is_no_depth() {
    let vp = the_l(SketchPlane::<f64>::xy());
    let at = |depth| {
        extrude(
            &vp,
            Extrusion::Distance {
                depth,
                side: ExtrudeSide::Along,
                slide: Some(Vec2::new(1.0, 0.0)),
            },
            Tol::witness(),
        )
        .map(|_| ())
    };
    assert_eq!(at(0.0), Err(ExtrudeError::DegenerateExtrusion));
    assert!(matches!(at(-1.0), Err(ExtrudeError::NegativeDepth { .. })));
}

/// The xy plane, and one tilted about a skew axis off the origin.
fn planes<T: geom_core::Decide>() -> [SketchPlane<T>; 2] {
    let v = |[x, y, z]: [f64; 3]| Vec3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z));
    let tilted = RigidMotion::squared(
        Point3::origin() + v([0.1, 0.2, 0.3]),
        v([0.3, -0.7, 0.4]),
        v([1.0, 0.2, 0.1]),
    );
    [SketchPlane::xy(), SketchPlane::from_frame(tilted)]
}

/// Where a body's vertices stand, in its own order.
fn points<T: geom_core::Real + topo::AtRestPolicy>(e: &Extruded<T>) -> Vec<Point3<T>> {
    let at = |v: topo::PointKey| *e.body.get_point(v).unwrap();
    e.body.vertices().map(|(_, v)| at(v.point)).collect()
}

/// **A slide and the vector it comes to are one extrusion**: on any plane
/// and either side of it they build one prism, or refuse alike, at slides
/// from under ε to a thousand times the profile.
#[test]
fn a_slide_is_the_vector_it_comes_to() {
    let tol = Tol::witness();
    for plane in planes::<f64>() {
        let vp = the_l(plane);
        let frame = plane.frame();
        let (u, v, n) = (frame.linear().c0, frame.linear().c1, frame.linear().c2);
        for depth in [1.5, 20.0 * tol.k() * tol.eps()] {
            for (x, y) in [(0.5, 0.0), (0.0, 1e-13), (3.0, -4.0), (1000.0, 1.0)] {
                for side in ExtrudeSide::ALL {
                    let rise = if side == ExtrudeSide::Along { n } else { -n };
                    let slide = Vec2::new(x, y);
                    let slid = Extrusion::Distance {
                        depth,
                        side,
                        slide: Some(slide),
                    };
                    let vector = Extrusion::Vector(rise * depth + u * x + v * y);
                    let what = format!("{depth:e} {side:?} ({x}, {y})");
                    match [slid, vector].map(|by| extrude(&vp, by, tol)) {
                        [Ok(a), Ok(b)] => {
                            let near = 1e-12 * (40.0 + x.abs());
                            for (p, q) in points(&a).iter().zip(points(&b)) {
                                assert!((*p - q).norm() < near, "{what}: {p:?} {q:?}");
                            }
                        }
                        [Err(a), Err(b)] => assert_eq!(
                            core::mem::discriminant(&a),
                            core::mem::discriminant(&b),
                            "{what}: {a} / {b}"
                        ),
                        [a, b] => panic!("{what}: {:?} / {:?}", a.err(), b.err()),
                    }
                }
            }
        }
    }
}

/// **A slide moves the far end alone**, by its own axis: its tangent there
/// is one along `u`, at a slide of zero as anywhere.
#[test]
fn a_slides_tangent_moves_the_far_end_alone() {
    let c = Dual64::constant;
    for plane in planes::<Dual64>() {
        let u = plane.frame().linear().c0;
        for at in [0.0, -3.0] {
            let by = Extrusion::Distance {
                depth: c(1.5),
                side: ExtrudeSide::Along,
                slide: Some(Vec2::new(Dual64::variable(at), c(0.0))),
            };
            let built = extrude(&the_l(plane), by, Tol::witness()).unwrap();
            let moved = points(&built).into_iter().filter(|p| {
                let d = [p.x.deriv, p.y.deriv, p.z.deriv];
                let off = |to: [f64; 3]| (0..3).map(|k| (d[k] - to[k]).abs()).sum::<f64>();
                let far = off([u.x.value, u.y.value, u.z.value]) < 1e-12;
                assert!(far || off([0.0; 3]) < 1e-12, "{at}: {d:?}");
                far
            });
            assert_eq!(moved.count(), L.len(), "{at}: the far end's corners");
        }
    }
}

/// **A profile that holds an arc takes a slide as it takes the vector that the
/// depth and the slide come to**: one body, wall for wall, by volume, kinds and
/// names, the faces and edges that each segment and corner swept. The arcs'
/// walls lean into elliptic cylinders, and a slide of nothing leaves them
/// circular.
///
/// Mutants: the slide against the sketch normal taken with its sign turned; the
/// walls listed from another corner under a slide.
#[test]
fn a_slid_arc_profile_is_its_leaned_twin() {
    let tol = Tol::witness();
    let pi = core::f64::consts::PI;
    let plane = SketchPlane::<f64>::xy;
    // Two arcs of the unit circle through (0, ±0.6): each segment's half
    // angle is `asin 0.6`, whose bulge is 1/3.
    let lens: Bulges = &[(0.0, -0.6, 1.0 / 3.0), (0.0, 0.6, 1.0 / 3.0)];
    let of_a_lens = 2.0 * (0.6_f64.asin() - 0.6 * 0.8);
    for (what, vp, area) in [
        ("a disc", a_disc::<f64>(), pi / 4.0),
        ("a lens", profile(plane(), &[lens]), of_a_lens),
        ("an obround", profile(plane(), &[OBROUND]), 2.0 + pi / 4.0),
    ] {
        let read = |by| {
            let built = extrude(&vp, by, tol).unwrap();
            let walls: Vec<_> = built
                .walls
                .iter()
                .flatten()
                .map(|w| built.body.face_surface(w.face).unwrap().clone())
                .collect();
            let kinds: Vec<_> = built
                .body
                .faces()
                .map(|(f, _)| (f, built.body.face_surface(f).unwrap().kind()))
                .collect();
            let names = (
                built.regions[0].top,
                built.regions[0].bottom,
                built.walls.clone(),
                built.reversed,
            );
            let volume = topo::test_support::pinned_volume(what, &built.body, tol).volume;
            ((names, kinds), walls, volume)
        };
        for (depth, side, slide) in [
            (1.0, ExtrudeSide::Along, (0.5, 0.0)),
            (0.4, ExtrudeSide::Against, (-0.3, 1.2)),
            (2.0, ExtrudeSide::Along, (0.0, 0.0)),
        ] {
            let what = format!("{what} by {depth} {side:?}, slid {slide:?}");
            let rise = match side {
                ExtrudeSide::Along => depth,
                ExtrudeSide::Against => -depth,
            };
            let (slid, walls, volume) = read(Extrusion::Distance {
                depth,
                side,
                slide: Some(Vec2::new(slide.0, slide.1)),
            });
            let (leaned, twins, twin) = read(Extrusion::Vector(Vec3::new(slide.0, slide.1, rise)));
            assert_eq!(slid, leaned, "{what}: the faces, their kinds and names");
            assert_eq!(format!("{walls:?}"), format!("{twins:?}"), "{what}");
            let level = slide == (0.0, 0.0);
            let oval = walls
                .iter()
                .any(|wall| wall.kind() == geom::SurfaceKind::EllipticCylinder);
            assert_eq!(oval, !level, "{what}");
            near(&what, volume, area * depth);
            near(&what, twin, volume);
        }
    }
}

/// **An extrude that states no slide builds what a slide of zero does**, bit
/// for bit: its arcs' walls are their own cylinders, read for no lean.
#[test]
fn a_slide_left_out_is_a_slide_of_zero() {
    let vp = profile(SketchPlane::<f64>::xy(), &[OBROUND]);
    for side in ExtrudeSide::ALL {
        let read = |slide| {
            let depth = 0.7;
            let by = Extrusion::Distance { depth, side, slide };
            let built = extrude(&vp, by, Tol::witness()).unwrap();
            let walls: Vec<_> = built
                .walls
                .iter()
                .flatten()
                .map(|w| built.body.face_surface(w.face).unwrap().clone())
                .collect();
            format!("{:?} {walls:?} {:?}", built.walls, points(&built))
        };
        assert_eq!(read(None), read(Some(Vec2::new(0.0, 0.0))), "{side:?}");
    }
}

/// **A slide so long for its depth that an arc's wall or its rim flattens
/// refuses in the slide's words**, and never the vector's: at the wall, and at
/// the rim where the wall is thicker and its fold over the cap is not.
///
/// Mutant: the vector's advice under a slide.
#[test]
fn a_slide_that_flattens_an_arcs_wall_says_to_slide_less() {
    let tol = Tol::witness();
    let vp = profile(SketchPlane::<f64>::xy(), &[ROUNDED]);
    let oval = profile(SketchPlane::<f64>::xy(), &[OBROUND]);
    let width = tol.k() * tol.eps();
    for (vp, depth, wall) in [(&vp, 4.0 * width, true), (&oval, 40.0 * width, false)] {
        let slid = |depth| {
            let slide = Some(Vec2::new(0.6, 0.8));
            let side = ExtrudeSide::Along;
            extrude(vp, Extrusion::Distance { depth, side, slide }, tol)
        };
        let refused = slid(depth).expect_err("flattened");
        let kind = match refused {
            ExtrudeError::WallFlattened { .. } => wall,
            ExtrudeError::SliverRim { .. } => !wall,
            _ => false,
        };
        assert!(kind, "{refused:?}");
        let text = refused.to_string();
        assert!(
            text.contains("slide the far end less or extrude deeper"),
            "{text}"
        );
        assert!(!text.contains("steeply"), "{text}");
        assert!(slid(0.5).is_ok(), "a deeper one builds");
    }
}
