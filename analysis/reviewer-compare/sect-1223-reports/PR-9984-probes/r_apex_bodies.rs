#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::PI;
use geom::Surface;
use geom_core::{Affine3, Point2, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, ProfileLoop, RawLoop};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{AtRestBody, Body, BooleanResult};

fn raw(polygon: &[(f64, f64)]) -> Body<f64> {
    let loop_ = ProfileLoop::polygon(polygon.iter().map(|&(x, y)| Point2::new(x, y)));
    revolve(&Profile::new(SketchPlane::xy(), vec![loop_]).validate(Tol::witness()).unwrap(), RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, Revolution::Full, Tol::witness()).unwrap().body.into_body()
}
fn rest(polygon: &[(f64, f64)], at: Vec3<f64>) -> AtRestBody<f64> {
    let mut b = raw(polygon);
    b.merge_coplanar_faces(Tol::witness()).unwrap();
    let b = topo::finish(topo::Built::of(b), Tol::witness()).unwrap();
    topo::finish(topo::Built::of(topo::transform_rigid(&b, &geom_core::test_support::rigid(&Affine3::translation(at), Tol::witness())).unwrap()), Tol::witness()).unwrap()
}
fn vol(b: &AtRestBody<f64>) -> f64 {
    topo::test_support::pinned_volume("v", b, Tol::witness()).volume
}
fn show(what: &str, m: f64, a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    for (label, r) in [
        ("AuB", topo::union(a, b, Tol::witness())), ("BuA", topo::union(b, a, Tol::witness())),
        ("AnB", topo::intersect(a, b, Tol::witness())), ("BnA", topo::intersect(b, a, Tol::witness())),
        ("A-B", topo::subtract(a, b, Tol::witness())), ("B-A", topo::subtract(b, a, Tol::witness())),
    ] {
        let s = match r {
            Ok(BooleanResult::Body(bb)) => format!("vol/pi={:.9}", vol(&bb.body) / (PI * m * m * m)),
            Ok(o) => format!("{:.40}", format!("{o:?}")),
            Err(e) => format!("ERR {:.300}", format!("{e:?}")),
        };
        println!("BOOL {what} m={m:e} {label}: {s}");
    }
}
fn r_apex_booleans() {
    let z = Vec3::new(0.0, 0.0, 0.0);
    for m in [1e-3, 1.0, 1e2] {
        let s = |p: &[(f64, f64)]| p.iter().map(|&(x, y)| (x * m, y * m)).collect::<Vec<_>>();
        // apex at the origin, opening up, tan = 1/2 : r = y/2
        let frustum = s(&[(0.0, 0.4), (0.2, 0.4), (1.0, 2.0), (0.0, 2.0)]);
        let full = s(&[(0.0, 0.0), (1.0, 2.0), (0.0, 2.0)]);
        let pin = |r: f64, y0: f64, y1: f64| s(&[(0.0, y0), (r, y0), (r, y1), (0.0, y1)]);
        let far = Vec3::new(5.0 * m, -3.0 * m, 3.0 * m);
        for (at, w) in [(z, "home"), (far, "far")] {
            let f = rest(&frustum, at);
            show(&format!("{w} frustum/pin over station"), m, &f, &rest(&pin(0.5, 0.7, 1.3), at));
            show(&format!("{w} frustum/pin through both caps"), m, &f, &rest(&pin(0.5, -1.0, 3.0), at));
            show(&format!("{w} full/pin past apex"), m, &rest(&full, at), &rest(&pin(0.5, -2.0, 1.5), at));
            show(&format!("{w} frustum/pin inside, station off"), m, &f, &rest(&pin(0.5, 1.4, 1.8), at));
            show(&format!("{w} frustum/pin 0.4 zero off"), m, &f, &rest(&pin(0.5, 0.7, 1.3), at + Vec3::new(0.4 * Tol::witness().eps(), 0.0, 0.0)));
        }
    }
}
/// Region (the padded ball of the box overlap) ending `k` zeros short of the
/// mirror station.
fn r_apex_mirror_end() {
    let zero = Tol::witness().eps();
    // cone r = y*t, pin r=R; overlap box [-R,R]^2 x [y0,y1].
    // y0 = station - w, y1 solves (y0+y1)/2 - hypot(sqrt2 R, (y1-y0)/2) = -s + k
    let (t, r) = (2.0_f64, 0.5_f64);
    let s = r / t;
    let y0 = 0.2;
    // (c + s - k)^2 = 2R^2 + (y1-y0)^2/4, c=(y0+y1)/2 : solve by bisection
    for k in [0.0, 1.0, 5.0, 11.5, 13.0, 16.0, 21.0, 23.0, 40.0] {
        let g = |y1: f64| (y0 + y1) / 2.0 - (2.0 * r * r + (y1 - y0) * (y1 - y0) / 4.0).sqrt() + s - k * zero;
        let (mut lo, mut hi) = (y0, 50.0);
        if g(lo) * g(hi) > 0.0 { println!("MIRROR no root {} {}", g(lo), g(hi)); continue; }
        for _ in 0..200 { let m = 0.5 * (lo + hi); if g(m) > 0.0 { hi = m } else { lo = m } }
        let y1 = hi;
        let cone = rest(&[(0.0, 0.1), (0.1 * t, 0.1), (3.0 * t, 3.0), (0.0, 3.0)], Vec3::new(0.0, 0.0, 0.0));
        let pin = rest(&[(0.0, y0), (r, y0), (r, y1), (0.0, y1)], Vec3::new(0.0, 0.0, 0.0));
        show(&format!("MIRROR k={k} y1={y1:.6}"), 1.0, &cone, &pin);
    }
}
fn cyl_face(b: &Body<f64>, r: f64) -> topo::FaceKey {
    b.faces().find(|(k, _)| matches!(b.face_surface(*k), Ok(Surface::Cylinder { radius, .. }) if (radius.get() - r).abs() < 1e-9 * r)).unwrap().0
}
fn cone_face(b: &Body<f64>) -> topo::FaceKey {
    b.faces().find(|(k, _)| matches!(b.face_surface(*k), Ok(Surface::Cone { .. }))).unwrap().0
}
fn r_apex_offsets() {
    for m in [1e-3, 1.0, 1e2] {
        for (what, tan) in [("tan .1", 0.1), ("tan .5", 0.5), ("tan 1", 1.0), ("tan 2", 2.0)] {
            // cone from r=.3 to r=.6 below a cylinder of .6
            let h = 0.3 / tan;
            let poly: Vec<(f64, f64)> = [(0.2, 0.0), (0.3, 0.0), (0.6, h), (0.6, h + 2.0), (0.2, h + 2.0)].iter().map(|&(x, y)| (x * m, y * m)).collect();
            for d in [-0.2, -0.1, -0.05, -0.01, 0.01, 0.05, 0.1, 0.2] {
                for face in ["cyl", "cone"] {
                    let mut b = raw(&poly);
                    let f = if face == "cyl" { cyl_face(&b, 0.6 * m) } else { cone_face(&b) };
                    let r = topo::replace_face_offset(&mut b, f, d * m, Tol::witness());
                    let s = match r {
                        Ok(_) => format!("ok vol={:.9}", topo::finish(topo::Built::of(b), Tol::witness()).map(|b| vol(&b) / (m * m * m)).unwrap_or(-1.0)),
                        Err(e) => format!("ERR {:.90} | {:.200}", format!("{e:?}"), e.render(geom_brep::recourse::Reading::Build).to_string()),
                    };
                    println!("OFFS m={m:e} {what} {face} d={d}: {s}");
                }
            }
        }
    }
}

fn r_apex_nappe() {
    for tan in [0.5_f64, 0.7, 1.0, 1.5] {
        let h = 0.3 / tan;
        for f in [0.5, 0.9, 1.0, 1.05, 1.1, 1.15, 1.2, 1.25, 1.3, 1.35, 1.4] {
            let d = -0.3 * f;
            let mut b = raw(&[(0.2, 0.0), (0.3, 0.0), (0.3, 1.0), (0.6, 1.0 + h), (0.6, 4.0), (0.2, 4.0)]);
            let k = cone_face(&b);
            let r = topo::replace_face_offset(&mut b, k, d, Tol::witness());
            let al = tan.atan();
            let y = 1.0 - d / al.sin();
            // Pappus of the true moved meridian.
            let p = [(0.2, 0.0), (0.3, 0.0), (0.3, y), (0.6, y + h), (0.6, 4.0), (0.2, 4.0)];
            let mut t = 0.0;
            for i in 0..6 { let (a, c) = (p[i], p[(i + 1) % 6]); t += (a.0 * c.1 - c.0 * a.1) * (a.0 + c.0); }
            let want = (PI * t / 3.0).abs();
            let s = match r {
                Ok(_) => {
                    let mut c = vec![];
                    for (_, e) in b.edges() { if let Some(g) = b.get_curve_geom(e.curve).and_then(topo::CurveGeom::certified) { if let geom::Curve3::Circle(q) = g.carrier() { c.push(format!("{:.3}@{:.4}", q.radius(), q.frame().origin().y)); } } }
                    c.sort(); c.dedup();
                    let fin = topo::finish(topo::Built::of(b), Tol::witness());
                    match fin { Ok(b) => format!("ok vol={:.9} circles {c:?}", vol(&b)), Err(e) => format!("MOVED, at rest refused {:.150} circles {c:?}", format!("{e:?}")) }
                }
                Err(e) => format!("ERR {:.150}", format!("{e:?}")),
            };
            println!("NAPPE tan={tan} d={d:.4} want {want:.9} rim y={y:.4}: {s}");
        }
    }
}
fn r_apex_kinds() {
    for tan in [0.1_f64, 0.3, 0.7, 1.0, 1.5, 3.0, 8.0] {
        for (r0, r1) in [(0.3, 0.6), (0.3, 3.0), (1.0, 1.1)] {
            let h = (r1 - r0) / tan;
            for which in 0..3 {
                for i in 0..60 {
                    let u = i as f64 / 59.0;
                    let d = match which { 0 => -r0 * 1.5 * u, 1 => (r1 - r0) * (2.0 * u - 1.0) * 0.99, _ => 4.0 * u * r0 };
                    let mut b = raw(&[(0.2, 0.0), (r0, 0.0), (r0, 40.0), (r1, 40.0 + h), (r1, 90.0), (0.2, 90.0)]);
                    let k = if which == 1 { cyl_face(&b, r1) } else { cone_face(&b) };
                    let r = topo::replace_face_offset(&mut b, k, d, Tol::witness());
                    let s = match r { Ok(_) => "ok".into(), Err(e) => format!("{e:?}").split(|c: char| c == ' ' || c == '{').next().unwrap().to_string() };
                    println!("KIND {tan} {r0} {r1} {which} {i} {s}");
                }
            }
        }
    }
}
fn main() { r_apex_kinds(); r_apex_nappe(); r_apex_offsets(); r_apex_booleans(); r_apex_mirror_end(); }
