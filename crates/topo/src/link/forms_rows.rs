//! **Two surfaces' parting at a shared tangent plane, against the surfaces
//! themselves**: each is sampled on a small circle round the point, by its own
//! equation and not by its bend.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Frame, Radius, RingTorus, Surface};
use geom_brep::FaceSense;
use geom_core::lift::Embed;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Lever, NonzeroSign, Point3, Real, Tol, UnitVec3, Vec3};

use super::forms::{Parting, parting};
use crate::bound_side::FaceBend;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn unit() -> Lever<f64> {
    geom_core::test_support::fixture_lever(1.0)
}

/// A surface through the point whose tangent plane there is square to the
/// drawn normal, in the frame `(t, s, n)` of that plane.
#[derive(Clone, Copy, Debug)]
enum Shape {
    Plane,
    /// Its centre `r` along the normal.
    Ball(f64),
    /// Its axis along the tangent at the angle, `r` along the normal.
    Rod(f64, f64),
    /// Its axis along the tangent at the angle, touched on its outer side: the
    /// tube's centre `r` along the normal and the ring's farther on.
    Outer(f64, f64, f64),
    /// The same touched on its inner side: the ring's centre lies against the
    /// normal, so it bends both ways.
    Inner(f64, f64, f64),
}

/// `(t, s, n)` as a right-handed frame, `t` turned by `angle` in the plane.
fn turned([t, s, n]: [Vec3<f64>; 3], angle: f64) -> [Vec3<f64>; 3] {
    let t = t * angle.cos() + s * angle.sin();
    [t, n.cross(t), n]
}

impl Shape {
    fn surface(self, p: Point3<f64>, plane: [Vec3<f64>; 3]) -> Surface<f64> {
        let tol = Tol::witness();
        let n = plane[2];
        let torus = |angle, major, minor, centre: f64| Surface::Torus {
            frame: Frame::new(p + n * centre, turned(plane, angle)[0], n),
            ring: RingTorus::fixture(major, minor, tol),
        };
        match self {
            Self::Plane => Surface::Plane {
                frame: Frame::new(p, n, plane[0]),
            },
            Self::Ball(r) => Surface::Sphere {
                frame: Frame::new(p + n * r, n, plane[0]),
                radius: Radius::fixture(r.abs(), tol),
            },
            Self::Rod(angle, r) => Surface::Cylinder {
                frame: Frame::new(p + n * r, turned(plane, angle)[0], n),
                radius: Radius::fixture(r.abs(), tol),
            },
            Self::Outer(angle, major, r) => torus(angle, major, r.abs(), r + major * r.signum()),
            Self::Inner(angle, major, r) => torus(angle, major, r.abs(), r - major * r.signum()),
        }
    }

    /// How far off the surface the point `x` past the tangent plane's point is,
    /// `x` in the plane's frame: its own equation, growing along the side that
    /// the centre is on.
    fn off(self, x: [f64; 3]) -> f64 {
        let [a, b, h] = x;
        let about = |angle: f64| {
            let (sin, cos) = angle.sin_cos();
            (a * cos + b * sin, b * cos - a * sin)
        };
        match self {
            Self::Plane => h,
            Self::Ball(r) => (r.abs() - (a * a + b * b + (h - r).powi(2)).sqrt()) * r.signum(),
            Self::Rod(angle, r) => {
                let (_, across) = about(angle);
                (r.abs() - (across.powi(2) + (h - r).powi(2)).sqrt()) * r.signum()
            }
            Self::Outer(angle, major, r) | Self::Inner(angle, major, r) => {
                let out = if matches!(self, Self::Outer(..)) {
                    major
                } else {
                    -major
                };
                let (along, across) = about(angle);
                let ring = (across.powi(2) + (h - r - out * r.signum()).powi(2)).sqrt();
                (r.abs() - ((ring - major).powi(2) + along.powi(2)).sqrt()) * r.signum()
            }
        }
    }

    /// How high the surface stands over the tangent plane at `(a, b)`.
    fn height(self, a: f64, b: f64) -> f64 {
        let (mut lo, mut hi) = (-0.05, 0.05);
        assert!(
            self.off([a, b, lo]) < 0.0 && self.off([a, b, hi]) > 0.0,
            "{self:?}"
        );
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if self.off([a, b, mid]) < 0.0 {
                lo = mid
            } else {
                hi = mid
            }
        }
        0.5 * (lo + hi)
    }
}

/// A deterministic draw in `[0, 1)`.
fn draws() -> impl FnMut() -> f64 {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1_u64 << 53) as f64
    }
}

fn shape(next: &mut impl FnMut() -> f64) -> Shape {
    let side = if next() < 0.5 { 1.0 } else { -1.0 };
    let (r, angle) = (side * (0.6 + 2.0 * next()), PI * next());
    let major = r.abs() * (1.5 + next());
    match (next() * 5.0) as u32 {
        0 => Shape::Plane,
        1 => Shape::Ball(r),
        2 => Shape::Rod(angle, r),
        3 => Shape::Outer(angle, major, r),
        _ => Shape::Inner(angle, major, r),
    }
}

/// A plane's frame and a point of it, tilted.
fn place(next: &mut impl FnMut() -> f64) -> (Point3<f64>, [Vec3<f64>; 3]) {
    let mut v = || Vec3::new(next() - 0.5, next() - 0.5, next() - 0.5);
    let (n, p) = (v().normalize(), v());
    let t = n
        .cross(if n.x.abs() < 0.6 {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        })
        .normalize();
    (Point3::origin() + p, [t, n.cross(t), n])
}

/// The bearing of `d` in the plane, as a line's: in `[0, π)`.
fn bearing(d: UnitVec3<f64>, plane: [Vec3<f64>; 3]) -> f64 {
    let turn = d.get().dot(plane[1]).atan2(d.get().dot(plane[0]));
    turn.rem_euclid(PI)
}

/// How far two lines' bearings are apart.
fn apart(a: f64, b: f64) -> f64 {
    let d = (a - b).abs() % PI;
    d.min(PI - d)
}

/// **Every answer is what the two surfaces do on a small circle round the
/// point**: one over the other all round, on one side but along a line, or over
/// and under in turn, changing at the lines named. Drawn pairs in tilted planes,
/// and pairs posed to touch along a line. Red where an axis of the form is taken
/// for the other or a zero direction is off.
#[test]
fn a_parting_is_what_the_two_surfaces_do_round_the_point() {
    let mut next = draws();
    let mut seen = [0_u32; 4];
    for draw in 0..600 {
        let (p, plane) = place(&mut next);
        let (a, b) = match draw % 6 {
            // One axis: they touch along it, or are one.
            0 => {
                let (angle, r) = (PI * next(), 0.6 + next());
                (
                    Shape::Rod(angle, r),
                    Shape::Rod(angle, if next() < 0.3 { r } else { -0.7 }),
                )
            }
            1 => (
                Shape::Rod(PI * next(), if next() < 0.5 { 1.1 } else { -1.3 }),
                Shape::Plane,
            ),
            _ => (shape(&mut next), shape(&mut next)),
        };
        let n = UnitVec3::along(plane[2]);
        let bend = |s: Shape| FaceBend::at(&s.surface(p, plane), FaceSense::ALONG, p);
        let read = parting(n, [bend(a), bend(b)], unit(), band())
            .expect("no drawn extreme is in the band")
            .expect("both are certified");
        // The other way round, and off the opposite normal, the sides turn over.
        let back = parting(n, [bend(b), bend(a)], unit(), band())
            .unwrap()
            .unwrap();
        let below = UnitVec3::along(-plane[2]);
        let flipped = parting(below, [bend(a), bend(b)], unit(), band())
            .unwrap()
            .unwrap();
        for other in [back, flipped] {
            match (read, other) {
                (Parting::Same, Parting::Same) => {}
                (Parting::Clear(x), Parting::Clear(y)) => assert_ne!(x, y, "{draw}"),
                (Parting::Touch { side: x, line: l }, Parting::Touch { side: y, line: m }) => {
                    assert_ne!(x, y, "{draw}");
                    assert!(apart(bearing(l, plane), bearing(m, plane)) < 1e-6, "{draw}");
                }
                (Parting::Cross { over: x, .. }, Parting::Cross { over: y, .. }) => {
                    let quarter = apart(bearing(x, plane), bearing(y, plane));
                    assert!((quarter - 0.5 * PI).abs() < 1e-6, "{draw}: {quarter}");
                }
                (x, y) => panic!("{draw}: {x:?} and {y:?}"),
            }
        }
        // A face's sense turns its outward normal and not its carrier's bend.
        let against = |s: Shape| FaceBend::at(&s.surface(p, plane), FaceSense::AGAINST, p);
        let turned = parting(n, [against(a), against(b)], unit(), band())
            .unwrap()
            .unwrap();
        assert_eq!(
            format!("{turned:?}"),
            format!("{read:?}"),
            "{draw}: by either sense"
        );
        let s = 1e-3;
        let over = |t: f64| {
            let (x, y) = (s * t.cos(), s * t.sin());
            (a.height(x, y) - b.height(x, y)) / (0.5 * s * s)
        };
        let ring: Vec<(f64, f64)> = (0..720)
            .map(|i| TAU * (f64::from(i) + 0.5) / 720.0)
            .map(|t| (t, over(t)))
            .collect();
        let label = format!("{draw}: {a:?} over {b:?}");
        // What a third-order term and the solve leave of a zero.
        let slack = 2e-2;
        match read {
            Parting::Same => {
                seen[0] += 1;
                assert!(ring.iter().all(|r| r.1.abs() < slack), "{label}: one");
            }
            Parting::Clear(side) => {
                seen[1] += 1;
                let up = side == NonzeroSign::Positive;
                assert!(
                    ring.iter().all(|r| (r.1 > 0.0) == up),
                    "{label}: {side:?} all round"
                );
            }
            Parting::Touch { line, side } => {
                seen[2] += 1;
                let at = bearing(line, plane);
                assert!(
                    over(at).abs() < slack && over(at + PI).abs() < slack,
                    "{label}: along"
                );
                let up = side == NonzeroSign::Positive;
                for (t, h) in &ring {
                    let clear = apart(*t, at) > 0.3;
                    assert!(
                        !clear || (*h > 0.0) == up,
                        "{label}: {side:?} beside, at {t}: {h}"
                    );
                }
            }
            Parting::Cross { lines, over: top } => {
                seen[3] += 1;
                let lines = lines.map(|line| bearing(line, plane));
                let changes: Vec<f64> = (0..ring.len())
                    .map(|i| (ring[i], ring[(i + 1) % ring.len()]))
                    .filter(|(x, y)| (x.1 > 0.0) != (y.1 > 0.0))
                    .map(|(x, _)| x.0)
                    .collect();
                assert_eq!(changes.len(), 4, "{label}: {changes:?}");
                for at in lines {
                    let met = changes.iter().filter(|t| apart(**t, at) < 2e-2).count();
                    assert!(met >= 2, "{label}: {at} against {changes:?}");
                }
                assert!(over(bearing(top, plane)) > 0.0, "{label}: over");
            }
        }
    }
    eprintln!("same, clear, touch, cross: {seen:?}");
    assert!(
        seen.iter().all(|n| *n > 10),
        "every answer is drawn: {seen:?}"
    );
}

/// **A box reads what its members read**: the same pairs at zero width answer
/// alike and leave one record, and the named lines hold the members'. The form's
/// axes are picked off the middles, and either pick is the one line.
#[test]
fn a_thin_box_reads_a_parting_as_its_point_does() {
    let mut next = draws();
    let kind = |of: usize| ["same", "clear", "touch", "cross"][of];
    for draw in 0..200 {
        let (p, plane) = place(&mut next);
        let (a, b) = if draw % 3 == 0 {
            (Shape::Rod(PI * next(), 0.6 + next()), Shape::Plane)
        } else {
            (shape(&mut next), shape(&mut next))
        };
        let point = {
            let n = UnitVec3::along(plane[2]);
            let bend = |s: Shape| FaceBend::at(&s.surface(p, plane), FaceSense::ALONG, p);
            geom_core::k_stats::detached(|| parting(n, [bend(a), bend(b)], unit(), band()))
        };
        let thin = {
            let k = Interval::from_f64;
            let n = UnitVec3::along(plane[2].map(k));
            let at = Point3::new(k(p.x), k(p.y), k(p.z));
            let bend = |s: Shape| {
                FaceBend::at(&s.surface(p, plane).fixture_at(Embed), FaceSense::ALONG, at)
            };
            let reach = geom_core::test_support::fixture_lever(k(1.0));
            geom_core::k_stats::detached(|| parting(n, [bend(a), bend(b)], reach, band()))
        };
        let label = format!("{draw}: {a:?} over {b:?}");
        let named = [point.0.unwrap().unwrap()].map(|x| match x {
            Parting::Same => (0, vec![]),
            Parting::Clear(_) => (1, vec![]),
            Parting::Touch { line, .. } => (2, vec![line]),
            Parting::Cross { lines, .. } => (3, lines.to_vec()),
        });
        let (of, lines) = match thin.0.unwrap().unwrap() {
            Parting::Same => (0, vec![]),
            Parting::Clear(_) => (1, vec![]),
            Parting::Touch { line, .. } => (2, vec![line]),
            Parting::Cross { lines, .. } => (3, lines.to_vec()),
        };
        let (want, at) = &named[0];
        assert_eq!(kind(of), kind(*want), "{label}");
        assert_eq!(
            point.1.recorded().verdicts,
            thin.1.recorded().verdicts,
            "{label}"
        );
        for (boxed, member) in lines.iter().zip(at) {
            let m = member.get().map(Interval::from_f64);
            let off = boxed.get().cross(m).norm();
            assert!(off.hi() < 1e-6, "{label}: a line {off:?} off");
        }
    }
}

/// **What is zero by form is zero over a box of any width**: a rod in a plane,
/// and one along a wider rod, the whole turned by the box's variable and the
/// rod's radius moved by it. The box and three members touch along the ruling
/// on one record. Red where the lesser extreme is a difference of two lengths:
/// it is then as wide as the box, and open.
#[test]
fn a_rods_ruling_stays_a_line_of_contact_over_a_box() {
    use geom_core::{Decide, ParamSymbol, Sym, SymBudget};
    /// A rod touching a plane, or a wider rod along it, both turned by `by`.
    fn touch<T: Decide>(by: T, wider: bool) -> (Parting<T>, geom_core::k_stats::Recorded) {
        let (k, tol) = (T::from_f64, Tol::witness());
        let (sin, cos) = (k(0.4) + by).sin_cos();
        let (t, n) = (Vec3::new(cos, k(0.0), -sin), Vec3::new(sin, k(0.0), cos));
        let axis = t * k(0.6) + Vec3::unit_y() * k(0.8);
        let p = Point3::new(k(0.3), k(-0.2), k(0.7));
        let rod = |r: T| Surface::Cylinder {
            frame: Frame::new(p + n * r, axis, n),
            radius: Radius::fixture(r, tol),
        };
        let other = if wider {
            rod(k(2.5))
        } else {
            Surface::Plane {
                frame: Frame::new(p, n, t),
            }
        };
        let bend = |s: &Surface<T>| FaceBend::at(s, FaceSense::ALONG, p);
        let faces = [bend(&rod(k(1.2) + by)), bend(&other)];
        let reach = geom_core::test_support::fixture_lever(k(1.0));
        let (read, rec) =
            geom_core::k_stats::detached(|| parting(UnitVec3::along(n), faces, reach, band()));
        (
            read.expect("decided").expect("certified"),
            rec.recorded().clone(),
        )
    }
    for wider in [false, true] {
        for half in [1e-9, 1e-6, 1e-4, 1e-2, 5e-2] {
            let budget = SymBudget {
                max_terms: 4096,
                max_degree: 64,
            };
            let (boxed, _) = geom_core::sym::with_session(budget, || {
                let by = ParamSymbol::new(test_utils::symbol_id("by"));
                let by = Sym::param_over(by, Interval::from_bounds(-half, half), -half, half);
                let (read, rec) = touch(by, wider);
                (
                    matches!(
                        read,
                        Parting::Touch {
                            side: NonzeroSign::Positive,
                            ..
                        }
                    ),
                    rec,
                )
            });
            let label = format!("half {half:e}, beside a wider rod {wider}");
            assert!(boxed.0, "{label}: they touch");
            for member in [-half, 0.3 * half, half] {
                let (read, rec) = touch(member, wider);
                assert!(matches!(read, Parting::Touch { .. }), "{label}: {member:e}");
                assert_eq!(rec.verdicts, boxed.1.verdicts, "{label}: {member:e}");
                assert_eq!(rec.escalations.len(), 0, "{label}: {member:e}");
            }
            assert_eq!(boxed.1.escalations.len(), 0, "{label}");
        }
    }
}
/// Two rods of one radius through a point, their axes a small turn apart,
/// cross along two lines whatever the radius.
#[test]
fn review_two_rods_of_one_radius_a_small_turn_apart_cross() {
    let mut next = draws();
    let mut table = Vec::new();
    for r in [1.0, 10.0, 100.0, 1000.0] {
        for by in [1e-3, 1e-5, 1e-6, 1e-7, 3e-8, 1e-8, 3e-9] {
            // How far the two stand apart at the arm.
            if 0.5 * r * by < 3e-8 {
                continue;
            }
            let (mut said, reach) = ([0_u32; 5], geom_core::test_support::fixture_lever(r));
            for _ in 0..300 {
                let (p, plane) = place(&mut next);
                let angle = PI * next();
                let n = UnitVec3::along(plane[2]);
                let bend = |s: Shape| FaceBend::at(&s.surface(p, plane), FaceSense::ALONG, p);
                let faces = [bend(Shape::Rod(angle, r)), bend(Shape::Rod(angle + by, r))];
                said[match parting(n, faces, reach, band()) {
                    Ok(Some(Parting::Same)) => 0,
                    Ok(Some(Parting::Clear(_))) => 1,
                    Ok(Some(Parting::Touch { .. })) => 2,
                    Ok(Some(Parting::Cross { .. })) => 3,
                    _ => 4,
                }] += 1;
            }
            eprintln!(
                "r {r} turn {by:e}: stands {:.1e} m apart at the arm; same, clear, touch, cross, refused: {said:?}",
                0.5 * r * by
            );
            table.push(said);
        }
    }
    assert!(table.iter().all(|t| t[3] == 300), "{table:?}");
}
