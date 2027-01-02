//! **Certified quadrature** (C12.7): the divergence-theorem flux
//! `∮ p·n dA` and the area of the faces no closed-form arm covers, as
//! certified enclosures with a bounded remainder. Certified bounds or
//! typed refusal; never a silent Gaussian trust (D4). Every enclosure
//! is [`Interval`](geom_core::interval::Interval) arithmetic, and no
//! transcendental is ever *evaluated* on the certified path.
//!
//! # The lanes
//!
//! Six engines; each one's docs carry its rule and its honesty pads:
//!
//! - [`rotational`]: [`rotational_cut_face_rounds`], a face on a chart
//!   of revolution (the cylinder, the sphere, the torus, and the elliptic
//!   cylinder, a cylinder stretched) with a curved
//!   trim, by the Green form
//!   on its harmonic pcurves (on the transcendental-free trig enclosures,
//!   `props::trig`) and its projected ones (on the curved rims' Taylor
//!   rule, `props::taylor`; their reading of an image,
//!   `projected_edge.rs`, and the carrier-swap rows, `rotational/`, are
//!   files of their own);
//! - [`green`]: the B-spline Green integral, [`bspline_green_integral`],
//!   the same boundary rule on spline channels, with no at-rest consumer;
//! - [`patch`]: [`nurbs_patch_face_rounds`], the polynomial patch over a
//!   whole UV rectangle — [`patch_flux_exact`](patch::patch_flux_exact)'s
//!   per-span Newton–Cotes, with composite rounds behind it;
//! - [`rational`]: `rational_patch`, the same rectangle through the
//!   quotient statement: along strips where the weights stand still along
//!   `v`, by the high-order rule of [`ellipse`], whose remainder is bounded
//!   over a complex ellipse, and by a grid of midpoints where that declines
//!   a cell;
//! - [`patch`]: [`ScrewPatch`], the same rectangle on a wall that a screw
//!   sweeps, from its flat section and one span of its turn;
//! - [`trimmed`]: [`trimmed_patch_face_rounds`], whose region is what a
//!   face's chart IMAGE bounds rather than a rectangle of its chart: a
//!   second Green-form boundary integral, on the image's chord polygon,
//!   on a polynomial chart or on a rational one: exactly in `v` where
//!   its weights are constant along `v` (or, transposed, along `u`), by
//!   a composite inner rule where they vary both ways.
//!
//! A spheroid's face takes none of them: it is read on its sphere
//! ([`super::spheroid_face_rounds`]), and `spheroid_rim` is what an edge
//! of it adds to its area.
//!
//! What they share has its own homes: [`run`] (the rounds, the stop and
//! the answer, [`Run`]), [`net`] (the patch substrate, [`PatchNet`]),
//! [`cells`] (the composite's cells and the rational lane's hull
//! blocks), [`area_blocks`] (the area of a spline face, which the
//! rectangle lanes and the trimmed one read by one rule, block by block)
//! and [`area`] (the rectangle lanes' area gauge).
//!
//! # When a lane stops
//!
//! A lane knows no target. Each round it hands its enclosure to the
//! caller's [`Accept`], which answers whether that is enough, and it
//! stops short of an answer on one of two findings of its own
//! ([`LaneStop`], read by the one [`Run`]): its FLOOR, where the part of
//! the width a later round removes (the rule's remainder) is at most
//! [`FLOOR_SHARE`] of it, the rest being the part the rule does not
//! remove (the honesty pads and the arithmetic),
//! and the WALL, where the next round would take the call past the work
//! its caller gave it ([`RoundWindow::budget`]), in one unit for every
//! lane: weighted cell evaluations. A call that ends unaccepted answers
//! with its narrowest round and says why it stopped ([`LaneRun`]), never
//! silently wide, and every call answers what it spent and what its next
//! round would cost, so the caller that spends one budget over many faces
//! (`topo`'s walk, one budget per question) admits each round itself.
//!
//! The rounds are independent recomputations, so the windows of one
//! face compose: running `0..=k` and then `k+1..=…` ([`RoundWindow`])
//! runs each round the uninterrupted run runs, once. Each entry
//! re-derives the face's setup (its hull blocks, its spans), which the
//! uninterrupted run derives once.
//!
//! **One arm has no rounds to address and ignores the window's
//! start**: `nurbs_patch_face`'s exact per-span rule, which answers
//! a whole patch in one Newton–Cotes pass, at its floor.

mod area;
mod area_blocks;
mod cells;
mod cover;
mod ellipse;
mod green;
mod net;
mod patch;
mod projected_edge;
mod rational;
mod rotational;
mod run;
pub use run::QuadRead;
mod series;
pub(super) mod spheroid_rim;
mod strip;
mod trimmed;
mod wall;

pub use area::boundary_chord_perimeter_lo;
pub use area_blocks::{EndsMove, FaceArea};

pub use super::trig::trig_at_limit;
pub use cover::{FaceInCover, KeepsTo, face_in_cover, laps_home, trim_in_cover};
pub use green::bspline_green_integral;
pub use net::{PatchNet, RVec3};
#[cfg(any(test, feature = "test-support"))]
pub use patch::nurbs_patch_face;
pub use patch::{
    ScrewPatch, nurbs_patch_face_area, nurbs_patch_face_cells, nurbs_patch_face_rounds,
};
pub use rotational::{
    ChartPlaceQ, ChartTermQ, EdgeTermQ, EnteredFaceQ, FramedQ, HarmChan, ProjectedEdgeQ,
    RegionClaimQ, RegionMemberQ, RotationalChartQ, RotationalFaceQ, SpiricWallQ, TrimEdgeQ,
    UnplacedFaceQ, region_cover_by_area, region_cover_by_count, rotational_cut_face_rounds,
    rotational_material_sign,
};
#[cfg(any(test, feature = "test-support"))]
pub use rotational::{LaneWork, lane_work_by};
#[cfg(any(test, feature = "test-support"))]
pub use run::rounds_run_by;
pub use run::{
    Accept, CellRead, CellRounds, CellsRun, FLOOR_SHARE, FaceCutBounds, HeldFace,
    KERNEL_QUESTION_WORK, LaneEnd, LaneRun, LaneStop, RoundWindow, at_floor, batch_end,
    cell_face_extent, mean_boundary_displacement, narrower, refinable, work_spent_by, yield_rank,
};
pub(super) use run::{EDGE_INIT_PIECES, Run, face_extent};
pub use trimmed::{
    TrimChord, TrimPiece, trimmed_lane_reads, trimmed_patch_face_area, trimmed_patch_face_rounds,
};

/// Test vocabulary for the lanes' callers in this crate.
#[cfg(test)]
pub(super) mod test_target {
    use super::{
        FaceCutBounds, LaneEnd, LaneRun, LaneStop, PatchNet, RVec3, mean_boundary_displacement,
    };
    use crate::props::PropsError;

    use geom_core::interval::Interval;
    use geom_core::spline::KnotVector;
    use geom_core::test_support::RawEnds as _;

    /// **A budget the lane rows read the shape of a budget at**: the
    /// cumulative work of the costliest face that converged under the
    /// per-lane round caps a work bound first replaced, `demos/tour`'s
    /// `lily_leaf_a`, whose knot-cut composite wall certifies at round 7 at
    /// ε = 1e-9 after 14,243,680. A row whose subject is how a budget
    /// stops a lane states this one, so its pins do not move with the
    /// kernel's own constant.
    pub(in crate::props) const CALIBRATING_FACE_WORK: usize = 14_250_000;

    /// The test-only reporting resolution, as a multiple of ε: 1024·ε,
    /// the resolution `topo`'s suites pin their numbers at. No lane
    /// reads it; the rows here stand their targets at it.
    pub(in crate::props) const REPORTING_RESOLUTION_FACTOR: f64 = 1024.0;

    /// Accepts a round whose mean boundary displacement is at most
    /// `REPORTING_RESOLUTION_FACTOR·eps`: the reporting target, read as a
    /// plain comparison (the funnel's reading of it is `topo`'s).
    pub(in crate::props) fn to_target(
        eps: f64,
    ) -> impl FnMut(&FaceCutBounds, LaneStop) -> Result<bool, PropsError> {
        move |b, _| {
            Ok(mean_boundary_displacement(b.flux, b.area)? <= REPORTING_RESOLUTION_FACTOR * eps)
        }
    }

    /// The enclosure of a run the caller accepted; a run that stopped
    /// short of it panics, naming where it stopped.
    pub(in crate::props) fn met(
        run: Result<LaneRun, PropsError>,
    ) -> Result<FaceCutBounds, PropsError> {
        let run = run?;
        assert!(
            matches!(run.end, LaneEnd::Accepted(_)),
            "the lane stopped short of the target: {run:?}"
        );
        Ok(run.bounds)
    }

    /// The checked net of a fixture's parts.
    #[allow(clippy::unwrap_used)]
    pub(in crate::props) fn patch<'a>(
        ku: &'a KnotVector,
        kv: &'a KnotVector,
        control: &[RVec3],
        weights: &[f64],
    ) -> PatchNet<'a> {
        PatchNet::new(ku, kv, control, weights).unwrap()
    }

    /// **A one-span patch with its `u` raised to degree 5**, past the
    /// high-order rule's window, so that a wall whose weights move both ways
    /// is read on the grid: for a row about the grid's rounds. It traces the
    /// same surface, to the rounding of its new points.
    #[allow(clippy::cast_precision_loss)]
    pub(in crate::props) fn raised_in_u(
        nv: usize,
        control: &[RVec3],
        weights: &[f64],
    ) -> (KnotVector, Vec<RVec3>, Vec<f64>) {
        const DEGREE: core::num::NonZeroUsize = core::num::NonZeroUsize::new(5).unwrap();
        let mut rows: Vec<Vec<[f64; 4]>> = (control.chunks(nv).zip(weights.chunks(nv)))
            .map(|(row, ws)| {
                (row.iter().zip(ws))
                    .map(|(p, &w)| [w * p[0].lo(), w * p[1].lo(), w * p[2].lo(), w])
                    .collect()
            })
            .collect();
        while rows.len() <= DEGREE.get() {
            let n = rows.len();
            let raised = (0..=n).map(|i| {
                let t = i as f64 / n as f64;
                let at = |i: usize, j: usize| rows.get(i).map_or([0.0; 4], |row| row[j]);
                (0..nv)
                    .map(|j| {
                        let (a, b) = (at(i.wrapping_sub(1), j), at(i, j));
                        core::array::from_fn(|k| t * a[k] + (1.0 - t) * b[k])
                    })
                    .collect()
            });
            rows = raised.collect();
        }
        let flat: Vec<[f64; 4]> = rows.into_iter().flatten().collect();
        (
            KnotVector::unit_segment(DEGREE),
            (flat.iter())
                .map(|&[x, y, z, w]| [x / w, y / w, z / w].map(crate::props::bracket::pt))
                .collect(),
            flat.iter().map(|p| p[3]).collect(),
        )
    }

    /// The bounds of a run, however it ended.
    pub(in crate::props) fn bounds_of(out: &LaneRun) -> FaceCutBounds {
        out.bounds
    }

    pub(in crate::props) fn encloses(x: Interval, truth: f64, label: &str) {
        assert!(
            x.lo() <= truth && truth <= x.hi(),
            "{label}: the closed form {truth} escapes the certified enclosure {x:?}"
        );
    }
}
