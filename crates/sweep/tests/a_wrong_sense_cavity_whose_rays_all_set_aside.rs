//! Probe: a wrong-sense cavity whose every aimed ray is set aside.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{loft_prism, revolved_about_y};
use topo::BooleanResult;

fn rev(verts: &[(f64, f64, f64)], tol: Tol) -> topo::Body<f64> {
    revolved_about_y(
        verts.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect(),
        Revolution::Full,
        tol,
    )
}

fn volume(b: &topo::Body<f64>, tol: Tol) -> String {
    match topo::test_support::volume_role_reading(b, tol) {
        Ok(v) => format!("{v:?}"),
        Err(e) => format!("refused {e:?}"),
    }
}

fn short(s: &str) -> &str {
    &s[..s.len().min(260)]
}

#[test]
#[ignore = "probe: run by hand"]
fn probe_cavities() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the run's band");
    let fixtures: Vec<(&str, topo::Body<f64>)> = vec![
        ("rod", rev(&[(0.0, -1.0, 0.0), (1.0, -1.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0)], tol)),
        ("frustum", rev(&[(0.0, -1.0, 0.0), (1.0, -1.0, 0.0), (0.5, 1.0, 0.0), (0.0, 1.0, 0.0)], tol)),
        ("cone", rev(&[(0.0, -1.0, 0.0), (1.0, -1.0, 0.0), (0.0, 1.0, 0.0)], tol)),
        ("ball", rev(&[(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)], tol)),
        ("torus", rev(&[(0.5, 0.0, 1.0), (1.5, 0.0, 1.0)], tol)),
        ("prism", loft_prism(tol)),
    ];
    for (name, sub) in fixtures {
        let sub = topo::test_support::finished(name, sub, tol);
        let b = topo::test_support::brick_with_fresh_keys::<f64>(
            (-3.0, 3.0),
            (-3.0, 3.0),
            (-3.0, 4.0),
            tol,
        );
        let b = topo::test_support::finished("the brick", b, tol);
        let r = topo::subtract(&b, &sub, tol);
        let Ok(BooleanResult::Body(cavity)) = r else {
            println!("WSC {name}: subtract {r:?}");
            continue;
        };
        let cavity: topo::Body<f64> = (*cavity.body).clone();
        println!("WSC {name}: right volume {}", volume(&cavity, tol));
        let inner = cavity
            .shells()
            .map(|(_, s)| s.faces.clone())
            .find(|fs| {
                fs.iter().any(|&k| {
                    cavity
                        .face_surface(k)
                        .is_ok_and(|s| s.kind() != geom::SurfaceKind::Plane)
                })
            })
            .expect("a cavity shell");
        for (i, &k) in inner.iter().enumerate() {
            println!(
                "WSC {name}: cavity face #{i} {k:?} {:?} sense {}",
                cavity.face_surface(k).map(|s| s.kind()),
                cavity.face(k).unwrap().sense().same_sense()
            );
        }
        for l in topo::test_support::each_aim(&cavity, band) {
            println!("WSC {name} right: aim {}", short(&l));
        }
        let curved: Vec<_> = inner
            .iter()
            .copied()
            .filter(|&k| {
                cavity
                    .face_surface(k)
                    .is_ok_and(|s| s.kind() != geom::SurfaceKind::Plane)
            })
            .collect();
        let mut picks: Vec<(String, Vec<topo::FaceKey>)> =
            curved.iter().map(|&k| (format!("{k:?}"), vec![k])).collect();
        if curved.len() > 1 {
            picks.push(("every curved".into(), curved.clone()));
        }
        for (pn, ks) in picks {
            let mut wrong = cavity.clone();
            for &k in &ks {
                wrong = wrong.flipped_face_sense_for_tests(k, tol).unwrap();
            }
            for l in topo::test_support::shell_aims(&wrong, band) {
                println!("WSC {name} / {pn}: shell {}", short(&l));
            }
            println!("WSC {name} / {pn}: volume {}", volume(&wrong, tol));
            let got = topo::finish(topo::Built::of(wrong), tol);
            println!("WSC {name} / {pn}: finish: {:?}", got.as_ref().map(|_| "ACCEPTED"));
        }
    }
}

fn lemon_up(c: [f64; 3], tol: Tol, band: Band) -> topo::Body<f64> {
    let l = rev(&[(0.0, -1.0, 0.5), (0.0, 1.0, 0.0)], tol);
    let axis = geom_core::UnitVec3::new(geom_core::Vec3::new(1.0, 0.0, 0.0), "x", band).unwrap();
    let m = geom_core::RigidMotion::rotation_then_translation(
        axis,
        core::f64::consts::FRAC_PI_2,
        geom_core::Vec3::new(c[0], c[1], c[2]),
    )
    .unwrap();
    topo::transform_rigid(&l, &m).unwrap()
}

fn inner_faces(b: &topo::Body<f64>) -> Vec<topo::FaceKey> {
    b.shells()
        .map(|(_, s)| s.faces.clone())
        .find(|fs| {
            fs.iter()
                .any(|&k| b.face_surface(k).is_ok_and(|s| s.kind() != geom::SurfaceKind::Plane))
        })
        .expect("a cavity shell")
}

fn flip_report(name: &str, cavity: &topo::Body<f64>, tol: Tol, band: Band) {
    println!("WSC {name}: right volume {}", volume(cavity, tol));
    println!("WSC {name}: shells {}", cavity.shells().count());
    let inner = inner_faces(cavity);
    for &k in &inner {
        println!(
            "WSC {name}: cavity face {k:?} {:?} sense {}",
            cavity.face_surface(k).map(|s| s.kind()),
            cavity.face(k).unwrap().sense().same_sense()
        );
    }
    for l in topo::test_support::shell_aims(cavity, band) {
        println!("WSC {name} right: shell {}", short(&l));
    }
    let nurbs: Vec<_> = inner
        .iter()
        .copied()
        .filter(|&k| cavity.face_surface(k).is_ok_and(|s| s.kind() == geom::SurfaceKind::Nurbs))
        .collect();
    let mut picks: Vec<(String, Vec<topo::FaceKey>)> =
        nurbs.iter().map(|&k| (format!("{k:?}"), vec![k])).collect();
    picks.push(("every nurbs".into(), nurbs.clone()));
    for (pn, ks) in picks {
        let mut wrong = cavity.clone();
        for &k in &ks {
            wrong = wrong.flipped_face_sense_for_tests(k, tol).unwrap();
        }
        for l in topo::test_support::shell_aims(&wrong, band) {
            println!("WSC {name} / {pn}: shell {}", short(&l));
        }
        println!("WSC {name} / {pn}: volume {}", volume(&wrong, tol));
        let got = topo::finish(topo::Built::of(wrong), tol);
        println!("WSC {name} / {pn}: finish: {:?}", got.as_ref().map(|_| "ACCEPTED"));
    }
}

#[test]
#[ignore = "probe: run by hand"]
fn probe_prism_and_lemon() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the run's band");
    let fin = |w: &str, b| topo::test_support::finished(w, b, tol);
    let prism = fin("prism", loft_prism(tol));
    let brick = fin(
        "brick",
        topo::test_support::brick_with_fresh_keys::<f64>((-3.0, 3.0), (-3.0, 3.0), (-1.0, 4.0), tol),
    );
    let lemon = fin("lemon", lemon_up([0.0, 0.0, 2.5], tol, band));
    match topo::union(&prism, &lemon, tol) {
        Ok(BooleanResult::Body(u)) => {
            println!("WSC union builds");
            match topo::subtract(&brick, &u.body, tol) {
                Ok(BooleanResult::Body(c)) => flip_report("union route", &c.body, tol, band),
                r => println!("WSC union route: subtract {r:?}"),
            }
        }
        r => println!("WSC union: {r:?}"),
    }
    match topo::subtract(&brick, &prism, tol) {
        Ok(BooleanResult::Body(c)) => match topo::subtract(&c.body, &lemon, tol) {
            Ok(BooleanResult::Body(c2)) => flip_report("two cuts", &c2.body, tol, band),
            r => println!("WSC two cuts: second {r:?}"),
        },
        r => println!("WSC two cuts: first {r:?}"),
    }
}
