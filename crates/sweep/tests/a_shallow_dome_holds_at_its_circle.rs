//! **A dome meeting its wall at a shallow angle holds along their
//! circle.** The nearly domed vessel (`shell_operands::nearly_domed_vessel`)
//! is a cylinder under a sphere a `gap` wider, the two meeting along a
//! full-turn circle at an angle of about `√(2·gap/r)`: micro-radians at
//! the gaps below. Its sphere face is seamed, its outer loop closing in
//! the chart (`injective::Boundary::closes`), so the face's latitude is
//! read off its loop's hull though its chart has poles; a sphere cell
//! wholly below the circle reads none of the face, and the cylinder's
//! carrier signs the sphere across the circle at any cell size.
//!
//! - the vessel and its hollow (the shell's cavity at `t = 0.05`) are
//!   embedded, every face against every face, at the three gaps of
//!   `shell_curved_mouth::a_dome_short_of_tangent_shells_at_its_upper_root`,
//!   as built, turned about a generic axis, a hundred units out,
//!   mirrored across a generic plane, and off the dyadic grid, at `f64`;
//! - at `Interval` the vessel is, in the same poses and gaps, and its
//!   hollow is not built (the shell refuses an inward offset), pinned.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Tol, Vec2};
use profile::{Profile, SketchPlane};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

fn tol() -> Tol {
    Tol::witness()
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

/// **The nearly domed vessel**: a cylinder of radius `r` and height `h`
/// under a sphere of radius `r + gap` through its top rim.
#[derive(Clone, Copy, Debug)]
struct Vessel {
    r: f64,
    h: f64,
    gap: f64,
}

impl Vessel {
    /// The same shape with no coordinate on the dyadic grid.
    fn off_the_grid(self) -> Self {
        Self {
            r: self.r * 1.1,
            h: self.h * 1.1,
            ..self
        }
    }

    fn operand<T: Scalar>(self) -> topo::AtRestBody<T> {
        let rho = self.r + self.gap;
        let polar = (self.r / rho).asin();
        let rise = rho * (1.0 - polar.cos());
        let lp = profile::test_support::bulge_loop(
            [
                ((0.0, 0.0), 0.0),
                ((self.r, 0.0), 0.0),
                ((self.r, self.h), (polar / 4.0).tan()),
                ((0.0, self.h + rise), 0.0),
            ]
            .iter()
            .map(|&((x, y), b)| (Point2::new(x, y).map(T::from_f64), T::from_f64(b)))
            .collect(),
        );
        let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
            .validate(tol())
            .unwrap();
        let axis = RevolveAxis {
            origin: Point2::new(0.0, 0.0).map(T::from_f64),
            dir: Vec2::new(0.0, 1.0).map(T::from_f64),
        };
        sweep::test_support::taken::<T>(
            revolve(&profile, axis, Revolution::Full, tol())
                .unwrap()
                .body,
            tol(),
        )
        .expect("the vessel is a finished body")
    }

    fn hollowed<T: Scalar>(self) -> Result<topo::AtRestBody<T>, topo::ShellError<T>> {
        topo::shell(
            &self.operand::<T>(),
            T::from_f64(0.05),
            tol(),
            geom_core::WorkAllowance::ONE,
        )
        .map(|s| s.body)
    }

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

/// The verdict door over every face of `body`, at the cavity gate's
/// budgets.
fn embedding<T: Scalar>(body: &topo::AtRestBody<T>) -> (Embedding, topo::clearance::CellReceipt) {
    let faces = body.faces().map(|(k, _)| k).collect();
    let report = topo::clearance::embedded(
        &body.geometric(),
        faces,
        Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    (report.verdict, report.receipt)
}

/// The gaps of `shell_curved_mouth`'s short dome: angles of about 2e-6,
/// 5e-5 and 3e-4 at `r = 0.5`.
fn gaps() -> [f64; 3] {
    let eps = tol().eps();
    [1e-3 * eps, 0.5 * eps, 20.0 * eps]
}

/// `v` in `pose`, built off the grid in that pose.
fn shape(v: Vessel, pose: &str) -> Vessel {
    if pose == "off the dyadic grid" {
        v.off_the_grid()
    } else {
        v
    }
}

fn assert_embedded<T: Scalar>(
    scalar: &str,
    gap: f64,
    pose: &str,
    what: &str,
    body: &topo::AtRestBody<T>,
) {
    let (verdict, receipt) = embedding(body);
    assert_eq!(
        verdict,
        Embedding::Embedded,
        "{scalar} gap {gap:e} {pose}: {what} is embedded ({receipt:?})"
    );
    assert!(
        receipt.discharged <= DISCHARGED,
        "{scalar} gap {gap:e} {pose}: {what} is decided in at most {DISCHARGED} cells, \
         not split toward the circle ({receipt:?})"
    );
}

/// **The cells a pose of the vessel or its hollow is decided in, at
/// most**: about 52 and 520 here, where cells below the circle read on
/// the sphere split toward it, to 18,429 at the shallowest gap.
const DISCHARGED: usize = 2_000;

/// **At `f64`, the vessel and its hollow are embedded at each gap, in
/// the five poses.** Red if a sphere cell wholly below the circle is
/// read on the face (the walk splits to the depth floor at the circle,
/// `Uncertified Departure`), or if the cylinder's carrier does not sign
/// the sphere across it.
///
/// At ε 1e-6 that is the row's claim and not what main builds: since PR
/// 9445's share-nothing bracket, the hollow at gap 1e-9, as built, a valid
/// body, refuses `BandGap` between its dome and its inner wall, 0.05 apart, on
/// a bracket that stalls with its lower end in the band. The row is pinned to
/// that known loss: to the refusal, the two faces and the lower end, which is
/// the height between their two circles. The upper end is not pinned: it is
/// read at stations that follow where a face's window starts. Since
/// ONEROUND's PR 9588 the hollow stops instead at a refused cell
/// of its enclosure read, and the pin names that stop.
#[test]
fn a_shallow_dome_holds_along_its_circle_at_f64() {
    // A known loss, pinned red at 1e-6
    // (`work/embedwalk/a-shallow-domes-hollow-refuses-bandgap-on-a-stalled-bracket-at-1e-6-since-the-share-nothing-bracket.md`).
    // Since ONEROUND's PR 9588 the hollow refuses a cell there, where the
    // BandGap was
    // (`work/oneround/three-sweep-rows-refuse-a-body-past-a-shared-corner-since-pr-9588.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &[1e-6],
        "the shallow dome's hollow at gap 1e-9",
        &[
            "f64 gap 1e-9 as built: its hollow is embedded (CellReceipt {",
            "refused: 1",
        ],
        a_shallow_dome_holds_along_its_circle_at_f64_row,
    );
}

/// The row [`a_shallow_dome_holds_along_its_circle_at_f64`] runs, under its pin.
fn a_shallow_dome_holds_along_its_circle_at_f64_row() {
    for gap in gaps() {
        let built = Vessel {
            r: 0.5,
            h: 0.6,
            gap,
        };
        for pose in POSES {
            let v = shape(built, pose);
            assert_embedded(
                "f64",
                gap,
                pose,
                "the vessel",
                &in_pose(v.operand::<f64>(), pose),
            );
            assert_embedded(
                "f64",
                gap,
                pose,
                "its hollow",
                &in_pose(v.hollow::<f64>(), pose),
            );
        }
    }
}

/// **At `Interval`, the vessel is embedded at each gap, in the five
/// poses.** Its hollow is not built: the shell's inward offset of a face
/// reads an undecided enclosure
/// (`topo::OffsetAxialRead::Pole`, the class of
/// `work/shell/a-turned-lunes-shell-refuses-at-interval-on-its-offsets-axial-pole.md`),
/// pinned as built and off the grid, so the row is completed the day it
/// builds.
#[test]
fn a_shallow_dome_holds_along_its_circle_at_interval() {
    for gap in gaps() {
        let built = Vessel {
            r: 0.5,
            h: 0.6,
            gap,
        };
        for pose in POSES {
            let v = shape(built, pose);
            assert_embedded(
                "Interval",
                gap,
                pose,
                "the vessel",
                &in_pose(v.operand::<Interval>(), pose),
            );
        }
        for v in [built, built.off_the_grid()] {
            let got = v.hollowed::<Interval>().map(|_| ());
            assert!(
                matches!(
                    &got,
                    Err(topo::ShellError::Face { error, .. })
                        if format!("{error:?}").contains(topo::OffsetAxialRead::Pole.key())
                ),
                "{v:?} at Interval: the shell's inward offset refuses, so no hollow is read; \
                 it now answers {got:?}, so complete this row with the hollow at Interval"
            );
        }
    }
}
