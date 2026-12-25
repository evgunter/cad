//! Reviewer's probe of PR 10857 (`msolve/aligned-by-value`): random
//! aligned charts, moving in random directions, against central
//! differences.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{Chart, Coord, Mint, ReadValue, RigidMotion, heading_of, settle};
use crate::mate::{MateRef, MateSense, Orientation, SolveScalar, TargetAxis};
use crate::node::{ConstraintId, RecipeNodeId};
use crate::pose::PoseValue;
use geom_core::linalg::{Point3, UnitVec3, Vec3};
use geom_core::predicate::Band;
use geom_core::{Dual64, DualInterval, Interval, Real};

struct Draw(u64);
impl Draw {
    fn u(&mut self) -> f64 {
        // SplitMix64.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn n(&mut self, k: usize) -> usize {
        ((self.u() * k as f64) as usize).min(k - 1)
    }
    fn s(&mut self) -> f64 {
        2.0 * self.u() - 1.0
    }
    fn v(&mut self) -> [f64; 3] {
        [self.s(), self.s(), self.s()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum K {
    Plane,
    Axis,
    Direction,
}

/// One mate: every number and how it moves with the one parameter.
#[derive(Debug, Clone)]
struct Case {
    kind: K,
    orient: Orientation,
    /// The copy's mated direction, its length, and its rate.
    on: ([f64; 3], [f64; 3]),
    to: ([f64; 3], [f64; 3]),
    feet: [([f64; 3], [f64; 3]); 2],
    sense: MateSense,
    against: bool,
    spin: (f64, f64, Option<(i64, u64)>),
    /// Each slide, its value, its rate, and what a read line is made of.
    slides: Vec<(Coord, f64, f64, [f64; 3], [f64; 3])>,
}

fn vec<T: Real>(v: [f64; 3]) -> Vec3<T> {
    Vec3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
}

fn case(d: &mut Draw, flavour: usize) -> Case {
    let kind = [K::Plane, K::Axis, K::Direction][d.n(3)];
    let all = Orientation::all();
    let orient = all[d.n(all.len())];
    let k = d.n(3);
    let sign = if d.u() < 0.5 { 1.0 } else { -1.0 };
    let mut e = [0.0; 3];
    let long = [1.0, 0.7, 3.1, 1e-3][d.n(4)];
    e[k] = sign * long;
    // The tangent: across the axis, along it, both, or none.
    let mut w = d.v().map(|x| x * long);
    match flavour % 4 {
        0 => w[k] = 0.0,
        1 => {
            let keep = w[k];
            w = [0.0; 3];
            w[k] = keep;
        }
        2 => {}
        _ => w = [0.0; 3],
    }
    let n = orient.apply(Vec3::new(e[0], e[1], e[2]));
    let n = [n.x, n.y, n.z];
    let j = (0..3).find(|&i| n[i] != 0.0).unwrap();
    let sense = if d.u() < 0.5 {
        MateSense::Same
    } else {
        MateSense::Opposed
    };
    let mut t = match d.n(4) {
        0 | 1 => {
            let mut v = d.v();
            v[d.n(3)] += 1.5 * sign;
            v
        }
        2 => n.map(|x| x / long),
        _ => {
            let mut v = [0.0; 3];
            v[(j + 1 + d.n(2)) % 3] = if d.u() < 0.5 { 1.0 } else { -1.0 };
            v
        }
    };
    // Off the pole: the mated direction within a right angle and a bit.
    let dot = t[0] * n[0] + t[1] * n[1] + t[2] * n[2];
    if dot < 0.0 {
        t = t.map(|x| -x);
    }
    if sense == MateSense::Opposed {
        t = t.map(|x| -x);
    }
    let tw = if d.u() < 0.3 { [0.0; 3] } else { d.v() };
    let [own, b, c] = [j, (j + 1) % 3, (j + 2) % 3].map(|a| Coord::slide(TargetAxis::of_index(a)));
    let mated = Coord::Slide(None);
    let read = Coord::SlideAlong(crate::pose::RoleRead::plain(crate::VarId::WORLD));
    let sets = match kind {
        K::Plane => vec![
            vec![b, c],
            vec![b, read],
            vec![read, c],
            vec![read, read],
            vec![],
        ],
        K::Axis => vec![vec![mated], vec![own], vec![read], vec![]],
        K::Direction => vec![
            vec![own, b, c],
            vec![mated, b, c],
            vec![read, b, c],
            vec![own, read, c],
            vec![mated, read, c],
            vec![read, read, own],
        ],
    };
    let set = sets[d.n(sets.len())].clone();
    let turns = [(1, 8), (0, 1), (1, 4), (1, 2), (1, 3), (-1, 6)];
    let spin = match d.n(5) {
        0 => (0.0, d.s(), None),
        1 | 2 => (3.0 * d.s(), d.s(), None),
        _ => {
            let (p, q) = turns[d.n(6)];
            (0.0, 0.0, Some((p, q)))
        }
    };
    Case {
        kind,
        orient,
        on: (e, w),
        to: (t, tw),
        feet: [(d.v(), d.v()), (d.v(), d.v())],
        sense,
        against: d.u() < 0.5,
        spin,
        slides: set
            .into_iter()
            .map(|c| (c, 2.0 * d.s(), d.s(), d.v(), d.v()))
            .collect(),
    }
}

/// The copy's motion, standing on a target pose carried by `base`.
fn placed<T: SolveScalar>(
    c: &Case,
    p: T,
    base: Option<RigidMotion<T>>,
) -> Option<(RigidMotion<T>, Option<usize>)> {
    let tol = geom_core::Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mv = |(a, b): ([f64; 3], [f64; 3])| vec::<T>(a) + vec::<T>(b) * p;
    let unit = |v| UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).unwrap();
    let tight = crate::mate::solve::tightened::<T>;
    let on_dir = unit(mv(c.on));
    let mut to_dir = unit(mv(c.to));
    let mut foot = Point3::origin() + mv(c.feet[1]);
    if let Some(m) = base {
        to_dir = unit(m.transform_vec(to_dir.get()));
        foot = m.transform_point(foot);
    }
    let pose = |at, dir| match c.kind {
        K::Plane => PoseValue::plane_through(at, dir),
        K::Axis => PoseValue::axis_through(at, dir),
        K::Direction => PoseValue::Direction { dir },
    };
    let on = tight(pose(Point3::origin() + mv(c.feet[0]), on_dir));
    let to = c.sense.mated(tight(pose(foot, to_dir)));
    let (d, copy_d, seat) = Chart::sides(&on, &to).unwrap();
    let chart = Chart::charted(
        d,
        copy_d,
        seat,
        c.against,
        c.orient,
        geom_core::Lever::session_box(),
        band,
        Mint::Decided(tol),
    )
    .ok()?;
    let value = |i: u32, coord, by, turns, line| ReadValue {
        value: MateRef::new(RecipeNodeId::WORLD, ConstraintId(crate::MintId::new(i, 1))),
        coord,
        by,
        turns,
        line,
    };
    let k = T::from_f64;
    let spin = match c.spin.2 {
        Some((num, den)) => value(
            1,
            Coord::SPIN,
            T::tau() * k(num as f64) / k(den as f64),
            crate::expr::Ratio::new(num, den).ok(),
            None,
        ),
        None => value(1, Coord::SPIN, k(c.spin.0) + k(c.spin.1) * p, None, None),
    };
    let mut values = vec![spin];
    for (i, (coord, by, rate, a, b)) in (2..).zip(&c.slides) {
        let line = matches!(coord, Coord::SlideAlong(_)).then(|| {
            // A read direction that lies in what the mate leaves at every
            // value of the parameter.
            let raw = mv((*a, *b));
            let dir = match c.kind {
                K::Plane => unit(to_dir.get().cross(raw)),
                K::Axis => to_dir,
                K::Direction => unit(raw),
            };
            heading_of(&tight(PoseValue::Direction { dir }))
        });
        values.push(value(i, *coord, k(*by) + k(*rate) * p, None, line));
    }
    let coset = crate::mate::solve::fold_cosets([(&on, &to)])
        .unwrap()
        .unwrap();
    settle(coset, &values, Some(chart))
        .ok()
        .map(|m| (m, chart.aligned))
}

fn entries<T: SolveScalar>(m: &RigidMotion<T>) -> [T; 12] {
    let (u, v, w, o) = (m.u().get(), m.v().get(), m.w().get(), m.origin());
    [u.x, u.y, u.z, v.x, v.y, v.z, w.x, w.y, w.z, o.x, o.y, o.z]
}

/// A chain of `links` mates, each on the last one's copy.
fn chain<T: SolveScalar>(links: &[Case], p: T) -> Option<([T; 12], Vec<Option<usize>>)> {
    let mut at = None;
    let mut on = Vec::new();
    for c in links {
        let (m, aligned) = placed(c, p, at)?;
        at = Some(m);
        on.push(aligned);
    }
    Some((entries(&at?), on))
}

fn sweep(links: usize, seed: u64, count: usize) -> (usize, Vec<String>) {
    let mut d = Draw(seed);
    let (mut ran, mut bad, mut refused) = (0, Vec::new(), 0);
    for i in 0..count {
        let cs: Vec<Case> = (0..links).map(|_| case(&mut d, i)).collect();
        let Some((plain, on)) = chain::<f64>(&cs, 0.0) else {
            continue;
        };
        assert!(on.iter().all(Option::is_some));
        let boxed = chain(&cs, Interval::from_f64(0.0));
        let one = chain(&cs, Dual64::variable(0.0)).unwrap();
        assert_eq!(one.1, on);
        let iv = chain(
            &cs,
            DualInterval::new(Interval::from_f64(0.0), Interval::from_f64(1.0)),
        );
        let slope = |h: f64| -> Option<[f64; 12]> {
            let (a, b) = (chain::<f64>(&cs, h)?.0, chain::<f64>(&cs, -h)?.0);
            Some(core::array::from_fn(|e| (a[e] - b[e]) / (2.0 * h)))
        };
        let (Some(s), Some(s2)) = (slope(1e-5), slope(2e-5)) else {
            continue;
        };
        ran += 1;
        use geom_core::test_support::RawEnds as _;
        for e in 0..12 {
            // Richardson, and what it leaves.
            let want = (4.0 * s[e] - s2[e]) / 3.0;
            let near = 1e-7 * (1.0 + want.abs());
            if one.0[e].value.to_bits() != plain[e].to_bits() {
                bad.push(format!("value {e} {cs:?}"));
            }
            if (one.0[e].deriv - want).abs() > near {
                bad.push(format!("dual {e}: {} for {want}: {cs:?}", one.0[e].deriv));
                break;
            }
            if let (Some(iv), Some(boxed)) = (&iv, &boxed) {
                let x = iv.0[e];
                if [x.value.lo().to_bits(), x.value.hi().to_bits()]
                    != [boxed.0[e].lo().to_bits(), boxed.0[e].hi().to_bits()]
                {
                    bad.push(format!("box value {e} {cs:?}"));
                }
                let (lo, hi) = (x.deriv.lo(), x.deriv.hi());
                if !(lo - near < want && want < hi + near && hi - lo < 1e-6) {
                    bad.push(format!("box {e}: [{lo}, {hi}] for {want}: {cs:?}"));
                    break;
                }
            }
        }
        if iv.is_none() != boxed.is_none() {
            bad.push(format!("a dual decides otherwise than its box: {cs:?}"));
        }
        refused += usize::from(boxed.is_none());
    }
    println!("links {links}: a box refuses {refused}");
    (ran, bad)
}

#[test]
fn review_one_mate() {
    let (ran, bad) = sweep(1, 7, 600);
    println!("one mate: ran {ran}, bad {}", bad.len());
    for b in bad.iter().take(8) {
        println!("{b}");
    }
    assert!(bad.is_empty() && ran > 500);
}

#[test]
fn review_a_chain_of_mates() {
    let (ran, bad) = sweep(3, 11, 200);
    println!("chain: ran {ran}, bad {}", bad.len());
    for b in bad.iter().take(8) {
        println!("{b}");
    }
    assert!(bad.is_empty() && ran > 150);
}

/// A scalar that answers `exactly_zero` over a dual: `Sym<Dual<Interval>>`
/// takes the default `read_exactly`, which answers the exact constant.
#[test]
fn review_a_symbol_over_a_dual_loses_the_tangent() {
    use geom_core::Sym;
    let moving = |v: f64, d: f64| {
        Sym::opaque(DualInterval::new(
            Interval::from_f64(v),
            Interval::from_f64(d),
        ))
    };
    let d = UnitVec3::checked(Vec3::new(
        moving(0.0, 1.0),
        moving(0.0, 0.0),
        moving(1.0, 0.0),
    ));
    println!(
        "symbol over a dual: {:?}",
        crate::mate::solve::on_its_axis(d).get().x.value()
    );
}

/// Whether a direction read off a turned frame's own axis is `1` exactly.
#[test]
fn review_an_axis_after_turns_is_one_exactly() {
    let mut d = Draw(5);
    let mut off = 0;
    for _ in 0..20_000 {
        let j = d.n(3);
        let axis = [
            UnitVec3::exact_x(),
            UnitVec3::exact_y(),
            UnitVec3::exact_z(),
        ][j];
        let mut m = RigidMotion::<f64>::rotation(axis, 3.0 * d.s()).unwrap();
        for _ in 0..d.n(4) {
            m = m
                .compose(RigidMotion::rotation(axis, 3.0 * d.s()).unwrap())
                .unwrap();
        }
        let v = [m.u(), m.v(), m.w()][j].get();
        let v = [v.x, v.y, v.z];
        if crate::mate::turn::aligned(Vec3::new(v[0], v[1], v[2])).is_some() && v[j].abs() != 1.0 {
            off += 1;
        }
    }
    assert_eq!(off, 0);
    println!("aligned and not one: {off} of 20000");
}
