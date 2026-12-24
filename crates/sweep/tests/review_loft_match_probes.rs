//! **Review probes of a loft's match** (`crates/sweep/README.md`, "A
//! loft's correspondence is written on the loft"): bodies whose volume
//! has a closed form or an identity the kernel's own text does not
//! supply, read off a mesh so each row is quick.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::StrutEnd::{Vertex, Within};
use sweep::test_support::stacked_at;
use sweep::{LoftError, LoftMatch, Strut, StrutEnd, loft_body, loft_geometry};

type Section = Vec<ProfileLoop<f64>>;

fn polygon(pts: &[(f64, f64)]) -> ProfileLoop<f64> {
    ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)))
}

fn at(side: usize, fraction: f64) -> StrutEnd<f64> {
    Within { side, fraction }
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

/// **A cut of a wide arc is at the part of its length the fraction
/// says**, near the arc's ends, at and beside the joints the skin cuts it
/// at itself, and anywhere between: the seam starts there on both
/// sections, both rims stay on the circles, and the body is the uncut
/// one.
#[test]
fn a_wide_arc_is_cut_where_the_fraction_says() {
    let sections = [vec![keyhole(5.0)], vec![keyhole(3.0)]];
    let zs = [0.0, 8.0];
    let uncut = meshed("uncut", &sections, &zs, &LoftMatch::InOrder, 1).expect("the uncut body");
    let third = 1.0 / 3.0;
    let mut refused = Vec::new();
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
        let geometry = match geometry {
            Ok(g) => g,
            Err(e) => {
                refused.push(format!("{f}: {e}"));
                continue;
            }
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
            Err(e) => refused.push(format!("{f} (body): {e}")),
        }
    }
    // What is reported and not asserted: which of the fractions near an
    // end the doors past the match take.
    for line in &refused {
        eprintln!("refused: {line}");
    }
    assert!(
        refused.iter().all(|r| r.starts_with("0.0000001")
            || r.starts_with("0.00001")
            || r.starts_with("0.99999")),
        "{refused:#?}"
    );
}

/// **Struts in the opposite order round one section refuse**, three or
/// more of them, and two struts swapped on a loop of two vertices are a
/// half turn the author wrote.
#[test]
fn struts_turned_the_other_way_round_refuse() {
    let tri = triangle();
    let sections = [vec![polygon(&tri)], vec![polygon(&tri)]];
    let turned = LoftMatch::Struts(of_loop(
        0,
        &[
            &[Vertex(0), Vertex(0)],
            &[Vertex(1), Vertex(2)],
            &[Vertex(2), Vertex(1)],
        ],
    ));
    match meshed("turned", &sections, &[0.0, 5.0], &turned, 1) {
        Err(LoftError::Skin(sweep::SkinError::Match(sweep::MatchError::StrutsCross {
            ..
        }))) => {}
        other => panic!("expected crossing struts, got {other:?}"),
    }
}
