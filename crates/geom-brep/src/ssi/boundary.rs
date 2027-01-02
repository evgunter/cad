//! **The boundary pass of a spline wall against an implicit partner**:
//! the wall's knot rectangle decided against the partner before any
//! march (C3): a plane, cylinder, cone, sphere or ring torus, on the 1×2 trace
//! and in the NURBS × implicit pair's classification (C5). `φ` is the
//! partner's canonical form `f` ([`super::residual`]), the plane's
//! distance `z` in its frame; the pass reads `φ` along each
//! side, its partials over cells, and its value at a corner through a
//! [`Partner`], and is otherwise the one pass.
//!
//! The march meets the wall's domain boundary only as a box test on
//! marched states, so on its own it cannot tell a partner through a
//! corner from one flush with a side or from a branch shorter than its
//! step. This pass decides the four sides and the four corners once, at
//! ε, before seeding:
//!
//! - **A side** is the partner × one boundary curve
//!   ([`crate::boundary_section`] on the plane). Either it lies within the band of
//!   the partner, or it meets the partner at isolated roots, each decided
//!   transversal along the side. A side within the band whose slope
//!   across it is one-signed over a strip beside it is a
//!   [`SsiBoundaryContact::Side`] region where the locus is coincident
//!   with it, nothing where the strip is clear of the partner, and
//!   otherwise apart: no region, its interior roots kept. A side whose
//!   distance is decided Zero is never read by its sign (D4): it is a
//!   region where the locus is coincident with it or the strip is clear,
//!   apart only where the locus reads apart from it, and refused as one
//!   coincidence where it lies in band of it. A side no strip decides is
//!   decided by its own roots.
//! - **A corner** within the band of the partner, on no side a strip
//!   decides or on two apart sides, is classified by
//!   `φ`'s two inward partials over a corner cell
//!   ([`NurbsBoxes::deriv_box`]), the cell walking the tube ladder.
//!   Both one-signed and of one sign: the locus leaves the domain
//!   there, and the corner is a [`SsiBoundaryContact::Corner`] region,
//!   or, where the corner's own distance is in band and has that sign
//!   too, nothing at all. Of opposite signs: a branch starts at the corner. A partial
//!   along a side that is not one-signed at any rung is the locus
//!   tangent to that side, a graze, which refuses naming the side.
//!
//! In the band the pass picks no side: a region asserts no topology,
//! only where the solution set lies. A region is reported exactly where
//! the locus is coincident with its corner or side: its certified zero
//! set, its **cover**, lies inside its cell, and is certified to lie
//! within ε of the corner or side. Otherwise the corner or side is no
//! region, and its roots are ordinary crossings, the curve between them
//! traced as any branch is. A reported region's cell holds no zero
//! beyond its cover, so a root in the cell is the region's; every other
//! root is kept. Whether a vertex lies on a face stays its consumer's
//! decision. Outside the domain the exact empty answer stands. Every
//! root the pass keeps becomes a branch end, settled onto both
//! surfaces, and the crossings are the only ends an open branch on this
//! lane has.

use geom::NurbsSurface;
use geom_core::interval::certification::Certification;
use geom_core::interval::{certified_hi, div_down, div_up, max_bound};
use geom_core::k_stats::decide;
use geom_core::{Band, CertifiedBounds, Interval, Margin, Point3, Sign};

use super::enclose::{ChartSpeeds, NurbsBoxes, UvWindow};
use super::exhaust::UvRect;
use super::march::{MarchTol, SSI_NEWTON_TOL, Settle, Unsettled};
use super::pose::Anchor;
use super::residual::ImplicitForm;
use super::section::{
    BandVerdict, BoundarySection, SectionRoot, band_verdict, implicit_roots, implicit_section,
    magnitude, one_signed, place_implicit_root, settle_implicit_root, sign,
};
use super::{ChartAxis, SsiError, TraceDecision};

/// How finely a side's strip is cut along the side to bound its reach:
/// at most `2^`this pieces (D9, a fixed rule).
///
/// A strip that holds at no cut this fine sends its side to a narrower
/// rung, so the count picks the strip that the side is read by.
// work-bound: construction — the side is read by a narrower rung's strip
const STRIP_PIECES_LOG2: u32 = 6;

/// How many parts, as a power of two, a strip beside a side is read in for the
/// sign of the wall's slope across the side, where no strip has one sign read
/// whole ([`Pass::side_region`]). The slope is an enclosure of a product
/// over the whole side, and along a wall that turns far (a lofted half turn is
/// one wall) it holds zero however shallow the strip is.
// work-bound: construction — a side with no sign in these parts is decided by its own roots
const SLOPE_PIECES_LOG2: u32 = 3;
use crate::nurbs_iso::{boundary_iso_u, boundary_iso_v};

/// Which end of a parameter's domain: [`geom_core::period::DomainEnd`],
/// the type [`geom_core::period::domain_end`] answers with, under the
/// name a chart's sides and corners use.
pub use geom_core::period::DomainEnd as ChartEnd;

geom_core::decisions! {
    /// How a marched section stands to its domain's sides.
    pub enum BoundaryRead {
        /// A strip of a side stands off the partner.
        Strip,
        /// A side lies on the partner.
        SideCoincidence,
        /// A corner stands off the partner.
        Corner,
        /// The section crosses a side.
        Crossing,
        /// A point of a side is on the partner.
        OnPartner,
        /// A box beside what two walls share holds the section only there.
        ApartReach,
        /// A shared row ends where its side does.
        RowEnd,
    }
}

/// A side of a NURBS wall's knot rectangle: the iso-line where `fixed`
/// sits at its `end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChartSide {
    /// The parameter held fixed along the side.
    pub fixed: ChartAxis,
    /// Which end of its domain it is held at.
    pub end: ChartEnd,
}

impl core::fmt::Display for ChartSide {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let axis = match self.fixed {
            ChartAxis::U => "u",
            ChartAxis::V => "v",
        };
        let end = match self.end {
            ChartEnd::Low => "low",
            ChartEnd::High => "high",
        };
        write!(f, "the wall's {axis} = {end} side")
    }
}

/// A corner of a NURBS wall's knot rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChartCorner {
    /// Which end of the `u` domain.
    pub u: ChartEnd,
    /// Which end of the `v` domain.
    pub v: ChartEnd,
}

impl core::fmt::Display for ChartCorner {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let word = |e| match e {
            ChartEnd::Low => "low",
            ChartEnd::High => "high",
        };
        write!(
            f,
            "the wall's (u {}, v {}) corner",
            word(self.u),
            word(self.v)
        )
    }
}

/// Which operand's knot rectangle a [`BoundaryPoint`] lies on: the
/// plane × NURBS lane's wall is the second operand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BoundaryChart {
    /// The first operand's.
    First,
    /// The second operand's.
    Second,
}

impl core::fmt::Display for BoundaryChart {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::First => "first operand's",
            Self::Second => "second operand's",
        })
    }
}

/// **The wall's chart on the plane × NURBS lane**: the lane's system is
/// the partner's form over the wall's chart ([`super::system::ImplicitChartR2`]),
/// the partner first and the wall second, so every point on the wall's
/// knot rectangle the lane names is on the second operand's.
pub(crate) const WALL_CHART: BoundaryChart = BoundaryChart::Second;

/// Where a branch meets a NURBS operand's knot rectangle: the operand,
/// a side and the parameter along it (`v` on a `u` side, `u` on a `v`
/// side).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundaryPoint {
    /// Whose rectangle.
    pub chart: BoundaryChart,
    /// The side.
    pub side: ChartSide,
    /// The parameter along the side.
    pub t: f64,
}

/// **A certified region of the wall's boundary the plane meets in the
/// band** — not a contact the kernel decided: within the region the
/// solution set lies within `reach` of the corner or side, and at a
/// corner it is at most one arc. Whether that makes a vertex or an edge lie on a face is the
/// consumer's decision; outside the band no region is reported.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SsiBoundaryContact {
    /// A side of the wall lies within the band of the plane.
    Side {
        /// The side.
        side: ChartSide,
        /// How far from the side the locus may lie, in metres.
        reach: f64,
    },
    /// The plane passes within the band of a corner, and the locus
    /// leaves the domain there.
    Corner {
        /// The corner.
        corner: ChartCorner,
        /// How far from the corner the locus may lie, in metres.
        reach: f64,
    },
}

impl core::fmt::Display for SsiBoundaryContact {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Side { side, reach } => write!(
                f,
                "a region along {side}, which lies within the tolerance of the plane: the \
                 intersection there lies within {reach:e} m of the side"
            ),
            Self::Corner { corner, reach } => write!(
                f,
                "a region at {corner}, which lies within the tolerance of the plane: the \
                 intersection there is at most one arc within {reach:e} m of the corner"
            ),
        }
    }
}

/// A branch end the boundary pass certified: where on the boundary, and
/// the state settled onto both surfaces there: on the NURBS × NURBS
/// lane the ℝ⁴ state `(a u, a v, b u, b v)`, against an implicit
/// partner the wall's `(u, v)`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Crossing<S = [f64; 4]> {
    /// The boundary point.
    pub at: BoundaryPoint,
    /// The state, settled.
    pub state: S,
}

/// What the boundary pass decided.
#[derive(Clone, Debug)]
pub(crate) struct BoundaryPass<S = [f64; 4]> {
    /// The regions it reports.
    pub contacts: Vec<SsiBoundaryContact>,
    /// The regions' certified cells, which the accounting banks.
    pub regions: Vec<UvRect>,
    /// Cells beside a side or a corner within the band of the plane that
    /// the plane is certified to miss, which the accounting excludes.
    pub clear: Vec<UvRect>,
    /// The branch ends, in side order and ascending along each side.
    pub crossings: Vec<Crossing<S>>,
}

/// **The partner as the pass reads it**: `φ` along a side, its partial
/// over a window, its value at a corner, and a crossing settled.
pub(crate) trait Partner {
    /// The state a crossing is settled to.
    type State: Copy;

    /// `φ` along `curve` ([`super::section::implicit_section`]); with
    /// `roots`, its roots whatever its sup
    /// ([`super::section::implicit_roots`]).
    ///
    /// # Errors
    ///
    /// The section's refusals.
    #[allow(clippy::too_many_arguments)]
    fn side(
        &self,
        curve: &geom::NurbsCurve3<f64>,
        speed: geom_core::SupSpeed<f64>,
        floor: f64,
        arm: f64,
        band: Band,
        roots: bool,
    ) -> Result<BoundarySection, SsiError>;

    /// `φ`'s partial along `u` (`along_u`) or `v` over the window `w` of
    /// the wall, on the wall's derivative box there.
    fn partial(&self, boxes: &NurbsBoxes<'_, f64>, w: UvWindow, along_u: bool) -> Interval;

    /// `φ` at the wall's point `p`, and a lower bound in metres on its
    /// distance from the partner, which the corner's band decision reads:
    /// a corner it decides past the band is clear.
    fn at_point(&self, p: Point3<f64>) -> (Interval, f64);

    /// The stored partner's `φ` from this one's, whose exact sign the
    /// exact empty answer reads ([`ImplicitForm::plus_lift`]).
    fn plus_lift(&self, phi: Interval) -> Interval;

    /// The least sine of the angle between the wall and the partner
    /// across a strip `r`, from `inf`, the least `|φ⊥|` over it, and
    /// `speed`, the wall's speed across it.
    fn sine(&self, boxes: &NurbsBoxes<'_, f64>, r: UvRect, inf: f64, speed: f64) -> f64;

    /// The state at the root of `φ` in `bracket` along `side`'s `curve`
    /// of `wall`, settled under `tol` and kept where its residual on the
    /// wall is within it, `uv` the wall's point at a parameter along the
    /// side; `Ok(Err(..))` the value a settle not kept stopped at.
    ///
    /// # Errors
    ///
    /// [`SsiError::UnsupportedCertificate`] where the curve does not
    /// evaluate finitely.
    fn settle(
        &self,
        on: (&NurbsSurface<f64>, &geom::NurbsCurve3<f64>),
        bracket: (f64, f64),
        uv: impl Fn(f64) -> (f64, f64),
        tol: MarchTol,
    ) -> Result<Result<(f64, Self::State), Unsettled>, SsiError>;

    /// The wall's `(u, v)` of a settled state.
    fn uv(state: &Self::State) -> (f64, f64);
}

/// `φ`'s partial along `u` (`along_u`) or `v` over the window `w`, on
/// the wall's derivative box there: `n·S_d`, `n` the partner's gradient
/// over the window (the plane's unit normal).
/// The pass's, the side arm's and the chart tube's one reading of it
/// ([`super::enclose::ChartPhi::partial`]).
pub(crate) fn plane_partial<T: CertifiedBounds>(
    n: [Interval; 3],
    boxes: &NurbsBoxes<'_, T>,
    w: UvWindow,
    along_u: bool,
) -> Interval {
    count_window();
    let b = boxes.deriv_box(w, along_u);
    n[0] * b.x + n[1] * b.y + n[2] * b.z
}

#[cfg(any(test, feature = "test-support"))]
std::thread_local! {
    static PARTIALS: core::cell::Cell<(usize, usize)> = const { core::cell::Cell::new((0, 0)) };
}

/// Test-only: how many partial readings of `φ` across a window this
/// thread has asked (the pass's [`Partner::partial`] and limb 3's
/// [`super::enclose::ChartPhi::partial`]), and how many windows they
/// read the wall's derivative box over. A reading's cost is pinned by
/// the count, which timing alone would otherwise carry.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[must_use]
pub fn partial_reads() -> (usize, usize) {
    PARTIALS.with(core::cell::Cell::get)
}

/// Counts one partial reading toward [`partial_reads`]; nothing outside
/// test builds.
pub(crate) fn count_reading() {
    #[cfg(any(test, feature = "test-support"))]
    PARTIALS.with(|c| {
        let (readings, windows) = c.get();
        c.set((readings + 1, windows));
    });
}

/// Counts one window's derivative box read toward [`partial_reads`];
/// nothing outside test builds.
fn count_window() {
    #[cfg(any(test, feature = "test-support"))]
    PARTIALS.with(|c| {
        let (readings, windows) = c.get();
        c.set((readings, windows + 1));
    });
}

/// How many pieces a window is cut into along the side that is the larger share
/// of the wall's domain, where a curved partner's partial is read over it
/// ([`partial_grid`]): a fixed rule (D9).
// work-bound: unspendable — every piece is read, and how wide the partial is turns on how many
const CURVED_PARTIAL_PIECES: u32 = 8;

/// How many sub-windows a curved partner's partial is read in over `w`, along
/// `u` and along `v`, before it is read finer ([`Partner::partial`]):
/// [`CURVED_PARTIAL_PIECES`] along the side that is the larger share of the
/// wall's domain, and the other way as few as keep a sub-window's share no
/// larger. A strip beside a side of the wall is thin, and mostly what the
/// gradient and the wall's derivative turn by over it they turn by along it.
fn partial_grid(boxes: &NurbsBoxes<'_, f64>, w: UvWindow) -> (u32, u32) {
    let n = CURVED_PARTIAL_PIECES;
    let whole = boxes.domain();
    let share = |(a, b): (f64, f64), (lo, hi): (f64, f64)| (b - a) / (hi - lo);
    let su = share((w.u.start(), w.u.end()), whole.u);
    let sv = share((w.v.start(), w.v.end()), whole.v);
    let fewest = |short: f64, long: f64| {
        let enough = |&k: &u32| short * f64::from(n) <= long * f64::from(k);
        (1..n).find(enough).unwrap_or(n)
    };
    if su >= sv {
        (n, fewest(sv, su))
    } else {
        (fewest(su, sv), n)
    }
}

/// `∇f(S)·S_d` over `w` for a curved form: the hull over `w`'s `nu × nv`
/// sub-windows, met with the window's readings about its middle.
fn curved_partial(
    form: &ImplicitForm,
    boxes: &NurbsBoxes<'_, f64>,
    (w, (nu, nv)): (UvWindow, (u32, u32)),
    along_u: bool,
) -> Interval {
    let chart = super::enclose::ChartPhi(form);
    let cut = |(a, b): (f64, f64), n: u32, k: u32| {
        let at = |i: u32| {
            if i == n {
                b
            } else {
                a + (b - a) * f64::from(i) / f64::from(n)
            }
        };
        (at(k), at(k + 1))
    };
    let (u, v) = ((w.u.start(), w.u.end()), (w.v.start(), w.v.end()));
    let mut out: Option<Interval> = None;
    for i in 0..nu {
        for j in 0..nv {
            let ((u0, u1), (v0, v1)) = (cut(u, nu, i), cut(v, nv, j));
            let Some(piece) = UvWindow::new(u0, u1, v0, v1) else {
                return Interval::refused();
            };
            let seated = chart.seat(boxes, Some(piece));
            let (form, own) = (&*seated.form, &seated.boxes);
            let g = form.gradient(form.framed(own.rect_box(piece)));
            count_window();
            let d = own.deriv_box(piece, along_u);
            let p = g.x * d.x + g.y * d.y + g.z * d.z;
            out = Some(out.map_or(p, |o| Interval::hull(o, p)));
        }
    }
    chart.met(boxes, w, along_u, out.unwrap_or_else(Interval::refused))
}

/// **An implicit partner, as the pass reads it**: its
/// canonical form `f` along a side ([`implicit_section`]), its partials
/// `∇f(S)·S_d` over the wall's boxes, its value at a corner with a
/// ceiling in metres, and a crossing settled on the wall alone.
impl Partner for &ImplicitForm {
    type State = [f64; 2];

    fn side(
        &self,
        curve: &geom::NurbsCurve3<f64>,
        speed: geom_core::SupSpeed<f64>,
        floor: f64,
        arm: f64,
        band: Band,
        roots: bool,
    ) -> Result<BoundarySection, SsiError> {
        let door = if roots {
            implicit_roots
        } else {
            implicit_section
        };
        door(curve, self, speed, floor, arm, band)
    }

    /// **A plane is seated as the other partners are**: its slope is read
    /// with the wall written in a frame that has the plane's normal for an
    /// axis ([`super::enclose::Seat`]), so it is one coordinate of the
    /// derivative's box ([`plane_partial`]) however the pair is turned. On
    /// the world's axes the box also holds what the wall's derivative does
    /// along the plane, and where that varies over a strip a wall that
    /// leaves the plane at one slope reads slopes of both signs. `∇f` is
    /// constant, so no sub-window reads anything the whole one does not.
    /// Otherwise read piecewise, the hull over a grid of sub-windows
    /// ([`partial_grid`], and [`CURVED_PARTIAL_PIECES`] each way where those
    /// give it no sign): `∇f` turns with the wall's
    /// point, and its box and the derivative's box read over a whole
    /// side's strip part nothing of their correlation, so a side lying on
    /// the partner would read no slope across it one-signed. The hull is
    /// met with the window's readings about its middle
    /// ([`super::enclose::ChartPhi::met`]).
    fn partial(&self, boxes: &NurbsBoxes<'_, f64>, w: UvWindow, along_u: bool) -> Interval {
        count_reading();
        if let Some(turns) = self.plane_turns() {
            let (_, own) = boxes.seated_at(turns, w);
            let normal = [0.0, 0.0, 1.0].map(Interval::point);
            return plane_partial(normal, &own, w, along_u);
        }
        let n = CURVED_PARTIAL_PIECES;
        let grid = partial_grid(boxes, w);
        let read = curved_partial(self, boxes, (w, grid), along_u);
        if grid == (n, n) || one_signed(read) {
            return read;
        }
        // Beside an osculating place the slope turns across a strip faster
        // than along it, so the finer grid can have a sign where this has none.
        curved_partial(self, boxes, (w, (n, n)), along_u)
    }

    fn at_point(&self, p: Point3<f64>) -> (Interval, f64) {
        let q = self.framed_point(p);
        let phi = self.value(q);
        let floor = super::enclose::zero_free_lower_bound(self.floor_metres(phi, q));
        (phi, floor)
    }

    fn plus_lift(&self, phi: Interval) -> Interval {
        ImplicitForm::plus_lift(self, phi)
    }

    fn sine(&self, boxes: &NurbsBoxes<'_, f64>, r: UvRect, inf: f64, speed: f64) -> f64 {
        let g = r.window().map_or(f64::NAN, |w| {
            super::enclose::ChartPhi(self).gradient_sup(boxes, w)
        });
        if !(g.is_finite() && g > 0.0) {
            return 0.0;
        }
        div_down(
            inf,
            certified_hi(Interval::point(speed) * Interval::point(g)),
        )
    }

    fn settle(
        &self,
        (wall, curve): (&NurbsSurface<f64>, &geom::NurbsCurve3<f64>),
        bracket: (f64, f64),
        uv: impl Fn(f64) -> (f64, f64),
        tol: MarchTol,
    ) -> Result<Result<(f64, [f64; 2]), Unsettled>, SsiError> {
        // The side, the wall and the partner read about their anchor: the
        // root's residual and the state's are read on the same stored
        // numbers, re-posed exactly.
        let anchor = Anchor::of_net(&[wall], self.surface().frame().map(|f| f.origin()));
        let partner = anchor.partner(self.surface());
        let side = curve.map_points(|p| anchor.about(p));
        let root = settle_implicit_root(&side, &partner, bracket, SSI_NEWTON_TOL * tol.meters())
            .ok_or(SsiError::UnsupportedCertificate {
                what: super::exhaust::SIDE_ENCLOSURE_REFUSED,
            })?;
        let form =
            ImplicitForm::of(&partner).map_err(|what| SsiError::UnsupportedCertificate { what })?;
        let wall = anchor.wall(wall);
        let at = |t: f64| {
            let (u, v) = uv(t);
            let settle = Settle {
                state: [u, v],
                residual: crate::implicit_residual(&partner, wall.eval(u, v)).abs(),
                stop: root.stop,
            };
            (t, settle)
        };
        // A residual within the tolerance places the root to it over the
        // sine the side crosses the partner at, which at a shallow angle is
        // past ε: the root itself is what an arc's end is read against. It is
        // taken where its state is kept, and the settled one is read
        // otherwise, so a refusal is on the settle's own residual.
        let placed = at(place_implicit_root(
            (&wall, &side),
            &form,
            bracket,
            &uv,
            root.t,
        ));
        let (t, settle) = if placed.1.residual <= tol.meters() {
            placed
        } else {
            at(root.t)
        };
        Ok(tol.keep(settle).map(|kept| (t, kept.state)))
    }

    fn uv(state: &[f64; 2]) -> (f64, f64) {
        (state[0], state[1])
    }
}

/// The four sides, in the pass's fixed order (D9).
pub const SIDES: [ChartSide; 4] = [
    ChartSide {
        fixed: ChartAxis::U,
        end: ChartEnd::Low,
    },
    ChartSide {
        fixed: ChartAxis::U,
        end: ChartEnd::High,
    },
    ChartSide {
        fixed: ChartAxis::V,
        end: ChartEnd::Low,
    },
    ChartSide {
        fixed: ChartAxis::V,
        end: ChartEnd::High,
    },
];

/// The four corners, in the pass's fixed order (D9).
const CORNERS: [ChartCorner; 4] = [
    ChartCorner {
        u: ChartEnd::Low,
        v: ChartEnd::Low,
    },
    ChartCorner {
        u: ChartEnd::High,
        v: ChartEnd::Low,
    },
    ChartCorner {
        u: ChartEnd::Low,
        v: ChartEnd::High,
    },
    ChartCorner {
        u: ChartEnd::High,
        v: ChartEnd::High,
    },
];

/// The value of a domain at an end.
fn at(domain: (f64, f64), end: ChartEnd) -> f64 {
    match end {
        ChartEnd::Low => domain.0,
        ChartEnd::High => domain.1,
    }
}

/// The first `w` of `domain` in from its `end`, clamped to the domain.
fn cut(d: (f64, f64), end: ChartEnd, w: f64) -> (f64, f64) {
    match end {
        ChartEnd::Low => (d.0, (d.0 + w).min(d.1)),
        ChartEnd::High => ((d.1 - w).max(d.0), d.1),
    }
}

/// Whether the first `w` in from `end` of `domain` lies strictly inside
/// it: a cut that reaches the far end is not one whose far face can be
/// clear of zeros.
fn cut_inside(d: (f64, f64), w: f64) -> bool {
    w < d.1 - d.0
}

/// The inward sign of a domain end: `+1` at the low end, `−1` at the
/// high.
fn inward(end: ChartEnd) -> f64 {
    match end {
        ChartEnd::Low => 1.0,
        ChartEnd::High => -1.0,
    }
}

/// Everything the pass reads, minted once.
pub(crate) struct Pass<'a, P> {
    /// The wall.
    pub wall: &'a NurbsSurface<f64>,
    /// Its chart enclosures over its own cells, read for the whole pass.
    pub boxes: &'a NurbsBoxes<'a, f64>,
    /// Its chart speeds.
    pub speeds: ChartSpeeds,
    /// The partner.
    pub partner: P,
    /// The march tolerance a settled state meets.
    pub tol: MarchTol,
    /// The section floor, in metres.
    pub floor: f64,
    /// The feature extent, in metres: the lever arm of the pass's
    /// decisions and the tube ladder's scale.
    pub extent: f64,
    /// The run band.
    pub band: Band,
}

/// A side's decided section, with what the corners need from it.
struct SideSection {
    side: ChartSide,
    section: BoundarySection,
}

/// What a side within the band of the plane is.
enum SideClass {
    /// The locus is coincident with it: a region of `reach` over
    /// `strip`, whose zero set lies strictly inside it.
    Region { strip: UvRect, reach: f64 },
    /// The plane misses the strip beside it (the exact empty answer).
    Clear { strip: UvRect },
    /// A strip holds the locus's cover, but no rung holds it within ε
    /// of the side: no region, and an arc there ends on the domain's
    /// sides. On a wall narrower than the widest rung the strip is the
    /// whole domain, which holds any cover, so a side in the band whose
    /// slope across it clears the band is apart there by default.
    Apart,
}

/// What a corner within the band of the plane is.
enum CornerClass {
    /// The locus leaves the domain at the corner and is coincident with
    /// it: a region of `reach` over `cell`, whose zero set lies strictly
    /// inside it.
    Contact { cell: UvRect, reach: f64 },
    /// The plane misses the corner cell (the exact empty answer).
    Empty { cell: UvRect },
    /// A branch starts at the corner.
    Start,
    /// No rung holds the locus within ε of the corner: the corner's
    /// roots are ordinary crossings, and the arc between them is traced.
    Through,
}

impl<P: Partner> Pass<'_, P> {
    /// The wall's `(u, v)` domain.
    fn domain(&self) -> ((f64, f64), (f64, f64)) {
        (
            self.wall.knots_u_f64_interim().domain(),
            self.wall.knots_v_f64_interim().domain(),
        )
    }

    /// The side's curve ([`side_row`]).
    fn curve(&self, side: ChartSide) -> Result<geom::NurbsCurve3<f64>, SsiError> {
        side_row(self.wall, side).map_err(|source| SsiError::ChartRow { source })
    }

    /// The certified speed along a side: the chart speed of the
    /// parameter that varies along it.
    fn along_speed(&self, side: ChartSide) -> geom_core::SupSpeed<f64> {
        match side.fixed {
            ChartAxis::U => self.speeds.v,
            ChartAxis::V => self.speeds.u,
        }
    }

    /// `φ`'s partial along `u`, or along `v`, over a chart rectangle.
    fn partial(&self, r: UvRect, along_u: bool) -> Interval {
        r.window().map_or_else(Interval::refused, |w| {
            self.partner.partial(self.boxes, w, along_u)
        })
    }

    /// Both of `φ`'s partials over a chart rectangle.
    fn partials(&self, r: UvRect) -> (Interval, Interval) {
        (self.partial(r, true), self.partial(r, false))
    }

    /// `φ` at a corner, and the ceiling in metres its band decision
    /// reads: a clamped wall's corner is its net's corner control point,
    /// so this encloses it exactly.
    fn corner_distance(&self, c: ChartCorner) -> (Interval, f64) {
        let (nu, nv) = (
            self.wall.knots_u_f64_interim().control_count(),
            self.wall.knots_v_f64_interim().control_count(),
        );
        let iu = match c.u {
            ChartEnd::Low => 0,
            ChartEnd::High => nu - 1,
        };
        let iv = match c.v {
            ChartEnd::Low => 0,
            ChartEnd::High => nv - 1,
        };
        let Some(&p) = self.wall.control().get(iu * nv + iv) else {
            return (Interval::refused(), f64::NAN);
        };
        self.partner.at_point(p)
    }

    /// The ladder's rungs: the tube ladder's radii, widest first, each
    /// crossed into chart pads per axis.
    fn rungs(&self) -> Vec<(f64, f64)> {
        super::certify::tube_ladder(self.extent, self.band)
            .map(|r| self.speeds.pad(r))
            .collect()
    }

    /// A strip along `side`, `pad` deep into the domain.
    fn strip(&self, side: ChartSide, pad: (f64, f64)) -> UvRect {
        let ((u0, u1), (v0, v1)) = self.domain();
        match side.fixed {
            ChartAxis::U => UvRect {
                u: cut((u0, u1), side.end, pad.0),
                v: (v0, v1),
            },
            ChartAxis::V => UvRect {
                u: (u0, u1),
                v: cut((v0, v1), side.end, pad.1),
            },
        }
    }

    /// A cell at `corner`, `pad` deep along each axis.
    fn corner_cell(&self, corner: ChartCorner, pad: (f64, f64)) -> UvRect {
        let ((u0, u1), (v0, v1)) = self.domain();
        UvRect {
            u: cut((u0, u1), corner.u, pad.0),
            v: cut((v0, v1), corner.v, pad.1),
        }
    }

    /// **A side within the band of the plane.** The first rung whose
    /// strip has the wall's slope across the side one-signed decides the
    /// side against the plane. A side whose distance is in band, not
    /// decided Zero, is clear where it stands on one side of the plane
    /// and the wall moves further that way inward (the exact empty
    /// answer, [`clears`]). A side decided Zero is never read so (D4:
    /// within ε its distance is zero, whatever its sign): its slope
    /// across it must clear the band, and it is a region wherever a
    /// rung's cover holds, or where the strip beside it is clear, which
    /// holds no zero to lie apart from it.
    ///
    /// Along it, a zero of the strip lies at most `sup / inf|φ⊥|` in from
    /// the side (`φ⊥` the slope across it), the strip's **cover**, and at
    /// most `sup · s⊥ / inf|φ⊥|` from it in metres, both read piecewise
    /// along the side ([`side_cover`]). The region is reported at the
    /// widest rung, from the first one-signed rung down, whose cover lies
    /// strictly inside the strip (so the zero set meets the strip's far
    /// face nowhere, and an arc in the strip ends on the domain's sides)
    /// and whose distance from the side is at most ε; its reach is that
    /// distance plus ε, and ε over a clear strip.
    ///
    /// Where a rung's cover lies inside its strip but none within ε of
    /// the side, the side is [`SideClass::Apart`]: on a side decided Zero
    /// only where the least of those covers' distances, an upper bound on
    /// how far the zero set lies from the side, is past the band. That
    /// bound certifies no zero apart; it only fails to bring one within
    /// the band, and the side's own roots then decide the arcs (the roots
    /// door). `Ok(None)` where no rung's slope
    /// across the side is one-signed, neither over the whole strip nor in
    /// [`SLOPE_PIECES_LOG2`]'s parts of it, or no rung's cover lies inside its
    /// strip: the strip certificate has nothing to stand on, and the
    /// side's own roots decide it.
    ///
    /// # Errors
    ///
    /// [`SsiError::BoundaryTangent`] where the slope across the side
    /// does not clear the band; [`SsiError::SideCoincidence`] where the
    /// side is decided Zero and the least cover distance, an upper bound
    /// on how far the strip's zero set lies from it, is in band: a zero
    /// beside the side that is neither within ε of it nor read past the
    /// band.
    fn side_region(
        &self,
        side: ChartSide,
        (sup, zero): (f64, bool),
        side_of_plane: Option<bool>,
    ) -> Result<Option<SideClass>, SsiError> {
        let speed = match side.fixed {
            ChartAxis::U => self.speeds.u,
            ChartAxis::V => self.speeds.v,
        };
        let ((u0, u1), (v0, v1)) = self.domain();
        let domain = UvRect {
            u: (u0, u1),
            v: (v0, v1),
        };
        let rungs: Vec<(f64, (f64, f64))> = super::certify::tube_ladder(self.extent, self.band)
            .map(|r| (r, self.speeds.pad(r)))
            .collect();
        // The slope across the side over a strip, in `2^parts` pieces along it.
        let across_strip = |strip: UvRect, parts: u32| {
            strip_pieces(side, strip, parts)
                .map(|piece| self.partial(piece, side.fixed == ChartAxis::U))
                .reduce(Interval::hull)
                .unwrap_or_else(Interval::refused)
        };
        // The strip whole at every rung, and where none has the slope
        // one-signed, in parts at every rung again. A strip holds every
        // narrower one, so where the narrowest has no sign none has.
        let has_a_sign = |parts: u32| {
            let least = rungs.last().map(|&(_, pad)| self.strip(side, pad));
            least.is_some_and(|strip| one_signed(across_strip(strip, parts)))
        };
        let mut classified = false;
        let mut clear = None;
        let mut covered = false;
        let mut apart = f64::INFINITY;
        for parts in [0, SLOPE_PIECES_LOG2] {
            if classified {
                break;
            }
            if !has_a_sign(parts) {
                continue;
            }
            for &(radius, pad) in &rungs {
                let strip = self.strip(side, pad);
                let across = across_strip(strip, parts);
                if !one_signed(across) {
                    continue;
                }
                let inf = super::enclose::zero_free_lower_bound(across);
                if !classified {
                    classified = true;
                    if clears(side, side_of_plane, across) {
                        if !zero {
                            return Ok(Some(SideClass::Clear { strip }));
                        }
                        // A side decided Zero is its region over a clear strip
                        // only where the strip spans the band: its rung's
                        // radius is at least Kε, so every point of the wall
                        // the ladder's crossing of metres into chart units
                        // (`ChartSpeeds::pad`, the tube's) puts within Kε of
                        // the side lies in it, and holds no zero. That is a
                        // chart measure, not metres in space. A narrower
                        // strip is read by its covers below instead: a region
                        // where one is within ε, the coincidence refused where
                        // the least bound is in band, and `Apart` past it.
                        if radius >= self.band.escalate() {
                            clear = Some(strip);
                        }
                    }
                    // The least sine of the angle between the wall and the
                    // plane across the side over the strip, levered by the
                    // extent alone, as every region decision is.
                    let sine = self.partner.sine(self.boxes, strip, inf, speed.get());
                    // Unsourced lever: `SsiDomain::extent`, a feature extent the caller names as a plain number, not read from geometry.
                    let margin = Margin::levered(sine, geom_core::Lever::unsourced(self.extent));
                    if let Some(verdict) = band_verdict(BoundaryRead::Strip, margin, self.band) {
                        return Err(SsiError::BoundaryTangent { side, verdict });
                    }
                }
                match side_cover(
                    self.boxes,
                    &|w, along_u| self.partner.partial(self.boxes, w, along_u),
                    (side, domain),
                    strip,
                    sup,
                    self.band,
                ) {
                    SideCover::Within { distance } => {
                        return Ok(Some(SideClass::Region {
                            strip,
                            reach: distance + self.band.zero(),
                        }));
                    }
                    SideCover::Apart { distance } => {
                        covered = true;
                        apart = apart.min(distance);
                    }
                    SideCover::Spills => {}
                }
            }
        }
        if let Some(strip) = clear {
            return Ok(Some(SideClass::Region {
                strip,
                reach: self.band.zero(),
            }));
        }
        if zero && covered {
            let margin = Margin::of(apart);
            if let Some(verdict) = band_verdict(BoundaryRead::SideCoincidence, margin, self.band) {
                // Every rung's cover distance read past ε, so none decides
                // Zero; a `Refused` verdict here is the decision and the
                // cover disagreeing, a defect, still refused typed.
                debug_assert!(
                    matches!(verdict, BandVerdict::Undecided(_)),
                    "a cover past ε decided Zero: {verdict:?}"
                );
                return Err(SsiError::SideCoincidence { side, verdict });
            }
        }
        Ok((classified && covered).then_some(SideClass::Apart))
    }

    /// **A corner within the band of the plane**, classified by the
    /// plane distance's inward partials over the widest corner cell of
    /// the ladder where both are one-signed (module docs). Where the
    /// locus leaves the domain there, a zero of the cell at inward
    /// offsets `(du, dv)` has `inf|φ_u|·du + inf|φ_v|·dv ≤ |φ(corner)|`,
    /// so it lies in the **cover** `du ≤ |φ|/inf|φ_u|`,
    /// `dv ≤ |φ|/inf|φ_v|`, and at most
    /// `reach = |φ| · max(s_u/inf|φ_u|, s_v/inf|φ_v|)` from the corner
    /// (the largest of `s_u·du + s_v·dv` under the constraint, `s_u`,
    /// `s_v` the wall's speeds over the cell). The region is reported at
    /// the widest rung, from the classifying one down, whose cover lies
    /// strictly inside the cell and whose distance from the corner is at
    /// most ε; its reach is that distance plus ε. A corner whose distance
    /// has the partials' inward sign keeps the cell clear (the exact empty
    /// answer) where that distance is in band; one decided Zero is never
    /// read by its sign, and its clear cell is a region of reach ε.
    ///
    /// # Errors
    ///
    /// [`SsiError::BoundaryGraze`] naming the side along which the
    /// partial is never one-signed. Where no rung holds the locus within
    /// ε of the corner it is [`CornerClass::Through`].
    fn corner_class(
        &self,
        corner: ChartCorner,
        (phi, zero): (Interval, bool),
    ) -> Result<CornerClass, SsiError> {
        let rungs = self.rungs();
        let Some(&last_pad) = rungs.last() else {
            return Err(SsiError::TubeLadderEmpty {
                extent: self.extent,
                floor: super::certify::SSI_TUBE_RADIUS * self.band.zero(),
            });
        };
        let first = rungs.iter().position(|pad| {
            let (pu, pv) = self.partials(self.corner_cell(corner, *pad));
            one_signed(pu) && one_signed(pv)
        });
        let Some(first) = first else {
            let cell = self.corner_cell(corner, last_pad);
            let pu = self.partial(cell, true);
            // A partial along a side that never clears zero: the locus is
            // tangent to that side at the corner. `φ_u` runs along the
            // `v` side, `φ_v` along the `u` side.
            let side = if one_signed(pu) {
                ChartSide {
                    fixed: ChartAxis::U,
                    end: corner.u,
                }
            } else {
                ChartSide {
                    fixed: ChartAxis::V,
                    end: corner.v,
                }
            };
            let bracket = match side.fixed {
                ChartAxis::U => cell.v,
                ChartAxis::V => cell.u,
            };
            return Err(graze(side, bracket, self.extent, self.band));
        };
        let cell = self.corner_cell(corner, rungs[first]);
        let (pu, pv) = self.partials(cell);
        // The inward partials' signs.
        let su = sign(pu) == Some(inward(corner.u) > 0.0);
        let sv = sign(pv) == Some(inward(corner.v) > 0.0);
        if su != sv {
            return Ok(CornerClass::Start);
        }
        // Both inward partials carry φ away from the corner's value with
        // sign `su`: a stored partner's corner distance of that sign keeps
        // the cell clear. A corner decided Zero is not read by that sign:
        // its clear cell holds no zero to lie apart from it.
        let clear = sign(self.partner.plus_lift(phi)) == Some(su);
        if clear && !zero {
            return Ok(CornerClass::Empty { cell });
        }
        let ((u0, u1), (v0, v1)) = self.domain();
        let mag = magnitude(phi);
        let boxes = self.boxes;
        for &pad in &rungs[first..] {
            let cell = self.corner_cell(corner, pad);
            let (pu, pv) = self.partials(cell);
            if !(one_signed(pu) && one_signed(pv)) {
                continue;
            }
            // The wall's speeds over the cell, which bound the path from
            // the corner to a zero in it.
            let speed = |along_u: bool| {
                cell.window()
                    .map_or(f64::NAN, |w| boxes.speed_sup(w, along_u))
            };
            let (s_u, s_v) = (speed(true), speed(false));
            let inf_u = super::enclose::zero_free_lower_bound(pu);
            let inf_v = super::enclose::zero_free_lower_bound(pv);
            let (du, dv) = (div_up(mag, inf_u), div_up(mag, inf_v));
            let (ru, rv) = (
                div_up(mag, div_down(inf_u, s_u)),
                div_up(mag, div_down(inf_v, s_v)),
            );
            let distance = max_bound(ru, rv);
            let inside = (du < pad.0 || !cut_inside((u0, u1), pad.0))
                && (dv < pad.1 || !cut_inside((v0, v1), pad.1));
            if inside && distance <= self.band.zero() {
                return Ok(CornerClass::Contact {
                    cell,
                    reach: distance + self.band.zero(),
                });
            }
        }
        if clear {
            return Ok(CornerClass::Contact {
                cell,
                reach: self.band.zero(),
            });
        }
        // The cell is not clear and no cover is within ε: the zero set
        // cuts the cell in one arc (both inward partials one-signed), its
        // ends the two sides' roots, traced as an exact branch. No row is
        // certified at a point, so the section has no second answer to
        // refuse as a coincidence, as `side_region` does. A corner decided
        // Zero is itself ON the partner, though, and the arc's ends sit
        // up to the cover's distance from it: the body's edge certificate
        // at those ends reads that and refuses in band.
        Ok(CornerClass::Through)
    }

    /// The state at a boundary point settled onto both surfaces, or
    /// [`SsiError::EndNotOnLocus`].
    fn settle(&self, side: ChartSide, root: SectionRoot) -> Result<Crossing<P::State>, SsiError> {
        let ((u0, u1), (v0, v1)) = self.domain();
        let curve = self.curve(side)?;
        let tol = self.tol;
        let uv = |t: f64| match side.fixed {
            ChartAxis::U => (at((u0, u1), side.end), t),
            ChartAxis::V => (t, at((v0, v1), side.end)),
        };
        let (t, state) = self
            .partner
            .settle((self.wall, &curve), root.bracket, uv, tol)?
            .map_err(|unsettled| SsiError::EndNotOnLocus {
                side,
                bracket: root.bracket,
                unsettled,
            })?;
        Ok(Crossing {
            at: BoundaryPoint {
                chart: WALL_CHART,
                side,
                t,
            },
            state,
        })
    }

    /// **The pass** (module docs).
    ///
    /// # Errors
    ///
    /// [`SsiError::BoundaryGraze`], [`SsiError::BoundaryTangent`],
    /// [`SsiError::EndNotOnLocus`], and the section's refusals.
    pub(crate) fn run(&self) -> Result<BoundaryPass<P::State>, SsiError> {
        let ((u0, u1), (v0, v1)) = self.domain();
        let mut contacts = Vec::new();
        let mut regions: Vec<UvRect> = Vec::new();
        let mut clear: Vec<UvRect> = Vec::new();
        let mut sections = Vec::new();
        // The roots of the sides within the band whose strips hold the
        // locus apart from them.
        let mut apart: Vec<SideSection> = Vec::new();
        for side in SIDES {
            let curve = self.curve(side)?;
            // The section door, or with `roots` the roots door.
            let call = |roots: bool| {
                self.partner
                    .side(
                        &curve,
                        self.along_speed(side),
                        self.floor,
                        self.extent,
                        self.band,
                        roots,
                    )
                    .map_err(|e| e.on_side(side))
            };
            let section = call(false)?;
            let section = match section {
                BoundarySection::On {
                    sup,
                    zero,
                    side_of_plane,
                } => {
                    match self.side_region(side, (sup, zero), side_of_plane)? {
                        Some(SideClass::Region { strip, reach }) => {
                            contacts.push(SsiBoundaryContact::Side { side, reach });
                            regions.push(strip);
                            section
                        }
                        Some(SideClass::Clear { strip }) => {
                            clear.push(strip);
                            section
                        }
                        // The locus lies inside a strip beside the side, so
                        // an arc there ends on the domain's sides: at this
                        // one's interior roots, each decided along it, or
                        // on another side. A root at a corner is the other
                        // side's through it, unless that side is apart too
                        // (below).
                        Some(SideClass::Apart) => {
                            apart.push(SideSection {
                                side,
                                section: call(true)?,
                            });
                            section
                        }
                        // The side lies within the band of the plane, and
                        // no strip beside it holds the locus: no rung has
                        // the wall's slope across it one-signed (a side
                        // shorter than the band that the plane crosses is
                        // the case met), or none holds its cover inside
                        // the strip. The side's own roots decide it; a
                        // plane tangent to the wall along it refuses as
                        // their graze.
                        None => call(true)?,
                    }
                }
                roots => roots,
            };
            sections.push(SideSection { side, section });
        }
        let on = |s: ChartSide| {
            sections
                .iter()
                .any(|x| x.side == s && matches!(x.section, BoundarySection::On { .. }))
        };
        let is_apart = |s: ChartSide| apart.iter().any(|x| x.side == s);
        // Whether both sides through a corner are apart.
        let doubly_apart = |c: ChartCorner| {
            is_apart(ChartSide {
                fixed: ChartAxis::U,
                end: c.u,
            }) && is_apart(ChartSide {
                fixed: ChartAxis::V,
                end: c.v,
            })
        };
        // The corners: each end root of a side lands at one.
        let mut starts: Vec<ChartCorner> = Vec::new();
        for corner in CORNERS {
            let through = [
                ChartSide {
                    fixed: ChartAxis::U,
                    end: corner.u,
                },
                ChartSide {
                    fixed: ChartAxis::V,
                    end: corner.v,
                },
            ];
            if through.iter().any(|s| on(*s)) && !through.iter().all(|s| is_apart(*s)) {
                // A side whose strip the pass decided holds the corner:
                // its region, its clear strip, or its cover, with the
                // other side's root ending an arc there. A corner both of
                // whose sides are apart has no such root, and is
                // classified as a corner on no decided side.
                continue;
            }
            let (phi, metres) = self.corner_distance(corner);
            let margin = Margin::of(metres);
            let zero = match decide(BoundaryRead::Corner, margin, self.band) {
                Ok(Sign::Positive) => continue,
                Ok(Sign::Zero | Sign::Negative) => true,
                Err(cause) if cause.source().margin.is_invalid() => {
                    return Err(TraceDecision::BoundarySection.escalated(cause.erased()));
                }
                Err(_) => false,
            };
            match self.corner_class(corner, (phi, zero))? {
                CornerClass::Empty { cell } => clear.push(cell),
                CornerClass::Contact { cell, reach } => {
                    contacts.push(SsiBoundaryContact::Corner { corner, reach });
                    regions.push(cell);
                }
                CornerClass::Start => starts.push(corner),
                CornerClass::Through => {}
            }
        }
        // The crossings: every root not inside a region; an end root at
        // a corner within the band only where a branch starts there, and
        // once per corner.
        let mut crossings: Vec<Crossing<P::State>> = Vec::new();
        let mut started: Vec<ChartCorner> = Vec::new();
        for (SideSection { side, section }, of_apart) in sections
            .iter()
            .map(|x| (x, false))
            .chain(apart.iter().map(|x| (x, true)))
        {
            let BoundarySection::Roots {
                interior,
                at_start,
                at_end,
            } = section
            else {
                continue;
            };
            let mut roots: Vec<(SectionRoot, Option<ChartCorner>)> = Vec::new();
            for (end_root, end) in [(at_start, ChartEnd::Low), (at_end, ChartEnd::High)] {
                let Some(root) = end_root else { continue };
                let corner = match side.fixed {
                    ChartAxis::U => ChartCorner {
                        u: side.end,
                        v: end,
                    },
                    ChartAxis::V => ChartCorner {
                        u: end,
                        v: side.end,
                    },
                };
                // An apart side's root at a corner is the other side's,
                // unless both are apart.
                if of_apart && !doubly_apart(corner) {
                    continue;
                }
                let point = (at((u0, u1), corner.u), at((v0, v1), corner.v));
                let in_start = starts.contains(&corner);
                // Inside a region's cell the root is the region's; in a
                // cell the plane is certified clear of, it is none.
                if regions.iter().chain(&clear).any(|c| c.holds(point)) {
                    continue;
                }
                if !in_start {
                    // A root within the floor of a corner the plane is
                    // decided clear of: an ordinary crossing.
                    // question-mark: not-a-search — every root is a branch's end, so each must cross.
                    super::section::decide_crossing(*root, self.extent, self.band)
                        .map_err(|e| e.on_side(*side))?;
                }
                roots.push((*root, in_start.then_some(corner)));
            }
            roots.extend(interior.iter().map(|r| (*r, None)));
            // The start corners a crossing already ends a branch at.
            for (root, start) in roots {
                let c = self.settle(*side, root)?;
                let point = P::uv(&c.state);
                // A region's cell holds its zero set only within the
                // cover, so a root in the cell is the region's, wherever
                // its settling put it.
                if regions.iter().any(|r| r.holds(point)) {
                    continue;
                }
                // One crossing per corner a branch starts at: its two
                // sides' end roots there are one.
                if let Some(corner) = start {
                    if started.contains(&corner) {
                        continue;
                    }
                    started.push(corner);
                }
                crossings.push(c);
            }
        }
        Ok(BoundaryPass {
            contacts,
            regions,
            clear,
            crossings,
        })
    }
}

/// The curve along `side` of `wall`'s domain: a row of a clamped wall's
/// net, verbatim. Every `KnotVector` is clamped by construction, so no
/// extraction beyond the copy is needed.
pub(crate) fn side_row(
    wall: &geom::NurbsSurface<f64>,
    side: ChartSide,
) -> Result<geom::NurbsCurve3<f64>, geom_core::spline::Built<geom_core::spline::SplineError>> {
    let high = side.end == ChartEnd::High;
    match side.fixed {
        ChartAxis::U => boundary_iso_u(wall, high),
        ChartAxis::V => boundary_iso_v(wall, high),
    }
}

/// **A row of a wall known in advance** (C2): the row along a side of
/// the wall's net ([`side_row`]) and, as its pcurve, the side's own line
/// on the wall's chart on the row's parameter. The line is exact by
/// construction and nothing images it; only a wall and one of its sides
/// make one ([`KnownRow::of`]), so no caller hands a certificate a
/// pcurve of its own.
pub(crate) struct KnownRow {
    row: geom::NurbsCurve3<f64>,
    line: geom::NurbsCurve2<f64>,
}

impl KnownRow {
    /// The row along `side` of `wall`, and the side's line.
    ///
    /// # Errors
    ///
    /// [`SsiError::ChartRow`] where the row does not read, and
    /// [`SsiError::UnsupportedCertificate`] where the line does not
    /// build.
    pub(crate) fn of(wall: &geom::NurbsSurface<f64>, side: ChartSide) -> Result<Self, SsiError> {
        let row = side_row(wall, side).map_err(|source| SsiError::ChartRow { source })?;
        let (lo, hi) = row.knot_values().domain();
        let at = |(a, b): (f64, f64)| if side.end == ChartEnd::High { b } else { a };
        let control = match side.fixed {
            ChartAxis::U => {
                let u = at(wall.knot_values_u().domain());
                vec![geom_core::Point2::new(u, lo), geom_core::Point2::new(u, hi)]
            }
            ChartAxis::V => {
                let v = at(wall.knot_values_v().domain());
                vec![geom_core::Point2::new(lo, v), geom_core::Point2::new(hi, v)]
            }
        };
        let unbuilt = || SsiError::UnsupportedCertificate {
            what: "a side region's line on the wall's chart does not build",
        };
        let knots = geom_core::spline::KnotVector::bezier(1, (lo, hi)).map_err(|_| unbuilt())?;
        let line = geom::NurbsCurve2::new(knots, control, vec![1.0; 2]).map_err(|_| unbuilt())?;
        Ok(Self { row, line })
    }

    /// The same row, its line cut at the certificate's grid
    /// ([`super::certify::spans_grid`]): limb 3 lays its windows by the
    /// line's spans, and one over the whole of a long row holds every
    /// direction that the wall leaves it in, so its margin can hold zero
    /// where no part's does. The line is the same, each new control point on
    /// the side and at its own knot, stored.
    ///
    /// # Errors
    ///
    /// [`SsiError::UnsupportedCertificate`] where the line does not build.
    pub(crate) fn cut(self) -> Result<Self, SsiError> {
        let Self { row, line } = self;
        let (lo, hi) = line.knot_values().domain();
        let grid = super::certify::spans_grid((lo, hi), &[]);
        let (from, to) = (line.control()[0], line.control()[1]);
        let along_u = geom_core::is_exact_zero(from.y - to.y);
        let on = |t: f64| {
            if along_u {
                geom_core::Point2::new(t, from.y)
            } else {
                geom_core::Point2::new(from.x, t)
            }
        };
        let breaks = || {
            core::iter::once(lo)
                .chain(grid.iter().copied())
                .chain(core::iter::once(hi))
        };
        let control: Vec<_> = breaks().map(on).collect();
        let knots = core::iter::once(lo)
            .chain(breaks())
            .chain(core::iter::once(hi))
            .collect();
        let unbuilt = || SsiError::UnsupportedCertificate {
            what: "a side region's line on the wall's chart does not build",
        };
        let knots = geom_core::spline::KnotVector::clamped(knots, 1).map_err(|_| unbuilt())?;
        let ones = vec![1.0; control.len()];
        let line = geom::NurbsCurve2::new(knots, control, ones).map_err(|_| unbuilt())?;
        Ok(Self { row, line })
    }

    /// The row's parameter domain.
    pub(crate) fn domain(&self) -> (f64, f64) {
        self.row.knot_values().domain()
    }

    /// The row and its line.
    pub(crate) fn into_parts(self) -> (geom::NurbsCurve3<f64>, geom::NurbsCurve2<f64>) {
        (self.row, self.line)
    }
}

/// [`side_row`]'s row as its parts, for a reader that takes the net and
/// the structure rather than a curve: the knot vector along the side,
/// the row's control points, and its weights as enclosures.
pub(crate) fn side_row_parts<T: CertifiedBounds>(
    wall: &geom::NurbsSurface<T>,
    side: ChartSide,
) -> (
    geom_core::spline::KnotVector,
    Vec<geom_core::Point3<T>>,
    Vec<Interval>,
) {
    let (nu, nv) = wall.control_counts();
    let high = side.end == ChartEnd::High;
    let (knots, indices): (_, Vec<usize>) = match side.fixed {
        ChartAxis::U => {
            let base = if high { (nu - 1) * nv } else { 0 };
            (
                wall.knots_v_f64_interim().clone(),
                (base..base + nv).collect(),
            )
        }
        ChartAxis::V => {
            let offset = if high { nv - 1 } else { 0 };
            (
                wall.knots_u_f64_interim().clone(),
                (0..nu).map(|iu| iu * nv + offset).collect(),
            )
        }
    };
    let control = indices.iter().map(|&i| wall.control()[i]).collect();
    let held = wall.certified_weights();
    let weights = indices.iter().map(|&i| held[i]).collect();
    (knots, control, weights)
}

/// **Whether a side is clear of the plane** (the exact empty answer):
/// `φ` along it certified on one side of the plane, and the wall's
/// slope across it, `across`, certified to move it further that way
/// inward, so the region `across` was read over holds no zero. The pass
/// reads it over a rung's strip along the whole side. A side
/// whose distance is in band is decided by it; one decided Zero is never
/// refused by it, and reads it only as the proof that no zero beside it
/// reads apart from it ([`Pass::side_region`]).
pub(crate) fn clears(side: ChartSide, side_of_plane: Option<bool>, across: Interval) -> bool {
    one_signed(across) && side_of_plane == Some(sign(across) == Some(inward(side.end) > 0.0))
}

/// The stretch of `side` along `r`, a window with an edge on that side
/// of `domain`: the parameter range of that edge, along the side.
pub(crate) fn along(side: ChartSide, r: UvRect) -> (f64, f64) {
    match side.fixed {
        ChartAxis::U => r.v,
        ChartAxis::V => r.u,
    }
}

/// `r` cut along `side` to the stretch `t`.
pub(crate) fn cut_along(side: ChartSide, r: UvRect, t: (f64, f64)) -> UvRect {
    match side.fixed {
        ChartAxis::U => UvRect { u: r.u, v: t },
        ChartAxis::V => UvRect { u: t, v: r.v },
    }
}

/// Piece `k` of `along` cut into `count` equal pieces, the last ending
/// at `along.1` exactly: the schedule a stretch and a strip are read on.
fn nth_piece(along: (f64, f64), count: u32, k: u32) -> (f64, f64) {
    let t = |i: u32| {
        if i == count {
            along.1
        } else {
            along.0 + (along.1 - along.0) * f64::from(i) / f64::from(count)
        }
    };
    (t(k), t(k + 1))
}

/// A stretch of a side as the boundary pass reads it ([`read_stretch_by`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Reading {
    /// `φ` along a piece is refused, or `|φ|` along the stretch is not
    /// certified within ε: no side's piece, and no certificate that the
    /// stretch stands past ε either.
    Unread,
    /// Within ε of the partner all along it: decided Zero, so its sign is
    /// never read. An upper bound on `|φ|`, in `φ`'s own units, over each
    /// of the `2^`[`STRIP_PIECES_LOG2`] pieces it was cut into, in order.
    Within(Vec<f64>),
}

/// A partner's partial of `φ` along `u` (`true`) or `v` over a window of
/// the wall, refused where the window names no region: the partner's
/// `∇f·S_d` ([`super::enclose::ChartPhi::partial`]).
pub(crate) type Across<'f> = &'f dyn Fn(Option<UvWindow>, bool) -> Interval;

/// **A stretch of a side, read as the boundary pass reads a side.** `r`
/// is a window with an edge on `side`, and `reader` reads `φ` along that
/// side ([`super::section::SectionReader`], the boundary section's own
/// arithmetic). The stretch is cut into `2^`[`STRIP_PIECES_LOG2`]
/// pieces, each read for `φ` along it, and `|φ|` over each read against
/// `eps` in metres, over that piece's own points
/// ([`super::section::SectionReader::metres_over`]), or over all of them
/// at once where the looser reading of the whole side already answers
/// ([`super::section::SectionReader::metres`]); the
/// bound it answers ([`Reading::Within`]) is in `φ`'s own units, the
/// units a partner's slope across the side is read in.
pub(crate) fn read_stretch_by(
    reader: &super::section::SectionReader,
    (side, r): (ChartSide, UvRect),
    eps: f64,
) -> Reading {
    let (a, b) = along(side, r);
    let count = 1u32 << STRIP_PIECES_LOG2;
    let pieces: Vec<_> = (0..count)
        .map(|k| {
            let piece = nth_piece((a, b), count, k);
            (piece, magnitude(reader.over(piece)))
        })
        .collect();
    if pieces.iter().any(|(_, m)| !m.is_finite()) {
        return Reading::Unread;
    }
    let sup = pieces.iter().fold(0.0, |sup, &(_, m)| max_bound(sup, m));
    let within = reader.metres(sup) <= eps
        || (pieces.iter()).all(|&(piece, m)| reader.metres_over(piece, m) <= eps);
    if !within {
        return Reading::Unread;
    }
    Reading::Within(pieces.into_iter().map(|(_, m)| m).collect())
}

/// **The side arm's door**: the window `r`, with an edge on `side` of
/// `domain`, holds a stretch of that side as its one piece, for a carrier
/// that runs along the side in it (the caller's to show). The stretch
/// reads `|φ| ≤ ε` along it, decided Zero whatever its sign
/// ([`Reading::Within`]), and every zero in the window is joined to it
/// ([`closed_beside`]).
///
/// A zero in the window is joined to the side through the point of the
/// side it stands across from: `φ` is monotone between the two, so the
/// wall between them is no farther from the partner than the stretch is,
/// which is a coincidence (D4) and no second piece. How far along the wall
/// the zero stands is not read: that is `|φ|` over the slope, which has no
/// bound beside a node.
pub(crate) fn side_stretch(
    across: Across<'_>,
    reader: &super::section::SectionReader,
    (side, domain): (ChartSide, UvRect),
    r: UvRect,
    eps: f64,
) -> bool {
    match read_stretch_by(reader, (side, r), eps) {
        Reading::Within(sups) => closed_beside(across, (side, domain), r, &sups),
        Reading::Unread => false,
    }
}

/// Whether the wall's slope across `side` is one-signed all through `r`,
/// and every zero of `φ` it holds is joined to the side. The strip between
/// the side and its zeros has to end within the wall whose slope was read,
/// and where `r` is too shallow to hold it, the wall beside it is read
/// deeper (C2): how deep `r` is is the tube's ladder's choice, narrow
/// beside a node, and no part of the claim.
///
/// Read over `r` cut along the side into `2^j` pieces, `j` up to
/// [`STRIP_PIECES_LOG2`], each of which, by the bound `sups` gives `|φ|`
/// on its own stretch of the side ([`Reading::Within`]), closes ([`closes`]) as `r` cuts it,
/// or as a strip twice as deep as its zeros' bound. Neighbouring pieces
/// share an edge, so one-signed on each they are of one sign; and where a
/// deep piece meets a shallower one, `φ` is monotone across from their
/// shared edge through both, so a zero there is the one zero of both.
fn closed_beside(
    across: Across<'_>,
    (side, domain): (ChartSide, UvRect),
    r: UvRect,
    sups: &[f64],
) -> bool {
    (0..=STRIP_PIECES_LOG2).any(|j| {
        // A piece's ends are the ends of the stretch's pieces it holds:
        // both schedules halve one stretch ([`nth_piece`]).
        let held = sups.chunks(1 << (STRIP_PIECES_LOG2 - j));
        strip_pieces(side, r, j).zip(held).all(|(piece, sups)| {
            let sup = sups.iter().fold(0.0, |sup, &m| max_bound(sup, m));
            match closes(across, (side, domain), piece, sup) {
                Strip::Closed => true,
                Strip::Reaches(depth) => {
                    let deep = to_depth((side, domain), piece, 2.0 * depth);
                    closes(across, (side, domain), deep, sup) == Strip::Closed
                }
                Strip::Unsigned => false,
            }
        })
    })
}

/// How a strip beside a side reads ([`closes`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Strip {
    /// The slope across it is one-signed, and every zero in it stands short
    /// of its far face, or that face is the domain's own opposite side.
    Closed,
    /// One-signed, but its zeros are bounded only this deep, no less than
    /// it is.
    Reaches(f64),
    /// The slope across it is not one-signed.
    Unsigned,
}

/// The strip `r` with an edge on `side`, `|φ| ≤ sup` along that edge: a
/// zero in it lies at most `sup` over the least slope in from the side.
fn closes(across: Across<'_>, (side, domain): (ChartSide, UvRect), r: UvRect, sup: f64) -> Strip {
    let Some(least) = least_slope(across(r.window(), side.fixed == ChartAxis::U)) else {
        return Strip::Unsigned;
    };
    let depth = div_up(sup, least);
    if ends_short((side, domain), r, depth) {
        Strip::Closed
    } else {
        Strip::Reaches(depth)
    }
}

/// `strip` cut along `side` into `2^j` equal pieces.
fn strip_pieces(side: ChartSide, strip: UvRect, j: u32) -> impl Iterator<Item = UvRect> {
    let count = 1u32 << j;
    (0..count).map(move |k| cut_along(side, strip, nth_piece(along(side, strip), count, k)))
}

/// The least a slope across a side is over a region, where its enclosure
/// `slope` there is one-signed: a zero `|φ| ≤ sup` in from the side lies
/// at most `sup` over it deep.
fn least_slope(slope: Interval) -> Option<f64> {
    one_signed(slope).then(|| super::enclose::zero_free_lower_bound(slope))
}

/// Whether a zero at most `depth` in from `side` stands short of the far
/// face of `strip`, or that face is the domain's own opposite side, which
/// no zero lies beyond.
fn ends_short((side, domain): (ChartSide, UvRect), strip: UvRect, depth: f64) -> bool {
    let ((near, far), whole) = match side.fixed {
        ChartAxis::U => (strip.u, domain.u),
        ChartAxis::V => (strip.v, domain.v),
    };
    let opposite = match side.end {
        ChartEnd::Low => far == whole.1,
        ChartEnd::High => near == whole.0,
    };
    opposite || depth < (far - near).next_down()
}

/// `r`, with an edge on `side`, made `depth` deep from that side, or as
/// deep as the domain is.
fn to_depth((side, domain): (ChartSide, UvRect), r: UvRect, depth: f64) -> UvRect {
    let across = |whole: (f64, f64)| match side.end {
        ChartEnd::Low => (whole.0, (whole.0 + depth).min(whole.1)),
        ChartEnd::High => ((whole.1 - depth).max(whole.0), whole.1),
    };
    match side.fixed {
        ChartAxis::U => UvRect {
            u: across(domain.u),
            v: r.v,
        },
        ChartAxis::V => UvRect {
            u: r.u,
            v: across(domain.v),
        },
    }
}

/// What a strip beside a side of the wall's domain certifies of the
/// locus in it: its **cover**, which C3's `Side` regions read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SideCover {
    /// Every zero of `φ` in the strip lies inside it, at most
    /// `distance ≤ ε` metres from the side.
    Within {
        /// The certified distance, in metres.
        distance: f64,
    },
    /// Every zero lies inside the strip, at most `distance > ε` metres
    /// from the side, and none is certified within ε of it.
    Apart {
        /// The certified distance, in metres.
        distance: f64,
    },
    /// No cover: the slope across the side is not one-signed over some
    /// piece of the strip, or the cover reaches the strip's far face.
    Spills,
}

/// **The side cover.** `strip` has one edge on `side` of `domain`, and
/// `|φ| ≤ sup` along that edge, in `φ`'s own units (the form's: metres
/// on a plane), the units `across` reads its slope
/// in. A zero of the strip lies at
/// most `depth` in from the side and `distance` from it
/// ([`strip_reach`]). The cover lies inside the strip where `depth` is
/// short of the strip's far face, or that face is the domain's opposite
/// side (no zero lies beyond it): then the strip's zeros are all within
/// `distance` of the side, and they end on the domain's sides.
pub(crate) fn side_cover<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    across: &dyn Fn(UvWindow, bool) -> Interval,
    (side, domain): (ChartSide, UvRect),
    strip: UvRect,
    sup: f64,
    band: Band,
) -> SideCover {
    let (depth, distance) = strip_reach(boxes, across, side, strip, sup, band);
    let inside = ends_short((side, domain), strip, depth);
    match (inside, distance <= band.zero()) {
        (true, true) => SideCover::Within { distance },
        (true, false) => SideCover::Apart { distance },
        (false, _) => SideCover::Spills,
    }
}

/// How deep in from `side` a zero of `strip` lies, in parameter, and
/// how far from the side, in metres: the strip cut along the side into
/// `2^j` pieces, `j` up to [`STRIP_PIECES_LOG2`], until the distance is
/// within ε.
///
/// A zero at `(t⊥, t)` in a piece is reached from the side at the same
/// `t` inside the piece, where the wall's slope across is at least the
/// piece's `inf|φ⊥|` and its speed across at most the piece's `s⊥`, so
/// it lies at most `sup / inf|φ⊥|` in and `sup · s⊥ / inf|φ⊥|` from the
/// side; the strip's bounds are the largest over its pieces. The
/// rational wall's derivative boxes over a whole side pair its least
/// slope with its greatest speed, which pieces part. `(∞, ∞)` where a
/// piece's slope is not one-signed.
fn strip_reach<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    across_of: &dyn Fn(UvWindow, bool) -> Interval,
    side: ChartSide,
    strip: UvRect,
    sup: f64,
    band: Band,
) -> (f64, f64) {
    let along_u = side.fixed == ChartAxis::U;
    let mut best = (f64::INFINITY, f64::INFINITY);
    for j in 0..=STRIP_PIECES_LOG2 {
        let mut bound = (0.0_f64, 0.0_f64);
        for piece in strip_pieces(side, strip, j) {
            let Some(w) = piece.window() else {
                bound = (f64::INFINITY, f64::INFINITY);
                break;
            };
            let speed = boxes.speed_sup(w, along_u);
            let Some(inf) =
                least_slope(across_of(w, along_u)).filter(|inf| *inf > 0.0 && speed.is_finite())
            else {
                bound = (f64::INFINITY, f64::INFINITY);
                break;
            };
            bound = (
                max_bound(bound.0, div_up(sup, inf)),
                max_bound(bound.1, div_up(sup, div_down(inf, speed))),
            );
        }
        if bound.1 < best.1 {
            best = bound;
        }
        if best.1 <= band.zero() {
            break;
        }
    }
    best
}

/// The graze refusal at `side` where the slope along it is not
/// one-signed: the crossing decision on a zero slope, which refuses.
fn graze(side: ChartSide, bracket: (f64, f64), arm: f64, band: Band) -> SsiError {
    let root = SectionRoot {
        bracket,
        slope: 0.0,
        rising: None,
    };
    match super::section::decide_crossing(root, arm, band) {
        Err(e) => e.on_side(side),
        // A zero margin decides zero at every band, which refuses.
        Ok(()) => unreachable!(
            "a zero slope decided positive at {side}: the crossing decision passes only a \
             margin clear of the band"
        ),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{MarchTol, Partner as _, UvWindow, partial_reads};
    use crate::ssi::enclose::NurbsBoxes;
    use crate::ssi::four::tests::bilinear;
    use crate::ssi::residual::ImplicitForm;
    use geom::{NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Vec3};

    /// A flat wall in `y = 0`, `w` square, its corner at the origin.
    fn flat_wall(w: f64) -> NurbsSurface<f64> {
        bilinear(|i, j| [i * w, 0.0, j * w])
    }

    /// The readings and windows counted since `before`.
    fn since(before: (usize, usize)) -> (usize, usize) {
        let now = partial_reads();
        (now.0 - before.0, now.1 - before.1)
    }

    /// **A side's crossing is settled where the surfaces meet, and not
    /// where the residual is small**: on the nearly osculating pair the
    /// side `u = 0` crosses the sphere at a sine near 2.4e-3, so a point
    /// whose residual is within the settling tolerance, a hundredth of ε,
    /// may stand 4 ε along the side from the crossing. Settled from the
    /// bracket `[0.1, 0.25]` it is within 1e-14 m of it at every
    /// tolerance. Red against the first point within tolerance taken.
    #[test]
    fn a_shallow_crossing_is_settled_where_the_surfaces_meet() {
        use crate::ssi::enclose::ChartPhi;
        use geom_core::test_support::RawEnds as _;
        let (wall, ball) = crate::ssi::enclose::tests::nearly_osculating();
        let form = ImplicitForm::of(&ball).expect("a sphere has a form");
        let boxes = NurbsBoxes::new(&wall);
        let side = super::SIDES[0];
        let curve = super::side_row(&wall, side).expect("the side's row");
        let uv = |t: f64| (0.0, t);
        // How far along the side `t` stands from the crossing, in metres.
        let off = |t: f64| {
            let w = UvWindow::new(0.0, 0.0, t, t).expect("a point");
            let f = ChartPhi(&form).at_point(&boxes, w).expect("a value");
            let d = wall.ders(0.0, t).dv;
            let g = form.gradient(form.framed_point(wall.eval(0.0, t)));
            let slope = Vec3::new(g.x.lo(), g.y.lo(), g.z.lo()).dot(d) / d.norm();
            (f.lo().abs().max(f.hi().abs()) / slope).abs()
        };
        let bracket = (0.1, 0.25);
        let mut coarse = 0;
        for tol in [1e-6, 1e-7, 1e-8, 1e-9, 1e-10, 1e-11, 1e-12] {
            let first = super::settle_implicit_root(&curve, &ball, bracket, tol)
                .expect("settles")
                .t;
            coarse += u32::from(off(first) > 100.0 * tol);
            let (t, _) = (&form)
                .settle(
                    (&wall, &curve),
                    bracket,
                    uv,
                    MarchTol::of(Band::new(tol, 10.0 * tol).expect("a band")),
                )
                .expect("the side is read")
                .expect("the crossing settles");
            assert!(off(t) <= 1e-14, "at {tol:e} it stands {:e} m off", off(t));
        }
        assert!(coarse > 0, "FIXTURE: a first point stands past ε");
    }

    /// **A crossing is placed inside its bracket**: on the side above, whose
    /// crossing is near 0.16, a start whose bracket ends short of the
    /// crossing stays where it is, and one whose bracket holds it moves onto
    /// it. Red against a step taken past the bracket.
    #[test]
    fn a_crossing_is_placed_inside_its_bracket() {
        let (wall, ball) = crate::ssi::enclose::tests::nearly_osculating();
        let form = ImplicitForm::of(&ball).expect("a sphere has a form");
        let curve = super::side_row(&wall, super::SIDES[0]).expect("the side's row");
        let place = |bracket, t| {
            crate::ssi::section::place_implicit_root(
                (&wall, &curve),
                &form,
                bracket,
                &|t: f64| (0.0, t),
                t,
            )
        };
        let start = 0.15;
        let root = place((0.1, 0.25), start);
        assert!((0.155..0.165).contains(&root), "FIXTURE: {root}");
        assert_eq!(place((0.1, 0.152), start), start);
    }

    /// **A thin strip's partial holds the slope at its points, and has a sign
    /// wherever eight sub-windows each way give it one**: a nearly osculating
    /// sphere's, its centre moved a little along the wall, over strips along
    /// the wall's `u`, from an eighth of the wall down. The slope along the
    /// strip is held to its points too, and for a sphere ten times as large,
    /// whose slope turns so much from one end to the other that each
    /// sub-window counts. Red where a strip that one row of sub-windows gives
    /// no sign is not read finer, and where a sub-window is left out of the
    /// hull.
    #[test]
    fn a_thin_strips_partial_has_the_sign_of_the_finer_grid() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let (wall, _) = crate::ssi::enclose::tests::nearly_osculating();
        let boxes = NurbsBoxes::new(&wall);
        let n = super::CURVED_PARTIAL_PIECES;
        let signed = |x: Interval| x.lo() > 0.0 || x.hi() < 0.0;
        let ball = |moved: f64, radius: f64| {
            let frame = geom::Frame::new(
                Point3::new(0.0, moved, radius),
                Vec3::unit_z(),
                Vec3::unit_x(),
            );
            let radius = geom::Radius::fixture(radius, geom_core::Tol::witness());
            ImplicitForm::of(&Surface::Sphere { frame, radius }).expect("a sphere has a form")
        };
        let holds_its_points = |form: &ImplicitForm, thin: f64| {
            let strip = UvWindow::new(0.0, 1.0, 0.0, thin).expect("a strip");
            for along_u in [false, true] {
                let read = form.partial(&boxes, strip, along_u);
                for i in 0..=16 {
                    let (u, v) = (f64::from(i) / 16.0, 0.5 * thin);
                    let point = UvWindow::new(u, u, v, v).expect("a point");
                    let there = form.partial(&boxes, point, along_u);
                    let slope = 0.5 * (there.lo() + there.hi());
                    assert!(
                        read.lo() <= slope && slope <= read.hi(),
                        "{thin} at {u}, along u {along_u}: {slope} outside {read:?}"
                    );
                }
            }
        };
        let (mut along, mut finer) = (0, 0);
        for thin in [1.0 / 8.0, 1.0 / 64.0, 1e-4] {
            holds_its_points(&ball(0.0, 10.0), thin);
            for moved in [-2e-3, -1.2e-3, -6e-4, 0.0, 1.2e-3] {
                let form = ball(moved, 1.0);
                holds_its_points(&form, thin);
                let strip = UvWindow::new(0.0, 1.0, 0.0, thin).expect("a strip");
                let read = (&form).partial(&boxes, strip, false);
                let over = |grid| super::curved_partial(&form, &boxes, (strip, grid), false);
                let (row, eighths) = (over(super::partial_grid(&boxes, strip)), over((n, n)));
                let what = format!("{thin} beside {moved}: {read:?}, {eighths:?}");
                assert_eq!(signed(read), signed(eighths), "{what}");
                along += usize::from(signed(row));
                finer += usize::from(signed(eighths) && !signed(row));
            }
        }
        assert!(along > 0 && finer > 0, "FIXTURE: {along} and {finer}");
    }

    /// **A strip is cut along its length**: eight ways along the side that is
    /// the larger share of the wall's domain, whichever that is, and across it
    /// in as few pieces as keep each no larger a share. The wall's domain is
    /// not square, so a share is not a length. Red where the two counts are
    /// swapped, and where the lengths are compared.
    #[test]
    fn a_strip_is_cut_along_its_length() {
        let knots = |end: f64| KnotVector::bezier(1, (0.0, end)).expect("knots");
        let at = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let wall = NurbsSurface::new(
            knots(1.0),
            knots(100.0),
            vec![at(0.0, 0.0), at(0.0, 1.0), at(1.0, 0.0), at(1.0, 1.0)],
            vec![1.0; 4],
        )
        .expect("a wall");
        let boxes = NurbsBoxes::new(&wall);
        let n = super::CURVED_PARTIAL_PIECES;
        for (across, few) in [(1.0 / 64.0, 1), (0.125, 1), (0.3, 3), (1.0, n)] {
            let along_u = UvWindow::new(0.0, 1.0, 0.0, 100.0 * across).expect("a strip");
            assert_eq!(super::partial_grid(&boxes, along_u), (n, few), "{across}");
            let along_v = UvWindow::new(0.0, across, 0.0, 100.0).expect("a strip");
            assert_eq!(super::partial_grid(&boxes, along_v), (few, n), "{across}");
        }
    }

    /// **A plane's partial reads one derivative box per reading** (the
    /// work, counted where the wall's derivative box is read): over a
    /// whole plane × NURBS reading that runs the boundary pass, the
    /// partials asked of a plane read the wall's derivative box once each,
    /// where a curved partner's reads it over a grid of sub-windows
    /// ([`super::partial_grid`]). The gradient is
    /// constant on a plane, so the pieces would read nothing the window
    /// does not; read piecewise, the plane rows ran fifty times longer.
    #[test]
    fn a_planes_partial_reads_one_derivative_box_per_reading() {
        // The plane `−a·x + y + a·k·z = 0` meets the wall along `x = k·z`
        // from its corner, its least slope across a side `a·min(1, k)`,
        // a few escalation widths: the pass reads both sides' strips.
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (k, a) = (2.0, 3.5 * band.escalate());
        let wall = flat_wall(0.05);
        let n = Vec3::new(-a, 1.0, a * k).normalize();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), n, (Vec3::unit_x() - n * n.x).normalize()),
        };
        let domain = crate::ssi::SsiDomain {
            center: Point3::origin(),
            half_extent: 0.1,
            extent: 1.0,
            floor_scale: 1.0,
        };
        let before = partial_reads();
        let out = crate::ssi::plane_nurbs_ssi(&plane, &wall, domain, band)
            .expect("the plane cuts the wall");
        assert!(!out.branches.is_empty(), "FIXTURE: the plane cuts the wall");
        let (readings, windows) = since(before);
        assert!(readings > 0, "FIXTURE: the pass read the plane's partial");
        assert_eq!(
            windows, readings,
            "a plane's partial reads one derivative box per reading ({readings} readings)"
        );
        // The counter counts: a curved partner reads its sub-windows.
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.5, -1.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.1, geom_core::Tol::witness()),
        };
        let form = ImplicitForm::of(&cylinder).expect("a partner");
        let square = flat_wall(1.0);
        let boxes = NurbsBoxes::new(&square);
        let w = UvWindow::new(0.0, 1.0, 0.0, 1.0).expect("a window");
        let n = usize::try_from(super::CURVED_PARTIAL_PIECES).unwrap();
        let window = |u1: f64, v1: f64| UvWindow::new(0.0, u1, 0.0, v1).expect("a strip");
        // The slope along `u` keeps its sign over a strip beside `u = 0`, and
        // the pieces across are as few as the strip is thin. Over one beside
        // `v = 0` it turns, and the square grid is read after them.
        for (w, pieces) in [
            (w, n * n),
            (window(0.125, 1.0), n),
            (window(0.3, 1.0), 3 * n),
            (window(1.0, 0.125), n + n * n),
        ] {
            let before = partial_reads();
            let _ = (&form).partial(&boxes, w, true);
            assert_eq!(
                since(before),
                (1, pieces),
                "a curved partner reads its pieces over {w:?}"
            );
        }
    }
}
