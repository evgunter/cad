//! **A torus wall's boxes move with its model at a dual.** Every side of
//! an elbow's wall is an iso line or rim of its chart, a straight image
//! whose swing is the constant zero. The image's box over its edge and
//! the face's cover each carry the tangent their ends have, the slope of
//! a central difference of `f64` builds either side.
//!
//! Red with the straight image's amplitude rooted at its zero: every end
//! of every box is then not a number in its tangent.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::fixture;
use geom_core::{Band, Dual64, Point3, Tol, Vec3};
use sweep::test_support::tube_frame;
use sweep::{TubeWindow, tube_along_arc};
use topo::{AtRestPolicy, Body, FinishedBody as _};

/// An elbow at the model's parameter `s`: both ends of its arc, both its
/// radii move with it.
fn elbow<T: geom_core::Decide + AtRestPolicy>(s: T) -> Body<T> {
    let tol = Tol::witness();
    let x = fixture::<T>;
    let frame = tube_frame(
        Point3::new(x(0.1), x(-0.2), x(0.3)),
        Vec3::new(x(0.0), x(0.0), x(1.0)),
        Vec3::new(x(1.0), x(0.0), x(0.0)),
        tol,
    );
    tube_along_arc(
        frame,
        x(2.0) + x(0.7) * s,
        TubeWindow::Arc {
            t0: x(0.4) - x(0.3) * s,
            t1: x(1.9) + x(1.1) * s,
        },
        x(0.5) - x(0.2) * s,
        tol,
    )
    .expect("the elbow builds")
    .body
    .into_body()
}

/// Every end of every straight image's box on the torus walls, and the
/// walls' covers read along each axis.
fn ends<T: geom_core::Decide + AtRestPolicy + geom_brep::ScalarLanes>(
    body: &Body<T>,
) -> Vec<(String, T)> {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut out = Vec::new();
    let mut walls = 0;
    for (f, (key, face)) in body.faces().enumerate() {
        if !matches!(body.face_surface(key), Ok(geom::Surface::Torus { .. })) {
            continue;
        }
        walls += 1;
        let topo::LoopBoundary::Cycle { first } = body.get_loop(face.outer).unwrap().boundary
        else {
            panic!("the wall has a boundary");
        };
        for (i, he) in body.loop_cycle(first).unwrap().into_iter().enumerate() {
            let row = body.pcurve(he).expect("a wall's side has its row");
            let (t0, t1) = row.params();
            let b = row
                .pcurve()
                .closed_form_span_box(t0, t1)
                .expect("a wall's side has a closed-form box");
            for (what, x) in [
                ("u_min", b.u_min),
                ("u_max", b.u_max),
                ("v_min", b.v_min),
                ("v_max", b.v_max),
            ] {
                out.push((format!("face {f} side {i} {what}"), x));
            }
        }
        let cover = topo::face_cover(body, key, band).expect("the wall has its cover");
        let unit = |k: usize| {
            let at = |j: usize| if j == k { T::one() } else { T::zero() };
            Vec3::new(at(0), at(1), at(2))
        };
        // Across the ring's axis alone: along it the torus's support has no
        // tangent (a-support-across-a-circles-zero-swing-has-no-tangent-at-a-dual).
        for axis in 0..2 {
            let (lo, hi) = cover.range_along(Point3::origin(), unit(axis));
            out.push((format!("face {f} cover axis {axis} lo"), lo));
            out.push((format!("face {f} cover axis {axis} hi"), hi));
        }
    }
    assert!(walls > 0, "the elbow has a torus wall");
    out
}

#[test]
fn a_torus_walls_boxes_move_with_the_model_at_a_dual() {
    let h = 1e-6;
    let (base, lo, hi) = (
        ends(&elbow::<f64>(0.0)),
        ends(&elbow::<f64>(-h)),
        ends(&elbow::<f64>(h)),
    );
    let dual = ends(&elbow(Dual64::variable(0.0)));
    assert_eq!(dual.len(), base.len(), "the dual's build is its base's");
    let mut moved = 0;
    for (((what, d), (_, at)), ((_, lo), (_, hi))) in dual.iter().zip(&base).zip(lo.iter().zip(&hi))
    {
        assert_eq!(d.value.to_bits(), at.to_bits(), "{what}: the value");
        let slope = (hi - lo) / (2.0 * h);
        assert!(
            (d.deriv - slope).abs() <= 1e-6 * (1.0 + slope.abs()),
            "{what}: tangent {}, difference {slope}",
            d.deriv
        );
        moved += usize::from(slope.abs() > 1e-3);
    }
    assert!(moved > 8, "{moved} ends move, too few to show a tangent");
}

/// A cylinder of three arcs at the model's parameter `s`: its radius, its
/// centre, its foot and its height all move.
fn post<T: geom_core::Decide + AtRestPolicy>(s: T) -> Body<T> {
    let x = fixture::<T>;
    let r = x(1.3) + x(0.4) * s;
    let verts = (0..3)
        .map(|i| {
            let a = 0.2 + core::f64::consts::TAU * f64::from(i) / 3.0;
            let (sin, cos) = geom_core::Real::sin_cos(a);
            let p = geom_core::Point2::new(x(0.5) + r * x(cos), x(-0.3) + x(0.6) * s + r * x(sin));
            (p, x(geom_core::Real::tan(core::f64::consts::PI / 6.0)))
        })
        .collect();
    let (foot, height) = (x(0.25) - x(0.15) * s, x(1.7) + x(0.9) * s);
    sweep::test_support::prism_at(verts, foot, height, Tol::witness())
}

/// Every end of every closed-form image's box on the cylinder walls.
fn wall_ends<T: geom_core::Decide + AtRestPolicy>(body: &Body<T>) -> Vec<T> {
    let mut out = Vec::new();
    for (key, face) in body.faces() {
        if !matches!(body.face_surface(key), Ok(geom::Surface::Cylinder { .. })) {
            continue;
        }
        let topo::LoopBoundary::Cycle { first } = body.get_loop(face.outer).unwrap().boundary
        else {
            panic!("the wall has a boundary");
        };
        for he in body.loop_cycle(first).unwrap() {
            let row = body.pcurve(he).expect("a wall's side has its row");
            let (t0, t1) = row.params();
            let b = row.pcurve().closed_form_span_box(t0, t1).unwrap();
            out.extend([b.u_min, b.u_max, b.v_min, b.v_max]);
        }
    }
    out
}

/// A cylinder wall's sides are straight images too.
#[test]
fn a_cylinder_walls_boxes_move_with_the_model_at_a_dual() {
    let h = 1e-6;
    let (lo, hi) = (wall_ends(&post::<f64>(-h)), wall_ends(&post::<f64>(h)));
    let dual = wall_ends(&post(Dual64::variable(0.0)));
    assert_eq!(dual.len(), 3 * 4 * 4, "three walls of four sides");
    let mut moved = 0;
    for ((d, lo), hi) in dual.iter().zip(&lo).zip(&hi) {
        let slope = (hi - lo) / (2.0 * h);
        assert!(
            (d.deriv - slope).abs() <= 1e-6 * (1.0 + slope.abs()),
            "tangent {}, difference {slope}",
            d.deriv
        );
        moved += usize::from(slope.abs() > 1e-3);
    }
    assert!(moved > 8, "{moved} ends move, too few to show a tangent");
}
