#![allow(warnings, clippy::all, clippy::pedantic)]
use core::f64::consts::{PI, TAU};
use core::sync::atomic::Ordering;
use geom::{Circle, Curve3, Ellipse, Frame, StoresFoot};
use geom_brep::curve_pair::{Span, meet};
use geom_core::{Band, Interval, Point3, Real, Size, UnitVec3, Vec3};
use test_utils::fuzz::{self, Rng};

type V = [f64; 3];
fn add(a: V, b: V, s: f64) -> V {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}
fn sub(a: V, b: V) -> V {
    add(a, b, -1.0)
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: V) -> V {
    let n = norm(a);
    [a[0] / n, a[1] / n, a[2] / n]
}

#[derive(Clone, Copy, Debug)]
pub enum B {
    Line { o: V, d: V },
    Circ { c: V, u: V, v: V, r: f64 },
}
#[derive(Clone, Copy, Debug)]
pub struct Case {
    a: f64,
    b: f64,
    other: B,
    sa: (f64, f64),
    sb: (f64, f64),
    z: f64,
    e: f64,
    endless: (bool, bool),
}

impl Case {
    fn pa(&self, t: f64) -> V {
        [self.a * t.cos(), self.b * t.sin(), 0.0]
    }
    /// distance of A(t) from span B, and parameter on B
    fn d(&self, t: f64) -> (f64, f64) {
        let p = self.pa(t);
        match self.other {
            B::Line { o, d } => {
                let s = dot(sub(p, o), d);
                let c = s.clamp(self.sb.0, self.sb.1);
                (norm(sub(p, add(o, d, c))), c)
            }
            B::Circ { c, u, v, r } => {
                let w = sub(p, c);
                let n = cross(u, v);
                let (x, y, h) = (dot(w, u), dot(w, v), dot(w, n));
                let ang = y.atan2(x);
                let up = (ang - self.sb.0).rem_euclid(TAU);
                if self.endless.1 || up <= self.sb.1 - self.sb.0 {
                    let rho = x.hypot(y);
                    ((rho - r).hypot(h), self.sb.0 + up)
                } else {
                    let at = |t: f64| {
                        let q = add(add(c, u, r * t.cos()), v, r * t.sin());
                        norm(sub(p, q))
                    };
                    let (d0, d1) = (at(self.sb.0), at(self.sb.1));
                    if d0 < d1 {
                        (d0, self.sb.0)
                    } else {
                        (d1, self.sb.1)
                    }
                }
            }
        }
    }
    fn pb(&self, s: f64) -> V {
        match self.other {
            B::Line { o, d } => add(o, d, s),
            B::Circ { c, u, v, r } => add(add(c, u, r * s.cos()), v, r * s.sin()),
        }
    }
    /// in-plane residual's roots on the carrier, extremes angles
    fn roots(&self) -> (Vec<f64>, f64, f64, f64) {
        let (c, x, y) = match self.other {
            B::Line { o, d } => {
                let l = d[0].hypot(d[1]);
                let (ux, uy) = (d[0] / l, d[1] / l);
                (uy * o[0] - ux * o[1], -uy * self.a, ux * self.b)
            }
            B::Circ { c, r, .. } => (
                (c[0] * c[0] + c[1] * c[1] + (self.a - r) * (self.a + r)),
                -2.0 * self.a * c[0],
                -2.0 * self.a * c[1],
            ),
        };
        let a = x.hypot(y);
        let crest = y.atan2(x);
        let k = (-c / a);
        if k.abs() >= 1.0 {
            return (vec![], crest, c + a, c - a);
        }
        let o = k.acos();
        (vec![crest + o, crest - o], crest, c + a, c - a)
    }
    fn inside_a(&self, t: f64) -> Option<f64> {
        let up = (t - self.sa.0).rem_euclid(TAU);
        (up <= self.sa.1 - self.sa.0).then_some(self.sa.0 + up)
    }
    fn grid(&self) -> Vec<f64> {
        let (t0, t1) = self.sa;
        let mut anchors = vec![t0, t1];
        let (r, crest, ..) = self.roots();
        anchors.extend(r);
        anchors.push(crest);
        anchors.push(crest + PI);
        // feet of B's ends on A, by newton from the angle
        for s in [self.sb.0, self.sb.1] {
            let p = self.pb(s);
            let mut t = (p[1] / self.b).atan2(p[0] / self.a);
            for _ in 0..30 {
                let (sn, cs) = t.sin_cos();
                let (dx, dy) = (self.a * cs - p[0], self.b * sn - p[1]);
                let g = -self.a * sn * dx + self.b * cs * dy;
                t -= g / ((self.a * sn).powi(2) + (self.b * cs).powi(2));
            }
            anchors.push(t);
        }
        let n = 1440;
        let at = |i: i64| t0 + (t1 - t0) * i as f64 / n as f64;
        let ds: Vec<f64> = (0..=n).map(|i| self.d(at(i)).0).collect();
        for i in 0..=n as usize {
            let l = if i > 0 { ds[i - 1] } else { f64::INFINITY };
            let r = if i < n as usize {
                ds[i + 1]
            } else {
                f64::INFINITY
            };
            if ds[i] <= l && ds[i] <= r {
                let (mut a, mut b) = (at((i as i64 - 1).max(0)), at((i as i64 + 1).min(n)));
                for _ in 0..80 {
                    let (x, y) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
                    if self.d(x).0 < self.d(y).0 {
                        b = y
                    } else {
                        a = x
                    }
                }
                anchors.push(0.5 * (a + b));
            }
        }
        let mut g = vec![t0, t1];
        for i in 0..=720 {
            g.push(t0 + (t1 - t0) * i as f64 / 720.0);
        }
        for an in anchors {
            let mut h = 1e-13;
            while h < 4.0 {
                for s in [-1.0, 1.0] {
                    if let Some(t) = self.inside_a(an + s * h) {
                        g.push(t);
                    }
                }
                h *= 1.25;
            }
            if let Some(t) = self.inside_a(an) {
                g.push(t);
            }
        }
        g.sort_by(|a, b| a.partial_cmp(b).unwrap());
        g
    }
    /// runs with d<=c along A: (from,to)
    fn runs(&self, g: &[(f64, f64)], c: f64) -> Vec<(f64, f64)> {
        let mut out: Vec<(f64, f64)> = vec![];
        let mut on = false;
        for &(t, d) in g {
            if d <= c {
                if on {
                    out.last_mut().unwrap().1 = t
                } else {
                    out.push((t, t));
                    on = true
                }
            } else {
                on = false
            }
        }
        if self.endless.0 && out.len() > 1 && g[0].1 <= c && g[g.len() - 1].1 <= c {
            let f = out.remove(0);
            out.last_mut().unwrap().1 = f.1 + TAU;
        }
        out
    }
    fn read<T: StoresFoot>(&self) -> [Result<Vec<V>, String>; 2] {
        let k = T::from_f64;
        let p3 = |v: V| Point3::new(k(v[0]), k(v[1]), k(v[2]));
        let v3 = |v: V| Vec3::new(k(v[0]), k(v[1]), k(v[2]));
        let fr = |c: V, n: V, u: V| Frame::new(p3(c), v3(n), v3(u));
        let at = fr([0.0; 3], [0., 0., 1.], [1., 0., 0.]);
        let ca = if self.a == self.b {
            Curve3::Circle(Circle::new(at, Size::fixture(k(self.a))))
        } else {
            Curve3::Ellipse(Ellipse::new(
                at,
                Size::fixture(k(self.a)),
                Size::fixture(k(self.b)),
            ))
        };
        let cb = match self.other {
            B::Line { o, d } => Curve3::line(p3(o), UnitVec3::squared(v3(d))),
            B::Circ { c, u, v, r } => {
                Curve3::Circle(Circle::new(fr(c, cross(u, v), u), Size::fixture(k(r))))
            }
        };
        let mut a = Span::new(&ca, (k(self.sa.0), k(self.sa.1)));
        let mut b = Span::new(&cb, (k(self.sb.0), k(self.sb.1)));
        if self.endless.0 {
            a = a.endless();
        }
        if self.endless.1 {
            b = b.endless();
        }
        let band = Band::new(self.z, self.e).unwrap();
        let mid = geom_core::interval::middle_of::<T>;
        [(a, b), (b, a)].map(|(a, b)| match meet(&a, &b, band) {
            Ok(m) => {
                if m.shared.is_some() {
                    Err("shared".into())
                } else {
                    Ok(m.points
                        .iter()
                        .map(|m| [mid(m.point.x), mid(m.point.y), mid(m.point.z)])
                        .collect())
                }
            }
            Err(e) => Err(format!("{:?}", e.fault).chars().take(150).collect()),
        })
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Truth {
    meets: Vec<(f64, f64)>,
    between: Vec<f64>,
    clean: bool,
}

fn truth(c: &Case) -> (Truth, Vec<(f64, f64)>) {
    let g: Vec<(f64, f64)> = c.grid().into_iter().map(|t| (t, c.d(t).0)).collect();
    let m = c.runs(&g, 0.98 * c.z);
    let wide = c.runs(&g, 1.02 * c.z);
    let st = c.runs(&g, 1.02 * c.e);
    let stn = c.runs(&g, 0.98 * c.e);
    let between: Vec<f64> = m
        .windows(2)
        .map(|w| {
            g.iter()
                .filter(|(t, _)| *t > w[0].1 && *t < w[1].0)
                .map(|x| x.1)
                .fold(0.0, f64::max)
        })
        .collect();
    let holds = |s: &(f64, f64), x: &(f64, f64)| {
        x.0 >= s.0 - 1e-15 && x.1 <= s.1 + 1e-15
            || (s.1 > PI && x.0 + TAU >= s.0 && x.1 + TAU <= s.1)
    };
    let clean = m.len() == wide.len()
        && st.len() == stn.len()
        && st
            .iter()
            .all(|s| m.iter().filter(|x| holds(s, x)).count() == 1);
    (
        Truth {
            meets: m,
            between,
            clean,
        },
        g,
    )
}

/// kinds of failure of an Ok answer
fn judge(c: &Case, tr: &Truth, g: &[(f64, f64)], got: &[V]) -> Option<(&'static str, f64, f64)> {
    let e = c.e;
    // false point
    for p in got {
        let near = g
            .iter()
            .filter(|(_, d)| *d <= 1.03 * c.z)
            .map(|(t, _)| norm(sub(c.pa(*t), *p)))
            .fold(f64::INFINITY, f64::min);
        let dmin = g.iter().map(|x| x.1).fold(f64::INFINITY, f64::min);
        let own = {
            let mut t = (p[1] / c.b).atan2(p[0] / c.a);
            for _ in 0..30 {
                let (sn, cs) = t.sin_cos();
                let (dx, dy) = (c.a * cs - p[0], c.b * sn - p[1]);
                t -= (-c.a * sn * dx + c.b * cs * dy) / ((c.a * sn).powi(2) + (c.b * cs).powi(2));
            }
            let t = c.inside_a(t).unwrap_or(t);
            c.d(t).0 / c.z
        };
        if near > 2.5 * c.z && own > 1.05 {
            return Some(("FALSE", own, dmin / c.z));
        }
    }
    // spans whose own two ends are one meeting are not told apart (the ring)
    let ga = norm(sub(c.pa(c.sa.0), c.pa(c.sa.1)));
    let gb = norm(sub(c.pb(c.sb.0), c.pb(c.sb.1)));
    if (!c.endless.0 && ga < 1.05 * c.e) || (!c.endless.1 && gb < 1.05 * c.e) {
        return Some(("ends-one", 0.0, 0.0));
    }
    let runs = &tr.meets;
    let foot = |p: &V| {
        let mut t = (p[1] / c.b).atan2(p[0] / c.a);
        for _ in 0..30 {
            let (sn, cs) = t.sin_cos();
            let (dx, dy) = (c.a * cs - p[0], c.b * sn - p[1]);
            t -= (-c.a * sn * dx + c.b * cs * dy) / ((c.a * sn).powi(2) + (c.b * cs).powi(2));
        }
        t
    };
    let dist = |r: &(f64, f64), p: &V| {
        let t = foot(p);
        if (t - r.0).rem_euclid(TAU) <= r.1 - r.0 {
            0.0
        } else {
            norm(sub(c.pa(r.0), *p)).min(norm(sub(c.pa(r.1), *p)))
        }
    };
    let wide = c.runs(g, 1.03 * c.z);
    for (i, r0) in runs.iter().enumerate() {
        let r = wide
            .iter()
            .find(|w| w.0 <= r0.0 && w.1 >= r0.1)
            .unwrap_or(r0);
        let far = got.iter().map(|p| dist(r, p)).fold(f64::INFINITY, f64::min);
        let said = got.iter().any(|p| {
            let t = foot(p);
            [r.0, r.1].iter().any(|&q| {
                let turn = (q - t + PI).rem_euclid(TAU) - PI;
                (0..=200).all(|i| {
                    let x = t + turn * i as f64 / 200.0;
                    let sp = c.a.max(c.b);
                    let up = (x - c.sa.0).rem_euclid(TAU);
                    (c.endless.0
                        || up <= c.sa.1 - c.sa.0 + 2.0 * c.z / sp
                        || (TAU - up) * sp < 2.0 * c.z)
                        && c.d(x).0 <= 1.05 * c.z
                })
            })
        });
        if far > 1.05 * e && !said {
            // the least "between" to a reported neighbour
            let mut b = f64::INFINITY;
            if i > 0 {
                b = b.min(tr.between[i - 1]);
            }
            if i < tr.between.len() {
                b = b.min(tr.between[i]);
            }
            if b < 1.05 * c.z {
                continue;
            }
            let kind = if b > 1.03 * e {
                "UNSAID-APART"
            } else {
                "UNSAID-C5"
            };
            return Some((kind, b / c.z, far));
        }
    }
    // two reports in one meeting
    for r in &c.runs(g, 1.02 * c.z) {
        let n = got.iter().filter(|p| dist(r, p) <= 1.5 * c.z).count();
        if n > 1 {
            return Some(("TWICE", n as f64, 0.0));
        }
    }
    None
}

/// a far smaller circle through the rim of a large one, its plane leaning by what lays a few to a thousand zeros of offset off
fn small(r: &mut Rng, ratio: f64) -> Option<Case> {
    let z = [1e-6, 1e-9][r.below(2)];
    let a = r.log_uniform(0.05, 5.0);
    let q = (a * r.log_uniform(1e-7, 1e-2)).max(20.0 * z);
    if q > a {
        return None;
    }
    let al = (2.0 * z * r.log_uniform(0.5, 1e3) / a).sqrt();
    let al = sgn(r, al);
    let ph = r.range(-PI, PI);
    let (rad, tan) = ([ph.cos(), ph.sin(), 0.0], [-ph.sin(), ph.cos(), 0.0]);
    let w = r.range(-0.4, 0.4) * PI; // which way the centre stands off the rim, near the depth
    let side = sgn(r, 1.0);
    let out = q * side * r.range(0.0, 1.05);
    let cen = add(rad.map(|x| x * a), rad, out);
    let axis = {
        let m = r.range(-0.5, 0.5);
        unit(add(tan, rad, m))
    };
    let k = |v: V| {
        let c = cross(axis, v);
        add(
            add(v.map(|x| x * al.cos()), c, al.sin()),
            axis,
            dot(axis, v) * (1.0 - al.cos()),
        )
    };
    let (u, v) = (k(rad), k(tan));
    Some(Case {
        a,
        b: a,
        other: B::Circ { c: cen, u, v, r: q },
        sa: (ph + PI, ph + PI + TAU),
        sb: (w, w + TAU),
        z,
        e: ratio * z,
        endless: (true, true),
    })
}

fn lean(r: &mut Rng, ratio: f64) -> Option<Case> {
    let z = [1e-6, 1e-9][r.below(2)];
    let e = ratio * z;
    let a = r.log_uniform(1e-3, 10.0);
    let q = match r.below(3) {
        0 => a * r.log_uniform(1e-3, 1e3),
        1 => {
            a * (1.0 + {
                let m = r.log_uniform(1e-5, 0.3);
                sgn(r, m)
            })
        }
        _ => a * r.log_uniform(0.2, 5.0),
    };
    let th = r.range(-PI, PI);
    let p = [a * th.cos(), a * th.sin(), 0.0];
    let t = [-th.sin(), th.cos(), 0.0];
    let inn = [-th.cos(), -th.sin(), 0.0];
    let turn = {
        let m = r.log_uniform(1e-6, 1.0);
        sgn(r, m)
    };
    let u0 = add([t[0] * turn.cos(), t[1] * turn.cos(), 0.0], inn, turn.sin());
    let side = sgn(r, 1.0);
    let ic = [-u0[1] * side, u0[0] * side, 0.0];
    let al = {
        let m = r.log_uniform(1e-9, 1.0);
        sgn(r, m)
    };
    let ph = r.range(0.0, TAU);
    let ax = [ph.cos(), ph.sin(), 0.0];
    let rot = |w: V| {
        let k = cross(ax, w);
        add(
            add(
                [w[0] * al.cos(), w[1] * al.cos(), w[2] * al.cos()],
                k,
                al.sin(),
            ),
            ax,
            dot(ax, w) * (1.0 - al.cos()),
        )
    };
    let ic = unit(rot(ic));
    let v = unit(add(rot(u0), ic, -dot(rot(u0), ic)));
    let off = if r.below(2) == 0 {
        0.0
    } else {
        z * r.range(-1.5, 1.5)
    };
    let lift = if r.below(2) == 0 {
        0.0
    } else {
        z * r.range(-0.9, 0.9)
    };
    let cen = add(add(add(p, inn, off), [0., 0., 1.], lift), ic, q);
    let b0 = sgn(r, 1.0) * r.log_uniform(1e-9, 1.0) * PI;
    let mut c = Case {
        a,
        b: a,
        other: B::Circ {
            c: cen,
            u: ic.map(|x| -x),
            v,
            r: q,
        },
        sa: (th + PI, th + PI + TAU),
        sb: (-PI, PI),
        z,
        e,
        endless: (true, true),
    };
    if r.below(2) == 0 {
        let x = th + b0 / 7.0;
        c.sa = (x, x + r.range(0.05, 6.2));
        c.endless.0 = false;
    }
    if r.below(2) == 0 {
        let x = sgn(r, 1.0) * r.log_uniform(1e-9, 1.0);
        c.sb = (x, x + r.range(0.05, 6.2));
        c.endless.1 = false;
    }
    Some(c)
}

fn sgn(r: &mut Rng, x: f64) -> f64 {
    if r.below(2) == 0 { x } else { -x }
}

fn pose_of(r: &mut Rng, fam: usize, ratio: f64) -> Option<Case> {
    let z = [1e-6, 1e-9][r.below(2)];
    let e = ratio * z;
    let a = r.log_uniform(0.01, 10.0);
    let b = if fam == 1 {
        a * r.log_uniform(1e-3, 1.0)
    } else {
        a
    };
    let th = r.range(-PI, PI);
    let (s, co) = th.sin_cos();
    let p = [a * co, b * s, 0.0];
    let t = unit([-a * s, b * co, 0.0]);
    let inn = [-t[1], t[0], 0.0];
    let off = if r.below(2) == 0 {
        0.0
    } else {
        z * r.range(-2.0, 2.0)
    };
    // turn: near the scale at which extremes are about the band
    let turn = {
        let m = if r.below(2) == 0 {
            r.log_uniform(1e-6, 1.5)
        } else {
            (2.0 * z * r.log_uniform(0.1, 300.0) / a).sqrt()
        };
        sgn(r, m)
    };
    let (st, ct) = turn.sin_cos();
    let u = add([t[0] * ct, t[1] * ct, 0.0], inn, st);
    let lift = if r.below(2) == 0 {
        0.0
    } else {
        z * r.range(-1.1, 1.1)
    };
    let o = add(add(p, inn, off), [0., 0., 1.], lift);
    let slant = match r.below(3) {
        0 => 0.0,
        1 => r.range(0.0, 1.2),
        _ => r.log_uniform(0.01, 20.0),
    };
    let mut other;
    let mut per = None;
    if fam == 2 {
        let q = match r.below(3) {
            0 => a * r.log_uniform(1e-2, 1e2),
            1 => {
                a * (1.0 + {
                    let m = r.log_uniform(1e-4, 0.5);
                    sgn(r, m)
                })
            }
            _ => a * r.log_uniform(0.2, 5.0),
        };
        let side = sgn(r, 1.0);
        // frame: plane tilted about a random in-plane axis through o or the centre
        let al = slant * z / q;
        let ph = r.range(0.0, TAU);
        let ax = [ph.cos(), ph.sin(), 0.0];
        let rot = |w: V| {
            let k = cross(ax, w);
            add(
                add(
                    [w[0] * al.cos(), w[1] * al.cos(), w[2] * al.cos()],
                    k,
                    al.sin(),
                ),
                ax,
                dot(ax, w) * (1.0 - al.cos()),
            )
        };
        let ic = [-u[1] * side, u[0] * side, 0.0];
        let cen = if r.below(2) == 0 {
            add(o, rot(ic), q)
        } else {
            add(o, ic, q)
        };
        let uu = rot(ic.map(|x| -x));
        let vv = rot(u);
        other = B::Circ {
            c: cen,
            u: unit(uu),
            v: unit(vv),
            r: q,
        };
        per = Some(q);
    } else {
        let sl = slant * z / a;
        other = B::Line {
            o,
            d: unit(add(u, [0., 0., 1.], sl)),
        };
    }
    let mut c = Case {
        a,
        b,
        other,
        sa: (0.0, TAU),
        sb: (0.0, TAU),
        z,
        e,
        endless: (false, false),
    };
    let (rt, crest, ..) = c.roots();
    let mut anch = vec![th];
    anch.extend(&rt);
    if r.below(3) == 0 {
        anch.push(crest);
        anch.push(crest + PI);
    }
    let offs = |r: &mut Rng, scale: f64| {
        let m = match r.below(4) {
            0 => 0.0,
            1 => r.range(0.0, 30.0 * z),
            _ => r.log_uniform(0.1 * z, 1e6 * z).min(0.3 * scale),
        };
        let s = sgn(r, m);
        s / scale
    };
    let bpar = |c: &Case, t: f64| {
        let mut c2 = *c;
        c2.endless.1 = true;
        if let B::Line { .. } = c.other {
            c2.sb = (-1e9, 1e9)
        };
        c2.d(t).1
    };
    let pick = |r: &mut Rng, c: &Case| {
        let i = r.below(anch.len());
        anch[i]
    };
    let end_a = |r: &mut Rng, c: &Case| {
        if r.below(4) != 0 {
            let x = pick(r, c);
            let t = x;
            let sp = (a * t.sin()).hypot(b * t.cos());
            x + offs(r, sp)
        } else {
            r.range(-PI, PI)
        }
    };
    let end_b = |r: &mut Rng, c: &Case| {
        if r.below(4) != 0 {
            let x = pick(r, c);
            bpar(c, x) + offs(r, per.unwrap_or(1.0))
        } else {
            match per {
                Some(_) => r.range(-PI, PI),
                None => sgn(r, 1.0) * a * r.log_uniform(1e-3, 3.0),
            }
        }
    };
    let (sa0, sa1) = (end_a(r, &c), end_a(r, &c));
    let up = (sa1 - sa0).rem_euclid(TAU);
    if up * b < 3.0 * e || (TAU - up) * a < 0.05 * z {
        return None;
    }
    c.sa = (sa0, sa0 + up);
    if r.below(12) == 0 {
        c.sa = (sa0, sa0 + TAU);
        c.endless.0 = true;
    }
    let (b0, b1) = (end_b(r, &c), end_b(r, &c));
    match per {
        Some(q) => {
            let up = (b1 - b0).rem_euclid(TAU);
            if up * q < 3.0 * e || (TAU - up) * q < 0.05 * z {
                return None;
            }
            c.sb = (b0, b0 + up);
            if r.below(12) == 0 {
                c.sb.1 = b0 + TAU;
                c.endless.1 = true;
            }
        }
        None => {
            if (b0 - b1).abs() < 3.0 * e {
                return None;
            }
            c.sb = (b0.min(b1), b0.max(b1));
        }
    }
    Some(c)
}

fn rv_search() {
    let n: usize = std::env::var("RV_N").unwrap().parse().unwrap();
    let ratio: f64 = std::env::var("RV_RATIO").map_or(10.0, |x| x.parse().unwrap());
    let fams: Vec<usize> =
        std::env::var("RV_FAM").map_or(vec![0, 1, 2, 3], |x| vec![x.parse().unwrap()]);
    let iv = std::env::var("RV_IV").is_ok();
    let show: usize = std::env::var("RV_SHOW").map_or(3, |x| x.parse().unwrap());
    let mut rng = fuzz::start("rv");
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut worst = std::collections::BTreeMap::<String, (usize, f64, String)>::new();
    for i in 0..n {
        let fam = fams[i % fams.len()];
        let Some(c) = (if fam == 4 {
            small(&mut rng, ratio)
        } else if fam == 3 {
            lean(&mut rng, ratio)
        } else {
            pose_of(&mut rng, fam, ratio)
        }) else {
            continue;
        };
        let (tr, g) = truth(&c);
        let modes: &[u8] = if iv { &[0, 10] } else { &[0] };
        let mut ok = vec![];
        for &mode in modes {
            let reads = if mode >= 10 {
                c.read::<Interval>()
            } else {
                c.read::<f64>()
            };
            for (o, got) in reads.iter().enumerate() {
                let key = match got {
                    Err(w) if w == "shared" => "shared".to_string(),
                    Err(_) => {
                        if tr.clean {
                            "refuse-clean".into()
                        } else {
                            "refuse-ok".into()
                        }
                    }
                    Ok(m) => match judge(&c, &tr, &g, m) {
                        None => "right".into(),
                        Some((k, x, far)) => {
                            let w = worst.entry(format!("m{mode} fam{fam} {k}")).or_insert((
                                0,
                                0.0,
                                String::new(),
                            ));
                            w.0 += 1;
                            if w.0 <= show || far > w.1 {
                                let slant = 0;
                                println!(
                                    "== m{mode} o{o} fam{fam} {k} between/z={x:.3} far={far:.3e} meets={:?} got={m:?}\n   {c:?}",
                                    tr.meets
                                );
                                w.1 = w.1.max(far);
                            }
                            k.to_string()
                        }
                    },
                };
                ok.push((mode, o, key.clone(), got.as_ref().err().cloned()));
                *tally.entry(format!("fam{fam} m{mode} {key}")).or_default() += 1;
                if key == "right" {
                    *tally
                        .entry(format!(
                            "fam{fam} m{mode} right-with-{}",
                            tr.meets.len().min(3)
                        ))
                        .or_default() += 1;
                }
                if key == "FALSE" {
                    println!("BOTH {:?}", reads);
                }
            }
        }
        for o in 0..2 {
            let f = |m: u8| ok.iter().find(|k| k.0 == m && k.1 == o).cloned();
            if let (Some(p), Some(m)) = (f(0), f(1)) {
                if m.2 == "right" && p.3.is_some() {
                    let k = format!(
                        "fam{fam} REGRESS {} {}",
                        if tr.clean { "clean" } else { "dirty" },
                        if f(2).map_or(false, |x| x.2 == "right") {
                            "cured-by-m2"
                        } else {
                            ""
                        }
                    );
                    let e = tally.entry(k.clone()).or_default();
                    *e += 1;
                    if *e <= show {
                        println!(
                            "== {k} o{o} {:?} meets={:?} between={:?}\n   {c:?}",
                            p.3, tr.meets, tr.between
                        );
                    }
                }
                if p.2 != m.2 {
                    *tally
                        .entry(format!("fam{fam} main:{} -> pr:{}", m.2, p.2))
                        .or_default() += 1;
                }
            }
        }
    }
    for (k, v) in tally {
        println!("{v:>8} {k}");
    }
}

fn rv_lift() {
    let mut tal = std::collections::BTreeMap::new();
    for z0 in [1e-6, 1e-9] {
        for ratio in [1.2, 1.3, 1.5, 2.5, 10.0] {
            for (fam, q) in [
                (0usize, 0.0),
                (2, 0.42),
                (2, 1.5),
                (2, -0.5),
                (2, 0.376),
                (2, 0.375 * (1.0 + 30.0 * z0)),
            ] {
                for z in [z0] {
                    for lift in [0.0, 0.6, 0.9] {
                        for tilt in [0.0, 0.45, 0.9] {
                            for bulge in [0.5, 0.9] {
                                let r = 0.375;
                                let kap: f64 = if fam == 0 { 1.0 / r } else { 1.0 / r - 1.0 / q };
                                // crest at angle 0; other curve crosses at +-w, crest bulge*z outside/inside
                                let w = (2.0 * bulge * z / kap.abs()).sqrt();
                                let x0 = r - kap.signum() * bulge * z;
                                let al = tilt * z / if fam == 0 { r } else { q.abs() };
                                let other = if fam == 0 {
                                    B::Line {
                                        o: [x0, 0., lift * z],
                                        d: unit([0., 1., al]),
                                    }
                                } else {
                                    // tilt about the radial axis: heights part along the arc
                                    let c = [x0 - q, 0., lift * z];
                                    B::Circ {
                                        c,
                                        u: [q.signum(), 0., 0.],
                                        v: unit([0., q.signum(), al * q.signum()]),
                                        r: q.abs(),
                                    }
                                };
                                let speed = if fam == 0 { 1.0 } else { q.abs() };
                                let half = (1.0 - lift * lift).sqrt();
                                // the arc's gap, 1.2 e wide, inside the band about the crossing at -w; the other runs through it
                                let gap = 2.4 * ratio * z;
                                let c = Case {
                                    a: r,
                                    b: r,
                                    other,
                                    sa: ((-w + 0.5 * gap) / r, (-w - 0.5 * gap) / r + TAU),
                                    sb: ((-3.0 * w - 0.01) / speed, (3.0 * w + 0.02) / speed),
                                    z,
                                    e: ratio * z,
                                    endless: (false, false),
                                };
                                let (tr, g) = truth(&c);
                                for m in [0u8, 10] {
                                    for (o, got) in (if m < 10 {
                                        c.read::<f64>()
                                    } else {
                                        c.read::<Interval>()
                                    })
                                    .iter()
                                    .enumerate()
                                    {
                                        let v = match got {
                                            Ok(p) => judge(&c, &tr, &g, p)
                                                .map(|x| {
                                                    format!(
                                                        "{} between={:.2}z far={:.2e}",
                                                        x.0, x.1, x.2
                                                    )
                                                })
                                                .unwrap_or("right".into()),
                                            Err(_) => "refuse".into(),
                                        };
                                        *tal.entry(format!(
                                            "m{m} e/z={ratio} lift={lift} tilt={tilt} two={} {}",
                                            tr.meets.len() > 1,
                                            v.split(' ').next().unwrap()
                                        ))
                                        .or_insert(0usize) += 1;
                                        if let Err(e) = got {
                                            if m == 0 && o == 0 && ratio == 10.0 && z == 1e-9 {
                                                println!(
                                                    "R {fam} q={q} lift={lift} tilt={tilt} b={bulge} meets={:?} between={:?} {e}",
                                                    tr.meets, tr.between
                                                );
                                            }
                                        }
                                        if v != "right" && v != "refuse" {
                                            println!(
                                                "m{m} o{o} e/z={ratio} fam{fam} q={q} z={z:e} lift={lift} tilt={tilt} bulge={bulge}: {v} meets={} got={}",
                                                tr.meets.len(),
                                                got.as_ref().unwrap().len()
                                            );
                                            if m == 0 && o == 0 {
                                                println!("    {c:?}");
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for (k, v) in tal {
        println!("{v:>4} {k}");
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("lift") {
        rv_lift()
    } else {
        rv_search()
    }
}
