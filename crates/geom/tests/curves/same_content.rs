//! **`Curve3::same_content` reads every value that states a carrier**:
//! for each kind, the carrier is its own content, and a twin with any
//! one stated value one ulp off is not. Two kinds are never one carrier,
//! and a dual answers as its values do.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::Curve3;
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

fn up(x: f64) -> f64 {
    f64::next_up(x)
}

/// A point's or vector's three coordinates with coordinate `i` one ulp
/// off.
fn nudged(p: [f64; 3], i: usize) -> [f64; 3] {
    let mut q = p;
    q[i] = up(q[i]);
    q
}

fn pt(p: [f64; 3]) -> Point3<f64> {
    Point3::new(p[0], p[1], p[2])
}

fn v3(v: [f64; 3]) -> Vec3<f64> {
    Vec3::new(v[0], v[1], v[2])
}

const O: [f64; 3] = [0.25, -0.5, 1.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];
const X: [f64; 3] = [1.0, 0.0, 0.0];

/// The frame's nine values, each in turn one ulp off: `(which, centre,
/// axis, u_ref)`.
/// A frame twin: which value is off, then its centre, axis and `u_ref`.
type FrameTwin = (String, [f64; 3], [f64; 3], [f64; 3]);

/// A kind: its name, its carrier, and each named twin of it.
type Kind = (&'static str, Curve3<f64>, Vec<(String, Curve3<f64>)>);

/// A direction one ulp off squares back to itself where the nudge is
/// along it (`(1 + ulp, 0, 0)` is `x̂` again), so that twin is the same
/// carrier and is not one of these.
fn frame_twins() -> Vec<FrameTwin> {
    let base = frame(O, Z, X);
    let mut out = Vec::new();
    for i in 0..3 {
        out.push((format!("centre[{i}]"), nudged(O, i), Z, X));
        out.push((format!("axis[{i}]"), O, nudged(Z, i), X));
        out.push((format!("u_ref[{i}]"), O, Z, nudged(X, i)));
    }
    out.retain(|(_, c, a, u)| !same_bits(&frame(*c, *a, *u), &base));
    out
}

fn same_bits(f: &geom::Frame<f64>, g: &geom::Frame<f64>) -> bool {
    let b = |v: Vec3<f64>| [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()];
    let o = |p: Point3<f64>| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
    o(f.origin()) == o(g.origin()) && b(f.axis()) == b(g.axis()) && b(f.u_ref()) == b(g.u_ref())
}

fn frame(c: [f64; 3], a: [f64; 3], u: [f64; 3]) -> geom::Frame<f64> {
    geom::Frame::new(pt(c), v3(a), v3(u))
}

fn line(o: [f64; 3], d: [f64; 3]) -> Curve3<f64> {
    Curve3::Line(geom::Line {
        origin: pt(o),
        dir: geom::stated_direction(v3(d)),
    })
}

fn circle(f: geom::Frame<f64>, r: f64) -> Curve3<f64> {
    Curve3::Circle(geom::Circle::new(f, geom_core::Size::fixture(r)))
}

fn ellipse(f: geom::Frame<f64>, su: f64, sv: f64) -> Curve3<f64> {
    Curve3::Ellipse(geom::Ellipse::new(
        f,
        geom_core::Size::fixture(su),
        geom_core::Size::fixture(sv),
    ))
}

fn spiric(c: [f64; 3], a: [f64; 3], u: [f64; 3], big: f64, small: f64, off: f64) -> Curve3<f64> {
    Curve3::Spiric {
        frame: geom::Frame::new(pt(c), v3(a), v3(u)),
        ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        offset: off,
    }
}

const KNOTS: [f64; 7] = [0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0];
const NET: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [1.0, 1.0, 0.0],
    [2.0, 0.0, 0.5],
    [3.0, 1.0, 0.0],
];
const WEIGHTS: [f64; 4] = [1.0, 0.8, 1.25, 1.0];

fn net(knots: &[f64], control: &[[f64; 3]], weights: &[f64]) -> Curve3<f64> {
    Curve3::Nurbs(Arc::new(
        geom::NurbsCurve3::new(
            KnotVector::clamped(knots.to_vec(), 2).unwrap(),
            control.iter().map(|&p| pt(p)).collect(),
            weights.to_vec(),
        )
        .unwrap(),
    ))
}

/// Each kind's carrier, and every twin of it with one stated value one
/// ulp off.
fn kinds() -> Vec<Kind> {
    let mut line_twins = Vec::new();
    for (i, along) in X.into_iter().enumerate() {
        line_twins.push((format!("origin[{i}]"), line(nudged(O, i), X)));
        // Off along itself, a direction is made unit again.
        if along == 0.0 {
            line_twins.push((format!("dir[{i}]"), line(O, nudged(X, i))));
        }
    }
    let frames = frame_twins();
    let base = frame(O, Z, X);
    let circle_twins = frames
        .iter()
        .map(|(w, c, a, u)| (w.clone(), circle(frame(*c, *a, *u), 1.5)))
        .chain([("radius".to_owned(), circle(base, up(1.5)))])
        .collect();
    let ellipse_twins = frames
        .iter()
        .map(|(w, c, a, u)| (w.clone(), ellipse(frame(*c, *a, *u), 2.0, 1.0)))
        .chain([
            ("semi_u".to_owned(), ellipse(base, up(2.0), 1.0)),
            ("semi_v".to_owned(), ellipse(base, 2.0, up(1.0))),
        ])
        .collect();
    let spiric_twins = frames
        .iter()
        .map(|(w, c, a, u)| (w.clone(), spiric(*c, *a, *u, 2.0, 0.5, 0.75)))
        .chain([
            (
                "major_radius".to_owned(),
                spiric(O, Z, X, up(2.0), 0.5, 0.75),
            ),
            (
                "minor_radius".to_owned(),
                spiric(O, Z, X, 2.0, up(0.5), 0.75),
            ),
            ("offset".to_owned(), spiric(O, Z, X, 2.0, 0.5, up(0.75))),
        ])
        .collect();
    let mut net_twins = Vec::new();
    // Each knot run moved as a whole, so the vector stays clamped.
    for (run, idx) in [("start", 0..3), ("interior", 3..4), ("end", 4..7)] {
        let mut k = KNOTS;
        for i in idx {
            k[i] = up(k[i]);
        }
        net_twins.push((format!("knots {run}"), net(&k, &NET, &WEIGHTS)));
    }
    for j in 0..NET.len() {
        for i in 0..3 {
            let mut c = NET;
            c[j] = nudged(c[j], i);
            net_twins.push((format!("control[{j}][{i}]"), net(&KNOTS, &c, &WEIGHTS)));
        }
        let mut w = WEIGHTS;
        w[j] = up(w[j]);
        net_twins.push((format!("weight[{j}]"), net(&KNOTS, &NET, &w)));
    }
    vec![
        ("line", line(O, X), line_twins),
        ("circle", circle(base, 1.5), circle_twins),
        ("ellipse", ellipse(base, 2.0, 1.0), ellipse_twins),
        ("spiric", spiric(O, Z, X, 2.0, 0.5, 0.75), spiric_twins),
        ("nurbs", net(&KNOTS, &NET, &WEIGHTS), net_twins),
    ]
}

#[test]
fn a_twin_one_ulp_off_in_any_stated_value_is_another_carrier() {
    let kinds = kinds();
    for (kind, carrier, twins) in &kinds {
        assert!(carrier.same_content(&carrier.clone()), "{kind}: itself");
        for (which, twin) in twins {
            assert!(
                !carrier.same_content(twin) && !twin.same_content(carrier),
                "{kind}: a twin with {which} one ulp off"
            );
        }
    }
    assert_eq!(
        kinds.iter().map(|(_, _, t)| t.len()).collect::<Vec<_>>(),
        [5, 7, 8, 9, 19],
        "one twin per stated value (a net's knots by run)"
    );
    for (a, ca, _) in &kinds {
        for (b, cb, _) in &kinds {
            if a != b {
                assert!(!ca.same_content(cb), "{a} is not {b}");
            }
        }
    }
}

#[test]
fn a_dual_answers_as_its_value_does() {
    use geom_core::Dual64;
    let constant = |x: f64| Dual64::constant(x);
    let at = |p: [f64; 3]| Point3::new(constant(p[0]), constant(p[1]), constant(p[2]));
    let line = |o: Point3<Dual64>| {
        Curve3::Line(geom::Line {
            origin: o,
            dir: geom_core::UnitVec3::exact_x(),
        })
    };
    let still = line(at(O));
    assert!(
        still.same_content(&still.clone()),
        "constants are one value"
    );
    let mut moving = at(O);
    moving.x = Dual64::new(O[0], 1.0);
    let moving = line(moving);
    assert!(
        moving.same_content(&still) && still.same_content(&moving),
        "a value that moves is the same content as the one it is"
    );
    let mut apart = at(O);
    apart.x = Dual64::new(O[0] + 1.0, 1.0);
    assert!(!moving.same_content(&line(apart)), "another value is not");
}
