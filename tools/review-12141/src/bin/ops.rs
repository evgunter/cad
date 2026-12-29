//! Review 12141, claims 6 and 7: operations on cut tori, elbows and others,
//! printed one line each, so that two trees' outputs can be compared.
//! `ops <group>`; the tolerance is `CAD_TOLERANCE_EPS`.
use std::f64::consts::{PI, TAU};
use std::time::Instant;

use geom_core::{Point2, Tol, Vec2, Vec3};
use sweep::test_support::{arc_polygon, ball_poled, brick, disc_of_arcs, revolved_about_y};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::test_support::finished;
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

type B = AtRestBody<f64>;
type Out = Option<B>;

/// `x·cos φ·c + z·sin φ·c + y·s > d`
#[derive(Clone, Copy)]
struct Half {
    n: [f64; 3],
    d: f64,
}

/// The volume of a torus about `y` where every one of `cuts` holds: a sum over
/// the tube's section, the angle at each place in closed form.
fn torus_volume(big: f64, r: f64, cuts: &[Half]) -> f64 {
    let (nt, ns) = (1200, 1200);
    let mut sum = 0.0;
    for i in 0..ns {
        let s = (f64::from(i) + 0.5) / f64::from(ns) * r;
        for j in 0..nt {
            let t = (f64::from(j) + 0.5) / f64::from(nt) * TAU;
            let (rho, y) = (big + s * t.cos(), s * t.sin());
            let mut arcs: Vec<(f64, f64)> = vec![];
            let mut none = false;
            for c in cuts {
                let (flat, phi) = (c.n[0].hypot(c.n[2]), c.n[2].atan2(c.n[0]));
                let k = (c.d - c.n[1] * y) / (rho * flat);
                if k >= 1.0 {
                    none = true;
                } else if k > -1.0 {
                    arcs.push((phi, k.acos()));
                }
            }
            let ang = if none {
                0.0
            } else if arcs.is_empty() {
                TAU
            } else {
                let mut ends: Vec<f64> = arcs
                    .iter()
                    .flat_map(|&(p, w)| [(p - w).rem_euclid(TAU), (p + w).rem_euclid(TAU)])
                    .collect();
                ends.sort_by(f64::total_cmp);
                let mut a = 0.0;
                for k in 0..ends.len() {
                    let (lo, hi) = (
                        ends[k],
                        if k + 1 < ends.len() { ends[k + 1] } else { ends[0] + TAU },
                    );
                    let m = 0.5 * (lo + hi);
                    if arcs.iter().all(|&(p, w)| (m - p).cos() > w.cos()) {
                        a += hi - lo;
                    }
                }
                a
            };
            sum += rho * s * ang;
        }
    }
    sum * (r / f64::from(ns)) * (TAU / f64::from(nt))
}

fn why(e: &BooleanError) -> String {
    let s = format!("{e:?}");
    let s: String = s.chars().filter(|c| *c != '\n').collect();
    s.chars().take(900).collect()
}

struct Run {
    tol: Tol,
    group: String,
}

impl Run {
    fn say(&self, what: &str, got: Result<BooleanResult<f64>, BooleanError>, want: Option<f64>, t: Instant) -> Out {
        let took = t.elapsed().as_secs_f64();
        let head = format!("{}|{what}", self.group);
        match got {
            Ok(BooleanResult::Empty) => {
                let bad = want.is_some_and(|w| w.abs() > 1e-4);
                println!("{head}|EMPTY{}|{took:.2}", if bad { " WRONG" } else { "" });
                None
            }
            Ok(BooleanResult::Body(b)) => {
                let b = b.body;
                let cells = [b.vertices().count(), b.edges().count(), b.faces().count()];
                let v = topo::mass_properties(&b, self.tol, topo::test_support::resolution(1e-5));
                let v = match v {
                    Ok(m) => {
                        let e = m.enclosure;
                        let off = want.map(|w| e.volume - w);
                        let bad = off.is_some_and(|o| o.abs() > 2e-4 + e.volume_pad);
                        format!(
                            "{:.5} ({}){}",
                            e.volume,
                            off.map_or("-".into(), |o| format!("{o:.1e}")),
                            if bad { " WRONG" } else { "" }
                        )
                    }
                    Err(e) => format!("no volume: {e:?}").chars().take(120).collect(),
                };
                println!("{head}|OK {cells:?} {v}|{took:.2}");
                Some(b)
            }
            Err(e) => {
                println!("{head}|REFUSED {}|{took:.2}", why(&e));
                None
            }
        }
    }
    fn union(&self, what: &str, a: &B, b: &B, want: Option<f64>) -> Out {
        let t = Instant::now();
        self.say(what, topo::union(a, b, self.tol), want, t)
    }
    fn less(&self, what: &str, a: &B, b: &B, want: Option<f64>) -> Out {
        let t = Instant::now();
        self.say(what, topo::subtract(a, b, self.tol), want, t)
    }
    fn both(&self, what: &str, a: &B, b: &B, want: Option<f64>) -> Out {
        let t = Instant::now();
        self.say(what, topo::intersect(a, b, self.tol), want, t)
    }
    fn fin(&self, b: Body<f64>) -> B {
        finished("a body", b, self.tol)
    }
    fn torus(&self, big: f64, r: f64, arcs: usize) -> B {
        let ring = arc_polygon(arcs, r, Point2::new(big, 0.0));
        finished("the torus", revolved_about_y(ring, Revolution::Full, self.tol), self.tol)
    }
    fn moved(&self, b: &B, by: [f64; 3]) -> B {
        let m = geom_core::RigidMotion::translation(Vec3::new(by[0], by[1], by[2])).unwrap();
        b.moved_by(&topo::Isometry::Proper(m), self.tol).unwrap()
    }
    fn turned(&self, b: &B, axis: Vec3<f64>, angle: f64) -> B {
        let axis = axis.normalize();
        let m = geom_core::test_support::rigid(&geom_core::Affine3::rotation_about_axis(
            geom_core::Point3::new(0.0, 0.0, 0.0),
            axis,
            angle,
        ), self.tol);
        b.moved_by(&topo::Isometry::Proper(m), self.tol).unwrap()
    }
    /// The brick over `x > d`, turned by `tilt` about `z` and `spin` about `y`.
    fn past(&self, d: f64, tilt: f64, spin: f64, far: f64) -> (B, Half) {
        let b = self.fin(brick::<f64>((d, far), (-far - 0.13, far + 0.17), (-far - 0.11, far + 0.19), self.tol));
        let mut b = b;
        if tilt != 0.0 {
            b = self.turned(&b, Vec3::unit_z(), tilt);
        }
        if spin != 0.0 {
            b = self.turned(&b, Vec3::unit_y(), -spin);
        }
        let n = [tilt.cos() * spin.cos(), tilt.sin(), tilt.cos() * spin.sin()];
        (b, Half { n, d })
    }

    /// Everything two halves can do together.
    fn halves(&self, what: &str, (whole, lo, hi): (&B, &B, &B), (v, vl, vh): (f64, f64, f64), tool: Option<&B>) {
        let u = self.union(&format!("{what} lo+hi"), lo, hi, Some(v));
        self.union(&format!("{what} hi+lo"), hi, lo, Some(v));
        self.less(&format!("{what} lo-hi"), lo, hi, Some(vl));
        self.less(&format!("{what} hi-lo"), hi, lo, Some(vh));
        self.both(&format!("{what} lo*hi"), lo, hi, Some(0.0));
        self.union(&format!("{what} lo+lo"), lo, lo, Some(vl));
        self.both(&format!("{what} hi*hi"), hi, hi, Some(vh));
        self.less(&format!("{what} lo-lo"), lo, lo, Some(0.0));
        self.both(&format!("{what} whole*lo"), whole, lo, Some(vl));
        self.less(&format!("{what} whole-hi"), whole, hi, Some(vl));
        self.union(&format!("{what} whole+lo"), whole, lo, Some(v));
        self.union(&format!("{what} hi+whole"), hi, whole, Some(v));
        if let Some(u) = &u {
            self.less(&format!("{what} (lo+hi)-hi"), u, hi, Some(vl));
            self.both(&format!("{what} (lo+hi)*lo"), u, lo, Some(vl));
            self.union(&format!("{what} (lo+hi)+lo"), u, lo, Some(v));
            self.less(&format!("{what} whole-(lo+hi)"), whole, u, Some(0.0));
        }
        if let Some(t) = tool {
            self.less(&format!("{what} lo-tool"), lo, t, Some(vl));
            self.both(&format!("{what} hi*tool"), hi, t, Some(vh));
            self.less(&format!("{what} hi-tool"), hi, t, Some(0.0));
            if let Some(u) = &u {
                self.less(&format!("{what} (lo+hi)-tool"), u, t, Some(vl));
            }
        }
    }

    fn cut(&self, what: &str, (big, r): (f64, f64), whole: &B, d: f64, tilt: f64, spin: f64) {
        let (tool, h) = self.past(d, tilt, spin, 4.0 * (big + r));
        let v = 2.0 * PI * PI * big * r * r;
        let vh = torus_volume(big, r, &[h]);
        let vl = v - vh;
        let lo = self.less(&format!("{what} lo"), whole, &tool, Some(vl));
        let hi = self.both(&format!("{what} hi"), whole, &tool, Some(vh));
        if let (Some(lo), Some(hi)) = (lo, hi) {
            self.halves(what, (whole, &lo, &hi), (v, vl, vh), Some(&tool));
        }
    }

    fn moves(&self, what: &str, (big, r): (f64, f64), whole: &B, d: f64, tilt: f64) {
        let (tool, h) = self.past(d, tilt, 0.0, 4.0 * (big + r));
        let v = 2.0 * PI * PI * big * r * r;
        let vh = torus_volume(big, r, &[h]);
        let (Some(lo), Some(hi)) = (
            self.less(&format!("{what} lo"), whole, &tool, Some(v - vh)),
            self.both(&format!("{what} hi"), whole, &tool, Some(vh)),
        ) else {
            return;
        };
        let e = self.tol.eps();
        for k in [0.5, 1.0, 1.5, 3.0, 7.0, 12.0, 20.0] {
            for (name, w) in [
                ("+x", [1.0, 0.0, 0.0]),
                ("-x", [-1.0, 0.0, 0.0]),
                ("+y", [0.0, 1.0, 0.0]),
                ("+z", [0.0, 0.0, 1.0]),
                ("diag", [0.6, 0.5, -0.6]),
            ] {
                let m = self.moved(&hi, w.map(|c| c * k * e));
                let w = format!("{what} {k}eps{name}");
                self.union(&format!("{w} lo+hi"), &lo, &m, Some(v));
                self.union(&format!("{w} hi+lo"), &m, &lo, Some(v));
                self.less(&format!("{w} lo-hi"), &lo, &m, Some(v - vh));
                self.both(&format!("{w} hi*lo"), &m, &lo, Some(0.0));
                self.union(&format!("{w} hi+hi"), &hi, &m, Some(vh));
            }
        }
    }

    /// Two planes: four quarters, united in several orders.
    fn quarters(&self, what: &str, (big, r): (f64, f64), whole: &B, p: (f64, f64, f64), q: (f64, f64, f64)) {
        let far = 4.0 * (big + r);
        let (t1, h1) = self.past(p.0, p.1, p.2, far);
        let (t2, h2) = self.past(q.0, q.1, q.2, far * 1.1);
        let v = 2.0 * PI * PI * big * r * r;
        let (v1, v2) = (torus_volume(big, r, &[h1]), torus_volume(big, r, &[h2]));
        let v12 = torus_volume(big, r, &[h1, h2]);
        let (Some(a), Some(b)) = (
            self.both(&format!("{what} 1"), whole, &t1, Some(v1)),
            self.less(&format!("{what} 0"), whole, &t1, Some(v - v1)),
        ) else {
            return;
        };
        let a2 = self.both(&format!("{what} 12"), &a, &t2, Some(v12));
        let a0 = self.less(&format!("{what} 10"), &a, &t2, Some(v1 - v12));
        let b2 = self.both(&format!("{what} 02"), &b, &t2, Some(v2 - v12));
        let b0 = self.less(&format!("{what} 00"), &b, &t2, Some(v - v1 - v2 + v12));
        let parts = [("12", a2, v12), ("10", a0, v1 - v12), ("02", b2, v2 - v12), ("00", b0, v - v1 - v2 + v12)];
        for i in 0..4 {
            for j in 0..4 {
                if i == j {
                    continue;
                }
                let (Some(x), Some(y)) = (&parts[i].1, &parts[j].1) else { continue };
                let pair = self.union(&format!("{what} {}+{}", parts[i].0, parts[j].0), x, y, Some(parts[i].2 + parts[j].2));
                self.less(&format!("{what} {}-{}", parts[i].0, parts[j].0), x, y, Some(parts[i].2));
                let Some(pair) = pair else { continue };
                if i > j {
                    continue;
                }
                let rest: Vec<usize> = (0..4).filter(|k| *k != i && *k != j).collect();
                for (k, l) in [(rest[0], rest[1]), (rest[1], rest[0])] {
                    let (Some(z), Some(w)) = (&parts[k].1, &parts[l].1) else { continue };
                    let name = format!("{what} {}+{}+{}", parts[i].0, parts[j].0, parts[k].0);
                    let three = parts[i].2 + parts[j].2 + parts[k].2;
                    if let Some(t) = self.union(&name, &pair, z, Some(three)) {
                        self.union(&format!("{name}+{}", parts[l].0), &t, w, Some(v));
                    }
                }
            }
        }
    }

    fn pipe(&self, r: f64, bend: f64, angle: f64) -> B {
        let axis = sweep::RevolveAxis { origin: Point2::new(bend, 0.0), dir: Vec2::new(0.0, 1.0) };
        let section = profile::Profile::new(
            profile::SketchPlane::xy(),
            vec![profile::test_support::bulge_loop(arc_polygon(2, r, Point2::new(0.0, 0.0)))],
        );
        let legs = [
            sweep::PathLeg::Line { length: 1.0 },
            sweep::PathLeg::Turn { axis, angle },
            sweep::PathLeg::Line { length: 0.7 },
        ];
        let p = sweep::path_sweep(&section.validate(self.tol).unwrap(), &legs, self.tol).unwrap();
        self.fin(p.body.into_body())
    }

    /// A body cut by a tool, with no volume but the parts' own sum.
    fn general(&self, what: &str, whole: &B, tool: &B, v: f64) {
        let lo = self.less(&format!("{what} lo"), whole, tool, None);
        let hi = self.both(&format!("{what} hi"), whole, tool, None);
        let (Some(lo), Some(hi)) = (lo, hi) else { return };
        let vol = |b: &B| topo::mass_properties(b, self.tol, topo::test_support::resolution(1e-5)).map_or(f64::NAN, |m| m.enclosure.volume);
        let (vl, vh) = (vol(&lo), vol(&hi));
        if !((vl + vh - v).abs() < 3e-4) {
            println!("{}|{what} parts|sum {} of {v} WRONG|0", self.group, vl + vh);
        }
        self.halves(what, (whole, &lo, &hi), (v, vl, vh), Some(tool));
    }
}

fn main() {
    let group = std::env::args().nth(1).unwrap();
    let run = Run { tol: Tol::witness(), group: group.clone() };
    let r = &run;
    match group.as_str() {
        "fat" => {
            let (big, t) = (2.0, 1.0);
            let w = r.torus(big, t, 2);
            for (d, tilt, spin) in [(0.35, 0.0, 0.0), (0.7, 0.0, 0.4), (1.85, 0.0, 0.0), (0.5, 0.2, 0.0), (0.3, 0.0, PI / 2.0), (-0.6, 0.0, 0.3)] {
                r.cut(&format!("d{d} t{tilt} s{spin}"), (big, t), &w, d, tilt, spin);
            }
        }
        "fat3" => {
            let (big, t) = (3.0, 0.5);
            let w = r.torus(big, t, 3);
            for (d, tilt, spin) in [(1.0, 0.0, 0.0), (2.4, 0.0, 0.0), (2.45, 0.1, 0.0), (3.2, 0.0, 0.7), (0.0, 0.0, 0.0), (0.0, 0.0, 0.5), (0.01, 0.0, 0.0)] {
                r.cut(&format!("d{d} t{tilt} s{spin}"), (big, t), &w, d, tilt, spin);
            }
        }
        "thin" => {
            let (big, t) = (2.0, 0.05);
            let w = r.torus(big, t, 2);
            for (d, tilt, spin) in [(1.0, 0.0, 0.0), (1.94, 0.0, 0.0), (1.97, 0.0, 0.2), (0.4, 0.1, 0.0)] {
                r.cut(&format!("d{d} t{tilt} s{spin}"), (big, t), &w, d, tilt, spin);
            }
        }
        "spindle" => {
            let (big, t) = (1.02, 1.0);
            let w = r.torus(big, t, 2);
            for (d, tilt, spin) in [(0.01, 0.0, 0.0), (0.019, 0.0, 0.0), (0.03, 0.0, 0.0), (0.5, 0.0, 0.0), (1.2, 0.0, 0.0), (0.4, 0.3, 0.0)] {
                r.cut(&format!("d{d} t{tilt} s{spin}"), (big, t), &w, d, tilt, spin);
            }
        }
        "moves" => {
            let w = r.torus(2.0, 1.0, 2);
            r.moves("d0.5", (2.0, 1.0), &w, 0.5, 0.0);
        }
        "moves2" => {
            let w = r.torus(2.0, 1.0, 2);
            r.moves("d2.3", (2.0, 1.0), &w, 2.3, 0.0);
        }
        "quarters" => {
            let w = r.torus(2.0, 1.0, 2);
            r.quarters("x.5 z.4", (2.0, 1.0), &w, (0.5, 0.0, 0.0), (0.4, 0.0, PI / 2.0));
            r.quarters("x.5 x-.6", (2.0, 1.0), &w, (0.5, 0.0, 0.0), (-0.6, 0.0, 0.0));
        }
        "quarters2" => {
            let w = r.torus(2.0, 1.0, 2);
            r.quarters("x.5 x2.3", (2.0, 1.0), &w, (0.5, 0.0, 0.0), (2.3, 0.0, 0.0));
            r.quarters("x.3 z1.6", (2.0, 1.0), &w, (0.3, 0.0, 0.0), (1.6, 0.0, PI / 2.0));
        }
        "elbow" => {
            for (rad, bend, angle) in [(0.25, 1.0, 1.0), (0.3, 0.8, 1.4), (0.2, 0.25, PI / 2.0)] {
                let p = r.pipe(rad, bend, angle);
                let v = PI * rad * rad * (1.7 + bend * angle);
                for (n, x, y, z) in [
                    ("z1.2", (-3.0, 3.0), (-3.0, 3.0), (1.1, 4.0)),
                    ("z1.2half", (-3.0, 3.0), (0.03, 3.0), (1.1, 4.0)),
                    ("x.1", (0.1, 4.0), (-3.0, 3.0), (-1.0, 4.0)),
                    ("y.05", (-3.0, 5.0), (0.05, 3.0), (-1.0, 4.0)),
                    ("mid", (-3.0, 3.0), (-3.0, 3.0), (1.05, 1.15)),
                ] {
                    let t = r.fin(brick::<f64>(x, y, z, r.tol));
                    r.general(&format!("r{rad} b{bend} {n}"), &p, &t, v);
                }
                let t = r.turned(&r.fin(brick::<f64>((-3.0, 3.1), (-3.0, 3.2), (1.1, 4.0), r.tol)), Vec3::new(0.2, 1.0, 0.1), 0.15);
                r.general(&format!("r{rad} b{bend} turned"), &p, &t, v);
            }
        }
        "round" => {
            // Conic and spline cut edges, where main already answers.
            let ball = r.fin(ball_poled(1.0, Vec3::zero(), Vec3::unit_z(), r.tol));
            let vb = 4.0 / 3.0 * PI;
            for d in [-0.3, 0.2, 0.7] {
                let (t, _) = r.past(d, 0.3, 0.2, 3.0);
                r.general(&format!("ball d{d}"), &ball, &t, vb);
            }
            for (n, arcs) in [("cyl2", 2), ("cyl5", 5)] {
                let c = finished("a disc", disc_of_arcs(arcs, 1.0, 2.0, r.tol), r.tol);
                for (d, tilt, spin) in [(0.2, 0.0, 0.0), (0.3, 0.0, PI / 2.0 - 0.4), (0.5, 0.0, 1.2)] {
                    let (t, _) = r.past(d, tilt, spin, 5.0);
                    r.general(&format!("{n} d{d} s{spin}"), &c, &t, 2.0 * PI);
                }
            }
            let rod = |x: f64, y: f64, rad: f64| {
                let disc = profile::circle(Point2::new(x, y), rad, r.tol).unwrap();
                let plane = profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, -4.0));
                let p = profile::Profile::new(plane, vec![disc.into()]).validate(r.tol).unwrap();
                r.fin(extrude(&p, Extrusion::straight(8.0, ExtrudeSide::Along), r.tol).unwrap().body.into_body())
            };
            r.general("ball rod", &ball, &rod(0.3, 0.0, 0.4), vb);
            r.general("ball rod side", &ball, &rod(0.9, 0.1, 0.5), vb);
            let w = r.torus(2.0, 0.5, 2);
            r.general("torus rod", &w, &rod(1.9, 0.1, 0.9), 2.0 * PI * PI * 2.0 * 0.25);
        }
        "boxed" => {
            let w = r.torus(2.0, 1.0, 2);
            let v = 4.0 * PI * PI;
            for (k, at) in [[0.4, -2.0, -4.0], [1.2, -0.4, -3.0], [-1.0, -5.0, 0.3], [0.2, 0.1, -0.2]].into_iter().enumerate() {
                let t = r.fin(topo::test_support::turned_brick([7.0, 6.0, 8.0], at, r.tol));
                r.general(&format!("turned{k}"), &w, &t, v);
            }
        }
        "cavity" => {
            // A block with the torus taken out, filled again by its halves: the
            // same edges with the faces turned the other way.
            let w = r.torus(2.0, 1.0, 2);
            let v = 4.0 * PI * PI;
            let block = r.fin(brick::<f64>((-4.0, 4.0), (-4.0, 4.0), (-4.0, 4.0), r.tol));
            let Some(c) = r.less("block-torus", &block, &w, Some(512.0 - v)) else { return };
            for d in [0.5, 2.3, 1.6] {
                let (t, h) = r.past(d, 0.0, 0.0, 9.0);
                let vh = torus_volume(2.0, 1.0, &[h]);
                let (Some(lo), Some(hi)) = (
                    r.less(&format!("d{d} lo"), &w, &t, Some(v - vh)),
                    r.both(&format!("d{d} hi"), &w, &t, Some(vh)),
                ) else { continue };
                let a = r.union(&format!("d{d} C+lo"), &c, &lo, Some(512.0 - vh));
                let b = r.union(&format!("d{d} hi+C"), &hi, &c, Some(512.0 - v + vh));
                let blo = r.less(&format!("d{d} B-lo"), &block, &lo, Some(512.0 - v + vh));
                let bhi = r.less(&format!("d{d} B-hi"), &block, &hi, Some(512.0 - vh));
                if let Some(a) = &a {
                    r.union(&format!("d{d} C+lo+hi"), a, &hi, Some(512.0));
                    r.less(&format!("d{d} C+lo-lo"), a, &lo, Some(512.0 - v));
                }
                if let Some(b) = &b {
                    r.union(&format!("d{d} hi+C+lo"), b, &lo, Some(512.0));
                }
                if let (Some(x), Some(y)) = (&blo, &bhi) {
                    r.less(&format!("d{d} (B-lo)-hi"), x, &hi, Some(512.0 - v));
                    r.both(&format!("d{d} (B-lo)*(B-hi)"), x, y, Some(512.0 - v));
                    r.union(&format!("d{d} (B-lo)+(B-hi)"), x, y, Some(512.0));
                    r.less(&format!("d{d} (B-lo)-(B-hi)"), x, y, Some(vh));
                    r.both(&format!("d{d} (B-lo)*hi"), x, &hi, Some(vh));
                    r.union(&format!("d{d} (B-lo)+lo"), x, &lo, Some(512.0));
                    r.union(&format!("d{d} (B-lo)+hi"), x, &hi, Some(512.0 - v + vh));
                }
            }
        }
        "comb" => {
            // Many spirics on each of two bodies: a torus less a comb of slabs,
            // and what the comb took.
            let w = r.torus(2.0, 1.0, 2);
            let v = 4.0 * PI * PI;
            for n in [1usize, 3, 6] {
                let step = 1.8 / n as f64;
                let slab = |i: usize| {
                    let x = -0.9 + step * (i as f64 + 0.27);
                    r.fin(brick::<f64>((x, x + 0.5 * step), (-3.1, 3.2), (-5.1, 5.2), r.tol))
                };
                let mut comb = Some(slab(0));
                for i in 1..n {
                    if let Some(c) = &comb {
                        comb = r.union(&format!("n{n} comb{i}"), c, &slab(i), None);
                    }
                }
                let Some(comb) = comb else { continue };
                let lo = r.less(&format!("n{n} lo"), &w, &comb, None);
                let hi = r.both(&format!("n{n} hi"), &w, &comb, None);
                let (Some(lo), Some(hi)) = (lo, hi) else { continue };
                for k in 0..3 {
                    r.union(&format!("n{n} lo+hi {k}"), &lo, &hi, Some(v));
                    r.union(&format!("n{n} hi+lo {k}"), &hi, &lo, Some(v));
                }
                r.less(&format!("n{n} lo-hi"), &lo, &hi, None);
                r.union(&format!("n{n} lo+lo"), &lo, &lo, None);
                r.union(&format!("n{n} lo+torus"), &lo, &w, Some(v));
                r.less(&format!("n{n} lo-comb"), &lo, &comb, None);
                let m = r.moved(&hi, [0.0, 0.31, 0.02]);
                r.both(&format!("n{n} lo*moved"), &lo, &m, None);
                r.both(&format!("n{n} lo*shifted"), &lo, &r.moved(&lo, [0.0, 0.002, 0.0]), None);
            }
        }
        "roundmoves" => {
            // Halves whose cut edges main reads, moved by a few zeros.
            let ball = r.fin(ball_poled(1.0, Vec3::zero(), Vec3::unit_z(), r.tol));
            let cyl = finished("a disc", disc_of_arcs(3, 1.0, 2.0, r.tol), r.tol);
            let rod = {
                let disc = profile::circle(Point2::new(0.3, 0.0), 0.4, r.tol).unwrap();
                let plane = profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, -4.0));
                let p = profile::Profile::new(plane, vec![disc.into()]).validate(r.tol).unwrap();
                r.fin(extrude(&p, Extrusion::straight(8.0, ExtrudeSide::Along), r.tol).unwrap().body.into_body())
            };
            let slant = r.turned(&r.fin(brick::<f64>((0.2, 5.0), (-5.0, 5.0), (-5.0, 5.0), r.tol)), Vec3::unit_y(), 0.7);
            let flat = r.fin(brick::<f64>((0.2, 5.0), (-5.0, 5.0), (-5.0, 5.0), r.tol));
            let torus = r.torus(2.0, 1.0, 2);
            let side = r.fin(brick::<f64>((1.6, 5.0), (-5.0, 5.0), (-5.0, 5.0), r.tol));
            for (n, w, t) in [
                ("ball flat", &ball, &flat),
                ("cyl slant", &cyl, &slant),
                ("cyl flat", &cyl, &flat),
                ("ball rod", &ball, &rod),
                ("torus1.6", &torus, &side),
            ] {
                let (Some(lo), Some(hi)) = (r.less(&format!("{n} lo"), w, t, None), r.both(&format!("{n} hi"), w, t, None)) else { continue };
                let vol = |b: &B| topo::mass_properties(b, r.tol, topo::test_support::resolution(1e-5)).map_or(f64::NAN, |m| m.enclosure.volume);
                let (vl, vh) = (vol(&lo), vol(&hi));
                let e = r.tol.eps();
                for k in [0.5, 0.99, 1.5, 3.0, 7.0, 12.0, 20.0] {
                    for (name, d) in [("+x", [1.0, 0.0, 0.0]), ("-x", [-1.0, 0.0, 0.0]), ("+y", [0.0, 1.0, 0.0]), ("+z", [0.0, 0.0, 1.0]), ("diag", [0.6, 0.5, -0.6])] {
                        let m = r.moved(&hi, d.map(|c| c * k * e));
                        let w = format!("{n} {k}eps{name}");
                        r.union(&format!("{w} lo+hi"), &lo, &m, Some(vl + vh));
                        r.union(&format!("{w} hi+lo"), &m, &lo, Some(vl + vh));
                        r.less(&format!("{w} lo-hi"), &lo, &m, Some(vl));
                        r.both(&format!("{w} hi*lo"), &m, &lo, Some(0.0));
                        r.union(&format!("{w} hi+hi"), &hi, &m, Some(vh));
                        r.both(&format!("{w} hi*hi"), &hi, &m, Some(vh));
                        r.less(&format!("{w} whole-hi"), if n.starts_with("ball") { &ball } else if n.starts_with("cyl") { &cyl } else { &torus }, &m, Some(vl));
                    }
                }
            }
        }
        "splines" => {
            // A bar drilled across `n` times and cut through every hole: each
            // hole leaves four corners on fitted splines, one copy a half.
            for n in [3usize, 6] {
                let tall = 1.0 * n as f64;
                let side = vec![
                    (Point2::new(0.0, 0.0), 0.0),
                    (Point2::new(1.0, 0.0), 0.0),
                    (Point2::new(1.0, tall), 0.0),
                    (Point2::new(0.0, tall), 0.0),
                ];
                let bar = finished("bar", revolved_about_y(side, Revolution::Full, r.tol), r.tol);
                let mut a = Some(bar);
                for i in 0..n {
                    let disc = profile::circle(Point2::new(0.11, i as f64 + 0.52), 0.3, r.tol).unwrap();
                    let plane = profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, -4.0));
                    let p = profile::Profile::new(plane, vec![disc.into()]).validate(r.tol).unwrap();
                    let rod = r.fin(extrude(&p, Extrusion::straight(8.0, ExtrudeSide::Along), r.tol).unwrap().body.into_body());
                    if let Some(x) = &a {
                        a = r.less(&format!("n{n} drill{i}"), x, &rod, None);
                    }
                }
                let Some(a) = a else { continue };
                for d in [0.11, 0.2] {
                    let (t, _) = r.past(d, 0.0, 0.0, 9.0);
                    let lo = r.less(&format!("n{n} d{d} lo"), &a, &t, None);
                    let hi = r.both(&format!("n{n} d{d} hi"), &a, &t, None);
                    if let (Some(lo), Some(hi)) = (lo, hi) {
                        for k in 0..3 {
                            r.union(&format!("n{n} d{d} lo+hi {k}"), &lo, &hi, None);
                        }
                        r.union(&format!("n{n} d{d} lo+lo"), &lo, &lo, None);
                        r.less(&format!("n{n} d{d} a-hi"), &a, &hi, None);
                    }
                }
            }
        }
        "cost" => {
            // Two bodies with many spirics: a torus cut by many slabs.
            let w = r.torus(2.0, 1.0, 2);
            for n in [2usize, 4, 6] {
                let mut a = Some(w.clone());
                for i in 0..n {
                    let ang = PI * i as f64 / n as f64 + 0.1;
                    let slab = r.turned(&r.fin(brick::<f64>((0.3, 0.45), (-3.0, 3.0), (-6.0, 6.0), r.tol)), Vec3::unit_y(), ang);
                    if let Some(x) = &a {
                        a = r.less(&format!("n{n} cut{i}"), x, &slab, None);
                    }
                }
                let Some(a) = a else { continue };
                for k in 0..3 {
                    r.union(&format!("n{n} self {k}"), &a, &a, None);
                }
                let m = r.moved(&a, [0.05, 0.31, 0.02]);
                r.union(&format!("n{n} moved"), &a, &m, None);
                r.union(&format!("n{n} + torus"), &a, &w, Some(4.0 * PI * PI));
            }
        }
        other => panic!("{other}"),
    }
}
