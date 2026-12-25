//! **Rays beside curved edges, turned any way, over boxes and their
//! members** (PR 11018's review): where a box's ray answers with nothing
//! undecided on its record, each member answers the same side with the same
//! record, and a member that refuses counts against it. The box is of the
//! aim, across the edge or along it, or of the body's height or radius.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use std::collections::BTreeMap;

use geom_core::k_stats::Bracket;
use geom_core::{Band, Interval, Point2, Point3, Real, Sign, Tol, Vec3};
use sweep::test_support::{finished, prism, prism_on, revolved_about_y_at, sketch_from_axes};
use topo::Body;

const BODIES: [&str; 15] = [
    "cylinder",
    "rounded block",
    "concave wall",
    "coin 14ε",
    "capped cone",
    "cap of a ball",
    "waisted",
    "half disc",
    "cylinder cut at 70°",
    "cylinder cut at 40°",
    "bore",
    "tube 25ε",
    "tube 12ε",
    "thin lens",
    "lens to a point",
];

/// The body `which`, its height and its radius scaled by `h` and `r`.
fn body<T: topo::AtRestPolicy + geom_core::Bounds>(
    which: usize,
    h: T,
    r: T,
    tol: Tol,
) -> Option<Body<T>>
where
    T::Finished: topo::FinishedBody<Scalar = T>,
{
    let c = T::from_f64;
    let v = |x: T, y: T, b: f64| (Point2::new(x, y), c(b));
    let quarter = (core::f64::consts::PI / 8.0).tan();
    let z = T::zero();
    let full = sweep::Revolution::Full;
    let build = || match which {
        0 => prism(vec![v(r * c(0.5), z, 1.0), v(-r * c(0.5), z, 1.0)], h, tol),
        3 => prism(
            vec![v(r * c(0.5), z, 1.0), v(-r * c(0.5), z, 1.0)],
            h * c(14.0 * tol.eps()),
            tol,
        ),
        7 => prism(vec![v(r * c(0.5), z, 1.0), v(-r * c(0.5), z, 0.0)], h, tol),
        1 => prism(
            vec![
                v(z, z, 0.0),
                v(r, z, 0.0),
                v(r, c(0.8), quarter),
                v(r - c(0.2), c(1.0), 0.0),
                v(z, c(1.0), 0.0),
            ],
            h,
            tol,
        ),
        2 => prism(
            vec![
                v(z, z, 0.0),
                v(r, z, 0.0),
                v(r, c(1.0), -0.4),
                v(z, c(1.0), 0.0),
            ],
            h,
            tol,
        ),
        4 => revolved_about_y_at(
            vec![v(z, z, 0.0), v(r, z, 0.0), v(c(0.3), h, 0.0), v(z, h, 0.0)],
            full,
            tol,
        ),
        8 | 9 => {
            let (sin, cos) = if which == 8 { 70.0f64 } else { 40.0 }
                .to_radians()
                .sin_cos();
            let rod = prism(
                vec![v(r * c(0.5), z, 1.0), v(-r * c(0.5), z, 1.0)],
                h * c(4.0),
                tol,
            );
            let plane = sketch_from_axes(
                Point3::new(z, z, c(2.0)),
                Vec3::new(z, c(1.0), z),
                Vec3::new(-c(cos), z, c(sin)),
                tol,
            );
            let square = [(-6.0, -6.0), (6.0, -6.0), (6.0, 6.0), (-6.0, 6.0)]
                .map(|(x, y)| v(c(x), c(y), 0.0));
            let tool = prism_on(plane, square.to_vec(), c(8.0), tol);
            let (rod, tool) = (
                finished("the rod", rod, tol),
                finished("the tool", tool, tol),
            );
            let cut = topo::subtract(&rod, &tool, tol).expect("the cut");
            topo::FinishedBody::into_body(cut.body().expect("a body").body.clone())
        }
        10 => revolved_about_y_at(vec![v(c(0.3), z, 0.0), v(r, z, 0.0), v(r, h, 0.0), v(c(0.3), h, 0.0)], full, tol),
        11 | 12 => {
            let wall = c(if which == 11 { 25.0 } else { 12.0 } * tol.eps());
            revolved_about_y_at(vec![v(r, z, 0.0), v(r + wall, z, 0.0), v(r + wall, h, 0.0), v(r, h, 0.0)], full, tol)
        }
        13 => prism(vec![v(z, z, 0.02), v(r, z, 0.02)], h, tol),
        14 => prism(vec![v(z, z, 0.5), v(r, z, -0.49)], h, tol),
        5 => revolved_about_y_at(vec![v(z, z, 0.0), v(r, z, 0.3), v(z, h, 0.0)], full, tol),
        _ => revolved_about_y_at(
            vec![
                v(z, z, 0.0),
                v(r, z, 0.0),
                v(c(0.5), h * c(0.5), 0.0),
                v(r, h, 0.0),
                v(z, h, 0.0),
            ],
            full,
            tol,
        ),
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(build)).ok()
}

struct Read {
    side: Option<bool>,
    verdicts: Vec<(geom_core::Predicate, Sign)>,
    open: Vec<String>,
    says: String,
}

fn read<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: topo::FaceKey,
    aim: Point3<T>,
    n: Vec3<f64>,
    band: Band,
) -> Read {
    let c = T::from_f64;
    let frame = Bracket::open();
    let says = topo::test_support::ray_at(body, face, aim, Vec3::new(c(n.x), c(n.y), c(n.z)), band);
    let log = frame.finish();
    Read {
        side: if says.contains("Side(In)") {
            Some(true)
        } else {
            says.contains("Side(Out)").then_some(false)
        },
        verdicts: log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        open: log
            .escalations
            .iter()
            .map(|e| format!("{:?}", e.source.predicate))
            .collect(),
        says,
    }
}

fn env(name: &str, or: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(or)
}

#[test]
fn a_box_of_rays_beside_a_curved_edge_holds_its_members() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = tol.eps();
    let (draws, seed) = (env("REVIEW_DRAWS", 1200), env("REVIEW_SEED", 5) as u64);
    let lines: Vec<(String, BTreeMap<String, usize>, Vec<String>)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..BODIES.len())
            .map(|which| {
                s.spawn(move || {
                    let mut x =
                        seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (which as u64 * 7919 + 13);
                    let mut rnd = move || {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        (x >> 11) as f64 / (1u64 << 53) as f64
                    };
                    let iv = <Interval as Real>::from_f64;
                    let (mut tally, mut bad) = (BTreeMap::new(), Vec::new());
                    let name = BODIES[which].to_owned();
                    let at = body::<f64>(which, 1.0, 1.0, tol).expect("the f64 body");
                    let Some(boxed) = body::<Interval>(which, iv(1.0), iv(1.0), tol) else {
                        return (format!("{name} refused at Interval"), tally, bad);
                    };
                    for _ in 0..draws {
                        let fraction = if rnd() < 0.4 { 0.03 * rnd() * rnd() } else { rnd() };
                        let frames = topo::test_support::edge_frames(&at, &[fraction], band);
                        let f = &frames[(rnd() * frames.len() as f64) as usize];
                        let mut end = || {
                            let e = [0.0, 1.0, 5.0, 10.0, 13.0, 18.0][(rnd() * 6.0) as usize]
                                + (rnd() - 0.5) * 2.0;
                            (if rnd() < 0.5 { -e } else { e }) * eps
                        };
                        let (a, b, fixed) = (end(), end(), end());
                        let (lo, hi) = (a.min(b), a.max(b));
                        let tau = f.normal.cross(f.into);
                        let n = match (rnd() * 4.0) as usize {
                            0 => f.normal,
                            1 => Vec3::new(rnd() - 0.5, rnd() - 0.5, rnd() - 0.5),
                            2 => f.normal + tau * (4.0 * (rnd() - 0.5)),
                            _ => f.into + f.normal * (0.2 * (rnd() - 0.5)) + tau * (rnd() - 0.5),
                        }
                        .normalize();
                        let k = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
                        let q = f.point + f.normal * (if rnd() < 0.5 { fixed } else { 0.0 });
                        let qi = Point3::new(iv(q.x), iv(q.y), iv(q.z));
                        let w = Interval::from_bounds(lo, hi);
                        let how = (rnd() * 2.0) as usize;
                        let moved;
                        let (b, aim) = match how {
                            0 => (&boxed, qi + k(f.into) * w),
                            1 => (&boxed, qi + k(f.normal) * w),
                            _ => {
                                let (h, r) = if how == 2 {
                                    (iv(1.0) + w, iv(1.0))
                                } else {
                                    (iv(1.0), iv(1.0) + w)
                                };
                                let Some(b) = body::<Interval>(which, h, r, tol) else {
                                    *tally.entry(format!("no body {how}")).or_insert(0) += 1;
                                    continue;
                                };
                                moved = b;
                                (&moved, qi)
                            }
                        };
                        let of_box = read(b, f.face, aim, n, band);
                        *tally.entry("boxes".into()).or_insert(0) += 1;
                        let Some(said) = of_box.side else { continue };
                        *tally.entry("answered".into()).or_insert(0) += 1;
                        if !of_box.open.is_empty() {
                            *tally
                                .entry(format!("answered beside {}", of_box.open[0]))
                                .or_insert(0) += 1;
                        }
                        let clean = of_box.open.is_empty();
                        let witness = {
                            let o = 0.5 * (lo + hi);
                            let d = if how == 0 { f.into } else { f.normal };
                            read(&at, f.face, q + d * o, n, band)
                        };
                        if !clean
                            || witness.side != Some(said)
                            || witness.verdicts != of_box.verdicts
                            || !witness.open.is_empty()
                        {
                            *tally.entry("  refused or parts from its witness".into()).or_insert(0) += 1;
                            continue;
                        }
                        *tally.entry("  CERTIFIES".into()).or_insert(0) += 1;
                        for g in [0.0, 1.0, 0.07, 0.31, 0.77, 0.93] {
                            let o = lo + g * (hi - lo);
                            let member = match how {
                                0 => read(&at, f.face, q + f.into * o, n, band),
                                1 => read(&at, f.face, q + f.normal * o, n, band),
                                _ => {
                                    let (h, r) =
                                        if how == 2 { (1.0 + o, 1.0) } else { (1.0, 1.0 + o) };
                                    let b = body::<f64>(which, h, r, tol).expect("a member");
                                    read(&b, f.face, q, n, band)
                                }
                            };
                            let verdict = if member.side == Some(!said) {
                                "WRONG SIDE"
                            } else if member.side.is_none() && clean {
                                "REFUSES beside a clean box"
                            } else if member.side.is_none() {
                                "refuses beside an open box"
                            } else if clean
                                && (member.verdicts != of_box.verdicts || !member.open.is_empty())
                            {
                                "PARTS on record"
                            } else {
                                continue;
                            };
                            let verdict = verdict.to_owned();
                            *tally.entry(verdict.clone()).or_insert(0) += 1;
                            if clean {
                                let ap = member.verdicts.iter().zip(&of_box.verdicts).find(|(a, b)| a != b);
                                *tally.entry(format!("ZZG {verdict} | {} | member {:?} | box {:?} | open {:?}", member.says.chars().take(60).collect::<String>(), ap.map(|p| p.0), ap.map(|p| p.1), member.open.first())).or_insert(0) += 1;
                            }
                            if clean || verdict.starts_with("WRONG") {
                                bad.push(format!(
                                    "{verdict} {} how {how} [{:.3},{:.3}]ε at {:.3}ε fixed {:.3} n {n:?} p {q:?}: box {said} {} verdicts, member {} {} verdicts open {:?} first apart {:?}",
                                    f.label, lo / eps, hi / eps, o / eps, fixed / eps,
                                    of_box.verdicts.len(), member.says.chars().take(400).collect::<String>(),
                                    member.verdicts.len(), member.open,
                                    member.verdicts.iter().zip(&of_box.verdicts).find(|(a, b)| a != b)
                                ));
                            }
                        }
                    }
                    (name, tally, bad)
                })
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    let mut wrong = 0;
    for (name, tally, bad) in &lines {
        println!("ZZC {name}: certified {:?} answered {:?} boxes {:?}", tally.get("  CERTIFIES"), tally.get("answered"), tally.get("boxes"));
        for (k, n) in tally.iter() { if k.starts_with("ZZG") { println!("{k} # {n} {name}"); } }
        for b in bad.iter().take(4) {
            println!("   {b}");
        }
        wrong += bad.len();
    }
    assert_eq!(wrong, 0, "a member of an answering box answers otherwise");
}

#[test]
fn zz_shallow() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = tol.eps();
    let (draws, seed) = (env("REVIEW_DRAWS", 1200), env("REVIEW_SEED", 5) as u64);
    let lines: Vec<(String, BTreeMap<String, usize>, Vec<String>)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..BODIES.len())
            .map(|which| {
                s.spawn(move || {
                    let mut x =
                        seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (which as u64 * 7919 + 13);
                    let mut rnd = move || {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        (x >> 11) as f64 / (1u64 << 53) as f64
                    };
                    let iv = <Interval as Real>::from_f64;
                    let (mut tally, mut bad) = (BTreeMap::new(), Vec::new());
                    let name = BODIES[which].to_owned();
                    let at = body::<f64>(which, 1.0, 1.0, tol).expect("the f64 body");
                    let Some(boxed) = body::<Interval>(which, iv(1.0), iv(1.0), tol) else {
                        return (format!("{name} refused at Interval"), tally, bad);
                    };
                    for _ in 0..draws {
                        let fraction = if rnd() < 0.4 { 0.03 * rnd() * rnd() } else { rnd() };
                        let frames = topo::test_support::edge_frames(&at, &[fraction], band);
                        let f = &frames[(rnd() * frames.len() as f64) as usize];
                        let part = |x: f64| (0.15 + 0.65 * x) * eps;
                        let (mut a, mut b) = (part(rnd()), part(rnd()));
                        if rnd() < 0.5 { a = -a; }
                        if rnd() < 0.5 { b = -b; }
                        let mut far = || (8.0 + 5.0 * rnd()) * eps * if rnd() < 0.5 { -1.0 } else { 1.0 };
                        let (s1, s2) = (far(), far());
                        let half = eps * 10f64.powf(-0.5 - 1.7 * rnd());
                        let (lo, hi, fixed) = (-half, half, 0.0f64);
                        let tau = f.normal.cross(f.into);
                        let n = (tau + f.normal * (a / s1) + f.into * (b / s2)).normalize();
                        let k = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
                        let q = f.point + f.normal * a + f.into * b;
                        let qi = Point3::new(iv(q.x), iv(q.y), iv(q.z));
                        let w = Interval::from_bounds(lo, hi);
                        let how = (rnd() * 2.0) as usize;
                        let moved;
                        let (b, aim) = match how {
                            0 => (&boxed, qi + k(f.into) * w),
                            1 => (&boxed, qi + k(f.normal) * w),
                            _ => {
                                let (h, r) = if how == 2 {
                                    (iv(1.0) + w, iv(1.0))
                                } else {
                                    (iv(1.0), iv(1.0) + w)
                                };
                                let Some(b) = body::<Interval>(which, h, r, tol) else {
                                    *tally.entry(format!("no body {how}")).or_insert(0) += 1;
                                    continue;
                                };
                                moved = b;
                                (&moved, qi)
                            }
                        };
                        topo::zzh::HIT.with(|h| h.set([0, 0]));
                        let of_box = read(b, f.face, aim, n, band);
                        let hit = topo::zzh::HIT.with(|h| h.get());
                        *tally.entry("boxes".into()).or_insert(0) += 1;
                        let Some(said) = of_box.side else { continue };
                        *tally.entry("answered".into()).or_insert(0) += 1;
                        if !of_box.open.is_empty() {
                            *tally
                                .entry(format!("answered beside {}", of_box.open[0]))
                                .or_insert(0) += 1;
                        }
                        let clean = of_box.open.is_empty();
                        let witness = {
                            let o = 0.5 * (lo + hi);
                            let d = if how == 0 { f.into } else { f.normal };
                            read(&at, f.face, q + d * o, n, band)
                        };
                        if !clean
                            || witness.side != Some(said)
                            || witness.verdicts != of_box.verdicts
                            || !witness.open.is_empty()
                        {
                            *tally.entry("  refused or parts from its witness".into()).or_insert(0) += 1;
                            continue;
                        }
                        *tally.entry("  CERTIFIES".into()).or_insert(0) += 1;
                        if hit[1] > 0 { *tally.entry("  CERTIFIES met".into()).or_insert(0) += 1; }
                        if hit[0] > 0 { *tally.entry("  CERTIFIES met, seed straddling".into()).or_insert(0) += 1; }
                        for g in [0.0, 1.0, 0.07, 0.31, 0.77, 0.93] {
                            let o = lo + g * (hi - lo);
                            let member = match how {
                                0 => read(&at, f.face, q + f.into * o, n, band),
                                1 => read(&at, f.face, q + f.normal * o, n, band),
                                _ => {
                                    let (h, r) =
                                        if how == 2 { (1.0 + o, 1.0) } else { (1.0, 1.0 + o) };
                                    let b = body::<f64>(which, h, r, tol).expect("a member");
                                    read(&b, f.face, q, n, band)
                                }
                            };
                            let verdict = if member.side == Some(!said) {
                                "WRONG SIDE"
                            } else if member.side.is_none() && clean {
                                "REFUSES beside a clean box"
                            } else if member.side.is_none() {
                                "refuses beside an open box"
                            } else if clean
                                && (member.verdicts != of_box.verdicts || !member.open.is_empty())
                            {
                                "PARTS on record"
                            } else {
                                continue;
                            };
                            let verdict = verdict.to_owned();
                            *tally.entry(verdict.clone()).or_insert(0) += 1;
                            if clean {
                                let ap = member.verdicts.iter().zip(&of_box.verdicts).find(|(a, b)| a != b);
                                *tally.entry(format!("ZZG {verdict} | {} | member {:?} | box {:?} | open {:?}", member.says.chars().take(60).collect::<String>(), ap.map(|p| p.0), ap.map(|p| p.1), member.open.first())).or_insert(0) += 1;
                            }
                            if clean || verdict.starts_with("WRONG") {
                                bad.push(format!(
                                    "{verdict} {} how {how} [{:.3},{:.3}]ε at {:.3}ε fixed {:.3} n {n:?} p {q:?}: box {said} {} verdicts, member {} {} verdicts open {:?} first apart {:?}",
                                    f.label, lo / eps, hi / eps, o / eps, fixed / eps,
                                    of_box.verdicts.len(), member.says.chars().take(400).collect::<String>(),
                                    member.verdicts.len(), member.open,
                                    member.verdicts.iter().zip(&of_box.verdicts).find(|(a, b)| a != b)
                                ));
                            }
                        }
                    }
                    (name, tally, bad)
                })
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    let mut wrong = 0;
    for (name, tally, bad) in &lines {
        println!("ZZC {name}: certified {:?} answered {:?} boxes {:?}", tally.get("  CERTIFIES"), tally.get("answered"), tally.get("boxes"));
        for (k, n) in tally.iter() { if k.starts_with("ZZG") { println!("{k} # {n} {name}"); } }
        for b in bad.iter().take(4) {
            println!("   {b}");
        }
        wrong += bad.len();
    }
    assert_eq!(wrong, 0, "a member of an answering box answers otherwise");
}

#[test]
fn zz_pose() {
    let tol = Tol::witness(); let band = Band::linear(tol).unwrap(); let eps = tol.eps();
    let iv = <Interval as Real>::from_f64;
    let at = body::<f64>(9, 1.0, 1.0, tol).unwrap(); let boxed = body::<Interval>(9, iv(1.0), iv(1.0), tol).unwrap();
    let q = Point3::new(-0.11422507577557063, 0.48677780592672665, 2.09584621826423);
    let n = Vec3::new(0.7145154842653529, 0.15763552375452464, -0.6816294186694738);
    let mut frames = Vec::new();
    for k in 0..2000 { for f in topo::test_support::edge_frames(&at, &[f64::from(k) / 2000.0], band) { if f.label.contains("EdgeKey(11v1)") && f.label.contains("[Plane") { frames.push(f); } } }
    let f = frames.iter().min_by(|a, b| (a.point - q).norm().total_cmp(&(b.point - q).norm())).unwrap();
    println!("ZZ frame {} {:?} into {:?}", f.label, (f.point - q).norm(), f.into);
    let k = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
    let half = 0.007 * eps;
    println!("ZZ BOX"); let r = read(&boxed, f.face, Point3::new(iv(q.x), iv(q.y), iv(q.z)) + k(f.into) * Interval::from_bounds(-half, half), n, band);
    println!("ZZ -> {}", r.says.chars().take(80).collect::<String>());
    for g in [-1.0, -0.9, -0.5, 0.0, 0.5, 1.0] { println!("ZZ MEMBER {g}"); let r = read(&at, f.face, q + f.into * (g * half), n, band); println!("ZZ -> {}", r.says.chars().take(80).collect::<String>()); }
}

/// The same pose by the whole reading: the point's own rays, every one.
#[test]
fn zz_whole_review_curved_sign() {
    let tol = Tol::witness(); let band = Band::linear(tol).unwrap(); let eps = tol.eps();
    let iv = <Interval as Real>::from_f64;
    let at = body::<f64>(9, 1.0, 1.0, tol).unwrap(); let boxed = body::<Interval>(9, iv(1.0), iv(1.0), tol).unwrap();
    let q = Point3::new(-0.11422507577557063, 0.48677780592672665, 2.09584621826423);
    let n = Vec3::new(0.7145154842653529, 0.15763552375452464, -0.6816294186694738);
    let into = Vec3::new(0.13577813745161477, -0.9841666204911799, -0.11393138505758799);
    let k = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
    let half = 0.007 * eps;
    fn say<T: geom_core::Decide + topo::AtRestPolicy>(b: &Body<T>, q: Point3<T>, band: Band, tol: Tol) -> String {
        let f = Bracket::open(); let r = topo::point_in_solid(b, q, band, tol); let l = f.finish();
        format!("{} | {} verdicts, {} open", format!("{r:?}").chars().take(90).collect::<String>(), l.verdicts.len(), l.escalations.len())
    }
    for back in [-0.3, -1e-2, -1e-6, -20.0 * eps, 0.0, 20.0 * eps, 1e-6, 1e-2, 0.3] {
        let c = q + n * back;
        println!("ZW {back:e} box    {}", say(&boxed, Point3::new(iv(c.x), iv(c.y), iv(c.z)) + k(into) * Interval::from_bounds(-half, half), band, tol));
        for g in [0.0, -1.0, -0.9, 1.0] { println!("ZW {back:e} {g:4} {}", say(&at, c + into * (g * half), band, tol)); }
    }
}

/// Every pose's answer at f64, a letter each, to `ZZOUT`: a valid solid is
/// outside at infinity, so `I` is a wrong side whatever the pose.
#[test]
fn zz_truth_review_curved_sign() {
    let tol = Tol::witness(); let band = Band::linear(tol).unwrap(); let eps = tol.eps();
    let draws = env("REVIEW_DRAWS", 20000);
    let lines: Vec<String> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..BODIES.len()).map(|which| s.spawn(move || {
            let mut x = 0x9E37_79B9_7F4A_7C15u64 ^ (which as u64 * 104_729 + 7);
            let mut rnd = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 11) as f64 / (1u64 << 53) as f64 };
            let Some(at) = body::<f64>(which, 1.0, 1.0, tol) else { return format!("{} nobody", BODIES[which]); };
            let mut out = String::new();
            for _ in 0..draws {
                let frames = topo::test_support::edge_frames(&at, &[rnd()], band);
                let f = &frames[(rnd() * frames.len() as f64) as usize];
                // a face's crossing at a distance about 1 or 10 bands from the edge, or
                // anywhere between, and the ray at an angle to the edge from 1e-6 to 1
                let mut far = || { let k = match (rnd() * 4.0) as usize { 0 => 1.0 + 0.4 * (rnd() - 0.5), 1 => 10.0 + 2.0 * (rnd() - 0.5), 2 => 14.0 * rnd(), _ => 40.0 * rnd() }; (if rnd() < 0.5 { -k } else { k }) * eps };
                let (a, b) = (far(), far());
                let mut slope = || 10f64.powf(-6.0 * rnd()) * if rnd() < 0.5 { -1.0 } else { 1.0 };
                let (sa, sb) = (slope(), slope());
                let tau = f.normal.cross(f.into);
                let n = (tau + f.normal * sa + f.into * sb).normalize();
                let q = f.point + f.normal * a + f.into * b;
                let r = read(&at, f.face, q, n, band);
                out.push(match r.side { Some(true) => 'I', Some(false) => 'O', None => 'R' });
            }
            format!("{} {out}", BODIES[which].replace(' ', "_"))
        })).collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    for l in &lines { let (name, o) = l.split_once(' ').unwrap(); println!("ZT {name} O {} I {} R {}", o.matches('O').count(), o.matches('I').count(), o.matches('R').count()); }
    if let Ok(p) = std::env::var("ZZOUT") { std::fs::write(p, lines.join("\n")).unwrap(); }
}
