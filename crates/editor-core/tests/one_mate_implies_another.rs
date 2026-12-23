//! **What one mate allows, and whether another holds everywhere in it**
//! ([`editor_core::mate::mate_holds`], [`editor_core::mate::mate_implies`]):
//! the two questions an offer to drop a mate, or to replace two by one,
//! asks. Judged against poses sampled here from each kind's own motions
//! and against the two poses carried and compared, never off the coset
//! table the doors read.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::PoseValue;
use editor_core::mate::{mate_holds, mate_implies};
use geom_core::linalg::{Affine3, Point3, UnitVec3, Vec3};
use geom_core::{Band, RigidMotion, Tol};

type Pose = PoseValue<f64>;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("a band")
}

fn unit(x: f64, y: f64, z: f64) -> UnitVec3<f64> {
    UnitVec3::new(Vec3::new(x, y, z), "one_mate_direction", band()).expect("a direction")
}

fn turn(about: Point3<f64>, axis: UnitVec3<f64>, by: f64) -> RigidMotion<f64> {
    RigidMotion::rotation_about_axis(about, axis, by).expect("a turn")
}

fn slide(v: Vec3<f64>) -> RigidMotion<f64> {
    RigidMotion::translation(v).expect("a slide")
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
        (PoseValue::Frame(a), PoseValue::Frame(b)) => {
            near((a.u().get() - b.u().get()).norm())
                && near((a.w().get() - b.w().get()).norm())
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
/// direction, an axis and a plane, each turned round.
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
        PoseValue::Point { .. } | PoseValue::Frame(_) => None,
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

// ---- Reviewer rows (9796, second reading) ---------------------------

/// How far apart two poses of one kind stand, as the greatest move of
/// what they say within a metre.
fn apart(a: &Pose, b: &Pose) -> f64 {
    let turned = |a: UnitVec3<f64>, b: UnitVec3<f64>| (a.get() - b.get()).norm();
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

/// `to`'s own motions, several in a row, each by an amount of its own.
fn wander(to: &Pose, dice: &mut Dice) -> RigidMotion<f64> {
    let o = Point3::origin();
    let mut out = RigidMotion::identity();
    for _ in 0..3 {
        let by = 3.0 * dice.roll();
        let far = 0.5 * dice.roll();
        let any = dice.unit();
        let next = match *to {
            PoseValue::Point { position } => turn(position, any, by),
            PoseValue::Direction { dir } => {
                slide(any.get() * far).compose(turn(o, dir, by)).unwrap()
            }
            PoseValue::Axis(line) => slide(line.dir().get() * far)
                .compose(turn(line.foot(), line.dir(), by))
                .unwrap(),
            PoseValue::Plane { normal, .. } => {
                let n = normal.get();
                let across = any.get() - n * n.dot(any.get());
                slide(across * far).compose(turn(o, normal, by)).unwrap()
            }
            PoseValue::Frame(_) => RigidMotion::identity(),
        };
        out = next.compose(out).unwrap();
    }
    out
}

/// **Over random pairs of mates, a mate is said to imply another only
/// where every pose it allows holds the other**, and `mate_holds` says
/// the same of each pose: every pair of kinds, on shared and separate
/// lines, along shared, turned-round, square and free directions, the
/// second mate exact, or off by from a tenth of the tolerance to a
/// millimetre.
#[test]
fn rv_random_pairs_are_implied_only_where_every_pose_holds() {
    let eps = band().zero();
    let mut dice = Dice(0x9796_0001);
    let mut said = std::collections::BTreeMap::<(usize, usize), [usize; 3]>::new();
    let mut wrong = Vec::new();
    let kind = |k: usize, p: Point3<f64>, d: UnitVec3<f64>| match k {
        0 => PoseValue::Direction { dir: d },
        1 => PoseValue::axis_through(p, d),
        2 => PoseValue::Plane {
            normal: d,
            offset: d.get().dot(p - Point3::origin()),
        },
        3 => PoseValue::Point { position: p },
        _ => PoseValue::Frame(RigidMotion::aimed(p, d).unwrap()),
    };
    for round in 0..6000 {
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
        let (k, j) = (dice.of(5), dice.of(5));
        let on = kind(k, p, d);
        let q = [p, p + d.get() * 0.04, p + across.get() * 0.03][dice.of(3)];
        let e = [d, d, d.reversed(), across, dice.unit()][dice.of(5)];
        let other = kind(j, q, e);
        let to = carried(at, &on);
        let agrees = carried(at, &other);
        let off = [0.0, 0.0, 0.1 * eps, 5.0 * eps, 100.0 * eps, 1e-3][dice.of(6)];
        let nudge = if dice.of(2) == 0 {
            slide(dice.unit().get() * off)
        } else {
            turn(at.transform_point(q), dice.unit(), off)
        };
        let other_to = carried(nudge, &agrees);
        let mut worst = 0.0_f64;
        for _ in 0..12 {
            let x = wander(&to, &mut dice).compose(at).unwrap();
            let misses = apart(&carried(x, &other), &other_to);
            worst = worst.max(misses);
            let holds = mate_holds((&other, &other_to), &x.to_affine(), band());
            // Off by ten times what the tolerance lets pass is no hold.
            if holds == Some(true) && misses > 20.0 * eps || holds == Some(false) && misses < 1e-13
            {
                wrong.push(format!("{round}: holds {holds:?} off by {misses:e}"));
            }
        }
        let implied = mate_implies((&on, &to), (&other, &other_to), band());
        if implied == Some(true) && worst > 20.0 * eps
            || implied == Some(false) && worst < 1e-13
            || implied.is_none() && (off == 0.0 && worst < 1e-13)
        {
            wrong.push(format!(
                "{round}: {on:?} implies {other:?} on {other_to:?} {implied:?}, off by {worst:e}"
            ));
        }
        said.entry((k, j)).or_default()[match implied {
            Some(false) => 0,
            Some(true) => 1,
            None => 2,
        }] += 1;
    }
    eprintln!("direction axis plane point frame: [no, yes, cannot tell]\n{said:?}");
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(8)]
    );
    assert_eq!(said.len(), 25, "every pair of kinds met");
}
