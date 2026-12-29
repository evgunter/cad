//! Throwaway: a reference refused ahead of the answer, boxes against members.
#![allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
use super::{Cone, Dir, Fan, Material};
use geom_core::k_stats::Bracket;
use geom_core::test_support::fixture;
use geom_core::{Band, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, Tol, Vec3};
use test_utils::fuzz::{self, Rng};

std::thread_local! {
    /// Each refused reference: whether its margin is in band throughout, `None` for no margin.
    pub(super) static REFUSED: core::cell::RefCell<Vec<Option<bool>>> = const { core::cell::RefCell::new(Vec::new()) };
}
type P = [f64; 3];
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

#[derive(Clone, Debug)]
struct Pose {
    corners: Vec<[P; 3]>,
    moved: (usize, usize, P),
    q: P,
}

fn cone<T: Decide>(pose: &Pose, t: T) -> (Cone<T, Dir<T>>, Dir<T>) {
    let c = fixture::<T>;
    let o = Point3::new(c(0.0), c(0.0), c(0.0));
    let ray = |p: Point3<T>| super::point_ray(o, p);
    let mut fans = Vec::new();
    for (i, k) in pose.corners.iter().enumerate() {
        let far: Vec<Point3<T>> = (0..3)
            .map(|j| {
                let [x, y, z] = k[j].map(c);
                let (a, b, d) = pose.moved;
                if (a, b) == (i, j) {
                    let d = d.map(c);
                    Point3::new(x + d[0] * t, y + d[1] * t, z + d[2] * t)
                } else {
                    Point3::new(x, y, z)
                }
            })
            .collect();
        for j in 0..3 {
            let (a, b) = (far[j], far[(j + 1) % 3]);
            fans.push(Fan {
                outward: (b - o).cross(a - o).normalize(),
                apex: o,
                rays: vec![ray(b), ray(a)],
            });
        }
    }
    let [x, y, z] = pose.q.map(c);
    (
        Cone::gathered(o, fans, Vec::<Vec3<T>>::new()).unwrap(),
        ray(Point3::new(x, y, z)),
    )
}

struct Got {
    answer: Option<Material>,
    refused: Vec<Option<bool>>,
    open: usize,
}
fn read<T: Decide>(pose: &Pose, t: T) -> Got {
    let (cone, q) = cone(pose, t);
    REFUSED.with(|r| r.borrow_mut().clear());
    let bracket = Bracket::open();
    let answer = cone.reads_tied(q, &[], band()).ok();
    let open = bracket.finish().escalations.len();
    Got {
        answer,
        refused: REFUSED.with(|r| r.borrow().clone()),
        open,
    }
}

fn unit(rng: &mut Rng) -> P {
    loop {
        let v = [
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        ];
        let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if n > 0.1 && n < 1.0 {
            return v.map(|x| x / n);
        }
    }
}
fn scaled(v: P, l: f64) -> P {
    v.map(|x| x * l)
}
fn turn(c: [P; 3]) -> f64 {
    let [a, b, d] = c;
    a[0] * (b[1] * d[2] - b[2] * d[1]) - a[1] * (b[0] * d[2] - b[2] * d[0])
        + a[2] * (b[0] * d[1] - b[1] * d[0])
}
/// `hole`: the complement's turn.
fn wound(c: [P; 3], hole: bool) -> [P; 3] {
    if (turn(c) > 0.0) != hole {
        c
    } else {
        [c[1], c[0], c[2]]
    }
}

/// 0 one corner with a face a few zeros thick; 1 two corners apart or sharing under a zero;
/// 2 two corners sharing any depth (two solids of a ⊔).
fn pose(rng: &mut Rng, family: usize) -> Pose {
    let eps = band().zero();
    let len = |rng: &mut Rng| [0.05, 0.3, 1.0, 1.0, 3.0][rng.below(5)];
    let thin = |rng: &mut Rng| {
        eps * [0.3, 0.9, 1.5, 3.0, 6.0, 12.0, 20.0, 40.0][rng.below(8)] * rng.range(0.7, 1.4)
    };
    let mut corners = Vec::new();
    match family {
        0 => {
            let (a, b) = (unit(rng), unit(rng));
            let (la, lb) = (len(rng), len(rng));
            let (u, v) = (rng.range(0.1, 1.2), rng.range(0.1, 1.2));
            let up = unit(rng);
            let h = thin(rng);
            let c = [0, 1, 2].map(|i| u * la * a[i] + v * lb * b[i] + h * up[i]);
            let hole = rng.below(4) == 0;
            corners.push(wound([scaled(a, la), scaled(b, lb), c], hole));
            if rng.below(2) == 0 {
                // One more corner well below the first two rays' plane.
                let d = [0, 1, 2].map(|i| -(a[i] + b[i]));
                let s = [0, 1, 2].map(|i| d[i] + 0.2 * up[i]);
                let r = [0, 1, 2].map(|i| d[i] - 0.2 * up[i] + 0.1 * a[i]);
                if !hole {
                    corners.push(wound([d, s, r], false));
                }
            }
        }
        _ => {
            let past = if family == 1 {
                -thin(rng) * f64::from(u8::from(rng.below(2) == 0))
                    + eps * 0.95 * rng.unit() * f64::from(u8::from(rng.below(2) == 0))
            } else {
                [3.0 * eps, 30.0 * eps, 1e-6, 1e-3, 0.2, 0.5][rng.below(6)]
            };
            let l = [len(rng), len(rng), len(rng), len(rng)];
            corners.push(wound(
                [[l[0], 0.0, 0.0], [0.0, l[1], 0.0], [0.0, 0.0, l[2]]],
                false,
            ));
            let lean = rng.range(-0.6, 0.6);
            let (y, z) = (rng.range(0.1, 0.9), rng.range(0.1, 0.9));
            corners.push(wound(
                [
                    [past, l[3], y * l[3]],
                    [-l[0], lean, rng.range(-0.3, 0.3)],
                    [past, z * l[3], l[3]],
                ],
                false,
            ));
        }
    }
    for c in &mut corners {
        c.rotate_left(rng.below(3));
    }
    if rng.below(2) == 0 {
        corners.reverse();
    }
    let i = rng.below(corners.len());
    // Moved across, along, or well off what is read.
    let d = if rng.below(3) == 0 {
        let c = corners[i][0];
        let n = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
        return Pose {
            moved: (i, 0, c.map(|x| x / n)),
            q: scaled(unit(rng), [0.3, 1.0, 10.0][rng.below(3)]),
            corners,
        };
    } else {
        unit(rng)
    };
    Pose {
        moved: (i, rng.below(3), d),
        q: scaled(unit(rng), [0.3, 1.0, 10.0][rng.below(3)]),
        corners,
    }
}

#[derive(Default, Debug)]
struct Count {
    clean: usize,
    otherwise: usize,
    refused: usize,
    refused_inside: usize,
    certified_otherwise: usize,
    certified_refused: usize,
    first: Option<String>,
}

#[test]
fn draw_references_refused_ahead() {
    let eps = band().zero();
    let mut rng = fuzz::start("references refused ahead");
    let budget = std::env::var("DRAW").map_or(4000, |v| v.parse().unwrap());
    for family in 0..3 {
        let (mut boxes, mut met) = (0, 0);
        let mut by: [Count; 3] = Default::default();
        for _ in 0..budget {
            let pose = pose(&mut rng, family);
            let half = [1e-3 * eps, eps, 10.0 * eps, 1e-6, 1e-3, 0.03][rng.below(6)];
            let sym = SymBudget {
                max_terms: 64,
                max_degree: 8,
            };
            let got = |rule: usize| {
                super::RULE.store(rule, std::sync::atomic::Ordering::Relaxed);
                if std::env::var("PLAIN").is_ok() {
                    read(&pose, Interval::from_bounds(-half, half))
                } else {
                    geom_core::sym::with_session(sym, || {
                        let x = Interval::from_bounds(-half, half);
                        read(&pose, Sym::param_over(ParamSymbol::new(1), x, -half, half))
                    })
                    .0
                }
            };
            let [got, a, b] = [0, 1, 2].map(got);
            assert!(
                got.answer == a.answer && a.answer == b.answer,
                "no answer moves"
            );
            let Some(answer) = got.answer else { continue };
            boxes += 1;
            let margins: Vec<bool> = got.refused.iter().flatten().copied().collect();
            // Every escalation is a refused reference's.
            if !margins.is_empty() {
                met += 1;
            }
            let rules = [got.open == 0, a.open == 0, b.open == 0];
            if !rules[2] {
                continue;
            }
            // What each rule adds to today's.
            if rules[0] && family < 2 && rng.below(20) != 0 {
                by[0].clean += 1;
                by[1].clean += 1;
                by[2].clean += 1;
                continue;
            }
            let mut seen: Vec<(f64, Option<Material>)> = Vec::new();
            for k in -8..=8 {
                let t = half * f64::from(k) / 8.0;
                seen.push((t, read(&pose, t).answer));
            }
            for _ in 0..8 {
                let t = half * rng.range(-1.0, 1.0);
                seen.push((t, read(&pose, t).answer));
            }
            let differs = seen.iter().find(|(_, a)| a.is_some_and(|a| a != answer));
            let refuses = seen.iter().any(|(_, a)| a.is_none());
            let inside = seen.iter().any(|(t, a)| a.is_none() && t.abs() < half);
            let witness = seen[8].1 == Some(answer);
            for (rule, count) in rules.into_iter().zip(&mut by) {
                if !rule {
                    continue;
                }
                count.clean += 1;
                count.otherwise += usize::from(differs.is_some());
                count.refused += usize::from(refuses);
                count.refused_inside += usize::from(inside);
                count.certified_otherwise += usize::from(differs.is_some() && witness);
                count.certified_refused += usize::from(refuses && witness);
                if (differs.is_some() || inside) && count.first.is_none() {
                    count.first = Some(format!(
                        "{pose:?} ± {half:e}: {answer:?}, {differs:?}, refused refs {:?}",
                        got.refused
                    ));
                }
            }
        }
        println!("FAMILY {family}: {boxes} answered, {met} with a reference in band ahead");
        for (name, c) in ["today", "A", "B"].iter().zip(&by) {
            println!("  {name}: {c:?}");
        }
    }
    println!("{}", fuzz::replay());
}
