//! Review probe on cylinders and cones ([`crate::region::clear_probe`]).
use super::*;
use crate::region::clear_probe::{Tally, bare, compare, offset};
use geom_core::{Interval, Real as _};
use test_utils::fuzz::{Rng, scaled, start};

/// A window of the wall or cone; `d` its stand off the surface.
struct Win { us: (f64, f64), vs: (f64, f64), d: f64, spline: bool }

fn put(conic: bool, u: f64, v: f64, d: f64) -> Point3<f64> {
    if conic { on_cone(u, v) + Vec3::new(u.cos(), u.sin(), 0.0) * d } else { wall(u, v) + Vec3::new(u.cos(), u.sin(), 0.0) * d }
}

impl Win {
    fn edges(&self, conic: bool, k: u64, hole: bool) -> Vec<Edge<f64>> {
        let (s, c) = sin_cos(ALPHA);
        let at = |u, v| put(conic, u, v, self.d);
        let run = |k, a, b| if self.spline { spline_segment(k, a, b) } else { segment(k, a, b) };
        let arc = |k, v: f64, f| {
            let e = if conic { rim(k, v * c, v * s + self.d, self.us, f) } else { rim(k, v, 1.0 + self.d, self.us, f) };
            if self.spline { crate::region::fixture_spline_of_arc(&e) } else { e }
        };
        let ((u0, u1), (v0, v1)) = (self.us, self.vs);
        if hole {
            vec![arc(k, v0, false), run(k + 1, at(u0, v0), at(u0, v1)), arc(k + 2, v1, true), run(k + 3, at(u1, v1), at(u1, v0))]
        } else {
            vec![arc(k, v0, true), run(k + 1, at(u1, v0), at(u1, v1)), arc(k + 2, v1, false), run(k + 3, at(u0, v1), at(u0, v0))]
        }
    }
    /// In the window, `None` within `clear` of its boundary.
    fn has(&self, conic: bool, u: f64, v: f64, clear: f64) -> Option<bool> {
        let mid = 0.5 * (self.us.0 + self.us.1);
        let u = mid + (u - mid + PI).rem_euclid(TAU) - PI;
        let r = if conic { (v.abs() * ALPHA.sin()).max(1e-3) } else { 1.0 };
        both(within(u, self.us, clear / r), within(v, self.vs, clear))
    }
}

struct Pose { conic: bool, outer: Win, holes: Vec<Win> }

fn pose(rng: &mut Rng, conic: bool, spline: bool) -> Pose {
    let stand = |rng: &mut Rng| match rng.below(3) { 0 => 0.0, 1 => rng.range(-1e-9, 1e-9), _ => rng.range(-0.9e-8, 0.9e-8) };
    let n = 1 + rng.below(4);
    // Columns of holes with gaps down to a few bands between them.
    let start = rng.range(-3.0, 3.0);
    let width = rng.range(0.6, 5.8);
    let gap = |rng: &mut Rng| if rng.below(2) == 0 { rng.log_uniform(5e-8, 1e-3) } else { rng.range(0.02, 0.2) };
    let base = if conic { rng.log_uniform(0.01, 1.0) } else { rng.range(-1.0, 1.0) };
    let tall = rng.range(0.5, 2.0);
    let mut holes = Vec::new();
    let step = width / n as f64;
    for i in 0..n {
        let u0 = start + step * i as f64 + gap(rng);
        let u1 = start + step * (i + 1) as f64 - gap(rng);
        // One or two up the column, the levels now and then shared.
        let (v0, v3) = (base + gap(rng), base + tall - gap(rng));
        let two = rng.below(2) == 0;
        let cut = base + tall * rng.range(0.3, 0.7);
        let g = gap(rng);
        let vs = if two { vec![(v0, cut - g), (cut + g, v3)] } else { vec![(v0, v3)] };
        for vs in vs {
            let us = if rng.below(4) == 0 { (u0, u0 + rng.log_uniform(1e-6, u1 - u0)) } else { (u0, u1) };
            if us.1 - us.0 > 1e-7 && vs.1 - vs.0 > 1e-7 {
                holes.push(Win { us, vs, d: stand(rng), spline: spline && rng.below(2) == 0 });
            }
        }
    }
    let outer = Win { us: (start, start + width), vs: (base, base + tall), d: stand(rng), spline: spline && rng.below(2) == 0 };
    Pose { conic, outer, holes }
}

impl Pose {
    fn edges(&self) -> Vec<Edge<f64>> {
        let mut e = self.outer.edges(self.conic, 1, false);
        for (i, h) in self.holes.iter().enumerate() {
            let mut c = h.edges(self.conic, 10 * (i as u64 + 1), true);
            for e in &mut c { e.cycle = i + 1; }
            e.extend(c);
        }
        e
    }
    fn truth(&self, u: f64, v: f64, clear: f64) -> Option<bool> {
        let mut t = self.outer.has(self.conic, u, v, clear);
        for h in &self.holes {
            t = both(t, h.has(self.conic, u, v, clear).map(|x| !x));
        }
        t
    }
    fn points(&self, rng: &mut Rng, n: usize) -> Vec<(f64, f64)> {
        let mut out: Vec<(f64, f64)> = Vec::new();
        let all: Vec<&Win> = core::iter::once(&self.outer).chain(&self.holes).collect();
        for _ in 0..n {
            let w = all[rng.below(all.len())];
            let (u, v) = (rng.range(w.us.0, w.us.1), rng.range(w.vs.0, w.vs.1));
            let (eu, ev) = ([w.us.0, w.us.1][rng.below(2)], [w.vs.0, w.vs.1][rng.below(2)]);
            let (ou, ov) = (offset(rng), offset(rng));
            let mut p = match rng.below(7) {
                0 => (rng.range(self.outer.us.0 - 0.5, self.outer.us.1 + 0.5), rng.range(self.outer.vs.0 - 0.3, self.outer.vs.1 + 0.3)),
                1 => (eu + ou, v),
                2 => (u, ev + ov),
                3 => (eu + ou, ev + ov),
                4 => (eu, ev + ov),
                5 => (eu + ou, ev),
                _ => out.last().map_or((u, v), |l| if rng.below(2) == 0 { (l.0 + ou, v) } else { (u, l.1 + ov) }),
            };
            if self.conic && rng.below(12) == 0 { p.1 = -p.1; }
            if self.conic && rng.below(12) == 0 { p.1 = rng.log_uniform(1e-9, 1e-2); }
            out.push(p);
        }
        out
    }
    fn region(&self, edges: Vec<Edge<f64>>) -> RuledFaceRegion<f64> {
        if self.conic { cone(edges, 3.0) } else { cylinder(edges) }
    }
}

fn run(conic: bool, spline: bool, what: &str, n: usize) {
    let mut rng = start(what);
    let mut t = Tally::default();
    for _ in 0..scaled(n) {
        let pose = pose(&mut rng, conic, spline);
        let edges = pose.edges();
        if edges.iter().any(|e| e.turn.is_none() && matches!(e.carrier, geom::Curve3::Circle(_))) { continue; }
        let (head, base) = (pose.region(edges.clone()), pose.region(bare(&edges)));
        let pts: Vec<_> = pose.points(&mut rng, 24).into_iter()
            .map(|(u, v)| (put(conic, u, v, 0.0), pose.truth(u, v, 4e-8))).collect();
        compare("", &mut t, (&head, &base), |r, p, placed, b| r.contains_beside(p, placed, b), &pts, b());
    }
    t.print(what);
}

#[test] fn probe_cylinder() { run(false, false, "cylinder", 300); }
#[test] fn probe_cylinder_splines() { run(false, true, "cylinder, splines", 100); }
#[test] fn probe_cone() { run(true, false, "cone", 300); }
#[test] fn probe_cone_splines() { run(true, true, "cone, splines", 100); }

fn lifted(r: &RuledFaceRegion<f64>, edges: Vec<Edge<Interval>>) -> RuledFaceRegion<Interval> {
    let surface = r.charted.surface().fixture_at(geom_core::lift::Embed);
    let on = Ruled::of(&surface).unwrap();
    let i = Interval::from_f64;
    let reach = match on {
        Ruled::Cylinder { .. } => RuledReach::Radius(i(1.0)),
        Ruled::Cone { apex, .. } => RuledReach::Apex(geom_brep::ExtentBall::fixture(apex, i(3.0))),
    };
    RuledFaceRegion { charted: Charted::record(Default::default(), &surface), surface: on, sense: r.sense, reach, edges }
}

/// Over boxes: the query a chart box of half-width `w`, and on a cylinder
/// each hole's height a parameter of the same box.
fn run_interval(conic: bool, spline: bool, what: &str, n: usize) {
    let mut rng = start(what);
    let mut t = Tally::default();
    for _ in 0..scaled(n) {
        let pose = pose(&mut rng, conic, spline);
        let edges = pose.edges();
        if edges.iter().any(|e| e.turn.is_none() && matches!(e.carrier, geom::Curve3::Circle(_))) { continue; }
        let w = match rng.below(3) { 0 => 0.0, 1 => rng.log_uniform(1e-12, 1e-9), _ => rng.log_uniform(1e-9, 1e-3) };
        let f = pose.region(edges.clone());
        let (_, mut lift) = crate::stand_rows::enclosed(&f.charted, &edges);
        let bx = Interval::from_bounds(-w, w);
        if !conic && rng.below(2) == 0 {
            let dz = Vec3::new(Interval::from_f64(0.0), Interval::from_f64(0.0), bx);
            for e in lift.iter_mut().filter(|e| e.cycle > 0) {
                e.carrier = match &e.carrier {
                    geom::Curve3::Circle(c) => geom::Curve3::circle(c.frame().origin() + dz, c.frame().axis(), geom_core::Size::fixture(c.radius()), c.u_ref()),
                    geom::Curve3::Line(l) => geom::Curve3::line(l.origin + dz, l.dir),
                    other => other.clone(),
                };
            }
        }
        let (head, base) = (lifted(&f, lift.clone()), lifted(&f, bare(&lift)));
        let pts: Vec<_> = pose.points(&mut rng, 12).into_iter().map(|(u, v)| {
            let (cu, cv) = (Interval::from_f64(u) + bx, Interval::from_f64(v) + bx);
            (head.charted.surface().eval(cu, cv), pose.truth(u, v, 4e-8 + 4.0 * w))
        }).collect();
        compare(&format!("box {w:e}"), &mut t, (&head, &base), |r, p, placed, b| r.contains_beside(p, placed, b), &pts, b());
    }
    t.print(what);
}

#[test] fn probe_interval_cylinder() { run_interval(false, false, "Interval cylinder", 60); }
#[test] fn probe_interval_cone() { run_interval(true, false, "Interval cone", 60); }
#[test] fn probe_interval_splines() { run_interval(false, true, "Interval cylinder, splines", 12); }

/// A straight run of `points`, creased at each inner one.
fn creases(k: u64, points: Vec<Point3<f64>>, smooth: bool) -> Edge<f64> {
    let n = points.len();
    if smooth {
        // One smooth piece, of the degree the points give.
        let mut knots = vec![0.0; n];
        knots.extend(vec![1.0; n]);
        let kv = geom_core::spline::KnotVector::clamped(knots, n - 1).unwrap();
        let net = geom::NurbsCurve3::new(kv, points, vec![1.0; n]).unwrap();
        return edge(k, geom::Curve3::Nurbs(std::sync::Arc::new(net)), (0.0, 1.0), true);
    }
    let mut knots = vec![0.0, 0.0];
    knots.extend((1..n - 1).map(|i| i as f64 / (n - 1) as f64));
    knots.extend([1.0, 1.0]);
    let kv = geom_core::spline::KnotVector::clamped(knots, 1).unwrap();
    let net = geom::NurbsCurve3::new(kv, points, vec![1.0; n]).unwrap();
    edge(k, geom::Curve3::Nurbs(std::sync::Arc::new(net)), (0.0, 1.0), true)
}

/// Thin holes with creased spline sides: is a point ever refused as
/// `CrossingUnread`, which `door_side` answers with `unreachable!`?
#[test]
fn probe_crossing_unread_creased() { crossing_unread(false); }
#[test]
fn probe_crossing_unread_smooth() { crossing_unread(true); }
fn crossing_unread(smooth: bool) {
    let mut rng = start("crossing unread");
    let mut seen = std::collections::BTreeMap::new();
    let mut shown = 0;
    for _ in 0..scaled(300) {
        let w = rng.log_uniform(5e-9, 1e-3);
        let l = rng.log_uniform(1e-4, 1.0);
        let m = 1 + rng.below(3);
        // Up the right side, down the left: out of a hole's own loop the
        // face lies on its right.
        let tip = |z| wall(0.0, z);
        let mut side = |s: f64| -> Vec<Point3<f64>> {
            let mut v = vec![tip(0.0)];
            for i in 1..=m { v.push(wall(s * w * rng.range(0.2, 1.0), l * (i as f64 + rng.range(-0.3, 0.3)) / (m + 1) as f64)); }
            v.push(tip(l));
            v
        };
        let (left, mut right) = (side(-1.0), side(1.0));
        right.reverse();
        let region = cylinder(vec![creases(1, left, smooth), creases(2, right, smooth)]);
        for _ in 0..4 {
            let u = w * rng.range(-1.5, 1.5);
            let z = if rng.below(2) == 0 { -l * rng.log_uniform(1e-3, 1.0) } else { l * rng.range(-0.5, 1.5) };
            let got = region.contains(wall(u, z), b());
            *seen.entry(crate::region::clear_probe::class(&got)).or_insert(0usize) += 1;
            if matches!(got, Err(RegionRefusal::CrossingUnread { .. })) && shown < 5 {
                shown += 1;
                let caught = std::panic::catch_unwind(|| {
                    let mut sides = crate::contain::review_sides(region.clone());
                    crate::one_region::door_side(&mut sides, wall(u, z), b())
                });
                let said = caught.map(|r| format!("{r:?}")).unwrap_or_else(|e| format!("PANIC {:?}", e.downcast_ref::<String>()));
                println!("w {w:e} l {l:e} m {m} at ({u:e}, {z:e}): door_side {said}\n  edges {:?}", region.edges.iter().map(|e| match &e.carrier { geom::Curve3::Nurbs(n) => format!("{:?}", n.control()), _ => String::new() }).collect::<Vec<_>>());
            }
        }
    }
    println!("{seen:?}");
}

/// What a vertex already placed leaves on the record of the next one: a wide
/// cone's hole read alone, the placed vertex by the apex or by the chart's cut,
/// at `-1` radian, where its azimuth is in band.
#[test]
fn a_placed_vertex_leaves_nothing_on_the_next_ones_record() {
    let mut edges = splined_window((2.0, 2.3), (1.0, 1.5), false, true);
    edges.reverse();
    for e in &mut edges { e.forward = !e.forward; }
    let region = cone(edges.clone(), 3.0);
    let (_, lift) = crate::stand_rows::enclosed(&region.charted, &edges);
    let boxed = lifted(&region, lift);
    fn read<T: geom_brep::ScalarLanes + geom::StoresFoot>(region: &RuledFaceRegion<T>, at: impl Fn(f64, f64) -> Point3<T>, (u, v): (f64, f64)) -> [(Result<Option<bool>, RegionRefusal>, usize); 2] {
        assert!(matches!(region.contains(at(u, v), b()), Ok(Some(true))), "the first vertex is placed");
        [vec![], vec![crate::region::Placed { at: at(u, v), side: crate::stands::Strict::In }]].map(|placed| {
            let bracket = geom_core::k_stats::Bracket::open();
            let got = region.contains_beside(at(0.7, 1.6), &placed, b());
            (got, bracket.finish().escalations.len())
        })
    }
    let i = Interval::from_f64;
    let mut red = Vec::new();
    for (what, first) in [("by the cut", (-1.0 + 4e-9 / (1.8 * ALPHA.sin()), 1.8)), ("by the apex", (0.7 + 0.5, 1.2e-8 / ALPHA.sin()))] {
        for (scalar, [alone, beside]) in [("f64", read(&region, on_cone, first)), ("Interval", read(&boxed, |u, v| boxed.charted.surface().eval(i(u), i(v)), first))] {
            println!("{what}, {scalar}: alone {alone:?}, beside {beside:?}");
            if alone.0 != beside.0 || beside.1 > alone.1 { red.push((what, scalar)); }
        }
    }
    assert!(red.is_empty(), "the placed vertex's azimuth is on the next one's record: {red:?}");
}

/// A creased hole under half a millimetre across on the unit cylinder, and a point under it that
/// no path reads: `door_side` answers it and does not panic.
#[test]
fn a_crossing_no_path_could_place_is_answered_by_door_side() {
    let at = |y: f64, z: f64| wall(y, z);
    let (top, lo) = (at(0.0, 0.2717), at(0.0, 0.0));
    let left = vec![lo, at(-1.805e-4, 0.08438), at(-2.476e-4, 0.12077), at(-2.981e-4, 0.20849), top];
    let right = vec![top, at(7.3e-5, 0.20636), at(1.503e-4, 0.13887), at(1.412e-4, 0.07252), lo];
    let region = cylinder(vec![creases(1, left, false), creases(2, right, false)]);
    let mut refused = 0;
    for i in 0..200 {
        let q = wall(-4e-4 + 4e-6 * f64::from(i), -0.1277);
        if matches!(region.contains(q, b()), Err(RegionRefusal::CrossingUnread { .. })) {
            refused += 1;
            let mut sides = crate::contain::review_sides(region.clone());
            let _ = crate::one_region::door_side(&mut sides, q, b());
        }
    }
    assert!(refused > 0, "no point of the scan is refused that way");
}
