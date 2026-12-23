//! Reviewer rows (never merge as they stand): the net cover's charge for a
//! gap between two rows, attacked by search. Each pair's class is held to
//! the sine of the two charts' own normals, read off their own jets.
#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

use super::*;
use geom::NurbsSurface;
use geom_core::spline::Knots;
use geom_core::{Interval, Point3, Sym, Tol};
use std::collections::BTreeMap;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }
    fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn vector(&mut self, r: f64) -> [f64; 3] {
        loop {
            let v = [0; 3].map(|_| self.within(-1.0, 1.0));
            let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            if n <= 1.0 && n > 1e-3 {
                return v.map(|x| x * r);
            }
        }
    }
}

/// How a chart is posed: which of its sides holds the row, and which way.
#[derive(Clone, Copy, Debug)]
struct Pose {
    transposed: bool,
    flip_u: bool,
    flip_v: bool,
}

/// A chart whose `v`-start is the row, each number `base + s·dir`.
#[derive(Clone, Debug)]
struct Side {
    runs: Vec<(f64, usize)>,
    degree: usize,
    row: Vec<[f64; 3]>,
    step: Vec<[f64; 3]>,
    weights: Vec<[f64; 2]>,
    /// The step's motion with `s`.
    moves: Vec<[f64; 3]>,
    pose: Pose,
}

impl Side {
    fn chart<T: Decide>(&self, s: T) -> (Surface<T>, crate::Pcurve<T>) {
        let c = |x: f64| T::from_f64(x);
        let held = |runs: &[(f64, usize)], p| {
            let runs = runs.iter().map(|&(k, m)| (c(k), m.try_into().unwrap()));
            Knots::new(runs.collect(), p).unwrap()
        };
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for i in 0..self.row.len() {
            let (r, d, m) = (self.row[i], self.step[i], self.moves[i]);
            // The whole chart moves with `s`, one motion for the row.
            let at = |k: usize| c(r[k]) + s * c([0.3, 0.2, 0.1][k]);
            let near = [at(0), at(1), at(2)];
            let far = [0, 1, 2].map(|k| near[k] + c(d[k]) + s * c(m[k]));
            control.push(Point3::new(near[0], near[1], near[2]));
            control.push(Point3::new(far[0], far[1], far[2]));
            weights.extend(self.weights[i].map(c));
        }
        let mut chart = NurbsSurface::new(
            held(&self.runs, self.degree),
            held(&[(0.0, 2), (1.0, 2)], 1),
            control,
            weights,
        )
        .unwrap();
        let (a, b) = (self.runs[0].0, self.runs.last().unwrap().0);
        let mut u = (a, b);
        let mut v = 0.0;
        if self.pose.flip_u {
            chart = chart.reversed_u();
            u = (-a, -b);
        }
        if self.pose.flip_v {
            chart = chart.reversed_v();
            v = -0.0;
        }
        let (u, v, span) = ((c(u.0), c(u.1)), c(v), (c(0.0), c(1.0)));
        let image = if self.pose.transposed {
            chart = chart.transposed();
            crate::Pcurve::iso_column(v, u, span)
        } else {
            crate::Pcurve::iso_row(v, u, span)
        };
        (Surface::Nurbs(std::sync::Arc::new(chart)), image)
    }
}

fn read<T: Decide>(sides: &[Side; 2], s: T) -> Option<Result<Contact<T>, Indeterminate>> {
    let [(a, ia), (b, ib)] = [sides[0].chart(s), sides[1].chart(s)];
    let arm = geom_core::test_support::fixture_lever(T::one());
    contact_over(
        [(&a, Some(&ia)), (&b, Some(&ib))],
        &Curve3::line(
            Point3::new(T::zero(), T::zero(), T::zero()),
            geom_core::UnitVec3::exact_x(),
        ),
        (T::zero(), T::one()),
        ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        },
        Band::linear(Tol::witness()).unwrap(),
    )
}

/// The sines `(n₊ × n₋)·τ̂` and `|n₊ × n₋|` of the two charts' own
/// normals at parameter `t`.
fn truth(built: &[(Surface<f64>, crate::Pcurve<f64>, Pose)], t: f64) -> Option<(f64, f64)> {
    let mut n = Vec::new();
    let mut tangent = None;
    for (chart, image, pose) in built {
        let Surface::Nurbs(chart) = chart else {
            unreachable!()
        };
        let at = image.eval(t);
        let jet = chart.ders(at.x, at.y);
        let m = jet.du.cross(jet.dv);
        if m.norm() < 1e-14 * jet.du.norm() * jet.dv.norm() || m.norm() == 0.0 {
            return None;
        }
        n.push(m / m.norm());
        if tangent.is_none() {
            let (d, sign) = if pose.transposed {
                (jet.dv, pose.flip_u)
            } else {
                (jet.du, pose.flip_u)
            };
            let d = if sign { -d } else { d };
            tangent = Some(d / d.norm());
        }
    }
    let w = n[0].cross(n[1]);
    Some((w.dot(tangent?), w.norm()))
}

fn pair(r: &mut Rng, eps: f64, moving: f64) -> [Side; 2] {
    let degree = 1 + r.below(3);
    let interior = r.below(4);
    let mut runs = vec![(0.0, degree + 1)];
    let mut at = 0.0;
    for _ in 0..interior {
        at += [1.0, 0.5, 1e-2, 1e-3][r.below(4)];
        runs.push((at, 1 + r.below(degree)));
    }
    at += [1.0, 0.5, 1e-2, 1e-3][r.below(4)];
    runs.push((at, degree + 1));
    let n = runs.iter().map(|x| x.1).sum::<usize>() - degree - 1;
    // The row: legs from a band-width to a metre.
    let mut p = [0.0; 3];
    let bent = r.below(2) == 0;
    let row: Vec<[f64; 3]> = (0..n)
        .map(|_| {
            let here = p;
            let leg = [1.0, 0.1, 1e-3, 100.0 * eps, 10.0 * eps, 3.0 * eps][r.below(6)];
            p[0] += leg * r.within(0.5, 1.0);
            if bent {
                p[1] += 0.2 * leg * r.within(-1.0, 1.0);
            }
            here
        })
        .collect();
    let rational = r.below(2) == 0;
    let weights: Vec<[f64; 2]> = (0..n)
        .map(|_| {
            if rational {
                [r.within(0.3, 3.0), r.within(0.3, 3.0)]
            } else {
                [1.0; 2]
            }
        })
        .collect();
    let lean = [0.0, 0.0, 1.0, 5.0][r.below(4)];
    let step: Vec<[f64; 3]> = vec![[r.within(-1.0, 1.0) * lean, 1.0, 0.0]; n];
    // The minus side goes on flat, or creased by a small or a plain angle.
    let crease = [0.0, 0.0, 5.0 * eps, 30.0 * eps, 1e-3, 1.0][r.below(6)];
    let lean = r.within(-1.0, 1.0) * lean;
    let gap = [0.0, 0.3, 0.9, 0.999][r.below(4)] * eps;
    let other: Vec<[f64; 3]> = row
        .iter()
        .map(|q| {
            let d = if r.below(3) == 0 {
                [0.0; 3]
            } else {
                r.vector(gap)
            };
            [q[0] + d[0], q[1] + d[1], q[2] + d[2]]
        })
        .collect();
    let pose = |r: &mut Rng| Pose {
        transposed: r.below(2) == 0,
        flip_u: r.below(2) == 0,
        flip_v: r.below(2) == 0,
    };
    let shift = [0.0, 0.0, 0.0, 0.0, 0.0, -8.0][r.below(6)];
    let moves = |r: &mut Rng| vec![r.vector(moving); n];
    let (m0, m1) = (moves(r), moves(r));
    let (p0, p1) = (pose(r), pose(r));
    let z = crease * r.within(-1.0, 1.0);
    let w1 = weights
        .iter()
        .map(|w| [w[0], if rational { r.within(0.3, 3.0) } else { 1.0 }])
        .collect();
    [
        Side {
            runs: runs.clone(),
            degree,
            row,
            step,
            weights,
            moves: m0,
            pose: p0,
        },
        Side {
            runs: runs.iter().map(|&(k, m)| (k + shift, m)).collect(),
            degree,
            row: other,
            step: vec![[lean, -1.0, z]; n],
            weights: w1,
            moves: m1,
            pose: p1,
        },
    ]
}

/// Holds one reading to the members' own sines; returns its tally's name.
fn hold(
    what: &str,
    sides: &[Side; 2],
    members: &[f64],
    got: (&'static str, i32),
    eps: f64,
) -> &'static str {
    let (name, sign) = got;
    if name != "touch" && name != "cross" {
        return name;
    }
    let runs = &sides[0].runs;
    let (first, last) = (runs[0].0, runs.last().unwrap().0);
    for &s in members {
        let built = [0, 1].map(|k| {
            let (chart, image) = sides[k].chart::<f64>(s);
            (chart, image, sides[k].pose)
        });
        for w in runs.windows(2) {
            for k in 0..=24 {
                let x = (f64::from(k) / 24.0).clamp(1e-3, 1.0 - 1e-3);
                let t = (w[0].0 + (w[1].0 - w[0].0) * x - first) / (last - first);
                let Some((sine, size)) = truth(&built, t) else {
                    continue;
                };
                // The f64 oracle's own noise beside legs of a band-width.
                let noise = 1e-5 * eps.max(1e-9) + 1e-14 / eps * 1e-3;
                if name == "touch" {
                    assert!(
                        size <= eps + noise,
                        "{what}: touch, |sine| {size:e} at t {t}, s {s}\n{sides:#?}"
                    );
                } else {
                    assert!(
                        f64::from(sign) * sine > -(eps + noise),
                        "{what}: crossing {sign}, sine {sine:e} at t {t}, s {s}\n{sides:#?}"
                    );
                }
            }
        }
    }
    name
}

fn name<T>(got: &Option<Result<Contact<T>, Indeterminate>>) -> (&'static str, i32) {
    match got {
        None => ("two rows", 0),
        Some(Err(why)) => (why.predicate.unwrap_or("?"), 0),
        Some(Ok(Contact::Touching)) => ("touch", 0),
        Some(Ok(Contact::Crossing(NonzeroSign::Positive))) => ("cross", 1),
        Some(Ok(Contact::Crossing(NonzeroSign::Negative))) => ("cross", -1),
        Some(Ok(Contact::Mixed { .. })) => ("mixed", 0),
        Some(Ok(Contact::Crossings { .. })) => ("jumps", 0),
    }
}

fn search(rounds: u64, seed: u64) {
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let mut tally: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for k in 0..rounds {
        let mut r = Rng(seed.wrapping_add(k.wrapping_mul(0x1234_5678_9abc)));
        let moving = [0.0, 0.1][r.below(2)];
        let sides = pair(&mut r, eps, moving);
        let what = format!("round {k}");
        let got = name(&read::<f64>(&sides, 0.0));
        *tally
            .entry(("f64", hold(&what, &sides, &[0.0], got, eps)))
            .or_default() += 1;
        let w = [0.0, eps / 64.0, 1e-3][r.below(3)];
        let got = name(&read::<Interval>(&sides, Interval::from_bounds(-w, w)));
        let members = [-w, 0.0, 0.37 * w, w];
        *tally
            .entry(("Interval", hold(&what, &sides, &members, got, eps)))
            .or_default() += 1;
        if k % 8 == 0 && std::env::var("REVIEW_SYM").is_ok() {
            let budget = geom_core::SymBudget {
                max_terms: 256,
                max_degree: 12,
            };
            let (got, _) = geom_core::sym::with_session(budget, || {
                let s = Sym::param_over(
                    geom_core::ParamSymbol::new(test_utils::symbol_id("gap")),
                    Interval::from_bounds(-w, w),
                    -w,
                    w,
                );
                name(&read::<Sym<Interval>>(&sides, s))
            });
            *tally
                .entry(("Sym", hold(&what, &sides, &members, got, eps)))
                .or_default() += 1;
        }
    }
    println!("eps {eps:e}: {tally:#?}");
}

/// **No class is read that a member's own normals contradict**, over rows
/// apart by up to the band's edge.
#[test]
fn no_class_is_read_that_the_charts_own_normals_contradict() {
    let rounds = std::env::var("REVIEW_ROUNDS")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(400);
    let seed = std::env::var("REVIEW_SEED")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(7);
    search(rounds, seed);
}

/// **A knot span short in parameter and long in space is read**: half a
/// metre of the edge, on which the minus wall leans from 45° to flat, lies
/// on a knot span of half an ε of parameter. Red (a touch) at `gap` zero
/// and within the band alike: the span is skipped (`contact_row_span`
/// reads a parameter as a length) and its neighbour is read in its place.
#[test]
fn review_a_span_short_in_parameter_and_long_in_space_is_read() {
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let mut read_as = Vec::new();
    for gap in [0.0, 0.5 * eps] {
        let row = |z: f64| vec![[0.0, 0.0, z], [0.5, 0.0, z], [1.0, 0.0, z]];
        let pose = Pose {
            transposed: false,
            flip_u: false,
            flip_v: false,
        };
        let side = |row, step| Side {
            runs: vec![(0.0, 2), (0.5 * eps, 1), (1.0, 2)],
            degree: 1,
            row,
            step,
            weights: vec![[1.0; 2]; 3],
            moves: vec![[0.0; 3]; 3],
            pose,
        };
        let sides = [
            side(row(0.0), vec![[0.0, 1.0, 0.0]; 3]),
            side(
                row(gap),
                vec![[0.0, -1.0, 1.0], [0.0, -1.0, 0.0], [0.0, -1.0, 0.0]],
            ),
        ];
        let got = read::<f64>(&sides, 0.0);
        println!("gap {gap:e}: {:?}", name(&got));
        read_as.push(name(&got).0);
    }
    assert!(
        !read_as.contains(&"touch"),
        "a touch over a wall leaning 45 degrees: {read_as:?}"
    );
}

/// **Two rows of one set of points under other weights are two rows**:
/// the curves they run differ. Red where the weights are not compared,
/// which no row of the PR's sees.
#[test]
fn review_rows_of_other_weights_are_two() {
    let knots = Knots::new(
        vec![(0.0, 3.try_into().unwrap()), (1.0, 3.try_into().unwrap())],
        2,
    )
    .unwrap();
    let points = [[0.0, 0.0], [0.5, 1.0], [1.0, 0.0]].map(|[x, y]| Point3::new(x, y, 0.0));
    let band = Band::linear(Tol::witness()).unwrap();
    let (a, b) = ([1.0, 1.0, 1.0], [1.0, 0.5, 1.0]);
    assert!(one_row((&knots, &points, &a), (&knots, &points, &a), band).unwrap());
    assert!(!one_row((&knots, &points, &a), (&knots, &points, &b), band).unwrap());
}
