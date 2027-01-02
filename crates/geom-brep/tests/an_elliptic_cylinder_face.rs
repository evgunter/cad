//! **An elliptic cylinder's face measured**: its flux and area over a band,
//! a patch, a wall with a hole and an oblique cut, against closed forms and
//! a quadrature of the parametrization, at every scalar; the side its loops
//! encode; and the boundaries it refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::{band, eps};
use core::f64::consts::{PI, TAU};
use geom::{Curve3, EllipseArc, SectionAxes, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{
    EdgeRule, FaceContribution, LoopEdge, PropsError, boundary_material_sign_loops,
    curved_face_loops,
};
use geom_core::{Bounds, Dual, Interval, Point3, Real, Sym, Tol, Vec3};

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

impl<T: EdgeRule> Wall<T> {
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

/// **An edge too small for its class is measured the way it runs**: a patch
/// whose lower boundary ends in half a circle five ε in radius, laid on the
/// wall across the section's last ten ε, and whose upper one, run backwards,
/// begins in one. A circle that small is not told from a ruling's point, so it
/// has a projected image, whose turn is read off its ends along the carrier.
/// The patch measures as the one whose sections are whole.
///
/// Mutant: a projected image's turn taken along the carrier whichever way the
/// edge runs (`props::elliptic::boundary`), which leaves the loop open by twice
/// each half circle.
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
