//! Analytic surfaces close under offset: the mint table and its
//! door-owned refusals.
//!
//! The **offset** of a surface S at signed distance `d` is the normal
//! pushforward `S_d(u, v) = S(u, v) + d·n(u, v)` — every point moved
//! `d` along the unit **chart normal** (`geom`'s derived normal,
//! `∂u × ∂v` normalized). Positive `d` is along that stored normal;
//! the sign conventions per kind follow from each variant's documented
//! chart normal, never from a sampled vector:
//!
//! | kind | chart normal | mint |
//! |---|---|---|
//! | plane | the stored `normal` | `origin + d·normal` |
//! | cylinder | `radial(u)` — radially outward | `radius + d` |
//! | sphere | outward radial | `radius + d` |
//! | torus | out of the tube | `minor_radius + d` |
//! | cone | `radial·cos α − axis·sin α` on the `v > 0` nappe | apex slides `−axis·(d/sin α)` |
//! | nurbs | — | typed refusal ([`OffsetError::NotClosedUnderOffset`]) |
//!
//! Every carried field (frames, axes, `u_ref`, `slope`) is copied
//! verbatim — the mint is a struct-update on public fields (D2), a
//! sibling of `sweep`'s `wall_surface` mint switch.
//!
//! # The cylinder sign, pinned
//!
//! `d` is along the NORMAL, and the cylinder's chart normal is
//! `radial(u)` — radially **outward** for the stored `radius > 0`
//! convention — so the radial change is `+d` by the chart convention:
//! `radius + d`, outward positive. The same one-liner pins the sphere
//! (outward radial) and the torus (out of the tube ⇒ `minor + d`).
//!
//! # The cone slide, derived from stored structure
//!
//! On the opening nappe (`v > 0`) the chart normal is
//! `n(u) = radial(u)·cos α − axis·sin α` (the variant's own doc).
//! Pushing `S(u, v) = apex + axis·(v·cos α) + radial(u)·(v·sin α)`
//! by `d·n` and regrouping against the cone form with
//! `v′ = v + d·cos α/sin α`:
//!
//! - radial: `v′·sin α = v·sin α + d·cos α` ✓
//! - axial: `v′·cos α − d/sin α = v·cos α − d·(1 − cos²α)/sin α
//!   = v·cos α − d·sin α` ✓
//!
//! so the offset locus is the cone `{apex − axis·(d/sin α), axis, α,
//! u_ref}`. The slide's minus sign IS the chart normal's axial
//! coefficient `−sin α`, negative for every stored `α ∈ (0, π/2)` —
//! structural, not sampled, and not a numeric branch.
//!
//! **The complete-locus fine print**: the chart normal negates across
//! the apex, so the pushforward along the per-point chart normal would
//! split the double cone. The door offsets along the continuous
//! extension of the `v > 0` nappe's normal field, under which the
//! pushforward is the pure parameter shift `v ↦ v′ = v + d·cos α/sin α`
//! — so nappe attribution follows the SHIFT, not nappe-to-nappe: for
//! `d > 0` the minted `v > 0` nappe's apex band `0 < v′ < d·cos α/sin α`
//! is the image of the base's MIRROR nappe (and symmetrically for
//! `d < 0`, whose band `−|d|·cos α/sin α < v′ < 0` on the minted mirror
//! nappe images the base's `v > 0` nappe); only beyond the band does
//! each minted nappe image its namesake. Kernel faces bound a single
//! nappe by their vertices, so a consumer replacing a face whose
//! `v`-window reaches the band is exactly the consumer that owns the
//! window question below.
//!
//! # Refusals (door-owned, decided BEFORE any mint)
//!
//! Named margined predicates over the inputs (DESIGN.md's
//! pre-construction stance), each metering the **realized** stored
//! quantity — the very float the mint would store — so there is no
//! large-scale rounding regime where the check passes on exact-real
//! reasoning and the mint collapses (the tube door's realized-quantity
//! lesson):
//!
//! - `geom::RadiusMint::Offset` — cylinder / sphere / torus minor: margin
//!   `radius + d`. Certifiably positive mints; coincident-with-zero or
//!   negative refuses ([`OffsetError::RadiusFloor`] — a collapsed or
//!   near-collapsed offset is never minted); the ambiguity band
//!   escalates.
//! - `geom::RingConvention::Ring` ([`geom::RingTorus::of`], the ring's one
//!   mint, on the realized minor, after its tube's `geom::RadiusMint::Offset`)
//!   — torus: margin `major − (minor + d)`, the ring convention `R > r`.
//!
//! **Why the cone needs no refusal**: the mint carries `axis`,
//! `u_ref`, and `slope` verbatim and translates the apex along
//! the stored unit axis by the finite scalar `d/sin α` (`sin α ∈
//! (0, 1)` for the stored convention), so no stored field approaches a
//! validity edge as `d` varies — unlike the radius kinds, whose stored
//! radius itself crosses zero. A cone offset is a cone. The apex
//! crossing a face's represented region is a parameterization shift
//! (`v ↦ v + d·cos α/sin α` at matched points) — a question about a
//! bounded `v`-window this geometry-layer door does not receive; the
//! face-replacement consumers own that decision over their own
//! windows. There is no input question left to meter, and a predicate
//! without a question would meter vacuously.
//!
//! Degenerate *conventional* data (a non-unit axis, `α` outside
//! `(0, π/2)`) is carried as-is, exactly as every other mint site
//! carries it: conventional fields are unchecked by kernel-wide
//! policy, and their nets (tier-3 validation, poison evaluation) sit
//! downstream unchanged.

use geom::Surface;
use geom_core::{Band, COINCIDENCE_RECOURSE, Indeterminate, KERNEL_DEFECT_ENDING, NOT_YET_ENDING};

use geom::SurfaceKind;

/// Which nappe of the double cone a face's material lies on.
///
/// [`ConeOffset`]'s action is the pushforward along the continuous
/// extension of the OPENING nappe's normal field, so a distance stated
/// along a FACE's own outward chart normal is that action's `d` on the
/// opening nappe and its negation on the mirror one. The fact belongs
/// to the face; this type is the vocabulary its one decider
/// (`topo::offset_nappe::face_nappe`) and every reader share, so that
/// no consumer re-reads the nappe from a point of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nappe {
    /// `v > 0`: the nappe the axis opens along, whose own chart normal
    /// IS the action's normal field.
    Opening,
    /// `v < 0`: the nappe below the apex, whose own chart normal is the
    /// action's negated.
    Mirror,
}

/// Opening `Positive`, mirror `Negative`: the side of the apex it is on.
impl geom_core::k_stats::Answer for Nappe {
    fn says(self) -> geom_core::k_stats::Says {
        (self == Self::Opening).says()
    }
}

impl Nappe {
    /// A face-outward quantity restated in [`ConeOffset`]'s convention:
    /// itself on [`Nappe::Opening`], negated on [`Nappe::Mirror`].
    pub fn turn<T: geom_core::Real>(self, d: T) -> T {
        match self {
            Self::Opening => d,
            Self::Mirror => -d,
        }
    }
}

/// **The cone offset's action, in one place.** The mint below and every
/// consumer that has to move a curve, a point or a parameter WITH the
/// minted cone read the action from here, so the apex slide, the
/// parameter shift and the pointwise displacement cannot drift apart —
/// they are three faces of one derivation (module docs).
///
/// The action is the pushforward along the CONTINUOUS EXTENSION of the
/// opening nappe's normal field (the module's complete-locus fine
/// print), which is what makes it a pure parameter shift:
///
/// - the minted apex is [`ConeOffset::apex`] = `apex − axis·(d/sin α)`;
/// - a base point at chart `(u, v)` is the minted cone's point at
///   `(u, v + shift)`, [`ConeOffset::shift`] = `d·cot α`;
/// - in space that is the displacement `d·n₊(u)` with
///   `n₊(u) = radial(u)·cos α − axis·sin α`, [`ConeOffset::displacement`].
///
/// **`n₊` does NOT flip across the apex**, and that is the contract
/// rather than an oversight: the per-point chart normal negates on the
/// mirror nappe, and following IT would split the double cone instead
/// of translating the parameter. A mirror-nappe face's material
/// therefore moves `−d` along its OWN chart normal — the same locus the
/// mint produces, read from the same side.
///
/// **Consumers owe the turn, and it has ONE home.** A face-outward
/// distance is this action's `d` on the opening nappe and its negation
/// on the mirror one, so it must be turned before it reaches the mint.
/// Which nappe a FACE lies on is a fact only the face has:
/// `topo::offset_nappe::face_nappe` decides it from the face's own
/// corner stations, and every reader — both offset doors, the
/// apex-window gate and [`ConeOffset::displacement`] — turns by that
/// one answer ([`Nappe::turn`]).
#[derive(Clone, Copy, Debug)]
pub struct ConeOffset<T: geom_core::Real> {
    cone: geom::Cone<T>,
    d: T,
}

impl<T: geom_core::Real> ConeOffset<T> {
    /// The action of offsetting `cone` by the signed distance `d`.
    pub fn new(cone: geom::Cone<T>, d: T) -> Self {
        Self { cone, d }
    }

    /// The minted cone, held at its apex.
    pub fn cone(&self) -> geom::Cone<T> {
        let frame = self.cone.held_frame().with_origin(self.apex());
        geom::Cone::at_apex(frame, self.cone.slope())
    }

    /// The minted cone's apex, `apex − axis·(d/sin α)`.
    ///
    /// The reverse offset negates the slide exactly (`(−d)/s = −(d/s)`
    /// and the per-component products negate exactly), so a round
    /// trip's only slack is one rounded operation per leg: the apex
    /// coordinate addition here and the matching subtraction back.
    pub fn apex(&self) -> geom_core::Point3<T> {
        self.cone.apex() - self.cone.axis() * (self.d / self.cone.slope().sin())
    }

    /// **How far a point moves along its slant from the apex**, `d/k`,
    /// `k = tan α` the cone's slope: a base point at the slant `s` from the
    /// base's apex is the minted cone's at `s + slide` from its own.
    pub fn slide(&self) -> T {
        self.d / self.cone.slope().get()
    }

    /// The chart parameter shift at matched `u`: [`Self::slide`], and, as
    /// the minted cone is held at its apex, the slant that a base held at a
    /// circle counts its own `v` from.
    pub fn shift(&self) -> T {
        self.slide() - self.cone.apex_v()
    }

    /// The displacement the action applies to `p`, a point of the BASE
    /// cone lying on `nappe`: `d·n₊(u)` at `p`'s own azimuth.
    ///
    /// `radial(u)` is the CHART radial, recovered from `p` by rejecting
    /// the axis and turning the result onto the chart's side — the
    /// geometric radial at `v < 0` is `−radial(u)`. The turn lands on
    /// the RADIAL term alone; the axial one carries `−sin α` on both
    /// nappes. The nappe is the FACE's, passed in, because a nappe read
    /// per point is a second authority over a fact the face already
    /// settled.
    ///
    /// At the apex itself `radial(u)` is undetermined (every azimuth
    /// maps there) and the recovery poisons, which is the honest
    /// answer: the apex has no tangent plane to push along.
    pub fn displacement(&self, nappe: Nappe, p: geom_core::Point3<T>) -> geom_core::Vec3<T> {
        let (sin_a, cos_a) = self.cone.slope().sin_cos();
        let axis = self.cone.axis();
        let radial = (p - self.cone.held_point()).reject_from(axis).normalize();
        (radial * nappe.turn(cos_a) - axis * sin_a) * self.d
    }
}

/// Typed refusal of the offset door (D4 ¶3). Scalar payloads echo the
/// classified margin's ingredients — data, not a decision (the
/// [`geom_core::Margin::value`] diagnostics blessing; the `PathError` payload
/// precedent).
#[derive(Clone, Debug)]
pub enum OffsetError<T: geom_core::Real> {
    /// The realized offset radius (`radius + d` for a cylinder or
    /// sphere, `minor_radius + d` for a torus) is certifiably at or
    /// below zero: the inward offset collapses the surface onto its
    /// axis, center, or tube spine before (or at) this distance. The
    /// metered margin is the realized stored value itself, so a
    /// large-scale sum that rounds to collapse refuses here rather
    /// than minting a degenerate radius.
    RadiusFloor {
        /// The refusing surface's kind (cylinder, sphere, or torus).
        kind: SurfaceKind,
        /// The realized radius the floor metered — the very value the
        /// mint would have stored, echoed as data.
        realized: T,
    },
    /// The realized offset radius of a cylinder or a sphere is decided
    /// positive and is no finite length: the sum left the float range.
    RadiusBeyondRange {
        /// The refusing surface's kind (cylinder or sphere).
        kind: SurfaceKind,
        /// The size mint's refusal, telling the realized radius.
        refusal: geom_core::SizeRefusal,
    },
    /// The offset torus leaves the ring convention `R > r`: the
    /// realized minor radius `minor + d` reaches the major radius, so
    /// the mint would be a spindle/horn self-intersecting torus.
    TorusRing {
        /// The realized minor radius the ring margin folded against
        /// the stored major radius, echoed as data.
        realized_minor: T,
    },
    /// The offset of a NURBS surface is not a NURBS (normalizing the
    /// chart normal introduces the square root that breaks
    /// rationality), so this door cannot close over it. The coming
    /// door is the **approximating-surface route** — an intensional
    /// `Offset(base, d)` surface description with a certified
    /// to-tolerance fit — never a silent fit here.
    NotClosedUnderOffset,
    /// The operand is already a fitted offset, so its offset
    /// would nest one description inside another — and its certificate
    /// would have to compose two precision claims, the inner ε against
    /// a base this door cannot see through. The kernel has no consumer
    /// for a nested offset today; when one arrives it brings the
    /// composition rule with it, rather than this door inventing one.
    ApproxNesting,
    /// The operand is swept by a screw, whose offset has no lane yet.
    ScrewWall,
    /// The operand is a spindle sheet, whose offset has no lane yet.
    SpindleSheet,
    /// The operand is a spheroid, whose offset has no lane yet: the
    /// surface at a constant distance from a spheroid is no spheroid, so
    /// it is a fitted offset's, as a spline's is.
    Spheroid,
    /// The operand is an elliptic cylinder, whose offset has no lane yet:
    /// the curve at a constant distance from an ellipse is no ellipse, so
    /// it is a fitted offset's.
    EllipticCylinder,
    /// A refusal predicate escalated: the margin landed in the
    /// ambiguity band or was poisoned (escalate-never-guess, D4 ¶3).
    Escalated {
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
}

impl<T: geom_core::Real> core::fmt::Display for OffsetError<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::RadiusFloor { kind, realized } => write!(
                f,
                "the offset would leave the {} a radius of {realized}, at or below zero. \
                 Recourse: offset by less than the radius",
                kind.name(),
                realized = geom_core::prose::computed(realized, geom_core::Dimension::Length)
            ),
            Self::RadiusBeyondRange { kind, refusal } => write!(
                f,
                "the offset would leave the {} a radius that is no finite length ({refusal}). \
                 Recourse: use a smaller offset",
                kind.name()
            ),
            Self::TorusRing { realized_minor } => write!(
                f,
                "the offset would grow the torus's tube radius to {realized_minor}, as \
                 large as its ring radius, so the surface would cross itself. Recourse: use a \
                 smaller offset",
                realized_minor =
                    geom_core::prose::computed(realized_minor, geom_core::Dimension::Length)
            ),
            Self::NotClosedUnderOffset => write!(
                f,
                "a spline surface's exact offset is not a spline, and this route has no fitted \
                 offset to give in its place. {NOT_YET_ENDING}"
            ),
            Self::ApproxNesting => write!(
                f,
                "the surface is already a fitted one, and offsetting one again is not \
                 built. {NOT_YET_ENDING}"
            ),
            Self::ScrewWall => write!(
                f,
                "the surface is swept by a screw, whose offset is not built. {NOT_YET_ENDING}"
            ),
            Self::SpindleSheet => write!(
                f,
                "the surface is a spindle sheet, whose offset is not built. {NOT_YET_ENDING}"
            ),
            Self::Spheroid => write!(
                f,
                "the surface is a spheroid, whose offset is not built. {NOT_YET_ENDING}"
            ),
            Self::EllipticCylinder => write!(
                f,
                "the surface is an elliptic cylinder, whose offset is not built. {NOT_YET_ENDING}"
            ),
            Self::Escalated { source } => source
                .undecided(
                    "whether the offset surface keeps a valid radius",
                    source.ending(COINCIDENCE_RECOURSE),
                )
                .fmt(f),
        }
    }
}

impl<T: geom_core::Real> std::error::Error for OffsetError<T> {}

/// The analytic offset mint (module docs): the surface at signed
/// distance `d` along the chart normal, as the same analytic kind with
/// updated public fields. Geometry only — no topology, no fitting; the
/// `Nurbs` kind refuses typed.
///
/// # Errors
///
/// [`OffsetError`] — the two refusal predicates
/// (`geom::RadiusMint::Offset`, `geom::RingConvention::Ring`) decided before any
/// mint, their escalations, and the `Nurbs` non-closure refusal.
pub fn offset_surface<T: geom_core::Decide>(
    surface: &Surface<T>,
    d: T,
    band: Band,
) -> Result<Surface<T>, OffsetError<T>> {
    let esc = |source| OffsetError::Escalated { source };
    let site = geom::RadiusMint::Offset;
    // A cylinder's or a sphere's floor is its radius witness's mint: the
    // same row on the same margin, and the stored radius is what it
    // decided.
    let minted = |kind: SurfaceKind, realized: T| -> Result<geom::Radius<T>, OffsetError<T>> {
        geom::Radius::of(realized, geom_core::SizeRole::Computed, site, band).map_err(|not| {
            match not {
                geom::NotARadius::NotPositive(geom::RadiusNotPositive {
                    verdict: Err(source),
                    ..
                }) => esc(source),
                geom::NotARadius::NotPositive(_) => OffsetError::RadiusFloor { kind, realized },
                geom::NotARadius::Unbounded(refusal) => {
                    OffsetError::RadiusBeyondRange { kind, refusal }
                }
            }
        })
    };
    match surface {
        Surface::Plane { frame } => Ok(Surface::Plane {
            frame: frame.translated(frame.axis() * d),
        }),
        Surface::Cylinder { frame, radius } => Ok(Surface::Cylinder {
            frame: *frame,
            radius: minted(SurfaceKind::Cylinder, radius.get() + d)?,
        }),
        Surface::Cone(cone) => {
            // The slide is [`ConeOffset`]'s, which is also what every
            // consumer moving a curve or a parameter with this mint
            // reads: one derivation, three faces, no copy to drift.
            Ok(Surface::Cone(ConeOffset::new(*cone, d).cone()))
        }
        Surface::Sphere { frame, radius } => Ok(Surface::Sphere {
            frame: *frame,
            radius: minted(SurfaceKind::Sphere, radius.get() + d)?,
        }),
        Surface::Torus { frame, ring } => {
            // The tube is the realized radius `r + d`, decided under the
            // offset's row as a cylinder's is, and then the ring on the
            // convention's: the ring's one mint.
            let realized = ring.minor_radius() + d;
            let ring = geom::RingTorus::of(
                ring.major_radius(),
                realized,
                geom_core::SizeRole::Computed,
                site,
                band,
            )
            .map_err(|not| match not {
                geom::NotARingTorus::NotARing(
                    geom::NotARing::Tube {
                        verdict: Err(source),
                        ..
                    }
                    | geom::NotARing::Ring {
                        verdict: Err(source),
                        ..
                    },
                ) => esc(source),
                geom::NotARingTorus::NotARing(geom::NotARing::Tube { .. }) => {
                    OffsetError::RadiusFloor {
                        kind: SurfaceKind::Torus,
                        realized,
                    }
                }
                geom::NotARingTorus::NotARing(geom::NotARing::Ring { .. }) => {
                    OffsetError::TorusRing {
                        realized_minor: realized,
                    }
                }
                geom::NotARingTorus::Unbounded(refusal) => OffsetError::RadiusBeyondRange {
                    kind: SurfaceKind::Torus,
                    refusal,
                },
            })?;
            Ok(Surface::Torus {
                frame: *frame,
                ring,
            })
        }
        Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => Err(kind_refusal(surface)),
    }
}

/// **The refusal of a kind [`offset_surface`] mints at no distance.**
///
/// # Panics
///
/// On a kind it mints.
fn kind_refusal<T: geom_core::Real>(surface: &Surface<T>) -> OffsetError<T> {
    match surface {
        Surface::EllipticCylinder { .. } => OffsetError::EllipticCylinder,
        Surface::Spheroid { .. } => OffsetError::Spheroid,
        Surface::Spindle { .. } => OffsetError::SpindleSheet,
        Surface::Nurbs(_) => OffsetError::NotClosedUnderOffset,
        Surface::Approx(a) => no_offset_of(a),
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::Cone(_)
        | Surface::Sphere { .. }
        | Surface::Torus { .. } => {
            unreachable!(
                "kind_refusal: offset_surface mints a {}",
                surface.kind().name()
            )
        }
    }
}

/// **The inverse of [`offset_surface`]**: the signed distance `d` along
/// `from`'s chart normal whose mint lands on `onto`'s locus, read off
/// the one field each kind's mint changes:
///
/// | kind | `d` |
/// |---|---|
/// | plane | `(onto.origin − from.origin) · from.normal` |
/// | cylinder, sphere | `onto.radius − from.radius` |
/// | torus | `onto.minor_radius − from.minor_radius` |
/// | cone | `(from.apex − onto.apex) · axis · sin α`, [`ConeOffset::apex`] solved for `d` |
///
/// The answer is in the MINT's convention: on a cone that is the
/// opening nappe's normal field, so a consumer holding a mirror-nappe
/// face turns it by that face's [`Nappe`] exactly as it turns a
/// forward distance. Every field the mint carries verbatim (axes,
/// frames, a plane's normal, a torus's major radius) is read from
/// `from` and not compared: that `onto` IS an offset of `from` is the
/// caller's claim, and the door that consumes `d` certifies the moved
/// boundary against the geometry it lands on.
///
/// # Errors
///
/// [`OffsetDistanceError::Offset`] carrying [`offset_surface`]'s own
/// refusal of `from`'s kind, where it has one independent of `d`:
/// [`OffsetError::NotClosedUnderOffset`] for a NURBS,
/// [`OffsetError::ApproxNesting`] for a fitted offset or blend,
/// [`OffsetError::ScrewWall`] for a screw's wall,
/// [`OffsetError::SpindleSheet`] for a spindle sheet,
/// [`OffsetError::Spheroid`] for a spheroid,
/// [`OffsetError::EllipticCylinder`] for an elliptic cylinder. No `d` mints anything from
/// any of them, so there is none to answer.
/// [`OffsetDistanceError::KindsDiffer`] when `onto` is an analytic kind
/// other than `from`'s: the mint never changes kind, so the two are not
/// an offset pair.
pub fn offset_distance<T: geom_core::Real>(
    from: &Surface<T>,
    onto: &Surface<T>,
) -> Result<T, OffsetDistanceError<T>> {
    match (from, onto) {
        (
            Surface::Plane {
                frame: plane_frame_2,
                ..
            },
            Surface::Plane {
                frame: plane_frame, ..
            },
        ) => {
            let (origin, normal) = (plane_frame_2.origin(), plane_frame_2.axis());
            let onto_origin = plane_frame.origin();
            Ok(geom::plane_offset(origin, normal, onto_origin))
        }
        (
            Surface::Cylinder { radius, .. },
            Surface::Cylinder {
                radius: onto_radius,
                ..
            },
        )
        | (
            Surface::Sphere { radius, .. },
            Surface::Sphere {
                radius: onto_radius,
                ..
            },
        ) => Ok(onto_radius.get() - radius.get()),
        (Surface::Torus { ring, .. }, Surface::Torus { ring: onto, .. }) => {
            Ok(onto.minor_radius() - ring.minor_radius())
        }
        (Surface::Cone(cone), Surface::Cone(onto)) => {
            Ok((cone.apex() - onto.apex()).dot(cone.axis()) * cone.slope().sin())
        }
        (
            Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_),
            _,
        ) => Err(OffsetDistanceError::Offset(kind_refusal(from))),
        (from, onto) => Err(OffsetDistanceError::KindsDiffer {
            from: from.kind(),
            onto: onto.kind(),
        }),
    }
}

/// Why an approximating surface has no offset here, by what it describes.
pub fn no_offset_of<T: geom_core::Real>(a: &geom::ApproxSurface<T>) -> OffsetError<T> {
    match a.description().kind() {
        geom::DescribedKind::Offset | geom::DescribedKind::Blend => OffsetError::ApproxNesting,
        geom::DescribedKind::Screw => OffsetError::ScrewWall,
    }
}

/// Typed refusal of [`offset_distance`] (D4 ¶3).
#[derive(Clone, Debug)]
pub enum OffsetDistanceError<T: geom_core::Real> {
    /// `from` is a kind [`offset_surface`] refuses at every distance.
    Offset(OffsetError<T>),
    /// `onto` is not the kind `from` offsets to.
    KindsDiffer {
        /// `from`'s kind.
        from: SurfaceKind,
        /// `onto`'s kind.
        onto: SurfaceKind,
    },
}

impl<T: geom_core::Real> core::fmt::Display for OffsetDistanceError<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Offset(error) => write!(f, "{error}"),
            // The caller asked for the distance between two surfaces it
            // holds as an offset pair, so a kind mismatch is its defect.
            Self::KindsDiffer { from, onto } => write!(
                f,
                "a {} is never the offset of a {}, since an offset keeps its kind. \
                 {KERNEL_DEFECT_ENDING}",
                onto.name(),
                from.name()
            ),
        }
    }
}

impl<T: geom_core::Real> std::error::Error for OffsetDistanceError<T> {}
