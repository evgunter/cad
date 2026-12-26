//! Review probe: donuts cut as `PROBE` says, and what tier 3 and the door
//! say of each with its torus faces' bits right and turned.
//! `PROBE` is `;`-separated bodies, each `,`-separated cuts:
//! `keel:at[:lift]`, `coin:azimuth`, `rod:r:x:z`, `sq:half:x:z`, `top:r:x:z`,
//! `merge:y` (one face of the two beside a circle), `noseam`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::f64::consts::PI;

use geom::Surface;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, test_support::bulge_loop};
use sweep::test_support::{revolved_about_y, rigid_places};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::construction::Construct;
use topo::{Body, FaceKey};

const MAJOR: f64 = 1.5;
const MINOR: f64 = 0.5;

fn less(a: &Body<f64>, b: Body<f64>, tol: Tol) -> Result<Body<f64>, String> {
    let f = |b: Body<f64>| topo::finish(topo::Built::of(b), tol).map_err(|e| format!("{e:?}"));
    let cut = topo::subtract(&f(a.clone())?, &f(b)?, tol).map_err(|e| format!("{e:?}"))?;
    Ok(cut.body().ok_or("empty")?.body.clone().into_body())
}

fn upright(section: Vec<(Point2<f64>, f64)>, at: Vec3<f64>, h: f64, tol: Tol) -> Body<f64> {
    let x = Vec3::new(1.0, 0.0, 0.0);
    let along_y = Affine3::rotation_about_axis(Point3::origin(), x, -0.5 * PI);
    let at = Affine3::translation(at) * along_y;
    let section = Profile::new(rigid_places(&[at], tol)[0], vec![bulge_loop(section)])
        .validate(tol)
        .unwrap();
    extrude(&section, Extrusion::straight(h, ExtrudeSide::Along), tol)
        .unwrap()
        .body
        .into_body()
}

fn cutter(spec: &str, tol: Tol) -> Body<f64> {
    let mut parts = spec.split(':');
    let kind = parts.next().unwrap();
    let n: Vec<f64> = parts.map(|p| p.parse().unwrap()).collect();
    let round = |r: f64| vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
    match kind {
        "keel" => {
            let (at, lift) = (n[0], n.get(1).copied().unwrap_or(0.0));
            let on = |r: f64, v: f64| (Point2::new(MAJOR + r * v.cos(), r * v.sin()), 0.0);
            let keel = vec![on(MINOR + lift, at), on(0.3, at + 0.3), on(0.3, at - 0.3)];
            revolved_about_y(keel, Revolution::Full, tol)
        }
        "coin" => {
            let coin =
                [(0.0, -0.1), (MINOR, 0.0), (0.0, 0.1)].map(|(x, y)| (Point2::new(x, y), 0.0));
            let coin = revolved_about_y(coin.to_vec(), Revolution::Full, tol);
            let x = Vec3::new(1.0, 0.0, 0.0);
            let up = Affine3::rotation_about_axis(Point3::origin(), x, 0.5 * PI);
            // `coin:a` stands at the azimuth `a` about y.
            let turn = Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::new(0.0, 1.0, 0.0),
                n.first().copied().unwrap_or(0.0),
            );
            let to = turn * Affine3::translation(Vec3::new(MAJOR, 0.0, 0.0)) * up;
            topo::transform_rigid(&coin, &geom_core::test_support::rigid(&to, tol)).unwrap()
        }
        "rod" => upright(round(n[0]), Vec3::new(n[1], -2.0, n[2]), 4.0, tol),
        "tsq" => {
            let h = n[0];
            let p = |x: f64, y: f64| (Point2::new(x * h, y * h), 0.0);
            let s = vec![p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)];
            upright(s, Vec3::new(n[1], 0.05, n[2]), 4.0, tol)
        }
        "top" => upright(round(n[0]), Vec3::new(n[1], 0.05, n[2]), 4.0, tol),
        "sq" => {
            let h = n[0];
            let p = |x: f64, y: f64| (Point2::new(x * h, y * h), 0.0);
            let s = vec![p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)];
            upright(s, Vec3::new(n[1], -2.0, n[2]), 4.0, tol)
        }
        other => panic!("{other}"),
    }
}

fn torus_faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| matches!(body.face_surface(f), Ok(Surface::Torus { .. })))
        .collect()
}

/// `b` with the two torus faces either side of the circle at the height `y`
/// made one.
fn merge(mut b: Body<f64>, y: f64, tol: Tol) -> Result<Body<f64>, String> {
    let on = torus_faces(&b);
    let at = |he| {
        let v = b.get_half_edge(he).unwrap().start;
        b.get_point(b.get_vertex(v).unwrap().point).unwrap().y
    };
    let found: Vec<_> = b
        .edges()
        .filter(|(_, e)| {
            let f = |he| b.face_of_half_edge(he).filter(|f| on.contains(f));
            let (p, m) = (f(e.he_plus), f(e.he_minus));
            p.is_some()
                && m.is_some()
                && p != m
                && (at(e.he_plus) - y).abs() < 1e-9
                && (at(e.he_minus) - y).abs() < 1e-9
        })
        .map(|(_, e)| e.he_plus)
        .collect();
    println!("  merging over {} edges", found.len());
    for he in found {
        b.kef(he).map_err(|e| format!("{e:?}"))?;
    }
    let joins = b.join_edges(geom_core::Band::linear(tol).unwrap(), tol);
    println!(
        "  joined {:?}",
        joins.map(|j| j.len()).map_err(|e| format!("{e:?}"))
    );
    topo::mint_pcurves(&mut b, tol).map_err(|e| format!("{e:?}"))?;
    Ok(b)
}

/// `b` with each edge that one torus face has twice in one loop killed, the
/// loop parted into two.
fn noseam(mut b: Body<f64>, tol: Tol) -> Result<Body<f64>, String> {
    let on = torus_faces(&b);
    let seams: Vec<_> = b
        .edges()
        .filter(|(_, e)| {
            let f = |he| b.face_of_half_edge(he);
            f(e.he_plus) == f(e.he_minus) && f(e.he_plus).is_some_and(|f| on.contains(&f))
        })
        .map(|(k, e)| (k, e.he_plus, e.he_minus))
        .collect();
    for (k, p, m) in seams {
        let next = |he| b.get_half_edge(he).unwrap().next;
        if next(p) == m || next(m) == p {
            let tip = if next(p) == m { m } else { p };
            println!("  strut {k:?} {:?}", b.kev(tip).map(drop));
            continue;
        }
        match b.kemr(p, m) {
            Ok(_) => println!("  killed {k:?}"),
            // What is left of a seam of two edges is a strut.
            Err(e) => match b.kev(p).or_else(|_| b.kev(m)) {
                Ok(_) => println!("  strut {k:?}"),
                Err(f) => println!("  not killed {k:?}: {e:?} {f:?}"),
            },
        }
    }
    topo::mint_pcurves(&mut b, tol).map_err(|e| format!("{e:?}"))?;
    println!("  tier 1 {:?}", topo::validate(&b));
    Ok(b)
}

fn say(what: &str, body: &Body<f64>, tol: Tol) {
    let tier3 = topo::validate_geometric(body, tol);
    let to = topo::test_support::pinned_resolution(tol);
    // Raw door: the bodies asked are ones tier 3 may refuse.
    let door = topo::test_support::measure_unvalidated(body, tol, to)
        .map(|p| format!("{:?}", p.enclosure))
        .map_err(|e| format!("{e:?}"));
    println!("  {what}: tier3 {tier3:?}\n     door {door:?}");
}

/// The donut cut as `spec` says.
fn cut_as(spec: &str, tol: Tol) -> Result<Body<f64>, String> {
    let end = |y| (Point2::new(MAJOR, y), 1.0);
    let donut = revolved_about_y(vec![end(-MINOR), end(MINOR)], Revolution::Full, tol);
    spec.split(',').try_fold(donut, |b, cut| {
        let done = if cut == "noseam" {
            noseam(b, tol)
        } else if let Some(y) = cut.strip_prefix("merge:") {
            merge(b, y.parse().unwrap(), tol)
        } else {
            less(&b, cutter(cut, tol), tol)
        };
        done.map_err(|e| format!("{cut}: {e}"))
    })
}

/// `body` with the material on its other side everywhere but at its torus
/// faces.
fn turned(body: &Body<f64>, tol: Tol) -> Body<f64> {
    torus_faces(body)
        .into_iter()
        .fold(body.revert().unwrap(), |b, f| {
            b.flipped_face_sense_for_tests(f, tol).unwrap()
        })
}

/// **Two turned faces that a small real hole parts are refused.** RED at
/// PR 11325's frozen head: tier 3 answers `Ok` and the measure 7.538, where
/// the body as built measures 7.266. The body builds at `ε = 1e-6` alone, so
/// the row says nothing at another.
#[test]
fn two_turned_bands_with_small_holes_are_refused() {
    let tol = Tol::witness();
    if (tol.eps() - 1e-6).abs() > 1e-12 {
        println!("not asked at {:e}", tol.eps());
        return;
    }
    let spec = format!("keel:{PI},merge:-0.5,top:0.0005:1.5:0,top:0.0005:-1.5:0,noseam");
    let body = cut_as(&spec, tol).unwrap();
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()));
    let found = topo::validate_geometric(&turned(&body, tol), tol);
    assert!(found.is_err(), "a turned body passes: {found:?}");
}

#[test]
fn probe() {
    let tol = Tol::witness();
    let Ok(all) = std::env::var("PROBE") else {
        return;
    };
    for one in all.split(';') {
        println!("BODY {one} eps {:e}", tol.eps());
        let body = match cut_as(one, tol) {
            Ok(b) => b,
            Err(e) => {
                println!("  NOT BUILT at {e}");
                continue;
            }
        };
        let faces = torus_faces(&body);
        println!("  {} torus faces", faces.len());
        for (he, _) in body.half_edges() {
            let Some(f) = body.face_of_half_edge(he).filter(|f| faces.contains(f)) else {
                continue;
            };
            let m = body
                .mate(he)
                .and_then(|m| body.face_of_half_edge(m))
                .unwrap();
            let k = format!("{:?}", body.face_surface(m).unwrap());
            println!(
                "  edge of {f:?} {:?} beside {m:?} {}",
                body.get_half_edge(he).unwrap().edge,
                &k[..8]
            );
        }
        say("right", &body, tol);
        // Every set of torus bits, with the rest of the body right.
        for set in 1..1_u32 << faces.len() {
            let some = (0..faces.len())
                .filter(|i| set >> i & 1 == 1)
                .fold(body.clone(), |b, i| {
                    b.flipped_face_sense_for_tests(faces[i], tol).unwrap()
                });
            say(&format!("bits {set:b} flipped"), &some, tol);
        }
        // And with the material on its other side, as the suite's `turned`.
        say("TURNED", &turned(&body, tol), tol);
    }
}

fn said(body: &Body<f64>, tol: Tol) -> String {
    match topo::validate_geometric(body, tol) {
        Ok(()) => {
            let to = topo::test_support::pinned_resolution(tol);
            let v = topo::test_support::measure_unvalidated(body, tol, to)
                .map(|p| format!("{:.6}", p.enclosure.volume))
                .map_err(|e| format!("{e:?}").chars().take(60).collect::<String>());
            format!("PASS {v:?}")
        }
        Err(e) => e
            .iter()
            .map(|e| {
                let n = format!("{e:?}");
                n.split(|c: char| c == ' ' || c == '{' || c == '(')
                    .next()
                    .unwrap()
                    .to_string()
                    + &n.find("times")
                        .map_or(String::new(), |i| n[i + 6..i + 8].to_string())
            })
            .collect::<Vec<_>>()
            .join("+"),
    }
}

fn mode(m: u8) {
    geom_brep::props::quad::COVER_PROBE.store(m, std::sync::atomic::Ordering::SeqCst);
}

/// `GEN=seed:from:to` generated bodies, or `SPECS=a;b`, one line each: every
/// body is built with the cover as PR 11325 first had it, a cut that refuses
/// left out, and asked right and turned under the three rules.
#[test]
fn generated() {
    let tol = Tol::witness();
    let specs: Vec<Vec<String>> = if let Ok(all) = std::env::var("SPECS") {
        all.split(';')
            .map(|s| s.split(',').map(String::from).collect())
            .collect()
    } else if let Ok(all) = std::env::var("GEN") {
        let n: Vec<u64> = all.split(':').map(|p| p.parse().unwrap()).collect();
        (n[1]..n[2]).map(|k| drawn(n[0], k)).collect()
    } else {
        return;
    };
    for spec in specs {
        let line = std::panic::catch_unwind(|| {
            mode(1);
            let end = |y| (Point2::new(MAJOR, y), 1.0);
            let mut b = revolved_about_y(vec![end(-MINOR), end(MINOR)], Revolution::Full, tol);
            let mut built = Vec::new();
            for cut in &spec {
                let next = if cut == "noseam" {
                    noseam(b.clone(), tol)
                } else if let Some(y) = cut.strip_prefix("merge:") {
                    merge(b.clone(), y.parse().unwrap(), tol)
                } else {
                    less(&b, cutter(cut, tol), tol)
                };
                match next {
                    Ok(n) => {
                        b = n;
                        built.push(cut.clone())
                    }
                    Err(e) => built.push(format!(
                        "[{cut} NOT {}]",
                        e.chars().take(40).collect::<String>()
                    )),
                }
            }
            let t = turned(&b, tol);
            let mut out = format!("{} | {} faces", built.join(","), torus_faces(&b).len());
            for (m, name) in [(0, "new"), (1, "old"), (2, "main")] {
                mode(m);
                out += &format!(" | {name} RIGHT {} TURNED {}", said(&b, tol), said(&t, tol));
            }
            out
        });
        println!("GEN {}", line.unwrap_or_else(|_| format!("PANIC {spec:?}")));
    }
}

fn drawn(seed: u64, k: u64) -> Vec<String> {
    let mut s =
        seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (k + 1).wrapping_mul(0xD1B5_4A32_D192_ED03);
    let mut u = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    for _ in 0..5 {
        u();
    }
    let mut spec: Vec<String> = Vec::new();
    let special = [0.0, 0.5 * PI, PI, -0.5 * PI];
    let angle = |u: &mut dyn FnMut() -> f64| {
        let (a, b) = (u(), u());
        if a < 0.4 {
            special[(b * 4.0) as usize]
        } else {
            PI * (2.0 * b - 1.0)
        }
    };
    let kind = u();
    if kind < 0.45 {
        spec.push(format!("keel:{}", angle(&mut u)));
    } else if kind < 0.6 {
        for _ in 0..2 {
            spec.push(format!("keel:{}", angle(&mut u)));
        }
    } else if kind < 0.8 {
        spec.push(format!("coin:{}", angle(&mut u)));
    }
    if (0.0..0.45).contains(&kind) && u() < 0.5 {
        spec.push(format!("merge:{}", if u() < 0.5 { -0.5 } else { 0.5 }))
    }
    for _ in 0..(u() * 3.0) as usize {
        let (c, r, az, d) = (u(), 2e-4 * 700f64.powf(u()), 2.0 * PI * u(), u());
        let d = MAJOR + (0.5 - 1.3 * r) * if u() < 0.4 { 0.0 } else { 1.8 * d - 0.9 };
        let (x, z) = (d * az.cos(), d * az.sin());
        let kind = if c < 0.35 {
            "top"
        } else if c < 0.6 {
            "rod"
        } else if c < 0.8 {
            "tsq"
        } else {
            "sq"
        };
        spec.push(format!("{kind}:{r}:{x}:{z}"));
    }
    if u() < 0.4 {
        spec.push("noseam".into())
    }
    spec
}
