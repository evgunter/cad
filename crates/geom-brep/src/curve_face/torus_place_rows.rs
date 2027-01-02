//! **Where a line's crossings with a torus are placed**
//! ([`super::line_quadric::line_torus_roots`]), against the same distance to
//! the tube read in double-double arithmetic.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::Line;
use geom_core::exact::Dd;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Dual64, Interval, Point3, Real, Tol, UnitVec3, Vec3};
use test_utils::fuzz::Rng;

use super::line_quadric::line_torus_roots;
use crate::roots::{RootRefusal, Roots, Unsettled};

/// A line against a torus: its centre and axis, and its radii.
#[derive(Clone, Copy, Debug)]
struct Pose {
    line: Line<f64>,
    torus: Line<f64>,
    radii: (f64, f64),
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

type V3 = [Dd; 3];

fn dot(a: V3, b: V3) -> Dd {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Pose {
    /// The point's distance off the tube at the line's parameter `t`, each
    /// direction the unit along what is stored.
    fn off(&self, t: Dd) -> Dd {
        let unit = |v: UnitVec3<f64>| {
            let v = [v.get().x, v.get().y, v.get().z].map(Dd::of);
            let long = dot(v, v).sqrt();
            v.map(|x| x / long)
        };
        let (d, k) = (unit(self.line.dir), unit(self.torus.dir));
        let (q, o) = (self.line.origin, self.torus.origin);
        let from = [(q.x, o.x), (q.y, o.y), (q.z, o.z)].map(|(a, b)| Dd::difference(a, b));
        let at: V3 = core::array::from_fn(|i| from[i] + d[i] * t);
        let z = dot(at, k);
        let across: V3 = core::array::from_fn(|i| at[i] - k[i] * z);
        let past = dot(across, across).sqrt() - Dd::of(self.radii.0);
        (past * past + z * z).sqrt() - Dd::of(self.radii.1)
    }

    /// The crossing nearest `t`: the distance's change of sign about it, halved
    /// to the last place.
    fn crossing(&self, t: f64) -> Option<Dd> {
        let differ = |a: Dd, b: Dd| (self.off(a).hi() > 0.0) != (self.off(b).hi() > 0.0);
        let mut reach = f64::EPSILON * self.radii.1;
        let (mut a, mut b) = loop {
            let ends = (Dd::of(t) - Dd::of(reach), Dd::of(t) + Dd::of(reach));
            if differ(ends.0, ends.1) {
                break ends;
            }
            reach *= 2.0;
            if reach > self.radii.1 {
                return None;
            }
        };
        for _ in 0..120 {
            let m = (a + b) * Dd::of(0.5);
            if differ(a, m) {
                b = m;
            } else {
                a = m;
            }
        }
        Some(a)
    }

    /// Every number of the pose within `wide` of what is stored, and each
    /// direction the unit along such numbers.
    fn boxed(&self, wide: f64) -> (Line<Interval>, Line<Interval>, (Interval, Interval)) {
        let x = |x: f64| Interval::from_bounds(x - wide, x + wide);
        let line = |l: Line<f64>| Line {
            origin: l.origin.map(x),
            dir: UnitVec3::along(l.dir.get().map(x)),
        };
        (
            line(self.line),
            line(self.torus),
            (x(self.radii.0), x(self.radii.1)),
        )
    }

    /// A member of [`Self::boxed`]: each number moved by `part` of `wide`.
    fn near(mut self, wide: f64, mut part: impl FnMut() -> f64) -> Self {
        let mut near = |x: f64| x + wide * part();
        for l in [&mut self.line, &mut self.torus] {
            let (o, d) = (l.origin, l.dir.get());
            l.origin = Point3::new(near(o.x), near(o.y), near(o.z));
            l.dir = UnitVec3::along(Vec3::new(near(d.x), near(d.y), near(d.z)));
        }
        self.radii = (near(self.radii.0), near(self.radii.1));
        self
    }

    fn roots(&self) -> Result<Vec<f64>, RootRefusal> {
        read(self.line, self.torus, self.radii)
    }
}

/// The certified roots, none for a miss.
fn read<T: geom_core::Decide>(
    line: Line<T>,
    torus: Line<T>,
    (major, minor): (T, T),
) -> Result<Vec<T>, RootRefusal> {
    Ok(match line_torus_roots(line, torus, major, minor, band())? {
        Roots::Certified(found) => found.roots().to_vec(),
        Roots::Miss => Vec::new(),
    })
}

/// A turned torus of radii `(big, big / ratio)`, and a line through a point of
/// its tube. `square` has the line within forty of the band of square to the
/// axis, where the quartic's odd coefficient is in the band.
fn drawn(rng: &mut Rng, (big, ratio): (f64, f64), square: bool) -> Pose {
    let mut draw = || {
        Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        )
    };
    let k = UnitVec3::along(draw());
    let x = UnitVec3::along(k.get().cross(draw())).get();
    let y = k.get().cross(x);
    let centre = Point3::origin() + draw() * 5.0;
    let small = big / ratio;
    let round = |angle: f64| x * angle.cos() + y * angle.sin();
    let out = round(rng.range(0.0, TAU));
    let aim = out * (big + small * rng.range(-0.9, 0.9)) + k.get() * (small * rng.range(-0.4, 0.4));
    let climb = if square {
        band().zero() * rng.range(-40.0, 40.0)
    } else {
        rng.range(-2.0, 2.0)
    };
    let d = UnitVec3::along(round(rng.range(0.0, TAU)) + k.get() * climb);
    Pose {
        line: Line {
            origin: centre + aim - d.get() * (big * rng.range(0.0, 2.0)),
            dir: d,
        },
        torus: Line {
            origin: centre,
            dir: k,
        },
        radii: (big, small),
    }
}

/// **A root is on the torus and the line to a rounding, and at an enclosure it
/// holds the crossing**, on a ring from fat to thin, square to its axis and
/// not. Red where a place is the quartic's: off the tube by many times the
/// band on a thin ring, and with the crossing outside its enclosure on every
/// ring.
#[test]
fn a_root_is_on_the_torus_and_its_enclosure_holds_the_crossing() {
    let mut rng = Rng::from_seed(7);
    for big in [1.5, 300.0] {
        for ratio in [3.0, 30.0, 100.0, 300.0] {
            for square in [true, false] {
                let (mut read_at_all, mut held_at_all) = (0, 0);
                for _ in 0..16 {
                    let pose = drawn(&mut rng, (big, ratio), square);
                    let Ok(found) = pose.roots() else { continue };
                    read_at_all += 1;
                    let crossings: Vec<Dd> = found
                        .iter()
                        .map(|&t| {
                            let off = pose.off(Dd::of(t)).hi();
                            assert!(off.abs() < 1e-14 * big, "{pose:?}: {t} is {off:e} off");
                            pose.crossing(t).unwrap()
                        })
                        .collect();
                    let (line, torus, radii) = pose.boxed(0.0);
                    let Ok(held) = read(line, torus, radii) else {
                        continue;
                    };
                    held_at_all += 1;
                    assert_eq!(held.len(), crossings.len(), "{pose:?}");
                    for t in crossings {
                        let holds = |h: &Interval| {
                            (t - Dd::of(h.lo())).hi() >= 0.0 && (Dd::of(h.hi()) - t).hi() >= 0.0
                        };
                        assert_eq!(
                            held.iter().filter(|h| holds(h)).count(),
                            1,
                            "{pose:?}: {} in {held:?}",
                            t.hi()
                        );
                    }
                }
                // Square to a thin ring the band reads no line at a coarse ε.
                assert!(
                    square || read_at_all > 10,
                    "{big} {ratio}: {read_at_all} read"
                );
                assert_eq!(read_at_all, held_at_all, "{big} {ratio} {square}");
            }
        }
    }
}

/// **A root over a box holds each member's crossing where one thing moves at a
/// time**, at the box's corners. Where every number has a width, their sum is
/// far more than the bend between the place and a crossing, and hides it. Red
/// where the rate is read at the place alone.
#[test]
fn a_boxs_root_holds_the_crossings_of_each_part_that_moves() {
    let mut rng = Rng::from_seed(31);
    let mut answered = [0; 3];
    for i in 0..240 {
        // The tube's radius, the ring's, or the line along one axis.
        let moves = i % 3;
        let pose = drawn(&mut rng, (1.5, 3.0), false);
        let wide = pose.radii.1 * rng.log_uniform(1e-3, 1e-1);
        let at = |x: f64, of: usize| {
            let wide = if of == moves { wide } else { 0.0 };
            Interval::from_bounds(x - wide, x + wide)
        };
        let (mut boxed, torus, _) = pose.boxed(0.0);
        let radii = (at(pose.radii.0, 1), at(pose.radii.1, 0));
        boxed.origin.x = at(pose.line.origin.x, 2);
        let Ok(held) = read(boxed, torus, radii) else {
            continue;
        };
        answered[moves] += 1;
        for _ in 0..4 {
            let mut member = pose;
            let by = if rng.unit() < 0.5 { -wide } else { wide };
            match moves {
                0 => member.radii.1 += by,
                1 => member.radii.0 += by,
                _ => member.line.origin.x += by,
            }
            for h in &held {
                let middle = 0.5 * (h.lo() + h.hi());
                let t = member.crossing(middle).unwrap().hi();
                assert!(
                    h.lo() <= t && t <= h.hi(),
                    "{moves} {member:?}: {t} off {h:?}"
                );
            }
        }
    }
    assert!(answered.iter().all(|&n| n > 15), "{answered:?}");
}

/// **The search ends where the rate is no number.** The line is a rounding
/// under the tube's top, through the ring's axis: over the core circle the
/// distance's rate is exactly zero, so Newton's step there is no number and
/// the reading is unlike itself. Runs on for ever where the search waits for
/// a reading to come round again. The step from there is no place in the
/// window, and is refused: red where a point's step is answered unlooked at.
#[test]
fn a_search_ends_where_the_rate_is_no_number() {
    let on = super::torus_place::LineOnTorus::new(
        Line {
            origin: Point3::new(-45.08698929409595, 0.0, 6.79557510123774e-8),
            dir: UnitVec3::<f64>::exact_x(),
        },
        Line {
            origin: Point3::origin(),
            dir: UnitVec3::exact_z(),
        },
        (60.06495631729976, 6.795575101237741e-8),
    );
    let near = [105.15194554343995, -14.977967091159563, -14.977966955248057];
    let Some(Roots::<f64, 4>::Certified(near)) = Roots::of(&near) else {
        unreachable!("three places")
    };
    let got = on.crossings(&near);
    assert!(
        matches!(got, Err(RootRefusal::Unsettled(Unsettled::Reach))),
        "{got:?}"
    );
}

/// **A root's tangent is its crossing's**: as the minor radius grows, the
/// crossing moves by `1/g′`.
#[test]
fn a_roots_tangent_is_its_crossings() {
    let mut rng = Rng::from_seed(13);
    let mut seen = 0;
    for _ in 0..60 {
        let square = rng.unit() < 0.5;
        let pose = drawn(&mut rng, (1.5, 10.0), square);
        let still = |l: Line<f64>| Line {
            origin: l.origin.map(Dual64::from_f64),
            dir: UnitVec3::along(l.dir.get().map(Dual64::from_f64)),
        };
        let radii = (
            Dual64::from_f64(pose.radii.0),
            Dual64::new(pose.radii.1, 1.0),
        );
        let Ok(found) = read(still(pose.line), still(pose.torus), radii) else {
            continue;
        };
        for t in found {
            let step = Dd::of(1e-9);
            let at = Dd::of(t.value);
            let rate = ((pose.off(at + step) - pose.off(at - step)) / (step + step)).hi();
            assert!(
                (t.deriv * rate - 1.0).abs() < 1e-5,
                "{pose:?}: {t:?} against 1/{rate}"
            );
            seen += 1;
        }
    }
    assert!(seen > 60, "{seen} crossings");
}

/// **Beside a tangency a line is answered by what it is, or refused**: lines
/// square to the radius they pass the tube's outer equator at, from deep
/// inside the tube to clear of it, by steps through the band. Every answer's
/// roots are crossings, and none is a pair that the quartic does not part.
#[test]
fn a_line_beside_a_tangency_is_answered_by_its_crossings() {
    let mut rng = Rng::from_seed(17);
    let (mut miss, mut two, mut touch, mut escalated, mut unparted) = (0, 0, 0, 0, 0);
    for ratio in [3.0, 100.0] {
        for depth in [
            -1000.0, -30.0, -11.0, -9.0, -2.0, -0.9, 0.0, 0.9, 2.0, 9.0, 11.0, 30.0, 1000.0, 1e5,
        ] {
            for _ in 0..12 {
                let mut pose = drawn(&mut rng, (1.5, ratio), false);
                let depth = (depth * band().zero()).min(pose.radii.1);
                let k = pose.torus.dir.get();
                let out = UnitVec3::along(k.cross(pose.line.dir.get())).get();
                let along = k.cross(out);
                // Round the tube's section, and a way along its tangent plane.
                let turn = rng.range(-1.0, 1.0);
                let normal = out * turn.cos() + k * turn.sin();
                let up = k * turn.cos() - out * turn.sin();
                let lean = rng.range(-1.2, 1.2);
                let d = UnitVec3::along(along * lean.cos() + up * lean.sin());
                let touched =
                    pose.torus.origin + out * pose.radii.0 + normal * (pose.radii.1 - depth);
                pose.line = Line {
                    origin: touched - d.get() * rng.range(0.0, 1.0),
                    dir: d,
                };
                match pose.roots() {
                    Ok(found) => {
                        if found.is_empty() {
                            assert!(
                                depth < band().escalate(),
                                "{pose:?}: {depth:e} deep, missed"
                            );
                            miss += 1;
                        } else {
                            two += 1;
                        }
                        for &t in &found {
                            let off = pose.off(Dd::of(t)).hi();
                            assert!(off.abs() < 1e-14, "{pose:?}: {t} is {off:e} off");
                        }
                        for (i, &a) in found.iter().enumerate() {
                            for &b in &found[i + 1..] {
                                let apart =
                                    (pose.crossing(a).unwrap() - pose.crossing(b).unwrap()).hi();
                                assert!(apart != 0.0, "{pose:?}: one crossing twice, {found:?}");
                            }
                        }
                    }
                    Err(RootRefusal::Unsettled(Unsettled::Unparted)) => unparted += 1,
                    Err(RootRefusal::Unsettled(_)) => touch += 1,
                    Err(_) => escalated += 1,
                }
            }
        }
    }
    let seen = [miss, two, touch, escalated];
    assert!(seen.iter().all(|&n| n > 20), "{seen:?}");
    assert_eq!(unparted, 0);
}

/// **Roots that do not part the crossings answer none**: handed four places
/// past the tube, or four about its core, no window has the tube's two sides
/// at its ends.
#[test]
fn roots_that_part_no_crossings_are_refused() {
    let about = |dir| Line {
        origin: Point3::origin(),
        dir,
    };
    let on = super::torus_place::LineOnTorus::new(
        about(UnitVec3::<f64>::exact_x()),
        about(UnitVec3::exact_z()),
        (2.0, 0.5),
    );
    let crossings = |roots: [f64; 4]| {
        let Roots::Certified(roots) = Roots::<f64, 4>::all(roots) else {
            unreachable!("four roots")
        };
        on.crossings(&roots)
    };
    let near = crossings([1.4, -2.6, 2.6, -1.4]);
    let Ok(Roots::Certified(near)) = near else {
        panic!("{near:?}")
    };
    assert_eq!(near.roots(), [-2.5, -1.5, 1.5, 2.5]);
    for off in [[2.6, 2.7, -2.6, -2.7], [1.0, 1.1, -1.0, -1.1]] {
        let got = crossings(off);
        assert!(
            matches!(got, Err(RootRefusal::Unsettled(Unsettled::Unparted))),
            "{off:?}: {got:?}"
        );
    }
}

/// **A box too wide for its near pair to be parted is refused**, and up to
/// there each root holds its crossing: lines square to the axis of a small
/// ring, a few bands deep in it, as the box widens through the width that the
/// count still reads and the windows do not.
#[test]
fn a_box_wider_than_its_pair_stands_apart_is_refused() {
    let mut rng = Rng::from_seed(23);
    let (mut held_at_all, mut unparted) = (0, 0);
    for _ in 0..12 {
        let mut pose = {
            let ratio = rng.range(1.7, 3.5);
            drawn(&mut rng, (0.01, ratio), true)
        };
        let depth = band().escalate() * rng.range(1.5, 20.0);
        let (k, d) = (pose.torus.dir.get(), pose.line.dir.get());
        let (out, turn) = (UnitVec3::along(k.cross(d)).get(), rng.range(-0.9, 0.9));
        let reach = out * (pose.radii.0 + (pose.radii.1 - depth) * turn.cos())
            + k * ((pose.radii.1 - depth) * turn.sin());
        pose.line.origin = pose.torus.origin + reach - d * (0.01 * rng.range(0.0, 2.0));
        let Ok(found) = pose.roots() else { continue };
        let crossings: Vec<f64> = found
            .iter()
            .map(|&t| pose.crossing(t).unwrap().hi())
            .collect();
        for step in 0..20 {
            let wide = depth * 0.008 * 1.1_f64.powi(step);
            let (line, torus, radii) = pose.boxed(wide);
            match read(line, torus, radii) {
                Ok(held) => {
                    held_at_all += 1;
                    // The box's corners, the line as deep or as shallow as it gets.
                    for _ in 0..2 {
                        let end = |rng: &mut Rng| if rng.unit() < 0.5 { -1.0 } else { 1.0 };
                        let member = pose.near(wide, || end(&mut rng));
                        for (t, h) in crossings.iter().zip(&held) {
                            let t = member.crossing(*t).unwrap().hi();
                            assert!(h.lo() <= t && t <= h.hi(), "{member:?}: {t} off {h:?}");
                        }
                    }
                }
                Err(RootRefusal::Unsettled(Unsettled::Unparted)) => unparted += 1,
                Err(_) => {}
            }
        }
    }
    assert!(held_at_all > 50 && unparted > 5);
}

/// **Where only the tube's radius has a width, a root still holds each
/// member's crossing.** Nothing else widens the answer there, so the bend of
/// the distance between the place and the box's far crossings is all that it
/// holds past a straight step. Red where the rate is read at the place alone.
#[test]
fn a_root_holds_the_crossings_of_every_tube_radius() {
    let mut rng = Rng::from_seed(29);
    let mut held_at_all = 0;
    for _ in 0..100 {
        let pose = drawn(&mut rng, (1.5, 10.0), false);
        let (line, torus, (major, _)) = pose.boxed(0.0);
        let wide = pose.radii.1 * rng.log_uniform(1e-4, 1e-1);
        let radius = |part: f64| pose.radii.1 + part * wide;
        let radii = (major, Interval::from_bounds(radius(-1.0), radius(1.0)));
        let Ok(held) = read(line, torus, radii) else {
            continue;
        };
        held_at_all += 1;
        for part in [-1.0, -0.5, 0.5, 1.0] {
            let mut member = pose;
            member.radii.1 = radius(part);
            let crossings = member.roots().unwrap();
            assert_eq!(held.len(), crossings.len(), "{member:?}");
            for (t, h) in crossings.iter().zip(&held) {
                let t = member.crossing(*t).unwrap().hi();
                assert!(h.lo() <= t && t <= h.hi(), "{member:?}: {t} off {h:?}");
            }
        }
    }
    assert!(held_at_all > 30, "{held_at_all} held");
}
