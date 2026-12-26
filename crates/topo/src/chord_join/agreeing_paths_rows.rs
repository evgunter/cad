//! **An island's winding read from every outer point of its face, a box
//! against its members** ([`super::IslandReading::read_paths`]'s ladder): the
//! loop that a ball cuts a cylinder in, a spline, and points of the wall about
//! where a path to the loop grazes it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Interval, Tol};

use super::*;
use crate::test_support_fixtures::CylFrame;

/// The loop's two halves, its middle on the first and how it runs there.
type Loop = ([geom::NurbsCurve3<f64>; 2], f64);

fn halves() -> Loop {
    let (whole, _) = super::wall_ring_rows::carried_loop(Point3::new(0.6, 0.0, 0.1), 0.35);
    let (lo, hi) = whole.span();
    let net = whole.carrier().clamped_net((lo, hi)).unwrap().unwrap();
    let cut = 0.5 * (lo + hi);
    let (head, tail) = net.split_at(cut).unwrap();
    ([head, tail], 0.5 * (lo + cut))
}

/// Where a point of the wall stands: about the axis and along it.
type At = [Off; 2];

/// The winding read from `from`, every one of its paths, which end at the
/// loop's point `end` past the parameter of its first half's middle.
fn read<T: geom_brep::ScalarLanes>(
    (halves, middle): &Loop,
    p: T,
    end: Off,
    from: &[At],
) -> Option<Option<Sign>> {
    let lift = geom_core::test_support::fixture::<T>;
    let curves = halves.each_ref().map(|half| {
        geom::Curve3::Nurbs(std::sync::Arc::new(half.clone()))
            .fixture_at(geom_core::lift::Stated(lift))
    });
    let arcs = [0, 1].map(|k| {
        let (t0, t1) = halves[k].domain();
        LoopArc::Spline(SplineArc::on_by_construction(&geom_brep::StatedCurve::new(curves[k].clone()), (lift(t0), lift(t1))).unwrap())
    });
    let surface = crate::test_support_fixtures::CylFrame::canonical(0.5).surface::<T>(Tol::witness());
    let middle = lift(*middle) + off(p, end);
    let island = IslandReading {
        carrier: Carrier::of(&surface).unwrap(),
        surface,
        arcs: arcs.into(),
        arrives_on: 0,
        q: curves[0].eval(middle),
        sense: geom_brep::FaceSense::ALONG,
        travel: curves[0].deriv(middle),
    };
    let band = members::band(Tol::witness());
    let references = from.iter().map(|&[u, z]| {
        let (sin, cos) = off(p, u).sin_cos();
        let r = T::from_f64(0.5);
        Point3::new(cos * r, sin * r, off(p, z))
    });
    let read = |path| island.read(path, band);
    island
        .read_paths_from(references.collect(), FaceKey::default(), band, read)
        .ok()?
        .ok()
}

#[test]
fn an_islands_winding_records_what_every_member_records() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let whole = halves();
    // The loop's extremes about the axis and along it: a path that runs along
    // one of them grazes the loop.
    let points = whole.0.iter().flat_map(|half| {
        let (t0, t1) = half.domain();
        (0..=4000).map(move |k| half.eval(t0 + (t1 - t0) * f64::from(k) / 4000.0))
    });
    let (mut u, mut z) = ([f64::MAX, f64::MIN], [f64::MAX, f64::MIN]);
    for q in points {
        let at = q.y.atan2(q.x);
        u = [u[0].min(at), u[1].max(at)];
        z = [z[0].min(q.z), z[1].max(q.z)];
    }
    eprintln!("ZZP extremes {u:?} {z:?}");
    let mut draw = Draw(0x1126_0001);
    let (mut tally, mut said) = (Tally::default(), std::collections::BTreeMap::new());
    let n: usize = std::env::var("ZZ").map_or(600, |n| n.parse().unwrap());
    for _ in 0..n {
        let from: Vec<At> = (0..draw.pick(&[1usize, 2, 3]))
            .map(|_| {
                let near = [0.0, 0.3, 1.0, 3.0, 10.0, 30.0, 1e3, 1e5].map(|n| n * eps);
                let by = |draw: &mut Draw| (0.0, draw.pick(&near) * draw.pick(&[-1.0, 1.0]), draw.pick(&[0.0, 1.0, -1.0]));
                let grazing = draw.pick(&[0, 1, 2]);
                let shift = |(a, c, k): Off, at: f64| (a + at, c, k);
                let (far_u, far_z) = (draw.pick(&[-1.1, 1.1]), draw.pick(&[-0.8, 0.85]));
                match grazing {
                    0 => [shift(by(&mut draw), draw.pick(&u)), (far_z, 0.0, 0.0)],
                    1 => [(far_u, 0.0, 0.0), shift(by(&mut draw), draw.pick(&z))],
                    _ => [(far_u, 0.0, 0.0), (far_z, 0.0, 0.0)],
                }
            })
            .collect();
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = read::<Interval>(&whole, p, (0.0, 0.0, 0.0), &from);
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| read::<f64>(&whole, p, (0.0, 0.0, 0.0), &from),
            || format!("{from:?} ±{half:e}"),
        );
    }
    eprintln!("ZZP paths: {said:?} {tally:?}");
    tally.answers_alike("read_paths_from", 1);
}

#[test]
fn zz_ends() {
    let whole = halves();
    let half = &whole.0[0];
    let (t0, t1) = half.domain();
    // The parameters of the first half's extremes.
    let angle = |t: f64| { let q = half.eval(t); q.y.atan2(q.x) };
    let height = |t: f64| half.eval(t).z;
    let mut ends = Vec::new();
    for f in [&angle as &dyn Fn(f64) -> f64, &height] {
        let slope = |t: f64| f(t + 1e-6 * (t1 - t0)) - f(t - 1e-6 * (t1 - t0));
        for k in 1..400 {
            let at = |k: i32| t0 + (t1 - t0) * f64::from(k) / 401.0;
            let (mut a, mut b) = (at(k), at(k + 1));
            if (slope(a) > 0.0) != (slope(b) > 0.0) {
                for _ in 0..60 { let m = 0.5 * (a + b); if (slope(a) > 0.0) == (slope(m) > 0.0) { a = m } else { b = m } }
                ends.push(a);
            }
        }
    }
    eprintln!("ZZE domain {t0} {t1} ends {ends:?}");
    let clear: At = [(1.1, 0.0, 0.0), (0.85, 0.0, 0.0)];
    let others: Vec<At> = vec![clear, [(-1.1, 0.0, 0.0), (-0.8, 0.0, 0.0)], [(0.0, 0.0, 0.0), (0.85, 0.0, 0.0)], [(1.1, 0.0, 0.0), (0.0, 0.0, 0.0)]];
    let mut said = std::collections::BTreeMap::<String, usize>::new();
    for &end in &ends {
        for by in [0.0, 1e-12, 1e-10, 1e-9, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3] {
            for sign in [-1.0, 1.0] {
                let e = (end - whole.1, sign * by * (t1 - t0), 0.0);
                for w in &others {
                    let b = geom_core::k_stats::Bracket::open();
                    let got = read::<f64>(&whole, 0.0, e, &[*w]);
                    let log = b.finish();
                    let name = log.escalations.iter().find_map(|e| e.source.predicate);
                    *said.entry(format!("by {by:e} {got:?} first open {name:?}")).or_default() += 1;
                }
            }
        }
    }
    for (k, n) in said { eprintln!("ZZE {n:4} {k}"); }
}

/// The loop a rod of radius 1 about `y`'s parallel cuts the radius-1.5 wall
/// about `z` in, on the side of `y > 0`, cut open opposite `x = -1`.
fn rod_loop() -> geom::NurbsCurve3<f64> {
    let tol = Tol::witness();
    let wall = CylFrame::canonical(1.5);
    let rod = CylFrame {
        origin: Point3::new(0.0, 0.0, 0.0),
        axis: Vec3::new(0.0, 1.0, 0.0),
        radius: 1.0,
        u_ref: Vec3::new(1.0, 0.0, 0.0),
    };
    let geom_brep::SectionRead::Built(section) = geom_brep::pair_section(
        &wall.surface(tol),
        &rod.surface(tol),
        Some(geom_brep::ExtentBall::of_box(Point3::new(-4.0, -4.0, -4.0), Point3::new(4.0, 4.0, 4.0))),
        None::<geom_core::NoLane>,
        members::band(tol),
    )
    .unwrap() else {
        panic!("built");
    };
    let carried = section
        .carry(Some(geom_brep::SsiLane::marched()), members::band(tol))
        .unwrap();
    let c = carried
        .components()
        .iter()
        .find(|c| c.carrier().eval(c.span().0).y > 0.0)
        .unwrap();
    let (lo, hi) = c.span();
    let n = 4000;
    let at = |k: i32| lo + (hi - lo) * f64::from(k) / f64::from(n);
    let k = (0..n).find(|&k| {
        let (a, b) = (c.carrier().eval(at(k)), c.carrier().eval(at(k + 1)));
        a.x < 0.0 && (a.z > 0.0) != (b.z > 0.0)
    }).unwrap();
    let (mut a, mut b) = (at(k), at(k + 1));
    let up = c.carrier().eval(a).z > 0.0;
    for _ in 0..80 { let m = 0.5 * (a + b); if (c.carrier().eval(m).z > 0.0) == up { a = m } else { b = m } }
    let half = 0.5 * (hi - lo);
    let net = c.carrier().clamped_net((a - half, a + half)).unwrap().unwrap();
    let (t0, t1) = net.domain();
    eprintln!("ZZR span {t0} {t1} start {:?} mid {:?}", net.eval(t0), net.eval(0.5 * (t0 + t1)));
    (*net).clone()
}

/// The rod slid by `z` along the wall and turned by `u` about it.
fn read_rod<T: geom_brep::ScalarLanes>(net: &geom::NurbsCurve3<f64>, p: T, slid: Off, turned: Off, end: Off, from: &[At]) -> Option<Option<Sign>> {
    let lift = geom_core::test_support::fixture::<T>;
    let (sin, cos) = off(p, turned).sin_cos();
    let dz = off(p, slid);
    let moved = net.fixture_at(lift).map_points(|q| Point3::new(q.x * cos - q.y * sin, q.x * sin + q.y * cos, q.z + dz));
    let curve = geom::Curve3::Nurbs(std::sync::Arc::new(moved));
    let (t0, t1) = net.domain();
    let middle = lift(0.5 * (t0 + t1)) + off(p, end);
    let arc = LoopArc::Spline(SplineArc::on_by_construction(&curve, (lift(t0), lift(t1))).unwrap());
    let surface = CylFrame::canonical(1.5).surface::<T>(Tol::witness());
    let island = IslandReading {
        carrier: Carrier::of(&surface).unwrap(),
        surface,
        arcs: vec![arc].into(),
        arrives_on: 0,
        q: curve.eval(middle),
        sense: geom_brep::FaceSense::ALONG,
        travel: curve.deriv(middle),
    };
    let band = members::band(Tol::witness());
    let references = from.iter().map(|&[u, z]| {
        let (sin, cos) = off(p, u).sin_cos();
        let r = T::from_f64(1.5);
        Point3::new(cos * r, sin * r, off(p, z))
    });
    let read = |path| island.read(path, band);
    island.read_paths_from(references.collect(), FaceKey::default(), band, read).ok()?.ok()
}

const STILL: Off = (0.0, 0.0, 0.0);

#[test]
fn zz_rod() {
    let net = rod_loop();
    let pi = core::f64::consts::PI;
    let corner = |u: f64, z: f64| [(u, 0.0, 0.0), (z, 0.0, 0.0)];
    let outer = [corner(0.0, 3.0), corner(pi, 3.0), corner(pi, 0.0), corner(pi, -3.0), corner(0.0, -3.0), corner(0.0, 0.0)];
    for w in outer {
        let b = geom_core::k_stats::Bracket::open();
        let got = read_rod::<f64>(&net, 0.0, STILL, STILL, STILL, &[w]);
        let log = b.finish();
        eprintln!("ZZR {w:?} {got:?} open {:?}", log.escalations.iter().map(|e| (e.source.predicate, format!("{:?}", e.source.margin))).filter(|e| !format!("{e:?}").contains("PairWalk")).collect::<Vec<_>>());
    }
    let eps = Tol::witness().eps();
    let mut draw = Draw(0x1130_0001);
    let (mut tally, mut said) = (Tally::default(), std::collections::BTreeMap::new());
    let kept = core::cell::Cell::new(0);
    let n: usize = std::env::var("ZZ").map_or(600, |n| n.parse().unwrap());
    let (mut past, mut wrong_past) = (0, 0);
    let mut open = std::collections::BTreeMap::<String, usize>::new();
    let mut tell = std::collections::BTreeMap::<(String, bool), [usize; 2]>::new();
    for _ in 0..n {
        let near = [0.0, 0.3, 1.0, 3.0, 10.0, 30.0, 1e3, 1e5].map(|n| n * eps);
        let by = |draw: &mut Draw| (0.0, draw.pick(&near) * draw.pick(&[-1.0, 1.0]), draw.pick(&[0.0, 1.0, -1.0]));
        let (slid, turned, end) = (by(&mut draw), by(&mut draw), by(&mut draw));
        let end = if draw.pick(&[0, 1]) == 0 { STILL } else { end };
        let from: Vec<At> = (0..draw.pick(&[1usize, 2, 3, 4])).map(|_| draw.pick(&outer)).collect();
        let half = draw.pick(&[1e-5, 0.003, 0.02, 0.1, 0.4]) * eps;
        let was = tally.wrong; let before = tally.answered;
        let one = |w: At| {
            let b = geom_core::k_stats::Bracket::open();
            let got = read_rod::<f64>(&net, 0.0, slid, turned, end, &[w]);
            drop(b.finish());
            got.is_none()
        };
        if from.iter().any(|w| one(*w)) { kept.set(kept.get() + 1); }
        let over = Interval::from_bounds(-half, half);
        let lone = from.iter().any(|w| read_rod::<Interval>(&net, over, slid, turned, end, &[*w]).is_none());
        let mut answered = false;
        trial(
            &mut tally,
            (half, Tol::witness()),
            |p| {
                let got = read_rod::<Interval>(&net, p, slid, turned, end, &from);
                answered = got.is_some();
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| read_rod::<f64>(&net, p, slid, turned, end, &from),
            || format!("{slid:?} {turned:?} {end:?} {from:?} ±{half:e}"),
        );
        if answered { let e = tell.entry((format!("{:.3}", half / eps), lone)).or_default(); e[0] += 1; e[1] += tally.answered - before; }
        if answered {
            let b = geom_core::k_stats::Bracket::open();
            let got = read_rod::<Interval>(&net, over, slid, turned, end, &from);
            let log = b.finish();
            let mut names: Vec<String> = log.escalations.iter().map(|e| format!("{:?} {}", e.source.predicate.map(|p| p.name()), e.source.terminal_sliver)).collect();
            names.sort(); names.dedup();
            let of: Vec<String> = [-1.0, -0.6, -0.2, 0.1, 0.5, 1.0].map(|k| read_rod::<f64>(&net, k * half, slid, turned, end, &from)).iter().map(|m| if *m == got { "same".to_string() } else { format!("{m:?}") }).collect();
            let mut of = of; of.sort(); of.dedup();
            *open.entry(format!("lone kept {lone} members {of:?} open {names:?}")).or_insert(0usize) += 1;
        }
        if answered && lone { past += 1; if tally.wrong > was { wrong_past += 1; } }
    }
    for (k, n) in &open { eprintln!("ZZR open {n} {k}"); }
    eprintln!("ZZR half, a rung kept: answered, with nothing open {tell:?}");
    eprintln!("ZZR kept at a point {} past over a box {past} wrong {wrong_past} {said:?} {tally:?}", kept.get());
}
