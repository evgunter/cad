//! Reviewer probes of PR 9642 (placement at the trim's certified error).
//! Each prints what it measured; the asserts are the claims under test.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::too_many_lines
)]

use geom_core::{Band, Point3, Real, Tol, Vec3};

use crate::cell_region::{BoundaryStop, CellRegion, Trim, cell_region, lift_boundary};
use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use crate::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

fn arcs<T: geom_core::Decide + geom_core::CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
) -> Vec<Trim> {
    lift_boundary(body, face)
        .iter()
        .filter_map(|s| match s {
            BoundaryStop::Arc(_, t) => Some(*t),
            _ => None,
        })
        .collect()
}

fn vertices<T: geom_core::Decide + geom_core::CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
) -> Vec<Trim> {
    lift_boundary(body, face)
        .iter()
        .filter_map(|s| match s {
            BoundaryStop::Vertex(_, t) => Some(*t),
            _ => None,
        })
        .collect()
}

fn census(body: &Body<f64>) -> (usize, usize) {
    let mut certified = 0;
    let mut all = 0;
    for (f, _) in body.faces() {
        for t in arcs(body, f) {
            all += 1;
            if matches!(t, Trim::Certified(_)) {
                certified += 1;
            }
        }
    }
    (certified, all)
}

fn cube() -> Body<f64> {
    let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol()).body;
    describe_as_intersections(&mut body, tol());
    body
}

/// P1. A finished body moved by an isometry: how many of its arcs still
/// read `Certified`.
#[test]
fn review_p1_a_moved_body_keeps_or_loses_its_certified_trims() {
    use crate::test_support::Finishing;
    let body = cube();
    println!("P1 built cube: {:?}", census(&body));
    let finished = body.finished("the cube", tol());
    println!("P1 finished cube: {:?}", census(&finished));
    for (what, motion) in [
        (
            "translated",
            geom_core::RigidMotion::translation(Vec3::new(0.25, 0.5, 0.125)).unwrap(),
        ),
        (
            "translated by zero",
            geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, 0.0)).unwrap(),
        ),
    ] {
        use crate::FinishedBody;
        let moved = finished.moved(&motion, tol()).expect("moves");
        println!("P1 {what}: {:?}", census(&moved));
    }
}

/// P2. The drum's circles: what their trims read, and whether a circle
/// restated off its locus that still certifies lies within the trim's
/// `m` of the cap's plane and the wall's cylinder.
#[test]
fn review_p2_a_restated_circle_lies_within_its_trims_error() {
    let eps = band().zero();
    let (radius, height) = (1.0, 1.0);
    let base = crate::test_support_fixtures::seamless_drum::<f64>(radius, height, tol());
    for (f, _) in base.faces() {
        println!(
            "P2 drum face {f:?} {:?}: arcs {:?} vertices {:?}",
            base.face(f).unwrap().surface().map(geom::Surface::kind),
            arcs(&base, f),
            vertices(&base, f)
        );
    }
    let edge = base
        .edges()
        .map(|(k, _)| k)
        .find(|&e| {
            let c = base.edge(e).and_then(|e| e.certified()).unwrap();
            (c.carrier().eval(c.params().0).z - height).abs() < 1e-6
        })
        .expect("the top circle");
    let curve = base.edge(edge).and_then(|e| e.certified()).unwrap().clone();
    println!("P2 top circle: {:?}", curve.description());
    let geom::Curve3::Circle(circle) = curve.carrier() else {
        panic!("a circle")
    };
    let frame = circle.frame();
    let (o, n, u) = (frame.origin(), circle.axis_unit().get(), circle.u_ref());
    let side = u.cross(n);
    let (t0, t1) = curve.params();
    let steps = [-0.9, -0.45, 0.0, 0.45, 0.9];
    let (mut tried, mut passed, mut worst_plane, mut worst_wall) = (0, 0, 0.0_f64, 0.0_f64);
    let mut violations = Vec::new();
    for sx in steps {
        for dr in steps {
            for cz in steps {
                for tilt in steps {
                    tried += 1;
                    let a = tilt * eps / radius;
                    let axis = n * a.cos() + side * a.sin();
                    let new_frame =
                        geom::Frame::new(o + u * (sx * eps) + n * (cz * eps), axis, u);
                    let carrier = geom::Curve3::Circle(geom::Circle::new(
                        new_frame,
                        geom_core::Size::fixture(radius + dr * eps),
                    ));
                    let (mut d_plane, mut d_wall) = (0.0_f64, 0.0_f64);
                    for i in 0..=2000 {
                        let t = t0 + (t1 - t0) * f64::from(i) / 2000.0;
                        let p: Point3<f64> = carrier.eval(t);
                        d_plane = d_plane.max((p.z - height).abs());
                        d_wall = d_wall.max((p.x.hypot(p.y) - radius).abs());
                    }
                    let mut body = base.clone();
                    let spec = geom_brep::EdgeCurveSpec {
                        description: curve.restated_description(),
                        carrier,
                        param_start: t0,
                        param_end: t1,
                    };
                    if body.set_edge_curve(edge, spec, tol()).is_err() {
                        continue;
                    }
                    passed += 1;
                    for (f, _) in body.faces() {
                        let Ok(surface) = body.face(f).unwrap().surface() else {
                            continue;
                        };
                        let plane = matches!(surface, geom::Surface::Plane { .. });
                        if plane && (surface.eval_at(0.0, 0.0).z - height).abs() > 1e-6 {
                            // The bottom cap: not this edge's face.
                            continue;
                        }
                        let d = if plane { d_plane } else { d_wall };
                        let trims = arcs(&body, f);
                        let m = trims
                            .iter()
                            .map(|t| match t {
                                Trim::Certified(m) => *m,
                                Trim::Band => f64::INFINITY,
                            })
                            .fold(0.0_f64, f64::max);
                        if !m.is_finite() {
                            continue;
                        }
                        if plane {
                            worst_plane = worst_plane.max(d / m);
                        } else {
                            worst_wall = worst_wall.max(d / m);
                        }
                        if d > m * (1.0 + 1e-6) {
                            violations.push((sx, dr, cz, tilt, plane, d / m));
                        }
                    }
                }
            }
        }
    }
    println!(
        "P2 restated circles: {tried} tried, {passed} certified; worst measured miss over m: \
         plane {worst_plane:.4}, wall {worst_wall:.4}; violations {violations:?}"
    );
    assert!(violations.is_empty(), "a Certified trim past its m");
}

/// P3. The cube's top edge restated toward each side by up to its
/// error, its line also off in z: every cell `Inside` has its centre in
/// the region the stored line bounds, every cell `Outside` out of it.
#[test]
fn review_p3_cells_beside_a_restated_edge_are_never_placed_wrong() {
    let eps = band().zero();
    for (dy, dz) in [(0.0, 0.0), (-0.9, 0.0), (0.9, 0.0), (0.6, -0.7), (-0.6, -0.7)] {
        let mut body = cube();
        let face = top(&body);
        let edge = body
            .edges()
            .map(|(k, _)| k)
            .find(|&e| {
                let (a, b) = crate::query::edge_ends(&body, e);
                let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                let (p, q): (Point3<f64>, Point3<f64>) = (at(a), at(b));
                p.y.abs() < 1e-12
                    && q.y.abs() < 1e-12
                    && (p.z - 1.0).abs() < 1e-12
                    && (q.z - 1.0).abs() < 1e-12
            })
            .unwrap();
        let curve = body.edge(edge).and_then(|e| e.certified()).unwrap().clone();
        let geom::Curve3::Line(l) = curve.carrier() else {
            panic!()
        };
        let carrier = geom::Curve3::Line(geom::Line {
            origin: l.origin + Vec3::new(0.0, dy * eps, dz * eps),
            dir: l.dir,
        });
        let (t0, t1) = curve.params();
        let spec = geom_brep::EdgeCurveSpec {
            description: curve.restated_description(),
            carrier,
            param_start: t0,
            param_end: t1,
        };
        if let Err(e) = body.set_edge_curve(edge, spec, tol()) {
            println!("P3 ({dy}, {dz})ε: does not certify: {e:?}");
            continue;
        }
        println!(
            "P3 ({dy}, {dz})ε: arcs {:?} vertices {:?}",
            arcs(&body, face),
            vertices(&body, face)
        );
        let mut line = String::new();
        let mut wrong = Vec::new();
        // Along the edge's middle, and beside the corner at x = 0.
        for x in [0.5, 3.0 * eps, 1.2 * eps, 0.3 * eps, -0.3 * eps, -1.5 * eps, -4.0 * eps] {
            line.push_str(&format!("\n   x={:+.1}ε:", x / eps));
            for k in -24..=24 {
                let y = f64::from(k) * 0.25 * eps;
                let r = region_at(&body, face, x, y);
                line.push(match r {
                    CellRegion::Inside => 'I',
                    CellRegion::Outside => 'O',
                    CellRegion::Undecided => '.',
                });
                // The region the stored loop bounds, to within what it
                // leaves open: x in [0, 1] and y past the stored line.
                let inside = y > dy * eps && x > 0.0 && x < 1.0;
                let slack = eps;
                let near = (y - dy * eps).abs() < slack || x.abs() < slack && y > -slack + dy.min(0.0) * eps;
                if !near
                    && ((r == CellRegion::Inside && !inside)
                        || (r == CellRegion::Outside && inside))
                {
                    wrong.push((x / eps, y / eps, r));
                }
                if near && r != CellRegion::Undecided {
                    println!("P3 decided within ε of the stored trim: x={:.2}ε y={:.2}ε {r:?}", x / eps, y / eps);
                }
            }
        }
        println!("P3 y from -6ε to 6ε by ε/4:{line}");
        assert!(wrong.is_empty(), "({dy}, {dz}): {wrong:?}");
    }
}

fn top(body: &Body<f64>) -> FaceKey {
    body.faces()
        .map(|(k, _)| k)
        .find(|&k| match body.face(k).unwrap().surface().unwrap() {
            geom::Surface::Plane { frame } => {
                let n = frame.axis_unit().get();
                n.z.abs() > 0.9 && (frame.origin().z - 1.0).abs() < 1e-12
            }
            _ => false,
        })
        .unwrap()
}

fn region_at(body: &Body<f64>, face: FaceKey, x: f64, y: f64) -> CellRegion {
    let h = 5e-14;
    let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap() else {
        unreachable!()
    };
    let p = Point3::new(x, y, 1.0) - frame.origin();
    let (u, v) = (p.dot(frame.u_ref()), p.dot(frame.v_ref()));
    cell_region(body, face, (u - h, u + h), (v - h, v + h), band())
}

fn place(turned: bool, p: [f64; 3]) -> [f64; 3] {
    if turned {
        let q = crate::test_support_meeting::Pose::turn("turned", [1.0, 2.0, 3.0], 0.7, [0.0; 3])
            .at(p);
        [q.x, q.y, q.z]
    } else {
        p
    }
}

fn short(v: &Embedding) -> String {
    let s = format!("{v:?}");
    s.chars().take(48).collect()
}

/// A box `2s × s × s` and a post in one body, the post's first side the
/// plane through `profile[0] → profile[1]`, asked against the box's top.
macro_rules! pierced {
    ($t:ty, $turned:expr, $profile:expr) => {{
        let s = 1e6 * band().escalate();
        let mut body = crate::Body::<$t>::new();
        let turned: bool = $turned;
        let at = |dz: f64| {
            move |x: f64, y: f64, z: f64| {
                let [px, py, pz] = place(turned, [x, y, z + dz]);
                Point3::new(<$t>::from_f64(px), <$t>::from_f64(py), <$t>::from_f64(pz))
            }
        };
        let rect = [(0.0, 0.0), (2.0 * s, 0.0), (2.0 * s, s), (0.0, s)];
        let below = prism_ops(&mut body, &rect, (0.0, s), at(0.0), FaceGeometry::Certified, tol());
        let profile: Vec<(f64, f64)> = $profile;
        let post = prism_ops(
            &mut body,
            &profile,
            (0.0, s),
            at(0.6 * s),
            FaceGeometry::Certified,
            tol(),
        );
        describe_as_intersections(&mut body, tol());
        match crate::geometric(&body, tol()) {
            Err(e) => format!("not geometric: {}", format!("{e:?}").chars().take(60).collect::<String>()),
            Ok(g) => {
                let started = std::time::Instant::now();
                let report = embedded(
                    &g,
                    vec![below.seed.face, post.sides[0].face],
                    band(),
                    Budgets {
                        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                        max_cell_pairs: 65_536,
                    },
                );
                assert!(
                    !(matches!(report.verdict, Embedding::Embedded) && MUST_NOT_EMBED.with(std::cell::Cell::get)),
                    "a crossing read Embedded"
                );
                format!("{} ({:.2}s)", short(&report.verdict), started.elapsed().as_secs_f64())
            }
        }
    }};
}

std::thread_local! {
    static MUST_NOT_EMBED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The post whose first side is the plane `y = d`, the post past it.
fn parallel_post(d: f64) -> Vec<(f64, f64)> {
    let s = 1e6 * band().escalate();
    vec![
        (0.25 * s, d),
        (0.75 * s, d),
        (0.75 * s, d + 0.5 * s),
        (0.25 * s, d + 0.5 * s),
    ]
}

/// The post whose first side is the plane `x + y = c`, cutting the
/// box's top's corner at the origin, the post outside it.
fn corner_post(c: f64) -> Vec<(f64, f64)> {
    let s = 1e6 * band().escalate();
    let r = std::f64::consts::FRAC_1_SQRT_2;
    let (l, w) = (0.25 * s, 0.5 * s);
    let mid = (c / 2.0, c / 2.0);
    let a = (mid.0 - l * r, mid.1 + l * r);
    let b = (mid.0 + l * r, mid.1 - l * r);
    vec![b, a, (a.0 - w * r, a.1 - w * r), (b.0 - w * r, b.1 - w * r)]
}

/// The post whose first side is the plane `x = s`, reaching `d` past
/// the top's edge `y = 0` into the top: the crossing is `d` long.
fn poking_post(d: f64) -> Vec<(f64, f64)> {
    let s = 1e6 * band().escalate();
    vec![
        (s, d),
        (s, d - 0.5 * s),
        (s + 0.5 * s, d - 0.5 * s),
        (s + 0.5 * s, d),
    ]
}

/// P5. A post's side crossing the box's top beside the top's certified
/// edge, and across its corner: never `Embedded` where it crosses.
#[test]
fn review_p5_a_crossing_beside_a_certified_trim_is_never_embedded() {
    let eps = band().zero();
    for turned in [false, true] {
        for k in [0.5, 2.0, 5.0, 9.0, 15.0, 40.0] {
            MUST_NOT_EMBED.with(|m| m.set(true));
            println!(
                "P5 turned={turned} side y=+{k}ε (crosses): f64 {} | Interval {}",
                pierced!(f64, turned, parallel_post(k * eps)),
                pierced!(geom_core::interval::Interval, turned, parallel_post(k * eps)),
            );
        }
        for k in [2.0, 5.0, 9.0] {
            // Within the band of the top's edge and not crossing it: valid
            // answers are a refusal or a coincidence, never Embedded.
            MUST_NOT_EMBED.with(|m| m.set(true));
            println!(
                "P5 turned={turned} side y=-{k}ε (in band, apart): f64 {} | Interval {}",
                pierced!(f64, turned, parallel_post(-k * eps)),
                pierced!(geom_core::interval::Interval, turned, parallel_post(-k * eps)),
            );
        }
        MUST_NOT_EMBED.with(|m| m.set(false));
        println!(
            "P5 turned={turned} side y=-15ε (past the band): f64 {}",
            pierced!(f64, turned, parallel_post(-15.0 * eps)),
        );
        for k in [3.0, 8.0, 25.0, 60.0] {
            MUST_NOT_EMBED.with(|m| m.set(k > 12.0));
            println!(
                "P5 turned={turned} corner cut x+y={k}ε: f64 {} | Interval {}",
                pierced!(f64, turned, corner_post(k * eps)),
                pierced!(geom_core::interval::Interval, turned, corner_post(k * eps)),
            );
        }
        for k in [3.0, 8.0, 25.0, 60.0] {
            MUST_NOT_EMBED.with(|m| m.set(k > 12.0));
            println!(
                "P5 turned={turned} poke {k}ε past the edge: f64 {} | Interval {}",
                pierced!(f64, turned, poking_post(k * eps)),
                pierced!(geom_core::interval::Interval, turned, poking_post(k * eps)),
            );
        }
    }
}

/// P6. The band `place` hands the point door is also the band of its
/// held-on-carrier check: how large a turned box may be before the
/// station of a cell far inside a face panics there.
#[test]
fn review_p6_the_held_check_reads_the_placement_band() {
    for scale in [1.0, 1e2, 1e3, 1e4, 1e5, 3e5, 1e6, 3e6] {
        let l: f64 = scale;
        let mut body = crate::Body::<f64>::new();
        let at = move |x: f64, y: f64, z: f64| {
            let [px, py, pz] = place(true, [x, y, z]);
            Point3::new(px, py, pz)
        };
        let rect = [(0.0, 0.0), (l, 0.0), (l, l), (0.0, l)];
        let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let ops = prism_ops(&mut body, &rect, (0.0, l), at, FaceGeometry::Certified, tol());
            describe_as_intersections(&mut body, tol());
            ops
        }));
        let Ok(ops) = built else {
            println!("P6 scale {scale:e}: the box does not build");
            continue;
        };
        let mut line = format!("P6 scale {scale:e}:");
        for (name, face) in [("top", ops.seed.face), ("side", ops.sides[0].face)] {
            let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap() else {
                unreachable!()
            };
            let trims = arcs(&body, face);
            let mut worst = 0.0_f64;
            let mut panics = 0;
            let mut decided = 0;
            for (fx, fy) in [(0.5, 0.5), (0.3, 0.7), (0.9, 0.2), (0.123, 0.456), (0.77, 0.81)] {
                let p = if name == "top" {
                    at(fx * l, fy * l, l)
                } else {
                    at(fx * l, 0.0, fy * l)
                };
                let d = p - frame.origin();
                let (u, v) = (d.dot(frame.u_ref()), d.dot(frame.v_ref()));
                let h = 1e-6 * l;
                let station: Point3<f64> =
                    geom::Surface::Plane { frame }.eval_at(u, v);
                worst = worst.max((station - frame.origin()).dot(frame.axis_unit().get()).abs());
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    cell_region(&body, face, (u - h, u + h), (v - h, v + h), band())
                })) {
                    Ok(CellRegion::Undecided) => {}
                    Ok(_) => decided += 1,
                    Err(_) => panics += 1,
                }
            }
            line.push_str(&format!(
                " {name}: trims {:?}, station off its plane by up to {worst:.2e}, {decided} decided, {panics} panics;",
                trims.first()
            ));
        }
        println!("{line}");
    }
}

fn top_trims<T>() -> (Vec<Trim>, Vec<CellRegion>)
where
    T: geom_brep::ScalarLanes + geom_core::CertifiedBounds + crate::props::AtRestPolicy,
{
    let mut body = crate::test_support_fixtures::geometric_cube::<T>(tol()).body;
    describe_as_intersections(&mut body, tol());
    let face = body
        .faces()
        .map(|(k, _)| k)
        .find(|&k| match body.face(k).unwrap().surface().unwrap() {
            geom::Surface::Plane { frame } => {
                let n = frame.axis_unit().get().map(|x| x.lo());
                n.z.abs() > 0.9 && (frame.origin().z.lo() - 1.0).abs() < 1e-12
            }
            _ => false,
        })
        .unwrap();
    let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap() else {
        unreachable!()
    };
    let eps = band().zero();
    let lo = |v: Vec3<T>| Vec3::new(v.x.lo(), v.y.lo(), v.z.lo());
    let o = frame.origin();
    let regions = [-3.0 * eps, 3.0 * eps]
        .map(|y| {
            let p = Point3::new(0.5, y, 1.0) - Point3::new(o.x.lo(), o.y.lo(), o.z.lo());
            let (u, v) = (p.dot(lo(frame.u_ref())), p.dot(lo(frame.v_ref())));
            let h = 5e-14;
            cell_region(&body, face, (u - h, u + h), (v - h, v + h), band())
        })
        .to_vec();
    (arcs(&body, face), regions)
}

/// P7. The described cube's top at each scalar that builds here: its
/// arcs' trims, and the cells 3ε outside and inside its edge.
#[test]
fn review_p7_the_trim_at_each_scalar() {
    println!("P7 f64: {:?}", top_trims::<f64>());
    println!("P7 Interval: {:?}", top_trims::<geom_core::interval::Interval>());
    println!("P7 Sym<f64>: {:?}", top_trims::<geom_core::Sym<f64>>());
    #[cfg(feature = "probe")]
    println!("P7 Probe: {:?}", top_trims::<geom_core::Probe>());
    #[cfg(not(feature = "probe"))]
    println!("P7 Probe: the feature is off in this build");
}
