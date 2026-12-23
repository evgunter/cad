//! **A spline face's stops carry how far its trim is read from them**
//! ([`crate::spline_stops`]), on a unit cube whose top is a spline net,
//! and on a face across a closed chart's seam.

use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Real, Tol, Vec3};

use super::Axis;
use crate::cell_region::{BoundaryStop, CellRegion, StopError, cell_region, lift_boundary};
use crate::construction::FaceSurface;
use crate::{Body, FaceKey};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The plane `z = 1` over the unit square as a biquadratic net, `x = u`,
/// `y = v`.
fn flat() -> NurbsSurface<f64> {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = [0.0, 0.5, 1.0]
        .into_iter()
        .flat_map(|x| [0.0, 0.5, 1.0].map(|y| Point3::new(x, y, 1.0)))
        .collect();
    NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap()
}

/// The unit cube under [`flat`], or that body turned, and its top face.
fn cube(turn: bool) -> (Body<f64>, FaceKey) {
    let (body, face) = crate::test_support_fixtures::cube_topped_by(flat());
    if !turn {
        return (body, face);
    }
    let motion = geom_core::RigidMotion::rotation_about_normalized_axis(
        Point3::origin(),
        Vec3::new(2.0, 3.0, 6.0).normalize(),
        0.9,
    )
    .and_then(|m| m.translated(Vec3::new(1.0, -2.0, 0.5)))
    .unwrap();
    (crate::transform_rigid(&body, &motion).unwrap(), face)
}

/// The top's net with each control point `k` moved by `by(k)` along the
/// net's own `(S_u, S_v, normal)`, its edges and their rows as they were.
fn moved(
    (mut body, face): (Body<f64>, FaceKey),
    by: impl Fn(usize) -> [f64; 3],
) -> (Body<f64>, FaceKey) {
    let net = body.face(face).unwrap().surface().unwrap();
    let jet = net.jet(0.5, 0.5);
    let axes = [jet.du, jet.dv, jet.du.cross(jet.dv)];
    let net = net.spline_chart().unwrap();
    let control = net
        .control()
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let by = by(k);
            *p + axes[0] * by[0] + axes[1] * by[1] + axes[2] * by[2]
        })
        .collect();
    let net = NurbsSurface::new(
        net.knot_values_u().clone(),
        net.knot_values_v().clone(),
        control,
        vec![1.0; 9],
    )
    .unwrap();
    // The swap drops the face's rows, which are what these rows read.
    let (rows, joints) = (body.pcurves.clone(), body.joints.clone());
    // Lifts the vouching: the chart is moved off its edges on purpose.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::New {
            surface: Surface::Nurbs(Arc::new(net)),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    (body.pcurves, body.joints) = (rows, joints);
    (body, face)
}

/// The errors of a face's stops, arcs then vertices.
fn errors(body: &Body<f64>, face: FaceKey) -> [Vec<StopError>; 2] {
    let (mut arcs, mut vertices) = (Vec::new(), Vec::new());
    for stop in lift_boundary(body, face, band()) {
        match stop {
            BoundaryStop::Arc(_, e) => arcs.push(e),
            BoundaryStop::Vertex(_, e) => vertices.push(e),
            BoundaryStop::Unreadable => panic!("the face resolves"),
        }
    }
    [arcs, vertices]
}

/// The region of the cell `1e-13` across at `(½, y)` of the top's chart.
fn region_at(body: &Body<f64>, face: FaceKey, y: f64) -> CellRegion {
    let h = 5e-14;
    let v = ((y - h).max(0.0), y + h);
    cell_region(body, face, (0.5 - h, 0.5 + h), v, band())
}

/// **Every stop of a spline top moved `δ` off its edges reads `δ`**, over
/// its plane and along it, at rest and turned, within the band and past
/// it; and a cell beside the trim is placed past that error and not
/// within it. Moved along `S_v`, the edge on `y = 0` still lies on the
/// carrier, and its image does not lie on the edge.
///
/// A cell `4ε` off the trim, inside the band, is placed where the error is
/// under `ε`, and one `¼ε` off it only where there is none. Moved `15ε` along `S_v`, the image of
/// the edge on `y = 1` stands `15ε` past it, so a cell `27ε` inside that
/// image is `12ε` off the edge: past the band and within the error, and
/// not placed.
///
/// Red where an error is the edge's distance from the carrier, a vertex's
/// is left out, the mate's row is read, or a stop is read at the band.
#[test]
fn a_spline_tops_stops_read_how_far_it_was_moved() {
    let eps = band().zero();
    for turn in [false, true] {
        for (how, by) in [("over", [0.0, 0.0, 1.0]), ("along", [0.0, 1.0, 0.0])] {
            for s in [0.0, 0.5, 2.0, 15.0] {
                let what = format!("turned {turn}, {how}, {s}ε");
                let off = s * eps;
                let (body, face) = moved(cube(turn), |_| by.map(|x| x * off));
                let [arcs, vertices] = errors(&body, face);
                assert_eq!((arcs.len(), vertices.len()), (4, 4), "{what}");
                for e in arcs.iter().chain(&vertices) {
                    assert!(
                        matches!(e, StopError::Certified(m)
                            if off * (1.0 - 1e-6) - 1e-15 <= *m && *m <= off * (1.0 + 1e-5) + 1e-13),
                        "{what}: {e:?} for {off:e}"
                    );
                }
                // What the door resolves on a trim with no error to speak of.
                let fine = 8.0 * geom_core::tolerance::ADMISSION_FLOOR;
                let near = if s == 0.0 && 0.25 * eps > fine {
                    CellRegion::Inside
                } else {
                    CellRegion::Undecided
                };
                assert_eq!(region_at(&body, face, 0.25 * eps), near, "{what}: ¼ε in");
                if s < 1.0 {
                    let inside = region_at(&body, face, (4.0 * eps).max(fine));
                    assert_eq!(inside, CellRegion::Inside, "{what}: 4ε in");
                } else if s > 10.0 && how == "along" {
                    let within = region_at(&body, face, 1.0 - 27.0 * eps);
                    assert_eq!(within, CellRegion::Undecided, "{what}: 12ε off its edge");
                }
            }
        }
    }
}

/// **An error is over the whole span.** One control point of the top's row
/// `v = 0` moved `δ` up: the image leaves its edge by `δ/2` in the middle
/// (the middle control point), or by `δ` at one end. That edge's error
/// holds the farthest sample and is at most `δ`; the edge across the top
/// keeps its own.
#[test]
fn an_edges_error_is_over_its_whole_span() {
    let off = 0.8 * band().zero();
    // The net is row-major in `u`: `v = 0` is points 0, 3 and 6.
    for (k, reach) in [(0, off), (3, off / 2.0), (6, off)] {
        let (body, face) = moved(cube(false), |i| [0.0, 0.0, if i == k { off } else { 0.0 }]);
        let read: Vec<(bool, StopError)> = lift_boundary(&body, face, band())
            .into_iter()
            .filter_map(|stop| match stop {
                BoundaryStop::Arc(arc, e) => {
                    let mid = arc
                        .0
                        .eval((arc.1.0 + arc.1.1) * geom_core::Interval::from_f64(0.5));
                    Some((mid.y, e))
                }
                _ => None,
            })
            .map(|(y, e)| (geom_core::Bounds::hi(y) < 1e-9, e))
            .collect();
        let of = |front: bool| {
            let mut found = read.iter().filter(|(f, _)| *f == front);
            found.next().unwrap().1
        };
        assert!(
            matches!(of(true), StopError::Certified(m) if reach * (1.0 - 1e-6) <= m
                && m <= off * (1.0 + 1e-6)),
            "control point {k}: {read:?} for {reach:e}"
        );
    }
}

/// **Where a face's row of an edge is gone, its stops are read at the
/// band**: the edge's, and every vertex's, whose loop has no lift.
#[test]
fn an_edge_with_no_row_is_read_at_the_band() {
    let (mut body, face) = cube(false);
    let outer = body.get_face(face).unwrap().outer;
    let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
    else {
        panic!("the top is a cycle")
    };
    body.pcurves.remove(first).unwrap();
    let [arcs, vertices] = errors(&body, face);
    let banded = |of: &[StopError]| of.iter().filter(|e| **e == StopError::Band).count();
    assert_eq!((banded(&arcs), banded(&vertices)), (1, 4));
    assert_eq!(
        region_at(&body, face, 4.0 * band().zero()),
        CellRegion::Undecided
    );
}

/// **Across a closed chart's seam** the joint at the seam is read on both
/// sides of it, and every stop of the face `u ∈ [0.9, 1.1]` of the square
/// tube is certified at rounding.
#[test]
fn a_face_across_a_seam_reads_its_joints_on_both_sides() {
    let outer = [
        (0.9, 0.2),
        (1.0, 0.2),
        (1.1, 0.2),
        (1.1, 0.8),
        (1.0, 0.8),
        (0.9, 0.8),
    ];
    let (body, face) =
        crate::spline_region::rows::sheet(&crate::spline_region::rows::square_tube(), &outer);
    for e in errors(&body, face).iter().flatten() {
        assert!(matches!(e, StopError::Certified(m) if *m < 1e-13), "{e:?}");
    }
}

/// **A range of a chart's cover, taken to its domain**: clipped on an open
/// channel, and on a closed one moved by whole periods onto each end it
/// reaches.
#[test]
fn a_range_of_the_cover_is_taken_to_the_domain() {
    let axis = |closed: bool| Axis {
        domain: (0.0, 1.0),
        period: closed.then(|| geom_core::Interval::from_bounds(1.0, 1.0)),
    };
    let rows: [(bool, (f64, f64), &[(f64, f64)]); 7] = [
        (false, (0.25, 0.5), &[(0.25, 0.5)]),
        (false, (-0.5, 0.25), &[(0.0, 0.25)]),
        (false, (1.25, 1.5), &[]),
        (true, (2.25, 2.5), &[(0.25, 0.5)]),
        (true, (-0.75, -0.5), &[(0.25, 0.5)]),
        (true, (0.75, 1.25), &[(0.75, 1.0), (0.0, 0.25)]),
        (true, (1.0, 1.0), &[(1.0, 1.0), (0.0, 0.0)]),
    ];
    for (closed, range, want) in rows {
        let got = axis(closed).within(range).unwrap_or_default();
        // A move rounds outward, so its ends are held to one rounding.
        let near = |a: f64, b: f64| (a - b).abs() < 1e-15;
        assert!(
            got.len() == want.len()
                && got
                    .iter()
                    .zip(want)
                    .all(|(g, w)| near(g.0, w.0) && near(g.1, w.1)),
            "closed {closed}, {range:?}: {got:?}"
        );
    }
    assert_eq!(axis(true).within((0.25, 1.5)), None, "a whole period");
}

/// The farthest a point value lies from an enclosure of what it stands for.
fn off(x: f64, of: geom_core::Interval) -> f64 {
    use geom_core::Bounds as _;
    (x - of.lo()).abs().max((of.hi() - x).abs())
}

/// **The door's own rounding is under the least band a spline face is
/// placed at** ([`geom_core::tolerance::ADMISSION_FLOOR`]). Each reading
/// the door takes at `f64` is taken again at `Interval`, on charts that are
/// hard on it: two hundred rows, the far corner of the session box, a
/// sliver a hundred thousand times as long as it is wide, and all three.
/// - the station, a point of the chart;
/// - its distance from each cell about it, quartered to the finest the
///   carrier's walk reaches;
/// - a cubic image's piece about it, halved as deep as the parity reads
///   one, in metres by the chart's greatest speed.
///
/// Their sum is what a clearance the door computes may be off by.
#[test]
fn the_doors_rounding_is_under_its_least_band() {
    use crate::spline_trim::{bezier_cells, bezier_pieces};
    use geom_core::Interval;
    use geom_core::scalar_map::Reads as _;
    let floor = geom_core::tolerance::ADMISSION_FLOOR;
    let clamped = |n: usize, p: usize| {
        let mut k = vec![0.0; p + 1];
        k.extend((1..n - p).map(|i| i as f64 / (n - p) as f64));
        k.extend(vec![1.0; p + 1]);
        KnotVector::clamped(k, p).unwrap()
    };
    let mut worst = 0.0_f64;
    for (what, rows, at, size) in [
        ("plain", 5, 0.0, [1.0, 1.0]),
        ("two hundred rows", 200, 0.0, [10.0, 1.0]),
        ("far out", 5, 980.0, [10.0, 1.0]),
        ("a sliver", 5, 0.0, [10.0, 1e-4]),
        ("all three", 200, 980.0, [10.0, 1e-4]),
    ] {
        let (n, m) = (rows, 5);
        let wave = |i: usize, j: usize| ((i * 7 + j * 3) as f64).sin();
        let control = (0..n)
            .flat_map(|i| (0..m).map(move |j| (i, j)))
            .map(|(i, j)| {
                let (x, y) = (i as f64 / (n - 1) as f64, j as f64 / (m - 1) as f64);
                Point3::new(
                    at + size[0] * x,
                    at + size[1] * y,
                    at + 0.1 * size[1] * wave(i, j),
                )
            })
            .collect();
        let weights = (0..n * m).map(|k| 1.0 + 0.3 * wave(k, 1)).collect();
        let net = NurbsSurface::new(clamped(n, 3), clamped(m, 3), control, weights).unwrap();
        let lifted = net.read_brackets();
        let speed = {
            let (u, v) = lifted.stretch_sup();
            [u, v].map(|s| geom_core::Bounds::hi(s.get()))
        };
        let image = geom::NurbsCurve2::new(
            clamped(n, 3),
            (0..n)
                .map(|i| {
                    let x = i as f64 / (n - 1) as f64;
                    geom_core::Point2::new(x, 0.5 + 0.1 * wave(i, 0))
                })
                .collect(),
            vec![1.0; n],
        )
        .unwrap();
        let (cells, exact) = (bezier_cells(&net).unwrap(), bezier_cells(&lifted).unwrap());
        for uv in [(0.0, 0.0), (0.37, 0.61), (0.913, 0.05), (1.0, 1.0)] {
            let q = net.eval(uv.0, uv.1);
            let s = lifted.point_eval(uv.0, uv.1);
            let station = [(q.x, s.x), (q.y, s.y), (q.z, s.z)]
                .map(|(x, of)| off(x, of).powi(2))
                .iter()
                .sum::<f64>()
                .sqrt();
            let holds = |r: crate::spline_trim::Rect| {
                (r.u.0..=r.u.1).contains(&uv.0) && (r.v.0..=r.v.1).contains(&uv.1)
            };
            let k = cells.iter().position(|c| holds(c.rect)).unwrap();
            let (mut cell, mut held) = (cells[k].clone(), exact[k].clone());
            // A point a little off the cell, so that its distance is read.
            let from = q + Vec3::new(1e-9, -1e-9, 1e-9);
            let far = from.map(|x| Interval::from_bounds(x, x));
            let mut carrier = 0.0_f64;
            while cell.extent() > 0.5 * floor {
                carrier = carrier.max(off(cell.floor(from).value(), held.floor(far).value()));
                let ((a, b), (c, d)) = cell.quartered();
                let ((x, y), (z, w)) = held.quartered();
                let (next, below) = [(a, x), (b, y), (c, z), (d, w)]
                    .into_iter()
                    .find(|(c, _)| holds(c.rect))
                    .unwrap();
                if next.extent() >= cell.extent() {
                    break;
                }
                (cell, held) = (next, below);
            }
            let zero = Interval::from_bounds(0.0, 0.0);
            let pieces = bezier_pieces(&image, 0.0, 1.0, [0.0; 2]).unwrap();
            let curves = bezier_pieces(&image.read_brackets(), 0.0, 1.0, [zero; 2]).unwrap();
            let near = (uv.0 * (pieces.len() - 1) as f64) as usize;
            let (mut piece, mut curve) = (pieces[near].clone(), curves[near].clone());
            let mut trim = 0.0_f64;
            for k in 0..48 {
                let (a, b) = (piece.bbox().unwrap(), curve.bbox().unwrap());
                let side = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs().max((a.1 - b.1).abs());
                trim = trim.max(side(a.u, b.u) * speed[0] + side(a.v, b.v) * speed[1]);
                let ((a, b), (c, d)) = (piece.halves(), curve.halves());
                (piece, curve) = if k % 3 == 0 { (a, c) } else { (b, d) };
            }
            println!(
                "{what} {uv:?}: station {station:.1e} carrier {carrier:.1e} trim {trim:.1e} of {floor:.1e}"
            );
            worst = worst.max(station + carrier + trim);
        }
    }
    assert!(worst < floor, "{worst:e} of {floor:e}");
}
