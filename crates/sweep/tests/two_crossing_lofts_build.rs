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
/// bracket as narrow as the resolution asked (at the least ε the reading
/// may stop at the kernel's work first, within `1e-4`); its mesh is closed, and the two orders of a
/// union and of an intersection have one count of faces, edges and
/// vertices.
fn every_op_builds(
    what: &str,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    [is_a, is_b, common]: [f64; 3],
    within: f64,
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
            .unwrap_or_else(|e| panic!("{what}: measures: {e:?}"));
        let (stop, measured) = (measured.stop, measured.enclosure);
        println!(
            "{what}: V = {} ± {:e}, want {want}, {stop:?}",
            measured.volume, measured.volume_pad
        );
        topo::test_support::assert_volume_near(
            &what,
            measured.volume,
            measured.volume_pad,
            want,
            within,
        );
        // A resolution is a mean displacement of the boundary, so it
        // bounds the volume's half-width by itself times the area.
        let asked = topo::test_support::pinned_len(t) * measured.surface_area;
        let least = t.eps() <= test_utils::least_eps();
        assert!(
            stop == topo::Stop::Met || (least && stop == topo::Stop::Wall),
            "{what}: {stop:?}"
        );
        assert!(
            measured.volume_pad <= if least { 1e-4 } else { asked },
            "{what}: the volume's half-width {:e}, asked {asked:e}",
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
        1e-9,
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
        1e-9,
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
        1e-7,
        t,
    );
}

/// Whether the row `name` is asked at this run's ε: 1e-9 alone, for its
/// cost. It takes a minute or two at each ε, and the three rows above ask
/// every ε of the same path.
fn asked_here(name: &str, t: Tol) -> bool {
    let asked = t.eps() == 1e-9;
    if !asked {
        test_utils::vacuity::stood_down(
            name,
            "a minute or two at each ε; the three rows before it ask every one",
        );
    }
    asked
}

/// The barrel the poses below cross: half-width `1.25 − 0.25·z²` over
/// `z ∈ [−1, 1]`.
fn upright_barrel(t: Tol) -> AtRestBody<f64> {
    squares(&[1.0, 1.25, 1.0], &[-1.0, 0.0, 1.0], 2, UPRIGHT, t)
}

/// [`upright_barrel`]'s volume, `∫ (2·(1.25 − 0.25·z²))² dz` over `[−1, 1]`.
const BARREL: f64 = 8.0 * (1.5625 - 0.625 / 3.0 + 0.0625 / 5.0);

/// **How much of the segment over `span` along the pose's normal, through
/// the point `(x, y)` of its sketch plane, is inside [`upright_barrel`].**
/// The barrel is convex, so the segment meets it in one stretch, found by
/// bisection from the point of it deepest inside, itself found by ternary
/// search on a depth concave along the segment.
fn chord_in_the_barrel(pose: Pose, (x, y): (f64, f64), span: (f64, f64)) -> f64 {
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let unit = |a: [f64; 3]| a.map(|c| c / dot(a, a).sqrt());
    let w = unit(pose.normal);
    let along = dot(pose.first, w);
    let u = unit(core::array::from_fn(|i| pose.first[i] - along * w[i]));
    let v = [
        w[1] * u[2] - w[2] * u[1],
        w[2] * u[0] - w[0] * u[2],
        w[0] * u[1] - w[1] * u[0],
    ];
    let depth = |s: f64| {
        let p: [f64; 3] = core::array::from_fn(|i| pose.origin[i] + x * u[i] + y * v[i] + s * w[i]);
        let half = 1.25 - 0.25 * p[2] * p[2];
        (half - p[0].abs().max(p[1].abs())).min(1.0 - p[2].abs())
    };
    let (mut lo, mut hi) = span;
    for _ in 0..80 {
        let third = (hi - lo) / 3.0;
        if depth(lo + third) < depth(hi - third) {
            lo += third;
        } else {
            hi -= third;
        }
    }
    let deepest = 0.5 * (lo + hi);
    if depth(deepest) <= 0.0 {
        return 0.0;
    }
    let leaves = |end: f64| {
        if depth(end) >= 0.0 {
            return end;
        }
        let (mut inside, mut outside) = (deepest, end);
        for _ in 0..50 {
            let mid = 0.5 * (inside + outside);
            if depth(mid) >= 0.0 {
                inside = mid;
            } else {
                outside = mid;
            }
        }
        inside
    };
    leaves(span.1) - leaves(span.0)
}

/// A round rod's part inside [`upright_barrel`]: [`chord_in_the_barrel`]
/// over its section, at the middles of `300 × 300` cells of one area.
fn rod_in_the_barrel(r: f64, pose: Pose, span: (f64, f64)) -> f64 {
    let n = 300_u32;
    let cell = core::f64::consts::PI * r * r / f64::from(n * n);
    (0..n * n)
        .map(|k| {
            let rho = r * (f64::from(k / n) + 0.5).sqrt() / f64::from(n).sqrt();
            let theta = core::f64::consts::TAU * (f64::from(k % n) + 0.5) / f64::from(n);
            cell * chord_in_the_barrel(pose, (rho * theta.cos(), rho * theta.sin()), span)
        })
        .sum()
}

/// **A rod that leaves a barrel through the edge between two walls**, at
/// the loft's corner line, and **a thin one that crosses a wall beside that
/// edge**.
#[test]
fn a_lofted_rod_through_a_barrels_corner_and_a_thin_one_beside_it_build() {
    let t = Tol::witness();
    if !asked_here("a rod through a barrel's corner", t) {
        return;
    }
    let first = [0.0, 1.0, 0.0];
    for (what, r, length, origin, normal, within) in [
        (
            "through the corner",
            0.3,
            3.0,
            [0.4, 0.45, 0.05],
            [1.0, 0.9, 0.1],
            2e-5,
        ),
        (
            "beside the corner",
            0.05,
            2.0,
            [0.3, 1.12, 0.1],
            [1.0, 0.02, 0.01],
            1e-6,
        ),
    ] {
        let pose = Pose {
            origin,
            normal,
            first,
        };
        every_op_builds(
            what,
            (&upright_barrel(t), &cylinder(r, [0.0, length], pose, t)),
            [
                BARREL,
                core::f64::consts::PI * r * r * length,
                rod_in_the_barrel(r, pose, (0.0, length)),
            ],
            within,
            t,
        );
    }
}

/// **Walls of different degree and knots**: the barrel, quadratic along its
/// height with no inner knot, and a square rod skinned as a cubic through
/// five equal squares, unevenly spaced. The rod is a straight one, so what
/// the two share is its section's chords in the barrel.
#[test]
fn a_cubic_rod_through_a_quadratic_barrel_builds() {
    let t = Tol::witness();
    if !asked_here("a cubic rod through a barrel", t) {
        return;
    }
    let rod = squares(&[0.4; 5], &[-2.0, -1.2, 0.1, 1.1, 2.0], 3, ACROSS, t);
    let n = 300_u32;
    let at = |k: u32| 0.8 * (f64::from(k) + 0.5) / f64::from(n) - 0.4;
    let cell = 0.64 / f64::from(n * n);
    let common = (0..n * n)
        .map(|k| cell * chord_in_the_barrel(ACROSS, (at(k / n), at(k % n)), (-2.0, 2.0)))
        .sum();
    every_op_builds(
        "the cubic rod",
        (&upright_barrel(t), &rod),
        [BARREL, 0.64 * 4.0, common],
        2e-5,
        t,
    );
}

/// **A closed wall crossed at its seams**: the narrow cylinder's axis meets
/// the wide one's, and its walls cross the lines where the wide one's two
/// half turns join. Two crossing loops, each through both walls of each.
#[test]
fn a_lofted_cylinder_across_anothers_seams_builds() {
    let t = Tol::witness();
    if !asked_here("a cylinder across another's seams", t) {
        return;
    }
    let across = Pose {
        origin: [0.0; 3],
        normal: [1.0, 0.0, 0.0],
        first: [0.0, 1.0, 0.4],
    };
    let common = simpson(
        |theta| {
            let y = 0.6 * theta.sin();
            4.0 * (1.0 - y * y).sqrt() * (0.6 * theta.cos()).powi(2)
        },
        (-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2),
        2_000,
    );
    let round = |r: f64| core::f64::consts::PI * r * r * 4.0;
    every_op_builds(
        "across the seams",
        (
            &cylinder(1.0, [-2.0, 2.0], UPRIGHT, t),
            &cylinder(0.6, [-2.0, 2.0], across, t),
        ),
        [round(1.0), round(0.6), common],
        1e-9,
        t,
    );
}

/// **A wall that passes a millimetre clear of a barrel's bulge meets it
/// nowhere, and one three ε into it refuses.** The rod runs along `y`
/// beside the wall `x = 1.25 − 0.25·z²`, whose bulge stands farthest out at
/// `z = 0`. Clear of it, the two have no common part and their union keeps
/// both volumes. Three ε in, the walls are near tangent where they cross,
/// in band, and no operation answers.
#[test]
fn a_rod_clear_of_a_barrels_bulge_meets_nothing_and_one_in_band_of_it_refuses() {
    let t = Tol::witness();
    let beside = |x: f64| {
        let pose = Pose {
            origin: [x, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            first: [1.0, 0.0, 0.0],
        };
        cylinder(0.3, [-2.0, 2.0], pose, t)
    };
    let barrel = upright_barrel(t);
    let clear = beside(1.551);
    let rod = core::f64::consts::PI * 0.09 * 4.0;
    for (what, x, y) in [
        ("barrel first", &barrel, &clear),
        ("rod first", &clear, &barrel),
    ] {
        let common = topo::intersect(x, y, t).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        assert!(common.body().is_none(), "{what}: nothing is shared");
        let both = topo::union(x, y, t).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let body = &both.body().expect("two bodies").body;
        let read = topo::mass_properties(body, t, topo::test_support::pinned_resolution(t))
            .expect("measures")
            .enclosure;
        topo::test_support::assert_volume_near(
            what,
            read.volume,
            read.volume_pad,
            BARREL + rod,
            1e-9,
        );
    }
    let grazing = beside(1.55 - 3.0 * t.eps());
    for (what, x, y) in [
        ("barrel first", &barrel, &grazing),
        ("rod first", &grazing, &barrel),
    ] {
        for (op, run) in [
            ("union", topo::union as Op),
            ("intersect", topo::intersect),
            ("subtract", topo::subtract),
        ] {
            match run(x, y, t) {
                Err(BooleanError::CurvedPierceEscalated { .. }) => {}
                Err(e) => panic!("{what}, {op}: refuses for another reason: {e:?}"),
                Ok(_) => panic!("{what}, {op}: answers in band of a tangency"),
            }
        }
    }
}
