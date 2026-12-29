//! The azimuthal frame: the one reading of `u_ref`, `axis` and an
//! angle that every axisymmetric evaluator in the crate starts from —
//! and, the other way, the one read of an angle off the geometry
//! ([`Azimuth`], read in a [`Window`]), which a point's chart
//! coordinates (`crate::chart_point`) and every placed pcurve image in
//! `geom_brep` (C4) are named through.
//!
//! `DESIGN.md`'s parameterization row ratifies **one** convention here
//! — `v_ref = axis × u_ref`, seam at `u_ref` — and it is shared by the
//! circle and ellipse arms of [`crate::curves::Curve3`] and by every
//! axisymmetric arm of [`crate::surfaces::Surface`]. One convention
//! gets one body: a second derivation of `v_ref` is how the two halves
//! drift.
//!
//! Two doors, because the arms need two different amounts of it. An
//! arm whose combination *is* the radial or the tangential takes
//! [`frame`]; an arm that combines `sin`, `cos` and `v_ref` in its own
//! documented order (the ellipse's per-axis scaling, the circle's
//! second derivative) takes [`basis`] and writes its own combination.
//! Neither door performs a combination on the caller's behalf that the
//! caller's own doc comment does not spell out — the association
//! orders are D9-fixed per arm and stay where they are read.
//!
//! [`frame`] answers an [`AzimuthFrame`] of [`Radial`] and
//! [`Tangential`], and the reason is the arms: they ask for the radial
//! alone, for the tangential alone, and for both, so a positional pair
//! of two same-typed vectors has to be destructured three ways and a
//! transposed one compiles, runs, and moves geometry.
//!
//! **Names alone would not have fixed that** — while the two fields
//! share a type, `AzimuthFrame { radial: t, tangential: r }` compiles.
//! The newtypes make the exchange E0308 **wherever the two cross a
//! typed boundary**: the constructor here, and any site that passes one
//! where the other is expected. What no newtype can stop, and what is
//! therefore stated rather than claimed away, is a local binding
//! deliberately named for the other value and unwrapped on the spot
//! (`let AzimuthFrame { radial: tangential, .. }`); that residue is one
//! visible line at the site, and the downstream suites named on the row
//! below are its evidence. `.0` unwraps the vector where an arm's
//! arithmetic needs it.

use geom_core::decision::Names;
use geom_core::k_stats::{decide, unlogged};
use geom_core::period::Period;
use geom_core::predicate::Band;
use geom_core::{Decide, Margin, Real, Sign, Vec3};

use crate::Frame;

geom_core::decisions! {
    /// Which side of a window's cut line a direction lies on, one decision
    /// for each kind of read (`azimuth_at`): a choice between two
    /// formulas equal modulo a turn.
    pub enum AzimuthCut {
        /// A chart's read ([`Azimuth::principal_in`]).
        Chart,
        /// [`Azimuth::near`]'s, which picks a name of the angle and is taken
        /// outside the log.
        Near,
    }
}

/// `((sin u, cos u), v_ref)` — the trig pair from **one** `sin_cos`
/// call and the frame's [`Frame::v_ref`].
pub(crate) fn basis<T: Real>(frame: &Frame<T>, u: T) -> ((T, T), Vec3<T>) {
    ((u.sin_cos()), frame.v_ref())
}

/// **The angle of a stored unit pair `(cos θ, sin θ)`**, in `[−π, π]`: a
/// phase the conic stores, read as the parameter it names (an arc-held
/// ellipse's major vertex, [`crate::MajorFrame::phase`]). No branch is
/// decided: the pair is a stored datum, unit to its rounding.
pub(crate) fn of_unit_pair<T: Real>(cos: T, sin: T) -> T {
    sin.atan2(cos)
}

/// The unit vector at an azimuth: `u_ref·c + v_ref·s`. A newtype
/// rather than a bare `Vec3<T>` so that it and [`Tangential`] cannot be
/// exchanged (module docs).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Radial<T: Real>(pub(crate) Vec3<T>);

/// The derivative of [`Radial`] in the azimuth: `u_ref·(−s) + v_ref·c`.
/// Distinct from it by type, for the reason on [`Radial`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tangential<T: Real>(pub(crate) Vec3<T>);

/// The azimuthal frame at one angle: the unit vector at that azimuth
/// and its derivative, each in its own type.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AzimuthFrame<T: Real> {
    /// The unit vector at azimuth `u`.
    pub radial: Radial<T>,
    /// Its derivative in `u`.
    pub tangential: Tangential<T>,
}

/// The azimuthal frame at angle `u`, from one `sin_cos` call, with the
/// associations exactly as written (D9); the two formulas are on
/// [`AzimuthFrame`]'s fields.
pub(crate) fn frame<T: Real>(frame: &Frame<T>, u: T) -> AzimuthFrame<T> {
    let ((s, c), v_ref) = basis(frame, u);
    of_legs(frame.u_ref(), v_ref, (s, c))
}

/// [`frame`] over two legs a caller holds verbatim, `u_ref` and `v_ref`,
/// and the trig pair `(sin u, cos u)`: the two formulas, written once.
fn of_legs<T: Real>(u_ref: Vec3<T>, v_ref: Vec3<T>, (s, c): (T, T)) -> AzimuthFrame<T> {
    AzimuthFrame {
        radial: Radial(u_ref * c + v_ref * s),
        tangential: Tangential(u_ref * (-s) + v_ref * c),
    }
}

/// **The unit radial direction at azimuth `u` over two legs held
/// verbatim**, `u_ref·cos u + v_ref·sin u`: [`Frame::radial`] for a caller
/// whose second leg is its own (a rigid motion's `v`), not the frame's
/// `axis × u_ref`, which agrees with it only to rounding.
#[must_use]
pub fn radial_of_legs<T: Real>(u_ref: Vec3<T>, v_ref: Vec3<T>, u: T) -> Vec3<T> {
    of_legs(u_ref, v_ref, u.sin_cos()).radial.0
}

/// **The principal window of an angular channel** starts here: an
/// angle is placed in `(ANGLE_WINDOW_START, ANGLE_WINDOW_START + τ]`.
///
/// C4 places a periodic image "over the edge's span in the chart's
/// principal window" and leaves the window to the implementation. The
/// one property that matters is where its cut sits: an image whose span
/// midpoint lands on the cut has its copy picked by rounding. Images
/// cluster on the landmark angles (a seam at `0`, the half turn, the
/// quarter turns), so the cut sits at a generic angle, `−1` radian.
/// Measured over the workspace suite's harmonic images (3228 distinct,
/// 237 k reads, planes excluded): the number whose midpoint lies within
/// `1e-6` of each candidate cut, and the number a candidate moves from
/// where the derivation used to put it.
///
/// | window | moved | on the cut |
/// |---|---|---|
/// | `(−π, π]` | 11.1% | 76.9 k |
/// | `(0, τ]` | 37.8% | 87.6 k |
/// | `(−π/2, 3π/2]` | 0.9% | 21.6 k |
/// | `(−1, τ − 1]` | 0.8% | 0 |
///
/// On the torus's tube angle the same window moves 6.6% and puts none on
/// the cut. A sphere's latitude is named in its own window
/// ([`LATITUDE_WINDOW_START`]).
///
/// **The table is a measurement and is not guarded.** It reads every
/// image the workspace suite derives, which no one row sees, and a census
/// row would pin the suite's population rather than the window. It is
/// re-taken by logging each placed image's channels at its span's
/// midpoint from `chart_pcurve_over` over a full
/// `cargo nextest run --workspace --profile ci` and counting, per
/// candidate window, the images it moves and the midpoints within `1e-6`
/// of its cut.
///
/// A body can still put a midpoint on the cut (a cone rotated so its
/// seam sits at `−1`). Within the band of the cut the placement's mark
/// is undecided and takes its lower branch (the D9 tie-break), so
/// either rounding names one copy; and no reader tells the two copies
/// apart where a midpoint is decided on either side of it
/// (`topo::pcurves`' `a_meridian_on_the_windows_cut_reads_the_same_either_side_of_it`:
/// validation, the chart boundary, the polygon modulo a turn and a face's
/// overlap with itself). That a boolean's union path does not either is
/// argued, not pinned: it was measured by moving the cut onto a cone's
/// seam (to `0` and `0.5`) under `refusal_concision`'s cone union, which
/// read the same (PR 5225), and the row that would hold it is
/// `work/pcert/no-row-pins-that-the-boolean-union-path-reads-window-copies-alike`.
pub const ANGLE_WINDOW_START: f64 = -1.0;

/// **A sphere's latitude window** starts here: a latitude is placed in
/// `(LATITUDE_WINDOW_START, LATITUDE_WINDOW_START + τ]`, that is
/// `(1 − π, 1 + π]`, centred on latitude `1`.
///
/// Every point of the chart has a latitude in `[−π/2, π/2]`, inside the
/// window. The *read* ranges further: a meridian placed on its far half
/// reads its polar angle as `π − δ`, anywhere on `(π/2, 3π/2)`. So the
/// read's one jump has to sit at a generic angle, not on a landmark: at
/// an equator start a far-half read is `π`, and `atan2`'s own cut there
/// put an `Interval` read a whole turn wide. The window's cut, at
/// `1 + π ≡ 1 − π`, is reached by a far-half read only at the generic
/// latitude `δ = −1`, the footing the angle window's offset arms are on.
/// Every latitude below `1` reads on the direct side, bit-identical to
/// `atan2`; those in `(1, π/2]` read through the turned formula
/// (`azimuth_at`), so their bits are not `atan2`'s. No pinned row
/// reads one, but unpinned rows do (the delta-6 review counted 257 reads
/// strictly inside, in 13 rows, and 122 k exactly at `π/2`, from pole
/// starts, which are bit-equal at `f64` and a different enclosure at
/// `Interval`), and all of them pass.
///
/// Measured over the workspace suite's sphere placements (1.51 M reads,
/// 2380 distinct midpoints): no read lies within `1e-6` of this window's
/// cut, against 431 (27 distinct) within `1e-6` of `atan2`'s at `π`.
/// This window moves 10.1% of the placements (the angle at the midpoint
/// before placement lies outside it, `k ≠ 0`), as `(−π, π]` does, and
/// neither puts a midpoint on its cut (`(−π/2, 3π/2]` would put 302 k
/// there, `(0, τ]` 551 k). After placement nearly every midpoint lies in
/// `[−π/2, π/2]`: the delta-6 review counted 3 of 170 k outside, all in
/// the pole band, on the fast set. Against `(−π, π]`, 504 workspace
/// midpoints (9 distinct, all of rows that run a meridian past a full
/// turn) take another turn; on the fast set none do. The table is a
/// measurement and is not guarded, re-taken as [`ANGLE_WINDOW_START`]'s
/// is, logging each latitude placement's read and midpoint.
pub const LATITUDE_WINDOW_START: f64 = 1.0 - core::f64::consts::PI;

/// **An angle read off the geometry**: the two frame components of a
/// direction, as `atan2` would read them, with no arithmetic of its own.
/// It leaves as an angle two ways, neither rotating the direction:
/// - read in a window ([`Azimuth::principal`] in the angle window,
///   `principal_in` in any), the stable `atan2` read whose one jump is
///   that window's cut, and whose copy a derivation then decides through
///   the window's marks (`geom_brep`'s `Placement::phase`, a
///   `Period::decide` about the window's centre);
/// - near a stated reference ([`Azimuth::near`]): the same read, renamed
///   by whole turns to within half a turn of the reference.
///
/// No whole-period integer is read off a value. Neither exit rotates the
/// direction by the reference, so a symbolic scalar still folds the read
/// onto the carrier's own form, and `k = 0` is the window's read bit for
/// bit.
#[derive(Clone, Copy, Debug)]
pub struct Azimuth<T> {
    y: T,
    x: T,
}

impl<T: Real> Azimuth<T> {
    /// The direction with components `y` and `x` in a chart's angular
    /// frame, in `atan2`'s argument order.
    pub fn of(y: T, x: T) -> Self {
        Self { y, x }
    }

    /// The direction with its `y` component times `y_by` and its `x`
    /// times `x_by`: a frame's direction read in a conic's unit
    /// coordinates, scaled by the product of its semi-axes so no division
    /// enters ([`crate::Conic::azimuth`]).
    pub(crate) fn scaled(self, y_by: T, x_by: T) -> Self {
        Self::of(self.y * y_by, self.x * x_by)
    }

    /// **A point's direction in a torus's tube section**: the point at
    /// `height` along the axis and `rho` from it, about the tube's centre
    /// circle of `major_radius`, `(height, ρ − R)` in the meridian
    /// half-plane. Its angle is the point's minor angle. The one spelling
    /// of the section, for a spiric carrier, a torus or spindle chart and
    /// a placed tube channel alike.
    pub fn tube(height: T, rho: T, major_radius: T) -> Self {
        Self::of(height, rho - major_radius)
    }

    /// The direction's length: the radius its angle is read at.
    pub fn length(self) -> T {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }

    /// **The direction's component along `reference`**: `x·x_r + y·y_r`,
    /// in the product of their units, positive on `reference`'s side of
    /// the line square to it. A reading of which half-plane a point lies
    /// in, with no angle in it.
    pub fn along(self, reference: Self) -> T {
        self.x * reference.x + self.y * reference.y
    }

    /// The angle named on the branch within half a turn of `centre`:
    /// `θ + atan2(R(−θ)·(x, y))` with `θ = centre.angle()`. It decides
    /// nothing; the caller has decided the branch (`geom_brep`'s
    /// projected image decides each piece's centre at derivation, its
    /// sector condition putting the piece in the open half-plane the
    /// centre faces, so `atan2` is read clear of its cut). The rotation
    /// is exact, so rotating back adds no width at a bracketed scalar.
    ///
    /// [`Azimuth::near`] answers a different question: it decides which
    /// copy of the window's read lies near a reference that can be any
    /// angle, renaming it by whole turns. `about` takes a branch already
    /// decided, so it reads off any direction it is given, a direction
    /// on the centre's antipode included, without a decision.
    pub fn about(self, centre: Quarter) -> T {
        let (x, y) = centre.rotate(self.x, self.y);
        centre.angle::<T>() + y.atan2(x)
    }
}

/// **A branch centre a whole number of quarter turns**, `m·π/2`: the
/// centre [`Azimuth::about`] names an angle on, so that rotating a
/// direction back by it is exact (a swap and sign flips).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Quarter(pub i32);

impl Quarter {
    /// `R(−m·π/2)·(x, y)`, exactly.
    pub fn rotate<T: Real>(self, x: T, y: T) -> (T, T) {
        match self.0.rem_euclid(4) {
            0 => (x, y),
            1 => (y, T::zero() - x),
            2 => (T::zero() - x, T::zero() - y),
            _ => (T::zero() - y, x),
        }
    }

    /// `m·π/2`.
    pub fn angle<T: Real>(self) -> T {
        T::pi() * (T::integer(self.0) * T::lit(geom_core::lit!(0.5)))
    }
}

impl Azimuth<geom_core::Interval> {
    /// **The angle of an enclosed direction, read about the direction of
    /// its middle**: with `θ` the angle of the components' middles (a
    /// point read, at `f64`), the pair turned back by `θ` — its component
    /// along `θ` and across it, by `θ`'s enclosed sine and cosine — and
    /// `θ` plus the turned pair's angle. The sector is decided here: the
    /// turned pair's along component must be certified positive, so the
    /// read is in the open half-plane `θ` faces, within a quarter turn of
    /// `θ` up to its own rounding, and so under a turn wide (at rounding
    /// it may pass half a turn by ulps: a read `π + 1.2e-15` wide was
    /// measured). Under a turn is what a reader of it needs: a read under
    /// a turn wide holds at most one copy of each angle. `None` otherwise: a box
    /// that reaches the origin, or one wider than that half-plane.
    /// Interval `atan2` reads a box straddling its cut as a certified
    /// full-turn hull (decorated `Def`), and one holding the origin as an
    /// uncertified one (`Trv`). The turned pair's along component holds
    /// the middle's own, which is positive, so a turned box reaching the
    /// cut reaches the origin too, and the closing certification ask
    /// refuses it; the positive-side ask says so first, and is what bounds
    /// the read within a quarter turn. Neither the full-turn hull nor a
    /// read a turn wide is ever returned.
    ///
    /// [`Azimuth::about`] reads about a whole number of quarter turns,
    /// exactly, with its branch decided by the caller; this reads about
    /// the direction's own middle, deciding the branch itself, for an
    /// enclosure whose spread a quarter-turn centre could leave straddling
    /// its half-plane.
    pub fn about_middle(self) -> Option<geom_core::Interval> {
        use geom_core::{Bounds, Interval, SpanLocate as _};
        // from_f64: concrete — the angle this reads about is whichever f64 is chosen here: the read
        //   encloses the direction's angle about any
        let theta = Interval::from_f64(Real::atan2(self.y.middle()?, self.x.middle()?));
        let (s, c) = theta.sin_cos();
        let along = self.x * c + self.y * s;
        let across = self.y * c - self.x * s;
        if !along.ends().is_some_and(|along| along.lo() > 0.0) {
            return None;
        }
        let out = theta + across.atan2(along);
        out.is_certified().then_some(out)
    }
}

impl<T: Decide> Azimuth<T> {
    /// **Whether the direction has no angle to read**, the one rule
    /// [`Self::near`], [`Self::principal_in`] and their kin read: neither
    /// component is held apart from zero (`geom_core::structure_nonzero`
    /// of each). At a point scalar that is both components exactly zero,
    /// so any other point direction has an angle, however small its
    /// length; at an enclosure, a box that reaches zero in both, which
    /// may hold a direction of any angle. No square is formed, so a
    /// zero-width box agrees with its point at every scale, underflow
    /// included.
    #[must_use]
    pub fn is_undirected(self) -> bool {
        !geom_core::structure_nonzero(self.y) && !geom_core::structure_nonzero(self.x)
    }

    /// The principal angle in the angle window ([`Window::Angle`],
    /// `principal_in`): `atan2`'s, read on whichever side of the
    /// window's cut line the direction lies (`azimuth_at`): a choice
    /// between two formulas equal modulo a turn, so the angle is one of
    /// the direction's names. A direction decided on either side reads in
    /// `(−1, τ − 1]`, and one on the cut reads the closed end `τ − 1`. One
    /// in band reads the turned formula on either side of the line. Just
    /// inside the open end, at angle `−1 + δ`, that is `τ − 1 + δ`, past the
    /// window: by a hair where the length is well past the band, and by as
    /// much as a radian where the length is in band too, since such a
    /// direction may have any angle and reads it in the formula's own range,
    /// `[0, τ]`. Placement's marks take it back.
    ///
    /// **A direction of no length** is named by every angle alike and reads
    /// `0`, the chart's `u_ref`, at every scalar, as `atan2(0, 0)` does at
    /// `f64` (a pole's zero-radius parallel, a sub-band rim's centre on the
    /// axis). An enclosure that reaches zero length
    /// ([`Self::is_undirected`]) may hold a direction of any angle, so it
    /// reads a whole turn, never a narrow answer: the turn that its cut side
    /// says its members read in. Wholly in band, that is the turned
    /// formula's, and holds each member's own read. Undecided, it is the
    /// window, which holds a name of each member's angle, and a member that
    /// decided a side leaves another record.
    ///
    /// **This read and its kin state the cut side of every finite
    /// direction** under their row ([`Self::near`] and [`Self::beside`]
    /// state nothing), so a box and its members leave alike records where
    /// the box decides. A direction of no length lies on the cut line, zero.
    /// An enclosure that reaches it is undecided, or zero where all of it is
    /// in band, and never decides a side. A direction with a component that
    /// is not finite names no angle, states nothing, and reads NaN.
    pub fn principal(self, band: Band) -> T {
        self.principal_in(Window::Angle, band)
    }

    /// The angle read in `window`: as [`Azimuth::principal`] reads in the
    /// angle window, with the cut line through `window`'s own start, so a
    /// direction decided on either side reads in that window and the
    /// read's one jump is the window's cut. The sheet's window is the angle
    /// window's read renamed by whole turns to within half a turn of zero
    /// ([`Period::near`], a tie to `π`), so its one jump is at `±π`. A
    /// direction of no length reads `0`, in every window, and an enclosure
    /// that reaches one reads a whole turn: `window`, or the turned
    /// formula's where all of it is in band.
    pub fn principal_in(self, window: Window, band: Band) -> T {
        self.read_in_as(window, AzimuthCut::Chart, band)
    }

    /// The angle window's read ([`Azimuth::principal`]) for a reader
    /// that is not a chart's, its cut-side decision recorded under `row`,
    /// the reader's own predicate.
    pub fn principal_as(self, row: impl Names, band: Band) -> T {
        self.read_in_as(Window::Angle, row, band)
    }

    /// **The angle's copy within half a turn of `reference`**: the
    /// angle window's read, renamed by whole turns
    /// ([`Period::near`]). The read is not rotated by `reference`, so
    /// `reference` enters the answer only through the whole number of
    /// turns, and a read already within half a turn of it is
    /// [`Azimuth::principal`]'s bit for bit. A tie, half a turn from
    /// `reference`, takes `reference + π`. Narrow at both of its jumps:
    /// across the window's cut the read's two formulas are equal modulo
    /// a turn and neither has its own cut there, and across `reference`'s
    /// antipode the rename decides a mark rather than flooring the gap.
    ///
    /// Neither decision is a reading, since each picks between names of
    /// one angle, so both are taken at [`Band::least`] outside the log
    /// (`docs/predicate-dimension-audit.md` row F31).
    ///
    /// A point direction that is exactly zero names every angle alike,
    /// and reads `reference` itself, the angle the caller asked about;
    /// any other point direction reads its angle, however small its
    /// length (one whose squares underflow included). An enclosure that
    /// reaches zero length may hold a direction of any angle, so it reads
    /// the whole window about `reference`, `[reference − π, reference + π]`,
    /// never a narrow answer. A direction with a component that is not finite names
    /// none, and reads NaN.
    ///
    /// An evaluation on a branch already decided, about a whole number of
    /// quarter turns, is [`Azimuth::about`]'s, which decides nothing.
    pub fn near(self, reference: T) -> T {
        self.named(reference, Period::near)
    }

    /// **The angle that a run from `from` ends at, the shorter way round**:
    /// [`Self::near`]'s copy at a point and short of half a turn, and over an
    /// enclosure astride it both ways round ([`Period::beside`]). A direction
    /// that names no angle reads as `near` reads it.
    pub(crate) fn beside(self, from: T) -> T {
        self.named(from, Period::beside)
    }

    /// The angle window's read, named about `reference` by `name`, once.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F31): the mark walk's choice of a branch, no outcome a reading"
    )]
    fn named(self, reference: T, name: impl FnOnce(Period<T>, T, T) -> T) -> T {
        if !(geom_core::real::is_finite_length(self.y) && geom_core::real::is_finite_length(self.x))
        {
            return T::from_f64(f64::NAN);
        }
        if self.is_undirected() {
            return self.undirected(reference, reference);
        }
        let read = unlogged("F31", || {
            let start = Window::Angle.start();
            let side = cut_side(AzimuthCut::Near, self.y, self.x, start, Band::least());
            azimuth_at(side, self.y, self.x)
        });
        name(Period::angle(), read, reference)
    }

    /// **An undirected direction's reading**: `none` at points, where the
    /// direction has no length; otherwise the whole turn about `about`,
    /// which holds a name of every angle, with a zero of the components'
    /// own added, which moves no bound and carries their refusal.
    fn undirected(self, none: T, about: T) -> T {
        if self.y.point_value().is_some() && self.x.point_value().is_some() {
            return none;
        }
        let window = (about - T::pi()).enclosure_hull(about + T::pi());
        debug_assert!(!window.is_poison(), "an enclosure's window is no poison");
        window + (self.y + self.x) * T::zero()
    }

    fn read_in_as(self, window: Window, row: impl Names, band: Band) -> T {
        // Poison first, as `near` reads it: a NaN or infinite component
        // names no direction, so it reads no angle rather than the chart's
        // `u_ref`, which is what a zero length reads.
        if !(geom_core::real::is_finite_length(self.y) && geom_core::real::is_finite_length(self.x))
        {
            return T::from_f64(f64::NAN);
        }
        let start = match window {
            Window::Angle | Window::Latitude => window.start(),
            // Read in the angle window, and renamed below.
            Window::Sheet => Window::Angle.start(),
        };
        // A direction of no length states its side too.
        let side = cut_side(row, self.y, self.x, start, band);
        if self.is_undirected() {
            // Each member of a box in band took the turned formula, about
            // `π`; the sheet renames it about its own centre, as it does
            // any read.
            let about = match (window, side) {
                (Window::Angle | Window::Latitude, Some(Sign::Zero)) => T::pi(),
                (Window::Angle | Window::Latitude | Window::Sheet, _) => window.centre(),
            };
            return self.undirected(T::zero(), about);
        }
        let read = azimuth_at(side, self.y, self.x);
        match window {
            Window::Angle | Window::Latitude => read,
            Window::Sheet => Period::angle().near(read, T::zero()),
        }
    }
}

/// **How far round the turn `theta` lies from `at`**, in `[0, π]`:
/// `atan2(|sin(θ − at)|, cos(θ − at))`. It takes no decision, and since
/// its first argument is never negative its read stays clear of
/// `atan2`'s cut, so an enclosure of `theta` about `at`'s antipode reads
/// as narrow as `theta` itself, near `π`.
pub fn separation<T: Real>(theta: T, at: T) -> T {
    let (s, c) = (theta - at).sin_cos();
    s.abs().atan2(c)
}

/// **The window a placed channel is named in**, and so the window its
/// angle is read in: each window carries its start, the reader takes its
/// cut there (`Azimuth::principal_in`), and the marks are read about its
/// centre. Every angle of a periodic chart is named in the angular
/// window, `(ANGLE_WINDOW_START, ANGLE_WINDOW_START + τ]`, but a sphere's
/// latitude is not an angle every value of which is the chart's: only
/// `[−π/2, π/2]` is (`chart_region` refuses an image past it as unbounded
/// in its sphere arm). Its window, `(LATITUDE_WINDOW_START,
/// LATITUDE_WINDOW_START + τ]`, holds every valid latitude, so each is
/// named as itself, and its cut sits at a generic angle past both
/// poles (`1 + π` beyond the north, `1 − π` beyond the south): the
/// meridian's placed polar angle, the parallel's `asin` and the
/// projected image's latitude, which is never moved, are one convention.
/// A spindle sheet's tube angle is closed on `[−v*, v*]`, `v* ≤ π`, so it
/// is named in `(−π, π]`, centred on zero: that window's cut meets the
/// sheet only at a horn's cusp, where the chart is singular.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    /// An angle of a periodic chart.
    Angle,
    /// A sphere's latitude.
    Latitude,
    /// A spindle sheet's tube angle, `(−π, π]`.
    Sheet,
}

/// Every window read by `azimuth_at` from its own start has that
/// start in `(−π, 0]`, which its two formulas need to cover
/// `(start, start + τ]`; a start moved outside it fails the build. The
/// sheet's window, whose start is `−π`, is read in the angle window and
/// renamed by whole turns ([`Azimuth::principal_in`]).
const _: () = {
    use core::f64::consts::PI;
    assert!(-PI < ANGLE_WINDOW_START && ANGLE_WINDOW_START <= 0.0);
    assert!(-PI < LATITUDE_WINDOW_START && LATITUDE_WINDOW_START <= 0.0);
};

impl Window {
    /// The window's open end, its cut: the one place its start is spelled.
    pub fn start<T: Real>(self) -> T {
        match self {
            Window::Angle => T::from_f64(ANGLE_WINDOW_START),
            Window::Latitude => T::from_f64(LATITUDE_WINDOW_START),
            Window::Sheet => -T::pi(),
        }
    }

    /// The window's centre, half a turn from its cut either way.
    pub fn centre<T: Real>(self) -> T {
        T::pi() + self.start()
    }

    /// The window's closed end, a whole turn past its start.
    pub fn end<T: Real>(self) -> T {
        self.centre::<T>() + T::pi()
    }
}

/// The angle of `(x, y)` (M5 S13, shared by every chart's derivation
/// since M6-3), by one of two formulas equal modulo a turn:
/// `atan2(y, x)`, its cut on the negative-`x` axis, or
/// `atan2(−y, −x) + π`, its cut on the positive-`x` axis.
///
/// Which one is `side`'s to say ([`cut_side`]), across the line through the
/// angles `start` and `start + π`, `start` in `(−π, 0]`: on the
/// side that holds angle `0`, the first; on the other, in band or
/// undecided, the second. So a direction decided on either side reads in
/// `(start, start + τ]`, and one in band in `[0, τ]` (`Azimuth::principal`'s
/// doc says what follows); the geom-brep README's C4
/// says why the windows' starts are generic angles.
///
/// A direction decided on one side of the line has a length, and its angle
/// says so ([`Real::direction_angle`]): the sine and cosine of the answer
/// are then the direction's own at a symbolic scalar. In band or undecided
/// it may have none, and the bare `atan2` stays.
fn azimuth_at<T: Real>(side: Option<Sign>, y: T, x: T) -> T {
    match side {
        Some(Sign::Positive) => y.direction_angle(x),
        Some(Sign::Negative) => (T::zero() - y).direction_angle(T::zero() - x) + T::pi(),
        Some(Sign::Zero) | None => (T::zero() - y).atan2(T::zero() - x) + T::pi(),
    }
}

/// The side of the cut line on which `(x, y)` lies ([`azimuth_at`]),
/// decided under `row` (`AzimuthCut::Chart` for a chart's read); `None`
/// undecided.
fn cut_side<T: Decide>(row: impl Names, y: T, x: T, start: T, band: Band) -> Option<Sign> {
    let (s, c) = start.sin_cos();
    decide(row, Margin::of(c * y - s * x), band).ok()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use geom_core::Real;

    use super::*;
    use geom_core::UnitVec3;

    /// **A poisoned direction names no angle**: a NaN or infinite
    /// component reads NaN through the principal read and through `near`
    /// alike, never the chart's `u_ref`, which is what a direction of no
    /// length reads (`0`).
    #[test]
    fn a_poisoned_direction_reads_no_angle() {
        let band = Band::least();
        for (y, x) in [
            (f64::NAN, 1.0),
            (0.0, f64::NAN),
            (f64::INFINITY, 1.0),
            (1.0, f64::NEG_INFINITY),
        ] {
            let az = Azimuth::of(y, x);
            assert!(az.principal(band).is_nan(), "({y}, {x}) principal");
            assert!(az.near(0.5).is_nan(), "({y}, {x}) near");
        }
        assert_eq!(
            Azimuth::of(0.0, 0.0).principal(band),
            0.0,
            "no length reads u_ref"
        );
    }

    /// **An angle's sine and cosine are the direction's own only where a
    /// side was decided**: over a box on one side of the window's line, and
    /// at a point past the band. Where the side changes inside the box, the
    /// length is in band, a member of the box has its length in band, or
    /// there is none, the expression stays the bare `atan2`, of which
    /// nothing is proven.
    #[test]
    fn an_angle_is_its_directions_only_where_its_side_is_decided() {
        use geom_core::sym::{SymBudget, with_session};
        use geom_core::{Expression, Interval, ParamSymbol, Sym};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 64,
        };
        // Whether `sin θ = y/ρ` and `cos θ = x/ρ` are proven of the angle.
        let own = |window: Window, y: [f64; 2], x: [f64; 2]| {
            let over = |key, [lo, hi]: [f64; 2]| {
                Sym::param_over(ParamSymbol::new(key), Interval::from_bounds(lo, hi), lo, hi)
            };
            with_session(budget, || {
                let (y, x) = (over(1, y), over(2, x));
                let rho = (x * x + y * y).sqrt();
                let (s, c) = Azimuth::of(y, x).principal_in(window, band).sin_cos();
                [s - y / rho, c - x / rho]
                    .map(|gap| gap.expression().and_then(Expression::proves_zero).is_some())
            })
            .0
        };
        for window in [Window::Angle, Window::Latitude] {
            let start = window.start::<f64>();
            for (off, decided) in [(0.4, true), (1.5, true), (-0.4, true), (0.0, false)] {
                let (s, c) = (start + off).sin_cos();
                for (w, length) in [(0.0, 1.0), (1e-3, 1.0), (1e-3, 50.0)] {
                    let about = |v: f64| [v * length - w, v * length + w];
                    assert_eq!(
                        own(window, about(s), about(c)),
                        [decided; 2],
                        "{window:?}, {off} past the cut, ±{w} at {length}"
                    );
                }
            }
        }
        for (y, x, what) in [
            ([0.6e-9; 2], [0.8e-9; 2], "a length in band"),
            ([0.0; 2], [0.0; 2], "no length"),
            ([-1e-3, 1e-3], [-1e-3, 1e-3], "a box about the origin"),
            ([0.0, 1.0], [0.0, 1.0], "a member at the origin"),
            ([1e-10, 1.0], [0.0, 1e-3], "a member of a length in band"),
        ] {
            assert_eq!(own(Window::Angle, y, x), [false; 2], "{what}");
        }
    }

    /// The two doors agree **bit for bit** with the formula
    /// `DESIGN.md`'s parameterization row and the two module headers
    /// state: `radial = u_ref·c + v_ref·s`,
    /// `tangential = u_ref·(−s) + v_ref·c`, `v_ref = axis × u_ref`,
    /// from one `sin_cos`.
    ///
    /// This is the row that makes the shared body safe to share. Every
    /// arm that used to spell the formula inline now reads it from
    /// here, so a "simplification" of these four lines — reassociating
    /// the sum, folding the scale in, computing `v_ref` differently —
    /// would move real geometry while looking like tidying. The
    /// comparison is written out longhand on purpose: it is an
    /// independent transcription of the documented formula, not a call
    /// back into the code under test.
    ///
    /// `Real::sin_cos` is named explicitly because on a bare `f64` the
    /// INHERENT `std` method wins over the trait one and the two differ
    /// by an ulp. Generic bodies only ever see the trait method; this
    /// row must too, or it measures the dispatch rather than the frame.
    ///
    /// **What it does not have to pin, and what it still does.**
    /// Exchanging the two across a typed boundary is E0308 since they
    /// became [`Radial`] and [`Tangential`], so the shape the module
    /// used to concede is gone from every site that passes or
    /// constructs them. A binding renamed at the destructure and
    /// unwrapped immediately still compiles (module docs), and THAT
    /// residue is what stays covered indirectly, downstream, by
    /// the derivative-vs-dual rows in
    /// `tests/curves/nurbs_differential.rs`, the hand-computed
    /// partials in `tests/surfaces/review_m2_pr1.rs` and the
    /// locus/periodicity property rows on each enum. Those suites are
    /// still this body's downstream evidence; they are no longer its
    /// only guard against a transposition.
    #[test]
    fn both_doors_are_bitwise_the_documented_formula() {
        let placed = crate::Frame::new(
            geom_core::Point3::origin(),
            Vec3::new(0.31, -0.72, 0.61),
            Vec3::new(0.83, 0.19, -0.52),
        );
        let (axis, u_ref) = (placed.axis(), placed.u_ref());
        let bits = |v: Vec3<f64>| (v.x.to_bits(), v.y.to_bits(), v.z.to_bits());

        for k in -400i32..400 {
            let u = f64::from(k) * 0.017_37;
            let (s, c) = Real::sin_cos(u);
            let v_ref = axis.cross(u_ref);

            let ((bs, bc), bv) = basis(&placed, u);
            assert_eq!(bs.to_bits(), s.to_bits(), "basis sin at {u}");
            assert_eq!(bc.to_bits(), c.to_bits(), "basis cos at {u}");
            assert_eq!(bits(bv), bits(v_ref), "basis v_ref at {u}");

            let f = frame(&placed, u);
            assert_eq!(
                bits(f.radial.0),
                bits(u_ref * c + v_ref * s),
                "radial at {u}"
            );
            assert_eq!(
                bits(f.tangential.0),
                bits(u_ref * (-s) + v_ref * c),
                "tangential at {u}"
            );
            assert_eq!(
                bits(placed.radial(u).get()),
                bits(UnitVec3::along(f.radial.0).get()),
                "Frame::radial at {u}"
            );
            assert_eq!(
                bits(placed.tangential(u).get()),
                bits(UnitVec3::along(f.tangential.0).get()),
                "Frame::tangential at {u}"
            );
            assert_eq!(
                bits(radial_of_legs(u_ref, v_ref, u)),
                bits(f.radial.0),
                "radial_of_legs at {u}"
            );
        }
    }

    /// **`near` is the window's read renamed, and narrow at both of its
    /// jumps.** At `f64` a read within half a turn of the reference is
    /// [`Azimuth::principal`]'s bit for bit, and a tie takes the upper
    /// copy. At `Interval` a direction astride the window's cut (angle
    /// `−1`), and one astride the reference's antipode, each read as
    /// narrow as the direction's own angle, where `atan2` across its cut
    /// or a floor of the gap reads a turn wide.
    #[test]
    fn near_is_the_windowed_read_renamed_and_narrow_at_both_jumps() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let band = Band::least();
        for k in -40i32..40 {
            let a = f64::from(k) * 0.157 + 0.01;
            let az = Azimuth::of(a.sin(), a.cos());
            let read = az.principal(band);
            let r = read + 0.3;
            assert_eq!(
                az.near(r).to_bits(),
                read.to_bits(),
                "k = 0 keeps the read at {a}"
            );
            let n = az.near(r + 4.0 * core::f64::consts::PI);
            assert!(
                (n - read - 4.0 * core::f64::consts::PI).abs() < 1e-12,
                "two turns up at {a}"
            );
        }
        assert_eq!(
            Azimuth::of(0.0, -1.0).near(0.0_f64),
            core::f64::consts::PI,
            "half a turn from 0 reads π, not −π"
        );
        assert_eq!(
            Azimuth::of(0.0, 0.0).near(-7.0_f64),
            -7.0,
            "no length reads the reference"
        );
        assert!(
            Azimuth::of(f64::NAN, 1.0).near(0.0).is_nan(),
            "a NaN direction names no angle"
        );
        assert!(
            Azimuth::of(1.0, f64::INFINITY).near(0.0).is_nan(),
            "nor an infinite one"
        );

        let width = |x: Interval| x.hi() - x.lo();
        let hair = Interval::from_bounds(-1e-9, 1e-9);
        let direction = |a: Interval| Azimuth::of(a.sin(), a.cos());
        for (angle, reference) in [
            (-1.0, -1.0),
            (-1.0, 2.0),
            (2.0, 2.0 - core::f64::consts::PI),
        ] {
            let a = Interval::from_f64(angle) + hair;
            let n = direction(a).near(Interval::from_f64(reference));
            assert!(
                width(n) < 1e-8,
                "angle {angle} about {reference}: width {}",
                width(n)
            );
            let want = angle
                + ((reference - angle) / core::f64::consts::TAU + 0.5).floor()
                    * core::f64::consts::TAU;
            assert!(
                n.lo() - 1e-8 <= want && want <= n.hi() + 1e-8,
                "angle {angle} about {reference}: {n:?} misses {want}"
            );
        }
    }

    /// The own read of each of 81 members of the box `y × x`, corners and
    /// middles among them.
    fn members(
        (y, x): ((f64, f64), (f64, f64)),
        window: Window,
        band: Band,
    ) -> Vec<(Azimuth<f64>, f64)> {
        let at = |(lo, hi): (f64, f64), k: u32| lo + (hi - lo) * f64::from(k) / 8.0;
        (0..81)
            .map(|k| Azimuth::of(at(y, k / 9), at(x, k % 9)))
            .map(|member| (member, member.principal_in(window, band)))
            .collect()
    }

    /// **An enclosure that reaches zero length past the band reads a name
    /// of every member's angle, and decides no cut side.** Boxes that reach
    /// zero about it, at a corner and along an edge, one of them a crest's
    /// (`x` exactly zero, `y` mostly positive), in each window: each
    /// sampled member's own read is in the box's, up to whole turns, and
    /// the box leaves the row undecided. Red where the box reads the `0` of
    /// a direction of no length, or says nothing.
    #[test]
    fn a_box_that_reaches_zero_length_holds_each_members_angle_and_is_undecided() {
        use geom_core::Interval;
        use geom_core::k_stats::detached;
        use geom_core::test_support::RawEnds as _;
        let band = Band::new(1e-9, 1e-7).unwrap();
        let tau = f64::tau();
        for (y, x) in [
            ((-0.044, 1.304), (0.0, 0.0)),
            ((-1.0, 1.0), (-1.0, 1.0)),
            ((0.0, 1.0), (0.0, 2.0)),
            ((-1.0, 0.0), (-2.0, 0.0)),
            ((-1.0, 1.0), (-3.0, 0.0)),
        ] {
            let of = |(lo, hi)| Interval::from_bounds(lo, hi);
            for window in [Window::Angle, Window::Latitude, Window::Sheet] {
                let (read, run) = detached(|| Azimuth::of(of(y), of(x)).principal_in(window, band));
                let what = format!("{y:?} × {x:?} in {window:?}: {read:?}");
                let left = &run.recorded().escalations;
                assert!(run.recorded().verdicts.is_empty(), "{what}: decided");
                assert_eq!(left.len(), 1, "{what}: undecided, once");
                assert_eq!(left[0].predicate(), AzimuthCut::Chart.erased(), "{what}");
                assert!(read.is_certified(), "{what}: certified");
                assert!(read.hi() - read.lo() < tau + 1e-12, "{what}: one turn");
                for (member, own) in members((y, x), window, band) {
                    assert!(
                        [-tau, 0.0, tau]
                            .iter()
                            .any(|turn| read.lo() <= own + turn && own + turn <= read.hi()),
                        "{what}: misses {member:?} at {own}"
                    );
                }
            }
        }
    }

    /// **A box in band about no length holds each member's own read**, and
    /// states what each of them states: the cut line, zero, the exact zero
    /// direction among them at a point of either scalar, which reads `0`.
    /// Red where such a box reads its window, which passes over a member
    /// that the turned formula reads past the window's end (`y = 0`, `x`
    /// positive, at `τ`).
    #[test]
    fn a_box_in_band_about_no_length_holds_each_members_own_read_and_record() {
        use geom_core::Interval;
        use geom_core::k_stats::{Detached, detached};
        use geom_core::test_support::RawEnds as _;
        let band = Band::new(1e-9, 1e-7).unwrap();
        let on_the_line = |run: &Detached, what: &str| {
            let run = run.recorded();
            assert!(run.escalations.is_empty(), "{what}: undecided");
            let mut said = run.verdicts.iter().map(|v| (v.predicate, v.sign));
            assert!(
                said.all(|v| v == (AzimuthCut::Chart.erased(), Sign::Zero)),
                "{what}"
            );
            run.verdicts.len()
        };
        let zero = Interval::from_f64(0.0);
        let h = 2e-10;
        for window in [Window::Angle, Window::Latitude, Window::Sheet] {
            let (read, run) = detached(|| Azimuth::of(0.0, 0.0).principal_in(window, band));
            assert_eq!(read.to_bits(), 0.0_f64.to_bits(), "{window:?}");
            assert_eq!(on_the_line(&run, "a point"), 1);
            let (read, run) = detached(|| Azimuth::of(zero, zero).principal_in(window, band));
            assert_eq!((read.lo(), read.hi()), (0.0, 0.0), "{window:?}");
            assert_eq!(on_the_line(&run, "a point at Interval"), 1);
            for (y, x) in [
                ((-h, h), (-h, h)),
                ((0.0, h), (0.0, h)),
                ((-h, 0.0), (0.0, h)),
                ((-h, h), (-h, 0.0)),
                ((0.0, 0.0), (-h, h)),
            ] {
                let of = |(lo, hi)| Interval::from_bounds(lo, hi);
                let (read, run) = detached(|| Azimuth::of(of(y), of(x)).principal_in(window, band));
                let what = format!("{y:?} × {x:?} in {window:?}: {read:?}");
                assert_eq!(on_the_line(&run, &what), 1, "{what}");
                assert!(read.hi() - read.lo() < f64::tau() + 1e-12, "{what}: a turn");
                let (all, run) = detached(|| members((y, x), window, band));
                assert_eq!(on_the_line(&run, &what), all.len(), "{what}: its members");
                for (member, own) in all {
                    assert!(
                        read.lo() <= own && own <= read.hi(),
                        "{what}: misses {member:?} at {own}"
                    );
                }
            }
        }
    }

    /// **A point direction whose length underflows still reads its
    /// angle**: only an exact zero reads the reference. At `f64` and at
    /// `Interval` point inputs, `(y, x)` of `(0, 1e-200)`, `(0, −1e-200)`
    /// and `(1e-170, −1e-170)` read `0`, `π` and `3π/4` near `2`.
    #[test]
    fn an_underflowing_point_direction_reads_its_angle() {
        use core::f64::consts::PI;
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        for (y, x, want) in [
            (0.0, 1e-200, 0.0),
            (0.0, -1e-200, PI),
            (1e-170, -1e-170, 0.75 * PI),
        ] {
            let got = Azimuth::of(y, x).near(2.0_f64);
            assert!(
                (got - want).abs() < 1e-12,
                "f64 ({y}, {x}): {got}, not {want}"
            );
            let iv = Azimuth::of(Interval::from_f64(y), Interval::from_f64(x))
                .near(Interval::from_f64(2.0));
            assert!(
                iv.lo() - 1e-12 <= want && want <= iv.hi() + 1e-12 && iv.hi() - iv.lo() < 1e-12,
                "Interval ({y}, {x}): {iv:?}, not about {want}"
            );
        }
        assert_eq!(
            Azimuth::of(-0.0, 0.0).near(2.0_f64),
            2.0,
            "an exact zero reads the reference"
        );
    }

    /// **`separation` is the distance round the turn, narrow at the
    /// antipode.** At `f64` it is `|θ − at|` reduced into `[0, π]`; at
    /// `Interval` an enclosure astride `at + π` (where `|sin|`'s lower end
    /// is exactly `0` and the cosine negative) reads near `π`, not over
    /// `[0, π]`.
    #[test]
    fn separation_is_the_distance_round_the_turn_and_narrow_at_the_antipode() {
        use core::f64::consts::{PI, TAU};
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        for (theta, at, want) in [
            (0.3, 0.1, 0.2),
            (0.1, 0.3, 0.2),
            (3.0, -3.0, TAU - 6.0),
            (7.0, 0.5, 6.5 - TAU),
        ] {
            let want: f64 = want;
            let got = separation(theta, at);
            assert!(
                (got - want.abs()).abs() < 1e-12,
                "separation({theta}, {at}) = {got}"
            );
        }
        assert!((separation(PI, 0.0_f64) - PI).abs() < 1e-15, "the antipode");
        let at = Interval::from_f64(0.4);
        let theta = at + Interval::pi() + Interval::from_bounds(-1e-9, 1e-9);
        let s = separation(theta, at);
        assert!(
            s.lo() > PI - 1e-8 && s.hi() <= PI + 1e-12,
            "astride the antipode: {s:?}"
        );
    }

    /// CERT-N2 R1 reviewer probe, adopted with its **expectation
    /// updated by the fix pass**, which is the record of what moved.
    /// As the reviewer wrote it the row asserted that a transposition
    /// still COMPILES — true then, because both fields were `Vec3<T>`,
    /// and the falsification of the claim that they could not be
    /// exchanged. Since [`Radial`] and [`Tangential`] are distinct
    /// types the struct-literal swap no longer compiles at all (the
    /// two arms of it are E0308 in both directions, which is why they
    /// cannot be written here). What SURVIVES the newtypes is the
    /// half the module docs now name out loud: a destructure that
    /// renames the fields and unwraps them on the spot still compiles,
    /// because after `.0` both are vectors again.
    #[test]
    fn probe_the_renaming_destructure_is_the_residue_the_types_do_not_close() {
        let axis = Vec3::new(0.0, 0.0, 1.0);
        let u_ref = Vec3::new(1.0, 0.0, 0.0);
        let f = frame(
            &crate::Frame::new(geom_core::Point3::origin(), axis, u_ref),
            0.3f64,
        );
        let AzimuthFrame {
            radial: tangential,
            tangential: radial,
        } = frame(
            &crate::Frame::new(geom_core::Point3::origin(), axis, u_ref),
            0.3f64,
        );
        assert_eq!(radial.0.x, f.tangential.0.x);
        assert_eq!(tangential.0.x, f.radial.0.x);
    }

    /// **A quarter turn rotates exactly, and `about` names the angle on
    /// its branch**: `Quarter(m).rotate` is `R(−m·π/2)`, each output
    /// component bit for bit an input component or its negation; `angle`
    /// is `m·π/2`; and `about` answers the direction's angle (its `cos` and
    /// `sin` recover the direction) within half a turn of the centre, for
    /// every direction off the centre's antipode, at every centre in
    /// `−4..8`.
    /// **`about_middle` reads an enclosed direction within a quarter turn
    /// of its middle, or not at all**: a box clear of the origin in the
    /// half-plane its middle faces reads an enclosure holding every
    /// sampled direction of the box, narrower than half a turn, and one
    /// reaching across the origin, or clear of it but past that half-plane
    /// (`x ∈ [−1, 0.2]`, `y ∈ [0.1, 1]`, whose corner `(0.2, 0.1)` lies
    /// behind its middle), reads none — where `atan2` over its cut would
    /// give a certified full turn. Red if
    /// the half-plane goes unasked.
    #[test]
    fn about_middle_reads_within_a_quarter_turn_of_the_middle_or_not_at_all() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let az = |(x0, x1): (f64, f64), (y0, y1): (f64, f64)| {
            Azimuth::of(Interval::from_bounds(y0, y1), Interval::from_bounds(x0, x1))
        };
        for (x, y) in [
            ((0.5, 0.7), (0.1, 0.4)),
            ((-0.9, -0.2), (-0.3, 0.3)),
            ((-0.2, 0.3), (0.6, 0.9)),
        ] {
            let read = az(x, y).about_middle();
            assert!(read.is_some(), "{x:?} {y:?}: a box in one half-plane reads");
            let Some(got) = read else { continue };
            assert!(
                got.hi() - got.lo() < core::f64::consts::PI,
                "{x:?} {y:?}: {got:?}"
            );
            for i in 0..=8 {
                for j in 0..=8 {
                    let px = x.0 + (x.1 - x.0) * f64::from(i) / 8.0;
                    let py = y.0 + (y.1 - y.0) * f64::from(j) / 8.0;
                    let a = py.atan2(px);
                    let k = ((got.lo() + got.hi()) / 2.0 - a) / core::f64::consts::TAU;
                    let a = a + k.round() * core::f64::consts::TAU;
                    assert!(
                        got.lo() <= a && a <= got.hi(),
                        "{x:?} {y:?}: {a} in {got:?}"
                    );
                }
            }
        }
        for (x, y) in [
            ((-1.0, 1.0), (-0.1, 1.0)),
            ((-1.0, 1.0), (-1.0, 1.0)),
            ((-1.0, 0.2), (0.1, 1.0)),
            ((-1.0, -0.5), (-0.1, 0.1)),
        ] {
            let got = az(x, y).about_middle();
            if (x, y) == ((-1.0, -0.5), (-0.1, 0.1)) {
                assert!(got.is_some(), "behind the origin, off it: {got:?}");
            } else {
                assert!(got.is_none(), "{x:?} {y:?}: past the half-plane: {got:?}");
            }
        }
    }

    #[test]
    fn a_quarter_rotates_exactly_and_about_names_the_angle_on_its_branch() {
        use core::f64::consts::{FRAC_PI_2, PI};
        for m in -4..8 {
            let q = Quarter(m);
            let theta = f64::from(m) * FRAC_PI_2;
            assert_eq!(q.angle::<f64>(), theta, "m {m}: the angle");
            for i in 0..64 {
                let a = -3.1 + 0.1 * f64::from(i);
                let (x, y) = (1.3 * a.cos(), 1.3 * a.sin());
                let (rx, ry) = q.rotate(x, y);
                let (c, s) = (theta.cos(), theta.sin());
                assert!(
                    (rx - (c * x + s * y)).abs() < 1e-15 && (ry - (c * y - s * x)).abs() < 1e-15,
                    "m {m}: R(−θ)·({x}, {y}) is ({rx}, {ry})"
                );
                let exact = |r: f64| [x, -x, y, -y].iter().any(|&v| v.to_bits() == r.to_bits());
                assert!(
                    exact(rx) && exact(ry),
                    "m {m}: the rotation is a swap and sign flips"
                );
                // Off the antipode, where the branch's cut lies.
                let off = (a - theta + PI).rem_euclid(core::f64::consts::TAU);
                if !(1e-6..=core::f64::consts::TAU - 1e-6).contains(&off) {
                    continue;
                }
                let u = Azimuth::of(y, x).about(q);
                assert!(
                    (u - theta).abs() < PI + 1e-12,
                    "m {m}: {u} is not within half a turn of {theta}"
                );
                assert!(
                    (1.3 * u.cos() - x).abs() < 1e-12 && (1.3 * u.sin() - y).abs() < 1e-12,
                    "m {m}: {u} is not the angle of ({x}, {y})"
                );
            }
        }
    }
}
