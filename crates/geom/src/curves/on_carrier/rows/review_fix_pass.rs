use super::super::{Foot, Held, Own, ReadBy};
use super::*;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Real};
use test_utils::fuzz::Rng;

type Pair<'a> = (Foot<'a, Interval>, Foot<'a, f64>);
const STEP: f64 = 1e-10;

/// One foot with a drawn gap over the box and at a member, its place and its
/// member's within the reach.
fn leaf<'a>(
    rng: &mut Rng,
    ci: &'a Curve3<Interval>,
    c: &'a Curve3<f64>,
    k: usize,
    wild: usize,
) -> Pair<'a> {
    let lo = rng.below(12) as f64 * STEP;
    let wide = rng.below(if wild == 0 { 4 } else { 14 }) as f64 * STEP;
    let reach = (rng.below(2) == 0).then(|| rng.below(4) as f64 * 0.5 * STEP);
    let r = reach.unwrap_or(0.0);
    let ends = [lo, lo + wide, lo + wide * 0.5];
    let gap = (ends[rng.below(3)] + r * [-1.0, 0.0, 1.0][rng.below(3)]).max(0.0);
    let t = k as f64 * 0.01 + rng.below(3) as f64 * 0.001;
    let place = t + r * [-1.0, 0.0, 1.0][rng.below(3)];
    let over = Interval::from_bounds(lo, lo + wide);
    let metres = reach.map(Reach::metres);
    (
        Foot {
            held: Held::Admitted,
            gap: over,
            own: Some(Own::lone(over, metres)),
            ..ci.foot_at(Point3::origin(), Interval::from_f64(t))
        },
        Foot {
            held: Held::Admitted,
            gap,
            own: Some(Own::lone(gap, metres)),
            ..c.foot_at(Point3::origin(), place)
        },
    )
}

fn bad(b: &Foot<'_, Interval>, m: &Foot<'_, f64>) -> Option<&'static str> {
    let own = b.own.expect("known");
    let (least, most) = (
        own.least.ends().unwrap().lo(),
        own.most.ends().unwrap().hi(),
    );
    if m.gap < least - 1e-22 {
        return Some("least");
    }
    if m.gap > most + 1e-22 {
        return Some("most");
    }
    beyond((m.t - b.t.lo()).abs(), b.reach()).then_some("place")
}

fn fold<'a>(
    rng: &mut Rng,
    ci: &'a Curve3<Interval>,
    c: &'a Curve3<f64>,
    next: &mut usize,
    deep: usize,
    wild: usize,
) -> Pair<'a> {
    let part = |rng: &mut Rng, next: &mut usize| {
        if deep > 0 && rng.below(4) == 0 {
            fold(rng, ci, c, next, deep - 1, wild)
        } else {
            *next += 1;
            leaf(rng, ci, c, *next, wild)
        }
    };
    let (mut b, mut m) = part(rng, next);
    for _ in 0..1 + rng.below(5) {
        let (bo, mo) = part(rng, next);
        if rng.below(2) == 0 {
            (b, m) = (b.nearer(bo, ReadBy::Every), m.nearer(mo, ReadBy::Every));
        } else {
            b = b.nearer(bo, ReadBy::Some);
            if rng.below(2) == 0 {
                m = m.nearer(mo, ReadBy::Every);
            }
        }
    }
    (b, m)
}

#[test]
fn fp1_any_fold_with_feet_some_members_read_holds_every_member() {
    let c = Curve3::line(Point3::origin(), crate::stated_direction(Vec3::unit_x()));
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    std::thread::scope(|s| {
        for wild in 0..2 {
            let (c, ci) = (&c, &ci);
            s.spawn(move || {
        let mut rng = Rng::from_seed(0x4f0 + wild as u64);
        let mut said = std::collections::BTreeMap::<&str, usize>::new();
        let mut near = 0;
        const N: usize = 150_000;
        for _ in 0..N {
            let (b, m) = fold(&mut rng, ci, c, &mut 0, 2, wild);
            if let Some(why) = bad(&b, &m) { *said.entry(why).or_default() += 1; }
            near += usize::from(!beyond(0.0005, b.reach().or(Some(Reach::metres(0.0)))) as usize == 0);
        }
        println!("FP1 wide {wild}: {N} folds, {near} with every other foot dropped, wrong {said:?}");
        assert!(said.is_empty());
    });
        }
    });
}

#[test]
fn fp2_no_member_reads_what_the_box_dropped() {
    let c = Curve3::line(Point3::origin(), crate::stated_direction(Vec3::unit_x()));
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let mut rng = Rng::from_seed(0x4f2);
    let (mut none, mut every, mut some, mut wrong) = (0, 0, 0, 0);
    for _ in 0..200_000 {
        let (b, m) = fold(&mut rng, &ci, &c, &mut 0, 1, 1);
        let (mut bo, mut mo) = leaf(&mut rng, &ci, &c, 99, 1);
        let up = rng.below(3) as f64 * 5.0 * STEP;
        let own = Some(Own::lone(bo.gap + Interval::from_f64(up), bo.reach()));
        bo = Foot {
            gap: bo.gap + Interval::from_f64(up),
            own,
            ..bo
        };
        mo.gap += up;
        let reads = m.not_passed_by(&mo, band()).is_some();
        // Outside a rounding of the edge, which the drawn grid stands on.
        let edge = (mo.gap - m.gap - ZERO).abs() < 1e-22;
        match b.not_passed_by(&bo, band()) {
            None => {
                none += 1;
                wrong += usize::from(reads && !edge)
            }
            Some(ReadBy::Every) => {
                every += 1;
                wrong += usize::from(!reads && !edge)
            }
            Some(ReadBy::Some) => some += 1,
        }
    }
    println!("FP2 not_passed_by: none {none}, every {every}, some {some}; wrong {wrong}");
    // `settle`, from a seed whose gap is drawn.
    let (c, _) = zigzag(&[0.0]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let (mut kept_seed, mut both, mut alone, mut off) = (0, 0, 0, 0);
    for _ in 0..3000 {
        let y = rng.below(30) as f64 * STEP;
        let (wide, seed) = (
            rng.below(6) as f64 * 0.5 * STEP,
            0.5 + rng.range(-1e-3, 1e-3),
        );
        let (lo, w) = (rng.below(30) as f64 * STEP, rng.below(10) as f64 * STEP);
        let over = Interval::from_bounds(lo, lo + w);
        let q = Point3::new(
            Interval::from_f64(0.5),
            Interval::from_bounds(y, y + wide),
            Interval::from_f64(0.0),
        );
        let b = ci.settle(
            q,
            Foot {
                gap: over,
                own: Some(Own::lone(over, None)),
                ..ci.foot_at(q, Interval::from_f64(seed))
            },
            None,
            band(),
        );
        for k in 0..6 {
            let g = lo + w * f64::from(k % 3) * 0.5;
            let p = Point3::new(0.5, y + wide * f64::from(k / 3), 0.0);
            let m = c.settle(
                p,
                Foot {
                    gap: g,
                    own: Some(Own::lone(g, None)),
                    ..c.foot_at(p, seed)
                },
                None,
                band(),
            );
            let edge = ((p.y - g) - ZERO).abs() < 1e-22;
            match (b.held, m.held) {
                (Held::Seed(_), Held::Seed(_)) => kept_seed += 1,
                (Held::Seed(_), _) => off += usize::from(!edge),
                (_, _) => {
                    let reach = b.reach();
                    if beyond(along(&c, b.t.lo(), m.t), reach) && !edge {
                        off += 1;
                    }
                    if matches!(m.held, Held::Seed(_)) {
                        both += 1
                    } else {
                        alone += 1
                    }
                }
            }
        }
    }
    println!(
        "FP2 settle: both keep the seed {kept_seed}, member seed under a box foot {both}, both the foot {alone}; wrong {off}"
    );
    assert_eq!((wrong, off), (0, 0));
}

#[test]
fn fp3_a_gap_or_reach_that_is_no_number_drops_nothing() {
    use geom_core::{ParamSymbol, Sym, SymBudget};
    fn on<T: StoresFoot>(of: impl Fn(f64) -> T, lane: &str, ci: Curve3<T>) -> usize {
        let foot = |t: f64, gap: T, reach: Option<Reach>| Foot {
            held: Held::Admitted,
            gap,
            own: Some(Own::lone(gap, reach)),
            ..ci.foot_at(Point3::origin(), of(t))
        };
        let inf = Reach::metres(f64::INFINITY);
        let nan = of(f64::NAN);
        let mut wrong = 0;
        for (what, x) in [
            ("a gap no number", foot(0.1, nan, None)),
            (
                "a gap no number, a reach",
                foot(0.1, nan, Some(Reach::metres(1e-12))),
            ),
            (
                "a reach that bounds nothing",
                foot(0.1, of(5e-10), Some(inf)),
            ),
            ("a gap infinite", foot(0.1, of(f64::INFINITY), None)),
            (
                "a far gap, a reach that bounds nothing",
                foot(0.1, of(3e-7), Some(inf)),
            ),
        ] {
            let near = |t: f64| foot(t, of(1e-12), Some(Reach::metres(1e-15)));
            let mid = |t: f64| foot(t, of(4e-10), None);
            for (how, kept) in [
                ("x.n", x.least(near(0.2))),
                ("n.x", near(0.2).least(x)),
                ("x.m.n", x.least(mid(0.3)).least(near(0.2))),
                ("m.x.n", mid(0.3).least(x).least(near(0.2))),
                ("n.m.x", near(0.2).least(mid(0.3)).least(x)),
                ("n.(m.x)", near(0.2).least(mid(0.3).least(x))),
                ("n.(x.m)", near(0.2).least(x.least(mid(0.3)))),
                ("some n.x", near(0.2).nearer(x, ReadBy::Some)),
                ("some x.n", x.nearer(near(0.2), ReadBy::Some)),
            ] {
                // Clean: a reach that holds neither x's place nor nothing at all.
                let clean = !beyond_nothing(kept.reach()) && beyond(0.05, kept.reach());
                if clean {
                    wrong += 1;
                    println!(
                        "FP3 {lane} {what} {how}: dropped, reach {:?} own {:?}",
                        kept.reach(),
                        kept.own
                    );
                }
            }
            let passed = near(0.2).not_passed_by(&x, band());
            println!("FP3 {lane} {what}: not_passed_by {passed:?}");
        }
        wrong
    }
    fn beyond_nothing(r: Option<Reach>) -> bool {
        r.is_some_and(|r| format!("{r:?}").contains("NaN"))
    }
    let a = on::<Interval>(
        Interval::from_f64,
        "Interval",
        line().fixture_at(geom_core::lift::Embed),
    );
    let b = geom_core::sym::with_session(
        SymBudget {
            max_terms: 256,
            max_degree: 16,
        },
        || {
            let _ = Sym::<Interval>::param_over(
                ParamSymbol::new(test_utils::symbol_id("fp3")),
                Interval::from_bounds(0.0, 1.0),
                0.0,
                1.0,
            );
            on::<Sym<Interval>>(
                Sym::<Interval>::from_f64,
                "Sym",
                line().fixture_at(geom_core::lift::Embed),
            )
        },
    )
    .0;
    println!("FP3 dropped: Interval {a}, Sym {b}");
    assert_eq!((a, b), (0, 0));
}

/// The two hunts at two bands: folds of pieces cut beside the point, and one
/// hold over the branches whose ends stand about the zero from the point.
#[test]
fn fp5_hunts_at_two_bands() {
    std::thread::scope(|s| {
        for zero in [1e-9, 1e-6] {
            for single in [false, true] {
                s.spawn(move || {
        let sc = zero / 1e-9;
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let mut rng = Rng::from_seed(0x5eed5);
        let own_on = |r: Option<OnCarrier<Interval>>| matches!(r, Some(OnCarrier::On { t: super::super::FootParam::Own(_), .. }));
        let (mut on, mut open, mut outside, mut unsaid, mut parted, mut shown) = (0, 0, 0, 0, 0, 0);
        for _ in 0..3000 {
            let n = 2 + rng.below(3);
            let heights: Vec<f64> = (0..n).map(|_| rng.range(0.0, 1.4e-9) * sc).collect();
            let (c, straights) = zigzag(&heights);
            let x = rng.range(0.2, 0.8);
            let speed = (2 * n - 1) as f64;
            let place = |i: usize, off: f64| straights[i].0 + (if i % 2 == 0 { x } else { 1.0 - x } + off) / speed;
            let mut off = |lo: f64, hi: f64| (if rng.below(2) == 0 { -1.0 } else { 1.0 }) * 10f64.powf(rng.range(lo, hi)) * sc;
            let mut holds_: Vec<(f64, f64, f64)> = vec![];
            if single {
                let (a, b) = (place(0, off(-10.0, -8.5)), place(n - 1, off(-10.0, -8.5)));
                holds_.push((a, b, 0.5 * (straights[1].0 + straights[1].1).min(2.0 * b)));
            } else {
                let mut cuts = vec![0.0];
                for i in 0..n { cuts.push(place(i, off(-13.0, -9.0))); }
                holds_.extend(cuts.windows(2).map(|w| (w[0], w[1], 0.5 * (w[0] + w[1]))));
            }
            let wide = 10f64.powf(rng.range(-12.5, -9.2)) * sc;
            let (y, wx) = (rng.range(0.0, 1.4e-9) * sc, 10f64.powf(rng.range(-13.0, -9.5)) * sc);
            let q = Point3::new(Interval::from_bounds(x - wx, x + wx), Interval::from_bounds(y - wide, y + wide), at0());
            let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
            let kept = holds_.iter().map(|&(a, b, s)| ci.foot_within(q, (at(a), at(b)), at(s), band)).reduce(Foot::least).unwrap();
            let box_on = own_on(kept.on_carrier(band).ok());
            if box_on { on += 1 } else { open += 1 }
            unsaid += usize::from(kept.own.is_none());
            let (mut o, mut p) = (false, false);
            for k in 0..9 {
                let m = Point3::new(x + wx * f64::from(k % 3 - 1) * 0.98, y + wide * f64::from(k / 3 - 1) * 0.98, 0.0);
                let own = holds_.iter().map(|&(a, b, s)| c.foot_within(m, (a, b), s, band)).reduce(Foot::least).unwrap();
                if let Err(why) = holds(&kept, &own) {
                    o = true;
                    if shown < 2 { shown += 1; println!("FP5 e {zero:e} single {single}: on {box_on} {why} kept {:?} member {:?}", kept.held, own.held); }
                }
                p |= box_on && !matches!(own.on_carrier(band), Ok(OnCarrier::On { t: super::super::FootParam::Own(_), .. }));
            }
            outside += usize::from(o);
            parted += usize::from(p);
        }
        println!("FP5 e {zero:e} one hold {single}: own on {on}, not {open}, nothing said {unsaid}; a member outside what the foot says {outside}; box on and a member not on at its own {parted}");
    });
            }
        }
    });
}

fn at(x: f64) -> Interval {
    Interval::from_f64(x)
}
fn at0() -> Interval {
    at(0.0)
}

/// `beyond` and `along`, as the first probes have them.
fn along(c: &Curve3<f64>, a: f64, b: f64) -> f64 {
    let p = |k: i32| c.eval(a + (b - a) * f64::from(k) / 60.0);
    (0..60).map(|k| p(k).distance(p(k + 1))).sum()
}
fn beyond(way: f64, reach: Option<Reach>) -> bool {
    let room = reach
        .unwrap_or(Reach::metres(0.0))
        .plus(Reach::metres(1e-14));
    Reach::metres(way).larger(room) != room
}
/// One straight, a unit of speed to a unit of parameter, which lifts in a session.
fn line() -> Curve3<f64> {
    zigzag(&[0.0]).0
}

/// A point on a straight where two pieces meet, by the box's width along it.
#[test]
fn fp6_a_point_on_the_cut_between_two_pieces() {
    let (c, _) = zigzag(&[0.0]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    for off in [0.0, 1e-12] {
        for wx in [1e-9, 1e-10, 1e-11, 1e-13, 1e-15, 0.0] {
            let x = 0.5 + off;
            let q = Point3::new(Interval::from_bounds(x - wx, x + wx), at0(), at0());
            let cuts = [(0.1, 0.5), (0.5, 0.9)];
            let kept = cuts
                .iter()
                .map(|&(a, b)| ci.foot_within(q, (at(a), at(b)), at(0.5 * (a + b)), band()))
                .reduce(Foot::least)
                .unwrap();
            let p = Point3::new(x, 0.0, 0.0);
            let m = cuts
                .iter()
                .map(|&(a, b)| c.foot_within(p, (a, b), 0.5 * (a + b), band()))
                .reduce(Foot::least)
                .unwrap();
            println!(
                "FP6 {off:e} past the cut, box {wx:e}: own {}, member own {}, held {}",
                on_at(&kept).is_some(),
                on_at(&m).is_some(),
                &format!("{:?}", kept.held)[..5]
            );
        }
    }
}
