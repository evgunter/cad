//! Review probes of PR 10855: not for merging.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::all
)]

use super::{Cone, ConeReading, Dir, Fan, Material};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Decide, Interval, ParamSymbol, Point3, Sign, Sym, SymBudget, Tol, Vec3};

type P = [f64; 3];

/// A corner of a solid: its apex, its rays in turn, its material on the side
/// of the turn (convex where the rays turn one way, the complement reversed).
#[derive(Clone, Debug)]
struct Corner {
    apex: P,
    rays: Vec<P>,
}

fn pt<T: Decide>([x, y, z]: P) -> Point3<T> {
    let c = geom_core::test_support::fixture::<T>;
    Point3::new(c(x), c(y), c(z))
}

/// `move_` is added at t to one ray of one corner.
fn cone<T: Decide>(cs: &[Corner], mv: Option<(usize, usize, P)>, t: T) -> Cone<T, Dir<T>> {
    let o = Point3::origin();
    let mut fans = Vec::new();
    for (i, k) in cs.iter().enumerate() {
        let apex = pt::<T>(k.apex);
        let rays: Vec<Point3<T>> = k
            .rays
            .iter()
            .enumerate()
            .map(|(j, &r)| {
                let far = pt::<T>(r);
                match mv {
                    Some((a, b, d)) if (a, b) == (i, j) => {
                        let d = pt::<T>(d) - Point3::origin();
                        far + d * t
                    }
                    _ => far,
                }
            })
            .collect();
        for j in 0..rays.len() {
            let (a, b) = (rays[j], rays[(j + 1) % rays.len()]);
            fans.push(Fan {
                outward: (b - apex).cross(a - apex).normalize(),
                apex,
                rays: vec![super::point_ray(apex, b), super::point_ray(apex, a)],
            });
        }
    }
    Cone::gathered(o, fans, Vec::<Vec3<T>>::new()).expect("faces")
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("band")
}
fn logged<R>(read: impl FnOnce() -> R) -> (R, Recorded) {
    let b = Bracket::open();
    let r = read();
    (r, b.finish())
}
fn over<R>(half: f64, read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let s = ParamSymbol::new(test_utils::symbol_id("review"));
    geom_core::sym::with_session(
        SymBudget {
            max_terms: 4096,
            max_degree: 128,
        },
        || {
            read(Sym::param_over(
                s,
                Interval::from_bounds(-half, half),
                -half,
                half,
            ))
        },
    )
    .0
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: P) -> P {
    let l = dot(a, a).sqrt();
    a.map(|x| x / l)
}
/// Inside a trihedral `rays` (either turn): the material, and the least sine
/// off its three planes.
fn tri(rays: &[P], q: P) -> (bool, f64) {
    let q = unit(q);
    let turn = dot(rays[0], cross(rays[1], rays[2])).signum();
    let mut m = f64::MAX;
    let mut inside = true;
    for j in 0..3 {
        let s = turn * dot(q, unit(cross(rays[j], rays[(j + 1) % 3])));
        inside &= s > 0.0;
        m = m.min(s.abs());
    }
    (inside == (turn > 0.0), m)
}

struct R(u64);
impl R {
    fn n(&mut self, k: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % k
    }
    fn u(&mut self) -> f64 {
        self.n(1 << 40) as f64 / (1u64 << 40) as f64
    }
    fn s(&mut self) -> f64 {
        2.0 * self.u() - 1.0
    }
    fn of<T: Copy>(&mut self, a: &[T]) -> T {
        a[self.n(a.len() as u64) as usize]
    }
}

/// The author's two corners at `depth` eps past one plane at reach 1, read by
/// directions `reach` long, each clear of every plane by 0.03 rad.
#[test]
fn probe_overlap_by_reach() {
    let e = band().zero();
    println!("eps {e:e} K-band {:e}", band().escalate());
    for (first, depth) in [0.0, 0.1, 0.3, 0.95]
        .into_iter()
        .flat_map(|d| [(false, d), (true, d)])
    {
        for reach in [0.1, 1.0, 3.0, 10.0, 30.0, 100.0, 1000.0] {
            let past = depth * e;
            let cs = [
                Corner {
                    apex: [0.0; 3],
                    rays: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                },
                Corner {
                    apex: [0.0; 3],
                    rays: vec![[past, 1.0, 0.25], [-1.0, 0.0, 0.0], [past, 0.25, 1.0]],
                },
            ];
            let mut cs = cs;
            if first {
                for k in &mut cs {
                    let by = if k.rays[0][0] == 1.0 { 1 } else { 2 };
                    k.rays.rotate_left(by);
                }
            }
            let c = cone::<f64>(&cs, None, 0.0);
            let mut r = R(0x1234_5678_9abc);
            let (mut n, mut wrong, mut dis, mut unread) = (0, 0, 0, 0);
            let mut ex = String::new();
            while n < 150 {
                let q = [r.s(), r.s(), r.s()];
                let reads: Vec<(bool, f64)> = cs.iter().map(|k| tri(&k.rays, q)).collect();
                if reads.iter().any(|x| x.1 < 0.03) {
                    continue;
                }
                n += 1;
                let truth = if reads.iter().any(|x| x.0) {
                    Material::In
                } else {
                    Material::Out
                };
                let at = super::point_ray(Point3::origin(), pt::<f64>(unit(q).map(|x| x * reach)));
                let got = c.material_tied(at, &[], band()).ok();
                let later = c.by_each_reference(at, &[], band());
                match got {
                    None => unread += 1,
                    Some(g) => {
                        if g != truth {
                            wrong += 1;
                            if ex.is_empty() {
                                ex = format!("{:?} {g:?}", unit(q));
                            }
                        }
                        if later.iter().any(|&l| l != g) {
                            dis += 1;
                        }
                    }
                }
            }
            println!(
                "REACH shared face first {first} depth {depth} eps, probe {reach}: of {n} wrong {wrong}, disagree {dis}, unread {unread} {ex}"
            );
        }
    }
}

/// The long probe of an overlap the band concedes, over a box: does a leaf
/// certify over members of two classes?
#[test]
fn probe_long_boxes() {
    let e = band().zero();
    let seed: u64 = std::env::var("REVIEW_SEED").map_or(1, |v| v.parse().unwrap());
    let mut r = R(0x51ab_cdef_1234 ^ (seed << 40));
    let (mut before, mut newly) = (0, 0);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(45);
    let (mut n, mut cert, mut dis, mut turned, mut wrongcert, mut shown) = (0, 0, 0, 0, 0, 0);
    while std::time::Instant::now() < until {
        let past = r.of(&[0.1, 0.3, 0.5, 0.95]) * e;
        let lean = 0.6 * r.s();
        let cs = [
            Corner {
                apex: [0.0; 3],
                rays: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            },
            Corner {
                apex: [0.0; 3],
                rays: vec![[past, 1.0, 0.25], [-1.0, lean, 0.0], [past, 0.25, 1.0]],
            },
        ];
        let mv = if r.n(2) == 0 {
            Some((1, 1, [0.3 * r.s(), r.s(), r.s()]))
        } else {
            Some((0, 0, [0.0, r.s(), r.s()]))
        };
        let (rot, swap) = ([r.n(3) as usize, r.n(3) as usize], r.n(2) == 0);
        let (mut cs, mut mv) = (cs, mv);
        for i in 0..2 {
            cs[i].rays.rotate_left(rot[i]);
        }
        if let Some((i, j, _)) = &mut mv {
            *j = (*j + 3 - rot[*i]) % 3;
            if swap {
                *i = 1 - *i;
            }
        }
        if swap {
            cs.swap(0, 1);
        }
        let half = r.of(&[1e-3, 0.02, 0.1, 0.2, 0.3]);
        let len = r.of(&[10.0, 30.0, 100.0, 1000.0]);
        let q = [r.s(), r.s(), r.s()];
        if cs.iter().any(|k| tri(&k.rays, q).1 < 0.01) {
            continue;
        }
        let q = unit(q).map(|x| x * len);
        n += 1;
        let at = |t: f64| {
            let c = cone::<f64>(&cs, mv, t);
            let d = super::point_ray(Point3::origin(), pt::<f64>(q));
            (
                c.side_tied(d, &[], band()).ok(),
                c.by_each_reference(d, &[], band()),
            )
        };
        let (b, bl) = over(half, |t| {
            let c = cone(&cs, mv, t);
            logged(|| {
                c.side_tied(super::point_ray(Point3::origin(), pt(q)), &[], band())
                    .ok()
            })
        });
        let steps = |log: Recorded| {
            log.verdicts
                .iter()
                .map(|v| (v.predicate, v.sign))
                .collect::<Vec<_>>()
        };
        let sb = over(half, |t| {
            let c = cone(&cs, mv, t);
            let (g, l) = logged(|| {
                c.reads_given(
                    super::point_ray(Point3::origin(), pt(q)),
                    &[],
                    ConeReading::ByApexes(band()),
                )
                .ok()
            });
            (g.is_some() && l.escalations.is_empty(), steps(l))
        });
        let sw = {
            let c = cone::<f64>(&cs, mv, 0.0);
            steps(
                logged(|| {
                    c.reads_given(
                        super::point_ray(Point3::origin(), pt(q)),
                        &[],
                        ConeReading::ByApexes(band()),
                    )
                    .ok()
                })
                .1,
            )
        };
        let mut ts = vec![0.0, half, -half];
        for _ in 0..7 {
            ts.push(half * r.s());
        }
        let mem: Vec<_> = ts.iter().map(|&t| at(t)).collect();
        if mem
            .iter()
            .any(|m| m.1.iter().any(|x| Some(x.side()) != m.0))
        {
            dis += 1;
        }
        if b.is_some() && bl.escalations.is_empty() && b == mem[0].0 {
            cert += 1;
            let was = sb.0 && sb.1 == sw;
            if was {
                before += 1;
            }
            let truth = |t: f64| {
                let mut k = cs.clone();
                let (i, j, d) = mv.unwrap();
                for x in 0..3 {
                    k[i].rays[j][x] += t * d[x];
                }
                k.iter().any(|c| tri(&c.rays, q).0)
            };
            if ts
                .iter()
                .zip(&mem)
                .any(|(&t, m)| m.0.is_none_or(|s| (s == Sign::Negative) != truth(t)))
            {
                wrongcert += 1;
                if !was {
                    newly += 1;
                }
            }
            if mem.iter().any(|m| m.0 != b) {
                turned += 1;
                if shown < 6 {
                    shown += 1;
                    println!(
                        "TURNED past {past:e} half {half} mv {mv:?} q {q:?} {cs:?} box {b:?} members {:?}",
                        ts.iter()
                            .zip(&mem)
                            .map(|(t, m)| (*t, m.0, truth(*t)))
                            .collect::<Vec<_>>()
                    );
                }
            }
        }
    }
    println!(
        "LONG n {n} certified {cert} disagree {dis} turned {turned} certified over a wrong class {wrongcert}, of the certified before the change {before}, newly certified over a wrong class {newly}"
    );
}

/// **A certified leaf over members of two classes.** The corners of
/// [`probe_overlap_by_reach`], less than eps past one plane, a long probe. The
/// first reference is the shared face, and one ray of the first corner stands
/// at the witness where that reference's arc crosses its face: the witness
/// passes the reference over, the box loses it on no margin, and the members
/// either side read by it.
#[test]
fn probe_a_leaf_over_two_classes() {
    let e = band().zero();
    let seed: u64 = std::env::var("REVIEW_SEED").map_or(1, |v| v.parse().unwrap());
    let mut r = R(0x5eed_1234_77 ^ (seed << 40));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(50);
    let mut whys = std::collections::BTreeMap::<String, usize>::new();
    let mut parted = 0;
    let (mut n, mut split, mut cert, mut found, mut was, mut valid) = (0, 0, 0, 0, 0, 0);
    while std::time::Instant::now() < until {
        let past = r.of(&[0.0, 0.1, 0.3, 0.95]) * e;
        let len = r.of(&[10.0, 30.0, 100.0, 1000.0]);
        let q = [0.1 + r.u(), r.s(), -0.1 - r.u()];
        let q = unit(q).map(|x| x * len);
        // the shared face's centroid, carried to the probe's distance
        let w = unit([past, 0.625, 0.625]).map(|x| x * len);
        let s = q[2] / (q[2] - w[2]);
        let at = unit([q[0] + s * (w[0] - q[0]), q[1] + s * (w[1] - q[1]), 0.0]);
        if at[0] < 0.1 {
            continue;
        }
        let cs = [
            Corner {
                apex: [0.0; 3],
                rays: vec![[past, 0.25, 1.0], [past, 1.0, 0.25], [-1.0, 0.0, 0.0]],
            },
            Corner {
                apex: [0.0; 3],
                rays: vec![at, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            },
        ];
        if cs.iter().any(|k| tri(&k.rays, q).1 < 0.01) {
            continue;
        }
        // in the face's plane, so that its normal is one and its enclosure not
        let turn = r.of(&[-1.0, 1.0]);
        let mv = Some((
            1,
            0,
            if r.n(2) == 0 {
                [-turn * at[1], turn * at[0], 0.0]
            } else {
                [r.s(), r.s(), 0.0]
            },
        ));
        let half = r.of(&[0.1, 0.2, 0.3, 0.4, 0.5, 0.6]);
        n += 1;
        let read = |t: f64| {
            let c = cone::<f64>(&cs, mv, t);
            let d = super::point_ray(Point3::origin(), pt::<f64>(q));
            let ((s, l), (_, steps)) = (
                logged(|| c.side_tied(d, &[], band()).ok()),
                logged(|| c.reads_given(d, &[], ConeReading::ByApexes(band())).ok()),
            );
            (s, l, steps)
        };
        let v = |l: &Recorded| {
            l.verdicts
                .iter()
                .map(|v| (v.predicate, v.sign))
                .collect::<Vec<_>>()
        };
        let (b, bl, bs) = over(half, |t| {
            let c = cone(&cs, mv, t);
            let d = super::point_ray(Point3::origin(), pt(q));
            let (s, l) = logged(|| c.side_tied(d, &[], band()).ok());
            (
                s,
                l,
                logged(|| c.reads_given(d, &[], ConeReading::ByApexes(band())).ok()).1,
            )
        });
        let (w0, wl, ws) = read(0.0);
        if !bl.escalations.is_empty() {
            split += 1;
            *whys
                .entry(format!(
                    "{:?} {:?} read {}",
                    bl.escalations[0].source.predicate,
                    bs.escalations.first().map(|e| e.source.predicate),
                    b.is_some()
                ))
                .or_insert(0) += 1;
            continue;
        }
        if b.is_none() || v(&bl) != v(&wl) {
            parted += 1;
        }
        if b.is_none() || v(&bl) != v(&wl) {
            continue;
        }
        cert += 1;
        let mem: Vec<_> = [-1.0, -0.6, -0.2, -0.01, 0.01, 0.2, 0.6, 1.0]
            .iter()
            .map(|f| (f * half, read(f * half).0))
            .collect();
        if mem.iter().any(|m| m.1 != w0) {
            found += 1;
            if past < e {
                valid += 1;
            }
            if bs.escalations.is_empty() && v(&bs) == v(&ws) {
                was += 1;
            }
            if found <= 3 {
                println!(
                    "TWO CLASSES past {past:e} half {half} q {q:?} mv {mv:?} {cs:?} witness {w0:?} leaf {b:?} members {mem:?} witness escalations {}",
                    wl.escalations.len()
                );
            }
        }
    }
    println!(
        "TWOCLASS n {n} split {split} {whys:?} parted {parted} certified {cert} over two classes {found} (overlap under eps {valid}), certified before the change {was}"
    );
}

/// **Boxes whose edge stands where the `f64` answer turns**, over corners that
/// share less than ε at their rays' reach, probes 10 to 1000 long. A member
/// that refuses counts against a box that answers.
#[test]
fn probe_boxes_at_a_turn() {
    let e = band().zero();
    let seed: u64 = std::env::var("REVIEW_SEED").map_or(1, |v| v.parse().unwrap());
    let secs: u64 = std::env::var("REVIEW_SECS").map_or(50, |v| v.parse().unwrap());
    let mut r = R(0x7a11_1234_77 ^ (seed << 40));
    for _ in 0..9 {
        r.n(2);
    }
    let until = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    let (mut poses, mut turns, mut boxes, mut answers, mut cert) = (0, 0, 0, 0, 0);
    let mut before = 0;
    let (mut bad_class, mut bad_none, mut shown, mut disagree) = (0, 0, 0, 0);
    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
    while std::time::Instant::now() < until {
        let past = r.of(&[0.0, 0.1, 0.3, 0.6, 0.95]) * e;
        let len = r.of(&[10.0, 30.0, 100.0, 300.0, 1000.0]);
        let lean = 0.6 * r.s();
        let mut cs = [
            Corner {
                apex: [0.0; 3],
                rays: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            },
            Corner {
                apex: [0.0; 3],
                rays: vec![[past, 1.0, 0.25], [-1.0, lean, 0.0], [past, 0.25, 1.0]],
            },
        ];
        // The first corner's one ray turned in the plane it shares no face of.
        let a = r.s();
        cs[0].rays[0] = [1.0, r.of(&[0.0, a]), 0.0];
        let mut mv = match r.n(3) {
            0 => (1usize, 1usize, [0.3 * r.s(), r.s(), r.s()]),
            1 => (0, 0, [r.s(), r.s(), 0.0]),
            _ => (0, 0, [0.0, r.s(), r.s()]),
        };
        let swap = r.n(2) == 0;
        for i in 0..2 {
            let by = r.n(3) as usize;
            cs[i].rays.rotate_left(by);
            if mv.0 == i {
                mv.1 = (mv.1 + 3 - by) % 3;
            }
        }
        if swap {
            cs.swap(0, 1);
            mv.0 = 1 - mv.0;
        }
        let mut q = [r.s(), r.s(), r.s()];
        // Half the probes lie in a plane the moved ray bounds, where it
        // stands somewhere in the sweep: beside it the answer turns.
        if r.n(2) == 0 {
            let t0 = 0.5 * r.s();
            let k = &cs[mv.0].rays;
            let m = [0, 1, 2].map(|x| k[mv.1][x] + t0 * mv.2[x]);
            let o = k[(mv.1 + 1 + r.n(2) as usize) % 3];
            let (u, v) = (r.s(), r.s());
            q = [0, 1, 2].map(|x| u * m[x] + v * o[x]);
        }
        if dot(q, q) < 0.05 {
            continue;
        }
        let q = unit(q).map(|x| x * len);
        poses += 1;
        let member = |t: f64| {
            let c = cone::<f64>(&cs, Some(mv), t);
            let d = super::point_ray(Point3::origin(), pt::<f64>(q));
            c.material_tied(d, &[], band()).ok()
        };
        // which reference answered as well: a turn of that is a turn too
        let by = |t: f64| {
            let c = cone::<f64>(&cs, Some(mv), t);
            let d = super::point_ray(Point3::origin(), pt::<f64>(q));
            let each = c.by_each_reference(d, &[], band());
            let (m, l) = logged(|| c.material_tied(d, &[], band()).ok());
            (
                m,
                l.escalations.len(),
                each.len(),
                each.windows(2).any(|w| w[0] != w[1]),
            )
        };
        let grid: Vec<f64> = (0..=12)
            .map(|i| -0.6 + 0.1 * i as f64 + 0.01 * r.s())
            .collect();
        let at: Vec<_> = grid.iter().map(|&t| by(t)).collect();
        disagree += usize::from(at.iter().any(|a| a.3));
        for i in 1..grid.len() {
            if at[i] == at[i - 1] {
                continue;
            }
            let (mut lo, mut hi) = (grid[i - 1], grid[i]);
            let (a, _) = (at[i - 1], at[i]);
            for _ in 0..70 {
                let m = 0.5 * (lo + hi);
                if m <= lo || m >= hi {
                    break;
                }
                if by(m) == a { lo = m } else { hi = m }
            }
            turns += 1;
            for (turn, dir) in [(lo, -1.0), (hi, 1.0), (lo, 1.0), (hi, -1.0)] {
                let wide = r.of(&[1e-9, 1e-7, 1e-4, 1e-3, 0.02, 0.1, 0.3]);
                let off = r.of(&[0.0, 0.0, 1e-10, 1e-8, 1e-3]) * r.s();
                let (mid, half) = (turn + off + dir * 0.5 * wide, 0.5 * wide);
                boxes += 1;
                let (b, bl) = over(half, |t| {
                    let c = cone(
                        &cs,
                        Some(mv),
                        t + geom_core::test_support::fixture::<Sym<Interval>>(mid),
                    );
                    logged(|| {
                        c.material_tied(super::point_ray(Point3::origin(), pt(q)), &[], band())
                            .ok()
                    })
                });
                if b.is_none() || !bl.escalations.is_empty() {
                    continue;
                }
                answers += 1;
                let wit = member(mid);
                if wit == b {
                    cert += 1;
                }
                let steps = |l: Recorded| {
                    l.verdicts
                        .iter()
                        .map(|v| (v.predicate, v.sign))
                        .collect::<Vec<_>>()
                };
                let sb = over(half, |t| {
                    let c = cone(
                        &cs,
                        Some(mv),
                        t + geom_core::test_support::fixture::<Sym<Interval>>(mid),
                    );
                    let (g, l) = logged(|| {
                        c.reads_given(
                            super::point_ray(Point3::origin(), pt(q)),
                            &[],
                            ConeReading::ByApexes(band()),
                        )
                        .ok()
                    });
                    (g.is_some() && l.escalations.is_empty(), steps(l))
                });
                let sw = {
                    let c = cone::<f64>(&cs, Some(mv), mid);
                    steps(
                        logged(|| {
                            c.reads_given(
                                super::point_ray(Point3::origin(), pt::<f64>(q)),
                                &[],
                                ConeReading::ByApexes(band()),
                            )
                            .ok()
                        })
                        .1,
                    )
                };
                let was = sb.0 && sb.1 == sw;
                before += usize::from(was);
                let mut ts = vec![mid, mid - half, mid + half];
                for t in [lo, hi] {
                    if (t - mid).abs() <= half {
                        ts.push(t);
                    }
                }
                for _ in 0..6 {
                    ts.push(mid + half * r.s());
                }
                for _ in 0..3 {
                    ts.push(mid - dir * half * (1.0 - 1e-3 * r.u()));
                }
                let mem: Vec<_> = ts.iter().map(|&t| (t, member(t))).collect();
                let none = mem.iter().any(|m| m.1.is_none());
                let class = mem.iter().any(|m| m.1.is_some() && m.1 != b);
                bad_none += usize::from(none);
                bad_class += usize::from(class);
                if none || class {
                    // Unread members further than rounding from the box's end.
                    let deep = mem
                        .iter()
                        .any(|&(t, m)| m.is_none() && half - (t - mid).abs() > 1e-15);
                    *kinds
                        .entry(format!(
                            "wit {} none {none} deep {deep} class {class} steps certified {was}",
                            wit == b
                        ))
                        .or_default() += 1;
                    if shown < 6 {
                        shown += 1;
                        println!(
                            "BAD past {past:e} mid {mid} half {half} mv {mv:?} q {q:?} {cs:?} box {b:?} {mem:?}"
                        );
                    }
                }
            }
        }
    }
    println!(
        "TURNS poses {poses} (references disagree {disagree}) turns {turns} boxes {boxes} answered {answers} as the witness {cert}, step by step {before}: a member of another class {bad_class}, a member unread {bad_none} {kinds:?}"
    );
}

/// Poses whose leaf reads by other steps than its witness.
#[test]
fn probe_steps_differ() {
    let seed: u64 = std::env::var("REVIEW_SEED").map_or(1, |v| v.parse().unwrap());
    let secs: u64 = std::env::var("REVIEW_SECS").map_or(60, |v| v.parse().unwrap());
    let mut r = R(0x3c11_1234_77 ^ (seed << 40));
    for _ in 0..9 {
        r.n(2);
    }
    let until = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    let mut n = 0;
    let mut found = std::collections::BTreeMap::<String, (usize, String)>::new();
    while std::time::Instant::now() < until {
        let g = [-2.0, -1.0, -0.5, 0.0, 0.25, 0.5, 1.0, 1.5, 2.0];
        let two = r.n(2) == 0;
        let mut p = || [r.of(&g), r.of(&g), r.of(&g)];
        let mut cs = vec![Corner {
            apex: [0.0; 3],
            rays: vec![p(), p(), p()],
        }];
        if two {
            cs.push(Corner {
                apex: [0.0; 3],
                rays: vec![p(), p(), p()],
            });
        }
        let (q, d) = (p(), p());
        if cs
            .iter()
            .any(|k| dot(k.rays[0], cross(k.rays[1], k.rays[2])) < 0.4)
            || dot(q, q) == 0.0
        {
            continue;
        }
        if cs.iter().any(|k| tri(&k.rays, q).1 < 0.02) {
            continue;
        }
        let all = r.n(3) == 0;
        let half = r.of(&[0.05, 0.1, 0.2, 0.3]);
        n += 1;
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fn build<T: Decide>(cs: &[Corner], all: bool, d: P, t: T) -> Cone<T, Dir<T>> {
                if all {
                    // the vertex moves along d, the rays' far ends stand
                    let c = geom_core::test_support::fixture::<T>;
                    let o = Point3::origin();
                    let p = o + (pt::<T>(d) - o) * t;
                    let _ = c;
                    let mut fans = Vec::new();
                    for k in cs {
                        for j in 0..3 {
                            let (a, b) = (pt::<T>(k.rays[j]), pt::<T>(k.rays[(j + 1) % 3]));
                            fans.push(Fan {
                                outward: (b - p).cross(a - p).normalize(),
                                apex: p,
                                rays: vec![super::point_ray(p, b), super::point_ray(p, a)],
                            });
                        }
                    }
                    Cone::gathered(p, fans, Vec::<Vec3<T>>::new()).expect("faces")
                } else {
                    cone::<T>(cs, Some((0, 0, d)), t)
                }
            }
            fn steps<T: Decide>(
                cs: &[Corner],
                all: bool,
                d: P,
                t: T,
                q: P,
            ) -> (
                Option<Material>,
                usize,
                Vec<(geom_core::Predicate, Sign)>,
                Vec<Material>,
            ) {
                let c = build(cs, all, d, t);
                let from = if all {
                    Point3::origin() + (pt::<T>(d) - Point3::origin()) * t
                } else {
                    Point3::origin()
                };
                let at = super::point_ray(from, pt::<T>(q));
                let (m, l) = logged(|| c.reads_given(at, &[], ConeReading::ByApexes(band())).ok());
                (
                    m,
                    l.escalations.len(),
                    l.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
                    c.by_each_reference(at, &[], band()),
                )
            }
            (
                steps::<f64>(&cs, all, d, 0.0, q),
                over(half, |t| steps(&cs, all, d, t, q)),
            )
        }));
        let Ok((w, b)) = got else { continue };
        let split = w.3.windows(2).any(|x| x[0] != x[1]);
        if b.0.is_none() || w.0.is_none() || w.1 + b.1 > 0 || w.2 == b.2 {
            continue;
        }
        let k = format!(
            "two {two} all {all} disagree {split} same answer {} {:?}",
            w.0 == b.0,
            w.0
        );
        let e = found.entry(k).or_insert((
            0,
            format!(
                "half {half} d {d:?} q {q:?} {cs:?}\n   {:?}\n   {:?}",
                w.2, b.2
            ),
        ));
        e.0 += 1;
    }
    println!("STEPS of {n}");
    for (k, v) in found {
        println!("{k}: {} {}", v.0, v.1);
    }
}
