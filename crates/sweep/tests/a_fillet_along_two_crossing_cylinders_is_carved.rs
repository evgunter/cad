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
use sweep::blend::{BandSense, BlendError, RimSide, UnbuiltRun, chamfer_edges, fillet_edges};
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

/// A rod of radius `r`, `h` long from `plane`'s origin along its normal,
/// whose seam stands on the plane's first axis.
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
        slide: None,
    };
    let made = extrude(&profile, depth, tol()).unwrap().body;
    topo::test_support::finished("rod", made, tol())
}

/// The wide rod, `long` along z and centred on the origin.
fn pipe(long: f64) -> AtRestBody<f64> {
    let foot = Point3::new(0.0, 0.0, -0.5 * long);
    rod(SketchPlane::xy_at(foot), PIPE, long)
}

/// A plane at `o` whose axes are the units along `u` and `v`.
fn plane(o: [f64; 3], u: [f64; 3], v: [f64; 3]) -> SketchPlane<f64> {
    let [x, y, z] = o;
    let [u, v] = [u, v].map(|[x, y, z]| Vec3::new(x, y, z));
    sweep::test_support::sketch_from_axes(Point3::new(x, y, z), u, v, tol())
}

/// The pipe with its seam at the azimuth `at`.
fn turned_pipe(at: f64) -> AtRestBody<f64> {
    let (sin, cos) = at.sin_cos();
    let foot = [0.0, 0.0, -0.5 * PIPE_LONG];
    rod(
        plane(foot, [cos, sin, 0.0], [-sin, cos, 0.0]),
        PIPE,
        PIPE_LONG,
    )
}

/// A rod along x from `from`, its seam at the angle `at` from y toward z.
fn cross(from: f64, r: f64, at: f64) -> AtRestBody<f64> {
    let (sin, cos) = at.sin_cos();
    rod(
        plane([from, 0.0, 0.0], [0.0, cos, sin], [0.0, -sin, cos]),
        r,
        BRANCH_LONG,
    )
}

fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let made = topo::union(a, b, tol()).unwrap();
    made.body().unwrap().body.clone()
}

fn cut(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let made = topo::subtract(a, b, tol()).unwrap();
    made.body().unwrap().body.clone()
}

/// The shaft and the tee with the wide wall's seam where it meets the rim
/// on +x at the angle `wide` round the axis x from y toward z, and the
/// other wall's at `narrow`.
fn seamed(drilled: bool, wide: f64, narrow: f64) -> AtRestBody<f64> {
    let small = if drilled { HOLE } else { BRANCH };
    let pipe = turned_pipe((small * wide.cos() / PIPE).asin());
    if drilled {
        cut(&pipe, &cross(-0.020, small, narrow))
    } else {
        united(&pipe, &cross(0.0, small, narrow))
    }
}

/// A branch along x on a pipe `long` long.
fn tee(long: f64) -> AtRestBody<f64> {
    united(&pipe(long), &rod(SketchPlane::yz(), BRANCH, BRANCH_LONG))
}

fn shaft() -> AtRestBody<f64> {
    let back = RigidMotion::translation(Vec3::new(-0.020, 0.0, 0.0)).unwrap();
    let hole = topo::transform_rigid(&*rod(SketchPlane::yz(), HOLE, 0.040), &back).unwrap();
    let hole = topo::test_support::finished("hole", hole, tol());
    cut(&pipe(PIPE_LONG), &hole)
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

fn point(b: &topo::Body<f64>, v: topo::VertexKey) -> Point3<f64> {
    *b.get_point(b.get_vertex(v).unwrap().point).unwrap()
}

/// The start of `e` and its end.
fn ends(b: &topo::Body<f64>, e: EdgeKey) -> [topo::VertexKey; 2] {
    b.edge_vertices(e).unwrap().into()
}

/// **Each crossing's sense is the source edge's own**: it enters the band
/// where the edge ends on the band's rim, and leaves where it starts there.
fn assert_senses(what: &str, b: &AtRestBody<f64>, of: &Blended<f64>) {
    for (v, e, band, sense) in &of.naming.meridian_splits {
        let on_the_rim = ends(b, *e).map(|end| band.iter().any(|&rim| ends(b, rim).contains(&end)));
        let wanted = match on_the_rim {
            [false, true] => BandSense::Enters,
            [true, false] => BandSense::Leaves,
            both => panic!("{what}: {e:?} has one end on its rim: {both:?}"),
        };
        assert_eq!(*sense, wanted, "{what}: {e:?} at {v:?}");
    }
}

/// The blended body is at rest under every tier and holds `volume`; each
/// of `runs` has one band, on the ball, whose edges are a trim on each
/// wall, tangent there, and one slit. `b` is the body it was asked of.
fn assert_blended(
    what: &str,
    b: &AtRestBody<f64>,
    of: &Blended<f64>,
    runs: &[Rolled],
    volume: f64,
) {
    let body = &of.body;
    assert_eq!(topo::validate(body), Ok(()), "{what}");
    assert_eq!(topo::validate_closed(body), Ok(()), "{what}");
    assert_eq!(topo::validate_geometric(body, tol()), Ok(()), "{what}");
    assert_senses(what, b, of);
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
    assert_blended("the clear tee", &b, &made, &[root(rim(&b, 1.0))], volume);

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
    assert_blended("the clear chamfered tee", &b, &made, &[root(run)], volume);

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
    assert_blended("the tee", &b, &made, &[rolled], volume);
    // The pipe's seam is two edges, one above the branch and one below, that
    // run one way. So it runs into the rim at one and out of it at the other.
    let mut along: Vec<(f64, f64, BandSense)> = made
        .naming
        .meridian_splits
        .iter()
        .filter(|(_, e, ..)| {
            let [f, g] = faces(&b, *e);
            f == g
                && matches!(b.face_surface(f).unwrap(),
                    geom::Surface::Cylinder { radius, .. } if radius.get() == PIPE)
        })
        .map(|(v, e, _, sense)| {
            let [from, to] = ends(&b, *e).map(|end| point(&b, end).z);
            (point(&made.body, *v).z, to - from, *sense)
        })
        .filter(|(z, ..)| z.abs() < 2.0 * BRANCH)
        .collect();
    along.sort_by(|a, b| (a.0 * a.1.signum()).total_cmp(&(b.0 * b.1.signum())));
    let [(_, into, first), (_, out, second)] = along[..] else {
        panic!("the pipe's seam meets the root twice: {along:?}");
    };
    assert_eq!(into > 0.0, out > 0.0, "one way: {along:?}");
    assert_eq!([first, second], [BandSense::Enters, BandSense::Leaves]);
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
    assert_blended("the shaft", &b, &made, &runs, volume);
    assert_meshes("the shaft", &made.body);
}

/// A ball of radius 10 mm about the origin, its seam on +x.
fn ball() -> AtRestBody<f64> {
    let ball = sweep::test_support::ball_poled_z(0.010, Vec3::new(0.0, 0.0, 0.0), tol());
    topo::test_support::finished("ball", ball, tol())
}

/// A rod along z about `(x, y)`, longer than the ball both ways, its seam
/// at the azimuth `at`.
fn upright([x, y]: [f64; 2], r: f64, at: f64) -> AtRestBody<f64> {
    let (sin, cos) = at.sin_cos();
    let on = plane([x, y, -0.020], [cos, sin, 0.0], [-sin, cos, 0.0]);
    rod(on, r, 0.040)
}

/// The edges above z = 0 between two walls of unlike kinds.
fn top_rim(b: &AtRestBody<f64>) -> Vec<EdgeKey> {
    b.edges()
        .filter(|(e, d)| {
            let [f, g] = faces(b, *e).map(|f| b.face_surface(f).unwrap().kind());
            let curve = b.get_curve_geom(d.curve).unwrap().certified().unwrap();
            f != g && curve.carrier().eval(curve.params().0).z > 0.0
        })
        .map(|(e, _)| e)
        .collect()
}

/// **A hole through a ball beside its centre, filleted at one rim**: a
/// sphere and a cylinder that share no axis.
#[test]
fn a_balls_hole_beside_its_centre_is_filleted() {
    let (big, off, small) = (0.010, 0.0045, 0.002);
    let b = cut(&ball(), &upright([off, 0.0], small, 0.0));
    let run = top_rim(&b);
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

/// One fillet of the rim on +x of [`seamed`], at rest under every tier,
/// whose every crossing is on its seam in the seam's own sense.
fn assert_seams_carry(what: &str, b: &AtRestBody<f64>, ball: f64) -> Blended<f64> {
    let made = fillet_edges(b, &rim(b, 1.0), ball, tol())
        .unwrap_or_else(|e| panic!("{what} fillets: {}: {:?}", e, e.error));
    assert_eq!(topo::validate(&made.body), Ok(()), "{what}");
    assert_eq!(topo::validate_closed(&made.body), Ok(()), "{what}");
    assert_eq!(
        topo::validate_geometric(&made.body, tol()),
        Ok(()),
        "{what}"
    );
    assert_eq!(made.band_faces.len(), 1, "{what}");
    assert_senses(what, b, &made);
    made
}

/// **Two walls' seams that meet the rim close together.** Across the band
/// each trim is met by its own wall's seam alone, and the other wall's
/// place on it is nobody's, so the two seams may stand in one order on the
/// edge and in the other across the band. The hole's seam is at 60°; the
/// shaft's comes up to it, in and out of the window where they pass.
#[test]
fn seams_that_meet_the_rim_close_together_are_carried_across_the_band() {
    let b = seamed(true, 1.15, PI / 3.0);
    let made = assert_seams_carry("the window's shaft", &b, BALL);
    let volume = pipe_volume(PIPE_LONG) - 2.0 * shared(PIPE, HOLE) - between(PIPE, -1.0, HOLE);
    let rolled = Rolled {
        run: rim(&b, 1.0),
        x: 1.0,
        side: -1.0,
        small: HOLE,
    };
    assert_blended("the window's shaft", &b, &made, &[rolled], volume);
    // Out of the window on each side; the window where the shaft's seam comes
    // back to the rim, and on the shaft's other side, where the first
    // crossing of the run is one that the slit cannot start at; and the two
    // seams at one vertex.
    for (wide, narrow) in [
        (1.04, PI / 3.0),
        (1.24, PI / 3.0),
        (1.1, -PI / 3.0),
        (PI - 1.05, PI - 1.11),
        (PI - 1.05, PI + 1.11),
        (PI / 3.0, PI / 3.0),
    ] {
        let what = format!("the shaft's seam at {wide}, the hole's at {narrow}");
        assert_seams_carry(&what, &seamed(true, wide, narrow), BALL);
    }
    // The same at a branch.
    let b = seamed(false, (0.62_f64.sin() * PIPE / BRANCH).acos(), 0.3);
    assert_seams_carry("the tee's window", &b, BALL);
}

/// **Every two places of the walls' seams round the rim**: the solid is
/// one, so either all of its drawings fillet or none does.
#[test]
fn a_rim_is_filleted_wherever_its_walls_seams_are() {
    // The shaft's seam meets the rim twice, at an angle and its mirror
    // image, so half a turn of it is all.
    for i in 0..3 {
        for j in 0..4 {
            let wide = PI * (f64::from(i) + 0.41) / 3.0;
            let narrow = TAU * (f64::from(j) + 0.13) / 4.0;
            let what = format!("seams at {wide} and {narrow}");
            assert_seams_carry(&what, &seamed(false, wide, narrow), 3.0 * BALL);
        }
    }
}

/// **A seam beside the rim's side**: its half-plane holds two of the ball's
/// centres close together, one above the branch and one below, and only one
/// of them touches the wall on the seam's own piece.
#[test]
fn a_seam_beside_the_rims_side_starts_the_slit_on_itself() {
    // Short of the side by this much, and by enough that the union still
    // reads the seam as crossing the rim there.
    let short = |by: f64| {
        let by = by.max(100.0 * tol().eps());
        ((BRANCH - by) / BRANCH).acos()
    };
    let (near, nearer) = (short(1e-6), short(1e-7));
    for (wide, narrow, ball) in [
        (near, 1.25, 0.001),
        (near, 1.25, 0.002),
        (nearer, 1.25, 0.003),
        // Both walls' seams at the one vertex, so that the slit can only
        // start where the pipe's comes back, as close to the rim's side.
        (near, near, 0.001),
        (nearer, nearer, 0.003),
    ] {
        let what = format!("the seams at {wide} and {narrow}, a ball of {ball}");
        assert_seams_carry(&what, &seamed(false, wide, narrow), ball);
    }
    // A narrower branch, whose two centres both lie in the growth's sections:
    // only the touch on the seam's own piece tells them apart.
    let small: f64 = 0.005;
    let up = small - 3e-6_f64.max(100.0 * tol().eps());
    let branch = cross(0.0, small, (up / small).acos());
    let b = united(&turned_pipe((up / PIPE).asin()), &branch);
    assert_seams_carry("both seams at one vertex of a narrow branch", &b, BALL);
}

/// **Two seams that cross the band a few tolerances apart**: a slit at one
/// of them leaves an edge too short to read, one that is not told from its
/// wall's whole turn, or a crossing that is not told from the slit's own.
/// One at another crossing builds.
#[test]
fn seams_a_few_tolerances_apart_across_the_band_start_the_slit_elsewhere() {
    // The hole's seam where the ball's centre is in the half-plane of the
    // shaft's, and off it by so many tolerances along the hole's wall.
    let wide = PI / 3.0;
    let centre = (PIPE - BALL) * HOLE * wide.cos() / PIPE;
    let meets = (centre / (HOLE + BALL)).acos();
    for off in [-15.0, -6.0, 6.0, 15.0, 25.0] {
        let b = seamed(true, wide, meets + off * tol().eps() / HOLE);
        assert_seams_carry(&format!("{off} tolerances apart"), &b, BALL);
    }
}

/// The refusal of a fillet of `run` that is not carved, and what it says.
fn unbuilt(b: &AtRestBody<f64>, run: &[EdgeKey], ball: f64) -> (UnbuiltRun, String) {
    let refused = fillet_edges(b, run, ball, tol()).expect_err("the run is not carved");
    let BlendError::UnbuiltRun { why, .. } = refused.error else {
        panic!("{refused}: {:?}", refused.error)
    };
    (why, refused.to_string())
}

/// **Two seams that meet at a rim's one vertex and part across the band**
/// leave its slit nowhere to start, and either wall drawn from elsewhere
/// builds the same solid, as the refusal says.
#[test]
fn two_seams_that_part_at_a_rims_one_vertex_refuse_by_name() {
    let holed = |at: f64| cut(&ball(), &upright([0.0, 0.001], 0.002, at));
    let b = holed(-PI / 6.0);
    let run = top_rim(&b);
    assert_eq!(run.len(), 1, "both seams meet the rim at one vertex");
    let (why, said) = unbuilt(&b, &run, BALL);
    assert_eq!(why, UnbuiltRun::SeamsPart);
    assert!(said.contains(sweep::blend::RUN_SEAM_RECOURSE), "{said}");

    let b = holed(PI / 6.0);
    let made = fillet_edges(&b, &top_rim(&b), BALL, tol())
        .unwrap_or_else(|e| panic!("the hole's seam elsewhere: {}: {:?}", e, e.error));
    assert_eq!(topo::validate_geometric(&made.body, tol()), Ok(()));
}

/// **Two seams that meet at a rim's one vertex and part across the band by
/// a few tolerances** refuse as unread: the slit has no other start.
#[test]
fn two_seams_a_few_tolerances_apart_at_a_rims_one_vertex_refuse_as_unread() {
    let off = 10.0 * tol().eps();
    let hole = upright([0.001, off], 0.002, -(off / 0.002).asin());
    let b = cut(&ball(), &hole);
    let run = top_rim(&b);
    assert_eq!(run.len(), 1, "both seams meet the rim at one vertex");
    let (why, said) = unbuilt(&b, &run, BALL);
    assert_eq!(why, UnbuiltRun::SeamUnread);
    assert!(said.contains(sweep::blend::RUN_SEAM_RECOURSE), "{said}");
}

/// **Seams that pass each other at both of a rim's crossings** leave no
/// place where the slit can start in order; with the boss's seam elsewhere
/// it builds.
#[test]
fn seams_that_pass_each_other_at_every_crossing_refuse_by_name() {
    let (sin, cos) = 0.2_f64.sin_cos();
    let [x, y] = [0.008 * cos, 0.008 * sin];
    // Where the boss's wall meets the half-plane of the ball's seam.
    let meets = (-y).atan2(-(0.004_f64.powi(2) - y * y).sqrt());
    let bossed = |past: f64| united(&ball(), &upright([x, y], 0.004, meets + past.to_radians()));
    let whole = |b: &AtRestBody<f64>| -> Vec<EdgeKey> {
        b.edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let [f, g] = faces(b, e).map(|f| b.face_surface(f).unwrap().kind());
                f != g && (f == geom::SurfaceKind::Sphere || g == geom::SurfaceKind::Sphere)
            })
            .collect()
    };
    for past in [-1.0, -2.0] {
        let b = bossed(past);
        let (why, said) = unbuilt(&b, &whole(&b), 0.0005);
        assert_eq!(why, UnbuiltRun::SeamsPass, "{past}");
        assert!(said.contains(sweep::blend::RUN_SEAM_RECOURSE), "{said}");
    }
    let b = bossed(20.0);
    let made = fillet_edges(&b, &whole(&b), 0.0005, tol())
        .unwrap_or_else(|e| panic!("the boss's seam elsewhere: {}: {:?}", e, e.error));
    assert_eq!(topo::validate_geometric(&made.body, tol()), Ok(()));
}

/// **A ball close under the one that folds its band is carved**: a rod of
/// radius 3 mm right through a pipe of 10 mm, 7.2 mm beside its axis, whose
/// two rims take a ball of 13.8 mm. The band folds at 14.26 mm, and that it
/// does not at any size on the way is shown with little to spare.
#[test]
fn a_ball_close_under_the_one_that_folds_its_band_is_carved() {
    let (off, long) = (0.0072, 0.060);
    let upright = plane([0.0, 0.0, -0.5 * long], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]);
    let through = plane([-0.5 * long, off, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]);
    let b = united(&rod(upright, 0.010, long), &rod(through, 0.003, long));
    let wall = |f: FaceKey| matches!(b.face_surface(f).unwrap(), geom::Surface::Cylinder { .. });
    let rims: Vec<EdgeKey> = b
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let [f, g] = faces(&b, e);
            f != g && wall(f) && wall(g)
        })
        .collect();
    assert_eq!(rims.len(), 2);
    let made = fillet_edges(&b, &rims, 0.0138, tol())
        .unwrap_or_else(|e| panic!("the rod's two rims: {}: {:?}", e, e.error));
    assert_eq!(topo::validate_geometric(&made.body, tol()), Ok(()));
}

/// **A tilted cup beside a plate's edge**: its rim lies in a plane, whose
/// trim is the host's, and a fillet of the plate's edge that takes the cup
/// with it leaves the rim's nothing to round.
#[test]
fn a_cup_beside_an_edge_is_filleted_and_refuses_where_the_edges_band_takes_it() {
    let a = 0.020;
    let square = [(-a, -a), (a, -a), (a, a), (-a, a)]
        .map(|(x, y)| (Point2::new(x, y), 0.0))
        .to_vec();
    let foot = SketchPlane::xy_at(Point3::new(0.0, 0.0, -a));
    let profile = Profile::new(foot, vec![profile::test_support::bulge_loop(square)])
        .validate(tol())
        .unwrap();
    let depth = Extrusion::Distance {
        depth: a,
        side: ExtrudeSide::Along,
        slide: None,
    };
    let slab = extrude(&profile, depth, tol()).unwrap().body;
    let slab = topo::test_support::finished("the plate", slab, tol());
    // Down into the plate, 0.4 mm from its edge on +x.
    let lean = 0.05_f64.atan();
    let (sin, cos) = lean.sin_cos();
    let (mouth, above) = (a - 0.0004, 0.002);
    let on = plane(
        [mouth, -above * sin, above * cos],
        [0.0, cos, sin],
        [1.0, 0.0, 0.0],
    );
    let b = cut(&slab, &rod(on, 0.0001, above + 0.0002));
    let wall = |f: FaceKey| matches!(b.face_surface(f).unwrap(), geom::Surface::Cylinder { .. });
    let at_the_top = |e: EdgeKey| ends(&b, e).iter().all(|&v| point(&b, v).z.abs() < 1e-7);
    let edges: Vec<EdgeKey> = b
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| at_the_top(e))
        .collect();
    let (rims, long): (Vec<EdgeKey>, Vec<EdgeKey>) = edges
        .into_iter()
        .partition(|&e| faces(&b, e).into_iter().any(wall));
    let long: Vec<EdgeKey> = long
        .into_iter()
        .filter(|&e| {
            ends(&b, e)
                .iter()
                .all(|&v| (point(&b, v).x - a).abs() < 1e-7)
        })
        .collect();
    assert_eq!((rims.len(), long.len()), (1, 1));

    let small = 0.00002;
    let made = fillet_edges(&b, &rims, small, tol())
        .unwrap_or_else(|e| panic!("the cup fillets: {}: {:?}", e, e.error));
    assert_eq!(topo::validate_geometric(&made.body, tol()), Ok(()));
    // A trim's name says which support it lies on: the host's is the
    // plane's, whichever way the edge runs.
    assert_eq!(made.naming.rim_trims.len(), 2);
    for (trim, _, side) in &made.naming.rim_trims {
        let flat = faces(&made.body, *trim).iter().any(|&f| {
            matches!(
                made.body.face_surface(f).unwrap(),
                geom::Surface::Plane { .. }
            )
        });
        assert_eq!(flat, *side == RimSide::Host, "{trim:?}");
    }

    let wide = 0.003;
    let (why, said) = unbuilt(&b, &[&long[..], &rims].concat(), wide);
    assert_eq!(why, UnbuiltRun::Taken);
    assert!(said.contains(sweep::blend::RUN_TAKEN_RECOURSE), "{said}");
    fillet_edges(&b, &long, wide, tol())
        .unwrap_or_else(|e| panic!("the edge alone: {}: {:?}", e, e.error));
}
