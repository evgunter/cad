//! **The rims of a face that lays a lattice, and that lattice, divide the
//! turn about its axis as one** (`crates/mesh/README.md` `[mesh.sizing]`,
//! the paragraph that begins "A rim of a face is an edge of its
//! boundary"), read through `tessellate`.
//!
//! The bodies are the thin-torus cells of the fork that chose the rule
//! (`work/tesslane/log.md`, "Fork 12"): the torus of ring 1 about `y`, its
//! tube `r`, made of two half-tubes meeting on the rims `y = ±r` (or of
//! four quarter-tubes meeting also on the equators), less the box
//! `x > c` over `y > ylo`. A division step is a turn's eighth at a coarse
//! δ, so a rim cut at `x = c` ends `acos c` round the axis from the
//! division point at 45°.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{FRAC_PI_4, FRAC_PI_8, TAU};

use crate::common;
use common::*;
use geom::Surface;
use geom_core::{Point2, Point3, Tol};
use profile::RawLoop as _;

/// The torus of tube `r` (two half-tubes, or four quarter-tubes where
/// `quarters`) less the box `x ∈ (c, 2)`, `y ∈ (ylo, 2)`, `z ∈ (−2, 2)`.
fn torus_less(quarters: bool, r: f64, c: f64, ylo: f64) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let b4 = FRAC_PI_8.tan();
    let profile = if quarters {
        vec![
            (Point2::new(1.0, -r), b4),
            (Point2::new(1.0 - r, 0.0), b4),
            (Point2::new(1.0, r), b4),
            (Point2::new(1.0 + r, 0.0), b4),
        ]
    } else {
        vec![(Point2::new(1.0, -r), 1.0), (Point2::new(1.0, r), 1.0)]
    };
    let torus = sweep::test_support::revolved_about_y(profile, sweep::Revolution::Full, tol);
    let torus = sweep::test_support::finished("the torus", torus, tol);
    let x = sweep::test_support::finished(
        "the box",
        sweep::test_support::brick::<f64>((c, 2.0), (ylo, 2.0), (-2.0, 2.0), tol),
        tol,
    );
    topo::boolean::subtract(&torus, &x, tol)
        .unwrap_or_else(|e| panic!("r {r} c {c}: the cut torus builds: {e:?}"))
        .body()
        .expect("a body is left")
        .body
        .clone()
}

/// The one-rim cell whose rim ends `frac` of a step before the division
/// point at 45° (`inside`) or past it.
fn one_rim(r: f64, frac: f64, inside: bool) -> topo::AtRestBody<f64> {
    let off = if inside { -frac } else { frac } * FRAC_PI_4;
    torus_less(false, r, (FRAC_PI_4 + off).cos(), -2.0)
}

/// Whether the run's ε is too coarse for the boolean to cut a torus whose
/// tube is a thousandth of its ring (at ε 1e-6 it refuses the cut, a ring's
/// homing undecided): the rows on those bodies stand down there.
fn thin_tubes_unbuilt(what: &str) -> bool {
    let unbuilt = common::eps() >= 1e-6;
    if unbuilt {
        test_utils::vacuity::stood_down(
            &format!("ε = {}", common::eps()),
            &format!("the boolean does not cut a torus of tube 0.001 at this ε, so {what}"),
        );
    }
    unbuilt
}

/// Azimuth about `y`.
fn azimuth(p: Point3<f64>) -> f64 {
    p.z.atan2(p.x)
}

/// **The principle, read off a mesh as its positions give it**, about
/// the `y` axis and no other. What it calls a rim is any boundary polyline
/// of two or more points that share one `y` and one distance from the
/// axis (to 1e-9), whatever edge it is; what it calls a lattice point is
/// any point of a torus face's patch on no boundary polyline, a
/// correction's point among them. It asserts that no such point stands
/// strictly inside any rim's chord span in azimuth, and that no rim's
/// point stands strictly inside another rim's chord span, rims of every
/// face alike. A body whose correction adds a point off the lines, or
/// that holds an equal-`y` circle of the same radius that is no rim, reads
/// red here though the division holds: such rows read the rims alone.
fn holds_the_division(what: &str, body: &topo::AtRestBody<f64>, mesh: &mesh::Mesh) {
    let near = 1e-9;
    let rims: Vec<Vec<f64>> = mesh
        .boundaries
        .iter()
        .map(|b| {
            b.points
                .iter()
                .map(|&i| mesh.positions[i as usize])
                .collect::<Vec<_>>()
        })
        .filter(|pts| {
            pts.len() > 1
                && pts.iter().all(|p| (p.y - pts[0].y).abs() < near)
                && pts.iter().all(|p| {
                    let rho = p.x.hypot(p.z);
                    (rho - pts[0].x.hypot(pts[0].z)).abs() < near
                })
        })
        .map(|pts| pts.iter().map(|&p| azimuth(p)).collect())
        .collect();
    assert!(!rims.is_empty(), "{what}: the body has rims");
    let on_boundary: std::collections::HashSet<u32> = mesh
        .boundaries
        .iter()
        .flat_map(|b| b.points.iter().copied())
        .collect();
    let inside = |a: f64, lo: f64, hi: f64| {
        let span = (hi - lo).rem_euclid(TAU);
        let at = (a - lo).rem_euclid(TAU);
        at > near && at < span - near
    };
    for patch in &mesh.patches {
        if !matches!(body.face_surface(patch.face), Ok(Surface::Torus { .. })) {
            continue;
        }
        for &i in patch.triangles.iter().flatten() {
            if on_boundary.contains(&i) {
                continue;
            }
            let a = azimuth(mesh.positions[i as usize]);
            for rim in &rims {
                for w in rim.windows(2) {
                    let (lo, hi) = if (w[1] - w[0]).rem_euclid(TAU) < TAU / 2.0 {
                        (w[0], w[1])
                    } else {
                        (w[1], w[0])
                    };
                    assert!(
                        !inside(a, lo, hi),
                        "{what}: a lattice point at azimuth {a} inside the rim chord ({lo}, {hi})"
                    );
                }
            }
        }
    }
    for (k, rim) in rims.iter().enumerate() {
        for (j, other) in rims.iter().enumerate() {
            if j == k {
                continue;
            }
            for &a in other {
                for w in rim.windows(2) {
                    let (lo, hi) = if (w[1] - w[0]).rem_euclid(TAU) < TAU / 2.0 {
                        (w[0], w[1])
                    } else {
                        (w[1], w[0])
                    };
                    assert!(
                        !inside(a, lo, hi),
                        "{what}: a point of one rim at azimuth {a} inside another's chord ({lo}, {hi})"
                    );
                }
            }
        }
    }
}

/// `body` at `delta`: closed, wound, its volume within its chordal
/// deficit (`common::check_mesh_acceptance`), and the division held.
fn divided(what: &str, body: &topo::AtRestBody<f64>, delta: f64) -> mesh::Mesh {
    let mesh = check_mesh_acceptance(body, delta, None);
    holds_the_division(what, body, &mesh);
    mesh
}

fn triangles(mesh: &mesh::Mesh) -> usize {
    mesh.patches.iter().map(|p| p.triangles.len()).sum()
}

/// **The first cause: a lattice line inside a rim chord's span.** The
/// torus of tube 0.1 less the box at 0.85, which refuses `FoldedTriangle`
/// with the lattice's own columns: a node of the row beside the inner
/// rim stands under a 49° rim chord's middle, past its line. Under the
/// division no column falls inside a rim chord.
#[test]
fn a_lattice_line_inside_a_rim_chords_span_is_one_of_the_rims_lines() {
    let body = torus_less(false, 0.1, 0.85, -2.0);
    for delta in [1e9, 1.0, 0.1] {
        divided("tube 0.1 less the box at 0.85", &body, delta);
    }
}

/// **The second cause: a rim's end strictly between two lattice lines.**
/// The two-rim cell (tube 0.05, the box over `y > 0` at 0.8), whose
/// division with no end lines refuses folded: the section's end on the
/// upper rim stands between two columns. With each end a line of the run,
/// it meshes at every δ.
#[test]
fn a_rims_end_between_two_lattice_lines_is_a_line_of_its_run() {
    let body = torus_less(false, 0.05, 0.8, 0.0);
    for delta in [1e9, 1.0, 0.3, 0.1] {
        divided("tube 0.05 less the box over y > 0 at 0.8", &body, delta);
    }
}

/// **The third cause: a rim's end inside another rim's chord span.** The
/// four-quarter torus of tube 0.05 less the box over `y > 0.3r` at
/// 0.8798: the section ends on the top rim inside a chord of the equator
/// rim beside it, a fold of boundary points alone. The end is a line of
/// the run, so the equator takes a chord point there.
#[test]
fn a_rims_end_inside_another_rims_chord_span_takes_a_chord_point_there() {
    let body = torus_less(true, 0.05, 0.8798, 0.015);
    for delta in [1e9, 1.0, 0.1] {
        divided("the quarter-tube torus at 0.8798", &body, delta);
    }
}

/// **The worked case** (`[ev]` PR 9335's body): tube 0.001, the rim
/// ending 0.57° (0.0127 of a step) inside the division point at 45°.
/// Under the division alone the first attempt folds on the triangle of
/// the section's chord point, a node on the next line and the rim's
/// point on the division line; the clearance's means declines that
/// point on both rims of the run, the rim's end serving, and the body
/// meshes at 108 triangles. Neither rim keeps a chord point at 45°, and
/// the piece left, 1.0127 steps, is inside the 9/8 of a step the
/// angular cap allows.
#[test]
fn the_worked_case_declines_the_point_beside_its_rims_end_and_meshes() {
    if thin_tubes_unbuilt("this row asserts NOTHING about the worked case here") {
        return;
    }
    let body = one_rim(0.001, 0.0127, true);
    let mesh = divided("the worked case", &body, 1e9);
    assert_eq!(triangles(&mesh), 108, "main's count");
    let step = FRAC_PI_4;
    for rim in &mesh.boundaries {
        let a: Vec<f64> = rim
            .points
            .iter()
            .map(|&i| azimuth(mesh.positions[i as usize]))
            .collect();
        let on_circle = rim.points.iter().all(|&i| {
            let p = mesh.positions[i as usize];
            (p.y.abs() - 0.001).abs() < 1e-12
        });
        if !on_circle || a.len() < 3 {
            continue;
        }
        assert!(
            a.iter().all(|&x| (x.abs() - step).abs() > 1e-9),
            "no chord point at ±45°: {a:?}"
        );
        let widest = a
            .windows(2)
            .map(|w| {
                (w[1] - w[0])
                    .rem_euclid(TAU)
                    .min((w[0] - w[1]).rem_euclid(TAU))
            })
            .fold(0.0f64, f64::max);
        assert!(
            (widest / step - (1.0 + 0.0127)).abs() < 1e-9 && widest / step <= 9.0 / 8.0,
            "the widest piece, {} steps",
            widest / step
        );
    }
}

/// **The same body with its rim ending half a step from a division
/// point** refuses with the lattice's own columns (a column inside the
/// rim chord across that half step); under the division it meshes.
#[test]
fn the_worked_case_half_a_step_from_a_division_point_meshes() {
    if thin_tubes_unbuilt("this row asserts NOTHING about the half step here") {
        return;
    }
    let body = one_rim(0.001, 0.5, true);
    for delta in [1e9, 1.0] {
        divided("tube 0.001, half a step", &body, delta);
    }
}

/// **The cells that fold under the division alone**, each with its rim's
/// end inside the 45° point (the fork's five, tube 0.001 at 0.0127, 0.03
/// and 0.063 of a step, tube 0.01 at 0.04 and 0.076; the last folds at the
/// middle row, a node on the line and the section's point off it, the one
/// cell of its kind): each meshes at main's 108 triangles. The same cells
/// with the end past the point fold nowhere and mesh at 108 too.
#[test]
fn the_cells_that_fold_under_the_division_alone_mesh_at_mains_count() {
    let thin = thin_tubes_unbuilt("its three cells of that tube are not read");
    for (r, frac) in [
        (0.001, 0.0127),
        (0.001, 0.03),
        (0.001, 0.063),
        (0.01, 0.04),
        (0.01, 0.076),
    ] {
        if thin && r < 0.01 {
            continue;
        }
        for inside in [true, false] {
            let what = format!("tube {r}, {frac} of a step, inside {inside}");
            let mesh = divided(&what, &one_rim(r, frac, inside), 1e9);
            assert_eq!(triangles(&mesh), 108, "{what}");
        }
    }
}

/// **A rim's end one ulp either side of a division point, or a few
/// rounding allowances inside it, is that one line** (`division::LINE_MERGE`,
/// `division::LINE_RESOLUTION`): the window's end and the column are laid
/// once, and the body meshes.
#[test]
fn a_rims_end_an_ulp_from_a_division_point_is_one_line_with_it() {
    let at = FRAC_PI_4.cos();
    // And 0.7071067811865493, which puts the end 1.5 rounding allowances
    // inside the point, where the fold read cannot resolve the two apart.
    for c in [
        at,
        f64::from_bits(at.to_bits() - 1),
        f64::from_bits(at.to_bits() + 1),
        0.707_106_781_186_549_3,
    ] {
        let body = torus_less(false, 0.1, c, -2.0);
        divided(&format!("the end at acos({c:e})"), &body, 1e9);
    }
}

/// **The notched pipe at δ 0.005**: a pipe of walls 0.8 and 1 about `y`
/// less a box over `y > 0.5`, `x, z > 0`. Each wall's two rims run round
/// the axis and end at the notch; the run's lines are each wall's.
#[test]
fn the_notched_pipe_meshes_with_its_rims_divided_as_one() {
    let lp = profile::ProfileLoop::polygon(
        [(0.8, -2.0), (1.0, -2.0), (1.0, 2.0), (0.8, 2.0)].map(|(x, y)| Point2::new(x, y)),
    );
    let pipe = sweep::revolve(
        &validated(vec![lp]),
        axis_y(),
        sweep::Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body;
    let pipe = topo::test_support::finished("the pipe", pipe, Tol::witness());
    let notch = topo::test_support::finished(
        "the notch",
        sweep::test_support::brick::<f64>((0.0, 3.0), (0.5, 3.0), (0.0, 3.0), Tol::witness()),
        Tol::witness(),
    );
    let body = topo::boolean::subtract(&pipe, &notch, Tol::witness())
        .unwrap()
        .body()
        .expect("a body")
        .body
        .clone();
    for delta in [1e9, 0.005] {
        check_mesh_acceptance(&body, delta, None);
    }
}

/// **A sphere wedge with a latitude rim**: the wedge less the box over
/// `y > 0.5`. Its sphere face meets the pole as a
/// vertex at both ends of its `u` window and its rim spans that window,
/// where one division point alone would make #678's fan; the run's count
/// is raised past it (`division`, `repeat_columns`' shape), and the body
/// meshes.
#[test]
fn a_wedge_with_a_latitude_rim_raises_its_runs_count_off_678s_shape() {
    let tol = Tol::witness();
    for theta in [0.6, 1.0, 1.5] {
        let wedge = topo::test_support::finished("the wedge", sphere_wedge(theta), tol);
        let brick = topo::test_support::finished(
            "the brick",
            sweep::test_support::brick::<f64>((-2.0, 2.0), (-2.0, 0.5), (-2.0, 2.0), tol),
            tol,
        );
        let body = topo::boolean_op_with(
            topo::BooleanOp::Intersect,
            &wedge,
            &brick,
            topo::SweepStrategy::Realized,
            tol,
        )
        .unwrap()
        .body()
        .unwrap()
        .body
        .clone();
        for delta in [0.2, 0.05] {
            check_mesh_acceptance(&body, delta, None);
        }
    }
}

/// **A run whose faces' charts start at different angles, or wind
/// opposite ways, reads one division**: the torus of tube 0.3 (two
/// half-tubes) turned about `y`, or turned over and then turned about
/// `y`, united with the unit ball poled on `y`, less a box. The ball's
/// faces and the torus's share latitude rims, so one run holds charts
/// whose angle origins differ by the turn and, turned over, whose senses
/// differ; every rim of the run still takes its chord points on the run's
/// one set of lines, and the body meshes closed and wound.
///
/// *Breaks if* a face of a run reads the division in the run's first
/// face's chart and not through its own map (reviewer's mutant: every
/// map the identity).
#[test]
fn a_run_whose_charts_start_or_wind_differently_reads_one_division() {
    use sweep::test_support::turn_about;
    let tol = Tol::witness();
    let fin = |what: &str, b: topo::Body<f64>| sweep::test_support::finished(what, b, tol);
    let over = turn_about([0.0; 3], [1.0, 0.0, 0.0], std::f64::consts::PI);
    for (what, pose) in [
        ("turned 0.37", turn_about([0.0; 3], [0.0, 1.0, 0.0], 0.37)),
        ("turned over", over),
        (
            "turned over, then 1.1",
            turn_about([0.0; 3], [0.0, 1.0, 0.0], 1.1) * over,
        ),
    ] {
        let torus = fin(
            "the torus",
            sweep::test_support::revolved_about_y(
                vec![(Point2::new(1.0, -0.3), 1.0), (Point2::new(1.0, 0.3), 1.0)],
                sweep::Revolution::Full,
                tol,
            ),
        );
        let torus = fin(
            "the torus, posed",
            topo::transform_rigid(&torus, &geom_core::test_support::rigid(&pose, tol)).unwrap(),
        );
        let ball = fin(
            "the ball",
            sweep::test_support::ball_poled_y(1.0, geom_core::Vec3::new(0.0, 0.0, 0.0), tol),
        );
        let both = topo::union(&torus, &ball, tol)
            .unwrap()
            .body()
            .expect("a body")
            .body
            .clone();
        let notch = fin(
            "the box",
            sweep::test_support::brick::<f64>((0.55, 3.0), (-3.0, 3.0), (-3.0, 3.0), tol),
        );
        let body = topo::boolean::subtract(&both, &notch, tol)
            .unwrap()
            .body()
            .expect("a body")
            .body
            .clone();
        for delta in [1e9, 0.05] {
            // Not `divided`: at δ 0.05 the correction adds two points to a
            // torus face off the run's lines, which `holds_the_division`
            // reads as lattice points. What is read here is the rims: every
            // rim's chord points stand on the run's lines, so none stands
            // strictly inside another rim's chord.
            let mesh = check_mesh_acceptance(&body, delta, None);
            let rims: Vec<Vec<f64>> = mesh
                .boundaries
                .iter()
                .map(|b| {
                    b.points
                        .iter()
                        .map(|&i| mesh.positions[i as usize])
                        .collect::<Vec<_>>()
                })
                .filter(|pts| {
                    pts.len() > 2
                        && pts.iter().all(|p| (p.y - pts[0].y).abs() < 1e-9)
                        && pts
                            .iter()
                            .all(|p| (p.x.hypot(p.z) - pts[0].x.hypot(pts[0].z)).abs() < 1e-9)
                })
                .map(|pts| pts.iter().map(|&p| azimuth(p)).collect())
                .collect();
            assert!(rims.len() >= 2, "{what}: the run's rims");
            let mut read = 0;
            for (k, rim) in rims.iter().enumerate() {
                for (j, other) in rims.iter().enumerate() {
                    if j == k {
                        continue;
                    }
                    for &a in other {
                        for w in rim.windows(2) {
                            let (lo, hi) = if (w[1] - w[0]).rem_euclid(TAU) < TAU / 2.0 {
                                (w[0], w[1])
                            } else {
                                (w[1], w[0])
                            };
                            let span = (hi - lo).rem_euclid(TAU);
                            let at = (a - lo).rem_euclid(TAU);
                            assert!(
                                !(at > 1e-9 && at < span - 1e-9),
                                "{what} at δ {delta}: a rim's point at azimuth {a} inside another's chord ({lo}, {hi})"
                            );
                            read += 1;
                        }
                    }
                }
            }
            assert!(read > 0, "{what}: a rim read against another");
        }
    }
}

/// **Two faces of a run coaxial only within ε** (the route check's
/// reach): the torus of tube 0.3 united with the unit ball poled on `y`,
/// less a box, with the ball moved off the torus's axis, or the torus
/// tilted off the ball's, by 0.3 and 0.9 of ε. The union refuses the
/// torus tilted 0.9 of ε, at ε 1e-6, 1e-9 and 1e-12; the three bodies it
/// builds each mesh at δ 1e9 and 0.05, and none reaches the route check's
/// panic or the rate assertion (a face winding a shared rim at a rate other
/// than ±1).
#[test]
fn a_run_whose_faces_are_coaxial_only_within_eps_reaches_no_route_panic() {
    use sweep::test_support::turn_about;
    let tol = Tol::witness();
    let eps = common::eps();
    let fin = |what: &str, b: topo::Body<f64>| sweep::test_support::finished(what, b, tol);
    let mut read = 0;
    for share in [0.3, 0.9] {
        for tilt in [false, true] {
            let what = format!("{} {share} ε", if tilt { "tilted" } else { "moved" });
            let torus = fin(
                "the torus",
                sweep::test_support::revolved_about_y(
                    vec![(Point2::new(1.0, -0.3), 1.0), (Point2::new(1.0, 0.3), 1.0)],
                    sweep::Revolution::Full,
                    tol,
                ),
            );
            let torus = if tilt {
                let pose = turn_about([0.0; 3], [1.0, 0.0, 0.0], share * eps);
                fin(
                    "the torus, tilted",
                    topo::transform_rigid(&torus, &geom_core::test_support::rigid(&pose, tol))
                        .unwrap(),
                )
            } else {
                torus
            };
            let centre = if tilt { 0.0 } else { share * eps };
            let ball = fin(
                "the ball",
                sweep::test_support::ball_poled_y(1.0, geom_core::Vec3::new(centre, 0.0, 0.0), tol),
            );
            let Ok(both) = topo::union(&torus, &ball, tol) else {
                assert!(tilt && share == 0.9, "{what}: the union builds");
                continue;
            };
            let Some(both) = both.body() else { continue };
            let notch = fin(
                "the box",
                sweep::test_support::brick::<f64>((0.55, 3.0), (-3.0, 3.0), (-3.0, 3.0), tol),
            );
            let Ok(cut) = topo::boolean::subtract(&both.body, &notch, tol) else {
                panic!("{what}: the cut refuses");
            };
            let Some(cut) = cut.body() else { continue };
            for delta in [1e9, 0.05] {
                match mesh::tessellate(&cut.body, delta, tol) {
                    Ok(mesh) => {
                        mesh::validate::check_mesh(&mesh)
                            .unwrap_or_else(|e| panic!("{what} at δ {delta}: {e:?}"));
                    }
                    Err(e) => eprintln!("{what} at δ {delta}: refuses {e:?}"),
                }
                read += 1;
            }
        }
    }
    assert_eq!(read, 6, "three bodies built, at both δ");
}
