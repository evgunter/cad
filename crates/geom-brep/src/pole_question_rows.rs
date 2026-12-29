//! **What a sphere's loops say of its poles, a box against its members**:
//! whether a pole lies on the face's side of every loop ([`super::holds`]), and
//! which side of its boundary a seam region is on, read at a pole that some
//! member's arc holds ([`crate::props::sphere_region_material_sign`]). Each
//! loop is a whole circle that passes the north pole about the band's edges.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom::{Curve3, Frame, SpindleSheet, Surface};
use geom_core::k_stats::Bracket;
use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Decide, Interval, Point3, Real, Size, Tol, Vec3};

use super::{ChartInverse, Sides, Singularity, holds, singular_points};
use crate::FaceSense;
use crate::props::{LoopEdge, MaterialSign, seam_loops, sphere_region_material_sign};

/// A circle of the unit sphere: its angular radius, how far inside it the north
/// pole lies, the way round the pole its axis leans, and whether it runs with
/// the pole's cap on the left.
type Ring = (f64, Off, f64, bool);

fn ring<T: Decide>(p: T, (wide, inside, way, left): Ring) -> [LoopEdge<T>; 1] {
    let (sin, cos) = (T::from_f64(wide) - off(p, inside)).sin_cos();
    let way = T::from_f64(way);
    let out = Vec3::new(way.cos(), way.sin(), T::zero());
    let axis = out * sin + Vec3::unit_z() * cos;
    let round = out * cos - Vec3::unit_z() * sin;
    let (r, h) = T::from_f64(wide).sin_cos();
    let circle = Curve3::circle(Point3::origin() + axis * h, axis, Size::fixture(r), round);
    [LoopEdge::hand_built(
        circle,
        T::zero(),
        T::tau(),
        left,
        0,
        0,
    )]
}

fn ball<T: Decide>() -> Surface<T> {
    Surface::Sphere {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(T::one(), Tol::witness()),
    }
}

/// Whether the north pole is on the left of every ring.
fn held<T: Decide>(p: T, rings: &[Ring]) -> Option<bool> {
    let edges: Vec<_> = rings.iter().map(|&one| ring(p, one)).collect();
    let loops: Vec<&[LoopEdge<T>]> = edges.iter().map(|one| &one[..]).collect();
    let band = members::band(Tol::witness());
    holds(&ball(), &loops, FaceSense::ALONG, Singularity::North, band).ok()
}

/// The side of the region past the equator, read at the north pole where a
/// member's ring passes through it, and unread by the boundary where none does.
fn region_side<T: Decide>(p: T, rings: &[Ring]) -> Option<MaterialSign> {
    let edges: Vec<_> = rings.iter().map(|&one| ring(p, one)).collect();
    let loops: Vec<&[LoopEdge<T>]> = edges.iter().map(|one| &one[..]).collect();
    // About the pole: it lies a quarter turn inside.
    let quarter = core::f64::consts::FRAC_PI_2;
    let equator = ring(p, (quarter, (quarter, 0.0, 0.0), 0.0, true));
    let band = members::band(Tol::witness());
    let region = seam_loops(&ball(), &[&equator], &loops, band).ok()?;
    sphere_region_material_sign(&region, band).ok()
}

/// `count` poses of one to three rings against their members, each with the
/// pole's cap on its left or, `either_way`, on either side.
fn run<A: PartialEq + core::fmt::Debug>(
    (site, seed, count): (&str, u64, usize),
    either_way: bool,
    over: impl Fn(Interval, &[Ring]) -> Option<A>,
    point: impl Fn(f64, &[Ring]) -> Option<A>,
) -> Tally {
    let tol = Tol::witness();
    let mut draw = Draw(seed);
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..count {
        let rings: Vec<Ring> = (0..draw.pick(&[1usize, 2, 3]))
            .map(|_| {
                let by = [0.0, 0.3, 0.97, 1.03, 5.0, 9.95, 10.05, 30.0].map(|n| n * tol.eps());
                let near = draw.pick(&by);
                let by = draw.pick(&[near, near, near, 0.1]);
                let sign = draw.pick(&[-1.0, 1.0]);
                let inside = (0.0, sign * by, draw.pick(&[0.0, 1.0, -1.0]));
                let left = !either_way || draw.pick(&[true, true, false]);
                (
                    draw.pick(&[0.3, 0.8, 1.2]),
                    inside,
                    draw.pick(&[0.0, 2.0, 4.0]),
                    left,
                )
            })
            .collect();
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = over(p, &rings);
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| point(p, &rings),
            || format!("{rings:?} ±{half:e}"),
        );
    }
    eprintln!("{site}: {said:?} {tally:?}");
    tally
}

#[test]
fn a_poles_side_of_every_loop_records_what_every_member_records() {
    let tally = run(("pole in face", 0x1126_4001, 4_000), true, held, held);
    tally.holds_beside("holds", 500);
}

#[test]
fn a_regions_side_by_a_held_pole_records_what_every_member_records() {
    let tally = run(
        ("pole held", 0x1126_4002, 4_000),
        false,
        region_side,
        region_side,
    );
    tally.holds_beside("sphere_region_material_sign", 500);
}

/// A patch of an apple sheet between two parallels, the upper `gap` from the
/// axis: the lower's radius, whether the parallels run whole (two loops then),
/// which way they run, and where a sector starts.
type Patch = (Off, f64, bool, bool, f64);

/// The apple sheet of ring radius 0.5 and tube radius 1.
fn apple<T: Decide>() -> Surface<T> {
    Surface::Spindle {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        sheet: SpindleSheet::fixture(T::from_f64(0.5), T::one(), Tol::witness()),
    }
}

fn patch<T: Decide>(p: T, (gap, low, whole, forward, from): Patch) -> Vec<Vec<LoopEdge<T>>> {
    let (gap, low, ring) = (off(p, gap), T::from_f64(low), T::from_f64(0.5));
    let height = |rho: T| (T::one() - (rho - ring).powi(2)).sqrt();
    let round = |rho: T| {
        let center = Point3::new(T::zero(), T::zero(), height(rho));
        Curve3::circle(center, Vec3::unit_z(), Size::fixture(rho), Vec3::unit_x())
    };
    let edge =
        |carrier, (t0, t1), way, start, end| LoopEdge::hand_built(carrier, t0, t1, way, start, end);
    if whole {
        let turn = (T::zero(), T::tau());
        return vec![
            vec![edge(round(low), turn, forward, 0, 0)],
            vec![edge(round(gap), turn, !forward, 0, 0)],
        ];
    }
    let meridian = |u: T| {
        let out = Vec3::new(u.cos(), u.sin(), T::zero());
        let along = out.cross(Vec3::unit_z());
        Curve3::circle(
            Point3::origin() + out * ring,
            along,
            Size::fixture(T::one()),
            out,
        )
    };
    let sector = (T::from_f64(from), T::from_f64(from + 1.5));
    let climb = (height(low).atan2(low - ring), height(gap).atan2(gap - ring));
    let mut edges = vec![
        edge(round(low), sector, true, 0, 1),
        edge(meridian(sector.1), climb, true, 1, 2),
        edge(round(gap), sector, false, 2, 3),
        edge(meridian(sector.0), climb, false, 3, 0),
    ];
    if !forward {
        edges = (edges.into_iter().rev())
            .map(|e| edge(e.carrier.clone(), (e.t0, e.t1), !e.forward, e.end, e.start))
            .collect();
    }
    vec![edges]
}

/// Whether the patch holds each apex of its sheet, asked of one [`Sides`] on
/// one record, as [`super::locate`] asks them.
fn apexes_held<T: Decide>(p: T, at: Patch) -> Option<Vec<bool>> {
    let (sheet, edges) = (apple(), patch(p, at));
    let loops: Vec<&[LoopEdge<T>]> = edges.iter().map(Vec::as_slice).collect();
    let chart = ChartInverse::of(&sheet).ok()?;
    let points = singular_points(&sheet);
    let band = members::band(Tol::witness());
    let mut sides = Sides::new(&sheet, &chart, &points, &loops, band);
    let held: Vec<_> = (points.iter())
        .map(|&(which, x)| sides.holds(which, x, FaceSense::ALONG).ok())
        .collect();
    held.into_iter().collect()
}

/// **The sides that a walk reads**, no closed form reading a sheet's loops: a
/// patch whose upper parallel passes one apex about the band's edges, asked of
/// both.
#[test]
fn a_sheets_patch_records_of_its_apexes_what_every_member_records() {
    let tol = Tol::witness();
    let mut draw = Draw(0x1218_4002);
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..150 {
        let half = draw.half(tol);
        let by = [0.3, 0.97, 1.03, 5.0, 9.95, 10.05, 12.0, 30.0, 300.0].map(|n| n * tol.eps());
        let near = draw.pick(&by);
        // Off the axis at every member, where a parallel has a radius.
        let gap = draw.pick(&[near, near, near, 0.1]).max(1.5 * half);
        let at = (
            (0.0, gap, draw.pick(&[0.0, 1.0, -1.0, 0.3])),
            draw.pick(&[0.2, 0.45]),
            draw.pick(&[true, false]),
            draw.pick(&[true, false]),
            draw.pick(&[0.0, 2.0, 5.0]),
        );
        // A wider box leaves the walk unread, at seconds a pose.
        if half > 1e-4 {
            continue;
        }
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = apexes_held(p, at);
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| apexes_held(p, at),
            || format!("{at:?} ±{half:e}"),
        );
    }
    eprintln!("apexes in face: {said:?} {tally:?}");
    tally.holds_beside("holds, by a walk", 25);
}

/// **A loop that leaves a pole outside answers past one in band of it**, the
/// pin of [`super::Sides::holds`]'s ladder.
#[test]
fn a_loop_that_leaves_a_pole_outside_answers_past_one_in_band() {
    let band = members::band(Tol::witness());
    let gap = f64::midpoint(band.zero(), band.escalate());
    let by = |inside: f64| (0.8, (inside, 0.0, 0.0), 0.0, true);
    assert_eq!(held(0.0, &[by(gap)]), None, "in band alone");
    assert_eq!(held(0.0, &[by(gap), by(-0.1)]), Some(false));
    assert_eq!(held(0.0, &[by(gap), by(0.1)]), None, "inside the other");
}

/// **A walk left undecided is on the question of each point that asks it**: a
/// spindle sheet's parallel at a height that a wide box does not know, asked of
/// one apex and then of the other. A guard: only [`super::locate`] asks two
/// points of one [`Sides`], and at `f64`. Red where the first asking keeps the
/// walk unread, and the second has no trace of why.
#[test]
fn an_undecided_walk_is_on_each_points_question() {
    let tol = Tol::witness();
    let sheet = Surface::Spindle {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        sheet: SpindleSheet::fixture(Interval::from_f64(-0.5), Interval::from_f64(1.0), tol),
    };
    let wide = Interval::from_bounds(-0.45, 0.45);
    let rim = Curve3::circle(
        Point3::new(wide, Interval::from_f64(0.0), Interval::from_f64(0.0)),
        Vec3::unit_z(),
        Size::fixture(Interval::from_f64(0.5)),
        Vec3::unit_x(),
    );
    let rim = [LoopEdge::hand_built(
        rim,
        Interval::from_f64(0.0),
        Interval::tau(),
        true,
        0,
        0,
    )];
    let loops: [&[LoopEdge<Interval>]; 1] = [&rim];
    let chart = ChartInverse::of(&sheet).ok().unwrap();
    let points = singular_points(&sheet);
    assert_eq!(points.len(), 2);
    let mut sides = Sides::new(&sheet, &chart, &points, &loops, members::band(tol));
    let open: Vec<_> = points
        .iter()
        .map(|&(which, x)| {
            let bracket = Bracket::open();
            let read = sides.holds(which, x, FaceSense::ALONG);
            (read.is_err(), bracket.finish().escalations.len())
        })
        .collect();
    assert_eq!(open, [(true, 1), (true, 1)]);
}
