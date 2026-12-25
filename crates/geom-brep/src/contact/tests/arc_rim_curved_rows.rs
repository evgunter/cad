//! A wall along an arc beside a sphere, a cylinder, a cone or a torus.
#![allow(clippy::pedantic)]

use super::arc_rim_rows::{Rim, image, unit};
use super::*;
use core::f64::consts::{FRAC_PI_2, PI};

/// A deterministic draw in `[0, 1)`.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn within(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}

/// A face that holds the unit circle of the plane `z = 0`, with its
/// outward normal at a point of it, up to a positive factor, written here
/// apart from the reader's.
struct Face {
    name: &'static str,
    surface: Surface<f64>,
    normal: Box<dyn Fn([f64; 3]) -> [f64; 3]>,
}

fn faces(draw: &mut Draw) -> Vec<Face> {
    let up = [0.0, 0.0, 1.0];
    let h = draw.within(-1.5, 1.5);
    let half = draw.within(0.2, 1.3);
    let below = 1.0 / half.tan();
    let tube = draw.within(0.05, 0.45);
    let at = draw.within(0.0, 2.0 * PI);
    let (major, z) = (1.0 - tube * at.cos(), -tube * at.sin());
    let far = draw.within(1.2, 4.0);
    vec![
        Face {
            name: "a sphere",
            surface: sphere([0.0, 0.0, h], (1.0 + h * h).sqrt()),
            normal: Box::new(move |[x, y, z]| [x, y, z - h]),
        },
        Face {
            name: "a cylinder",
            surface: cylinder([0.0; 3], up, 1.0),
            normal: Box::new(|[x, y, _]| [x, y, 0.0]),
        },
        Face {
            name: "a cone",
            surface: cone([0.0, 0.0, -below], half),
            normal: Box::new(move |[x, y, _]| [x, y, -half.tan()]),
        },
        Face {
            name: "a torus about its parallel",
            surface: torus([0.0, 0.0, z], major, tube),
            normal: Box::new(move |[x, y, _]| [at.cos() * x, at.cos() * y, at.sin()]),
        },
        Face {
            name: "a torus about its meridian",
            surface: Surface::Torus {
                frame: frame([-far, 0.0, 0.0], [0.0, 1.0, 0.0]),
                ring: geom::RingTorus::fixture(far, 1.0, geom_core::Tol::witness()),
            },
            normal: Box::new(|[x, y, z]| [x, y, z]),
        },
    ]
}

/// The class of `wall` beside `face` along the arc over `ends`, `None` where
/// the turn bound is asked in its place.
fn class(
    wall: &Rim,
    face: &Surface<f64>,
    face_plus: bool,
    ends: (f64, f64),
) -> Option<Contact<f64>> {
    let (surface, carrier) = (wall.surface::<f64>(1.0), unit(1.0));
    let held = image(wall, &surface, &carrier, ends).expect("the wall holds the arc");
    let arm = geom_core::test_support::fixture_lever(1.0);
    let mut pair = [(&surface, Some(&held)), (face, None)];
    if face_plus {
        pair.reverse();
    }
    contact_over(
        pair,
        &carrier,
        ends,
        ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        },
        band(),
    )
    .map(|read| read.expect("an arc rim left undecided is not taken"))
}

/// A wall with its image of the whole arc, sampled.
struct Sampled {
    surface: Surface<f64>,
    held: crate::PcurveCache<f64>,
}

impl Sampled {
    fn of(wall: &Rim) -> Self {
        let surface = wall.surface::<f64>(1.0);
        let held = image(wall, &surface, &unit(1.0), (0.0, wall.angle)).expect("held");
        Self { surface, held }
    }

    /// The sine of the angle at `t`, the wall the plus face, off the wall's
    /// own direction across its row and the face's normal.
    fn sine(&self, face: &Face, t: f64) -> f64 {
        let at = self.held.pcurve().eval(t);
        let ders = self.surface.spline_chart().unwrap().ders(at.x, at.y);
        let tangent = unit(1.0).deriv(t);
        // About the edge: the chart's own normal with its row turned onto
        // the edge's tangent.
        let normal = if ders.du.dot(tangent) > 0.0 {
            tangent.cross(ders.dv)
        } else {
            -tangent.cross(ders.dv)
        };
        let [a, b, c] = (face.normal)([t.cos(), t.sin(), 0.0]);
        let other = Vec3::new(a, b, c);
        normal.cross(other).dot(tangent) / (normal.norm() * other.norm() * tangent.norm())
    }
}

/// **Every class is the one that the sampled normals read**, over random
/// walls, sub-arcs, poses, stretches and faces, the wall as either face:
/// one sign throughout is a crossing of that sign, and both are a turn that
/// the reader brackets between samples of either sign.
#[test]
fn a_wall_beside_each_curved_face_reads_as_its_sampled_normals_do() {
    let mut draw = Draw(7);
    let (mut crossings, mut turns, mut near) = (0, 0, 0);
    for round in 0..150 {
        let arcs = 1 + (3.0 * draw.next()) as usize;
        let angle = draw.within(0.3, 1.5) * arcs as f64;
        let mut wall = Rim::of(angle, arcs, [0.0; 3]);
        // A direction all along, and how far each control point is off it.
        let lean = [
            draw.within(-1.0, 1.0),
            draw.within(-0.5, 0.5),
            draw.within(-1.0, 1.0),
        ];
        let loose = draw.within(0.0, 0.6);
        for step in &mut wall.steps {
            *step = lean.map(|x| x + draw.within(-loose, loose));
        }
        wall.pose = [draw.next() < 0.5, draw.next() < 0.5];
        let ends = if round % 3 == 0 {
            (0.1 * angle, 0.85 * angle)
        } else {
            (0.0, angle)
        };
        let sampled = Sampled::of(&wall);
        for face in faces(&mut draw) {
            let samples: Vec<f64> = (0..=60)
                .map(|k| ends.0 + (ends.1 - ends.0) * f64::from(k) / 60.0)
                .map(|t| sampled.sine(&face, t))
                .collect();
            let (lo, hi) = samples
                .iter()
                .fold((f64::MAX, f64::MIN), |(l, h), &s| (l.min(s), h.max(s)));
            for face_plus in [false, true] {
                let got = class(&wall, &face.surface, face_plus, ends);
                let what = format!("round {round}, {}, {lo}..{hi}: {got:?}", face.name);
                // Swapping the faces turns the sine over.
                let (lo, hi) = if face_plus { (-hi, -lo) } else { (lo, hi) };
                match got {
                    _ if lo.abs().min(hi.abs()) < 1e-2 => near += 1,
                    Some(Contact::Crossing(k)) => {
                        let want = if lo > 0.0 {
                            NonzeroSign::Positive
                        } else {
                            NonzeroSign::Negative
                        };
                        assert!(lo * hi > 0.0 && k.sign == want, "{what}");
                        crossings += 1;
                    }
                    Some(Contact::Mixed {
                        params: (a, b),
                        sign,
                        ..
                    }) => {
                        assert!(lo * hi < 0.0 && sign, "{what}");
                        let at = |t: f64| sampled.sine(&face, t.clamp(ends.0, ends.1));
                        assert!(at(a) * at(b) <= 0.0, "{what}");
                        turns += 1;
                    }
                    _ => panic!("{what}"),
                }
            }
        }
    }
    println!("{crossings} crossings, {turns} turns, {near} too near to say");
    assert!(crossings > 400 && turns > 200, "{crossings} {turns}");
}

/// **A wall that runs on from the face touches it**, along a cylinder's
/// and a cone's rulings and a sphere's meridian.
#[test]
fn a_wall_that_runs_on_from_a_curved_face_touches_it() {
    let angle = 1.9;
    for (what, face, step) in [
        (
            "a cylinder",
            cylinder([0.0; 3], [0.0, 0.0, 1.0], 1.0),
            [0.0, 0.0, 0.7],
        ),
        (
            "a cone",
            cone([0.0, 0.0, -2.0], 0.5f64.atan()),
            [0.35, 0.0, 0.7],
        ),
        (
            "a sphere",
            sphere([0.0, 0.0, -0.5], 1.25f64.sqrt()),
            [-0.25, 0.0, 0.5],
        ),
    ] {
        let wall = Rim::of(angle, 2, step);
        let got = class(&wall, &face, false, (0.0, angle));
        assert!(matches!(got, Some(Contact::Touching)), "{what}: {got:?}");
    }
}

/// **A wall that leans one way off a cylinder's rim turns where it leans
/// along the rim**: a tube tilted off its neck, convex on the far side
/// and concave on the near one. The turn is a quarter turn from the lean, and
/// an edge that ends there is one crease.
#[test]
fn a_tube_that_leans_off_its_neck_turns_a_quarter_turn_from_its_lean() {
    let neck = cylinder([0.0; 3], [0.0, 0.0, 1.0], 1.0);
    // The least lean is `1e5·ε`: its sine is within the band over `1e-5` of
    // the arc beside the turn.
    for lean in [0.3, 1e-2, 1e5 * band().zero()] {
        let (angle, arcs) = (PI, 4);
        let mut wall = Rim::of(angle, arcs, [0.0; 3]);
        // The step is one vector in space, `(lean, 0, 1)`; the fixture
        // scales a middle control point's by `1 / cos` in the plane.
        let half = 0.5 * angle / arcs as f64;
        for (i, step) in wall.steps.iter_mut().enumerate() {
            let (sin, cos) = (i as f64 * half).sin_cos();
            let out = if i % 2 == 0 { 1.0 } else { half.cos() };
            *step = [lean * cos * out, -lean * sin * out, 1.0];
        }
        match class(&wall, &neck, false, (0.0, angle)) {
            Some(Contact::Mixed {
                params: (a, b),
                sign: true,
                ..
            }) => assert!(
                a <= FRAC_PI_2 + 1e-12 && FRAC_PI_2 <= b + 1e-12 && b - a < 1e-2,
                "lean {lean}: {a}..{b}"
            ),
            got => panic!("lean {lean}: {got:?}"),
        }
        for (ends, want) in [
            ((0.0, FRAC_PI_2), NonzeroSign::Negative),
            ((FRAC_PI_2, angle), NonzeroSign::Positive),
        ] {
            let got = class(&wall, &neck, false, ends);
            assert!(
                matches!(&got, Some(Contact::Crossing(k)) if k.sign == want),
                "lean {lean}, {ends:?}: {got:?}"
            );
        }
    }
}

/// **An arc that the face does not hold reads no class of it.** Red where
/// the arc is not decided within the band of the face.
#[test]
fn an_arc_off_the_face_reads_nothing() {
    let wall = Rim::of(1.2, 1, [0.5, 0.0, 1.0]);
    let far = 1.0 + 1e3 * band().zero();
    for (what, face) in [
        ("a cylinder", cylinder([0.0; 3], [0.0, 0.0, 1.0], far)),
        ("a sphere", sphere([0.0; 3], far)),
        ("a cone", cone([0.0, 0.0, -far], FRAC_PI_2 / 2.0)),
        ("a torus", torus([0.0; 3], far - 0.25, 0.25)),
    ] {
        let got = class(&wall, &face, false, (0.0, 1.2));
        assert!(got.is_none(), "{what}: {got:?}");
    }
}
