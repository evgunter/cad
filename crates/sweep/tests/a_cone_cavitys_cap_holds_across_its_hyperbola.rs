//! **A cone cavity's cap and wall hold across their hyperbola.** A wedge
//! of a cone frustum, hollowed, has a cavity whose meridian caps lie off
//! the cone's axis: each meets the cavity's cone in a hyperbola, stored as
//! a rational quadratic, whose image on the cone and on the cap is a
//! projected row with no form past its span. At each end of the hyperbola
//! the cone's other edge is a rim, which lies in the vertex's own column,
//! so the cone's corner reads its curve up to the vertex and stops at that
//! column (`injective`'s fold-back), and the cap's corner reads its own.
//!
//! - the cap and the cavity's cone, asked alone, hold for the sf2b wedge
//!   and the three-quarter frustum, as built, turned about a generic axis,
//!   a hundred units out and mirrored across a generic plane, and built
//!   off the dyadic grid, at `f64`; at `Interval` the cavity is not built
//!   (the shell refuses), pinned;
//! - a cavity whose cap cuts a long hyperbola builds;
//! - the whole hollow holds, an outer plane face and the cavity's cone,
//!   which share no cell, among its pairs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Tol, Vec2};
use profile::{Profile, SketchPlane};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};
use topo::{Body, FaceKey};

/// The default whole-query budget the document door runs at.
const BUDGET: usize = 65_536;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The scalars a row builds its body at.
trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
> Scalar for T
{
}

/// **A hollowed wedge of a cone frustum**: the meridian from the axis
/// out to `r0` on the floor, up to `r1` at height `h` and back to the
/// axis, revolved `turn` about the `y` axis, shelled `t`.
#[derive(Clone, Copy, Debug)]
struct Cavity {
    r0: f64,
    r1: f64,
    h: f64,
    turn: f64,
    t: f64,
}

/// `sf2b_r2_probes`' conical wedge, a quarter turn.
const WEDGE: Cavity = Cavity {
    r0: 4.0 / 64.0,
    r1: 2.0 / 64.0,
    h: 8.0 / 64.0,
    turn: core::f64::consts::FRAC_PI_2,
    t: 1.0 / 128.0,
};

/// `shell7_seam_corner`'s three-quarter-turn frustum.
const FRUSTUM: Cavity = Cavity {
    r0: 1.0,
    r1: 0.5,
    h: 2.0,
    turn: 3.0 * core::f64::consts::FRAC_PI_2,
    t: 0.05,
};

impl Cavity {
    /// The same shape with no coordinate on the dyadic grid.
    fn off_the_grid(self) -> Self {
        Self {
            r0: self.r0 * 1.1,
            r1: self.r1 * 1.1,
            h: self.h * 1.1,
            turn: self.turn * 1.03,
            t: self.t * 1.1,
        }
    }

    /// The hollow at rest, or the shell's refusal.
    fn hollowed<T: Scalar>(self) -> Result<topo::AtRestBody<T>, topo::ShellError<T>> {
        let lp = profile::test_support::bulge_loop(
            [(0.0, 0.0), (self.r0, 0.0), (self.r1, self.h), (0.0, self.h)]
                .iter()
                .map(|&(x, y)| (Point2::new(x, y).map(T::from_f64), T::zero()))
                .collect(),
        );
        let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
            .validate(tol())
            .unwrap();
        let axis = RevolveAxis {
            origin: Point2::new(0.0, 0.0).map(T::from_f64),
            dir: Vec2::new(0.0, 1.0).map(T::from_f64),
        };
        let operand = sweep::test_support::taken::<T>(
            revolve(
                &profile,
                axis,
                Revolution::Partial(T::from_f64(self.turn)),
                tol(),
            )
            .unwrap()
            .body,
            tol(),
        )
        .expect("the operand is a finished body");
        topo::shell(
            &operand,
            T::from_f64(self.t),
            tol(),
            geom_core::WorkAllowance::ONE,
        )
        .map(|s| s.body)
    }

    /// The hollow at rest.
    fn hollow<T: Scalar>(self) -> topo::AtRestBody<T> {
        self.hollowed().unwrap_or_else(|e| {
            panic!(
                "{self:?} hollows: {}",
                e.render(geom_brep::recourse::Reading::Build)
            )
        })
    }
}

/// `body` in a named pose, by the finished body's own move doors.
fn in_pose<T: Scalar>(body: topo::AtRestBody<T>, pose: &str) -> topo::AtRestBody<T> {
    use geom_core::Affine3;
    use topo::FinishedBody;
    let axis = geom_core::Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let rigid = |m: Affine3<f64>| geom_core::test_support::rigid(&m.map(T::from_f64), tol());
    match pose {
        "as built" | "off the dyadic grid" => body,
        "turned about a generic axis" => body
            .moved(
                &rigid(Affine3::rotation_about_axis(Point3::origin(), axis, 0.7)),
                tol(),
            )
            .expect("a turn keeps it finished"),
        "a hundred units out" => body
            .moved(
                &rigid(Affine3::translation(geom_core::Vec3::new(60.0, -80.0, 0.0))),
                tol(),
            )
            .expect("a placement keeps it finished"),
        "mirrored across a generic plane" => {
            let across = topo::Reflection::across(
                Point3::new(0.1, -0.2, 0.3).map(T::from_f64),
                axis.map(T::from_f64),
                tol(),
            )
            .unwrap();
            body.mirrored(&across, tol())
                .expect("a mirror keeps it finished")
        }
        _ => unreachable!("{pose}"),
    }
}

/// The program's five poses.
const POSES: [&str; 5] = [
    "as built",
    "turned about a generic axis",
    "a hundred units out",
    "mirrored across a generic plane",
    "off the dyadic grid",
];

/// `c`'s hollow at `T` in `pose`.
fn posed<T: Scalar>(c: Cavity, pose: &str) -> topo::AtRestBody<T> {
    let c = if pose == "off the dyadic grid" {
        c.off_the_grid()
    } else {
        c
    };
    in_pose(c.hollow::<T>(), pose)
}

/// The face pairs of `body` across a spline edge: each hyperbola's cap
/// and cone.
fn across_hyperbolas<T: Scalar>(body: &Body<T>) -> Vec<(FaceKey, FaceKey)> {
    let face = |he| {
        body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
            .unwrap()
            .face
    };
    body.edges()
        .filter(|(_, e)| {
            body.get_curve_geom(e.curve)
                .and_then(|c| c.certified())
                .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Nurbs(_)))
        })
        .map(|(_, e)| (face(e.he_plus), face(e.he_minus)))
        .collect()
}

/// The verdict door over `faces` of `body`.
fn embedding<T: Scalar>(body: &topo::AtRestBody<T>, faces: Vec<FaceKey>) -> Embedding {
    topo::clearance::embedded(
        &body.geometric(),
        faces,
        band(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: BUDGET,
        },
    )
    .verdict
}

/// **The volume of a three-quarter frustum's hollow**: the frustum less
/// its cavity, whose section at a height is a disc less the quadrant that
/// the two caps, each moved in by `t`, take from it. Each section's area is
/// in closed form, and Simpson's rule sums them.
fn hollow_volume(Cavity { r0, r1, h, t, .. }: Cavity) -> f64 {
    let pi = core::f64::consts::PI;
    let slope = (r0 - r1) / h;
    let section = |y: f64| {
        let r = r0 - slope * y - t * slope.hypot(1.0);
        let strip = 0.5 * (t * (r * r - t * t).sqrt() + r * r * (t / r).asin());
        0.75 * pi * r * r - 2.0 * strip - t * t
    };
    let steps = 2000;
    let step = (h - 2.0 * t) / f64::from(steps);
    let cavity: f64 = (0..=steps)
        .map(|k| {
            let weight = match k {
                0 => 1.0,
                k if k == steps => 1.0,
                k if k % 2 == 1 => 4.0,
                _ => 2.0,
            };
            weight * section(t + step * f64::from(k))
        })
        .sum::<f64>()
        * step
        / 3.0;
    0.25 * pi * h * (r0 * r0 + r0 * r1 + r1 * r1) - cavity
}

/// **A frustum much wider at its base than at its top hollows**, at its
/// volume: its cavity's caps cut the cone in long hyperbolas, each an edge
/// whose curve has no knot inside it, which a finished body asks of every
/// edge. Red where a long hyperbola is built of more than one span: the
/// finish then refuses the hollow as a kernel defect.
///
/// At `f64` alone: at `Interval` the cavity is not built ([`caps_hold`]).
#[test]
fn a_frustum_much_wider_at_its_base_hollows() {
    for (r1, t) in [(0.15, 0.02), (0.02, 0.004)] {
        let c = Cavity { r1, t, ..FRUSTUM };
        let what = format!("top radius {r1}, {t} thick");
        let body = c.hollow::<f64>();
        let inside: Vec<usize> = body
            .edges()
            .filter_map(
                |(_, e)| match body.get_curve_geom(e.curve)?.certified()?.carrier() {
                    geom::Curve3::Nurbs(n) => Some(n.knot_values().breakpoints().count() - 2),
                    _ => None,
                },
            )
            .collect();
        assert_eq!(inside, [0, 0], "{what}: two hyperbolas, no knot inside");
        let read = topo::test_support::pinned_volume(&what, &body, tol());
        let stated = topo::test_support::pinned_len(tol()) * read.surface_area;
        assert!(read.volume_pad <= stated, "{what}: ± {:e}", read.volume_pad);
        let want = hollow_volume(c);
        topo::test_support::assert_volume_near(&what, read.volume, read.volume_pad, want, 1e-9);
    }
}

/// The cap and cone across each hyperbola of `c`'s cavity, asked alone,
/// hold at `f64` in every pose. At `Interval` the cavity is not built:
/// the shell's inward offset of a face reads an undecided enclosure
/// (`work/shell/a-cone-wedge-does-not-hollow-at-interval.md`), pinned
/// here as built and off the grid, so the row is completed the day it
/// builds.
fn caps_hold(what: &str, c: Cavity) {
    for pose in POSES {
        let body = posed::<f64>(c, pose);
        let pairs = across_hyperbolas(&body);
        assert_eq!(pairs.len(), 2, "{what} {pose}: two hyperbolic arcs");
        for (cap, cone) in pairs {
            let verdict = embedding(&body, vec![cap, cone]);
            println!("[verdict-read] {what} {pose}, {cap:?} × {cone:?}: {verdict:?}");
            assert_eq!(
                verdict,
                Embedding::Embedded,
                "{what} {pose}: the cap {cap:?} and the cone {cone:?} across their hyperbola"
            );
        }
    }
    for shape in [c, c.off_the_grid()] {
        let built = shape.hollowed::<Interval>().map(|_| ());
        assert!(
            matches!(built, Err(topo::ShellError::Face { .. })),
            "{what} {shape:?} at Interval: the shell's inward offset refuses, so no Interval row \
             is read; it now answers {built:?}, so complete this row at Interval"
        );
    }
}

/// **The sf2b wedge's cavity: each cap and the cone hold across their
/// hyperbola**, asked alone, in the five poses. Red if the cone's corner
/// at either end of the hyperbola refuses for the row's having no form
/// past the vertex, or reads it past the vertex.
#[test]
fn the_wedges_cavity_cap_and_cone_hold_across_their_hyperbola() {
    caps_hold("the wedge", WEDGE);
}

/// **The three-quarter frustum's cavity: each cap and the cone hold
/// across their hyperbola**, as the wedge's.
#[test]
fn the_three_quarter_frustums_cavity_cap_and_cone_hold_across_their_hyperbola() {
    caps_hold("the frustum", FRUSTUM);
}

/// **The whole hollow holds**, as built: an outer plane face and the
/// cavity's cone share no cell, and the walk drops every cell of the
/// cone off the region its spline hyperbolas bound. Red where the cone
/// has no region: the pair then spends the pair budget.
#[test]
fn the_hollows_hold_whole() {
    for (what, c) in [("the wedge", WEDGE), ("the frustum", FRUSTUM)] {
        let body = c.hollow::<f64>();
        let verdict = embedding(&body, body.faces().map(|(k, _)| k).collect());
        println!("[verdict-read] {what} whole: {verdict:?}");
        assert!(
            matches!(verdict, Embedding::Embedded),
            "{what}: {verdict:?}"
        );
    }
}

/// Review probe (claim 5): hollows over base-to-top ratios and walls, each
/// with its hyperbolas' weights, its mesh's size and what each cost.
#[test]
fn review_f36_draws() {
    let mut rng = 0x9E37_79B9_u64;
    let mut unit = || {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (rng >> 33) as f64 / (1u64 << 31) as f64
    };
    let mut cases: Vec<Cavity> = Vec::new();
    for ratio in [2.0, 5.0, 10.0, 30.0, 100.0, 300.0, 1000.0] {
        for share in [0.02, 0.2, 0.4] {
            let r1 = 1.0 / ratio;
            cases.push(Cavity { r0: 1.0, r1, h: 2.0, turn: FRUSTUM.turn, t: r1 * share });
        }
    }
    for _ in 0..24 {
        let ratio = 2.0 * 500.0_f64.powf(unit());
        let (r1, h) = (1.0 / ratio, 0.3 + 4.0 * unit());
        let turn = 0.6 + 5.0 * unit();
        cases.push(Cavity { r0: 1.0, r1, h, turn, t: r1 * (0.02 + 0.6 * unit()) });
    }
    let shard = |k: usize| std::env::var("SHARD").map_or(true, |s| {
        let (i, n) = s.split_once('/').unwrap();
        k % n.parse::<usize>().unwrap() == i.parse::<usize>().unwrap()
    });
    for (k, c) in cases.into_iter().enumerate().filter(|(k, _)| shard(*k)) {
        let at = std::time::Instant::now();
        let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| c.hollowed::<f64>()));
        let took = at.elapsed().as_secs_f64();
        let head = format!("[f36] {k:02} ratio {:.0} t {:.2e} h {:.2} turn {:.2} {took:.2}s", 1.0 / c.r1, c.t, c.h, c.turn);
        match built {
            Err(_) => println!("{head}: PANIC"),
            Ok(Err(e)) => println!("{head}: refused {}", e.render(geom_brep::recourse::Reading::Build).to_string().chars().take(150).collect::<String>()),
            Ok(Ok(body)) => {
                let w: Vec<f64> = body.edges().filter_map(|(_, e)| match body.get_curve_geom(e.curve)?.certified()?.carrier() {
                    geom::Curve3::Nurbs(n) => Some(n.weights().iter().copied().fold(0.0, f64::max)),
                    _ => None,
                }).collect();
                let mut out = format!("{head}: weights {w:.2?}");
                for delta in [1e-2, 1e-3] {
                    let at = std::time::Instant::now();
                    let m = mesh::tessellate(&body, delta, tol());
                    out += &match m {
                        Ok(m) => format!("; mesh {delta:.0e} {} tris {:.2}s", m.patches.iter().map(|p| p.triangles.len()).sum::<usize>(), at.elapsed().as_secs_f64()),
                        Err(e) => format!("; mesh {delta:.0e} REFUSED {:.160}", format!("{e:?}")),
                    };
                }
                println!("{out}");
            }
        }
    }
}
