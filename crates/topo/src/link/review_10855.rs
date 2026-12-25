//! Review probes of PR 10855: not for merging.
#![allow(clippy::expect_used, clippy::panic, clippy::print_stdout, clippy::unwrap_used, clippy::all)]

use super::{Cone, ConeReading, Dir, Fan, Material, Unread, Unsettled};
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
        || read(Sym::param_over(s, Interval::from_bounds(-half, half), -half, half)),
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
    for (first, depth) in [0.0, 0.1, 0.3, 0.95].into_iter().flat_map(|d| [(false, d), (true, d)]) {
        for reach in [0.1, 1.0, 3.0, 10.0, 30.0, 100.0, 1000.0] {
            let past = depth * e;
            let cs = [
                Corner { apex: [0.0; 3], rays: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] },
                Corner { apex: [0.0; 3], rays: vec![[past, 1.0, 0.25], [-1.0, 0.0, 0.0], [past, 0.25, 1.0]] },
            ];
            let mut cs = cs;
            if first { for k in &mut cs { let by = if k.rays[0][0] == 1.0 { 1 } else { 2 }; k.rays.rotate_left(by); } }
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
                let truth = if reads.iter().any(|x| x.0) { Material::In } else { Material::Out };
                let at = super::point_ray(Point3::origin(), pt::<f64>(unit(q).map(|x| x * reach)));
                let got = c.material_tied(at, &[], band()).ok();
                let later = c.by_later_references(at, &[], band());
                match got {
                    None => unread += 1,
                    Some(g) => {
                        if g != truth {
                            wrong += 1;
                            if ex.is_empty() { ex = format!("{:?} {g:?}", unit(q)); }
                        }
                        if later.iter().any(|&l| l != g) { dis += 1; }
                    }
                }
            }
            println!("REACH shared face first {first} depth {depth} eps, probe {reach}: of {n} wrong {wrong}, disagree {dis}, unread {unread} {ex}");
        }
    }
}

/// How often a cone of lattice corners is unread at f64 on no margin: such a
/// vertex now leaves an escalation at every width.
#[test]
fn probe_unread_on_no_margin() {
    let mut r = R(0x7777_1234_9abc);
    let (mut n, mut un, mut bare) = (0, 0, 0);
    let mut kinds = std::collections::BTreeMap::<String, (usize, String)>::new();
    while n < 60000 {
        let g = [-2.0, -1.0, 0.0, 1.0, 2.0];
        let mut p = || [r.of(&g), r.of(&g), r.of(&g)];
        let rays = vec![p(), p(), p()];
        let q = p();
        let d = dot(rays[0], cross(rays[1], rays[2]));
        if d.abs() < 0.5 || dot(q, q) == 0.0 { continue; }
        n += 1;
        let cs = [Corner { apex: [0.0; 3], rays: rays.clone() }];
        let c = cone::<f64>(&cs, None, 0.0);
        let at = super::point_ray(Point3::origin(), pt::<f64>(q));
        let (got, log) = logged(|| c.reads_given(at, &[], ConeReading::ByApexes(band())));
        if let Err(why) = got {
            un += 1;
            if log.escalations.is_empty() {
                bare += 1;
                let k = match why {
                    Unread::Side { why, .. } => format!("side {}", name(&why)),
                    Unread::Place { why, .. } => format!("place {}", name(&why)),
                    Unread::Arc { why, .. } => format!("arc {}", name(&why)),
                    Unread::NoReference => "none".into(),
                    Unread::ReferenceInBand => "ref in band".into(),
                };
                let e = kinds.entry(k).or_insert((0, format!("{rays:?} {q:?}")));
                e.0 += 1;
            }
        }
    }
    println!("UNREAD of {n}: {un}, on no margin {bare}: {kinds:#?}");
}
fn name<T>(w: &Unsettled<T>) -> &'static str {
    match w {
        Unsettled::InBand(_) => "in band",
        Unsettled::Zero(..) => "zero",
        Unsettled::Slack => "slack",
        Unsettled::Unplaced => "unplaced",
        Unsettled::Contradicted => "contradicted",
    }
}

/// Drawn cones of valid corners (one apex or two a fraction of eps apart; a
/// corner, a reflex corner, a corner in a reflex one's notch, two that touch
/// along an edge or a face), one ray moved by the box: each leaf that leaves
/// no escalation against its members, at the box's ends, its middle and
/// drawn; and every reference that reads.
#[test]
fn probe_leaves_and_members() {
    let e = band().zero();
    let seed: u64 = std::env::var("REVIEW_SEED").map_or(1, |v| v.parse().unwrap());
    let mut r = R(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(seed) | 1);
    for _ in 0..20 { r.n(2); }
    let until = std::time::Instant::now() + std::time::Duration::from_secs(45);
    let mut tally = std::collections::BTreeMap::<String, [usize; 7]>::new();
    let mut shown = 0;
    while std::time::Instant::now() < until {
        let base = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let jig = |r: &mut R, p: P, by: f64| [p[0] + by * r.s(), p[1] + by * r.s(), p[2] + by * r.s()];
        let kind = r.of(&["convex", "reflex", "notch", "edge", "face", "flat", "past"]);
        let by = r.of(&[0.0, 0.3]);
        let a: Vec<P> = base.iter().map(|&p| jig(&mut r, p, by)).collect();
        let mut rev = a.clone();
        rev.swap(1, 2);
        let z = [0.0; 3];
        let tie = r.of(&[0.0, 0.0, 0.3 * e, 0.45 * e]);
        let off = unit(jig(&mut r, z, 1.0)).map(|x| x * tie);
        let mix = |u: f64, v: f64, w: f64| {
            let mut o = [0.0; 3];
            for i in 0..3 { o[i] = u * a[0][i] + v * a[1][i] + w * a[2][i]; }
            o
        };
        let cs = match kind {
            "convex" => vec![Corner { apex: z, rays: a.clone() }],
            "reflex" => vec![Corner { apex: z, rays: rev }],
            "notch" => {
                let s = r.of(&[0.01, 0.1, 0.3]);
                let inner = vec![mix(1.0, s, s), mix(s, 1.0, s), mix(s, s, 1.0)];
                vec![Corner { apex: z, rays: rev }, Corner { apex: off, rays: inner }]
            }
            // The second beyond the edge a[2], or beyond the face a[1]-a[2].
            "edge" => vec![
                Corner { apex: z, rays: a.clone() },
                Corner { apex: off, rays: vec![mix(0.0, 0.0, 1.0), mix(-1.0, 0.0, 0.2), mix(-0.3, -1.0, 0.1)] },
            ],
            "face" => vec![
                Corner { apex: z, rays: a.clone() },
                Corner { apex: off, rays: vec![mix(0.0, 1.0, 0.25), mix(-1.0, 0.1, 0.1), mix(0.0, 0.25, 1.0)] },
            ],
            "flat" => {
                let s = r.of(&[3e-9, 1e-7, 1e-4, 1e-2]);
                vec![Corner { apex: z, rays: vec![mix(1.0, -0.5, s), mix(0.0, 1.0, s), mix(-1.0, -0.5, s)] }]
            }
            _ => {
                let s = r.of(&[-1.0, -0.5, 0.5, 0.95]) * e;
                vec![
                    Corner { apex: z, rays: a.clone() },
                    Corner { apex: z, rays: vec![mix(s, 1.0, 0.25), mix(-1.0, 0.1, 0.1), mix(s, 0.25, 1.0)] },
                ]
            }
        };
        // Only a ray no contact rests on moves.
        let mv = match kind {
            "notch" => Some((1, r.n(3) as usize, jig(&mut r, z, 1.0))),
            "edge" => Some((1, 1 + r.n(2) as usize, jig(&mut r, z, 1.0))),
            "face" | "past" => Some((1, 1, jig(&mut r, z, 1.0))),
            _ => Some((0, r.n(3) as usize, jig(&mut r, z, 1.0))),
        };
        let half = r.of(&[2e-9, 1e-7, 1e-3, 0.02, 0.05, 0.1, 0.2]) * if kind == "notch" { 0.05 } else { 1.0 };
        let half = if kind == "flat" { half * 1e-3 } else { half };
        let len = if kind == "past" { r.of(&[0.1, 1.0, 5.0]) } else { r.of(&[0.1, 1.0, 1.0, 5.0, 50.0]) };
        let q = if r.n(3) == 0 {
            let h = [-1.0, -0.5, 0.0, 0.5, 1.0];
            mix(r.of(&h), r.of(&h), r.of(&h))
        } else {
            jig(&mut r, z, 1.0)
        };
        if dot(q, q) < 1e-6 { continue; }
        let q = unit(q).map(|x| x * len);
        fn read<T: Decide>(cs: &[Corner], mv: Option<(usize, usize, P)>, t: T, q: P) -> (Option<Material>, Recorded, Vec<Material>) {
            let c = cone::<T>(cs, mv, t);
            let at = super::point_ray(Point3::origin(), pt::<T>(q));
            let (m, log) = logged(|| c.material_tied(at, &[], band()));
            let later = c.by_later_references(at, &[], band());
            (m.ok(), log, later)
        }
        // A pose whose cone does not close in a debug build is no pose.
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (w, wl, _) = read::<f64>(&cs, mv, 0.0, q);
            let (b, bl, _) = over(half, |t| read(&cs, mv, t, q));
            let certified = bl.escalations.is_empty()
                && b.is_some()
                && wl.verdicts.iter().map(|v| (v.predicate, v.sign)).eq(bl.verdicts.iter().map(|v| (v.predicate, v.sign)));
            let mut ts = vec![0.0, half, -half, half * (1.0 - 1e-9), -half * 0.5];
            for _ in 0..4 { ts.push(half * r.s()); }
            let mem: Vec<_> = ts.iter().map(|&t| (t, read::<f64>(&cs, mv, t, q))).collect();
            (w, b, bl.escalations.is_empty(), certified, mem)
        }));
        let row = tally.entry(kind.into()).or_default();
        row[0] += 1;
        let Ok((w, b, bare, certified, mem)) = got else { row[6] += 1; continue };
        if b.is_none() && bare { row[5] += 1; println!("SILENT {kind} {cs:?} {q:?}"); }
        if certified { row[1] += 1; }
        let dis = mem.iter().any(|(_, (m, _, l))| l.iter().any(|x| Some(*x) != *m));
        if dis { row[2] += 1; }
        if certified {
            let turned = mem.iter().any(|(_, (m, _, _))| m.is_some() && *m != w);
            let lost = mem.iter().any(|(_, (m, _, _))| m.is_none());
            if turned { row[3] += 1; }
            if lost { row[4] += 1; }
            if (turned || lost) && shown < 12 {
                shown += 1;
                println!("LEAF {kind} turned {turned} lost {lost} half {half:e} tie {tie:e} w {w:?} b {b:?} mem {:?} mv {mv:?} q {q:?} {cs:?}",
                    mem.iter().map(|(t, (m, l, _))| (t, m, l.escalations.len())).collect::<Vec<_>>());
            }
        }
        if dis && shown < 24 {
            shown += 1;
            println!("DISAGREE {kind} tie {tie:e} q {q:?} {cs:?} {:?}", mem[0].1.2);
        }
    }
    println!("LEAVES kind: [poses, certified, disagree, turned, member unread, silent, panicked]");
    for (k, v) in tally { println!("  {k}: {v:?}"); }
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
            Corner { apex: [0.0; 3], rays: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] },
            Corner { apex: [0.0; 3], rays: vec![[past, 1.0, 0.25], [-1.0, lean, 0.0], [past, 0.25, 1.0]] },
        ];
        let mv = if r.n(2) == 0 { Some((1, 1, [0.3 * r.s(), r.s(), r.s()])) } else { Some((0, 0, [0.0, r.s(), r.s()])) };
        let (rot, swap) = ([r.n(3) as usize, r.n(3) as usize], r.n(2) == 0);
        let (mut cs, mut mv) = (cs, mv);
        for i in 0..2 { cs[i].rays.rotate_left(rot[i]); }
        if let Some((i, j, _)) = &mut mv { *j = (*j + 3 - rot[*i]) % 3; if swap { *i = 1 - *i; } }
        if swap { cs.swap(0, 1); }
        let half = r.of(&[1e-3, 0.02, 0.1, 0.2, 0.3]);
        let len = r.of(&[10.0, 30.0, 100.0, 1000.0]);
        let q = [r.s(), r.s(), r.s()];
        if cs.iter().any(|k| tri(&k.rays, q).1 < 0.01) { continue; }
        let q = unit(q).map(|x| x * len);
        n += 1;
        let at = |t: f64| {
            let c = cone::<f64>(&cs, mv, t);
            let d = super::point_ray(Point3::origin(), pt::<f64>(q));
            (c.side_tied(d, &[], band()).ok(), c.by_later_references(d, &[], band()))
        };
        let (b, bl) = over(half, |t| {
            let c = cone(&cs, mv, t);
            logged(|| c.side_tied(super::point_ray(Point3::origin(), pt(q)), &[], band()).ok())
        });
        let steps = |log: Recorded| log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>();
        let sb = over(half, |t| { let c = cone(&cs, mv, t); let (g, l) = logged(|| c.reads_given(super::point_ray(Point3::origin(), pt(q)), &[], ConeReading::ByApexes(band())).ok()); (g.is_some() && l.escalations.is_empty(), steps(l)) });
        let sw = { let c = cone::<f64>(&cs, mv, 0.0); steps(logged(|| c.reads_given(super::point_ray(Point3::origin(), pt(q)), &[], ConeReading::ByApexes(band())).ok()).1) };
        let mut ts = vec![0.0, half, -half];
        for _ in 0..7 { ts.push(half * r.s()); }
        let mem: Vec<_> = ts.iter().map(|&t| at(t)).collect();
        if mem.iter().any(|m| m.1.iter().any(|x| Some(x.side()) != m.0)) { dis += 1; }
        if b.is_some() && bl.escalations.is_empty() && b == mem[0].0 {
            cert += 1;
            let was = sb.0 && sb.1 == sw;
            if was { before += 1; }
            let truth = |t: f64| {
                let mut k = cs.clone();
                let (i, j, d) = mv.unwrap();
                for x in 0..3 { k[i].rays[j][x] += t * d[x]; }
                k.iter().any(|c| tri(&c.rays, q).0)
            };
            if ts.iter().zip(&mem).any(|(&t, m)| m.0.is_some_and(|s| (s == Sign::Negative) != truth(t))) { wrongcert += 1; if !was { newly += 1; } }
            if mem.iter().any(|m| m.0.is_some() && m.0 != b) {
                turned += 1;
                if shown < 6 {
                    shown += 1;
                    println!("TURNED past {past:e} half {half} mv {mv:?} q {q:?} {cs:?} box {b:?} members {:?}",
                        ts.iter().zip(&mem).map(|(t, m)| (*t, m.0, truth(*t))).collect::<Vec<_>>());
                }
            }
        }
    }
    println!("LONG n {n} certified {cert} disagree {dis} turned {turned} certified over a wrong class {wrongcert}, of the certified before the change {before}, newly certified over a wrong class {newly}");
}

/// **Through the public doors**: a finished body of two blocks whose shared
/// face's side of the second leans into the first by `d` eps at its far end,
/// against a pyramid at their common corner with edges `long`. Each class the
/// Boolean names at the corner, against the blocks' own containment, and the
/// result against the flush blocks'.
#[test]
fn probe_public_door() {
    use crate::test_support_meeting::{MEET, Pose, apex_pyramid_kept, review_prisms};
    use crate::{Operand, SideCode, intersect, readback, subtract, union};
    let tol = Tol::witness();
    let e = band().zero();
    let pose = Pose::rest();
    let mut tally = std::collections::BTreeMap::<(String, String), [usize; 6]>::new();
    let mut shown = 0;
    let until = std::time::Instant::now() + std::time::Duration::from_secs(80);
    for long in [1.0, 30.0, 300.0] {
        for d in [0.0, 0.3, 0.9] {
            for rot in 0..4usize {
                for order in [false, true] {
                    if std::time::Instant::now() > until { println!("OUT OF TIME at {long} {d}"); break; }
                    let mut one = vec![(1.0, 1.0), (1.5, 1.0), (1.5, 1.5), (1.0, 1.5)];
                    let mut two = vec![(1.5, 1.0), (2.0, 1.0), (2.0, 1.5), (1.5 - d * e, 1.5)];
                    one.rotate_left(rot);
                    two.rotate_left((rot + 1) % 4);
                    let mut both = vec![(one, (0.5, 1.0)), (two, (0.5, 1.0))];
                    if order { both.reverse(); }
                    let key = (format!("{long:>5} long"), format!("{d} eps"));
                    let row = tally.entry(key.clone()).or_default();
                    row[0] += 1;
                    let y = match review_prisms(&both, &pose, tol) {
                        Ok(y) => y,
                        Err(why) => { row[1] += 1; if shown < 3 { shown += 1; println!("UNFINISHED {why:?}"); } continue }
                    };
                    let far = |p: P| unit(p).map(|x| x * long);
                    let x = match apex_pyramid_kept(&[far([0.6, -0.5, 0.3]), far([0.5, 0.45, 0.6]), far([-0.55, 0.2, 0.7])], &pose, tol) {
                        Ok(x) => x,
                        Err(why) => { row[1] += 1; if shown < 3 { shown += 1; println!("UNFINISHED tet {why:?}"); } continue }
                    };
                    for (op, r) in [("u", union(&x, &y, tol)), ("s", subtract(&x, &y, tol)), ("r", subtract(&y, &x, tol)), ("i", intersect(&x, &y, tol))] {
                        match r {
                            Ok(crate::BooleanResult::Body(r)) => {
                                row[2] += 1;
                                let pyr = if op == "r" { Operand::B } else { Operand::A };
                                let mut said = Vec::new();
                                for c in r.naming.edge_classes.iter().filter(|c| c.operand == pyr) {
                                    let Ok(p) = readback::vertex_point(&x, c.vertex) else { continue };
                                    if (p - Point3::from_array(MEET)).norm() > 1e-6 { continue; }
                                    // every edge of the pyramid leaves above the blocks' top
                                    said.push(c.class);
                                    row[3] += 1;
                                    if c.class != SideCode::Out { row[4] += 1; }
                                }
                                if said.iter().any(|&c| c != SideCode::Out) && shown < 9 { shown += 1; println!("WRONG {op} {key:?} rot {rot} order {order} {said:?}"); }
                            }
                            Ok(_) => row[2] += 1,
                            Err(why) => { row[5] += 1; if shown < 9 { shown += 1; println!("REFUSED {op} {key:?} {}", format!("{why:?}").chars().take(300).collect::<String>()); } }
                        }
                    }
                }
            }
        }
    }
    println!("PUBLIC: [scenes, unfinished, built, classes at the corner, wrong, refused]");
    for (k, v) in tally { println!("  {k:?} {v:?}"); }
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
        let past = r.of(&[0.0, 0.0, 0.3, 0.95]) * e;
        let len = r.of(&[30.0, 100.0, 1000.0]);
        let q = [0.1 + r.u(), r.s(), -0.1 - r.u()];
        let q = unit(q).map(|x| x * len);
        // the shared face's centroid, carried to the probe's distance
        let w = unit([past, 0.625, 0.625]).map(|x| x * len);
        let s = q[2] / (q[2] - w[2]);
        let at = unit([q[0] + s * (w[0] - q[0]), q[1] + s * (w[1] - q[1]), 0.0]);
        if at[0] < 0.1 { continue; }
        let cs = [
            Corner { apex: [0.0; 3], rays: vec![[past, 0.25, 1.0], [past, 1.0, 0.25], [-1.0, 0.0, 0.0]] },
            Corner { apex: [0.0; 3], rays: vec![at, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] },
        ];
        if cs.iter().any(|k| tri(&k.rays, q).1 < 0.01) { continue; }
        // in the face's plane, so that its normal is one and its enclosure not
        let turn = r.of(&[-1.0, 1.0]);
        let mv = Some((1, 0, if r.n(2) == 0 { [-turn * at[1], turn * at[0], 0.0] } else { [r.s(), r.s(), 0.0] }));
        let half = r.of(&[0.1, 0.2, 0.3, 0.4, 0.5, 0.6]);
        n += 1;
        let read = |t: f64| {
            let c = cone::<f64>(&cs, mv, t);
            let d = super::point_ray(Point3::origin(), pt::<f64>(q));
            let ((s, l), (_, steps)) = (logged(|| c.side_tied(d, &[], band()).ok()), logged(|| c.reads_given(d, &[], ConeReading::ByApexes(band())).ok()));
            (s, l, steps)
        };
        let v = |l: &Recorded| l.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>();
        let (b, bl, bs) = over(half, |t| {
            let c = cone(&cs, mv, t);
            let d = super::point_ray(Point3::origin(), pt(q));
            let (s, l) = logged(|| c.side_tied(d, &[], band()).ok());
            (s, l, logged(|| c.reads_given(d, &[], ConeReading::ByApexes(band())).ok()).1)
        });
        let (w0, wl, ws) = read(0.0);
        if !bl.escalations.is_empty() {
            split += 1;
            *whys.entry(format!("{:?} {:?} read {}", bl.escalations[0].source.predicate, bs.escalations.first().map(|e| e.source.predicate), b.is_some())).or_insert(0) += 1;
            continue;
        }
        if b.is_none() || v(&bl) != v(&wl) { parted += 1; }
        if b.is_none() || v(&bl) != v(&wl) { continue; }
        cert += 1;
        let mem: Vec<_> = [-1.0, -0.6, -0.2, -0.01, 0.01, 0.2, 0.6, 1.0].iter().map(|f| (f * half, read(f * half).0)).collect();
        if mem.iter().any(|m| m.1.is_some() && m.1 != w0) {
            found += 1;
            if past < e { valid += 1; }
            if bs.escalations.is_empty() && v(&bs) == v(&ws) { was += 1; }
            if found <= 3 {
                println!("TWO CLASSES past {past:e} half {half} q {q:?} mv {mv:?} {cs:?} witness {w0:?} leaf {b:?} members {mem:?} witness escalations {}", wl.escalations.len());
            }
        }
    }
    println!("TWOCLASS n {n} split {split} {whys:?} parted {parted} certified {cert} over two classes {found} (overlap under eps {valid}), certified before the change {was}");
}
