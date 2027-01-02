//! **THE C5 dispatch table** (M5 PR 5, C12.1): one total
//! `(SurfaceKind, SurfaceKind)` routing table for surface×surface
//! intersection, plus the rung-2 closed forms this PR lands.
//!
//! # The table rules (C5, verbatim-binding)
//!
//! - **Compile-time routing, no runtime fallback.** [`route`] is an
//!   exhaustive match with **no wildcard arms**: adding a
//!   [`SurfaceKind`] breaks the build (D3), and every arm is a
//!   documented decision into C1's rung 1 (closed form), rung 2
//!   (conic), or rung 3 (march + fit). "Try closed-form, else march"
//!   is a silent semantic downgrade and does not exist here: an
//!   unimplemented arm refuses **typed**, naming its routing.
//! - **Within-pair degeneracy trileans run BEFORE any rung**: each
//!   implemented arm's section function classifies its configuration
//!   invariants through named Q1 predicates (axis parallelism at
//!   derived angular thresholds with named lever arms, center/axis
//!   distances vs radii, all K-funnel registered) — definitely-generic
//!   ⇒ the arm's rung; exactly-degenerate ⇒ the degenerate closed
//!   form; in-band ⇒ the F6 escalated typed error
//!   ([`SectionError::Escalated`] — an ill-conditioned operand pair at
//!   this ε), whose Display composes the shared two-tolerance recourse
//!   through [`geom_core::Indeterminate`]'s own Display.
//! - **A division by a cone's aperture is decided first**, by the crate's
//!   one home of that question (`aperture`): every arm that divides by
//!   `sin α` or `cos α`, or by a product carrying one, takes the two
//!   from it, decided positive across the arm's lever under the arm's
//!   own two decisions (`SectionPoseRead`'s `PlaneConeSin`,
//!   `PlaneConeCos` and their kin). A clause decided zero refuses
//!   [`SectionError::ConeAtTheBand`], and one in band or poisoned
//!   escalates.
//!   This is the file's BAND posture on an operand convention — the one
//!   `geom::RadiusMint::TorusTube` takes on the torus — and it is a posture, not a
//!   numerical necessity: `sin α` of a stored slope is relatively exact,
//!   and a quotient by it is the correctly rounded value for the datum
//!   as stored. Whether the convention's band belongs where the cone is
//!   minted is open
//!   (`work/germ/a-cones-half-angle-band-has-no-lever-where-the-surface-is-minted.md`),
//!   and these trileans follow the band side until that is ruled.
//! - **The M2 pairs enter unchanged**: plane×plane stays the existing
//!   splitting/boolean seam (rung 1, implemented — the table names it,
//!   the pipelines execute it bit-identically); plane×cylinder's rim
//!   case stays the rung-1 `Circle`.
//! - **A plane×cone parabola or hyperbola has no curve kind** (C1): the
//!   section is served in closed form ([`OpenConicSection`]) and each
//!   arc of it is minted per window as an exact rational-quadratic
//!   `Curve3::Nurbs` ([`ConicBranch::arc`]), never marched.
//!
//! # The section arms
//!
//! Every arm classifies its configuration through named trileans
//! first, mints the closed form only for the configurations it names,
//! and refuses typed for the rest. Each is
//! zero-residual-by-construction where it mints: every constructed
//! point satisfies both implicit forms exactly in ℝ.
//!
//! 1. [`plane_cylinder_section`] — tilted ⇒ exact `Ellipse`;
//!    axis ∥ normal ⇒ the M2 rim `Circle`; axis in-plane ⇒ line pair /
//!    tangent line / empty.
//! 2. [`plane_sphere_section`] — the `Circle`; the tangency is a POINT,
//!    classification data refused as a carrier.
//! 3. [`plane_cone_section`] — apex-through plane (two generator
//!    lines / tangent line / apex point); axis-normal cut (`Circle`);
//!    a tilt meeting every generator ⇒ exact `Ellipse`; a parabolic or
//!    hyperbolic tilt ⇒ the open conic in closed form, minted per window
//!    as an exact rational-quadratic `Nurbs` arc.
//! 4. [`plane_torus_section`] — the axis-aligned poses: an
//!    axis-CONTAINING plane's two meridian `Circle`s, an axis-PARALLEL
//!    plane off the axis its two `Spiric` ovals (short of the inner
//!    equator), an axis-NORMAL plane's two concentric circles (or the
//!    tangency circle, as classification data); every tilt — the
//!    Villarceau bitangent included — refuses typed.
//! 5. [`cylinder_cylinder_section`] — equal radii, decided by their
//!    margin (D10: a margin decided Zero is a coincidence, recorded by
//!    the caller), with intersecting axes ⇒ two `Ellipse` carriers in
//!    the two axis-bisector planes; parallel axes ⇒ line pair / tangent
//!    line / empty; skew axes or unequal radii ⇒ typed rung-3 refusal.
//! 6. cylinder × sphere — built by the section value
//!    ([`crate::pair_section()`]) over its pose: the coaxial pose, its
//!    axis-to-centre distance decided Zero by its margin, is two
//!    circles, the tangent circle as classification data, or empty.
//! 7. [`sphere_sphere_section`] — the radical-plane `Circle`; either
//!    tangency is a POINT, and one sphere given twice is a coincidence
//!    to declare rather than a section.
//! 8. [`cone_cylinder_section`] — the COAXIAL pose only: one `Circle`
//!    per nappe at `±R·cot α`, where the region reaches its station;
//!    tilted and parallel-but-offset refuse typed.
//! 9. [`plane_spheroid_section`] — the `Circle` of a parallel, or the
//!    `Ellipse` of an aslant plane; the tangency is a POINT.
//!
//! # Rung 3
//!
//! These arms retired their refusals — per-arm, never wholesale (C12.1),
//! each with its trace shape as a **compile-time** decision documented
//! at the arm (C5: no runtime fallback, so an arm's shape is not
//! something a caller can influence):
//!
//! - **plane × NURBS** — the ℝ⁴ parametric×parametric trace (3×4 SVD).
//! - **cylinder × sphere** and the three torus pairs (**sphere × torus**,
//!   **cylinder × torus**, **torus × torus**) — the ℝ³ implicit-pair
//!   march (2×3 SVD), each past its pose's own tangency decision.
//!
//! Each goes through `geom_brep::ssi`, which marches (untrusted), fits
//! (PR 4), certifies all three C2 limbs, and proves the domain
//! exhausted or refuses typed. Every other rung-3 arm keeps its typed
//! refusal and **cites the trace shape it would use** and what is
//! actually missing: for the cone pairs, the tube's cone arm
//! (`ssi::enclose::has_implicit_enclosure`) and the pair doors.
//!
//! Tangential outcomes (`TangentLine` variants) are **classification
//! data**, not constructible edges: a pair whose transversality margin
//! dies along the locus is C7 (`TangentIntersection`) territory — M5
//! PR 9 builds those; consumers here must refuse to construct from
//! them (the split/boolean lanes do, typed).

use crate::pair_section::SectionChoice;
use crate::pair_section::cylinders::CcDecision;
pub use conic_arc::ConicArcRead;
use geom::Surface;
use geom::{Curve3, EllipseInvalid, Frame, SpiricInvalid, SurfaceKind};
use geom_core::decision::Escalation;
use geom_core::{
    Band, Decided, Indeterminate, Margin, MarginDiag, Point3, Real, Sign, Size, SizeRefusal,
    UnitVec3, Vec3,
};

use geom_core::k_stats::decide_across_reported;
use geom_core::scalar_map::resting_on;

use crate::ExtentBall;
use crate::aperture::{ApertureRefusal, decided_open};
use crate::dihedral::{decide, decide_magnitude, decide_reported};
use crate::extent::{LeverBounds, Reach};
use geom_core::Decide;

mod conic_arc;
mod section_bounds;
use conic_arc::ConeTilt;
pub use conic_arc::{
    ConicArcError, ConicBranch, OpenConic, OpenConicSection, SPAN_WEIGHT_MAX, WindowEnd,
};
use geom_core::k_stats::Magnitude;
pub use section_bounds::{SectionBounds, Unstated, tube_bounds};

geom_core::decisions! {
    /// How two analytic surfaces stand to each other, for each pair with
    /// a closed-form section.
    pub enum SectionPoseRead {
        /// A plane is square to the cylinder's axis.
        PlaneCylinderRim,
        /// A plane is parallel to the cylinder's axis.
        PlaneCylinderParallel,
        /// A parallel plane touches the cylinder.
        PlaneCylinderGap,
        /// The same, past the swing.
        PlaneCylinderGapFloor,
        /// A plane touches the sphere.
        PlaneSphereGap,
        /// The section's circle has a seam direction.
        PlaneSphereSeam,
        /// A plane touches the spheroid.
        PlaneSpheroidGap,
        /// A plane is square to the spheroid's axis.
        PlaneSpheroidRim,
        /// Two spheres are concentric.
        SpheresOne,
        /// Two spheres stand apart.
        SpheresExternal,
        /// One sphere holds the other.
        SpheresInternal,
        /// The section's circle has a seam direction.
        SpheresSeam,
        /// The cone's aperture has a sine.
        PlaneConeSin,
        /// The cone's aperture has a cosine.
        PlaneConeCos,
        /// The apex is on the plane.
        PlaneConeApex,
        /// What a plane through the apex cuts.
        PlaneConeApexSection,
        /// The same, past the swing.
        PlaneConeApexSectionFloor,
        /// The two rulings start at the apex.
        PlaneConeApexPair,
        /// The tangent ruling starts at the apex.
        PlaneConeApexTangent,
        /// The section is the apex alone.
        PlaneConeApexPoint,
        /// The plane is square to the cone's axis.
        PlaneConeNormal,
        /// The conic's type.
        PlaneConeType,
        /// The torus's axis lies in the plane.
        PlaneTorusAxisIn,
        /// A parallel plane holds the axis.
        PlaneTorusAxisGap,
        /// The same, past the tilt.
        PlaneTorusAxisGapFloor,
        /// The plane is square to the torus's axis.
        PlaneTorusNormal,
        /// A square plane touches the tube's top or bottom.
        PlaneTorusCap,
        /// The same, past the tilt.
        PlaneTorusCapFloor,
        /// A plane's section of an elliptic cylinder has equal semi-axes.
        PlaneEllipticRound,
        /// The cone's aperture has a sine.
        ConeSphereSin,
        /// The cone's aperture has a cosine.
        ConeSphereCos,
        /// The sphere's centre is on the cone's axis.
        ConeSphereCoaxial,
        /// The sphere reaches the cone.
        ConeSphereReach,
        /// A circle stands off the apex.
        ConeSphereStation,
        /// The cone's aperture has a sine.
        ConeTorusSin,
        /// The cone's aperture has a cosine.
        ConeTorusCos,
        /// The torus's centre is on the cone's axis.
        ConeTorusCoaxial,
        /// The two axes are parallel.
        ConeTorusParallel,
        /// A circle stands off the apex.
        ConeTorusStation,
        /// The tube reaches the cone.
        ConeTorusReach,
        /// The cone's aperture has a sine.
        ConeCylinderSin,
        /// The cone's aperture has a cosine.
        ConeCylinderCos,
        /// The two axes are parallel.
        ConeCylinderParallel,
        /// The two axes are one line.
        ConeCylinderCoaxial,
        /// The same, past the swing.
        ConeCylinderCoaxialFloor,
    }
}

// ---------------------------------------------------------------------
// Kinds, rungs, routing
// ---------------------------------------------------------------------

/// C1's three-rung intersection-locus ladder — where a pair's locus
/// representation lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rung {
    /// Rung 1: closed-form `Line`/`Circle` carriers (the M2 pairs).
    Closed,
    /// Rung 2: exact conic and quartic carriers (`Ellipse`, M5 PR 5;
    /// the axis-parallel plane×torus `Spiric`, C1).
    Conic,
    /// Rung 3: march + fit (SSI, M5 PR 7) — the general rung.
    General,
}

impl Rung {
    /// The rung's display name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Closed => "rung 1 (closed form)",
            Self::Conic => "rung 2 (exact conic)",
            Self::General => "rung 3 (march + fit / SSI)",
        }
    }
}

/// One arm of the table: the pair's **documented routing decision**.
/// `implemented` is per-arm retirement state (C12.1: the curved-boolean
/// refusal retires arm by arm, never wholesale); an unimplemented arm's
/// consumers refuse typed with [`PairRoute::refusal`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairRoute {
    /// The rung this pair's locus is routed to.
    pub rung: Rung,
    /// Whether this build executes the arm (closed forms exist and are
    /// wired). `false` arms refuse typed — never a runtime fallback.
    pub implemented: bool,
    /// The arm's decision note (cited by refusals).
    pub note: &'static str,
}

impl PairRoute {
    /// The typed-refusal sentence for an unimplemented arm — names the
    /// routing per C5 ("this pair routes to …") and what that arm is
    /// still missing.
    pub fn refusal(&self, a: SurfaceKind, b: SurfaceKind) -> String {
        format!(
            "{}×{} routes to {} — {}",
            a.name(),
            b.name(),
            self.rung.name(),
            self.note
        )
    }
}

/// **THE table** (C5): every unordered kind pair's routing, written as
/// the exhaustive ordered match — no wildcard arm anywhere, so adding a
/// `SurfaceKind` breaks this build at compile time (D3). Symmetric: the
/// two orders of a pair share one arm via explicit `|` alternation.
///
/// A variant added to [`Surface`] is a `SurfaceKind` by derivation, so
/// it reaches this match as E0004 non-exhaustive-patterns; the
/// no-wildcard grep row in `tests/pcurve_conic.rs` keeps the property
/// pinned in CI.
pub fn route(a: SurfaceKind, b: SurfaceKind) -> PairRoute {
    use SurfaceKind::{
        Approx, Cone, Cylinder, EllipticCylinder, Nurbs, Plane, Sphere, Spheroid, Spindle, Torus,
    };
    match (a, b) {
        (Plane, Plane) => PairRoute {
            rung: Rung::Closed,
            implemented: true,
            note: "two planes whose normals are decided apart cut in the closed-form line \
                   (plane_plane_section); parallel planes hold none",
        },
        // ---- Rung 2, implemented HERE (M5 PR 5 §3.1): tilted ⇒
        // Ellipse; the rim case stays the rung-1 Circle; axis-parallel
        // degenerates are closed forms. ----
        (Plane, Cylinder) | (Cylinder, Plane) => PairRoute {
            rung: Rung::Conic,
            implemented: true,
            note: "tilted cut is the exact Ellipse (plane_cylinder_section); the \
                   perpendicular cut stays the rung-1 rim Circle",
        },
        // ---- Rung 2: the apex-through degenerates, the axis-normal
        // Circle, the tilted Ellipse, and the parabola or hyperbola in
        // closed form, its arcs minted per window. ----
        (Plane, Cone) | (Cone, Plane) => PairRoute {
            rung: Rung::Conic,
            implemented: true,
            note: "apex-through lines/tangent/point, the axis-normal Circle, the \
                   tilted Ellipse, and a parabola or hyperbola whose arcs are minted \
                   per window as exact rational-quadratic NURBS (plane_cone_section)",
        },
        // ---- Rung 1, implemented (M5 S13): the closed-form Circle —
        // never a fitted chord (the die-pips premise). ----
        (Plane, Sphere) | (Sphere, Plane) => PairRoute {
            rung: Rung::Closed,
            implemented: true,
            note: "a plane×sphere cut is the closed-form Circle \
                   (plane_sphere_section); the tangent gap is a POINT — \
                   classification data, refused as a carrier",
        },
        (Sphere, Sphere) => PairRoute {
            rung: Rung::Closed,
            implemented: true,
            note: "distinct spheres cut in the closed-form radical-plane Circle \
                   (sphere_sphere_section); either tangency is a POINT — \
                   classification data, refused as a carrier — and one sphere \
                   given twice is a COINCIDENCE to declare, never a section",
        },
        // ---- Rung 3, every pose on the section value: the parallel
        // rulings and the bisector ellipses are its closed forms. ----
        (Cylinder, Cylinder) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "every pose on the section value (pair_section), read over the \
                   region the pair's own faces can share: parallel axes cut in \
                   closed-form rulings, equal \
                   radii (decided Zero by their margin) with meeting axes in the two \
                   bisector Ellipses (cylinder_cylinder_section), and every other \
                   crossing pose is marched as the IMPLICIT pair in ℝ³ over the pair's \
                   ball cut by the region",
        },
        // ---- Rung 2 on the axis-aligned poses: the containing and
        // normal planes cut closed-form Circles, the parallel one off
        // the axis the exact Spiric; every tilted configuration is the
        // general rung's, marched by the section value. ----
        (Plane, Torus) | (Torus, Plane) => PairRoute {
            rung: Rung::Conic,
            implemented: true,
            note: "axis-aligned cases in closed form: an axis-containing plane cuts the \
                   two meridian Circles, an axis-parallel plane off the axis the two \
                   Spiric ovals (short of the inner equator), an axis-normal plane \
                   the two concentric Circles (or the tangency circle — \
                   classification data, not a carrier; no production consumer takes \
                   it yet) (plane_torus_section); every other pose — the bitangent \
                   Villarceau pair and an axis-parallel plane past the inner equator \
                   included — is the section value's (geom_brep::pair_section), its \
                   loops counted by the pose's closed-form tube rows and marched in \
                   ℝ³ on the IMPLICIT PAIR and fitted, with the full three-limb \
                   certificate and in-op exhaustiveness (geom_brep::ssi::plane_torus_ssi), \
                   a tangent pose classification data",
        },
        // ---- Rung 1, the COAXIAL configuration: two closed-form
        // Circles, one per nappe, listed by the section value. Every
        // other pose is the value's general rung. ----
        (Cylinder, Cone) | (Cone, Cylinder) => PairRoute {
            rung: Rung::Closed,
            implemented: true,
            note: "every pose on the section value (geom_brep::pair_section), its pose \
                   read over the operation's region at the apex: a cylinder sharing the \
                   cone's axis cuts each nappe in a closed-form Circle of the CYLINDER's \
                   own radius, at ±R·cot α from the apex (cone_cylinder_section's rows), \
                   each listed unless the region's window along the cone's axis is \
                   decided clear of it — no tangency sub-case exists, a \
                   coaxial cylinder always cuts transversally; a tilted cylinder and a \
                   parallel-but-OFFSET one both cut a QUARTIC, classified on the sweep \
                   along the cone's rulings \
                   over the operation's region and marched in ℝ³ on the IMPLICIT PAIR \
                   from the count's witnesses (geom_brep::PairSection::carry), the cone \
                   read as the double cone through its elevation; an arc that ends at a \
                   node (the apex on the cylinder, or a crossing tangency) is classified \
                   and not marched",
        },
        // ---- Rung 3, IMPLEMENTED (M5 PR 7): the ℝ³ implicit-pair
        // march. Both operands' C9 composites convert to meters
        // exactly, so all three C2 limbs certify without an invented
        // scale factor — which is why this is the pair the milestone's
        // planted small-loop fixture is built on. ----
        (Cylinder, Sphere) | (Sphere, Cylinder) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "built by the section value (geom_brep::pair_section) over its pose, \
                   decided once: the coaxial pose, the axis-to-centre distance decided \
                   Zero by its margin, is two closed-form circles, the tangent circle as \
                   classification data, or empty, and every off-axis transversal pose is \
                   counted by the ruling sweep along the cylinder's rulings, each loop \
                   witnessed, marched in ℝ³ on the IMPLICIT PAIR (2×3 SVD, Hoffmann §6.2) \
                   from those witnesses and fitted with the full three-limb certificate, \
                   exhaustiveness closing by the count",
        },
        // ---- Rung 3: quartic-and-worse loci. The general rung is
        // implemented, but it retires per arm (C12.1), so these still
        // refuse typed, naming the routing AND what each one lacks.
        (Cone, Cone) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "classified by the section value (geom_brep::pair_section) on the \
                   sweep along one cone's rulings over the operation's region, its \
                   tangency the sweep's double root decided on the rulings' clearance \
                   ceiling, and marched in ℝ³ on the IMPLICIT PAIR from the count's \
                   witnesses (geom_brep::PairSection::carry), both cones read through \
                   their elevations; an arc that ends at a node (one apex on the other \
                   cone, or a crossing tangency) is classified and not marched; two \
                   of two apertures on one axis meet in two circles, listed in closed \
                   form; two cones through one apex are not classified here, and two \
                   of one aperture on parallel axes are read elsewhere, their plane's \
                   conic listed through their door for the Boolean \
                   (ClosedDoor::on_the_value)",
        },
        (Cone, Sphere) | (Sphere, Cone) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "classified by the section value (geom_brep::pair_section) on the \
                   sweep along the cone's rulings against the sphere's own ball, its \
                   tangencies decided in closed form first (the centre's distance from \
                   each of the cone's lines in its meridian plane against the radius), \
                   and marched in ℝ³ on the IMPLICIT PAIR from the count's witnesses \
                   (geom_brep::PairSection::carry); an apex on the sphere is \
                   classified, a node or a touch, and not marched; the coaxial pose is \
                   the closed form's (cone_sphere_section)",
        },
        (Cone, Torus) | (Torus, Cone) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "marched in ℝ³ on the IMPLICIT PAIR and fitted, with the full \
                   three-limb certificate and in-op exhaustiveness \
                   (geom_brep::ssi::cone_torus_ssi), the torus read through its \
                   quartic and the cone as the double cone through its elevation, past \
                   the pose's critical gap; the coaxial pose is the closed form's \
                   (cone_torus_section), and a cone whose apex lies on the torus is \
                   classified, a node or a touch, and not marched; the torus holds its \
                   ring",
        },
        // ---- Rung 3, IMPLEMENTED: the ℝ³ implicit-pair march, each
        // torus read through its quartic. ----
        (Sphere, Torus) | (Torus, Sphere) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "marched in ℝ³ on the IMPLICIT PAIR and fitted, with the full \
                   three-limb certificate and in-op exhaustiveness \
                   (geom_brep::ssi::sphere_torus_ssi), the torus read through its \
                   quartic, which holds its ring",
        },
        (Cylinder, Torus) | (Torus, Cylinder) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "marched in ℝ³ on the IMPLICIT PAIR and fitted, with the full \
                   three-limb certificate and in-op exhaustiveness \
                   (geom_brep::ssi::cylinder_torus_ssi), the torus read through its \
                   quartic, past the pose's critical gap; the torus holds its ring",
        },
        (Torus, Torus) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "marched in ℝ³ on the IMPLICIT PAIR and fitted, with the full \
                   three-limb certificate and in-op exhaustiveness \
                   (geom_brep::ssi::torus_torus_ssi), both tori read through their \
                   quartics, past the pose's critical gap; two tori decided one are a \
                   coincidence, and each torus holds its ring",
        },
        // ---- Rung 3, IMPLEMENTED (M5 PR 7): the ℝ⁴ trace. The
        // plane and the wall are both charts, so the state is
        // (u₁,v₁,u₂,v₂) on G₁ − G₂ = 0 (3×4 SVD, Hoffmann §6.3.2) and
        // BOTH pcurves fall out as coordinate projections of the one
        // traced object — the shared parameter PR 6's cache contract
        // wants, which is how OQ4 discharged. ----
        // ---- Rung 3, RETIRED 2026-07-31 (M5 PR 7b): the ℝ⁴ arm's
        // last limb landed. PR 7 shipped the trace, the
        // shared-parameter fit of the carrier and BOTH pcurves, the
        // certified foot points, the chart uniqueness tube and the
        // UV-domain exhaustiveness, and refused at C2.2's
        // between-samples sup bound against the NURBS operand (the
        // per-span first-order enclosure was sound but scaled like
        // the span width). PR 7b landed the tensor-product Bernstein
        // composition (`geom_core::spline::compose::tensor`): the
        // residual S(P(t)) − C(t) is enclosed as ONE composite so the
        // cancellation survives, limb 2 flipped to the tight bound,
        // and the arm retired by deleting nothing (C12.1: per-arm,
        // WITH its proof). ----
        (Plane, Nurbs) | (Nurbs, Plane) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "traced on the IMPLICIT × CHART pair (1×2 SVD, C3: f∘S = 0 on the wall's \
                   chart) by geom_brep::ssi::ImplicitSection, read at a seed or whole, which \
                   certifies the whole chain: \
                   the trace, the shared-parameter fit of the carrier and the \
                   wall's pcurve, the certified foot points, the chart uniqueness tube, \
                   the UV-domain exhaustiveness, and the between-samples SUP bound \
                   against the NURBS operand. That last bound is the \
                   tensor-product Bernstein composition of the surface with the \
                   pcurve (geom_core::spline::compose::tensor): the residual \
                   S(P(t)) − C(t) is enclosed as a SINGLE composite, so the \
                   cancellation a per-span first-order enclosure throws away \
                   survives into the bound. Practical breadth: gentle single-cell \
                   walls — an interior-knot wall refuses at the march/fit limb, \
                   and multi-cell/rational span windows hull neighbor-cell \
                   extensions into the bound or poison — loud and typed, never \
                   silent",
        },
        // ---- Rung 3, IMPLEMENTED: the ℝ⁴ trace on two charts, one
        // complete operation read at a seed or whole. ----
        (Nurbs, Nurbs) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "traced in ℝ⁴ on the PARAMETRIC PAIR (3×4 SVD) by \
                   geom_brep::ssi::Section, one complete operation over the product \
                   of the two knot rectangles: a boundary pass over every side of \
                   both rectangles, branches traced between its crossings and from \
                   the subdivision's seeds, each certified by both charts' \
                   tensor-composite sup bounds and the TWO-CHART uniqueness tube, \
                   and the accounting of every cell; a consumer reads the branch \
                   through a seed (Section::branch_at) or all of them \
                   (Section::all). A section touching or running along a side, or \
                   through a corner, of either rectangle refuses at the boundary \
                   pass — loud and typed, never silent",
        },
        // ---- Nurbs × a curved analytic: the general-rung route. ----
        (Nurbs, Cylinder | Cone | Sphere | Torus) | (Cylinder | Cone | Sphere | Torus, Nurbs) => {
            PairRoute {
                rung: Rung::General,
                implemented: false,
                note: "a NURBS operand routes to the general rung with the 1×2 \
                       IMPLICIT × CHART trace shape, the plane×NURBS arm's: its \
                       section is read whole, certified by the chart uniqueness tube \
                       read against the partner's form, through the section value \
                       (pair_section). What is missing is this table's door onto \
                       that reading — arms retire one at a time, each with its proof",
            }
        }
        // ---- Approx: an intersection operand is its fit, as it is for
        // evaluation, boxes and pcurves. The fit's distance from its
        // description is the face's claim (O3, re-derived at rest by
        // O5), not the edge's, so nothing is composed into the section's
        // bound: each pair takes the arm its fit's kind takes, and
        // plane×Approx is the plane×NURBS arm over the fit. ----
        (Plane, Approx) | (Approx, Plane) => route(Plane, Nurbs),
        (Approx, Approx) => route(Nurbs, Nurbs),
        (Approx, other @ (Cylinder | Cone | Sphere | Torus | Nurbs))
        | (other @ (Cylinder | Cone | Sphere | Torus | Nurbs), Approx) => route(Nurbs, other),
        // ---- A spindle sheet: no section lane yet. ----
        (Spindle, Plane | Cylinder | Cone | Sphere | Torus | Spindle | Nurbs | Approx)
        | (Plane | Cylinder | Cone | Sphere | Torus | Nurbs | Approx, Spindle) => PairRoute {
            rung: Rung::General,
            implemented: false,
            note: "a spindle sheet operand has no section lane yet",
        },
        // ---- An elliptic cylinder: its plane section is closed-form, and
        // one crossing another cylinder is marched; no other section lane
        // yet. ----
        (Plane, EllipticCylinder) | (EllipticCylinder, Plane) => PairRoute {
            rung: Rung::Conic,
            implemented: true,
            note: "an ellipse, a circle or rulings (plane_elliptic_section)",
        },
        (EllipticCylinder, Cylinder | EllipticCylinder) | (Cylinder, EllipticCylinder) => {
            PairRoute {
                rung: Rung::General,
                implemented: true,
                note: "crossing axes on the section value (pair_section), marched as the \
                       implicit pair in ℝ³ over the pair's ball cut by the region; parallel \
                       axes in rulings, counted by the certified walk of one section on the \
                       other wall; equal half-widths on meeting axes have no section yet",
            }
        }
        (EllipticCylinder, Sphere | Torus) | (Sphere | Torus, EllipticCylinder) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "marched on the section value (pair_section) as the implicit pair in ℝ³, \
                   seeded and accounted over the bounded side's ball",
        },
        (EllipticCylinder, Cone) | (Cone, EllipticCylinder) => PairRoute {
            rung: Rung::General,
            implemented: true,
            note: "classified on the section value (pair_section) by the ruling sweep over the \
                   operation's region, the cone's rulings read on the round image of the wall, \
                   each component marched from its witness",
        },
        (EllipticCylinder, Spheroid | Spindle | Nurbs | Approx)
        | (Spheroid | Spindle | Nurbs | Approx, EllipticCylinder) => PairRoute {
            rung: Rung::General,
            implemented: false,
            note: "an elliptic cylinder has no section lane against a spheroid, a spindle sheet \
                   or a spline yet",
        },
        (Plane, Spheroid) | (Spheroid, Plane) => PairRoute {
            rung: Rung::Closed,
            implemented: true,
            note: "a plane×spheroid cut is a parallel's Circle or the closed-form \
                   Ellipse (plane_spheroid_section); the tangent gap is a POINT — \
                   classification data, refused as a carrier",
        },
        // ---- A spheroid and a curved kind: no section lane yet. ----
        (Spheroid, Cylinder | Cone | Sphere | Spheroid | Torus | Spindle | Nurbs | Approx)
        | (Cylinder | Cone | Sphere | Torus | Spindle | Nurbs | Approx, Spheroid) => PairRoute {
            rung: Rung::General,
            implemented: false,
            note: "a spheroid has no section lane with a curved operand yet",
        },
    }
}

/// **The table asked about a POSE**, not a kind pair: [`route`]'s arm
/// for the two surfaces' kinds, with `implemented` narrowed to whether
/// THAT arm serves THESE two surfaces as they stand.
///
/// [`route`] answers per kind pair, and an implemented arm is
/// configuration-scoped: coaxial cone×cylinder, apex-through or
/// axis-normal plane×cone, equal-radius crossing or parallel
/// cylinder×cylinder. A consumer that
/// gates on the kind pair admits every other pose of those pairs as
/// though a closed form were wired for it. This asks the arm itself —
/// the pair's own section function, which runs its configuration
/// trileans before any rung — and reads its routing verdict back:
///
/// - the arm classifies the pose (any `Ok`) ⇒ `implemented` stands;
/// - the arm refuses [`SectionError::RoutesToGeneralRung`] ⇒ the pose
///   routes to an arm that has not retired, so `implemented` is
///   `false` and `note` is the arm's own grounds;
/// - an in-band trilean ⇒ [`SectionError::Escalated`], returned: the
///   pose cannot be told from its neighbour at this ε;
/// - a ruling sweep or a torus gap's out of cells ⇒ [`SectionError::Spent`],
///   returned: the pose is not classified, and no band is why.
///
/// **Only ROUTING is read, and only a CLASSIFIED pose is served.** An
/// arm that classifies the pose and then refuses its mint — a locus
/// past `extent`, a coincidence, a carrier the conic constructor
/// declines — has still said the pose is its own, and `implemented`
/// stands; what it would not mint is that arm's refusal to give, not
/// this question's. An arm that refuses BEFORE its pose trileans run —
/// a cone's aperture guard ([`SectionError::ConeAtTheBand`]), or a
/// spline's operand ([`SectionError::DegenerateOperand`]) — has
/// classified nothing, and the pose is not served: a gate must not
/// admit what it cannot classify. `note` is then the guard's own text,
/// or this function's statement where the arm's refusal carries none.
///
/// Plane×cylinder, plane×sphere, sphere×sphere and plane×cone read
/// their closed forms, which classify every pose they do not escalate:
/// plane×cone at `reach` levered from the apex, not over the section
/// value's ball, which overstates an edge's reach (the value serves the
/// Boolean, which reads it over the region the pair's faces can share);
/// cylinder×sphere and sphere×torus read their decided poses. Plane×NURBS with
/// plane×Approx over its fit, and NURBS×NURBS with every Approx pairing
/// over its fits, serve every pose: their section is read whole through
/// the march door, which no pose decides ahead of. Every other pair with
/// a cone or a torus side, plane×plane and every spindle pair read the
/// section value ([`crate::pair_section()`]), which serves every pose its
/// pose decision classifies, a general one through its march; one the
/// value cannot account for is not served. A pose it reads elsewhere is
/// read through the door it names ([`crate::ClosedDoor::read`], across
/// [`crate::DoorReach::Region`]: plane×plane's parallelism levered at the
/// reach's ball), served where that door classifies it and not served
/// where it names none (two cones through one apex, a pair with no
/// section lane). Cone×cylinder reads the section value too, which
/// decides the coaxial pose on [`cone_cylinder_section`]'s rows, read
/// over the region from the apex, and builds every other pose;
/// plane×torus reads the section value's pose, whose
/// closed-form question is asked over the torus's ball and not at
/// `reach`, so the gate and every other reader of the pose read it one
/// way ([`crate::PlaneTorusPose::closed_form`]). A coaxial cone×torus is
/// the exception: the value decides it coaxial over the torus's ball, and
/// its door ([`cone_torus_section`]) reads `SectionPoseRead::ConeTorusParallel` again at
/// the reach from the farther anchor, so an in-band tilt the value read
/// coaxial can escalate or refuse here, not monotonically in the tilt
/// (`work/sectcone/the-cone-torus-coaxial-pose-is-decided-twice-and-counted-three-times.md`).
/// Every unimplemented pair answers
/// [`route`] unchanged. The match is
/// exhaustive with no wildcard, as [`route`]'s is, so a kind added to
/// the table is a compile-time visit here too.
///
/// `reach` is what the consumer needs the pose read over: an edge over
/// its span ([`Reach::Region`]), the one variant its callers hand it,
/// levered by its cover's far distance from a pivot
/// ([`Reach::lever_from`]: exact on a segment and a circle arc; on an
/// ellipse arc over `Δt` no more than `(1 − cos(min(Δt, τ)/8))·a` past
/// the arc's own, `a` the larger semi-axis, as `span_reach_hunt`
/// guards). The arms that take a scalar extent read
/// their pose at an ANCHOR (a cone's apex, a sphere's or torus's
/// centre) and get its lever from there (a tilt `θ` displaces the locus
/// by `θ·extent` there); the plane×cone arm takes the reach and levers
/// it from its apex the same way. A cylinder has no anchor:
/// its origin is any point of its axis, so a lever from it overstates
/// the reach without bound, and the section value reads cone×cylinder's
/// pose at the apex. The cylinder pair reads it from its axes' feet
/// ([`cylinder_cylinder_section`]). No lever is a ball around the edge:
/// on a two-sided trilean whose definite side is the SERVED class, a
/// lever past the consumed extent decides an in-band reading as served
/// (a near-parabola read as an ellipse).
///
/// # Errors
///
/// [`SectionError::Escalated`] — a pose trilean (or an operand guard)
/// in the band. [`SectionError::Spent`] — a ruling sweep that read
/// all the cells it may. [`SectionError::WrongLane`] only if this dispatch
/// itself is wrong — it names each arm's seats in the arm's order — so
/// it is a kernel bug, returned typed rather than read as a verdict.
/// Nothing else is returned.
pub fn route_pose<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> Result<PairRoute, SectionError> {
    use SurfaceKind::{
        Approx, Cone, Cylinder, EllipticCylinder, Nurbs, Plane, Sphere, Spheroid, Spindle, Torus,
    };
    let (ka, kb) = (a.kind(), b.kind());
    let arm = route(ka, kb);
    // The value's answer: its section, or the door it reads the pose
    // through elsewhere.
    let on_the_value =
        || match crate::pair_section(a, b, Some(reach.ball()), None::<geom_core::NoLane>, band)? {
            crate::SectionRead::Built(_) => Ok(()),
            crate::SectionRead::Elsewhere(door) => door
                .read(a, b, crate::DoorReach::Region(reach), band)
                .map(drop),
        };
    let verdict = match (ka, kb) {
        (Plane, Cylinder) => plane_cylinder_section(a, b, reach, band).map(drop),
        (Cylinder, Plane) => plane_cylinder_section(b, a, reach, band).map(drop),
        (Plane, Sphere) => plane_sphere_section(a, b, band).map(drop),
        (Sphere, Plane) => plane_sphere_section(b, a, band).map(drop),
        (Plane, Spheroid) => plane_spheroid_section(a, b, band).map(drop),
        (Spheroid, Plane) => plane_spheroid_section(b, a, band).map(drop),
        (Sphere, Sphere) => sphere_sphere_section(a, b, band).map(drop),
        (Plane, Torus) | (Torus, Plane) => torus_pose(crate::PlaneTorusPose::decide(a, b, band)),
        (Plane, Cone) => plane_cone_section(a, b, reach, band).map(drop),
        (Cone, Plane) => plane_cone_section(b, a, reach, band).map(drop),
        (Plane, Plane)
        | (Cone, Cylinder | Cone | Sphere | Torus | Nurbs | Approx | Spindle)
        | (Cylinder | Sphere | Torus | Nurbs | Approx, Cone)
        | (Cylinder, Torus)
        | (Torus, Cylinder | Torus)
        | (Spindle, Plane | Cylinder | Cone | Sphere | Torus | Spindle | Nurbs | Approx)
        | (Plane | Cylinder | Sphere | Torus | Nurbs | Approx, Spindle)
        | (EllipticCylinder, Plane | Cone | Sphere | Spheroid | Torus | Spindle | Nurbs | Approx)
        | (Plane | Cone | Sphere | Spheroid | Torus | Spindle | Nurbs | Approx, EllipticCylinder)
        | (Spheroid, Cylinder | Cone | Sphere | Spheroid | Torus | Spindle | Nurbs | Approx)
        | (Cylinder | Cone | Sphere | Torus | Spindle | Nurbs | Approx, Spheroid) => on_the_value(),
        (Sphere, Torus) | (Torus, Sphere) => torus_pose(crate::SphereTorusPose::decide(a, b, band)),
        (Cylinder, Sphere) | (Sphere, Cylinder) => {
            match crate::CylinderSpherePose::decide(a, b, band) {
                Some(pose) => pose.map(drop).map_err(SectionError::from),
                None => Err(SectionError::WrongLane {
                    expected: "a cylinder and a sphere",
                }),
            }
        }
        (Cylinder | EllipticCylinder, Cylinder)
        | (Cylinder, EllipticCylinder)
        | (EllipticCylinder, EllipticCylinder) => {
            match crate::CylinderCylinderPose::decide(a, b, reach, band) {
                Some(pose) => pose.map(drop),
                None => Err(SectionError::WrongLane {
                    expected: "two cylinders",
                }),
            }
        }
        // Every pose served: the spline arms read their section whole
        // through the march door, which no pose decides ahead of.
        (Plane, Nurbs | Approx) | (Nurbs | Approx, Plane) | (Nurbs | Approx, Nurbs | Approx) => {
            Ok(())
        }
        // Unimplemented at the kind level: `route`'s answer stands.
        (Cylinder | Sphere | Torus, Nurbs | Approx)
        | (Nurbs | Approx, Cylinder | Sphere | Torus) => Ok(()),
    };
    let refused = |note| {
        Ok(PairRoute {
            implemented: false,
            note,
            ..arm
        })
    };
    match verdict {
        // Classified: the arm names the pose as its own, whatever it
        // then says about minting it.
        Ok(())
        | Err(
            SectionError::CoincidentSurfaces
            | SectionError::Carrier(_)
            | SectionError::Size { .. }
            | SectionError::Spiric(_)
            | SectionError::Pinched { .. }
            | SectionError::Unordered { .. },
        ) => Ok(arm),
        Err(SectionError::RoutesToGeneralRung { why, .. }) => refused(why),
        // Refused BEFORE the pose was classified: an operand guard the
        // arm runs ahead of its pose trileans. The pose is unknown, and
        // a gate must not admit what it cannot classify.
        Err(
            SectionError::DegenerateOperand { what } | SectionError::ConeAtTheBand { what, .. },
        ) => refused(what),
        // The section value's readings of the pose disagree: the pose is
        // not classified, and a gate must not admit what it cannot
        // classify.
        Err(SectionError::Unaccounted { .. }) => refused(
            "the section value's readings of this pose disagree, so the pose is not classified",
        ),
        Err(
            e @ (SectionError::Escalated(_)
            | SectionError::ApexStandOff(_)
            | SectionError::Spent(_)
            | SectionError::WrongLane { .. }
            | SectionError::NoMarch { .. }
            | SectionError::NoRegion { .. }),
        ) => Err(e),
    }
}

/// A torus pair's pose, decided ([`crate::pair_section::torus`]): any
/// decided pose is classified, and its refusal is the value's.
fn torus_pose<P>(decided: Option<Result<P, crate::TorusPoseRefusal>>) -> Result<(), SectionError> {
    match decided {
        Some(pose) => pose.map(drop).map_err(SectionError::from),
        None => Err(SectionError::WrongLane {
            expected: "a torus pair in the torus arm's seats",
        }),
    }
}

// ---------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------

/// **What a section left undecided** ([`SectionError::Escalated`]): the
/// reading, and which of a consumer's questions it answers. Only this
/// crate builds one, from the refusal of a reading its section doors make.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SectionMargin {
    reading: Indeterminate,
    about: SectionQuestion,
}

/// What an undecided section reading is about, for a consumer that asks
/// its own question of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionQuestion {
    /// Whether two cylinders' axes are parallel ([`CcDecision::Parallel`]).
    AxesParallel,
    /// Anything else of how the two surfaces meet.
    Pose,
}

impl SectionMargin {
    /// The undecided reading.
    #[must_use]
    pub const fn reading(&self) -> Indeterminate {
        self.reading
    }

    /// What it is about.
    #[must_use]
    pub const fn about(&self) -> SectionQuestion {
        self.about
    }

    pub(crate) const fn pose(reading: Indeterminate) -> Self {
        Self {
            reading,
            about: SectionQuestion::Pose,
        }
    }

    /// A margin a row states.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub const fn fixture(reading: Indeterminate, about: SectionQuestion) -> Self {
        Self { reading, about }
    }
}

/// Reads as the reading it holds.
impl core::ops::Deref for SectionMargin {
    type Target = Indeterminate;

    fn deref(&self) -> &Indeterminate {
        &self.reading
    }
}

/// Typed refusal of a section function — D4 ¶3: actionable, closed.
#[derive(Clone, Debug, PartialEq)]
pub enum SectionError {
    /// The caller routed a pair to the wrong arm (kind mismatch) — a
    /// caller bug, loudly typed rather than assumed away.
    WrongLane {
        /// What the arm expected.
        expected: &'static str,
    },
    /// A within-pair degeneracy trilean landed in the ambiguity band
    /// or poisoned (F6): the operand pair is ill-conditioned at this ε.
    Escalated(SectionMargin),
    /// **How far a plane's section of a cone starts or reaches from the
    /// apex is in band** (`SectionPoseRead::PlaneConeApexPoint`, `SectionPoseRead::PlaneConeApexPair`,
    /// `SectionPoseRead::PlaneConeApexTangent`): the plane through the apex lane stands
    /// off the apex by a gap whose reach over the section's sine the band
    /// parts neither from the apex outcome nor from the conic. It ends in
    /// [`APEX_STAND_OFF`]'s levers.
    ApexStandOff(Indeterminate),
    /// The configuration routes to the general rung — a documented arm
    /// decision (no runtime fallback exists; C5). The general rung is
    /// implemented; its arms retire one at a time, so a pair reaching
    /// here is one whose arm has not retired.
    RoutesToGeneralRung {
        /// The pair, for the message.
        pair: &'static str,
        /// The routing grounds.
        why: &'static str,
    },
    /// A pair with no bounded side was asked with no region to read it
    /// over ([`crate::pair_section()`]): a defect at the caller, which
    /// holds the pair's region, its own or the operation's, as it holds its
    /// band.
    NoRegion {
        /// The pair, for the message.
        pair: &'static str,
    },
    /// An operand of a spline's section is not one its form reads.
    /// `what` carries the whole finding.
    ///
    /// Mixed, so it aborts ([`Self::refusal`]): a poisoned height beside
    /// a partner the form does not read.
    DegenerateOperand {
        /// What is wrong with the operand.
        what: &'static str,
    },
    /// A cone's aperture guard decided `Zero`: at this band the cone
    /// stands on its convention's edge (a half-angle at zero or a right
    /// angle), where a tighter band may part it, so it stands and ends as
    /// the cone's aperture decided on that margin does
    /// (`crate::ssi::CONE_APERTURE`): a cone moved clearly inside its
    /// convention, or the tolerance the margin sizes.
    ConeAtTheBand {
        /// Which clause of the convention failed, and on what.
        what: &'static str,
        /// The magnitude decided `Zero`, in metres over the extent the
        /// section reads the cone on.
        at: crate::recourse::Classified,
    },
    /// The two surfaces are coincident (coaxial equal-radius cylinders):
    /// a same-surface locus is a coincidence to declare/merge, never an
    /// intersection curve.
    CoincidentSurfaces,
    /// The conic carrier constructor refused (near-circular tilt or a
    /// degenerate axis) — the constructor is the one deciding door for
    /// axis ordering (spec §1) and its verdict stands.
    Carrier(EllipseInvalid),
    /// A size the arm computed for its section curve is no size
    /// ([`geom_core::Size`]'s mint), after the arm's pose decided the
    /// curve exists: unbounded, or not a number, where the closed form's
    /// value is past what the representation carries (an overflow, or a
    /// quotient of two), and otherwise a mint disagreeing with the pose
    /// that decided it.
    Size {
        /// Which size, in the arm's words.
        what: &'static str,
        /// The mint's refusal.
        refusal: SizeRefusal,
    },
    /// The spiric carrier constructor refused a configuration the arm
    /// classified as its own — the constructor is the one deciding door
    /// for the spiric's regime and its verdict stands.
    Spiric(SpiricInvalid),
    /// A closed-form count read a margin `Zero`, or took a reading as a
    /// tangency, where the pose was decided transverse: the count's
    /// components pinch there, named, and are not counted.
    Pinched {
        /// The reading.
        predicate: geom_core::Predicate,
    },
    /// A crossing of the carriers the closed form cannot place on either
    /// side of a line it reads the section by, named: the side decided
    /// `Zero`, so a tighter band may place it (an undecided side is
    /// [`Self::Escalated`]).
    Unordered {
        /// The reading.
        predicate: geom_core::Predicate,
    },
    /// A plane and a spline's section is a march, and the reader handed
    /// no march door ([`crate::pair_section`](fn@crate::pair_section)): the scalar named
    /// does not march.
    NoMarch {
        /// The scalar.
        scalar: &'static str,
    },
    /// A cap of the kernel's was reached with the section still being
    /// read, and no margin stands in the band: the sweep along a ruled
    /// operand's rulings, or of a torus's turn for the gap to its partner
    /// ([`crate::TorusPoseRefusal::Spent`]), read all the cells it may with
    /// one no test settled and which it could still split (a sweep that
    /// could split no further is [`Self::Escalated`]); a whole reading's
    /// search spent its cells; or its image of an arc on a spline wall ran
    /// out of its work ([`crate::WallImageStop::Spent`]).
    Spent(geom_core::work::RanOut),
    /// A spline section's whole reading (C3's `all()`) refused for a
    /// cause other than a tangency or a graze: its accounting did not
    /// close, or a branch did not certify.
    Unaccounted {
        /// The reading's refusal, rendered.
        cause: String,
    },
}

impl SectionError {
    /// An undecided reading of how the two surfaces meet.
    pub(crate) fn undecided<D: geom_core::decision::Decision>(why: Escalation<D>) -> Self {
        Self::undecided_on(why.erased())
    }

    /// [`Self::undecided`], for a door below that answers with the reading
    /// alone.
    pub(crate) const fn undecided_on(reading: Indeterminate) -> Self {
        Self::Escalated(SectionMargin::pose(reading))
    }

    /// The axes of two cylinders, undecided for parallel
    /// ([`cylinder_axes_parallel_reported`]).
    pub(crate) const fn axes_undecided(reading: Indeterminate) -> Self {
        Self::Escalated(SectionMargin {
            reading,
            about: SectionQuestion::AxesParallel,
        })
    }
}

impl<D: geom_core::decision::Decision> From<ApertureRefusal<D>> for SectionError {
    fn from(refusal: ApertureRefusal<D>) -> Self {
        match refusal {
            ApertureRefusal::AtTheBand { what, at } => Self::ConeAtTheBand { what, at },
            ApertureRefusal::Undecided(why) => Self::undecided(why),
        }
    }
}

impl From<EllipseInvalid> for SectionError {
    fn from(e: EllipseInvalid) -> Self {
        Self::Carrier(e)
    }
}

impl SectionError {
    /// **The undecided margin this refusal carries**: the section's own
    /// escalation, a radius's, or a carrier constructor's
    /// ([`EllipseInvalid::escalation`], [`SpiricInvalid::escalation`], a
    /// frame's undecided length among them), and a cone's aperture decided
    /// `Zero` where a tolerance may part it; `None` for every other cause.
    /// The one read a caller routing a section refusal as an escalation
    /// takes.
    #[must_use]
    pub fn escalation(&self) -> Option<Indeterminate> {
        // Read off the ladder's standing ([`Self::refusal`]), the one
        // place the escalation set is spelled: its margin.
        match self.refusal() {
            Ok(geom_core::ladder::Refusal::Margin(diag)) => Some(diag),
            _ => None,
        }
    }

    /// **What this refusal is to a ladder** ([`geom_core::ladder::Refusal`]),
    /// per cause and exhaustive, so a cause added here states its
    /// standing before it compiles: an escalation by its margin, a
    /// reading the band may part in band, an arm not built (or not built
    /// that far) a limit, and a caller's defect, an invalid operand or a
    /// constructor that disagrees with its arm an abort.
    ///
    /// **A cause that mixes classes stands as an abort**, since a ladder
    /// must never read past what may be a fault or an in-band
    /// coincidence: [`Self::DegenerateOperand`] (a poisoned height beside
    /// a partner the form does not read), [`Self::Pinched`] (a tangency decided `Zero`
    /// beside readings that drop an undecided margin) and
    /// [`Self::Unaccounted`] (an accounting that did not close beside a
    /// branch that did not certify).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a caller's defect, an invalid
    /// operand, a constructor's disagreement or a mixed cause.
    pub fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::{Aborts, Refusal};
        match self {
            Self::Escalated(margin) => Ok(Refusal::Margin(margin.reading)),
            Self::ApexStandOff(diag) | Self::Spiric(SpiricInvalid::Escalated(diag)) => {
                Ok(Refusal::Margin(*diag))
            }
            // A constructor's frame whose length the band left undecided
            // is a margin, as the sizes' are ([`Self::escalation`]).
            Self::Carrier(EllipseInvalid::Frame(geom_core::OrthonormalizeError {
                error: geom_core::UnitVec3Error::Escalated(diag),
                ..
            }))
            | Self::Spiric(SpiricInvalid::Frame(geom_core::OrthonormalizeError {
                error: geom_core::UnitVec3Error::Escalated(diag),
                ..
            })) => Ok(Refusal::Margin(*diag)),
            // A tighter band may part each.
            Self::CoincidentSurfaces | Self::Unordered { .. } => Ok(Refusal::InBand),
            Self::ConeAtTheBand { at, .. } => crate::ssi::CONE_APERTURE.standing(
                crate::recourse::RefusedArm::Zero(*at),
                // reads-at: build — the operation that asked for the section reads its refusal
                crate::recourse::Reading::Build,
            ),
            // An arm not built, or not built that far (row 2). `Limit`
            // until row 2 is typed (`Refusal::Unbuilt`,
            // `work/standing/row-2-is-a-typed-standing-in-code.md`).
            Self::RoutesToGeneralRung { .. } | Self::NoMarch { .. } => Ok(Refusal::Limit),
            // The kernel's own cap, which no call hands a factor
            // ([`geom_core::work::Allowed::fixed`]), so it is no
            // [`Refusal::Capped`].
            Self::Spent(_) => Ok(Refusal::Unsettled),
            // A section curve past what the representation carries (row
            // 1(b), no margin): unbounded, or a quotient of two overflows.
            Self::Size {
                refusal: SizeRefusal::Unbounded { .. } | SizeRefusal::NaN,
                ..
            } => Ok(Refusal::Limit),
            // A caller's defect (row 4), and a constructor refusing what
            // its arm classified as its own: two readings that disagree.
            Self::WrongLane { .. }
            | Self::NoRegion { .. }
            | Self::Carrier(EllipseInvalid::Frame(_))
            | Self::Size {
                refusal: SizeRefusal::Zero { .. } | SizeRefusal::Negative { .. },
                ..
            }
            | Self::Spiric(SpiricInvalid::Frame(_))
            | Self::Spiric(
                SpiricInvalid::ThroughAxis
                | SpiricInvalid::NotTwoOvals
                | SpiricInvalid::FrameNotOrthogonal,
            ) => Err(Aborts),
            // Mixed (above).
            Self::DegenerateOperand { .. } | Self::Pinched { .. } | Self::Unaccounted { .. } => {
                Err(Aborts)
            }
        }
    }
}

/// Every arm carries its own recourse, so its text is the same at every
/// door that reads it.
impl SectionError {
    fn write(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::WrongLane { expected } => write!(
                f,
                "the section was dispatched to the arm for {expected}, not this pair's. {}",
                crate::ssi::WRONG_LANE_RECOURSE
            ),
            // The Indeterminate Display carries the shared two-tolerance
            // recourse (S6) exactly once.
            Self::Escalated(margin) => write!(
                f,
                "the two surfaces' configuration is ill-conditioned at this tolerance: {}",
                margin.reading
            ),
            Self::ApexStandOff(diag) => write!(
                f,
                "{APEX_STAND_OFF_SUBJECT} is undecided: {}",
                diag.payload()
            ),
            Self::RoutesToGeneralRung { pair, why } => write!(f, "the {pair} section: {why}"),
            Self::NoRegion { pair } => write!(
                f,
                "the {pair} section has no bounded side and was asked with no region to \
                 read it over. {}",
                crate::ssi::WRONG_LANE_RECOURSE
            ),
            Self::DegenerateOperand { what } => {
                write!(f, "a section operand is degenerate: {what}")
            }
            Self::ConeAtTheBand { what, at } => write!(
                f,
                "a section's cone stands on the edge of its convention at this \
                 tolerance: {what}. {}",
                crate::ssi::CONE_APERTURE.recourse(
                    crate::recourse::RefusedArm::Zero(*at),
                    // reads-at: build — the operation that asked for the section reads its refusal
                    crate::recourse::Reading::Build,
                )
            ),
            // Raised by the cylinder×cylinder and sphere×sphere tables
            // only. The chord join reads plane-inclusive pairs and never
            // meets it; where a Boolean could (coincident operands), a
            // declaration is exactly the lever, so the shared recourse
            // is the true one.
            Self::CoincidentSurfaces => write!(
                f,
                "the surfaces are coincident (the same cylinder or the same sphere), so \
                 they share a surface rather than meet along a curve. {}",
                geom_core::MOVE_RECOURSE
            ),
            Self::Carrier(e) => write!(f, "the section's curve refused: {e}"),
            Self::Size { what, refusal } => write!(
                f,
                "the section's {what} is no size ({refusal}): the curve the pose decided is \
                 past what the representation carries. Recourse: move the surfaces closer \
                 to the origin or to each other's scale"
            ),
            Self::Spiric(e) => write!(f, "the section's spiric refused: {e}"),
            Self::Pinched { predicate } => write!(
                f,
                "the section's components pinch where its closed form counts them \
                 (`{predicate}`), so their count is not certified. Recourse: move one surface \
                 so the two clearly cross or clearly part there"
            ),
            Self::Unordered { predicate } => write!(
                f,
                "the section's closed form cannot place a crossing of the two surfaces on \
                 either side of the line it reads the section by (`{predicate}`). Recourse: \
                 move one surface a little so the crossing stands clear of that line"
            ),
            Self::NoMarch { scalar } => write!(
                f,
                "the section of a plane and a spline surface is read by marching it, which \
                 the `{scalar}` scalar does not do. Recourse: run the operation at `f64`"
            ),
            Self::Spent(cap) => write!(
                f,
                "the section was not read whole: {cap} with the reading unfinished. {}",
                geom_core::KERNEL_LIMIT_RECOURSE
            ),
            Self::Unaccounted { cause } => write!(
                f,
                "the section of a plane and a spline surface was not read whole: {cause}"
            ),
        }
    }
}

impl core::fmt::Display for SectionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.write(f)
    }
}

/// Every arm ends itself, so no door adds an ending.
impl crate::recourse::Ended for SectionError {
    fn ended(&self, door: crate::recourse::ReadAt) -> String {
        match self {
            Self::ApexStandOff(diag) => apex_stand_off_ending(diag, door),
            _ => self.to_string(),
        }
    }
}

/// **The apex stand-off decision** ([`SectionError::ApexStandOff`]): a
/// size the user may intend, passing on any definite reading. Its lever
/// states the plane through a point at or near the apex, which the apex
/// lane reads as the apex outcome; on a band-decided arm a smaller
/// tolerance, where a run admits one, serves the stored plane's conic,
/// and where none does the ending says so and quotes none.
pub const APEX_STAND_OFF: crate::recourse::SizedDecision = crate::recourse::SizedDecision {
    lever: "state the plane through a point at or near the cone's apex",
    size: "distance of the section from the apex",
    passes: geom_core::SizedPass::AnySign,
    side: crate::recourse::RefusedSide::Lever,
    no_size: None,
};

/// [`SectionError::ApexStandOff`]'s sentence at `at`.
fn apex_stand_off_ending(diag: &Indeterminate, at: impl Into<crate::recourse::ReadAt>) -> String {
    diag.undecided(
        APEX_STAND_OFF_SUBJECT,
        APEX_STAND_OFF.recourse(crate::recourse::RefusedArm::Undecided(diag), at),
    )
    .to_string()
}

/// What [`SectionError::ApexStandOff`] leaves undecided.
const APEX_STAND_OFF_SUBJECT: &str =
    "how far a plane's section of a cone starts or reaches from its apex";

impl std::error::Error for SectionError {}

// ---------------------------------------------------------------------
// plane × cylinder (spec §3.1)
// ---------------------------------------------------------------------

/// The classified plane×cylinder section — every configuration's
/// closed form (the trileans run before any rung, C5).
#[derive(Clone, Debug)]
pub enum PlaneCylinderSection<T: Real> {
    /// Generic tilt: the exact `Ellipse` (rung 2) — semi-major
    /// `r/|cos φ|` along the axis' in-plane shadow, semi-minor `r`
    /// along `axis × normal`, centered where the axis pierces the
    /// plane. Zero-residual-by-construction (both implicit forms
    /// vanish identically in ℝ on the constructed locus).
    TiltedEllipse(Curve3<T>),
    /// Axis ∥ normal: the rung-1 rim `Circle` (the M2 case, unchanged —
    /// carrier axis is the CYLINDER axis, u_ref the cylinder's seam).
    Rim(Curve3<T>),
    /// Axis in-plane, axis-to-plane gap definitely < r: two rulings,
    /// each along the cylinder's stored axis (nonzero at rest, tier 3's
    /// check 1), as is [`Self::TangentLine`].
    ParallelLines {
        /// The ruling on the `+axis×normal`-ish side.
        l1: Curve3<T>,
        /// The other ruling.
        l2: Curve3<T>,
    },
    /// Axis in-plane, gap coincident with r: the tangency ruling —
    /// **classification data, not a constructible edge** (C7: tangent
    /// loci are `TangentIntersection` territory, M5 PR 9; section
    /// consumers refuse typed). The same ruling is the witness
    /// [`crate::tangent_locus`] mints for a declared `Tangent` pair: a
    /// line the declaration is verified along, never an edge.
    TangentLine(Curve3<T>),
    /// Axis in-plane, gap definitely > r: no intersection.
    Empty,
}

/// **A section class read as a lane choice** (D3,
/// `[verdicts.consumers]`): the margin `name` read Zero where it shows
/// the closed form's class, which the form's data rest on
/// ([`Decide::resting_on`]), and `None` where the general lane serves — on a definite
/// reading, and on one in band, which says only that the class is not
/// shown. The general lane's certificate does not rest on the class, so
/// nothing is recorded and no tolerance is offered. A margin with no
/// reading to take refuses: a poisoned one, and an enclosure straddling
/// a boundary, which a narrower box decides and on which the general
/// lane's frame (the tilt's own direction) is not yet defined.
pub(crate) fn closed_form_shown<N: geom_core::decision::Names, T: Decide>(
    name: N,
    margin: Margin<T>,
    band: Band,
) -> Result<Option<MarginDiag>, N::Escalation> {
    match decide_reported(name, margin, band) {
        Ok(decided) => Ok(decided.at_zero()),
        Err(cause) if geom_core::ladder::in_band(&N::erase(cause)) => Ok(None),
        Err(cause) => Err(cause),
    }
}

/// Classifies and constructs the plane×cylinder section (spec §3.1).
///
/// `reach` is where the section is consumed ([`Reach`]). The axis-in-plane
/// rows read at the foot of its point on the cylinder's axis, so where
/// the carrier's origin is stored does not enter them.
///
/// Trileans, in order (named lever arms per D4 ¶1). The rim is stated
/// at exactly the cylinder's radius, a positive length by its witness
/// ([`geom::Radius`]):
///
/// 1. `SectionPoseRead::PlaneCylinderParallel` — margin `c·lever`, `c = axis·normal`,
///    the axis' angle off the plane levered over `reach` from the
///    rulings' hinge, the line through the foot's projection on the
///    plane: the consumed region's axial distance from the hinge's
///    station (`hinge_lever`), plus its distance across the
///    wall from the hinge at second order (`turn_lever`): Zero
///    ⇒ the axis lies in the plane
///    (the parallel degenerate lane, step 2); definite ⇒ a bounded cut
///    (step 3).
/// 2. `SectionPoseRead::PlaneCylinderGap` — margin `r − |signed axis-to-plane gap|` at
///    the foot (meters), read across the reach with step 1's tilt
///    displacement beside it ([`decide_across_reported`]; `SectionPoseRead::PlaneCylinderGapFloor`
///    decides the definite side): Positive ⇒
///    [`PlaneCylinderSection::ParallelLines`], Zero ⇒
///    [`PlaneCylinderSection::TangentLine`], Negative ⇒
///    [`PlaneCylinderSection::Empty`].
/// 3. `SectionPoseRead::PlaneCylinderRim` — margin `‖axis×normal‖·r` (the tilt angle's
///    sine, metered at the rim radius), a lane choice
///    ([`closed_form_shown`]): Zero ⇒
///    [`PlaneCylinderSection::Rim`]; in band or definite ⇒
///    [`PlaneCylinderSection::TiltedEllipse`], however near-circular:
///    this row is the one decision of the section's kind.
///
/// # Errors
///
/// [`SectionError`] — wrong-lane kinds, in-band escalations (F6), or a
/// carrier-constructor refusal.
pub fn plane_cylinder_section<T: Decide>(
    plane: &impl SectionPlane<T>,
    cylinder: &Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> Result<PlaneCylinderSection<T>, SectionError> {
    plane_cylinder_section_read(plane, cylinder, reach, band).map(|(section, _)| section)
}

/// [`plane_cylinder_section`], with `SectionPoseRead::PlaneCylinderParallel`'s verdict
/// at `reach`: Zero on the rulings' lane, definite on the conic lane. It
/// is the one row that reads the reach and parts the two lanes, for a
/// caller that reads the section at two reaches bracketing what it
/// consumes and must say what the two readings were where they part.
///
/// # Errors
///
/// As [`plane_cylinder_section`].
pub fn plane_cylinder_section_read<T: Decide>(
    plane: &impl SectionPlane<T>,
    cylinder: &Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> Result<(PlaneCylinderSection<T>, Decided), SectionError> {
    plane_cylinder_classified(plane, cylinder, reach, band)
        .map(|(section, parallel, _)| (section, parallel))
}

/// **A size the arm's pose decided exists**, minted
/// ([`geom_core::Size::new`]): a refusal is [`SectionError::Size`], naming
/// `what`.
pub(crate) fn section_size<T: Real>(x: T, what: &'static str) -> Result<Size<T>, SectionError> {
    Size::new(x).map_err(|refusal| SectionError::Size { what, refusal })
}

/// A row that decided a section's class, and the margin it decided on.
pub(crate) type DecidingRow = (geom_core::Predicate, MarginDiag);

/// [`plane_cylinder_section_read`], with the row `SectionPoseRead::PlaneCylinderGap` and
/// the margin it decided `Zero` on, where the section is the tangent
/// ruling.
pub(crate) fn plane_cylinder_classified<T: Decide>(
    plane: &impl SectionPlane<T>,
    cylinder: &Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> Result<(PlaneCylinderSection<T>, Decided, Option<DecidingRow>), SectionError> {
    let (pc, cylinder_frame) = plane_cylinder_data(plane, cylinder)?;
    let (parallel, ruled) =
        plane_cylinder_ruled_read(&pc, reach, band).map_err(SectionError::undecided_on)?;
    if let Some(ruled) = ruled {
        let (section, tangent) = match ruled {
            RuledSection::ParallelLines { l1, l2, .. } => {
                (PlaneCylinderSection::ParallelLines { l1, l2 }, None)
            }
            RuledSection::TangentLine { line, gap } => (
                PlaneCylinderSection::TangentLine(Curve3::Line(line)),
                Some((PC_PARALLEL_GAP[0].erased(), gap)),
            ),
            RuledSection::Empty { .. } => (PlaneCylinderSection::Empty, None),
        };
        return Ok((section, parallel, tangent));
    }
    let PlaneCylinder { q, n, o, a, r } = pc;
    let r_len = r.get();
    // Bounded cut: rim circle vs tilted ellipse.
    let c = a.get().dot(n);
    let sin_vec = a.get().cross(n);
    let sin_norm = sin_vec.norm();
    let t_star = (T::zero() - geom::plane_offset(q, n, o)) / c;
    let center = o + a.get() * t_star;
    let section = if let Some(square) = closed_form_shown(
        SectionPoseRead::PlaneCylinderRim,
        Margin::levered(sin_norm, crate::uniform_curvature_arm(cylinder)),
        band,
    )
    .map_err(SectionError::undecided)?
    {
        // The cylinder's own frame at the rim's centre: held, so nothing
        // is decided or re-squared.
        PlaneCylinderSection::Rim(resting_on(
            &Curve3::Circle(geom::Circle::new(cylinder_frame.with_origin(center), r)),
            square,
        ))
    } else {
        let u_major = tilted_section_major(n, sin_vec);
        let (anchor, phase) = tilted_section_anchor(&pc, reach, u_major);
        let e = Curve3::ellipse_anchored_at(
            anchor,
            n,
            u_major,
            (
                // `SectionPoseRead::PlaneCylinderParallel` decided `c` off zero and
                // `|c| ≤ 1`, so `r/|c| ≥ r`: a size wherever it is bounded.
                section_size(r_len / c.abs(), "tilted ellipse's major semi-axis")?,
                // The minor semi-axis is the cylinder's radius witness.
                r,
            ),
            phase,
        )?;
        PlaneCylinderSection::TiltedEllipse(e)
    };
    Ok((section, parallel, None))
}

/// **Where a cylinder's tilted section is held on its arc**: its point
/// on the ruling level with the reach's pivot `f` on the axis
/// ([`Reach::foot_on`]), held off its major vertices, and that point's
/// eccentric anomaly from the major direction `u_major` as its
/// `(cos θ₀, sin θ₀)`.
///
/// Level with `f`, the section's anomaly has `cos θ = ξ =
/// −(f − q)·n / (r·(ŵ·n))` (`v̂ = n × û` the minor direction,
/// `ŵ = sign(c)·v̂ × a`), read at the pivot's scale: `ξ` divides by
/// `ŵ·n`, of order one, not by the tilt `c`. `cos θ₀` is `ξ` held to
/// `±(1 − |c|/2)`, so `sin θ₀ ≥ √(|c|/2)` and no root of a difference
/// with one widens its enclosure; of the two points, `sin θ₀ ≥ 0`.
/// Where `ξ` is held the anchor steps along its ruling to the plane by
/// `r·(ŵ·n)·(ξ − cos θ₀)/c`, which does divide by the tilt (at most
/// `r/2`, exactly zero unheld; at `Interval` it carries `ξ`'s width
/// `1/|c|` times along the axis,
/// `work/curve/an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval.md`).
/// The anchor stands on the wall and the plane to the rounding of `f`,
/// `r` and the pivot's height, and its pair is its anomaly on the frame
/// minted from `u_major` by construction.
fn tilted_section_anchor<T: Decide>(
    pc: &PlaneCylinder<T>,
    reach: &Reach<T>,
    u_major: Vec3<T>,
) -> (Point3<T>, (T, T)) {
    let &PlaneCylinder { q, n, o, a, r } = pc;
    let (a, r) = (a.get(), r.get());
    let c = a.dot(n);
    let f = reach.foot_on(geom::Line {
        origin: o,
        dir: pc.a,
    });
    let v = n.cross(u_major);
    // copysign-mint: owed — the cone section's in-plane direction turned by the sign of c, the
    // normal's axial component; the nominal census not re-asked since it arrived;
    // work/green/main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling.md
    let w = v.cross(a) * c.unit_sign();
    let wn = w.dot(n);
    let ((c0, s0), s) = held_level(geom::plane_offset(q, n, f), r * wn, c);
    let rho = w * c0 + v * s0;
    (f + rho * r + a * s, (c0, s0))
}

/// **The hold of a cylinder's section on its arc** ([`tilted_section_anchor`],
/// and an elliptic wall's, [`crate::elliptic_wall`]): `gap` the plane's
/// signed offset at the pivot, `support` how far the wall reaches off its
/// axis along the plane's normal, and `c` the axis's component along that
/// normal. `(cos, sin)` of the held point's angle from the wall's farthest
/// ruling along the normal, `cos = −gap/support` level with the pivot and
/// held to `±(1 − |c|/2)`, `sin ≥ 0`; and the step along the axis from the
/// pivot's level to the plane, zero unheld.
pub(crate) fn held_level<T: Decide>(gap: T, support: T, c: T) -> ((T, T), T) {
    let one = T::one();
    let xi = T::zero() - gap / support;
    let held = one - c.abs() * T::from_f64(0.5);
    // `cos θ₀`: `ξ` itself unheld, the hold's own value held (exact, so
    // an enclosure of `ξ` does not reach it twice); `ξ − cos θ₀` is zero,
    // exactly, where `ξ` is not held.
    // copysign-mint: owed — the held cos θ₀ takes ξ's sign; the nominal census not re-asked since
    // it arrived;
    // work/green/main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling.md
    let c0 = (xi.abs() - held).select_le_zero(xi, xi.unit_sign() * held);
    let excess = xi - c0;
    let s0 = ((one - c0) * (one + c0)).max(T::zero()).sqrt();
    ((c0, s0), support * excess / c)
}

/// The major direction of the ellipse a plane of unit normal `n` cuts
/// from a cylinder or cone whose unit axis `a` it meets off square,
/// `sin_vec = a × n` (its norm `s` the tilt's sine, definitely
/// positive): `v × n`, `v` the minor direction `sin_vec / s`. The frame
/// is orthonormal to a few `u` at any tilt and in any frame: `sin_vec`
/// carries about `u` of rounding at norm `s`, so `sin_vec / s` would
/// stand up to `u / s` off the plane and its product with `n` fall short
/// of unit by `(u / s)² / 2`; projecting `sin_vec` onto the plane before
/// normalising leaves `v` within a few `u` of the plane, so `v × n` is
/// unit to a few `u` as well. What is left is the in-plane heading's `u / s`, which turns the
/// ellipse about its centre: a point moves by at most the semi-axes'
/// difference times that angle. The difference is of order `A·s²` on a
/// cylinder and `A·tan²α·s²` on a cone of half-angle `α` (`A` the major
/// semi-axis), so the carrier stands within about `A·s·u` of a
/// cylinder's wall, and `tan²α` times that of a cone's: a few `u` of
/// `A` near square, more on a flat cone tilted toward its parabola.
pub fn tilted_section_major<T: Real>(n: Vec3<T>, sin_vec: Vec3<T>) -> Vec3<T> {
    (sin_vec - n * sin_vec.dot(n)).normalize().cross(n)
}

/// The axis-in-plane answers of [`plane_cylinder_section`]: its
/// `ParallelLines`, `TangentLine` and `Empty`, the only three steps 1–2
/// can reach.
#[derive(Clone, Debug)]
pub(crate) enum RuledSection<T: Real> {
    /// The gap is definitely under `r`: two rulings, and the gap row's
    /// reading.
    ParallelLines {
        l1: Curve3<T>,
        l2: Curve3<T>,
        gap: Decided,
    },
    /// The gap is coincident with `r`: the tangency ruling
    /// `origin + t·dir`, `origin` the axis' foot on the plane, with the
    /// margin that decided the gap Zero.
    TangentLine {
        line: geom::Line<T>,
        gap: MarginDiag,
    },
    /// The gap is definitely over `r`, on the gap row's reading.
    Empty { gap: Decided },
}

/// Steps 1–2 of [`plane_cylinder_section`]: the axis-in-plane lane, at
/// `reach`'s frame ([`Reach::ruled_pivot_lever`]): the tilt row
/// ([`ruled_parallel`]), then, with the axis in the plane, the gap row
/// ([`ruled_section`]). The tangent-locus lane reads its ruling
/// tangency through the same two rows on the same frame, so the
/// section and the witness never decide it apart.
fn plane_cylinder_ruled_read<T: Decide>(
    pc: &PlaneCylinder<T>,
    reach: &Reach<T>,
    band: Band,
) -> Result<(Decided, Option<RuledSection<T>>), Indeterminate> {
    let frame = reach.ruled_pivot_lever(pc);
    let parallel = ruled_parallel(&frame, band)?;
    Ok((parallel, ruled_section(pc, &frame, parallel, band)?))
}

/// `SectionPoseRead::PlaneCylinderParallel`: the axis' normal component levered from
/// the frame's hinge.
pub(crate) fn ruled_parallel<T: Decide>(
    frame: &RuledFrame<T>,
    band: Band,
) -> Result<Decided, Indeterminate> {
    decide_reported(
        SectionPoseRead::PlaneCylinderParallel,
        Margin::levered(frame.c, frame.lever),
        band,
    )
    .map_err(Escalation::erased)
}

/// The axis-in-plane lane's answer once the tilt row has read
/// `parallel`: `None` where the axis definitely leaves the plane (step
/// 3 not run); otherwise the gap row ([`ruled_gap`]) mints the rulings,
/// the tangency ruling or none.
pub(crate) fn ruled_section<T: Decide>(
    pc: &PlaneCylinder<T>,
    frame: &RuledFrame<T>,
    parallel: Decided,
    band: Band,
) -> Result<Option<RuledSection<T>>, Indeterminate> {
    // A tangent line's Zero is one only with the tilt's, so its margin
    // stands for both.
    if parallel.sign != Sign::Zero {
        return Ok(None);
    }
    let &RuledFrame { o, gap_signed, .. } = frame;
    let (n, a, r) = (pc.n, pc.a, pc.r.get());
    Ok(Some(match ruled_gap(pc, frame, band)? {
        (Sign::Positive, margin) => {
            // Cross-section chord: the plane cuts the circle at
            // foot ± w·half, foot the axis' plane projection.
            let foot = o - n * gap_signed;
            let half = (r.powi(2) - gap_signed.powi(2)).sqrt();
            let w = a.get().cross(n).normalize();
            // The axis' direction and the foot's height are the
            // rulings' only while the tilt is zero.
            let ruling = |p| resting_on(&Curve3::line(p, a), parallel.margin);
            RuledSection::ParallelLines {
                l1: ruling(foot + w * half),
                l2: ruling(foot - w * half),
                gap: Decided {
                    sign: Sign::Positive,
                    margin,
                    predicate: PC_PARALLEL_GAP[0].erased(),
                },
            }
        }
        (Sign::Zero, gap) => RuledSection::TangentLine {
            line: geom::Line {
                origin: o - n * gap_signed,
                dir: a,
            },
            gap: gap.jointly(parallel.margin),
        },
        (Sign::Negative, margin) => RuledSection::Empty {
            gap: Decided {
                sign: Sign::Negative,
                margin,
                predicate: PC_PARALLEL_GAP[0].erased(),
            },
        },
    }))
}

/// The axis-in-plane lane's frame ([`Reach::ruled_pivot_lever`]):
/// `reach`'s pivot on the axis, the axis' normal component `c`, the
/// pivot's signed height over the plane, and the lever the tilt is read
/// at.
pub(crate) struct RuledFrame<T: Real> {
    pub(crate) o: Point3<T>,
    pub(crate) c: T,
    pub(crate) gap_signed: T,
    pub(crate) lever: geom_core::Lever<T>,
}

/// **The axis-in-plane lane's gap row**, `SectionPoseRead::PlaneCylinderGap`: a consumed
/// point of a ruling stands off the plane by the tilt levered from the
/// hinge, and the wall stands `r − |gap|` off the plane at the foot, so
/// the ruling stands at most their sum off the section and the gap is
/// read across the reach with the tilt beside it. Positive crosses,
/// Negative clears, Zero touches along the ruling.
///
/// It reads whatever `SectionPoseRead::PlaneCylinderParallel` decides: a definite sign
/// here is a crossing or a clearance no tilt within the swing closes,
/// which is how the tangent-locus lane refuses a pair the axis row
/// leaves in band ([`crate::tangent_locus`]).
/// `SectionPoseRead::PlaneCylinderGap` and its floor row ([`ruled_gap`]).
pub(crate) const PC_PARALLEL_GAP: [SectionPoseRead; 2] = [
    SectionPoseRead::PlaneCylinderGap,
    SectionPoseRead::PlaneCylinderGapFloor,
];

pub(crate) fn ruled_gap<T: Decide>(
    pc: &PlaneCylinder<T>,
    frame: &RuledFrame<T>,
    band: Band,
) -> Result<(Sign, MarginDiag), Indeterminate> {
    decide_across_reported(
        PC_PARALLEL_GAP,
        pc.r.get() - frame.gap_signed.abs(),
        Margin::levered(frame.c, frame.lever).value(),
        band,
    )
    .map_err(geom_core::Escalation::erased)
}

/// A plane×cylinder pair: the plane's origin `q` and unit normal `n`,
/// the cylinder's origin `o`, unit axis `a` and radius `r`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PlaneCylinder<T: Real> {
    pub(crate) q: Point3<T>,
    pub(crate) n: Vec3<T>,
    pub(crate) o: Point3<T>,
    pub(crate) a: UnitVec3<T>,
    pub(crate) r: Size<T>,
}

/// The pair's data and the cylinder's seam, or the wrong-lane refusal.
fn plane_cylinder_data<T: Real>(
    plane: &impl SectionPlane<T>,
    cylinder: &Surface<T>,
) -> Result<(PlaneCylinder<T>, geom::Frame<T>), SectionError> {
    let wrong = || SectionError::WrongLane {
        expected: "plane×cylinder",
    };
    let Some(site) = plane.site() else {
        return Err(wrong());
    };
    let &Surface::Cylinder {
        frame: carrier_frame,
        radius: r,
    } = cylinder
    else {
        return Err(wrong());
    };
    let (o, a) = (carrier_frame.origin(), carrier_frame.axis_unit());
    Ok((
        PlaneCylinder {
            q: site.origin(),
            n: site.normal(),
            o,
            a,
            r: r.size(),
        },
        carrier_frame,
    ))
}

// ---------------------------------------------------------------------
// the plane a plane×carrier section reads
// ---------------------------------------------------------------------

/// What a plane×carrier section reads of its plane: its unit normal and
/// a point's stand-off from it ([`PlaneSite`]), and never its chart. A
/// stored [`Surface::Plane`] serves, and so does a [`PlaneSite`], a plane
/// no output keeps, which has no `u_ref` to pick.
pub trait SectionPlane<T: Real> {
    /// The plane as a section reads it, or `None` for a surface that is
    /// not a plane (the section's wrong-lane refusal).
    fn site(&self) -> Option<PlaneSite<T>>;
}

impl<T: Real> SectionPlane<T> for Surface<T> {
    fn site(&self) -> Option<PlaneSite<T>> {
        match *self {
            Surface::Plane { frame, .. } => Some(PlaneSite::new(frame.origin(), frame.axis_unit())),
            _ => None,
        }
    }
}

/// **A plane as a section reads it**: its unit normal, and a point's
/// signed stand-off from it ([`Self::offset`]), the one reading of that
/// stand-off ([`geom::plane_offset`]). The point the plane was stated
/// through is held for that reading. Outside the crate it is not
/// readable; inside it, `origin` is visible to every arm and the fence is
/// a convention: only the plane×cylinder row's pivot lever reads it.
#[derive(Clone, Copy, Debug)]
pub struct PlaneSite<T: Real> {
    origin: Point3<T>,
    normal: Vec3<T>,
}

impl<T: Real> PlaneSite<T> {
    /// The plane through `origin` with unit normal `normal`.
    #[must_use]
    pub fn new(origin: Point3<T>, normal: UnitVec3<T>) -> Self {
        Self {
            origin,
            normal: normal.get(),
        }
    }

    /// The plane's unit normal.
    #[must_use]
    pub fn normal(&self) -> Vec3<T> {
        self.normal
    }

    /// `p`'s signed stand-off from the plane, positive on the normal's
    /// side ([`geom::plane_offset`]).
    #[must_use]
    pub fn offset(&self, p: Point3<T>) -> T {
        geom::plane_offset(self.origin, self.normal, p)
    }

    /// The point the plane was stated through, for the plane×cylinder
    /// row's pivot lever ([`Reach::ruled_pivot_lever`]), which reads the
    /// pivot's stand-off itself.
    pub(crate) fn origin(&self) -> Point3<T> {
        self.origin
    }
}

impl<T: Real> SectionPlane<T> for PlaneSite<T> {
    fn site(&self) -> Option<PlaneSite<T>> {
        Some(*self)
    }
}

// ---------------------------------------------------------------------
// plane × sphere (M5 S13: the die-pips join lane's C5 row)
// ---------------------------------------------------------------------

/// The classified plane×plane section.
#[derive(Clone, Debug)]
pub enum PlanePlaneSection<T: Real> {
    /// The normals definitely apart: the line both planes hold, through
    /// the point of it nearest the caller's `at`, along `n₁ × n₂`.
    Line(Curve3<T>),
    /// The normals decided parallel: no line. Whether the two planes are
    /// one is the coincidence reading's question, not this one's.
    Parallel,
}

/// Classifies and constructs the plane×plane section (C5 rung 1).
///
/// One trilean, the pair's pose: whether the normals are parallel over
/// `arm` ([`crate::carrier_pose::directions_parallel`], the one reading
/// of two planes' parallelism). Zero ⇒ [`PlanePlaneSection::Parallel`];
/// definite ⇒ [`PlanePlaneSection::Line`]. `arm` is the extent the
/// section is consumed over: a crossing is claimed on the definite sign,
/// so a caller that acts on the line reads it from below. The line is
/// placed at its point nearest `at`, solved from the three planes (the
/// two given and the one across the line through `at`), so a point read
/// near `at` carries no lever from a far origin. The line is on both
/// planes to a few roundoffs however near parallel they are
/// ([`UnitVec3::cross`], [`UnitVec3::meet`]).
///
/// # Errors
///
/// [`SectionError`] — wrong-lane kinds or the in-band escalation.
pub fn plane_plane_section<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    arm: geom_core::Lever<T>,
    at: Point3<T>,
    band: Band,
) -> Result<PlanePlaneSection<T>, SectionError> {
    let (&Surface::Plane { frame: fa, .. }, &Surface::Plane { frame: fb, .. }) = (a, b) else {
        return Err(SectionError::WrongLane {
            expected: "plane×plane",
        });
    };
    let (n1, n2) = (fa.axis_unit(), fb.axis_unit());
    if crate::carrier_pose::directions_parallel(
        crate::carrier_pose::Directions::PlaneNormals.name(),
        n1.get(),
        n2.get(),
        arm,
        band,
    )
    .map_err(SectionError::undecided)?
    {
        return Ok(PlanePlaneSection::Parallel);
    }
    let dir = UnitVec3::along(n1.cross(n2));
    let [to_a, to_b] = [fa, fb].map(|plane| T::zero() - plane.height(at));
    let foot = at + UnitVec3::meet([n1, n2, dir], [to_a, to_b, T::zero()]);
    Ok(PlanePlaneSection::Line(Curve3::line(foot, dir)))
}

/// **How far a stored vertex `p` stands from the line that two planes meet in**,
/// unsigned, as far as the run's rounding `reach` can say
/// ([`geom_core::Band::rounding_reach`]); `None` for a pair that is not
/// two planes.
///
/// `p`'s feet on the two planes stand apart by its distance from their line
/// times their sine, so the distance is the feet's over the sine. What rounds
/// the feet's is where `p` was stored: a vertex cut out of an edge rounds at
/// that edge's size, and neither `p` nor the planes say what it was. So the
/// length is the longest that a run has, the session box's diagonal, as for any
/// pose whose extent is not there to read (geom-core's README, "Float
/// rounding"). Over the sine it is the quotient's lever, and past the reach the
/// quotient is not determined at ε ("Re-posing, never charging"). So the sine is
/// taken no smaller than puts that lever at the reach. By the reach's definition
/// the rounding budget of a length in the box is then within `(K − 1)·ε` of what
/// is returned, at any sine, and two planes that are parallel divide by nothing
/// that vanishes.
///
/// So a reading decided past the band says that `p` is off the line, and one
/// that is not says nothing: where the sine is cut, `p` may stand farther off
/// than is returned.
#[must_use]
pub fn off_the_planes_line<T: Real>(
    a: &Surface<T>,
    b: &Surface<T>,
    p: Point3<T>,
    reach: T,
) -> Option<T> {
    let (&Surface::Plane { frame: fa, .. }, &Surface::Plane { frame: fb, .. }) = (a, b) else {
        return None;
    };
    let (n1, n2) = (fa.axis(), fb.axis());
    let feet_apart = (n1 * fa.height(p) - n2 * fb.height(p)).norm();
    let least = T::from_f64(geom_core::tolerance::SESSION_BOX_DIAGONAL) / reach;
    Some(feet_apart / n1.cross(n2).norm().max(least))
}

/// The classified plane×sphere section — every configuration's closed
/// form (rung 1: the trileans run before any rung, C5; **no fitted
/// chord anywhere in this pair** — the locus is an exact `Circle`).
#[derive(Clone, Debug)]
pub enum PlaneSphereSection<T: Real> {
    /// Definite cut: the exact `Circle` — centered at the sphere
    /// center's foot on the plane, radius `√((r−|s|)(r+|s|))` for `s`
    /// the signed center-to-plane gap, carrier axis the plane normal,
    /// `u_ref` read off the sphere's chart frame (`n̂ × û`, or `n̂ × â`
    /// where that is short; in-plane by construction).
    /// Zero-residual-by-construction against both surfaces.
    Circle(Curve3<T>),
    /// Gap coincident with r: the tangency **point** — classification
    /// data, not a constructible edge (C7 lineage: tangent loci are
    /// not minted as section carriers; consumers refuse typed).
    TangentPoint(Point3<T>),
    /// Gap definitely > r: no intersection.
    Empty,
}

/// Classifies and constructs the plane×sphere section (C5 rung 1,
/// M5 S13).
///
/// One trilean: `SectionPoseRead::PlaneSphereGap` — margin `r − |s|` (meters), `s` the
/// signed sphere-center-to-plane gap: Positive ⇒
/// [`PlaneSphereSection::Circle`], Zero ⇒
/// [`PlaneSphereSection::TangentPoint`], Negative ⇒
/// [`PlaneSphereSection::Empty`]. The in-band twin of both definite
/// verdicts escalates through the same named predicate (F6) — the
/// two-tolerance shape.
///
/// # Errors
///
/// [`SectionError`] — wrong-lane kinds or the in-band escalation.
pub fn plane_sphere_section<T: Decide>(
    plane: &impl SectionPlane<T>,
    sphere: &Surface<T>,
    band: Band,
) -> Result<PlaneSphereSection<T>, SectionError> {
    plane_sphere_section_read(plane, sphere, band).map(|(section, _)| section)
}

/// [`plane_sphere_section`], with the one row that classifies the
/// section, `SectionPoseRead::PlaneSphereGap`, and its reading, whose `Zero` is the
/// tangency.
///
/// # Errors
///
/// As [`plane_sphere_section`].
pub fn plane_sphere_section_read<T: Decide>(
    plane: &impl SectionPlane<T>,
    sphere: &Surface<T>,
    band: Band,
) -> Result<(PlaneSphereSection<T>, (geom_core::Predicate, Decided)), SectionError> {
    let Some(site) = plane.site() else {
        return Err(SectionError::WrongLane {
            expected: "plane×sphere",
        });
    };
    let n = site.normal();
    let &Surface::Sphere {
        frame: carrier_frame,
        radius: r,
    } = sphere
    else {
        return Err(SectionError::WrongLane {
            expected: "plane×sphere",
        });
    };
    let (c, sph_axis, sph_u) = (
        carrier_frame.origin(),
        carrier_frame.axis(),
        carrier_frame.u_ref(),
    );
    let s = site.offset(c);
    let foot = c - n * s;
    let gap = decide_reported(
        SectionPoseRead::PlaneSphereGap,
        Margin::of(r.get() - s.abs()),
        band,
    )
    .map_err(SectionError::undecided)?;
    let section = match gap.sign {
        Sign::Positive => {
            // Both factors are positive under the gap's verdict, the
            // first past the band and the second past the radius, so the
            // root is a size wherever the product is bounded.
            let radius = section_size(
                ((r.get() - s.abs()) * (r.get() + s.abs())).sqrt(),
                "circle's radius",
            )?;
            // The circle's seam, a placement read only here ([`frame_seam`]).
            let u_ref = frame_seam(
                SectionPoseRead::PlaneSphereSeam,
                (n, sph_axis, sph_u),
                crate::uniform_curvature_arm(sphere),
                band,
            )
            .map_err(SectionError::undecided)?;
            PlaneSphereSection::Circle(section_circle(foot, (n, u_ref), radius))
        }
        Sign::Zero => PlaneSphereSection::TangentPoint(foot),
        Sign::Negative => PlaneSphereSection::Empty,
    };
    Ok((section, (SectionPoseRead::PlaneSphereGap.erased(), gap)))
}

// ---------------------------------------------------------------------
// plane × spheroid
// ---------------------------------------------------------------------

/// The classified plane×spheroid section: the sphere's circle, carried
/// through the stretch (rung 1).
#[derive(Clone, Debug)]
pub enum PlaneSpheroidSection<T: Real> {
    /// The plane is square to the axis: a parallel, the `Circle` on the
    /// spheroid's own frame at the height where the plane meets the axis.
    /// It is within the band of the plane's own section, and not of the two
    /// surfaces alone: beside a pole they cross at a small angle, and a plane
    /// that leans by less than the band over the section can meet the
    /// spheroid many bands from the parallel.
    Parallel(Curve3<T>),
    /// Any other cut: an `Ellipse` about the plane's normal, one semi-axis
    /// square to the spheroid's axis. Where the two are nearly one length it
    /// is still the ellipse: a circle in its place stands off the wall.
    Aslant(Curve3<T>),
    /// The plane touches the spheroid: the tangency **point**,
    /// classification data and no edge, as
    /// [`PlaneSphereSection::TangentPoint`] is.
    TangentPoint(Point3<T>),
    /// The plane stands clear.
    Empty,
}

/// **Classifies and constructs the plane×spheroid section** (rung 1).
///
/// With `n` the plane's unit normal, `d` its signed distance from the
/// centre `o` and `S` the stretch that takes the unit sphere to the
/// spheroid, the plane pulled back through `S` stands `d/h` from the unit
/// sphere's centre, `h = |S·n| = √(a²·|n × axis|² + c²·(n·axis)²)`. That
/// `h` is the spheroid's support along `n`: how far its tangent planes of
/// that normal stand from `o`. So the pull-back's circle, of radius
/// `k = √((h − |d|)(h + |d|))/h`, carried through `S`, has its centre at
/// `o + S²·n·(d/h²)` and semi-axes `a·k`, square to the axis, and
/// `a·c·k/h`.
///
/// Two trileans, each a length on the body:
///
/// 1. `SectionPoseRead::PlaneSpheroidGap` — margin `h − |d|`, the plane's
///    distance from the tangent plane beside it, exactly. Zero ⇒
///    [`PlaneSpheroidSection::TangentPoint`]; Negative ⇒
///    [`PlaneSpheroidSection::Empty`].
/// 2. `SectionPoseRead::PlaneSpheroidRim` — margin `|n × axis|·N`, how far
///    along the wall the section stands from the parallel, to first order in
///    the lean: a lane choice ([`closed_form_shown`]), Zero ⇒
///    [`PlaneSpheroidSection::Parallel`]. The plane leaves the parallel's by
///    `|n × axis|·ρ` over the section's radius `ρ = a·k`, and the wall is
///    met that far off over the sine `ρ/N` of its angle with the plane. `N`
///    is the wall's radius of curvature about the axis there,
///    `√(ρ² + (z·a²/c²)²)` at the height `z`, which is `d` where the plane
///    is square; it is read with `d` at any lean, and is never under `ρ`.
///
/// # Errors
///
/// [`SectionError`] — wrong-lane kinds, an in-band gap, or a section too
/// large or too small to have a size.
pub fn plane_spheroid_section<T: Decide>(
    plane: &impl SectionPlane<T>,
    spheroid: &Surface<T>,
    band: Band,
) -> Result<PlaneSpheroidSection<T>, SectionError> {
    plane_spheroid_section_read(plane, spheroid, band).map(|(section, _)| section)
}

/// [`plane_spheroid_section`], with the reading of the gap that classifies
/// it, whose `Zero` is the tangency.
///
/// # Errors
///
/// As [`plane_spheroid_section`].
pub fn plane_spheroid_section_read<T: Decide>(
    plane: &impl SectionPlane<T>,
    spheroid: &Surface<T>,
    band: Band,
) -> Result<(PlaneSpheroidSection<T>, (geom_core::Predicate, Decided)), SectionError> {
    let (Some(site), &Surface::Spheroid { frame, radii }) = (plane.site(), spheroid) else {
        return Err(SectionError::WrongLane {
            expected: "plane×spheroid",
        });
    };
    let (n, o, axis) = (site.normal(), frame.origin(), frame.axis());
    let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
    let d = T::zero() - site.offset(o);
    let up = n.dot(axis);
    let across = n.cross(axis);
    let h = (across.norm_squared() * a.powi(2) + (up * c).powi(2)).sqrt();
    let gap = decide_reported(
        SectionPoseRead::PlaneSpheroidGap,
        Margin::of(h - d.abs()),
        band,
    )
    .map_err(SectionError::undecided)?;
    // `o + S²·n·(d/h²)` read in the plane, from `o`'s foot on it: `S²·n`
    // itself carries a flat spheroid's `a²` off the plane at the rounding
    // of `n`. Its part in the plane is `(c² − a²)·(n·axis)` times the
    // axis's own.
    let centre = || {
        let climb = axis - n * up;
        let climb = climb - n * climb.dot(n);
        o + n * d + climb * ((c - a) * (c + a) * up * d / h.powi(2))
    };
    let section = match gap.sign {
        Sign::Positive => {
            // Both factors are positive under the gap's verdict.
            let k = ((h - d.abs()) * (h + d.abs())).sqrt() / h;
            let level = a * k;
            let bend = (level.powi(2) + (d * (a / c).powi(2)).powi(2)).sqrt();
            let rim = closed_form_shown(
                SectionPoseRead::PlaneSpheroidRim,
                Margin::of(across.norm() * bend),
                band,
            )
            .map_err(SectionError::undecided)?;
            if let Some(square) = rim {
                let z = d / up;
                let radius = section_size(
                    a * ((c - z.abs()) * (c + z.abs())).sqrt() / c,
                    "parallel's radius",
                )?;
                let rim = geom::Circle::new(frame.with_origin(o + axis * z), radius);
                PlaneSpheroidSection::Parallel(resting_on(&Curve3::Circle(rim), square))
            } else {
                // Square to the axis, brought back onto the plane before it
                // is normalized ([`tilted_section_major`]).
                let u_ref = (across - n * across.dot(n)).normalize();
                let semi = section_size(level, "aslant section's semi-axis")?;
                let steep = section_size(level * c / h, "aslant section's semi-axis")?;
                PlaneSpheroidSection::Aslant(Curve3::Ellipse(geom::Ellipse::new(
                    Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                        centre(),
                        UnitVec3::along(n),
                        u_ref,
                    )),
                    semi,
                    steep,
                )))
            }
        }
        Sign::Zero => PlaneSpheroidSection::TangentPoint(centre()),
        Sign::Negative => PlaneSpheroidSection::Empty,
    };
    Ok((section, (SectionPoseRead::PlaneSpheroidGap.erased(), gap)))
}

// ---------------------------------------------------------------------
// sphere × sphere
// ---------------------------------------------------------------------

/// The classified sphere×sphere section (rung 1: the trileans run
/// before any rung, C5; **no fitted chord anywhere in this pair** — the
/// locus is an exact `Circle`).
#[derive(Clone, Debug)]
pub enum SphereSphereSection<T: Real> {
    /// Definite cut: the exact radical-plane `Circle`, centred on the
    /// centre line at `a = (d² + r₁² − r₂²)/2d` from sphere 1, radius
    /// `√((r₁−a)(r₁+a))`, carrier axis the unit centre direction.
    /// Zero-residual-by-construction against both surfaces.
    Circle(Curve3<T>),
    /// The spheres touch — externally (`d = r₁ + r₂`) or internally
    /// (`d = |r₁ − r₂|`) — at the one **point** `c₁ + n̂·a`: the
    /// degenerate section circle, at the SAME signed offset
    /// `a = (d² + r₁² − r₂²)/2d` the [`SphereSphereSection::Circle`]
    /// arm uses, with radius zero. One formula, three branches.
    ///
    /// The sign is load-bearing and is why `a` is not written `r₁`.
    /// External tangency and internal tangency with `r₁ > r₂` both give
    /// `a = +r₁`; internal tangency with `r₂ > r₁` — sphere A strictly
    /// inside sphere B — gives `a = −r₁`, and the contact is
    /// diametrically opposite, on the `−n̂` side. Substituting `d` into
    /// `a` gives `+r₁` for two of the three configurations and `−r₁`
    /// for the third; `|a| = r₁` is what all three share.
    ///
    /// Classification data, not a constructible edge (C7 lineage:
    /// tangent loci are not minted as section carriers; consumers
    /// refuse typed).
    TangentPoint(Point3<T>),
    /// Definitely separated (`d > r₁ + r₂`) or definitely strictly
    /// nested (`d < |r₁ − r₂|`): no intersection.
    Empty,
}

/// Classifies and constructs the sphere×sphere section (C5 rung 1).
///
/// The 2-D skeleton is `profile`'s arc/arc carrier gate, and the three
/// trileans are its three, in the same gate order and with the same
/// per-branch division argument — the algebra is identical, only the
/// perpendicular direction differs (a 2-D normal there, a whole circle
/// here). All margins are LENGTHS in metres:
///
/// - **`SectionPoseRead::SpheresOne`** — margin `d + |r₁ − r₂|`, the carrier
///   distance in "same sphere" terms. Zero ⇒ the two surfaces are the
///   same sphere, refused as [`SectionError::CoincidentSurfaces`]: a
///   same-surface locus is a whole-sphere coincidence to declare or
///   merge, never a section circle, and CONTACT-DESIGN forbids
///   inferring the gluing at any ε.
/// - **`SectionPoseRead::SpheresExternal`** — margin `d − (r₁ + r₂)`. Positive ⇒
///   [`SphereSphereSection::Empty`] (separated); Zero ⇒
///   [`SphereSphereSection::TangentPoint`] (external tangency).
/// - **`SectionPoseRead::SpheresInternal`** — margin `d − |r₁ − r₂|`. Negative ⇒
///   [`SphereSphereSection::Empty`] (strictly nested); Zero ⇒
///   [`SphereSphereSection::TangentPoint`] (internal tangency);
///   Positive ⇒ [`SphereSphereSection::Circle`], of radius
///   [`geom_core::Circles::half_chord`]: its square's four factors are
///   the two clearances this branch has pinned definite (one negated)
///   and two sums of non-negatives, so it is definitely positive here
///   at every scalar and the interval-square tripwire cannot bite.
///   Each factor rounds at the inputs' scale, so the circle sits on
///   the smaller sphere at radii orders of magnitude apart.
///
/// Divisions by `d` occur only where a preceding trilean bounds it away
/// from zero, per branch:
/// the secant branch has `d > |r₁ − r₂| ≥ 0` definitely; the internal
/// tangency has `d = |r₁ − r₂|` with the identity margin `2d` definite;
/// the external tangency has `d = r₁ + r₂ ≥` the identity margin.
///
/// The in-band twin of every definite verdict escalates through the
/// same named predicate (F6) — the two-tolerance shape.
///
/// The form is `atan2`-free and branch-cut-free by construction, so the
/// `Interval` lane takes it unchanged: there is no lane fork here.
///
/// # Errors
///
/// [`SectionError`] — wrong-lane kinds, coincident surfaces, or the
/// in-band escalation.
pub fn sphere_sphere_section<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    band: Band,
) -> Result<SphereSphereSection<T>, SectionError> {
    sphere_sphere_section_read(a, b, band).map(|(section, _)| section)
}

/// [`sphere_sphere_section`], with the row that classified the section
/// and its reading: `SectionPoseRead::SpheresExternal` where it decides, else
/// `SectionPoseRead::SpheresInternal`, whose `Zero` is the tangency.
///
/// # Errors
///
/// As [`sphere_sphere_section`].
pub fn sphere_sphere_section_read<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    band: Band,
) -> Result<(SphereSphereSection<T>, (geom_core::Predicate, Decided)), SectionError> {
    let wrong = || SectionError::WrongLane {
        expected: "sphere×sphere",
    };
    let &Surface::Sphere {
        frame: carrier_frame,
        radius: r1,
    } = a
    else {
        return Err(wrong());
    };
    let (c1, axis1, u1) = (
        carrier_frame.origin(),
        carrier_frame.axis(),
        carrier_frame.u_ref(),
    );
    let &Surface::Sphere {
        frame, radius: r2, ..
    } = b
    else {
        return Err(wrong());
    };
    let c2 = frame.origin();
    // The margins and the SIGNED radical-plane foot, from one pair
    // (`geom_core::Circles`). Every branch that places the foot has
    // already decided `d` definitely positive, so its division is safe.
    let (r1, r2) = (r1.get(), r2.get());
    let at = geom_core::Circles::new((c2 - c1).norm(), r1, r2).at(c1, c2);
    let pair = at.pair();
    match decide(
        SectionPoseRead::SpheresOne,
        Margin::of(pair.identity()),
        band,
    )
    .map_err(SectionError::undecided)?
    {
        Sign::Zero | Sign::Negative => Err(SectionError::CoincidentSurfaces),
        Sign::Positive => {
            let external = decide_reported(
                SectionPoseRead::SpheresExternal,
                Margin::of(pair.external()),
                band,
            )
            .map_err(SectionError::undecided)?;
            match external.sign {
                Sign::Positive => Ok((
                    SphereSphereSection::Empty,
                    (SectionPoseRead::SpheresExternal.erased(), external),
                )),
                // Externally tangent: `d = r₁ + r₂ ≥` the definite
                // identity margin, so the division is safe. The contact
                // is the degenerate section circle, `c₁ + n̂·a` at
                // radius zero — and `a` must be the SIGNED offset, not
                // `r₁`. Substituting `d = r₁ + r₂` does give `a = +r₁`
                // here; the internal branch below is where the sign
                // matters, and one formula serves both.
                Sign::Zero => Ok((
                    SphereSphereSection::TangentPoint(at.foot()),
                    (SectionPoseRead::SpheresExternal.erased(), external),
                )),
                Sign::Negative => {
                    let internal = decide_reported(
                        SectionPoseRead::SpheresInternal,
                        Margin::of(pair.internal()),
                        band,
                    )
                    .map_err(SectionError::undecided)?;
                    let row = (SectionPoseRead::SpheresInternal.erased(), internal);
                    match internal.sign {
                        Sign::Negative => Ok((SphereSphereSection::Empty, row)),
                        // Internally tangent: `d = |Δr|` and the
                        // identity margin `d + |Δr| = 2d` is definite,
                        // so `d` is bounded away from zero. Here the
                        // SIGN of `a` is the whole answer: substituting
                        // `d = |r₁ − r₂|` gives `a = +r₁` when `r₁ > r₂`
                        // (B inside A, contact on the `+n̂` side) and
                        // `a = −r₁` when `r₂ > r₁` (A inside B, contact
                        // on the `−n̂` side, diametrically opposite).
                        // Writing `+r₁` in both orders puts the contact
                        // point INSIDE the larger ball — for the unit
                        // sphere at the origin against radius 3 at
                        // `x = 2` it returns `(1,0,0)`, which is B's own
                        // centre, and the true contact is `(−1,0,0)`.
                        Sign::Zero => Ok((SphereSphereSection::TangentPoint(at.foot()), row)),
                        // Proper secant: `d > |Δr|` definitely, so
                        // `d > 0`. The radical plane's foot and half-chord.
                        Sign::Positive => {
                            let n = at.direction();
                            let seam = frame_seam(
                                SectionPoseRead::SpheresSeam,
                                (n, axis1, u1),
                                crate::uniform_curvature_arm(a),
                                band,
                            )
                            .map_err(SectionError::undecided)?;
                            // The secant's two rows make each factor of
                            // the half-chord's square positive.
                            let radius = section_size(pair.half_chord(), "circle's radius")?;
                            let circle = section_circle(at.foot(), (n, seam), radius);
                            Ok((SphereSphereSection::Circle(circle), row))
                        }
                    }
                }
            }
        }
    }
}

/// **A sphere section circle's `u_ref` PLACEMENT (D2/D9)**, decided as
/// `name`: about the section axis `n̂` (unit), off a sphere's chart
/// (`â`, `û`, square). Sphere × sphere (`SectionPoseRead::SpheresSeam`) reads operand
/// A's chart about the centre direction; plane × sphere (`SectionPoseRead::PlaneSphereSeam`)
/// reads the sphere's about the plane's normal. Each reads it only where
/// the section is a circle: no other section has a seam.
///
/// The seam is a placement convention: every downstream margin is a frame
/// difference, so any unit direction square to `n̂` serves. It is read
/// off the chart, an input, so it moves with the inputs and not with the
/// computing axes. The candidate `n̂ × û` collapses exactly where `n̂`
/// runs along the chart's seam; `n̂ × â` where it runs along the axis.
/// With `û ⊥ â`, sin²(û, n̂) + sin²(â, n̂) ≥ 1, so the two cannot both
/// be short:
///
/// - `|n̂ × û|` decided past one half: `n̂ × û`;
/// - decided short of it: `n̂ × â`, then at least `√3/2` long;
/// - a tie, read Zero or in band ([`geom_core::ladder::in_band`]): both
///   are sound placements, so the longer of the two is taken, a raw pick
///   (D9) at least `1/√2` long whatever the lever. No verdict moves with
///   it. A Zero read with a lever under the band reaches a sine far from
///   one half, which is why the tie takes the longer and not `n̂ × â`.
///
/// A selection the band cannot read at all (a poisoned sine, an
/// enclosure straddling the band's edge) is no tie: it escalates.
fn frame_seam<N: geom_core::decision::Names, T: Decide>(
    name: N,
    (n, axis, u_ref): (Vec3<T>, Vec3<T>, Vec3<T>),
    lever: geom_core::Lever<T>,
    band: Band,
) -> Result<Vec3<T>, N::Escalation> {
    let (by_seam, by_axis) = (n.cross(u_ref), n.cross(axis));
    // The longer, `n̂ × â` where the two are equal: a raw pick
    // ([`Vec3::select`]), which at an enclosure straddling equal encloses
    // both.
    let longer = || Vec3::select(by_seam.norm() - by_axis.norm(), by_axis, by_seam);
    let pick = match decide(
        name,
        Margin::levered(by_seam.norm() - T::from_f64(0.5), lever),
        band,
    ) {
        Ok(Sign::Positive) => by_seam,
        Ok(Sign::Negative) => by_axis,
        Ok(Sign::Zero) => longer(),
        Err(cause) if geom_core::ladder::in_band(&N::erase(cause)) => longer(),
        Err(cause) => return Err(cause),
    };
    Ok(pick.normalize())
}

/// **A section circle on the frame its arm selected**: about `w`, its
/// seam `u`. The arm has already settled both: `w` a unit normal or
/// axis the section holds, and `u` a unit direction square to it, either
/// a sphere section's seam ([`frame_seam`]) or a torus meridian's axis,
/// which `SectionPoseRead::PlaneTorusAxisIn` decided in the plane, so the pair is square
/// to rounding and nothing is left to degenerate. The frame is the one the pair states
/// about `w`
/// ([`UnitVec3::along`](geom_core::UnitVec3::along),
/// [`RigidMotion::squared_about_stated`](geom_core::RigidMotion::squared_about_stated)).
fn section_circle<T: Real>(
    center: Point3<T>,
    (w, u): (Vec3<T>, Vec3<T>),
    radius: Size<T>,
) -> Curve3<T> {
    Curve3::Circle(geom::Circle::new(
        Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            center,
            geom_core::UnitVec3::along(w),
            u,
        )),
        radius,
    ))
}

// ---------------------------------------------------------------------
// cylinder × cylinder, equal radii (spec §3.2)
// ---------------------------------------------------------------------

/// The classified equal-radius cylinder×cylinder section.
#[derive(Clone, Debug)]
pub enum EqualCylinderSection<T: Real> {
    /// Intersecting axes: the two exact `Ellipse` carriers, one in each
    /// axis-bisector plane through the axes' intersection point
    /// (normals ∝ `a1 − a2` and `a1 + a2`). Each is exactly the tilted
    /// plane×cylinder ellipse of cylinder 1 with that bisector plane —
    /// on cylinder 2 by the mirror symmetry, so the residual is
    /// identically zero in ℝ against both.
    TwoEllipses {
        /// The ellipse in the `a1 − a2`-normal bisector plane.
        e1: Curve3<T>,
        /// The ellipse in the `a1 + a2`-normal bisector plane.
        e2: Curve3<T>,
        /// The two coincidences decided Zero to reach them, read off
        /// their decisions: the radii equal (`CcDecision::RadiusEquality`), then
        /// the axes meeting (`CcDecision::AxesMeet`).
        margins: [MarginDiag; 2],
        /// The two NODES, where the ellipses cross: `p ∓ r·û`, `p` the
        /// axes' meeting point and `û = unit(a1 × a2)`. The first is
        /// `e1` at parameter `π/2` and `e2` at `−π/2`, the second `e1`
        /// at `−π/2` and `e2` at `π/2` (the minor vertices of both).
        /// The walls are tangent there, their common tangent plane
        /// spanned by the axes, and the ellipses cross square, along
        /// `a1 + a2` (`e1`) and `a1 − a2` (`e2`). Round a node each
        /// wall's four sectors between the four arcs alternate sides of
        /// the other CYLINDER: on wall 1 the sectors about `±a1` lie
        /// outside cylinder 2 and those about `±a2` inside it; on wall 2
        /// the same sectors, the other way round. Which side of a
        /// cylinder is its solid's material is the face's, not the
        /// surface's.
        nodes: [Point3<T>; 2],
    },
    /// Parallel axes, gap definitely < r₁ + r₂: two parallel rulings.
    ParallelLines {
        /// One ruling.
        l1: Curve3<T>,
        /// The other.
        l2: Curve3<T>,
    },
    /// Parallel axes, gap coincident with r₁ + r₂: the tangency ruling —
    /// classification data, not a constructible edge (C7 / M5 PR 9).
    TangentLine(Curve3<T>),
    /// Parallel axes, gap definitely > r₁ + r₂: no intersection.
    Empty,
}

/// **The cylinder pair's closed forms over its pose** (C5), decided once
/// across `region` ([`crate::CylinderCylinderPose::decide`]): parallel
/// axes cut in two rulings, the tangent ruling or nothing; equal radii
/// with meeting axes in the two bisector-plane ellipses and their nodes.
/// Every other crossing pose has no conic section: the section value
/// marches it ([`crate::pair_section()`]).
///
/// # Errors
///
/// The pose's refusals; [`SectionError::RoutesToGeneralRung`] for a
/// crossing pose outside the bisector one; [`SectionError::Carrier`]
/// where a bisector ellipse refuses.
pub fn cylinder_cylinder_section<T: Decide>(
    c1: &Surface<T>,
    c2: &Surface<T>,
    region: &ExtentBall<T>,
    band: Band,
) -> Result<EqualCylinderSection<T>, SectionError> {
    use crate::pair_section::cylinders::{ParallelSection, bisector_ellipses};
    use crate::{CcNode, CcStance, CylinderCylinderPose};
    let pose = CylinderCylinderPose::decide(c1, c2, &Reach::Ball(*region), band).ok_or(
        SectionError::WrongLane {
            expected: "cylinder×cylinder",
        },
    )??;
    let [a1, a2] = pose.axes();
    if let Some((parallel, zero)) = pose.parallel_section() {
        let line = |origin| resting_on(&Curve3::Line(geom::Line { origin, dir: a1 }), zero);
        return Ok(match parallel {
            ParallelSection::Empty => EqualCylinderSection::Empty,
            ParallelSection::Tangent(p) => EqualCylinderSection::TangentLine(line(p)),
            ParallelSection::Rulings([p, q]) => EqualCylinderSection::ParallelLines {
                l1: line(p),
                l2: line(q),
            },
        });
    }
    match pose.stance() {
        CcStance::Crossing {
            foot,
            node: Some(CcNode::Bisector { radii, meet }),
            ..
        } => {
            let [size, _] = pose
                .sizes()
                .unwrap_or_else(|| unreachable!("the bisector pose is two round walls'"));
            let [e1, e2] = bisector_ellipses(foot, (a1.get(), a2.get()), size)?;
            let nodes = pose.nodes();
            Ok(EqualCylinderSection::TwoEllipses {
                e1,
                e2,
                margins: [radii, meet],
                nodes: [nodes[0], nodes[1]],
            })
        }
        CcStance::Parallel { .. } => {
            unreachable!("a parallel pose's section is its closed form, answered above")
        }
        CcStance::Abreast { .. } => Err(SectionError::RoutesToGeneralRung {
            pair: "elliptic cylinder×cylinder",
            why: "the section value lists the rulings of an elliptic cylinder and a cylinder on \
                  parallel axes",
        }),
        CcStance::Crossing { .. } => Err(SectionError::RoutesToGeneralRung {
            pair: "cylinder×cylinder",
            why: "crossing axes outside the bisector pose have no conic section; the \
                  section value marches them",
        }),
    }
}

/// `CcDecision::Parallel`: whether the cylinder axes `oᵢ + s·aᵢ` (`aᵢ`
/// unit) are parallel by `reach`, their sine `‖a1×a2‖` levered at
/// [`Reach::lever_between`]. Zero ⇒ parallel.
///
/// The ONE reading of the fact: the section table's step 3, the
/// tangent-locus lane and topo's germ frame all ask it here, so the
/// frame and the table it re-enters cannot disagree.
///
/// # Errors
///
/// The trilean's diagnostics where it lands in the band or poisons.
pub fn cylinder_axes_parallel<T: Decide>(
    reach: &Reach<T>,
    line1: geom::Line<T>,
    line2: geom::Line<T>,
    band: Band,
) -> Result<Sign, Indeterminate> {
    cylinder_axes_parallel_reported(reach, line1, line2, band).map(|d| d.sign)
}

/// [`cylinder_axes_parallel`], keeping the reading it decided on.
///
/// # Errors
///
/// As [`cylinder_axes_parallel`].
pub fn cylinder_axes_parallel_reported<T: Decide>(
    reach: &Reach<T>,
    line1: geom::Line<T>,
    line2: geom::Line<T>,
    band: Band,
) -> Result<Decided, Indeterminate> {
    decide_reported(
        CcDecision::Parallel,
        Margin::levered(
            line1.dir.get().cross(line2.dir.get()).norm(),
            reach.lever_between(line1, line2),
        ),
        band,
    )
    .map_err(Escalation::erased)
}

/// **How far two near-parallel axes' distance moves across the reach**
/// from the `d` the parallel lane's rows read at the feet
/// ([`ParallelAxes`]): the
/// `swing` [`decide_across_reported`] carries beside each of them.
///
/// Each line is read from its foot over the reach's own window along it
/// ([`Reach::range_along`], `separation_swing`). Read along either line
/// it bounds the same separation across the reach (the argument
/// [`Reach::lever_between`] makes), so the lesser holds and the answer
/// does not depend on operand order.
pub(crate) fn parallel_swing<T: geom_core::spline::SpanLocate>(
    reach: &Reach<T>,
    line1: geom::Line<T>,
    line2: geom::Line<T>,
    d: T,
) -> T {
    let from = |this: geom::Line<T>, other: geom::Line<T>| {
        let at_foot = geom::Line {
            origin: reach.foot_on(this),
            dir: this.dir,
        };
        let window = reach.range_along(at_foot.origin, at_foot.dir.get());
        separation_swing(at_foot, other, window, d)
    };
    from(line1, line2).min(from(line2, line1))
}

/// **How far the distance between two near-parallel lines moves from
/// `d`** over the stations `lo ≤ s ≤ hi` of the first: the most
/// `|dist − d|` of a point `p + s·a` against the line `o + t·b` (`a`, `b`
/// unit). The one reading of an axis pair's separation across a region:
/// the window is the region's own along the first line
/// ([`Reach::range_along`]), which may stand to one side of `p` and is
/// never short of the region, so a wrong one only widens the swing.
///
/// The distance is exactly `|u + s·τ|`, `u` and `τ` the parts of `p − o`
/// and `a` off `b`, convex in `s`: greatest at an end, least at the
/// stationary point `−(u·τ)/(τ·τ)` clamped to the window. So a tilt
/// across the offset moves it by its second-order lift alone, and one
/// along the offset by the full first-order travel.
fn separation_swing<T: Real>(
    geom::Line { origin: p, dir: a }: geom::Line<T>,
    geom::Line { origin: o, dir: b }: geom::Line<T>,
    (lo, hi): (T, T),
    d: T,
) -> T {
    let off = |v: Vec3<T>| v - b.get() * v.dot(b.get());
    let (u, tau) = (off(p - o), off(a.get()));
    let greatest = (u + tau * lo).norm().max((u + tau * hi).norm());
    let at = (T::zero() - u.dot(tau)) / tau.dot(tau).max(T::from_f64(f64::MIN_POSITIVE));
    let least = (u + tau * at.max(lo).min(hi)).norm();
    (greatest - d).abs().max((d - least).abs())
}

/// The feet of `reach` on two axes `oᵢ + s·aᵢ` ([`Reach::foot_on`]),
/// each read on its own axis alone. The one place the cylinder pair's
/// rows read where its axes stand.
fn axes_feet<T: Real>(
    reach: &Reach<T>,
    line1: geom::Line<T>,
    line2: geom::Line<T>,
) -> (Point3<T>, Point3<T>) {
    (reach.foot_on(line1), reach.foot_on(line2))
}

/// Two parallel axes read at their feet ([`axes_feet`]). Decisions read
/// `d`, the greater of each foot's distance to the other line, which is
/// the same in either operand order and holds no axial part however far
/// apart along the axes the feet stand; constructions read `d_vec`, the
/// second foot's offset ⊥ the first axis, so a ruling laid across it
/// lies on the first wall. `|d_vec|` is the second foot's distance to
/// the first line, so it differs from `d` only by what the band's tilt
/// allows.
pub struct ParallelAxes<T: Real> {
    /// The first axis's foot.
    pub foot1: Point3<T>,
    /// The second foot's offset ⊥ the first axis.
    pub d_vec: Vec3<T>,
    /// The greater of each foot's distance to the other line.
    pub d: T,
}

/// [`ParallelAxes`] of the lines `oᵢ + s·aᵢ` (`aᵢ` unit) at `reach`.
/// Shared with the tangent-locus lane and topo's radical plane of a
/// parallel cylinder pair.
#[must_use]
pub fn parallel_axes_at<T: Real>(
    reach: &Reach<T>,
    line1: geom::Line<T>,
    line2: geom::Line<T>,
) -> ParallelAxes<T> {
    let (foot1, foot2) = axes_feet(reach, line1, line2);
    let w = foot2 - foot1;
    ParallelAxes {
        foot1,
        d_vec: w - line1.dir.get() * w.dot(line1.dir.get()),
        d: line2.distance(foot1).max(line1.distance(foot2)),
    }
}

/// `CcDecision::ParallelGap`: the external-tangency margin `r1 + r2 − d` of two
/// parallel cylinders whose axes stand `d` apart at their feet, read
/// across the reach with `swing` beside it ([`decide_across_reported`],
/// [`parallel_swing`]): the axes stand within `d ± swing` of each other
/// at every consumed station, so a ruling the verdict serves stands at
/// most `|r1 + r2 − d| + swing` off either wall there. Positive ⇒ the
/// walls reach each other (two rulings, unless one nests inside the
/// other), Zero ⇒ they touch along one ruling outside, Negative ⇒ they
/// clear. Symmetric in the pair,
/// so the verdict does not depend on which cylinder is first. Shared
/// with the tangent-locus lane and the cylinder pair's pose; returns the
/// margin it was decided on ([`decide_across_reported`]).
pub(crate) fn parallel_cylinder_gap_reported<T: Decide>(
    (r1, r2): (T, T),
    d: T,
    swing: T,
    band: Band,
) -> Result<(Sign, MarginDiag), Indeterminate> {
    decide_across_reported(
        [CcDecision::ParallelGap, CcDecision::ParallelGapFloor],
        r1 + r2 - d,
        swing,
        band,
    )
    .map_err(geom_core::Escalation::erased)
}

// ---------------------------------------------------------------------
// plane × cone (spec §3.3, R1)
// ---------------------------------------------------------------------

/// The classified plane×cone section.
#[derive(Clone, Debug)]
pub enum PlaneConeSection<T: Real> {
    /// Apex on the plane, plane cutting inside the cone, and the real
    /// plane's section starting within the zero band of the apex on both
    /// nappes: two generator lines through the apex, each along a ruling
    /// over the cone's stored frame read as its rotation, unit to rounding
    /// and never the zero vector, so a reader needs no decision that it
    /// has a direction. Each stores the reach's foot on it
    /// ([`Reach::foot_on`]), not the apex: a reader that needs the apex's
    /// parameter reads it from the cone ([`geom::Line::param`]).
    ApexLinePair {
        /// The generator at azimuth `φ + δ`.
        l1: Curve3<T>,
        /// The generator at azimuth `φ − δ`.
        l2: Curve3<T>,
    },
    /// Apex on the plane, plane tangent along one generator, and the
    /// real plane's section starting within the zero band of the apex —
    /// classification data, not a constructible edge (C7 / M5 PR 9). The
    /// line stores the reach's foot on it, not the apex, as
    /// [`Self::ApexLinePair`]'s do.
    ApexTangentLine(Curve3<T>),
    /// Apex on the plane, plane through it clearing the cone, and the
    /// real plane's section within the zero band of the apex: the apex
    /// point alone.
    ApexPoint(Point3<T>),
    /// Axis ∥ normal, the section reaching past the zero band of the
    /// apex: the rung-1 `Circle` cut.
    AxisNormalCircle(Curve3<T>),
    /// Plane tilted but meeting every generator, the section reaching
    /// past the zero band of the apex:
    /// the closed-form `Ellipse` (rung 2), carrier axis the plane normal.
    /// Its points stand off both surfaces by the rounding its stored
    /// fields carry, a few `u` of `max(major, |centre|, |apex|)`. That
    /// bounds the distance off the cut, not the fields: near the
    /// parabola the section is ill-conditioned along the plane, and the
    /// semi-axes carry the discriminant's relative rounding `u/|D|`
    /// while the points stay on both surfaces.
    ///
    /// With `c = axis·n`, `s = ‖axis × n‖`, `δ = (apex − q)·n`, the
    /// discriminant `D = sin α·s − cos α·|c|` and
    /// `K = c² − sin²α = −D·(sin α·s + cos α·|c|)` (positive exactly on
    /// this lane, and read in the product form), the Dandelin
    /// construction gives semi-major `|δ|·sin α·cos α / K` along
    /// `û = (axis × n)/s × n`, semi-minor `|δ|·sin α / √K` along
    /// `axis × n`, and centre `apex − δ·n + (c·δ·s/K)·û`: the apex's foot
    /// on the plane moved along the major axis. At `c² = 1` both
    /// semi-axes are the axis-normal circle's `|h|·tan α` and the centre
    /// is its centre — the circle is this form's boundary case.
    TiltedEllipse(Curve3<T>),
    /// Plane tilted to a generator or past it, the section reaching
    /// past the zero band of the apex: a parabola or a hyperbola, which
    /// no curve kind holds (C1). It is served in closed form, and each
    /// arc of it is minted per window as an exact rational-quadratic
    /// `Curve3::Nurbs` ([`OpenConicSection::branch_at`],
    /// [`ConicBranch::arc`]).
    OpenConic(OpenConicSection<T>),
}

/// A cone's rulings out of its apex, by azimuth about its axis from its
/// seam: the apex lane's one frame ([`plane_cone_section`],
/// [`plane_cone_apex_extrema`]).
struct ApexFan<T: Real> {
    a: Vec3<T>,
    u: Vec3<T>,
    v: Vec3<T>,
    sin_a: T,
    cos_a: T,
}

impl<T: Real> ApexFan<T> {
    /// The fan of `cone`'s rulings on the nappe of its axis.
    fn of(frame: &Frame<T>, slope: geom::ConeSlope<T>) -> Self {
        let (a, u) = (frame.axis(), frame.u_ref());
        let (sin_a, cos_a) = slope.sin_cos();
        Self {
            a,
            u,
            v: frame.v_ref(),
            sin_a,
            cos_a,
        }
    }

    /// The azimuth of `n`'s part square to the axis: the ruling there
    /// reads `g·n` greatest round the fan.
    fn azimuth(&self, n: Vec3<T>) -> T {
        // atan2: harmonic — a harmonic's phase, read once
        self.v.dot(n).atan2(self.u.dot(n))
    }

    /// The ruling at azimuth `phi`: `a·cos α + (u·cos φ + v·sin φ)·sin α`
    /// over the cone's frame, whose `a`, `u` and `v` are orthonormal, so it is unit to rounding at every `φ` and
    /// never the zero vector. A line built along it names a direction
    /// with no decision (`work/onecopy/an-axis-reads-its-direction-as-unit-by-convention-not-type.md`):
    /// [`PlaneConeSection::ApexLinePair`]'s and
    /// [`PlaneConeSection::ApexTangentLine`]'s readers rely on it.
    fn ruling(&self, phi: T) -> UnitVec3<T> {
        let (s, c) = phi.sin_cos();
        // Over the stored frame's `a`, `u` and `v = a × u`, read as the
        // rotation they hold (each within the mint invariant of its
        // column; at `Interval` the enclosure of it, its inclusion),
        // weighted by one angle's sine and cosine: unit to rounding, and
        // at `Interval` an enclosure of a unit vector.
        UnitVec3::along(self.a * self.cos_a + (self.u * c + self.v * s) * self.sin_a)
    }
}

/// **The rulings a plane through a cone's apex reads its extremes
/// along**: `[g(φ), g(φ + π)]`, the rulings (on the nappe of the cone's
/// axis) at the azimuth `φ` of `normal`'s part square to the axis and
/// opposite it, where `g·normal` is greatest and least round the fan.
/// [`plane_cone_section`]'s apex lane builds its section from the same
/// `φ`: a tangent generator is one of these two, and a line pair stands
/// at `φ ± δ`, symmetric about the first. So a reader that subdivides
/// the cone's apex at these rulings and reads the lane's section between
/// them reads one trace. A normal along the axis has no `φ`: every
/// ruling reads it alike, and the caller decides that before asking.
///
/// `None` for a surface that is not a cone.
#[must_use]
pub fn plane_cone_apex_extrema<T: Real>(
    cone: &Surface<T>,
    normal: Vec3<T>,
) -> Option<[Vec3<T>; 2]> {
    let &Surface::Cone(cone) = cone else {
        return None;
    };
    let fan = ApexFan::of(&cone.held_frame(), cone.slope());
    let phi = fan.azimuth(normal);
    Some([fan.ruling(phi).get(), fan.ruling(phi + T::pi()).get()])
}

/// **The directions in a plane through a cone's apex that read its
/// extremes against the cone**: `[p, −p]`, `p` the cone's axis's part in
/// the plane, unit. A direction `d` of the plane reads `d·axis` greatest
/// along `p` and least along `−p`, so its side of the cone (`d·axis`
/// against `cos α`) is monotone between them: a reader that subdivides a
/// sector of the plane at these and reads the side between them reads
/// one crossing at most per piece. The dual of
/// [`plane_cone_apex_extrema`], which reads a plane's side along the
/// cone's rulings. A normal along the axis has no `p`: every direction of
/// the plane reads the axis alike, and the caller decides that before
/// asking.
///
/// `None` for a surface that is not a cone.
#[must_use]
pub fn cone_plane_apex_extrema<T: Real>(
    cone: &Surface<T>,
    normal: Vec3<T>,
) -> Option<[Vec3<T>; 2]> {
    let &Surface::Cone(cone) = cone else {
        return None;
    };
    let axis = cone.axis();
    let n = normal.normalize();
    let p = (axis - n * axis.dot(n)).normalize();
    Some([p, -p])
}

/// **Two cones' axes through one apex, posed apart**: built only by
/// [`ApartAxes::posed`], which decides `‖a₁ × a₂‖` past the band, so
/// [`cone_cone_apex_meeting`] divides only on the definite arm.
#[derive(Clone, Copy, Debug)]
pub struct ApartAxes<T: Real> {
    a1: Vec3<T>,
    a2: Vec3<T>,
}

/// The pose of two cones' axes through one apex ([`ApartAxes::posed`]).
#[derive(Clone, Copy, Debug)]
pub enum AxesPose<T: Real> {
    /// Definitely apart.
    Apart(ApartAxes<T>),
    /// Coaxial at the band, as decided.
    Coaxial(geom_core::Decided),
}

impl<T: geom_core::Decide> ApartAxes<T> {
    /// The pose of the axes `a1` and `a2`, each turned toward its
    /// nappe: `‖a₁ × a₂‖` levered at `arm`, decided under `name`.
    ///
    /// # Errors
    ///
    /// The decision's escalation.
    pub fn posed<N: geom_core::decision::Names>(
        name: N,
        (a1, a2): (Vec3<T>, Vec3<T>),
        arm: geom_core::Lever<T>,
        band: geom_core::Band,
    ) -> Result<AxesPose<T>, N::Escalation> {
        let decided = geom_core::k_stats::decide_reported(
            name,
            geom_core::Margin::levered(a1.cross(a2).norm(), arm),
            band,
        )?;
        Ok(if decided.sign == geom_core::Sign::Zero {
            AxesPose::Coaxial(decided)
        } else {
            AxesPose::Apart(Self { a1, a2 })
        })
    }
}

#[cfg(any(test, feature = "test-support"))]
impl<T: Real> ApartAxes<T> {
    /// Two axes taken as apart without a decision: test builds only, for
    /// a row whose axes are apart by construction.
    #[must_use]
    pub fn fixture(a1: Vec3<T>, a2: Vec3<T>) -> Self {
        Self { a1, a2 }
    }
}

/// **How far a ruling `d` misses two cones through one apex**, each an
/// axis (unit to its rounding) and a slope, read with error-free
/// products and sums so the reading does not degrade as the axes close:
/// `[‖d‖ − 1, d·s − (cos α₁‖a₁‖ + cos α₂‖a₂‖), (d·δ − (cos α₁‖a₁‖ −
/// cos α₂‖a₂‖))/‖δ‖]`, `s = a₁ + a₂`, `δ = a₁ − a₂`. The last fixes the
/// ruling's azimuth about the axes to its own rounding at every tilt,
/// where each cone's own residual fixes it only to that rounding over
/// the tilt. Test builds only.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn apex_ruling_miss(
    d: Vec3<f64>,
    (a1, k1): (Vec3<f64>, geom::ConeSlope<f64>),
    (a2, k2): (Vec3<f64>, geom::ConeSlope<f64>),
) -> [f64; 3] {
    // `Dot2` (Ogita–Rump–Oishi): `f64`'s `difference_dot` from the origin.
    fn exact_dot(a: Vec3<f64>, b: Vec3<f64>) -> f64 {
        <f64 as Real>::difference_dot([a.x, a.y, a.z], [0.0; 3], [b.x, b.y, b.z])
    }
    let (sum, diff) = (a1 + a2, a1 - a2);
    let (n1, n2) = (a1.norm(), a2.norm());
    let norms_diff = exact_dot(sum, diff) / (n1 + n2);
    let on_diff = k1.cosine_less(k2) * n1 + k2.cos() * norms_diff;
    [
        d.norm() - 1.0,
        exact_dot(d, sum) - (k1.cos() * n1 + k2.cos() * n2),
        (exact_dot(d, diff) - on_diff) / diff.norm(),
    ]
}

impl<T: Real> ApartAxes<T> {
    /// The same axes with the second turned toward its other nappe:
    /// apart as before, their sine unchanged.
    #[must_use]
    pub fn second_turned(self) -> Self {
        Self {
            a1: self.a1,
            a2: -self.a2,
        }
    }

    /// The two axes.
    #[must_use]
    pub fn axes(self) -> (Vec3<T>, Vec3<T>) {
        (self.a1, self.a2)
    }
}

/// **Where two cones' fans of rulings meet at a shared apex**, each fan
/// its axis turned toward the nappe it holds ([`ApartAxes`]) and its
/// slope, `tan αᵢ`: a
/// ruling of both is a unit `d` with `d·aᵢ = cos αᵢ·‖aᵢ‖`, the cone
/// about the direction its stored axis states, two planes meeting the
/// unit sphere at most twice. The line of the two planes is
/// `base + t·across`, `base` in the span of `s = a₁ + a₂` and
/// `δ = a₁ − a₂`, read off the Gram system of the two
/// (`d·s = cos α₁‖a₁‖ + cos α₂‖a₂‖`, `d·δ = cos α₁‖a₁‖ − cos α₂‖a₂‖`);
/// `across = (a₁×a₂)/‖a₁×a₂‖`, and it meets the sphere at `t = ±√disc`,
/// `disc = 1 − ‖base‖²`.
///
/// Every quantity that vanishes as the axes close (or open to
/// opposite) is formed from a difference taken directly, so each is read
/// to its own size: `δ` (a difference of nearby coordinates); `s·δ`,
/// which is `‖a₁‖² − ‖a₂‖²`, so the axes' norms enter where the planes
/// do and the system stays exact for axes a rounding off unit; `a₁ × a₂`
/// as `δ × a₁` or `a₁ × s`, whichever factor is the shorter, so no
/// product of unit size cancels; and `cos α₁ − cos α₂` off the slopes'
/// difference ([`geom::ConeSlope::cosine_less`]). So the rulings carry no
/// quotient of a rounding by `‖a₁ × a₂‖`, and the formula is exact at
/// `f64` wherever its pose is decided.
///
/// The axes come posed apart ([`ApartAxes`]): parallel axes are one fan
/// or none at the apex, and the system's determinant vanishes with
/// `‖a₁ × a₂‖²`. The caller decides `disc`'s sign in its own band —
/// negative, the fans meet only at the apex; zero, they touch along one
/// ruling; positive, they cross along the two [`ApexFansMeeting::rulings`].
#[must_use]
pub fn cone_cone_apex_meeting<T: Real>(
    ApartAxes { a1, a2 }: ApartAxes<T>,
    (k1, k2): (geom::ConeSlope<T>, geom::ConeSlope<T>),
) -> ApexFansMeeting<T> {
    let (sum, diff) = (a1 + a2, a1 - a2);
    let (sum2, diff2, apart) = (sum.dot(sum), diff.dot(diff), sum.dot(diff));
    let (n1, n2) = (a1.norm(), a2.norm());
    let (c1, c2) = (k1.cos(), k2.cos());
    let cos_diff = k1.cosine_less(k2);
    let on_sum = c1 * n1 + c2 * n2;
    let on_diff = cos_diff * n1 + c2 * apart / (n1 + n2);
    let det = sum2 * diff2 - apart.powi(2);
    let base = sum * ((diff2 * on_sum - apart * on_diff) / det)
        + diff * ((sum2 * on_diff - apart * on_sum) / det);
    let (by_diff, by_sum) = (diff.cross(a1), a1.cross(sum));
    let shorter = |x: T, y: T| (diff2 - sum2).select_le_zero(x, y);
    let cross = Vec3::new(
        shorter(by_diff.x, by_sum.x),
        shorter(by_diff.y, by_sum.y),
        shorter(by_diff.z, by_sum.z),
    );
    ApexFansMeeting {
        base,
        across: cross.normalize(),
        disc: T::one() - base.dot(base),
    }
}

/// [`cone_cone_apex_meeting`]'s answer: the line the two fans' planes
/// meet in, and where it meets the unit sphere.
#[derive(Clone, Copy, Debug)]
pub struct ApexFansMeeting<T: Real> {
    /// The line's point nearest the apex, at unit scale.
    pub base: Vec3<T>,
    /// Its unit direction, along `a₁ × a₂`.
    pub across: Vec3<T>,
    /// `1 − ‖base‖²`: the square of how far along `across` the line meets
    /// the unit sphere; dimensionless.
    pub disc: T,
}

impl<T: Real> ApexFansMeeting<T> {
    /// The two rulings the fans share, `base ∓ across·√disc`, unit; one
    /// ruling twice where `disc` is zero. Read only once the caller has
    /// decided `disc` is not negative: a negative one is clamped to zero.
    #[must_use]
    pub fn rulings(&self) -> [Vec3<T>; 2] {
        let t = self.disc.max(T::zero()).sqrt();
        [self.base - self.across * t, self.base + self.across * t]
    }
}

/// Classifies and constructs the plane×cone section (spec §3.3): the
/// apex-through degenerates, the axis-normal circle, the tilted ellipse,
/// and the parabola or hyperbola in closed form.
///
/// `reach` is where the section is consumed ([`Reach`]). The arm reads
/// its pose at the apex: `extent` below is [`Reach::lever_from`] the
/// apex, and the line pair is bounded over the reach's window along the
/// axis ([`Reach::range_along`], step 2b).
///
/// Trileans, in order:
///
/// 0. `SectionPoseRead::PlaneConeSin` and `SectionPoseRead::PlaneConeCos`, each metered at
///    `extent` — the two clauses of the cone's convention
///    `α ∈ (0, π/2)`, on the file's band posture (module docs), at the
///    two lanes below that DIVIDE by them (the apex lane by
///    `sin α·‖a×n‖`, the axis-normal lane by `cos α`); either failing
///    refuses [`SectionError::ConeAtTheBand`] before any pose is
///    classified.
/// 1. `SectionPoseRead::PlaneConeApex` — margin the apex's stand-off `δ` from the
///    plane ([`PlaneSite::offset`], meters): Zero ⇒
///    the apex lane (step 2); definite ⇒ step 3.
/// 2. `SectionPoseRead::PlaneConeApexSection` — margin `D = sin α·‖axis×normal‖ −
///    cos α·|axis·normal|` metered at `extent` (the conic-type
///    discriminant, here at its degenerate column: positive exactly when
///    the plane dips inside the cone), read with step 1's apex gap
///    beside it ([`decide_across_reported`]; `SectionPoseRead::PlaneConeApexSectionFloor` decides the
///    definite side): Positive ⇒ step 2b, Zero ⇒ step 2c, Negative ⇒
///    step 2a.
///
///    **Where the real plane's section lies from the apex.** A unit
///    generator `g` meets the real plane `−δ/(g·n)` from the apex (δ
///    the apex gap of step 1), on the nappe the sign names, and `g·n`
///    runs over `[−D, M]` with `M = sin α·‖axis×normal‖ +
///    cos α·|axis·normal|` (mirrored where `axis·normal < 0`). So where
///    `D > 0` one nappe's section starts `|δ|/M` from the apex and the
///    other's `|δ|/D`, with `D ≤ M`; where `D < 0` the section is an
///    ellipse on one nappe, whose farthest point stands `|δ|/|D|` off.
///    Each step below decides one of these distances as a magnitude:
///    Zero serves the apex outcome, Positive leaves the section to
///    steps 3–4.
///
///    2a. `SectionPoseRead::PlaneConeApexPoint` — margin `|δ|/|D|`, the farthest the
///    ellipse reaches: Zero ⇒ [`PlaneConeSection::ApexPoint`].
///
///    2b. `SectionPoseRead::PlaneConeApexPair` — the pair runs through the apex on
///    both nappes. Its margin is the lesser of two bounds on how far it
///    stands from the real plane's section over the consumed points:
///    the farther start `|δ|/D`, and the bound over the reach, whose
///    derivation is [`pair_bound`]'s. Zero ⇒
///    [`PlaneConeSection::ApexLinePair`].
///
///    2c. `SectionPoseRead::PlaneConeApexTangent` — margin `|δ|/M`: the tangent
///    generator stands in for a touching whose clearing nappe may carry
///    no section, so it is bounded by the nearer start. Zero ⇒
///    [`PlaneConeSection::ApexTangentLine`].
/// 3. `SectionPoseRead::PlaneConeNormal` — margin `‖axis×normal‖·arm`, arm the larger of
///    the would-be circle's radius `|δ/c|·tan α` (δ the apex's distance
///    from the plane, `c = axis·normal`) and `extent`, the reach over
///    which the circle stands in for the section; neither depends on
///    where the plane's origin sits. A lane choice
///    ([`closed_form_shown`]): Zero ⇒
///    [`PlaneConeSection::AxisNormalCircle`], built where the axis meets
///    the plane; in band or definite ⇒ step 4.
/// 4. `SectionPoseRead::PlaneConeType` — the same margin `D`, metered at `extent`, off
///    the apex: Negative ⇒ the plane meets every generator once and the
///    section is [`PlaneConeSection::TiltedEllipse`], however
///    near-circular (step 3 is the one decision of circle against
///    ellipse); Zero ⇒
///    a parabola (`D` taken as zero), Positive ⇒ a hyperbola, each
///    [`PlaneConeSection::OpenConic`]. An in-band `D` (a near-parabola)
///    escalates; it is never snapped to either side.
///
/// # Errors
///
/// [`SectionError`] — wrong-lane kinds, the aperture guards, escalations
/// (F6), or a carrier-constructor refusal.
pub fn plane_cone_section<T: Decide>(
    plane: &impl SectionPlane<T>,
    cone: &Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> Result<PlaneConeSection<T>, SectionError> {
    let (section, rows) = plane_cone_section_read(plane, cone, reach, band)?;
    let Some(apex) = rows.apex else {
        return Ok(section);
    };
    // The rows the caller is not handed: the apex lane's curves carry
    // them.
    let zero = rows.tangent.map_or(apex, |tangent| apex.jointly(tangent));
    let on = |line: &Curve3<T>| resting_on(line, zero);
    Ok(match &section {
        PlaneConeSection::ApexLinePair { l1, l2 } => PlaneConeSection::ApexLinePair {
            l1: on(l1),
            l2: on(l2),
        },
        PlaneConeSection::ApexTangentLine(line) => PlaneConeSection::ApexTangentLine(on(line)),
        _ => section,
    })
}

/// **The rows [`plane_cone_section`] decided `Zero` that its section
/// stands on**, each with the margin it was decided on: the apex on the
/// plane (`SectionPoseRead::PlaneConeApex`), where the section is the apex lane's (the
/// line pair, the tangent generator or the apex point), and the plane
/// through the apex tangent to the cone (`SectionPoseRead::PlaneConeApexSection`), where it is
/// the tangent generator.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PlaneConeRows {
    /// `SectionPoseRead::PlaneConeApex` decided `Zero`, the apex lane taken.
    pub(crate) apex: Option<MarginDiag>,
    /// `SectionPoseRead::PlaneConeApexSection` decided `Zero`: the tangent generator.
    pub(crate) tangent: Option<MarginDiag>,
}

/// [`plane_cone_section`], with the rows it decided `Zero` that its
/// section stands on ([`PlaneConeRows`]): one reading, the same
/// decisions in the same order.
///
/// # Errors
///
/// As [`plane_cone_section`].
#[allow(clippy::too_many_lines)] // the one classification, read in order
pub(crate) fn plane_cone_section_read<T: Decide>(
    plane: &impl SectionPlane<T>,
    cone: &Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> Result<(PlaneConeSection<T>, PlaneConeRows), SectionError> {
    let Some(site) = plane.site() else {
        return Err(SectionError::WrongLane {
            expected: "plane×cone",
        });
    };
    let n = site.normal();
    let &Surface::Cone(cone) = cone else {
        return Err(SectionError::WrongLane {
            expected: "plane×cone",
        });
    };
    let (frame, slope, apex) = (cone.held_frame(), cone.slope(), cone.apex());
    let (a, cone_u) = (frame.axis(), frame.u_ref());

    let extent = reach.lever_from(apex);
    // Before the pose trileans, so a refusal here has classified no pose:
    // `route_pose` reads it as unserved.
    let (sin_a, cos_a) = decided_open(
        [SectionPoseRead::PlaneConeSin, SectionPoseRead::PlaneConeCos],
        slope,
        extent,
        band,
    )?;
    let c = a.dot(n);
    let s_vec = a.cross(n);
    let s = s_vec.norm();
    // The conic-type discriminant: its sign is the conic's type off the
    // apex and the generator count through it.
    let discr = sin_a * s - cos_a * c.abs();

    let apex_gap = site.offset(apex);
    let on_plane = decide_reported(SectionPoseRead::PlaneConeApex, Margin::of(apex_gap), band)
        .map_err(SectionError::undecided)?;
    if on_plane.sign == Sign::Zero {
        // Apex lane: generators g(u) = a·cosα + radial(u)·sinα with
        // g·n = 0 ⇔ cos(u − φ) = −cosα·c / (sinα·s). The datum is
        // the discriminant levered at the extent: how far the plane
        // through the apex dips into (or clears) the cone at the
        // extent's generators. The real plane stands `apex_gap` off
        // the apex, which moves its stand-off from every generator
        // point by that much, so `apex_gap` is the swing: the
        // tangent generator is served only where the two together
        // stand inside the zero band, the line pair only where the
        // plane dips in by more than the band past its offset, and
        // the apex point only where it clears by as much.
        let (verdict, section_margin) = decide_across_reported(
            [
                SectionPoseRead::PlaneConeApexSection,
                SectionPoseRead::PlaneConeApexSectionFloor,
            ],
            Margin::levered(discr, extent).value(),
            apex_gap,
            band,
        )
        .map_err(SectionError::undecided)?;
        // Where the real plane's section starts or reaches from the apex
        // (step 2's doc): the apex outcome stands in for it only within
        // the zero band.
        let steep = sin_a * s + cos_a * c.abs();
        let size = apex_gap.abs();
        let (name, bound) = match verdict {
            Sign::Positive => (
                SectionPoseRead::PlaneConeApexPair,
                pair_bound(
                    reach,
                    (apex, frame.axis_unit(), slope),
                    (discr, steep, s),
                    (apex_gap, c),
                ),
            ),
            Sign::Zero => (
                SectionPoseRead::PlaneConeApexTangent,
                Margin::of(size / steep),
            ),
            Sign::Negative => (
                SectionPoseRead::PlaneConeApexPoint,
                Margin::of(size / discr.abs()),
            ),
        };
        if decide_magnitude(name, bound, band)
            .map_err(|e| SectionError::ApexStandOff(e.erased()))?
            == Magnitude::Zero
        {
            let rows = PlaneConeRows {
                apex: Some(on_plane.margin),
                tangent: (verdict == Sign::Zero).then_some(section_margin),
            };
            if verdict == Sign::Negative {
                return Ok((PlaneConeSection::ApexPoint(apex), rows));
            }
            let fan = ApexFan {
                a,
                u: cone_u,
                v: a.cross(cone_u),
                sin_a,
                cos_a,
            };
            let phi = fan.azimuth(n);
            // Held where the section is consumed, as the plane × cylinder
            // rulings are, and not at the apex, which stands as far off as
            // the cone is slender: an edge on the ruling stores its origin.
            let gen_at = |u: T| -> Curve3<T> {
                let ruling = geom::Line {
                    origin: apex,
                    dir: fan.ruling(u),
                };
                Curve3::line(reach.foot_on(ruling), ruling.dir)
            };
            return Ok((
                if verdict == Sign::Zero {
                    // A graze's one root is the extremum of g·n over the
                    // azimuth: φ where the normal leans down the axis
                    // (c < 0), φ + π where it leans up. The residue's
                    // quotient sits up to the band off ∓1 here, and its acos
                    // √(2·band) off the extremum. `c` is definite on this
                    // arm: D Zero puts |c| at tan α·s, and the aperture
                    // guard decided sin α.
                    let half_turn = T::pi() * T::from_f64(0.5);
                    // copysign-mint: asked — the plane × cone graze: the one generator lies a quarter
                    // turn either side of the normal's azimuth by the sign of c, which the apex-reach
                    // decision has made definite on this arm
                    PlaneConeSection::ApexTangentLine(gen_at(
                        phi + half_turn.copysign(c) + half_turn,
                    ))
                } else {
                    // Clamped acos argument (outward-rounding can push
                    // it a hair past ±1 at the tangency boundary —
                    // min/max are Real lattice ops, evaluation-legal).
                    let delta = ((T::zero() - cos_a * c) / (sin_a * s))
                        .min(T::one())
                        .max(T::zero() - T::one())
                        .acos();
                    PlaneConeSection::ApexLinePair {
                        l1: gen_at(phi + delta),
                        l2: gen_at(phi - delta),
                    }
                },
                rows,
            ));
        }
    }
    let rows = PlaneConeRows::default();
    // The section of a plane off the apex, or of one whose section
    // starts or reaches past the band from it (steps 2a–2c): the
    // axis-normal circle, else the conic the tilt makes. A Zero here
    // stands the circle in for the plane's true section, so the tilt's
    // sine is levered at the longest reach over which that stand-in is
    // read: the circle's own radius, and the extent the conic type is
    // metered at. Tilting the plane by `s` about the circle's centre
    // moves it by at most `s` times the reach, so a Zero at the larger
    // of the two keeps every point the section is read at within the
    // zero band. Both are read off the plane's NORMAL, never its stored
    // origin: a plane along the axis (`s = 1`) reads definite at the
    // extent wherever its origin sits, however close it passes the
    // apex.
    //
    // The circle is built where the axis meets the plane, at
    // `t = −δ/c` from the apex (`c` is ±1 within the band here).
    let t = (T::zero() - apex_gap) / c;
    let rim_r = t.abs() * slope.get();
    // A circle with no cover (the plane along the axis puts it at no
    // finite point) is no candidate section, and adds no reach.
    let arm = geom::cover::Cover::circle(geom::cover::Core {
        axis: geom::Line {
            origin: apex + a * t,
            // The square frame's axis, `a/|a|`: a normalization, so in
            // interval arithmetic it encloses the unit axis.
            dir: UnitVec3::along(a),
        },
        radius: rim_r,
    })
    .map_or(extent, |c| ExtentBall::of_cover(&c).lever().max(extent));
    match closed_form_shown(
        SectionPoseRead::PlaneConeNormal,
        Margin::levered(s, arm),
        band,
    )
    .map_err(SectionError::undecided)?
    {
        // The cone's own frame at the circle's centre: held, so nothing
        // is decided or re-squared. The radius `|δ/c|·tan α` is never
        // zero here. A gap past the band leaves it at least
        // `ε·tan α ≥ ε²/extent`, far above underflow. A gap inside the
        // band (zero included) reaches this row only from the apex lane's
        // pair arm, which decided `D·extent` past the band; and a Zero
        // here puts `s·arm ≤` the band with `arm ≥ extent`, so
        // `D·extent ≤ sin α·s·extent` is under the band: the two cannot
        // both hold. A zero radius is a size refusal like any other.
        Some(square) => Ok((
            PlaneConeSection::AxisNormalCircle(resting_on(
                &Curve3::Circle(geom::Circle::new(
                    frame.with_origin(apex + a * t),
                    section_size(rim_r, "axis-normal circle's radius")?,
                )),
                square,
            )),
            rows,
        )),
        None => {
            let tilt = ConeTilt::new(c, s, (sin_a, cos_a), discr);
            match decide(
                SectionPoseRead::PlaneConeType,
                Margin::levered(discr, extent),
                band,
            )
            .map_err(SectionError::undecided)?
            {
                Sign::Negative => {
                    let major = tilt.half_axis(apex_gap.abs());
                    let minor = apex_gap.abs() * sin_a / tilt.k.sqrt();
                    // The axis-normal reading above left `s` read
                    // off the zero band, so the minor direction is
                    // defined.
                    let u_major = tilted_section_major(n, s_vec);
                    // The ellipse is held on its arc at its vertex nearer
                    // the apex's foot, read where the plane meets that
                    // ruling (`ConeTilt::near_vertex`, finite toward the
                    // parabola): the apex's foot on the plane moved along
                    // the major axis, in the plane by construction. The
                    // arc there is stored at its own scale however far
                    // the centre lies; the centre lies from it along
                    // `δσ·û` and is not computed here. The vertex is
                    // itself derived, and off a slender cone's wall it can
                    // stand as far as the apex:
                    // work/curve/a-slender-cones-ellipse-is-held-at-its-vertex-by-the-apex.md
                    // copysign-mint: owed — the apex gap signed by c (δσ), naming the near vertex;
                    // the nominal census not re-asked since it arrived;
                    // work/green/main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling.md
                    let delta_sigma = apex_gap * tilt.c.unit_sign();
                    let vertex = apex - n * apex_gap + u_major * tilt.near_vertex(delta_sigma);
                    // copysign-mint: owed — the major axis turned toward the apex by δσ's sign; the
                    // nominal census not re-asked since it arrived;
                    // work/green/main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling.md
                    let toward = u_major * (T::zero() - delta_sigma.unit_sign());
                    // `SectionPoseRead::PlaneConeType` decided the tilt short of the
                    // generators, so both semi-axes are the apex's gap
                    // times a positive factor. Neither is zero: a gap
                    // inside the band reaches here only past the apex
                    // lane's point arm, whose bound `|δ|/|D|` then
                    // passed the band, so `|δ| > ε·|D| > ε²/extent`; the
                    // minor `|δ|·sin α/√k` is then above
                    // `ε³/extent²`, far from underflow, and a gap past
                    // the band is larger still.
                    let e = Curve3::ellipse_anchored(
                        vertex,
                        n,
                        toward,
                        (
                            section_size(major, "tilted ellipse's major semi-axis")?,
                            section_size(minor, "tilted ellipse's minor semi-axis")?,
                        ),
                    )?;
                    Ok((PlaneConeSection::TiltedEllipse(e), rows))
                }
                verdict @ (Sign::Zero | Sign::Positive) => Ok((
                    PlaneConeSection::OpenConic(OpenConicSection::new(
                        if verdict == Sign::Zero {
                            OpenConic::Parabola
                        } else {
                            OpenConic::Hyperbola
                        },
                        (n, apex_gap),
                        apex,
                        tilt,
                        tilted_section_major(n, s_vec),
                    )),
                    rows,
                )),
            }
        }
    }
}

/// **How far [`PlaneConeSection::ApexLinePair`] stands from the real
/// plane's section over what `reach` consumes** (step 2b): the lesser of
/// the far start `|δ|/D`, read at the apex, and the bound over the
/// consumed span and nappes, `max(t₀ − ρ, 0) + H` per nappe the reach
/// touches, beside the served lines' own rounding. `gap` is the apex's
/// stand-off `δ` ([`PlaneSite::offset`]) and `c` the axis' normal
/// component.
///
/// **The derivation.** Write `c = a·n`, `s = |a×n|`, `D = sin α·s −
/// cos α·|c| > 0` on this lane, `M = sin α·s + cos α·|c|`. A unit
/// generator at azimuth `u` has `g·n = s·sin α·(cos(u − φ) − cos γ)`,
/// `cos γ = −c·cos α/(s·sin α)`; the served lines `L±` lie at `u = φ ± γ`,
/// and `s·sin γ = σ = √(D·M)/sin α`, the sine of the dihedral angle
/// between the plane and the cone along `L±`.
///
/// 1. *A section point's distance from a served line.* The section
///    point on `g` is `X = −δ/(g·n)·g`. `X` and `L+` lie in the plane
///    through `g` and `L+`, which meets the real plane in a line parallel
///    to `L+`, so `dist(X, L+) = |δ|·sin∠(g, L+)/|g·n|`, with
///    `sin∠ ≤ |g − g+| = 2·sin α·|sin(Δu/2)|`. With `w = (u − φ)/2`,
///    `p = |sin(w + γ/2)|`, `q = |sin(w − γ/2)|`: `|g·n| = 2s·sin α·p·q`,
///    `dist(X, L+) ≤ |δ|/(s·p)` and `dist(X, L−) ≤ |δ|/(s·q)`.
/// 2. *Over the consumed points.* A consumed point stands `ρ` or more
///    from the apex, so `p·q ≤ |δ|/(2ρ·s·sin α)`; the two angles differ
///    by `γ`, so `p + q ≥ sin γ`. With `P = max(p, q)`, `Q = min(p, q)`:
///    `P ≥ sin γ − Q ≥ sin γ − p·q/P`, so `P² − sin γ·P +
///    |δ|/(2ρ·s·sin α) ≥ 0`, and `P ≥ sin γ/2` is no less than its
///    smaller root; so `P` clears the larger root wherever the
///    discriminant is non-negative, and
///    `dist(X, pair) ≤ |δ|/(s·P) ≤ H = 2|δ|/(σ + √max(σ² − 2s|δ|/(ρ·sin α), 0))`:
///    `2|δ|/σ` anywhere, the asymptote's offset `|δ|/σ` far out.
/// 3. *A consumed point `τ·g+` of a served line,* on the nappe whose
///    section starts `t₀` from the apex. That nappe's branch has its
///    vertex at its start (`u = φ`, or `φ + π`, where `|g·n|` peaks), and
///    the half-branch from there to `L+`'s asymptote has `p ≥ q`: there
///    `s·p = s·P`, so step 2 bounds its points' distance from `L+` itself
///    by `H`. Its feet on `L+` run from at most `t₀` out to infinity, so
///    one of its points has its foot at `max(|τ|, t₀)`, and the line point
///    stands within `max(t₀ − |τ|, 0) + H ≤ max(t₀ − ρ, 0) + H`. A
///    window holding the apex consumes the apex, which stands the nearer
///    start off. A consumer reads a chord between two points of the
///    window, and the axial coordinate is linear along a segment, so the
///    window is all a served line's consumed points can reach.
/// 4. *The starts.* The nappe `+a` starts `|δ|/M` from the apex where
///    `δ·c < 0`, else `|δ|/D`; the nappe `−a` the other. `c`'s sign is
///    read plain: where rounding flips it, it moves a start by a relative
///    `2·cos α·|c|/M`, at most the `2u/D` this lane already reads `D` to.
///    No row can pin a charge on it: the move is under `D`'s own
///    rounding, so a body shows it only on a knife edge built for it.
/// 5. *The lines' own rounding*, which near tangency amplifies, read
///    with `u` per operation on unit vectors. The frame's axis is
///    charged `u` and its seam a tilt `τ = 6u`, the value `Frame::square`
///    charged on the frame it re-squared. It bounds neither reading now:
///    read as its rotation the stored seam is square (tilt 0), read as
///    stored it stands up to `8u` off (the mint invariant, 4 u per
///    column); the difference is uncharged rounding of the stored frame,
///    as at every reader. Owed a re-posing with this step's charge.
///    `ĉ` is `3u` off and `s` `4u` off, each a further `u` for the axis,
///    so `cos γ` is `4u·cot α/s + (5u/s + 6u)·|cos γ|` off (the sine
///    and the cosine are each within `u`, so their quotient is `3u`
///    off); `acos` turns that by `s/σ` (`sin γ = σ/s`) and adds `2u`. `φ`,
///    the `atan2` of the normal's two components across the axis, each `3u`
///    off and together `s` long, is `5u/s` off, and the frame's lean off the
///    stored axis turns it by `(u + τ)·|c|/s` more; the sum and its sine and
///    cosine add `12u`. A line turned `Δ` in azimuth moves `sin α·Δ` per
///    unit of its distance from the apex; its direction leans `τ·sin α` with
///    the seam and `u·cos α` with the axis, and its own sum adds `3u`: so
///    `u·((4·cos α + 5·sin α + 6s·sin α)/σ + (6 + τ/u)·sin α/s + (12 +
///    τ/u)·sin α + 4)` per unit of the farthest consumed point's distance
///    from the apex, `max(|lo|,
///    |hi|)/cos α` over the window.
/// 6. *The window's own rounding* is not charged. Each `(x − apex)·a`
///    is plain arithmetic, as is a caller's `below`/`above`, and is off
///    by about `3u·|x − apex|`. That moves `ρ`, and `start` through it,
///    by about `3u·|x − apex|/cos α`, which is `3u·ρ/cos²α` for a point
///    on the cone. Step 5's term less what it charges the frame, at
///    least `(12·sin α + 3)·u·ρ/cos α`, covers that up to `α ≈ 78°`;
///    the frame's terms charge errors the window rounding is not.
///
/// `ρ` is the least `|(x − apex)·a|` over the reach's window along the
/// axis ([`Reach::range_along`]) over `cos α`, zero where the window
/// holds the apex; a nappe counts where the window reaches past the apex
/// into it. Every term is a `min`, `max`, sum, product or quotient of
/// non-negative lengths, each read through its door, so an `Interval`
/// run encloses the margin and its sign choices hull both arms where
/// undecided. `D > 0` on this lane, so every divisor is positive; `ρ` is
/// floored at the least positive `f64`, which leaves `H` at its `ρ = 0`
/// value `2|δ|/σ`.
#[allow(clippy::many_single_char_names)] // the derivation's own symbols
fn pair_bound<T: geom_core::spline::SpanLocate>(
    reach: &Reach<T>,
    (apex, a, slope): (Point3<T>, UnitVec3<T>, geom::ConeSlope<T>),
    (d, m, s): (T, T, T),
    (gap, c): (T, T),
) -> Margin<T> {
    let zero = T::zero();
    let size = gap.abs();
    let far = size / d;
    let near = size / m;
    let crate::extent::GeneratorReach {
        window: (lo, hi),
        sin_cos: (sin_a, cos_a),
        lever: generator,
    } = reach.generator_lever(
        geom::Line {
            origin: apex,
            // The cone's frame axis, its witness.
            dir: a,
        },
        slope,
    );
    let rho = lo.max(zero - hi).max(zero) / cos_a;
    // `δ·c < 0` puts the near start on `+a` (step 4).
    let unlike = |when_unlike: T, when_like: T| {
        gap.select_le_zero(
            c.select_le_zero(when_like, when_unlike),
            c.select_le_zero(when_unlike, when_like),
        )
    };
    let (plus, minus) = (unlike(near, far), unlike(far, near));
    let start = hi
        .select_le_zero(zero, (plus - rho).max(zero))
        .max((zero - lo).select_le_zero(zero, (minus - rho).max(zero)))
        .max(lo.max(zero - hi).select_le_zero(near, zero));
    let sigma_sq = d * m / sin_a.powi(2);
    let floor = T::from_f64(f64::MIN_POSITIVE);
    let lean = T::from_f64(2.0) * s * size / (sin_a * rho.max(floor));
    let offset = T::from_f64(2.0) * size / (sigma_sq.sqrt() + (sigma_sq - lean).max(zero).sqrt());
    // The seam's tilt `τ/u` (step 5).
    let tau = T::from_f64(6.0);
    let turn = (T::from_f64(4.0) * cos_a + T::from_f64(5.0) * sin_a + T::from_f64(6.0) * s * sin_a)
        / sigma_sq.sqrt()
        + (T::from_f64(6.0) + tau) * sin_a / s
        + (T::from_f64(12.0) + tau) * sin_a
        + T::from_f64(4.0);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let azimuth = Margin::levered(T::from_f64(0.5 * f64::EPSILON) * turn, generator).value();
    Margin::of(far.min(start + offset) + azimuth)
}

// ---------------------------------------------------------------------
// plane × torus
// ---------------------------------------------------------------------

/// The classified plane×torus section — the axis-aligned
/// configurations' closed forms (the trileans run before any rung, C5;
/// **no fitted chord anywhere in this arm** — every constructible locus
/// is an exact `Circle` or `Spiric`). Everything tilted refuses typed
/// as routed to the general rung, which the section value builds
/// ([`crate::PlaneTorusPose`]).
#[derive(Clone, Debug)]
pub enum PlaneTorusSection<T: Real> {
    /// Axis-containing plane: the TWO meridian circles — radius `r`,
    /// carrier axis the plane normal, centres `c ± m·R` for
    /// `m = (n × a)`, the in-plane radial; `u_ref` is the torus axis
    /// `a` (in-plane and ⊥ the carrier axis in the decided
    /// configuration). Zero-residual-by-construction against both
    /// implicit forms in ℝ. The `+m`/`−m` assignment is a
    /// deterministic placement (D9), not a verdict.
    MeridianCircles {
        /// The circle centred at `c + m·R`.
        c1: Curve3<T>,
        /// The circle centred at `c − m·R`.
        c2: Curve3<T>,
    },
    /// Axis-parallel plane OFF the axis, short of the inner equator
    /// (`0 < |d| < R − r` for the stand-off `d = n·(q − c)`): the
    /// spiric's TWO ovals, each the [`Curve3::Spiric`]
    /// [`Curve3::spiric`] mints from the torus and the plane's normal. Zero-residual-by-construction
    /// against both implicit forms in ℝ.
    SpiricOvals {
        /// The oval on the `+a × n` side of the plane's trace of the
        /// axis: `u_ref = n`, `offset = d`.
        s1: Curve3<T>,
        /// The oval on the `−a × n` side: `u_ref = −n`, `offset = −d`.
        s2: Curve3<T>,
    },
    /// Axis-normal plane cutting the tube (`|h| < r` for
    /// `h = (q − c)·a`): TWO concentric circles — radii
    /// `R ± √((r−|h|)(r+|h|))`, common centre `c + a·h` on the axis,
    /// carrier axis the torus axis, `u_ref` the torus's own seam
    /// direction as stored: ⊥ the axis by the torus's [`geom::Frame`],
    /// rigid by its type.
    /// Zero-residual-by-construction against both implicit forms in ℝ.
    ConcentricCircles {
        /// The outer circle, radius `R + √(r² − h²)`.
        c1: Curve3<T>,
        /// The inner circle, radius `R − √(r² − h²)`.
        c2: Curve3<T>,
    },
    /// Axis-normal plane at `|h| = r`: the tangency circle of radius
    /// `R` — **classification data, not a constructible edge** (the
    /// `TangentLine`/`TangentPoint` lineage, C7: the transversality
    /// margin dies along the whole locus). The section value lists it
    /// as the tangency's locus ([`crate::ClassCarrier::Tangent`], under
    /// `SectionPoseRead::PlaneTorusCap`), which no section carries.
    TangentCircle(Curve3<T>),
    /// Axis-normal plane at `|h| > r`: no intersection.
    Empty,
}

/// The rows [`plane_torus_section`] reads the spiric regime under
/// ([`geom::spiric_regime`]).
const PT_SPIRIC_REGIME: geom::SpiricRegimeSites = geom::SpiricReader::PlaneTorus.sites();

/// Classifies and constructs the plane×torus axis-aligned sections.
///
/// Trileans, in order (named lever arms per D4 ¶1):
///
/// 1. The ring convention `R > r > 0` is the torus's own
///    ([`geom::RingTorus`], decided where it was minted): a spindle or
///    horn torus's meridian circles meet or cross on the axis, so no
///    closed form below would be well-posed on one, and none is a torus.
/// 2. `SectionPoseRead::PlaneTorusAxisIn` — margin `(a·n)·extent` (the axis' angle off
///    the plane, metered at the operand extent), a lane choice
///    ([`closed_form_shown`]; in band or definite ⇒ step 3): Zero ⇒ the axis
///    DIRECTION lies in the plane; then `SectionPoseRead::PlaneTorusAxisGap` — margin
///    the stand-off `d = n·(q − c)` (meters, the plane's origin less
///    the centre, read along the normal), read with the meridian
///    circles' lean `r·(a·n)` beside it ([`decide_across_reported`]): Zero ⇒ the plane CONTAINS the
///    axis ⇒ [`PlaneTorusSection::MeridianCircles`], each standing at
///    most that sum off the plane; definite (`SectionPoseRead::PlaneTorusAxisGapFloor`) ⇒ the
///    axis-parallel plane OFF the axis, and then the spiric's regime
///    ([`geom::spiric_regime`] under `geom::SpiricSite::PlaneTorusOffAxis` and
///    `geom::SpiricSite::PlaneTorusTwoOvals` / `geom::SpiricSite::PlaneTorusTwoOvalsFloor`, `d` that same
///    gap), read with that tilt displacement beside it: two ovals ⇒
///    [`PlaneTorusSection::SpiricOvals`], minted through
///    [`Curve3::spiric`]; otherwise the section is a node, a folded
///    loop or empty, and refuses as routed to the general rung.
/// 3. `SectionPoseRead::PlaneTorusNormal` — margin `‖a×n‖·(R + r)` (the tilt angle's
///    sine, metered at the largest radius a circle of the section can
///    have, which it stands off the plane by that sine times), a lane
///    choice ([`closed_form_shown`]; in band or definite ⇒ step 4): Zero ⇒
///    the plane is
///    perpendicular to the axis; then `SectionPoseRead::PlaneTorusCap` — margin `r − |h|`
///    (meters, `h = d/(a·n)` the depth of the plane's crossing of the
///    axis, `d` the stand-off, so independent of where the plane's
///    origin is stored), read with that tilt displacement beside it
///    ([`decide_across_reported`]); each circle is minted at that crossing and
///    stands at most the levered tilt off the plane:
///    Positive ⇒ [`PlaneTorusSection::ConcentricCircles`], Zero ⇒
///    [`PlaneTorusSection::TangentCircle`] (classification data),
///    Negative ⇒ [`PlaneTorusSection::Empty`].
/// 4. Everything else ⇒ [`SectionError::RoutesToGeneralRung`]: the
///    general rung's pose ([`crate::PlaneTorusPose`]), whose loops the
///    section value counts and marches, the bitangent (Villarceau)
///    two-circle case among them.
///
/// Steps 2 and 3 are lane choices though a tilt can change the loop
/// count: the count is read by rows each lane carries (`SectionPoseRead::PlaneTorusCap` and
/// the spiric regime here, with the tilt beside them), and every
/// consumer of [`SectionError::RoutesToGeneralRung`] refuses, so no count
/// is served off this lane. A tangency reader, which acts on the tangent
/// circle, takes them as structural (`plane_torus_tangent_circle`).
///
/// The form is `atan2`-free and branch-cut-free by construction, so the
/// `Interval` lane takes it unchanged: there is no lane fork here.
///
/// # Errors
///
/// [`SectionError`] — wrong-lane kinds, in-band escalations (F6), the general-rung routing refusal, or the
/// spiric constructor's own refusal ([`SectionError::Spiric`]).
pub fn plane_torus_section<T: Decide>(
    plane: &impl SectionPlane<T>,
    torus: &Surface<T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<PlaneTorusSection<T>, SectionError> {
    plane_torus_section_read(plane, torus, extent, band).map(|(section, _)| section)
}

/// [`plane_torus_section`], with the cap gap's `Zero` margin where it
/// decided the tangent circle ([`PlaneTorusSection::TangentCircle`]): the
/// tangency the section value lists that circle's component under.
///
/// # Errors
///
/// As [`plane_torus_section`].
pub(crate) fn plane_torus_section_read<T: Decide>(
    plane: &impl SectionPlane<T>,
    torus: &Surface<T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<ReportedSection<T>, SectionError> {
    plane_torus_read(plane, torus, extent, band, ClassRead::Lane)
}

/// **The tangent circle of a plane normal to a torus's axis touching its
/// tube** ([`PlaneTorusSection::TangentCircle`]), with the cap gap's Zero
/// margin that decided it; `None` for any other plane. A tangency reader
/// acts on the circle, so whether the section is one at all decides that
/// tangency: the axis rows are structural here and refuse in band. An
/// axis lying in the plane cuts meridians or ovals, never a parallel, so
/// that section is not read.
///
/// # Errors
///
/// An axis row or the cap gap in band.
pub(crate) fn plane_torus_tangent_circle<T: Decide>(
    plane: &impl SectionPlane<T>,
    torus: &Surface<T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<Option<(Curve3<T>, MarginDiag)>, SectionError> {
    let parts = plane_torus_parts(plane, torus)?;
    let (n, a) = (parts.site.normal(), parts.frame.axis());
    let class = ClassRead::Structural;
    if class
        .shown(
            SectionPoseRead::PlaneTorusAxisIn,
            Margin::levered(a.dot(n), extent),
            band,
        )
        .map_err(SectionError::undecided)?
        .is_some()
    {
        return Ok(None);
    }
    Ok(match axis_normal_reported(&parts, band, class)? {
        Some((PlaneTorusSection::TangentCircle(circle), Some(margin))) => Some((circle, margin)),
        _ => None,
    })
}

/// How a consumer takes a class row's answer (D3, `[verdicts.consumers]`).
#[derive(Clone, Copy)]
enum ClassRead {
    /// A lane choice: [`closed_form_shown`].
    Lane,
    /// A structural act: Zero shows the class, in band refuses.
    Structural,
}

impl ClassRead {
    fn shown<N: geom_core::decision::Names, T: Decide>(
        self,
        name: N,
        margin: Margin<T>,
        band: Band,
    ) -> Result<Option<MarginDiag>, N::Escalation> {
        match self {
            Self::Lane => closed_form_shown(name, margin, band),
            Self::Structural => {
                decide_reported(name, margin, band).map(|decided| decided.at_zero())
            }
        }
    }
}

/// **A plane and a torus as the plane × torus readings take them**: the
/// plane's point and unit normal, the torus's frame and its ring
/// ([`geom::RingTorus`]), and the lever its axis-normal tilt is read
/// over (the torus's own ball).
struct PlaneTorus<T: Real> {
    site: PlaneSite<T>,
    frame: geom::Frame<T>,
    radii: [T; 2],
    ring: geom::RingTorus<T>,
    tilt_lever: geom_core::Lever<T>,
}

fn plane_torus_parts<T: Decide>(
    plane: &impl SectionPlane<T>,
    torus: &Surface<T>,
) -> Result<PlaneTorus<T>, SectionError> {
    let wrong = || SectionError::WrongLane {
        expected: "plane×torus",
    };
    let Some(site) = plane.site() else {
        return Err(wrong());
    };
    let &Surface::Torus { frame, ring } = torus else {
        return Err(wrong());
    };
    Ok(PlaneTorus {
        site,
        frame,
        radii: [ring.major_radius(), ring.minor_radius()],
        ring,
        tilt_lever: ExtentBall::of_covered(torus.cover().as_ref().ok()).lever(),
    })
}

fn plane_torus_read<T: Decide>(
    plane: &impl SectionPlane<T>,
    torus: &Surface<T>,
    extent: geom_core::Lever<T>,
    band: Band,
    class: ClassRead,
) -> Result<ReportedSection<T>, SectionError> {
    let parts = plane_torus_parts(plane, torus)?;
    let (site, [big_r, r], ring) = (parts.site, parts.radii, parts.ring);
    let n = site.normal();
    let (c, a) = (parts.frame.origin(), parts.frame.axis());

    // The axis tilt is levered at the extent for the fork alone. Each
    // served row below decides the displacement it puts on its minted
    // curves beside its own position datum, so no served circle leans on
    // the extent being long.
    let tilt = Margin::levered(a.dot(n), extent);
    match class
        .shown(SectionPoseRead::PlaneTorusAxisIn, tilt, band)
        .map_err(SectionError::undecided)?
    {
        Some(in_plane) => {
            // The axis direction lies in the plane: containing vs
            // offset, by the stand-off `d`. A meridian circle is minted
            // on the torus about its centre, which stands `d` off the
            // plane, and its points lean off the plane by up to
            // `r·|a·n|` more, so the two are decided as one sum. An oval
            // is minted in a plane that the tilt moves off the real one
            // by up to the levered tilt, read beside its own gap.
            let d = T::zero() - site.offset(c);
            match decide_across_reported(
                [
                    SectionPoseRead::PlaneTorusAxisGap,
                    SectionPoseRead::PlaneTorusAxisGapFloor,
                ],
                d,
                r * a.dot(n),
                band,
            )
            .map_err(SectionError::undecided)?
            {
                (Sign::Zero, contained) => {
                    // The plane contains the axis: the two meridian
                    // circles. `n ⊥ a` in the decided configuration,
                    // so `n × a` is unit up to rounding; normalized
                    // for the frame all the same.
                    let m = n.cross(a).normalize();
                    let zero = in_plane.jointly(contained);
                    let circle_at = |center: Point3<T>| {
                        resting_on(&section_circle(center, (n, a), ring.minor()), zero)
                    };
                    Ok((
                        PlaneTorusSection::MeridianCircles {
                            c1: circle_at(c + m * big_r),
                            c2: circle_at(c - m * big_r),
                        },
                        None,
                    ))
                }
                (Sign::Positive | Sign::Negative, _) => {
                    // Off the axis: the spiric's regime, read with the
                    // tilt that moves the minted ovals' plane beside it.
                    match geom::spiric_regime(ring, d, tilt.value(), PT_SPIRIC_REGIME, band)
                        .map_err(SectionError::undecided)?
                    {
                        geom::SpiricRegime::TwoOvals => {}
                        geom::SpiricRegime::PastInnerEquator => {
                            return Err(SectionError::RoutesToGeneralRung {
                                pair: "plane×torus",
                                why: "an axis-parallel plane at or past the torus's inner \
                                      equator cuts a node, one folded loop or nothing — not \
                                      the two ovals the spiric carries — which is the general \
                                      rung's pose (crate::PlaneTorusPose)",
                            });
                        }
                        // Unreachable: `SectionPoseRead::PlaneTorusAxisGapFloor` read `|d|`, less the
                        // lean, definite, so `d` alone reads definite too.
                        geom::SpiricRegime::ThroughAxis => {
                            return Err(SectionError::RoutesToGeneralRung {
                                pair: "plane×torus",
                                why: "the plane read both off the torus's axis and through it",
                            });
                        }
                    }
                    // `(a, n, d)` names the oval on the `+a × n` side
                    // of the plane's trace, and `(a, −n, −d)` the other
                    // (the variant's docs).
                    let oval = |u: Vec3<T>, offset: T| {
                        Curve3::spiric(c, a, u, ring, offset, band)
                            .map(|oval| resting_on(&oval, in_plane))
                            .map_err(|e| match e.escalation() {
                                Some(diag) => SectionError::undecided_on(diag),
                                None => SectionError::Spiric(e),
                            })
                    };
                    Ok((
                        PlaneTorusSection::SpiricOvals {
                            s1: oval(n, d)?,
                            s2: oval(-n, -d)?,
                        },
                        None,
                    ))
                }
            }
        }
        None => {
            axis_normal_reported(&parts, band, class)?.ok_or(SectionError::RoutesToGeneralRung {
                pair: "plane×torus",
                why: "generic tilt cuts a spiric quartic — the bitangent \
                  (Villarceau) two-circle configuration included — which is \
                  the general rung's pose (crate::PlaneTorusPose)",
            })
        }
    }
}

/// **The plane × torus section where the plane is normal to the axis**
/// ([`plane_torus_section`]'s step 3, read as `class` reads it): `None`
/// where `SectionPoseRead::PlaneTorusNormal` shows the plane not normal to the axis.
fn axis_normal<T: Decide>(
    parts: &PlaneTorus<T>,
    band: Band,
    class: ClassRead,
) -> Result<Option<PlaneTorusSection<T>>, SectionError> {
    axis_normal_reported(parts, band, class).map(|read| read.map(|(section, _)| section))
}

/// A plane × torus section with the cap gap's margin where it read
/// `Zero` ([`axis_normal_reported`]).
type ReportedSection<T> = (PlaneTorusSection<T>, Option<MarginDiag>);

/// [`axis_normal`], with the margin the cap gap was decided on where it
/// read `Zero`.
fn axis_normal_reported<T: Decide>(
    parts: &PlaneTorus<T>,
    band: Band,
    class: ClassRead,
) -> Result<Option<ReportedSection<T>>, SectionError> {
    let (site, [big_r, r], frame) = (parts.site, parts.radii, parts.frame);
    let n = site.normal();
    let (c, a) = (frame.origin(), frame.axis());
    let tilt = Margin::levered(a.cross(n).norm(), parts.tilt_lever);
    let Some(square) = class
        .shown(SectionPoseRead::PlaneTorusNormal, tilt, band)
        .map_err(SectionError::undecided)?
    else {
        return Ok(None);
    };
    // The plane is perpendicular to the axis: the concentric-circle
    // lane, by the depth `h` of the plane's crossing of the axis,
    // wherever its origin is stored. The circles are minted there, so a
    // circle of radius `ρ ≤ R + r` stands at most `ρ·‖a×n‖`, under the
    // levered tilt, off the plane, and the plane's depth into the tube
    // moves by at most as much across them: the cap gap is decided
    // beside it.
    let h = (T::zero() - site.offset(c)) / a.dot(n);
    let center = c + a * h;
    // The torus's own frame at the circles' centre: held.
    let circle_at = |radius| {
        resting_on(
            &Curve3::Circle(geom::Circle::new(frame.with_origin(center), radius)),
            square,
        )
    };
    let (cap, margin) = decide_across_reported(
        [
            SectionPoseRead::PlaneTorusCap,
            SectionPoseRead::PlaneTorusCapFloor,
        ],
        r - h.abs(),
        tilt.value(),
        band,
    )
    .map_err(SectionError::undecided)?;
    Ok(Some((
        match cap {
            Sign::Positive => {
                // The interval-square tripwire does not bite: both
                // factors are definitely positive after the trilean
                // (never a spuriously negative bracket under a sqrt).
                let w = ((r - h.abs()) * (r + h.abs())).sqrt();
                // The cap gap gives `w < r`, and the ring `R − r` past
                // the band, so `R − w > R − r`: both radii are sizes
                // wherever they are bounded.
                PlaneTorusSection::ConcentricCircles {
                    c1: circle_at(section_size(big_r + w, "outer circle's radius")?),
                    c2: circle_at(section_size(big_r - w, "inner circle's radius")?),
                }
            }
            Sign::Zero => PlaneTorusSection::TangentCircle(circle_at(parts.ring.major())),
            Sign::Negative => PlaneTorusSection::Empty,
        },
        // The circle's margin is the cap gap's alone: the axis-normal
        // tilt enters it only as the slack the gap is decided across.
        (cap == Sign::Zero).then_some(margin),
    )))
}

/// **A plane against a torus, read on the axis-normal reading alone**
/// ([`plane_torus_section`]'s step 3, its rows structural as a tangency
/// reader takes them, `plane_torus_tangent_circle`): `Ok(None)` where the
/// plane's tilt off the axis-normal is decided definite, and otherwise
/// the axis-normal section: two concentric circles, the tangent circle
/// of a plane on the tube's top or bottom, or nothing. The section
/// certificate reads a tangency's parallel here.
///
/// # Errors
///
/// As [`plane_torus_section`]: the ring guard, and the tilt or the cap
/// gap in band.
pub fn plane_torus_axis_normal<T: Decide>(
    plane: &impl SectionPlane<T>,
    torus: &Surface<T>,
    band: Band,
) -> Result<Option<PlaneTorusSection<T>>, SectionError> {
    axis_normal(
        &plane_torus_parts(plane, torus)?,
        band,
        ClassRead::Structural,
    )
}

// ---------------------------------------------------------------------
// cone × cylinder, the coaxial configuration only
// ---------------------------------------------------------------------

/// **The cone × sphere section, the coaxial configuration only**
/// ([`cone_sphere_section`]).
#[derive(Clone, Debug)]
pub enum ConeSphereSection<T: Real> {
    /// The sphere crosses the cone: one circle per root station of the
    /// sphere along the cone's axis, each centred on the axis, normal to
    /// it, on the cone's own frame moved there. A root at the apex is a
    /// point, and lists no circle.
    CoaxialCircles(Vec<Curve3<T>>),
    /// The sphere touches the cone along one circle: classification data.
    TangentCircle(Curve3<T>),
    /// The sphere misses the cone.
    Empty,
}

/// **The cone × sphere section where the sphere's centre lies on the
/// cone's axis**: a coaxial sphere meets the cone's double nappe in
/// circles, closed form. On the axis at station `h` from the apex the cone
/// has radius `|h|·tan α`, and the sphere of radius `R` whose centre is at
/// station `c` holds the points with `(h − c)² + h²·tan²α = R²`, so
/// `h = c·cos²α ± cos α·√(R² − c²·sin²α)`. In order:
///
/// 1. `SectionPoseRead::ConeSphereSin` and `SectionPoseRead::ConeSphereCos`, the cone's convention
///    `0 < α < π/2`, each levered at `lever` from below;
/// 2. `SectionPoseRead::ConeSphereCoaxial`, the sphere centre's distance from the cone's axis:
///    `Zero` is the coaxial pose; definite routes to the general rung;
/// 3. `SectionPoseRead::ConeSphereReach`, `R − |c|·sin α`, the sphere centre's distance from the
///    cone less its radius, sign flipped: `Positive` crosses (each root
///    station's `SectionPoseRead::ConeSphereStation`, `|h|`, read apart from zero for a
///    circle), `Zero` touches along the tangent circle, `Negative`
///    misses.
///
/// # Errors
///
/// [`SectionError::WrongLane`] for another pair; the guards' refusals;
/// [`SectionError::RoutesToGeneralRung`] for a sphere off the axis; an
/// in-band reading escalates.
pub fn cone_sphere_section<T: Decide>(
    cone: &Surface<T>,
    sphere: &Surface<T>,
    lever: impl Into<LeverBounds<T>>,
    band: Band,
) -> Result<ConeSphereSection<T>, SectionError> {
    let (
        &Surface::Cone(cone),
        &Surface::Sphere {
            frame: sphere_frame,
            radius,
            ..
        },
    ) = (cone, sphere)
    else {
        return Err(SectionError::WrongLane {
            expected: "cone×sphere (cone first)",
        });
    };
    let center = sphere_frame.origin();
    coaxial_cone_sphere(
        (cone.apex_frame(), cone.slope()),
        (center, radius.get()),
        lever.into().below(),
        band,
    )
    .map(|(section, _)| section)
}

/// **The rows a coaxial cone pair's closed form decided `Zero` past its
/// pose that its section stands on** ([`cone_sphere_section_read`],
/// [`cone_torus_section_read`]), each with the margin it was decided on:
/// a root station at the apex (the partner through the cone's apex, a
/// point of the section the circles do not list), and each tangent
/// circle's reach, in the order the section lists its tangent circles.
/// With them, the coaxiality the whole closed form stands on.
#[derive(Clone, Debug)]
pub(crate) struct CoaxialConeRows {
    /// The partner stands on the cone's axis: its centre, and a torus's
    /// own axis with it, jointly.
    pub(crate) coaxial: MarginDiag,
    /// `SectionPoseRead::ConeSphereStation` or `ConeTorusStation` decided
    /// `Zero` on a root:
    /// the partner passes through the apex.
    pub(crate) apex: Option<MarginDiag>,
    /// `SectionPoseRead::ConeSphereReach` or `ConeTorusReach` decided
    /// `Zero`, one per tangent circle.
    pub(crate) tangent: Vec<MarginDiag>,
}

/// [`cone_sphere_section`], with the rows it decided `Zero` that its
/// section stands on ([`CoaxialConeRows`]): one reading, the same
/// decisions in the same order.
///
/// # Errors
///
/// As [`cone_sphere_section`].
pub(crate) fn cone_sphere_section_read<T: Decide>(
    cone: &Surface<T>,
    sphere: &Surface<T>,
    lever: impl Into<LeverBounds<T>>,
    band: Band,
) -> Result<(ConeSphereSection<T>, CoaxialConeRows), SectionError> {
    let (
        &Surface::Cone(cone),
        &Surface::Sphere {
            frame: sphere_frame,
            radius,
            ..
        },
    ) = (cone, sphere)
    else {
        return Err(SectionError::WrongLane {
            expected: "cone×sphere (cone first)",
        });
    };
    coaxial_cone_sphere(
        (cone.apex_frame(), cone.slope()),
        (sphere_frame.origin(), radius.get()),
        lever.into().below(),
        band,
    )
}

/// [`cone_sphere_section`]'s reading, past the kinds: the cone by its
/// apex, slope and frame (its own, which each circle is placed
/// on), the sphere by its centre and
/// radius, `below` the lever's lower bound.
fn coaxial_cone_sphere<T: Decide>(
    (frame, slope): (Frame<T>, geom::ConeSlope<T>),
    (center, radius): (Point3<T>, T),
    below: geom_core::Lever<T>,
    band: Band,
) -> Result<(ConeSphereSection<T>, CoaxialConeRows), SectionError> {
    let (apex, a) = (frame.origin(), frame.axis());
    let (sin_a, cos_a) = decided_open(
        [
            SectionPoseRead::ConeSphereSin,
            SectionPoseRead::ConeSphereCos,
        ],
        slope,
        below,
        band,
    )?;
    let axis = geom::Line {
        origin: apex,
        // The square frame's axis, `a/|a|`: a normalization, so in
        // interval arithmetic it encloses the unit axis.
        dir: UnitVec3::along(a),
    };
    let coaxial = decide_reported(
        SectionPoseRead::ConeSphereCoaxial,
        Margin::of(axis.distance(center)),
        band,
    )
    .map_err(SectionError::undecided)?;
    match coaxial.sign {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => {
            return Err(SectionError::RoutesToGeneralRung {
                pair: "cone×sphere",
                why: "a sphere whose centre is off the cone's axis cuts a QUARTIC, which \
                      the general rung marches (PairSection::carry)",
            });
        }
    }
    let c = (center - apex).dot(a);
    // The cone's own frame at each circle's centre: held. The radius is
    // the station's magnitude times the aperture rows' decided tangent.
    let circle = |h: T| {
        let radius = section_size(h.abs() * slope.get(), "circle's radius")?;
        let circle = Curve3::Circle(geom::Circle::new(frame.with_origin(apex + a * h), radius));
        Ok::<_, SectionError>(resting_on(&circle, coaxial.margin))
    };
    let (_, cos2) = slope.squares();
    let reach = radius - c.abs() * sin_a;
    let mut rows = CoaxialConeRows {
        coaxial: coaxial.margin,
        apex: None,
        tangent: Vec::new(),
    };
    let reached = decide_reported(SectionPoseRead::ConeSphereReach, Margin::of(reach), band)
        .map_err(SectionError::undecided)?;
    let section = match reached.sign {
        Sign::Positive => {
            let root = (reach * (radius + c.abs() * sin_a)).sqrt() * cos_a;
            let mut circles = Vec::with_capacity(2);
            for h in [c * cos2 + root, c * cos2 - root] {
                let station = decide_reported(
                    SectionPoseRead::ConeSphereStation,
                    Margin::of(h.abs()),
                    band,
                )
                .map_err(SectionError::undecided)?;
                match station.sign {
                    Sign::Positive => circles.push(circle(h)?),
                    Sign::Zero => rows.apex = Some(station.margin),
                    Sign::Negative => {}
                }
            }
            ConeSphereSection::CoaxialCircles(circles)
        }
        // `SectionPoseRead::ConeSphereReach` Zero puts `|c|·sin α` at the sphere's radius, a
        // size, so the station `c·cos²α` is off the apex.
        Sign::Zero => {
            rows.tangent.push(reached.margin);
            ConeSphereSection::TangentCircle(circle(c * cos2)?)
        }
        Sign::Negative => ConeSphereSection::Empty,
    };
    Ok((section, rows))
}

/// **The cone × torus section, the coaxial configuration only**
/// ([`cone_torus_section`]).
#[derive(Clone, Debug)]
pub struct ConeTorusSection<T: Real> {
    /// The circles along which the torus crosses the cone, each centred on
    /// the shared axis, normal to it, on the cone's own frame moved there.
    /// A root at the apex is a point, and lists no circle.
    pub crossing: Vec<Curve3<T>>,
    /// The circles along which the torus touches the cone: classification
    /// data.
    pub tangent: Vec<Curve3<T>>,
}

/// **The cone × torus section where the torus shares the cone's axis**:
/// a coaxial ring torus meets each nappe of the cone in circles, closed
/// form. In a meridian half-plane, a nappe's generator is the ray from the
/// apex along `g = (sin α, s·cos α)` (radius, station; `s = ±1` the
/// nappe), and the torus is its tube circle of radius `r` about `(R, c)`,
/// `c` the torus centre's station from the apex. The generator's signed
/// distance from the tube's centre is `d = R·s·cos α − c·sin α`, and its
/// foot is at `f = R·sin α + s·c·cos α` along it, so the roots are at
/// `λ = f ± √((r − |d|)(r + |d|))` from the apex, the circle at station
/// `s·λ·cos α` of radius `λ·sin α`. In order:
///
/// 1. `SectionPoseRead::ConeTorusSin` and `SectionPoseRead::ConeTorusCos`, the cone's convention
///    `0 < α < π/2`, each levered at `lever` from below;
/// 2. `SectionPoseRead::ConeTorusCoaxial`, the torus centre's distance from the cone's axis, and
///    `SectionPoseRead::ConeTorusParallel`, the two axes' cross product levered at `lever`
///    from below: `Zero` on both is the coaxial pose; definite routes to
///    the general rung;
/// 3. per nappe, `SectionPoseRead::ConeTorusReach`, `r − |d|`: `Positive` crosses (each root's
///    `SectionPoseRead::ConeTorusStation`, `λ`, read positive for a circle), `Zero` touches
///    along the circle at the foot (its `SectionPoseRead::ConeTorusStation` read positive
///    too), `Negative` misses.
///
/// # Errors
///
/// [`SectionError::WrongLane`] for another pair; the guards' refusals;
/// [`SectionError::RoutesToGeneralRung`] for a torus off the cone's axis;
/// an in-band reading escalates.
pub fn cone_torus_section<T: Decide>(
    cone: &Surface<T>,
    torus: &Surface<T>,
    lever: impl Into<LeverBounds<T>>,
    band: Band,
) -> Result<ConeTorusSection<T>, SectionError> {
    let (
        &Surface::Cone(cone),
        &Surface::Torus {
            frame: torus_frame,
            ring,
            ..
        },
    ) = (cone, torus)
    else {
        return Err(SectionError::WrongLane {
            expected: "cone×torus (cone first)",
        });
    };
    let (center, axis) = (torus_frame.origin(), torus_frame.axis());
    coaxial_cone_torus(
        (cone.apex_frame(), cone.slope()),
        (center, axis, ring),
        lever.into().below(),
        &BOTH_NAPPES,
        band,
    )
    .map(|(section, _)| section)
}

/// A cone's nappes, each by whether it opens along the cone's axis, in the
/// order a section reads them.
pub(crate) const BOTH_NAPPES: [bool; 2] = [true, false];

/// [`cone_torus_section`] on `nappes`, with the rows it decided `Zero` that
/// its section stands on ([`CoaxialConeRows`]): of [`BOTH_NAPPES`] one
/// reading, the same decisions in the same order; of one, that nappe's
/// alone.
///
/// # Errors
///
/// As [`cone_torus_section`].
pub(crate) fn cone_torus_section_read<T: Decide>(
    cone: &Surface<T>,
    torus: &Surface<T>,
    nappes: &[bool],
    lever: impl Into<LeverBounds<T>>,
    band: Band,
) -> Result<(ConeTorusSection<T>, CoaxialConeRows), SectionError> {
    let (
        &Surface::Cone(cone),
        &Surface::Torus {
            frame: torus_frame,
            ring,
            ..
        },
    ) = (cone, torus)
    else {
        return Err(SectionError::WrongLane {
            expected: "cone×torus (cone first)",
        });
    };
    coaxial_cone_torus(
        (cone.apex_frame(), cone.slope()),
        (torus_frame.origin(), torus_frame.axis(), ring),
        lever.into().below(),
        nappes,
        band,
    )
}

/// [`cone_torus_section`]'s reading, past the kinds: the cone by its apex,
/// slope and frame (its own, which each circle is placed on), the
/// torus by its centre, axis and ring,
/// `below` the lever's lower bound, on `nappes`.
fn coaxial_cone_torus<T: Decide>(
    (frame, slope): (Frame<T>, geom::ConeSlope<T>),
    (center, torus_axis, ring): (Point3<T>, Vec3<T>, geom::RingTorus<T>),
    below: geom_core::Lever<T>,
    nappes: &[bool],
    band: Band,
) -> Result<(ConeTorusSection<T>, CoaxialConeRows), SectionError> {
    let (apex, a) = (frame.origin(), frame.axis());
    let (big_r, r) = (ring.major_radius(), ring.minor_radius());
    let (sin_a, cos_a) = decided_open(
        [SectionPoseRead::ConeTorusSin, SectionPoseRead::ConeTorusCos],
        slope,
        below,
        band,
    )?;
    let cone_axis = geom::Line {
        origin: apex,
        // The square frame's axis, `a/|a|`: a normalization, so in
        // interval arithmetic it encloses the unit axis.
        dir: UnitVec3::along(a),
    };
    let off_axis = [
        decide_reported(
            SectionPoseRead::ConeTorusCoaxial,
            Margin::of(cone_axis.distance(center)),
            band,
        ),
        decide_reported(
            SectionPoseRead::ConeTorusParallel,
            Margin::levered(a.cross(torus_axis).norm(), below),
            band,
        ),
    ];
    let [on, along] = off_axis;
    let (on, along) = (
        on.map_err(SectionError::undecided)?,
        along.map_err(SectionError::undecided)?,
    );
    for reading in [on, along] {
        match reading.sign {
            Sign::Zero => {}
            Sign::Positive | Sign::Negative => {
                return Err(SectionError::RoutesToGeneralRung {
                    pair: "cone×torus",
                    why: "a torus off the cone's axis cuts a curve of degree eight, which has \
                          no closed form",
                });
            }
        }
    }
    let c = (center - apex).dot(a);
    // Each circle stands at a root `SectionPoseRead::ConeTorusStation` decided positive,
    // and the aperture rows decided `sin α`: its radius is a size
    // wherever it is bounded.
    let circle = |s: T, lambda: T| {
        let radius = section_size(lambda * sin_a, "circle's radius")?;
        let circle = Curve3::Circle(geom::Circle::new(
            frame.with_origin(apex + a * (s * lambda * cos_a)),
            radius,
        ));
        Ok::<_, SectionError>(resting_on(&circle, on.margin.jointly(along.margin)))
    };
    let mut section = ConeTorusSection {
        crossing: Vec::with_capacity(4),
        tangent: Vec::new(),
    };
    let mut rows = CoaxialConeRows {
        coaxial: on.margin.jointly(along.margin),
        apex: None,
        tangent: Vec::new(),
    };
    for &opens in nappes {
        let s = if opens { T::one() } else { -T::one() };
        let d = (big_r * s * cos_a - c * sin_a).abs();
        let foot = big_r * sin_a + s * c * cos_a;
        let reach = r - d;
        let mut on_ray = |lambda: T| -> Result<bool, SectionError> {
            // question-mark: not-a-search — the nappe of each circle; the section needs all.
            let station =
                decide_reported(SectionPoseRead::ConeTorusStation, Margin::of(lambda), band)
                    .map_err(SectionError::undecided)?;
            if station.sign == Sign::Zero {
                rows.apex = Some(station.margin);
            }
            Ok(station.sign == Sign::Positive)
        };
        // question-mark: not-a-search — the reach on each nappe; the section needs both.
        let reached = decide_reported(SectionPoseRead::ConeTorusReach, Margin::of(reach), band)
            .map_err(SectionError::undecided)?;
        match reached.sign {
            Sign::Positive => {
                let root = (reach * (r + d)).sqrt();
                for lambda in [foot + root, foot - root] {
                    if on_ray(lambda)? {
                        section.crossing.push(circle(s, lambda)?);
                    }
                }
            }
            Sign::Zero => {
                if on_ray(foot)? {
                    section.tangent.push(circle(s, foot)?);
                    rows.tangent.push(reached.margin);
                }
            }
            Sign::Negative => {}
        }
    }
    Ok((section, rows))
}

/// The classified cone×cylinder section — the one exact-degenerate
/// configuration's closed form (rung 1: the trileans run before any
/// rung, C5; **no fitted chord anywhere in this arm** — both loci are
/// exact `Circle`s). Every other pose cuts a QUARTIC and refuses typed
/// as routed to the general rung.
///
/// There is deliberately no tangency variant: a coaxial cylinder meets
/// each nappe transversally at every half-angle in the cone's own
/// convention `α ∈ (0, π/2)`, so the `TangentCircle`/`TangentPoint`
/// classification-data lineage has nothing to classify here. That is
/// what makes this arm strictly simpler than [`plane_cone_section`].
#[derive(Clone, Debug)]
pub enum ConeCylinderSection<T: Real> {
    /// Coaxial cylinder: ONE circle per nappe — both of the CYLINDER's
    /// radius `R`, both centred on the shared axis at
    /// `apex ± axis·(R·cot α)`, on the cone's own frame moved there (its
    /// axis and seam). Zero-residual-by-construction against
    /// both implicit forms in ℝ.
    ///
    /// The list holds each circle the region is not decided clear of, the
    /// `v > 0` nappe's (the one opening along `axis`) before its
    /// mirror's: none says the region holds no point of the section.
    CoaxialCircles(Vec<Curve3<T>>),
}

/// Classifies and constructs the cone×cylinder coaxial section.
///
/// Trileans, in order (named lever arms per D4 ¶1):
///
/// **`region` is read from the apex, two ways.** An angle is levered at
/// `extent`, the farthest the region stands from the apex
/// ([`ExtentBall::lever_from`]). A station along the cone's axis is held
/// to the region's window `[lo, hi]` along it
/// ([`ExtentBall::range_along`]), which may be far shorter than `extent`
/// (a region off the axis) and may lie on one side of the apex, so the
/// nappes are read apart.
///
/// 1. `SectionPoseRead::ConeCylinderSin` and `SectionPoseRead::ConeCylinderCos`, each metered at
///    `extent` — the two clauses of the cone's own convention
///    `α ∈ (0, π/2)`, asked as separate questions. **Neither is the admission
///    criterion**: `sin α` is decided because the station DIVIDES by
///    it, and `cos α` because `cot α`'s sign is what puts each circle on
///    the nappe its place in the list says. Either decided zero refuses
///    [`SectionError::ConeAtTheBand`].
/// 2. `SectionPoseRead::ConeCylinderParallel` — margin `‖a×b‖·extent` (the axes' angle
///    off parallel, metered at the operand extent): definite ⇒ the
///    general-rung refusal, a tilted cylinder cutting a quartic. Zero
///    covers the antiparallel pose too, which is the same
///    configuration read through the cylinder's opposite orientation.
/// 3. `SectionPoseRead::ConeCylinderCoaxial` — margin the apex's distance from the cylinder's
///    axis, `‖(apex − o) − b·((apex − o)·b)‖` (meters), read across the
///    window, run out to the station of each circle listed, with the
///    axes' distance's range over it and the circles' turn beside it
///    ([`decide_across_reported`]): Zero ⇒ coaxial, the listed circles
///    standing at most that sum off the cylinder; `SectionPoseRead::ConeCylinderCoaxialFloor` definite ⇒ the
///    general-rung refusal, a parallel-but-OFFSET cylinder cutting a
///    quartic. A norm is never negative, so the floor has one live
///    definite verdict by construction.
///
/// **Which circles are listed is no decision about the pair.** The circle
/// at the station `s = ±R·cot α` is left out only where the window is
/// decided farther than `ε·cot α` from `s`, `ε` the band's zero, and in
/// band it is listed. The two surfaces' own section stands within that
/// distance of it along the axis: a point of both stands `R` from the
/// cylinder's axis and `|s|·tan α` from the cone's, and coaxial axes
/// stand within `ε` of each other. The station is read, and not the
/// aperture alone, because each centre carries the absolute error of
/// `R·cot α`, which grows as the half-angle closes.
///
/// The axis distance is decided here by its margin, as every pose
/// question of an exact-degenerate arm is (`SectionPoseRead::PlaneTorusAxisGap`,
/// `SectionPoseRead::PlaneConeApex`, `CsDecision::Coaxial`): where a surface stands relative
/// to another's frame, at the committed tolerance, with the in-band
/// case escalating rather than being guessed.
///
/// The form is `atan2`-free and branch-cut-free by construction, so the
/// `Interval` lane takes it unchanged: there is no lane fork here.
///
/// # Errors
///
/// [`SectionError`] — wrong-lane kinds, the convention guards, in-band
/// escalations (F6), or the general-rung routing refusal.
pub fn cone_cylinder_section<T: Decide>(
    cone: &Surface<T>,
    cyl: &Surface<T>,
    region: ExtentBall<T>,
    band: Band,
) -> Result<ConeCylinderSection<T>, SectionError> {
    let wrong = || SectionError::WrongLane {
        expected: "cone×cylinder (cone first)",
    };
    let &Surface::Cone(cone) = cone else {
        return Err(wrong());
    };
    let (slope, apex) = (cone.slope(), cone.apex());
    let a = cone.axis();
    let &Surface::Cylinder {
        frame,
        radius: big_r,
        ..
    } = cyl
    else {
        return Err(SectionError::WrongLane {
            expected: "cone×cylinder (cylinder second)",
        });
    };
    let (o, b) = (frame.origin(), frame.axis_unit());
    let extent = region.lever_from(apex);

    // The station divides by the sine, and the cosine's sign is which
    // nappe each circle is on. Neither admits a circle; its station does,
    // below.
    decided_open(
        [
            SectionPoseRead::ConeCylinderSin,
            SectionPoseRead::ConeCylinderCos,
        ],
        slope,
        extent,
        band,
    )?;

    let parallel = decide_reported(
        SectionPoseRead::ConeCylinderParallel,
        Margin::levered(a.cross(b.get()).norm(), extent),
        band,
    )
    .map_err(SectionError::undecided)?;
    match parallel.sign {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => {
            return Err(SectionError::RoutesToGeneralRung {
                pair: "cone×cylinder",
                why: "a cylinder tilted off the cone's axis cuts a QUARTIC, not a \
                      circle: no closed form serves it, and the general rung marches it \
                      on the section value (geom_brep::pair_section)",
            });
        }
    }

    // The axes are parallel: coaxial or merely parallel, by the apex's
    // distance from the CYLINDER's axis, read at the pivot every row
    // here is levered from. Against its own axis the cylinder's origin
    // may stand anywhere on it. A point of a circle minted at `R` about
    // the cone's axis, at station `s` from the apex, stands off the
    // cylinder by at most the cone's axis point's distance from the
    // cylinder's (`separation_swing`), plus the circle's own turn off the
    // cylinder's cross-section, `R·(1 − cos θ) ≤ R·sin²θ`.
    let (cone_axis, cylinder_axis) = (
        geom::Line {
            origin: apex,
            // The square frame's axis, `a/|a|`: a normalization, so in
            // interval arithmetic it encloses the unit axis.
            dir: UnitVec3::along(a),
        },
        geom::Line { origin: o, dir: b },
    );
    let d = cylinder_axis.distance(apex);
    // On the cone `S(u, v) = apex + a·(v·cos α) + radial(u)·(v·sin α)`, so
    // the circle of radius `R` sits at `v = ±R/sin α`, i.e. at station
    // `±R·cot α` along the axis. `sin α` is definitely positive by the
    // guard above, so the division is decided.
    let cot = T::one() / slope.get();
    let station = big_r.get() * cot;
    let (lo, hi) = region.range_along(apex, a);
    let spans = cot * band.zero_width().at::<T>();
    let listed: Vec<T> = [station, T::zero() - station]
        .into_iter()
        .filter(|&s| !SectionChoice::station_clear((lo, hi), s, spans, band))
        .collect();
    // Out to each listed station, so that no circle stands off the wall by
    // more than the sum decided; a poisoned one poisons it.
    let window = listed
        .iter()
        .fold((lo, hi), |(lo, hi), &s| (lo.min(s), hi.max(s)));
    let swing = separation_swing(cone_axis, cylinder_axis, window, d)
        + big_r.get() * a.cross(b.get()).norm().powi(2);
    let (sign, coaxial) = decide_across_reported(
        [
            SectionPoseRead::ConeCylinderCoaxial,
            SectionPoseRead::ConeCylinderCoaxialFloor,
        ],
        d,
        swing,
        band,
    )
    .map_err(SectionError::undecided)?;
    match sign {
        // Coaxial: each circle on the cone's own frame at its station.
        Sign::Zero => Ok(ConeCylinderSection::CoaxialCircles(
            listed
                .into_iter()
                .map(|s| {
                    let circle = Curve3::Circle(geom::Circle::new(
                        cone.held_frame().with_origin(apex + a * s),
                        big_r.size(),
                    ));
                    resting_on(&circle, parallel.margin.jointly(coaxial))
                })
                .collect(),
        )),
        Sign::Positive | Sign::Negative => Err(SectionError::RoutesToGeneralRung {
            pair: "cone×cylinder",
            why: "a cylinder parallel to the cone's axis but OFF it cuts a QUARTIC, \
                  not a circle: no closed form serves it, and the general rung marches it \
                  on the section value (geom_brep::pair_section)",
        }),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod apex_fan_rows {
    use super::*;
    use geom_core::Point3;

    fn cone(axis: Vec3<f64>, half: f64) -> Surface<f64> {
        let u = if axis.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                axis,
                (u - axis * u.dot(axis)).normalize(),
            ),
            geom::ConeSlope::fixture_half_angle(half),
        ))
    }

    /// **A plane's directions read the cone's axis greatest along its part
    /// in the plane**: sampled round the plane's circle, no direction
    /// reads `d·axis` beyond the two extremes, which lie in the plane.
    #[test]
    fn a_planes_extremes_against_a_cone_bound_every_direction_of_it() {
        let axis = Vec3::new(0.3, -1.0, 0.2).normalize();
        let n = Vec3::new(1.0, 0.4, -0.5).normalize();
        let [hi, lo] = cone_plane_apex_extrema(&cone(axis, 0.5), n).unwrap();
        assert!(hi.dot(n).abs() < 1e-15 && lo.dot(n).abs() < 1e-15);
        let e1 = hi;
        let e2 = n.cross(e1);
        for k in 0..360 {
            let t = f64::from(k).to_radians();
            let d = e1 * t.cos() + e2 * t.sin();
            assert!(d.dot(axis) <= hi.dot(axis) + 1e-15, "{k}°");
            assert!(d.dot(axis) >= lo.dot(axis) - 1e-15, "{k}°");
        }
    }

    /// The slope of the half-angle `alpha`.
    fn slope(alpha: f64) -> geom::ConeSlope<f64> {
        geom::ConeSlope::fixture_half_angle(alpha)
    }

    /// **Near-coaxial fans place their rulings to their own rounding, in
    /// azimuth too**: axes `δ` apart, `δ` from `1e-3` down to `1e-12`, one
    /// axis a rounding off unit. Fans of one aperture cross along two
    /// rulings square to the tilt plane, and fans whose apertures differ
    /// by half the tilt cross too. Each ruling is read against both cones
    /// with error-free arithmetic ([`apex_ruling_miss`]): unit, on the
    /// axes' sum to `8u`, and on their difference to `8u` of its length,
    /// which fixes the ruling's azimuth about the axes at every tilt.
    /// Formed from rounded cosines, `cos α₁ − cos α₂` misses that by
    /// `~u/δ`; formed as written, `a₁ × a₂` does. Fans of apertures
    /// `0.01` rad apart meet only at the apex, `disc` negative well past
    /// the tilt.
    #[test]
    fn near_coaxial_fans_stay_on_both_cones() {
        let a1 = Vec3::new(0.2, 1.0, -0.4).normalize();
        let off = Vec3::new(1.0, 0.0, 0.0);
        let off = (off - a1 * off.dot(a1)).normalize();
        let floor = 4.0 * f64::EPSILON;
        for k in 3..=12 {
            let tilt = 10f64.powi(-k);
            let a2 = (a1 * tilt.cos() + off * tilt.sin()).normalize();
            let delta = a1.cross(a2).norm();
            let axes = ApartAxes::fixture(a1, a2);
            for (h1, h2) in [(0.6, 0.6), (0.6, 0.6 + 0.5 * delta)] {
                let slopes = (slope(h1), slope(h2));
                let m = cone_cone_apex_meeting(axes, slopes);
                assert!(m.disc > 0.0, "tilt {tilt}, {h2}: {m:?}");
                for d in m.rulings() {
                    let what = format!("tilt {tilt:e}, apertures {h1} and {h2}: {d:?}");
                    let [unit, on_sum, on_diff] =
                        apex_ruling_miss(d, (a1, slopes.0), (a2, slopes.1));
                    assert!(unit.abs() <= floor, "{what}: off unit by {unit:e}");
                    assert!(
                        on_sum.abs() <= floor,
                        "{what}: off the axes' sum by {on_sum:e}"
                    );
                    assert!(
                        on_diff.abs() <= floor,
                        "{what}: off in azimuth by {on_diff:e}"
                    );
                }
            }
            let wider = cone_cone_apex_meeting(axes, (slope(0.6), slope(0.61)));
            assert!(wider.disc < -1.0, "tilt {tilt}: {wider:?}");
        }
    }

    /// **The meeting encloses its own rulings at the `Interval` lane**:
    /// the near-coaxial poses of [`near_coaxial_fans_stay_on_both_cones`],
    /// apertures equal and half the tilt apart, read at `Interval` from
    /// point inputs, hold each `f64` ruling in their enclosures, and are
    /// certified, at every tilt from `1e-3` to `1e-12`.
    #[test]
    fn the_meeting_at_interval_encloses_its_rulings() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let lift = |v: Vec3<f64>| {
            Vec3::new(
                Interval::from_f64(v.x),
                Interval::from_f64(v.y),
                Interval::from_f64(v.z),
            )
        };
        let a1 = Vec3::new(0.2, 1.0, -0.4).normalize();
        let off = Vec3::new(1.0, 0.0, 0.0);
        let off = (off - a1 * off.dot(a1)).normalize();
        for k in 3..=12 {
            let tilt = 10f64.powi(-k);
            let a2 = (a1 * tilt.cos() + off * tilt.sin()).normalize();
            let delta = a1.cross(a2).norm();
            for (h1, h2) in [(0.6, 0.6), (0.6, 0.6 + 0.5 * delta)] {
                let point =
                    cone_cone_apex_meeting(ApartAxes::fixture(a1, a2), (slope(h1), slope(h2)));
                let lane = cone_cone_apex_meeting(
                    ApartAxes::fixture(lift(a1), lift(a2)),
                    (
                        geom::ConeSlope::fixture_half_angle_at(h1),
                        geom::ConeSlope::fixture_half_angle_at(h2),
                    ),
                );
                for (d, e) in point.rulings().into_iter().zip(lane.rulings()) {
                    for (x, y) in [(d.x, e.x), (d.y, e.y), (d.z, e.z)] {
                        assert!(
                            y.is_certified() && y.lo() <= x && x <= y.hi(),
                            "tilt {tilt:e}, {h2}: {x} outside [{}, {}]",
                            y.lo(),
                            y.hi()
                        );
                    }
                }
            }
        }
    }

    /// **Two fans at one apex share the rulings the closed form names**:
    /// each lies on both cones; fans tilted apart past their half-angles'
    /// sum read a negative `disc`, and fans touching read it zero.
    #[test]
    fn two_fans_at_one_apex_meet_where_the_closed_form_says() {
        let a1 = Vec3::new(0.0, -1.0, 0.0);
        let tilt = |t: f64| Vec3::new(t.sin(), -t.cos(), 0.0);
        let (h1, h2) = (0.5f64, 0.3f64);
        // Crossing: axes 0.6 apart, under h1 + h2 = 0.8.
        let m = cone_cone_apex_meeting(ApartAxes::fixture(a1, tilt(0.6)), (slope(h1), slope(h2)));
        assert!(m.disc > 0.0, "{m:?}");
        for d in m.rulings() {
            assert!((d.norm() - 1.0).abs() < 1e-14, "{d:?}");
            assert!((d.dot(a1) - h1.cos()).abs() < 1e-14, "{d:?} off the first");
            assert!(
                (d.dot(tilt(0.6)) - h2.cos()).abs() < 1e-14,
                "{d:?} off the second"
            );
        }
        // Apart: axes 1.0 apart, past 0.8.
        assert!(
            cone_cone_apex_meeting(ApartAxes::fixture(a1, tilt(1.0)), (slope(h1), slope(h2))).disc
                < 0.0
        );
        // Touching: axes exactly 0.8 apart.
        let touch =
            cone_cone_apex_meeting(ApartAxes::fixture(a1, tilt(0.8)), (slope(h1), slope(h2)));
        assert!(touch.disc.abs() < 1e-14, "{touch:?}");
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod section_error_standing_rows {
    use super::*;
    use geom_core::ladder::{Aborts, Refusal};

    /// **Each section refusal stands by its cause**
    /// ([`SectionError::refusal`]): an escalation by its margin, a
    /// reading the band may part in band, an arm not built a limit, and a
    /// caller's defect, an invalid operand, a constructor's disagreement
    /// or a mixed cause an abort.
    #[test]
    fn each_section_refusal_stands_by_its_cause() {
        let frame_error = |error| geom_core::OrthonormalizeError {
            axis: geom_core::OrthoAxis::V,
            error,
        };
        let band = Band::new(1e-9, 1e-8).expect("a valid band");
        let diag = crate::dihedral::decide(
            geom_core::test_support::StandIn::Reading,
            Margin::of(5e-9_f64),
            band,
        )
        .map_err(geom_core::Escalation::erased)
        .expect_err("a margin between the band's edges is undecided");
        let at = crate::recourse::Classified {
            margin: geom_core::MarginDiag::value(5e-10),
            band: Band::new(1e-9, 1e-8).expect("a band"),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
        };
        let edge = geom_core::Indeterminate {
            margin: at.margin,
            band: at.band,
            predicate: at.predicate,
            terminal_sliver: false,
        };
        let rows: [(&str, SectionError, Result<Refusal, Aborts>); 22] = [
            (
                "wrong lane",
                SectionError::WrongLane { expected: "a pair" },
                Err(Aborts),
            ),
            (
                "escalated",
                SectionError::undecided_on(diag),
                Ok(Refusal::Margin(diag)),
            ),
            (
                "general rung",
                SectionError::RoutesToGeneralRung {
                    pair: "p",
                    why: "w",
                },
                Ok(Refusal::Limit),
            ),
            (
                "no region",
                SectionError::NoRegion { pair: "p" },
                Err(Aborts),
            ),
            (
                "degenerate operand, mixed",
                SectionError::DegenerateOperand { what: "w" },
                Err(Aborts),
            ),
            (
                "a cone at its convention's edge",
                SectionError::ConeAtTheBand { what: "w", at },
                Ok(Refusal::Margin(edge)),
            ),
            (
                "coincident",
                SectionError::CoincidentSurfaces,
                Ok(Refusal::InBand),
            ),
            (
                "size past the range",
                SectionError::Size {
                    what: "circle's radius",
                    refusal: geom_core::Size::new(f64::INFINITY).expect_err("no size"),
                },
                Ok(Refusal::Limit),
            ),
            (
                "size zero",
                SectionError::Size {
                    what: "circle's radius",
                    refusal: geom_core::Size::new(0.0).expect_err("no size"),
                },
                Err(Aborts),
            ),
            (
                "spiric escalated",
                SectionError::Spiric(SpiricInvalid::Escalated(diag)),
                Ok(Refusal::Margin(diag)),
            ),
            (
                "spiric axis",
                SectionError::Spiric(SpiricInvalid::ThroughAxis),
                Err(Aborts),
            ),
            (
                "spiric ovals",
                SectionError::Spiric(SpiricInvalid::NotTwoOvals),
                Err(Aborts),
            ),
            (
                "spiric frame",
                SectionError::Spiric(SpiricInvalid::FrameNotOrthogonal),
                Err(Aborts),
            ),
            (
                "pinched, mixed",
                SectionError::Pinched {
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                },
                Err(Aborts),
            ),
            (
                "unordered, decided zero",
                SectionError::Unordered {
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                },
                Ok(Refusal::InBand),
            ),
            (
                "no march",
                SectionError::NoMarch { scalar: "s" },
                Ok(Refusal::Limit),
            ),
            (
                "sweep out of cells",
                SectionError::Spent(
                    geom_core::work::Allowed::fixed(geom_core::work::Cap::new(
                        &geom_core::work::Counted {
                            name: "a_rows_cells",
                            unit: "cells",
                        },
                        8,
                    ))
                    .ran_out(8),
                ),
                Ok(Refusal::Unsettled),
            ),
            (
                "unaccounted, mixed",
                SectionError::Unaccounted {
                    cause: String::new(),
                },
                Err(Aborts),
            ),
            (
                "carrier frame escalated",
                SectionError::Carrier(EllipseInvalid::Frame(frame_error(
                    geom_core::UnitVec3Error::Escalated(diag),
                ))),
                Ok(Refusal::Margin(diag)),
            ),
            (
                "carrier frame degenerate",
                SectionError::Carrier(EllipseInvalid::Frame(frame_error(
                    geom_core::UnitVec3Error::Degenerate,
                ))),
                Err(Aborts),
            ),
            (
                "spiric frame escalated",
                SectionError::Spiric(SpiricInvalid::Frame(frame_error(
                    geom_core::UnitVec3Error::Escalated(diag),
                ))),
                Ok(Refusal::Margin(diag)),
            ),
            (
                "spiric frame degenerate",
                SectionError::Spiric(SpiricInvalid::Frame(frame_error(
                    geom_core::UnitVec3Error::Degenerate,
                ))),
                Err(Aborts),
            ),
        ];
        for (label, error, want) in rows {
            assert_eq!(error.refusal(), want, "{label}");
            // The one escalation read a caller routes by agrees with the
            // ladder: a margin exactly where the refusal is one.
            assert_eq!(
                error.escalation(),
                match want {
                    Ok(Refusal::Margin(d)) => Some(d),
                    _ => None,
                },
                "{label}: escalation"
            );
        }
    }
}

/// **A sphere section's seam selection** ([`frame_seam`]): the chart's
/// seam crossed with the section axis where that sine is past one half,
/// the chart's axis crossed with it where it is not (a tie-break both
/// arms of which are placements), and an escalation where the band
/// cannot read the sine at all. Mutants: an escalation folded into the
/// tie-break (the fallback this replaced) reds the poisoned row with a
/// non-finite seam; the selection dropped (always `n × û`) reds the
/// tie-break row, whose `n × û` has no direction.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod frame_seam_rows {
    use super::{PlaneSphereSection, Surface, frame_seam, plane_sphere_section};
    use geom_core::{Band, Lever, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn read_at(n: Vec3<f64>, lever: f64) -> Result<[f64; 3], geom_core::Indeterminate> {
        let (axis, seam) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        frame_seam(
            crate::intersect::SectionPoseRead::SpheresSeam,
            (n, axis, seam),
            Lever::curvature_radius(lever),
            band(),
        )
        .map(|v| [v.x, v.y, v.z])
        .map_err(geom_core::decision::Escalation::erased)
    }

    /// A unit section axis in the chart's `xy` plane whose `|n̂ × û|` is
    /// `s`: `n̂ × â` is then unit, the longer.
    fn at_sine(s: f64) -> Vec3<f64> {
        Vec3::new((1.0 - s * s).sqrt(), s, 0.0)
    }

    /// A sine past one half by the geometric mean of the band's edges, so
    /// in band at every ε the run is read at (the lever is 1).
    fn in_band_sine() -> f64 {
        0.5 + (band().zero() * band().escalate()).sqrt()
    }

    /// **A sphere section's seam is selected, tied, or escalates**, on a
    /// chart with axis `z` and seam `x`:
    ///
    /// - decided past one half, `n̂ × û`, even where `n̂ × â` is longer
    ///   (`|n̂ × û| = 0.6`, `|n̂ × â| = 1`);
    /// - decided short of it, `n̂ × â`;
    /// - in band (`|n̂ × û| − ½` the band's geometric mean), the tie:
    ///   the longer, `n̂ × â`;
    /// - Zero on a lever under the band at `n̂ = â`, the tie: the longer,
    ///   `n̂ × û`, never the zero `n̂ × â`;
    /// - a poisoned sine escalates.
    #[test]
    fn a_sphere_sections_seam_is_selected_tied_or_escalates() {
        let n = at_sine(0.6);
        let expect = [0.0, 0.0, -1.0];
        assert_eq!(read_at(n, 1.0), Ok(expect), "past one half: n × û");
        let n = Vec3::new(1.0, 0.0, 0.0);
        assert_eq!(read_at(n, 1.0), Ok([0.0, -1.0, 0.0]), "short of it: n × â");
        let n = at_sine(in_band_sine());
        let tie = n.cross(Vec3::new(0.0, 0.0, 1.0)).normalize();
        assert_eq!(
            read_at(n, 1.0),
            Ok([tie.x, tie.y, tie.z]),
            "in band: the longer"
        );
        let n = Vec3::new(0.0, 0.0, 1.0);
        assert_eq!(
            read_at(n, 1e-12),
            Ok([0.0, 1.0, 0.0]),
            "Zero on a tiny lever: the longer"
        );
        assert!(
            read_at(Vec3::new(f64::NAN, 0.0, 1.0), 1.0).is_err(),
            "a poisoned sine is no tie: it escalates"
        );
    }

    /// **A seam in band refuses no plane × sphere section**: the plane
    /// whose `|n̂ × û| − ½` is in band against the unit sphere (axis `z`,
    /// seam `x`) cuts a circle through the centre, and misses it two
    /// radii off.
    #[test]
    fn a_seam_in_band_refuses_no_plane_sphere_section() {
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let n = at_sine(in_band_sine());
        let u = n.cross(Vec3::unit_z()).normalize();
        let plane = |at: f64| Surface::Plane {
            frame: geom::Frame::new(Point3::origin() + n * at, n, u),
        };
        let through = plane_sphere_section(&plane(0.0), &sphere, band());
        assert!(
            matches!(through, Ok(PlaneSphereSection::Circle(_))),
            "through the centre: {through:?}"
        );
        let off = plane_sphere_section(&plane(2.0), &sphere, band());
        assert!(
            matches!(off, Ok(PlaneSphereSection::Empty)),
            "two radii off: {off:?}"
        );
    }
}

/// **The plane × plane door and the gate's sphere and plane arms read
/// the pose**: the line two planes hold, placed at a given point's foot, two parallel planes holding none, a tilt in band
/// escalating; and `route_pose` asking the closed forms rather than
/// answering every pose served.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod plane_pair_rows {
    use super::{
        PlanePlaneSection, SectionError, Surface, plane_plane_section, route_pose,
        sphere_sphere_section,
    };
    use crate::extent::Reach;
    use geom::Curve3;
    use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn plane(at: Point3<f64>, n: Vec3<f64>) -> Surface<f64> {
        let u = n.cross(Vec3::new(0.3, 0.5, 0.7)).normalize();
        Surface::Plane {
            frame: geom::Frame::new(at, n, u),
        }
    }

    fn sphere(at: Point3<f64>, r: f64) -> Surface<f64> {
        Surface::Sphere {
            frame: geom::Frame::new(at, Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, Tol::witness()),
        }
    }

    /// A unit segment along `z` from the origin: its extent and its
    /// region, the lever and reach the rows read at.
    fn segment() -> Curve3<f64> {
        Curve3::line(Point3::origin(), UnitVec3::exact_z())
    }

    /// A tilt read in band at the unit segment's extent: the geometric
    /// mean of the band's edges.
    fn in_band_tilt() -> f64 {
        (band().zero() * band().escalate()).sqrt()
    }

    /// **Two planes cut in their line, placed at a given point's foot;
    /// parallel planes hold none; a tilt in band escalates.** The floor
    /// `z = 0` against the wall `x = 1`, placed at `(2, 3, 7)`: the line
    /// along `y` through `(1, 3, 0)`. Red where the line leaves either
    /// plane, is placed elsewhere, or a parallel or in-band pair mints
    /// one.
    #[test]
    fn two_planes_cut_in_their_line_or_hold_none() {
        let arm = crate::edge_extent_inf(&segment(), 0.0, 1.0);
        let floor = plane(Point3::new(2.0, 3.0, 0.0), Vec3::unit_z());
        let wall = plane(Point3::new(1.0, -4.0, 5.0), Vec3::unit_x());
        let Ok(PlanePlaneSection::Line(Curve3::Line(line))) =
            plane_plane_section(&floor, &wall, arm, Point3::new(2.0, 3.0, 7.0), band())
        else {
            panic!("two crossing planes hold a line")
        };
        let at = line.origin;
        assert!(
            (at - Point3::new(1.0, 3.0, 0.0)).norm() < 1e-15,
            "the line stands at the floor's origin's foot, got {at:?}"
        );
        assert!(
            line.dir.get().cross(Vec3::unit_y()).norm() < 1e-15,
            "the line runs along y, got {:?}",
            line.dir
        );
        let lifted = plane(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z());
        assert!(
            matches!(
                plane_plane_section(&floor, &lifted, arm, Point3::origin(), band()),
                Ok(PlanePlaneSection::Parallel)
            ),
            "parallel planes hold no line"
        );
        let t = in_band_tilt();
        let tilted = plane(Point3::origin(), Vec3::new(t, 0.0, 1.0).normalize());
        let got = plane_plane_section(&floor, &tilted, arm, Point3::origin(), band());
        assert!(
            matches!(&got, Err(SectionError::Escalated(d)) if d.predicate
                == crate::carrier_pose::PoseRead::PlanesParallel.erased()),
            "a tilt in band escalates on the pose's parallelism, got {got:?}"
        );
    }

    /// **Two planes' line stays on both, however near parallel they are**: past
    /// the parallel band by a little and by a lot, in turned poses, 2 m either
    /// way along it. Red where its direction, or its point, is a quotient by the
    /// planes' sine of what cancels there: off a plane by 1e-10 or more at the
    /// default ε.
    #[test]
    fn two_planes_line_stays_on_both_however_near_parallel() {
        let arm = crate::edge_extent_inf(&segment(), 0.0, 1.0);
        for (aim, about) in [
            (Vec3::new(0.3, -0.5, 0.7), Vec3::new(0.8, 0.31, 0.1)),
            (Vec3::new(-0.6, 0.2, 0.9), Vec3::new(0.1, 0.7, -0.4)),
            (Vec3::new(0.9, 0.8, -0.1), Vec3::new(-0.2, 0.5, 0.6)),
        ] {
            let normal = UnitVec3::along(aim).get();
            let toward = UnitVec3::along(normal.cross(about)).get();
            for tilt in [40.0 * band().zero(), 1e4 * band().zero(), 0.1] {
                let a = plane(Point3::new(0.1, 0.2, -0.3), normal);
                let b = plane(
                    Point3::new(0.1, 0.2, -0.3) + toward * 0.4,
                    UnitVec3::along(normal + toward * tilt).get(),
                );
                let at = Point3::new(0.4, -0.1, 0.2);
                let Ok(PlanePlaneSection::Line(Curve3::Line(line))) =
                    plane_plane_section(&a, &b, arm, at, band())
                else {
                    panic!("{tilt:e}: planes apart past the band hold a line")
                };
                for along in [-2.0, 0.0, 2.0] {
                    let p = line.origin + line.dir.get() * along;
                    for surface in [&a, &b] {
                        let off = surface.frame().unwrap().height(p);
                        assert!(off.abs() < 1e-14, "{tilt:e}, {along}: {off:e} off a plane");
                    }
                }
            }
        }
    }

    /// **The gate reads the sphere pair's and the plane pair's poses**: a
    /// sphere pair whose external touch is in band, and a plane pair whose
    /// tilt is, escalate at `route_pose` as the closed form does, and their
    /// decided neighbours are served. Red against an arm that answers
    /// every pose served.
    #[test]
    fn the_gate_reads_sphere_pair_and_plane_pair_poses() {
        let reach = Reach::of_span(&segment(), (0.0, 1.0)).unwrap();
        let unit = sphere(Point3::origin(), 1.0);
        let touching = sphere(Point3::new(2.0 + in_band_tilt(), 0.0, 0.0), 1.0);
        assert!(
            matches!(
                sphere_sphere_section(&unit, &touching, band()),
                Err(SectionError::Escalated(_))
            ),
            "the touch is in band at the door"
        );
        for (what, a, b) in [
            ("sphere, sphere", &unit, &touching),
            ("sphere, sphere reversed", &touching, &unit),
        ] {
            let got = route_pose(a, b, &reach, band());
            assert!(
                matches!(got, Err(SectionError::Escalated(_))),
                "{what}: in band at the gate, got {got:?}"
            );
        }
        let crossing = sphere(Point3::new(1.0, 0.0, 0.0), 1.0);
        assert!(
            route_pose(&unit, &crossing, &reach, band()).is_ok_and(|r| r.implemented),
            "a crossing sphere pair is served"
        );
        let floor = plane(Point3::origin(), Vec3::unit_z());
        let lever = reach.ball().lever().length();
        let t = in_band_tilt() / lever;
        let tilted = plane(Point3::origin(), Vec3::new(t, 0.0, 1.0).normalize());
        let got = route_pose(&floor, &tilted, &reach, band());
        assert!(
            matches!(got, Err(SectionError::Escalated(_))),
            "a plane pair tilted in band escalates at the gate, got {got:?}"
        );
        let wall = plane(Point3::origin(), Vec3::unit_x());
        assert!(
            route_pose(&floor, &wall, &reach, band()).is_ok_and(|r| r.implemented),
            "a crossing plane pair is served"
        );
    }

    /// **The plane pair's line stands at `at`'s foot, not at an origin's**:
    /// the floor `z = 0` (origin `(2, 3, 0)`) and the wall `x = 1` (origin
    /// `(1, −4, 5)`), placed at `(7, −1, 2)`, in both orders: the line
    /// through `(1, −1, 0)`. Red where the line is placed at either
    /// plane's origin's foot.
    #[test]
    fn the_plane_line_stands_at_ats_foot_not_an_origins() {
        let arm = crate::edge_extent_inf(&segment(), 0.0, 1.0);
        let floor = plane(Point3::new(2.0, 3.0, 0.0), Vec3::unit_z());
        let wall = plane(Point3::new(1.0, -4.0, 5.0), Vec3::unit_x());
        let at = Point3::new(7.0, -1.0, 2.0);
        for (label, a, b) in [
            ("floor, wall", &floor, &wall),
            ("wall, floor", &wall, &floor),
        ] {
            let Ok(PlanePlaneSection::Line(Curve3::Line(line))) =
                plane_plane_section(a, b, arm, at, band())
            else {
                panic!("({label}): two crossing planes hold a line")
            };
            assert!(
                (line.origin - Point3::new(1.0, -1.0, 0.0)).norm() < 1e-15,
                "({label}): the line stands at at's foot, got {:?}",
                line.origin
            );
        }
    }

    /// **The gate escalates a plane × sphere and a plane × cylinder pose in
    /// band**, in both orders: a unit sphere whose centre stands its radius
    /// plus an in-band gap off the floor, and a unit cylinder whose axis
    /// lies parallel to the floor as far off. Red against either blanket
    /// "every pose served" arm.
    #[test]
    fn the_gate_escalates_plane_sphere_and_plane_cylinder_in_band() {
        let reach = Reach::of_span(&segment(), (0.0, 1.0)).unwrap();
        let floor = plane(Point3::origin(), Vec3::unit_z());
        let off = 1.0 + in_band_tilt();
        let ball = sphere(Point3::new(0.0, 0.0, off), 1.0);
        let rod = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, off), Vec3::unit_x(), Vec3::unit_y()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        for (label, a, b) in [
            ("plane, sphere", &floor, &ball),
            ("sphere, plane", &ball, &floor),
            ("plane, cylinder", &floor, &rod),
            ("cylinder, plane", &rod, &floor),
        ] {
            let got = route_pose(a, b, &reach, band());
            assert!(
                matches!(got, Err(SectionError::Escalated(_))),
                "({label}): in band at the gate, got {got:?}"
            );
        }
    }
}
