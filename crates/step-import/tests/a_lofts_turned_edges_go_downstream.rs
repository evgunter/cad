//! **Lofts that a person draws, whose seams or rims turn, are bodies like
//! any other downstream**: each is meshed, goes out as STEP and comes back,
//! is cut by a rod across a turned edge, and is asked for a fillet, a
//! chamfer and a shell, which build or refuse in words that blame no defect.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support::{rectangle_to_split_circle, rigid_places, stacked_at, turn_about};
use sweep::{LoftMatch, Lofted, Section, loft_body};
use topo::{AtRestBody, EdgeKey, EdgeRun};

fn circle(n: u32, r: f64, start: f64) -> ProfileLoop<f64> {
    let step = core::f64::consts::TAU / f64::from(n);
    bulge_loop(
        (0..n)
            .map(|k| {
                let a = start + step * f64::from(k);
                (Point2::new(r * a.cos(), r * a.sin()), (step / 4.0).tan())
            })
            .collect(),
    )
}

fn polygon(points: &[(f64, f64)]) -> ProfileLoop<f64> {
    bulge_loop(
        points
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    )
}

fn volume(body: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let e = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    (e.volume, e.volume_pad)
}

/// Every parted edge's pieces.
fn turned(built: &Lofted<f64>) -> Vec<EdgeKey> {
    let seams = built.seam_edges.iter().flatten().flatten();
    let rims = built.rim_edges.iter().flatten().flatten().flatten();
    seams
        .chain(rims)
        .flatten()
        .filter(|run| run.is_parted())
        .flat_map(EdgeRun::pieces)
        .collect()
}

#[test]
fn a_persons_turned_lofts_go_downstream() {
    let tol = Tol::witness();
    let start = -0.75 * core::f64::consts::PI;
    let square = || {
        polygon(&[
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (-1.0, 1.0),
        ])
    };
    let hexagon = || {
        let at = |k: u32| start + core::f64::consts::FRAC_PI_3 * f64::from(k);
        polygon(
            &(0..6)
                .map(|k| (at(k).cos(), at(k).sin()))
                .collect::<Vec<_>>(),
        )
    };
    let vase = || -> Vec<Section> {
        [square(), circle(6, 1.0, start), hexagon()]
            .map(|s| vec![s])
            .to_vec()
    };
    let (duct, duct_places) = rectangle_to_split_circle(-30.0);
    let still = geom_core::Affine3::identity();
    let bent = |angle: f64| {
        rigid_places(
            &[still, turn_about([0.0, -1.2, 0.0], [1.0, 0.0, 0.0], angle)],
            tol,
        )
    };
    let up3 = || stacked_at(&[0.0, 1.0, 2.0]);
    let cases: Vec<(&str, Vec<Section>, Vec<profile::SketchPlane<f64>>, usize)> = vec![
        ("a duct", duct, duct_places, 1),
        (
            "a vase, ruled",
            [circle(6, 1.0, start), hexagon(), square()]
                .map(|s| vec![s])
                .to_vec(),
            up3(),
            1,
        ),
        ("a vase, smooth", vase(), up3(), 2),
        (
            "an elbow",
            vec![vec![circle(4, 1.0, 0.3)], vec![circle(4, 1.0, 0.3)]],
            bent(1.0),
            1,
        ),
        (
            "a square elbow to round",
            vec![
                vec![polygon(&[
                    (-1.0, -1.0),
                    (1.0, -1.0),
                    (1.0, 1.0),
                    (-1.0, 1.0),
                ])],
                vec![circle(4, 0.6, start + 0.9)],
            ],
            bent(0.7),
            1,
        ),
    ];
    let mut bad = Vec::new();
    for (what, sections, places, degree) in cases {
        let built = match loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, degree, tol) {
            Ok(b) => b,
            Err(e) => {
                println!("{what}: does not build: {e}");
                bad.push(what);
                continue;
            }
        };
        let pieces = turned(&built);
        let body = topo::test_support::finished(what, built.body.into_body(), tol);
        let (v, pad) = volume(&body);
        println!(
            "{what}: volume {v} ± {pad:e}, {} turned pieces",
            pieces.len()
        );
        let size = v.cbrt();
        match mesh::tessellate(&body, 0.01 * size, tol) {
            Ok(m) => {
                mesh::validate::check_mesh(&m).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let mv = mesh::validate::signed_volume(&m);
                assert!(((mv - v) / v).abs() < 0.03, "{what}: meshed {mv} of {v}");
            }
            Err(e) => println!("  mesh: {e:?}"),
        }
        let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol)
            .expect("it exports");
        match import_step(&text, &ImportOptions::default(), tol) {
            Ok(StepImport::Solid { body: back, .. }) => {
                let (bv, bp) = volume(&back);
                let cells = |b: &AtRestBody<f64>| {
                    [b.faces().count(), b.edges().count(), b.vertices().count()]
                };
                println!(
                    "  step: {:?} back as {:?}, volume off {:e}",
                    cells(&body),
                    cells(&back),
                    bv - v
                );
                assert!((bv - v).abs() <= pad + bp + 1e-9 * v, "{what}");
                assert_eq!(cells(&body), cells(&back), "{what}");
            }
            Ok(_) => panic!("{what}: one solid"),
            Err(e) => {
                println!("  step import refuses: {}", e.render());
                bad.push(what);
            }
        }
        for &edge in &pieces {
            let (a, b) = body.edge_vertices(edge).unwrap();
            let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let mid = |t: f64| at(a) + (at(b) - at(a)) * t;
            for (t, near) in [(0.0, "its start"), (0.5, "its middle"), (1.0, "its end")] {
                let c = mid(t);
                let h = 0.07 * size;
                let block = topo::test_support::brick::<f64>(
                    (c.x - h, c.x + 1.03 * h),
                    (c.y - 0.97 * h, c.y + h),
                    (c.z - 1.01 * h, c.z + h),
                    tol,
                );
                let block = topo::test_support::finished("a block", block, tol);
                let of = |r| match r {
                    Ok(topo::BooleanResult::Body(b)) => Ok(volume(&b.body).0),
                    Ok(_) => Ok(0.0),
                    Err(e) => Err::<f64, topo::BooleanError>(e),
                };
                let (cut, both) = (
                    of(topo::subtract(&body, &block, tol)),
                    of(topo::intersect(&body, &block, tol)),
                );
                match (cut, both) {
                    (Ok(c), Ok(i)) => assert!(
                        (c + i - v).abs() < 1e-6 * v,
                        "{what} {edge:?} {near}: {c} and {i} of {v}"
                    ),
                    (c, i) => println!(
                        "  block at {near} of {edge:?}: {:?} {:?}",
                        c.map_err(|e| e.to_string()),
                        i.map_err(|e| e.to_string())
                    ),
                }
            }
        }
        for (k, &edge) in pieces.iter().enumerate().take(4) {
            let fillet = sweep::blend::fillet_edges(&body, &[edge], 0.02 * size, tol).map(|_| ());
            let chamfer = sweep::blend::chamfer_edges(&body, &[edge], 0.02 * size, tol).map(|_| ());
            for (name, out) in [("fillet", fillet), ("chamfer", chamfer)] {
                match out {
                    Ok(()) => println!("  {name} of piece {k} builds"),
                    Err(e) => {
                        let text = e.to_string();
                        println!("  {name} of piece {k}: {text}");
                        if text.contains("defect") || text.contains("kernel") {
                            bad.push(what);
                        }
                    }
                }
            }
        }
        match topo::shell(&body, 0.02 * size, tol, geom_core::WorkAllowance::ONE) {
            Ok(s) => println!(
                "  shell builds, {:?}",
                volume(&topo::test_support::finished(
                    "a shell",
                    s.body.into_body(),
                    tol
                ))
            ),
            Err(e) => {
                let text = e.to_string();
                println!("  shell: {text}");
                if text.contains("defect") {
                    bad.push(what);
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
    panic!("printed");
}
