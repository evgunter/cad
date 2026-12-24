//! **A conic edge lying in a plane face's plane and running inside it.**
//!
//! The sweep gives such an edge endpoint treatment only and leaves its
//! interior to the neighbour faces, as it does a coplanar line. These
//! rows hold the op-level consequence on operands whose conic edge lies
//! in a box's face plane:
//!
//! - a cylinder whose cap is coplanar with the box's top, the box's
//!   boundary crossing the rim (the cap beside the rim is a coplanar
//!   neighbour, one plane with the box top by margin, which the boolean
//!   glues undeclared: every op answers its closed form);
//! - a donut revolved with its seam parallels at the equators, the box
//!   top in the equator plane holding an arc of the outer equator (the
//!   neighbours are the two torus faces; the box's face `z = 2.2`,
//!   parallel to the axis past the inner equator, cuts a general spiric
//!   quartic, which the section value marches: every op answers its
//!   closed form, and `point_in_solid` on the result answers at its witnesses,
//!   whose torus faces a marched edge bounds);
//! - a tube authored with a vertex at `ρ = 1`, `y = 0` on its outer
//!   side, which the revolve does not keep: its outer wall is one face.
//!   The box top in that plane cuts an arc of the wall (every op
//!   answers its closed form, and `point_in_solid` on the result its
//!   witnesses), or both walls whole,
//!   each section circle crossing its wall's one seam once (every op
//!   answers its closed form);
//! - a die pip whose ball is poled along `y`, so its seam meridian and
//!   both poles lie in the cube's top face: both section loops' regions
//!   are the ball's hemispheres, every witness of which lies on the top
//!   face, and the join reads their sides at the seam (`boolean::join`'s
//!   `seam_germ_side`), so every op answers its closed form. That shows
//!   the role read no longer blocks, not the seam read's sign: the pip
//!   builds right with the read's tangent flipped too.
//!
//! Each op must refuse typed or answer its closed-form volume with
//! `point_in_solid` agreeing on its set membership at witness points
//! (read from each operand's closed form), or refusing typed there; which of the two each op does is pinned
//! too.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use sweep::ExtrudeSide;

use crate::common::germ_pair::cyl;
use crate::revolve_common::{axis_y, validated};

use geom_core::{Band, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop, test_support::bulge_loop};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::{AtRestBody, Body, SolidContainment};

fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(x.0, y.0),
        Point2::new(x.1, y.0),
        Point2::new(x.1, y.1),
        Point2::new(x.0, y.1),
    ]);
    let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0));
    let vp = profile::Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .expect("the box profile validates");
    sweep::extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth: z.1 - z.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the box extrudes")
    .body
    .into_body()
}

fn revolved(lp: ProfileLoop<f64>) -> Body<f64> {
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .expect("the profile revolves")
    .body
    .into_body()
}

/// The donut `R = 2`, `r = 1/2` about `y`, its meridian authored as two
/// half circles joined at `ρ = 1.5` and `ρ = 2.5`, so its seam
/// parallels are the two equators in the plane `y = 0`.
fn equator_donut() -> Body<f64> {
    revolved(bulge_loop(vec![
        (Point2::new(2.5, 0.0), 1.0),
        (Point2::new(1.5, 0.0), 1.0),
    ]))
}

/// The tube `0.5 ≤ ρ ≤ 1`, `y ∈ [−1, 1]` about `y`, authored with a
/// vertex at `(1, 0)` on its outer side; its outer wall is one face.
fn strutted_tube() -> Body<f64> {
    revolved(ProfileLoop::polygon([
        Point2::new(0.5, -1.0),
        Point2::new(1.0, -1.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(0.5, 1.0),
    ]))
}

/// A radius-0.3 ball poled along `y`, centred at `(0.5, 0.5, 1)`: its
/// seam meridian lies in the plane `z = 1`.
fn y_poled_pip() -> Body<f64> {
    let ball = revolved(bulge_loop(vec![
        (Point2::new(0.0, -0.3), 1.0),
        (Point2::new(0.0, 0.3), 0.0),
    ]));
    topo::transform_rigid(
        &ball,
        &geom_core::RigidMotion::translation(Vec3::new(0.5, 0.5, 1.0)).unwrap(),
    )
    .expect("the ball moves to its pip")
}

/// `∫ √(1 − s²) ds` over `[−c, c]`.
fn disc_band(c: f64) -> f64 {
    c * (1.0 - c * c).sqrt() + c.asin()
}

/// The donut's material below `y = 0` over an `xz` window: the tube's
/// half height `√(r² − (ρ − R)²)` integrated by the midpoint rule.
fn donut_under_window(x: (f64, f64), z: (f64, f64), n: usize) -> f64 {
    let (dx, dz) = ((x.1 - x.0) / n as f64, (z.1 - z.0) / n as f64);
    let mut sum = 0.0;
    for i in 0..n {
        for j in 0..n {
            let (px, pz) = (x.0 + (i as f64 + 0.5) * dx, z.0 + (j as f64 + 0.5) * dz);
            let d = (px * px + pz * pz).sqrt() - 2.0;
            sum += (0.25 - d * d).max(0.0).sqrt();
        }
    }
    sum * dx * dz
}

/// Set membership in one operand, read from its closed form.
type Member = Box<dyn Fn([f64; 3]) -> bool>;

/// The open box `x × y × z`.
fn in_box(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Member {
    Box::new(move |[px, py, pz]| {
        x.0 < px && px < x.1 && y.0 < py && py < y.1 && z.0 < pz && pz < z.1
    })
}

/// The open solid of revolution about `y` whose meridian, in
/// `(ρ, y)` with `ρ = √(x² + z²)`, satisfies `meridian`.
fn about_y(meridian: impl Fn(f64, f64) -> bool + 'static) -> Member {
    Box::new(move |[x, y, z]| meridian(x.hypot(z), y))
}

struct Fixture {
    name: &'static str,
    a: AtRestBody<f64>,
    b: AtRestBody<f64>,
    vol_a: f64,
    vol_b: f64,
    overlap: f64,
    /// The volume row's absolute tolerance: the quadrature's where the
    /// overlap is integrated numerically.
    abs: f64,
    in_a: Member,
    in_b: Member,
    /// Witness points, each clear of both operands' boundaries; their
    /// membership is read from `in_a` and `in_b`.
    witnesses: Vec<[f64; 3]>,
}

const DONUT_WINDOW: ((f64, f64), (f64, f64)) = ((-0.4, 0.4), (2.2, 3.0));

fn fixtures() -> Vec<Fixture> {
    let fin = |what: &str, body: Body<f64>| finished(what, body, Tol::witness());
    vec![
        Fixture {
            name: "cylinder cap in the box top",
            a: fin("the cylinder", cyl(1.0, 0.5)),
            b: fin("the box", boxed((0.0, 2.0), (-0.5, 0.5), (-1.0, 0.5))),
            vol_a: PI,
            vol_b: 3.0,
            overlap: disc_band(0.5),
            abs: 1e-9,
            in_a: Box::new(|[x, y, z]: [f64; 3]| x.hypot(y) < 1.0 && z.abs() < 0.5),
            in_b: in_box((0.0, 2.0), (-0.5, 0.5), (-1.0, 0.5)),
            witnesses: vec![
                [0.5, 0.0, 0.0],
                [-0.5, 0.0, 0.0],
                [1.5, 0.0, 0.0],
                [0.5, 0.8, 0.0],
                [0.5, 0.0, 0.7],
            ],
        },
        Fixture {
            name: "outer equator arc in the box top",
            a: fin("the equator donut", equator_donut()),
            b: fin(
                "the box",
                boxed(DONUT_WINDOW.0, (-1.0, 0.0), DONUT_WINDOW.1),
            ),
            vol_a: PI * PI,
            vol_b: 0.64,
            overlap: donut_under_window(DONUT_WINDOW.0, DONUT_WINDOW.1, 1000),
            abs: 1e-4,
            in_a: about_y(|rho, y| (rho - 2.0).powi(2) + y * y < 0.25),
            in_b: in_box(DONUT_WINDOW.0, (-1.0, 0.0), DONUT_WINDOW.1),
            witnesses: vec![
                [0.0, -0.2, 2.4],
                [0.0, -0.2, 2.25],
                [0.0, 0.2, 2.4],
                [0.0, -0.2, 2.5],
                [0.0, 0.2, 2.5],
                [0.0, -0.8, 2.5],
                [0.0, -0.2, 3.2],
            ],
        },
        Fixture {
            name: "tube strut arc in the box top",
            a: fin("the strutted tube", strutted_tube()),
            b: fin("the box", boxed((-0.3, 0.3), (-2.0, 0.0), (0.8, 1.3))),
            vol_a: 1.5 * PI,
            vol_b: 0.6,
            overlap: disc_band(0.3) - 0.48,
            abs: 1e-9,
            in_a: about_y(|rho, y| 0.5 < rho && rho < 1.0 && y.abs() < 1.0),
            in_b: in_box((-0.3, 0.3), (-2.0, 0.0), (0.8, 1.3)),
            witnesses: vec![
                [0.0, -0.5, 0.9],
                [0.0, 0.5, 0.9],
                [0.0, -0.5, 1.2],
                [0.0, 0.5, 1.2],
            ],
        },
        Fixture {
            name: "the box top across both tube walls",
            a: fin("the strutted tube", strutted_tube()),
            b: fin("the box", boxed((-1.5, 1.5), (-2.0, 0.0), (-1.5, 1.5))),
            vol_a: 1.5 * PI,
            vol_b: 18.0,
            overlap: 0.75 * PI,
            abs: 1e-9,
            in_a: about_y(|rho, y| 0.5 < rho && rho < 1.0 && y.abs() < 1.0),
            in_b: in_box((-1.5, 1.5), (-2.0, 0.0), (-1.5, 1.5)),
            witnesses: vec![
                [0.0, -0.5, 0.75],
                [0.0, 0.5, 0.75],
                [0.0, -0.5, 0.0],
                [0.0, 0.5, 0.0],
            ],
        },
        Fixture {
            name: "y-poled pip on the cube's top face",
            a: fin("the cube", sweep::test_support::cube(1.0, Tol::witness())),
            b: fin("the y-poled pip", y_poled_pip()),
            vol_a: 1.0,
            vol_b: 4.0 / 3.0 * PI * 0.027,
            overlap: 2.0 / 3.0 * PI * 0.027,
            abs: 1e-9,
            in_a: in_box((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)),
            in_b: Box::new(|[x, y, z]: [f64; 3]| {
                (x - 0.5).powi(2) + (y - 0.5).powi(2) + (z - 1.0).powi(2) < 0.09
            }),
            witnesses: vec![
                [0.5, 0.5, 0.9],
                [0.5, 0.5, 0.5],
                [0.5, 0.5, 1.1],
                [0.5, 0.5, 1.5],
            ],
        },
    ]
}

/// **A torus and a plane that share a vertex alone, where the torus turns from
/// a parallel onto a spiric, are embedded**: every torus and plane face of the
/// equator donut joined with its box, and of the donut less it, that share no
/// edge, each pair asked as the at-rest gate asks a solid
/// (`clearance::embedded`, depth 40, 65,536 pairs). The box's side planes cut
/// the lower tube face in spirics that leave the outer equator square to it, at
/// two vertices it shares alone with a plane face. Red, `Uncertified` at one of
/// the two on the departure arm, where that corner has no reading there.
#[test]
fn a_torus_and_a_plane_at_a_spirics_end_on_the_equator_are_embedded() {
    use geom::SurfaceKind;
    let tol = Tol::witness();
    let fx = &fixtures()[1];
    let band = Band::linear(tol).expect("the run's band");
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    for (op, built) in [
        ("A ∪ B", topo::union(&fx.a, &fx.b, tol)),
        ("A ∖ B", topo::subtract(&fx.a, &fx.b, tol)),
    ] {
        let built = built.expect("the op builds");
        let at = &built.body().expect("a body").body;
        let of = |kind| {
            let faces = at.faces().map(|(f, _)| f);
            faces.filter(move |&f| topo::query::face_surface_kind(at, f) == Some(kind))
        };
        let pairs: Vec<_> = of(SurfaceKind::Torus)
            .flat_map(|t| of(SurfaceKind::Plane).map(move |p| (t, p)))
            .filter(|&(t, p)| topo::query::edges_between(at, t, p).is_none_or(|e| e.is_empty()))
            .collect();
        assert!(!pairs.is_empty(), "{op}: a pair with no shared edge");
        for (t, p) in pairs {
            let verdict =
                topo::clearance::embedded(&at.geometric(), vec![t, p], band, budgets).verdict;
            assert!(
                matches!(verdict, topo::clearance::Embedding::Embedded),
                "{op}, {t:?} and {p:?}: {verdict:?}"
            );
        }
    }
}

/// One op: its name, its answer, its closed-form volume, and its set
/// membership as a function of membership in A and in B.
type Row = (
    &'static str,
    Result<topo::BooleanResult<f64>, topo::BooleanError>,
    f64,
    fn(bool, bool) -> bool,
);

#[test]
fn every_op_refuses_or_answers_its_closed_form() {
    let band = Band::linear(Tol::witness()).unwrap();
    let tol = Tol::witness();
    let mut failures = Vec::new();
    let mut outcomes = Vec::new();
    for fx in fixtures() {
        let (a, b, ov) = (&fx.a, &fx.b, fx.overlap);
        let rows: [Row; 3] = [
            (
                "A ∪ B",
                topo::union(a, b, tol),
                fx.vol_a + fx.vol_b - ov,
                |a, b| a || b,
            ),
            ("A ∩ B", topo::intersect(a, b, tol), ov, |a, b| a && b),
            (
                "A ∖ B",
                topo::subtract(a, b, tol),
                fx.vol_a - ov,
                |a, b| a && !b,
            ),
        ];
        for (op, r, want, member) in rows {
            let what = format!("{}: {op}", fx.name);
            let r = match r {
                Ok(r) => r,
                Err(e) => {
                    outcomes.push(format!("{what}: {:?}", e.kind()));
                    continue;
                }
            };
            outcomes.push(format!("{what}: builds"));
            let Some(body) = r.body() else {
                failures.push(format!("{what}: came back empty"));
                continue;
            };
            let body = &body.body;
            if let Err(e) = topo::validate_geometric(body, tol) {
                failures.push(format!("{what}: invalid body {e:?}"));
            }
            let got = topo::test_support::pinned_volume("the volume integrates", body, tol).volume;
            if (got - want).abs() > fx.abs {
                failures.push(format!(
                    "{what}: volume {got} against the closed form {want}"
                ));
            }
            let mut partial = false;
            for &[x, y, z] in &fx.witnesses {
                let expect = if member((fx.in_a)([x, y, z]), (fx.in_b)([x, y, z])) {
                    SolidContainment::In
                } else {
                    SolidContainment::Out
                };
                let q = Point3::new(x, y, z);
                match topo::point_in_solid(body, q, band, tol) {
                    Ok(c) if c == expect => {}
                    // A torus face bounded by a marched (spline) edge,
                    // where the ray lane cannot read it: refused typed.
                    Err(topo::PointInSolidError::PartialTorusFace { .. }) => partial = true,
                    got => failures.push(format!("{what}: point_in_solid{q:?} = {got:?}")),
                }
            }
            if partial {
                outcomes.push(format!(
                    "{what}: point_in_solid refuses a partial torus face"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(
        outcomes, OUTCOMES,
        "which ops build and where the rest stop"
    );
}

/// What each op of [`every_op_refuses_or_answers_its_closed_form`] does:
/// builds to its closed form, or refuses at the door named (module
/// docs). Pinned per op, so a change that moves one is a red row rather
/// than a refusal the row above would also accept.
const OUTCOMES: [&str; 15] = [
    "cylinder cap in the box top: A ∪ B: builds",
    "cylinder cap in the box top: A ∩ B: builds",
    "cylinder cap in the box top: A ∖ B: builds",
    "outer equator arc in the box top: A ∪ B: builds",
    "outer equator arc in the box top: A ∩ B: builds",
    "outer equator arc in the box top: A ∖ B: builds",
    "tube strut arc in the box top: A ∪ B: builds",
    "tube strut arc in the box top: A ∩ B: builds",
    "tube strut arc in the box top: A ∖ B: builds",
    "the box top across both tube walls: A ∪ B: builds",
    "the box top across both tube walls: A ∩ B: builds",
    "the box top across both tube walls: A ∖ B: builds",
    "y-poled pip on the cube's top face: A ∪ B: builds",
    "y-poled pip on the cube's top face: A ∩ B: builds",
    "y-poled pip on the cube's top face: A ∖ B: builds",
];

/// The closed forms the row above holds an answer to, checked against
/// the operands' own volumes and their own `point_in_solid` at every
/// witness, so an answer is not measured against a wrong constant or a
/// wrong membership while every op refuses; each witness against its
/// membership a step `1e-3` away along each axis, so it is clear of
/// both boundaries; and the quadrature against itself at twice the
/// resolution, inside the row's tolerance.
#[test]
fn the_closed_forms_hold_on_the_operands() {
    let band = Band::linear(Tol::witness()).unwrap();
    let tol = Tol::witness();
    for fx in fixtures() {
        for (which, body, want, member) in [
            ("A", &fx.a, fx.vol_a, &fx.in_a),
            ("B", &fx.b, fx.vol_b, &fx.in_b),
        ] {
            let got = topo::test_support::pinned_volume("the volume integrates", body, tol).volume;
            assert!(
                (got - want).abs() < 1e-9 * want.max(1.0),
                "{}: {which} volume {got} against {want}",
                fx.name
            );
            for &w in &fx.witnesses {
                let inside = member(w);
                let want = if inside {
                    SolidContainment::In
                } else {
                    SolidContainment::Out
                };
                let got = topo::point_in_solid(body, Point3::new(w[0], w[1], w[2]), band, tol);
                assert_eq!(got, Ok(want), "{}: {which} at {w:?}", fx.name);
                for axis in 0..3 {
                    for step in [-1e-3, 1e-3] {
                        let mut near = w;
                        near[axis] += step;
                        assert_eq!(
                            member(near),
                            inside,
                            "{}: the witness {w:?} is clear of {which}'s boundary",
                            fx.name
                        );
                    }
                }
            }
        }
        assert!(
            fx.overlap > 0.0 && fx.overlap < fx.vol_a.min(fx.vol_b),
            "{}: the overlap {} lies strictly inside both",
            fx.name,
            fx.overlap
        );
    }
    let coarse = donut_under_window(DONUT_WINDOW.0, DONUT_WINDOW.1, 1000);
    let fine = donut_under_window(DONUT_WINDOW.0, DONUT_WINDOW.1, 2000);
    assert!(
        (coarse - fine).abs() < 1e-5,
        "the quadrature has converged: {coarse} against {fine}"
    );
}
