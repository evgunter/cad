//! Reviewer probes of PR 9642 (placement at the trim's certified error).
//! Each row prints what it measured; an assertion is a soundness claim.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::too_many_lines,
    clippy::cast_precision_loss,
    clippy::similar_names
)]

use geom_core::{Band, Point3, Real, Tol, Vec3};

use crate::cell_region::{BoundaryStop, CellRegion, Trim, cell_region, lift_boundary};
use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use crate::{Body, EdgeKey, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

fn cube<T: geom_core::Decide + crate::props::AtRestPolicy>(described: bool) -> Body<T> {
    let mut body = crate::test_support_fixtures::geometric_cube::<T>(tol()).body;
    if described {
        describe_as_intersections(&mut body, tol());
    }
    body
}

/// The f64 cube's top face, its frame, and its top edges on `y = 0` and
/// `x = 0` (keys are the same at every scalar: the same ops mint them).
fn top_of_cube() -> (FaceKey, geom::Frame<f64>, EdgeKey, EdgeKey) {
    let body = cube::<f64>(true);
    let face = body
        .faces()
        .map(|(k, _)| k)
        .find(|&k| match body.face(k).unwrap().surface().unwrap() {
            geom::Surface::Plane { frame } => {
                let n = frame.axis_unit().get();
                n.z.abs() > 0.9 && (frame.origin().z - 1.0).abs() < 1e-12
            }
            _ => false,
        })
        .unwrap();
    let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap() else {
        unreachable!()
    };
    let edge_on = |pick: fn(Point3<f64>) -> f64| {
        body.edges()
            .map(|(k, _)| k)
            .find(|&e| {
                let (a, b) = crate::query::edge_ends(&body, e);
                let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                let (p, q): (Point3<f64>, Point3<f64>) = (at(a), at(b));
                pick(p).abs() < 1e-12
                    && pick(q).abs() < 1e-12
                    && (p.z - 1.0).abs() < 1e-12
                    && (q.z - 1.0).abs() < 1e-12
            })
            .unwrap()
    };
    (face, frame, edge_on(|p| p.y), edge_on(|p| p.x))
}

fn counts(stops: &[BoundaryStop]) -> (usize, usize, Vec<Trim>) {
    let trims: Vec<Trim> = stops
        .iter()
        .filter_map(|s| match s {
            BoundaryStop::Vertex(_, t) | BoundaryStop::Arc(_, t) => Some(*t),
            BoundaryStop::Unreadable => None,
        })
        .collect();
    let certified = trims
        .iter()
        .filter(|t| matches!(t, Trim::Certified(_)))
        .count();
    (certified, trims.len(), trims)
}

/// Restates line edge `edge` moved by `off` and with its interval shrunk
/// by `shrink` at each end.
macro_rules! restate {
    ($t:ty, $body:expr, $edge:expr, $off:expr, $shrink:expr) => {{
        let body: &mut Body<$t> = $body;
        let curve = body
            .edge($edge)
            .and_then(|e| e.certified())
            .unwrap()
            .clone();
        let o: [f64; 3] = $off;
        let off = Vec3::new(
            <$t>::from_f64(o[0]),
            <$t>::from_f64(o[1]),
            <$t>::from_f64(o[2]),
        );
        let carrier = match curve.carrier() {
            geom::Curve3::Line(l) => geom::Curve3::Line(geom::Line {
                origin: l.origin + off,
                dir: l.dir,
            }),
            other => panic!("a line: {other:?}"),
        };
        let (t0, t1) = curve.params();
        let s = <$t>::from_f64($shrink);
        let spec = geom_brep::EdgeCurveSpec {
            description: curve.restated_description(),
            carrier,
            param_start: t0 + s,
            param_end: t1 - s,
        };
        body.set_edge_curve($edge, spec, tol()).map(|_| ())
    }};
}

/// P1. A body moved by the construction-state map keeps how many
/// certified stops?
#[test]
fn probe_moved_body_census() {
    let (face, _, _, _) = top_of_cube();
    let body = cube::<f64>(true);
    let (c, n, _) = counts(&lift_boundary(&body, face));
    println!("P1 built: {c}/{n} stops certified");
    for (name, motion) in [
        (
            "translated (0.3,0.2,0.1)",
            geom_core::RigidMotion::translation(Vec3::new(0.3, 0.2, 0.1)).unwrap(),
        ),
        (
            "translated (0,0,1e-3)",
            geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, 1e-3)).unwrap(),
        ),
    ] {
        let moved = crate::transform_rigid(&body, &motion).unwrap();
        let (c, n, trims) = counts(&lift_boundary(&moved, face));
        println!("P1 {name}: {c}/{n} stops certified: {trims:?}");
        let g = crate::geometric(&moved, tol());
        println!("P1 {name}: geometric: {}", g.is_ok());
        let (c, n, _) = counts(&lift_boundary(&moved, face));
        println!("P1 {name}, after geometric(): {c}/{n}");
    }
}

/// The region of the cell of the cube's top centred at `(x, y, 1)`,
/// `hx × hy` half-wide.
fn region<T: geom_brep::ScalarLanes + geom_core::CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    frame: &geom::Frame<f64>,
    (x, y): (f64, f64),
    (hx, hy): (f64, f64),
) -> CellRegion {
    let p = Point3::new(x, y, 1.0) - frame.origin();
    let (u, v) = (p.dot(frame.u_ref()), p.dot(frame.v_ref()));
    // The chart's axes are the cube's, up to order and sign.
    let ux = frame.u_ref().x.abs() > 0.5;
    let (hu, hv) = if ux { (hx, hy) } else { (hy, hx) };
    cell_region(body, face, (u - hu, u + hu), (v - hv, v + hv), band())
}

/// P2. The top edge on `y = 0` restated off its locus (vertices kept):
/// a sweep of cells across it. The door reads a line by its vertices'
/// chord, so the face's region is `y > 0`. No decided cell may lie
/// wholly on the wrong side, nor straddle the chord.
macro_rules! edge_sweep {
    ($t:ty, $name:literal) => {{
        let eps = band().zero();
        let (face, frame, edge, _) = top_of_cube();
        let mut wrong = Vec::new();
        for (dy, dz) in [
            (0.0, 0.0),
            (-0.9, 0.0),
            (0.9, 0.0),
            (0.0, 0.9),
            (0.0, -0.9),
            (-0.6, 0.7),
            (0.6, 0.7),
            (0.6, -0.7),
            (-0.99, 0.0),
            (0.99, 0.0),
        ] {
            let mut body = cube::<$t>(true);
            if let Err(e) = restate!($t, &mut body, edge, [0.0, dy * eps, dz * eps], 0.0) {
                println!("P2 {} ({dy},{dz}): does not certify: {e:?}", $name);
                continue;
            }
            let (c, n, trims) = counts(&lift_boundary(&body, face));
            let worst = trims
                .iter()
                .filter_map(|t| match t {
                    Trim::Certified(m) => Some(*m / eps),
                    Trim::Band => None,
                })
                .fold(0.0_f64, f64::max);
            for (hx, hy) in [
                (5e-14, 5e-14),
                (5e-14, 0.3 * eps),
                (5e-14, 1.07 * eps),
                (0.3 * eps, 0.3 * eps),
                (5e-14, 3.0 * eps),
            ] {
                let (mut near_in, mut near_out) = (f64::INFINITY, f64::INFINITY);
                for k in -160..=160 {
                    let y = f64::from(k) * 0.05 * eps;
                    let r = region(&body, face, &frame, (0.5, y), (hx, hy));
                    let slack = 1e-3 * eps;
                    let bad = match r {
                        CellRegion::Inside => {
                            near_in = near_in.min(y - hy);
                            y - hy < -slack
                        }
                        CellRegion::Outside => {
                            near_out = near_out.min(-(y + hy));
                            y + hy > slack
                        }
                        CellRegion::Undecided => false,
                    };
                    if bad {
                        wrong.push(format!(
                            "{} shift ({dy},{dz})ε cell y={:.2}ε half ({:.1e},{:.2}ε): {r:?}",
                            $name,
                            y / eps,
                            hx,
                            hy / eps
                        ));
                    }
                }
                println!(
                    "P2 {} shift ({dy},{dz})ε, {c}/{n} certified, worst {worst:.2}ε, half-y {:.2}ε: \
                     nearest Inside patch edge {:.2}ε in, nearest Outside patch edge {:.2}ε out",
                    $name,
                    hy / eps,
                    near_in / eps,
                    near_out / eps
                );
            }
        }
        assert!(wrong.is_empty(), "{} wrong cells:\n{}", wrong.len(), wrong.join("\n"));
    }};
}

#[test]
fn probe_edge_sweep_f64() {
    edge_sweep!(f64, "f64");
}

#[test]
fn probe_edge_sweep_interval() {
    edge_sweep!(geom_core::interval::Interval, "Interval");
}

/// P3. The corner `(0, 0, 1)` of the top: its two edges restated (one
/// shrunk short of its vertices, the other moved), a grid of cells about
/// the corner. The region is the quadrant `x > 0, y > 0`.
macro_rules! corner_sweep {
    ($t:ty, $name:literal) => {{
        let eps = band().zero();
        let (face, frame, ey, ex) = top_of_cube();
        let mut wrong = Vec::new();
        for (shrink_y, dy, shrink_x, dx) in [
            (0.0, 0.0, 0.0, 0.0),
            (0.9, 0.0, 0.0, 0.0),
            (0.9, 0.0, 0.0, 0.9),
            (0.9, 0.0, 0.0, -0.9),
            (0.0, 0.9, 0.0, 0.9),
            (0.0, -0.9, 0.0, -0.9),
            (0.0, 0.9, 0.0, -0.9),
            (0.6, 0.7, 0.6, -0.7),
            (0.9, 0.0, 0.9, 0.0),
        ] {
            let mut body = cube::<$t>(true);
            let a = restate!($t, &mut body, ey, [0.0, dy * eps, 0.0], shrink_y * eps);
            let b = restate!($t, &mut body, ex, [dx * eps, 0.0, 0.0], shrink_x * eps);
            if a.is_err() || b.is_err() {
                println!(
                    "P3 {} ({shrink_y},{dy},{shrink_x},{dx}): does not certify: {a:?} {b:?}",
                    $name
                );
                continue;
            }
            let (c, n, trims) = counts(&lift_boundary(&body, face));
            let worst = trims
                .iter()
                .filter_map(|t| match t {
                    Trim::Certified(m) => Some(*m / eps),
                    Trim::Band => None,
                })
                .fold(0.0_f64, f64::max);
            let mut decided = 0;
            for h in [5e-14, 0.3 * eps] {
                for i in -24..=24 {
                    for j in -24..=24 {
                        let (x, y) = (f64::from(i) * 0.25 * eps, f64::from(j) * 0.25 * eps);
                        let r = region(&body, face, &frame, (x, y), (h, h));
                        let slack = 1e-3 * eps;
                        let bad = match r {
                            // some point of the patch is out of the quadrant
                            CellRegion::Inside => x - h < -slack || y - h < -slack,
                            // some point of the patch is in the quadrant
                            CellRegion::Outside => x + h > slack && y + h > slack,
                            CellRegion::Undecided => false,
                        };
                        if r != CellRegion::Undecided {
                            decided += 1;
                        }
                        if bad {
                            wrong.push(format!(
                                "{} ({shrink_y},{dy},{shrink_x},{dx}) cell ({:.2},{:.2})ε h {:.2}ε: {r:?}",
                                $name,
                                x / eps,
                                y / eps,
                                h / eps
                            ));
                        }
                    }
                }
            }
            println!(
                "P3 {} ({shrink_y},{dy},{shrink_x},{dx}): {c}/{n} certified, worst {worst:.2}ε, \
                 {decided} cells decided",
                $name
            );
        }
        assert!(wrong.is_empty(), "{} wrong cells:\n{}", wrong.len(), wrong.join("\n"));
    }};
}

#[test]
fn probe_corner_sweep_f64() {
    corner_sweep!(f64, "f64");
}

#[test]
fn probe_corner_sweep_interval() {
    corner_sweep!(geom_core::interval::Interval, "Interval");
}

#[derive(Clone, Copy, Debug)]
enum Pose {
    Built,
    Turned,
}

impl Pose {
    fn place(self, p: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Turned => {
                let q = crate::test_support_meeting::Pose::turn(
                    "turned",
                    [1.0, 2.0, 3.0],
                    0.7,
                    [0.0, 0.0, 0.0],
                )
                .at(p);
                [q.x, q.y, q.z]
            }
            Self::Built => p,
        }
    }
}

/// The verdict on the pair (a box's top, a post's first side), the box
/// over `base` and the post over `post`, and the certified census of the
/// top's stops.
macro_rules! pierced {
    ($t:ty, $pose:expr, $base:expr, $post:expr, $s:expr) => {{
        let pose: Pose = $pose;
        let s: f64 = $s;
        let mut body = Body::<$t>::new();
        let at = |dz: f64| {
            move |x: f64, y: f64, z: f64| {
                let [px, py, pz] = pose.place([x, y, z + dz]);
                Point3::new(<$t>::from_f64(px), <$t>::from_f64(py), <$t>::from_f64(pz))
            }
        };
        let below = prism_ops(&mut body, &$base, (0.0, s), at(0.0), FaceGeometry::Certified, tol());
        let post = prism_ops(
            &mut body,
            &$post,
            (0.0, s),
            at(0.6 * s),
            FaceGeometry::Certified,
            tol(),
        );
        describe_as_intersections(&mut body, tol());
        let census = counts(&lift_boundary(&body, below.seed.face));
        match crate::geometric(&body, tol()) {
            Err(e) => (format!("not geometric: {} findings", e.len()), false, (census.0, census.1)),
            Ok(g) => {
                let report = embedded(
                    &g,
                    vec![below.seed.face, post.sides[0].face],
                    band(),
                    Budgets {
                        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                        max_cell_pairs: 65_536,
                    },
                );
                let kind = match &report.verdict {
                    Embedding::Embedded => "Embedded".to_string(),
                    Embedding::Crosses(_) => "Crosses".to_string(),
                    Embedding::Refused(r) => {
                        let text = format!("{r:?}");
                        format!("Refused({})", &text[..text.len().min(40)])
                    }
                };
                (
                    kind,
                    matches!(report.verdict, Embedding::Embedded),
                    (census.0, census.1),
                )
            }
        }
    }};
}

/// P4. A post's side within a few ε to a band of the box top's trim: at
/// its edge, at a slanted edge, and across a corner. `d > 0` crosses the
/// top; `−K·ε ≤ d < 0` stands off it by less than the band. Neither is
/// ever `Embedded`.
macro_rules! crossings {
    ($t:ty, $name:literal) => {{
        let eps = band().zero();
        let s = 1e6 * band().escalate();
        let ds = [-9.0, -5.0, -3.0, -2.0, -0.5, 0.5, 2.0, 3.0, 5.0, 9.0, 15.0, 30.0];
        let mut embedded_cases = Vec::new();
        for pose in [Pose::Built, Pose::Turned] {
            for &k in &ds {
                let d = k * eps;
                // (a) the edge y = 0 of a rectangle's top.
                let rect = [(0.0, 0.0), (2.0 * s, 0.0), (2.0 * s, s), (0.0, s)];
                let post = [
                    (0.25 * s, d),
                    (0.75 * s, d),
                    (0.75 * s, d + 0.5 * s),
                    (0.25 * s, d + 0.5 * s),
                ];
                let (kind, bad, census) = pierced!($t, pose, rect, post, s);
                println!("P4 {} {pose:?} edge d={k}ε: {kind} (top {}/{})", $name, census.0, census.1);
                if bad {
                    embedded_cases.push(format!("{} {pose:?} edge d={k}ε", $name));
                }
                // (b) the slanted edge of a triangle's top.
                let tri = [(0.0, 0.0), (2.0 * s, 0.0), (0.0, s)];
                let r5 = 5.0_f64.sqrt();
                let (t, n) = ((-2.0 / r5, 1.0 / r5), (-1.0 / r5, -2.0 / r5));
                let m = (s, 0.5 * s);
                let corner = |a: f64, b: f64| (m.0 + a * t.0 + b * n.0, m.1 + a * t.1 + b * n.1);
                let post = [
                    corner(-0.2 * s, d),
                    corner(0.2 * s, d),
                    corner(0.2 * s, d + 0.3 * s),
                    corner(-0.2 * s, d + 0.3 * s),
                ];
                let (kind, bad, census) = pierced!($t, pose, tri, post, s);
                println!("P4 {} {pose:?} slant d={k}ε: {kind} (top {}/{})", $name, census.0, census.1);
                if bad {
                    embedded_cases.push(format!("{} {pose:?} slant d={k}ε", $name));
                }
                // (c) across the corner (0, 0) of the rectangle's top.
                let r2 = 2.0_f64.sqrt();
                let (t, n) = ((1.0 / r2, -1.0 / r2), (1.0 / r2, 1.0 / r2));
                let corner = |a: f64, b: f64| (a * t.0 + b * n.0, a * t.1 + b * n.1);
                let post = [
                    corner(-0.2 * s, d),
                    corner(0.2 * s, d),
                    corner(0.2 * s, d + 0.3 * s),
                    corner(-0.2 * s, d + 0.3 * s),
                ];
                let (kind, bad, census) = pierced!($t, pose, rect, post, s);
                println!("P4 {} {pose:?} corner d={k}ε: {kind} (top {}/{})", $name, census.0, census.1);
                if bad {
                    embedded_cases.push(format!("{} {pose:?} corner d={k}ε", $name));
                }
            }
        }
        assert!(
            embedded_cases.is_empty(),
            "Embedded on a crossing or an in-band standoff:\n{}",
            embedded_cases.join("\n")
        );
    }};
}

#[test]
fn probe_crossings_f64() {
    crossings!(f64, "f64");
}

#[test]
fn probe_crossings_interval() {
    crossings!(geom_core::interval::Interval, "Interval");
}

/// P5. Which faces of ringed, seamed and singular fixtures carry a
/// certified error on every stop (so step 2 runs at the narrow band)?
#[test]
fn probe_census_of_rings_seams_and_poles() {
    let census = |name: &str, body: &Body<f64>| {
        for (face, _) in body.faces() {
            let kind = body
                .face(face)
                .and_then(|f| f.surface().ok().map(geom::Surface::kind));
            let stops = lift_boundary(body, face);
            let (c, n, _) = counts(&stops);
            let arcs = stops
                .iter()
                .filter(|s| matches!(s, BoundaryStop::Arc(..)))
                .count();
            println!(
                "P5 {name} face {face:?} {kind:?}: {c}/{n} stops certified ({arcs} arcs){}",
                if n > 0 && c == n { " NARROW step 2" } else { "" }
            );
        }
    };
    let (body, _) = crate::test_support_fixtures::sphere_cap(0.3, tol());
    census("sphere_cap", &body);
    let (body, _) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol());
    census("cone_cap", &body);
    let body = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 2.0, tol());
    census("seamless_drum", &body);
    let body = crate::test_support_fixtures::seamed_drum::<f64>(1.0, 2.0, tol());
    census("seamed_drum", &body);
    let mut body = crate::test_support_fixtures::holed_block::<f64>(4.0, &[2.0], tol());
    census("holed_block as built", &body);
    crate::test_support_fixtures::plane_every_face(&mut body, tol());
    describe_as_intersections(&mut body, tol());
    census("holed_block described", &body);
}

/// P6. Curved faces whose every stop is certified (so the curved point
/// door runs at the narrow band): cells across the rim at height `z_rim`
/// and at the chart's poles, read at the head and with every stop turned
/// back to the band. A cell both decide and disagree on, or one decided
/// on the wrong side of the rim, is wrong.
#[test]
fn probe_curved_faces_differential() {
    use crate::cell_region::cell_region_lifted;
    let eps = band().zero();
    let mut wrong = Vec::new();
    let mut run = |name: &str, body: &Body<f64>, face: FaceKey, z_rim: f64| {
        let stored = body.face(face).unwrap().surface().unwrap();
        let lifted = stored.map_scalar(geom_core::lift::Certified);
        let stops = lift_boundary(body, face);
        let banded: Vec<BoundaryStop> = stops
            .iter()
            .map(|s| match s {
                BoundaryStop::Vertex(p, _) => BoundaryStop::Vertex(*p, Trim::Band),
                BoundaryStop::Arc(a, _) => BoundaryStop::Arc(a.clone(), Trim::Band),
                BoundaryStop::Unreadable => BoundaryStop::Unreadable,
            })
            .collect();
        let both = |u: (f64, f64), v: (f64, f64)| {
            (
                cell_region_lifted(body, face, (stored, &lifted, &stops), u, v, band()),
                cell_region_lifted(body, face, (stored, &lifted, &banded), u, v, band()),
            )
        };
        for u0 in [0.3_f64, 1.7, 3.1, 4.9] {
            let z = |v: f64| stored.eval_at(u0, v).z - z_rim;
            // Every crossing of the rim's height along this meridian.
            let mut v = -4.0_f64;
            while v < 4.0 {
                let (a, b) = (v, v + 0.01);
                v = b;
                if !(z(a).is_finite() && z(b).is_finite()) || z(a) * z(b) > 0.0 {
                    continue;
                }
                let (mut lo, mut hi) = (a, b);
                for _ in 0..80 {
                    let mid = 0.5 * (lo + hi);
                    if z(lo) * z(mid) <= 0.0 {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                let v_rim = 0.5 * (lo + hi);
                let dv = 1e-6;
                let speed = (stored.eval_at(u0, v_rim + dv) - stored.eval_at(u0, v_rim - dv)).norm()
                    / (2.0 * dv);
                if speed < 1e-6 {
                    continue;
                }
                let h = 5e-14;
                let cell = |k: f64| {
                    let vc = v_rim + k * eps / speed;
                    both((u0 - h, u0 + h), (vc - h, vc + h))
                };
                let (far_plus, far_minus) = (cell(4000.0).1, cell(-4000.0).1);
                let (mut head_decided, mut band_decided) = (0, 0);
                let (mut near_head, mut near_band) = (f64::INFINITY, f64::INFINITY);
                for i in -200..=200 {
                    let k = f64::from(i) * 0.1;
                    let (head, base) = cell(k);
                    let truth = if k > 0.0 { far_plus } else { far_minus };
                    if head != CellRegion::Undecided {
                        head_decided += 1;
                        near_head = near_head.min(k.abs());
                        if head != truth && k.abs() > 0.01 {
                            wrong.push(format!("{name} u={u0} v_rim={v_rim:.4} k={k:.1}ε: head {head:?}, far side {truth:?}"));
                        }
                    }
                    if base != CellRegion::Undecided {
                        band_decided += 1;
                        near_band = near_band.min(k.abs());
                        if head != CellRegion::Undecided && head != base {
                            wrong.push(format!("{name} u={u0} k={k:.1}ε: head {head:?} vs band {base:?}"));
                        }
                    }
                }
                println!(
                    "P6 {name} u={u0} v_rim={v_rim:.4} (far {far_minus:?}/{far_plus:?}): head decides {head_decided} \
                     (nearest {near_head:.1}ε), band decides {band_decided} (nearest {near_band:.1}ε)"
                );
            }
            // Cells at and about the chart's extremes in v (a sphere's poles).
            for vp in [-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2, 0.0] {
                for (hu, hv) in [(1e-9, 1e-9), (0.5, 1e-9), (1e-13, 1e-13)] {
                    let (head, base) = both((u0 - hu, u0 + hu), (vp - hv, vp + hv));
                    if head != base {
                        println!("P6 {name} u={u0} v={vp:.4} half ({hu:e},{hv:e}): head {head:?}, band {base:?}");
                    }
                    if head != CellRegion::Undecided && base != CellRegion::Undecided && head != base {
                        wrong.push(format!("{name} pole u={u0} v={vp}: head {head:?} vs band {base:?}"));
                    }
                }
            }
        }
    };
    let (body, face) = crate::test_support_fixtures::sphere_cap(0.3, tol());
    run("sphere_cap", &body, face, 0.3);
    let (body, face) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol());
    run("cone_cap", &body, face, 1.0);
    let body = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 2.0, tol());
    let wall = body
        .faces()
        .map(|(k, _)| k)
        .find(|&k| matches!(body.face(k).unwrap().surface().unwrap(), geom::Surface::Cylinder { .. }))
        .unwrap();
    run("drum wall, bottom rim", &body, wall, 0.0);
    run("drum wall, top rim", &body, wall, 2.0);
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}
