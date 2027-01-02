//! The sizing vocabulary: one home for "how fine should this be".
//!
//! # Three quantities, one word each — and one that is not a quantity
//!
//! Every sizing question in this crate is one of three things, and
//! this module fixes the word for each so a reader never has to open a
//! function to learn which kind it answers. The fourth item below is
//! not one of them and does not join the rule: [`Eps`] is the run's ε
//! carried as a BAND, it sizes nothing, and it lives here because
//! [`SizingTols`] carries it beside δ. Its own vocabulary
//! rule is a different one — named operations, stated at the type.
//!
//! - a **target** — the metres of deviation a schedule aims at. It is
//!   δ itself ([`SizingTols::delta`]), spent through the lane's own
//!   worst-triangle theorem (`crates/mesh/README.md` `[mesh.sizing]`).
//!   The edge chords, the cylinder, cone, sphere, spheroid and torus
//!   lanes take the coarsest step whose worst admissible triangle lands
//!   at δ. The
//!   NURBS lane spends its `nurbs_cert::LATTICE_SHARE` of δ on its
//!   lattice (its sliver lands at δ, its lattice cells at an eighth of
//!   it). The chart lane's analytic arms size at δ from their charts'
//!   cell bounds, a first guess its certificate corrects
//!   (`crate::correction`); a cylinder or cone face it walks
//!   (`crate::ruled_walk`) lands at δ by the theorems at
//!   [`sagitta_step`] and [`cone_grid_step`].
//! - a **step** — an increment in a *parameter* (a curve parameter, a
//!   chart angle, a UV coordinate), always `f64`. Steps come from a
//!   closed-form deviation bound: [`sagitta_step`] and [`ellipse_step`]
//!   here, [`curvature_step`] for a second-derivative bound,
//!   [`torus_grid_steps`] for the torus chart, and
//!   [`crate::nurbs_cert::NurbsFaceBound::split_steps`] for a certified
//!   NURBS patch. A step is its theorem's and nothing else: a vacuous
//!   one is `+∞`.
//! - a **count** — how many chords or grid divisions a span is cut
//!   into, always `usize`. Every count in the crate is
//!   [`ceil_count`]`(span, step)`, or [`turn_count`]`(span, step)` where
//!   the span is an angle and no piece may be wider than
//!   [`MAX_ANGULAR_TURNS`] of a turn, or a rule applied to one
//!   (`trimmed::repeat_columns` takes the least count that clears the
//!   pole guard, and `chart_table::AnalyticRow::lattice_rows` floors a
//!   strip on one meridian at one row; each doc says why).
//!   Which door a count enters by: [`ceil_count`] for a window that is a
//!   length (a NURBS parameter, a slant); [`turn_count`] for one that is
//!   an angle by its carrier (a circle's, an ellipse's or a spiric's
//!   parameter); `chart_table::AnalyticRow::axis_count` for a chart
//!   axis, whose row says whether it is an angle; and
//!   `chords::axis_count` for a chord side's per-piece ask, an `f64`
//!   that admits `∞`, over widths its face's row gave.
//!
//! **The rule, in one sentence:** *"step" names an `f64` increment and
//! nothing else; a `usize` count is never called a step, and neither is
//! a sample count.* A new rule that produces one of the three
//! quantities says which one by its name, or it is misnamed. It
//! binds the PROSE as well as
//! the identifiers — a rename that leaves a doc sentence calling a
//! count a step has not landed.
//!
//! **Scope, and what enforces it.** The rule is this crate's. No
//! violation of it is known outside the crate: the three integer
//! constants elsewhere whose names carry "steps" — `bvh`'s
//! `ITEM_WIDEN_STEPS` and `HULL_WIDEN_STEPS`, and `geom-brep`'s
//! `SSI_MAX_STEPS` — each count a step actually taken (ULP widenings,
//! marching iterations) rather than a sampling density, which is the
//! shape this rule forbids. No sweep has read the whole tree for that
//! shape, so read it as no KNOWN violation, not a checked absence.
//! Nothing mechanical enforces either half today — the
//! guard this wants is a gate in `scripts/gates/` in the shape of
//! `mesh-eps-reads.sh`, which walks `crates/mesh/src`'s production
//! code for ε reads. **The shape exists; nobody has written this
//! rule's gate in it.** Until someone does, the rule is held by
//! review, which is a weaker thing than the sentence above sounds.
//!
//! The one deliberate second spelling is `tess_meter::divisions`, in
//! the consumer half of the budget meter: a different cargo root, so
//! it cannot share this import, and it answers in `f64` and refuses
//! nothing because it sizes nothing. Its own docs state the
//! divergences from [`ceil_count`]; the different word is the tell
//! that it is a different function.
//!
//! # Where the policy is
//!
//! The policy is `crates/mesh/README.md` `[mesh.sizing]`: each lane
//! sizes at the coarsest step its own theorem grants, with no safety
//! factor. Each theorem is stated at its step function and pinned by
//! a test beside it — [`sagitta_step`] and [`curvature_step`] for an
//! edge chord and a cylinder face's columns, [`cone_grid_step`],
//! [`sphere_grid_steps`], [`spheroid_grid_steps`], [`torus_grid_steps`], and
//! `nurbs_cert::LATTICE_SHARE` for the NURBS lane's sliver, whose share
//! of δ is a typed choice nothing has measured as the coarsest
//! (`work/tesslane/the-nurbs-lattice-share-is-not-chosen-by-measurement.md`).
//! A triangle beside a trim chord has no theorem on any chart: the
//! chart lane sizes at δ all the same and adds a point where one reads
//! over δ (`crate::correction`). A cylinder or cone face whose lift is
//! two rows is walked (`crate::ruled_walk`) at δ, by the theorems at
//! [`sagitta_step`] and [`cone_grid_step`].
//!
//! **One sizing question has a separate ratified answer**:
//! `docs/TESS-BUDGET.md`'s *split schedule's aspect policy*
//! (2026-08-16, PR #568) rules the NURBS split schedule's 3-D aspect
//! cap at A = 16, scoped to `nurbs_cert`'s per-cell step derivation.

use crate::types::TessellateError;
use geom_core::{Band, Tol};

/// **The kernel ε, carried as a band with two named operations —
/// this crate's whole ε vocabulary.**
///
/// The band is a length in metres, in a private field, and the three
/// methods below are the only operations on it — so **a `mesh` read of
/// ε through this type is one of the three or it does not compile**,
/// and each call carries `// eps-read: CLASS — WHY` where it stands
/// (`scripts/gates/mesh-eps-reads.sh`).
///
/// **The bound of that claim.** ε also reaches `mesh` as
/// [`SizingTols::band`] — props' `Band`, ε AND K, minted from the same
/// `Tol` — and every decision against it is a door's, not this crate's
/// arithmetic: `mesh` hands it to `topo`'s domain read
/// (`trimmed::face_domain`), to
/// `geom_brep::chart_singularity::vertex_at_singular_point`, and to
/// `geom_core::RigidMotion::gram_schmidt` for the planar lane's frame
/// (`planar::chart_frame`). The gate marks a read of the band's edges
/// as raw numbers (`Band::zero`, `Band::escalate`) in this crate; it
/// does not see the band handed to a door. What sees the band's
/// decisions is K: each door records
/// under its funnel name, and `tests/route_rows.rs` pins every corpus
/// body's K stream, so a decision added, removed or moved changes a
/// pinned digest. A decision spelled against the band in this crate
/// without a door would record nothing there; the field's doc is the
/// obligation.
///
/// **The scalar is not sealed in, and the honest bound is narrower
/// than "no way back".** [`Display`](core::fmt::Display) emits a
/// round-trippable decimal, so `eps.to_string().parse::<f64>()`
/// recovers the band; a `Debug` derive would do the same, which is
/// why this type carries none. What actually holds is the second
/// mechanism, not the first: **every such spelling has to NAME the
/// band at its call site**, where review reads it. The type makes the
/// bare read inconvenient and unnatural; the gate's markers make the
/// reads it can see visible. Neither alone is the claim.
///
/// # The operation, and its band edge
///
/// | operation | true when | edge |
/// |---|---|---|
/// | [`dominates`](Eps::dominates)`(x)` | `x < band` | band excluded |
/// | [`pad`](Eps::pad)`(b)` | — | `b + band`, widening UP |
/// | [`digest`](Eps::digest)`()` | — | the band's bits, no edge |
///
/// # The seam
///
/// The band is minted once, at the [`Tol`] seam ([`Eps::at`]) — the
/// only place in this crate that reads `Tol::eps()`. Issue 741 is
/// ε's CONFIGURATION surface and may give `geom-core` an ε type of
/// its own; if it later carries these same operations, this newtype
/// collapses onto it and the seam that has to move is [`Eps::at`]
/// alone.
///
/// # Why it lives in `sizing`, where nothing reads it
///
/// Its consumer is [`crate::trimmed`]'s deviation probe; this module reads ε
/// in none of its own rules and says so at [`SizingTols`]. It is here
/// because **the band arrives as part of the call's tolerance bundle**
/// — `SizingTols` is the struct that carries δ and ε together, and a
/// type whose whole job is to be one field of it belongs beside it.
///
/// **Only `Clone` and `Copy` are derived**, and they are load-bearing:
/// the band is threaded by value through several signatures. `Debug` is
/// absent for the reason the header gives.
#[derive(Clone, Copy)]
pub(crate) struct Eps(f64);

impl Eps {
    /// The run's committed ε, as a band. The crate's ONE read of
    /// `Tol::eps()`: `scripts/gates/mesh-eps-reads.sh` holds exactly one
    /// read marked `seam`, so a second raw read reds it.
    pub(crate) fn at(tol: Tol) -> Self {
        // eps-read: seam — the band's one mint, off the run's `Tol`
        Self(tol.eps())
    }

    /// A chosen band, for a row that fixes ε rather than taking the
    /// run's. Test-only on purpose: in shipped code [`Eps::at`] is the
    /// only constructor, so ε cannot enter `mesh` except through the
    /// witness.
    #[cfg(test)]
    pub(crate) fn exactly(band: f64) -> Self {
        Self(band)
    }

    /// **The band DOMINATES `scaled`**: a quantity already converted
    /// to metres is small enough beside it to be float noise. Band
    /// excluded, so a zero band dominates nothing; false on a NaN.
    ///
    /// **D2 addendum row 1**, for its caller, `tessellate::tie_chains_apart`,
    /// which reads the body's
    /// own coordinates: the gap between two edges' chord points, point for
    /// point, to ask whether two chains lie on each other (a tie) or apart
    /// (two arcs of one circle). It reads only after the join's census has
    /// refused a side, and it chooses between a typed refusal
    /// (`TieChainsApart`) and a panic, never whether a mesh is returned or
    /// what it holds. It disposes of no body's state, so this
    /// operation has no deviation to record.
    pub(crate) fn dominates(self, scaled: f64) -> bool {
        scaled < self.0
    }

    /// **The band PADS `bound`**: `bound` widened by one band,
    /// UPWARD — the conservative direction for a bound that will
    /// divide.
    ///
    /// No D2-addendum row: the caller ([`crate::trimmed`]'s deviation
    /// probe) disposes of no state. It publishes a measurement, and
    /// this widening is why f64 evaluation rounding on a wall
    /// certifying at ~5e-17 does not read as a violation.
    pub(crate) fn pad(self, bound: f64) -> f64 {
        bound + self.0
    }

    /// **The band's bits, for a key**: the patch memo (`crate::memo`)
    /// folds them so a tolerance change misses every memoised face. Not
    /// a decision: nothing compares them but a key's byte equality.
    pub(crate) fn digest(self) -> u64 {
        self.0.to_bits()
    }
}

impl core::fmt::Display for Eps {
    /// The band's own metres, for an assertion message — which is
    /// what it exists for, and NOT a claim that the value cannot get
    /// out: `f64`'s `Display` round-trips, so this is a door and not a
    /// wall. It is an acceptable one because a caller walking back
    /// through it has to name the band to do so (see the type's
    /// header).
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(f)
    }
}

/// The call's tolerance bundle: δ (the promise, and every lane's
/// sizing target) and the run's kernel ε — fetched once by [`fn@crate::tessellate`] and
/// carried here, never re-read from `Tolerance`.
///
/// # What ε may and may not do here
///
/// **No sizing function takes it as an argument**: in this module ε
/// appears only on the field below and inside [`Eps::at`], the seam
/// that mints the band, and no step or grid rule in the crate has it
/// in its signature.
///
/// **No consumer SNAPS a value** (the loop-closure snap that did is
/// gone, S22). What a read does instead — refuse a face, report into a
/// `debug_assert`, classify a vertex, scale a measurement — **is
/// stated at the read**, in its `// eps-read:` marker. This doc holds
/// neither a roster of the reads nor a partition of their kinds: a
/// list here went stale, and the markers are where the reads are.
///
/// A CLASSIFYING read through the band makes *"ε cannot move an
/// emitted coordinate"* FALSE as stated: whether a vertex is a chart's
/// singular point (`chart_table::AnalyticRow::is_singular`, through
/// `vertex_at_singular_point`) chooses between two polygons and, on a
/// ruled face, between the walk and the lattice. **Nothing in the tree
/// flips one, and whether anything COULD is not established** (a STEP
/// import is the plausible route in). The dependence is structural and
/// UNEXERCISED, which is not the same as absent, and it is why *"mesh
/// structure is a function of (body, δ)"* is a statement about the tree
/// rather than a theorem.
///
/// A read can also be no bar at all: [`crate::trimmed`]'s deviation
/// probe computes `d / (bound + eps)`, so ε moves the `worst_ratio` it
/// publishes at **every** call, monotonically. No mesh coordinate
/// moves; a reported number does.
///
/// **Where the reads are is not written down here** — each carries
/// `// eps-read: CLASS — WHY` at its site, and
/// `scripts/gates/mesh-eps-reads.sh` reds on one that lands unmarked. A
/// list here could not, and one here was short by a read for two
/// milestones. One place holds ε's bits without deciding anything: the
/// patch memo's key (`crate::memo`) folds them, through
/// [`Eps::digest`], so a tolerance change misses every memoised face;
/// its marker's class is `digest`.
/// **What KIND each read is, the type now carries**: every ε read in
/// this crate is one of [`Eps`]'s operations, so another read
/// picks a name or adds a method rather than spelling its own band
/// arithmetic — the D2-addendum row-0 answer to the class.
pub(crate) struct SizingTols {
    /// The chordal tolerance δ.
    pub delta: f64,
    /// The kernel ε, as a band. No sizing rule takes it; see above for
    /// what its reads may do, [`Eps`] for the one they are spelled
    /// with, and their `// eps-read:` markers for where they are.
    pub eps: Eps,
    /// The linear decision band props classifies with, minted from
    /// the same [`Tol`] as `eps` at operation entry (the calling
    /// convention `Band::linear` prescribes). This field is consumed by
    /// four sites — the chart lane's singular vertices
    /// (`crate::chart_table::AnalyticRow::is_singular`) and its walk's
    /// apex read (`trimmed::walkable`), both of which hand it to
    /// `geom_brep::chart_singularity::vertex_at_singular_point`, a
    /// face's domain read by its route (`tessellate::route_of`, which
    /// hands it to `topo::Body::face_lift`), and the planar lane's frame
    /// (`planar::chart_frame`, which hands it to
    /// `geom_core::RigidMotion::gram_schmidt`) — and by no rule of this
    /// crate's own: each decision is the door's, recorded under its K
    /// funnel name (`tests/route_rows.rs` pins the streams). Not an ε
    /// read of this crate, and the ε-read gate does not mark it as
    /// one.
    pub band: Band,
}

/// The fewest pieces a whole turn is cut into, `N`. **Structural**: the
/// angular cap is derived from it ([`MAX_ANGULAR_TURNS`]).
const PIECES_PER_TURN: f64 = 8.0;

/// **The widest piece of an angular window, in turns**: `(N + 1)/N²`
/// with `N` = [`PIECES_PER_TURN`], 9/64 of a turn. **Structural.** It is
/// applied once, in [`turn_step`], which reads the turn from its home
/// (`geom_core::period::Period::angle`); `turn_step(+∞)` is the cap in
/// radians.
///
/// A whole turn is then at least `N` pieces however its edges divide it
/// (`turn/cap = N²/(N + 1)` lies in `(N − 1, N)`, and the sum of the
/// ceilings is at least the ceiling of the sum). What the code assumes
/// of that and does not test is three or more pieces a turn, so that a
/// torus face's copies of one vertex a `v` period apart have rows
/// between them (`trimmed::repeat_columns` searches its columns, not its
/// rows). The sites, and what each needs, are
/// `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`'s.
///
/// **Why this width.** With `x = (turn/N)/cap` in `((N − 1)/N, 1)`, a
/// window of `k` `N`ths of a turn is `k·x` pieces: `k(1 − x)` under its
/// count's edge `k` and `1 − k(1 − x)` over the edge below. Balancing
/// the tightest of each, `1 − x = N·x − (N − 1)`, gives `x = N/(N + 1)`
/// and every margin at least `1/(N + 1)` of a piece, for windows up to
/// a whole turn (`k ≤ N`; `N + 1` `N`ths of a turn is `N` pieces
/// exactly). A NURBS parameter is not an angle, and its counts take no
/// cap.
const MAX_ANGULAR_TURNS: f64 = (PIECES_PER_TURN + 1.0) / (PIECES_PER_TURN * PIECES_PER_TURN);

/// Sanity cap on any single count, and on the points of one spline lattice
/// ([`capped_product`]): a δ small enough to exceed it would allocate
/// gigabytes before failing anywhere else. **Structural.**
const MAX_COUNT: f64 = 16_777_216.0; // 2^24

/// The per-chord angular step for sagitta ≤ `target` on a circle of
/// radius `rho`: [`sagitta`] inverted in the chord's angle, read in
/// its half-angle form `4·asin(√(target/2ρ))` (a chord subtending `φ`
/// sags `ρ·(1 − cos(φ/2)) = 2ρ·sin²(φ/4)`), which cancels nothing at a
/// small `target/ρ`. Up to a whole turn at `target = 2ρ`, and `+∞` past
/// it, where no chord of the circle sags past `target`. A NaN input is a
/// NaN step, which [`turn_count`] refuses.
///
/// # Two theorems, one step
///
/// **An edge chord.** A chord of a circle of radius ρ subtending φ
/// deviates from it by exactly the sagitta `2ρ·sin²(φ/4)`, so at
/// `target = δ` the chord's worst point lands at δ
/// (`edge_chord_steps_meet_the_bound_with_equality`).
///
/// **A walked cylinder face** (`crate::ruled_walk`), radius r. Its
/// triangles join its two rim rows in order of azimuth, and each spans
/// at most one chord of one row in azimuth (`ruled_walk`'s module docs;
/// held by `ruled_walk::tests::the_walk_covers_the_face_once_within_one_chord`).
/// A triangle whose corners lie on rulings within an azimuth range `Δu`
/// lies in the hull of the cylinder between the range's two end rulings,
/// whose projection is the circular segment of that chord, so its
/// certificate, its widest chord's sagitta, is at most `2r·sin²(Δu/4)`
/// (`cylinder_rim_triangle_lands_at_delta`). A point on a side
/// lies on that side's ruling, a segment of the triangle it divides, so
/// the triangles it fans lie in that triangle's plane. Rims chorded at
/// this step (`chords::tighten` at the walked face's δ) land the worst
/// walked triangle, a rim chord's, at δ.
pub(crate) fn sagitta_step(target: f64, rho: f64) -> f64 {
    let sin = (target / (2.0 * rho)).sqrt();
    if sin > 1.0 {
        f64::INFINITY
    } else {
        4.0 * geom_core::Real::asin(sin)
    }
}

/// **The sagitta of a chord of a circle of radius `rho`**, from the
/// chord's half-length `half` and its distance `apothem` from the
/// centre: `ρ − apothem`, read in its distance form
/// `half² / (ρ + apothem)` (the two agree where `half² + apothem² = ρ²`),
/// whose terms are all of one sign, so nothing cancels where a chord's
/// sag is small beside `ρ`, and nothing amplifies a rounded `half` where
/// the chord is near a diameter. [`sagitta_step`] is its inverse in the
/// chord's angle: a chord subtending `φ` has half-length `ρ·sin(φ/2)`
/// and apothem `ρ·cos(φ/2)`, and sags `2ρ·sin²(φ/4)`.
pub(crate) fn sagitta(rho: f64, half: f64, apothem: f64) -> f64 {
    half.powi(2) / (rho + apothem)
}

/// **A circular arc's sagitta**: the greatest distance of an arc of radius
/// `rho` spanning `span` (at most half a turn) from its chord,
/// `ρ·(1 − cos(span/2))`, read in its half-angle form `2ρ·sin²(span/4)`,
/// which cancels nothing at a small span: the forward reading of
/// [`sagitta_step`].
pub(crate) fn circle_sagitta(rho: f64, span: f64) -> f64 {
    2.0 * rho * geom_core::Real::sin(0.25 * span).powi(2)
}

/// The parameter step for chord deviation ≤ `target` against a
/// second-derivative bound `m = sup‖C″‖` over the step: the standard
/// C² secant bound `deviation ≤ h²·m/8` inverted.
pub(crate) fn curvature_step(target: f64, m: f64) -> f64 {
    (8.0 * target / m).sqrt()
}

/// The per-chord parameter step for chord deviation ≤ `target` on an
/// ellipse. Below, `major` and `minor`
/// name the larger and the smaller semi-axis, in either stored order
/// ([`geom::Ellipse::semi_axes_by_size`]).
///
/// Certified-conservative from [`curvature_step`]: over a parameter
/// span φ the arc length is `L ≤ major·φ` (`|dP/dθ| ≤ major`) and the
/// ellipse's maximum curvature is `κ_max = major/minor²` (at the major
/// vertices), so the effective second-derivative bound is
/// `R_eff = major·(major/minor)²`. Coarser than the circle's exact
/// sagitta near `major = minor` — conservative is the promised
/// direction.
pub(crate) fn ellipse_step(target: f64, ellipse: &geom::Ellipse<f64>) -> f64 {
    let (major, minor) = ellipse.semi_axes_by_size();
    let r_eff = major * (major / minor) * (major / minor);
    curvature_step(target, r_eff)
}

/// The per-chord parameter step for chord deviation ≤ `target` on a
/// spiric `Curve3::Spiric { ring, offset: d, .. }` (its torus's ring
/// `(R, r)`).
///
/// Certified-conservative from [`curvature_step`] with
/// [`geom::spiric_curvature_sup`], the one spelling of the kind's
/// closed-form `sup|C″|`. Plain `f64` like [`ellipse_step`] — a sizing quantity,
/// conservative by the bound's slack rather than by rounding. An
/// off-regime carrier's bound is no finite positive: a NaN bound is a
/// NaN step, which [`turn_count`] refuses `StepNotPositive`, and an
/// infinite one a step of `+0`, which it refuses `ResolutionOverflow`.
/// Certification refuses such a carrier before a mesh is asked for.
pub(crate) fn spiric_step(target: f64, major: f64, minor: f64, offset: f64) -> f64 {
    curvature_step(target, geom::spiric_curvature_sup(major, minor, offset))
}

/// The cone chart's azimuth grid step for a face whose largest radius
/// is `rho_max`.
///
/// # The theorem
///
/// [`crate::cert::cert_cone`] bounds a triangle by the largest sag of
/// its chords, and a chord between radii `ρ₁ ≤ ρ₂` across `Δu` sags at
/// most `cos α · ρ₂ · (1 − cos(Δu/2))`, with equality at `ρ₁ = ρ₂`
/// (`cert::cone_chord_sag`). The cone is ruled in v, so rows never
/// enter the bound. The worst triangle between two rims (or a rim and
/// the apex) chorded within the column step `h` is a rim-chord triangle
/// on the largest radius, certifying at
/// `cos α · ρ_max · (1 − cos(h/2))`; this step solves that for δ,
/// which is [`sagitta_step`] on the effective radius `ρ_max·cos α`
/// (`cone_grid_step_lands_the_worst_triangle_at_delta`).
///
/// **The chart lane's walk** (`crate::ruled_walk`) holds a cone face
/// whose straight side holds a point to the same step. Each walked
/// triangle spans at most one chord of one row in azimuth, the apex
/// counted as a row of one point (`ruled_walk`'s module docs), so all
/// three of its corners lie on rulings within one column `h`; each of its
/// sides is then a chord between radii across at most `h`, sagging at
/// most `cos α · ρ_max · (1 − cos(h/2))` (`cert::cone_chord_sag`), which
/// is what [`crate::cert::cert_cone`] reads. The hull view gives the same
/// bound: a point `Σ λₖ tₖ d(θₖ)` of the triangle, `tₖ` the corners'
/// slants (the apex's `0`) and `d(θ)` the unit ruling, is `T · Σ μₖ d(θₖ)`
/// with `T = Σ λₖ tₖ ≤ t_max` and `μ` convex weights, a point of the hull of
/// the slant-1 circle's arc over the range scaled toward the apex. A
/// triangle fanned from a side's point, or joining two sides' points on a
/// one-chord face to the apex (`ruled_walk::Rows::zip_sides`), lies in the
/// walked triangle it divides, in its plane. The worst walked triangle is a chord of the largest rim against
/// the next row, certifying at δ where that rim's chords span `h`.
pub(crate) fn cone_grid_step(target: f64, slope: geom::ConeSlope<f64>, rho_max: f64) -> f64 {
    sagitta_step(target, rho_max * slope.cos())
}

/// The sphere chart's two grid steps `(h_u, h_v)` — azimuth and
/// latitude — for a face whose latitudes nearest the equator have
/// cosine `widest` ([`sphere_face_widest_cos`]).
///
/// # The theorem
///
/// Let a triangle's vertices lie on the sphere (radius r) inside a UV
/// box of extents `Δu × Δv` within the face, and let `m` be the box's
/// centre point. The haversine law,
/// `hav d = hav Δφ + cos φ₁·cos φ₂·hav Δθ`, puts every vertex within an
/// angle `ψ` of `m`, and both latitudes lie in the face's window, so
/// `cos φ₁·cos φ₂ ≤ c²` with `c = widest`:
/// `1 − cos ψ ≤ (1 − cos(Δv/2)) + c²·(1 − cos(Δu/2))`. The half-space
/// `x·m̂ ≥ r·cos ψ` is convex and holds the three vertices, so it holds
/// the triangle, and every point of the triangle is at least
/// `r·cos ψ` from the centre: the deviation
/// [`crate::cert::cert_sphere`] measures is at most
/// `r·((1 − cos(Δv/2)) + c²·(1 − cos(Δu/2)))`.
///
/// The grid's triangles are cell-halves, and the off-lattice ones
/// beside a rim or meridian chord point stay within one cell **while
/// the lattice's aspect `h_u/h_v`, in the plane the CDT runs in, is
/// under `2√2`**. The argument is Delaunay's, so it is read in that plane; what it
/// concludes, a triangle inside one cell, is the same in every plane,
/// since the scale between them is axis-aligned and affine: a triangle on
/// two vertically adjacent lattice points and a boundary point a
/// distance `x` along the row from their column has a circumcircle
/// that holds the next column's point exactly when
/// `h_u − x < 2·h_v²/x`, which holds for every `x` in `(0, h_u)` once
/// `h_u² < 8·h_v²`. Past that aspect a Delaunay triangle can span two
/// rows (measured: 1.5 δ on a polar cap at latitude 1.2). The `ceil`
/// on the counts can shrink `h_v` by up to half, so the steps are
/// chosen at aspect at most [`SPHERE_CELL_ASPECT`] = √2, and the cap
/// [`turn_count`] applies keeps them there: `min(a, c)/min(b, c)` is at
/// most `max(1, a/b)`.
///
/// Within that, to second order the bound is
/// `r·(h_v² + c²·h_u²)/8`, and the product `h_u·h_v` under it is
/// largest where the two terms are equal (AM–GM), `h_u ≈ h_v/c`.
/// Where `1/c ≤ √2` (the window reaches within 45° of the equator)
/// each direction spends `δ/2` exactly: `h_v` is the sagitta step on
/// `r` and `h_u` on `r·c²`, and the worst triangle — a cell-half at
/// the face's widest latitude, where the bound is attained as the
/// steps shrink — lands at δ. A face spanning the equator has `c = 1`
/// and the two steps equal. Past 45° the aspect binds: `h_u = √2·h_v`, with
/// `h_v` spending the whole second-order bound,
/// `h_v = √(8δ/(r·(1 + 2c²)))`, which the exact bound meets from below
/// and attains to second order. Both are pinned by
/// `sphere_grid_steps_land_the_worst_triangle_at_delta`.
pub(crate) fn sphere_grid_steps(target: f64, r: f64, widest: f64) -> (f64, f64) {
    let half = target * 0.5;
    let (hu, hv) = (
        sagitta_step(half, r * widest.powi(2)),
        sagitta_step(half, r),
    );
    if hu <= SPHERE_CELL_ASPECT * hv {
        return (hu, hv);
    }
    let hv = curvature_step(
        target,
        r * SPHERE_CELL_ASPECT.mul_add(SPHERE_CELL_ASPECT * widest.powi(2), 1.0),
    );
    (SPHERE_CELL_ASPECT * hv, hv)
}

/// The largest UV aspect `h_u/h_v` [`sphere_grid_steps`] chooses: half
/// of the `2√2` past which the off-lattice lemma fails in raw UV, the
/// other half spent on the `ceil` that can halve `h_v`. **Structural**:
/// it keeps the lattice in the shape its theorem is stated for. Past
/// 45° of latitude it sets the steps themselves (the AM–GM optimum
/// asks a wider `h_u`). The chart lane's sphere arm reads it only
/// through those steps: its CDT runs in the chart's metric at mid
/// latitude (`chart_table::AnalyticRow::trimmed_metric`), which is not
/// the lemma's plane, and what holds its triangles is the certificate
/// (`work/tesslane/the-trimmed-sphere-arm-triangulates-a-raw-uv-lattice-in-the-chart-metric.md`).
pub(crate) const SPHERE_CELL_ASPECT: f64 = core::f64::consts::SQRT_2;

/// **The spheroid chart's two grid steps `(h_u, h_v)`** (azimuth and
/// latitude) for a face on radii `radii` whose latitudes run from the one
/// of cosine `near`, nearest the equator, to the one of cosine `far`
/// ([`spheroid_face_latitudes`]).
///
/// # The theorem
///
/// A spheroid is the unit sphere under the stretch `A = diag(a, a, c)`,
/// and the chart puts `(u, v)` at `A` of the sphere's own point. Write
/// `s(v) = 1/√(cos²v/a² + sin²v/c²)`, the distance from the centre to the
/// tangent plane whose foot direction has latitude `v` on the sphere: `a`
/// at the equator, `c` at the poles.
///
/// 1. **One plane bounds a triangle.** A triangle with its corners on the
///    spheroid lies in the solid, which is convex, so the distance from a
///    point `p = A·x` of it to the surface is at most `p`'s distance
///    inside any one tangent plane. For the one whose foot is `A·w`, `w` a
///    unit vector of latitude `t`, that is `s(t)·(1 − x·w)`.
/// 2. **On a chart box** of centre latitude `m` and half extents `(η, ω)`,
///    `η < π/2`, take `w ∝ (cos m, cos η·sin m)` in the meridian plane of
///    the box's middle, the normal of the plane its four corners share.
///    Every point `x` of the sphere in the box has
///    `x·w ≥ cos η·cos ω/N`, `N² = cos²m + cos²η·sin²m`, and the
///    triangle, in their hull, with them. With `s(t) = N/M`,
///    `M² = cos²m/a² + cos²η·sin²m/c² ≥ cos²η/s(m)²`, the distance is at
///    most `(N − cos η·cos ω)/M`, and since
///    `N − cos η = cos²m·sin²η/(N + cos η) ≤ cos²m·sin²η/(2·cos η)`,
///
/// ```text
/// deviation ≤ s(m)·(P + cos²m·Q),   P = 1 − cos(h_v/2),  Q = tan²(h_u/2)/2     (✦)
/// ```
///
/// 3. **The ends of the window bound it.** With `x = cos²m`, `1/s²` is
///    linear in `x`, so `P + x·Q ≤ δ/s` holds a linear function under a
///    concave one (the root of a positive linear function, whichever
///    way it slopes): true at two values of `x`, it is true between them.
///    A triangle of the face has its box's centre latitude in the face's
///    window, so (✦) is within δ on the face when it is at the window's
///    two ends.
///
/// Nothing reads the sign of `a − c`: whichever end is the more curved,
/// both are held. A pole is an end like any other (`x = 0`, where the
/// azimuth costs nothing and `s = c`), so a fan's triangles, boxes with a
/// side on the pole's row, are held where the pole is the most curved
/// point.
///
/// # The steps
///
/// The two ends ask `P + x₁Q ≤ δ/s₁` (near) and `P + x₀Q ≤ δ/s₀` (far),
/// `x₀ ≤ x₁`. To second order the cells are fewest where `P·Q` is largest.
/// The lesser of the two lines is the near one past their crossing and the
/// far one before it, so the largest product is the near line's own (its
/// middle, `Q₁ = δ/(2x₁s₁)`) where that is past the crossing, the far
/// line's own (`Q₀ = δ/(2x₀s₀)`) where that is before it, and otherwise
/// the crossing: the median of the three. The steps invert `P` and `Q`
/// exactly, so an end spends exactly δ of (✦), and (✦) is attained as the
/// steps shrink: a cell-half centred on that end would deviate by δ
/// (`spheroid_grid_steps_land_the_worst_triangle_at_delta`).
///
/// No lattice has that cell, unless the end is an equator the face goes
/// on past: the outermost cell is centred half a row inside the window.
/// What this and the uniform rows cost is
/// `work/tesslane/a-spheroids-lattice-is-finer-than-its-own-bound-asks.md`.
///
/// At equal radii the near end binds, and the steps are the sphere's equal
/// split ([`sphere_grid_steps`]): `h_v` to its rounding and `h_u` to second
/// order, wherever the sphere's are not its aspect cap's.
pub(crate) fn spheroid_grid_steps(
    target: f64,
    radii: geom::SpheroidRadii<f64>,
    (near, far): (f64, f64),
) -> (f64, f64) {
    let (x1, x0) = (near.powi(2), far.powi(2));
    // `δ/s` at an end: what `P + x·Q` may spend there.
    let spend = |x: f64| target / tangent_distance(radii, x.sqrt(), (1.0 - x).max(0.0).sqrt());
    let (e1, e0) = (spend(x1), spend(x0));
    // Each line's own middle, and the crossing where neither line is the
    // lesser at its own; a window of one latitude has one line.
    let (q1, q0) = (e1 / (2.0 * x1), e0 / (2.0 * x0));
    let (p, q) = if x1 <= x0 || 0.5 * e1 <= x0.mul_add(-q1, e0) {
        (0.5 * e1, q1)
    } else if 0.5 * e0 <= x1.mul_add(-q0, e1) {
        (0.5 * e0, q0)
    } else {
        let q = (e1 - e0) / (x1 - x0);
        (x1.mul_add(-q, e1).min(x0.mul_add(-q, e0)), q)
    };
    (
        2.0 * geom_core::Real::atan((2.0 * q).sqrt()),
        sagitta_step(p, 1.0),
    )
}

/// **The distance from a spheroid's centre to its tangent plane** at the
/// chart latitude whose cosine and sine are `cos` and `sin`:
/// `1/√(cos²/a² + sin²/c²)`, between the two radii. The scale at which a
/// chord of the unit sphere there sags on the spheroid
/// ([`spheroid_grid_steps`], [`crate::cert::cert_spheroid`]).
pub(crate) fn tangent_distance(radii: geom::SpheroidRadii<f64>, cos: f64, sin: f64) -> f64 {
    ((cos / radii.equatorial_radius()).powi(2) + (sin / radii.polar_radius()).powi(2))
        .sqrt()
        .recip()
}

/// The cosine of a sphere face's latitude nearest the equator: 1 when
/// its latitude window holds the equator, else `√(1 − s²)` at the
/// window's end nearest it, `s` that end's height over the radius. The
/// window is each boundary edge's own height range along the axis. A
/// circle's is `c + a·cos t + b·sin t` in its parameter, read in closed
/// form over the edge's interval (`geom_brep::harmonic_range`): a tilted
/// circle's latitude turns inside its interval, so vertices alone do not
/// bound it. A spline
/// edge's (a section with another curved surface) is its stored chart
/// image's box over the edge's interval
/// ([`geom_brep::Pcurve::chart_box`]), a latitude range taken to heights.
/// A line, an ellipse or a spiric lies on no sphere, and refuses typed.
/// The circle's closed form is the exact range where the box of its
/// projected image is a conservative one. The chord pass and the chart
/// lane read it from this one place, through the face's
/// chart row (`crate::chart_table::ChartRow::of`).
pub(crate) fn sphere_face_widest_cos(
    body: &topo::Body<f64>,
    fk: topo::FaceKey,
    surface: &geom::Surface<f64>,
) -> Result<f64, TessellateError> {
    let geom::Surface::Sphere { frame, radius } = *surface else {
        return Err(TessellateError::MissingEntity {
            what: "a sphere face's widest latitude on a non-sphere surface",
        });
    };
    let radius = radius.get();
    let (lo, hi) = latitude_heights(body, fk, |hek, ek, curve| match curve.carrier() {
        geom::Curve3::Circle(_) => Ok(conic_heights(curve.carrier(), curve.params(), frame)),
        geom::Curve3::Line(_) => Err(TessellateError::UnsupportedCurve {
            edge: ek,
            note: "a sphere face bounded by a line — no line lies on a sphere",
        }),
        // A plane meets a sphere in a circle, so neither a plane
        // section's ellipse nor a torus section's spiric lies on one.
        geom::Curve3::Ellipse(..) | geom::Curve3::Spiric { .. } => {
            Err(TessellateError::UnsupportedCurve {
                edge: ek,
                note: "a sphere face bounded by an ellipse or a spiric — neither lies on a \
                       sphere",
            })
        }
        // A section with another curved surface (a cylinder's, as in
        // `sweep`'s `cylinder_sphere_frame`) is a spline.
        geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => spline_heights(
            body,
            (hek, ek, curve),
            radius,
            "a sphere face's spline edge carries no stored chart image, so the \
                 face's latitude range is unread",
        ),
    })?;
    Ok(if lo <= 0.0 && hi >= 0.0 {
        1.0
    } else {
        let s = (lo.abs().min(hi.abs()) / radius).min(1.0);
        (1.0 - s.powi(2)).sqrt()
    })
}

/// **The cosines of a spheroid face's latitudes**, the one nearest the
/// equator and then the one farthest from it: a spheroid's steps read
/// both, since either can be where it is the more curved
/// ([`spheroid_grid_steps`]). Heights over the polar radius are the
/// latitudes' sines, read as [`sphere_face_widest_cos`] reads a sphere's.
///
/// # Errors
///
/// As [`sphere_face_widest_cos`], but that an ellipse lies on a spheroid
/// and is read as a circle is.
pub(crate) fn spheroid_face_latitudes(
    body: &topo::Body<f64>,
    fk: topo::FaceKey,
    frame: geom::Frame<f64>,
    radii: geom::SpheroidRadii<f64>,
) -> Result<(f64, f64), TessellateError> {
    let polar = radii.polar_radius();
    let (lo, hi) = latitude_heights(body, fk, |hek, ek, curve| match curve.carrier() {
        geom::Curve3::Circle(_) | geom::Curve3::Ellipse(..) => {
            Ok(conic_heights(curve.carrier(), curve.params(), frame))
        }
        geom::Curve3::Line(_) | geom::Curve3::Spiric { .. } => {
            Err(TessellateError::UnsupportedCurve {
                edge: ek,
                note: "a spheroid face bounded by a line or a spiric — neither lies on a \
                       spheroid",
            })
        }
        geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => spline_heights(
            body,
            (hek, ek, curve),
            polar,
            "a spheroid face's spline edge carries no stored chart image, so the \
                 face's latitude range is unread",
        ),
    })?;
    let cos = |height: f64| (1.0 - (height / polar).min(1.0).powi(2)).sqrt();
    let near = if lo <= 0.0 && hi >= 0.0 {
        1.0
    } else {
        cos(lo.abs().min(hi.abs()))
    };
    Ok((near, cos(lo.abs().max(hi.abs()))))
}

/// **The range of heights that face `fk`'s outer loop covers**, the least
/// and the greatest of what `edge` reads of each of its edges.
fn latitude_heights(
    body: &topo::Body<f64>,
    fk: topo::FaceKey,
    edge: impl Fn(
        topo::HalfEdgeKey,
        topo::EdgeKey,
        &geom_brep::EdgeCurve<f64>,
    ) -> Result<(f64, f64), TessellateError>,
) -> Result<(f64, f64), TessellateError> {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for (hek, ek, curve) in outer_loop_curves(body, fk)? {
        let (z0, z1) = edge(hek, ek, curve)?;
        lo = lo.min(z0);
        hi = hi.max(z1);
    }
    if lo.is_nan() || hi.is_nan() || lo > hi {
        return Err(TessellateError::MissingEntity {
            what: "a sphere or spheroid face's latitude window",
        });
    }
    Ok((lo, hi))
}

/// The heights a circle or an ellipse covers `over` an interval, along
/// `frame`'s axis from its origin: `c + a·cos t + b·sin t` in its
/// parameter, `c` halfway between two opposite points'.
fn conic_heights(
    conic: &geom::Curve3<f64>,
    over: (f64, f64),
    frame: geom::Frame<f64>,
) -> (f64, f64) {
    let height = |t: f64| (conic.eval(t) - frame.origin()).dot(frame.axis());
    let (from, to) = (height(0.0), height(core::f64::consts::PI));
    let c = 0.5 * (from + to);
    let b = height(core::f64::consts::FRAC_PI_2) - c;
    geom_brep::harmonic_range(c, from - c, b, over)
}

/// The heights that a spline edge's stored chart image covers
/// ([`image_box`]), its latitudes taken on a pole `polar` from the
/// centre. `missing` is the refusal's note where no image is stored.
fn spline_heights(
    body: &topo::Body<f64>,
    (hek, ek, curve): LoopCurve<'_>,
    polar: f64,
    missing: &'static str,
) -> Result<(f64, f64), TessellateError> {
    let image = image_box(body, hek, ek, curve, missing)?;
    let height = |v: f64| {
        polar
            * geom_core::Real::sin(
                v.clamp(-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2),
            )
    };
    Ok((height(image.v_min), height(image.v_max)))
}

/// A loop's half-edge, its edge and the edge's certified curve.
type LoopCurve<'b> = (
    topo::HalfEdgeKey,
    topo::EdgeKey,
    &'b geom_brep::EdgeCurve<f64>,
);

/// The half-edges of face `fk`'s outer loop, each with its edge and the
/// edge's certified curve.
fn outer_loop_curves(
    body: &topo::Body<f64>,
    fk: topo::FaceKey,
) -> Result<Vec<LoopCurve<'_>>, TessellateError> {
    let face = body
        .get_face(fk)
        .ok_or(TessellateError::MissingEntity { what: "face" })?;
    crate::boundary::loop_half_edges(body, face.outer, fk)?
        .into_iter()
        .map(|(hek, ek, _)| {
            let curve = crate::boundary::edge_curve(body, ek)?;
            Ok((hek, ek, curve))
        })
        .collect()
}

/// The box of the chart image stored on `hek` over its edge's interval
/// ([`geom_brep::Pcurve::chart_box`]): the window a face reads from an
/// edge whose carrier states no closed-form range on its chart. `missing`
/// is the refusal's note where no image is stored.
fn image_box(
    body: &topo::Body<f64>,
    hek: topo::HalfEdgeKey,
    ek: topo::EdgeKey,
    curve: &geom_brep::EdgeCurve<f64>,
    missing: &'static str,
) -> Result<geom_brep::ChartWindow<f64>, TessellateError> {
    let (t0, t1) = curve.params();
    let image = body.pcurve(hek).ok_or(TessellateError::UnsupportedCurve {
        edge: ek,
        note: missing,
    })?;
    Ok(image.pcurve().chart_box(t0, t1))
}

/// The torus chart's two grid steps `(h_u, h_v)` — azimuth θ and
/// minor angle φ — for chord deviation ≤ `target` on every triangle
/// of an `h_u × h_v` cell grid, from the doubly-curved interpolation
/// bound below. Shared by the chart lane's torus and spindle arms and
/// the chord pass's one rule (`chords::tighten`) so a boundary polyline and the
/// interior grid agree on the rows they share.
///
/// # The bound (proved; [`crate::cert::cert_torus`] is its forward form)
///
/// Write the torus as `P(θ, φ) = c + radial(θ)·(R + r·cos φ) +
/// axis·(r·sin φ)`. Its second partials have `‖P_θθ‖ = R + r·cos φ`,
/// `‖P_θφ‖ = r·|sin φ|` and `‖P_φφ‖ = r`; over the whole tube the sups
/// are `A = R + r`, `B = r`, `C = r`. For a UV triangle `T` with
/// vertices `a_i` and a point `x = Σ λ_i·a_i` of it, Taylor with the
/// integral remainder at `x` gives, with `d_i = a_i − x`,
///
/// ```text
/// P(a_i) − P(x) = DP(x)·d_i + ∫₀¹ (1−t)·D²P(x + t·d_i)(d_i, d_i) dt
/// ```
///
/// and `Σ λ_i·d_i = 0` kills the first-order term, so the affine
/// interpolant `Π(x) = Σ λ_i·P(a_i)` satisfies
///
/// ```text
/// ‖Π − P‖(x) ≤ ½·Σ λ_i·(A·d_iu² + 2B·|d_iu·d_iv| + C·d_iv²)
/// ```
///
/// (`‖D²P(d, d)‖ ≤ A·d_u² + 2B·|d_u·d_v| + C·d_v²` with the sups over
/// `T`, and `∫₀¹ (1−t) dt = ½`). The three weighted sums are the
/// λ-variance of u, the λ-covariance of |u|,|v|, and the λ-variance of
/// v over the triangle's corners: a variable confined to an interval
/// of length `Δ` has variance at most `Δ²/4` (Popoviciu), and
/// Cauchy–Schwarz bounds the middle sum by the geometric mean of the
/// two variances. With `Δu`, `Δv` the triangle's UV extents,
///
/// ```text
/// ‖Π − P‖ ≤ (A·Δu² + 2B·Δu·Δv + C·Δv²) / 8          (★)
/// ```
///
/// **The constant 8 is not slack.** On a cell-half with legs
/// `(h_u, h_v)`, at the hypotenuse midpoint (λ = 0, ½, ½) all three
/// sums attain their bounds at once, so (★) is exact for a constant
/// Hessian whose blocks add with aligned signs — and at φ = 0 on the
/// torus `P_θθ` and `P_φφ` are both radial-inward and `P_θφ` vanishes,
/// so there the second-order deviation IS (★). `cert_torus`'s
/// `certificate_is_attained_on_the_outer_equator` measures that.
///
/// # The steps: the optimum of (★) over the grid, closed-form
///
/// A grid cell splits (either diagonal) into right triangles with
/// `Δu = h_u`, `Δv = h_v`, so the grid is sound when
/// `A·h_u² + 2B·h_u·h_v + C·h_v² ≤ 8·δ`. Fewest cells is largest
/// `h_u·h_v` under that. Put `x = h_u·√A`, `y = h_v·√C`,
/// `β = B/√(A·C) = √(r/(R + r))`: the constraint reads
/// `x² + 2β·x·y + y² ≤ 8·δ`, and for a fixed product `p = x·y`,
/// `x² + y² ≥ 2p` (AM–GM), so `p ≤ 4·δ/(1 + β)` with equality iff
/// `x = y`. The optimum is therefore
///
/// ```text
/// h_u = √(4·δ / ((1 + β)·(R + r)))      h_v = √(4·δ / ((1 + β)·r))
/// ```
///
/// — the two pure terms take equal shares `4δ/(1+β)` of the budget
/// and the mixed term the rest, `8βδ/(1+β)`; equivalently the aspect
/// is fixed at `h_u·√A = h_v·√C` and the scale solved. Nothing here is
/// chosen: the split is the theorem, and
/// `torus_grid_steps_meet_the_bound_with_equality` pins that the steps
/// spend exactly `δ` of it. The only cost against this ideal is the
/// `ceil` in [`ceil_count`], `≤ (1 + 1/n_u)(1 + 1/n_v)` in cells.
///
/// Against the per-direction sagitta steps `√(8δ/A)`, `√(8δ/C)`
/// the cell count is `2(1 + β)` times higher — the 2 because a
/// cell-half's hypotenuse midpoint sees BOTH pure sagittas at once
/// (the naive schedule's deviation there is `2δ`), the `1 + β` for
/// the mixed term. `β ∈ (0, 1/√2)` on a ring torus (`R > r`), so the
/// factor lies in `(2, 2 + √2)`.
///
/// # What is deliberately NOT read: the face's φ window
///
/// A face avoiding the outer equator would admit `A_W = R + r·max_W
/// cos φ < A` and a coarser `h_u` (at most `√((R + r)/R)` fewer
/// columns), and the sharp joint maximum over φ of the two φ-dependent
/// terms would buy a few percent more. The route reads every face's
/// domain before the chord pass, so the window is at hand; what keeps
/// the steps window-free is that the chord pass and the lattice read one
/// rule, and a window read on the grid side alone would put the boundary
/// rows off the grid's. The certificate
/// does read each triangle's own window, so the pin measures the
/// sizing's real slack. The lever and its price are
/// `work/perf/torus-sizing-reads-no-phi-window.md`.
pub(crate) fn torus_grid_steps(target: f64, major: f64, minor: f64) -> (f64, f64) {
    let a = major + minor;
    let beta = (minor / a).sqrt();
    // Each direction is the plain second-derivative inversion
    // (`h² · m / 8 ≤ share`) at a `2(1 + β)`-fold smaller share of
    // δ: the 2 for the coupling of the two pure terms, the `1 + β`
    // for the mixed one.
    let share = target / (2.0 * (1.0 + beta));
    (curvature_step(share, a), curvature_step(share, minor))
}

/// A cone face's largest radius: the largest radius on its outer loop.
/// A circle's is its radius; a ruling's runs monotone between its ends,
/// which its neighbours hold, so it adds none; any other edge's is the
/// largest `|r + v·sin α|` ([`geom::Cone::radius_along`]) over its stored
/// chart image's box on the edge's interval
/// ([`geom_brep::Pcurve::chart_box`]).
/// A cone face whose lift is two rows has its widest side on a rim, so
/// this is that face's `ρ_max`; the chord pass and the chart lane read
/// it through the face's chart row
/// (`crate::chart_table::ChartRow::of`), so the rim count and the grid's
/// column count come from one value.
///
/// # Errors
///
/// [`TessellateError::MissingEntity`] for a face whose outer loop is
/// rulings alone, which bounds no cone face;
/// [`TessellateError::UnsupportedCurve`] for an edge with neither a
/// closed form nor a stored image.
pub(crate) fn cone_face_rho_max(
    body: &topo::Body<f64>,
    fk: topo::FaceKey,
    cone: &geom::Cone<f64>,
) -> Result<f64, TessellateError> {
    let mut rho_max: Option<f64> = None;
    for (hek, ek, curve) in outer_loop_curves(body, fk)? {
        let rho = match *curve.carrier() {
            geom::Curve3::Circle(circle) => circle.radius(),
            geom::Curve3::Line(_) => continue,
            geom::Curve3::Ellipse(..)
            | geom::Curve3::Nurbs(_)
            | geom::Curve3::Periodic(_)
            | geom::Curve3::Spiric { .. } => {
                let w = image_box(
                    body,
                    hek,
                    ek,
                    curve,
                    "a cone face's edge that is neither a circle nor a ruling carries no \
                     stored chart image, so the face's radius range is unread",
                )?;
                let radius = |v| cone.radius_along(v).abs();
                radius(w.v_min).max(radius(w.v_max))
            }
        };
        rho_max = Some(rho_max.map_or(rho, |m: f64| m.max(rho)));
    }
    rho_max.ok_or(TessellateError::MissingEntity {
        what: "cone face rim",
    })
}

/// `ceil(span/step)` as a chord/grid count, with the `MAX_COUNT` (2^24)
/// sanity cap surfaced as a typed error and a floor of 1.
///
/// Four steps are not ordinary positive lengths, and each reads as
/// follows:
/// - **sign bit set** (`−0.0` and every negative, `−∞` included) or
///   **NaN**: not a length. Every caller's step is derived (`sqrt` of a
///   non-negative ratio, or an `asin`), so this is a
///   kernel defect, refused as [`TessellateError::StepNotPositive`]
///   rather than floored to one chord.
/// - **`+0.0`**: the underflow end of a positive step, from a δ so fine
///   its step rounds to zero. The count is unbounded, so it refuses as
///   [`TessellateError::ResolutionOverflow`], as any count past the cap
///   does.
/// - **`+∞`**: the zero-curvature reading, "nothing constrains this
///   direction". A straight NURBS direction's grid step is `+∞`
///   (`nurbs_cert`'s `grid_steps`, as is [`curvature_step`] with a
///   bound of 0), and `span/∞ = 0` floors to the one cell such a span
///   needs. This is not a missed refusal.
///
/// # Errors
///
/// [`TessellateError::StepNotPositive`] for a step with its sign bit set
/// or NaN; [`TessellateError::ResolutionOverflow`] when the count is
/// non-finite or at/above the cap.
pub(crate) fn ceil_count(span: f64, step: f64) -> Result<usize, TessellateError> {
    let step = a_length(span, step)?;
    Ok(capped_count((span / step).ceil())?.max(1))
}

/// A whole count of chords or cells as a `usize`, under the `MAX_COUNT`
/// (2^24) sanity cap: an edge's chord schedule's total is read here.
///
/// # Errors
///
/// [`TessellateError::ResolutionOverflow`] when the count is not finite
/// (NaN included) or at/above the cap.
pub(crate) fn capped_count(count: f64) -> Result<usize, TessellateError> {
    if !(count.is_finite() && count < MAX_COUNT) {
        return Err(TessellateError::ResolutionOverflow { count });
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Ok(count as usize)
}

/// The points of the lattices `(columns, rows)` together, under the same
/// cap as one axis's count ([`capped_count`]): read before the points are
/// made, since two counts under the cap can multiply far past it.
///
/// # Errors
///
/// [`capped_count`]'s.
pub(crate) fn capped_product(
    lattices: impl Iterator<Item = (usize, usize)>,
) -> Result<usize, TessellateError> {
    #[allow(clippy::cast_precision_loss)]
    capped_count(lattices.map(|(c, r)| c as f64 * r as f64).sum())
}

/// **The count of an angular window**: [`ceil_count`] over
/// [`turn_step`]. `step` is the theorem's, `+∞` where nothing
/// constrains it.
///
/// # Errors
///
/// [`ceil_count`]'s, which a step that is not a length reaches as it is.
pub(crate) fn turn_count(span: f64, step: f64) -> Result<usize, TessellateError> {
    ceil_count(span, turn_step(step))
}

/// **The widest piece of an angular window at the theorem's step
/// `step`**: the lesser of `step` and [`MAX_ANGULAR_TURNS`] of a turn,
/// the one place the cap is applied (its readers are `crates/mesh/README.md`
/// `[mesh.sizing]`'s). A step that is not a length ([`is_length`]) is
/// returned as it is, for the count that reads it to refuse with its own
/// span: `f64::min` would answer the cap for a NaN.
pub(crate) fn turn_step(step: f64) -> f64 {
    if is_length(step) {
        step.min(geom_core::period::Period::<f64>::angle().length() * MAX_ANGULAR_TURNS)
    } else {
        step
    }
}

/// Whether `step` can be a length: neither NaN nor with its sign bit
/// set.
fn is_length(step: f64) -> bool {
    !(step.is_nan() || step.is_sign_negative())
}

/// `step`, unless it is not a length ([`is_length`]): [`ceil_count`]'s
/// first refusal, which the chord schedule's per-piece count also reads
/// (`chords::axis_count`).
///
/// # Errors
///
/// [`TessellateError::StepNotPositive`] for such a step.
pub(crate) fn a_length(span: f64, step: f64) -> Result<f64, TessellateError> {
    if is_length(step) {
        Ok(step)
    } else {
        Err(TessellateError::StepNotPositive { span, step })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// **[`ellipse_step`] reads the semi-axes in either order.** An
    /// ellipse stored with `minor` the larger is the same locus; read as
    /// stored the step was taken against far less than the true
    /// `sup|C″|`. Either order steps as the ordered one does, and the
    /// step keeps the measured chord deviation of the whole ellipse
    /// within `target`.
    #[test]
    fn the_ellipse_step_reads_its_semi_axes_in_any_stored_frame() {
        let target = 1e-4;
        let (a, b) = (3.0_f64, 0.5_f64);
        let ellipse = |u: f64, v: f64| {
            geom::Ellipse::new(
                geom::Frame::new(
                    geom_core::Point3::origin(),
                    geom_core::Vec3::unit_z(),
                    geom_core::Vec3::unit_x(),
                ),
                geom_core::Size::fixture(u),
                geom_core::Size::fixture(v),
            )
        };
        let ordered = ellipse_step(target, &ellipse(a, b));
        let got = ellipse_step(target, &ellipse(b, a));
        assert!(
            (got - ordered).abs() <= 1e-15 * ordered,
            "({b}, {a}): step {got} against the ordered {ordered}"
        );
        let p = |t: f64| (a * t.cos(), b * t.sin());
        let mut worst = 0.0_f64;
        let mut t = 0.0;
        while t < core::f64::consts::TAU {
            let (p0, p1) = (p(t), p(t + ordered));
            for k in 1..32 {
                let s = t + ordered * f64::from(k) / 32.0;
                let (q, w) = (p(s), (p1.0 - p0.0, p1.1 - p0.1));
                let cross = (q.0 - p0.0) * w.1 - (q.1 - p0.1) * w.0;
                worst = worst.max(cross.abs() / w.0.hypot(w.1));
            }
            t += ordered;
        }
        assert!(worst <= target, "a chord deviates {worst} past {target}");
    }

    /// **`pad` widens UP, by exactly one band.** The direction is the
    /// claim: [`crate::trimmed`]'s probe divides by the result, so a
    /// downward pad would inflate the ratio it publishes instead of
    /// keeping evaluation rounding out of it.
    #[test]
    fn pad_widens_upward_by_one_band() {
        let e = Eps::exactly(1e-9);
        assert_eq!(e.pad(1.0), 1.0 + 1e-9);
        assert!(e.pad(0.0) > 0.0, "a zero bound pads to the band itself");
        assert_eq!(Eps::exactly(0.0).pad(4.0), 4.0, "a zero band pads nothing");
    }

    /// **The port's central claim, executed: each operation computes
    /// bit-for-bit the boolean the bare spelling computed.**
    ///
    /// Everything else about this port rests on this. The
    /// byte-identity corpus shows that no BODY IN THE TREE notices the
    /// change; this row shows the change is not noticeable — over the
    /// representable neighbours of the band edge, at ±0.0, at the
    /// subnormal floor, at the infinities and on NaN, across bands
    /// including a zero band and a NaN band. Where the corpus argues
    /// from reach, this argues from the operation.
    ///
    /// `pad` is compared ON BITS rather than by value, so a NaN bound
    /// is a real comparison and a signed zero cannot pass by
    /// numeric equality.
    ///
    /// Lifted from the review lanes, whose independent instruments are
    /// recorded under `review/r1-mesh4/` and `probes/`: the band-edge
    /// value sweep is R1's transient probe, made permanent here
    /// because nothing in-tree executed this claim; the sweep over
    /// MANY bands (zero and NaN included) is R2's differential
    /// dimension, which found the same answer over 242,040 checks
    /// against the merge base's actual spellings.
    #[test]
    fn each_operation_is_bitwise_the_bare_spelling_it_replaced() {
        for band in [1e-9f64, 1e-6, 1e-12, 0.0, 1.0, f64::MIN_POSITIVE, f64::NAN] {
            let e = Eps::exactly(band);
            // The representable neighbours of the edge, plus the
            // values a length can hold that are not ordinary lengths.
            let up = f64::from_bits(band.to_bits().wrapping_add(1));
            let down = f64::from_bits(band.to_bits().wrapping_sub(1));
            for x in [
                0.0,
                -0.0,
                f64::MIN_POSITIVE,
                down,
                band,
                up,
                2e-9,
                1e-6,
                1.0,
                -1.0,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NAN,
            ] {
                assert_eq!(
                    e.pad(x).to_bits(),
                    (x + band).to_bits(),
                    "pad at band {band:e}, x {x:e} (bitwise, NaN included)"
                );
            }
        }
    }

    /// **The edge-chord theorem at its step**: a circle chord at
    /// [`sagitta_step`]`(δ, ρ)` has sagitta exactly δ, and a C² chord at
    /// [`curvature_step`]`(δ, m)` spends exactly δ of `h²·m/8`. A step
    /// shrunk by any factor reds the first equality.
    #[test]
    fn edge_chord_steps_meet_the_bound_with_equality() {
        for rho in [0.05_f64, 1.0, 50.0] {
            for delta in [1e-6_f64, 1e-4, 1e-3] {
                let h = sagitta_step(delta, rho);
                let sagitta = rho * (1.0 - (0.5 * h).cos());
                assert!(
                    ((sagitta - delta) / delta).abs() < 1e-6,
                    "ρ {rho} δ {delta}: the chord's sagitta is {sagitta}, not δ"
                );
                let h = curvature_step(delta, rho);
                let spent = h * h * rho / 8.0;
                assert!(
                    ((spent - delta) / delta).abs() < 1e-12,
                    "m {rho} δ {delta}: the step spends {spent} of h²·m/8"
                );
            }
        }
    }

    /// **A walked cylinder's worst triangle is a rim chord's, and it
    /// lands at δ**: a quad-half between two rims chorded at
    /// [`sagitta_step`]`(δ, r)` certifies (`cert::cert_cylinder`) at δ.
    #[test]
    fn cylinder_rim_triangle_lands_at_delta() {
        use geom_core::{Point3, Vec3};
        let (r, delta) = (0.7_f64, 1e-3);
        let h = sagitta_step(delta, r);
        let at = |u: f64, z: f64| Point3::new(r * u.cos(), r * u.sin(), z);
        let cert = crate::cert::cert_cylinder(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            r,
            [at(0.0, 0.0), at(h, 0.0), at(h, 0.4)],
        );
        assert!(
            ((cert - delta) / delta).abs() < 1e-6,
            "the rim-chord triangle certifies at {cert}, not δ {delta}"
        );
    }

    /// **A walked face's worst triangle lands at δ**
    /// (`crate::ruled_walk`, the theorem at [`sagitta_step`] and
    /// [`cone_grid_step`]). Faces in the chart, each walked by
    /// `ruled_walk::Rows::walk` with three points on each straight side: a
    /// cylinder face of radius `r` whose rims are chorded at
    /// `sagitta_step(δ, r)`; a frustum face whose larger rim is chorded at
    /// `cone_grid_step(δ, α, ρ_max)` and whose smaller rim takes two more
    /// chords (each within the step, as the chord pass leaves them, and
    /// not where the larger rim's fall); and a face to the apex. Every
    /// triangle, read in 3-D at dense barycentric samples of its true
    /// distance from the surface, lies within δ, and the worst lands at δ
    /// to a part in a hundred: the step is no finer than the theorem needs.
    ///
    /// **What it does not exercise.** The zip of a one-chord face to the
    /// apex with both sides split (`ruled_walk::Rows::zip_sides`) and a
    /// side split where the patches join (`crate::join`) are not walked
    /// here. Both keep every triangle between two rulings one chord apart
    /// on each row, which is what the theorem reads; their triangles are
    /// certified
    /// per triangle on bodies by `split_rulings`'
    /// `a_one_chord_face_through_the_apex_with_both_sides_split_meshes` and
    /// `a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge`.
    #[test]
    fn a_walked_triangle_lands_at_delta() {
        use std::collections::HashSet;
        // A ruled face's walked triangles, each as three 3-D corners.
        let walk = |rows: [Vec<f64>; 2], v: [f64; 2], span: f64, apex: bool| {
            let mut p: Vec<(f64, f64, u32)> = Vec::new();
            let mut line = Vec::new();
            let mut push = |u: f64, v: f64, is_line: bool, p: &mut Vec<(f64, f64, u32)>| {
                #[allow(clippy::cast_possible_truncation)]
                p.push((u, v, p.len() as u32));
                line.push(is_line);
            };
            let n = rows[0].len();
            for (k, &u) in rows[0].iter().enumerate() {
                push(u, v[1], k + 1 == n, &mut p);
            }
            for t in [0.75, 0.5, 0.25] {
                push(span, v[0] + (v[1] - v[0]) * t, true, &mut p);
            }
            if apex {
                push(span, 0.0, true, &mut p);
            } else {
                let m = rows[1].len();
                for (k, &u) in rows[1].iter().rev().enumerate() {
                    push(u, v[0], k + 1 == m, &mut p);
                }
            }
            for t in [0.25, 0.5, 0.75] {
                push(0.0, v[0] + (v[1] - v[0]) * t, true, &mut p);
            }
            let singular: HashSet<u32> = if apex {
                p.iter().filter(|q| q.1 == 0.0).map(|q| q.2).collect()
            } else {
                HashSet::new()
            };
            let rows = crate::ruled_walk::Rows::of(&p, &line, &singular).expect("two rows");
            rows.walk(&p)
                .into_iter()
                .map(|t| t.map(|k| (p[k].0, p[k].1)))
                .collect::<Vec<_>>()
        };
        let uniform = |n: usize, span: f64| -> Vec<f64> {
            #[allow(clippy::cast_precision_loss)]
            (0..=n).map(|i| span * i as f64 / n as f64).collect()
        };
        let sampled = |corners: [[f64; 3]; 3], dist: &dyn Fn([f64; 3]) -> f64| {
            let mut worst = 0.0_f64;
            for i in 0..=32 {
                for j in 0..=(32 - i) {
                    let (l0, l1) = (f64::from(i) / 32.0, f64::from(j) / 32.0);
                    let l2 = 1.0 - l0 - l1;
                    let q: [f64; 3] = core::array::from_fn(|k| {
                        l0 * corners[0][k] + l1 * corners[1][k] + l2 * corners[2][k]
                    });
                    worst = worst.max(dist(q));
                }
            }
            worst
        };
        let span = 1.3;
        for delta in [1e-2, 1e-3, 1e-4] {
            // The cylinder of radius 2, its rims at heights 0 and 1.
            let r = 2.0;
            let h = sagitta_step(delta, r);
            let n = ceil_count(span, h).unwrap();
            let at = |(u, z): (f64, f64)| [r * u.cos(), r * u.sin(), z];
            let worst = walk(
                [uniform(n, span), uniform(n, span)],
                [0.0, 1.0],
                span,
                false,
            )
            .into_iter()
            .map(|t| sampled(t.map(at), &|q| r - q[0].hypot(q[1])))
            .fold(0.0_f64, f64::max);
            assert!(
                worst <= delta * (1.0 + 1e-9)
                    && worst >= 0.99 * delta * (span / n as f64 / h).powi(2),
                "cylinder, δ {delta}: the worst walked triangle lies {worst} off"
            );
            for (name, half_angle, apex) in
                [("frustum", 0.6_f64, false), ("to the apex", 0.3, true)]
            {
                let (sa, ca) = half_angle.sin_cos();
                let (v1, v0) = (2.0 / sa, if apex { 0.0 } else { 1.0 / sa });
                let h = cone_grid_step(
                    delta,
                    geom::ConeSlope::fixture_half_angle(half_angle),
                    v1 * sa,
                );
                let n = ceil_count(span, h).unwrap();
                let at = |(u, v): (f64, f64)| [v * sa * u.cos(), v * sa * u.sin(), v * ca];
                let worst = walk(
                    [uniform(n, span), uniform(n + 2, span)],
                    [v0, v1],
                    span,
                    apex,
                )
                .into_iter()
                .map(|t| sampled(t.map(at), &|q| (ca * q[0].hypot(q[1]) - sa * q[2]).abs()))
                .fold(0.0_f64, f64::max);
                assert!(
                    worst <= delta * (1.0 + 1e-9)
                        && worst >= 0.99 * delta * (span / n as f64 / h).powi(2),
                    "cone {name}, δ {delta}: the worst walked triangle lies {worst} off"
                );
            }
        }
    }

    /// **The cone's worst triangle lands at δ** at [`cone_grid_step`]: a
    /// cell-half on the largest radius certifies (`cert::cert_cone`) at
    /// δ, and the step is coarser than the plain sagitta at that radius
    /// by the cone's `cos α` (the chord's sag lies partly along the
    /// surface).
    #[test]
    fn cone_grid_step_lands_the_worst_triangle_at_delta() {
        for half_angle in [0.1_f64, 0.6, 1.2] {
            for (rho_max, delta) in [(1.0_f64, 1e-3), (0.05, 1e-5), (3.0, 1e-4)] {
                let slope = geom::ConeSlope::fixture_half_angle(half_angle);
                let h = cone_grid_step(delta, slope, rho_max);
                let v_max = rho_max / half_angle.sin();
                let cert = crate::cert::cert_cone(
                    slope,
                    [[0.0, v_max], [h, v_max], [0.0, 0.9 * v_max]],
                    [false; 3],
                );
                assert!(
                    ((cert - delta) / delta).abs() < 1e-6,
                    "α {half_angle} ρ {rho_max} δ {delta}: the cell-half certifies at {cert}"
                );
                assert!(h > sagitta_step(delta, rho_max));
                // The same triangle measured against the cone itself, so a
                // wrong `cert_cone` reds here rather than agreeing with the
                // step that inverts it: dense barycentric samples, each at
                // its distance `|cos α·ρ − sin α·z|` from the generator
                // through its azimuth.
                let (sa, ca) = half_angle.sin_cos();
                let at = |u: f64, v: f64| [v * sa * u.cos(), v * sa * u.sin(), v * ca];
                let corners = [at(0.0, v_max), at(h, v_max), at(0.0, 0.9 * v_max)];
                let mut worst = 0.0_f64;
                for i in 0..=48 {
                    for j in 0..=(48 - i) {
                        let (l0, l1) = (f64::from(i) / 48.0, f64::from(j) / 48.0);
                        let l2 = 1.0 - l0 - l1;
                        let p: [f64; 3] = core::array::from_fn(|k| {
                            l0 * corners[0][k] + l1 * corners[1][k] + l2 * corners[2][k]
                        });
                        worst = worst.max((ca * p[0].hypot(p[1]) - sa * p[2]).abs());
                    }
                }
                assert!(
                    worst <= cert * (1.0 + 1e-9) && worst >= cert * 0.99,
                    "α {half_angle} ρ {rho_max} δ {delta}: sampled {worst} against the \
                     certificate {cert}"
                );
            }
        }
    }

    /// **The sphere's theorem at [`sphere_grid_steps`]**: the bound
    /// `r·((1 − cos(h_v/2)) + c²·(1 − cos(h_u/2)))` spends exactly δ at
    /// the steps, half in each direction; every cell-half of either
    /// diagonal, in latitude bands across the face's window, certifies
    /// (`cert::cert_sphere`) within δ; and the cell-half at the widest
    /// latitude attains it as the steps shrink (to second order on the
    /// equator, to within `tan φ·h_v` off it), so the bound has no slack
    /// the steps could give back. The windows are a band spanning
    /// the equator (`c = 1`, equal steps), one at [0.6, 1.0] (the equal
    /// split, `h_u ≈ 1.2·h_v`), and two past 45° where the lattice's
    /// aspect bound binds: [0.9, 1.5] and [1.45, 1.55].
    #[test]
    fn sphere_grid_steps_land_the_worst_triangle_at_delta() {
        use geom_core::Point3;
        let windows: [(f64, f64); 4] = [(-0.4, 0.4), (0.6, 1.0), (0.9, 1.5), (1.45, 1.55)];
        for (r, delta) in [(1.0_f64, 1e-2), (1.0, 1e-4), (0.02, 1e-5)] {
            for (lo, hi) in windows {
                let c = if lo <= 0.0 && hi >= 0.0 {
                    1.0
                } else {
                    lo.abs().min(hi.abs()).cos()
                };
                let (hu, hv) = sphere_grid_steps(delta, r, c);
                let spent = r * ((1.0 - (0.5 * hv).cos()) + c * c * (1.0 - (0.5 * hu).cos()));
                assert!(
                    hu <= SPHERE_CELL_ASPECT * hv * (1.0 + 1e-12),
                    "r {r} δ {delta} window [{lo}, {hi}]: aspect {} past the lemma's",
                    hu / hv
                );
                // Exactly δ where the equal split stands; from below,
                // to second order, where the aspect binds.
                let exact = hu < SPHERE_CELL_ASPECT * hv;
                assert!(
                    spent <= delta * (1.0 + 1e-6)
                        && spent >= delta * if exact { 1.0 - 1e-6 } else { 1.0 - hv * hv },
                    "r {r} δ {delta} window [{lo}, {hi}]: the steps spend {spent}"
                );
                let at = |u: f64, v: f64| {
                    Point3::new(r * v.cos() * u.cos(), r * v.cos() * u.sin(), r * v.sin())
                };
                // Bands from the widest latitude across the window.
                let widest = if c == 1.0 { -0.5 * hv } else { lo };
                let mut at_widest = 0.0_f64;
                let mut v0 = widest;
                while v0 + hv <= hi.max(widest + hv) + 1e-12 {
                    let (a, b, cc, d) =
                        (at(0.0, v0), at(hu, v0), at(0.0, v0 + hv), at(hu, v0 + hv));
                    for tri in [[a, b, cc], [b, d, cc], [a, b, d], [a, d, cc]] {
                        let cert = crate::cert::cert_sphere(Point3::origin(), r, tri);
                        assert!(
                            cert <= delta * (1.0 + 1e-9),
                            "r {r} δ {delta} band {v0}: a cell-half certifies at {cert}"
                        );
                        if v0 == widest {
                            at_widest = at_widest.max(cert);
                        }
                    }
                    v0 += hv.max((hi - lo) / 7.0);
                }
                // Off the equator the cell's own latitudes sit up to a
                // row inside the widest one, so the azimuth half falls
                // short by up to `tan φ·h_v` of itself; on it, only by
                // second order.
                let short = if c < 1.0 {
                    lo.tan() * hv
                } else {
                    2.0 * hu * hu
                };
                assert!(
                    at_widest >= delta * (1.0 - short),
                    "r {r} δ {delta} window [{lo}, {hi}]: the widest cell-half \
                     certifies at only {at_widest}"
                );
            }
        }
    }

    /// **The spheroid's theorem at [`spheroid_grid_steps`]**, prolate and
    /// oblate to 10:1 and at equal radii, on windows at the equator, at a
    /// pole, between, and from one to the other:
    ///
    /// - **the bound (✦) is spent to δ** at the end that binds and passed at
    ///   neither, and no other pair on it makes fewer cells;
    /// - **it holds**: every cell-half and pole-fan triangle across the
    ///   window is within δ of the spheroid, by a distance found by search,
    ///   and certifies ([`crate::cert::cert_spheroid`]) between the two;
    /// - **it is attained**: a cell-half centred on the end that binds would
    ///   stand δ off, short by second order in the steps. It is made here
    ///   to hold the bound, and is no face's (at a pole it runs past). A
    ///   bound loosened by a constant spends less than δ, and one tightened
    ///   past its proof puts that cell-half past it.
    #[test]
    fn spheroid_grid_steps_land_the_worst_triangle_at_delta() {
        use crate::cert::tests::farthest_inside_a_spheroid as farthest;
        use core::f64::consts::FRAC_PI_2;
        let windows = [
            (-0.4, 0.4),
            (0.0, FRAC_PI_2),
            (-FRAC_PI_2, FRAC_PI_2),
            (0.6, 1.0),
            (0.9, 1.5),
            (1.2, FRAC_PI_2),
        ];
        let frame = geom::Frame::new(
            geom_core::Point3::origin(),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        );
        for (a, c) in [(1.0, 10.0), (10.0, 1.0), (1.0, 2.0), (2.0, 1.0), (0.3, 0.3)] {
            let radii = geom::SpheroidRadii::fixture(a, c, geom_core::Tol::witness());
            let surface = geom::Surface::Spheroid { frame, radii };
            for (lo, hi) in windows {
                let (near, far) = if lo * hi <= 0.0 {
                    (0.0, f64::max(-lo, hi))
                } else {
                    (lo, hi)
                };
                for part in [1e-2, 1e-4] {
                    let delta = part * a.min(c);
                    let (hu, hv) = spheroid_grid_steps(delta, radii, (near.cos(), far.cos()));
                    let at = format!("a {a} c {c} window [{lo}, {hi}] δ {delta}");
                    // (✦), written out.
                    let scale = |v: f64| {
                        ((v.cos() / a).powi(2) + (v.sin() / c).powi(2))
                            .sqrt()
                            .recip()
                    };
                    let spent = |v: f64, p: f64, q: f64| scale(v) * (p + v.cos().powi(2) * q);
                    let (p, q) = (
                        2.0 * (0.25 * hv).sin().powi(2),
                        0.5 * (0.5 * hu).tan().powi(2),
                    );
                    let most = spent(near, p, q).max(spent(far, p, q));
                    assert!(
                        ((most - delta) / delta).abs() < 1e-9,
                        "{at}: the steps spend {most}"
                    );
                    for k in 1..200 {
                        let q1 = q * 0.02 * f64::from(k);
                        let p1 = [near, far]
                            .map(|v| delta / scale(v) - v.cos().powi(2) * q1)
                            .into_iter()
                            .fold(f64::INFINITY, f64::min);
                        assert!(
                            p1 * q1 <= p * q * (1.0 + 1e-9),
                            "{at}: ({p1}, {q1}) is coarser"
                        );
                    }
                    // The two halves of the cell centred at `m`, by either
                    // diagonal.
                    let cell = |m: f64| {
                        let p = |u: f64, v: f64| surface.eval(u, v);
                        let (v0, v1) = (m - 0.5 * hv, m + 0.5 * hv);
                        let (s, t, x, y) = (p(0.0, v0), p(hu, v0), p(0.0, v1), p(hu, v1));
                        [[s, t, x], [t, y, x], [s, t, y], [s, y, x]]
                    };
                    let mut middles: Vec<f64> = (0..=6)
                        .map(|k| lo + 0.5 * hv + (hi - lo - hv) * f64::from(k) / 6.0)
                        .collect();
                    middles.push(near + 0.5 * hv);
                    for m in middles {
                        for tri in cell(m) {
                            let (off, cert) = (
                                farthest(a, c, tri),
                                crate::cert::cert_spheroid(frame, radii, tri),
                            );
                            assert!(
                                off <= cert * (1.0 + 1e-9) && cert <= delta * (1.0 + 1e-9),
                                "{at}: the cell at {m} is {off} off and certifies at {cert}"
                            );
                        }
                    }
                    let binds = if spent(near, p, q) >= spent(far, p, q) {
                        near
                    } else {
                        far
                    };
                    let off = cell(binds)
                        .into_iter()
                        .map(|t| farthest(a, c, t))
                        .fold(0.0, f64::max);
                    let second = hu.powi(2) + hv.powi(2);
                    assert!(
                        off <= delta * (1.0 + 1e-9) && off >= delta * (1.0 - second),
                        "{at}: the worst cell-half is {off} off, {} short of δ over the steps' \
                         squares",
                        (1.0 - off / delta) / second
                    );
                }
            }
        }
    }

    /// **A conic's heights are its own over the interval**, and not its
    /// ends': a tilted circle and tilted ellipses, over arcs of 2.5 rad
    /// that turn in height inside, against a scan.
    #[test]
    fn a_tilted_conics_heights_turn_inside_its_interval() {
        use geom_core::{Point3, Size, Vec3};
        let tilted = geom::Frame::new(
            Point3::new(0.3, -0.2, 0.7),
            Vec3::new(1.0, 2.0, 2.0) * (1.0 / 3.0),
            Vec3::new(2.0, 1.0, -2.0) * (1.0 / 3.0),
        );
        let about = geom::Frame::new(Point3::new(0.1, 0.0, -0.4), Vec3::unit_z(), Vec3::unit_x());
        for (a, b) in [(0.8, 0.8), (2.0, 0.5), (0.5, 2.0)] {
            let conic = if a == b {
                geom::Curve3::Circle(geom::Circle::new(tilted, Size::fixture(a)))
            } else {
                geom::Curve3::Ellipse(geom::Ellipse::new(
                    tilted,
                    Size::fixture(a),
                    Size::fixture(b),
                ))
            };
            let height = |t: f64| (conic.eval(t) - about.origin()).dot(about.axis());
            let mut turned = 0;
            for k in 0..12 {
                let from = 0.5 * f64::from(k);
                let ends = height(from).max(height(from + 2.5));
                let (mut least, mut most) = (f64::INFINITY, f64::NEG_INFINITY);
                for i in 0..=2000 {
                    let z = height(from + 2.5 * f64::from(i) / 2000.0);
                    (least, most) = (least.min(z), most.max(z));
                }
                let (lo, hi) = conic_heights(&conic, (from, from + 2.5), about);
                assert!(
                    (lo - least).abs() < 1e-5 && (hi - most).abs() < 1e-5,
                    "{a} by {b} from {from}: [{lo}, {hi}] against [{least}, {most}]"
                );
                turned += usize::from(hi > ends + 0.05);
            }
            assert!(turned > 2, "{a} by {b}: {turned} arcs turn inside");
        }
    }

    /// **At equal radii the steps are the sphere's**, wherever the sphere's
    /// are its theorem's and not its aspect cap's: `h_v` to its rounding and
    /// `h_u` to second order in the steps.
    #[test]
    fn a_round_spheroids_steps_are_the_spheres() {
        for r in [0.02, 1.0, 50.0] {
            let radii = geom::SpheroidRadii::fixture(r, r, geom_core::Tol::witness());
            for near in [1.0, 0.9, 0.75] {
                for part in [1e-2, 1e-4, 1e-6] {
                    let sphere = sphere_grid_steps(part * r, r, near);
                    for far in [near, 0.5, 0.0] {
                        let (hu, hv) = spheroid_grid_steps(part * r, radii, (near, far));
                        assert!(
                            (hv / sphere.1 - 1.0).abs() < 1e-14,
                            "{hv} against {}",
                            sphere.1
                        );
                        assert!(
                            (hu / sphere.0 - 1.0).abs() < hu.powi(2),
                            "{hu} against {}",
                            sphere.0
                        );
                    }
                }
            }
        }
    }

    /// [`torus_grid_steps`] spends EXACTLY `target` of the bound (★)
    /// on a cell-half — `(A·hu² + 2B·hu·hv + C·hv²)/8 == target` — at
    /// the aspect `hu·√A == hv·√C` the closed-form optimum names, and
    /// in the uncapped regime both steps sit strictly inside the
    /// per-direction sagitta steps, which is what makes a rim or
    /// meridian edge's torus count the one that binds (the boundary
    /// and the grid coincide). The first equality is the row that goes
    /// red if a constant drifts: a bound ten times too loose passes
    /// every certifier and fails this.
    #[test]
    fn torus_grid_steps_meet_the_bound_with_equality() {
        let cases: &[(f64, f64)] = &[(0.30, 0.07), (2.0, 0.5), (1.2, 1.0), (50.0, 1.0)];
        for &(major, minor) in cases {
            for &target in &[1e-6_f64, 1e-4, 1e-2] {
                let (hu, hv) = torus_grid_steps(target, major, minor);
                let (a, b, c) = (major + minor, minor, minor);
                let spent = (a * hu * hu + 2.0 * b * hu * hv + c * hv * hv) / 8.0;
                assert!(
                    ((spent - target) / target).abs() < 1e-12,
                    "R {major} r {minor} target {target}: the steps spend {spent} of the bound"
                );
                assert!(
                    ((hu * a.sqrt() - hv * c.sqrt()) / (hv * c.sqrt())).abs() < 1e-12,
                    "R {major} r {minor}: the aspect is off the optimum"
                );
                assert!(hu < sagitta_step(target, a) && hv < sagitta_step(target, c));
                // The cost against the per-direction sagitta, in cells.
                let naive = curvature_step(target, a) * curvature_step(target, c);
                let ratio = naive / (hu * hv);
                let beta = (minor / a).sqrt();
                assert!(((ratio - 2.0 * (1.0 + beta)) / ratio).abs() < 1e-12);
                assert!(ratio > 2.0 && ratio < 2.0 + core::f64::consts::SQRT_2);
            }
        }
    }

    /// [`torus_grid_steps`] and [`crate::cert::cert_torus`] are an
    /// INVERSE PAIR through one arithmetic: the certifier's own bound
    /// (`cert::torus_chord_bound`, which `cert_torus` evaluates at a
    /// triangle's window sups and extents) on a cell-half of the
    /// sizing's steps at the whole-tube sups is exactly `target`. A
    /// loosening of the certifier's constant alone passes every
    /// per-triangle row and reds this one.
    #[test]
    fn torus_grid_steps_and_cert_torus_are_an_inverse_pair() {
        let cases: &[(f64, f64)] = &[(0.30, 0.07), (2.0, 0.5), (1.2, 1.0), (50.0, 1.0)];
        for &(major, minor) in cases {
            for &target in &[1e-6_f64, 1e-4, 1e-2] {
                let (hu, hv) = torus_grid_steps(target, major, minor);
                let certified = crate::cert::torus_chord_bound(major + minor, minor, minor, hu, hv);
                assert!(
                    ((certified - target) / target).abs() < 1e-12,
                    "R {major} r {minor} target {target}: the certifier reads {certified} on \
                     the sizing's own cell-half"
                );
            }
        }
    }

    /// VERBS-TESSFOLD review probe (PR #1045): the fold's analytic
    /// audit re-derived inside the tree, from the scenes' constants and
    /// nothing observed. `hollowring`'s two wall sizes, the
    /// `tube_along_arc` reference pair, and `diecomposed`'s pip-rim
    /// blend tori are exactly what [`torus_grid_steps`] prices — the
    /// rim torus's major radius and arc are derived here from the
    /// rolling-ball construction (ball tangent to the top plane and
    /// externally tangent to the cavity sphere), so no number in this
    /// row was read off a CSV first.
    #[test]
    fn tessfold_r1_torus_rows_rederive_from_scene_constants() {
        use core::f64::consts::PI;
        let tris = |delta: f64, major: f64, minor: f64, uspan: f64, vspan: f64| {
            let (hu, hv) = torus_grid_steps(delta, major, minor);
            2 * turn_count(uspan, hu).unwrap() * turn_count(vspan, hv).unwrap()
        };
        // hollowring (demos/tour/src/ring.rs): R = 0.30, walls
        // r_i = 0.05 / r_o = 0.07, delta = 2e-3; each wall is two
        // half-tube faces (uspan 2*pi, vspan pi).
        assert_eq!(tris(2e-3, 0.30, 0.05, 2.0 * PI, PI), 980);
        assert_eq!(tris(2e-3, 0.30, 0.07, 2.0 * PI, PI), 1_248);
        // tube_along_arc (demos/tour/src/tube.rs): R = 2, r = 0.5,
        // delta = 1e-2, arc T1 - T0 = 1.5.
        assert_eq!(tris(1e-2, 2.0, 0.5, 1.5, PI), 420);
        // diecomposed pip-rim blend (demos/tour/src/diefillet.rs):
        // RIM_R = 0.02 ball between the face plane and the
        // PIP_R = 0.09 cavity sphere whose centre stands
        // d = PIP_R - PIP_H = 0.04 off the plane; centre circle
        // rho = sqrt((R+r)^2 - (d+r)^2), arc acos((d+r)/(R+r));
        // delta = 5e-3, full rim (uspan 2*pi).
        let (pip_r, pip_h, rim_r) = (0.09_f64, 0.05, 0.02);
        let d = pip_r - pip_h;
        let major = ((pip_r + rim_r).powi(2) - (d + rim_r).powi(2)).sqrt();
        let vspan = ((d + rim_r) / (pip_r + rim_r)).acos();
        assert_eq!(tris(5e-3, major, rim_r, 2.0 * PI, vspan), 72);
    }

    /// **A step function answers its theorem past the cap.** At a target
    /// where each theorem's step is wider than the cap (up to
    /// a whole turn, and the vacuous `+∞`), each step is its closed form,
    /// bit for bit, and spends exactly the target of its bound; the
    /// certificate of a cell or chord at that step holds it. A step
    /// function that caps its own answer at any width under the step
    /// fails here, whichever function it is.
    #[test]
    #[allow(clippy::float_cmp)] // the closed forms are the same expressions
    fn every_step_function_answers_its_theorem_past_the_cap() {
        use geom_core::Point3;
        let cap = turn_step(f64::INFINITY);
        // The sagitta, to a whole turn and past it.
        for (target, rho) in [(0.5_f64, 1.0_f64), (1.5, 1.0), (1.99, 1.0), (3.0, 2.0)] {
            let h = sagitta_step(target, rho);
            assert!(
                h > cap,
                "δ/ρ {}: the theorem's step {h} is past the cap",
                target / rho
            );
            assert_eq!(
                h,
                4.0 * geom_core::Real::asin((target / (2.0 * rho)).sqrt()),
                "sagitta closed form"
            );
            let sag = rho * (1.0 - (0.5 * h).cos());
            assert!(
                ((sag - target) / target).abs() < 1e-12,
                "δ/ρ {}: the chord at the sagitta step sags {sag}",
                target / rho
            );
        }
        assert_eq!(sagitta_step(2.5, 1.0), f64::INFINITY, "vacuous past 2ρ");
        assert_eq!(
            sagitta_step(2.0, 1.0),
            core::f64::consts::TAU,
            "a whole turn at 2ρ"
        );
        // The curvature step and the ellipse's, which is it on `R_eff`.
        let h = curvature_step(1.0, 1.0);
        assert!(
            h > cap && (h * h / 8.0 - 1.0).abs() < 1e-15,
            "curvature step {h}"
        );
        let (a, b, target) = (1.0_f64, 0.9_f64, 0.2_f64);
        let ellipse = geom::Ellipse::new(
            geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        );
        let h = ellipse_step(target, &ellipse);
        assert!(h > cap, "the ellipse's step {h} is past the cap");
        assert_eq!(
            h,
            curvature_step(target, a * (a / b) * (a / b)),
            "ellipse closed form"
        );
        let p = |t: f64| (a * t.cos(), b * t.sin());
        let mut worst = 0.0_f64;
        for start in [0.0, 0.4, 1.3, 2.9] {
            let (p0, p1) = (p(start), p(start + h));
            for k in 1..64 {
                let q = p(start + h * f64::from(k) / 64.0);
                let w = (p1.0 - p0.0, p1.1 - p0.1);
                worst = worst.max(((q.0 - p0.0) * w.1 - (q.1 - p0.1) * w.0).abs() / w.0.hypot(w.1));
            }
        }
        assert!(
            worst <= target,
            "an ellipse chord at its step deviates {worst}"
        );
        // The spiric's, on its closed-form sup.
        let (major, minor, offset) = (1.0_f64, 0.25_f64, 0.1_f64);
        let target = 0.5;
        let sup = geom::spiric_curvature_sup(major, minor, offset);
        let h = spiric_step(target, major, minor, offset);
        assert!(h > cap, "the spiric's step {h} is past the cap");
        assert_eq!(h, curvature_step(target, sup), "spiric closed form");
        // The cone's: a rim chord at its widest radius sags exactly δ.
        let (half_angle, rho_max, target) = (0.6_f64, 1.0_f64, 0.4_f64);
        let slope = geom::ConeSlope::fixture_half_angle(half_angle);
        let h = cone_grid_step(target, slope, rho_max);
        assert!(h > cap, "the cone's step {h} is past the cap");
        assert_eq!(
            h,
            sagitta_step(target, rho_max * slope.cos()),
            "cone closed form"
        );
        let v_max = rho_max / half_angle.sin();
        let rim = crate::cert::cert_cone(
            slope,
            [[0.0, v_max], [h, v_max], [0.0, 0.9 * v_max]],
            [false; 3],
        );
        assert!(
            ((rim - target) / target).abs() < 1e-9,
            "the cone's rim cell-half certifies at {rim}"
        );
        // The sphere's, both branches.
        let r = 1.0;
        let (hu, hv) = sphere_grid_steps(0.5, r, 1.0);
        assert!(
            hu > cap && hv > cap,
            "the sphere's equal split ({hu}, {hv}) is past the cap"
        );
        assert_eq!((hu, hv), (sagitta_step(0.25, r), sagitta_step(0.25, r)));
        let at = |u: f64, v: f64| Point3::new(v.cos() * u.cos(), v.cos() * u.sin(), v.sin());
        let half = [at(0.0, -0.5 * hv), at(hu, -0.5 * hv), at(0.0, 0.5 * hv)];
        let cell = crate::cert::cert_sphere(Point3::origin(), r, half);
        assert!(
            cell <= 0.5 * (1.0 + 1e-9),
            "the sphere's cell-half certifies at {cell}"
        );
        let c = 0.3_f64;
        let (hu, hv) = sphere_grid_steps(0.5, r, c);
        let aspect_hv = curvature_step(
            0.5,
            r * SPHERE_CELL_ASPECT.mul_add(SPHERE_CELL_ASPECT * c * c, 1.0),
        );
        assert!(
            hv > cap,
            "the sphere's aspect branch's {hv} is past the cap"
        );
        assert_eq!(
            (hu, hv),
            (SPHERE_CELL_ASPECT * aspect_hv, aspect_hv),
            "aspect branch"
        );
        // The torus's (★): the steps spend the target exactly, and a
        // cell-half on the outer equator certifies at it.
        let (major, minor, target) = (1.0_f64, 0.25_f64, 0.5_f64);
        let (hu, hv) = torus_grid_steps(target, major, minor);
        assert!(
            hu > cap && hv > cap,
            "the torus's steps ({hu}, {hv}) are past the cap"
        );
        let spent = ((major + minor) * hu * hu + 2.0 * minor * hu * hv + minor * hv * hv) / 8.0;
        assert!(
            ((spent - target) / target).abs() < 1e-12,
            "the torus spends {spent}"
        );
        let cell = crate::cert::cert_torus(
            major,
            minor,
            [[0.0, -0.5 * hv], [hu, -0.5 * hv], [0.0, 0.5 * hv]],
        );
        assert!(
            cell <= target * (1.0 + 1e-9),
            "the torus's cell-half certifies at {cell}"
        );
    }

    /// **A quarter, a half and a whole turn take 2, 4 and 8 pieces**
    /// however the window was read: exactly, a few ulps either side, or
    /// `1e-9` either side, at the cap and at any theorem step wider than
    /// it (`+∞`, a vacuous one, included). At an eighth of a turn the
    /// cap would count a quarter turn read one ulp long as 3 pieces.
    #[test]
    fn a_whole_eighth_of_a_turn_counts_alike_however_it_was_read() {
        let eighth = core::f64::consts::TAU / PIECES_PER_TURN;
        for k in [2_usize, 4, 8] {
            #[allow(clippy::cast_precision_loss)]
            let exact = k as f64 * eighth;
            let (mut up, mut down) = (exact, exact);
            let mut windows = vec![exact, exact + 1e-9, exact - 1e-9];
            for _ in 0..4 {
                (up, down) = (up.next_up(), down.next_down());
                windows.extend([up, down]);
            }
            for window in windows {
                for step in [turn_step(f64::INFINITY), 1.0, 3.0, f64::INFINITY] {
                    assert_eq!(
                        turn_count(window, step),
                        Ok(k),
                        "{k} eighths read as {window:e} at the step {step}"
                    );
                }
            }
        }
    }

    /// **The margin the cap's value buys, for every whole eighth of a turn
    /// up to a whole turn.** A window of `k` eighths is `k − k/9` pieces of
    /// the cap: `k/9` of a piece under its count `k`, `1 − k/9` over the
    /// count below. Lengthened by just under the first or shortened by just
    /// under the second it still counts `k`; by just over either it does
    /// not. A cap anywhere else in `(turn/8, turn/7)` moves one of the two
    /// margins by more than this row's `10⁻⁶` of a piece.
    #[test]
    fn every_whole_eighth_sits_a_ninth_of_a_piece_off_its_counts_edges() {
        let eighth = core::f64::consts::TAU / PIECES_PER_TURN;
        let slack = 1e-6;
        for k in 1..=8_u32 {
            let window = f64::from(k) * eighth;
            let (above, below) = (f64::from(k) / 9.0, 1.0 - f64::from(k) / 9.0);
            let cap = turn_step(f64::INFINITY);
            let count = |pieces: f64| turn_count(window + pieces * cap, f64::INFINITY);
            let k = k as usize;
            assert_eq!(count(0.0), Ok(k), "{k} eighths");
            assert_eq!(
                count(above - slack),
                Ok(k),
                "{k} eighths, lengthened just under {above}"
            );
            assert_eq!(
                count(above + slack),
                Ok(k + 1),
                "{k} eighths, lengthened just over {above}"
            );
            assert_eq!(
                count(-(below - slack)),
                Ok(k),
                "{k} eighths, shortened just under {below}"
            );
            // One eighth shortened past its lower margin is no window.
            if k > 1 {
                assert_eq!(
                    count(-(below + slack)),
                    Ok(k - 1),
                    "{k} eighths, shortened just over {below}"
                );
            }
        }
    }

    /// **The cap is 9/64 of a turn, bit for bit**: `turn_step(+∞)`, the
    /// turn read from its home times [`MAX_ANGULAR_TURNS`], is the
    /// expression `τ·(N + 1)/N²` it is derived as.
    #[test]
    fn the_cap_is_nine_sixty_fourths_of_a_turn() {
        let derived =
            core::f64::consts::TAU * (PIECES_PER_TURN + 1.0) / (PIECES_PER_TURN * PIECES_PER_TURN);
        assert_eq!(turn_step(f64::INFINITY).to_bits(), derived.to_bits());
        assert_eq!(MAX_ANGULAR_TURNS, 9.0 / 64.0);
    }

    /// **A step that is not a length refuses through the angular count**,
    /// before the cap is taken: `f64::min` would answer the cap for a
    /// NaN and count it. A vacuous step is the cap's count.
    #[test]
    fn a_poisoned_step_refuses_through_the_angular_count() {
        for step in [f64::NAN, -0.0, -1.0, f64::NEG_INFINITY] {
            assert!(
                matches!(
                    turn_count(1.0, step),
                    Err(TessellateError::StepNotPositive { .. })
                ),
                "the step {step} is counted as {:?}",
                turn_count(1.0, step)
            );
        }
        let poisoned = sagitta_step(f64::NAN, 1.0);
        assert!(
            matches!(
                turn_count(1.0, poisoned),
                Err(TessellateError::StepNotPositive { .. })
            ),
            "a NaN target's sagitta step is counted"
        );
        assert_eq!(sagitta_step(2.5, 1.0), f64::INFINITY, "a vacuous sagitta");
        assert_eq!(turn_count(core::f64::consts::TAU, f64::INFINITY), Ok(8));
    }

    /// [`ceil_count`]'s documented edges at the boundary rather than
    /// through a whole tessellation (`tests/errors.rs` reaches
    /// `ResolutionOverflow` only end-to-end): the floor of 1, and the
    /// AT-the-cap refusal — `MAX_COUNT` itself refuses, it is not the
    /// last accepted value.
    #[test]
    fn ceil_count_floors_at_one_and_refuses_at_the_cap() {
        assert!(ceil_count(1.0, 10.0) == Ok(1));
        assert!(ceil_count(MAX_COUNT - 1.0, 1.0) == Ok(16_777_215));
        assert!(matches!(
            ceil_count(MAX_COUNT, 1.0),
            Err(TessellateError::ResolutionOverflow { .. })
        ));
    }

    /// **A step that is not a length refuses as a kernel defect, never
    /// as a count** (D303). A step with its sign bit set, or NaN, used to
    /// floor to one chord: `span/step` is negative and finite, and
    /// `ceil` of it is below 1. `+0.0` stays the overflow it is (the
    /// underflow end of a positive step), and `+∞` stays the one cell of
    /// the zero-curvature reading.
    #[test]
    fn a_step_that_is_not_a_length_refuses_before_any_count() {
        for step in [-1.0, -0.0, -1e-300, f64::NEG_INFINITY, f64::NAN] {
            assert!(
                matches!(
                    ceil_count(1.0, step),
                    Err(TessellateError::StepNotPositive { .. })
                ),
                "step {step}: {:?}",
                ceil_count(1.0, step)
            );
        }
        assert!(matches!(
            ceil_count(1.0, 0.0),
            Err(TessellateError::ResolutionOverflow { .. })
        ));
        assert!(ceil_count(1.0, f64::INFINITY) == Ok(1));
        assert!(ceil_count(core::f64::consts::PI, 0.5) == Ok(7));
    }
}
