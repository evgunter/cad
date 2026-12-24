//! **A wall whose nearest approach to its partner is on a side or at a
//! corner** (C5: anything in band escalates). `φ`'s slope across the side
//! is off zero there, so the wall has no critical point near the partner
//! and the sweep reads every cell regular or excluded, and the side is
//! never met, so the boundary pass finds no root. The rows ask what the
//! classification answers inside the band and past it, at the run's ε.
//!
//! Every pose is built with its distance known in closed form. The wall is
//! the graph of a concave quadratic over the unit square, and `n` is a
//! unit direction whose height over the wall is greatest at `p`, a point
//! of a side or a corner, so the wall lies below the plane of normal `n`
//! at `p`. The partner lies above that plane raised by `gap` and touches
//! it at `p + gap·n`. So the distance between them is `gap`, attained at
//! `p`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/pair_section/spline_implicit.rs",
    "crates/geom-brep/src/pair_section/spline_implicit/curved.rs",
    "crates/geom-brep/src/pair_section/spline_implicit/sides.rs",
    "crates/geom-brep/src/pair_section/spline_implicit/sweep.rs",
    "crates/geom-brep/src/ssi/boundary.rs",
    "crates/geom-brep/src/ssi/section.rs",
];

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};
use test_utils::fuzz;

use super::carry_rows::{band, pt};
use crate::intersect::SectionError;
use crate::pair_section::{Components, SectionRead, SsiLane, pair_section};

/// The wall `z = −a·(x − x₀)² − b·(y − y₀)²` over the rectangle
/// `x × y`, exact in its biquadratic control net; `a = b = 0` is flat.
#[derive(Clone, Copy, Debug)]
struct Dome {
    a: f64,
    b: f64,
    top: (f64, f64),
    x: (f64, f64),
    y: (f64, f64),
}

/// The dome `z = −(x − ½)² − (y − ½)²` over the unit square.
const DOME: Dome = Dome {
    a: 1.0,
    b: 1.0,
    top: (0.5, 0.5),
    x: (0.0, 1.0),
    y: (0.0, 1.0),
};

/// The flat wall `z = 0` over the unit square.
const FLAT: Dome = Dome {
    a: 0.0,
    b: 0.0,
    ..DOME
};

impl Dome {
    fn at(self, x: f64, y: f64) -> Point3<f64> {
        let (dx, dy) = (x - self.top.0, y - self.top.1);
        pt(x, y, -self.a * dx * dx - self.b * dy * dy)
    }

    /// The unit direction whose height over the wall falls off `(x, y)` at
    /// `inward.0` along `x` and `inward.1` along `y`, per unit of its own
    /// height along `z`.
    fn direction(self, (x, y): (f64, f64), inward: (f64, f64)) -> Vec3<f64> {
        let (gx, gy) = (
            -2.0 * self.a * (x - self.top.0),
            -2.0 * self.b * (y - self.top.1),
        );
        let n = Vec3::new(inward.0 - gx, inward.1 - gy, 1.0);
        n * (1.0 / n.norm())
    }

    fn surface(self) -> Surface<f64> {
        let blossom = |c: f64, t: f64, (lo, hi): (f64, f64)| {
            let (l, h) = (lo - t, hi - t);
            [-c * l * l, -c * l * h, -c * h * h]
        };
        let (zx, zy) = (
            blossom(self.a, self.top.0, self.x),
            blossom(self.b, self.top.1, self.y),
        );
        let along = |(lo, hi): (f64, f64)| [lo, 0.5 * (lo + hi), hi];
        let (xs, ys) = (along(self.x), along(self.y));
        let control = (0..3)
            .flat_map(|i| (0..3).map(move |j| (i, j)))
            .map(|(i, j)| pt(xs[i], ys[j], zx[i] + zy[j]))
            .collect();
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        Surface::Nurbs(std::sync::Arc::new(
            NurbsSurface::new(knots.clone(), knots, control, vec![1.0; 9]).unwrap(),
        ))
    }
}

/// A partner's shape, placed by [`Shape::touching`].
#[derive(Clone, Copy, Debug)]
enum Shape {
    Plane,
    Sphere(f64),
    /// Its radius, and its axis's turn about `n`.
    Cylinder(f64, f64),
    /// Its radii, and its axis's turn about `n`.
    Torus(f64, f64, f64),
}

impl Shape {
    /// The partner on the far side of the plane of unit normal `n` at `q`,
    /// touching it at `q`: a torus by a point of its outer equator.
    fn touching(self, q: Point3<f64>, n: Vec3<f64>) -> Surface<f64> {
        let tol = geom_core::Tol::witness();
        let u = n.cross(Vec3::unit_x());
        let u = u * (1.0 / u.norm());
        let turned = |t: f64| u * t.cos() + n.cross(u) * t.sin();
        match self {
            Shape::Plane => Surface::Plane {
                frame: geom::Frame::new(q, n, u),
            },
            Shape::Sphere(r) => Surface::Sphere {
                frame: geom::Frame::new(q + n * r, n, u),
                radius: geom::Radius::fixture(r, tol),
            },
            Shape::Cylinder(r, t) => Surface::Cylinder {
                frame: geom::Frame::new(q + n * r, turned(t), n),
                radius: geom::Radius::fixture(r, tol),
            },
            Shape::Torus(major, minor, t) => Surface::Torus {
                frame: geom::Frame::new(q + n * (major + minor), turned(t), n),
                ring: geom::RingTorus::fixture(major, minor, tol),
            },
        }
    }
}

/// One pose: the wall, the point `p` of its rectangle nearest the
/// partner, how the height over the wall falls inward from it
/// ([`Dome::direction`]), and the partner.
#[derive(Clone, Copy, Debug)]
struct Approach {
    wall: Dome,
    at: (f64, f64),
    inward: (f64, f64),
    partner: Shape,
}

impl Approach {
    /// The classification with the partner `gap` off the wall.
    fn read(self, gap: f64) -> Result<Components<f64>, SectionError> {
        let n = self.wall.direction(self.at, self.inward);
        let q = self.wall.at(self.at.0, self.at.1) + n * gap;
        let (wall, partner) = (self.wall.surface(), self.partner.touching(q, n));
        match pair_section(&partner, &wall, None, Some(SsiLane::marched()), band())? {
            SectionRead::Built(s) => Ok(s.components().clone()),
            SectionRead::Elsewhere(route) => panic!("the value builds the pair: {route:?}"),
        }
    }
}

fn empty(got: &Result<Components<f64>, SectionError>) -> bool {
    matches!(got, Ok(Components::Counted(c)) if c.is_empty())
}

fn escalated(got: &Result<Components<f64>, SectionError>) -> bool {
    matches!(got, Err(SectionError::Escalated(_)))
}

/// **A side or corner within the band of the partner escalates, and one
/// past it is apart.** The flat wall by its corner and by a point inside
/// its side, the dome by a point inside its side approached obliquely, and
/// the dome cut along a smooth line a little beside its top, whose
/// nearest approach is that line while its neighbour across it holds the
/// top: each against a plane, a small and a large sphere, half the
/// escalation off and 1.05 of it off. Red against the
/// sides not asked (every pose half the escalation off reads
/// `Ok(Counted([]))`).
#[test]
fn a_side_or_corner_approach_within_the_band_escalates() {
    let b = band();
    // The cut stands so far beside the top that the wall falls a quarter
    // of the escalation from the top to it.
    let cut = 0.5 - (0.25 * b.escalate()).sqrt();
    let slope = -2.0 * (0.5 - cut);
    let poses = [
        ("the flat wall's corner", FLAT, (0.0, 0.0), (-0.6, -0.6)),
        ("the flat wall's side", FLAT, (0.5, 0.0), (0.0, -0.6)),
        ("the dome's oblique side", DOME, (0.5, 0.0), (0.0, -4.0)),
        ("the dome's corner", DOME, (0.0, 1.0), (-1.5, 1.5)),
        (
            "the dome cut beside its top",
            Dome {
                x: (0.0, cut),
                ..DOME
            },
            (cut, 0.5),
            (-slope, 0.0),
        ),
    ];
    let partners = [Shape::Plane, Shape::Sphere(0.5), Shape::Sphere(99.0)];
    for (what, wall, at, inward) in poses {
        for partner in partners {
            let pose = Approach {
                wall,
                at,
                inward,
                partner,
            };
            let got = pose.read(0.5 * b.escalate());
            assert!(
                escalated(&got),
                "{what}, half the escalation off {partner:?}, reads {got:?}"
            );
            let got = pose.read(1.05 * b.escalate());
            assert!(
                empty(&got),
                "{what}, 1.05 of the escalation off {partner:?}, reads {got:?}"
            );
        }
    }
}

/// A drawn pose: a flat, shallow or bent wall, the point inside a side or
/// a corner, and a partner. The height falls at 0.1 or more inward: past a
/// slower fall the sweep spends its cell budget on some cylinders, seconds
/// a pose, whatever the gap.
fn drawn(rng: &mut fuzz::Rng) -> Approach {
    let bend = |rng: &mut fuzz::Rng| match rng.below(3) {
        0 => 0.0,
        _ => rng.log_uniform(0.01, 2.0),
    };
    let wall = Dome {
        a: bend(rng),
        b: bend(rng),
        top: (rng.range(-0.5, 1.5), rng.range(-0.5, 1.5)),
        ..DOME
    };
    // An end of `[0, 1]`, with the height falling inward from it.
    let end = |rng: &mut fuzz::Rng| {
        let s = rng.log_uniform(0.1, 3.0);
        if rng.below(2) == 0 {
            (0.0, -s)
        } else {
            (1.0, s)
        }
    };
    let ((x, ix), (y, iy)) = match rng.below(3) {
        0 => (end(rng), (rng.range(0.05, 0.95), 0.0)),
        1 => ((rng.range(0.05, 0.95), 0.0), end(rng)),
        _ => (end(rng), end(rng)),
    };
    let r = rng.log_uniform(0.05, 50.0);
    let turn = rng.range(0.0, core::f64::consts::PI);
    let partner = match rng.below(4) {
        0 => Shape::Plane,
        1 => Shape::Sphere(r),
        2 => Shape::Cylinder(r, turn),
        _ => Shape::Torus(r, r * rng.range(0.1, 0.8), turn),
    };
    Approach {
        wall,
        at: (x, y),
        inward: (ix, iy),
        partner,
    }
}

/// Whether the reading stopped on the shared recursion's cell budget
/// ([`crate::ssi::SsiError::CellBudget`]).
fn budget_spent(got: &Result<Components<f64>, SectionError>) -> bool {
    let spent = super::super::whole_reading_refused(crate::ssi::SsiError::CellBudget {
        budget: crate::ssi::exhaust::SSI_MAX_CELLS(),
    });
    matches!(got, Err(e) if format!("{e:?}") == format!("{spent:?}"))
}

/// **An approach at a side or corner within the band escalates**, over
/// drawn walls, partners and gaps, and none past the band is held in it.
/// Two other answers are taken within the band: a region at the side or
/// corner ([`Components::Reaching`]), where the pass reads the approach
/// decided Zero as a contact, and the cell budget spent, which some drawn
/// tori and cylinders do whatever the gap. Red against the sides not
/// asked, where the answer is the certified empty.
#[test]
fn no_drawn_side_approach_within_the_band_is_the_certified_empty() {
    let b = band();
    let mut rng = fuzz::start("spline-side-approach");
    for _ in 0..fuzz::scaled(12) {
        let pose = drawn(&mut rng);
        let within = rng.range(0.0, 0.98) * b.escalate();
        let got = pose.read(within);
        assert!(
            escalated(&got) || matches!(got, Ok(Components::Reaching(_))) || budget_spent(&got),
            "{pose:?}, {within:e} off, reads {got:?}; {}",
            fuzz::replay()
        );
        let past = rng.log_uniform(1.02, 100.0) * b.escalate();
        let got = pose.read(past);
        assert!(
            empty(&got) || budget_spent(&got),
            "{pose:?}, {past:e} off, reads {got:?}; {}",
            fuzz::replay()
        );
    }
}

/// **The certified empty rests on logged decisions, and the cut of a side
/// leaves none.** The dome's side approached obliquely: past the band,
/// every logged reading of the sides is decided off zero and nothing
/// escalates, though the sides are cut where a wide stretch reads within
/// the band; within it, the log holds the one escalation the answer is.
#[test]
fn the_sides_are_decided_on_the_log_and_cut_off_it() {
    let b = band();
    let pose = Approach {
        wall: DOME,
        at: (0.5, 0.0),
        inward: (0.0, -4.0),
        partner: Shape::Sphere(0.5),
    };
    let sides = |gap: f64| {
        let n = DOME.direction(pose.at, pose.inward);
        let q = DOME.at(pose.at.0, pose.at.1) + n * gap;
        let form = crate::ssi::residual::ImplicitForm::of(&pose.partner.touching(q, n)).unwrap();
        let Surface::Nurbs(net) = DOME.surface() else {
            unreachable!("the dome is a spline")
        };
        let boxes = crate::ssi::enclose::NurbsBoxes::new(&net);
        let (got, log) =
            geom_core::k_stats::detached(|| super::sides::past_the_band(&boxes, &form, b));
        let log = log.recorded();
        (got, log.verdicts.len(), log.escalations.len())
    };
    let (got, verdicts, escalations) = sides(1.05 * b.escalate());
    assert!(got.is_ok(), "past the band: {got:?}");
    assert!(verdicts > 4, "the sides are cut: {verdicts} decisions");
    assert_eq!(escalations, 0, "the cut leaves nothing on the log");
    let (got, verdicts, escalations) = sides(0.5 * b.escalate());
    assert!(
        matches!(got, Err(SectionError::Escalated(_))),
        "within the band: {got:?}"
    );
    assert_eq!((verdicts, escalations), (0, 1), "the answer's own reading");
}
