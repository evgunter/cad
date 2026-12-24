//! **Review of the slid extrude** (`Extrusion::Slid`): it answers and
//! refuses where the depth does at a zero slide, on any plane, and where
//! the vector does at any slide, with one body between the two.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Dual64, Interval, Point2, Point3, RigidMotion, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, ValidatedProfile};
use sweep::{ExtrudeError, ExtrudeSide, Extruded, Extrusion, extrude};

const L: [(f64, f64); 6] = [
    (0.0, 0.0),
    (2.0, 0.0),
    (2.0, 1.0),
    (1.0, 1.0),
    (1.0, 2.0),
    (0.0, 2.0),
];

/// Three planes: the xy plane, one tilted about a skew axis, and the
/// same tilted plane far from the origin.
fn planes<T: geom_core::Decide>() -> Vec<(&'static str, SketchPlane<T>)> {
    let k = T::from_f64;
    let tilted = |at: [f64; 3]| {
        SketchPlane::from_frame(RigidMotion::squared(
            Point3::new(k(at[0]), k(at[1]), k(at[2])),
            Vec3::new(k(0.3), k(-0.7), k(0.4)),
            Vec3::new(k(1.0), k(0.2), k(0.1)),
        ))
    };
    vec![
        ("xy", SketchPlane::xy()),
        ("tilted", tilted([0.1, 0.2, 0.3])),
        ("tilted far", tilted([31.0, -17.0, 9.0])),
    ]
}

fn the_l<T: geom_core::Decide>(plane: SketchPlane<T>) -> ValidatedProfile<T> {
    let k = T::from_f64;
    let corners = L.map(|(x, y)| Point2::new(k(x), k(y)));
    Profile::new(plane, vec![ProfileLoop::polygon(corners)])
        .validate(Tol::witness())
        .unwrap()
}

/// A slot: two lines and two half circles.
fn the_slot<T: geom_core::Decide + geom_core::Bounds>(
    plane: SketchPlane<T>,
) -> ValidatedProfile<T> {
    let k = T::from_f64;
    let p = |x: f64, y: f64| Point2::new(k(x), k(y));
    let lp = profile::test_support::bulge_loop(vec![
        (p(0.0, 0.0), k(0.0)),
        (p(2.0, 0.0), k(1.0)),
        (p(2.0, 1.0), k(0.0)),
        (p(0.0, 1.0), k(1.0)),
    ]);
    Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .unwrap()
}

fn said<T: geom_core::Real + topo::AtRestPolicy>(r: &Result<Extruded<T>, ExtrudeError>) -> String {
    match r {
        Ok(_) => "builds".to_owned(),
        Err(e) => e.to_string(),
    }
}

/// The farthest any vertex of `a` stands from its fellow in `b`.
fn apart(a: &Extruded<f64>, b: &Extruded<f64>) -> f64 {
    let at = |e: &Extruded<f64>| -> Vec<Point3<f64>> {
        e.body
            .vertices()
            .map(|(_, v)| *e.body.get_point(v.point).unwrap())
            .collect()
    };
    let (a, b) = (at(a), at(b));
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(&b)
        .map(|(p, q)| (*p - *q).norm())
        .fold(0.0, f64::max)
}

/// A body by every bit it stores, a zero read without its sign.
fn spelled<T: geom_core::Real + topo::AtRestPolicy>(e: &Extruded<T>) -> String {
    [",", " ", ")", "\n"]
        .iter()
        .fold(format!("{e:?}"), |said, end| {
            said.replace(&format!("-0.0{end}"), &format!("0.0{end}"))
        })
}

fn zero_slide_beside_the_depth<T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy>(
    scalar: &str,
) -> Vec<String> {
    let tol = Tol::witness();
    let gate = tol.k() * tol.eps();
    let k = T::from_f64;
    let zero = Vec2::new(T::zero(), T::zero());
    let mut moved = Vec::new();
    for (on, plane) in planes::<T>() {
        for (what, vp) in [("an L", the_l(plane)), ("a slot", the_slot(plane))] {
            for depth in [-0.7, 0.0, 0.99 * gate, 1.01 * gate, 1.5] {
                for side in ExtrudeSide::ALL {
                    let d = extrude(
                        &vp,
                        Extrusion::Distance {
                            depth: k(depth),
                            side,
                        },
                        tol,
                    );
                    let s = extrude(
                        &vp,
                        Extrusion::Slid {
                            depth: k(depth),
                            side,
                            slide: zero,
                        },
                        tol,
                    );
                    let at = format!("{scalar} {on} {what} {depth:e} {side:?}");
                    assert_eq!(said(&d), said(&s), "{at}");
                    if let (Ok(d), Ok(s)) = (&d, &s)
                        && spelled(d) != spelled(s)
                    {
                        moved.push(at);
                    }
                }
            }
        }
    }
    moved
}

/// **A zero slide builds and refuses where the depth does**, on a tilted
/// plane and at the height gate, in the same words. On the xy plane the
/// two bodies are one to the bit.
#[test]
fn a_zero_slide_answers_where_the_depth_does_on_any_plane() {
    let mut moved = zero_slide_beside_the_depth::<f64>("f64");
    moved.extend(zero_slide_beside_the_depth::<Interval>("Interval"));
    moved.extend(zero_slide_beside_the_depth::<Dual64>("Dual64"));
    assert!(moved.iter().all(|m| !m.contains(" xy ")), "{moved:#?}");
}

/// A refusal's words without its numbers.
fn unnumbered(e: &ExtrudeError) -> String {
    e.to_string()
        .chars()
        .filter(|c| !c.is_ascii_digit())
        .collect::<String>()
        .replace("e-", "")
}

/// **A slide and the vector it comes to are one extrusion**: they build
/// the same prism, whose volume is the area times the depth, at slides of
/// zero on one axis and far past the depth.
#[test]
fn a_slide_is_the_vector_it_comes_to() {
    let tol = Tol::witness();
    let mut split = Vec::new();
    for (on, plane) in planes::<f64>() {
        let vp = the_l(plane);
        let (u, v, n) = (
            plane.frame().u().get(),
            plane.frame().v().get(),
            plane.normal().get(),
        );
        for depth in [1.5, 0.01, 20.0 * tol.k() * tol.eps()] {
            for (x, y) in [
                (0.5, 0.0),
                (0.0, -0.5),
                (1e-7, 0.0),
                (0.0, 1e-13),
                (3.0, 4.0),
                (50.0, -20.0),
                (1000.0, 1.0),
                (0.3, 0.2),
                (1.0, 1.0),
            ] {
                for side in ExtrudeSide::ALL {
                    let z = match side {
                        ExtrudeSide::Along => depth,
                        ExtrudeSide::Against => -depth,
                    };
                    let s = extrude(
                        &vp,
                        Extrusion::Slid {
                            depth,
                            side,
                            slide: Vec2::new(x, y),
                        },
                        tol,
                    );
                    let w = extrude(&vp, Extrusion::Vector(n * z + u * x + v * y), tol);
                    let at = format!("{on} {depth:e} {side:?} ({x}, {y})");
                    match (&s, &w) {
                        (Ok(s), Ok(w)) => {
                            let far = apart(s, w);
                            assert!(
                                far < 1e-12 * (1.0 + x.abs() + y.abs() + 40.0),
                                "{at}: {far:e}"
                            );
                            let volume = crate::common::differential::body_volume(&s.body);
                            let off = (volume - 3.0 * depth).abs();
                            assert!(
                                off < 1e-9 * (1.0 + x.abs()),
                                "{at}: {volume} for {}",
                                3.0 * depth
                            );
                        }
                        (Err(a), Err(b)) if unnumbered(a) == unnumbered(b) => {
                            split.push(format!("{at}: both refuse: {a}"));
                        }
                        _ => split.push(format!(
                            "{at}: DIFFER\n   slid {}\n   vector {}",
                            said(&s),
                            said(&w)
                        )),
                    }
                }
            }
        }
    }
    split.retain(|s| s.contains("DIFFER"));
    assert!(split.is_empty(), "{}", split.join("\n"));
}

/// **What a slide's far end does as its slide moves**: its tangent is one
/// along the slid axis, at a slide of zero as anywhere.
#[test]
fn a_slides_tangent_moves_the_far_end_alone() {
    let tol = Tol::witness();
    let c = Dual64::constant;
    for at in [0.0, 0.25, -3.0] {
        for (on, plane) in planes::<Dual64>() {
            let u = plane.frame().u().get();
            let slide = Vec2::new(Dual64::variable(at), c(0.0));
            let built = extrude(
                &the_l(plane),
                Extrusion::Slid {
                    depth: c(1.5),
                    side: ExtrudeSide::Along,
                    slide,
                },
                tol,
            )
            .unwrap();
            let mut far = 0;
            for (_, v) in built.body.vertices() {
                let p = built.body.get_point(v.point).unwrap();
                let (dx, dy, dz) = (p.x.deriv, p.y.deriv, p.z.deriv);
                let moved = (dx * dx + dy * dy + dz * dz).sqrt();
                if moved > 1e-9 {
                    let off =
                        (dx - u.x.value).abs() + (dy - u.y.value).abs() + (dz - u.z.value).abs();
                    assert!(off < 1e-12, "{on} {at}: {dx} {dy} {dz}");
                    far += 1;
                }
            }
            assert_eq!(
                far, 6,
                "{on} {at}: the far end moves and the near one stands"
            );
        }
    }
}
