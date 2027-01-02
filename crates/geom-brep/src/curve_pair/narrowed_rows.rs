//! **What [`narrowed`] hands on holds the root of every member**: curves boxed
//! from a rounding to a centimetre, members drawn from the boxes, and each
//! member's own root found apart from the reader.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom/src/curves/conic.rs",
];

use core::f64::consts::PI;

use geom::{Circle, Curve3, Ellipse, Frame, Line};
use geom_core::lift::Stated;
use geom_core::{Band, Bounds as _, Interval, Point3, Real, Size, Vec3};
use test_utils::fuzz;

use super::{Span, narrowed};

const Z: f64 = 1e-12;

/// A curve through `at`, running toward `turn` there, and its parameter there.
fn through(rng: &mut fuzz::Rng, at: [f64; 2], turn: f64) -> (Curve3<f64>, f64) {
    let up = Vec3::new(0.0, 0.0, 1.0);
    let toward = |angle: f64| Vec3::new(angle.cos(), angle.sin(), 0.0);
    let point = Point3::new(at[0], at[1], 0.0);
    if rng.below(3) == 0 {
        let t = rng.range(0.3, 20.0);
        let (line, _) = Line::chord(point - toward(turn) * t, point + toward(turn));
        return (Curve3::Line(line), t);
    }
    let p = rng.range(0.5, 20.0);
    let q = if rng.below(2) == 0 {
        p
    } else {
        p * rng.range(0.2, 0.9)
    };
    let t = rng.range(-PI, PI);
    let (sin, cos) = t.sin_cos();
    let seam = turn - (q * cos).atan2(-p * sin);
    let (u, v) = (toward(seam), toward(seam + 0.5 * PI));
    let on = Frame::new(point - u * (p * cos) - v * (q * sin), up, u);
    let (major, minor) = (Size::fixture(p), Size::fixture(q));
    let curve = if p.to_bits() == q.to_bits() {
        Curve3::Circle(Circle::new(on, major))
    } else {
        Curve3::Ellipse(Ellipse::new(on, major, minor))
    };
    (curve, t)
}

/// `curve` moved by `by`, at any scalar.
fn moved<T: Real>(curve: &Curve3<T>, by: [T; 2]) -> Curve3<T> {
    let by = Vec3::new(by[0], by[1], T::zero());
    match curve {
        Curve3::Line(line) => Curve3::Line(Line {
            origin: line.origin + by,
            ..*line
        }),
        Curve3::Circle(c) => Curve3::Circle(c.placed(|at| at.with_origin(at.origin() + by))),
        Curve3::Ellipse(c) => Curve3::Ellipse(c.mapped(|at| at.with_origin(at.origin() + by))),
        _ => unreachable!("a line, a circle or an ellipse"),
    }
}

/// The two parameters at which `a` and `b` cross, by Newton's method from
/// `from`, and how far it can stand from them; `None` where it does not settle.
fn root(a: &Curve3<f64>, b: &Curve3<f64>, from: [f64; 2]) -> Option<([f64; 2], f64)> {
    let cross = |x: Vec3<f64>, y: Vec3<f64>| x.x * y.y - x.y * y.x;
    let [mut s, mut t] = from;
    for _ in 0..12 {
        let w = b.eval(t) - a.eval(s);
        let (p, q) = (a.deriv(s), b.deriv(t));
        let turn = cross(p, q);
        s += cross(w, q) / turn;
        t += cross(w, p) / turn;
    }
    let sine = cross(a.deriv(s).normalize(), b.deriv(t).normalize()).abs();
    let slow = a.deriv(s).norm().min(b.deriv(t).norm());
    let near = (s - from[0]).abs() + (t - from[1]).abs() < 0.3;
    (near && sine > 0.05).then(|| ([s, t], 60.0 * 64.0 * f64::EPSILON / (sine * slow)))
}

/// **Every member's root is in the boxes handed on**, wherever they are not
/// the ones handed in, and so wherever those held it. Three ways the boxes
/// handed in stand to the members' roots: about them all with some to spare;
/// about them all but for a part of the zero, as an ellipse's foot can stand;
/// and about no more than one point near them.
///
/// It counts the boxes that were taken, by width, so that handing each back
/// does not pass.
///
/// Red where the two tangents are read at the boxes' middles alone, where a
/// step is taken that does not lie in the boxes, and where a step is turned
/// round or cut short.
#[test]
fn narrowed_boxes_hold_every_members_root() {
    let i = <Interval as Real>::from_f64;
    let band = Band::new(Z, 10.0 * Z).unwrap();
    let mut rng = fuzz::start("narrowed_boxes_hold_every_members_root");
    // Taken, of read: for curves boxed under a tenth of the zero, and wider.
    let mut taken = [[0_usize; 2]; 2];
    for k in 0..fuzz::scaled(1500) {
        let r = &mut rng;
        let at = [r.range(-5.0, 5.0), r.range(-5.0, 5.0)];
        let turn = r.range(-PI, PI);
        let across = turn + r.range(0.2, PI - 0.2);
        let (a, s) = through(r, at, turn);
        let (b, t) = through(r, at, across);
        let wide = if k % 2 == 0 {
            r.log_uniform(1e-15, 0.1 * Z)
        } else {
            r.log_uniform(Z, 1e-2)
        };
        let sides = [0; 4].map(|_| wide * r.range(-1.0, 1.0));
        let boxed = |x: f64| Interval::from_bounds(x.min(0.0), x.max(0.0));
        let corner =
            |bits: usize| core::array::from_fn(|j| if bits >> j & 1 == 1 { sides[j] } else { 0.0 });
        let mut members: Vec<[f64; 4]> = (0..16).map(corner).collect();
        members.extend((0..4).map(|_| sides.map(|x| x * r.unit())));
        let roots: Option<Vec<_>> = members
            .iter()
            .map(|m| {
                let (a, b) = (moved(&a, [m[0], m[1]]), moved(&b, [m[2], m[3]]));
                root(&a, &b, [s, t])
            })
            .collect();
        let Some(roots) = roots else { continue };
        let of = |which: usize| {
            let each = roots.iter().map(|(root, _)| root[which]);
            (
                each.clone().fold(f64::MAX, f64::min),
                each.fold(f64::MIN, f64::max),
            )
        };
        let curves = [&a, &b];
        let boxes = [0, 1].map(|which| {
            let (lo, hi) = of(which);
            let zero = Z / curves[which].deriv([s, t][which]).norm();
            match k % 3 {
                0 => {
                    let spare = (hi - lo + zero) * r.range(0.0, 1.0);
                    (lo - spare * r.unit(), hi + spare * r.unit())
                }
                1 => {
                    let short = (0.3 * zero).min(0.5 * (hi - lo));
                    (lo + short, hi)
                }
                _ => {
                    let off = lo + r.log_uniform(1e-13, 0.1);
                    (off, off)
                }
            }
        });
        let [ta, tb] = boxes.map(|(lo, hi)| Interval::from_bounds(lo, hi));
        let (a, b) = (
            moved(&a.fixture_at(Stated(i)), [boxed(sides[0]), boxed(sides[1])]),
            moved(&b.fixture_at(Stated(i)), [boxed(sides[2]), boxed(sides[3])]),
        );
        let spans = [(&a, s), (&b, t)].map(|(c, t)| Span::new(c, (i(t - 1.0), i(t + 1.0))));
        let got = narrowed((&spans[0], &spans[1]), (ta, tb), band);
        let ends = |x: Interval| x.ends().unwrap().pair();
        let kept = ends(got.0) == ends(ta) && ends(got.1) == ends(tb);
        if k % 3 == 0 {
            let of = &mut taken[usize::from(wide >= Z)];
            of[1] += 1;
            of[0] += usize::from(!kept);
        }
        if kept {
            continue;
        }
        for (root, off) in &roots {
            for (x, got) in root.iter().zip([got.0, got.1]) {
                let (lo, hi) = ends(got);
                assert!(
                    lo - off <= *x && *x <= hi + off,
                    "draw {k}: a root at {x} is out of [{lo}, {hi}] by {:e} zeros; {}",
                    (lo - x).max(x - hi) / Z,
                    fuzz::replay()
                );
            }
        }
    }
    let [fine, wide] = taken;
    println!(
        "taken {fine:?} where the curves are boxed under a tenth of the zero, {wide:?} where wider"
    );
    assert!(
        10 * fine[0] >= 9 * fine[1] && 2 * wide[0] >= wide[1],
        "taken {fine:?} and {wide:?}; {}",
        fuzz::replay()
    );
}
