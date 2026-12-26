//! Review probes, PR 11397: large bodies, turned, near the box, by volume.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
use core::f64::consts::PI;
use geom_core::{Point2, Tol, Vec3};
use sweep::test_support::*;
use topo::{AtRestBody, Body, BooleanResult};

type B = Body<f64>;
fn mv(b: B, on: usize, tol: Tol) -> Option<B> {
    let m = match on {
        0 => return Some(b),
        1 => turn_about([0.; 3], [1., 2., 3.].map(|x: f64| x / 14f64.sqrt()), 0.7),
        _ => turn_about(
            [1., -2., 0.5],
            [2., -1., 5.].map(|x: f64| x / 30f64.sqrt()),
            2.1,
        ),
    };
    topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol))
        .map_err(|e| println!("MOVE {e:?}"))
        .ok()
}
fn fin(n: &str, b: Option<B>, tol: Tol) -> Option<AtRestBody<f64>> {
    let b = b?;
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| finished(n, b, tol)))
        .map_err(|_| println!("FINISH-REFUSED {n}"))
        .ok()
}
fn build(n: &str, f: impl Fn() -> B) -> Option<B> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .map_err(|_| println!("MAKE-REFUSED {n}"))
        .ok()
}
/// Volumes of a, b, a∩b by closed form; each op in both orders.
fn ops(n: &str, fa: impl Fn() -> B, fb: impl Fn() -> B, (va, vb, vi): (f64, f64, f64), slack: f64) {
    let tol = Tol::witness();
    for on in 0..3 {
        let tag = format!("{n} turn{on}");
        let (Some(a), Some(b)) = (
            fin(&tag, build(&tag, &fa).and_then(|b| mv(b, on, tol)), tol),
            fin(&tag, build(&tag, &fb).and_then(|b| mv(b, on, tol)), tol),
        ) else {
            continue;
        };
        for (op, want) in [
            ("a∪b", va + vb - vi),
            ("b∪a", va + vb - vi),
            ("a∖b", va - vi),
            ("b∖a", vb - vi),
            ("a∩b", vi),
        ] {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
                "a∪b" => topo::union(&a, &b, tol),
                "b∪a" => topo::union(&b, &a, tol),
                "a∖b" => topo::subtract(&a, &b, tol),
                "b∖a" => topo::subtract(&b, &a, tol),
                _ => topo::intersect(&a, &b, tol),
            }));
            let s = match got {
                Err(_) => "PANIC".to_string(),
                Ok(Ok(BooleanResult::Body(o))) => {
                    let v = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        topo::test_support::volume_at("v", &o.body, tol, 1e-6).volume
                    }));
                    let census = topo::validate_pseudomanifold(&o.body, o.contacts(), tol).is_ok();
                    match v {
                        Ok(v) => {
                            let rel = (v - want) / va.max(vb);
                            format!(
                                "{} rel {rel:.1e} faces {} solids {} census {census}",
                                if rel.abs() <= 1e-9 + slack / va.max(vb) {
                                    "OK"
                                } else {
                                    "BADVOL"
                                },
                                o.body.faces().count(),
                                o.body.solids().count()
                            )
                        }
                        Err(_) => "NOVOL".into(),
                    }
                }
                Ok(Ok(r)) => {
                    format!(
                        "{}EMPTY",
                        if want.abs() > 1e-6 * va { "BAD" } else { "OK " }
                    ) + &format!("{r:?}").chars().take(0).collect::<String>()
                }
                Ok(Err(e)) => format!(
                    "REFUSED {}",
                    format!("{e:?}").chars().take(110).collect::<String>()
                ),
            };
            println!("BODY {tag} {op}: {s}");
            assert!(
                want.is_nan() || !(s.starts_with("BAD") || s.starts_with("PANIC")),
                "{tag} {op}: {s}"
            );
        }
    }
}
fn t() -> Tol {
    Tol::witness()
}

#[test]
fn flat() {
    std::panic::set_hook(Box::new(|_| {}));
    let e = t().eps();
    let bx = |x, y, z| move || brick::<f64>(x, y, z, t());
    // flush at both caps, one cap, none; along a diagonal
    ops(
        "boxes flush2",
        bx((-800., 0.), (-400., 400.), (-350., 350.)),
        bx((0., 800.), (-300., 380.), (-350., 350.)),
        (800. * 800. * 700., 800. * 680. * 700., 0.),
        0.,
    );
    ops(
        "boxes flush1",
        bx((-800., 0.), (-400., 400.), (-350., 350.)),
        bx((0., 800.), (-300., 380.), (-100., 350.)),
        (800. * 800. * 700., 800. * 680. * 450., 0.),
        0.,
    );
    ops(
        "boxes overlap flush",
        bx((-800., 100.), (-400., 400.), (-350., 350.)),
        bx((-100., 800.), (-300., 400.), (-100., 350.)),
        (900. * 800. * 700., 900. * 700. * 450., 200. * 700. * 450.),
        0.,
    );
    for (n, d) in [
        ("+0.5e", 0.5f64),
        ("+3e", 3.),
        ("+30e", 30.),
        ("-30e", -30.),
        ("+1e4e", 1e4),
    ] {
        ops(
            &format!("boxes overlap cap {n}"),
            bx((-800., 100.), (-400., 400.), (-350., 350.)),
            move || brick::<f64>((-100., 800.), (-300., 380.), (-100., 350. + d * e), t()),
            (900. * 800. * 700., 900. * 680. * 450., 200. * 680. * 450.),
            3e6 * d.abs() * e,
        );
    }
    // corner to corner of the box, at its very limit
    ops(
        "whole box halves",
        bx((-1000., 0.), (-1000., 1000.), (-1000., 1000.)),
        bx((0., 1000.), (-1000., 1000.), (-1000., 1000.)),
        (4e9, 4e9, 0.),
        0.,
    );
    ops(
        "far quarter blocks",
        bx((-1000., 990.), (-1000., 1000.), (-1000., 1000.)),
        bx((990., 1000.), (990., 1000.), (990., 1000.)),
        (1990. * 4e6, 1000., 0.),
        0.,
    );
}

fn disc(r: f64, c: (f64, f64), z0: f64, h: f64) -> B {
    cylinder_of_arcs_at(2, r, Point2::new(c.0, c.1), z0, h, t())
}
#[test]
fn round() {
    std::panic::set_hook(Box::new(|_| {}));
    let bx = |x, y, z| move || brick::<f64>(x, y, z, t());
    let plate = || brick::<f64>((-690., 690.), (-690., 690.), (0., 5.), t());
    let vp = 1380f64.powi(2) * 5.;
    ops(
        "plate disc r600 through",
        plate,
        || disc(600., (0., 0.), 0., 5.),
        (vp, PI * 6e2 * 6e2 * 5., PI * 6e2 * 6e2 * 5.),
        0.,
    );
    ops(
        "plate disc r500 flush top",
        plate,
        || disc(500., (150., 0.), 2., 3.),
        (vp, PI * 25e4 * 3., PI * 25e4 * 3.),
        0.,
    );
    // disc whose centre is on the plate's wall
    ops(
        "plate disc half off",
        plate,
        || disc(250., (690., 0.), 0., 5.),
        (vp, PI * 62500. * 5., PI * 62500. * 2.5),
        0.,
    );
    // coaxial cylinders of one radius stacked, and overlapping
    ops(
        "stacked rods",
        || disc(300., (0., 0.), -900., 900.),
        || disc(300., (0., 0.), 0., 900.),
        (PI * 9e4 * 900., PI * 9e4 * 900., 0.),
        0.,
    );
    ops(
        "overlapping rods",
        || disc(300., (0., 0.), -900., 1000.),
        || disc(300., (0., 0.), -100., 1000.),
        (PI * 9e4 * 1e3, PI * 9e4 * 1e3, PI * 9e4 * 200.),
        0.,
    );
    // rod cut by half-space block, flush at the cap
    ops(
        "rod block",
        || disc(400., (0., 0.), -850., 1700.),
        bx((0., 500.), (-500., 500.), (0., 850.)),
        (PI * 16e4 * 1700., 500. * 1000. * 850., PI * 8e4 * 850.),
        0.,
    );
    // ball
    ops(
        "ball block",
        || ball_poled(950., Vec3::new(0., 0., 0.), Vec3::new(0., 0., 1.), t()),
        bx((-570., 570.), (-570., 570.), (-1.0, 1.0)),
        (
            4. / 3. * PI * 950f64.powi(3),
            1140f64.powi(2) * 2.,
            1140f64.powi(2) * 2.,
        ),
        0.,
    );
}
/// The overlapping frusta of `revolved`, a hundredth the size.
#[test]
fn small_frusta() {
    std::panic::set_hook(Box::new(|_| {}));
    let k = 0.01;
    let r = |y: f64| 0.2 * (y + 1200. * k);
    let v = |a: f64, b: f64| {
        PI * (b - a) / 3. * (r(a).powi(2) + r(a) * r(b) + r(b).powi(2)) - PI * 0.01 * (b - a)
    };
    let fr = |a: f64, b: f64| {
        move || {
            revolved_about_y(
                vec![
                    (Point2::new(0.1, a), 0.),
                    (Point2::new(0.2 * (a + 12.), a), 0.),
                    (Point2::new(0.2 * (b + 12.), b), 0.),
                    (Point2::new(0.1, b), 0.),
                ],
                sweep::Revolution::Full,
                t(),
            )
        }
    };
    ops(
        "small frusta overlap",
        fr(-8.8, 2.),
        fr(-2., 8.8),
        (v(-8.8, 2.), v(-2., 8.8), v(-2., 2.)),
        0.,
    );
}
#[test]
fn revolved() {
    std::panic::set_hook(Box::new(|_| {}));
    let bx = |x, y, z| move || brick::<f64>(x, y, z, t());
    let rev = |v: Vec<((f64, f64), f64)>| {
        move || {
            revolved_about_y(
                v.iter()
                    .map(|&((x, y), b)| (Point2::new(x, y), b))
                    .collect(),
                sweep::Revolution::Full,
                t(),
            )
        }
    };
    // one cone in two frusta: radius 0.2*(y+1200)
    let r = |y: f64| 0.2 * (y + 1200.);
    let vf = |a: f64, b: f64| PI * (b - a) / 3. * (r(a).powi(2) + r(a) * r(b) + r(b).powi(2));
    let fr = |a: f64, b: f64| {
        rev(vec![
            ((10., a), 0.),
            ((r(a), a), 0.),
            ((r(b), b), 0.),
            ((10., b), 0.),
        ])
    };
    let hole = |a: f64, b: f64| PI * 100. * (b - a);
    ops(
        "frusta stacked",
        fr(-880., 0.),
        fr(0., 880.),
        (
            vf(-880., 0.) - hole(-880., 0.),
            vf(0., 880.) - hole(0., 880.),
            0.,
        ),
        0.,
    );
    ops(
        "frusta overlap",
        fr(-880., 200.),
        fr(-200., 880.),
        (
            vf(-880., 200.) - hole(-880., 200.),
            vf(-200., 880.) - hole(-200., 880.),
            vf(-200., 200.) - hole(-200., 200.),
        ),
        0.,
    );
    // a ring torus (axis y), cut by a block flush with its equator and through its axis
    let ring = || {
        revolved_about_y(
            vec![(Point2::new(600., 0.), 1.), (Point2::new(800., 0.), 1.)],
            sweep::Revolution::Full,
            t(),
        )
    };
    let vr = 2. * PI * PI * 700. * 1e4;
    ops(
        "ring half block",
        ring,
        bx((-850., 850.), (0., 150.), (0., 850.)),
        (vr, 1700. * 150. * 850., vr / 4.),
        0.,
    );
    ops(
        "ring slab block",
        ring,
        bx((-900., 900.), (-150., 0.), (-900., 900.)),
        (vr, 1800. * 150. * 1800., vr / 2.),
        0.,
    );
    ops(
        "ring offset block",
        ring,
        bx((-860., 860.), (-150., 150.), (-900., 100.)),
        (vr, 1720. * 300. * 1000., f64::NAN),
        0.,
    );
}

/// A loft with spline edges, against bricks flush with its caps and across it,
/// at three sizes: volumes over the cube of the size.
#[test]
fn spline_bodies() {
    std::panic::set_hook(Box::new(|_| {}));
    let tol = t();
    for k in [1.0, 100.0, 500.0, 680.0] {
        let made = std::panic::catch_unwind(|| {
            let square = |r: f64| {
                vec![profile::test_support::bulge_loop(
                    [(-r, -r), (r, -r), (r, r), (-r, r)]
                        .map(|(x, y)| (Point2::new(x * k, y * k), 0.0))
                        .to_vec(),
                )]
            };
            let planes = stacked_at(&[-k, 0.0, k]);
            let loft = sweep::loft_body::<f64>(
                &[0.6, 0.8, 0.6].map(square),
                &planes,
                &sweep::LoftMatch::InOrder,
                2,
                tol,
            )
            .unwrap();
            finished("the loft", loft.body.into_body(), tol)
        });
        let Ok(a) = made else {
            println!("BODY spline k{k}: MAKE-REFUSED");
            continue;
        };
        let g = |x: f64| x * k;
        for (n, z) in [
            ("across", (0.1, 0.5)),
            ("flush on cap", (1.0, 1.2)),
            ("flush cap inside", (0.3, 1.0)),
        ] {
            let b = finished(
                "b",
                brick::<f64>((g(-1.4), g(1.4)), (g(-1.4), g(1.4)), (g(z.0), g(z.1)), tol),
                tol,
            );
            for (op, got) in [
                ("a∪b", topo::union(&a, &b, tol)),
                ("a∖b", topo::subtract(&a, &b, tol)),
                ("a∩b", topo::intersect(&a, &b, tol)),
            ] {
                let s = match got {
                    Ok(BooleanResult::Body(o)) => {
                        let m = topo::mass_properties(
                            &o.body,
                            tol,
                            topo::test_support::resolution(1e-4),
                        )
                        .map(|m| m.enclosure.volume / k.powi(3));
                        format!(
                            "OK {} faces {}",
                            m.map(|v| format!("{v:.7}")).unwrap_or("novol".into()),
                            o.body.faces().count()
                        )
                    }
                    Ok(_) => "EMPTY".into(),
                    Err(e) => format!(
                        "REFUSED {}",
                        format!("{e:?}").chars().take(150).collect::<String>()
                    ),
                };
                println!("BODY spline {n} k{k} {op}: {s}");
            }
        }
    }
}

/// The flush boxes at `Interval`, at a small and a large size.
#[test]
fn flat_interval() {
    use geom_core::Interval;
    let tol = t();
    for k in [1.0, 100.0, 495.0] {
        let b = |x: (f64, f64), y: (f64, f64), z: (f64, f64)| {
            let s = |p: (f64, f64)| (p.0 * k, p.1 * k);
            finished("b", brick::<Interval>(s(x), s(y), s(z), tol), tol)
        };
        let (p, q) = (
            b((-2., 0.), (-2., 2.), (-1., 1.)),
            b((0., 2.), (-1.7, 1.9), (-0.3, 1.)),
        );
        let r = b((-0.3, 2.), (-1.7, 1.9), (-0.3, 1.));
        for (n, got) in [
            ("p∪q", topo::union(&p, &q, tol)),
            ("q∪p", topo::union(&q, &p, tol)),
            ("p∪r", topo::union(&p, &r, tol)),
            ("p∖r", topo::subtract(&p, &r, tol)),
        ] {
            println!(
                "BODY interval k{k} {n}: {}",
                match got {
                    Ok(BooleanResult::Body(o)) => format!("OK faces {}", o.body.faces().count()),
                    Ok(_) => "EMPTY".into(),
                    Err(e) => format!(
                        "REFUSED {}",
                        format!("{e:?}").chars().take(160).collect::<String>()
                    ),
                }
            );
        }
    }
}
