//! The PATHS authoring algebra (LIB-U2 PR-1): typed profile-loop
//! authoring in which **accidental tangency is unrepresentable,
//! intended tangency is exact by construction, and every authored
//! point lies on the final path, authored once** — the ratified design
//! of `docs/PATHS-DESIGN.md` §§1–7, lowered to the existing v1 form
//! (vertices and segments, as a [`ProfileLoop`](crate::ProfileLoop)
//! holds them), each segment with the directions its verb recorded and
//! the loop with the joints it constructed tangent, as a
//! [`ConstructedLoop`].
//!
//! # The binding lattice
//!
//! A [`PartialPath<T, P, A>`]'s tip typestate is exactly which of
//! {position, angle} it has bound (PATHS-DESIGN §2):
//!
//! - **Open** = `PartialPath<T, NoPos, NoAng>` — every fillet's freshly
//!   opened arrival side.
//! - **Point** = `PartialPath<T, HasPos<F>, NoAng>` — two flavors in
//!   the position marker: [`Plain`] (no incoming carrier: [`start`]`(p)`,
//!   a fillet arrival's `.at(p)`) and [`WithIncoming`] (a leg end —
//!   position plus the leg's incoming end tangent as read-only
//!   intrinsic data).
//! - **Angle** = `PartialPath<T, NoPos, HasAng>` — a fillet arrival
//!   bound angle-first.
//! - **Directed** = `PartialPath<T, HasPos<F>, HasAng>` — the state
//!   [`fillet`](PartialPath::fillet) and every DIRECTED leg consume.
//!
//! The OUTGOING angle is a binding slot, set at most once per side (a
//! second director on a Directed tip is ill-typed); the INCOMING direction
//! is never a slot — it is intrinsic data on a leg end, consultable by
//! [`tangent`](PartialPath::tangent) / [`turn`](PartialPath::turn), the
//! junction check and `lands_on_ray` (a directed straight leg's on-ray
//! reading, PATHS-DESIGN §2c), settable by nothing.
//!
//! # Closure
//!
//! [`Start`] is a first-class directed-point value — the bound entry.
//! Using it is closing, structurally: `line_to(Start)`,
//! `arc_to(Bulge { p: Start, b })`, `.tangent().arc_to(End { p: Start })`,
//! `arc_onto(Start.arrives(toward(dx, dy)))`, and the seam fillet
//! `.angle(θ).fillet(r).to(Start)`. There is deliberately no `close()`
//! alias. The entry authors the first side; the seam is authored once,
//! at the back, by the verb that targets `Start` — a leading
//! `.fillet`/`.tangent()` is ill-typed (they need a bearing the entry
//! lacks).
//!
//! The seam's own junction is the one declaration that cannot ride a
//! departing leg, because the arriving leg is authored LAST. It rides
//! the TARGET, and it classifies the JOINT rather than the leg:
//! [`Start::arrives_tangent`] declares that the seam's joint is a
//! TANGENT joint, and EVERY closing verb takes it. It is CHECKED where
//! the arriving leg's data fix its end direction, and SUPPLIES that
//! direction where they leave it free (`arc_onto`, the `Via` arrival).
//! The check reads
//! the arriving direction and `Start`'s own direction and nothing else
//! — never whether the two carriers are the same, which is the ruling
//! of 2026-09-02: every zero-turn joint is a tangent joint (D1).
//! Not constructed, a tangent seam refuses [`PathError::SeamTurnWithinTolerance`]
//! from every closing verb.
//!
//! # Lowering
//!
//! Elaboration is strictly forward, single pass, seam last
//! (PATHS-DESIGN §5): each verb resolves its geometry from its own
//! arguments plus already-bound state, in closed form (no iteration
//! anywhere), and emits [`ProfileLoop`](crate::ProfileLoop) vertices exactly as the
//! equivalent raw vertex-and-bulge chain would — the line×line
//! fillet trim geometry is literally shared code
//! (`sugar::line_line_fillet_trims`), so the two doors emit
//! bit-identical fillet geometry. Nothing is trusted because the
//! algebra produced it: the lowered loop's shape and joints are
//! validated as a table's are ([`crate::ConstructedProfile`]), and its
//! arcs' consistency, which validation does not decide again for a
//! constructed loop, holds over the reals by its construction and is
//! checked at the scalar it was built in, by an exact scalar's
//! registered identities or by this door reading a point scalar's
//! stored arc back against what was authored before it stores it.
//!
//! One canonicalization is worth naming (it defines which coordinates
//! the authoring determines *exactly*, the differential tests' bit
//! contract): a fillet's trim geometry is computed against the two
//! sides' **anchors** (the incoming ray's origin and the arrival
//! side's anchor), so `line_line_fillet_trims(origin, corner, anchor,
//! r, σ)` — matching a hand author's raw `fillet(corner, anchor,
//! r)` bit-for-bit whenever the ray origin is the chain head, which is
//! every case except a side squeezed between two fillets (where the
//! head is the previous trim point, mathematically on the same
//! carrier; exact inputs still agree exactly).
//!
//! # Refusals
//!
//! Compile-time, from the lattice: double director; `fillet` and the
//! DIRECTED legs from non-Directed tips, a leg end among them; `.tangent()`
//! on a plain point; leading `.fillet`/`.tangent()`; use after close
//! (closing verbs consume the path and return the loop). Typed runtime
//! errors, from geometry — the lattice guarantees the authoring, never the
//! geometry: see [`PathError`]. Never a panic (evaluation code is total;
//! every decision goes through the reified-predicate funnel).
//!
//! The run-global tolerance (D4 ¶1's one ε per run) supplies ε_input
//! for every junction classification, reached through the [`Tol`]
//! witness the caller passes in — the ratified surface has no per-call
//! tolerance VALUE slot, and the witness is not one: it names the
//! dependence without being able to carry a different ε.
//!
//! # Vocabulary growth (LIB-G1)
//!
//! Five constructors added under the PROFILES-V2 VQ1(b) ruling — the
//! algebra grows until the persisted corpus authors fully — and
//! documented as the §2 addendum of `docs/PATHS-DESIGN.md`:
//!
//! - [`circle`] — the closed-carrier PROGRAM FORM. Not a chain: it
//!   authors no seam, so PQ4 is untouched, and the conventional split
//!   is its private lowering.
//! - the `Via { q, p }` and `Center { c, winding, p }` modes of
//!   [`arc_to`](PartialPath::arc_to) — the arc through a point, and
//!   the arc about a centre with a structural winding (equidistance
//!   checked, never repaired). §2c unified them with `Bulge { p, b }`
//!   into the one sharp arc leg.
//! - `to(anchor)` on a bound arrival direction — the **far-end
//!   anchor**: the arrival side ends AT its authored anchor, with no
//!   synthetic mid-side point and no measured length.
//! - [`toward`](PartialPath::toward) — the direction-valued director:
//!   axis-aligned rays are exact, where `.angle(θ)` round-trips through
//!   `sin_cos`.
//!
//! Two exactness contracts hold across all five. **Authored points are
//! stored verbatim**: every point the author types is emitted as itself,
//! and every derived quantity (bulges, rays, corners, trims) is computed
//! at lowering — nothing computed is ever re-typed by the author, so the
//! algebra and a hand chain fed the same authored points agree bit for
//! bit. **Direction-exact rays**: a director spelled as components fixes
//! the ray, not an angle, so no trig round-trip stands between the
//! authoring and the geometry.
//!
//! # Not in this lowering (v1 scope)
//!
//! NURBS legs (`nurbs_in_place`, `nurbs(curve)` and variants) are
//! specified by PATHS-DESIGN §2 but have **no representation in the
//! v1 lowering target** (a [`ProfileLoop`](crate::ProfileLoop) is a chain of vertices and
//! line, circular-arc or ellipse-arc segments;
//! this crate deliberately depends on `geom-core` only) — they arrive
//! with the v2 profiles-as-programs representation (#104). There is no
//! NURBS-adjacent fillet WALL waiting with them: `.tangent().fillet(r)`
//! is the uniform ray extension (§2c round 10), and `nurbs_fillet` is an
//! absent verb. Mixed authoring is OUT (§6): a loop is authored
//! either here or as a raw chain, never both; there is no
//! path-concatenation operator — repeated motifs are builder
//! functions over the one chain.
//!
//! # Example: the all-rounded square (4 anchors + 4 directions)
//!
//! Every anchor mᵢ is a real on-path point (a side midpoint); the
//! corners are never authored — they exist only as carrier
//! intersections, and the seam fillet reads exactly like the interior
//! ones:
//!
//! ```
//! use geom_core::{Point2, Tol};
//! use profile::{ConstructedProfile, SketchPlane, Start, start};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let tol = Tol::witness();
//! let (east, north) = (0.0_f64, std::f64::consts::FRAC_PI_2);
//! let (west, south) = (std::f64::consts::PI, -north);
//! let r = 0.25;
//! let square = start(Point2::new(0.0, -1.0)).angle(east, tol)?
//!     .fillet(r, tol)?.at(Point2::new(1.0, 0.0), tol)?.angle(north, tol)?
//!     .fillet(r, tol)?.at(Point2::new(0.0, 1.0), tol)?.angle(west, tol)?
//!     .fillet(r, tol)?.at(Point2::new(-1.0, 0.0), tol)?.angle(south, tol)?
//!     .fillet(r, tol)?.to(Start, tol)?;
//! assert_eq!(square.loop_.vertices().len(), 8);
//! assert_eq!(square.loop_.constructed_joints().len(), 8);
//! // The chain also RECORDED itself: the program replays to the same
//! // loop, bit for bit (profiles-as-programs v2 — see [`program`]).
//! assert_eq!(square.program.len(), 13);
//! ConstructedProfile::new(SketchPlane::xy(), vec![square.loop_]).validate(tol)?;
//! # Ok(())
//! # }
//! ```
//!
//! # Off-lattice states are unreachable (compile-fail gallery)
//!
//! A second director on a Directed tip is ill-typed:
//!
//! ```compile_fail,E0599
//! use geom_core::{Point2, Tol};
//! use profile::start;
//! let tol = Tol::witness();
//! let p = start(Point2::new(0.0, 0.0)).angle(0.0, tol).unwrap().angle(1.0, tol);
//! ```
//!
//! `.tangent()` on a plain point (no incoming direction to inherit):
//!
//! ```compile_fail,E0599
//! use geom_core::Point2;
//! use profile::start;
//! let p = start(Point2::new(0.0, 0.0)).tangent();
//! ```
//!
//! A leading `.fillet` / `.tangent()` (the seam's content cannot be
//! authored from the front):
//!
//! ```compile_fail,E0599
//! use geom_core::{Point2, Tol};
//! let p = profile::start(Point2::new(0.0, 0.0)).fillet(0.5, Tol::witness());
//! ```
//!
//! A bearing-taking leg cannot depart a tip with no bearing:
//!
//! ```compile_fail,E0599
//! use geom_core::{Point2, Tol};
//! let p = profile::start(Point2::new(0.0, 0.0)).line(1.0, Tol::witness());
//! ```
//!
//! The widened director surface is the SAME slot, so `.toward` is a
//! second director on a Directed tip exactly as `.angle` is:
//!
//! ```compile_fail,E0599
//! use geom_core::{Point2, Tol};
//! use profile::start;
//! let tol = Tol::witness();
//! let p = start(Point2::new(0.0, 0.0)).angle(0.0, tol).unwrap().toward(1.0, 0.0, tol);
//! ```
//!
//! ```compile_fail,E0599
//! use geom_core::{Point2, Tol};
//! use profile::start;
//! let tol = Tol::witness();
//! let p = start(Point2::new(0.0_f64, 0.0)).toward(1.0, 0.0, tol).unwrap().toward(0.0, 1.0, tol);
//! ```
//!
//! `Radius` says neither where an arc ends nor how far it runs, so it
//! is ill-typed as a sharp leg at any tip (a fillet's side takes it):
//!
//! ```compile_fail,E0277
//! use geom_core::{Point2, Tol};
//! use profile::{ArcSide, Radius, start};
//! let tol = Tol::witness();
//! let p = start(Point2::new(0.0, 0.0)).angle(0.0, tol).unwrap()
//!     .arc_to(Radius { r: 1.0, side: ArcSide::Left }, tol);
//! ```
//!
//! and the modes that leave along the bound heading are ill-typed on a
//! bare point, which has none:
//!
//! ```compile_fail,E0277
//! use geom_core::{Point2, Tol};
//! use profile::{ArcSide, Sweep, start};
//! let p = start(Point2::new(0.0_f64, 0.0))
//!     .arc_to(Sweep { r: 1.0, side: ArcSide::Left, angle: 1.0 }, Tol::witness());
//! ```
//!
//! ```compile_fail,E0277
//! use geom_core::{Point2, Tol};
//! use profile::{End, start};
//! let p = start(Point2::new(0.0_f64, 0.0))
//!     .arc_to(End { p: Point2::new(1.0, 1.0) }, Tol::witness());
//! ```
//!
//! A leg's end holds a direction only once a step writes one, and
//! `.tangent()` writes its own: a verb that takes a bearing follows that
//! step, and is ill-typed straight off the leg's end:
//!
//! ```
//! use geom_core::{Point2, Tol};
//! use profile::start;
//! let tol = Tol::witness();
//! let end = start(Point2::new(0.0, 0.0)).line_to(Point2::new(1.0, 0.0), tol)?;
//! let p = end.tangent().line(1.0, tol)?;
//! # Ok::<(), profile::PathError<f64>>(())
//! ```
//!
//! ```compile_fail,E0599
//! use geom_core::{Point2, Tol};
//! use profile::start;
//! let tol = Tol::witness();
//! let end = start(Point2::new(0.0, 0.0)).line_to(Point2::new(1.0, 0.0), tol)?;
//! let p = end.line(1.0, tol)?;
//! # Ok::<(), profile::PathError<f64>>(())
//! ```
//!
//! ```compile_fail,E0599
//! use geom_core::{Point2, Tol};
//! use profile::start;
//! let tol = Tol::witness();
//! let end = start(Point2::new(0.0, 0.0)).line_to(Point2::new(1.0, 0.0), tol)?;
//! let p = end.fillet(0.5, tol)?;
//! # Ok::<(), profile::PathError<f64>>(())
//! ```
//!
//! ```compile_fail,E0277
//! use geom_core::{Point2, Tol};
//! use profile::{ArcSide, Radius, start};
//! let tol = Tol::witness();
//! let end = start(Point2::new(0.0, 0.0)).line_to(Point2::new(1.0, 0.0), tol)?;
//! let p = end.arc_fillet(Radius { r: 1.0, side: ArcSide::Left }, 0.5, tol)?;
//! # Ok::<(), profile::PathError<f64>>(())
//! ```
//!
//! The matrix is CLOSED, not extensible: [`ArcLeg`] is sealed, so a
//! foreign spec type cannot mint a row.
//!
//! ```compile_fail,E0277
//! use geom_core::Tol;
//! use profile::path::{ArcLeg, Flavor, HasPos, PartialPath};
//! struct ForeignSpec;
//! impl<F: Flavor, A> ArcLeg<f64, F, A> for ForeignSpec {
//!     type Out = ();
//!     fn leg_from(_path: PartialPath<f64, HasPos<F>, A>, _spec: Self, _tol: Tol) {}
//! }
//! ```
//!
//! `circle` is a complete-loop PROGRAM FORM, not a chain: there is no
//! tip to continue from, so no chain verb exists on its result:
//!
//! ```compile_fail,E0599
//! use geom_core::{Point2, Tol};
//! let tol = Tol::witness();
//! let loop_ = profile::circle(Point2::new(0.0, 0.0), 1.0, tol).unwrap();
//! let more = loop_.line_to(Point2::new(1.0, 0.0), tol);
//! ```
//!
//! The far-end anchor is an ARRIVAL-side form: it needs the position
//! slot empty and the angle slot bound, so it is ill-typed on a
//! Directed tip (position already bound) …
//!
//! ```compile_fail,E0599
//! use geom_core::{Point2, Tol};
//! use profile::start;
//! let tol = Tol::witness();
//! let p = start(Point2::new(0.0, 0.0)).angle(0.0, tol).unwrap()
//!     .to(Point2::new(1.0, 0.0), tol);
//! ```
//!
//! … and its `Start` spelling is deliberately absent (the seam fillet
//! `.fillet(r).to(Start)` is the closing form, from the unbound Open):
//!
//! ```compile_fail,E0308
//! use geom_core::{Point2, Tol};
//! use profile::{Start, start};
//! let tol = Tol::witness();
//! let p = start(Point2::new(0.0, 0.0)).angle(0.0, tol).unwrap()
//!     .fillet(0.5, tol).unwrap().angle(1.0, tol).unwrap().to(Start, tol);
//! ```
//!
//! **§2c**: the fused family's INADMISSIBLE (state, mode) pairs are
//! missing trait impls. `Bulge` is never an arrival (no chord exists
//! there) …
//!
//! ```compile_fail,E0277
//! use geom_core::{Point2, Tol};
//! use profile::{Bulge, start};
//! let tol = Tol::witness();
//! let p = start(Point2::new(0.0, 0.0_f64)).angle(0.0, tol).unwrap()
//!     .fillet_arc(0.25, Bulge { p: Point2::new(2.0, 2.0), b: 0.5 }, tol);
//! ```
//!
//! … an interior arc arrival EMITS its run at the verb and lands on an
//! ordinary directed point (§2c dissolution), so a SHARP continuation
//! after an arc arrival is spelled with an ordinary director — the
//! junction check guards the geometry there, not the lattice:
//!
//! ```
//! use geom_core::Tol;
//! use geom_core::Point2;
//! use profile::{ArcSweep, Center, start};
//! let tol = Tol::witness();
//! let sharp = start(Point2::new(5.05, -1.6_f64)).toward(2.1, 0.8, tol).unwrap()
//!     .fillet_arc(0.5, Center {
//!         c: Point2::new(7.0, 0.0),
//!         winding: ArcSweep::Ccw,
//!         p: Point2::new(8.5, 0.0),
//!     }, tol)
//!     .unwrap()
//!     // The arrival tip's tangent is +y; 2.6 rad is a genuine corner.
//!     .angle(2.6, tol).unwrap()
//!     .line(0.5, tol);
//! assert!(sharp.is_ok());
//! ```
//!
//! … and the arc-arrival CLOSE (`Center { p: Start }`) is a complete
//! loop, so nothing continues from its result:
//!
//! ```compile_fail,E0599
//! use geom_core::{Point2, Tol};
//! use profile::{ArcSweep, Center, Start, start};
//! let tol = Tol::witness();
//! let done = start(Point2::new(0.0, 0.0_f64)).toward(1.0, 0.0, tol).unwrap()
//!     .fillet_arc(0.3, Center {
//!         c: Point2::new(2.0, -2.0),
//!         winding: ArcSweep::Ccw,
//!         p: Start,
//!     }, tol)
//!     .unwrap();
//! let more = done.line_to(Point2::new(1.0, 1.0), tol);
//! ```
//!
//! Use after close (closing verbs consume the path):
//!
//! ```compile_fail,E0382
//! use geom_core::{Point2, Tol};
//! use profile::{Start, start};
//! let tol = Tol::witness();
//! let path = start(Point2::new(0.0, 0.0))
//!     .line_to(Point2::new(1.0, 0.0), tol)
//!     .unwrap()
//!     .line_to(Point2::new(0.5, 1.0), tol)
//!     .unwrap();
//! let done = path.line_to(Start, tol);
//! let again = path.line_to(Start, tol);
//! ```

use core::marker::PhantomData;

use geom_core::{
    Arc2, Band, Decide, Dimension, Indeterminate, KERNEL_DEFECT_ENDING, Margin, Notation, Point2,
    Real, Sign, Tell, Tol, Told, UnitVec2, Vec2, is_finite_length,
};

use crate::fillet_recourse::{
    FILLET_FLATTENED_RECOURSE, FILLET_SCENE_RESOLUTION_RECOURSE,
    FILLET_STORED_FORM_INBAND_RECOURSE, JUNCTION_TURN_LEVER, SEAM_TURN_RECOURSE,
};
use crate::gate::{DEPARTURE_RECOURSE, Escalation, Gate, STRETCH_FACTOR_LEVER, STRETCH_SIGN_LEVER};
use crate::path::program::{ClosedLoop, ConstructedLoop, Step, Target};
use crate::seg::{self, ArcRead};
use crate::structure::PieceRole;
use crate::sugar::{
    ArcSweep, LineFilletTrims, TrimRefusal, exact_fit_reach, line_line_fillet_trims,
};
use crate::validate::{
    ARC_SCENE_RESOLUTION_RECOURSE, ELLIPSE_SCENE_RESOLUTION_RECOURSE, FilletLeg, FilletLegCarrier,
    NoCornerReason, OverrunLegs,
};
use crate::{BuiltArc, BuiltEllipse, Stride};
use geom_core::k_stats::{decide, decide_reported};

/// The arc-carrier fillet boundary — the algebra's derived-corner
/// resolution and the lifted S8 ladder (LIB-G2 §3b). It is a separate
/// module because it is the ONE place in `path` that reads a bracket:
/// see its docs for the ratified justification, and `path.rs` itself
/// stays `Bounds`-free.
pub(crate) mod arc_fillet;
mod ellipse;
mod family;
mod fillet_one;
mod onto;
mod open;
pub mod order;
pub mod prefix;
pub mod program;
pub mod schedule;
pub mod shape;
pub(crate) mod verbs;
pub mod words;

pub use arc_fillet::ArcCarrierScalar;
pub use ellipse::EllipseLeg;
pub use family::{
    ArcLeg, ArrivalSpec, DirectedIncoming, PointIncoming, RadiusArrival, RadiusArrivalAt,
    RadiusArrivalDir, TangentIncoming, ViaArrival, ViaArrivalStart,
};
pub use fillet_one::{
    Ahead, Along, Arc, ArcArrival, ArrivingRadius, ArrivingVia, Curved, EndsAt, FilletArrival,
    FilletFrom, FilletIncoming, FilletTo, Line, LineArrival, Rounding, Rounds, SideKind, Straight,
};
/// The complete-loop program forms are declared as table rows (they
/// are `Entry → Closed` transitions), so they are defined in
/// [`program`]; this module is their public home.
pub use onto::{OntoTarget, StartArrives};
pub use open::{Course, Joint, JointKind, Leg, OpenPath, PlanarChain};
pub use order::{Closer, OrderFault};
#[doc(inline)]
pub use program::{circle, circle_split, ellipse, rectangle, start};
pub use schedule::{Schedule, Scheduled, Settles};
pub use shape::{
    ArcForm, ChainShape, FormLowered, FormTarget, FromForm, ShapeFault, ShapeFaultKind, StepForm,
    ToForm, chain_shape, chain_so_far, chain_states, path_shape,
};
pub use verbs::{ArcLen, ArcSide, Bulge, Center, End, Radius, Stretched, Sweep, Via};
#[doc(hidden)]
pub use verbs::{DirectedPoint, TangentArcLeg};

// ------------------------------------------------------------------
// Lattice markers (PATHS-DESIGN §5: one struct under type-level
// markers; the position marker carries the plain-vs-directed flavor).
// ------------------------------------------------------------------

use sealed::SeamArrival;

mod sealed {
    /// Seals the lattice-marker and closure-target traits: the four
    /// states and the two target kinds are the whole lattice — foreign
    /// impls would mint off-lattice states.
    pub trait Sealed {}

    /// What a closing leg's TARGET says about the seam's joint.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum SeamArrival {
        /// `Start`: the seam is classified as every junction is, and a
        /// zero turn refuses `PathError::SeamTurnWithinTolerance`.
        Undeclared,
        /// `Start::arrives_tangent` on a leg whose data fix its end
        /// direction: the arriving direction is CHECKED
        /// (`seam_arrival_check`) and the joint constructed.
        Checked,
        /// `Start::arrives_tangent` on a leg whose end direction the
        /// token SUPPLIED (`arc_onto`, the `Via` and straight arrivals of
        /// a fillet): the joint is
        /// tangent by construction, and nothing is checked.
        Supplied,
    }

    /// **The straight leg a tip draws to a target**, by whether its type
    /// says a direction is bound: aimed at the target where none is, and
    /// along the bound ray where one is.
    pub trait StraightLeg<T: super::Decide>: Sized {
        /// The leg to an authored point.
        fn leg_to_point(
            self,
            target: super::Point2<T>,
            tol: super::Tol,
        ) -> Result<
            super::PartialPath<T, super::HasPos<super::WithIncoming>, super::NoAng>,
            super::PathError<T>,
        >;

        /// The leg closing at the entry.
        fn leg_to_start(
            self,
            seam: SeamArrival,
            tol: super::Tol,
        ) -> Result<super::ClosedLoop<T>, super::PathError<T>>;
    }
}

/// Position slot empty (the Open and Angle states).
#[derive(Clone, Copy, Debug)]
pub struct NoPos;

/// Position slot bound, with flavor `F` ([`Plain`] or
/// [`WithIncoming`]) — the Point and Directed states.
#[derive(Clone, Copy, Debug)]
pub struct HasPos<F>(PhantomData<F>);

/// A plain point: position only, no incoming carrier (the entry
/// [`start`]`(p)`, a fillet arrival's `.at(p)`).
#[derive(Clone, Copy, Debug)]
pub struct Plain;

/// A directed point: a leg end — position plus the leg's incoming end
/// tangent, carried as read-only intrinsic data. The only state
/// [`PartialPath::tangent`] / [`PartialPath::turn`] exist on.
#[derive(Clone, Copy, Debug)]
pub struct WithIncoming;

/// Angle slot empty.
#[derive(Clone, Copy, Debug)]
pub struct NoAng;

/// Angle slot bound (the outgoing departure direction).
#[derive(Clone, Copy, Debug)]
pub struct HasAng;

/// The position-marker family: [`NoPos`] or [`HasPos<F>`]. Sealed.
pub trait PosMarker: sealed::Sealed {}
/// The angle-marker family: [`NoAng`] or [`HasAng`]. Sealed.
pub trait AngMarker: sealed::Sealed {}
/// The point-flavor family: [`Plain`] or [`WithIncoming`]. Sealed.
pub trait Flavor: sealed::Sealed {}

impl sealed::Sealed for NoPos {}
impl<F: Flavor> sealed::Sealed for HasPos<F> {}
impl sealed::Sealed for Plain {}
impl sealed::Sealed for WithIncoming {}
impl sealed::Sealed for NoAng {}
impl sealed::Sealed for HasAng {}

impl PosMarker for NoPos {}
impl<F: Flavor> PosMarker for HasPos<F> {}
impl Flavor for Plain {}
impl Flavor for WithIncoming {}
impl AngMarker for NoAng {}
impl AngMarker for HasAng {}

// ------------------------------------------------------------------
// Tokens.
// ------------------------------------------------------------------

/// The entry of a chain whose first side is an arc that a fillet
/// trims: `Open.arc_fillet(…)` and `Open.arc_fillet_arc(…)`, whose arc
/// names the chain's first point. Every other chain begins with
/// [`start`].
#[derive(Clone, Copy, Debug)]
pub struct Open;

/// The closure token: a first-class directed-point VALUE — the bound
/// entry (both bits by the time the loop returns), legal wherever a
/// target goes, and not as a centre or a [`Via`]'s `q`. **Using it is
/// closing, structurally**: the endpoint IS the start point by reference,
/// authored once; closure never depends on re-typed coordinates
/// value-matching.
#[derive(Clone, Copy, Debug)]
pub struct Start;

impl sealed::Sealed for Start {}

impl Start {
    /// The entry, targeted with a declaration that the seam's joint is
    /// a **TANGENT joint** — the ONE arrival declaration there is.
    ///
    /// The declaration is the target, because the seam is the one
    /// junction whose arriving leg is the later-authored one — every
    /// declaration that rides the DEPARTING leg elsewhere
    /// ([`tangent`](PartialPath::tangent)) has no departing leg to ride
    /// here: the entry's first side is already authored and cannot
    /// carry the seam's content from the front (§2's entry rule).
    ///
    /// **Every zero-turn joint is a tangent joint** (Ev, in-chat,
    /// 2026-09-02; D1), so there is nothing else to construct and no
    /// sibling token. Every closing verb takes it — `line_to`, `arc_onto`,
    /// `arc_to` in every mode that names its endpoint, and the closing
    /// `Center` and `Via` arrivals — because what it classifies is the
    /// JOINT, not the shape of the leg reaching it. The lowered loop
    /// constructs joint 0, which validation verifies.
    ///
    /// Where the leg's data fix its end direction, the kernel CHECKS
    /// the arriving direction against `Start`'s own direction, banded
    /// through the funnel and levered by the arriving leg's arm, and
    /// asks NOTHING about the carriers: whether the two sides ride one
    /// carrier or two, a declared zero-turn joint is a tangent joint. A
    /// seam past the band refuses [`PathError::SeamArrivalOffDirection`];
    /// undeclared, it keeps refusing [`PathError::SeamTurnWithinTolerance`]. Where
    /// they leave it free (`arc_onto`, the `Via` arrival), the token
    /// SUPPLIES `Start`'s direction and the close completes at the verb.
    #[must_use]
    pub fn arrives_tangent(self) -> ArrivesTangent {
        ArrivesTangent
    }
}

/// [`Start`] with the seam's tangent joint declared — the ONE arrival
/// declaration, and a target of every closing verb. A straight leg
/// declares it exactly as a closing arc does, because what the token
/// classifies is the JOINT and not the leg. Built by
/// [`Start::arrives_tangent`].
#[derive(Clone, Copy, Debug)]
pub struct ArrivesTangent;

impl sealed::Sealed for ArrivesTangent {}

// ------------------------------------------------------------------
// Typed refusals.
// ------------------------------------------------------------------

/// Why a fillet's virtual corner does not exist (PATHS-DESIGN §2's
/// DOF check: tangent/non-intersecting carriers, a turn the tolerance
/// cannot state, or an intersection behind the ray start, refuse
/// typed). Named `Path…` to keep it distinct from the crate-root
/// [`crate::NoCornerReason`] (the verify layer's fillet-constructor
/// vocabulary) — different doors, different conditions.
#[derive(Clone, Debug)]
pub enum PathNoCornerReason<T: Real> {
    /// The two carriers touch tangentially at tolerance — a ray tangent
    /// to its circle, or two circles tangent to each other — read on an
    /// unlevered metre margin. There is no corner to cut; PATHS routes
    /// the declaration through `.tangent()`/the seam fillet instead.
    CarriersTangent,
    /// **G2**: the two carriers do not meet at all — a ray that misses
    /// its circle, or circles that are disjoint, concentric, or one
    /// inside the other. Distinct from
    /// [`CarriersTangent`](Self::CarriersTangent), which is the
    /// tangency knife edge: there they touch, and there is still no
    /// corner to cut.
    CarriersDoNotMeet,
    /// The corner's turn, levered to metres, is zero at tolerance, so
    /// the side both carriers offset toward is undecided.
    TurnWithinTolerance {
        /// The turn and the length it was levered by.
        turn: LeveredTurn,
        /// The corner whose turn this is, where one was derived: the
        /// arc-carrier door derives each corner before its turn gate,
        /// so on a pair with two corners this names which. The straight
        /// pair's turn gate is what places its one corner, so a turn at
        /// tolerance leaves it `None`.
        corner: Option<Point2<T>>,
    },
}

/// A joint's turn read on a levered margin, `sin_turn · lever`, that is
/// zero at tolerance: a fillet's corner
/// ([`PathNoCornerReason::TurnWithinTolerance`]), a path junction
/// ([`PathError::JunctionTurnWithinTolerance`]) or the seam
/// ([`PathError::SeamTurnWithinTolerance`]). The margin is a product,
/// and either factor can be what collapsed — a degenerate angle (a
/// smooth run or a doubling back) or a real angle stated over too short
/// a lever. The kernel does not judge which; both factors ride here so
/// the caller can.
#[derive(Clone, Debug)]
pub struct LeveredTurn {
    /// `dir_in × dir_out` at the joint: the sine of the turn.
    pub sin_turn: Told,
    /// `dir_in · dir_out`: negative means the legs double back.
    pub align: Told,
    /// The length the turn was levered by.
    pub lever: Told,
    /// Which length that is.
    pub lever_of: TurnLever,
}

impl core::fmt::Display for LeveredTurn {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.tell(Notation::CANONICAL, f)
    }
}

impl Tell for LeveredTurn {
    fn tell(&self, notation: Notation, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let lever_name = match self.lever_of {
            TurnLever::ShorterLeg => "the shorter leg's arm",
            TurnLever::AnchorSeparation => "the anchors' separation",
            TurnLever::FilletRadius => "the fillet's radius",
        };
        write!(
            f,
            "sin φ = {sin} (cos φ = {align}) over {lever_name} of {lever}",
            sin = self.sin_turn.told_in(notation),
            align = self.align.told_in(notation),
            lever = self.lever.told_in(notation)
        )
    }
}

/// The length a joint's turn is levered by ([`LeveredTurn`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnLever {
    /// The shorter of the two legs' arms at the joint — a line's length,
    /// an arc's lesser of radius and extent — at a fillet's arc-carrier
    /// corner, a path junction or the seam.
    ShorterLeg,
    /// The separation of the incoming ray's start from the arrival
    /// anchor (the straight pair).
    AnchorSeparation,
    /// The fillet's own radius (a straight pair whose arrival has no end,
    /// `Line::along`): the margin is then the arc the fillet draws, and no
    /// point that only fixes a line has a say in it.
    FilletRadius,
}

/// Which of the two anchor windows a derived corner falls outside.
///
/// The gates are stated on the sides, not on the pair: the incoming
/// side must ADVANCE to the corner and the arrival side must REACH
/// back to it, so a corner outside either window is a fact about that
/// corner and rides [`CornerReason::OutsideAnchors`] with the corner
/// point beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CornerWindow {
    /// The corner lies behind the incoming ray's start (or at it, at
    /// tolerance): it is not ahead of the side being authored.
    BehindIncomingRay,
    /// The corner does not lie behind the arrival side's anchor: it
    /// sits on the wrong side of (or at) the anchor, so the arrival
    /// ray never came from it.
    BehindArrivalAnchor,
}

/// Why ONE derived corner of a carrier pair takes no fillet of the
/// requested radius.
///
/// Each arm is a statement about the corner [`CornerRefusal::at`]
/// names — the deixis is "this corner", and it is true, because the
/// point rides beside the reason.
#[derive(Clone, Debug)]
pub enum CornerReason {
    /// The corner's own gates: it falls outside one of the two anchor
    /// windows.
    OutsideAnchors(CornerWindow),
    /// A corner exists here, but the ratified S2 construction finds no
    /// tangent circle of the requested radius at it. The constructor
    /// door's own vocabulary is carried through rather than flattened,
    /// so "the radius is too large for this corner" and "every tangent
    /// circle touches a leg past the corner" stay distinguishable at
    /// the algebra door too.
    NoTangentCircle(NoCornerReason),
    /// The fillet this corner takes would leave the incoming arc's run
    /// short of that side's own point: the corner is on the leg before
    /// the point, more than its setback on from the tip. The advance
    /// window reads the corner within half a turn of the point, so it can
    /// read one there as ahead of it, round the back of the circle.
    PointOffTrimmedRun,
    /// A fillet trim at this corner would eat a side's anchoring
    /// on-path point (the authored anchor, the incoming ray's origin,
    /// or — under a seam fillet — the entry point): the #101
    /// `TangentJointOutOfRange` fit-gating generalized (PATHS-DESIGN
    /// §3). This is also where a too-large radius lands: the setback
    /// exceeds the extent the anchor pins.
    ///
    /// **Whose numbers.** At an arc-carrier corner the offset carriers
    /// can admit two candidate circles that both round the corner and
    /// both overrun a leg; the payload is then the candidate nearest to
    /// fitting (`fillet_select::nearest_candidate` over the candidates'
    /// setback pairs). Its numbers meter the two levers
    /// ([`Recourse::AnchorOrRadius`]): an overrun leg fits once its
    /// anchor lies its setback from the corner
    /// ([`LegFit::anchor_at_least`]), and the corner's anchors fit at
    /// `radius_at_anchor` or less. Each lever is offered on its fitting
    /// side, no farther from its boundary than the fit gate still reads
    /// the margin as a Zero fit: the named fillet ends at the anchor.
    AnchorOutsideTrimmedExtent {
        /// The reported candidate's `[incoming, outgoing]` legs.
        legs: [LegFit; 2],
        /// Which of them the fit gate refused.
        overrun: OverrunLegs,
        /// The radius lever on the reported candidate's branch: the
        /// radius of the fillet tangent to an overrun leg's carrier
        /// exactly at its anchor and to the other carrier, the smaller
        /// over its overrun legs, offered as the most that fits and no
        /// farther below it than the same form with that leg's anchor
        /// moved the exact-fit reach toward the corner. The tangency is
        /// linear in the radius on both leg kinds, so both are closed
        /// forms, not a search. `None` where a form degenerates — no
        /// positive radius on that branch, none below the authored one,
        /// or a leg no longer than the reach.
        radius_at_anchor: Option<Told>,
    },
    /// The run that an `Arc::via` arrival draws from the fillet to its end
    /// would not hold the arc's through-point, a written point of the path.
    ThroughPointOffRun {
        /// The point.
        through: geom_core::Position,
        /// The arrival's fit where the point stands past the corner and
        /// the trim would pass it, its extent the arc from the corner to
        /// the point. `None` where the point does not stand between the
        /// corner and the arc's end at all.
        trimmed: Option<LegFit>,
        /// The radius lever where the trim passes it: the radius of the
        /// fillet that ends at the point.
        radius_at_point: Option<Told>,
    },
    /// The requested radius demands the **enclosing** tangency at this
    /// corner: on the named side the signed offset radius ρ = R − σ·τ·r
    /// is negative (σ·τ = +1 with r > R), so every circle of that radius
    /// tangent to that side's carrier with this corner's turn sense
    /// contains the carrier whole — and the corner with it, the corner
    /// being a point of that carrier. An arc that cannot touch the
    /// corner is not a fillet OF that corner, so no fillet of this
    /// corner exists at this radius, and none ever will: the class is
    /// permanently out of reach by design
    /// (`crates/profile/README.md`), which is why it stays
    /// distinguishable from the "no tangent circle" reasons — those
    /// would send the author looking for a corner that is right there.
    /// The bound is the named side's carrier radius; the recourse is a
    /// smaller radius.
    EnclosesLegCarrier {
        /// The side whose carrier the radius would swallow, or `None`
        /// when it swallows both — the ordinary case, since a swallowed
        /// carrier forces its partner to be swallowed too unless the
        /// corner is degenerate.
        side: Option<FilletLeg>,
        /// The tightest CLASS bound: the smallest swallowed carrier
        /// radius. Necessary, never sufficient — see
        /// `largest_tangent_radius`.
        carrier_radius: Told,
        /// The matching signed offset radius ρ = R − σ·τ·r (negative).
        offset_radius: Told,
        /// The EXISTENCE bound, when the corner's two circular
        /// carriers define one: the largest radius that can be tangent
        /// to both of them here, (R₁ + R₂ − d)/2. This is the quantity
        /// the message endorses, because it is the one below which a
        /// tangent circle actually exists; the class bound alone would
        /// send an author to radii that refuse again for a different
        /// reason. `None` on the degenerate corners where the quantity
        /// is not defined at the gate (a straight partner, or a partner
        /// whose own ρ is positive), and there the message endorses no
        /// number.
        largest_tangent_radius: Option<Told>,
    },
    /// The requested radius is the named side's own carrier radius at
    /// tolerance, with the senses that put the fillet inside it: that
    /// side's signed offset radius ρ = R − σ·τ·r is within ε of zero, so
    /// the fillet's centre is the carrier's centre and its circle is the
    /// carrier itself — no point of it is the tangent point rather than
    /// another. The margin decided is ρ. The recourse is a smaller
    /// radius (a larger one is the enclosing class); the radii next
    /// below may refuse in their own words, each naming its own lever.
    CoincidesWithLegCarrier {
        /// The side whose carrier the fillet's circle is, or `None`
        /// when it is both sides' (the smaller carrier's numbers ride,
        /// as the enclosing class names its tightest bound).
        side: Option<FilletLeg>,
        /// That side's carrier radius R.
        carrier_radius: Told,
        /// Its signed offset radius ρ = R − σ·τ·r, the margin decided.
        offset_radius: Told,
    },
    /// The fillet turns so nearly a half turn that its legs do not place
    /// it: its centre is where the offset curves cross nearly
    /// tangentially, and a rounding of either leg moves the arc's middle
    /// along its own normal by that rounding over `2·cos(sweep/2)`,
    /// which the run's rounding reach does not cover (the least turn's
    /// pole, geom-core's "Float rounding"). The recourse is the radius
    /// that builds when followed ([`HalfTurnRadius`]).
    NearHalfTurn {
        /// `|u₁ + u₂| = 2·cos(sweep/2)`, u the unit directions from the
        /// centre to the joints: the margin's factor, decided against
        /// twice the session box over the reach.
        chord: Told,
        /// The run's rounding reach.
        reach: Told,
        /// The radius the sentence offers, where the corner fixes one.
        radius: Option<HalfTurnRadius>,
    },
}

/// **The radius a half-turn refusal offers** ([`CornerReason::NearHalfTurn`]),
/// the one that builds when followed.
#[derive(Clone, Debug, PartialEq)]
pub enum HalfTurnRadius {
    /// The largest radius that fits: the offset curves touch there, the
    /// decided-tangent arm builds it, and its fillet fits the legs. Offered
    /// within the window over which the curves still read as touching.
    LargestThatFits(Told),
    /// A radius at or below which the fillet turns clear of the half
    /// turn, where the largest does not fit the legs.
    AtMost(Told),
}

/// One leg of the candidate an anchor-fit refusal reports
/// ([`CornerReason::AnchorOutsideTrimmedExtent`]).
#[derive(Clone, Debug, PartialEq)]
pub struct LegFit {
    /// **G2 §3c**: the leg's CARRIER KIND, carrying the angular margin
    /// `(extent − setback)/R` for a circular leg. A bare linear setback
    /// says nothing on a circle, so the payload is metered in the
    /// carrier's own currency (M5 S2's does-not-fit diagnostic shape,
    /// at the algebra door).
    pub carrier: FilletLegCarrier,
    /// The tangent setback from the corner along the leg (an arc length
    /// `R·Δθ` on a circular leg): where the leg's anchor has to lie for
    /// this candidate's trim to fit it.
    pub setback: Told,
    /// The extent the leg's anchor pins, from the corner along the leg
    /// (same currency as `setback`).
    pub available: Told,
    /// The anchor lever: the setback offered as the least distance from
    /// the corner at which the leg's anchor fits, and no farther past
    /// it than the fit gate still reads a Zero fit, where the fillet
    /// ends at the anchor.
    pub anchor_at_least: Told,
    /// The margin `Gate::FilletLegFit` decided, meters: `available −
    /// setback` on a straight leg, and on a circular leg of radius R
    /// whose offset radius is ρ, `min(R, ρ)` times
    /// [`FilletLegCarrier::Arc`]'s angular margin — read off the
    /// fillet's centre, so it, and not `setback`, is what the verdict
    /// turned on.
    pub margin: Told,
}

/// **Which of a carrier pair's two corners a fillet asked for**
/// ([`PathError::NoCornerOfPair`]), and the one that it did not, which never
/// answers in its place.
#[derive(Clone, Copy, Debug)]
pub struct AskedCorner<T: Real> {
    /// The way the path turns at the corner asked for.
    pub turns: ArcSide,
    /// The other corner, where the path turns the other way.
    pub other: Point2<T>,
}

/// One derived corner of a carrier pair, and why no fillet of the
/// requested radius rounds it.
#[derive(Clone, Debug)]
pub struct CornerRefusal<T: Real> {
    /// The derived corner itself, in the sketch plane's chart.
    pub at: Point2<T>,
    /// Why this corner refused.
    pub reason: CornerReason,
}

/// A point of the sketch plane as a sentence locates it, `(x, y)`, its
/// coordinates told as derived lengths. Every point a refusal locates
/// is one a door placed: a derived corner, a cusp's tip, or a chain
/// vertex, which is the author's own at some legs and derived at others
/// (a swept leg's end, a fillet's tangent point, a split circle's
/// vertex) with nothing at the refusal to say which.
fn told_point<T: Real>(at: &Point2<T>) -> geom_core::Position {
    Told::position(&length(at.x), &length(at.y))
}

impl<T: Real> core::fmt::Display for CornerRefusal<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.tell(Notation::CANONICAL, f)
    }
}

impl<T: Real> Tell for CornerRefusal<T> {
    fn tell(&self, notation: Notation, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "at corner {at}: {reason}",
            at = told_point(&self.at).told_in(notation),
            reason = self.reason.told_in(notation)
        )
    }
}

impl core::fmt::Display for CornerReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.tell(Notation::CANONICAL, f)
    }
}

impl Tell for CornerReason {
    fn tell(&self, notation: Notation, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::OutsideAnchors(window) => match window {
                CornerWindow::BehindIncomingRay => {
                    write!(f, "this corner lies behind the incoming ray's start")
                }
                CornerWindow::BehindArrivalAnchor => write!(
                    f,
                    "this corner does not lie behind the arrival side's anchor"
                ),
            },
            Self::NoTangentCircle(reason) => match reason {
                NoCornerReason::OffsetCarriersDisjoint => write!(
                    f,
                    "no circle of that radius touches both carriers here — the radius is \
                     too large"
                ),
                NoCornerReason::NoCornerSideCandidate => write!(
                    f,
                    "every tangent circle of that radius touches a side past this corner"
                ),
            },
            Self::PointOffTrimmedRun => write!(
                f,
                "the trimmed arc would end before the incoming side's own point, which lies \
                 past this corner"
            ),
            Self::ThroughPointOffRun {
                through,
                trimmed: Some(fit),
                ..
            } => {
                let fit = fit.compared();
                write!(
                    f,
                    "the fillet trim would pass the arc's through-point {through} (setback \
                     {setback}, {available} available)",
                    through = through.told_in(notation),
                    setback = fit.first().told_in(notation),
                    available = fit.second().told_in(notation)
                )
            }
            Self::ThroughPointOffRun {
                through,
                trimmed: None,
                ..
            } => write!(
                f,
                "the arc's through-point {through} does not stand between this corner and \
                 the arc's end",
                through = through.told_in(notation)
            ),
            // The carriers, and the legs that fit, ride the payload; the
            // sentence names each anchor the trim eats and the two
            // lengths that decide it. The recourse is the pair's, stated
            // once after every corner.
            Self::AnchorOutsideTrimmedExtent { legs, overrun, .. } => match overrun {
                OverrunLegs::One(side) => {
                    let fit = legs[usize::from(*side == FilletLeg::Outgoing)].compared();
                    write!(
                        f,
                        "the fillet trim would eat the {side}'s anchor (setback {setback}, \
                             {available} available)",
                        setback = fit.first().told_in(notation),
                        available = fit.second().told_in(notation)
                    )
                }
                OverrunLegs::Both => {
                    let [incoming, outgoing] = legs.each_ref().map(LegFit::compared);
                    write!(
                        f,
                        "the fillet trim would eat both legs' anchors (incoming setback {s0}, \
                         {a0} available; outgoing {s1}, {a1})",
                        s0 = incoming.first().told_in(notation),
                        a0 = incoming.second().told_in(notation),
                        s1 = outgoing.first().told_in(notation),
                        a1 = outgoing.second().told_in(notation),
                    )
                }
            },
            Self::NearHalfTurn { radius, .. } => {
                write!(
                    f,
                    "the fillet turns so nearly a half turn that its legs do not place it"
                )?;
                match radius {
                    Some(HalfTurnRadius::LargestThatFits(r)) => write!(
                        f,
                        "; the largest radius that fits is {r}",
                        r = r.told_in(notation)
                    ),
                    Some(HalfTurnRadius::AtMost(r)) => write!(
                        f,
                        "; a radius of {r} or less turns it clear of the half turn",
                        r = r.told_in(notation)
                    ),
                    None => Ok(()),
                }
            }
            // The offset radius rho that decides it rides the payload; it
            // is within ε of zero, so the sentence names the carrier's
            // own radius and says the two are equal.
            Self::CoincidesWithLegCarrier {
                side,
                carrier_radius,
                ..
            } => {
                let whose = match side {
                    Some(side) => &format!("the {side}'s carrier"),
                    None => "both legs' carriers",
                };
                write!(
                    f,
                    "the radius equals the radius of {whose} ({carrier_radius}), so its \
                     circle would be that carrier and has no tangent point",
                    carrier_radius = carrier_radius.told_in(notation),
                )
            }
            // The offset radius rho that decides the swallow rides the
            // payload; the sentence names the carrier's own radius.
            Self::EnclosesLegCarrier {
                side,
                carrier_radius,
                largest_tangent_radius,
                ..
            } => {
                let whose = match side {
                    Some(side) => &format!("the {side}'s carrier"),
                    None => "both legs' carriers",
                };
                write!(
                    f,
                    "it would SWALLOW {whose} (radius {carrier_radius})",
                    carrier_radius = carrier_radius.told_in(notation)
                )?;
                match largest_tangent_radius {
                    // The endorsable number: a circle of this radius IS
                    // tangent to both carriers at the corner. Anchored
                    // extents can still require less, and refuse in their
                    // own words when they do.
                    Some(bound) => {
                        write!(
                            f,
                            "; the largest circle tangent to both has radius {bound}",
                            bound = bound.told_in(notation)
                        )
                    }
                    // Nothing endorsable at this site: the class bound is
                    // necessary and not sufficient, so the sentence states
                    // what it rules OUT — every radius from the carrier's
                    // own up swallows it — and names no radius below it,
                    // which would be a promise this gate cannot keep; the
                    // pair's sentence adds that none may fit at all.
                    None => write!(
                        f,
                        "; no radius from {carrier_radius} up fits",
                        carrier_radius = carrier_radius.told_in(notation)
                    ),
                }
            }
        }
    }
}

/// A fillet corner's legs, in the order every `[incoming, outgoing]`
/// pair is stored.
const LEGS: [FilletLeg; 2] = [FilletLeg::Incoming, FilletLeg::Outgoing];

impl LegFit {
    /// A leg's fit as its door holds it: the trim's `setback` and the
    /// extent `available` along a leg on `carrier`, and `fit_reach`,
    /// how far past the setback an anchor still fits exactly.
    #[must_use]
    pub fn new<T: Real>(carrier: FilletLegCarrier, setback: T, available: T, fit_reach: T) -> Self {
        Self::decided(carrier, setback, available, available - setback, fit_reach)
    }

    /// [`Self::new`] with the margin the gate decided, where it is not
    /// `available − setback` (a circular leg's, [`Self::margin`]).
    pub(crate) fn decided<T: Real>(
        carrier: FilletLegCarrier,
        setback: T,
        available: T,
        margin: T,
        fit_reach: T,
    ) -> Self {
        Self {
            carrier,
            setback: length(setback),
            available: length(available),
            anchor_at_least: Told::at_least_within(
                &setback,
                &(setback + fit_reach),
                Dimension::Length,
            ),
            margin: length(margin),
        }
    }

    /// The setback beside the extent it overruns or fits within, told in
    /// their true order.
    fn compared(&self) -> geom_core::Compared {
        self.setback.beside(&self.available)
    }
}

impl CornerReason {
    /// This corner's radius lever, where it is an anchor-fit corner
    /// with one.
    pub(crate) fn radius_lever(&self) -> Option<&Told> {
        match self {
            Self::AnchorOutsideTrimmedExtent {
                radius_at_anchor, ..
            } => radius_at_anchor.as_ref(),
            Self::ThroughPointOffRun {
                radius_at_point, ..
            } => radius_at_point.as_ref(),
            _ => None,
        }
    }

    /// **What this corner's author changes**, as the values to set, or
    /// `None` where the corner names no lever.
    #[must_use]
    pub fn recourse(&self) -> Option<Recourse> {
        match self {
            Self::AnchorOutsideTrimmedExtent {
                legs,
                overrun,
                radius_at_anchor,
            } => Some(Recourse::AnchorOrRadius {
                anchors: overrun
                    .indices()
                    .map(|k| (LEGS[k], legs[k].anchor_at_least.clone()))
                    .collect(),
                radius: radius_at_anchor.clone(),
            }),
            Self::EnclosesLegCarrier { .. }
            | Self::CoincidesWithLegCarrier { .. }
            | Self::NearHalfTurn { .. }
            | Self::NoTangentCircle(NoCornerReason::OffsetCarriersDisjoint) => {
                Some(Recourse::Radius)
            }
            Self::OutsideAnchors(CornerWindow::BehindIncomingRay) => {
                Some(Recourse::IncomingShortOfCorner)
            }
            Self::OutsideAnchors(CornerWindow::BehindArrivalAnchor) => {
                Some(Recourse::ArrivalBeyondCorner)
            }
            Self::PointOffTrimmedRun => Some(Recourse::IncomingPointShortOfCorner),
            Self::ThroughPointOffRun {
                trimmed,
                radius_at_point,
                ..
            } => Some(Recourse::ThroughPoint {
                at_least: trimmed.as_ref().map(|fit| fit.anchor_at_least.clone()),
                radius: radius_at_point.clone(),
            }),
            Self::NoTangentCircle(NoCornerReason::NoCornerSideCandidate) => None,
        }
    }
}

/// **What a refused corner's author changes** — one lever per arm, each
/// stated as the value to set rather than an amount to add.
///
/// A pair's refusal states one recourse after its corners, their
/// exhaustive merge. The levers that meet in one pair are those of one
/// channel (`crates/profile/README.md`, "Which corners are entries"):
/// the straight door lists one corner, and the arc door lists either
/// the corners its anchor windows discarded or those its construction
/// refused, never both. Two construction corners agree up to the
/// anchor, so they merge into the wider menu, with the largest radius
/// bound among them ([`PathError::NoCornerOfPair`]'s `radius_lever_of`):
/// below it the fillet clears that corner's anchors.
/// Two window corners can disagree (one behind the incoming side, the
/// other past the arrival anchor), and there the author's lever is the
/// one for the corner they meant, which only they know, so each corner
/// keeps its own.
#[derive(Clone, Debug, PartialEq)]
pub enum Recourse {
    /// Anchor each overrun leg at least its setback from the corner,
    /// or use a radius of at most `radius`, each offered where the fit
    /// gate still reads a Zero fit.
    AnchorOrRadius {
        /// Each overrun leg, with the least distance from the corner
        /// along it at which its anchor fits.
        anchors: Vec<(FilletLeg, Told)>,
        /// This corner's bound for the radius, where the closed form
        /// gives one.
        radius: Option<Told>,
    },
    /// Use a smaller radius.
    Radius,
    /// Start the incoming side short of the corner.
    IncomingShortOfCorner,
    /// Write the incoming arc's own point short of the corner.
    IncomingPointShortOfCorner,
    /// Anchor the arrival side beyond the corner.
    ArrivalBeyondCorner,
    /// Move the arrival arc's through-point along it, past the fillet and
    /// short of its end.
    ThroughPoint {
        /// The least distance from the corner along the arc at which the
        /// point fits, where the trim is what passed it.
        at_least: Option<Told>,
        /// The bound for the radius, where the closed form gives one.
        radius: Option<Told>,
    },
}

/// Why a window lever's corner is the author's to move a leg end
/// around, not to place.
const CORNER_IS_NEVER_AUTHORED: &str =
    "a fillet's corner is where its carriers cross, never an authored point";

/// "use a radius of X m or less", or the lever named without a value
/// where there is none.
fn write_radius_lever(
    f: &mut core::fmt::Formatter<'_>,
    notation: Notation,
    radius: Option<&Told>,
) -> core::fmt::Result {
    match radius {
        Some(bound) => write!(
            f,
            "use a radius of {bound} or less",
            bound = bound.told_in(notation)
        ),
        None => f.write_str("reduce the radius"),
    }
}

/// "the incoming leg at least S m [and the outgoing leg at least S m]".
fn write_anchor_targets(
    f: &mut core::fmt::Formatter<'_>,
    notation: Notation,
    anchors: &[(FilletLeg, Told)],
) -> core::fmt::Result {
    let mut sep = "";
    for (side, at_least) in anchors {
        write!(
            f,
            "{sep}the {side} at least {at_least}",
            at_least = at_least.told_in(notation)
        )?;
        sep = " and ";
    }
    Ok(())
}

impl Recourse {
    /// The lever for one of two corners, which the clause names as
    /// "it".
    fn write_for_one(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        notation: Notation,
    ) -> core::fmt::Result {
        match self {
            Self::AnchorOrRadius { anchors, radius } => {
                if !anchors.is_empty() {
                    f.write_str("anchor ")?;
                    write_anchor_targets(f, notation, anchors)?;
                    f.write_str(" from it, or ")?;
                }
                write_radius_lever(f, notation, radius.as_ref())
            }
            Self::Radius => f.write_str("reduce the radius"),
            Self::IncomingShortOfCorner => f.write_str("start the incoming side short of it"),
            Self::IncomingPointShortOfCorner => {
                f.write_str("end the incoming side's own arc short of it")
            }
            Self::ArrivalBeyondCorner => {
                f.write_str("anchor the arrival side beyond it, within half a turn on an arc")
            }
            Self::ThroughPoint { at_least, radius } => {
                write_through_point(f, notation, at_least.as_ref(), radius.as_ref(), "it")
            }
        }
    }
}

/// "move the through-point …", from the corner that `corner` names.
fn write_through_point(
    f: &mut core::fmt::Formatter<'_>,
    notation: Notation,
    at_least: Option<&Told>,
    radius: Option<&Told>,
    corner: &str,
) -> core::fmt::Result {
    let Some(at_least) = at_least else {
        return write!(
            f,
            "move the through-point along the arc to between {corner} and the arc's end"
        );
    };
    write!(
        f,
        "move the through-point along the arc to at least {at_least} from {corner}, or ",
        at_least = at_least.told_in(notation)
    )?;
    write_radius_lever(f, notation, radius)
}

/// One anchor-fit corner's anchor targets ([`Recourse::AnchorOrRadius`]).
type AnchorTargets<'a> = &'a [(FilletLeg, Told)];

/// A pair's one recourse over its corners' ([`Recourse`]'s docs).
enum PairRecourse<'a> {
    /// No corner names a lever.
    Unnamed,
    /// Every lever named is a radius lever, and at least one is an
    /// anchor-fit corner's: its anchors, beside its ordinal.
    AnchorOrRadius(Vec<(usize, AnchorTargets<'a>)>),
    /// Every lever named is the bare radius one.
    Radius,
    /// Every lever named is this window's.
    Window(CornerWindow),
    /// Every lever named is the incoming side's own point.
    IncomingPoint,
    /// The one lever named is the arrival arc's through-point.
    ThroughPoint(Option<&'a Told>),
    /// The corners name levers no one menu covers: each keeps its own.
    Each,
}

impl<'a> PairRecourse<'a> {
    /// The merge of the corners' recourses, in list order.
    fn of(recourses: &'a [Option<Recourse>]) -> Self {
        recourses
            .iter()
            .enumerate()
            .filter_map(|(k, r)| r.as_ref().map(|r| (k, r)))
            .fold(Self::Unnamed, |merged, (k, next)| merged.with(k, next))
    }

    fn with(self, k: usize, next: &'a Recourse) -> Self {
        match (self, next) {
            (Self::Each, _) => Self::Each,
            (Self::Unnamed | Self::Radius, Recourse::AnchorOrRadius { anchors, .. }) => {
                Self::AnchorOrRadius(vec![(k, anchors.as_slice())])
            }
            (Self::AnchorOrRadius(mut merged), Recourse::AnchorOrRadius { anchors, .. }) => {
                merged.push((k, anchors.as_slice()));
                Self::AnchorOrRadius(merged)
            }
            (merged @ Self::AnchorOrRadius(_), Recourse::Radius) => merged,
            (Self::Unnamed | Self::Radius, Recourse::Radius) => Self::Radius,
            (Self::Unnamed, Recourse::IncomingShortOfCorner) => {
                Self::Window(CornerWindow::BehindIncomingRay)
            }
            (Self::Unnamed, Recourse::ThroughPoint { at_least, .. }) => {
                Self::ThroughPoint(at_least.as_ref())
            }
            (Self::Unnamed, Recourse::ArrivalBeyondCorner) => {
                Self::Window(CornerWindow::BehindArrivalAnchor)
            }
            (
                Self::Window(held @ CornerWindow::BehindIncomingRay),
                Recourse::IncomingShortOfCorner,
            )
            | (
                Self::Window(held @ CornerWindow::BehindArrivalAnchor),
                Recourse::ArrivalBeyondCorner,
            ) => Self::Window(held),
            (Self::Unnamed | Self::IncomingPoint, Recourse::IncomingPointShortOfCorner) => {
                Self::IncomingPoint
            }
            // A call that names its corner lists one, and only such a call
            // arrives through a point.
            (Self::IncomingPoint | Self::ThroughPoint(_), _)
            | (_, Recourse::IncomingPointShortOfCorner | Recourse::ThroughPoint { .. }) => {
                Self::Each
            }
            (
                Self::Window(_),
                Recourse::AnchorOrRadius { .. }
                | Recourse::Radius
                | Recourse::IncomingShortOfCorner
                | Recourse::ArrivalBeyondCorner,
            )
            | (
                Self::Radius | Self::AnchorOrRadius(_),
                Recourse::IncomingShortOfCorner | Recourse::ArrivalBeyondCorner,
            ) => Self::Each,
        }
    }
}

/// The pair's one recourse over its corners' recourses, in list order,
/// with the pair's radius lever where its corners merge into one menu.
fn write_pair_recourse(
    f: &mut core::fmt::Formatter<'_>,
    notation: Notation,
    recourses: &[Option<Recourse>],
    radius_lever: Option<&Told>,
) -> core::fmt::Result {
    let merged = PairRecourse::of(recourses);
    if matches!(merged, PairRecourse::Unnamed) {
        return Ok(());
    }
    f.write_str(". Recourse: ")?;
    match merged {
        PairRecourse::Unnamed => Ok(()),
        PairRecourse::AnchorOrRadius(anchors) => {
            let ordinals = recourses.len() > 1;
            let mut sep = "anchor ";
            for (k, targets) in anchors.iter().filter(|(_, a)| !a.is_empty()) {
                f.write_str(sep)?;
                write_anchor_targets(f, notation, targets)?;
                f.write_str(match (ordinals, k) {
                    (false, _) => " from the corner",
                    (true, 0) => " from the first corner",
                    (true, 1) => " from the second",
                    (true, _) => " from the next",
                })?;
                sep = ", or ";
            }
            if sep != "anchor " {
                f.write_str(", or ")?;
            }
            write_radius_lever(f, notation, radius_lever)
        }
        PairRecourse::Radius => f.write_str("reduce the radius"),
        PairRecourse::Window(CornerWindow::BehindIncomingRay) => write!(
            f,
            "start the incoming side short of the corner (end its leg, or move its \
             start); {CORNER_IS_NEVER_AUTHORED}"
        ),
        PairRecourse::Window(CornerWindow::BehindArrivalAnchor) => write!(
            f,
            "anchor the arrival side beyond the corner, within half a turn on an arc; \
             {CORNER_IS_NEVER_AUTHORED}"
        ),
        PairRecourse::IncomingPoint => write!(
            f,
            "end the incoming side's own arc short of the corner; {CORNER_IS_NEVER_AUTHORED}"
        ),
        PairRecourse::ThroughPoint(at_least) => {
            write_through_point(f, notation, at_least, radius_lever, "the corner")
        }
        PairRecourse::Each => {
            let mut sep = "";
            for (k, recourse) in recourses.iter().enumerate() {
                let Some(recourse) = recourse else { continue };
                let at = match k {
                    0 => "at the first corner",
                    1 => "at the second",
                    _ => "at the next",
                };
                write!(f, "{sep}{at}, ")?;
                recourse.write_for_one(f, notation)?;
                sep = "; ";
            }
            Ok(())
        }
    }
}

/// Typed refusals of the authoring algebra — geometry the lattice
/// cannot rule out, refused loudly (PATHS-DESIGN §3 "Refusals" and §4).
/// The verify layer's own errors ([`crate::ProfileError`]) still apply to the
/// lowered loop at [`crate::Profile::validate`], unchanged.
#[derive(Clone, Debug)]
pub enum PathError<T: Real> {
    /// §4 item 1: the junction's turn, levered by the shorter leg's
    /// arm, is zero at tolerance and does not definitely reverse — one
    /// refusal, one recourse, for any sub-ε_input margin. The margin is
    /// a product, so this is a smooth run onto the incoming direction
    /// or a real angle over a leg too short to state it, and the kernel
    /// does not judge which: if the angle is real, lengthen the shorter
    /// leg; if the tangency is intended onto a new carrier, author it
    /// structurally (`.tangent()` — `.tangent().arc_to(End { p })` for
    /// an arc — or the tangent-arc / seam-fillet close at the seam),
    /// which makes it exact by construction; if a straight continuation
    /// of the same line is intended, spell it `line(len)` off the
    /// directed point, where no junction exists to classify; otherwise
    /// move the geometry — the turn's own lever, as its undecided
    /// sibling ends. The message never forks on exactly-on vs in-band.
    JunctionTurnWithinTolerance {
        /// The turn and the shorter leg's arm it was levered by.
        turn: LeveredTurn,
    },
    /// §4 item 1, reverse class: the departure is within ε_input of
    /// the REVERSE of the incoming tangent — a cusp. One refusal, one
    /// recourse, and it is now the same SHAPE as the tangent class's:
    /// if the cusp is intended, author it structurally with
    /// `.cusp()`, which reverses the incoming ray exactly and DECLARES
    /// the joint; otherwise move the geometry. The declaration is where
    /// a cusp's intent lives — D1 declares it where the tangency is
    /// created and never infers it from a margin — which is why an
    /// authored near-reverse still refuses here.
    ///
    /// A leg whose own data fix how it leaves refuses by it too, where it
    /// leaves in reverse of the direction bound at its tip (PATHS-DESIGN
    /// §2 "Legs"). There `bound` says what bound that direction, which the
    /// way out depends on: a cusp may be declared already, and the entry
    /// has none.
    JunctionCusp {
        /// The classified turn margin sin φ · arm, meters.
        margin: Told,
        /// The lever arm, meters.
        arm: Told,
        /// What bound the direction that the leg leaves in reverse of;
        /// `None` where the two directions are two legs' own.
        bound: Option<DirectionBoundBy>,
    },
    /// **A declared cusp on a straight leg is left by a straight run**:
    /// `.cusp()` reverses the leg's own line exactly, so the run after
    /// it — a `line`, or the incoming run of the fillet that follows —
    /// lies back over the leg, and the loop is never simple. Refused at
    /// the close, naming the cusp, rather than handed to validation as
    /// an overlap of two segment indices.
    CuspDoublesBackOverLeg {
        /// The cusp: the straight leg's end.
        at: Point2<T>,
    },
    /// **The SEAM's own turn is zero at tolerance and nothing declared
    /// a joint**: the arriving direction against the entry's outgoing
    /// one, levered by the shorter of the closing leg's and the first
    /// leg's arms, does not clear the band — a smooth seam, or a real
    /// angle over a leg too short to state it. Start-only, because only a closing verb classifies
    /// the seam at all, and raised by EVERY closing verb — the two arc
    /// closers included, since a seam arrival has a recourse no
    /// departure has.
    ///
    /// PQ4 (§6) no longer refuses the seam outright: since the
    /// fifth-round ruling a DECLARED subdivision point and a DECLARED
    /// G1 joint are both admissible seams, and what this variant names
    /// is the UNDECLARED case — the one the ladder still refuses,
    /// because reading "the author meant a subdivision" off two
    /// directions that happen to agree is the inference nothing here
    /// makes.
    ///
    /// The recourse names both readings: lengthen the shorter leg if
    /// the angle is real; if the seam is smooth, DECLARE the joint;
    /// otherwise cut the loop at a corner. The arriving leg is the
    /// later-authored one, so the declaration rides the target and says
    /// which JOINT this is:
    /// [`Start::arrives_tangent`], legal on any closing verb and
    /// CHECKED, not inferred.
    /// Undeclared, the seam stays refused however the closing leg is
    /// spelled — `.tangent().line_to(Start)` does not reach it either, because
    /// the junction in band is the entry's, not the closer's.
    ///
    /// **This variant used to carry a `site` payload**, because a
    /// closing verb classifies two junctions and the older lattice
    /// refused both under one name. The departure half is gone: a
    /// tangent DEPARTURE on a closing leg is geometrically identical to
    /// one mid-chain, and since the declared closer landed the recourse
    /// is identical too (spell it structurally), so it now refuses
    /// [`JunctionTurnWithinTolerance`](Self::JunctionTurnWithinTolerance)
    /// exactly as any other departure does. What is left is the case
    /// that genuinely IS special, and the name says which.
    SeamTurnWithinTolerance {
        /// The seam's turn and the shorter leg's arm it was levered by.
        turn: LeveredTurn,
    },
    /// **The declared seam arrival's consistency refusal**: the closing
    /// leg targeted [`Start::arrives_tangent`] — declaring that the
    /// seam's joint is a tangent one, so that the arriving direction
    /// continues the entry's outgoing direction — and it definitely
    /// does not.
    ///
    /// Authored data contradicting itself, the arc verbs' consistency
    /// class and the exact mirror of
    /// [`ContinuationTargetOffRay`](Self::ContinuationTargetOffRay):
    /// there the intent is declared and the TARGET checked, here the
    /// intent is declared and the arriving DIRECTION checked. Not the
    /// value inference the ladder refuses — nothing reads intent off a
    /// coincidence, because the intent is what the target said. So the
    /// comparison is banded: an arrival the funnel cannot call
    /// continuous refuses here, one it cannot decide escalates, and one
    /// it calls continuous closes the loop.
    ///
    /// The datum is an ANGLE — the sine of the turn between the
    /// arriving direction and the entry's outgoing one — which means
    /// nothing until an arm says what it displaces, so it is LEVERED by
    /// the arriving leg's own arm (§4 item 1's precedent, and the
    /// mirror of the point-target check's decision to lever NOTHING:
    /// there the datum was already a length). `margin` is that product,
    /// in meters: the lateral distance the misalignment opens over the
    /// arriving leg. That is the point deviation the tolerance is
    /// defined about, so the threshold does not drift with leg length —
    /// the same physical miss at the seam gets the same verdict however
    /// long the closing leg is.
    ///
    /// An arrival that is REVERSED rather than merely off — the leg
    /// arriving anti-parallel to the entry's outgoing direction — is a
    /// cusp, and refuses [`JunctionCusp`](Self::JunctionCusp) as it
    /// does at any other junction: one fact, one refusal.
    SeamArrivalOffDirection {
        /// The declared arrival's miss, LEVERED to meters: the turn's
        /// sine times the arriving leg's arm.
        margin: Told,
        /// The lever: the arriving leg's arm (its own length for a
        /// straight closer, `radius.min(chord)` for an arc one).
        arm: Told,
    },
    /// **A declared seam arrival with no lever to measure it against.**
    /// The arriving leg's arm — its own length, or `radius.min(chord)`
    /// for an arc — is not definitely positive, so the levered turn and
    /// the levered alignment both read Zero and ANY arriving direction
    /// satisfies the declaration inside the band.
    ///
    /// [`junction_check`] meets the same degeneracy and refuses it (its
    /// side decision reading Zero is exactly "the arm itself is
    /// degenerate"); the declared twin owes the same refusal, because a
    /// declaration cannot rescue a junction nothing can measure. It is
    /// a DERIVED lever too short to carry the question, not
    /// [`NonpositiveLeg`](Self::NonpositiveLeg)'s extent the author
    /// wrote.
    SeamArrivalLeverTooShort {
        /// The degenerate lever, meters.
        arm: Told,
    },
    /// **A leg whose own data fix how it leaves, off the direction bound
    /// at its tip** (PATHS-DESIGN §2 "Legs"; `Gate::PathDepartureTurn`):
    /// [`ellipse_to`](PartialPath::ellipse_to), or
    /// [`arc_to`](PartialPath::arc_to) by `Bulge`, `Via` or `Center`, after
    /// `.tangent()`, `.cusp()`, `.turn(δ)`, `.angle(θ)` or
    /// `.toward(dx, dy)`. The
    /// direction and the leg's data both say the departure and disagree,
    /// so the leg is refused and never turned. The way out depends on what
    /// bound the direction, so the refusal carries it.
    ///
    /// A departure in reverse of the direction refuses
    /// [`JunctionCusp`](Self::JunctionCusp).
    DepartureOffDirection {
        /// The departure's miss, LEVERED to meters: the sine of the angle
        /// between the two directions times `arm`.
        margin: Told,
        /// The arm: the leg's own at its start, and no more than the
        /// arriving leg's where the direction is that leg's bearing.
        arm: Told,
        /// What bound the direction.
        by: DirectionBoundBy,
    },
    /// **A straight leg's target is not on the line the leg is bound
    /// to**: `line_to` from a directed tip, whose direction is bound
    /// before the leg names where it ends. The line is the one
    /// bound where the run's direction was (PATHS-DESIGN §2, "Legs").
    ///
    /// It is authored data contradicting itself, as
    /// [`ArcCenterNotEquidistant`](Self::ArcCenterNotEquidistant) is, and
    /// is banded as every comparison is: a target the band cannot decide
    /// escalates.
    ///
    /// The miss is the target's own lateral displacement from the line,
    /// in metres: the distance the authored point would have to move.
    ContinuationTargetOffRay {
        /// The target's distance across the run's line, meters: the
        /// classified margin, signed to the line's left. It is read from
        /// where the run's direction was bound, not from this leg's
        /// departure, which may itself stand off the line.
        across: Told,
        /// How far along the ray the target's foot lies, meters — the
        /// leg length the declaration asks for. Data, not a decision.
        along: Told,
        /// Which target it is, and so what can move.
        target: StraightTarget,
    },
    /// The fillet's virtual corner does not exist (see
    /// [`PathNoCornerReason`]).
    NoCornerForFillet {
        /// Which structural condition failed.
        reason: PathNoCornerReason<T>,
        /// The requested radius, meters (diagnostic).
        radius: Told,
    },
    /// **No corner of the carrier pair takes a fillet of the requested
    /// radius**: every corner that refused at the stage the answer
    /// comes from, each with its own reason and its own point.
    ///
    /// One envelope for the whole pair, because a refusal about a pair
    /// is about the corners of it. Where the two crossings refuse for
    /// different reasons — the common case — both sentences reach the
    /// author, and the deixis of each is "this corner", which is true
    /// because [`CornerRefusal::at`] is beside it.
    ///
    /// **The stage** is one of the arc-carrier resolve's two channels:
    /// a corner that passed the anchor windows and then failed to admit
    /// a tangent circle is the real answer and answers alone, so the
    /// windows' entries appear only when NO corner reached the
    /// construction. The two lists are never merged because
    /// `docs/FILLET-ATTR-SPEC.md`'s acceptance row asks for a ONE-entry
    /// envelope where only one crossing sits in the windows: a corner
    /// the author did not bracket, listed beside the answer about the
    /// one they did, is noise rather than attribution. So the entry
    /// list is NOT every derived corner — a pair derives up to two, and
    /// on most refusals only one of them is an entry.
    ///
    /// The refusals that name no corner at all outrank this envelope
    /// and are reported instead of it: the pair-level conditions
    /// ([`PathNoCornerReason`]) as
    /// [`NoCornerForFillet`](Self::NoCornerForFillet). A fact about the pair answers before a fact about one of its
    /// corners does. The straight carrier pair derives one corner and
    /// so carries a one-entry envelope of exactly this shape.
    ///
    /// [`CornerReason::PointOffTrimmedRun`] is a one-entry envelope too,
    /// and about the corner the selection picked rather than the stage:
    /// the pair's other corner is not offered in its place.
    ///
    /// **Where the step says which way the path turns**
    /// ([`Self::NoCornerOfPair::asked`]), that names one corner, and the
    /// envelope is about it alone.
    ///
    /// **Order is presentation, not truth**: entries are sorted by the
    /// sum of the distances from the corner to the two bracketing
    /// anchors, ascending, ties in enumeration order — the first
    /// sentence is the corner the author most plausibly meant. Nothing
    /// in the kernel branches on the order, and no entry outranks
    /// another.
    NoCornerOfPair {
        /// The requested radius, meters (diagnostic).
        radius: Told,
        /// The corners that REFUSED at the answering stage, nearest the
        /// bracketing anchors first. Never empty, and not necessarily
        /// every corner the pair derives.
        corners: Vec<CornerRefusal<T>>,
        /// Which entry's
        /// [`radius_at_anchor`](CornerReason::AnchorOutsideTrimmedExtent)
        /// is the pair's radius lever, the one its merged recourse
        /// names: the anchor-fit corner with the largest bound. `None`
        /// where no corner has one.
        radius_lever_of: Option<usize>,
        /// Where the step said which way the path turns, the corner it
        /// asked for, which is then the one entry.
        asked: Option<AskedCorner<T>>,
    },
    /// **The fillet arc is too shallow to be STORED as an arc.** A
    /// profile holds an arc as its chord and a carrier, and the loop's
    /// reader classifies that pair back through the same predicates
    /// validation runs: a fillet whose sagitta `r(1 − cos(θ/2))` sits
    /// at or below the run's ε is read as a *line*, and the carrier the
    /// door computed is then absent from what the profile holds — the
    /// tangency the fillet declares has nothing left to be about.
    ///
    /// So the door asks the reader's own question of the loop it is
    /// about to emit — `seg::build_seg` on the fillet arc and
    /// `seg::joint_tangency` on each joint the fillet declares — and
    /// refuses here rather than minting a declaration validation would
    /// contradict. `gate` and `margin` are that classification's,
    /// not a second expression for it.
    ///
    /// **Its sibling is
    /// [`FilletCarrierBelowSceneResolution`](Self::FilletCarrierBelowSceneResolution),
    /// and the two are deliberately NOT one variant.** They are the two
    /// ways a stored fillet loses its carrier, they are told apart by a
    /// fact the door has in hand (whether the stored segment reads as an
    /// arc), and their levers differ: a larger radius fixes this one,
    /// while that one's lever is the scene's magnitude, which a radius
    /// raises only once it outgrows the geometry's distance from the
    /// origin. D4 ¶1's addendum
    /// asks one message and one recourse per user situation, and
    /// `PathErrorKind` is the branchable discriminant a caller gets —
    /// merging them would put the only distinction into prose a caller
    /// would have to parse.
    FilletArcFlattenedInStorage {
        /// The fillet arc's stored sweep, radians (diagnostic).
        turn: Told,
        /// The requested fillet radius, meters (diagnostic).
        radius: Told,
        /// The arc's length, `radius · |turn|` meters (diagnostic).
        arc_length: Told,
        /// The gate whose classification refused the stored form.
        gate: Gate,
        /// The margin it classified, meters.
        margin: Told,
    },
    /// **The fillet's stored arc IS an arc, and the scene cannot
    /// resolve its carrier.** The sagitta is metres; what fails is the
    /// classification. A joint's turn is read off headings taken from
    /// DIFFERENCES of coordinates at the scene's own magnitude — a
    /// vertex less its arc's centre, a chord's two ends — and such a
    /// difference cancels first-order. Each leg's heading is that
    /// difference over the length it is taken across (an arc's radius
    /// `ρ`, a line's length), so levered by the joint's arm — the
    /// shorter leg's, never longer than the fillet's own `min(ρ, chord)`
    /// — the turn is read to no better than the rounding of `scale`. Where
    /// that is coarser than ε the joint cannot be
    /// classified whatever the turn is, and the lever is the magnitude,
    /// not the turn: see
    /// [`FilletArcFlattenedInStorage`](Self::FilletArcFlattenedInStorage)
    /// for why the two are separate variants.
    FilletCarrierBelowSceneResolution {
        /// The fillet arc's stored sweep, radians (diagnostic).
        turn: Told,
        /// The requested fillet radius, meters (diagnostic).
        radius: Told,
        /// The magnitude the refusing reading was a difference at,
        /// meters — the joint's two legs' vertices, carrier radii and
        /// centres, or the arc's own vertices where its carrier
        /// disagrees with them.
        scale: Told,
        /// The gate whose classification refused the stored form.
        gate: Gate,
        /// The margin it classified, meters.
        margin: Told,
    },
    /// A sharp arc LEG was reached while a fillet is still open (its
    /// arrival direction unbound). §2c binds an arc arrival by its own
    /// CARRIER, inside the fused verb — `fillet_arc(r, spec)` /
    /// `arc_fillet_arc(spec, r, spec2)` — so that the trim and the arc
    /// it is tangent to are ONE authoring act; an arc leg departing an
    /// already-positioned arrival point would instead claim the
    /// arrival direction a second time.
    ArcLegOnOpenFillet {
        /// What was reached, and what binds it instead.
        site: &'static str,
    },
    /// An arc leg (`arc_to`, or a fused verb's incoming arc) was reached
    /// from a point that a binder pair (`.at(p).angle(θ)`,
    /// `.at(p).toward(..)`) put on a fillet's straight arrival. The
    /// fillet's resolution ends at its tangent point, short of `p`, and
    /// no step draws the straight run between them: the arc would start
    /// at `p` while the chain ends at the tangent point. The far-end
    /// anchor departing tangent (`.angle(θ).to(p).tangent()`) authors
    /// the same chain with that run drawn as its leg.
    ///
    /// Interim: the refusal stands until Ev rules on `[ev]` PR 8631
    /// (`work/repeat/a-plain-fillet-might-give-way-to-fused-fillet-verbs.md`).
    /// If the open corner becomes a lattice state, this order becomes
    /// an absent table row and the refusal goes.
    ArcLegOnBoundArrival,
    /// A `.to(Start)` seam fillet reached a chain whose FIRST side is
    /// an arc: the seam retrims the entry vertex, and retrimming the
    /// start of an arc would slide it off its own carrier (LB5: a
    /// mid-arc seam vertex is authored topology). Closing onto a
    /// carrier while KEEPING the entry vertex is the arc-arrival close,
    /// `fillet_arc(r, Center { c, winding, p: Start })`.
    SeamRetrimsArcFirstSide,
    /// A leg length that is not definitely positive: a negative length
    /// would run the side BACKWARD, detaching the tip's anchored
    /// on-path points from the final path (§4 item 3's invariant,
    /// broken silently — the verify layer cannot see intent); a
    /// sub-ε_input length is a degenerate segment. A written length is
    /// classified through the funnel (`Gate::PathLegLength`); a `line_to`
    /// chord of exactly zero is refused here with no band asked.
    NonpositiveLeg {
        /// The refused length, meters (scalar-typed payload): the one
        /// written, or how far ahead of the departure the target stands.
        length: Told,
        /// The target that the author wrote, `None` where it is the
        /// length.
        target: Option<StraightTarget>,
    },
    /// **A leg to a written coordinate starts on it**
    /// (`Gate::PathCoordinateGap`), so there is no leg to draw.
    CoordinateAtDeparture {
        /// Which coordinate is written.
        axis: CoordinateAxis,
        /// The written coordinate, meters.
        at: Told,
    },
    /// **A leg's heading is shown not to meet the written coordinate**
    /// ahead of the leg, inside the session box
    /// (`Gate::PathCoordinateAhead`, `Gate::PathCoordinatePastTheBox`).
    CoordinateUnreached {
        /// Which coordinate is written.
        axis: CoordinateAxis,
        /// The written coordinate, meters.
        at: Told,
        /// Where the heading meets it instead.
        missed: CoordinateMissed,
    },
    /// A fillet radius that is not definitely positive: r = 0
    /// degenerates the arc and a negative r mirrors the tangent points
    /// past the corner — either way the tangent construction
    /// the fillet promises does not exist. Classified through the
    /// funnel (`Gate::PathFilletRadius`) at `.fillet(r)` itself, before an
    /// arrival can be authored against it.
    NonpositiveFilletRadius {
        /// The refused radius, meters (scalar-typed payload).
        radius: Told,
    },
    /// A [`circle`] radius that is not definitely positive: r = 0 is a
    /// point and r < 0 names no circle. Classified through the funnel
    /// (`Gate::PathCircleRadius`), consistent with the other sign gates.
    NonpositiveCircleRadius {
        /// The refused radius, meters (scalar-typed payload).
        radius: Told,
    },
    /// **§2c**: a fused/endpoint-free arc spec whose authored datum
    /// names no arc — a zero bulge (the arc degenerates to its chord),
    /// or a sweep angle / arc length that is not definitely positive.
    /// Classified through the funnel (`Gate::PathArcBulge` /
    /// `Gate::PathArcSweep`).
    DegenerateArcSpec {
        /// The refused authored datum (bulge, angle, or length).
        value: Told,
    },
    /// **An endpoint-free arc leg not definitely short of a full
    /// turn**: a `Sweep` angle or an `ArcLen` length whose arc length
    /// short of the full circle, `r(2π − θ)`, is not decided positive
    /// (`Gate::PathArcSweepFull`) — a turn of 2π or more, and one within
    /// the band of 2π (escalated, or refused where decided Zero). D1
    /// admits a one-segment full turn, but a leg leaves its own vertex
    /// for another: at a full turn its chord is zero, and the closed
    /// carrier is `circle` / `circle_split`'s, never a chained leg's.
    ArcSweepNotShortOfFullTurn {
        /// The refused swept angle, radians.
        angle: Told,
    },
    /// A [`rectangle`] width or height that is not definitely positive:
    /// a zero side is a segment and a negative one names no rectangle.
    /// Classified through the funnel (`Gate::PathRectangleSide`), consistent
    /// with the other sign gates.
    NonpositiveRectangleSide {
        /// Which side was refused: `"width"` or `"height"`.
        side: &'static str,
        /// The refused extent, meters (scalar-typed payload).
        length: Told,
    },
    /// An [`ellipse`](ellipse()) semi-axis that is not definitely positive: a zero
    /// one flattens the ellipse to a segment and a negative one names no
    /// ellipse (`Gate::PathEllipseSemiAxis`).
    NonpositiveEllipseSemiAxis {
        /// Which semi-axis was refused: `"along"` its direction, or
        /// `"across"` it.
        axis: &'static str,
        /// The refused semi-axis, meters.
        length: Told,
    },
    /// A [`circle_split`] subdivision count outside `2..=u32::MAX`.
    /// One vertex cannot carry a full turn (bulge = tan(θ/4) diverges
    /// at θ = 2π), so the smallest declared subdivision of a closed
    /// carrier is two arcs — which is [`circle`]'s own private
    /// lowering; and each arc is named by a `u32` piece index
    /// ([`crate::PieceRole::Piece`]), so a count past that bound would
    /// spell two arcs alike. A structural check, not a classified one:
    /// `n` is a count, never a measured value.
    CircleSplitCount {
        /// The refused subdivision count.
        n: usize,
    },
    /// A polygon authored from fewer than three vertices: a closed
    /// chain of straight legs needs three corners before it bounds
    /// anything, and two or fewer name a segment, a point or nothing
    /// at all. The recourse is to author the missing vertices. A
    /// structural check, not a classified one: `given` is a count,
    /// never a measured value.
    ///
    /// The count precondition belongs to a whole-table polygon door
    /// (`pncad::authoring::polygon`), which spells the table through
    /// this lattice; the lattice's own verbs take one vertex at a
    /// time and have no count to gate.
    PolygonTooFewVertices {
        /// The number of vertices given.
        given: usize,
    },
    /// A director spelled as components named no direction: the norm of
    /// `(dx, dy)` is within ε_input of zero
    /// ([`PartialPath::toward`]). Only the components' ratio is read,
    /// so the recourse is free — scale them up.
    ZeroDirection {
        /// The refused x component.
        dx: Told,
        /// The refused y component.
        dy: Told,
    },
    /// A vector a direction is derived from has **no finite length**:
    /// its components overflow the norm (past ~1e154), or one of them
    /// is not a number. Two doors raise it — the components director
    /// ([`PartialPath::toward`]) and the arc carrier's tangent, whose
    /// vector is the anchor's displacement from the centre.
    ///
    /// Distinct from [`PathError::ZeroDirection`] on purpose: the
    /// direction is **not** zero, and that arm's recourse — scale the
    /// components UP — is exactly backwards here.
    ///
    /// **The recourse is the ratio, not the geometry, wherever the
    /// caller holds the numbers.** Both doors read only the ratio of
    /// the components, so dividing the pair through by a common
    /// factor is free and always sufficient. At
    /// [`PartialPath::toward`] the caller spells the components and
    /// can do exactly that; at the arc carrier's tangent they are a
    /// displacement the caller does not hold directly, and moving the
    /// authored geometry into range is the way to reach the same
    /// division. Naming only the second would send a `toward` caller
    /// to move geometry that does not need moving — the
    /// recourse would be as wrong as a false cause.
    NonFiniteDirection {
        /// The refused x component.
        dx: Told,
        /// The refused y component.
        dy: Told,
    },
    /// A vector a direction is derived from has a length that
    /// **underflowed out of the format**: its components are small
    /// enough (below ~1e-162 at `f64`) that their squares are not
    /// representable, so `norm_squared` flushes to zero and the norm
    /// measures exactly zero for a vector that names a direction
    /// perfectly well.
    ///
    /// The underflow end of [`PathError::NonFiniteDirection`]'s
    /// question, and distinct from [`PathError::ZeroDirection`] for the
    /// reason its overflow sibling is: this vector is not zero, so a
    /// refusal that says its norm is "within tolerance of zero" names
    /// the wrong cause, and no tolerance lever reaches it — the squared
    /// norm is zero at every ε.
    ///
    /// **One door raises it today**: the arc carrier's tangent, whose
    /// vector is the anchor's displacement from the centre.
    /// [`PartialPath::toward`]'s components director deliberately does
    /// NOT — a pair spelled `(1e-200, 0)` is refused
    /// [`PathError::ZeroDirection`], whose sentence ("within tolerance
    /// of zero") is true of it and whose recourse ("scaling them up
    /// costs nothing") is already the one that works, because the
    /// caller holds the numbers. So the recourse named below leads with
    /// the free one and names the geometry only where the components
    /// are derived rather than spelled.
    UnderflowedDirection {
        /// The refused x component.
        dx: Told,
        /// The refused y component.
        dy: Told,
    },
    /// A `Via` mode's through-point is within ε_input of the CHORD LINE:
    /// the three points name no arc. On the chord the construction
    /// degenerates to the straight segment; off the far end it
    /// degenerates to the same line traversed as a ±π turn (an
    /// astronomically large carrier). One refusal for the whole
    /// collinear class — the recourse is to move the through-point off
    /// the chord, or to author the straight segment as a line.
    ArcViaCollinear {
        /// The through-point's signed perpendicular offset from the
        /// chord line, meters.
        offset: Told,
    },
    /// An arc leg's endpoints are within ε_input of each other: the
    /// chord is degenerate, so neither the via, the centre nor the bulge
    /// form determines an arc (a full turn is a closed carrier, which is
    /// [`circle`]'s business, not a chain leg's — PQ4). A tangent arc
    /// (`arc_to(End { .. })`, `arc_onto`) with one end on the line tangent at
    /// the other, on the side only a full turn reaches, refuses here too:
    /// the only arc tangent there is that full turn, and its chord is
    /// whatever the ends span.
    DegenerateArcChord {
        /// The chord length, meters.
        chord: Told,
    },
    /// A `Center` mode's centre is not equidistant from the two
    /// endpoints: the authored data contradicts itself. Refused, never
    /// repaired — silently re-projecting the centre (or the endpoint)
    /// onto a fitted circle would move an AUTHORED point, which §4
    /// item 3 forbids. The recourse is to fix whichever of the three
    /// authored points is wrong.
    ArcCenterNotEquidistant {
        /// |tip − centre|, meters.
        tip_radius: Told,
        /// |end − centre|, meters.
        end_radius: Told,
    },
    /// A `Center` mode's centre is within ε_input of an endpoint: the
    /// carrier has no radius, so the winding selects nothing.
    DegenerateArcCenter {
        /// The classified radius, meters.
        radius: Told,
    },
    /// An `ellipse_to`'s stretch factor is not positive: zero flattens
    /// the circle to a line, and a negative one mirrors it
    /// (`Gate::PathStretchFactor`). A positive one this small is not
    /// refused for that, but where it leaves the ellipse too thin
    /// ([`DegenerateStretch`](Self::DegenerateStretch)).
    NonpositiveStretchFactor {
        /// The refused factor.
        factor: Told,
    },
    /// An `ellipse_to`'s factor leaves the ellipse through the tip no
    /// size along one of its axes: that semi-axis is within the band of
    /// zero (`Gate::PathStretchSemiAxis`).
    DegenerateStretch {
        /// The factor.
        factor: Told,
        /// Which axis: `"along"` the stretch direction or `"across"` it.
        side: &'static str,
        /// The semi-axis, meters.
        semi_axis: Told,
    },
    /// An `ellipse_to`'s end is off the ellipse through its tip
    /// (`Gate::PathStretchEnd`): the authored data contradicts itself,
    /// and is refused and never repaired, as
    /// [`ArcCenterNotEquidistant`](Self::ArcCenterNotEquidistant) is.
    StretchEndOffEllipse {
        /// The tip's distance from the centre with the stretch undone,
        /// meters: the radius of the circle that is stretched.
        tip_radius: Told,
        /// The end's, meters.
        end_radius: Told,
        /// How far the end stands off the ellipse at the least, meters
        /// ([`Ellipse2::off_carrier_at_least`](geom_core::Ellipse2::off_carrier_at_least)):
        /// never over its distance from it, and under it where the end
        /// is far off.
        off: Told,
    },
    /// An `ellipse_to`'s ends are within the band of each other: the leg
    /// spans no arc short of the whole ellipse, which [`ellipse`](ellipse()) draws.
    DegenerateEllipseChord {
        /// The chord length, meters.
        chord: Told,
    },
    /// A straight leg closing at the start with no leg drawn before it:
    /// the tip is the start, so the leg spans nothing at every value.
    ClosesWithNothingDrawn,
    /// **An arc the path built is off what was authored**, read back
    /// at a point scalar (`seg::read_back_arc`): its start off its
    /// carrier, its landing off its end vertex, a `Via` arc's carrier off
    /// its through-point, or the other arc between its ends than the
    /// turn it was authored to. It was read at a magnitude inside the
    /// run's rounding reach. Every construction's arc meets all four over the reals,
    /// so this is its arithmetic losing digits: a kernel defect, not the
    /// input.
    ArcMissesAuthoredPoint {
        /// The segment the arc is: its step and role.
        piece: crate::structure::Piece,
        /// The verb that step called.
        verb: program::Verb,
        /// Which read missed.
        read: ArcRead,
        /// The authored point the read is about, meters: the start or
        /// end vertex, or a `Via` arc's `q`.
        point: Point2<T>,
        /// How far the stored arc is off what was authored, meters (for
        /// the branch, the length of the arc it built instead).
        miss: Told,
        /// The magnitude the read was taken at, meters.
        scale: Told,
        /// The stored arc's turn, radians.
        turn: Told,
        /// The turn sense the construction authored, where it authors
        /// one apart from its sweep.
        authored: Option<ArcSweep>,
    },
    /// **The same miss, where the scene cannot call it a defect**: the
    /// read's magnitude is past the run's rounding reach, or the read is
    /// not finite. The miss may be the input's conditioning or the
    /// construction's, which a point scalar cannot tell apart. Refused,
    /// not passed: a stored arc off what was authored is unusable either
    /// way, and the report names the step, the read and the miss so a
    /// construction that lost digits can still be told from a scene at
    /// its resolution.
    ArcMissBelowSceneResolution {
        /// The segment the arc is: its step and role.
        piece: crate::structure::Piece,
        /// The verb that step called.
        verb: program::Verb,
        /// Which read missed.
        read: ArcRead,
        /// The authored point the read is about, meters: the start or
        /// end vertex, or a `Via` arc's `q`.
        point: Point2<T>,
        /// How far the stored arc is off what was authored, meters (for
        /// the branch, the length of the arc it built instead).
        miss: Told,
        /// The magnitude the read was taken at, meters.
        scale: Told,
        /// The stored arc's turn, radians.
        turn: Told,
        /// The turn sense the construction authored, where it authors
        /// one apart from its sweep.
        authored: Option<ArcSweep>,
    },
    /// A gate could not decide at this scalar (in-band margin or
    /// poisoned input) — typed, never a guess. Its subject and ending
    /// are derived from the gate and the site.
    Escalated {
        /// Where the door raised it.
        site: EscalatedAt,
        /// The gate that escalated.
        gate: Gate,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// The run tolerance could not form a classification band.
    Band(geom_core::BandError),
    /// A GUIDED elaboration could not reproduce, at this scalar, a
    /// discrete decision the structure record hands it: the deciding
    /// predicate is indeterminate here, or it comes out definitely
    /// otherwise. Unreachable for an unguided pass, which has no
    /// record to disagree with.
    Structure(crate::structure::StructureRefusal),
    /// Elaborator backstop (PATHS-DESIGN §5): a leg reached emission
    /// without the bindings the surface guarantees, or a stored line's
    /// stride misses its own segment's end when the door reads it back
    /// (`seg::read_back_line`). Expected unreachable from the typed
    /// surface; reaching it is a design finding, not a silent fix.
    UnderdeterminedLeg {
        /// The elaboration site.
        site: &'static str,
    },
    /// Elaborator backstop (PATHS-DESIGN §5): a junction resolution
    /// received constraints it cannot have (e.g. the shared fillet
    /// closed form refused in a shape the algebra's own gates should
    /// have caught first). Expected unreachable from the typed
    /// surface; reaching it is a design finding.
    OverdeterminedJunction {
        /// The elaboration site.
        site: &'static str,
    },
    /// Kernel backstop: **the replay disagrees with the walk's
    /// schedule** ([`Schedule`]). It emitted past what the schedule
    /// settles at a step, in another role or order, left a scheduled
    /// piece neither drawn nor declared not drawn, set a segment twice,
    /// retrimmed where no retrim is settled, or lowered a step the walk
    /// refuses (`walk`). Expected unreachable; reaching it is a kernel
    /// bug, never a refusal of the program, so it is filed against no
    /// step ([`PathError::deferred`]).
    ScheduleDisagrees {
        /// What disagreed.
        site: &'static str,
        /// The walk's refusal, where the replay lowered a step the walk
        /// refuses.
        walk: Option<ShapeFault>,
    },
    /// A refusal about an earlier step than the one that raised it:
    /// a fillet is resolved by the step that fixes its arrival, and
    /// its stored form and every arc are re-read when the loop closes.
    /// The refusal is about `step`, the step a reader edits, which the
    /// replay names ([`program::ReplayError::step`]); its sentence names
    /// the later step that raised it.
    Deferred {
        /// The step the refusal is about, in program order.
        step: usize,
        /// The later step that raised it.
        raised_at: usize,
        /// What that later step was doing.
        deferral: Deferral,
        /// The refusal itself.
        refusal: Box<PathError<T>>,
    },
}

/// **Why a refusal about one step is raised at a later one**
/// ([`PathError::Deferred`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deferral {
    /// The step fixing a fillet's arrival resolves it.
    FilletResolution,
    /// The close fixes a fillet's arrival, and resolves it.
    FilletResolvedAtClose,
    /// The close re-reads each fillet arc's stored form.
    FilletStoredForm,
    /// The close reads each arc back against what was authored.
    ArcReadBack,
}

/// Which arm of [`PathError`] refused — the discriminant alone, with no
/// payload.
///
/// [`PathError`] is generic in the evaluation scalar and its arms carry
/// scalar payloads, so it can never be `Eq` and a derived `PartialEq`
/// would not be worth having: `Real` deliberately omits comparison
/// (`geom_core::real`'s module docs), so the impl would hold only where
/// the scalar supplies equality itself — `f64`, and neither `Interval`
/// (an enclosure compared for equality is not a geometric question) nor
/// `Dual` — and even at `f64` it is float `==`, which is not reflexive
/// at the poison value `Real`'s totality contract promises. This
/// projection drops exactly the part that cannot compare, so the CLASS
/// of a refusal rides anywhere the error itself cannot: into a
/// `PartialEq` error enum, a hash key, an FFI tag map.
///
/// One variant per [`PathError`] arm — the attribution
/// [`PathError::Deferred`] excepted, which is its refusal's class —
/// and [`PathError::kind`] matches exhaustively, so a new arm stops
/// this crate compiling until it is classed here. A consumer that maps
/// this enum is stopped only by a new variant here; one that matches
/// [`PathError`] itself under a wildcard is stopped by neither, which
/// is why the attribution peels ([`PathError::refusal`]) rather than
/// carrying a class of its own.
///
/// The exhaustiveness runs one way only. A variant here with no arm
/// behind it is a PHANTOM: nothing constructs it, so no test can reach
/// it, and the only build it reds is a downstream map's — `pncad-py`'s
/// `path_error_tag`. The fix at that red is to delete the phantom, not
/// to give it a tag; a tag minted for a phantom publishes an FFI name
/// no refusal can ever carry.
///
/// Deliberately NOT `Ord`. The declaration order mirrors [`PathError`]'s
/// for reading, but nothing depends on it and an order derived on a
/// public enum is a promise about a sequence that means nothing here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PathErrorKind {
    /// [`PathError::JunctionTurnWithinTolerance`].
    JunctionTurnWithinTolerance,
    /// [`PathError::JunctionCusp`].
    JunctionCusp,
    /// [`PathError::CuspDoublesBackOverLeg`].
    CuspDoublesBackOverLeg,
    /// [`PathError::SeamTurnWithinTolerance`].
    SeamTurnWithinTolerance,
    /// [`PathError::SeamArrivalOffDirection`].
    SeamArrivalOffDirection,
    /// [`PathError::SeamArrivalLeverTooShort`].
    SeamArrivalLeverTooShort,
    /// [`PathError::DepartureOffDirection`].
    DepartureOffDirection,
    /// [`PathError::ContinuationTargetOffRay`].
    ContinuationTargetOffRay,
    /// [`PathError::NoCornerForFillet`].
    NoCornerForFillet,
    /// [`PathError::NoCornerOfPair`].
    NoCornerOfPair,
    /// [`PathError::FilletArcFlattenedInStorage`].
    FilletArcFlattenedInStorage,
    /// [`PathError::FilletCarrierBelowSceneResolution`].
    FilletCarrierBelowSceneResolution,
    /// [`PathError::ArcLegOnOpenFillet`].
    ArcLegOnOpenFillet,
    /// [`PathError::ArcLegOnBoundArrival`].
    ArcLegOnBoundArrival,
    /// [`PathError::SeamRetrimsArcFirstSide`].
    SeamRetrimsArcFirstSide,
    /// [`PathError::NonpositiveLeg`].
    NonpositiveLeg,
    /// [`PathError::CoordinateAtDeparture`].
    CoordinateAtDeparture,
    /// [`PathError::CoordinateUnreached`].
    CoordinateUnreached,
    /// [`PathError::NonpositiveFilletRadius`].
    NonpositiveFilletRadius,
    /// [`PathError::NonpositiveCircleRadius`].
    NonpositiveCircleRadius,
    /// [`PathError::NonpositiveRectangleSide`].
    NonpositiveRectangleSide,
    /// [`PathError::NonpositiveEllipseSemiAxis`].
    NonpositiveEllipseSemiAxis,
    /// [`PathError::DegenerateArcSpec`].
    DegenerateArcSpec,
    /// [`PathError::ArcSweepNotShortOfFullTurn`].
    ArcSweepNotShortOfFullTurn,
    /// [`PathError::CircleSplitCount`].
    CircleSplitCount,
    /// [`PathError::PolygonTooFewVertices`].
    PolygonTooFewVertices,
    /// [`PathError::ZeroDirection`].
    ZeroDirection,
    /// [`PathError::NonFiniteDirection`].
    NonFiniteDirection,
    /// [`PathError::UnderflowedDirection`].
    UnderflowedDirection,
    /// [`PathError::ArcViaCollinear`].
    ArcViaCollinear,
    /// [`PathError::DegenerateArcChord`].
    DegenerateArcChord,
    /// [`PathError::ArcCenterNotEquidistant`].
    ArcCenterNotEquidistant,
    /// [`PathError::DegenerateArcCenter`].
    DegenerateArcCenter,
    /// [`PathError::NonpositiveStretchFactor`].
    NonpositiveStretchFactor,
    /// [`PathError::DegenerateStretch`].
    DegenerateStretch,
    /// [`PathError::StretchEndOffEllipse`].
    StretchEndOffEllipse,
    /// [`PathError::DegenerateEllipseChord`].
    DegenerateEllipseChord,
    /// [`PathError::ClosesWithNothingDrawn`].
    ClosesWithNothingDrawn,
    /// [`PathError::ArcMissesAuthoredPoint`].
    ArcMissesAuthoredPoint,
    /// [`PathError::ArcMissBelowSceneResolution`].
    ArcMissBelowSceneResolution,
    /// [`PathError::Escalated`].
    Escalated,
    /// [`PathError::Band`].
    Band,
    /// [`PathError::Structure`].
    Structure,
    /// [`PathError::UnderdeterminedLeg`].
    UnderdeterminedLeg,
    /// [`PathError::OverdeterminedJunction`].
    OverdeterminedJunction,
    /// [`PathError::ScheduleDisagrees`].
    ScheduleDisagrees,
}

/// **Where the path door raised an escalation**, closed: the site
/// whose levers its ending names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EscalatedAt {
    /// The door's own decisions: the caller's authoring, and the
    /// constructions it asked for.
    Door,
    /// The door's re-read of a fillet's stored form
    /// (`Core::fillets_carry_their_tangency`), which runs validation's
    /// segment and joint gates on a loop this door is about to store: a
    /// joint the caller never authored, so the levers are the stored
    /// form's own.
    StoredForm,
    /// The closing verb's read of the SEAM's own junction: the gate is
    /// the junction's, and the levers are the seam's, whose declaration
    /// rides the target ([`Start::arrives_tangent`]).
    Seam,
    /// The closing straight leg's read of the start against its run's
    /// line: the gate is any such leg's, and the start is no target to
    /// move.
    ClosingTarget,
}

impl<T: Real> From<Escalation> for PathError<T> {
    fn from(e: Escalation) -> Self {
        Self::escalated(e)
    }
}

impl<T: Real> PathError<T> {
    /// An escalation of the door's own decisions.
    pub(crate) fn escalated(e: Escalation) -> Self {
        Self::at(EscalatedAt::Door, e)
    }

    /// An escalation of the seam's junction read.
    pub(crate) fn at_seam(e: Escalation) -> Self {
        Self::at(EscalatedAt::Seam, e)
    }

    /// An escalation of a straight leg's `target` against its run's line.
    fn off_the_line(target: StraightTarget, e: Escalation) -> Self {
        let site = match target {
            StraightTarget::Point => EscalatedAt::Door,
            StraightTarget::Start => EscalatedAt::ClosingTarget,
        };
        Self::at(site, e)
    }

    /// An escalation of the stored-form re-read.
    pub(crate) fn stored_form(e: Escalation) -> Self {
        Self::at(EscalatedAt::StoredForm, e)
    }

    fn at(site: EscalatedAt, e: Escalation) -> Self {
        let (gate, source) = (e.decision(), e.erased());
        Self::Escalated { site, gate, source }
    }

    /// Which arm refused, without the payload.
    ///
    /// Exhaustive over [`PathError`]: adding an arm there is a compile
    /// error here, and a new variant of [`PathErrorKind`] is one in
    /// every consumer that maps it.
    pub fn kind(&self) -> PathErrorKind {
        match self {
            Self::JunctionTurnWithinTolerance { .. } => PathErrorKind::JunctionTurnWithinTolerance,
            Self::JunctionCusp { .. } => PathErrorKind::JunctionCusp,
            Self::CuspDoublesBackOverLeg { .. } => PathErrorKind::CuspDoublesBackOverLeg,
            Self::SeamTurnWithinTolerance { .. } => PathErrorKind::SeamTurnWithinTolerance,
            Self::SeamArrivalOffDirection { .. } => PathErrorKind::SeamArrivalOffDirection,
            Self::SeamArrivalLeverTooShort { .. } => PathErrorKind::SeamArrivalLeverTooShort,
            Self::DepartureOffDirection { .. } => PathErrorKind::DepartureOffDirection,
            Self::ContinuationTargetOffRay { .. } => PathErrorKind::ContinuationTargetOffRay,
            Self::NoCornerForFillet { .. } => PathErrorKind::NoCornerForFillet,
            Self::NoCornerOfPair { .. } => PathErrorKind::NoCornerOfPair,
            Self::FilletArcFlattenedInStorage { .. } => PathErrorKind::FilletArcFlattenedInStorage,
            Self::FilletCarrierBelowSceneResolution { .. } => {
                PathErrorKind::FilletCarrierBelowSceneResolution
            }
            Self::ArcLegOnOpenFillet { .. } => PathErrorKind::ArcLegOnOpenFillet,
            Self::ArcLegOnBoundArrival => PathErrorKind::ArcLegOnBoundArrival,
            Self::SeamRetrimsArcFirstSide => PathErrorKind::SeamRetrimsArcFirstSide,
            Self::NonpositiveLeg { .. } => PathErrorKind::NonpositiveLeg,
            Self::CoordinateAtDeparture { .. } => PathErrorKind::CoordinateAtDeparture,
            Self::CoordinateUnreached { .. } => PathErrorKind::CoordinateUnreached,
            Self::NonpositiveFilletRadius { .. } => PathErrorKind::NonpositiveFilletRadius,
            Self::NonpositiveCircleRadius { .. } => PathErrorKind::NonpositiveCircleRadius,
            Self::NonpositiveRectangleSide { .. } => PathErrorKind::NonpositiveRectangleSide,
            Self::NonpositiveEllipseSemiAxis { .. } => PathErrorKind::NonpositiveEllipseSemiAxis,
            Self::DegenerateArcSpec { .. } => PathErrorKind::DegenerateArcSpec,
            Self::ArcSweepNotShortOfFullTurn { .. } => PathErrorKind::ArcSweepNotShortOfFullTurn,
            Self::CircleSplitCount { .. } => PathErrorKind::CircleSplitCount,
            Self::PolygonTooFewVertices { .. } => PathErrorKind::PolygonTooFewVertices,
            Self::ZeroDirection { .. } => PathErrorKind::ZeroDirection,
            Self::NonFiniteDirection { .. } => PathErrorKind::NonFiniteDirection,
            Self::UnderflowedDirection { .. } => PathErrorKind::UnderflowedDirection,
            Self::ArcViaCollinear { .. } => PathErrorKind::ArcViaCollinear,
            Self::DegenerateArcChord { .. } => PathErrorKind::DegenerateArcChord,
            Self::ArcCenterNotEquidistant { .. } => PathErrorKind::ArcCenterNotEquidistant,
            Self::DegenerateArcCenter { .. } => PathErrorKind::DegenerateArcCenter,
            Self::NonpositiveStretchFactor { .. } => PathErrorKind::NonpositiveStretchFactor,
            Self::DegenerateStretch { .. } => PathErrorKind::DegenerateStretch,
            Self::StretchEndOffEllipse { .. } => PathErrorKind::StretchEndOffEllipse,
            Self::DegenerateEllipseChord { .. } => PathErrorKind::DegenerateEllipseChord,
            Self::ClosesWithNothingDrawn => PathErrorKind::ClosesWithNothingDrawn,
            Self::ArcMissesAuthoredPoint { .. } => PathErrorKind::ArcMissesAuthoredPoint,
            Self::ArcMissBelowSceneResolution { .. } => PathErrorKind::ArcMissBelowSceneResolution,
            Self::Escalated { .. } => PathErrorKind::Escalated,
            Self::Band(_) => PathErrorKind::Band,
            Self::Structure(_) => PathErrorKind::Structure,
            Self::UnderdeterminedLeg { .. } => PathErrorKind::UnderdeterminedLeg,
            Self::OverdeterminedJunction { .. } => PathErrorKind::OverdeterminedJunction,
            Self::ScheduleDisagrees { .. } => PathErrorKind::ScheduleDisagrees,
            Self::Deferred { refusal, .. } => refusal.kind(),
        }
    }

    /// The refusal itself, under its attribution to an earlier step
    /// ([`Self::Deferred`]) where it has one.
    #[must_use]
    pub fn refusal(&self) -> &Self {
        match self {
            Self::Deferred { refusal, .. } => refusal,
            other => other,
        }
    }

    /// The earlier step this refusal is about, where a later step
    /// raised it ([`Self::Deferred`]); `None` where it is the raising
    /// step's own.
    #[must_use]
    pub fn step(&self) -> Option<usize> {
        match self {
            Self::Deferred { step, .. } => Some(*step),
            _ => None,
        }
    }

    /// Files `refusal`, raised at `raised_at`, against `step` where
    /// that is an earlier one. A refusal already filed keeps its step.
    ///
    /// A refusal raised while a fillet is resolved is the fillet's
    /// unless its recourse edits only the arrival
    /// ([`Self::edits_only_the_arrival`]), or it is a junction's: a
    /// junction a director bound before the fillet is read again at the
    /// fillet's run in, and a junction is charged to the step whose
    /// leg leaves it, here the arrival's ([`Self::is_junction`]). Both
    /// stay the raising step's own.
    pub(crate) fn deferred(
        step: usize,
        raised_at: usize,
        deferral: Deferral,
        refusal: Self,
    ) -> Self {
        let resolving = matches!(
            deferral,
            Deferral::FilletResolution | Deferral::FilletResolvedAtClose
        );
        if step == raised_at
            || matches!(refusal, Self::ScheduleDisagrees { .. })
            || refusal.step().is_some()
            || (resolving && (refusal.edits_only_the_arrival() || refusal.is_junction()))
        {
            return refusal;
        }
        Self::Deferred {
            step,
            raised_at,
            deferral,
            refusal: Box::new(refusal),
        }
    }

    /// Whether every lever this refusal offers moves the fillet's
    /// arrival and nothing else: a corner behind the arrival's anchor,
    /// or an anchor fit whose only lever is the arrival leg's anchor.
    fn edits_only_the_arrival(&self) -> bool {
        match self {
            Self::NoCornerOfPair { corners, .. } => {
                !corners.is_empty()
                    && corners.iter().all(|c| match c.reason.recourse() {
                        Some(Recourse::ArrivalBeyondCorner) => true,
                        Some(Recourse::AnchorOrRadius {
                            anchors,
                            radius: None,
                        }) => {
                            !anchors.is_empty()
                                && anchors
                                    .iter()
                                    .all(|(leg, _)| *leg == crate::FilletLeg::Outgoing)
                        }
                        _ => false,
                    })
            }
            _ => false,
        }
    }

    /// Whether this is a junction's refusal ([`junction_check`]'s).
    fn is_junction(&self) -> bool {
        match self {
            Self::JunctionTurnWithinTolerance { .. }
            | Self::SeamTurnWithinTolerance { .. }
            | Self::JunctionCusp { .. } => true,
            Self::Escalated { gate, .. } => gate.of_junction(),
            _ => false,
        }
    }
}

/// **What a straight leg ends at**, which decides what its author can
/// move where the leg does not reach it
/// ([`PathError::ContinuationTargetOffRay`], [`PathError::NonpositiveLeg`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StraightTarget {
    /// A written point.
    Point,
    /// The chain's own entry, which other legs leave from: the leg's
    /// departure and its direction are what can move.
    Start,
}

impl StraightTarget {
    /// The lever where the target is off the line of the leg's run,
    /// decided or not.
    const fn onto_the_line(self) -> &'static str {
        match self {
            Self::Point => crate::gate::CONTINUATION_TARGET_LEVER,
            Self::Start => {
                "turn the direction bound before this leg toward the start, or leave it out, \
                 or move the point that the leg leaves from"
            }
        }
    }

    /// The way out where the target is not ahead of the departure.
    const fn ahead(self) -> &'static str {
        match self {
            Self::Point => {
                "move the target ahead of that point, or, where a direction is bound before the \
                 leg, bind the opposite one"
            }
            Self::Start => {
                "move the point that the leg leaves from, so that the start is ahead of it, or, \
                 where a direction is bound before the leg, bind the opposite one"
            }
        }
    }
}

/// **Which coordinate of a point a written number fixes**
/// ([`Step::LineToCoordinate`]). `Display` is its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CoordinateAxis {
    /// `x`.
    X,
    /// `y`.
    Y,
}

impl CoordinateAxis {
    /// This one of a pair of coordinates.
    fn of<T>(self, [x, y]: [T; 2]) -> T {
        match self {
            Self::X => x,
            Self::Y => y,
        }
    }

    /// `p` with this coordinate written `at`.
    fn written<T: Real>(self, p: Point2<T>, at: T) -> Point2<T> {
        match self {
            Self::X => Point2::new(at, p.y),
            Self::Y => Point2::new(p.x, at),
        }
    }
}

impl core::fmt::Display for CoordinateAxis {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::X => "x",
            Self::Y => "y",
        })
    }
}

/// **Where a leg's heading meets the coordinate that it does not reach**
/// ([`PathError::CoordinateUnreached`]). `Display` is the clause.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CoordinateMissed {
    /// Behind the leg's departure.
    Behind,
    /// Farther off than any two points of the session box stand apart, or
    /// nowhere.
    PastTheBox,
    /// Nowhere in the box, whatever the heading: the coordinate itself is
    /// that far off.
    OutsideTheBox,
}

impl core::fmt::Display for CoordinateMissed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Behind => "the coordinate is behind it",
            Self::PastTheBox => {
                "it runs level with the coordinate, or meets it only past the session box"
            }
            Self::OutsideTheBox => "the coordinate lies outside the session box",
        })
    }
}

/// **What bound the direction at a tip**, which is what the way out of a
/// leg that leaves otherwise depends on
/// ([`PathError::DepartureOffDirection`], [`PathError::JunctionCusp`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DirectionBoundBy {
    /// `.tangent()`: the bearing of the leg before, a joint declared
    /// smooth.
    Tangent,
    /// `.cusp()`: its reverse, a joint declared a cusp.
    Cusp,
    /// `.angle(θ)`, `.toward(dx, dy)` or `.turn(δ)`: a direction that the
    /// author wrote.
    Author,
}

impl DirectionBoundBy {
    /// The way out of a leg that leaves off the direction this bound.
    const fn way_out(self) -> &'static str {
        match self {
            Self::Tangent => {
                "leave out \"continue smoothly\" (`tangent`), and the joint is a corner, or change the \
                 leg so that it leaves along the leg before it"
            }
            Self::Cusp => {
                "leave out the cusp (`cusp`), and the joint is a corner, or change the leg so that \
                 it leaves straight back along the leg before it"
            }
            Self::Author => DEPARTURE_RECOURSE,
        }
    }

    /// The way out of a leg that leaves the opposite way to it. The same
    /// leg with its other winding leaves the tip exactly the other way.
    const fn way_out_reversed(self) -> &'static str {
        match self {
            Self::Tangent => {
                "give the leg the other winding, or, where the path is to turn straight back \
                 here, declare a cusp (`cusp`) in place of \"continue smoothly\" (`tangent`)"
            }
            Self::Cusp => {
                "continue smoothly (`tangent`) in place of the cusp (`cusp`), since the joint is \
                 smooth, or give the leg the other winding"
            }
            Self::Author => "give the leg the other winding, or leave the direction out",
        }
    }
}

/// A length the kernel derived, as a refusal tells it.
pub(crate) fn length<T: Real>(x: T) -> Told {
    Told::computed(&x, Dimension::Length)
}

/// An angle the kernel derived, as a refusal tells it.
pub(crate) fn angle<T: Real>(x: T) -> Told {
    Told::computed(&x, Dimension::Angle)
}

/// A ratio the kernel derived, as a refusal tells it.
pub(crate) fn ratio<T: Real>(x: T) -> Told {
    Told::computed(&x, Dimension::Dimensionless)
}

/// **A radius lever**: the largest radius whose fillet fits, offered no
/// farther below it than `exact_fit_edge`, the radius whose fit margin
/// is the exact-fit reach.
pub(crate) fn radius_lever<T: Real>(boundary: T, exact_fit_edge: T) -> Told {
    Told::at_most_within(&boundary, &exact_fit_edge, Dimension::Length)
}

/// A length the caller authored, as a refusal tells it back.
pub(crate) fn authored_length<T: Real>(x: T) -> Told {
    Told::given(&x, Dimension::Length)
}

/// An angle the caller authored, as a refusal tells it back.
pub(crate) fn authored_angle<T: Real>(x: T) -> Told {
    Told::given(&x, Dimension::Angle)
}

/// A dimensionless number the caller authored, as a refusal tells it
/// back.
pub(crate) fn authored_ratio<T: Real>(x: T) -> Told {
    Told::given(&x, Dimension::Dimensionless)
}

/// **What a person changes to answer a path refusal**: the closed set
/// of a path decision's levers ([`geom_core::Story`]), as data each door
/// spells in its own words (the Python door's `.cusp()`, the viewer's
/// declared cusp).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathLever {
    /// A cusp declared at the junction: the reversal, written as meant.
    DeclareCusp,
    /// The geometry at the junction, moved.
    Geometry,
}

/// The junction cusp's account ([`PathError::story`]).
#[derive(Debug)]
struct CuspAccount {
    margin: Told,
    arm: Told,
}

impl Tell for CuspAccount {
    fn tell(&self, notation: Notation, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the junction's turn reverses at any precision you could care about (turn margin \
             {} on a {} arm), and a reversal is a cusp only where one is declared",
            self.margin.told_in(notation),
            self.arm.told_in(notation)
        )
    }
}

impl<T: Real> PathError<T> {
    /// **The decision's story** ([`geom_core::Story`]): its headline, its
    /// mechanism, and its levers. `None` for a decision whose story is
    /// not yet written apart from its sentence.
    #[must_use]
    pub fn story(&self) -> Option<geom_core::Story<PathLever>> {
        match self {
            Self::JunctionCusp {
                margin,
                arm,
                bound: None,
            } => Some(geom_core::Story {
                headline: geom_core::Sentence::from(
                    "the path turns straight back on itself here, a cusp nobody declared",
                ),
                account: geom_core::Sentence::new(CuspAccount {
                    margin: margin.clone(),
                    arm: arm.clone(),
                }),
                levers: vec![PathLever::DeclareCusp, PathLever::Geometry],
            }),
            _ => None,
        }
    }
}

impl<T: Real> core::fmt::Display for PathError<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.tell(Notation::CANONICAL, f)
    }
}

impl<T: Real> Tell for PathError<T> {
    fn tell(&self, notation: Notation, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::JunctionTurnWithinTolerance { turn } => write!(
                f,
                "this junction's turn, {turn}, is zero at tolerance. Recourse: \
                 {JUNCTION_TURN_LEVER}",
                turn = turn.told_in(notation)
            ),
            Self::CuspDoublesBackOverLeg { at } => write!(
                f,
                "the cusp at {at} reverses a straight leg, and the straight run after it \
                 lies back over that leg. Recourse: leave the cusp on an arc (a tangent arc, or a \
                 fillet whose tangent point is the leg's end), or turn instead of reversing",
                at = told_point(at).told_in(notation)
            ),
            Self::JunctionCusp {
                margin,
                arm,
                bound: Some(by),
            } => write!(
                f,
                "this leg's own data fix how it leaves, and it leaves the opposite way to the \
                 direction bound before it (turn margin {margin} on a {arm} arm). Recourse: \
                 {way_out}",
                margin = margin.told_in(notation),
                arm = arm.told_in(notation),
                way_out = by.way_out_reversed()
            ),
            Self::JunctionCusp {
                margin,
                arm,
                bound: None,
            } => write!(
                f,
                "this junction reverses onto the incoming direction at any precision you \
                 could care about (turn margin {margin} on a {arm} arm): an undeclared \
                 cusp. Recourse: if intended, declare a cusp (`cusp`) at an interior junction; \
                 otherwise move the geometry. Where this is a loop\'s closing leg, it arrives REVERSED: \
                 rotate the loop\'s authoring origin, or cut the seam at a corner",
                margin = margin.told_in(notation),
                arm = arm.told_in(notation)
            ),
            Self::SeamTurnWithinTolerance { turn } => write!(
                f,
                "the SEAM's turn, {turn}, is zero at tolerance and undeclared. Recourse: \
                 {SEAM_TURN_RECOURSE}",
                turn = turn.told_in(notation)
            ),
            Self::SeamArrivalOffDirection { margin, arm } => write!(
                f,
                "the seam declared arriving tangent (`arrives_tangent`) does not continue the \
                 entry\'s outgoing direction: it misses by {margin} over the arriving \
                 leg\'s {arm} arm. {recourse}",
                recourse = geom_core::move_recourse!(
                    "so it arrives along that side, or end at Start undeclared, a corner; for \
                     an arc tangent at both ends, use \"head at angle\" (`angle`), \"fillet corner\" (`fillet`) and \"close with \
                     the fillet\" (`to`)"
                ),
                margin = margin.told_in(notation),
                arm = arm.told_in(notation)
            ),
            Self::SeamArrivalLeverTooShort { arm } => write!(
                f,
                "the declared seam arrival has no lever: the closing leg\'s arm is {arm}, \
                 not definitely positive, so its direction cannot be checked. Recourse: \
                 lengthen the closing leg or move the entry off it, or drop the vertex if it \
                 was not wanted",
                arm = arm.told_in(notation)
            ),
            Self::DepartureOffDirection { margin, arm, by } => write!(
                f,
                "this leg's own data fix how it leaves, and it leaves {margin} off the \
                 direction bound before it, over an arm of {arm}. Recourse: {way_out}",
                margin = margin.told_in(notation),
                arm = arm.told_in(notation),
                way_out = by.way_out()
            ),
            Self::ContinuationTargetOffRay {
                across,
                along,
                target,
            } => write!(
                f,
                "this straight leg\'s target is not on its run\'s line (the line bound where the \
                 run\'s direction was bound): it misses by {across} across the line, {along} \
                 along it from the departing point. Recourse: {lever}{turned}",
                lever = target.onto_the_line(),
                turned = match target {
                    // Its lever offers the corner itself.
                    StraightTarget::Start => "",
                    StraightTarget::Point => {
                        "; if a turn was meant, leave out the direction bound before this \
                         \"line to\" (`line_to`)"
                    }
                },
                across = across.told_in(notation),
                along = along.told_in(notation)
            ),
            Self::NoCornerForFillet { reason, radius } => {
                let what = match reason {
                    PathNoCornerReason::CarriersTangent => String::from(
                        "the two carriers touch tangentially at tolerance — no corner exists (if \
                         they are meant to run tangentially, leave the fillet out and continue \
                         smoothly (`tangent`), or at the seam end at Start, arriving tangent \
                         (`arrives_tangent`))",
                    ),
                    PathNoCornerReason::CarriersDoNotMeet => String::from(
                        "the two carriers do not meet: a ray missing its circle, or circles \
                         disjoint, concentric, or one inside the other",
                    ),
                    PathNoCornerReason::TurnWithinTolerance { turn, corner } => {
                        let recourse = match turn.lever_of {
                            TurnLever::ShorterLeg => {
                                crate::fillet_recourse::FILLET_TURN_INBAND_RECOURSE
                            }
                            TurnLever::AnchorSeparation => {
                                crate::fillet_recourse::FILLET_ANCHOR_TURN_RECOURSE
                            }
                            TurnLever::FilletRadius => {
                                crate::fillet_recourse::FILLET_ALONG_TURN_RECOURSE
                            }
                        };
                        let at = corner.map_or_else(String::new, |at| {
                            format!(" at corner {}", told_point(&at).told_in(notation))
                        });
                        format!(
                            "its turn{at}, {turn}, is zero at tolerance. Recourse: {recourse}",
                            at = at.told_in(notation),
                            turn = turn.told_in(notation)
                        )
                    }
                };
                write!(
                    f,
                    "no corner for a radius-{radius} fillet: {what}",
                    radius = radius.told_in(notation)
                )
            }
            Self::NoCornerOfPair {
                radius,
                corners,
                radius_lever_of,
                asked,
            } => {
                // The count is of ENTRIES — the corners that refused at
                // the answering stage — and the sentence says so. A
                // carrier pair derives up to two corners and most
                // refusals list only one of them, so "n derived
                // corners" would be false about the pair on the
                // majority of refusals, and a false fact in a refusal
                // is worse than no fact.
                //
                // A run that leaves its point out refuses the one fillet
                // the ladder picks, so that sentence claims nothing of
                // the pair's other corner.
                let radius = radius.told_in(notation);
                let way = |side| match side {
                    ArcSide::Left => "left",
                    ArcSide::Right => "right",
                };
                if let Some(AskedCorner { turns, .. }) = asked {
                    write!(
                        f,
                        "no radius-{radius} fillet rounds the corner where the path turns {turns}",
                        turns = way(*turns)
                    )?;
                } else if corners
                    .iter()
                    .any(|c| matches!(c.reason, CornerReason::PointOffTrimmedRun))
                {
                    write!(
                        f,
                        "the radius-{radius} fillet nearest its corner is not taken"
                    )?;
                } else {
                    write!(
                        f,
                        "no corner of these carriers takes a radius-{radius} fillet"
                    )?;
                }
                for corner in corners {
                    write!(f, "; {corner}", corner = corner.told_in(notation))?;
                }
                // The unbounded swallow's hedge is about the PAIR — its
                // class bound is necessary and not sufficient — so it
                // is said once, after every corner, not per corner.
                if corners.iter().any(|c| {
                    matches!(
                        c.reason,
                        CornerReason::EnclosesLegCarrier {
                            largest_tangent_radius: None,
                            ..
                        }
                    )
                }) {
                    let these = match asked {
                        Some(_) => "this corner",
                        None => "these carriers",
                    };
                    write!(f, "; {these} may admit no fillet at all")?;
                }
                if let Some(AskedCorner { turns, other }) = asked {
                    write!(
                        f,
                        "; the sides also cross at {other}, where it turns {turns}",
                        other = told_point(other).told_in(notation),
                        turns = way(turns.opposite())
                    )?;
                }
                let recourses: Vec<Option<Recourse>> =
                    corners.iter().map(|c| c.reason.recourse()).collect();
                let radius_lever = radius_lever_of
                    .and_then(|k| corners.get(k))
                    .and_then(|corner| corner.reason.radius_lever());
                write_pair_recourse(f, notation, &recourses, radius_lever)
            }
            Self::FilletArcFlattenedInStorage {
                turn,
                radius,
                arc_length,
                gate,
                margin,
            } => write!(
                f,
                "a radius-{radius} fillet through a turn of {turn} is a {arc_length} \
                 arc, too shallow to store as a chord and a carrier ('{}' classifies \
                 it at {margin}). Recourse: {FILLET_FLATTENED_RECOURSE}",
                gate.erased(),
                radius = radius.told_in(notation),
                turn = turn.told_in(notation),
                arc_length = arc_length.told_in(notation),
                margin = margin.told_in(notation)
            ),
            Self::FilletCarrierBelowSceneResolution {
                turn,
                radius,
                scale,
                gate,
                margin,
            } => write!(
                f,
                "a radius-{radius} fillet through a turn of {turn} needs a tangency \
                 the scene cannot resolve at lengths of about {scale} \
                 ('{}' classifies it at {margin}). Recourse: \
                 {FILLET_SCENE_RESOLUTION_RECOURSE}",
                gate.erased(),
                radius = radius.told_in(notation),
                turn = turn.told_in(notation),
                scale = scale.told_in(notation),
                margin = margin.told_in(notation)
            ),
            Self::ArcLegOnOpenFillet { site } => write!(f, "{site}"),
            Self::ArcLegOnBoundArrival => write!(
                f,
                "this arc leaves a point placed on a fillet's straight arrival, and nothing \
                 draws the run from the fillet's tangent point to that point. Recourse: end \
                 the arrival at the point, by \"head at angle\" (`angle`) then \"end fillet \
                 side at\" (`to`) in place of \"anchor side at\" (`at`), and continue smoothly (`tangent`) \
                 into the arc; \"fillet corner onto arc\" (`fillet_arc`) is a different shape"
            ),
            Self::DegenerateArcSpec { value } => write!(
                f,
                "this arc spec's authored datum ({value}) names no arc: a zero bulge \
                 degenerates to the chord (author a line), and a sweep angle or arc length \
                 must be definitely positive",
                value = value.told_in(notation)
            ),
            Self::ArcSweepNotShortOfFullTurn { angle } => write!(
                f,
                "this arc leg turns {angle}, which is not short of a full turn: a leg \
                 sweeps less than 2π; a whole circle is a loop of its own, a circle (`circle`), \
                 or a split circle (`circle_split`) to place its seams",
                angle = angle.told_in(notation)
            ),
            Self::SeamRetrimsArcFirstSide => write!(
                f,
                "a seam fillet retrims the entry vertex, so it needs a straight first side; \
                 to close onto an arc carrier and keep the entry vertex, use \"fillet corner \
                 onto arc\" (`fillet_arc`) with the arc by its centre and ending at Start"
            ),
            Self::NonpositiveLeg {
                length,
                target: Some(target),
            } => write!(
                f,
                "this straight leg's target is not ahead of the point that the leg leaves from: \
                 it stands {length} along the way the leg heads. Recourse: {way_out}",
                length = length.told_in(notation),
                way_out = target.ahead()
            ),
            Self::NonpositiveLeg {
                length,
                target: None,
            } => write!(
                f,
                "a leg must advance the tip by a definitely positive length (got {length}): \
                 a negative length runs the side backward and detaches anchored points from \
                 the final path (every authored point lies on the final path, authored once); \
                 a sub-tolerance length is a degenerate segment",
                length = length.told_in(notation)
            ),
            Self::CoordinateAtDeparture { axis, at } => write!(
                f,
                "this leg runs to {axis} = {at}, and starts there already. Recourse: {lever}",
                at = at.told_in(notation),
                lever = crate::gate::COORDINATE_GAP_LEVER
            ),
            Self::CoordinateUnreached { axis, at, missed } => write!(
                f,
                "this leg's heading does not reach {axis} = {at}: {missed}. Recourse: {lever}",
                at = at.told_in(notation),
                lever = match missed {
                    CoordinateMissed::Behind | CoordinateMissed::PastTheBox => {
                        crate::gate::COORDINATE_HEADING_LEVER
                    }
                    CoordinateMissed::OutsideTheBox => crate::gate::COORDINATE_PLACE_LEVER,
                }
            ),
            Self::NonpositiveFilletRadius { radius } => write!(
                f,
                "a fillet needs a definitely positive radius (got {radius}): r = 0 \
                 degenerates the arc and a negative r mirrors the tangent points past the \
                 corner — no tangent construction exists to declare",
                radius = radius.told_in(notation)
            ),
            Self::NonpositiveCircleRadius { radius } => write!(
                f,
                "a circle needs a definitely positive radius (got {radius}): r = 0 is a \
                 point and r < 0 names no circle",
                radius = radius.told_in(notation)
            ),
            Self::NonpositiveRectangleSide { side, length } => write!(
                f,
                "a rectangle needs a definitely positive {side} (got {length}): a zero side \
                 is a segment and a negative one names no rectangle. Recourse: author a \
                 positive {side}",
                length = length.told_in(notation)
            ),
            Self::NonpositiveEllipseSemiAxis { axis, length } => write!(
                f,
                "an ellipse needs a definitely positive semi-axis {axis} its direction (got \
                 {length}): a zero one leaves a segment and a negative one names no ellipse. \
                 Recourse: author a positive semi-axis",
                length = length.told_in(notation)
            ),
            Self::CircleSplitCount { n } => write!(
                f,
                "a split circle (`circle_split`) needs between 2 and {max} arcs (got n = {n}): a single vertex \
                 cannot carry a full turn (bulge diverges), and each arc is named by a u32 \
                 piece index",
                max = u32::MAX
            ),
            Self::PolygonTooFewVertices { given } => write!(
                f,
                "a polygon needs at least 3 vertices (got {given}): a closed chain of \
                 straight legs bounds nothing with fewer corners — author the missing \
                 vertices"
            ),
            Self::ZeroDirection { dx, dy } => write!(
                f,
                "a director spelled as components must name a direction (got \
                 ({dx}, {dy}), whose norm is within tolerance of zero): only the ratio \
                 of the components is read, so scaling them up costs nothing",
                dx = dx.told_in(notation),
                dy = dy.told_in(notation)
            ),
            Self::NonFiniteDirection { dx, dy } => write!(
                f,
                "a direction derived from ({dx}, {dy}) has no finite length (a component \
                 overflows the norm or is not a number). Recourse: only the ratio of the \
                 components is read, so divide them through by a common factor; if they \
                 come from authored geometry, {RANGE_RECOURSE}",
                RANGE_RECOURSE = geom_core::RANGE_RECOURSE,
                dx = dx.told_in(notation),
                dy = dy.told_in(notation)
            ),
            Self::UnderflowedDirection { dx, dy } => write!(
                f,
                "a direction derived from ({dx}, {dy}) has a length that underflowed out of \
                 the format, though the direction is good. Recourse: only the ratio of the \
                 components is read, so multiply them through by a common factor; if they \
                 come from authored geometry, {RANGE_RECOURSE}",
                RANGE_RECOURSE = geom_core::RANGE_RECOURSE,
                dx = dx.told_in(notation),
                dy = dy.told_in(notation)
            ),
            Self::ArcViaCollinear { offset } => write!(
                f,
                "the through-point lies on the chord line (offset {offset}, within \
                 tolerance of zero): three collinear points name no arc — move the \
                 through-point off the chord, or author the straight segment as a line",
                offset = offset.told_in(notation)
            ),
            Self::DegenerateArcChord { chord } => write!(
                f,
                "an arc leg spans no arc short of a full turn (chord {chord}): its ends \
                 coincide within tolerance, or a tangent arc's far end lies on its tangent \
                 line where only a full turn reaches it. Recourse: move the ends apart, or that \
                 end off the tangent line; a closed carrier is a circle",
                chord = chord.told_in(notation)
            ),
            Self::ArcCenterNotEquidistant {
                tip_radius,
                end_radius,
            } => {
                let radii = tip_radius.beside(end_radius);
                write!(
                    f,
                    "the authored centre is not equidistant from the arc's endpoints \
                     (|tip - centre| = {tip}, |end - centre| = {end}): the \
                     three authored points contradict each other. Nothing is re-projected — \
                     an authored point is never moved to make a construction work; fix \
                     whichever of the three is wrong",
                    tip = radii.first().told_in(notation),
                    end = radii.second().told_in(notation),
                )
            }
            Self::DegenerateArcCenter { radius } => write!(
                f,
                "the authored centre is within tolerance of an endpoint (radius {radius}): \
                 the carrier has no radius, so the winding selects nothing. Recourse: move the \
                 centre or that endpoint, so that the two are apart",
                radius = radius.told_in(notation)
            ),
            Self::NonpositiveStretchFactor { factor } => write!(
                f,
                "a circle stretched by {factor} is no ellipse: the factor is not positive. \
                 Recourse: {STRETCH_SIGN_LEVER}",
                factor = factor.told_in(notation)
            ),
            Self::DegenerateStretch {
                factor,
                side,
                semi_axis,
            } => write!(
                f,
                "stretched by {factor}, the ellipse through the tip has a semi-axis of \
                 {semi_axis} {side} its stretch direction, within tolerance of none. Recourse: \
                 {STRETCH_FACTOR_LEVER}",
                factor = factor.told_in(notation),
                semi_axis = semi_axis.told_in(notation)
            ),
            Self::StretchEndOffEllipse {
                tip_radius,
                end_radius,
                off,
            } => {
                let radii = tip_radius.beside(end_radius);
                write!(
                    f,
                    "the ellipse leg's end is not on the ellipse through its tip: it stands \
                     at least {off} off it (with the stretch undone, |tip - centre| = {tip} \
                     and |end - centre| = {end}). The authored centre, direction, factor and \
                     points contradict each other, and an authored point is never moved. \
                     Recourse: fix whichever of them is wrong",
                    off = off.told_in(notation),
                    tip = radii.first().told_in(notation),
                    end = radii.second().told_in(notation),
                )
            }
            Self::DegenerateEllipseChord { chord } => write!(
                f,
                "an ellipse leg spans no arc short of the whole ellipse (chord {chord}): its two \
                 ends coincide within tolerance. Recourse: end the leg at another point of the \
                 ellipse, or draw the whole one as an ellipse (`ellipse`)",
                chord = chord.told_in(notation)
            ),
            Self::ArcMissesAuthoredPoint {
                piece,
                verb,
                read,
                point,
                miss,
                scale,
                turn,
                authored,
            } => {
                read_back_sentence(
                    f,
                    notation,
                    piece,
                    verb,
                    *read,
                    point,
                    &miss.told_in(notation),
                    turn,
                    *authored,
                )?;
                write!(
                    f,
                    ", read at {scale} ('{predicate}'). {KERNEL_DEFECT_ENDING}",
                    predicate = read.gate().erased(),
                    scale = scale.told_in(notation)
                )
            }
            Self::ArcMissBelowSceneResolution {
                piece,
                verb,
                read,
                point,
                miss,
                scale,
                turn,
                authored,
            } => {
                read_back_sentence(
                    f,
                    notation,
                    piece,
                    verb,
                    *read,
                    point,
                    &miss.told_in(notation),
                    turn,
                    *authored,
                )?;
                write!(
                    f,
                    "; {scale} is too far out for this tolerance to call it a defect \
                     ('{predicate}'). Recourse: {recourse}",
                    recourse = match verb {
                        program::Verb::EllipseTo => ELLIPSE_SCENE_RESOLUTION_RECOURSE,
                        _ => ARC_SCENE_RESOLUTION_RECOURSE,
                    },
                    predicate = read.gate().erased(),
                    scale = scale.told_in(notation)
                )
            }
            // The subject and the ending are the gate's, read at the
            // site: at the stored-form re-read the loop is one this door
            // is about to store, so the levers are the stored form's own
            // and the gate keeps only its kind.
            Self::Escalated { site, gate, source } => match site {
                EscalatedAt::Door => write!(
                    f,
                    "{}",
                    source.undecided(gate.subject(), gate.kind().end(source))
                ),
                EscalatedAt::StoredForm => write!(
                    f,
                    "{}",
                    source.undecided(
                        "the fillet arc about to be stored",
                        gate.kind()
                            .with_lever(FILLET_STORED_FORM_INBAND_RECOURSE)
                            .end(source),
                    )
                ),
                EscalatedAt::Seam => write!(
                    f,
                    "{}",
                    source.undecided(
                        "whether the path turns at the seam",
                        gate.kind().with_lever(SEAM_TURN_RECOURSE).end(source),
                    )
                ),
                EscalatedAt::ClosingTarget => write!(
                    f,
                    "{}",
                    source.undecided(
                        "whether the start lies on the closing leg's line",
                        gate.kind()
                            .with_lever(StraightTarget::Start.onto_the_line())
                            .end(source),
                    )
                ),
            },
            Self::ClosesWithNothingDrawn => f.write_str(
                "this step returns to the path's start, and nothing is drawn yet for it to \
                 return from. Recourse: draw a side before the step that closes",
            ),
            Self::Band(e) => write!(f, "the path's tolerance could not form a band: {e}"),
            Self::Structure(r) => write!(f, "{r}"),
            Self::UnderdeterminedLeg { site } => write!(
                f,
                "the sketch leg at {site} is underdetermined, which the authoring surface \
                 should rule out (a kernel bug)"
            ),
            Self::OverdeterminedJunction { site } => write!(
                f,
                "the sketch junction at {site} is overdetermined, which the authoring \
                 surface should rule out (a kernel bug)"
            ),
            Self::ScheduleDisagrees { site, walk } => {
                write!(f, "the replay disagrees with the walk's schedule: {site}")?;
                if let Some(ShapeFault { step: refused, .. }) = walk {
                    write!(f, " (the walk refuses step {refused})")?;
                }
                f.write_str(", which the authoring surface should rule out (a kernel bug)")
            }
            Self::Deferred {
                step,
                raised_at,
                deferral,
                refusal,
            } => match deferral {
                Deferral::FilletResolution => write!(
                    f,
                    "step {step}'s fillet, not resolved at step {raised_at}: {}",
                    refusal.told_in(notation)
                ),
                Deferral::FilletResolvedAtClose => write!(
                    f,
                    "step {step}'s fillet, not resolved at the close: {}",
                    refusal.told_in(notation)
                ),
                Deferral::FilletStoredForm => write!(
                    f,
                    "step {step}'s fillet, not stored at the close: {}",
                    refusal.told_in(notation)
                ),
                // The read-back's own sentence opens on the piece it
                // read, `step N's arc`.
                Deferral::ArcReadBack => write!(f, "{}", refusal.told_in(notation)),
            },
        }
    }
}

impl<T: Real> std::error::Error for PathError<T> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Deferred { refusal, .. } => Some(refusal.as_ref()),
            _ => None,
        }
    }
}

// ------------------------------------------------------------------
// Internal state. Fields are private throughout: binders are the only
// constructors, so off-lattice states are representable at runtime but
// unreachable through the surface (PATHS-DESIGN §5).
// ------------------------------------------------------------------

/// An emitted arc segment's carrier (center + radius).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArcData<T: Real> {
    center: Point2<T>,
    radius: T,
}

/// What the arrival side does once its fillet resolves — the one bit
/// that decides whether the fillet arc's OUTGOING joint is a declared
/// tangency or a free junction.
///
/// The arc is tangent to the arrival carrier at `t2` by construction.
/// Whether that makes the joint AT `t2` a tangency depends on what the
/// chain emits next, which only the calling verb knows:
///
/// - [`Continues`](ArrivalKind::Continues) — an `.at`/`.angle`/`line_to`
///   arrival: the tip stays Directed on the arrival side, so EVERY
///   continuation departs along the arrival ray and is tangent to the
///   arc by construction. The algebra declares what a hand author would
///   have to declare manually.
/// - [`EndsAtAnchor`](ArrivalKind::EndsAtAnchor) — the far-end anchor:
///   the side STOPS, so the tip is a directed point whose next
///   direction is free. With a Positive fit the straight run to the
///   anchor still rides the carrier and the joint at `t2` is a genuine
///   tangency; with an exact (Zero) fit there is no run at all, the
///   arc's end IS the side's end, and declaring it would claim a
///   tangency against an arbitrary next side — §4 item 2's
///   declaration-without-construction. Gated exactly as the hand door
///   gates its own outgoing declaration (`sugar.rs`, `fit_out`).
/// - [`Seam`](ArrivalKind::Seam) — the `.to(Start)` close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArrivalKind {
    Continues,
    EndsAtAnchor,
    Seam,
}

/// A tangent arc leg's derived geometry (the fields
/// `tangent_arc_geom` resolves in one pass, named rather than
/// returned as a wide tuple).
#[derive(Clone, Copy, Debug)]
struct TangentArcGeom<T: Real> {
    /// The leg, as [`tangent_arc`] built it, or the Zero that made it a
    /// line: the target's offset from the departure line.
    leg: Result<BuiltArc<T>, geom_core::MarginDiag>,
    /// The leg's end tangent: the departure reflected across an arc's
    /// chord, or the departure itself where the leg is a line.
    end_ang: UnitVec2<T>,
    /// The leg's carrier circle (none for a line).
    carrier: Option<ArcData<T>>,
    /// The chord length, meters (the junction check's lever cap).
    chord: T,
}

use directed::{Bound, Incoming, Run};

/// **The directed point's intrinsic data, behind its one API** (PATHS-DESIGN
/// §2c): its tangent, and the line a straight leg from it rides
/// ([`Run`]), on which `lands_on_ray` reads a point target. The point's
/// position is its tip's ([`PosData::at`]).
///
/// The representations are a family no verb can see. One is the bare
/// (position, tangent); the other is the line of the straight run the
/// point ends ([`Run`]), handed on by every straight continuation, so
/// `lands_on_ray` on a run of continuations reads the line bound where
/// the run's direction was bound, never re-anchored at an accepted
/// vertex. The run is a private field and [`Run`] has no accessor: no
/// verb can branch on, refuse on, or depend on which representation a
/// point holds, and the module's privacy is what says so.
mod directed {
    use super::{
        DirectionBoundBy, PathError, Point2, Real, StraightTarget, Tol, UnitVec2, length,
        linear_band,
    };
    use crate::gate::Gate;
    use geom_core::k_stats::decide;
    use geom_core::{Decide, Margin, Sign};

    /// The line a straight run rides: its first vertex and the
    /// direction bound there. Opaque: what reads it reads its two
    /// displacements ([`Run::across`], [`Run::along`]), never its
    /// fields, so no reader can tell which vertex anchors it.
    #[derive(Clone, Copy, Debug)]
    pub(super) struct Run<T: Real> {
        anchor: Point2<T>,
        dir: UnitVec2<T>,
    }

    impl<T: Real> Run<T> {
        /// `p`'s lateral displacement from this line, in metres: the
        /// one spelling of the anchored-ray reading that
        /// [`Run::lands_on_ray`] decides.
        pub(super) fn across(&self, p: Point2<T>) -> T {
            geom_core::Line2 {
                origin: self.anchor,
                dir: self.dir.get(),
            }
            .side(p)
        }

        /// How far along this line's direction `p` stands from `from`,
        /// in metres.
        pub(super) fn along(&self, from: Point2<T>, p: Point2<T>) -> T {
            self.dir.get().dot(p - from)
        }

        /// The line bound at `anchor` along `dir`: a straight leg whose
        /// direction was bound where it starts begins a run there.
        pub(super) fn bound(anchor: Point2<T>, dir: UnitVec2<T>) -> Self {
            Self { anchor, dir }
        }

        /// The same line run the other way: the reverse-tangent
        /// continuation's (`.cusp()`), which negates the direction and
        /// keeps the line.
        pub(super) fn reversed(self) -> Self {
            Self {
                anchor: self.anchor,
                dir: -self.dir,
            }
        }
    }

    impl<T: Decide> Run<T> {
        /// **A straight leg's one check of its target against the line
        /// it is bound to**: is the authored `target` on this line,
        /// ahead of `at`, the leg's departure? Returns how far along it
        /// the target sits, or refuses.
        ///
        /// On a run of continuations the line is the one bound at the
        /// run's first vertex. So every vertex of a declared straight run
        /// lies within the band of that one line, and n accepted misses
        /// are n misses of it, never a sum (PATHS-DESIGN §2, "The state").
        ///
        /// Two facts are gated, each with its own refusal:
        ///
        /// - **The lateral miss**, on the linear band. Zero is on the
        ///   line; past the band the authored data contradicts itself
        ///   ([`PathError::ContinuationTargetOffRay`]); in between it
        ///   escalates. It takes no lever: `across` is already the
        ///   distance, in metres, that the authored point would have to
        ///   move.
        /// - **The extent along the line**, the same fact `line(len)`
        ///   gates on its authored length: a target behind the departure,
        ///   or on top of it, is a leg of non-positive length
        ///   ([`PathError::NonpositiveLeg`]), not a target that misses.
        ///
        /// [`super::tangent_arc_geom`] computes the same displacement
        /// under its own predicate key, because it asks another question
        /// of it (whether the arc degenerates to a line). The key is what
        /// tells a reader of the margins which question was asked, so the
        /// two are kept apart.
        pub(super) fn lands_on_ray(
            &self,
            at: Point2<T>,
            target: Point2<T>,
            which: StraightTarget,
            tol: Tol,
        ) -> Result<T, PathError<T>> {
            let across = self.across(target);
            let along = self.along(at, target);
            let band = linear_band(tol)?;
            match decide(Gate::PathContinuationTargetOffset, Margin::of(across), band) {
                Ok(Sign::Zero) => {}
                Ok(_) => {
                    return Err(PathError::ContinuationTargetOffRay {
                        across: length(across),
                        along: length(along),
                        target: which,
                    });
                }
                Err(source) => return Err(PathError::off_the_line(which, source)),
            }
            match decide(Gate::PathLegLength, Margin::of(along), band) {
                Ok(Sign::Positive) => Ok(along),
                Ok(_) => Err(PathError::NonpositiveLeg {
                    length: length(along),
                    target: Some(which),
                }),
                Err(source) => Err(PathError::escalated(source)),
            }
        }
    }

    /// **A bound direction**, the tip's angle slot: the direction, and
    /// the run it rides where it was inherited bitwise (`.tangent()`,
    /// `.cusp()`), so a straight leg off it continues that run
    /// (PATHS-DESIGN §2c). The run is private: it is held only beside
    /// its direction, read by [`Bound::run_at`] alone, and `None`
    /// wherever the direction was bound afresh.
    #[derive(Clone, Copy, Debug)]
    pub(super) struct Bound<T: Real> {
        pub(super) dir: UnitVec2<T>,
        pub(super) by: DirectionBoundBy,
        run: Option<Run<T>>,
    }

    impl<T: Real> Bound<T> {
        /// A direction bound where it is authored.
        pub(super) fn fresh(dir: UnitVec2<T>) -> Self {
            Self {
                dir,
                by: DirectionBoundBy::Author,
                run: None,
            }
        }

        /// The bearing `.tangent()` inherits bitwise, riding `run`.
        pub(super) fn onward(dir: UnitVec2<T>, run: Run<T>) -> Self {
            Self {
                dir,
                by: DirectionBoundBy::Tangent,
                run: Some(run),
            }
        }

        /// The reverse of it, which `.cusp()` binds, the run reversed
        /// with it.
        pub(super) fn back(dir: UnitVec2<T>, run: Run<T>) -> Self {
            Self {
                dir: -dir,
                by: DirectionBoundBy::Cusp,
                run: Some(run.reversed()),
            }
        }

        /// The run a straight leg from `at` along this direction rides:
        /// the inherited one, or one begun at `at`, where the direction
        /// was bound.
        pub(super) fn run_at(&self, at: Point2<T>) -> Run<T> {
            self.run.unwrap_or(Run::bound(at, self.dir))
        }
    }

    /// A directed point's intrinsic incoming data: the arriving leg's
    /// end tangent, the leg's lever arm (extent capped by its carrier
    /// radius — the junction check's meters lever), and the run its
    /// straight continuations ride (private: handed on by
    /// [`Incoming::run_from`]).
    #[derive(Clone, Copy, Debug)]
    pub(super) struct Incoming<T: Real> {
        pub(super) ang: UnitVec2<T>,
        pub(super) arm: T,
        run: Option<Run<T>>,
    }

    impl<T: Real> Incoming<T> {
        /// A point whose direction was bound where it ends: the bare
        /// representation, its run starting at its own position.
        pub(super) fn fresh(ang: UnitVec2<T>, arm: T) -> Self {
            Self {
                ang,
                arm,
                run: None,
            }
        }

        /// The end of a straight continuation along `run`: the
        /// representation it was itself checked against.
        pub(super) fn continuing(run: Run<T>, ang: UnitVec2<T>, arm: T) -> Self {
            Self {
                ang,
                arm,
                run: Some(run),
            }
        }

        /// The run a straight continuation from this point at `at`
        /// rides: the run it ends, or one starting here along its
        /// tangent.
        pub(super) fn run_from(&self, at: Point2<T>) -> Run<T> {
            self.run.unwrap_or(Run {
                anchor: at,
                dir: self.ang,
            })
        }
    }
}

/// A junction bound but not yet read: the arriving leg's data, the
/// departure, and the tolerance it is read at. [`Core::set_leaving`]
/// reads it once the departing leg is stored, so the junction is read
/// at both legs' arms ([`junction_check`]).
#[derive(Clone, Copy, Debug)]
struct PendingJunction<T: Real> {
    inc: Incoming<T>,
    dep: UnitVec2<T>,
    tol: Tol,
}

/// The one-struct tip of PATHS-DESIGN §5: `pos: Option<PosData>`,
/// `ang: Option<…>`; the position data's optional incoming tangent is
/// what the junction check reads at runtime (one generic function).
/// G1 constructor 5 widens the angle slot's PAYLOAD to a [`UnitVec2`]
/// (angle-or-direction — one slot, two spellings); the §5 shape is
/// unchanged: still one struct, still exactly two optional bits.
#[derive(Clone, Debug)]
struct Tip<T: Real> {
    pos: Option<PosData<T>>,
    ang: Option<Bound<T>>,
}

/// The bound position bit: the point plus (directed flavor only) the
/// incoming intrinsic data.
#[derive(Clone, Debug)]
struct PosData<T: Real> {
    at: Point2<T>,
    incoming: Option<Incoming<T>>,
}

/// **A fillet fitted between its two sides**, by either fit
/// ([`Core::fit_lines`], [`Core::fit_arcs`]): all that its pieces are
/// drawn from.
#[derive(Clone, Copy, Debug)]
struct Fitted<T: Real> {
    /// The tangent point on the incoming side.
    t1: Point2<T>,
    /// The tangent point on the arrival side.
    t2: Point2<T>,
    /// The incoming side's `Gate::FilletLegFit` classification.
    fit_in: Sign,
    /// The arrival side's.
    fit_out: Sign,
    /// The fillet arc, from `t1` to `t2`.
    built: BuiltArc<T>,
    /// The fillet arc's own carrier.
    arc: ArcData<T>,
    /// Whether the construction puts both tangent points on their sides'
    /// rays: two lines' are the corner moved along each director, and an
    /// arc-carrier fit's are projections off the fillet's centre, on a
    /// straight side only to a decision.
    on_its_rays: bool,
}

/// One fillet arc in the chain, for the close's re-read of its stored
/// form ([`Core::fillets_carry_their_tangency`]).
#[derive(Clone, Copy, Debug)]
struct FilletArcRecord<T: Real> {
    /// The vertex the arc leaves.
    leaving: usize,
    /// The radius that was asked for.
    radius: T,
    /// The step that bound the fillet.
    bound_at: usize,
}

/// What kind of segment leaves the entry vertex — pinned at first
/// emission from the emitting verb's kind, so the seam knows side 1's
/// kind structurally (an arc verb whose lowering stores a line, a zero
/// bulge, is an arc side all the same).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FirstSeg {
    NotYet,
    Line,
    Arc,
}

/// **What a lowering does with the next thing its step's schedule
/// settles**, as the emitting site expects it: checked against the
/// schedule ([`Core::take_due`]), never a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Due {
    /// Fills a piece in this role, drawn or not.
    Fill(PieceRole),
    /// Retrims the first piece's start.
    Retrim,
}

/// [`PathError::ScheduleDisagrees`] at `site`, the walk agreeing.
fn disagrees<T: Real>(site: &'static str) -> PathError<T> {
    PathError::ScheduleDisagrees { site, walk: None }
}

/// A constructed loop's chain ([`crate::Link`]).
type ConstructedChain<T> = Vec<crate::Link<T, crate::ConstructedSegment<T>>>;

/// **A chain vertex, how the chain reached it, and the segment leaving
/// it**, as its construction left it ([`Leaving`]).
#[derive(Clone, Copy, Debug)]
struct Vertex<T: Real> {
    at: Point2<T>,
    reached: Reached,
    leaving: Leaving<T>,
}

/// **How the chain reached a vertex**: by the pen, an authored point or
/// a leg's end, where the next stated leg is measured from; or by a
/// fillet's trim, a tangent point a resolution left the head on, which
/// no verb measured from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reached {
    Pen,
    Trim,
}

impl Reached {
    /// How the vertex a piece in `role` ends on is reached: a fillet's
    /// run in and its arc end on tangent points; every other piece on
    /// the pen. (A run in's end is never read: its arc leaves it. It is
    /// a trim all the same.)
    fn by(role: PieceRole) -> Self {
        match role {
            PieceRole::RunIn | PieceRole::Arc => Self::Trim,
            PieceRole::Leg | PieceRole::RunOut | PieceRole::Piece(_) => Self::Pen,
        }
    }
}

/// **The segment leaving a chain vertex, as stored**: none yet (the
/// chain's last vertex until its segment is set), a line with the
/// stride its head holds ([`held::HeadStride`]), the arc its
/// construction built ([`Curve`]).
#[derive(Clone, Copy, Debug)]
enum Leaving<T: Real> {
    Unset,
    Line(held::HeadStride<T>),
    Curve(Curve<T>),
}

/// **A curved segment the door built**, whichever stage of the chain
/// holds it: the one list of the curves a leg can store. A circle's arc
/// holds its own radials.
#[derive(Clone, Copy, Debug)]
enum Curve<T: Real> {
    Arc(BuiltArc<T>),
    Ellipse(BuiltEllipse<T>),
}

impl<T: Real> Curve<T> {
    /// The lever arm of its joint at its start `from`, on the way to
    /// `to`.
    fn start_arm(self, from: Point2<T>, to: Point2<T>) -> T {
        let chord = (to - from).norm_squared().sqrt();
        match self {
            Self::Arc(built) => leg_arm(carrier_of(Some(built)), chord),
            Self::Ellipse(built) => seg::ellipse_lever(built.ellipse, from, chord),
        }
    }

    /// Registers what its construction proved of its ends: an arc's
    /// radials ([`BuiltArc::register`]). An ellipse arc's proved none.
    fn register(self, from: Point2<T>, to: Point2<T>, tol: Tol) {
        match self {
            Self::Arc(built) => built.register(from, to, tol),
            Self::Ellipse(_) => {}
        }
    }

    /// The segment a constructed loop stores for it.
    fn constructed(self) -> crate::ConstructedSegment<T> {
        match self {
            Self::Arc(built) => built.constructed(),
            Self::Ellipse(built) => built.constructed(),
        }
    }
}

impl<T: Real> Leaving<T> {
    /// The circle's arc, where the segment is one.
    fn arc(self) -> Option<BuiltArc<T>> {
        match self {
            Self::Unset | Self::Line(_) | Self::Curve(Curve::Ellipse(_)) => None,
            Self::Curve(Curve::Arc(built)) => Some(built),
        }
    }

    /// The stride, where the segment is a line.
    #[cfg(test)]
    fn stride(self) -> Option<Stride<T>> {
        match self {
            Self::Unset | Self::Curve(_) => None,
            Self::Line(held) => Some(held.get()),
        }
    }
}

/// **What a verb hands for a line**: the stride it measured from the
/// pen (a side it stated by direction and length, or a hop's mint from
/// the pen to its target), none (the line's chord is minted from the
/// head), a unit the line lies along from the head by construction
/// (a fillet's run in along its incoming ray, a seam-retrimmed first
/// side along its own director), or a stride the head already holds
/// ([`held::HeadStride`]), for a verb that reads its arm before the
/// segment is stored.
#[derive(Clone, Copy, Debug)]
enum LineFrom<T: Real> {
    Pen(Stride<T>),
    Chord,
    Along(UnitVec2<T>),
    Held(held::HeadStride<T>),
}

/// **A segment as a verb hands it**: a line, or an arc verb's leg (the
/// curve it built, or the line its mode's lowering stores).
#[derive(Clone, Copy, Debug)]
enum Drawn<T: Real> {
    Line(LineFrom<T>),
    Curve(Curve<T>),
}

/// **A segment as its verb emits it**: a line verb's line, or an arc
/// verb's leg ([`Drawn`]). The emitting verb's kind is read off it, so a
/// line verb cannot emit an arc.
#[derive(Clone, Copy, Debug)]
enum Emitted<T: Real> {
    Line(LineFrom<T>),
    ArcLeg(Drawn<T>),
}

impl<T: Real> Emitted<T> {
    /// The emitting verb's kind: an arc verb's leg is an arc side
    /// whatever its lowering stores ([`FirstSeg`]).
    fn kind(self) -> FirstSeg {
        match self {
            Self::Line(_) => FirstSeg::Line,
            Self::ArcLeg(_) => FirstSeg::Arc,
        }
    }

    /// The segment handed.
    fn leg(self) -> Drawn<T> {
        match self {
            Self::Line(line) => Drawn::Line(line),
            Self::ArcLeg(leg) => leg,
        }
    }
}

/// **The one way a line's stride reaches the chain.**
mod held {
    use super::{LineFrom, PathError, Reached, Vertex, seg};
    use crate::Stride;
    use geom_core::{Decide, Point2, Real, UnitVec2};

    /// **The stride of the line leaving a head, as the chain stores it**:
    /// made only by [`HeadStride::of`]. It keeps a stride a verb
    /// measured from the pen only where the head was reached by the pen.
    /// Where the construction puts both of the line's ends on a held
    /// unit's ray ([`LineFrom::Along`]: a fillet's run in along its ray,
    /// a first side a line×line seam fillet retrimmed), it records that
    /// unit beside the line's chord read along it. Every other line's
    /// stride is minted from its own chord. So a stored line's stride is
    /// its own segment's, whatever order the verbs that resolved a
    /// fillet ran in.
    #[derive(Clone, Copy, Debug)]
    pub(super) struct HeadStride<T: Real>(Stride<T>);

    impl<T: Real> HeadStride<T> {
        /// The stride.
        pub(super) fn get(self) -> Stride<T> {
            self.0
        }

        /// A stride held beside whatever segment a test puts it: the
        /// shape [`HeadStride::of`] makes unwritable, for the row that
        /// holds the door's read-back of it.
        #[cfg(test)]
        pub(super) fn forged(stride: Stride<T>) -> Self {
            Self(stride)
        }
    }

    impl<T: Decide> HeadStride<T> {
        /// This stride, of a line that is one only where `zero` holds
        /// ([`Decide::resting_on`]).
        pub(super) fn resting_on(self, zero: geom_core::MarginDiag) -> Self {
            Self(self.0.resting_on(zero))
        }

        /// The stride of the line from `head` to `to`, from what its verb
        /// handed (`line`).
        ///
        /// # Errors
        ///
        /// [`PathError::Escalated`] where a minted chord lies along an
        /// axis and which way is undecided over the box.
        pub(super) fn of(
            head: &Vertex<T>,
            line: LineFrom<T>,
            to: Point2<T>,
        ) -> Result<Self, PathError<T>> {
            // A unit the line lies along from the head: its length is the
            // line's chord read along it, so the pair is minted here,
            // beside its segment.
            let along = |unit: UnitVec2<T>| Self(Stride::new(unit, unit.get().dot(to - head.at)));
            Ok(match (line, head.reached) {
                (LineFrom::Held(held), _) => held,
                (LineFrom::Pen(stride), Reached::Pen) => Self(stride),
                // The construction hands the unit with the line: both its
                // ends are on that unit's ray whatever reached the head,
                // so `Reached` is not asked.
                (LineFrom::Along(unit), _) => along(unit),
                (LineFrom::Pen(_), Reached::Trim) | (LineFrom::Chord, _) => Self(
                    seg::mint_stride(to - head.at)
                        .map_err(|unsigned| PathError::escalated(unsigned.source))?,
                ),
            })
        }
    }
}

impl<T: Real> Vertex<T> {
    /// A vertex at `at`, reached as `reached`, with no segment set yet.
    fn at(at: Point2<T>, reached: Reached) -> Self {
        Self {
            at,
            reached,
            leaving: Leaving::Unset,
        }
    }
}

/// The accumulated lowering state: the vertex chain emitted so far
/// (mirroring the raw chain builder's emission verb-for-verb), the
/// constructed joints, the entry pose (the [`Start`] value), and the
/// pending fillet, if a side is open.
#[doc(hidden)]
#[derive(Clone, Debug)]
pub struct Core<T: Real> {
    /// Each vertex with the segment leaving it as its construction left
    /// it ([`Vertex`]).
    verts: Vec<Vertex<T>>,
    /// The joints the chain's constructors made tangent
    /// ([`ConstructedLoop::constructed_joints`]).
    tangent: Vec<usize>,
    /// The declared cusps, as vertex indices: each is one of `tangent`'s
    /// joints, whose leaving segment reverses the leg arriving at it.
    cusps: Vec<usize>,
    start_pos: Option<Point2<T>>,
    start_ang: Option<UnitVec2<T>>,
    first_seg: FirstSeg,
    /// The opened fillet side and the step that bound it, in program
    /// order: the owner a refusal of its resolution is filed against
    /// ([`PathError::deferred`]) and its decisions are recorded at. ONE
    /// field because they are one fact with one lifetime: the kernel's
    /// [`verbs::Pending`] cannot name a step, which keeps the verbs pure
    /// (§2c round 12), and a side without its step is unrepresentable
    /// rather than one [`Core::take_pending`] has to refuse.
    pending: Option<(verbs::Pending<T>, usize)>,
    /// Every fillet arc emitted into the chain, as the index of the
    /// vertex it LEAVES with the radius that was asked for and the step
    /// that bound it — what [`Core::fillets_carry_their_tangency`]
    /// re-reads at the close, the radius its sentence names, and the
    /// step its refusal is filed against.
    ///
    /// Not `radii` below in another spelling, and deliberately not
    /// folded into it: this one is a CLOSE-TIME CHECK keyed by vertex
    /// and carrying the scalar radius the sentence prints, that one is
    /// the authored ADDRESS of every radius-drawn arc — fillet and
    /// carrier alike — and carries no scalar at all.
    fillet_arcs: Vec<FilletArcRecord<T>>,
    /// **Profiles-as-programs (v2)**: the authoring verbs, recorded as
    /// they lower. Each binder pushes exactly its own step, so one
    /// chain yields both the lowered loop and its program.
    program: Vec<Step<T>>,
    /// **The walk's schedule** of the steps recorded so far, advanced
    /// as each is recorded ([`Core::record`]): the pieces each step
    /// fills are the only pieces this lowering emits, and their names
    /// are the schedule's. `Err` once the walk refused a step, which
    /// that step's own lowering refuses too, before it emits.
    walk: Result<Box<shape::Walker>, shape::ShapeFault>,
    /// What the schedule settles at the step being lowered that this
    /// lowering acts on and has not yet: its fills and its retrim, in
    /// the schedule's order, each with whether it trails a bound
    /// arrival ([`schedule::Scheduled::trails`]).
    due: std::collections::VecDeque<(schedule::Settles, bool)>,
    /// Per piece the schedule has filled so far, in its order, whether
    /// it was drawn as a segment ([`Core::set_leaving`]) or not drawn at
    /// these values ([`Core::not_drawn`]).
    drawn: Vec<bool>,
    /// Per piece `drawn` holds as not drawn, in its order, where its
    /// construction starts it and the carrier it lies on.
    undrawn: Vec<program::PieceEmission<T>>,
    /// How many of `drawn` are drawn: the segments set so far.
    segments: usize,
    /// Where a step was recorded over one that left something it was
    /// due ([`Core::record`]): a disagreement every later door reports.
    skipped: Option<&'static str>,
    /// **The run out of a fillet whose straight arrival continues past its
    /// resolution, with nothing drawn since**: its fit, from the fillet
    /// arc's end (the chain's head) to the point that resolved it. Set by
    /// every [`ArrivalKind::Continues`] resolution — a binder pair
    /// (`.at(p).angle(θ)`, `.at(p).toward(..)`), `line_to(p)`,
    /// `line_to(Start)` — and cleared by every emission
    /// ([`Core::set_leaving`]), so after the `line_to` family, which draws
    /// its own leg at once, it never outlives the step. A `Positive` fit
    /// means the head trails the point, so the next segment leaves from the
    /// head and draws that run: a straight leg runs on through the point,
    /// and a next fillet's run in is drawn even where its own fit is
    /// `Zero`. An arc leg cannot leave from here
    /// ([`order::arc_leg_leaves_no_bound_arrival`]).
    bound_run_out: Option<Sign>,
    /// A junction whose departure is bound and whose departing leg is
    /// not stored yet: its turn is read when that leg is, at the
    /// shorter of the two legs' arms ([`junction_check`]).
    junction: Option<PendingJunction<T>>,
    /// **The directions the chain holds each joint to**, as (vertex,
    /// arriving, departing): a corner's are the two its junction check
    /// read, when its departing leg was stored; a constructed joint's are
    /// the one direction both its legs run along, reversed on the way out
    /// at a cusp. What an open chain's legs run from and to
    /// ([`Leg::departs`], [`Leg::arrives`]) and a corner turns by.
    junctions: Vec<(usize, UnitVec2<T>, UnitVec2<T>)>,
    /// How this lowering treats the discrete decisions inside it:
    /// selecting freely and recording what it selected, or consuming a
    /// prior elaboration's selections and re-verifying each at this
    /// scalar. A chain carries one guide from its entry verb to its
    /// close, so every fillet resolution along it reaches the same one.
    guide: crate::structure::Guide<T>,
}

impl<T: Real> Core<T> {
    fn empty() -> Self {
        Self {
            verts: Vec::new(),
            tangent: Vec::new(),
            cusps: Vec::new(),
            start_pos: None,
            start_ang: None,
            first_seg: FirstSeg::NotYet,
            pending: None,
            fillet_arcs: Vec::new(),
            program: Vec::new(),
            walk: Ok(Box::new(shape::Walker::new())),
            due: std::collections::VecDeque::new(),
            drawn: Vec::new(),
            undrawn: Vec::new(),
            segments: 0,
            skipped: None,
            bound_run_out: None,
            junction: None,
            junctions: Vec::new(),
            guide: crate::structure::Guide::recording(),
        }
    }

    /// Installs the guide this lowering runs under, replacing the
    /// fresh recording one [`Core::empty`] mints. An entry verb that
    /// opens a fillet opens it before its guide is installed, so a
    /// guide that draws is handed that incoming side here.
    pub(crate) fn adopt(&mut self, guide: crate::structure::Guide<T>) {
        self.guide = guide;
        if let (Some(drawing), Some((pending, bound_at))) = (self.guide.drawn(), &self.pending) {
            drawing.opened(
                *bound_at,
                pending.radius(),
                pending.side().incoming().side(),
            );
        }
    }

    /// The structure this lowering selected — taken at the close,
    /// where the chain's core is consumed.
    pub(crate) fn take_structure(&mut self) -> crate::structure::Guide<T> {
        core::mem::replace(&mut self.guide, crate::structure::Guide::recording())
    }

    /// **Opens a fillet**: every fillet verb's incoming side goes
    /// through here, and a pass that draws its construction records it
    /// now, before any later step can refuse.
    fn open_pending(&mut self, pending: verbs::Pending<T>, bound_at: usize) {
        self.incoming_side(bound_at, pending.radius(), &pending.side());
        self.pending = Some((pending, bound_at));
    }

    /// **The incoming side of the fillet of `radius` that `step` wrote is
    /// fixed**, recorded by a pass that draws before anything can refuse.
    fn incoming_side(&self, step: usize, radius: T, side: &verbs::BoundSide<T>) {
        if let Some(drawing) = self.guide.drawn() {
            drawing.opened(step, radius, side.incoming().side());
        }
    }

    /// **The arrival side of the fillet that `step` wrote is fixed**:
    /// every resolution calls this before any gate of its own runs, so a
    /// pass that draws has the arrival even where that resolution then
    /// refuses.
    fn arrival_side(&self, step: usize, arrival: arc_fillet::FilletSide<T>) {
        if let Some(drawing) = self.guide.drawn() {
            drawing.arrival(step, arrival);
        }
    }

    /// The open fillet's fit answered `fit`, for a pass that draws.
    fn fit_answered(&self, step: usize, fit: impl FnOnce() -> program::FilletFit<T>) {
        if let Some(drawing) = self.guide.drawn() {
            drawing.fit(step, fit());
        }
    }

    /// **Fits a fillet of `radius` between two sides of which one at
    /// least is an arc**, for the fillet that `step` wrote: every
    /// arc-carrier resolution goes through here. A pass that draws records
    /// the fillet circle the fit finds; a refused fit records its overruns
    /// itself ([`arc_fillet::resolve`]).
    fn fit_arcs(
        &mut self,
        resolver: verbs::ArcResolver<T>,
        step: usize,
        side: &verbs::BoundSide<T>,
        arrival: arc_fillet::ArrivalSide<T>,
        round: (T, Option<ArcSide>),
        tol: Tol,
    ) -> Result<Fitted<T>, PathError<T>> {
        let trims = resolver(&mut self.guide, step, side.incoming(), arrival, round, tol)?;
        self.fit_answered(step, || {
            program::FilletFit::Fillet(program::Carrier::Circle {
                centre: trims.arc.center,
                radius: trims.arc.radius,
                anchor: trims.t1,
                winding: trims.sense,
            })
        });
        Ok(Fitted {
            t1: trims.t1,
            t2: trims.t2,
            fit_in: trims.fit_in,
            fit_out: trims.fit_out,
            built: trims.fillet(),
            arc: trims.arc,
            on_its_rays: false,
        })
    }

    /// Records one authoring verb (record-as-you-lower) and walks it,
    /// so the pieces its lowering fills are the ones the schedule names
    /// for it ([`Core::fill`]).
    ///
    /// **Every row records BEFORE it constructs, the entry rows
    /// included.** An entry verb has no core to record into until its
    /// kernel mints one, so the kernel takes the step and records it
    /// there ([`start_kernel`]) rather than the row recording into the
    /// path it just built.
    ///
    /// A step recorded over one that left something it was due is a
    /// disagreement ([`Core::agreement`]), which every later door
    /// reports.
    fn record(&mut self, step: Step<T>) {
        if !self.due.is_empty() {
            self.skipped
                .get_or_insert("a step left what its schedule settles there undone");
        }
        self.due.clear();
        if let Ok(walker) = &mut self.walk {
            match walker.step(step.form()) {
                Ok(()) => {
                    self.due = walker
                        .schedule()
                        .step(self.program.len())
                        .iter()
                        .filter(|item| {
                            matches!(
                                item.settles,
                                schedule::Settles::Fill(_) | schedule::Settles::Retrim(_)
                            )
                        })
                        .map(|item| (item.settles, item.trails))
                        .collect();
                }
                Err(fault) => self.walk = Err(fault),
            }
        }
        self.program.push(step);
    }

    /// **The schedule of the steps recorded so far**, where this
    /// lowering still agrees with it.
    ///
    /// # Errors
    ///
    /// [`PathError::ScheduleDisagrees`] where the walk refused a step
    /// this lowering went on to lower (with the walk's refusal), or a
    /// step left what it was due.
    fn agreement(&self) -> Result<&schedule::Schedule, PathError<T>> {
        let walker = self
            .walk
            .as_ref()
            .map_err(|&fault| PathError::ScheduleDisagrees {
                site: "the replay lowered a step its walk refuses",
                walk: Some(fault),
            })?;
        match self.skipped {
            Some(site) => Err(disagrees(site)),
            None => Ok(walker.schedule()),
        }
    }

    /// Seeds the entry vertex (the chain's provisional first vertex —
    /// a seam fillet may later retrim it to the seam arc's end).
    fn seed(&mut self, p: Point2<T>) {
        self.verts.push(Vertex::at(p, Reached::Pen));
        self.start_pos = Some(p);
    }

    /// The chain's entry vertex — where a closing segment ends.
    fn entry(&self) -> Result<Point2<T>, PathError<T>> {
        self.verts
            .first()
            .map(|v| v.at)
            .ok_or(PathError::UnderdeterminedLeg {
                site: "entry of an empty chain",
            })
    }

    /// Whether a leg was drawn.
    fn drawn(&self) -> bool {
        self.verts.len() >= 2
    }

    /// The entry's position, which a close targets.
    fn entry_target(&self) -> Result<Point2<T>, PathError<T>> {
        self.start_pos.ok_or(PathError::UnderdeterminedLeg {
            site: "close before the entry position is bound",
        })
    }

    /// The entry, as a curved leg closing there targets it: refused
    /// first where no leg was drawn, whose chord is the zero one at
    /// every value ([`order::a_closing_curve_leaves_its_entry`]).
    fn start_target(&self, closer: order::Closer) -> Result<Point2<T>, PathError<T>> {
        order::a_closing_curve_leaves_its_entry(closer, self.drawn())?;
        self.entry_target()
    }

    /// The first leg's arm: the departing leg at the seam junction.
    fn first_leg_arm(&self) -> Result<T, PathError<T>> {
        order::seam_reads_a_first_leg(self.drawn())?;
        self.leaving_arm(0)
    }

    /// The arm at its start of the leg leaving vertex `k`, which another
    /// vertex follows.
    fn leaving_arm(&self, k: usize) -> Result<T, PathError<T>> {
        let Some([a, b]) = self.verts.get(k..k + 2) else {
            return Err(disagrees("an arm read off a leg not drawn"));
        };
        match a.leaving {
            Leaving::Line(held) => Ok(held.get().length()),
            Leaving::Curve(curve) => Ok(curve.start_arm(a.at, b.at)),
            Leaving::Unset => Err(disagrees("an arm read off a leg not set")),
        }
    }
}

impl<T: Decide> Core<T> {
    /// Reads the junction at the chain's head, the departure `dep` off
    /// the arriving leg `inc`, at the arriving leg's arm, and binds it
    /// until the departing leg is stored ([`PendingJunction`]), where it
    /// is read again at the shorter of the two arms: that second reading
    /// is the junction's verdict, the one validation reads. The first
    /// refuses at the verb that authored the direction what the second
    /// would refuse anyway — a turn Zero or in band at the arriving arm
    /// is Zero or in band at any shorter one.
    fn pend_junction(
        &mut self,
        inc: &Incoming<T>,
        dep: UnitVec2<T>,
        tol: Tol,
    ) -> Result<(), PathError<T>> {
        junction_check(inc, dep, inc.arm, false, tol)?;
        self.junction = Some(PendingJunction {
            inc: *inc,
            dep,
            tol,
        });
        Ok(())
    }

    /// Sets the segment leaving the current last vertex for `to` — a
    /// line, or the arc its construction built — plus the structural
    /// first-segment kind pin, the emitting verb's kind
    /// ([`Emitted::kind`]); `role` is the piece the segment fills. `to`
    /// is where the segment ends: the vertex a push is about to append,
    /// or the entry vertex a close returns to.
    fn set_leaving(
        &mut self,
        emitted: Emitted<T>,
        to: Point2<T>,
        role: PieceRole,
    ) -> Result<(), PathError<T>> {
        let kind = emitted.kind();
        let from = self.head()?;
        let (leaving, leaving_arm) = match emitted.leg() {
            Drawn::Line(line) => {
                let held = self.head_stride(line, to)?;
                (Leaving::Line(held), held.get().length())
            }
            Drawn::Curve(curve) => (Leaving::Curve(curve), curve.start_arm(from, to)),
        };
        if let Some(pending) = self.junction.take() {
            junction_check(&pending.inc, pending.dep, leaving_arm, false, pending.tol)?;
            self.junctions
                .push((self.verts.len() - 1, pending.inc.ang, pending.dep));
        }
        if self.verts.len() == 1 && self.first_seg == FirstSeg::NotYet {
            self.first_seg = kind;
        }
        self.bound_run_out = None;
        match self.verts.last_mut() {
            Some(v) => v.leaving = leaving,
            None => {
                return Err(PathError::UnderdeterminedLeg {
                    site: "set_leaving on an empty chain",
                });
            }
        }
        self.fill(self.verts.len() - 1, role)
    }

    /// **The stride the line from the head to `to` stores**
    /// ([`held::HeadStride::of`]), for a verb that reads its arm before
    /// the segment is stored and hands it back as [`LineFrom::Held`].
    ///
    /// # Errors
    ///
    /// [`PathError::Escalated`] where a minted chord lies along an axis
    /// and which way is undecided over the box.
    fn head_stride(
        &self,
        line: LineFrom<T>,
        to: Point2<T>,
    ) -> Result<held::HeadStride<T>, PathError<T>> {
        let head = self.verts.last().ok_or(PathError::UnderdeterminedLeg {
            site: "head of an empty chain",
        })?;
        held::HeadStride::of(head, line, to)
    }

    /// **A tangent arc verb's leg, as it is stored, and its arm**: the
    /// arc it built and the lever on its chord, or, where its target lies
    /// on the departure ray and the leg is a line, the line's stride from
    /// the head to `to` and that stride's length.
    fn tangent_leg(
        &self,
        g: &TangentArcGeom<T>,
        to: Point2<T>,
    ) -> Result<(Drawn<T>, T), PathError<T>> {
        Ok(match g.leg {
            Ok(built) => (Drawn::Curve(Curve::Arc(built)), leg_arm(g.carrier, g.chord)),
            Err(on_line) => {
                let held = self.head_stride(LineFrom::Chord, to)?.resting_on(on_line);
                (Drawn::Line(LineFrom::Held(held)), held.get().length())
            }
        })
    }

    /// **An arc verb's leg as it will be stored, and its arm**: an arc
    /// as handed, with `arm`; a line lowered from the verb, its stride
    /// settled on the head now ([`Core::head_stride`]) and its arm that
    /// stride's length.
    ///
    /// # Errors
    ///
    /// [`PathError::Escalated`] where a minted chord lies along an axis
    /// and which way is undecided over the box.
    fn settled(&self, leg: Drawn<T>, arm: T, to: Point2<T>) -> Result<(Drawn<T>, T), PathError<T>> {
        Ok(match leg {
            Drawn::Line(line) => {
                let held = self.head_stride(line, to)?;
                (Drawn::Line(LineFrom::Held(held)), held.get().length())
            }
            curve @ Drawn::Curve(_) => (curve, arm),
        })
    }

    /// The stride stored for the segment leaving vertex `k`, where it
    /// is a line.
    #[cfg(test)]
    fn stored_stride(&self, k: usize) -> Option<Stride<T>> {
        self.verts.get(k)?.leaving.stride()
    }

    /// Sets the CLOSING segment, the one leaving the last vertex for
    /// the entry vertex.
    fn close_leaving(&mut self, emitted: Emitted<T>, role: PieceRole) -> Result<(), PathError<T>> {
        let to = self.entry()?;
        self.set_leaving(emitted, to, role)
    }

    /// **Fills the next piece the schedule names for this step** with
    /// the segment leaving vertex `segment`: the segment is that piece,
    /// whatever emitted it. `role` is the role the emitting site expects
    /// that piece to play: it is checked against the schedule's, and
    /// names nothing.
    fn fill(&mut self, segment: usize, role: PieceRole) -> Result<(), PathError<T>> {
        if segment != self.segments {
            return Err(disagrees("an emission set a segment already filled"));
        }
        self.take_due(Due::Fill(role))?;
        self.drawn.push(true);
        self.segments += 1;
        Ok(())
    }

    /// **The next piece the schedule names for this step is not drawn**
    /// at these values: a run whose fit is `Zero`, or a side a fillet
    /// arc fills whole. `role` is checked as [`Core::fill`]'s is;
    /// `constructed` is where the run would start and what it would run
    /// along.
    fn not_drawn(
        &mut self,
        role: PieceRole,
        constructed: program::PieceEmission<T>,
    ) -> Result<(), PathError<T>> {
        self.take_due(Due::Fill(role))?;
        self.drawn.push(false);
        self.undrawn.push(constructed);
        Ok(())
    }

    /// Takes the next thing the schedule settles at this step, which
    /// must be what the lowering does: `expect`. Hands back whether it
    /// trails a bound arrival.
    fn take_due(&mut self, expect: Due) -> Result<bool, PathError<T>> {
        self.agreement()?;
        let (settles, trails) = self
            .due
            .pop_front()
            .ok_or(disagrees("an emission past what it settles at this step"))?;
        let agrees = match (settles, expect) {
            (schedule::Settles::Fill(piece), Due::Fill(role)) => piece.role == role,
            (schedule::Settles::Retrim(_), Due::Retrim) => true,
            _ => false,
        };
        if !agrees {
            return Err(disagrees(
                "an emission in another role or order than it settles at this step",
            ));
        }
        Ok(trails)
    }

    /// **Retrims the first piece's start to `to`**, a seam fillet's arc
    /// end, doing the retrim the schedule settles at this step, and
    /// constructs the seam joint there. A first side that is a line
    /// takes its stride again from the moved start: along its own
    /// director where the fillet moved the start along it (`along`, the
    /// line×line fillet's `t₂ = corner + d̂₂·s`), from its chord where
    /// the start is a projection off the fillet's centre.
    fn retrim_first(&mut self, to: Point2<T>, along: bool) -> Result<(), PathError<T>> {
        self.take_due(Due::Retrim)?;
        let first = self
            .verts
            .first_mut()
            .ok_or(PathError::UnderdeterminedLeg {
                site: "seam fillet on an empty chain",
            })?;
        first.at = to;
        if let Leaving::Line(held) = first.leaving {
            let end = self.verts.get(1).map_or(to, |v| v.at);
            let line = if along {
                LineFrom::Along(held.get().director())
            } else {
                LineFrom::Chord
            };
            self.verts[0].leaving = Leaving::Line(held::HeadStride::of(&self.verts[0], line, end)?);
        }
        self.tangent.push(0);
        Ok(())
    }

    /// Appends the segment a verb emits, ending at `p`, filling the
    /// piece `role`.
    fn push(
        &mut self,
        p: Point2<T>,
        emitted: Emitted<T>,
        role: PieceRole,
    ) -> Result<(), PathError<T>> {
        self.set_leaving(emitted, p, role)?;
        self.verts.push(Vertex::at(p, Reached::by(role)));
        Ok(())
    }
}

impl<T: Real> Core<T> {
    /// The current chain end.
    fn head(&self) -> Result<Point2<T>, PathError<T>> {
        self.verts
            .last()
            .map(|v| v.at)
            .ok_or(PathError::UnderdeterminedLeg {
                site: "head of an empty chain",
            })
    }

    /// Constructs the joint at the current last vertex tangent, both its
    /// legs held to run along `along` there.
    fn construct_last(&mut self, along: UnitVec2<T>) {
        if let Some(last) = self.verts.len().checked_sub(1) {
            self.tangent.push(last);
            self.junctions.push((last, along, along));
        }
    }

    /// Constructs the joint at the current last vertex as a declared
    /// cusp: the leg arriving along `along` is left in reverse.
    fn construct_last_cusp(&mut self, along: UnitVec2<T>) {
        if let Some(last) = self.verts.len().checked_sub(1) {
            self.tangent.push(last);
            self.cusps.push(last);
            self.junctions.push((last, along, -along));
        }
    }

    /// **A cusp on a straight leg leaves on an arc**: the line leaving
    /// it would lie back over the leg ([`PathError::CuspDoublesBackOverLeg`]).
    fn cusps_leave_on_arcs(&self) -> Result<(), PathError<T>> {
        for &k in &self.cusps {
            if let Some([before, v]) = k.checked_sub(1).and_then(|j| self.verts.get(j..=k))
                && matches!(before.leaving, Leaving::Line(_))
                && matches!(v.leaving, Leaving::Line(_))
            {
                return Err(PathError::CuspDoublesBackOverLeg { at: v.at });
            }
        }
        Ok(())
    }

    /// Records the fillet arc of `radius` about to be emitted, for the
    /// close-time tangency re-read ([`Core::fillets_carry_their_tangency`]),
    /// and hands back the vertex index it was recorded at: the segment
    /// the arc becomes, the one leaving the chain's last vertex.
    ///
    /// **Every fillet arc in the chain goes through here**, which is
    /// what makes that re-read a reading of all of them rather than of
    /// the ones a site remembered to push.
    fn record_fillet_arc(&mut self, radius: T, bound_at: usize) -> Result<usize, PathError<T>> {
        let leaving = self
            .verts
            .len()
            .checked_sub(1)
            .ok_or(PathError::UnderdeterminedLeg {
                site: "an arc emitted onto an empty chain",
            })?;
        self.fillet_arcs.push(FilletArcRecord {
            leaving,
            radius,
            bound_at,
        });
        Ok(leaving)
    }

    /// The step being lowered: the last one recorded, since every row
    /// records before it constructs ([`Core::record`]). It reads the
    /// step's values and files a refusal; it names no piece.
    fn current_step(&self) -> Result<usize, PathError<T>> {
        self.program
            .len()
            .checked_sub(1)
            .ok_or(PathError::UnderdeterminedLeg {
                site: "a step read before any step was recorded",
            })
    }

    /// Constructs the SEAM joint — joint 0, the entry vertex — tangent,
    /// which validation verifies. EVERY tangent arrival lands here:
    /// every zero-turn joint is a tangent joint (Ev, in-chat,
    /// 2026-09-02; D1), so there is no second kind of construction to
    /// sort.
    ///
    /// The seam fillet does the same push inline when its arc IS the
    /// closing segment.
    fn construct_seam(&mut self) {
        if !self.tangent.contains(&0) {
            self.tangent.push(0);
        }
    }

    /// **What closing a chain and ending it open share**: the stored
    /// chain, each vertex with the segment its construction stored and
    /// every arc's proved endpoint facts registered at the run's `tol`
    /// ([`BuiltArc::register`]); the joints its constructors made
    /// tangent, ascending; and the structure record. The program stays
    /// in the core for the caller to move out.
    fn lower(&mut self, ends: Ends, tol: Tol) -> Result<Lowered<T>, PathError<T>> {
        let crate::structure::Filled { radii, pieces } = self.filled(ends)?;
        let structure = self.take_structure();
        let structure = structure.into_record(self.program.len(), radii, pieces);
        structure.check_role_lists(&self.program);
        let mut joints = core::mem::take(&mut self.tangent);
        joints.sort_unstable();
        joints.dedup();
        Ok((self.stored_chain(ends, Some(tol))?, joints, structure))
    }

    /// Finishes the loop, returning it PAIRED with the program that
    /// produced it (see [`ClosedLoop`]).
    fn finish(mut self, tol: Tol) -> Result<ClosedLoop<T>, PathError<T>> {
        if let Some(sink) = self.guide.emitting() {
            sink.put(self.emitted()?);
        }
        let (links, joints, structure) = self.lower(Ends::Closed, tol)?;
        Ok(ClosedLoop {
            loop_: ConstructedLoop::from_chain(links, joints),
            program: self.program,
            structure,
        })
    }

    /// The chain's stored segments as (vertex, constructed segment)
    /// links ([`crate::Link`]), each arc's proved endpoint facts
    /// registered at `tol` when there is one.
    fn stored_chain(
        &self,
        ends: Ends,
        tol: Option<Tol>,
    ) -> Result<ConstructedChain<T>, PathError<T>> {
        (0..ends.segments(self.verts.len()))
            .map(|k| self.stored_segment(k, tol))
            .collect()
    }

    /// Vertex `k` and the segment leaving it, as stored.
    fn stored_segment(
        &self,
        k: usize,
        tol: Option<Tol>,
    ) -> Result<crate::Link<T, crate::ConstructedSegment<T>>, PathError<T>> {
        let n = self.verts.len();
        let Vertex {
            at: start, leaving, ..
        } = self.verts[k];
        Ok(match leaving {
            Leaving::Line(held) => (
                start,
                crate::ConstructedSegment::Line { stride: held.get() },
            ),
            Leaving::Curve(curve) => {
                if let Some(tol) = tol {
                    curve.register(start, self.verts[(k + 1) % n].at, tol);
                }
                (start, curve.constructed())
            }
            Leaving::Unset => return Err(disagrees("a chain stored a segment no verb set")),
        })
    }

    /// **Every piece the chain has emitted**, in its order, with where
    /// it starts and what it runs along: a drawn piece read off its
    /// stored segment as it stands, an undrawn one off its construction
    /// ([`program::prefix_emission`]).
    fn emitted(&self) -> Result<program::Emitted<T>, PathError<T>> {
        let fills = self.agreement()?.pieces();
        if fills.len() != self.drawn.len() {
            return Err(disagrees(
                "a replay left a piece its schedule names unfilled",
            ));
        }
        let (mut segment, mut undrawn) = (0, self.undrawn.iter());
        fills
            .into_iter()
            .zip(&self.drawn)
            .map(|(piece, &drawn)| {
                let emission = if drawn {
                    let (start, stored) = self.stored_segment(segment, None)?;
                    segment += 1;
                    program::PieceEmission::of(start, stored)
                } else {
                    *undrawn
                        .next()
                        .ok_or(disagrees("an undrawn piece with no construction"))?
                };
                Ok((piece, emission))
            })
            .collect()
    }

    /// **What the finished chain filled, read off the schedule**
    /// ([`crate::structure::read_off`]): per step the span of segments
    /// its drawn pieces are, every arc an authored radius drew, and the
    /// piece each segment is.
    ///
    /// # Errors
    ///
    /// [`PathError::ScheduleDisagrees`] where the chain is not the
    /// schedule's: a step the walk refused, something a step was due
    /// left undone, or a segment count that is not the drawn pieces'.
    fn filled(&self, ends: Ends) -> Result<crate::structure::Filled, PathError<T>> {
        let schedule = self.agreement()?;
        if !self.due.is_empty() {
            return Err(disagrees(
                "the last step left what its schedule settles there undone",
            ));
        }
        let filled = crate::structure::read_off(schedule, &self.drawn, &self.program)?;
        if filled.pieces.len() != ends.segments(self.verts.len()) {
            return Err(disagrees("the chain's segments are not its drawn pieces"));
        }
        Ok(filled)
    }
}

/// A lowered chain: its stored segments, the joints its constructors
/// made tangent, and its structure record ([`Core::lower`]).
type Lowered<T> = (
    ConstructedChain<T>,
    Vec<usize>,
    crate::structure::ReplayStructure,
);

/// **How a finished chain ends**: back at its entry vertex (a loop), or
/// at its last vertex (a path). The one place the two lowerings differ
/// in shape: which segments and which joints the chain has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ends {
    /// The last vertex leaves on the closing segment, back to the entry.
    Closed,
    /// The last vertex leaves on nothing.
    Open,
}

impl Ends {
    /// How many segments a chain of `verts` vertices stores: segment
    /// `k` leaves vertex `k`.
    fn segments(self, verts: usize) -> usize {
        match self {
            Self::Closed => verts,
            Self::Open => verts.saturating_sub(1),
        }
    }

    /// Whether vertex `j` of a chain of `verts` vertices is a joint,
    /// two segments meeting: every vertex of a loop, and every vertex
    /// of a path but its two ends.
    fn is_joint(self, j: usize, verts: usize) -> bool {
        match self {
            Self::Closed => j < verts,
            Self::Open => j > 0 && j + 1 < verts,
        }
    }
}

// ------------------------------------------------------------------
// Shared classification helpers (every decision through the reified
// predicate funnel; margins in meters).
// ------------------------------------------------------------------

/// The run's linear classification band **(ε, K·ε = ε_input)**, read
/// through the caller's [`Tol`] witness — the zero edge at the
/// precision tolerance, the escalate edge at the input tolerance.
///
/// Under D4's two-tolerance principle ε_input is a ROLE, not a third
/// dial: it IS K·ε, the escalating edge. So the band's two edges are ε
/// and ε_input, which is what lets a reader check this body against
/// the doc.
///
/// This is the module's one home for that band paired with
/// [`PathError::Band`]; every path decision needing it comes here
/// rather than re-spelling the mapping.
fn linear_band<T: Real>(tol: Tol) -> Result<Band, PathError<T>> {
    Band::linear(tol).map_err(PathError::Band)
}

/// The stored-form read of one joint a fillet declared: validation's
/// joint question under the stored form's own gate, an escalation raised
/// at the stored-form site.
fn stored_joint<T: Decide>(
    prev: &seg::Seg<T>,
    next: &seg::Seg<T>,
    band: Band,
) -> Result<seg::JointReading<T>, PathError<T>> {
    seg::joint_tangency(prev, next, Gate::PathFilletJointTurn, band).map_err(PathError::stored_form)
}

/// What [`Core::record_fillet_arc`]'s answer means, checked beside
/// every emission that takes it: the recorded index is the vertex the
/// arc leaves, which an interior emission leaves two from the end (it
/// pushed the arc's end vertex) and a seam emission leaves last (it
/// retrimmed the entry vertex instead). The pairing is what lets the
/// close find the arc again, and a debug assertion is where it is held
/// rather than in a comment.
const PAIRED: &str = "a recorded fillet arc must be the vertex its emission leaves";

/// **The arc about a known centre**: Δθ from `a` to `b` about `centre`
/// on the carrier of `radius`, turning in the `winding` sense, spelled
/// `4·atan(X)` with X the [`crate::sugar::quarter_tan_about`]
/// [`crate::bulge_from_center`] reads too — accurate from a short arc
/// to a near full turn.
fn center_sweep<T: Real>(
    a: Point2<T>,
    b: Point2<T>,
    centre: Point2<T>,
    radius: T,
    winding: ArcSweep,
) -> T {
    T::from_f64(4.0)
        * crate::sugar::quarter_tan_about(a, b, centre, radius, winding.sign::<T>()).atan()
}

/// **A fillet side's carrier run**: the arc from `a` to `b` about the
/// side's `centre`, on the side's circle of `radius` (the mode's own
/// spelling of it, [`verbs::ArcSideRun::radius`]), in the side's
/// `winding` — the sweep [`center_sweep`] — with its ends `held` as its
/// caller proved them.
///
/// **Its endpoint facts are theorems** wherever both ends lie on that
/// circle by construction ([`crate::Held::ByConstruction`]): the fillet
/// resolution puts its tangent point on the side's circle, and the
/// other end is the anchor itself or a point the incoming mode's
/// algebra put on the same circle; the quarter-tangent [`center_sweep`]
/// reads is then tan(θ/4) exactly. Its radials are minted at validation
/// ([`crate::Facts::RegisteredRadialMinted`]): the tangent point is a
/// projection onto the circle along a spoke over its own length, which
/// the resolution does not keep. A caller with an end on it only to a
/// decision passes [`crate::Held::ByDecision`].
fn side_arc<T: Real>(
    a: Point2<T>,
    b: Point2<T>,
    centre: Point2<T>,
    radius: T,
    winding: ArcSweep,
    held: crate::Held,
) -> BuiltArc<T> {
    BuiltArc::new(
        Arc2 {
            centre,
            radius,
            sweep: center_sweep(a, b, centre, radius, winding),
        },
        crate::Facts::minted(held),
    )
    .sensed(winding)
}

/// **The `Center` mode's one conversion**: the arc from the tip `a`
/// to `b` about the AUTHORED `centre`, on the circle through `a` —
/// the radius `‖a − centre‖` (the rim the door gated), the sweep
/// [`center_sweep`]. `b` lies on that circle only to the door's own
/// `Gate::PathArcCenterEquidistant` decision, so nothing is registered
/// ([`crate::Facts::Decided`]).
fn center_arc<T: Real>(
    a: Point2<T>,
    b: Point2<T>,
    centre: Point2<T>,
    winding: ArcSweep,
) -> BuiltArc<T> {
    side_arc(
        a,
        b,
        centre,
        (a - centre).norm(),
        winding,
        crate::Held::ByDecision,
    )
}

/// **The `Via` mode's one conversion**: the arc from `a` through `q` to
/// `b`, lowered from its chord ([`crate::bulge_leg`]) with X =
/// [`crate::bulge_from_via`], tan(θ/4) of the turn at `q` from `q − a`
/// to `b − q` (by the inscribed angle, half the included angle), and
/// turning as `sense`, the side of the chord the door decided `q` lies
/// on, which is X's sign. The turn reaches ±π only with `q` on the
/// chord's line outside it, which the door's collinear gate refuses
/// first.
fn via_arc<T: Real>(
    a: Point2<T>,
    q: Point2<T>,
    b: Point2<T>,
    sense: ArcSweep,
) -> Option<BuiltArc<T>> {
    crate::bulge_leg(a, b, crate::bulge_from_via(a, q, b), sense)
        .map(|built| built.through(Some(q)).sensed(sense))
}

/// **The tangent arc's one conversion**: the arc leaving `a` along the
/// unit `u` and ending at `b`, off the departure line (the line is
/// [`tangent_arc_geom`]'s decision, not this function's). Its carrier is
/// the circle tangent to `u` at `a` through `b`: the centre `a + n̂·ρ`
/// (n̂ the left normal of `u`) at the signed offset
/// `ρ = |d|² / (2·across)`, the radius `σ·ρ`, σ the literal ±1 of `side`,
/// the side of the departure the caller decided `b` lies on, with `d = b − a` resolved
/// along and across `u` — no root. Δθ = 4·atan(X) with X the tangent of
/// half the angle δ from `u` to the chord (the arc turns 2δ, so X is
/// tan(θ/4)), read on the side that [`Gate::PathCollinearTarget`]
/// decided ([`crate::sugar::split_half_tan_on_side`]).
///
/// **Its endpoint facts are theorems** ([`crate::Facts::Registered`]):
/// `‖a − c‖² = ρ²` because n̂ is a unit normal, and
/// `‖b − c‖² = |d|² − 2ρ·across + ρ² = ρ²` by the choice of ρ; the
/// centre lies on the chord's perpendicular bisector, so the included
/// angle about it is 2δ, whose quarter-tangent X is. Its radials, which
/// it records, are `σ·(t.y, −t.x)` for the tangent `t`
/// at each end: `c + σρ·σ·(u.y, −u.x) = a + n̂·(ρ − σ²ρ) = a` at every
/// value of `ρ`, by `σ² = 1`, and the end's by the chord's reflection.
fn tangent_arc<T: Real>(
    a: Point2<T>,
    unit: UnitVec2<T>,
    b: Point2<T>,
    side: ArcSweep,
) -> BuiltArc<T> {
    let (u, d) = (unit.get(), b - a);
    // The unit read is the consistent one for this construction. With
    // `c = a + perp(u)·ρ` and `ρ = |d|²/(2·u×d)` read on the same stored
    // `u`, `‖a − c‖ = |u|·|ρ|` and `‖b − c‖² = |d|² − 2ρ·(u×d) + |u|²ρ²`,
    // which is `|u|²ρ²` exactly: the centre sits on the chord's
    // bisector whatever `|u|` is, so the arc meets both ends. Reading
    // `across` through `Line2::side`'s `/|u|` would take it off the
    // bisector by the unit's rounding (a recorded keep,
    // `tangent-arcs-construction-reads-across-on-its-stored-unit`).
    let (along, across) = (u.dot(d), u.perp_dot(d));
    let x = crate::sugar::split_half_tan_on_side(side, across, along);
    let rho = d.norm_squared() / (T::from_f64(2.0) * across);
    // The tangents at the ends are the departure at `a` and, at `b`, the
    // departure reflected across the chord ([`crate::radial_from_tangent`]).
    BuiltArc::new(
        Arc2 {
            centre: a + Vec2::new(-u.y, u.x) * rho,
            radius: side.sign::<T>() * rho,
            sweep: T::from_f64(4.0) * x.atan(),
        },
        crate::Facts::Registered {
            radials: [unit, unit.reflected_across(d)].map(|t| crate::radial_from_tangent(t, side)),
        },
    )
}

/// **The tangent arc's geometry**: the leg from `at` leaving along
/// `dep` to `p` ([`tangent_arc`]), its end tangent, and the degeneracies
/// only the declared departure can name. An arc's end tangent is the
/// departure reflected across the chord. A `p` DECIDED on the departure
/// line is the straight segment ahead of `at`, which arrives along the
/// departure itself, as every straight leg off a bound direction does:
/// the chord may lie off it by the tolerance over the leg's length, and a
/// reflection across the chord would hand on twice that. There is no arc
/// behind `at`
/// ([`PathError::DegenerateArcChord`], as is `p` at `at`); a `p` the
/// band cannot place on or off the line escalates. `arc_to(End)`
/// runs it from its tip; `arc_onto` runs it from its target, backwards
/// ([`onto_arc_geom`]).
///
/// **Sibling measurement, cross-declared** (R1 S1): the
/// `d`/`along`/`across`/decide opening here is the same displacement
/// [`directed::Run::lands_on_ray`] computes, each under its own predicate
/// key. See `lands_on_ray` for why the two are kept apart rather than
/// shared.
fn tangent_arc_geom<T: Decide>(
    at: Point2<T>,
    dep: UnitVec2<T>,
    p: Point2<T>,
    tol: Tol,
) -> Result<TangentArcGeom<T>, PathError<T>> {
    let d = p - at;
    let u = dep;
    let departure = geom_core::Line2 {
        origin: at,
        dir: u.get(),
    };
    let (along, across) = (departure.height(p), departure.side(p));
    // A target ON the departure line is not a carrier question —
    // the 2026-09-02 ruling took those away — but it is still a
    // GEOMETRY one, and only forward of the tip is it answerable:
    // ahead of the tip the leg is the straight segment the declaration
    // asks for, and behind it no arc spans the chord. The decision is
    // the one the emission follows: an arc built off a target decided
    // on the line would read its radius off a sub-band `across` — a
    // carrier ~1e16 across at f64, an unbounded enclosure at Interval.
    let band = linear_band(tol)?;
    // The target's side of the departure line is the arc's turn sense:
    // left of the departure is counter-clockwise.
    let offset = decide_reported(Gate::PathCollinearTarget, Margin::of(across), band)
        .map_err(PathError::escalated)?;
    // The arc arrives along `u` reflected across its chord: the
    // tangent-chord angle is the same at both ends.
    let bent = |sense| {
        (
            Ok(tangent_arc(at, u, p, sense).sensed(sense)),
            u.reflected_across(d),
        )
    };
    let (leg, end_ang) = match offset.sign {
        Sign::Zero => (Err(offset.margin), u),
        Sign::Positive => bent(ArcSweep::Ccw),
        Sign::Negative => bent(ArcSweep::Cw),
    };
    if leg.is_err() {
        match decide(Gate::PathLegLength, Margin::of(along), band) {
            Ok(Sign::Positive) => {}
            Ok(_) => {
                return Err(PathError::DegenerateArcChord {
                    chord: length(d.norm_squared().sqrt()),
                });
            }
            Err(source) => return Err(PathError::escalated(source)),
        }
    }
    let chord = d.norm_squared().sqrt();
    Ok(TangentArcGeom {
        leg,
        end_ang,
        carrier: carrier_of(leg.ok()),
        chord,
    })
}

/// **`arc_onto`'s geometry: the tangent arc, run backwards.** The arc
/// from `at` to `p` arriving along `arrival` is the tangent arc leaving
/// `p` along the REVERSED arrival and ending at `at`, traversed the
/// other way: the same carrier, the sweep negated, and the departure
/// the reverse of that arc's end tangent. So `arc_to(End)`'s kernel
/// and refusals serve both verbs unchanged, the authored arrival is the
/// one direction that enters the carrier: the geometry's `end_ang` is
/// `arrival` itself, and the second value is the DERIVED DEPARTURE at
/// `at` (the chord reflection of `arrival`, or `arrival` where the leg is
/// straight).
fn onto_arc_geom<T: Decide>(
    at: Point2<T>,
    arrival: UnitVec2<T>,
    p: Point2<T>,
    tol: Tol,
) -> Result<(TangentArcGeom<T>, UnitVec2<T>), PathError<T>> {
    let back = tangent_arc_geom(p, -arrival, at, tol)?;
    let leg = back.leg.map(BuiltArc::reversed);
    let geom = TangentArcGeom {
        leg,
        end_ang: arrival,
        carrier: back.carrier,
        chord: back.chord,
    };
    Ok((geom, -back.end_ang))
}

/// The tip's record of a leg's carrier, read off the stored arc (none
/// for a line).
fn carrier_of<T: Real>(leg: Option<BuiltArc<T>>) -> Option<ArcData<T>> {
    leg.map(|built| ArcData {
        center: built.arc.centre,
        radius: built.arc.radius,
    })
}

/// A leg's signed sweep: its arc's, or zero for a line.
fn sweep_of<T: Real>(leg: Option<BuiltArc<T>>) -> T {
    leg.map_or_else(T::zero, |built| built.arc.sweep)
}

/// §4 item 1, one generic function: classifies the departure `dep`
/// against the incoming tangent and its reverse, levered by the shorter
/// of the arriving leg's arm and the departing leg's `leaving_arm` —
/// the two legs lie side by side only over the shorter one, and it is
/// the arm validation reads the same joint at ([`seg::joint_tangency`]).
/// An interior junction is read when its departing leg is stored
/// ([`Core::pend_junction`]); the seam's departing leg is the first,
/// stored already. `seam` says "this junction is the loop's SEAM, so classify it as
/// one" — nothing more. It is a plain flag rather than a site enum
/// because there is only one special site left: a tangent DEPARTURE on
/// a closing leg is geometrically identical to one mid-chain and now
/// refuses identically ([`PathError::JunctionTurnWithinTolerance`]), so the only
/// thing a caller still has to say is whether the junction in hand is
/// the seam.
///
/// Every seam ARRIVAL passes `true`, whatever leg arrives. The flag is
/// the only thing left that says "this junction is the loop's seam",
/// and a seam arrival has a recourse no departure has: the arriving leg
/// is the later-authored one, so the entry cannot carry `.tangent()`
/// (§2's entry rule) and the declaration rides the TARGET instead
/// ([`Start::arrives_tangent`]). Naming
/// that fact `JunctionTurnWithinTolerance` would send the reader to a spelling the
/// seam does not have.
fn junction_check<T: Decide>(
    inc: &Incoming<T>,
    dep: UnitVec2<T>,
    leaving_arm: T,
    seam: bool,
    tol: Tol,
) -> Result<(), PathError<T>> {
    let band = linear_band(tol)?;
    let u_in = inc.ang.get();
    let u_dep = dep.get();
    let arm = inc.arm.min(leaving_arm);
    let escalate = |source: Escalation| {
        if seam {
            PathError::at_seam(source)
        } else {
            PathError::escalated(source)
        }
    };
    match seg::junction_turn(
        Gate::PathJunctionTurn,
        u_in,
        u_dep,
        arm,
        seg::TurnSense::Signed,
        band,
    ) {
        Ok((turn, margin)) if turn.sign == Sign::Zero => {
            // Which refusal class — tangent (dep ≈ incoming) or cusp
            // (dep ≈ reverse)? `Gate::PathJunctionSide`, in its one home
            // (validation asks it of every tangent joint between two
            // carriers too).
            match seg::junction_reverses(u_in, u_dep, arm, band) {
                Ok(true) => Err(PathError::JunctionCusp {
                    margin: length(margin),
                    arm: length(arm),
                    bound: None,
                }),
                Ok(false) => {
                    let read = LeveredTurn {
                        sin_turn: ratio(u_in.perp_dot(u_dep)),
                        align: ratio(u_in.dot(u_dep)),
                        lever: length(arm),
                        lever_of: TurnLever::ShorterLeg,
                    };
                    Err(if seam {
                        PathError::SeamTurnWithinTolerance { turn: read }
                    } else {
                        PathError::JunctionTurnWithinTolerance { turn: read }
                    })
                }
                Err(source) => Err(escalate(source)),
            }
        }
        Ok(_) => Ok(()),
        Err(source) => Err(escalate(source)),
    }
}

/// Classifies the seam's joint as the target said ([`SeamArrival`]).
fn seam_joint<T: Decide>(
    core: &mut Core<T>,
    how: SeamArrival,
    arriving: &Incoming<T>,
    start_ang: UnitVec2<T>,
    tol: Tol,
) -> Result<(), PathError<T>> {
    match how {
        SeamArrival::Undeclared => {
            junction_check(arriving, start_ang, core.first_leg_arm()?, true, tol)
        }
        SeamArrival::Checked => {
            seam_arrival_check(
                arriving.ang,
                arriving.arm,
                core.first_leg_arm()?,
                start_ang,
                tol,
            )?;
            core.construct_seam();
            Ok(())
        }
        SeamArrival::Supplied => {
            core.construct_seam();
            Ok(())
        }
    }
}

/// **The declared seam ARRIVAL's check** — the inverted twin of
/// [`junction_check`]'s tangent arm, and the mirror of
/// [`directed::Run::lands_on_ray`]: there the ray is declared and the
/// TARGET checked against it, here the arrival is declared and the
/// arriving DIRECTION checked against the entry's outgoing one.
///
/// The verdict inverts with the declaration, which is the whole content
/// of the fifth-round ruling: undeclared, a zero-turn seam refuses
/// ([`PathError::SeamTurnWithinTolerance`]); declared, a zero-turn seam is what the
/// author said and CLOSES, while a definite turn is authored data
/// disagreeing with itself and refuses
/// ([`PathError::SeamArrivalOffDirection`]).
///
/// **The token classifies the JOINT, and this check consults NOTHING
/// about the following carrier** (Ev, in-chat, 2026-09-02). The only
/// entry-side data it reads is `Start`'s own binding bits — its
/// direction — which is exactly what the interior junction check reads
/// of a directed point. The seam's other half is the FOLLOWING leg, and
/// the chain has no business seeing it. **Every zero-turn joint is a
/// tangent joint** (Ev, in-chat, 2026-09-02; D1): whether the seam's
/// two sides ride one carrier or two, a constructed zero-turn joint is
/// tangent, so there is nothing here to ask about carriers and
/// nothing to sort.
///
/// The datum is `sin` of the turn — dimensionless — so comparing it
/// against a LENGTH tolerance is a category error until an arm says
/// what it displaces. It is read as every junction's turn is
/// ([`seg::junction_turn`], under the seam's own name), LEVERED by the
/// shorter of the arriving leg's arm and the first leg's — the lever
/// §4 item 1 and validation use at this very vertex — and the product
/// is, TO FIRST ORDER, the lateral displacement the misalignment opens
/// over the stretch where the two legs lie side by side (for an arc
/// leg the exact figure is `s·sin φ + s²/2R`; the lever takes the
/// leading term). That is the deviation ε_input is defined about. The
/// first leg's extent is the one thing read of the following side; its
/// carrier is not. An arriving lever that is not definitely positive
/// carries no question at all, and refuses.
///
/// The reverse class is not this refusal's: an arrival anti-parallel to
/// the entry's outgoing direction has a near-zero turn too, and it is a
/// cusp — [`PathError::JunctionCusp`], the same name it carries at any
/// other junction. One fact, one refusal.
fn seam_arrival_check<T: Decide>(
    arriving: UnitVec2<T>,
    arriving_arm: T,
    leaving_arm: T,
    start_ang: UnitVec2<T>,
    tol: Tol,
) -> Result<(), PathError<T>> {
    let band = linear_band(tol)?;
    // (i) The lever.
    match decide(Gate::PathSeamArrivalLever, Margin::of(arriving_arm), band) {
        Ok(Sign::Positive) => {}
        Ok(_) => {
            return Err(PathError::SeamArrivalLeverTooShort {
                arm: length(arriving_arm),
            });
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    // (ii) The direction the declaration asserts, read as every
    // junction's turn is ([`seg::junction_turn`]) under the seam's own
    // name.
    let arm = arriving_arm.min(leaving_arm);
    match seg::junction_turn(
        Gate::PathSeamArrivalTurn,
        arriving.get(),
        start_ang.get(),
        arm,
        seg::TurnSense::Signed,
        band,
    ) {
        Ok((turn, margin)) if turn.sign == Sign::Zero => {
            let side = decide(
                Gate::PathSeamArrivalSide,
                // Unsourced lever: the shorter leg's arm (a line's length, an arc's lesser of
                // radius and chord), a length of the consumed legs with no 2D door
                // (`work/lever/profile-has-no-lever-door-a-2d-crate-can-call.md`).
                Margin::levered(
                    arriving.get().dot(start_ang.get()),
                    geom_core::Lever::unsourced(arm),
                ),
                band,
            );
            match side {
                Ok(Sign::Negative) => Err(PathError::JunctionCusp {
                    margin: length(margin),
                    arm: length(arm),
                    bound: None,
                }),
                Ok(_) => Ok(()),
                Err(source) => Err(PathError::escalated(source)),
            }
        }
        Ok((_, margin)) => Err(PathError::SeamArrivalOffDirection {
            margin: length(margin),
            arm: length(arm),
        }),
        Err(source) => Err(PathError::escalated(source)),
    }
}

/// **An arc leg's lever arm** from its carrier: [`seg::arc_lever`],
/// the one home of that choice. Three of its callers are junction
/// LEVERS, where the choice is a contract rather than an expression.
fn arc_arm<T: Real>(carrier: &ArcData<T>, chord: T) -> T {
    seg::arc_lever(carrier.radius, chord)
}

/// A leg's lever arm: its arc's [`arc_arm`], or the chord itself for a
/// line.
fn leg_arm<T: Real>(carrier: Option<ArcData<T>>, chord: T) -> T {
    carrier.map_or(chord, |carrier| arc_arm(&carrier, chord))
}

/// **How far along its heading a leg runs to a written coordinate** `to`:
/// `gap / rate`, for the departure's `gap` from the coordinate and the
/// heading's `rate` across it, both signed along `axis`.
///
/// Three readings, each a refusal only where it is shown, and undecided by
/// its own gate where it is not. **What is shown is said before what is
/// undecided**: a heading shown to miss the coordinate one way is refused
/// so, though another reading of it is in band.
///
/// - **The departure stands off the coordinate**: `gap`, on the linear band.
/// - **The heading meets it in the box.** Both ends of the leg are points of
///   one body in the box, so they stand no farther apart than its diagonal,
///   whatever frame the sketch is stood on. The coordinate is met within
///   that where `|gap|` is at most what the heading covers of it over the
///   diagonal. So a heading is never held to be level with the coordinate
///   for being nearly so. Where the gap is past the diagonal itself, no
///   heading meets it, and the refusal says so.
/// - **It meets it ahead**: the quotient. Behind the departure it is not
///   reached, on whichever side of the box's edge it falls.
///
/// Dividing by the rate magnifies the rounding of the departure and of the
/// heading along the leg. That moves the end along the coordinate, which
/// the end keeps ([`CoordinateAxis::written`]), and is not asked here.
fn run_to_coordinate<T: Decide>(
    (axis, to): (CoordinateAxis, T),
    gap: T,
    rate: T,
    tol: Tol,
) -> Result<T, PathError<T>> {
    let band = linear_band(tol)?;
    let at = || authored_length(to);
    let unreached = |missed| PathError::CoordinateUnreached {
        axis,
        at: at(),
        missed,
    };
    let off = decide(Gate::PathCoordinateGap, Margin::of(gap), band);
    if off.map_err(PathError::escalated)? == Sign::Zero {
        return Err(PathError::CoordinateAtDeparture { axis, at: at() });
    }
    // Past what a heading that crosses the coordinate at `rate` covers.
    let past = |rate: T| {
        let covered = rate * T::from_f64(geom_core::tolerance::SESSION_BOX_DIAGONAL);
        let past = Margin::of(gap.abs() - covered);
        decide(Gate::PathCoordinatePastTheBox, past, band)
    };
    let past_the_box = past(rate.abs());
    if let Ok(Sign::Positive) = past_the_box {
        return Err(unreached(match past(T::one()) {
            Ok(Sign::Positive) => CoordinateMissed::OutsideTheBox,
            _ => CoordinateMissed::PastTheBox,
        }));
    }
    let len = gap / rate;
    let ahead = decide(Gate::PathCoordinateAhead, Margin::of(len), band);
    match (past_the_box, ahead) {
        (_, Ok(Sign::Zero | Sign::Negative)) => Err(unreached(CoordinateMissed::Behind)),
        (Err(undecided), _) | (_, Err(undecided)) => Err(PathError::escalated(undecided)),
        (Ok(_), Ok(Sign::Positive)) => Ok(len),
    }
}

/// The emission of a straight leg along a bound direction: a line vertex
/// at `end`, and a tip whose carrier is None (a line leg leaves no arc
/// carrier behind) and whose lever arm is the emitted segment's own
/// length, measured head-to-end so a side squeezed between two trims
/// measures from the trim point rather than from an authored anchor. The
/// leg is drawn along `ang`, so it records `ang` as its director.
///
/// `end` is `at + û·len` for `line(len)`, that with its written coordinate
/// kept for `line_to` a coordinate, and the AUTHORED target for `line_to`
/// a point. Landing the authored point rather than its projection onto
/// the ray is what §4 item 3 asks for (every authored point lies on the
/// final path, authored once), and it is what makes the closer close:
/// `Start` as the target reaches the entry vertex exactly, not to within a
/// band. The RAY is still what the tip carries out, because the ray is the
/// carrier the declaration names. The difference between the leg and the
/// line is the two vertices' accepted misses, one at each end and possibly
/// on opposite sides of it, so at most `2ε` across the leg, each bounded by
/// the check that let its target through.
///
/// **That bound is PER RUN, because the line does not move.** The
/// vertex sits up to one accepted miss off the declared line, so the end
/// point is handed `run`, the line its own target was checked against
/// ([`Incoming::continuing`]): the next continuation's `lands_on_ray`
/// reads that line again, bound at the run's first vertex, never one
/// re-anchored at this vertex. So every vertex of a declared straight
/// run lies within the band of one line, and n accepted misses are n
/// misses of it, never a sum (PATHS-DESIGN §2, "The state"). A leg whose direction
/// was bound where it starts hands on the run it begins there
/// ([`Run::bound`]). `bool11_probes`'
/// `a_runs_misses_are_read_against_its_own_line_and_never_sum` pins it.
fn emit_straight_leg<T: Decide>(
    core: &mut Core<T>,
    end: Point2<T>,
    ang: UnitVec2<T>,
    run: Run<T>,
    line: LineFrom<T>,
) -> Result<Tip<T>, PathError<T>> {
    let held = core.head_stride(line, end)?;
    core.push(end, Emitted::Line(LineFrom::Held(held)), PieceRole::Leg)?;
    Ok(directed_tip(
        end,
        Incoming::continuing(run, ang, held.get().length()),
    ))
}

/// Maps the shared fillet closed form's refusals into the algebra's
/// vocabulary: a Negative leg fit here IS the anchor-fit refusal (the
/// helper is fed the two sides' anchoring extents); an escalation
/// stays an escalation.
///
/// A straight carrier pair derives exactly ONE corner, so the anchor-fit
/// refusal is a one-entry [`PathError::NoCornerOfPair`] — the same
/// envelope the arc-carrier channel builds, so a consumer matches one
/// shape whichever pair refused. Nothing is sorted here: one entry is
/// already nearest.
///
/// On a straight leg the setback is `σ·r·tan(φ/2)` (`r·|tan(φ/2)|` in
/// value, `σ` the corner's decided turn), so the fillet that
/// ends exactly at a leg's anchor has radius `r·available/setback`: the
/// closed form of `radius_at_anchor` on this pair, one branch and no
/// search; ended `fit_reach` short of the anchor, it is
/// `r·(available − fit_reach)/setback`, the far edge of the radii that
/// still end at the anchor. A leg no longer than the reach leaves that
/// edge non-positive, and every positive radius below the boundary is
/// then inside it ([`radius_lever`]): no comparison enters `path.rs`.
fn map_fillet_err<T: Real>(
    refusal: TrimRefusal<T>,
    corner: Point2<T>,
    radius: T,
    fit_reach: T,
) -> PathError<T> {
    match refusal {
        TrimRefusal::DoesNotFit {
            overrun,
            setback,
            lengths,
            ..
        } => {
            // The line×line seam has only straight sides by
            // construction, so its carrier kind is structural, not
            // measured — no bracket read enters `path.rs`.
            let leg =
                |k: usize| LegFit::new(FilletLegCarrier::Line, setback, lengths[k], fit_reach);
            let reach = match overrun {
                OverrunLegs::Both => lengths[0].min(lengths[1]),
                OverrunLegs::One(FilletLeg::Incoming) => lengths[0],
                OverrunLegs::One(FilletLeg::Outgoing) => lengths[1],
            };
            one_corner(
                corner,
                radius,
                CornerReason::AnchorOutsideTrimmedExtent {
                    legs: [leg(0), leg(1)],
                    overrun,
                    radius_at_anchor: Some(radius_lever(
                        radius * reach / setback,
                        radius * (reach - fit_reach) / setback,
                    )),
                },
            )
        }
        TrimRefusal::Escalated(source) => PathError::escalated(source),
    }
}

/// The one-entry envelope: a carrier pair with a single derived corner,
/// refusing about that corner.
fn one_corner<T: Real>(at: Point2<T>, radius: T, reason: CornerReason) -> PathError<T> {
    let radius_lever_of = reason.radius_lever().map(|_| 0);
    PathError::NoCornerOfPair {
        radius: authored_length(radius),
        corners: vec![CornerRefusal { at, reason }],
        radius_lever_of,
        asked: None,
    }
}

/// **The fillet's one conversion**: the arc a fillet resolution built,
/// stored as built — its own carrier (the centre the resolution
/// derived, the authored radius the door gated positive, as
/// [`circle_loop`] stores it) and Δθ = 4·atan(b), `b` the resolution's
/// quarter-tangent, algebraic in the corner's data — from
/// [`crate::sugar::split_half_tan`] of the legs' split
/// ([`line_line_fillet_trims`]'s half-angle identity), or from its first
/// arm on the centre's split (`arc_fillet`'s, a fillet sweeping under a
/// half turn) — with `facts` as [`fillet_held`] derives how its ends are held: the
/// line×line fillet's carrying the radials its legs' directors give
/// (its tangent points are the corner moved along those directors, and
/// its centre the end moved along the arrival's normal), an
/// arc-carrier fillet's minted ([`crate::Facts::minted`]), its
/// tangent points being projections whose spoke it does not keep.
fn fillet_arc<T: Real>(carrier: ArcData<T>, bulge: T, facts: crate::Facts<T>) -> BuiltArc<T> {
    BuiltArc::new(
        Arc2 {
            centre: carrier.center,
            radius: carrier.radius,
            sweep: T::from_f64(4.0) * bulge.atan(),
        },
        facts,
    )
}

/// **What a fillet arc's construction proves of its endpoints.** Where
/// the resolution's centre lies on both offset carriers by its algebra
/// (`centre`: the line×line centre always, an arc-carrier centre on the
/// crossing branch) and the arc starts at its own tangent point `t1`
/// (`fit_in` Positive), the endpoint facts are theorems
/// ([`crate::Held::ByConstruction`]): `t1` and `t2` are the feet of the
/// centre on the two carriers, so the rim at each is the radius over
/// the reals at every value of the corner's data the door's decisions
/// hold for, and `b` is tan(θ/4) of the turn from `t1` to `t2` about
/// that centre. A centre on a decided tangency of the offset carriers,
/// or an exact fit that springs the arc off the incoming side's anchor
/// instead of `t1` — the chain head, or the end of a run in drawn to it
/// ([`Core::run_in_end`]) — holds them only to that decision
/// ([`crate::Held::ByDecision`]).
/// An arc that ends on a vertex other than `t2` is its caller's to
/// downgrade ([`BuiltArc::decided`]).
fn fillet_held(centre: crate::Held, fit_in: Sign) -> crate::Held {
    match (centre, fit_in) {
        (crate::Held::ByConstruction, Sign::Positive) => crate::Held::ByConstruction,
        _ => crate::Held::ByDecision,
    }
}

/// **Registers the line×line fillet's incoming tangency** on the values
/// the door built: the centre, spelled from the arrival side
/// ([`fillet_arc_carrier`]) as `t2` moved `σ·r` along the arrival
/// ray's left normal, IS `t1` moved `σ·r` along the incoming ray `u1`'s
/// ([`Arc2::register_tangent_at`]) — the same radius, the same side.
///
/// **A theorem of the construction.** The fillet circle is the circle
/// of radius r tangent to both carriers on the turn side of each, `t1`
/// and `t2` are the feet of its centre on them, so the centre is `r`
/// along each carrier's turn-side normal from that carrier's foot, over
/// the reals at every value of the corner's data the door's decisions
/// hold for. The arrival-side spelling states it for `t2` by
/// construction; this states it for `t1`, which is the tangency the
/// incoming side's consumers read.
fn register_incoming_tangency<T: Real>(
    fillet: &BuiltArc<T>,
    t1: Point2<T>,
    u1: UnitVec2<T>,
    offset: T,
    tol: Tol,
) {
    for (fact, answer) in fillet.arc.register_tangent_at(t1, u1, offset, tol) {
        answer.handle(fact);
    }
}

/// The fillet arc's own carrier: tangent to the arrival carrier at
/// `t2`, centre r to the turn side `sgn` — the corner's decided turn
/// (`Gate::PathCornerTurn`) as the literal ±1, the sign of tan(φ/2)
/// wherever the windows the door decided hold, so no sign atom enters
/// the carrier.
fn fillet_arc_carrier<T: Real>(
    trims: &LineFilletTrims<T>,
    u2: Vec2<T>,
    radius: T,
    sgn: T,
) -> ArcData<T> {
    let n_hat = Vec2::new(-u2.y, u2.x);
    ArcData {
        center: trims.t2 + n_hat * (sgn * radius),
        radius,
    }
}

impl<T: Decide> Core<T> {
    /// **The door never mints a joint the validator refuses.**
    ///
    /// A fillet's constructed tangency is a claim about the CARRIERS the
    /// loop stores, and a profile stores an arc as its carrier and sweep
    /// between two vertices. The door stores the fillet's carrier as it
    /// built it, but what a reader gets back is whatever that segment
    /// classifies into: a fillet
    /// whose sagitta `r(1 − cos(θ/2))` sits at or below ε is read as a
    /// straight segment, and a declaration against a carrier that is
    /// not there is contradicted.
    ///
    /// So before the loop leaves the door, every fillet arc in it is
    /// re-read the way validation reads it — [`seg::build_seg`] on the
    /// stored triple, [`seg::joint_tangency`] on each joint the fillet
    /// DECLARED — and the door refuses what that reading refuses. One
    /// spelling: no margin and no predicate name is written here that
    /// the classifier does not hand back.
    ///
    /// The reading happens at the close rather than at the emission
    /// because a joint is a fact about two stored segments, and the
    /// segment leaving a fillet arc is authored after it — a continuing
    /// arrival's extent, a seam's retrimmed entry vertex, a following
    /// verb that extends the leg it lands on. At the close every one of
    /// them is settled.
    ///
    /// **Two losses, two sentences.** Which refusal a failed reading
    /// gets is decided by a fact the reading itself hands back: whether
    /// the stored fillet segment came back an ARC. If it did not, the
    /// carrier is absent and the loss is flattening
    /// ([`PathError::FilletArcFlattenedInStorage`]); if it did, the
    /// carrier is there and the joint's turn is what could not be read,
    /// so the loss is the scene's resolution
    /// ([`PathError::FilletCarrierBelowSceneResolution`]). Their levers
    /// run in opposite directions, which is why they are two variants.
    ///
    /// A NEIGHBOUR the segment pass itself refuses (a degenerate leg, a
    /// near-full arc leg) is left to that pass: its stored form is
    /// refused on its own terms, which is not a tangency disagreement,
    /// and the joint it sits on is skipped here.
    ///
    /// **Only CONSTRUCTED joints are read**, and that is the whole reach.
    /// EVERY fillet arc the chain emits is in the list — the one door
    /// that used to store its arc without recording it, the exact-fit
    /// arc close, goes through [`Core::record_fillet_arc`] like the
    /// rest — so what scopes the reading is the constructed set and
    /// nothing else. A fillet's OUTGOING joint is constructed at every
    /// door but three, and at each of the three
    /// the direction leaving the arc is not the door's to claim:
    ///
    /// - an exact outgoing fit onto a far-end anchor, and an interior
    ///   arc-carrier arrival whose run the fillet consumes — the side
    ///   ends at the arc and the next direction is free;
    /// - the exact-fit arc CLOSE, where the joint leaving the arc is
    ///   the seam: its direction is the entry's own and the seam
    ///   junction check beside it requires that joint TRANSVERSAL, so
    ///   a declaration there would contradict the check rather than
    ///   record a construction.
    ///
    /// The arc's INCOMING joint is declared at all three by
    /// [`Core::emit_fillet_in`] wherever it emits a run, so a stored
    /// form that stopped being the arc the resolver computed is read
    /// at that joint even where the outgoing one is skipped.
    ///
    /// What a joint no constructor made CAN do is come back `Tangent` at
    /// validation, which records it as a tangency decided from values;
    /// that is a fact about the stored form's carriers rather than a
    /// disagreement with a construction, so it is validation's and not
    /// this reading's. The skip below is that boundary, not an
    /// oversight.
    fn fillets_carry_their_tangency(&self, ends: Ends, tol: Tol) -> Result<(), PathError<T>> {
        let band = linear_band(tol)?;
        let closing = self.current_step()?;
        for &FilletArcRecord {
            leaving,
            radius,
            bound_at,
        } in &self.fillet_arcs
        {
            self.fillet_carries_its_tangency(leaving, radius, ends, band)
                .map_err(|refusal| {
                    PathError::deferred(bound_at, closing, Deferral::FilletStoredForm, refusal)
                })?;
        }
        Ok(())
    }

    /// [`Self::fillets_carry_their_tangency`] for the one fillet arc
    /// leaving vertex `leaving`.
    fn fillet_carries_its_tangency(
        &self,
        leaving: usize,
        radius: T,
        ends: Ends,
        band: Band,
    ) -> Result<(), PathError<T>> {
        let n = self.verts.len();
        let stored = |i: usize| -> Result<_, PathError<T>> {
            let (start, segment) = self.stored_segment(i, None)?;
            // Every segment here is its construction's own output,
            // verified at that construction (D1), so this re-read
            // asks what validation asks of its shape and joints,
            // not its consistency.
            Ok(seg::build_constructed_seg(
                start,
                self.verts[(i + 1) % n].at,
                segment.segment(),
                band,
            ))
        };
        // A recorded index always names a segment of the chain it was
        // recorded on: `record_fillet_arc` reads `verts.len() - 1`
        // with the chain's last vertex the arc's own start, a segment
        // always follows it, and nothing removes a vertex afterwards.
        // So an index past the finished chain's segments is a broken
        // record, refused rather than skipped; within them, `stored`
        // reads only segments the chain has.
        let arc_seg = leaving
            .checked_add(1)
            .filter(|_| n >= 2 && leaving < ends.segments(n))
            .ok_or(PathError::UnderdeterminedLeg {
                site: "a recorded fillet arc outside the chain it was recorded on",
            })?;
        let turn = match self.verts[leaving].leaving.arc() {
            Some(built) => built.arc.sweep,
            None => {
                return Err(PathError::UnderdeterminedLeg {
                    site: "a recorded fillet arc whose segment is not an arc",
                });
            }
        };
        let flattened = |gate: Gate, margin: T| PathError::FilletArcFlattenedInStorage {
            turn: angle(turn),
            radius: authored_length(radius),
            arc_length: length(radius * turn.abs()),
            gate,
            margin: length(margin),
        };
        let arc = match stored(leaving)? {
            Ok(arc) => arc,
            Err(seg::ShapeIssue::Escalated(source)) => {
                return Err(PathError::stored_form(source));
            }
            // Too long a radius is refused by name where the loop is
            // validated, and where a body is swept along an open path.
            Err(seg::ShapeIssue::PastRoundingReach(_)) => return Ok(()),
            Err(seg::ShapeIssue::Degenerate { margin }) => {
                return Err(flattened(Gate::VertexSeparation, margin));
            }
            Err(seg::ShapeIssue::DegenerateTurn { margin }) => {
                return Err(flattened(Gate::FullTurnReach, margin));
            }
            Err(seg::ShapeIssue::NearFull { margin }) => {
                return Err(flattened(Gate::ArcDiameterClearance, margin));
            }
        };
        // The stored segment came back an arc, or it did not: that
        // is the discriminator between the two losses, read off the
        // classification rather than guessed from the geometry.
        let stores_an_arc = matches!(arc.kind, seg::SegKind::Arc(_));
        // Joint v is the junction between segment v − 1 and segment
        // v, so the arc's incoming joint is its own index and its
        // outgoing joint the next one — each checked only where the
        // door declared it (see the reach, above). A path's two ends
        // join nothing.
        for (joint, before) in [(leaving, true), (arc_seg % n, false)] {
            if !ends.is_joint(joint, n) || !self.tangent.contains(&joint) {
                continue;
            }
            let other = if before {
                (leaving + n - 1) % n
            } else {
                arc_seg % n
            };
            let Ok(other) = stored(other)? else { continue };
            let (prev, next) = if before {
                (&other, &arc)
            } else {
                (&arc, &other)
            };
            let reading = stored_joint(prev, next, band)?;
            match reading.class {
                // A constructed joint whose carriers are tangent is
                // the construction verified; one whose carriers are
                // the SAME is a tangent joint too (the directions
                // agree), and validation accepts it.
                seg::JointClass::Tangent | seg::JointClass::SameCarrier => {}
                seg::JointClass::Transversal if stores_an_arc => {
                    return Err(PathError::FilletCarrierBelowSceneResolution {
                        turn: angle(turn),
                        radius: authored_length(radius),
                        scale: length(reading.scale),
                        gate: reading.gate,
                        margin: length(reading.margin),
                    });
                }
                seg::JointClass::Transversal => {
                    return Err(flattened(reading.gate, reading.margin));
                }
            }
        }
        Ok(())
    }

    /// Finishes the loop once [`Core::checked`] passes it.
    fn build(self, tol: Tol) -> Result<ClosedLoop<T>, PathError<T>> {
        self.checked(Ends::Closed, tol)?;
        self.finish(tol)
    }

    /// Finishes the chain open once [`Core::checked`] passes it, its
    /// last leg arriving along `arriving`.
    ///
    /// The one tip that ends a path is a leg end with nothing bound
    /// after it, which holds no open fillet and no junction awaiting
    /// its departing leg; a core that holds either is a broken door,
    /// refused here rather than lowered without it.
    fn build_open(self, arriving: UnitVec2<T>, tol: Tol) -> Result<OpenPath<T>, PathError<T>> {
        if self.pending.is_some() {
            return Err(PathError::UnderdeterminedLeg {
                site: "a chain ended open with a fillet still open",
            });
        }
        if self.junction.is_some() {
            return Err(PathError::UnderdeterminedLeg {
                site: "a chain ended open with a junction awaiting its departing leg",
            });
        }
        self.checked(Ends::Open, tol)?;
        self.finish_open(arriving, tol)
    }

    /// Finishes the chain OPEN at its last vertex, returning it paired
    /// with the program that produced it (see [`OpenPath`]): its entry
    /// pose is the entry vertex and the direction its first leg left
    /// along, and its last leg arrives along `arriving`, its tip's.
    fn finish_open(mut self, arriving: UnitVec2<T>, tol: Tol) -> Result<OpenPath<T>, PathError<T>> {
        let heading = self.start_ang.ok_or(PathError::UnderdeterminedLeg {
            site: "a chain ended open before any leg bound its entry direction",
        })?;
        let end = self.head()?;
        let (links, joints, structure) = self.lower(Ends::Open, tol)?;
        let turn_checked = |v: &Vertex<T>| match v.leaving {
            Leaving::Curve(Curve::Arc(built)) => built.turn_checked,
            Leaving::Curve(Curve::Ellipse(_)) | Leaving::Line(_) | Leaving::Unset => false,
        };
        let links = (links.into_iter())
            .zip(self.verts.iter().map(turn_checked))
            .collect();
        let chain = PlanarChain::of(
            [heading, arriving],
            links,
            end,
            &joints,
            &self.cusps,
            &self.junctions,
            tol,
        )?;
        Ok(OpenPath {
            chain,
            program: self.program,
            structure,
        })
    }

    /// **What a chain is checked for before it leaves the door**, closed
    /// or open: every fillet arc in it re-read the way validation will
    /// ([`Core::fillets_carry_their_tangency`]), whose refusals name a
    /// fillet's own levers, then every arc read back against what was
    /// authored ([`arc_reads_back`]) and every line's stride against its
    /// own segment ([`seg::read_back_line`]). The door's output is a chain
    /// whose fillet declarations the stored form carries, whose arcs pass
    /// through their authored points and whose lines' strides reach their
    /// ends, or it is a refusal.
    fn checked(&self, ends: Ends, tol: Tol) -> Result<(), PathError<T>> {
        let pieces = self.filled(ends)?.pieces;
        self.cusps_leave_on_arcs()?;
        self.fillets_carry_their_tangency(ends, tol)?;
        let band = linear_band(tol)?;
        let closing = self.current_step()?;
        let n = self.verts.len();
        for (k, v) in self.verts.iter().enumerate().take(ends.segments(n)) {
            let start = v.at;
            if let Leaving::Curve(built) = v.leaving {
                let piece = *pieces.get(k).ok_or(disagrees(
                    "an arc segment of a finished chain no piece fills",
                ))?;
                let verb = self.program.get(piece.step).map(Step::verb).ok_or(
                    PathError::UnderdeterminedLeg {
                        site: "an arc segment named by a step the program does not hold",
                    },
                )?;
                arc_reads_back(built, start, self.verts[(k + 1) % n].at, band, piece, verb)
                    .map_err(|refusal| {
                        PathError::deferred(piece.step, closing, Deferral::ArcReadBack, refusal)
                    })?;
            }
            if let Leaving::Line(held) = v.leaving {
                seg::read_back_line(held.get(), start, self.verts[(k + 1) % n].at, band).map_err(
                    |missed| match missed {
                        Some(source) => PathError::escalated(source),
                        None => PathError::UnderdeterminedLeg {
                            site: "a stored line whose stride misses its own segment's end",
                        },
                    },
                )?;
            }
        }
        Ok(())
    }

    /// Takes the opened fillet and its chain-side bookkeeping, which
    /// are one value: the only thing left to refuse is that no fillet
    /// is open at all.
    fn take_pending(
        &mut self,
        site: &'static str,
    ) -> Result<(verbs::Pending<T>, usize), PathError<T>> {
        self.pending
            .take()
            .ok_or(PathError::OverdeterminedJunction { site })
    }

    /// Runs the resolution of the fillet bound at `bound_at`, at an
    /// arrival that closes the loop or not, filing what it refuses
    /// against that step where it is the fillet's
    /// ([`PathError::deferred`]).
    fn resolving<R>(
        &mut self,
        bound_at: usize,
        closes: bool,
        resolve: impl FnOnce(&mut Self) -> Result<R, PathError<T>>,
    ) -> Result<R, PathError<T>> {
        let arrival = self.current_step()?;
        let deferral = if closes {
            Deferral::FilletResolvedAtClose
        } else {
            Deferral::FilletResolution
        };
        resolve(self).map_err(|refusal| PathError::deferred(bound_at, arrival, deferral, refusal))
    }

    /// Resolves an opened fillet the moment its arrival side is
    /// Directed (PATHS-DESIGN §2: the r-arc tangent to both carriers is
    /// inserted at their implicit virtual corner, trimming both).
    ///
    /// The corner is the incoming ray × arrival carrier intersection
    /// (never authored); every side is anchored by a real on-path point
    /// (the ray's origin; the arrival's anchor — for the seam, the
    /// entry point), and the shared `line_line_fillet_trims` closed
    /// form is fed exactly those anchors, so its `Gate::FilletLegFit`
    /// gates ARE the anchor-fit checks (`AnchorOutsideTrimmedExtent`).
    ///
    /// `seam = true` is the `.to(Start)` resolution: the arc becomes
    /// the closing segment, the entry vertex is retrimmed to the arc's
    /// end (the entry anchor stays interior — its own fit check is the
    /// arrival-side gate), and joint 0 is declared.
    fn resolve_fillet(
        &mut self,
        arr_pos: Point2<T>,
        arr_ang: UnitVec2<T>,
        kind: ArrivalKind,
        closes: bool,
        tol: Tol,
    ) -> Result<Fitted<T>, PathError<T>> {
        // A `.to(Start)` seam RETRIMS the entry vertex, so the segment
        // leaving it must be the straight side 1 — retrimming the start
        // of an arc would slide that arc off its own carrier (LB5: a
        // mid-arc seam vertex is authored topology). Closing onto a
        // carrier and KEEPING the vertex is the arc-arrival close,
        // `fillet_arc(r, Center { c, winding, p: Start })`. Asked before
        // any geometry, as the arc-carrier path asks it: it is the step
        // order's, at every value.
        if kind == ArrivalKind::Seam {
            order::seam_fillet_retrims_a_straight_side(self.first_seg == FirstSeg::Line)?;
        }
        let (pending, bound_at) =
            self.take_pending("fillet resolution without an opened fillet")?;
        self.arrival_side(
            bound_at,
            arc_fillet::FilletSide {
                anchor: arr_pos,
                carrier: arc_fillet::SideCarrier::Ray(arr_ang),
            },
        );
        self.resolving(bound_at, closes, |core| {
            core.resolve_taken(pending, bound_at, arr_pos, arr_ang, kind, tol)
        })
    }

    /// [`Self::resolve_fillet`] once the opened fillet is taken.
    fn resolve_taken(
        &mut self,
        pending: verbs::Pending<T>,
        bound_at: usize,
        arr_pos: Point2<T>,
        arr_ang: UnitVec2<T>,
        kind: ArrivalKind,
        tol: Tol,
    ) -> Result<Fitted<T>, PathError<T>> {
        let (side, radius) = (pending.side(), pending.radius());
        let arrival = arc_fillet::ArrivalSide::Ending(arc_fillet::FilletSide {
            anchor: arr_pos,
            carrier: arc_fillet::SideCarrier::Ray(arr_ang),
        });
        let fitted = match &pending {
            verbs::Pending::Ray(ray) => {
                self.fit_lines(bound_at, &ray.side, &arrival, radius, tol)?
            }
            verbs::Pending::Arc(arc) => {
                self.fit_arcs(arc.resolver, bound_at, &side, arrival, (radius, None), tol)?
            }
        };
        self.emit_fillet_in(&fitted, &side, false)?;
        match kind {
            ArrivalKind::Seam => {
                // The fillet arc IS the closing segment; the entry vertex
                // retrims to its end and joint 0 is the constructed seam
                // tangency.
                let leaving = self.record_fillet_arc(radius, bound_at)?;
                self.set_leaving(
                    Emitted::ArcLeg(Drawn::Curve(Curve::Arc(fitted.built))),
                    fitted.t2,
                    PieceRole::Arc,
                )?;
                self.retrim_first(fitted.t2, fitted.on_its_rays)?;
                debug_assert_eq!(leaving, self.verts.len() - 1, "{PAIRED}");
            }
            ArrivalKind::Continues => {
                self.emit_fillet_arc(&fitted, Some(arrival.side().carrier), bound_at)?;
                self.bound_run_out = Some(fitted.fit_out);
            }
            ArrivalKind::EndsAtAnchor => {
                let follows = fitted.fit_out == Sign::Positive;
                self.emit_fillet_arc(&fitted, follows.then_some(arrival.side().carrier), bound_at)?;
            }
        }
        Ok(fitted)
    }

    /// **Fits a fillet of `radius` between two straight sides**, for the
    /// fillet that `step` wrote. The corner is where the two lines meet,
    /// and the trims are the shared [`line_line_fillet_trims`]'s. An
    /// arrival with no end holds neither to its point, and its turn is
    /// levered by the fillet's radius, so the point has no say in the fit.
    fn fit_lines(
        &mut self,
        step: usize,
        side: &verbs::RaySide<T>,
        arrival: &arc_fillet::ArrivalSide<T>,
        radius: T,
        tol: Tol,
    ) -> Result<Fitted<T>, PathError<T>> {
        let arc_fillet::FilletSide {
            anchor: arr_pos,
            carrier: arc_fillet::SideCarrier::Ray(arr_ang),
        } = arrival.side()
        else {
            return Err(PathError::UnderdeterminedLeg {
                site: "straight fillet fit reached with an arc arrival",
            });
        };
        let ends = matches!(arrival, arc_fillet::ArrivalSide::Ending(_));
        let band = linear_band(tol)?;
        let (origin, dir) = (side.start.anchor(), side.dir);
        let u1 = dir.get();
        let u2 = arr_ang.get();
        let w = arr_pos - origin;
        let (turn_gate, lever, lever_of) = if ends {
            let separation = w.norm_squared().sqrt();
            (
                Gate::PathCornerTurn,
                separation,
                TurnLever::AnchorSeparation,
            )
        } else {
            (Gate::PathAlongTurn, radius, TurnLever::FilletRadius)
        };
        // (1) a turn zero at tolerance admits no corner: the turn
        // margin sin φ levered by the anchor separation, or by the
        // fillet's radius where the arrival has no end, and only a turn
        // decided nonzero places the corner (`Line2::meet`).
        let incoming = geom_core::Line2 { origin, dir: u1 };
        let arriving = geom_core::Line2 {
            origin: arr_pos,
            dir: u2,
        };
        let meet = incoming
            .meet(&arriving, |cross| {
                decide(
                    turn_gate,
                    // Unsourced lever: the two anchors' separation, or the written radius, a length
                    // of the consumed path with no 2D point door (`work/lever/profile-has-no-lever-door-a-2d-crate-can-call.md`).
                    Margin::levered(cross, geom_core::Lever::unsourced(lever)),
                    band,
                )
            })
            .map_err(PathError::escalated)?;
        // (2) the corner must lie ahead of the incoming ray's origin
        // and behind the arrival side's anchor (ray parameters, meters).
        let (turn, cross, at) = match meet {
            geom_core::LineMeet::Cross { t, s, turn, det } => (turn, det, Some((t, s))),
            geom_core::LineMeet::Parallel { det } => (Sign::Zero, det, None),
        };
        let Some(((sgn, sense), (t_ray, s_arr))) = crate::sugar::turn_side::<T>(turn)
            .zip(crate::sugar::turn_sense(turn))
            .zip(at)
        else {
            return Err(PathError::NoCornerForFillet {
                reason: PathNoCornerReason::TurnWithinTolerance {
                    turn: LeveredTurn {
                        sin_turn: ratio(cross),
                        align: ratio(u1.dot(u2)),
                        lever: length(lever),
                        lever_of,
                    },
                    corner: None,
                },
                radius: authored_length(radius),
            });
        };
        // The corner is derived before the windows are read, because a
        // window refusal is ABOUT it: the sentence names the point.
        let corner = incoming.at(t_ray);
        match decide(Gate::PathCornerAdvance, Margin::of(t_ray), band) {
            Ok(Sign::Positive) => {}
            Ok(_) => {
                return Err(one_corner(
                    corner,
                    radius,
                    CornerReason::OutsideAnchors(CornerWindow::BehindIncomingRay),
                ));
            }
            Err(source) => return Err(PathError::escalated(source)),
        }
        match ends.then(|| decide(Gate::PathCornerAdvance, Margin::of(-s_arr), band)) {
            None | Some(Ok(Sign::Positive)) => {}
            Some(Ok(_)) => {
                return Err(one_corner(
                    corner,
                    radius,
                    CornerReason::OutsideAnchors(CornerWindow::BehindArrivalAnchor),
                ));
            }
            Some(Err(source)) => return Err(PathError::escalated(source)),
        }
        // (3) the shared line×line closed form, anchored: head = the
        // ray's origin, next = the arrival's anchor.
        let mut trims = line_line_fillet_trims(
            origin,
            corner,
            ends.then_some(arr_pos),
            [dir, arr_ang],
            radius,
            sgn,
            band,
        )
        .map_err(|e| {
            if let TrimRefusal::DoesNotFit { tangents, .. } = e {
                self.fit_answered(step, || {
                    program::FilletFit::Overrun(vec![program::Overrun::new(
                        corner,
                        tangents[1] + Vec2::new(-u2.y, u2.x) * (sgn * radius),
                        radius,
                        tangents,
                        sense,
                    )])
                });
            }
            map_fillet_err(e, corner, radius, exact_fit_reach(band))
        })?;
        // A straight carrier pair derives ONE corner and its
        // construction admits one candidate, so the fit signs are this
        // resolution's whole discrete content.
        (trims.fit_in, trims.fit_out) = self
            .guide
            .line_fits(trims.fit_in, trims.fit_out)
            .map_err(PathError::Structure)?;
        let arc = fillet_arc_carrier(&trims, u2, radius, sgn);
        self.fit_answered(step, || {
            program::FilletFit::Fillet(program::Carrier::Circle {
                centre: arc.center,
                radius: arc.radius,
                anchor: trims.t1,
                winding: sense,
            })
        });
        // The centre is spelled from `t2`, moved `σ·r` along the
        // arrival's left normal ([`fillet_arc_carrier`]); `t1` is the
        // corner moved back along the incoming director, and closes
        // against the centre through the registered tangency
        // ([`register_incoming_tangency`]). Each end's radial is its
        // leg's held director turned ([`crate::radial_from_tangent`]).
        let facts = match fillet_held(crate::Held::ByConstruction, trims.fit_in) {
            crate::Held::ByConstruction => crate::Facts::Registered {
                radials: [dir, arr_ang].map(|u| crate::radial_from_tangent(u, sense)),
            },
            crate::Held::ByDecision => crate::Facts::Decided,
        };
        let built = fillet_arc(arc, trims.bulge, facts).sensed(sense);
        register_incoming_tangency(&built, trims.t1, dir, sgn * radius, tol);
        Ok(Fitted {
            t1: trims.t1,
            t2: trims.t2,
            fit_in: trims.fit_in,
            fit_out: trims.fit_out,
            built,
            arc,
            on_its_rays: true,
        })
    }

    /// **G2**: emits a fillet's trimmed INCOMING run along `side`'s own
    /// carrier, and declares the joint it lands on. A run that is not
    /// drawn ([`Core::run_in_end`]) emits nothing, and the arc springs off
    /// the last vertex.
    ///
    /// `held` says that a check held an arc run's own departure to a
    /// bearing bound before it ([`BuiltArc::turn_checked`]).
    fn emit_fillet_in(
        &mut self,
        fitted: &Fitted<T>,
        side: &verbs::BoundSide<T>,
        held: bool,
    ) -> Result<(), PathError<T>> {
        let Some(end) = self.run_in_end(fitted, side)? else {
            let head = self.head()?;
            return self.not_drawn(
                PieceRole::RunIn,
                program::PieceEmission::on_side(head, side.incoming().carrier),
            );
        };
        match side {
            verbs::BoundSide::Ray(ray) => {
                let line = if fitted.on_its_rays {
                    LineFrom::Along(ray.dir)
                } else {
                    LineFrom::Chord
                };
                self.push_straight_run_in(end, line, ray)
            }
            verbs::BoundSide::Arc(arc) => self.push_arc_run_in(end, arc, held),
        }
    }

    /// A fillet's arc run in along `side`'s circle to `end`, with the
    /// joint there constructed.
    fn push_arc_run_in(
        &mut self,
        end: Point2<T>,
        side: &verbs::ArcSideRun<T>,
        held: bool,
    ) -> Result<(), PathError<T>> {
        let head = self.head()?;
        let mut arc = side_arc(
            head,
            end,
            side.centre,
            side.radius,
            side.winding,
            side.head_on_circle,
        )
        .through(side.through);
        if held {
            arc = arc.turn_checked();
        }
        let circle = arc_fillet::SideCarrier::Circle {
            centre: side.centre,
            winding: side.winding,
        };
        self.push(
            end,
            Emitted::ArcLeg(Drawn::Curve(Curve::Arc(arc))),
            PieceRole::RunIn,
        )?;
        self.construct_last(circle.tangent_at(end));
        Ok(())
    }

    /// **Where a fillet's run in ends, if it is drawn**: at its tangent
    /// point `t1` where its fit is `Positive`. On a `Zero` fit the arc
    /// springs off the incoming side's anchor, so a run in is
    /// drawn only where the chain's head trails that anchor, and it ends
    /// AT the anchor. The head trails it in two cases, and in each the
    /// run's length is decided past the band, so it is never a sub-band
    /// segment:
    ///
    /// - the side has a point of its own ahead of the tip
    ///   ([`verbs::SideStart`]): the run is the authored leg, whose own
    ///   gate decided it;
    /// - the run in trails a bound arrival, as the schedule decides
    ///   ([`schedule::Scheduled::trails`]), by a run out the pen holds as
    ///   `Positive` ([`Core::bound_run_out`]), which `Gate::FilletLegFit`
    ///   decided.
    ///
    /// # Errors
    ///
    /// [`PathError::ScheduleDisagrees`] where the schedule fills no run
    /// in next, or where it says the run in trails a bound arrival and
    /// the pen holds no run out, or the other way about.
    fn run_in_end(
        &self,
        fitted: &Fitted<T>,
        side: &verbs::BoundSide<T>,
    ) -> Result<Option<Point2<T>>, PathError<T>> {
        self.agreement()?;
        let trails = match self.due.front() {
            Some(&(schedule::Settles::Fill(piece), trails)) if piece.role == PieceRole::RunIn => {
                trails
            }
            _ => return Err(disagrees("a fillet's run in, which it does not fill next")),
        };
        let run_out = match (trails, self.bound_run_out) {
            (true, Some(run_out)) => Some(run_out),
            (false, None) => None,
            _ => {
                return Err(disagrees(
                    "a run in it and the pen disagree on trailing a bound arrival",
                ));
            }
        };
        Ok(match fitted.fit_in {
            Sign::Positive => Some(fitted.t1),
            _ => {
                let start = side.incoming().start;
                match start.ahead {
                    Some(point) => Some(point),
                    None if run_out == Some(Sign::Positive) => Some(start.tip),
                    None => None,
                }
            }
        })
    }

    /// **An arc leg from the tip, asked before its spec reads a value**:
    /// it may not leave a fillet's arrival that a binder resolved
    /// ([`order::arc_leg_leaves_no_bound_arrival`]).
    fn arc_leaves_no_bound_arrival(&self) -> Result<(), PathError<T>> {
        Ok(order::arc_leg_leaves_no_bound_arrival(
            self.bound_run_out.is_some(),
        )?)
    }

    /// A straight side's run in to `end`, with the joint there
    /// constructed — whatever leg the run departs from.
    ///
    /// A bare fillet's run is the `line` its caller names:
    /// [`LineFrom::Along`] the side's ray where the run lies along it by
    /// construction (the line×line fillet's), and otherwise its chord's
    /// mint. A fused `End`'s is an arc verb's leg, on its chord's mint as
    /// `arc_to`'s straight one is: its target is on the heading's line
    /// only to tolerance.
    fn push_straight_run_in(
        &mut self,
        end: Point2<T>,
        line: LineFrom<T>,
        side: &verbs::RaySide<T>,
    ) -> Result<(), PathError<T>> {
        let emitted = if side.is_an_arc_verbs() {
            Emitted::ArcLeg(Drawn::Line(LineFrom::Chord))
        } else {
            Emitted::Line(line)
        };
        self.push(end, emitted, PieceRole::RunIn)?;
        self.construct_last(side.dir);
        Ok(())
    }

    /// **Closes the loop on the fillet arc itself**, its arrival side's
    /// fit exact: the arc is the whole of that side, along `arrival`, and
    /// ends on the entry vertex, which a Zero fit lands it on to a
    /// decision ([`BuiltArc::decided`]). It goes through the shared
    /// record like every other fillet arc, so the close re-reads its
    /// STORED form too.
    fn close_on_fillet_arc(
        &mut self,
        fitted: &Fitted<T>,
        step: usize,
        arrival: arc_fillet::SideCarrier<T>,
    ) -> Result<(), PathError<T>> {
        let leaving = self.record_fillet_arc(fitted.arc.radius, step)?;
        self.close_leaving(
            Emitted::ArcLeg(Drawn::Curve(Curve::Arc(fitted.built.decided()))),
            PieceRole::Arc,
        )?;
        let entry = self.entry()?;
        self.not_drawn(
            PieceRole::RunOut,
            program::PieceEmission::on_side(entry, arrival),
        )?;
        debug_assert_eq!(leaving, self.verts.len() - 1, "{PAIRED}");
        Ok(())
    }

    /// **G2**: emits the fillet arc itself as a chain segment, declaring
    /// its outgoing joint when something tangent actually `follows` it
    /// on the arrival carrier (see [`ArrivalKind`]), along that carrier's
    /// tangent there.
    fn emit_fillet_arc(
        &mut self,
        fitted: &Fitted<T>,
        follows: Option<arc_fillet::SideCarrier<T>>,
        bound_at: usize,
    ) -> Result<(), PathError<T>> {
        let leaving = self.record_fillet_arc(fitted.arc.radius, bound_at)?;
        // On an arc side, a decided fit or centre leaves the arc tangent to
        // its sides only to the tolerance.
        let fillet = match fitted.built {
            arc if !fitted.on_its_rays && matches!(arc.facts, crate::Facts::Decided) => {
                arc.turn_checked()
            }
            arc => arc,
        };
        self.push(
            fitted.t2,
            Emitted::ArcLeg(Drawn::Curve(Curve::Arc(fillet))),
            PieceRole::Arc,
        )?;
        debug_assert_eq!(leaving, self.verts.len() - 2, "{PAIRED}");
        if let Some(carrier) = follows {
            self.construct_last(carrier.tangent_at(fitted.t2));
        }
        Ok(())
    }
}

// ------------------------------------------------------------------
// The path value and its binders.
// ------------------------------------------------------------------

/// A partially authored profile loop: the algebra's chain value, under
/// the lattice markers `P` (position slot) and `A` (angle slot) — see
/// the module docs for the four states and the surface vocabulary.
///
/// Values are moved through every verb (the chain is linear); closing
/// verbs consume the path and return the lowered loop ([`ClosedLoop`]), so
/// use-after-close is ill-typed. `Clone` FORKS the chain: both forks
/// are ordinary on-lattice values sharing the authored prefix, each
/// continuable and closable independently (motif exploration); every
/// lowered result still passes through the verify layer on its own —
/// forking mints no new closure door and no unverified state.
/// Repeated motifs are builder functions over the one chain
/// (`fn motif(p: PartialPath<f64, HasPos<Plain>, HasAng>) -> …`) —
/// there is no concatenation operator and no second path value.
#[derive(Clone, Debug)]
pub struct PartialPath<T: Real, P, A> {
    core: Core<T>,
    tip: Tip<T>,
    _state: PhantomData<(P, A)>,
}

impl<T: Real, P, A> PartialPath<T, P, A> {
    /// **The steps recorded so far, in program order** — the prefix of
    /// the program this chain publishes when it closes
    /// ([`ClosedLoop::program`]).
    ///
    /// Every verb records exactly one step, before the emission it
    /// brackets (`Core::record`), so the last element is the verb
    /// that was just called and its index is that verb's step number
    /// in the published program. That is what lets a caller writing a
    /// notation beside the recording address the leg it just authored
    /// without counting the ones before it.
    ///
    /// The steps only, and no structure record: a chain's structure is
    /// taken at the close, and the recording is the part of a path
    /// that is already final at every point along it.
    #[must_use]
    pub fn recorded(&self) -> &[Step<T>] {
        &self.core.program
    }
}

/// Re-wraps runtime state under new lattice markers (private: binders
/// are the only constructors).
fn in_state<T: Real, P, A>(core: Core<T>, tip: Tip<T>) -> PartialPath<T, P, A> {
    PartialPath {
        core,
        tip,
        _state: PhantomData,
    }
}

/// A directed-point tip minted by a leg end whose direction was bound
/// where it ends: the bare representation, starting afresh.
fn leg_end_tip<T: Real>(at: Point2<T>, ang: UnitVec2<T>, arm: T) -> Tip<T> {
    directed_tip(at, Incoming::fresh(ang, arm))
}

/// A directed-point tip at `at` holding `incoming`.
fn directed_tip<T: Real>(at: Point2<T>, incoming: Incoming<T>) -> Tip<T> {
    Tip {
        pos: Some(PosData {
            at,
            incoming: Some(incoming),
        }),
        ang: None,
    }
}

/// The kernel behind the table's [`start`] row: records the step, then
/// seeds the chain at `p`.
///
/// The step is the kernel's argument rather than the row's because the
/// core a row would record into does not exist until this function makes
/// it, and [`Core::record`] walks the step BEFORE any emission fills the
/// pieces its schedule names.
fn start_kernel<T: Real>(step: Step<T>, p: Point2<T>) -> PartialPath<T, HasPos<Plain>, NoAng> {
    let mut core = Core::empty();
    core.record(step);
    core.seed(p);
    in_state(
        core,
        Tip {
            pos: Some(PosData {
                at: p,
                incoming: None,
            }),
            ang: None,
        },
    )
}

/// The shared director-from-components construction (G1 constructor 5):
/// normalizes `(dx, dy)` and stores the unit ray VERBATIM — no trig
/// round-trip, so an axis-aligned or Pythagorean direction is exact
/// (`(-1, 0)` → `(-1, 0)`; `(3, 4)` → `(0.6, 0.8)`).
///
/// The norm is classified through the funnel on the linear band and
/// must be definitely positive: `(0, 0)` names no direction at all, and
/// a norm within ε_input of zero cannot be normalized without
/// amplifying its own noise into the ray. Only the RATIO of the
/// components carries meaning, so the recourse is free — scale them up.
///
/// **Finiteness before sign.** Components past [`Vec2::norm`]'s
/// ~1e154 overflow band make the norm ∞, which is maximally DEFINITE
/// to the classifier: deciding the sign first answers `Positive` and
/// the two divisions below hand back `(0, 0)`. `(1e200, 0)` returned
/// a director `(0, 0)` before this question went first
/// — a stored director naming no direction, out of a decided path.
///
/// **K consequence.** The refusal precedes the funnel, so a
/// non-finite pair contributes no `Gate::PathDirectorNorm` sample; the
/// one it used to contribute was a `+∞` margin recorded as a definite
/// `Positive`.
fn unit_from_components<T: Decide>(dx: T, dy: T, tol: Tol) -> Result<UnitVec2<T>, PathError<T>> {
    let band = linear_band(tol)?;
    // `powi(2)`, never `dx * dx`: a director's components straddle zero
    // by construction (every axis direction has a zero component), and
    // the plain product treats its factors as independent, so an
    // interval enclosure picks up a spurious negative lower bound and
    // poisons this `sqrt`. Gated by ci.yml's "interval-square powi(2)
    // allowlist".
    let norm = (dx.powi(2) + dy.powi(2)).sqrt();
    if !is_finite_length(norm) {
        return Err(PathError::NonFiniteDirection {
            dx: authored_ratio(dx),
            dy: authored_ratio(dy),
        });
    }
    match decide(Gate::PathDirectorNorm, Margin::of(norm), band) {
        Ok(Sign::Positive) => {}
        Ok(_) => {
            return Err(PathError::ZeroDirection {
                dx: authored_ratio(dx),
                dy: authored_ratio(dy),
            });
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    Ok(UnitVec2::normalized(Vec2::new(dx, dy)))
}

/// **A chord's director**: the chord's components over its length, so
/// an enclosure of the chord is an enclosure of its ray whichever way
/// it heads. An angle read off `atan2` is not: on its branch cut — a
/// chord along −x whose `y` straddles zero — the angle's enclosure is
/// the whole circle.
///
/// The length is not DECIDED here, and nothing is refused. The length
/// is the lever the junction gates ask about and the length the
/// segment's shape validation asks about, each under its own name, and
/// a chord out of the format's range is refused where its vertex is
/// validated or drawn; a band asked here would pre-empt the refusals
/// that name it (a straight leg's exact-zero chord, which no band
/// decides, is refused by [`line_stride`]).
///
/// The chord is normalized through [`Vec2::normalize`]'s exact
/// power-of-two prescale, so no finite chord overflows its squares or
/// loses them to the subnormal range, at a point scalar or in an
/// enclosure. Two chords have no length to divide by. The zero chord
/// (the authored point IS the tip) names no ray and stands in `+x` for
/// one; a component past the range (a tip that overflowed) keeps
/// `atan2`'s reading of its heading, the limit along its infinite axis.
fn chord_director<T: Real>(d: Vec2<T>) -> UnitVec2<T> {
    if !is_finite_length(d.norm_witness()) {
        // atan2: user — an angle the user states or reads
        return UnitVec2::of_angle(d.y.atan2(d.x));
    }
    if chord_is_exactly_zero(d) {
        return UnitVec2::exact_x();
    }
    UnitVec2::normalized(d)
}

/// **An arc verb's leg, read before it is stored**: its start and end
/// tangents, the arm at each (one arm for an arc, and an ellipse arc's
/// two ends have different ones), and the segment it stores.
struct ArcVerbLeg<T: Real> {
    start: UnitVec2<T>,
    /// The arm a direction bound at the tip checks `start` over
    /// ([`departure_check`]). A pended junction reads the same arm off
    /// the leg as it is stored ([`Core::set_leaving`]).
    start_arm: T,
    end: UnitVec2<T>,
    /// The arm the junction at the leg's end reads.
    arm: T,
    leaving: Drawn<T>,
}

/// Whether the chord `d` is exactly zero: the tip already at the
/// authored point, at every value. Asks no band.
fn chord_is_exactly_zero<T: Real>(d: Vec2<T>) -> bool {
    geom_core::is_exact_zero(d.norm_witness())
}

/// **A hop's stride**: the director and length of the line a
/// point-to-point verb draws along `d`, minted once
/// ([`seg::mint_stride`]) from the chord, its quotient's unit the
/// chord's ray ([`chord_director`]) where the chord names none. The
/// verb's junction checks read its director, and the segment records it
/// where it starts at the hop's origin, so validation mints nothing for
/// the hop.
///
/// # Errors
///
/// [`PathError::Escalated`] where the hop lies along an axis and which
/// way is undecided over the box.
fn hop_stride<T: Decide>(d: Vec2<T>) -> Result<Stride<T>, PathError<T>> {
    let minted = if !is_finite_length(d.norm_witness()) || chord_is_exactly_zero(d) {
        // A chord that names no direction: its ray stands in, beside the
        // chord's length, for the junction gate to refuse.
        seg::mint_stride_with(d, || Stride::new(chord_director(d), UnitVec2::chord(d).1))
    } else {
        seg::mint_stride(d)
    };
    minted.map_err(|unsigned| PathError::escalated(unsigned.source))
}

/// **A straight leg's stride**: its hop's ([`hop_stride`]).
///
/// # Errors
///
/// [`PathError::NonpositiveLeg`] where the chord is exactly zero (the
/// tip already at the target): no leg is drawn, and the stand-in ray
/// [`chord_director`] gives such a chord is no direction a junction,
/// a seam or a following `.tangent()` may read. The leg's length is
/// otherwise decided by the lever gates and validation, so no band is
/// asked here. [`hop_stride`]'s.
fn line_stride<T: Decide>(d: Vec2<T>, target: StraightTarget) -> Result<Stride<T>, PathError<T>> {
    if chord_is_exactly_zero(d) {
        return Err(PathError::NonpositiveLeg {
            length: length(T::zero()),
            target: Some(target),
        });
    }
    hop_stride(d)
}

/// The vector `v` rotated by `by` radians — the one spelling of a
/// rotation in the plane.
fn rotated<T: Real>(v: Vec2<T>, by: T) -> Vec2<T> {
    let (s, c) = by.sin_cos();
    Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}

/// The unit ray `u` turned by `by` radians.
fn turned<T: Real>(u: UnitVec2<T>, by: T) -> UnitVec2<T> {
    u.turned_by(UnitVec2::of_angle(by))
}

/// **An arc leg's tangents from its chord**: the chord's ray
/// ([`chord_director`]) turned by `∓θ/2` for the sweep `θ` — the start
/// tangent and the end tangent. A line's `θ` is zero, which leaves the
/// ray as it is.
fn chord_tangents<T: Real>(d: Vec2<T>, sweep: T) -> (UnitVec2<T>, UnitVec2<T>) {
    let c = chord_director(d);
    let half = sweep / T::from_f64(2.0);
    (turned(c, -half), turned(c, half))
}

/// The kernel behind the table's circle row: the lowered loop (the
/// row supplies the one-step program).
fn circle_kernel<T: Decide>(
    center: Point2<T>,
    radius: T,
    tol: Tol,
) -> Result<ConstructedChain<T>, PathError<T>> {
    let band = linear_band(tol)?;
    match decide(Gate::PathCircleRadius, Margin::of(radius), band) {
        Ok(Sign::Positive) => {}
        Ok(_) => {
            return Err(PathError::NonpositiveCircleRadius {
                radius: authored_length(radius),
            });
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    // One vertex per piece the role list admits a `circle`: the table
    // is typed at `CIRCLE_PIECES`, so the two cannot disagree. Each
    // half turns through 4·atan(1).
    let half = T::from_f64(4.0) * T::one().atan();
    let radials: [UnitVec2<T>; crate::structure::CIRCLE_PIECES as usize] =
        [UnitVec2::exact_x(), UnitVec2::exact_x_sensed(ArcSweep::Cw)];
    let vertices: [Point2<T>; crate::structure::CIRCLE_PIECES as usize] = [
        Point2::new(center.x + radius, center.y),
        Point2::new(center.x - radius, center.y),
    ];
    let on_carrier: Vec<_> = vertices
        .iter()
        .copied()
        .zip(radials.iter().copied())
        .collect();
    circle_loop(
        &on_carrier,
        center,
        radius,
        half,
        tol,
        band,
        shape::StepForm::Circle,
    )
}

/// The kernel behind the table's split-circle row: the lowered loop
/// (the row supplies the one-step program).
fn circle_split_kernel<T: Decide>(
    center: Point2<T>,
    radius: T,
    n: usize,
    phase: T,
    tol: Tol,
) -> Result<ConstructedChain<T>, PathError<T>> {
    let band = linear_band(tol)?;
    match decide(Gate::PathCircleRadius, Margin::of(radius), band) {
        Ok(Sign::Positive) => {}
        Ok(_) => {
            return Err(PathError::NonpositiveCircleRadius {
                radius: authored_length(radius),
            });
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    order::circle_split_count(n)?;
    let n_t = T::integer(n);
    let four = T::from_f64(4.0);
    let sweep = four * (T::pi() / (T::from_f64(2.0) * n_t)).tan().atan();
    let radials: Vec<UnitVec2<T>> = (0..n)
        .map(|k| UnitVec2::of_angle(phase + T::from_f64(2.0) * T::pi() * T::integer(k) / n_t))
        .collect();
    let vertices: Vec<Point2<T>> = radials
        .iter()
        .map(|r| {
            let Vec2 { x: c, y: s } = r.get();
            Point2::new(center.x + radius * c, center.y + radius * s)
        })
        .collect();
    let on_carrier: Vec<_> = vertices
        .iter()
        .copied()
        .zip(radials.iter().copied())
        .collect();
    circle_loop(
        &on_carrier,
        center,
        radius,
        sweep,
        tol,
        band,
        shape::StepForm::CircleSplit { n },
    )
}

/// The kernel behind the table's rectangle row: the lowered loop (the
/// row supplies the one-step program). Each side is gated definitely
/// positive, then the four corners are the centre less and plus the
/// half extents, counterclockwise from the lower-left one.
fn rectangle_kernel<T: Decide>(
    centre: Point2<T>,
    width: T,
    height: T,
    tol: Tol,
) -> Result<ConstructedChain<T>, PathError<T>> {
    let band = linear_band(tol)?;
    for (side, length) in [("width", width), ("height", height)] {
        match decide(Gate::PathRectangleSide, Margin::of(length), band) {
            Ok(Sign::Positive) => {}
            Ok(_) => {
                return Err(PathError::NonpositiveRectangleSide {
                    side,
                    length: authored_length(length),
                });
            }
            Err(source) => return Err(PathError::escalated(source)),
        }
    }
    let half = T::from_f64(0.5);
    let (hw, hh) = (width * half, height * half);
    let (x0, x1) = (centre.x - hw, centre.x + hw);
    let (y0, y1) = (centre.y - hh, centre.y + hh);
    let corners: [Point2<T>; crate::structure::RECTANGLE_PIECES as usize] = [
        Point2::new(x0, y0),
        Point2::new(x1, y0),
        Point2::new(x1, y1),
        Point2::new(x0, y1),
    ];
    let strides = [
        Stride::new(UnitVec2::exact_x(), width),
        Stride::new(UnitVec2::exact_y(), height),
        Stride::new(UnitVec2::exact_x_sensed(ArcSweep::Cw), width),
        Stride::new(UnitVec2::exact_y_sensed(ArcSweep::Cw), height),
    ];
    Ok(corners
        .into_iter()
        .zip(strides)
        .map(|(p, stride)| (p, crate::ConstructedSegment::Line { stride }))
        .collect())
}

/// **The circle forms' one conversion**: the vertices on the authored
/// carrier, each with the arc on it — the authored centre, the authored
/// radius, which the door gated positive, and the same `sweep` — to the
/// next, the last closing back to the first.
///
/// **Its endpoint facts are theorems**, registered at `tol`: each
/// vertex is the centre plus the radius along a unit direction, and
/// the next is that direction rotated by `sweep` (a half turn for
/// `circle`; 2π/n, spelled 4·atan(tan(π/2n)), for `circle_split`), over
/// the reals at every value of the centre, radius and phase; each is
/// read back before the loop is stored ([`arc_reads_back`]), as the
/// piece `k` the schedule of the one step `form` names. `on_carrier` holds each
/// vertex with that unit direction, which each arc records at its two
/// ends: the centre plus the stored radius along it is the vertex as
/// the kernels built it, at every value of the radius.
fn circle_loop<T: Decide>(
    on_carrier: &[(Point2<T>, UnitVec2<T>)],
    centre: Point2<T>,
    radius: T,
    sweep: T,
    tol: Tol,
    band: Band,
    form: shape::StepForm,
) -> Result<ConstructedChain<T>, PathError<T>> {
    let n = on_carrier.len();
    let (vertices, radials): (Vec<_>, Vec<_>) = on_carrier.iter().copied().unzip();
    let arc = |k: usize| {
        BuiltArc::new(
            Arc2 {
                centre,
                radius,
                sweep,
            },
            crate::Facts::Registered {
                radials: [radials[k], radials[(k + 1) % n]],
            },
        )
        .sensed(ArcSweep::Ccw)
    };
    let pieces = crate::structure::carrier_schedule(form)?.pieces();
    if pieces.len() != n {
        return Err(disagrees(
            "a complete-loop form built other than its pieces",
        ));
    }
    for (k, &piece) in pieces.iter().enumerate() {
        arc_reads_back(
            Curve::Arc(arc(k)),
            vertices[k],
            vertices[(k + 1) % n],
            band,
            piece,
            form.verb(),
        )?;
    }
    let chain: Vec<_> = (0..n)
        .map(|k| {
            let (start, end) = (vertices[k], vertices[(k + 1) % n]);
            let arc = arc(k);
            arc.register(start, end, tol);
            (start, arc.constructed())
        })
        .collect();
    Ok(chain)
}

/// The opening of [`PathError::ArcMissesAuthoredPoint`]'s and its
/// sibling's sentences: the step, the verb, and what was built against
/// what was authored, for their `predicate`.
#[allow(clippy::too_many_arguments)]
fn read_back_sentence<T: Real>(
    f: &mut core::fmt::Formatter<'_>,
    notation: Notation,
    piece: &crate::structure::Piece,
    verb: &program::Verb,
    read: ArcRead,
    point: &Point2<T>,
    miss: &dyn core::fmt::Display,
    turn: &Told,
    authored: Option<ArcSweep>,
) -> core::fmt::Result {
    let at = told_point(point);
    let what = match read {
        ArcRead::Branch => {
            let sense = match authored {
                Some(ArcSweep::Ccw) => "a counter-clockwise turn",
                Some(ArcSweep::Cw) => "a clockwise turn",
                None => "the other turn",
            };
            return write!(
                f,
                "{piece}, {verb}, was authored as {sense} to {at} and built a turn of \
                 {turn}, the other arc between its ends",
                verb = verb.noun(),
                at = at.told_in(notation),
                turn = turn.told_in(notation)
            );
        }
        ArcRead::Start => "its start vertex",
        ArcRead::ThroughPoint => "the through-point it was authored by",
        ArcRead::Landing => "its end vertex",
    };
    write!(
        f,
        "{piece}, {verb}, built an arc {miss} off {what} {at}",
        verb = verb.noun(),
        at = at.told_in(notation)
    )
}

/// **A constructed arc, read back against what was authored**, before
/// the chain stores it ([`seg::read_back_arc`]): its start on its
/// carrier, its landing on `end`, a `Via` arc's carrier through `q`, and
/// its branch against the turn sense it was authored to, at a point
/// scalar. Every construction proves these over the reals, or holds
/// them to an inline decision; a miss read here is its arithmetic, or a
/// scene that cannot resolve the read, and refuses naming `piece`,
/// `verb` and the authored point the read was about.
fn arc_reads_back<T: Decide>(
    built: Curve<T>,
    start: Point2<T>,
    end: Point2<T>,
    band: Band,
    piece: crate::structure::Piece,
    verb: program::Verb,
) -> Result<(), PathError<T>> {
    let (read, through, sweep, authored) = match built {
        Curve::Arc(built) => (
            seg::read_back_arc(&built, start, end, band),
            built.through,
            built.arc.sweep,
            built.sense,
        ),
        Curve::Ellipse(built) => (
            seg::read_back_ellipse(&built, start, end, band),
            None,
            built.ellipse.sweep,
            Some(built.turn),
        ),
    };
    let point = |read: ArcRead| match read {
        ArcRead::Start => start,
        ArcRead::ThroughPoint | ArcRead::Branch => through.unwrap_or(end),
        ArcRead::Landing => end,
    };
    read.map_err(|issue| match issue {
        seg::ReadBackIssue::Defect(m) => PathError::ArcMissesAuthoredPoint {
            piece,
            verb,
            read: m.read,
            point: point(m.read),
            miss: length(m.miss),
            scale: length(m.scale),
            turn: angle(sweep),
            authored,
        },
        seg::ReadBackIssue::BelowSceneResolution(m) => PathError::ArcMissBelowSceneResolution {
            piece,
            verb,
            read: m.read,
            point: point(m.read),
            miss: length(m.miss),
            scale: length(m.scale),
            turn: angle(sweep),
            authored,
        },
        seg::ReadBackIssue::Escalated(source) => PathError::escalated(source),
    })
}

impl<T: Decide, A: AngMarker> PartialPath<T, NoPos, A> {
    /// The kernel behind the table's position-binding row on a fillet's
    /// arrival: resolves the fillet where its angle is bound (recording
    /// is the row's, not the kernel's).
    fn at_kernel(
        mut self,
        p: Point2<T>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<Plain>, A>, PathError<T>> {
        if let Some(Bound { dir, .. }) = self.tip.ang {
            self.core
                .resolve_fillet(p, dir, ArrivalKind::Continues, false, tol)?;
        }
        Ok(in_state(
            self.core,
            Tip {
                pos: Some(PosData {
                    at: p,
                    incoming: None,
                }),
                ang: self.tip.ang,
            },
        ))
    }
}

impl<T: Decide, P: PosMarker> PartialPath<T, P, NoAng> {
    fn director(
        mut self,
        dir: UnitVec2<T>,
        tol: Tol,
    ) -> Result<PartialPath<T, P, HasAng>, PathError<T>> {
        if let Some(pos) = &self.tip.pos {
            if let Some(inc) = &pos.incoming {
                self.core.pend_junction(inc, dir, tol)?;
            }
            let at = pos.at;
            if self.core.pending.is_some() {
                self.core
                    .resolve_fillet(at, dir, ArrivalKind::Continues, false, tol)?;
            } else if self.core.start_ang.is_none() {
                self.core.start_ang = Some(dir);
            }
        }
        self.tip.ang = Some(Bound::fresh(dir));
        Ok(in_state(self.core, self.tip))
    }
}

impl<T: Decide> PartialPath<T, HasPos<WithIncoming>, NoAng> {
    /// The direction the last leg arrives along.
    fn arriving(&self) -> Option<UnitVec2<T>> {
        Some(self.tip.pos.as_ref()?.incoming?.ang)
    }

    /// The direction the tip inherits bitwise, with the run it rides
    /// (the direction-inheriting verbs: a straight leg off it continues
    /// that run), reversed together for `.cusp()`.
    fn inherited(&self, reversed: bool) -> Option<Bound<T>> {
        let pos = self.tip.pos.as_ref()?;
        let inc = pos.incoming?;
        let run = inc.run_from(pos.at);
        Some(if reversed {
            Bound::back(inc.ang, run)
        } else {
            Bound::onward(inc.ang, run)
        })
    }

    /// The kernel behind the table's tangent-inheritance row (recording
    /// is the row's, not the kernel's).
    fn tangent_kernel(mut self) -> PartialPath<T, HasPos<WithIncoming>, HasAng> {
        self.tip.ang = self.inherited(false);
        if let Some(arriving) = self.arriving() {
            self.core.construct_last(arriving);
        }
        in_state(self.core, self.tip)
    }

    /// The kernel behind the table's cusp row (recording is the row's,
    /// not the kernel's): the tangent kernel with the ray reversed.
    /// The joint it constructs is the SAME one `.tangent()` constructs —
    /// validation verifies a constructed joint by carrier tangency,
    /// which is direction-agnostic, and reads its heading apart (a
    /// cusp), so a reverse-tangent joint needs no second kind of
    /// construction.
    fn cusp_kernel(mut self) -> PartialPath<T, HasPos<WithIncoming>, HasAng> {
        self.tip.ang = self.inherited(true);
        if let Some(arriving) = self.arriving() {
            self.core.construct_last_cusp(arriving);
        }
        in_state(self.core, self.tip)
    }

    /// The kernel behind the table's turn row (recording is the row's,
    /// not the kernel's).
    fn turn_kernel(
        mut self,
        delta: T,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, HasAng>, PathError<T>> {
        let inc = self.tip.pos.as_ref().and_then(|p| p.incoming).ok_or(
            PathError::UnderdeterminedLeg {
                site: "turn on a tip without incoming data",
            },
        )?;
        let theta = turned(inc.ang, delta);
        self.core.pend_junction(&inc, theta, tol)?;
        self.tip.ang = Some(Bound::fresh(theta));
        Ok(in_state(self.core, self.tip))
    }
}

// ------------------------------------------------------------------
// Legs (direction-consuming, from Directed) and the fillet.
// ------------------------------------------------------------------

impl<T: Decide, F: Flavor> PartialPath<T, HasPos<F>, HasAng> {
    /// The bound tip pose (backstopped: unreachable-missing data is a
    /// typed error, never a panic).
    fn dep(&self) -> Result<(Point2<T>, UnitVec2<T>), PathError<T>> {
        let pos = self.tip.pos.as_ref().ok_or(PathError::UnderdeterminedLeg {
            site: "directed tip without a position",
        })?;
        let ang = self.tip.ang.ok_or(PathError::UnderdeterminedLeg {
            site: "directed tip without an angle",
        })?;
        Ok((pos.at, ang.dir))
    }

    /// The run a straight leg off the bound tip pose ([`Self::dep`])
    /// rides: the one its direction inherited (`.tangent()`,
    /// `.cusp()`), or one begun here, where its direction was bound.
    fn ridden(&self, (at, dir): (Point2<T>, UnitVec2<T>)) -> Run<T> {
        (self.tip.ang).map_or(Run::bound(at, dir), |bound| bound.run_at(at))
    }

    /// **The straight leg along the bound direction, to an authored
    /// point**: [`line_kernel`](Self::line_kernel)'s leg with its extent
    /// given as a point, which is checked to be on the ray
    /// ([`directed::Run::lands_on_ray`]). The joint it leaves is the one
    /// the director made: constructed (`.tangent()`, `.cusp()`), or a
    /// corner, read over the leg once it is stored.
    ///
    /// The emitted vertex is the authored target, never its projection:
    /// snapping to the ray would move an authored point.
    fn line_along_to_point(
        mut self,
        target: Point2<T>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        let (at, dir) = self.dep()?;
        let run = self.ridden((at, dir));
        run.lands_on_ray(at, target, StraightTarget::Point, tol)?;
        let tip = emit_straight_leg(&mut self.core, target, dir, run, LineFrom::Chord)?;
        Ok(in_state(self.core, tip))
    }

    /// **The same leg closing at [`Start`]**, checked against the bound
    /// ray as any target is. It mints no vertex: `Start` is the entry
    /// vertex, which the loop already carries.
    ///
    /// The seam is classified with the bound direction, while the
    /// segment runs from the head to the entry. Both ends lie within the
    /// band's zero of the run's line, so the two directions differ by at
    /// most `2ε/arm`. That can push a seam at the band's edge into
    /// escalation. It cannot turn one definite verdict into the other
    /// while K > 3, since that crosses the band's whole width,
    /// `(K − 1)·ε`; at an admitted K ≤ 3
    /// ([`geom_core::tolerance::K_FLOOR`]) it can.
    ///
    /// The declared arrival ([`Start::arrives_tangent`]) and a declared
    /// departure are independent facts: the one says the seam's joint is
    /// smooth, the other the joint this leg leaves.
    fn line_along_to_start(
        mut self,
        seam: SeamArrival,
        tol: Tol,
    ) -> Result<ClosedLoop<T>, PathError<T>> {
        let start_pos = self.core.entry_target()?;
        // With nothing drawn, the tip is the entry at every value: the
        // seam's want of a first leg is the refusal, not the length.
        order::seam_reads_a_first_leg(self.core.drawn())?;
        let start_ang = self.core.start_ang.ok_or(PathError::UnderdeterminedLeg {
            site: "close before the entry direction is bound",
        })?;
        let (at, dir) = self.dep()?;
        let run = self.ridden((at, dir));
        run.lands_on_ray(at, start_pos, StraightTarget::Start, tol)?;
        let held = self.core.head_stride(LineFrom::Chord, start_pos)?;
        seam_joint(
            &mut self.core,
            seam,
            &Incoming::fresh(dir, held.get().length()),
            start_ang,
            tol,
        )?;
        self.core
            .close_leaving(Emitted::Line(LineFrom::Held(held)), PieceRole::Leg)?;
        self.core.build(tol)
    }

    /// The kernel behind the table's straight-leg row (recording is the
    /// row's, not the kernel's).
    fn line_kernel(
        mut self,
        len: T,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        let (at, ang) = self.dep()?;
        let run = self.ridden((at, ang));
        let band = linear_band(tol)?;
        match decide(Gate::PathLegLength, Margin::of(len), band) {
            Ok(Sign::Positive) => {}
            Ok(_) => {
                return Err(PathError::NonpositiveLeg {
                    length: authored_length(len),
                    target: None,
                });
            }
            Err(source) => return Err(PathError::escalated(source)),
        }
        let stride = Stride::new(ang, len);
        let line = LineFrom::Pen(stride);
        let tip = emit_straight_leg(&mut self.core, stride.end_from(at), ang, run, line)?;
        Ok(in_state(self.core, tip))
    }

    /// **The straight leg along the bound direction, to a written
    /// coordinate** ([`Step::LineToCoordinate`]):
    /// [`line_kernel`](Self::line_kernel)'s leg with its extent given as
    /// one coordinate of its end, `len = gap / rate` for the gap from the
    /// departure and the heading's rate across it ([`run_to_coordinate`]).
    ///
    /// **The end keeps the coordinate that was written**, and the other is
    /// the stride's. So the next step leaves from the number the author
    /// wrote, whatever rounding the departure came with.
    fn line_to_coordinate(
        mut self,
        axis: CoordinateAxis,
        to: T,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        self.core.record(Step::LineToCoordinate { axis, at: to });
        let (at, ang) = self.dep()?;
        let run = self.ridden((at, ang));
        let (gap, rate) = (
            to - axis.of([at.x, at.y]),
            axis.of([ang.get().x, ang.get().y]),
        );
        let len = run_to_coordinate((axis, to), gap, rate, tol)?;
        let stride = Stride::new(ang, len);
        let end = axis.written(stride.end_from(at), to);
        let tip = emit_straight_leg(&mut self.core, end, ang, run, LineFrom::Pen(stride))?;
        Ok(in_state(self.core, tip))
    }

    /// The kernel behind the table's corner-fillet row (recording is the
    /// row's, not the kernel's).
    fn fillet_kernel(
        mut self,
        radius: T,
        tol: Tol,
    ) -> Result<PartialPath<T, NoPos, NoAng>, PathError<T>> {
        let (at, ang) = self.dep()?;
        let side = verbs::RaySide {
            start: verbs::SideStart::at_tip(at),
            dir: ang,
        };
        family::open_ray(&mut self.core, side, radius, tol)?;
        Ok(in_state(
            self.core,
            Tip {
                pos: None,
                ang: None,
            },
        ))
    }

    /// [`tangent_arc_geom`] from the bound tip.
    fn tangent_arc_geom(&self, p: Point2<T>, tol: Tol) -> Result<TangentArcGeom<T>, PathError<T>> {
        self.core.arc_leaves_no_bound_arrival()?;
        let (at, ang) = self.dep()?;
        tangent_arc_geom(at, ang, p, tol)
    }

    fn arc_end_at_point(
        mut self,
        p: Point2<T>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        let g = self.tangent_arc_geom(p, tol)?;
        let (leaving, arm) = self.core.tangent_leg(&g, p)?;
        self.core
            .push(p, Emitted::ArcLeg(leaving), PieceRole::Leg)?;
        Ok(in_state(self.core, leg_end_tip(p, g.end_ang, arm)))
    }

    /// The tangent-arc seam. The arc is constructed from the DEPARTURE
    /// as it always was; `seam` [`SeamArrival::Checked`]
    /// ([`Start::arrives_tangent`]) says the ARRIVAL is G1 by intent,
    /// which inverts the seam junction's
    /// verdict and constructs joint 0 tangent, which validation
    /// verifies. One end constructs, the other
    /// is checked — nothing is overdetermined, and a shape no circular
    /// arc can serve refuses with the seam fillet named.
    fn arc_end_at_start(
        mut self,
        seam: SeamArrival,
        tol: Tol,
    ) -> Result<ClosedLoop<T>, PathError<T>> {
        let start_pos = self.core.entry_target()?;
        let start_ang = self.core.start_ang.ok_or(PathError::UnderdeterminedLeg {
            site: "close before the entry direction is bound",
        })?;
        let g = self.tangent_arc_geom(start_pos, tol)?;
        let (leaving, arm) = self.core.tangent_leg(&g, start_pos)?;
        seam_joint(
            &mut self.core,
            seam,
            &Incoming::fresh(g.end_ang, arm),
            start_ang,
            tol,
        )?;
        self.core
            .close_leaving(Emitted::ArcLeg(leaving), PieceRole::Leg)?;
        self.core.build(tol)
    }
}

// ------------------------------------------------------------------
// A self-aiming leg from any tip with a position: from a point its own
// data bind the departure, and from a directed tip they are checked
// against the one bound (PATHS-DESIGN §2 "Legs").
// ------------------------------------------------------------------

/// What a tip says of the leg about to leave it, for a leg whose own data
/// fix its start tangent.
#[derive(Clone, Copy)]
enum Departs<T: Real> {
    /// From a point: the leg binds the direction it leaves along.
    Free(Point2<T>),
    /// From a directed tip: the leg leaves along this direction, and its
    /// own is checked against it.
    Bound(Point2<T>, BoundDeparture<T>),
}

/// **The direction a leg is held to leave along**, with what bound it and,
/// where that is the leg before it, that leg's arm.
#[derive(Clone, Copy)]
struct BoundDeparture<T: Real> {
    dir: UnitVec2<T>,
    by: DirectionBoundBy,
    /// The arm of the leg that `dir` is the bearing of: `None` where the
    /// author wrote the direction.
    arriving_arm: Option<T>,
}

impl<T: Real> Departs<T> {
    /// Where the leg leaves from.
    fn at(self) -> Point2<T> {
        match self {
            Self::Free(at) | Self::Bound(at, _) => at,
        }
    }

    /// **The start and end tangents of a leg lowered to a line** whose own
    /// direction is `own`: it leaves along that, and arrives along the
    /// direction it is held to leave along where one is bound, as a
    /// `line_to` off it does ([`PartialPath::line_along_to_point`]), and
    /// otherwise along its own.
    fn straight(self, own: UnitVec2<T>) -> (UnitVec2<T>, UnitVec2<T>) {
        match self {
            Self::Free(_) => (own, own),
            Self::Bound(_, bound) => (own, bound.dir),
        }
    }

    /// An arc whose own data fix its departure, as it leaves here: checked
    /// against a bound direction ([`BuiltArc::turn_checked`]).
    fn arc(self, built: BuiltArc<T>) -> BuiltArc<T> {
        match self {
            Self::Free(_) => built,
            Self::Bound(..) => built.turn_checked(),
        }
    }
}

impl<T: Decide, F: Flavor, A> PartialPath<T, HasPos<F>, A> {
    fn tip_pos(&self) -> Result<&PosData<T>, PathError<T>> {
        self.tip.pos.as_ref().ok_or(PathError::UnderdeterminedLeg {
            site: "a tip without a position",
        })
    }

    /// This tip's [`Departs`].
    fn departs(&self) -> Result<Departs<T>, PathError<T>> {
        let pos = self.tip_pos()?;
        let Some(bound) = self.tip.ang else {
            return Ok(Departs::Free(pos.at));
        };
        let arriving_arm = match bound.by {
            DirectionBoundBy::Author => None,
            DirectionBoundBy::Tangent | DirectionBoundBy::Cusp => Some(
                pos.incoming
                    .ok_or(PathError::UnderdeterminedLeg {
                        site: "a declared joint on a tip without incoming data",
                    })?
                    .arm,
            ),
        };
        Ok(Departs::Bound(
            pos.at,
            BoundDeparture {
                dir: bound.dir,
                by: bound.by,
                arriving_arm,
            },
        ))
    }

    /// The order refusals of a self-aiming arc leg, ahead of any its
    /// spec's geometry raises: it leaves neither a fillet's open arrival
    /// nor a bound one ([`order::arc_leg_leaves_no_open_fillet`],
    /// [`order::arc_leg_leaves_no_bound_arrival`]).
    fn self_aiming_leg_may_leave(&self, site: &'static str) -> Result<(), PathError<T>> {
        order::arc_leg_leaves_no_open_fillet(self.core.pending.is_some(), site)?;
        self.core.arc_leaves_no_bound_arrival()
    }

    /// **The tip `leg` leaves as a point's leg does.** From a point it is
    /// this one, whose junction the leg's kernel reads. From a directed
    /// tip the leg's start tangent is checked against the bound direction
    /// first ([`departure_check`]), and the joint is the one the director
    /// made: declared smooth or a cusp, or a corner read as it was bound.
    /// So the kernel has no junction left to read there.
    ///
    /// It reads the leg's tangent and arm alone, so any leg whose data fix
    /// its departure can take it.
    fn leaving_as_bound(
        self,
        departs: Departs<T>,
        leg: &ArcVerbLeg<T>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<F>, NoAng>, PathError<T>> {
        let Self { core, mut tip, .. } = self;
        if let Departs::Bound(at, bound) = departs {
            departure_check(bound, leg.start, leg.start_arm, tol)?;
            tip = Tip {
                pos: Some(PosData { at, incoming: None }),
                ang: None,
            };
        }
        Ok(in_state(core, tip))
    }
}

/// **A self-aiming leg's departure against the direction bound at its
/// tip**: `leaves`, the leg's own start tangent, must be `bound`'s, as an
/// angle over an arm. A zero turn is what the author said, and a definite
/// one is authored data that disagree.
///
/// Where the direction is the bearing of the leg before (`.tangent()`,
/// `.cusp()`), the angle between them is the joint's own turn, and is read
/// over the lesser of the two legs' arms, as [`junction_check`],
/// [`seam_arrival_check`] and validation ([`seg::joint_tangency`]) read it:
/// what is accepted here as smooth is smooth to validation, and what is
/// refused draws as a corner with the declaration left out. A direction
/// that the author wrote is no leg's, and the angle to it is read over the
/// leg's own arm.
fn departure_check<T: Decide>(
    bound: BoundDeparture<T>,
    leaves: UnitVec2<T>,
    leaving_arm: T,
    tol: Tol,
) -> Result<(), PathError<T>> {
    let band = linear_band(tol)?;
    let arm = match bound.arriving_arm {
        Some(arriving) => arriving.min(leaving_arm),
        None => leaving_arm,
    };
    let (dir, leaves) = (bound.dir.get(), leaves.get());
    let (turn, margin) = seg::junction_turn(
        Gate::PathDepartureTurn,
        dir,
        leaves,
        arm,
        seg::TurnSense::Signed,
        band,
    )
    .map_err(PathError::escalated)?;
    let (margin, arm_told) = (length(margin), length(arm));
    if turn.sign != Sign::Zero {
        return Err(PathError::DepartureOffDirection {
            margin,
            arm: arm_told,
            by: bound.by,
        });
    }
    if seg::junction_reverses(dir, leaves, arm, band).map_err(PathError::escalated)? {
        return Err(PathError::JunctionCusp {
            margin,
            arm: arm_told,
            bound: Some(bound.by),
        });
    }
    Ok(())
}

// ------------------------------------------------------------------
// Point-state verbs (sugar tier: one call each, expands to core).
// ------------------------------------------------------------------

impl<T: Decide, F: Flavor> PartialPath<T, HasPos<F>, NoAng> {
    fn line_to_point(
        mut self,
        p: Point2<T>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        let pos = self.tip_pos()?;
        let at = pos.at;
        let hop = line_stride(p - at, StraightTarget::Point)?;
        let gamma = hop.director();
        if self.core.pending.is_some() {
            self.core
                .resolve_fillet(at, gamma, ArrivalKind::Continues, false, tol)?;
        } else {
            if let Some(inc) = self.tip_pos()?.incoming {
                self.core.pend_junction(&inc, gamma, tol)?;
            }
            if self.core.start_ang.is_none() {
                self.core.start_ang = Some(gamma);
            }
        }
        let held = self.core.head_stride(LineFrom::Pen(hop), p)?;
        self.core
            .push(p, Emitted::Line(LineFrom::Held(held)), PieceRole::Leg)?;
        Ok(in_state(
            self.core,
            leg_end_tip(p, gamma, held.get().length()),
        ))
    }

    /// The sharp straight seam. `seam` is what the TARGET said
    /// ([`seam_joint`]): declared ([`Start::arrives_tangent`]), a zero
    /// turn is what the author said and closes; undeclared, a zero turn
    /// refuses.
    ///
    /// The DEPARTURE junction is classified identically either way: the
    /// arrival declaration says nothing about it.
    fn line_to_start(mut self, seam: SeamArrival, tol: Tol) -> Result<ClosedLoop<T>, PathError<T>> {
        let start_pos = self.core.entry_target()?;
        let at = self.tip_pos()?.at;
        if self.core.pending.is_none() {
            // With nothing drawn, the tip is the entry at every value: the
            // seam's want of a first leg is the refusal, not the length.
            order::seam_reads_a_first_leg(self.core.drawn())?;
        }
        let hop = line_stride(start_pos - at, StraightTarget::Start)?;
        let gamma = hop.director();
        if self.core.pending.is_some() {
            self.core
                .resolve_fillet(at, gamma, ArrivalKind::Continues, true, tol)?;
        } else if let Some(inc) = self.tip_pos()?.incoming {
            self.core.pend_junction(&inc, gamma, tol)?;
        }
        let start_ang = *self.core.start_ang.get_or_insert(gamma);
        let held = self.core.head_stride(LineFrom::Pen(hop), start_pos)?;
        seam_joint(
            &mut self.core,
            seam,
            &Incoming::fresh(gamma, held.get().length()),
            start_ang,
            tol,
        )?;
        self.core
            .close_leaving(Emitted::Line(LineFrom::Held(held)), PieceRole::Leg)?;
        self.core.build(tol)
    }
}

// The arc modes that fix their own departure, one kernel each at every
// tip.
impl<T: Decide, F: Flavor, A> PartialPath<T, HasPos<F>, A> {
    /// The chord length, gated definitely positive: every arc leg spans
    /// a chord, and a closed carrier is [`circle`]'s business (PQ4).
    fn arc_chord(&self, end: Point2<T>, tol: Tol) -> Result<T, PathError<T>> {
        let at = self.tip_pos()?.at;
        let band = linear_band(tol)?;
        let chord = (end - at).norm_squared().sqrt();
        match decide(Gate::PathArcChord, Margin::of(chord), band) {
            Ok(Sign::Positive) => Ok(chord),
            Ok(_) => Err(PathError::DegenerateArcChord {
                chord: length(chord),
            }),
            Err(source) => Err(PathError::escalated(source)),
        }
    }

    /// The `Via` mode's arc: the collinear gate (the through-point's
    /// signed perpendicular offset from the chord LINE, meters — zero
    /// for on-chord and beyond-the-end alike, which is why one refusal
    /// covers the class), then the mode's one conversion, [`via_arc`].
    pub(super) fn arc_via(
        &self,
        via: Point2<T>,
        end: Point2<T>,
        tol: Tol,
    ) -> Result<Option<BuiltArc<T>>, PathError<T>> {
        let at = self.tip_pos()?.at;
        // The chord decided nonzero, so the line through it has a direction.
        self.arc_chord(end, tol)?;
        let band = linear_band(tol)?;
        let offset = geom_core::Line2 {
            origin: at,
            dir: end - at,
        }
        .side(via);
        // `via` left of the chord puts the arc on the chord's left, which
        // a clockwise turn from `at` traverses.
        let sense = match decide(Gate::PathArcViaOffset, Margin::of(offset), band) {
            Ok(Sign::Zero) => {
                return Err(PathError::ArcViaCollinear {
                    offset: length(offset),
                });
            }
            Ok(Sign::Positive) => ArcSweep::Cw,
            Ok(Sign::Negative) => ArcSweep::Ccw,
            Err(source) => return Err(PathError::escalated(source)),
        };
        Ok(via_arc(at, via, end, sense))
    }

    /// The `Center` mode's arc: both radii gated definitely positive,
    /// then equidistance gated definitely ZERO (a definite mismatch
    /// refuses; an undecidable one escalates — neither is repaired),
    /// then the mode's one conversion, [`center_arc`], about the
    /// authored centre.
    pub(super) fn arc_center(
        &self,
        center: Point2<T>,
        end: Point2<T>,
        winding: ArcSweep,
        tol: Tol,
    ) -> Result<Option<BuiltArc<T>>, PathError<T>> {
        let at = self.tip_pos()?.at;
        let band = linear_band(tol)?;
        let r_tip = (at - center).norm_squared().sqrt();
        let r_end = (end - center).norm_squared().sqrt();
        for radius in [r_tip, r_end] {
            match decide(Gate::PathArcCenterRadius, Margin::of(radius), band) {
                Ok(Sign::Positive) => {}
                Ok(_) => {
                    return Err(PathError::DegenerateArcCenter {
                        radius: length(radius),
                    });
                }
                Err(source) => return Err(PathError::escalated(source)),
            }
        }
        match decide(
            Gate::PathArcCenterEquidistant,
            Margin::of(r_tip - r_end),
            band,
        ) {
            Ok(Sign::Zero) => {}
            Ok(_) => {
                return Err(PathError::ArcCenterNotEquidistant {
                    tip_radius: length(r_tip),
                    end_radius: length(r_end),
                });
            }
            Err(source) => return Err(PathError::escalated(source)),
        }
        self.arc_chord(end, tol)?;
        Ok(Some(center_arc(at, end, center, winding)))
    }

    /// The `Bulge` mode's arc: the mode's one conversion,
    /// [`crate::bulge_leg`], on the chord from the tip. The bulge is the
    /// authored datum, so its turn is the bulge's own sign as a literal
    /// ([`seg::turn_of_bulge`]). What is decided here is the chord and
    /// that sign: whether a bulge is too flat to be an arc is the gates'
    /// downstream of the stored leg.
    ///
    /// # Errors
    ///
    /// A bulge whose sign does not read as a literal names no one arc,
    /// and the leg stores nothing for it. Over a box that holds zero its
    /// members differ, however narrow the box: at `f64` a bulge of
    /// exactly zero is a line and any other, a part in `1e12` included,
    /// is an arc turning as its sign says. So the box escalates, on
    /// `Gate::PathArcBulge` read as a proof's inequality
    /// ([`geom_core::k_stats::prove`], the exact-order band: a bulge is a
    /// ratio, and its sign is what is asked, not its size against a
    /// length). An enclosure that band itself reads as zero is no wider
    /// than the least positive `f64` about zero and is refused
    /// degenerate ([`PathError::DegenerateArcSpec`]). A chord that is not
    /// definitely long spans no arc and no line, and is refused first
    /// ([`Self::arc_chord`]): a joint levered by it would read any turn as
    /// smooth.
    pub(super) fn arc_bulge(
        &self,
        end: Point2<T>,
        bulge: T,
        tol: Tol,
    ) -> Result<Option<BuiltArc<T>>, PathError<T>> {
        let at = self.tip_pos()?.at;
        self.arc_chord(end, tol)?;
        if crate::is_exact_zero(bulge) {
            return Ok(None);
        }
        let Some(turn) = seg::turn_of_bulge(bulge).map_err(PathError::escalated)? else {
            return Err(PathError::DegenerateArcSpec {
                value: authored_ratio(bulge),
            });
        };
        Ok(crate::bulge_leg(at, end, bulge, turn).map(BuiltArc::authored_as_bulge))
    }

    /// The leg's derived tangents, the arm its junctions read, and the
    /// segment it stores ([`ArcVerbLeg`]): an arc's tangents are
    /// [`chord_tangents`] for its stored sweep and its arm the lever on
    /// its chord; a leg lowered to a line is a hop ([`hop_stride`]), its
    /// tangents [`Departs::straight`]'s and its arm its length.
    fn arc_angles(
        departs: Departs<T>,
        target: Point2<T>,
        leg: Option<BuiltArc<T>>,
    ) -> Result<ArcVerbLeg<T>, PathError<T>> {
        let d = target - departs.at();
        Ok(match leg {
            Some(built) => {
                let (start, end) = chord_tangents(d, sweep_of(leg));
                let arm = leg_arm(carrier_of(leg), d.norm_squared().sqrt());
                ArcVerbLeg {
                    start,
                    start_arm: arm,
                    end,
                    arm,
                    leaving: Drawn::Curve(Curve::Arc(departs.arc(built))),
                }
            }
            None => {
                let hop = hop_stride(d)?;
                let (start, end) = departs.straight(hop.director());
                ArcVerbLeg {
                    start,
                    start_arm: hop.length(),
                    end,
                    arm: hop.length(),
                    leaving: Drawn::Line(LineFrom::Pen(hop)),
                }
            }
        })
    }

    /// **A curved leg whose own data fix its departure, to `p`**: the one
    /// sequence of every such verb. The tip is asked whether a leg may
    /// leave it before `leg` reads its data, and a bound direction then
    /// checks the leg ([`Self::leaving_as_bound`]).
    fn self_aiming_leg_to_point(
        self,
        p: Point2<T>,
        site: &'static str,
        leg: impl FnOnce(&Self, Departs<T>) -> Result<ArcVerbLeg<T>, PathError<T>>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        let departs = self.departs()?;
        self.self_aiming_leg_may_leave(site)?;
        let leg = leg(&self, departs)?;
        self.leaving_as_bound(departs, &leg, tol)?
            .curved_leg_to_point(p, leg, tol)
    }

    /// [`Self::self_aiming_leg_to_point`], closing at the entry, which
    /// `leg` is handed. `seam` is what the verb's target said
    /// ([`seam_joint`]).
    fn self_aiming_leg_to_start(
        self,
        (site, closer): (&'static str, order::Closer),
        seam: SeamArrival,
        leg: impl FnOnce(&Self, Departs<T>, Point2<T>) -> Result<ArcVerbLeg<T>, PathError<T>>,
        tol: Tol,
    ) -> Result<ClosedLoop<T>, PathError<T>> {
        let departs = self.departs()?;
        self.self_aiming_leg_may_leave(site)?;
        let p = self.core.start_target(closer)?;
        let leg = leg(&self, departs, p)?;
        self.leaving_as_bound(departs, &leg, tol)?
            .curved_leg_to_start(p, leg, seam, tol)
    }

    /// **An `arc_to` whose data fix its departure, to `p`**, from any
    /// tip: `arc` is its mode's kernel, from the tip to the end it is
    /// handed. A bound direction checks the leg
    /// ([`Self::leaving_as_bound`]), one lowered to a line along its
    /// chord, over its length.
    fn arc_to_point(
        self,
        p: Point2<T>,
        arc: impl FnOnce(&Self, Point2<T>) -> Result<Option<BuiltArc<T>>, PathError<T>>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        let leg = |tip: &Self, departs| Self::arc_angles(departs, p, arc(tip, p)?);
        self.self_aiming_leg_to_point(p, order::site::ARC_TO, leg, tol)
    }

    /// The same leg, closing at the entry. `seam` is what the spec's
    /// target said ([`seam_joint`]): every self-aiming mode fixes the
    /// arc's end tangent, so a declared arrival is the CHECK form — one
    /// end is authored, the other is checked.
    fn arc_to_start(
        self,
        seam: SeamArrival,
        arc: impl FnOnce(&Self, Point2<T>) -> Result<Option<BuiltArc<T>>, PathError<T>>,
        tol: Tol,
    ) -> Result<ClosedLoop<T>, PathError<T>> {
        let leg = |tip: &Self, departs, p| Self::arc_angles(departs, p, arc(tip, p)?);
        let of = (order::site::ARC_TO_START, order::Closer::Arc);
        self.self_aiming_leg_to_start(of, seam, leg, tol)
    }
}

// A curved leg from a point tip, or from one its leg was checked at.
impl<T: Decide, F: Flavor> PartialPath<T, HasPos<F>, NoAng> {
    /// The leg `read`, drawn from the tip to `p`: its junction with the
    /// arriving leg checked on its start tangent, and the tip left
    /// directed along its end tangent. Its verb has refused an open
    /// fillet.
    fn curved_leg_to_point(
        mut self,
        p: Point2<T>,
        read: ArcVerbLeg<T>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        let pos = self.tip_pos()?;
        let ArcVerbLeg {
            start: start_t,
            end: end_t,
            arm,
            leaving,
            ..
        } = read;
        let (leaving, arm) = self.core.settled(leaving, arm, p)?;
        if let Some(inc) = pos.incoming {
            self.core.pend_junction(&inc, start_t, tol)?;
        }
        if self.core.start_ang.is_none() {
            self.core.start_ang = Some(start_t);
        }
        self.core
            .push(p, Emitted::ArcLeg(leaving), PieceRole::Leg)?;
        Ok(in_state(self.core, leg_end_tip(p, end_t, arm)))
    }

    /// The leg `read`, closing at the entry `start_pos`, its seam
    /// classified as `seam` says. Its verb has refused an open fillet.
    fn curved_leg_to_start(
        mut self,
        start_pos: Point2<T>,
        read: ArcVerbLeg<T>,
        seam: SeamArrival,
        tol: Tol,
    ) -> Result<ClosedLoop<T>, PathError<T>> {
        let pos = self.tip_pos()?;
        let ArcVerbLeg {
            start: start_t,
            end: end_t,
            arm,
            leaving,
            ..
        } = read;
        let (leaving, arm) = self.core.settled(leaving, arm, start_pos)?;
        if let Some(inc) = pos.incoming {
            self.core.pend_junction(&inc, start_t, tol)?;
        }
        let start_ang = *self.core.start_ang.get_or_insert(start_t);
        seam_joint(
            &mut self.core,
            seam,
            &Incoming::fresh(end_t, arm),
            start_ang,
            tol,
        )?;
        self.core
            .close_leaving(Emitted::ArcLeg(leaving), PieceRole::Leg)?;
        self.core.build(tol)
    }
}

impl<T: Decide> PartialPath<T, NoPos, HasAng> {
    /// The kernel behind the table's far-end-anchor row (recording is
    /// the row's, not the kernel's).
    fn end_side_at(
        mut self,
        anchor: Point2<T>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        let dir = self
            .tip
            .ang
            .ok_or(PathError::UnderdeterminedLeg {
                site: "far-end anchor on a tip without a bound direction",
            })?
            .dir;
        let fitted =
            self.core
                .resolve_fillet(anchor, dir, ArrivalKind::EndsAtAnchor, false, tol)?;
        let tip = self
            .core
            .straight_run_out(&fitted, (anchor, dir), PieceRole::Leg)?;
        Ok(in_state(self.core, tip))
    }
}

impl<T: Decide> Core<T> {
    /// **A fillet's straight run out to the point its arrival ends at**,
    /// along `dir`, as the piece `role`: the tip it leaves the chain at.
    fn straight_run_out(
        &mut self,
        fitted: &Fitted<T>,
        (anchor, dir): (Point2<T>, UnitVec2<T>),
        role: PieceRole,
    ) -> Result<Tip<T>, PathError<T>> {
        if fitted.fit_out == Sign::Positive {
            let held = self.head_stride(LineFrom::Chord, anchor)?;
            self.push(anchor, Emitted::Line(LineFrom::Held(held)), role)?;
            Ok(leg_end_tip(anchor, dir, held.get().length()))
        } else {
            // Exact fit: the trim reached the anchor, so the arc IS the
            // whole side. Two consequences, both handled rather than
            // inherited. (1) No straight piece is emitted — a
            // zero-length segment is the degeneracy the fit gate exists
            // to avoid. (2) The arc's outgoing joint is NOT declared
            // (`ArrivalKind::EndsAtAnchor` suppressed it): the side ends
            // here, so the next direction is free and a declaration
            // would claim a tangency nobody constructed. (3) The side's
            // last vertex is where the arc ended: the authored anchor on
            // an arc-carrier fillet (a Zero fit lands it there), and on a
            // straight pair the tangent point `t2`, which the fit gate has
            // just classified as within ε of `anchor`.
            let head = self.head()?;
            self.not_drawn(
                role,
                program::PieceEmission::on_side(head, arc_fillet::SideCarrier::Ray(dir)),
            )?;
            Ok(leg_end_tip(head, dir, fitted.arc.radius))
        }
    }
}

impl<T: Decide> PartialPath<T, NoPos, NoAng> {
    /// The kernel behind the table's seam-close row (recording is the
    /// row's, not the kernel's).
    fn close_at_seam(mut self, tol: Tol) -> Result<ClosedLoop<T>, PathError<T>> {
        let start_pos = self.core.entry_target()?;
        let start_ang = self.core.start_ang.ok_or(PathError::UnderdeterminedLeg {
            site: "close before the entry direction is bound",
        })?;
        self.core
            .resolve_fillet(start_pos, start_ang, ArrivalKind::Seam, true, tol)?;
        self.core.build(tol)
    }
}

// ------------------------------------------------------------------
// Closure targets: ordinary verbs target either an authored point or
// Start — targeting Start IS closing, structurally.
// ------------------------------------------------------------------

impl<T: Real> sealed::Sealed for Point2<T> {}
impl<T: Real> sealed::Sealed for AtX<T> {}
impl<T: Real> sealed::Sealed for AtY<T> {}

/// **The point of the heading's ray at a written `x`**, as a
/// [`PartialPath::line_to`] target from a tip whose direction is bound.
#[derive(Clone, Copy, Debug)]
pub struct AtX<T>(pub T);

/// **The point of the heading's ray at a written `y`**, as a
/// [`PartialPath::line_to`] target from a tip whose direction is bound.
#[derive(Clone, Copy, Debug)]
pub struct AtY<T>(pub T);

impl<T: Decide, F: Flavor> sealed::StraightLeg<T> for PartialPath<T, HasPos<F>, NoAng> {
    fn leg_to_point(
        self,
        target: Point2<T>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        self.line_to_point(target, tol)
    }

    fn leg_to_start(self, seam: SeamArrival, tol: Tol) -> Result<ClosedLoop<T>, PathError<T>> {
        self.line_to_start(seam, tol)
    }
}

impl<T: Decide, F: Flavor> sealed::StraightLeg<T> for PartialPath<T, HasPos<F>, HasAng> {
    fn leg_to_point(
        self,
        target: Point2<T>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        self.line_along_to_point(target, tol)
    }

    fn leg_to_start(self, seam: SeamArrival, tol: Tol) -> Result<ClosedLoop<T>, PathError<T>> {
        self.line_along_to_start(seam, tol)
    }
}

/// A [`PartialPath::line_to`] target: an authored absolute point,
/// [`Start`], [`Start::arrives_tangent`], or one coordinate of the leg's
/// end ([`AtX`], [`AtY`]), which only a bound direction reaches. Sealed.
///
/// `A` is what the tip says of the departure: nothing ([`NoAng`]), so the
/// leg aims at the target, or a direction ([`HasAng`]), whose ray the
/// target is checked to lie on.
pub trait LineTarget<T: Decide, F: Flavor, A>: sealed::Sealed {
    /// A directed point for an interior target; the closed loop for
    /// [`Start`].
    type Out;
    #[doc(hidden)]
    fn line_from(path: PartialPath<T, HasPos<F>, A>, target: Self, tol: Tol) -> Self::Out;
}

impl<T: Decide, F: Flavor, A> LineTarget<T, F, A> for Point2<T>
where
    PartialPath<T, HasPos<F>, A>: sealed::StraightLeg<T>,
{
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn line_from(mut path: PartialPath<T, HasPos<F>, A>, target: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::LineTo(Target::Point(target)));
        sealed::StraightLeg::leg_to_point(path, target, tol)
    }
}

impl<T: Decide, F: Flavor> LineTarget<T, F, HasAng> for AtX<T> {
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn line_from(path: PartialPath<T, HasPos<F>, HasAng>, target: Self, tol: Tol) -> Self::Out {
        path.line_to_coordinate(CoordinateAxis::X, target.0, tol)
    }
}

impl<T: Decide, F: Flavor> LineTarget<T, F, HasAng> for AtY<T> {
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn line_from(path: PartialPath<T, HasPos<F>, HasAng>, target: Self, tol: Tol) -> Self::Out {
        path.line_to_coordinate(CoordinateAxis::Y, target.0, tol)
    }
}

impl<T: Decide, F: Flavor, A> LineTarget<T, F, A> for Start
where
    PartialPath<T, HasPos<F>, A>: sealed::StraightLeg<T>,
{
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn line_from(mut path: PartialPath<T, HasPos<F>, A>, _target: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::LineTo(Target::Start));
        sealed::StraightLeg::leg_to_start(path, SeamArrival::Undeclared, tol)
    }
}

impl<T: Decide, F: Flavor, A> LineTarget<T, F, A> for ArrivesTangent
where
    PartialPath<T, HasPos<F>, A>: sealed::StraightLeg<T>,
{
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn line_from(mut path: PartialPath<T, HasPos<F>, A>, _target: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::LineTo(Target::StartArriving));
        sealed::StraightLeg::leg_to_start(path, SeamArrival::Checked, tol)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// A symbolic session, and a length parameter `name` about `c` over
    /// a box validation decides.
    fn sym_param(name: &str, c: f64) -> geom_core::Sym<geom_core::Interval> {
        let h = Tol::witness().eps() / 64.0;
        geom_core::Sym::param(
            geom_core::ParamSymbol::new(test_utils::symbol_id(name)),
            geom_core::Interval::from_bounds(c - h, c + h),
        )
    }

    fn in_sym_session<R>(f: impl FnOnce() -> R) -> R {
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        geom_core::sym::with_session_rules(budget, geom_core::SymRules::shipped(), f).0
    }

    /// **The seam junction reads the first leg's arm off its stride**
    /// (`Core::first_leg_arm`): a first leg stated along `x̂` with the
    /// length `ℓ` has the arm `ℓ`, the node it was handed, where the
    /// chord between its two vertices re-rooted is `√((x0 + ℓ − x0)²)`, a
    /// different node. Red with the arm read off the two vertices again.
    #[test]
    fn the_seam_reads_the_first_legs_arm_off_its_stride() {
        type S = geom_core::Sym<geom_core::Interval>;
        in_sym_session(|| {
            let tol = Tol::witness();
            let lit = |x: f64| <S as Real>::from_f64(x);
            let len = sym_param("len", 2.0);
            let path = start(Point2::new(sym_param("x0", 0.5), lit(0.0)))
                .toward(lit(1.0), lit(0.0), tol)
                .unwrap()
                .line(len, tol)
                .unwrap();
            let arm = path.core.first_leg_arm().expect("a first leg");
            let [a, b, ..] = path.core.verts.as_slice() else {
                panic!("two vertices")
            };
            let rooted = (b.at - a.at).norm_squared().sqrt();
            assert_ne!(
                rooted.node(),
                len.node(),
                "the re-rooted chord is another node (the row's premise)"
            );
            assert_eq!(
                arm.node(),
                len.node(),
                "the seam's first-leg arm is the stated length's node"
            );
        });
    }

    /// **The door reads each stored line's stride back against its end**
    /// (`Core::checked`, `seg::read_back_line`): a triangle whose first
    /// side is handed a stride a millimetre long refuses at its close,
    /// naming the miss, and the same triangle untouched builds. No
    /// public input stores a stride beside another segment's end
    /// (`held::HeadStride::of`), so the row forges one. Red with the
    /// read-back reading nothing, or with the door not calling it.
    #[test]
    fn the_door_refuses_a_stored_line_whose_stride_misses_its_end() {
        let tol = Tol::witness();
        let draw = |forge: bool| {
            let mut path = start(Point2::new(0.0, 0.0))
                .toward(1.0, 0.0, tol)
                .unwrap()
                .line(2.0, tol)
                .unwrap();
            if forge {
                let long = Stride::new(UnitVec2::exact_x(), 2.0 + 1.0e-3);
                path.core.verts[0].leaving = Leaving::Line(held::HeadStride::forged(long));
            }
            path.line_to(Point2::new(1.0, 1.5), tol)
                .unwrap()
                .line_to(Start, tol)
        };
        assert!(draw(false).is_ok(), "the untouched triangle builds");
        let refused = draw(true).map(|_| ()).unwrap_err();
        assert!(
            matches!(
                refused,
                PathError::UnderdeterminedLeg {
                    site: "a stored line whose stride misses its own segment's end"
                }
            ),
            "the forged stride is refused at the read-back: {refused:?}"
        );
    }

    /// **A first side a line×line seam fillet retrimmed records its own
    /// director** (`Core::retrim_first`): the fillet's far point is the
    /// corner moved along that side's held director, so the side records
    /// that unit, bit for bit the one its verb stated, beside its chord
    /// read along it. The direction is off the axes, where the chord's
    /// quotient differs from the stated unit in its last bits. Red with
    /// the retrim minting the side's chord.
    #[test]
    fn a_first_side_a_seam_fillet_retrimmed_records_its_director() {
        let tol = Tol::witness();
        let bits = |u: UnitVec2<f64>| [u.get().x.to_bits(), u.get().y.to_bits()];
        let (a0, a1) = (0.3_f64, 2.1_f64);
        // A triangle whose last ray meets its first side's line at the
        // origin, one unit behind the entry, closed by a fillet at the
        // seam: its first side, at `a0`, starts at the fillet's far point
        // once retrimmed.
        let entry = Point2::new(a0.cos(), a0.sin());
        let p2 = Point2::new(
            3.0 * a0.cos() + 1.5 * a1.cos(),
            3.0 * a0.sin() + 1.5 * a1.sin(),
        );
        let home = (-p2.y).atan2(-p2.x);
        let seamed = start(entry)
            .angle(a0, tol)
            .unwrap()
            .line(2.0, tol)
            .unwrap()
            .line_to(p2, tol)
            .unwrap()
            .angle(home, tol)
            .unwrap()
            .fillet(0.25, tol)
            .unwrap()
            .to(Start, tol)
            .unwrap()
            .loop_;
        assert!(
            (seamed.vertices()[0] - entry).norm() > 1.0e-3,
            "premise: the first vertex was retrimmed: {:?}",
            seamed.vertices()
        );
        let crate::ConstructedSegment::Line { stride } = seamed.segments()[0] else {
            panic!("the first side is a line: {:?}", seamed.segments())
        };
        assert_eq!(
            bits(stride.director()),
            bits(UnitVec2::of_angle(a0)),
            "the retrimmed first side records the unit its verb stated"
        );
    }

    /// **A tangent arc whose target lies on its departure ray is a line,
    /// and its arm is that line's stride** (`Core::tangent_leg`): from
    /// `(x0, 0)` along `x̂` to `(x1, 0)` the leg mints the axis and the
    /// signed length `x1 − x0`, and the tip's arm is that node, where the
    /// chord re-rooted, `√((x1 − x0)² + 0²)`, is another. Red with the
    /// arm read off the chord again (`leg_arm(g.carrier, g.chord)`).
    #[test]
    fn a_tangent_arc_on_its_ray_reads_its_arm_off_its_stride() {
        type S = geom_core::Sym<geom_core::Interval>;
        in_sym_session(|| {
            let tol = Tol::witness();
            let lit = |x: f64| <S as Real>::from_f64(x);
            let (x0, x1) = (sym_param("x0", 0.5), sym_param("x1", 2.5));
            let path = start(Point2::new(x0, lit(0.0)))
                .toward(lit(1.0), lit(0.0), tol)
                .unwrap()
                .arc_to(
                    End {
                        p: Point2::new(x1, lit(0.0)),
                    },
                    tol,
                )
                .unwrap();
            let stride = path.core.stored_stride(0).expect("the leg is a line");
            let arm = path
                .tip
                .pos
                .as_ref()
                .and_then(|p| p.incoming)
                .expect("a leg's tip carries its incoming")
                .arm;
            let rooted = (path.core.verts[1].at - path.core.verts[0].at)
                .norm_squared()
                .sqrt();
            assert_ne!(
                rooted.node(),
                stride.length().node(),
                "the re-rooted chord is another node (the row's premise)"
            );
            assert_eq!(
                arm.node(),
                stride.length().node(),
                "the tip's arm is the line's stride length"
            );
        });
    }

    /// **A stored joint's escalation is raised at the stored-form site.**
    /// The joint read takes the stored form's levers, so an in-band joint
    /// there must not surface as the door's own escalation.
    #[test]
    fn a_stored_joint_escalates_at_the_stored_form_site() {
        let band = Band::new(1e-9, 1e-8).expect("the band forms");
        let line = |a: Point2<f64>, b: Point2<f64>| {
            seg::build_seg(a, b, crate::Segment::Line, seg::Consistency::Decide, band)
                .unwrap_or_else(|_| panic!("a unit line builds"))
        };
        let prev = line(Point2::new(0.0, 0.0), Point2::new(1.0, 0.0));
        let next = line(Point2::new(1.0, 0.0), Point2::new(2.0, 3e-9));
        match stored_joint(&prev, &next, band) {
            Err(PathError::Escalated { site, .. }) => assert_eq!(site, EscalatedAt::StoredForm),
            Err(other) => panic!("expected an escalation, got {other:?}"),
            Ok(_) => panic!("a joint 3e-9 off its chord is in the band"),
        }
    }

    /// **The cusp door's exactness guard.**
    ///
    /// [`UnitVec2::reversed`] promises the departure ray is the incoming ray
    /// NEGATED, never re-derived as `θ + π` — and that promise is the
    /// reason a declared cusp is a structural fact rather than a value
    /// coincidence. Until this row existed the promise was held by
    /// prose alone: the `θ + π` mutant passed every suite in the
    /// workspace, because every downstream check reads the junction
    /// through a TOLERANCE and the two spellings differ by ulps.
    ///
    /// A tolerance can never catch that, so the guard is at the bit
    /// level, at the door itself, and it asserts both halves:
    ///
    /// 1. the reversed ray is bit-exactly the negation, and
    /// 2. the `θ + π` spelling would NOT be — on every case here,
    ///    axis-aligned and axis-oblique alike. Both parts of (2) matter:
    ///    on an axis the mutant leaks the quantization of π into the
    ///    zero component (`sin π = 1.22e-16`), and off-axis it lands
    ///    ulps away in BOTH components because the sum `θ + π` rounds
    ///    before `sin_cos` ever sees it.
    ///
    /// This is a unit row rather than an authored-path row on purpose:
    /// `UnitVec2`'s fields are private, and the negation is exactly the fact
    /// no observable path predicate can distinguish.
    #[test]
    fn the_cusp_door_negates_the_ray_it_never_re_derives_it_from_the_angle() {
        // Unit rays: three on-axis, two oblique.
        let cases: [Vec2<f64>; 5] = [
            Vec2::new(1.0, 0.0),
            Vec2::new(0.0, 1.0),
            Vec2::new(-1.0, 0.0),
            Vec2::new(0.6, 0.8),
            Vec2::new(0.28, 0.96),
        ];
        for u in cases {
            let incoming = UnitVec2::normalized(u);
            let u = incoming.get();
            let reversed = -incoming;
            assert_eq!(
                reversed.get().x.to_bits(),
                (-u.x).to_bits(),
                "the reversed ray's x is the negated bits ({u:?})"
            );
            assert_eq!(
                reversed.get().y.to_bits(),
                (-u.y).to_bits(),
                "the reversed ray's y is the negated bits ({u:?})"
            );
            // The mutation this row exists to kill.
            let via_angle = UnitVec2::of_angle(u.y.atan2(u.x) + core::f64::consts::PI);
            assert!(
                !via_angle.get().same_bits(reversed.get()),
                "`θ + π` must NOT reproduce the negation ({u:?}) — if it does, this \
                 guard is vacuous and the door's promise is untestable here"
            );
        }
    }

    /// **Each producing door stores a unit ray**: the directions the
    /// path's doors make, each through a [`UnitVec2`] maker, read at
    /// written-down inputs.
    ///
    /// The two deciding doors are walked refusal and success: each
    /// classifies its own length through the funnel under its own name
    /// and refuses typed, and what it then stores is a ray of length
    /// one — exactly one on the cases below, which are chosen so the
    /// arithmetic is exact in binary and a "close enough" assertion
    /// cannot hide a door that stopped normalizing. The chord door
    /// decides nothing, and stores the exact unit ray on the same 3-4-5
    /// case (its other arms are the next row's). [`UnitVec2::reversed`] is
    /// unit by exact negation and is pinned by the row above;
    /// [`reflected_across`] and [`turned`] are walked last, each on an
    /// exact case and on one whose rounding leaves it an ulp off.
    #[test]
    fn each_producing_door_stores_a_unit_ray() {
        let tol = Tol::witness();
        let band = linear_band::<f64>(tol).expect("the linear band");

        // The components door refuses a length decided to zero, and
        // stores the exact unit ray otherwise (3-4-5: the quotients
        // are exact).
        assert!(
            matches!(
                unit_from_components::<f64>(0.0, 0.0, tol),
                Err(PathError::ZeroDirection { .. })
            ),
            "the components door decides its own length"
        );
        let d = unit_from_components::<f64>(3.0, 4.0, tol).expect("a real direction");
        assert_eq!((d.get().x, d.get().y), (0.6, 0.8), "the stored ray is unit");
        let c = chord_director(Vec2::new(3.0, 4.0));
        assert_eq!(
            (c.get().x, c.get().y),
            (0.6, 0.8),
            "the chord door's ray is unit"
        );

        // The arc-carrier door refuses an anchor at the centre — no
        // tangent exists there — and stores the unit tangent
        // otherwise. τ·(P−O)⟂/R with P−O = (3, 0), R = 3 is (0, 1).
        let centre = Point2::new(1.0, 2.0);
        assert!(
            matches!(
                arc_fillet::carrier_tangent::<f64>(centre, centre, ArcSweep::Ccw, band),
                Err(PathError::DegenerateArcCenter { .. })
            ),
            "the carrier door decides its own radius"
        );
        let t =
            arc_fillet::carrier_tangent::<f64>(Point2::new(4.0, 2.0), centre, ArcSweep::Ccw, band)
                .expect("a real tangent");
        assert_eq!((t.get().x, t.get().y), (0.0, 1.0), "the stored ray is unit");

        // The tangent arc's end ray: +x reflected across the chord
        // (1, 1) is +y, exactly; across (3, 4) it is unit to an ulp.
        let r = UnitVec2::exact_x().reflected_across(Vec2::new(1.0, 1.0));
        assert_eq!((r.get().x, r.get().y), (0.0, 1.0), "an exact reflection");
        let r = UnitVec2::exact_x().reflected_across(Vec2::new(3.0, 4.0));
        assert!(
            (r.get().norm() - 1.0).abs() <= 2.0 * f64::EPSILON,
            "a reflection keeps the length: {:?}",
            r.get()
        );

        // The turned ray: +x turned by zero is +x, exactly; (0.6, 0.8)
        // turned by one radian is unit to an ulp.
        let t = turned(UnitVec2::exact_x(), 0.0);
        assert_eq!((t.get().x, t.get().y), (1.0, 0.0), "an exact turn");
        let t = turned(UnitVec2::normalized(Vec2::new(0.6, 0.8)), 1.0);
        assert!(
            (t.get().norm() - 1.0).abs() <= 2.0 * f64::EPSILON,
            "a rotation keeps the length: {:?}",
            t.get()
        );
    }

    /// **The chord door divides; it decides and refuses nothing.** Its
    /// ray is exact where the quotients are (3-4-5, and an axis chord
    /// along −x, whose angle round-trip lands `1.2e-16` off the axis); a
    /// chord far below ε still names its ray, because the lever gates
    /// and the shape validation own that length; a finite chord whose
    /// length over- or underflows still divides; the zero chord stands
    /// in `+x`; and a component past the range keeps its heading.
    #[test]
    fn the_chord_director_divides_without_deciding_its_length() {
        let ray = |x: f64, y: f64| {
            let d = chord_director(Vec2::new(x, y));
            (d.get().x, d.get().y)
        };
        assert_eq!(ray(-3.0, 4.0), (-0.6, 0.8), "a 3-4-5 chord");
        assert_eq!(ray(-1.5, 0.0), (-1.0, 0.0), "an axis chord");
        assert_eq!(ray(0.0, 1e-13), (0.0, 1.0), "a sub-ε chord");
        assert_eq!(ray(0.0, 0.0), (1.0, 0.0), "the zero chord");
        assert_eq!(ray(-3e300, 4e300), (-0.6, 0.8), "an overflowed length");
        // The two doubles' true ray is (0.6000000000000000212…,
        // −0.7999999999999999840…), which rounds to these, not to −0.8.
        assert_eq!(
            ray(3e-300, -4e-300),
            (0.6, -0.799_999_999_999_999_9),
            "an underflowed length"
        );
        assert_eq!(
            ray(f64::NEG_INFINITY, 1e307).0,
            -1.0,
            "a component past the range"
        );
        let (x, y) = ray(f64::NAN, 1.0);
        assert!(x.is_nan() && y.is_nan(), "a component that is not a number");
        // The gradual-underflow band: the squares are subnormal and the
        // length is not zero, so a plain `d / |d|` is not unit there.
        let (x, y) = ray(1.134e-163, 1.683e-162);
        let truth = 1.683_f64.atan2(0.1134);
        assert!(
            ((x * x + y * y).sqrt() - 1.0).abs() <= 2.0 * f64::EPSILON
                && (y.atan2(x) - truth).abs() <= 4.0 * f64::EPSILON,
            "a chord in the subnormal band of its squares: ({x}, {y})"
        );
    }

    /// **The chord door at the interval scalar is sound, and narrow at
    /// both ends of the range.** The prescale is by an exact power of
    /// two in an enclosure too, so an overflowed or an
    /// underflowed chord's ray encloses `(−1, 0)` and is as narrow as
    /// one along −x of ordinary length; and a chord on `atan2`'s branch
    /// cut (`x < 0`, `y` straddling zero) reads a narrow ray.
    #[test]
    fn the_chord_director_encloses_a_narrow_ray_at_the_interval_scalar() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let iv = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
        let cases = [
            ("an ordinary chord", iv(-1.0, -1.0), iv(-1e-12, 1e-12)),
            ("an overflowed chord", iv(-1e300, -1e300), iv(-1e288, 1e288)),
            (
                "an underflowed chord",
                iv(-1e-200, -1e-200),
                iv(-1e-212, 1e-212),
            ),
        ];
        for (what, x, y) in cases {
            let u = chord_director(Vec2::new(x, y)).get();
            assert!(
                u.x.lo() <= -1.0 && -1.0 <= u.x.hi() && u.y.lo() <= 0.0 && 0.0 <= u.y.hi(),
                "{what}: the ray encloses (−1, 0): {u:?}"
            );
            assert!(
                u.x.hi() - u.x.lo() < 1e-11 && u.y.hi() - u.y.lo() < 1e-11,
                "{what}: and is narrow: {u:?}"
            );
        }
    }

    /// **The overflow end of both 2-D director doors.** Components
    /// past `Vec2::norm`'s ~1e154 band make the norm ∞, which is
    /// maximally DEFINITE to the classifier, and the division that
    /// follows collapses the ray to zero. Measured at the merge base,
    /// both doors reported SUCCESS:
    ///
    /// - `unit_from_components(1e200, 0.0, witness)` →
    ///   a director `(0, 0)`;
    /// - `carrier_tangent((1e200, 0), origin, Ccw, band)` →
    ///   a tangent `(-0, 0)` — a direction asserted over
    ///   a ray of nothing. This door had never been executed at the
    ///   overflow end before this row.
    ///
    /// Both now refuse [`PathError::NonFiniteDirection`], whose
    /// sentence is NOT [`PathError::ZeroDirection`]'s: the direction
    /// is not zero, and "scale the components up" is the wrong way
    /// round.
    #[test]
    fn both_director_doors_refuse_a_length_that_is_not_a_number() {
        let tol = Tol::witness();
        let band = linear_band::<f64>(tol).expect("the linear band");
        for (dx, dy) in [(1e200, 0.0), (0.0, 1e200), (1e200, 1e200), (f64::NAN, 1.0)] {
            assert!(
                matches!(
                    unit_from_components::<f64>(dx, dy, tol),
                    Err(PathError::NonFiniteDirection { .. })
                ),
                "components ({dx}, {dy})"
            );
            let got = arc_fillet::carrier_tangent(
                Point2::new(dx, dy),
                Point2::origin(),
                crate::ArcSweep::Ccw,
                band,
            );
            assert!(
                matches!(got, Err(PathError::NonFiniteDirection { .. })),
                "carrier anchor ({dx}, {dy}): {got:?}"
            );
        }
        // A finite pair still climbs: the rows above cannot be passing
        // because the doors refuse everything.
        assert!(unit_from_components::<f64>(3.0, 4.0, tol).is_ok());
        assert!(
            arc_fillet::carrier_tangent(
                Point2::new(3.0, 4.0),
                Point2::origin(),
                crate::ArcSweep::Ccw,
                band,
            )
            .is_ok()
        );
        // The sentence names the cause and a recourse that can work
        // AT BOTH DOORS, and is not the zero-direction sentence.
        let s = PathError::<f64>::NonFiniteDirection {
            dx: ratio(1e200),
            dy: ratio(0.0),
        }
        .to_string();
        assert!(s.contains("no finite length"), "{s}");
        // The arm is shared by a door whose components are SPELLED
        // (`toward`) and one whose vector is DERIVED (the arc
        // carrier's tangent). Only the ratio is read at either, so the
        // free recourse — divide the pair through — must be named
        // first; sending a `toward` caller to move geometry instead
        // would be a refusal naming the wrong recourse.
        assert!(
            s.contains("only the ratio of the components is read"),
            "{s}"
        );
        assert!(s.contains("divide them through by a common factor"), "{s}");
        assert!(s.contains(geom_core::RANGE_RECOURSE), "{s}");
        assert!(!s.contains("scaling them up costs nothing"), "{s}");
        assert_eq!(
            PathError::<f64>::NonFiniteDirection {
                dx: ratio(1e200),
                dy: ratio(0.0)
            }
            .kind(),
            PathErrorKind::NonFiniteDirection
        );
    }

    /// **The underflow end of the same two doors, which they answer
    /// DIFFERENTLY — deliberately.** Components below ~1e-162 square to
    /// zero, so the norm is exactly zero and the classifier answers
    /// `Zero` definitely at both.
    ///
    /// The arc carrier's tangent refuses
    /// [`PathError::UnderflowedDirection`]: its vector is DERIVED (the
    /// anchor's displacement from the centre), the caller does not hold
    /// those components, and its old refusal —
    /// `DegenerateArcCenter { radius: 0 }`, "the authored centre is
    /// within tolerance of an endpoint" — named a coincidence that is
    /// not there and a tolerance lever that cannot reach it.
    ///
    /// The components director does NOT, and this row is the pin on
    /// that decision rather than an omission. Its pair is SPELLED by the
    /// caller, so `ZeroDirection`'s sentence ("whose norm is within
    /// tolerance of zero") is true of it and its recourse ("scaling them
    /// up costs nothing") is already the only one that works. A second
    /// arm here would split two inputs that want the same answer. A lane
    /// adding one for symmetry breaks this row, which is the point.
    #[test]
    fn the_two_director_doors_split_at_the_underflow_end() {
        let tol = Tol::witness();
        let band = linear_band::<f64>(tol).expect("the linear band");
        for (dx, dy) in [(1e-200, 0.0), (0.0, 1e-200), (1e-200, 1e-200)] {
            // The premise: the norm flushed to zero, and the direction
            // survives in the witness the question is asked against.
            let v = Vec2::new(dx, dy);
            assert_eq!(v.norm_squared().sqrt(), 0.0, "({dx}, {dy})");
            assert_ne!(v.norm_witness(), 0.0, "({dx}, {dy})");

            let got = arc_fillet::carrier_tangent(
                Point2::new(dx, dy),
                Point2::origin(),
                crate::ArcSweep::Ccw,
                band,
            );
            assert!(
                matches!(got, Err(PathError::UnderflowedDirection { .. })),
                "carrier anchor ({dx}, {dy}): {got:?}"
            );
            assert!(
                matches!(
                    unit_from_components::<f64>(dx, dy, tol),
                    Err(PathError::ZeroDirection { .. })
                ),
                "components ({dx}, {dy}) keep the zero-direction arm"
            );
        }
        // A finite pair still climbs at both doors: the rows above
        // cannot be passing because everything refuses.
        assert!(unit_from_components::<f64>(3.0, 4.0, tol).is_ok());
        assert!(
            arc_fillet::carrier_tangent(
                Point2::new(3.0, 4.0),
                Point2::origin(),
                crate::ArcSweep::Ccw,
                band,
            )
            .is_ok()
        );
        // The sentence names the end of the format it is, and a
        // recourse that can work — not a coincidence at this tolerance.
        let s = PathError::<f64>::UnderflowedDirection {
            dx: ratio(0.0),
            dy: ratio(1e-200),
        }
        .to_string();
        assert!(s.contains("underflowed out of the format"), "{s}");
        assert!(
            s.contains("multiply them through by a common factor"),
            "{s}"
        );
        assert!(s.contains(geom_core::RANGE_RECOURSE), "{s}");
        assert!(!s.contains("within tolerance of zero"), "{s}");
        assert!(!s.contains("no finite length"), "{s}");
        // The component the format lost is RENDERED, never the zero it
        // measured to.
        assert!(s.contains("1e-200"), "{s}");
        assert_eq!(
            PathError::<f64>::UnderflowedDirection {
                dx: ratio(0.0),
                dy: ratio(1e-200)
            }
            .kind(),
            PathErrorKind::UnderflowedDirection
        );
    }

    /// **The grid has no floor, at the door.** A picometre lever and a
    /// picometre turn margin reach the sentence as picometres, never as
    /// the zero a floor would round them to.
    #[test]
    fn a_picometre_turn_margin_reaches_the_sentence_as_a_picometre() {
        let s = PathError::<f64>::JunctionTurnWithinTolerance {
            turn: LeveredTurn {
                sin_turn: ratio(0.5),
                align: ratio(0.75),
                lever: length(3.7e-12),
                lever_of: TurnLever::ShorterLeg,
            },
        }
        .to_string();
        assert!(
            s.contains("sin φ = 0.5 (cos φ = 0.75) over the shorter leg's arm of 3.7e-12 m"),
            "{s}"
        );
        let cusp = PathError::<f64>::JunctionCusp {
            bound: None,
            margin: length(-4e-11),
            arm: length(1.0),
        }
        .to_string();
        assert!(cusp.contains("turn margin -4e-11 m on a 1 m arm"), "{cusp}");
    }

    /// **A carrier clause carries no arithmetic noise, and neither does
    /// the corner sentence it is interpolated into**, whose setback and
    /// extent are told in their true order.
    #[test]
    fn a_subtracted_carrier_radius_reaches_the_sentence_shortened() {
        let radius = 0.017_f64 - 0.009_f64;
        let angular_margin = 0.0135_f64 - 0.01_f64;
        // The premise: these are the noisy values, not the exact ones.
        assert_ne!(radius, 0.008_f64);
        assert_ne!(angular_margin, 0.0035_f64);

        let carrier = FilletLegCarrier::Arc {
            radius: length(radius),
            angular_margin: angle(angular_margin),
        };
        assert_eq!(
            carrier.to_string(),
            "circular (carrier radius 0.008 m, angular margin 0.0035 rad)"
        );
        let leg =
            |carrier, setback: f64, available: f64| LegFit::new(carrier, setback, available, 5e-10);
        let said = |legs| {
            CornerRefusal {
                at: Point2::new(0.25_f64, 0.1 + 0.2),
                reason: CornerReason::AnchorOutsideTrimmedExtent {
                    legs,
                    overrun: OverrunLegs::One(FilletLeg::Incoming),
                    radius_at_anchor: None,
                },
            }
            .to_string()
        };
        let s = said([
            leg(carrier, radius, angular_margin),
            leg(FilletLegCarrier::Line, radius, 1.0),
        ]);
        assert!(s.starts_with("at corner (0.25, 0.3): "), "{s}");
        assert!(s.contains("(setback 0.008 m, 0.0035 m available)"), "{s}");
        // A setback that overruns by less than the grid still reads
        // larger than the extent it overruns.
        let s = said([
            leg(FilletLegCarrier::Line, 0.4 + 2e-12, 0.4),
            leg(FilletLegCarrier::Line, radius, 1.0),
        ]);
        assert!(
            s.contains("(setback 0.400000000002 m, 0.4 m available)"),
            "{s}"
        );
    }

    /// **A lever's number lies on its fitting side, inside the window
    /// its door stated, and is short.**
    #[test]
    fn a_levers_number_lies_in_its_exact_fit_window() {
        let anchor_lever = |setback: f64, fit_reach: f64| {
            LegFit::new(FilletLegCarrier::Line, setback, 1.0, fit_reach)
                .anchor_at_least
                .told_in(Notation::CANONICAL)
                .to_string()
        };
        assert_eq!(anchor_lever(0.400_000_000_12, 5e-10), "0.4000000002 m");
        // A reach finer than the grid holds the spelling inside it.
        assert_eq!(anchor_lever(0.400_000_000_123_4, 5e-12), "0.400000000124 m");
        assert_eq!(
            radius_lever(0.15_f64, 0.15 - 3.75e-10)
                .told_in(Notation::CANONICAL)
                .to_string(),
            "0.15 m"
        );
        assert_eq!(
            radius_lever(0.361_629_480_311_458_f64, 0.361_629_480_0)
                .told_in(Notation::CANONICAL)
                .to_string(),
            "0.3616294803 m"
        );
        // A radius window finer than the grid holds the spelling too.
        assert_eq!(
            radius_lever(0.361_629_480_311_4_f64, 0.361_629_480_311_4 - 5e-12)
                .told_in(Notation::CANONICAL)
                .to_string(),
            "0.36162948031 m"
        );
    }

    /// **An arc-length leg's turn is derived, and its datum is the
    /// length.** The quotient `len / r` is told on the grid and does
    /// not come back out as a given number; the refusal about the
    /// authored datum tells the length the author wrote.
    #[test]
    fn an_arc_length_legs_turn_is_told_as_computed() {
        let band = linear_band::<f64>(Tol::witness()).expect("the linear band");
        let gates = |len: f64| {
            verbs::sweep_gates(0.1, verbs::SweepDatum::ArcLength { len, r: 0.1 }, band)
                .expect_err("the leg is refused")
        };
        let PathError::ArcSweepNotShortOfFullTurn { angle } = gates(0.7) else {
            panic!("seven radians is past a full turn");
        };
        assert_ne!(0.7_f64 / 0.1, 7.0, "the premise: the quotient is noisy");
        assert_eq!(angle.as_given(), None, "len / r is derived, not authored");
        assert_eq!(angle.told_in(Notation::CANONICAL).to_string(), "7 rad");
        let PathError::DegenerateArcSpec { value } = gates(0.0) else {
            panic!("a zero length names no arc");
        };
        assert_eq!(value.as_given(), Some(0.0));
        assert_eq!(value.told_in(Notation::CANONICAL).to_string(), "0 m");
        // A sweep angle is the author's own.
        let Err(PathError::ArcSweepNotShortOfFullTurn { angle }) =
            verbs::sweep_gates(0.1, verbs::SweepDatum::Angle(7.0_f64), band)
        else {
            panic!("seven radians is past a full turn");
        };
        assert_eq!(angle.as_given(), Some(7.0));
    }

    /// **Two radii the kernel tells apart are not printed alike.**
    #[test]
    fn a_hundred_metre_refusal_does_not_print_its_two_radii_alike() {
        let s = PathError::<f64>::ArcCenterNotEquidistant {
            tip_radius: length(100.0),
            end_radius: length(100.000_000_01),
        }
        .to_string();
        assert!(
            s.contains("|tip - centre| = 100 m, |end - centre| = 100.00000001 m"),
            "{s}"
        );
        // Below the grid they still read apart, and in their order.
        let s = PathError::<f64>::ArcCenterNotEquidistant {
            tip_radius: length(100.0),
            end_radius: length(100.0_f64.next_up()),
        }
        .to_string();
        assert!(
            s.contains("|tip - centre| = 100 m, |end - centre| = 100.00000000000001 m"),
            "{s}"
        );
    }

    /// **The tangent arc's and the centre arc's sweeps against a
    /// 60-digit oracle**: one JSON line per case — the tip `a`, the
    /// director's components, the target `b`, and the arc [`tangent_arc`]
    /// stores at `f64` and at `Interval`; then, keyed `C`, the ends, the
    /// centre, [`crate::bulge_from_center`] and the [`center_sweep`] a
    /// `Center` leg stores from it, at both scalars — over
    /// turns from 1e-12 to 2π − 1e-12 in both windings, at scales 1e-6 to
    /// 1e6. `scripts/oracles/tangent_arc_sweep_mpmath.py` re-derives
    /// each sweep from the dumped inputs and checks the `f64` error, the
    /// stored arc's miss of `b`, and the enclosure. Run:
    /// `cargo nextest run -p profile --lib --run-ignored only
    /// dump_tangent_arcs_for_the_mpmath_oracle --no-capture | sed -n
    /// 's/^TADUMP //p' > /tmp/ta.jsonl`, then
    /// `python3 scripts/oracles/tangent_arc_sweep_mpmath.py /tmp/ta.jsonl`.
    #[test]
    #[ignore = "an oracle dump; run command in the docs"]
    #[allow(clippy::print_stdout)]
    fn dump_tangent_arcs_for_the_mpmath_oracle() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let tau = core::f64::consts::TAU;
        let mut turns: Vec<f64> = (0..=24)
            .map(|k| 10f64.powf(-12.0 + 0.5 * f64::from(k)))
            .collect();
        turns.retain(|&t| t < core::f64::consts::PI);
        let near_full: Vec<f64> = turns.iter().map(|&g| tau - g).collect();
        turns.extend(near_full);
        turns.push(core::f64::consts::PI);
        let directors = [(1.0, 0.0), (3.0, -4.0), (1.234, -0.567)];
        for &(cx, cy) in &directors {
            for scale in [1e-6, 1e-4, 1e-2, 1.0, 1e2, 1e4, 1e6] {
                for at in [
                    Point2::new(0.0, 0.0),
                    Point2::new(0.7 * scale, -1.3 * scale),
                ] {
                    for &theta in &turns {
                        for w in [1.0, -1.0] {
                            let n = (cx * cx + cy * cy).sqrt();
                            let (ux, uy) = (cx / n, cy / n);
                            let (s, c1) = (theta.sin(), 1.0 - theta.cos());
                            let b = Point2::new(
                                at.x + scale * (s * ux - w * c1 * uy),
                                at.y + scale * (s * uy + w * c1 * ux),
                            );
                            // The departure-line gate's floor: the
                            // smallest band of any gated ε row.
                            let unit = UnitVec2::normalized(Vec2::new(cx, cy));
                            let u = unit.get();
                            if u.perp_dot(b - at).abs() <= 1e-11 {
                                continue;
                            }
                            let side = ArcSweep::of_constant(u.perp_dot(b - at));
                            let f = tangent_arc(at, unit, b, side).arc;
                            let lift = Interval::from_f64;
                            let (ci, cj) = (lift(cx), lift(cy));
                            let i = tangent_arc(
                                Point2::new(lift(at.x), lift(at.y)),
                                UnitVec2::normalized(Vec2::new(ci, cj)),
                                Point2::new(lift(b.x), lift(b.y)),
                                side,
                            )
                            .arc;
                            println!(
                                "TADUMP {{\"a\":[{:e},{:e}],\"c\":[{:e},{:e}],\"b\":[{:e},{:e}],\
                                 \"turn\":{:e},\"w\":{w},\"f\":[{:e},{:e},{:e},{:e}],\
                                 \"i\":[{:e},{:e},{:e},{:e}]}}",
                                at.x,
                                at.y,
                                cx,
                                cy,
                                b.x,
                                b.y,
                                theta,
                                f.centre.x,
                                f.centre.y,
                                f.radius,
                                f.sweep,
                                i.sweep.lo(),
                                i.sweep.hi(),
                                i.radius.lo(),
                                i.radius.hi(),
                            );
                        }
                    }
                }
            }
        }
        // The arc about a known centre: ends on a carrier of radius
        // `scale` about `c`, turning `theta` in either sense — its
        // quarter-tangent `bulge_from_center`, the `Center` leg's, and
        // the sweep `center_sweep` stores from it.
        for scale in [1e-6, 1e-4, 1e-2, 1.0, 1e2, 1e4, 1e6, 1.37e7] {
            for c in [
                Point2::new(0.0, 0.0),
                Point2::new(0.7 * scale, -1.3 * scale),
            ] {
                for &theta in &turns {
                    for w in [1.0, -1.0] {
                        let start = 0.4;
                        let on = |t: f64| Point2::new(c.x + scale * t.cos(), c.y + scale * t.sin());
                        let (a, b) = (on(start), on(start + w * theta));
                        let winding = if w > 0.0 { ArcSweep::Ccw } else { ArcSweep::Cw };
                        let x = crate::bulge_from_center(a, b, c, winding);
                        let f = center_sweep(a, b, c, a.distance(c), winding);
                        let lift = |p: Point2<f64>| {
                            Point2::new(Interval::from_f64(p.x), Interval::from_f64(p.y))
                        };
                        let (ia, ib, ic) = (lift(a), lift(b), lift(c));
                        let xi = crate::bulge_from_center(ia, ib, ic, winding);
                        let i = center_sweep(ia, ib, ic, (ia - ic).norm(), winding);
                        println!(
                            "TADUMP {{\"k\":\"C\",\"a\":[{:e},{:e}],\"o\":[{:e},{:e}],\"b\":[{:e},{:e}],\
                             \"turn\":{:e},\"w\":{w},\"f\":{:e},\"i\":[{:e},{:e}],\"x\":{:e},\
                             \"xi\":[{:e},{:e}]}}",
                            a.x,
                            a.y,
                            c.x,
                            c.y,
                            b.x,
                            b.y,
                            theta,
                            f,
                            i.lo(),
                            i.hi(),
                            x,
                            xi.lo(),
                            xi.hi(),
                        );
                    }
                }
            }
        }
    }
}

/// **What a stored fillet arc can carry of the tangency the door
/// computed** — the measurement behind the door's own stored-form
/// check, over four decades of corner turn at whatever ε the run
/// commits.
///
/// A fillet arc is stored as its carrier and sweep between two
/// vertices. Its sagitta, `L·b/2 = r(1 − cos(θ/2))` with `b` the
/// sweep's quarter-tangent, is the margin `Gate::SegmentStraightness`
/// classifies, so a fillet whose turn is small enough that
/// `r·θ²/8 ≤ ε` is stored as a segment the validator reads as a
/// **line**: the carrier the door computed is not in the stored form at
/// all. The door's own carrier, by contrast, is tangent to both legs to
/// within a few ulps at every turn — which is what
/// [`the_door_computes_its_tangency_to_the_ulp`] asserts and what
/// decides that the door, not the classifier, is the side that has to
/// ask before it emits.
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
mod fillet_stored_form {
    use super::*;
    use crate::path::verbs::Center;
    use crate::seg::{self, JointClass, Seg, SegIssue, SegKind};
    use crate::sugar::ArcSweep;
    use crate::{ConstructedProfile, SketchPlane};
    use geom_core::Arc2;

    /// The fillet radius every corner below is rounded with.
    const R: f64 = 0.2;

    /// The arrival leg's carrier. The door's fillet arc is tangent to it
    /// at `t2`, so the carrier's unit tangent there plus the turn sense
    /// reconstructs the centre the door computed — `fillet_arc_carrier`'s
    /// `t2 + n̂·σr`, read from the stored end point.
    #[derive(Clone, Copy)]
    enum Arrival {
        Ray(Vec2<f64>),
        Circle { c: Point2<f64>, ccw: bool },
    }

    impl Arrival {
        /// The direction of travel along the carrier at `p`.
        fn tangent_at(self, p: Point2<f64>) -> Vec2<f64> {
            match self {
                Arrival::Ray(u) => u,
                Arrival::Circle { c, ccw } => {
                    let radial = p - c;
                    let t = Vec2::new(-radial.y, radial.x) / radial.norm_squared().sqrt();
                    if ccw { t } else { -t }
                }
            }
        }
    }

    /// One corner of the sweep: the door that rounds it, the arrival
    /// carrier its fillet arc ends tangent to, and a name for the table.
    struct Corner {
        name: &'static str,
        build: fn(f64) -> Result<ConstructedLoop<f64>, PathError<f64>>,
        arrival: fn(f64) -> Arrival,
    }

    /// The same segment, re-carried onto the circle (`centre`,
    /// `radius`) — the carrier the DOOR computed, in place of the
    /// stored one. Everything else about the segment
    /// is kept, so [`seg::joint_tangency`] classifies the door's carrier
    /// through exactly the arms it classifies the stored one through:
    /// the measurement is a substitution, not a second expression. The
    /// door's carrier turns as `turn`, the side the door put its centre
    /// on; a segment stored as a line keeps no sweep, and is carried
    /// with none.
    fn on_the_doors_carrier(
        arc: &Seg<f64>,
        centre: Point2<f64>,
        radius: f64,
        turn: ArcSweep,
    ) -> Seg<f64> {
        let toward_apex = (arc.a.lerp(arc.b, 0.5) - centre).normalize();
        let apex = centre + toward_apex * radius;
        let sweep = match &arc.kind {
            SegKind::Arc(g) => g.arc.sweep,
            SegKind::Line => 0.0,
            SegKind::Ellipse(_) => panic!("no row here draws an ellipse arc"),
        };
        Seg {
            kind: SegKind::Arc(seg::ArcGeom {
                arc: Arc2 {
                    centre,
                    radius,
                    sweep,
                },
                span: seg::ArcSpan::Chord {
                    apex,
                    span_chord: arc.a.distance(apex),
                },
                turn,
            }),
            ..*arc
        }
    }

    /// A joint's reading as one printable cell: the class, the predicate
    /// the funnel stopped at and the margin it classified — all three
    /// from [`seg::joint_tangency`], none of them re-derived here.
    fn reading(prev: &Seg<f64>, next: &Seg<f64>, band: Band) -> (String, f64) {
        match seg::joint_tangency(prev, next, Gate::PathFilletJointTurn, band) {
            Ok(j) => (
                format!(
                    "{} ({} {:e})",
                    match j.class {
                        JointClass::Tangent => "tangent",
                        JointClass::Transversal => "TRANSVERSAL",
                        JointClass::SameCarrier => "same-carrier",
                    },
                    j.gate.erased(),
                    j.margin
                ),
                j.margin,
            ),
            Err(i) => (format!("escalated ({})", i.decision().erased()), f64::NAN),
        }
    }

    fn short(s: &str) -> String {
        s.chars().take(72).collect()
    }

    /// The stored fillet arc of a door-built loop: the segment whose two
    /// joints the door both constructed tangent.
    fn fillet_index(lp: &ConstructedLoop<f64>) -> Option<usize> {
        let vs = lp.vertices();
        let n = vs.len();
        let declared = lp.constructed_joints();
        (0..n).find(|&i| {
            declared.contains(&i)
                && declared.contains(&((i + 1) % n))
                && matches!(lp.segments()[i], crate::ConstructedSegment::Arc { .. })
        })
    }

    /// What the door emitted for one turn and what the validator reads
    /// back out of it: one table row, and the door's own tangency
    /// margins at both joints for the assertion above the table.
    fn row(
        lp: &ConstructedLoop<f64>,
        arrival: Arrival,
        theta: f64,
        tol: Tol,
    ) -> (String, [f64; 2]) {
        let band = match Band::linear(tol) {
            Ok(b) => b,
            Err(e) => return (format!("| {theta:e} | band: {e} |"), [0.0; 2]),
        };
        let vs = lp.vertices();
        let n = vs.len();
        let Some(s) = fillet_index(lp) else {
            return (
                format!(
                    "| {theta:e} | no joint-declared arc: n = {n}, declared = {:?}, segments = {:?} |",
                    lp.constructed_joints(),
                    lp.segments()
                ),
                [0.0; 2],
            );
        };
        let built: Vec<Result<Seg<f64>, SegIssue<f64>>> = (0..n)
            .map(|i| {
                seg::build_seg(
                    vs[i],
                    vs[(i + 1) % n],
                    lp.segments()[i].segment(),
                    seg::Consistency::Decide,
                    band,
                )
            })
            .collect();
        let validates =
            match ConstructedProfile::new(SketchPlane::xy(), vec![lp.clone()]).validate(tol) {
                Ok(_) => "ok".to_string(),
                Err(e) => format!("REFUSED: {}", short(&e.to_string())),
            };
        // The stored sweep's quarter tangent: the sagitta's lever, as
        // validation reads it.
        let bulge = match lp.segments()[s] {
            crate::ConstructedSegment::Arc { arc, .. } => arc.quarter_tan(),
            crate::ConstructedSegment::Line { .. } => 0.0,
            crate::ConstructedSegment::Ellipse { .. } => panic!("no row here is an ellipse arc"),
        };
        let chord = vs[s].distance(vs[(s + 1) % n]);
        let head = format!(
            "| {theta:e} | {:e} | {chord:e} | {bulge:e} | {:e} |",
            R * theta,
            (chord * bulge * 0.5).abs()
        );
        let (prev, next) = ((s + n - 1) % n, (s + 1) % n);
        let (Ok(arc), Ok(p), Ok(nx)) = (&built[s], &built[prev], &built[next]) else {
            let tag = |r: &Result<Seg<f64>, SegIssue<f64>>| match r {
                Ok(Seg {
                    kind: SegKind::Line,
                    ..
                }) => "line".to_string(),
                Ok(_) => "arc".to_string(),
                Err(e) => format!("refused: {}", e.decision()),
            };
            return (
                format!(
                    "{head} prev {}, fillet {}, next {} | - | - | - | - | - | - | - | - | built | \
                     {validates} |",
                    tag(&built[prev]),
                    tag(&built[s]),
                    tag(&built[next])
                ),
                [0.0; 2],
            );
        };
        let t2 = arc.b;
        let u2 = arrival.tangent_at(t2);
        let turn = if bulge >= 0.0 {
            ArcSweep::Ccw
        } else {
            ArcSweep::Cw
        };
        let door_centre = t2 + Vec2::new(-u2.y, u2.x) * (R * turn.sign::<f64>());
        let carried = on_the_doors_carrier(arc, door_centre, R, turn);
        let (door_in, m_door_in) = reading(p, &carried, band);
        let (door_out, m_door_out) = reading(&carried, nx, band);
        let (joint_in, _) = reading(p, arc, band);
        let (joint_out, _) = reading(arc, nx, band);
        let (d_centre, d_radius, kind) = match &arc.kind {
            SegKind::Arc(g) => (
                format!("{:e}", g.arc.centre.distance(door_centre)),
                format!("{:e}", (g.arc.radius - R).abs()),
                "arc",
            ),
            SegKind::Line => ("stored as a line".to_string(), "-".to_string(), "line"),
            SegKind::Ellipse(_) => panic!("no row here draws an ellipse arc"),
        };
        (
            format!(
                "{head} {kind} | {d_centre} | {d_radius} | {joint_in} | {joint_out} | \
                 {door_in} | {door_out} | built | {validates} |"
            ),
            [m_door_in, m_door_out],
        )
    }

    /// The item's line × line bend: the incoming ray runs east from the
    /// origin, the corner sits at (4, 0), the arrival leaves it at
    /// `theta`, anchored three units along.
    fn line_line(theta: f64) -> Result<ConstructedLoop<f64>, PathError<f64>> {
        let anchor = Point2::new(4.0 + 3.0 * theta.cos(), 3.0 * theta.sin());
        start(Point2::new(0.0, 0.0))
            .angle(0.0, Tol::witness())?
            .fillet(R, Tol::witness())?
            .at(anchor, Tol::witness())?
            .angle(theta, Tol::witness())?
            .line(1.0, Tol::witness())?
            .line_to(Start, Tol::witness())
            .map(|c| c.loop_)
    }

    /// The line × arc corner's arrival circle: radius 2, counterclockwise
    /// tangent (cos θ, sin θ) at the corner (4, 0).
    fn line_arc_centre(theta: f64) -> Point2<f64> {
        Point2::new(4.0 - 2.0 * theta.sin(), 2.0 * theta.cos())
    }

    /// A line × arc corner turning by `theta`: the east ray from the
    /// origin meets that circle at (4, 0) and the fillet closes along it.
    fn line_arc(theta: f64) -> Result<ConstructedLoop<f64>, PathError<f64>> {
        let c = line_arc_centre(theta);
        let from = c + Vec2::new(2.0 * theta.cos(), 2.0 * theta.sin());
        start(from)
            .line_to(Point2::new(0.0, 0.0), Tol::witness())?
            .toward(1.0, 0.0, Tol::witness())?
            .fillet_arc(
                R,
                Center {
                    c,
                    winding: ArcSweep::Ccw,
                    p: Start,
                },
                Tol::witness(),
            )
            .map(|c| c.loop_)
    }

    /// An arc × arc corner turning by `theta`: two radius-2 circles about
    /// (−θ, 0) and (θ, 0) cross at (0, √(4 − θ²)), where their tangents
    /// are an angle θ apart — the vesica of the arc × arc fixtures, with
    /// its corner opened out to a shallow turn.
    fn arc_arc(theta: f64) -> Result<ConstructedLoop<f64>, PathError<f64>> {
        Open.arc_fillet_arc(
            Center {
                c: Point2::new(-theta, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(2.0 - theta, 0.0),
            },
            R,
            Center {
                c: Point2::new(theta, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(theta - 2.0, 0.0),
            },
            Tol::witness(),
        )?
        .line_to(Start, Tol::witness())
        .map(|c| c.loop_)
    }

    fn corners() -> [Corner; 3] {
        [
            Corner {
                name: "line x line",
                build: line_line,
                arrival: |t| Arrival::Ray(Vec2::new(t.cos(), t.sin())),
            },
            Corner {
                name: "line x arc",
                build: line_arc,
                arrival: |t| Arrival::Circle {
                    c: line_arc_centre(t),
                    ccw: true,
                },
            },
            Corner {
                name: "arc x arc",
                build: arc_arc,
                arrival: |t| Arrival::Circle {
                    c: Point2::new(t, 0.0),
                    ccw: true,
                },
            },
        ]
    }

    /// The swept turns: `c·10^k`, `c ∈ {1, 2, 5}`, `k ∈ {−9 … −2}`.
    fn turns() -> impl Iterator<Item = f64> {
        (-9i32..=-2).flat_map(|k| [1.0, 2.0, 5.0].map(|c| c * 10f64.powi(k)))
    }

    /// **The door computes the tangency exactly; the stored form is what
    /// loses it.** At every turn the door builds, the carrier the door
    /// computed — radius `r`, centred `r` off the arrival carrier at the
    /// arc's end — turns from both legs by a few ulps, levered by the
    /// joint's arm, whatever the stored segment reads back as. The table
    /// this prints (`--nocapture`) is the per-decade measurement: the
    /// stored kind, the two carrier errors, the margins both sides
    /// decide on, and both verdicts.
    #[test]
    fn the_door_computes_its_tangency_to_the_ulp() {
        let tol = Tol::witness();
        // What the sweep MEASURES, with stated headroom rather than a
        // round number well above it: the largest door-carrier margin
        // anywhere in these three tables at any of the three epsilon
        // rows is 8.9e-15, a heading rounded by an ulp or two and
        // levered by the corners' 4 m legs, and this pins 4.4e-14 —
        // five times the measured worst case. A pin an order of
        // magnitude looser would pass a door whose carrier had stopped
        // being exact.
        let ulps = 200.0 * f64::EPSILON;
        for corner in corners() {
            println!(
                "\n### {}   eps = {:e}  K = {}  band = ({:e}, {:e})  r = {R}",
                corner.name,
                tol.eps(),
                tol.k(),
                tol.eps(),
                tol.eps() * tol.k()
            );
            println!(
                "| turn | r*turn | chord | bulge | sagitta | stored kind | |dcentre| | |dradius| \
                 | joint in | joint out | door in | door out | door | validate |"
            );
            println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
            for theta in turns() {
                match (corner.build)(theta) {
                    Err(e) => println!(
                        "| {theta:e} | {:e} | - | - | - | - | - | - | - | - | - | - | \
                         REFUSED: {} | - |",
                        R * theta,
                        short(&e.to_string())
                    ),
                    Ok(lp) => {
                        let (line, door) = row(&lp, (corner.arrival)(theta), theta, tol);
                        println!("{line}");
                        for (joint, margin) in door.iter().enumerate() {
                            assert!(
                                margin.abs() <= ulps,
                                "{}, turn {theta:e}: the door's own carrier misses tangency at \
                                 joint {joint} by {margin:e}",
                                corner.name
                            );
                        }
                        // The door's promise: nothing it builds carries
                        // a constructed tangency validation refuses.
                        if let Err(e) =
                            ConstructedProfile::new(SketchPlane::xy(), vec![lp]).validate(tol)
                        {
                            assert!(
                                !matches!(e, crate::ProfileError::TangencyContradicted { .. }),
                                "{}, turn {theta:e}: the door built a loop validation refuses \
                                 for its constructed tangency: {e}",
                                corner.name
                            );
                        }
                    }
                }
            }
        }
    }
}

/// **A constructed arc is read back against what was authored, at the
/// door** ([`arc_reads_back`]). #5403's three silent misses, spelled
/// here as they stood before it: the tangent arc's, the `Center` arc's
/// and the `Via` arc's quarter-tangent through
/// [`crate::sugar::split_half_tan`]'s first arm alone,
/// `across/(len + along)`, which cancels past a half turn. Each probe
/// is #5403's: a target 2.7 m of arc short of the full turn.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod stored_arc_landing {
    use super::*;
    use crate::structure::{Piece, PieceRole};
    use crate::sugar::{ArcSweep, centre_split, split_half_tan_near};
    use core::f64::consts::{FRAC_PI_2, TAU};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Ellipse2, Interval};

    const CHORD: f64 = 2.7;

    const PIECE: Piece = Piece {
        step: 1,
        role: PieceRole::Leg,
    };

    /// The turn sense the `Via` door decides for `q` against the chord
    /// `a → b`: a `q` left of the chord is a clockwise arc.
    fn via_sense(a: Point2<f64>, q: Point2<f64>, b: Point2<f64>) -> ArcSweep {
        if (b - a).perp_dot(q - a) > 0.0 {
            ArcSweep::Cw
        } else {
            ArcSweep::Ccw
        }
    }

    /// The tangent probe: the tip at the origin heading `+x`, the target
    /// at chord 2.7 behind it on the carrier of radius `r`.
    fn tangent_probe(r: f64) -> (Point2<f64>, UnitVec2<f64>, Point2<f64>) {
        (
            Point2::new(0.0, 0.0),
            UnitVec2::exact_x(),
            Point2::new(-CHORD, CHORD * CHORD / (2.0 * r)),
        )
    }

    /// The `Center` probe: the tip at the origin, the centre at `(0, r)`,
    /// the end 2.7 m of arc short of the full counter-clockwise turn.
    fn centre_probe(r: f64) -> (Point2<f64>, Point2<f64>, Point2<f64>) {
        let centre = Point2::new(0.0, r);
        let (s, c) = (-FRAC_PI_2 + TAU - CHORD / r).sin_cos();
        (
            Point2::new(0.0, 0.0),
            centre,
            Point2::new(centre.x + r * c, centre.y + r * s),
        )
    }

    /// The `Via` probe: the carrier tangent to `+x` at the origin with
    /// radius `r`, through its top `q = (0, 2r)`, to the end 2.7 m of
    /// arc short of the full turn.
    fn via_probe(r: f64) -> (Point2<f64>, Point2<f64>, Point2<f64>) {
        let turn = TAU - CHORD / r;
        (
            Point2::new(0.0, 0.0),
            Point2::new(0.0, 2.0 * r),
            Point2::new(r * turn.sin(), r * (1.0 - turn.cos())),
        )
    }

    /// [`tangent_arc`] with the cancelling quarter-tangent.
    fn cancelling_tangent<T: Real>(a: Point2<T>, u: Vec2<T>, b: Point2<T>) -> Arc2<T> {
        let d = b - a;
        let (along, across) = (u.dot(d), u.perp_dot(d));
        let rho = d.norm_squared() / (T::from_f64(2.0) * across);
        Arc2 {
            centre: a + Vec2::new(-u.y, u.x) * rho,
            radius: rho.abs(),
            sweep: T::from_f64(4.0) * split_half_tan_near(across, along, d.norm()).atan(),
        }
    }

    /// [`center_arc`], counter-clockwise, with the cancelling
    /// quarter-tangent.
    fn cancelling_centre<T: Real>(a: Point2<T>, b: Point2<T>, centre: Point2<T>) -> Arc2<T> {
        let radius = (a - centre).norm();
        let (across, along) = centre_split(a, b, centre, T::one());
        Arc2 {
            centre,
            radius,
            sweep: T::from_f64(4.0) * split_half_tan_near(across, along, radius).atan(),
        }
    }

    /// [`via_arc`] with the cancelling quarter-tangent: lowered from its
    /// chord, so it lands on `b` whatever X is, and X moves its carrier
    /// off `q`.
    fn cancelling_via(a: Point2<f64>, q: Point2<f64>, b: Point2<f64>) -> BuiltArc<f64> {
        let (d1, d2) = (q - a, b - q);
        let x = split_half_tan_near(d1.perp_dot(d2), d1.dot(d2), d1.norm() * d2.norm());
        BuiltArc::lowered(a, b, x, ArcSweep::of_constant(x)).through(Some(q))
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The largest magnitude at which a miss is called a defect.
    fn reach() -> f64 {
        band().rounding_reach().get()
    }

    /// The probe radius at this run's ε: the first of a ladder at which
    /// the cancelling arc misses past twice the band, on a scene that
    /// resolves twice that magnitude.
    fn probe_radius(miss: impl Fn(f64) -> f64) -> f64 {
        let ladder = (4..=16).map(|k| 10f64.powf(f64::from(k) / 2.0));
        ladder
            .clone()
            .find(|&r| miss(r) > 2.0 * band().escalate() && 2.0 * r < reach())
            .unwrap_or_else(|| {
                let misses: Vec<(f64, f64)> = ladder.map(|r| (r, miss(r))).collect();
                panic!(
                    "no ladder radius gives a resolvable miss past the band ({:e}): {misses:?}",
                    band().escalate()
                )
            })
    }

    fn tangent_miss(r: f64) -> f64 {
        let (a, u, b) = tangent_probe(r);
        cancelling_tangent(a, u.get(), b).landing(a).distance(b)
    }

    fn centre_miss(r: f64) -> f64 {
        let (a, c, b) = centre_probe(r);
        cancelling_centre(a, b, c).landing(a).distance(b)
    }

    fn via_miss(r: f64) -> f64 {
        let (a, q, b) = via_probe(r);
        let arc = cancelling_via(a, q, b).arc;
        arc.off_carrier(q).abs()
    }

    fn built<T: Real>(arc: Arc2<T>) -> BuiltArc<T> {
        BuiltArc::new(arc, crate::Facts::RegisteredRadialMinted)
    }

    fn read<T: Decide>(
        arc: BuiltArc<T>,
        a: Point2<T>,
        b: Point2<T>,
        verb: program::Verb,
    ) -> Result<(), PathError<T>> {
        arc_reads_back(Curve::Arc(arc), a, b, band(), PIECE, verb)
    }

    /// **An ellipse arc is read back too**, each of its three reads: an
    /// arc drawn as authored passes, one whose end stands off the ellipse
    /// by what the door decides is none included, and one stored off its
    /// start, short of its end or the other way round is a defect.
    #[test]
    fn an_ellipse_arc_is_read_back() {
        let ellipse = Ellipse2 {
            centre: Point2::new(0.0, 0.0),
            principal: UnitVec2::of_angle(0.0),
            semi_u: 100.0,
            semi_v: 1.0,
            sweep: 2.0,
        };
        let a = ellipse.on_phase(UnitVec2::of_angle(0.4));
        let b = ellipse.on_phase(UnitVec2::of_angle(2.4));
        let read = |ellipse, a, b, turn| {
            let built = Curve::Ellipse(BuiltEllipse { ellipse, turn });
            arc_reads_back(built, a, b, band(), PIECE, program::Verb::EllipseTo)
        };
        read(ellipse, a, b, ArcSweep::Ccw).unwrap();
        // The arc ends at its end's foot, and is read against it.
        let along = ellipse.heading(ellipse.phase_at(b), ArcSweep::Cw);
        let beside = b + along.quarter_turn().get() * (2.0 * band().escalate());
        read(ellipse, a, beside, ArcSweep::Ccw).unwrap();

        let missed = |got, read, what| defect(got, read, program::Verb::EllipseTo, what);
        let gap = 1e-3;
        let start = Point2::new(a.x, a.y + gap);
        missed(
            read(ellipse, start, b, ArcSweep::Ccw),
            ArcRead::Start,
            "a start off the ellipse",
        );
        let short = Ellipse2 {
            sweep: 2.0 - gap,
            ..ellipse
        };
        missed(
            read(short, a, b, ArcSweep::Ccw),
            ArcRead::Landing,
            "an arc short of its end",
        );
        missed(
            read(ellipse, a, b, ArcSweep::Cw),
            ArcRead::Branch,
            "the other arc",
        );
    }

    /// The refusal's miss, where the read refused as a kernel defect
    /// naming `predicate`, the step and the verb.
    fn defect(
        result: Result<(), PathError<f64>>,
        predicate: ArcRead,
        verb: program::Verb,
        what: &str,
    ) -> f64 {
        match result {
            Err(PathError::ArcMissesAuthoredPoint {
                piece,
                verb: said,
                read,
                miss,
                ..
            }) => {
                assert_eq!(
                    (piece, said, read),
                    (PIECE, verb, predicate),
                    "{what}: the refusal names its step, verb and read"
                );
                geom_core::test_support::told(&miss)
            }
            other => panic!("{what}: the read-back answered {other:?}"),
        }
    }

    /// The cancelling tangent arc refuses at `f64` as a kernel defect;
    /// the door's own arc, on the same probe, passes.
    #[test]
    fn a_cancelling_tangent_arc_refuses_at_f64() {
        let r = probe_radius(tangent_miss);
        let (a, u, b) = tangent_probe(r);
        let verb = program::Verb::ArcTo;
        let miss = defect(
            read(built(cancelling_tangent(a, u.get(), b)), a, b, verb),
            ArcRead::Landing,
            verb,
            "the cancelling tangent arc",
        );
        assert_eq!(
            miss,
            tangent_miss(r),
            "the refusal reports the miss it read"
        );
        assert!(
            read(tangent_arc(a, u, b, ArcSweep::Ccw), a, b, verb).is_ok(),
            "the door's tangent arc at r = {r:e} passes"
        );
    }

    /// The cancelling `Center` arc refuses at `f64` as a kernel defect;
    /// the door's own arc about the same centre passes.
    #[test]
    fn a_cancelling_centre_arc_refuses_at_f64() {
        let r = probe_radius(centre_miss);
        let (a, c, b) = centre_probe(r);
        let verb = program::Verb::ArcTo;
        // The door's own `Center` construction (decided, wound Ccw) with
        // only its sweep spelled the cancelling way.
        let cancelling = BuiltArc {
            arc: cancelling_centre(a, b, c),
            ..center_arc(a, b, c, ArcSweep::Ccw)
        };
        assert!(
            matches!(cancelling.facts, crate::Facts::Decided),
            "premise: a decided arc"
        );
        let miss = defect(
            read(cancelling, a, b, verb),
            ArcRead::Landing,
            verb,
            "the cancelling centre arc",
        );
        let arc = cancelling.arc;
        let towards = b - arc.centre;
        let onto = arc.centre + towards * (arc.rim(a) / towards.norm());
        assert_eq!(
            miss,
            arc.landing(a).distance(onto),
            "the refusal reports the sweep's miss it read: the landing against the end vertex \
             moved onto its circle"
        );
        assert!(
            read(center_arc(a, b, c, ArcSweep::Ccw), a, b, verb).is_ok(),
            "the door's centre arc at r = {r:e} passes"
        );
    }

    /// The cancelling `Via` arc lands on its end vertex, so only its
    /// through-point read sees it: it refuses at `f64` as a kernel
    /// defect off `q`, and the door's own `Via` arc passes.
    #[test]
    fn a_cancelling_via_arc_refuses_off_its_through_point_at_f64() {
        let r = probe_radius(via_miss);
        let (a, q, b) = via_probe(r);
        let verb = program::Verb::ArcTo;
        let arc = cancelling_via(a, q, b);
        assert!(
            read(arc.through(None), a, b, verb).is_ok(),
            "premise: the cancelling Via arc at r = {r:e} lands on its end vertex"
        );
        let miss = defect(
            read(arc, a, b, verb),
            ArcRead::ThroughPoint,
            verb,
            "the cancelling Via arc",
        );
        assert_eq!(miss, via_miss(r), "the refusal reports the miss it read");
        let door = via_arc(a, q, b, via_sense(a, q, b)).unwrap();
        assert_eq!(
            door.through.map(|p| (p.x, p.y)),
            Some((q.x, q.y)),
            "the Via leg carries its q"
        );
        assert!(
            read(door, a, b, verb).is_ok(),
            "the door's Via arc at r = {r:e} passes"
        );
    }

    /// **The `Via` arc near a full turn holds its `q`**: the read-back
    /// sweep's (`tests/arc_read_back_sweep.rs`) first counterexample, an
    /// arc 4.4e-5 rad short of the full turn at R = 1.4e4 m, which sat
    /// 4.8e-8 m off its `q` while `bulge_from_via` read its turn's
    /// cross term off the two long, nearly opposed chords at `q`. The
    /// door's arc now holds `q` to 8 ulps of the read's magnitude, and
    /// the read passes wherever those 8 ulps stay under ε.
    #[test]
    fn the_sweeps_via_arc_near_a_full_turn_holds_its_through_point() {
        let (centre, r) = (
            Point2::new(1103.8818785097276, 1390.3359303537966),
            1.4351494718012413e4,
        );
        let (start, turn, through) = (5.8899133812414, -6.283141957025729, 0.6992541876608326);
        let at = |t: f64| {
            let (s, c) = t.sin_cos();
            Point2::new(centre.x + r * c, centre.y + r * s)
        };
        let (a, b, q) = (at(start), at(start + turn), at(start + through * turn));
        let door = via_arc(a, q, b, via_sense(a, q, b)).unwrap();
        let scale = door
            .arc
            .radius
            .max(seg::reach(door.arc.centre))
            .max(seg::reach(q));
        let off = door.arc.off_carrier(q).abs();
        assert!(
            off <= 8.0 * scale * f64::EPSILON,
            "the Via arc is {off:e} m off its q, past 8 ulps of {scale:e}"
        );
        let answer = read(door, a, b, program::Verb::ArcTo);
        if 8.0 * scale * f64::EPSILON <= band().zero() {
            assert!(
                answer.is_ok(),
                "the door's Via arc passes its read-back: {answer:?}"
            );
        } else {
            assert!(
                matches!(
                    answer,
                    Ok(())
                        | Err(PathError::ArcMissBelowSceneResolution { .. }
                            | PathError::Escalated { .. })
                ),
                "past the read's resolution the door's Via arc refuses only as the scene's: \
                 {answer:?}"
            );
        }
    }

    /// At `Interval` the cancelling arcs are wide, not wrong: each
    /// stored enclosure lands around the end vertex, so the read, which
    /// an exact scalar does not run, has no miss to find there.
    #[test]
    fn a_cancelling_arc_at_interval_encloses_its_end_vertex() {
        let iv = |p: Point2<f64>| Point2::new(Interval::from_f64(p.x), Interval::from_f64(p.y));
        let holds = |end: Point2<Interval>, b: Point2<f64>, what: &str| {
            for (e, t) in [(end.x, b.x), (end.y, b.y)] {
                assert!(
                    e.lo() <= t && t <= e.hi(),
                    "{what}: the landing [{:e}, {:e}] does not hold {t:e}",
                    e.lo(),
                    e.hi()
                );
            }
        };
        let verb = program::Verb::ArcTo;
        let r = probe_radius(tangent_miss);
        let (a, u, b) = tangent_probe(r);
        let (ai, bi) = (iv(a), iv(b));
        let ui = u.get().map(Interval::from_f64);
        let arc = cancelling_tangent(ai, ui, bi);
        assert!(
            read(built(arc), ai, bi, verb).is_ok(),
            "exact scalar: no read"
        );
        holds(arc.landing(ai), b, "the cancelling tangent arc");
        let r = probe_radius(centre_miss);
        let (a, c, b) = centre_probe(r);
        let (ai, bi) = (iv(a), iv(b));
        let arc = cancelling_centre(ai, bi, iv(c));
        assert!(
            read(built(arc), ai, bi, verb).is_ok(),
            "exact scalar: no read"
        );
        holds(arc.landing(ai), b, "the cancelling centre arc");
    }

    /// A miss the scene cannot tell from its own rounding still
    /// refuses, as the scene-resolution sibling, naming its step, read
    /// and recourse: the door's tangent arc on a carrier at four times
    /// the rounding reach, read against an end vertex moved 1.5·Kε off it.
    /// The cancelling arcs are read inside the reach and
    /// refuse as defects ([`a_cancelling_tangent_arc_refuses_at_f64`]),
    /// so the two together pin which side of the gate each answer is
    /// on.
    #[test]
    fn a_miss_the_scene_cannot_resolve_refuses_as_the_scene_resolution_sibling() {
        let r = 4.0 * reach();
        let (a, u, b) = tangent_probe(r);
        let arc = tangent_arc(a, u, b, ArcSweep::Ccw).arc;
        let verb = program::Verb::ArcTo;
        let off = Point2::new(b.x, b.y + 1.5 * band().escalate());
        let b = off;
        assert!(
            arc.landing(a).distance(b) > band().escalate(),
            "premise: the arc at r = {r:e} misses past the band"
        );
        let refusal = read(built(arc), a, b, verb).unwrap_err();
        match &refusal {
            PathError::ArcMissBelowSceneResolution {
                piece, read, scale, ..
            } => {
                assert_eq!(
                    (*piece, *read),
                    (PIECE, ArcRead::Landing),
                    "the sibling names its step and read"
                );
                let scale = geom_core::test_support::told(scale);
                assert!(scale >= r, "the sibling reports the magnitude: {scale:e}");
            }
            other => panic!("a miss at r = {r:e} answered {other:?}"),
        }
        let said = refusal.to_string();
        assert!(
            said.contains("step 1's leg, \"arc\" (`arc_to`), built")
                && said.contains("its end vertex")
                && said.contains(crate::validate::ARC_SCENE_RESOLUTION_RECOURSE),
            "the sibling's sentence names the step, the point and the recourse: {said}"
        );
    }

    /// **An authored bulge that reads as a line is not read back**: a
    /// `Bulge` leg of 1e-320 on a centimetre chord, whose radius
    /// overflows, so its carrier is not a circle; its sagitta, 5e-323 m,
    /// reads Zero, and the bulge is the authored data, so validation
    /// reads the segment as the line it was authored as. The same
    /// stored arc from a construction that authored an arc is read, and
    /// its poisoned carrier escalates.
    #[test]
    fn an_authored_bulge_that_reads_as_a_line_is_not_read_back() {
        let (a, b) = (Point2::new(0.0, 0.0), Point2::new(0.01, 0.0));
        let flat = BuiltArc::lowered(a, b, 1e-320, ArcSweep::Ccw);
        let authored = BuiltArc {
            bulge_authored: true,
            ..flat
        };
        let verb = program::Verb::ArcTo;
        assert!(
            read(authored, a, b, verb).is_ok(),
            "an authored line-like bulge passes"
        );
        assert!(
            matches!(read(flat, a, b, verb), Err(PathError::Escalated { .. })),
            "a constructed arc stored flat and poisoned is read and escalates"
        );
    }

    /// **A `Via` arc a defect flattened is read against its `q`**: a
    /// tenth of a millimetre of chord stored at bulge 2.5e-8, so its stored
    /// form reads as a line, on a carrier a kilometre out, inside the
    /// rounding reach; its authored `q` sits half the chord off it. The door
    /// reads it whatever its stored form looks like, and it refuses off
    /// `q`.
    #[test]
    fn a_flattened_via_arc_is_read_against_its_through_point() {
        let (a, b, q) = (
            Point2::new(0.0, 0.0),
            Point2::new(1e-4, 0.0),
            Point2::new(5e-5, 5e-5),
        );
        let flat = BuiltArc::lowered(a, b, 2.5e-8, ArcSweep::Ccw)
            .through(Some(q))
            .sensed(ArcSweep::Cw);
        let verb = program::Verb::ArcTo;
        defect(
            read(flat, a, b, verb),
            ArcRead::ThroughPoint,
            verb,
            "the flattened Via arc",
        );
        let door = via_arc(a, q, b, ArcSweep::Cw).unwrap();
        assert!(read(door, a, b, verb).is_ok(), "the door's Via arc passes");
    }

    /// **A stored radius off its start vertex refuses**: the door's
    /// quarter arc with its radius 1 mm long, both ends still on the
    /// circle about its centre at the stored sweep's angles, so the
    /// landing reads Zero and only the start read sees the radius.
    #[test]
    fn a_stored_radius_off_its_start_vertex_refuses() {
        let (a, b, c) = (
            Point2::new(10.0, 0.0),
            Point2::new(0.0, 10.0),
            Point2::new(0.0, 0.0),
        );
        let door = center_arc(a, b, c, ArcSweep::Ccw);
        let verb = program::Verb::ArcTo;
        assert!(
            read(door, a, b, verb).is_ok(),
            "the door's centre arc passes"
        );
        let long = BuiltArc {
            arc: Arc2 {
                radius: door.arc.radius + 1e-3,
                ..door.arc
            },
            ..door
        };
        let miss = defect(
            read(long, a, b, verb),
            ArcRead::Start,
            verb,
            "the long radius",
        );
        assert!(
            (miss - 1e-3).abs() < 1e-12,
            "the start read reports the 1 mm: {miss:e}"
        );
    }

    /// **The complementary arc refuses on its branch**: the arc on the
    /// same carrier between the same ends, the other way round, lands
    /// exactly, and is what a quarter-tangent X spelled −1/X builds
    /// (4·atan(−1/X) = 4·atan(X) ∓ 2π). Each construction authors its
    /// turn sense from data other than X, and the door reads the stored
    /// sweep's branch against it: the `Via` leg (the side of the chord
    /// `q` lies on), the `Center` leg (its winding) and the tangent arc
    /// (the side of the departure its target lies on), each spelled with
    /// X → −1/X, refuse `Gate::PathArcBranch` at `f64`.
    #[test]
    fn a_complementary_arc_refuses_on_its_branch() {
        let verb = program::Verb::ArcTo;
        let flip = |built: BuiltArc<f64>| {
            let x = built.arc.quarter_tan();
            BuiltArc {
                arc: Arc2 {
                    sweep: 4.0 * (-1.0 / x).atan(),
                    ..built.arc
                },
                ..built
            }
        };
        let (a, q, b) = (
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 1.0),
            Point2::new(2.0, 0.0),
        );
        let via = via_arc(a, q, b, ArcSweep::Cw).unwrap();
        assert!(read(via, a, b, verb).is_ok(), "the door's Via arc passes");
        assert!(
            flip(via).arc.landing(a).distance(b) < 1e-12,
            "premise: the complementary arc lands"
        );
        defect(
            read(flip(via), a, b, verb),
            ArcRead::Branch,
            verb,
            "the flipped Via arc",
        );
        let c = Point2::new(1.0, 0.0);
        let centre = center_arc(a, b, c, ArcSweep::Ccw);
        assert!(
            read(centre, a, b, verb).is_ok(),
            "the door's centre arc passes"
        );
        defect(
            read(flip(centre), a, b, verb),
            ArcRead::Branch,
            verb,
            "the flipped centre arc",
        );
        let geom = tangent_arc_geom(a, UnitVec2::exact_y(), b, Tol::witness()).unwrap();
        let tangent = geom.leg.unwrap();
        let verb = program::Verb::ArcTo;
        assert!(
            read(tangent, a, b, verb).is_ok(),
            "the door's tangent arc passes"
        );
        defect(
            read(flip(tangent), a, b, verb),
            ArcRead::Branch,
            verb,
            "the flipped tangent arc",
        );
    }

    /// **A decided arc reads its sweep, not the decision's slack**: a
    /// `Center`-shaped arc (`Facts::Decided`) whose end vertex lies on
    /// its carrier, with its sweep off by a defect that moves its
    /// landing along the carrier. Inside the band it escalates, past it
    /// it refuses, exactly as a registered arc does; only the radial
    /// part a decision admitted (the end off the carrier by under ε,
    /// with the sweep exact) passes.
    #[test]
    fn a_decided_arcs_sweep_is_read_like_any_other() {
        let verb = program::Verb::ArcTo;
        let (eps, esc) = (band().zero(), band().escalate());
        let (c, r) = (Point2::new(0.0, 0.0), 10.0);
        let at = |t: f64, rho: f64| Point2::new(c.x + rho * t.cos(), c.y + rho * t.sin());
        let a = at(0.0, r);
        let decided = |sweep: f64| {
            BuiltArc::new(
                Arc2 {
                    centre: c,
                    radius: r,
                    sweep,
                },
                crate::Facts::Decided,
            )
            .sensed(ArcSweep::Ccw)
        };
        let b = at(1.0, r);
        for frac in [0.1, 0.5, 0.9] {
            let miss = eps + frac * (esc - eps);
            let off = decided(1.0 + miss / r);
            assert!(
                matches!(read(off, a, b, verb), Err(PathError::Escalated { .. })),
                "a decided arc whose sweep misses by {miss:e}, inside the band, escalates"
            );
        }
        defect(
            read(decided(1.0 + 2.0 * esc / r), a, b, verb),
            ArcRead::Landing,
            verb,
            "a decided arc past the band",
        );
        let admitted = at(1.0, r + 0.9 * eps);
        assert!(
            read(decided(1.0), a, admitted, verb).is_ok(),
            "an end off the carrier by what the decision admitted passes"
        );
        // The decision's slack and a sweep error together: the end up to
        // 0.99ε off the carrier on either side, the sweep off by 0.5ε of
        // arc (passes) or by 1.2ε to 2.5ε (escalates). The radial part
        // hides none of the sweep's.
        for rho in [0.0, 0.5 * eps, 0.99 * eps, -0.5 * eps, -0.99 * eps] {
            let end = at(1.0, r - rho);
            assert!(
                read(decided(1.0 + 0.5 * eps / r), a, end, verb).is_ok(),
                "a decided end {rho:e} inside the carrier with a 0.5ε sweep error passes"
            );
            for sweep in [1.2 * eps, 1.5 * eps, 1.9 * eps, 2.5 * eps] {
                let off = decided(1.0 + sweep / r);
                assert!(
                    matches!(read(off, a, end, verb), Err(PathError::Escalated { .. })),
                    "a decided end {rho:e} inside the carrier with a {sweep:e} sweep defect \
                     escalates"
                );
            }
        }
    }

    /// **A read that overflows is never a defect**: a centimetre chord
    /// whose stored carrier sits 1e160 m away, so the start read's
    /// `‖a − centre‖²` squares past the range and the gap is poisoned.
    /// The authored points resolve, but a poisoned read is no
    /// measurement, so it escalates.
    #[test]
    fn a_read_that_overflows_is_never_a_defect() {
        let (a, b) = (Point2::new(0.0, 0.0), Point2::new(0.01, 0.0));
        let far = BuiltArc::new(
            Arc2 {
                centre: Point2::new(0.005, -1e160),
                radius: 1e160,
                sweep: 1e-162,
            },
            crate::Facts::RegisteredRadialMinted,
        );
        assert!(
            !far.arc.off_carrier(a).is_finite(),
            "premise: the start read overflows"
        );
        assert!(
            matches!(
                read(far, a, b, program::Verb::ArcTo),
                Err(PathError::Escalated { .. })
            ),
            "an overflowing read escalates"
        );
    }

    /// **An arc fillet's complementary arc refuses on its branch**: a
    /// fillet between a ray and an arc carrier, resolved by the door's
    /// own resolution, carries the corner's decided turn as its sense;
    /// the same fillet spelled with X → −1/X lands on the same tangent
    /// point and refuses `Gate::PathArcBranch`.
    #[test]
    fn an_arc_fillets_complementary_arc_refuses_on_its_branch() {
        use arc_fillet::{ArrivalSide, FilletSide, IncomingSide, SideCarrier};
        let tol = Tol::witness();
        let trims = arc_fillet::resolve::<f64>(
            &mut crate::structure::Guide::recording(),
            0,
            IncomingSide {
                start: verbs::SideStart::at_tip(Point2::new(-5.0, 0.0)),
                carrier: SideCarrier::Ray(UnitVec2::exact_x()),
            },
            ArrivalSide::Ending(FilletSide {
                anchor: Point2::new(10.0, 3.0),
                carrier: SideCarrier::Circle {
                    centre: Point2::new(5.0, 3.0),
                    winding: ArcSweep::Ccw,
                },
            }),
            (0.5, None),
            tol,
        )
        .expect("the corner resolves");
        let fillet = trims.fillet();
        assert!(
            fillet.sense.is_some(),
            "the arc fillet carries its corner's turn"
        );
        let verb = program::Verb::FilletArc;
        let (a, b) = (trims.t1, trims.t2);
        assert!(
            read(fillet, a, b, verb).is_ok(),
            "the door's arc fillet passes"
        );
        let x = fillet.arc.quarter_tan();
        let flipped = BuiltArc {
            arc: Arc2 {
                sweep: 4.0 * (-1.0 / x).atan(),
                ..fillet.arc
            },
            ..fillet
        };
        defect(
            read(flipped, a, b, verb),
            ArcRead::Branch,
            verb,
            "the flipped arc fillet",
        );
    }

    /// A miss inside the band escalates, and so does a poisoned arc;
    /// an exact landing passes. The door's tangent arc, with its end
    /// vertex moved off it by half again ε along the chord's normal,
    /// is the in-band reading.
    #[test]
    fn an_in_band_or_poisoned_read_escalates_and_zero_passes() {
        let verb = program::Verb::ArcTo;
        let (a, u, b) = tangent_probe(10.0);
        let arc = tangent_arc(a, u, b, ArcSweep::Ccw);
        assert!(read(arc, a, b, verb).is_ok(), "the door's arc passes");
        let gap = 0.5 * (band().zero() + band().escalate());
        let off = Point2::new(b.x, b.y + gap);
        assert!(
            matches!(read(arc, a, off, verb), Err(PathError::Escalated { .. })),
            "a landing {gap:e} m off, inside the band, escalates"
        );
        let poisoned = Arc2 {
            sweep: f64::NAN,
            ..arc.arc
        };
        assert!(
            matches!(
                read(built(poisoned), a, b, verb),
                Err(PathError::Escalated { .. })
            ),
            "a poisoned arc escalates"
        );
    }
}

#[cfg(test)]
mod told_in_a_notation {
    use super::*;
    use geom_core::quantity::{DEG, MM};

    const MM_DEG: Notation = Notation {
        length: MM,
        angle: DEG,
    };

    /// A refusal's sentence is written once and reads in the reader's
    /// units: each quantity converted, the words between them the same.
    #[test]
    fn a_refusal_reads_in_the_readers_units() {
        let off_ray: PathError<f64> = PathError::ContinuationTargetOffRay {
            across: length(0.000_25),
            along: length(1.5),
            target: StraightTarget::Point,
        };
        let said = off_ray.to_string();
        assert!(
            said.contains("misses by 0.00025 m across the line, 1.5 m along"),
            "{said}"
        );
        let said = off_ray.told_in(MM_DEG).to_string();
        assert!(
            said.contains("misses by 0.25 mm across the line, 1500 mm along"),
            "{said}"
        );

        let sweep: PathError<f64> = PathError::ArcSweepNotShortOfFullTurn {
            angle: authored_angle(core::f64::consts::TAU),
        };
        assert!(sweep.to_string().contains("turns 6.283185307179586 rad,"));
        let said = sweep.told_in(MM_DEG).to_string();
        assert!(said.contains("turns 360 deg,"), "{said}");

        let radii: PathError<f64> = PathError::ArcCenterNotEquidistant {
            tip_radius: length(0.250_001),
            end_radius: length(0.250_002),
        };
        let said = radii.told_in(MM_DEG).to_string();
        assert!(
            said.contains("(|tip - centre| = 250.001 mm, |end - centre| = 250.002 mm)"),
            "{said}"
        );

        let cusp: PathError<f64> = PathError::CuspDoublesBackOverLeg {
            at: Point2::new(0.25, 0.0),
        };
        assert!(cusp.to_string().contains("the cusp at (0.25, 0) reverses"));
        let said = cusp.told_in(MM_DEG).to_string();
        assert!(said.contains("the cusp at (250, 0) mm reverses"), "{said}");

        let direction: PathError<f64> = PathError::ZeroDirection {
            dx: authored_ratio(0.0),
            dy: authored_ratio(1e-300),
        };
        assert_eq!(
            direction.told_in(MM_DEG).to_string(),
            direction.to_string(),
            "a ratio has no unit to convert"
        );
        for refusal in [&off_ray, &sweep, &radii, &cusp] {
            assert_eq!(
                refusal.told_in(Notation::CANONICAL).to_string(),
                refusal.to_string()
            );
            let said = refusal.told_in(MM_DEG).to_string();
            assert!(
                !said.contains(" m ") && !said.contains(" m,") && !said.contains(" rad"),
                "a canonical unit word in {said}"
            );
        }
    }

    /// The pair recourse and each corner's reason carry the notation
    /// down to their quantities.
    #[test]
    fn a_corner_refusals_levers_read_in_the_readers_units() {
        let fit = LegFit::new(FilletLegCarrier::Line, 0.012_f64, 0.01, 0.0);
        let reason = CornerReason::AnchorOutsideTrimmedExtent {
            legs: [fit.clone(), fit],
            overrun: OverrunLegs::One(FilletLeg::Incoming),
            radius_at_anchor: Some(radius_lever(0.008_f64, 0.008)),
        };
        let refusal: PathError<f64> = PathError::NoCornerOfPair {
            radius: authored_length(0.01),
            corners: vec![CornerRefusal {
                at: Point2::new(0.1, 0.2),
                reason,
            }],
            radius_lever_of: Some(0),
            asked: None,
        };
        let canonical = refusal.to_string();
        let said = refusal.told_in(MM_DEG).to_string();
        for (metres, millimetres) in [
            ("a radius-0.01 m fillet", "a radius-10 mm fillet"),
            ("at corner (0.1, 0.2):", "at corner (100, 200) mm:"),
            (
                "(setback 0.012 m, 0.01 m available)",
                "(setback 12 mm, 10 mm available)",
            ),
            (
                "at least 0.012 m from the corner",
                "at least 12 mm from the corner",
            ),
            (
                "use a radius of 0.008 m or less",
                "use a radius of 8 mm or less",
            ),
        ] {
            assert!(canonical.contains(metres), "{metres:?} in {canonical}");
            assert!(said.contains(millimetres), "{millimetres:?} in {said}");
        }
        assert!(!said.contains(" m ") && !said.contains(" m,"), "{said}");
    }
}
