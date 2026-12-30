//! **A loft's walls run from strut to strut, and the match the author
//! writes says where the struts are** (`crates/sweep/README.md`, "A
//! loft's correspondence is written on the loft"): what each match
//! builds, that a side cut anywhere is still the section's own curve, and
//! what a match that does not decide the walls is told.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{Dual, Interval, Point2, Real, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::StrutEnd::{Vertex, Within};
use sweep::test_support::{square_to_round_volume, stacked_at};
use sweep::{
    LoftError, LoftGeometry, LoftMatch, MatchError, SkinError, Strut, StrutEnd, loft_body,
    loft_geometry,
};
use topo::{ValidationError, WedgeCheck};

type Section = Vec<ProfileLoop<f64>>;

fn polygon(pts: &[(f64, f64)]) -> ProfileLoop<f64> {
    ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)))
}

/// A 20 × 10 rectangle from its lower-left corner.
fn rectangle() -> ProfileLoop<f64> {
    polygon(&[(-10.0, -5.0), (10.0, -5.0), (10.0, 5.0), (-10.0, 5.0)])
}

/// A circle about the origin: two half turns, from `(r, 0)` over the top
/// and back.
fn circle(r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(r, 0.0), 1.0),
        (Point2::new(-r, 0.0), 1.0),
    ])
}

/// Two arcs that meet at two corners: no circle.
fn lens() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-4.0, 0.0), 0.5),
        (Point2::new(4.0, 0.0), 0.5),
    ])
}

fn at<T: Real>(side: usize, fraction: T) -> StrutEnd<T> {
    Within { side, fraction }
}

/// The outer loop's struts.
fn struts<T: Real>(ends: &[&[StrutEnd<T>]]) -> LoftMatch<T> {
    LoftMatch::Struts(
        ends.iter()
            .map(|ends| Strut {
                loop_index: 0,
                ends: ends.to_vec(),
            })
            .collect(),
    )
}

/// The struts from [`rectangle`] to [`circle`]: each corner to the middle
/// of its quarter, and each end of the circle's level diameter to the
/// middle of the side that faces it.
fn square_to_round() -> LoftMatch<f64> {
    struts(&[
        &[Vertex(0), at(1, 0.25)],
        &[Vertex(1), at(1, 0.75)],
        &[at(1, 0.5), Vertex(0)],
        &[Vertex(2), at(0, 0.25)],
        &[Vertex(3), at(0, 0.75)],
        &[at(3, 0.5), Vertex(1)],
    ])
}

fn geometry(sections: &[Section], matching: &LoftMatch<f64>) -> LoftGeometry {
    let k = sections.len();
    let z: Vec<f64> = (0u8..).take(k).map(|i| 10.0 * f64::from(i)).collect();
    let gaps = z[k - 1];
    let params: Vec<f64> = z.iter().map(|z| z / gaps).collect();
    loft_geometry(
        sections,
        &stacked_at(&z),
        matching,
        k - 1,
        &params,
        Tol::witness(),
    )
    .expect("the match decides the walls")
}

/// The refusal of a loft through `sections` ten apart.
fn refused(sections: &[Section], matching: &LoftMatch<f64>) -> MatchError {
    let z: Vec<f64> = (0u8..)
        .take(sections.len())
        .map(|k| 10.0 * f64::from(k))
        .collect();
    match loft_body::<f64>(sections, &stacked_at(&z), matching, 1, Tol::witness()) {
        Err(LoftError::Skin(SkinError::Match(e))) => e,
        other => panic!("expected the match's refusal, got {:?}", other.map(|_| ())),
    }
}

/// **A rectangle lofts to a circle**, the loft everyone tries first, and
/// encloses the volume its definition has.
#[test]
fn a_rectangle_lofts_to_a_circle() {
    let tol = Tol::witness();
    let lofted = loft_body::<f64>(
        &[vec![rectangle()], vec![circle(5.0)]],
        &stacked_at(&[0.0, 10.0]),
        &square_to_round(),
        1,
        tol,
    )
    .expect("a rectangle lofts to a circle");
    let walls: Vec<usize> = lofted.side_faces[0].iter().map(Vec::len).collect();
    assert_eq!(walls, [1; 6], "one wall from each strut to the next");
    let m = topo::mass_properties(
        &topo::test_support::finished("the square to round", lofted.body, tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .expect("mass properties");
    let want = square_to_round_volume(5.0, 10.0);
    assert!(
        (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9 * want,
        "volume {} ± {} against {want}",
        m.enclosure.volume,
        m.enclosure.volume_pad
    );
}

/// **A cut at any fraction of a line or an arc leaves the section's own
/// curve on both sides of it**: every wall's rims lie on the sections,
/// and meet at the point the fraction names by arc length.
#[test]
fn a_cut_side_is_still_the_sections_curve() {
    let (f, g) = (0.371, 0.113);
    let loft = geometry(
        &[vec![rectangle()], vec![circle(5.0)]],
        &struts(&[
            &[Vertex(0), at(1, g)],
            &[Vertex(1), at(1, 0.9)],
            &[at(1, f), Vertex(0)],
            &[Vertex(2), at(0, f)],
            &[Vertex(3), at(0, 0.8)],
            &[at(3, f), Vertex(1)],
        ]),
    );
    let walls = &loft.walls[0];
    assert_eq!(walls.len(), 6);
    for (k, wall) in walls.iter().enumerate() {
        let next = &walls[(k + 1) % walls.len()];
        for v in [0.0, 1.0] {
            let (end, start) = (wall.eval(1.0, v), next.eval(0.0, v));
            assert!((end - start).norm() < 1e-13, "{k}: {end:?} and {start:?}");
        }
        for i in 0..=16 {
            let u = f64::from(i) / 16.0;
            let (low, high) = (wall.eval(u, 0.0), wall.eval(u, 1.0));
            let off = (low.x.abs() - 10.0).max(low.y.abs() - 5.0);
            assert!(off.abs() < 1e-13, "wall {k} at {u}: {low:?}");
            assert!(
                (high.x.hypot(high.y) - 5.0).abs() < 1e-13,
                "wall {k} at {u}: {high:?}"
            );
        }
    }
    let turned = |angle: f64| (5.0 * angle.cos(), 5.0 * angle.sin());
    let pi = core::f64::consts::PI;
    // Struts in their order round the rectangle: 0, 1, the right side's,
    // 2, 3, the left side's.
    let want = [
        ((-10.0, -5.0), turned(pi * (1.0 + g))),
        ((10.0, -5.0), turned(pi * 1.9)),
        ((10.0, -5.0 + 10.0 * f), (5.0, 0.0)),
        ((10.0, 5.0), turned(pi * f)),
        ((-10.0, 5.0), turned(pi * 0.8)),
        ((-10.0, 5.0 - 10.0 * f), (-5.0, 0.0)),
    ];
    for (k, (low, high)) in want.into_iter().enumerate() {
        for (v, (x, y)) in [(0.0, low), (1.0, high)] {
            let p = walls[k].eval(0.0, v);
            assert!(
                (p.x - x).hypot(p.y - y) < 1e-13,
                "strut {k} at {v}: {p:?} and not ({x}, {y})"
            );
        }
    }
}

/// Every wall's control points and weights.
fn nets(loft: &LoftGeometry) -> Vec<(Vec<[f64; 3]>, Vec<f64>)> {
    loft.walls
        .iter()
        .flatten()
        .map(|w| {
            (
                w.control().iter().map(|p| [p.x, p.y, p.z]).collect(),
                w.weights().to_vec(),
            )
        })
        .collect()
}

/// **The list says which struts there are, and its order nothing**, and
/// struts written through the vertices are `in_order`.
#[test]
fn the_order_of_the_list_moves_nothing() {
    let sections = [vec![rectangle()], vec![circle(5.0)]];
    let LoftMatch::Struts(written) = square_to_round() else {
        unreachable!()
    };
    let turned: Vec<_> = [4, 2, 0, 5, 3, 1]
        .into_iter()
        .map(|i| written[i].clone())
        .collect();
    let want = nets(&geometry(&sections, &square_to_round()));
    assert_eq!(want, nets(&geometry(&sections, &LoftMatch::Struts(turned))));

    let square = vec![polygon(&[
        (-4.0, -3.0),
        (4.0, -3.0),
        (4.0, 3.0),
        (-4.0, 3.0),
    ])];
    let sections = [vec![rectangle()], square.clone(), vec![rectangle()]];
    let through = |roll: usize| {
        let ends: Vec<_> = (0..4)
            .map(|k| [Vertex(k), Vertex((k + roll) % 4), Vertex(k)])
            .collect();
        struts(&ends.iter().map(<[_; 3]>::as_slice).collect::<Vec<_>>())
    };
    let in_order = nets(&geometry(&sections, &LoftMatch::InOrder));
    assert_eq!(in_order, nets(&geometry(&sections, &through(0))));
    // A strut to the next vertex on is a section started there.
    let mut corners = square[0].vertices().to_vec();
    corners.rotate_left(1);
    let rolled = [
        vec![rectangle()],
        vec![ProfileLoop::polygon(corners)],
        vec![rectangle()],
    ];
    assert_eq!(
        nets(&geometry(&sections, &through(1))),
        nets(&geometry(&rolled, &LoftMatch::InOrder))
    );
}

/// **A side cut where nothing turns builds the uncut body**: a box, a
/// hole through it, and a stretch of each cut by struts of its own. The
/// stretches of a flat side are one plane, so the loft leaves one face there.
#[test]
fn cuts_along_flat_walls_keep_the_box() {
    let hole = polygon(&[(-2.0, -2.0), (-2.0, 2.0), (2.0, 2.0), (2.0, -2.0)]);
    let sections = vec![vec![rectangle(), hole]; 3];
    let mut list = Vec::new();
    for loop_index in [1, 0] {
        for end in [
            Vertex(3),
            at(2, 0.7),
            Vertex(0),
            at(2, 0.2),
            Vertex(2),
            Vertex(1),
        ] {
            list.push(Strut {
                loop_index,
                ends: vec![end; 3],
            });
        }
    }
    let tol = Tol::witness();
    let lofted = loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 4.0, 10.0]),
        &LoftMatch::Struts(list),
        2,
        tol,
    )
    .expect("the cut box lofts");
    assert_eq!(
        lofted.side_faces.iter().map(Vec::len).collect::<Vec<_>>(),
        [6, 6]
    );
    assert_eq!(
        lofted.body.faces().count(),
        2 + 4 + 4,
        "stretches of one flat side are one face"
    );
    let m = topo::mass_properties(
        &topo::test_support::finished("the cut box", lofted.body, tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .expect("mass properties");
    let want = (200.0 - 16.0) * 10.0;
    assert!(
        (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9 * want,
        "volume {} ± {} against {want}",
        m.enclosure.volume,
        m.enclosure.volume_pad
    );
}

/// **A fraction is a value of the model**: at a dual scalar the strut's
/// point moves with it, and at an enclosure scalar the wall holds the
/// `f64` loft's.
#[test]
fn a_fraction_is_read_in_the_bodys_scalar() {
    fn seam<T: geom_core::Decide + topo::AtRestPolicy>(f: T) -> geom_core::Point3<T> {
        let n = |x: f64| T::from_f64(x);
        let quad: Vec<_> = [(-10.0, -5.0), (10.0, -5.0), (10.0, 5.0), (-10.0, 5.0)]
            .into_iter()
            .map(|(x, y)| Point2::new(n(x), n(y)))
            .collect();
        let mut five = quad.clone();
        five.insert(2, Point2::new(n(12.0), n(1.0)));
        let section = |p| vec![ProfileLoop::<T>::polygon(p)];
        let places = [
            profile::SketchPlane::xy(),
            profile::SketchPlane::xy_at(geom_core::Point3::new(n(0.0), n(0.0), n(10.0))),
        ];
        let matching = struts::<T>(&[
            &[Vertex(0), Vertex(0)],
            &[Vertex(1), Vertex(1)],
            &[at(1, f), Vertex(2)],
            &[Vertex(2), Vertex(3)],
            &[Vertex(3), Vertex(4)],
        ]);
        let built = sweep::test_support::loft_body_construction::<T>(
            &[section(quad), section(five)],
            &places,
            &matching,
            1,
            Tol::witness(),
        )
        .expect("the five-cornered loft builds");
        let edge = built.seam_edges[0][2][0]
            .own()
            .expect("the cut's seam")
            .first();
        let curve = built.body.edge(edge).unwrap().certified().unwrap();
        curve.carrier().eval(curve.params().0)
    }
    let p = seam(Dual::variable(0.3));
    assert!((p.y.value + 2.0).abs() < 1e-13, "{p:?}");
    assert!((p.y.deriv - 10.0).abs() < 1e-12, "{p:?}");
    let q = seam(Interval::from_f64(0.3));
    assert!(q.y.lo() <= -2.0 && -2.0 <= q.y.hi(), "{q:?}");
}

/// The kernel holds vertices and not how they were written, so its own
/// text counts them. Red where a section is numbered from zero, a hole is
/// not told from the outer loop, or the advice names no match.
#[test]
fn in_order_says_the_counts_it_cannot_join() {
    let rect = || vec![rectangle()];
    let holed = |hole| vec![rectangle(), hole];
    let triangle = |s: f64| polygon(&[(-s, -s), (s, -s), (0.0, s)]);
    for (sections, says) in [
        (
            vec![rect(), vec![circle(5.0)]],
            "section 1's loop 1 has 4 vertices and section 2's loop 1 has 2",
        ),
        (
            vec![vec![lens()], rect()],
            "section 1's loop 1 has 2 vertices and section 2's loop 1 has 4",
        ),
        (
            vec![rect(), rect(), vec![triangle(4.0)]],
            "section 1's loop 1 has 4 vertices and section 3's loop 1 has 3",
        ),
        (
            vec![holed(circle(2.0)), holed(triangle(1.0))],
            "section 1's loop 2 has 2 vertices and section 2's loop 2 has 3",
        ),
    ] {
        assert_eq!(
            refused(&sections, &LoftMatch::InOrder).to_string(),
            format!(
                "the match `in_order` joins the vertices of a loft's sections one to one, but \
                 {says}. Recourse: match them with `wrap`, where they face the same way, or with \
                 `struts`, one through every vertex of each, ending part way along a side where \
                 the other has no vertex to join"
            )
        );
    }
    for matching in [LoftMatch::InOrder, square_to_round()] {
        assert_eq!(
            refused(&[holed(circle(2.0)), rect()], &matching).to_string(),
            "a loft joins its sections loop by loop, but section 1 has 2 loops and section 2 has \
             1. Recourse: give both the same number of loops"
        );
    }
    // An outline that bends inward is not offered `wrap`.
    let ell = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 2.0),
        (2.0, 2.0),
        (2.0, 4.0),
        (0.0, 4.0),
    ];
    let said = refused(&[rect(), vec![polygon(&ell)]], &LoftMatch::InOrder).to_string();
    assert!(
        !said.contains("wrap") && said.contains("match them with `struts`"),
        "{said}"
    );
}

/// **Struts that do not decide the walls refuse**, each for what is wrong
/// with them, and the first of them to be wrong whatever its place in the
/// list.
#[test]
fn struts_that_do_not_decide_the_walls_refuse() {
    let to_round = [vec![rectangle()], vec![circle(5.0)]];
    let LoftMatch::Struts(good) = square_to_round() else {
        unreachable!()
    };
    let with = |i: usize, section: usize, end: StrutEnd<f64>| {
        let mut list = good.clone();
        list[i].ends[section] = end;
        refused(&to_round, &LoftMatch::Struts(list))
    };
    let without = |i: usize| {
        let mut list = good.clone();
        list.remove(i);
        refused(&to_round, &LoftMatch::Struts(list))
    };
    let loop_index = 0;
    for (i, section, vertex) in [(3, 0, 2), (2, 1, 0), (5, 1, 1)] {
        assert_eq!(
            without(i),
            MatchError::VertexWithoutStrut {
                section,
                loop_index,
                vertex
            }
        );
    }
    assert_eq!(
        refused(&to_round, &LoftMatch::Struts(Vec::new())),
        MatchError::VertexWithoutStrut {
            section: 0,
            loop_index,
            vertex: 0
        }
    );
    let eps = Tol::witness().eps();
    // The side is half the circle, `5π` long, so the last is a tenth of ε
    // along it.
    let hair = 0.1 * eps / (5.0 * core::f64::consts::PI);
    for fraction in [0.0, 1.0, -0.5, 1.5, hair] {
        assert_eq!(
            with(3, 1, at(0, fraction)),
            MatchError::EndNotWithin {
                strut: 3,
                section: 1,
                loop_index,
                side: 0
            },
            "{fraction}"
        );
    }
    assert!(matches!(
        with(3, 1, at(0, 2.0 * eps / (5.0 * core::f64::consts::PI))),
        MatchError::EndUndecided {
            strut: 3,
            section: 1,
            ..
        }
    ));
    assert!(matches!(
        with(3, 1, at(0, f64::NAN)),
        MatchError::EndUndecided { strut: 3, .. }
    ));
    let mut twice = good.clone();
    twice.push(good[4].clone());
    assert_eq!(
        refused(&to_round, &LoftMatch::Struts(twice)),
        MatchError::StrutTwice {
            struts: [4, good.len()]
        }
    );
    assert!(matches!(
        with(
            4,
            1,
            at(0, 0.25 + 2.0 * eps / (5.0 * core::f64::consts::PI))
        ),
        MatchError::EndsUndecided {
            struts: [3, 4],
            section: 1,
            ..
        }
    ));
    assert_eq!(
        with(4, 1, at(0, 0.1)),
        MatchError::StrutsCross {
            struts: [2, 3],
            section: 1,
            loop_index
        }
    );
    assert_eq!(
        with(0, 0, Vertex(4)),
        MatchError::NoSuchEnd {
            strut: 0,
            section: 0,
            loop_index,
            named: 4,
            sides: 4
        }
    );
    let mut short = good.clone();
    short[1].ends.pop();
    assert_eq!(
        refused(&to_round, &LoftMatch::Struts(short)),
        MatchError::EndCount {
            strut: 1,
            ends: 1,
            sections: 2
        }
    );
    let mut astray = good.clone();
    astray[2].loop_index = 1;
    assert_eq!(
        refused(&to_round, &LoftMatch::Struts(astray)),
        MatchError::NoSuchLoop {
            strut: 2,
            loop_index: 1,
            loops: 1
        }
    );
    assert_eq!(
        without(3).to_string(),
        "a loft's walls run from strut to strut and turn no corner, but vertex 3 of section 1's \
         loop 1 has no strut. Recourse: add a strut that ends there, and part way along a side \
         of each section that has no vertex to join it to"
    );
    assert_eq!(
        with(4, 1, at(0, 0.1)).to_string(),
        "strut 4 follows strut 3 round section 1's loop 1 and not round section 2's loop 1, so \
         walls between struts would cross. Recourse: end the struts in one order round every \
         section"
    );
}

/// A placement short is a refusal about placements, not a section's
/// shape.
#[test]
fn a_missing_placement_is_said_as_one() {
    let sections = vec![vec![rectangle()], vec![rectangle()]];
    match loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0]),
        &LoftMatch::InOrder,
        1,
        Tol::witness(),
    ) {
        Err(LoftError::Skin(e)) => assert_eq!(
            e.to_string(),
            "the loft was given 2 sections and 1 placement, and each section stands on one of \
             its own. Recourse: give one placement per section"
        ),
        other => panic!("expected a refusal, got {:?}", other.map(|_| ())),
    }
}

fn of_loop(loop_index: usize, ends: &[&[StrutEnd<f64>]]) -> Vec<Strut<f64>> {
    ends.iter()
        .map(|ends| Strut {
            loop_index,
            ends: ends.to_vec(),
        })
        .collect()
}

/// The body's mesh, checked closed, and the volume it encloses.
fn meshed(
    what: &str,
    sections: &[Section],
    zs: &[f64],
    matching: &LoftMatch<f64>,
    v_degree: usize,
) -> Result<f64, LoftError> {
    let tol = Tol::witness();
    let lofted = loft_body::<f64>(sections, &stacked_at(zs), matching, v_degree, tol)?;
    let mesh =
        mesh::tessellate(&lofted.body, 2e-3, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: the mesh: {e:?}"));
    Ok(mesh::validate::signed_volume(&mesh))
}

/// The volume between two polygons of as many corners `h` apart, corner
/// `k` joined to corner `k` by a straight strut: the section at height
/// `t` is the polygon of the blended corners, whose area is a quadratic
/// in `t`, so Simpson's rule is exact.
fn blended_volume(low: &[(f64, f64)], high: &[(f64, f64)], h: f64) -> f64 {
    let area = |t: f64| {
        let p: Vec<(f64, f64)> = low
            .iter()
            .zip(high)
            .map(|(a, b)| (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)))
            .collect();
        (0..p.len())
            .map(|i| {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum::<f64>()
            / 2.0
    };
    h * (area(0.0) + 4.0 * area(0.5) + area(1.0)) / 6.0
}

fn triangle() -> Vec<(f64, f64)> {
    vec![(-6.0, -4.0), (6.0, -4.0), (0.0, 7.0)]
}

fn hexagon() -> Vec<(f64, f64)> {
    (0..6)
        .map(|k| {
            let a = (f64::from(k) * 60.0 - 120.0).to_radians();
            (4.0 * a.cos(), 4.0 * a.sin())
        })
        .collect()
}

/// **A triangle lofts to a hexagon**, each corner of the triangle to
/// every other corner of the hexagon and the rest to the middles of the
/// triangle's sides, **wherever each loop starts and however the list is
/// ordered**.
#[test]
fn a_triangle_lofts_to_a_hexagon_from_any_start() {
    let (tri, hex) = (triangle(), hexagon());
    let mid = |a: (f64, f64), b: (f64, f64)| (f64::midpoint(a.0, b.0), f64::midpoint(a.1, b.1));
    // The six struts' points, round both: triangle corner k to hexagon
    // corner 2k, the middle of triangle side k to hexagon corner 2k + 1.
    let low: Vec<(f64, f64)> = (0..3)
        .flat_map(|k| [tri[k], mid(tri[k], tri[(k + 1) % 3])])
        .collect();
    let want = blended_volume(&low, &hex, 9.0);
    assert!(want > 0.0);
    for tri_start in 0..3 {
        for hex_start in 0..6 {
            for turn in [0usize, 4] {
                let mut t = tri.clone();
                t.rotate_left(tri_start);
                let mut x = hex.clone();
                x.rotate_left(hex_start);
                // Corner `k` as first written is vertex `k − start` now.
                let tv = |k: usize| (k + 3 - tri_start) % 3;
                let xv = |k: usize| (k + 6 - hex_start) % 6;
                let mut list: Vec<Strut<f64>> = (0..3)
                    .flat_map(|k| {
                        [
                            vec![Vertex(tv(k)), Vertex(xv(2 * k))],
                            vec![at(tv(k), 0.5), Vertex(xv(2 * k + 1))],
                        ]
                    })
                    .map(|ends| Strut {
                        loop_index: 0,
                        ends,
                    })
                    .collect();
                list.rotate_left(turn);
                if turn == 4 {
                    list.swap(0, 3);
                }
                let what = format!("triangle from {tri_start}, hexagon from {hex_start}");
                let got = meshed(
                    &what,
                    &[vec![polygon(&t)], vec![polygon(&x)]],
                    &[0.0, 9.0],
                    &LoftMatch::Struts(list),
                    1,
                )
                .unwrap_or_else(|e| panic!("{what}: {e}"));
                assert!(
                    (got - want).abs() < 1e-3 * want,
                    "{what}: {got} and not {want}"
                );
            }
        }
    }
}

/// A square hole written clockwise, a circle written clockwise, and the
/// struts between them: the corners to the middles of the quarters and
/// the circle's two vertices to the middles of the sides they face.
fn holed(round: bool) -> Section {
    let outer = polygon(&[(-10.0, -5.0), (10.0, -5.0), (10.0, 5.0), (-10.0, 5.0)]);
    let hole = if round {
        bulge_loop(vec![
            (Point2::new(1.5, 0.0), -1.0),
            (Point2::new(-1.5, 0.0), -1.0),
        ])
    } else {
        polygon(&[(-2.0, -2.0), (-2.0, 2.0), (2.0, 2.0), (2.0, -2.0)])
    };
    vec![outer, hole]
}

fn hole_struts(sections: &[bool]) -> LoftMatch<f64> {
    let pick = |square: StrutEnd<f64>, circle: StrutEnd<f64>| -> Vec<StrutEnd<f64>> {
        sections
            .iter()
            .map(|&round| if round { circle } else { square })
            .collect()
    };
    let mut list: Vec<Strut<f64>> = [
        pick(Vertex(0), at(0, 0.75)),
        pick(Vertex(1), at(1, 0.25)),
        pick(Vertex(2), at(1, 0.75)),
        pick(Vertex(3), at(0, 0.25)),
        pick(at(2, 0.5), Vertex(0)),
        pick(at(0, 0.5), Vertex(1)),
    ]
    .into_iter()
    .map(|ends| Strut {
        loop_index: 1,
        ends,
    })
    .collect();
    list.extend((0..4).map(|k| Strut {
        loop_index: 0,
        ends: vec![Vertex(k); sections.len()],
    }));
    LoftMatch::Struts(list)
}

/// The square-to-round of the hole's own size, as an outer loop written
/// counterclockwise.
fn plug(sections: &[bool], zs: &[f64], v_degree: usize) -> f64 {
    let shape = |round: bool| -> Section {
        vec![if round {
            bulge_loop(vec![
                (Point2::new(1.5, 0.0), 1.0),
                (Point2::new(-1.5, 0.0), 1.0),
            ])
        } else {
            polygon(&[(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)])
        }]
    };
    let pick = |square: StrutEnd<f64>, circle: StrutEnd<f64>| -> Vec<StrutEnd<f64>> {
        sections
            .iter()
            .map(|&round| if round { circle } else { square })
            .collect()
    };
    let list = [
        pick(Vertex(0), at(1, 0.25)),
        pick(Vertex(1), at(1, 0.75)),
        pick(at(1, 0.5), Vertex(0)),
        pick(Vertex(2), at(0, 0.25)),
        pick(Vertex(3), at(0, 0.75)),
        pick(at(3, 0.5), Vertex(1)),
    ]
    .into_iter()
    .map(|ends| Strut {
        loop_index: 0,
        ends,
    })
    .collect();
    let built: Vec<Section> = sections.iter().map(|&r| shape(r)).collect();
    meshed("the plug", &built, zs, &LoftMatch::Struts(list), v_degree)
        .unwrap_or_else(|e| panic!("the plug: {e}"))
}

/// **A hole that goes from square to round takes out what the same loft
/// as an outer loop puts in**, through two sections and three, at
/// v-degree 1 and 2: a hole's struts are read the way its loop is walked,
/// and the body is not inside out.
#[test]
fn a_hole_from_square_to_round_removes_its_own_loft() {
    for (sections, zs, v_degree) in [
        (vec![false, true], vec![0.0, 10.0], 1),
        (vec![false, true, false], vec![0.0, 10.0, 20.0], 1),
        (vec![false, true, false], vec![0.0, 10.0, 20.0], 2),
        (vec![true, false, true], vec![0.0, 6.0, 20.0], 2),
    ] {
        let what = format!("{sections:?} at v-degree {v_degree}");
        let built: Vec<Section> = sections.iter().map(|&r| holed(r)).collect();
        let got = match meshed(&what, &built, &zs, &hole_struts(&sections), v_degree) {
            Ok(got) => got,
            // Reported and not asserted: a seam that is a corner at one
            // section and smooth at another is the finish's to refuse.
            Err(e) if e.to_string().contains("too near to classify") => {
                eprintln!("refused: {what}: {e}");
                continue;
            }
            Err(e) => panic!("{what}: {e}"),
        };
        let block = 200.0 * zs[zs.len() - 1];
        let want = block - plug(&sections, &zs, v_degree);
        assert!(
            (got - want).abs() < 2e-4 * block,
            "{what}: {got} and not {want}"
        );
        assert!(
            got > 0.9 * (block - 16.0 * zs[zs.len() - 1]),
            "{what}: {got}"
        );
    }
}

/// A flat-bottomed disc: a chord and the 270° arc over it, from the
/// chord's right end.
fn keyhole(r: f64) -> ProfileLoop<f64> {
    let s = r * core::f64::consts::FRAC_1_SQRT_2;
    // Vertex 0 at −45°, the arc counterclockwise over the top to −135°,
    // then the chord back.
    bulge_loop(vec![
        (
            Point2::new(s, -s),
            (3.0 * core::f64::consts::PI / 8.0).tan(),
        ),
        (Point2::new(-s, -s), 0.0),
    ])
}

/// Whether a wall `width` along its shorter rim is wide enough for the
/// finish to have to read its seam with the wall beside it.
///
/// The two are cuts of one arc and meet smoothly, but the seam is read
/// like any edge's, from the walls' control points. Those are rounded in
/// their last place, `u`, which tilts a wall by about `u / width` and
/// bends it by about `u / width²`, and the bend is the larger reading of
/// a wall under a metre wide. The largest bend read over cuts from 1e-5
/// to 1.3e-3 of this arc, at five tolerances from 1.37e-12 to 1e-8, was
/// 2.6e-15 / width² (in metres, over the seam's lever arm). So a cut at
/// 1e-3 has a wall 14 mm wide that bends by 1.05e-11, which the least
/// tolerance, 1.37e-12, reads as undecided, and a cut at 0.25 has one of
/// 3.5 m whose bend is nothing. Four times the bend has to lie under the
/// tolerance here.
fn wide_enough_to_read(width: f64) -> bool {
    1e-14 < Tol::witness().eps() * width * width
}

/// **A cut of a wide arc is at the part of its length the fraction
/// says**, near the arc's ends, at and beside the joints the skin cuts it
/// at itself, and anywhere between: the seam starts there on both
/// sections, both rims stay on the circles, and the body is the uncut
/// one. Two kinds of cut may refuse, for what they are too near to. One
/// within ten times the tolerance of the arc's own end is not told from
/// it, and has no walls. One whose wall is too narrow for this tolerance
/// ([`wide_enough_to_read`]) has its walls, and either the uncut body or
/// a refusal at the finish, for how that wall meets its neighbour and for
/// nothing else.
#[test]
fn a_wide_arc_is_cut_where_the_fraction_says() {
    let sections = [vec![keyhole(5.0)], vec![keyhole(3.0)]];
    let zs = [0.0, 8.0];
    let uncut = meshed("uncut", &sections, &zs, &LoftMatch::InOrder, 1).expect("the uncut body");
    let third = 1.0 / 3.0;
    for f in [
        1e-7,
        1e-5,
        1e-3,
        0.25,
        third - 1e-9,
        third,
        third + 1e-6,
        0.5,
        0.5 + 1e-12,
        2.0 * third,
        0.999,
        1.0 - 1e-5,
    ] {
        let matching = LoftMatch::Struts(of_loop(
            0,
            &[
                &[Vertex(0), Vertex(0)],
                &[at(0, f), at(0, f)],
                &[Vertex(1), Vertex(1)],
            ],
        ));
        let geometry = loft_geometry(
            &sections,
            &stacked_at(&zs),
            &matching,
            1,
            &[0.0, 1.0],
            Tol::witness(),
        );
        // The shorter rim of the narrower wall.
        let width = 3.0 * 270.0f64.to_radians() * f.min(1.0 - f);
        let geometry = match geometry {
            Ok(g) => g,
            Err(SkinError::Match(
                e @ (MatchError::EndUndecided { .. } | MatchError::EndNotWithin { .. }),
            )) => {
                assert!(width < 10.0 * Tol::witness().eps(), "{f}: {e}");
                continue;
            }
            Err(e) => panic!("{f}: {e}"),
        };
        let angle = (-45.0f64).to_radians() + f * 270.0f64.to_radians();
        for (v, r) in [(0.0, 5.0), (1.0, 3.0)] {
            let p = geometry.walls[0][1].eval(0.0, v);
            assert!(
                (p.x - r * angle.cos()).hypot(p.y - r * angle.sin()) < 1e-12,
                "{f}: the cut at {p:?}"
            );
            for i in 0..=32 {
                let u = f64::from(i) / 32.0;
                for wall in &geometry.walls[0][..2] {
                    let q = wall.eval(u, v);
                    assert!((q.x.hypot(q.y) - r).abs() < 1e-12, "{f}: rim at {q:?}");
                }
            }
        }
        match meshed(&format!("cut at {f}"), &sections, &zs, &matching, 1) {
            Ok(got) => assert!(
                (got - uncut).abs() < 2e-4 * uncut,
                "{f}: {got} and not {uncut}"
            ),
            Err(LoftError::NotFinished { findings }) => {
                assert!(!wide_enough_to_read(width), "{f}: {findings:?}");
                // Past ten times the tolerance the rounding reads as a
                // crease that turns over between samples.
                assert!(
                    findings.as_slice().iter().all(|x| matches!(
                        x,
                        ValidationError::SliverDihedral {
                            check: WedgeCheck::Dihedral | WedgeCheck::SecondOrder,
                            ..
                        } | ValidationError::MixedDihedral { .. }
                    )),
                    "{f}: {findings:?}"
                );
            }
            Err(e) => panic!("{f}: {e}"),
        }
    }
}
