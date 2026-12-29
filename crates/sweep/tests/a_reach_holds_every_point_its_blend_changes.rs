//! **What a blend changes lies in the reach it was metered by.** The reach
//! is where a blend looks for what stands in its way, so a point that is
//! material before the blend and void after, or the other way, and lies in
//! no region of the reach, is a point where an obstacle would be built
//! through. Each row here builds blends and holds to the regions the carve
//! metered, box and all, every edge of a face the blend made, which lies
//! on the border of what changed, and every sampled point the two bodies
//! read on different sides. It holds two readings to the converse: a point well inside the
//! exact core has changed side, and one well inside what a planar support
//! reads as replaced is on that support no more.
//!
//! The rows take the shapes whose regions close in different ways: a ruling
//! between leaning ends, an edge shorter than its band, a slot across it, a corner patch of
//! flat walls and of round ones, a turn, a mixed corner, a run over arcs, and a rim about an axis.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::{Band, Point2, Point3, RigidMotion, UnitVec3, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::blend::BlendKind;
use sweep::test_support::{at_rest, reach_depths, realized};
use test_utils::fuzz::{self, Rng};
use topo::solid_contain::{SolidContainment, SolidFaces, point_in_solid_faces};
use topo::{Body, BooleanOp, EdgeKey};

use crate::band_mixed_corner::{flush_at, inset_at, tol};

type V = (f64, f64, f64);

/// How far outside every region a changed point must stand to count, and
/// inside a core an unchanged one.
const CLEAR: f64 = 1e-6;

/// What the cases of one row came to.
#[derive(Debug, Default)]
struct Tally {
    outcomes: BTreeMap<String, u32>,
    /// Points that changed side.
    changed: u32,
    /// Points of a support read as replaced.
    replaced: u32,
    /// Changed points in no region, unchanged ones in a core, and ones of
    /// a support read as replaced that are there still.
    bad: Vec<String>,
}

fn outline(
    loops: Vec<Vec<V>>,
) -> Option<(profile::ValidatedProfile<f64>, profile::CanonicalStructure)> {
    let loops = loops
        .into_iter()
        .map(|l| {
            let l = l.into_iter().map(|(x, y, b)| (Point2::new(x, y), b));
            bulge_loop(l.collect())
        })
        .collect();
    Profile::new(SketchPlane::xy(), loops)
        .validate_recording(tol())
        .ok()
}

fn slab(points: Vec<V>, foot: f64, depth: f64) -> Option<Body<f64>> {
    let (shape, _) = outline(vec![points])?;
    let side = sweep::ExtrudeSide::Along;
    let made = sweep::extrude(
        &shape,
        sweep::Extrusion::Distance {
            depth,
            side,
            slide: None,
        },
        tol(),
    )
    .ok()?;
    let up = RigidMotion::translation(Vec3::new(0.0, 0.0, foot)).unwrap();
    topo::transform_rigid(&made.body.into_body(), &up).ok()
}

fn cube(k: f64) -> Body<f64> {
    let square = vec![(-k, -k, 0.0), (k, -k, 0.0), (k, k, 0.0), (-k, k, 0.0)];
    slab(square, -k, 2.0 * k).expect("a cube")
}

/// `body` without what lies past the plane through `at` with normal `n`.
fn cut(body: &Body<f64>, at: Point3<f64>, n: Vec3<f64>) -> Body<f64> {
    let tool = cube(40.0);
    let up = RigidMotion::translation(Vec3::new(0.0, 0.0, 40.0)).unwrap();
    let tool = topo::transform_rigid(&tool, &up).unwrap();
    let to = RigidMotion::aimed(at, UnitVec3::along(n)).unwrap();
    let tool = topo::transform_rigid(&tool, &to).unwrap();
    realized(BooleanOp::Subtract, body, &tool, tol())
}

/// The void of `body`'s shape in a block round it.
fn pocket(body: &Body<f64>) -> Body<f64> {
    realized(BooleanOp::Subtract, &cube(20.0), body, tol())
}

fn only_solid(body: &Body<f64>) -> topo::SolidKey {
    let mut solids = body.solids().map(|(key, _)| key);
    let one = solids.next().expect("a solid");
    assert!(solids.next().is_none(), "one solid");
    one
}

fn vertex(body: &Body<f64>, v: topo::VertexKey) -> Point3<f64> {
    topo::readback::vertex_point(body, v).unwrap()
}

/// The edges both of whose ends are `on`.
fn edges_on(body: &Body<f64>, on: impl Fn(Point3<f64>) -> bool) -> Vec<EdgeKey> {
    let mut edges = topo::query::all_edges(body);
    edges.retain(|&e| {
        let (a, b) = body.edge_vertices(e).unwrap();
        on(vertex(body, a)) && on(vertex(body, b))
    });
    edges
}

/// Points along `edge`.
fn along(body: &Body<f64>, edge: EdgeKey) -> Vec<Point3<f64>> {
    let stored = body.stored_curve(edge).unwrap();
    let (t0, t1) = stored.params();
    (0..=4)
        .map(|k| stored.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 4.0))
        .collect()
}

impl Tally {
    /// Blends `edges` of `body`, and holds `count` points about the blend
    /// to its reach.
    fn case(
        &mut self,
        what: &str,
        (body, edges): (&Body<f64>, &[EdgeKey]),
        (kind, size): (BlendKind, f64),
        (rng, count): (&mut Rng, usize),
    ) {
        let operand = at_rest(body, tol());
        let built = match kind {
            BlendKind::Fillet => sweep::fillet::fillet_edges(&operand, edges, size, tol()),
            BlendKind::Chamfer => sweep::chamfer::chamfer_edges(&operand, edges, size, tol()),
        };
        let after = match built {
            Ok(out) => out.body,
            Err(why) => {
                let why = format!("{:?}", why.error);
                let name = why.split([' ', '(']).next().unwrap_or("?").to_owned();
                *self.outcomes.entry(name).or_default() += 1;
                return;
            }
        };
        *self.outcomes.entry("built".to_owned()).or_default() += 1;
        // The edges of the faces the blend made, which lie on the border of
        // what changed: a blend keeps the keys of the faces it keeps.
        let border: Vec<Point3<f64>> = topo::query::all_edges(&after)
            .into_iter()
            .filter(|&e| {
                topo::edge_faces(&after, e)
                    .iter()
                    .any(|&f| body.get_face(f).is_none())
            })
            .flat_map(|e| along(&after, e))
            .collect();
        assert!(!border.is_empty(), "{what}: the blend made a face");
        let mut pool = border.clone();
        pool.extend(edges.iter().flat_map(|&e| along(body, e)));
        let sized = (kind, size);
        let depths =
            reach_depths(body, edges, sized, &border, tol()).expect("a built blend's reach");
        let worst = border
            .iter()
            .zip(depths)
            .max_by(|a, b| a.1.region.total_cmp(&b.1.region));
        if let Some((x, d)) = worst.filter(|(_, d)| d.region > CLEAR) {
            let by = d.region;
            self.bad.push(format!(
                "{what}, {kind:?} {size}: a band's edge outside its reach, by {by:.3e} at {x:?}"
            ));
        }
        let points: Vec<Point3<f64>> = (0..count)
            .map(|_| {
                let base = pool[rng.below(pool.len())];
                let mut near = pool.clone();
                near.sort_by(|a, b| base.distance(*a).total_cmp(&base.distance(*b)));
                let mut x = Vec3::new(0.0, 0.0, 0.0);
                let mut total = 0.0;
                for _ in 0..4 {
                    let w = -rng.unit().max(1e-12).ln();
                    x = x + (near[rng.below(near.len().min(24))] - Point3::origin()) * w;
                    total += w;
                }
                let j = 0.02 * size;
                let jitter = Vec3::new(rng.range(-j, j), rng.range(-j, j), rng.range(-j, j));
                Point3::origin() + x / total + jitter
            })
            .collect();
        let band = Band::linear(tol()).unwrap();
        let depths = reach_depths(body, edges, (kind, size), &points, tol())
            .expect("the reach of a built blend");
        let (was, is) = (
            SolidFaces::of(body, only_solid(body)).unwrap(),
            SolidFaces::of(&after, only_solid(&after)).unwrap(),
        );
        let side =
            |faces: &SolidFaces<'_, f64>, x| match point_in_solid_faces(faces, x, band, tol()) {
                Ok(SolidContainment::In) => Some(true),
                Ok(SolidContainment::Out) => Some(false),
                _ => None,
            };
        let (mut out, mut idle) = (Vec::new(), Vec::new());
        for (x, d) in points.into_iter().zip(depths) {
            let (Some(a), Some(b)) = (side(&was, x), side(&is, x)) else {
                continue;
            };
            if a != b {
                self.changed += 1;
                if d.region > CLEAR {
                    out.push((d.region, x));
                }
            } else if d.core < -CLEAR {
                idle.push((d.core, x));
            }
        }
        let mut kept = Vec::new();
        for (face, at, n) in Self::strip_points(body, edges, size, (rng, count / 4)) {
            let depths = reach_depths(body, edges, (kind, size), &at, tol())
                .expect("the reach of a built blend");
            for (x, d) in at.into_iter().zip(depths) {
                let deep = d.replaced.get(&face).is_some_and(|d| *d < -0.1 * size);
                let on = |faces| {
                    let step = n * (1e-3 * size);
                    let sides = (side(faces, x + step), side(faces, x - step));
                    matches!(sides, (Some(a), Some(b)) if a != b)
                };
                if deep && on(&was) {
                    self.replaced += 1;
                    if on(&is) {
                        kept.push((d.replaced[&face], x));
                    }
                }
            }
        }
        for (what_of, mut found) in [
            ("changed outside its reach", out),
            ("in a core, unchanged", idle),
            ("read as replaced, there still", kept),
        ] {
            found.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
            if let Some((d, x)) = found.first() {
                let n = found.len();
                self.bad.push(format!(
                    "{what}, {kind:?} {size}: {n} {what_of}, by {d:.3e} at {x:?}"
                ));
            }
        }
    }

    /// Points of the plane of each planar support of each straight edge,
    /// about the strip along the edge and past both its ends.
    fn strip_points(
        body: &Body<f64>,
        edges: &[EdgeKey],
        size: f64,
        (rng, count): (&mut Rng, usize),
    ) -> Vec<(topo::FaceKey, Vec<Point3<f64>>, Vec3<f64>)> {
        let mut strips = Vec::new();
        for &e in edges {
            if !matches!(
                body.stored_curve(e).unwrap().carrier(),
                geom::Curve3::Line(_)
            ) {
                continue;
            }
            let ends = along(body, e);
            let (a, b) = (ends[0], ends[4]);
            let long = a.distance(b);
            let tau = (b - a) / long;
            for f in topo::edge_faces(body, e) {
                let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(f) else {
                    continue;
                };
                let n = frame.axis();
                let across = n.cross(tau);
                let at = (0..count)
                    .map(|_| {
                        // Half of them by an end, where a strip stops.
                        let near = rng.range(-2.0 * size, 2.0 * size);
                        let t = match rng.below(4) {
                            0 => near,
                            1 => long + near,
                            _ => rng.range(-2.0 * size, long + 2.0 * size),
                        };
                        a + tau * t + across * rng.range(-1.5 * size, 1.5 * size)
                    })
                    .collect();
                strips.push((f, at, n));
            }
        }
        strips
    }

    fn close(self, what: &str) {
        eprintln!(
            "{what}: {:?}, {} points changed, {} replaced",
            self.outcomes, self.changed, self.replaced
        );
        assert!(
            self.bad.is_empty(),
            "{what}\n{}\n{}",
            self.bad.join("\n"),
            fuzz::replay()
        );
    }
}

fn kind(rng: &mut Rng) -> BlendKind {
    if rng.below(2) == 0 {
        BlendKind::Fillet
    } else {
        BlendKind::Chamfer
    }
}

/// An outline with a corner at the origin between two traces `open`
/// radians apart, each a line or an arc bent to either side, closed round
/// the back.
fn wedge(rng: &mut Rng) -> Vec<V> {
    let open = rng.range(0.3, 2.8);
    // Each trace: its end, and its bulge running from the corner.
    let mut trace = |angle: f64, way: f64| {
        let long = rng.range(1.2, 2.5);
        if rng.below(3) == 0 {
            return ((long * angle.cos(), long * angle.sin()), 0.0);
        }
        // An arc that leaves the corner along `angle`, turning by `turn`.
        let turn = way * rng.range(0.4, 2.2) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let chord = angle + turn / 2.0;
        ((long * chord.cos(), long * chord.sin()), (turn / 4.0).tan())
    };
    let (a, ba) = trace(0.0, 1.0);
    let (b, bb) = trace(open, -1.0);
    let back = open / 2.0;
    let far = (3.0 * back.cos(), 3.0 * back.sin());
    vec![
        (0.0, 0.0, ba),
        (a.0, a.1, 0.0),
        (far.0, far.1, 0.0),
        (b.0, b.1, -bb),
    ]
}

/// A ruling between two leaning ends, at any length: the end planes, the
/// window's pad and the sector over plane and cylinder supports, on both
/// material sides.
#[test]
fn a_ruling_between_leaning_ends() {
    let mut rng = fuzz::start("a ruling between leaning ends");
    let mut t = Tally::default();
    for _ in 0..fuzz::scaled(12) {
        let shape = wedge(&mut rng);
        let flat = shape.iter().all(|p| p.2 == 0.0);
        let Some(mut bar) = slab(shape, -12.0, 24.0) else {
            continue;
        };
        let long = rng.range(0.15, 3.0);
        let mut leans = Vec::new();
        for (z, up) in [(0.0, -1.0), (long, 1.0)] {
            let lean = (rng.range(-2.5, 2.5), rng.range(-2.5, 2.5));
            leans.push(lean);
            bar = cut(
                &bar,
                Point3::new(0.0, 0.0, z),
                Vec3::new(-lean.0, -lean.1, 1.0) * up,
            );
        }
        if rng.below(3) == 0 {
            bar = pocket(&bar);
        }
        let edges = edges_on(&bar, |p| p.x.hypot(p.y) < 1e-9);
        // A ruled chamfer stands on planes alone.
        let kind = if flat {
            kind(&mut rng)
        } else {
            BlendKind::Fillet
        };
        let size = rng.log_uniform(0.05, 1.0);
        let what = format!("{long} long, ends {leans:?}");
        t.case(&what, (&bar, &edges), (kind, size), (&mut rng, 600));
    }
    t.close("a ruling between leaning ends");
}

/// The rod whose far foot stands farther round the wall from the edge than
/// the ball's centre does, its end leaning either way over the ruling.
#[test]
fn a_far_foot_at_a_leaning_end() {
    let mut rng = fuzz::start("a far foot at a leaning end");
    let mut t = Tally::default();
    let (half, round) = (0.75f64.sqrt(), 4.0 * core::f64::consts::PI / 3.0);
    let ring = vec![(-half, -0.5, 0.0), (half, -0.5, (round / 4.0).tan())];
    let rod = slab(ring, 0.0, 9.0).expect("a rod");
    for lean in [2.0, -1.0] {
        let end = cut(
            &rod,
            Point3::new(0.0, -0.5, 4.5),
            Vec3::new(0.0, -lean, 1.0),
        );
        let edges = edges_on(&end, |p| {
            (p.x + half).abs() < 1e-9 && (p.y + 0.5).abs() < 1e-9
        });
        let about = (&mut rng, 1500);
        t.case(
            &format!("a rod, lean {lean}"),
            (&end, &edges),
            (BlendKind::Fillet, 0.745),
            about,
        );
    }
    t.close("a far foot at a leaning end");
}

/// A rod of any height, its fillet near the largest it takes, so the far
/// foot stands well round the wall, and both ends leaning about toward it.
#[test]
fn a_rod_of_any_height() {
    let mut rng = fuzz::start("a rod of any height");
    let mut t = Tally::default();
    for _ in 0..fuzz::scaled(6) {
        // The flat at height `-h`, its ends at `±x` on the unit circle.
        let h = rng.range(-0.7, 0.8);
        let x = (1.0f64 - h * h).sqrt();
        let r = (1.0 + h) / 2.0 * rng.range(0.7, 0.98);
        // The ball's centre, and the wall's foot from the edge.
        let cy = r - h;
        let cx = -((1.0 - r).powi(2) - cy * cy).max(0.0).sqrt();
        let m = cx.hypot(cy).max(1e-9);
        let far = (cx / m + x, cy / m + h);
        let turn = core::f64::consts::PI + 2.0 * h.asin();
        let ring = vec![(-x, -h, 0.0), (x, -h, (turn / 4.0).tan())];
        let mut rod = slab(ring, -12.0, 24.0).expect("a rod");
        let long = rng.range(0.3, 4.0);
        let mut leans = Vec::new();
        for (z, up) in [(0.0, -1.0), (long, 1.0)] {
            let (way, k) = (
                far.1.atan2(far.0) + rng.range(-0.6, 0.6),
                rng.range(-2.5, 2.5),
            );
            let lean = (k * way.cos(), k * way.sin());
            leans.push(lean);
            rod = cut(
                &rod,
                Point3::new(-x, -h, z),
                Vec3::new(-lean.0, -lean.1, 1.0) * up,
            );
        }
        if rng.below(3) == 0 {
            rod = pocket(&rod);
        }
        let edges = edges_on(&rod, |p| (p.x + x).abs() < 1e-9 && (p.y + h).abs() < 1e-9);
        let what = format!("height {h}, {long} long, ends {leans:?}");
        let about = (&mut rng, 400);
        t.case(&what, (&rod, &edges), (BlendKind::Fillet, r), about);
    }
    t.close("a rod of any height");
}

/// A square bar whose crest a slot crosses, one wall of the slot square to
/// the crest and the other leaning by 4, `up` or down the bar; the crest
/// past the square wall stands `step` proud of the other. The two pieces
/// of crest, the one at the leaning wall first.
fn slotted(up: bool, step: f64) -> (Body<f64>, [Vec<EdgeKey>; 2]) {
    let s = if up { 1.0 } else { -1.0 };
    let block = |(x0, x1): (f64, f64), (y0, y1): (f64, f64), (z0, z1): (f64, f64)| {
        let square = vec![(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)];
        slab(square, if up { z0 } else { -z1 }, z1 - z0).expect("a block")
    };
    let mut bar = block((-step, 2.0), (0.0, 2.0), (-4.0, 6.0));
    if step > 0.0 {
        let proud = block((-1.0, 0.0), (-1.0, 3.0), (0.02, 7.0));
        bar = realized(BooleanOp::Subtract, &bar, &proud, tol());
    }
    let slot = block((-1.0, 0.8), (-1.0, 0.8), (0.0, 5.0));
    let slot = cut(
        &slot,
        Point3::new(0.0, 0.0, 0.25 * s),
        Vec3::new(-4.0, 0.0, s),
    );
    let bar = realized(BooleanOp::Subtract, &bar, &slot, tol());
    let crest = |x: f64, far: bool| {
        edges_on(&bar, |p| {
            (p.x - x).abs() < 1e-9 && p.y.abs() < 1e-9 && (p.z * s > 0.2) == far
        })
    };
    let pieces = [crest(0.0, true), crest(-step, false)];
    assert_eq!(
        pieces.each_ref().map(Vec::len),
        [1, 1],
        "the crest's pieces"
    );
    (bar, pieces)
}

/// **A band replaces its support as far as the plane it ends in.** The
/// support runs on round a slot to the crest's other piece, nearer than
/// the band's window reaches: that piece is no part of the strip, so
/// either piece blends alone; and where it stands proud, with both blended,
/// what is left of the support beside it is not read as replaced.
#[test]
fn a_support_that_goes_on_across_a_slot() {
    let mut rng = fuzz::start("a support that goes on across a slot");
    let mut t = Tally::default();
    let mut cases = 0;
    for up in [true, false] {
        for step in [0.0, 0.055] {
            let (bar, [leaning, square]) = slotted(up, step);
            let both = [leaning.clone(), square.clone()].concat();
            for (which, edges) in [("leaning", leaning), ("square", square), ("both", both)] {
                for kind in [BlendKind::Fillet, BlendKind::Chamfer] {
                    cases += 1;
                    let what = format!("up {up}, step {step}, {which}");
                    t.case(&what, (&bar, &edges), (kind, 0.1), (&mut rng, 1500));
                }
            }
        }
    }
    let built = t.outcomes.get("built").copied().unwrap_or(0);
    let outcomes = format!("{:?}", t.outcomes);
    t.close("a support that goes on across a slot");
    assert_eq!(built, cases, "each builds: {outcomes}");
}

/// The corner of three planes at any angles, blended along one, two or all
/// three of its edges: the patch, the mitre, the overrun and the cut-off.
#[test]
fn a_corner_of_three_planes() {
    let mut rng = fuzz::start("a corner of three planes");
    let mut t = Tally::default();
    let cases = fuzz::scaled(12);
    let mut seen = 0;
    while seen < cases {
        let dirs = [0, 1, 2].map(|_| {
            let v = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(0.1, 1.0),
            );
            v / v.norm()
        });
        let det = dirs[0].cross(dirs[1]).dot(dirs[2]);
        if det.abs() < 0.08 {
            continue;
        }
        seen += 1;
        let mut body = cube(9.0);
        for k in 0..3 {
            let n = dirs[(k + 1) % 3].cross(dirs[(k + 2) % 3]) * -det.signum();
            body = cut(&body, Point3::origin(), n);
        }
        body = cut(&body, Point3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 0.0, 1.0));
        if rng.below(3) == 0 {
            body = pocket(&body);
        }
        let mut edges = Vec::new();
        for d in dirs {
            edges.extend(edges_on(&body, |p| {
                (p - Point3::origin()).cross(d).norm() < 1e-9
            }));
        }
        assert_eq!(edges.len(), 3, "the corner's three edges");
        edges.truncate([1, 2, 3, 3][rng.below(4)]);
        let (kind, size) = (kind(&mut rng), rng.log_uniform(0.02, 0.8));
        let what = format!("{} edges along {dirs:?}", edges.len());
        t.case(&what, (&body, &edges), (kind, size), (&mut rng, 600));
    }
    t.close("a corner of three planes");
}

/// The corner of a flat face over two upright walls, round or flat, filleted
/// along all three of its edges, the patch, or along its two rims, the seam.
#[test]
fn a_corner_with_a_round_rim() {
    let mut rng = fuzz::start("a corner with a round rim");
    let mut t = Tally::default();
    // About one drawn shape in seven builds: the rims' far ends are corners
    // too, and most refuse. So it draws until enough have built.
    let wanted = u32::try_from(fuzz::scaled(4)).unwrap();
    let built = |t: &Tally| t.outcomes.get("built").copied().unwrap_or(0);
    for _ in 0..100 * wanted {
        if built(&t) == wanted {
            break;
        }
        let shape = wedge(&mut rng);
        let ends = [shape[1], shape[3]];
        let Some(plate) = slab(shape.clone(), -2.0, 2.0) else {
            continue;
        };
        let on = |p: Point3<f64>, (x, y): (f64, f64)| (p.x - x).hypot(p.y - y) < 1e-9;
        let rims = edges_on(&plate, |p| {
            p.z.abs() < 1e-9 && (on(p, (0.0, 0.0)) || ends.iter().any(|e| on(p, (e.0, e.1))))
        });
        let upright = edges_on(&plate, |p| on(p, (0.0, 0.0)));
        assert_eq!((rims.len(), upright.len()), (2, 1), "the corner's edges");
        let all = rng.below(4) != 0;
        let edges = if all { [rims, upright].concat() } else { rims };
        let size = rng.log_uniform(0.02, 0.4);
        let what = format!("{} edges of {shape:?}", edges.len());
        t.case(
            &what,
            (&plate, &edges),
            (BlendKind::Fillet, size),
            (&mut rng, 400),
        );
    }
    let (got, outcomes) = (built(&t), format!("{:?}", t.outcomes));
    t.close("a corner with a round rim");
    assert_eq!(got, wanted, "enough build: {outcomes}");
}

/// A corner where convex and concave edges meet at the origin, `flush` or
/// inset, at the plan angle `phi`, one of its pair cut `short`; and its
/// edges, the odd one first.
fn mixed(flush: bool, phi: f64, short: f64) -> (Body<f64>, Vec<EdgeKey>) {
    let (body, edges) = if flush {
        flush_at::<f64>(phi)
    } else {
        inset_at::<f64>(phi)
    };
    let rays = edges.map(|e| {
        let (a, b) = body.edge_vertices(e).unwrap();
        let far = [a, b].map(|v| vertex(&body, v) - Point3::origin());
        if far[0].norm() > far[1].norm() {
            far[0]
        } else {
            far[1]
        }
    });
    let end = Point3::origin() + rays[1] * short;
    let body = if short < 0.9 {
        cut(&body, end, rays[1])
    } else {
        body
    };
    let mut edges = Vec::new();
    for ray in rays {
        edges.extend(edges_on(&body, |p| {
            let v = p - Point3::origin();
            v.cross(ray).norm() < 1e-9 && v.dot(ray) > -1e-9
        }));
    }
    (body, edges)
}

/// A corner where convex and concave edges meet, all three blended or the
/// odd one with one of the pair.
#[test]
fn a_corner_that_mixes() {
    let mut rng = fuzz::start("a corner that mixes");
    let mut t = Tally::default();
    for _ in 0..fuzz::scaled(8) {
        let flush = rng.below(2) == 0;
        let phi = if flush {
            rng.range(0.6, 2.5)
        } else {
            rng.range(1.1, 2.0)
        };
        let short = rng.log_uniform(0.05, 1.0);
        let (body, mut edges) = mixed(flush, phi, short);
        if edges.len() != 3 {
            continue;
        }
        edges.truncate([2, 3][rng.below(2)]);
        // The odd edge with one of the pair is a chamfer's alone.
        let kind = if edges.len() == 2 {
            BlendKind::Chamfer
        } else {
            kind(&mut rng)
        };
        let size = rng.log_uniform(0.02, 0.5);
        let what = format!(
            "flush {flush}, plan {phi}, cut to {short}, {} edges",
            edges.len()
        );
        t.case(&what, (&body, &edges), (kind, size), (&mut rng, 600));
    }
    t.close("a corner that mixes");
}

/// **A band is its own material only up to its corner's patch**, where its
/// other end's plane leans past the patch's station: a core read from the
/// two ends together ran on into the patch.
#[test]
fn a_mixed_corner_beside_a_leaning_end() {
    let mut rng = fuzz::start("a mixed corner beside a leaning end");
    let mut t = Tally::default();
    let (body, edges) = mixed(false, 1.289_517_958_092_106, 0.082_001_688_213_272_89);
    let sized = (BlendKind::Chamfer, 0.072_134_329_308_207_14);
    t.case("the corner", (&body, &edges), sized, (&mut rng, 6000));
    assert_eq!(t.outcomes.get("built"), Some(&1), "{:?}", t.outcomes);
    t.close("a mixed corner beside a leaning end");
}

/// The top edges of a plate round a corner of one arc, the two flats
/// running to a cut-off: the sections between links and the arc's wedges.
#[test]
fn a_run_over_an_arc() {
    let mut rng = fuzz::start("a run over an arc");
    let mut t = Tally::default();
    for _ in 0..fuzz::scaled(8) {
        let (turn, r) = (rng.range(0.3, 2.6), rng.range(0.2, 1.5));
        let (la, lb) = (rng.range(0.2, 2.0), rng.range(0.2, 2.0));
        // A flat along +x, an arc turning left by `turn`, a flat on.
        let end = (la + r * turn.sin(), r * (1.0 - turn.cos()));
        let tip = (end.0 + lb * turn.cos(), end.1 + lb * turn.sin());
        let reflex = rng.below(2) == 0;
        let run = [(0.0, 0.0), (la, 0.0), end, tip];
        // The back of the plate, on the material's side of the run.
        let k = if reflex { -4.0 } else { 4.0 };
        let back = [(tip.0 - k * turn.sin(), tip.1 + k * turn.cos()), (0.0, k)];
        let mut points: Vec<V> = run.iter().chain(&back).map(|p| (p.0, p.1, 0.0)).collect();
        points[1].2 = (turn / 4.0).tan();
        let Some(plate) = slab(points, 0.0, 2.0) else {
            continue;
        };
        let edges = edges_on(&plate, |p| {
            (p.z - 2.0).abs() < 1e-9 && run.iter().any(|q| (p.x - q.0).hypot(p.y - q.1) < 1e-9)
        });
        let (kind, size) = (kind(&mut rng), rng.log_uniform(0.03, 0.9));
        let what = format!("arc {r} by {turn}, flats {la} and {lb}, reflex {reflex}");
        t.case(&what, (&plate, &edges), (kind, size), (&mut rng, 300));
    }
    t.close("a run over an arc");
}

/// A rim about an axis between lines and arcs, on both material sides.
/// These poses hardly ever put anything past a cone's apex or behind a
/// chamfer's chord: `a_thin_curved_wedge_meets_what_stands_in_its_band`
/// holds the reach there.
#[test]
fn a_rim_about_an_axis() {
    let mut rng = fuzz::start("a rim about an axis");
    let mut t = Tally::default();
    for _ in 0..fuzz::scaled(8) {
        let (spin, at) = (
            rng.range(0.0, core::f64::consts::TAU),
            (rng.range(3.2, 6.0), 0.0),
        );
        let (c, s) = (spin.cos(), spin.sin());
        let turned: Vec<V> = wedge(&mut rng)
            .into_iter()
            .map(|(x, y, b)| (at.0 + c * x - s * y, at.1 + s * x + c * y, b))
            .collect();
        let Some((shape, _)) = outline(vec![turned]) else {
            continue;
        };
        let axis = sweep::RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        };
        let Ok(made) = sweep::revolve(&shape, axis, sweep::Revolution::Full, tol()) else {
            continue;
        };
        let mut body = made.body.into_body();
        if rng.below(3) == 0 {
            body = pocket(&body);
        }
        let edges = edges_on(&body, |p| {
            (p.x.hypot(p.z) - at.0).abs() < 1e-9 && p.y.abs() < 1e-9
        });
        let (kind, size) = (kind(&mut rng), rng.log_uniform(0.03, 1.5));
        let what = format!("rim at {} spun {spin}", at.0);
        t.case(&what, (&body, &edges), (kind, size), (&mut rng, 300));
    }
    t.close("a rim about an axis");
}
