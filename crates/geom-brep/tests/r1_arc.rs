//! Review probe: `ConicBranch::arc_over` over random poses, against the
//! implicit surfaces and the cone's own rulings.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom::{Curve3, Surface};
use geom_brep::{ClassCarrier, ExtentBall, PairSection, SectionRead};
use geom_core::{Band, NoLane, Point3, Tol, Vec3};

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn lg(&mut self, a: f64, b: f64) -> f64 { 10f64.powf(self.r(a, b)) }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v / n; }
        }
    }
}
fn perp(n: Vec3<f64>) -> Vec3<f64> {
    let u = if n.x.abs() < 0.7 { Vec3::unit_x() } else { Vec3::unit_y() };
    (u - n * u.dot(n)).normalize()
}

/// mode 0: generic open conics; 1: near the axis; 2: near parallel to a generator.
#[test]
fn sweep() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut g = R(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x9E3779B97F4A7C15));
    let n_cases: usize = std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(40000);
    for mode in 0..3 {
        let (mut built, mut empty, mut unminted, mut refused, mut parab, mut ell) = (0, 0, 0, 0, 0, 0);
        let (mut worst_cone, mut worst_plane, mut worst_gap, mut missing, mut bad_end) = (0f64, 0f64, 0f64, 0u32, 0u32);
        let mut why = std::collections::BTreeMap::<String, u32>::new();
        let mut max_spans = 0;
        for case in 0..n_cases {
            let scale = g.lg(-4., 2.);
            let alpha = match case % 4 { 0 => g.r(1f64, 89.), 1 => g.lg(-1., 1.), 2 => 90. - g.lg(-1., 1.), _ => g.r(10., 80.) }.to_radians();
            let (s, c) = alpha.sin_cos();
            let a = g.dir();
            let e1 = perp(a);
            let e2 = a.cross(e1);
            let apex = Point3::origin() + g.dir() * if g.u() < 0.3 { g.lg(0., 3.) } else { 0.0 };
            // the plane's angle to the axis: beta in [0, alpha] gives an open conic
            let beta = match mode {
                0 => g.r(0., alpha),
                1 => if g.u() < 0.5 { 0.0 } else { g.lg(-14., -2.) },
                _ => alpha + if g.u() < 0.5 { -1. } else { 1. } * g.lg(-14., -3.),
            };
            let az = g.r(0., 6.28);
            let rad = e1 * az.cos() + e2 * az.sin();
            // normal: perpendicular to a line at angle beta to the axis in the meridian plane
            let n = (rad * beta.cos() - a * beta.sin()).normalize();
            let d = scale * if mode == 1 { g.lg(-6., 0.) } else { g.lg(-3., 0.) };
            let q0 = apex + n * d;
            let plane = Surface::Plane { frame: geom::Frame::new(q0, n, perp(n)) };
            let cone = Surface::Cone { frame: geom::Frame::new(apex, a, e1), half_angle: geom::HalfAngle::fixture(alpha) };
            let centre = apex + a * (scale * g.r(-1., 1.)) + g.dir() * (scale * g.r(0., 1.));
            let region = ExtentBall::unsourced(centre, scale * g.r(0.2, 2.));
            let read = geom_brep::pair_section(&plane, &cone, Some(region), None::<NoLane>, band);
            let section: PairSection<f64> = match read {
                Ok(SectionRead::Built(s)) => s,
                Ok(_) => panic!("elsewhere"),
                Err(e) => { refused += 1; *why.entry(format!("{e:?}").chars().take(60).collect()).or_default() += 1; continue; }
            };
            let comps = section.counted().unwrap();
            let is_open = format!("{:?}", section.pose()).contains("OpenConic");
            if !is_open { ell += 1; }
            if format!("{:?}", section.pose()).contains("conic: Parabola") { parab += 1; }
            let mut arcs: Vec<(Curve3<f64>, (f64, f64))> = vec![];
            let mut un = false;
            for k in comps {
                match &k.carrier {
                    ClassCarrier::Span { curve, span } => arcs.push((curve.clone(), *span)),
                    ClassCarrier::Closed(cv) => arcs.push((cv.clone(), (0., core::f64::consts::TAU))),
                    ClassCarrier::Unminted(w) => { un = true; *why.entry(format!("unminted {w:?}")).or_default() += 1; }
                    _ => panic!("carrier"),
                }
            }
            if un { unminted += 1; continue; }
            if arcs.is_empty() { empty += 1 } else { built += 1 }
            let size = scale * 4. + (apex - Point3::origin()).norm();
            for (cv, (lo, hi)) in &arcs {
                if let Curve3::Nurbs(net) = cv { max_spans = max_spans.max(net.weights().len() - 2); }
                let ks: Vec<f64> = if let Curve3::Nurbs(net) = cv { let mut v = net.knot_values().values().to_vec(); v.dedup(); v } else { vec![*lo, *hi] };
                for w in ks.windows(2) { for i in 0..=8 {
                    let p = cv.eval(w[0] + (w[1] - w[0]) * i as f64 / 8.);
                    let v = p - apex;
                    let h = v.dot(a);
                    let rho = (v - a * h).norm();
                    worst_cone = worst_cone.max((rho * c - h.abs() * s).abs());
                    worst_plane = worst_plane.max((p - q0).dot(n).abs());
                }}
                if is_open { for t in [*lo, *hi] { if region.stand_off(cv.eval(t)) <= 0. { bad_end += 1; } } }
            }
            // coverage by rulings: every section point in the region on exactly one arc
            for i in 0..12 {
                let u = az + if i % 2 == 0 { g.r(-3.15, 3.15) } else { g.lg(-6., 0.) + if g.u() < 0.5 { 0. } else { core::f64::consts::PI } };
                let ru = a * c + (e1 * u.cos() + e2 * u.sin()) * s;
                let den = ru.dot(n);
                if den.abs() < 1e-14 { continue; }
                let p = apex + ru * (d / den);
                // the ruling's own conditioning
                let err = 1e-15 * (size + (d / den).abs()) / den.abs();
                if region.stand_off(p) >= -1e-9 - err || err > 1e-9 { continue; }
                let mut on = 0; let mut best = f64::INFINITY;
                for (cv, (lo, hi)) in &arcs {
                    if !is_open { on = 1; break; }
                    let vh = a.cross(n).normalize();
                    let ht = |t: f64| (cv.eval(t) - p).dot(vh);
                    let sg = (ht(*hi) - ht(*lo)).signum();
                    let (mut l, mut h) = (*lo, *hi);
                    for _ in 0..200 { let m = (l + h) / 2.; if ht(m) * sg < 0. { l = m } else { h = m } }
                    let dd = (cv.eval(l) - p).norm().min((cv.eval(h) - p).norm());
                    best = best.min(dd);
                    if dd < 2e-9 + 10. * err { on += 1; }
                }
                if on == 0 { missing += 1; worst_gap = worst_gap.max(best);
                    if missing < 6 { println!("  MISSING mode {mode} case {case}: alpha {} beta-alpha {:e} scale {scale:e} d {d:e} arcs {} best {best:e} in by {:e} err {err:e}", alpha.to_degrees(), beta - alpha, arcs.len(), region.stand_off(p)); }
                }
            }
        }
        println!("mode {mode}: built {built} empty {empty} unminted {unminted} refused {refused} parabolas {parab} not-open {ell}; worst metres cone {worst_cone:e} plane {worst_plane:e}; missing {missing} (gap {worst_gap:e}); ends inside region {bad_end}; most spans {max_spans}");
        println!("   {why:?}");
    }
}

/// Handover ellipse / parabola / hyperbola at a fixed region.
#[test]
fn handover() {
    let band = Band::linear(Tol::witness()).unwrap();
    for lever in [1.0, 100.0] {
    for alpha in [5f64, 30., 80.] {
        let alpha = alpha.to_radians();
        let mut line = String::new();
        for k in -140..=-10 {
          for sg in [-1., 1.] {
            let beta = alpha + sg * 10f64.powf(k as f64 / 10.);
            let n = Vec3::new(beta.cos(), 0., -beta.sin());
            let q0 = Point3::origin() + n * 0.3;
            let plane = Surface::Plane { frame: geom::Frame::new(q0, n, perp(n)) };
            let cone = Surface::Cone { frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()), half_angle: geom::HalfAngle::fixture(alpha) };
            let region = ExtentBall::unsourced(Point3::new(0., 0., lever / 2.), lever);
            let r = match geom_brep::pair_section(&plane, &cone, Some(region), None::<NoLane>, band) {
                Ok(SectionRead::Built(s)) => { let c = s.counted().unwrap(); let d = format!("{:?}", s.pose());
                    let k = if d.contains("Ellipse") {"E"} else if d.contains("conic: Parabola") {"P"} else {"H"};
                    format!("{k}{}{}", c.len(), if c.iter().any(|c| matches!(c.carrier, ClassCarrier::Unminted(_))) {"!"} else {""}) }
                Ok(_) => "else".into(), Err(_) => "x".into() };
            line += &format!("{}{}:{r} ", if sg > 0. {"+"} else {"-"}, k);
          }
        }
        // compress
        let toks: Vec<(char, i32, String)> = line.split_whitespace().map(|t| { let (a, b) = t.split_once(':').unwrap(); (a.chars().next().unwrap(), a[1..].parse().unwrap(), b.into()) }).collect();
        for sg in ['-', '+'] {
            let mut last = String::new(); let mut out = String::new();
            for (s, k, r) in &toks { if *s == sg && *r != last { out += &format!(" 1e{:.1}:{r}", *k as f64 / 10.); last = r.clone(); } }
            println!("lever {lever} alpha {:.0} side {sg}:{out}", alpha.to_degrees());
        }
    }}
}

/// The same reading at Interval on point inputs: never drops a branch the
/// f64 reading lists with a point well inside the region.
#[test]
fn at_interval() {
    use geom_core::{Interval, Real};
    let band = Band::linear(Tol::witness()).unwrap();
    let mut g = R(77);
    let iv = Interval::from_f64;
    let pt = |p: Point3<f64>| Point3::new(iv(p.x), iv(p.y), iv(p.z));
    let vc = |p: Vec3<f64>| Vec3::new(iv(p.x), iv(p.y), iv(p.z));
    let mut tally = std::collections::BTreeMap::<String, u32>::new();
    let n: usize = std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(3000);
    for case in 0..n {
        let alpha = g.r(5f64, 85.).to_radians();
        let a = g.dir(); let e1 = perp(a); let e2 = a.cross(e1);
        let apex = Point3::origin() + g.dir() * g.u();
        let beta = if case % 3 == 0 { alpha } else { g.r(0., alpha) };
        let az = g.r(0., 6.28);
        let rad = e1 * az.cos() + e2 * az.sin();
        let nn = (rad * beta.cos() - a * beta.sin()).normalize();
        let q0 = apex + nn * g.r(0.01, 0.8);
        let centre = apex + a * g.r(-1., 1.) + g.dir() * g.u();
        let rr = g.r(0.2, 2.);
        let name = |s: &str, c: Option<&[geom_brep::SectionComponent<Interval>]>| match c { None => s.to_string(), Some(c) => format!("{} arcs {} unminted", c.iter().filter(|c| matches!(c.carrier, ClassCarrier::Span { .. })).count(), c.iter().filter(|c| matches!(c.carrier, ClassCarrier::Unminted(_))).count()) };
        let f = geom_brep::pair_section(&Surface::Plane { frame: geom::Frame::new(q0, nn, perp(nn)) }, &Surface::Cone { frame: geom::Frame::new(apex, a, e1), half_angle: geom::HalfAngle::fixture(alpha) }, Some(ExtentBall::unsourced(centre, rr)), None::<NoLane>, band);
        let i = geom_brep::pair_section(&Surface::Plane { frame: geom::Frame::new(pt(q0), vc(nn), vc(perp(nn))) }, &Surface::Cone { frame: geom::Frame::new(pt(apex), vc(a), vc(e1)), half_angle: geom::HalfAngle::fixture(iv(alpha)) }, Some(ExtentBall::unsourced(pt(centre), iv(rr))), None::<NoLane>, band);
        let fs = match &f { Ok(SectionRead::Built(s)) => format!("{} listed", s.counted().unwrap().len()), Ok(_) => "else".into(), Err(_) => "refused".into() };
        let is = match &i { Ok(SectionRead::Built(s)) => name("", s.counted()), Ok(_) => "else".into(), Err(e) => name(&format!("{e:?}").chars().take(30).collect::<String>(), None) };
        *tally.entry(format!("{} f64 {fs} | Interval {is}", if case % 3 == 0 { "parabola" } else { "hyperbola" })).or_default() += 1;
    }
    println!("{tally:#?}");
}

/// Whether the section's two bounds are stated over the carried arc, at one
/// shape and random poses, as carried and with each span cut in `cut`.
#[test]
fn bounds_by_pose() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut g = R(5);
    for (al, f, x) in [(10f64, 0.9, 0.4), (10., 0.99, 0.4), (10., 1., 0.4), (10., 0., 0.4), (2., 0., 0.4), (30., 1., 0.05), (80., 0.99, 0.4)] {
        let (alpha, n) = (al.to_radians(), 60);
        let mut stated = std::collections::BTreeMap::<usize, usize>::new();
        let mut whys = std::collections::BTreeMap::<String, usize>::new();
        let mut spans = 0;
        for _ in 0..n {
            let a = g.dir(); let e1 = perp(a);
            let apex = Point3::origin() + g.dir() * g.u();
            let beta = f * alpha;
            let nn = (e1 * beta.cos() - a * beta.sin()).normalize();
            let q0 = apex + a * x + e1 * (x * 0.5 * alpha.tan());
            let plane = Surface::Plane { frame: geom::Frame::new(q0, nn, perp(nn)) };
            let cone = Surface::Cone { frame: geom::Frame::new(apex, a, e1), half_angle: geom::HalfAngle::fixture(alpha) };
            let region = ExtentBall::unsourced(apex + a * 0.5, 0.55);
            let Ok(SectionRead::Built(s)) = geom_brep::pair_section(&plane, &cone, Some(region), None::<NoLane>, band) else { panic!() };
            let c = s.counted().unwrap();
            let Some(Curve3::Nurbs(net)) = c.iter().find_map(|c| match &c.carrier { ClassCarrier::Span { curve, .. } => Some(curve.clone()), _ => None }) else { continue };
            let ks: Vec<f64> = { let mut k = net.knot_values().values().to_vec(); k.dedup(); k };
            spans = ks.len() - 1;
            for cut in [1usize, 4, 16] {
                let add: Vec<f64> = ks.windows(2).flat_map(|w| (1..cut).map(move |j| w[0] + (w[1] - w[0]) * j as f64 / cut as f64)).collect();
                let fine = net.refine_knots(&add).unwrap();
                match geom_brep::intersect::tube_bounds(&fine, (ks[0], ks[ks.len() - 1]), &plane, &cone, band) {
                    Ok(_) => *stated.entry(cut).or_default() += 1,
                    Err(e) => { stated.entry(cut).or_default(); *whys.entry(format!("cut {cut}: {e}")).or_default() += 1 }
                }
            }
        }
        println!("al {al} f {f} x {x} ({spans} spans): stated of {n}: {stated:?} {whys:?}");
    }
}
