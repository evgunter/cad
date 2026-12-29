//! **A fillet round where a handle meets a cup is a body**, and round every
//! edge that a cone or a ring torus meets another wall in off its axis: a
//! hole across a cone, a branch on one, a ring through a slab. A ring has
//! two seams, a circle of its tube and its outer equator, and an edge round
//! its tube crosses the second. One row stands apart: a bore that the ball
//! more than half fills. Lengths are in metres.
//!
//! Each body is held against the blend's definition, written here without
//! the kernel: where the ball's centre runs ([`Path`]), and how much is
//! between the ball and the two walls ([`Path::between`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::common::rolling::assert_rolled;
use geom_core::{Arc2, Point2, Point3, RigidMotion, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::blend::build::Blended;
use sweep::blend::{BlendError, chamfer_edges, fillet_edges};
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{AtRestBody, ContactMark, EdgeKey, FaceKey};

const CUP: f64 = 0.040;
const CUP_HIGH: f64 = 0.090;
const HANDLE: (f64, f64) = (0.025, 0.005);
const BALL: f64 = 0.001;

fn tol() -> Tol {
    Tol::witness()
}

// ---- The solids. ----

fn finished(what: &str, made: topo::Body<f64>) -> AtRestBody<f64> {
    topo::test_support::finished(what, made, tol())
}

/// A circle of radius `r` about `(x, 0)` that starts at the angle `from`.
fn circle(x: f64, r: f64, from: f64) -> ProfileLoop<f64> {
    let (sin, cos) = from.sin_cos();
    ProfileLoop::new([(
        Point2::new(x + r * cos, r * sin),
        Segment::Arc(Arc2 {
            centre: Point2::new(x, 0.0),
            radius: r,
            sweep: TAU,
        }),
    )])
}

fn polygon(corners: &[(f64, f64)]) -> ProfileLoop<f64> {
    let line = |&(x, y): &(f64, f64)| (Point2::new(x, y), Segment::Line);
    ProfileLoop::new(corners.iter().map(line))
}

fn extruded(plane: SketchPlane<f64>, section: ProfileLoop<f64>, h: f64) -> AtRestBody<f64> {
    let profile = Profile::new(plane, vec![section]).validate(tol()).unwrap();
    let depth = Extrusion::Distance {
        depth: h,
        side: ExtrudeSide::Along,
        slide: None,
    };
    extrude(&profile, depth, tol()).unwrap().body
}

/// `section` of the xy plane turned about y, from the xy plane.
fn turned(section: ProfileLoop<f64>) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![section]);
    let profile = profile.validate(tol()).unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let made = revolve(&profile, axis, Revolution::Full, tol()).unwrap();
    made.body
}

fn moved(b: &AtRestBody<f64>, by: [f64; 3]) -> AtRestBody<f64> {
    let [x, y, z] = by;
    let by = RigidMotion::translation(Vec3::new(x, y, z)).unwrap();
    finished("moved", topo::transform_rigid(&**b, &by).unwrap())
}

fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let made = topo::union(a, b, tol()).unwrap();
    made.body().unwrap().body.clone()
}

fn cut(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let made = topo::subtract(a, b, tol()).unwrap();
    made.body().unwrap().body.clone()
}

/// A mug before it is hollowed: a cup's outside, and an upright ring half
/// sunk in its wall.
fn mug() -> AtRestBody<f64> {
    let (major, minor) = HANDLE;
    let handle = moved(
        &turned(circle(major, minor, 0.0)),
        [CUP, 0.0, 0.5 * CUP_HIGH],
    );
    united(&cup(CUP, CUP_HIGH), &handle)
}

fn cup(r: f64, h: f64) -> AtRestBody<f64> {
    extruded(SketchPlane::xy(), circle(0.0, r, 0.0), h)
}

/// `b` hollowed from above, to a wall of 3 mm and a floor of 4 mm.
fn hollowed(b: &AtRestBody<f64>) -> AtRestBody<f64> {
    cut(b, &moved(&cup(CUP - 0.003, CUP_HIGH), [0.0, 0.0, 0.004]))
}

fn centre_of(b: &topo::Body<f64>, e: EdgeKey) -> Point3<f64> {
    let curve = b.get_curve_geom(b.get_edge(e).unwrap().curve);
    let curve = curve.unwrap().certified().unwrap();
    let (t0, t1) = curve.params();
    curve.carrier().eval(0.5 * (t0 + t1))
}

/// The edges of `b` between a wall of each of `kinds`, in either order,
/// whose middle `picked` takes.
fn between(
    b: &AtRestBody<f64>,
    kinds: [geom::SurfaceKind; 2],
    picked: impl Fn(Point3<f64>) -> bool,
) -> Vec<EdgeKey> {
    let [k, l] = kinds;
    b.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let on = faces(b, e).map(|f| b.face_surface(f).unwrap().kind());
            let [f, g] = faces(b, e);
            f != g && (on == [k, l] || on == [l, k]) && picked(centre_of(b, e))
        })
        .collect()
}

fn faces(b: &topo::Body<f64>, e: EdgeKey) -> [FaceKey; 2] {
    let (f, g) = topo::readback::edge_sides(b, e).unwrap().faces();
    [f, g]
}

/// The mug's edge where the handle meets the cup's outside, above its middle
/// or below.
fn rim(b: &AtRestBody<f64>, above: bool) -> Vec<EdgeKey> {
    use geom::SurfaceKind::{Cylinder, Torus};
    let run = between(b, [Cylinder, Torus], |p| {
        p.x.hypot(p.y) > CUP - 0.001 && (p.z > 0.5 * CUP_HIGH) == above
    });
    assert!(!run.is_empty());
    run
}

// ---- The definition. ----

/// A wall, by the numbers of the drawing: how far a point is outside it.
#[derive(Clone, Copy)]
enum Wall {
    Plane(Point3<f64>, Vec3<f64>),
    Rod(Point3<f64>, Vec3<f64>, f64),
    /// Its apex, the way it opens, and its half-angle.
    Cone(Point3<f64>, Vec3<f64>, f64),
    Ring(Point3<f64>, Vec3<f64>, (f64, f64)),
}

impl Wall {
    fn off(self, p: Point3<f64>) -> f64 {
        let split = |o: Point3<f64>, a: Vec3<f64>| {
            let h = (p - o).dot(a);
            (h, (p - o - a * h).norm())
        };
        match self {
            Self::Plane(o, n) => (p - o).dot(n),
            Self::Rod(o, a, r) => split(o, a).1 - r,
            Self::Cone(o, a, half) => {
                let (h, q) = split(o, a);
                q * half.cos() - h * half.sin()
            }
            Self::Ring(o, a, (major, minor)) => {
                let (h, q) = split(o, a);
                (q - major).hypot(h) - minor
            }
        }
    }

    /// The way that [`Self::off`] rises at `p`, by differences.
    fn rises(self, p: Point3<f64>) -> Vec3<f64> {
        let h = 1e-6;
        let along = |v: Vec3<f64>| {
            let at = |s: f64| self.off(p + v * (s * h));
            (8.0 * (at(1.0) - at(-1.0)) - (at(2.0) - at(-2.0))) / (12.0 * h)
        };
        Vec3::new(
            along(Vec3::unit_x()),
            along(Vec3::unit_y()),
            along(Vec3::unit_z()),
        )
        .normalize()
    }
}

/// A ball of radius `ball` rolled along both `walls`, each on its outside
/// where its side is 1 and inside where it is −1, once round `about`: a
/// point and a direction that its path goes round.
struct Path {
    walls: [(Wall, f64); 2],
    ball: f64,
    about: (Point3<f64>, Vec3<f64>),
}

impl Path {
    /// The ball's centre at the angle `a` round [`Self::about`]: Newton's
    /// steps in the half-plane there.
    fn centre(&self, a: f64) -> Point3<f64> {
        let (o, w) = self.about;
        let far = if w.x.abs() < 0.8 {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        };
        let e = (far - w * w.dot(far)).normalize();
        let out = e * a.cos() + w.cross(e) * a.sin();
        let mut p = o + out * (5.0 * self.ball);
        for _ in 0..60 {
            let [f, g] = self
                .walls
                .map(|(wall, side)| (wall.off(p) - side * self.ball, wall.rises(p)));
            let ((a, b), (c, d)) = ((f.1.dot(out), f.1.dot(w)), (g.1.dot(out), g.1.dot(w)));
            let det = a * d - b * c;
            let (s, t) = ((b * g.0 - d * f.0) / det, (c * f.0 - a * g.0) / det);
            p = p + out * s + w * t;
            if s.hypot(t) < 1e-16 {
                break;
            }
        }
        let left = self
            .walls
            .map(|(w, side)| (w.off(p) - side * self.ball).abs());
        assert!(left[0].max(left[1]) < 1e-15, "no centre at {a}: {left:?}");
        p
    }

    /// From the ball's centre `c` to where it touches each wall.
    fn arms(&self, c: Point3<f64>) -> [Vec3<f64>; 2] {
        self.walls.map(|(wall, side)| wall.rises(c) * (-side))
    }

    fn foot(&self, a: f64, wall: usize) -> Point3<f64> {
        let c = self.centre(a);
        c + self.arms(c)[wall] * self.ball
    }

    /// **The volume between the ball and the two walls**, all the way round.
    /// In the plane square to the path, each ray from the centre between the
    /// two contacts leaves the ball at its radius and meets the nearer wall.
    /// A plane square to a path of curvature `k` sweeps `1 − k·offset` for
    /// each unit of length. The path is closed and smooth, so an even sum
    /// round it is as good as its derivatives.
    fn between(&self) -> f64 {
        const ROUND: u32 = 240;
        const ACROSS: u32 = 24;
        let step = TAU / f64::from(ROUND);
        let mut total = 0.0;
        for k in 0..ROUND {
            let a = step * f64::from(k);
            let h = 2e-3;
            let at = [-2.0, -1.0, 0.0, 1.0, 2.0].map(|s| self.centre(a + s * h));
            let c = at[2];
            let d1 = ((at[3] - at[1]) * 8.0 - (at[4] - at[0])) * (1.0 / (12.0 * h));
            let d2 = ((at[3] - c) + (at[1] - c)) * 16.0 - ((at[4] - c) + (at[0] - c));
            let d2 = d2 * (1.0 / (12.0 * h * h));
            let speed = d1.norm();
            let along = d1 * (1.0 / speed);
            let bend = (d2 - along * d2.dot(along)) * (1.0 / (speed * speed));
            let [m, n] = self.arms(c);
            let turn = m.dot(n).acos();
            let ray =
                |s: f64| (m * ((1.0 - s) * turn).sin() + n * (s * turn).sin()) * (1.0 / turn.sin());
            // The first place along the ray that is on a wall, by the wall.
            let hit = |s: f64, i: usize| {
                let (wall, side) = self.walls[i];
                let v = ray(s);
                let off = |t: f64| side * wall.off(c + v * t);
                let (mut lo, mut hi) = (self.ball, self.ball);
                while off(hi) > 0.0 {
                    lo = hi;
                    hi += 0.02 * self.ball;
                    if hi > 50.0 * self.ball {
                        return f64::INFINITY;
                    }
                }
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    if off(mid) > 0.0 { lo = mid } else { hi = mid }
                }
                hi
            };
            // The edge, where the nearer wall changes.
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..50 {
                let mid = 0.5 * (lo + hi);
                if hit(mid, 0) < hit(mid, 1) {
                    lo = mid
                } else {
                    hi = mid
                }
            }
            let (r, r3) = (self.ball, self.ball.powi(3));
            let sliver = |s: f64, i: usize| {
                let t = hit(s, i);
                (t * t - r * r) / 2.0 - bend.dot(ray(s)) * (t.powi(3) - r3) / 3.0
            };
            // The midpoints of three times as many pieces and Richardson.
            let sum = |(p, q): (f64, f64), i: usize| {
                let mid = |n: u32| {
                    let w = (q - p) / f64::from(n);
                    (0..n)
                        .map(|j| sliver(p + w * (f64::from(j) + 0.5), i))
                        .sum::<f64>()
                        * w
                };
                (9.0 * mid(3 * ACROSS) - mid(ACROSS)) / 8.0
            };
            total += speed * turn * (sum((0.0, lo), 0) + sum((lo, 1.0), 1)) * step;
        }
        total
    }
}

/// The mug's handle against the cup, above its middle or below.
fn handles(above: bool, ball: f64) -> Path {
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let (major, minor) = HANDLE;
    let o = Point3::new(CUP, 0.0, 0.5 * CUP_HIGH);
    let up = if above { 1.0 } else { -1.0 };
    Path {
        walls: [
            (Wall::Rod(Point3::origin(), z, CUP), 1.0),
            (Wall::Ring(o, y, (major, minor)), 1.0),
        ],
        ball,
        about: (o + z * (up * major), x),
    }
}

// ---- What is held of a filleted body. ----

/// `volume` is what the kernel measures of a body, with what it is out by.
fn volume(what: &str, b: &AtRestBody<f64>) -> (f64, f64) {
    let at = topo::test_support::pinned_resolution(tol());
    let read = topo::mass_properties(b, tol(), at)
        .unwrap_or_else(|e| panic!("{what}: the body measures: {e:?}"))
        .enclosure;
    (read.volume, read.volume_pad)
}

/// The blended body is at rest under every tier; it has one band for each
/// of `paths`, on its ball, tangent to both walls; and it holds what `b`
/// did, and `sign` times what is between each ball and its walls.
fn assert_blended(
    what: &str,
    (b, of): (&AtRestBody<f64>, &Blended<f64>),
    (paths, sign): (&[Path], f64),
) {
    let body = &of.body;
    assert_eq!(topo::validate(body), Ok(()), "{what}");
    assert_eq!(topo::validate_closed(body), Ok(()), "{what}");
    assert_eq!(topo::validate_geometric(body, tol()), Ok(()), "{what}");
    assert_eq!(of.band_faces.len(), paths.len(), "{what}");
    let marks = topo::contact_marks(body, tol())
        .unwrap_or_else(|e| panic!("{what}: tier 3 refuses the body: {e:?}"));
    let mut wanted = 0.0;
    for path in paths {
        // The band whose places are a ball from the path.
        let (o, _) = path.about;
        let near = |f: &FaceKey| {
            let band = body.face_surface(*f).unwrap().approx().unwrap();
            let (u, v) = (band.window().u, band.window().v);
            (band.fit().eval(u.0, v.0) - o).norm()
        };
        let band = of.band_faces.iter();
        let band = *band.min_by(|f, g| near(f).total_cmp(&near(g))).unwrap();
        let surface = body.face_surface(band).unwrap().approx().unwrap();
        assert_rolled(
            what,
            surface,
            path.ball,
            &|a| path.centre(a),
            [&|a| path.foot(a, 0), &|a| path.foot(a, 1)],
        );
        let around = body.edges().map(|(e, _)| e);
        let around: Vec<_> = around.filter(|&e| faces(body, e).contains(&band)).collect();
        let slits = around.iter().filter(|&&e| faces(body, e) == [band; 2]);
        assert_eq!(slits.count(), 1, "{what}: the band has one slit");
        for &e in &around {
            if faces(body, e) != [band; 2] {
                assert_eq!(marks.get(e), Some(&ContactMark::Tangent), "{what}: {e:?}");
            }
        }
        wanted += path.between();
    }
    let ((before, a), (after, b)) = (volume(what, b), volume(what, body));
    let (made, pad) = (sign * (after - before), a + b);
    println!("{what}: {made:e} ± {pad:e}, wanted {wanted:e}");
    assert!(
        (made - wanted).abs() <= pad + 1e-6 * wanted,
        "{what}: {made:e} ± {pad:e} is not {wanted:e}"
    );
    // So that the volume says that no band is left out, doubled or turned
    // over. `assert_rolled` says where the band is.
    assert!(pad < 0.3 * wanted, "{what}: ± {pad:e} of {wanted:e}");
}

fn filleted(what: &str, b: &AtRestBody<f64>, run: &[EdgeKey], ball: f64) -> Blended<f64> {
    fillet_edges(b, run, ball, tol())
        .unwrap_or_else(|e| panic!("{what} fillets: {}: {:?}", e, e.error))
}

fn assert_meshes(what: &str, body: &AtRestBody<f64>) {
    let mesh = mesh::tessellate(body, 1e-4, tol())
        .unwrap_or_else(|e| panic!("{what}: the body meshes: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: the mesh closes: {e:?}"));
}

// ---- The rows. ----

/// **A mug's handle is filleted where it meets the cup**, above, below, and
/// at both in one request. *Breaks if* the handle's equator, which the edge
/// crosses, is cut in a plane through the handle's axis.
#[test]
fn a_mugs_handle_is_filleted_at_each_rim_and_at_both() {
    let b = mug();
    for (what, sides) in [
        ("the handle above", &[true][..]),
        ("the handle below", &[false]),
        ("both ends of the handle", &[true, false]),
    ] {
        let run: Vec<_> = sides.iter().flat_map(|&above| rim(&b, above)).collect();
        let made = filleted(what, &b, &run, BALL);
        let paths: Vec<_> = sides.iter().map(|&above| handles(above, BALL)).collect();
        assert_blended(what, (&b, &made), (&paths, 1.0));
        if sides.len() == 2 {
            assert_meshes(what, &made.body);
        }
    }
}

/// **The cup is hollowed before the fillet and after it**, and the two are
/// one solid.
#[test]
fn a_mug_is_hollowed_before_its_fillets_and_after() {
    let b = mug();
    let both = |b: &AtRestBody<f64>| [rim(b, true), rim(b, false)].concat();
    let first = hollowed(&b);
    let before = filleted("the hollow mug", &first, &both(&first), BALL);
    let paths = [true, false].map(|above| handles(above, BALL));
    assert_blended("the hollow mug", (&first, &before), (&paths, 1.0));
    let after = hollowed(&filleted("the mug", &b, &both(&b), BALL).body);
    assert_eq!(topo::validate_geometric(&after, tol()), Ok(()));
    let ((v, a), (w, c)) = (volume("before", &before.body), volume("after", &after));
    assert!((v - w).abs() <= a + c, "{v} ± {a} and {w} ± {c}");
}

/// **A handle is filleted wherever the cup's seam is**: drawn so, the rim is
/// met by the handle's equator alone. *Breaks if* the slit can start
/// only at the cup's seam.
#[test]
fn a_handles_own_seam_starts_the_slit() {
    let (major, minor) = HANDLE;
    let handle = moved(
        &turned(circle(major, minor, 0.0)),
        [CUP, 0.0, 0.5 * CUP_HIGH],
    );
    let path = handles(true, BALL);
    // The cup's seam across the rim beside the handle's, and clear of it.
    for (at, edges) in [(0.06, 3), (1.0, 1)] {
        let cup = extruded(SketchPlane::xy(), circle(0.0, CUP, at), CUP_HIGH);
        let b = united(&cup, &handle);
        let run = rim(&b, true);
        assert_eq!(run.len(), edges, "the cup's seam at {at}");
        let what = format!("the cup's seam at {at}");
        let made = filleted(&what, &b, &run, BALL);
        assert_blended(&what, (&b, &made), (std::slice::from_ref(&path), 1.0));
    }
}

/// **A hole drilled where a ring's two seams cross** is filleted: its rim is
/// met twice by the ring's equator and twice by a circle of its tube. *Breaks
/// if* one kind of seam is taken for the other.
#[test]
fn a_hole_where_a_rings_two_seams_cross_is_filleted() {
    let ((major, minor), drill, ball) = (HANDLE, 0.002, 0.0005);
    let ring = turned(circle(major, minor, 0.0));
    let (o, x) = (Point3::origin(), Vec3::unit_x());
    // Drawn from an angle where the drill's own seam meets the rim alone.
    let rod = extruded(SketchPlane::yz(), circle(0.0, drill, 0.7), 0.010);
    let b = cut(&ring, &moved(&rod, [major, 0.0, 0.0]));
    use geom::SurfaceKind::{Cylinder, Torus};
    let run = between(&b, [Cylinder, Torus], |p| p.x > major);
    assert_eq!(run.len(), 5, "the rim is met by five seams");
    let path = Path {
        walls: [
            (Wall::Ring(o, Vec3::unit_y(), (major, minor)), -1.0),
            (Wall::Rod(o, x, drill), 1.0),
        ],
        ball,
        about: (o + x * (major + minor), x),
    };
    let what = "a hole where a ring's seams cross";
    let made = filleted(what, &b, &run, ball);
    assert_blended(what, (&b, &made), (&[path], -1.0));
}

/// A cone standing on z = 0, 15 mm wide there and 8 mm at 40 mm up.
fn taper() -> (AtRestBody<f64>, Wall) {
    // Turned about y, then stood up on z.
    let made = turned(polygon(&[
        (0.0, 0.0),
        (0.015, 0.0),
        (0.008, 0.040),
        (0.0, 0.040),
    ]));
    let up = RigidMotion::rotation(geom_core::UnitVec3::exact_x(), FRAC_PI_2).unwrap();
    let made = finished("taper", topo::transform_rigid(&*made, &up).unwrap());
    let half = (0.007_f64 / 0.040).atan();
    let apex = Point3::new(0.0, 0.0, 0.015 / half.tan());
    (made, Wall::Cone(apex, -Vec3::unit_z(), half))
}

/// A rod of radius 3 mm along x at 20 mm up, `long` from `from`.
fn across(from: f64, long: f64) -> (AtRestBody<f64>, Wall) {
    let on = Point3::new(0.0, 0.0, 0.020);
    let made = extruded(SketchPlane::yz(), circle(0.0, 0.003, 0.0), long);
    (
        moved(&made, [from, 0.0, on.z]),
        Wall::Rod(on, Vec3::unit_x(), 0.003),
    )
}

/// **A hole across a cone, and a branch on one.**
#[test]
fn a_hole_across_a_cone_and_a_branch_on_one_are_filleted() {
    use geom::SurfaceKind::{Cone, Cylinder};
    let ball = 0.0005;
    let (cone, side) = taper();
    let at = (Point3::new(0.0115, 0.0, 0.020), Vec3::unit_x());
    let (rod, wall) = across(-0.030, 0.060);
    let b = cut(&cone, &rod);
    let run = between(&b, [Cone, Cylinder], |p| p.x > 0.0);
    let path = Path {
        walls: [(side, -1.0), (wall, 1.0)],
        ball,
        about: at,
    };
    let what = "a hole across a cone";
    assert_blended(what, (&b, &filleted(what, &b, &run, ball)), (&[path], -1.0));

    let (rod, wall) = across(0.0, 0.040);
    let b = united(&cone, &rod);
    let run = between(&b, [Cone, Cylinder], |_| true);
    let path = Path {
        walls: [(side, 1.0), (wall, 1.0)],
        ball,
        about: at,
    };
    let what = "a branch on a cone";
    let made = filleted(what, &b, &run, ball);
    assert_blended(what, (&b, &made), (&[path], 1.0));
    assert_meshes(what, &made.body);
}

/// **A ring through a slab**, whose edge goes round the tube on a flat
/// face.
#[test]
fn a_ring_through_a_slab_is_filleted() {
    let (major, minor, ball) = (0.020, 0.004, 0.0008);
    let ring = turned(circle(major, minor, 0.0));
    let half = 0.050;
    let square = [(-half, -half), (half, -half), (half, half), (-half, half)];
    let slab = extruded(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.036)),
        polygon(&square),
        0.030,
    );
    let b = united(&slab, &ring);
    let run = between(
        &b,
        [geom::SurfaceKind::Plane, geom::SurfaceKind::Torus],
        |p| p.z > -0.0065 && p.x > 0.0,
    );
    let top = Point3::new((major * major - 0.006 * 0.006_f64).sqrt(), 0.0, -0.006);
    let path = Path {
        walls: [
            (Wall::Plane(top, Vec3::unit_z()), 1.0),
            (
                Wall::Ring(Point3::origin(), Vec3::unit_y(), (major, minor)),
                1.0,
            ),
        ],
        ball,
        about: (top, Vec3::unit_z()),
    };
    let what = "a ring through a slab";
    let made = filleted(what, &b, &run, ball);
    assert_blended(what, (&b, &made), (&[path], 1.0));
}

/// **A ball over half as wide as its bore rounds the bore's floor**: a blind
/// hole in a block, its flat floor aslant. The ball's centre stands nearer the
/// bore's axis than the ball is large, so what is opposite its contact is
/// across the axis, on another half-plane of the bore's. *Breaks if* a contact
/// is asked for along the normal that points out of the block, which on a
/// hole's wall points at the axis.
#[test]
fn a_ball_over_half_its_bore_rounds_a_slanted_floor() {
    use geom::SurfaceKind::{Cylinder, Plane};
    let (bore, tilt) = (0.005, 0.35_f64);
    let (o, z) = (Point3::origin(), Vec3::unit_z());
    let square = |half: f64| polygon(&[(-half, -half), (half, -half), (half, half), (-half, half)]);
    // Turned about y, the rod's lower end is the floor.
    let floor = Vec3::new(-tilt.sin(), 0.0, tilt.cos());
    let under = extruded(
        sweep::test_support::sketch_from_axes(
            o - floor * 0.020,
            Vec3::new(tilt.cos(), 0.0, tilt.sin()),
            Vec3::unit_y(),
            tol(),
        ),
        square(0.030),
        0.020,
    );
    let below = SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.015));
    // Drawn from an angle where the bore's seam meets the floor aslant.
    let rod = extruded(below.clone(), circle(0.0, bore, 1.0), 0.040);
    let block = extruded(below, square(0.012), 0.030);
    let b = cut(&block, &cut(&rod, &under));
    let run = between(&b, [Cylinder, Plane], |p| p.z < 0.010);
    assert!(!run.is_empty());
    for ball in [0.002, 0.003, 0.004] {
        let path = Path {
            walls: [(Wall::Rod(o, z, bore), -1.0), (Wall::Plane(o, floor), 1.0)],
            ball,
            about: (o, z),
        };
        let what = format!("a slanted floor, a ball of {ball}");
        let made = filleted(&what, &b, &run, ball);
        assert_blended(&what, (&b, &made), (&[path], 1.0));
    }
}

/// **Every other pair of kinds that a cone or a ring is of builds, at rest
/// under every tier**: a ring on a ball, on a ring and on a cone, a cone out
/// of a cone, one bored through a ball, and one cut off aslant. *Breaks if*
/// the carve keeps a list of kinds shorter than the fit's.
#[test]
fn every_pair_of_kinds_with_a_cone_or_a_ring_is_carved() {
    use geom::SurfaceKind::{Cone, Plane, Sphere, Torus};
    let turned_by = |b: &AtRestBody<f64>, axis, angle| {
        let turn = RigidMotion::rotation(axis, angle).unwrap();
        finished("turned", topo::transform_rigid(&**b, &turn).unwrap())
    };
    let (x, z) = (
        geom_core::UnitVec3::exact_x(),
        geom_core::UnitVec3::exact_z(),
    );
    let ring = |major, minor| turned(circle(major, minor, 0.0));
    let ball = sweep::test_support::ball_poled_z(0.020, Vec3::new(0.0, 0.0, 0.0), tol());
    let ball = finished("ball", ball);
    let (cone, _) = taper();
    // A slender cone along x.
    let slim = polygon(&[(0.0, 0.0), (0.004, 0.0), (0.003, 0.030), (0.0, 0.030)]);
    let slim = turned_by(&turned(slim), z, -FRAC_PI_2);
    // Ten times as large, for the two that meet: smaller, the cut of one cone
    // by another is not read at a tolerance of a micron.
    let broad = polygon(&[(0.0, 0.0), (0.15, 0.0), (0.08, 0.40), (0.0, 0.40)]);
    let broad = turned_by(&turned(broad), x, FRAC_PI_2);
    let spike = polygon(&[(0.0, 0.0), (0.04, 0.0), (0.03, 0.30), (0.0, 0.30)]);
    let spike = turned_by(&turned(spike), z, -FRAC_PI_2);
    let slab = extruded(
        sweep::test_support::sketch_from_axes(
            Point3::new(0.0, 0.0, 0.030),
            Vec3::new(0.95, 0.0, 0.3),
            Vec3::unit_y(),
            tol(),
        ),
        polygon(&[(-0.05, -0.05), (0.05, -0.05), (0.05, 0.05), (-0.05, 0.05)]),
        0.05,
    );
    let handle = ring(HANDLE.0, HANDLE.1);
    let small = turned_by(&ring(0.012, 0.002), x, 0.3);
    let low = |p: Point3<f64>| p.z > 0.015;
    for (what, b, kinds, at, size) in [
        (
            "a ring on a ball",
            united(&ball, &moved(&handle, [0.020, 0.0, 0.001])),
            [Sphere, Torus],
            &(|_| true) as &dyn Fn(Point3<f64>) -> bool,
            0.001,
        ),
        (
            "a ring on a ring",
            united(&handle, &moved(&small, [0.035, 0.001, 0.0])),
            [Torus, Torus],
            &|_| true,
            0.0005,
        ),
        (
            "a ring on a cone",
            united(&cone, &moved(&ring(0.008, 0.0015), [0.0115, 0.0, 0.020])),
            [Cone, Torus],
            &|_| true,
            0.0005,
        ),
        (
            "a cone out of a cone",
            united(&broad, &moved(&spike, [0.0, 0.0, 0.18])),
            [Cone, Cone],
            &|_| true,
            0.005,
        ),
        (
            "a cone bored into a ball",
            cut(&ball, &moved(&slim, [0.002, 0.003, 0.004])),
            [Cone, Sphere],
            &|_| true,
            0.0005,
        ),
        (
            "a cone cut off aslant",
            cut(&cone, &slab),
            [Cone, Plane],
            &low,
            0.001,
        ),
    ] {
        let run = between(&b, kinds, at);
        assert!(!run.is_empty(), "{what}");
        let made = filleted(what, &b, &run, size);
        assert_eq!(topo::validate(&made.body), Ok(()), "{what}");
        assert_eq!(topo::validate_closed(&made.body), Ok(()), "{what}");
        assert_eq!(
            topo::validate_geometric(&made.body, tol()),
            Ok(()),
            "{what}"
        );
    }
}

/// **What does not build says why.** A chamfer there has no band yet. A ball
/// too large for the hole of the handle stops growing where it is caught.
#[test]
fn what_is_not_built_beside_a_handle_is_refused_by_its_reason() {
    let b = mug();
    let refused = chamfer_edges(&b, &rim(&b, true), BALL, tol()).expect_err("no chamfer");
    assert!(
        matches!(refused.error, BlendError::ChamferArmUnsupported { .. }),
        "{refused}: {:?}",
        refused.error
    );
    let refused = fillet_edges(&b, &rim(&b, true), 0.030, tol()).expect_err("too large");
    assert!(
        matches!(refused.error, BlendError::Ungrown(..)),
        "{refused}: {:?}",
        refused.error
    );
}
