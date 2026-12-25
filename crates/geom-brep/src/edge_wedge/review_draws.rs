//! Review probe for the two cuts of a rational wall's arm: random rational
//! walls beside planes and walls, read as main reads them (the finest cut
//! alone) and as `contact_read` does, at points and over boxes.
#![allow(clippy::all, clippy::unwrap_used, clippy::print_stdout, clippy::pedantic)]

use super::*;
use crate::EdgeArmCut;
use geom::Surface;
use geom_core::spline::KnotVector;
use geom_core::{Interval, Lever, Point3, Tol, Vec3};
use test_utils::fuzz::Rng;

std::thread_local! {
    /// Read as main does: the finest cut alone.
    pub(super) static MAIN: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Which mutant runs (`REVIEW_MUTANT`), so that one build tries them all.
pub(crate) fn mutant() -> u32 {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("REVIEW_MUTANT").ok().and_then(|s| s.parse().ok()).unwrap_or(0))
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A wall over the edge `y = z = 0`, `x` from 0 to 1, its first row.
#[derive(Clone, Debug)]
struct Wall {
    p: usize,
    q: usize,
    ku: Vec<f64>,
    kv: Vec<f64>,
    /// `(x, y, z)` per control point, rows of v inside u.
    net: Vec<[f64; 3]>,
    w: Vec<f64>,
    nv: usize,
    /// The scale of the control points' `z` per `y` added by the shear.
    lean: Vec<f64>,
}

fn knots(rng: &mut Rng, p: usize, spans: usize) -> Vec<f64> {
    let mut k = vec![0.0; p + 1];
    let mut at: Vec<f64> = (1..spans)
        .map(|i| (i as f64 + rng.range(-0.45, 0.45)) / spans as f64)
        .collect();
    at.sort_by(f64::total_cmp);
    k.extend(at);
    k.extend(vec![1.0; p + 1]);
    k
}

fn greville(k: &[f64], p: usize) -> Vec<f64> {
    (0..k.len() - p - 1).map(|i| k[i + 1..=i + p].iter().sum::<f64>() / p as f64).collect()
}

/// `slopes`: the lean of the first row's leaving direction, `z/y`, at the
/// edge's start and end, linear between.
fn draw(rng: &mut Rng, rational: bool, slopes: [f64; 2], flat_start: bool) -> Wall {
    let high = rng.below(6) == 0;
    let (p, q) = if high { (3 + rng.below(3), 3 + rng.below(3)) } else { (1 + rng.below(3), 2 + rng.below(2)) };
    let (su, sv) = (1 + rng.below(2), 1 + rng.below(2));
    let (ku, kv) = (knots(rng, p, su), knots(rng, q, sv));
    let (gu, gv) = (greville(&ku, p), greville(&kv, q));
    let spread = [1.0, 1.5, 4.0][rng.below(3)];
    let pole = rng.below(6) == 0;
    let long = rng.log_uniform(0.2, 5.0);
    let bend = rng.log_uniform(0.01, 1.0);
    let (mut net, mut w, mut lean) = (vec![], vec![], vec![]);
    for (i, &x) in gu.iter().enumerate() {
        let _ = i;
        for (j, &v) in gv.iter().enumerate() {
            let y = long * v;
            let s = slopes[0] + (slopes[1] - slopes[0]) * x;
            // The second row leaves in the plane of the lean, so the sine
            // along the edge is the lean's; past it the wall bends.
            let z = if j < 2 { 0.0 } else { bend * v * v * (1.0 + rng.range(-0.3, 0.3)) };
            let jx = if j == 0 || flat_start { 0.0 } else { rng.range(-0.1, 0.1) };
            let (px, py, pz) = if pole && j + 1 == gv.len() {
                (0.5, long, bend)
            } else {
                (x + jx, y, z)
            };
            net.push([px, py, pz]);
            lean.push(s);
            w.push(if !rational || j == 0 { 1.0 } else { rng.log_uniform(1.0 / spread, spread) });
        }
    }
    if rational && w.iter().all(|&x| x == 1.0) {
        *w.last_mut().unwrap() = 1.3;
    }
    Wall { p, q, ku, kv, nv: gv.len(), net, w, lean }
}

impl Wall {
    /// The wall at `T`: leaned by its lean and by `tilt` more, mirrored to
    /// the far side of the edge where `back`.
    fn at<T: Decide>(&self, tilt: T, back: bool) -> Surface<T> {
        let t = T::from_f64;
        let side = if back { -1.0 } else { 1.0 };
        // Built on numbers, then each point leaned at `T`.
        let points: Vec<Point3<f64>> =
            self.net.iter().map(|&[x, y, z]| Point3::new(x, side * y, z)).collect();
        let chart = geom::NurbsSurface::new(
            KnotVector::clamped(self.ku.clone(), self.p).unwrap(),
            KnotVector::clamped(self.kv.clone(), self.q).unwrap(),
            points,
            self.w.clone(),
        )
        .unwrap()
        .fixture_at(t);
        let _ = self.nv;
        let chart = chart.map_points_indexed(|k, p| {
            Point3::new(p.x, p.y, p.z + (t(self.lean[k]) + tilt) * t(self.net[k][1]))
        });
        Surface::Nurbs(std::sync::Arc::new(chart))
    }
}

#[derive(Clone, Debug)]
enum Partner {
    Plane,
    Wall(Wall),
}

#[derive(Debug, PartialEq, Clone)]
struct Got {
    class: String,
    record: Vec<(geom_core::Predicate, geom_core::Sign)>,
    escalations: usize,
}

struct Case {
    got: Got,
    /// Whether the finest cut was asked.
    finest: bool,
}

fn case<T: Decide>(
    wall: &Wall,
    partner: &Partner,
    tilt: T,
    reach: Lever<T>,
    swap: bool,
    lane: impl crate::NurbsLaneOf<T>,
    main: bool,
    on_plane: bool,
) -> Case {
    let t = T::from_f64;
    let on_plane = on_plane && matches!(partner, Partner::Plane);
    let a = wall.at(if on_plane { T::zero() } else { tilt }, false);
    // A plane tilted the other way.
    let sine = if on_plane { tilt } else { T::zero() };
    let b = match partner {
        Partner::Plane => Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(t(0.0), t(0.0), t(0.0)),
                Vec3::new(t(0.0), sine, (T::one() - sine * sine).sqrt()),
                Vec3::new(t(1.0), t(0.0), t(0.0)),
            ),
        },
        Partner::Wall(w) => w.at(T::zero(), true),
    };
    let edge = geom::Curve3::line(
        Point3::new(0.0, 0.0, 0.0),
        geom::stated_direction(Vec3::unit_x()),
    )
    .fixture_at(geom_core::lift::Embed);
    let row = || crate::Pcurve::iso_row(t(0.0), (t(0.0), t(1.0)), (t(0.0), t(1.0)));
    let side = |surface| crate::SideFace { surface, sense: crate::FaceSense::ALONG };
    let other = matches!(partner, Partner::Wall(_)).then(row);
    let (f, g, rf, rg) =
        if swap { (&b, &a, other, Some(row())) } else { (&a, &b, Some(row()), other) };
    let walk = WedgeWalk::along_edge(side(f), side(g), &edge, t(0.0), t(1.0))
        .on_rows(rf, rg)
        .bounded_by(Some(lane));
    MAIN.set(main);
    let before = crate::offset_meters::cells_bounded();
    let bracket = geom_core::k_stats::Bracket::open();
    let read = walk.contact_read(crate::ReachBounds::exact(reach), band());
    let log = bracket.finish();
    let now = crate::offset_meters::cells_bounded();
    MAIN.set(false);
    let class = match read {
        None => "none".to_string(),
        Some(Err(_)) => "undecided".to_string(),
        Some(Ok(crate::contact::Contact::Crossing(c))) => format!("crossing {c:?}"),
        Some(Ok(crate::contact::Contact::Touching)) => "touching".to_string(),
        Some(Ok(crate::contact::Contact::Mixed { from, to, sign, .. })) => {
            format!("mixed {from} {to} {sign}")
        }
        Some(Ok(crate::contact::Contact::Crossings { at })) => format!("crossings {at}"),
    };
    Case {
        got: Got {
            class,
            record: log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
            escalations: log.escalations.len(),
        },
        finest: now[2] > before[2],
    }
}

/// The arms along the edge at the two cuts, reach `r`.
fn arms(wall: &Wall, r: f64) -> [Option<f64>; 2] {
    let Surface::Nurbs(chart) = wall.at(0.0, false) else { unreachable!() };
    let edge = geom::Curve3::line(
        Point3::new(0.0, 0.0, 0.0),
        geom::stated_direction(Vec3::unit_x()),
    );
    let lane = crate::NurbsLaneOf::arm_reader(crate::NurbsLane::<f64>::certified());
    [EdgeArmCut::SpanCells, EdgeArmCut::Finest].map(|cut| {
        crate::curvature_arm::chart_arm_over(
            (lane, cut),
            &chart,
            &edge,
            (0.0, 1.0),
            Lever::curvature_radius(r),
        )
        .map(|l| l.length())
    })
}

/// A partner, and slopes placed about the sine the arms decide.
fn setup(rng: &mut Rng) -> (Wall, Partner, f64, f64, [Option<f64>; 2], u32) {
    let reach = rng.log_uniform(0.1, 3.0);
    let kind = rng.below(6) as u32;
    let esc = band().escalate();
    // The wall first, for its arm; the lean is put on after.
    let steep = matches!(kind, 0) && rng.below(4) == 0;
    let mut wall = draw(rng, true, [0.0; 2], false);
    let a = arms(&wall, reach);
    let arm = a[0].or(a[1]).unwrap_or(reach);
    let far = a[1].unwrap_or(arm);
    let near = esc / arm;
    let sign = if rng.below(2) == 0 { -1.0 } else { 1.0 };
    let at = |rng: &mut Rng| rng.range(0.5 * esc / far.max(arm), 3.0 * near);
    let slopes = match kind {
        // One sine along it.
        0 | 1 => {
            let s = if steep { rng.range(0.1, 1.0) } else { at(rng) };
            [s; 2]
        }
        // Closing at the start, at the end.
        2 => [0.0, at(rng) * rng.log_uniform(1.0, 20.0)],
        3 => [at(rng) * rng.log_uniform(1.0, 20.0), 0.0],
        // Turning, and a touch.
        4 => [-at(rng) * 5.0, at(rng) * 5.0],
        _ => [rng.range(0.0, 0.5) * band().zero(); 2],
    };
    let n = wall.net.len() / wall.nv;
    let g = greville(&wall.ku, wall.p);
    for i in 0..n {
        for j in 0..wall.nv {
            wall.lean[i * wall.nv + j] = sign * (slopes[0] + (slopes[1] - slopes[0]) * g[i]);
        }
    }
    let partner = match rng.below(4) {
        0 => Partner::Wall(draw(rng, true, [0.0; 2], true)),
        1 => Partner::Wall(draw(rng, false, [0.0; 2], true)),
        _ => Partner::Plane,
    };
    (wall, partner, reach, near, a, kind)
}

fn seconds() -> f64 {
    std::env::var("REVIEW_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(40.0)
}

/// Claim 1: the coarse arm against the curvature sampled.
fn sampled(rng: &mut Rng) -> (usize, usize, usize, f64, f64) {
    let start = std::time::Instant::now();
    let (mut n, mut none, mut longer, mut tight, mut ratio) = (0, 0, 0, 0.0_f64, 0.0_f64);
    while start.elapsed().as_secs_f64() < seconds() {
        let slopes = [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)];
        let wall = draw(rng, true, slopes, false);
        let reach = rng.log_uniform(0.05, 20.0);
        let coarse = coarse_arm(&wall, reach);
        n += 1;
        let finest = if n % 8 == 0 { Some(arms(&wall, reach)[1]) } else { None };
        let Some(coarse) = coarse else {
            none += 1;
            continue;
        };
        match finest {
            None => {}
            Some(None) => longer += 1,
            Some(Some(f)) => {
                longer += usize::from(coarse > f);
                ratio = ratio.max(f / coarse);
            }
        }
        let Surface::Nurbs(chart) = wall.at(0.0, false) else { unreachable!() };
        let mut truth = reach;
        for i in 0..=40 {
            for j in 0..=40 {
                let (u, v) = (i as f64 / 40.0, j as f64 / 40.0);
                let jet = chart.ders(u, v);
                let k = crate::shape_operator::max_principal_curvature(&jet);
                if !k.is_finite() || jet.du.cross(jet.dv).norm() < 1e-6 {
                    continue;
                }
                let x = chart.eval(u, v);
                let near = x.x.clamp(0.0, 1.0);
                let d = ((x.x - near).powi(2) + x.y * x.y + x.z * x.z).sqrt();
                truth = truth.min(d.max(1.0 / k.abs()));
            }
        }
        assert!(coarse <= truth * (1.0 + 1e-9), "{coarse} past {truth}: {wall:?} {reach}");
        tight = tight.max(coarse / truth);
    }
    (n, none, longer, tight, ratio)
}

#[test]
fn review_the_coarse_arm_is_under_the_sampled() {
    let mut rng = test_utils::fuzz::start("review_arm");
    println!("draws, no coarse arm, coarse longer than finest, tightest, widest ratio: {:?}", sampled(&mut rng));
}

/// Claims 2 and 3: the reading against main's.
#[test]
fn review_a_reading_is_mains() {
    let mut rng = test_utils::fuzz::start("review_main");
    let start = std::time::Instant::now();
    let mut tally = std::collections::BTreeMap::<(u32, String, bool), usize>::new();
    let mut better = 0;
    while start.elapsed().as_secs_f64() < seconds() {
        let (wall, partner, r0, near, _, kind) = setup(&mut rng);
        for k in 0..(if matches!(partner, Partner::Plane) { 25 } else { 3 }) {
            let swap = rng.below(2) == 0;
            let reach = if k == 0 { r0 } else { r0 * rng.log_uniform(0.2, 5.0) };
            let tilt = match (k, rng.below(3)) {
                (0, _) => 0.0,
                (_, 0) => rng.range(-1.0, 1.0) * band().zero() / reach,
                _ => rng.range(-4.0, 4.0) * near,
            };
            let lane = crate::NurbsLane::<f64>::certified();
            let r = Lever::curvature_radius(reach);
            let new = case(&wall, &partner, tilt, r, swap, lane, false, true);
            let old = case(&wall, &partner, tilt, r, swap, lane, true, true);
            let short = new.got.class.split(' ').next().unwrap().to_string();
            *tally.entry((kind, short, new.finest)).or_default() += 1;
            if new.got != old.got {
                let a = arms(&wall, reach);
                if a[0] > a[1] {
                    better += 1;
                    continue;
                }
                panic!("{:?}\nagainst main's {:?}\n{wall:?}\n{partner:?}\n{reach} {tilt} {a:?} {swap}\n{}", new.got, old.got, test_utils::fuzz::replay());
            }
        }
    }
    println!("by kind, class, finest asked: {tally:#?}\ncoarse longer and read apart: {better}");
}

/// Claim 4: a box and its members, the tilt and the reach both boxed.
#[test]
fn review_a_box_records_as_its_members() {
    let mut rng = test_utils::fuzz::start("review_box");
    let start = std::time::Instant::now();
    let (mut boxes, mut decided, mut members, mut parted) = (0, 0, 0, 0);
    let (mut fails, mut main_fails) = (vec![], 0);
    let mut kinds = std::collections::BTreeMap::<(u32, String), usize>::new();
    while start.elapsed().as_secs_f64() < seconds() {
        let (wall, partner, r0, near, _, kind) = setup(&mut rng);
        let on_plane = rng.below(5) != 0;
        let many = on_plane && matches!(partner, Partner::Plane);
        for _ in 0..(if many { 25 } else { 2 }) {
        let reach = r0 * rng.log_uniform(0.3, 3.0);
        let swap = rng.below(2) == 0;
        // About the zero band where an end closes, about the sine elsewhere.
        let half = if kind >= 2 {
            band().zero() / reach * rng.log_uniform(1e-2, 1.5)
        } else {
            near * rng.log_uniform(1e-3, 2.0)
        };
        let mid = if kind >= 2 { rng.range(-1.0, 1.0) * band().zero() / reach } else { rng.range(-3.0, 3.0) * near };
        let wide = if rng.below(2) == 0 { 0.0 } else { rng.log_uniform(1e-6, 0.5) };
        let (lo, hi) = (reach * (1.0 - wide), reach * (1.0 + wide));
        boxes += 1;
        let over = |main| {
            case(
                &wall, &partner,
                Interval::from_bounds(mid - half, mid + half),
                Lever::curvature_radius(Interval::from_bounds(lo, hi)),
                swap, crate::NurbsLane::<Interval>::certified(), main, on_plane,
            )
        };
        let boxed = over(false);
        if boxed.got.escalations > 0 || boxed.got.class == "undecided" || boxed.got.class == "none" {
            continue;
        }
        decided += 1;
        let short = boxed.got.class.split(' ').next().unwrap().to_string();
        *kinds.entry((kind, short.clone())).or_default() += 1;
        let ends = [-1.0, 1.0, rng.range(-1.0, 1.0)];
        for t in ends {
            for r in [lo, hi] {
                let one = |main| {
                    case(&wall, &partner, mid + t * half, Lever::curvature_radius(r), swap,
                        crate::NurbsLane::<f64>::certified(), main, on_plane)
                };
                let member = one(false);
                members += 1;
                parted += usize::from(member.finest != boxed.finest);
                let same = |a: &Got, b: &Got| a == b;
                if short != "mixed" && !same(&member.got, &boxed.got) {
                    let (mb, mm) = (over(true), one(true));
                    if same(&mb.got, &mm.got) || mb.got.escalations > 0 {
                        fails.push(format!("{:?} finest {}\nbox {:?} finest {}\nmain's {:?} box {:?}\nkind {kind} {wall:?}\n{partner:?} {mid} {half} {t} {r}", member.got, member.finest, boxed.got, boxed.finest, mm.got, mb.got));
                    } else {
                        main_fails += 1;
                    }
                }
            }
        }
    }
    }
    println!("boxes {boxes} decided {decided} members {members} on another cut {parted}; main's own mismatches {main_fails}; {kinds:?}");
    assert!(fails.is_empty(), "{} {}\n{}", fails.len(), fails[0], test_utils::fuzz::replay());
}

fn coarse_arm(wall: &Wall, r: f64) -> Option<f64> {
    let Surface::Nurbs(chart) = wall.at(0.0, false) else { unreachable!() };
    let edge = geom::Curve3::line(
        Point3::new(0.0, 0.0, 0.0),
        geom::stated_direction(Vec3::unit_x()),
    );
    let lane = crate::NurbsLaneOf::arm_reader(crate::NurbsLane::<f64>::certified());
    crate::curvature_arm::chart_arm_over((lane, EdgeArmCut::SpanCells), &chart, &edge, (0.0, 1.0), Lever::curvature_radius(r)).map(|l| l.length())
}

/// Claim 5: a heavy wall read both ways, on fresh threads, first and again.
/// `REVIEW_DEGREE`, `REVIEW_SPANS`.
#[test]
fn review_what_a_heavy_wall_pays() {
    let env = |k: &str, d: usize| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (d, n) = (env("REVIEW_DEGREE", 6), env("REVIEW_SPANS", 2));
    for pole in [false, true] {
        let k: Vec<f64> = core::iter::repeat_n(0.0, d + 1)
            .chain((1..n).map(|i| i as f64 / n as f64))
            .chain(core::iter::repeat_n(1.0, d + 1))
            .collect();
        let g = greville(&k, d);
        let (mut net, mut w) = (vec![], vec![]);
        for &x in &g {
            for (j, &v) in g.iter().enumerate() {
                net.push(if pole && j + 1 == g.len() { [0.5, 0.6, 0.3] } else { [x, 0.6 * v, 0.3 * v * v] });
                w.push(if j == 0 { 1.0 } else { 1.0 + 0.3 * (7.0 * x + 3.0 * v).sin() });
            }
        }
        let wall = Wall { p: d, q: d, ku: k.clone(), kv: k.clone(), nv: g.len(), lean: vec![0.4; net.len()], net, w };
        for main in [false, true] {
            let wall = wall.clone();
            std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
                for ask in 0..2 {
                    let t = std::time::Instant::now();
                    let got = case(&wall, &Partner::Plane, 0.0, Lever::curvature_radius(1.0), false,
                        crate::NurbsLane::<f64>::certified(), main, true);
                    println!("degree {d} spans {n} pole {pole} main {main} ask {ask}: {:.3} s, finest {} {}", t.elapsed().as_secs_f64(), got.finest, got.got.class);
                }
            }).unwrap().join().unwrap();
        }
    }
}

/// A wall of two by two span cells that is all but flat and bends hard in
/// one of them, `bent`: the coarse arm bounds that cell's bend too.
#[test]
fn review_a_bend_in_any_one_cell_cuts_the_coarse_arm() {
    let k = vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0];
    let g = greville(&k, 2);
    for bent in [(0, 0), (0, 3), (3, 0), (3, 3)] {
        let (mut net, mut w) = (vec![], vec![]);
        for (i, &x) in g.iter().enumerate() {
            for (j, &v) in g.iter().enumerate() {
                // A corner's point is in one span cell's window alone.
                let up = if (i, j) == bent { 0.4 } else { 0.0 };
                net.push([x, 0.8 * v, up]);
                w.push(if (i, j) == (1, 2) { 1.05 } else { 1.0 });
            }
        }
        let lean = vec![0.0; net.len()];
        let wall = Wall { p: 2, q: 2, ku: k.clone(), kv: k.clone(), nv: 4, net, w, lean };
        let coarse = coarse_arm(&wall, 10.0);
        let Surface::Nurbs(chart) = wall.at(0.0, false) else { unreachable!() };
        let mut truth = 10.0_f64;
        for i in 0..=60 {
            for j in 0..=60 {
                let (u, v) = (i as f64 / 60.0, j as f64 / 60.0);
                let kappa = crate::shape_operator::max_principal_curvature(&chart.ders(u, v));
                let x = chart.eval(u, v);
                let near = x.x.clamp(0.0, 1.0);
                let d = ((x.x - near).powi(2) + x.y * x.y + x.z * x.z).sqrt();
                truth = truth.min(d.max(1.0 / kappa.abs()));
            }
        }
        println!("bent {bent:?}: coarse {coarse:?}, sampled {truth}");
        assert!(coarse.is_none_or(|c| c <= truth), "bent {bent:?}: {coarse:?} past {truth}");
    }
}

/// A wall that bends far less than the reach is long, closing at an end: the
/// arm is the reach's, or a member off the closing by less than the zero
/// band is read a crossing whole where the box is read one order down.
#[test]
fn review_a_closing_end_of_a_flat_wall_at_a_short_reach() {
    let k = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let g = greville(&k, 2);
    let (mut net, mut w, mut lean) = (vec![], vec![], vec![]);
    let reach = 0.05;
    let slope = 40.0 * band().escalate() / reach;
    for (i, &x) in g.iter().enumerate() {
        for (j, &v) in g.iter().enumerate() {
            net.push([x, v, if j == 2 { 0.002 } else { 0.0 }]);
            w.push(if (i, j) == (1, 1) { 1.05 } else { 1.0 });
            lean.push(slope * x);
        }
    }
    let wall = Wall { p: 2, q: 2, ku: k.clone(), kv: k, nv: 3, net, w, lean };
    println!("arms at reach 1000: {:?}", arms(&wall, 1000.0));
    // The end's sine within the zero band.
    let half = 0.8 * band().zero() / reach;
    let boxed = case(&wall, &Partner::Plane, Interval::from_bounds(-half, half),
        Lever::curvature_radius(Interval::from_bounds(reach, reach)), false,
        crate::NurbsLane::<Interval>::certified(), false, true);
    println!("{:?} {}", boxed.got, boxed.finest);
    assert!(boxed.got.class.starts_with("crossing"));
    for t in [-1.0, 0.0, 1.0] {
        let one = case(&wall, &Partner::Plane, t * half, Lever::curvature_radius(reach), false,
            crate::NurbsLane::<f64>::certified(), false, true);
        assert_eq!(one.got, boxed.got, "member {t}");
    }
}
