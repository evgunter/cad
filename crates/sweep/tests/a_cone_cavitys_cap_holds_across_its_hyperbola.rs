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
    asked(body, faces).verdict
}

/// [`embedding`], with what the walk counted.
fn asked<T: Scalar>(
    body: &topo::AtRestBody<T>,
    faces: Vec<FaceKey>,
) -> topo::clearance::EmbeddingReport {
    topo::clearance::embedded(
        &body.geometric(),
        faces,
        band(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: BUDGET,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    )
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
/// whose curve is smooth inside it by its knots, every one of them simple,
/// which a finished body asks of every edge. Red where a long hyperbola's
/// spans meet at a double knot: the finish then refuses the hollow as a
/// kernel defect. Red at the last five where a long hyperbola is one span:
/// the shell sizes each piece of an arc by the whole arc's speed, which on
/// one span outruns its split budget, and refuses `OffsetsCross`.
///
/// At `f64` alone: at `Interval` the cavity is not built ([`caps_hold`]).
#[test]
fn a_frustum_much_wider_at_its_base_hollows() {
    for (r1, h, t) in [
        (0.15, 2.0, 0.02),
        (0.02, 2.0, 0.004),
        (1.0 / 300.0, 2.0, 0.02 / 300.0),
        (1.0 / 300.0, 2.0, 0.2 / 300.0),
        (1.0 / 300.0, 2.0, 0.4 / 300.0),
        (1.0 / 172.0, 2.9, 0.1 / 172.0),
        (1.0 / 542.0, 2.0, 0.1 / 542.0),
    ] {
        let c = Cavity {
            r1,
            h,
            t,
            ..FRUSTUM
        };
        let what = format!("top radius {r1}, {h} high, {t} thick");
        let body = c.hollow::<f64>();
        let most: Vec<usize> = body
            .edges()
            .filter_map(
                |(_, e)| match body.get_curve_geom(e.curve)?.certified()?.carrier() {
                    geom::Curve3::Nurbs(n) => {
                        let runs: Vec<usize> = n.knot_values().runs().map(|r| r.1).collect();
                        runs[1..runs.len() - 1].iter().max().copied().or(Some(0))
                    }
                    _ => None,
                },
            )
            .collect();
        assert!(
            most.len() == 2 && most.iter().all(|&m| m <= 1),
            "{what}: two hyperbolas, each knot inside simple: {most:?}"
        );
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

/// **A cap and the cone hold across a long hyperbola in a few hundred
/// splits**: of a frustum a seventh as wide at its top as at its base, whose
/// cap cuts the cone's wall nearly along a ruling. Over the cone's azimuth the
/// hyperbola runs the length of many cells, and a pair read over that axis alone
/// certifies only once its cells are as narrow as the curve is steep: this one
/// then takes more than twenty thousand. Red if the curve is read over one chart
/// axis alone (`topo`'s `injective::across_the_columns`).
#[test]
fn a_cap_and_the_cone_hold_across_a_long_hyperbola_in_a_few_hundred_splits() {
    let c = Cavity {
        r1: 0.15,
        t: 0.02,
        ..FRUSTUM
    };
    let body = c.hollow::<f64>();
    let pairs = across_hyperbolas(&body);
    assert_eq!(pairs.len(), 2, "two hyperbolic arcs");
    for (cap, cone) in pairs {
        let report = asked(&body, vec![cap, cone]);
        println!("[verdict-read] {cap:?} × {cone:?}: {report:?}");
        assert_eq!(report.verdict, Embedding::Embedded, "{cap:?} × {cone:?}");
        assert!(report.receipt.splits < 1000, "{:?}", report.receipt);
    }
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
