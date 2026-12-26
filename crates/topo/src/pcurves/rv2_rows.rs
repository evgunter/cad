//! Review probes, second look.
use std::sync::Arc;
use geom::{NurbsSurface, Surface};
use geom_brep::{ChartAxis, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point2, Point3, Real};
use super::{ChartPeriods, DescribedChart, PinMiss, decide_plain_joint};

fn eps() -> f64 { geom_core::Tol::witness().eps() }
fn knots(d: usize, (a, b): (f64, f64)) -> KnotVector {
    let mut k = vec![a; d + 1];
    k.extend(vec![b; d + 1]);
    KnotVector::clamped(k, d).unwrap()
}
fn name(r: &Result<crate::joint::JointElement, PinMiss>) -> &'static str {
    match r {
        Ok(_) => "closes",
        Err(PinMiss::Discontinuity) => "GAP",
        Err(PinMiss::Escalated(..)) => "undecided",
        Err(PinMiss::NetStretchUndecided(..)) => "netstretch",
        Err(_) => "other",
    }
}
const RING: [(f64, f64); 4] = [(0.0, 1.0), (4.0, -3.0), (-4.0, -3.0), (0.0, 1.0)];
fn swept(at: &[(f64, f64)], d: usize, k: KnotVector, w: Vec<f64>) -> NurbsSurface<f64> {
    let _ = d;
    let c = at.iter().flat_map(|p| [0.0, 1.0].map(|z| Point3::new(p.0, p.1, z))).collect();
    NurbsSurface::new(k, knots(1, (0.0, 1.0)), c, w).unwrap()
}
/// (name, net, closed in u, closed in v)
fn nets() -> Vec<(&'static str, NurbsSurface<f64>, bool, bool)> {
    let mut twice = RING.to_vec();
    twice.extend(&RING[1..]);
    let twice_k = KnotVector::clamped(vec![0., 0., 0., 0., 0.5, 0.5, 0.5, 1., 1., 1., 1.], 3).unwrap();
    let mut w = vec![1.0; 8];
    w[7] = 3.0;
    let torus = RING.iter().flat_map(|&(x, y)| RING.map(|(p, z)| Point3::new(x * (9.0 + p), y * (9.0 + p), z))).collect();
    let e = eps();
    // a sheet out and back along one line: closed, and folded on itself
    let back = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (0.0, 0.0)];
    // one curve on two nets: the last row's weights and the ends' controls differ
    vec![
        ("ring", swept(&RING, 3, knots(3, (0.0, 1.0)), vec![1.0; 8]), true, false),
        ("ring on [2,5]", swept(&RING, 3, knots(3, (2.0, 5.0)), vec![1.0; 8]), true, false),
        ("ring on [.1,.7]", swept(&RING, 3, knots(3, (0.1, 0.7)), vec![1.0; 8]), true, false),
        ("ring twice", swept(&twice, 3, twice_k, vec![1.0; 14]), true, false),
        ("out and back", swept(&back, 3, knots(3, (0.0, 1.0)), vec![1.0; 8]), true, false),
        ("torus", NurbsSurface::new(knots(3, (0.0, 1.0)), knots(3, (0.0, 1.0)), torus, vec![1.0; 16]).unwrap(), true, true),
        ("weighted sides", swept(&RING, 3, knots(3, (0.0, 1.0)), w), true, false),
        ("closing 5e", swept(&[(0.0, 1.0), (4.0, -3.0), (-4.0, -3.0), (5.0 * e, 1.0)], 3, knots(3, (0.0, 1.0)), vec![1.0; 8]), false, false),
        ("closing 0.9e", swept(&[(0.0, 1.0), (4.0, -3.0), (-4.0, -3.0), (0.9 * e, 1.0)], 3, knots(3, (0.0, 1.0)), vec![1.0; 8]), true, false),
    ]
}
fn wrap(x: f64, (a, b): (f64, f64), closed: bool) -> f64 {
    if closed && !(a..=b).contains(&x) { x - ((x - a) / (b - a)).floor() * (b - a) } else { x }.clamp(a, b)
}
fn ask<T: geom_core::Decide>(net: &NurbsSurface<f64>, exit: [f64; 2], entry: [f64; 2], at: Point3<f64>, lift: fn(f64) -> T, band: Band) -> &'static str {
    let s = Surface::Nurbs(Arc::new(net.fixture_at(lift)));
    let image = Pcurve::iso_line_for_tests(entry, [0.0, 1.0]).unwrap();
    name(&decide_plain_joint(DescribedChart::of(&s), &image, T::zero(), Point2::new(lift(exit[0]), lift(exit[1])), at.map(lift), ChartPeriods::of(&s, band), band))
}
#[test]
fn rv2_a_long_gap_hides() {
    let e = eps();
    let band = Band::new(e, 10.0 * e).unwrap();
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed >> 11) as f64 / (1u64 << 53) as f64 };
    for (what, net, cu, cv) in nets() {
        let (du, dv) = (net.knot_values_u().domain(), net.knot_values_v().domain());
        let (pu, pv) = (du.1 - du.0, dv.1 - dv.0);
        assert_eq!(geom_brep::spline_net_closes(&net, ChartAxis::U, band), cu, "{what}");
        let mut tally = std::collections::BTreeMap::<String, (u32, f64, String)>::new();
        for i in 0..12000 {
            let (su, sv) = if i % 2 == 0 { (rnd() * 0.98 - 0.49, rnd() * 0.98 - 0.49) } else {
                let m = 10f64.powf(-rnd() * 13.0);
                (m * (rnd() - 0.5), m * (rnd() - 0.5))
            };
            let sv = if cv { sv } else { sv * (i % 3) as f64 / 2.0 };
            // exits: anywhere, on a share of the step at which it meets a seam, or a hair off one
            let share = (rnd() * 5.0).floor() / 4.0;
            let hair = if i % 5 == 0 { (rnd() - 0.5) * 4.0 * e } else { 0.0 };
            let lap = if cu { (rnd() * 3.0).floor() - 1.0 } else { 0.0 };
            let x0 = if i % 4 < 2 && cu { du.0 + (lap - su * share) * pu + hair } else { du.0 + (lap + if cu { rnd() } else { (0.5 - su).abs() * rnd() }) * pu };
            let share = (rnd() * 5.0).floor() / 4.0;
            let y0 = if cv { if i % 4 < 2 { dv.0 - sv * share * pv } else { dv.0 + rnd() * pv } } else { (0.5 - sv).clamp(0.0, 1.0) };
            let (exit, step) = ([x0, y0], [su * pu, sv * pv]);
            let again = if cu { (rnd() * 3.0).floor() - 1.0 } else { 0.0 };
            let entry = [x0 + step[0] + again * pu, y0 + step[1]];
            if !cu && !(du.0..=du.1).contains(&entry[0]) || !cu && !(du.0..=du.1).contains(&x0) { continue; }
            if !cv && !(dv.0..=dv.1).contains(&entry[1]) { continue; }
            let on = |t: f64| net.eval(wrap(x0 + t * step[0], du, cu), wrap(y0 + t * step[1], dv, cv));
            let pts: Vec<_> = (0..=64).map(|k| on(f64::from(k) / 64.0)).collect();
            let far = pts.iter().map(|p| p.distance(pts[0]).max(p.distance(pts[64]))).fold(0.0, f64::max);
            let ends = pts[0].distance(pts[64]);
            let class = if far <= e * (1.0 + 1e-3) { "0:in e" } else if far <= 10.0 * e { "1:in band" } else if far <= 100.0 * e { "2:to 100e" } else if far < 1e-3 { "3:to 1mm" } else { "4:past 1mm" };
            let at = net.eval(wrap(entry[0], du, cu), wrap(entry[1], dv, cv));
            for (scalar, got) in [("f64", ask::<f64>(&net, exit, entry, at, |x| x, band)), ("ivl", ask::<Interval>(&net, exit, entry, at, Interval::from_f64, band))] {
                let t = tally.entry(format!("{scalar} {class} {got}")).or_insert((0, 0.0, String::new()));
                t.0 += 1;
                if far >= t.1 { t.1 = far; t.2 = format!("exit {exit:?} entry {entry:?} ends {ends:.2e}"); }
            }
        }
        for (k, (n, far, at)) in tally { println!("RV2 {what} | {k}: {n}, longest {far:.3e} m ({:.3} e): {at}", far / e); }
    }
}
/// The seam's own jump, stated on both of its sides.
#[test]
fn rv2_a_jump_at_the_seam() {
    let e = eps();
    let band = Band::new(e, 10.0 * e).unwrap();
    let (_, net, ..) = nets().remove(6);
    for (x, y) in [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 1e-3 * e), (1.0, 0.1)] {
        let at = net.eval(wrap(y, (0.0, 1.0), true), 0.5);
        let jump = net.eval(x, 0.5).distance(net.eval(y, 0.5));
        println!("RV2 jump exit {x} entry {y}: model {jump:.3e} m: {} {}", ask::<f64>(&net, [x, 0.5], [y, 0.5], at, |x| x, band), ask::<Interval>(&net, [x, 0.5], [y, 0.5], at, Interval::from_f64, band));
    }
}
#[test]
fn rv2_barrel_cuts() {
    let tol = geom_core::Tol::witness();
    let e = tol.eps();
    let wall = crate::test_support_closed_wall::barrel(1.0, 0.0);
    for cuts in [(0.2, 0.7), (0.3, 0.95), (0.05, 0.5)] {
        for (r, g) in [(0.0, 0.0), (0.4, 0.4), (0.7, 0.0), (0.7, 0.7)] {
            let s = std::f64::consts::TAU;
            let got = crate::test_support_closed_wall::barrel_solid_stated_off(&wall, cuts, (r * e / s, g * e / s), tol);
            println!("RV2 body {cuts:?} rim+{r}e gen-{g}e: {}", match got {
                Ok(body) => format!("mints; tier3 {:?}", crate::validate_geometric(&body, tol).map(|_| "ok").map_err(|v| format!("{v:?}").chars().take(200).collect::<String>())),
                Err(m) => format!("{m:?}").chars().take(200).collect::<String>(),
            });
        }
    }
}

/// A vertex `3e` off a sphere's pole, two images 1 rad apart there: the band
/// `e` leaves the joint undecided, and a tighter one answers.
#[test]
fn rv_pole_tighter_tolerance() {
    let e = eps();
    let s = Surface::Sphere {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), geom_core::Vec3::unit_z(), geom_core::Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let v = std::f64::consts::FRAC_PI_2 - 3.0 * e;
    let image = Pcurve::iso_line_for_tests([0.0, v], [0.0, -0.1]).unwrap();
    for k in [1.0, 0.1, 0.01] {
        let band = Band::new(k * e, 10.0 * k * e).unwrap();
        let got = decide_plain_joint(DescribedChart::of(&s), &image, 0.0, Point2::new(1.0, v), s.eval(0.0, v), ChartPeriods::of(&s, band), band);
        match got {
            Err(miss) => println!("RV pole band {k}e: {}", super::joint_refusal(crate::HalfEdgeKey::default(), miss)),
            ok => println!("RV pole band {k}e: {}", name(&ok)),
        }
    }
}
