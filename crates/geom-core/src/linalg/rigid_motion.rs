//! The rigid-motion **witness**: a proper rigid motion of 3-space —
//! orthonormal linear part, determinant +1, every number finite —
//! whose rigidity was established where it was BUILT, carried as a
//! type so the fact survives a function boundary instead of being
//! re-derived from twelve numbers at every door that moves geometry.
//!
//! A motion places the world frame: [`RigidMotion::origin`] and the
//! axes [`RigidMotion::u`], [`RigidMotion::v`], [`RigidMotion::w`] are
//! where it sends the coordinate origin and `x̂`, `ŷ`, `ẑ`
//! ([`RigidMotion::to_affine`]). A carrier's placement (`geom::Frame`)
//! holds one, so a carrier's frame is rigid as a property of its type.
//!
//! # What the witness means, at every scalar
//!
//! - `u`, `v` and `w` are [`UnitVec3`] witnesses, pairwise orthogonal
//!   and right-handed by construction — produced by a decision, by a
//!   product that is exact in the reals, or by a rigid motion acting
//!   on a witness — never by a caller asserting that three vectors it
//!   held happened to be orthonormal. For a motion MINTED by
//!   construction, and products and inverses of minted motions, read
//!   per scalar (a motion carried across scalars means what its
//!   crossing says, "Crossing scalars" below):
//!   - at `f64`, the rotation nearest the stored columns, which stand
//!     off it by a few roundings however the motion was made ("The mint
//!     invariant" below);
//!   - at `Interval`, an enclosure of ONE rigid motion per point of
//!     the box its inputs enclose: the entries are wide, and what is
//!     rigid is each motion they enclose, not the box;
//!   - at `Sym`, the same, with the expressions carried;
//!   - at `Dual`, a rigid value channel with the tangent the
//!     construction's own arithmetic transports.
//! - **A motion ADMITTED at the `f64` door** is the rotation nearest the
//!   map it was given ([`RigidMotion::check_rigid`], "The `f64` door").
//! - The origin and every entry are finite numbers: each mint and the
//!   `f64` door ask it exactly at every scalar ([`Real::is_bounded`]:
//!   both endpoints at an enclosure); a non-finite linear entry poisons
//!   the door's margins.
//!
//! As for the direction witness, this is not a bit-for-bit claim that
//! the three columns are exactly orthonormal — it is the claim that no
//! step between the construction and this value could have unmade the
//! fact. In particular nothing re-derives rigidity from the entries:
//! at `Interval`, `cos θ` and `sin θ` of a widened angle are two
//! independent brackets, so the entries' own `c·c − 1` and `c0·c1`
//! enclose intervals around zero that no band below their width
//! decides, although every motion they enclose is rigid.
//!
//! # The mints by construction
//!
//! Each decides only finiteness, and names what was not finite
//! ([`RigidMotionError::NonFinite`]):
//!
//! - [`RigidMotion::translation`];
//! - [`RigidMotion::rotation`] — about a [`UnitVec3`] through the
//!   coordinate origin — and [`RigidMotion::rotation_then_translation`],
//!   the same rotation with a translation stored verbatim beside it;
//! - [`RigidMotion::rotation_about_axis`] — about a [`UnitVec3`]
//!   through a point — and [`RigidMotion::rotation_about_normalized_axis`],
//!   [`Affine3::rotation_about_axis`]'s arithmetic about a raw axis it
//!   normalizes;
//! - [`RigidMotion::rotation_by`] and
//!   [`RigidMotion::rotation_about_axis_by`] — the same by an
//!   [`Angle`], whose sine and cosine are its written fraction of a
//!   turn's where it has one ([`Angle::from_turns`]);
//! - [`RigidMotion::turned`] — the world frame at an origin turned a
//!   written fraction of a turn ([`Turns`]) about a [`UnitVec3`];
//! - the exact half-turns [`RigidMotion::half_turn_x`],
//!   [`RigidMotion::half_turn_y`], [`RigidMotion::half_turn_z`] and
//!   the exact world frames [`RigidMotion::axes_xy`],
//!   [`RigidMotion::axes_yz`], [`RigidMotion::axes_zx`] (these, and
//!   [`RigidMotion::turned`], store the caller's `origin` and decide
//!   nothing at all);
//! - [`RigidMotion::translated`] — a motion followed by a translation,
//!   its axes kept;
//! - [`RigidMotion::compose`] — products of witnesses are not decided
//!   again;
//! - [`RigidMotion::inverse`] — the transpose;
//! - [`RigidMotion::relative`] — `a⁻¹ ∘ b` between two placements in one
//!   frame, through the two above;
//! - [`RigidMotion::world_at`] — the world frame with its axes stated,
//!   not computed;
//! - [`RigidMotion::standing_at`] and [`RigidMotion::turn_alone`] — a
//!   motion's turn with another origin, or none;
//! - [`RigidMotion::with_signed_axes`] — a frame's own axes, signed and
//!   permuted;
//! - [`RigidMotion::spun_about`] — a frame's axes turned about a
//!   [`UnitVec3`] by an [`Angle`], its origin kept;
//! - [`RigidMotion::aimed`] — the frame whose `w` is a [`UnitVec3`], its
//!   `u` and `v` the images of `x̂` and `ŷ` under the shortest turn
//!   carrying `ẑ` (or `−ẑ`) onto it, rational in its components;
//!
//! # The mints that decide nothing
//!
//! - [`RigidMotion::squared`] — a stated axis over its length and a
//!   stated reference's part square to it (`square_part`) over its own, poison where
//!   either is zero; [`RigidMotion::squared_about`], the same about a
//!   unit axis the caller already holds. Both are banned in production (`clippy.toml`): a frame there is a
//!   decided mint's or the next door's;
//! - [`RigidMotion::squared_about_stated`] — `squared_about` with
//!   stated directions read as `squared` reads them: the production door
//!   for a frame about an axis the caller holds;
//! - [`RigidMotion::with_origin`], [`RigidMotion::carried_by`] and
//!   [`RigidMotion::reflected_by`] — a frame placed elsewhere, or its
//!   image under a motion or a [`Reflection`];
//! - [`RigidMotion::reversed`], [`RigidMotion::reversed_as_difference`],
//!   [`RigidMotion::rolled`], [`RigidMotion::quarter_turned`],
//!   [`RigidMotion::half_turned`] and [`RigidMotion::with_signed_axes`]
//!   — a frame's own axes negated and permuted;
//! - [`RigidMotion::spun_toward`] — a frame turned in its own `uv`
//!   plane toward a sketch direction, normalized once;
//! - [`RigidMotion::select_le_zero`] — one of two frames by a sign.
//!
//! **An axis-aligned frame is a written turn.** An exact axis
//! ([`UnitVec3::exact_x`] and its siblings) turned by a whole number
//! of quarter turns has columns of `0` and `±1` exactly at every
//! scalar, and a product of such turns is not decided again, so every
//! frame whose axes are signed basis vectors is reached with no
//! decision: `(x̂, ẑ)` is a quarter turn about `x̂`. The named
//! half-turns and world frames are shortcuts for the commonest of
//! them. A motion composed with such a turn (`frame.compose(turn)`)
//! is the same turn in the frame's own coordinates, exact in those
//! coordinates and as rounded as the frame is in the world's.
//! [`RigidMotion::gram_schmidt`] is for a pair the caller computed.
//!
//! The rotation mints take their axis as a witness and do not
//! normalize it a second time ([`Mat3::rotation_about`]'s Rodrigues
//! form over the axis as given).
//!
//! # The decided mints
//!
//! - [`RigidMotion::gram_schmidt`] — a computed pair,
//!   orthonormalized: `u` keeps its direction, `v` yields its
//!   component along `u`. Two decisions, under the caller's own
//!   funnel name.
//! - [`RigidMotion::from_aim_and_reference`] — an aim already held as
//!   a witness plus an arbitrary reference: the reference's residual
//!   perpendicular to the aim is decided into `u`, `v` is `aim × u`,
//!   and `w` is the aim's direction. It exists so that axis is not
//!   decided a second time.
//! - [`RigidMotion::from_axis_and_reference`] — the same roles when
//!   the axis is RAW: the axis is decided first and its direction is
//!   `w`'s, the reference yields to it.
//! - [`RigidMotion::from_stated_directions`] — the same two directions
//!   as a file or a saved document states them, at `f64`: kept as stated
//!   where nothing brings them nearer square, so a frame once read is
//!   written and read again bit for bit.
//! - [`RigidMotion::least_turn`] — the least turn carrying one
//!   direction witness onto another, with no normalized axis and no
//!   angle (the quaternion matrix near the pole, the Rodrigues form away
//!   from it, chosen by width, W1), decided over the arm it is consumed
//!   over: its pole verdict (the chord from the pole, levered) and its
//!   conditioning (its lever against the run's rounding reach, read
//!   through [`Tol::rounding_reach`](crate::Tol::rounding_reach)). The
//!   one least-turn mint (fork 270).
//! - [`RigidMotion::least_turn_selected`] — the same mint's body and
//!   pole verdict with no conditioning, for a turn that only selects
//!   (a choice no claim consumes). Its callers, the path sweep's station
//!   step and the chart a face's frame or a datum mints before what it
//!   carries is read, are held by `scripts/gates/least-turn-selected.sh`.
//! - [`RigidMotion::turned_onto`] — a written frame turned about its
//!   own origin by that minimal rotation, carrying its `w` onto a
//!   direction: the frame across a direction with no stated reference.
//!   It decides through [`RigidMotion::least_turn`], over the lever its
//!   caller passes: the same two verdicts.
//!
//! No axis of a stored frame is truer than another, and none is the
//! exact cross product of the other two: [`RigidMotion::to_affine`] uses
//! the three as stored. A direction a caller holds beside the frame it
//! minted about it is the frame's `w` to a rounding, at a point scalar,
//! and not its bits.
//!
//! # The mint invariant
//!
//! **A frame's axes are the rotation nearest them, and every frame is a
//! rotation by its construction**: at a point scalar the numbers it
//! stores stand within a few units of roundoff of that rotation, however
//! many products made it, so no chain drifts and nothing measures how far
//! off a frame is. (A symbolic form read at a second value of its
//! parameters is no stored frame: `stepped` says what it is.) The
//! principle is structural: a frame's axes are a `held::Axes`, a type
//! whose fields are private to one small module, so a mint cannot store
//! axes any other way, and that module's doc lists its doors. An image of
//! a frame and a turn take one step of the polar iteration,
//! `M − ½·M·(MᵀM − I)`: where the columns `M` are off by `η` the step
//! leaves `O(η²)`, so what is stored is off by the step's own rounding.
//! A frame from an axis and a reference has every column over its own
//! length, the axis too, however it was held. A frame read from two stated
//! directions is so corrected while that brings its axes nearer square
//! (`held::Axes::stated`).
//!
//! **Over the reals neither correction moves anything**: the columns are
//! a rotation already. So each is a posed reading of the scalar
//! ([`Real::nearest_rotation`], [`Real::nearest_unit`]): a point value
//! takes it, a derivative or a symbolic form stays the plain columns' own,
//! and at an enclosure scalar, where the construction's argument covers
//! every value enclosed, the columns are stored as it made them.
//! `mint_rows` holds
//! every mint to `MINT_UNITS` against the exact distance of all three
//! columns from their polar factor (`crate::test_support::polar_distances`).
//!
//! # Crossing scalars
//!
//! **A frame enters a lane only by being minted there**: by an exact
//! mint or a decided mint over inputs held at that scalar, at `f64` by
//! the `f64` door, or by a mint above that decides nothing. No read
//! carries a frame into a lane. What a frame's entries mean is its
//! scalar's [`Witness`](crate::Witness) kind: at an `Inexact` scalar
//! (`f64`, a dual over it) they are the rounding of one rotation, at an
//! `Exact` one (`Interval`, the duals and symbolic forms over it) they
//! enclose it.
//!
//! **Two reads take a frame out of the lane that holds it**:
//!
//! - **its point value**, down to `f64` ([`RigidMotion::point_value`]);
//! - **its enclosure, to `Interval`** (`RigidMotion`'s walk):
//!   from `Interval` the frame itself;
//!   from `Dual` or `Sym` over an enclosure each component's bracket,
//!   the claim the frame's value channel already makes; and from `f64`
//!   the polar factor of the stored entries, the rotation nearest them,
//!   enclosed entry by entry with no decision
//!   ([`Real::enclose_rotation`], whose doc carries the bound): about an ulp
//!   of each entry on a stated frame, a frame whose entries are exactly
//!   orthonormal a point.
//!
//! **No read carries a frame into `Dual` or `Sym` from another
//! scalar's lane.** A frame at a scalar that carries derivatives or
//! forms holds the rotation in those channels, and no read of another
//! lane's frame supplies them; a computation there
//! mints its frames there. a walk across witness kinds into any
//! target but `Interval` is a kernel defect: it fails a debug
//! assertion, and a release build answers the frame poisoned. Within
//! one kind a walk carries the entries as they are, the same
//! claim at another spelling of the scalar.
//!
//! **The polar read's poison arm is unreachable from a stored frame.**
//! It answers poison where `η` is not below ½ or the determinant is not
//! certified positive, and every mint stores a rotation within its
//! rounding, so a whole frame stored at `f64` never reaches it; a frame
//! that does was built off the mints, and a walk fails a debug
//! assertion on it (`a_reflected_frame_lifted_to_an_enclosure_poisons`).
//!
//! A skin's carry, over a path that is a constant of the model, chooses
//! each station's roll at `f64` as one reference vector, and the
//! station's frame is minted at the scalar from the path's tangent read
//! there and that vector. A frame built by a decision over the
//! document's variables is minted at the lane scalar, where it carries
//! its inputs' dependence on the variables (Ev on #5068, 2026-10-14);
//! no map of a frame decided at `f64` stands for it.
//!
//! An arbitrary map of the twelve numbers could unmake the witness
//! (negating every component leaves `w` opposed to `u × v`), so the
//! scalar map is a lift: it keeps each entry's point. The exact read
//! down to `f64` is closure-free:
//!
//! - [`RigidMotion::point_value`] — any scalar to `f64`, every
//!   component through [`SpanLocate::point_value`], `None` where one
//!   has no single finite `f64`: the read a structure selected at
//!   `f64` makes of a motion held at a lane scalar.
//!
//! # The `f64` door
//!
//! [`RigidMotion::check_rigid`] admits a raw [`Affine3`] at `f64` — a
//! matrix a caller holds (the viewer's placement gesture, a library
//! caller's matrix): the map's seven rigidity margins (three column
//! norms, three pairwise orthogonalities, the determinant), each zero
//! within its own rounding, then its translation's finiteness. It admits
//! the map as the rotation nearest it and refuses any other [`RigidMotionError::NotRigid`],
//! naming the margin; it decides nothing, against no band. It is the one
//! door from twelve numbers into the type, and it exists at `f64` alone:
//! at a box scalar no door re-derives a motion's rigidity from its
//! entries, and every motion there is minted by its construction.
//!
//! There is deliberately **no** door that takes rigidity on trust: a
//! caller holding a map it believes is rigid has either a construction
//! to name — then a mint above IS that construction — or twelve numbers,
//! and then [`RigidMotion::check_rigid`] is the decision.
//!
//! # What is NOT this type
//!
//! [`Affine3`] stays the general affine map: a motion CONVERTS into one
//! ([`RigidMotion::to_affine`]), and an [`Affine3`] read back off a body
//! is a placement, not a witness. There is no scale here, and a mirror
//! is a type of its own ([`Reflection`]). The geometry carriers' frames are this
//! type (`geom::Frame` holds one), and a line's `dir` is a [`UnitVec3`]
//! its parameter runs along in metres. Two other types in the
//! workspace are called frames and are different things:
//! `editor-core`'s placement `Frame` stores a general linear part, so
//! an improper map stays representable and refusable, and `sweep`'s
//! revolve `AxisFrame` is the sketch-to-world map of a 2-D revolve.
//!
//! The order of the axes and the roll convention that fixes them have
//! one home, [`frame`](super::frame)'s module docs; nothing is
//! restated here.

use crate::decision::Names;
use crate::linalg::{
    Affine3, Angle, Mat3, Point3, Reflection, Turns, UnitVec2, UnitVec3, UnitVec3Error, Vec2, Vec3,
};
use crate::predicate::{ArmEnds, Band, Decide, Indeterminate, Lever, Margin, Sign};
use crate::real::Real;
use crate::spline::SpanLocate;
use crate::tolerance::{RoundingReach, Tol};

/// The bound the suites hold every stored frame to, in units of roundoff
/// ([module docs](self), "The mint invariant"): a statement of what
/// construction keeps, read by nothing.
#[cfg(test)]
const MINT_UNITS: u32 = 4;

/// **A motion that cannot be non-rigid.** An origin and a right-handed
/// orthonormal triple; the only spellings are the mints the
/// [module docs](self) list, and the fields are private, so a
/// placement built from one is rigid as a property of the TYPE rather
/// than of the caller's diligence.
///
/// A non-orthonormal "frame" is not poison — it is a well-defined skew
/// map, which is exactly what makes it dangerous: the sketch
/// coordinates drawn on it are silently sheared and every length
/// measured through it is silently scaled, with no refusal anywhere.
/// That failure is unrepresentable here rather than asserted.
///
/// No `PartialEq`: comparison is the predicate layer's job, as for
/// every linalg type here.
///
/// The fields are not reachable from outside this module, so three
/// directions nobody assembled here cannot become a motion. Every
/// value below is well typed and every name below exists — privacy is
/// the single reason this does not compile:
///
/// ```compile_fail
/// use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};
/// geom_core::decisions! { enum Asked { Axis } }
/// let band = Band::linear(Tol::witness()).unwrap();
/// let x = UnitVec3::new(Vec3::unit_x(), Asked::Axis, band).unwrap();
/// let y = UnitVec3::new(Vec3::unit_y(), Asked::Axis, band).unwrap();
/// let z = UnitVec3::new(Vec3::unit_z(), Asked::Axis, band).unwrap();
/// let f: RigidMotion<f64> = RigidMotion { origin: Point3::origin(), u: x, v: y, w: z };
/// ```
///
/// The lines before the last compile and run, so the last is what fails:
///
/// ```
/// use geom_core::{Band, Tol, UnitVec3, Vec3};
/// geom_core::decisions! { enum Asked { Axis } }
/// let band = Band::linear(Tol::witness()).unwrap();
/// let x: UnitVec3<f64> = UnitVec3::new(Vec3::unit_x(), Asked::Axis, band).unwrap();
/// ```
///
/// and the mint that takes a perpendicular its caller formed,
/// `from_aim` (whose `perp_raw` is square to the aim because its
/// callers form it as a cross product with the aim, as
/// [`crate::linalg::frame::point_at`] does), is not reachable from
/// outside `geom_core`'s `linalg`, for the same single reason. The public aim door is
/// [`RigidMotion::from_aim_and_reference`], which makes the
/// perpendicular from a reference:
///
/// ```compile_fail
/// use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};
/// geom_core::decisions! { enum Asked { Axis } }
/// let band = Band::linear(Tol::witness()).unwrap();
/// let aim = UnitVec3::new(Vec3::unit_z(), Asked::Axis, band).unwrap();
/// let f = RigidMotion::from_aim(Point3::origin(), aim, Vec3::unit_x(), Asked::Axis, band).unwrap();
/// ```
#[derive(Debug, Clone, Copy)]
pub struct RigidMotion<T: Real> {
    origin: Point3<T>,
    axes: held::Axes<T>,
}

/// **Where a frame's axes are made.** `held::Axes` is the only value a
/// [`RigidMotion`]'s axes can be, and its fields are private to this
/// module, so every frame's axes come from one of its doors:
///
/// - [`held::Axes::image`]: one frame's axes through another's matrix or
///   a reflection's, taken one step to the rotation nearest them, and
///   exactly as computed where one factor only permutes and signs the axes.
/// - [`held::Axes::turn`]: a turn's own columns, taken the same step.
/// - [`held::Axes::squared`], [`held::Axes::squared_about`]: an axis and a
///   reference, every column over its own length, the axis too, however it
///   was held; the seam posed so it does not cancel ([`square_part`]).
/// - [`held::Axes::seamed`], [`held::Axes::aimed`]: the same at a point
///   scalar; at an enclosure the caller's columns, which enclose the
///   frame's.
/// - `held::Axes::stated`: an axis and a reference as they are stated, or
///   squared as above where that brings the three nearer square, and their
///   cross product over its length.
/// - [`held::Axes::crossed`]: two unit axes as they are, and their cross
///   product over its length.
/// - [`held::Axes::enclosed`]: columns an enclosure scalar's own frame
///   construction enclosed.
/// - [`held::Axes::about_at_an_enclosure`]: a held frame's `u` and `v`; at
///   an enclosure the caller's own enclosure of the axis as `w`, at a point
///   scalar the held frame whole.
/// - [`held::Axes::world`], [`held::Axes::of_exact_pair`]: the world
///   frames, entries `0` and `±1` written exactly.
/// - [`held::Axes::relabelled`]: a held frame's axes permuted, and negated
///   or subtracted from zero, exactly.
/// - [`held::Axes::selected`]: one of two held frames, entry by entry
///   ([`Real::select_le_zero`]), at a point scalar exactly that frame.
/// - [`held::Axes::transposed`], [`held::Axes::carried`],
///   [`held::Axes::point_value`], `held::Axes::signed_zeros_folded`: a held
///   frame's nine numbers with no arithmetic taken on them, in other
///   places, at another scalar of one kind, as `f64`s, and with a zero
///   read `+0`.
/// - [`held::Axes::poisoned`]: every entry poison.
/// - `held::Axes::as_given`: the suites' test door alone (compiled for
///   tests and `test-support`), which admits a point box of a rounded
///   frame, or a reflected one, on purpose.
///
/// This list is the one there is: the [module docs](self) state the rule.
/// A new mint cannot store axes any other way.
mod held {
    use super::{Negated, over_its_length, permutes_axes, square_part, stepped};
    use crate::spline::SpanLocate;
    use crate::{Mat3, Real, UnitVec3, Vec3, Witness};

    /// A frame's three axes, made only by this module's doors.
    #[derive(Debug, Clone, Copy)]
    pub(super) struct Axes<T: Real> {
        u: UnitVec3<T>,
        v: UnitVec3<T>,
        w: UnitVec3<T>,
    }

    /// How [`Axes::relabelled`] takes a held axis: as it is, negated,
    /// or as `0 − x` (a zero component `+0`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) enum Signed {
        Kept,
        Negated,
        Difference,
    }

    impl<T: Real> Axes<T> {
        pub(super) fn u(self) -> UnitVec3<T> {
            self.u
        }

        pub(super) fn v(self) -> UnitVec3<T> {
            self.v
        }

        pub(super) fn w(self) -> UnitVec3<T> {
            self.w
        }

        fn given(u: Vec3<T>, v: Vec3<T>, w: Vec3<T>) -> Self {
            Self {
                u: UnitVec3::by_construction(u),
                v: UnitVec3::by_construction(v),
                w: UnitVec3::by_construction(w),
            }
        }

        /// **A turn's own columns `m`, no product formed**, taken to the
        /// rotation nearest them ([`stepped`]).
        pub(super) fn turn(m: Mat3<T>) -> Self {
            let m = stepped(m);
            Self::given(m.c0, m.c1, m.c2)
        }

        /// **`l`'s image of the axes `m`**, the product's columns `l·m` one
        /// each through [`Mat3`]'s matrix-vector order, the `negated` one
        /// reversed, taken to the rotation nearest them ([`stepped`]).
        /// `l` and `m` are orthogonal matrices, and the columns so signed
        /// are a rotation: `negated` is given where one of the two is a
        /// reflection's.
        ///
        /// **A factor that permutes the axes and signs them**
        /// ([`permutes_axes`]) makes no rounding: the product is the other
        /// factor's own entries, permuted and signed, and is stored as
        /// computed.
        pub(super) fn image(l: Mat3<T>, m: Mat3<T>, negated: Option<Negated>) -> Self {
            let column = |axis: Negated, c: Vec3<T>| {
                let c = l * c;
                if negated == Some(axis) { -c } else { c }
            };
            let product = Mat3::from_cols(
                column(Negated::U, m.c0),
                column(Negated::V, m.c1),
                column(Negated::W, m.c2),
            );
            let stored = if permutes_axes(&l) || permutes_axes(&m) {
                product
            } else {
                stepped(product)
            };
            Self::given(stored.c0, stored.c1, stored.c2)
        }

        /// **The frame about the direction of `w` seamed by `u`'s part
        /// square to it** ([`square_part`]): `w` over its length, the part
        /// over its own, and the unit vector nearest `v = w × u`
        /// ([`Real::nearest_unit`]), since the cross product of two
        /// rounded units is not unit to rounding of one.
        pub(super) fn squared(w: Vec3<T>, u: Vec3<T>) -> Self {
            Self::seamed_about(UnitVec3::squared(w), u)
        }

        /// [`Self::squared`] about a unit axis the caller holds, taken to
        /// the unit vector nearest it however it was held
        /// ([`Real::nearest_unit`]).
        pub(super) fn squared_about(w: UnitVec3<T>, u: Vec3<T>) -> Self {
            Self::seamed_about(over_its_length(w), u)
        }

        /// The frame about `w` whose first axis is the direction `u`,
        /// square to `w` over the reals: [`Self::squared_about`] at a point
        /// scalar; at an enclosure scalar `u` encloses it, and is kept.
        pub(super) fn seamed(w: UnitVec3<T>, u: UnitVec3<T>) -> Self {
            match T::WITNESS {
                Witness::Exact => Self {
                    u,
                    v: UnitVec3::cross_of_orthonormal(w, u),
                    w,
                },
                Witness::Inexact => Self::squared_about(w, u.get()),
            }
        }

        fn seamed_about(w: UnitVec3<T>, u: Vec3<T>) -> Self {
            let u = UnitVec3::squared(square_part(w.get(), u));
            let v = over_its_length(UnitVec3::cross_of_orthonormal(w, u));
            Self { u, v, w }
        }

        /// The frame about `w` whose first two axes are `u` and `v` over
        /// the reals, both formed from `w`: [`Self::squared_about`] at a
        /// point scalar, the three as they are at an enclosure.
        pub(super) fn aimed(w: UnitVec3<T>, u: Vec3<T>, v: Vec3<T>) -> Self {
            match T::WITNESS {
                Witness::Exact => Self::given(u, v, w.get()),
                Witness::Inexact => Self::squared_about(w, u),
            }
        }

        /// The frame on two unit axes square to each other, `w` the unit
        /// vector nearest their cross product.
        pub(super) fn crossed(u: UnitVec3<T>, v: UnitVec3<T>) -> Self {
            let w = over_its_length(UnitVec3::cross_of_orthonormal(u, v));
            Self { u, v, w }
        }

        /// Columns that enclose one rotation at every point of the box, as
        /// an enclosure scalar's own frame construction made them
        /// ([`Real::square_frame`], [`Real::enclose_rotation`]).
        pub(super) fn enclosed([u, v, w]: [[T; 3]; 3]) -> Self {
            debug_assert!(
                matches!(T::WITNESS, Witness::Exact),
                "a point scalar encloses nothing"
            );
            let axis = |[x, y, z]: [T; 3]| Vec3::new(x, y, z);
            Self::given(axis(u), axis(v), axis(w))
        }

        /// At an enclosure scalar, these `u` and `v` with `w` the enclosure
        /// `aim` the caller holds of the same axis; at a point scalar,
        /// these axes.
        pub(super) fn about_at_an_enclosure(self, aim: UnitVec3<T>) -> Self {
            match T::WITNESS {
                Witness::Exact => Self { w: aim, ..self },
                Witness::Inexact => self,
            }
        }

        /// The rows as columns: the inverse turn's axes, the same nine
        /// numbers.
        pub(super) fn transposed(self) -> Self {
            let m = Mat3::from_cols(self.u.get(), self.v.get(), self.w.get()).transpose();
            Self::given(m.c0, m.c1, m.c2)
        }

        /// One of two frames' axes by the sign of `d`, entry by entry
        /// ([`Real::select_le_zero`]).
        pub(super) fn selected(d: T, when_le: Self, when_gt: Self) -> Self {
            let pick = |a: UnitVec3<T>, b: UnitVec3<T>| Vec3::select(d, a.get(), b.get());
            Self::given(
                pick(when_le.u, when_gt.u),
                pick(when_le.v, when_gt.v),
                pick(when_le.w, when_gt.w),
            )
        }

        /// These axes at another scalar of one [`Witness`] kind, every
        /// entry through the lift `f`.
        pub(super) fn carried<U: Real>(self, f: impl Fn(T) -> U) -> Axes<U> {
            debug_assert!(
                T::WITNESS == U::WITNESS,
                "a frame's entries mean another thing at another witness kind"
            );
            Axes::given(
                self.u.get().map(&f),
                self.v.get().map(&f),
                self.w.get().map(&f),
            )
        }

        /// The `f64` each entry's value channel holds, `None` where one
        /// has no single finite `f64`.
        pub(super) fn point_value(self) -> Option<Axes<f64>>
        where
            T: SpanLocate,
        {
            Some(Axes {
                u: self.u.point_value()?,
                v: self.v.point_value()?,
                w: self.w.point_value()?,
            })
        }

        /// The world axes, `x̂`, `ŷ`, `ẑ` each as written.
        pub(super) fn world() -> Self {
            Self {
                u: UnitVec3::exact_x(),
                v: UnitVec3::exact_y(),
                w: UnitVec3::exact_z(),
            }
        }

        /// Two signed world axes (`0`, `1`, `2` for `x̂`, `ŷ`, `ẑ`, negated
        /// where `true`) and their cross product, which is the signed
        /// third world axis exactly. Distinct axes, asserted.
        pub(super) fn of_exact_pair(u: (usize, bool), v: (usize, bool)) -> Self {
            assert!(u.0 < 3 && v.0 < 3 && u.0 != v.0, "two distinct world axes");
            let axis = |(k, negative): (usize, bool)| {
                let e = [
                    UnitVec3::exact_x(),
                    UnitVec3::exact_y(),
                    UnitVec3::exact_z(),
                ][k];
                if negative { -e } else { e }
            };
            let (u, v) = (axis(u), axis(v));
            Self {
                u,
                v,
                w: UnitVec3::cross_of_orthonormal(u, v),
            }
        }

        /// **These axes permuted and signed**: the new `u`, `v`, `w` are
        /// the held axes `picks[i].0` (`0`, `1`, `2` for `u`, `v`, `w`),
        /// each taken as `picks[i].1` says. A permutation with signs whose
        /// determinant is `+1`, asserted, so the result is right-handed
        /// and its Gram entries are these axes', permuted and signed.
        pub(super) fn relabelled(self, picks: [(usize, Signed); 3]) -> Self {
            let [a, b, c] = picks.map(|p| p.0);
            assert!(
                a < 3 && b < 3 && c < 3 && a != b && b != c && a != c,
                "a relabelling is a permutation"
            );
            let even = (b + 3 - a) % 3 == 1;
            let negations = picks.iter().filter(|p| p.1 != Signed::Kept).count();
            assert!(
                even == (negations % 2 == 0),
                "a relabelling keeps the frame right-handed"
            );
            let axes = [self.u, self.v, self.w];
            let take = |(k, how): (usize, Signed)| match how {
                Signed::Kept => axes[k],
                Signed::Negated => -axes[k],
                Signed::Difference => UnitVec3::by_construction(Vec3::zero() - axes[k].get()),
            };
            Self {
                u: take(picks[0]),
                v: take(picks[1]),
                w: take(picks[2]),
            }
        }

        /// Every entry poison.
        pub(super) fn poisoned() -> Self {
            let p = UnitVec3::by_construction(Vec3::new(
                crate::poison(),
                crate::poison(),
                crate::poison(),
            ));
            Self { u: p, v: p, w: p }
        }

        /// The columns as given, unmeasured: the suites' test door alone.
        #[cfg(any(test, feature = "test-support"))]
        pub(super) fn as_given(u: Vec3<T>, v: Vec3<T>, w: Vec3<T>) -> Self {
            Self::given(u, v, w)
        }
    }

    impl Axes<f64> {
        /// **The frame that two stated directions name**, an axis `w` and
        /// a reference `u`, and how many corrections it took. The third
        /// axis is `w × u` over its length, for the measure and the store
        /// alike.
        ///
        /// A correction is the axis over its length and the reference's
        /// part square to it over its own ([`Self::squared`]'s). **It is
        /// taken where it brings the axes nearer square by at least a
        /// float's spacing at 1**: where `1 + d` falls, `d` the greatest
        /// entry of `|MᵀM − I|`. The entries are the axes' squared lengths
        /// and products, so the spacing at 1 is theirs (geom-core README,
        /// "Where an iteration stops"). What falls is a float at that
        /// spacing, so the corrections end.
        ///
        /// **What this stores is stored as it is when its two directions
        /// are stated again**: it was stored because its own correction brought
        /// it no nearer square, and both are read off the pair alone. It
        /// picks between stored forms of one rotation, and decides nothing.
        ///
        /// `None` where no correction can be measured: a direction that is
        /// zero or not finite, or a reference along its axis, whose part
        /// square to it is zero.
        pub(super) fn stated(w: Vec3<f64>, u: Vec3<f64>) -> Option<(Self, usize)> {
            let about =
                |w: Vec3<f64>, u: Vec3<f64>| Self::given(u, UnitVec3::squared(w.cross(u)).get(), w);
            let mut held = about(w, u);
            let mut corrections = 0;
            loop {
                let w = UnitVec3::squared(held.w.get()).get();
                let u = UnitVec3::squared(square_part(w, held.u.get())).get();
                let corrected = about(w, u);
                let measured = corrected.off_square();
                if !measured.is_finite() {
                    return None;
                }
                if 1.0 + measured < 1.0 + held.off_square() {
                    held = corrected;
                    corrections += 1;
                } else {
                    return Some((held, corrections));
                }
            }
        }

        /// The greatest entry of `|MᵀM − I|`, `M` these axes as columns;
        /// infinite where an entry is not a number.
        fn off_square(self) -> f64 {
            let [u, v, w] = [self.u, self.v, self.w].map(UnitVec3::get);
            [
                u.dot(u) - 1.0,
                v.dot(v) - 1.0,
                w.dot(w) - 1.0,
                u.dot(v),
                v.dot(w),
                w.dot(u),
            ]
            .into_iter()
            .map(|x| if x.is_nan() { f64::INFINITY } else { x.abs() })
            .fold(0.0, f64::max)
        }

        /// **These axes with each `−0` entry read `+0`**
        /// ([`crate::fold_signed_zero`]): every entry equal to its source
        /// by `==` (asserted), so the frame is the same rotation, its Gram
        /// entries unchanged, and nothing is squared again.
        pub(super) fn signed_zeros_folded(self) -> Self {
            let folded = Self {
                u: self.u.signed_zeros_folded(),
                v: self.v.signed_zeros_folded(),
                w: self.w.signed_zeros_folded(),
            };
            let entries = |a: Self| {
                [a.u, a.v, a.w].map(|c| {
                    let c = c.get();
                    [c.x, c.y, c.z]
                })
            };
            assert!(
                entries(folded)
                    .iter()
                    .flatten()
                    .zip(entries(self).iter().flatten())
                    .all(|(a, b)| a == b),
                "folding a signed zero moved a value"
            );
            folded
        }
    }
}
use held::Signed;

/// **The rotation nearest the columns `m`**, `m` a rotation over the
/// reals ([`Real::nearest_rotation`], one step of the polar iteration at
/// a point scalar): off a rotation by the step's own rounding alone. At a
/// scalar that carries a form or a derivative the step moves the value
/// alone, so a chain's form is its products' own. An `m` that only
/// permutes the axes and signs them ([`permutes_axes`]) has nothing to
/// step and is answered as it is.
///
/// It decides nothing, and measures nothing it stores.
///
/// **Which products are stepped is chosen at the value a form is built
/// at**, here and at [`held::Axes::image`], and the form does not record
/// the choice: a product built where a factor permutes the axes (a turn by
/// a parameter that is zero there) is the plain product's form. Read at a
/// second value of its parameters it is the product as computed, so a
/// chain of such products then stands off a rotation by the roundings it
/// added up. No kernel code reads a form at a second value: the
/// re-valuation instrument (`sym::revalue`), compiled for tests, does.
fn stepped<T: Real>(m: Mat3<T>) -> Mat3<T> {
    if permutes_axes(&m) {
        return m;
    }
    let [a, b, c] = T::nearest_rotation([m.c0, m.c1, m.c2].map(|c| [c.x, c.y, c.z]))
        .map(|[x, y, z]| Vec3::new(x, y, z));
    Mat3::from_cols(a, b, c)
}

/// The unit vector nearest `v`: `v` over its length at a point scalar
/// ([`Real::nearest_unit`]).
fn over_its_length<T: Real>(v: UnitVec3<T>) -> UnitVec3<T> {
    let v = v.get();
    let [x, y, z] = T::nearest_unit([v.x, v.y, v.z]);
    UnitVec3::by_construction(Vec3::new(x, y, z))
}

/// Whether every entry of `m`'s value channel is exactly `0` or `±1`: for
/// a rotation, whether it permutes the axes and signs them.
fn permutes_axes<T: Real>(m: &Mat3<T>) -> bool {
    [m.c0, m.c1, m.c2]
        .iter()
        .flat_map(|c| [c.x, c.y, c.z])
        .all(|x| {
            x.told_reading()
                .ends()
                .is_some_and(|(lo, hi)| lo == hi && (lo == 0.0 || lo.abs() == 1.0))
        })
}

/// Which of an authored pair a decided mint refused, so a caller can
/// name the axis in its own vocabulary. It is the ROLE in the mint,
/// not the slot in the frame: the kept axis lands in `u` for
/// [`RigidMotion::gram_schmidt`] and in `w` for the axis-and-reference
/// mints, and [`OrthoAxis::U`] is the kept one either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrthoAxis {
    /// The first authored axis, normalized and kept. The aim mints
    /// never name it: their axis is a witness already.
    U,
    /// The second authored axis, as its residual perpendicular to the
    /// first — so a refusal here says the two span no plane, or, for
    /// the mints that take an axis and a reference, that the
    /// reference has no component perpendicular to the axis.
    V,
}

/// **Which axis of a frame [`RigidMotion::reflected_by`] reverses**, so
/// that its image under an improper map is right-handed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Negated {
    /// The first axis.
    U,
    /// The second axis.
    V,
    /// The third axis.
    W,
}

/// **Why an authored pair is no frame** — the direction door's refusal,
/// plus which of the two axes it was about.
///
/// The fact is [`UnitVec3Error`]'s and is carried unaltered: a pair
/// that spans no plane refuses as a decided-zero RESIDUAL under
/// [`OrthoAxis::V`], at the same door every other direction length is
/// decided at, rather than under a perpendicularity predicate invented
/// for frames.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrthonormalizeError {
    /// Which authored axis the refusal is about.
    pub axis: OrthoAxis,
    /// What the direction door said.
    pub error: UnitVec3Error,
}

impl core::fmt::Display for OrthonormalizeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let axis = match self.axis {
            OrthoAxis::U => "a frame's first axis",
            OrthoAxis::V => "a frame's second axis, as its residual perpendicular to the first",
        };
        write!(f, "{axis}: {}", self.error)
    }
}

impl std::error::Error for OrthonormalizeError {}

/// **What a mint by construction found not finite** — the part of the
/// motion it names ([`RigidMotionError::NonFinite`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionPart {
    /// A rotation's angle: its sine and cosine would be poison.
    Angle,
    /// The translation handed to a mint.
    Translation,
    /// The point a rotation's axis passes through, or the translation
    /// that rotation about it makes.
    Anchor,
    /// The translation of a composition of two motions.
    Product,
    /// The translation of an inverse.
    Inverse,
    /// An entry of the linear part of a map the `f64` door was
    /// handed ([`RigidMotion::check_rigid`]).
    Linear,
}

impl MotionPart {
    fn noun(self) -> &'static str {
        match self {
            Self::Angle => "rotation angle",
            Self::Translation => "translation",
            Self::Anchor => "rotation axis's anchor point, or the translation it makes",
            Self::Product => "translation of a composition of two motions",
            Self::Inverse => "translation of an inverse motion",
            Self::Linear => "linear part",
        }
    }
}

/// **Why no rigid motion was minted** — a mint by construction's
/// finiteness refusal, or the `f64` door's verdict on a raw map
/// (closed enum, D4 ¶3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RigidMotionError {
    /// A part that is not a finite number: a mint by construction's
    /// input or product, or a part of a map the `f64` door was handed
    /// ([`MotionPart::Linear`] before any margin is decided,
    /// [`MotionPart::Translation`] after).
    NonFinite(MotionPart),
    /// [`RigidMotion::check_rigid`] decided a rigidity margin NON-zero:
    /// the map scales an axis, shears, or mirrors at tolerance.
    NotRigid {
        /// The rigidity margin that refused ([`not_rigid_reading`]
        /// puts it in words).
        check: RigidCheck,
    },
    /// [`RigidMotion::check_rigid`] could not decide a rigidity margin:
    /// its enclosure straddles the band, or it is poison. A
    /// maybe-rigid map is not admitted, and the refusal says it is
    /// undecided rather than that the map is not rigid.
    Undecided {
        /// The rigidity margin that could not be decided.
        check: RigidCheck,
        /// The decision's own diagnostic, unaltered.
        source: Indeterminate,
    },
}

/// **Whether `x` reads negative, as a choice of arithmetic**: the middle
/// of the bracket of every value it stands for below zero — the value
/// itself at a point, the enclosure's middle at `Interval`, the value
/// channel's at the wrappers. Never a verdict: a construction that reads
/// it takes one of two forms that are one number over the reals, and
/// picks the one whose divisor stays at least one. Poison reads
/// non-negative.
fn reads_negative<T: Decide>(x: T) -> bool {
    x.middle().is_some_and(|mid| mid < 0.0)
}

/// The recourse every rigidity refusal of a raw map ends with. A
/// rotation printed with too few digits is no rotation in floating
/// point, so the recourse says how to write one.
const RIGID_RECOURSE: &str = "use only a rotation and a translation, its entries written to \
                              full precision (or built from an axis and an angle)";

impl core::fmt::Display for RigidMotionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NonFinite(part) => write!(
                f,
                "a rigid motion's {} is not a finite number. {}",
                part.noun(),
                crate::predicate::RANGE_ENDING
            ),
            Self::NotRigid { check } => write!(
                f,
                "the map is not rigid within its rounding: {}. Recourse: {RIGID_RECOURSE}",
                not_rigid_reading(*check)
            ),
            // Only the suites' door decides a margin at a band, so only it
            // can leave one undecided; the `f64` door decides nothing.
            Self::Undecided { check, source } => source
                .undecided(
                    format_args!(
                        "whether the map is rigid (perhaps {})",
                        not_rigid_reading(*check)
                    ),
                    source.lever_ending(RIGID_RECOURSE),
                )
                .fmt(f),
        }
    }
}

impl std::error::Error for RigidMotionError {}

/// **The defect a rigidity margin names**, in words — the one reading
/// of [`RigidMotion::check_rigid`]'s check names. The `f64` door decides
/// nothing against a band, so a margin beyond its rounding IS that
/// defect: the reading states it. The checks run in order: the mirror
/// check is reached only by columns within their rounding of
/// orthonormal.
#[must_use]
pub fn not_rigid_reading(check: RigidCheck) -> &'static str {
    match check {
        RigidCheck::Col01Orth | RigidCheck::Col12Orth | RigidCheck::Col02Orth => "it shears",
        RigidCheck::DetPlusOne => "it mirrors",
        RigidCheck::Col0Unit | RigidCheck::Col1Unit | RigidCheck::Col2Unit => "it scales an axis",
    }
}

crate::decisions! {
    /// **The seven rigidity margins**, in [`RigidMotion::check_rigid`]'s
    /// order: what a rigidity refusal names ([`RigidMotionError`]'s
    /// `check`), and the row each margin is decided under where a suite's
    /// door decides one at a band.
    pub enum RigidCheck {
        /// The first column's squared length less one.
        Col0Unit,
        /// The second column's squared length less one.
        Col1Unit,
        /// The third column's squared length less one.
        Col2Unit,
        /// The first two columns' dot product.
        Col01Orth,
        /// The last two columns' dot product.
        Col12Orth,
        /// The first and third columns' dot product.
        Col02Orth,
        /// The determinant less one.
        DetPlusOne,
    }
}

/// The linear part's finiteness, asked of each entry as the mints ask
/// it ([`Real::is_bounded`]).
fn finite_linear<T: Real>(map: &Affine3<T>) -> Result<(), RigidMotionError> {
    let l = &map.linear;
    for column in [l.c0, l.c1, l.c2] {
        finite(at(column), MotionPart::Linear)?;
    }
    Ok(())
}

/// The seven rigidity margins in [`RigidMotion::check_rigid`]'s order,
/// each with its rounding charge ([`crate::rounding_charge`] of the sum
/// of the magnitudes it subtracts). Measured against the charge, the
/// worst margin of an honest rotation is 0.47 of it at `f64` (2000
/// Rodrigues rotations), 0.56 for the same rotations entered at `Interval`
/// as points, and 0.81 for products of three: each within, with room.
fn charged_margins<T: Real>(map: &Affine3<T>) -> [(RigidCheck, crate::Rounded<T>); 7] {
    let l = &map.linear;
    let one = T::one();
    let (n0, n1, n2) = (l.c0.dot(l.c0), l.c1.dot(l.c1), l.c2.dot(l.c2));
    let rest = [
        (RigidCheck::Col0Unit, n0 - one, n0 + one),
        (RigidCheck::Col1Unit, n1 - one, n1 + one),
        (RigidCheck::Col2Unit, n2 - one, n2 + one),
        (RigidCheck::Col01Orth, l.c0.dot(l.c1), n0 + n1),
        (RigidCheck::Col12Orth, l.c1.dot(l.c2), n1 + n2),
        (RigidCheck::Col02Orth, l.c0.dot(l.c2), n0 + n2),
    ]
    .map(|(check, defect, terms)| {
        (
            check,
            crate::Rounded {
                value: defect,
                error: crate::rounding_charge(terms),
            },
        )
    });
    let [a, b, c, d, e, f] = rest;
    [a, b, c, d, e, f, (RigidCheck::DetPlusOne, det_margin(l))]
}

/// The determinant's margin of [`charged_margins`], `det − 1` charged on
/// the cube of the columns' mean squared norm plus one.
fn det_margin<T: Real>(l: &Mat3<T>) -> crate::Rounded<T> {
    let one = T::one();
    let (n0, n1, n2) = (l.c0.dot(l.c0), l.c1.dot(l.c1), l.c2.dot(l.c2));
    let mean = (n0 + n1 + n2) / T::from_f64(3.0);
    crate::Rounded {
        value: l.determinant() - one,
        error: crate::rounding_charge(mean.powi(3) + one),
    }
}

/// Whether `m`'s value is, for every value its scalar stands for, at
/// most its charge: the enclosure's magnitude against the charge's
/// least, read off the brackets ([`SpanLocate::structure_ends`]), a
/// comparison of numbers that decides no sign. A value that does not
/// certify is not within.
fn within_rounding<T: Decide>(m: crate::Rounded<T>) -> bool {
    match (
        m.value.structure_ends().map(crate::Ends::pair),
        m.error.structure_ends().map(crate::Ends::pair),
    ) {
        (Some((lo, hi)), Some((charge, _))) => {
            charge.is_finite() && lo.abs().max(hi.abs()) <= charge
        }
        _ => false,
    }
}

/// Whether a margin and its charge are finite numbers. An entry whose
/// square overflows makes both infinite, and an infinite charge bounds
/// nothing: such a margin is no number the door can read, so it refuses
/// as not finite rather than being compared.
fn margin_finite<T: Decide>(m: crate::Rounded<T>) -> bool {
    [m.value, m.error].into_iter().all(|x| {
        x.structure_ends()
            .map(crate::Ends::pair)
            .is_some_and(|(lo, hi)| lo.is_finite() && hi.is_finite())
    })
}

/// Whether every one of `map`'s seven margins is within its rounding,
/// its linear part's finiteness asked first.
#[cfg(any(test, feature = "test-support"))]
fn within_its_rounding<T: Decide>(map: &Affine3<T>) -> Result<bool, RigidMotionError> {
    finite_linear(map)?;
    let margins = charged_margins(map);
    if !margins.iter().all(|(_, m)| margin_finite(*m)) {
        return Err(RigidMotionError::NonFinite(MotionPart::Linear));
    }
    Ok(margins.iter().all(|(_, m)| within_rounding(*m)))
}

/// `Ok(p)` when every component of `p` [`Real::is_bounded`] — a
/// finite number at a point scalar, both endpoints finite at an
/// enclosure, the value channel's reading at a carrier — `Err` naming
/// `part` otherwise. The one spelling of the finiteness question: the
/// mints and the `f64` door both ask it here.
fn finite<T: Real>(p: Point3<T>, part: MotionPart) -> Result<Point3<T>, RigidMotionError> {
    if p.x.is_bounded() && p.y.is_bounded() && p.z.is_bounded() {
        Ok(p)
    } else {
        Err(RigidMotionError::NonFinite(part))
    }
}

/// The point whose coordinates are `v`'s components, copied — no
/// arithmetic, so every bit (a `−0.0` included) is `v`'s.
fn at<T: Real>(v: Vec3<T>) -> Point3<T> {
    Point3::new(v.x, v.y, v.z)
}

impl<T: Real> RigidMotion<T> {
    /// The frame's base point: the image of the coordinate origin.
    #[must_use]
    pub fn origin(self) -> Point3<T> {
        self.origin
    }

    /// The frame's first axis: the image of `x̂`.
    #[must_use]
    pub fn u(self) -> UnitVec3<T> {
        self.axes.u()
    }

    /// The frame's second axis, orthogonal to [`Self::u`]: the image
    /// of `ŷ`.
    #[must_use]
    pub fn v(self) -> UnitVec3<T> {
        self.axes.v()
    }

    /// The frame's third axis, the image of `ẑ`: at a point scalar as
    /// rounded as the other two, and the direction an aim mint was given,
    /// not its bits.
    #[must_use]
    pub fn w(self) -> UnitVec3<T> {
        self.axes.w()
    }

    /// The linear part: columns `u`, `v`, `w` ([`Mat3::from_cols`]).
    #[must_use]
    pub fn linear(self) -> Mat3<T> {
        Mat3::from_cols(self.u().get(), self.v().get(), self.w().get())
    }

    /// The translation: `origin − Point3::origin()`, componentwise
    /// `x − (+0.0)`, which IEEE 754 leaves at `x` for every bit
    /// pattern — `−0.0`, `±inf` and NaN payloads included (the corpus
    /// row in `affine.rs` measures it).
    fn offset(self) -> Vec3<T> {
        self.origin - Point3::origin()
    }

    /// The motion as a general affine map: [`Self::linear`] and the
    /// translation `origin − Point3::origin()`, in exactly that order
    /// (D9). Nothing here
    /// re-derives an axis the motion already carries, so for an
    /// aim-minted frame the third column is the stored aim and not the
    /// rounded `u × v`, and a motion read back from the stored
    /// map, columns and translation, is bitwise the one that was
    /// written.
    #[must_use]
    pub fn to_affine(self) -> Affine3<T> {
        Affine3::from_parts(self.linear(), self.offset())
    }

    /// The motion applied to a point: [`Affine3::transform_point`]'s
    /// arithmetic on [`Self::to_affine`].
    #[must_use]
    pub fn transform_point(self, p: Point3<T>) -> Point3<T> {
        self.to_affine().transform_point(p)
    }

    /// The motion applied to a tangent vector: the linear part only.
    #[must_use]
    pub fn transform_vec(self, x: Vec3<T>) -> Vec3<T> {
        self.linear() * x
    }

    /// **The motion acting on a direction**: a rigid linear part
    /// carries a unit vector to a unit vector, so the image `linear · d`
    /// ([`Mat3`]'s fixed matrix-vector order) goes through the rigid
    /// image's door ([`UnitVec3::through_isometry`]): its bits kept within
    /// its rounding, squared past it, poison past any rounding.
    #[must_use]
    pub fn turn(self, d: UnitVec3<T>) -> UnitVec3<T> {
        d.through_isometry(self.linear()).0
    }

    /// **A direction swung in this frame's `w`–`u` plane**: `w·c + u·s`,
    /// for `(c, s)` the cosine and sine of one angle off `w` toward `u`
    /// (a cone's generator, `α` off its axis toward an azimuth). The two
    /// axes are one frame's, so the swing is unit over the reals; its
    /// rounding is measured and squared at a point scalar, and a pair
    /// `(c, s)` off the unit circle is refuted, poisoned
    /// ([`UnitVec3::through_isometry`]'s measurement).
    ///
    /// **It measures the swing's length, not its angle.** A frame whose
    /// `u` is off square to `w` by `δ` swings a unit-to-rounding
    /// direction `δ·s` off its angle, and nothing here sees that: the
    /// frame's own mint answers for it. Every mint's `δ` at a point scalar
    /// is a few units of roundoff ([module docs](self), "The mint
    /// invariant"), a frame squared about `w` from a `u` nearly along it
    /// included.
    #[must_use]
    pub fn swing(self, c: T, s: T) -> UnitVec3<T> {
        UnitVec3::kept_or_squared(self.w().get() * c + self.u().get() * s).0
    }

    /// The identity motion: the world xy frame at the coordinate
    /// origin, its `w` computed as `x̂ × ŷ` ([`Self::axes_xy`]). One
    /// frame with [`Self::world`] at every scalar that represents `0` and
    /// `±1`; at `Sym` the computed `w` is its own expression, so a caller
    /// whose forms read the world's axes as written takes
    /// [`Self::world`].
    #[must_use]
    pub fn identity() -> Self {
        Self::axes_xy(Point3::origin())
    }

    /// **The world frame at the coordinate origin, its axes stated**:
    /// [`Self::world_at`] the origin, which cannot fail.
    #[must_use]
    pub fn world() -> Self {
        Self {
            origin: Point3::origin(),
            axes: held::Axes::world(),
        }
    }

    /// The world **xy** frame at `origin`: `u = x̂`, `v = ŷ`, `w = ẑ`.
    #[must_use]
    pub fn axes_xy(origin: Point3<T>) -> Self {
        Self::exact(origin, (0, false), (1, false))
    }

    /// The world **yz** frame at `origin`: `u = ŷ`, `v = ẑ`, `w = x̂`.
    #[must_use]
    pub fn axes_yz(origin: Point3<T>) -> Self {
        Self::exact(origin, (1, false), (2, false))
    }

    /// The world **zx** frame at `origin`: `u = ẑ`, `v = x̂`, `w = ŷ`.
    #[must_use]
    pub fn axes_zx(origin: Point3<T>) -> Self {
        Self::exact(origin, (2, false), (0, false))
    }

    /// The world frames' shared body: two signed world axes (`0`, `1`,
    /// `2` for `x̂`, `ŷ`, `ẑ`, negated where `true`) and the cross product
    /// they determine, which is the signed third basis vector exactly
    /// ([`held::Axes::of_exact_pair`]).
    fn exact(origin: Point3<T>, u: (usize, bool), v: (usize, bool)) -> Self {
        Self {
            origin,
            axes: held::Axes::of_exact_pair(u, v),
        }
    }

    /// The half-turn about `x̂` through the coordinate origin:
    /// `diag(1, −1, −1)`, exact at every scalar that represents 0 and
    /// ±1.
    #[must_use]
    pub fn half_turn_x() -> Self {
        Self::exact(Point3::origin(), (0, false), (1, true))
    }

    /// The half-turn about `ŷ`: `diag(−1, 1, −1)`, exact.
    #[must_use]
    pub fn half_turn_y() -> Self {
        Self::exact(Point3::origin(), (0, true), (1, false))
    }

    /// The half-turn about `ẑ`: `diag(−1, −1, 1)`, exact.
    #[must_use]
    pub fn half_turn_z() -> Self {
        Self::exact(Point3::origin(), (0, true), (1, true))
    }

    /// **The world xy frame at `origin`, turned `turns` of a turn about
    /// `axis`** — [`Self::rotation_by`]'s linear part over
    /// [`Angle::from_turns`], with `origin` stored as the world frames
    /// store theirs. A written fraction's value is finite, so nothing is
    /// refused. About an exact axis by a whole number of quarter turns
    /// the columns are `0` and `±1` exactly, at every scalar: every
    /// axis-aligned frame is one of these or a product of two.
    #[must_use]
    pub fn turned(origin: Point3<T>, axis: UnitVec3<T>, turns: Turns) -> Self {
        Self::from_linear(
            Mat3::rotation_about_unit_by(axis, Angle::from_turns(turns)),
            origin,
        )
    }

    /// The motion whose linear part is `m`, a rotation by the CALLER's
    /// construction (a turn's Rodrigues form, a map the `f64` door
    /// admitted), taken to its nearest one ([`stepped`]);
    /// private, so only the mints in this module are callers.
    fn from_linear(m: Mat3<T>, origin: Point3<T>) -> Self {
        Self {
            origin,
            axes: held::Axes::turn(m),
        }
    }

    /// **`l`'s image of the axes `m`**, both rotations, at `origin`
    /// ([`held::Axes::image`]).
    fn image(origin: Point3<T>, l: Mat3<T>, m: Mat3<T>) -> Self {
        Self {
            origin,
            axes: held::Axes::image(l, m, None),
        }
    }

    /// The motion whose columns are `m`'s as given, unmeasured: the
    /// suites' door alone, which admits a point box of a rounded frame
    /// (an enclosure of no rigid frame) on purpose.
    #[cfg(any(test, feature = "test-support"))]
    fn as_given(m: Mat3<T>, origin: Point3<T>) -> Self {
        Self {
            origin,
            axes: held::Axes::as_given(m.c0, m.c1, m.c2),
        }
    }

    /// **The translation by `t`**: identity linear part, origin at
    /// `t`'s components verbatim.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Translation`]
    /// for a component that is not a finite number.
    pub fn translation(t: Vec3<T>) -> Result<Self, RigidMotionError> {
        Ok(Self::axes_xy(finite(at(t), MotionPart::Translation)?))
    }

    /// **The rotation by `angle` radians (right-hand rule) about
    /// `axis` through the coordinate origin** — [`Mat3::rotation_about`]'s
    /// Rodrigues entries over the witness as given, not normalized a
    /// second time. Over the reals every such matrix is a rotation, at
    /// every angle; so at `Interval` the entries enclose one rotation
    /// per angle and axis of the box.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Angle`].
    pub fn rotation(axis: UnitVec3<T>, angle: T) -> Result<Self, RigidMotionError> {
        Self::rotation_then_translation(axis, angle, Vec3::zero())
    }

    /// [`Self::rotation`] by an [`Angle`], whose sine and cosine are its
    /// written form's where it has one.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Angle`].
    pub fn rotation_by(axis: UnitVec3<T>, angle: Angle<T>) -> Result<Self, RigidMotionError> {
        if !angle.get().is_bounded() {
            return Err(RigidMotionError::NonFinite(MotionPart::Angle));
        }
        Ok(Self::from_linear(
            Mat3::rotation_about_unit_by(axis, angle),
            Point3::origin(),
        ))
    }

    /// **[`Self::rotation`], then the translation by `t`**, built in
    /// one step: linear part the rotation's, translation `t` stored
    /// verbatim — the bits [`Self::compose`] of a translation onto a
    /// rotation would round through an identity product.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Angle`] or
    /// [`MotionPart::Translation`].
    pub fn rotation_then_translation(
        axis: UnitVec3<T>,
        angle: T,
        t: Vec3<T>,
    ) -> Result<Self, RigidMotionError> {
        if !angle.is_bounded() {
            return Err(RigidMotionError::NonFinite(MotionPart::Angle));
        }
        let origin = finite(at(t), MotionPart::Translation)?;
        Ok(Self::from_linear(
            Mat3::rotation_about_unit(axis, angle),
            origin,
        ))
    }

    /// **The rotation by `angle` radians about the axis through
    /// `point` along `axis`** — [`Affine3::rotation_about_axis`]'s
    /// arithmetic (linear part the rotation, translation `(I − R)·q`
    /// for `q = point − Point3::origin()`, the anchor mentioned once)
    /// over the witness as given.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Angle`], or
    /// [`MotionPart::Anchor`] for a point, or a translation it makes,
    /// that is not finite.
    pub fn rotation_about_axis(
        point: Point3<T>,
        axis: UnitVec3<T>,
        angle: T,
    ) -> Result<Self, RigidMotionError> {
        Self::rotation_about_axis_by(point, axis, Angle::radians(angle))
    }

    /// **[`Affine3::rotation_about_axis`] as a mint**: the rotation by
    /// `angle` radians about the line through `point` along `axis`
    /// normalized first, that map's arithmetic at the nearest rotation. The
    /// normalized
    /// axis is unit at every point an enclosure spans, so the Rodrigues
    /// entries over it are one rotation per point: rigid by construction,
    /// whatever nonzero `axis` is. For a caller whose arithmetic is that
    /// map's and must stay so; a caller holding a [`UnitVec3`] it need not
    /// normalize again takes [`Self::rotation_about_axis`].
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Angle`], or
    /// [`MotionPart::Linear`] for an axis with no direction (its
    /// normalization not a finite number), or [`MotionPart::Anchor`].
    pub fn rotation_about_normalized_axis(
        point: Point3<T>,
        axis: Vec3<T>,
        angle: T,
    ) -> Result<Self, RigidMotionError> {
        if !angle.is_bounded() {
            return Err(RigidMotionError::NonFinite(MotionPart::Angle));
        }
        let point = finite(point, MotionPart::Anchor)?;
        let map = Affine3::rotation_about_axis(point, axis, angle);
        for column in [map.linear.c0, map.linear.c1, map.linear.c2] {
            finite(at(column), MotionPart::Linear)?;
        }
        Ok(Self::from_linear(
            map.linear,
            finite(at(map.translation), MotionPart::Anchor)?,
        ))
    }

    /// [`Self::rotation_about_axis`] by an [`Angle`], whose sine and
    /// cosine are its written form's where it has one.
    ///
    /// # Errors
    ///
    /// As [`Self::rotation_about_axis`]'s.
    pub fn rotation_about_axis_by(
        point: Point3<T>,
        axis: UnitVec3<T>,
        angle: Angle<T>,
    ) -> Result<Self, RigidMotionError> {
        if !angle.get().is_bounded() {
            return Err(RigidMotionError::NonFinite(MotionPart::Angle));
        }
        let q = finite(point, MotionPart::Anchor)? - Point3::origin();
        let map = Affine3::anchored_rotation_by(q, axis.get(), angle);
        Ok(Self::from_linear(
            map.linear,
            finite(at(map.translation), MotionPart::Anchor)?,
        ))
    }

    /// **`self ∘ inner`**: `inner` acts first. The product of two
    /// rigid motions is rigid, so nothing is decided again: the origin is
    /// `self` acting on `inner`'s, and the axes are the rotation nearest
    /// the product of the two linear parts ([`stepped`]), so a
    /// chain of compositions does not drift off rigid. A factor that only
    /// permutes the axes and signs them (a translation's identity, a
    /// written quarter turn) leaves the other's entries as they are: a
    /// motion composed onto a translation keeps its axes.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Product`]
    /// when the composed origin overflows.
    pub fn compose(self, inner: Self) -> Result<Self, RigidMotionError> {
        let origin = finite(self.transform_point(inner.origin), MotionPart::Product)?;
        Ok(Self::image(origin, self.linear(), inner.linear()))
    }

    /// **The inverse, as the transpose**: linear part `Rᵀ`, translation
    /// `−(Rᵀ·t)`, in that order. The rows of a rigid linear part are
    /// orthonormal and right-handed, so they are witnesses as the
    /// columns are; the transpose is pure field shuffling, so no
    /// rounding enters the linear part, and at `Interval` the
    /// transposed box encloses each enclosed motion's inverse.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Inverse`]
    /// when the inverse's translation overflows.
    pub fn inverse(self) -> Result<Self, RigidMotionError> {
        let axes = self.axes.transposed();
        let turn = Self {
            origin: Point3::origin(),
            axes,
        };
        let origin = finite(at(-(turn.linear() * self.offset())), MotionPart::Inverse)?;
        Ok(Self { origin, axes })
    }

    /// **The map from `b`'s coordinates into `a`'s**: `a⁻¹ ∘ b`, for `a`
    /// and `b` each the motion from its own coordinates into one frame
    /// they share, `None` for that frame itself, so `None` where both are
    /// (`[placement.frame]`'s composition through the nearest frame two
    /// share).
    ///
    /// # Errors
    ///
    /// The inverse's or the composition's overflow.
    pub fn relative(a: Option<&Self>, b: Option<&Self>) -> Result<Option<Self>, RigidMotionError> {
        Ok(match (a, b) {
            (None, None) => None,
            (None, Some(&b)) => Some(b),
            (Some(a), None) => Some(a.inverse()?),
            (Some(a), Some(&b)) => Some(a.inverse()?.compose(b)?),
        })
    }

    /// **This motion, then the translation by `t`**: the axes kept,
    /// the origin moved to `origin + t` — the bits
    /// [`Self::compose`] of a translation onto this motion would round
    /// through an identity product.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Translation`]
    /// when the moved origin is not finite.
    pub fn translated(self, t: Vec3<T>) -> Result<Self, RigidMotionError> {
        Ok(Self {
            origin: finite(self.origin + t, MotionPart::Translation)?,
            ..self
        })
    }

    /// **This motion's turn, standing at `origin`**: the axes kept, the
    /// origin replaced. A turn and a translation make a rigid motion
    /// whatever the two are, so nothing is decided.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Translation`]
    /// for an origin that is not finite.
    pub fn standing_at(self, origin: Point3<T>) -> Result<Self, RigidMotionError> {
        Ok(Self {
            origin: finite(origin, MotionPart::Translation)?,
            ..self
        })
    }

    /// **The world frame at `origin`, its axes stated**: `x̂`, `ŷ` and
    /// `ẑ` exactly, each as written ([`UnitVec3::exact_x`] and its
    /// siblings), where [`Self::axes_xy`] computes its `w` as `x̂ × ŷ`.
    /// The two are one frame at every scalar that represents `0` and
    /// `±1`, but at `Sym` the computed cross product is a different
    /// expression from the stated `ẑ`; a caller whose arithmetic reads
    /// the world's own axes as written takes this one.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Translation`]
    /// for an origin that is not finite.
    pub fn world_at(origin: Point3<T>) -> Result<Self, RigidMotionError> {
        Ok(Self {
            origin: finite(origin, MotionPart::Translation)?,
            axes: held::Axes::world(),
        })
    }

    /// **This motion's turn alone**: the axes kept, the origin at the
    /// coordinate origin.
    #[must_use]
    pub fn turn_alone(self) -> Self {
        Self {
            origin: Point3::origin(),
            ..self
        }
    }

    /// **This frame with its axes re-chosen among its own, signed**: `u`
    /// is this frame's axis `u.0` (`0`, `1`, `2` for `u`, `v`, `w`),
    /// reversed where `u.1`, `v` likewise, and `w` the signed third axis
    /// their cross product is — the frame's axes as a signed permutation,
    /// pure field shuffling and negation, so the result is exactly as
    /// rigid as this frame and nothing is decided. The origin is kept.
    /// `None` where the two name one axis, or an index is not an axis.
    #[must_use]
    pub fn with_signed_axes(self, u: (usize, bool), v: (usize, bool)) -> Option<Self> {
        let k = match (u.0, v.0) {
            (0, 1) | (1, 0) => 2,
            (1, 2) | (2, 1) => 0,
            (2, 0) | (0, 2) => 1,
            _ => return None,
        };
        let signed = |negative: bool| {
            if negative {
                Signed::Negated
            } else {
                Signed::Kept
            }
        };
        // `axes[i] × axes[j] = axes[k]` for the cyclic order, its negative
        // for the other.
        let cyclic = (u.0 + 1) % 3 == v.0;
        Some(Self {
            origin: self.origin,
            axes: self.axes.relabelled([
                (u.0, signed(u.1)),
                (v.0, signed(v.1)),
                (k, signed(u.1 ^ v.1 ^ !cyclic)),
            ]),
        })
    }

    /// **This motion's axes spun about the unit `axis` by `angle`**, the
    /// origin kept: the axes [`RigidMotion::carried_by`] gives under
    /// [`Self::rotation_by`] of the two, so nothing is decided, and a turn
    /// that permutes the axes and signs them leaves every entry as it is.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Angle`] for an
    /// angle that is not finite.
    pub fn spun_about(self, axis: UnitVec3<T>, angle: Angle<T>) -> Result<Self, RigidMotionError> {
        let turn = Self::rotation_by(axis, angle)?;
        Ok(Self::image(self.origin, turn.linear(), self.linear()))
    }
}

impl<T: SpanLocate> RigidMotion<T> {
    /// **The `f64` motion this one's value channel holds**: every
    /// component through [`SpanLocate::point_value`], or `None` when a
    /// component has no single finite `f64` — poison, or an enclosure
    /// wider than a point. The one crossing between scalars
    /// ([module docs](self)), and the read a structure selected at
    /// `f64` makes of a placement held at a lane scalar.
    #[must_use]
    pub fn point_value(self) -> Option<RigidMotion<f64>> {
        let read = |x: T| x.point_value().filter(|x| x.is_finite());
        let o = self.origin;
        Some(RigidMotion {
            origin: Point3::new(read(o.x)?, read(o.y)?, read(o.z)?),
            axes: self.axes.point_value()?,
        })
    }
}

impl<T: Real> RigidMotion<T> {
    /// **A frame squared with no decision**: the third axis `w` over its
    /// own length, the first the part of `u` square to it (`square_part`:
    /// `w × (u × w)` at `f64`, `u − w(w·u)` at an enclosure) over its own
    /// length, and the second their cross product. For a `u` already
    /// square to rounding (a frame's own stated axes) the part moves `u`
    /// by far less than its own width at an enclosure scalar. Each is
    /// unit, and the three orthonormal and right-handed, over the reals
    /// wherever `w` and `u`'s part square to it are not zero; where one
    /// is, the axes are poison (the totality policy's NaN or NaI, which
    /// the predicate layer catches). Nothing is decided, so no band and
    /// no refusal. `origin` and every entry's finiteness are the
    /// caller's: a non-finite entry is poison in the axes it reaches.
    ///
    /// It is the door a frame derived from two directions enters the type
    /// through, where no frame carries it; a construction that can
    /// decide its frame decides it
    /// ([`RigidMotion::from_axis_and_reference`]).
    ///
    /// **Stated directions are a choice** (DESIGN `[scalars]`): where `w`
    /// and `u` are certified points at a plain enclosure
    /// ([`Real::stated_point`]), the frame they state does not vary over
    /// the box, so it is minted at `f64` (this squaring there) and read
    /// into the scalar by its enclosure, the polar factor of the `f64`
    /// frame (`RigidMotion`'s walk, the read a stored frame takes),
    /// `origin` kept as given. Directions that are not points (a bracket,
    /// a value over the box) are a claim about the reals they enclose and
    /// are squared at the scalar, as above: where the scalar offers it
    /// ([`Real::square_frame`]), by the centered form, the squaring of a
    /// point of the box plus its derivatives over the box times the box's
    /// reach from it, met with the plain evaluation. It encloses the frame
    /// every point of the box squares to and is never wider than the
    /// plain one, whose dependency widens each step: over brackets of
    /// half-widths `10⁻¹²` to `10⁻⁶` the plain frame's widest entry is a
    /// median 4.4 times the centered one's (the width row,
    /// `a_bracket_frames_squaring_is_never_wider_than_the_plain_and_narrower_where_it_counts`).
    #[must_use]
    pub fn squared(origin: Point3<T>, w: Vec3<T>, u: Vec3<T>) -> Self {
        if let Some(columns) = T::square_frame([w.x, w.y, w.z], [u.x, u.y, u.z]) {
            return Self {
                origin,
                axes: held::Axes::enclosed(columns),
            };
        }
        Self {
            origin,
            axes: held::Axes::squared(w, u),
        }
    }

    /// **[`RigidMotion::squared`] about a unit axis the caller holds**:
    /// `u`'s part square to it over its length (`square_part`), and their
    /// cross product. At a point scalar `w` is taken over its own length
    /// too, so it can stand an ulp or two off the bits handed in: how far
    /// off unit an axis arrives does not reach the frame. For a frame
    /// derived from an axis and a raw reference, as a section plane's from
    /// its normal and a chord: no frame carries it, so its `u` is the
    /// reference's residual, and nothing is decided.
    #[must_use]
    pub fn squared_about(origin: Point3<T>, w: UnitVec3<T>, u: Vec3<T>) -> Self {
        Self {
            origin,
            axes: held::Axes::squared_about(w, u),
        }
    }
}

/// **`x`'s part square to the unit `a`**: at a point scalar posed as
/// `a × (x × a)`, equal to `x − a(a·x)` over the reals and well
/// conditioned where that is not. The difference cancels to the part's
/// size as `x` nears the axis, keeping a component along `a` of `x`'s
/// own rounding, so its direction is off square by about `u/width`
/// (`width` the sine of `x`'s angle off `a`). Here each component of
/// `x × a` is a difference of two products of the part's own size, and
/// the outer product leaves a component along `a` within a few units of
/// roundoff of the result's length, at every width: the frame it seams
/// is a rotation to a few units (the mint invariant, module docs). A
/// zero component of the seam reads `+0`: the outer product's difference
/// of two zero products can read `−0`, which an `atan2` read off the seam
/// turns by half a turn, so the zero vector is added (`−0 + 0 = +0`, every
/// other value unchanged).
///
/// It is [`Vec3::reject_from`]'s cross-form rejection about an axis that
/// is unit by its witness, so without that door's division by `|a|²`,
/// which here would add a rounding and move every bit for no reach the
/// session box asks of it.
///
/// At an enclosure scalar ([`Witness::Exact`](crate::Witness::Exact))
/// it is `x − a(a·x)`: either form encloses the same real part, so there
/// rounding is the enclosure's, and the frame the centred squaring
/// (`Real::square_frame`) builds on the difference is the narrower
/// (`mint_rows`' enclosure row says by how much); `Interval` frames
/// squared from brackets keep their bits. The mints that square a seam
/// about an axis read it here.
fn square_part<T: Real>(a: Vec3<T>, x: Vec3<T>) -> Vec3<T> {
    match T::WITNESS {
        crate::Witness::Inexact => a.cross(x.cross(a)) + Vec3::zero(),
        crate::Witness::Exact => x - a * a.dot(x),
    }
}

/// The columns `[u, v, w]` of [`RigidMotion::squared_about`] of `w`
/// squared, at any scalar: the plain squaring, the one formula both of
/// the centered form's evaluations run ([`Real::square_frame`]).
pub(crate) fn squared_columns<T: Real>(w: [T; 3], u: [T; 3]) -> [[T; 3]; 3] {
    let axes = held::Axes::squared(Vec3::new(w[0], w[1], w[2]), Vec3::new(u[0], u[1], u[2]));
    [axes.u(), axes.v(), axes.w()].map(|d| {
        let v = d.get();
        [v.x, v.y, v.z]
    })
}

impl<T: Real> RigidMotion<T> {
    /// **[`RigidMotion::squared_about`] with stated directions read as a
    /// choice**: where `w` and `u` are certified points at a plain
    /// enclosure ([`Real::stated_point`]), the frame minted at `f64` and
    /// read into the scalar by its enclosure, exactly as
    /// [`RigidMotion::squared`] reads them, so `w` is then the `f64`
    /// squaring's axis read by its enclosure, not `w`'s own bits;
    /// elsewhere (at `f64`, and where either is a bracket) `squared_about`.
    /// The door for a frame about an axis the caller holds and a reference square to it by the caller's
    /// construction (a seam, a radial, a ruling in the section plane):
    /// nothing is decided, and a stated frame is no wider at an enclosure
    /// than the frame door's own. At `f64` it is `squared_about`.
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "the held-stated door's own fallback where no stated read applies (at `f64`, and at a bracket)"
    )]
    pub fn squared_about_stated(origin: Point3<T>, w: UnitVec3<T>, u: Vec3<T>) -> Self {
        let [w3, u3] = [w.get(), u].map(|v| [v.x, v.y, v.z]);
        if [w3, u3]
            .as_flattened()
            .iter()
            .all(|x| x.stated_point().is_some())
        {
            return Self::squared(origin, w.get(), u);
        }
        Self::squared_about(origin, w, u)
    }

    /// **Whether `u` is square to `w` to rounding**: the premise of a
    /// reference square by its caller's construction
    /// ([`RigidMotion::squared_about_stated`]), for a debug assertion at
    /// the call. False only where the bracket of `w·u` lies wholly past
    /// `2⁻³⁰·|u|`, a cosine of `2⁻³⁰` between `w` and `u` that no rounding
    /// of a construction reaches and no reference decided square in a band
    /// is owed; true where nothing is measured. Scaled by `|u|` alone, so
    /// a short reference is held to the same cosine as a long one.
    #[must_use]
    pub fn square_to_rounding(w: UnitVec3<T>, u: Vec3<T>) -> bool {
        let d = w.get().dot(u);
        match (d.told_reading().ends(), u.dot(u).told_reading().ends()) {
            (Some((lo, hi)), Some((_, top))) => {
                let charge = 2f64.powi(-30) * top.abs().sqrt();
                !(lo > charge || hi < -charge)
            }
            _ => true,
        }
    }
}

impl<T: Real> RigidMotion<T> {
    /// **This frame placed at another origin**, its axes kept bit for
    /// bit. Nothing is decided: the origin's finiteness is the caller's,
    /// as for [`RigidMotion::squared`].
    #[must_use]
    pub fn with_origin(self, origin: Point3<T>) -> Self {
        Self { origin, ..self }
    }

    /// **One of two frames, by the sign of `d`**: `when_le` where
    /// `d ≤ 0`, `when_gt` where it is positive, entry by entry through
    /// [`Real::select_le_zero`]. Each is a frame, so where the sign is
    /// decided the result is one of them exactly; at a scalar that
    /// selects without deciding (an enclosure straddling zero) each
    /// entry encloses both, so the result encloses each frame the
    /// selection could name.
    #[must_use]
    pub fn select_le_zero(d: T, when_le: Self, when_gt: Self) -> Self {
        Self {
            origin: Point3::origin()
                + Vec3::select(
                    d,
                    when_le.origin - Point3::origin(),
                    when_gt.origin - Point3::origin(),
                ),
            axes: held::Axes::selected(d, when_le.axes, when_gt.axes),
        }
    }

    /// **This frame run back**: `w` and `v` reversed, `u` kept, a frame's
    /// own axes negated, so nothing is decided.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self {
            axes: self.axes.relabelled([
                (0, Signed::Kept),
                (1, Signed::Negated),
                (2, Signed::Negated),
            ]),
            ..self
        }
    }

    /// **This frame run back, its reversed axes spelled `0 − e`**: the
    /// frame [`RigidMotion::reversed`] is, `u` kept and `v`, `w` reversed,
    /// each written as its difference from zero rather than its negation.
    /// The two agree except that a zero component comes out `+0` here
    /// whichever sign it had, so a caller whose run-back axis was spelled
    /// `0 − n` reads it bit for bit. Nothing is decided.
    #[must_use]
    pub fn reversed_as_difference(self) -> Self {
        Self {
            axes: self.axes.relabelled([
                (0, Signed::Kept),
                (1, Signed::Difference),
                (2, Signed::Difference),
            ]),
            ..self
        }
    }

    /// **This frame rolled a quarter turn about its own `u`**: `v`
    /// becomes the old `w` and `w` the old `v` reversed, spelled `0 − v`
    /// (as [`RigidMotion::reversed_as_difference`] spells it), which is
    /// the old `u × w` where the frame is exact. Its own axes permuted
    /// and one reversed, so nothing is decided.
    #[must_use]
    pub fn rolled(self) -> Self {
        Self {
            axes: self.axes.relabelled([
                (0, Signed::Kept),
                (2, Signed::Kept),
                (1, Signed::Difference),
            ]),
            ..self
        }
    }

    /// **This frame turned a quarter turn about its own `w`**: `u` becomes
    /// the old `v` and `v` the old `−u`, its own axes permuted and
    /// negated, so nothing is decided.
    #[must_use]
    pub fn quarter_turned(self) -> Self {
        Self {
            axes: self.axes.relabelled([
                (1, Signed::Kept),
                (0, Signed::Negated),
                (2, Signed::Kept),
            ]),
            ..self
        }
    }

    /// **This frame turned a half turn about its own `w`**: `u` and `v`
    /// reversed, so nothing is decided.
    #[must_use]
    pub fn half_turned(self) -> Self {
        Self {
            axes: self.axes.relabelled([
                (0, Signed::Negated),
                (1, Signed::Negated),
                (2, Signed::Kept),
            ]),
            ..self
        }
    }

    /// **This frame's image under `by`**: its origin through
    /// [`RigidMotion::transform_point`] and each axis through `by`'s
    /// linear part, a rigid image of a rigid frame, so nothing is
    /// decided. The axes stored are the rotation nearest that image
    /// ([`stepped`]), so a chain of moves does not drift off
    /// rigid.
    #[must_use]
    pub fn carried_by(self, by: Self) -> Self {
        Self::image(by.transform_point(self.origin), by.linear(), self.linear())
    }

    /// **This frame's image under a reflection, kept right-handed by
    /// reversing its `negated` axis**: its origin through the map and each
    /// axis through the map's linear part, the `negated` one reversed. A
    /// reflection turns a right-handed triple left-handed, so reversing one
    /// image column is what makes the image a frame, and which one is the
    /// reader's convention (a plane's normal is its outward side,
    /// [`Negated::W`]; a conic keeps its axis and parameter and reverses
    /// its `v`, [`Negated::V`]). Nothing is decided: a [`Reflection`] is an
    /// isometry by its construction. The axes stored are the rotation
    /// nearest that image ([`stepped`]).
    #[must_use]
    pub fn reflected_by(self, map: &Reflection<T>, negated: Negated) -> Self {
        let map = map.to_affine();
        Self {
            origin: map.transform_point(self.origin),
            axes: held::Axes::image(map.linear, self.linear(), Some(negated)),
        }
    }

    /// **This frame turned about its own `w` onto the direction of `d`**,
    /// a vector of its own `uv` plane: `d` normalized
    /// ([`UnitVec2::normalized`]), then [`RigidMotion::spun_onto`]. A
    /// zero `d` yields a poisoned frame.
    #[must_use]
    pub fn spun_toward(self, d: Vec2<T>) -> Self {
        self.spun_onto(UnitVec2::normalized(d))
    }

    /// **This frame turned about its own `w` onto the unit `c`**, a
    /// direction of its own `uv` plane: `u` becomes this frame turning
    /// `(c, 0)` and `v` this frame turning `c`'s quarter turn, the origin
    /// kept. `c` and its quarter turn are a unit and perpendicular at every
    /// value of `c`'s inputs, so the image is a rotation of this one, and
    /// the axes stored are the rotation nearest it ([`stepped`]):
    /// `u` is the placed sketch direction ([`RigidMotion::transform_vec`])
    /// and `w` this frame's, each to a rounding. A `c` along an axis of the
    /// plane leaves every entry as it is.
    #[must_use]
    pub fn spun_onto(self, c: UnitVec2<T>) -> Self {
        let c = c.get();
        let along = Vec3::new(c.x, c.y, T::zero());
        // `0 − y`, not `UnitVec2::quarter_turn`'s `−y`: the image's `v`
        // reads a zero `+0`, as a difference of two placed points would.
        let left = Vec3::new(T::zero() - c.y, c.x, T::zero());
        let turn = Mat3::from_cols(along, left, Vec3::unit_z());
        Self::image(self.origin, self.linear(), turn)
    }

    /// **`d`'s components in this frame's `uv` plane**, on the `v` that the
    /// frame holds. At an enclosure a second axis read as `w × u` is several
    /// times wider.
    #[must_use]
    pub fn across(self, d: Vec3<T>) -> Vec2<T> {
        Vec2::new(d.dot(self.u().get()), d.dot(self.v().get()))
    }

    /// **The direction of `d`'s shadow on this frame's `uv` plane**, in the
    /// plane's own coordinates: `d`'s components there over `√(1 − h²)`,
    /// `h` its component along `w`. `d` is unit, so that is their length,
    /// and the quotient is a unit over the reals. An enclosure is as wide as
    /// the components, where dividing by their own length would widen it by
    /// as much again. A `d` along `w` casts none, and is poison.
    #[must_use]
    pub fn shadow(self, d: UnitVec3<T>) -> UnitVec2<T> {
        let h = d.get().dot(self.w().get());
        nearest_in_plane(self.across(d.get()) / (T::one() - h.powi(2)).sqrt())
    }

    /// **The first axis of `of` once its `uv` plane is rolled into this
    /// frame's**, in this frame's plane coordinates: its image under the least
    /// turn that takes `of`'s `w` onto this frame's, or onto its reverse
    /// where that is nearer. A turn's image of a unit, and in the plane since
    /// it is square to `w`, so it is a unit over the reals, and is not divided
    /// by its length at an enclosure ([`Self::shadow`]).
    #[must_use]
    pub fn rolled_seam(self, of: Self) -> UnitVec2<T> {
        let u = of.u().get();
        nearest_in_plane(self.across(u) - self.roll_off(of.w(), u))
    }

    /// **What the roll of [`Self::rolled_seam`] takes from the shadow of
    /// `d`**, a vector of the plane square to `axis`: `d`'s components in this
    /// frame's `uv` plane, less those of its rolled image. It is formed as
    /// itself, a product of two leans, and so is as small as they are.
    ///
    /// The least turn of a unit `a` onto a unit `w` takes a `d` square to `a`
    /// to `d − (a + w)(d·w)/(1 + a·w)`; `a` is `axis` on `w`'s side, so the
    /// divisor is at least one.
    #[must_use]
    pub fn roll_off(self, axis: UnitVec3<T>, d: Vec3<T>) -> Vec2<T> {
        let (a, w) = (axis.get(), self.w().get());
        let side = a.dot(w);
        let facing = |x: T| T::select_le_zero(side, T::zero() - x, x);
        let Vec2 { x, y } = self.across(a);
        Vec2::new(facing(x), facing(y)) * (d.dot(w) / (T::one() + facing(side)))
    }
}

/// The unit nearest `v`, a unit over the reals by the caller's formula
/// ([`Real::nearest_unit`]).
fn nearest_in_plane<T: Real>(v: Vec2<T>) -> UnitVec2<T> {
    let [x, y, _] = T::nearest_unit([v.x, v.y, T::zero()]);
    UnitVec2::by_identity(Vec2::new(x, y))
}

impl<T: Real> RigidMotion<T> {
    /// **A test's fixture motion built at `U`**, every entry through
    /// `f`, by the walk [`MapScalar`](crate::scalar_map::MapScalar) takes:
    /// test builds only. Between scalars of one witness kind the image is
    /// stored as `f` answers it, so a closure that is no lift makes no
    /// frame.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(self, f: impl Fn(T) -> U) -> RigidMotion<U> {
        self.walk_by(f)
    }

    /// **This frame at another scalar**, one of the two reads the module
    /// docs' "Crossing scalars" names. `f` is a lift: it reads each
    /// entry's value at the target scalar (an embedding such as
    /// `Real::from_f64`, a bracket, a value channel) and keeps its point.
    ///
    /// - **Between two scalars of one [`Witness`](crate::Witness) kind**
    ///   the claim is the same claim, so the entries are carried through
    ///   `f` as they are, and the image evaluates to the source bit for
    ///   bit in its value channel (a dual or form over an enclosure read
    ///   at `Interval` by its bracket), the derivative channel of a dual
    ///   or form target as `f` answers it (`mint_rows`' walk row pins it
    ///   on `f64`, dual and form targets).
    /// - **From `f64` to `Interval`** a rounded entry read as an
    ///   enclosure encloses nothing, so the image is the polar factor of
    ///   the mapped entries, enclosed ([`Real::enclose_rotation`]); its
    ///   entries are not `f`'s images verbatim.
    /// - **Across kinds into any other target** (a dual or form over an
    ///   enclosure, or `f64`, whose read is [`RigidMotion::point_value`])
    ///   there is no read: it fails a debug assertion, and a release
    ///   build answers the frame poisoned.
    ///
    /// The kind is a property of the two types, so which branch runs is
    /// fixed at compile time and reads no value.
    #[must_use]
    pub(crate) fn walk_by<U: Real>(self, f: impl Fn(T) -> U) -> RigidMotion<U> {
        let origin = self.origin.map(&f);
        if T::WITNESS == U::WITNESS {
            RigidMotion {
                origin,
                axes: self.axes.carried(f),
            }
        } else {
            let column = |d: UnitVec3<T>| {
                let c = d.get().map(&f);
                [c.x, c.y, c.z]
            };
            let stated = [column(self.u()), column(self.v()), column(self.w())];
            let stated_whole = stated.iter().flatten().all(|x| !x.is_poison());
            match U::enclose_rotation(stated) {
                Some([u, v, w]) => {
                    // Every mint stores a rotation within its rounding
                    // (η far below ½, the determinant near 1), so a whole
                    // stored frame never reaches the poison arm; a frame
                    // that does was built off its mints, a kernel defect.
                    debug_assert!(
                        !stated_whole || !u[0].is_poison(),
                        "a stored frame read at an enclosure named no rotation: \
                         η not below ½ or its determinant not positive"
                    );
                    RigidMotion {
                        origin,
                        axes: held::Axes::enclosed([u, v, w]),
                    }
                }
                None => {
                    debug_assert!(
                        false,
                        "no read carries a frame into a lane: the target is not a plain enclosure"
                    );
                    RigidMotion {
                        origin,
                        axes: held::Axes::poisoned(),
                    }
                }
            }
        }
    }
}

impl RigidMotion<f64> {
    /// **The `f64` door**: a raw [`Affine3`] at `f64` admitted as the
    /// rotation nearest it ([`stepped`]) and its translation, when
    /// each of its seven rigidity margins is zero within its own rounding;
    /// otherwise refused [`RigidMotionError::NotRigid`], naming the first
    /// margin that is not. The one door from twelve numbers into the type,
    /// asked of a matrix a caller holds at `f64` (the viewer's placement
    /// gesture and layout, a library caller's matrix). Every other motion
    /// is minted by its construction, at its own scalar.
    ///
    /// First the linear part's finiteness: a non-finite entry is the
    /// caller's input, refused [`RigidMotionError::NonFinite`] naming
    /// [`MotionPart::Linear`]. The seven margins, in order: the three
    /// column norms squared less one, the three pairwise
    /// orthogonalities, the determinant less one.
    ///
    /// **Exact apart from rounding.** A margin whose magnitude is at
    /// most the rounding a short chain is charged against the margin's
    /// own term bound ([`crate::rounding_charge`],
    /// [`crate::SHORT_CHAIN_ULPS`] units of roundoff of the sum of the
    /// magnitudes it subtracts: `|c|² + 1` for a norm, `|cᵢ|² + |cⱼ|²`
    /// for an orthogonality, the mean squared norm cubed plus one for the
    /// determinant) is the margin of a rigid map stored in floating
    /// point. For one motion applied about the box's centre it fits
    /// inside the admission floor
    /// ([`crate::tolerance::ADMISSION_FLOOR`]): each margin's term bound
    /// is about 2, so a defect `δ` of at most `32u` displaces an in-box
    /// point, no farther than half the box's diagonal from its centre, by
    /// at most `16u·D`, half the floor's `32u·D`.
    ///
    /// The defect goes no further than this door: what is stored is the
    /// nearest rotation, a few units of roundoff off one ([module
    /// docs](self), "The mint invariant"), and a product of stored frames
    /// is taken to its own, so composed frames do not add their defects.
    /// What the admission costs is once, here: a point of the image stands
    /// off where the twelve numbers put it by about half the defect at its
    /// distance from the map's origin, which can be up to `D`.
    ///
    /// Beyond the charge the map is not rigid and is refused: no band is
    /// asked and nothing is levered. Then the translation's finiteness.
    /// The door decides nothing and logs no row.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NotRigid`] naming the check, or
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Linear`] (an
    /// entry, or a margin an entry's square overflows) or
    /// [`MotionPart::Translation`].
    pub fn check_rigid(map: &Affine3<f64>) -> Result<Self, RigidMotionError> {
        finite_linear(map)?;
        // In order, so a column far off unit refuses as that column's
        // defect before a later margin's charge overflows on it.
        for (check, m) in charged_margins(map) {
            if !margin_finite(m) {
                return Err(RigidMotionError::NonFinite(MotionPart::Linear));
            }
            if !within_rounding(m) {
                return Err(RigidMotionError::NotRigid { check });
            }
        }
        let origin = finite(at(map.translation), MotionPart::Translation)?;
        Ok(Self::from_linear(map.linear, origin))
    }

    /// **The frame that two stated directions name**, an axis and a
    /// reference as a file or a saved document holds them: `w` along the
    /// axis, `u` along the reference's part square to it, `v` their cross
    /// product over its length.
    ///
    /// The two are kept as stated unless squaring them, as
    /// [`Self::from_axis_and_reference`] does, brings the three axes nearer
    /// square (`held::Axes::stated`). So a frame this door returned, written
    /// as its `w` and `u` and read again, is that frame, and one read and
    /// written over and over does not move.
    ///
    /// Where the pair is corrected, or cannot be, the axis's length and the
    /// reference's part square to it are decided first, in that order, as
    /// [`Self::from_axis_and_reference`] decides them. A pair that stands as
    /// stated decides nothing and logs no row.
    ///
    /// # Errors
    ///
    /// [`Self::from_axis_and_reference`]'s, on every pair that it refuses.
    pub fn from_stated_directions(
        origin: Point3<f64>,
        axis: Vec3<f64>,
        reference: Vec3<f64>,
        site: impl Names,
        band: Band,
    ) -> Result<Self, OrthonormalizeError> {
        let read = held::Axes::stated(axis, reference);
        if !matches!(read, Some((_, 0))) {
            let aim = UnitVec3::new(axis, site, band).map_err(|error| OrthonormalizeError {
                axis: OrthoAxis::U,
                error,
            })?;
            Self::residual(aim, reference, site, band)?;
        }
        // Past the two decisions both directions have a length, so a
        // correction was measured.
        let axes = read.map_or_else(held::Axes::poisoned, |(axes, _)| axes);
        Ok(Self { origin, axes })
    }
}

impl<T: Decide> RigidMotion<T> {
    /// **The frame aimed along the unit `d`, standing at `origin`**: `w =
    /// d`, and `u`, `v` the images of `x̂`, `ŷ` under the shortest turn
    /// carrying `ẑ` onto `d`, at a point scalar every column over its
    /// length ([`RigidMotion::squared_about`]); rational in `d = (a, b, c)` with the one
    /// divisor `1 + c`; where `c` reads negative ([`reads_negative`]) it
    /// aims from `−ẑ` instead (divisor `1 − c`), after the half turn about
    /// `x̂`. Both carry `ẑ` to `d`, and the mint takes the one whose
    /// divisor is at least one, never its caller: rigid within rounding
    /// at every `d`.
    ///
    /// # Errors
    ///
    /// [`RigidMotionError::NonFinite`] naming [`MotionPart::Linear`]
    /// where a column is not finite, or [`MotionPart::Translation`] for
    /// an origin that is not.
    pub fn aimed(origin: Point3<T>, d: UnitVec3<T>) -> Result<Self, RigidMotionError> {
        let dv = d.get();
        let (a, b, c) = (dv.x, dv.y, dv.z);
        let one = T::one();
        let (x, y) = if reads_negative(c) {
            let k = one - c;
            (
                Vec3::new(one - a.powi(2) / k, T::zero() - a * b / k, a),
                Vec3::new(a * b / k, b.powi(2) / k - one, T::zero() - b),
            )
        } else {
            let k = one + c;
            (
                Vec3::new(one - a.powi(2) / k, T::zero() - a * b / k, T::zero() - a),
                Vec3::new(T::zero() - a * b / k, one - b.powi(2) / k, T::zero() - b),
            )
        };
        for column in [x, y] {
            finite(at(column), MotionPart::Linear)?;
        }
        Ok(Self {
            origin: finite(origin, MotionPart::Translation)?,
            axes: held::Axes::aimed(d, x, y),
        })
    }
}

impl<T: Decide> RigidMotion<T> {
    /// **The test door, at any scalar**: a raw [`Affine3`] a suite builds
    /// as twelve numbers, admitted as the rigid motion it is, its columns
    /// as given, when each of its seven rigidity margins is within its own
    /// rounding ([`RigidMotion::check_rigid`]'s rule) or, beyond it,
    /// levered by the session box and decided `Zero` against `band`. Only
    /// `crate::test_support::rigid` reaches it: no production door
    /// re-derives a motion's rigidity from its entries at a box scalar,
    /// where a motion is minted by its construction instead.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn admitted_for_a_suite(
        map: &Affine3<T>,
        band: Band,
    ) -> Result<Self, RigidMotionError> {
        if !within_its_rounding(map)? {
            for (check, m) in charged_margins(map) {
                let margin = crate::predicate::Margin::levered(
                    m.toward_zero(),
                    crate::predicate::Lever::session_box(),
                );
                match crate::k_stats::decide(check, margin, band) {
                    Ok(Sign::Zero) => {}
                    Ok(Sign::Positive | Sign::Negative) => {
                        return Err(RigidMotionError::NotRigid { check });
                    }
                    Err(source) => {
                        return Err(RigidMotionError::Undecided {
                            check,
                            source: source.erased(),
                        });
                    }
                }
            }
        }
        let origin = finite(at(map.translation), MotionPart::Translation)?;
        Ok(Self::as_given(map.linear, origin))
    }

    /// **A computed pair, orthonormalized** — Gram–Schmidt, with `u`
    /// normalized and KEPT while `v` yields its component along `u`. A
    /// pair of signed basis vectors needs no decision: it is a written
    /// turn ([`Self::turned`]).
    ///
    /// Two decisions, both through [`UnitVec3::new`] under the one
    /// funnel name the CALLER owns the pair under: the first axis's
    /// own length, then the second axis's residual perpendicular to
    /// it. One name and not two, because which of the pair a refusal
    /// is about is [`OrthonormalizeError`]'s own field and a K reader is
    /// after the layer that owns the value rather than the leg. A pair
    /// that spans no plane is a decided-zero residual, so "these two
    /// are parallel" is stated as a length at the door every direction
    /// length is decided at, rather than as a perpendicularity
    /// predicate of its own.
    ///
    /// Evaluation order (fixed, D9): `u = normalize(u_raw)`, then
    /// `v_perp` the part of `v_raw` square to `u` (`square_part`: `u ×
    /// (v_raw × u)` at `f64`, `v_raw − u·(v_raw·u)` at an enclosure), then
    /// `v = normalize(v_perp)`, then `w = u × v`, over its length at a point
    /// scalar. On a pair that is
    /// already exactly orthonormal every step is exact and the frame's
    /// axes are the caller's vectors bit for bit, with one exception: a
    /// `−0.0` component of `v_raw` comes back `+0.0`, because the part
    /// writes a zero `+0`.
    ///
    /// # Errors
    ///
    /// [`OrthonormalizeError`] naming [`OrthoAxis::U`] or [`OrthoAxis::V`]
    /// and carrying the direction door's own fact.
    pub fn gram_schmidt(
        origin: Point3<T>,
        u_raw: Vec3<T>,
        v_raw: Vec3<T>,
        site: impl Names,
        band: Band,
    ) -> Result<Self, OrthonormalizeError> {
        let u = UnitVec3::new(u_raw, site, band).map_err(|error| OrthonormalizeError {
            axis: OrthoAxis::U,
            error,
        })?;
        let v = Self::residual(u, v_raw, site, band)?;
        Ok(Self {
            origin,
            axes: held::Axes::crossed(u, v),
        })
    }

    /// The Gram–Schmidt residual of `raw` against the kept witness
    /// `kept`, decided — the one spelling of the second authored
    /// axis, shared by every mint that has one.
    fn residual(
        kept: UnitVec3<T>,
        raw: Vec3<T>,
        site: impl Names,
        band: Band,
    ) -> Result<UnitVec3<T>, OrthonormalizeError> {
        UnitVec3::new(square_part(kept.get(), raw), site, band).map_err(|error| {
            OrthonormalizeError {
                axis: OrthoAxis::V,
                error,
            }
        })
    }

    /// **An aim already decided, plus a perpendicular the CALLER
    /// forms**: `perp_raw ⊥ aim` over the reals is this door's
    /// precondition, which is why it is not public. The public aim door
    /// is [`Self::from_aim_and_reference`], which forms the perpendicular
    /// itself.
    ///
    /// Evaluation order (fixed, D9): `perp_raw`'s length is decided and
    /// `perp_raw` taken over it; then, at an enclosure, that is `u`,
    /// `v = aim × u` and `w` the aim itself; at a point scalar the frame is
    /// squared about the aim ([`Self::squared_about`]), since a
    /// perpendicular formed as a cross product with the aim stands off
    /// square by its rounding over the roll's sine. A `perp_raw` on the aim
    /// line refuses at the length's decision.
    ///
    /// # Errors
    ///
    /// [`OrthonormalizeError`] under [`OrthoAxis::V`] when `perp_raw` has
    /// no decided direction — it lies on the aim line, or it
    /// overflowed the norm, underflowed out of the format, or landed
    /// in the band.
    pub(in crate::linalg) fn from_aim(
        origin: Point3<T>,
        aim: UnitVec3<T>,
        perp_raw: Vec3<T>,
        site: impl Names,
        band: Band,
    ) -> Result<Self, OrthonormalizeError> {
        let decided = UnitVec3::new(perp_raw, site, band).map_err(|error| OrthonormalizeError {
            axis: OrthoAxis::V,
            error,
        })?;
        Ok(Self {
            origin,
            axes: held::Axes::seamed(aim, decided),
        })
    }

    /// **[`Self::gram_schmidt`] with the first axis already decided**:
    /// the frame whose third axis is `aim` and whose first is the part
    /// of `reference` perpendicular to it.
    ///
    /// The axis is not re-decided: it is a witness already, so the one
    /// decision is the residual's. At a point scalar the frame stores the
    /// axis over its length, which can differ from the caller's in its
    /// last bits. A caller whose axis is still RAW wants
    /// [`Self::from_axis_and_reference`], which decides it here rather
    /// than at the call site.
    ///
    /// Evaluation order (fixed, D9): the residual
    /// `reference − aim·(reference·aim)` decided, then the frame the
    /// pair states ([`Self::squared_about_stated`]): `u` the residual's
    /// normalize and `v = aim × u`; where the aim and the reference are
    /// stated points at an enclosure scalar, `u` and `v` the `f64`
    /// frame's read by its enclosure, as every frame door reads them.
    /// At an enclosure `w` is the aim verbatim: the held door's stated
    /// read would replace it with the `f64` squaring's axis read by its
    /// enclosure, which can stand off the aim's own bits, so the frame's
    /// axis and the one the caller holds beside it would part. The
    /// frame so built is rigid to its rounding at the scalar; a point box of
    /// a rounded unit aim encloses no unit vector, so no frame keeping it
    /// verbatim encloses a rotation exactly. At a point scalar `w` is the
    /// aim over its length, as [`Self::squared_about`] takes it. The
    /// decision is this door's; the axes are the frame door's.
    ///
    /// # Errors
    ///
    /// [`OrthonormalizeError`] under [`OrthoAxis::V`] when the residual
    /// has no decided direction — `reference` lies on the aim line, or
    /// the residual overflowed, underflowed, or landed in the band.
    /// [`OrthoAxis::U`] cannot arise: the aim is a witness already.
    pub fn from_aim_and_reference(
        origin: Point3<T>,
        aim: UnitVec3<T>,
        reference: Vec3<T>,
        site: impl Names,
        band: Band,
    ) -> Result<Self, OrthonormalizeError> {
        Self::residual(aim, reference, site, band)?;
        let squared = Self::squared_about_stated(origin, aim, reference);
        Ok(Self {
            axes: squared.axes.about_at_an_enclosure(aim),
            ..squared
        })
    }

    /// **A raw axis and a raw reference**: the spine-and-radial
    /// spelling, where the axis's direction is the frame's `w` and the
    /// reference yields whatever component of it lies along that axis.
    ///
    /// This is [`Self::gram_schmidt`]'s decision with the kept axis
    /// landing in `w` instead of `u`, which is the shape every caller
    /// that places a tube, a skin section or a ring has: a centre, an
    /// axis, and a reference radial the angles are measured from.
    ///
    /// Evaluation order (fixed, D9): `axis_raw`'s length decided, then
    /// the reference's residual square to it decided, then the frame the
    /// pair states, built as [`Self::squared`] builds it: at `f64`, and
    /// over directions that are not stated points, `w = normalize(axis_raw)`
    /// and [`Self::from_aim_and_reference`]'s squaring against it; over
    /// stated points at an enclosure scalar, the `f64` frame read by its
    /// enclosure. The decisions are this door's; the frame is the frame
    /// door's, so this mint and `Frame::new` state one frame bit for bit
    /// wherever the mint decides.
    ///
    /// # Errors
    ///
    /// [`OrthonormalizeError`] under [`OrthoAxis::U`] when `axis_raw` has
    /// no decided direction, and under [`OrthoAxis::V`] when the
    /// reference's residual perpendicular to that axis has none.
    #[expect(
        clippy::disallowed_methods,
        reason = "the decided mint builds its frame exactly as the raw door does, after deciding it"
    )]
    pub fn from_axis_and_reference(
        origin: Point3<T>,
        axis_raw: Vec3<T>,
        reference: Vec3<T>,
        site: impl Names,
        band: Band,
    ) -> Result<Self, OrthonormalizeError> {
        let aim = UnitVec3::new(axis_raw, site, band).map_err(|error| OrthonormalizeError {
            axis: OrthoAxis::U,
            error,
        })?;
        Self::residual(aim, reference, site, band)?;
        Ok(Self::squared(origin, axis_raw, reference))
    }

    /// **The least turn carrying `a` onto `b`, about the axis through
    /// `about`, decided over the `arm` it is consumed over**: the one
    /// least-turn mint (fork 270, `[placement.values]`).
    ///
    /// **Its arithmetic: two spellings of one turn, chosen by the pair**
    /// (geom-core README W1, by what each one's width scales with), through
    /// the one branch `reads_negative` of
    /// `c = a·b`: a choice, not a claim, sound wherever an enclosure of `c`
    /// straddles zero, since both are the same turn over the reals.
    ///
    /// - Where `c` reads negative, near the pole: the matrix of the unit
    ///   quaternion along `(1 + a·b, a × b)`, in its homogeneous form
    ///   (every entry over the quaternion's squared norm), its parts
    ///   evaluated through `h = a + b` as `1 + a·b = |h|²/2` and
    ///   `a × b = a × h`. Near opposed `h` is short and its components carry
    ///   no cancellation, so both parts hold to a few ulps relative to
    ///   their own size, and `a` lands on `b` to a few ulps.
    /// - Where `c` reads non-negative: the Rodrigues form
    ///   `S·v = v + k × v + k × (k × v)/(1 + c)`, `k = a × b`.
    ///
    /// Over 400 drawn pairs a class, at `Interval` over boxes of `±1e-15`
    /// to `±1e-9` on every input, the quaternion's widest entry is about
    /// `0.5×` the Rodrigues form's near opposed (narrower on all 400 pairs
    /// at `δ` from `1e-1` to `1e-7`), and the Rodrigues form is narrower
    /// on the majority of generic pairs (215 of 400 over boxes, 221 at
    /// points); the choice is wider than the narrower of the two on 3 of
    /// 400 generic pairs over boxes of `±1e-12` and `±1e-9`, 2 at `±1e-15`
    /// and 9 at point inputs, and matches the quaternion near opposed. The row
    /// `least_turn_spelling_probe::the_mint_spells_each_class_by_its_narrower_form`
    /// pins each of these. A pair that is one direction turns by the
    /// identity through the Rodrigues form's arithmetic, `k` being zero:
    /// nothing reads whether the pair is one direction, so a lane whose
    /// numbers stand for more than one value (`Sym`'s symbols) turns by
    /// what its inputs are as functions, not by their value at one point.
    /// Such a pair pays both decisions below like any other, so past the
    /// rounding reach it refuses `IllConditioned` too.
    ///
    /// **Its two decisions**, both about the one pole `a = −b`, where
    /// every axis perpendicular to the pair is a least turn and none is
    /// THE one:
    ///
    /// - **the pole verdict**, under `site`: the chord from the pole,
    ///   `|h| = √(2(1 + a·b))`, levered over `arm`, decided positive
    ///   against `band` (`Kε`). It refuses where the turn's answer is
    ///   within the band of having none.
    /// - **the conditioning** ([`LeastTurn::Conditioning`]): the turn's
    ///   lever on its own two directions, `2·arm/|h|` (how far a point at
    ///   `arm` moves per unit of rounding in `a` or `b`), at most the
    ///   run's rounding reach ([`Tol::rounding_reach`], the one
    ///   `Tolerance` door, read off `tol`), decided as
    ///   `reach·|h| − 2·arm` on its enclosure ([`Band::enclosure_sign`]),
    ///   so an enclosure straddling the reach escalates. It refuses where
    ///   the turn's answer is not determined at ε by its inputs.
    ///
    /// `arm` is a bound on what the turn carries, so both decisions take it
    /// as an `f64`, and over a box as the least and the longest of its
    /// members' ([`ArmEnds`]; an arm that is one number converts). A pair is
    /// clear of the pole, or ill conditioned, at the least arm; opposed, or
    /// well conditioned, at the longest; and undecided otherwise
    /// ([`Margin::levered_between`], [`Margin::less_between`]). It comes from
    /// the lever's sources ([`Lever`]): a read of the consumed extent, a
    /// curvature arm, or the session box where no geometry is in hand.
    ///
    /// Evaluation order (fixed, D9): `h = a + b`,
    /// `d = (h·h)/2`, `k = a × h`, the two decisions on `|h|`, the spelling
    /// `c` chooses, then the translation `q − R·q` for
    /// `q = about − Point3::origin()`.
    ///
    /// # Errors
    ///
    /// [`TurnError::Opposed`] when the levered chord decides zero,
    /// [`TurnError::Undecided`] when it cannot be decided,
    /// [`TurnError::IllConditioned`] when the lever decides past the
    /// reach, [`TurnError::ConditioningUndecided`] when that cannot be
    /// decided, and [`TurnError::NonFinite`] naming [`MotionPart::Anchor`]
    /// for an `about` or a translation that is not finite.
    pub fn least_turn(
        a: UnitVec3<T>,
        b: UnitVec3<T>,
        about: Point3<T>,
        arm: impl Into<ArmEnds>,
        site: impl Names,
        band: Band,
        tol: Tol,
    ) -> Result<Self, TurnError> {
        Self::least_turn_minted(
            a,
            b,
            about,
            arm.into(),
            site,
            band,
            Some(tol.rounding_reach()),
        )
    }

    /// **The least turn as a selection**: [`Self::least_turn`]'s one body
    /// and arithmetic and its pole verdict over `arm`, with no
    /// conditioning. The rounding reach bands a quotient where its lever
    /// is consumed (the geom-core README, "Float rounding"); a turn whose
    /// rounding no claim consumes owes it none. Its callers:
    ///
    /// - the path sweep's station step (`crates/sweep/README.md`
    ///   `[sweep.frame]`): the step selects a station's roll as a reference
    ///   vector (fork 266), and each lane mints the station's frame from
    ///   the tangent read there, aimed along it, so nothing claims the
    ///   step's landing;
    /// - a face's chart read before the extent it is consumed over exists
    ///   (`editor_core`'s `mate::value::Chart::selected`, DESIGN
    ///   `[placement]`): a trace reads its faces through the turn before
    ///   the profile's loops resolve, its pole decided over the session
    ///   box, and each carriage that consumes the turn decides its
    ///   conditioning over its own reach;
    /// - a datum's mint (DESIGN `[placement.datums]`): a datum carries
    ///   nothing, so it decides its pole over the session box, and each
    ///   reader decides the turn where it uses it.
    ///
    /// [`Self::least_turn`] is the door for a turn a claim consumes.
    ///
    /// # Errors
    ///
    /// As [`Self::least_turn`], less the two conditioning refusals.
    pub fn least_turn_selected(
        a: UnitVec3<T>,
        b: UnitVec3<T>,
        about: Point3<T>,
        arm: impl Into<ArmEnds>,
        site: impl Names,
        band: Band,
    ) -> Result<Self, TurnError> {
        Self::least_turn_minted(a, b, about, arm.into(), site, band, None)
    }

    /// The one body of [`Self::least_turn`] and
    /// [`Self::least_turn_selected`], deciding the conditioning against
    /// `reach` where one is given (the run's, read through
    /// [`Tol::rounding_reach`] by [`Self::least_turn`]).
    fn least_turn_minted<N: Names>(
        a: UnitVec3<T>,
        b: UnitVec3<T>,
        about: Point3<T>,
        arm: ArmEnds,
        site: N,
        band: Band,
        reach: Option<RoundingReach>,
    ) -> Result<Self, TurnError> {
        let (a, b) = (a.get(), b.get());
        let anchored = |r: Mat3<T>| {
            let anchor = |_| TurnError::NonFinite(MotionPart::Anchor);
            let q = finite(about, MotionPart::Anchor).map_err(anchor)? - Point3::origin();
            let origin = finite(at(q - r * q), MotionPart::Anchor).map_err(anchor)?;
            Ok(Self::from_linear(r, origin))
        };
        let two = T::one() + T::one();
        let h = a + b;
        let d = h.dot(h) / two;
        let k = a.cross(h);
        let chord = h.norm();
        // The pole verdict first; a definite opposed pair refuses there.
        // An undecided one still reads the conditioning: where the lever
        // passes the reach definitely, the pair is ill-conditioned whatever
        // the pole verdict, and a tighter ε (which only shrinks the reach)
        // never builds it, so that refusal is the one reported.
        let pole = match crate::k_stats::decide(site, Margin::levered_between(chord, arm), band) {
            Ok(Sign::Positive) => Ok(()),
            Ok(Sign::Zero | Sign::Negative) => return Err(TurnError::Opposed),
            Err(source) => Err(N::erase(source)),
        };
        let Some(reach) = reach else {
            pole.map_err(TurnError::Undecided)?;
            return anchored(Self::least_turn_spelled(a, b, d, k));
        };
        // The reach is the run's constant, and the arm a bound that the
        // margin spends: the longest holds every member well conditioned,
        // and only the least holds every member ill conditioned.
        let twice = |arm: Lever<f64>| 2.0 * arm.length();
        let (least, longest) = (twice(arm.least()), twice(arm.longest()));
        let conditioning = crate::k_stats::decide(
            LeastTurn::Conditioning,
            Margin::sign_of(reach.at::<T>() * chord).less_between(least, longest),
            Band::enclosure_sign(),
        );
        if let Ok(Sign::Negative) = conditioning {
            return Err(TurnError::IllConditioned {
                lever: chord.middle().map_or(f64::NAN, |c| least / c),
                reach: reach.get(),
            });
        }
        pole.map_err(TurnError::Undecided)?;
        if let Err(source) = conditioning {
            return Err(TurnError::ConditioningUndecided(source.erased()));
        }
        // The spelling, chosen by the pair (W1: by what its width scales
        // with): a choice, not a claim, read off `c`'s midpoint by
        // `reads_negative`, the one branch. Both are
        // the same turn over the reals, so either is sound where an
        // enclosure of `c` straddles zero.
        anchored(Self::least_turn_spelled(a, b, d, k))
    }

    /// The least turn's spelling, chosen by the pair (W1): the quaternion
    /// over `d = |a + b|²/2` and `k = a × (a + b)` where `c` reads
    /// negative, the Rodrigues form otherwise.
    fn least_turn_spelled(a: Vec3<T>, b: Vec3<T>, d: T, k: Vec3<T>) -> Mat3<T> {
        if reads_negative(a.dot(b)) {
            least_turn_linear(d, k)
        } else {
            least_turn_rodrigues(a, b)
        }
    }

    /// **This frame turned onto `direction` by the least turn**: the
    /// least turn carrying [`Self::w`] onto `direction`
    /// ([`Self::least_turn`]), about this frame's own origin, decided over
    /// `arm`, then this frame. It is how a frame across a direction with
    /// no stated reference is spelled: the author writes the frame they
    /// mean (`RigidMotion::axes_xy(p)` for a sweep's start), and its roll
    /// across `direction` is the written one carried by the least turn,
    /// as a placement's spin is measured (D10 `[placement.values]`). The
    /// result's `w` lands on `direction` to a few ulps; where `w` is
    /// bitwise `direction` the turn is the identity and every axis keeps
    /// its value.
    ///
    /// The origin is stored verbatim, since the turn fixes it. The turned
    /// axes are the rotation nearest the product, as a composition's are.
    ///
    /// Its decisions are [`Self::least_turn`]'s, under `site`, over `arm`
    /// ([`Lever`]'s sources; [`Lever::session_box`] where no geometry is
    /// in hand, which refuses widest). The door never chooses a half turn
    /// of its own; the recourse at the pole is to write a different frame
    /// (`RigidMotion::turned(p, x̂, Turns::quarters(2))` has `w = −ẑ`).
    ///
    /// # Errors
    ///
    /// [`Self::least_turn`]'s.
    pub fn turned_onto(
        self,
        direction: UnitVec3<T>,
        arm: impl Into<ArmEnds>,
        site: impl Names,
        band: Band,
        tol: Tol,
    ) -> Result<Self, TurnError> {
        let turn = Self::least_turn(self.w(), direction, Point3::origin(), arm, site, band, tol)?;
        Ok(Self::image(self.origin, turn.linear(), self.linear()))
    }
}

/// **The least turn's rotation from its quaternion `(d, k)`**, `d =
/// |a + b|²/2` and `k = a × (a + b)`: the homogeneous quaternion matrix,
/// every entry over `n² = d² + |k|²` ([`RigidMotion::least_turn`]'s
/// arithmetic, after its decisions). Undecided here: at the pole `n²` is
/// zero and every entry poison.
fn least_turn_linear<T: Real>(d: T, k: Vec3<T>) -> Mat3<T> {
    let two = T::one() + T::one();
    let (x, y, z) = (k.x, k.y, k.z);
    let (dd, xx, yy, zz) = (d.powi(2), x.powi(2), y.powi(2), z.powi(2));
    let n2 = dd + xx + yy + zz;
    Mat3::from_cols(
        Vec3::new(
            dd + xx - yy - zz,
            two * (x * y + d * z),
            two * (x * z - d * y),
        ) / n2,
        Vec3::new(
            two * (x * y - d * z),
            dd - xx + yy - zz,
            two * (y * z + d * x),
        ) / n2,
        Vec3::new(
            two * (x * z + d * y),
            two * (y * z - d * x),
            dd - xx - yy + zz,
        ) / n2,
    )
}

/// **The least turn's rotation in the Rodrigues form**, for `a·b`
/// reading non-negative: `S·v = v + k × v + k × (k × v)/(1 + c)` with
/// `c = a·b` and `k = a × b`, the rational form with its angle
/// eliminated ([`RigidMotion::least_turn`]'s spelling away from the pole,
/// where it is the narrower of the two over a box). Every term past `v`
/// is a multiple of `k`, so a pair that is one direction turns by the
/// identity through the arithmetic alone: bit for bit at a point, where
/// `a × a` is exactly zero, and as a form wherever `k` is the zero form,
/// with no read of whether the pair is one direction.
fn least_turn_rodrigues<T: Real>(a: Vec3<T>, b: Vec3<T>) -> Mat3<T> {
    let c = a.dot(b);
    let k = a.cross(b);
    let one_plus_c = T::one() + c;
    let apply = |v: Vec3<T>| v + k.cross(v) + k.cross(k.cross(v)) / one_plus_c;
    Mat3::from_cols(
        apply(Vec3::unit_x()),
        apply(Vec3::unit_y()),
        apply(Vec3::unit_z()),
    )
}

crate::decisions! {
    /// **What [`RigidMotion::least_turn`] decides of its own**, beside the
    /// pole verdict its caller names.
    pub enum LeastTurn {
        /// The conditioning: the turn's lever against the run's rounding
        /// reach.
        Conditioning,
    }
}

/// **Why no minimal rotation carries one direction onto another**
/// ([`RigidMotion::least_turn`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TurnError {
    /// The chord from the pole, levered over the arm, decided within the
    /// band: the two directions are opposed at ε, so every axis
    /// perpendicular to them turns one onto the other and no rotation is
    /// THE minimal one.
    Opposed,
    /// The levered chord from the pole could not be decided; the
    /// decision's own diagnostic.
    Undecided(Indeterminate),
    /// The turn's lever on its own two directions, `2·arm/|a + b|`,
    /// decided past the run's rounding reach: its answer is not
    /// determined at ε by its inputs (`[placement.values]`).
    IllConditioned {
        /// The lever, read as a number for the report: a pair opposed to
        /// the last digit has a chord of zero, whose lever is infinite.
        lever: f64,
        /// The run's rounding reach ([`Tol::rounding_reach`]).
        reach: f64,
    },
    /// Whether the lever passes the reach could not be decided; the
    /// decision's own diagnostic.
    ConditioningUndecided(Indeterminate),
    /// The axis's anchor point, or the translation it makes, is not a
    /// finite number.
    NonFinite(MotionPart),
}

impl core::fmt::Display for TurnError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Opposed => write!(
                f,
                "the two directions are opposed, so no one minimal rotation turns one onto the \
                 other. Recourse: {TURN_RECOURSE}"
            ),
            Self::Undecided(source) => source
                .undecided(
                    "whether the two directions are opposed",
                    source.lever_ending(TURN_RECOURSE),
                )
                .fmt(f),
            Self::IllConditioned { lever, reach } => write!(
                f,
                "the two directions are so near opposed that the least turn between them levers \
                 their rounding by {lever:e} m, past the run's rounding reach of {reach:e} m, so \
                 the turn is not determined at the tolerance. Recourse: {TURN_RECOURSE}"
            ),
            Self::ConditioningUndecided(source) => source
                .undecided(
                    "whether the least turn between the two directions is determined at the \
                     tolerance",
                    source.lever_ending(TURN_RECOURSE),
                )
                .fmt(f),
            Self::NonFinite(part) => write!(
                f,
                "a rigid motion's {} is not a finite number. {}",
                part.noun(),
                crate::predicate::RANGE_ENDING
            ),
        }
    }
}

impl std::error::Error for TurnError {}

/// The recourse every opposed-turn refusal ends with.
const TURN_RECOURSE: &str = "turn through an intermediate direction, or state the axis";

impl RigidMotion<f64> {
    /// **This motion with each `−0` entry read `+0`**
    /// ([`crate::fold_signed_zero`]): the same rotation and origin at
    /// `f64`, never squared again, for a reader that compares bits. It
    /// moves no value.
    #[must_use]
    pub fn signed_zeros_folded(self) -> Self {
        Self {
            origin: self.origin.map(crate::fold_signed_zero),
            axes: self.axes.signed_zeros_folded(),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::interval::Interval;
    use crate::test_support::RawEnds as _;
    use crate::tolerance::Tol;
    use geom_core::scalar_map::Included as _;

    pub(super) const SITE: crate::test_support::StandIn = crate::test_support::StandIn::Reading;

    /// **A frame's image under a reflection is the frame `negated`
    /// reverses, and right-handed**: a turned frame across a tilted mirror
    /// stores each image column `±M·c` to within ten units of roundoff, the
    /// `negated` one reversed, and `u × v = w` to rounding; across a
    /// coordinate plane, whose map permutes and signs the axes, each to
    /// the bit.
    #[test]
    fn a_reflected_frame_reverses_its_negated_axis_and_stays_right_handed() {
        let band = Band::linear(Tol::witness()).unwrap();
        let frame = RigidMotion::from_axis_and_reference(
            Point3::new(0.3, -1.2, 2.0),
            Vec3::new(0.2, 0.9, -0.4),
            Vec3::new(1.0, 0.1, 0.3),
            SITE,
            band,
        )
        .unwrap();
        let normal = UnitVec3::new(Vec3::new(0.6, -0.3, 0.74), SITE, band).unwrap();
        let at = Point3::new(1.0, 0.5, -0.2);
        let tilted = Reflection::across_unit(at, normal);
        let square = Reflection::across_unit(at, UnitVec3::exact_y());
        for ((mirror, reach), negated) in [(tilted, 10.0), (square, 0.0)]
            .into_iter()
            .flat_map(|m| [Negated::U, Negated::V, Negated::W].map(|n| (m, n)))
        {
            let l = mirror.to_affine().linear;
            let image = frame.reflected_by(&mirror, negated);
            for (axis, stored, held) in [
                (Negated::U, image.u(), frame.u()),
                (Negated::V, image.v(), frame.v()),
                (Negated::W, image.w(), frame.w()),
            ] {
                let mapped = l * held.get();
                let mapped = if axis == negated { -mapped } else { mapped };
                let off = (stored.get() - mapped).norm() / crate::UNIT_ROUNDOFF;
                assert!(off <= reach, "{negated:?} reversed, {axis:?}: {off} u off");
            }
            assert_eq!(
                format!("{:?}", image.origin),
                format!("{:?}", mirror.to_affine().transform_point(frame.origin)),
                "{negated:?}"
            );
            let turning = image.u().get().cross(image.v().get()).dot(image.w().get());
            assert!(
                (turning - 1.0).abs() < 1e-12,
                "{negated:?}: right-handed, {turning}"
            );
        }
    }

    /// **No read carries a frame into `Dual` or `Sym`**: across witness
    /// kinds a walk reads only to `Interval`, and a target that
    /// carries derivatives or forms declines the enclosure
    /// ([`Real::enclose_rotation`] answers `None` there), so the map is a
    /// kernel defect, loud in a debug build and poison in release.
    #[test]
    #[cfg_attr(
        debug_assertions,
        should_panic(expected = "no read carries a frame into a lane")
    )]
    fn no_read_carries_a_frame_into_a_dual_or_a_form() {
        use crate::dual::Dual;
        let at = |k: usize| core::array::from_fn::<f64, 3, _>(|i| f64::from(u8::from(i == k)));
        let dual = [at(0), at(1), at(2)]
            .map(|c| c.map(|x| Dual::<Interval>::constant(Interval::from_f64(x))));
        assert!(Dual::<Interval>::enclose_rotation(dual).is_none());
        assert!(
            <crate::sym::Sym<Interval> as Real>::enclose_unit(
                at(0).map(<crate::sym::Sym<Interval> as Real>::from_f64)
            )
            .is_none()
        );
        let lifted = RigidMotion::<f64>::identity()
            .fixture_at(|x| Dual::<Interval>::constant(Interval::from_f64(x)));
        assert!(
            lifted.u().get().x.is_poison(),
            "a release build answers poison"
        );
    }

    /// **A reflected `f64` frame names no rotation, and its lift to
    /// `Interval` is poison**: `w` reversed, so the stated columns are
    /// orthonormal (`η` is zero) and left-handed, and the polar
    /// enclosure's determinant reading refuses it rather than taking the
    /// reflection for a rotation. No mint stores a reflection, so the read
    /// of one is a kernel defect: loud in a debug build, poison in
    /// release.
    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "named no rotation"))]
    fn a_reflected_frame_lifted_to_an_enclosure_poisons() {
        let turned = RigidMotion::<f64>::rotation(
            UnitVec3::new(Vec3::new(1.0, 2.0, 3.0), SITE, band()).unwrap(),
            0.83,
        )
        .unwrap();
        let reflected = RigidMotion::as_given(
            Mat3::from_cols(turned.u().get(), turned.v().get(), -turned.w().get()),
            turned.origin(),
        );
        let lifted = reflected.included::<geom_core::Interval>();
        for c in [lifted.u(), lifted.v(), lifted.w()] {
            for x in [c.get().x, c.get().y, c.get().z] {
                assert!(
                    x.lo().is_nan() && x.hi().is_nan(),
                    "a reflection lifts as poison: {x:?}"
                );
            }
        }
        let kept = turned.included::<geom_core::Interval>();
        assert!(!kept.u().get().x.lo().is_nan(), "the rotation itself lifts");
    }

    /// **A rounded rotation lifts to an enclosure of its polar factor at
    /// the floor of an `f64`-ended interval**: no entry wider than
    /// `EPSILON` (two units in the last place of an entry below one), and
    /// the frame not a point, since its entries are a rounding off rigid
    /// and the polar factor is no `f64`. Containment of the true polar
    /// factor is `the_polar_enclosure_contains_the_polar_factor`'s.
    #[test]
    fn a_rounded_rotation_lifts_to_its_polar_enclosure() {
        let turned = RigidMotion::<f64>::rotation(
            UnitVec3::new(Vec3::new(1.0, 2.0, 3.0), SITE, band()).unwrap(),
            0.83,
        )
        .unwrap();
        let polar = turned.included::<geom_core::Interval>();
        let width = |x: Interval| x.hi() - x.lo();
        let entries: Vec<Interval> = [polar.u(), polar.v(), polar.w()]
            .iter()
            .flat_map(|c| [c.get().x, c.get().y, c.get().z])
            .collect();
        for a in &entries {
            assert!(width(*a) <= f64::EPSILON, "at the floor: {a:?}");
        }
        assert!(
            entries.iter().any(|a| width(*a) > 0.0),
            "a rounded rotation's polar factor is no f64: {entries:?}"
        );
    }

    /// **`squared` at `Interval` takes one of two paths by its inputs**
    /// ([`RigidMotion::squared`]'s doc, DESIGN `[scalars]`): directions
    /// stated as certified points are a choice, so the frame is the
    /// `f64` squaring read by its polar enclosure, bit for bit; directions
    /// that are brackets are squared over them at the scalar, bit for bit
    /// the Gram–Schmidt arm.
    #[test]
    fn a_frame_squared_at_an_enclosure_reads_stated_points_as_a_choice() {
        let bits = |m: &RigidMotion<Interval>| {
            [m.u(), m.v(), m.w()]
                .iter()
                .flat_map(|c| [c.get().x, c.get().y, c.get().z])
                .map(|x| (x.lo().to_bits(), x.hi().to_bits()))
                .collect::<Vec<_>>()
        };
        let (w, u) = (Vec3::new(0.3, -0.4, 0.866), Vec3::new(0.8, 0.6, 0.1));
        let lift = |v: Vec3<f64>| v.map(Interval::from_f64);
        let origin = Point3::new(1.0, 2.0, 3.0).map(Interval::from_f64);
        let stated = RigidMotion::squared(origin, lift(w), lift(u));
        let minted = RigidMotion::<f64>::squared(Point3::new(1.0, 2.0, 3.0), w, u)
            .included::<geom_core::Interval>();
        assert_eq!(
            bits(&stated),
            bits(&minted),
            "points: the f64 squaring, read"
        );
        assert!(
            bits(&stated).iter().any(|(lo, hi)| lo != hi),
            "a rounded squaring reads as its polar enclosure, not as points"
        );
        let wide = |v: Vec3<f64>| v.map(|x| Interval::from_bounds(x - 1e-9, x + 1e-9));
        let bracketed = RigidMotion::squared(origin, wide(w), wide(u));
        let schmidt = RigidMotion::squared_about(origin, UnitVec3::squared(wide(w)), wide(u));
        let (got, plain) = (entries(&bracketed), entries(&schmidt));
        assert!(
            got.iter()
                .zip(plain)
                .all(|(g, p)| p.lo() <= g.lo() && g.hi() <= p.hi()),
            "brackets: squared at the scalar, inside the plain Gram–Schmidt"
        );
        assert!(
            got.iter()
                .zip(plain)
                .any(|(g, p)| g.hi() - g.lo() < p.hi() - p.lo()),
            "brackets: the centered form narrows the plain Gram–Schmidt"
        );
    }

    /// A bracket box about `(w, u)`: each entry widened by its own
    /// half-width `10^e`, `e` drawn in `[lo, hi]`.
    fn bracket_box(
        rng: &mut test_utils::fuzz::Rng,
        c: Vec3<f64>,
        lo: f64,
        hi: f64,
    ) -> Vec3<Interval> {
        let mut at = |x: f64| {
            let r = 10f64.powf(rng.range(lo, hi));
            Interval::from_bounds(x - r, x + r)
        };
        Vec3::new(at(c.x), at(c.y), at(c.z))
    }

    /// How a draw's two directions stand: ordinary (unit-ish, well off
    /// parallel), near-parallel (`u` a part `10⁻⁹` to `10⁻²` of its length
    /// off `w`), or far from unit (each scaled by `10⁻³` to `10³`).
    #[derive(Clone, Copy, PartialEq)]
    enum Pair {
        Ordinary,
        NearParallel,
        OffUnit,
    }

    /// Two directions a frame squares from, standing as `pair`.
    fn bracket_pair(rng: &mut test_utils::fuzz::Rng, pair: Pair) -> (Vec3<f64>, Vec3<f64>) {
        loop {
            let mut v = || {
                Vec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                )
            };
            let (w, u) = (v(), v());
            let (nw, nu) = (w.norm(), u.norm());
            if !(nw > 0.3 && nu > 0.3 && (w.dot(u) / (nw * nu)).abs() < 0.9) {
                continue;
            }
            return match pair {
                Pair::Ordinary => (w, u),
                Pair::NearParallel => {
                    let off = u - w * (w.dot(u) / (nw * nw));
                    let part = 10f64.powf(rng.range(-9.0, -2.0));
                    (w, w + off * (part * nw / off.norm()))
                }
                Pair::OffUnit => (
                    w * 10f64.powf(rng.range(-3.0, 3.0)),
                    u * 10f64.powf(rng.range(-3.0, 3.0)),
                ),
            };
        }
    }

    /// The draw `i`'s standing: one in two ordinary, the rest split.
    fn pair_of(i: usize) -> Pair {
        match i % 4 {
            0 | 1 => Pair::Ordinary,
            2 => Pair::NearParallel,
            _ => Pair::OffUnit,
        }
    }

    fn columns(f: &RigidMotion<Interval>) -> [Vec3<Interval>; 3] {
        [f.u().get(), f.v().get(), f.w().get()]
    }

    fn entries(f: &RigidMotion<Interval>) -> [Interval; 9] {
        let [a, b, c] = columns(f);
        [a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z]
    }

    /// **A bracket frame's squaring holds every point of its box**: over
    /// bracket boxes of half-widths `10⁻¹⁶` to `10⁻²` about random
    /// direction pairs (ordinary, near-parallel and far from unit,
    /// [`Pair`]), the frame [`RigidMotion::squared`] answers holds,
    /// entry by entry, the plain squaring of each corner of the box and
    /// of points inside it, each an enclosure of the exact frame that
    /// point squares to, a few ulps wide. That enclosure is the oracle's
    /// resolution, so each is held to within its own width: the exact
    /// frame lies inside it, and the plain evaluation cannot place it
    /// closer. The centered form's soundness is the mean value theorem;
    /// this is its witness. Red where the derivative term is
    /// dropped (the frame read off the midpoint alone). A counterexample
    /// search, so the seed varies (logged; `CAD_FUZZ_SEED` replays it).
    #[test]
    fn a_bracket_frames_squaring_holds_every_point_of_its_box() {
        use test_utils::fuzz;
        let mut rng = fuzz::start("rigid_motion::bracket_squaring::containment");
        let origin = Point3::origin().map(Interval::from_f64);
        for i in 0..fuzz::scaled(1_000) {
            let (w, u) = bracket_pair(&mut rng, pair_of(i));
            let (bw, bu) = (
                bracket_box(&mut rng, w, -16.0, -2.0),
                bracket_box(&mut rng, u, -16.0, -2.0),
            );
            let frame = RigidMotion::squared(origin, bw, bu);
            let got = entries(&frame);
            let pick = |rng: &mut fuzz::Rng, b: Vec3<Interval>, k: usize, corner: bool| {
                let mut at = |x: Interval, bit: usize| {
                    if corner {
                        if (k >> bit) & 1 == 0 { x.lo() } else { x.hi() }
                    } else {
                        rng.range(x.lo(), x.hi())
                    }
                };
                let (x, y, z) = (at(b.x, 0), at(b.y, 1), at(b.z, 2));
                Vec3::new(x, y, z).map(Interval::from_f64)
            };
            for k in 0..72 {
                let corner = k < 64;
                let (pw, pu) = (
                    pick(&mut rng, bw, k, corner),
                    pick(&mut rng, bu, k >> 3, corner),
                );
                let point = RigidMotion::squared_about(origin, UnitVec3::squared(pw), pu);
                for (j, (g, e)) in got.iter().zip(entries(&point)).enumerate() {
                    let slack = e.hi() - e.lo();
                    assert!(
                        g.lo() <= e.lo() + slack && e.hi() - slack <= g.hi(),
                        "draw {i}, sample {k}, entry {j}: [{:e}, {:e}] does not hold [{:e}, {:e}]",
                        g.lo(),
                        g.hi(),
                        e.lo(),
                        e.hi()
                    );
                }
            }
        }
    }

    /// **A bracket frame's squaring is never wider than the plain one,
    /// and narrower where it counts**: over the same boxes, each entry of
    /// [`RigidMotion::squared`] lies inside the plain Gram–Schmidt at
    /// the scalar ([`RigidMotion::squared_about`] of `w` squared), and
    /// over boxes of half-widths `10⁻¹²` to `10⁻⁶`, where a bracket
    /// frame's width is its inputs' and not its rounding's, the median
    /// ratio of the widest entry to the plain one's is at most
    /// [`CENTERED_WIDTH_RATIO`] over the ordinary pairs. Red where the
    /// meet with the plain evaluation is dropped (wider than the plain on
    /// some box) and where the centered form is dropped (ratio 1). With
    /// the derivative term dropped this row's inside-the-plain half can
    /// stay green (the midpoint's frame alone is narrow, inside the plain
    /// one wherever the box is small) and the median reads near zero: that
    /// mutant is the containment row's to catch.
    #[test]
    fn a_bracket_frames_squaring_is_never_wider_than_the_plain_and_narrower_where_it_counts() {
        use test_utils::fuzz;
        const CENTERED_WIDTH_RATIO: f64 = 0.35;
        let mut rng = fuzz::start("rigid_motion::bracket_squaring::width");
        let origin = Point3::origin().map(Interval::from_f64);
        let widest = |a: [Interval; 9]| a.iter().fold(0f64, |m, x| m.max(x.hi() - x.lo()));
        let mut ratios = Vec::new();
        for i in 0..fuzz::scaled(3_000) {
            let pair = pair_of(i / 2);
            let (w, u) = bracket_pair(&mut rng, pair);
            let narrow = i % 2 == 0;
            let (lo, hi) = if narrow { (-12.0, -6.0) } else { (-16.0, -2.0) };
            let (bw, bu) = (
                bracket_box(&mut rng, w, lo, hi),
                bracket_box(&mut rng, u, lo, hi),
            );
            let got = entries(&RigidMotion::squared(origin, bw, bu));
            let plain = entries(&RigidMotion::squared_about(
                origin,
                UnitVec3::squared(bw),
                bu,
            ));
            for (j, (g, p)) in got.iter().zip(plain).enumerate() {
                assert!(
                    p.lo() <= g.lo() && g.hi() <= p.hi(),
                    "draw {i}, entry {j}: [{:e}, {:e}] is not inside the plain [{:e}, {:e}]",
                    g.lo(),
                    g.hi(),
                    p.lo(),
                    p.hi()
                );
            }
            if narrow && pair == Pair::Ordinary {
                ratios.push(widest(got) / widest(plain));
            }
        }
        ratios.sort_by(f64::total_cmp);
        let median = ratios[ratios.len() / 2];
        println!(
            "median width ratio {median:.3}, worst {:.3}, best {:.3}",
            ratios[ratios.len() - 1],
            ratios[0]
        );
        assert!(
            median <= CENTERED_WIDTH_RATIO,
            "median width ratio {median:.3} over {CENTERED_WIDTH_RATIO}"
        );
    }

    /// **A bracket box reaching a zero length answers the plain
    /// squaring**: where the box holds a `w` of zero length, or a `u`
    /// whose part square to `w` reaches zero (`u`'s box `w`'s, or `−w`'s),
    /// the centered form's derivatives are unbounded, so each entry of
    /// that form that is not a finite enclosure falls back to the plain
    /// evaluation's: every entry the plain Gram–Schmidt leaves unbounded
    /// (a degenerate column) is the plain reading bit for bit, and every
    /// other entry lies inside it (a column of nonzero length is still
    /// narrowed). The same holds over 5000 random boxes leaning
    /// degenerate. Red where the fallback is dropped (the meet of an
    /// uncertified entry is NaI, not the plain reading), and where an entry
    /// whose plain reading is unbounded answers anything but it.
    #[test]
    fn a_bracket_box_reaching_a_zero_length_answers_the_plain_squaring() {
        let origin = Point3::origin().map(Interval::from_f64);
        let b = |x: f64| Interval::from_bounds(x - 1e-9, x + 1e-9);
        let dir = Vec3::new(b(0.6), b(0.8), b(0.0));
        let flip = Vec3::new(b(-0.6), b(-0.8), b(0.0));
        let zero = Vec3::new(b(0.0), b(0.0), b(0.0));
        for (what, w, u) in [
            ("u's box w's", dir, dir),
            ("u's box −w's", dir, flip),
            (
                "w's box holds zero",
                zero,
                Vec3::new(b(1.0), b(0.0), b(0.0)),
            ),
        ] {
            let got = entries(&RigidMotion::squared(origin, w, u));
            let plain = entries(&RigidMotion::squared_about(origin, UnitVec3::squared(w), u));
            assert!(
                plain.iter().any(|p| !p.is_certified()),
                "{what}: the box reaches a zero length, so some plain entry is unbounded"
            );
            for (j, (g, p)) in got.iter().zip(plain).enumerate() {
                if p.is_certified() {
                    assert!(
                        p.lo() <= g.lo() && g.hi() <= p.hi(),
                        "{what}, entry {j}: [{:e}, {:e}] is not inside the plain [{:e}, {:e}]",
                        g.lo(),
                        g.hi(),
                        p.lo(),
                        p.hi()
                    );
                } else {
                    assert_eq!(
                        (g.lo().to_bits(), g.hi().to_bits()),
                        (p.lo().to_bits(), p.hi().to_bits()),
                        "{what}, entry {j}: [{:e}, {:e}] is not the plain unbounded [{:e}, {:e}]",
                        g.lo(),
                        g.hi(),
                        p.lo(),
                        p.hi()
                    );
                }
            }
        }
        // And over random boxes leaning degenerate: `u`'s centre `w`'s,
        // `−w`'s, or a part `10⁻¹⁶`·`10³` of the box's half-width off it,
        // and `w`'s own length as small as the box.
        use test_utils::fuzz;
        let mut rng = fuzz::start("rigid_motion::bracket_squaring::degenerate");
        let mut unbounded = 0usize;
        for i in 0..fuzz::scaled(5_000) {
            let r = 10f64.powf(rng.range(-16.0, -1.0));
            let mut v = || {
                Vec3::new(
                    rng.range(-0.5, 0.5),
                    rng.range(-0.5, 0.5),
                    rng.range(-0.5, 0.5),
                )
            };
            let (w, off) = (v(), v());
            let (w, u) = match i % 4 {
                0 => (w, w),
                1 => (w, -w),
                2 => (w, w + off * (r * 10f64.powf(3.0 * rng.range(0.0, 1.0)))),
                _ => (w * r, off),
            };
            let bx = |c: Vec3<f64>| c.map(|x| Interval::from_bounds(x - r, x + r));
            let (w, u) = (bx(w), bx(u));
            let got = entries(&RigidMotion::squared(origin, w, u));
            let plain = entries(&RigidMotion::squared_about(origin, UnitVec3::squared(w), u));
            for (j, (g, p)) in got.iter().zip(plain).enumerate() {
                if !p.is_certified() {
                    unbounded += 1;
                    assert_eq!(
                        (g.lo().to_bits(), g.hi().to_bits()),
                        (p.lo().to_bits(), p.hi().to_bits()),
                        "draw {i}, entry {j}: an entry the plain squaring leaves unbounded is \
                         [{:e}, {:e}], not the plain [{:e}, {:e}]",
                        g.lo(),
                        g.hi(),
                        p.lo(),
                        p.hi()
                    );
                }
            }
        }
        assert!(unbounded > 0, "no draw left a plain entry unbounded");
    }

    /// **A decided mint states the frame door's frame**
    /// ([`RigidMotion::from_axis_and_reference`],
    /// [`RigidMotion::from_aim_and_reference`]): it decides, then builds as
    /// [`RigidMotion::squared`] and [`RigidMotion::squared_about_stated`]
    /// build. At `f64` the two are one frame bit for bit over the decided
    /// corpus. At `Interval`, over the corpus's directions stated as
    /// points, each is the `f64` frame read by its enclosure, entry for
    /// entry as wide as the frame door's, and narrower than the squaring
    /// at the scalar on some entry (so a mint that squares at the
    /// interval is red); over brackets, the squaring at the scalar alike.
    #[test]
    fn a_decided_mint_states_the_frame_doors_frame() {
        let ends = |m: &RigidMotion<Interval>| {
            [m.origin.x, m.origin.y, m.origin.z]
                .into_iter()
                .chain(
                    [m.u(), m.v(), m.w()]
                        .iter()
                        .flat_map(|c| [c.get().x, c.get().y, c.get().z]),
                )
                .map(|x| (x.lo().to_bits(), x.hi().to_bits()))
                .collect::<Vec<_>>()
        };
        let width = |m: &RigidMotion<Interval>| {
            [m.u(), m.v(), m.w()]
                .iter()
                .flat_map(|c| [c.get().x, c.get().y, c.get().z])
                .map(|x| x.hi() - x.lo())
                .collect::<Vec<_>>()
        };
        let lift = |v: Vec3<f64>| v.map(Interval::from_f64);
        let wide = |v: Vec3<f64>| v.map(|x| Interval::from_bounds(x - 1e-9, x + 1e-9));
        let mut narrower = 0_u32;
        for (o, w, u) in decided_corpus() {
            let decided = RigidMotion::from_axis_and_reference(o, w, u, SITE, band()).unwrap();
            assert_eq!(
                bits12(&decided.to_affine()),
                bits12(&RigidMotion::squared(o, w, u).to_affine()),
                "f64, the axis door, at {o:?}"
            );
            let aim = UnitVec3::new(w, SITE, band()).unwrap();
            let decided = RigidMotion::from_aim_and_reference(o, aim, u, SITE, band()).unwrap();
            assert_eq!(
                bits12(&decided.to_affine()),
                bits12(&RigidMotion::squared_about_stated(o, aim, u).to_affine()),
                "f64, the aim door, at {o:?}"
            );

            let oi = o.map(Interval::from_f64);
            let (wi, ui) = (lift(w), lift(u));
            let decided = RigidMotion::from_axis_and_reference(oi, wi, ui, SITE, band()).unwrap();
            let door = RigidMotion::squared(oi, wi, ui);
            assert_eq!(
                ends(&decided),
                ends(&door),
                "stated points, the axis door, at {o:?}"
            );
            let at_scalar = RigidMotion::squared_about(oi, UnitVec3::squared(wi), ui);
            if width(&decided)
                .iter()
                .zip(width(&at_scalar))
                .any(|(d, s)| *d < s)
            {
                narrower += 1;
            }
            let aim_i = UnitVec3::new(wi, SITE, band()).unwrap();
            let decided = RigidMotion::from_aim_and_reference(oi, aim_i, ui, SITE, band()).unwrap();
            assert_eq!(
                ends(&decided),
                ends(&RigidMotion::squared_about_stated(oi, aim_i, ui)),
                "stated points, the aim door, at {o:?}"
            );

            let (wb, ub) = (wide(w), wide(u));
            let decided = RigidMotion::from_axis_and_reference(oi, wb, ub, SITE, band()).unwrap();
            assert_eq!(
                ends(&decided),
                ends(&RigidMotion::squared(oi, wb, ub)),
                "brackets, the axis door, at {o:?}"
            );
        }
        assert!(
            narrower > 0,
            "the stated read narrower than the squaring at the scalar nowhere: the row cannot tell them apart"
        );
    }

    /// **The aim door keeps a point-box aim as its `w`**
    /// ([`RigidMotion::from_aim_and_reference`]): over 2,000 drawn aims,
    /// each squared at `f64` and lifted as a point box (a stored unit
    /// direction read into the lane), and a stated reference, the frame's
    /// `w` is the aim bit for bit, its `u` and `v` the held door's stated
    /// read ([`RigidMotion::squared_about_stated`]), and the frame is
    /// rigid to its rounding at the scalar (every one of
    /// [`RigidMotion::check_rigid`]'s margins within its charge). The
    /// held door's own `w` stands off the aim on some draws, so the row
    /// reaches the case. Red against the aim door returning the held
    /// door's frame whole.
    #[test]
    fn the_aim_door_keeps_a_point_box_aim_as_its_axis() {
        let lift = |v: Vec3<f64>| v.map(Interval::from_f64);
        let ends = |c: UnitVec3<Interval>| {
            let v = c.get();
            [v.x, v.y, v.z].map(|x| (x.lo().to_bits(), x.hi().to_bits()))
        };
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut draw = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            #[allow(clippy::cast_precision_loss, reason = "a draw in [-1, 1)")]
            let x = (seed >> 11) as f64 / (1_u64 << 52) as f64 - 1.0;
            x
        };
        let mut moved = 0_u32;
        for _ in 0..2_000 {
            let w = Vec3::new(draw(), draw(), draw());
            let u = Vec3::new(draw(), draw(), draw());
            if w.norm() < 0.1 || w.normalize().cross(u).norm() < 0.1 {
                continue;
            }
            let o = Point3::new(draw(), draw(), draw()).map(Interval::from_f64);
            let aim = UnitVec3::held(lift(w.normalize()));
            assert_eq!(
                ends(aim),
                lift(w.normalize())
                    .to_array()
                    .map(|x| (x.lo().to_bits(), x.hi().to_bits())),
                "the aim is the point box"
            );
            let decided =
                RigidMotion::from_aim_and_reference(o, aim, lift(u), SITE, band()).unwrap();
            let held = RigidMotion::squared_about_stated(o, aim, lift(u));
            assert_eq!(ends(decided.w()), ends(aim), "w is the aim, at {w:?}");
            assert_eq!(
                (ends(decided.u()), ends(decided.v())),
                (ends(held.u()), ends(held.v())),
                "u and v are the stated read, at {w:?}"
            );
            assert_eq!(
                within_its_rounding(&decided.to_affine()),
                Ok(true),
                "rigid to its rounding, at {w:?}"
            );
            if ends(held.w()) != ends(aim) {
                moved += 1;
            }
        }
        assert!(
            moved > 0,
            "the held door's w is the aim on every draw: the row cannot see the case"
        );
    }

    /// **A frame about a held axis keeps the frame door's stated read**
    /// ([`RigidMotion::squared_about_stated`]): about the exact `ẑ` with a
    /// sketch radial `(0.6, 0.8, 0)` stated as points (the mate reach's
    /// arc), the frame is [`RigidMotion::squared`]'s bit for bit, the
    /// `f64` squaring read by its enclosure, its `u.x` within an ulp of
    /// `0.6` either side; the squaring at the scalar
    /// ([`RigidMotion::squared_about`]) is wider on some entry. At `f64`
    /// the door is `squared_about`, and a bracketed reference takes it at
    /// the scalar too. Red against the door squaring at the scalar
    /// throughout.
    #[test]
    fn a_frame_about_a_held_axis_keeps_the_stated_read() {
        let entries = |m: &RigidMotion<Interval>| {
            [m.u(), m.v(), m.w()]
                .iter()
                .flat_map(|c| [c.get().x, c.get().y, c.get().z])
                .collect::<Vec<_>>()
        };
        let bits = |m: &RigidMotion<Interval>| {
            entries(m)
                .into_iter()
                .map(|x| (x.lo().to_bits(), x.hi().to_bits()))
                .collect::<Vec<_>>()
        };
        let width = |x: Interval| x.hi() - x.lo();
        let lift = |v: Vec3<f64>| v.map(Interval::from_f64);
        let (z, radial) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.6, 0.8, 0.0));
        let origin = Point3::new(2.0, -1.0, 0.0).map(Interval::from_f64);
        let held = RigidMotion::squared_about_stated(origin, UnitVec3::exact_z(), lift(radial));
        let door = RigidMotion::squared(origin, lift(z), lift(radial));
        assert_eq!(
            bits(&held),
            bits(&door),
            "the frame door's read, bit for bit"
        );
        let ux = held.u().get().x;
        assert!(
            ux.lo() >= 0.6 - f64::EPSILON && ux.hi() <= 0.6 + f64::EPSILON,
            "u.x at the f64 squaring's enclosure: {ux:?}"
        );
        let at_scalar = RigidMotion::squared_about(origin, UnitVec3::exact_z(), lift(radial));
        assert!(
            entries(&at_scalar)
                .into_iter()
                .zip(entries(&held))
                .any(|(a, b)| width(a) > width(b)),
            "squared at the scalar, the frame is wider: {at_scalar:?}"
        );
        let f = RigidMotion::squared_about_stated(Point3::origin(), UnitVec3::exact_z(), radial);
        let g = RigidMotion::squared_about(Point3::origin(), UnitVec3::exact_z(), radial);
        assert!(
            cols(f).iter().zip(cols(g)).all(|(a, b)| a.same_bits(b)),
            "at f64 the door is squared_about"
        );
        let wide = radial.map(|x| Interval::from_bounds(x - 1e-9, x + 1e-9));
        assert_eq!(
            bits(&RigidMotion::squared_about_stated(
                origin,
                UnitVec3::exact_z(),
                wide
            )),
            bits(&RigidMotion::squared_about(
                origin,
                UnitVec3::exact_z(),
                wide
            )),
            "a bracketed reference is squared at the scalar"
        );
    }

    /// The witness tolerance's linear band, shared by this module's
    /// rows and `motion_rows`.
    pub(super) fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A map's twelve components' bits, in [`Affine3::components`]'s
    /// order.
    pub(super) fn bits12(a: &Affine3<f64>) -> [u64; 12] {
        a.components().map(f64::to_bits)
    }

    fn cols(f: RigidMotion<f64>) -> [Vec3<f64>; 3] {
        [f.u().get(), f.v().get(), f.w().get()]
    }

    /// The frames every mint can reach, as the raw material each was
    /// minted from: an origin, a first axis and a second.
    fn decided_corpus() -> Vec<(Point3<f64>, Vec3<f64>, Vec3<f64>)> {
        let mut v = vec![
            (Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
            (Point3::new(-0.0, 3.5, -2.0), Vec3::unit_z(), Vec3::unit_x()),
            (
                Point3::new(1e6, -1e-6, 0.0),
                Vec3::new(1.0, 1.0, 0.0),
                Vec3::new(-1.0, 1.0, 2.0),
            ),
            (
                Point3::new(0.25, 0.5, -0.75),
                Vec3::new(3.0, -4.0, 12.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
        ];
        for k in 0..32 {
            let t = f64::from(k) * 0.19;
            v.push((
                Point3::new(t, -t, t * t),
                Vec3::new(t.cos(), t.sin(), 0.3 * t),
                Vec3::new(-t.sin(), t.cos(), 1.0),
            ));
        }
        v
    }

    /// **The placement is the three columns and the origin, bit for
    /// bit** — the same arithmetic, in the same order, that a caller
    /// spelling the frame out by hand gets, for BOTH families of mint.
    ///
    /// For the Gram–Schmidt mint the hand spelling is `from_cols(u, v,
    /// u × v normalized)`. For the aim mints it is
    /// `from_cols(x, aim × x normalized, aim)` — the arithmetic the retired
    /// aiming frame constructor spelled, its `v` normalized — where `w` is the aim
    /// and `u × v` is a rounding away from it, which is the
    /// reason this row carries both corpora rather than recomputing
    /// `u × v` for all of them.
    #[test]
    fn to_affine_is_the_hand_spelling_bit_for_bit() {
        for (o, u_raw, v_raw) in decided_corpus() {
            let f = RigidMotion::gram_schmidt(o, u_raw, v_raw, SITE, band()).unwrap();
            let (u, v) = (f.u().get(), f.v().get());
            let w = u.cross(v).normalize();
            let hand = Affine3::from_parts(Mat3::from_cols(u, v, w), o - Point3::origin());
            assert_eq!(
                bits12(&f.to_affine()),
                bits12(&hand),
                "gram_schmidt at {o:?}"
            );
        }
        for (o, axis_raw, ref_raw) in decided_corpus() {
            let f =
                RigidMotion::from_axis_and_reference(o, axis_raw, ref_raw, SITE, band()).unwrap();
            // The seam's arithmetic is `mint_rows`' to hold; here the
            // placement is the stored seam, the aim and their cross,
            // normalized (the squaring stores `v` so).
            let (aim, x) = (axis_raw.normalize(), f.u().get());
            let v = UnitVec3::squared(aim.cross(x)).get();
            let hand = Affine3::from_parts(Mat3::from_cols(x, v, aim), o - Point3::origin());
            assert_eq!(bits12(&f.to_affine()), bits12(&hand), "from_axis at {o:?}");
        }
    }

    /// **An aim-minted frame's `w` is the aim, not `u × v`** — the
    /// distinction the module docs and [`RigidMotion::to_affine`] state,
    /// asserted where it is visible: over the corpus the two differ in
    /// at least one component's bits for at least one frame, so a doc
    /// that promised `w = u × v` for every mint would be false.
    #[test]
    fn the_aim_mints_store_the_aim_rather_than_the_cross_product() {
        let mut differed = 0_u32;
        for (o, axis_raw, ref_raw) in decided_corpus() {
            let f =
                RigidMotion::from_axis_and_reference(o, axis_raw, ref_raw, SITE, band()).unwrap();
            let bits = |v: Vec3<f64>| [v.x, v.y, v.z].map(f64::to_bits);
            assert_eq!(
                bits(f.w().get()),
                bits(axis_raw.normalize()),
                "the stored w is the decided axis verbatim, at {o:?}"
            );
            if bits(f.w().get()) != bits(f.u().get().cross(f.v().get())) {
                differed += 1;
            }
        }
        assert!(
            differed > 0,
            "no aim-minted frame in the corpus separated w from u × v, so this row cannot witness the distinction its subject is about"
        );
    }

    /// **Gram–Schmidt on an exactly orthonormal pair changes no bit.**
    /// That is what lets a caller which used to hand two exact axes to
    /// a frame constructor route through the mint instead: the
    /// normalize divides by exactly `1.0`, and the part square to `u`
    /// of an exact axis square to it is that axis, its products of `0`
    /// and `±1` exact.
    #[test]
    fn gram_schmidt_keeps_an_exact_pair_bit_for_bit() {
        // Written as literals with `+0.0` in the zero slots, which is
        // how a call site spells a signed axis. A `−0.0` slot in the
        // YIELDED axis is the one thing the part does not carry: it
        // writes a zero `+0`.
        let axes = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
        ];
        for u_raw in axes {
            for v_raw in axes {
                if u_raw.cross(v_raw).norm() == 0.0 {
                    continue;
                }
                let o = Point3::new(1.5, -0.0, 7.25);
                let f = RigidMotion::gram_schmidt(o, u_raw, v_raw, SITE, band()).unwrap();
                let got = cols(f).map(|c| [c.x, c.y, c.z].map(f64::to_bits));
                let want =
                    [u_raw, v_raw, u_raw.cross(v_raw)].map(|c| [c.x, c.y, c.z].map(f64::to_bits));
                assert_eq!(got, want, "at {u_raw:?} {v_raw:?}");
            }
        }
    }

    /// **A quarter turn about `x̂` IS the frame Gram–Schmidt decides
    /// from `(x̂, ẑ)`** — bit for bit at `f64`, signed zeros included,
    /// and as the same exact points at `Interval` — so a caller that
    /// means that plane writes the turn and pays no decision. The turn
    /// is [`RigidMotion::rotation_by`]'s linear part with the origin
    /// stored verbatim.
    #[test]
    fn a_quarter_turn_about_x_is_the_decided_x_z_frame() {
        let o = Point3::new(-0.0, 2.5, -7.0);
        let placed = RigidMotion::turned(o, UnitVec3::exact_x(), Turns::quarters(1));
        let by =
            RigidMotion::rotation_by(UnitVec3::exact_x(), Angle::from_turns(Turns::quarters(1)))
                .unwrap();
        assert_eq!(
            bits12(&placed.to_affine())[..9],
            bits12(&by.to_affine())[..9],
            "the linear part is rotation_by's"
        );
        assert_eq!(
            [placed.origin().x, placed.origin().y, placed.origin().z].map(f64::to_bits),
            [o.x, o.y, o.z].map(f64::to_bits),
            "the origin is stored verbatim"
        );
        let turned = RigidMotion::turned(Point3::origin(), UnitVec3::exact_x(), Turns::quarters(1));
        let decided = RigidMotion::gram_schmidt(
            Point3::origin(),
            Vec3::unit_x(),
            Vec3::unit_z(),
            SITE,
            band(),
        )
        .unwrap();
        assert_eq!(
            bits12(&turned.to_affine()),
            bits12(&decided.to_affine()),
            "f64"
        );
        let turned = RigidMotion::<Interval>::turned(
            Point3::origin(),
            UnitVec3::exact_x(),
            Turns::quarters(1),
        );
        let decided = RigidMotion::gram_schmidt(
            Point3::origin(),
            Vec3::unit_x().map(Interval::from_f64),
            Vec3::unit_z().map(Interval::from_f64),
            SITE,
            band(),
        )
        .unwrap();
        let ends =
            |a: Affine3<Interval>| a.components().map(|x| (x.lo().to_bits(), x.hi().to_bits()));
        assert_eq!(
            ends(turned.to_affine()),
            ends(decided.to_affine()),
            "Interval"
        );
    }

    /// **Every frame whose axes are signed basis vectors is a product of
    /// quarter turns about the exact axes**, with entries `0` and `±1`
    /// exactly and the axes Gram–Schmidt would decide from its own
    /// `(u, v)`: the 64 products `R_z^a ∘ R_y^b ∘ R_x^c` reach all 24.
    #[test]
    fn every_signed_basis_frame_is_a_product_of_quarter_turns() {
        let vals = |f: RigidMotion<f64>| cols(f).map(|v| [v.x, v.y, v.z]);
        let mut reached: Vec<[[f64; 3]; 3]> = Vec::new();
        for a in 0..4 {
            for b in 0..4 {
                for c in 0..4 {
                    let turn =
                        |axis, n| RigidMotion::turned(Point3::origin(), axis, Turns::quarters(n));
                    let f = turn(UnitVec3::exact_z(), a)
                        .compose(
                            turn(UnitVec3::exact_y(), b)
                                .compose(turn(UnitVec3::exact_x(), c))
                                .unwrap(),
                        )
                        .unwrap();
                    let axes = vals(f);
                    for x in axes.iter().flatten() {
                        assert!(
                            *x == 0.0 || x.abs() == 1.0,
                            "an entry {x} of R_z^{a} R_y^{b} R_x^{c} is not exact"
                        );
                    }
                    let decided = RigidMotion::gram_schmidt(
                        Point3::origin(),
                        f.u().get(),
                        f.v().get(),
                        SITE,
                        band(),
                    )
                    .unwrap();
                    assert_eq!(vals(decided), axes, "R_z^{a} R_y^{b} R_x^{c}");
                    if !reached.contains(&axes) {
                        reached.push(axes);
                    }
                }
            }
        }
        assert_eq!(reached.len(), 24, "the signed basis frames reached");
    }

    /// The three world frames ARE the exact basis vectors, in the
    /// cyclic order their names say, with the origin stored bitwise.
    #[test]
    fn the_world_frames_are_the_exact_basis_triples() {
        let o = Point3::new(-0.0, 2.0, f64::MIN_POSITIVE);
        let bits = |v: [Vec3<f64>; 3]| v.map(|c| [c.x, c.y, c.z].map(f64::to_bits));
        assert_eq!(
            bits(cols(RigidMotion::axes_xy(o))),
            bits([Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()])
        );
        assert_eq!(
            bits(cols(RigidMotion::axes_yz(o))),
            bits([Vec3::unit_y(), Vec3::unit_z(), Vec3::unit_x()])
        );
        assert_eq!(
            bits(cols(RigidMotion::axes_zx(o))),
            bits([Vec3::unit_z(), Vec3::unit_x(), Vec3::unit_y()])
        );
        assert_eq!(
            bits12(&RigidMotion::axes_xy(o).to_affine())[9..],
            [o.x, o.y, o.z].map(f64::to_bits)
        );
    }

    /// **A pair that spans no plane refuses as the SECOND axis's
    /// residual** — the perpendicular component is zero, which is a
    /// length, so the refusal is the direction door's `Degenerate`
    /// under [`OrthoAxis::V`] rather than a perpendicularity verdict of
    /// its own. A first axis with no direction refuses under
    /// [`OrthoAxis::U`].
    #[test]
    fn a_parallel_pair_refuses_as_the_second_axis_residual() {
        let o = Point3::origin();
        for v_raw in [Vec3::new(2.0, 0.0, 0.0), Vec3::new(-0.5, 0.0, 0.0)] {
            assert_eq!(
                RigidMotion::gram_schmidt(o, Vec3::unit_x(), v_raw, SITE, band()).unwrap_err(),
                OrthonormalizeError {
                    axis: OrthoAxis::V,
                    error: UnitVec3Error::Degenerate,
                },
                "at {v_raw:?}"
            );
        }
        assert_eq!(
            RigidMotion::gram_schmidt(o, Vec3::new(0.0, 0.0, 0.0), Vec3::unit_y(), SITE, band())
                .unwrap_err(),
            OrthonormalizeError {
                axis: OrthoAxis::U,
                error: UnitVec3Error::Degenerate,
            }
        );
    }

    /// The aim mint's columns are `(normalize(perp), aim × that, aim)`
    /// — the recipe the aiming frame constructors hand it — and a
    /// reference whose offset lies on the aim line refuses at that
    /// offset's own length, under the SECOND authored axis, because
    /// the aim was decided before it arrived.
    #[test]
    fn from_aim_orders_its_columns_and_refuses_an_offset_on_the_line() {
        let aim = UnitVec3::new(Vec3::new(0.0, 0.0, 2.0), SITE, band()).unwrap();
        let perp = Vec3::new(3.0, 0.0, 0.0);
        let f = RigidMotion::from_aim(Point3::new(1.0, 2.0, 3.0), aim, perp, SITE, band()).unwrap();
        let x = perp.normalize();
        assert_eq!(
            cols(f).map(|c| [c.x, c.y, c.z].map(f64::to_bits)),
            [x, aim.get().cross(x), aim.get()].map(|c| [c.x, c.y, c.z].map(f64::to_bits))
        );
        assert_eq!(
            RigidMotion::from_aim(
                Point3::origin(),
                aim,
                Vec3::new(0.0, 0.0, 0.0),
                SITE,
                band()
            )
            .unwrap_err(),
            OrthonormalizeError {
                axis: OrthoAxis::V,
                error: UnitVec3Error::Degenerate,
            }
        );
    }

    /// **The raw-axis door decides the axis and then the reference's
    /// residual**, and names which of the two refused: a reference
    /// lying ALONG a perfectly good axis is the second authored axis's
    /// refusal, an axis with no direction the first's. That is the
    /// distinction a caller's message needs — "this vector has zero
    /// length" is false of a reference five units long that happens to
    /// lie on the axis.
    #[test]
    fn from_axis_and_reference_names_which_of_the_two_refused() {
        let o = Point3::new(-1.0, 0.5, 2.0);
        let axis = Vec3::new(0.0, 0.0, 4.0);
        let long_on_axis = Vec3::new(0.0, 0.0, 5.0);
        assert_eq!(
            RigidMotion::from_axis_and_reference(o, axis, long_on_axis, SITE, band()).unwrap_err(),
            OrthonormalizeError {
                axis: OrthoAxis::V,
                error: UnitVec3Error::Degenerate,
            }
        );
        assert_eq!(
            RigidMotion::from_axis_and_reference(
                o,
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::unit_x(),
                SITE,
                band()
            )
            .unwrap_err(),
            OrthonormalizeError {
                axis: OrthoAxis::U,
                error: UnitVec3Error::Degenerate,
            }
        );
        // The axis is kept as `w` and the reference yields, which is
        // the role swap the Gram-Schmidt door does not do.
        let f =
            RigidMotion::from_axis_and_reference(o, axis, Vec3::new(2.0, 0.0, 7.0), SITE, band())
                .unwrap();
        let bits = |v: Vec3<f64>| [v.x, v.y, v.z].map(f64::to_bits);
        assert_eq!(bits(f.w().get()), bits(Vec3::unit_z()));
        assert_eq!(bits(f.u().get()), bits(Vec3::unit_x()));
        assert_eq!(bits(f.v().get()), bits(Vec3::unit_y()));
    }
}

/// The motion's own rows: the mints by construction, the decided
/// door, and the action, at `f64` and at `Interval`.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod motion_rows {
    use super::tests::{SITE, band, bits12};
    use super::*;
    use crate::interval::Interval;
    use crate::test_support::RawEnds as _;

    fn unit(v: Vec3<f64>) -> UnitVec3<f64> {
        UnitVec3::new(v, SITE, band()).unwrap()
    }

    /// **A composition is `Affine3`'s product to rounding, and to the bit
    /// where a factor only permutes the axes and signs them**: over
    /// rotations, translations with a `−0.0` component and the
    /// half-turns, the origin is the product's bit for bit and each axis
    /// within ten units of roundoff of it.
    #[test]
    fn compose_is_the_affine_product_to_rounding() {
        let axis = unit(Vec3::new(0.3, -0.7, 0.2));
        let turns = [
            RigidMotion::rotation(axis, 1.234).unwrap(),
            RigidMotion::rotation_about_axis(Point3::new(1.0, -2.0, 0.5), -axis, 0.4).unwrap(),
            RigidMotion::rotation_then_translation(axis, -2.0, Vec3::new(3.0, 0.0, -0.0)).unwrap(),
        ];
        let exact = [
            RigidMotion::translation(Vec3::new(-0.0, 2.5, -1e-3)).unwrap(),
            RigidMotion::half_turn_x(),
            RigidMotion::half_turn_y(),
            RigidMotion::half_turn_z(),
        ];
        let motions = || {
            let turns = turns.iter().map(|m| (*m, false));
            turns.chain(exact.iter().map(|m| (*m, true)))
        };
        for (a, a_exact) in motions() {
            for (b, b_exact) in motions() {
                let typed = a.compose(b).unwrap().to_affine();
                let untyped = a.to_affine() * b.to_affine();
                if a_exact || b_exact {
                    assert_eq!(bits12(&typed), bits12(&untyped), "{a:?} ∘ {b:?}");
                    continue;
                }
                for (x, y) in typed.components().iter().zip(untyped.components()) {
                    assert!(
                        (x - y).abs() <= 10.0 * crate::UNIT_ROUNDOFF * y.abs().max(1.0),
                        "{a:?} ∘ {b:?}: {x} for {y}"
                    );
                }
                assert_eq!(
                    bits12(&typed)[9..],
                    bits12(&untyped)[9..],
                    "the origin of {a:?} ∘ {b:?}"
                );
            }
        }
    }

    /// **A deep composition of a motion a little off rigid stays
    /// within the door's rounding**: a rotation whose columns are scaled
    /// by `1 + 4ε` (each `8ε` off unit, which
    /// [`RigidMotion::check_rigid`] admits), composed onto itself ten
    /// thousand times. Each product is taken to its nearest rotation, so
    /// every one of `check_rigid`'s seven margins stays within its charge.
    /// Red with the products stored as computed.
    #[test]
    fn a_deep_composition_of_a_motion_off_rigid_stays_within_its_rounding() {
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, -0.7, 0.64), 0.83);
        let off = 1.0 + 4.0 * f64::EPSILON;
        let scaled =
            Affine3::from_parts(turn.linear.map(|x| x * off), Vec3::new(0.01, -0.02, 0.03));
        let motion =
            RigidMotion::check_rigid(&scaled).expect("the door admits a column 8ε off unit");
        let worst_of = |m: &RigidMotion<f64>| {
            charged_margins(&m.to_affine())
                .iter()
                .map(|(_, r)| r.value.abs() / r.error)
                .fold(0.0_f64, f64::max)
        };
        let mut chain = motion;
        let mut worst = 0.0_f64;
        for depth in 1..=10_000 {
            chain = motion.compose(chain).expect("the chain stays finite");
            worst = worst.max(worst_of(&chain));
            if depth == 1000 || depth == 10_000 {
                assert!(
                    RigidMotion::check_rigid(&chain.to_affine()).is_ok(),
                    "at depth {depth} the product is within the door: {chain:?}"
                );
            }
        }
        assert!(worst <= 1.0, "every product within its charge: {worst}");
    }

    /// **The rotation mints are `Affine3`'s constructions over the
    /// witness as given**: on an axis the format holds exactly unit,
    /// where normalizing changes no bit, the typed and untyped
    /// spellings agree bit for bit.
    #[test]
    fn the_rotation_mints_are_the_affine_constructions_on_an_exact_axis() {
        let z = unit(Vec3::unit_z());
        for angle in [0.0, 0.3, -1.7, core::f64::consts::PI, 5.0] {
            let p = Point3::new(1.5, -0.25, 3.0);
            assert_eq!(
                bits12(
                    &RigidMotion::rotation_about_axis(p, z, angle)
                        .unwrap()
                        .to_affine()
                ),
                bits12(&Affine3::rotation_about_axis(p, Vec3::unit_z(), angle)),
                "about an axis through {p:?} at {angle}"
            );
            assert_eq!(
                bits12(&RigidMotion::rotation(z, angle).unwrap().to_affine()),
                bits12(&Affine3::from_parts(
                    Mat3::rotation_about(Vec3::unit_z(), angle),
                    Vec3::zero()
                )),
                "about z at {angle}"
            );
        }
    }

    /// **The inverse is the transpose, and it is exact on the
    /// half-turns**: `m ∘ m⁻¹` is the identity bit for bit there, at
    /// `f64` — and at `Interval` a widened rotation's `m ∘ m⁻¹`
    /// encloses the identity, entry by entry.
    #[test]
    fn the_transpose_inverse_is_exact_on_the_half_turns_and_encloses_at_interval() {
        let identity = bits12(&Affine3::identity());
        for m in [
            RigidMotion::half_turn_x(),
            RigidMotion::half_turn_y(),
            RigidMotion::half_turn_z(),
        ] {
            let back = m.compose(m.inverse().unwrap()).unwrap().to_affine();
            assert_eq!(bits12(&back), identity, "{m:?} ∘ {m:?}⁻¹");
        }
        let axis = UnitVec3::new(
            Vec3::new(0.3, -0.7, 0.2).map(Interval::from_f64),
            crate::test_support::StandIn::Reading,
            band(),
        )
        .unwrap();
        let angle = Interval::from_bounds(0.4, 0.43);
        let m = RigidMotion::rotation_about_axis(
            Point3::new(1.0, 2.0, -3.0).map(Interval::from_f64),
            axis,
            angle,
        )
        .unwrap();
        let inverse = m.inverse().unwrap();
        // The transpose is field shuffling: the inverse's linear part is
        // the operand's, transposed, bound for bound — no wider.
        let ends = |x: Interval| (x.lo().to_bits(), x.hi().to_bits());
        let (got, want) = (inverse.linear(), m.linear().transpose());
        for (k, (g, w)) in got.cols().iter().zip(want.cols()).enumerate() {
            assert_eq!(
                [g.x, g.y, g.z].map(ends),
                [w.x, w.y, w.z].map(ends),
                "column {k} of the inverse is the operand's row, bound for bound"
            );
        }
        let width = |x: Interval| x.hi() - x.lo();
        let widest = m
            .linear()
            .cols()
            .iter()
            .flat_map(|c| [c.x, c.y, c.z])
            .map(width)
            .fold(0.0_f64, f64::max);
        let back = m.compose(inverse).unwrap().to_affine();
        for (k, got) in back
            .linear
            .cols()
            .iter()
            .flat_map(|c| [c.x, c.y, c.z])
            .enumerate()
        {
            assert!(
                width(got) <= 8.0 * widest,
                "entry {k} of m ∘ m⁻¹ is {} wide, past eight times m's widest entry {widest}",
                width(got)
            );
        }
        for (k, (got, want)) in back
            .components()
            .into_iter()
            .zip(Affine3::<f64>::identity().components())
            .enumerate()
        {
            assert!(
                got.lo() <= want && want <= got.hi(),
                "component {k} of m ∘ m⁻¹ must enclose the identity's {want}: {got:?}"
            );
        }
    }

    /// **The `f64` door refuses a raw shear or scale**, naming the
    /// check, and it RETURNS AN UNDECIDED MARGIN AS UNDECIDED: an
    /// interval column norm straddling the band is not a decided
    /// defect. A rigid map passes as given: its twelve numbers bit for
    /// bit.
    #[test]
    fn the_decided_door_refuses_shear_and_scale_and_keeps_undecided_apart() {
        let shear = Affine3::from_parts(
            Mat3::from_cols(Vec3::unit_x(), Vec3::new(0.1, 1.0, 0.0), Vec3::unit_z()),
            Vec3::zero(),
        );
        assert!(matches!(
            RigidMotion::admitted_for_a_suite(&shear, band()),
            Err(RigidMotionError::NotRigid {
                check: RigidCheck::Col1Unit
            })
        ));
        let skew = Affine3::from_parts(
            Mat3::from_cols(Vec3::unit_x(), Vec3::new(0.6, 0.8, 0.0), Vec3::unit_z()),
            Vec3::zero(),
        );
        assert!(matches!(
            RigidMotion::admitted_for_a_suite(&skew, band()),
            Err(RigidMotionError::NotRigid {
                check: RigidCheck::Col01Orth
            })
        ));
        let scale = Affine3::from_parts(
            Mat3::from_cols(Vec3::new(2.0, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_z()),
            Vec3::zero(),
        );
        assert!(matches!(
            RigidMotion::admitted_for_a_suite(&scale, band()),
            Err(RigidMotionError::NotRigid {
                check: RigidCheck::Col0Unit
            })
        ));
        let (zero, escalate) = (band().zero(), band().escalate());
        let straddle = Affine3::from_parts(
            Mat3::from_cols(
                Vec3::new(
                    Interval::from_bounds(1.0 - escalate, 1.0 + escalate),
                    Interval::from_f64(0.0),
                    Interval::from_f64(0.0),
                ),
                Vec3::unit_y().map(Interval::from_f64),
                Vec3::unit_z().map(Interval::from_f64),
            ),
            Vec3::zero().map(Interval::from_f64),
        );
        assert!(
            matches!(
                RigidMotion::admitted_for_a_suite(&straddle, band()),
                Err(RigidMotionError::Undecided {
                    check: RigidCheck::Col0Unit,
                    ..
                })
            ),
            "a column norm straddling ({zero}, {escalate}) is undecided, not decided off unit"
        );
        let turn = Affine3::rotation_about_axis(
            Point3::new(-0.0, 1.0, 2.0),
            Vec3::new(1.0, 1.0, 0.0),
            0.9,
        );
        let admitted =
            RigidMotion::admitted_for_a_suite(&turn, band()).expect("a rotation is rigid");
        assert_eq!(
            bits12(&admitted.to_affine()),
            bits12(&turn),
            "a rigid map is admitted as given"
        );
    }

    /// **An honest rotation is within its own rounding at every row**:
    /// 2000 `f64` rotations about random axes, by random angles, about
    /// random anchors in the box, read at `f64` and entered at
    /// `Interval` as points, are admitted at ε = 1e-12 and at the least ε
    /// the default `K` admits: none undecided, none not rigid. The band
    /// would charge such a map its own rounding (the levered margin of a
    /// 12u defect is past the zero at 1e-12): it is never asked. (A smaller
    /// `K`'s least ε is too wide for that charge to show.)
    #[test]
    fn an_honest_rotation_is_within_its_rounding_at_every_row() {
        use crate::tolerance::EPS_MIN;
        let rows = [
            ("1e-12", Band::new(1e-12, 1e-11).unwrap()),
            ("EPS_MIN", Band::new(EPS_MIN, 10.0 * EPS_MIN).unwrap()),
        ];
        let mut seed = 0x5eed_u64;
        let mut next = || {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            #[allow(clippy::cast_precision_loss)]
            let x = (seed >> 11) as f64 / (1u64 << 53) as f64;
            2.0 * x - 1.0
        };
        let mut turns = Vec::new();
        for _ in 0..2000 {
            let at = Point3::new(1e3 * next(), 1e3 * next(), 1e3 * next());
            let axis = Vec3::new(next(), next(), next());
            turns.push(Affine3::rotation_about_axis(
                at,
                axis,
                core::f64::consts::PI * next(),
            ));
        }
        let refused_at_f64 = turns
            .iter()
            .filter(|t| RigidMotion::check_rigid(t).is_err())
            .count();
        assert_eq!(refused_at_f64, 0, "the f64 door refuses an honest rotation");
        for (row, band) in rows {
            let refused = turns
                .iter()
                .filter(|t| {
                    RigidMotion::admitted_for_a_suite(t, band).is_err()
                        || RigidMotion::admitted_for_a_suite(&t.map(Interval::from_f64), band)
                            .is_err()
                })
                .count();
            assert_eq!(refused, 0, "{row}: an honest rotation refuses");
        }
    }

    /// **The suites' door admits a map within its rounding as given, at
    /// its own scalar**: a turn's twelve entries at `f64`, entered as point
    /// intervals and as `Sym` literals, come back bit for bit, still
    /// points, still literals; a boxed shift under it is the box it came
    /// in as. Nothing is re-minted and nothing crosses a scalar, so a
    /// mapped point cancels against its mapped carrier as the literals
    /// it was written as.
    #[test]
    fn a_map_within_rounding_is_admitted_as_given_at_its_own_scalar() {
        use crate::sym::Sym;
        let turn = Affine3::rotation_about_axis(
            Point3::new(0.25, -1.0, 2.0),
            Vec3::new(1.0, 2.0, -0.5),
            0.9,
        );
        let want = bits12(&turn);
        let at_f64 = RigidMotion::admitted_for_a_suite(&turn, band()).expect("a rotation is rigid");
        assert_eq!(bits12(&at_f64.to_affine()), want, "f64");
        let at_interval = RigidMotion::admitted_for_a_suite(&turn.map(Interval::from_f64), band())
            .expect("a point map is rigid at Interval")
            .point_value()
            .expect("and stays a point");
        assert_eq!(bits12(&at_interval.to_affine()), want, "Interval");
        let at_sym =
            RigidMotion::admitted_for_a_suite(&turn.map(Sym::<Interval>::from_f64), band())
                .expect("a point map is rigid at Sym");
        for axis in [at_sym.u(), at_sym.v(), at_sym.w()] {
            let a = axis.get();
            for c in [a.x, a.y, a.z] {
                assert!(c.plain_constant().is_some(), "an axis at Sym is a literal");
            }
        }
        let shift = Vec3::new(
            Interval::from_bounds(0.95, 1.05),
            Interval::from_f64(1.0),
            Interval::from_bounds(-0.05, 0.05),
        );
        let boxed = Affine3::from_parts(turn.linear.map(Interval::from_f64), shift);
        let got =
            RigidMotion::admitted_for_a_suite(&boxed, band()).expect("a boxed shift is rigid");
        for (g, s) in [
            (got.origin.x, shift.x),
            (got.origin.y, shift.y),
            (got.origin.z, shift.z),
        ] {
            assert_eq!(
                (g.lo().to_bits(), g.hi().to_bits()),
                (s.lo().to_bits(), s.hi().to_bits()),
                "the shift is the box it came in as"
            );
        }
    }

    /// **A non-finite linear entry is the caller's input, refused by
    /// name before any margin is decided**, in every column and at an
    /// enclosure, so its refusal never reads as a poisoned margin.
    #[test]
    fn a_non_finite_linear_entry_is_refused_as_the_input() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for column in 0..3 {
                let mut cols = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()];
                cols[column].y = bad;
                let map =
                    Affine3::from_parts(Mat3::from_cols(cols[0], cols[1], cols[2]), Vec3::zero());
                assert_eq!(
                    RigidMotion::admitted_for_a_suite(&map, band()).map(|_| ()),
                    Err(RigidMotionError::NonFinite(MotionPart::Linear)),
                    "{bad} in column {column}"
                );
            }
        }
        let unbounded = Affine3::from_parts(
            Mat3::from_cols(
                Vec3::new(
                    Interval::from_bounds(1.0, f64::INFINITY),
                    Interval::from_f64(0.0),
                    Interval::from_f64(0.0),
                ),
                Vec3::unit_y().map(Interval::from_f64),
                Vec3::unit_z().map(Interval::from_f64),
            ),
            Vec3::zero().map(Interval::from_f64),
        );
        assert_eq!(
            RigidMotion::admitted_for_a_suite(&unbounded, band()).map(|_| ()),
            Err(RigidMotionError::NonFinite(MotionPart::Linear)),
            "an enclosure with an unbounded endpoint"
        );
    }

    /// **An undecided rigidity check ends in the map's lever alone**, a
    /// residual being no size the user chose, and a poisoned margin adds
    /// the unreadable-margin note after it. The poisoned margin is
    /// injected through the funnel: past the door's finiteness probe
    /// none is reachable at f64.
    #[test]
    fn an_undecided_check_ends_in_the_lever_and_notes_a_poisoned_margin() {
        let check = RigidCheck::Col0Unit;
        let render_as = |margin: f64| {
            let source =
                crate::k_stats::decide(check, crate::predicate::Margin::of(margin), band())
                    .unwrap_err()
                    .erased();
            RigidMotionError::Undecided { check, source }.to_string()
        };
        let in_band = render_as(0.5 * (band().zero() + band().escalate()));
        assert!(
            in_band.ends_with(&format!(". Recourse: {RIGID_RECOURSE}")),
            "in band: the lever alone: {in_band}"
        );
        let poisoned = render_as(f64::NAN);
        assert!(
            poisoned.ends_with(&format!(
                ". Recourse: {RIGID_RECOURSE}; {}",
                crate::predicate::UNREADABLE_MARGIN_NOTE
            )),
            "poisoned: the lever, then the note: {poisoned}"
        );
    }

    /// **A rotation by a widened angle is a witness, where the decided
    /// door cannot read one off its entries**: `cos` and `sin` of the
    /// angle box are independent brackets, so `c0·c1` encloses about
    /// `±2·sin h` and the door refuses it, undecided; the mint carries
    /// the rotation and decides only that the angle is a number.
    #[test]
    fn a_widened_angle_mints_where_its_entries_cannot_be_decided() {
        let z = UnitVec3::new(
            Vec3::unit_z().map(Interval::from_f64),
            crate::test_support::StandIn::Reading,
            band(),
        )
        .unwrap();
        let angle = Interval::from_bounds(-0.03, 0.03);
        let m = RigidMotion::rotation(z, angle).expect("a finite angle mints");
        assert!(matches!(
            RigidMotion::admitted_for_a_suite(&m.to_affine(), band()),
            Err(RigidMotionError::Undecided { .. })
        ));
    }

    /// **Every mint by construction decides finiteness, and names what
    /// was not finite.**
    #[test]
    fn the_mints_refuse_what_is_not_finite_by_name() {
        let z = unit(Vec3::unit_z());
        let nonfinite = |r: Result<RigidMotion<f64>, RigidMotionError>| match r {
            Err(RigidMotionError::NonFinite(part)) => part,
            other => panic!("a non-finite input must refuse: {other:?}"),
        };
        assert_eq!(
            nonfinite(RigidMotion::rotation(z, f64::NAN)),
            MotionPart::Angle
        );
        assert_eq!(
            nonfinite(RigidMotion::translation(Vec3::new(0.0, f64::INFINITY, 0.0))),
            MotionPart::Translation
        );
        assert_eq!(
            nonfinite(RigidMotion::rotation_about_axis(
                Point3::new(f64::NAN, 0.0, 0.0),
                z,
                1.0
            )),
            MotionPart::Anchor
        );
        let far = RigidMotion::translation(Vec3::new(f64::MAX, 0.0, 0.0)).unwrap();
        assert_eq!(nonfinite(far.compose(far)), MotionPart::Product);
    }

    /// **Each mint decides its own parts**, one row a mint, so a check
    /// dropped from any one of them reds here and not only through a
    /// sibling that shares its body.
    #[test]
    fn each_mint_names_its_own_non_finite_part() {
        let z = unit(Vec3::unit_z());
        let nonfinite = |r: Result<RigidMotion<f64>, RigidMotionError>| match r {
            Err(RigidMotionError::NonFinite(part)) => part,
            other => panic!("a non-finite part must refuse: {other:?}"),
        };
        assert_eq!(
            nonfinite(RigidMotion::rotation_then_translation(
                z,
                f64::NAN,
                Vec3::zero()
            )),
            MotionPart::Angle,
            "rotation_then_translation's angle"
        );
        assert_eq!(
            nonfinite(RigidMotion::rotation_then_translation(
                z,
                1.0,
                Vec3::new(f64::INFINITY, 0.0, 0.0)
            )),
            MotionPart::Translation,
            "rotation_then_translation's translation"
        );
        assert_eq!(
            nonfinite(RigidMotion::rotation_about_axis(
                Point3::origin(),
                z,
                f64::NAN
            )),
            MotionPart::Angle,
            "rotation_about_axis's angle"
        );
        // A finite turn and a finite translation whose transposed
        // product overflows: `Rᵀ·t` sums two components near `MAX`.
        let m = RigidMotion::rotation_then_translation(
            z,
            core::f64::consts::FRAC_PI_4,
            Vec3::new(f64::MAX, f64::MAX, 0.0),
        )
        .unwrap();
        assert_eq!(nonfinite(m.inverse()), MotionPart::Inverse, "the inverse");
    }

    /// **At `Interval` the mints decide finiteness of the enclosure**:
    /// an overflow to `[MAX, ∞]` refuses at the mint, naming the part,
    /// rather than reaching the body door as an unbounded witness.
    #[test]
    fn an_interval_overflow_refuses_at_the_mint() {
        let zero = Interval::from_f64(0.0);
        let unbounded = Interval::from_bounds(f64::MAX, f64::INFINITY);
        assert_eq!(
            RigidMotion::translation(Vec3::new(unbounded, zero, zero)).map(|_| ()),
            Err(RigidMotionError::NonFinite(MotionPart::Translation))
        );
        let far = RigidMotion::translation(Vec3::new(Interval::from_f64(f64::MAX), zero, zero))
            .expect("a finite translation");
        assert_eq!(
            far.compose(far).map(|_| ()),
            Err(RigidMotionError::NonFinite(MotionPart::Product))
        );
    }

    /// **The `f64` door asks finiteness as the mints do**: at
    /// `Interval` an unbounded translation enclosure refuses at the door
    /// exactly where it refuses at `translation`, though `0·t` of each
    /// is the finite `[0, 0]`. A finite one is admitted by both.
    #[test]
    fn the_door_refuses_an_unbounded_translation_as_the_mint_does() {
        let one = Interval::from_f64(1.0);
        let zero = Interval::from_f64(0.0);
        let id = Mat3::from_cols(
            Vec3::new(one, zero, zero),
            Vec3::new(zero, one, zero),
            Vec3::new(zero, zero, one),
        );
        let refused = Err(RigidMotionError::NonFinite(MotionPart::Translation));
        for t in [
            Interval::from_bounds(f64::MAX, f64::INFINITY),
            Interval::from_bounds(0.0, f64::INFINITY),
            Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY),
        ] {
            for at in [
                Vec3::new(t, zero, zero),
                Vec3::new(zero, t, zero),
                Vec3::new(zero, zero, t),
            ] {
                let map = Affine3::from_parts(id, at);
                assert_eq!(
                    RigidMotion::admitted_for_a_suite(&map, band()).map(|_| ()),
                    refused,
                    "{at:?}"
                );
                assert_eq!(RigidMotion::translation(at).map(|_| ()), refused, "{at:?}");
            }
        }
        let far = Vec3::new(Interval::from_bounds(-f64::MAX, f64::MAX), zero, zero);
        assert!(RigidMotion::admitted_for_a_suite(&Affine3::from_parts(id, far), band()).is_ok());
        assert!(RigidMotion::translation(far).is_ok());
        let map = Affine3::from_parts(Mat3::identity(), Vec3::new(f64::INFINITY, 0.0, 0.0));
        assert_eq!(
            RigidMotion::admitted_for_a_suite(&map, band()).map(|_| ()),
            Err(RigidMotionError::NonFinite(MotionPart::Translation))
        );
    }

    /// **The `f64` door admits within rounding and refuses beyond it,
    /// against no band, at every ε**: a rotation comes back as the one
    /// nearest it, its translation bit for bit, and a column one ulp off
    /// unit is admitted; a column `10⁻¹²` off unit,
    /// and one 0.4 zeros off, are refused, naming their margin. Where ε
    /// leaves a stretch beyond rounding that a levered band calls rigid
    /// (`0.2ε/S`), the suites' door admits it and the `f64` door refuses
    /// it.
    #[test]
    fn the_f64_door_admits_within_rounding_and_refuses_beyond_it() {
        let zero = band().zero();
        let reach = crate::tolerance::SESSION_BOX_EXTENT;
        let stretch = |s: f64| {
            Affine3::from_parts(
                Mat3::from_cols(Vec3::new(s, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_z()),
                Vec3::zero(),
            )
        };
        let turn = Affine3::rotation_about_axis(
            Point3::new(-0.0, 1.0, 2.0),
            Vec3::new(1.0, 1.0, 0.0),
            0.9,
        );
        let admitted = RigidMotion::check_rigid(&turn).expect("a rotation is rigid");
        let nearest = Affine3::from_parts(stepped(turn.linear), turn.translation);
        assert_eq!(bits12(&admitted.to_affine()), bits12(&nearest));
        // One ulp off unit is a rigid map in floating point, at every ε.
        assert!(
            RigidMotion::check_rigid(&stretch(1.0 + f64::EPSILON)).is_ok(),
            "a column one ulp off unit is admitted"
        );
        // Beyond rounding at every ε row: the door reads no band.
        for s in [1.0 + 1e-12, 1.0 + 0.4 * zero] {
            assert!(
                matches!(
                    RigidMotion::check_rigid(&stretch(s)),
                    Err(RigidMotionError::NotRigid {
                        check: RigidCheck::Col0Unit
                    })
                ),
                "a column {s} long is refused"
            );
        }
        // A stretch beyond rounding that the levered band calls zero: the
        // suites' door admits it, where the run's ε leaves room for one
        // (at ε = 1e-12, `0.2ε/S` is under an ulp, and there is none).
        let in_band = 0.2 * zero / reach;
        if in_band > 64.0 * f64::EPSILON {
            assert!(
                RigidMotion::admitted_for_a_suite(&stretch(1.0 + in_band), band()).is_ok(),
                "a suite's door admits it at the band"
            );
            assert!(
                RigidMotion::check_rigid(&stretch(1.0 + in_band)).is_err(),
                "the f64 door refuses it"
            );
        }
    }

    /// **A scale whose square overflows refuses as not finite**, never
    /// as within rounding: `diag(1e155, 1, 1)` and `diag(1e200, 1e200,
    /// 1e200)` make a margin and its charge both infinite, and an
    /// infinite charge bounds nothing. A `1e154` column, whose square is
    /// finite, refuses as its column's defect: the margins are read in
    /// order, before the determinant's charge overflows on it.
    ///
    /// *Breaks if* `∞ ≤ ∞` reads as within rounding, at either door.
    #[test]
    fn a_scale_whose_square_overflows_refuses_as_not_finite() {
        let diag = |x: f64, y: f64, z: f64| {
            Affine3::from_parts(
                Mat3::from_cols(
                    Vec3::new(x, 0.0, 0.0),
                    Vec3::new(0.0, y, 0.0),
                    Vec3::new(0.0, 0.0, z),
                ),
                Vec3::zero(),
            )
        };
        for (what, map) in [
            ("diag(1e155, 1, 1)", diag(1e155, 1.0, 1.0)),
            ("diag(1e200, 1e200, 1e200)", diag(1e200, 1e200, 1e200)),
        ] {
            assert_eq!(
                RigidMotion::check_rigid(&map).map(|_| ()),
                Err(RigidMotionError::NonFinite(MotionPart::Linear)),
                "{what}: the f64 door"
            );
            assert_eq!(
                RigidMotion::admitted_for_a_suite(&map, band()).map(|_| ()),
                Err(RigidMotionError::NonFinite(MotionPart::Linear)),
                "{what}: the suites' door"
            );
        }
        // A `1e154` column's square is finite, so it refuses as its
        // column's defect, read before the determinant's charge (which
        // cubes the mean squared norm) overflows on it; so does `1e100`.
        for x in [1e154, 1e100] {
            assert_eq!(
                RigidMotion::check_rigid(&diag(x, 1.0, 1.0)).map(|_| ()),
                Err(RigidMotionError::NotRigid {
                    check: RigidCheck::Col0Unit
                }),
                "a {x:e} column is a defect, its square finite"
            );
        }
    }

    /// **The action on a direction is the linear part on its vector**,
    /// and a witness comes back.
    #[test]
    fn a_motion_turns_a_direction_into_a_direction() {
        let m = RigidMotion::rotation(unit(Vec3::new(1.0, 2.0, -0.5)), 0.8).unwrap();
        let d = unit(Vec3::new(-0.2, 0.4, 1.0));
        let turned = m.turn(d).get();
        let by_hand = m.to_affine().transform_vec(d.get());
        assert_eq!(
            [turned.x, turned.y, turned.z].map(f64::to_bits),
            [by_hand.x, by_hand.y, by_hand.z].map(f64::to_bits)
        );
    }
}

/// The scalar crossings and the turn between two directions.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod crossing_and_turn_rows {
    use super::tests::{SITE, band, bits12};
    use super::*;
    use crate::interval::Interval;
    use geom_core::scalar_map::Included as _;

    fn unit(v: Vec3<f64>) -> UnitVec3<f64> {
        UnitVec3::new(v, SITE, band()).unwrap()
    }

    /// The arm these rows' turns are decided over: short enough that the
    /// pole verdict binds before the conditioning at every ε row (the
    /// crossover is `ε·√(K(K−1)/(32u))`, about 0.16 mm at ε = 1e-12).
    pub(super) const ARM: f64 = 1e-4;

    fn turn(
        a: UnitVec3<f64>,
        b: UnitVec3<f64>,
        about: Point3<f64>,
    ) -> Result<RigidMotion<f64>, TurnError> {
        RigidMotion::least_turn(
            a,
            b,
            about,
            crate::test_support::fixture_lever(ARM),
            SITE,
            band(),
            Tol::witness(),
        )
    }

    /// `b` at `δ` short of opposed to `a = x̂`, in the xy-plane, with
    /// `δ` such that the chord `|a + b| = 2·sin(δ/2)` is `chord`.
    fn at_chord(chord: f64) -> UnitVec3<f64> {
        let delta = 2.0 * (chord / 2.0).asin();
        unit(Vec3::new(-delta.cos(), delta.sin(), 0.0))
    }

    /// **The turn carries `a` onto `b`, is rigid, and leaves its anchor
    /// where it was**, over pairs from a few degrees to a few degrees
    /// short of opposed, and is the identity bit for bit on a pair that
    /// is one direction.
    #[test]
    fn the_turn_carries_one_direction_onto_the_other_about_its_anchor() {
        let about = Point3::new(0.75, -2.5, 1e3);
        for k in 0..48 {
            let t = 0.05 + f64::from(k) * 0.0645;
            let a = unit(Vec3::new(t.cos(), 0.4 * t.sin(), 0.3));
            let b = unit(Vec3::new((2.0 * t).sin(), -t.cos(), 0.5 - t));
            let m = turn(a, b, about).unwrap_or_else(|e| panic!("pair {k}: {e}"));
            let carried = m.turn(a).get() - b.get();
            assert!(
                carried.norm() < 1e-14,
                "pair {k}: a lands {carried:?} off b"
            );
            assert!(
                RigidMotion::admitted_for_a_suite(&m.to_affine(), band()).is_ok(),
                "pair {k}: the turn is rigid"
            );
            let moved = m.transform_point(about) - about;
            assert!(moved.norm() < 1e-12, "pair {k}: the anchor moved {moved:?}");
        }
        let a = unit(Vec3::new(0.3, -0.7, 0.2));
        let same = turn(a, a, about).unwrap();
        assert_eq!(
            bits12(&same.to_affine()),
            bits12(&RigidMotion::identity().to_affine()),
            "a pair that is one direction turns by the identity, with no rounding"
        );
    }

    /// **The pole verdict is the chord levered over the arm, on the
    /// band's own thresholds**: an opposed pair refuses decided, a pair
    /// whose levered chord is within the band refuses undecided, and one
    /// past the band builds (the conditioning admits it at [`ARM`]).
    #[test]
    fn a_pair_near_opposed_refuses_by_where_its_levered_chord_lies_in_the_band() {
        let b = band();
        let at = |levered: f64| at_chord(levered / ARM);
        let x = UnitVec3::exact_x();
        let origin = Point3::origin();
        let opposed = UnitVec3::by_construction(Vec3::new(-1.0, 0.0, 0.0));
        assert_eq!(turn(x, opposed, origin).err(), Some(TurnError::Opposed));
        assert_eq!(
            turn(x, at(0.25 * b.zero()), origin).err(),
            Some(TurnError::Opposed),
            "inside the coincidence threshold the pair is opposed"
        );
        assert!(
            matches!(
                turn(x, at(0.5 * (b.zero() + b.escalate())), origin),
                Err(TurnError::Undecided(_))
            ),
            "between the thresholds the turn cannot be decided"
        );
        assert!(
            turn(x, at(4.0 * b.escalate()), origin).is_ok(),
            "past the escalation threshold the turn builds"
        );
    }

    /// **The conditioning refuses where the turn's lever on its two
    /// directions passes the run's rounding reach**, at an arm a hundred
    /// times the crossover, where it binds long before the pole verdict:
    /// `2·arm/chord` just inside the reach builds, just past it refuses
    /// typed with the lever and the reach, and at `Interval` a target box
    /// whose chord straddles the edge escalates rather than read either
    /// side. The edge chord, `2·arm/reach`, is about `6.3e-6` at every ε
    /// row.
    #[test]
    fn a_long_arm_refuses_where_the_lever_passes_the_rounding_reach() {
        let b = band();
        let reach = Tol::witness().rounding_reach().get();
        let arm = 100.0 * (b.escalate() * reach / 2.0).sqrt();
        let edge = 2.0 * arm / reach;
        let x = UnitVec3::exact_x();
        let o = Point3::origin();
        let mint = |to: UnitVec3<f64>| {
            RigidMotion::least_turn(
                x,
                to,
                o,
                crate::test_support::fixture_lever(arm),
                SITE,
                b,
                Tol::witness(),
            )
        };
        assert!(
            mint(at_chord(1.01 * edge)).is_ok(),
            "the lever inside the reach builds"
        );
        match mint(at_chord(0.99 * edge)) {
            Err(TurnError::IllConditioned { lever, reach: r }) => {
                assert!(lever > r, "the lever {lever:e} reads past the reach {r:e}");
                assert_eq!(r.to_bits(), reach.to_bits(), "the reach is the band's");
            }
            other => panic!("the lever past the reach refuses ill-conditioned: {other:?}"),
        }
        // At `Interval`: the target a box about the edge chord, `δ ± edge/20`.
        let delta = 2.0 * (edge / 2.0).asin();
        let w = edge / 20.0;
        let across = Interval::from_bounds((delta - w).sin(), (delta + w).sin());
        let along = Interval::from_bounds(-(delta - w).cos(), -(delta + w).cos());
        let zero = Interval::from_f64(0.0);
        let to = UnitVec3::by_construction(Vec3::new(along, across, zero));
        let from = UnitVec3::by_construction(Vec3::new(Interval::from_f64(1.0), zero, zero));
        let got = RigidMotion::least_turn(
            from,
            to,
            Point3::new(zero, zero, zero),
            crate::test_support::fixture_lever(arm),
            SITE,
            b,
            Tol::witness(),
        );
        assert!(
            matches!(got, Err(TurnError::ConditioningUndecided(_))),
            "an enclosure straddling the reach escalates: {got:?}"
        );
    }

    /// **A pole read over a box is not passed at an arm that is only the
    /// longest member's**: the tilt is one number at every member, and a
    /// member at the least arm is opposed where the longest is clear. The
    /// box is undecided, and not finally; at the longest arm alone it turns.
    /// The longest is [`ARM`], which the conditioning admits at every ε row:
    /// a turn past the pole at a longer one may still refuse for its lever.
    #[test]
    fn a_pole_over_a_box_is_not_passed_at_the_longest_members_arm() {
        use crate::sym::{ParamSymbol, Sym, SymBudget, with_session};
        let b = band();
        let (long, short) = (ARM, ARM / 100.0);
        let tilted = at_chord(3.0 * b.escalate() / long);
        let member = RigidMotion::least_turn(
            UnitVec3::exact_x(),
            tilted,
            Point3::origin(),
            crate::test_support::fixture_lever(short),
            SITE,
            b,
            Tol::witness(),
        );
        assert_eq!(member.err(), Some(TurnError::Opposed), "the short member");
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let ((), _) = with_session(budget, || {
            type S = Sym<Interval>;
            let x = S::param_over(
                ParamSymbol::new(test_utils::symbol_id("pole_over_a_box")),
                Interval::from_bounds(0.0, 1.0),
                0.0,
                1.0,
            );
            let zero = S::from_f64(0.0);
            let to = tilted.get().map(S::from_f64);
            let to = Vec3::new(to.x, (x + to.y) - x, zero);
            let turned = |arm: ArmEnds| {
                RigidMotion::least_turn(
                    UnitVec3::by_construction(Vec3::new(S::from_f64(1.0), zero, zero)),
                    UnitVec3::by_construction(to),
                    Point3::new(zero, zero, zero),
                    arm,
                    SITE,
                    b,
                    Tol::witness(),
                )
            };
            let lever = |arm: f64| crate::test_support::fixture_lever(arm);
            assert!(turned(lever(long).into()).is_ok(), "the longest member");
            let got = turned(ArmEnds::new(lever(short), lever(long)));
            let Err(TurnError::Undecided(refusal)) = got else {
                panic!(
                    "the box decides a pole its members part on: {:?}",
                    got.map(|_| ())
                )
            };
            assert!(!refusal.terminal_sliver, "a smaller box may decide it");
        });
    }

    /// **A box is ill conditioned only where its least arm is**, and well
    /// conditioned only where its longest is: between them it is undecided
    /// and not final, so a drive splits it, where the longest arm alone
    /// would refuse a member that turns. Red
    /// where the refusal is read at the longest arm.
    #[test]
    fn conditioning_over_a_box_is_refused_at_its_least_arm() {
        let b = band();
        let reach = Tol::witness().rounding_reach().get();
        let chord = 0.5;
        // The arm at which the two are level.
        let level = reach * chord / 2.0;
        let turned = |least: f64, longest: f64| {
            let lever = |arm: f64| crate::test_support::fixture_lever(arm);
            RigidMotion::least_turn(
                UnitVec3::exact_x(),
                at_chord(chord),
                Point3::origin(),
                ArmEnds::new(lever(least), lever(longest)),
                SITE,
                b,
                Tol::witness(),
            )
        };
        assert!(turned(0.25 * level, 0.5 * level).is_ok());
        assert!(matches!(
            turned(2.0 * level, 4.0 * level),
            Err(TurnError::IllConditioned { .. })
        ));
        assert!(matches!(
            turned(0.5 * level, 2.0 * level),
            Err(TurnError::ConditioningUndecided(e)) if !e.terminal_sliver
        ));
    }

    /// **At the dual scalar a pair one direction only in value keeps its
    /// turn's derivative**: `a = x̂`, and `b = (cos t, sin t, 0)` seeded at
    /// `t = 0`, so `b`'s value is `x̂` while its derivative is `ŷ`. The
    /// least turn there is the rotation about `z` by `t`, whose derivative
    /// at `t = 0` is the quarter-turn generator: `S'·x̂ = ŷ`, `S'·ŷ = −x̂`,
    /// `S'·ẑ = 0`. The mint reads no exactness, so its arithmetic carries
    /// the derivative. *Breaks if* the mint reads whether the pair is one
    /// direction off the value channel, which returns the world motion and
    /// a zero derivative.
    #[test]
    fn a_dual_pair_one_direction_only_in_value_keeps_its_derivative() {
        use crate::Dual;
        let d = |v: f64, dv: f64| Dual {
            value: v,
            deriv: dv,
        };
        let zero = d(0.0, 0.0);
        let a = UnitVec3::by_construction(Vec3::new(d(1.0, 0.0), zero, zero));
        let b = UnitVec3::by_construction(Vec3::new(d(1.0, 0.0), d(0.0, 1.0), zero));
        let m = RigidMotion::least_turn(
            a,
            b,
            Point3::new(zero, zero, zero),
            Lever::session_box(),
            SITE,
            band(),
            Tol::witness(),
        )
        .expect("the turn builds")
        .linear();
        let deriv = |v: Vec3<Dual<f64>>| [v.x.deriv, v.y.deriv, v.z.deriv];
        assert_eq!(deriv(m.c0), [0.0, 1.0, 0.0], "S'·x̂ is ŷ");
        assert_eq!(deriv(m.c1), [-1.0, 0.0, 0.0], "S'·ŷ is −x̂");
        assert_eq!(deriv(m.c2), [0.0, 0.0, 0.0], "S'·ẑ is zero");
        let value = |v: Vec3<Dual<f64>>| [v.x.value, v.y.value, v.z.value];
        assert_eq!(
            [value(m.c0), value(m.c1), value(m.c2)],
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            "its value is the identity"
        );
    }

    /// **A definite conditioning refusal outranks an undecided pole
    /// verdict**: past the crossover arm, a chord inside the pole verdict's
    /// band (twice its zero half-width, levered) is also far inside the
    /// conditioning's refusal, so the pair is `IllConditioned`, which no
    /// tighter ε builds, and not `Undecided`, which reads as if one might.
    /// *Breaks if* the pole verdict's undecided arm returns before the
    /// conditioning is read.
    #[test]
    fn an_undecided_pole_verdict_past_the_reach_refuses_ill_conditioned() {
        let b = band();
        let reach = Tol::witness().rounding_reach().get();
        let arm = 100.0 * (b.escalate() * reach / 2.0).sqrt();
        let chord = 2.0 * b.zero() / arm;
        assert!(chord < b.escalate() / arm && chord < 2.0 * arm / reach);
        let got = RigidMotion::least_turn(
            UnitVec3::exact_x(),
            at_chord(chord),
            Point3::origin(),
            crate::test_support::fixture_lever(arm),
            SITE,
            b,
            Tol::witness(),
        );
        match got {
            Err(e @ TurnError::IllConditioned { .. }) => {
                let text = e.to_string();
                assert!(
                    !text.contains("  ") && text.contains(" m, past"),
                    "the message reads as one sentence with the lever in metres: {text}"
                );
            }
            other => panic!("ill-conditioned, not undecided: {other:?}"),
        }
    }

    /// **Up to the edge its decisions admit, the turn is rigid and carries
    /// `a` onto `b` to rounding**, at `f64` and at `Interval`: over six
    /// generic pairs at chords from `1` down to four times the edge, at
    /// the crossover arm where the pole verdict and the conditioning
    /// refuse below one chord (about `6e-8` at every ε row), every turn
    /// builds, the rigidity door admits it at `f64` and, entered
    /// at `Interval`, as the same twelve numbers, its seven rigidity defects stay below `1e-14`, and `a` lands
    /// within `1e-14` of `b`. At `Interval`, from the two directions lifted
    /// as directions (their polar enclosures), the enclosure of the miss
    /// is within `64ε/chord`: the inputs' own width, amplified by the
    /// pole. No bound depends on the run's ε, so the row holds at every
    /// ε row.
    #[test]
    fn near_opposed_the_turn_is_rigid_and_carries_a_onto_b_to_rounding() {
        use crate::test_support::RawEnds as _;
        // The crossover arm, where the two decisions refuse below one
        // chord, `√(Kε·reach/2)`: the deepest ladder, at every ε row.
        let arm = (band().escalate() * Tol::witness().rounding_reach().get() / 2.0).sqrt();
        let edge = 4.0
            * (band().escalate() / arm).max(crate::test_support::least_turn_band_edge(
                Tol::witness(),
                arm,
            ));
        let pairs = [
            (Vec3::new(0.36, -0.48, 0.8), Vec3::new(0.2, 0.9, -0.3)),
            (Vec3::new(1.0, 2.0, 3.0), Vec3::new(-0.7, 0.1, 0.4)),
            (Vec3::new(-0.3, 0.77, -0.1), Vec3::new(0.5, 0.5, 0.9)),
            (Vec3::new(0.9, 0.05, -0.6), Vec3::new(0.0, -1.0, 0.3)),
            (
                Vec3::new(0.123, 0.456, 0.789),
                Vec3::new(0.987, -0.654, 0.321),
            ),
            (Vec3::new(-2.0, 0.3, 1.1), Vec3::new(0.4, 0.4, -1.0)),
        ];
        let defects = |l: Mat3<f64>| {
            let (c0, c1, c2) = (l.c0, l.c1, l.c2);
            [
                c0.dot(c0) - 1.0,
                c1.dot(c1) - 1.0,
                c2.dot(c2) - 1.0,
                c0.dot(c1),
                c1.dot(c2),
                c0.dot(c2),
                l.determinant() - 1.0,
            ]
            .into_iter()
            .fold(0.0_f64, |m, x| m.max(x.abs()))
        };
        let mut rows = 0;
        let mut chord = 1.0_f64;
        while chord >= edge {
            // b at π − δ from a, the chord |a + b| = 2·sin(δ/2).
            let delta = 2.0 * (chord / 2.0).asin();
            for (k, (av, pv)) in pairs.into_iter().enumerate() {
                let a = unit(av);
                let p = unit(a.get().cross(pv));
                let b = unit(-(a.get() * delta.cos()) + p.get() * delta.sin());
                let at = format!("pair {k} at the chord {chord:e}");
                let m = RigidMotion::least_turn(
                    a,
                    b,
                    Point3::origin(),
                    crate::test_support::fixture_lever(arm),
                    SITE,
                    band(),
                    Tol::witness(),
                )
                .unwrap_or_else(|e| panic!("{at}: {e}"));
                let defect = defects(m.linear());
                assert!(defect < 1e-14, "{at}: rigidity defect {defect:e}");
                let miss = (m.turn(a).get() - b.get()).norm();
                assert!(miss < 1e-14, "{at}: a lands {miss:e} off b");
                assert!(
                    RigidMotion::check_rigid(&m.to_affine()).is_ok(),
                    "{at}: the f64 door admits the f64 turn"
                );
                let entered = m.to_affine().map(Interval::from_f64);
                assert_eq!(
                    RigidMotion::admitted_for_a_suite(&entered, band())
                        .ok()
                        .and_then(RigidMotion::point_value)
                        .map(|p| bits12(&p.to_affine())),
                    Some(bits12(&m.to_affine())),
                    "{at}: the suites' door admits the f64 turn entered at Interval, as given"
                );
                // The same two directions at `Interval`, each lifted as a
                // direction (its polar unit enclosure, a walk): an
                // enclosure of a unit vector, which the turn's rigid
                // image door holds to, where a point box of the rounded
                // direction encloses none.
                let at_interval = |d: UnitVec3<f64>| d.included::<geom_core::Interval>();
                let (ai, bi) = (at_interval(a), at_interval(b));
                let mi = RigidMotion::least_turn(
                    ai,
                    bi,
                    Point3::origin(),
                    crate::test_support::fixture_lever(arm),
                    SITE,
                    band(),
                    Tol::witness(),
                )
                .unwrap_or_else(|e| panic!("{at}, Interval: {e}"));
                let off = mi.turn(ai).get() - bi.get();
                let reach = [off.x, off.y, off.z]
                    .into_iter()
                    .fold(0.0_f64, |r, c| r.max(c.lo().abs()).max(c.hi().abs()));
                // The polar inputs carry their own width, which the turn
                // amplifies by the pole's `1/chord`: at most 28.5ε/chord
                // over the ladder (point boxes, enclosing no unit vector,
                // read tighter).
                let pinned = 64.0 * f64::EPSILON / chord;
                assert!(reach < pinned, "{at}, Interval: the miss reaches {reach:e}");
            }
            rows += 1;
            chord /= 10_f64.sqrt();
        }
        assert!(rows >= 8, "the ladder reaches near opposed: {rows} rungs");
    }

    /// **`translated` keeps the axes bit for bit and adds to the
    /// origin**, and refuses an origin that leaves the format.
    #[test]
    fn translated_moves_only_the_origin() {
        let m = RigidMotion::rotation(unit(Vec3::new(1.0, 2.0, -0.5)), 0.8).unwrap();
        let t = Vec3::new(-0.0, 3.25, -1e-3);
        let moved = m.translated(t).unwrap();
        let axes = |f: RigidMotion<f64>| {
            [f.u().get(), f.v().get(), f.w().get()].map(|c| [c.x, c.y, c.z].map(f64::to_bits))
        };
        assert_eq!(axes(moved), axes(m), "the axes are kept");
        let want = m.origin() + t;
        let got = moved.origin();
        assert_eq!(
            [got.x, got.y, got.z].map(f64::to_bits),
            [want.x, want.y, want.z].map(f64::to_bits)
        );
        assert_eq!(
            m.translated(Vec3::new(f64::MAX, 0.0, 0.0))
                .and_then(|f| f.translated(Vec3::new(f64::MAX, 0.0, 0.0)))
                .err(),
            Some(RigidMotionError::NonFinite(MotionPart::Translation))
        );
    }

    /// **`point_value` reads a frame admitted at `Interval` from point
    /// entries back to the `f64` frame, bit for bit**, and refuses a
    /// motion whose components are boxes.
    #[test]
    fn point_value_reads_a_point_frame_and_a_box_has_no_point() {
        let m = RigidMotion::gram_schmidt(
            Point3::new(-0.0, 1e-300, 7.5),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 2.0),
            SITE,
            band(),
        )
        .unwrap();
        let at_interval =
            RigidMotion::admitted_for_a_suite(&m.to_affine().map(Interval::from_f64), band())
                .expect("the suites' door admits the f64 frame entered at Interval");
        let back = at_interval
            .point_value()
            .expect("a point motion has its f64 back");
        assert_eq!(bits12(&back.to_affine()), bits12(&m.to_affine()));
        let wide = RigidMotion::axes_xy(Point3::new(
            Interval::from_bounds(0.0, 1.0),
            Interval::from_f64(0.0),
            Interval::from_f64(0.0),
        ));
        assert!(
            wide.point_value().is_none(),
            "a box has no single f64 point"
        );
    }
}

/// A written frame turned onto a direction by the least turn.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod turned_onto_rows {
    use super::tests::{SITE, band, bits12};
    use super::*;

    fn unit(v: Vec3<f64>) -> UnitVec3<f64> {
        UnitVec3::new(v, SITE, band()).unwrap()
    }

    use super::crossing_and_turn_rows::ARM;

    fn onto(frame: RigidMotion<f64>, d: UnitVec3<f64>) -> Result<RigidMotion<f64>, TurnError> {
        frame.turned_onto(
            d,
            crate::test_support::fixture_lever(ARM),
            SITE,
            band(),
            Tol::witness(),
        )
    }

    /// **A frame already along the direction is unchanged**, the world
    /// frame bit for bit and a generic written frame by value, and its
    /// origin is never moved.
    #[test]
    fn a_frame_whose_w_is_the_direction_is_unchanged() {
        let p = Point3::new(1.5, -0.25, 1e3);
        let world = RigidMotion::axes_xy(p);
        assert_eq!(
            bits12(&onto(world, UnitVec3::exact_z()).unwrap().to_affine()),
            bits12(&world.to_affine()),
            "the world frame turned onto +z is itself"
        );
        let written = RigidMotion::turned(
            p,
            unit(Vec3::new(0.3, -0.7, 0.2)),
            Turns::new(1, 7).unwrap(),
        );
        let same = onto(written, written.w()).unwrap();
        for (axis, got, want) in [
            ("u", same.u(), written.u()),
            ("v", same.v(), written.v()),
            ("w", same.w(), written.w()),
        ] {
            let (g, w) = (got.get(), want.get());
            assert_eq!([g.x, g.y, g.z], [w.x, w.y, w.z], "{axis} keeps its value");
        }
        let (a, b) = (same.origin(), written.origin());
        assert_eq!([a.x, a.y, a.z], [b.x, b.y, b.z], "the origin is kept");
    }

    /// **The turn is the least one**: `w` lands on the direction, the
    /// axis `w × d` the turn is about stays where it was in every
    /// column's reading, and the origin is stored verbatim.
    #[test]
    fn the_least_turn_carries_w_onto_the_direction_about_w_cross_d() {
        let p = Point3::new(-3.0, 0.125, 7.0);
        let written = RigidMotion::turned(
            p,
            unit(Vec3::new(1.0, 2.0, -0.5)),
            Turns::new(2, 9).unwrap(),
        );
        for (k, d) in [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.2, -0.9, 0.4),
            Vec3::new(-0.6, 0.1, 0.3),
            Vec3::new(0.0, 0.0, 1.0),
        ]
        .into_iter()
        .enumerate()
        {
            let d = unit(d);
            let got = onto(written, d).unwrap_or_else(|e| panic!("direction {k}: {e}"));
            let miss = got.w().get() - d.get();
            assert!(miss.norm() < 1e-14, "direction {k}: w lands {miss:?} off d");
            let n = written.w().get().cross(d.get());
            for (axis, before, after) in [("u", written.u(), got.u()), ("v", written.v(), got.v())]
            {
                let drift = (before.get().dot(n) - after.get().dot(n)).abs();
                assert!(
                    drift < 1e-14,
                    "direction {k}: {axis}'s reading along w × d moved {drift:e}"
                );
            }
            assert!(
                RigidMotion::admitted_for_a_suite(&got.to_affine(), band()).is_ok(),
                "direction {k}: the turned frame is rigid"
            );
            assert_eq!(
                (got.origin() - p).norm(),
                0.0,
                "direction {k}: the origin is stored verbatim"
            );
        }
    }

    /// **The roll is continuous through the tangent `(k·ε, 0, 1)`**,
    /// where a reference picked off the world axes flips by a half
    /// turn: every `u` stays within `|k|·ε` of `x̂` and every `v` on
    /// `ŷ`, so neighbouring tangents give neighbouring frames.
    #[test]
    fn the_roll_is_continuous_through_a_tangent_near_the_world_z() {
        let eps = band().zero();
        let world = RigidMotion::axes_xy(Point3::origin());
        let mut last: Option<Vec3<f64>> = None;
        for k in -30_i32..=30 {
            let t = f64::from(k) * eps;
            let got = onto(world, unit(Vec3::new(t, 0.0, 1.0)))
                .unwrap_or_else(|e| panic!("k = {k}: {e}"));
            let u = got.u().get();
            let off = (u - Vec3::unit_x()).norm();
            assert!(
                off <= 1.01 * t.abs() + 1e-15,
                "k = {k}: u = {u:?} is {off:e} off x̂"
            );
            let v_off = (got.v().get() - Vec3::unit_y()).norm();
            assert!(v_off < 1e-15, "k = {k}: v is {v_off:e} off ŷ");
            if let Some(prev) = last {
                let step = (u - prev).norm();
                assert!(step <= 1.01 * eps + 1e-15, "k = {k}: u stepped {step:e}");
            }
            last = Some(u);
        }
    }

    /// **The door is `least_turn(w, d) ∘ frame`, bit for bit**: over
    /// written frames (`RigidMotion::turned` about a random axis by a
    /// random rational turn, at a random origin) and directions `d` off
    /// the pole (`w·d > −0.999`), the three axes are exactly the
    /// composition's and the origin is the frame's own. A counterexample
    /// search, so the seed varies (logged; `CAD_FUZZ_SEED` replays it).
    #[test]
    fn the_door_is_the_least_turn_composed_onto_the_frame_bit_for_bit() {
        use test_utils::fuzz;
        let mut rng = fuzz::start("rigid_motion::turned_onto_rows::composition");
        let dir = |rng: &mut fuzz::Rng| loop {
            let v = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            );
            if v.norm() > 0.1 {
                return unit(v);
            }
        };
        let mut checked = 0usize;
        for i in 0..fuzz::scaled(2_000) {
            let origin = Point3::new(
                rng.range(-1e3, 1e3),
                rng.range(-1e3, 1e3),
                rng.range(-1e3, 1e3),
            );
            let den = 1 + rng.below(24) as u64;
            let num = rng.below(2 * den as usize) as i64 - den as i64;
            let frame = RigidMotion::turned(origin, dir(&mut rng), Turns::new(num, den).unwrap());
            let d = dir(&mut rng);
            // Off the pole: the chord levered over [`ARM`] four times past
            // the band, which the conditioning admits at that arm.
            if (frame.w().get() + d.get()).norm() * ARM <= 4.0 * band().escalate() {
                continue;
            }
            let got = onto(frame, d).unwrap_or_else(|e| {
                panic!(
                    "draw {i}: off the pole the door builds, got {e:?}; {}",
                    fuzz::replay()
                )
            });
            let want = RigidMotion::least_turn(
                frame.w(),
                d,
                frame.origin(),
                crate::test_support::fixture_lever(ARM),
                SITE,
                band(),
                Tol::witness(),
            )
            .unwrap()
            .compose(frame)
            .unwrap();
            for (axis, g, w) in [
                ("u", got.u(), want.u()),
                ("v", got.v(), want.v()),
                ("w", got.w(), want.w()),
            ] {
                let (g, w) = (g.get(), w.get());
                assert!(
                    [g.x, g.y, g.z].map(f64::to_bits) == [w.x, w.y, w.z].map(f64::to_bits),
                    "draw {i}: {axis} is {g:?}, the composition's is {w:?}; {}",
                    fuzz::replay()
                );
            }
            let bits = |p: Point3<f64>| [p.x, p.y, p.z].map(f64::to_bits);
            assert!(
                bits(got.origin()) == bits(frame.origin()),
                "draw {i}: the origin moved to {:?} from {:?}; {}",
                got.origin(),
                frame.origin(),
                fuzz::replay()
            );
            checked += 1;
        }
        assert!(
            checked * 2 > fuzz::scaled(2_000),
            "most draws are off the pole: {checked} checked; {}",
            fuzz::replay()
        );
    }

    /// **At `−w` and across the band around it the door refuses**, the
    /// chord from the pole levered over the arm: opposed when decided,
    /// undecided between the band's thresholds,
    /// and it builds past them. It never picks a half turn itself.
    #[test]
    fn the_door_refuses_at_minus_w_and_in_the_band_around_it() {
        let b = band();
        let world = RigidMotion::axes_xy(Point3::new(2.0, 0.0, -1.0));
        // d at π − δ from w = ẑ, its chord |w + d| = 2·sin(δ/2) the
        // levered chord over the arm.
        let at = |levered: f64| {
            let delta = 2.0 * (levered / ARM / 2.0).asin();
            unit(Vec3::new(delta.sin(), 0.0, -delta.cos()))
        };
        assert_eq!(
            onto(world, -UnitVec3::exact_z()).err(),
            Some(TurnError::Opposed),
            "the exact pole refuses"
        );
        assert_eq!(
            onto(world, at(0.25 * b.zero())).err(),
            Some(TurnError::Opposed),
            "inside the coincidence threshold the direction is the pole"
        );
        assert!(
            matches!(
                onto(world, at(0.5 * (b.zero() + b.escalate()))),
                Err(TurnError::Undecided(_))
            ),
            "between the thresholds the turn cannot be decided"
        );
        assert!(
            onto(world, at(4.0 * b.escalate())).is_ok(),
            "past the escalation threshold the frame builds"
        );
        let flipped = RigidMotion::turned(world.origin(), UnitVec3::exact_x(), Turns::quarters(2));
        assert!(
            onto(flipped, -UnitVec3::exact_z()).is_ok(),
            "the recourse, a written frame whose w is −ẑ, builds at the pole"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod construction_mint_rows {
    use super::tests::{SITE, band};
    use super::*;

    fn unit(v: Vec3<f64>) -> UnitVec3<f64> {
        UnitVec3::new(v, SITE, band()).unwrap()
    }

    /// A deterministic draw on `[-1, 1)`.
    struct Draw(u64);

    impl Draw {
        fn next(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let bits = (self.0 >> 11) as f64;
            bits / (1u64 << 52) as f64 - 1.0
        }

        fn direction(&mut self) -> UnitVec3<f64> {
            loop {
                let v = Vec3::new(self.next(), self.next(), self.next());
                if v.norm() > 0.1 {
                    return unit(v);
                }
            }
        }
    }

    /// `v` moved `k` ulps in each coordinate, toward `sign`'s side.
    fn nudged(v: Vec3<f64>, k: u32, sign: f64) -> Vec3<f64> {
        let step = |x: f64| {
            let mut y = x;
            for _ in 0..k {
                y = if sign > 0.0 {
                    y.next_up()
                } else {
                    y.next_down()
                };
            }
            y
        };
        Vec3::new(step(v.x), step(v.y), step(v.z))
    }

    /// The `f64` door admits `m`: each of its seven margins within the
    /// rounding its own arithmetic carries.
    #[track_caller]
    fn within_rounding(m: RigidMotion<f64>, what: &str) {
        RigidMotion::check_rigid(&m.to_affine())
            .unwrap_or_else(|e| panic!("{what}: the f64 door refuses the mint: {e}"));
    }

    /// The least turn's arithmetic alone ([`least_turn_linear`]), past its
    /// decisions, so these rows read how it rounds at every input,
    /// however near the pole: refused typed where a column is not finite
    /// (at the exact pole).
    fn least(from: UnitVec3<f64>, to: UnitVec3<f64>) -> Result<RigidMotion<f64>, RigidMotionError> {
        let (a, b) = (from.get(), to.get());
        let h = a + b;
        let l = least_turn_linear(h.dot(h) / 2.0, a.cross(h));
        for column in [l.c0, l.c1, l.c2] {
            finite(at(column), MotionPart::Linear)?;
        }
        Ok(RigidMotion::from_linear(l, Point3::origin()))
    }

    /// The near-opposed pair at `δ` short of opposed, `a` drawn and `b`
    /// turned off `−a` by `δ` across a drawn direction.
    fn near_opposed(d: &mut Draw, delta: f64) -> (UnitVec3<f64>, UnitVec3<f64>) {
        let a = d.direction();
        let across = loop {
            let p = d.direction().get();
            let r = p - a.get() * a.get().dot(p);
            if r.norm() > 0.1 {
                break unit(r);
            }
        };
        (a, unit(-a.get() * delta.cos() + across.get() * delta.sin()))
    }

    /// `S·a` by the direct spelling `k = a × b` the turn takes where `c`
    /// reads non-negative, at every `c`: the old near-opposed arm, which
    /// the row below shows misses by `u/δ`.
    fn direct_carry(a: Vec3<f64>, b: Vec3<f64>) -> Vec3<f64> {
        let (k, c) = (a.cross(b), a.dot(b));
        let one_plus_c = if c < 0.0 {
            k.dot(k) / (1.0 - c)
        } else {
            1.0 + c
        };
        a * c + k.cross(a) + k * (k.dot(a) / one_plus_c)
    }

    /// **Near opposed, the least turn carries `a` onto `b` within a few
    /// `u` at every `δ`**, `δ` the angle short of opposed. Over 2000
    /// drawn pairs at each `δ` from `10⁻¹` to `10⁻⁹`, `|S·a − b|` is at
    /// most `MISS_ULPS · u`: `k = a × (a + b)` carries a rounding relative
    /// to its own length (the difference `S·a − b` of nearly equal
    /// coordinates is exact, so the `f64` reading is the miss).
    ///
    /// *Breaks if* the near-opposed turn's axis comes from a short `k`
    /// again: the direct `k = a × b` misses by about `0.6·u/δ`, past the
    /// bound at every `δ` from `10⁻²` down (`5·10⁸ u` at `10⁻⁹`); at
    /// `10⁻¹` it reads about `5u`, inside it, so the guard is the smaller
    /// `δ`. The row also prints and checks the direct spelling's miss on
    /// a test-local copy of that arithmetic (`direct_carry`), as an
    /// illustration of the difference the spelling makes, not a guard on
    /// the mint.
    #[test]
    fn the_least_turn_carries_from_onto_to_within_a_few_ulps_near_opposed() {
        // Measured worst over these draws, against an exact rational
        // oracle as well as here: under 3.
        const MISS_ULPS: f64 = 6.0;
        let u = f64::EPSILON;
        let mut d = Draw(0x9e37_79b9_7f4a_7c15);
        for k in 1..=9 {
            let delta = 10f64.powi(-k);
            let (mut worst, mut direct) = (0.0_f64, 0.0_f64);
            for _ in 0..2000 {
                let (a, b) = near_opposed(&mut d, delta);
                let Ok(turn) = least(a, b) else { continue };
                worst = worst.max((turn.turn(a).get() - b.get()).norm());
                direct = direct.max((direct_carry(a.get(), b.get()) - b.get()).norm());
            }
            eprintln!(
                "δ = 1e-{k}: worst miss {:.2} u, the direct a × b's {:.3e} u",
                worst / u,
                direct / u
            );
            assert!(
                worst <= MISS_ULPS * u,
                "δ = 1e-{k}: a lands {worst:e} off b, past {MISS_ULPS} u"
            );
            if k >= 3 {
                assert!(
                    direct > 0.1 * u / delta,
                    "δ = 1e-{k}: the direct spelling misses by only {direct:e}, so the row no \
                     longer tells the spellings apart"
                );
            }
        }
    }

    /// **Where `c` reads non-negative the mint is the direct spelling's
    /// nearest rotation, bit for bit**: `k = a × b`, `1 + c`, the Rodrigues
    /// columns ([`stepped`] of them), over
    /// 4000 drawn pairs at `c ≥ 0`, through [`RigidMotion::least_turn`]
    /// itself (over the session box's lever, which admits every such pair:
    /// its chord is at least `√2`). So the near-opposed spelling moves no
    /// bit of a turn in the near hemisphere. *Breaks if* the mint's branch
    /// takes the quaternion where `c` reads non-negative.
    #[test]
    fn the_least_turn_in_the_near_hemisphere_keeps_the_direct_bits() {
        let mut d = Draw(0x2545_f491_4f6c_dd1d);
        let mut seen = 0;
        while seen < 4000 {
            let (ua, ub) = (d.direction(), d.direction());
            let (a, b) = (ua.get(), ub.get());
            let (k, c) = (a.cross(b), a.dot(b));
            if c < 0.0 {
                continue;
            }
            seen += 1;
            let col = |v: Vec3<f64>| v + k.cross(v) + k.cross(k.cross(v)) / (1.0 + c);
            let want = Mat3::from_cols(
                col(Vec3::unit_x()),
                col(Vec3::unit_y()),
                col(Vec3::unit_z()),
            );
            let got = RigidMotion::least_turn(
                ua,
                ub,
                Point3::origin(),
                Lever::session_box(),
                SITE,
                band(),
                Tol::witness(),
            )
            .expect("a near-hemisphere pair builds")
            .linear();
            let want = stepped(want);
            for (g, w) in [(got.c0, want.c0), (got.c1, want.c1), (got.c2, want.c2)] {
                assert_eq!(
                    [g.x.to_bits(), g.y.to_bits(), g.z.to_bits()],
                    [w.x.to_bits(), w.y.to_bits(), w.z.to_bits()],
                    "a = {a:?}, b = {b:?}: the near-hemisphere turn moved a bit"
                );
            }
        }
    }

    /// **Every construction mint is rigid within rounding at every
    /// input**, by the `f64` door's own rule (`16u·t` of each margin's
    /// term bound): over 4000 directions drawn on the sphere, the
    /// coordinate axes and their opposites, and directions a few ulps
    /// off them, the aimed frame (its divisor `1 ± c` at least one by
    /// its branch); the least turn between drawn pairs, between pairs a
    /// few ulps from agreeing and a few ulps from opposed (`c → ±1`); a
    /// least turn spun, its axes signed and permuted, and products and
    /// inverses of all of them. The door admits every one with its bits
    /// kept. A pair exactly opposed, or a few ulps from it with `|a + b|²`
    /// underflowing, has no least turn, and its arithmetic refuses typed —
    /// never a turn off rigid. (The decided mint refuses
    /// far sooner, at its pole verdict and its conditioning; these rows
    /// read the arithmetic past them.)
    ///
    /// *Breaks if* a mint's arithmetic amplifies rounding anywhere on
    /// the sphere: a divisor allowed toward zero, or a form whose
    /// columns drift off orthonormal by more than their own rounding.
    #[test]
    fn every_construction_mint_is_rigid_within_rounding_on_the_whole_sphere() {
        let mut d = Draw(0x2545_f491_4f6c_dd1d);
        let mut directions: Vec<UnitVec3<f64>> = (0..4000).map(|_| d.direction()).collect();
        for e in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()] {
            for s in [1.0, -1.0] {
                directions.push(unit(e * s));
                for k in [1, 2, 5] {
                    for side in [1.0, -1.0] {
                        directions.push(unit(nudged(e * s, k, side)));
                    }
                }
            }
        }
        let origin = Point3::new(0.3, -1.25, 2.0);
        let (mut checked, mut refused) = (0, 0);
        for (i, &a) in directions.iter().enumerate() {
            let aimed = RigidMotion::aimed(origin, a).unwrap();
            within_rounding(aimed, &format!("aimed along direction {i}"));
            let b = directions[(i * 7 + 3) % directions.len()];
            let pairs = [
                (b, "a drawn pair"),
                (unit(nudged(a.get(), 3, 1.0)), "a pair ulps from agreeing"),
                (unit(nudged(-a.get(), 2, -1.0)), "a pair ulps from opposed"),
                (unit(-a.get() + b.get() * 1e-9), "a pair 1e-9 from opposed"),
            ];
            for (to, what) in pairs {
                let what = format!("{what} at direction {i}");
                let turn = match least(a, to) {
                    Ok(turn) => turn,
                    // Opposed, or ulps from it, `|a + b|²` underflows:
                    // the quaternion's norm is zero, no turn, refused
                    // typed, never a non-rigid one.
                    Err(RigidMotionError::NonFinite(MotionPart::Linear))
                        if (a.get() + to.get()).norm_squared() < f64::MIN_POSITIVE =>
                    {
                        refused += 1;
                        continue;
                    }
                    Err(e) => panic!("{what}: no least turn: {e}"),
                };
                within_rounding(turn, &format!("{what}: the least turn"));
                let spun = turn
                    .spun_about(b, Angle::radians(0.7 + i as f64 * 1e-3))
                    .unwrap();
                within_rounding(spun, &format!("{what}: spun"));
                let signed = turn.with_signed_axes((2, true), (0, false)).unwrap();
                within_rounding(signed, &format!("{what}: signed axes"));
                let product = aimed.compose(spun.inverse().unwrap()).unwrap();
                within_rounding(product, &format!("{what}: a product"));
                let raw = (to.get() - a.get() * 0.5) * (1.0 + i as f64);
                if raw.norm() > 1e-6 {
                    let about =
                        RigidMotion::rotation_about_normalized_axis(origin, raw, 2.3).unwrap();
                    within_rounding(about, &format!("{what}: about a raw axis"));
                }
                checked += 1;
            }
        }
        assert!(
            checked > 15_000,
            "the rows ran: {checked} built, {refused} refused at the pole"
        );
        eprintln!("{checked} turns built and rigid within rounding, {refused} refused at the pole");
        let a = unit(Vec3::new(0.36, -0.48, 0.8));
        assert!(
            matches!(
                least(a, -a),
                Err(RigidMotionError::NonFinite(MotionPart::Linear))
            ),
            "an exactly opposed pair has no least turn, and refuses typed"
        );
    }
}

/// **The least turn's two spellings, measured** (fork 270's Decision 3,
/// by W1): the quaternion matrix over `n²` ([`least_turn_linear`]) and
/// the Rodrigues form `S·v = v + k × v + k × (k × v)/(1 + c)` with
/// `k = a × (a + b)` and `1 + c = |k|²/(1 − c)` where `c` reads negative.
/// Prints, per pair class and box width, each form's widest entry at
/// `Interval` and the `f64` landing and rigidity defects. A measurement,
/// not a guard.
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_precision_loss
)]
mod least_turn_spelling_probe {
    use super::*;
    use crate::interval::Interval;
    use crate::test_support::RawEnds as _;

    fn rodrigues<T: Decide>(a: Vec3<T>, b: Vec3<T>) -> Mat3<T> {
        let c = a.dot(b);
        let one = T::one();
        let k = if reads_negative(c) {
            a.cross(a + b)
        } else {
            a.cross(b)
        };
        let opc = if reads_negative(c) {
            k.dot(k) / (one - c)
        } else {
            one + c
        };
        let ap = |v: Vec3<T>| v + k.cross(v) + k.cross(k.cross(v)) / opc;
        Mat3::from_cols(ap(Vec3::unit_x()), ap(Vec3::unit_y()), ap(Vec3::unit_z()))
    }

    fn hybrid<T: Decide>(a: Vec3<T>, b: Vec3<T>) -> Mat3<T> {
        if reads_negative(a.dot(b)) {
            quaternion(a, b)
        } else {
            rodrigues(a, b)
        }
    }

    fn quaternion<T: Decide>(a: Vec3<T>, b: Vec3<T>) -> Mat3<T> {
        let h = a + b;
        least_turn_linear(h.dot(h) / (T::one() + T::one()), a.cross(h))
    }

    struct Draw(u64);
    impl Draw {
        fn next(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 11) as f64 / (1u64 << 52) as f64 - 1.0
        }
        fn dir(&mut self) -> Vec3<f64> {
            loop {
                let v = Vec3::new(self.next(), self.next(), self.next());
                if v.norm() > 0.1 {
                    return v / v.norm();
                }
            }
        }
    }

    fn entries<T: Real>(m: Mat3<T>) -> [T; 9] {
        [
            m.c0.x, m.c0.y, m.c0.z, m.c1.x, m.c1.y, m.c1.z, m.c2.x, m.c2.y, m.c2.z,
        ]
    }

    fn boxed(v: Vec3<f64>, w: f64) -> Vec3<Interval> {
        let b = |x: f64| {
            if w == 0.0 {
                Interval::from_f64(x)
            } else {
                Interval::from_bounds(x - w, x + w)
            }
        };
        Vec3::new(b(v.x), b(v.y), b(v.z))
    }

    fn widest(m: Mat3<Interval>) -> f64 {
        entries(m)
            .iter()
            .map(|e| e.hi() - e.lo())
            .fold(0.0, f64::max)
    }

    fn defects(m: Mat3<f64>, a: Vec3<f64>, b: Vec3<f64>) -> (f64, f64) {
        let land = (m * a - b).norm();
        let (c0, c1, c2) = (m.c0, m.c1, m.c2);
        let rig = [
            c0.dot(c0) - 1.0,
            c1.dot(c1) - 1.0,
            c2.dot(c2) - 1.0,
            c0.dot(c1),
            c1.dot(c2),
            c0.dot(c2),
        ]
        .into_iter()
        .fold(0.0_f64, |m, x| m.max(x.abs()));
        (land, rig)
    }

    #[test]
    fn the_mint_spells_each_class_by_its_narrower_form() {
        let u = f64::EPSILON;
        let mut d = Draw(0x51_7cc1_b727_220a);
        let classes: [(&str, Option<f64>); 7] = [
            ("generic", None),
            ("delta 1e-1", Some(1e-1)),
            ("delta 1e-2", Some(1e-2)),
            ("delta 1e-3", Some(1e-3)),
            ("delta 1e-4", Some(1e-4)),
            ("delta 1e-6", Some(1e-6)),
            ("delta 1e-7", Some(1e-7)),
        ];
        for (label, delta) in classes {
            let pairs: Vec<(Vec3<f64>, Vec3<f64>)> = (0..400)
                .map(|_| {
                    let a = d.dir();
                    let b = match delta {
                        None => d.dir(),
                        Some(delta) => {
                            let across = loop {
                                let p = d.dir();
                                let r = p - a * a.dot(p);
                                if r.norm() > 0.1 {
                                    break r / r.norm();
                                }
                            };
                            let b = -a * delta.cos() + across * delta.sin();
                            b / b.norm()
                        }
                    };
                    (a, b)
                })
                .collect();
            let (mut lq, mut lr, mut rq, mut rr) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
            for &(a, b) in &pairs {
                let (l, r) = defects(quaternion(a, b), a, b);
                lq = lq.max(l);
                rq = rq.max(r);
                let (l, r) = defects(rodrigues(a, b), a, b);
                lr = lr.max(l);
                rr = rr.max(r);
            }
            eprintln!(
                "{label:11} f64: landing quat {:.2}u rod {:.2}u; rigidity quat {:.2}u rod {:.2}u",
                lq / u,
                lr / u,
                rq / u,
                rr / u
            );
            for w in [0.0, 1e-15, 1e-12, 1e-9] {
                let (mut wq, mut wr, mut q_wider, mut r_wider) = (0.0_f64, 0.0_f64, 0, 0);
                let (mut wh, mut h_worse) = (0.0_f64, 0);
                for &(a, b) in &pairs {
                    let (ai, bi) = (boxed(a, w), boxed(b, w));
                    let (x, y) = (widest(quaternion(ai, bi)), widest(rodrigues(ai, bi)));
                    let z = widest(hybrid(ai, bi));
                    wh = wh.max(z);
                    if z > x.min(y) * 1.01 {
                        h_worse += 1;
                    }
                    wq = wq.max(x);
                    wr = wr.max(y);
                    if x > y * 1.01 {
                        q_wider += 1;
                    } else if y > x * 1.01 {
                        r_wider += 1;
                    }
                }
                eprintln!(
                    "{label:11} box ±{w:e}: widest entry quat {wq:.3e} rod {wr:.3e}; quat wider on {q_wider}, rod wider on {r_wider} of {}; hybrid {wh:.3e}, wider than the narrower on {h_worse}",
                    pairs.len()
                );
                // The guard: what the mint's doc says of these draws.
                match delta {
                    Some(_) => {
                        assert!(
                            h_worse == q_wider && wh.to_bits() == wq.to_bits(),
                            "{label} ±{w:e}: near opposed the mint is the quaternion"
                        );
                        assert!(
                            r_wider >= 365,
                            "{label} ±{w:e}: the quaternion is the narrower near opposed \
                             ({r_wider} of 400)"
                        );
                    }
                    None => {
                        assert!(
                            q_wider > r_wider,
                            "{label} ±{w:e}: Rodrigues is the narrower on most generic pairs \
                             ({q_wider} against {r_wider})"
                        );
                        let most = if w == 0.0 {
                            9
                        } else if w < 1e-12 {
                            2
                        } else {
                            3
                        };
                        assert!(
                            h_worse <= most,
                            "{label} ±{w:e}: the mint is wider than the narrower on {h_worse} \
                             of 400 generic pairs, past the {most} its doc states"
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_precision_loss
)]
mod mint_rows {
    //! **Every mint stores a rotation to a few rounding units**
    //! ([module docs](super), "The mint invariant"): each `f64` mint's
    //! stored columns, all three, against the polar factor of themselves
    //! ([`crate::test_support::polar_distances`], read exactly and
    //! independently of any bound), over a counterexample search.
    use super::tests::{SITE, band};
    use super::*;
    use crate::Bounds as _;
    use test_utils::fuzz;

    /// `MINT_UNITS` in metres of a unit axis.
    fn bound() -> f64 {
        f64::from(super::MINT_UNITS) * crate::UNIT_ROUNDOFF
    }

    /// The farthest of a frame's three columns from its polar factor's,
    /// in units of roundoff (`v` included: the frame stores it).
    fn units(m: &RigidMotion<f64>) -> f64 {
        let [u, v, w] = crate::test_support::polar_distances(m);
        u.max(v).max(w) / crate::UNIT_ROUNDOFF
    }

    fn vec(rng: &mut fuzz::Rng, reach: f64) -> Vec3<f64> {
        Vec3::new(
            rng.range(-reach, reach),
            rng.range(-reach, reach),
            rng.range(-reach, reach),
        )
    }

    /// A direction drawn off the sphere, or, one draw in four, within
    /// `10⁻³` of an axis or of the aim pole, where the mints divide by the
    /// least.
    fn unit(rng: &mut fuzz::Rng) -> UnitVec3<f64> {
        loop {
            let v = if rng.below(4) == 0 {
                let mut v = vec(rng, 1e-3);
                let k = rng.below(3);
                let sign = if rng.below(2) == 0 { 1.0 } else { -1.0 };
                match k {
                    0 => v.x = sign,
                    1 => v.y = sign,
                    _ => v.z = sign,
                }
                v
            } else {
                vec(rng, 1.0)
            };
            if v.norm() > 1e-2 {
                return UnitVec3::new(v, SITE, band()).unwrap();
            }
        }
    }

    fn point(rng: &mut fuzz::Rng) -> Point3<f64> {
        Point3::origin() + vec(rng, 100.0)
    }

    fn turn(rng: &mut fuzz::Rng) -> RigidMotion<f64> {
        RigidMotion::rotation_about_axis(point(rng), unit(rng), rng.range(-7.0, 7.0)).unwrap()
    }

    /// **Each mint, over its inputs drawn at random, stores axes within
    /// the mint invariant's bound of their polar factor.** One draw per
    /// mint per round; the worst of each is printed. Red where a mint
    /// stores a stated pair without squaring it, or a product as computed.
    #[test]
    fn every_mint_stores_a_rotation_within_its_bound() {
        let mut rng = fuzz::start("rigid_motion::mint_rows::every_mint");
        let mut worst: Vec<(&'static str, f64)> = Vec::new();
        let mut note = |name: &'static str, m: &RigidMotion<f64>| {
            let got = units(m);
            match worst.iter_mut().find(|(n, _)| *n == name) {
                Some(w) => w.1 = w.1.max(got),
                None => worst.push((name, got)),
            }
            assert!(
                got * crate::UNIT_ROUNDOFF <= bound(),
                "{name}: {got:.2}u off its rotation, past {}u: {m:?}; {}",
                super::MINT_UNITS,
                fuzz::replay()
            );
        };
        for _ in 0..fuzz::scaled(400) {
            let (a, b, o) = (unit(&mut rng), unit(&mut rng), point(&mut rng));
            let angle = rng.range(-7.0, 7.0);
            let raw = (vec(&mut rng, 10.0), vec(&mut rng, 10.0));
            note("rotation", &RigidMotion::rotation(a, angle).unwrap());
            note(
                "rotation_by",
                &RigidMotion::rotation_by(a, Angle::radians(angle)).unwrap(),
            );
            let den = 1 + rng.below(24) as u64;
            let num = rng.below(48) as i64 - 24;
            let turns = Turns::new(num, den).unwrap();
            note(
                "rotation_by(turns)",
                &RigidMotion::rotation_by(a, Angle::from_turns(turns)).unwrap(),
            );
            note("turned", &RigidMotion::turned(o, a, turns));
            note(
                "rotation_then_translation",
                &RigidMotion::rotation_then_translation(a, angle, o - Point3::origin()).unwrap(),
            );
            note(
                "rotation_about_axis",
                &RigidMotion::rotation_about_axis(o, a, angle).unwrap(),
            );
            note(
                "rotation_about_axis_by",
                &RigidMotion::rotation_about_axis_by(o, a, Angle::radians(angle)).unwrap(),
            );
            note(
                "rotation_about_normalized_axis",
                &RigidMotion::rotation_about_normalized_axis(o, raw.0, angle).unwrap(),
            );
            note("squared", &RigidMotion::squared(o, raw.0, raw.1));
            note("squared_about", &RigidMotion::squared_about(o, a, raw.1));
            note(
                "squared_about_stated",
                &RigidMotion::squared_about_stated(o, a, raw.1),
            );
            note("aimed", &RigidMotion::aimed(o, a).unwrap());
            if let Ok(m) = RigidMotion::gram_schmidt(o, raw.0, raw.1, SITE, band()) {
                note("gram_schmidt", &m);
            }
            if let Ok(m) = RigidMotion::from_aim_and_reference(o, a, raw.1, SITE, band()) {
                note("from_aim_and_reference", &m);
            }
            if let Ok(m) = RigidMotion::from_axis_and_reference(o, raw.0, raw.1, SITE, band()) {
                note("from_axis_and_reference", &m);
            }
            let arm = crate::predicate::Lever::session_box();
            // The selected least turn is this mint's one body, conditioning apart.
            if let Ok(m) = RigidMotion::least_turn(a, b, o, arm, SITE, band(), Tol::witness()) {
                note("least_turn", &m);
            }
            let (f, g) = (turn(&mut rng), turn(&mut rng));
            if let Ok(m) = f.turned_onto(b, arm, SITE, band(), Tol::witness()) {
                note("turned_onto", &m);
            }
            note("compose", &f.compose(g).unwrap());
            note("inverse", &f.inverse().unwrap());
            note(
                "relative",
                &RigidMotion::relative(Some(&f), Some(&g)).unwrap().unwrap(),
            );
            note("carried_by", &f.carried_by(g));
            let mirror = Reflection::across_unit(o, b);
            note("reflected_by", &f.reflected_by(&mirror, Negated::V));
            note(
                "spun_about",
                &f.spun_about(b, Angle::radians(angle)).unwrap(),
            );
            note("spun_toward", &f.spun_toward(Vec2::new(raw.0.x, raw.0.y)));
            note(
                "spun_onto",
                &f.spun_onto(UnitVec2::normalized(Vec2::new(raw.1.y, raw.1.z))),
            );
            note(
                "check_rigid",
                &RigidMotion::check_rigid(&f.to_affine()).unwrap(),
            );
            // The signed permutations store `f`'s own entries.
            for (name, m) in [
                ("reversed", f.reversed()),
                ("reversed_as_difference", f.reversed_as_difference()),
                ("rolled", f.rolled()),
                ("quarter_turned", f.quarter_turned()),
                ("half_turned", f.half_turned()),
                (
                    "with_signed_axes",
                    f.with_signed_axes((2, true), (0, false)).unwrap(),
                ),
                ("select_le_zero", RigidMotion::select_le_zero(angle, f, g)),
                ("translated", f.translated(raw.0).unwrap()),
                ("standing_at", f.standing_at(o).unwrap()),
                ("turn_alone", f.turn_alone()),
                ("fixture_at", f.fixture_at(|x| x)),
            ] {
                note(name, &m);
            }
        }
        for (name, w) in &worst {
            println!("{name}: worst {w:.2}u");
        }
    }

    /// **The squaring mints store a rotation at every width of the pair**:
    /// a reference at angle `10⁻ᵏ` off the axis, `k` from 1 to 15 (past
    /// the narrowest pair a decided mint admits at the witness band), at
    /// lengths `10⁻¹` to `10`. Red where a seam is squared as `u − a(a·u)`,
    /// whose defect is about `u/width`: 1,900u at width `10⁻³`.
    #[test]
    fn the_squaring_mints_store_a_rotation_at_every_width() {
        let mut rng = fuzz::start("rigid_motion::mint_rows::widths");
        for k in 1..=15 {
            let width = 10f64.powi(-k);
            let mut worst = 0.0_f64;
            for _ in 0..fuzz::scaled(24) {
                let a = unit(&mut rng);
                let across = square_part(a.get(), vec(&mut rng, 1.0));
                if across.norm() < 1e-3 {
                    continue;
                }
                let across = across / across.norm();
                let length = rng.log_uniform(0.1, 10.0);
                let reference = (a.get() * (1.0 - width * width).sqrt() + across * width) * length;
                let o = point(&mut rng);
                let mut minted = vec![
                    (
                        "squared",
                        RigidMotion::squared(o, a.get() * length, reference),
                    ),
                    ("squared_about", RigidMotion::squared_about(o, a, reference)),
                    (
                        "squared_about_stated",
                        RigidMotion::squared_about_stated(o, a, reference),
                    ),
                ];
                for (name, m) in [
                    (
                        "gram_schmidt",
                        RigidMotion::gram_schmidt(o, a.get(), reference, SITE, band()),
                    ),
                    (
                        "from_aim_and_reference",
                        RigidMotion::from_aim_and_reference(o, a, reference, SITE, band()),
                    ),
                    (
                        "from_axis_and_reference",
                        RigidMotion::from_axis_and_reference(o, a.get(), reference, SITE, band()),
                    ),
                ] {
                    if let Ok(m) = m {
                        minted.push((name, m));
                    }
                }
                for (name, m) in minted {
                    let got = units(&m);
                    worst = worst.max(got);
                    assert!(
                        got * crate::UNIT_ROUNDOFF <= bound(),
                        "{name} at width {width:e}: {got:.2}u off its rotation, past {}u; {}",
                        super::MINT_UNITS,
                        fuzz::replay()
                    );
                }
            }
            println!("width {width:e}: worst {worst:.2}u");
        }
    }

    /// How far `v`'s squared length stands off one, in units of roundoff.
    fn off_unit(v: Vec3<f64>) -> f64 {
        let v = v.to_array();
        let mut e = crate::exact::Expansion::dot(v, v);
        e.add(-1.0);
        e.compressed().estimate().abs() / crate::UNIT_ROUNDOFF
    }

    /// **A squared frame's `v` is a cross product over its length**: its
    /// squared length stands within 5 units of roundoff of one, as a
    /// divided vector's does. The cross product of two rounded units need
    /// not, and is within the mint invariant's bound all the same, so the
    /// bound alone does not hold the division. Red with `v` stored as the
    /// cross product; some drawn cross product is past the line, or the
    /// row says nothing.
    #[test]
    fn a_squared_frames_v_is_a_cross_product_over_its_length() {
        let mut rng = fuzz::start("rigid_motion::mint_rows::squared_v");
        let mut undivided = 0.0_f64;
        for _ in 0..fuzz::scaled(5_000) {
            let (o, a, seam) = (point(&mut rng), unit(&mut rng), vec(&mut rng, 10.0));
            for m in [
                RigidMotion::squared(o, a.get() * 3.0, seam),
                RigidMotion::squared_about(o, a, seam),
            ] {
                let off = off_unit(m.v().get());
                assert!(
                    off <= 5.0,
                    "{off:.2}u off a unit: {m:?}; {}",
                    fuzz::replay()
                );
                let product = UnitVec3::cross_of_orthonormal(m.w(), m.u());
                undivided = undivided.max(off_unit(product.get()));
            }
        }
        assert!(
            undivided > 5.0,
            "every drawn cross product is a unit already"
        );
    }

    /// **A chain of compositions stays within the mint invariant at every
    /// depth**: 12 chains of 10,000 random turns, each product
    /// [`RigidMotion::compose`]'s and, on alternate chains,
    /// [`RigidMotion::carried_by`]'s. Each is taken to its nearest rotation
    /// ([`stepped`]), so no depth drifts past the bound. Red where
    /// a product is stored as computed: the chain then drifts as the square
    /// root of its depth.
    #[test]
    fn a_chain_of_compositions_stays_within_the_bound() {
        let mut rng = fuzz::start("rigid_motion::mint_rows::chains");
        let mut worst = 0.0_f64;
        for chain in 0..12 {
            let mut m = turn(&mut rng);
            for depth in 0..10_000 {
                let t = turn(&mut rng);
                m = if chain % 2 == 0 {
                    t.compose(m).unwrap()
                } else {
                    m.carried_by(t)
                };
                if depth % 200 == 199 {
                    let got = units(&m);
                    worst = worst.max(got);
                    assert!(
                        got * crate::UNIT_ROUNDOFF <= bound(),
                        "chain {chain}, depth {depth}: {got:.2}u off its rotation, past {}u; {}",
                        super::MINT_UNITS,
                        fuzz::replay()
                    );
                }
            }
        }
        println!("chains: worst {worst:.2}u");
    }

    /// **A chain of turns about the world's own axes stays within the mint
    /// invariant**: such a turn has entries that are `0` and `1` and is no
    /// permutation of the axes, so every product with one is stepped. Red
    /// where a product is stored as computed, and where one such entry is
    /// taken for a whole signed permutation ([`permutes_axes`]).
    #[test]
    fn a_chain_of_turns_about_the_world_axes_stays_within_the_bound() {
        let mut rng = fuzz::start("rigid_motion::mint_rows::world_axis_chain");
        let mut worst = 0.0_f64;
        for _ in 0..4 {
            let mut m = turn(&mut rng);
            for depth in 0..1_000 {
                let axis = [
                    UnitVec3::exact_x(),
                    UnitVec3::exact_y(),
                    UnitVec3::exact_z(),
                ][depth % 3];
                let spin = RigidMotion::rotation(axis, rng.range(-7.0, 7.0)).unwrap();
                m = if depth % 2 == 0 {
                    m.compose(spin).unwrap()
                } else {
                    m.carried_by(spin)
                };
                if depth % 100 == 99 {
                    worst = worst.max(units(&m));
                }
            }
        }
        println!("world-axis chains: worst {worst:.2}u");
        assert!(
            worst * crate::UNIT_ROUNDOFF <= bound(),
            "a chain of turns about the world axes stands {worst:.2}u off its rotation; {}",
            fuzz::replay()
        );
    }

    /// **One turn repeated a hundred times keeps a point a kilometre out
    /// where it was**: over drawn axes and angles, the image of a point
    /// 1 km from the axis's anchor under the turn composed onto itself, and
    /// the origin of a frame the turn carries from there, each hold that
    /// distance to within `2e-11` m. Red with the turn stored as computed,
    /// which every use of it then adds up.
    #[test]
    fn a_turn_repeated_a_hundred_times_keeps_a_far_points_distance() {
        let mut rng = fuzz::start("rigid_motion::mint_rows::repeated_turn");
        let mut worst = 0.0_f64;
        for _ in 0..fuzz::scaled(400) {
            let turn = RigidMotion::rotation(unit(&mut rng), rng.range(-7.0, 7.0)).unwrap();
            let start = Point3::origin() + unit(&mut rng).get() * 1e3;
            let mut frame = RigidMotion::world_at(start).unwrap();
            let mut turned = RigidMotion::identity();
            for _ in 0..100 {
                frame = frame.carried_by(turn);
                turned = turn.compose(turned).unwrap();
            }
            let out = |p: Point3<f64>| (p - Point3::origin()).norm();
            for p in [frame.origin(), turned.transform_point(start)] {
                worst = worst.max((out(p) - out(start)).abs());
            }
        }
        println!("repeated turn: worst {worst:.2e} m");
        assert!(worst <= 2e-11, "{worst:e} m off; {}", fuzz::replay());
    }

    /// **A motion composed onto a translation keeps its axes bit for bit,
    /// and so does one permuted and signed by a written quarter turn,
    /// composed, carried or spun**: a
    /// factor whose nine entries are `0` and `±1` leaves the other's
    /// entries as they are. The drawn frames' own steps move bits
    /// (`moved` below), so the row reaches the case. Red with the step
    /// taken on every product.
    #[test]
    fn an_exact_factor_keeps_the_other_ones_bits() {
        let mut rng = fuzz::start("rigid_motion::mint_rows::exact_factor");
        let axes = |m: &RigidMotion<f64>| [m.u(), m.v(), m.w()].map(UnitVec3::get);
        let about_x = |v: Vec3<f64>| Vec3::new(v.x, -v.z, v.y);
        let mut moved = 0usize;
        for _ in 0..fuzz::scaled(400) {
            let f = turn(&mut rng);
            let shift = RigidMotion::translation(vec(&mut rng, 10.0)).unwrap();
            let quarter = RigidMotion::turned(
                point(&mut rng),
                UnitVec3::exact_x(),
                Turns::new(1, 4).unwrap(),
            );
            let [u, v, w] = axes(&f);
            for (what, got, want) in [
                ("onto a translation", shift.compose(f).unwrap(), [u, v, w]),
                ("a translation first", f.compose(shift).unwrap(), [u, v, w]),
                ("carried by one", f.carried_by(shift), [u, v, w]),
                (
                    "a quarter turn first",
                    f.compose(quarter).unwrap(),
                    [u, w, -v],
                ),
                (
                    "carried by a quarter turn",
                    f.carried_by(quarter),
                    [u, v, w].map(about_x),
                ),
                (
                    "spun a quarter turn",
                    f.spun_about(
                        UnitVec3::exact_x(),
                        Angle::from_turns(Turns::new(1, 4).unwrap()),
                    )
                    .unwrap(),
                    [u, v, w].map(about_x),
                ),
            ] {
                for (a, b) in axes(&got).into_iter().zip(want) {
                    assert!(same_bits(a, b), "{what}: {a:?} for {b:?}");
                }
            }
            let m = f.linear();
            let n = stepped(m);
            moved += usize::from(!same_bits(m.c0, n.c0) || !same_bits(m.c2, n.c2));
        }
        assert!(moved > 0, "no drawn frame's step moves a bit");
    }

    /// **Negating a column negates that column of the nearest rotation and
    /// moves no other**, so two carriers stated one up to signs are one up
    /// to signs after a move. Drawn turns' raw products, each column
    /// negated in turn.
    #[test]
    fn the_nearest_rotation_commutes_with_a_columns_sign() {
        let mut rng = fuzz::start("rigid_motion::mint_rows::column_sign");
        for _ in 0..fuzz::scaled(400) {
            let m = turn(&mut rng).linear() * turn(&mut rng).linear();
            let cols = |m: Mat3<f64>| [m.c0, m.c1, m.c2];
            let want = cols(stepped(m));
            for k in 0..3 {
                let mut c = cols(m);
                c[k] = -c[k];
                let mut got = cols(stepped(Mat3::from_cols(c[0], c[1], c[2])));
                got[k] = -got[k];
                assert!(
                    got.iter().zip(want).all(|(g, w)| g.equals_exactly(w)),
                    "column {k}: {got:?} against {want:?}"
                );
            }
        }
    }

    /// **The decided mints admit written pairs, each within the bound**:
    /// the static witness the sweep's `Ok` arms lean on, so a door that
    /// refused every draw would not leave the sweep reading nothing.
    #[test]
    fn the_decided_mints_admit_written_pairs_within_the_bound() {
        let o = Point3::new(1.5, -2.0, 0.25);
        let pairs = [
            (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
            (Vec3::new(1.0, 2.0, 3.0), Vec3::new(-2.0, 1.0, 0.5)),
            (Vec3::new(0.3, -0.4, 0.866), Vec3::new(0.3, -0.4, 0.867)),
            (Vec3::new(1e3, -2e2, 7.0), Vec3::new(1e-3, 4e-3, -2e-3)),
        ];
        for (axis, reference) in pairs {
            let aim = UnitVec3::new(axis, SITE, band()).unwrap();
            for (name, m) in [
                (
                    "gram_schmidt",
                    RigidMotion::gram_schmidt(o, axis, reference, SITE, band()),
                ),
                (
                    "from_aim_and_reference",
                    RigidMotion::from_aim_and_reference(o, aim, reference, SITE, band()),
                ),
                (
                    "from_axis_and_reference",
                    RigidMotion::from_axis_and_reference(o, axis, reference, SITE, band()),
                ),
            ] {
                let m = m.unwrap_or_else(|e| panic!("{name} at {axis:?}, {reference:?}: {e:?}"));
                assert!(
                    units(&m) * crate::UNIT_ROUNDOFF <= bound(),
                    "{name} at {axis:?}, {reference:?}: {:.2}u",
                    units(&m)
                );
            }
        }
    }

    /// **Whatever a decided mint admits at the least band is a rotation**:
    /// a pair parallel in intent that its own rounding lets through is not
    /// stored as a seam along the axis. Red with the seam squared as
    /// `u − a(a·u)`, which admits `(1, 1, 1)` against itself with `u = −w`.
    #[test]
    fn what_the_least_band_admits_is_a_rotation() {
        let least = Band::least();
        let o = Point3::origin();
        let mut seen = 0;
        for a in [
            [1.0, 1.0, 1.0],
            [1.0, 1.0, 0.0],
            [0.1, 0.2, 0.3],
            [0.3, -0.4, 0.866],
            [
                0.267_261_241_912_424,
                0.534_522_483_824_849,
                0.801_783_725_737_273,
            ],
            [0.6, 0.0, 0.8],
        ] {
            let axis = Vec3::new(a[0], a[1], a[2]);
            for k in [1.0, 2.0, 3.0] {
                if let Ok(m) = RigidMotion::from_axis_and_reference(o, axis, axis * k, SITE, least)
                {
                    seen += 1;
                    let cos = m.u().get().dot(m.w().get()).abs();
                    assert!(cos < 1e-15, "{a:?} × {k}: u·w = {cos:e}");
                    assert!(units(&m) * crate::UNIT_ROUNDOFF <= bound(), "{a:?} × {k}");
                }
            }
        }
        assert!(seen > 0, "the fixtures admit none: the row reads nothing");
    }

    /// **At an enclosure the seam is squared as the difference**, bit for
    /// bit, over bracket axes and references: the choice `square_part`
    /// makes. Its reason is the frame it seams: the centred squaring of a
    /// sweep station's frame encloses `7.4e-14` wide with the cross form
    /// and under its `5e-14` floor with the difference
    /// (`sweep`'s `every_station_frame_is_minted_within_its_floor`),
    /// although on a bare bracket part the difference is the wider (a
    /// median 1.24 times, at half-widths `10⁻¹⁴` to `10⁻⁸`).
    #[test]
    fn at_an_enclosure_the_seam_is_squared_as_the_difference() {
        use crate::interval::Interval;
        use crate::test_support::RawEnds as _;
        let mut rng = fuzz::start("rigid_motion::mint_rows::enclosure_part");
        let ends =
            |v: Vec3<Interval>| [v.x, v.y, v.z].map(|c| (c.lo().to_bits(), c.hi().to_bits()));
        for _ in 0..fuzz::scaled(200) {
            let (a, x) = (unit(&mut rng).get(), vec(&mut rng, 1.0));
            let spread = rng.log_uniform(1e-14, 1e-8);
            let bracket = |v: Vec3<f64>| v.map(|c| Interval::from_bounds(c - spread, c + spread));
            let (ai, xi) = (bracket(a), bracket(x));
            assert_eq!(
                ends(square_part(ai, xi)),
                ends(xi - ai * ai.dot(xi)),
                "{}",
                fuzz::replay()
            );
        }
    }

    /// A rotation's stored columns jogged by up to `amp` units of
    /// roundoff per entry, as raw numbers the `f64` door reads: a file's
    /// frame, or an editor's placement, rounded at its source.
    fn jogged(d: &mut fuzz::Rng, amp: f64) -> Affine3<f64> {
        let unit = |d: &mut fuzz::Rng| loop {
            let v = Vec3::new(d.range(-1.0, 1.0), d.range(-1.0, 1.0), d.range(-1.0, 1.0));
            if v.norm() > 0.1 {
                break v;
            }
        };
        let (w, r) = (unit(d), unit(d));
        let base = RigidMotion::squared_about(Point3::origin(), UnitVec3::squared(w), r).linear();
        let mut jog = |c: Vec3<f64>| {
            c + Vec3::new(d.range(-1.0, 1.0), d.range(-1.0, 1.0), d.range(-1.0, 1.0))
                * (amp * crate::UNIT_ROUNDOFF)
        };
        Affine3::from_parts(
            Mat3::from_cols(jog(base.c0), jog(base.c1), jog(base.c2)),
            Vec3::zero(),
        )
    }

    /// **A frame the `f64` door admits at its edge is stored within the
    /// bound**: raw matrices jogged up to 36 u per entry, every one the
    /// door admits (its charge, the admission floor's `16u` of terms near
    /// 2, unchanged) is stored within `MINT_UNITS` of its rotation, all
    /// three columns. Red with such a frame stored as given, up to about 27
    /// u off.
    #[test]
    fn a_frame_the_door_admits_at_its_edge_is_stored_within_the_bound() {
        let mut admitted = 0;
        let mut worst = 0.0_f64;
        let mut rng = fuzz::start("rigid_motion::mint_rows::door_edge");
        for _ in 0..fuzz::scaled(20_000) {
            let d = &mut rng;
            let amp = d.range(0.0, 36.0);
            let Ok(m) = RigidMotion::check_rigid(&jogged(d, amp)) else {
                continue;
            };
            admitted += 1;
            worst = worst.max(units(&m));
        }
        println!("door edge: {admitted} admitted, worst {worst:.2}u");
        assert!(admitted > 1000, "the door admits jogged frames");
        assert!(
            worst <= f64::from(super::MINT_UNITS),
            "an admitted frame stored {worst:.2}u off its rotation, past {}u",
            super::MINT_UNITS
        );
    }

    /// **A walked frame keeps its bits, on `f64`, dual and form
    /// targets**: stored frames from the door, `gram_schmidt`, `point_at`
    /// and chains of compositions, walked between scalars of one kind
    /// (`walk_by`) to `f64` by the identity, to a dual whose derivative is
    /// half its value, and to a `Sym` form: each entry's value is the
    /// source's bit for bit and the dual's derivative channel is what `f`
    /// answered.
    #[test]
    fn a_walked_frame_keeps_its_bits_on_f64_dual_and_form_targets() {
        use crate::Dual;
        use crate::sym::Sym;
        let entries = |m: RigidMotion<f64>| {
            [m.u(), m.v(), m.w()].map(|a| {
                let c = a.get();
                [c.x, c.y, c.z]
            })
        };
        let mut rng = fuzz::start("rigid_motion::mint_rows::walk");
        let mut chain = RigidMotion::<f64>::world();
        for _ in 0..fuzz::scaled(2_000) {
            let d = &mut rng;
            let amp = d.range(0.0, 36.0);
            let (a, b) = (vec(d, 1.0), vec(d, 1.0));
            let mut frames = vec![];
            if let Ok(m) = RigidMotion::check_rigid(&jogged(d, amp)) {
                frames.push(m);
            }
            if let Ok(m) = RigidMotion::gram_schmidt(Point3::origin(), a, b, SITE, band()) {
                frames.push(m);
                chain = m.compose(chain).unwrap();
                frames.push(chain);
            }
            if let Ok(m) = crate::linalg::frame::point_at(
                Point3::origin(),
                Point3::origin() + a,
                b,
                Tol::witness(),
            ) {
                frames.push(m);
            }
            for m in frames {
                let want = entries(m);
                let same = m.walk_by(|x| x);
                assert_eq!(
                    entries(same).map(|c| c.map(f64::to_bits)),
                    want.map(|c| c.map(f64::to_bits)),
                    "f64: {m:?}"
                );
                let dual = m.walk_by(|x| Dual::<f64>::new(x, 0.5 * x));
                for (axis, w) in [dual.u(), dual.v(), dual.w()].iter().zip(want) {
                    let c = axis.get();
                    for (x, w) in [c.x, c.y, c.z].iter().zip(w) {
                        assert_eq!(x.value.to_bits(), w.to_bits(), "dual value: {m:?}");
                        assert_eq!(
                            x.deriv.to_bits(),
                            (0.5 * w).to_bits(),
                            "dual derivative: {m:?}"
                        );
                    }
                }
                let form = m.walk_by(<Sym<f64> as Real>::from_f64);
                for (axis, w) in [form.u(), form.v(), form.w()].iter().zip(want) {
                    let c = axis.get();
                    for (x, w) in [c.x, c.y, c.z].iter().zip(w) {
                        let (lo, hi) = x.told_reading().ends().unwrap();
                        assert!(
                            lo.to_bits() == w.to_bits() && hi.to_bits() == w.to_bits(),
                            "form value: {m:?}"
                        );
                    }
                }
            }
        }
    }

    /// **A scalar that carries `f64`'s value takes the correction in that
    /// value and nowhere else**: over drawn turns' raw products and their
    /// columns, a dual's, a form's and (with `probe`) the recorder's hold the
    /// `f64` readings' bits, and the dual's derivative is the plain
    /// columns' own. Red where a dual keeps the plain value, so that its
    /// run parts from the `f64` run's, or steps the derivative.
    #[test]
    fn the_nearest_readings_move_the_value_channel_alone() {
        use crate::{Dual, Sym};
        type D = Dual<f64>;
        let bits = |m: [[f64; 3]; 3]| m.map(|c| c.map(f64::to_bits));
        let mut rng = fuzz::start("rigid_motion::mint_rows::nearest_readings");
        let mut moved = 0;
        for _ in 0..fuzz::scaled(400) {
            let m = turn(&mut rng).linear() * turn(&mut rng).linear();
            let m = [m.c0, m.c1, m.c2].map(|c| [c.x, c.y, c.z]);
            let (step, units) = (f64::nearest_rotation(m), m.map(f64::nearest_unit));
            moved += usize::from(bits(step) != bits(m) && bits(units) != bits(m));

            let dual = m.map(|c| c.map(|x| D::new(x, 0.5 * x)));
            for (got, want) in [
                (D::nearest_rotation(dual), step),
                (dual.map(D::nearest_unit), units),
            ] {
                assert_eq!(bits(got.map(|c| c.map(|x| x.value))), bits(want), "{m:?}");
                let plain = dual.map(|c| c.map(|x| x.deriv));
                assert_eq!(bits(got.map(|c| c.map(|x| x.deriv))), bits(plain), "{m:?}");
            }

            let form = m.map(|c| c.map(Sym::<f64>::from_f64));
            let value = |m: [[Sym<f64>; 3]; 3]| bits(m.map(|c| c.map(Sym::value)));
            assert_eq!(value(Sym::nearest_rotation(form)), bits(step), "{m:?}");
            assert_eq!(value(form.map(Sym::nearest_unit)), bits(units), "{m:?}");

            #[cfg(feature = "probe")]
            {
                use crate::Probe;
                let probe = m.map(|c| c.map(Probe::from_f64));
                let value = |m: [[Probe; 3]; 3]| bits(m.map(|c| c.map(|x| x.0)));
                assert_eq!(value(Probe::nearest_rotation(probe)), bits(step), "{m:?}");
                assert_eq!(value(probe.map(Probe::nearest_unit)), bits(units), "{m:?}");
            }
        }
        assert!(moved > 0, "the draws' readings move a bit");
    }

    /// **A turned frame's derivative in the angle is the turn's own**:
    /// for `R(θ)` about the unit `a`, `d(R·v)/dθ = a × (R·v)`, on every
    /// axis of a drawn frame carried by the turn, composed under it and
    /// spun by it, and through a second turn `S` about `b` by `2θ`,
    /// `2 b × (S·R·v) + S·(a × (R·v))`. The step moves the value alone and
    /// owes the derivative nothing, since a motion's derivative is already
    /// tangent to the rotations; the value is the `f64` run's bit for bit.
    /// Red where a dual drops the product's derivative at the step.
    #[test]
    fn a_turned_frames_derivative_is_the_turns_closed_form() {
        use crate::Dual;
        type D = Dual<f64>;
        let mut rng = fuzz::start("rigid_motion::mint_rows::turn_derivative");
        let lift = |v: Vec3<f64>| v.map(D::constant);
        for _ in 0..fuzz::scaled(400) {
            let (f, a, b, t) = (
                turn(&mut rng),
                unit(&mut rng),
                unit(&mut rng),
                rng.range(-7.0, 7.0),
            );
            let still = f.walk_by(D::constant);
            let [da, db] = [a, b].map(|x| UnitVec3::by_construction(lift(x.get())));
            let r = RigidMotion::rotation(da, D::variable(t)).unwrap();
            let s = RigidMotion::rotation(db, D::new(2.0 * t, 2.0)).unwrap();
            let (r0, s0) = (
                RigidMotion::rotation(a, t).unwrap(),
                RigidMotion::rotation(b, 2.0 * t).unwrap(),
            );
            let once = |v: Vec3<f64>| a.get().cross(r0.transform_vec(v));
            let twice = |v: Vec3<f64>| {
                b.get().cross(s0.transform_vec(r0.transform_vec(v))) * 2.0
                    + s0.transform_vec(once(v))
            };
            let run0 = f.carried_by(r0);
            type Deriv<'a> = &'a dyn Fn(Vec3<f64>) -> Vec3<f64>;
            let rows: [(&str, RigidMotion<D>, RigidMotion<f64>, Deriv<'_>); 4] = [
                ("carried", still.carried_by(r), run0, &once),
                ("composed", r.compose(still).unwrap(), run0, &once),
                (
                    "spun",
                    still
                        .spun_about(da, Angle::radians(D::variable(t)))
                        .unwrap(),
                    run0,
                    &once,
                ),
                (
                    "twice",
                    still.carried_by(r).carried_by(s),
                    run0.carried_by(s0),
                    &twice,
                ),
            ];
            for (what, got, value, want) in rows {
                for (k, v) in [f.u(), f.v(), f.w()].into_iter().enumerate() {
                    let c = [got.u(), got.v(), got.w()][k].get();
                    let held = [value.u(), value.v(), value.w()][k].get();
                    assert!(
                        same_bits(c.map(|x| x.value), held),
                        "{what}, axis {k}: the value is the f64 run's; {}",
                        fuzz::replay()
                    );
                    let off = (c.map(|x| x.deriv) - want(v.get())).norm();
                    assert!(
                        off <= 1e-14,
                        "{what}, axis {k}: {off:e} off the closed form; {}",
                        fuzz::replay()
                    );
                }
            }
        }
    }

    /// **How far off unit a held axis arrives does not reach the frame**:
    /// axes made as callers make them, [`UnitVec3::held`] of `m.turn(d)`,
    /// and unit axes scaled by up to 40 u either side, where `held` keeps
    /// them as given, through each door that takes a held `w`
    /// (`squared_about`, `squared_about_stated`, `aimed`,
    /// `from_aim_and_reference`). Every frame stands within `MINT_UNITS` of
    /// a rotation, and its `w` is the axis over its length. Red with the
    /// held axis stored as given.
    #[test]
    fn a_frame_about_a_held_axis_is_a_rotation_at_every_length() {
        let o = Point3::origin();
        let mut worst = 0.0_f64;
        let mut check = |w: UnitVec3<f64>, r: Vec3<f64>, what: &str| {
            let mut frames = vec![
                ("squared_about", RigidMotion::squared_about(o, w, r)),
                (
                    "squared_about_stated",
                    RigidMotion::squared_about_stated(o, w, r),
                ),
            ];
            if let Ok(m) = RigidMotion::aimed(o, w) {
                frames.push(("aimed", m));
            }
            if let Ok(m) = RigidMotion::from_aim_and_reference(o, w, r, SITE, band()) {
                frames.push(("from_aim_and_reference", m));
            }
            for (door, m) in frames {
                worst = worst.max(units(&m));
                assert!(
                    units(&m) <= f64::from(super::MINT_UNITS),
                    "{door} of {what}: {:.2}u off its rotation",
                    units(&m)
                );
                assert!(
                    same_bits(m.w().get(), UnitVec3::squared(w.get()).get()),
                    "{door} of {what}: w is not the axis over its length"
                );
            }
        };
        let mut rng = fuzz::start("rigid_motion::mint_rows::held_axis_lengths");
        let mut off_unit = 0usize;
        for _ in 0..fuzz::scaled(1_000) {
            let d = &mut rng;
            let (a, b, r) = (vec(d, 1.0), vec(d, 1.0), vec(d, 1.0));
            if a.norm() < 0.1 || b.norm() < 0.1 || r.norm() < 0.1 {
                continue;
            }
            // As callers make it: a held axis turned by a frame.
            let m = RigidMotion::squared(o, a, b);
            check(
                UnitVec3::held(m.turn(UnitVec3::squared(r)).get()),
                r + a,
                "a turned axis",
            );
            let s = 1.0 + d.range(-40.0, 40.0) * crate::UNIT_ROUNDOFF;
            let raw = UnitVec3::squared(a).get() * s;
            let w = UnitVec3::held(raw);
            if same_bits(w.get(), raw) {
                off_unit += usize::from((raw.dot(raw) - 1.0).abs() > 9.0 * crate::UNIT_ROUNDOFF);
                check(w, b, &format!("an axis held at length {s}"));
            }
        }
        assert!(off_unit > 0, "held kept no axis well off unit");
        println!("held axes: worst {worst:.2}u");
    }

    /// A frame squared from drawn directions, or its two directions as a
    /// ten-digit file prints them, or as drawn, by `class`.
    fn stated_pair(d: &mut fuzz::Rng, class: usize) -> (Vec3<f64>, Vec3<f64>) {
        let mut n = vec(d, 1.0);
        if class == 2 {
            n.x *= 1e-16;
        }
        let r = match class {
            1 | 2 => Vec3::unit_x().cross(n),
            _ => vec(d, 1.0),
        };
        let m = RigidMotion::squared(Point3::origin(), n, r);
        let ten = |v: Vec3<f64>| v.map(|c| (c * 1e10).round() / 1e10);
        match class {
            3 => (ten(m.w().get()), ten(m.u().get())),
            4 => (n * 3.0, r),
            _ => (m.w().get(), m.u().get()),
        }
    }

    /// **A frame read from two stated directions is a fixed point of
    /// writing and reading**: stated again it is stored bit for bit with no
    /// correction, over frames in every direction, with a seam square to a
    /// world axis, in a plane but for a 1e-17 entry (as quarter turns leave),
    /// printed to ten digits, and stated raw. Each stands within
    /// `MINT_UNITS` of its rotation. Red with the correction always taken
    /// once, under which about half of such frames move at each reading.
    #[test]
    fn a_frame_stated_again_is_the_same_frame() {
        use super::held::Axes;
        let mut rng = fuzz::start("rigid_motion::mint_rows::stated_pairs");
        let (mut kept, mut corrected) = (0, 0);
        for k in 0..fuzz::scaled(5_000) {
            let (w, u) = stated_pair(&mut rng, k % 5);
            let Some((a, n)) = Axes::stated(w, u) else {
                panic!("{w:?}, {u:?} name a frame; {}", fuzz::replay());
            };
            if n == 0 {
                kept += 1;
            } else {
                corrected += 1;
            }
            let Some((b, again)) = Axes::stated(a.w().get(), a.u().get()) else {
                panic!("a stored frame names itself; {}", fuzz::replay());
            };
            assert!(
                again == 0
                    && same_bits(a.u().get(), b.u().get())
                    && same_bits(a.v().get(), b.v().get())
                    && same_bits(a.w().get(), b.w().get()),
                "{w:?}, {u:?}: {a:?} read again is {b:?}; {}",
                fuzz::replay()
            );
            let m = RigidMotion {
                origin: Point3::origin(),
                axes: a,
            };
            assert!(
                units(&m) <= f64::from(super::MINT_UNITS),
                "{w:?}, {u:?}: {:.2}u off its rotation; {}",
                units(&m),
                fuzz::replay()
            );
        }
        assert!(
            kept > 0 && corrected > 0,
            "{kept} kept, {corrected} corrected"
        );
    }

    /// **The corrections end where they gain less than a float's spacing
    /// at 1**: axes whose lengths come out exactly 1, off square by 1e-20
    /// and below, which each correction shaves by a part in 1e5. Red with
    /// the two bare measures compared, which goes on past 20,000.
    #[test]
    fn a_frame_off_square_below_a_floats_spacing_at_one_is_not_corrected_on() {
        let w = Vec3::new(
            -2.137_003_043_103_037_3e-17,
            -0.999_999_866_823_942_6,
            5.160_931_089_562_043e-4,
        );
        let u = Vec3::new(0.0, -5.160_931_089_562_043e-4, -0.999_999_866_823_942_6);
        let read = super::held::Axes::stated(w, u);
        assert!(matches!(read, Some((_, n)) if n <= 4), "{read:?}");
    }

    /// **Two stated directions refuse where their squaring does, on the
    /// same axis**: a zero direction, a reference along its axis either way
    /// round, exactly and to its rounding, and one off it by a rounding; and
    /// a pair that names a frame is read by both. Red with a pair that has
    /// no correction to measure stored as stated.
    #[test]
    fn a_stated_pair_that_names_no_frame_refuses_as_its_squaring_does() {
        let o = Point3::origin();
        let axis = Vec3::new(0.1, 0.2, 0.3);
        let off = Vec3::new(0.1_f64.next_up(), 0.2, 0.3);
        let (mut refused, mut read) = (0, 0);
        for (w, u) in [
            (Vec3::zero(), Vec3::unit_x()),
            (Vec3::unit_z(), Vec3::zero()),
            (Vec3::unit_z(), Vec3::unit_z()),
            (Vec3::unit_z(), -Vec3::unit_z()),
            (axis, axis),
            (axis, axis * 2.0),
            (axis, axis * -3.0),
            (axis, axis * 0.7),
            (axis, off),
            (axis.normalize(), axis.normalize()),
            (Vec3::new(f64::NAN, 0.0, 1.0), Vec3::unit_x()),
            (Vec3::unit_z(), Vec3::new(f64::INFINITY, 0.0, 0.0)),
            (Vec3::unit_z() * 1e-200, Vec3::unit_x() * 1e-200),
            (Vec3::unit_z() * 1e200, Vec3::unit_x() * 1e200),
            (Vec3::unit_z(), Vec3::unit_x()),
            (axis, Vec3::unit_x()),
        ] {
            let band = Band::least();
            let squared = RigidMotion::from_axis_and_reference(o, w, u, SITE, band);
            let stated = RigidMotion::from_stated_directions(o, w, u, SITE, band);
            match (&squared, &stated) {
                (Err(a), Err(b)) => {
                    refused += 1;
                    assert_eq!(a.axis, b.axis, "{w:?}, {u:?}");
                }
                (Ok(_), Ok(m)) => {
                    read += 1;
                    assert!(units(m) <= f64::from(super::MINT_UNITS), "{w:?}, {u:?}");
                }
                _ => panic!("{w:?}, {u:?}: squared {squared:?}, stated {stated:?}"),
            }
        }
        assert!(refused >= 8 && read >= 4, "{refused} refused, {read} read");
    }

    /// Whether two vectors hold the same bits, component by component.
    fn same_bits(a: Vec3<f64>, b: Vec3<f64>) -> bool {
        [(a.x, b.x), (a.y, b.y), (a.z, b.z)]
            .iter()
            .all(|(p, q)| p.to_bits() == q.to_bits())
    }

    /// **A relabelling that would reflect a frame is refused loud**:
    /// `held::Axes::relabelled` asserts its permutation with signs has
    /// determinant `+1`. Every caller passes a fixed right-handed spec,
    /// so this row is what holds the assertion: each odd spec with no
    /// sign flip (and each even spec with one) panics, and the four
    /// right-handed specs the mints use do not.
    #[test]
    fn a_relabelling_that_would_reflect_a_frame_panics() {
        use super::held::{Axes, Signed};
        let world = Axes::<f64>::world();
        for picks in [
            [
                (0, Signed::Kept),
                (1, Signed::Negated),
                (2, Signed::Negated),
            ],
            [
                (0, Signed::Kept),
                (2, Signed::Kept),
                (1, Signed::Difference),
            ],
            [(1, Signed::Kept), (0, Signed::Negated), (2, Signed::Kept)],
            [
                (0, Signed::Negated),
                (1, Signed::Negated),
                (2, Signed::Kept),
            ],
        ] {
            let _ = world.relabelled(picks);
        }
        for picks in [
            [(1, Signed::Kept), (0, Signed::Kept), (2, Signed::Kept)],
            [(0, Signed::Negated), (1, Signed::Kept), (2, Signed::Kept)],
            [(0, Signed::Kept), (2, Signed::Kept), (1, Signed::Kept)],
        ] {
            let reflected = std::panic::catch_unwind(|| world.relabelled(picks));
            assert!(
                reflected.is_err(),
                "{picks:?} relabelled a frame into a reflection"
            );
        }
    }

    /// **A frame aimed at a point is a rotation at every roll**: [`crate::linalg::frame::point_at`], whose perpendicular
    /// is the roll reference crossed with the aim, so square to the aim
    /// only to its rounding over the roll's sine off the aim. Over rolls
    /// `1e-1`, `1e-4`, `1e-6` and `1e-8` off the aim (up to `5·10⁷` u when
    /// stored raw), each frame stands within `MINT_UNITS` of its rotation
    /// and the `f64` door admits it. A roll along the aim refuses, at the
    /// roll reference.
    #[test]
    fn a_frame_aimed_at_a_point_is_a_rotation_at_every_roll() {
        use crate::linalg::frame::{FrameError, FrameInput, point_at};
        let o = Point3::origin();
        let held = |m: RigidMotion<f64>, what: &str| {
            assert!(
                units(&m) <= f64::from(super::MINT_UNITS),
                "{what}: {:.2}u off",
                units(&m)
            );
            assert!(
                RigidMotion::check_rigid(&m.to_affine()).is_ok(),
                "{what}: the door refuses it"
            );
        };
        let target = Point3::new(
            0.503_835_237_031_752,
            0.614_458_782_827_557_6,
            -0.276_983_459_522_303_97,
        );
        let roll = Vec3::new(
            0.549_751_615_617_892_5,
            0.657_058_988_853_161_7,
            -0.283_538_575_775_794_2,
        );
        held(
            point_at(o, target, roll, Tol::witness()).unwrap(),
            "the reviewed pair",
        );
        let mut rng = fuzz::start("rigid_motion::mint_rows::point_at_roll");
        for width in [1e-1, 1e-4, 1e-6, 1e-8] {
            for _ in 0..fuzz::scaled(200) {
                let d = &mut rng;
                let aim = vec(d, 1.0);
                let off = vec(d, 1.0);
                if aim.norm() < 0.1 || off.norm() < 0.1 {
                    continue;
                }
                let side = off - aim * (aim.dot(off) / aim.dot(aim));
                let roll = aim.normalize() + side.normalize() * width;
                // Rolls the band refuses at 1e-8 are the length decision's,
                // unchanged; every frame that is built is held.
                if let Ok(m) = point_at(o, o + aim, roll, Tol::witness()) {
                    held(m, &format!("roll {width:e} off the aim {aim:?}"));
                }
            }
        }
        let along = point_at(o, target, target - o, Tol::witness());
        assert!(
            matches!(
                along,
                Err(FrameError::Degenerate {
                    input: FrameInput::RollReference,
                    ..
                })
            ),
            "a roll along the aim: {along:?}"
        );
    }

    /// **A plane rolled into a frame's is turned by the least turn that takes
    /// its axis onto the frame's, or onto its reverse where that is nearer**:
    /// against that turn made from its angle, for frames that lean every way,
    /// and for ones that lean by down to a rounding. A shadow is against its
    /// components over their own length. Each is a unit, and at an enclosure
    /// it holds the value at a point and is no wider than a few roundings,
    /// over what is left of a shadow where the lean is steep.
    #[test]
    fn a_rolled_plane_is_the_least_turns_image() {
        let mut rng = fuzz::start("rigid_motion::mint_rows::a_rolled_plane");
        let lift = |m: RigidMotion<f64>| m.fixture_at(crate::Interval::from_f64);
        let near = |got: Vec2<f64>, want: Vec2<f64>, what: &str| {
            assert!(
                (got - want).norm() < 1e-14,
                "{what}: {got:?} is not {want:?}"
            );
        };
        for k in 0..fuzz::scaled(400) {
            let d = &mut rng;
            let into = turn(d);
            let lean = d.range(0.0, 1.5) * 0.1_f64.powi(i32::try_from(k % 17).unwrap());
            let hinge = into.spun_onto(UnitVec2::of_angle(d.range(-3.0, 3.0)));
            let turned = |by: f64| RigidMotion::rotation(hinge.u(), by).unwrap();
            let spun = hinge
                .carried_by(turned(lean))
                .spun_onto(UnitVec2::of_angle(d.range(-3.0, 3.0)));
            let of = if k.is_multiple_of(2) {
                spun
            } else {
                spun.reversed()
            };
            // The turn back about the hinge brings the plane into the frame's.
            let image = |x: Vec3<f64>| into.across(turned(-lean).transform_vec(x));
            let seam = into.rolled_seam(of);
            near(seam.get(), image(of.u().get()), "seam");
            let arm = of.u().get() * d.range(-3.0, 3.0) + of.v().get() * d.range(-3.0, 3.0);
            let off = into.roll_off(of.w(), arm);
            near(into.across(arm) - off, image(arm), "arm");
            let shadow = into.shadow(of.u());
            near(
                shadow.get(),
                into.across(of.u().get()).normalize(),
                "shadow",
            );
            for (x, boxed) in [
                (seam, lift(into).rolled_seam(lift(of))),
                (shadow, lift(into).shadow(lift(of).u())),
            ] {
                assert!((x.get().norm() - 1.0).abs() <= 2.0 * f64::EPSILON, "{x:?}");
                for (x, boxed) in [(x.get().x, boxed.get().x), (x.get().y, boxed.get().y)] {
                    let ends = boxed.ends().unwrap();
                    let slack = 4.0 * f64::EPSILON;
                    assert!(
                        ends.lo() - slack <= x && x <= ends.hi() + slack,
                        "{x} of {boxed:?}"
                    );
                    let wide = 40.0 * f64::EPSILON / lean.cos().powi(2);
                    assert!(ends.width() <= wide, "{boxed:?}, lean {lean}");
                }
            }
        }
    }

    /// **A point read through a stored frame and placed back stays within
    /// the admission floor's statement**: a point read through the frame's
    /// transpose and placed forward at `f64` along the box's chord, in the
    /// direction the frame's defect `MMᵀ − I` turns most, against the
    /// exact answer (the point itself, the frame read as its rotation).
    /// The frames are those the door admits at its edge, taken to their
    /// nearest rotations. The whole distance, the frame's own term and the
    /// arithmetic's rounding together, is within `8·u` of the lever, inside
    /// the floor's 32: an empirical ceiling, not a derived bound. Red with
    /// an admitted frame stored as given: one 27 u off carries about `79·u`
    /// of the lever.
    #[test]
    fn a_point_read_through_a_stored_frame_and_placed_back_is_within_the_floor() {
        use crate::exact::Expansion;
        let exact_gap = |a: Point3<f64>, b: Point3<f64>| {
            let d = |p: f64, q: f64| {
                let mut e = Expansion::product(p, 1.0);
                e.add(-q);
                e.components().iter().sum::<f64>()
            };
            Vec3::new(d(a.x, b.x), d(a.y, b.y), d(a.z, b.z)).norm()
        };
        // The worst of the two chord directions along the defect's
        // largest turn, found from `seed` by power iteration.
        let round_trip = |m: &RigidMotion<f64>, seed: Vec3<f64>| {
            let (u, v, w) = (m.u().get(), m.v().get(), m.w().get());
            let defect = |x: Vec3<f64>| u * u.dot(x) + v * v.dot(x) + w * w.dot(x) - x;
            let mut dir = seed;
            for _ in 0..30 {
                let y = defect(dir);
                if y.norm() > 0.0 {
                    dir = y.normalize();
                }
            }
            let mut worst = 0.0_f64;
            for dir in [dir, -dir] {
                let half = crate::tolerance::SESSION_BOX_EXTENT
                    / dir.x.abs().max(dir.y.abs()).max(dir.z.abs());
                let (origin, x) = (Point3::origin() - dir * half, Point3::origin() + dir * half);
                let rel = x - origin;
                let back = origin + (u * u.dot(rel) + v * v.dot(rel) + w * w.dot(rel));
                let lever = exact_gap(x, origin);
                worst = worst.max(exact_gap(back, x) / (crate::UNIT_ROUNDOFF * lever));
            }
            worst
        };
        let mut worst = 0.0_f64;
        let mut rng = fuzz::start("rigid_motion::mint_rows::round_trip");
        for _ in 0..fuzz::scaled(4_000) {
            let d = &mut rng;
            let amp = d.range(0.0, 36.0);
            let Ok(m) = RigidMotion::check_rigid(&jogged(d, amp)) else {
                continue;
            };
            let seed = Vec3::new(d.range(-1.0, 1.0), d.range(-1.0, 1.0), d.range(-1.0, 1.0));
            worst = worst.max(round_trip(&m, seed));
        }
        println!("round trip: worst {worst:.2} u of the lever");
        assert!(
            worst <= 8.0,
            "a point read back through a stored frame stands {worst:.2} u of the lever off"
        );
    }
}
