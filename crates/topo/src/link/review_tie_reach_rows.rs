//! Review probes of PR 10991 at the cone.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use super::{Cone, Dir, Fan, Material};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, Tol, Vec3};

type P = [f64; 3];

fn pt<T: Decide>([x, y, z]: P) -> Point3<T> {
    let c = geom_core::test_support::fixture::<T>;
    Point3::new(c(x), c(y), c(z))
}
fn band() -> Band {
    Band::linear(Tol::witness()).expect("band")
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

/// Corners at the origin, `mv` added at `t` to one ray of one; the sectors
/// taken from `first` on.
fn cone<T: Decide>(
    cs: &[Vec<P>],
    mv: Option<(usize, usize, P)>,
    t: T,
    first: usize,
) -> Cone<T, Dir<T>> {
    let o = Point3::<T>::origin();
    let mut fans = Vec::new();
    for (i, k) in cs.iter().enumerate() {
        let rays: Vec<Point3<T>> = k
            .iter()
            .enumerate()
            .map(|(j, &r)| {
                let far = pt::<T>(r);
                match mv {
                    Some((a, b, d)) if (a, b) == (i, j) => {
                        far + (pt::<T>(d) - Point3::origin()) * t
                    }
                    _ => far,
                }
            })
            .collect();
        for j in 0..rays.len() {
            let (a, b) = (rays[j], rays[(j + 1) % rays.len()]);
            fans.push(Fan {
                outward: (b - o).cross(a - o).normalize(),
                apex: o,
                rays: vec![super::point_ray(o, b), super::point_ray(o, a)],
            });
        }
    }
    let n = fans.len();
    fans.rotate_left(first % n);
    Cone::gathered(o, fans, Vec::<Vec3<T>>::new()).expect("faces")
}

/// Inside a convex trihedral, and the least sine off its planes.
fn tri(rays: &[P], q: P) -> (bool, f64) {
    let q = unit(q);
    let turn = dot(rays[0], cross(rays[1], rays[2])).signum();
    let (mut inside, mut m) = (true, f64::MAX);
    for j in 0..3 {
        let s = turn * dot(q, unit(cross(rays[j], rays[(j + 1) % 3])));
        inside &= s > 0.0;
        m = m.min(s.abs());
    }
    (inside, m)
}

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn s(&mut self) -> f64 {
        2.0 * self.u() - 1.0
    }
    fn of<T: Copy>(&mut self, a: &[T]) -> T {
        a[(self.u() * a.len() as f64) as usize]
    }
}

fn logged<X>(read: impl FnOnce() -> X) -> (X, Recorded) {
    let b = Bracket::open();
    let r = read();
    (r, b.finish())
}

fn ask<T: Decide>(
    cs: &[Vec<P>],
    mv: Option<(usize, usize, P)>,
    t: T,
    first: usize,
    q: P,
) -> (Option<Material>, Recorded) {
    let c = cone::<T>(cs, mv, t, first);
    let at = super::point_ray(Point3::origin(), pt::<T>(q));
    logged(|| c.reads_tied(at, &[], band()).ok())
}

/// Two corners either side of a contact triangle whose angle at the corner is
/// `open` degrees and whose sides there are 1 long, the second past the first
/// by `depth` ε along that triangle's far side: within ε over all of it.
fn obtuse(open: f64, depth: f64) -> [Vec<P>; 2] {
    let past = depth * band().zero();
    let (s, c) = (open.to_radians() / 2.0).sin_cos();
    [
        vec![[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, c, s]],
        vec![[past, c, -s], [-1.0, 0.0, 0.0], [past, c, s]],
    ]
}

#[test]
fn probe_open_corner() {
    println!(
        "open lean reach: [n, wrong, unread, right but an escalation left, flush wrong+unread]"
    );
    for open in [60.0, 90.0, 120.0, 150.0, 165.0, 172.0, 176.0] {
        for depth in [0.3, 0.9, -0.9] {
            for reach in [0.05, 1.0, 30.0] {
                let mut r = R(0x1234_5678_9abc);
                let (cs, flush) = (obtuse(open, depth), obtuse(open, 0.0));
                let mut row = [0usize; 5];
                let mut ex = String::new();
                while row[0] < 300 {
                    let q = unit([r.s(), r.s(), r.s()]);
                    let at = [tri(&cs[0], q), tri(&cs[1], q)];
                    if at.iter().any(|a| a.1 < 0.01) {
                        continue;
                    }
                    let want = if at.iter().any(|a| a.0) {
                        Material::In
                    } else {
                        Material::Out
                    };
                    let first = row[0] % 6;
                    row[0] += 1;
                    let (got, log) = ask::<f64>(&cs, None, 0.0, first, q.map(|x| x * reach));
                    match got {
                        None => row[2] += 1,
                        Some(m) if m != want => {
                            row[1] += 1;
                            if ex.is_empty() {
                                ex = format!("{q:?} first {first} {m:?}");
                            }
                        }
                        Some(_) if !log.escalations.is_empty() => row[3] += 1,
                        _ => {}
                    }
                    if ask::<f64>(&flush, None, 0.0, first, q.map(|x| x * reach)).0 != Some(want) {
                        row[4] += 1;
                    }
                }
                println!("OPEN {open:>4} {depth:>4} {reach:>5}: {row:?} {ex}");
            }
        }
    }
}

/// One thin corner, valid at every length: its ridge `ridge` long, the other
/// two edges 1 long, `thick` ε apart at their ends. Read far outside it.
#[test]
fn probe_short_ridge() {
    let e = band().zero();
    println!("ridge thick reach: [n, wrong, unread, escalation left]");
    for ridge in [1.0, 0.1, 1e-2, 1e-3] {
        for thick in [15.0, 100.0, 1000.0, 1e5] {
            for reach in [0.1, 1.0, 100.0] {
                let t = thick * e;
                let cs = [vec![
                    [0.0, 0.0, ridge],
                    [1.0, -0.5 * t, 0.0],
                    [1.0, 0.5 * t, 0.0],
                ]];
                let mut r = R(0x1234_5678_9abc);
                let mut row = [0usize; 4];
                while row[0] < 300 {
                    let q = unit([r.s(), r.s(), r.s()]);
                    if tri(&cs[0], q).1 < 0.01 {
                        continue;
                    }
                    let first = row[0] % 3;
                    row[0] += 1;
                    let (got, log) = ask::<f64>(&cs, None, 0.0, first, q.map(|x| x * reach));
                    match got {
                        None => row[2] += 1,
                        Some(m) if m != Material::Out => row[1] += 1,
                        Some(_) if !log.escalations.is_empty() => row[3] += 1,
                        _ => {}
                    }
                }
                println!("RIDGE {ridge:>6} {thick:>7} {reach:>5}: {row:?}");
            }
        }
    }
}

/// Two unlike corners about a thin real gap or a thin shared wedge of `gap` ε
/// at their long reach, one bound of one sheet short: answers against the
/// truth.
#[test]
fn probe_unlike_reaches() {
    let e = band().zero();
    println!("short gap reach: [n, wrong, unread, escalation left]");
    for short in [1.0, 0.1, 1e-3] {
        for gap in [-9.0, -3.0, -1.5, 0.5, 1.5, 3.0, 9.0, 11.0, 50.0, 1e3, 1e5] {
            for reach in [1.0, 30.0, 1000.0] {
                let g = -gap * e;
                let cs = [
                    vec![[1.0, 0.0, 0.0], [0.0, short, 0.0], [0.0, 0.0, 1.0]],
                    vec![[g, 1.0, 0.25], [-1.0, 0.0, 0.0], [g, 0.25, 1.0]],
                ];
                let mut r = R(0x1234_5678_9abc);
                let mut row = [0usize; 4];
                let mut ex = String::new();
                while row[0] < 300 {
                    let q = unit([r.s(), r.s(), r.s()]);
                    let at = [tri(&cs[0], q), tri(&cs[1], q)];
                    if at.iter().any(|a| a.1 < 0.01) {
                        continue;
                    }
                    let want = if at.iter().any(|a| a.0) {
                        Material::In
                    } else {
                        Material::Out
                    };
                    let first = row[0] % 6;
                    row[0] += 1;
                    let (got, log) = ask::<f64>(&cs, None, 0.0, first, q.map(|x| x * reach));
                    match got {
                        None => row[2] += 1,
                        Some(m) if m != want => {
                            row[1] += 1;
                            if ex.is_empty() {
                                ex = format!("{q:?} first {first} {m:?}");
                            }
                        }
                        Some(_) if !log.escalations.is_empty() => row[3] += 1,
                        _ => {}
                    }
                }
                println!("UNLIKE {short:>6} {gap:>7} {reach:>5}: {row:?} {ex}");
            }
        }
    }
}

fn over<X>(half: f64, read: impl FnOnce(Sym<Interval>) -> X) -> X {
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

/// Boxes against their members: a ray moves in its plane or out of it, by
/// ends bisected to where the `f64` answer or its record turns.
fn bad_at(
    w: &[String],
    mem: &[(f64, (Option<Material>, Vec<String>, usize))],
) -> Option<(usize, Vec<String>, Vec<String>)> {
    let m = mem.iter().find(|m| m.1.1 != w)?;
    let k = w
        .iter()
        .zip(&m.1.1)
        .position(|(a, b)| a != b)
        .unwrap_or(w.len().min(m.1.1.len()));
    let cut = |v: &[String]| v[k.saturating_sub(3)..(k + 3).min(v.len())].to_vec();
    Some((k, cut(w), cut(&m.1.1)))
}

#[test]
fn probe_boxes() {
    let e = band().zero();
    let seed: u64 = std::env::var("REVIEW_SEED").map_or(1, |v| v.parse().unwrap());
    let secs: u64 = std::env::var("REVIEW_SECS").map_or(60, |v| v.parse().unwrap());
    let mut r = R(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(seed) | 1);
    for _ in 0..20 {
        r.u();
    }
    let until = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    let mut tally = std::collections::BTreeMap::<&str, [usize; 7]>::new();
    let mut shown = 0;
    while std::time::Instant::now() < until {
        let kind = r.of(&["past", "open", "thin", "one"]);
        let past = r.of(&[-0.95, 0.0, 0.3, 0.95]) * e;
        let short = r.of(&[1.0, 1.0, 0.1, 0.01]);
        let cs: Vec<Vec<P>> = match kind {
            "past" => vec![
                vec![[short, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                vec![
                    [past, 1.0, 0.25],
                    [-1.0, 0.6 * r.s(), 0.0],
                    [past, 0.25, 1.0],
                ],
            ],
            "open" => obtuse(r.of(&[90.0, 120.0, 150.0, 172.0]), past / e).to_vec(),
            "thin" => {
                let t = r.of(&[20.0, 200.0, 1e4]) * e;
                vec![vec![[0.0, 0.0, short], [1.0, -t, 0.0], [1.0, t, 0.0]]]
            }
            _ => vec![vec![
                [1.0, 0.3 * r.s(), 0.3 * r.s()],
                [0.0, short, 0.0],
                [0.3 * r.s(), 0.0, 1.0],
            ]],
        };
        let i = (r.u() * cs.len() as f64) as usize;
        let j = (r.u() * 3.0) as usize;
        let scale = r.of(&[1.0, 1.0, 1e-3, 1e2 * e]);
        // Along itself (its length alone), across, or in a coordinate plane.
        let d = match (r.u() * 3.0) as usize {
            0 => cs[i][j],
            1 => [r.s(), r.s(), r.s()],
            _ => [0.0, r.s(), r.s()],
        }
        .map(|x| x * scale);
        let mv = Some((i, j, d));
        let len = r.of(&[0.1, 1.0, 30.0, 1000.0]);
        let q = unit([r.s(), r.s(), r.s()]);
        if cs.iter().any(|c| tri(c, q).1 < 0.003) {
            continue;
        }
        let q = q.map(|x| x * len);
        let first = (r.u() * 6.0) as usize;
        type Said = (Option<Material>, Vec<String>, usize);
        let say = |(m, l): (Option<Material>, Recorded)| -> Said {
            (
                m.map(|m| {
                    if let Material::On(_) = m {
                        Material::Boundary
                    } else {
                        m
                    }
                }),
                l.verdicts
                    .iter()
                    .map(|v| format!("{:?}{:?}", v.predicate, v.sign))
                    .collect(),
                l.escalations.len(),
            )
        };
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let at = |t: f64| say(ask::<f64>(&cs, mv, t, first, q));
            let w = at(0.0);
            // The first place the record turns, bisected.
            let mut half = r.of(&[1e-3, 0.05, 0.3, 0.7]);
            if let Some(&far) = [half, half * 0.3, -half, -half * 0.3]
                .iter()
                .find(|&&t| at(t) != w)
            {
                let (mut lo, mut hi) = (0.0, far);
                for _ in 0..45 {
                    let m = 0.5 * (lo + hi);
                    if at(m) == w { lo = m } else { hi = m }
                }
                half = hi.abs()
                    * r.of(&[0.9, 1.0 - 1e-6, 1.0, 1.0 + 1e-9, 1.0 + 1e-6, 1.01, 1.3, 2.0]);
            }
            let b = over(half, |t| say(ask(&cs, mv, t, first, q)));
            let certified = b.2 == 0 && b.0.is_some() && b.1 == w.1 && b.0 == w.0;
            let mut ts = vec![
                half,
                -half,
                half * (1.0 - 1e-9),
                -half * (1.0 - 1e-9),
                0.5 * half,
                -0.5 * half,
            ];
            for _ in 0..6 {
                ts.push(half * r.s());
            }
            let mem: Vec<_> = ts.iter().map(|&t| (t, at(t))).collect();
            (w, b, half, certified, mem)
        }));
        let row = tally.entry(kind).or_default();
        row[0] += 1;
        let Ok((w, b, half, certified, mem)) = got else {
            row[6] += 1;
            continue;
        };
        if b.0.is_some() {
            row[1] += 1;
        }
        if !certified {
            continue;
        }
        row[2] += 1;
        let turned = mem.iter().any(|(_, m)| m.0.is_some() && m.0 != w.0);
        let lost = mem.iter().any(|(_, m)| m.0.is_none());
        let parted = mem.iter().any(|(_, m)| m.1 != w.1 || m.2 != 0);
        if turned {
            row[3] += 1;
        }
        if lost {
            row[4] += 1;
        }
        if parted {
            row[5] += 1;
        }
        if (turned || lost || parted) && shown < 6 {
            shown += 1;
            let bad = mem
                .iter()
                .find(|(_, m)| m.0 != w.0 || m.1 != w.1 || m.2 != 0);
            let at = bad_at(&w.1, &mem);
            println!(
                "BOX {kind} turned {turned} lost {lost} parts {at:?} half {half:e} first {first} mv {mv:?} q {q:?} {cs:?}\n  w {:?} {} member {:?}",
                w.0,
                w.2,
                bad.map(|(t, m)| (t, m.0, m.2))
            );
        }
    }
    println!(
        "BOXES seed {seed} kind: [poses, box answers, certified, member turned, member unread, member's record parts, panicked]"
    );
    for (k, v) in tally {
        println!("  {k}: {v:?}");
    }
}

/// **Through the public doors**: a blade, one corner of which has a short
/// ridge between two long sides `thick` ε apart at their ends, against drawn
/// pyramids that leave that corner clear of it. One line a pose.
#[test]
fn probe_blade_through_the_kernel() {
    use crate::test_support_meeting::{Pose, apex_pyramid_kept};
    use crate::{intersect, subtract, union};
    let tol = Tol::witness();
    let e = band().zero();
    let pose = Pose::rest();
    for ridge in [1.0, 0.1, 0.01] {
        for thick in [30.0, 100.0, 1000.0, 1e4] {
            let t = thick * e;
            let blade = [[0.0, 0.0, ridge], [1.0, -0.5 * t, 0.0], [1.0, 0.5 * t, 0.0]];
            let Ok(y) = std::panic::catch_unwind(|| apex_pyramid_kept(&blade, &pose, tol)) else {
                println!("BLADE {ridge} {thick} panicked");
                continue;
            };
            let y = match y {
                Ok(y) => y,
                Err(w) => {
                    println!(
                        "BLADE {ridge} {thick} not finished {}",
                        format!("{w:?}").chars().take(120).collect::<String>()
                    );
                    continue;
                }
            };
            let mut r = R(0x1234_5678_9abc);
            let mut n = 0;
            while n < 12 {
                let long = r.of(&[0.3, 1.0, 10.0]);
                // Behind the corner, or astride it.
                let back = if n % 2 == 0 { -1.0 } else { 0.0 };
                let mut ray = || unit([back + 0.8 * r.s(), r.s(), r.s()]).map(|x| x * long);
                let rays = [ray(), ray(), ray()];
                if dot(unit(rays[0]), cross(unit(rays[1]), unit(rays[2]))).abs() < 0.2 {
                    continue;
                }
                n += 1;
                let Ok(Ok(x)) = std::panic::catch_unwind(|| apex_pyramid_kept(&rays, &pose, tol))
                else {
                    println!("BLADE {ridge} {thick} {n} no tool");
                    continue;
                };
                for (op, got) in [
                    ("u", union(&x, &y, tol)),
                    ("s", subtract(&x, &y, tol)),
                    ("r", subtract(&y, &x, tol)),
                    ("i", intersect(&x, &y, tol)),
                ] {
                    let said = match got {
                        Ok(crate::BooleanResult::Body(b)) => format!(
                            "body {:?}",
                            b.naming
                                .edge_classes
                                .iter()
                                .map(|c| (c.operand, c.class))
                                .collect::<Vec<_>>()
                        ),
                        Ok(_) => "empty".into(),
                        Err(w) => format!(
                            "REFUSED {}",
                            format!("{w:?}").chars().take(200).collect::<String>()
                        ),
                    };
                    println!("BLADE {ridge} {thick} {n} {op} long {long} back {back}: {said}");
                }
            }
        }
    }
}

/// **Two corners within the band over a contact face that is an open corner
/// read as one.** The face's two sides run 1 and its far side passes 0.07 off
/// the corner, so a lean of 0.9 ε at that far side is 13 ε at 1, where the
/// reference is read.
#[test]
fn a_long_probe_reads_two_tied_sheets_of_an_open_corner_as_one() {
    let cs = obtuse(172.0, 0.9);
    let q = [
        -0.7248027454811008,
        -0.38801280584229747,
        0.5693039984449839,
    ];
    let want = if cs.iter().any(|c| tri(c, q).0) {
        Material::In
    } else {
        Material::Out
    };
    for first in 0..6 {
        for reach in [1.0, 30.0] {
            let got = ask::<f64>(&cs, None, 0.0, first, q.map(|x| x * reach)).0;
            assert_eq!(got, Some(want), "the sheets from {first}, {reach} long");
        }
    }
}

/// **A thin corner with one short edge is read by a direction well clear of
/// it.** Read on `main`, by every reference.
#[test]
fn a_thin_corner_with_a_short_edge_is_read() {
    let t = 1000.0 * band().zero();
    let cs = [vec![
        [0.0, 0.0, 0.01],
        [1.0, -0.5 * t, 0.0],
        [1.0, 0.5 * t, 0.0],
    ]];
    for first in 0..3 {
        let got = ask::<f64>(&cs, None, 0.0, first, [-1.0, 0.5, 0.5]).0;
        assert_eq!(got, Some(Material::Out), "from {first}");
    }
}
