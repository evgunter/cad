//! **A loft's walls run from strut to strut, and the match the author
//! writes says where the struts are** (`crates/sweep/README.md`, "A
//! loft's correspondence is written on the loft"): what each match
//! builds, that a side cut anywhere is still the section's own curve, and
//! what a match that does not decide the walls is told.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{Dual, Interval, Point2, Real, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::StrutEnd::{Vertex, Within};
use sweep::test_support::stacked_at;
use sweep::{
    LoftError, LoftGeometry, LoftMatch, MatchError, SkinError, Strut, StrutEnd, loft_body,
    loft_geometry,
};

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

/// `8`-point Gauss–Legendre on each eighth of `[0, 1]`.
fn quadrature(f: impl Fn(f64) -> f64) -> f64 {
    const NODES: [(f64, f64); 4] = [
        (0.183_434_642_495_649_8, 0.362_683_783_378_362),
        (0.525_532_409_916_329, 0.313_706_645_877_887_3),
        (0.796_666_477_413_626_7, 0.222_381_034_453_374_48),
        (0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
    ];
    (0..8)
        .map(|i| {
            let mid = (f64::from(i) + 0.5) / 8.0;
            NODES
                .iter()
                .map(|&(x, w)| w * (f(mid + x / 16.0) + f(mid - x / 16.0)))
                .sum::<f64>()
                / 16.0
        })
        .sum()
}

/// **The volume between a 20 × 10 rectangle at `z = 0` and a circle of
/// radius `r` at `z = h`**, from the definition of the ruled walls and
/// nothing of the kernel's: each wall blends a straight run of the
/// rectangle, of weight one, with a rational-quadratic arc of the circle,
/// in homogeneous coordinates, and the divergence theorem sums them with
/// the top cap (the bottom lies through the origin).
fn square_to_round_volume(r: f64, h: f64) -> f64 {
    let deg = |a: f64| a.to_radians();
    let walls = [
        ((-10.0, -5.0), (10.0, -5.0), 225.0, 315.0),
        ((10.0, -5.0), (10.0, 0.0), 315.0, 360.0),
        ((10.0, 0.0), (10.0, 5.0), 0.0, 45.0),
        ((10.0, 5.0), (-10.0, 5.0), 45.0, 135.0),
        ((-10.0, 5.0), (-10.0, 0.0), 135.0, 180.0),
        ((-10.0, 0.0), (-10.0, -5.0), 180.0, 225.0),
    ];
    let wall = |(a, b, from, to): ((f64, f64), (f64, f64), f64, f64)| {
        let half = deg((to - from) / 2.0);
        let mid = deg(f64::midpoint(from, to));
        let on = |t: f64, rho: f64| (rho * t.cos(), rho * t.sin());
        // The arc's homogeneous control points: weights 1, cos(half), 1.
        let arc = [on(deg(from), r), on(mid, r), on(deg(to), r)];
        let weights = [1.0, half.cos(), 1.0];
        quadrature(|u| {
            let b2 = [(1.0 - u).powi(2), 2.0 * u * (1.0 - u), u * u];
            let d2 = [-2.0 * (1.0 - u), 2.0 - 4.0 * u, 2.0 * u];
            let sum = |basis: [f64; 3]| {
                let mut q = [0.0; 4];
                for i in 0..3 {
                    q[0] += basis[i] * arc[i].0;
                    q[1] += basis[i] * arc[i].1;
                    q[3] += basis[i] * weights[i];
                }
                q[2] = h * q[3];
                q
            };
            let top = sum(b2);
            let top_u = sum(d2);
            let low = [a.0 + u * (b.0 - a.0), a.1 + u * (b.1 - a.1), 0.0, 1.0];
            let low_u = [b.0 - a.0, b.1 - a.1, 0.0, 0.0];
            quadrature(|v| {
                let mix = |x: [f64; 4], y: [f64; 4]| {
                    core::array::from_fn::<f64, 4, _>(|i| (1.0 - v) * x[i] + v * y[i])
                };
                let (x, x_u) = (mix(low, top), mix(low_u, top_u));
                let x_v: [f64; 4] = core::array::from_fn(|i| top[i] - low[i]);
                let p = Vec3::new(x[0] / x[3], x[1] / x[3], x[2] / x[3]);
                let d = |dx: [f64; 4]| (Vec3::new(dx[0], dx[1], dx[2]) - p * dx[3]) / x[3];
                p.dot(d(x_u).cross(d(x_v)))
            })
        })
    };
    let cap = h * core::f64::consts::PI * r * r;
    (walls.into_iter().map(wall).sum::<f64>() + cap) / 3.0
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
    // Between the two sections' prisms, so the reference is no artefact.
    assert!(785.0 < want && want < 2000.0, "{want}");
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
/// hole through it, and a stretch of each cut by struts of its own.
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
        let edge = built.seam_edges[0][2][0].expect("the cut's seam");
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
            "section 1's loop 0 has 4 vertices and section 2's loop 0 has 2",
        ),
        (
            vec![vec![lens()], rect()],
            "section 1's loop 0 has 2 vertices and section 2's loop 0 has 4",
        ),
        (
            vec![rect(), rect(), vec![triangle(4.0)]],
            "section 1's loop 0 has 4 vertices and section 3's loop 0 has 3",
        ),
        (
            vec![holed(circle(2.0)), holed(triangle(1.0))],
            "section 1's loop 1 has 2 vertices and section 2's loop 1 has 3",
        ),
    ] {
        assert_eq!(
            refused(&sections, &LoftMatch::InOrder).to_string(),
            format!(
                "the match `in_order` joins the vertices of a loft's sections one to one, but \
                 {says}. Recourse: match them with `struts`, one through every vertex of each, \
                 ending part way along a side where the other has no vertex to join"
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
    for fraction in [0.0, 1.0, -0.5, 1.5, 1e-12] {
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
    let eps = Tol::witness().eps();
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
        "a loft's walls run from strut to strut and turn no corner, but vertex 2 of section 1's \
         loop 0 has no strut. Recourse: add a strut that ends there, and part way along a side \
         of each section that has no vertex to join it to"
    );
    assert_eq!(
        with(4, 1, at(0, 0.1)).to_string(),
        "strut 4 follows strut 3 round section 1's loop 0 and not round section 2's loop 0, so \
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
