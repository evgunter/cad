//! A review's draws of [`super::every_members_place`] and of what is read between the
//! places it gives. Each prints what it found; run with `--ignored --no-capture`.

#![allow(clippy::unwrap_used, clippy::panic, clippy::disallowed_methods)]

use geom_core::spline::KnotVector;
use std::sync::Arc;

use geom::{Curve3, Ellipse, Frame, NurbsCurve3, StoresFoot};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Real, Size, Vec3};
use test_utils::fuzz;

use super::{Hit, Span, every_members_place};

/// A carrier's numbers.
#[derive(Clone, Debug)]
enum Kind {
    Oval(f64, f64),
    Spiric(f64, f64, f64),
    Spline(usize, Vec<[f64; 3]>),
}

/// It at `T`, its frame's origin at `far`.
fn at<T: StoresFoot>(kind: &Kind, far: f64) -> Curve3<T> {
    let k = T::from_f64;
    let frame = Frame::new(
        Point3::new(k(far), k(far), k(0.0)),
        Vec3::unit_z(),
        Vec3::unit_x(),
    );
    match kind {
        Kind::Oval(a, b) => Curve3::Ellipse(Ellipse::new(
            frame,
            Size::fixture(k(*a)),
            Size::fixture(k(*b)),
        )),
        Kind::Spiric(big, small, offset) => Curve3::Spiric {
            frame,
            ring: geom::RingTorus::fixture(k(*big), k(*small), geom_core::Tol::witness()),
            offset: k(*offset),
        },
        Kind::Spline(d, net) => {
            let inner = net.len() - d;
            let mut knots = vec![0.0; d + 1];
            knots.extend((1..inner).map(|i| i as f64 / inner as f64));
            knots.extend(vec![1.0; d + 1]);
            let ones = vec![Point3::origin(); net.len()];
            let flat = NurbsCurve3::<f64>::new(
                KnotVector::clamped(knots, *d).unwrap(),
                ones,
                vec![1.0; net.len()],
            )
            .unwrap();
            let net = net.iter();
            let net = net.map(|[x, y, z]| Point3::new(k(far + x), k(far + y), k(*z)));
            let weights = vec![k(1.0); net.len()];
            Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(flat.knot_values().fixture_at(k), net.collect(), weights).unwrap(),
            ))
        }
    }
}

fn eps() -> f64 {
    std::env::var("REVIEW_EPS").map_or(1e-9, |e| e.parse().unwrap())
}

/// **A member's foot against the place that the box gives.** A point off a
/// carrier within the zero, boxed along a direction; where the box reads it on the
/// span, each member's own foot is asked to lie in the place.
#[test]
#[ignore = "a review's draw"]
fn review_places_hold_members() {
    let z = eps();
    let band = Band::new(z, 10.0 * z).unwrap();
    let mut rng = fuzz::start("review_places_hold_members");
    let (mut asked, mut shown, mut unbounded) = ([0; 3], 0, [0; 3]);
    let mut out = [0; 3];
    let mut worst = [0.0_f64; 3];
    for _ in 0..fuzz::scaled(20_000) {
        let which = rng.below(3);
        // How tight the tightest bend is, in zeros.
        let bend = z * if rng.below(3) == 0 {
            rng.log_uniform(1.0, 1e4)
        } else {
            rng.log_uniform(0.15, 1.0)
        };
        let (kind, mid) = match which {
            0 => {
                let a = rng.log_uniform(1e-3, 3.0);
                let b = (bend * a).sqrt().min(a);
                // Beside the sharp end, by up to some of its own size there.
                (Kind::Oval(a, b), rng.range(-3.0, 3.0) * b / a)
            }
            1 => {
                let small = rng.log_uniform(0.01, 1.0);
                let big = small * rng.log_uniform(1.05, 5.0);
                // Near where its two ovals touch, each has a sharp end.
                let gap = rng.log_uniform(1e-9, 0.5);
                (
                    Kind::Spiric(big, small, (big - small) * (1.0 - gap)),
                    core::f64::consts::PI + rng.range(-3.0, 3.0) * gap.sqrt(),
                )
            }
            _ => {
                let d = 2 + rng.below(2);
                let n = d + 1 + rng.below(4);
                // A hairpin.
                let thin = (bend * 0.5).sqrt();
                let net = (0..n)
                    .map(|i| {
                        let u = 2.0 * i as f64 / (n - 1) as f64 - 1.0;
                        [
                            0.7 * (u * u) + 0.05 * rng.range(-1.0, 1.0),
                            thin * u * rng.range(0.5, 1.5),
                            0.0,
                        ]
                    })
                    .collect();
                (Kind::Spline(d, net), rng.range(0.1, 0.9))
            }
        };
        let far = [0.0, 0.0, 10.0][rng.below(3)];
        let own = at::<f64>(&kind, far);
        let (p, d) = own.ders1(mid);
        let speed = d.norm();
        if !(speed > 0.0) {
            continue;
        }
        let (along, up) = (d * (1.0 / speed), Vec3::unit_z());
        let across = up.cross(along);
        let off = across * (z * rng.range(-1.0, 1.0));
        let angle = rng.range(0.0, core::f64::consts::TAU);
        let way = along * angle.cos() + across * angle.sin();
        let half = z * rng.log_uniform(1e-3, 1.5);
        let middle = p + off;
        let reach = 0.1_f64;
        let run = (mid - reach, mid + reach);
        let run = if which == 2 { (0.0, 1.0) } else { run };
        let own_span = Span::new(&own, run);
        let boxed = at::<Interval>(&kind, far);
        let k = Interval::from_f64;
        let span = Span::new(&boxed, (k(run.0), k(run.1)));
        let over = Interval::from_bounds(-half, half);
        let point = Point3::new(k(middle.x), k(middle.y), k(middle.z))
            + Vec3::new(k(way.x), k(way.y), k(way.z)) * over;
        let Ok(Some(hit @ Hit::On { t, .. })) = span.contact(point, k(mid), band) else {
            continue;
        };
        asked[which] += 1;
        let place = every_members_place(&span, hit);
        if !place.lo().is_finite() || !place.hi().is_finite() {
            unbounded[which] += 1;
            continue;
        }
        let wide = 0.5 * (place.hi() - place.lo());
        for by in [-1.0, -0.8, -0.6, -0.3, 0.3, 0.6, 0.8, 1.0] {
            let q = middle + way * (by * half);
            let Ok(Some(Hit::On { t: foot, .. })) = own_span.contact(q, mid, band) else {
                continue;
            };
            let past = (foot - t.lo()).abs() / wide;
            worst[which] = worst[which].max(past);
            if past > 1.0 + 1e-6 && (foot - t.lo()).abs() * speed > 1e-14 {
                out[which] += 1;
                if shown < 6 {
                    shown += 1;
                    println!(
                        "OUT {past:.3}: {kind:?} far {far} at {mid:e}, bend {:.3} zeros, half {:.3} zeros, by {by}, held {:e}, member {foot:e}, place {:e}..{:e}, metres past {:e}",
                        bend / z,
                        half / z,
                        t.lo(),
                        place.lo(),
                        place.hi(),
                        ((foot - t.lo()).abs() - wide) * speed,
                    );
                }
                break;
            }
        }
    }
    println!(
        "oval, spiric, spline: asked {asked:?}, unbounded {unbounded:?}, out {out:?}, worst {worst:?}"
    );
}

/// **A box that main answers from 2.8e-12 m down is answered here at no width**: an
/// ellipse's arc and a circle's in one plane, that pass each other twice within
/// the zero. Red: the roots are enclosures already, and each is widened by its own
/// width again, so that the run to it is not shown even where the box is a point.
#[test]
fn review_a_box_of_no_width_answers_as_its_one_member() {
    let round = |own: bool| {
        let k = Interval::from_f64;
        let (centre, [a, b], angle): ([f64; 2], [f64; 2], f64) = if own {
            (
                [-0.032_337_668_801_299_13, 0.079_664_239_225_239_78],
                [0.105_313_083_657_058_67, 0.070_339_060_862_563_11],
                2.644_153_131_069_185,
            )
        } else {
            (
                [-6.330_746_978_711_920_5e-18, 0.103_388_944_193_862_8],
                [0.103_388_944_193_862_8; 2],
                -core::f64::consts::FRAC_PI_2,
            )
        };
        let (y, x) = angle.sin_cos();
        let frame = Frame::new(
            Point3::new(k(centre[0]), k(centre[1]), k(0.0)),
            Vec3::unit_z(),
            Vec3::new(k(x), k(y), k(0.0)),
        );
        if own {
            Curve3::Ellipse(Ellipse::new(
                frame,
                Size::fixture(k(a)),
                Size::fixture(k(b)),
            ))
        } else {
            Curve3::Circle(geom::Circle::new(frame, Size::fixture(k(a))))
        }
    };
    let k = Interval::from_f64;
    let (a, b) = (round(true), round(false));
    let a = Span::new(&a, (k(1.953_392_613_551_514_3), k(2.254_154_801_565_527)));
    let b = Span::new(&b, (k(-0.000_507_076_683_424_603_3), k(0.3)));
    let key = crate::keys::SurfaceKey::default();
    let frame = Frame::new(
        Point3::new(k(0.0), k(0.0), k(0.0)),
        Vec3::unit_z(),
        Vec3::unit_x(),
    );
    let plane = super::on_surface::Charted::record(key, &geom::Surface::Plane { frame });
    let pair = super::InOnePlane::on_record(&plane, [(key, a), (key, b)]).unwrap();
    let met = pair.meet(Band::new(1e-9, 1e-8).unwrap());
    assert_eq!(
        met.as_ref().map(|met| met.points.len()).ok(),
        Some(1),
        "{met:?}"
    );
}

/// Two ellipses in one plane, the first slid along `x`: each meeting's places on
/// both, as the join reads them.
fn places_in_one_plane<T: StoresFoot>(slid: T, spans: [(f64, f64); 2], same: bool) -> Vec<[T; 2]> {
    let k = T::from_f64;
    let oval = |x: T, a: f64, b: f64| {
        let origin = Point3::new(x, k(0.0), k(0.0));
        let frame = Frame::new(origin, Vec3::unit_z(), Vec3::unit_x());
        Curve3::Ellipse(Ellipse::new(
            frame,
            Size::fixture(k(a)),
            Size::fixture(k(b)),
        ))
    };
    let first = oval(slid, 1.0, 0.6);
    let second = if same {
        oval(k(0.0), 1.0, 0.6)
    } else {
        oval(k(0.0), 0.7, 0.9)
    };
    let [(a0, a1), (b0, b1)] = spans;
    let a = Span::new(&first, (k(a0), k(a1)));
    let b = Span::new(&second, (k(b0), k(b1)));
    let key = crate::keys::SurfaceKey::default();
    let frame = Frame::new(
        Point3::new(k(0.0), k(0.0), k(0.0)),
        Vec3::unit_z(),
        Vec3::unit_x(),
    );
    let plane = super::on_surface::Charted::record(key, &geom::Surface::Plane { frame });
    let pair = super::InOnePlane::on_record(&plane, [(key, a), (key, b)]).unwrap();
    let met = pair.meet(Band::new(1e-9, 1e-8).unwrap()).unwrap();
    let place = |m: &super::Meeting<T>| {
        [
            every_members_place(&a, m.on_a),
            every_members_place(&b, m.on_b),
        ]
    };
    met.points.iter().map(place).collect()
}

fn every_member_is_held(spans: [(f64, f64); 2], same: bool) {
    let half = 1e-10;
    let held = places_in_one_plane(Interval::from_bounds(-half, half), spans, same);
    for by in [-1.0, -0.5, 0.5, 1.0] {
        let own = places_in_one_plane(by * half, spans, same);
        assert_eq!(own.len(), held.len());
        for (own, held) in own.iter().zip(&held) {
            for (side, (own, held)) in own.iter().zip(held).enumerate() {
                assert!(
                    held.lo() <= *own && *own <= held.hi(),
                    "side {side} at {by}: {own:e}, held {held:?}"
                );
            }
        }
    }
}

/// **A crossing's place on the second ellipse holds each member's, two given in
/// one plane**. Red: it is a foot's search's, and says that it reaches nowhere.
#[test]
fn review_a_root_in_one_plane_is_held_on_the_second_ellipse() {
    every_member_is_held([(0.1, 1.5), (0.1, 1.5)], false);
}

/// **A shared run's middle holds each member's on the second ellipse**. Red: as
/// above, its search's reach dropped (`runs_along`'s `read_arcs`).
#[test]
fn review_a_runs_middle_is_held_on_the_second_ellipse() {
    every_member_is_held([(0.3, 1.1), (0.1, 1.4)], true);
}
