//! Audit draw: two blocks whose edges stand end to end on about one line.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::test_support::members::{Draw, Off, off};
use geom_core::{
    Band, Bounds, Decide, Interval, ParamSymbol, Point3, Sym, SymRetry, SymRules, Tol,
};
use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
use topo::{AtRestPolicy, Body, BooleanResult, CarrierRegion, FaceKey};

#[derive(Clone, Copy, Debug)]
struct Pose {
    /// B's near corner and far corner, `(x, y)` each.
    near: (Off, Off),
    far: Off,
    /// Whether B lies beside A along a whole side, or corner to corner.
    beside: bool,
    /// B stands on A's top plane, or beside it at one height.
    above: bool,
}

fn block<T: AtRestPolicy + Decide + Bounds>(c: [(T, T); 4], z: (f64, f64)) -> Option<T::Finished> {
    let tol = Tol::witness();
    let mut body = Body::<T>::new();
    let named = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let at = |x: f64, y: f64, z: f64| {
        let i = named.iter().position(|&q| q == (x, y)).unwrap();
        Point3::new(c[i].0, c[i].1, T::from_f64(z))
    };
    prism_ops(&mut body, &named, z, at, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut body, tol);
    Some(topo::test_support::finished("a block", body, tol))
}

fn level<T: AtRestPolicy + Decide + Bounds>(body: &Body<T>, up: bool) -> FaceKey {
    let mut found: Vec<_> = body
        .faces()
        .filter_map(|(k, _)| match body.face_surface(k).ok()? {
            geom::Surface::Plane { frame } => {
                let n = geom_core::interval::certified_lo(frame.axis().z);
                (n.abs() > 0.5).then(|| (geom_core::interval::certified_lo(frame.origin().z), k))
            }
            _ => None,
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    if up {
        found.last().unwrap().1
    } else {
        found[0].1
    }
}

#[derive(Clone, Copy, Debug)]
enum Ask {
    Regions,
    Union,
    Cut,
}

fn counts<T: AtRestPolicy>(body: &Body<T>) -> String {
    format!(
        "{} solids {} shells {} faces {} edges {} vertices",
        body.solids().count(),
        body.shells().count(),
        body.faces().count(),
        body.edges().count(),
        body.vertices().count()
    )
}

fn told<T: AtRestPolicy + Decide + Bounds + geom_brep::ScalarLanes>(
    p: T,
    pose: Pose,
    ask: Ask,
) -> Option<String> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let k = T::from_f64;
    let (x, y, far) = (off(p, pose.near.0), off(p, pose.near.1), off(p, pose.far));
    let a = block(
        [
            (k(-1.0), k(-1.0)),
            (k(0.0), k(-1.0)),
            (k(0.0), k(0.0)),
            (k(-1.0), k(0.0)),
        ],
        (0.0, 1.0),
    )?;
    let sides = if pose.beside {
        [(x, k(-1.0)), (k(3.0), k(-1.0)), (k(3.0), far), (x, y)]
    } else {
        [(x, y), (k(3.0), far), (k(3.0), k(1.0)), (x, k(1.0))]
    };
    let b = block(sides, if pose.above { (1.0, 2.0) } else { (0.0, 1.0) })?;
    let built = |r: Result<BooleanResult<T>, topo::BooleanError>| match r {
        Ok(BooleanResult::Body(u)) => Some(counts::<T>(&u.body)),
        Ok(BooleanResult::Empty) => Some("empty".to_owned()),
        Err(_) => None,
    };
    match ask {
        Ask::Regions => {
            // The two tops, at one height.
            let met = topo::region_meeting(
                CarrierRegion::face(&a, level(&a, true)),
                CarrierRegion::face(&b, level(&b, true)),
                band,
            )
            .ok()?;
            let at = [
                topo::RegionMeets::Points,
                topo::RegionMeets::Edges,
                topo::RegionMeets::Area,
            ]
            .map(|how| met.clone().at_least(how).ok());
            Some(format!("{at:?}"))
        }
        Ask::Union => built(topo::union(&a, &b, tol)),
        Ask::Cut => built(topo::subtract(&a, &b, tol)),
    }
}

fn run(f: impl FnOnce() -> Option<String>) -> (Option<String>, Recorded) {
    let bracket = Bracket::open();
    let got = f();
    (got, bracket.finish())
}

fn over(half: f64, pose: Pose, ask: Ask) -> (Option<String>, Recorded) {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    geom_core::sym::with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("by"));
        run(|| {
            told(
                Sym::param_over(symbol, Interval::from_bounds(-half, half), -half, half),
                pose,
                ask,
            )
        })
    })
    .0
}

#[test]
fn zz_first_road_regions() {
    drawn(Ask::Regions, 400);
}

#[test]
fn zz_first_road_union() {
    drawn(Ask::Union, 160);
}

#[test]
fn zz_first_road_cut() {
    drawn(Ask::Cut, 160);
}

fn drawn(ask: Ask, draws: usize) {
    let tol = Tol::witness();
    let eps = tol.eps();
    let named = |r: &Recorded| -> Vec<_> {
        r.marks
            .iter()
            .filter_map(|m| m.candidate().map(|c| (m.site.name, c.1)))
            .collect()
    };
    {
        let mut draw = Draw(0x0a0d_1704);
        let (mut answered, mut certify, mut otherwise, mut refuses, mut shown) = (0, 0, 0, 0, 0);
        let mut said = std::collections::BTreeMap::new();
        for at in 0..draws {
            if at % 40 == 0 {
                println!(
                    "{ask:?} {at}: {answered} answer, {certify} certify, {otherwise} otherwise, {refuses} refuse"
                );
            }
            let place = |draw: &mut Draw, of: &[f64]| {
                (0.0, draw.pick(of) * eps, draw.pick(&[0.0, 1.0, -1.0]))
            };
            let pose = Pose {
                near: (
                    place(&mut draw, &[0.0, 0.0, 0.5, -0.5]),
                    place(&mut draw, &[0.0, 0.0, 0.5, 0.95]),
                ),
                far: place(
                    &mut draw,
                    &[0.0, 0.5, 0.95, 1.0, 1.05, 5.0, 9.5, 10.5, 30.0],
                ),
                beside: draw.pick(&[true, false]),
                above: draw.pick(&[true, false]) && !matches!(ask, Ask::Regions),
            };
            let half = draw.pick(&[0.02, 0.2, 2.0]) * eps;
            let (got, log) = over(half, pose, ask);
            *said.entry(got.clone()).or_insert(0) += 1;
            if got.is_none() || !log.escalations.is_empty() {
                continue;
            }
            answered += 1;
            let (mid, own) = run(|| told(0.0, pose, ask));
            if mid != got || own.verdicts != log.verdicts || named(&own) != named(&log) {
                continue;
            }
            certify += 1;
            for n in -6..=6 {
                let p = half * f64::from(n) / 6.0;
                let (one, _) = run(|| told(p, pose, ask));
                if one != got {
                    if one.is_some() {
                        otherwise += 1
                    } else {
                        refuses += 1
                    }
                    if shown < 4 {
                        shown += 1;
                        println!("  {pose:?} ±{half:e}: box {got:?}, at {p:e} {one:?}");
                    }
                    break;
                }
            }
        }
        println!(
            "{ask:?}: {draws} drawn, {answered} answer, {certify} certify, {otherwise} past another answer, {refuses} past a refusal"
        );
        for (what, n) in said {
            println!("    {n} {what:?}");
        }
    }
}

/// The two edges as `meet` reads them, over the box and at its members:
/// whether the pose holds the turn at all.
fn turns(half: f64, pose: Pose) -> bool {
    use geom_brep::curve_pair::{Span, meet};
    let band = Band::linear(Tol::witness()).unwrap();
    let shared = |p: f64| {
        let start = Point3::new(off(p, pose.near.0), off(p, pose.near.1), 0.0);
        let stop = Point3::new(3.0, off(p, pose.far), 0.0);
        let d = stop - start;
        let a = geom::Curve3::line(Point3::new(-1.0, 0.0, 0.0), geom_core::UnitVec3::exact_x());
        let b = geom::Curve3::line(start, geom_core::UnitVec3::squared(d));
        meet(
            &Span::new(&a, (0.0, 1.0)),
            &Span::new(&b, (0.0, d.norm())),
            band,
        )
        .ok()
        .map(|m| m.shared.is_some())
    };
    let seen: std::collections::BTreeSet<_> = (-6..=6)
        .map(|n| shared(half * f64::from(n) / 6.0))
        .collect();
    seen.contains(&Some(true)) && seen.contains(&Some(false))
}

#[test]
fn yy_aimed_at_the_turn() {
    let eps = Tol::witness().eps();
    std::thread::scope(|scope| {
        for ask in [Ask::Regions, Ask::Union, Ask::Cut] {
            for beside in [true, false] {
                scope.spawn(move || {
                    let (mut holds, mut answered, mut certify, mut otherwise, mut refuses) = (0, 0, 0, 0, 0);
                    let mut said = std::collections::BTreeMap::new();
                    for above in [false, true] {
                        for far in [0.9, 1.0, 1.1] {
                            for k in [1.0, -1.0] {
                                if above && matches!(ask, Ask::Regions) {
                                    continue;
                                }
                                let still = (0.0, 0.0, 0.0);
                                let pose = Pose { near: (still, still), far: (0.0, far * eps, k), beside, above };
                                let half = 0.2 * eps;
                                holds += usize::from(turns(half, pose));
                                let (got, log) = over(half, pose, ask);
                                let (mid, own) = run(|| told(0.0, pose, ask));
                                let open = !log.escalations.is_empty();
                                *said.entry((got.clone(), open)).or_insert(0) += 1;
                                if got.is_none() || open {
                                    continue;
                                }
                                answered += 1;
                                let alike = mid == got && own.verdicts == log.verdicts;
                                certify += usize::from(alike);
                                let others: Vec<_> = (-6..=6)
                                    .map(|n| run(|| told(half * f64::from(n) / 6.0, pose, ask)).0)
                                    .filter(|one| *one != got)
                                    .collect();
                                otherwise += usize::from(others.iter().any(Option::is_some));
                                refuses += usize::from(others.iter().any(Option::is_none));
                            }
                        }
                    }
                    println!("AIMED {ask:?} beside {beside}: {holds} poses hold the turn, {answered} boxes answer, {certify} as their middle; a member otherwise in {otherwise}, refusing in {refuses}; {said:?}");
                });
            }
        }
    });
}
