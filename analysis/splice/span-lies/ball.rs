#![allow(warnings)]
use geom_core::{Affine3, Band, Mat3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, BooleanResult};
#[test]
fn ball() {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    let v2 = |v: &[(f64, f64, f64)]| {
        v.iter()
            .map(|&(x, y, b)| (Point2::new(x, y), b))
            .collect::<Vec<_>>()
    };
    // ball |p|=1 ; ring torus R 2 r 1 about y
    let q = (core::f64::consts::PI / 8.0).tan();
    let ball = finished(
        "ball",
        revolved_about_y(
            v2(&[(0.0, -1.0, q), (1.0, 0.0, q), (0.0, 1.0, 0.0)]),
            Revolution::Full,
            tol,
        ),
        tol,
    );
    let tor = finished(
        "torus",
        revolved_about_y(
            v2(&[(1.0, 0.0, q), (2.0, -1.0, q), (3.0, 0.0, q), (2.0, 1.0, q)]),
            Revolution::Full,
            tol,
        ),
        tol,
    );
    let mut g = 0x9E3779B97F4A7C15u64;
    let mut f = || {
        g = g
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((g >> 11) as f64) / ((1u64 << 53) as f64)
    };
    for _ in 0..5 {
        f();
    }
    let n: usize = std::env::var("N").unwrap().parse().unwrap();
    let (ka, kb): (usize, usize) = (std::env::var("KA").unwrap().parse().unwrap(), 4);
    for _ in 0..ka * 1000 {
        f();
    }
    for i in 0..n {
        let (wn, w) = if std::env::var("SURF").is_ok() {
            ("torus", &tor)
        } else {
            ("ball", &ball)
        };
        let lat = (f() - 0.5) * 1.6;
        let far = (8.0 * zero).sqrt();
        let az = if f() < 0.3 {
            f() * 3.0
        } else {
            -far * f() * 1.5 * if f() < 0.5 { 1.0 } else { -1.0 }
        };
        let surf = |lat: f64, az: f64| {
            if wn == "ball" {
                let n = Vec3::new(lat.cos() * az.cos(), lat.sin(), lat.cos() * az.sin());
                (Point3::origin() + n, n)
            } else {
                let n = Vec3::new(lat.cos() * az.cos(), lat.sin(), lat.cos() * az.sin());
                (Point3::new(2.0 * az.cos(), 0.0, 2.0 * az.sin()) + n, n)
            }
        };
        let (p0, nrm) = surf(lat, az);
        let t1 = Vec3::unit_y().cross(nrm).normalize();
        let t2 = nrm.cross(t1);
        let th = if f() < 0.5 {
            (f() - 0.5) * 0.6 + if az < 0.0 { std::f64::consts::PI } else { 0.0 }
        } else {
            f() * 6.28
        };
        let slope = if f() < 0.4 {
            0.0
        } else {
            (10f64).powf(-5.0 + 4.0 * f()) * if f() < 0.5 { 1.0 } else { -1.0 }
        };
        let p = p0 + nrm * ((f() * 1.9 - 0.95) * zero);
        let d = ((t1 * th.cos() + t2 * th.sin()) - nrm * slope).normalize();
        let ln = if f() < 0.4 {
            far * f()
        } else {
            0.02 + 0.2 * f()
        };
        let q = p + d * ln;
        let ext = 0.0;
        let turn = f() * 2.0;
        let frac = 0;
        if let Ok(o) = std::env::var("ONLY") {
            if o != i.to_string() {
                continue;
            }
        }
        let y = d.cross(nrm).normalize();
        let x = y.cross(d);
        let t = core::f64::consts::PI * turn;
        let u = x * t.cos() + y * t.sin();
        let v = d.cross(u);
        let sq = v2(&[
            (0.0, 0.0, 0.0),
            (0.2, 0.0, 0.0),
            (0.2, 0.2, 0.0),
            (0.0, 0.2, 0.0),
        ]);
        let st = Affine3 {
            linear: Mat3::from_cols(u, v, d),
            translation: p - Point3::origin(),
        };
        let Ok(b) = topo::transform_rigid(
            &prism_at(sq, 0.0, (q - p).norm(), tol),
            &geom_core::test_support::rigid(&st, tol),
        ) else {
            continue;
        };
        let Ok(b) = topo::finish(topo::Built::of(b), tol) else {
            continue;
        };
        let c = finished(
            "c",
            prism_at(
                v2(&[
                    (-0.3, -1.5, 0.0),
                    (0.2, -1.5, 0.0),
                    (0.2, 1.5, 0.0),
                    (-0.3, 1.5, 0.0),
                ]),
                -3.5,
                7.0,
                tol,
            ),
            tol,
        );
        let show = |r: Result<BooleanResult<f64>, topo::BooleanError>| match r {
            Ok(BooleanResult::Body(r)) => {
                let v = topo::mass_properties(&r.body, tol, topo::test_support::resolution(1e-6))
                    .ok()
                    .and_then(|m| m.met().ok().map(|m| m.volume));
                let t = match topo::validate_pseudomanifold(&r.body, r.contacts(), tol) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("{e:?}").chars().take(60).collect::<String>(),
                };
                (format!("V {v:.7?} tier {t}"), Some(r.body))
            }
            o => (format!("{o:?}").chars().take(170).collect::<String>(), None),
        };
        let id = format!("{wn} {i} az{az:.1e} sl{slope:.1e} ln{ln:.1e} tu{turn:.2}");
        let (s, r) = show(topo::subtract(w, &b, tol));
        println!("BL {id} W-B: {s}");
        if let Some(r) = r {
            println!("BL {id} W-B-C: {}", show(topo::subtract(&r, &c, tol)).0);
            println!("BL {id} W-B+C: {}", show(topo::union(&r, &c, tol)).0);
        }
        println!("BL {id} W+B: {}", show(topo::union(w, &b, tol)).0);
        println!("BL {id} W^B: {}", show(topo::intersect(w, &b, tol)).0);
        println!("BL {id} B-W: {}", show(topo::subtract(&b, w, tol)).0);
    }
}
