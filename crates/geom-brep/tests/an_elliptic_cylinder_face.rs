//! **An elliptic cylinder's face measured**: its flux and area over a band,
//! a patch, a wall with a hole and an oblique cut, against closed forms and
//! a quadrature of the parametrization, at every scalar; the side its loops
//! encode; and the boundaries it refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::{band, eps};
use core::f64::consts::{PI, TAU};
use geom::{Curve3, EllipseArc, SectionAxes, Surface};
use geom_brep::props::{
    FaceContribution, LoopEdge, PropsError, boundary_material_sign_loops, curved_face_loops,
};
use geom_brep::{FaceSense, PlaneEllipticSection, Reach, plane_elliptic_section};
use geom_core::{Bounds, Decide, Dual, Interval, Point3, Real, Sym, Tol, Vec3};

const SECTIONS: [(f64, f64); 4] = [(2.0, 1.25), (0.75, 2.0), (3.0, 0.25), (1.5, 1.5)];

fn lit<T: Real>(x: f64) -> T {
    T::from_f64(x)
}

fn frame<T: Real>() -> geom::Frame<T> {
    let v = |x: f64, y: f64, z: f64| {
        let third = |k: f64| T::from_f64(k) / T::from_f64(3.0);
        Vec3::new(third(x), third(y), third(z))
    };
    geom::Frame::new(
        Point3::new(lit(-0.5), lit(4.0), lit(1.25)),
        v(2.0, 2.0, 1.0),
        v(1.0, -2.0, 2.0),
    )
}

/// The wall, its semi-axes `a + da` and `b` so a dual can seed `da`.
#[derive(Clone, Copy)]
struct Wall<T: Real> {
    a: T,
    b: T,
}

/// A plane section `v = h + p·cos u + q·sin u`, one of `p` and `q` zero, so
/// its semi-diameters at `u = 0` and at a quarter turn are its semi-axes.
#[derive(Clone, Copy)]
struct Cut {
    h: f64,
    p: f64,
    q: f64,
}

const fn level(h: f64) -> Cut {
    Cut { h, p: 0.0, q: 0.0 }
}

impl Cut {
    fn at(self, u: f64) -> f64 {
        self.h + self.p * u.cos() + self.q * u.sin()
    }
}

impl<T: Decide> Wall<T> {
    fn surface(self) -> Surface<T> {
        let radius = |x: T| {
            geom::surfaces::Radius::of(
                x,
                geom_core::SizeRole::Given,
                geom::RadiusMint::Convention,
                band(),
            )
            .expect("a radius")
        };
        Surface::EllipticCylinder {
            frame: frame(),
            section: SectionAxes::new(radius(self.a), radius(self.b)),
        }
    }

    /// The section of `cut`, whose parameter is `u`.
    fn section(self, cut: Cut) -> Curve3<T> {
        let f = frame::<T>();
        let (a, b) = (
            f.u_ref() * self.a + f.axis() * lit(cut.p),
            f.v_ref() * self.b + f.axis() * lit(cut.q),
        );
        let (la, lb) = (a.norm(), b.norm());
        let (x, y) = (a / la, b / lb);
        let size = |x: T| geom_core::Size::fixture(x);
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(f.origin() + f.axis() * lit(cut.h), x.cross(y), x),
            size(la),
            size(lb),
        ))
    }

    fn along(self, cut: Cut, (u0, u1): (f64, f64)) -> LoopEdge<T> {
        let (lo, hi) = (u0.min(u1), u0.max(u1));
        LoopEdge::hand_built(self.section(cut), lit(lo), lit(hi), u0 < u1, 0, 1)
    }

    fn up(self, u: f64, (v0, v1): (f64, f64)) -> LoopEdge<T> {
        let f = frame::<T>();
        let (s, c) = lit::<T>(u).sin_cos();
        let foot = f.origin() + f.u_ref() * (self.a * c) + f.v_ref() * (self.b * s);
        let (lo, hi) = (v0.min(v1), v0.max(v1));
        LoopEdge::hand_built(
            Curve3::line(foot, f.axis_unit()),
            lit(lo),
            lit(hi),
            v0 < v1,
            0,
            1,
        )
    }

    /// The patch between two sections over a span of `u`, wound with its
    /// inside on the left about the outward normal.
    fn patch(self, (low, high): (Cut, Cut), (u0, u1): (f64, f64)) -> Vec<LoopEdge<T>> {
        vec![
            self.along(low, (u0, u1)),
            self.up(u1, (low.at(u1), high.at(u1))),
            self.along(high, (u1, u0)),
            self.up(u0, (high.at(u0), low.at(u0))),
        ]
    }

    fn measure(self, loops: &[Vec<LoopEdge<T>>]) -> Result<FaceContribution<T>, PropsError> {
        let loops: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
        curved_face_loops(&self.surface(), &loops, FaceSense::ALONG, band())
    }
}

/// The patch's flux about the world origin and its area, by Gauss panels in
/// `u` of the parametrization's own cross product.
fn oracle((a, b): (f64, f64), (low, high): (Cut, Cut), (u0, u1): (f64, f64)) -> (f64, f64) {
    const X: f64 = 0.774_596_669_241_483_4;
    let f = frame::<f64>();
    let n = 400;
    let h = (u1 - u0) / f64::from(n);
    let (mut flux, mut area) = (0.0, 0.0);
    for i in 0..n {
        for (x, w) in [(-X, 5.0 / 9.0), (0.0, 8.0 / 9.0), (X, 5.0 / 9.0)] {
            let u = u0 + h * (f64::from(i) + 0.5 + 0.5 * x);
            let (s, c) = u.sin_cos();
            let along = f.v_ref() * (b * c) - f.u_ref() * (a * s);
            let normal = along.cross(f.axis());
            let p = f.origin() + f.u_ref() * (a * c) + f.v_ref() * (b * s);
            let tall = (high.at(u) - low.at(u)) * w * h * 0.5;
            // `n·k = 0`, so the density does not depend on `v`.
            flux += (p - Point3::origin()).dot(normal) * tall;
            area += normal.norm() * tall;
        }
    }
    (flux, area)
}

const TILTED: Cut = Cut {
    h: 1.5,
    p: 0.4,
    q: 0.0,
};
const TILTED_ACROSS: Cut = Cut {
    h: 1.5,
    p: 0.0,
    q: -0.7,
};
const CUTS: [(Cut, Cut); 4] = [
    (level(0.0), level(2.0)),
    (level(-0.5), TILTED),
    (level(-0.5), TILTED_ACROSS),
    (Cut { h: -1.0, ..TILTED }, TILTED_ACROSS),
];
const SPANS: [(f64, f64); 5] = [
    (0.0, PI / 2.0),
    (0.3, 1.1),
    (2.0, 5.5),
    (-0.2, 6.0),
    (1.0, 1.02),
];

fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1e-10, "{what}: {got} against {want}");
}

/// **A right cylinder on an ellipse holds `π·a·b·h` whatever its caps'
/// tilt**: the band's flux about a point of the axis is twice that (its
/// caps carry the third part), read here with the axis point's own share
/// taken off; and its area is the section's perimeter by the mean height,
/// since a tilt's cosine integrates against the speed to nothing.
#[test]
fn a_band_between_two_sections_measures_by_its_mean_height() {
    for (a, b) in SECTIONS {
        let wall = Wall { a, b };
        for (low, high) in CUTS {
            let rims = [
                vec![wall.along(low, (0.0, TAU))],
                vec![wall.along(high, (TAU, 0.0))],
            ];
            let got = wall.measure(&rims).expect("a band");
            let tall = high.h - low.h;
            let (flux, area) = oracle((a, b), (low, high), (0.0, TAU));
            close(got.flux, flux, "a band's flux");
            close(got.area, area, "a band's area");
            close(got.area, EllipseArc::new(a, b).perimeter() * tall, "area");
            // About the axis point alone.
            let share: Vec3<f64> = rims.iter().fold(Vec3::zero(), |sum, lp| {
                sum + geom_brep::props::loop_vector_area(lp, Point3::origin()).unwrap()
            });
            let about = got.flux - (frame::<f64>().origin() - Point3::origin()).dot(share);
            close(about, 2.0 * PI * a * b * tall, "a band's volume");
        }
    }
}

#[test]
fn a_patch_measures_as_its_parametrization_integrates() {
    for (a, b) in SECTIONS {
        let wall = Wall { a, b };
        for cuts in CUTS {
            for span in SPANS {
                let got = wall.measure(&[wall.patch(cuts, span)]).expect("a patch");
                let (flux, area) = oracle((a, b), cuts, span);
                close(got.flux, flux, "a patch's flux");
                close(got.area, area, "a patch's area");
            }
        }
    }
}

/// An enclosure holds the quadrature and is narrow, and a symbolic reading
/// carries the plain one's value.
#[test]
fn a_patch_measures_at_an_enclosure_and_at_a_symbol() {
    for (a, b) in SECTIONS {
        for (cuts, span) in CUTS.into_iter().zip(SPANS) {
            {
                let (flux, area) = oracle((a, b), cuts, span);
                let at = Interval::from_f64;
                let wall = Wall { a: at(a), b: at(b) };
                let got = wall.measure(&[wall.patch(cuts, span)]).expect("a patch");
                for (got, want) in [(got.flux, flux), (got.area, area)] {
                    let ends = got.ends().expect("a real reading");
                    assert!(
                        ends.lo() <= want && want <= ends.hi(),
                        "{ends:?} misses {want}"
                    );
                    assert!(ends.hi() - ends.lo() < 1e-10, "{got:?}");
                }
            }
        }
        let (cuts, span) = (CUTS[3], SPANS[2]);
        let plain = Wall { a, b };
        let want = plain.measure(&[plain.patch(cuts, span)]).expect("a patch");
        let at = Sym::<f64>::from_f64;
        let wall = Wall { a: at(a), b: at(b) };
        let got = wall.measure(&[wall.patch(cuts, span)]).expect("a patch");
        close(got.flux.ends().unwrap().lo(), want.flux, "a symbol's flux");
        close(got.area.ends().unwrap().lo(), want.area, "a symbol's area");
    }
}

/// **A half wall reads at an enclosure**, its anchor on the axis, where the
/// anchor has no direction to read.
#[test]
fn a_wall_anchored_on_its_axis_measures_at_an_enclosure() {
    for (a, b) in SECTIONS {
        let at = Interval::from_f64;
        let wall = Wall { a: at(a), b: at(b) };
        let (cuts, span) = ((level(-0.5), TILTED), (0.0, PI));
        let got = wall
            .measure(&[wall.patch(cuts, span)])
            .expect("a half wall");
        let (flux, area) = oracle((a, b), cuts, span);
        for (got, want) in [(got.flux, flux), (got.area, area)] {
            let ends = got.ends().expect("a real reading");
            assert!(
                ends.lo() <= want && want <= ends.hi(),
                "{ends:?} misses {want}"
            );
            assert!(ends.hi() - ends.lo() < 1e-10, "{got:?}");
        }
    }
}

/// The derivative in a semi-axis is the quadrature's difference quotient.
#[test]
fn a_patch_measures_at_a_dual() {
    let h = 1e-5;
    for (a, b) in [(2.0, 1.25), (0.75, 2.0)] {
        for cuts in CUTS {
            for span in SPANS {
                let wall = Wall {
                    a: Dual::new(a, 1.0),
                    b: Dual::constant(b),
                };
                let got = wall.measure(&[wall.patch(cuts, span)]).expect("a patch");
                let (up, down) = (
                    oracle((a + h, b), cuts, span),
                    oracle((a - h, b), cuts, span),
                );
                for (got, want) in [
                    (got.flux.deriv, (up.0 - down.0) / (2.0 * h)),
                    (got.area.deriv, (up.1 - down.1) / (2.0 * h)),
                ] {
                    assert!((got - want).abs() < 1e-6, "{got} against {want}");
                }
            }
        }
    }
}

/// **A wall spanning little of its ellipse keeps its bulge's digits**: about
/// its own corner the flux is `a·b·∬(1 − cos δ)` to within the corner's
/// share, five orders under the terms the plain form differences.
#[test]
fn a_shallow_patch_keeps_its_bulge() {
    let (a, b) = (400.0, 250.0);
    let (u0, wide, tall) = (0.7, 2e-3, 0.5);
    let f = frame::<f64>();
    let point = |u: f64| f.u_ref() * (a * u.cos()) + f.v_ref() * (b * u.sin());
    // A frame that puts the patch's first corner at the world origin.
    let moved = geom::Frame::new(Point3::origin() - point(u0), f.axis(), f.u_ref());
    let shift = moved.origin() - f.origin();
    let wall = Wall { a, b };
    let surface = Surface::EllipticCylinder {
        frame: moved,
        section: SectionAxes::fixture(a, b, Tol::witness()),
    };
    let edges: Vec<LoopEdge<f64>> = wall
        .patch((level(0.0), level(tall)), (u0, u0 + wide))
        .into_iter()
        .map(|e| LoopEdge {
            carrier: match e.carrier {
                Curve3::Line(l) => Curve3::line(l.origin + shift, l.dir),
                Curve3::Ellipse(c) => Curve3::Ellipse(geom::Ellipse::new(
                    c.frame().with_origin(c.frame().origin() + shift),
                    geom_core::Size::fixture(c.semi_u()),
                    geom_core::Size::fixture(c.semi_v()),
                )),
                other => other,
            },
            ..e
        })
        .collect();
    let got = curved_face_loops(&surface, &[&edges], FaceSense::ALONG, band()).unwrap();
    // `∬(1 − cos δ) = tall·(wide − sin wide)`.
    let want = a * b * tall * (wide - wide.sin());
    assert!(
        (got.flux / want - 1.0).abs() < 1e-6,
        "{} against {want}",
        got.flux
    );
}

/// **The side is the loops'**: run back they encode the other, and carry
/// the flux negated. A hole takes its area off, and one wound with its face
/// refuses.
#[test]
fn the_loops_carry_the_side_and_the_holes() {
    let wall = Wall { a: 2.0, b: 1.25 };
    let surface = wall.surface();
    let cuts = (level(0.0), level(2.0));
    let outer = wall.patch(cuts, (0.3, 2.4));
    let back = |lp: &[LoopEdge<f64>]| -> Vec<LoopEdge<f64>> {
        lp.iter()
            .rev()
            .map(|e| LoopEdge {
                forward: !e.forward,
                ..e.clone()
            })
            .collect()
    };
    let side = |lp: &[LoopEdge<f64>]| {
        boundary_material_sign_loops(&surface, &[lp], band()).expect("a side")
    };
    let reversed = back(&outer);
    assert_ne!(side(&outer), side(&reversed));
    let whole = wall.measure(std::slice::from_ref(&outer)).unwrap();
    let other = wall.measure(std::slice::from_ref(&reversed)).unwrap();
    close(whole.flux, -other.flux, "the other side's flux");
    close(whole.area, other.area, "the other side's area");

    let hole = wall.patch((level(0.5), level(1.25)), (0.8, 1.7));
    let cut = wall.measure(std::slice::from_ref(&hole)).unwrap();
    let holed = wall.measure(&[outer.clone(), back(&hole)]).unwrap();
    close(holed.flux, whole.flux - cut.flux, "a holed wall's flux");
    close(holed.area, whole.area - cut.area, "a holed wall's area");
    assert_eq!(
        wall.measure(&[outer, hole]).unwrap_err(),
        PropsError::RingWoundWithFace
    );
}

/// A lone rim bounds nothing, a loop left open is refused, and an edge off
/// the wall is a contradiction.
#[test]
fn a_boundary_that_bounds_nothing_refuses() {
    let wall = Wall { a: 2.0, b: 1.25 };
    let rim = wall.along(level(0.0), (0.0, TAU));
    assert_eq!(
        wall.measure(&[vec![rim]]).unwrap_err(),
        PropsError::LoopsWindChart
    );
    let mut open = wall.patch((level(0.0), level(2.0)), (0.3, 1.1));
    open[1] = wall.up(1.2, (0.0, 2.0));
    assert_eq!(
        wall.measure(&[open]).unwrap_err(),
        PropsError::ChartLoopOpen
    );
    let mut off = wall.patch((level(0.0), level(2.0)), (0.3, 1.1));
    let wider = Wall {
        a: 2.0 + 1e3 * eps(),
        b: 1.25,
    };
    off[0] = wider.along(level(0.0), (0.3, 1.1));
    assert!(matches!(
        wall.measure(&[off]).unwrap_err(),
        PropsError::OffSurface { .. }
    ));
}

/// **A section past the band of round measures as its circular neighbour**:
/// no reading divides by the difference of the semi-axes.
#[test]
fn a_nearly_round_wall_measures_as_a_round_one() {
    let r = 1.5;
    let (a, b) = (r + 6.0 * eps(), r - 6.0 * eps());
    let wall = Wall { a, b };
    let got = wall.measure(&[wall.patch(CUTS[1], SPANS[2])]).unwrap();
    let (flux, area) = oracle((a, b), CUTS[1], SPANS[2]);
    close(got.flux, flux, "flux");
    close(got.area, area, "area");
}

/// **An arc on the wall that is no plane section of it is refused**: a
/// circle that touches the wall and climbs it, edged over so short a way
/// that it stands within half the tolerance of the wall. Its own turn is not
/// the wall's, so the closed form is not its height.
///
/// Mutants: the arc taken for the section on its points alone
/// (`section_arc` without its verdict), which measures a face of 9 cm² as
/// one of 0.2 m²; the image's own rate and phase measured in its place.
#[test]
fn an_arc_that_only_touches_the_wall_is_no_section() {
    let (a, b) = (2.0, 1.25);
    let wall = Wall { a, b };
    let f = frame::<f64>();
    for climb in [0.0_f64, 0.7, 1.5, -0.4] {
        let ahead = f.v_ref() * climb.cos() + f.axis() * climb.sin();
        // The wall's own bend that way.
        let bend = a / (b * b) * climb.cos().powi(2);
        for radius in [0.5, 3.0, 100.0, 1000.0] {
            for share in [0.5, 0.9] {
                let run = (2.0 * eps() * share / (1.0 / radius - bend).abs()).sqrt();
                let touch = f.origin() + f.u_ref() * a + f.axis();
                let circle = Curve3::Circle(geom::Circle::new(
                    geom::Frame::new(
                        touch - f.u_ref() * radius,
                        f.u_ref().cross(ahead),
                        f.u_ref(),
                    ),
                    geom_core::Size::fixture(radius),
                ));
                let top = circle.eval(run / radius) - f.origin();
                let u = (top.dot(f.v_ref()) / b).atan2(top.dot(f.u_ref()) / a);
                let tall = top.dot(f.axis());
                let what = format!("a circle of {radius} m, climbing at {climb}, {share} off");
                let got = wall.measure(&[vec![
                    wall.along(level(0.0), (0.0, u)),
                    wall.up(u, (0.0, tall)),
                    LoopEdge::hand_built(circle, 0.0, run / radius, false, 0, 1),
                    wall.up(0.0, (1.0, 0.0)),
                ]]);
                match got {
                    Err(PropsError::NotIsoRectangle { .. } | PropsError::Escalated { .. }) => {}
                    Err(other) => panic!("{what}: {other:?}"),
                    Ok(face) => {
                        let want = 0.5 * (1.0 + tall) * b * u;
                        assert!(
                            (face.area - want).abs() <= 4.0 * eps() * (1.0 + run),
                            "{what}: {} against {want}",
                            face.area
                        );
                    }
                }
            }
        }
    }
}

/// The kernel's own section `v = 1 + p·(cos u − cos from) + q·(sin u − sin
/// from)`, held on its arc.
fn held<T: Decide>((a, b): (f64, f64), (p, q): (f64, f64), from: f64) -> Curve3<T> {
    let f = frame::<T>();
    let (s, c) = lit::<T>(from).sin_cos();
    let up = f.axis() - f.u_ref() * (lit::<T>(p) / lit(a)) - f.v_ref() * (lit::<T>(q) / lit(b));
    let n = up.normalize();
    let across = (f.v_ref() - n * f.v_ref().dot(n)).normalize();
    let through =
        f.origin() + f.u_ref() * (lit::<T>(a) * c) + f.v_ref() * (lit::<T>(b) * s) + f.axis();
    let plane = Surface::Plane {
        frame: geom::Frame::new(through, n, across),
    };
    let wall = Wall {
        a: lit(a),
        b: lit(b),
    }
    .surface();
    let reach = Reach::fixture(f.origin(), lit(5.0));
    match plane_elliptic_section(&plane, &wall, &reach, band()) {
        Ok(PlaneEllipticSection::Ellipse(c) | PlaneEllipticSection::Circle(c)) => c,
        other => panic!("a tilted plane cuts a closed section, got {other:?}"),
    }
}

/// **A short edge of a very long section measures**: the section's far side,
/// whose rounding is past the tolerance, is no part of the edge. The section
/// is 55 km long at the least tolerance and 30,000 km at the default one.
///
/// Mutant: the edge read over its whole conic (`section_arc`'s bound from
/// the start dropped).
#[test]
fn a_short_edge_of_a_long_section_measures() {
    let size = (2.0, 1.25);
    let tall = (4e16 * eps()).min(3e-2 / eps());
    let wall = Wall::<f64> {
        a: lit(size.0),
        b: lit(size.1),
    };
    for from in [0.7, 1.2, 2.9, 4.0] {
        // Up a metre from 1 over the span.
        let (s, c) = f64::sin_cos(from);
        let (p, q) = (-tall * s, tall * c);
        let to = from + 1.0 / tall;
        let at = held::<f64>(size, (p, q), from);
        let f = frame::<f64>();
        let anomaly = |t: f64| {
            let w = at.eval(t) - f.origin();
            (w.dot(f.v_ref()) / size.1).atan2(w.dot(f.u_ref()) / size.0)
        };
        let past = |x: f64| (x + PI).rem_euclid(TAU) - PI;
        let (here, sense) = (anomaly(0.0), past(anomaly(1e-3) - anomaly(0.0)).signum());
        let (t0, t1) = (sense * past(from - here), sense * past(to - here));
        let top = |t: f64| (at.eval(t) - f.origin()).dot(f.axis());
        let edge = LoopEdge::hand_built(
            held::<f64>(size, (p, q), from),
            lit(t0.min(t1)),
            lit(t0.max(t1)),
            t1 < t0,
            0,
            1,
        );
        let got = wall
            .measure(&[vec![
                wall.along(level(0.0), (from, to)),
                wall.up(to, (0.0, top(t1))),
                edge,
                wall.up(from, (top(t0), 0.0)),
            ]])
            .unwrap_or_else(|e| panic!("from {from}, a section {tall:e} m long: {e:?}"));
        let speed = (size.0 * s).hypot(size.1 * c);
        let want = 0.5 * (top(t0) + top(t1)) * speed / tall;
        assert!(
            // The closed form sums terms as long as the section.
            (got.area - want).abs() <= 1e-3 * want + 1e-15 * tall,
            "from {from}: {} against {want}",
            got.area
        );
    }
}

/// **An edge off its wall by less than the tolerance measures**, and to
/// within it, wherever it starts: on a flat section the start's own point
/// along the ray from the axis can stand several tolerances from it, where
/// the whole conic is within one of the wall's.
///
/// Mutant: `section_arc`'s bound over the whole conic dropped.
#[test]
fn an_edge_within_the_tolerance_of_its_wall_measures() {
    let (a, b) = (3.0, 0.25);
    let wall = Wall { a, b };
    let f = frame::<f64>();
    for share in [0.8, -0.8] {
        let rim = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(f.origin() + f.axis(), f.axis(), f.u_ref()),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b + share * eps()),
        ));
        for (from, to) in [(0.05, 0.9), (0.1, TAU), (1.5, 1.6)] {
            let got = wall
                .measure(&[vec![
                    wall.along(level(0.0), (from, to)),
                    wall.up(to, (0.0, 1.0)),
                    LoopEdge::hand_built(rim.clone(), from, to, false, 0, 1),
                    wall.up(from, (1.0, 0.0)),
                ]])
                .unwrap_or_else(|e| panic!("{share} of the band off over {from}..{to}: {e:?}"));
            let (_, want) = oracle((a, b), (level(0.0), level(1.0)), (from, to));
            assert!(
                (got.area - want).abs() <= 8.0 * eps() + 1e-9,
                "{share} over {from}..{to}: {} against {want}",
                got.area
            );
        }
    }
}

/// **An edge too small for its class is measured the way it runs**: a patch
/// whose lower boundary ends in half a circle five ε in radius, laid on the
/// wall across the section's last ten ε, and whose upper one, run backwards,
/// begins in one. A circle that small is not told from a ruling's point, so it
/// has a projected image, and turns the short way between its ends. The patch
/// measures as the one whose sections are whole.
///
/// Mutant: its turn taken along the carrier whichever way the edge runs
/// (`props::elliptic::boundary`), which leaves the loop open by twice each half
/// circle.
#[test]
fn an_edge_too_small_for_its_class_is_measured_the_way_it_runs() {
    let wall = Wall { a: 2.0, b: 0.7 };
    let surface = wall.surface();
    let r = 5.0 * band().zero();
    let (u0, u1) = (0.3, 1.1);
    let near = u1 - 2.0 * r / surface.deriv_u(u1, 0.0).norm();
    let bump = |v: f64, forward: bool| {
        let (from, to) = (surface.eval(near, v), surface.eval(u1, v));
        let back = (from - to).normalize();
        let circle = geom::Circle::new(
            geom::Frame::new(from.mid(to), surface.normal(near, v), back),
            geom_core::Size::fixture(r),
        );
        LoopEdge::hand_built(Curve3::Circle(circle), 0.0, PI, forward, 0, 1)
    };
    let (low, high) = (level(0.0), level(2.0));
    for (edge, v) in [(bump(low.h, true), low.h), (bump(high.h, false), high.h)] {
        let image = geom_brep::chart_pcurve_over(&edge.carrier, 0.0, PI, &surface, band());
        assert!(
            matches!(image, Ok(geom_brep::Pcurve::Projected(_))),
            "at {v}: {image:?}"
        );
    }
    let whole = wall.measure(&[wall.patch((low, high), (u0, u1))]).unwrap();
    let got = wall
        .measure(&[vec![
            wall.along(low, (u0, near)),
            bump(low.h, true),
            wall.up(u1, (low.h, high.h)),
            bump(high.h, false),
            wall.along(high, (near, u0)),
            wall.up(u0, (high.h, low.h)),
        ]])
        .unwrap();
    for (what, got, want) in [
        ("flux", got.flux, whole.flux),
        ("area", got.area, whole.area),
    ] {
        // The half discs' own share, of the second order in their radius.
        let bumps = 2.0 * r * r;
        assert!(
            (got - want).abs() < 1e-12 + bumps,
            "{what}: {got} for {want}"
        );
    }
}

/// **A face with a spline's edge is not this reading's**: a lens between a
/// level section and an oblique one, which measures as the two conics it is
/// bounded by, refuses its side and its measure alike once the oblique one is
/// written as the rational spline that traces it. The quadrature reads it.
///
/// Mutant: a spline taken for a ruling, the one other edge with no conic
/// (`props::elliptic::boundary`), which leaves out what it bounds and reads the
/// side of the level section alone.
#[test]
fn a_face_with_a_splines_edge_is_not_measured_in_closed_form() {
    let wall = Wall { a: 2.0, b: 0.7 };
    let surface = wall.surface();
    let (rise, half) = (0.5, 0.8_f64);
    let cut = Cut {
        h: -rise * half.cos(),
        p: rise,
        q: 0.0,
    };
    let (low, high) = (
        wall.along(level(0.0), (-half, half)),
        wall.along(cut, (half, -half)),
    );
    let conics = [vec![low.clone(), high]];
    let side = |lp: &[LoopEdge<f64>]| boundary_material_sign_loops(&surface, &[lp], band());
    assert!(side(&conics[0]).is_ok() && wall.measure(&conics).is_ok());

    let f = frame::<f64>();
    let centre = f.origin() + f.axis() * cut.h;
    let bulge = (f.u_ref() * wall.a + f.axis() * cut.p) / half.cos();
    let knots =
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let controls = vec![
        surface.eval(half, 0.0),
        centre + bulge,
        surface.eval(-half, 0.0),
    ];
    let spline = geom::NurbsCurve3::new(knots, controls, vec![1.0, half.cos(), 1.0]).unwrap();
    let written = Curve3::Nurbs(std::sync::Arc::new(spline));
    let image = geom_brep::chart_pcurve_over(&written, 0.0, 1.0, &surface, band());
    assert!(
        matches!(image, Ok(geom_brep::Pcurve::Projected(_))),
        "{image:?}"
    );
    let lens = [vec![
        low,
        LoopEdge::hand_built(written, 0.0, 1.0, true, 1, 0),
    ]];
    assert_eq!(side(&lens[0]).unwrap_err(), PropsError::Unimplemented);
    assert_eq!(wall.measure(&lens).unwrap_err(), PropsError::Unimplemented);
}

/// **An edge of any size on the wall is measured right or refused**: arcs of
/// circles that touch the wall and lie along it, from two tolerances in radius
/// to a kilometre, and of tall thin ellipses standing along a ruling, each run
/// while it is within half the tolerance of the wall. The truth is the edge's
/// own height summed over its own turn.
///
/// Mutant: an edge not shown to turn about the axis taken as level whatever
/// its height does (`wall_conic`).
#[test]
fn an_edge_along_the_wall_is_right_at_any_size() {
    let (a, b) = (2.0, 1.25);
    let wall = Wall { a, b };
    let f = frame::<f64>();
    let (out, across, up) = (f.u_ref(), f.v_ref(), f.axis());
    let (mut measured, mut refused) = (0, 0);
    let mut check = |what: String, conic: Curve3<f64>, whole: f64| {
        let off = |t: f64| {
            let w = conic.eval(t) - f.origin();
            ((w.dot(out) / a).hypot(w.dot(across) / b) - 1.0).abs() * a
        };
        // As far along as it stays by the wall.
        let steps = 400;
        let mut run = whole;
        while (0..=steps).any(|i| off(run * f64::from(i) / f64::from(steps)) > 0.5 * eps()) {
            run *= 0.8;
        }
        let at = |t: f64| {
            let w = conic.eval(t) - f.origin();
            ((w.dot(across) / b).atan2(w.dot(out) / a), w.dot(up))
        };
        let mut under = 0.0;
        for i in 0..steps {
            let [(u0, v0), (u1, v1)] =
                [i, i + 1].map(|i| at(run * f64::from(i) / f64::from(steps)));
            under += 0.5 * (v0 + v1) * (u1 - u0) * (a * u0.sin()).hypot(b * u0.cos());
        }
        let ((u0, v0), (u1, v1)) = (at(0.0), at(run));
        let left = -0.8;
        let (_, before) = oracle((a, b), (level(0.0), level(v0)), (left, u0));
        let want = before + under;
        let got = wall.measure(&[vec![
            wall.along(level(0.0), (left, u1)),
            wall.up(u1, (0.0, v1)),
            LoopEdge::hand_built(conic.clone(), 0.0, run, false, 0, 1),
            wall.along(level(v0), (u0, left)),
            wall.up(left, (v0, 0.0)),
        ]]);
        match got {
            Ok(face) => {
                measured += 1;
                assert!(
                    (face.area - want).abs() <= 12.0 * eps() + 1e-12,
                    "{what}, run to {run:e}: {} against {want}, {:e} off",
                    face.area,
                    face.area - want
                );
            }
            Err(
                PropsError::Unimplemented
                | PropsError::NotIsoRectangle { .. }
                | PropsError::Escalated { .. },
            ) => refused += 1,
            Err(other) => panic!("{what}, run to {run:e}: {other:?}"),
        }
    };
    let touch = f.origin() + out * a + up;
    let root = eps().sqrt();
    for radius in [
        2.0 * eps(),
        5.0 * eps(),
        40.0 * eps(),
        0.1 * root,
        root,
        30.0 * root,
        0.5,
        1e3,
    ] {
        for turn in [0.0_f64, 0.7, 1.4, PI / 2.0] {
            let ahead = across * turn.cos() + up * turn.sin();
            let size = || geom_core::Size::fixture(radius);
            // Bending with the wall, and in its tangent plane.
            for (bent, inward) in [("with", -out), ("along", out.cross(ahead))] {
                let circle = Curve3::Circle(geom::Circle::new(
                    geom::Frame::new(touch + inward * radius, (-inward).cross(ahead), -inward),
                    size(),
                ));
                check(
                    format!("a circle of {radius:e} m bent {bent} the wall at {turn}"),
                    circle,
                    3.0,
                );
            }
        }
    }
    for wide in [0.1 * root, 0.5 * root] {
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(touch, out, across),
            geom_core::Size::fixture(wide),
            geom_core::Size::fixture(0.5),
        ));
        check(format!("a tall ellipse {wide:e} m wide"), ellipse, 1.5);
    }
    assert!(
        measured > 0 && refused > 0,
        "{measured} measured, {refused} refused"
    );
}

/// **A height or a turn known only to within more than the band is not taken
/// for none**: at the enclosure scalar, a narrow ellipse standing along a ruling
/// whose height is somewhere from four tolerances to a centimetre, and a level
/// one half a metre across the wall whose reach inward is, refuse by the name of
/// what is not known. The first measures where its height is known to be small.
///
/// Mutant: an undecided class read as shown within the band (`past_band`).
#[test]
fn a_conic_known_only_loosely_is_not_taken_for_level() {
    // On the world's axes, where a box along the axis is one in that
    // coordinate alone.
    let (a, b) = (lit::<Interval>(2.0), lit::<Interval>(1.25));
    let size = |x: Interval| geom_core::Size::fixture(x);
    let (out, across, up) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let on_axis = |v: f64| Point3::origin() + up * lit::<Interval>(v);
    let Surface::EllipticCylinder { section, .. } = (Wall { a, b }).surface() else {
        unreachable!("the wall's own kind")
    };
    let surface = Surface::EllipticCylinder {
        frame: geom::Frame::new(on_axis(0.0), up, out),
        section,
    };
    let rim = |v: f64, (u0, u1): (f64, f64)| {
        let rim = geom::Ellipse::new(geom::Frame::new(on_axis(v), up, out), size(a), size(b));
        let (lo, hi) = (u0.min(u1), u0.max(u1));
        LoopEdge::hand_built(Curve3::Ellipse(rim), lit(lo), lit(hi), u0 < u1, 0, 1)
    };
    let ruling = |u: f64, up_it: bool| {
        let (s, c) = lit::<Interval>(u).sin_cos();
        let foot = on_axis(0.0) + out * (a * c) + across * (b * s);
        let line = Curve3::line(foot, geom_core::UnitVec3::exact_z());
        LoopEdge::hand_built(line, lit(0.0), lit(1.0), up_it, 0, 1)
    };
    let up_to = |most: f64| Interval::from_bounds(4.0 * eps(), most);
    let measure = |normal: Vec3<Interval>, wide: f64, other: Interval| {
        let conic = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(on_axis(1.0) + out * a, normal, across),
            size(lit(wide)),
            size(other),
        ));
        // Half of it, its ends on the level through its centre.
        let end = wide / 1.25;
        let edges = [
            rim(0.0, (-0.8, end)),
            ruling(end, true),
            LoopEdge::hand_built(conic, lit(0.0), lit(PI), true, 0, 1),
            rim(1.0, (-end, -0.8)),
            ruling(-0.8, false),
        ];
        curved_face_loops(&surface, &[&edges], FaceSense::ALONG, band())
    };
    let narrow = 5.0 * eps();
    let close = measure(out, narrow, up_to(8.0 * eps()));
    assert!(close.is_ok(), "a height within the band: {close:?}");
    for (normal, wide, class) in [
        (out, narrow, "ChartClass::CylinderAxial"),
        (up, 0.5, "ChartClass::Orientation"),
    ] {
        let refused = format!("{:?}", measure(normal, wide, up_to(0.01)));
        assert!(
            refused.starts_with("Err(Escalated") && refused.contains(class),
            "{class}: {refused}"
        );
    }
}
