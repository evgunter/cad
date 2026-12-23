//! **The two implicit faces' reading, searched for a loop that it
//! clears.** The answer it is held against is read apart from it, off the
//! surfaces' own evaluators and inverses in `f64`: a loop the two faces
//! share, traced point by point.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/pair_section/spline_implicit/faces.rs",
    "crates/geom-brep/src/pair_section/spline_implicit/faces/",
    "crates/geom-brep/src/pair_section/spline_implicit/sweep.rs",
];

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::{Frame, HalfAngle, Radius, RingTorus, Surface};
use geom_core::{Point3, Vec3};
use test_utils::fuzz;

use super::implicit_rows::band;
use super::{FaceChart, FaceEnds, FacesRead, ImplicitFace, RingAngles, read_implicit};

type P = Point3<f64>;
type V = Vec3<f64>;

/// A face on an implicit surface: the rectangle of its chart, along the
/// axis its heights, or a torus's angles round its tube.
#[derive(Clone, Debug)]
pub(super) struct Face {
    pub(super) surface: Surface<f64>,
    pub(super) turn: (f64, f64),
    pub(super) along: (f64, f64),
}

/// `a` turned by whole turns to be the first at or past `from`.
fn from(a: f64, from: f64) -> f64 {
    from + (a - from).rem_euclid(TAU)
}

impl Face {
    pub(super) fn read(&self) -> ImplicitFace<f64> {
        let whole = |(a, b): (f64, f64)| b - a >= TAU;
        let ends = if matches!(self.surface, Surface::Torus { .. }) {
            let angles = RingAngles {
                turn: self.turn,
                tube: self.along,
            };
            FaceEnds::Ring {
                edges: angles,
                holds: angles,
            }
        } else {
            FaceEnds::Axial(self.along)
        };
        debug_assert!(whole(self.turn) || self.turn.0 < self.turn.1);
        ImplicitFace {
            ends,
            chart: FaceChart {
                turn: self.turn,
                along: self.along,
            },
        }
    }

    pub(super) fn frame(&self) -> Frame<f64> {
        match self.surface {
            Surface::Cylinder { frame, .. }
            | Surface::Cone { frame, .. }
            | Surface::Sphere { frame, .. }
            | Surface::Torus { frame, .. } => frame,
            _ => unreachable!("an implicit face"),
        }
    }

    /// `p`'s distance off the axis, its angle about it and its height.
    fn about(&self, p: P) -> (f64, f64, f64) {
        let f = self.frame();
        let q = p - f.origin();
        let (x, y, z) = (q.dot(f.u_ref()), q.dot(f.v_ref()), q.dot(f.axis()));
        (x.hypot(y), y.atan2(x), z)
    }

    /// The signed distance of `p` off the surface, past it outward.
    pub(super) fn off(&self, p: P) -> f64 {
        let (rho, _, z) = self.about(p);
        match self.surface {
            Surface::Cylinder { radius, .. } => rho - radius.get(),
            Surface::Cone { half_angle, .. } => {
                let (s, c) = half_angle.get().sin_cos();
                rho * c - z.abs() * s
            }
            Surface::Sphere { radius, .. } => rho.hypot(z) - radius.get(),
            Surface::Torus { ring, .. } => {
                (rho - ring.major_radius()).hypot(z) - ring.minor_radius()
            }
            _ => unreachable!("an implicit face"),
        }
    }

    /// The point at the angle `a` about the axis, and `s` along the meridian
    /// as [`Face::along`] reads it.
    pub(super) fn at(&self, a: f64, s: f64) -> P {
        match self.surface {
            Surface::Cone { half_angle, .. } => self.surface.eval(a, s / half_angle.get().cos()),
            Surface::Sphere { radius, .. } => self
                .surface
                .eval(a, (s / radius.get()).clamp(-1.0, 1.0).asin()),
            _ => self.surface.eval(a, s),
        }
    }

    /// The outward normal at a point of the surface.
    pub(super) fn normal(&self, p: P) -> V {
        let h = 1e-5;
        let d = |e: V| (self.off(p + e * h) - self.off(p - e * h)) / (2.0 * h);
        Vec3::new(d(Vec3::unit_x()), d(Vec3::unit_y()), d(Vec3::unit_z())).normalize()
    }

    /// How far inside the face `p`, a point of its surface, stands off the
    /// nearest edge, in metres; negative past one.
    pub(super) fn inside(&self, p: P) -> f64 {
        let (rho, a, z) = self.about(p);
        let mut room = f64::INFINITY;
        if self.turn.1 - self.turn.0 < TAU {
            let a = from(a, self.turn.0);
            let (lo, hi) = (a - self.turn.0, self.turn.1 - a);
            // Past an end, the nearer of the two.
            room = room.min(
                rho * if hi >= 0.0 {
                    lo.min(hi)
                } else {
                    hi.max(-(TAU - lo))
                },
            );
        }
        if let Surface::Torus { ring, .. } = self.surface {
            if self.along.1 - self.along.0 < TAU {
                let v = from(z.atan2(rho - ring.major_radius()), self.along.0);
                let (lo, hi) = (v - self.along.0, self.along.1 - v);
                room = room.min(
                    ring.minor_radius()
                        * if hi >= 0.0 {
                            lo.min(hi)
                        } else {
                            hi.max(-(TAU - lo))
                        },
                );
            }
        } else {
            room = room.min(z - self.along.0).min(self.along.1 - z);
        }
        room
    }
}

fn unit(rng: &mut fuzz::Rng) -> V {
    loop {
        let v = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        let n = v.norm();
        if n > 0.1 && n <= 1.0 {
            return v / n;
        }
    }
}

/// A unit square to `n`.
fn square(rng: &mut fuzz::Rng, n: V) -> V {
    let v = unit(rng);
    let across = v - n * v.dot(n);
    if across.norm() > 0.1 {
        across.normalize()
    } else {
        square(rng, n)
    }
}

/// A face of a random kind and size about the origin, up to a turn wide.
fn face(rng: &mut fuzz::Rng, frame: Frame<f64>) -> Face {
    let turn = {
        let lo = rng.range(-PI, PI);
        let wide = if rng.below(3) == 0 {
            TAU
        } else {
            rng.range(0.3, 6.0)
        };
        (lo, lo + wide)
    };
    let radius = |r: f64| Radius::new(r, band()).unwrap();
    match rng.below(4) {
        0 => {
            let lo = rng.range(-1.0, 0.5);
            Face {
                surface: Surface::Cylinder {
                    frame,
                    radius: radius(rng.range(0.2, 1.0)),
                },
                turn,
                along: (lo, lo + rng.range(0.2, 1.5)),
            }
        }
        1 => {
            // Now and then a cone down to its apex.
            let lo = if rng.below(4) == 0 {
                0.0
            } else {
                rng.range(0.1, 0.5)
            };
            let along = (lo, lo + rng.range(0.2, 1.5));
            let below = rng.below(2) == 0;
            Face {
                surface: Surface::Cone {
                    frame,
                    half_angle: HalfAngle::new(rng.range(0.2, 1.2)).unwrap(),
                },
                turn,
                along: if below { (-along.1, -along.0) } else { along },
            }
        }
        2 => {
            let r = rng.range(0.2, 1.0);
            let lo = rng.range(-1.2, 0.8);
            let hi = (lo + rng.range(0.3, 2.5)).min(FRAC_PI_2);
            // Now and then a cap that holds its pole.
            Face {
                surface: Surface::Sphere {
                    frame,
                    radius: radius(r),
                },
                turn: if hi < FRAC_PI_2 { turn } else { (0.0, TAU) },
                along: (r * lo.sin(), r * hi.sin()),
            }
        }
        _ => {
            let major = rng.range(0.4, 1.2);
            let lo = rng.range(-PI, PI);
            let wide = if rng.below(4) == 0 {
                TAU
            } else {
                rng.range(0.3, 6.0)
            };
            Face {
                surface: Surface::Torus {
                    frame,
                    ring: RingTorus::new(major, major * rng.range(0.2, 0.8), band()).unwrap(),
                },
                turn,
                along: (lo, lo + wide),
            }
        }
    }
}

/// A point inside the face, `near` a corner's edges on some draws.
fn point(rng: &mut fuzz::Rng, f: &Face, near: f64) -> P {
    let mut pick = |(lo, hi): (f64, f64)| match rng.below(3) {
        0 => rng.range(lo, lo + near * (hi - lo)),
        1 => rng.range(hi - near * (hi - lo), hi),
        _ => rng.range(lo, hi),
    };
    let (a, s) = (pick(f.turn), pick(f.along));
    f.at(a, s)
}

/// `f` moved rigidly to stand at `p`, a point of it at `at` with the normal
/// `n`, its normal there `m`, spun about it so that `x`, square to `n`, goes
/// to `u`, square to `m`.
pub(super) fn moved(f: &Face, (at, n, x): (P, V, V), (p, m, u): (P, V, V)) -> Face {
    let (y, v) = (n.cross(x), m.cross(u));
    let turn = |d: V| u * d.dot(x) + v * d.dot(y) + m * d.dot(n);
    let old = f.frame();
    let axis = turn(old.axis()).normalize();
    let across = turn(old.u_ref());
    let frame = Frame::new(
        p + turn(old.origin() - at),
        axis,
        (across - axis * across.dot(axis)).normalize(),
    );
    let surface = match f.surface.clone() {
        Surface::Cylinder { radius, .. } => Surface::Cylinder { frame, radius },
        Surface::Cone { half_angle, .. } => Surface::Cone { frame, half_angle },
        Surface::Sphere { radius, .. } => Surface::Sphere { frame, radius },
        Surface::Torus { ring, .. } => Surface::Torus { frame, ring },
        _ => unreachable!("an implicit face"),
    };
    Face {
        surface,
        ..f.clone()
    }
}

/// **The least room a loop about `p` has inside both faces**, `p` a point
/// of `a` that `b` stands off by a depth of the sign of `off(p)`: the loop
/// traced on `a` at 96 directions about `p`, each its first point on `b`
/// within `reach`. `None` where a direction meets none.
pub(super) fn traced(a: &Face, b: &Face, p: P, reach: f64) -> Option<f64> {
    let n = a.normal(p);
    let x = if n.x.abs() < 0.7 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    let x = (x - n * x.dot(n)).normalize();
    let y = n.cross(x);
    // The point of `a` over the tangent plane at `x·cos + y·sin`, `t` out.
    let on = |d: V, t: f64| {
        let mut q = p + d * t;
        for _ in 0..30 {
            q = q - a.normal(q) * a.off(q);
        }
        q
    };
    let depth = b.off(p);
    let mut room = f64::INFINITY;
    for k in 0..96 {
        let (s, c) = (TAU * f64::from(k) / 96.0).sin_cos();
        let d = x * c + y * s;
        let (mut lo, mut hi) = (0.0, 0.0);
        for step in 1..=64 {
            let t = reach * f64::from(step) / 64.0;
            if b.off(on(d, t)) * depth <= 0.0 {
                hi = t;
                break;
            }
            lo = t;
        }
        if hi == 0.0 {
            return None;
        }
        for _ in 0..50 {
            let m = 0.5 * (lo + hi);
            if b.off(on(d, m)) * depth <= 0.0 {
                hi = m;
            } else {
                lo = m;
            }
        }
        let q = on(d, hi);
        room = room.min(a.inside(q)).min(b.inside(q));
    }
    Some(room)
}

/// How many steps [`walked`] takes along each chart direction.
const STEPS: usize = 96;

/// **Whether the two faces share a loop wide enough for a grid to walk**:
/// a grid on `a`'s chart, closed up round a whole turn, whose cells the
/// section crosses are walked one to the next; a walk that comes back to its
/// start, each crossing inside `b`'s face by a cell's width, is a loop
/// inside both. One it cannot follow (a cell crossed twice) is none.
pub(super) fn walked(a: &Face, b: &Face) -> bool {
    let n = STEPS;
    let torus = matches!(a.surface, Surface::Torus { .. });
    let wraps = [
        a.turn.1 - a.turn.0 >= TAU,
        torus && a.along.1 - a.along.0 >= TAU,
    ];
    let lerp = |(lo, hi): (f64, f64), t: f64| lo + (hi - lo) * t / n as f64;
    let at = |i: f64, j: f64| a.at(lerp(a.turn, i), lerp(a.along, j));
    let node = |[i, j]: [usize; 2]| at(i as f64, j as f64);
    let above: Vec<bool> = (0..=n)
        .flat_map(|i| (0..=n).map(move |j| [i, j]))
        .map(|ij| b.off(node(ij)) > 0.0)
        .collect();
    let up = |[i, j]: [usize; 2]| above[i * (n + 1) + j];
    // A crossing of the section with the grid's edge from `lo` along `axis`,
    // where one is: how far inside `b`'s face, less the edge's length.
    let room = |lo: [usize; 2], axis: usize| {
        let mut hi = lo;
        hi[axis] += 1;
        let side = up(lo);
        let (mut s, mut t) = (0.0, 1.0);
        let on = |t: f64| {
            let mut x = lo.map(|k| k as f64);
            x[axis] += t;
            at(x[0], x[1])
        };
        for _ in 0..40 {
            let m = 0.5 * (s + t);
            if (b.off(on(m)) > 0.0) == side {
                s = m;
            } else {
                t = m;
            }
        }
        let wide = (node(hi) - node(lo)).norm();
        b.inside(on(t)) - 2.0 * wide
    };
    // The four edges of a cell: its corner, the axis, and the step to the
    // cell past it.
    let sides = |[i, j]: [usize; 2]| {
        [
            ([i, j], 0, (1, false)),
            ([i, j + 1], 0, (1, true)),
            ([i, j], 1, (0, false)),
            ([i + 1, j], 1, (0, true)),
        ]
    };
    let crossed = |cell: [usize; 2]| {
        sides(cell)
            .into_iter()
            .filter(|&(lo, axis, _)| {
                let mut hi = lo;
                hi[axis] += 1;
                up(lo) != up(hi)
            })
            .collect::<Vec<_>>()
    };
    let mut seen = vec![false; n * n];
    for start in (0..n * n).map(|k| [k / n, k % n]) {
        let mut cell = start;
        let mut came: Option<(usize, bool)> = None;
        loop {
            let k = cell[0] * n + cell[1];
            let out = crossed(cell);
            if seen[k] || out.len() != 2 {
                break;
            }
            seen[k] = true;
            // On past the side it did not come in by.
            let Some(&(lo, axis, step)) = out.iter().find(|&&(.., step)| Some(step) != came) else {
                break;
            };
            if room(lo, axis) <= 0.0 {
                break;
            }
            let (along, forward) = step;
            cell[along] = match (cell[along], forward) {
                (0, false) if wraps[along] => n - 1,
                (0, false) => break,
                (x, true) if x + 1 == n && wraps[along] => 0,
                (x, true) if x + 1 == n => break,
                (x, true) => x + 1,
                (x, false) => x - 1,
            };
            came = Some((along, !forward));
            if cell == start {
                return true;
            }
        }
    }
    false
}

/// The world's frame at the origin.
pub(super) fn upright() -> Frame<f64> {
    Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x())
}

pub(super) fn cleared(a: &Face, b: &Face) -> bool {
    let pair = [(&a.surface, &a.read()), (&b.surface, &b.read())];
    matches!(read_implicit(pair, band()), FacesRead::Clear(_))
}

/// **No loop that the two faces share is cleared.** A face of each of two
/// random kinds, the second set against a random point of the first at a
/// random point of its own, their normals along one line, and pressed past
/// it by a depth from a few ε to a tenth of a metre. Where the loop the two
/// cut about the point lies inside both faces by the band, the pair must
/// not clear.
#[test]
fn no_loop_inside_two_implicit_faces_is_cleared() {
    let mut rng = fuzz::start("faces::implicit");
    let eps = band().zero_width().get();
    for _ in 0..fuzz::scaled(100) {
        let a = face(&mut rng, upright());
        let b = face(&mut rng, upright());
        let near = rng.log_uniform(1e-4, 1.0);
        let (p, q) = (point(&mut rng, &a, near), point(&mut rng, &b, near));
        let (n, m) = (a.normal(p), b.normal(q));
        let m = if rng.below(2) == 0 { m } else { -m };
        let depth = rng.log_uniform(3.0 * eps, 0.1) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let (x, u) = (square(&mut rng, m), square(&mut rng, n));
        let b = moved(&b, (q, m, x), (p + n * depth, n, u));
        let Some(room) = traced(&a, &b, p, 40.0 * depth.abs().sqrt()) else {
            continue;
        };
        if room <= eps {
            continue;
        }
        assert!(
            !cleared(&a, &b),
            "a loop {depth:e} deep and {room:e} inside both faces is cleared: {a:?} against \
             {b:?}: {}",
            fuzz::replay()
        );
    }
}

/// **No wide loop is cleared either, wherever it winds**: a face of each of
/// two random kinds through one point at a random slant, where a loop may go
/// round a cylinder, a tube or a pole, across a whole turn's seam. Where a
/// grid walks one inside both faces, the pair must not clear.
#[test]
fn no_wide_loop_inside_two_implicit_faces_is_cleared() {
    let mut rng = fuzz::start("faces::implicit_wide");
    for _ in 0..fuzz::scaled(200) {
        let a = face(&mut rng, upright());
        let b = face(&mut rng, upright());
        let (p, q) = (point(&mut rng, &a, 1.0), point(&mut rng, &b, 1.0));
        let (n, m) = (b.normal(q), unit(&mut rng));
        let (x, u) = (square(&mut rng, n), square(&mut rng, m));
        let b = moved(&b, (q, n, x), (p, m, u));
        assert!(
            !((walked(&a, &b) || walked(&b, &a)) && cleared(&a, &b)),
            "a loop inside both faces is cleared: {a:?} against {b:?}: {}",
            fuzz::replay()
        );
    }
}
