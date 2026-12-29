//! REVIEW 12243: elbows and rounded rods cut on one side and united again.
//! Every volume is held to quadratures done here. Prints one line a case, to
//! compare trees by. `REV_SET` picks a set of cases.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::{FRAC_PI_2, PI};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::test_support::{brick, finished, revolved_about_y};
use sweep::{ExtrudeSide, Extrusion, PathLeg, Revolution, RevolveAxis, extrude, path_sweep};
use topo::{AtRestBody, BooleanError, BooleanResult};

type Frame = RigidMotion<f64>;
type Solid = AtRestBody<f64>;

fn tol() -> Tol {
    Tol::witness()
}
fn shift(x: f64, y: f64, z: f64) -> Frame {
    Frame::world_at(Point3::new(x, y, z)).unwrap()
}
fn turn(axis: UnitVec3<f64>, by: f64) -> Frame {
    Frame::rotation(axis, by).unwrap()
}
fn moved(body: &Solid, by: Frame) -> Solid {
    body.clone().moved_by(&topo::Isometry::Proper(by), tol()).unwrap()
}

#[derive(Clone, Copy, Debug)]
struct Elbow {
    r: f64,
    ring: f64,
    angle: f64,
    split: f64,
}

/// `n·(x, y) > c`, over `[ring − below, …]` to the plane through the bend's axis at `bent`,
/// leaning the cut's normal `lean` out of the bend's plane.
#[derive(Clone, Copy, Debug)]
struct Notch {
    lean: f64,
    c: f64,
    below: f64,
    bent: f64,
}

impl Elbow {
    fn body(self) -> Solid {
        let at = |a: f64| (Point2::new(self.r * a.cos(), self.r * a.sin()), 1.0);
        let section = Profile::new(
            SketchPlane::xy(),
            vec![bulge_loop(vec![at(self.split), at(self.split + PI)])],
        )
        .validate(tol())
        .unwrap();
        let axis = RevolveAxis { origin: Point2::new(self.ring, 0.0), dir: Vec2::new(0.0, 1.0) };
        let legs = [PathLeg::Line { length: self.ring }, PathLeg::Turn { axis, angle: self.angle }];
        path_sweep(&section, &legs, tol()).unwrap().body
    }
    fn whole(self) -> f64 {
        PI * self.r * self.r * self.ring * (1.0 + self.angle)
    }
    /// `∫∫ (ring − s)` over the section's part past the cut at the turn `t`,
    /// and the straight's area: midpoint sums over the section's angle.
    fn held(self, n: Notch) -> f64 {
        let r = self.r;
        // Over `m·q > d` of the disc: its area, and its first moment along `m`.
        let part = |d: f64| {
            let d = d.clamp(-r, r);
            let root = (r * r - d * d).max(0.0).sqrt();
            (r * r * (d / r).acos() - d * root, 2.0 / 3.0 * root.powi(3))
        };
        let (nx, ny) = (n.lean.cos(), n.lean.sin());
        let straight = part(n.c).0 * n.below;
        let steps = 20_000_u32;
        let h = n.bent / f64::from(steps);
        let bend: f64 = (0..steps)
            .map(|i| {
                let t = (f64::from(i) + 0.5) * h;
                let (ms, my) = (nx * t.cos(), ny);
                let size = ms.hypot(my);
                let d = (n.c - nx * self.ring * (1.0 - t.cos())) / size;
                let (area, moment) = part(d);
                self.ring * area - moment * ms / size
            })
            .sum();
        straight + bend * h
    }
    fn tool(self, n: Notch) -> Result<Solid, String> {
        // A wedge in x, z between the two end planes, met with a half space.
        let tip = |x: f64| self.ring + (self.ring - x) * n.bent.tan();
        let (far, near) = (0.95 * self.ring, 1.6 * self.r);
        let deep = 2.0 * self.r;
        let low = self.ring - n.below;
        let outline = vec![(-near, low), (far, low), (far, tip(far)), (-near, tip(-near))];
        let at = shift(0.0, deep, 0.0).compose(turn(UnitVec3::exact_x(), FRAC_PI_2)).unwrap();
        let outline: Vec<_> = outline.into_iter().map(|(x, z)| (Point2::new(x, z), 0.0)).collect();
        let drawn = Profile::new(SketchPlane::from_frame(at), vec![bulge_loop(outline)]);
        let depth = Extrusion::Distance { depth: 2.0 * deep, side: ExtrudeSide::Along, slide: None };
        let wedge = extrude(&drawn.validate(tol()).unwrap(), depth, tol()).unwrap().body;
        let half = finished(
            "half",
            brick::<f64>((n.c, 200.0), (-200.0, 200.0), (-200.0, 200.0), tol()),
            tol(),
        );
        let half = moved(&half, turn(UnitVec3::exact_z(), n.lean));
        one(topo::intersect(&wedge, &half, tol()))
    }
}

fn short(e: &BooleanError) -> String {
    let s = format!("{e:?}");
    s.chars().take(110).collect()
}
fn one(got: Result<BooleanResult<f64>, BooleanError>) -> Result<Solid, String> {
    match got {
        Ok(BooleanResult::Body(b)) => {
            if let Err(e) = topo::validate_pseudomanifold(&b.body, b.contacts(), tol()) {
                return Err(format!("BAD: tier 3' {e:?}").chars().take(400).collect());
            }
            Ok(b.body)
        }
        Ok(BooleanResult::Empty) => Err("empty".into()),
        Err(e) => Err(short(&e)),
    }
}
/// Valid and of the volume `want`, within `slack` besides.
fn held(got: Result<Solid, String>, want: f64, slack: f64) -> (String, Option<Solid>) {
    let body = match got {
        Ok(b) => b,
        Err(e) => return (e, None),
    };
    if let Err(e) = topo::validate_geometric(&body, tol()) {
        return (format!("BAD: tier 3 {e:?}"), None);
    }
    let v = topo::test_support::pinned_volume("it", &body, tol());
    let off = (v.volume - want).abs();
    let cells = (
        body.solids().count(),
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    );
    let good = off <= v.volume_pad + slack + 1e-8 * want;
    (format!("{} {cells:?}", if good { "ok" } else { "BAD VOLUME" }), Some(body))
}

type Line = Vec<String>;
type Case = Box<dyn Fn() -> Line + Send + Sync>;

fn both(what: &str, a: &Solid, b: &Solid, want: f64, slack: f64, out: &mut Line) -> Option<Solid> {
    let (s, one_) = held(one(topo::union(a, b, tol())), want, slack);
    out.push(format!("{what} ab: {s}"));
    let (s, two) = held(one(topo::union(b, a, tol())), want, slack);
    out.push(format!("{what} ba: {s}"));
    one_.or(two)
}

fn unite(name: String, body: Solid, tool: Result<Solid, String>, whole: f64, part: f64, more: u8) -> Line {
    let mut out = vec![name];
    let tool = match tool {
        Ok(t) => t,
        Err(e) => {
            out.push(format!("tool: {e}"));
            return out;
        }
    };
    let (s, cut) = held(one(topo::subtract(&body, &tool, tol())), whole - part, 0.0);
    out.push(format!("cut: {s}"));
    let (s, met) = held(one(topo::intersect(&body, &tool, tol())), part, 0.0);
    out.push(format!("met: {s}"));
    let (Some(cut), Some(met)) = (cut, met) else { return out };
    if more == 1 {
        // The piece moved a few ε: refused, or the elbow's volume.
        let e = tol().eps();
        for k in [0.5, 2.0, 5.0, 11.0, 20.0] {
            for (d, x, y, z) in [("x", 1.0, 0.0, 0.0), ("-x", -1.0, 0.0, 0.0), ("y", 0.0, 1.0, 0.0), ("z", 0.0, 0.0, 1.0)] {
                let by = shift(x * k * e, y * k * e, z * k * e);
                both(&format!("{k}e {d}"), &cut, &moved(&met, by), whole, 40.0 * e, &mut out);
            }
        }
        return out;
    }
    let united = both("union", &cut, &met, whole, 0.0, &mut out);
    let Some(united) = united else { return out };
    if more == 2 {
        for (what, a, b, want) in [
            ("cut-met", &cut, &met, whole - part),
            ("met-cut", &met, &cut, part),
            ("united-met", &united, &met, whole - part),
            ("united-cut", &united, &cut, part),
            ("united-tool", &united, &tool, whole - part),
        ] {
            let (s, _) = held(one(topo::subtract(a, b, tol())), want, 0.0);
            out.push(format!("{what}: {s}"));
        }
        let (s, _) = held(one(topo::union(&united, &met, tol())), whole, 0.0);
        out.push(format!("united+met: {s}"));
        let (s, _) = held(one(topo::union(&united, &body, tol())), whole, 0.0);
        out.push(format!("united+body: {s}"));
    }
    out
}

fn cases(set: &str) -> Vec<Case> {
    let mut all: Vec<Case> = Vec::new();
    let base = Elbow { r: 0.25, ring: 1.0, angle: 1.0, split: 0.0 };
    let n = |lean: f64, c: f64, below: f64, bent: f64| Notch { lean, c, below, bent };
    let mut add = |e: Elbow, k: Notch, more: u8| {
        all.push(Box::new(move || {
            unite(format!("{e:?} {k:?} {more}"), e.body(), e.tool(k), e.whole(), e.held(k), more)
        }));
    };
    match set {
        "sizes" => {
            for c in [-0.2, -0.1, 0.02, 0.1, 0.2, 0.24] {
                add(base, n(0.0, c, 0.2, 0.2), 0);
                add(base, n(PI, c, 0.2, 0.2), 0);
            }
            for (below, bent) in [(0.5, 0.05), (0.05, 0.5), (0.2, 0.8)] {
                add(base, n(0.0, 0.1, below, bent), 0);
                add(base, n(PI, 0.1, below, bent), 0);
            }
            for lean in [0.3, 1.0, 1.4, 2.0, 2.8, -0.7] {
                add(base, n(lean, 0.1, 0.2, 0.2), 0);
            }
            for e in [
                Elbow { r: 0.25, ring: 0.3, ..base },
                Elbow { r: 0.05, ..base },
                Elbow { angle: 2.5, split: 1.1, ..base },
                Elbow { r: 2.5, ring: 40.0, ..base },
            ] {
                let b = if e.ring < 0.5 { 0.05 } else { 0.2 };
                add(e, n(0.0, 0.4 * e.r, b * e.ring, b), 0);
                add(e, n(PI, 0.4 * e.r, b * e.ring, b), 0);
            }
        }
        "big" => {
            for bent in [0.5, 0.65, 0.8] {
                add(base, n(0.0, 0.1, 0.2, bent), 0);
            }
            for side in [0.0, PI, 0.7] {
                add(Elbow { r: 2.5, ring: 40.0, ..base }, n(side, 1.0, 8.0, 0.2), 0);
                add(Elbow { r: 2.5, ring: 10.0, ..base }, n(side, 1.0, 2.0, 0.2), 0);
            }
        }
        "moved" => {
            add(base, n(0.0, 0.1, 0.2, 0.2), 1);
            add(base, n(PI, 0.1, 0.2, 0.2), 1);
        }
        "chain" => {
            add(base, n(0.0, 0.1, 0.2, 0.2), 2);
            add(base, n(PI, 0.1, 0.2, 0.2), 2);
            add(base, n(1.4, 0.1, 0.2, 0.2), 2);
            // Notched on both sides; the pieces go back in each order.
            all.push(Box::new(move || {
                let (e, body) = (base, base.body());
                let ks = [n(0.0, 0.1, 0.2, 0.2), n(PI, 0.1, 0.15, 0.3)];
                let mut out = vec!["two notches".to_owned()];
                let [t0, t1] = ks.map(|k| e.tool(k).unwrap());
                let [h0, h1] = ks.map(|k| e.held(k));
                let m0 = one(topo::intersect(&body, &t0, tol())).unwrap();
                let m1 = one(topo::intersect(&body, &t1, tol())).unwrap();
                let rest = one(topo::subtract(&body, &t0, tol())).and_then(|b| one(topo::subtract(&b, &t1, tol())));
                let (s, rest) = held(rest, e.whole() - h0 - h1, 0.0);
                out.push(format!("rest: {s}"));
                let Some(rest) = rest else { return out };
                for (what, a, ha, b) in [("0 then 1", &m0, h0, &m1), ("1 then 0", &m1, h1, &m0)] {
                    let want = e.whole() - h0 - h1 + ha;
                    if let Some(u) = both(what, &rest, a, want, 0.0, &mut out) {
                        both(&format!("{what}, last"), &u, b, e.whole(), 0.0, &mut out);
                    }
                }
                out
            }));
        }
        // Rods with rounded rims, cut by a plane along the axis, `u` a rounding.
        "rods" => {
            for (u, c) in [(0.25, 0.3), (0.25, 0.6), (0.25, 0.7), (0.4, 0.3), (0.4, 0.5), (0.1, 0.85), (0.25, 0.9)] {
                all.push(Box::new(move || {
                    let p = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
                    let rod = revolved_about_y(
                        vec![p(0.0, -1.0, 0.0), p(1.0, -1.0, 0.0), p(1.0, 0.0, (PI / 8.0).tan()), p(1.0 - u, u, 0.0), p(0.0, u, 0.0)],
                        Revolution::Full,
                        tol(),
                    );
                    let rod = finished("the rod", rod, tol());
                    let far = |r: f64| if r <= c { 0.0 } else { r * r * (c / r).acos() - c * (r * r - c * c).sqrt() };
                    let top = |f: &dyn Fn(f64) -> f64| {
                        let steps = 200_000_u32;
                        let h = FRAC_PI_2 / f64::from(steps);
                        (0..steps).map(|i| {
                            let a = (f64::from(i) + 0.5) * h;
                            f(1.0 - u + u * a.cos()) * u * a.cos() * h
                        }).sum::<f64>()
                    };
                    let whole = PI + top(&|r| PI * r * r);
                    let part = far(1.0) + top(&far);
                    let tool = finished("tool", brick::<f64>((c, 9.0), (-9.0, 9.0), (-9.0, 9.0), tol()), tol());
                    unite(format!("rod rounded {u} cut at {c}"), rod, Ok(tool), whole, part, 2)
                }));
            }
        }
        _ => panic!("no set {set}"),
    }
    all
}

fn run(set: &str) {
    let all = cases(set);
    let next = AtomicUsize::new(0);
    let said = Mutex::new(vec![Vec::new(); all.len()]);
    std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(case) = all.get(i) else { return };
                let at = std::time::Instant::now();
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(case))
                    .unwrap_or_else(|e| vec![format!("case {i} PANIC {:?}", e.downcast_ref::<String>())]);
                eprintln!("TIME {set} {i} {:.1}", at.elapsed().as_secs_f64());
                said.lock().unwrap()[i] = got;
            });
        }
    });
    let said = said.into_inner().unwrap();
    for case in &said {
        println!("CASE {}", case[0]);
        for line in &case[1..] {
            println!("   {line}");
        }
    }
    assert!(!said.iter().flatten().any(|l| l.contains("BAD")), "a wrong body");
}

#[test]
fn sizes() {
    run("sizes");
}
#[test]
fn big() {
    run("big");
}
#[test]
fn moved_by_eps() {
    run("moved");
}
#[test]
fn chained() {
    run("chain");
}
#[test]
fn rods() {
    run("rods");
}
