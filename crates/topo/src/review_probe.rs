//! Reviewer probe: stations beside edges off their torus, path by path.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout, dead_code, unused_imports)]

use super::*;
use crate::ray_walk::RayFault;
use crate::region::{Path, QueryFoot, read_path};
use core::f64::consts::{PI, TAU};
use geom_core::{Interval, Point2, Real};
use std::collections::BTreeMap;

const TOP: f64 = 1e-9;

fn z() -> Vec3<f64> {
    Vec3::new(0.0, 0.0, 1.0)
}
fn x() -> Vec3<f64> {
    Vec3::new(1.0, 0.0, 0.0)
}
fn torus(major: f64, minor: f64) -> geom::Surface<f64> {
    geom::Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), z(), x()),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    }
}
fn edge(carrier: geom::Curve3<f64>, (t0, t1): (f64, f64), forward: bool) -> Edge<f64> {
    RegionEdge {
        edge: crate::EdgeKey::default(),
        r#loop: crate::entity::LoopKey::default(),
        cycle: 0,
        carrier,
        t0,
        t1,
        turn: crate::region::fixture_turn(t0, t1),
        forward,
        slit: false,
    }
}
fn region(surface: &geom::Surface<f64>, edges: Vec<Edge<f64>>) -> TorusFaceRegion<f64> {
    TorusFaceRegion::on(Charted::record(Default::default(), surface), geom_brep::FaceSense::ALONG, edges)
}
fn enclosed(region: &TorusFaceRegion<f64>) -> TorusFaceRegion<Interval> {
    let lift = Interval::from_f64;
    let surface = region.charted.surface();
    let edges = region.edges.iter().map(|e| RegionEdge {
        edge: e.edge,
        r#loop: e.r#loop,
        cycle: e.cycle,
        carrier: e.carrier.fixture_at(geom_core::lift::Embed),
        t0: lift(e.t0),
        t1: lift(e.t1),
        turn: crate::region::fixture_turn_interval(e.t0, e.t1),
        forward: e.forward,
        slit: e.slit,
    });
    TorusFaceRegion::on(
        Charted::record(Default::default(), &surface.fixture_at(geom_core::lift::Embed)),
        region.sense,
        edges.collect(),
    )
}

/// The edges' own torus against the face's `(big, small)` at the origin:
/// its origin, its axis (unit), and its radii.
#[derive(Clone, Copy, Debug)]
struct Own {
    o: Vec3<f64>,
    tilt: f64, // about y
    big: f64,
    small: f64,
}
impl Own {
    fn axis(&self) -> Vec3<f64> {
        Vec3::new(self.tilt.sin(), 0.0, self.tilt.cos())
    }
    fn xr(&self) -> Vec3<f64> {
        Vec3::new(self.tilt.cos(), 0.0, -self.tilt.sin())
    }
    fn yr(&self) -> Vec3<f64> {
        self.axis().cross(self.xr())
    }
    fn at(&self, v: Vec3<f64>) -> Vec3<f64> {
        self.o + self.xr() * v.x + self.yr() * v.y + self.axis() * v.z
    }
    fn dir(&self, v: Vec3<f64>) -> Vec3<f64> {
        self.xr() * v.x + self.yr() * v.y + self.axis() * v.z
    }
}

fn wrap(d: f64) -> f64 {
    d - TAU * (d / TAU).round()
}
/// The face torus's chart of `p`.
fn chart(big: f64, p: Point3<f64>) -> (f64, f64) {
    (p.y.atan2(p.x), p.z.atan2(p.x.hypot(p.y) - big))
}
/// Where `curve`'s foot has minor angle `v`, by bisection in `(lo, hi)`: its parameter and azimuth.
fn foot_at(big: f64, curve: &geom::Curve3<f64>, v: f64, (mut lo, mut hi): (f64, f64)) -> Option<(f64, f64)> {
    let gap = |t: f64| wrap(chart(big, curve.eval(t)).1 - v);
    let below = gap(lo) < 0.0;
    if (gap(hi) < 0.0) == below || gap(lo).abs() > 1.0 || gap(hi).abs() > 1.0 {
        return None;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if (gap(mid) < 0.0) == below {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let t = 0.5 * (lo + hi);
    Some((t, chart(big, curve.eval(t)).0))
}
/// The station's distance from the curve's foot near `t`.
fn dist(surface: &geom::Surface<f64>, big: f64, curve: &geom::Curve3<f64>, t: f64, s: Point3<f64>) -> f64 {
    let f = |t: f64| {
        let (u, v) = chart(big, curve.eval(t));
        (surface.eval(u, v) - s).norm()
    };
    let (mut lo, mut hi) = (t - 3e-5, t + 3e-5);
    for _ in 0..120 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if f(a) < f(b) {
            hi = b;
        } else {
            lo = a;
        }
    }
    f(0.5 * (lo + hi))
}

#[derive(Default, Clone, Copy, Debug)]
struct Tally {
    right: usize,
    wrong: usize,
    aside: usize,
}
type Tallies = BTreeMap<String, Tally>;

fn note(t: &mut Tallies, key: String, got: Option<bool>, want: bool) -> bool {
    let e = t.entry(key).or_default();
    match got {
        Some(g) if g == want => e.right += 1,
        Some(_) => {
            e.wrong += 1;
            return true;
        }
        None => e.aside += 1,
    }
    false
}

const PATHS: [(&str, bool, bool); 4] =
    [("parallel+", true, true), ("parallel-", true, false), ("meridian+", false, true), ("meridian-", false, false)];

/// One station read by each single path and by the door, at f64, and the door at Interval.
#[allow(clippy::too_many_arguments)]
fn read(
    t: &mut Tallies,
    tag: &str,
    region: &TorusFaceRegion<f64>,
    twin: Option<&TorusFaceRegion<Interval>>,
    (u, v): (f64, f64),
    want: bool,
    band: Band,
    what: &dyn Fn() -> String,
) {
    let surface = region.charted.surface();
    let foot = QueryFoot::of_chart(surface, Point2::new(u, v));
    for (name, parallel, forward) in PATHS {
        let got = read_path(region, foot, Path::Single { parallel, forward }, band).ok();
        if note(t, format!("{tag} {name}"), got, want) {
            println!("WRONG {tag} {name}: {}", what());
        }
    }
    let p = surface.eval(u, v);
    let got = region.contains(p, band).ok().flatten();
    if note(t, format!("{tag} door f64"), got, want) {
        println!("WRONG {tag} door f64: {}", what());
    }
    if let Some(twin) = twin {
        let got = twin.contains(p.map(Interval::from_f64), band).ok().flatten();
        if note(t, format!("{tag} door Interval"), got, want) {
            println!("WRONG {tag} door Interval: {}", what());
        }
    }
}

/// The spiric patch of the author's rows, its edges on `own`, the face on `(3, 1)` at the origin.
fn patch(own: &Own, offset: f64, past: bool, over: (f64, f64)) -> (TorusFaceRegion<f64>, geom::Curve3<f64>) {
    let azimuth = |v: f64| (offset / (own.big + own.small * v.cos())).acos();
    let far = if past { 2.0 } else { -1.0 };
    let (v0, v1) = over;
    let o = Point3::origin() + own.o;
    let arc = geom::Curve3::spiric(
        o,
        own.axis(),
        own.xr(),
        geom::RingTorus::fixture(own.big, own.small, geom_core::Tol::witness()),
        offset,
        Band::new(1e-9, 1e-8).unwrap(),
    )
    .unwrap();
    let parallel = |v: f64, forward| {
        let us = (azimuth(v), far);
        let circle = geom::Curve3::circle(
            o + own.axis() * (own.small * v.sin()),
            own.axis(),
            geom_core::Size::fixture(own.big + own.small * v.cos()),
            own.xr(),
        );
        edge(circle, (us.0.min(us.1), us.0.max(us.1)), forward)
    };
    let radial = own.dir(Vec3::new(far.cos(), far.sin(), 0.0));
    let meridian = geom::Curve3::circle(o + radial * own.big, radial.cross(own.axis()), geom_core::Size::fixture(own.small), radial);
    let r = region(
        &torus(3.0, 1.0),
        vec![parallel(v0, true), edge(meridian, (v0, v1), past), parallel(v1, false), edge(arc.clone(), (v0, v1), !past)],
    );
    (r, arc)
}

fn owns(stand: f64) -> Vec<(&'static str, Own)> {
    let base = Own { o: Vec3::new(0.0, 0.0, 0.0), tilt: 0.0, big: 3.0, small: 1.0 };
    let mut out = vec![("exact", base)];
    for s in [stand, -stand] {
        let sg = if s > 0.0 { "+" } else { "-" };
        let name = |n: &str| -> &'static str { Box::leak(format!("{n}{sg}").into_boxed_str()) };
        out.push((name("tube"), Own { small: 1.0 + s, ..base }));
        out.push((name("major"), Own { big: 3.0 + s, ..base }));
        out.push((name("shift-x"), Own { o: Vec3::new(s, 0.0, 0.0), ..base }));
        out.push((name("shift-y"), Own { o: Vec3::new(0.0, s, 0.0), ..base }));
        out.push((name("shift-z"), Own { o: Vec3::new(0.0, 0.0, s), ..base }));
        out.push((name("tilt"), Own { tilt: s / 4.5, ..base }));
        out.push((name("mixed"), Own { o: Vec3::new(0.3 * s, 0.2 * s, 0.2 * s), small: 1.0 - 0.2 * s, ..base }));
    }
    out
}

fn sweep_spiric(top: f64, band: Band, ks: &[f64], interval: bool) -> Tallies {
    let mut t = Tallies::new();
    let stand = 0.9e-9;
    for offset in [1.0, 1.9, 1.98, 1.995, 1.9999] {
        for past in [true, false] {
            for (name, own) in owns(stand) {
                let (region, arc) = patch(&own, offset, past, (PI - 0.5, PI + 0.5));
                let twin = interval.then(|| enclosed(&region));
                let surface = torus(3.0, 1.0);
                for v in [PI, PI + 0.03, PI - 0.2, PI + 0.45, PI + 1e-4] {
                    let Some((tf, uf)) = foot_at(3.0, &arc, v, (v - 0.01, v + 0.01)) else {
                        panic!("no foot at {v}")
                    };
                    for &k in ks {
                        for side in [1.0, -1.0] {
                            let u = uf + side * k * top / (3.0 + v.cos());
                            let want = (side > 0.0) == past;
                            let d = dist(&surface, 3.0, &arc, tf, surface.eval(u, v));
                            if d <= top * 1.02 + 0.0 {
                                continue; // inside the band of the edge's foot
                            }
                            let tag = format!("{} off {offset}", if name == "exact" { "exact" } else { "moved" });
                            read(&mut t, &tag, &region, twin.as_ref(), (u, v), want, band, &|| {
                                format!("{name} offset {offset} past {past} v {v} k {k} side {side}: {:.2} tops from the foot", d / top)
                            });
                        }
                    }
                }
            }
        }
    }
    t
}

fn show(title: &str, t: &Tallies) {
    println!("== {title}");
    for (k, v) in t {
        println!("  {k:34} right {:5} wrong {:4} aside {:5}", v.right, v.wrong, v.aside);
    }
    let all = t.values().fold(Tally::default(), |a, b| Tally { right: a.right + b.right, wrong: a.wrong + b.wrong, aside: a.aside + b.aside });
    println!("  TOTAL right {} wrong {} aside {}", all.right, all.wrong, all.aside);
}

#[test]
fn probe_spiric_patch_at_the_trims_band() {
    let ks = [1.05, 1.3, 1.7, 2.2, 3.0, 4.5, 6.1, 8.0, 11.9, 14.0, 20.0, 40.0, 60.0, 200.0, 1000.0];
    let t = sweep_spiric(TOP, Band::new(TOP / 2.0, TOP).unwrap(), &ks, std::env::var("PROBE_IV").is_ok());
    show("spiric patch, band (0.5e-9, 1e-9), stand 0.9e-9", &t);
}

#[test]
fn probe_spiric_patch_at_the_default_band() {
    let ks = [1.05, 1.3, 1.7, 2.2, 3.0, 4.5, 6.1, 8.0, 11.9, 14.0, 20.0, 40.0, 60.0, 200.0, 1000.0];
    let t = sweep_spiric(1e-8, Band::new(1e-9, 1e-8).unwrap(), &ks, std::env::var("PROBE_IV").is_ok());
    show("spiric patch, band (1e-9, 1e-8), stand 0.9e-9", &t);
}

/// The Villarceau strip of the author's rows on `(2, 0.5)`, its circles on `own`.
fn sweep_villarceau(top: f64, band: Band, ks: &[f64], interval: bool) -> Tallies {
    let mut t = Tallies::new();
    let (big, small) = (2.0_f64, 0.5_f64);
    let (sin, cos) = (small / big, (1.0 - (small / big).powi(2)).sqrt());
    let turned = |phi: f64, v: Vec3<f64>| {
        let (s, c) = phi.sin_cos();
        Vec3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z)
    };
    let (centre, axis, seam) = (Vec3::new(0.0, small, 0.0), Vec3::new(-sin, 0.0, cos), Vec3::new(cos, 0.0, sin));
    let width = 0.7;
    let tangencies = [(-small / big).asin(), PI + (small / big).asin()];
    let stand = 0.9e-9;
    let mut all = vec![("exact", Own { o: Vec3::new(0.0, 0.0, 0.0), tilt: 0.0, big, small })];
    for s in [stand, -stand] {
        let b = all[0].1;
        all.push(("tube", Own { small: small + s, ..b }));
        all.push(("shift-x", Own { o: Vec3::new(s, 0.0, 0.0), ..b }));
        all.push(("shift-y", Own { o: Vec3::new(0.0, s, 0.0), ..b }));
        all.push(("shift-z", Own { o: Vec3::new(0.0, 0.0, s), ..b }));
        all.push(("tilt", Own { tilt: s / 3.0, ..b }));
    }
    for (name, own) in all {
        // The circles keep the radius `big` and the centre's offset `small` of the face's torus
        // unless `own.small` moves: a circle of the torus (big, own.small).
        let (sn, cs) = (own.small / big, (1.0 - (own.small / big).powi(2)).sqrt());
        let (c0, a0, s0) = (Vec3::new(0.0, own.small, 0.0), Vec3::new(-sn, 0.0, cs), Vec3::new(cs, 0.0, sn));
        let circle = |phi: f64, forward| {
            let c = geom::Curve3::circle(
                Point3::origin() + own.at(turned(phi, c0)),
                own.dir(turned(phi, a0)),
                geom_core::Size::fixture(big),
                own.dir(turned(phi, s0)),
            );
            edge(c, (0.0, TAU), forward)
        };
        let surface = torus(big, small);
        let strip = region(&surface, vec![circle(0.0, true), circle(width, false)]);
        let twin = interval.then(|| enclosed(&strip));
        let mut thetas: Vec<f64> = (0..12).map(|i| 0.13 + f64::from(i) * TAU / 12.0).collect();
        for c in tangencies {
            thetas.extend([1e-5, 1e-4, 1e-3, 1e-2, -1e-4, -1e-2].map(|d| c + d));
        }
        for theta in thetas {
            let (s, c) = theta.sin_cos();
            let y = centre + (seam * c + axis.cross(seam) * s) * big;
            for (which, at0) in [(0usize, 0.0), (1, width)] {
                let q = turned(at0, y);
                let v = q.z.atan2(q.x.hypot(q.y) - big);
                let curve = &strip.edges[which].carrier;
                // scan for the foot at this minor angle
                let n = 4000;
                let found = (0..n).find_map(|i| {
                    let (lo, hi) = (f64::from(i) * TAU / f64::from(n), f64::from(i + 1) * TAU / f64::from(n));
                    foot_at(big, curve, v, (lo, hi))
                });
                let Some((tf, uf)) = found else { continue };
                for &k in ks {
                    for side in [1.0, -1.0] {
                        let u = uf + side * k * top / small;
                        let want = (side > 0.0) == (which == 0);
                        let d = dist(&surface, big, curve, tf, surface.eval(u, v));
                        if d <= top * 1.02 {
                            continue;
                        }
                        let near = tangencies.iter().any(|c| (theta - c).cos() > 0.95);
                        let tag = format!("{} {}", if name == "exact" { "exact" } else { "moved" }, if near { "by a tangency" } else { "clear" });
                        read(&mut t, &tag, &strip, twin.as_ref(), (u, v), want, band, &|| {
                            format!("{name} theta {theta} circle {which} k {k} side {side}: {:.2} tops from the foot", d / top)
                        });
                    }
                }
            }
        }
    }
    t
}

#[test]
fn probe_villarceau_strip_at_the_trims_band() {
    let ks = [1.5, 2.5, 4.0, 8.0, 20.0, 100.0, 2000.0, 1e5];
    let t = sweep_villarceau(TOP, Band::new(TOP / 2.0, TOP).unwrap(), &ks, std::env::var("PROBE_IV").is_ok());
    show("villarceau strip, band (0.5e-9, 1e-9), stand 0.9e-9", &t);
}

#[test]
fn probe_villarceau_strip_at_the_default_band() {
    let ks = [1.5, 2.5, 4.0, 8.0, 20.0, 100.0, 2000.0, 1e5];
    let t = sweep_villarceau(1e-8, Band::new(1e-9, 1e-8).unwrap(), &ks, std::env::var("PROBE_IV").is_ok());
    show("villarceau strip, band (1e-9, 1e-8), stand 0.9e-9", &t);
}

/// Claim 11: a short spline arc oblique to the crest, under a parallel leg (the edge is read
/// across the leg's own nearly tangent plane), the face's tube moved under it.
#[test]
fn probe_spline_arc_by_the_crest() {
    use core::f64::consts::FRAC_PI_2;
    let (big, small) = (2.0_f64, 0.5_f64);
    let turned = |phi: f64, v: Vec3<f64>| {
        let (s, c) = phi.sin_cos();
        Vec3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z)
    };
    for (top, band) in [(1e-9, Band::new(0.5e-9, 1e-9).unwrap()), (1e-8, Band::new(1e-9, 1e-8).unwrap())] {
        let mut t = Tallies::new();
        for (name, s) in [("exact", 0.0), ("tube+", 0.9e-9), ("tube-", -0.9e-9)] {
            let own = small + s;
            let (sn, cs) = (own / big, (1.0 - (own / big).powi(2)).sqrt());
            let (c0, a0, s0) = (Vec3::new(0.0, own, 0.0), Vec3::new(-sn, 0.0, cs), Vec3::new(cs, 0.0, sn));
            let whole = |phi: f64| {
                geom::Curve3::circle(
                    Point3::origin() + turned(phi, c0),
                    turned(phi, a0),
                    geom_core::Size::fixture(big),
                    turned(phi, s0),
                )
            };
            let surface = torus(big, small);
            let find = |c: &geom::Curve3<f64>, v: f64| {
                let n = 4000;
                (0..n)
                    .find_map(|i| foot_at(big, c, v, (f64::from(i) * TAU / f64::from(n) + 1e-4, f64::from(i + 1) * TAU / f64::from(n) + 1e-4)))
            };
            for crest in [FRAC_PI_2, -FRAC_PI_2] {
                let (ca, cb) = (whole(0.0), whole(0.7));
                let (Some((ta, _)), Some((tb, _))) = (find(&ca, crest), find(&cb, crest)) else {
                    println!("no crest crossing found: {name} {crest}");
                    continue;
                };
                let arc = |c: &geom::Curve3<f64>, tc: f64, forward| {
                    crate::region::fixture_spline_of_arc(&edge(c.clone(), (tc - 0.4, tc + 0.4), forward))
                };
                let strip = region(&surface, vec![arc(&ca, ta, true), arc(&cb, tb, false)]);
                for dv in [3e-4, 1e-3, 1e-2, 0.1, -3e-4, -1e-3, -1e-2, -0.1] {
                    let v = crest + dv;
                    for (which, c, tc) in [(0, &ca, ta), (1, &cb, tb)] {
                        let Some((tf, uf)) = foot_at(big, c, v, (tc - 0.39, tc + 0.39)) else { continue };
                        for k in [1.5, 4.0, 20.0, 100.0, 1000.0, 1e4, 1e5] {
                            for side in [1.0, -1.0] {
                                let u = uf + side * k * top / (big + small * v.cos());
                                let want = (side > 0.0) == (which == 0);
                                let d = dist(&surface, big, c, tf, surface.eval(u, v));
                                if d <= top * 1.02 {
                                    continue;
                                }
                                let foot = QueryFoot::of_chart(&surface, Point2::new(u, v));
                                for (pname, forward) in [("parallel+", true), ("parallel-", false)] {
                                    let got = read_path(&strip, foot, Path::Single { parallel: true, forward }, band);
                                    let kind = match &got {
                                        Ok(_) => "",
                                        Err(RayFault::Blocked(_)) => " (blocked)",
                                        Err(_) => "",
                                    };
                                    let tag = format!("{} {pname}{kind}", if s == 0.0 { "exact" } else { "moved" });
                                    if note(&mut t, tag, got.ok(), want) {
                                        println!(
                                            "WRONG spline {name} crest {crest:.3} dv {dv:e} arc {which} k {k} side {side} {pname}: {:.1} tops ({:.3e} m) from the foot",
                                            d / top,
                                            d
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        show(&format!("spline arcs oblique to a crest, parallel legs, band top {top:e}"), &t);
    }
}

/// Claim 11 at the door: the Villarceau strip with each circle carried on eight spline arcs,
/// one centred on each crest crossing, so the face is closed and `contains` is the door's answer.
#[test]
fn probe_spline_strip_by_the_crest_at_the_door() {
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4};
    let (big, small) = (2.0_f64, 0.5_f64);
    let turned = |phi: f64, v: Vec3<f64>| {
        let (s, c) = phi.sin_cos();
        Vec3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z)
    };
    for (top, band) in [(1e-9, Band::new(0.5e-9, 1e-9).unwrap()), (1e-8, Band::new(1e-9, 1e-8).unwrap())] {
        let mut t = Tallies::new();
        for (name, s) in [("exact", 0.0), ("tube+", 0.9e-9), ("tube-", -0.9e-9)] {
            let own = small + s;
            let (sn, cs) = (own / big, (1.0 - (own / big).powi(2)).sqrt());
            let (c0, a0, s0) = (Vec3::new(0.0, own, 0.0), Vec3::new(-sn, 0.0, cs), Vec3::new(cs, 0.0, sn));
            let whole = |phi: f64| {
                geom::Curve3::circle(Point3::origin() + turned(phi, c0), turned(phi, a0), geom_core::Size::fixture(big), turned(phi, s0))
            };
            let surface = torus(big, small);
            let find = |c: &geom::Curve3<f64>, v: f64| {
                let n = 4000;
                (0..n).find_map(|i| foot_at(big, c, v, (f64::from(i) * TAU / f64::from(n) + 1e-4, f64::from(i + 1) * TAU / f64::from(n) + 1e-4)))
            };
            let (ca, cb) = (whole(0.0), whole(0.7));
            let (Some((ta, _)), Some((tb, _))) = (find(&ca, FRAC_PI_2), find(&cb, FRAC_PI_2)) else { continue };
            let arcs = |c: &geom::Curve3<f64>, tc: f64, forward: bool| -> Vec<Edge<f64>> {
                (0..8)
                    .map(|i| {
                        let lo = tc - FRAC_PI_4 / 2.0 + f64::from(i) * FRAC_PI_4;
                        crate::region::fixture_spline_of_arc(&edge(c.clone(), (lo, lo + FRAC_PI_4), forward))
                    })
                    .collect()
            };
            let mut edges = arcs(&ca, ta, true);
            edges.extend(arcs(&cb, tb, false));
            let strip = region(&surface, edges);
            for dv in [3e-4, 1e-3, 1e-2, 0.1, -3e-4, -1e-3, -1e-2, -0.1] {
                let v = FRAC_PI_2 + dv;
                for (which, c, tc) in [(0, &ca, ta), (1, &cb, tb)] {
                    let Some((tf, uf)) = foot_at(big, c, v, (tc - 0.39, tc + 0.39)) else { continue };
                    for k in [1.5, 4.0, 10.0, 20.0, 50.0, 100.0, 300.0, 1000.0, 1e4, 1e5] {
                        for side in [1.0, -1.0] {
                            let u = uf + side * k * top / (big + small * v.cos());
                            let want = (side > 0.0) == (which == 0);
                            let p = surface.eval(u, v);
                            let d = dist(&surface, big, c, tf, p);
                            if d <= top * 1.02 {
                                continue;
                            }
                            let got = strip.contains(p, band);
                            let tag = format!("{} door f64{}", if s == 0.0 { "exact" } else { "moved" }, if got.is_err() { " (refused)" } else { "" });
                            if note(&mut t, tag, got.ok().flatten(), want) {
                                println!("WRONG door {name} dv {dv:e} arc {which} k {k} side {side}: {:.1} tops ({:.3e} m) from the foot", d / top, d);
                            }
                        }
                    }
                }
            }
        }
        show(&format!("spline strip by the crest, the door, band top {top:e}"), &t);
    }
}

/// Claim 6: an exact patch between two parallels and two meridians, stations just past the band
/// from a parallel edge: the parallel leg is read across the parallel edge's plane, which it
/// stands a hair from. Paths read and set aside, to compare with main.
#[test]
fn probe_exact_patch_by_its_parallels() {
    for (top, band) in [(1e-9, Band::new(0.5e-9, 1e-9).unwrap()), (1e-8, Band::new(1e-9, 1e-8).unwrap())] {
        let mut t = Tallies::new();
        let (big, small) = (3.0_f64, 1.0_f64);
        for (frame_name, o, tilt) in [("at the origin", Vec3::new(0.0, 0.0, 0.0), 0.0), ("turned, 100 m off", Vec3::new(100.0, -70.0, 33.0), 0.83)] {
            let own = Own { o, tilt, big, small };
            let surface = geom::Surface::Torus {
                frame: geom::Frame::new(Point3::origin() + own.o, own.axis(), own.xr()),
                ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
            };
            let (u0, u1) = (0.4, 2.9);
            for (v0, v1) in [(PI - 0.5, PI + 0.5), (0.3, 1.2), (PI / 2.0 + 0.2, 2.5), (PI / 2.0 + 0.01, 2.5), (PI / 2.0 + 1e-4, 2.5), (-0.4, PI / 2.0 - 1e-3)] {
                let o3 = Point3::origin() + own.o;
                let parallel = |v: f64, forward| {
                    edge(
                        geom::Curve3::circle(o3 + own.axis() * (small * v.sin()), own.axis(), geom_core::Size::fixture(big + small * v.cos()), own.xr()),
                        (u0, u1),
                        forward,
                    )
                };
                let meridian = |u: f64, forward| {
                    let radial = own.dir(Vec3::new(u.cos(), u.sin(), 0.0));
                    edge(geom::Curve3::circle(o3 + radial * big, radial.cross(own.axis()), geom_core::Size::fixture(small), radial), (v0, v1), forward)
                };
                let r = region(&surface, vec![parallel(v0, true), meridian(u1, true), parallel(v1, false), meridian(u0, false)]);
                for (ve, inward) in [(v0, 1.0), (v1, -1.0)] {
                    for k in [1.05, 1.2, 1.5, 2.0, 3.0, 5.0, 9.0, 10.5, 12.0, 15.0, 30.0, 100.0, 1000.0, 1e5] {
                        for side in [1.0, -1.0] {
                            for u in [1.0, 2.2] {
                                let v = ve + side * k * top / small;
                                let want = side * inward > 0.0;
                                let foot = QueryFoot::of_chart(&surface, Point2::new(u, v));
                                for (name, par, forward) in PATHS {
                                    let got = read_path(&r, foot, Path::Single { parallel: par, forward }, band).ok();
                                    if note(&mut t, format!("{frame_name}: {}", &name[..name.len() - 1]), got, want) {
                                        println!("WRONG exact patch {frame_name} v0 {v0} v1 {v1} at {ve} k {k} side {side} {name}");
                                    }
                                }
                                let got = r.contains(surface.eval(u, v), band).ok().flatten();
                                if note(&mut t, format!("{frame_name}: door"), got, want) {
                                    println!("WRONG exact patch door {frame_name} v0 {v0} v1 {v1} at {ve} k {k} side {side}");
                                }
                            }
                        }
                    }
                }
            }
        }
        show(&format!("exact patch by its parallels, band top {top:e}"), &t);
    }
}
