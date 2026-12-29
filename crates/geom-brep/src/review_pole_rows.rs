//! **Review draws for a pole's or an apex's side of a face**: loops that no
//! closed form reads (a sphere's rings as equal-semi ellipses), a cone's and a
//! spindle sheet's patches that pass their apex about the band's edges, and a
//! seam region whose member arcs pass either pole, each box against its
//! members.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom::{Curve3, Frame, SpindleSheet, Surface};
use geom_core::k_stats::Bracket;
use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Decide, Interval, Point3, Size, Tol, Vec3};

use super::{FaceLoop, Lies, Singularity, holds, locate, traversal_corners};
use crate::FaceSense;
use crate::props::{LoopEdge, seam_loops, sphere_region_material_sign};

type Edges<T> = Vec<LoopEdge<T>>;

fn frame<T: Decide>() -> Frame<T> {
    Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

fn ball<T: Decide>() -> Surface<T> {
    Surface::Sphere {
        frame: frame(),
        radius: geom::Radius::fixture(T::one(), Tol::witness()),
    }
}

fn kind<T>(lies: &Lies<T>) -> String {
    match lies {
        Lies::AtVertex { .. } => "vertex".into(),
        Lies::InsideEdge { .. } => "edge".into(),
        Lies::Interior => "in".into(),
        Lies::Outside => "out".into(),
    }
}

/// Every singular point's place, where each has one.
fn located<T: Decide>(s: &Surface<T>, loops: &[Edges<T>], along: bool) -> Option<Vec<String>> {
    let band = members::band(Tol::witness());
    let corners: Vec<_> = loops.iter().map(|l| traversal_corners(l)).collect();
    let views: Vec<FaceLoop<'_, T>> = (loops.iter().zip(&corners))
        .map(|(edges, corners)| FaceLoop { edges, corners })
        .collect();
    let images: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
    locate(s, &views, &images, FaceSense::of_same_sense(along), band)
        .iter()
        .map(|l| l.lies.as_ref().ok().map(kind))
        .collect()
}

fn held<T: Decide>(s: &Surface<T>, loops: &[Edges<T>], at: Singularity) -> Option<Vec<String>> {
    let band = members::band(Tol::witness());
    let images: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
    holds(s, &images, FaceSense::ALONG, at, band)
        .ok()
        .map(|h| vec![h.to_string()])
}

/// A circle of the unit sphere: angular radius, how far inside it the pole
/// lies, the way it leans, which pole, whether it runs forward, whether it is
/// cut in two at its point nearest the pole, and whether it is spelled as an
/// ellipse.
#[derive(Clone, Copy, Debug)]
struct Ring {
    wide: f64,
    inside: Off,
    way: f64,
    south: bool,
    left: bool,
    cut: bool,
    sampled: bool,
}

fn ring<T: Decide>(p: T, r: Ring) -> Edges<T> {
    let (sin, cos) = (T::from_f64(r.wide) - off(p, r.inside)).sin_cos();
    let way = T::from_f64(r.way);
    let out = Vec3::new(way.cos(), way.sin(), T::zero());
    let up = if r.south {
        -Vec3::unit_z()
    } else {
        Vec3::unit_z()
    };
    let axis = out * sin + up * cos;
    let round = up * sin - out * cos;
    let (rad, h) = T::from_f64(r.wide).sin_cos();
    let center = Point3::origin() + axis * h;
    let carrier = if r.sampled {
        Curve3::Ellipse(geom::Ellipse::new(
            Frame::new(center, axis, round),
            Size::fixture(rad),
            Size::fixture(rad),
        ))
    } else {
        Curve3::circle(center, axis, Size::fixture(rad), round)
    };
    let edge = |a: T, b: T, s, e| LoopEdge::hand_built(carrier.clone(), a, b, r.left, s, e);
    if r.cut {
        let two = vec![
            edge(T::zero(), T::pi(), 0, 1),
            edge(T::pi(), T::tau(), 1, 0),
        ];
        if r.left {
            two
        } else {
            two.into_iter().rev().collect()
        }
    } else {
        // Its vertex is a radian from the point nearest the pole.
        vec![edge(T::one(), T::one() + T::tau(), 0, 0)]
    }
}

fn near(draw: &mut Draw) -> f64 {
    let eps = Tol::witness().eps();
    let by = [0.0, 0.3, 0.97, 1.03, 5.0, 9.95, 10.05, 12.0, 30.0, 300.0].map(|n| n * eps);
    let near = draw.pick(&by);
    draw.pick(&[near, near, near, 0.1])
}

fn rings(draw: &mut Draw, sampled: &[bool]) -> Vec<Ring> {
    (0..draw.pick(&[1usize, 2, 2, 3]))
        .map(|_| Ring {
            wide: draw.pick(&[0.3, 0.8, 1.2, 1.5]),
            inside: (
                0.0,
                draw.pick(&[-1.0, 1.0]) * near(draw),
                draw.pick(&[0.0, 1.0, -1.0, 0.3]),
            ),
            way: draw.pick(&[0.0, 2.0, 4.0]),
            south: draw.pick(&[false, false, true]),
            left: draw.pick(&[true, true, false]),
            cut: draw.pick(&[true, false]),
            sampled: draw.pick(sampled),
        })
        .collect()
}

/// A patch of a cone or a sheet between two parallels, the upper one `gap`
/// from the axis, over a sector or all the way round (two loops then).
#[derive(Clone, Copy, Debug)]
struct Patch {
    gap: Off,
    low: f64,
    whole: bool,
    forward: bool,
    from: f64,
}

/// The sheet of major radius `R` and minor radius 1.
fn sheet<T: Decide>(major: f64) -> Surface<T> {
    Surface::Spindle {
        frame: frame(),
        sheet: SpindleSheet::fixture(T::from_f64(major), T::one(), Tol::witness()),
    }
}

fn patch<T: Decide>(p: T, major: Option<f64>, at: Patch) -> Vec<Edges<T>> {
    let gap = off(p, at.gap);
    let low = T::from_f64(at.low);
    // The height of the parallel of radius `rho` on the upper half.
    let height = |rho: T| match major {
        Some(major) => (T::one() - (rho - T::from_f64(major)).powi(2)).sqrt(),
        None => rho,
    };
    let round = |rho: T| {
        Curve3::circle(
            Point3::new(T::zero(), T::zero(), height(rho)),
            Vec3::unit_z(),
            Size::fixture(rho),
            Vec3::unit_x(),
        )
    };
    let (a, b) = (T::from_f64(at.from), T::from_f64(at.from + 1.5));
    if at.whole {
        let one = |rho, fwd| {
            vec![LoopEdge::hand_built(
                round(rho),
                T::zero(),
                T::tau(),
                fwd,
                0,
                0,
            )]
        };
        return vec![one(low, at.forward), one(gap, !at.forward)];
    }
    let side = |u: T| {
        let out = Vec3::new(u.cos(), u.sin(), T::zero());
        match major {
            Some(major) => {
                let c = Point3::origin() + out * T::from_f64(major);
                let t = |rho: T| height(rho).atan2(rho - T::from_f64(major));
                let along = out.cross(Vec3::unit_z());
                (
                    Curve3::circle(c, along, Size::fixture(T::one()), out),
                    t(low),
                    t(gap),
                )
            }
            None => {
                let dir = geom_core::UnitVec3::along(out + Vec3::unit_z());
                let t = |rho: T| rho * T::from_f64(2.0).sqrt();
                // A cone's sector climbs from its near parallel to its far one.
                (Curve3::line(Point3::origin(), dir), t(gap), t(low))
            }
        }
    };
    let (first, last) = if major.is_some() {
        (low, gap)
    } else {
        (gap, low)
    };
    let ((m1, s1, e1), (m0, s0, e0)) = (side(b), side(a));
    let mut edges = vec![
        LoopEdge::hand_built(round(first), a, b, true, 0, 1),
        LoopEdge::hand_built(m1, s1, e1, true, 1, 2),
        LoopEdge::hand_built(round(last), a, b, false, 2, 3),
        LoopEdge::hand_built(m0, s0, e0, false, 3, 0),
    ];
    if !at.forward {
        edges = (edges.into_iter().rev())
            .map(|e| {
                LoopEdge::hand_built(e.carrier.clone(), e.t0, e.t1, !e.forward, e.end, e.start)
            })
            .collect();
    }
    vec![edges]
}

fn cone<T: Decide>() -> Surface<T> {
    Surface::Cone(geom::Cone::at_apex(
        frame(),
        geom::ConeSlope::fixture_half_angle(T::pi() / T::from_f64(4.0)),
    ))
}

fn note(said: &mut BTreeMap<String, usize>, got: &Option<Vec<String>>) {
    *said.entry(format!("{got:?}")).or_insert(0) += 1;
}

fn count(n: usize) -> usize {
    std::env::var("REVIEW_COUNT").map_or(n, |c| c.parse().unwrap())
}

fn seed(n: u64) -> u64 {
    std::env::var("REVIEW_SEED").map_or(n, |c| c.parse().unwrap())
}

fn close(site: &str, tally: &Tally, said: &BTreeMap<String, usize>) {
    eprintln!("{site}: {said:?} {tally:?}");
}

fn ring_rows(site: &str, sampled: &[bool], n: usize, alone: bool) {
    let tol = Tol::witness();
    let mut draw = Draw(seed(0x1218_4001));
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..count(n) {
        let rings = rings(&mut draw, sampled);
        let half = draw.half(tol);
        let along = draw.pick(&[true, false]);
        // Alone, a pole is asked where every ring leans to the other.
        let far = if rings[0].south {
            Singularity::North
        } else {
            Singularity::South
        };
        if alone && rings.iter().any(|r| r.south != rings[0].south) {
            continue;
        }
        fn one<T: Decide>(
            p: T,
            r: &[Ring],
            along: bool,
            far: Option<Singularity>,
        ) -> Option<Vec<String>> {
            let loops: Vec<_> = r.iter().map(|&r| ring(p, r)).collect();
            match far {
                Some(far) => held(&ball(), &loops, far),
                None => located(&ball(), &loops, along),
            }
        }
        let far = alone.then_some(far);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = one(p, &rings, along, far);
                note(&mut said, &got);
                got
            },
            |p| one(p, &rings, along, far),
            || format!("{rings:?} {along} ±{half:e}"),
        );
    }
    close(site, &tally, &said);
    tally.holds_beside(site, 50);
}

#[test]
fn review_circles_place_both_poles() {
    ring_rows("circles, both poles", &[false], 3_000, false);
}

#[test]
fn review_sampled_rings_place_both_poles() {
    ring_rows(
        "sampled rings, both poles",
        &[true, true, false],
        400,
        false,
    );
}

#[test]
fn review_sampled_rings_leave_the_far_pole_alone() {
    ring_rows(
        "sampled rings, the far pole",
        &[true, true, false],
        400,
        true,
    );
}

fn patch_rows(site: &str, major: Option<f64>, n: usize, alone: bool) {
    let tol = Tol::witness();
    let mut draw = Draw(seed(0x1218_4002));
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..count(n) {
        let half = draw.half(tol);
        let gap = near(&mut draw).max(1.5 * half);
        let at = Patch {
            gap: (0.0, gap, draw.pick(&[0.0, 1.0, -1.0, 0.3])),
            low: draw.pick(&[0.2, 0.45]),
            whole: draw.pick(&[true, false]),
            forward: draw.pick(&[true, false]),
            from: draw.pick(&[0.0, 2.0, 5.0]),
        };
        if at.gap.1 == 0.0 || gap > 0.15 {
            continue;
        }
        fn one<T: Decide>(p: T, major: Option<f64>, at: Patch, alone: bool) -> Option<Vec<String>> {
            let s = major.map_or_else(cone, sheet);
            let loops = patch(p, major, at);
            if alone {
                held(&s, &loops, Singularity::SheetApexDown)
            } else {
                located(&s, &loops, true)
            }
        }
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = one(p, major, at, alone);
                note(&mut said, &got);
                got
            },
            |p| one(p, major, at, alone),
            || format!("{at:?} ±{half:e}"),
        );
    }
    close(site, &tally, &said);
    tally.holds_beside(site, 20);
}

#[test]
fn review_a_cones_patch_beside_its_apex() {
    patch_rows("cone", None, 300, false);
}

#[test]
fn review_an_apple_sheets_patch_places_both_apexes() {
    patch_rows("apple", Some(0.5), 200, false);
}

#[test]
fn review_an_apple_sheets_patch_leaves_the_far_apex_alone() {
    patch_rows("apple, far apex", Some(0.5), 200, true);
}

#[test]
fn review_a_lemon_sheets_patch_places_both_apexes() {
    patch_rows("lemon", Some(-0.3), 200, false);
}

/// The whole side a seam region is read on, not only whether one is.
fn sided<T: Decide>(p: T, bound: Ring, rings: &[Ring]) -> Option<String> {
    let band = members::band(Tol::witness());
    let edges: Vec<_> = rings.iter().map(|&r| ring(p, r)).collect();
    let loops: Vec<&[LoopEdge<T>]> = edges.iter().map(Vec::as_slice).collect();
    let bound = ring(p, bound);
    let region = seam_loops(&ball(), &[&bound], &loops, band).ok()?;
    let side = sphere_region_material_sign(&region, band).ok()?;
    Some(format!("{side:?}"))
}

#[test]
fn review_a_regions_side_by_either_pole() {
    let tol = Tol::witness();
    let mut draw = Draw(seed(0x1218_4003));
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..count(6_000) {
        let rings = rings(&mut draw, &[false]);
        let mut bound = self::rings(&mut draw, &[false])[0];
        if draw.pick(&[true, true, false]) {
            bound.inside.1 = draw.pick(&[-0.2, 0.2]);
        }
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = sided(p, bound, &rings);
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| sided(p, bound, &rings),
            || format!("{bound:?} {rings:?} ±{half:e}"),
        );
    }
    close("region", &tally, &said);
    tally.holds_beside("region", 500);
}

/// What a point reads, for a run on this branch and on main to be compared:
/// the answers, and beside them what the record holds.
#[test]
fn review_point_answers_and_records() {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut draw = Draw(seed(0x1218_4004));
    let (mut answers, mut records) = (DefaultHasher::new(), DefaultHasher::new());
    let mut said = BTreeMap::new();
    for _ in 0..count(4_000) {
        let some = rings(&mut draw, &[false, false, false, true]);
        let bound = rings(&mut draw, &[false])[0];
        let gap = near(&mut draw);
        let at = Patch {
            gap: (0.0, gap.clamp(1e-12, 0.15), 0.0),
            low: 0.2,
            whole: draw.pick(&[true, false]),
            forward: draw.pick(&[true, false]),
            from: draw.pick(&[0.0, 2.0, 5.0]),
        };
        let bracket = Bracket::open();
        let loops: Vec<_> = some.iter().map(|&r| ring(0.0, r)).collect();
        let band = members::band(Tol::witness());
        let images: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
        let asked = |at| format!("{:?}", holds(&ball(), &images, FaceSense::ALONG, at, band));
        let got = format!(
            "{:?} {} {} {:?} {:?} {:?} {:?}",
            located(&ball::<f64>(), &loops, true),
            asked(Singularity::North),
            asked(Singularity::South),
            sided(0.0, bound, &some),
            located(&cone(), &patch(0.0, None, at), true),
            located(&sheet(0.5), &patch(0.0, Some(0.5), at), true),
            located(&sheet(-0.3), &patch(0.0, Some(-0.3), at), true),
        );
        let log = bracket.finish();
        got.hash(&mut answers);
        format!("{:?} {:?}", log.verdicts, log.escalations).hash(&mut records);
        *said.entry(got.matches("None").count()).or_insert(0usize) += 1;
    }
    eprintln!(
        "point answers {:x}, records {:x}, by how many refuse {said:?}",
        answers.finish(),
        records.finish()
    );
}

/// What a loop whose walk does not read costs, asked of each point: a sheet's
/// rims at heights a box does not know.
#[test]
fn review_what_an_unread_walk_costs() {
    for (name, half) in [("wide", 0.45), ("middling", 1e-2), ("narrow", 1e-6)] {
        for whole in [true, false] {
            let at = Patch {
                gap: (0.0, 0.46, 1.0),
                low: 0.45,
                whole,
                forward: true,
                from: 0.0,
            };
            let p = Interval::from_bounds(-half, half);
            let loops = patch(p, Some(0.5), at);
            let bracket = Bracket::open();
            let start = std::time::Instant::now();
            let got = located(&sheet(0.5), &loops, true);
            let took = start.elapsed();
            let log = bracket.finish();
            eprintln!(
                "{name} whole {whole}: {got:?} in {took:?}, {} verdicts, {} escalations",
                log.verdicts.len(),
                log.escalations.len()
            );
        }
    }
    let twice = vec![LoopEdge::hand_built(
        ring(
            0.0,
            Ring {
                wide: 1.0,
                inside: (1.0, 0.0, 0.0),
                way: 0.0,
                south: false,
                left: true,
                cut: false,
                sampled: true,
            },
        )[0]
        .carrier
        .clone(),
        0.0,
        2.0 * core::f64::consts::TAU,
        true,
        0,
        0,
    )];
    let start = std::time::Instant::now();
    let got = located(&ball::<f64>(), &[twice], true);
    eprintln!("wound twice at a point: {got:?} in {:?}", start.elapsed());
}

/// **The second point asked through a kept walk**: what the walk left open is
/// on the first's reading alone where the walk was read. The second answers as
/// every member does all the same.
#[test]
fn review_the_second_point_through_a_kept_walk() {
    let tol = Tol::witness();
    let mut draw = Draw(seed(0x1218_4005));
    let (mut tally, mut quieter) = (Tally::default(), 0);
    for n in 0..count(300) {
        let half = draw.half(tol);
        let at = Patch {
            gap: (
                0.0,
                near(&mut draw).max(1.5 * half),
                draw.pick(&[0.0, 1.0, -1.0, 0.3]),
            ),
            low: 0.45,
            whole: draw.pick(&[true, false]),
            forward: draw.pick(&[true, false]),
            from: draw.pick(&[0.0, 2.0]),
        };
        let some = rings(&mut draw, &[true]);
        let flip = draw.pick(&[true, false]);
        if at.gap.1 > 0.15 {
            continue;
        }
        fn one<T: Decide>(
            p: T,
            n: usize,
            at: Patch,
            some: &[Ring],
            flip: bool,
        ) -> (Option<Vec<String>>, bool) {
            let (s, loops) = if n % 2 == 0 {
                (sheet(0.5), patch(p, Some(0.5), at))
            } else {
                (ball(), some.iter().map(|&r| ring(p, r)).collect())
            };
            let images: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
            let chart = super::ChartInverse::of(&s).ok().unwrap();
            let points = super::singular_points(&s);
            let band = members::band(Tol::witness());
            let mut sides = super::Sides::new(&s, &chart, &points, &images, band);
            let (a, b) = if flip {
                (points[1], points[0])
            } else {
                (points[0], points[1])
            };
            let (first, log) =
                geom_core::k_stats::detached(|| sides.holds(a.0, a.1, FaceSense::ALONG));
            let opened = first.is_ok() && !log.recorded().escalations.is_empty();
            if std::env::var_os("REVIEW_APART").is_none() {
                geom_core::k_stats::splice(log);
            }
            (
                sides
                    .holds(b.0, b.1, FaceSense::ALONG)
                    .ok()
                    .map(|h| vec![h.to_string()]),
                opened,
            )
        }
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let (got, opened) = one(p, n, at, &some, flip);
                quieter += usize::from(got.is_some() && opened);
                got
            },
            |p| one(p, n, at, &some, flip).0,
            || format!("{n} {at:?} {some:?} {flip} ±{half:e}"),
        );
    }
    eprintln!("second point: first answered beside an open reading {quieter} times, {tally:?}");
}
