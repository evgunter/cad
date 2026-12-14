//! Review 9150 r1 probe: dumps `Position`/`ConicPoly` readings with the
//! stored numbers, for an exact oracle (probes/oracle_geom.py).
use std::fmt::Write as _;

use geom_core::{Bounds, Interval, Point3, Real, Size, UnitVec3, Vec3};

use super::{Circle, Conic, ConicPoly, Ellipse, Frame, Held, Position};

fn b<T: Bounds>(x: T) -> String {
    format!("{:?} {:?}", x.lo(), x.hi())
}
fn v3(v: Vec3<f64>) -> String {
    format!("{:?} {:?} {:?}", v.x, v.y, v.z)
}

struct Case {
    frame: Frame<f64>,
    a: f64,
    b: f64,
    phase: Option<(f64, f64)>,
    circle: bool,
}

fn position<T: Real>(c: &Case) -> Position<T> {
    let f = c.frame.map_scalar(T::from_f64);
    if c.circle {
        Circle::new(f, Size::fixture(T::from_f64(c.a))).position()
    } else {
        Ellipse {
            at: f,
            held: match c.phase {
                None => Held::Centre,
                Some((c0, s0)) => Held::Arc {
                    phase: (T::from_f64(c0), T::from_f64(s0)),
                },
            },
            semi_u: Size::fixture(T::from_f64(c.a)),
            semi_v: Size::fixture(T::from_f64(c.b)),
        }
        .position()
    }
}

fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    let frames = [
        Frame::new(
            Point3::new(1.3, -0.7, 0.4),
            Vec3::new(0.5522240050794545, 0.3110026418424273, 0.7735153553621528),
            Vec3::new(0.6816514125372342, -0.702621773621506, -0.20414209516648582),
        ),
        Frame::new(Point3::new(0.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0) / 3.0, Vec3::new(1.0, -2.0, 2.0) / 3.0),
        Frame::new(Point3::new(-0.25, 0.75, 0.5), Vec3::unit_z(), Vec3::unit_x()),
    ];
    for frame in frames {
        for a in [1e-2, 1.0, 1e2, 1e4, 1e6, 1e8, 1e9] {
            let ratios: Vec<f64> = std::env::var("REVIEW_RATIOS").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![1.0, 0.3, 2.5]);
            for ratio in ratios {
                let bb = a * ratio;
                out.push(Case { frame, a, b: bb, phase: None, circle: false });
                for phase in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    out.push(Case { frame, a, b: bb, phase: Some(phase), circle: false });
                }
            }
            out.push(Case { frame, a, b: a, phase: None, circle: true });
        }
    }
    out
}

fn anchor_angle(c: &Case) -> f64 {
    match c.phase {
        None => 0.7,
        Some((c0, s0)) => f64::atan2(s0, c0),
    }
}

fn thetas(c: &Case) -> Vec<f64> {
    let t0 = anchor_angle(c);
    let mut t = vec![t0];
    for e in [1e-9, 1e-7, 1e-5, 1e-3, 1e-1] {
        t.push(t0 + e / c.a.max(1.0) * 1.0);
        t.push(t0 - e / c.a.max(1.0) * 0.7);
        t.push(t0 + e);
        t.push(t0 - 0.7 * e);
    }
    for k in 0..24 {
        t.push(-3.1 + 0.2617 * f64::from(k));
    }
    t
}

fn dump_poly<T: Bounds>(out: &mut String, tag: &str, f: &ConicPoly<T>, c: &Case) {
    for t in thetas(c) {
        let j = f.jet_at(T::from_f64(t));
        let _ = write!(out, "JET {tag} {t:?}");
        for x in j {
            let _ = write!(out, " {} {}", b(x.value), b(x.error));
        }
        let _ = writeln!(out);
    }
    let (lo, hi) = f.range_over_turn();
    let _ = write!(out, "TURN {tag} {} {} {} {} {}", b(lo), b(hi), b(f.noise()), b(f.terms()), b(f.sup()));
    for n in 0..=4 {
        let _ = write!(out, " {}", b(f.derivative_bound(n)));
    }
    let _ = writeln!(out);
    let t0 = anchor_angle(c);
    for w in [1e-9, 1e-6, 1e-3, 1e-1, 1.0] {
        for off in [0.0, 0.4 * w, 1.3, -2.0] {
            let win = (t0 + off - w, t0 + off + w);
            let (lo, hi) = f.range_over((T::from_f64(win.0), T::from_f64(win.1)));
            let _ = write!(out, "WIN {tag} {:?} {:?} {} {}", win.0, win.1, b(lo), b(hi));
            for n in 1..=4 {
                let _ = write!(out, " {}", b(f.derivative_over(n, (T::from_f64(win.0), T::from_f64(win.1)))));
            }
            let _ = writeln!(out);
        }
    }
    for anchor in [t0, t0 + 1e-7, t0 + 0.3, t0 - 2.0, t0 + 3.0] {
        let ar = f.half_angle_rounded(T::from_f64(anchor));
        let _ = write!(out, "HALFR {tag} {anchor:?}");
        for x in ar {
            let _ = write!(out, " {:?} {:?}", x.value.lo(), x.error.hi());
        }
        let _ = writeln!(out);
        let a = f.half_angle_about(T::from_f64(anchor));
        let _ = write!(out, "HALF {tag} {anchor:?}");
        for x in a {
            let _ = write!(out, " {}", b(x));
        }
        let _ = writeln!(out);
    }
    if f.degree() == 2 {
        let (first, amp, rest) = f.split_second();
        let _ = writeln!(out, "SPLIT {tag} {} {}", b(amp), b(rest));
        for t in thetas(c) {
            let x = first.value_at(T::from_f64(t));
            let _ = writeln!(out, "FIRST {tag} {t:?} {} {}", b(x.value), b(x.error));
        }
        let (lo, hi) = first.extremes_rounded();
        let _ = writeln!(out, "FEXT {tag} {} {} {} {}", b(lo.value), b(lo.error), b(hi.value), b(hi.error));
    }
    if f.degree() == 1 {
        let t0 = anchor_angle(c);
        for w in [1e-9, 1e-6, 1e-3, 1e-1, 0.7, 1.5, 1.7, 2.5, 3.1] {
            for off in [0.0, 0.4 * w, 1.3, -2.0, 0.9 * w, -0.99 * w] {
                let win = crate::curves::boxes::ArcWindow::new(T::from_f64(t0 + off - w), T::from_f64(t0 + off + w));
                let (lo, hi) = f.extent_rounded(&win);
                let _ = writeln!(out, "EXT {tag} {:?} {:?} {:?} {:?} {:?} {:?}", t0 + off - w, t0 + off + w, lo.value.lo(), lo.error.hi(), hi.value.hi(), hi.error.hi());
            }
        }
        let (lo, hi) = f.extremes_rounded();
        let _ = writeln!(out, "FEXT {tag} {} {} {} {}", b(lo.value), b(lo.error), b(hi.value), b(hi.error));
    }
}

fn run<T: Bounds>(scalar: &str) -> String {
    let mut out = String::new();
    for (i, c) in cases().iter().enumerate() {
        let pos: Position<T> = position(c);
        let pf: Position<f64> = position(c);
        let (c0, s0) = c.phase.unwrap_or((9.0, 9.0));
        let _ = writeln!(
            out,
            "CONIC {i} {} {} {} {} {:?} {:?} {:?} {:?} {}",
            v3(c.frame.origin() - Point3::origin()),
            v3(c.frame.u_ref()),
            v3(c.frame.v_ref()),
            v3(c.frame.axis()),
            c.a,
            c.b,
            c0,
            s0,
            u8::from(c.circle)
        );
        let near = pf.point_at(anchor_angle(c));
        for (k, d) in [Vec3::new(0.31, -0.22, 0.17), Vec3::new(3e-4, 1e-4, -2e-4), Vec3::new(40.0, -7.0, 11.0)].into_iter().enumerate() {
            let o = near + d;
            let n = Vec3::new(0.2, 0.9, -0.4);
            let w = UnitVec3::squared(n);
            let ot = Point3::new(T::from_f64(o.x), T::from_f64(o.y), T::from_f64(o.z));
            let lift = |v: Vec3<f64>| Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z));
            let wt = UnitVec3::squared(lift(w.get()));
            let _ = writeln!(out, "SITE {i}.{k} {} {} {}", v3(o - Point3::origin()), v3(n), v3(w.get()));
            let h = pos.height(ot, lift(n));
            let hu = pos.height(ot, lift(w.get()));
            let s = pos.squared_distance(ot, None);
            let wl = pos.squared_distance(ot, Some(wt));
            dump_poly(&mut out, &format!("{scalar}:{i}.{k}:H"), &h, c);
            dump_poly(&mut out, &format!("{scalar}:{i}.{k}:S"), &s, c);
            dump_poly(&mut out, &format!("{scalar}:{i}.{k}:W"), &wl, c);
            // A cone-like form: the wall's less a tangent-squared of the height.
            let cone = wl.difference(&hu.square().times(geom_core::Rounded::exact(T::from_f64(0.25))));
            dump_poly(&mut out, &format!("{scalar}:{i}.{k}:C"), &cone, c);
            if k == 0 {
                dump_poly(&mut out, &format!("{scalar}:{i}.{k}:Q"), &s.square(), c);
            }
        }
        // Claim 1: the position's point against the evaluator's.
        for t in thetas(c) {
            let p = pf.point_at(t);
            let q = if c.circle {
                Circle::new(c.frame, Size::fixture(c.a)).point_at(t)
            } else {
                Ellipse { at: c.frame, held: match c.phase { None => Held::Centre, Some(p) => Held::Arc { phase: p } }, semi_u: Size::fixture(c.a), semi_v: Size::fixture(c.b) }.point_at(t)
            };
            let same = p.x.to_bits() == q.x.to_bits() && p.y.to_bits() == q.y.to_bits() && p.z.to_bits() == q.z.to_bits();
            let _ = writeln!(out, "POINT {i} {t:?} {} {:?}", u8::from(same), (p - q).norm());
        }
    }
    out
}

#[test]
fn review_dump() {
    let dir = std::env::var("REVIEW_OUT").unwrap();
    std::fs::write(format!("{dir}/geom_f64.txt"), run::<f64>("f")).unwrap();
    std::fs::write(format!("{dir}/geom_iv.txt"), run::<Interval>("i")).unwrap();
}

/// Claim 11: heights on admitted skewed frames.
#[test]
fn review_skew() {
    let dir = std::env::var("REVIEW_OUT").unwrap();
    let u = f64::EPSILON / 2.0;
    let mut out = String::new();
    let mut i = 0usize;
    let generic = Frame::new(
        Point3::new(1.3, -0.7, 0.4),
        Vec3::new(0.5522240050794545, 0.3110026418424273, 0.7735153553621528),
        Vec3::new(0.6816514125372342, -0.702621773621506, -0.20414209516648582),
    );
    for lean in (0..=36).step_by(2) {
        let l = f64::from(lean) * u;
        let variants: [(&str, Vec3<f64>, Vec3<f64>); 6] = [
            ("seam->axis", Vec3::unit_z(), Vec3::new(1.0, 0.0, l)),
            ("axis->seam", Vec3::new(l, 0.0, 1.0), Vec3::unit_x()),
            ("axis-long", Vec3::new(0.0, 0.0, 1.0 + l), Vec3::unit_x()),
            ("seam-long", Vec3::unit_z(), Vec3::new(1.0 + l, 0.0, 0.0)),
            ("generic seam->axis", generic.axis(), generic.u_ref() + generic.axis() * l),
            ("generic axis->seam", generic.axis() + generic.u_ref() * l, generic.u_ref()),
        ];
        for (name, axis, seam) in variants {
            let Some(frame) = Frame::admitted(Point3::new(3.0, -2.0, 1.0), axis, seam) else {
                let _ = writeln!(out, "REFUSED lean={lean} {name}");
                continue;
            };
            let _ = writeln!(out, "ADMITTED lean={lean} {name}");
            for a in [1.0, 1e3, 1e6, 1e9] {
                for (hold, phase, circle) in [("circle", None, true), ("centre", None, false), ("arc10", Some((1.0, 0.0)), false), ("arc01", Some((0.0, 1.0)), false)] {
                    let c = Case { frame, a, b: if circle { a } else { 0.3 * a }, phase, circle };
                    let pos: Position<f64> = position(&c);
                    let pi: Position<Interval> = position(&c);
                    let (c0, s0) = c.phase.unwrap_or((9.0, 9.0));
                    let _ = writeln!(out, "META lean={lean}u {name}");
                    let _ = writeln!(
                        out,
                        "CONIC {i} {} {} {} {} {:?} {:?} {:?} {:?} {}",
                        v3(frame.origin() - Point3::origin()), v3(frame.u_ref()), v3(frame.v_ref()), v3(frame.axis()),
                        c.a, c.b, c0, s0, u8::from(circle)
                    );
                    let near = pos.point_at(anchor_angle(&c));
                    for (k, n) in [Vec3::unit_z(), Vec3::new(0.3, 0.1, 1.0).normalize(), frame.axis(), Vec3::new(0.2, 0.9, -0.4), frame.u_ref(), frame.v_ref()].into_iter().enumerate() {
                        let o = near + Vec3::new(0.31, -0.22, 0.17);
                        let _ = writeln!(out, "SITE {i}.{k} {} {} {}", v3(o - Point3::origin()), v3(n), v3(n));
                        let h = pos.height(o, n);
                        for t in thetas(&c) {
                            let j = h.jet_at(t);
                            let _ = write!(out, "JET f:{i}.{k}:H {t:?}");
                            for x in j {
                                let _ = write!(out, " {} {}", b(x.value), b(x.error));
                            }
                            let _ = writeln!(out);
                        }
                        let lift = |v: Vec3<f64>| Vec3::new(Interval::from_f64(v.x), Interval::from_f64(v.y), Interval::from_f64(v.z));
                        let oi = Point3::new(Interval::from_f64(o.x), Interval::from_f64(o.y), Interval::from_f64(o.z));
                        let hi = pi.height(oi, lift(n));
                        for t in thetas(&c) {
                            let j = hi.jet_at(Interval::from_f64(t));
                            let _ = write!(out, "JET i:{i}.{k}:H {t:?}");
                            for x in j {
                                let _ = write!(out, " {} {}", b(x.value), b(x.error));
                            }
                            let _ = writeln!(out);
                        }
                    }
                    i += 1;
                }
            }
        }
    }
    std::fs::write(format!("{dir}/geom_skew.txt"), out).unwrap();
}
