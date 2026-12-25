//! Review of PR 11245: readers of a carrier's weights with the door open,
//! over weights that are truly wide, against members of the box.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout, clippy::too_many_lines)]
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::sync::Arc;
use test_utils::fuzz;

type I = Interval;
fn pt(x: f64) -> I {
    I::from_bounds(x, x)
}
/// Whether two enclosures that must hold one number can.
fn meets(a: I, b: I) -> bool {
    !(a.is_certified() && b.is_certified()) || (a.lo() <= b.hi() && b.lo() <= a.hi())
}
#[derive(Default)]
struct Tally(BTreeMap<&'static str, [usize; 3]>, Vec<String>);
impl Tally {
    fn hold(&mut self, what: &'static str, wide: I, member: I, at: &str) {
        let e = self.0.entry(what).or_default();
        if !wide.is_certified() {
            e[1] += 1;
        } else {
            e[0] += 1;
            if !meets(wide, member) {
                e[2] += 1;
                self.1.push(format!("{what}: member {member:?} off {wide:?} {at}"));
            }
        }
    }
    fn say(&mut self, what: &'static str, ok: bool, at: &str) {
        let e = self.0.entry(what).or_default();
        e[0] += 1;
        if !ok {
            e[2] += 1;
            self.1.push(format!("{what}: {at}"));
        }
    }
    fn end(self) {
        for (k, [n, r, bad]) in &self.0 {
            println!("ROW {k}: {n} held, {r} refused, {bad} BAD");
        }
        for l in self.1.iter().take(12) {
            println!("BAD {l}");
        }
        assert!(self.1.is_empty());
    }
}
fn v3(p: Vec3<I>) -> [I; 3] {
    [p.x, p.y, p.z]
}
fn p3(p: Point3<I>) -> [I; 3] {
    [p.x, p.y, p.z]
}
const WIDTHS: [f64; 5] = [1e-13, 1e-9, 1e-5, 1e-2, 0.15];

struct Net {
    ku: KnotVector,
    kv: KnotVector,
    control: Vec<Point3<f64>>,
    nominal: Vec<f64>,
    half: f64,
}
impl Net {
    fn random(rng: &mut fuzz::Rng, k: usize) -> Self {
        let kv_of = |rng: &mut fuzz::Rng, p: usize, inner: bool| {
            let mut k = vec![0.0; p + 1];
            if inner {
                let at = rng.range(0.3, 0.7);
                k.extend(vec![at; 1 + rng.below(p)]);
            }
            k.extend(vec![1.0; p + 1]);
            KnotVector::clamped(k, p).unwrap()
        };
        let (pu, pv) = (1 + rng.below(3), 1 + rng.below(2));
        let (iu, iv) = (rng.unit() < 0.5, rng.unit() < 0.5);
        let ku = kv_of(rng, pu, iu);
        let kv = kv_of(rng, pv, iv);
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let mut control = Vec::new();
        for i in 0..nu {
            for j in 0..nv {
                #[allow(clippy::cast_precision_loss)]
                let (x, y) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
                control.push(Point3::new(
                    2.0 * x + rng.range(-0.1, 0.1),
                    1.5 * y + rng.range(-0.1, 0.1),
                    rng.range(0.6, 1.0),
                ));
            }
        }
        // By turns: all apart, one column for all (loft-like), one value.
        let mode = k % 3;
        let col: Vec<f64> = (0..nu).map(|_| rng.range(0.6, 1.4)).collect();
        let one = rng.range(0.6, 1.4);
        let nominal = (0..nu * nv)
            .map(|k| match mode {
                0 => rng.range(0.6, 1.4),
                1 => col[k / nv],
                _ => one,
            })
            .collect();
        Self { ku, kv, control, nominal, half: WIDTHS[(k / 3) % WIDTHS.len()] }
    }
    fn wide(&self) -> Vec<I> {
        (self.nominal.iter()).map(|w| I::from_bounds(w * (1.0 - self.half), w * (1.0 + self.half))).collect()
    }
    fn member(&self, rng: &mut fuzz::Rng) -> Vec<f64> {
        (self.wide().iter())
            .map(|w| match rng.below(4) {
                0 => w.lo(),
                1 => w.hi(),
                _ => (w.lo() + rng.unit() * (w.hi() - w.lo())).clamp(w.lo(), w.hi()),
            })
            .collect()
    }
    fn surface(&self, w: Vec<I>) -> NurbsSurface<I> {
        let c = self.control.iter().map(|p| Point3::new(pt(p.x), pt(p.y), pt(p.z))).collect();
        let k = |k: &KnotVector| Knots::from(k.clone()).fixture_at(pt);
        NurbsSurface::new(k(&self.ku), k(&self.kv), c, w).unwrap()
    }
    fn curve(&self, w: &[I]) -> NurbsCurve3<I> {
        let nv = self.kv.control_count();
        let c = self.control.iter().step_by(nv).map(|p| Point3::new(pt(p.x), pt(p.y), pt(p.z))).collect();
        NurbsCurve3::new(
            Knots::from(self.ku.clone()).fixture_at(pt),
            c,
            w.iter().step_by(nv).copied().collect(),
        )
        .unwrap()
    }
}

#[test]
fn surfaces() {
    let mut rng = fuzz::start("rv11245-surfaces");
    let mut t = Tally::default();
    for k in 0..fuzz::scaled(150) {
        let net = Net::random(&mut rng, k);
        let wide = net.surface(net.wide());
        let at = format!("net {k} half {:e}", net.half);
        let cut = [0.5, 0.45];
        // The doors that compare, or that mean something at numbers alone.
        t.say("a wide net has no numbers", wide.point_weights().is_none() && wide.constant_weight().is_none(), &at);
        t.say("interior_iso_u refuses", crate::interior_iso_u(&wide, pt(0.37)).is_err(), &at);
        t.say("offset arm cells refuse", crate::ChartArmCells::at_own_count(&wide).is_err(), &at);
        let (su, sv) = wide.stretch_sup();
        let (fu, fv) = (wide.stretch_floor(true), wide.stretch_floor(false));
        let area = wide.area_floor();
        let boxes = crate::ssi::enclose::NurbsBoxes::new(&wide);
        let turned = wide.transposed();
        let back = wide.reversed_u();
        for _ in 0..4 {
            let w = net.member(&mut rng);
            let m = net.surface(w.iter().map(|&w| pt(w)).collect());
            for _ in 0..5 {
                let (u, v) = (rng.unit(), rng.unit());
                let (iu, iv) = (pt(u), pt(v));
                let (a, b) = (wide.ders(iu, iv), m.ders(iu, iv));
                for (what, a, b) in [
                    ("ders point", p3(a.point), p3(b.point)), ("ders du", v3(a.du), v3(b.du)), ("ders dv", v3(a.dv), v3(b.dv)),
                    ("ders duu", v3(a.duu), v3(b.duu)), ("ders duv", v3(a.duv), v3(b.duv)), ("ders dvv", v3(a.dvv), v3(b.dvv)),
                    ("eval", p3(wide.eval(iu, iv)), p3(b.point)),
                    ("point_eval", p3(wide.point_eval(u, v)), p3(b.point)),
                    ("transposed", p3(turned.eval(iv, iu)), p3(b.point)),
                    ("reversed", p3(back.eval(pt(0.0) - iu, iv)), p3(b.point)),
                ] {
                    for i in 0..3 { t.hold(what, a[i], b[i], &at); }
                }
                let d = 0.02;
                let (w0, w1) = (((u - d).max(0.0), (u + d).min(1.0)), ((v - d).max(0.0), (v + d).min(1.0)));
                let r = wide.rect_enclosure(w0, w1);
                for i in 0..3 { t.hold("rect_enclosure", p3(r)[i], p3(b.point)[i], &at); }
                if let Some(win) = crate::ssi::enclose::UvWindow::new(w0.0, w0.1, w1.0, w1.1) {
                    let x = boxes.rect_box(win);
                    for (a, b) in [x.x, x.y, x.z].into_iter().zip(p3(b.point)) { t.hold("rect_box", a, b, &at); }
                    for (along, d) in [(true, b.du), (false, b.dv)] {
                        let x = boxes.deriv_box(win, along);
                        for (a, b) in [x.x, x.y, x.z].into_iter().zip(v3(d)) { t.hold("deriv_box", a, b, &at); }
                        let sup = boxes.speed_sup(win, along);
                        t.say("speed_sup", !(sup < d.norm().lo()), &at);
                    }
                }
                let (nu, nv) = (b.du.norm(), b.dv.norm());
                t.say("stretch_sup", !(su.get().hi() < nu.lo() || sv.get().hi() < nv.lo()), &at);
                t.say("stretch_floor", !(fu.lo() > nu.hi() || fv.lo() > nv.hi()), &at);
                t.say("area_floor", !(area.lo() > b.du.cross(b.dv).norm().hi()), &at);
            }
            // The boundary rows.
            for end in [false, true] {
                let (a, b) = (crate::boundary_iso_u(&wide, end).unwrap(), crate::boundary_iso_u(&m, end).unwrap());
                let (c, d) = (crate::boundary_iso_v(&wide, end).unwrap(), crate::boundary_iso_v(&m, end).unwrap());
                let s = pt(rng.unit());
                for i in 0..3 {
                    t.hold("boundary_iso_u", p3(a.eval(s))[i], p3(b.eval(s))[i], &at);
                    t.hold("boundary_iso_v", p3(c.eval(s))[i], p3(d.eval(s))[i], &at);
                }
            }
        }
    }
    t.end();
}

#[test]
fn curves() {
    let mut rng = fuzz::start("rv11245-curves");
    let mut t = Tally::default();
    for k in 0..fuzz::scaled(300) {
        let net = Net::random(&mut rng, k);
        let wide = net.curve(&net.wide());
        let at = format!("net {k} half {:e}", net.half);
        let memo = wide.with_span_memo();
        let insert = wide.insert_knot(0.5, 1);
        let split = wide.split_at(0.45);
        let up = wide.elevate_degree(1);
        let breaks: Vec<f64> = net.ku.breakpoints().collect();
        let removed = (breaks.len() > 2).then(|| wide.remove_knot(breaks[1], 1)).and_then(Result::ok);
        let (lo, hi) = (wide.speed_lower_bound(), wide.speed_upper_bound());
        let accel = wide.accel_upper_bound();
        let length = wide.length_upper_bound(pt(0.2), pt(0.8));
        let spans = wide.span_speed_upper_bounds();
        for _ in 0..4 {
            let w: Vec<I> = net.member(&mut rng).into_iter().map(pt).collect();
            let m = net.curve(&w);
            let mut len = 0.0;
            let mut last = m.eval(pt(0.2));
            for i in 1..=60 {
                let p = m.eval(pt(0.2 + 0.01 * f64::from(i)));
                len += p.distance(last).lo();
                last = p;
            }
            t.say("length_upper_bound", !(length.hi() < len - 1e-12), &at);
            for _ in 0..6 {
                let s = rng.unit();
                let (a, b) = (wide.ders(pt(s)), m.ders(pt(s)));
                let mut rows = vec![("ders p", p3(a.0), p3(b.0)), ("ders d1", v3(a.1), v3(b.1)), ("ders d2", v3(a.2), v3(b.2)),
                    ("reversed", p3(wide.reversed().eval(pt(0.0) - pt(s))), p3(b.0))];
                if let Ok(c) = &insert { rows.push(("insert_knot", p3(c.eval(pt(s))), p3(b.0))); }
                if let Ok(c) = &up { rows.push(("elevate", p3(c.eval(pt(s))), p3(b.0))); }
                if let Ok((l, r)) = &split {
                    rows.push(("split_at", p3(if s < 0.45 { l } else { r }.eval(pt(s))), p3(b.0)));
                }
                let (s0, s1) = ((s - 0.01).max(0.0), (s + 0.01).min(1.0));
                if let Some(e) = wide.span_enclosure(s0, s1) { rows.push(("span_enclosure", p3(e), p3(b.0))); }
                if let Some(e) = memo.span_enclosure(s0, s1) { rows.push(("span_enclosure memo", p3(e), p3(b.0))); }
                if let Some(e) = wide.span_deriv(s0, s1) { rows.push(("span_deriv", v3(e), v3(b.1))); }
                for (what, a, b) in rows { for i in 0..3 { t.hold(what, a[i], b[i], &at); } }
                if let Some((c, bound)) = &removed {
                    let off = c.eval(pt(s)).distance(b.0);
                    t.say("remove_knot", !(off.lo() > bound.hi()), &at);
                }
                let n = b.1.norm();
                t.say("speed_lower", !(lo.get().lo() > n.hi()), &at);
                t.say("speed_upper", !(hi.get().hi() < n.lo()), &at);
                t.say("accel_upper", !(accel.hi() < b.2.norm().lo()), &at);
                if let Some(spans) = &spans {
                    for ((a, b), sup) in spans {
                        if a.lo() <= s && s <= b.hi() { t.say("span speeds", !(sup.hi() < n.lo()) || s == a.lo() || s == b.hi(), &at); }
                    }
                }
            }
        }
        if insert.is_err() { t.say("insert refused", true, &at); }
        if up.is_err() { t.say("elevate refused", true, &at); }
        if split.is_err() { t.say("split refused", true, &at); }
        if removed.is_none() { t.say("remove refused or no knot", true, &at); }
    }
    t.end();
}

/// The quadrature lanes: a rectangle and a diagonal cut, and a curved image.
#[test]
fn volumes() {
    use crate::props::quad::{KERNEL_QUESTION_WORK, PatchNet, RoundWindow, TrimChord, TrimPiece, nurbs_patch_face, trimmed_patch_face_rounds};
    let mut rng = fuzz::start("rv11245-volumes");
    let mut t = Tally::default();
    let band = Band::linear(Tol::witness()).unwrap();
    for k in 0..fuzz::scaled(30) {
        let net = Net::random(&mut rng, k);
        let c: Vec<[I; 3]> = net.control.iter().map(|p| [pt(p.x), pt(p.y), pt(p.z)]).collect();
        let at = format!("net {k} half {:e}", net.half);
        let run = |w: &[I]| {
            let n = PatchNet::enclosed(&net.ku, &net.kv, &c, w).unwrap();
            let mut rounds = 0;
            let rect = nurbs_patch_face::<f64>(&n, (0.0, 1.0, 0.0, 1.0), 7.0, 0.0, band, &mut |_, _| { rounds += 1; Ok(rounds > 1) });
            let q = |x: f64, y: f64| (pt(x), pt(y));
            let chord = |a, b, piece: Option<TrimPiece>| TrimChord { a, b, piece, forward: true, env: pt(0.0) };
            let bow = TrimPiece::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![q(1.0, 1.0), q(0.7, 0.3), q(0.0, 0.0)], vec![1.0; 3],
            ).unwrap();
            let chords = [chord(q(0.0, 0.0), q(1.0, 0.0), None), chord(q(1.0, 0.0), q(1.0, 1.0), None), chord(q(1.0, 1.0), q(0.0, 0.0), Some(bow))];
            let mut rounds = 0;
            let trim = trimmed_patch_face_rounds::<f64>(&n, &[&chords], band, RoundWindow::schedule(KERNEL_QUESTION_WORK), None, &mut |_, _| { rounds += 1; Ok(rounds > 1) });
            [rect, trim]
        };
        let Ok(wide) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&net.wide()))) else {
            println!("SAID panic on wide weights, {at}");
            continue;
        };
        println!("SAID width {at}: {:?} {:?}", wide[0].as_ref().map(|r| r.bounds.flux.hi() - r.bounds.flux.lo()).ok(), wide[1].as_ref().map(|r| r.bounds.flux.hi() - r.bounds.flux.lo()).ok());
        for _ in 0..3 {
            let w: Vec<I> = net.member(&mut rng).into_iter().map(pt).collect();
            for (i, (a, b)) in wide.iter().zip(run(&w)).enumerate() {
                let what = [["rect flux", "rect area", "rect refused"], ["trim flux", "trim area", "trim refused"]][i];
                match (a, b) {
                    (Ok(a), Ok(b)) => {
                        t.hold(what[0], a.bounds.flux, b.bounds.flux, &at);
                        t.hold(what[1], a.bounds.area, b.bounds.area, &at);
                    }
                    (Err(_), _) => t.say(what[2], true, &at),
                    (Ok(_), Err(e)) => println!("member refuses {i}: {e:?}"),
                }
            }
        }
    }
    t.end();
}

/// The certified composites, the section reader, the iso image and one net
/// against another, at weights that are wide.
#[test]
fn certificates() {
    use crate::{ChartLine, Pcurve, PcurveCache};
    let mut rng = fuzz::start("rv11245-certificates");
    let mut t = Tally::default();
    let band = Band::linear(Tol::witness()).unwrap();
    let outcome = |r: &Result<PcurveCache<I>, crate::PcurveCertifyError>| match r {
        Ok(_) => "passes".to_string(),
        Err(e) => format!("{e:?}").chars().take(90).collect(),
    };
    let mut said = BTreeMap::<String, usize>::new();
    for k in 0..fuzz::scaled(30) {
        let net = Net::random(&mut rng, k);
        let wide = net.surface(net.wide());
        let at = format!("net {k} half {:e}", net.half);
        // A wall under its own boundary column: member by member the image is
        // the carrier only where the two weights are one.
        for (line, row) in [
            (ChartLine::column(pt(0.0)), crate::boundary_iso_u(&wide, false).unwrap()),
            (ChartLine::row(pt(1.0)), crate::boundary_iso_v(&wide, true).unwrap()),
        ] {
            let got = PcurveCache::certify(
                Pcurve::IsoLine { line, at0: pt(0.0), rate: pt(1.0) },
                pt(0.0), pt(1.0),
                &Curve3::Nurbs(Arc::new(row)), &Surface::Nurbs(Arc::new(wide.clone())), band,
            );
            // Two members of one row's brackets move the curve by about its
            // size times the width: past the band no pass may stand.
            if net.half > 1e-6 && net.ku.degree() > 1 && net.kv.degree() > 1 && k % 3 != 2 {
                t.say("iso image of a wide row does not pass", got.is_err(), &at);
            }
            if std::env::var("RV_T").is_ok() { println!("{at} {:?}", std::time::Instant::now()); }
            *said.entry(format!("half {:e}: {}", net.half, outcome(&got))).or_default() += 1;
        }
        let coords = wide.certified_coords();
        let weights = wide.certified_weights();
        let s = geom_core::spline::compose::tensor::SurfaceCertData::enclosed(&net.ku, &net.kv, &weights, &coords);
        t.say("surface operand", s.is_ok(), &at);
        let one = crate::one_net::part_on_one_basis(&wide, &wide);
        t.say("two equal wide nets are not one basis", one.is_none(), &at);
    }
    for (k, n) in said { println!("SAID {n} {k}"); }
    t.end();
}
