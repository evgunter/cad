//! **A one-segment closed loop through the solid builders** (D1: a full
//! turn is one segment at one vertex, so a closed carrier is one edge).
//!
//! Every fixture is a raw table — a one-segment circle written through
//! the fixture door — and every body is checked at all three tiers and
//! against its closed-form volume:
//!
//! - **extrude**: one vertex per cap, one self-loop rim per cap, one
//!   periodic wall, one strut with both halves in that wall, described
//!   as the wall's wrap edge; outer and hole, both directions, `f64`
//!   and `Interval`;
//! - **revolve**: one torus wall whose strut wraps its tube angle `v`,
//!   and on a full turn one face closed both ways; holes, outers and
//!   annuli, every vertex phase and winding, `f64` and `Interval`; a
//!   circle reaching the axis keeps its own axis refusal;
//! - **loft**: one spline wall whose strut wraps its `u`, its tier-3
//!   verdict and its volume held to the two-arc wall's;
//! - **tier 3 both ways**: an edge whose halves bound one face is that
//!   face's wrap edge, and one without the flag is refused;
//! - **a boolean** on an extruded periodic wall with a wrap strut, and
//!   **a split** through its strut's vertices and along it, held
//!   against the two-arc form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use topo::construction::Construct;

use geom_brep::EdgeDescription;
use geom_core::test_support::RawEnds as _;
use geom_core::{Arc2, Interval, Point2, Real, Tol};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane, ValidatedProfile};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{Body, EdgeKey, validate, validate_closed, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

/// A one-segment circle about `(cx, cy)` of radius `r`, its vertex at
/// carrier angle 0, turning `sweep` (±2π).
fn circle<T: Real>(cx: f64, cy: f64, r: f64, sweep: f64) -> ProfileLoop<T> {
    circle_at(cx, cy, r, 0.0, sweep)
}

/// [`circle`] with its vertex at carrier angle `phase`.
fn circle_at<T: Real>(cx: f64, cy: f64, r: f64, phase: f64, sweep: f64) -> ProfileLoop<T> {
    let f = T::from_f64;
    RawLoop::new([(
        Point2::new(f(cx + r * phase.cos()), f(cy + r * phase.sin())),
        Segment::Arc(Arc2 {
            centre: Point2::new(f(cx), f(cy)),
            radius: f(r),
            sweep: f(sweep),
        }),
    )])
}

fn rect<T: Real>(x0: f64, y0: f64, x1: f64, y1: f64) -> ProfileLoop<T> {
    let p = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    RawLoop::polygon([p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)])
}

fn validated<T: geom_core::Decide>(loops: Vec<ProfileLoop<T>>) -> ValidatedProfile<T> {
    Profile::new(SketchPlane::<T>::xy(), loops)
        .validate(tol())
        .unwrap_or_else(|e| panic!("the fixture validates: {e}"))
}

/// All three tiers, by name.
fn tiers<T: geom_core::Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(
    body: &Body<T>,
    what: &str,
) {
    assert_eq!(validate(body), Ok(()), "{what}: tier 1");
    assert_eq!(validate_closed(body), Ok(()), "{what}: tier 2");
    assert_eq!(validate_geometric(body, tol()), Ok(()), "{what}: tier 3");
}

/// A body's volume and its certified half-width: a curved-cut face
/// contributes a quadrature enclosure converged to an ε-scaled target,
/// so the closed form is only certified within `volume ± pad`.
fn volume(body: &topo::AtRestBody<f64>) -> (f64, f64) {
    let m =
        topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol())).unwrap();
    (m.enclosure.volume, m.enclosure.volume_pad)
}

fn close((got, pad): (f64, f64), want: f64, what: &str) {
    assert!(
        (got - want).abs() <= pad + 1e-9 * want.abs().max(1.0),
        "{what}: volume {got} ± {pad}, closed form {want}"
    );
}

/// `(V, E, F)` of a body.
fn census<T: Real>(body: &Body<T>) -> (usize, usize, usize) {
    (
        body.vertices().count(),
        body.edges().count(),
        body.faces().count(),
    )
}

/// Whether `edge` is described as its chart's wrap edge.
fn is_wrap<T: Real>(body: &Body<T>, edge: EdgeKey) -> bool {
    let e = body.get_edge(edge).unwrap();
    let c = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
    matches!(c.description(), EdgeDescription::Chart(ch) if ch.wrap)
}

fn extruded(loops: Vec<ProfileLoop<f64>>, depth: f64, side: ExtrudeSide) -> sweep::Extruded<f64> {
    extrude(&validated(loops), Extrusion::straight(depth, side), tol()).unwrap_or_else(|e| {
        panic!(
            "the extrusion builds: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    })
}

/// A one-segment circle extruded either way: two vertices, three edges
/// (two self-loop rims and the strut), three faces; the strut's two
/// halves both bound the wall, which is its seam; πr²h.
#[test]
fn an_extruded_one_segment_circle_is_one_wall_with_a_seam_strut() {
    for side in [ExtrudeSide::Along, ExtrudeSide::Against] {
        for sweep in [TAU, -TAU] {
            let what = format!("{side:?}, sweep {sweep}");
            let t = extruded(vec![circle(0.5, -0.25, 1.5, sweep)], 2.0, side);
            tiers(&t.body, &what);
            assert_eq!(census(&t.body), (2, 3, 3), "{what}");
            assert_eq!(t.walls.len(), 1);
            let [wall] = &t.walls[0][..] else {
                panic!("{what}: one wall, got {:?}", t.walls[0]);
            };
            assert_eq!(wall.segments, vec![0], "{what}");
            assert!(
                is_wrap(&t.body, wall.strut),
                "{what}: the strut is the wall's seam"
            );
            for rim in [&wall.top_rim, &wall.bottom_rim] {
                let (a, b) = t.body.edge_vertices(*rim).unwrap();
                assert_eq!(a, b, "{what}: a rim is a self-loop");
            }
            close(volume(&t.body), PI * 1.5 * 1.5 * 2.0, &what);
        }
    }
}

/// One-segment circles as holes, and as the outer around a polygonal
/// hole: an annulus of two circles, a square with a circular hole, a
/// circle with a square hole.
#[test]
fn one_segment_circles_extrude_as_holes_and_around_them() {
    let h = 1.25;
    type Case = (
        &'static str,
        Vec<ProfileLoop<f64>>,
        f64,
        (usize, usize, usize),
    );
    let cases: Vec<Case> = vec![
        (
            "annulus",
            vec![circle(0.0, 0.0, 2.0, TAU), circle(0.0, 0.0, 1.0, -TAU)],
            PI * (4.0 - 1.0) * h,
            (4, 6, 4),
        ),
        (
            "square with a round hole",
            vec![rect(-2.0, -2.0, 2.0, 2.0), circle(0.25, 0.0, 1.0, TAU)],
            (16.0 - PI) * h,
            (10, 15, 7),
        ),
        (
            "round plate with a square hole",
            vec![circle(0.0, 0.0, 2.0, TAU), rect(-0.5, -0.5, 0.5, 0.5)],
            (4.0 * PI - 1.0) * h,
            (10, 15, 7),
        ),
        (
            "two round holes",
            vec![
                rect(-3.0, -2.0, 3.0, 2.0),
                circle(-1.5, 0.0, 1.0, TAU),
                circle(1.5, 0.0, 0.5, -TAU),
            ],
            (24.0 - PI * 1.25) * h,
            (12, 18, 8),
        ),
    ];
    for side in [ExtrudeSide::Along, ExtrudeSide::Against] {
        for (what, loops, want, counts) in &cases {
            let what = format!("{what}, {side:?}");
            let t = extruded(loops.clone(), h, side);
            tiers(&t.body, &what);
            assert_eq!(census(&t.body), *counts, "{what}");
            close(volume(&t.body), *want, &what);
            for (l, walls) in t.walls.iter().enumerate() {
                if walls.iter().map(|w| w.segments.len()).sum::<usize>() == 1 {
                    assert!(is_wrap(&t.body, walls[0].strut), "{what}: loop {l}'s strut");
                }
            }
        }
    }
}

/// **The same extrusions at `Interval`**, over vertex phase × winding
/// × extrude side × outer or hole: all three tiers, the census, the
/// strut described as the wall's seam, and a volume enclosure that
/// holds the closed form.
#[test]
fn one_segment_circles_extrude_at_interval() {
    let (r, h) = (1.0, 1.5);
    for phase in [0.0, 1.0] {
        for sweep in [TAU, -TAU] {
            for side in [ExtrudeSide::Along, ExtrudeSide::Against] {
                for hole in [false, true] {
                    let what = format!("phase {phase}, sweep {sweep}, {side:?}, hole {hole}");
                    let circle = circle_at::<Interval>(0.25, 0.0, r, phase, sweep);
                    let (loops, want, counts) = if hole {
                        (
                            vec![rect(-2.0, -2.0, 2.0, 2.0), circle],
                            (16.0 - PI * r * r) * h,
                            (10, 15, 7),
                        )
                    } else {
                        (vec![circle], PI * r * r * h, (2, 3, 3))
                    };
                    let t = extrude(
                        &validated(loops),
                        Extrusion::straight(Interval::from_f64(h), side),
                        tol(),
                    )
                    .unwrap_or_else(|e| {
                        panic!(
                            "{what}: the extrusion builds at Interval: {e_at}",
                            e_at = e.render(geom_brep::recourse::Reading::Build)
                        )
                    });
                    tiers(&t.body, &what);
                    assert_eq!(census(&t.body), counts, "{what}");
                    let walls = t.walls.last().unwrap();
                    assert_eq!(walls.len(), 1, "{what}: the circle's one wall");
                    assert!(
                        is_wrap(&t.body, walls[0].strut),
                        "{what}: the strut is the wall's seam"
                    );
                    let v = topo::mass_properties(
                        &topo::test_support::finished(
                            "the measured body",
                            topo::Body::clone(&t.body),
                            tol(),
                        ),
                        tol(),
                        topo::test_support::pinned_resolution(tol()),
                    )
                    .expect("the measured body")
                    .met()
                    .expect("the measured body")
                    .volume_bracket();
                    assert!(
                        v.lo() <= want && want <= v.hi(),
                        "{what}: volume {v:?} does not hold the closed form {want}"
                    );
                }
            }
        }
    }
}

/// **A boolean on an extruded periodic wall with a seam strut** — no
/// evidence that one had ever run before this row. The cylinder is
/// r = 1 about the z axis from z = 0 to 2, its seam strut on the
/// meridian x = 1. Every operand pair is plane × cylinder.
///
/// Every cut builds, at all three tiers and its closed form:
///
/// - ALONG the wall: the half x ≥ 0 cut away (the seam inside the
///   tool), the half y ≥ 0 cut away (the tool's face through the seam),
///   and a bar united through the wall around the seam;
/// - ACROSS it: a slab kept and cut away, each cap-parallel plane
///   meeting the wall in a circle that crosses the one seam once, a
///   section loop with one site (every op in both orders:
///   `a_plane_across_a_one_face_wall.rs`).
#[test]
fn a_boolean_on_an_extruded_seam_wall_builds_along_and_across_it() {
    use sweep::test_support::brick;
    use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};

    let cyl = extruded(vec![circle(0.0, 0.0, 1.0, TAU)], 2.0, ExtrudeSide::Along).body;
    // ∫_{-1/2}^{1/2} √(1 − y²) dy: the disc's share of a bar of width 1
    // reaching past x = 1 from x = 0.
    let bar_in_disc = 0.75f64.sqrt() * 0.5 + (0.5f64).asin();
    let cases: Vec<(&str, BooleanOp, Body<f64>, f64)> = vec![
        (
            "x ≥ 0 cut away",
            BooleanOp::Subtract,
            brick((0.0, 3.0), (-3.0, 3.0), (-1.0, 3.0), tol()),
            PI,
        ),
        (
            "y ≥ 0 cut away",
            BooleanOp::Subtract,
            brick((-3.0, 3.0), (0.0, 3.0), (-1.0, 3.0), tol()),
            PI,
        ),
        (
            "a bar through the seam",
            BooleanOp::Union,
            brick((0.0, 3.0), (-0.5, 0.5), (0.5, 1.5), tol()),
            2.0 * PI + 3.0 - bar_in_disc,
        ),
        (
            "a slab kept",
            BooleanOp::Intersect,
            brick((-3.0, 3.0), (-3.0, 3.0), (0.5, 1.0), tol()),
            0.5 * PI,
        ),
        (
            "a slab cut away",
            BooleanOp::Subtract,
            brick((-3.0, 3.0), (-3.0, 3.0), (0.5, 1.0), tol()),
            1.5 * PI,
        ),
    ];
    for (what, op, tool, want) in cases {
        let out = boolean_op_with(
            op,
            &topo::test_support::finished("the seam cylinder", cyl.clone(), tol()),
            &topo::test_support::finished("the tool", tool, tol()),
            SweepStrategy::Realized,
            tol(),
        );
        let out = out.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let body = &out
            .body()
            .unwrap_or_else(|| panic!("{what}: the boolean left no body"))
            .body;
        tiers(body, what);
        close(volume(body), want, what);
    }
}

/// The sketch y axis: `r(p) = p.x`.
fn y_axis<T: Real>() -> sweep::RevolveAxis<T> {
    sweep::RevolveAxis {
        origin: Point2::new(T::zero(), T::zero()),
        dir: geom_core::Vec2::new(T::zero(), T::one()),
    }
}

/// The circle about `(cx, cy)` of radius `r` as two arcs, its vertices
/// at carrier angles `phase` and `phase + π`: the form a one-segment
/// circle is held against.
fn two_arcs_at(cx: f64, cy: f64, r: f64, phase: f64, sweep: f64) -> ProfileLoop<f64> {
    let half = Segment::Arc(Arc2 {
        centre: Point2::new(cx, cy),
        radius: r,
        sweep: sweep / 2.0,
    });
    let (c, s) = (r * phase.cos(), r * phase.sin());
    RawLoop::new([
        (Point2::new(cx + c, cy + s), half),
        (Point2::new(cx - c, cy - s), half),
    ])
}

fn revolved<T: geom_core::Decide + topo::AtRestPolicy>(
    loops: Vec<ProfileLoop<T>>,
    turn: sweep::Revolution<T>,
    what: &str,
) -> sweep::Revolved<T> {
    sweep::revolve(&validated(loops), y_axis(), turn, tol()).unwrap_or_else(|e| {
        panic!(
            "{what}: the revolve builds: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    })
}

/// The turns every revolve row sweeps: part of a turn either way, and
/// the full turn, with the angle each sweeps.
fn turns() -> [(sweep::Revolution<f64>, f64); 3] {
    [
        (sweep::Revolution::Partial(1.25), 1.25),
        (sweep::Revolution::Partial(-1.25), 1.25),
        (sweep::Revolution::Full, TAU),
    ]
}

/// Each wall's wrap edges: the edges with both halves in it,
/// described as its wrap edges (D1). Every edge with both halves in
/// one face is one.
fn wrap_edges<T: Real>(body: &Body<T>) -> Vec<(topo::FaceKey, EdgeKey)> {
    let mut out = Vec::new();
    for (edge, _) in body.edges() {
        let sides = topo::readback::edge_sides(body, edge).unwrap();
        let (a, b) = sides.faces();
        assert_eq!(
            a == b,
            is_wrap(body, edge),
            "{edge:?}: wrap flag against its faces"
        );
        if a == b {
            out.push((a, edge));
        }
    }
    out
}

/// **A revolved one-segment circle is one torus wall** (D1's wrap
/// edge, #4175). Part of a turn: two planar caps, one torus wall, three
/// edges (the two meridian circles and the strut, the wall's wrap edge
/// in `v`), two vertices. The full turn: ONE face closed on itself both
/// ways — the meridian wraps `u`, the latitude circle wraps `v` — two
/// edges and one vertex. Every case at all three tiers, at the vertex
/// phases 0, 1 and π (the inner equator), both windings of the turn;
/// its volume is Pappus' `θ·πr²·R` and the two-arc circle's, and the
/// body meshes closed.
#[test]
fn a_revolved_one_segment_circle_is_one_torus_wall_with_a_wrap_strut() {
    let (cx, cy, r) = (3.0, 0.25, 0.5);
    for phase in [0.0, 1.0, PI] {
        for (turn, theta) in turns() {
            let what = format!("phase {phase}, {turn:?}");
            let one = revolved(vec![circle_at(cx, cy, r, phase, TAU)], turn, &what);
            let full = matches!(turn, sweep::Revolution::Full);
            tiers(&one.body, &what);
            let want = theta * PI * r * r * cx;
            close(volume(&one.body), want, &what);
            let two = revolved(vec![two_arcs_at(cx, cy, r, phase, TAU)], turn, &what);
            close(
                volume(&two.body),
                want,
                &format!("{what}, the two-arc circle"),
            );
            let walls = one.walls();
            let wall = walls[0][0].expect("the circle sweeps a wall");
            assert!(
                matches!(one.body.face_surface(wall), Ok(geom::Surface::Torus { .. })),
                "{what}: the wall is a torus"
            );
            let wraps = wrap_edges(&one.body);
            if full {
                assert_eq!(census(&one.body), (1, 2, 1), "{what}");
                assert_eq!(wraps.len(), 2, "{what}: the meridian and the parallel");
            } else {
                assert_eq!(census(&one.body), (2, 3, 3), "{what}");
                assert_eq!(wraps.len(), 1, "{what}: the strut");
            }
            assert!(wraps.iter().all(|&(f, _)| f == wall), "{what}: {wraps:?}");
            let rim = one.rims[0][0].expect("the strut is the vertex's rim");
            assert!(
                wraps.iter().any(|&(_, e)| e == rim),
                "{what}: the strut wraps"
            );
            let mesh = mesh::tessellate(&one.body, 1e-2, tol())
                .unwrap_or_else(|e| panic!("{what}: meshes: {e}"));
            assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()), "{what}: closed");
            let got = mesh::validate::signed_volume(&mesh);
            assert!(
                (got - want).abs() < 0.02 * want,
                "{what}: mesh volume {got} vs {want}"
            );
        }
    }
}

/// One-segment circles as holes, and as the outer around a polygonal
/// hole, revolved: a rectangle with a round hole, a circle with a
/// square hole, and an annulus of two circles. A full revolve's hole is
/// a cavity, its own one-face torus.
#[test]
fn one_segment_circles_revolve_as_holes_and_around_them() {
    let sq = |c: f64, h: f64| rect(c - h, -h, c + h, h);
    type Case = (
        &'static str,
        Vec<ProfileLoop<f64>>,
        f64,
        (usize, usize, usize),
        (usize, usize, usize),
    );
    // (what, loops, area × centroid radius, partial census, full census)
    let cases: Vec<Case> = vec![
        (
            "a rectangle with a round hole",
            vec![rect(2.0, -1.0, 4.0, 1.0), circle(3.0, 0.0, 0.5, -TAU)],
            (4.0 - PI * 0.25) * 3.0,
            (10, 15, 7),
            (5, 8, 5),
        ),
        (
            "a circle with a square hole",
            vec![circle_at(3.0, 0.0, 1.0, 0.5, TAU), sq(3.0, 0.25)],
            (PI - 0.25) * 3.0,
            (10, 15, 7),
            (5, 8, 5),
        ),
        (
            "an annulus of two circles",
            vec![
                circle(3.0, 0.0, 1.0, TAU),
                circle_at(3.0, 0.0, 0.5, 2.0, -TAU),
            ],
            (PI - PI * 0.25) * 3.0,
            (4, 6, 4),
            (2, 4, 2),
        ),
    ];
    for (what, loops, moment, partial, full) in cases {
        for (turn, theta) in turns() {
            let what = format!("{what}, {turn:?}");
            let t = revolved(loops.clone(), turn, &what);
            tiers(&t.body, &what);
            let counts = if matches!(turn, sweep::Revolution::Full) {
                full
            } else {
                partial
            };
            assert_eq!(census(&t.body), counts, "{what}");
            close(volume(&t.body), theta * moment, &what);
            let wraps = wrap_edges(&t.body);
            assert!(!wraps.is_empty(), "{what}: a wrap edge");
        }
    }
}

/// **The same revolves at `Interval`**, outer and hole, at two vertex
/// phases, part of a turn either way and the full turn: all three
/// tiers, the census, and a volume enclosure that holds the closed
/// form.
#[test]
fn one_segment_circles_revolve_at_interval() {
    let i = Interval::from_f64;
    for phase in [0.0, 1.0] {
        for (turn, theta) in [
            (sweep::Revolution::Partial(i(1.25)), 1.25),
            (sweep::Revolution::Partial(i(-1.25)), 1.25),
            (sweep::Revolution::Full, TAU),
        ] {
            let full = matches!(turn, sweep::Revolution::Full);
            for hole in [false, true] {
                let what = format!("phase {phase}, {turn:?}, hole {hole}");
                let (loops, moment, counts) = if hole {
                    (
                        vec![
                            rect::<Interval>(2.0, -1.0, 4.0, 1.0),
                            circle_at::<Interval>(3.0, 0.0, 0.5, phase, -TAU),
                        ],
                        (4.0 - PI * 0.25) * 3.0,
                        if full { (5, 8, 5) } else { (10, 15, 7) },
                    )
                } else {
                    (
                        vec![circle_at::<Interval>(3.0, 0.25, 0.5, phase, TAU)],
                        PI * 0.25 * 3.0,
                        if full { (1, 2, 1) } else { (2, 3, 3) },
                    )
                };
                let t = revolved(loops, turn, &what);
                tiers(&t.body, &what);
                assert_eq!(census(&t.body), counts, "{what}");
                let want = theta * moment;
                let v = topo::mass_properties(
                    &topo::test_support::finished(
                        "the measured body",
                        topo::Body::clone(&t.body),
                        tol(),
                    ),
                    tol(),
                    topo::test_support::pinned_resolution(tol()),
                )
                .expect("the measured body")
                .met()
                .expect("the measured body")
                .volume_bracket();
                assert!(
                    v.lo() <= want && want <= v.hi(),
                    "{what}: volume {v:?} does not hold the closed form {want}"
                );
            }
        }
    }
}

/// **A lofted one-segment section is one spline wall cut in two**, in the
/// middle of its knots, however the skin writes its arc
/// (`work/lathe/a-join-does-not-read-a-spline-wall-that-closes-on-itself.md`).
/// A circle, and a square with a round hole, each lofted
/// between two stacked copies: two faces, one strut and one joint per
/// one-segment loop, and no wrap edge, all three tiers at `f64`; at `Interval` both lofts refuse at the
/// carrier's door, pinned. Its volume is the next row's.
#[test]
fn a_lofted_one_segment_section_is_one_wall_cut_in_two() {
    let places = sweep::test_support::stacked_at(&[0.0, 2.0]);
    type Case = (
        &'static str,
        Vec<ProfileLoop<f64>>,
        Vec<ProfileLoop<f64>>,
        usize,
    );
    let cases: Vec<Case> = vec![
        (
            "a circle",
            vec![circle(0.0, 0.0, 1.0, TAU)],
            vec![two_arcs_at(0.0, 0.0, 1.0, 0.0, TAU)],
            0,
        ),
        (
            "a square with a round hole",
            vec![rect(-2.0, -2.0, 2.0, 2.0), circle(0.25, 0.0, 1.0, TAU)],
            vec![
                rect(-2.0, -2.0, 2.0, 2.0),
                two_arcs_at(0.25, 0.0, 1.0, 0.0, TAU),
            ],
            1,
        ),
    ];
    for (what, section, two_arcs, li) in cases {
        let one = sweep::loft_body::<f64>(
            &[section.clone(), section.clone()],
            &places,
            &sweep::LoftMatch::InOrder,
            1,
            tol(),
        )
        .unwrap_or_else(|e| {
            panic!(
                "{what}: the loft builds: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        tiers(&one.body, what);
        assert_eq!(
            one.side_faces[li][0]
                .iter()
                .map(Vec::len)
                .collect::<Vec<_>>(),
            vec![1, 1],
            "{what}: one wall in two faces"
        );
        assert_eq!(
            one.seam_edges[li][0].len(),
            1,
            "{what}: one strut at the vertex"
        );
        assert_eq!(one.joint_edges[li][0].len(), 1, "{what}: one joint");
        assert_eq!(wrap_edges(&one.body), Vec::new(), "{what}: no wrap edge");
        // At `Interval` the loft is built there, and an arc's weight
        // `cos(Δ/2)` is an enclosure no carrier holds yet
        // (`work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`).
        // Pinned, so the row goes red when that lands: once both loft,
        // ask that they pass tiers 1 and 2 and that tier 3 reads the
        // one-segment wall as it reads the two-arc walls.
        for loops in [section, two_arcs] {
            match sweep::loft_body::<Interval>(
                &sweep::test_support::lift_sections::<Interval>(&[loops.clone(), loops]),
                &sweep::test_support::lift_places::<Interval>(&places, geom_core::Tol::witness()),
                &sweep::LoftMatch::InOrder,
                1,
                tol(),
            ) {
                Err(sweep::LoftError::Skin(sweep::SkinError::Section {
                    section: 0,
                    source: sweep::ProfileRefusal::Segment(sweep::SegmentError::Structure(e)),
                })) if matches!(
                    e.refusal(),
                    geom_core::spline::SplineError::CarrierWeightNotAPoint { .. }
                ) => {}
                other => panic!(
                    "{what}: at Interval the loft refuses its arc weights at the carrier's \
                     door; once it builds, ask its tiers here: {:?}",
                    other.map(|_| ())
                ),
            }
        }
    }
}

/// **The two walls of a circle drawn as one arc are the halves of one
/// surface**, the wall that closes on itself: at sampled points they are that
/// wall's, and across the joint their nets have one derivative, so the cut is
/// no crease. Straight up, leaning, and through three sections at v-degree 2;
/// as built and carried by a rigid motion. Red where the cut falls on another
/// value than it is read back at, or where the rows are not cut alike.
#[test]
fn a_one_segment_circles_two_walls_are_the_halves_of_one() {
    let nets =
        |body: &Body<f64>, faces: &[Vec<Option<topo::FaceKey>>]| -> Vec<geom::NurbsSurface<f64>> {
            faces
                .iter()
                .map(|slabs| match body.face_surface(slabs[0].unwrap()) {
                    Ok(geom::Surface::Nurbs(n)) => n.as_ref().clone(),
                    other => panic!("a lofted wall is a spline: {other:?}"),
                })
                .collect()
        };
    let up = |x: f64, z: f64| geom_core::Affine3::translation(geom_core::Vec3::new(x, 0.0, z));
    for (what, radii, at, v_degree) in [
        (
            "straight",
            vec![1.0, 0.7],
            vec![up(0.0, 0.0), up(0.0, 1.0)],
            1,
        ),
        (
            "leaning",
            vec![1.0, 1.2],
            vec![up(0.0, 0.0), up(0.4, 1.0)],
            1,
        ),
        (
            "through three sections",
            vec![1.0, 1.3, 0.8],
            vec![up(0.0, 0.0), up(0.2, 0.8), up(0.0, 2.0)],
            2,
        ),
    ] {
        let sections: Vec<_> = radii
            .iter()
            .map(|&r| vec![circle_at::<f64>(0.0, 0.0, r, 0.3, TAU)])
            .collect();
        let places = sweep::test_support::rigid_places(&at, tol());
        let lofted = sweep::loft_body::<f64>(
            &sections,
            &places,
            &sweep::LoftMatch::InOrder,
            v_degree,
            tol(),
        )
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let halves = nets(&lofted.body, &lofted.side_faces[0][0]);
        assert_eq!(halves.len(), 2, "{what}: two halves");
        let whole = sweep::loft_geometry(
            &sections,
            &places,
            &sweep::LoftMatch::InOrder,
            v_degree,
            &lofted.section_params,
            tol(),
        )
        .unwrap()
        .walls[0][0]
            .clone();
        let turn = sweep::test_support::turn_about([0.4, -1.0, 2.0], [1.0, 2.0, -0.5], 0.9);
        let rigid = geom_core::test_support::rigid(&turn, tol());
        let carried = topo::transform_rigid(&lofted.body, &rigid).unwrap();
        let moved = nets(&carried, &lofted.side_faces[0][0]);
        for (pose, halves, place) in [
            ("as built", &halves, None),
            ("carried", &moved, Some(&turn)),
        ] {
            for (q, half) in (0u8..).zip(halves) {
                for iu in 0..=24 {
                    for iv in 0..=8 {
                        let (s, v) = (f64::from(iu) / 24.0, f64::from(iv) / 8.0);
                        let want = whole.eval(0.5 * (f64::from(q) + s), v);
                        let want = place.map_or(want, |m| m.transform_point(want));
                        let off = half.eval(s, v).distance(want);
                        assert!(
                            off < 1e-14 * 8.0,
                            "{what}, {pose}, half {q} at {s}, {v}: {off:e}"
                        );
                    }
                }
            }
            // Each net row's weighted derivative at the joint, from its last
            // two points on the one side and its first two on the other.
            let [below, above] = &halves[..] else {
                unreachable!("two halves")
            };
            let (nu, nv) = below.control_counts();
            let step = |n: &geom::NurbsSurface<f64>, a: usize, b: usize, iv: usize| {
                let at = |iu: usize| {
                    let w = n.weights()[iu * nv + iv];
                    let p = n.control()[iu * nv + iv];
                    [p.x * w, p.y * w, p.z * w, w]
                };
                core::array::from_fn::<f64, 4, _>(|c| at(b)[c] - at(a)[c])
            };
            // The halves' end spans are of one length, a quarter of the wall.
            for iv in 0..nv {
                let (left, right) = (step(below, nu - 2, nu - 1, iv), step(above, 0, 1, iv));
                for c in 0..4 {
                    assert!(
                        (left[c] - right[c]).abs() < 1e-14 * 8.0,
                        "{what}, {pose}, row {iv}: {left:?} into {right:?}"
                    );
                }
            }
        }
    }
}

/// **Every one-segment circle stack builds, at every degree.** At
/// degree ≥ 2 the wall's `v` column carries the sections' chord-length
/// parameters, and on many of these stacks some have no reflection
/// about `[0, 1]` that is an `f64` (`1 − fl(1/3)` is not one). Every
/// stack builds at every degree up to 3 it supports, as two walls per slab
/// with no C⁰ knot in it, closed
/// (tier 2), and its volume enclosure holds the cylinder's `π·h`, at
/// every ε, whether or not the quadrature reached its target there.
#[test]
fn every_one_segment_circle_stack_builds_at_every_degree() {
    let stacks: Vec<Vec<f64>> = [&[0.0, 1.0, 3.0][..], &[0.0, 0.7, 2.0]]
        .into_iter()
        .map(<[f64]>::to_vec)
        .chain((2..=9).map(|k| (0..k).map(f64::from).collect()))
        .collect();
    let cases: Vec<(&[f64], usize)> = stacks
        .iter()
        .flat_map(|z| (1..z.len().min(4)).map(move |degree| (&z[..], degree)))
        .collect();
    assert_eq!(
        cases.len(),
        25,
        "every stack at every degree up to 3 it supports"
    );
    for (z, degree) in cases {
        let what = format!("{z:?} at degree {degree}");
        let places = sweep::test_support::stacked_at(z);
        let sections: Vec<_> = z
            .iter()
            .map(|_| vec![circle::<f64>(0.0, 0.0, 1.0, TAU)])
            .collect();
        let lofted = sweep::loft_body::<f64>(
            &sections,
            &places,
            &sweep::LoftMatch::InOrder,
            degree,
            tol(),
        )
        .unwrap_or_else(|e| {
            panic!(
                "{what}: the loft builds: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        let slabs = if degree == 1 { z.len() - 1 } else { 1 };
        let mut walls = 0;
        for (k, _) in lofted.body.faces() {
            let Ok(geom::Surface::Nurbs(s)) = lofted.body.face_surface(k) else {
                continue;
            };
            walls += 1;
            let p = s.knot_values_u().degree();
            assert!(
                s.knot_values_u()
                    .runs()
                    .collect::<Vec<_>>()
                    .iter()
                    .skip(1)
                    .rev()
                    .skip(1)
                    .all(|&(_, m)| m < p),
                "{what}: face {k:?} carries no C⁰ knot in u"
            );
        }
        assert_eq!(walls, 2 * slabs, "{what}: two walls per slab");
        assert_eq!(validate(&lofted.body), Ok(()), "{what}: tier 1");
        assert_eq!(validate_closed(&lofted.body), Ok(()), "{what}: tier 2");
        let m = topo::mass_properties(
            &topo::test_support::finished("the stack", topo::Body::clone(&lofted.body), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap_or_else(|e| panic!("{what}: the volume refused: {e:?}"));
        // The enclosure brackets the volume whatever stopped its
        // refinement (`Stop` says why it stopped, not whether it holds),
        // so the cylinder's `π·h` (identical coaxial sections: the wall is
        // the cylinder at every degree) is held at every ε; its pad is
        // read too, so the bracket says something.
        let want = PI * z[z.len() - 1];
        close((m.enclosure.volume, m.enclosure.volume_pad), want, &what);
        assert!(
            m.enclosure.volume_pad <= 1e-3 * want,
            "{what}: the bracket is {} wide around {want} ({:?})",
            m.enclosure.volume_pad,
            m.stop
        );
    }
}

/// **A lofted one-segment wall measures as the two-arc wall does.**
/// The rational wall's volume comes from the quadrature lane, whose
/// enclosure must reach `1024·ε`: where both forms reach it their
/// enclosures overlap each other and contain the closed form, where
/// one is known (a cylinder `2π`, a frustum `πh(R² + Rr + r²)/3`); a
/// section turned by a radian between the stations has none, and the
/// two forms are held to each other. Where neither reaches it (at
/// ε = 1e-9 and 1e-12 today) both stop short alike, and a run where only
/// one form measures is a finding.
#[test]
fn a_lofted_one_segment_wall_measures_as_the_two_arc_wall() {
    let places = sweep::test_support::stacked_at(&[0.0, 2.0]);
    type Case = (
        &'static str,
        [ProfileLoop<f64>; 2],
        [ProfileLoop<f64>; 2],
        Option<f64>,
    );
    let cases: Vec<Case> = vec![
        (
            "a straight cylinder",
            [circle(0.0, 0.0, 1.0, TAU), circle(0.0, 0.0, 1.0, TAU)],
            [
                two_arcs_at(0.0, 0.0, 1.0, 0.0, TAU),
                two_arcs_at(0.0, 0.0, 1.0, 0.0, TAU),
            ],
            Some(TAU),
        ),
        (
            "a section turned a radian",
            [
                circle(0.0, 0.0, 1.0, TAU),
                circle_at(0.0, 0.0, 1.0, 1.0, TAU),
            ],
            [
                two_arcs_at(0.0, 0.0, 1.0, 0.0, TAU),
                two_arcs_at(0.0, 0.0, 1.0, 1.0, TAU),
            ],
            None,
        ),
        (
            "a frustum",
            [circle(0.0, 0.0, 1.0, TAU), circle(0.0, 0.0, 0.5, TAU)],
            [
                two_arcs_at(0.0, 0.0, 1.0, 0.0, TAU),
                two_arcs_at(0.0, 0.0, 0.5, 0.0, TAU),
            ],
            Some(PI * 2.0 * (1.0 + 0.5 + 0.25) / 3.0),
        ),
    ];
    let measure = |what: &str, [a, b]: [ProfileLoop<f64>; 2]| {
        let lofted = sweep::loft_body::<f64>(
            &[vec![a], vec![b]],
            &places,
            &sweep::LoftMatch::InOrder,
            1,
            tol(),
        )
        .unwrap_or_else(|e| {
            panic!(
                "{what}: the loft builds: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        let m = topo::mass_properties(
            &lofted.body,
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap_or_else(|e| panic!("{what}: the volume refused: {e:?}"));
        (m.stop == topo::Stop::Met).then_some((m.enclosure.volume, m.enclosure.volume_pad))
    };
    for (what, one, two, want) in cases {
        let got = (
            measure(&format!("{what}, one segment"), one),
            measure(&format!("{what}, two arcs"), two),
        );
        match got {
            (Some(one), Some(two)) => {
                assert!(
                    (one.0 - two.0).abs() <= one.1 + two.1,
                    "{what} at ε = {}: one segment {} ± {}, two arcs {} ± {}",
                    tol().eps(),
                    one.0,
                    one.1,
                    two.0,
                    two.1
                );
                if let Some(want) = want {
                    close(one, want, &format!("{what}, one segment"));
                    close(two, want, &format!("{what}, two arcs"));
                }
                println!(
                    "{what} at ε = {}: one segment {one:?}, two arcs {two:?}",
                    tol().eps()
                );
            }
            (None, None) => println!(
                "NOT COMPARED: {what} at ε = {}: both forms refuse the quadrature budget",
                tol().eps()
            ),
            // At ε = 1e-12 the one-segment wall (one face round the
            // whole turn) stops short of the target where the two-arc
            // halves certify (measured on the frustum: the two arcs
            // read 3.6651914291769425 ± 4.415e-9). The form that
            // measures is still held to the closed form. `None` is only
            // ever a resolution unmet: `measure` panics on a refusal.
            (None, Some(two)) if tol().eps() == test_utils::least_eps() => {
                if let Some(want) = want {
                    close(two, want, &format!("{what}, two arcs"));
                }
                println!(
                    "ONE FORM COMPARED: {what} at ε = {}: the one segment stops short, \
                     two arcs {two:?}",
                    tol().eps()
                );
            }
            (one, two) => panic!(
                "{what} at ε = {}: one form measured and the other did not: \
                 one segment {one:?}, two arcs {two:?}",
                tol().eps()
            ),
        }
    }
}

/// **Tier 3 holds the wrap flag both ways.** An edge whose two halves
/// bound one face is that face's wrap edge (D1); with the flag taken
/// off, the edge is described as an ordinary image though nothing lies
/// on its far side, and tier 3 refuses it by name
/// (`DescriptionNotAdjacent`) on the extruded cylinder's strut, the
/// part-turn torus's strut, and each of the one-face torus's two.
#[test]
fn an_edge_bounding_one_face_without_the_wrap_flag_is_refused() {
    let unflag = |body: &mut Body<f64>, edge: EdgeKey| {
        let e = body.get_edge(edge).unwrap();
        let c = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
        let mut spec = c.restated_spec();
        let geom_brep::EdgeDescriptionSpec::Chart { ref mut wrap, .. } = spec.description else {
            panic!("{edge:?}: a wrap edge is a chart image");
        };
        assert!(*wrap, "{edge:?}: the edge was a wrap edge");
        *wrap = false;
        body.set_edge_curve(edge, spec, tol())
            .expect("an ordinary image of one adjacent surface attaches");
    };
    let extruded = extruded(vec![circle(0.0, 0.0, 1.0, TAU)], 2.0, ExtrudeSide::Along).body;
    let part = revolved(
        vec![circle(3.0, 0.0, 0.5, TAU)],
        sweep::Revolution::Partial(1.25),
        "the part turn",
    )
    .body;
    let full = revolved(
        vec![circle::<f64>(3.0, 0.0, 0.5, TAU)],
        sweep::Revolution::Full,
        "the full turn",
    )
    .body;
    for (what, body, wraps) in [
        ("the extruded cylinder", extruded, 1),
        ("the part-turn torus", part, 1),
        ("the one-face torus", full, 2),
    ] {
        let edges = wrap_edges(&body);
        assert_eq!(edges.len(), wraps, "{what}: its wrap edges");
        for (_, edge) in edges {
            let mut forged = body.clone().into_body();
            unflag(&mut forged, edge);
            assert_eq!(validate(&forged), Ok(()), "{what}: tier 1");
            assert_eq!(validate_closed(&forged), Ok(()), "{what}: tier 2");
            assert_eq!(
                validate_geometric(&forged, tol()),
                Err(vec![topo::ValidationError::DescriptionNotAdjacent { edge }]),
                "{what}: {edge:?} without its wrap flag"
            );
        }
    }
}

/// **A one-segment circle that reaches the axis is refused by what is
/// wrong with it**, before the one-segment refusal: each geometry pins
/// its own axis class.
#[test]
fn a_one_segment_circle_on_or_against_the_axis_refuses() {
    use sweep::RevolveError as E;
    let arc = |what: &str, got: &E| {
        assert!(
            matches!(
                got,
                E::ArcCrossesAxis {
                    loop_index: 0,
                    segment_index: 0
                }
            ),
            "{what}: {got:?}"
        );
    };
    // A horn's circle through its cusp: its one face reaches the cusp
    // from both sides, the pinch the full revolve names too.
    let pinched = |what: &str, got: &E| {
        assert!(
            matches!(
                got,
                E::NonManifoldAxisContact {
                    loop_index: 0,
                    vertex_index: 0
                }
            ),
            "{what}: {got:?}"
        );
    };
    let vertex = |what: &str, got: &E| {
        assert!(
            matches!(
                got,
                E::VertexCrossesAxis {
                    loop_index: 0,
                    vertex_index: 0
                }
            ),
            "{what}: {got:?}"
        );
    };
    type Want = fn(&str, &E);
    let cases: [(&str, ProfileLoop<f64>, Want); 5] = [
        // The sphere class: a full turn about an on-axis centre spans
        // past π, so it dips below the axis.
        ("centred on the axis", circle(0.0, 0.0, 1.0, TAU), arc),
        // The sheet classes: the carrier reaches the axis off-centre,
        // and a full turn holds the point where it reaches furthest.
        ("crossing the axis", circle(0.5, 0.0, 1.0, TAU), arc),
        // A horn's cusp at the vertex: the sheet's apex, reached from
        // both sides.
        (
            "tangent to the axis at its vertex",
            circle_at(1.0, 0.0, 1.0, PI, TAU),
            pinched,
        ),
        (
            "tangent to the axis away from its vertex",
            circle(1.0, 0.0, 1.0, -TAU),
            arc,
        ),
        // The vertex itself lies across the axis.
        (
            "its vertex across the axis",
            circle_at(1.0, 0.0, 1.5, PI, TAU),
            vertex,
        ),
    ];
    for (what, lp, want) in cases {
        let got = sweep::revolve(
            &validated(vec![lp]),
            y_axis(),
            sweep::Revolution::Partial(1.0),
            tol(),
        );
        want(what, &got.expect_err(what));
    }
}

/// The circle about the origin of radius `r` as two arcs, its vertices
/// at carrier angles `phase` and `phase + π`: the form a one-segment
/// circle is held against.
fn two_arc_circle(r: f64, phase: f64) -> ProfileLoop<f64> {
    let half = Segment::Arc(Arc2 {
        centre: Point2::new(0.0, 0.0),
        radius: r,
        sweep: PI,
    });
    let (c, s) = (r * phase.cos(), r * phase.sin());
    RawLoop::new([(Point2::new(c, s), half), (Point2::new(-c, -s), half)])
}

/// What a split leaves on each side, each side checked at all three
/// tiers: its [`volume`], or `None` for no material.
fn split_volumes(
    body: &Body<f64>,
    origin: [f64; 3],
    normal: [f64; 3],
    what: &str,
) -> Result<[Option<(f64, f64)>; 2], topo::SplitError> {
    let plane = topo::test_support::split_plane(
        geom_core::Point3::new(origin[0], origin[1], origin[2]),
        geom_core::Vec3::new(normal[0], normal[1], normal[2]),
        tol(),
    );
    let out = topo::split(
        &topo::test_support::finished("the cylinder", body.clone(), tol()),
        &plane,
        tol(),
    )?;
    Ok([&out.above, &out.below].map(|part| {
        part.body().map(|b| {
            tiers(b, what);
            volume(b)
        })
    }))
}

/// A split row: its name, the plane's origin and normal, and the volume
/// each side keeps (`None` for no material).
type SplitCase = (&'static str, [f64; 3], [f64; 3], [Option<f64>; 2]);

/// **A split of an extruded one-segment cylinder builds where the
/// two-arc cylinder does, at the same volumes.** The cylinder is r = 1
/// about the z axis, its seam strut on the vertex's meridian. The
/// planes, at two vertex phases (one per winding) and both extrude
/// sides: through the bottom seam vertex and the axis's midpoint, and
/// through the top one (each halves the body, so the face-extent lever
/// of a cap whose one vertex is on the plane is read); tangent to the
/// wall along the strut (both vertices ON, all material on one side);
/// and containing the strut and the axis (π | π).
#[test]
fn a_split_through_the_seam_builds_as_the_two_arc_form_does() {
    for side in [ExtrudeSide::Along, ExtrudeSide::Against] {
        for (phase, sweep) in [(0.0, TAU), (PI / 2.0, -TAU)] {
            let one = extruded(vec![circle_at(0.0, 0.0, 1.0, phase, sweep)], 2.0, side).body;
            let two = extruded(vec![two_arc_circle(1.0, phase)], 2.0, side).body;
            let (c, s) = (phase.cos(), phase.sin());
            let (bottom, top) = match side {
                ExtrudeSide::Along => (0.0, 2.0),
                ExtrudeSide::Against => (-2.0, 0.0),
            };
            let mid = (bottom + top) / 2.0;
            let cases: [SplitCase; 4] = [
                (
                    "through the bottom seam vertex",
                    [c, s, bottom],
                    [c, s, 1.0],
                    [Some(PI), Some(PI)],
                ),
                (
                    "through the top seam vertex",
                    [c, s, top],
                    [-c, -s, 1.0],
                    [Some(PI), Some(PI)],
                ),
                (
                    "tangent along the strut",
                    [c, s, mid],
                    [c, s, 0.0],
                    [None, Some(TAU)],
                ),
                (
                    "containing the strut and the axis",
                    [0.0, 0.0, mid],
                    [-s, c, 0.0],
                    [Some(PI), Some(PI)],
                ),
            ];
            for (plane, origin, normal, want) in cases {
                let what = format!("{side:?}, phase {phase}, sweep {sweep}: {plane}");
                for (form, body) in [("one segment", &one), ("two arcs", &two)] {
                    let got = split_volumes(body, origin, normal, &what)
                        .unwrap_or_else(|e| panic!("{what}, {form}: the split builds: {e:?}"));
                    for (got, want) in got.iter().zip(&want) {
                        match (got, want) {
                            (Some(got), Some(want)) => {
                                close(*got, *want, &format!("{what}, {form}"));
                            }
                            (None, None) => {}
                            _ => panic!("{what}, {form}: sides {got:?}, want {want:?}"),
                        }
                    }
                }
            }
        }
    }
}

/// **`segment_curve` converts an arc back to its own start only as one
/// full turn.** A zero chord with a half turn or two turns is refused,
/// typed, and so is a full turn between two distinct points; the full
/// turn converts and closes on its start.
#[test]
fn segment_curve_converts_a_closed_arc_only_as_one_full_turn() {
    use geom_brep::SketchSegment;
    let place = geom_core::Affine3::translation(geom_core::Vec3::new(0.0, 0.0, 0.0));
    let arc = |sweep: f64| Arc2 {
        centre: Point2::new(0.0, 0.0),
        radius: 1.0,
        sweep,
    };
    let (a, b) = (Point2::new(1.0, 0.0), Point2::new(-1.0, 0.0));
    for (what, seg) in [
        (
            "a half turn back to its start",
            SketchSegment::Arc {
                a,
                b: a,
                arc: arc(PI),
            },
        ),
        (
            "two turns back to its start",
            SketchSegment::Arc {
                a,
                b: a,
                arc: arc(2.0 * TAU),
            },
        ),
        (
            "a full turn between two points",
            SketchSegment::Arc {
                a,
                b,
                arc: arc(TAU),
            },
        ),
    ] {
        assert!(
            matches!(
                sweep::segment_curve(seg),
                Err(sweep::SegmentError::Degenerate { .. })
            ),
            "{what}"
        );
    }
    for sweep in [TAU, -TAU] {
        let curve = sweep::segment_curve(SketchSegment::Arc {
            a,
            b: a,
            arc: arc(sweep),
        })
        .unwrap_or_else(|e| panic!("a full turn of {sweep} converts: {e}"))
        .map_points(|p| place.transform_point(p));
        let (t0, t1) = curve.domain();
        let (start, end) = (curve.eval(t0), curve.eval(t1));
        assert!(
            start.distance(end) < 1e-12 && (start.x - 1.0).abs() < 1e-12,
            "a full turn of {sweep} closes on its start: {start:?} → {end:?}"
        );
    }
}

/// **A moved closed spline wall plans its wrap edge as a row of its new
/// fit.** The wrap edge is the seam the wall shares with itself, so
/// both of its sides move with the fit, and the door extracts the new
/// fit's boundary column rather than sectioning it with anything,
/// re-stated as a `u` row of the wall's own chart.
///
/// An extruded one-segment cylinder's wall is re-charted onto a smooth
/// closed spline chart through the same wrap line `(1, 0, z)`: a flat
/// ring in the plane `y = 0`, one cubic span closed in `u` about
/// `(1, 0, −1)` and linear in `v` from radius 1 to 3, whose offset its
/// fit reproduces exactly. The strut is re-described as that chart's
/// wrap column; the rims, which the plan of the wrap edge does not
/// read, stay as the extrude left them.
///
/// The ring closes in `u`, so its columns at `u = 0` and `u = 1` are one
/// curve, and the wrap edge may be stated at either. Each plans at the
/// column it names.
#[test]
fn a_moved_closed_walls_wrap_edge_is_a_row_of_its_fit() {
    for u in [0.0, 1.0] {
        a_wrap_edge_stated_at(u);
    }
}

/// [`a_moved_closed_walls_wrap_edge_is_a_row_of_its_fit`], with the wrap
/// edge stated as the column at `u`, an end of the ring.
fn a_wrap_edge_stated_at(u: f64) {
    use geom_core::spline::KnotVector;
    let mut body = extruded(vec![circle(0.0, 0.0, 1.0, TAU)], 2.0, ExtrudeSide::Along)
        .body
        .into_body();
    let [(wall, strut)] = wrap_edges(&body)[..] else {
        panic!("one wrap edge");
    };
    // The ring's direction about the centre, in the plane's (x, z): one
    // closed cubic span, whose offset the fit reproduces exactly.
    let ring = [(0.0, 1.0), (4.0, -3.0), (-4.0, -3.0), (0.0, 1.0)];
    let control = ring
        .iter()
        .flat_map(|&(x, z)| {
            [1.0, 3.0].map(|r| geom_core::Point3::new(1.0 + r * x, 0.0, -1.0 + r * z))
        })
        .collect();
    let tube = geom::NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 8],
    )
    .expect("a closed flat ring");
    // The wrap column run top to bottom, on `[−1, 0]`.
    let column = geom_brep::boundary_iso_u(&tube, u == 1.0)
        .unwrap()
        .reversed();
    // Lifts RechartStrandsDescriptions: the strut is re-described onto
    // the new chart next, and only the strut is planned.
    let wall_key = body
        .set_face_surface_unvouched_for_tests(
            wall,
            topo::construction::FaceSurface::New {
                surface: geom::Surface::Nurbs(std::sync::Arc::new(tube)),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("the attach-layer door accepts a live face");
    body.set_edge_curve(
        strut,
        geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::wrap_iso(wall_key, u, 1.0, 0.0, -1.0, 0.0),
            carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(std::sync::Arc::new(column))),
            param_start: -1.0,
            param_end: 0.0,
        },
        tol(),
    )
    .expect("the strut is the tube's wrap column");
    let d = 0.05;
    let spec =
        topo::offset_edge_specs_for_tests(&body, wall, d, tol(), geom_core::WorkAllowance::ONE)
            .into_iter()
            .find(|(edge, _)| *edge == strut)
            .map(|(_, spec)| spec)
            .expect("the wrap edge is on the wall's boundary")
            .unwrap_or_else(|e| {
                panic!(
                    "the wrap edge plans: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            });
    assert!(
        matches!(
            spec.description,
            geom_brep::EdgeDescriptionSpec::Chart {
                surface,
                image: Some(ref image),
                wrap: true,
                ..
            } if surface == wall_key
                && matches!(**image, geom_brep::Pcurve::IsoLine { line, rate, .. }
                    if line.axis == geom_brep::ChartAxis::U
                        && line.value == u
                        && rate == -1.0)
        ),
        "the wrap edge is the u = {u} wrap row of the wall's chart, run back \
         (`pl = (0, −1)`), got {:?}",
        spec.description
    );
    // The strut runs top to bottom, as it did: its span forward on the
    // row reflected through 0, from `z = 2` down to `z = 0`.
    assert!(
        spec.param_start < spec.param_end,
        "the span runs forward on its carrier, got {}..{}",
        spec.param_start,
        spec.param_end
    );
    for (t, z) in [(spec.param_start, 2.0), (spec.param_end, 0.0)] {
        let p = spec.carrier.eval(t);
        assert!(
            (p.x - 1.0).abs() < 1e-9 && (p.y.abs() - d).abs() < 1e-9 && (p.z - z).abs() < 1e-9,
            "the column stands on the wrap line carried d off the ring's plane, at z = {z}, \
             got {p:?}"
        );
    }
}
