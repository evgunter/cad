//! **A fillet along a closed run of edges that no arm covers is a body**:
//! the rim where a branch leaves a pipe, which the walls' seams cut in
//! three, and the two rims of a hole across a shaft, one a single closed
//! edge and one cut in three. Each is one fitted band, at rest under every
//! tier, meshed closed, and of the volume that its definition gives.
//! Lengths are in metres.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{PI, TAU};

use crate::common::rolling::assert_rolled;
use geom_core::{Arc2, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::blend::build::Blended;
use sweep::blend::{chamfer_edges, fillet_edges};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, ContactMark, EdgeKey, FaceKey};

const PIPE: f64 = 0.010;
const PIPE_LONG: f64 = 0.080;
const BRANCH: f64 = 0.006;
const BRANCH_LONG: f64 = 0.040;
const HOLE: f64 = 0.003;
const BALL: f64 = 0.001;

fn tol() -> Tol {
    Tol::witness()
}

/// A rod of radius `r`, `h` long from `plane`'s origin along its normal.
fn rod(plane: SketchPlane<f64>, r: f64, h: f64) -> AtRestBody<f64> {
    let ring = RawLoop::new([(
        Point2::new(r, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: r,
            sweep: TAU,
        }),
    )]);
    let profile = Profile::new(plane, vec![ring]).validate(tol()).unwrap();
    let depth = Extrusion::Distance {
        depth: h,
        side: ExtrudeSide::Along,
    };
    let made = extrude(&profile, depth, tol()).unwrap().body;
    topo::test_support::finished("rod", made, tol())
}

/// The wide rod, `long` along z and centred on the origin.
fn pipe(long: f64) -> AtRestBody<f64> {
    let foot = Point3::new(0.0, 0.0, -0.5 * long);
    rod(SketchPlane::xy_at(foot), PIPE, long)
}

/// A branch along x on a pipe `long` long.
fn tee(long: f64) -> AtRestBody<f64> {
    let branch = rod(SketchPlane::yz(), BRANCH, BRANCH_LONG);
    let made = topo::union(&pipe(long), &branch, tol()).unwrap();
    made.body().unwrap().body.clone()
}

fn shaft() -> AtRestBody<f64> {
    let back = RigidMotion::translation(Vec3::new(-0.020, 0.0, 0.0)).unwrap();
    let hole = topo::transform_rigid(&*rod(SketchPlane::yz(), HOLE, 0.040), &back).unwrap();
    let hole = topo::test_support::finished("hole", hole, tol());
    let made = topo::subtract(&pipe(PIPE_LONG), &hole, tol()).unwrap();
    made.body().unwrap().body.clone()
}

/// The edges between two cylinders of unlike radii, on the side of x that
/// `side` names.
fn rim(b: &AtRestBody<f64>, side: f64) -> Vec<EdgeKey> {
    b.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (f, g) = topo::readback::edge_sides(b, e).unwrap().faces();
            let walls = [f, g]
                .iter()
                .all(|&f| matches!(b.face_surface(f).unwrap(), geom::Surface::Cylinder { .. }));
            let curve = b.get_edge(e).unwrap().curve;
            let curve = b.get_curve_geom(curve).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            walls && f != g && curve.carrier().eval(0.5 * (t0 + t1)).x * side > 0.0
        })
        .collect()
}

type V3 = [f64; 3];

fn dot(a: V3, b: V3) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn scaled(a: V3, s: f64) -> V3 {
    a.map(|x| x * s)
}

fn plus(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// How far from `p` along `d` the wall of radius `r` about the coordinate
/// axis `axis` is first met.
fn hit(p: V3, d: V3, r: f64, axis: usize) -> f64 {
    let [i, j] = [(axis + 1) % 3, (axis + 2) % 3];
    let a = d[i] * d[i] + d[j] * d[j];
    let b = p[i] * d[i] + p[j] * d[j];
    let c = p[i] * p[i] + p[j] * p[j] - r * r;
    let disc = b * b - a * c;
    if disc < 0.0 {
        return f64::INFINITY;
    }
    [(-b - disc.sqrt()) / a, (-b + disc.sqrt()) / a]
        .into_iter()
        .find(|t| *t > 0.0)
        .unwrap_or(f64::INFINITY)
}

/// **The volume between a ball rolled round one rim and the two walls**:
/// the wall of radius `big` about z, the ball on its side `side` (+1
/// outside), and the wall of radius `small` about x, the ball outside it.
///
/// Written from the definition alone. The ball's centre runs on the two
/// offset cylinders. In the plane square to its path lie the ball's two
/// contacts, and the ray from the centre at each angle between them leaves
/// the ball at its radius and meets the nearer wall at a root of a
/// quadratic. A plane square to a path of curvature `k` sweeps
/// `1 − k·offset` per unit of length.
fn between(big: f64, side: f64, small: f64) -> f64 {
    let (far, near) = (big + side * BALL, small + BALL);
    let (steps, half) = (400, 80);
    let mut total = 0.0;
    for k in 0..steps {
        let (sin, cos) = (TAU * (f64::from(k) + 0.5) / f64::from(steps)).sin_cos();
        let (y, z) = (near * cos, near * sin);
        let x = (far * far - y * y).sqrt();
        let c = [x, y, z];
        // dy = −z and dz = y; d²y = −y and d²z = −z.
        let dx = y * z / x;
        let ddx = -(z * z - y * y + dx * dx) / x;
        let (d1, d2) = ([dx, -z, y], [ddx, -y, -z]);
        let speed = dot(d1, d1).sqrt();
        let along = scaled(d1, 1.0 / speed);
        let square = plus(d2, scaled(along, -dot(d2, along)));
        let bend = scaled(square, 1.0 / (speed * speed));
        let to_big = scaled([-side * x, -side * y, 0.0], 1.0 / far);
        let to_small = scaled([0.0, -y, -z], 1.0 / near);
        let turn = dot(to_big, to_small).acos();
        let ray = |s: f64| {
            let (a, b) = (((1.0 - s) * turn).sin(), (s * turn).sin());
            scaled(
                plus(scaled(to_big, a), scaled(to_small, b)),
                1.0 / turn.sin(),
            )
        };
        let walls = |s: f64| (hit(c, ray(s), big, 2), hit(c, ray(s), small, 0));
        let sliver = |s: f64| {
            let (a, b) = walls(s);
            let r = a.min(b);
            (r * r - BALL * BALL) / 2.0 - dot(bend, ray(s)) * (r * r * r - BALL * BALL * BALL) / 3.0
        };
        // The rim, where the nearer wall changes.
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            let (a, b) = walls(mid);
            if a < b { lo = mid } else { hi = mid }
        }
        let simpson = |p: f64, q: f64| {
            let h = (q - p) / f64::from(2 * half);
            let at = |i: i32| sliver(p + h * f64::from(i));
            let inner: f64 = (1..2 * half)
                .map(|i| if i % 2 == 1 { 4.0 } else { 2.0 } * at(i))
                .sum();
            // The contacts, where the ray leaves the ball on the wall.
            let ends: f64 = [(p, at(0)), (q, at(2 * half))]
                .into_iter()
                .map(|(s, v)| if s == 0.0 || s == 1.0 { 0.0 } else { v })
                .sum();
            h / 3.0 * (ends + inner)
        };
        total += speed * turn * (simpson(0.0, lo) + simpson(lo, 1.0)) * TAU / f64::from(steps);
    }
    total
}

/// What two crossed cylinders share on one side of the wide one's axis.
fn shared(big: f64, small: f64) -> f64 {
    let n = 2000;
    // y = small·sin a.
    let h = PI / f64::from(n);
    (0..n)
        .map(|i| {
            let (s, c) = (-0.5 * PI + h * (f64::from(i) + 0.5)).sin_cos();
            2.0 * (small * c).powi(2) * (big * big - (small * s).powi(2)).sqrt() * h
        })
        .sum()
}

/// What rounding a rod's end circle takes off: the corner beside a quarter
/// disc, turned about the axis.
fn rounded_off(r: f64) -> f64 {
    let area = (1.0 - PI / 4.0) * BALL * BALL;
    TAU * ((r - BALL) * area + BALL * BALL * BALL / 6.0)
}

fn pipe_volume(long: f64) -> f64 {
    PI * PIPE * PIPE * long
}

/// The sharp tee's.
fn tee_volume(long: f64) -> f64 {
    pipe_volume(long) + PI * BRANCH * BRANCH * BRANCH_LONG - shared(PIPE, BRANCH)
}

/// The edges of `b` that are circles of radius `on`.
fn circles(b: &AtRestBody<f64>, on: f64) -> Vec<EdgeKey> {
    b.edges()
        .filter(|(_, d)| {
            let curve = b.get_curve_geom(d.curve).unwrap().certified().unwrap();
            matches!(curve.carrier(), geom::Curve3::Circle(c) if c.radius() == on)
        })
        .map(|(e, _)| e)
        .collect()
}

fn faces(b: &AtRestBody<f64>, e: EdgeKey) -> [FaceKey; 2] {
    let (f, g) = topo::readback::edge_sides(b, e).unwrap().faces();
    [f, g]
}

/// The body meshes closed.
fn assert_meshes(what: &str, body: &AtRestBody<f64>) {
    let mesh = mesh::tessellate(body, 1e-4, tol())
        .unwrap_or_else(|e| panic!("{what}: the body meshes: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: the mesh closes: {e:?}"));
}

/// One rim, and the ball rolled round it: its edges, the side of x that it
/// is on, the side of the pipe's wall that the ball is on (+1 outside), and
/// the radius of the wall about x, which the ball is outside.
struct Rolled {
    run: Vec<EdgeKey>,
    x: f64,
    side: f64,
    small: f64,
}

impl Rolled {
    /// The ball's centre, at the angle `a` round the wall about x.
    fn centre(&self, a: f64) -> Point3<f64> {
        let (far, near) = (PIPE + self.side * BALL, self.small + BALL);
        let (y, z) = (near * a.cos(), near * a.sin());
        Point3::new(self.x * (far * far - y * y).sqrt(), y, z)
    }

    /// Where the ball touches the pipe's wall and the wall about x, there.
    fn feet(&self, a: f64) -> [Point3<f64>; 2] {
        let c = self.centre(a);
        let (s, t) = (
            PIPE / (PIPE + self.side * BALL),
            self.small / (self.small + BALL),
        );
        [
            Point3::new(c.x * s, c.y * s, c.z),
            Point3::new(c.x, c.y * t, c.z * t),
        ]
    }
}

/// The blended body is at rest under every tier and holds `volume`; each
/// of `runs` has one band, on the ball, whose edges are a trim on each
/// wall, tangent there, and one slit.
fn assert_blended(what: &str, of: &Blended<f64>, runs: &[Rolled], volume: f64) {
    let body = &of.body;
    assert_eq!(topo::validate(body), Ok(()), "{what}");
    assert_eq!(topo::validate_closed(body), Ok(()), "{what}");
    assert_eq!(topo::validate_geometric(body, tol()), Ok(()), "{what}");
    // A pipe's seam runs into a rim and out of it again, so two crossings
    // can share their edge and their band: what the record holds of each
    // is still its own.
    let crossings = &of.naming.meridian_splits;
    let told: std::collections::BTreeSet<_> =
        crossings.iter().map(|(_, e, b, s)| (e, b, s)).collect();
    assert_eq!(told.len(), crossings.len(), "{what}: {crossings:?}");
    let marks = topo::contact_marks(body, tol())
        .unwrap_or_else(|e| panic!("{what}: tier 3 refuses the body: {e:?}"));
    for rolled in runs {
        let run = &rolled.run;
        let mut wanted = run.clone();
        wanted.sort_unstable();
        let bands: Vec<FaceKey> = of
            .naming
            .bands
            .iter()
            .filter(|(_, edges)| {
                let mut edges = edges.clone();
                edges.sort_unstable();
                edges == wanted
            })
            .map(|(f, _)| *f)
            .collect();
        let [band] = bands[..] else {
            panic!("{what}: one band for the run {run:?}: {bands:?}");
        };
        assert!(of.band_faces.contains(&band));
        assert_rolled(
            what,
            body.face_surface(band).unwrap().approx().unwrap(),
            BALL,
            &|a| rolled.centre(a),
            [&|a| rolled.feet(a)[0], &|a| rolled.feet(a)[1]],
        );
        let around: Vec<EdgeKey> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| faces(body, e).contains(&band))
            .collect();
        let slits = around.iter().filter(|&&e| faces(body, e) == [band; 2]);
        assert_eq!(slits.count(), 1, "{what}: the band has one slit");
        for &e in &around {
            if faces(body, e) != [band; 2] {
                assert_eq!(marks.get(e), Some(&ContactMark::Tangent), "{what}: {e:?}");
            }
        }
    }
    let read = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{what}: the body measures: {e:?}"))
        .enclosure;
    println!(
        "{what}: volume {} ± {}, wanted {volume}",
        read.volume, read.volume_pad
    );
    // The quadrature's own error is under 1e-14 m³.
    assert!(
        (read.volume - volume).abs() <= read.volume_pad + 1e-14,
        "{what}: {} ± {} is not {volume}",
        read.volume,
        read.volume_pad
    );
    // What this limit catches is a band left out, doubled or turned over,
    // at every ε: it is under a quarter of the least band here, 4e-9 m³. It
    // cannot catch a band that is off by a few ε, which moves the volume by
    // less than the pad; `assert_rolled` does.
    assert!(read.volume_pad < 1e-9, "{what}: ± {}", read.volume_pad);
}

/// The ball rolled round a tee's root, whose edges are `run`.
fn root(run: Vec<EdgeKey>) -> Rolled {
    Rolled {
        run,
        x: 1.0,
        side: 1.0,
        small: BRANCH,
    }
}

/// The pipe's length at which a blend of size [`BALL`] at each of its ends
/// meets the root's band: the root's ball touches the pipe out to a
/// branch's and a ball's radius from the branch's axis, and an end's blend
/// starts its size in from the end.
const ENDS_MEET_THE_ROOT: f64 = 2.0 * (BRANCH + 2.0 * BALL);

/// How far the rows below stand from it, on each side: far more than ε,
/// and a small part of the ball.
const BESIDE: f64 = 2e-5;

/// **A tee's root and its pipe's ends, filleted in one request**: the band
/// at an end has a closed form and the root's is grown, and the one is read
/// against the other. A pipe too short for both refuses.
#[test]
fn a_root_and_the_ends_beside_it_are_filleted_where_they_are_clear() {
    let all = |b: &AtRestBody<f64>| [rim(b, 1.0), circles(b, PIPE)].concat();
    let long = ENDS_MEET_THE_ROOT + 2.0 * BESIDE;
    let b = tee(long);
    let made = fillet_edges(&b, &all(&b), BALL, tol())
        .unwrap_or_else(|e| panic!("the clear tee fillets: {}: {:?}", e, e.error));
    let volume = tee_volume(long) + between(PIPE, 1.0, BRANCH) - 2.0 * rounded_off(PIPE);
    assert_blended("the clear tee", &made, &[root(rim(&b, 1.0))], volume);

    let b = tee(ENDS_MEET_THE_ROOT - 2.0 * BESIDE);
    let refused = fillet_edges(&b, &all(&b), BALL, tol()).expect_err("the bands cross");
    assert_runs_into_the_ends(&refused);
}

/// **The same with the ends chamfered first**: a cone's edge stands where
/// the fillet's torus had its own.
#[test]
fn a_root_is_filleted_beside_chamfered_ends_where_it_is_clear() {
    let chamfered = |long: f64| {
        let b = tee(long);
        let made = chamfer_edges(&b, &circles(&b, PIPE), BALL, tol())
            .unwrap_or_else(|e| panic!("the ends chamfer: {}: {:?}", e, e.error));
        made.body
    };
    let long = ENDS_MEET_THE_ROOT + 2.0 * BESIDE;
    let b = chamfered(long);
    let run = rim(&b, 1.0);
    let made = fillet_edges(&b, &run, BALL, tol())
        .unwrap_or_else(|e| panic!("the clear tee fillets: {}: {:?}", e, e.error));
    // A right triangle of legs `BALL`, turned about the pipe's axis.
    let cut = TAU * (PIPE - BALL / 3.0) * BALL * BALL / 2.0;
    let volume = tee_volume(long) + between(PIPE, 1.0, BRANCH) - 2.0 * cut;
    assert_blended("the clear chamfered tee", &made, &[root(run)], volume);

    let b = chamfered(ENDS_MEET_THE_ROOT - 2.0 * BESIDE);
    let refused = fillet_edges(&b, &rim(&b, 1.0), BALL, tol()).expect_err("the bands cross");
    assert_runs_into_the_ends(&refused);
}

/// The refusal is the root's band running into an end's.
fn assert_runs_into_the_ends(refused: &sweep::blend::BlendRefusal) {
    let error = &refused.error;
    assert!(
        matches!(error, sweep::blend::BlendError::RingClearance { .. }),
        "{refused}: {error:?}"
    );
}

/// **A pipe tee with every edge filleted at 1 mm.** The rim's three edges
/// bear one band.
#[test]
fn a_tee_is_filleted_all_over() {
    let b = tee(PIPE_LONG);
    let run = rim(&b, 1.0);
    assert_eq!(run.len(), 3, "the walls' seams cut the rim in three");
    let (pipes, branchs) = (circles(&b, PIPE), circles(&b, BRANCH));
    assert_eq!((pipes.len(), branchs.len()), (2, 1));
    let all = [&run[..], &pipes, &branchs].concat();
    let made = fillet_edges(&b, &all, BALL, tol())
        .unwrap_or_else(|e| panic!("the tee fillets: {}: {:?}", e, e.error));
    let rolled = root(run);
    let volume = tee_volume(PIPE_LONG) + between(PIPE, 1.0, BRANCH)
        - 2.0 * rounded_off(PIPE)
        - rounded_off(BRANCH);
    assert_blended("the tee", &made, &[rolled], volume);
    assert_meshes("the tee", &made.body);
}

/// **A shaft with both rims of its cross-hole filleted at 1 mm**, one a
/// single closed edge and one that the seams cut in three.
#[test]
fn a_shafts_cross_hole_is_filleted_at_both_rims() {
    let b = shaft();
    let runs = [-1.0, 1.0].map(|x| Rolled {
        run: rim(&b, x),
        x,
        side: -1.0,
        small: HOLE,
    });
    assert_eq!(runs.each_ref().map(|r| r.run.len()), [1, 3]);
    let all = runs.each_ref().map(|r| &r.run[..]).concat();
    let made = fillet_edges(&b, &all, BALL, tol())
        .unwrap_or_else(|e| panic!("the shaft fillets: {}: {:?}", e, e.error));
    let volume =
        pipe_volume(PIPE_LONG) - 2.0 * shared(PIPE, HOLE) - 2.0 * between(PIPE, -1.0, HOLE);
    assert_blended("the shaft", &made, &runs, volume);
    assert_meshes("the shaft", &made.body);
}

/// **A hole through a ball beside its centre, filleted at one rim**: a
/// sphere and a cylinder that share no axis.
#[test]
fn a_balls_hole_beside_its_centre_is_filleted() {
    let (big, off, small) = (0.010, 0.0045, 0.002);
    let ball = sweep::test_support::ball_poled_z(big, Vec3::new(0.0, 0.0, 0.0), tol());
    let ball = topo::test_support::finished("ball", ball, tol());
    let hole = rod(
        SketchPlane::xy_at(Point3::new(off, 0.0, -0.020)),
        small,
        0.040,
    );
    let made = topo::subtract(&ball, &hole, tol()).unwrap();
    let b = made.body().unwrap().body.clone();
    let run: Vec<EdgeKey> = b
        .edges()
        .filter(|(e, d)| {
            let [f, g] = faces(&b, *e).map(|f| b.face_surface(f).unwrap().kind());
            let curve = b.get_curve_geom(d.curve).unwrap().certified().unwrap();
            f != g && curve.carrier().eval(curve.params().0).z > 0.0
        })
        .map(|(e, _)| e)
        .collect();
    let what = "the drilled ball";
    let made = fillet_edges(&b, &run, BALL, tol())
        .unwrap_or_else(|e| panic!("{what} fillets: {}: {:?}", e, e.error));
    let body = &made.body;
    assert_eq!(topo::validate(body), Ok(()), "{what}");
    assert_eq!(topo::validate_closed(body), Ok(()), "{what}");
    assert_eq!(topo::validate_geometric(body, tol()), Ok(()), "{what}");
    let [band] = made.band_faces[..] else {
        panic!("{what}: one band: {:?}", made.band_faces);
    };
    let surface = body.face_surface(band).unwrap().approx().unwrap();
    let (far, near) = (big - BALL, small + BALL);
    let centre = |a: f64| {
        let (x, y) = (off + near * a.cos(), near * a.sin());
        Point3::new(x, y, (far * far - x * x - y * y).sqrt())
    };
    let on_ball = |a: f64| Point3::origin() + (centre(a) - Point3::origin()) * (big / far);
    let on_hole = |a: f64| Point3::new(off + small * a.cos(), small * a.sin(), centre(a).z);
    assert_rolled(what, surface, BALL, &centre, [&on_ball, &on_hole]);
}

#[test]
fn scan_gap() {
    for mm in [-0.5, -0.1, -0.02, 0.05, 0.1, 0.2, 0.3, 0.5, 0.8, 1.2, 2.0] {
        let b = tee(ENDS_MEET_THE_ROOT + 2.0 * mm * 1e-3);
        let all = [rim(&b, 1.0), circles(&b, PIPE)].concat();
        let both = fillet_edges(&b, &all, BALL, tol());
        let ends = fillet_edges(&b, &circles(&b, PIPE), BALL, tol())
            .unwrap()
            .body;
        let on = |e: &sweep::blend::BlendRefusal| match &e.error {
            sweep::blend::BlendError::FaceClearance {
                at: topo::EntityId::Face(f),
                margin,
                ..
            } => {
                format!(
                    "{f:?} source={:?} ends={:?} {margin:?}",
                    b.face_surface(*f).map(|s| s.kind()),
                    ends.face_surface(*f).map(|s| s.kind())
                )
            }
            other => format!("{other:?}"),
        };
        println!(
            "SCAN {mm} one call: {}",
            both.map(|_| "builds".to_string())
                .unwrap_or_else(|e| on(&e))
        );
        let two = fillet_edges(&ends, &rim(&ends, 1.0), BALL, tol());
        println!(
            "SCAN {mm} two calls: {}",
            two.map(|_| "builds".to_string()).unwrap_or_else(|e| on(&e))
        );
    }
    panic!("scan");
}
