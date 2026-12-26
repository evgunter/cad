//! Review probe: a wedge notch cut in a zone of a ball, the ball stretched
//! to a spheroid, and the notch then moved past the zone's rim by a few
//! bands. The hole of the curved face is then partly or wholly off the face.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs)]
use core::f64::consts::FRAC_PI_2;
use geom_core::*;
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::{Revolution, RevolveAxis};
use topo::{Body, LeafBody as _};

fn tol() -> Tol { Tol::witness() }
fn p(x: f64, y: f64) -> Point2<f64> { Point2::new(x, y) }
fn rev(l: ProfileLoop<f64>, t: Revolution<f64>) -> Body<f64> {
    let vp = Profile::new(SketchPlane::xy(), vec![l]).validate(tol()).unwrap();
    sweep::revolve(&vp, RevolveAxis { origin: p(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, t, tol()).unwrap().body.into_body()
}
const LO: f64 = 0.0;
const TOP: f64 = 0.61;
const Y0: f64 = 0.13;
const Y1: f64 = 0.37;
fn finds(b: &Body<f64>) -> String {
    match catch_unwind(AssertUnwindSafe(|| topo::validate_geometric(b, tol()))) {
        Ok(Ok(())) => "PASSES".into(),
        Ok(Err(e)) => { let mut v: Vec<String> = e.iter().map(|e| format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_string()).collect(); v.sort(); v.dedup(); v.join("+") + &format!(" | {}", e.iter().map(|e| format!("{e:?}")).filter(|e| e.contains("Volume")).chain([e[0].to_string()]).next().unwrap()).chars().take(400).collect::<String>() }
        Err(_) => "PANIC".into(),
    }
}
fn notched() -> (Body<f64>, [f64; 2]) {
    let r = |y: f64| (1.0 - y * y).sqrt();
    let zone = rev(RawLoop::new([
        (p(0.0, LO), Segment::Line),
        (p(r(LO), LO), Segment::Arc(Arc2 { centre: p(0.0, 0.0), radius: 1.0, sweep: TOP.asin() - LO.asin() })),
        (p(r(TOP), TOP), Segment::Line),
        (p(0.0, TOP), Segment::Line),
    ]), Revolution::Full);
    let wedge = rev(RawLoop::new([(p(0.0, Y0), Segment::Line), (p(2.0, Y0), Segment::Line), (p(2.0, Y1), Segment::Line), (p(0.0, Y1), Segment::Line)]), Revolution::Partial(1.0));
    let m = RigidMotion::rotation_about_axis(Point3::origin(), UnitVec3::squared(Vec3::new(0.0, 1.0, 0.0)), 0.4).unwrap();
    let wedge = topo::transform_rigid(&wedge, &m).unwrap();
    let f = |b| topo::test_support::finished("operand", b, tol());
    let cut = topo::subtract(&f(zone), &f(wedge), tol()).unwrap();
    (Body::clone(&cut.body().unwrap().body), [0.4, 1.4])
}
fn moved(b: &Body<f64>, c: f64, to: [(f64, f64); 3], az: [f64; 2]) -> Result<Body<f64>, String> {
    let mut m = topo::test_support::stretched_along(b, (Point3::origin(), Vec3::unit_y()), c, tol());
    let mut table: Vec<(f64, f64)> = Vec::new();
    for (y, z) in to {
        if y == z { continue }
        let r = |y: f64| (1.0 - y * y).sqrt();
        table.push((c * y, c * z));
        table.push((r(y), r(z)));
        for az in [az[0], az[1]] {
            for g in [az.cos(), az.sin()] { table.push((r(y) * g, r(z) * g)); }
        }
        for k in -4..=4 {
            let k = f64::from(k) * FRAC_PI_2;
            table.push((y.asin() + k, z.asin() + k));
            table.push((k - y.asin(), k - z.asin()));
        }
    }
    topo::test_support::restate_geometry(&mut m, |_, x| {
        table.iter().find(|(a, _)| (x.abs() - a.abs()).abs() < 1e-11 * a.abs().max(1.0)).map_or(x, |&(a, b)| (b / a) * x)
    });
    topo::test_support::w5_redescribe(&mut m, tol())?;
    Ok(m)
}
#[test]
fn pocket() {
    std::panic::set_hook(Box::new(|i| println!("panic: {}", i.to_string().chars().take(300).collect::<String>())));
    let e = tol().eps();
    let (b, az) = notched();
    println!("notched sphere zone: {}; faces {}", finds(&b), b.faces().count());
    for c in [1.0, 1.0001, 10.0, 100.0, 0.1, 0.01] {
        let show = |what: &str, to: [(f64, f64); 3]| match catch_unwind(AssertUnwindSafe(|| moved(&b, c, to, az))) {
            Ok(Ok(m)) => println!("POCKET c={c} {what}: {}", finds(&m)),
            Ok(Err(e)) => println!("POCKET c={c} {what}: {e}"),
            Err(_) => println!("POCKET c={c} {what}: panic"),
        };
        let still = [(TOP, TOP), (Y0, Y0), (Y1, Y1)];
        show("sound, stretched only", still);
        // near the equator the height moves as the meridian does
        let t = if c < 1.0 { 0.9 } else { 0.31 };
        let base = if c < 1.0 { 0.4 } else { 0.07 };
        show("sound, moved", [(TOP, t), (Y0, base), (Y1, base + 0.2)]);
        // metres of the meridian to unit height
        let v = f64::asin(t);
        let per = v.cos() / v.sin().hypot(c * v.cos());
        for k in [5.0, 12.0, 30.0, 60.0, 90.0, 300.0, 900.0, 3000.0, 1e5] {
            show(&format!("sound, notch top {k} eps under the rim"), [(TOP, t), (Y0, base), (Y1, t - k * e * per)]);
            show(&format!("UNSOUND, notch top {k} eps past the rim"), [(TOP, t), (Y0, base), (Y1, t + k * e * per)]);
        }
        for (k, l) in [(15.0, 45.0), (15.0, 90.0), (200.0, 700.0)] {
            show(&format!("UNSOUND, slot {k}..{l} eps past the rim"), [(TOP, t), (Y0, t + k * e * per), (Y1, t + l * e * per)]);
        }
        show("UNSOUND, notch well past the rim", [(TOP, t), (Y0, t + 0.01), (Y1, t + 0.05)]);
    }
}

/// A cone's frustum whose small top is a face on a spheroid (or its sphere
/// twin) with the pole at its middle: a pole inside a face and no vertex.
#[test]
fn pole() {
    std::panic::set_hook(Box::new(|i| println!("panic: {}", i.to_string().chars().take(300).collect::<String>())));
    let e = tol().eps();
    for (a, c) in [(1.0, 1.0), (1.0, 0.5), (1.0, 0.1), (1.0, 0.05), (1.0, 0.02), (1.0, 0.01)] {
        for k in [12.0, 15.0, 20.0, 40.0, 60.0, 90.0, 200.0, 900.0, 2000.0] {
            let r = k * e;
            let top = 1.0 - r;
            let b = match catch_unwind(AssertUnwindSafe(|| rev(RawLoop::new([(p(0.0, 0.0), Segment::Line), (p(1.0, 0.0), Segment::Line), (p(r, top), Segment::Line), (p(0.0, top), Segment::Line)]), Revolution::Full))) { Ok(b) => b, Err(_) => { println!("POLE no frustum at {k}"); continue } };
            let (face, key) = b.faces().find_map(|(f, x)| match b.get_surface(x.surface) { Ok(geom::Surface::Plane { frame }) if (frame.origin().y - top).abs() < 1e-12 => Some((f, x.surface)), _ => None }).unwrap();
            let Ok(&geom::Surface::Plane { frame }) = b.get_surface(key) else { unreachable!() };
            let up = Vec3::new(0.0, 1.0, 0.0);
            let centre = Point3::new(0.0, top - c * (1.0 - (r / a).powi(2)).sqrt(), 0.0);
            let of = geom::Frame::new(centre, up, frame.u_ref());
            let on = if a == c { geom::Surface::Sphere { frame: of, radius: geom::Radius::fixture(a, tol()) } } else { geom::Surface::Spheroid { frame: of, radii: geom::SpheroidRadii::fixture(a, c, tol()) } };
            let mut m = b.with_surface_moved_for_tests(key, on).unwrap();
            let out = topo::validate_geometric(&b, tol()).is_ok();
            if frame.axis().dot(up) < 0.0 { m = m.flipped_face_sense_for_tests(face, tol()).unwrap(); }
            let made = topo::test_support::w5_redescribe(&mut m, tol());
            println!("POLE ({a},{c}) rim {k} eps about the pole: frustum sound {out}; {made:?}; {}", finds(&m));
        }
    }
}
