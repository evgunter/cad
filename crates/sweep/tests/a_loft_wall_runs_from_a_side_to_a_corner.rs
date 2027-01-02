//! **A loft wall whose rim on one section is a corner**: two consecutive
//! struts share a point of that section and not of the next. From a line
//! the wall is a flat triangle, from an arc a piece of an oblique cone
//! with its apex at the corner. Each body is a finished body, and its
//! volume is checked against one the kernel does not measure: a
//! closed form, or the triangles its struts and sections span
//! ([`spanned_volume`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::test_support::{
    lift_places, lift_sections, loft_body_construction, rectangle_to_circle, rigid_places,
    stacked_at, turn_about, vertex_struts,
};
use sweep::{
    LoftError, LoftMatch, Lofted, MatchError, OneWall, Rim, SkinError, Strut, StrutEnd, Struts,
    loft_body, loft_geometry, loft_parameters,
};

fn tol() -> Tol {
    Tol::witness()
}

fn polygon(points: &[(f64, f64)]) -> ProfileLoop<f64> {
    ProfileLoop::polygon(points.iter().map(|&(x, y)| Point2::new(x, y)))
}

/// The regular polygon of `n` corners on the circle of radius `r`, the
/// first at `from` turns.
fn regular(n: usize, r: f64, from: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| {
            let (s, c) = (core::f64::consts::TAU * (from + k as f64 / n as f64)).sin_cos();
            (r * c, r * s)
        })
        .collect()
}

fn built(
    what: &str,
    sections: &[Vec<ProfileLoop<f64>>],
    places: &[SketchPlane<f64>],
    matching: &LoftMatch<f64>,
) -> Lofted<f64> {
    loft_body::<f64>(sections, places, matching, 1, tol())
        .unwrap_or_else(|e| panic!("{what}: the loft builds, got {e}"))
}

/// `(V, E, F)` of the body.
fn census(l: &Lofted<f64>) -> (usize, usize, usize) {
    (
        l.body.vertices().count(),
        l.body.edges().count(),
        l.body.faces().count(),
    )
}

/// The body's measured volume holds `want` within its certified
/// half-width and a relative `slack` of it.
fn holds(what: &str, l: &Lofted<f64>, want: f64, slack: f64) {
    let m = topo::mass_properties(&l.body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{what}: measured, got {e}"))
        .enclosure;
    assert!(
        (m.volume - want).abs() <= m.volume_pad + slack * want,
        "{what}: volume {} ± {}, independent {want}",
        m.volume,
        m.volume_pad
    );
}

fn watertight(what: &str, l: &Lofted<f64>) {
    let mesh = mesh::tessellate(&l.body, 5e-2, tol())
        .unwrap_or_else(|e| panic!("{what}: meshes, got {e}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: watertight, got {e:?}"));
}

/// **The volume between the sections' outlines**, each side sampled at
/// `per_side` steps by `side(section, loop, segment, t)`: the divergence
/// theorem over the caps' fans and each wall's strips, a strip taken as
/// the mean of its two triangulations, which is a ruled strip's own
/// volume. Exact where every side is a line.
fn spanned_volume(
    sections: usize,
    struts: &Struts<f64>,
    per_side: usize,
    side: impl Fn(usize, usize, usize, f64) -> Vec3<f64>,
) -> f64 {
    let tri = |a: Vec3<f64>, b: Vec3<f64>, c: Vec3<f64>| a.dot(b.cross(c)) / 6.0;
    // How far along its side an end is, `at` where it is a vertex.
    let part = |end: StrutEnd<f64>, at: f64| match end {
        StrutEnd::Vertex(_) => at,
        StrutEnd::Within { fraction, .. } => fraction,
    };
    let mut volume = 0.0;
    for l in 0..struts.loops() {
        let row = |i: usize, wall: usize| -> Vec<Vec3<f64>> {
            (0..=per_side)
                .map(|s| match struts.round(l, i).rim(wall) {
                    Rim::Side { side: k, from, to } => {
                        let (a, b) = (part(from, 0.0), part(to, 1.0));
                        side(i, l, k, a + (b - a) * s as f64 / per_side as f64)
                    }
                    Rim::Point(end) => side(i, l, end.leaves(), part(end, 0.0)),
                })
                .collect()
        };
        for wall in 0..struts.walls(l) {
            for i in 0..sections - 1 {
                let (lo, hi) = (row(i, wall), row(i + 1, wall));
                for s in 0..per_side {
                    let (a, b, c, d) = (lo[s], lo[s + 1], hi[s + 1], hi[s]);
                    volume += 0.5 * (tri(a, b, c) + tri(a, c, d) + tri(a, b, d) + tri(b, c, d));
                }
            }
            for (i, sign) in [(0, -1.0), (sections - 1, 1.0)] {
                let hub = side(i, l, 0, 0.0);
                let r = row(i, wall);
                for s in 0..per_side {
                    volume += sign * tri(hub, r[s], r[s + 1]);
                }
            }
        }
    }
    volume
}

/// The point at `t` along side `k` of `outline`, at height `z`.
fn along(outline: &[(f64, f64)], z: f64, k: usize, t: f64) -> Vec3<f64> {
    let (a, b) = (outline[k], outline[(k + 1) % outline.len()]);
    Vec3::new(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, z)
}

/// The net of one wall face of the outer loop.
fn wall_net(l: &Lofted<f64>, wall: usize, piece: usize, slab: usize) -> geom::NurbsSurface<f64> {
    let face = l.side_faces[0][wall][piece][slab].expect("a wall");
    match l.body.face_surface(face).unwrap() {
        geom::Surface::Nurbs(net) => (**net).clone(),
        other => panic!("a loft wall on {other:?}"),
    }
}

/// **The rectangle to the circle**, either way up: the convex hull of the
/// two sections, 4 triangles and 4 pieces of cone, whose volume is the
/// integral of the Minkowski blend's area,
/// `h·(A/3 + πr²/3 + P·r/6)`.
#[test]
fn a_rectangle_to_a_circle_is_their_convex_hull() {
    for (r, h) in [(4.0, 6.0), (3.0, 12.0)] {
        let want = h * (200.0 / 3.0 + core::f64::consts::PI * r * r / 3.0 + 60.0 * r / 6.0);
        let (sections, places, struts) = rectangle_to_circle(r, h);
        let turned: Vec<_> = sections.iter().rev().cloned().collect();
        let turned_struts = vertex_struts(&[&[
            (4, &[2, 3, 3, 4, 4, 5, 5, 6]),
            (4, &[0, 0, 1, 1, 2, 2, 3, 3]),
        ]]);
        for (what, sections, struts, corners) in [
            ("rectangle below", &sections, &struts, 0),
            ("circle below", &turned, &turned_struts, 1),
        ] {
            let l = built(what, sections, &places, struts);
            assert_eq!(census(&l), (8, 16, 10), "{what}: a hull of 8 walls");
            holds(what, &l, want, 1e-9);
            watertight(what, &l);
            assert_eq!(
                l.one_wall_junctions
                    .iter()
                    .map(|&(_, why)| why)
                    .collect::<Vec<_>>(),
                [OneWall::CollapsedSide; 8],
                "{what}: every strut ends on a wall's corner"
            );
            for wall in 0..8 {
                let net = wall_net(&l, wall, 0, 0);
                let (nu, nv) = net.control_counts();
                assert_eq!(nv, 2, "{what}: wall {wall} is ruled");
                let row = |v: usize| {
                    (0..nu)
                        .map(|u| net.control()[u * nv + v])
                        .collect::<Vec<_>>()
                };
                let triangle = matches!(l.struts.round(0, corners).rim(wall), Rim::Side { .. });
                assert_eq!(nu, if triangle { 2 } else { 3 }, "{what}: wall {wall}");
                let tip = row(if triangle { 1 - corners } else { corners });
                assert!(
                    tip.iter().all(|p| p.same_bits(tip[0])),
                    "{what}: wall {wall}'s corner is one point, read {tip:?}"
                );
            }
        }
    }
}

/// **A strut may share a point within a side**: the same hull where the
/// circle is written as two half turns, so that the triangles on the
/// rectangle's long sides end half way along an arc, and the pieces of
/// cone beside them run to half of it.
#[test]
fn a_wall_comes_to_a_point_within_a_side() {
    let (r, h) = (4.0, 6.0);
    let (mut sections, places, _) = rectangle_to_circle(r, h);
    sections[1] = vec![bulge_loop(vec![
        (Point2::new(r, 0.0), 1.0),
        (Point2::new(-r, 0.0), 1.0),
    ])];
    let middle = |side| StrutEnd::Within {
        side,
        fraction: 0.5,
    };
    let (east, north, west, south) = (
        StrutEnd::Vertex(0),
        middle(0),
        StrutEnd::Vertex(1),
        middle(1),
    );
    let struts = [
        (0, west),
        (0, south),
        (1, south),
        (1, east),
        (2, east),
        (2, north),
        (3, north),
        (3, west),
    ]
    .map(|(corner, end)| Strut {
        loop_index: 0,
        ends: vec![StrutEnd::Vertex(corner), end],
    });
    let l = built(
        "two arcs",
        &sections,
        &places,
        &LoftMatch::Struts(struts.to_vec()),
    );
    assert_eq!(census(&l), (8, 16, 10), "two arcs: the hull of 8 walls");
    let want = h * (200.0 + core::f64::consts::PI * r * r + 30.0 * r) / 3.0;
    holds("two arcs", &l, want, 1e-9);
    watertight("two arcs", &l);
}

/// **The wall is the cone over its side in the side's own parameter**:
/// `(1 − v)·apex + v·side(u)`, whatever the weights the arc is written
/// in, and its rim is the section's circle.
#[test]
fn a_corners_wall_is_the_cone_over_its_arc() {
    let (r, h) = (4.0, 6.0);
    let (sections, places, struts) = rectangle_to_circle(r, h);
    let l = built("cone", &sections, &places, &struts);
    for (wall, corner) in [(0, (-10.0, -5.0)), (2, (10.0, -5.0))] {
        let net = wall_net(&l, wall, 0, 0);
        let apex = Point3::new(corner.0, corner.1, 0.0);
        for i in 0..=8 {
            let u = f64::from(i) / 8.0;
            let rim = net.eval(u, 1.0);
            assert!(
                (rim.x.hypot(rim.y) - r).abs() < 1e-14 * r && (rim.z - h).abs() < 1e-14 * h,
                "wall {wall}: the rim is the circle, read {rim:?}"
            );
            for v in [0.25, 0.5, 0.75] {
                let got = net.eval(u, v);
                let on = apex + (rim - apex) * v;
                assert!(
                    (got - on).norm() < 1e-13 * h,
                    "wall {wall} at ({u}, {v}): {got:?} on the ruling at {on:?}"
                );
            }
        }
    }
}

/// A triangle under its half turn: sides and corners alternate all the way
/// round.
const ANTIPRISM: [(usize, &[usize]); 2] = [(3, &[0, 1, 1, 2, 2, 3]), (3, &[0, 0, 1, 1, 2, 2])];

/// The struts `at` of a loop of `n` vertices, counted from strut `first`.
fn from_strut(at: &[usize], n: usize, first: usize) -> Vec<usize> {
    let round = n * (at[first] / n);
    (0..at.len())
        .map(|k| match first + k {
            k if k < at.len() => at[k] - round,
            k => at[k - at.len()] + n - round,
        })
        .collect()
}

/// **Many walls at one vertex, and corners on both sections**: a hexagon
/// under a triangle, two sides of the hexagon running to each corner of
/// the triangle in one case (so three struts end there), and a triangle
/// under its half turn, whose sides and corners alternate all the way
/// round (an antiprism).
#[test]
fn several_walls_meet_at_one_vertex() {
    let polygons =
        |lo: &[(f64, f64)], hi: &[(f64, f64)]| vec![vec![polygon(lo)], vec![polygon(hi)]];
    let outlines = [regular(6, 3.0, 0.0), regular(3, 1.0, 1.0 / 12.0)];
    let sections = polygons(&outlines[0], &outlines[1]);
    let places = stacked_at(&[0.0, 2.0]);
    for (what, below, above, want) in [
        (
            "two sides to each corner",
            vec![0, 1, 2, 2, 3, 4, 4, 5, 6],
            vec![0, 0, 0, 1, 1, 1, 2, 2, 2],
            (9, 18, 11),
        ),
        (
            "sides to sides and to corners",
            vec![0, 1, 2, 3, 4, 5],
            vec![0, 1, 1, 2, 2, 3],
            (9, 15, 8),
        ),
    ] {
        // The struts are a cycle: any of them may be written first, so a
        // vertex's struts may straddle the start.
        for first in 0..below.len() {
            let what = format!("{what}, from strut {first}");
            let (lo, hi) = (from_strut(&below, 6, first), from_strut(&above, 3, first));
            let struts = vertex_struts(&[&[(6, &lo), (3, &hi)]]);
            let l = built(&what, &sections, &places, &struts);
            assert_eq!(census(&l), want, "{what}");
            let volume = spanned_volume(2, &l.struts, 1, |i, _, k, t| {
                along(&outlines[i], 2.0 * i as f64, k, t)
            });
            holds(&what, &l, volume, 1e-9);
            watertight(&what, &l);
        }
    }
    let (lo, hi) = (regular(3, 2.0, 0.0), regular(3, 2.0, 1.0 / 6.0));
    let sections = polygons(&lo, &hi);
    let struts = vertex_struts(&[&ANTIPRISM]);
    let l = built("antiprism", &sections, &stacked_at(&[0.0, 2.0]), &struts);
    assert_eq!(census(&l), (6, 12, 8), "antiprism: an octahedron's census");
    // Mid-height, the hexagon the two triangles blend to; Simpson's rule
    // is exact for a prismatoid.
    let area = 0.75 * 3.0_f64.sqrt() * 4.0;
    let middle = 1.5 * area;
    holds(
        "antiprism",
        &l,
        2.0 / 6.0 * (2.0 * area + 4.0 * middle),
        1e-9,
    );
    watertight("antiprism", &l);
}

/// **An arc wider than one sub-arc runs to one corner as one wall**: a half
/// disc under a triangle, the half circle's wall narrowing to the triangle's
/// corner.
#[test]
fn a_wide_arc_runs_to_one_corner_as_one_wall() {
    let dee = bulge_loop(vec![
        (Point2::new(-2.0, -0.8), 0.0),
        (Point2::new(2.0, -0.8), 1.0),
    ]);
    let roof = [(-1.0, -0.4), (1.0, -0.4), (0.0, 0.6)];
    let side = |i: usize, _: usize, k: usize, t: f64| match (i, k) {
        (0, 0) => Vec3::new(4.0 * t - 2.0, -0.8, 0.0),
        (0, _) => {
            let (y, x) = (core::f64::consts::PI * t).sin_cos();
            Vec3::new(2.0 * x, 2.0 * y - 0.8, 0.0)
        }
        _ => along(&roof, 3.0, k, t),
    };
    let places = stacked_at(&[0.0, 3.0]);
    let struts = vertex_struts(&[&[(2, &[0, 1, 1, 2]), (3, &[0, 1, 2, 2])]]);
    let sections = vec![vec![dee], vec![polygon(&roof)]];
    let l = built("half disc", &sections, &places, &struts);
    let wide = (0..4)
        .find(|&w| matches!(l.struts.round(0, 0).rim(w), Rim::Side { side: 1, .. }))
        .expect("the half circle's wall");
    assert_eq!(l.side_faces[0][wide].len(), 1, "the half circle's wall");
    assert_eq!(census(&l), (5, 9, 6), "half disc to a triangle");
    let volume = spanned_volume(2, &l.struts, 2048, side);
    holds("half disc", &l, volume, 1e-6);
    watertight("half disc", &l);
}

/// **Three sections at v-degree 1**, the middle one giving corners to the
/// walls of both slabs: a triangle, its half turn and the triangle
/// again, two antiprisms one on the other. Six struts meet at each corner
/// of the middle section, and the walls above and below one touch there
/// alone.
#[test]
fn an_interior_section_gives_a_corner_to_both_slabs() {
    let (ends, middle) = (regular(3, 2.0, 0.0), regular(3, 2.0, 1.0 / 6.0));
    let outlines = [&ends, &middle, &ends];
    let zs = [0.0, 2.0, 3.0];
    let sections: Vec<_> = outlines.iter().map(|o| vec![polygon(o)]).collect();
    let [below, above] = ANTIPRISM;
    let struts = vertex_struts(&[&[below, above, below]]);
    let l = built("interior", &sections, &stacked_at(&zs), &struts);
    assert_eq!(census(&l), (9, 21, 14), "interior: 12 walls and 9 rims");
    let volume = spanned_volume(3, &l.struts, 1, |i, _, k, t| {
        along(outlines[i], zs[i], k, t)
    });
    holds("interior", &l, volume, 1e-9);
    watertight("interior", &l);
}

/// **The walls build at an enclosure scalar as at `f64`**: the antiprism
/// at `Interval`, each corner one stored point of the walls beside it.
/// **At a dual the loft refuses its finish**, as every loft with a
/// collapsed side does there: a dual has no identity channel to read the
/// corner's row by
/// (`work/splinewall/a-spline-walls-collapsed-side-is-not-read-at-a-dual.md`).
/// The refusal is pinned so the row goes red when that lands. Once it
/// does, ask here that the loft builds.
#[test]
fn a_wall_comes_to_a_corner_at_every_scalar() {
    use geom_core::{Dual, Interval};
    let sections = [
        vec![polygon(&regular(3, 2.0, 0.0))],
        vec![polygon(&regular(3, 2.0, 1.0 / 6.0))],
    ];
    let places = stacked_at(&[0.0, 2.0]);
    let l = loft_body_construction::<Interval>(
        &lift_sections(&sections),
        &lift_places(&places, tol()),
        &vertex_struts(&[&ANTIPRISM]),
        1,
        tol(),
    )
    .unwrap_or_else(|e| panic!("Interval: the antiprism builds, got {e}"));
    let collapsed: usize = l
        .body
        .faces()
        .filter_map(|(f, _)| l.body.face_surface(f).ok())
        .map(|s| geom_brep::chart_singularity::singular_points(s).len())
        .sum();
    assert_eq!(collapsed, 6, "Interval: one collapsed side a wall");
    let dual = loft_body::<Dual<f64>>(
        &lift_sections(&sections),
        &lift_places(&places, tol()),
        &vertex_struts(&[&ANTIPRISM]),
        1,
        tol(),
    );
    match dual {
        Err(LoftError::NotFinished { findings }) => {
            assert_eq!(
                findings.as_slice().len(),
                6,
                "Dual: one finding a wall, {findings:?}"
            );
        }
        other => panic!("Dual: the finish refuses the walls' rows, got {other:?}"),
    }
}

/// **A refusal that says the struts have two orders names a match that
/// builds**, in both of its shapes.
#[test]
fn the_match_an_undecided_order_asks_for_builds() {
    let v = StrutEnd::Vertex;
    let half = |side| StrutEnd::Within {
        side,
        fraction: 0.5,
    };
    let loft = |sections: &[Vec<ProfileLoop<f64>>], ends: &[[StrutEnd<f64>; 2]]| {
        let struts = ends.iter().map(|e| Strut {
            loop_index: 0,
            ends: e.to_vec(),
        });
        loft_body::<f64>(
            sections,
            &stacked_at(&[0.0, 5.0]),
            &LoftMatch::Struts(struts.collect()),
            1,
            tol(),
        )
    };
    let refused = |got: Result<Lofted<f64>, LoftError>| match got {
        Err(LoftError::Skin(SkinError::Match(
            e @ MatchError::WallsUndecided { one_point, .. },
        ))) => (one_point, e.to_string()),
        other => panic!("two orders fit, got {other:?}"),
    };
    let circle = |r: f64| {
        profile::test_support::bulge_loop(vec![
            (Point2::new(r, 0.0), 1.0),
            (Point2::new(-r, 0.0), 1.0),
        ])
    };
    // Two points on each section, every pair joined.
    let circles = [vec![circle(4.0)], vec![circle(3.0)]];
    let (at, said) = refused(loft(
        &circles,
        &[[v(0), v(0)], [v(0), v(1)], [v(1), v(1)], [v(1), v(0)]],
    ));
    assert_eq!(at, None, "{said}");
    assert!(
        said.contains("end each strut at a point of its own"),
        "{said}"
    );
    let l = loft(
        &circles,
        &[[v(0), v(0)], [half(0), v(1)], [v(1), v(1)], [half(1), v(0)]],
    )
    .unwrap_or_else(|e| panic!("each strut has a point of the first circle: {e}"));
    watertight("two circles", &l);
    // One vertex on the first section.
    let one = RawLoop::new([(
        Point2::new(4.0, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 4.0,
            sweep: core::f64::consts::TAU,
        }),
    )]);
    let triangle = [(1.0, 1.7), (-2.0, 0.0), (1.0, -1.7)];
    let sections = [vec![one], vec![polygon(&triangle)]];
    let (at, said) = refused(loft(&sections, &[[v(0), v(0)], [v(0), v(1)], [v(0), v(2)]]));
    assert_eq!(at, Some(0), "{said}");
    assert!(said.contains("part way along its side"), "{said}");
    let l = loft(&sections, &[[v(0), v(0)], [half(0), v(1)], [v(0), v(2)]])
        .unwrap_or_else(|e| panic!("the circle has a second point: {e}"));
    watertight("a circle of one vertex", &l);
}

/// **A hole's walls run to corners as the outer loop's do**: a square
/// hole that ends as a triangle, in a square bar.
#[test]
fn a_holes_wall_runs_to_a_corner() {
    let bar = regular(4, 5.0, 0.0);
    let clockwise = |mut p: Vec<(f64, f64)>| {
        p.reverse();
        p
    };
    let holes = [
        clockwise(regular(4, 2.0, 0.0)),
        clockwise(regular(3, 1.0, 0.05)),
    ];
    let sections: Vec<_> = holes
        .iter()
        .map(|h| vec![polygon(&bar), polygon(h)])
        .collect();
    let struts = vertex_struts(&[
        &[(4, &[0, 1, 2, 3]), (4, &[0, 1, 2, 3])],
        &[(4, &[0, 1, 2, 3]), (3, &[0, 1, 2, 3])],
    ]);
    let l = built("hole", &sections, &stacked_at(&[0.0, 3.0]), &struts);
    assert_eq!(census(&l), (15, 23, 10), "hole: 4 + 4 walls and 2 caps");
    let volume = spanned_volume(2, &l.struts, 1, |i, l, k, t| {
        along(if l == 0 { &bar } else { &holes[i] }, 3.0 * i as f64, k, t)
    });
    holds("hole", &l, volume, 1e-9);
    watertight("hole", &l);
}

/// **Two struts may be one edge across a slab and part in another**: a
/// square, a square and a pentagon, whose first side runs down to a corner
/// of the second square and on to a corner of the first. The lower slab
/// has four walls and the upper five.
#[test]
fn struts_that_join_in_one_slab_part_in_another() {
    let (square, pentagon) = (regular(4, 3.0, 0.0), regular(5, 2.0, 0.02));
    let outlines = [&square, &square, &pentagon];
    let twice: (usize, &[usize]) = (4, &[0, 1, 2, 2, 3]);
    let struts = vertex_struts(&[&[twice, twice, (5, &[0, 1, 2, 3, 4])]]);
    for upside_down in [false, true] {
        let what = format!("upside down {upside_down}");
        let mut order = [0, 1, 2];
        let mut struts = struts.clone();
        if upside_down {
            order.reverse();
            if let LoftMatch::Struts(list) = &mut struts {
                list.iter_mut().for_each(|s| s.ends.reverse());
            }
        }
        let sections: Vec<_> = order.map(|i| vec![polygon(outlines[i])]).to_vec();
        let l = built(&what, &sections, &stacked_at(&[0.0, 1.0, 2.0]), &struts);
        // 13 vertices; three rings and nine struts; nine walls and two caps.
        assert_eq!(census(&l), (13, 22, 11), "{what}");
        let edges: Vec<usize> = (0..2)
            .map(|s| {
                l.seam_edges[0]
                    .iter()
                    .filter(|by| by[s].own().is_some())
                    .count()
            })
            .collect();
        assert_eq!(edges, if upside_down { [5, 4] } else { [4, 5] }, "{what}");
        let want = spanned_volume(3, &l.struts, 1, |i, _, k, t| {
            along(outlines[order[i]], i as f64, k, t)
        });
        holds(&what, &l, want, 1e-9);
        watertight(&what, &l);
    }
}

/// **A side may be a corner in any run of the sections**: stacks of squares
/// and triangles, a square's second side at one corner of each triangle, so in
/// every slab between two triangles that side has no wall. The square's first
/// side is a line, and then an arc, whose own wall runs through every slab.
/// Red where a slab with no wall is asked for its sides, or where it is not
/// written in as many pieces as the slabs beside it.
#[test]
fn a_side_is_a_corner_in_any_run_of_the_sections() {
    let turn = 1.0_f64;
    let square = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let triangle = [(-1.0, -1.0), (1.0, 0.0), (-1.0, 1.0)];
    let radius = 1.0 / (0.5 * turn).sin();
    for bulge in [0.0, (0.25 * turn).tan()] {
        for stack in [
            "QTT", "TTQ", "TQT", "QTQ", "QTTT", "TTTQ", "QTTQ", "TQTT", "TTQT",
        ] {
            let what = format!("{stack}, bulge {bulge}");
            // Each section a little smaller than the one below it.
            let round: Vec<(bool, f64)> = (stack.chars().enumerate())
                .map(|(i, c)| (c == 'Q', 1.0 - 0.1 * i as f64))
                .collect();
            let sections: Vec<_> = round
                .iter()
                .map(|&(four, r)| {
                    let points: &[(f64, f64)] = if four { &square } else { &triangle };
                    let corner = |(k, &(x, y)): (usize, &(f64, f64))| {
                        let b = if four && k == 0 { bulge } else { 0.0 };
                        (Point2::new(r * x, r * y), b)
                    };
                    vec![bulge_loop(points.iter().enumerate().map(corner).collect())]
                })
                .collect();
            let zs: Vec<f64> = (0..round.len()).map(|i| i as f64).collect();
            let ends = |four: bool| -> (usize, &[usize]) {
                if four {
                    (4, &[0, 1, 2, 3])
                } else {
                    (3, &[0, 1, 1, 2])
                }
            };
            let through: Vec<_> = round.iter().map(|&(four, _)| ends(four)).collect();
            let l = built(
                &what,
                &sections,
                &stacked_at(&zs),
                &vertex_struts(&[&through]),
            );
            let arcs = if bulge > 0.0 { 512 } else { 1 };
            let want = spanned_volume(round.len(), &l.struts, arcs, |i, _, k, t| {
                let (four, r) = round[i];
                let outline: Vec<_> = if four { &square[..] } else { &triangle[..] }
                    .iter()
                    .map(|&(x, y)| (r * x, r * y))
                    .collect();
                if !(four && k == 0 && bulge > 0.0) {
                    return along(&outline, zs[i], k, t);
                }
                // The arc below the square, at the angle its rational
                // quadratic has at `t`.
                let from_middle = 2.0 * ((2.0 * t - 1.0) * (0.25 * turn).tan()).atan();
                let (sin, cos) = from_middle.sin_cos();
                let centre = radius * (0.5 * turn).cos() - 1.0;
                Vec3::new(r * radius * sin, r * (centre - radius * cos), zs[i])
            });
            holds(&what, &l, want, if bulge > 0.0 { 1e-6 } else { 1e-9 });
            watertight(&what, &l);
            let walls: usize = round
                .windows(2)
                .map(|w| if w[0].0 || w[1].0 { 4 } else { 3 })
                .sum();
            assert_eq!(census(&l).2, walls + 2, "{what}: its walls and two caps");
        }
    }
}

/// **What refuses**: two struts that share both ends in a slab, a corner
/// under a skin of v-degree 2, and a corner that is an end of the side
/// its wall runs from.
#[test]
fn what_no_wall_can_be_built_on_refuses() {
    let square = regular(4, 3.0, 0.0);
    // The same strut written twice.
    let twice: (usize, &[usize]) = (4, &[0, 1, 2, 2, 3]);
    let two = vec![vec![polygon(&square)]; 2];
    let got = loft_body::<f64>(
        &two,
        &stacked_at(&[0.0, 1.0]),
        &vertex_struts(&[&[twice; 2]]),
        1,
        tol(),
    );
    match got {
        Err(LoftError::Skin(SkinError::Match(e))) => {
            assert_eq!(e, MatchError::StrutTwice { struts: [2, 3] });
        }
        other => panic!("a strut written twice refuses, got {other:?}"),
    }
    // Two struts that are one edge across the lower slab, and end part way
    // along a side of it, where only a strut could name the edge.
    let up = stacked_at(&[0.0, 1.0, 2.0]);
    let pentagon = regular(5, 3.0, 0.02);
    let three = vec![
        vec![polygon(&square)],
        vec![polygon(&square)],
        vec![polygon(&pentagon)],
    ];
    let half = StrutEnd::Within {
        side: 0,
        fraction: 0.5,
    };
    let v = StrutEnd::Vertex;
    let struts = LoftMatch::Struts(
        [
            [v(0), v(0), v(0)],
            [half, half, v(1)],
            [half, half, v(2)],
            [v(1), v(1), v(2)],
            [v(2), v(2), v(3)],
            [v(3), v(3), v(4)],
        ]
        .map(|ends| Strut {
            loop_index: 0,
            ends: ends.to_vec(),
        })
        .to_vec(),
    );
    let got = loft_body::<f64>(&three, &up, &struts, 1, tol());
    assert!(
        matches!(
            got,
            Err(LoftError::Skin(SkinError::StrutsShareASlab {
                wall: 1,
                slab: 0,
                ..
            }))
        ),
        "one edge for two struts refuses, got {got:?}"
    );
    // v-degree 2.
    let stack = vec![
        vec![polygon(&square)],
        vec![polygon(&square)],
        vec![polygon(&regular(3, 1.5, 0.05))],
    ];
    let square_struts: (usize, &[usize]) = (4, &[0, 1, 2, 3]);
    let struts = vertex_struts(&[&[square_struts, square_struts, (3, &[0, 1, 2, 2])]]);
    assert!(loft_body::<f64>(&stack, &up, &struts, 1, tol()).is_ok());
    let got = loft_body::<f64>(&stack, &up, &struts, 2, tol());
    assert!(
        matches!(
            got,
            Err(LoftError::Skin(SkinError::CornerRimDegree {
                wall: 2,
                section: 2,
                ..
            }))
        ),
        "v-degree 2 refuses, got {got:?}"
    );
    // The doors that build no body refuse the same match.
    let geometry = loft_geometry(&stack, &up, &struts, 2, &[0.0, 0.5, 1.0], tol());
    let parameters = loft_parameters(&stack, &up, &struts, 2, tol());
    for (door, got) in [
        ("loft_geometry", geometry.map(|_| ()).err()),
        ("loft_parameters", parameters.map(|_| ()).err()),
    ] {
        assert!(
            matches!(
                got,
                Some(SkinError::CornerRimDegree {
                    wall: 2,
                    section: 2,
                    ..
                })
            ),
            "{door} refuses as the body does, got {got:?}"
        );
    }
    assert!(loft_geometry(&stack, &up, &struts, 1, &[0.0, 0.5, 1.0], tol()).is_ok());
    // The two sections meet at corner 2 of both, where side 1 of the
    // square ends, and the wall over that side runs to that corner.
    let triangle = [(2.0, -1.0), (2.0, 1.0), (-3.0, 0.0)];
    let turned = rigid_places(
        &[
            Affine3::identity(),
            turn_about([-3.0, 0.0, 0.0], [0.0, -1.0, 0.0], 0.5),
        ],
        tol(),
    );
    let struts = vertex_struts(&[&[(4, &[0, 0, 1, 1, 2, 3]), (3, &[0, 1, 1, 2, 2, 3])]]);
    let meeting = vec![vec![polygon(&square)], vec![polygon(&triangle)]];
    let got = loft_body::<f64>(&meeting, &turned, &struts, 1, tol());
    assert!(
        matches!(
            got,
            Err(LoftError::CornerRimFlat {
                wall: 3,
                slab: 0,
                ..
            })
        ),
        "a wall flat in its section refuses, got {got:?}"
    );
}
