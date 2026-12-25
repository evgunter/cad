//! A review probe: what the census finds of two solids at rest, by shape,
//! with the time that it takes. Run on two trees and compare.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::{PI, TAU};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use std::collections::BTreeMap;
use sweep::test_support::{extruded, sketch_at};
use topo::{Assembled, Body, Cell, Cited, Cites, Contact, ContactRecords, ValidationError};

type L = Vec<(f64, f64, f64)>;
fn tol() -> Tol {
    Tol::witness()
}
fn lp(l: &L) -> ProfileLoop<f64> {
    bulge_loop(l.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect())
}
fn solid(loops: &[L], z0: f64, h: f64) -> Body<f64> {
    extruded(sketch_at(z0), loops.iter().map(lp).collect(), h, tol())
}
fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> L {
    vec![(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)]
}
/// A circle of three arcs, from azimuth `a`.
fn circ(x: f64, y: f64, r: f64, a: f64) -> L {
    let b = (TAU / 12.0).tan();
    (0..3)
        .map(|i| {
            let t = a + TAU * f64::from(i) / 3.0;
            (x + r * t.cos(), y + r * t.sin(), b)
        })
        .collect()
}
/// `n` teeth of four sides each.
fn gear(x: f64, y: f64, r: f64, n: usize, a: f64) -> L {
    (0..4 * n)
        .map(|i| {
            let t = a + TAU * i as f64 / (4 * n) as f64;
            let q = if i % 4 < 2 { r } else { 0.9 * r };
            (x + q * t.cos(), y + q * t.sin(), 0.0)
        })
        .collect()
}
fn round_rect(w: f64, d: f64, r: f64) -> L {
    let b = (PI / 8.0).tan();
    vec![
        (r, 0.0, 0.0),
        (w - r, 0.0, b),
        (w, r, 0.0),
        (w, d - r, b),
        (w - r, d, 0.0),
        (r, d, b),
        (0.0, d - r, 0.0),
        (0.0, r, b),
    ]
}
/// A comb along x: `n` teeth down from a spine.
fn comb(n: usize) -> L {
    let mut l = vec![];
    for i in 0..n {
        let x = i as f64;
        l.push((x, 0.0, 0.0));
        l.push((x + 0.3, 0.0, 0.0));
        if i + 1 < n {
            l.push((x + 0.3, 9.0, 0.0));
            l.push((x + 1.0, 9.0, 0.0));
        }
    }
    l.push((n as f64 - 0.7, 10.0, 0.0));
    l.push((0.0, 10.0, 0.0));
    l
}
fn turned(l: &L, about: (f64, f64), a: f64) -> L {
    l.iter()
        .map(|&(x, y, b)| {
            let (dx, dy) = (x - about.0, y - about.1);
            (
                about.0 + dx * a.cos() - dy * a.sin(),
                about.1 + dx * a.sin() + dy * a.cos(),
                b,
            )
        })
        .collect()
}
fn name(e: &ValidationError) -> String {
    let s = format!("{e:?}");
    let take = |s: &str| {
        s.chars()
            .take_while(|c| c.is_alphanumeric())
            .collect::<String>()
    };
    let k = take(&s);
    let sub = s
        .split_once("contact: ")
        .or_else(|| s.split_once("reason: "))
        .or_else(|| s.split_once("ChartRegion("))
        .map(|(_, r)| take(r))
        .unwrap_or_default();
    format!("{k}/{sub}")
}
fn kinds<'a>(es: impl IntoIterator<Item = &'a ValidationError>) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for e in es {
        *m.entry(name(e)).or_insert(0) += 1;
    }
    m
}
fn say(what: &str, a: &Body<f64>, b: &Body<f64>) {
    let mut both = a.clone();
    topo::graft_disjoint_all_keyed(&mut both, b).unwrap();
    let poses: &[(&str, bool)] = if std::env::var("MOVED").is_ok() {
        &[("moved", true)]
    } else {
        &[("", false)]
    };
    for &(pose, mv) in poses {
        let mut body = both.clone();
        if mv {
            let m = Affine3::rotation_about_axis(
                Point3::new(0.3, -0.2, 0.7),
                Vec3::new(0.3, 0.5, 0.81),
                1.1,
            );
            body =
                topo::transform_rigid(&body, &geom_core::test_support::rigid(&m, tol())).unwrap();
        }
        let at = std::time::Instant::now();
        let done = match topo::finish_assembled(Assembled::of_solids(body.clone()), tol()) {
            Ok(d) => d,
            Err(e) => {
                println!("{what} {pose}: NOT FINISHED {:?}", kinds(e.as_slice()));
                continue;
            }
        };
        let ms = at.elapsed().as_millis();
        println!(
            "{what} {pose}: ff {} rows {} bar {:?} findings {:?} [{ms} ms]",
            done.body.records().face_face().count(),
            done.body.records().rows().len(),
            done.body.bar(),
            kinds(&done.findings)
        );
        // The pairs it reports, recorded, in each order.
        let pairs: Vec<_> = done
            .findings
            .iter()
            .filter_map(|e| match e {
                ValidationError::UnrecordedContact {
                    contact: topo::CensusContact::ConformalPatch { finding },
                    ..
                } => Some((finding.pair.a, finding.pair.b)),
                _ => None,
            })
            .collect();
        if pairs.is_empty() {
            continue;
        }
        for swap in [false, true] {
            let mut r = ContactRecords::default();
            r.extend(pairs.iter().map(|&(x, y)| {
                let (x, y) = if swap { (y, x) } else { (x, y) };
                Cited::new(
                    Contact::new(&body, Cell::Face(x), Cell::Face(y)).unwrap(),
                    Cites::decided(0),
                )
            }));
            let left = topo::validate_pseudomanifold(&body, &r, tol())
                .err()
                .unwrap_or_default();
            println!("    recorded, swapped {swap}: left {:?}", kinds(&left));
        }
    }
}
fn main() {
    println!("eps {:e}", tol().eps());
    let only: Vec<String> = std::env::args().skip(1).collect();
    let run = |what: &str, a: &dyn Fn() -> Body<f64>, b: &dyn Fn() -> Body<f64>| {
        if only.is_empty() || only.iter().any(|o| what.starts_with(o.as_str())) {
            say(what, &a(), &b());
        }
    };
    let plate = || rect(0.0, 0.0, 4.0, 4.0);
    let bolts =
        |r: f64| [(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)].map(|(x, y)| circ(x, y, r, 0.3));
    let holed = move |r: f64| {
        let mut l = vec![plate()];
        l.extend(bolts(r));
        l
    };
    let flange = move |r: f64| {
        let mut l = vec![circ(2.0, 2.0, 1.9, 0.1), circ(2.0, 2.0, 0.6, 0.2)];
        l.extend(bolts(r));
        l
    };
    let one = |l: L, z: f64| solid(&[l], z, 1.0);
    run("a0 square boss on plate", &|| one(plate(), 0.0), &|| {
        one(rect(1.0, 1.0, 2.0, 2.0), 1.0)
    });
    run("a round boss on plate", &|| one(plate(), 0.0), &|| {
        one(circ(2.0, 2.0, 0.5, 0.0), 1.0)
    });
    run(
        "b flange, same holes",
        &|| solid(&holed(0.2), 0.0, 1.0),
        &|| solid(&flange(0.2), 1.0, 1.0),
    );
    run(
        "c flange, wider holes",
        &|| solid(&holed(0.25), 0.0, 1.0),
        &|| solid(&flange(0.2), 1.0, 1.0),
    );
    run(
        "d plug over an equal hole",
        &|| solid(&[plate(), circ(2.0, 2.0, 0.5, 0.0)], 0.0, 1.0),
        &|| one(circ(2.0, 2.0, 0.5, 0.0), 1.0),
    );
    run(
        "d2 plug over an equal hole, turned",
        &|| solid(&[plate(), circ(2.0, 2.0, 0.5, 0.0)], 0.0, 1.0),
        &|| one(circ(2.0, 2.0, 0.5, 0.4), 1.0),
    );
    run(
        "e plug over a wider hole",
        &|| solid(&[plate(), circ(2.0, 2.0, 0.5, 0.0)], 0.0, 1.0),
        &|| one(circ(2.0, 2.0, 0.3, 0.0), 1.0),
    );
    run(
        "f bar over a round hole",
        &|| solid(&[plate(), circ(2.0, 2.0, 0.5, 0.0)], 0.0, 1.0),
        &|| one(rect(1.0, 1.9, 3.0, 2.1), 1.0),
    );
    run(
        "g gear on a shoulder",
        &|| one(circ(0.0, 0.0, 0.7, 0.0), 0.0),
        &|| {
            solid(
                &[gear(0.0, 0.0, 2.0, 40, 0.0), circ(0.0, 0.0, 0.4, 0.1)],
                1.0,
                1.0,
            )
        },
    );
    run(
        "h fluted columns, 160 sides, turned",
        &|| one(gear(0.0, 0.0, 1.0, 40, 0.0), 0.0),
        &|| one(gear(0.0, 0.0, 1.0, 40, 0.01), 1.0),
    );
    run(
        "h2 fluted columns, 160 sides, one outline",
        &|| one(gear(0.0, 0.0, 1.0, 40, 0.0), 0.0),
        &|| one(gear(0.0, 0.0, 1.0, 40, 0.0), 1.0),
    );
    run("i combs crossed", &|| one(comb(20), 0.0), &|| {
        one(turned(&comb(20), (10.0, 5.0), 1.3), 1.0)
    });
    for p in [1e-2, 1e-4, 1e-5, 1e-6, 1e-7] {
        // A disc poking out of a hole by p: the seat is a crescent.
        run(
            &format!("j crescent {p:e} deep"),
            &|| solid(&[plate(), circ(2.0, 2.0, 1.01, 2.0)], 0.0, 1.0),
            &|| one(circ(2.0 + 0.01 + p, 2.0, 1.0, 1.0), 1.0),
        );
    }
    let step = || {
        solid(
            &[vec![
                (0.0, 0.0, 0.0),
                (4.0, 0.0, 0.0),
                (4.0, 1.0, 0.0),
                (1.0, 1.0, 0.0),
                (1.0, 2.0, 0.0),
                (0.0, 2.0, 0.0),
            ]],
            0.0,
            4.0,
        )
    };
    // The step's profile is in xy, so the seat is y = 1; stand posts along y.
    let post = |l: L| {
        let b = solid(&[l], 1.0, 0.5);
        let m = Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            -PI / 2.0,
        );
        topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol())).unwrap()
    };
    run("k round post sunk in a step", &step, &|| {
        post(circ(1.3, -2.0, 0.5, 0.0))
    });
    run("k2 square post sunk in a step", &step, &|| {
        post(rect(0.8, -2.5, 1.8, -1.5))
    });
    run("k3 round post clear of a step", &step, &|| {
        post(circ(2.5, -2.0, 0.5, 0.0))
    });
    run("k4 round post touching a step", &step, &|| {
        post(circ(1.5, -2.0, 0.5, 0.0))
    });
    let wavy = |up: f64, lift: f64| {
        let n = 100;
        let mut l: L = vec![];
        for i in 0..=n {
            l.push((
                i as f64 * 0.1,
                lift + if i % 2 == 0 { 0.0 } else { up },
                0.0,
            ));
        }
        l
    };
    let above = |lift: f64| {
        let mut l = wavy(0.05, lift);
        l.push((10.0, 3.0, 0.0));
        l.push((0.0, 3.0, 0.0));
        one(l, 1.0)
    };
    let below = || {
        let mut l = wavy(0.05, 0.0);
        l.reverse();
        l.insert(0, (10.0, -3.0, 0.0));
        l.insert(0, (0.0, -3.0, 0.0));
        one(l, 0.0)
    };
    run(
        "l two many-sided, one shared line, no area",
        &below,
        &|| above(0.0),
    );
    for lift in [-1e-3, -1e-8, -5e-9, -2e-9, 5e-9, 1e-3] {
        run(
            &format!("n two many-sided, lapping {lift:e}"),
            &below,
            &|| above(lift),
        );
    }
    run(
        "o discs tangent",
        &|| one(circ(0.0, 0.0, 1.0, 0.3), 0.0),
        &|| one(circ(2.0, 0.0, 1.0, 0.3), 1.0),
    );
    run(
        "o2 discs tangent at a joint",
        &|| one(circ(0.0, 0.0, 1.0, 0.0), 0.0),
        &|| one(circ(2.0, 0.0, 1.0, PI), 1.0),
    );
    run(
        "p discs lapping 5e-9",
        &|| one(circ(0.0, 0.0, 1.0, 0.3), 0.0),
        &|| one(circ(2.0 - 5e-9, 0.0, 1.0, 0.3), 1.0),
    );
    run(
        "q rounded blocks, one outline",
        &|| one(round_rect(4.0, 3.0, 0.5), 0.0),
        &|| one(round_rect(4.0, 3.0, 0.5), 1.0),
    );
    run(
        "r rounded block on a plate, flush side",
        &|| one(rect(0.0, 0.0, 6.0, 3.0), 0.0),
        &|| one(round_rect(4.0, 3.0, 0.5), 1.0),
    );
    run(
        "s two columns side by side, no seat",
        &|| one(gear(0.0, 0.0, 1.0, 100, 0.0), 0.0),
        &|| one(gear(2.5, 0.0, 1.0, 100, 0.0), 1.0),
    );
}
