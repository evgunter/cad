//! **How many crossings a line is said to have with a torus**, against the
//! number of real roots of its quartic, formed and counted exactly.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::Line;
use geom_core::exact::Dyadic;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real as _, UnitVec3, Vec3};
use test_utils::fuzz::Rng;

use super::line_quadric::line_torus_roots;
use super::torus_place::LineOnTorus;
use super::torus_pose::{Pose, band};
use crate::roots::{RootRefusal, Roots};

/// A polynomial, its constant first.
type Poly = Vec<Dyadic>;

fn times(a: &Poly, b: &Poly) -> Poly {
    let mut out = vec![Dyadic::int(0); a.len() + b.len() - 1];
    for (i, a) in a.iter().enumerate() {
        for (j, b) in b.iter().enumerate() {
            out[i + j] = out[i + j].plus(&a.times(b));
        }
    }
    out
}

fn plus(a: &Poly, b: &Poly) -> Poly {
    (0..a.len().max(b.len()))
        .map(|i| {
            let of = |p: &Poly| p.get(i).cloned().unwrap_or_else(|| Dyadic::int(0));
            of(a).plus(&of(b))
        })
        .collect()
}

fn minus(a: &Poly, b: &Poly) -> Poly {
    plus(a, &times(&vec![Dyadic::int(-1)], b))
}

impl Pose {
    /// **How many times the line crosses the torus, exactly**; `None` where the
    /// quartic has a repeated root, real or not. Each direction is the one along
    /// what is stored, and the signs are those of the quartic's discriminant and
    /// of the two minors that tell none from four.
    fn crossings(&self) -> Option<usize> {
        let n = |x: f64| Dyadic::of(x).unwrap();
        let (q, o) = (self.line.origin, self.torus.origin);
        let (d, k) = (self.line.dir.get(), self.torus.dir.get());
        let at: Vec<Poly> = [(q.x, o.x, d.x), (q.y, o.y, d.y), (q.z, o.z, d.z)]
            .iter()
            .map(|&(q, o, d)| vec![n(q).minus(&n(o)), n(d)])
            .collect();
        let k: Vec<Poly> = [k.x, k.y, k.z].iter().map(|&k| vec![n(k)]).collect();
        let dot = |a: &[Poly], b: &[Poly]| {
            (0..3).fold(vec![Dyadic::int(0)], |sum, i| {
                plus(&sum, &times(&a[i], &b[i]))
            })
        };
        let square = |x: f64| vec![n(x).times(&n(x))];
        let (major, minor) = (square(self.radii.0), square(self.radii.1));
        let (long, far, high) = (dot(&k, &k), dot(&at, &at), dot(&at, &k));
        // `(k²(|p|² + R² − r²))² − 4R²·k²(k²|p|² − (p·k)²)`.
        let sum = times(&long, &minus(&plus(&far, &major), &minor));
        let across = times(&long, &minus(&times(&long, &far), &times(&high, &high)));
        let four = vec![Dyadic::int(4)];
        let quartic = minus(&times(&sum, &sum), &times(&four, &times(&major, &across)));
        let [e, d, c, b, a] = <[Dyadic; 5]>::try_from(quartic).unwrap();
        let term = |by: i64, of: &[&Dyadic]| {
            of.iter()
                .fold(Dyadic::int(by), |product, x| product.times(x))
        };
        let sum = |terms: &[Dyadic]| {
            terms
                .iter()
                .fold(Dyadic::int(0), |sum, term| sum.plus(term))
                .sign()
        };
        let disc = sum(&[
            term(256, &[&a, &a, &a, &e, &e, &e]),
            term(-192, &[&a, &a, &b, &d, &e, &e]),
            term(-128, &[&a, &a, &c, &c, &e, &e]),
            term(144, &[&a, &a, &c, &d, &d, &e]),
            term(-27, &[&a, &a, &d, &d, &d, &d]),
            term(144, &[&a, &b, &b, &c, &e, &e]),
            term(-6, &[&a, &b, &b, &d, &d, &e]),
            term(-80, &[&a, &b, &c, &c, &d, &e]),
            term(18, &[&a, &b, &c, &d, &d, &d]),
            term(16, &[&a, &c, &c, &c, &c, &e]),
            term(-4, &[&a, &c, &c, &c, &d, &d]),
            term(-27, &[&b, &b, &b, &b, &e, &e]),
            term(18, &[&b, &b, &b, &c, &d, &e]),
            term(-4, &[&b, &b, &b, &d, &d, &d]),
            term(-4, &[&b, &b, &c, &c, &c, &e]),
            term(1, &[&b, &b, &c, &c, &d, &d]),
        ]);
        let shape = sum(&[term(8, &[&a, &c]), term(-3, &[&b, &b])]);
        let depth = sum(&[
            term(64, &[&a, &a, &a, &e]),
            term(-16, &[&a, &a, &c, &c]),
            term(16, &[&a, &b, &b, &c]),
            term(-16, &[&a, &a, &b, &d]),
            term(-3, &[&b, &b, &b, &b]),
        ]);
        match (disc.is_lt(), disc.is_gt()) {
            (true, _) => Some(2),
            (_, true) if shape.is_lt() && depth.is_lt() => Some(4),
            (_, true) => Some(0),
            _ => None,
        }
    }

    fn said(&self) -> Result<usize, RootRefusal> {
        let (major, minor) = self.radii;
        Ok(
            match line_torus_roots(self.line, self.torus, major, minor, band())? {
                Roots::Certified(found) => found.roots().len(),
                Roots::Miss => 0,
            },
        )
    }
}

fn draw(rng: &mut Rng) -> Vec3<f64> {
    Vec3::new(
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    )
}

/// A torus of these radii somewhere, and two directions square to its axis.
fn turned(rng: &mut Rng) -> (Line<f64>, [Vec3<f64>; 2]) {
    let k = UnitVec3::along(draw(rng));
    let x = UnitVec3::along(k.get().cross(draw(rng))).get();
    let origin = Point3::origin() + draw(rng) * 5.0;
    (Line { origin, dir: k }, [x, k.get().cross(x)])
}

/// **Beside the tube a line is counted as it crosses, past the band**: lines
/// that pass it at 1 to 1,000 of the band's top, inside it and outside, on
/// rings from fat to a hundred thousand times as wide as their tubes.
///
/// Red where the count is the quartic's: at 300 m it misses lines that cross
/// by thirty of the band, and refuses most of the rest.
#[test]
fn a_line_past_the_band_from_a_touch_is_counted_exactly() {
    let mut rng = Rng::from_seed(0x7e1);
    for big in [0.01, 1.5, 300.0] {
        for ratio in [1.5, 30.0, 1e3, 1e5] {
            let (mut answered, mut drawn) = (0, 0);
            let mut counts = [0; 5];
            for _ in 0..40 {
                let (torus, [x, y]) = turned(&mut rng);
                let small = big / ratio;
                let depth = band().escalate() * rng.log_uniform(1.0, 1e3);
                if depth > 0.1 * small {
                    continue;
                }
                let depth = depth * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
                let (u, v) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
                let (out, k) = (x * u.cos() + y * u.sin(), torus.dir.get());
                let normal = out * v.cos() + k * v.sin();
                // As often along the tube as anyhow in its tangent plane.
                let lean = rng.range(0.0, TAU) * if rng.unit() < 0.5 { 1.0 } else { 1e-9 };
                let dir = UnitVec3::along(
                    k.cross(out) * lean.cos() + (k * v.cos() - out * v.sin()) * lean.sin(),
                );
                let pose = Pose {
                    line: Line {
                        origin: torus.origin + out * big + normal * (small - depth)
                            - dir.get() * (big * rng.range(0.0, 2.0)),
                        dir,
                    },
                    torus,
                    radii: (big, small),
                };
                drawn += 1;
                let Ok(said) = pose.said() else { continue };
                answered += 1;
                counts[said] += 1;
                assert_eq!(Some(said), pose.crossings(), "{pose:?}, {depth:e} deep");
            }
            assert!(
                10 * answered >= 9 * drawn,
                "{big} {ratio}: {answered} of {drawn}"
            );
            assert!(drawn < 30 || counts[2] > 5, "{big} {ratio}: {counts:?}");
        }
    }
}

/// **A line is counted exactly wherever it runs**, and one that meets the
/// axis, or passes it by down to a rounding, as any other: there the distance
/// to the tube's core has a corner, and its greatest is at the axis. So with
/// lines along the axis, and a rounding off it.
#[test]
fn a_line_by_the_axis_is_counted_exactly() {
    let mut rng = Rng::from_seed(0x7e2);
    let mut counts = [0; 5];
    let (mut refused, mut met) = (0, 0);
    for i in 0..1_200 {
        let (torus, [x, y]) = turned(&mut rng);
        let big = rng.log_uniform(1e-2, 1e2);
        let small = big / rng.log_uniform(1.05, 5.0);
        let (k, angle) = (torus.dir.get(), rng.range(0.0, TAU));
        let (out, along) = (
            x * angle.cos() + y * angle.sin(),
            y * angle.cos() - x * angle.sin(),
        );
        let by = match i % 3 {
            0 => 0.0,
            1 => big * rng.log_uniform(1e-18, 1e-6),
            _ => big * rng.range(0.0, 1.5),
        };
        // Through the axis, past it, and along it.
        let lean = match i % 4 {
            0 => 0.0,
            1 => rng.log_uniform(1e-18, 1e-3),
            _ => rng.range(0.0, TAU),
        };
        let dir = UnitVec3::along(k * lean.cos() + along * lean.sin());
        let height = small * rng.range(-1.5, 1.5) * f64::from(i % 5 != 0);
        let pose = Pose {
            line: Line {
                origin: torus.origin + out * by + k * height
                    - dir.get() * (big * rng.range(-2.0, 2.0) * f64::from(i % 7 != 0)),
                dir,
            },
            torus,
            radii: (big, small),
        };
        let Ok(said) = pose.said() else {
            refused += 1;
            continue;
        };
        met += usize::from(i % 3 == 0);
        counts[said] += 1;
        // Along the axis itself the quartic is a square with no real root.
        let across = dir.get().cross(torus.dir.get()).norm();
        let along = i % 3 == 0 && across == 0.0;
        let crossings = pose.crossings().or(along.then_some(0));
        assert_eq!(Some(said), crossings, "{pose:?}");
    }
    assert!(refused < 24, "{refused} refused");
    assert!(met > 380, "{met} through the axis");
    assert!(
        counts[0] > 100 && counts[2] > 100 && counts[4] > 50,
        "{counts:?}"
    );
}

/// **A line that passes the tube within the band is no answer**, from either
/// side.
#[test]
fn a_touch_is_no_count() {
    let mut rng = Rng::from_seed(0x7e3);
    for _ in 0..400 {
        let (torus, [x, y]) = turned(&mut rng);
        let big = rng.log_uniform(1e-2, 3e2);
        let small = big / rng.log_uniform(1.5, 1e3);
        let (u, v) = (rng.range(0.0, TAU), rng.range(-1.2, 1.2));
        let (out, k) = (x * u.cos() + y * u.sin(), torus.dir.get());
        // On the outside of the tube, which bends one way.
        let normal = out * v.cos() + k * v.sin();
        let depth = band().escalate() * rng.range(-0.97, 0.97);
        let lean = rng.range(0.0, TAU);
        let dir =
            UnitVec3::along(k.cross(out) * lean.cos() + (k * v.cos() - out * v.sin()) * lean.sin());
        let origin = torus.origin + out * big + normal * (small - depth);
        let pose = Pose {
            line: Line {
                origin: origin - dir.get() * (big * rng.range(0.0, 2.0)),
                dir,
            },
            torus,
            radii: (big, small),
        };
        let said = pose.said();
        assert!(said.is_err(), "{pose:?}, {depth:e} deep: {said:?}");
    }
}

/// The crossings of the pose's box, none for a miss.
fn boxed(pose: &Pose, wide: f64) -> Result<Vec<Interval>, RootRefusal> {
    let (line, torus, (major, minor)) = pose.boxed(wide);
    Ok(match line_torus_roots(line, torus, major, minor, band())? {
        Roots::Certified(found) => found.roots().to_vec(),
        Roots::Miss => Vec::new(),
    })
}

/// How a line stands to a ring where its turns are hard to tell: along the
/// axis, near it, across it, where two turns are about to be one, where that
/// is on the tube, and where all three are.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stand {
    Along,
    Across,
    Pair,
    /// [`Self::Pair`], the tube through the place.
    Fold,
    Three,
    Any,
}

/// A line that stands so to a ring of radii 1 and `small`.
fn standing(rng: &mut Rng, stand: Stand, mut small: f64) -> Pose {
    let (torus, [x, y]) = turned(rng);
    let k = torus.dir.get();
    // By the line's point nearest the axis: how far off it, how high, and the
    // squared sine of its lean to the axis.
    let any = (
        rng.range(0.0, 1.2),
        rng.range(-1.5, 1.5) * small,
        rng.unit(),
    );
    let (by, high, square) = match stand {
        Stand::Along => (
            rng.range(0.0, 1.5) * f64::from(rng.unit() < 0.5),
            any.1,
            0.0,
        ),
        Stand::Across => (0.0, any.1, any.2),
        // `D′` is zero where the concave stretch ends.
        Stand::Pair | Stand::Fold => {
            let (square, u) = (rng.range(0.1, 0.95), rng.range(0.05, 0.9));
            // `D′ = s + e·h + √A·√(1 − u)` at `s = −√A·u·√(1 − u)`.
            let rise = (square * (1.0 - u)).sqrt() * (1.0 - u);
            let high = -rise / (1.0 - square).sqrt();
            if stand == Stand::Fold {
                let along = -(square * (1.0 - u)).sqrt() * u;
                small = (1.0 - square * u).hypot(high + along * (1.0 - square).sqrt());
            }
            (square * u.powf(1.5), high, square)
        }
        Stand::Three => (1.0, 0.0, 1.0),
        Stand::Any => any,
    };
    let dir = UnitVec3::along(k * (1.0 - square).sqrt() + y * square.sqrt());
    Pose {
        line: Line {
            origin: torus.origin + x * by + k * high - dir.get() * rng.range(-2.0, 2.0),
            dir,
        },
        torus,
        radii: (1.0, small),
    }
}

/// **A count over a box is every member's**, however the line stands to the
/// ring, and a box of no more than the numbers' own rounding is answered as
/// the numbers are.
///
/// Red where the turn in the concave stretch is left out, and where an end of
/// that stretch is taken to hold no member's turn.
#[test]
fn a_boxs_count_is_every_members() {
    let mut rng = Rng::from_seed(0x7e4);
    for stand in [
        Stand::Along,
        Stand::Across,
        Stand::Pair,
        Stand::Three,
        Stand::Any,
    ] {
        for wide in [0.0, 1e-12, 1e-9, 1e-6, 1e-3] {
            let (mut alone, mut answered) = (0, 0);
            for _ in 0..15 {
                let small = rng.log_uniform(0.02, 0.9);
                let pose = standing(&mut rng, stand, small);
                let boxed = boxed(&pose, wide);
                let point = pose.said();
                alone += usize::from(point.is_ok());
                let Ok(held) = boxed else { continue };
                answered += 1;
                assert_eq!(Some(held.len()), point.ok(), "{stand:?} {wide:e}: {pose:?}");
                for i in 0..6 {
                    let member = pose.near(wide, || match i {
                        0 | 1 => 1.0 - 2.0 * f64::from(rng.unit() < 0.5),
                        _ => rng.range(-1.0, 1.0),
                    });
                    let crossings = member.crossings().or((held.is_empty()).then_some(0));
                    assert_eq!(
                        Some(held.len()),
                        crossings,
                        "{stand:?} {wide:e}: {member:?}"
                    );
                }
                for pair in held.windows(2) {
                    assert!(pair[0].hi() < pair[1].lo(), "{stand:?} {wide:e}: {held:?}");
                }
            }
            assert!(
                wide > 1e-9 || answered == alone,
                "{stand:?} {wide:e}: {answered} of {alone}"
            );
        }
    }
}

/// **A line beside the tube that a member leans into is no count**, where
/// the numbers' own line is clear of it by more than the band: the box is of
/// the line's direction alone, about the point where it comes nearest, so
/// every member is as far off the tube there, and passes it a little way on.
///
/// Red where the side is read at the turn of one member alone.
#[test]
fn a_line_that_a_member_leans_into_the_tube_is_no_count() {
    let mut rng = Rng::from_seed(0xd1b);
    let wide = 0.03;
    let mut leaning = 0;
    for _ in 0..400 {
        let (torus, [x, y]) = turned(&mut rng);
        let small = rng.log_uniform(0.1, 0.9);
        let (u, v, w) = (
            rng.range(0.0, TAU),
            rng.range(0.0, TAU),
            rng.range(0.0, TAU),
        );
        let (out, round) = (x * u.cos() + y * u.sin(), y * u.cos() - x * u.sin());
        let normal = out * v.cos() + torus.dir.get() * v.sin();
        let along = round * w.cos() + normal.cross(round) * w.sin();
        let gap = band().escalate() * rng.range(1.5, 3.0);
        let pose = Pose {
            line: Line {
                origin: torus.origin + out + normal * (small + gap),
                dir: UnitVec3::along(along),
            },
            torus,
            radii: (1.0, small),
        };
        let leant = Pose {
            line: Line {
                dir: UnitVec3::along(pose.line.dir.get() - normal * (0.9 * wide)),
                ..pose.line
            },
            ..pose
        };
        // A turn that is a greatest is left by a lean, and none is made.
        if pose.crossings() == leant.crossings() {
            continue;
        }
        leaning += 1;
        let at = |l: Line<f64>, wide: f64| {
            let wide = |x: f64| Interval::from_bounds(x - wide, x + wide);
            Line {
                origin: l.origin.map(Interval::from_f64),
                dir: UnitVec3::along(l.dir.get().map(wide)),
            }
        };
        let radii = pose.radii;
        let got = line_torus_roots(
            at(pose.line, wide),
            at(torus, 0.0),
            Interval::from_f64(radii.0),
            Interval::from_f64(radii.1),
            band(),
        );
        assert!(got.is_err(), "{pose:?}: {got:?}");
    }
    assert!(leaning > 100, "{leaning}");
}

/// **A box whose members turn once or three times is no count where the two
/// turns that some lack are on either side of the tube**: the line's distance
/// stands still on the tube, so that members cross it there once or thrice.
///
/// Red where an end of the concave stretch that the numbers' own line does not
/// turn at is taken to hold no member's turn.
#[test]
fn a_pair_of_turns_that_some_members_have_is_no_count() {
    let mut rng = Rng::from_seed(0xf01d);
    let mut parted = 0;
    for _ in 0..400 {
        let pose = standing(&mut rng, Stand::Fold, 0.5);
        if pose.radii.1 > 0.95 {
            continue;
        }
        let wide = rng.log_uniform(1e-4, 1e-2);
        let counts: Vec<_> = (0..40)
            .filter_map(|_| pose.near(wide, || rng.range(-1.0, 1.0)).crossings())
            .collect();
        if counts.iter().all(|n| *n == counts[0]) {
            continue;
        }
        parted += 1;
        let got = boxed(&pose, wide);
        assert!(got.is_err(), "{wide:e} {counts:?} {pose:?}: {got:?}");
    }
    assert!(parted > 50, "{parted}");
}

/// **The turns of every member lie in the stretches**, whether or not the box
/// is answered: outside them the rate of the distance keeps one sign.
///
/// Red where `Mark::clear` always holds, where its rising half does, and where an
/// end of the concave stretch that the line does not turn at is left out.
#[test]
fn every_members_turns_are_in_the_stretches() {
    let mut rng = Rng::from_seed(0x7e8);
    let mut read = 0;
    for i in 0..6_000 {
        let stand = [Stand::Any, Stand::Pair, Stand::Three, Stand::Across][i % 4];
        let (small, wide) = (rng.log_uniform(0.02, 0.9), rng.log_uniform(1e-3, 0.3));
        let pose = standing(&mut rng, stand, small);
        // The line's origin alone moves, along one direction of space.
        let by = [0, 1, 2].map(|k| if k == i % 3 { wide } else { 0.0 });
        let x = |x: f64, by: f64| Interval::from_bounds(x - by, x + by);
        let o = pose.line.origin;
        let line = Line {
            origin: Point3::new(x(o.x, by[0]), x(o.y, by[1]), x(o.z, by[2])),
            dir: UnitVec3::along(pose.line.dir.get().map(|d| x(d, 0.0))),
        };
        let torus = Line {
            origin: pose.torus.origin.map(|o| x(o, 0.0)),
            dir: UnitVec3::along(pose.torus.dir.get().map(|d| x(d, 0.0))),
        };
        let on = LineOnTorus::new(line, torus, (x(1.0, 0.0), x(pose.radii.1, 0.0)));
        let Some(shape) = on.shape() else { continue };
        let (lo, hi) = shape.ends();
        if !on.ends_clear((lo, hi)) {
            continue;
        }
        read += 1;
        let stretches = on.stretches(&shape);
        let mut from = lo;
        let mut gaps = Vec::new();
        for s in &stretches {
            gaps.push((from, s.ends.0));
            from = s.ends.1;
        }
        gaps.push((from, hi));
        for part in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let at = o + Vec3::new(by[0], by[1], by[2]) * part;
            let (d, k) = (pose.line.dir.get(), pose.torus.dir.get());
            let rate = |t: f64| {
                let p = at + d * t - pose.torus.origin;
                let across = p - k * p.dot(k);
                p.dot(d) - across.dot(d) / across.norm()
            };
            for &(a, b) in &gaps {
                let (mut up, mut down) = (false, false);
                for n in 0..=400 {
                    let rate = rate(a + (b - a) * f64::from(n) / 400.0);
                    (up, down) = (up || rate > 1e-9, down || rate < -1e-9);
                }
                assert!(
                    !(up && down),
                    "{stand:?} {part}: a turn in {a}..{b}, {pose:?}"
                );
            }
        }
    }
    assert!(read > 3_000, "{read}");
}

/// **A box whose member crosses past the numbers' own clear range is no
/// miss**: the line runs beside the ring, its origin moves along it, and what
/// is past the range at one member is in the tube at another.
///
/// Red where `ends_clear` is left out: none is said, of two.
#[test]
fn a_box_that_carries_the_tube_past_its_ends_is_no_miss() {
    for s in [5.0, 6.0, 8.0] {
        let x = Interval::from_f64;
        let dir = Vec3::new(0.995, 0.1, 0.0);
        let found = line_torus_roots(
            Line {
                origin: Point3::new(
                    Interval::from_bounds(-0.195 - s, -0.195 + s),
                    x(1.95),
                    x(0.0),
                ),
                dir: UnitVec3::along(dir.map(x)),
            },
            Line {
                origin: Point3::origin(),
                dir: UnitVec3::along(Vec3::new(x(0.0), x(0.0), x(1.0))),
            },
            x(1.0),
            x(0.5),
            band(),
        );
        let member = Pose {
            line: Line {
                origin: Point3::new(-0.195 + s, 1.95, 0.0),
                dir: UnitVec3::along(dir),
            },
            torus: Line {
                origin: Point3::origin(),
                dir: UnitVec3::along(Vec3::new(0.0, 0.0, 1.0)),
            },
            radii: (1.0, 0.5),
        };
        assert_eq!(member.crossings(), Some(2), "{s}");
        assert!(!matches!(found, Ok(Roots::Miss)), "{s}: {found:?}");
    }
}
