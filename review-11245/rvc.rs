//! Review of PR 11245 (`rvc volumes|certificates`): readers of a carrier's weights with the door open,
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

/// The quadrature lanes: a rectangle and a diagonal cut, and a curved image.
fn volumes() {
    use geom_brep::props::quad::{KERNEL_QUESTION_WORK, PatchNet, RoundWindow, TrimChord, TrimPiece, nurbs_patch_face, trimmed_patch_face_rounds};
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
fn certificates() {
    use geom_brep::{ChartLine, Pcurve, PcurveCache};
    let mut rng = fuzz::start("rv11245-certificates");
    let mut t = Tally::default();
    let band = Band::linear(Tol::witness()).unwrap();
    let outcome = |r: &Result<PcurveCache<I>, geom_brep::PcurveCertifyError>| match r {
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
            (ChartLine::column(pt(0.0)), geom_brep::boundary_iso_u(&wide, false).unwrap()),
            (ChartLine::row(pt(1.0)), geom_brep::boundary_iso_v(&wide, true).unwrap()),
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
    }
    for (k, n) in said { println!("SAID {n} {k}"); }
    t.end();
}

fn main() {
    let which = std::env::args().nth(1).unwrap();
    if which == "volumes" { volumes() } else { certificates() }
}
