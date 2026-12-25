//! Review probe: walls along the unit arc, built and measured without the
//! reader's own forms.
#![allow(clippy::pedantic, clippy::all, dead_code)]
use super::*;

/// A wall whose near row is the unit circle over `[0, angle]`.
#[derive(Clone, Debug)]
pub(super) struct W {
    pub angle: f64,
    pub ends: Vec<f64>,
    /// `[reach, slide]` alike all along, so the wall is a cone's band.
    pub leave: [f64; 2],
    /// The direction it leaves in, in the (radial, up) half plane, at the
    /// arc's two ends (radians), linear in the control index between them.
    pub turn: [f64; 2],
    pub far: f64,
    pub stray: Vec<[f64; 3]>,
    pub pose: [bool; 2],
}

impl W {
    pub fn arcs(&self) -> usize { self.ends.len() - 1 }
    /// At scale `r`, its direction turned on by `more`.
    pub fn at<T: Decide>(&self, r: T, more: T) -> Surface<T> {
        let n = self.arcs();
        let half = 0.5 * self.angle / n as f64;
        let (mut control, mut weights) = (vec![], vec![]);
        for i in 0..=2 * n {
            let (s, co) = (i as f64 * half).sin_cos();
            let (out, w) = if i % 2 == 0 { (1.0, self.ends[i / 2]) } else {
                (1.0 / half.cos(), half.cos() * (self.ends[i / 2] * self.ends[i / 2 + 1]).sqrt())
            };
            let x = i as f64 / (2 * n) as f64;
            let a = c::<T>(self.turn[0] + (self.turn[1] - self.turn[0]) * x) + more;
            let (rad, up) = (a.cos() * c(self.leave[0]), a.sin() * c(self.leave[0]));
            let tan = c::<T>(self.leave[1]);
            let d = self.stray[i];
            let near = [c::<T>(out * co + d[0]), c(out * s + d[1]), c(d[2])];
            let far = [
                near[0] + (rad * c(co) - tan * c(s)) * c(out),
                near[1] + (rad * c(s) + tan * c(co)) * c(out),
                near[2] + up,
            ];
            for q in [near, far] { control.push(Point3::new(q[0] * r, q[1] * r, q[2] * r)); }
            weights.push(c::<T>(w));
            weights.push(c::<T>(w * self.far));
        }
        let joints = (0..=n).map(|k| {
            let times = if k == 0 || k == n { 3 } else { 2 };
            (c::<T>(k as f64 / n as f64), core::num::NonZeroUsize::new(times).unwrap())
        }).collect();
        let along = geom_core::spline::Knots::new(joints, 2).unwrap();
        let mut chart = geom::NurbsSurface::new(along, bezier(2), control, weights).unwrap();
        if self.pose[0] { chart = chart.reversed_u(); }
        if self.pose[1] { chart = chart.reversed_v(); }
        Surface::Nurbs(std::sync::Arc::new(chart))
    }
    /// The chart's own parameters at the arc's angle `t`, by bisection on the
    /// chart itself.
    pub fn uv(&self, s: &Surface<f64>, t: f64) -> (f64, f64) {
        let chart = s.spline_chart().unwrap();
        let v0 = 0.0;
        let (mut lo, mut hi) = (0.0, 1.0);
        let mid = 0.5 * self.angle;
        for _ in 0..60 {
            let m = 0.5 * (lo + hi);
            let u = if self.pose[0] { -m } else { m };
            let q = chart.ders(u, v0).point;
            // The angle about the arc's middle, so no wrap below a turn.
            let (sm, cm) = mid.sin_cos();
            let a = mid + (q.y * cm - q.x * sm).atan2(q.x * cm + q.y * sm);
            if a < t { lo = m } else { hi = m }
        }
        let m = 0.5 * (lo + hi);
        (if self.pose[0] { -m } else { m }, v0)
    }
    /// The chart's unit normal at `t`: its own, and about the arc's tangent.
    pub fn normals(&self, s: &Surface<f64>, t: f64) -> [Vec3<f64>; 2] {
        let (u, w) = self.uv(s, t);
        let jet = s.spline_chart().unwrap().ders(u, w);
        let tangent = Vec3::new(-t.sin(), t.cos(), 0.0);
        let along = if jet.du.dot(tangent) > 0.0 { tangent } else { -tangent };
        [jet.du.cross(jet.dv).normalize(), along.cross(jet.dv).normalize()]
    }
}

pub(super) fn unit_arc<T: Decide>(r: T) -> Curve3<T> {
    Curve3::circle(p([0.0; 3]), v([0.0, 0.0, 1.0]), geom_core::Size::fixture(r), v([1.0, 0.0, 0.0]))
}

pub(super) fn rv_held(w: &W, s: &Surface<f64>, ends: (f64, f64)) -> Option<crate::PcurveCache<f64>> {
    let k = unit_arc(1.0);
    let row = crate::edge_nurbs::pick_arc_rim(&k, (0.0, w.angle), s, band()).ok()??;
    if !matches!(row, crate::Pcurve::IsoArc { .. }) { return None; }
    crate::PcurveCache::certify(row, ends.0, ends.1, &k, s, band()).ok()
}

pub(super) fn name<T: Decide>(got: &Option<Result<Contact<T>, Indeterminate>>) -> &'static str {
    match got {
        None | Some(Err(_)) => "undecided",
        Some(Ok(Contact::Touching)) => "touch",
        Some(Ok(Contact::Mixed { .. })) => "mixed",
        Some(Ok(Contact::Crossings { .. })) => "crossings",
        Some(Ok(Contact::Crossing(k))) => match k.sign { NonzeroSign::Positive => "pos", NonzeroSign::Negative => "neg" },
    }
}

/// A drawn wall; `flat` keeps its direction one all along.
pub(super) fn draw(rng: &mut test_utils::fuzz::Rng, angle: f64, base: f64, arcs: usize, stray: f64) -> W {
    let weighted = rng.below(3) > 0;
    W {
        angle,
        ends: (0..=arcs).map(|_| if weighted { rng.log_uniform(0.25, 4.0) } else { 1.0 }).collect(),
        leave: [rng.log_uniform(0.2, 0.9), rng.range(-0.4, 0.4)],
        turn: [base; 2],
        far: rng.log_uniform(0.4, 2.5),
        stray: (0..=2 * arcs).map(|_| core::array::from_fn(|_| if stray > 0.0 { rng.range(-stray, stray) } else { 0.0 })).collect(),
        pose: [rng.below(2) == 0, rng.below(2) == 0],
    }
}

/// `C'·(N+ x N-)`, by the faces' own normals and about the arc.
pub(super) fn sines(pair: [&W; 2], s: &[Surface<f64>; 2], t: f64) -> [f64; 2] {
    let tangent = Vec3::new(-t.sin(), t.cos(), 0.0);
    let (a, b) = (pair[0].normals(&s[0], t), pair[1].normals(&s[1], t));
    [a[0].cross(b[0]).dot(tangent), a[1].cross(b[1]).dot(tangent)]
}

fn class(pair: [&W; 2], ends: (f64, f64)) -> Option<(&'static str, [Surface<f64>; 2])> {
    let s = pair.map(|w| w.at(1.0, 0.0));
    let h = [rv_held(pair[0], &s[0], ends)?, rv_held(pair[1], &s[1], ends)?];
    let got = contact_over([(&s[0], Some(&h[0])), (&s[1], Some(&h[1]))], &unit_arc(1.0), ends, unit_arms(), band());
    Some((name(&got), s))
}

fn part(rng: &mut test_utils::fuzz::Rng, angle: f64, arcs: usize) -> (f64, f64) {
    let e = band().zero();
    let end = |rng: &mut test_utils::fuzz::Rng| match rng.below(3) {
        0 => angle * rng.range(0.0, 1.0),
        1 => (angle * rng.below(arcs + 1) as f64 / arcs as f64 + rng.range(-3.0, 3.0) * e).clamp(0.0, angle),
        _ => (angle * rng.below(arcs + 1) as f64 / arcs as f64).clamp(0.0, angle),
    };
    let (a, b) = (end(rng), end(rng));
    let (a, b) = (a.min(b), a.max(b));
    if b - a < 1e-3 * angle { (0.0, angle) } else { (a, b) }
}

/// Claim 5: the classes of one seeded draw, to compare across heads: two
/// walls holding one row number for number, and a wall against the arc's
/// plane. Each line also says whether the sampled sines contradict it.
#[test]
fn rv_print_classes() {
    let mut rng = test_utils::fuzz::pinned("rv_classes", 0x10925);
    for case in 0..1500 {
        let angle = rng.log_uniform(0.02, 5.5);
        let arcs = (angle / 2.6).ceil() as usize + rng.below(3);
        let base = rng.range(-3.1, 3.1);
        let one = draw(&mut rng, angle, base, arcs, 0.0);
        let mut two = draw(&mut rng, angle, base, arcs, 0.0);
        two.ends = one.ends.clone();
        let e = band().zero();
        let off = match rng.below(5) {
            0 => 0.0,
            1 => rng.range(-0.9, 0.9) * e,
            2 => rng.log_uniform(1.0, 300.0) * e,
            3 => rng.range(-1.5, 1.5),
            _ => std::f64::consts::PI + if rng.below(2) == 0 { 0.0 } else { 0.3 },
        };
        two.turn = if rng.below(4) == 0 { [base + off, base + rng.range(-0.6, 0.6)] } else { [base + off; 2] };
        let ends = if rng.below(2) == 0 { (0.0, angle) } else { part(&mut rng, angle, arcs) };
        let rows = class([&one, &two], ends).map(|r| r.0).unwrap_or("unheld");
        // The arc's plane, or one tilted about the arc's start by a hair or
        // no hair (then the edge is off it and no class is right).
        let mut flat = two.clone();
        let k = match rng.below(4) { 0 => 0.0, 1 => std::f64::consts::PI, 2 => rng.range(-0.9, 0.9) * e, _ => base };
        flat.turn = if rng.below(4) == 0 { [k, k + rng.range(-0.6, 0.6)] } else { [k; 2] };
        let s = flat.at(1.0, 0.0);
        let pl = plane::<f64>([0.3, -0.2, 0.0], [0.0, 0.0, if rng.below(2) == 0 { 1.0 } else { -1.0 }]);
        let planes = rv_held(&flat, &s, ends).map(|h| {
            let on = |first: bool| {
                let faces = if first { [(&pl, None), (&s, Some(&h))] } else { [(&s, Some(&h)), (&pl, None)] };
                name(&contact_over(faces, &unit_arc(1.0), ends, unit_arms(), band()))
            };
            [on(true), on(false)]
        }).unwrap_or(["unheld"; 2]);
        println!("CASE {case} rows {rows} plane {} {} | arcs {arcs} angle {angle:.3} off {off:.2e} ends {ends:?}", planes[0], planes[1]);
    }
}

/// Claim 3: the class against the sines of the faces' own normals.
#[test]
fn rv_class_is_the_faces_own() {
    let seed = std::env::var("RV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut rng = test_utils::fuzz::pinned("rv_faces", seed);
    let (zero, esc) = (band().zero(), band().escalate());
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    let mut bad = 0;
    for case in 0..1200 {
        let angle = rng.log_uniform(0.02, 5.5);
        let least = (angle / 2.8).ceil() as usize;
        let (a, b) = (least + rng.below(4), least + rng.below(4));
        let base = rng.range(-3.1, 3.1);
        let stray = if rng.below(2) == 0 { 0.0 } else { 0.4 * zero };
        let one = draw(&mut rng, angle, base, a, stray);
        let mut two = draw(&mut rng, angle, base, b, stray);
        let kind = rng.below(5);
        let sign = if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let off = sign * match kind {
            0 => 0.0,
            1 => rng.range(0.5, 1.5) * zero,
            2 => rng.range(0.5, 1.5) * esc,
            _ => rng.log_uniform(1e-3, 1.5),
        };
        let fold = if rng.below(4) == 0 { std::f64::consts::PI } else { 0.0 };
        two.turn = if kind == 4 { [base + fold + off, base + fold - off * rng.range(0.1, 2.0)] } else { [base + fold + off; 2] };
        let ends = if rng.below(2) == 0 { (0.0, angle) } else { part(&mut rng, angle, a) };
        let Some((got, s)) = class([&one, &two], ends) else { *seen.entry("unheld".into()).or_default() += 1; continue };
        *seen.entry(format!("{kind}:{got}")).or_default() += 1;
        let (mut lo, mut hi, mut own) = (f64::INFINITY, f64::NEG_INFINITY, 0.0_f64);
        for i in 1..60 {
            let t = ends.0 + (ends.1 - ends.0) * f64::from(i) / 60.0;
            let [raw, about] = sines([&one, &two], &s, t);
            lo = lo.min(about); hi = hi.max(about); own = own.max((raw - about).abs());
        }
        let noise = 1e-13;
        let wrong = match got {
            "touch" => lo < -zero - noise || hi > zero + noise,
            "pos" => lo < -zero,
            "neg" => hi > zero,
            "mixed" => (lo > zero && hi > zero) || (hi < -zero && lo < -zero) || (hi < zero && lo > -zero),
            _ => false,
        };
        // Undecided though the sampled sine is far from every border.
        let lost = got == "undecided" && (lo > 3.0 * esc || hi < -3.0 * esc || (hi.max(-lo) < 0.3 * zero));
        if wrong || lost {
            bad += 1;
            println!("{} case {case} kind {kind} {got} sines [{lo:e},{hi:e}] own-about {own:e} ends {ends:?} {one:?} {two:?}", if wrong { "WRONG" } else { "LOST" });
        }
    }
    println!("SEEN {seen:?} bad {bad}");
}

/// An edge that starts within the band past a joint of its walls' rows, the
/// walls sliding along the arc as they leave it, one each way: the class
/// against the sines about the arc, on exact copies.
#[test]
fn rv_an_end_within_the_band_of_a_joint() {
    let e = band().zero();
    println!("BAND zero {e:e} escalate {:e}", band().escalate());
    for slide in [0.2, 0.6, 2.0, 8.0] {
        for past in [0.0, 0.3, 0.95, 1.05] {
            for off in [0.0, 1.2e-8, -1.2e-8, 3e-8, -3e-8] {
                let mk = |s: f64, off: f64| W {
                    angle: 1.0, ends: vec![1.0; 3], leave: [0.2, s], turn: [1.5707963267948966 + off; 2],
                    far: 1.0, stray: vec![[0.0; 3]; 5], pose: [false; 2],
                };
                let (one, two) = (mk(slide, 0.0), mk(-slide, off));
                let ends = (0.5 + past * e, 1.0);
                let s = [one.at::<f64>(1.0, 0.0), two.at(1.0, 0.0)];
                let h = [rv_held(&one, &s[0], ends).unwrap(), rv_held(&two, &s[1], ends).unwrap()];
                let got = contact_over([(&s[0], Some(&h[0])), (&s[1], Some(&h[1]))], &unit_arc(1.0), ends, unit_arms(), band());
                let y: Vec<f64> = (1..20).map(|i| sines([&one, &two], &s, ends.0 + (ends.1 - ends.0) * f64::from(i) / 20.0)[1]).collect();
                let (lo, hi) = y.iter().fold((9.0_f64, -9.0_f64), |(l, h), &x| (l.min(x), h.max(x)));
                println!("JOINT slide {slide} past {past} off {off:e}: {} sampled [{lo:.3e},{hi:.3e}]", name(&got));
            }
        }
    }
}
