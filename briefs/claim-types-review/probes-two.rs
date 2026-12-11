//! Review probes for PR 9004. Public items of `geom_brep` / `geom` /
//! `geom_core` only (no `super::*`), so each path is one a caller in
//! another crate has.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use std::sync::Arc;

use crate::claim::{self, Against, All, AllRefused, DatumAt, Tilt};
use crate::{KnownPoint, Reach};
use geom::cover::{Cover, ParamWindow};
use geom::{Curve3, Frame, Surface};
use geom_core::{Band, NonzeroSign, Point3, Tol, UnitVec3, Vec3};

const NAMES: [&str; 2] = ["review_far", "review_floor"];
const SOME: &str = "review_some";

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}
fn frame(o: Point3<f64>, axis: Vec3<f64>) -> Frame<f64> {
    let axis = axis.normalize();
    Frame::new(o, axis, axis.orthonormal_basis().0)
}
fn plane(o: Point3<f64>, n: Vec3<f64>) -> Surface<f64> {
    Surface::Plane { frame: frame(o, n) }
}
fn line(a: Point3<f64>, b: Point3<f64>) -> (Curve3<f64>, (f64, f64)) {
    let (dir, len) = UnitVec3::chord(b - a);
    (Curve3::line(a, dir), (0.0, len))
}
fn polygon(vs: &[Point3<f64>]) -> Arc<Reach<f64>> {
    let edges: Vec<_> = (0..vs.len())
        .map(|i| line(vs[i], vs[(i + 1) % vs.len()]))
        .collect();
    let cover = edges
        .iter()
        .map(|(c, (t0, t1))| c.cover_over(ParamWindow::new(*t0, *t1)).unwrap())
        .reduce(Cover::hull)
        .unwrap()
        .convex();
    let refs: Vec<_> = edges.iter().map(|(c, s)| (c, *s)).collect();
    Arc::new(Reach::of_face_region(cover, vs, &refs))
}
fn cylinder_z(r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(Point3::origin(), Vec3::new(0.0, 0.0, 1.0)),
        radius: geom::Radius::fixture_at(r, Tol::witness()),
    }
}

/// P1. A caller's two numbers make either All claim, over any reach,
/// against any carrier: the tilt's `read` is the caller's closure.
#[test]
fn p1_a_callers_two_numbers_make_a_claim() {
    // A face 2 wide standing square through the plane z = 0: its points
    // stand from -1 to +1 off it.
    let face = polygon(&[
        p(0.0, 0.0, -1.0),
        p(4.0, 0.0, -1.0),
        p(4.0, 0.0, 1.0),
        p(0.0, 0.0, 1.0),
    ]);
    let against = Against::Surface(plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0)));
    let honest = claim::all(&face, &against, None, NAMES, band());
    eprintln!("P1 no tilt: {honest:?}");
    assert!(matches!(honest, Err(AllRefused::InBand(_))));
    let zero = |_: Point3<f64>| (0.0, 0.0);
    let got = claim::all(
        &face,
        &against,
        Some(Tilt { at: DatumAt::Middle, read: &zero }),
        NAMES,
        band(),
    );
    eprintln!("P1 read = (0, 0): {:?}", got.as_ref().map(|c| match c {
        All::Zero(z) => format!("AllZero bound {:?}", z.bound()),
        All::Nonzero(n) => format!("AllNonzero {:?} floor {} bound {:?}", n.side(), n.floor(), n.bound()),
    }));
    assert!(matches!(got, Ok(All::Zero(_))), "FORGED AllZero over a face that crosses the plane");
    let half = |_: Point3<f64>| (0.5, 0.0);
    let got = claim::all(
        &face,
        &against,
        Some(Tilt { at: DatumAt::Fixed(p(1e6, 0.0, 0.0)), read: &half }),
        NAMES,
        band(),
    );
    let Ok(All::Nonzero(n)) = got else { panic!("{got:?}") };
    eprintln!("P1 read = (0.5, 0): AllNonzero {:?} floor {} bound {:?}", n.side(), n.floor(), n.bound());
    // and the forged claim converts at a known point that stands on the other side
    let k = *face.known().iter().find(|k| k.point().z == -1.0).unwrap();
    let at = n.at(k).unwrap();
    eprintln!("P1 at {:?}: SomeNonzero side {:?} floor {}", k.point(), at.side(), at.floor());
    assert_eq!(at.side(), Some(NonzeroSign::Positive));
}

/// P2. The row's "first-order tilt" on a curved carrier: a plane face
/// tangent to a cylinder along a ruling, datum and sine read at the
/// tangent point (both zero). Points of the face stand 0.118 off.
#[test]
fn p2_a_first_order_tilt_misses_a_curved_carrier() {
    let face = polygon(&[
        p(1.0, -0.5, -5.0),
        p(1.0, 0.5, -5.0),
        p(1.0, 0.5, 5.0),
        p(1.0, -0.5, 5.0),
    ]);
    let wall = cylinder_z(1.0);
    let against = Against::Surface(wall);
    eprintln!("P2 no tilt: {:?}", claim::all(&face, &against, None, NAMES, band()).map(|_| "claim"));
    // the tangent-plane read at the site: stand-off of the site, sine
    // between the face's normal (x) and the wall's normal at the site.
    let read = |site: Point3<f64>| {
        let rho = (site.x * site.x + site.y * site.y).sqrt();
        let n = Vec3::new(site.x / rho, site.y / rho, 0.0);
        (rho - 1.0, n.cross(Vec3::new(1.0, 0.0, 0.0)).norm())
    };
    let got = claim::all(&face, &against, Some(Tilt { at: DatumAt::Middle, read: &read }), NAMES, band());
    let far_corner = ((1.0f64 + 0.25).sqrt()) - 1.0;
    match &got {
        Ok(All::Zero(z)) => eprintln!("P2 AllZero bound {:?}; the corner stands {far_corner} off", z.bound()),
        other => eprintln!("P2 {other:?}"),
    }
    assert!(matches!(got, Ok(All::Zero(_))));
}

/// P3. An honest tilt (a true Lipschitz rate over the cover), and a
/// part that is no part of the face passes `over`: the tilt bound holds
/// on the cover, `over` checks only the ball about the site.
#[test]
fn p3_over_passes_a_part_off_the_cover_through_the_tilt_bound() {
    // a strip in the plane x = 5, 0.06 wide, 100 long along the axis
    let face = polygon(&[
        p(5.0, -0.03, 0.0),
        p(5.0, 0.03, 0.0),
        p(5.0, 0.03, 100.0),
        p(5.0, -0.03, 100.0),
    ]);
    let wall = cylinder_z(1.0);
    let against = Against::Surface(wall);
    // stand-off on the strip is sqrt(25 + y^2) - 1; |d/dy| <= 0.03/5.
    let read = |site: Point3<f64>| (((site.x * site.x + site.y * site.y).sqrt()) - 1.0, 0.006);
    let got = claim::all(&face, &against, Some(Tilt { at: DatumAt::Middle, read: &read }), NAMES, band());
    let Ok(All::Nonzero(apart)) = got else { panic!("{got:?}") };
    eprintln!("P3 claim: AllNonzero {:?} floor {} bound {:?}", apart.side(), apart.floor(), apart.bound());
    // a segment from the strip's middle straight in through the wall to 0.5 from the axis
    let (c, span) = line(p(5.0, 0.0, 50.0), p(0.5, 0.0, 50.0));
    let part = Arc::new(Reach::of_span(&c, span).unwrap());
    let over = apart.over(&part);
    eprintln!("P3 over(segment through the wall): {}", over.is_some());
    let over = over.expect("FALSE: passes");
    let inside = *part.known().iter().find(|k| k.point().x < 0.6).unwrap();
    let at = over.at(inside).unwrap();
    eprintln!(
        "P3 at {:?} (true stand-off {}): SomeNonzero side {:?} floor {}",
        inside.point(),
        inside.point().x - 1.0,
        at.side(),
        at.floor()
    );
    // the honest read of that point, at the Some door:
    let honest = claim::some(&part, inside, &against, SOME, band()).unwrap();
    eprintln!("P3 the Some door at the same point: side {:?} floor {}", honest.side(), honest.floor());
    assert_ne!(honest.side(), at.side());
}

/// P4. Any point is a known point: the constructors take a caller's
/// numbers (a vertex list; a carrier and a span).
#[test]
fn p4_any_point_is_known() {
    let q = p(7.0, 8.0, 9.0);
    let by_vertex = Reach::of_face_region(Cover::points(vec![p(0.0, 0.0, 0.0)]).unwrap(), &[q], &[]);
    let k: KnownPoint<f64> = by_vertex.known()[0];
    let by_span = Reach::of_span(&Curve3::line(q, UnitVec3::chord(Vec3::new(1.0, 0.0, 0.0)).0), (0.0, 0.0)).unwrap();
    eprintln!("P4 of_face_region: {:?}; of_span over (0,0): {:?}", k.point(), by_span.known().iter().map(|k| k.point()).collect::<Vec<_>>());
    let against = Against::Surface(plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0)));
    let some = claim::some(&by_vertex, k, &against, SOME, band()).unwrap();
    eprintln!("P4 SomeNonzero at a point no geometry holds: side {:?} floor {}", some.side(), some.floor());
    // and a real face's reach lists it if its caller says so
    let face = Reach::of_face_region(
        Cover::points(vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0)]).unwrap().convex(),
        &[p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), q],
        &[],
    );
    assert!(some.over(&face));
}

/// P5. Containment at the rounding band is not monotone: a part
/// strictly inside by 2.4e-15 is refused, parts inside by 1e-15, on the
/// boundary, and OUTSIDE by 1e-15 pass.
#[test]
fn p5_containment_is_not_monotone_at_the_rounding_band() {
    let face = polygon(&[p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(1.0, 1.0, 0.5), p(0.0, 1.0, 0.5)]);
    let against = Against::Surface(plane(p(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0)));
    let Ok(All::Nonzero(apart)) = claim::all(&face, &against, None, NAMES, band()) else { panic!() };
    for dz in [-3e-15, -1e-15, 0.0, 1e-15, 2.5e-15, 3.0e-15, 5e-15, 1e-3] {
        let part = polygon(&[p(0.0, 0.0, dz), p(1.0, 0.0, dz), p(1.0, 0.5, 0.25), p(0.0, 0.5, 0.25)]);
        eprintln!("P5 part's low edge at z = {dz:e} (inside when >= 0): over = {}", apart.over(&part).is_some());
    }
}

/// P6. Two bounds that contradict each other (an empty meet) are
/// decided, on the interval read backwards.
#[test]
fn p6_an_empty_meet_is_decided() {
    let face = polygon(&[p(0.0, 0.0, 1.0), p(1.0, 0.0, 1.0), p(1.0, 1.0, 1.0), p(0.0, 1.0, 1.0)]);
    let against = Against::Surface(plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0)));
    let five = |_: Point3<f64>| (5.0, 0.0);
    let got = claim::all(&face, &against, Some(Tilt { at: DatumAt::Middle, read: &five }), NAMES, band());
    match got {
        Ok(All::Nonzero(n)) => eprintln!("P6 range [1, 1], tilt [5, 5]: AllNonzero floor {} bound {:?}", n.floor(), n.bound()),
        other => eprintln!("P6 {other:?}"),
    }
}

/// P7. A line held with a normal along the line; and the line form
/// beside the plane it is.
#[test]
fn p7_the_line_form() {
    let face = polygon(&[p(0.0, 0.0, 3.0), p(1.0, 0.0, 3.0), p(1.0, 1.0, 7.0), p(0.0, 1.0, 7.0)]);
    let z = UnitVec3::chord(Vec3::new(0.0, 0.0, 1.0)).0;
    let x = UnitVec3::chord(Vec3::new(1.0, 0.0, 0.0)).0;
    let along = Against::Line { line: geom::Line { origin: Point3::origin(), dir: z }, normal: z };
    eprintln!("P7 normal along the line: {:?}", claim::all(&face, &along, None, NAMES, band()).map(|_| "claim"));
    // line along x through (0, -2, 0), normal z: across = z × x = y. The
    // face stands 2..3 across; a point's z does not enter.
    let held = Against::Line { line: geom::Line { origin: p(0.0, -2.0, 0.0), dir: x }, normal: z };
    let as_plane = Against::Surface(plane(p(0.0, -2.0, 0.0), Vec3::new(0.0, 1.0, 0.0)));
    for a in [&held, &as_plane] {
        match claim::all(&face, a, None, NAMES, band()) {
            Ok(All::Nonzero(n)) => eprintln!("P7 {:?} floor {} (the face's distance from the LINE is at least {})", n.side(), n.floor(), (4.0f64 + 9.0).sqrt()),
            other => eprintln!("P7 {other:?}"),
        }
    }
}

/// P8. `of_closed_face` on carriers that have no boundaryless face.
#[test]
fn p8_of_closed_face() {
    let cone = Surface::Cone {
        frame: frame(p(1.0, 2.0, 3.0), Vec3::new(0.0, 0.0, 1.0)),
        half_angle: geom::HalfAngle::fixture(0.5),
    };
    let any = Cover::points(vec![p(50.0, 50.0, 50.0)]).unwrap();
    for (s, name) in [(cone, "cone"), (plane(p(1.0, 1.0, 1.0), Vec3::new(0.0, 0.0, 1.0)), "plane"), (cylinder_z(2.0), "cylinder")] {
        let r = Reach::of_closed_face(any.clone(), &s);
        eprintln!("P8 {name}: known {:?}", r.known().iter().map(|k| k.point()).collect::<Vec<_>>());
    }
}

/// P9. A point of another reach with the same coordinates is the
/// claim's (by coordinates, as the module says "lists").
#[test]
fn p9_same_coordinates() {
    let face = polygon(&[p(0.0, 0.0, 1.0), p(1.0, 0.0, 1.0), p(1.0, 1.0, 1.0), p(0.0, 1.0, 1.0)]);
    let other = polygon(&[p(0.0, 0.0, 1.0), p(0.0, -1.0, 9.0), p(-1.0, 0.0, 9.0)]);
    let against = Against::Surface(plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0)));
    let Ok(All::Nonzero(apart)) = claim::all(&face, &against, None, NAMES, band()) else { panic!() };
    let shared = *other.known().iter().find(|k| (k.point() - p(0.0, 0.0, 1.0)).norm() == 0.0).unwrap();
    eprintln!("P9 another reach's point at a shared vertex: {}", apart.at(shared).is_some());
}

/// P10. Which margin an `AllNonzero` holds: the far row's, not the
/// floor's. P11. The band is the caller's and the claim does not hold it.
#[test]
fn p10_the_margin_held_and_p11_the_band() {
    let face = polygon(&[p(0.0, 0.0, 1.0), p(1.0, 0.0, 1.0), p(1.0, 1.0, 3.0), p(0.0, 1.0, 3.0)]);
    let against = Against::Surface(plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0)));
    let Ok(All::Nonzero(apart)) = claim::all(&face, &against, None, NAMES, band()) else { panic!() };
    eprintln!("P10 stand-offs 1..3: floor {} margin {:?}", apart.floor(), apart.margin());
    let got = claim::all(&face, &against, None, NAMES, Band::rounding());
    eprintln!("P11 at Band::rounding(): {}", matches!(got, Ok(All::Nonzero(_))));
    let near = polygon(&[p(0.0, 0.0, 1e-14), p(1.0, 0.0, 1e-14), p(1.0, 1.0, 2e-14), p(0.0, 1.0, 2e-14)]);
    match claim::all(&near, &against, None, NAMES, Band::rounding()) {
        Ok(All::Nonzero(n)) => eprintln!("P11 a face 1e-14 off, at Band::rounding(): AllNonzero floor {:e}", n.floor()),
        other => eprintln!("P11 {other:?}"),
    }
}
