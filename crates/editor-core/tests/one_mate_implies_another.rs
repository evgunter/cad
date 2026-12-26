//! **What one mate allows, and whether another holds everywhere in it**
//! ([`editor_core::mate::mate_holds`], [`editor_core::mate::mate_implies`]):
//! the two questions an offer to drop a mate, or to replace two by one,
//! asks. Judged against poses sampled here from each kind's own motions
//! and against the two poses carried and compared, never off the coset
//! table the doors read.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::PoseValue;
use editor_core::mate::{mate_holds, mate_implies};
use editor_core::pose::FlagLine;
use geom_core::linalg::{Affine3, Point3, UnitVec3, Vec3};
use geom_core::running::{SHORT_CHAIN_ULPS, UNIT_ROUNDOFF};
use geom_core::tolerance::session_box_reach_from;
use geom_core::{Band, RigidMotion, Tol};

type Pose = PoseValue<f64>;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("a band")
}

fn unit(x: f64, y: f64, z: f64) -> UnitVec3<f64> {
    UnitVec3::new(
        Vec3::new(x, y, z),
        geom_core::test_support::StandIn::Reading,
        band(),
    )
    .expect("a direction")
}

fn turn(about: Point3<f64>, axis: UnitVec3<f64>, by: f64) -> RigidMotion<f64> {
    RigidMotion::rotation_about_axis(about, axis, by).expect("a turn")
}

fn slide(v: Vec3<f64>) -> RigidMotion<f64> {
    RigidMotion::translation(v).expect("a slide")
}

/// The flag of the frame `at`.
fn flagged(at: RigidMotion<f64>) -> Pose {
    PoseValue::Flag(FlagLine::through(at).expect("a flag"))
}

/// `pose` carried by `x`.
fn carried(x: RigidMotion<f64>, pose: &Pose) -> Pose {
    match *pose {
        PoseValue::Point { position } => PoseValue::Point {
            position: x.transform_point(position),
        },
        PoseValue::Direction { dir } => PoseValue::Direction { dir: x.turn(dir) },
        PoseValue::Axis(line) => {
            PoseValue::axis_through(x.transform_point(line.foot()), x.turn(line.dir()))
        }
        PoseValue::Plane { normal, offset } => {
            let foot = x.transform_point(Point3::origin() + normal.get() * offset);
            let normal = x.turn(normal);
            PoseValue::Plane {
                normal,
                offset: normal.get().dot(foot - Point3::origin()),
            }
        }
        PoseValue::Pivot { point, dir } => PoseValue::Pivot {
            point: x.transform_point(point),
            dir: x.turn(dir),
        },
        PoseValue::Flag(f) => flagged(x.compose(f.frame()).expect("a frame")),
        PoseValue::Frame(frame) => PoseValue::Frame(x.compose(frame).expect("a frame")),
    }
}

/// Whether two poses of one kind are one pose.
fn same(a: &Pose, b: &Pose) -> bool {
    let near = |off: f64| off.abs() < 1e-9;
    match (a, b) {
        (PoseValue::Point { position: a }, PoseValue::Point { position: b }) => {
            near((*a - *b).norm())
        }
        (PoseValue::Direction { dir: a }, PoseValue::Direction { dir: b }) => {
            near((a.get() - b.get()).norm())
        }
        (PoseValue::Axis(a), PoseValue::Axis(b)) => {
            near((a.dir().get() - b.dir().get()).norm()) && near((a.foot() - b.foot()).norm())
        }
        (
            PoseValue::Plane {
                normal: a,
                offset: c,
            },
            PoseValue::Plane {
                normal: b,
                offset: d,
            },
        ) => near((a.get() - b.get()).norm()) && near(c - d),
        (PoseValue::Pivot { point: a, dir: d }, PoseValue::Pivot { point: b, dir: e }) => {
            near((*a - *b).norm()) && near((d.get() - e.get()).norm())
        }
        (PoseValue::Flag(a), PoseValue::Flag(b)) => {
            near((a.line().dir().get() - b.line().dir().get()).norm())
                && near((a.normal().get() - b.normal().get()).norm())
                && near((a.line().foot() - b.line().foot()).norm())
        }
        (PoseValue::Frame(a), PoseValue::Frame(b)) => {
            near((a.linear().c0 - b.linear().c0).norm())
                && near((a.linear().c2 - b.linear().c2).norm())
                && near((a.origin() - b.origin()).norm())
        }
        _ => false,
    }
}

/// Motions that keep the target pose `to`, spread over every one of its
/// freedoms.
fn keeping(to: &Pose) -> Vec<RigidMotion<f64>> {
    let o = Point3::origin();
    let axes = [
        unit(1.0, 0.0, 0.0),
        unit(0.0, 1.0, 0.0),
        unit(0.0, 0.0, 1.0),
    ];
    let (turns, slides) = match *to {
        PoseValue::Point { position } => (axes.map(|a| (position, a)).to_vec(), Vec::new()),
        PoseValue::Direction { dir } => (vec![(o, dir)], axes.map(|a| a.get()).to_vec()),
        PoseValue::Axis(line) => (vec![(line.foot(), line.dir())], vec![line.dir().get()]),
        PoseValue::Plane { normal, .. } => {
            let n = normal.get();
            let across = axes.map(|a| a.get() - n * n.dot(a.get())).to_vec();
            (vec![(o, normal)], across)
        }
        PoseValue::Pivot { point, dir } => (vec![(point, dir)], Vec::new()),
        PoseValue::Flag(f) => (Vec::new(), vec![f.line().dir().get()]),
        PoseValue::Frame(_) => (Vec::new(), Vec::new()),
    };
    let mut out = vec![RigidMotion::identity()];
    out.extend(turns.into_iter().map(|(p, d)| turn(p, d, 0.7)));
    out.extend(slides.into_iter().map(|v| slide(v * 0.03)));
    out
}

/// A copy standing turned and off the origin.
fn stands() -> RigidMotion<f64> {
    slide(Vec3::new(0.3, -0.2, 0.1))
        .compose(turn(Point3::new(0.1, 0.0, 0.2), unit(1.0, 2.0, -1.0), 0.9))
        .expect("a pose")
}

/// Poses on one line, on it and off it, square to it and not, of every
/// kind, each said in the copy's coordinates.
fn poses() -> Vec<Pose> {
    let z = unit(0.0, 0.0, 1.0);
    let tilted = unit(0.0, 0.6, 0.8);
    let on = Point3::new(0.02, 0.01, 0.05);
    let off = Point3::new(0.05, 0.01, 0.0);
    vec![
        PoseValue::Direction { dir: z },
        PoseValue::Direction { dir: tilted },
        PoseValue::axis_through(on, z),
        PoseValue::axis_through(off, z),
        PoseValue::axis_through(on, tilted),
        PoseValue::Plane {
            normal: z,
            offset: 0.05,
        },
        PoseValue::Plane {
            normal: tilted,
            offset: 0.05,
        },
        PoseValue::Point { position: on },
        PoseValue::Point { position: off },
        PoseValue::Pivot { point: on, dir: z },
        PoseValue::Pivot {
            point: off,
            dir: tilted,
        },
        flagged(RigidMotion::aimed(on, z).expect("a frame")),
        flagged(RigidMotion::aimed(off, tilted).expect("a frame")),
        PoseValue::Frame(RigidMotion::aimed(on, z).expect("a frame")),
        PoseValue::Frame(RigidMotion::aimed(off, tilted).expect("a frame")),
    ]
}

/// Poses that miss `to` by more than the tolerance: one turned, one
/// moved.
fn missing(to: &Pose) -> Vec<Pose> {
    [
        turn(Point3::new(0.4, 0.3, 0.0), unit(1.0, 0.5, 0.25), 1e-3),
        slide(Vec3::new(1e-4, 2e-4, 3e-4)),
    ]
    .into_iter()
    .map(|by| carried(by, to))
    .filter(|moved| !same(moved, to))
    .collect()
}

/// **A mate implies another exactly where every pose it allows holds the
/// other**, over every pair of kinds, agreeing and missing.
#[test]
fn a_mate_implies_another_exactly_where_all_its_poses_hold_it() {
    let at = stands();
    let mut said = [0_usize; 2];
    for on in poses() {
        let to = carried(at, &on);
        let allowed: Vec<RigidMotion<f64>> = keeping(&to)
            .into_iter()
            .map(|by| by.compose(at).expect("a pose"))
            .collect();
        for x in &allowed {
            assert!(same(&carried(*x, &on), &to), "premise: {on:?} kept");
        }
        for other in poses() {
            let agrees = carried(at, &other);
            for other_to in missing(&agrees).into_iter().chain([agrees]) {
                let everywhere = allowed
                    .iter()
                    .all(|x| same(&carried(*x, &other), &other_to));
                let implied = mate_implies((&on, &to), (&other, &other_to), band());
                assert_eq!(
                    implied,
                    Some(everywhere),
                    "{on:?} beside {other:?} on {other_to:?}"
                );
                said[usize::from(everywhere)] += 1;
                for x in &allowed {
                    let holds = mate_holds((&other, &other_to), &x.to_affine(), band());
                    let wants = same(&carried(*x, &other), &other_to);
                    assert_eq!(holds, Some(wants), "{other:?} on {other_to:?} at {x:?}");
                }
            }
        }
    }
    assert!(
        said.iter().all(|&n| n > 20),
        "premise: both answers met: {said:?}"
    );
}

/// **A sense against the copy's is held by nothing that keeps it**: a
/// direction, an axis, a pivot and a plane, each turned round.
#[test]
fn a_mate_turned_round_is_not_implied() {
    let at = stands();
    let reversed = |pose: &Pose| match *pose {
        PoseValue::Direction { dir } => Some(PoseValue::Direction {
            dir: dir.reversed(),
        }),
        PoseValue::Axis(line) => Some(PoseValue::axis_through(line.foot(), line.dir().reversed())),
        PoseValue::Plane { normal, offset } => Some(PoseValue::Plane {
            normal: normal.reversed(),
            offset: -offset,
        }),
        PoseValue::Pivot { point, dir } => Some(PoseValue::Pivot {
            point,
            dir: dir.reversed(),
        }),
        PoseValue::Point { .. } | PoseValue::Flag(_) | PoseValue::Frame(_) => None,
    };
    for on in poses() {
        let to = carried(at, &on);
        let Some(round) = reversed(&to) else { continue };
        assert_eq!(mate_implies((&on, &to), (&on, &round), band()), Some(false));
        let map: Affine3<f64> = at.to_affine();
        assert_eq!(mate_holds((&on, &round), &map, band()), Some(false));
        assert_eq!(mate_holds((&on, &to), &map, band()), Some(true));
    }
}

/// The length a turn is judged over: the session box's diameter.
fn arm() -> f64 {
    session_box_reach_from(session_box_reach_from(0.0))
}

/// How far apart two poses of one kind stand, as the greatest move of
/// what they say within the session box.
fn apart(a: &Pose, b: &Pose) -> f64 {
    let turned = |a: UnitVec3<f64>, b: UnitVec3<f64>| {
        let (a, b) = (a.get(), b.get());
        let sine = a.cross(b).norm();
        arm() * if a.dot(b) > 0.0 { sine } else { 2.0 - sine }
    };
    match (a, b) {
        (PoseValue::Point { position: a }, PoseValue::Point { position: b }) => (*a - *b).norm(),
        (PoseValue::Direction { dir: a }, PoseValue::Direction { dir: b }) => turned(*a, *b),
        (PoseValue::Axis(a), PoseValue::Axis(b)) => {
            turned(a.dir(), b.dir()).max((a.foot() - b.foot()).norm())
        }
        (
            PoseValue::Plane {
                normal: a,
                offset: c,
            },
            PoseValue::Plane {
                normal: b,
                offset: d,
            },
        ) => turned(*a, *b).max((c - d).abs()),
        (PoseValue::Pivot { point: a, dir: d }, PoseValue::Pivot { point: b, dir: e }) => {
            turned(*d, *e).max((*a - *b).norm())
        }
        (PoseValue::Flag(a), PoseValue::Flag(b)) => turned(a.line().dir(), b.line().dir())
            .max(turned(a.normal(), b.normal()))
            .max((a.line().foot() - b.line().foot()).norm()),
        (PoseValue::Frame(a), PoseValue::Frame(b)) => turned(a.u(), b.u())
            .max(turned(a.w(), b.w()))
            .max((a.origin() - b.origin()).norm()),
        _ => f64::INFINITY,
    }
}

/// A small generator, so the rows are the same on every run.
struct Dice(u64);

impl Dice {
    /// In `-1..1`.
    fn roll(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        #[allow(clippy::cast_precision_loss)]
        let unit = (self.0 >> 11) as f64 / (1_u64 << 53) as f64;
        2.0 * unit - 1.0
    }
    fn of(&mut self, n: usize) -> usize {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let at = ((self.roll() + 1.0) / 2.0 * 1e6) as usize;
        at % n
    }
    fn unit(&mut self) -> UnitVec3<f64> {
        unit(self.roll(), self.roll() + 1.5, self.roll())
    }
}

/// One of `to`'s own motions, by amounts of its own: a turn and a slide
/// reach every one of them.
fn wander(to: &Pose, dice: &mut Dice) -> RigidMotion<f64> {
    let o = Point3::origin();
    let by = 3.0 * dice.roll();
    let far = 0.5 * dice.roll();
    let any = dice.unit();
    match *to {
        PoseValue::Point { position } => turn(position, any, by),
        PoseValue::Direction { dir } => slide(any.get() * far).compose(turn(o, dir, by)).unwrap(),
        PoseValue::Axis(line) => slide(line.dir().get() * far)
            .compose(turn(line.foot(), line.dir(), by))
            .unwrap(),
        PoseValue::Plane { normal, .. } => {
            let n = normal.get();
            let across = any.get() - n * n.dot(any.get());
            slide(across * far).compose(turn(o, normal, by)).unwrap()
        }
        PoseValue::Pivot { point, dir } => turn(point, dir, by),
        PoseValue::Flag(f) => slide(f.line().dir().get() * far),
        PoseValue::Frame(_) => RigidMotion::identity(),
    }
}

/// `to` moved by `by` in each way its kind can tell, and in no other: a
/// turn moves what it says by that much at the far side of the session
/// box.
fn moved(to: &Pose, by: f64) -> Vec<Pose> {
    let square = |d: UnitVec3<f64>| RigidMotion::aimed(Point3::origin(), d).unwrap().u();
    let turned = |p, d| turn(p, d, by / arm());
    let slid = |d: UnitVec3<f64>| slide(d.get() * by);
    match *to {
        PoseValue::Point { .. } => vec![slid(unit(1.0, 2.0, -1.0))],
        PoseValue::Direction { dir } => vec![turned(Point3::origin(), square(dir))],
        PoseValue::Axis(line) => {
            let across = square(line.dir());
            vec![turned(line.foot(), across), slid(across)]
        }
        PoseValue::Plane { normal, offset } => {
            let foot = PoseValue::plane_foot(normal, offset);
            vec![turned(foot, square(normal)), slid(normal)]
        }
        PoseValue::Pivot { point, dir } => {
            vec![turned(point, square(dir)), slid(unit(1.0, 2.0, -1.0))]
        }
        PoseValue::Flag(f) => {
            let foot = f.line().foot();
            vec![
                turned(foot, f.normal()),
                turned(foot, f.line().dir()),
                slid(f.side()),
                slid(f.normal()),
            ]
        }
        PoseValue::Frame(f) => vec![
            turned(f.origin(), f.u()),
            turned(f.origin(), f.w()),
            slid(unit(1.0, 2.0, -1.0)),
        ],
    }
    .into_iter()
    .map(|by| carried(by, to))
    .collect()
}

/// **A mate broken by a little more than the band is not implied, and by
/// twice the band is plainly out**, at whatever tolerance the run is at:
/// beside the mate it was before it was broken, and beside the frame
/// mate, which leaves the copy nowhere to go. Half the tolerance off is
/// never said to be out.
#[test]
fn a_mate_broken_by_more_than_the_band_is_not_implied() {
    let (zero, out) = (band().zero(), band().escalate());
    let at = stands();
    let frame =
        PoseValue::Frame(RigidMotion::aimed(Point3::origin(), unit(1.0, 2.0, 2.0)).unwrap());
    for on in poses() {
        let to = carried(at, &on);
        for kept in [on.clone(), frame.clone()] {
            let kept_to = carried(at, &kept);
            let answers = |asked: &Pose| {
                [
                    mate_implies((&kept, &kept_to), (&on, asked), band()),
                    mate_holds((&on, asked), &at.to_affine(), band()),
                ]
            };
            for asked in moved(&to, 0.5 * zero) {
                let said = answers(&asked);
                assert!(
                    !said.contains(&Some(false)),
                    "{on:?} on {asked:?}: {said:?}"
                );
            }
            for asked in moved(&to, 1.2 * out) {
                let said = answers(&asked);
                assert!(!said.contains(&Some(true)), "{on:?} on {asked:?}: {said:?}");
            }
            for asked in moved(&to, 2.0 * out) {
                assert_eq!(answers(&asked), [Some(false); 2], "{on:?} on {asked:?}");
            }
        }
    }
}

/// **Over random pairs of mates, `mate_holds` says where a pose stands
/// against the band, and a mate is said to imply another only where every
/// pose it allows holds the other**: every pair of kinds, on shared and
/// separate lines, along shared, turned-round, square and free
/// directions, the second mate exact, inside the tolerance, just past the
/// band or a millimetre off.
///
/// The floors are the band's, and the rounding of the reads over the
/// session box, a turn's lever. At a tolerance of 1e-12 the second is as
/// large as the first, and a pair that agrees may be answered `None`; it
/// is never answered `Some(false)`.
#[test]
fn rv_random_pairs_are_implied_only_where_every_pose_holds() {
    let (zero, out) = (band().zero(), band().escalate());
    // An axis's foot moves with its tilt too, by less than a twentieth
    // of the turn's own miss for a body this near.
    let near = 1.05;
    // This file and the door read one turned direction; their cross
    // products each round within two units.
    let read = 2.0 * UNIT_ROUNDOFF * arm();
    // A sampled pose is a short chain of motions.
    let sampled = SHORT_CHAIN_ULPS * UNIT_ROUNDOFF * arm();
    let mut dice = Dice(0x9796_0001);
    let mut said = std::collections::BTreeMap::<(usize, usize), usize>::new();
    let mut wrong = Vec::new();
    let kind = |k: usize, p: Point3<f64>, d: UnitVec3<f64>| match k {
        0 => PoseValue::Direction { dir: d },
        1 => PoseValue::axis_through(p, d),
        2 => PoseValue::plane_through(p, d),
        3 => PoseValue::Point { position: p },
        4 => PoseValue::Pivot { point: p, dir: d },
        5 => flagged(RigidMotion::aimed(p, d).unwrap()),
        _ => PoseValue::Frame(RigidMotion::aimed(p, d).unwrap()),
    };
    for round in 0..3000 {
        let far = [0.05, 1.0, 50.0][dice.of(3)];
        let p = Point3::new(far * dice.roll(), far * dice.roll(), far * dice.roll());
        let d = dice.unit();
        let across = {
            let other = dice.unit().get().cross(d.get());
            unit(other.x, other.y, other.z)
        };
        let at = slide(Vec3::new(dice.roll(), dice.roll(), dice.roll()))
            .compose(turn(p, dice.unit(), 3.0 * dice.roll()))
            .unwrap();
        let (k, j) = (dice.of(7), dice.of(7));
        let on = kind(k, p, d);
        let q = [p, p + d.get() * 0.04, p + across.get() * 0.03][dice.of(3)];
        let e = [d, d, d.reversed(), across, dice.unit()][dice.of(5)];
        let other = kind(j, q, e);
        let to = carried(at, &on);
        let agrees = carried(at, &other);
        let off = [0.0, 0.0, 0.5 * zero, 1.5 * out, 100.0 * out, 1e-3][dice.of(6)];
        let nudge = if dice.of(2) == 0 {
            slide(dice.unit().get() * off)
        } else {
            turn(at.transform_point(q), dice.unit(), off / arm())
        };
        let other_to = carried(nudge, &agrees);
        let mut worst = 0.0_f64;
        for _ in 0..12 {
            let x = wander(&to, &mut dice).compose(at).unwrap();
            let misses = apart(&carried(x, &other), &other_to);
            worst = worst.max(misses);
            let holds = mate_holds((&other, &other_to), &x.to_affine(), band());
            let honest = match holds {
                Some(true) => misses <= near * zero + read,
                None => misses >= zero / near - read && misses <= near * out + read,
                Some(false) => misses >= out / near - read,
            };
            if !honest {
                wrong.push(format!("{round}: holds {holds:?} off by {misses:e}"));
            }
        }
        let implied = mate_implies((&on, &to), (&other, &other_to), band());
        // The mate's own pose misses by one threshold, and a turn about an
        // axis a threshold off moves what it carries by two more.
        let honest = match implied {
            Some(true) => worst <= 3.0 * near * zero + sampled,
            None => worst >= zero / 2.0 - sampled && worst <= 3.0 * near * out + sampled,
            // A no rests on one read past the band, and a turn about an
            // axis reads twice its offset.
            Some(false) => worst > zero.max(out / 2.0 - sampled),
        };
        if !honest {
            wrong.push(format!(
                "{round}: {on:?} implies {other:?} on {other_to:?} {implied:?}, off by {worst:e}"
            ));
        }
        *said.entry((k, j)).or_default() += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(8)]
    );
    assert_eq!(said.len(), 49, "every pair of kinds met");
}

/// **What the kept mate leaves free is read, and not its one pose alone**:
/// on a copy standing unturned that pose holds both mates of each pair,
/// and the kept mate's turns and slides do not. Two plates with an axis
/// mate on each of two holes are the first.
#[test]
fn rv_a_mate_beside_its_parallel_is_not_implied_by_an_unturned_copy() {
    let z = unit(0.0, 0.0, 1.0);
    let (p, q) = (Point3::new(0.02, 0.01, 0.05), Point3::new(0.05, 0.01, 0.0));
    let pairs = [
        (PoseValue::axis_through(p, z), PoseValue::axis_through(q, z)),
        (
            PoseValue::Point { position: p },
            PoseValue::Point { position: q },
        ),
        (
            PoseValue::Direction { dir: z },
            PoseValue::axis_through(p, z),
        ),
        (
            PoseValue::Direction { dir: z },
            PoseValue::plane_through(p, z),
        ),
        (
            PoseValue::plane_through(p, z),
            PoseValue::plane_through(p, unit(0.0, 1.0, 0.0)),
        ),
    ];
    for at in [RigidMotion::identity(), slide(Vec3::new(0.3, -0.2, 0.1))] {
        for (kept, other) in &pairs {
            let (kept_to, other_to) = (carried(at, kept), carried(at, other));
            let holds = mate_holds((other, &other_to), &at.to_affine(), band());
            assert_eq!(holds, Some(true), "premise: {other:?} held");
            let implied = mate_implies((kept, &kept_to), (other, &other_to), band());
            assert_eq!(implied, Some(false), "{kept:?} beside {other:?}");
        }
    }
}

/// **A mate of two different kinds is no mate**, and neither door
/// answers for one, whichever side of the question it stands on.
#[test]
fn a_mate_of_two_kinds_is_not_answered() {
    let at = stands();
    for on in poses() {
        for to in poses() {
            if on.kind() == to.kind() {
                continue;
            }
            let whole = PoseValue::Point {
                position: Point3::origin(),
            };
            let whole_to = carried(at, &whole);
            let (odd, sound) = ((&on, &to), (&whole, &whole_to));
            assert_eq!(mate_holds(odd, &at.to_affine(), band()), None);
            assert_eq!(mate_implies(odd, sound, band()), None);
            assert_eq!(mate_implies(sound, odd, band()), None);
        }
    }
}
