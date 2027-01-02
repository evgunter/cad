//! **Which side of a screw's wall a curve round its axis leaves to**
//! (`geom::surfaces::screw_fit::ScrewNet::leaves`): what the flat section
//! says is what the stored wall does, found by walking the curve itself and
//! dropping each of its points on the wall.

#![allow(clippy::panic, clippy::unwrap_used, clippy::expect_used)]

use geom::surfaces::screw_fit::RoundRun;
use geom::{Surface, SweptByScrew};
use geom_core::{Interval, Point3, Tol, Vec3};
use test_utils::fuzz::{self, Rng};

use super::a_line_meets_a_screws_wall_in_its_section::any_wall;

test_utils::gated_to![
    "crates/geom/src/surfaces/screw.rs",
    "crates/geom/src/surfaces/screw_fit.rs",
    "crates/geom/src/surfaces/screw_fit/",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/spline/",
];

/// The wall's point nearest `p` from `(u, v)`, by Newton's method, and its
/// normal there; `None` past the chart's edge or where it does not settle.
fn dropped(
    surface: &Surface<f64>,
    p: Point3<f64>,
    (mut u, mut v): (f64, f64),
) -> Option<(Vec3<f64>, Vec3<f64>, (f64, f64))> {
    let chart = surface.spline_chart()?;
    let (us, vs) = (
        chart.knot_values_u().domain(),
        chart.knot_values_v().domain(),
    );
    for _ in 0..60 {
        let jet = chart.ders(u, v);
        let off = p - jet.point;
        let (a, b, c) = (jet.du.dot(jet.du), jet.du.dot(jet.dv), jet.dv.dot(jet.dv));
        let (r, s) = (jet.du.dot(off), jet.dv.dot(off));
        let det = a * c - b * b;
        let (du, dv) = ((c * r - b * s) / det, (a * s - b * r) / det);
        u += du;
        v += dv;
        if u < us.0 || u > us.1 || v < vs.0 || v > vs.1 {
            return None;
        }
        if (jet.du * du).norm() + (jet.dv * dv).norm() < 1.0e-15 {
            return Some((off, jet.du.cross(jet.dv), (u, v)));
        }
    }
    None
}

/// A curve at one distance from the axis: a circle, a ruling, or a helix
/// between, by what it turns and climbs over its whole run.
struct Walk {
    from: (f64, f64, f64),
    turn: f64,
    climb: f64,
}

impl Walk {
    fn at(&self, s: &SweptByScrew<f64>, t: f64) -> Point3<f64> {
        let (sin, cos) = (self.turn * t).sin_cos();
        let (x, y, h) = self.from;
        s.screw
            .frame
            .at_local((x * cos - y * sin, x * sin + y * cos, h + self.climb * t))
    }
}

fn any_walk(rng: &mut Rng, from: (f64, f64, f64), climb: f64) -> Walk {
    let way = if rng.below(2) == 0 { 1.0 } else { -1.0 };
    let by = way * rng.log_uniform(3.0e-3, 2.0);
    let mix = [0.0, 1.0, rng.range(0.0, 1.0)][rng.below(3)];
    Walk {
        from,
        turn: by * (1.0 - mix),
        climb: -by * mix * climb / core::f64::consts::TAU,
    }
}

/// *Red where* a side is the wrong one, either hand, either way along the
/// curve, on a flank, a root or a wire; or a curve is said to get farther off
/// than it does.
#[test]
fn a_curve_round_the_axis_leaves_to_the_side_that_it_is_found_on() {
    let mut rng = fuzz::start("a curve round a screw's axis");
    let exact = |x: f64| Interval::from_bounds(x, x);
    let eps = Tol::witness().eps();
    let (mut asked, mut said, mut seen) = (0, 0, 0);
    for _ in 0..fuzz::scaled(16) {
        let (surface, s) = any_wall(&mut rng, 3.0);
        let chart = surface.spline_chart().unwrap();
        let net = surface.approx().unwrap().screw_net().unwrap();
        let (_, top) = chart.knot_values_v().domain();
        for _ in 0..6 {
            let (u, v) = (rng.range(0.02, 0.98), top * rng.range(0.4, 0.6));
            let jet = chart.ders(u, v);
            let local = s.screw.frame.local(jet.point);
            let radius = local.0.hypot(local.1);
            let walk = any_walk(&mut rng, local, s.screw.climb);
            let outward =
                jet.du.cross(jet.dv).normalize() * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let rate = core::f64::consts::TAU / s.screw.climb;
            let run = RoundRun {
                from: jet.point.map(exact),
                radius: exact(radius),
                by: exact(walk.turn) - exact(rate) * exact(walk.climb),
                stray: 1.0e-15,
            };
            asked += 1;
            let Some(left) = net.leaves(&run, outward.map(exact), eps) else {
                continue;
            };
            said += 1;
            // Where it is first off the wall past doubt: on which side, and
            // with the wall's normal still the start's.
            let sign = jet.du.cross(jet.dv).dot(outward).signum();
            let (mut near, mut most, mut side) = ((u, v), 0.0_f64, None);
            for k in 1..=400 {
                let t = f64::from(k) / 400.0;
                let p = walk.at(&s, t);
                let Some((off, normal, at)) = dropped(&surface, p, near) else {
                    break;
                };
                near = at;
                most = most.max(off.norm());
                if side.is_none() && off.norm() > 3.0 * eps {
                    side = Some(off.dot(normal) * sign > 0.0);
                }
            }
            // A point that the walk loses is past the chart's edge, and there
            // the section alone says how far off it gets.
            if left.off > 10.0 * eps
                && let Some(side) = side
            {
                seen += 1;
                assert_eq!(
                    side, left.along,
                    "{left:?} of {run:?} from ({u}, {v}) on {s:?}"
                );
            }
            let whole = dropped(&surface, walk.at(&s, 1.0), near).is_some();
            assert!(
                !whole || most.next_up() * 1.01 >= left.off,
                "{left:?} where it gets {most:e} off, {run:?} on {s:?}"
            );
        }
    }
    println!("asked {asked}, answered {said}, side seen {seen}");
    // Most draws are of walls that the curve does cross.
    assert!(
        4 * seen > asked,
        "{seen} sides seen of {asked}, {said} said"
    );
}

/// **A straight ray out of a wall at a small slope goes where it slopes to, or
/// is not answered**: from a start up to nine tenths of the band's zero off the
/// wall, on either side of it, so that the ray may cross the wall once more
/// before it is past the band. *Red where* a side is read of a ray that the
/// wall's bend, or what its start is off, takes to the other.
#[test]
fn a_ray_leaves_to_the_side_that_it_is_found_on() {
    let mut rng = fuzz::start("a ray out of a screw's wall");
    let exact = |x: f64| Interval::from_bounds(x, x);
    let eps = Tol::witness().eps();
    let (mut asked, mut said, mut seen) = (0, 0, 0);
    for _ in 0..fuzz::scaled(16) {
        let (surface, _) = any_wall(&mut rng, 3.0);
        let chart = surface.spline_chart().unwrap();
        let net = surface.approx().unwrap().screw_net().unwrap();
        let (_, top) = chart.knot_values_v().domain();
        for _ in 0..8 {
            let (u, v) = (rng.range(0.1, 0.9), top * rng.range(0.4, 0.6));
            let jet = chart.ders(u, v);
            let up = jet.du.cross(jet.dv).normalize();
            let turn = rng.range(0.0, core::f64::consts::TAU);
            let (a, b) = (jet.du.normalize(), up.cross(jet.du.normalize()));
            let flat = a * turn.cos() + b * turn.sin();
            // About the slope at which the wall's bend hides the band.
            let hides = (4.0 * 10.0 * eps * net.bend().unwrap()).sqrt();
            let sign = if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let slope = sign * hides.min(0.5) * rng.log_uniform(0.2, 2.0);
            let dir = (flat + up * slope).normalize();
            let from = jet.point + up * (eps * rng.range(-0.9, 0.9));
            let reach = rng.log_uniform(1.0e-5, 1.0e-2);
            asked += 1;
            let ray = (from.map(exact), dir.map(exact));
            let asks = (eps, 10.0 * eps);
            let Some(left) = net.ray_leaves(ray, reach, up.map(exact), asks) else {
                continue;
            };
            said += 1;
            assert!(left.off > asks.1);
            let (mut near, mut side) = ((u, v), None);
            for k in 1..=2000 {
                let t = reach * f64::from(k) / 2000.0;
                let Some((off, normal, at)) = dropped(&surface, from + dir * t, near) else {
                    break;
                };
                near = at;
                if off.norm() > 3.0 * eps {
                    side = Some(off.dot(normal) > 0.0);
                    break;
                }
            }
            if let Some(side) = side {
                seen += 1;
                assert_eq!(side, left.along, "{left:?}, {slope:e} from ({u}, {v})");
            }
        }
    }
    println!("asked {asked}, answered {said}, side seen {seen}");
    assert!(
        4 * seen > asked,
        "{seen} sides seen of {asked}, {said} said"
    );
}
