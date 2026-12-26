//! **The two implicit faces' reading, searched for a loop that it
//! clears.** The answer it is held against is read apart from it, off the
//! surfaces' own evaluators and inverses in `f64`: a loop the two faces
//! share, traced point by point.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/pair_section/spline_implicit/faces.rs",
    "crates/geom-brep/src/pair_section/spline_implicit/faces/",
    "crates/geom-brep/src/pair_section/spline_implicit/sweep.rs",
    "crates/geom/src/surfaces/cone_slope.rs",
    "crates/geom-core/src/exact.rs",
];

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::{ConeSlope, Frame, Radius, RingTorus, Surface};
use geom_core::{Point3, Vec3};
use test_utils::fuzz;

use super::implicit_rows::band;
use super::{
    FaceChart, FaceEnds, FacesDeclined, FacesRead, ImplicitFace, RingAngles, read_implicit,
};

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
            | Surface::Sphere { frame, .. }
            | Surface::Torus { frame, .. } => frame,
            Surface::Cone(cone) => cone.apex_frame(),
            _ => unreachable!("an implicit face"),
        }
    }

    /// `p`'s distance off the axis, its chart's angle about it and its
    /// height. A cone's chart runs through the apex, so on the nappe below
    /// it the angle is the far side's.
    fn about(&self, p: P) -> (f64, f64, f64) {
        let f = self.frame();
        let q = p - f.origin();
        let (x, y, z) = (q.dot(f.u_ref()), q.dot(f.v_ref()), q.dot(f.axis()));
        let below = matches!(self.surface, Surface::Cone(_)) && z < 0.0;
        let (x, y) = if below { (-x, -y) } else { (x, y) };
        (x.hypot(y), y.atan2(x), z)
    }

    /// The signed distance of `p` off the surface, past it outward.
    pub(super) fn off(&self, p: P) -> f64 {
        let (rho, _, z) = self.about(p);
        match self.surface {
            Surface::Cylinder { radius, .. } => rho - radius.get(),
            Surface::Cone(cone) => {
                let (s, c) = cone.slope().sin_cos();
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
            Surface::Cone(cone) => self.surface.eval(a, s / cone.slope().cos()),
            Surface::Sphere { radius, .. } => self
                .surface
                .eval(a, (s / radius.get()).clamp(-1.0, 1.0).asin()),
            _ => self.surface.eval(a, s),
        }
    }

    /// [`Face::off`]'s gradient at `p`, a unit: the outward normal at a point
    /// of the surface. In closed form, since a difference over any step is
    /// no normal nearer a cone's apex than the step.
    pub(super) fn normal(&self, p: P) -> V {
        let f = self.frame();
        let q = p - f.origin();
        let z = q.dot(f.axis());
        let out = (q - f.axis() * z).normalize();
        match self.surface {
            Surface::Cylinder { .. } => out,
            Surface::Cone(cone) => {
                let (s, c) = cone.slope().sin_cos();
                out * c - f.axis() * if z < 0.0 { -s } else { s }
            }
            Surface::Sphere { .. } => q.normalize(),
            Surface::Torus { ring, .. } => (q - out * ring.major_radius()).normalize(),
            _ => unreachable!("an implicit face"),
        }
    }

    /// Whether the height `end` is the surface's own end and no edge of the
    /// face: a sphere's pole or a cone's apex.
    fn closes(&self, end: f64) -> bool {
        match self.surface {
            Surface::Sphere { radius, .. } => end.abs() >= radius.get(),
            Surface::Cone(_) => end == 0.0,
            _ => false,
        }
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
            for (end, past) in [
                (self.along.0, z - self.along.0),
                (self.along.1, self.along.1 - z),
            ] {
                // Past an apex is the other nappe, off the face.
                if past < 0.0 || !self.closes(end) {
                    room = room.min(past);
                }
            }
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
                surface: Surface::Cone(geom::Cone::at_apex(
                    frame,
                    ConeSlope::fixture_half_angle(rng.range(0.2, 1.2)),
                )),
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

/// A point inside the face: along each direction anywhere, or within `near`
/// metres of an end, an edge, a seam, a pole or an apex.
fn point(rng: &mut fuzz::Rng, f: &Face, near: f64) -> P {
    // `per` metres to a unit of the coordinate.
    let mut pick = |(lo, hi): (f64, f64), per: [f64; 2]| {
        let within = |per: f64| (near / per).min(hi - lo);
        match rng.below(4) {
            0 => rng.range(lo, lo + within(per[0])),
            1 => rng.range(hi - within(per[1]), hi),
            _ => rng.range(lo, hi),
        }
    };
    let along = match f.surface {
        Surface::Torus { ring, .. } => [ring.minor_radius(); 2],
        // The pole stands `near²/2r` above the circle `near` metres off it.
        Surface::Sphere { radius, .. } => [f.along.0, f.along.1].map(|end| {
            if f.closes(end) {
                2.0 * radius.get() / near
            } else {
                1.0
            }
        }),
        _ => [1.0; 2],
    };
    let s = pick(f.along, along);
    let rho = f.about(f.at(0.0, s)).0.max(1e-9);
    let a = pick(f.turn, [rho; 2]);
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
        Surface::Cone(cone) => {
            let slope = cone.slope();
            Surface::Cone(geom::Cone::at_apex(frame, slope))
        }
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
/// traced on `a` at 96 directions about `p` or more, each its first point on
/// `b` within `reach`. `None` where a direction meets none, and where the
/// loop cannot be followed past an axis.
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
    let out = |angle: f64| {
        let (s, c) = angle.sin_cos();
        let d = x * c + y * s;
        let past = |t: f64| b.off(on(d, t)) * depth <= 0.0;
        let step = |k: u32| reach * f64::from(k) / 64.0;
        let k = (1..=64).find(|&k| past(step(k)))?;
        let (mut lo, mut hi) = (step(k - 1), step(k));
        for _ in 0..50 {
            let m = 0.5 * (lo + hi);
            if past(m) {
                hi = m;
            } else {
                lo = m;
            }
        }
        Some(on(d, hi))
    };
    // Beside a pole or an apex a loop turns about the axis in a stretch no
    // longer than its distance off it, so the steps are halved until each is
    // short of that. A sliver of a loop has its two sides near each other
    // and its tail between two rays, however short the step across: so the
    // ray between has to meet the loop between the two as well.
    let short = |from: P, to: P| {
        let rho = |f: &Face| f.about(from).0.min(f.about(to).0);
        (to - from).norm() <= 0.25 * rho(a).min(rho(b))
    };
    let between = |from: P, m: P, to: P| {
        (m - from).norm() + (to - m).norm() <= 1.5 * (to - from).norm() + 1e-14
    };
    let mut room = f64::INFINITY;
    let mut from = (0.0, out(0.0)?);
    let mut to: Vec<_> = (1..=96)
        .rev()
        .map(|k| {
            let angle = TAU * f64::from(k) / 96.0;
            Some((angle, out(angle)?))
        })
        .collect::<Option<_>>()?;
    while let Some(&(angle, q)) = to.last() {
        let m = 0.5 * (from.0 + angle);
        let mid = out(m)?;
        if !(short(from.1, q) && between(from.1, mid, q)) {
            if angle - from.0 < 1e-12 {
                return None;
            }
            to.push((m, mid));
            continue;
        }
        room = room.min(a.inside(q)).min(b.inside(q));
        from = (angle, q);
        to.pop();
    }
    Some(room)
}

/// How many steps [`walked`] takes along each chart direction.
const STEPS: usize = 96;

/// **How many loops the two faces share that a grid can walk**:
/// a grid on `a`'s chart, closed up round a whole turn, whose cells the
/// section crosses are walked one to the next; a walk that comes back to its
/// start, each crossing inside `b`'s face by a cell's width, is a loop
/// inside both. One it cannot follow (a cell crossed twice) is none.
pub(super) fn walked(a: &Face, b: &Face) -> usize {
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
    let mut loops = 0;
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
                loops += 1;
                break;
            }
        }
    }
    loops
}

/// The world's frame at the origin.
pub(super) fn upright() -> Frame<f64> {
    Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x())
}

pub(super) fn answer(a: &Face, b: &Face) -> FacesRead {
    let pair = [(&a.surface, &a.read()), (&b.surface, &b.read())];
    read_implicit(pair, band())
}

pub(super) fn cleared(a: &Face, b: &Face) -> bool {
    matches!(answer(a, b), FacesRead::Clear(_))
}

/// The pair of the `k`th draw and what it holds, where the two share a loop.
type Draw<'a> = &'a dyn Fn(&mut fuzz::Rng, usize) -> Option<(Face, Face, String)>;

/// `loops` pairs of faces that share a loop, each from `draw`, read in turn:
/// none may clear.
fn none_clears(rng: &mut fuzz::Rng, loops: usize, draw: Draw<'_>) {
    let mut declined = Vec::<(FacesDeclined, u32)>::new();
    for k in 0..loops {
        let (a, b, what) = (0..10_000)
            .find_map(|_| draw(rng, k))
            .expect("a pair that shares a loop");
        match answer(&a, &b) {
            FacesRead::Declined(why) => match declined.iter_mut().find(|(w, _)| *w == why) {
                Some((_, n)) => *n += 1,
                None => declined.push((why, 1)),
            },
            FacesRead::Clear(_) => {
                panic!("{what} is cleared: {a:?} against {b:?}: {}", fuzz::replay())
            }
        }
    }
    println!("{loops} loops, declined {declined:?}");
}

/// **No small loop that the two faces share is cleared.** A face of each of
/// two random kinds, the second set against a point of the first at a point
/// of its own, their normals along one line, and pressed past it by a depth
/// from a few ε to a fiftieth of a metre: a loop from a few cells across
/// down to the least that ε admits. The points stand anywhere in the faces,
/// or within a few of the loop's widths of an edge, a corner, a seam, a pole
/// or an apex.
#[test]
fn no_loop_inside_two_implicit_faces_is_cleared() {
    let mut rng = fuzz::start("faces::implicit");
    let eps = band().zero_width().get();
    none_clears(&mut rng, fuzz::scaled(60), &|rng, _| {
        let a = face(rng, upright());
        let b = face(rng, upright());
        let depth = rng.log_uniform(3.0 * eps, 0.02);
        let near = depth.sqrt() * rng.log_uniform(0.3, 5.0);
        let (p, q) = (point(rng, &a, near), point(rng, &b, near));
        let (n, m) = (a.normal(p), b.normal(q));
        let m = if rng.below(2) == 0 { m } else { -m };
        let (x, u) = (square(rng, m), square(rng, n));
        [depth, -depth].into_iter().find_map(|depth| {
            let b = moved(&b, (q, m, x), (p + n * depth, n, u));
            let room = traced(&a, &b, p, 40.0 * depth.abs().sqrt())?;
            (room > eps).then(|| {
                let what = format!("a loop {depth:e} deep and {room:e} inside both faces");
                (a.clone(), b, what)
            })
        })
    });
}

/// **No wide loop is cleared either, wherever it winds**: a face of each of
/// two random kinds through one point at a random slant, where a loop may go
/// round a cylinder, a tube or a pole, across a whole turn's seam. Every
/// third pair shares two loops or more.
#[test]
fn no_wide_loop_inside_two_implicit_faces_is_cleared() {
    let mut rng = fuzz::start("faces::implicit_wide");
    none_clears(&mut rng, fuzz::scaled(30), &|rng, k| {
        let a = face(rng, upright());
        let b = face(rng, upright());
        let (p, q) = (point(rng, &a, 1.0), point(rng, &b, 1.0));
        let (n, m) = (b.normal(q), unit(rng));
        let (x, u) = (square(rng, n), square(rng, m));
        let b = moved(&b, (q, n, x), (p, m, u));
        let loops = walked(&a, &b).max(walked(&b, &a));
        let least = if k % 3 == 0 { 2 } else { 1 };
        (loops >= least).then(|| (a, b, format!("one of {loops} loops inside both faces")))
    });
}

/// **The oracle sees a loop leave a face beside an apex**: a ball whose
/// surface passes `1.7e-8` from a cone's apex cuts it in a loop round the
/// apex, a sliver `1e-4` long, `2e-6` wide and `1e-8` off the axis where it is
/// nearest. The face
/// holds `2.6` radians of its turn, and each ruling in it meets the ball
/// once, so what it holds of the loop is an arc from edge to edge. No ray
/// sees past the apex, so the oracle may also not follow the loop.
#[test]
fn a_loop_round_an_apex_leaves_a_face_short_of_a_turn() {
    let ball = Face {
        surface: Surface::Sphere {
            frame: Frame::new(P::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: Radius::new(0.580_623_600_290_933_7, band()).unwrap(),
        },
        turn: (0.0, TAU),
        along: (0.175, 0.483),
    };
    let apex = Point3::new(
        0.209_433_772_687_516_64,
        -0.502_774_620_708_738_6,
        0.201_193_741_630_058_6,
    );
    let frame = Frame::new(
        apex,
        Vec3::new(
            -0.197_349_056_100_152_16,
            -0.980_322_706_244_865_5,
            -0.004_554_303_143_424_532,
        ),
        Vec3::new(
            0.458_703_278_164_253_66,
            -0.088_233_958_855_187_78,
            -0.884_197_981_849_149_2,
        ),
    );
    let cone = Face {
        surface: Surface::Cone(geom::Cone::at_apex(
            frame,
            ConeSlope::fixture_half_angle(0.888_508_804_573_796_1),
        )),
        turn: (-2.194_071_811_330_884_4, 0.440_131_370_640_244_3),
        along: (0.0, 0.234),
    };
    // Between the loop's far end, 9.5e-5 up the ruling at -1.47, and the apex.
    let p = cone.at(-1.47, 4e-5);
    let room = traced(&cone, &ball, p, 1e-3);
    assert!(room.is_none_or(|r| r < 0.0), "{room:?}");
}
