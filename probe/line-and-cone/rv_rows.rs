#![allow(warnings, clippy::all)]
//! Review probe: special poses of a line against a cone, against exact arithmetic.
use super::line_quadric::{ConeRoots, line_cone_roots};
use crate::exact_q::Q;
use geom_core::{Band, Interval, Point3, Real, Tol, UnitVec3, Vec3};
#[derive(Clone, Copy, Debug)]
pub struct P {
    pub line: geom::Line<f64>,
    pub cone: geom::Line<f64>,
    pub slope: f64,
    pub run: (f64, f64),
}
pub enum R {
    One(f64),
    Two(f64, f64),
    Miss,
    Apex(f64),
    Ref(String),
}
impl P {
    pub fn read(&self, b: Band) -> R {
        let me = *self;
        let got = std::panic::catch_unwind(|| {
            line_cone_roots(
                me.line,
                (me.cone, geom::ConeSlope::fixture(me.slope)),
                me.run,
                b,
            )
        });
        match got {
            Err(_) => R::Ref("PANIC".into()),
            Ok(Err(e)) => R::Ref("escalates".into()),
            Ok(Ok(Err(e))) => R::Ref(format!("{e:?}").chars().take(30).collect()),
            Ok(Ok(Ok(ConeRoots::Two([a, b])))) => R::Two(a, b),
            Ok(Ok(Ok(ConeRoots::Miss))) => R::Miss,
            Ok(Ok(Ok(ConeRoots::Apex(t)))) => R::Apex(t),
            Ok(Ok(Ok(one))) => R::One(only(one)),
        }
    }
    /// exact signed residual at t: positive inside either nappe
    pub fn res(&self, t: f64) -> f64 {
        self.resq(&Q::of(t))
    }
    pub fn resq(&self, t: &Q) -> f64 {
        let q = |v: [f64; 3]| v.map(Q::of);
        let (o, d, a, k) = (
            q(self.line.origin.to_array()),
            q(self.line.dir.get().to_array()),
            q(self.cone.origin.to_array()),
            q(self.cone.dir.get().to_array()),
        );
        let w = [0, 1, 2].map(|i| o[i].add(&d[i].mul(t)).sub(&a[i]));
        let dot =
            |a: &[Q; 3], b: &[Q; 3]| a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]));
        let (wk, ww, kk) = (dot(&w, &k), dot(&w, &w), dot(&k, &k));
        let s = Q::of(self.slope);
        let s2 = s.mul(&s);
        // h² s² − ρ² , times cos², h² = wk²/kk, ρ² = ww − h²
        let h2 = wk.mul(&wk).div(&kk);
        let r2 = ww.sub(&h2);
        let g = h2.mul(&s2).sub(&r2);
        let one = Q::of(1.0);
        let (h, rho) = (
            h2.ratio(&one).max(0.0).sqrt(),
            r2.ratio(&one).max(0.0).sqrt(),
        );
        let c = 1.0 / (1.0 + self.slope * self.slope).sqrt();
        // (h s − ρ)c = g c /(h s + ρ)
        let den = h * self.slope + rho;
        if den == 0.0 {
            0.0
        } else {
            g.ratio(&one) * c / den
        }
    }
    /// exact turn of the form in the run, if any
    pub fn vertex(&self) -> Option<Q> {
        let q = |v: [f64; 3]| v.map(Q::of);
        let (o, d, a, k) = (
            q(self.line.origin.to_array()),
            q(self.line.dir.get().to_array()),
            q(self.cone.origin.to_array()),
            q(self.cone.dir.get().to_array()),
        );
        let w = [0, 1, 2].map(|i| o[i].sub(&a[i]));
        let dot =
            |a: &[Q; 3], b: &[Q; 3]| a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]));
        let s = Q::of(self.slope);
        let wide = Q::of(1.0).add(&s.mul(&s));
        let kk = dot(&k, &k);
        let f = |x: &[Q; 3], y: &[Q; 3]| {
            dot(x, &k)
                .mul(&dot(y, &k))
                .mul(&wide)
                .sub(&dot(x, y).mul(&kk))
        };
        let (aa, bb) = (f(&d, &d), f(&w, &d));
        let z = Q::of(0.0);
        if aa.le(&z) && z.le(&aa) {
            return None;
        }
        let v = z.sub(&bb.div(&aa));
        v.within(self.run.0, self.run.1).then_some(v)
    }
}
/// (exact number of definite crossings on the run, how definite; the least |res|)
pub fn truth(p: &P) -> (usize, f64, f64) {
    let (l, h) = (p.res(p.run.0), p.res(p.run.1));
    let mut c = vec![l];
    if let Some(v) = p.vertex() {
        c.push(p.resq(&v));
    }
    c.push(h);
    let n = c
        .windows(2)
        .filter(|w| (w[0] > 0.0) != (w[1] > 0.0))
        .count();
    let least = c.iter().fold(f64::MAX, |m, x| m.min(x.abs()));
    (
        n,
        least,
        if n == 0 {
            least
        } else {
            -c.windows(2)
                .filter(|w| (w[0] > 0.0) != (w[1] > 0.0))
                .map(|w| w[0].abs().min(w[1].abs()))
                .fold(0.0, f64::max)
        },
    )
}
#[test]
fn rv_door() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut r = test_utils::fuzz::start("rv door");
    let n: usize = std::env::var("RVN")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(200000);
    let smin: f64 = std::env::var("RVS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1e-3);
    let mut tab = std::collections::BTreeMap::<String, usize>::new();
    let mut worst = std::collections::BTreeMap::<String, (f64, String)>::new();
    let mut shown = 0;
    for i in 0..n {
        let eps = [1e-6, 1e-9, 1.37e-12][i % 3];
        let b = Band::new(eps, 10.0 * eps).unwrap();
        let slope = r.log_uniform(smin, 1.0 / smin.max(1e-3));
        let axis = if r.below(2) == 0 {
            UnitVec3::exact_z()
        } else {
            UnitVec3::along(Vec3::new(
                r.range(-1.0, 1.0),
                r.range(-1.0, 1.0),
                r.range(0.1, 1.0),
            ))
        };
        let far = [0.0, 1.0, 300.0][r.below(3) as usize];
        let apex = Point3::new(
            r.range(-1.0, 1.0) * far,
            r.range(-1.0, 1.0) * far,
            r.range(-1.0, 1.0) * far,
        );
        let len = r.log_uniform(1e-6, 1e3);
        let rho = r.log_uniform(1e-3, 1e2);
        let half = slope.atan();
        let (u, v) = axis.get().orthonormal_basis();
        let gen_ = |az: f64, half: f64| {
            axis.get() * half.cos() + (u * az.cos() + v * az.sin()) * half.sin()
        };
        let slant = rho / half.sin() * if r.below(2) == 0 { 1.0 } else { -1.0 };
        if slant.abs() * half.cos() > 1e6 {
            continue;
        }
        let on = apex + gen_(0.0, half) * slant;
        let nrm = {
            let g = gen_(0.0, half);
            let radial = u;
            (radial - g * radial.dot(g)).normalize()
        };
        let m = eps
            * [0.0, 0.3, 0.9, 3.0, 9.0, 11.0, 30.0, 300.0, 1e4][r.below(9) as usize]
            * if r.below(2) == 0 { 1.0 } else { -1.0 };
        let small = |r: &mut test_utils::fuzz::Rng| {
            eps / len
                * [0.0, 0.3, 3.0, 9.0, 30.0, 300.0, 1e4][r.below(7) as usize]
                * r.range(-1.0, 1.0)
        };
        let fam = r.below(7);
        let (name, at, dir) = match fam {
            0 => ("parallel", on, gen_(r.range(0.0, 3.14), half)),
            1 => ("near-parallel", on, {
                let o = small(&mut r);
                gen_(r.range(0.0, 3.14), half + o)
            }),
            2 => ("generator", on + nrm * m, {
                let o = small(&mut r);
                gen_(0.0, half + o)
            }),
            3 => ("near-apex", apex + v * m, {
                let o = small(&mut r);
                gen_(
                    r.range(0.0, 3.14),
                    half + [0.0, o, r.range(-0.5, 0.5)][r.below(3) as usize],
                )
            }),
            4 => ("tangent", on + nrm * m, {
                let g = gen_(0.0, half);
                let t = g.cross(nrm);
                let a = r.log_uniform(1e-6, 1.0);
                g * a.cos() + t * a.sin()
            }),
            5 => (
                "free",
                on,
                Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)),
            ),
            _ => ("shallow", on, {
                let a = r.log_uniform(1e-6, 1.0);
                (gen_(0.0, half) * a.cos() + (nrm + v * r.range(-1.0, 1.0)) * a.sin())
            }),
        };
        let dir = UnitVec3::along(dir);
        // state origin off along the line
        let back = [0.0, 0.0, len, 100.0][r.below(4) as usize];
        let line = geom::Line {
            origin: at - dir.get() * back,
            dir,
        };
        // where the drawn point stands on the run: an end, off an end by a few eps, inside, or outside
        let f = match r.below(5) {
            0 => 0.0,
            1 => m / len,
            2 => 1.0 + m / len,
            3 => 1.0,
            _ => r.range(-0.3, 1.3),
        };
        let lo = back - f * len;
        let p = P {
            line,
            cone: geom::Line {
                origin: apex,
                dir: axis,
            },
            slope,
            run: (lo, lo + len),
        };
        if !(p.run.1 > p.run.0) {
            continue;
        }
        let (cnt, least, clear) = truth(&p);
        let got = p.read(b);
        let on = |t: f64| t > p.run.0 && t < p.run.1;
        let apx = {
            let t = line.param(apex).clamp(p.run.0, p.run.1);
            (line.at(t) - apex).norm()
        };
        let (k, bad): (String, f64) = match &got {
            // a miss is wrong by how definite a crossing it drops, or by how near it stands
            R::Miss => (
                "miss".into(),
                if clear < 0.0 {
                    -clear / eps
                } else if clear < eps {
                    1.0
                } else {
                    0.0
                },
            ),
            R::One(t) => ("one".into(), {
                let mut w: f64 = 0.0;
                if on(*t) {
                    w = p.res(*t).abs() / eps;
                } else if cnt == 1 && clear < 0.0 {
                    w = -clear / eps
                }
                if cnt > 1 {
                    w = w.max(-clear / eps)
                }
                w
            }),
            R::Two(a, c) => ("two".into(), {
                let mut w: f64 = 0.0;
                for t in [*a, *c] {
                    if on(t) {
                        w = w.max(p.res(t).abs() / eps)
                    }
                }
                let near = |t: f64| {
                    t > p.run.0 - 100.0 * eps - 1e-9 * len && t < p.run.1 + 100.0 * eps + 1e-9 * len
                };
                let k = [*a, *c].iter().filter(|t| near(**t)).count();
                if k < cnt && clear < 0.0 {
                    w = w.max(-clear / eps)
                }
                w
            }),
            R::Apex(t) => ("apex".into(), apx / eps),
            R::Ref(s) => (s.clone(), 0.0),
        };
        *tab.entry(format!(
            "{name} {k}{}",
            if bad > 1.0 { " BAD>1" } else { "" }
        ))
        .or_default() += 1;
        if bad > 10.0 && shown < 12 {
            shown += 1;
            println!(
                "BAD {name} {k} eps {eps:e} by {bad:.3} eps, slope {slope:e} rho {rho:e} len {len:e} count {cnt} clear {clear:e} {p:?}"
            );
        }
        let e = worst
            .entry(format!("{name} {k} {eps:e}"))
            .or_insert((0.0, String::new()));
        if bad > e.0 {
            *e = (
                bad,
                format!(
                    "slope {slope:e} rho {rho:e} len {len:e} back {back} cnt {cnt} clear {clear:e}"
                ),
            );
        }
    }
    for (k, v) in tab {
        println!("{k:40} {v}");
    }
    for (k, v) in worst {
        if v.0 > 0.5 {
            println!("WORST {k:40} {:.3} {}", v.0, v.1);
        }
    }
}
fn only(r: ConeRoots<f64>) -> f64 {
    let ConeRoots::One(t) = r else { unreachable!() };
    t
}
fn cls<T: crate::ScalarLanes>(
    d: &[f64; 12],
    p: T,
    moves: usize,
    eps: f64,
) -> Result<Vec<String>, String> {
    let f = T::from_f64;
    let by = |k: usize| if k == moves { p } else { T::zero() };
    // d: slope, azimuth, off-tilt, slant, normal offset, run lo, run len, sidestep, sine tilt, apex shift, base, _
    let s = f(d[0]) + by(0);
    let half = f(d[0].atan());
    let gen_ = |az: T, h: T| {
        let (sa, ca) = az.sin_cos();
        let (sh, ch) = h.sin_cos();
        Vec3::new(ca * sh, sa * sh, ch)
    };
    let (sh, ch) = half.sin_cos();
    let n = Vec3::new(ch, T::zero(), T::zero() - sh);
    let on = Point3::origin()
        + gen_(T::zero(), half) * f(d[3])
        + n * (f(d[4]) + by(1))
        + Vec3::unit_y() * f(d[7]);
    let dir =
        gen_(f(d[1]), half + f(d[2]) + by(2)) + Vec3::new(f(d[8]) + by(5), f(d[9]), T::zero());
    let line = geom::Curve3::Line(geom::Line {
        origin: on,
        dir: UnitVec3::along(dir),
    });
    let cone = geom::Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            Point3::new(by(3), T::zero(), T::zero()),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
        geom::ConeSlope::fixture(s),
    ));
    let run = (f(d[5]), f(d[5] + d[6]) + by(4));
    let span = crate::curve_pair::Span::new(&line, run);
    match super::cross(&span, &cone, Band::new(eps, 10.0 * eps).unwrap()) {
        Err(e) => Err("refused".into()),
        Ok(c) => Ok(c
            .meetings
            .iter()
            .map(|m| match m.on_span {
                super::OnSpan::Inside => "in".to_string(),
                super::OnSpan::End(e) => format!("end{e:?}"),
                super::OnSpan::Joined { end, .. } => format!("joined{end:?}"),
            })
            .chain([match c.pose {
                super::Pose::Lies(_) => "lies",
                super::Pose::Tangent(..) => "touch",
                super::Pose::Through(..) => "apex",
                _ => "",
            }
            .to_string()])
            .collect()),
    }
}
#[test]
fn rv_box() {
    use geom_core::k_stats::Bracket;
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, Sym, SymBudget};
    let mut r = test_utils::fuzz::start("rv box");
    let n: usize = std::env::var("RVN")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(20000);
    std::panic::set_hook(Box::new(|_| {}));
    let mut tab = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = std::collections::BTreeMap::<String, usize>::new();
    let half_pi = 3.14159265358979;
    for i in 0..n {
        let eps = 1e-9;
        let slope: f64 = [1.0, 0.5, 0.1, 3.0, 0.02][r.below(5) as usize];
        let fam = r.below(6);
        let mut d = [0.0; 12];
        d[0] = slope;
        d[3] = r.log_uniform(0.1, 10.0) * if r.below(2) == 0 { 1.0 } else { -1.0 };
        d[6] = r.log_uniform(0.01, 5.0);
        d[5] = -d[6] * [0.0, 1.0, 0.5, 0.3, -0.2, 1.2][r.below(6) as usize];
        let few = eps
            * [0.0, 0.0, 0.3, 3.0, 30.0, 1e4, 1e7][r.below(7) as usize]
            * if r.below(2) == 0 { 1.0 } else { -1.0 };
        let az = r.range(0.02, 3.1);
        let name = match fam {
            0 => {
                d[1] = [az, half_pi][r.below(2) as usize];
                d[4] = few;
                "parallel"
            }
            1 => {
                d[4] = few;
                "generator"
            }
            2 => {
                d[1] = [0.0, az][r.below(2) as usize];
                d[3] = d[4] + few;
                d[7] = few;
                "apex"
            }
            3 => {
                d[9] = r.log_uniform(1e-3, 1.0);
                d[4] = few;
                "tangent"
            }
            4 => {
                d[1] = az;
                d[2] = few / d[6];
                "nearpar"
            }
            _ => {
                d[1] = az;
                d[8] = r.range(-1.0, 1.0);
                d[9] = r.range(-1.0, 1.0);
                d[7] = few;
                "free"
            }
        };
        let moves = r.below(6) as usize;
        let half = [1e-10, 1e-9, 1e-8, 1e-6, 1e-4, 1e-3, 1e-2][r.below(7) as usize];
        if moves == 0 && half >= slope {
            continue;
        }
        let symb = r.below(2) == 0;
        let (got, log) = if symb {
            let (g, _) = with_session(
                SymBudget {
                    max_terms: 4096,
                    max_degree: 128,
                },
                || {
                    let b = Bracket::open();
                    let by = ParamSymbol::new(test_utils::symbol_id("p"));
                    let g = cls(
                        &d,
                        Sym::param_over(by, Interval::from_bounds(-half, half), -half, half),
                        moves,
                        eps,
                    );
                    (g, b.finish())
                },
            );
            g
        } else {
            let b = Bracket::open();
            let g = cls(&d, Interval::from_bounds(-half, half), moves, eps);
            (g, b.finish())
        };
        let ps: Vec<f64> = [-1.0, 1.0, 0.0, 0.5, -0.5]
            .into_iter()
            .map(|k| k * half)
            .chain((0..8).map(|_| r.range(-1.0, 1.0) * half))
            .chain(
                [eps, -eps, 5.0 * eps, -5.0 * eps, 11.0 * eps, -11.0 * eps]
                    .into_iter()
                    .filter(|p| p.abs() < half),
            )
            .collect();
        let mem: Vec<_> = ps
            .iter()
            .map(|&p| {
                let b = Bracket::open();
                let g = cls(&d, p, moves, eps);
                (p, g, b.finish())
            })
            .collect();
        let key = format!(
            "{name}/{}",
            ["slope", "normal", "tilt", "apex", "end", "dir"][moves]
        );
        let alike = mem.iter().all(|m| {
            m.1.is_ok()
                && m.1 == mem[0].1
                && m.2.verdicts == mem[0].2.verdicts
                && m.2.escalations.is_empty()
        });
        let closed = got.is_ok() && !log.left_open().any();
        let k = if closed {
            let part = mem.iter().find(|m| {
                m.1 != got || m.2.verdicts != log.verdicts || !m.2.escalations.is_empty()
            });
            if let Some(m) = part {
                let k = if m.1 != got { "WRONG" } else { "PARTED" };
                let c = shown.entry(k.into()).or_default();
                *c += 1;
                if *c < 6 {
                    println!(
                        "{k} {key} half {half:e} sym {symb} at {:e}: {got:?} {:?} / {:?} {:?} open {:?} d {d:?}",
                        m.0,
                        log.verdicts,
                        m.1,
                        m.2.verdicts,
                        m.2.escalations.len()
                    );
                }
                k
            } else {
                "closed"
            }
        } else if alike {
            let c = shown.entry("open".into()).or_default();
            *c += 1;
            let first = log
                .escalations
                .first()
                .map(|e| format!("{:?}", e.source.predicate));
            *tab.entry(format!("  OPENON {half:e} {first:?}"))
                .or_default() += 1;
            "OPEN-ALIKE"
        } else {
            "open"
        };
        if [1076usize, 2240, 2858, 5852, 6497, 7068].contains(&i) {
            println!("NUM {i} {key} d {d:?}");
            let one = |p: Interval, sy: bool| -> String {
                let f = |x: f64| Interval::from_f64(x);
                let _ = sy;
                let by = |k: usize| {
                    if k == moves {
                        p
                    } else {
                        Interval::from_f64(0.0)
                    }
                };
                let s = f(d[0]) + by(0);
                let half_ = f(d[0].atan());
                let g = |az: Interval, h: Interval| {
                    let (sa, ca) = az.sin_cos();
                    let (sh, ch) = h.sin_cos();
                    Vec3::new(ca * sh, sa * sh, ch)
                };
                let (sh, ch) = half_.sin_cos();
                let nn = Vec3::new(ch, f(0.0), f(0.0) - sh);
                let on = Point3::origin()
                    + g(f(0.0), half_) * f(d[3])
                    + nn * (f(d[4]) + by(1))
                    + Vec3::unit_y() * f(d[7]);
                let dir = g(f(d[1]), half_ + f(d[2]) + by(2))
                    + Vec3::new(f(d[8]) + by(5), f(d[9]), f(0.0));
                let line = geom::Line {
                    origin: on,
                    dir: UnitVec3::along(dir),
                };
                let cone = geom::Line {
                    origin: Point3::new(by(3), f(0.0), f(0.0)),
                    dir: UnitVec3::along(Vec3::unit_z()),
                };
                format!(
                    "{:?}",
                    line_cone_roots(
                        line,
                        (cone, geom::ConeSlope::fixture(s)),
                        (f(d[5]), f(d[5] + d[6]) + by(4)),
                        Band::new(eps, 10.0 * eps).unwrap()
                    )
                )
            };
            println!(
                "NUM {i} box {}",
                one(Interval::from_bounds(-half, half), symb)
            );
            println!("NUM {i} nominal {}", one(Interval::from_f64(0.0), symb));
        }
        println!(
            "CASE {i} {k} {key} {half:e} {symb} box {:?} mem0 {:?} alike {alike} n {} esc {:?}",
            got,
            mem[0].1,
            mem[0].2.verdicts.len(),
            log.escalations
                .iter()
                .map(|e| format!("{:?}", e.source.predicate).replace("geom_brep::", ""))
                .collect::<Vec<_>>()
        );
        *tab.entry(k.into()).or_default() += 1;
        if k != "closed" && k != "open" {
            *tab.entry(format!("{k} {key} {half:e}")).or_default() += 1;
        }
    }
    for (k, v) in tab {
        println!("{k:60} {v}");
    }
}
#[test]
fn rv_lead_row() {
    // topo's ball row, its reach halved
    for (what, reach) in [("whole", 2.0 * 2f64.sqrt()), ("half", 2f64.sqrt())] {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let phi = 15.0 * 1e-9 / (2.0 * 2f64.sqrt());
        let al = core::f64::consts::FRAC_PI_4;
        let dir = Vec3::new((al - phi).sin(), 0.0, (al - phi).cos());
        let n = Vec3::new(1.0, 0.0, -1.0) * core::f64::consts::FRAC_1_SQRT_2;
        let p = P {
            line: geom::Line {
                origin: Point3::new(1.0, 0.0, 1.0) + n * 0.5,
                dir: UnitVec3::along(dir),
            },
            cone: geom::Line {
                origin: Point3::origin(),
                dir: UnitVec3::exact_z(),
            },
            slope: 1.0,
            run: (0.0, 0.0),
        };
        let foot = p.line.param(p.cone.origin);
        let half = (reach * reach - 0.25f64).sqrt();
        let p = P {
            run: (foot - half, foot + half),
            ..p
        };
        println!(
            "ball {what}: {}",
            match p.read(b) {
                R::One(t) => format!("one {t}"),
                R::Two(a, c) => format!("two {a} {c}"),
                R::Miss => "miss".into(),
                R::Apex(_) => "apex".into(),
                R::Ref(s) => s,
            }
        );
    }
}
#[test]
fn rv_needle() {
    // a run that ends past a needle's wall by d
    let mut r = test_utils::fuzz::start("rv needle");
    let mut worst = std::collections::BTreeMap::<String, (usize, usize, f64, String)>::new();
    for i in 0..400000 {
        let eps = [1e-9, 1.37e-12][i % 2];
        let slope = 10f64.powi(-1 - (i / 2 % 6) as i32) * r.range(1.0, 3.0);
        let rho = r.log_uniform(0.01, 3.0);
        let len = r.log_uniform(0.01, 1.0);
        let h = rho / slope;
        let past = eps * r.log_uniform(11.0, 1e4);
        // the run starts outside by `out` and ends inside by `past`
        let out = past * r.range(0.5, 1.0);
        let apex = Point3::new(0.0, 0.0, -h);
        let (p0, p1) = (
            Point3::new(rho + out, 0.0, 0.0),
            Point3::new(
                rho + len * slope * 0.9 - past,
                r.range(-0.05, 0.05) * 0.0,
                len * 0.9,
            ),
        );
        let d = p1 - p0;
        let p = P {
            line: geom::Line {
                origin: p0,
                dir: UnitVec3::along(d),
            },
            cone: geom::Line {
                origin: apex,
                dir: UnitVec3::exact_z(),
            },
            slope,
            run: (0.0, d.norm()),
        };
        let (c, _, clear) = truth(&p);
        if c != 1 {
            continue;
        }
        let def = -clear / eps;
        if def < 10.0 {
            continue;
        }
        let k = format!("{eps:e} slope 1e-{}", 1 + i / 2 % 6);
        let got = p.read(Band::new(eps, 10.0 * eps).unwrap());
        let e = worst.entry(k).or_insert((0, 0, 0.0, String::new()));
        e.0 += 1;
        let miss = match got {
            R::Miss => true,
            R::One(t) => t < p.run.0 || t > p.run.1,
            _ => false,
        };
        if matches!(got, R::Ref(_)) {
            *REFD
                .lock()
                .unwrap()
                .entry(format!("{eps:e} slope 1e-{}", 1 + i / 2 % 6))
                .or_insert(0usize) += 1;
        }
        if miss {
            e.1 += 1;
            if def > e.2 {
                e.2 = def;
                e.3 = format!("rho {rho} len {len} h {h:e}");
            }
        }
    }
    println!("refused {:?}", REFD.lock().unwrap());
    for (k, v) in worst {
        println!(
            "{k}: {} definite crossings, {} read as none, the worst crossing {:.1} eps deep; {}",
            v.0, v.1, v.2, v.3
        );
    }
}
static REFD: std::sync::Mutex<std::collections::BTreeMap<String, usize>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());
