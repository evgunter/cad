//! STAGE-1 MEASUREMENT PROBE. Does not ship.
//!
//! Candidate per-axis speed bounds of a projected net image, read in
//! plain `f64` box arithmetic (not outward-rounded: this measures
//! looseness and cost, it certifies nothing), beside a dense sample of
//! the image's true per-axis speed from the chart map's own derivative.

use geom_core::spline::ParamRange;
use geom_core::Vec3;
use geom_core::Bounds as _;

use super::Pcurve;
use super::projected::{FramedCarrier, ProjectedChart, piece_controls, span_stretches};

/// One candidate's `(s_u, s_v)` at a cut count, with what it cost.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    /// Equal parts each knot-span stretch of the span was cut into.
    pub cuts: usize,
    /// `sup|C′|` of the part over its box's lever arm, worst part.
    pub lever: (f64, f64),
    /// The chart map's derivative over the part's position and
    /// derivative boxes, worst part.
    pub chart_map: (f64, f64),
    /// `Σ part bound × part length` of `chart_map`: a chart-length bound,
    /// what a non-uniform schedule would read.
    pub chart_map_length: (f64, f64),
    /// Seconds for the lever and chart-map readings together.
    pub seconds: f64,
    /// Parts read.
    pub parts: usize,
}

/// What the probe read of one image over one span.
#[derive(Clone, Debug)]
pub struct Probe {
    pub chart: &'static str,
    pub controls: usize,
    pub rational: bool,
    pub domain: (f64, f64),
    pub pieces_overlapped: usize,
    /// `Pcurve::speed_bound`'s answer today.
    pub today: Result<(f64, f64), super::NoSpeedBound>,
    /// Sampled `sup|u′|`, `sup|v′|` (20 000 samples of the chart map's
    /// derivative at the carrier).
    pub sampled: (f64, f64),
    /// Sampled least `ρ`, `|p|`, and on a torus the least tube distance.
    pub least: (f64, f64, f64),
    /// The whole control net's box levers `(ρ, |p|, tube)`.
    pub whole_box: (f64, f64, f64),
    /// The whole net's `sup|C′|` and the sampled `sup|C′|` on the span.
    pub carrier_speed: (f64, f64),
    /// Today's carrier speed over the lever of each overlapped piece's
    /// clipped box (`ProjectedImage::frame_box_clipped`), worst piece.
    pub per_piece: (f64, f64),
    /// Each overlapped knot span's own control window: its `p + 1`
    /// controls' box, and its `p` hodograph coefficients' box (no
    /// restriction, so no arithmetic on the controls but one difference).
    /// `(lever-style, chart-map-style, seconds)`.
    pub window: ((f64, f64), (f64, f64), f64),
    pub candidates: Vec<Candidate>,
    /// The adaptive reading: parts halved while the worst part's bound
    /// improves by more than 5 %, to at most 4096 parts.
    pub adaptive: Candidate,
}

type B = (f64, f64);

fn add(a: B, b: B) -> B {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: B, b: B) -> B {
    (a.0 - b.1, a.1 - b.0)
}
fn mul(a: B, b: B) -> B {
    let p = [a.0 * b.0, a.0 * b.1, a.1 * b.0, a.1 * b.1];
    (
        p.iter().copied().fold(f64::INFINITY, f64::min),
        p.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    )
}
fn sqr(a: B) -> B {
    let (l, h) = (a.0.abs().min(a.1.abs()), a.0.abs().max(a.1.abs()));
    if a.0 <= 0.0 && a.1 >= 0.0 {
        (0.0, h * h)
    } else {
        (l * l, h * h)
    }
}
fn mag(a: B) -> f64 {
    a.0.abs().max(a.1.abs())
}
fn root(a: B) -> B {
    (a.0.max(0.0).sqrt(), a.1.max(0.0).sqrt())
}
/// `mag(n)/lo(d)`, infinite where `d` reaches zero.
fn over(n: B, d: B) -> f64 {
    if d.0 > 0.0 { mag(n) / d.0 } else { f64::INFINITY }
}

fn hull(points: impl Iterator<Item = Vec3<f64>>) -> [B; 3] {
    let mut b = [(f64::INFINITY, f64::NEG_INFINITY); 3];
    for p in points {
        for (k, x) in [p.x, p.y, p.z].into_iter().enumerate() {
            b[k] = (b[k].0.min(x), b[k].1.max(x));
        }
    }
    b
}

fn major_of(chart: &ProjectedChart<f64>) -> Option<f64> {
    match *chart {
        ProjectedChart::Torus { major } => Some(major),
        _ => None,
    }
}

/// One part's lever and chart-map bounds from its position box and
/// derivative box.
fn part_bounds(chart: &ProjectedChart<f64>, pos: [B; 3], der: [B; 3]) -> ((f64, f64), (f64, f64)) {
    let [x, y, z] = pos;
    let [dx, dy, dz] = der;
    let rho_sq = add(sqr(x), sqr(y));
    let rho = root(rho_sq);
    let speed = root(add(add(sqr(dx), sqr(dy)), sqr(dz))).1;
    let cross = sub(mul(x, dy), mul(y, dx));
    let u_map = over(cross, rho_sq);
    let u_lever = if rho.0 > 0.0 { speed / rho.0 } else { f64::INFINITY };
    // ρ′ = (x·x′ + y·y′)/ρ.
    let rho_dot_num = add(mul(x, dx), mul(y, dy));
    match *chart {
        ProjectedChart::Plane => ((mag(dx), mag(dy)), (mag(dx), mag(dy))),
        ProjectedChart::Cylinder | ProjectedChart::Cone { .. } => {
            ((u_lever, speed), (u_map, speed))
        }
        ProjectedChart::Sphere => {
            let p_sq = add(rho_sq, sqr(z));
            let norm = root(p_sq);
            let v_lever = if norm.0 > 0.0 { speed / norm.0 } else { f64::INFINITY };
            // v′ = (ρ²·z′ − z·(x·x′ + y·y′)) / (ρ·|p|²).
            let num = sub(mul(rho_sq, dz), mul(z, rho_dot_num));
            let v_map = over(num, mul(rho, p_sq));
            ((u_lever, v_lever), (u_map, v_map))
        }
        ProjectedChart::Torus { major } => {
            let a = (rho.0 - major, rho.1 - major);
            let m_sq = add(sqr(a), sqr(z));
            let m = root(m_sq);
            let v_lever = if m.0 > 0.0 { speed / m.0 } else { f64::INFINITY };
            // v′ = ((ρ − R)·z′ − z·ρ′)/m², ρ′ = (x·x′ + y·y′)/ρ:
            // ((ρ − R)·ρ·z′ − z·(x·x′ + y·y′)) / (ρ·m²).
            let num = sub(mul(mul(a, rho), dz), mul(z, rho_dot_num));
            let v_map = over(num, mul(rho, m_sq));
            ((u_lever, v_lever), (u_map, v_map))
        }
    }
}

/// The parts of `[t0, t1]`: each knot-span stretch cut into `cuts`.
fn parts_of(net: &geom::NurbsCurve3<f64>, (t0, t1): (f64, f64), cuts: usize) -> Vec<(f64, f64)> {
    let range = ParamRange::new(t0, t1).expect("a forward span");
    let mut out = Vec::new();
    for s in span_stretches(net.knots_f64_interim(), range).expect("ordered") {
        let (a, b) = (s.start(), s.end());
        if b <= a {
            continue;
        }
        #[allow(clippy::cast_precision_loss)]
        for j in 0..cuts {
            let lo = a + (b - a) * j as f64 / cuts as f64;
            let hi = if j + 1 == cuts { b } else { a + (b - a) * (j + 1) as f64 / cuts as f64 };
            out.push((lo, hi));
        }
    }
    out
}

/// A part's position box and derivative box off its Bézier controls
/// (polynomial nets: the hodograph's hull).
fn part_boxes(net: &geom::NurbsCurve3<f64>, (a, b): (f64, f64)) -> ([B; 3], [B; 3]) {
    let q = piece_controls(net, ParamRange::new(a, b).expect("ordered"));
    let pos = hull(q.iter().map(|c| c.0));
    #[allow(clippy::cast_precision_loss)]
    let scale = (q.len() - 1) as f64 / (b - a);
    let der = hull(q.windows(2).map(|w| (w[1].0 - w[0].0) * scale));
    (pos, der)
}

fn read(
    net: &geom::NurbsCurve3<f64>,
    chart: &ProjectedChart<f64>,
    parts: &[(f64, f64)],
    cuts: usize,
    started: std::time::Instant,
) -> (Candidate, Vec<f64>) {
    let mut lever = (0.0f64, 0.0f64);
    let mut map = (0.0f64, 0.0f64);
    let mut length = (0.0, 0.0);
    let mut worst = Vec::with_capacity(parts.len());
    for &(a, b) in parts {
        let (pos, der) = part_boxes(net, (a, b));
        let (l, m) = part_bounds(chart, pos, der);
        lever = (lever.0.max(l.0), lever.1.max(l.1));
        map = (map.0.max(m.0), map.1.max(m.1));
        length = (length.0 + m.0 * (b - a), length.1 + m.1 * (b - a));
        worst.push(m.0.max(m.1));
    }
    (
        Candidate {
            cuts,
            lever,
            chart_map: map,
            chart_map_length: length,
            seconds: started.elapsed().as_secs_f64(),
            parts: parts.len(),
        },
        worst,
    )
}

/// The probe's reading of `image` over `(t0, t1)`; `None` off a projected
/// net image.
#[must_use]
#[allow(clippy::too_many_lines, clippy::missing_panics_doc)]
pub fn probe(image: &Pcurve<f64>, (t0, t1): (f64, f64)) -> Option<Probe> {
    let Pcurve::Projected(p) = image else {
        return None;
    };
    let FramedCarrier::Net(net) = p.carrier() else {
        return None;
    };
    let chart = p.chart();
    let name = match chart {
        ProjectedChart::Plane => "plane",
        ProjectedChart::Cylinder => "cylinder",
        ProjectedChart::Cone { .. } => "cone",
        ProjectedChart::Sphere => "sphere",
        ProjectedChart::Torus { .. } => "torus",
    };
    let rational = net.weights().windows(2).any(|w| w[0] != w[1]);
    // Sampled speeds from the chart map's derivative.
    let n = 20_000;
    let (mut su, mut sv, mut sc) = (0.0f64, 0.0f64, 0.0f64);
    let mut least = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
    #[allow(clippy::cast_precision_loss)]
    for i in 0..=n {
        let t = t0 + (t1 - t0) * f64::from(i) / f64::from(n);
        let c = net.eval(t);
        let d = net.deriv(t);
        let pt = |v: f64| (v, v);
        let pos = [pt(c.x), pt(c.y), pt(c.z)];
        let der = [pt(d.x), pt(d.y), pt(d.z)];
        let (_, m) = part_bounds(chart, pos, der);
        su = su.max(m.0);
        sv = sv.max(m.1);
        sc = sc.max(d.norm());
        let rho = c.x.hypot(c.y);
        let tube = major_of(chart).map_or(f64::NAN, |r| (rho - r).hypot(c.z));
        least = (least.0.min(rho), least.1.min(rho.hypot(c.z)), least.2.min(tube));
    }
    let whole = hull(net.control().iter().map(|q| Vec3::new(q.x, q.y, q.z)));
    let gap = |(lo, hi): B| lo.max(-hi).max(0.0);
    let far = |(lo, hi): B| lo.abs().max(hi.abs());
    let w_rho = gap(whole[0]).hypot(gap(whole[1]));
    let w_rho_hi = far(whole[0]).hypot(far(whole[1]));
    let w_tube = major_of(chart).map_or(f64::NAN, |r| {
        let g = (w_rho - r).max(r - w_rho_hi).max(0.0);
        g.hypot(gap(whole[2]))
    });
    let whole_box = (w_rho, w_rho.hypot(gap(whole[2])), w_tube);
    let whole_speed = net
        .map_scalar(<geom_core::interval::Interval as geom_core::interval::certification::Certification>::point)
        .speed_upper_bound()
        .get();
    let whole_speed = whole_speed.hi();
    // Today's speed over each overlapped piece's clipped box.
    let (lo, hi) = p.overlapped(t0, t1)?;
    let mut per_piece = (0.0f64, 0.0f64);
    for k in lo..=hi {
        let b = p.frame_box_clipped(k, t0, t1);
        let rho = gap(b.x).hypot(gap(b.y));
        let rho_hi = far(b.x).hypot(far(b.y));
        let second = match *chart {
            ProjectedChart::Sphere => rho.hypot(gap(b.z)),
            ProjectedChart::Torus { major } => {
                (rho - major).max(major - rho_hi).max(0.0).hypot(gap(b.z))
            }
            _ => 1.0,
        };
        per_piece = (
            per_piece.0.max(whole_speed / rho),
            per_piece.1.max(whole_speed / second),
        );
    }
    let started = std::time::Instant::now();
    let kv = net.knots_f64_interim();
    let knots = kv.knots();
    let deg = kv.degree();
    let ctrl = net.control();
    let range = ParamRange::new(t0, t1).expect("a forward span");
    let (first, last) = kv.span_range(range);
    let mut window = ((0.0f64, 0.0f64), (0.0f64, 0.0f64), 0.0);
    for i in first.index()..=last.index() {
        let Some(span) = kv.span(i) else { continue };
        if !kv.span_is_nonempty(i) {
            continue;
        }
        let w = span.window();
        let pos = hull(w.clone().map(|j| Vec3::new(ctrl[j].x, ctrl[j].y, ctrl[j].z)));
        #[allow(clippy::cast_precision_loss)]
        let der = hull((*w.start()..*w.end()).map(|j| {
            let d = ctrl[j + 1] - ctrl[j];
            Vec3::new(d.x, d.y, d.z) * (deg as f64 / (knots[j + deg + 1] - knots[j + 1]))
        }));
        let (l, m) = part_bounds(chart, pos, der);
        window.0 = (window.0.0.max(l.0), window.0.1.max(l.1));
        window.1 = (window.1.0.max(m.0), window.1.1.max(m.1));
    }
    window.2 = started.elapsed().as_secs_f64();
    let mut candidates = Vec::new();
    if !rational {
        for cuts in [1usize, 2, 4, 8, 16, 32, 64] {
            let started = std::time::Instant::now();
            let parts = parts_of(net, (t0, t1), cuts);
            candidates.push(read(net, chart, &parts, cuts, started).0);
        }
    }
    // Adaptive: halve the worst parts while the bound improves.
    let started = std::time::Instant::now();
    let mut parts = parts_of(net, (t0, t1), 1);
    let (mut best, mut worst) = read(net, chart, &parts, 0, started);
    while !rational && parts.len() < 4096 {
        let top = worst.iter().copied().fold(0.0, f64::max);
        let mut next = Vec::with_capacity(parts.len() * 2);
        for (&(a, b), &w) in parts.iter().zip(&worst) {
            // A part within 5 % of the worst is halved.
            if w >= 0.95 * top || !w.is_finite() {
                let mid = 0.5 * (a + b);
                next.extend([(a, mid), (mid, b)]);
            } else {
                next.push((a, b));
            }
        }
        let (cand, w) = read(net, chart, &next, 0, started);
        let was = mag(best.chart_map).max(best.chart_map.1);
        let now = cand.chart_map.0.max(cand.chart_map.1);
        let improved = !(now >= 0.95 * was);
        parts = next;
        worst = w;
        best = cand;
        if !improved {
            break;
        }
    }
    Some(Probe {
        chart: name,
        controls: net.control().len(),
        rational,
        domain: net.domain(),
        pieces_overlapped: hi - lo + 1,
        today: image.speed_bound(t0, t1),
        sampled: (su, sv),
        least,
        whole_box,
        carrier_speed: (whole_speed, sc),
        per_piece,
        window,
        candidates,
        adaptive: best,
    })
}

impl Probe {
    /// One table row.
    #[must_use]
    pub fn line(&self) -> String {
        let pair = |(a, b): (f64, f64)| format!("({a:.3e},{b:.3e})");
        let today = match self.today {
            Ok(s) => pair(s),
            Err(e) => format!("{e:?}"),
        };
        let mut s = format!(
            "{} ctrl={} rat={} pieces={} today={} sampled={} least(rho,|p|,m)=({:.3e},{:.3e},{:.3e}) \
             wholebox=({:.3e},{:.3e},{:.3e}) |C'|(bound,sampled)={} piece={} window(lever,map)={}{} {:.0}us",
            self.chart,
            self.controls,
            self.rational,
            self.pieces_overlapped,
            today,
            pair(self.sampled),
            self.least.0,
            self.least.1,
            self.least.2,
            self.whole_box.0,
            self.whole_box.1,
            self.whole_box.2,
            pair(self.carrier_speed),
            pair(self.per_piece),
            pair(self.window.0),
            pair(self.window.1),
            self.window.2 * 1e6,
        );
        for c in &self.candidates {
            s.push_str(&format!(
                "\n      cuts={:>2} parts={:>4} lever={} map={} maplen={} {:.1}us",
                c.cuts,
                c.parts,
                pair(c.lever),
                pair(c.chart_map),
                pair(c.chart_map_length),
                c.seconds * 1e6
            ));
        }
        let a = &self.adaptive;
        s.push_str(&format!(
            "\n      adaptive parts={} map={} {:.1}us",
            a.parts,
            pair(a.chart_map),
            a.seconds * 1e6
        ));
        s
    }
}
