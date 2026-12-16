//! **How far two faces both run off a shared locus**
//! (`crates/topo/README.md`, tier 3′): the arm a face–face touch's
//! second order is levered at.
//!
//! Two faces tangent along a line, or round a coaxial circle, part where
//! they run beside each other off the locus. On each side of it, the
//! lesser of the two faces' runs across it, in the plane they share
//! there, is how far both run that way, and the arm is the greater of the
//! two sides ([`shared_run()`]).
//!
//! A face's run is how far its own sheet runs from the locus before it
//! turns back ([`FaceRun`]): a plane's support along the direction across
//! the locus, or its distance range from a coaxial circle's axis; a
//! cylinder's axial support round a coaxial circle; and a curved sheet's
//! own chart window from the locus, padded by that window's chord slack.
//! It is read from above. A longer arm reads a sagitta definite sooner, so
//! from above is the permissive side for the second order, and no wider
//! extent stands in for the run: a face the reading does not measure is
//! [`SharedRun::Unread`].
//!
//! The run is a margin like any other ([`SagittaArm`]): Zero, read about
//! each face's own stated allowance, is two faces that meet only on the
//! locus, with no second order to read; a run in the sliver band is
//! [`SharedRun::InBand`]; a definite run levers the sagitta.

use geom::Line;
use geom::cover::{Around, Core, Cover, ParamWindow};
use geom_core::k_stats::decide_reported;
use geom_core::{Band, Decide, Indeterminate, Lever, Margin, Point3, Real, Sign, Vec3};

/// The predicate the run is decided on, as its refusal names it.
pub const SHARED_RUN: &str = "contact_tangent_shared_run";

/// **The arm a face–face touch's second order is levered at**, minted
/// only by [`shared_run()`]: the faces run beside each other a definite
/// length off the locus, or they meet only on it. A zero-length arm is
/// not a value of this type.
#[derive(Clone, Copy, Debug)]
pub struct SagittaArm<T: Real>(Beside<T>);

#[derive(Clone, Copy, Debug)]
enum Beside<T: Real> {
    /// The faces both run this far off the locus, definitely.
    Run(Lever<T>),
    /// The faces meet only on the locus: their run is Zero.
    LocusOnly,
}

impl<T: Real> SagittaArm<T> {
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

/// **What [`shared_run()`] read.**
#[derive(Clone, Copy, Debug)]
pub enum SharedRun<T: Real> {
    /// The run, decided.
    Arm(SagittaArm<T>),
    /// The run is in the band: the two faces run beside each other a
    /// sliver off the locus.
    InBand(Indeterminate),
    /// The run cannot be read across the locus.
    Unread(&'static str),
}

/// **The direction across a locus** the two faces' runs are read along:
/// in the plane the faces share there, square to the locus.
#[derive(Clone, Copy, Debug)]
pub struct RunLocus<T: Real> {
    across: Vec3<T>,
}

impl<T: Real> RunLocus<T> {
    /// Across a tangent line, `dir × normal`, normalized. A normal along
    /// the line leaves it no length, and every run reads poison, which
    /// refuses in band.
    #[must_use]
    pub fn line(line: Line<T>, normal: Vec3<T>) -> Self {
        Self {
            across: line.dir.get().cross(normal).normalize(),
        }
    }

    /// Across a coaxial circle at `at`, a point of it: the meridian, the
    /// direction in the tangent plane square to the circle.
    #[must_use]
    pub fn circle(core: Core<T>, at: Point3<T>, normal: Vec3<T>) -> Self {
        let axis = core.axis.dir.get().normalize();
        let offset = at - core.axis.origin;
        let radial = (offset - axis * offset.dot(axis)).normalize();
        Self {
            across: normal.cross(axis.cross(radial)).normalize(),
        }
    }
}

/// **How far one face runs off a locus**, toward `toward` and away from
/// it, from above, and the allowance its reading states (`pad`). Minted
/// only by its readings, each of which states its own pad.
#[derive(Clone, Copy, Debug)]
pub struct FaceRun<T: Real> {
    toward: Vec3<T>,
    runs: (T, T),
    pad: T,
}

impl<T: Decide> FaceRun<T> {
    /// A face's support either way along `dir` from `base`, the locus's
    /// coordinate along it: a plane's run across a line it holds, or a
    /// cylinder's along the axis from a coaxial circle. Exact, so it states
    /// no allowance.
    #[must_use]
    pub fn of_support(cover: &Cover<T>, dir: Vec3<T>, base: T) -> Self {
        Self {
            toward: dir,
            runs: (cover.support(dir) - base, cover.support(-dir) + base),
            pad: T::zero(),
        }
    }

    /// A plane face's distance range from a coaxial circle's axis, out
    /// past the circle's radius (toward `radial`, the circle's outward
    /// direction at the point read) and in below it. Exact on a plane
    /// face, so it states no allowance.
    #[must_use]
    pub fn of_radial_row(cover: &Cover<T>, core: Core<T>, radial: Vec3<T>) -> Self {
        let r = core.radius.abs();
        let (near, far) = cover.range_about(&Around::Line(core.axis));
        Self {
            toward: radial,
            runs: (far - r, r - near),
            pad: T::zero(),
        }
    }

    /// **A curved face's chart window from the locus**: `window`, the
    /// face's own chart hull on a circle of `radius` (a cylinder's `u`, a
    /// torus's or sphere's `v`), widened here by its chord slack
    /// ([`chord_slack`]) at the band's zero width, with the locus at `at`
    /// on the hull's branch and `toward` the chart's direction of
    /// increasing parameter there. Each side's run is its arc, `radius·Δ`,
    /// up to the quarter turn past which the sheet turns back; a hull a
    /// whole turn wide or more runs that quarter turn either way. One rule
    /// for every windowed face: off a locus on a circle of the chart, the
    /// distance in the tangent plane, `radius·sin Δ`, peaks at the quarter
    /// turn, and past it the sheet comes back toward the locus, so its run
    /// beside the locus ends there (the arc, `radius·π/2`, bounds it from
    /// above). Where both sheets of a pair run past the quarter turn, the
    /// cap is not what decides the second order: two near-equal sheets read
    /// a tangent locus only where their offset is definite, and their
    /// sagitta at the quarter turn is already above that offset. The
    /// chord slack in metres, `radius` times the widening, is the
    /// allowance it states.
    ///
    /// # Errors
    ///
    /// [`SharedRun::Unread`] where the allowance exceeds what the radius
    /// bounds, or where whether the window is a whole turn is in band.
    pub fn of_window(
        toward: Vec3<T>,
        window: ParamWindow<T>,
        (at, radius): (T, T),
        periodic: bool,
        band: Band,
    ) -> Result<Self, SharedRun<T>> {
        // cover-reader: namesake — the token is geom_brep's own chord_slack, the window widening's one spelling, which topo's cover door of that name wraps; this reads no cover of topo's
        let slack = chord_slack(band.zero_width().at::<T>(), radius).ok_or(SharedRun::Unread(
            "a chart window's allowance exceeds what its radius bounds",
        ))?;
        let pad = radius * slack;
        let quarter = radius * T::pi() * T::from_f64(0.5);
        let span = window.hi - window.lo;
        let window = ParamWindow::new(window.lo - slack, window.hi + slack);
        if periodic {
            match decide_reported(
                "contact_tangent_window_turn",
                Margin::of(radius * (span - T::tau())),
                band,
            ) {
                Ok(d) if d.sign == Sign::Negative => {}
                Ok(_) => {
                    return Ok(Self {
                        toward,
                        runs: (quarter, quarter),
                        pad,
                    });
                }
                Err(_) => {
                    return Err(SharedRun::Unread(
                        "whether a chart window is a whole turn is in band",
                    ));
                }
            }
        }
        let (span, from_lo) = (window.hi - window.lo, at - window.lo);
        Ok(Self {
            toward,
            runs: (
                (radius * (span - from_lo)).min(quarter),
                (radius * from_lo).min(quarter),
            ),
            pad,
        })
    }
}

/// **The chord slack of an allowance on a circle**: `π·a/r` radians, the
/// widening a chart window takes at an allowance of `a` metres on a circle
/// of radius `r`; `radius` times it, `π·a`, is the slack in metres along
/// the circle. `None` where the allowance exceeds half the radius, which
/// no window bounds. Spelled through the totality policy, since a generic
/// scalar has no ordering: `√(r/2 − a)` is poison exactly when the
/// allowance exceeds the bound, and at a bracketed scalar as soon as it
/// might.
#[must_use]
pub fn chord_slack<T: Real>(allowance: T, radius: T) -> Option<T> {
    let exceeded = (radius * T::from_f64(0.5) - allowance).sqrt().is_poison();
    (!exceeded).then(|| T::from_f64(core::f64::consts::PI) * allowance / radius)
}

/// **How far faces `a` and `b` both run across `locus`**: on each side of
/// it, the lesser of the two faces' runs ([`FaceRun`]) less each face's
/// own allowance, and the greater of the two sides, decided as a margin.
/// The arm a definite run levers is the run read from above, before the
/// allowances come off.
#[must_use]
pub fn shared_run<T: Decide>(
    (a, b): (FaceRun<T>, FaceRun<T>),
    locus: &RunLocus<T>,
    band: Band,
) -> SharedRun<T> {
    let zero = T::zero();
    // A face's run along `across` and against it, with its allowance.
    let along = |f: FaceRun<T>| {
        let sense = f.toward.dot(locus.across);
        let (with, against) = f.runs;
        (
            sense.select_le_zero(against, with),
            sense.select_le_zero(with, against),
            f.pad,
        )
    };
    let ((a_up, a_down, a_pad), (b_up, b_down, b_pad)) = (along(a), along(b));
    let net = |x: T, pad: T| x - pad;
    let up = net(a_up, a_pad).min(net(b_up, b_pad));
    let down = net(a_down, a_pad).min(net(b_down, b_pad));
    let run = up.max(down).max(zero);
    let raw = a_up.min(b_up).max(a_down.min(b_down)).max(zero);
    match decide_reported("contact_tangent_shared_run", Margin::of(run), band) {
        Ok(decided) if decided.sign == Sign::Zero => SharedRun::Arm(SagittaArm(Beside::LocusOnly)),
        Ok(_) => SharedRun::Arm(SagittaArm(Beside::Run(crate::extent::shared_run_lever(
            raw,
        )))),
        Err(diag) => SharedRun::InBand(diag),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{Tol, UnitVec3};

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
        let across = RunLocus::line(line, Vec3::new(1.0, 0.0, 0.0));
        let t = across.across;
        shared_run(
            (
                FaceRun::of_support(a, t, 0.0),
                FaceRun::of_support(b, t, 0.0),
            ),
            &across,
            band(),
        )
    }

    /// Two faces each running off the line on its own side meet only on
    /// it; two running off it on one side share the lesser run; a sliver
    /// shared run is in band.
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
        let s = 0.6 * band().escalate();
        let sliver = slab([0.0, -s, -1.0], [0.0, 0.0, 1.0]);
        let sliver_up = slab([0.0, -1.0, -1.0], [0.0, 0.0, 1.0]);
        assert!(
            matches!(line_run(&sliver, &sliver_up), SharedRun::InBand(_)),
            "a run of 0.6·Kε off the line is in band: {:?}",
            line_run(&sliver, &sliver_up)
        );
    }

    /// **An exact torus kiss reads Zero, not refusing on its windows'
    /// padding**: two tori `R = 2, r = 0.5` about `z`, one centred at
    /// `z = 0` and one at `z = 1`, kissing along the circle `ρ = 2` at
    /// `z = 0.5`, where the meridian is radial. The lower torus's inner top
    /// patch, `v ∈ [π/2, π]`, and the upper's outer bottom patch,
    /// `v ∈ [−π/2, 0]`, end on that circle on opposite sides, each window
    /// widened by its chord slack ([`chord_slack`]) in its reading. Each reads its run less
    /// its own slack, and their run is Zero: they meet only on the circle.
    /// A patch's radial row reads its whole tube, so the same patches read
    /// by their rows share the tube's radius, 0.5.
    #[test]
    fn an_exact_torus_kiss_meets_only_on_its_circle_about_its_windows_allowance() {
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        let tol = Tol::witness();
        let band = band();
        let (big, small) = (2.0, 0.5);
        let widen = chord_slack(band.zero(), small).unwrap();
        let window = |(v0, v1): (f64, f64)| ParamWindow::new(v0 - widen, v1 + widen);
        let core = Core {
            axis: Line {
                origin: Point3::new(0.0, 0.0, 0.5),
                dir: UnitVec3::exact_z(),
            },
            radius: big,
        };
        let at = Point3::new(big, 0.0, 0.5);
        let locus = RunLocus::circle(core, at, Vec3::new(0.0, 0.0, 1.0));
        // The lower patch runs from `v = π/2` toward `π`, its `∂/∂v` there
        // `−r·ρ̂`; the upper from `−π/2` toward `0`, its `∂/∂v` there `r·ρ̂`.
        let lower = FaceRun::of_window(
            Vec3::new(-small, 0.0, 0.0),
            ParamWindow::new(FRAC_PI_2, PI),
            (FRAC_PI_2, small),
            true,
            band,
        )
        .unwrap();
        let upper = FaceRun::of_window(
            Vec3::new(small, 0.0, 0.0),
            ParamWindow::new(-FRAC_PI_2, 0.0),
            (-FRAC_PI_2, small),
            true,
            band,
        )
        .unwrap();
        let read = shared_run((lower, upper), &locus, band);
        assert!(
            matches!(read, SharedRun::Arm(arm) if arm.beside().is_none()),
            "about each window's slack the kiss meets only on its circle: {read:?}"
        );
        let torus = |z: f64| geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, z),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(big, small, tol),
        };
        let patch = |z: f64, vs: (f64, f64)| {
            torus(z)
                .cover_over(ParamWindow::new(0.0, TAU), window(vs))
                .unwrap()
        };
        let radial = Vec3::new(1.0, 0.0, 0.0);
        let rows = shared_run(
            (
                FaceRun::of_radial_row(&patch(0.0, (FRAC_PI_2, PI)), core, radial),
                FaceRun::of_radial_row(&patch(1.0, (-FRAC_PI_2, 0.0)), core, radial),
            ),
            &locus,
            band,
        );
        match rows {
            SharedRun::Arm(arm) => {
                let run = arm.beside().expect("the rows read a definite run");
                assert!(
                    (run.length() - small).abs() < 1e-9,
                    "the rows read the tube's radius: {run:?}"
                );
            }
            other => panic!("the rows read {other:?}"),
        }
    }
}
