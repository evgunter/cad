//! **A point on a screw's wall over a box.** The wall's rows by the point's
//! height are told from points alone, so each member of a box about a moving
//! point guesses a foot in them, and the box walks the wall for one. A member's
//! guess may stand in band of the wall's trim, and refuse it, where the box
//! comes to a foot clear of it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Bracket;
use geom_core::test_support::members::{Draw, band};
use geom_core::{Decide, Interval, Point2, Point3, Real, Tol, Vec2};
use profile::{ConstructedProfile, SketchPlane, Start, start};
use sweep::{RevolveAxis, ScrewExtent, ScrewSection, ScrewSwept, screw_sweep};
use topo::{SolidContainment, point_in_solid_of};

/// A quarter turn of a square bar, 0.02 across, 0.05 from its axis.
fn spring<T: Decide + topo::AtRestPolicy + geom::StoresFoot>() -> ScrewSwept<T> {
    let tol = Tol::witness();
    let p = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    let (x, a) = (0.05, 0.01);
    let path = start(p(x - a, -a))
        .line_to(p(x + a, -a), tol)
        .and_then(|path| path.line_to(p(x + a, a), tol))
        .and_then(|path| path.line_to(p(x - a, a), tol))
        .and_then(|path| path.line_to(Start, tol))
        .unwrap();
    let wire = ConstructedProfile::new(SketchPlane::zx(), vec![path.into()]);
    let wire = wire.validate(tol).unwrap();
    let axis = RevolveAxis {
        origin: p(0.0, 0.0),
        dir: Vec2::new(T::zero(), T::one()),
    };
    let section = ScrewSection::Beside {
        profile: &wire,
        axis,
    };
    let turns = ScrewExtent::Turns(T::from_f64(0.25));
    screw_sweep(section, T::from_f64(0.04), turns, tol).unwrap()
}

/// **A box about a point on a screw's wall leaves its answer open**: the point
/// stands about where a member turns from refused to on the wall, so that some
/// members refuse where the box answers.
///
/// Red where the box says nothing of the guess that its members make: it then
/// answers with nothing open over members that refuse.
#[test]
fn a_box_about_a_point_on_a_screws_wall_is_open_where_its_members_guess() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let (one, over) = (spring::<f64>(), spring::<Interval>());
    let on = |q: Point3<f64>| {
        let read = point_in_solid_of(&one.body, one.solid, q, band(tol), tol);
        read.map(|at| at == SolidContainment::OnBoundary).ok()
    };
    let mut draw = Draw(0x5c4e_0001);
    let (mut answered, mut refused) = (0, 0);
    for _ in 0..test_utils::fuzz::scaled(10) {
        let face = one.walls[0][draw.pick(&[0, 1, 2, 3])][0];
        let wall = one.body.face(face).unwrap().surface().unwrap();
        let chart = wall.spline_chart().unwrap();
        let ((u0, u1), (v0, v1)) = (
            chart.knot_values_u().domain(),
            chart.knot_values_v().domain(),
        );
        let share = f64::from((draw.word() % 1000) as u32) / 1000.0;
        let v = v0 + (v1 - v0) * (0.1 + 0.8 * share);
        // `g` in from the edge at the first end of the chart's `u`.
        let long = (chart.eval(u0 + 1e-6, v) - chart.eval(u0, v)).norm() / 1e-6;
        let at = |g: f64| chart.eval((u0 + g / long).min(u1), v);
        let (mut out, mut held) = (5.0 * eps, 400.0 * eps);
        if on(at(out)).is_some() || on(at(held)) != Some(true) {
            continue;
        }
        for _ in 0..16 {
            let mid = 0.5 * (out + held);
            if on(at(mid)) == Some(true) {
                held = mid;
            } else {
                out = mid;
            }
        }
        let s = at(held + draw.pick(&[-0.2, -0.05, 0.05, 0.3]) * eps);
        let half = draw.pick(&[0.03, 0.1]) * eps;
        let way = [(); 3].map(|()| draw.pick(&[1.0, -1.0, 0.3]));
        let member = |p: f64| {
            on(Point3::new(
                s.x + way[0] * p,
                s.y + way[1] * p,
                s.z + way[2] * p,
            ))
        };
        let p = Interval::from_bounds(-half, half);
        let moved = |s: f64, way: f64| Interval::from_f64(s) + Interval::from_f64(way) * p;
        let q = Point3::new(moved(s.x, way[0]), moved(s.y, way[1]), moved(s.z, way[2]));
        let bracket = Bracket::open();
        let read = point_in_solid_of(&over.body, over.solid, q, band(tol), tol);
        let log = bracket.finish();
        if read.is_err() {
            continue;
        }
        answered += 1;
        let parts = [-half, -0.5 * half, 0.0, 0.5 * half, half].map(member);
        refused += usize::from(parts.contains(&None));
        assert!(
            log.left_open().any(),
            "{read:?} at {s:?} by {way:?} ±{half:e}, nothing open, over {parts:?}"
        );
    }
    println!("{answered} boxes answered, {refused} of them over a member that refuses");
    assert!(refused >= 1, "no box answers over a member that refuses");
}
