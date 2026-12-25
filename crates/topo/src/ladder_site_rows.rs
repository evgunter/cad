//! **Each ladder asked as one question, a box of it against its members**
//! ([`geom_core::test_support::members`]): the boundary pre-passes of a
//! polygon, a trimmed wall and a solid, a loop's plane and its one circle,
//! and two faces' common rim. A pose moves with one parameter; where a box
//! of it answers with no escalation, every member answers so and leaves that
//! record.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::cell::Cell;

use crate::Body;
use crate::props::AtRestPolicy;
use crate::rows::TestRead;
use crate::test_support_fixtures::{self as fixtures, CylFrame, Stored};
use geom_core::test_support::RawEnds as _;
use geom_core::test_support::members::{Draw, Tally, trial};
use geom_core::{Band, Decide, Point2, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// `at + c + k p`.
type Off = (f64, f64, f64);

fn off<T: Decide>(p: T, (at, c, k): Off) -> T {
    T::from_f64(at) + T::from_f64(c) + T::from_f64(k) * p
}

/// `at`, moved about the band, still or with the parameter.
fn moved(draw: &mut Draw, at: f64) -> Off {
    (
        at,
        draw.near(Tol::witness()),
        draw.pick(&[0.0, 0.0, 1.0, -1.0]),
    )
}

/// A box's half width: some of them hold members a reading decides and
/// members it reads in band, on one side of the band.
fn half(draw: &mut Draw) -> f64 {
    let eps = Tol::witness().eps();
    draw.pick(&[0.1 * eps, 0.6 * eps, 3.0 * eps, 10.0 * eps, 1e-6, 1e-4])
}

/// `body` with the `n`-th stored `value` of `arena` put at `to[n]`, and any
/// after the last left alone.
fn restated<T: Decide + AtRestPolicy>(
    mut body: Body<T>,
    (arena, value): (Stored, f64),
    to: &[T],
) -> Body<T> {
    let met = Cell::new(0);
    fixtures::restate_geometry(&mut body, |stored, x| {
        if stored != arena || x.lo() != value || x.hi() != value {
            return x;
        }
        let n = met.replace(met.get() + 1);
        to.get(n).copied().unwrap_or(x)
    });
    assert!(met.get() >= to.len(), "{} of {value}", met.get());
    body
}

#[test]
fn a_polygons_boundary_pass_records_what_every_member_records() {
    fn read<T: Decide>(p: T, verts: &[(Off, Off)]) -> Option<bool> {
        let at: Vec<_> = verts
            .iter()
            .map(|&(x, y)| Point2::new(off(p, x), off(p, y)))
            .collect();
        let q = Point2::new(T::zero(), T::zero());
        crate::ray_walk::on_boundary(
            TestRead::RayWalkOn,
            &at,
            q,
            &crate::rows::TEST_RAY_WALK,
            band(),
        )
        .ok()
    }
    let mut draw = Draw(0x1050_2001);
    let mut tally = Tally::default();
    for _ in 0..12_000 {
        let n = draw.pick(&[3usize, 4]);
        let verts: Vec<_> = (0..n)
            .map(|_| {
                let (x, y) =
                    draw.pick(&[(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.0, 0.0)]);
                (moved(&mut draw, x), moved(&mut draw, y))
            })
            .collect();
        let half = half(&mut draw);
        trial(
            &mut tally,
            half,
            |p| read(p, &verts),
            |p| read(p, &verts),
            || format!("{verts:?} ±{half:e}"),
        );
    }
    eprintln!("polygon: {tally:?}");
    tally.holds("ray_walk::on_boundary", 1000);
}

#[test]
fn a_walls_boundary_pass_records_what_every_member_records() {
    fn wall<T: Decide + AtRestPolicy>() -> (Body<T>, crate::FaceKey) {
        let mut body = Body::<T>::new();
        let frame = CylFrame::canonical(1.0);
        let face =
            fixtures::cyl_wall_sheet(&mut body, frame, (0.0, 1.5), (0.0, 1.0), Tol::witness());
        (body, face)
    }
    fn read<T: Decide + geom_brep::ScalarLanes>(
        p: T,
        (body, face): &(Body<T>, crate::FaceKey),
        (u, z): (Off, Off),
    ) -> Option<Option<bool>> {
        let u = off(p, u);
        let at = Point3::new(u.cos(), u.sin(), off(p, z));
        crate::ruled_region::ruled_face_region(body, *face)
            .unwrap()
            .unwrap()
            .contains(at, band())
            .ok()
    }
    let (f, i) = (wall::<f64>(), wall::<geom_core::Interval>());
    let mut draw = Draw(0x1050_2002);
    let mut tally = Tally::default();
    for _ in 0..1_000 {
        let u = draw.pick(&[0.0, 0.7, 1.5]);
        let z = draw.pick(&[0.0, 0.5, 1.0]);
        let pose = (moved(&mut draw, u), moved(&mut draw, z));
        let half = half(&mut draw);
        trial(
            &mut tally,
            half,
            |p| read(p, &i, pose),
            |p| read(p, &f, pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("wall: {tally:?}");
    tally.holds("Region::on_boundary", 300);
}

#[test]
fn a_solids_boundary_pass_records_what_every_member_records() {
    fn read<T: Decide + AtRestPolicy>(p: T, body: &Body<T>, q: [Off; 3]) -> Option<String> {
        let [x, y, z] = q.map(|c| off(p, c));
        crate::point_in_solid(body, Point3::new(x, y, z), band(), Tol::witness())
            .ok()
            .map(|at| format!("{at:?}"))
    }
    let unit = (0.0, 1.0);
    let f = fixtures::brick::<f64>(unit, unit, unit, Tol::witness());
    let i = fixtures::brick::<geom_core::Interval>(unit, unit, unit, Tol::witness());
    let mut draw = Draw(0x1050_2003);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..3_000 {
        // Often on a face or an edge outright, which answers past a face
        // whose carrier is read in band.
        let q = [(); 3].map(|()| {
            let at = draw.pick(&[0.0, 0.4, 1.0]);
            if draw.pick(&[true, false]) {
                (at, 0.0, 0.0)
            } else {
                moved(&mut draw, at)
            }
        });
        let half = half(&mut draw);
        trial(
            &mut tally,
            half,
            |p| {
                let got = read(p, &i, q);
                *said.entry(got.clone()).or_insert(0) += 1;
                got
            },
            |p| read(p, &f, q),
            || format!("{q:?} ±{half:e}"),
        );
    }
    eprintln!("solid: {said:?} {tally:?}");
    tally.holds("point_in_solid_faces", 500);
}

#[test]
fn a_loops_plane_records_what_every_member_records() {
    fn read<T: Decide + geom_brep::ScalarLanes>(
        p: T,
        (body, face): (&Body<T>, crate::FaceKey),
        (z, q): (Off, [Off; 3]),
    ) -> Option<String> {
        let lift = |v: Vec3<f64>| v.map(T::from_f64);
        let plane = geom::Frame::new(
            Point3::new(T::zero(), T::zero(), off(p, z)),
            lift(Vec3::unit_z()),
            lift(Vec3::unit_x()),
        );
        let [x, y, h] = q.map(|c| off(p, c));
        let outer = body.get_face(face).unwrap().outer;
        match crate::point_in_loop(body, outer, plane, Point3::new(x, y, h), band()) {
            Ok(at) => Some(format!("{at:?}")),
            // The question's no, which names no margin.
            Err(crate::PointInLoopError::OffPlane(_)) => Some("off".into()),
            Err(_) => None,
        }
    }
    let unit = (0.0, 1.0);
    let f = fixtures::brick::<f64>(unit, unit, unit, Tol::witness());
    let i = fixtures::brick::<geom_core::Interval>(unit, unit, unit, Tol::witness());
    let top = f
        .faces()
        .map(|(k, _)| k)
        .find(|&k| crate::face_normal::face_plane(&f, k).unwrap().normal.z > 0.5)
        .unwrap();
    let mut draw = Draw(0x1050_2004);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..6_000 {
        let z = moved(&mut draw, 1.0);
        let q = [0.4, 0.3, 1.0].map(|at| moved(&mut draw, at));
        let half = half(&mut draw);
        trial(
            &mut tally,
            half,
            |p| {
                let got = read(p, (&i, top), (z, q));
                *said.entry(got.clone()).or_insert(0) += 1;
                got
            },
            |p| read(p, (&f, top), (z, q)),
            || format!("{z:?} {q:?} ±{half:e}"),
        );
    }
    eprintln!("plane: {said:?} {tally:?}");
    tally.holds("certify_plane", 1000);
}

/// The trials of a site read off a body restated at each pose, `built` once
/// at each scalar.
fn restated_trials<B, I, P: Copy + core::fmt::Debug, O>(
    (seed, trials): (u64, usize),
    (f, i): (B, I),
    pose: impl Fn(&mut Draw) -> P,
    over: impl Fn(geom_core::Interval, &I, P) -> Option<O>,
    member: impl Fn(f64, &B, P) -> Option<O>,
) -> (Tally, std::collections::BTreeMap<String, usize>)
where
    O: PartialEq + core::fmt::Debug,
{
    let mut draw = Draw(seed);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..trials {
        let pose = pose(&mut draw);
        let half = half(&mut draw);
        trial(
            &mut tally,
            half,
            |p| {
                let got = over(p, &i, pose);
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| member(p, &f, pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    (tally, said)
}

/// A cone's cap, its one circle three arcs at `z = 1`.
fn cap<T: Decide + AtRestPolicy>(alpha: f64) -> (Body<T>, crate::FaceKey) {
    let tol = Tol::witness();
    let (mut body, wall) = fixtures::cone_cap_in::<T>(alpha, 1.0, tol);
    let (half, _) = body.edges().next().unwrap();
    let mid = T::from_f64(core::f64::consts::FRAC_PI_2);
    body.split_edge(half, mid, tol).unwrap();
    let cap = body.faces().map(|(k, _)| k).find(|&k| k != wall).unwrap();
    (body, cap)
}

#[test]
fn a_loops_one_circle_records_what_every_member_records() {
    let alpha = core::f64::consts::FRAC_PI_4;
    fn read<T: Decide + AtRestPolicy>(
        p: T,
        (body, cap): &(Body<T>, crate::FaceKey),
        arcs: [Off; 3],
    ) -> Option<bool> {
        let radius = core::f64::consts::FRAC_PI_4.tan();
        let to = arcs.map(|a| off(p, a));
        let body = restated(body.clone(), (Stored::Curve, radius), &to);
        let outer = body.get_face(*cap).unwrap().outer;
        crate::contain::loop_circle(body.cycle_loop(outer).unwrap(), band())
            .ok()
            .map(|one| one.is_some())
    }
    let (tally, said) = restated_trials(
        (0x1050_2005, 1_500),
        (cap::<f64>(alpha), cap::<geom_core::Interval>(alpha)),
        |draw| [(); 3].map(|()| moved(draw, alpha.tan())),
        read,
        read,
    );
    eprintln!("one circle: {said:?} {tally:?}");
    tally.holds("loop_circle", 300);
}

/// A drum's wall and its two rims, of radius 1.5.
fn drum<T: Decide + AtRestPolicy>() -> (Body<T>, crate::FaceKey) {
    let body = fixtures::seamed_drum::<T>(1.5, 1.0, Tol::witness());
    let is_wall = |k| {
        let surface = body.proven_face(k).expect_described();
        matches!(surface, geom::Surface::Cylinder { .. })
    };
    let wall = body.faces().map(|(k, _)| k).find(|&k| is_wall(k)).unwrap();
    (body, wall)
}

#[test]
fn two_faces_common_rim_records_what_every_member_records() {
    fn read<T: Decide + AtRestPolicy>(
        p: T,
        (drum, wall): &(Body<T>, crate::FaceKey),
        [a, b]: [[Off; 2]; 2],
    ) -> Option<bool> {
        // The stored 1.5s are one rim's radius, the strut's place and the
        // other rim's radius.
        let of = |[one, two]: [Off; 2]| {
            let to = [off(p, one), T::from_f64(1.5), off(p, two)];
            restated(drum.clone(), (Stored::Curve, 1.5), &to)
        };
        crate::rim_wedge::rim_exists(&of(a), *wall, &of(b), *wall, band()).ok()
    }
    let (tally, said) = restated_trials(
        (0x1050_2006, 1_500),
        (drum::<f64>(), drum::<geom_core::Interval>()),
        |draw| [(); 2].map(|()| [(); 2].map(|()| moved(draw, 1.5))),
        read,
        read,
    );
    eprintln!("rim: {said:?} {tally:?}");
    tally.holds("rim_exists", 300);
    // Some pose reads each way and some neither, so the band is reached.
    assert_eq!(said.len(), 3, "{said:?}");
}

/// Two caps of two cones on one axis, and their walls.
fn cones<T: Decide + AtRestPolicy>() -> (Body<T>, [crate::FaceKey; 2]) {
    let mut body = Body::<T>::new();
    let walls = [(); 2].map(|()| fixtures::cone_cap_into(&mut body, 0.5, 1.0, Tol::witness()));
    (body, walls)
}

#[test]
fn a_charts_nappe_records_what_every_member_records() {
    // Four corners at height one, two to a wall, each put at its own station.
    fn read<T: Decide + AtRestPolicy>(
        p: T,
        (body, walls): &(Body<T>, [crate::FaceKey; 2]),
        ends: [Off; 4],
    ) -> Option<crate::Nappe> {
        let to = ends.map(|z| off(p, z));
        let body = restated(body.clone(), (Stored::Point, 1.0), &to);
        crate::group_nappe(&body, walls, band()).ok()
    }
    let (tally, said) = restated_trials(
        (0x1050_2007, 6_000),
        (cones::<f64>(), cones::<geom_core::Interval>()),
        |draw| [(); 4].map(|()| moved(draw, 0.0)),
        read,
        read,
    );
    eprintln!("nappe: {said:?} {tally:?}");
    tally.holds("group_nappe", 200);
    assert_eq!(said.len(), 3, "{said:?}");
}

/// REVIEW ROWS.
mod review {
    use super::*;

    fn many(n: usize) -> usize {
        n * std::env::var("MULT").ok().and_then(|m| m.parse().ok()).unwrap_or(1)
    }

    /// A drum's whole boundary, about its rim, wall and caps.
    #[test]
    fn review_a_drums_boundary_pass() {
        fn read<T: Decide + AtRestPolicy>(p: T, b: &Body<T>, [r, u, z]: [Off; 3]) -> Option<String> {
            let (r, u, z) = (off(p, r), off(p, u), off(p, z));
            crate::point_in_solid(b, Point3::new(r * u.cos(), r * u.sin(), z), band(), Tol::witness())
                .ok()
                .map(|at| format!("{at:?}"))
        }
        let f = fixtures::seamed_drum::<f64>(1.5, 1.0, Tol::witness());
        let i = fixtures::seamed_drum::<geom_core::Interval>(1.5, 1.0, Tol::witness());
        let (tally, said) = restated_trials(
            (0x7777_0001, many(1_500)),
            (f, i),
            |draw| {
                let u = draw.pick(&[0.0, 0.7, 2.0]);
                [
                    if draw.pick(&[true, false]) { (1.5, 0.0, 0.0) } else { moved(draw, 1.5) },
                    moved(draw, u),
                    { let z = draw.pick(&[0.0, 0.5, 1.0]); if draw.pick(&[true, false]) { (z, 0.0, 0.0) } else { moved(draw, z) } },
                ]
            },
            read,
            read,
        );
        eprintln!("drum: {said:?} {tally:?}");
        tally.holds("drum", 100);
    }

    /// A brick whose width is the parameter: its points, carriers and planes.
    #[test]
    fn review_a_moving_bricks_boundary_pass() {
        fn read<T: Decide + AtRestPolicy>(p: T, b: &Body<T>, (w, q): (Off, [Off; 3])) -> Option<String> {
            let mut b = b.clone();
            let w = off(p, w);
            fixtures::restate_geometry(&mut b, |_, x| if x.lo() == 2.5 && x.hi() == 2.5 { w } else { x });
            let [x, y, z] = q.map(|c| off(p, c));
            crate::point_in_solid(&b, Point3::new(x, y, z), band(), Tol::witness())
                .ok()
                .map(|at| format!("{at:?}"))
        }
        let unit = (0.0, 1.0);
        let f = fixtures::brick::<f64>((0.0, 2.5), unit, unit, Tol::witness());
        let i = fixtures::brick::<geom_core::Interval>((0.0, 2.5), unit, unit, Tol::witness());
        let (tally, said) = restated_trials(
            (0x7777_0002, many(3_000)),
            (f, i),
            |draw| {
                let q = [2.5, 1.0, 1.0].map(|w: f64| {
                    let at = draw.pick(&[0.0, 0.4 * w, w, w]);
                    if draw.pick(&[true, false]) { (at, 0.0, 0.0) } else { moved(draw, at) }
                });
                (moved(draw, 2.5), q)
            },
            read,
            read,
        );
        eprintln!("moving brick: {said:?} {tally:?}");
        tally.holds("moving brick", 100);
    }

    /// An escalation beside an answer that is no `ringed_by`.
    #[test]
    fn review_an_escalation_stands_beside_a_solids_answer() {
        let unit = (0.0, 1.0);
        let f = fixtures::brick::<f64>(unit, unit, unit, Tol::witness());
        let eps = Tol::witness().eps();
        for q in [[5.0 * eps, 2.0, 0.5], [1.0 + 5.0 * eps, 2.0, 0.5], [0.5, 2.0, 5.0 * eps]] {
            let b = geom_core::k_stats::Bracket::open();
            let at = crate::point_in_solid(&f, Point3::new(q[0], q[1], q[2]), band(), Tol::witness());
            let log = b.finish();
            eprintln!("REVIEW beside: {q:?} {at:?} verdicts {:?} escalations {:?}", log.verdicts, log.escalations.len());
        }
    }

    /// A station that is no number, at `f64`: base kept it, the head aborts.
    #[test]
    fn review_a_poisoned_face_beside_a_decided_one() {
        let (body, walls) = cones::<f64>();
        for bad in [f64::NAN, f64::INFINITY] {
            let b = restated(body.clone(), (Stored::Point, 1.0), &[1.0, 1.0, bad, bad]);
            eprintln!("REVIEW poison {bad}: {:?}", crate::group_nappe(&b, &walls, band()));
        }
    }

    /// The solid's pre-pass alone, with no ray after it to refuse.
    #[test]
    fn review_a_solids_pre_pass_alone() {
        fn read<T: Decide + AtRestPolicy>(p: T, b: &Body<T>, q: [Off; 3]) -> Option<&'static str> {
            let [x, y, z] = q.map(|c| off(p, c));
            crate::solid_contain::review_before_rays(b, Point3::new(x, y, z), band(), Tol::witness())
        }
        let unit = (0.0, 1.0);
        let f = fixtures::brick::<f64>(unit, unit, unit, Tol::witness());
        let i = fixtures::brick::<geom_core::Interval>(unit, unit, unit, Tol::witness());
        let (tally, said) = restated_trials(
            (0x7777_0003, 6_000),
            (f, i),
            |draw| [(); 3].map(|()| {
                let at = draw.pick(&[0.0, 0.4, 1.0]);
                if draw.pick(&[true, false]) { (at, 0.0, 0.0) } else { moved(draw, at) }
            }),
            read,
            read,
        );
        eprintln!("pre-pass alone: {said:?} {tally:?}");
        tally.holds("pre-pass alone", 500);
    }

    /// A wall's edges alone, with no path after them to refuse.
    #[test]
    fn review_a_walls_edges_alone() {
        use crate::region::Region as _;
        fn wall<T: Decide + AtRestPolicy>() -> (Body<T>, crate::FaceKey) {
            let mut body = Body::<T>::new();
            let frame = CylFrame::canonical(1.0);
            let face = fixtures::cyl_wall_sheet(&mut body, frame, (0.0, 1.5), (0.0, 1.0), Tol::witness());
            (body, face)
        }
        fn read<T: Decide + geom_brep::ScalarLanes>(p: T, (body, face): &(Body<T>, crate::FaceKey), (u, z): (Off, Off)) -> Option<bool> {
            let u = off(p, u);
            let at = Point3::new(u.cos(), u.sin(), off(p, z));
            crate::ruled_region::ruled_face_region(body, *face).unwrap().unwrap()
                .on_boundary(crate::ruled_region::RuledRegionRead::OnBoundary, at, band()).ok()
        }
        let (tally, said) = restated_trials(
            (0x7777_0004, 4_000),
            (wall::<f64>(), wall::<geom_core::Interval>()),
            |draw| {
                let u = draw.pick(&[0.0, 0.7, 1.5]);
                let z = draw.pick(&[0.0, 0.5, 1.0]);
                (moved(draw, u), moved(draw, z))
            },
            read,
            read,
        );
        eprintln!("edges alone: {said:?} {tally:?}");
        tally.holds("edges alone", 500);
    }
}
