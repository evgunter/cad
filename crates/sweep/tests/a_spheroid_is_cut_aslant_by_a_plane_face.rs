//! **A solid spheroid cut by planes that are not square to its axis,
//! through the public boolean**: a brick across the wall, a brick through
//! the whole body, a half-space, a slab and a second cut of a cut body, at
//! ratios from a hundredth to a hundred, each measured against its closed
//! form.
//!
//! The closed forms are a unit ball's. The map that scales the axis by
//! `1/c` and across it by `1/a` takes the spheroid to the unit ball and each
//! plane to a plane, and every volume by `1/a²c`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::test_support::RawEnds as _;
use geom_core::{Affine3, Decide, Interval, Point3, Real as _, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, spheroid_zone};
use topo::{AtRestBody, BooleanError, BooleanResult};

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

/// Prolate and oblate, near a sphere and far from one; the widest only
/// where a coordinate's rounding stays under ε.
fn planed() -> impl Iterator<Item = (f64, f64)> {
    [
        (1.0, 1.5),
        (1.5, 1.0),
        (0.01, 1.0),
        (1.0, 0.01),
        (1.0, 100.0),
        (100.0, 1.0),
    ]
    .into_iter()
    .filter(|&(a, c): &(f64, f64)| tol().eps() > 1e-10 || a.max(c) < 10.0)
}

/// [`planed`] that a brick's corner may cross: the far ones only where ε is
/// fine beside their least bend. A corner's side of the wall is read over the
/// wall's bend there, whatever its edges' angles, and a coarse band holds
/// that.
pub(crate) fn radii() -> impl Iterator<Item = (f64, f64)> {
    planed().filter(|&(a, c)| {
        let (least, most) = (a.min(c), a.max(c));
        least * least / most > 2e4 * tol().eps()
    })
}

/// A fixed sequence of numbers in the unit interval (SplitMix64).
struct Draws(u64);

impl Draws {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        #[expect(clippy::cast_precision_loss, reason = "53 bits, which an f64 holds")]
        let top = ((z ^ (z >> 31)) >> 11) as f64;
        top / 2.0_f64.powi(53)
    }

    fn between(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// A direction, each as likely as another.
    fn way(&mut self) -> Vec3<f64> {
        let z = self.between(-1.0, 1.0);
        let (s, c) = self.between(0.0, 2.0 * PI).sin_cos();
        let across = (1.0 - z * z).sqrt();
        Vec3::new(across * c, z, across * s)
    }
}

pub(crate) fn egg<T: Decide + topo::AtRestPolicy<Finished = AtRestBody<T>>>(
    (a, c): (f64, f64),
) -> AtRestBody<T> {
    let whole = spheroid_zone::<T>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol());
    finished("egg", whole, tol())
}

/// The brick of these sides, each in the spheroid's radius along it.
pub(crate) fn block<T: Decide + topo::AtRestPolicy<Finished = AtRestBody<T>>>(
    (a, c): (f64, f64),
    [x, y, z]: Sides,
) -> AtRestBody<T> {
    let by = |(lo, hi): (f64, f64), r: f64| (lo * r, hi * r);
    finished(
        "block",
        brick::<T>(by(x, a), by(y, c), by(z, a), tol()),
        tol(),
    )
}

pub(crate) type Sides = [(f64, f64); 3];

pub(crate) fn moved(body: &AtRestBody<f64>) -> AtRestBody<f64> {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(0.3, 0.5, 0.7).normalize(),
        0.83,
    ) * Affine3::translation(Vec3::new(0.7, -3.1, 0.4));
    let rigid = geom_core::test_support::rigid(&turn, tol());
    finished("moved", topo::transform_rigid(body, &rigid).unwrap(), tol())
}

pub(crate) type Op =
    fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

/// `op` of the two, at rest, with its volume `want` within the measure's own
/// bound and rounding, a part of the `parts` that it is summed from.
#[track_caller]
pub(crate) fn measures(
    at: &str,
    op: Op,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    (want, parts): (f64, f64),
) -> AtRestBody<f64> {
    let made = op(a, b, tol()).unwrap_or_else(|e| panic!("{at}: {e:?}"));
    let made = made.body().unwrap_or_else(|| panic!("{at}: empty"));
    let made = finished(at, made.body.clone(), tol());
    let read = topo::mass_properties(&made, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{at}: {e:?}"))
        .enclosure;
    let slack = read.volume_pad + 1e-13 * parts;
    assert!(
        (read.volume - want).abs() <= slack,
        "{at}: {} against {want}, bound {}",
        read.volume,
        read.volume_pad
    );
    made
}

/// The volumes of a pair: the spheroid's, the other's and what they share.
#[derive(Clone, Copy)]
pub(crate) struct Volumes {
    pub(crate) egg: f64,
    pub(crate) other: f64,
    pub(crate) shared: f64,
}

/// Every op on the two measures its closed form.
#[track_caller]
pub(crate) fn every_op(at: &str, (e, o): (&AtRestBody<f64>, &AtRestBody<f64>), v: Volumes) {
    let parts = v.egg + v.other;
    for (name, op, of, want) in [
        ("∪", topo::union as Op, (e, o), parts - v.shared),
        ("egg ∖", topo::subtract as Op, (e, o), v.egg - v.shared),
        ("∖ egg", topo::subtract as Op, (o, e), v.other - v.shared),
        ("∩", topo::intersect as Op, (e, o), v.shared),
    ] {
        let _made = measures(&format!("{at}: {name}"), op, of, (want, parts));
    }
}

/// `∫∫ f` over the rectangle, by Simpson's rule on 1000 steps a side: past
/// rounding on the smooth heights read here, whose rectangles stay well
/// inside the disc.
fn over((y0, y1): (f64, f64), (z0, z1): (f64, f64), f: impl Fn(f64, f64) -> f64) -> f64 {
    let n = 1000_u32;
    let weight = |i: u32| match i {
        0 => 1.0,
        i if i == n => 1.0,
        i if i % 2 == 1 => 4.0,
        _ => 2.0,
    };
    let (dy, dz) = ((y1 - y0) / f64::from(n), (z1 - z0) / f64::from(n));
    let mut sum = 0.0;
    for i in 0..=n {
        for j in 0..=n {
            let at = f(y0 + dy * f64::from(i), z0 + dz * f64::from(j));
            sum += weight(i) * weight(j) * at;
        }
    }
    sum * dy * dz / 9.0
}

/// Half the unit ball's chord at `(y, z)`.
fn half_chord(y: f64, z: f64) -> f64 {
    (1.0 - y * y - z * z).sqrt()
}

const Y: (f64, f64) = (-0.3, 0.35);
const Z: (f64, f64) = (-0.32, 0.3);

pub(crate) fn volumes((a, c): (f64, f64), sides: Sides, shared: f64) -> Volumes {
    let unit = a * a * c;
    let block: f64 = sides.iter().map(|(lo, hi)| hi - lo).product();
    Volumes {
        egg: 4.0 / 3.0 * PI * unit,
        other: block * unit,
        shared: shared * unit,
    }
}

/// The bricks across the wall at the equator, off the seam and on it, and
/// the ones through the body across its axis and along it, with what each
/// shares with the unit ball.
fn bricks() -> [(&'static str, Sides, f64); 4] {
    let across = over(Y, Z, |y, z| half_chord(y, z) - 0.5);
    let through = over(Y, Z, |y, z| 2.0 * half_chord(y, z));
    [
        ("off the seam", [(-2.0, -0.5), Y, Z], across),
        ("on the seam", [(0.5, 2.0), Y, Z], across),
        ("through the wall", [(-3.0, 3.0), Y, Z], through),
        ("through the poles", [Y, (-3.0, 3.0), Z], through),
    ]
}

/// **A brick across a spheroid's wall builds under every op at every
/// ratio**, on the seam and off it, and through the whole body.
///
/// Mutants: an aslant section read as the parallel beside it; the ring path
/// walked on the edges and not on their images.
#[test]
fn a_brick_across_the_wall_builds_at_every_ratio() {
    let bricks = bricks();
    for radii in radii() {
        for &(name, sides, shared) in &bricks {
            let v = volumes(radii, sides, shared);
            every_op(
                &format!("{radii:?}, {name}"),
                (&egg(radii), &block(radii, sides)),
                v,
            );
        }
    }
}

/// [`a_brick_across_the_wall_builds_at_every_ratio`], moved: across the wall
/// and through it.
#[test]
fn a_brick_across_the_wall_builds_where_it_is_moved() {
    let bricks = bricks();
    for radii in radii() {
        for &(name, sides, shared) in [&bricks[0], &bricks[2]] {
            let v = volumes(radii, sides, shared);
            every_op(
                &format!("{radii:?}, {name}, moved"),
                (&moved(&egg(radii)), &moved(&block(radii, sides))),
                v,
            );
        }
    }
}

/// The share of the unit ball past a plane `height` from its centre.
fn cap(height: f64) -> f64 {
    PI * (2.0 - 3.0 * height + height.powi(3)) / 3.0
}

/// The brick `high` from the plane of unit normal `n`, `off` along it from
/// the centre, on, and past the body on every other side.
fn past((a, c): (f64, f64), n: Vec3<f64>, off: f64, high: f64) -> AtRestBody<f64> {
    let far = 3.0 * a.max(c);
    let up = Vec3::unit_y();
    let square = up.cross(n);
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        square.normalize(),
        square.norm().atan2(up.dot(n)),
    );
    let turn = Affine3::translation(n * off) * turn;
    let half = brick::<f64>((-far, far), (0.0, high), (-far, far), tol());
    let rigid = geom_core::test_support::rigid(&turn, tol());
    finished("half", topo::transform_rigid(&half, &rigid).unwrap(), tol())
}

/// How far the tangent plane of normal `n` stands from the centre.
fn support((a, c): (f64, f64), n: Vec3<f64>) -> f64 {
    (n.x * a).hypot(n.z * a).hypot(n.y * c)
}

/// The volumes of the spheroid, the brick [`past`] the plane of normal `n`
/// `height` of the way to its tangent plane, and what the two share.
fn halved((a, c): (f64, f64), n: Vec3<f64>, height: f64) -> (AtRestBody<f64>, Volumes) {
    let far = 3.0 * a.max(c);
    let unit = a * a * c;
    let half = past((a, c), n, height * support((a, c), n), far);
    let v = Volumes {
        egg: 4.0 / 3.0 * PI * unit,
        other: 4.0 * far.powi(3),
        shared: cap(height) * unit,
    };
    (half, v)
}

/// The unit normal `tilt` off the axis, towards the azimuth `about`.
fn leant(tilt: f64, about: f64) -> Vec3<f64> {
    let ((s, c), (sin, cos)) = (tilt.sin_cos(), about.sin_cos());
    Vec3::new(s * cos, c, s * sin)
}

/// **An oblique half-space builds at every ratio**, under every op, where its
/// plane crosses the axis inside the body. A lean by which the section's two
/// semi-axes differ by about ε is among them: the section is the ellipse it
/// is there too, and not a circle beside the wall.
///
/// Mutants: an aslant section read as the parallel beside it; one whose
/// semi-axes are within the band of each other read as a circle.
#[test]
fn an_oblique_half_space_builds_at_every_ratio() {
    for radii in planed() {
        let e = egg(radii);
        let slight = |times: f64| (times * tol().eps() / radii.0).sqrt();
        for (tilt, level) in [
            (0.5, 0.3),
            (1.2, 0.1),
            (1e-2, -0.4),
            (slight(0.5), 0.2),
            (slight(1.5), 0.2),
            (slight(5.0), 0.2),
            (slight(20.0), 0.2),
        ] {
            let n = leant(tilt, 0.6);
            let height = level * radii.1 * n.y / support(radii, n);
            let (half, v) = halved(radii, n, height);
            let at = format!("{radii:?}, tilted {tilt} at {level}");
            every_op(&at, (&e, &half), v);
            let of = (&moved(&e), &moved(&half));
            let want = (v.egg - v.shared, v.egg);
            let _made = measures(&format!("{at}, moved"), topo::subtract, of, want);
        }
    }
}

/// **A half-space at any lean, azimuth and height builds**, whether or not its
/// section meets the body's seam or goes round its axis: directions drawn at
/// random, some nearly along the axis and some nearly square to it.
///
/// Mutant: a section wholly inside a face not cut in.
#[test]
fn a_half_space_drawn_at_random_builds_at_every_ratio() {
    let mut draws = Draws(11);
    for radii in planed() {
        let e = egg(radii);
        for k in 0..12 {
            let about = draws.between(0.0, 2.0 * PI);
            let slight = 10.0_f64.powf(draws.between(-4.0, -1.0));
            let n = match k % 3 {
                0 => leant(slight, about),
                1 => leant(FRAC_PI_2 - slight, about),
                _ => draws.way(),
            };
            let height = draws.between(-0.95, 0.95);
            let (half, v) = halved(radii, n, height);
            let at = format!("{radii:?}, along {n:?} at {height}");
            for (op, want) in [
                (topo::subtract as Op, v.egg - v.shared),
                (topo::intersect as Op, v.shared),
            ] {
                let _made = measures(&at, op, (&e, &half), (want, v.egg));
            }
        }
    }
}

/// **A slab that leans across the wall's side away from the seam builds**.
/// Both sections lie inside the wall, and the ring of it between them holds
/// neither pole and no part of the seam.
///
/// Mutant: the pole beyond a section read the equator's radius up the axis,
/// which on a flat spheroid is past the nearer plane.
#[test]
fn a_leaning_slab_away_from_the_seam_builds() {
    let (near, away) = (0.5, 0.8);
    for radii @ (a, c) in planed() {
        let e = egg(radii);
        for lean in [0.4_f64, -0.4] {
            // The normal of the plane that the unit ball's `lean` up from the
            // equator, opposite the seam, goes to.
            let n = Vec3::new(-lean.cos() / a, lean.sin() / c, 0.0).normalize();
            let support = support(radii, n);
            let high = (away - near) * support;
            let v = Volumes {
                egg: 4.0 / 3.0 * PI * a * a * c,
                other: 36.0 * a.max(c).powi(2) * high,
                shared: (cap(near) - cap(away)) * a * a * c,
            };
            let slab = past(radii, n, near * support, high);
            every_op(&format!("{radii:?}, a slab at {lean}"), (&e, &slab), v);
        }
    }
}

/// A refusal by the bend that a wall charges a corner's side of it.
fn charged_in_band(e: &BooleanError) -> bool {
    let told = format!("{e:?}");
    told.contains("SectorSideCurved")
        && (told.starts_with("CurvedSectorSideUnsupported") || told.starts_with("Escalated"))
}

/// At most a tenth refused by that bend, or half at a coarse band.
#[track_caller]
fn few_charged(charged: usize, asked: usize) {
    let most = asked / if tol().eps() > 1e-8 { 2 } else { 10 };
    assert!(charged <= most, "{charged} of {asked}");
}

/// **A brick turned any way builds**, its corners off the wall and its base
/// inside the body or past it. A few are refused, and more at a coarse band, as
/// they are on a sphere: a corner's side of the wall is charged the wall's
/// bend, and is left in the band.
///
/// Mutants: a ring path's travel not mapped onto the image; a section wholly
/// inside a face not cut in.
#[test]
fn a_turned_brick_builds_at_every_ratio() {
    let mut draws = Draws(5);
    let (mut asked, mut charged) = (0, 0);
    for radii @ (a, c) in radii() {
        let e = egg(radii);
        let unit = a * a * c;
        // A body's vector or point as the unit ball's.
        let image = |v: Vec3<f64>| Vec3::new(v.x / a, v.y / c, v.z / a);
        for k in 0..6 {
            // Every line along the brick through its base meets the body: the
            // base's points are within 0.65 of the centre on the ball.
            let (x, about) = (draws.way(), draws.between(0.0, 2.0 * PI));
            let y = x.cross(draws.way()).normalize();
            let z = x.cross(y);
            let mid = draws.way() * draws.between(0.05, 0.25);
            let mid = Vec3::new(mid.x * a, mid.y * c, mid.z * a);
            let half = |way: Vec3<f64>, share: f64| share / image(way).norm();
            let (h, w) = (
                half(y, draws.between(0.1, 0.2)),
                half(z, draws.between(0.1, 0.2)),
            );
            let far = 3.0 / image(x).norm();
            let through = k % 2 == 1;
            let near = if through { -far } else { 0.0 };
            let block = brick::<f64>((near, far), (-h, h), (-w, w), tol());
            let frame = geom_core::Mat3::from_cols(x, y, z);
            let rigid = geom_core::test_support::rigid(&Affine3::from_parts(frame, mid), tol());
            let block = finished(
                "block",
                topo::transform_rigid(&block, &rigid).unwrap(),
                tol(),
            );
            // Along `mid + y·v + z·w + x·t` the ball's form is a quadratic.
            let reach = |v: f64, w: f64| {
                let (o, d) = (image(mid + y * v + z * w), image(x));
                let (half, square) = (o.dot(d), d.norm_squared());
                let root = (half * half - square * (o.norm_squared() - 1.0)).sqrt();
                let t = |sign: f64| (sign * root - half) / square;
                t(1.0) - if through { t(-1.0) } else { 0.0 }
            };
            let v = Volumes {
                egg: 4.0 / 3.0 * PI * unit,
                other: (far - near) * 4.0 * h * w,
                shared: over((-h, h), (-w, w), reach),
            };
            let at = format!("{radii:?}, brick {k}, {about}");
            asked += 1;
            let union = topo::union(&e, &block, tol());
            if union.as_ref().is_err_and(charged_in_band) {
                charged += 1;
                continue;
            }
            every_op(&at, (&e, &block), v);
        }
    }
    few_charged(charged, asked);
}

/// **A flat across the mouth of a hole builds** opposite the seam, where the
/// meridian through the middle of the flat's section runs into the hole: the
/// wall is cut along another beside it. The holes differ in which meridian is
/// the first to clear them.
///
/// Mutant: a spheroid cut along its section's own meridian or not at all.
#[test]
fn a_flat_across_the_mouth_of_a_hole_builds() {
    let (floor, flat) = (0.5, 0.9);
    // A small body's wall bends at the hole's corners by about ε.
    for radii @ (a, c) in radii().filter(|&(a, c)| a.min(c) >= 1.0) {
        let unit = a * a * c;
        let out = block(radii, [(-2.0, -flat), (-2.0, 2.0), (-2.0, 2.0)]);
        for (y, z) in [
            ((-0.1, 0.1), (-0.1, 0.1)),
            ((-0.1, 0.1), (-0.3, 0.3)),
            ((0.05, 0.2), (-0.1, 0.25)),
        ] {
            let at = format!("{radii:?}, a hole over {y:?} and {z:?}");
            let hole = |from: f64| over(y, z, |y, z| half_chord(y, z) - from) * unit;
            let solid = 4.0 / 3.0 * PI * unit;
            let drill = block(radii, [(-1.5, -floor), y, z]);
            let holed = measures(
                &at,
                topo::subtract,
                (&egg(radii), &drill),
                (solid - hole(floor), solid),
            );
            let v = Volumes {
                egg: solid - hole(floor),
                other: 16.0 * (2.0 - flat) * unit,
                shared: cap(flat) * unit - hole(flat),
            };
            every_op(&at, (&holed, &out), v);
        }
    }
}

/// **Holes through the wall go with the side of a cut that they are on**,
/// where the cut runs clear of every one and beside one of them: the path
/// that tells a hole's side passes the others. A hole refused by the bend at its
/// corners, as [`a_turned_brick_builds_at_every_ratio`]'s bricks are, is not made.
#[test]
fn a_cut_beside_holes_leaves_each_on_its_side() {
    let mut draws = Draws(23);
    let (mut asked, mut charged) = (0, 0);
    for radii @ (a, c) in radii() {
        let unit = a * a * c;
        let solid = 4.0 / 3.0 * PI * unit;
        for k in 0..2 {
            let n = draws.way();
            let x = n.cross(draws.way()).normalize();
            let z = x.cross(n);
            let reach = support(radii, n);
            let image = |v: Vec3<f64>| Vec3::new(v.x / a, v.y / c, v.z / a);
            // Clear of the body, both ways along a tunnel from its middle.
            let far = 3.0 / image(x).norm();
            // Three square tunnels along `x`, two past the plane and one short of
            // it, the first of them a hundredth of the body's height off. Their
            // middles are placed on the ball, `up` from the plane's image.
            let ball = |v: Vec3<f64>| Vec3::new(v.x * a, v.y * c, v.z * a);
            let up_there = ball(n) / reach;
            let beside = up_there.cross(image(x)).normalize();
            let half = 0.05 / image(n).norm();
            let (mut e, mut left) = (egg(radii), [0.0, 0.0]);
            for (up, across) in [(0.06, 0.1), (0.35, -0.3), (-0.3, 0.2)] {
                let mid = ball(up_there * up + beside * across);
                let wide = 0.05 / image(z).norm();
                let block = brick::<f64>((-far, far), (-half, half), (-wide, wide), tol());
                let frame = geom_core::Mat3::from_cols(x, n, z);
                let rigid = geom_core::test_support::rigid(&Affine3::from_parts(frame, mid), tol());
                let block = finished(
                    "block",
                    topo::transform_rigid(&block, &rigid).unwrap(),
                    tol(),
                );
                let chord = |v: f64, w: f64| {
                    let (o, d) = (image(mid + n * v + z * w), image(x));
                    let (half, square) = (o.dot(d), d.norm_squared());
                    2.0 * (half * half - square * (o.norm_squared() - 1.0)).sqrt() / square
                };
                asked += 1;
                let holed = topo::subtract(&e, &block, tol());
                if holed.as_ref().is_err_and(charged_in_band) {
                    charged += 1;
                    continue;
                }
                left[usize::from(up < 0.0)] += over((-half, half), (-wide, wide), chord);
                let whole = solid - left[0] - left[1];
                let at = format!("{radii:?}, {k}, the hole at {up}");
                e = measures(&at, topo::subtract, (&e, &block), (whole, solid));
            }
            let plane = past(radii, n, 0.0, 3.0 * a.max(c));
            for (op, side, without) in [
                (topo::intersect as Op, "past", left[0]),
                (topo::subtract as Op, "short of", left[1]),
            ] {
                let at = format!("{radii:?}, {k}, {side} the plane of {n:?}");
                let _made = measures(&at, op, (&e, &plane), (0.5 * solid - without, solid));
            }
        }
    }
    few_charged(charged, asked);
}

/// **A brick whose side cuts a loop out of the wall builds**, where its
/// corners cross the wall elsewhere: the four volumes add up.
///
/// Mutant: a section wholly inside a face not cut in, which leaves the brick
/// less the spheroid inside out.
#[test]
fn a_bricks_side_inside_the_wall_builds_beside_its_corners() {
    let radii = (1.0, 10.0);
    let e = egg(radii);
    let sides = [(-2.851, 1.375), (-0.4943, 0.4183), (-0.5927, -0.1593)];
    let block = block(radii, sides);
    let volume = |op: Op, (x, y): (&AtRestBody<f64>, &AtRestBody<f64>)| {
        let made = op(x, y, tol()).unwrap_or_else(|e| panic!("{e:?}"));
        let made = finished("made", made.body().unwrap().body.clone(), tol());
        let at = topo::test_support::pinned_resolution(tol());
        let read = topo::mass_properties(&made, tol(), at).unwrap();
        read.enclosure.volume
    };
    let v = volumes(radii, sides, 0.0);
    let shared = volume(topo::intersect, (&e, &block));
    for (got, want) in [
        (volume(topo::subtract, (&e, &block)), v.egg - shared),
        (volume(topo::subtract, (&block, &e)), v.other - shared),
        (volume(topo::union, (&e, &block)), v.egg + v.other - shared),
    ] {
        assert!(
            (got - want).abs() < 1e-11 * (v.egg + v.other),
            "{got} {want}"
        );
    }
}

/// **A body cut once is cut again**, where the second plane crosses the
/// first cut's rim: the rim is read against the other's faces. Both planes
/// hold the centre, so each piece is the share of the ball between two
/// planes of it, as the angle between them is of a turn.
#[test]
fn a_cut_spheroid_is_cut_again_across_its_rim() {
    for radii @ (a, c) in planed() {
        let e = egg(radii);
        let solid = 4.0 / 3.0 * PI * a * a * c;
        // The planes' normals on the ball, and on the body.
        let (first, second) = (
            Vec3::new(0.5, 0.7, -0.2).normalize(),
            Vec3::new(-0.3, 0.6, 0.8).normalize(),
        );
        let on = |n: Vec3<f64>| Vec3::new(n.x / a, n.y / c, n.z / a).normalize();
        let (one, _) = halved(radii, on(first), 0.0);
        let (two, _) = halved(radii, on(second), 0.0);
        let apart = first.dot(second).acos() / (2.0 * PI);
        let half = (0.5 * solid, solid);
        let once = measures("once", topo::subtract, (&e, &one), half);
        let taken = measures("taken", topo::intersect, (&e, &one), half);
        for (name, op, of, share) in [
            ("off both", topo::subtract as Op, &once, 0.5 - apart),
            ("past the second alone", topo::intersect, &once, apart),
            ("past the first alone", topo::subtract, &taken, apart),
            ("past both", topo::intersect, &taken, 0.5 - apart),
        ] {
            let at = format!("{radii:?}, {name}");
            let _made = measures(&at, op, (of, &two), (share * solid, solid));
        }
    }
}

/// **The same cuts build over a box**, each finished at rest there. At the
/// finest tolerance a box is as wide as it beside the wall of all but one.
#[test]
fn a_brick_across_the_wall_builds_at_interval() {
    let asked = if tol().eps() > 1e-10 { 6 } else { 1 };
    let bricks = bricks();
    for radii in radii().take(asked) {
        let whole = egg::<Interval>(radii);
        for (name, sides, _) in &bricks[..3] {
            let other = block::<Interval>(radii, *sides);
            let at = format!("{radii:?}, {name}");
            for made in [
                topo::union(&whole, &other, tol()),
                topo::intersect(&whole, &other, tol()),
                topo::subtract(&whole, &other, tol()),
            ] {
                let made = made.unwrap_or_else(|e| panic!("{at}: {e:?}"));
                let made = made.body().unwrap_or_else(|| panic!("{at}: empty"));
                let _at_rest = finished(&at, made.body.clone(), tol());
            }
        }
    }
}

/// **A vertex on a spheroid's rim is on a grazing plane only where it is on
/// the section that the plane cuts there**: at three tolerances from that, and
/// a tenth of one from the plane, it is refused as the section's and not read
/// on the plane.
///
/// Mutant: a spheroid's face not read at the vertex.
#[test]
fn a_rims_vertex_is_read_against_a_grazing_planes_section() {
    let eps = tol().eps();
    for radii @ (a, c) in [(1.0, 1.5), (1.5, 1.0)] {
        // The rim on the parallel at the latitude `0.4`, its vertex on the seam.
        let zone = spheroid_zone::<f64>(radii, (-0.7, 0.4), Revolution::Full, tol());
        let zone = finished("zone", zone, tol());
        let (sin, cos) = 0.4_f64.sin_cos();
        let vertex = Vec3::new(a * cos, c * sin, 0.0);
        let wall = Vec3::new(cos / a, sin / c, 0.0).normalize();
        // Between the meridian and the rim, so that the section crosses it.
        let along = Vec3::new(wall.y, -wall.x, 1.0).normalize();
        let graze = 0.03_f64;
        let n = wall * graze.cos() + along * graze.sin();
        let cut = |off: f64| {
            let half = past(radii, n, vertex.dot(n) + off, 3.0 * a.max(c));
            topo::subtract(&zone, &half, tol())
        };
        let on = cut(0.0);
        assert!(on.is_ok(), "{radii:?}: {:?}", on.err());
        let told = format!("{:?}", cut(3.0 * eps * graze.sin()).err());
        assert!(
            told.contains("VertexSectionRead::Side"),
            "{radii:?}: {told}"
        );
    }
}

/// **A cut body's measure over a box of plane heights holds every member's
/// volume.**
#[test]
fn a_half_space_is_measured_over_a_box_of_its_heights() {
    let iv = Interval::from_f64;
    // At the finest tolerance a far body's coordinates are as wide as it.
    for radii @ (a, c) in planed().take(if tol().eps() > 1e-10 { 6 } else { 2 }) {
        let far = 3.0 * a.max(c);
        let (tilt, level) = (0.5, 0.3);
        let width = 1e-3 * tol().eps();
        let half = brick::<Interval>((-far, far), (0.0, far), (-far, far), tol());
        // The turn takes the axis to [`leant`] at the azimuth of `x`.
        let rigid = geom_core::RigidMotion::<Interval>::rotation_about_axis(
            Point3::origin(),
            geom_core::UnitVec3::along(Vec3::new(iv(0.0), iv(0.0), iv(-1.0))),
            iv(tilt),
        )
        .unwrap()
        .translated(Vec3::new(
            iv(0.0),
            Interval::from_bounds(level * c - width, level * c + width),
            iv(0.0),
        ))
        .unwrap();
        let half = topo::transform_rigid(&half, &rigid).unwrap();
        let half = finished("half", half, tol());
        let made = topo::subtract(&egg::<Interval>(radii), &half, tol())
            .unwrap_or_else(|e| panic!("{radii:?}: {e:?}"));
        let made = finished("made", made.body().unwrap().body.clone(), tol());
        let at = topo::test_support::pinned_resolution(tol());
        let read = topo::mass_properties(&made, tol(), at).unwrap().enclosure;
        let n = leant(tilt, 0.0);
        let unit = a * a * c;
        for share in [-1.0, 0.0, 1.0] {
            let up = level * c + share * width;
            let height = up * n.y / support(radii, n);
            let want = 4.0 / 3.0 * PI * unit - cap(height) * unit;
            assert!(
                read.volume.lo() - read.volume_pad <= want
                    && want <= read.volume.hi() + read.volume_pad,
                "{radii:?}, {share}: {read:?} against {want}"
            );
        }
    }
}
