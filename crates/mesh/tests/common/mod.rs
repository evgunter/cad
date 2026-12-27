//! Shared helpers for the tessellation acceptance suites (M2 PR 6):
//! body builders (through public profile/sweep APIs only), the
//! full-mesh acceptance check, exact surface distances, and the D9
//! byte-identity dump.
#![allow(dead_code)]
// one instance per binary; no single consumer uses all of it
// Why a helper tree allows these: `crates/editor-core/tests/fixture/mod.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![allow(unreachable_pub)] // why: root Cargo.toml, the `unreachable_pub` stanza

/// The Euler-door witnesses: iso-bounded bodies no public construction
/// mints (its own header says what each is).
pub mod witness_bodies;

/// Pipe walls the chart lane meshes with no lattice node, and the count
/// such a face holds.
pub mod rowless;

/// How far a point is from a spheroid.
pub mod spheroid_distance;

use geom::Surface;
use geom_core::Tol;
use geom_core::{Point2, Point3, Vec2};
use mesh::validate::{check_mesh, signed_volume};
use mesh::{Mesh, tessellate};
use profile::RawLoop;
use profile::{Profile, ProfileLoop, SketchPlane, ValidatedProfile, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{AtRestBody, Body};

/// The run's ε as a bare `f64` — **the suites' door, and the reason
/// `crates/mesh`'s test half still spells ε that way at all.**
///
/// Production code cannot: `sizing::Eps` carries the four named
/// operations every shipped ε read goes through, and it is
/// `pub(crate)` — a mesh-local fact about mesh's own terminal reads,
/// not public API. `tests/` is a separate crate, so it cannot name
/// the type, and publishing it to serve test suites would grow the
/// crate's API surface for readers who are not consumers of it. What
/// the suites do with the band is also not the kind of read the type
/// is about: an acceptance slack (`delta + eps()`), fixture placement
/// at a chosen multiple of it (`0.9 * eps`, `5.0 * eps`), a bar on a
/// reported certificate, and one message that prints it — sizing or
/// narrating a probe, not deciding a mesh.
///
/// **"The door" is a claim about this tree and it is checkable: every
/// suite that reads ε calls this function, with one stated
/// exception.** `r1_probe_bool_route` mints its own inline because it
/// carries no `mod common;` and reaches ε only to print the ambient
/// value — pulling the whole helper module into that suite to save
/// one line would cost more than it buys. Every other reader — the
/// three acceptance-slack rows, `budget_meter`, `m7_nurbs_trimmed`,
/// `issue896_pole_guard`, `r2_bool_door` and `r2_split_door` — comes
/// through here.
pub fn eps() -> f64 {
    Tol::witness().get().eps
}

/// A one-loop, four-line quad SECTION for the loft/sweep doors
/// (LIB-U3 profile vocabulary) — the crate's single copy of the
/// formerly per-file `quad()` clones.
pub fn quad(pts: [(f64, f64); 4]) -> sweep::Section {
    vec![ProfileLoop::polygon(
        pts.iter().map(|&(x, y)| Point2::new(x, y)),
    )]
}

pub fn validated(loops: Vec<ProfileLoop<f64>>) -> ValidatedProfile<f64> {
    Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .unwrap()
}

pub fn axis_y() -> RevolveAxis<f64> {
    RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    }
}

// ---- bodies -----------------------------------------------------------

/// L-prism: L-shaped hexagon (area 3) extruded to height 1.
pub fn l_prism() -> AtRestBody<f64> {
    let prism = sweep::test_support::prism(
        sweep::test_support::corners(&[
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ]),
        1.0,
        Tol::witness(),
    );
    topo::test_support::finished("the L prism", prism, Tol::witness())
}

/// Holed prism: 3×3 square with a centered 1×1 square hole, height 1.
pub fn holed_prism() -> AtRestBody<f64> {
    let outer = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(3.0, 0.0),
        Point2::new(3.0, 3.0),
        Point2::new(0.0, 3.0),
    ]);
    let hole = ProfileLoop::polygon([
        Point2::new(1.0, 1.0),
        Point2::new(2.0, 1.0),
        Point2::new(2.0, 2.0),
        Point2::new(1.0, 2.0),
    ]);
    let prism =
        sweep::test_support::extruded(SketchPlane::xy(), vec![outer, hole], 1.0, Tol::witness());
    topo::test_support::finished("the holed prism", prism, Tol::witness())
}

/// Rounded-square prism: 2×2 square, corners rounded at radius
/// 0.5 (quarter-circle bulges tan(π/8)), height 1.
pub fn rounded_prism() -> AtRestBody<f64> {
    let b = (core::f64::consts::FRAC_PI_8).tan();
    let r = 0.5;
    let v = |pos: Point2<f64>, bulge: f64| (pos, bulge);
    let lp = bulge_loop(vec![
        v(Point2::new(r, 0.0), 0.0),
        v(Point2::new(2.0 - r, 0.0), b),
        v(Point2::new(2.0, r), 0.0),
        v(Point2::new(2.0, 2.0 - r), b),
        v(Point2::new(2.0 - r, 2.0), 0.0),
        v(Point2::new(r, 2.0), b),
        v(Point2::new(0.0, 2.0 - r), 0.0),
        v(Point2::new(0.0, r), b),
    ]);
    let prism = sweep::test_support::extruded(SketchPlane::xy(), vec![lp], 1.0, Tol::witness());
    topo::test_support::finished("the rounded prism", prism, Tol::witness())
}

/// The ball: unit half-disc revolved fully (one-face sphere, poles).
pub fn ball() -> AtRestBody<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, -1.0), 1.0),
        (Point2::new(0.0, 1.0), 0.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// The cone: right triangle (base radius 1, height 1) revolved fully
/// (apex fan + base disc).
pub fn cone() -> AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(0.0, 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// A PARTIAL revolve of the cone profile — base radius `s`, height 1,
/// swept `theta` — so the cone face carries the apex as a chart
/// singularity AND has a bounded azimuth span. Issue #678's shape:
/// both variables that reach `nu == 2` (a tiny `s`, which saturates
/// the sagitta cap at every δ, and a narrow `theta`) live here.
pub fn cone_wedge(s: f64, theta: f64) -> AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(s, 0.0),
        Point2::new(0.0, 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(theta),
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// A PARTIAL revolve of the unit half-disc — the ball's profile swept
/// `theta` — so the sphere face carries BOTH poles as chart
/// singularities and has a bounded azimuth span. The sphere twin of
/// [`cone_wedge`], and the shape that reaches the chart lane's pole guard
/// (`trimmed::repeat_columns`) on a sphere.
pub fn sphere_wedge(theta: f64) -> AtRestBody<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, -1.0), 1.0),
        (Point2::new(0.0, 1.0), 0.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(theta),
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// The washer: rectangle [1,2]×[0,1] revolved fully (genus 1, slit
/// annuli + full-2π cylinder walls).
pub fn washer() -> AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// The donut: circle of radius 0.5 centered at (2, 0) (two arc
/// segments) revolved fully — a single torus surface, both meridians
/// `Seam`.
pub fn donut() -> AtRestBody<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(2.0, -0.5), 1.0),
        (Point2::new(2.0, 0.5), 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// Partial wedge: rectangle [1,2]×[0,1] revolved by +π/2.
pub fn wedge() -> AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// Axis-touching partial wedge: unit square [0,1]×[0,1] revolved by
/// +π/2 (the axis edge is an ordinary boundary edge shared by the two
/// wedge caps).
pub fn axis_wedge() -> AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        Tol::witness(),
    )
    .unwrap()
    .body
}

// ---- oracles ----------------------------------------------------------

/// Exact distance from a point to the complete analytic locus.
pub fn dist_to_surface(surface: &Surface<f64>, p: Point3<f64>) -> f64 {
    match *surface {
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            (p - origin).dot(normal).abs()
        }
        Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            let w = p - origin;
            let rho = (w - axis * w.dot(axis)).norm();
            (rho - radius.get()).abs()
        }
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            ((p - center).norm() - radius.get()).abs()
        }
        Surface::Cone { frame, slope, .. } => {
            let (apex, axis) = (frame.origin(), frame.axis());
            let w = p - apex;
            let h = w.dot(axis);
            let rho = (w - axis * h).norm();
            let (s, c) = slope.sin_cos();
            // Both nappes; fall back to the apex where no foot exists.
            let mut best = f64::INFINITY;
            for hh in [h, -h] {
                if rho * s + hh * c >= 0.0 {
                    best = best.min((rho * c - hh * s).abs());
                }
            }
            best.min(w.norm())
        }
        Surface::Torus { frame, ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis) = (frame.origin(), frame.axis());
            let w = p - center;
            let h = w.dot(axis);
            let rho = (w - axis * h).norm();
            let d_circle = ((rho - major_radius).powi(2) + h * h).sqrt();
            (d_circle - minor_radius).abs()
        }
        Surface::Spheroid { frame, radii } => {
            let w = p - frame.origin();
            spheroid_distance::distance_to_a_spheroid(
                radii.equatorial_radius(),
                radii.polar_radius(),
                Point3::new(
                    w.dot(frame.u_ref()),
                    w.dot(frame.v_ref()),
                    w.dot(frame.axis()),
                ),
            )
        }
        // No closed-form distance oracle for an elliptic wall, a spline locus or a
        // fit.
        Surface::EllipticCylinder { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => f64::NAN,
    }
}

/// A byte-comparable dump (positions as exact bits + full index/key
/// structure) — the D9 rebuild oracle.
/// Largest sampled distance from the affine triangle `tri` to
/// `surface` over the barycentric grid of order `n` (`(n+1)(n+2)/2`
/// points, corners included), through [`dist_to_surface`].
pub fn sampled_deviation(surface: &Surface<f64>, tri: [Point3<f64>; 3], n: u32) -> f64 {
    let mut worst: f64 = 0.0;
    for i in 0..=n {
        for j in 0..=(n - i) {
            let (li, lj) = (f64::from(i) / f64::from(n), f64::from(j) / f64::from(n));
            let lk = 1.0 - li - lj;
            let p = Point3::new(
                tri[0].x * li + tri[1].x * lj + tri[2].x * lk,
                tri[0].y * li + tri[1].y * lj + tri[2].y * lk,
                tri[0].z * li + tri[1].z * lj + tri[2].z * lk,
            );
            worst = worst.max(dist_to_surface(surface, p));
        }
    }
    worst
}

pub fn dump(mesh: &Mesh) -> String {
    let mut s = String::new();
    for p in &mesh.positions {
        s.push_str(&format!(
            "{:016x} {:016x} {:016x}\n",
            p.x.to_bits(),
            p.y.to_bits(),
            p.z.to_bits()
        ));
    }
    for patch in &mesh.patches {
        s.push_str(&format!("{:?} {:?}\n", patch.face, patch.triangles));
    }
    for b in &mesh.boundaries {
        s.push_str(&format!(
            "{:?} {:?} {:?} {:?}\n",
            b.edge, b.points, b.start_vertex, b.end_vertex
        ));
    }
    s
}

/// Runs the full acceptance battery on one body at one δ and returns
/// the mesh: watertight + consistently wound, positive volume (within
/// the certified band of `exact` = (volume, area) when given), the
/// chordal bound by dense sampling, back-reference integrity, boundary
/// conformity, and D9 byte-identical rebuild.
pub fn check_mesh_acceptance(
    body: &AtRestBody<f64>,
    delta: f64,
    exact: Option<(f64, f64)>,
) -> Mesh {
    let mesh = tessellate(body, delta, Tol::witness()).unwrap();

    // (i) watertight, manifold, consistently wound, and every winding
    // resolved above the rounding of its own positions.
    assert_eq!(check_mesh(&mesh), Ok(()));
    assert_eq!(mesh::validate::check_winding(&mesh), Ok(()));

    // (ii) orientation: positive signed volume, within the implied band.
    let v = signed_volume(&mesh);
    assert!(v > 0.0, "signed volume {v} not positive");
    if let Some((v_exact, a_exact)) = exact {
        let band = 2.0 * a_exact * (delta + eps());
        assert!(
            (v - v_exact).abs() <= band,
            "volume {v} vs exact {v_exact} outside band {band} at delta {delta}"
        );
    }

    // (iii) chordal bound: dense barycentric sampling of every
    // triangle against its face's exact surface.
    let slack = delta + eps() + 1e-9;
    for patch in &mesh.patches {
        let surface = body.face_surface(patch.face).unwrap();
        for tri in &patch.triangles {
            let [a, b, c] = [
                mesh.positions[tri[0] as usize],
                mesh.positions[tri[1] as usize],
                mesh.positions[tri[2] as usize],
            ];
            for i in 0..=4u32 {
                for j in 0..=(4 - i) {
                    let k = 4 - i - j;
                    let (li, lj, lk) = (f64::from(i) / 4.0, f64::from(j) / 4.0, f64::from(k) / 4.0);
                    let p = Point3::origin()
                        + (a - Point3::origin()) * li
                        + (b - Point3::origin()) * lj
                        + (c - Point3::origin()) * lk;
                    let d = dist_to_surface(surface, p);
                    assert!(
                        d <= slack,
                        "chordal violation {d} > {slack} on face {:?}",
                        patch.face
                    );
                }
            }
        }
    }

    // (iv) back-reference integrity: boundary polylines match topology.
    let mut seen_edges = std::collections::HashSet::new();
    for bp in &mesh.boundaries {
        let (start, end) = body.edge_vertices(bp.edge).expect("polyline edge is live");
        assert!(seen_edges.insert(bp.edge), "edge listed twice");
        assert!(bp.points.len() >= 2);
        assert_eq!(start, bp.start_vertex);
        assert_eq!(end, bp.end_vertex);
        for (vk, idx) in [
            (bp.start_vertex, bp.points[0]),
            (bp.end_vertex, *bp.points.last().unwrap()),
        ] {
            let vp = *body.get_point(body.get_vertex(vk).unwrap().point).unwrap();
            let mp = mesh.positions[idx as usize];
            assert_eq!(
                (vp.x.to_bits(), vp.y.to_bits(), vp.z.to_bits()),
                (mp.x.to_bits(), mp.y.to_bits(), mp.z.to_bits()),
                "polyline endpoint is not the vertex point bitwise"
            );
        }
    }
    assert_eq!(mesh.boundaries.len(), body.edges().count());
    assert_eq!(mesh.patches.len(), body.faces().count());

    // Boundary conformity: every polyline segment is an edge of
    // exactly two triangles (the watertight seam between two patches).
    let mut edge_uses: std::collections::HashMap<(u32, u32), u32> =
        std::collections::HashMap::new();
    for patch in &mesh.patches {
        for tri in &patch.triangles {
            for k in 0..3 {
                let (x, y) = (tri[k], tri[(k + 1) % 3]);
                *edge_uses.entry((x.min(y), x.max(y))).or_insert(0) += 1;
            }
        }
    }
    for bp in &mesh.boundaries {
        for w in bp.points.windows(2) {
            let key = (w[0].min(w[1]), w[0].max(w[1]));
            assert_eq!(
                edge_uses.get(&key),
                Some(&2),
                "boundary segment {key:?} of {:?} not shared by exactly 2 triangles",
                bp.edge
            );
        }
    }

    // (v) determinism: byte-identical rebuild.
    let again = tessellate(body, delta, Tol::witness()).unwrap();
    assert_eq!(dump(&mesh), dump(&again), "rebuild not byte-identical");

    mesh
}

/// The points `split_edge` puts on `edge` of `body` at `fracs` of its
/// stored interval: each a station, read off the parent's carrier, not
/// off any predicate.
pub fn split_points(body: &Body<f64>, edge: topo::EdgeKey, fracs: &[f64]) -> Vec<Point3<f64>> {
    let c = body
        .get_curve_geom(body.get_edge(edge).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap();
    let (t0, t1) = c.params();
    fracs
        .iter()
        .map(|f| c.carrier().eval(t0 + f * (t1 - t0)))
        .collect()
}

/// **A body holding stations is construction state** (tier 3's check
/// 11, maximal edges): the at-rest gate refuses it with one
/// `JoinableVertexAtRest` at each of `stations` and nothing else, so no
/// door that reads a finished body (props, a boolean's operands) takes
/// it. `stations` are where the construction put them
/// ([`split_points`]), so the gate's reading is checked against the
/// construction, not against the predicate it reads by.
#[track_caller]
pub fn construction_state(body: &Body<f64>, stations: &[Point3<f64>]) {
    let findings = topo::finish(topo::Built::of(body.clone()), Tol::witness())
        .map(|_| ())
        .expect_err("a body holding stations is not at rest")
        .into_findings();
    let point = |v: topo::VertexKey| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let mut at: Vec<Point3<f64>> = findings
        .iter()
        .filter_map(|e| match e {
            topo::ValidationError::JoinableVertexAtRest { vertex } => Some(point(*vertex)),
            _ => None,
        })
        .collect();
    assert_eq!(
        at.len(),
        findings.len(),
        "the gate refuses the stations and nothing else: {findings:?}"
    );
    assert_eq!(at.len(), stations.len(), "one finding per station: {at:?}");
    for s in stations {
        let i = at.iter().position(|p| (*p - *s).norm() < 1e-12);
        assert!(i.is_some(), "no finding at the station {s:?}: {at:?}");
        at.swap_remove(i.unwrap());
    }
}

/// The plate `[−1, 1]² × [0, 1]` with a hole of radius `hole` drawn as
/// `arcs` equal arcs, its bottom rim filleted at `r` through
/// `sweep::blend::fillet_edges`: the band is one face with one slit.
pub fn filleted_plate(hole: f64, r: f64, arcs: usize) -> AtRestBody<f64> {
    let square = bulge_loop(vec![
        (Point2::new(-1.0, -1.0), 0.0),
        (Point2::new(1.0, -1.0), 0.0),
        (Point2::new(1.0, 1.0), 0.0),
        (Point2::new(-1.0, 1.0), 0.0),
    ]);
    #[allow(clippy::cast_precision_loss)]
    let n = arcs as f64;
    let rim = bulge_loop(
        (0..arcs)
            .map(|k| {
                #[allow(clippy::cast_precision_loss)]
                let a = core::f64::consts::TAU * k as f64 / n;
                (
                    Point2::new(hole * a.cos(), -hole * a.sin()),
                    -(core::f64::consts::PI / (2.0 * n)).tan(),
                )
            })
            .collect(),
    );
    let vp = Profile::new(SketchPlane::xy(), vec![square, rim])
        .validate(Tol::witness())
        .expect("the holed plate validates");
    let extrusion = sweep::Extrusion::straight(1.0, sweep::ExtrudeSide::Along);
    let body = sweep::extrude(&vp, extrusion, Tol::witness())
        .expect("the plate extrudes")
        .body
        .into_body();
    let bottom_rim: Vec<topo::EdgeKey> = body
        .edges()
        .filter(|(_, e)| {
            matches!(
                body.get_curve_geom(e.curve)
                    .and_then(|g| g.certified())
                    .map(|c| c.carrier()),
                Some(geom::Curve3::Circle(c)) if c.frame().origin().z == 0.0
            )
        })
        .map(|(k, _)| k)
        .collect();
    assert_eq!(bottom_rim.len(), arcs, "the bottom rim is the hole's arcs");
    let at_rest = sweep::test_support::at_rest(&body, Tol::witness());
    sweep::blend::fillet_edges(&at_rest, &bottom_rim, r, Tol::witness())
        .expect("the rim fillets")
        .body
}
