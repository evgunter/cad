//! Review of PR 11884: a slid arc profile against its leaned twin.
//! `review_11884_slide <seed> <seconds>`
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    missing_docs
)]
use geom_core::{Point2, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::{ExtrudeSide, Extrusion, extrude};
struct Rng(u64);
impl Rng {
    fn new(s: u64) -> Self {
        let mut r = Rng(s.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        for _ in 0..8 {
            r.u();
        }
        r
    }
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn l(&mut self, a: f64, b: f64) -> f64 {
        self.r(a.ln(), b.ln()).exp()
    }
    fn n(&mut self, k: usize) -> usize {
        (self.u() * k as f64) as usize % k
    }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v * (1.0 / n);
            }
        }
    }
}
type L = Vec<(f64, f64, f64)>;
fn shapes() -> Vec<(&'static str, Vec<L>, f64)> {
    use std::f64::consts::PI;
    let q = 0.5f64.sqrt();
    let t = 22.5f64.to_radians().tan();
    let slab: L = vec![
        (-3.0, -3.0, 0.0),
        (3.0, -3.0, 0.0),
        (3.0, 3.0, 0.0),
        (-3.0, 3.0, 0.0),
    ];
    let ob: L = vec![
        (-1.0, -0.5, 0.0),
        (1.0, -0.5, 1.0),
        (1.0, 0.5, 0.0),
        (-1.0, 0.5, 1.0),
    ];
    let c = |r: f64| -> L { vec![(r, 0.0, 1.0), (-r, 0.0, 1.0)] };
    vec![
        ("disc", vec![c(1.0)], PI),
        (
            "lens",
            vec![vec![(0.0, -q, t), (0.0, q, t)]],
            PI / 2.0 - 1.0,
        ),
        ("obround", vec![ob.clone()], 2.0 + PI / 4.0),
        ("slot", vec![slab.clone(), ob], 34.0 - PI / 4.0),
        ("ring", vec![c(1.0), c(0.6)], 0.64 * PI),
        ("bored", vec![slab, c(1.0)], 36.0 - PI),
        (
            "half disc",
            vec![vec![(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)]],
            PI / 2.0,
        ),
        ("moon", vec![vec![(0.0, -1.0, 1.0), (0.0, 1.0, -0.5)]], {
            let th = 4.0 * 0.5f64.atan();
            let r = 1.0 / (th / 2.0).sin();
            PI / 2.0 - 0.5 * r * r * (th - th.sin())
        }),
    ]
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (seed, secs) = (a[1].parse::<u64>().unwrap(), a[2].parse::<u64>().unwrap());
    let tol = Tol::witness();
    let eps = tol.eps();
    if std::env::var("LOUD").is_err() {
        std::panic::set_hook(Box::new(|_| {}));
    }
    let until = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    let all = shapes();
    let mut tally: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut note = |k: String, w: String| {
        let e = tally.entry(k).or_insert((0, w));
        e.0 += 1;
    };
    let mut pose = 0;
    while std::time::Instant::now() < until {
        pose += 1;
        let id = std::env::var("POSE").map_or(seed * 1_000_000 + pose, |p| p.parse().unwrap());
        if std::env::var("POSE").is_ok() && pose > 1 {
            break;
        }
        if pose > std::env::var("COUNT").map_or(u64::MAX, |c| c.parse().unwrap()) {
            break;
        }
        let rng = &mut Rng::new(id);
        let (name, loops, area) = &all[rng.n(all.len())];
        let depth = [1.0, rng.l(0.05, 5.0)][rng.n(2)];
        let size = [
            0.0,
            rng.l(1e-10, 1e-6),
            rng.l(1e-6, 1e-2),
            rng.r(0.01, 2.0),
            rng.r(0.01, 2.0),
            rng.r(2.0, 40.0),
        ][rng.n(6)]
            * depth;
        let az = [0.0, 1.5707963267948966, rng.r(0.0, 6.28)][rng.n(3)];
        let slide = Vec2::new(size * az.cos(), size * az.sin());
        let side = [ExtrudeSide::Along, ExtrudeSide::Against][rng.n(2)];
        let sign = if side == ExtrudeSide::Along {
            1.0
        } else {
            -1.0
        };
        let m = if rng.n(3) == 0 {
            geom_core::RigidMotion::<f64>::identity()
        } else {
            let d = geom_core::UnitVec3::along(rng.dir());
            let o = rng.dir() * 2.0;
            geom_core::RigidMotion::rotation_then_translation(d, rng.r(-3.0, 3.0), o).unwrap()
        };
        let profile = || {
            Profile::new(
                SketchPlane::from_frame(m),
                loops
                    .iter()
                    .map(|lp| {
                        bulge_loop(lp.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect())
                    })
                    .collect(),
            )
            .validate(tol)
            .unwrap()
        };
        let v = m.transform_vec(Vec3::new(slide.x, slide.y, sign * depth));
        let what = format!("#{id} {name} depth {depth} slide {slide:?} {side:?}");
        let vp = profile();
        let run = |e| catch_unwind(AssertUnwindSafe(|| extrude(&vp, e, tol)));
        let (s, l) = (
            run(Extrusion::Distance {
                depth,
                side,
                slide: Some(slide),
            }),
            run(Extrusion::Vector(v)),
        );
        let steep = if size == 0.0 {
            "none"
        } else if size / depth < 1e-6 {
            "tiny"
        } else if size / depth < 1e-2 {
            "slight"
        } else if size / depth < 2.0 {
            "lean"
        } else {
            "flat"
        };
        match (s, l) {
            (Err(_), _) | (_, Err(_)) => note("PANIC".into(), what),
            (Ok(Err(e)), Ok(Err(f))) => {
                let (e, f) = (format!("{e}"), format!("{f}"));
                note(format!("both refuse [{steep}]"), format!("{what}: {e}"));
                if e != f {
                    note("refusals differ".into(), format!("{what}: {e} // {f}"));
                }
            }
            (Ok(Err(e)), Ok(Ok(_))) => note(
                format!("ONLY THE SLID ONE REFUSES [{steep}]"),
                format!("{what}: {e}"),
            ),
            (Ok(Ok(_)), Ok(Err(e))) => note(
                format!("ONLY THE LEANED ONE REFUSES [{steep}]"),
                format!("{what}: {e}"),
            ),
            (Ok(Ok(s)), Ok(Ok(l))) => {
                let read = |b: &sweep::Extruded<f64>| {
                    let kinds: Vec<_> = b
                        .body
                        .faces()
                        .map(|(f, _)| b.body.face_surface(f).unwrap().kind())
                        .collect();
                    let names: Vec<Vec<String>> = b
                        .walls
                        .iter()
                        .map(|lp| {
                            lp.iter()
                                .map(|w| {
                                    format!("{:?}", b.body.face_surface(w.face).unwrap().kind())
                                })
                                .collect()
                        })
                        .collect();
                    (
                        kinds,
                        names,
                        (b.body.edges().count(), b.body.vertices().count()),
                        b.reversed,
                    )
                };
                if read(&s) != read(&l) {
                    note(
                        format!("DIFFER IN CELLS [{steep}]"),
                        format!("{what}: {:?} // {:?}", read(&s), read(&l)),
                    );
                }
                let ell = read(&s)
                    .0
                    .iter()
                    .filter(|k| format!("{k:?}") == "EllipticCylinder")
                    .count();
                note(format!("[{steep}] elliptic {}", ell > 0), what.clone());
                let done = |b: topo::AtRestBody<f64>| {
                    catch_unwind(AssertUnwindSafe(|| {
                        topo::take::<f64>(&std::sync::Arc::new(b), tol)
                    }))
                };
                match (done(s.body), done(l.body)) {
                    (Ok(Ok(s)), Ok(Ok(l))) => {
                        let mass = |b: &topo::AtRestBody<f64>| {
                            topo::mass_properties(
                                b,
                                tol,
                                topo::test_support::pinned_resolution(tol),
                            )
                            .ok()
                            .map(|m| m.enclosure)
                        };
                        match (mass(&s), mass(&l)) {
                            (Some(x), Some(y)) => {
                                let pad = x.volume_pad
                                    + y.volume_pad
                                    + 1e-12 * (1.0 + area * (depth + size));
                                if (x.volume - area * depth).abs() > pad {
                                    note(
                                        format!("VOLUME [{steep}]"),
                                        format!(
                                            "{what}: {} want {} pad {pad:e}",
                                            x.volume,
                                            area * depth
                                        ),
                                    );
                                }
                                if (x.volume - y.volume).abs() > pad
                                    || (x.surface_area - y.surface_area).abs()
                                        > x.area_pad + y.area_pad + 1e-9 * (1.0 + size)
                                {
                                    note(format!("TWINS' MASS [{steep}]"), what.clone());
                                } else {
                                    note("agree".into(), String::new());
                                }
                            }
                            (x, y) => note(
                                format!("no mass [{steep}] {} {}", x.is_some(), y.is_some()),
                                what.clone(),
                            ),
                        }
                        // A box that cuts both alike.
                        if rng.n(4) == 0 && size / depth < 2.0 {
                            let (cx, cy) = (rng.r(-0.7, 0.7), rng.r(-0.7, 0.7));
                            let h = rng.r(0.2, 0.6);
                            let (x0, y0) = (cx + 0.5 * slide.x, cy + 0.5 * slide.y);
                            let bx = topo::test_support::finished(
                                "t",
                                topo::transform_rigid(
                                    &topo::test_support::finished(
                                        "t",
                                        sweep::test_support::brick::<f64>(
                                            (x0, x0 + 1.3),
                                            (y0, y0 + 1.1),
                                            (
                                                (0.5 * sign - 0.5 * h) * depth,
                                                (0.5 * sign + 0.5 * h) * depth,
                                            ),
                                            tol,
                                        ),
                                        tol,
                                    ),
                                    &m,
                                )
                                .unwrap(),
                                tol,
                            );
                            for op in 0..3 {
                                if std::env::var("LIST").is_ok() && op == 0 {
                                    print!("{id} ");
                                }
                                let go = |b: &topo::AtRestBody<f64>| match catch_unwind(
                                    AssertUnwindSafe(|| match op {
                                        0 => topo::union(b, &bx, tol),
                                        1 => topo::intersect(b, &bx, tol),
                                        _ => topo::subtract(b, &bx, tol),
                                    }),
                                ) {
                                    Err(_) => "PANIC".to_string(),
                                    Ok(Err(e)) => {
                                        let t = format!("{e:?}");
                                        if std::env::var("POSE").is_ok() {
                                            println!(
                                                "op {op}: {}\n  {e}",
                                                t.chars().take(3000).collect::<String>()
                                            );
                                        }
                                        format!(
                                            "refuses {}",
                                            t.chars().take(75).collect::<String>()
                                        )
                                    }
                                    Ok(Ok(topo::BooleanResult::Empty)) => "0.000000".into(),
                                    Ok(Ok(topo::BooleanResult::Body(b))) => mass(&b.body)
                                        .map_or("no mass".into(), |m| format!("{:.6}", m.volume)),
                                };
                                let (p, q) = (go(&s), go(&l));
                                if p == q {
                                    note(
                                        format!(
                                            "box [{steep}]: {}",
                                            if p.starts_with("ref") { &p } else { "same" }
                                        ),
                                        format!("{what} op {op}"),
                                    );
                                } else {
                                    note(
                                        "BOX DIFFERS".into(),
                                        format!("{what} op {op}: {p} // {q}"),
                                    );
                                }
                            }
                        }
                    }
                    (x, y) => {
                        let t = |r: &std::thread::Result<Result<_, _>>| match r {
                            Err(_) => "panic".to_string(),
                            Ok(Ok(_)) => "ok".into(),
                            Ok(Err(e)) => format!("{e:?}").chars().take(200).collect(),
                        };
                        note(
                            format!("AT REST [{steep}] same {}", t(&x) == t(&y)),
                            format!("{what}: {} // {}", t(&x), t(&y)),
                        );
                    }
                }
            }
        }
    }
    println!("== seed {seed} eps {eps:e}: {pose} poses");
    for (k, (n, w)) in tally {
        println!(
            "{n:6} {k}\n         {}",
            w.chars().take(700).collect::<String>()
        );
    }
}
