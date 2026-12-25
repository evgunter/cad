//! **Two lofted bodies that cross build under every operation.** Their
//! walls are splines, so each pair of walls that cross is read whole on
//! both charts, with what the two faces share handed in, and its arcs are
//! carried once for the operation: the interior-loop guard and the join
//! read the one section (`boolean::section_table`).
//!
//! Each row's volumes come from outside the kernel: the part the two
//! bodies share is a closed form or a one-dimensional integral of closed
//! forms ([`simpson`]), and so is each body's own. Each result is valid at
//! rest and its mesh is closed.
//!
//! Red against main before the pair was held: the join has no frame for a
//! germ on two spline walls (`GermFrameUnsupported { Nurbs, Nurbs }`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::LoftMatch;
use sweep::test_support::{finished, loft_body_construction};
use topo::{AtRestBody, BooleanError};

/// Where a loft stands: its sketch planes' origin, normal and first axis.
#[derive(Clone, Copy)]
struct Pose {
    origin: [f64; 3],
    normal: [f64; 3],
    first: [f64; 3],
}

const UPRIGHT: Pose = Pose {
    origin: [0.0; 3],
    normal: [0.0, 0.0, 1.0],
    first: [1.0, 0.0, 0.0],
};

/// The planes `heights` along the pose's normal.
fn planes(pose: Pose, heights: &[f64]) -> Vec<SketchPlane<f64>> {
    let v = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]);
    let along = v(pose.normal) * (1.0 / v(pose.normal).norm());
    heights
        .iter()
        .map(|&h| {
            let at = Point3::from_array(pose.origin) + along * h;
            SketchPlane::from_frame(RigidMotion::squared(at, v(pose.normal), v(pose.first)))
        })
        .collect()
}

/// A loft of degree `degree` along its height through one loop a height.
fn loft(
    loops: Vec<ProfileLoop<f64>>,
    heights: &[f64],
    degree: usize,
    pose: Pose,
    t: Tol,
) -> AtRestBody<f64> {
    let sections: Vec<_> = loops.into_iter().map(|l| vec![l]).collect();
    let planes = planes(pose, heights);
    let body = loft_body_construction::<f64>(&sections, &planes, &LoftMatch::InOrder, degree, t)
        .expect("the sections skin")
        .body;
    finished("the loft", body, t)
}

/// A lofted cylinder: two equal circles, each of two half turns.
fn cylinder(r: f64, heights: [f64; 2], pose: Pose, t: Tol) -> AtRestBody<f64> {
    let circle = || {
        bulge_loop(vec![
            (Point2::new(r, 0.0), 1.0),
            (Point2::new(-r, 0.0), 1.0),
        ])
    };
    loft(vec![circle(), circle()], &heights, 1, pose, t)
}

/// A loft through squares of half-widths `half`, one a height.
fn squares(half: &[f64], heights: &[f64], degree: usize, pose: Pose, t: Tol) -> AtRestBody<f64> {
    let square = |s: f64| {
        ProfileLoop::polygon([(-s, -s), (s, -s), (s, s), (-s, s)].map(|(x, y)| Point2::new(x, y)))
    };
    let loops = half.iter().map(|&s| square(s)).collect();
    loft(loops, heights, degree, pose, t)
}

/// `f` over `[a, b]` by Simpson's rule on `n` panels, `n` even.
fn simpson(f: impl Fn(f64) -> f64, (a, b): (f64, f64), n: u32) -> f64 {
    let h = (b - a) / f64::from(n);
    let inner: f64 = (1..n)
        .map(|k| f64::from(2 + 2 * (k % 2)) * f(a + f64::from(k) * h))
        .sum();
    h / 3.0 * (f(a) + inner + f(b))
}

type Op =
    fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<topo::BooleanResult<f64>, BooleanError>;

/// **Every operation of `a` and `b`, either first, builds** at the volume
/// `[a, b, common]` gives it, to within `within` and its own bracket, that
/// bracket no wider than `pad`; its mesh is closed, and the two orders of a
/// union and of an intersection have one count of faces, edges and
/// vertices.
fn every_op_builds(
    what: &str,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    [is_a, is_b, common]: [f64; 3],
    (within, pad): (f64, f64),
    t: Tol,
) {
    let joined = is_a + is_b - common;
    let runs: [(&str, Op, bool, f64); 6] = [
        ("A ∪ B", topo::union, false, joined),
        ("B ∪ A", topo::union, true, joined),
        ("A ∩ B", topo::intersect, false, common),
        ("B ∩ A", topo::intersect, true, common),
        ("A ∖ B", topo::subtract, false, is_a - common),
        ("B ∖ A", topo::subtract, true, is_b - common),
    ];
    let mut counts = Vec::new();
    for (op, run, swapped, want) in runs {
        let what = format!("{what}: {op}");
        let (x, y) = if swapped { (b, a) } else { (a, b) };
        let built = run(x, y, t).unwrap_or_else(|e| panic!("{what}: builds: {e:?}"));
        let body = &built.body().expect("never empty here").body;
        let measured = topo::mass_properties(body, t, topo::test_support::pinned_resolution(t))
            .unwrap_or_else(|e| panic!("{what}: measures: {e:?}"))
            .enclosure;
        println!(
            "{what}: V = {} ± {:e}, want {want}",
            measured.volume, measured.volume_pad
        );
        topo::test_support::assert_volume_near(
            &what,
            measured.volume,
            measured.volume_pad,
            want,
            within,
        );
        assert!(
            measured.volume_pad <= pad,
            "{what}: the volume's half-width {:e}",
            measured.volume_pad
        );
        let mesh = mesh::tessellate(body, 2e-2, t).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: closed: {e:?}"));
        counts.push((
            body.faces().count(),
            body.edges().count(),
            body.vertices().count(),
        ));
    }
    assert_eq!(counts[0], counts[1], "{what}: the two unions");
    assert_eq!(counts[2], counts[3], "{what}: the two common parts");
}

/// The rod's pose across the bodies about the origin: tilted, and turned
/// about its own axis, so no edge or seam of it lies square to theirs.
const ACROSS: Pose = Pose {
    origin: [0.03, 0.1, 0.07],
    normal: [1.0, 0.31, 0.24],
    first: [0.0, 1.0, 0.3],
};

/// **A square rod through a square block, both lofted**: the walls are flat,
/// held as splines, and the rod passes through the block's walls `x = ±1`
/// alone. What the two share is the rod between two parallel planes: its
/// cross-section, `0.8²`, by the length of its axis between them.
#[test]
fn a_lofted_square_rod_through_a_lofted_block_builds() {
    let t = Tol::witness();
    let block = squares(&[1.0, 1.0], &[-1.0, 1.0], 1, UPRIGHT, t);
    let rod = squares(&[0.4, 0.4], &[-2.0, 2.0], 1, ACROSS, t);
    let [x, y, z] = ACROSS.normal;
    let length = 2.0 * (x * x + y * y + z * z).sqrt() / x;
    every_op_builds(
        "the square rod",
        (&block, &rod),
        [8.0, 0.64 * 4.0, 0.64 * length],
        (1e-9, 1e-2),
        t,
    );
}

/// **Two lofted cylinders, one across the other off its axis**: walls that
/// curve, their seams nowhere in line. At each `y` the wide one is
/// `2·√(1 − y²)` across and the narrow one, about `y = 0.1`, is
/// `2·√(0.6² − (y − 0.1)²)` high; `y = 0.1 + 0.6·sin θ` leaves nothing
/// sharp to integrate.
#[test]
fn two_lofted_cylinders_that_cross_build() {
    let t = Tol::witness();
    let across = Pose {
        normal: [1.0, 0.0, 0.0],
        ..ACROSS
    };
    let wide = cylinder(1.0, [-2.0, 2.0], UPRIGHT, t);
    let narrow = cylinder(0.6, [-2.0, 2.0], across, t);
    let common = simpson(
        |theta| {
            let y = 0.1 + 0.6 * theta.sin();
            4.0 * (1.0 - y * y).sqrt() * (0.6 * theta.cos()).powi(2)
        },
        (-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2),
        2_000,
    );
    let round = |r: f64| core::f64::consts::PI * r * r * 4.0;
    every_op_builds(
        "the cylinders",
        (&wide, &narrow),
        [round(1.0), round(0.6), common],
        (1e-9, 1e-2),
        t,
    );
}

/// The part of the convex polygon `p` on the inner side of each edge of the
/// convex polygon `q`, both counter-clockwise, and its area.
fn clipped_area(p: [[f64; 2]; 4], q: [[f64; 2]; 4]) -> f64 {
    let mut kept = p.to_vec();
    for k in 0..4 {
        let (s, e) = (q[k], q[(k + 1) % 4]);
        let side = |v: [f64; 2]| (e[0] - s[0]) * (v[1] - s[1]) - (e[1] - s[1]) * (v[0] - s[0]);
        let mut next = Vec::new();
        for i in 0..kept.len() {
            let (v, w) = (kept[i], kept[(i + 1) % kept.len()]);
            let (sv, sw) = (side(v), side(w));
            if sv >= 0.0 {
                next.push(v);
            }
            if (sv > 0.0 && sw < 0.0) || (sv < 0.0 && sw > 0.0) {
                let f = sv / (sv - sw);
                next.push([v[0] + f * (w[0] - v[0]), v[1] + f * (w[1] - v[1])]);
            }
        }
        kept = next;
    }
    0.5 * (0..kept.len())
        .map(|i| {
            let (v, w) = (kept[i], kept[(i + 1) % kept.len()]);
            v[0] * w[1] - w[0] * v[1]
        })
        .sum::<f64>()
}

/// **Two barrels side by side, one turned and lifted**: both walls curve
/// along their height, the crossing runs through edges between walls, and
/// each one's rim stands against the other's bulge. A barrel's slice `h`
/// above its base is a square of half-width `1 + 1.2·h·(1 − h)`, so what
/// the two share is the integral of two squares' common area
/// ([`clipped_area`]).
#[test]
fn two_barrels_that_cross_build() {
    let t = Tol::witness();
    let (turn, lift) = (0.7_f64, 0.2);
    let turned = Pose {
        origin: [0.9, 0.6, lift],
        first: [turn.cos(), turn.sin(), 0.0],
        ..UPRIGHT
    };
    let barrel = |pose| squares(&[1.0, 1.3, 1.0], &[0.0, 0.5, 1.0], 2, pose, t);
    let half = |h: f64| 1.0 + 1.2 * h * (1.0 - h);
    let slice = |h: f64, pose: Pose| {
        let (w, [c, s, _]) = (half(h), pose.first);
        [[-w, -w], [w, -w], [w, w], [-w, w]].map(|[x, y]| {
            [
                pose.origin[0] + c * x - s * y,
                pose.origin[1] + s * x + c * y,
            ]
        })
    };
    let common = simpson(
        |z| clipped_area(slice(z, UPRIGHT), slice(z - lift, turned)),
        (lift, 1.0),
        20_000,
    );
    let own = simpson(|h| 4.0 * half(h).powi(2), (0.0, 1.0), 200);
    every_op_builds(
        "the barrels",
        (&barrel(UPRIGHT), &barrel(turned)),
        [own, own, common],
        (1e-7, 1e-2),
        t,
    );
}
