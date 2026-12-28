//! Review rows: every arc kind on a spline wall, and what lies beside it.
use super::sibling_escalation_rows::{band, tol};
use super::*;
use geom::{Curve3, Frame, NurbsCurve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Interval, Real as _, Size};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * ((self.n() >> 11) as f64 / (1u64 << 53) as f64)
    }
    fn k(&mut self, n: usize) -> usize {
        (self.n() % n as u64) as usize
    }
}
type P3 = Point3<f64>;
/// A curve and its span in the direction the loop runs it.
type Leg = (Curve3<f64>, (f64, f64));
fn p(x: f64, y: f64) -> P3 {
    Point3::new(x, y, 0.0)
}
fn kv(d: usize, spans: usize) -> KnotVector {
    let mut k = vec![0.0; d + 1];
    k.extend((1..spans).map(|i| i as f64 / spans as f64));
    k.extend(vec![1.0; d + 1]);
    KnotVector::clamped(k, d).unwrap()
}
fn line(a: P3, b: P3, back: bool) -> Leg {
    let (l, len) = if back { geom::Line::chord(b, a) } else { geom::Line::chord(a, b) };
    (Curve3::Line(l), if back { (len, 0.0) } else { (0.0, len) })
}
fn net(pts: Vec<P3>, w: Vec<f64>) -> Leg {
    let d = pts.len() - 1;
    (Curve3::Nurbs(Arc::new(NurbsCurve3::new(kv(d, 1), pts, w).unwrap())), (0.0, 1.0))
}
fn xy(c: (f64, f64)) -> Frame<f64> {
    Frame::new(p(c.0, c.1), Vec3::unit_z(), Vec3::unit_x())
}
/// Loops of the plane `z = 0`, counterclockwise about `+z`.
fn loops(g: &mut R) -> Vec<(&'static str, Vec<Leg>)> {
    let c = (g.r(-0.2, 0.2), g.r(-0.2, 0.2));
    let r = g.r(0.4, 0.8);
    let circle = Curve3::Circle(geom::Circle::new(xy(c), Size::fixture(r)));
    let a0 = g.r(0.0, TAU);
    let sweep = g.r(0.6, 5.5);
    let ell = Curve3::Ellipse(geom::Ellipse::new(xy(c), Size::fixture(r), Size::fixture(g.r(0.2, 0.9))));
    let turned = Curve3::Circle(geom::Circle::new(
        Frame::new(p(c.0, c.1), -Vec3::unit_z(), Vec3::unit_x()),
        Size::fixture(r),
    ));
    let chord = |k: &Curve3<f64>, (a, b): (f64, f64)| line(k.eval(b), k.eval(a), false);
    let spiric = Curve3::Spiric {
        frame: Frame::new(p(c.0, -1.1), Vec3::unit_y(), Vec3::unit_z()),
        ring: geom::RingTorus::fixture(1.2, 0.5, tol()),
        offset: 0.3,
    };
    // The spiric's oval stands off along `axis × u_ref`: shifted to the origin.
    let mid = {
        let (a, b) = (spiric.eval(0.0), spiric.eval(PI));
        a.mid(b)
    };
    let spiric = Curve3::Spiric {
        frame: Frame::new(p(c.0, -1.1) - (mid - Point3::origin()) - Vec3::unit_z() * 0.0, Vec3::unit_y(), Vec3::unit_z()),
        ring: geom::RingTorus::fixture(1.2, 0.5, tol()),
        offset: 0.3,
    };
    let area = |k: &Curve3<f64>, s: (f64, f64)| {
        (0..64)
            .map(|i| {
                let q = |i: i32| k.eval(s.0 + (s.1 - s.0) * f64::from(i) / 64.0);
                let (a, b) = (q(i), q(i + 1));
                a.x * b.y - b.x * a.y
            })
            .sum::<f64>()
    };
    let whole = |k: &Curve3<f64>, s: (f64, f64)| if area(k, s) > 0.0 { s } else { (s.1, s.0) };
    let ring: Vec<P3> = (0..9)
        .map(|i| {
            let t = TAU * f64::from(i) / 9.0;
            let q = r * g.r(0.8, 1.2);
            p(c.0 + q * t.cos(), c.1 + q * t.sin())
        })
        .collect();
    let per = geom::PeriodicNurbs3::interpolate(&ring).unwrap();
    let len = per.period();
    let per = Curve3::Periodic(Arc::new(per));
    let quad: Vec<P3> = (0..4)
        .map(|i| {
            let t = a0 + TAU * (f64::from(i) + g.r(-0.25, 0.25)) / 4.0;
            p(c.0 + r * t.cos(), c.1 + r * t.sin())
        })
        .collect();
    let poly = |back: bool| -> Vec<Leg> { (0..4).map(|i| line(quad[i], quad[(i + 1) % 4], back)).collect() };
    let strut = {
        let inn = p(c.0, c.1);
        let mut v = vec![line(quad[0], quad[1], false), line(quad[1], quad[2], false), line(quad[2], quad[3], false), line(quad[3], quad[0], false)];
        v.push(line(quad[0], inn, false));
        v.push(line(quad[0], inn, true));
        let l = v.pop().unwrap();
        // Run back along the one carrier.
        v.push((v[4].0.clone(), (v[4].1.1, v[4].1.0)));
        let _ = l;
        v
    };
    let slope = 10f64.powf(g.r(-7.0, -1.0));
    let (h, w) = (g.r(0.2, 0.5), g.r(0.3, 0.8));
    let skew: Vec<P3> = vec![p(-w, -h), p(w, -h + slope), p(w, h), p(-w, h - slope)];
    let half = whole(&spiric, (0.0, TAU));
    let cut = (half.0, half.0 + (half.1 - half.0) * 0.45);
    vec![
        ("circle", vec![(circle.clone(), (a0, a0 + TAU))]),
        ("circle turned", vec![(turned.clone(), (a0 + TAU, a0))]),
        ("two arcs", vec![(circle.clone(), (a0, a0 + sweep)), (circle.clone(), (a0 + sweep, a0 + TAU))]),
        ("arc and chord", vec![(circle.clone(), (a0, a0 + sweep)), chord(&circle, (a0, a0 + sweep))]),
        ("back arc and chord", vec![(turned.clone(), (-a0, -a0 - sweep)), chord(&turned, (-a0, -a0 - sweep))]),
        ("ellipse", vec![(ell.clone(), (a0, a0 + TAU))]),
        ("ellipse and chord", vec![(ell.clone(), (a0, a0 + sweep)), chord(&ell, (a0, a0 + sweep))]),
        ("spiric", vec![(spiric.clone(), half)]),
        ("spiric and chord", vec![(spiric.clone(), cut), chord(&spiric, cut)]),
        ("periodic", vec![(per.clone(), whole(&per, (0.0, len)))]),
        ("periodic past its seam", vec![(per.clone(), whole(&per, (0.7 * len, 1.7 * len)))]),
        ("periodic and chord", {
            let s = whole(&per, (0.0, len));
            let d = s.1 - s.0;
            let s = (s.0 + 0.8 * d, s.0 + 1.3 * d);
            vec![(per.clone(), s), chord(&per, s)]
        }),
        ("lines", poly(false)),
        ("lines back", poly(true)),
        ("strut", strut),
        ("skew", (0..4).map(|i| line(skew[i], skew[(i + 1) % 4], i % 2 == 0)).collect()),
        ("conic net and line", {
            let (a, m, b) = (p(-w, -0.1), p(0.1, -1.1), p(w, 0.2));
            vec![net(vec![a, m, b], vec![1.0, g.r(0.5, 3.0), 1.0]), line(b, a, true)]
        }),
    ]
}
/// Flat walls over at least `[-1.5, 1.5]²`, charts of either hand.
fn flats(g: &mut R) -> Vec<(&'static str, NurbsSurface<f64>)> {
    let mut j = |x: f64, y: f64, s: f64| p(x + g.r(-s, s), y + g.r(-s, s));
    let bilinear = NurbsSurface::new(kv(1, 1), kv(1, 1), vec![j(-2.0, -2.0, 0.3), j(-2.0, 2.0, 0.3), j(2.0, -2.0, 0.3), j(2.0, 2.0, 0.3)], vec![1.0; 4]).unwrap();
    let grid: Vec<P3> = (0..16).map(|i| j(-2.4 + 1.6 * f64::from(i / 4), -2.4 + 1.6 * f64::from(i % 4), 0.22)).collect();
    let wu = [1.0, 0.6, 1.7, 1.0];
    let cubic = NurbsSurface::new(kv(3, 1), kv(3, 1), grid.clone(), vec![1.0; 16]).unwrap();
    let rational = NurbsSurface::new(kv(2, 2), kv(3, 1), grid, (0..16).map(|i| wu[i / 4]).collect()).unwrap();
    // A side collapsed to the point (-2.6, 0).
    let apex = p(-2.6, 0.0);
    let collapsed = NurbsSurface::new(kv(1, 1), kv(1, 1), vec![apex, apex, p(2.4, -4.2), p(2.4, 4.2)], vec![1.0; 4]).unwrap();
    vec![("bilinear", bilinear), ("cubic", cubic.clone()), ("transposed", cubic.transposed()), ("rational", rational), ("collapsed", collapsed)]
}
/// The curve moved by `by`.
fn rv_shift<T: geom_core::Real>(c: &Curve3<T>, by: Vec3<T>) -> Curve3<T> {
    let to = |f: &Frame<T>| Frame::new(f.origin() + by, f.axis(), f.u_ref());
    match c {
        Curve3::Line(l) => Curve3::Line(geom::Line { origin: l.origin + by, dir: l.dir }),
        Curve3::Circle(c) => Curve3::Circle(geom::Circle::new(to(&c.frame()), Size::fixture(c.radius()))),
        Curve3::Ellipse(e) => Curve3::Ellipse(geom::Ellipse::new(to(&e.frame()), Size::fixture(e.semi_axes().0), Size::fixture(e.semi_axes().1))),
        Curve3::Spiric { frame, ring, offset } => Curve3::Spiric { frame: to(frame), ring: *ring, offset: *offset },
        Curve3::Nurbs(n) => Curve3::Nurbs(Arc::new(n.map_points(|p| p + by))),
        Curve3::Periodic(n) => Curve3::Periodic(Arc::new(n.map_points(|p| p + by))),
    }
}
fn island<T: Decide>(surface: &Surface<T>, legs: &[(Curve3<T>, (T, T))], on: usize, sense: bool) -> Option<IslandReading<T>> {
    let wall = RingWall::of(surface).expect("a wall").into_owned();
    let arcs: Vec<_> = legs.iter().map(|(c, s)| LoopArc::Certified(CertifiedArc::unproven(c, *s).unwrap())).collect();
    let (c, (t0, t1)) = &legs[on];
    let q = c.mid_point(*t0, *t1);
    Some(IslandReading {
        wall,
        arcs: arcs.into(),
        arrives_on: on,
        q,
        sense: geom_brep::FaceSense::of_same_sense(sense),
        travel: c.deriv(geom::mid_param(*t0, *t1)) * (*t1 - *t0),
    })
}
fn seg(x: P3, a: P3, b: P3) -> f64 {
    let d = b - a;
    let t = ((x - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
    (x - (a + d * t)).norm()
}
fn within(legs: &[Leg], x: P3) -> (bool, f64) {
    let (mut odd, mut least) = (false, f64::INFINITY);
    for (c, (t0, t1)) in legs {
        let mut last = c.eval(*t0);
        for i in 1..=600 {
            let next = c.eval(t0 + (t1 - t0) * f64::from(i) / 600.0);
            least = least.min(seg(x, last, next));
            if (last.y > x.y) != (next.y > x.y) && x.x < last.x + (x.y - last.y) * (next.x - last.x) / (next.y - last.y) {
                odd = !odd;
            }
            last = next;
        }
    }
    (odd, least)
}
/// Points and whether each is in the loop: drawn in the sheet, and hairs off it.
fn probes(g: &mut R, legs: &[Leg], eps: f64) -> Vec<(P3, bool, f64)> {
    let mut out = Vec::new();
    for _ in 0..5 {
        let x = p(g.r(-1.2, 1.2), g.r(-1.2, 1.2));
        let (odd, least) = within(legs, x);
        if least > 1e-3 {
            out.push((x, odd, f64::INFINITY));
        }
    }
    let n = if legs.len() == 6 { 4 } else { legs.len() };
    for (c, (t0, t1)) in &legs[..n] {
        for hair in [2.0, 5.0, 11.0, 30.0, 1000.0] {
            let t = t0 + (t1 - t0) * g.r(0.08, 0.92);
            let along = c.deriv(t) * (t1 - t0);
            let left = Vec3::unit_z().cross(along).normalize();
            for side in [1.0, -1.0] {
                out.push((c.eval(t) + left * (side * hair * eps), side > 0.0, hair));
            }
        }
    }
    out
}
#[derive(Default)]
struct Tally {
    right: usize,
    wrong: usize,
    none: usize,
    open: usize,
    homed: usize,
    unhomed: usize,
}
fn effort() -> u64 {
    std::env::var("RV_N").ok().and_then(|v| v.parse().ok()).unwrap_or(3)
}
fn seed() -> u64 {
    std::env::var("RV_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1)
}
/// Claims 3, 4 and 5: `off` stands every edge off the wall, in shares of ε.
#[test]
fn rv_every_kind_on_a_flat_wall_homes_right() {
    let eps = band().zero();
    let mut tallies: BTreeMap<String, Tally> = BTreeMap::new();
    let mut wrongs = Vec::new();
    for n in 0..effort() {
        let mut g = R(seed() * 1000 + n);
        let walls = flats(&mut g);
        for (kind, legs) in loops(&mut g) {
            for (name, chart) in &walls {
                let off = [0.0, 0.9, -0.9, 0.99][g.k(4)] * eps;
                let lift = |c: &Curve3<f64>| rv_shift(c, Vec3::new(0.0, 0.0, off));
                let moved: Vec<Leg> = legs.iter().map(|(c, s)| (lift(c), *s)).collect();
                let sense = g.k(2) == 0;
                let normal = { let j = chart.ders(0.43, 0.57); (j.du.cross(j.dv).z > 0.0) == sense };
                let surface = Surface::Nurbs(Arc::new(chart.clone()));
                let isles: Vec<_> = (0..legs.len()).filter(|&i| legs.len() != 6 || i < 4).map(|on| island(&surface, &moved, on, sense).unwrap()).collect();
                for (x, held, hair) in probes(&mut g, &legs, eps) {
                    let key = format!("{kind:24} {}", if hair.is_finite() { format!("{hair:4}ε") } else { "clear".into() });
                    let t = tallies.entry(key).or_default();
                    let mut homed = false;
                    for isle in &isles {
                        let Ok(paths) = isle.wall.carrier.paths((x, isle.q), band()) else {
                            t.open += 1;
                            continue;
                        };
                        for path in paths {
                            match isle.read(path, band()) {
                                Ok(Some(said)) => {
                                    homed = true;
                                    if (said == Sign::Negative) == (held == normal) {
                                        t.right += 1;
                                    } else {
                                        t.wrong += 1;
                                        wrongs.push(format!("{kind} on {name} seed {n} off {off:e} sense {sense} at {x:?} q {:?} hair {hair} held {held}", isle.q));
                                    }
                                }
                                Ok(None) => t.none += 1,
                                Err(_) => t.open += 1,
                            }
                        }
                    }
                    if homed { t.homed += 1 } else { t.unhomed += 1 }
                }
            }
        }
    }
    for (k, t) in &tallies {
        println!("{k:32} right {:5} WRONG {:3} none {:5} open {:5} | homed {:4} unhomed {:3}", t.right, t.wrong, t.none, t.open, t.homed, t.unhomed);
    }
    for w in wrongs.iter().take(40) {
        println!("WRONG {w}");
    }
    assert!(wrongs.is_empty(), "{} wrong", wrongs.len());
}
/// Claim 7: a box of the edges against its members.
#[test]
fn rv_a_box_says_what_its_members_say() {
    let (mut said, mut differ, mut silent, mut records) = (0, 0, 0, 0);
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown = Vec::new();
    for (sd, n) in (1..=3u64).flat_map(|sd| (0..effort()).map(move |n| (sd, n))) {
        let mut g = R(sd * 7000 + n);
        let walls = flats(&mut g);
        for (kind, legs) in loops(&mut g) {
            for (name, chart) in &walls {
                let half = [1e-12, 1e-10, 5e-10, 3e-9, 1e-7][g.k(5)];
                let surface = Surface::Nurbs(Arc::new(chart.clone()));
                let boxed = Surface::Nurbs(Arc::new(chart.fixture_at(Interval::from_f64)));
                let wide = |x: f64| Interval::from_bounds(x - half, x + half);
                let up = if half < 6e-10 { 1.0 } else { 0.0 };
                let shift = |d: f64| legs.iter().map(|(c, s)| (rv_shift(c, Vec3::new(d, -0.6 * d, up * d)), *s)).collect::<Vec<Leg>>();
                let lifted: Vec<_> = legs.iter().map(|(c, (a, b))| (rv_shift(&c.fixture_at(geom_core::lift::Embed), Vec3::new(wide(0.0), wide(0.0) * Interval::from_f64(-0.6), wide(0.0) * Interval::from_f64(up))), (Interval::from_f64(*a), Interval::from_f64(*b)))).collect();
                let members: Vec<Vec<Leg>> = [-half, 0.0, half, g.r(-half, half), g.r(-half, half)].map(shift).into();
                let arcs: Vec<LoopArc<Interval>> = lifted.iter().map(|(c, s)| LoopArc::Certified(CertifiedArc::unproven(c, *s).unwrap())).collect();
                let each: Vec<Vec<LoopArc<f64>>> = members.iter().map(|m| m.iter().map(|(c, s)| LoopArc::Certified(CertifiedArc::unproven(c, *s).unwrap())).collect()).collect();
                let (wall, wall_boxed) = (Carrier::of(&surface).unwrap(), Carrier::of(&boxed).unwrap());
                let pts = probes(&mut g, &legs, band().zero());
                for _ in 0..10 {
                    let (x, y) = (pts[g.k(pts.len())], pts[g.k(pts.len())]);
                    let ends = (x.0.map(Interval::from_f64), y.0.map(Interval::from_f64));
                    let (Ok(own), Ok(paths)) = (wall.paths((x.0, y.0), band()), wall_boxed.paths(ends, band())) else { silent += 1; continue };
                    if own.len() != paths.len() { silent += 1; continue }
                    for (path, own) in paths.iter().zip(&own) {
                        let log = geom_core::k_stats::Bracket::open();
                        let box_says = path.parity(&arcs, None, band());
                        let log = log.finish();
                        let Ok(Some(box_says)) = box_says else { silent += 1; continue };
                        said += 1;
                        for (m, arcs) in each.iter().enumerate() {
                            let run = geom_core::k_stats::Bracket::open();
                            let says = own.parity(arcs, None, band());
                            let run = run.finish();
                            let line = |r: &geom_core::k_stats::Recorded| r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>();
                            if !matches!(says, Ok(Some(s)) if s == box_says) {
                                differ += 1;
                                shown.push(format!("{kind} {name} half {half:e} hairs {} {} member {m}: box {box_says} member {:?}", x.2, y.2, says.ok()));
                            } else if log.escalations.is_empty() && line(&log) != line(&run) {
                                records += 1;
                                let (a, b) = (line(&log), line(&run));
                                let at = a.iter().zip(&b).position(|(a, b)| a != b);
                                shown.push(format!("RECORD seed {sd} {kind} {name} half {half:e} hairs {} {} member {m} at {at:?} of {} {}: box {:?} member {:?}", x.2, y.2, a.len(), b.len(), at.map(|i| &a[i..a.len().min(i+3)]), at.map(|i| &b[i..b.len().min(i+3)])));
                                kinds.entry(format!("{:?} box {:?} member {:?}", (a.len(), b.len()) == (b.len(), a.len()), at.map(|i| a[i]), at.map(|i| b[i]))).and_modify(|n| *n += 1).or_insert(1);
                            }
                        }
                    }
                }
            }
        }
    }
    println!("records that differ {records}: {kinds:#?}");
    println!("box decided {said}, silent {silent}, members otherwise {differ}");
    for s in shown.iter().take(60) {
        println!("DIFFER {s}");
    }
    panic!("shown");
}
/// Claims 4 and 5 on walls that turn: a round rational wall closed along `u`,
/// down to its rim, its top an ellipse; and one that bends sharply at its rim.
#[test]
fn rv_a_turning_wall_homes_right() {
    let eps = band().zero();
    let mut tallies: BTreeMap<String, Tally> = BTreeMap::new();
    let mut wrongs = Vec::new();
    for n in 0..effort() * 6 {
        let mut g = R(seed() * 3000 + n);
        let bend = n % 2 == 1;
        // The profile of the wall in the plane z = 0, as a net; swept along z,
        // sheared so that no iso curve is square to the rim.
        let shear = Vec3::new(0.0, 0.0, 1.0);
        let radius = 10f64.powf(g.r(-5.0, -0.5));
        let (prof, w, at): (Vec<P3>, Vec<f64>, usize) = if bend {
            // Two arms and a tight parabola between them.
            (vec![p(-radius, radius), p(0.0, 0.0), p(radius, radius)], vec![1.0, 1.0, 1.0], 1)
        } else {
            let s = std::f64::consts::FRAC_1_SQRT_2;
            let sq = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (1.0, 0.0)];
            (sq.map(|(x, y)| p(x, y)).to_vec(), (0..9).map(|i| if i % 2 == 0 { 1.0 } else { s }).collect(), 4)
        };
        let top = if bend { 1.0 } else { 1.0 };
        let ku = if bend { kv(2, 1) } else { KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0], 2).unwrap() };
        let _ = at;
        let lean = g.r(-0.4, 0.4);
        let control: Vec<P3> = prof.iter().enumerate().flat_map(|(i, q)| {
            let tilt = if bend { lean * i as f64 } else { 0.0 };
            [*q + shear * (tilt * 0.0), *q + shear * (top + tilt)]
        }).collect();
        let chart = NurbsSurface::new(ku.clone(), kv(1, 1), control, w.iter().flat_map(|&w| [w, w]).collect()).unwrap();
        let surface = Surface::Nurbs(Arc::new(chart.clone()));
        // A patch from the rim z = 0 up, its sides rulings, its top a section.
        let (u0, u1) = if bend { (0.1, 0.9) } else { let a = g.r(0.02, 0.5); (a, a + g.r(0.1, 0.45)) };
        let off = [0.0, 0.9, -0.9][g.k(3)] * eps;
        let foot = |u: f64| chart.eval(u, 0.0);
        let out = |u: f64| { let q = foot(u); if bend { Vec3::unit_y() } else { (q - Point3::origin()).normalize() } };
        let lift = |u: f64, z: f64| foot(u) + out(u) * off + shear * z;
        let (z0, slant) = (g.r(0.3, 0.6), if bend { 0.0 } else { g.r(-0.2, 0.2) });
        let height = |u: f64| z0 + slant * foot(u).x;
        let (rim, crown): (Leg, Leg) = if bend {
            let c = Curve3::Nurbs(Arc::new(NurbsCurve3::new(ku.clone(), prof.iter().map(|q| *q + Vec3::unit_y() * off).collect(), w.clone()).unwrap()));
            ((c.clone(), (u0, u1)), (rv_shift(&c, Vec3::new(0.0, 0.0, z0)), (u1, u0)))
        } else {
            let ang = |u: f64| { let q = foot(u); q.y.atan2(q.x).rem_euclid(TAU) };
            let (a0, mut a1) = (ang(u0), ang(u1));
            if a1 < a0 { a1 += TAU; }
            let c = Curve3::Circle(geom::Circle::new(xy((0.0, 0.0)), Size::fixture(1.0 + off)));
            // The plane z = z0 + slant·x cuts the cylinder in this ellipse.
            let k = (1.0 + slant * slant).sqrt();
            let axis = Vec3::new(-slant / k, 0.0, 1.0 / k);
            let e = Curve3::Ellipse(geom::Ellipse::new(Frame::new(Point3::new(0.0, 0.0, z0), axis, Vec3::new(1.0 / k, 0.0, slant / k)), Size::fixture((1.0 + off) * k), Size::fixture(1.0 + off)));
            ((c, (a0, a1)), (e, (a1, a0)))
        };
        let legs: Vec<Leg> = vec![rim, line(lift(u1, 0.0), lift(u1, height(u1)), g.k(2) == 0), crown, line(lift(u0, height(u0)), lift(u0, 0.0), g.k(2) == 0)];
        let normal = { let j = chart.ders(0.5 * (u0 + u1), 0.4); j.du.cross(j.dv) };
        // The loop runs along +u then +v: counterclockwise in the chart.
        let _ = normal;
        for sense in [true, false] {
            let isles: Vec<_> = (0..4).map(|on| island(&surface, &legs, on, sense).unwrap()).collect();
            let mut pts = Vec::new();
            for _ in 0..8 {
                let (u, z) = (g.r(0.001, 0.999), g.r(0.0, 0.95));
                pts.push((u, z, "clear"));
            }
            for hair in [2.0, 5.0, 20.0, 1000.0] {
                let u = g.r(u0 + 0.02, u1 - 0.02);
                pts.push((u, hair * eps, "above the rim"));
                pts.push((u, height(u) - hair * eps * 1.1, "under the top"));
                pts.push((u, height(u) + hair * eps * 1.1, "over the top"));
                let speed = chart.ders(u0, 0.0).du.norm();
                pts.push((u0 - hair * eps / speed, 0.17, "beside a side"));
                pts.push((u1 - hair * eps / speed, 0.17, "beside a side"));
                pts.push((u1 - hair * eps / speed, hair * eps, "by a corner"));
                pts.push((u1 + hair * eps / speed, hair * eps, "by a corner"));
                pts.push((g.r(0.0, u0), 0.0, "on the rim"));
            }
            for (u, z, place) in pts {
                let x = foot(u) + shear * z;
                let edge = (u - u0).abs().min((u - u1).abs());
                if place == "clear" && (edge < 1e-3 || (z - height(u)).abs() < 1e-3) { continue; }
                let held = u0 < u && u < u1 && z < height(u);
                let t = tallies.entry(format!("{} {place}", if bend { "bent" } else { "round" })).or_default();
                let mut homed = false;
                for isle in &isles {
                    let Ok(paths) = isle.wall.carrier.paths((x, isle.q), band()) else { t.open += 1; continue };
                    for path in paths {
                        match isle.read(path, band()) {
                            Ok(Some(said)) => {
                                homed = true;
                                if (said == Sign::Negative) == (held == sense) { t.right += 1 } else {
                                    t.wrong += 1;
                                    wrongs.push(format!("{} {place} n {n} radius {radius:e} off {off:e} u {u} z {z} held {held} q {:?} u0 {u0} u1 {u1}", if bend { "bent" } else { "round" }, isle.q));
                                }
                            }
                            Ok(None) => t.none += 1,
                            Err(_) => t.open += 1,
                        }
                    }
                }
                if homed { t.homed += 1 } else { t.unhomed += 1 }
            }
        }
    }
    for (k, t) in &tallies {
        println!("{k:32} right {:5} WRONG {:3} none {:5} open {:5} | homed {:4} unhomed {:3}", t.right, t.wrong, t.none, t.open, t.homed, t.unhomed);
    }
    for w in wrongs.iter().take(40) {
        println!("WRONG {w}");
    }
    assert!(wrongs.is_empty(), "{} wrong", wrongs.len());
}

/// Claim 3 on the quadrics: a periodic spline round a loop of a cylinder and
/// of a sphere, whole, past its seam, and cut by a ruling or a parallel.
#[test]
fn rv_a_periodic_edge_on_a_quadric_homes_right() {
    let (mut right, mut wrong, mut none) = (0, 0, 0);
    for n in 0..effort() {
        let mut g = R(seed() * 500 + n);
        for ball in [false, true] {
            let (c, a, b) = (g.r(0.0, TAU), g.r(0.2, 0.9), g.r(0.2, 0.6));
            let at = |az: f64, z: f64| if ball { Point3::new(az.cos() * z.cos(), az.sin() * z.cos(), z.sin()) } else { Point3::new(az.cos(), az.sin(), z) };
            let ring: Vec<P3> = (0..512).map(|i| { let t = TAU * f64::from(i) / 512.0; at(c + a * t.cos(), b * t.sin()) }).collect();
            let per = geom::PeriodicNurbs3::interpolate(&ring).unwrap();
            let len = per.period();
            let per = Curve3::Periodic(Arc::new(per));
            let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
            let surface = if ball { Surface::Sphere { frame, radius: geom::Radius::fixture_at(1.0, tol()) } } else { Surface::Cylinder { frame, radius: geom::Radius::fixture_at(1.0, tol()) } };
            for span in [(0.0, len), (0.37 * len, 1.37 * len)] {
                let isle = island(&surface, &[(per.clone(), span)], 0, true).unwrap();
                for _ in 0..12 {
                    let (daz, z) = (g.r(-1.3, 1.3), g.r(-0.8, 0.8));
                    let held = (daz / a).powi(2) + (z / b).powi(2);
                    if (held - 1.0).abs() < 1e-3 { continue }
                    let Ok(paths) = isle.wall.carrier.paths((at(c + daz, z), isle.q), band()) else { none += 1; continue };
                    for path in paths {
                        match isle.read(path, band()) {
                            Ok(Some(s)) if (s == Sign::Negative) == (held < 1.0) => right += 1,
                            Ok(Some(_)) => { wrong += 1; println!("WRONG ball {ball} a {a} b {b} daz {daz} z {z}") }
                            _ => none += 1,
                        }
                    }
                }
            }
        }
    }
    println!("periodic on a quadric: right {right} wrong {wrong} none {none}");
    assert!(wrong == 0 && right > 0);
}
