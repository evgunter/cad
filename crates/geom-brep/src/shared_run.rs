//! **How far two faces both run off a shared locus**
//! (`crates/topo/README.md`, tier 3′): the arm a face–face touch's
//! second order is levered at.
//!
//! Two faces tangent along a line, or round a coaxial circle, part where
//! they run beside each other off the locus. On each side of it, the
//! lesser of the two faces' runs across it, in the plane they share
//! there, is how far both run that way, and the arm is the greater of the
//! two sides ([`shared_run`]).
//!
//! The run is read from above, off each face's cover. A longer arm reads
//! a sagitta definite sooner, so from above is the permissive side for
//! the second order, and no wider extent stands in for the run. A locus,
//! or a meridian, the reading does not measure is [`SharedRun::Unread`].
//!
//! The run is a margin like any other ([`SagittaArm`]): Zero, read about
//! the covers' stated allowance, is two faces that meet only on the
//! locus, with no second order to read; a run in the sliver band is
//! [`SharedRun::InBand`]; a definite run levers the sagitta.

use geom::Line;
use geom::cover::{Around, Core, Cover};
use geom_core::k_stats::decide_reported;
use geom_core::{Band, Decide, Indeterminate, Lever, Margin, Sign, Vec3};

/// The predicate the run is decided on.
pub const SHARED_RUN: &str = "contact_tangent_shared_run";

/// The predicate the meridian's direction at a coaxial circle is decided
/// on: axial, radial, or neither.
pub const MERIDIAN_TANGENT: &str = "contact_tangent_meridian";

/// **The arm a face–face touch's second order is levered at**, minted
/// only by [`shared_run`]: the faces run beside each other a definite
/// length off the locus, or they meet only on it. A zero-length arm is
/// not a value of this type.
#[derive(Clone, Copy, Debug)]
pub struct SagittaArm<T: geom_core::Real>(Beside<T>);

#[derive(Clone, Copy, Debug)]
enum Beside<T: geom_core::Real> {
    /// The faces both run this far off the locus, definitely.
    Run(Lever<T>),
    /// The faces meet only on the locus: their run is Zero.
    LocusOnly,
}

impl<T: geom_core::Real> SagittaArm<T> {
    /// The run the second order is levered at; `None` where the faces
    /// meet only on the locus, so there is no second order to read.
    #[must_use]
    pub fn beside(self) -> Option<Lever<T>> {
        match self.0 {
            Beside::Run(run) => Some(run),
            Beside::LocusOnly => None,
        }
    }
}

/// **What [`shared_run`] read.**
#[derive(Clone, Copy, Debug)]
pub enum SharedRun<T: geom_core::Real> {
    /// The run, decided.
    Arm(SagittaArm<T>),
    /// The run, or the meridian's direction it is read along, is in the
    /// band.
    InBand(Indeterminate),
    /// The run cannot be read across the locus.
    Unread(&'static str),
}

/// **The locus a shared run is read off**, with the two faces' common
/// normal there.
#[derive(Clone, Copy, Debug)]
pub enum RunLocus<T: geom_core::Real> {
    /// A tangent line, and the common normal along it.
    Line {
        /// The line.
        line: Line<T>,
        /// The common normal (need not be unit).
        normal: Vec3<T>,
    },
    /// A coaxial circle, its core, and the common normal at `at`, a point
    /// of it.
    Circle {
        /// The circle's axis and radius.
        core: Core<T>,
        /// A point of the circle.
        at: geom_core::Point3<T>,
        /// The common normal there (need not be unit).
        normal: Vec3<T>,
        /// Each face's meridian window from the circle, where its chart
        /// reads one ([`MeridianWindow`]), in the covers' order.
        meridians: [Option<MeridianWindow<T>>; 2],
    },
}

/// **How far a face of revolution runs along its meridian from a coaxial
/// circle it holds**: its chart's `v` window from the circle's `v`, times
/// the meridian's radius, read off the face's own window widened by its
/// cover's stated allowance. `runs` is the run toward `toward` (the
/// chart's `∂/∂v` at the circle) and away from it.
#[derive(Clone, Copy, Debug)]
pub struct MeridianWindow<T: geom_core::Real> {
    /// The meridian's direction of increasing `v` at the circle.
    pub toward: Vec3<T>,
    /// The run toward `toward`, and away from it.
    pub runs: (T, T),
}

/// **How far faces covered by `a` and `b` both run off `locus`**: on each
/// side of it, the lesser of the two faces' runs across it in the plane
/// they share there, and the greater of the two sides, decided as a
/// margin.
///
/// - Along a line, each face's run is its cover's support along `±t`,
///   `t = dir × n`, from the line: the normal row never enters.
/// - Round a coaxial circle, the meridian's direction is read first. Where
///   it is axial, each face's run is its support along `±axis` from the
///   circle's plane; where it is radial, its distance range from the axis
///   less, or above, the radius. An oblique meridian is not read
///   ([`SharedRun::Unread`]).
///
/// The run is decided Zero about `pad`, the covers' stated allowance
/// ([`Band::padded`]), so an exact meet on the locus does not refuse on
/// the covers' padding. `whole` levers the meridian's direction.
#[must_use]
pub fn shared_run<T: Decide>(
    (a, b): (&Cover<T>, &Cover<T>),
    locus: &RunLocus<T>,
    whole: Lever<T>,
    pad: f64,
    band: Band,
) -> SharedRun<T> {
    let zero = T::zero();
    // The faces' runs either way along `dir` from `base`, the locus's
    // coordinate along it.
    let runs = |dir: Vec3<T>, base: T| {
        let run = |c: &Cover<T>| (c.support(dir) - base, c.support(-dir) + base);
        let ((a_up, a_down), (b_up, b_down)) = (run(a), run(b));
        a_up.min(b_up).max(a_down.min(b_down))
    };
    let run = match *locus {
        RunLocus::Line { line, normal } => {
            // A normal along the line leaves `t` no length, and the run
            // reads poison, which refuses in band.
            let t = line.dir.get().cross(normal).normalize();
            runs(t, t.dot(vec_of(line.origin)))
        }
        RunLocus::Circle {
            core,
            at,
            normal,
            meridians,
        } => {
            let axis = core.axis.dir.get().normalize();
            let offset = at - core.axis.origin;
            let radial = (offset - axis * offset.dot(axis)).normalize();
            // The meridian: in the tangent plane, across the circle.
            let meridian = normal.cross(axis.cross(radial)).normalize();
            // A run along `dir` and against it, turned to run along the
            // meridian and against it.
            let along_meridian = |dir: Vec3<T>, (with, against): (T, T)| {
                let sense = dir.dot(meridian);
                (
                    sense.select_le_zero(against, with),
                    sense.select_le_zero(with, against),
                )
            };
            // A face with no window is read by its cover's row, which
            // needs the meridian's direction decided axial or radial.
            let row = |c: &Cover<T>| -> Result<(T, T), SharedRun<T>> {
                let along = |x: T| {
                    decide_reported(MERIDIAN_TANGENT, Margin::levered(x, whole), band)
                        .map(|d| d.sign == Sign::Zero)
                        .map_err(SharedRun::InBand)
                };
                match (along(meridian.dot(radial))?, along(meridian.dot(axis))?) {
                    // Axial: the face runs along the axis from the
                    // circle's plane.
                    (true, false) => {
                        let base = axis.dot(vec_of(core.axis.origin));
                        Ok(along_meridian(
                            axis,
                            (c.support(axis) - base, c.support(-axis) + base),
                        ))
                    }
                    // Radial: it runs off the radius from the axis.
                    (false, true) => {
                        let r = core.radius.abs();
                        let (near, far) = c.range_about(&Around::Line(core.axis));
                        Ok(along_meridian(radial, (far - r, r - near)))
                    }
                    _ => Err(SharedRun::Unread(
                        "the meridian at the coaxial circle is neither axial nor radial, and a \
                         face reads no meridian window",
                    )),
                }
            };
            let face = |c: &Cover<T>, window: Option<MeridianWindow<T>>| match window {
                Some(w) => Ok(along_meridian(w.toward, w.runs)),
                None => row(c),
            };
            let (a, b) = match (face(a, meridians[0]), face(b, meridians[1])) {
                (Ok(a), Ok(b)) => (a, b),
                (Err(why), _) | (_, Err(why)) => return why,
            };
            a.0.min(b.0).max(a.1.min(b.1))
        }
    };
    let run = run.max(zero);
    let Ok(padded) = band.padded(pad) else {
        return SharedRun::Unread("the covers' stated allowance is no length");
    };
    match decide_reported(SHARED_RUN, Margin::of(run), padded) {
        Ok(decided) if decided.sign == Sign::Zero => SharedRun::Arm(SagittaArm(Beside::LocusOnly)),
        Ok(_) => SharedRun::Arm(SagittaArm(Beside::Run(crate::extent::shared_run_lever(
            run,
        )))),
        Err(diag) => SharedRun::InBand(diag),
    }
}

fn vec_of<T: geom_core::Real>(p: geom_core::Point3<T>) -> Vec3<T> {
    p - geom_core::Point3::origin()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{Point3, Tol, UnitVec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn slab(lo: [f64; 3], hi: [f64; 3]) -> Cover<f64> {
        Cover::points(vec![
            Point3::new(lo[0], lo[1], lo[2]),
            Point3::new(hi[0], hi[1], hi[2]),
        ])
        .unwrap()
        .convex()
    }

    fn line_run(a: &Cover<f64>, b: &Cover<f64>) -> SharedRun<f64> {
        let line = Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: UnitVec3::exact_z(),
        };
        shared_run(
            (a, b),
            &RunLocus::Line {
                line,
                normal: Vec3::new(1.0, 0.0, 0.0),
            },
            Lever::session_box(),
            0.0,
            band(),
        )
    }

    /// Two faces each running off the line on its own side meet only on
    /// it; two running off it on one side share the lesser run.
    #[test]
    fn the_run_is_the_lesser_on_a_side_and_the_greater_of_the_sides() {
        let up = slab([0.0, 0.0, -1.0], [0.0, 0.5, 1.0]);
        let down = slab([0.0, -0.5, -1.0], [0.0, 0.0, 1.0]);
        let short_up = slab([0.0, 0.0, -1.0], [0.0, 0.2, 1.0]);
        assert!(matches!(
            line_run(&up, &down),
            SharedRun::Arm(arm) if arm.beside().is_none()
        ));
        match line_run(&up, &short_up) {
            SharedRun::Arm(arm) => {
                let run = arm.beside().expect("a definite run");
                assert!((run.length() - 0.2).abs() < 1e-12, "{run:?}");
            }
            other => panic!("{other:?}"),
        }
        let sliver = slab([0.0, -1e-9, -1.0], [0.0, 0.0, 1.0]);
        let sliver_up = slab([0.0, -1.0, -1.0], [0.0, 5e-9, 1.0]);
        assert!(matches!(
            line_run(&sliver, &sliver_up),
            SharedRun::Arm(_) | SharedRun::InBand(_)
        ));
    }

    /// **An exact torus kiss reads Zero, not refusing on its covers'
    /// padding**: two tori `R = 2, r = 0.5` about `z`, one centred at
    /// `z = 0` and one at `z = 1`, kissing along the circle `ρ = 2` at
    /// `z = 0.5`, where the meridian is radial. The lower torus's inner top
    /// patch and the upper's outer bottom patch end on that circle on
    /// opposite sides, each chart window widened by the chord slack a
    /// face's torus window states (`topo::cover::chord_slack`). Read off their meridian
    /// windows about that allowance their run is Zero: they meet only on
    /// the circle. A patch's radial row reads its whole tube, so the
    /// windows, not the rows, are what reads the kiss.
    #[test]
    fn an_exact_torus_kiss_meets_only_on_its_circle_about_the_covers_allowance() {
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        use geom::cover::ParamWindow;
        let tol = Tol::witness();
        let band = band();
        let (big, small) = (2.0, 0.5);
        // A face's torus window widens by the chord slack, `π·a/r` radians
        // at the band's zero width `a`: `π·a` metres along the meridian.
        let allowance = PI * band.zero();
        let widen = allowance / small;
        let torus = |z: f64| geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, z),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(big, small, tol),
        };
        let patch = |z: f64, (v0, v1): (f64, f64)| {
            torus(z)
                .cover_over(
                    ParamWindow::new(0.0, TAU),
                    ParamWindow::new(v0 - widen, v1 + widen),
                )
                .unwrap()
        };
        let lower = patch(0.0, (FRAC_PI_2, PI));
        let upper = patch(1.0, (-FRAC_PI_2, 0.0));
        let locus = RunLocus::Circle {
            core: Core {
                axis: Line {
                    origin: Point3::new(0.0, 0.0, 0.5),
                    dir: UnitVec3::exact_z(),
                },
                radius: big,
            },
            at: Point3::new(big, 0.0, 0.5),
            normal: Vec3::new(0.0, 0.0, 1.0),
            // Each patch's meridian window from the circle: the lower
            // runs from `v = π/2` toward `π`, its `∂/∂v` there `−r·ρ̂`, and
            // the upper from `−π/2` toward `0`, its `∂/∂v` there `r·ρ̂`.
            meridians: [
                Some(MeridianWindow {
                    toward: Vec3::new(-small, 0.0, 0.0),
                    runs: (small * (FRAC_PI_2 + widen), small * widen),
                }),
                Some(MeridianWindow {
                    toward: Vec3::new(small, 0.0, 0.0),
                    runs: (small * (FRAC_PI_2 + widen), small * widen),
                }),
            ],
        };
        let read = |pad: f64| shared_run((&lower, &upper), &locus, Lever::session_box(), pad, band);
        assert!(
            matches!(read(allowance), SharedRun::Arm(arm) if arm.beside().is_none()),
            "about the allowance the kiss meets only on its circle: {:?}",
            read(allowance)
        );
        // Read by the patches' rows instead, the radial row reads each
        // patch's whole tube, and the run is the tube's radius.
        let RunLocus::Circle {
            core, at, normal, ..
        } = locus
        else {
            unreachable!("the kiss is read off a circle")
        };
        let rows = RunLocus::Circle {
            core,
            at,
            normal,
            meridians: [None, None],
        };
        assert!(
            matches!(
                shared_run((&lower, &upper), &rows, Lever::session_box(), allowance, band),
                SharedRun::Arm(arm) if arm.beside().is_some()
            ),
            "the rows read a run the patches do not share"
        );
    }
}
