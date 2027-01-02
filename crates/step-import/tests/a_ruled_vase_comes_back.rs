//! **A ruled vase goes out as STEP and comes back**, whether or not its
//! middle section's sides turn. Where one turns from convex to concave it is
//! two edges, each a piece of a side of the wall below and of the wall
//! above, which are tangent at the vertex between.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support::stacked_at;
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
    let seams = seams.filter_map(sweep::Seam::own);
    let rims = built.rim_edges.iter().flatten().flatten().flatten();
    seams
        .chain(rims.flatten())
        .filter(|run| run.is_parted())
        .flat_map(EdgeRun::pieces)
        .collect()
}

/// The start of every section's first side.
const START: f64 = -0.75 * core::f64::consts::PI;

fn square() -> ProfileLoop<f64> {
    polygon(&[
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
    ])
}

fn hexagon(r: f64) -> ProfileLoop<f64> {
    let at = |k: u32| START + core::f64::consts::FRAC_PI_3 * f64::from(k);
    let points: Vec<_> = (0..6).map(|k| (r * at(k).cos(), r * at(k).sin())).collect();
    polygon(&points)
}

/// The vase through `rings`, a unit apart, out and back: with its edges, its
/// vertices and its volume. Answers how many pieces its turned edges are.
fn comes_back(name: &str, rings: Vec<ProfileLoop<f64>>) -> usize {
    let tol = Tol::witness();
    let sections: Vec<Section> = rings.into_iter().map(|s| vec![s]).collect();
    let heights: Vec<f64> = (0..sections.len())
        .map(|k| f64::from(u32::try_from(k).unwrap()))
        .collect();
    let built = loft_body::<f64>(
        &sections,
        &stacked_at(&heights),
        &LoftMatch::InOrder,
        1,
        tol,
    )
    .unwrap_or_else(|e| panic!("{name}: {e}"));
    let pieces = turned(&built).len();
    let body = topo::test_support::finished("a vase", built.body.into_body(), tol);
    let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol)
        .expect("it exports");
    let back = match import_step(&text, &ImportOptions::default(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(_) => panic!("{name}: one solid"),
        Err(e) => panic!("{name}: {}", e.render()),
    };
    assert_eq!(body.edges().count(), back.edges().count(), "{name}");
    assert_eq!(body.vertices().count(), back.vertices().count(), "{name}");
    let ((out, out_pad), (home, home_pad)) = (volume(&body), volume(&back));
    assert!(
        (home - out).abs() <= out_pad + home_pad,
        "{name}: {home} ± {home_pad} is {out} ± {out_pad}"
    );
    pieces
}

/// **Three sections of six corners, ruled, whose middle one's sides turn
/// between the slabs, or do not, by its size.**
#[test]
fn a_ruled_vase_whose_ring_turns_comes_back() {
    let turning = [0.5, 0.7, 0.9, 1.0, 1.1, 1.6].map(|r| {
        let rings = vec![circle(6, 1.0, START), hexagon(r), square()];
        comes_back(&format!("a hexagon of {r}"), rings) > 0
    });
    assert_eq!(turning, [false, false, false, true, true, false]);
}

/// **The sides turn the other way, and on more rings than one**: the vase
/// upside down, where each side runs from concave to convex, and one whose
/// rings turn below and above a square. A side of the hexagon comes back as
/// the ring's wall's own row, straight and unevenly weighted, and is cut where
/// a rim turns.
#[test]
fn a_vase_whose_rings_turn_the_other_way_or_twice_comes_back() {
    let ring = || circle(6, 1.0, START);
    let down = comes_back("upside down", vec![square(), hexagon(1.0), ring()]);
    assert!(down > 0, "its sides turn");
    let nearer = comes_back("a nearer ring", vec![square(), hexagon(0.95), ring()]);
    assert!(nearer > 0, "its sides turn");
    let twice = comes_back(
        "two rings",
        vec![ring(), hexagon(1.0), square(), hexagon(1.0), ring()],
    );
    assert_eq!(twice, 2 * down, "each ring turns as the one does");
}

/// **A turned ring whose own sides are arcs**: between two squares, a ring
/// of six arcs, whose slabs' walls are rational. Red if a turned side's
/// pieces come back on polynomial walls alone.
#[test]
fn a_vase_whose_turned_ring_is_of_arcs_comes_back() {
    let at = |k: u32| START + core::f64::consts::FRAC_PI_3 * f64::from(k);
    let corner = |k: u32| (Point2::new(1.1 * at(k).cos(), 1.1 * at(k).sin()), 0.06);
    let arcs = bulge_loop((0..6).map(corner).collect());
    let pieces = comes_back("a ring of arcs", vec![square(), arcs, square()]);
    assert!(pieces > 0, "its sides turn");
}
