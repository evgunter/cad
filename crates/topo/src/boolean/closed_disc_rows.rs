//! Rows on which side of a closed conic its disc is on
//! ([`super::disc_loop`]): the side read as the ring's turn about its
//! centre is the side that the surface's own normal gives, on each kind.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{disc_loop, turn_about_centre};
use crate::test_support_fixtures::seamless_round_band_in;
use geom::{Conic, Surface};
use geom_brep::FaceSense;
use geom_core::k_stats::{Recorded, detached};
use geom_core::test_support::members::Draw;
use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// Which of the kinds a closed conic is drawn on, a cone by its nappe.
#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    Sphere,
    Cylinder,
    Nappe(f64),
}

/// A surface of `on` about a drawn axis, and a closed conic that a drawn
/// plane cuts it in: circles down to a speck and up to a great circle, and
/// ellipses up to a plane nearly along a ruling.
fn drawn(d: &mut Draw, on: On) -> (Surface<f64>, geom::Curve3<f64>) {
    let tol = Tol::witness();
    let unit = |d: &mut Draw| 2.0 * ((d.word() >> 12) as f64 / 2f64.powi(52)) - 1.0;
    let mut v = || Vec3::new(unit(d), unit(d), unit(d));
    let z = v().normalize();
    let x = z.cross(v()).normalize();
    let o = Point3::origin() + v() * 3.0;
    let y = z.cross(x);
    let turned = if unit(d) > 0.0 { 1.0 } else { -1.0 };
    let size = 10f64.powf(1.5 * unit(d));
    let frame = geom::Frame::new(o, z, x);
    // A conic centred at `(cx, 0, cz)` along `(1, 0, lean)`, its axis to
    // either side of its plane.
    let conic = |(cx, cz): (f64, f64), lean: f64, (a, b): (f64, f64)| {
        let long = (x + z * lean).normalize();
        let frame = geom::Frame::new(o + x * cx + z * cz, long.cross(y) * turned, long);
        let [a, b] = [a, b].map(geom_core::Size::fixture);
        geom::Curve3::Ellipse(geom::Ellipse::new(frame, a, b))
    };
    let near = |d: &mut Draw| 10f64.powf(-3.0 * (unit(d) + 1.0));
    match on {
        On::Sphere => {
            let r = size * d.pick(&[1.0, 0.5, 1e-2, 1e-4]);
            let up = (size * size - r * r).sqrt() * turned;
            let lean = 2.0 * unit(d);
            let n = (z - x * lean).normalize();
            let c = o + n * up;
            let circle = geom::Curve3::circle(c, n * turned, geom_core::Size::fixture(r), y);
            let radius = geom::Radius::fixture(size, tol);
            (Surface::Sphere { frame, radius }, circle)
        }
        On::Cylinder => {
            let lean = unit(d) / near(d);
            let radius = geom::Radius::fixture(size, tol);
            let half = (size * (1.0 + lean * lean).sqrt(), size);
            let at = (0.0, unit(d));
            (Surface::Cylinder { frame, radius }, conic(at, lean, half))
        }
        On::Nappe(side) => {
            let k = 10f64.powf(2.0 * unit(d));
            let lean = (1.0 - near(d)) / k * turned;
            let c = side * size;
            let [x1, x2] = [k * c / (1.0 - k * lean), -k * c / (1.0 + k * lean)];
            let cx = 0.5 * (x1 + x2);
            let cz = lean * cx + c;
            let a = 0.5 * (x1 - x2).abs() * (1.0 + lean * lean).sqrt();
            let b = ((k * cz).powi(2) - cx * cx).sqrt();
            let cone = geom::Cone::at_apex(frame, geom::ConeSlope::fixture(k));
            (Surface::Cone(cone), conic((cx, cz), lean, (a, b)))
        }
    }
}

/// **The turn about the centre is on the side that the surface's outward
/// normal gives**, `(n × h)·a`, on every kind, both nappes of a cone, both
/// senses, both ways round and at any point of the conic; and it is never
/// shorter than the conic's lesser half axis. Red with the turn negated, or
/// with the sense left out.
#[test]
fn a_closed_conic_turns_as_its_surfaces_normal_says() {
    let mut d = Draw(0x11871);
    let mut told = 0;
    for on in [On::Sphere, On::Cylinder, On::Nappe(1.0), On::Nappe(-1.0)] {
        for _ in 0..2000 {
            let (surface, carrier) = drawn(&mut d, on);
            let conic: &dyn Conic<f64> = carrier.conic().unwrap();
            let t = (d.word() >> 12) as f64 / 2f64.powi(52) * core::f64::consts::TAU;
            let (axis, p) = (conic.axis(), conic.point_at(t));
            let heading = conic.derivative_at(t) * d.pick(&[1.0, -1.0]);
            let sense = d.pick(&[FaceSense::ALONG, FaceSense::ALONG.reversed()]);
            let turn = sense.signed(turn_about_centre(conic, t, heading).dot(axis));
            let (a, b) = conic.semi_axes();
            assert!(turn.abs() >= a.min(b) * (1.0 - 1e-9), "{on:?}: {turn}");
            let normal = geom_brep::implicit_outward_normal(&surface, sense, p).vec();
            let side = normal.cross(heading.normalize()).dot(axis);
            // Nearer zero than this the product says nothing in `f64`.
            if side.abs() > 1e-9 {
                told += 1;
                assert_eq!(turn > 0.0, side > 0.0, "{on:?}: {turn} and {side}");
            }
        }
    }
    assert!(told > 7500, "{told} of 8000 told by the normal");
}

/// The band of `surface` between two circles about `z`, and what each of its
/// two closed rims is read as, with what the reading left.
fn both_rims<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    surface: Surface<T>,
    rims: [(T, T); 2],
    sense: FaceSense,
) -> [(Result<bool, String>, Recorded); 2] {
    let (body, face) = seamless_round_band_in(surface, rims, sense, Tol::witness());
    let ring = body.get_face(face).unwrap().rings[0];
    let read = |body: &crate::Body<T>| {
        let (said, log) = detached(|| disc_loop(body, face, ring, band()));
        (said.map_err(|e| format!("{e:?}")), log.recorded().clone())
    };
    let first = read(&body);
    let mut turned = body.clone();
    turned.set_face_sense(face, sense.reversed()).unwrap();
    [first, read(&turned)]
}

/// The unit sphere about the origin.
fn ball<T: Decide>() -> Surface<T> {
    Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(T::one(), Tol::witness()),
    }
}

/// **A speck in a sphere's face parts off the speck**: a circle of radius
/// 50ε whose face runs to an outline a few √ε away. The surface's normal
/// leans off the circle's axis by its radius, which over that face is in the
/// zero band, and the circle's own radius is far past it. The solid between
/// the two circles' planes has a spherical segment's volume.
#[test]
fn a_specks_side_on_a_sphere_is_read() {
    let eps = band().zero();
    let rims = [40.0 * eps, (50.0 * eps).powi(2)].map(|sq: f64| (sq.sqrt(), (1.0 - sq).sqrt()));
    assert!(
        rims[0].0 * rims[1].0 < eps,
        "the lean over the face is in band"
    );
    let [along, turned] = both_rims(ball::<f64>(), rims, FaceSense::ALONG);
    assert_eq!((along.0, turned.0), (Ok(false), Ok(true)));
    let (body, _) = seamless_round_band_in(ball(), rims, FaceSense::ALONG, Tol::witness());
    let [(a, low), (b, high)] = rims;
    let h = high - low;
    let segment = core::f64::consts::PI * h / 6.0 * (3.0 * (a * a + b * b) + h * h);
    let tol = Tol::witness();
    let fine = crate::test_support::pinned_resolution(tol);
    // Raw door: the reading's own fixture, never finished.
    let measured = crate::test_support::measure_unvalidated(&body, tol, fine).unwrap();
    let volume = measured.enclosure.volume;
    assert!(
        (volume / segment - 1.0).abs() < 1e-3,
        "{volume} and {segment}"
    );
}

/// **A box reads a closed rim's side as its members do, on one record**, on
/// a cone and on a sphere, in either sense.
#[test]
fn a_box_reads_a_closed_rims_side_as_its_members() {
    fn cone<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
        p: T,
    ) -> [(Result<bool, String>, Recorded); 2] {
        let k = T::from_f64(0.01);
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let cone = geom::Cone::at_apex(frame, geom::ConeSlope::fixture(k));
        let rims = [100.0, 101.0]
            .map(|z| T::from_f64(z) + p)
            .map(|z| (k * z, z));
        both_rims(Surface::Cone(cone), rims, FaceSense::ALONG)
    }
    fn sphere<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
        p: T,
    ) -> [(Result<bool, String>, Recorded); 2] {
        let rims = [0.2, 0.7].map(|z| T::from_f64(z) + p);
        let rims = rims.map(|z| ((T::one() - z.powi(2)).sqrt(), z));
        both_rims(ball::<T>(), rims, FaceSense::ALONG)
    }
    let half = 0.05 * band().zero();
    let over = Interval::from_bounds(-half, half);
    let boxed = [cone(over), sphere(over)];
    for (kind, [along, turned]) in boxed.iter().enumerate() {
        assert_eq!((&along.0, &turned.0), (&Ok(false), &Ok(true)), "{kind}");
        assert_eq!(along.1.escalations, [], "{kind}");
    }
    for at in [-half, 0.0, half] {
        assert_eq!([cone(at), sphere(at)], boxed, "{at}");
    }
}
