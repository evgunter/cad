//! **A stored direction**, [`UnitVec3`]: the unit vector along three
//! numbers. The rule is `crates/geom-core/README.md`, "A stored
//! direction".
//!
//! # What it holds, and the one read
//!
//! A [`UnitVec3`] holds a unit vector, and every way in makes it one, so
//! [`UnitVec3::get`], the only way to the numbers, divides nothing. No
//! door takes a caller's word that three numbers are unit, and no
//! decision reads how far from unit they are. What a door stores, per
//! scalar:
//!
//! | | `f64` | an enclosure | a dual, a form in symbols |
//! |---|---|---|---|
//! | made along a vector ([`Real::unit_along`]) | over its length, for as long as that brings the length nearer one | each component's range over the box | the base scalar's value, the quotient's derivative or form |
//! | an isometry's image, or a frame's combination ([`Real::nearest_unit`]) | as made | the image's own box | the base scalar's value, the image's own derivative or form |
//! | moved exactly, or a frame's axis | the numbers as they stand | the same | the same |
//!
//! The middle row is undivided where it can be, since the image keeps its
//! length over the reals and the symbolic tier cannot fold the root of
//! that length to one: it does not know a frame's axes orthonormal. A
//! move is exact where its matrix only permutes and signs the coordinate
//! axes.
//!
//! **Made again from its own numbers, a direction that was made or
//! turned at `f64` keeps every bit**, and so does its negation. One of the
//! last row need not: a frame's axis was corrected with the other two, and
//! a permuted sum of squares rounds otherwise. So a frame's axis is taken
//! as a direction by [`RigidMotion::w`](super::RigidMotion::w) and its
//! siblings, and not made again from the column.
//!
//! A vector with no direction, zero or not finite, is held as poison (the
//! totality policy's NaN or NaI, which the predicate layer catches).
//!
//! # The doors
//!
//! - [`UnitVec3::new`]: the deciding constructor, the one place a USER's
//!   vector becomes a direction, its length decided under the caller's
//!   band and funnel-site name, with typed refusals.
//!   [`UnitVec3::levered`] and [`UnitVec3::new_scaled`] decide a length
//!   that is a pure number, levered by an arm.
//! - [`UnitVec3::along`]: nothing decided. [`UnitVec3::chord`] is a
//!   chord's spelling of it, beside the chord's length, and
//!   [`UnitVec3::stated`] a file's.
//! - The isometries: [`RigidMotion::turn`](super::RigidMotion::turn),
//!   [`Reflection::turn`](super::Reflection::turn) and
//!   [`RigidMotion::swing`](super::RigidMotion::swing). No door takes a
//!   bare matrix, so no map that shears reaches a direction.
//! - Exact at every scalar: `-u`, [`UnitVec3::reversed`],
//!   [`UnitVec3::turned_toward`], [`UnitVec3::signed_permutation`] and the
//!   basis axes ([`UnitVec3::exact_x`], [`UnitVec3::exact_y`],
//!   [`UnitVec3::exact_z`]).
//!
//! The deciding doors in [`frame`](super::frame) mint through the
//! constructor under their own funnel names and map its refusals onto
//! theirs.
//!
//! **A direction crosses scalars by its record map's walk**: its numbers
//! as they are between two scalars of one [`Witness`](crate::Witness)
//! kind, and from `f64` to `Interval` the unit vector along them, enclosed
//! ([`Real::enclose_unit`]).
//!
//! # What is NOT this type
//!
//! A carrier's frame is a [`RigidMotion`](super::RigidMotion): the
//! rotation nearest its three columns, which are corrected together. It
//! is not three directions, and it hands an axis out as one. A line's
//! `dir` (`geom::Line`) is this type, its parameter arc length. A
//! direction of a plane is [`UnitVec2`](super::UnitVec2).

use core::ops::Neg;

use crate::decision::Names;
use crate::k_stats::decide;
use crate::linalg::{LengthOutOfFormat, Vec3};
use crate::predicate::{ArmEnds, Band, Decide, Indeterminate, Lever, Margin, Sign};
use crate::real::{Real, is_finite_length};

/// **A direction that cannot be off unit** ([module docs](self)): the
/// field is private and every way in makes it unit, so a plane normal or
/// an axis direction held here is unit as a property of the TYPE, not of
/// the caller's diligence, and it stays so after it is copied back out of
/// whatever structure holds it.
///
/// The signed distance to a plane is a length only against a unit
/// normal, so an unnormalized one silently scales a DECIDED
/// predicate's comparand — a wrong [`Sign`] with no refusal. That
/// failure is unrepresentable rather than asserted.
///
/// **The deciding constructor sees the inputs that a length comparison
/// alone cannot.** A vector whose components overflow the norm
/// (`|v| ≳ 1e154` at `f64`) has an INFINITE length, which the scalar's
/// own [`Decide`] machinery calls maximally definite. The constructor
/// asks whether the length is a finite number BEFORE asking which side
/// of zero it lies on ([`UnitVec3Error::NonFiniteLength`]), so an
/// overflowed or poisoned length never reaches the funnel as a definite
/// margin.
///
/// The same comparison cannot see the other end either. A vector
/// whose components underflow the norm (`|v| ≲ 1e-162` at `f64`) has
/// a length of exactly zero for a direction that is perfectly good,
/// so the constructor would refuse it as degenerate — the right
/// outcome under a false cause. That case is separated before the
/// sign question too ([`UnitVec3Error::UnderflowedLength`]).
///
/// No `PartialEq`: comparison is the predicate layer's job, as for
/// every linalg type here.
///
/// The field is not reachable from outside this module:
///
/// ```compile_fail
/// use geom_core::{UnitVec3, Vec3};
/// let u: UnitVec3<f64> = UnitVec3(Vec3::unit_z());
/// ```
///
/// and a bare [`Vec3`] is not a direction: there is no conversion, so a
/// door that takes one says so at its call:
///
/// ```compile_fail
/// use geom_core::{UnitVec3, Vec3};
/// let (b1, b2) = UnitVec3::orthonormal_basis(Vec3::<f64>::unit_z());
/// ```
#[derive(Debug, Clone, Copy)]
pub struct UnitVec3<T: Real>(Vec3<T>);

/// **Why a vector has no unit direction** — the refusals of
/// [`decide_unit_direction`], which are also exactly why a vector
/// could not become a [`UnitVec3`]: the constructor adds the type, not
/// a refusal of its own. A closed enum (D4 ¶3); every arm is a fact
/// about the input, never a lane to swallow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnitVec3Error {
    /// The vector's length decided to zero and the vector really is
    /// that small: it names no direction, and picking one for it
    /// would be invention (spec D3). The one way a length decides to
    /// zero WITHOUT this being true — a squared norm that underflowed
    /// out of the format — is [`UnitVec3Error::UnderflowedLength`],
    /// which is refused before this arm is reached.
    Degenerate,
    /// The vector's length is not a finite number — the components
    /// overflow the norm (`|v| ≳ 1e154` at `f64`), or one of them is
    /// the scalar's poison. Refused BEFORE the length is decided,
    /// because an infinite margin is maximally definite to
    /// [`Decide`] whatever the vector is; a poisoned one has no
    /// direction either.
    NonFiniteLength,
    /// The vector's length UNDERFLOWED to zero: its components are
    /// nonzero but small enough (`|v| ≲ 1e-162` at `f64`) that the
    /// squared norm is exactly zero, so the length reads as zero for
    /// a vector that has a perfectly good direction. A separate fact
    /// from [`UnitVec3Error::Degenerate`] and a separate recourse:
    /// no tolerance makes this length nonzero.
    UnderflowedLength,
    /// The length decision landed in the ambiguity band — at the
    /// interval scalar, an enclosure that straddles "has a direction"
    /// and "does not". Escalated unaltered.
    Escalated(Indeterminate),
}

impl core::fmt::Display for UnitVec3Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Degenerate => f.write_str(
                "a direction vector decided to zero length, so it names no \
                 direction to normalize",
            ),
            Self::NonFiniteLength => write!(
                f,
                "a direction vector's length is not a finite number (a component \
                 overflows the norm or is not a number). {}",
                crate::predicate::RANGE_ENDING
            ),
            Self::UnderflowedLength => write!(
                f,
                "a direction vector's length underflowed to zero, though it still \
                 names a direction. {}",
                crate::predicate::RANGE_ENDING
            ),
            // A direction's length has no declaration object at any
            // door that mints this witness, so the payload renders
            // under the levers those doors do have.
            Self::Escalated(source) => source
                .undecided(
                    crate::predicate::DIRECTION_LENGTH_SUBJECT,
                    source.lever_ending(crate::predicate::COINCIDENCE_RECOURSE),
                )
                .fmt(f),
        }
    }
}

impl std::error::Error for UnitVec3Error {}

crate::decisions! {
    /// **What the normalizing doors decide of their own**, beside the
    /// direction the caller names.
    pub enum UnitDirection {
        /// [`UnitVec3::levered`]'s arm decision: the arm is a length,
        /// decided positive under the caller's band before it levers
        /// anything.
        Arm,
    }
}

/// **Why [`UnitVec3::levered`] minted no witness**: its arm, or the
/// vector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LeveredUnitError {
    /// The arm is not a length the band decides positive: `None` when
    /// it is no finite number or decides zero or negative, `Some` with
    /// the diagnostic when its sign is in the band
    /// ([`UnitDirection::Arm`]). A fact about the caller's arm, never
    /// about the vector.
    Arm(Option<Indeterminate>),
    /// The vector's own refusal, as [`UnitVec3::new`]'s.
    Direction(UnitVec3Error),
}

impl core::fmt::Display for LeveredUnitError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Arm(None) => f.write_str(
                "the arm a direction's length is levered by is not a positive finite length",
            ),
            Self::Arm(Some(source)) => source
                .undecided(
                    "the arm a direction's length is levered by",
                    crate::predicate::lever_recourse(crate::predicate::COINCIDENCE_RECOURSE, None),
                )
                .fmt(f),
            Self::Direction(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for LeveredUnitError {}

/// **The direction-length decision, once**: is the length a finite
/// number, did it underflow, which side of zero is it on, and — only
/// then — the normalized ray or a typed refusal. The one
/// `Margin::norm3` decide-then-normalize spelling in the workspace.
///
/// Three questions in this order, and the order is the point.
///
/// 1. **Is the length a finite number?** UnitVecAsked through the value
///    channel every scalar has ([`is_finite_length`]): a finite value
///    less itself is exactly zero, while `∞ − ∞` and `NaN − NaN` are
///    the scalar's poison. No bracket is read and no threshold is
///    invented, so an enclosure of any width passes — the arm bites at
///    the point scalars, which is where the failure is (an interval
///    whose norm overflowed still ENCLOSES the truth, so it stays
///    sound and simply refuses later, where a `f64` would answer a
///    definite wrong sign).
/// 2. **Did that length UNDERFLOW to zero?** UnitVecAsked through the same
///    value channel ([`is_underflowed_length`](crate::is_underflowed_length)), against the largest
///    absolute component as the nonzero witness. Components below
///    ~1e-162 square to zero, so the norm is exactly zero for a
///    vector that has a perfectly good direction — and the decision
///    below then answers `Zero` DEFINITELY, at every ε, with a
///    refusal that names the one thing about the input that is
///    false. The fact is the overflow arm's twin, not the zero arm's:
///    the model is outside the range its own arithmetic can measure,
///    and the recourse is scale, not a different direction. UnitVecAsked
///    second because a poisoned or overflowed length makes its two
///    ratios non-finite for a different reason.
/// 3. **Which side of zero is it on?** Through the scalar's own
///    decision machinery ([`Margin::norm3`] on the caller's band) —
///    [`Real`] deliberately has no comparison surface, and a
///    hand-rolled `> 0` would be wrong at the interval scalar. Only a
///    DEFINITELY zero length refuses, so a wide enclosure that
///    contains a real direction never refuses spuriously; one that
///    straddles zero escalates instead of guessing.
///
/// **`site` is the K funnel name this decision is recorded under, and
/// it is a PARAMETER because the name belongs to the layer that owns
/// the value while the decision belongs here.** A value's owner is
/// what its telemetry has to be readable by: a datum's normal is
/// decided under the datum boundary's name (`topo`'s
/// `PoseQueryRead::UnitNorm`), a transform axis or a pattern direction under
/// the evaluation layer's (`editor-core`'s `EvalRead::DirectionNorm`).
/// One name for both would erase which layer decided; one body for
/// both is what keeps the arithmetic and the refusals from drifting.
///
/// **K consequence.** Both gates refuse BEFORE [`decide`], so neither
/// an overflowed nor an underflowed length contributes a sample to
/// the funnel under any site name. That is the intent for the second
/// exactly as for the first: the sample it used to contribute was an
/// exactly-zero margin recorded as a definite `Zero`, which is
/// telemetry about a length the format failed to hold rather than
/// about a direction the model does not have.
///
/// Nothing here dispatches on `site` and nothing stores it — it is
/// passed to the funnel and dropped. **A name reaching the K roster
/// this way is registered by hand or not at all**: this function will
/// decide under any string a caller passes, so a new site is a
/// `docs/K-REPORT.md` edit its author owes (that document's
/// "inventory method, restated" — the roster is hand-maintained and
/// nothing mechanical catches an omission).
///
/// # Errors
///
/// [`UnitVec3Error::NonFiniteLength`] on an overflowed or poisoned
/// length, [`UnitVec3Error::UnderflowedLength`] on one that
/// underflowed out of the format, [`UnitVec3Error::Degenerate`] on a
/// decided-zero one, [`UnitVec3Error::Escalated`] on an in-band one.
pub fn decide_unit_direction<T: Decide, N: Names>(
    v: Vec3<T>,
    site: N,
    band: Band,
) -> Result<Vec3<T>, UnitVec3Error> {
    decide_direction_by(v, site, band, Margin::norm3)
}

impl From<LengthOutOfFormat> for UnitVec3Error {
    fn from(e: LengthOutOfFormat) -> Self {
        match e {
            LengthOutOfFormat::NonFinite => Self::NonFiniteLength,
            LengthOutOfFormat::Underflowed => Self::UnderflowedLength,
        }
    }
}

/// The three questions of [`decide_unit_direction`], the third asked of
/// `margin(v)`.
fn decide_direction_by<T: Decide, A: crate::predicate::MarginTerms, N: Names>(
    v: Vec3<T>,
    site: N,
    band: Band,
    margin: impl FnOnce(Vec3<T>) -> Margin<T, A>,
) -> Result<Vec3<T>, UnitVec3Error> {
    // `margin` recomputes the plain norm the rule read (`Vec3::norm` is
    // deterministic), so the gates and the margin read the one length;
    // it is spelled twice rather than reached into.
    let (direction, _) = v.checked_direction_and_length()?;
    match decide(site, margin(v), band) {
        Ok(Sign::Positive) => Ok(direction),
        Ok(_) => Err(UnitVec3Error::Degenerate),
        Err(source) => Err(UnitVec3Error::Escalated(N::erase(source))),
    }
}

impl UnitVec3<f64> {
    /// **Whether this is `other` exactly**: every component's difference
    /// zero, of either sign, so `+0` and `−0` agree. Structure read as
    /// structure, not a tolerance decision, and only at `f64`, where the
    /// number is all the scalar stands for: a scalar that stands for more
    /// (an enclosure, a tangent, a form in symbols) has no exact read off
    /// one value. A path carry's still step asks it
    /// (`sweep::sweep_places`).
    #[must_use]
    pub fn is_exactly(self, other: Self) -> bool {
        let (a, b) = (self.0, other.0);
        [a.x - b.x, a.y - b.y, a.z - b.z]
            .into_iter()
            .all(|d| d == 0.0)
    }
}

impl<T: Real> UnitVec3<T> {
    /// **The unit vector**, the only way to its numbers. Poison where the
    /// direction was made along none.
    #[must_use]
    pub fn get(self) -> Vec3<T> {
        self.0
    }

    /// **An isometry's image of a direction**: the unit
    /// vector nearest `v` ([`Real::nearest_unit`]), which is unit over the
    /// reals because the caller's map keeps length. Reachable from this
    /// module's siblings alone, whose types hold the isometries
    /// ([`RigidMotion`](super::RigidMotion),
    /// [`Reflection`](super::Reflection)).
    pub(in crate::linalg) fn image(v: Vec3<T>) -> Self {
        let [x, y, z] = T::nearest_unit([v.x, v.y, v.z]);
        Self(Vec3::new(x, y, z))
    }

    /// **A direction whose numbers are unit already by what holds or
    /// moves them**: a frame's axis, a column that the frame's mint made
    /// unit, and a direction whose coordinates an exact turn permuted and
    /// signed. Reachable from this module's siblings alone, as
    /// [`Self::image`] is.
    pub(in crate::linalg) fn as_it_stands(v: Vec3<T>) -> Self {
        Self(v)
    }

    /// An orthonormal basis completing this direction to a
    /// right-handed frame: `(b1, b2)` with `(b1, b2, self)` orthonormal
    /// and right-handed. The construction, its evaluation order and its
    /// behaviour at every scalar are [`Vec3::orthonormal_basis`]'s;
    /// what this door adds is that its precondition — the input is
    /// unit — is the type's rather than the caller's.
    #[must_use]
    pub fn orthonormal_basis(self) -> (Vec3<T>, Vec3<T>) {
        self.get().orthonormal_basis()
    }

    /// **`u × v` of this direction and `other`**, good to a few roundoffs of
    /// its own length at any angle: along their common normal, and as long as
    /// their sine.
    ///
    /// It is posed ([`Real::cross_of_units`]): [`Vec3::cross`] cancels near
    /// parallel, and tilts the normal by a roundoff over the sine.
    #[must_use]
    pub fn cross(self, other: Self) -> Vec3<T> {
        let [u, v] = [self.0, other.0].map(|v| [v.x, v.y, v.z]);
        let [x, y, z] = T::cross_of_units(u, v);
        Vec3::new(x, y, z)
    }

    /// **The vector that stands `sides[i]` along each of `normals`**: where
    /// three planes meet, each at its side from one common origin; poison
    /// where they share no one point.
    ///
    /// **Two of them, or all three, may be near parallel**: it is on each plane
    /// to a few roundoffs of its own length and of the sides. It is posed for
    /// that ([`Real::meet_of_planes`]): Cramer's rule leaves the planes by a
    /// roundoff over the sine of two that are near parallel. A third plane that
    /// nearly holds the line of the other two is the case it does not better:
    /// there it leaves them by those roundoffs over the sine at which the line
    /// meets the plane.
    #[must_use]
    pub fn meet(normals: [Self; 3], sides: [T; 3]) -> Vec3<T> {
        let normals = normals.map(|Self(v)| [v.x, v.y, v.z]);
        let [x, y, z] = T::meet_of_planes(normals, sides);
        Vec3::new(x, y, z)
    }

    /// **The direction along `v`**, a vector of any length over it
    /// ([`Real::unit_along`]), nothing decided. A `v` with no direction,
    /// zero or not finite, is poison. A construction that can decide its
    /// direction decides it ([`UnitVec3::new`]).
    #[must_use]
    pub fn along(v: Vec3<T>) -> Self {
        let [x, y, z] = T::unit_along([v.x, v.y, v.z]);
        Self(Vec3::new(x, y, z))
    }

    /// **This direction, each component also read as `again` reads it**
    /// ([`Real::meet_readings`], whose rules `again` keeps): two readings
    /// of one unit vector, met component by component. At a point scalar
    /// it is this direction, and `again` is not run.
    #[must_use]
    pub fn also_read(self, again: impl Fn(fn(Vec3<T>) -> T) -> T) -> Self {
        let read = |of: fn(Vec3<T>) -> T| T::meet_readings(of(self.0), || again(of));
        Self(Vec3::new(read(|v| v.x), read(|v| v.y), read(|v| v.z)))
    }

    /// **A test's fixture direction built at `U`**, every component
    /// through `f`, by the walk [`MapScalar`](crate::scalar_map::MapScalar)
    /// takes: test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(self, f: impl Fn(T) -> U) -> UnitVec3<U> {
        self.walk_by(f)
    }

    /// **This direction at another scalar** (its record map's walk), `f`
    /// a lift that keeps each component's point: carried as it is between
    /// two scalars of one
    /// [`Witness`](crate::Witness) kind, and from `f64` to `Interval`
    /// the unit vector nearest the stored one, enclosed
    /// ([`Real::enclose_unit`]). Across kinds into any other target there
    /// is no read (the module docs): it fails a debug assertion, and a
    /// release build answers the direction poisoned.
    #[must_use]
    pub(crate) fn walk_by<U: Real>(self, f: impl Fn(T) -> U) -> UnitVec3<U> {
        let v = self.0.map(f);
        let [x, y, z] = walked_unit::<T, U>([v.x, v.y, v.z]);
        UnitVec3(Vec3::new(x, y, z))
    }

    /// The exact `x̂`, unit as its literal bits at every scalar that
    /// represents 0 and 1 — no decision, nothing to decide: the world
    /// frames' axes, and the axis a caller turns about when it names a
    /// coordinate axis ([`RigidMotion::rotation`](super::RigidMotion::rotation)).
    /// A caller wanting a direction it computed wants
    /// [`UnitVec3::new`].
    #[must_use]
    pub fn exact_x() -> Self {
        Self(Vec3::unit_x())
    }

    /// The exact `ŷ`; see [`UnitVec3::exact_x`].
    #[must_use]
    pub fn exact_y() -> Self {
        Self(Vec3::unit_y())
    }

    /// The exact `ẑ`; see [`UnitVec3::exact_x`].
    #[must_use]
    pub fn exact_z() -> Self {
        Self(Vec3::unit_z())
    }

    /// **This direction, its coordinates signed and permuted**: its `k`th
    /// coordinate becomes coordinate `to[k].0`, negated where `to[k].1`,
    /// an orientation of the coordinate axes applied by field shuffling
    /// and negation alone. `None` unless the indices are a permutation of
    /// `0, 1, 2`.
    #[must_use]
    pub fn signed_permutation(self, to: [(usize, bool); 3]) -> Option<Self> {
        let from = [self.0.x, self.0.y, self.0.z];
        let mut out = [T::zero(); 3];
        let mut seen = [false; 3];
        for (k, &(axis, negative)) in to.iter().enumerate() {
            if axis > 2 || seen[axis] {
                return None;
            }
            seen[axis] = true;
            out[axis] = if negative { -from[k] } else { from[k] };
        }
        Some(Self(Vec3::new(out[0], out[1], out[2])))
    }
}

impl<T: Decide> UnitVec3<T> {
    /// **The deciding constructor**: the direction along `v`, or a typed
    /// refusal.
    ///
    /// The decision itself — finiteness first, then underflow, then
    /// which side of zero the length lies on — is
    /// [`decide_unit_direction`]; the three questions and the reason for
    /// their order are documented there. `site` is the K funnel name the
    /// caller owns the value under, exactly as for [`decide_unit_direction`].
    ///
    /// # Errors
    ///
    /// [`UnitVec3Error::NonFiniteLength`] on an overflowed or poisoned
    /// length, [`UnitVec3Error::UnderflowedLength`] on one that
    /// underflowed out of the format, [`UnitVec3Error::Degenerate`] on
    /// a decided-zero one, [`UnitVec3Error::Escalated`] on an in-band
    /// one.
    pub fn new(v: Vec3<T>, site: impl Names, band: Band) -> Result<Self, UnitVec3Error> {
        decide_unit_direction(v, site, band).map(|_| Self::along(v))
    }

    /// **The direction along `v`, its length decided levered at an `f64` arm**:
    /// [`UnitVec3::new`]'s gates on `v`, and its margin `|v| · |arm|`
    /// ([`Margin::levered_between`], one sample under `site`), the levered
    /// vector's length; then the direction of `v` itself. A caller
    /// levering a pure number into a length over an arm it read as a
    /// bound keeps the arm out of the direction it mints, which is a
    /// function of `v` alone at every scalar. An arm's sign is no part
    /// of the length it levers by, so a negative arm decides as its
    /// magnitude.
    ///
    /// # Errors
    ///
    /// [`UnitVec3Error::NonFiniteLength`] for an arm whose square is not
    /// finite (no levered length of a unit-scale vector is then a
    /// number); otherwise [`UnitVec3::new`]'s gates on `v` and its
    /// refusals of the levered length.
    pub fn new_scaled(
        v: Vec3<T>,
        arm: impl Into<ArmEnds>,
        site: impl Names,
        band: Band,
    ) -> Result<Self, UnitVec3Error> {
        let arm = arm.into().magnitude();
        if !arm.longest().length().powi(2).is_finite() {
            return Err(UnitVec3Error::NonFiniteLength);
        }
        decide_direction_by(v, site, band, |v| Margin::levered_between(v.norm(), arm))
            .map(|_| Self::along(v))
    }

    /// **The deciding constructor for a dimensionless vector**: a
    /// carrier's unit-at-rest normal or axis, read as direction
    /// cosines. [`UnitVec3::new`]'s norm is a length; this one's is a
    /// pure number, so the length question is asked of it levered by
    /// `arm` ([`Margin::levered`]), the D4 θ·r form.
    ///
    /// **What the arm must be**: a finite length the band decides
    /// positive (refused otherwise, [`LeveredUnitError::Arm`], decided
    /// under [`UnitDirection::Arm`]), naming a reach over which the
    /// direction is consumed, measured from the pivot its carrier's
    /// position is read at. The finiteness and underflow gates on the
    /// vector, their order and its refusals are
    /// [`decide_unit_direction`]'s.
    ///
    /// **What the witness then says**: `|v|·arm` cleared the band, so
    /// `|v|` cleared `band / arm` — not the band itself. An arm longer
    /// than a metre admits a vector [`UnitVec3::new`] refuses, and one
    /// little longer than the band refuses even a unit vector. For a
    /// given vector a shorter arm only shrinks the margin, so an arm
    /// that under-states the consumed reach never decides positive where
    /// the full reach would not.
    ///
    /// # Errors
    ///
    /// [`LeveredUnitError::Arm`] for an arm that is not a positive
    /// finite length; [`LeveredUnitError::Direction`] with
    /// [`UnitVec3::new`]'s refusal of the levered length.
    pub fn levered(
        v: Vec3<T>,
        site: impl Names,
        band: Band,
        arm: Lever<T>,
    ) -> Result<Self, LeveredUnitError> {
        if !is_finite_length(arm.length()) {
            return Err(LeveredUnitError::Arm(None));
        }
        match decide(UnitDirection::Arm, Margin::of(arm.length()), band) {
            Ok(Sign::Positive) => {}
            Ok(_) => return Err(LeveredUnitError::Arm(None)),
            Err(source) => return Err(LeveredUnitError::Arm(Some(source.erased()))),
        }
        decide_direction_by(v, site, band, |v| Margin::levered(v.norm(), arm))
            .map(|_| Self::along(v))
            .map_err(LeveredUnitError::Direction)
    }
}

impl<T: Real> UnitVec3<T> {
    /// The direction every component of which is poison: a refused
    /// construction's answer.
    fn poisoned() -> Self {
        Self(Vec3::new(crate::poison(), crate::poison(), crate::poison()))
    }

    /// **The direction along the chord `v`, and the chord's length**
    /// ([`Vec3::direction_and_length`]'s, read through its one prescale).
    /// Nothing is decided, so no band and no refusal. A zero chord has no
    /// direction: it reads as poison, beside its true length, zero, which
    /// a span reader refuses typed. A chord with an entry that is not
    /// finite, or whose length overflows the format, has neither: the
    /// direction and the length are both poison, never one component of
    /// them. An overflowing chord of finite entries has a direction the
    /// prescale reads, but it is poisoned with its length all the same: a
    /// chord is the span `(0, |v|)` a segment stands on, and a chord longer
    /// than the format is no segment the kernel holds: its ends stand far
    /// past any session box. A finite direction beside a poisoned length
    /// would only move the refusal to the span's reader.
    #[must_use]
    pub fn chord(v: Vec3<T>) -> (Self, T) {
        let (_, len) = v.direction_and_length();
        let finite = |x: T| {
            x.told_reading()
                .ends()
                .is_some_and(|(lo, hi)| lo.is_finite() && hi.is_finite())
        };
        if finite(len) && finite(v.x) && finite(v.y) && finite(v.z) {
            (Self::along(v), len)
        } else {
            (Self::poisoned(), crate::poison())
        }
    }

    /// **This direction reversed, its zeros positive**: `0 − u`, exact at
    /// every scalar as negation is, except that a zero component is
    /// `+0` rather than [`Neg`]'s `−0`.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self(Vec3::zero() - self.0)
    }

    /// **This direction or its reverse, whichever agrees with `like`**:
    /// [`Vec3::turned_toward`], a scaling by an exact `±1`. An enclosure that
    /// does not decide the sign turns by the hull `[−1, 1]`, whose image holds
    /// both directions.
    #[must_use]
    pub fn turned_toward(self, like: Vec3<T>) -> Self {
        Self(self.0.turned_toward(like))
    }
}

impl UnitVec3<f64> {
    /// **The direction a file's three numbers name**, or `None` where they
    /// name none: a component that is not finite, or all three zero.
    #[must_use]
    pub fn stated(v: Vec3<f64>) -> Option<Self> {
        let made = Self::along(v);
        made.0.x.is_finite().then_some(made)
    }
}

/// Negation is exact at every scalar.
impl<T: Real> Neg for UnitVec3<T> {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl UnitVec3<f64> {
    /// **This direction with each `−0` component read `+0`**
    /// ([`crate::fold_signed_zero`]): the same direction at `f64`, for a
    /// reader that compares bits. It moves no value.
    #[must_use]
    pub fn signed_zeros_folded(self) -> Self {
        UnitVec3(self.0.map(crate::fold_signed_zero))
    }
}

/// **A unit's components walked from `T` to `U`**, `c` each
/// component's image under the walk: this type's, and
/// [`UnitVec2`](super::UnitVec2)'s with its third component zero. Carried as
/// they are between two scalars of one [`Witness`](crate::Witness) kind; from
/// `f64` to `Interval` the unit nearest the stored one, enclosed
/// ([`Real::enclose_unit`]), the box
/// [`UnitVec2::lifted`](super::UnitVec2::lifted) also gives. No walk a caller
/// outside this crate can name crosses into any other target (a direction has
/// no `f64` shadow at an enclosure, [`crate::scalar_map::HoldsNoDirection`]);
/// one that did would be a kernel defect: it fails a debug assertion, and a
/// release build answers the direction poisoned.
pub(in crate::linalg) fn walked_unit<T: Real, U: Real>(c: [U; 3]) -> [U; 3] {
    if T::WITNESS == U::WITNESS {
        return c;
    }
    U::enclose_unit(c).unwrap_or_else(|| {
        debug_assert!(
            false,
            "no read carries a direction into a lane: the target is not a plain enclosure"
        );
        [crate::poison(), crate::poison(), crate::poison()]
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    crate::decisions! {
        /// What this file's rows decide.
        enum UnitVecAsked {
            UnitVecTestLength,
        }
    }

    /// Two unit vectors a sine apart, log-uniform from one down to 1e-15, the
    /// second along the first or against it.
    fn two_near_one_line(rng: &mut test_utils::fuzz::Rng) -> [UnitVec3<f64>; 2] {
        let mut unit = || {
            let v = [0; 3].map(|_| rng.range(-1.0, 1.0));
            UnitVec3::along(Vec3::new(v[0], v[1], v[2]))
        };
        let (u, off) = (unit(), unit());
        let across = u.get().cross(off.get()).normalize();
        let way = if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let lean = across * rng.log_uniform(1e-15, 1.0);
        [u, UnitVec3::along(u.get() * way + lean)]
    }

    /// **The cross of two directions is good to four roundoffs of its own
    /// length at any angle**, near parallel and near antiparallel, against the
    /// stored numbers' own in exact arithmetic. Red where it is
    /// [`Vec3::cross`], whose roundoff is of the unit length.
    #[test]
    fn a_cross_of_two_directions_keeps_its_digits_near_one_line() {
        use crate::test_support::exact;
        let mut rng = test_utils::fuzz::start("cross_near_one_line");
        for _ in 0..test_utils::fuzz::scaled(20_000) {
            let [u, v] = two_near_one_line(&mut rng);
            let read = bits3(u.cross(v)).map(|x| exact(f64::from_bits(x)));
            let [a, b] = [u, v].map(|w| bits3(w.get()).map(|x| exact(f64::from_bits(x))));
            let whole =
                [(1, 2), (2, 0), (0, 1)].map(|(i, j)| a[i].times(&b[j]).minus(&a[j].times(&b[i])));
            let squared = |w: [crate::exact::Dyadic; 3]| {
                let [x, y, z] = w.map(|x| x.times(&x));
                x.plus(&y).plus(&z)
            };
            let off = [0, 1, 2].map(|i| read[i].minus(&whole[i]));
            let allowed = exact(4.0 * crate::UNIT_ROUNDOFF);
            let allowed = squared(whole).times(&allowed.times(&allowed));
            assert!(
                !squared(off).minus(&allowed).sign().is_gt(),
                "{u:?} × {v:?}: {}",
                test_utils::fuzz::replay()
            );
        }
    }

    /// **At a dual the cross is `f64`'s, and its derivative the product
    /// rule's**, `u̇ × v + u × v̇`, as near one line as the value goes: the
    /// tangents are no short difference there.
    #[test]
    fn a_duals_cross_of_two_directions_moves_by_the_product_rule() {
        use crate::Dual;
        let mut rng = test_utils::fuzz::start("dual_cross_near_one_line");
        for _ in 0..test_utils::fuzz::scaled(2_000) {
            let pair = two_near_one_line(&mut rng);
            // Each direction turns: its derivative stands square to it.
            let turns = pair.map(|w| {
                let by = [0; 3].map(|_| rng.range(-1.0, 1.0));
                w.get().cross(Vec3::new(by[0], by[1], by[2]))
            });
            let dual = |i: usize| {
                let (w, by) = (pair[i].get(), turns[i]);
                UnitVec3(Vec3::new(
                    Dual::<f64>::new(w.x, by.x),
                    Dual::new(w.y, by.y),
                    Dual::new(w.z, by.z),
                ))
            };
            let read = dual(0).cross(dual(1));
            let value = Vec3::new(read.x.value, read.y.value, read.z.value);
            assert_eq!(bits3(value), bits3(pair[0].cross(pair[1])));
            let moved = Vec3::new(read.x.deriv, read.y.deriv, read.z.deriv);
            let want = turns[0].cross(pair[1].get()) + pair[0].get().cross(turns[1]);
            assert!(
                (moved - want).norm() < 1e-14,
                "{moved:?} against {want:?}: {}",
                test_utils::fuzz::replay()
            );
        }
    }

    /// Three directions whose first two, or all three, lean off one line or
    /// off one plane by `least` to 1, and the sine at which the line of two
    /// planes square to the first two meets one square to the third (1 where
    /// all three planes are near parallel).
    fn three_leaning(rng: &mut test_utils::fuzz::Rng, least: f64) -> ([UnitVec3<f64>; 3], f64) {
        let mut unit = || {
            let v = [0; 3].map(|_| rng.range(-1.0, 1.0));
            UnitVec3::along(Vec3::new(v[0], v[1], v[2]))
        };
        let (u, off, third) = (unit(), unit(), unit());
        let across = u.get().cross(off.get()).normalize();
        let beside = u.get().cross(across);
        let lean = rng.log_uniform(least, 1.0);
        let second = UnitVec3::along(u.get() + across * lean);
        // The line of the first two runs along `beside`.
        let crossed = third.get().dot(beside).abs();
        match rng.below(4) {
            0 => ([u, second, third], crossed),
            1 => {
                let back = UnitVec3::along(u.get() * -1.0 + across * lean);
                ([u, back, third], crossed)
            }
            2 => {
                let third = UnitVec3::along(u.get() + beside * lean);
                ([u, second, third], 1.0)
            }
            // Each two wide apart, and all three square to one line but for
            // `lean`.
            _ => {
                let round = |turn: f64| {
                    let side = across * libm::cos(turn) + beside * libm::sin(turn);
                    UnitVec3::along(side + u.get() * lean)
                };
                ([0.0, 2.1, 4.2].map(round), lean)
            }
        }
    }

    /// **Where three planes meet is on all three however near parallel they
    /// are**, to a few roundoffs of its distance and the sides, against the
    /// stored numbers in exact arithmetic, whichever plane is named first; and
    /// two of the orders place one point, but where the sides were rounded off
    /// a point as near, which slides along near-parallel planes by that over
    /// their sine. Where a plane nearly holds the line of the other two, it is
    /// over the sine at which that line meets it. Red by Cramer's rule, which
    /// leaves near-parallel planes by a roundoff over their sine, and slides
    /// along them by as much.
    #[test]
    fn three_planes_meet_on_all_three_however_near_parallel() {
        use crate::test_support::exact;
        let mut rng = test_utils::fuzz::start("three_planes_meet");
        for _ in 0..test_utils::fuzz::scaled(20_000) {
            let (normals, over) = three_leaning(&mut rng, 1e-12);
            // Moved alike, as an offset moves them, each its own way, or to a
            // point as near.
            let own = [0; 3].map(|_| rng.range(-1.0, 1.0));
            let way = rng.below(3);
            let sides = match way {
                0 => [own[0]; 3],
                1 => own,
                _ => normals.map(|n| n.get().dot(Vec3::new(own[0], own[1], own[2]))),
            };
            let mut placed: Option<Vec3<f64>> = None;
            for k in 0..3 {
                let of = [0, 1, 2].map(|i| (i + k) % 3);
                let at = UnitVec3::meet(of.map(|i| normals[i]), of.map(|i| sides[i]));
                let allowed = 64.0 * crate::UNIT_ROUNDOFF * (at.norm() + 1.0) / over;
                let first = *placed.get_or_insert(at);
                assert!(
                    way == 2 || (at - first).norm() <= 4.0 * allowed,
                    "{normals:?} at {sides:?}: {at:?} and {first:?}: {}",
                    test_utils::fuzz::replay()
                );
                let x = bits3(at).map(|x| exact(f64::from_bits(x)));
                for (n, side) in normals.iter().zip(sides) {
                    let n = bits3(n.get()).map(|x| exact(f64::from_bits(x)));
                    let [a, b, c] = [0, 1, 2].map(|i| n[i].times(&x[i]));
                    let off = a.plus(&b).plus(&c).minus(&exact(side));
                    let (over, under) = (off.minus(&exact(allowed)), off.plus(&exact(allowed)));
                    assert!(
                        !over.sign().is_gt() && !under.sign().is_lt(),
                        "{normals:?} at {sides:?}: {at:?}: {}",
                        test_utils::fuzz::replay()
                    );
                }
            }
        }
    }

    /// **Two planes moved alike slide a corner by no more than they lean**: a
    /// wall bent by `lean` and a cap, each moved by one length `t`, place the
    /// corner `t·tan(lean/2)` along the wall, to a few roundoffs of `t`, down
    /// to a lean whose square a float cannot hold beside 1.
    #[test]
    fn two_planes_moved_alike_slide_a_corner_by_half_their_lean() {
        for lean in [1e-3, 1e-7, 4e-10, 5e-13] {
            for way in [1.0, -1.0] {
                let bent = UnitVec3::along(Vec3::new(way * lean, 1.0, 0.0));
                let planes = [UnitVec3::exact_y(), bent, UnitVec3::exact_z()];
                for k in 0..3 {
                    let at = UnitVec3::meet([0, 1, 2].map(|i| planes[(i + k) % 3]), [0.1; 3]);
                    let along = 0.1 * way * libm::tan(libm::atan(lean) / 2.0);
                    assert!(
                        (at - Vec3::new(along, 0.1, 0.1)).norm() <= 1e-16,
                        "lean {lean:e}, first {k}: {at:?} against {along:e}"
                    );
                }
            }
        }
    }

    /// **At a dual the meeting point is `f64`'s, and it moves as the planes
    /// do**: `ṅ · x + n · ẋ = ṡ` for each.
    #[test]
    fn a_duals_three_planes_meet_where_they_move_to() {
        use crate::Dual;
        let mut rng = test_utils::fuzz::start("dual_three_planes_meet");
        for _ in 0..test_utils::fuzz::scaled(2_000) {
            let (normals, _) = three_leaning(&mut rng, 1e-2);
            let [sides, moves] = [0; 2].map(|_| [0; 3].map(|_| rng.range(-1.0, 1.0)));
            let turns = normals.map(|n| {
                let by = [0; 3].map(|_| rng.range(-1.0, 1.0));
                n.get().cross(Vec3::new(by[0], by[1], by[2]))
            });
            let at = UnitVec3::meet(
                [0, 1, 2].map(|i| {
                    let (n, by) = (normals[i].get(), turns[i]);
                    UnitVec3(Vec3::new(
                        Dual::<f64>::new(n.x, by.x),
                        Dual::new(n.y, by.y),
                        Dual::new(n.z, by.z),
                    ))
                }),
                [0, 1, 2].map(|i| Dual::new(sides[i], moves[i])),
            );
            let value = Vec3::new(at.x.value, at.y.value, at.z.value);
            assert_eq!(bits3(value), bits3(UnitVec3::meet(normals, sides)));
            let moved = Vec3::new(at.x.deriv, at.y.deriv, at.z.deriv);
            for i in 0..3 {
                let off = turns[i].dot(value) + normals[i].get().dot(moved) - moves[i];
                assert!(
                    off.abs() < 1e-6 * (1.0 + moved.norm() * 1e-2),
                    "{normals:?}: {off:e} at {moved:?}: {}",
                    test_utils::fuzz::replay()
                );
            }
        }
    }

    /// The rule at both ends and at zero: an overflowed or poisoned plain
    /// norm, an underflowed one, an in-format one, and the zero vector,
    /// whose length is the door's own question.
    #[test]
    fn a_length_leaves_the_format_at_either_end_and_not_at_zero() {
        for (v, want) in [
            (
                Vec3::new(1e200, 1e200, 0.0),
                Some(UnitVec3Error::NonFiniteLength),
            ),
            (
                Vec3::new(f64::NAN, 1.0, 0.0),
                Some(UnitVec3Error::NonFiniteLength),
            ),
            (
                Vec3::new(1e-170, 0.0, 0.0),
                Some(UnitVec3Error::UnderflowedLength),
            ),
            (Vec3::new(1e-150, 2e-150, 0.0), None),
            (Vec3::new(3.0, 4.0, 12.0), None),
            (Vec3::new(0.0, 0.0, 0.0), None),
        ] {
            assert_eq!(
                v.checked_direction_and_length()
                    .err()
                    .map(UnitVec3Error::from),
                want,
                "{v:?}"
            );
        }
    }

    fn bits3(v: Vec3<f64>) -> [u64; 3] {
        [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]
    }

    /// **The levered door decides `|v|·arm`, after deciding the arm.**
    /// The same unit normal decides by its arm, and the arm itself is
    /// refused unless it is a positive finite length. The rows that
    /// pin what the witness claims: a vector shorter than the band
    /// passes on a long arm where [`UnitVec3::new`] refuses it, and one
    /// clearing the band refuses on a short one.
    #[test]
    fn the_levered_door_decides_the_arm_then_the_levered_length() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let ask = |v: Vec3<f64>, arm: f64| {
            UnitVec3::levered(
                v,
                crate::test_support::StandIn::Reading,
                band,
                crate::test_support::fixture_lever(arm),
            )
        };
        let z = |len: f64| Vec3::new(0.0, 0.0, len);
        let up = ask(z(1.0), 1e-3)
            .expect("a unit normal over a 1 mm reach")
            .get();
        assert_eq!(bits3(up), bits3(Vec3::unit_z()), "a 1 mm reach");
        for arm in [0.0, -1.0, 1e-10, f64::NAN, f64::INFINITY] {
            assert_eq!(
                ask(z(1.0), arm).err(),
                Some(LeveredUnitError::Arm(None)),
                "arm {arm:e}"
            );
        }
        assert!(
            matches!(ask(z(1.0), 5e-9), Err(LeveredUnitError::Arm(Some(_)))),
            "arm in band"
        );
        assert_eq!(
            ask(z(1e-10), 1.0).err(),
            Some(LeveredUnitError::Direction(UnitVec3Error::Degenerate)),
            "levered below the band"
        );
        assert!(
            matches!(
                ask(z(5e-9), 1.0),
                Err(LeveredUnitError::Direction(UnitVec3Error::Escalated(_)))
            ),
            "levered into the band"
        );
        assert!(
            ask(z(1e-11), 1e3).is_ok(),
            "a long arm admits a sub-band vector"
        );
        assert_eq!(
            UnitVec3::new(z(1e-11), crate::test_support::StandIn::Reading, band).err(),
            Some(UnitVec3Error::Degenerate),
            "which the metre door refuses"
        );
        assert_eq!(
            ask(z(2e-8), 0.01).err(),
            Some(LeveredUnitError::Direction(UnitVec3Error::Degenerate)),
            "and a short arm refuses a vector the metre door admits"
        );
        assert!(UnitVec3::new(z(2e-8), crate::test_support::StandIn::Reading, band).is_ok());
    }

    /// **The four answers the direction door gives, and the two that
    /// a length comparison alone cannot tell apart.**
    ///
    /// A direction whose components are below ~1e-162 squares to
    /// exactly zero, so the norm is exactly zero and the decision
    /// below answers `Zero` DEFINITELY — at every ε, because no
    /// tolerance makes an unrepresentable square nonzero. Refusing it
    /// as `Degenerate` is the right outcome under a false cause: the
    /// vector has a direction, and the recourse is the overflow arm's
    /// (scale the geometry), not "give me a nonzero direction".
    ///
    /// The rows that would stay green under a gate that swallowed the
    /// zero arm are the last two: a vector that really is zero, and
    /// one that is merely SMALLER than the band. Both must keep
    /// `Degenerate`.
    #[test]
    fn the_direction_door_tells_an_underflowed_length_from_a_zero_one() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let ask = |v: Vec3<f64>| {
            decide_unit_direction(v, crate::test_support::StandIn::Reading, band).err()
        };

        for v in [
            Vec3::new(1e-180, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1e-200),
            Vec3::new(1e-320, 1e-320, 0.0),
        ] {
            assert_eq!(
                ask(v),
                Some(UnitVec3Error::UnderflowedLength),
                "{v:?} has a direction its norm cannot measure"
            );
        }

        // The zero vector: no direction to name, and the arm that
        // says so keeps saying it.
        assert_eq!(
            ask(Vec3::new(0.0, 0.0, 0.0)),
            Some(UnitVec3Error::Degenerate)
        );
        // A length the format holds perfectly well and the BAND calls
        // zero. Nothing underflowed; the refusal is the tolerance's.
        assert_eq!(
            ask(Vec3::new(1e-30, 0.0, 0.0)),
            Some(UnitVec3Error::Degenerate)
        );
        // The other end, unmoved, and asked FIRST: an overflowed norm
        // is not a number to ask the underflow question about.
        assert_eq!(
            ask(Vec3::new(1e200, 0.0, 0.0)),
            Some(UnitVec3Error::NonFiniteLength)
        );
        assert_eq!(
            ask(Vec3::new(f64::NAN, 0.0, 0.0)),
            Some(UnitVec3Error::NonFiniteLength)
        );
        // And a direction that HAS a length still normalizes, bit for
        // bit as the bare expression does.
        let good = Vec3::new(3.0, 4.0, 0.0);
        let u = decide_unit_direction(good, crate::test_support::StandIn::Reading, band)
            .expect("a direction with a length");
        let bare = good.normalize();
        assert_eq!(
            bits3(u),
            bits3(bare),
            "the gates are questions, not arithmetic: {u:?} vs {bare:?}"
        );
    }

    /// The constructor is the decision plus the type: it refuses the
    /// lengthless typed, and what it holds is the bare normalization's
    /// bits, at whatever scale the input arrived.
    ///
    /// Every fixture here is off unit by MORE than the assertion's own
    /// tolerance, deliberately: a wobble the f64 grid swallows
    /// (`1.0 + 1e-30` IS `1.0`; `(1e-30, 1e-30, 1.0)` has
    /// `norm_squared` exactly 1) would pass this row without the
    /// normalization ever running.
    #[test]
    fn the_constructor_refuses_the_lengthless_and_normalizes_the_rest() {
        let band = Band::new(1e-6, 1e-3).expect("a well-ordered band");
        assert!(matches!(
            UnitVec3::new(
                Vec3::new(0.0, 0.0, 0.0),
                crate::test_support::StandIn::Reading,
                band
            ),
            Err(UnitVec3Error::Degenerate)
        ));
        // Scale is irrelevant to what comes out: a 1e-12 wobble on a
        // unit input and a 1e6 blow-up both leave unit length.
        for v in [
            Vec3::new(0.0, 0.0, 1.0 + 1e-12),
            Vec3::new(1e-6, 1e-6, 1.0),
            Vec3::new(3e6, 4e6, 0.0),
            Vec3::new(3.0, 4.0, 12.0),
        ] {
            assert!(
                (v.norm() - 1.0).abs() > 1e-15,
                "the fixture {v:?} is already unit, so it would not \
                 exercise the normalization"
            );
            let u = UnitVec3::new(v, crate::test_support::StandIn::Reading, band)
                .expect("a vector with a length")
                .get();
            assert!(
                (u.norm() - 1.0).abs() <= 1e-15,
                "norm {} for {v:?}",
                u.norm()
            );
            assert_eq!(bits3(u), bits3(v.normalize()), "the same divide, for {v:?}");
        }
        // The overflow class: a length that is not a finite NUMBER
        // refuses BEFORE the sign of the length is asked for: an
        // infinite margin is maximally definite to `sign_within`.
        for v in [
            Vec3::new(1e200, 0.0, 0.0),
            Vec3::new(0.0, 1e200, 1e200),
            Vec3::new(f64::INFINITY, 0.0, 0.0),
            Vec3::new(f64::NEG_INFINITY, 0.0, 0.0),
            Vec3::new(f64::NAN, 0.0, 1.0),
        ] {
            assert!(
                matches!(
                    UnitVec3::new(v, crate::test_support::StandIn::Reading, band),
                    Err(UnitVec3Error::NonFiniteLength)
                ),
                "{v:?} must refuse, not normalize"
            );
        }
    }

    /// The refusal text names what happened to the LENGTH and the
    /// recourse that works; an underflowed direction is not the
    /// no-direction refusal, and no smaller ε recovers it.
    #[test]
    fn the_underflow_refusal_names_the_length_and_the_recourse() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let refused = UnitVec3::new(
            Vec3::new(1e-180, 0.0, 0.0),
            crate::test_support::StandIn::Reading,
            band,
        )
        .expect_err("a direction with no measurable length is refused");
        assert_eq!(refused, UnitVec3Error::UnderflowedLength);
        let said = refused.to_string();
        assert!(
            said.starts_with("a direction vector's length underflowed to zero"),
            "the refusal says what happened to the LENGTH: {said}"
        );
        assert!(
            said.contains(crate::predicate::RANGE_RECOURSE),
            "and it names the recourse that works: {said}"
        );
        assert!(
            !said.contains("names no direction"),
            "an underflowed direction is not the no-direction refusal: {said}"
        );
    }

    /// Negation mints the witness, and the minted vector is the bare
    /// arithmetic's bit for bit — including on the zero components,
    /// whose sign flips.
    #[test]
    fn negation_is_the_bare_negation_bit_for_bit() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for v in [
            Vec3::new(3.0, 4.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(-1e-3, 2.5, -7.0),
        ] {
            let u =
                UnitVec3::new(v, crate::test_support::StandIn::Reading, band).expect("a direction");
            assert_eq!(bits3((-u).get()), bits3(-u.get()), "for {v:?}");
            assert_eq!(
                bits3((-(-u)).get()),
                bits3(u.get()),
                "an involution, for {v:?}"
            );
        }
    }

    /// The witness door to the orthonormal basis answers exactly what
    /// the bare construction answers on the same unit vector.
    #[test]
    fn the_witness_orthonormal_basis_is_the_bare_construction() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for v in [
            Vec3::new(3.0, 4.0, 12.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(1.0, -2.0, 0.0),
        ] {
            let u =
                UnitVec3::new(v, crate::test_support::StandIn::Reading, band).expect("a direction");
            let (w1, w2) = u.orthonormal_basis();
            let (b1, b2) = u.get().orthonormal_basis();
            assert_eq!(bits3(w1), bits3(b1), "b1 for {v:?}");
            assert_eq!(bits3(w2), bits3(b2), "b2 for {v:?}");
        }
    }

    /// **The witness at `Dual`**: the value channel is the `f64`
    /// witness bit for bit, and the tangent is the quotient rule's —
    /// the `Dual` division's own association of `d(v/|v|)`, which the
    /// bare `Vec3::normalize` at `Dual` spells identically.
    ///
    /// The closed form `(v̇·n − v·ṅ)/n²` with `ṅ = (v·v̇)/n` is checked
    /// alongside to a rounding tolerance, so the row also says WHICH
    /// derivative the bits are of.
    #[test]
    fn at_dual_the_value_channel_is_the_f64_witness_and_the_tangent_is_the_quotient_rules() {
        use crate::dual::Dual;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let v = Vec3::new(3.0, -4.0, 12.0);
        let seed = Vec3::new(0.5, -1.25, 2.0);
        let vd = Vec3::new(
            Dual::new(v.x, seed.x),
            Dual::new(v.y, seed.y),
            Dual::new(v.z, seed.z),
        );
        let u = UnitVec3::new(v, crate::test_support::StandIn::Reading, band)
            .expect("a direction")
            .get();
        let ud = UnitVec3::new(vd, crate::test_support::StandIn::Reading, band)
            .expect("a direction at Dual")
            .get();
        let value = Vec3::new(ud.x.value, ud.y.value, ud.z.value);
        let tangent = Vec3::new(ud.x.deriv, ud.y.deriv, ud.z.deriv);
        assert_eq!(
            bits3(value),
            bits3(u),
            "the value channel is the f64 witness"
        );
        let bare = vd.normalize();
        let bare_tangent = Vec3::new(bare.x.deriv, bare.y.deriv, bare.z.deriv);
        assert_eq!(
            bits3(tangent),
            bits3(bare_tangent),
            "the tangent is the Dual division's quotient rule"
        );
        let n = v.norm();
        let n_dot = v.dot(seed) / n;
        let closed = (seed * n - v * n_dot) / (n * n);
        assert!(
            (tangent - closed).norm() <= 1e-15,
            "the quotient rule's derivative: {tangent:?} vs {closed:?}"
        );
    }

    /// **An escalated direction length ends in the lever, and notes a
    /// poisoned margin**: the length is a gauge, so an in-band margin
    /// carries the lever alone and an unreadable one adds the note.
    #[test]
    fn an_escalated_length_ends_in_the_lever_and_notes_a_poisoned_margin() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let render = |margin: f64| {
            let i = crate::k_stats::decide(
                UnitVecAsked::UnitVecTestLength,
                crate::predicate::Margin::of(margin),
                band,
            )
            .unwrap_err()
            .erased();
            UnitVec3Error::Escalated(i).to_string()
        };
        let lever = crate::predicate::COINCIDENCE_RECOURSE;
        let in_band = render(0.5 * (band.zero() + band.escalate()));
        assert!(
            in_band.ends_with(&format!(". Recourse: {lever}")),
            "in band: the lever alone: {in_band}"
        );
        let poisoned = render(f64::NAN);
        assert!(
            poisoned.ends_with(&format!(
                ". Recourse: {lever}; {}",
                crate::predicate::UNREADABLE_MARGIN_NOTE
            )),
            "poisoned: the lever, then the note: {poisoned}"
        );
    }
}

// The enclosure scalar's rows: an enclosure that contains unit length
// is a direction, an overflowed enclosure stays sound, only a length
// the enclosure DECIDES is zero refuses, and an enclosure that merely
// cannot tell escalates rather than refusing.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod interval_tests {
    use super::{Band, Decide, Real, Sign, UnitVec3, UnitVec3Error, Vec3};
    use crate::interval::Interval;
    use crate::test_support::RawEnds as _;

    /// **The read at a box encloses the unit vector along every vector in
    /// it, and no more than each component's range**: over drawn boxes,
    /// each component's bracket holds that component of the unit vector
    /// along each corner and along the middle, and each of its two ends is
    /// some corner's component to `4ε`. Red under the plain quotient, whose
    /// brackets are wider than the range.
    #[test]
    fn a_boxs_read_is_each_components_range() {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut draw = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            #[allow(clippy::cast_precision_loss, reason = "a draw in [-1, 1)")]
            let x = (seed >> 11) as f64 / (1_u64 << 52) as f64 - 1.0;
            x
        };
        let mut narrower = 0_u32;
        for _ in 0..500 {
            let at = [draw(), draw(), draw()].map(|x| x * 3.0);
            let half = [draw(), draw(), draw()].map(|x| x.abs() * 0.05);
            // Off the coordinate planes, where the range's end is on a face
            // of the box and not at a corner.
            if at.iter().any(|x| x.abs() < 0.1) {
                continue;
            }
            let of = |k: usize| Interval::from_bounds(at[k] - half[k], at[k] + half[k]);
            let boxed = Vec3::new(of(0), of(1), of(2));
            let got = UnitVec3::along(boxed).get();
            let got = [got.x, got.y, got.z];
            let plain = boxed.normalize();
            let plain = [plain.x, plain.y, plain.z];
            let mut range = [(f64::INFINITY, f64::NEG_INFINITY); 3];
            for corner in 0..8_u32 {
                let end = |k: usize| {
                    if corner >> k & 1 == 0 {
                        of(k).lo()
                    } else {
                        of(k).hi()
                    }
                };
                let u = Vec3::new(end(0), end(1), end(2)).normalize();
                for (r, x) in range.iter_mut().zip([u.x, u.y, u.z]) {
                    *r = (r.0.min(x), r.1.max(x));
                }
            }
            let mid = Vec3::new(at[0], at[1], at[2]).normalize();
            for (k, m) in [mid.x, mid.y, mid.z].into_iter().enumerate() {
                let (lo, hi) = range[k];
                let slack = 4.0 * f64::EPSILON;
                assert!(got[k].lo() <= m && m <= got[k].hi(), "the middle's {k}");
                assert!(
                    got[k].lo() <= lo + slack && hi - slack <= got[k].hi(),
                    "component {k} of {boxed:?}: {:?} holds {:?}",
                    got[k],
                    range[k]
                );
                assert!(
                    lo - got[k].lo() <= slack && got[k].hi() - hi <= slack,
                    "component {k} of {boxed:?}: {:?} is {:?} and no more",
                    got[k],
                    range[k]
                );
                narrower += u32::from(plain[k].lo() < got[k].lo() - 1e-6);
            }
        }
        assert!(narrower > 100, "the plain quotient is wider: {narrower}");
    }

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// An enclosure that CONTAINS unit length is a direction — the
    /// widths interval arithmetic carries are not a reason to refuse —
    /// and what comes back DECIDES unit at the band.
    ///
    /// The assertion direction is deliberate. "Not definitely off
    /// unit" would be satisfied by every degradation, including a
    /// normalization that never ran on a wide enough input: a claim
    /// that gets easier as the enclosure gets worse is not evidence.
    /// `Ok(Sign::Zero)` on `‖u‖ − 1` is the opposite — it holds only
    /// while the whole enclosure sits inside the band, so it fails
    /// loudly if the normalization is skipped, if the result is
    /// collapsed, or if the enclosure blows up. Both fixtures are
    /// therefore tight; the price is that this row says nothing about
    /// SLOPPY enclosures, which the escalation row below covers.
    #[test]
    fn an_enclosure_containing_unit_length_passes() {
        // Straddles unit length; a scale away from it.
        let wobbled = Vec3::new(
            Interval::from_bounds(-1e-13, 1e-13),
            Interval::from_bounds(-1e-13, 1e-13),
            Interval::from_bounds(1.0 - 1e-13, 1.0 + 1e-13),
        );
        let scaled = Vec3::new(
            Interval::from_f64(3e4),
            Interval::from_f64(4e4),
            Interval::from_bounds(-1e-9, 1e-9),
        );
        for v in [wobbled, scaled] {
            let u = UnitVec3::new(v, crate::test_support::StandIn::Reading, band())
                .expect("an enclosure with a length")
                .get();
            let off = u.norm() - Interval::from_f64(1.0);
            assert_eq!(
                off.sign_within(band()).map(|d| d.sign),
                Ok(Sign::Zero),
                "the normalized enclosure must DECIDE unit length: {off:?}"
            );
        }
    }

    /// The overflow class at the enclosure scalar, stated honestly: an
    /// interval whose norm overflows still ENCLOSES the true length,
    /// so it is not unsound and the constructor does not refuse it —
    /// what it loses is precision, and the loss surfaces downstream as
    /// an escalation rather than as a definite wrong sign. Poison is
    /// the arm that does bite here: an empty/NaI component has no
    /// length at all.
    #[test]
    fn an_overflowed_enclosure_stays_sound_and_poison_refuses() {
        let huge = Vec3::new(
            Interval::from_f64(1e200),
            Interval::from_f64(0.0),
            Interval::from_f64(0.0),
        );
        let u = UnitVec3::new(huge, crate::test_support::StandIn::Reading, band())
            .expect("an overflowing enclosure still encloses its direction")
            .get();
        // Containment, the interval contract: unit length is inside
        // what comes back, so nothing downstream can certify a wrong
        // side from it.
        let off = u.norm() - Interval::from_f64(1.0);
        assert!(
            !matches!(
                off.sign_within(band()).map(|d| d.sign),
                Ok(Sign::Positive | Sign::Negative)
            ),
            "an overflowed enclosure must not DECIDE off-unit: {off:?}"
        );
        let poisoned = Vec3::new(
            Interval::from_f64(f64::NAN),
            Interval::from_f64(0.0),
            Interval::from_f64(1.0),
        );
        assert!(
            matches!(
                UnitVec3::new(poisoned, crate::test_support::StandIn::Reading, band()),
                Err(UnitVec3Error::NonFiniteLength)
            ),
            "a poisoned component names no direction"
        );
    }

    /// A DECIDED zero length refuses; an enclosure that straddles the
    /// band escalates instead of picking an arm.
    #[test]
    fn a_decided_zero_refuses_and_a_straddling_enclosure_escalates() {
        let zero = Vec3::new(
            Interval::from_f64(0.0),
            Interval::from_f64(0.0),
            Interval::from_f64(0.0),
        );
        assert!(
            matches!(
                UnitVec3::new(zero, crate::test_support::StandIn::Reading, band()),
                Err(UnitVec3Error::Degenerate)
            ),
            "a length the enclosure decides is zero"
        );
        let straddling = Vec3::new(
            Interval::from_f64(0.0),
            Interval::from_f64(0.0),
            Interval::from_bounds(0.0, 1e-7),
        );
        assert!(
            matches!(
                UnitVec3::new(straddling, crate::test_support::StandIn::Reading, band()),
                Err(UnitVec3Error::Escalated(_))
            ),
            "an enclosure that cannot tell escalates"
        );
        // Its sentence names the decision and offers only the levers a
        // direction door has: no door that mints this witness takes a
        // declaration.
        let said = UnitVec3::new(straddling, crate::test_support::StandIn::Reading, band())
            .map(|_| ())
            .unwrap_err()
            .to_string();
        assert!(
            said.contains("whether a direction has any length is undecided"),
            "{said}"
        );
        assert!(
            said.contains(crate::predicate::COINCIDENCE_RECOURSE),
            "{said}"
        );
        assert!(!said.contains("declare"), "{said}");
    }

    /// **The underflow gate is a POINT-scalar gate**, exactly as the
    /// finiteness gate is, and this row is what says so.
    ///
    /// A `1e-180` component squares to zero at `f64`, so the norm is
    /// exactly zero and the direction is unrecoverable. At the
    /// enclosure scalar the same component squares to `[0, 1e-323]`
    /// and the norm comes back `[0, 3.1e-162]` — an enclosure that
    /// still CONTAINS the true length. Nothing underflowed out of the
    /// format; the enclosure is simply wide, and refusing it here
    /// would refuse a sound enclosure for being wide.
    ///
    /// So this scalar goes on deciding against the band, and for this
    /// input the band answers `Degenerate` — the whole enclosure sits
    /// inside it. That is the pinned claim, and it is the one that
    /// distinguishes a no-op gate from a gate that fires: an
    /// `UnderflowedLength` here would mean the value channel had been
    /// swapped for a bracket read.
    #[test]
    fn an_underflowed_component_does_not_fire_the_gate_at_the_enclosure_scalar() {
        let tiny = Interval::from_f64(1e-180);
        let zero = Interval::from_f64(0.0);
        assert_eq!(
            UnitVec3::new(
                Vec3::new(tiny, zero, zero),
                crate::test_support::StandIn::Reading,
                band()
            )
            .err(),
            Some(UnitVec3Error::Degenerate),
            "the enclosure lane decides against the band, as it did before"
        );
        // And the reason, measured: the enclosed norm is not the
        // point scalar's exact zero.
        let n = Vec3::new(tiny, zero, zero).norm();
        assert!(
            crate::test_support::RawEnds::hi(n) > 0.0,
            "the enclosure retains the length the f64 lane loses"
        );
        // The zero vector is still the zero vector here too.
        assert_eq!(
            UnitVec3::new(
                Vec3::new(zero, zero, zero),
                crate::test_support::StandIn::Reading,
                band()
            )
            .err(),
            Some(UnitVec3Error::Degenerate)
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod new_scaled_rows {
    use super::{Band, UnitVec3, UnitVec3Error, Vec3};
    use crate::interval::Interval;
    use crate::test_support::fixture_lever;

    /// **The levered length is decided as `|v · arm|` was, over the arm
    /// grid**: a unit-scale `v` levered at an ordinary arm mints its
    /// direction; an arm that puts the length inside the zero band, or
    /// between the band's edges, refuses or escalates; a negative arm is
    /// its magnitude; a non-finite or NaN arm, or one whose square
    /// overflows, is no length. Each at `f64` and at a point `Interval`.
    #[test]
    fn new_scaled_decides_the_levered_length_at_each_arm() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        fn rows<T: crate::predicate::Decide>(label: &str, band: Band) {
            let v = Vec3::new(T::from_f64(0.6), T::from_f64(0.8), T::from_f64(0.0));
            let at = |arm: f64| {
                UnitVec3::new_scaled(
                    v,
                    fixture_lever(arm),
                    crate::test_support::StandIn::Reading,
                    band,
                )
            };
            assert!(at(1.0).is_ok(), "{label}: an ordinary arm");
            assert!(at(-1.0).is_ok(), "{label}: a negative arm is its magnitude");
            assert!(
                matches!(at(0.0), Err(UnitVec3Error::Degenerate)),
                "{label}: zero"
            );
            assert!(
                matches!(at(1e-10), Err(UnitVec3Error::Degenerate)),
                "{label}: in the zero band"
            );
            assert!(
                matches!(at(5e-9), Err(UnitVec3Error::Escalated(_))),
                "{label}: between the edges"
            );
            for arm in [f64::INFINITY, f64::NEG_INFINITY, 1e300, f64::MAX, f64::NAN] {
                assert!(
                    matches!(at(arm), Err(UnitVec3Error::NonFiniteLength)),
                    "{label}: arm {arm:e} levers no length"
                );
            }
        }
        rows::<f64>("f64", band);
        rows::<Interval>("interval", band);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod stored_rows {
    use super::{UnitVec3, Vec3};
    use crate::dual::Dual64;
    use crate::interval::Interval;
    use crate::linalg::{Point3, Reflection, RigidMotion};
    use crate::real::Real;
    use crate::test_support::RawEnds as _;
    use geom_core::scalar_map::Included as _;

    fn bits(v: Vec3<f64>) -> [u64; 3] {
        [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]
    }

    /// **A stated direction is any three finite numbers with a length**: a
    /// chord five long reads `(0.6, 0, 0.8)`. The zero vector and numbers that
    /// are not finite name none.
    #[test]
    fn a_stated_direction_is_any_vector_with_a_length() {
        let v = Vec3::new(3.0, 0.0, 4.0);
        let d = UnitVec3::stated(v).expect("a chord names a direction");
        assert_eq!(bits(d.get()), bits(Vec3::new(0.6, 0.0, 0.8)), "read unit");
        for (what, v) in [
            ("the zero vector", Vec3::new(0.0, 0.0, 0.0)),
            ("a NaN", Vec3::new(f64::NAN, 0.0, 1.0)),
            ("an infinity", Vec3::new(f64::INFINITY, 0.0, 0.0)),
        ] {
            assert!(UnitVec3::stated(v).is_none(), "{what}: no direction");
        }
    }

    /// **A vector with no direction reads as poison in every build**: the
    /// zero vector, a NaN and an infinite entry, whole; a chord whose
    /// length overflowed or with an infinite entry is poison with its
    /// length too, and a zero chord's direction is poison beside its
    /// length, zero. Red under a chord keeping a half-poisoned direction.
    #[test]
    fn a_vector_with_no_direction_reads_as_poison() {
        let poisoned = |u: UnitVec3<f64>| {
            let u = u.get();
            u.x.is_nan() && u.y.is_nan() && u.z.is_nan()
        };
        for v in [
            Vec3::zero(),
            Vec3::new(f64::NAN, 0.0, 1.0),
            Vec3::new(f64::INFINITY, 1.0, 0.0),
        ] {
            assert!(poisoned(UnitVec3::along(v)), "{v:?}");
        }
        for (v, what) in [
            (
                Vec3::new(1.7e308, 1.7e308, 0.0),
                "a chord whose length overflows",
            ),
            (Vec3::new(f64::INFINITY, 1.0, 0.0), "an infinite entry"),
        ] {
            let (d, len) = UnitVec3::chord(v);
            assert!(poisoned(d) && len.is_nan(), "{what}: {d:?}, {len}");
        }
        let (d, len) = UnitVec3::chord(Vec3::new(0.0, 0.0, 0.0));
        assert!(poisoned(d) && len == 0.0, "a zero chord: {d:?}, {len}");
    }

    /// **A direction moved ten thousand times reads unit**: by a
    /// rotation, then by a reflection. Its length stays within `2ε` of one;
    /// the same products left as computed drift past `8ε`. Red under a move
    /// that stores the image it computed.
    #[test]
    fn a_direction_moved_many_times_reads_unit() {
        let motion =
            RigidMotion::rotation(UnitVec3::along(Vec3::new(1.0, 2.0, 3.0)), 0.7_f64).unwrap();
        let mirror =
            Reflection::across_unit(Point3::origin(), UnitVec3::along(Vec3::new(-0.3, 0.5, 0.9)));
        for reflected in [false, true] {
            let mut d = UnitVec3::along(Vec3::new(0.2, -0.5, 0.7).normalize());
            let (mut plain, mut worst) = (d.get(), 0.0_f64);
            for _ in 0..10_000 {
                d = motion.turn(d);
                plain = motion.linear() * plain;
                if reflected {
                    d = mirror.turn(d);
                    plain = mirror.to_affine().linear * plain;
                }
                assert!((d.get().norm() - 1.0).abs() <= 2.0 * f64::EPSILON, "{d:?}");
                worst = worst.max((plain.norm() - 1.0).abs());
            }
            assert!(worst > 8.0 * f64::EPSILON, "the row's reach: {worst:e}");
        }
    }

    /// **A stored direction stored again is the same direction, bit for
    /// bit**: over drawn vectors, each made, printed to ten digits and made,
    /// turned, and reflected. Red with the plain quotient taken once, under
    /// which about a third of them move at each reading and some for ever.
    #[test]
    fn a_direction_stored_again_keeps_every_bit() {
        let bits = |d: UnitVec3<f64>| d.get().to_array().map(f64::to_bits);
        let mut rng = test_utils::fuzz::start("unit_vec::stored_again");
        let (mut moved_plain, mut asked) = (0, 0);
        for _ in 0..test_utils::fuzz::scaled(5_000) {
            let mut draw = || {
                let s = rng.range(-9.0, 9.0).exp();
                Vec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                ) * s
            };
            let (v, axis) = (draw(), UnitVec3::along(draw()));
            let made = UnitVec3::along(v);
            let printed = made.get().map(|x| (x * 1e10).round() / 1e10);
            let turn = RigidMotion::rotation(axis, v.x).unwrap();
            for d in [
                made,
                UnitVec3::along(printed),
                turn.turn(made),
                Reflection::across_unit(Point3::origin(), axis).turn(made),
            ] {
                asked += 1;
                let again = UnitVec3::along(d.get());
                assert_eq!(
                    bits(again),
                    bits(d),
                    "{d:?}; {}",
                    test_utils::fuzz::replay()
                );
                assert!((d.get().norm() - 1.0).abs() <= 2.0 * f64::EPSILON, "{d:?}");
                let once = v.normalize();
                moved_plain += usize::from(!once.equals_exactly(once.normalize()));
            }
        }
        assert!(
            moved_plain * 10 > asked,
            "the row's reach: {moved_plain} of {asked}"
        );
    }

    /// **A move that rounds nothing leaves the numbers as they are, up to
    /// order and sign**: a translation, a half turn, the axes relabelled,
    /// and a mirror in each coordinate plane. Red under an exact move that
    /// divides.
    #[test]
    fn an_exact_move_keeps_a_directions_numbers() {
        let magnitudes = |d: UnitVec3<f64>| {
            let mut m = d.get().to_array().map(|x| x.abs().to_bits());
            m.sort_unstable();
            m
        };
        let o = Point3::<f64>::origin();
        for k in 1..500_u32 {
            let t = f64::from(k);
            let d = UnitVec3::along(Vec3::new((1.3 * t).sin(), (0.7 * t).cos(), (2.1 * t).sin()));
            let shifted = RigidMotion::translation(Vec3::new(t, 0.1, -3.0)).unwrap();
            assert!(
                shifted.turn(d).get().equals_exactly(d.get()),
                "shifted {d:?}"
            );
            for turn in [
                RigidMotion::half_turn_x(),
                RigidMotion::axes_yz(o),
                RigidMotion::axes_zx(o),
            ] {
                assert_eq!(magnitudes(turn.turn(d)), magnitudes(d), "turned {d:?}");
            }
            for n in [
                UnitVec3::exact_x(),
                UnitVec3::exact_y(),
                UnitVec3::exact_z(),
            ] {
                let got = Reflection::across_unit(o, n).turn(d);
                assert_eq!(magnitudes(got), magnitudes(d), "mirrored {d:?}");
            }
        }
    }

    /// **A moved line's end is its moved vertex as a form, and a swung
    /// direction its combination**: under a turn by an angle that is a
    /// parameter, and under the motion squared from an axis that a parameter
    /// leans, a line's point at a length that is a parameter less the moved
    /// end decides `Zero` in each component by its form, with no numeric
    /// decision; and so does a direction swung in the squared motion's frame
    /// ([`RigidMotion::swing`]) less the combination of its axes. Red on the
    /// squared motion where a move divides by the image's length, and where
    /// a swing does: the root of that length does not fold to one there,
    /// since the symbolic tier does not know a frame's axes orthonormal. On
    /// a turn it folds.
    #[test]
    fn a_moved_lines_end_is_its_moved_vertex_as_a_form() {
        use crate::linalg::{SwingPlane, UnitVec2};
        use crate::predicate::{Band, Decide, Sign};
        use crate::sym::with_session_rules;
        use crate::{ParamSymbol, Sym, SymRules};
        type S = Sym<Interval>;
        let budget = crate::SymBudget {
            max_terms: 512,
            max_degree: 16,
        };
        let (signs, count) = with_session_rules(budget, SymRules::shipped(), || {
            let lit = |x: f64| S::from_f64(x);
            let param = |name, lo, hi| {
                S::param(
                    ParamSymbol::new(test_utils::symbol_id(name)),
                    Interval::from_bounds(lo, hi),
                )
            };
            let (length, angle) = (param("length", 1.9, 2.1), param("angle", 0.6, 0.7));
            let p = Point3::new(lit(0.3), lit(-1.2), lit(0.8));
            let d = UnitVec3::along(Vec3::new(lit(1.0), lit(2.0), lit(-0.5)));
            let axis = UnitVec3::along(Vec3::new(lit(0.2), lit(-0.3), lit(1.0)));
            let turn = RigidMotion::rotation(axis, angle).unwrap();
            let leaning = Vec3::new(lit(0.1), param("lean", 0.6, 0.7), lit(1.0));
            let along_x = Vec3::new(lit(1.0), lit(0.2), lit(0.0));
            let squared = RigidMotion::squared(Point3::origin(), leaning, along_x);
            let band = Band::linear(crate::Tol::witness()).unwrap();
            let signs =
                |v: Vec3<S>| [v.x, v.y, v.z].map(|m| m.sign_within(band).map(|s| s.sign).ok());
            let moved = [turn, squared].map(|m| {
                let on = m.transform_point(p) + m.turn(d).get() * length;
                signs(on - m.transform_point(p + d.get() * length))
            });
            let by = UnitVec2::of_angle(param("azimuth", 0.4, 0.5));
            let axes = squared.linear();
            let swung = [
                (SwingPlane::Meridian, axes.c2, axes.c0),
                (SwingPlane::Azimuth, axes.c0, axes.c2.cross(axes.c0)),
            ]
            .map(|(plane, a, b)| {
                signs(squared.swing(plane, by).get() - (a * by.get().x + b * by.get().y))
            });
            [moved, swung]
        });
        assert_eq!(signs, [[[Some(Sign::Zero); 3]; 2]; 2], "{count:?}");
        assert_eq!(count.numeric, 0, "{count:?}");
    }

    /// **A file's three numbers name a direction wherever one can be made
    /// along them**: at lengths whose squares leave the format too. A zero
    /// vector and one with a component that is not finite name none.
    #[test]
    fn stated_numbers_name_a_direction_at_any_finite_length() {
        for scale in [1e160, 1.0, 1e-170, 5e-324] {
            let d = UnitVec3::stated(Vec3::new(scale, 0.0, 0.0)).unwrap();
            assert_eq!(d.get().to_array(), [1.0, 0.0, 0.0], "{scale:e}");
        }
        for v in [
            Vec3::zero(),
            Vec3::new(f64::INFINITY, 0.0, 1.0),
            Vec3::new(0.0, f64::NAN, 1.0),
        ] {
            assert!(UnitVec3::stated(v).is_none(), "{v:?}");
        }
    }

    /// **A direction's lift, per target**: at `Interval` it encloses the
    /// `f64` read within `4ε`, and into a dual it is a constant.
    #[test]
    fn a_direction_lifts_to_its_enclosure_and_to_a_constant() {
        let d = UnitVec3::stated(Vec3::new(1.0, -2.0, 3.5)).unwrap();
        let read = d.get();
        let at = d.included::<Interval>().get();
        for (e, x) in [(at.x, read.x), (at.y, read.y), (at.z, read.z)] {
            assert!(e.lo() <= x && x <= e.hi(), "the enclosure holds {x}: {e:?}");
            assert!(e.hi() - e.lo() <= 4.0 * f64::EPSILON, "{e:?}");
        }
        let constant = d.fixture_at(Dual64::constant).get();
        assert!(constant.x.value == read.x && constant.x.deriv == 0.0);
    }

    /// **At a dual the read's derivative is the quotient's**: along
    /// `(cos t, sin t, 0)·(1 + t)` the read turns at rate one whatever the
    /// length does. Red under a read that keeps the stored derivative.
    #[test]
    fn the_reads_derivative_is_the_directions() {
        let t = Dual64::variable(0.3);
        let (s, c) = t.sin_cos();
        let long = Dual64::constant(1.0) + t;
        let got = UnitVec3::along(Vec3::new(c * long, s * long, Dual64::constant(0.0))).get();
        assert!(
            (got.x.deriv + s.value).abs() <= 4.0 * f64::EPSILON,
            "{got:?}"
        );
        assert!(
            (got.y.deriv - c.value).abs() <= 4.0 * f64::EPSILON,
            "{got:?}"
        );
    }
}
