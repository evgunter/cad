//! **A loft whose first or last end is a point** (`crates/sweep/README.md`,
//! "How a loft ends"): one vertex that every wall comes to, and no cap.
//! Each body is finished, meshes watertight, and holds a volume that the
//! kernel does not compute: a third of base times height, or an integral
//! over the walls as the page states them ([`integrated`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom_core::{Affine3, Dual, Interval, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::test_support::{
    lift_places, lift_sections, loft_body_construction, rigid_places, stacked_at, turn_about,
    vertex_struts,
};
use sweep::{
    CapEnd, LoftEnd, LoftEndCell, LoftEnds, LoftError, LoftMatch, LoftPlaces, LoftSlab, Lofted,
    SkinError, Strut, StrutEnd, loft_body, loft_parameters,
};

type Outline = Vec<(f64, f64, f64)>;

fn tol() -> Tol {
    Tol::witness()
}

fn polygon(points: &[(f64, f64)]) -> Outline {
    points.iter().map(|&(x, y)| (x, y, 0.0)).collect()
}

fn square(half: f64) -> Outline {
    polygon(&[(-half, -half), (half, -half), (half, half), (-half, half)])
}

/// A circle of radius `r` about the origin, drawn as `n` arcs.
fn circle(r: f64, n: usize) -> Outline {
    let turn = TAU / n as f64;
    (0..n)
        .map(|k| {
            let (s, c) = (turn * k as f64).sin_cos();
            (r * c, r * s, (turn / 4.0).tan())
        })
        .collect()
}

fn ell() -> Outline {
    polygon(&[
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ])
}

fn stadium() -> Outline {
    vec![
        (-1.0, -1.0, 0.0),
        (1.0, -1.0, 1.0),
        (1.0, 1.0, 0.0),
        (-1.0, 1.0, 1.0),
    ]
}

/// Two shallow arcs on one chord: two walls, so that a
/// point has two edges and both lie between the same two faces, which is
/// where tier 3 asks whether the faces fold through each other.
fn lens() -> Outline {
    vec![(-1.0, 0.0, 0.3), (1.0, 0.0, 0.2)]
}

fn section(outline: &Outline) -> Vec<ProfileLoop<f64>> {
    vec![bulge_loop(
        outline
            .iter()
            .map(|&(x, y, b)| (Point2::new(x, y), b))
            .collect(),
    )]
}

/// The area `outline` bounds: its chords' polygon and each arc's segment.
fn area(outline: &Outline) -> f64 {
    (0..outline.len())
        .map(|k| {
            let ((ax, ay, b), (bx, by, _)) = (outline[k], outline[(k + 1) % outline.len()]);
            let half = 2.0 * b.atan();
            let segment = if b == 0.0 {
                0.0
            } else {
                let r = (bx - ax).hypot(by - ay) / (2.0 * half.sin());
                r * r * (half - half.sin() * half.cos())
            };
            (ax * by - ay * bx) / 2.0 + segment
        })
        .sum()
}

/// Side `k` of `outline` at `t` along it, an arc as the rational quadratic
/// it is written as.
fn along(outline: &Outline, k: usize, t: f64) -> (f64, f64) {
    let ((ax, ay, bulge), (bx, by, _)) = (outline[k], outline[(k + 1) % outline.len()]);
    // The middle pole stands off the chord by its half length times the
    // tangent of half the turn, to the right of a counterclockwise arc.
    let half = 2.0 * bulge.atan();
    let (mx, my) = (f64::midpoint(ax, bx), f64::midpoint(ay, by));
    let off = half.tan() / 2.0;
    let (px, py) = (mx + off * (by - ay), my - off * (bx - ax));
    let (u, w) = (1.0 - t, half.cos());
    let (na, nm, nb) = (u * u, 2.0 * u * t * w, t * t);
    let d = na + nm + nb;
    (
        (na * ax + nm * px + nb * bx) / d,
        (na * ay + nm * py + nb * by) / d,
    )
}

fn end(at: (f64, f64, f64)) -> LoftEnd<f64> {
    LoftEnd::Point(Point3::new(at.0, at.1, at.2))
}

fn to_point(at: (f64, f64, f64)) -> LoftEnds<f64> {
    LoftEnds {
        end: end(at),
        ..LoftEnds::default()
    }
}

fn from_point(at: (f64, f64, f64)) -> LoftEnds<f64> {
    LoftEnds {
        start: end(at),
        ..LoftEnds::default()
    }
}

fn loft(
    outlines: &[Outline],
    planes: &[SketchPlane<f64>],
    ends: LoftEnds<f64>,
    matching: &LoftMatch<f64>,
    v_degree: usize,
) -> Result<Lofted<f64>, LoftError> {
    let sections: Vec<_> = outlines.iter().map(section).collect();
    let places = LoftPlaces { planes, ends };
    loft_body::<f64>(&sections, places, matching, v_degree, tol())
}

fn built(
    what: &str,
    outlines: &[Outline],
    planes: &[SketchPlane<f64>],
    ends: LoftEnds<f64>,
    v_degree: usize,
) -> Lofted<f64> {
    loft(outlines, planes, ends, &LoftMatch::InOrder, v_degree)
        .unwrap_or_else(|e| panic!("{what}: the loft builds, got {e}"))
}

/// **What every loft with a point holds**: each point one vertex with every
/// wall at it, and one stored point of each wall's net there; no more caps
/// than outlines at the ends; a watertight mesh; and `want` for its volume,
/// within the certified half-width and a relative `slack`.
fn holds(what: &str, l: &Lofted<f64>, ends: LoftEnds<f64>, want: f64, slack: f64) {
    let body = &l.body;
    for (cell, end, last) in [(l.bottom, ends.start, false), (l.top, ends.end, true)] {
        match (cell, end) {
            (LoftEndCell::Cap(face), LoftEnd::Outline) => {
                assert!(body.face(face).is_some(), "{what}: the cap is a face");
            }
            (LoftEndCell::Point(vertex), LoftEnd::Point(at)) => {
                let stored = body
                    .get_point(body.get_vertex(vertex).unwrap().point)
                    .unwrap();
                assert!(stored.same_bits(at), "{what}: the vertex");
                for walls in l.side_faces[0].iter().flatten() {
                    let slab = if last { walls.last() } else { walls.first() };
                    let wall = slab.copied().flatten().expect("a wall at the point");
                    let Ok(geom::Surface::Nurbs(net)) = body.face_surface(wall) else {
                        panic!("{what}: a loft's wall is a net")
                    };
                    let (nu, nv) = net.control_counts();
                    let row = if last { nv - 1 } else { 0 };
                    for iu in 0..nu {
                        let pole = net.control()[iu * nv + row];
                        assert!(pole.same_bits(at), "{what}: the net's end row");
                    }
                }
            }
            (cell, end) => panic!("{what}: {end:?} is closed by {cell:?}"),
        }
    }
    let m = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{what}: measured, got {e}"))
        .enclosure;
    assert!(
        (m.volume - want).abs() <= m.volume_pad + slack * want,
        "{what}: volume {} ± {}, independent {want}",
        m.volume,
        m.volume_pad
    );
    let mesh =
        mesh::tessellate(body, 5e-2, tol()).unwrap_or_else(|e| panic!("{what}: meshes, got {e}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: watertight, got {e:?}"));
}

fn census(l: &Lofted<f64>) -> (usize, usize, usize) {
    (
        l.body.vertices().count(),
        l.body.edges().count(),
        l.body.faces().count(),
    )
}

/// **What each stop gives a wall at `v`**: the values there of the splines of
/// `degree` that are one at a stop's parameter and zero at the others', on the
/// knots that are the means of `degree` parameters in turn. With one stop more
/// than the degree they are Lagrange's.
fn through(params: &[f64], degree: usize, v: f64) -> Vec<f64> {
    let n = params.len();
    let mut knots = vec![0.0; degree + 1];
    knots.extend((1..n - degree).map(|j| {
        let mean = params[j..j + degree].iter().sum::<f64>();
        mean / degree as f64
    }));
    knots.extend(vec![1.0; degree + 1]);
    let b_splines = |t: f64| -> Vec<f64> {
        let last = (degree..n).rev().find(|&i| knots[i] <= t).unwrap();
        let mut row = vec![0.0; n + degree];
        row[last] = 1.0;
        for d in 1..=degree {
            for i in 0..n + degree - d {
                let part = |a: usize, b: usize, over: f64| {
                    let width = knots[b] - knots[a];
                    if width > 0.0 { over / width } else { 0.0 }
                };
                row[i] = part(i, i + d, t - knots[i]) * row[i]
                    + part(i + 1, i + d + 1, knots[i + d + 1] - t) * row[i + 1];
            }
        }
        row.truncate(n);
        row
    };
    // `x · M = b`, where row `k` of `M` is the splines at stop `k`: by columns,
    // `Mᵀ x = b`, eliminated.
    let at_stops: Vec<_> = params.iter().map(|&t| b_splines(t)).collect();
    let mut rows: Vec<Vec<f64>> = (0..n)
        .map(|i| at_stops.iter().map(|row| row[i]).collect())
        .collect();
    let mut b = b_splines(v);
    for pivot in 0..n {
        let best = (pivot..n)
            .max_by(|&i, &j| rows[i][pivot].abs().total_cmp(&rows[j][pivot].abs()))
            .unwrap();
        rows.swap(pivot, best);
        b.swap(pivot, best);
        for i in (0..n).filter(|&i| i != pivot) {
            let share = rows[i][pivot] / rows[pivot][pivot];
            let taken = rows[pivot].clone();
            for (entry, taken) in rows[i].iter_mut().zip(taken) {
                *entry -= share * taken;
            }
            b[i] -= share * b[pivot];
        }
    }
    (0..n).map(|k| b[k] / rows[k][k]).collect()
}

/// **The volume of the body the page states**, by the divergence theorem
/// over `Σ L_k(v)·P_k(u)`, one wall through every stop ([`through`]), over a
/// grid, and the caps' fans. Each quad is the mean of its two triangulations.
fn integrated(
    outlines: &[Outline],
    planes: &[SketchPlane<f64>],
    ends: LoftEnds<f64>,
    params: &[f64],
    degree: usize,
) -> f64 {
    const U: usize = 200;
    const V: usize = 200;
    let basis: Vec<Vec<f64>> = (0..=V)
        .map(|j| through(params, degree, j as f64 / V as f64))
        .collect();
    let sub = |p: Point3<f64>| Vec3::new(p.x, p.y, p.z);
    let tri = |a: Vec3<f64>, b: Vec3<f64>, c: Vec3<f64>| a.dot(b.cross(c)) / 6.0;
    let mut volume = 0.0;
    for side in 0..outlines[0].len() {
        let stops = |t: f64| -> Vec<Vec3<f64>> {
            let placed = outlines.iter().zip(planes).map(|(outline, plane)| {
                let (x, y) = along(outline, side, t);
                sub(plane.placement().transform_point(Point3::new(x, y, 0.0)))
            });
            let before = ends.point(CapEnd::Start).map(sub);
            let after = ends.point(CapEnd::End).map(sub);
            before.into_iter().chain(placed).chain(after).collect()
        };
        let column = |i: usize| -> Vec<Vec3<f64>> {
            let at = stops(i as f64 / U as f64);
            (basis.iter())
                .map(|row| {
                    (at.iter().zip(row)).fold(Vec3::new(0.0, 0.0, 0.0), |sum, (&p, &share)| {
                        sum + p * share
                    })
                })
                .collect()
        };
        let mut left = column(0);
        for i in 1..=U {
            let right = column(i);
            for j in 0..V {
                let (a, b, c, d) = (left[j], right[j], right[j + 1], left[j + 1]);
                volume += (tri(a, b, c) + tri(a, c, d) + tri(a, b, d) + tri(b, c, d)) / 2.0;
            }
            for (cap, j, sign) in [(ends.start, 0, -1.0), (ends.end, V, 1.0)] {
                if matches!(cap, LoftEnd::Outline) {
                    let (outline, plane) = if j == 0 {
                        (0, 0)
                    } else {
                        (outlines.len() - 1, planes.len() - 1)
                    };
                    let (x, y, _) = outlines[outline][0];
                    let hub = sub(planes[plane]
                        .placement()
                        .transform_point(Point3::new(x, y, 0.0)));
                    volume += sign * tri(hub, left[j], right[j]);
                }
            }
            left = right;
        }
    }
    volume
}

/// **An outline and a point is the cone over the outline**, whatever the
/// outline and wherever the point stands off its plane, before it or after
/// it: a wall a side, one vertex more than the outline has, a third of base
/// times height.
#[test]
fn an_outline_and_a_point_is_the_cone_over_it() {
    let cases: [(&str, Outline, (f64, f64)); 7] = [
        ("a square, over it", square(1.0), (0.0, 0.0)),
        ("a square, off it", square(1.0), (4.0, 1.0)),
        ("an L, over it", ell(), (0.5, 0.5)),
        ("an L, off it", ell(), (5.0, 5.0)),
        ("a circle, on its axis", circle(1.0, 2), (0.0, 0.0)),
        ("a stadium, off it", stadium(), (2.5, 0.5)),
        ("a lens, off it", lens(), (1.5, 0.5)),
    ];
    for (what, outline, (x, y)) in cases {
        let h = 3.0;
        let want = area(&outline) * h / 3.0;
        for (side, ends) in [
            ("up", to_point((x, y, h))),
            ("down", from_point((x, y, -h))),
        ] {
            let what = format!("{what}, {side}");
            let l = built(
                &what,
                core::slice::from_ref(&outline),
                &stacked_at(&[0.0]),
                ends,
                1,
            );
            holds(&what, &l, ends, want, 1e-9);
            let walls = l.side_faces[0].iter().flatten().count();
            assert_eq!(census(&l), (walls + 1, 2 * walls, walls + 1), "{what}");
        }
    }
}

/// **A circle's cone off its axis**, drawn as two arcs and as four.
#[test]
fn a_circle_lofts_to_a_point_off_its_axis() {
    for n in [2, 4] {
        let ends = to_point((2.5, 0.5, 3.0));
        let what = format!("{n} arcs");
        let l = built(&what, &[circle(1.0, n)], &stacked_at(&[0.0]), ends, 1);
        holds(&what, &l, ends, PI, 1e-9);
    }
}

/// **An outline and a point is one loft whichever match is written**: in
/// order, wrapped though the outline is concave, and by a list of struts.
#[test]
fn an_outline_and_a_point_is_one_loft_under_every_match() {
    let ends = to_point((0.5, 0.5, 2.0));
    let listed = vertex_struts(&[&[(6, &[0, 1, 2, 3, 4, 5])]]);
    let nets = [LoftMatch::InOrder, LoftMatch::Wrap, listed].map(|matching| {
        let l = loft(&[ell()], &stacked_at(&[0.0]), ends, &matching, 1)
            .unwrap_or_else(|e| panic!("{matching:?}: {e}"));
        let walls = l.side_faces[0].iter().flatten().flatten().flatten();
        walls
            .map(|&f| match l.body.face_surface(f) {
                Ok(geom::Surface::Nurbs(net)) => net
                    .control()
                    .iter()
                    .map(|p| p.to_array())
                    .collect::<Vec<_>>(),
                other => panic!("a net, got {other:?}"),
            })
            .collect::<Vec<_>>()
    });
    assert_eq!(nets[0], nets[1], "wrapped");
    assert_eq!(nets[0], nets[2], "listed");
}

/// **A point at both ends**: two cones on one outline at v-degree 1, with a
/// ring between them, and at v-degree 2 one wall a side from point to point,
/// with no ring and an edge a strut.
#[test]
fn a_loft_ends_at_a_point_both_ways() {
    let ends = LoftEnds {
        start: end((0.2, 0.0, -1.0)),
        end: end((0.0, 0.3, 1.5)),
    };
    for (what, outline) in [
        ("a square", square(1.0)),
        ("a circle", circle(1.0, 2)),
        ("a lens", lens()),
    ] {
        let l = built(
            what,
            core::slice::from_ref(&outline),
            &stacked_at(&[0.0]),
            ends,
            1,
        );
        holds(what, &l, ends, area(&outline) * 2.5 / 3.0, 1e-9);
        let n = l.side_faces[0].iter().flatten().count();
        assert_eq!(census(&l), (n + 2, 3 * n, 2 * n), "{what}");

        let l = built(
            what,
            core::slice::from_ref(&outline),
            &stacked_at(&[0.0]),
            ends,
            2,
        );
        let want = integrated(&[outline], &stacked_at(&[0.0]), ends, &l.section_params, 2);
        holds(what, &l, ends, want, 1e-4);
        assert_eq!(census(&l), (2, n, n), "{what}, v-degree 2");
    }
}

/// **Outlines, then a point**: at v-degree 1 the frustum and the cone on
/// it, and at v-degree 2 one wall a side through both outlines to the
/// point, for polygons and for circles cut alike. At the loft's start it is
/// the same body turned over.
#[test]
fn a_loft_goes_through_its_outlines_to_the_point() {
    let frustum = |a: f64, b: f64, h: f64| h / 3.0 * (a + b + (a * b).sqrt());
    for (what, outlines) in [
        ("squares", [square(1.0), square(0.8)]),
        ("circles", [circle(1.0, 4), circle(0.8, 4)]),
    ] {
        let (a, b) = (area(&outlines[0]), area(&outlines[1]));
        let up = (stacked_at(&[0.0, 2.0]), to_point((0.0, 0.0, 3.0)));
        let l = built(what, &outlines, &up.0, up.1, 1);
        holds(what, &l, up.1, frustum(a, b, 2.0) + b / 3.0, 1e-9);
        let l = built(what, &outlines, &up.0, up.1, 2);
        let want = integrated(&outlines, &up.0, up.1, &l.section_params, 2);
        holds(what, &l, up.1, want, 1e-4);

        let turned: Vec<_> = outlines.iter().rev().cloned().collect();
        let down = (stacked_at(&[-2.0, 0.0]), from_point((0.0, 0.0, -3.0)));
        let l = built(what, &turned, &down.0, down.1, 2);
        holds(what, &l, down.1, want, 1e-4);
    }
    // Two knot spans along each wall, and the smooth joint of its two arcs
    // runs through both to a point off the axis.
    let outlines = [circle(1.0, 2), circle(0.9, 2), circle(0.7, 2)];
    let (planes, ends) = (stacked_at(&[0.0, 1.0, 2.0]), to_point((0.5, 0.2, 3.0)));
    let l = built("three circles", &outlines, &planes, ends, 2);
    let want = integrated(&outlines, &planes, ends, &l.section_params, 2);
    holds("three circles", &l, ends, want, 1e-4);
}

/// **A tilted outline beside the point**: the point is past the outline's
/// own plane, whatever its height over the first.
#[test]
fn a_tilted_outline_lofts_to_a_point() {
    let planes = rigid_places(
        &[
            Affine3::identity(),
            Affine3::translation(Vec3::new(0.0, 0.0, 2.0))
                * turn_about([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.4),
        ],
        tol(),
    );
    let at = Point3::new(0.5, 0.2, 3.0);
    let ends = to_point((at.x, at.y, at.z));
    let outlines = [square(1.0), square(0.5)];
    let l = built("tilted", &outlines, &planes, ends, 1);
    // The slab under the tilted square, as the page states it, and the cone.
    let slab = integrated(&outlines, &planes, LoftEnds::default(), &[0.0, 1.0], 1);
    let over = (at - planes[1].frame().origin()).dot(planes[1].normal().get());
    holds("tilted", &l, ends, slab + over / 3.0, 1e-4);
}

/// **A corner that a match leaves on the outline beside the point**: a wall
/// from the circle that comes to a rectangle's corner has no width past it,
/// so its two struts are one edge on to the point.
#[test]
fn walls_that_come_to_a_corner_go_on_to_the_point_as_one_edge() {
    let (outlines, planes) = ([circle(1.0, 4), square(0.6)], stacked_at(&[0.0, 2.0]));
    let matching = LoftMatch::Wrap;
    let ends = to_point((0.0, 0.0, 3.0));
    let l = loft(&outlines, &planes, ends, &matching, 1).unwrap_or_else(|e| panic!("{e}"));
    let capped = loft(&outlines, &planes, LoftEnds::default(), &matching, 1).unwrap();
    let (v, e, f) = census(&capped);
    // The square's cap gives way to four triangles and a vertex.
    assert_eq!(census(&l), (v + 1, e + 4, f + 3));
    assert!(l.top.point().is_some());
    let shared = l.seam_edges[0]
        .iter()
        .filter(|slabs| matches!(slabs[1], sweep::Seam::Shared(_)))
        .count();
    assert_eq!(shared + 4, l.struts.walls(0));
}

fn refused(
    outlines: &[Outline],
    planes: &[SketchPlane<f64>],
    ends: LoftEnds<f64>,
    v_degree: usize,
) -> LoftError {
    match loft(outlines, planes, ends, &LoftMatch::InOrder, v_degree) {
        Ok(_) => panic!("{ends:?} builds"),
        Err(e) => e,
    }
}

/// **A point that is not past the outline beside it refuses, and says where
/// it can go**: in the plane, on the wrong side, and in the band of it.
#[test]
fn a_point_that_is_not_past_its_outline_refuses() {
    let planes = stacked_at(&[0.0]);
    let one = [square(1.0)];
    let in_band = 0.5 * (1.0 + tol().k()) * tol().eps();
    for (up, end) in [(1.0, CapEnd::End), (-1.0, CapEnd::Start)] {
        let ends = |z: f64| match end {
            CapEnd::End => to_point((3.0, 0.0, up * z)),
            CapEnd::Start => from_point((3.0, 0.0, up * z)),
        };
        for (z, behind) in [(0.0, false), (-2.0, true)] {
            let e = refused(&one, &planes, ends(z), 1);
            assert!(
                matches!(e, LoftError::PointNotPast { end: at, section: 0, behind: b, other_end: true }
                    if (at, b) == (end, behind)),
                "{e:?}"
            );
            let said = e.to_string();
            let other = match end {
                CapEnd::Start => "make it the loft's end point",
                CapEnd::End => "make it the loft's start point",
            };
            assert_eq!(said.contains(other), behind, "{said}");
            assert!(said.contains("section 1. Recourse: "), "{said}");
        }
        let e = refused(&one, &planes, ends(in_band), 1);
        assert!(
            matches!(e, LoftError::PointUndecided { end: at, section: 0, .. } if at == end),
            "{e:?}"
        );
        assert!(e.to_string().contains("Recourse"), "{e}");
        // A little off the plane it is a body, or its finish says why not.
        let l = loft(
            &one,
            &planes,
            ends(1e4 * tol().eps()),
            &LoftMatch::InOrder,
            1,
        );
        assert!(
            matches!(
                l,
                Ok(_) | Err(LoftError::NotFinished { .. } | LoftError::TurnUndecided { .. })
            ),
            "{:?}",
            l.err()
        );
    }
    // Beside the second outline, whose loft has two ends of its own to
    // spare, the refusal offers no other end.
    let e = refused(
        &[square(1.0), square(0.5)],
        &stacked_at(&[0.0, 2.0]),
        to_point((0.0, 0.0, 1.0)),
        1,
    );
    assert!(
        matches!(
            e,
            LoftError::PointNotPast {
                section: 1,
                behind: true,
                other_end: false,
                ..
            }
        ),
        "{e:?}"
    );
    let e = refused(&one, &planes, to_point((0.0, f64::NAN, 1.0)), 1);
    assert!(
        matches!(e, LoftError::PointNotFinite { end: CapEnd::End }),
        "{e:?}"
    );
}

/// **What a loft to a point does not build says what to do instead**: a
/// hole, and at v-degree 2 or more walls whose arcs change their angle on
/// the way. And a loft of no outline is none, whatever its ends.
#[test]
fn a_loft_to_a_point_that_is_not_built_refuses() {
    let hole: Outline = square(0.3).into_iter().rev().collect();
    let sections = vec![[section(&square(1.0)), section(&hole)].concat()];
    let planes = stacked_at(&[0.0]);
    let ends = to_point((0.0, 0.0, 2.0));
    let places = LoftPlaces {
        planes: &planes,
        ends,
    };
    let e = loft_body::<f64>(&sections, places, &LoftMatch::InOrder, 1, tol()).unwrap_err();
    assert!(
        matches!(
            e,
            LoftError::Skin(SkinError::HoleBesidePoint { end: CapEnd::End })
        ),
        "{e:?}"
    );
    assert!(
        e.to_string()
            .contains("a loft of the hole to a point of its own"),
        "{e}"
    );

    let lens = |b: f64| vec![(-1.0, 0.0, b), (1.0, 0.0, b)];
    let planes = stacked_at(&[0.0, 1.0]);
    let two = [lens(0.3), lens(0.5)];
    let e = refused(&two, &planes, ends, 2);
    assert!(
        matches!(
            e,
            LoftError::Skin(SkinError::PointDegree {
                end: CapEnd::End,
                wall: 0,
                source: None
            })
        ),
        "{e:?}"
    );
    assert!(
        e.to_string().contains("Recourse: loft at v-degree 1"),
        "{e}"
    );
    loft(&two, &planes, ends, &LoftMatch::InOrder, 1).unwrap_or_else(|e| panic!("{e}"));

    let e = refused(&[], &[], ends, 1);
    assert!(
        matches!(
            e,
            LoftError::Skin(SkinError::TooFewSections { have: 0, need: 1 })
        ),
        "{e:?}"
    );
}

/// **Two struts that share a place part way along a side of the outline
/// beside the point are one edge from there on**, which neither names
/// alone, so they refuse as they do between two sections.
#[test]
fn two_struts_from_one_place_within_a_side_refuse() {
    let half = StrutEnd::Within {
        side: 0,
        fraction: 0.5,
    };
    let v = StrutEnd::Vertex;
    let triangle = polygon(&[(-1.0, -1.0), (1.0, -1.0), (0.0, 1.0)]);
    let struts = [
        [v(0), v(0)],
        [v(1), half],
        [v(2), half],
        [v(3), v(1)],
        [v(3), v(2)],
    ];
    let matching = LoftMatch::Struts(
        struts
            .map(|ends| Strut {
                loop_index: 0,
                ends: ends.to_vec(),
            })
            .to_vec(),
    );
    let ends = to_point((0.0, 0.0, 3.0));
    let e = loft(
        &[square(1.0), triangle],
        &stacked_at(&[0.0, 2.0]),
        ends,
        &matching,
        1,
    )
    .map(|_| ())
    .unwrap_err();
    assert!(
        matches!(
            e,
            LoftError::Skin(SkinError::StrutsShareASlab {
                wall: 1,
                slab: LoftSlab::Point {
                    end: CapEnd::End,
                    section: 1
                },
                ..
            })
        ),
        "{e:?}"
    );
    assert!(
        e.to_string().contains("section 2 and the loft's end point"),
        "{e}"
    );
}

/// **Arcs of one angle drawn at two sizes are one row of weights**, though
/// the rounding of their sweeps may tell them apart: the loft builds at
/// v-degree 2.
#[test]
fn arcs_of_one_angle_a_rounding_apart_go_on_to_the_point() {
    let bulge = (PI / 8.0).tan();
    let quarters = |r: f64, b: f64| -> Outline {
        [(r, 0.0), (0.0, r), (-r, 0.0), (0.0, -r)]
            .map(|(x, y)| (x, y, b))
            .to_vec()
    };
    let outlines = [
        quarters(1.0, bulge),
        quarters(0.7, bulge * (1.0 + 2.0 * f64::EPSILON)),
    ];
    let (planes, ends) = (stacked_at(&[0.0, 1.0]), to_point((0.0, 0.0, 2.0)));
    let l = built("quarters", &outlines, &planes, ends, 2);
    let want = integrated(&outlines, &planes, ends, &l.section_params, 2);
    holds("quarters", &l, ends, want, 1e-4);
}

/// **The parameters a loft puts its point and outlines at** are read before
/// it is built, one for each.
#[test]
fn a_lofts_parameters_count_its_points() {
    let sections = [section(&square(1.0)), section(&square(0.8))];
    let planes = stacked_at(&[0.0, 2.0]);
    let ends = to_point((0.0, 0.0, 3.0));
    let places = LoftPlaces {
        planes: &planes,
        ends,
    };
    let params = loft_parameters(&sections, places, &LoftMatch::InOrder, 2, tol()).unwrap();
    assert_eq!(params.len(), 3);
    let l = built("squares", &[square(1.0), square(0.8)], &planes, ends, 2);
    assert_eq!(l.section_params, params);
}

/// How many sides of a body's faces are one stored point.
fn collapsed<T: topo::AtRestPolicy>(body: &topo::Body<T>) -> usize {
    body.faces()
        .filter_map(|(k, _)| body.face_surface(k).ok())
        .map(|s| geom_brep::chart_singularity::singular_points(s).len())
        .sum()
}

/// **A loft to a point at the other scalars**: at `Interval` the body is
/// built, its walls' ends one stored point. The box about the lean of a smooth
/// joint at v-degree 2 is some 1e-12 wide, so a tolerance as small may refuse to
/// say whether it turns
/// (`work/loftmatch/a-smooth-joint-at-v-degree-2-is-not-told-at-interval-at-the-least-eps.md`).
/// At a dual it refuses its finish,
/// as every loft with a collapsed side does there
/// (`work/splinewall/a-spline-walls-collapsed-side-is-not-read-at-a-dual.md`),
/// one finding a wall; once that lands, ask here that it builds.
#[test]
fn a_loft_to_a_point_at_every_scalar() {
    fn at<T: geom_core::Real>(p: LoftEnd<f64>) -> LoftEnd<T> {
        match p {
            LoftEnd::Outline => LoftEnd::Outline,
            LoftEnd::Point(p) => LoftEnd::Point(Point3::new(
                T::from_f64(p.x),
                T::from_f64(p.y),
                T::from_f64(p.z),
            )),
        }
    }
    let both = LoftEnds {
        start: end((0.0, 0.0, -1.0)),
        end: end((0.5, 0.3, 3.0)),
    };
    let after = to_point((0.5, 0.3, 3.0));
    for (what, outlines, ends, degree) in [
        ("squares", vec![square(1.0), square(0.8)], after, 1),
        ("squares", vec![square(1.0), square(0.8)], after, 2),
        ("circles", vec![circle(1.0, 2), circle(0.8, 2)], after, 2),
        ("a square, both ways", vec![square(1.0)], both, 1),
        ("a circle, both ways", vec![circle(1.0, 2)], both, 2),
    ] {
        let what = format!("{what}, v-degree {degree}");
        let sections: Vec<_> = outlines.iter().map(section).collect();
        let planes = stacked_at(&[0.0, 2.0][..outlines.len()]);
        let f = built(&what, &outlines, &planes, ends, degree);
        let boxed = loft_body_construction::<Interval>(
            &lift_sections(&sections),
            LoftPlaces {
                planes: &lift_places(&planes, tol()),
                ends: LoftEnds {
                    start: at(ends.start),
                    end: at(ends.end),
                },
            },
            &LoftMatch::InOrder,
            degree,
            tol(),
        );
        let of_f = collapsed(&f.body);
        assert!(of_f > 0, "{what}");
        match boxed {
            Ok(boxed) => {
                assert_eq!(collapsed(&boxed.body), of_f, "{what}: the collapsed sides");
            }
            Err(LoftError::TurnUndecided { .. }) if degree == 2 && tol().eps() < 1e-11 => {}
            Err(e) => panic!("{what}: Interval, {e}"),
        }
        let dual = loft_body::<Dual<f64>>(
            &lift_sections(&sections),
            LoftPlaces {
                planes: &lift_places(&planes, tol()),
                ends: LoftEnds {
                    start: at(ends.start),
                    end: at(ends.end),
                },
            },
            &LoftMatch::InOrder,
            degree,
            tol(),
        );
        match dual {
            Err(LoftError::NotFinished { .. }) => {}
            other => panic!("{what}: a dual's finish, got {:?}", other.map(|_| ())),
        }
    }
}
