//! Edges drawn on circles and ellipses, against planes that their tangent
//! ties with, read by `conic_bend_side` and by a closed form of the height
//! `h(phi) = A sin(phi) + 2 B sin(phi/2)^2` stated from how the edge was drawn.
use crate::Rng;
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Ellipse, Frame};
use geom_brep::{ConicBend, EntersMaterial, ReferenceNormal, conic_bend_side};
use geom_core::lift::Stated;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Interval, Point3, Size, Tol, Vec3};

struct Edge {
    carrier: Curve3<f64>,
    t: (f64, f64),
    he_plus: bool,
    n: Vec3<f64>,
    /// The height's two terms.
    ab: (f64, f64),
    say: String,
}

/// The height's least and greatest over `[0, span]`.
fn ends((a, b): (f64, f64), span: f64) -> (f64, f64) {
    let h = |p: f64| a * p.sin() + 2.0 * b * (p / 2.0).sin().powi(2);
    let turn = (-a).atan2(b);
    let mut lo = 0.0f64.min(h(span));
    let mut hi = 0.0f64.max(h(span));
    for k in -1..=3 {
        let p = turn + f64::from(k) * PI;
        if p > 0.0 && p < span {
            lo = lo.min(h(p));
            hi = hi.max(h(p));
        }
    }
    (lo, hi)
}

fn draw(r: &mut Rng, eps: f64) -> Edge {
    let big = r.lg(1e-3, 100.0);
    let ratio = match r.u() { x if x < 0.15 => 1.0, x if x < 0.5 => r.lg(1.0, 10.0), _ => r.lg(10.0, 1000.0) };
    let (a, b) = if r.u() < 0.5 { (big, big / ratio) } else { (big / ratio, big) };
    let axis = r.dir();
    let u = axis.cross(r.dir()).normalize();
    let v = axis.cross(u);
    let o = Point3::origin() + r.dir() * r.lg(1e-3, 10.0);
    let frame = Frame::new(o, axis, u);
    let (u, v) = { let _ = v; (frame.u_ref(), frame.axis().cross(frame.u_ref())) };
    let carrier = if ratio == 1.0 && r.u() < 0.7 {
        Curve3::Circle(geom::Circle::new(frame, Size::fixture(a)))
    } else {
        Curve3::Ellipse(Ellipse::new(frame, Size::fixture(a), Size::fixture(b)))
    };
    let b = if matches!(carrier, Curve3::Circle(_)) { a } else { b };
    let from = match r.u() {
        x if x < 0.25 => f64::from((r.u() * 4.0) as u32) * PI / 2.0,
        x if x < 0.45 => f64::from((r.u() * 4.0) as u32) * PI / 2.0 + r.lg(1e-7, 0.3) * if r.u() < 0.5 { 1.0 } else { -1.0 },
        _ => r.r(0.0, TAU),
    };
    let span = match r.u() {
        x if x < 0.06 => TAU,
        x if x < 0.12 => PI,
        x if x < 0.18 => PI + r.lg(1e-9, 0.5) * if r.u() < 0.5 { 1.0 } else { -1.0 },
        x if x < 0.24 => PI / 2.0,
        x if x < 0.3 => TAU - r.lg(1e-6, 0.5),
        x if x < 0.6 => r.r(0.0, TAU),
        _ => r.lg(1e-6, 1.0),
    };
    let he_plus = r.u() < 0.5;
    let t = if he_plus { (from, from + span) } else { (from - span, from) };
    let sg = if he_plus { 1.0 } else { -1.0 };
    let (s, c) = from.sin_cos();
    // The jet in the ellipse's own frame: first and second derivatives.
    let d1 = (-a * s * sg, b * c * sg);
    let d2 = (-a * c, -b * s);
    let speed = d1.0.hypot(d1.1);
    let tv = (u * d1.0 + v * d1.1) / speed;
    let side = (-d1.1 / speed, d1.0 / speed);
    let perp = a * b / speed;
    let toward = d2.0 * side.0 + d2.1 * side.1;
    let nv = (u * side.0 + v * side.1) * toward.signum();
    let slid = (d2.0 * d1.0 + d2.1 * d1.1) / speed;
    let wv = tv.cross(nv);
    let extent = geom_brep::edge_extent_inf(&carrier, t.0, t.1).length();
    // The tangent ties: its rise over the extent is within the zero. One in
    // eight is drawn past it, as an arm that the band does not read would be.
    let rho = match r.u() { x if x < 0.2 => 0.0, x if x < 0.6 => r.r(-1.0, 1.0), _ => r.lg(1e-3, 1.0) * if r.u() < 0.5 { 1.0 } else { -1.0 } };
    let slope = (rho * eps / extent).clamp(-0.99, 0.99);
    let q = match r.u() {
        x if x < 0.1 => 1.0,
        x if x < 0.3 => r.r(0.0, 1.0),
        // Near where the far point stands in the band.
        x if x < 0.75 => (r.lg(0.01, 300.0) * eps / (2.0 * perp * (span.min(PI) / 2.0).sin().powi(2))).min(1.0),
        _ => r.lg(1e-12, 1.0),
    } * if r.u() < 0.5 { 1.0 } else { -1.0 } * (1.0 - slope * slope).sqrt();
    let rest = (1.0 - slope * slope - q * q).max(0.0).sqrt();
    let n = tv * slope + nv * q + wv * rest;
    Edge {
        carrier,
        t,
        he_plus,
        n,
        ab: (speed * slope, perp * q + slid * slope),
        say: format!("a {a:e} b {b:e} from {from} span {span} plus {he_plus} slope {slope:e} (rho {rho}) q {q:e} extent {extent:e}"),
    }
}

fn read<T: Decide>(c: &Curve3<T>, t: (T, T), he_plus: bool, n: Vec3<T>, band: Band) -> char {
    let at = if he_plus { t.0 } else { t.1 };
    let d = c.deriv(at);
    let d = if he_plus { d } else { -d };
    let bend = ConicBend::of(c, d, c.deriv2(at), t.1 - t.0);
    let extent = geom_brep::edge_extent_inf(c, t.0, t.1).length();
    match conic_bend_side(d, extent, bend, ReferenceNormal::of_split_plane(n), band) {
        Ok(EntersMaterial::Tangent) => 'T',
        Ok(EntersMaterial::Enters) => 'E',
        Ok(EntersMaterial::Exits) => 'X',
        Err(_) => 'r',
    }
}

pub fn run(seed: u64, count: u64) {
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let mut r = Rng(seed);
    let (mut wrong, mut excursion, mut held, mut missed) = (0, 0.0f64, 0.0f64, 0);
    let mut tally = std::collections::BTreeMap::new();
    for i in 0..count {
        let e = draw(&mut r, eps);
        let said = read(&e.carrier, e.t, e.he_plus, e.n, band);
        let span = e.t.1 - e.t.0;
        let (lo, hi) = ends(e.ab, span);
        let round = matches!(e.carrier, Curve3::Circle(_));
        *tally.entry((round, said)).or_insert(0u64) += 1;
        let (far, near) = if said == 'E' { (-lo, hi) } else { (hi, -lo) };
        let ok = match said {
            'T' => { held = held.max(far.max(near) / eps); far.max(near) <= eps * 1.0001 }
            'E' | 'X' => { excursion = excursion.max(near / eps); far > 9.999 * eps && near <= eps * 1.0001 }
            _ => {
                // A refusal where one side is clear and the other is not left.
                if lo.min(-hi).abs() > 30.0 * eps && (-lo).min(hi) < 0.5 * eps { missed += 1; }
                true
            }
        };
        if !ok {
            wrong += 1;
            if wrong <= 12 { println!("WRONG {i} said {said}: heights [{:.4}, {:.4}] eps; {}", lo / eps, hi / eps, e.say); }
        }
        println!("C{i} {} {said}", if round { 'o' } else { 'e' });
    }
    println!("# {count} drawn, wrong {wrong}, worst far-side excursion of a told side {excursion} eps, tallest told Tangent {held} eps, refused though one-sided and 30 eps clear {missed}; {tally:?}");
}

/// A box about each edge's numbers, and members drawn in it: whatever the box
/// says, each member's closed form must allow, and each member must say.
pub fn boxes(seed: u64, count: u64) {
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let mut r = Rng(seed);
    let mut tally = std::collections::BTreeMap::new();
    let (mut wrong, mut parted, mut untied) = (0, 0, 0u64);
    for i in 0..count {
        let e = draw(&mut r, eps);
        // The box moves the plane and the sizes, each by its own share.
        let w = r.lg(1e-16, 1e-9);
        let open = |x: f64| Interval::from_bounds(x - w * x.abs(), x + w * x.abs());
        let boxed = e.carrier.fixture_at(Stated(open));
        let p = Interval::from_f64;
        use geom_core::Real as _;
        let nb = Vec3::new(open(e.n.x), open(e.n.y), open(e.n.z));
        let said = read(&boxed, (p(e.t.0), p(e.t.1)), e.he_plus, nb, band);
        *tally.entry(said).or_insert(0u64) += 1;
        if said == 'r' { continue; }
        // The boolean asks only where the first order ties over the extent,
        // and a box ties where its every member does.
        let d = boxed.deriv(p(if e.he_plus { e.t.0 } else { e.t.1 }));
        let over = (d.dot(nb) / d.norm() * geom_brep::edge_extent_inf(&boxed, p(e.t.0), p(e.t.1)).length()).abs();
        if over.hi() > eps { untied += 1; continue; }
        for _ in 0..6 {
            let mut m = Rng(r.0 ^ 0x55);
            r.u();
            let pick = std::cell::RefCell::new(&mut m);
            let inside = |x: f64| x + w * x.abs() * pick.borrow_mut().r(-1.0, 1.0);
            let c = e.carrier.fixture_at(Stated(&inside));
            let n = Vec3::new(inside(e.n.x), inside(e.n.y), inside(e.n.z));
            let own = read(&c, e.t, e.he_plus, n, band);
            if own != said { parted += 1; if parted < 5 { println!("PARTED {i}: box {said}, member {own}; w {w:e}; {}", e.say); } }
            // By points of the member, its own normal unit.
            let n = n.normalize();
            let (a, b) = if e.he_plus { e.t } else { (e.t.1, e.t.0) };
            let base = c.eval(a);
            let (mut lo, mut hi) = (0.0f64, 0.0f64);
            for k in 0..=400 {
                let h = (c.eval(a + (b - a) * f64::from(k) / 400.0) - base).dot(n);
                lo = lo.min(h);
                hi = hi.max(h);
            }
            let slack = 1e-14 * 100.0;
            let ok = match said { 'T' => hi.max(-lo) <= eps * 1.001 + slack, 'E' => -lo > 9.9 * eps - slack && hi <= eps * 1.001 + slack, _ => hi > 9.9 * eps - slack && -lo <= eps * 1.001 + slack };
            if !ok { wrong += 1; if wrong < 8 { println!("WRONG {i} box {said}: [{}, {}] eps w {w:e}; {}", lo / eps, hi / eps, e.say); } }
        }
    }
    println!("# boxes {count}: {tally:?}, member against its box {wrong}, member says otherwise {parted}, answered but not tied over the whole box {untied}");
}

/// The same edges over duals whose every number moves, against the plain read.
pub fn duals(seed: u64, count: u64) {
    use geom_core::Dual;
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let mut r = Rng(seed);
    let mut parted = 0;
    for _ in 0..count {
        let e = draw(&mut r, eps);
        let d = |x: f64| Dual::<f64>::new(x, 0.3 * x + 0.1);
        let c = e.carrier.fixture_at(Stated(d));
        let n = Vec3::new(d(e.n.x), d(e.n.y), d(e.n.z));
        let (a, b) = (read(&e.carrier, e.t, e.he_plus, e.n, band), read(&c, (d(e.t.0), d(e.t.1)), e.he_plus, n, band));
        if a != b { parted += 1; if parted < 5 { println!("DUAL {b} plain {a}: {}", e.say); } }
    }
    println!("# duals {count}: other than the plain read {parted}");
}
