//! **Rows for a side of the mesh laid at two places of the chart**
//! (`super`): patches built by hand, so that what stands beside the
//! collapsed side is chosen. The bodies are
//! `crates/step-import/tests/a_turned_spline_wall_meshes_at_its_poles.rs`'s.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use geom::Surface;
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Point3, Tol, Vec3};
use topo::FaceKey;

use super::super::{
    AttemptMeasure, BOUNDARY_CLEARANCE, Falsification, Next, Rounds, TrimPolygon, trim_orientation,
};
use super::*;
use crate::chart_table::AnalyticRow;
use crate::sizing::{Eps, SizingTols};
use crate::tessellate::Patch;

const P: PatchVertex = PatchVertex::Shared(0);

/// A side of the unit square that is a point, and the whole chart moved so
/// that it is: the chart point of `(along, away)`, `along` the collapsed
/// side and `away` from it.
#[derive(Clone, Copy, Debug)]
enum Pole {
    V0,
    V1,
    U0,
    U1,
}

const POLES: [Pole; 4] = [Pole::V0, Pole::V1, Pole::U0, Pole::U1];

impl Pole {
    fn chart(self, along: f64, away: f64) -> (f64, f64) {
        match self {
            Self::V0 => (along, away),
            Self::V1 => (along, 1.0 - away),
            Self::U0 => (away, along),
            Self::U1 => (1.0 - away, along),
        }
    }

    /// A quarter of a dome over the parabola round `(1, 0), (1, 1), (0, 1)`,
    /// curved both ways.
    fn dome(self) -> Surface<f64> {
        let round = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let mut net = Vec::new();
        for i in 0..3 {
            for j in 0..3 {
                let (a, d) = match self {
                    Self::V0 => (i, j),
                    Self::V1 => (i, 2 - j),
                    Self::U0 => (j, i),
                    Self::U1 => (j, 2 - i),
                };
                let ((x, y), r) = (round[a], [0.0, 1.0, 1.0][d]);
                net.push(Point3::new(r * x, r * y, [1.0, 1.0, 0.0][d]));
            }
        }
        let k = || Knots::from(KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap());
        Surface::Nurbs(Arc::new(
            geom::NurbsSurface::new(k(), k(), net, vec![1.0; 9]).unwrap(),
        ))
    }
}

fn tols(delta: f64) -> SizingTols {
    let tol = Tol::witness();
    SizingTols {
        delta,
        eps: Eps::at(tol),
        band: Band::linear(tol).unwrap(),
    }
}

/// What the attempts on a hand-built patch answered, and whether the first
/// left something out.
struct Laid {
    patch: Patch,
    left_out: bool,
    /// The rounds' points, past the lattice's.
    added: usize,
    polygon: TrimPolygon,
}

/// The attempts on `surface`'s patch inside `loop_of` with `lattice` for
/// its first guess, `singular` the ids that are a singular point.
fn laid(
    surface: &Surface<f64>,
    row: &ChartRow<'_>,
    loop_of: &[(f64, f64, u32)],
    singular: &[u32],
    lattice: &[(f64, f64)],
    tol: &SizingTols,
) -> Laid {
    let sense = geom_brep::FaceSense::ALONG;
    let polygon = TrimPolygon::of_loops(loop_of, &[]);
    let mut shared = vec![Point3::new(0.0, 0.0, 0.0); loop_of.len()];
    for &(u, v, id) in loop_of {
        shared[id as usize] = surface.eval(u, v);
    }
    let singular: HashSet<u32> = singular.iter().copied().collect();
    let repeated = crate::cdt::ids_at_two_uvs(loop_of.iter().copied());
    let face = TrimmedFace {
        fk: FaceKey::default(),
        sense,
        orientation: trim_orientation(FaceKey::default(), sense, false, &polygon).unwrap(),
        metric: 1.0,
        surface,
        row,
        singular: &singular,
        polygon: &polygon,
        creases: None,
        shared: &shared,
        tol,
        runs: &[],
        clearance: BOUNDARY_CLEARANCE,
        repeated: &repeated,
    };
    let left_out = {
        let mut at = face.insert_points(lattice).unwrap();
        let sides = face.constrain_boundary(&mut at).unwrap();
        let inside = crate::region::classify_faces(&at.cdt, &sides);
        face.without_pockets(&at, &inside) != inside
    };
    let (mut rounds, mut points) = (Rounds::default(), lattice.to_vec());
    let patch = loop {
        let mut falsification = Falsification {
            worst_ratio: 0.0,
            ratio_samples: 0,
        };
        match face
            .attempt(
                &mut rounds,
                &mut points,
                &mut AttemptMeasure::fresh(),
                &mut falsification,
            )
            .unwrap()
        {
            Next::Rebuild => {}
            Next::Accept(patch) => break patch,
        }
    };
    let added = points.len() - lattice.len();
    Laid {
        patch,
        left_out,
        added,
        polygon,
    }
}

/// **The patch is a disc whose rim is its loop's**: a side of the loop has
/// one triangle, one inside has two, and none more. A side between two
/// copies is no side.
fn is_a_disc(what: &str, laid: &Laid) {
    let mut uses: BTreeMap<[PatchVertex; 2], usize> = BTreeMap::new();
    for t in &laid.patch.triangles {
        for k in 0..3 {
            *uses.entry(side(t[k], t[(k + 1) % 3])).or_default() += 1;
        }
    }
    let ids: Vec<PatchVertex> = laid
        .polygon
        .points
        .iter()
        .map(|p| PatchVertex::Shared(p.2))
        .collect();
    for i in 0..ids.len() {
        let (a, b) = (ids[i], ids[(i + 1) % ids.len()]);
        if a != b {
            assert_eq!(uses.remove(&side(a, b)), Some(1), "{what}: rim {a:?} {b:?}");
        }
    }
    for (s, n) in uses {
        assert_eq!(n, 2, "{what}: side {s:?}");
    }
}

/// The unit square with its collapsed side in `copies` pieces, and the
/// sides away from it chorded at `rows`.
fn square(pole: Pole, copies: u32, rows: &[f64]) -> Vec<(f64, f64, u32)> {
    let mut chart: Vec<(f64, f64, bool)> = Vec::new();
    for k in 0..=copies {
        chart.push((f64::from(k) / f64::from(copies), 0.0, true));
    }
    chart.extend(rows.iter().map(|&v| (1.0, v, false)));
    chart.extend([1.0, 0.75, 0.5, 0.25, 0.0].map(|u| (u, 1.0, false)));
    chart.extend(rows.iter().rev().map(|&v| (0.0, v, false)));
    // The two charts that turn the square over are walked back, so that
    // every loop is counter-clockwise.
    if matches!(pole, Pole::V1 | Pole::U0) {
        chart.reverse();
    }
    let mut next = 0;
    chart
        .into_iter()
        .map(|(along, away, singular)| {
            let (u, v) = pole.chart(along, away);
            let id = if singular {
                0
            } else {
                next += 1;
                next
            };
            (u, v, id)
        })
        .collect()
}

const ROWS: [f64; 5] = [0.0625, 0.125, 0.25, 0.5, 0.75];

/// Columns four times as far apart as the rows beside the pole.
fn lattice(pole: Pole) -> Vec<(f64, f64)> {
    ROWS.iter()
        .flat_map(|&away| [0.25, 0.5, 0.75].map(|along| pole.chart(along, away)))
        .collect()
}

/// **What two copies of a pole enclose is left out, and the patch is a
/// disc**, the pole a side of the chart at either end of `u` or of `v`.
/// Red where `without_pockets` leaves nothing out: the points on both
/// sides of a column are joined to its second node, a side of four
/// triangles.
#[test]
fn a_poles_pockets_are_left_out_on_every_side_of_the_chart() {
    let tol = tols(0.5);
    for pole in POLES {
        let surface = pole.dome();
        let Surface::Nurbs(net) = &surface else {
            unreachable!()
        };
        let grid = crate::nurbs_cert::nurbs_cell_grid(net, None, FaceKey::default()).unwrap();
        let row = ChartRow::Spline {
            grid: &grid,
            apex: None,
        };
        let laid = laid(
            &surface,
            &row,
            &square(pole, 16, &ROWS),
            &[0],
            &lattice(pole),
            &tol,
        );
        assert!(laid.left_out, "{pole:?}: a pocket stands beside a column");
        is_a_disc(&format!("{pole:?}"), &laid);
        // An ear: the pole, and the two points of a side beside it.
        for t in &laid.patch.triangles {
            let on_a_side = |ids: [PatchVertex; 3]| {
                let at = |id: PatchVertex| {
                    laid.polygon
                        .points
                        .iter()
                        .find(|p| PatchVertex::Shared(p.2) == id)
                };
                let [Some(a), Some(b)] = [at(ids[1]), at(ids[2])] else {
                    return false;
                };
                let along = |p: &(f64, f64, u32)| match pole {
                    Pole::V0 | Pole::V1 => p.0,
                    Pole::U0 | Pole::U1 => p.1,
                };
                ids[0] == P && along(a).to_bits() == along(b).to_bits()
            };
            for k in 0..3 {
                let turned = [t[k], t[(k + 1) % 3], t[(k + 2) % 3]];
                assert!(!on_a_side(turned), "{pole:?}: {t:?} lies along a side");
            }
        }
    }
}

/// **Where no pocket is read, a doubled side is divided**: a sphere's pole
/// at the two ends of its side and one column between, the shape
/// `repeat_columns` keeps off every lattice (#678), handed to the attempt.
/// Red where `doubled` answers none: the attempt's census fires.
#[test]
fn a_doubled_side_on_a_sphere_is_divided() {
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    };
    let row = ChartRow::Analytic(AnalyticRow::new(&sphere, 1.0).unwrap());
    let top = core::f64::consts::FRAC_PI_2;
    let loop_of = [(0.0, 0.2, 1), (0.8, 0.2, 2), (0.8, top, 0), (0.0, top, 0)];
    let laid = laid(
        &sphere,
        &row,
        &loop_of,
        &[0],
        &[(0.4, 1.2), (0.4, 0.7)],
        &tols(0.5),
    );
    assert!(!laid.left_out, "an analytic chart reads no pocket");
    assert!(laid.added > 0, "a point divides the side");
    is_a_disc("the sphere", &laid);
}

/// **A side of two triangles is none, one of three or four is**, each
/// given the points of its free uses, whatever order the uses come in.
#[test]
fn a_side_of_more_than_two_triangles_is_doubled() {
    let [x, y] = [PatchVertex::Local(0), PatchVertex::Shared(7)];
    assert_eq!(side(x, P), side(P, x));
    let (a, b) = ((0.25, 0.5), (0.75, 0.5));
    let two = vec![
        (side(P, x), Some(a)),
        (side(P, y), Some(b)),
        (side(x, P), Some(a)),
    ];
    assert!(doubled(two.clone()).is_empty());
    let mut four = two.clone();
    four.extend([(side(P, x), Some(b)), (side(P, x), Some(b))]);
    assert_eq!(doubled(four), [vec![a, a, b, b]]);
    // Three, one of them the boundary's own: nothing divides that one.
    let mut three = two;
    three.extend([(side(P, y), None), (side(P, y), Some(b))]);
    assert_eq!(doubled(three), [vec![b, b]]);
}
