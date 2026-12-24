//! Reviewer's bodies for PR 10733: pegs in a ring with a rounded top, read by
//! the glue door in both orders. Prints, asserts nothing: run on head and base.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use geom::SurfaceKind::{Plane, Torus};
use geom_core::{Point2, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{extruded, finished, revolved_about_y};
use topo::AtRestBody;
use topo::boolean::RimDoor;

type Outline = Vec<(f64, f64, f64)>;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        self.r(a.ln(), b.ln()).exp()
    }
}

fn ring(r: f64) -> AtRestBody<f64> {
    ring_of(r, Revolution::Full)
}

fn ring_of(r: f64, rev: Revolution<f64>) -> AtRestBody<f64> {
    let q = (PI / 8.0).tan();
    finished(
        "ring",
        revolved_about_y(
            vec![
                (Point2::new(r, -0.5 * r), 0.0),
                (Point2::new(1.5 * r, -0.5 * r), q),
                (Point2::new(r, 0.0), 0.0),
            ],
            rev,
            Tol::witness(),
        ),
        Tol::witness(),
    )
}

/// The peg over `outline`, in units of `r`, its top leaning by `lean` about
/// an axis at `about` in the ring's top.
fn peg(r: f64, outline: &Outline, lean: f64, about: f64) -> Option<AtRestBody<f64>> {
    let up0 = Vec3::unit_y();
    let ax = Vec3::new(about.cos(), 0.0, about.sin());
    let up = up0 * lean.cos() + ax.cross(up0) * lean.sin();
    let foot = geom_core::Point3::origin() - up * r;
    let pts: Vec<_> = outline.iter().map(|&(x, y, b)| (Point2::new(r * x, r * y), b)).collect();
    std::panic::catch_unwind(|| {
        let frame = geom_core::RigidMotion::squared(foot, up, ax);
        finished(
            "peg",
            extruded(
                profile::SketchPlane::from_frame(frame),
                vec![profile::test_support::bulge_loop(pts.clone())],
                r,
                Tol::witness(),
            ),
            Tol::witness(),
        )
    })
    .ok()
}

/// Whether the outline holds `(x, y)`: the chords' winding, turned by each
/// arc's segment.
fn holds(o: &Outline, x: f64, y: f64) -> bool {
    let mut inside = false;
    for i in 0..o.len() {
        let (x0, y0, b) = o[i];
        let (x1, y1, _) = o[(i + 1) % o.len()];
        if (y0 > y) != (y1 > y) && x < x0 + (y - y0) / (y1 - y0) * (x1 - x0) {
            inside = !inside;
        }
        if b != 0.0 {
            let (dx, dy) = (x1 - x0, y1 - y0);
            let l = dx.hypot(dy);
            let side = (dx * (y - y0) - dy * (x - x0)) / l;
            let h = b * l / 2.0;
            let rad = l * (1.0 + b * b) / (4.0 * b.abs());
            // The arc bulges to the right for a positive bulge.
            let (nx, ny) = (dy / l * b.signum(), -dx / l * b.signum());
            let (cx, cy) = (
                (x0 + x1) / 2.0 + nx * (h.abs() - rad),
                (y0 + y1) / 2.0 + ny * (h.abs() - rad),
            );
            if side * b < 0.0 && (x - cx).hypot(y - cy) < rad {
                inside = !inside;
            }
        }
    }
    inside
}

/// Whether the outline runs over the rim off `[a0, a1]`, sampled at points a
/// good way from the arc's ends.
fn over(o: &Outline, a0: f64, a1: f64) -> usize {
    let n = 4000;
    (1..n)
        .filter(|&i| {
            let t = a1 + (a0 + TAU - a1) * f64::from(i) / f64::from(n);
            holds(o, t.cos(), t.sin())
        })
        .count()
}

fn read(a: &AtRestBody<f64>, b: &AtRestBody<f64>, kinds: (geom::SurfaceKind, geom::SurfaceKind)) -> String {
    let rows = topo::boolean::rim_door(a, b, Tol::witness());
    let mut v: Vec<String> = rows.iter().filter(|(k, _)| *k == kinds).map(|(_, d)| format!("{d:?}")).collect();
    v.dedup();
    v.join("+")
}

fn union(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> String {
    match topo::union(a, b, Tol::witness()) {
        Ok(topo::BooleanResult::Body(bb)) => {
            let ok = topo::validate_geometric(&bb.body, Tol::witness()).is_ok();
            format!("BUILT solids {} tier 3 {ok}", bb.body.solids().count())
        }
        Ok(o) => format!("OTHER {o:?}"),
        Err(e) => format!("REFUSED {:?}: {e}", e.kind()),
    }
}

/// A half collar with a rounded top in whose bore a T stands: a half-round
/// nose, and a bar behind it that runs out over the collar's own circle.
#[test]
fn rv_half_collar() {
    std::panic::set_hook(Box::new(|_| {}));
    let eps = Tol::witness().eps();
    for r in [1e-4, 5e-3, 0.05] {
        for bar in [1.5, 5.0, 40.0] {
            let o: Outline = vec![
                (1.0, 0.0, b_of(180.0)),
                (-1.0, 0.0, 0.0),
                (-0.5, -0.4, 0.0),
                (-bar, -0.4, 0.0),
                (-bar, -0.8, 0.0),
                (bar, -0.8, 0.0),
                (bar, -0.4, 0.0),
                (0.5, -0.4, 0.0),
            ];
            let c = ring_of(r, Revolution::Partial(PI));
            for lean in [0.0, 0.25, 0.8] {
                // `about` is the local x axis' own turn, so 0 keeps the T on
                // the collar; the lean is about that axis, the bar's own, or
                // about the way across it.
                let Some(p) = peg_axis(r, &o, lean * eps / r) else {
                    println!("collar r {r:e} bar {bar} no peg");
                    continue;
                };
                println!(
                    "collar r {r:e} bar {bar} lean {lean} eps: door {} / {}\n    {}\n    {}",
                    read(&c, &p, (Torus, Plane)),
                    read(&p, &c, (Plane, Torus)),
                    union(&c, &p),
                    union(&p, &c)
                );
            }
        }
    }
}

/// As [`rv_half_collar`], over leans and bars, a line each.
#[test]
fn rv_collar_scan() {
    std::panic::set_hook(Box::new(|_| {}));
    let eps = Tol::witness().eps();
    let r = 5e-3;
    let c = ring_of(r, Revolution::Partial(PI));
    let short = |s: String| s.chars().take(60).collect::<String>();
    for bar in [1.5, 3.0, 10.0, 40.0, 180.0] {
        for (y0, y1) in [(-0.4, -0.8), (-0.05, -0.99), (-0.4, -0.999)] {
            let o: Outline = vec![
                (1.0, 0.0, b_of(180.0)),
                (-1.0, 0.0, 0.0),
                (-0.5, y0, 0.0),
                (-bar, y0, 0.0),
                (-bar, y1, 0.0),
                (bar, y1, 0.0),
                (bar, y0, 0.0),
                (0.5, y0, 0.0),
            ];
            for lean in [0.05, 0.3, 0.4, 0.47] {
                let Some(p) = peg_axis(r, &o, lean * eps / r) else { continue };
                println!(
                    "scan bar {bar} y {y0} {y1} lean {lean}: {} / {} | {} | {}",
                    read(&c, &p, (Torus, Plane)),
                    read(&p, &c, (Plane, Torus)),
                    short(union(&c, &p)),
                    short(union(&p, &c))
                );
            }
        }
    }
}

/// [`peg`] leaning about the way across its local x axis.
fn peg_axis(r: f64, outline: &Outline, lean: f64) -> Option<AtRestBody<f64>> {
    let up = Vec3::new(lean.sin(), lean.cos(), 0.0);
    let ax = Vec3::new(lean.cos(), -lean.sin(), 0.0);
    let foot = geom_core::Point3::origin() - up * r;
    let pts: Vec<_> = outline.iter().map(|&(x, y, b)| (Point2::new(r * x, r * y), b)).collect();
    std::panic::catch_unwind(|| {
        finished(
            "T",
            extruded(
                profile::SketchPlane::from_frame(geom_core::RigidMotion::squared(foot, up, ax)),
                vec![profile::test_support::bulge_loop(pts.clone())],
                r,
                Tol::witness(),
            ),
            Tol::witness(),
        )
    })
    .ok()
}

fn on(deg: f64) -> (f64, f64) {
    (deg.to_radians().cos(), deg.to_radians().sin())
}

fn b_of(deg: f64) -> f64 {
    (deg.to_radians() / 4.0).tan()
}

#[test]
fn rv_everyday() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut shapes: Vec<(&str, Outline, f64, f64)> = Vec::new();
    let arc = |a0: f64, a1: f64| {
        let (p, q) = (on(a0), on(a1));
        ((p.0, p.1, b_of(a1 - a0)), q)
    };
    // A D pin.
    let (s, e) = arc(-140.0, 140.0);
    shapes.push(("D pin", vec![s, (e.0, e.1, 0.0)], -140.0, 140.0));
    // A pin with a keyway.
    let w: f64 = 0.2;
    let k = w.asin().to_degrees();
    let (s, e) = arc(k, 360.0 - k);
    shapes.push(("keyway pin", vec![s, (e.0, e.1, 0.0), (0.5, -w, 0.0), (0.5, w, 0.0)], k, 360.0 - k));
    // A pin with a key that stands out over the rim.
    shapes.push(("keyed pin", vec![s, (e.0, e.1, 0.0), (1.4, -w, 0.0), (1.4, w, 0.0)], k, 360.0 - k));
    // A slot's end: its sides tangent to the rim.
    let (s, e) = arc(90.0, 270.0);
    shapes.push(("stadium", vec![s, (e.0, e.1, 0.0), (4.0, -1.0, 1.0), (4.0, 1.0, 0.0)], 90.0, 270.0));
    // A flank tangent to the rim at one end, the drop shape of a cam.
    let c = (1.0_f64 / 3.0).acos().to_degrees();
    let (s, e) = arc(c, 360.0 - c);
    shapes.push(("tear drop", vec![s, (e.0, e.1, 0.0), (3.0, 0.0, 0.0)], c, 360.0 - c));
    // The pin's rim rounded into the keyway by fillets tangent to the rim from inside.
    for f in [0.05_f64, 0.3] {
        // Fillet of radius f inside the unit circle, tangent at angle a.
        let a = ((w + f) / (1.0 - f)).asin();
        let (px, py) = (a.cos(), a.sin());
        let (cx, cy) = ((1.0 - f) * a.cos(), w + f);
        let turn = PI / 2.0 + a;
        let ad = a.to_degrees();
        let (s, e) = arc(ad, 360.0 - ad);
        let b = (turn / 4.0).tan();
        let _ = (px, py, cy);
        shapes.push(("filleted keyway", vec![s, (e.0, e.1, b), (cx, -w, 0.0), (0.3, -w, 0.0), (0.3, w, 0.0), (cx, w, b)], ad, 360.0 - ad));
    }
    // A plate whose other round corner is a circle of nearly the rim's own size beside it.
    for d in [1e-3, 1e-2] {
        let (s, e) = arc(20.0, 340.0);
        let bu = -b_of(320.0 - 720.0 * d).recip();
        let _ = bu;
        shapes.push(("near arc", vec![s, (e.0, e.1, b_of(40.0) * (1.0 - d))], 20.0, 340.0));
        shapes.push(("near arc out", vec![s, (e.0, e.1, b_of(40.0) * (1.0 + d))], 20.0, 340.0));
    }
    for r in [5e-6, 1e-4, 5e-3, 0.2] {
        let ring = ring(r);
        for lean in [0.0, 0.3e-9 / r] {
            for (what, o, a0, a1) in &shapes {
                let n = over(o, a0.to_radians(), a1.to_radians());
                let Some(p) = peg(r, o, lean, 0.7) else {
                    println!("everyday r {r:e} lean {lean:e} {what}: no peg");
                    continue;
                };
                println!(
                    "everyday r {r:e} lean {lean:e} {what} over {n}: {} / {}",
                    read(&ring, &p, (Torus, Plane)),
                    read(&p, &ring, (Plane, Torus))
                );
            }
        }
    }
}

#[test]
fn rv_random() {
    std::panic::set_hook(Box::new(|_| {}));
    let secs: u64 = std::env::var("RV_SECS").map_or(50, |v| v.parse().unwrap());
    let seed: u64 = std::env::var("RV_SEED").map_or(1, |v| v.parse().unwrap());
    let eps = Tol::witness().eps();
    let mut g = Rng(seed.wrapping_mul(0x1234_5678_9ABC_DEF1));
    let from = std::time::Instant::now();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut n = 0;
    let last: u32 = std::env::var("RV_LAST").map_or(u32::MAX, |v| v.parse().unwrap());
    let half = std::env::var("RV_HALF").is_ok();
    while from.elapsed().as_secs() < secs && n < last {
        n += 1;
        let r = g.log(5e-6_f64.max(3e3 * eps), 1.0);
        let a0 = g.r(0.0, 360.0);
        let a1 = a0 + g.r(15.0, 345.0);
        let (p, q) = (on(a0), on(a1));
        let mut o = vec![(p.0, p.1, b_of(a1 - a0))];
        let far = (1.0 / r).min(1e5);
        let b = |g: &mut Rng| match (g.u() * 4.0) as usize {
            0 => 0.0,
            1 => g.r(-0.9, 0.9),
            2 => (if g.u() < 0.5 { -1.0 } else { 1.0 }) * g.log(1e-6, 0.5),
            _ => 0.0,
        };
        let bb = b(&mut g);
        o.push((q.0, q.1, bb));
        let m = (g.u() * 4.0) as usize;
        for i in 0..m {
            // Down the way back round, at a radius of its own.
            let t = (a1 + (360.0 + a0 - a1) * (i as f64 + g.r(0.1, 0.9)) / m as f64).to_radians();
            let rad = match (g.u() * 4.0) as usize {
                0 => g.r(0.1, 0.99),
                1 => 1.0 + g.log(1e-4, 1.0),
                2 => 1.0 - g.log(1e-4, 0.5),
                _ => g.log(1.0, far),
            };
            let bb = b(&mut g);
            o.push((rad * t.cos(), rad * t.sin(), bb));
        }
        let lean = g.r(0.0, 0.9) * (eps / r).min(1e-2);
        let about = g.r(0.0, TAU);
        let about = if half { a0.to_radians() } else { about };
        let Some(peg) = peg(r, &o, lean, about) else {
            *tally.entry("no peg".into()).or_default() += 1;
            continue;
        };
        let (ring, about) = if half {
            let turn = (a1 - a0).to_radians();
            let _ = about;
            (ring_of(r, Revolution::Partial(turn)), a0.to_radians())
        } else {
            (ring(r), about)
        };
        let (x, y) = (
            read(&ring, &peg, (Torus, Plane)),
            read(&peg, &ring, (Plane, Torus)),
        );
        // `over` samples stretches down to 1/4000 of the way back.
        let k = over(&o, a0.to_radians(), a1.to_radians());
        let j = format!("{:?}", RimDoor::Junction);
        let class = if k > 8 { "over" } else if k == 0 { "clear" } else { "little" };
        *tally.entry(format!("{class}: {x} / {y}")).or_default() += 1;
        println!("draw {n} {class} {x} / {y}");
        if std::env::var("RV_UNION").is_ok_and(|v| v.split(',').any(|k| k == n.to_string())) {
            println!("UNION n {n} r {r:e} lean*r/eps {:.3} arc {a0} {a1} {o:?}", lean * r / eps);
            for (a, b) in [(&ring, &peg), (&peg, &ring)] {
                println!("UNION n {n}: {}", union(a, b));
            }
        }
        if !half && (x != y || (k > 8 && x == j)) {
            println!("{} n {n} r {r:e} lean {lean:e} about {about} over {k}: {x} / {y} arc {a0} {a1} {o:?}", if x != y { "ORDER" } else { "WRONG" });
        }
    }
    println!("random eps {eps:e}: {n} draws {tally:#?}");
}
