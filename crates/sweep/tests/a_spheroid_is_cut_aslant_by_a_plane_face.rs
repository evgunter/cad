//! **A solid spheroid cut by planes that are not square to its axis,
//! through the public boolean**: a brick across the wall, a brick through
//! the whole body, a half-space and a second cut of a cut body, at ratios
//! from a hundredth to a hundred, each measured against its closed form.
//!
//! The closed forms are a unit ball's. The map that scales the axis by
//! `1/c` and across it by `1/a` takes the spheroid to the unit ball and each
//! plane to a plane, and every volume by `1/a²c`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Decide, Interval, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, spheroid_zone};
use topo::{AtRestBody, BooleanError, BooleanResult};

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

/// Prolate and oblate, near a sphere and far from one; the widest only
/// where a coordinate's rounding stays under ε, and the far ones only where ε
/// is fine beside their least bend: a wall that an edge crosses a hundredth
/// of a radian off it is read by its bend there, and a coarse band holds that.
pub(crate) fn radii() -> impl Iterator<Item = (f64, f64)> {
    [
        (1.0, 1.5),
        (1.5, 1.0),
        (0.01, 1.0),
        (1.0, 0.01),
        (1.0, 100.0),
        (100.0, 1.0),
    ]
    .into_iter()
    .filter(|&(a, c): &(f64, f64)| {
        let (least, most) = (a.min(c), a.max(c));
        (tol().eps() > 1e-10 || most < 10.0) && least * least / most > 2e4 * tol().eps()
    })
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

/// The half-space whose plane passes `level·c` up the axis, its normal
/// turned `tilt` off it, as a brick past the body on every other side; and
/// the share of the unit ball past the plane.
fn half_space((a, c): (f64, f64), tilt: f64, level: f64) -> (AtRestBody<f64>, f64) {
    let far = 3.0 * a.max(c);
    let about = Vec3::new(1.0, 0.0, 0.7).normalize();
    let turn = Affine3::translation(Vec3::new(0.0, level * c, 0.0))
        * Affine3::rotation_about_axis(Point3::origin(), about, tilt);
    let half = brick::<f64>((-far, far), (0.0, far), (-far, far), tol());
    let rigid = geom_core::test_support::rigid(&turn, tol());
    let half = finished("half", topo::transform_rigid(&half, &rigid).unwrap(), tol());
    // The plane's height over the ball's centre: its normal stretched back.
    let (s, k) = tilt.sin_cos();
    let height = level * c * k / (a * s).hypot(c * k);
    let cap = PI * (2.0 - 3.0 * height + height.powi(3)) / 3.0;
    (half, cap)
}

/// **An oblique half-space builds at every ratio**, however slight its
/// slope is past the band.
///
/// Mutant: an aslant section read as the parallel beside it.
#[test]
fn an_oblique_half_space_builds_at_every_ratio() {
    for radii in radii() {
        let unit = radii.0 * radii.0 * radii.1;
        let solid = 4.0 / 3.0 * PI * unit;
        for (tilt, level) in [(0.5, 0.3), (1.2, 0.1), (1e-2, -0.4)] {
            let (half, cap) = half_space(radii, tilt, level);
            let at = format!("{radii:?}, tilted {tilt} at {level}");
            let e = egg(radii);
            let rest = solid - cap * unit;
            let _made = measures(&at, topo::subtract, (&e, &half), (rest, solid));
            let _made = measures(&at, topo::intersect, (&e, &half), (cap * unit, solid));
            let (e, half) = (moved(&e), moved(&half));
            let at = format!("{at}, moved");
            let _made = measures(&at, topo::subtract, (&e, &half), (rest, solid));
        }
    }
}

/// **A body cut once is cut again**, where the second plane crosses the
/// first cut's rim: the rim is read against the other's faces.
#[test]
fn a_cut_spheroid_is_cut_again_across_its_rim() {
    let across = bricks()[0].2;
    for radii in radii() {
        let unit = radii.0 * radii.0 * radii.1;
        let solid = 4.0 / 3.0 * PI * unit;
        let (half, cap) = half_space(radii, 0.5, 0.3);
        let e = egg(radii);
        let rest = solid - cap * unit;
        let once = measures("once", topo::subtract, (&e, &half), (rest, solid));
        // The other side of the same plane is the cut's cap: the two make
        // the spheroid again.
        let taken = measures("taken", topo::intersect, (&e, &half), (cap * unit, solid));
        let brick = block(radii, [(-2.0, -0.5), Y, Z]);
        let share = |of: &AtRestBody<f64>, what: &str| {
            let made = topo::intersect(of, &brick, tol())
                .unwrap_or_else(|e| panic!("{radii:?}, {what}: {e:?}"));
            made.body().map_or(0.0, |made| {
                let made = finished(what, made.body.clone(), tol());
                let at = topo::test_support::pinned_resolution(tol());
                topo::mass_properties(&made, tol(), at)
                    .unwrap()
                    .enclosure
                    .volume
            })
        };
        let (below, above) = (share(&once, "below"), share(&taken, "above"));
        let want = across * unit;
        assert!(
            (below + above - want).abs() < 1e-12 * solid,
            "{radii:?}: {below} and {above} against {want}"
        );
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
