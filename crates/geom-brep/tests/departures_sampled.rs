//! **An edge's side of a surface against the edge sampled densely**: lines,
//! circles, ellipses and splines that end on a plane, cylinder, cone,
//! sphere or torus, or up to nine tenths of the band's zero off it, tangent
//! to it or nearly, at a cone from its apex out. A side answered is wrong
//! where the edge stands off the other way by more than the zero before it
//! first stands off by it on the side.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use geom::{Curve3, Surface};
use geom_brep::curve_face::carrier_distance::{
    DepartureNames, DepartureRefusal, Leaves, WallRead, departure,
};
use geom_brep::curve_pair::{Span, SpanEnd};
use geom_core::{Band, Point3, Size, Tol, UnitVec3, Vec3};
use test_utils::fuzz;

/// The rows read a departure's side, not the name it is decided under.
const NAMES: DepartureNames<WallRead> = DepartureNames {
    side: WallRead::Kind,
    one_sided: WallRead::Kind,
};

/// The signed distance from `s`, positive outward, written from each
/// kind's own geometry.
fn off(s: &Surface<f64>, q: Point3<f64>) -> f64 {
    let f = s.frame().unwrap();
    let d = q - f.origin();
    let up = d.dot(f.axis());
    let out = (d - f.axis() * up).norm();
    match s {
        Surface::Plane { .. } => up,
        Surface::Cylinder { radius, .. } => out - radius.get(),
        Surface::Sphere { radius, .. } => d.norm() - radius.get(),
        Surface::Torus { ring, .. } => (out - ring.major_radius()).hypot(up) - ring.minor_radius(),
        Surface::Cone { half_angle, .. } => {
            let (sin, cos) = half_angle.get().sin_cos();
            out * cos - up.abs() * sin
        }
        _ => panic!("a kind this row does not build"),
    }
}

fn unit(run: &mut fuzz::Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(
            run.range(-1.0, 1.0),
            run.range(-1.0, 1.0),
            run.range(-1.0, 1.0),
        );
        if v.norm() > 0.1 && v.norm() < 1.0 {
            return v.normalize();
        }
    }
}

/// A surface, a point of it and its outward normal there.
fn surface(run: &mut fuzz::Rng, kind: usize) -> (Surface<f64>, Point3<f64>, Vec3<f64>) {
    let tol = Tol::witness();
    let axis = unit(run);
    let x = axis.cross(unit(run)).normalize();
    let y = axis.cross(x);
    let at = Point3::origin() + unit(run) * run.range(0.0, 3.0);
    let frame = geom::Frame::new(at, axis, x);
    let az = run.range(0.0, TAU);
    let out = x * az.cos() + y * az.sin();
    let r = run.log_uniform(0.05, 5.0);
    match kind {
        0 => (
            Surface::Plane { frame },
            at + out * run.range(0.0, 2.0),
            axis,
        ),
        1 => (
            Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(r, tol),
            },
            at + out * r + axis * run.range(-1.0, 1.0),
            out,
        ),
        2 => {
            let lat = run.range(-1.5, 1.5);
            let n = out * lat.cos() + axis * lat.sin();
            (
                Surface::Sphere {
                    frame,
                    radius: geom::Radius::fixture(r, tol),
                },
                at + n * r,
                n,
            )
        }
        3 => {
            let (big, small) = (r, r * run.range(0.1, 0.8));
            let v = run.range(0.0, TAU);
            let n = out * v.cos() + axis * v.sin();
            (
                Surface::Torus {
                    frame,
                    ring: geom::RingTorus::fixture(big, small, tol),
                },
                at + out * big + n * small,
                n,
            )
        }
        _ => {
            let a = run.range(0.1, 1.45);
            let slant = run.log_uniform(1e-4, 2.0);
            let nappe = if run.below(2) == 0 { 1.0 } else { -1.0 };
            (
                Surface::Cone {
                    frame,
                    half_angle: geom::HalfAngle::fixture(a),
                },
                at + (out * a.sin() + axis * (nappe * a.cos())) * slant,
                out * a.cos() - axis * (nappe * a.sin()),
            )
        }
    }
}

/// An edge from `p` along the unit `t`, bending in the plane of `t` and
/// `across`.
fn edge(
    run: &mut fuzz::Rng,
    p: Point3<f64>,
    t: Vec3<f64>,
    across: Vec3<f64>,
) -> (Curve3<f64>, (f64, f64)) {
    let left = (across - t * across.dot(t)).normalize();
    let size = run.log_uniform(0.02, 4.0);
    match run.below(4) {
        0 => (Curve3::line(p, UnitVec3::squared(t)), (0.0, size)),
        1 => {
            // From `p`, its centre to the left.
            let c = Curve3::circle(p + left * size, t.cross(left), Size::fixture(size), -left);
            (c, (0.0, run.log_uniform(0.01, 6.0)))
        }
        2 => {
            // From the end of its minor axis.
            let b = size * run.log_uniform(0.2, 3.0);
            let frame = geom::Frame::new(p + left * b, t.cross(left), -left);
            let conic = geom::Ellipse::new(frame, Size::fixture(b), Size::fixture(size));
            (Curve3::Ellipse(conic), (0.0, run.log_uniform(0.01, 6.0)))
        }
        _ => {
            let n = 3 + run.below(3);
            let step = size / (n - 1) as f64;
            let normal = t.cross(left);
            let points: Vec<_> = (0..n)
                .map(|k| {
                    let mut q = p + t * (step * k as f64);
                    if k > 1 {
                        q = q
                            + left * (size * run.range(-0.4, 0.4))
                            + normal * (size * run.range(-0.4, 0.4));
                    }
                    q
                })
                .collect();
            let knots = [vec![0.0; n], vec![1.0; n]].concat();
            let knots = geom_core::spline::KnotVector::clamped(knots, n - 1).unwrap();
            let net = geom::NurbsCurve3::new(knots, points, vec![1.0; n]).unwrap();
            (Curve3::Nurbs(Arc::new(net)), (0.0, 1.0))
        }
    }
}

/// No edge of `cases` drawn from `run` is answered on a side it stands off
/// the other way before; how many were answered.
fn search(mut run: fuzz::Rng, zero: f64, cases: usize) -> usize {
    let band = Band::new(zero, 10.0 * zero).unwrap();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut wrong = Vec::new();
    for case in 0..cases {
        let kind = [0, 1, 2, 3, 4, 4, 4][run.below(7)];
        let (s, p, n) = surface(&mut run, kind);
        let tangent = n.cross(unit(&mut run)).normalize();
        // Tilted off the tangent plane by up to a little, or not at all.
        let tilt = match run.below(3) {
            0 => 0.0,
            1 => run.log_uniform(1e-12, 1e-2) * if run.below(2) == 0 { 1.0 } else { -1.0 },
            _ => run.log_uniform(zero, zero.sqrt()) * if run.below(2) == 0 { 1.0 } else { -1.0 },
        };
        let t = (tangent + n * tilt).normalize();
        // Bent in the tangent plane, along the normal, or anyhow.
        let across = match run.below(4) {
            0 => n,
            1 => -n,
            2 => n.cross(t),
            _ => unit(&mut run),
        };
        let lift = [0.0, run.range(-0.9, 0.9) * zero][run.below(2)];
        let (carrier, params) = edge(&mut run, p + n * lift, t, across);
        let left = departure(
            NAMES,
            &Span::new(&carrier, params),
            SpanEnd::Start,
            &s,
            band,
        );
        let key = |what: &str| format!("{kind} {what}");
        let up = match left {
            Ok(Leaves::Above) => true,
            Ok(Leaves::Below) => false,
            Ok(Leaves::On) => {
                *tally.entry(key("on")).or_default() += 1;
                continue;
            }
            Err(why) => {
                let what = match why {
                    DepartureRefusal::Unread => "refused unread",
                    DepartureRefusal::Cross(_) => "refused crossings",
                    DepartureRefusal::InBand(_) => "refused in band",
                    DepartureRefusal::Unproved => "refused unproved",
                };
                *tally.entry(key(what)).or_default() += 1;
                continue;
            }
        };
        // The first of a dense sample past the zero, either way; and the
        // most the other way before the edge is first past it on the side.
        let m = 40_000;
        let sign = if up { 1.0 } else { -1.0 };
        let mut worst: f64 = 0.0;
        let mut stands = false;
        for k in 0..=m {
            let share = 10.0_f64.powf(-9.0 * (1.0 - f64::from(k) / f64::from(m)));
            let h = off(&s, carrier.eval(params.0 + (params.1 - params.0) * share)) * sign;
            worst = worst.max(-h);
            if h > zero {
                stands = true;
                break;
            }
        }
        let verdict = if !stands {
            "NEVER"
        } else if worst > 1.001 * zero + 4e-15 {
            "WRONG"
        } else {
            "right"
        };
        if verdict != "right" {
            wrong.push(format!(
                "case {case} {verdict} {left:?} by {worst:e} before, lift {lift:e} tilt {tilt:e}\n  {s:?}\n  {carrier:?} {params:?}"
            ));
        }
        *tally.entry(key(verdict)).or_default() += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}\n{}",
        wrong.len(),
        wrong[..wrong.len().min(8)].join("\n"),
        fuzz::replay()
    );
    println!("{tally:#?}");
    let right = tally.iter().filter(|(k, _)| k.ends_with("right"));
    right.map(|(_, n)| n).sum()
}

/// Most sides are answered.
#[test]
fn an_edges_side_of_a_surface_is_read() {
    let run = fuzz::pinned("an_edges_side_of_a_surface_is_read", 0x9905);
    assert!(search(run, 1e-9, 60) > 30);
}

#[test]
fn an_edges_side_of_a_surface_at_the_witness_band() {
    search(fuzz::start("departures_sampled"), 1e-9, fuzz::scaled(1000));
}

/// A cone's opposite rulings are a quarter turn apart at 45°, which is
/// what [`off`]'s nearer nappe rests on.
#[test]
fn the_oracles_cone_is_a_cone() {
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let half_angle = geom::HalfAngle::fixture(FRAC_PI_2 / 2.0);
    let s = Surface::Cone { frame, half_angle };
    assert!((off(&s, Point3::new(1.0, 0.0, 0.0)) - 0.5_f64.sqrt()).abs() < 1e-15);
    assert!(off(&s, Point3::new(1.0, 0.0, -1.0)).abs() < 1e-15);
}

/// **A conic that starts under a plane and dips further before it rises**
/// stands off the other way by its end's height and the dip together. Each
/// here is within the zero; where the two are past it, the edge is not
/// one-sided. How many of `cases` at each band were answered.
fn dips(mut run: fuzz::Rng, cases: usize) -> usize {
    let mut wrong = Vec::new();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for zero in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        for _ in 0..cases {
            let own = run.range(0.3, 0.98) * zero;
            let dip = run.range(0.3, 0.98) * zero;
            let r = run.log_uniform(1e-3, 1e2);
            let turn = run.log_uniform(1e-3, 6.2);
            // A circle square to the plane, its centre over it.
            let bend = [0.0, run.range(0.0, 1.4)][run.below(2)];
            let a = (2.0 * dip * r / bend.cos()).sqrt() / r;
            let ball = run.below(2) == 0;
            let big = run.log_uniform(0.1, 10.0);
            let n = Vec3::unit_z();
            let inward = Vec3::new(0.0, bend.sin(), bend.cos());
            let p = Point3::origin() - n * own;
            let t = (Vec3::unit_x() - inward * a).normalize();
            let to = (inward - t * inward.dot(t)).normalize();
            let circle = Curve3::circle(p + to * r, t.cross(to), Size::fixture(r), -to);
            let s = if ball {
                Surface::Sphere {
                    frame: geom::Frame::new(Point3::origin() - n * big, n, Vec3::unit_x()),
                    radius: geom::Radius::fixture(big, Tol::witness()),
                }
            } else {
                Surface::Plane {
                    frame: geom::Frame::new(Point3::origin(), n, Vec3::unit_x()),
                }
            };
            let left = departure(
                NAMES,
                &Span::new(&circle, (0.0, turn)),
                SpanEnd::Start,
                &s,
                band,
            );
            let what = format!("{left:?}");
            *tally
                .entry(format!(
                    "{zero:e} ball {ball} {}",
                    &what[..what.len().min(14)]
                ))
                .or_default() += 1;
            if !matches!(left, Ok(Leaves::Above)) {
                continue;
            }
            let mut worst: f64 = 0.0;
            for k in 0..=20_000 {
                let share = 10.0_f64.powf(-9.0 * (1.0 - f64::from(k) / 20_000.0));
                let h = off(&s, circle.eval(turn * share));
                if h > zero {
                    break;
                }
                worst = worst.max(-h);
            }
            if worst > 1.001 * zero + 4e-15 {
                wrong.push(format!("{:.2} zeros at {zero:e}: own {own:e} dip {dip:e} r {r} turn {turn} ball {ball} {big} bend {bend}", worst / zero));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} read above\n{}\n{}",
        wrong.len(),
        wrong[..wrong.len().min(12)].join("\n"),
        fuzz::replay()
    );
    println!("{tally:#?}");
    let above = tally.iter().filter(|(k, _)| k.contains("Ok(Above"));
    above.map(|(_, n)| n).sum()
}

#[test]
fn a_dip_adds_to_its_ends_own_height() {
    let run = fuzz::start("a_dip_adds_to_its_ends_own_height");
    dips(run, fuzz::scaled(700));
}

/// Dips within the zero are answered above.
#[test]
fn a_dip_within_the_zero_is_read() {
    assert!(dips(fuzz::pinned("a_dip_within_the_zero_is_read", 0x9905), 60) > 5);
}
