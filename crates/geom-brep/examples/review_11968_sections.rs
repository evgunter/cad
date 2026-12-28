//! Review of PR 11968: sections of long walls, printed for a high-precision
//! check (`review/check_11968.py`), and read at `Interval` and `Dual`.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    missing_docs
)]
use geom::{Curve3, Frame, SectionAxes, Surface};
use geom_brep::{PlaneConeSection, PlaneCylinderSection, PlaneEllipticSection, Reach};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Dual, Interval, Point3, Real, Tol, Vec3};
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
}
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn lit<T: Real>(x: f64) -> T {
    T::from_f64(x)
}
/// The wall's frame: `which` 0 the frame over thirds, else a turned one.
fn frame<T: Real>(which: usize) -> Frame<T> {
    let v = |x: f64, y: f64, z: f64, d: f64| {
        Vec3::new(
            lit::<T>(x) / lit(d),
            lit::<T>(y) / lit(d),
            lit::<T>(z) / lit(d),
        )
    };
    let o = Point3::new(lit(-0.5), lit(4.0), lit(1.25));
    match which {
        0 => Frame::new(o, v(2.0, 2.0, 1.0, 3.0), v(1.0, -2.0, 2.0, 3.0)),
        1 => Frame::new(o, v(2.0, 3.0, 6.0, 7.0), v(6.0, 2.0, -3.0, 7.0)),
        _ => Frame::new(o, v(-4.0, 1.0, 8.0, 9.0), v(1.0, 8.0, -1.0, 66f64.sqrt())),
    }
}
/// `(a, b)`, the axis's component `c` along the normal, the normal's heading, its offset.
fn pose<T: Decide>(which: usize, a: f64, b: f64, c: T, turn: T, h: T) -> [Surface<T>; 2] {
    let f = frame::<T>(which);
    let s = ((T::one() - c) * (T::one() + c)).sqrt();
    let (sn, cs) = turn.sin_cos();
    let (u, v, k) = (f.u_ref(), f.v_ref(), f.axis());
    let n = k * c + (u * cs + v * sn) * s;
    let across = v * cs - u * sn;
    [
        Surface::Plane {
            frame: Frame::new(f.origin() + n * h, n, across),
        },
        Surface::EllipticCylinder {
            frame: f,
            section: SectionAxes::fixture_at(a, b, Tol::witness()),
        },
    ]
}
fn cut<T: Decide>(which: usize, [p, w]: &[Surface<T>; 2]) -> Result<Curve3<T>, String> {
    let at = frame::<T>(which).origin();
    match geom_brep::plane_elliptic_section(p, w, &Reach::fixture(at, lit(5.0)), band()) {
        Ok(PlaneEllipticSection::Ellipse(c)) => Ok(c),
        Ok(o) => Err(format!("{o:?}").chars().take(12).collect()),
        Err(e) => Err(format!("refused {e:?}").chars().take(70).collect()),
    }
}
fn show(p: [f64; 3]) -> String {
    format!("[{:?},{:?},{:?}]", p[0], p[1], p[2])
}
fn p3(p: Point3<f64>) -> String {
    show([p.x, p.y, p.z])
}
fn v3(p: Vec3<f64>) -> String {
    show([p.x, p.y, p.z])
}
fn line(kind: &str, tag: String, s: &[Surface<f64>; 2], c: &Curve3<f64>, ab: (f64, f64)) {
    let (pf, wf) = (s[0].frame().unwrap(), s[1].frame().unwrap());
    let conic = c.conic().unwrap();
    let (x, y) = conic.semi_axes();
    let u = conic.frame().u_ref();
    let long = x.max(y);
    let near: Vec<String> = (-20..=20)
        .map(|i| p3(c.eval(f64::from(i) * 0.1 / long)))
        .collect();
    let all: Vec<String> = (0..16)
        .map(|i| p3(c.eval(f64::from(i) * 0.39269908169872414)))
        .collect();
    println!(
        "{{\"kind\":\"{kind}\",\"tag\":\"{tag}\",\"q\":{},\"n\":{},\"o\":{},\"u\":{},\"v\":{},\"k\":{},\"a\":{:?},\"b\":{:?},\"x\":{x:?},\"y\":{y:?},\"first\":{},\"cn\":{},\"near\":[{}],\"all\":[{}]}}",
        p3(pf.origin()),
        v3(pf.axis()),
        p3(wf.origin()),
        v3(wf.u_ref()),
        v3(wf.v_ref()),
        v3(wf.axis()),
        ab.0,
        ab.1,
        v3(u),
        v3(conic.frame().axis()),
        near.join(","),
        all.join(",")
    );
}
const WALLS: [(f64, f64); 10] = [
    (1.0, 1.0 + 1e-10),
    (1.0, 1.00001),
    (1.00001, 1.0),
    (2.0, 1.25),
    (0.75, 2.0),
    (1.0, 0.999996),
    (3.0, 0.25),
    (0.05, 2.0),
    (4.0, 0.01),
    (0.01, 4.0),
];
fn sections() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    for i in 0..4000 {
        let which = i % 3;
        let (a, b) = WALLS[(r.u() * 10.0) as usize];
        let c = r.r((2e-4f64).ln(), 0.0).exp() * if r.u() < 0.5 { -1.0 } else { 1.0 };
        let turn = [
            0.0,
            1.5707963267948966,
            3.141592653589793,
            -0.7853981633974483,
            r.r(-3.2, 3.2),
            r.r(-3.2, 3.2),
        ][(r.u() * 6.0) as usize];
        // The heading at which the two conjugate semi-diameters are equally long.
        let turn = if r.u() < 0.2 {
            a.atan2(b) + r.r(-1.0, 1.0) * 10f64.powf(r.r(-14.0, -3.0))
        } else {
            turn
        };
        let h = r.r(-0.9, 0.9) * (a * turn.cos()).hypot(b * turn.sin());
        let s = pose::<f64>(which, a, b, c, turn, h);
        let tag = format!("w{which} ({a:?} {b:?}) c {c:?} turn {turn:?} h {h:?}");
        match cut(which, &s) {
            Ok(e) => line("elliptic", tag, &s, &e, (a, b)),
            Err(why) => eprintln!("SKIP {tag}: {why}"),
        }
    }
    // The leans that round the section, bands to either side.
    for (a, b, turn) in [
        (2.0, 1.25, 1.5707963267948966),
        (0.75, 2.0, 0.0),
        (1.0, 0.999996, 1.5707963267948966),
        (0.05, 2.0, 0.0),
    ] {
        for bands in [
            -1e4, -400.0, -40.0, -12.0, -1.5, 1.5, 12.0, 40.0, 400.0, 1e4,
        ] {
            for sign in [1.0, -1.0] {
                for skew in [0.0, 1.0, -30.0] {
                    let e = Tol::witness().eps();
                    let even = a.min(b) / a.max(b);
                    let (c, turn) = (sign * (even + bands * e), turn + skew * e);
                    let s = pose::<f64>(0, a, b, c, turn, 0.3 * a.min(b));
                    let tag = format!("round ({a:?} {b:?}) c {c:?} turn {turn:?} bands {bands}");
                    match cut(0, &s) {
                        Ok(e) => line("round", tag, &s, &e, (a, b)),
                        Err(why) => eprintln!("SKIP {tag}: {why}"),
                    }
                }
            }
        }
    }
    // Claim 6: a round wall and a cone.
    for i in 0..1500 {
        let which = i % 3;
        let c = r.r((2e-4f64).ln(), 0.0).exp() * if r.u() < 0.5 { -1.0 } else { 1.0 };
        let turn = r.r(-3.2, 3.2);
        let h = r.r(-0.9, 0.9);
        let [p, _] = pose::<f64>(which, 1.0, 1.0, c, turn, h);
        let f = frame::<f64>(which);
        let w = Surface::Cylinder {
            frame: f,
            radius: geom::surfaces::Radius::fixture(1.0, Tol::witness()),
        };
        let s = [p, w];
        let got = geom_brep::plane_cylinder_section(
            &s[0],
            &s[1],
            &Reach::fixture(f.origin(), 5.0),
            band(),
        );
        if let Ok(PlaneCylinderSection::TiltedEllipse(e)) = got {
            line(
                "cylinder",
                format!("w{which} c {c:?} turn {turn:?} h {h:?}"),
                &s,
                &e,
                (1.0, 1.0),
            );
        }
    }
}
fn width(p: Point3<Interval>) -> f64 {
    [p.x, p.y, p.z]
        .map(|x| x.hi() - x.lo())
        .into_iter()
        .fold(0.0, f64::max)
}
fn holds(p: Point3<Interval>, q: Point3<f64>) -> bool {
    [(p.x, q.x), (p.y, q.y), (p.z, q.z)]
        .iter()
        .all(|(i, x)| i.lo() <= *x && *x <= i.hi())
}
/// Boxes over the lean or the heading: do members' points stand in the hull's?
fn boxes() {
    let mut r = Rng(77);
    let (mut built, mut refused, mut missed, mut wide) = (0, 0, 0, vec![]);
    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
    for i in 0..1500 {
        let which = i % 3;
        let (a, b) = WALLS[1 + (r.u() * 9.0) as usize];
        let c = r.r((1e-3f64).ln(), 0.0).exp() * if r.u() < 0.5 { -1.0 } else { 1.0 };
        let straddles = r.u() < 0.7;
        let turn = if straddles {
            a.atan2(b)
        } else {
            r.r(-3.0, 3.0)
        };
        let half = 10f64.powf(r.r(-15.0, -7.0));
        let on = Interval::from_bounds(turn - half, turn + half);
        let s = pose::<Interval>(which, a, b, lit(c), on, lit(0.2 * a.min(b)));
        match cut(which, &s) {
            Err(why) => {
                refused += 1;
                *kinds
                    .entry(format!("straddles {straddles}: {why}"))
                    .or_default() += 1;
            }
            Ok(e) => {
                built += 1;
                let (x, y) = e.conic().unwrap().semi_axes();
                let long = x.hi().max(y.hi());
                for m in 0..5 {
                    let t = turn + half * (f64::from(m) * 0.5 - 1.0) * 0.99;
                    let sf = pose::<f64>(which, a, b, c, t, 0.2 * a.min(b));
                    let Ok(ef) = cut(which, &sf) else { continue };
                    for at in [-1.5, -0.3, 0.0, 0.7, 2.0].map(|z| z / long) {
                        // The member's own rounding stands outside a true enclosure of it.
                        let q = ef.eval(at);
                        let p = e.eval(lit(at));
                        let pad = 1e-13 * (1.0 + long * 1e-3);
                        let big = Point3::new(
                            p.x + Interval::from_bounds(-pad, pad),
                            p.y + Interval::from_bounds(-pad, pad),
                            p.z + Interval::from_bounds(-pad, pad),
                        );
                        if !holds(big, q) {
                            missed += 1;
                            if missed < 6 {
                                println!(
                                    "MISS w{which} ({a},{b}) c {c} half {half:e} t {at}: {q:?} width {:e}",
                                    width(p)
                                );
                            }
                        }
                        if at == 0.7 / long {
                            wide.push((straddles, width(p) / half.max(1e-16)));
                        }
                    }
                }
            }
        }
    }
    println!("boxes: built {built} refused {refused} missed {missed}");
    for (k, n) in kinds {
        println!("  {n} {k}");
    }
    for st in [true, false] {
        let mut w: Vec<f64> = wide.iter().filter(|x| x.0 == st).map(|x| x.1).collect();
        w.sort_by(f64::total_cmp);
        if !w.is_empty() {
            println!(
                "  straddles {st}: width/half median {:e} max {:e}",
                w[w.len() / 2],
                w[w.len() - 1]
            );
        }
    }
}
/// The derivative of a point of the section against differences, and the
/// first direction's, to either side of the choice.
fn duals() {
    let mut r = Rng(5);
    let (mut worst, mut n) = (vec![], 0);
    for i in 0..3000 {
        let which = i % 3;
        let (a, b) = WALLS[3 + (r.u() * 7.0) as usize];
        let c0 = r.r((3e-3f64).ln(), -0.05).exp() * if r.u() < 0.5 { -1.0 } else { 1.0 };
        let turn0 = if r.u() < 0.4 {
            a.atan2(b) + r.r(-1.0, 1.0) * 1e-3
        } else {
            r.r(-3.0, 3.0)
        };
        let by_c = r.u() < 0.5;
        let h = 0.2 * a.min(b);
        let d = |x: f64, on: bool| {
            if on {
                Dual::variable(x)
            } else {
                Dual::constant(x)
            }
        };
        let Ok(e) = cut(
            which,
            &pose::<Dual<f64>>(which, a, b, d(c0, by_c), d(turn0, !by_c), Dual::constant(h)),
        ) else {
            continue;
        };
        let u = e.conic().unwrap().frame().u_ref();
        let at = |s: f64| {
            let (c, t) = if by_c {
                (c0 + s, turn0)
            } else {
                (c0, turn0 + s)
            };
            cut(which, &pose::<f64>(which, a, b, c, t, h)).ok()
        };
        let step = 1e-5 * c0.abs();
        let (Some(p), Some(m)) = (at(step), at(-step)) else {
            continue;
        };
        let (up, um) = (
            p.conic().unwrap().frame().u_ref(),
            m.conic().unwrap().frame().u_ref(),
        );
        if up.dot(um) < 0.9 {
            continue;
        }
        n += 1;
        let fd = (up - um) / (2.0 * step);
        let got = Vec3::new(u.x.deriv, u.y.deriv, u.z.deriv);
        let base = got.norm().max(1.0);
        worst.push((
            (fd - got).norm() / base,
            format!("w{which} ({a},{b}) c {c0} turn {turn0} by_c {by_c}: fd {fd:?} dual {got:?}"),
        ));
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("duals: {n} poses, worst relative miss of the first direction's derivative");
    for (w, s) in worst.iter().take(4) {
        println!("  {w:e} {s}");
    }
    println!("  median {:e}", worst[worst.len() / 2].0);
}
fn main() {
    let _ = |c: PlaneConeSection<f64>| c;
    match std::env::args().nth(1).as_deref() {
        Some("sections") => sections(),
        Some("boxes") => boxes(),
        _ => duals(),
    }
}
