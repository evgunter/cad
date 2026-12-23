//! Reviewer rows for PR 9981: the reads it replaced, kept here word for
//! word, beside the ones it brings, and the poses a `Some(true)` allows.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use super::*;
use crate::mate::solve::{mate_coset, mate_holds, mate_implies};
use geom_core::linalg::Vec3;
use geom_core::{RigidMotion, Tol};

type Pose = PoseValue<f64>;

fn old_holds_motion(
    g: Subgroup<f64>,
    m: RigidMotion<f64>,
    band: Band,
    arm: Arm,
) -> Result<bool, Indeterminate> {
    let kept = |d: UnitVec3<f64>| {
        let turned = m.turn(d);
        Ok::<_, Indeterminate>(
            directions_parallel(turned, d, band, arm)? && turned.get().dot(d.get()) > 0.0,
        )
    };
    let unturned =
        || Ok::<_, Indeterminate>(kept(TargetAxis::X.unit())? && kept(TargetAxis::Y.unit())?);
    let zero = |margin| Ok(decide(crate::mate::MATE_POINT_HELD, margin, band)? == Sign::Zero);
    let moved = |p: Point3<f64>| m.transform_point(p) - p;
    let across = |v: Vec3<f64>, d: UnitVec3<f64>| Margin::norm3(v - d.get() * v.dot(d.get()));
    let slid = moved(Point3::origin());
    Ok(match g {
        Subgroup::Se3 => true,
        Subgroup::Planar { normal } => kept(normal)? && zero(Margin::of(slid.dot(normal.get())))?,
        Subgroup::Cylindrical { point, direction } => {
            kept(direction)? && zero(across(moved(point), direction))?
        }
        Subgroup::Revolute { point, direction } => {
            kept(direction)? && zero(Margin::norm3(moved(point)))?
        }
        Subgroup::Spherical { point } => zero(Margin::norm3(moved(point)))?,
        Subgroup::Parallel { direction } => kept(direction)?,
        Subgroup::Prismatic { direction } => unturned()? && zero(across(slid, direction))?,
        Subgroup::Translation => unturned()?,
        Subgroup::PlaneTranslation { normal } => {
            unturned()? && zero(Margin::of(slid.dot(normal.get())))?
        }
        Subgroup::Trivial => unturned()? && zero(Margin::norm3(slid))?,
    })
}

#[allow(clippy::type_complexity)]
fn old_generators(g: Subgroup<f64>) -> (Vec<(Point3<f64>, UnitVec3<f64>)>, Vec<UnitVec3<f64>>) {
    let every = || TargetAxis::ALL.map(TargetAxis::unit).to_vec();
    let about = |p: Point3<f64>| every().into_iter().map(|d| (p, d)).collect();
    let within = |n: UnitVec3<f64>| {
        let frame = RigidMotion::aimed(Point3::origin(), n).unwrap();
        vec![frame.u(), frame.v()]
    };
    let o = Point3::origin();
    match g {
        Subgroup::Se3 => (about(o), every()),
        Subgroup::Planar { normal } => (vec![(o, normal)], within(normal)),
        Subgroup::Cylindrical { point, direction } => (vec![(point, direction)], vec![direction]),
        Subgroup::Prismatic { direction } => (Vec::new(), vec![direction]),
        Subgroup::Revolute { point, direction } => (vec![(point, direction)], Vec::new()),
        Subgroup::Spherical { point } => (about(point), Vec::new()),
        Subgroup::Parallel { direction } => (vec![(o, direction)], every()),
        Subgroup::Translation => (Vec::new(), every()),
        Subgroup::PlaneTranslation { normal } => (Vec::new(), within(normal)),
        Subgroup::Trivial => (Vec::new(), Vec::new()),
    }
}

fn old_includes(g: Subgroup<f64>, other: Subgroup<f64>, band: Band, arm: Arm) -> Option<bool> {
    let (turns, slides) = old_generators(other);
    let turned = |(p, d)| match turn_line(g, d, band, arm).ok()? {
        None => Some(false),
        Some(None) => Some(true),
        Some(Some(q)) => spun_in_place(q, p, d, band).ok(),
    };
    let slid = |d| slides_along(g, d, band, arm).ok();
    let held: Vec<Option<bool>> = turns
        .into_iter()
        .map(turned)
        .chain(slides.into_iter().map(slid))
        .collect();
    if held.contains(&Some(false)) {
        Some(false)
    } else {
        held.into_iter().collect::<Option<Vec<_>>>().map(|_| true)
    }
}

fn old_mate_holds((on, to): (&Pose, &Pose), at: RigidMotion<f64>, band: Band) -> Option<bool> {
    let allowed = mate_coset(on, to).ok()?;
    let at = RigidMotion::check_rigid(&at.to_affine()).ok()?;
    let off = at.compose(allowed.representative.inverse().ok()?).ok()?;
    old_holds_motion(allowed.subgroup, off, band, arm()).ok()
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn arm() -> Arm {
    Arm::over_the_session_box(1.0).unwrap()
}

struct Dice(u64);

impl Dice {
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
    fn vec(&mut self) -> Vec3<f64> {
        Vec3::new(self.roll(), self.roll(), self.roll())
    }
    fn unit(&mut self) -> UnitVec3<f64> {
        loop {
            let v = self.vec();
            if v.norm() > 0.2 {
                return unit(v);
            }
        }
    }
    fn point(&mut self, far: f64) -> Point3<f64> {
        Point3::origin() + self.vec() * far
    }
}

fn unit(v: Vec3<f64>) -> UnitVec3<f64> {
    UnitVec3::new(v, "one_mate_direction", band()).unwrap()
}

fn turn(p: Point3<f64>, d: UnitVec3<f64>, by: f64) -> RigidMotion<f64> {
    RigidMotion::rotation_about_axis(p, d, by).unwrap()
}

fn slide(v: Vec3<f64>) -> RigidMotion<f64> {
    RigidMotion::translation(v).unwrap()
}

fn carried(x: RigidMotion<f64>, pose: &Pose) -> Pose {
    match *pose {
        PoseValue::Point { position } => PoseValue::Point {
            position: x.transform_point(position),
        },
        PoseValue::Direction { dir } => PoseValue::Direction { dir: x.turn(dir) },
        PoseValue::Axis(l) => PoseValue::axis_through(x.transform_point(l.foot()), x.turn(l.dir())),
        PoseValue::Plane { normal, offset } => PoseValue::plane_through(
            x.transform_point(PoseValue::plane_foot(normal, offset)),
            x.turn(normal),
        ),
        PoseValue::Frame(f) => PoseValue::Frame(x.compose(f).unwrap()),
    }
}

fn kind(k: usize, p: Point3<f64>, d: UnitVec3<f64>) -> Pose {
    match k {
        0 => PoseValue::Direction { dir: d },
        1 => PoseValue::axis_through(p, d),
        2 => PoseValue::plane_through(p, d),
        3 => PoseValue::Point { position: p },
        _ => PoseValue::Frame(RigidMotion::aimed(p, d).unwrap()),
    }
}

/// **Claim 1.** What `stands_on` says beside what the coset said, over
/// the target's own motions and nudges about the band, up to the far
/// corner of the session box. A plain yes never meets a plain no.
#[test]
fn stands_on_and_the_coset_never_say_opposite_things() {
    let (zero, out) = (band().zero(), band().escalate());
    let mut dice = Dice(0x9981_0001);
    let mut table = std::collections::BTreeMap::<String, usize>::new();
    let mut opposite = Vec::new();
    for round in 0..60_000 {
        let far = [0.05, 1.0, 50.0, 900.0][dice.of(4)];
        let k = dice.of(5);
        let (p, d) = (dice.point(far), dice.unit());
        let on = kind(k, p, d);
        let at = slide(dice.vec() * far)
            .compose(turn(dice.point(far), dice.unit(), 3.0 * dice.roll()))
            .unwrap();
        let to = carried(at, &on);
        // One of the target's own motions, as far as the box goes.
        let by = 3.1 * dice.roll();
        let free = match to {
            PoseValue::Point { position } => turn(position, dice.unit(), by),
            PoseValue::Direction { dir } => slide(dice.vec() * far)
                .compose(turn(dice.point(far), dir, by))
                .unwrap(),
            PoseValue::Axis(l) => slide(l.dir().get() * (far * dice.roll()))
                .compose(turn(l.foot(), l.dir(), by))
                .unwrap(),
            PoseValue::Plane { normal, .. } => {
                let (n, v) = (normal.get(), dice.vec() * far);
                slide(v - n * v.dot(n))
                    .compose(turn(dice.point(far), normal, by))
                    .unwrap()
            }
            PoseValue::Frame(_) => RigidMotion::identity(),
        };
        let miss = [0.0, 0.3 * zero, 3.0 * zero, 2.0 * out, 1e3 * out][dice.of(5)];
        let nudge = slide(dice.unit().get() * miss)
            .compose(turn(
                at.transform_point(p),
                dice.unit(),
                miss * dice.roll() / arm().get(),
            ))
            .unwrap();
        let x = nudge.compose(free).unwrap().compose(at).unwrap();
        let new = mate_holds((&on, &to), &x.to_affine(), band());
        let old = old_mate_holds((&on, &to), x, band());
        *table
            .entry(format!("{:?} old {old:?} new {new:?}", on.kind()))
            .or_default() += 1;
        if let (Some(a), Some(b)) = (old, new)
            && a != b
        {
            opposite.push(format!(
                "{round}: far {far} miss {miss:e} {on:?} old {a} new {b}"
            ));
        }
    }
    println!("{table:#?}");
    assert!(
        opposite.is_empty(),
        "{} {:#?}",
        opposite.len(),
        &opposite[..opposite.len().min(6)]
    );
}

/// **Claim 3.** `includes` beside the one the generators gave, all ten by
/// ten, the second's direction and point equal, inside the tolerance, in
/// the band, out, square and turned round, the point on the line and off.
#[test]
fn includes_is_the_relation_it_was() {
    let (zero, out) = (band().zero(), band().escalate());
    let all = |p, d| {
        [
            Subgroup::Se3,
            Subgroup::Planar { normal: d },
            Subgroup::Cylindrical {
                point: p,
                direction: d,
            },
            Subgroup::Prismatic { direction: d },
            Subgroup::Revolute {
                point: p,
                direction: d,
            },
            Subgroup::Spherical { point: p },
            Subgroup::Parallel { direction: d },
            Subgroup::Translation,
            Subgroup::PlaneTranslation { normal: d },
            Subgroup::Trivial,
        ]
    };
    let mut dice = Dice(0x9981_0003);
    let (mut differ, mut opposite, mut pairs) = (
        std::collections::BTreeMap::<String, usize>::new(),
        Vec::new(),
        std::collections::BTreeSet::new(),
    );
    for _ in 0..4_000 {
        let far = [0.05, 1.0, 50.0, 900.0][dice.of(4)];
        let (p, d) = (dice.point(far), dice.unit());
        let square = turn(p, d, dice.roll() * 3.0)
            .compose(RigidMotion::aimed(p, d).unwrap())
            .unwrap();
        let sizes = [
            0.0,
            0.4 * zero,
            3.0 * zero,
            9.0 * zero,
            0.8 * out * 1.5,
            1e3 * out,
        ];
        let tilt = sizes[dice.of(6)] / arm().get();
        let e = [
            turn(p, square.u(), tilt).turn(d),
            turn(p, square.u(), tilt).turn(d).reversed(),
            turn(p, square.v(), tilt).turn(square.u()),
            dice.unit(),
        ][dice.of(4)];
        let along = [0.0, 0.3 * far][dice.of(2)];
        let q = p + d.get() * along + square.v().get() * sizes[dice.of(6)];
        for (i, g) in all(p, d).into_iter().enumerate() {
            for (j, h) in all(q, e).into_iter().enumerate() {
                let (old, new) = (
                    old_includes(g, h, band(), arm()),
                    g.includes(&h, band(), arm()),
                );
                pairs.insert((i, j));
                if old != new {
                    *differ
                        .entry(format!(
                            "{} in {}: old {old:?} new {new:?}",
                            h.name(),
                            g.name()
                        ))
                        .or_default() += 1;
                    if old.is_some() && new.is_some() {
                        opposite.push(format!("{h:?} in {g:?}: {old:?} {new:?}"));
                    }
                }
            }
        }
    }
    println!("{differ:#?}");
    assert_eq!(pairs.len(), 100);
    assert!(
        opposite.is_empty(),
        "{} {:#?}",
        opposite.len(),
        &opposite[..opposite.len().min(6)]
    );
}

/// **Claims 2, 4 and 5.** Pairs made to sit at the edge of a yes (each
/// tilt and offset just inside the tolerance, bodies and slides out to the
/// box), and the worst pose the kept mate allows: where `mate_implies`
/// says yes, no such pose is plainly out, and none answers `Some(false)`.
#[test]
fn a_yes_is_told_apart_by_no_pose_the_kept_mate_allows() {
    let zero = band().zero();
    let mut dice = Dice(0x9981_0002);
    let mut yes = std::collections::BTreeMap::<(usize, usize), usize>::new();
    let mut told = Vec::new();
    let mut in_band = 0_usize;
    for round in 0..40_000 {
        let far = [0.05, 50.0, 900.0][dice.of(3)];
        let (k, j) = [
            (0, 0),
            (1, 0),
            (1, 1),
            (2, 0),
            (2, 2),
            (3, 3),
            (4, 0),
            (4, 1),
            (4, 2),
            (4, 3),
            (4, 4),
        ][dice.of(11)];
        let (p, d) = (dice.point(far), dice.unit());
        let at = slide(dice.vec())
            .compose(turn(p, dice.unit(), 3.0 * dice.roll()))
            .unwrap();
        let on = kind(k, p, d);
        let to = carried(at, &on);
        let q = if j == 1 {
            p + d.get() * (far * dice.roll())
        } else {
            p
        };
        let other = kind(j, q, d);
        let pivot = at.transform_point(q);
        let nudge = slide(dice.unit().get() * (0.49 * zero))
            .compose(turn(pivot, dice.unit(), 0.95 * zero / arm().get()))
            .unwrap();
        let other_to = carried(nudge, &carried(at, &other));
        if mate_implies((&on, &to), (&other, &other_to), band()) != Some(true) {
            continue;
        }
        *yes.entry((k, j)).or_default() += 1;
        for by in [0.0, core::f64::consts::PI, 1.5] {
            for reach in [-900.0, 0.0, 900.0] {
                let x = match to {
                    PoseValue::Point { position } => turn(position, dice.unit(), by),
                    PoseValue::Direction { dir } => slide(dice.unit().get() * reach)
                        .compose(turn(Point3::origin(), dir, by))
                        .unwrap(),
                    PoseValue::Axis(l) => slide(l.dir().get() * reach)
                        .compose(turn(l.foot(), l.dir(), by))
                        .unwrap(),
                    PoseValue::Plane { normal, .. } => {
                        let f = RigidMotion::aimed(Point3::origin(), normal).unwrap();
                        slide(f.u().get() * reach)
                            .compose(turn(Point3::origin(), normal, by))
                            .unwrap()
                    }
                    PoseValue::Frame(_) => RigidMotion::identity(),
                };
                let x = x.compose(at).unwrap();
                match mate_holds((&other, &other_to), &x.to_affine(), band()) {
                    Some(false) => told.push(format!(
                        "{round}: {on:?} implies {other:?} on {other_to:?}, out at {x:?}"
                    )),
                    None => in_band += 1,
                    Some(true) => {}
                }
            }
        }
    }
    println!(
        "yes by pair {yes:?}; poses in the band {in_band}; told apart {}",
        told.len()
    );
    assert!(
        told.is_empty(),
        "{} {:#?}",
        told.len(),
        &told[..told.len().min(4)]
    );
}

/// **Claim 7.** Poses no frame can be built on, and poses whose foot
/// overflows: what the coset door refused is never answered yes. (A point
/// mated to one at infinity was refused and is now a plain no.)
#[test]
fn a_pose_with_no_frame_is_never_answered_yes() {
    let z = TargetAxis::Z.unit();
    let huge = [1e200, 1e308, f64::INFINITY, f64::NAN];
    let at = RigidMotion::identity();
    let near = Point3::new(0.1, 0.0, 0.0);
    let mut answered = Vec::new();
    for h in huge {
        let far = Point3::new(h, 0.0, 0.0);
        let pairs: Vec<(Pose, Pose)> = vec![
            (
                PoseValue::Point { position: far },
                PoseValue::Point { position: near },
            ),
            (
                PoseValue::Point { position: near },
                PoseValue::Point { position: far },
            ),
            (
                PoseValue::Point { position: far },
                PoseValue::Point { position: far },
            ),
            (
                PoseValue::Plane {
                    normal: z,
                    offset: h,
                },
                PoseValue::Plane {
                    normal: z,
                    offset: 0.0,
                },
            ),
            (
                PoseValue::Plane {
                    normal: z,
                    offset: h,
                },
                PoseValue::Plane {
                    normal: z,
                    offset: h,
                },
            ),
            (
                PoseValue::axis_through(far, z),
                PoseValue::axis_through(near, z),
            ),
        ];
        for (on, to) in pairs {
            let old = old_mate_holds((&on, &to), at, band());
            let new = mate_holds((&on, &to), &at.to_affine(), band());
            println!("{h:e} {:?}: old {old:?} new {new:?}", on.kind());
            if old.is_none() && new == Some(true) {
                answered.push(format!("{on:?} on {to:?}: {new:?}"));
            }
        }
    }
    // Two kinds, which the edit door refuses before either is asked.
    let (l, p) = (
        PoseValue::axis_through(near, z),
        PoseValue::plane_through(near, z),
    );
    println!(
        "axis on plane: old {:?} new {:?}",
        old_mate_holds((&l, &p), at, band()),
        mate_holds((&l, &p), &at.to_affine(), band())
    );
    assert!(answered.is_empty(), "{answered:#?}");
}
