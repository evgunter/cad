//! **An edge that touches a curved wall inside a face is cut at the touch**,
//! as one that touches a plane is: every operation builds a body whole at
//! rest, at the volume of its closed form or of an integral here.
//!
//! The touches are of a straight edge with a cylinder, a cone and a ball, its
//! material across the wall, off it and round it, and of a round edge and an
//! ellipse with a wall that they go round, stand inside or stand beside. A
//! pipe's and a ball's own seam, which no user drew, are among them. The
//! last rows hold what stays refused: a touch in the
//! band's gap, one whose arc a face's rim comes into, a torus and a spline.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, RigidMotion, Vec3};
use profile::{ProfileLoop, RawLoop, test_support::bulge_loop};
use sweep::Revolution;
use sweep::test_support::{
    ball_poled_z, extruded, finished, revolved_about_y, sketch_from_axes, stacked_at,
};
use topo::{AtRestBody, BooleanError, BooleanErrorKind, BooleanResult, validate_geometric};

use crate::line_contact_support::tol;

type Span = (f64, f64);
type Solid = AtRestBody<f64>;
type Built = Result<BooleanResult<f64>, BooleanError>;

/// The radius of every straight-edge row's wall at the touch.
const R: f64 = 0.4;

/// The solid of revolution about `y` of `(radius, height, bulge)`, turned
/// `seam` about its axis and moved `by`.
fn turned(outline: &[(f64, f64, f64)], seam: f64, by: Vec3<f64>) -> Solid {
    let points = outline.iter().map(|p| (Point2::new(p.0, p.1), p.2));
    let made = revolved_about_y(points.collect(), Revolution::Full, tol());
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), seam);
    let made = topo::transform_rigid(&made, &geom_core::test_support::rigid(&turn, tol()));
    let made = topo::transform_rigid(&made.unwrap(), &RigidMotion::translation(by).unwrap());
    finished("a solid of revolution", made.unwrap(), tol())
}

fn volume(what: &str, of: &Solid) -> f64 {
    topo::test_support::pinned_volume(what, of, tol()).volume
}

fn every_op(a: &Solid, b: &Solid) -> [(&'static str, Built); 6] {
    [
        ("a - b", topo::subtract(a, b, tol())),
        ("b - a", topo::subtract(b, a, tol())),
        ("a & b", topo::intersect(a, b, tol())),
        ("b & a", topo::intersect(b, a, tol())),
        ("a | b", topo::union(a, b, tol())),
        ("b | a", topo::union(b, a, tol())),
    ]
}

/// The operations whose result meshes: all of them, or those named.
enum Meshes {
    All,
    AllBut(&'static [&'static str]),
}

/// Every operation of `a` and `b`, which share `both`, builds at its volume
/// to `within`, whole at rest, and closed as a mesh where `meshes` says.
fn builds_every_op(what: &str, a: &Solid, b: &Solid, both: f64, within: f64, meshes: &Meshes) {
    let (va, vb) = (volume(what, a), volume(what, b));
    for (op, built) in every_op(a, b) {
        let want = match op {
            "a - b" => va - both,
            "b - a" => vb - both,
            "a & b" | "b & a" => both,
            _ => va + vb - both,
        };
        let built = built.unwrap_or_else(|e| panic!("{what}, {op}: {e}"));
        let Some(body) = built.body() else {
            assert!(want.abs() < within, "{what}, {op}: empty, not {want}");
            continue;
        };
        let body = &body.body;
        let got = volume(what, body);
        assert!(
            (got - want).abs() < within,
            "{what}, {op}: {got}, not {want}"
        );
        validate_geometric(body, tol()).unwrap_or_else(|e| panic!("{what}, {op}: {e:?}"));
        let mesh = mesh::tessellate(body, 2e-2, tol());
        if matches!(meshes, Meshes::AllBut(ops) if ops.contains(&op)) {
            assert!(
                matches!(mesh, Err(mesh::TessellateError::FoldedTriangle { .. })),
                "{what}, {op}: the face ends in a cusp at the touch, which folds"
            );
            continue;
        }
        let mesh = mesh.unwrap_or_else(|e| panic!("{what}, {op}: {e:?}"));
        mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}, {op}: {e:?}"));
    }
}

fn refuses_every_op(what: &str, a: &Solid, b: &Solid, is: &[BooleanErrorKind]) {
    for (op, built) in every_op(a, b) {
        let refused = built.map(|_| ()).expect_err(op);
        assert!(is.contains(&refused.kind()), "{what}, {op}: {refused:?}");
    }
}

/// The integral of `of` over the pieces between `cuts`. The midpoint rule in
/// the angle of `x = middle - half * cos(angle)`, which is smooth where `of`
/// meets a piece's end as a square root does.
fn integral(cuts: &[f64], of: impl Fn(f64) -> f64) -> f64 {
    const STEPS: u32 = 4_000;
    let step = PI / f64::from(STEPS);
    let piece = |a: f64, b: f64| -> f64 {
        let (middle, half) = (0.5 * (a + b), 0.5 * (b - a));
        (0..STEPS)
            .map(|k| {
                let (sin, cos) = (step * (f64::from(k) + 0.5)).sin_cos();
                of(middle - half * cos) * half * sin * step
            })
            .sum()
    };
    cuts.windows(2).map(|w| piece(w[0], w[1])).sum()
}

/// The area of a disc of radius `r` about 0 between `x` and `y`.
fn strip(r: f64, (x, y): Span) -> f64 {
    if r <= 0.0 {
        return 0.0;
    }
    let to = |x: f64| {
        let x = x.clamp(-r, r);
        x * (r * r - x * x).sqrt() + r * r * (x / r).asin()
    };
    to(y) - to(x)
}

/// The area two discs share, their centres `d` apart.
fn lens(a: f64, b: f64, d: f64) -> f64 {
    if a <= 0.0 || d >= a + b {
        return 0.0;
    }
    if d <= (a - b).abs() {
        return PI * a.min(b).powi(2);
    }
    let segment = |r: f64, other: f64| {
        let half = ((d * d + r * r - other * other) / (2.0 * d * r)).acos();
        r * r * (half - 0.5 * (2.0 * half).sin())
    };
    segment(a, b) + segment(b, a)
}

/// The solids whose wall is [`R`] from the axis at `y = 0`: its outline, its
/// radius at a height, its heights, and where the side `x = -y` of the
/// upright wedge leaves its disc.
struct Wall {
    what: &'static str,
    outline: &'static [(f64, f64, f64)],
    radius: fn(f64) -> f64,
    heights: Span,
    leaves: f64,
}

const WALLS: [Wall; 3] = [
    Wall {
        what: "a cylinder",
        outline: &[
            (0.0, -1.0, 0.0),
            (R, -1.0, 0.0),
            (R, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ],
        radius: |_| R,
        heights: (-1.0, 1.0),
        leaves: 2.0 * R,
    },
    Wall {
        what: "a cone",
        outline: &[
            (0.0, -1.0, 0.0),
            (0.6, -1.0, 0.0),
            (0.2, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ],
        radius: |y| R - 0.2 * y,
        heights: (-1.0, 1.0),
        leaves: 2.0 / 3.0,
    },
    Wall {
        what: "a ball",
        outline: &[(0.0, -R, 1.0), (0.0, R, 0.0)],
        radius: |y| (R * R - y * y).max(0.0).sqrt(),
        heights: (-R, R),
        leaves: R,
    },
];

impl Wall {
    /// It, turned `seam` about its axis, its wall at the origin.
    fn at_the_edge(&self, seam: f64, off: f64) -> Solid {
        turned(self.outline, seam, Vec3::new(off - R, 0.0, 0.0))
    }

    /// What the upright wedge `y > |x|` holds of it.
    fn in_the_upright_wedge(&self) -> f64 {
        let cuts = [0.0, self.leaves, self.heights.1];
        // The sides are `y` to either side of the edge, which is `R` from
        // the axis.
        integral(&cuts, |y| strip((self.radius)(y), (R - y, R + y)))
    }
}

/// A square prism of side 1.5 over `z`, whose corner edge is the `z` axis, its
/// quarter turned `from` degrees.
fn wedge(from: f64, z: Span) -> Solid {
    let at = |deg: f64| {
        let (sin, cos) = f64::to_radians(deg).sin_cos();
        (1.5 * cos, 1.5 * sin)
    };
    let (u, v) = (at(from), at(from + 90.0));
    outline_over(&[(0.0, 0.0), u, (u.0 + v.0, u.1 + v.1), v], z)
}

fn outline_over(outline: &[Span], z: Span) -> Solid {
    let plane = sketch_from_axes(
        Point3::new(0.0, 0.0, z.0),
        Vec3::unit_x(),
        Vec3::unit_y(),
        tol(),
    );
    let points = outline.iter().map(|p| (Point2::new(p.0, p.1), 0.0));
    let made = extruded(plane, vec![bulge_loop(points.collect())], z.1 - z.0, tol());
    finished("a prism", made, tol())
}

/// The wedge's two sides cross the solid, one to either side of the touch,
/// which is inside the wall's face or on the wall's own seam.
#[test]
fn a_corner_edge_that_touches_a_wall() {
    let block = wedge(45.0, (-1.0, 1.0));
    for wall in &WALLS {
        let both = wall.in_the_upright_wedge();
        for seam in [0.0, 0.7] {
            let solid = wall.at_the_edge(seam, 0.0);
            builds_every_op(wall.what, &block, &solid, both, 1e-6, &Meshes::All);
        }
    }
}

/// The wedge stands off the solid but for its edge: the two share a point.
#[test]
fn a_corner_edge_that_touches_a_wall_from_outside() {
    for wall in &WALLS {
        let solid = wall.at_the_edge(0.7, 0.0);
        builds_every_op(
            wall.what,
            &wedge(-45.0, (-1.0, 1.0)),
            &solid,
            0.0,
            1e-6,
            &Meshes::All,
        );
    }
}

/// The edge is a notch's, and the solid stands in the block but for the
/// point it touches the notch's root at.
#[test]
fn a_notchs_root_that_touches_a_wall() {
    let notched = [
        (0.0, 0.0),
        (2.0, 2.0),
        (-2.0, 2.0),
        (-2.0, -2.0),
        (2.0, -2.0),
    ];
    let block = outline_over(&notched, (-1.0, 1.0));
    for wall in &WALLS {
        let solid = wall.at_the_edge(0.7, 0.0);
        let whole = volume(wall.what, &solid);
        builds_every_op(wall.what, &block, &solid, whole, 1e-6, &Meshes::All);
    }
}

/// Two walls on one edge: two touches, and a touch beside a crossing.
#[test]
fn an_edge_that_touches_twice_and_one_that_touches_and_crosses() {
    let [cylinder, ..] = &WALLS;
    let block = wedge(45.0, (-1.0, 1.0));
    let one = |off: f64, z: f64| turned(cylinder.outline, 0.7, Vec3::new(off - R, 0.0, z));
    let share = |off: f64| {
        let (lo, hi) = (R - off, off + R);
        // The side `x = -y` leaves the disc at `hi`, and before `off` both
        // sides are inside it.
        let cuts = [0.0, off, hi, 1.0];
        integral(&cuts, |y| strip(R, (lo - y, lo + y)))
    };
    for (what, off) in [("two touches", 0.0), ("a touch and a crossing", 0.1)] {
        let pair = topo::union(&one(0.0, -0.45), &one(off, 0.45), tol()).unwrap();
        let pair = &pair.body().unwrap().body;
        let both = share(0.0) + share(off);
        builds_every_op(what, &block, pair, both, 1e-6, &Meshes::All);
    }
}

/// How near a volume comes whose walls end on a section of a torus, a curve
/// fitted to the tolerance along metres of it.
fn fitted() -> f64 {
    1e-6 + 300.0 * tol().eps()
}

/// The donut of radii 1.5 and 0.5 about `y`, drawn as two arcs, so that the
/// circles of radius 1.5 at its top and its bottom are edges.
fn donut() -> Solid {
    turned(&[(1.5, -0.5, 1.0), (1.5, 0.5, 1.0)], 0.0, Vec3::zero())
}

/// What the donut shares with a solid about a parallel axis `d` aside, of
/// `radius` at a height.
fn in_the_donut(d: f64, radius: impl Fn(f64) -> f64) -> f64 {
    // The slices' kinks are inside the pieces, which are short.
    let cuts: Vec<f64> = (0..=60)
        .map(|k| -0.5 * (PI * f64::from(k) / 60.0).cos())
        .collect();
    integral(&cuts, |y| {
        let half = (0.25 - y * y).max(0.0).sqrt();
        lens(1.5 + half, radius(y), d) - lens(1.5 - half, radius(y), d)
    })
}

/// **A donut's two circles touch a rod's side from inside it.** The face
/// between a circle and the section ends in a cusp there.
#[test]
fn a_donuts_circles_that_touch_a_rods_side() {
    let rod = [
        (0.0, -1.0, 0.0),
        (1.7, -1.0, 0.0),
        (1.7, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ];
    let folds = Meshes::AllBut(&["b - a", "a & b", "b & a"]);
    for (what, by) in [
        ("aside in x", Vec3::new(0.2, 0.0, 0.0)),
        ("aside in z", Vec3::new(0.0, 0.0, 0.2)),
    ] {
        let both = in_the_donut(0.2, |_| 1.7);
        builds_every_op(
            what,
            &donut(),
            &turned(&rod, 0.7, by),
            both,
            fitted(),
            &folds,
        );
    }
}

/// The upper circle goes round a cone's side and touches it, and the lower
/// one is inside the cone.
#[test]
fn a_donuts_circle_that_touches_a_cones_side() {
    let cone = [
        (0.0, -1.0, 0.0),
        (2.0, -1.0, 0.0),
        (1.2, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ];
    let cone = turned(&cone, 0.7, Vec3::new(0.1, 0.0, 0.0));
    let both = in_the_donut(0.1, |y| 1.6 - 0.4 * y);
    let folds = Meshes::AllBut(&["a - b", "a | b", "b | a"]);
    builds_every_op("a cone", &donut(), &cone, both, fitted(), &folds);
}

/// **The radii nearly agree**, so the circle is within the band of the wall
/// over an arc some thousandths long. The cut may stand anywhere on it, and
/// the volume is the same.
#[test]
fn a_touch_of_nearly_equal_radii_is_cut_anywhere_on_its_arc() {
    let d = 1.5e-3;
    let rod = [
        (0.0, -1.0, 0.0),
        (1.5 + d, -1.0, 0.0),
        (1.5 + d, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ];
    let rod = turned(&rod, 0.7, Vec3::new(d, 0.0, 0.0));
    let both = in_the_donut(d, |_| 1.5 + d);
    let folds = Meshes::AllBut(&["b - a", "a & b", "b & a"]);
    builds_every_op("1e-3 apart", &donut(), &rod, both, fitted(), &folds);
}

/// A pin of radius 0.2 across the pipe at mid-height, its axis 0.2 aside of
/// the pipe's and turned `from` the seam, its own two seams rolled.
fn pin(from: f64, roll: f64) -> Solid {
    let along = Vec3::new(from.cos(), 0.0, -from.sin());
    let aside = Vec3::new(from.sin(), 0.0, from.cos());
    let up = along.cross(aside);
    let u = aside * roll.cos() + up * roll.sin();
    let at = Point3::new(0.0, 1.0, 0.0) + aside * 0.2 - along * 2.0;
    let round = bulge_loop(vec![
        (Point2::new(-0.2, 0.0), 1.0),
        (Point2::new(0.2, 0.0), 1.0),
    ]);
    let plane = sketch_from_axes(at, u, along.cross(u), tol());
    finished("a pin", extruded(plane, vec![round], 4.0, tol()), tol())
}

/// **A pipe's seam grazes the side of a pin through both its walls**, at
/// each end of the hole and with the pin's own seams turned.
#[test]
fn a_pipes_seam_that_grazes_a_pins_side() {
    let outline = [
        (0.55, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (1.0, 2.0, 0.0),
        (0.55, 2.0, 0.0),
    ];
    let pipe = turned(&outline, 0.0, Vec3::zero());
    // The pin's chord in either wall, over the pin's disc `x` aside.
    let both = integral(&[0.0, 0.4], |x| {
        let height = 2.0 * (0.04 - (x - 0.2).powi(2)).max(0.0).sqrt();
        2.0 * height * ((1.0 - x * x).sqrt() - (0.3025 - x * x).sqrt())
    });
    for (from, roll) in [(0.0, 0.0), (0.0, 0.3), (PI, 0.0)] {
        let what = format!("seam {from}, roll {roll}");
        builds_every_op(&what, &pipe, &pin(from, roll), both, 1e-6, &Meshes::All);
    }
}

/// A ball of radius 1 and a ball that touches the plane of its seam at a
/// point of the seam, whichever way its own wall runs.
#[test]
fn a_balls_seam_that_touches_a_ball() {
    let whole = ball_poled_z(1.0, Vec3::zero(), tol());
    let ball = finished("a ball", whole, tol());
    for (up, r) in [(0.0_f64, 0.5), (25.0, 0.2), (180.0, 0.5)] {
        let (sin, cos) = up.to_radians().sin_cos();
        let tool = ball_poled_z(r, Vec3::new(cos, r, sin), tol());
        let tool = finished("a ball", tool, tol());
        let apart = 1.0_f64.hypot(r);
        let both = PI
            * (1.0 + r - apart).powi(2)
            * (apart * apart + 2.0 * apart * (1.0 + r) - 3.0 * (1.0 - r).powi(2))
            / (12.0 * apart);
        builds_every_op(&format!("{up} up"), &ball, &tool, both, 1e-6, &Meshes::All);
    }
}

/// The part of convex `ring` where `inside` is positive.
fn clipped(ring: &[Span], inside: impl Fn(Span) -> f64) -> Vec<Span> {
    let next = ring.iter().cycle().skip(1);
    ring.iter()
        .zip(next)
        .flat_map(|(&p, &q)| {
            let (a, b) = (inside(p), inside(q));
            let t = a / (a - b);
            let cut = (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1));
            [
                (a >= 0.0).then_some(p),
                ((a >= 0.0) != (b >= 0.0)).then_some(cut),
            ]
        })
        .flatten()
        .collect()
}

/// **An ellipse touches a rod's side.** The end of a rod about `z`, cut 30
/// degrees off square, is a circle again along the rod's direction mirrored
/// in the cut's normal, 60 degrees off `z`. A second rod runs that way, its
/// side against the ellipse from outside and round it, so the two rods' walls
/// cross at the touch.
#[test]
fn a_slanted_rods_rim_that_touches_a_rods_side() {
    const ROD: f64 = 0.3;
    let (sin, cos) = (PI / 6.0).sin_cos();
    // Its two seams stand across `y`, where one crosses the section: a loop
    // whose one vertex is the touch is not built.
    let round = |r: f64| {
        bulge_loop(vec![
            (Point2::new(0.0, -r), 1.0),
            (Point2::new(0.0, r), 1.0),
        ])
    };
    let normal = Vec3::new(sin, 0.0, cos);
    let level = Vec3::new(cos, 0.0, -sin);
    let foot = sketch_from_axes(
        Point3::new(0.0, 0.0, -1.0),
        Vec3::unit_x(),
        Vec3::unit_y(),
        tol(),
    );
    let rod = finished("a rod", extruded(foot, vec![round(ROD)], 2.0, tol()), tol());
    let square = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
    let square = bulge_loop(square.map(|p| (Point2::new(p.0, p.1), 0.0)).to_vec());
    let over = sketch_from_axes(Point3::origin(), level, Vec3::unit_y(), tol());
    let over = finished("a block", extruded(over, vec![square], 2.0, tol()), tol());
    let rod = topo::subtract(&rod, &over, tol()).unwrap();
    let rod = &rod.body().unwrap().body;

    let (sin2, cos2) = (PI / 3.0).sin_cos();
    let along = Vec3::new(sin2, 0.0, cos2);
    let across = Vec3::new(cos2, 0.0, -sin2);
    let (up, side) = (40.0_f64).to_radians().sin_cos();
    for (what, r, apart) in [("from outside", 0.2, 0.5), ("from round it", 0.4, 0.1)] {
        let middle = Point3::origin() + across * (apart * side) + Vec3::unit_y() * (apart * up);
        let plane = sketch_from_axes(middle - along * 2.0, across, Vec3::unit_y(), tol());
        let tool = finished("a rod", extruded(plane, vec![round(r)], 4.0, tol()), tol());
        // Each slice across `y` is a polygon.
        let (low, high) = ((apart * up - r).max(-ROD), (apart * up + r).min(ROD));
        let cuts: Vec<f64> = (0..=100)
            .map(|k| low + (high - low) * 0.5 * (1.0 - (PI * f64::from(k) / 100.0).cos()))
            .collect();
        let both = integral(&cuts, |y| {
            let half = (ROD * ROD - y * y).max(0.0).sqrt();
            let width = (r * r - (y - apart * up).powi(2)).max(0.0).sqrt();
            let mut ring = vec![(-half, -1.0), (half, -1.0), (half, 1.0), (-half, 1.0)];
            ring = clipped(&ring, |p| -(p.0 * normal.x + p.1 * normal.z));
            let off = |p: Span| p.0 * across.x + p.1 * across.z - apart * side;
            ring = clipped(&ring, |p| width - off(p));
            ring = clipped(&ring, |p| width + off(p));
            ring = clipped(&ring, |p| 2.0 - (p.0 * along.x + p.1 * along.z));
            ring = clipped(&ring, |p| 2.0 + (p.0 * along.x + p.1 * along.z));
            let next = ring.iter().cycle().skip(1);
            let twice = ring.iter().zip(next).map(|(p, q)| p.0 * q.1 - q.0 * p.1);
            0.5 * twice.sum::<f64>()
        });
        builds_every_op(
            what,
            rod,
            &tool,
            both,
            1e-6 + 10.0 * tol().eps(),
            &Meshes::All,
        );
    }
}

/// **A touch is one within the band**: within half of it every operation
/// builds, and in the band's gap every one refuses.
#[test]
fn a_touch_off_by_the_band_builds_or_refuses_by_it() {
    let eps = tol().eps();
    let block = wedge(45.0, (-1.0, 1.0));
    for wall in &WALLS[..2] {
        for by in [-0.5, 0.5] {
            let solid = wall.at_the_edge(0.7, by * eps);
            // The volume moves by the shift times the wedge's own section.
            let within = 1e-6 + 4.0 * eps;
            let both = wall.in_the_upright_wedge();
            builds_every_op(wall.what, &block, &solid, both, within, &Meshes::All);
        }
        for by in [-3.0, 3.0] {
            let solid = wall.at_the_edge(0.7, by * eps);
            let gap = [BooleanErrorKind::CurvedPierceEscalated];
            refuses_every_op(wall.what, &block, &solid, &gap);
        }
    }
}

/// **A touch whose arc the face's rim comes into keeps the refusal**: the
/// rod's cap stands 1e-6 past the edge, and the touch's arc in the band is
/// longer, so which face holds the touch is not shown.
#[test]
fn a_touch_beside_a_rim_refuses() {
    let top = 0.02 * tol().eps().sqrt();
    let rod = [
        (0.0, -1.0, 0.0),
        (R, -1.0, 0.0),
        (R, top, 0.0),
        (0.0, top, 0.0),
    ];
    let rod = turned(&rod, 0.7, Vec3::new(-R, 0.0, 0.0));
    let is = [BooleanErrorKind::CurvedPierceUnsupported];
    refuses_every_op("a rim beside", &wedge(45.0, (-1.0, 1.0)), &rod, &is);
}

/// **A torus's and a spline wall's touches are not read**: the edge's roots
/// are searched there, and a touch among them is not certified.
#[test]
fn an_edge_that_touches_a_torus_or_a_spline_wall_refuses() {
    let block = wedge(45.0, (-1.0, 1.0));
    let ring = turned(
        &[(0.3, 0.0, 1.0), (0.5, 0.0, 1.0)],
        0.7,
        Vec3::new(-0.5, 0.0, 0.0),
    );
    let square = |half: f64| {
        vec![<ProfileLoop<f64> as RawLoop<f64>>::polygon(
            [(-half, -half), (half, -half), (half, half), (-half, half)]
                .map(|(x, y)| Point2::new(x, y)),
        )]
    };
    // Half as wide as 1.2 at its middle, where its wall stands along `z`.
    let barrel = sweep::loft_body::<f64>(
        &[1.0, 1.4, 1.0].map(square),
        &stacked_at(&[-1.0, 0.0, 1.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    );
    let barrel = finished("a barrel", barrel.unwrap().body.into_body(), tol());
    let aside = RigidMotion::translation(Vec3::new(-1.4, 0.1, 0.0)).unwrap();
    let barrel = finished(
        "a barrel",
        topo::transform_rigid(&barrel, &aside).unwrap(),
        tol(),
    );
    let torus = [BooleanErrorKind::CurvedPierceUnsupported];
    refuses_every_op("a torus", &block, &ring, &torus);
    let spline = [BooleanErrorKind::SplineCrossingUnsettled];
    refuses_every_op("a barrel", &wedge(45.0, (-0.7, 0.6)), &barrel, &spline);
}
