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
use crate::stands::Strict;
use crate::test_support_fixtures::{self as fixtures, CylFrame, Stored};
use geom_core::test_support::RawEnds as _;
use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Band, Decide, Point2, Point3, Sign, Tol, Vec3};

fn band() -> Band {
    members::band(Tol::witness())
}

fn moved(draw: &mut Draw, at: f64) -> Off {
    draw.moved(at, Tol::witness())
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
        let half = draw.half(Tol::witness());
        trial(
            &mut tally,
            (half, Tol::witness()),
            |p| read(p, &verts),
            |p| read(p, &verts),
            || format!("{verts:?} ±{half:e}"),
        );
    }
    eprintln!("polygon: {tally:?}");
    tally.holds("ray_walk::on_boundary", 1000);
}

/// A wall's edges alone: a path read after them would refuse where an
/// undecided edge was dropped, and hide it.
#[test]
fn a_walls_edges_record_what_every_member_records() {
    use crate::region::Region as _;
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
    ) -> Option<bool> {
        let u = off(p, u);
        let at = Point3::new(u.cos(), u.sin(), off(p, z));
        crate::ruled_region::ruled_face_region(body, *face)
            .unwrap()
            .unwrap()
            .on_boundary(crate::ruled_region::RuledRegionRead::OnBoundary, at, band())
            .ok()
    }
    let (f, i) = (wall::<f64>(), wall::<geom_core::Interval>());
    let mut draw = Draw(0x1050_2002);
    let mut tally = Tally::default();
    for _ in 0..4_000 {
        let u = draw.pick(&[0.0, 0.7, 1.5]);
        let z = draw.pick(&[0.0, 0.5, 1.0]);
        let pose = (moved(&mut draw, u), moved(&mut draw, z));
        let half = draw.half(Tol::witness());
        trial(
            &mut tally,
            (half, Tol::witness()),
            |p| read(p, &i, pose),
            |p| read(p, &f, pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("wall: {tally:?}");
    tally.holds("Region::on_boundary", 500);
}

/// A solid's boundary pre-pass alone: a ray read after it would refuse where
/// an undecided face was dropped, and hide it. Poses stand often on a face
/// or an edge outright, which answers past a face whose carrier is read in
/// band.
#[test]
fn a_solids_boundary_pass_records_what_every_member_records() {
    fn read<T: Decide + AtRestPolicy>(p: T, body: &Body<T>, q: [Off; 3]) -> Option<String> {
        let [x, y, z] = q.map(|c| off(p, c));
        let sel = crate::SolidFaces::of_body(body).unwrap();
        let q = Point3::new(x, y, z);
        let mut query = crate::solid_contain::QueryFaces::of(&sel, band());
        crate::solid_contain::before_rays(&mut query, q, Tol::witness())
            .ok()
            .map(|at| at.map_or("Off".to_owned(), |at| format!("{at:?}")))
    }
    let unit = (0.0, 1.0);
    let brick = (
        fixtures::brick::<f64>(unit, unit, unit, Tol::witness()),
        fixtures::brick::<geom_core::Interval>(unit, unit, unit, Tol::witness()),
    );
    let (tally, said) = restated_trials(
        (0x1050_2003, 6_000),
        brick,
        |draw| {
            [(); 3].map(|()| {
                let at = draw.pick(&[0.0, 0.4, 1.0]);
                draw.held_or_moved(at, Tol::witness())
            })
        },
        read,
        read,
    );
    eprintln!("solid: {said:?} {tally:?}");
    tally.holds("before_rays", 500);
}

/// **What building a face's geometry decided is on no point's record**: a
/// spline face decides whether its chart closes, and which faces a query
/// builds is its route. The side is the whole record, whether the selection
/// reads every face or those near the point.
#[test]
fn a_spline_faces_chart_is_off_the_record_of_a_points_side() {
    use crate::solid_contain::{SolidContainment, point_in_solid_faces};
    let (body, _) = fixtures::domed_cube();
    let every = crate::SolidFaces::of_body(&body).unwrap();
    let indexed = crate::face_boxes::Indexed::fresh(&body, band());
    let at = Point3::new;
    for (q, side, sign) in [
        (at(0.0, 0.0, 0.0), SolidContainment::OnBoundary, Sign::Zero),
        (at(1.0, 1.0, 1.0), SolidContainment::OnBoundary, Sign::Zero),
        (at(0.4, 0.3, 1.01), SolidContainment::In, Strict::In.sign()),
        (at(0.4, 0.3, 9.0), SolidContainment::Out, Strict::Out.sign()),
    ] {
        for sel in [&every, indexed.faces().unwrap()] {
            let bracket = geom_core::k_stats::Bracket::open();
            let got = point_in_solid_faces(sel, q, band(), Tol::witness()).unwrap();
            let log = bracket.finish();
            let said: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
            let read = crate::SolidPointRead::Read.erased();
            assert_eq!((got, said), (side, vec![(read, sign)]), "{q:?}");
            assert!(log.escalations.is_empty(), "{q:?}");
        }
    }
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
        let half = draw.half(Tol::witness());
        trial(
            &mut tally,
            (half, Tol::witness()),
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
        let half = draw.half(Tol::witness());
        trial(
            &mut tally,
            (half, Tol::witness()),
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

/// **A complex read against a surface at every witness**
/// ([`crate::stands::ladder_agreeing`]): four corners of a brick about the
/// plane `x = 0`, the other four past it, and that no corner lies on the
/// other side is what is read.
#[test]
fn a_complexs_witnesses_answer_where_every_members_do() {
    use crate::stands::{LadderRefusal, Witness, ladder_agreeing};
    fn read<T: Decide + AtRestPolicy + geom_brep::ScalarLanes>(
        p: T,
        body: &Body<T>,
        at: [Off; 4],
    ) -> Option<String> {
        let to = at.map(|x| off(p, x));
        let body = restated(body.clone(), (Stored::Point, 7.0), &to);
        let faces: Vec<_> = body.faces().map(|(face, _)| face).collect();
        let probe = |q: Point3<T>| -> Result<Witness<Strict, _>, LadderRefusal> {
            let read = crate::validate::decide(
                crate::rows::TestRead::RayWalkOn,
                geom_core::Margin::of(q.x),
                band(),
            );
            Ok(match read {
                Ok(Sign::Positive) => Witness::Side(Strict::Out),
                Ok(Sign::Negative) => Witness::Side(Strict::In),
                Ok(Sign::Zero) => Witness::On,
                Err(e) => Witness::InBand(crate::PointInSolidError::Escalated {
                    face: faces[0],
                    diag: e.erased(),
                }),
            })
        };
        let said = ladder_agreeing(&body, &faces, band(), probe, |a, b| a == b).ok()?;
        (!matches!(said, crate::stands::Agreed::Undecided)).then(|| format!("{said:?}"))
    }
    let (span, wide) = ((7.0, 9.0), (0.0, 1.0));
    let brick = (
        fixtures::brick::<f64>(span, wide, wide, Tol::witness()),
        fixtures::brick::<geom_core::Interval>(span, wide, wide, Tol::witness()),
    );
    let (tally, said) = restated_trials(
        (0x1050_2009, 6_000),
        brick,
        |draw| [(); 4].map(|()| moved(draw, 0.0)),
        read,
        read,
    );
    eprintln!("witnesses: {said:?} {tally:?}");
    assert!(tally.answered > 500, "{tally:?}");
    // The verdicts are the witnesses' own, which no question asks yet.
    assert_eq!((tally.wrong, tally.refused), (0, 0), "{:?}", tally.shown);
}
