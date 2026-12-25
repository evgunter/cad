use super::*;
use geom_core::{Interval, ParamSymbol, Real, Sym, SymBudget, sym::with_session};
type Boxed = Sym<Interval>;

fn at(x: f64) -> Interval {
    Interval::from_f64(x)
}

/// Three consecutive pieces of a hairpin, the first and the last each ending
/// (above) beside the point: the two `HeldEnd::Hi` are two places.
#[test]
fn two_pieces_upper_ends_are_two_places() {
    let h = 4e-10;
    let (c, _) = zigzag(&[0.0, h]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let d = 1e-12;
    let r1 = 0.5 / 3.0;
    let r3 = 2.0 / 3.0 + (0.5 - 2.0 * d) / 3.0;
    let cuts = [0.0, r1, 0.5, r3];
    let q = Point3::new(
        at(0.5 + d),
        Interval::from_bounds(0.5e-10, 3.5e-10),
        at(0.0),
    );
    let mut wrong = vec![];
    for pieces in [vec![0, 2], vec![0, 1, 2]] {
        let kept = pieces
            .iter()
            .map(|&i| {
                let (lo, hi) = (cuts[i], cuts[i + 1]);
                ci.foot_within(q, (at(lo), at(hi)), at(0.5 * (lo + hi)), band())
            })
            .reduce(super::super::Foot::least)
            .unwrap();
        for y in [1e-10, 3e-10] {
            let m = Point3::new(0.5 + d, y, 0.0);
            let own = pieces
                .iter()
                .map(|&i| {
                    let (lo, hi) = (cuts[i], cuts[i + 1]);
                    c.foot_within(m, (lo, hi), 0.5 * (lo + hi), band())
                })
                .reduce(super::super::Foot::least)
                .unwrap();
            println!(
                "pieces {pieces:?}: box on {:?} held {:?}; member {y:e} on {:?} held {:?}: {:?}",
                on_at(&kept),
                kept.held,
                on_at(&own),
                own.held,
                holds(&kept, &own)
            );
            if on_at(&kept).is_some() && holds(&kept, &own).is_err() {
                wrong.push((pieces.clone(), y));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// A closed clamped cubic mirrored about `y = 0`, its join at the origin,
/// its two ends `off` apart.
fn mirrored(off: f64) -> Curve3<f64> {
    let mut knots = vec![0.0; 4];
    knots.extend([0.25, 0.5, 0.75]);
    knots.extend([1.0; 4]);
    let p = |x: f64, y: f64| Point3::new(x, y, 0.3);
    Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
            vec![
                p(0.0, 0.0),
                p(0.0, -0.5),
                p(0.7, -0.9),
                p(1.6, 0.0),
                p(0.7, 0.9),
                p(0.0, 0.5),
                p(off, 0.0),
            ],
            vec![1.0; 7],
        )
        .unwrap(),
    ))
}

/// The loop moved with one parameter over a box, and the point at its join
/// moved with it.
#[test]
fn a_closed_splines_join_over_boxes_and_seeds() {
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let mut lost = vec![];
    for off in [0.0, 1e-16, 1e-13] {
        let c = mirrored(off);
        for seed in [0.0, 0.3, 0.5, 1.0] {
            let member = on_at(&c.foot(c.eval(0.0), seed, band())).map(|(t, _)| t);
            for wide in [1e-3, 1e-7, 1e-10, 1e-13] {
                let said = with_session(budget, || {
                    let moves = Sym::param_over(
                        ParamSymbol::new(test_utils::symbol_id("join_moves")),
                        Interval::from_bounds(0.5 - wide, 0.5 + wide),
                        0.5 - wide,
                        0.5 + wide,
                    );
                    let f = Boxed::from_f64;
                    let by = Vec3::new(moves, f(0.0), f(0.0));
                    let Curve3::Nurbs(net) = c.fixture_at::<Boxed>(geom_core::lift::Embed) else {
                        unreachable!()
                    };
                    let c = Curve3::Nurbs(std::sync::Arc::new(net.map_points(|p| p + by)));
                    let q = c.eval(f(0.0));
                    let foot = c.foot(q, f(seed), band());
                    let full = match foot.on_carrier(band()) {
                        Ok(OnCarrier::On {
                            t: super::super::FootParam::Own(_),
                            ..
                        }) => "own",
                        Ok(OnCarrier::On { .. }) => "restarted",
                        Ok(OnCarrier::Off) => "off",
                        Err(_) => "refused",
                    };
                    (full, format!("{:?}", foot.held))
                })
                .0;
                println!(
                    "off {off:e} seed {seed} box {wide:e}: member {member:?}, box {} {}",
                    said.0, said.1
                );
                if member.is_some() && said.0 != "own" {
                    lost.push((off, seed, wide, said.0));
                }
            }
        }
    }
    assert!(lost.is_empty(), "{lost:?}");
}

/// The same loops still, the point a box of no width at the join.
#[test]
fn a_closed_splines_join_over_a_point_box() {
    for off in [0.0, 1e-16, 1e-13] {
        let c = mirrored(off);
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let p = c.eval(0.0);
        let q = Point3::new(at(p.x), at(p.y), at(p.z));
        for seed in [0.0, 0.3, 0.5, 1.0] {
            let member = full(&c.foot(p, seed, band())).map(|(t, _, r)| (t, r));
            let over = full(&ci.foot(q, at(seed), band()))
                .map(|(_, _, r)| if r { "restarted" } else { "own" });
            println!(
                "POINTBOX off {off:e} seed {seed}: member (t, restarted) {member:?}, box {over:?}"
            );
        }
    }
}
/// Seeded hunt, box against members, printed so that two trees compare.
fn along(c: &Curve3<f64>, a: f64, b: f64) -> f64 {
    let n = 60;
    let p = |k: i32| c.eval(a + (b - a) * f64::from(k) / f64::from(n));
    (0..n).map(|k| p(k).distance(p(k + 1))).sum()
}

fn full<T: StoresFoot>(foot: &super::super::Foot<'_, T>) -> Option<(T, Option<Reach>, bool)> {
    match foot.on_carrier(band()) {
        Ok(OnCarrier::On { t, reach, .. }) => Some(match t {
            super::super::FootParam::Own(t) => (t, reach, false),
            super::super::FootParam::Restarted(t) => (t, reach, true),
        }),
        _ => None,
    }
}

fn beyond(way: f64, reach: Option<Reach>) -> bool {
    let room = reach
        .unwrap_or(Reach::metres(0.0))
        .plus(Reach::metres(1e-14));
    Reach::metres(way).larger(room) != room
}

#[test]
fn hunt_folds_with_cuts_by_the_point() {
    use geom_core::test_support::RawEnds as _;
    for (family, near) in [("cuts drawn", false), ("cuts by the point", true)] {
        let mut rng = test_utils::fuzz::Rng::from_seed(0x5eed);
        let (mut own_on, mut own_wrong, mut re_on, mut re_wrong, mut clean_lost) = (0, 0, 0, 0, 0);
        let mut ends = 0;
        for _ in 0..4000 {
            let n = 2 + rng.below(3);
            let heights: Vec<f64> = (0..n).map(|_| rng.range(0.0, 1.4e-9)).collect();
            let (c, straights) = zigzag(&heights);
            let x = rng.range(0.2, 0.8);
            let speed = (2 * n - 1) as f64;
            let mut cuts = vec![0.0];
            for (i, &(lo, hi)) in straights.iter().enumerate() {
                let along_x = if i % 2 == 0 { x } else { 1.0 - x };
                let aim = if near {
                    along_x + rng.range(-1.0, 1.0) * 10f64.powf(rng.range(-13.0, -9.0))
                } else {
                    rng.range(0.05, 0.95)
                };
                let t = lo + aim / speed;
                assert!(t < hi);
                cuts.push(t);
            }
            let wide = 10f64.powf(rng.range(-12.5, -9.2));
            let y = rng.range(0.0, 1.4e-9);
            let q = Point3::new(at(x), Interval::from_bounds(y - wide, y + wide), at(0.0));
            let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
            let kept = cuts
                .windows(2)
                .map(|w| ci.foot_within(q, (at(w[0]), at(w[1])), at(0.5 * (w[0] + w[1])), band()))
                .reduce(super::super::Foot::least)
                .unwrap();
            let Some((t, reach, restarted)) = full(&kept) else {
                clean_lost += 1;
                continue;
            };
            let mut wrong = false;
            for k in 0..8 {
                let m = Point3::new(x, y + wide * (f64::from(k) * 0.28 - 0.98), 0.0);
                let own = cuts
                    .windows(2)
                    .map(|w| c.foot_within(m, (w[0], w[1]), 0.5 * (w[0] + w[1]), band()))
                    .reduce(super::super::Foot::least)
                    .unwrap();
                if let Some((s, _, r)) = full(&own) {
                    if r == restarted && beyond(along(&c, t.lo(), s), reach) {
                        wrong = true;
                    }
                }
            }
            if restarted {
                re_on += 1;
                re_wrong += usize::from(wrong);
            } else {
                own_on += 1;
                own_wrong += usize::from(wrong);
                ends += usize::from(wrong && format!("{:?}", kept.held).contains("End"));
            }
        }
        println!(
            "HUNT {family}: own on {own_on}, a member outside {own_wrong} (kept an end {ends}); restarted {re_on}, outside {re_wrong}; not on {clean_lost}"
        );
    }
}

/// Everyday open cubics, the point at the start, carried with the curve or
/// standing still in a box: by box size and seed.
#[test]
fn hunt_everyday_curves_at_their_start() {
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    std::thread::scope(|scope| {
        for (what, straight) in [("random net", false), ("gentle arch", true)] {
            for seed in [0.1, 0.5] {
                scope.spawn(move || for wide in [1e-2, 1e-6, 1e-9, 1e-10, 1e-11, 1e-12, 1e-13, 1e-14] {
                let mut rng = test_utils::fuzz::Rng::from_seed(0xabc);
                let (mut member_on, mut own, mut re, mut refused) = (0, 0, 0, 0);
                let mut why = std::collections::BTreeMap::<String, usize>::new();
                for _ in 0..12 {
                    let points: Vec<_> = (0..7).map(|i| if straight {
                        let x = f64::from(i) / 6.0;
                        Point3::new(x + rng.range(-0.05, 0.05), 1.2 * x * (1.0 - x) + rng.range(-0.05, 0.05), rng.range(-0.05, 0.05))
                    } else {
                        Point3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0))
                    }).collect();
                    let mut knots = vec![0.0; 4];
                    knots.extend([0.25, 0.5, 0.75]);
                    knots.extend([1.0; 4]);
                    let c = Curve3::Nurbs(std::sync::Arc::new(crate::NurbsCurve3::new(
                        geom_core::spline::KnotVector::clamped(knots, 3).unwrap(), points, vec![1.0; 7]).unwrap()));
                    if !matches!(full(&c.foot(c.eval(0.0), seed, band())), Some((_, _, false))) { continue }
                    member_on += 1;
                    let said = with_session(budget, || {
                        let moves = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("carried")),
                            Interval::from_bounds(0.5 - wide, 0.5 + wide), 0.5 - wide, 0.5 + wide);
                        let f = Boxed::from_f64;
                        let by = Vec3::new(moves, f(0.0), f(0.0));
                        let Curve3::Nurbs(net) = c.fixture_at::<Boxed>(geom_core::lift::Embed) else { unreachable!() };
                        let c = Curve3::Nurbs(std::sync::Arc::new(net.map_points(|p| p + by)));
                        let q = c.eval(f(0.0));
                        let s = f(seed);
                        let first = c.settle(q, c.foot_at(q, s), Some((f(0.0), f(1.0))), band());
                        let stop = c.settle(q, c.foot_at(q, f(1.0)), Some((f(0.0), f(1.0))), band());
                        let kind = |h: String| h.split(|c: char| c == '{' || c.is_ascii_digit()).next().unwrap().to_string();
                        let foot = c.foot(q, s, band());
                        (full(&foot).map(|(_, _, r)| r), format!("first {} / stop {}", kind(format!("{:?}", first.held)), kind(format!("{:?}", stop.held))))
                    }).0;
                    match said.0 { Some(false) => own += 1, Some(true) => re += 1, None => refused += 1 }
                    if said.0 != Some(false) { *why.entry(said.1).or_default() += 1; }
                }
                println!("EVERYDAY {what} seed {seed} box {wide:e}: members on {member_on}; box own {own}, restarted {re}, not {refused}; {why:?}");
            });
            }
        }
    });
}
