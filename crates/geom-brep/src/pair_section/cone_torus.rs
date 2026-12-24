//! **The cone × torus pose** ([`super`]'s module docs): a double cone
//! against a ring torus, decided once — the operands guarded, the cone's
//! axis read against the torus's, the apex read against the torus, and
//! the critical gap decided ([`super::gap`]) — and the section built over
//! the decided pose.
//!
//! # The readings, in order
//!
//! 1. The cone's `0 < α < π/2` (the torus holds its ring)
//!    (`ConeTorusRead::ApertureSin`, `ConeTorusRead::ApertureCos`, levered from the apex over
//!    the torus's ball).
//! 2. The axis pose ([`super::torus::axis_pose`]) over the torus's own
//!    ball, as every torus pair reads it. A coaxial cone is the closed
//!    form's ([`crate::cone_torus_section`]), and the section value
//!    reads it elsewhere; a parallel axis and every tilted one are the
//!    general pose, whose components the march lists.
//! 3. **The apex on the torus** (C5's node clause): the apex's distance
//!    from the core circle against `r` (`ConeTorusRead::ApexOnTorus`, across its
//!    rounding). Where that is `Zero` the cone is singular on the torus,
//!    and the section there is read from the cone's own quadratic form on
//!    the torus's tangent plane `T` at the apex. With `n` the torus's
//!    normal there and `d` the cone's axis, that form is
//!    `cos²α·|v|² − (v·d)²` on `T`, whose determinant has the sign of
//!    `(d·n)² − sin²α`: `|d·n| − sin α` (`ConeTorusRead::ApexForm`, levered from the
//!    apex) positive is a definite form, the plane meeting the cone at
//!    the apex alone, a touch; negative is an indefinite one, the plane
//!    holding two rulings, a node; `Zero` is a plane holding one ruling,
//!    contact of higher order, which refuses. No apex contact is a
//!    tangency.
//! 4. Past a clear apex, the critical gap: the sweep of the core circle
//!    against the double cone as its own spine (`ConeTorusRead::Gap`).
//!
//! # The section
//!
//! A tangent pose lists one tangent component. A transverse one has no
//! closed-form count of its components: they are the march's
//! ([`Components::Marched`]), the general rung's, marched over the
//! torus's ball, which holds the whole section. An apex on the torus is
//! classified and not built: the ℝ³ march ends a branch at a cone's apex
//! only where a ruling sweep counts the section's arcs through it (the
//! cone against a cylinder, a cone or a sphere, `ssi::march_cone_ruled`),
//! which no sweep does here, and it accounts no isolated point.

use geom::Surface;
use geom_core::k_stats::{decide, decide_across_reported};
use geom_core::{
    Band, Decide, Indeterminate, Margin, MarginDiag, Point3, Real, Sign, Vec2, Vec3,
    rounding_charge,
};

use super::gap::Spine;
use super::torus::{AxisPose, Ring, TorusGap, TorusPoseRefusal, Turn, axis_pose, lever};
use super::{Components, PairPose, PairSection, ZeroVerdict};
use crate::ExtentBall;
use crate::intersect::{SectionError, cone_torus_section_read};

geom_core::decisions! {
    /// What a cone against a torus reads of the cone's apex and aperture.
    pub enum ConeTorusRead {
        /// The apex is on the torus.
        ApexOnTorus,
        /// The apex is off the torus, past the rounding.
        ApexOnTorusFloor,
        /// The cone's form on the tangent plane at the apex.
        ApexForm,
        /// The apex is barely off the torus.
        ApexNear,
        /// The gap between the cone and the tube closes.
        Gap,
        /// A cell of the cone and the tube's gap stands past the
        /// band.
        GapClear,
        /// A cell of the cone and the tube's gap is off the kinks.
        GapSmooth,
        /// A cell of the cone and the tube's gap is at the narrowest.
        GapFloor,
        /// The narrowest cell's two bounds on the cone and the tube's
        /// gap disagree.
        GapStraddle,
        /// The sweep's cells are spent before any cell of the cone and the
        /// tube's gap is at the narrowest.
        GapBudget,
        /// The cone's aperture has a sine.
        ApertureSin,
        /// The cone's aperture has a cosine.
        ApertureCos,
    }
}

/// An undecided gap beside an apex within this fraction of the tube
/// radius of the torus is read as the apex's question, not the gap's.
const NEAR_APEX_FRACTION: f64 = 64.0;

/// Why an apex whose tangent plane holds a ruling is not built.
pub(crate) const APEX_RULING: &str = "the cone's apex lies on the torus and the torus's tangent plane there holds a ruling: \
     contact of higher order at the apex";

/// **Why a decided pose is not marched**, where it is not: the one
/// statement the section value and the march door both read.
#[derive(Clone, Copy, Debug)]
pub enum Unmarched {
    /// Coaxial: the closed form's pose, the march the wrong lane.
    Coaxial(&'static str),
    /// The apex on the torus, a node or a touch.
    Apex(&'static str),
}

/// The apex-on-torus row, read across its rounding.
const APEX_ON_TORUS: [ConeTorusRead; 2] =
    [ConeTorusRead::ApexOnTorus, ConeTorusRead::ApexOnTorusFloor];

/// **Which question of a cone × torus pose was left undecided.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KtQuestion {
    /// The cone's half-angle against its convention.
    Aperture,
    /// The axis pose: a coaxiality, a tilt or an offset.
    Axis,
    /// The apex on the torus, or its form there.
    Apex,
    /// The critical gap.
    Gap,
}

/// **Why a cone × torus pose is not decided.**
#[derive(Clone, Debug, PartialEq)]
pub enum ConeTorusRefusal {
    /// The cone's half-angle decided at (`at_band`) or past an end of its
    /// convention `0 < α < π/2`.
    Aperture {
        /// Decided `Zero`, rather than past the end.
        at_band: bool,
        /// Which end, in words.
        what: &'static str,
    },
    /// The apex lies on the torus and the torus's tangent plane there
    /// holds one of the cone's rulings (`ConeTorusRead::ApexForm` decided `Zero`):
    /// contact of higher order.
    ApexRuling {
        /// The form's `Zero` margin.
        margin: MarginDiag,
    },
    /// A question in the band or poisoned.
    Undecided {
        /// Which question.
        question: KtQuestion,
        /// Its diagnostics.
        diag: Indeterminate,
    },
}

impl From<ConeTorusRefusal> for SectionError {
    fn from(refusal: ConeTorusRefusal) -> Self {
        match refusal {
            ConeTorusRefusal::Aperture {
                at_band: true,
                what,
            } => Self::ConeAtTheBand { what },
            ConeTorusRefusal::Aperture {
                at_band: false,
                what,
            } => Self::DegenerateOperand { what },
            ConeTorusRefusal::ApexRuling { .. } => Self::RoutesToGeneralRung {
                pair: "cone×torus",
                why: APEX_RULING,
            },
            ConeTorusRefusal::Undecided { diag, .. } => Self::undecided_on(diag),
        }
    }
}

/// **How the cone's apex meets the torus**, where it lies on it.
#[derive(Clone, Copy, Debug)]
pub enum ApexContact {
    /// The form indefinite: two rulings in the tangent plane, a node.
    Node,
    /// The form definite: the apex an isolated point of the section.
    Touch,
}

/// **How the cone stands to the torus**, decided.
#[derive(Clone, Copy, Debug)]
pub enum KtStance<T: Real> {
    /// The cone's axis on the torus's ([`AxisPose::Coaxial`]): the
    /// closed form's pose ([`crate::cone_torus_section`]).
    Coaxial {
        /// The coaxial reading's slack.
        slack: T,
    },
    /// Off the axis, the apex on the torus.
    Apex(ApexContact),
    /// Off the axis, the apex clear of the torus, and the critical gap.
    Apart(TorusGap<T>),
}

/// **The cone × torus pose, decided once** (module docs).
#[derive(Clone, Debug)]
pub struct ConeTorusPose<T: Real> {
    cone: Surface<T>,
    torus: Surface<T>,
    cone_first: bool,
    ring: Ring<T>,
    stance: KtStance<T>,
}

impl<T: Decide> ConeTorusPose<T> {
    /// **Decides the pose of `a` and `b`**, a cone and a torus in either
    /// order (module docs, the readings in order).
    ///
    /// # Errors
    ///
    /// [`ConeTorusRefusal`]; a pair that is not a cone and a torus is
    /// `None`.
    pub fn decide(
        a: &Surface<T>,
        b: &Surface<T>,
        band: Band,
    ) -> Option<Result<Self, ConeTorusRefusal>> {
        let (cone, torus, cone_first, half_angle) = match (a, b) {
            (&Surface::Cone { half_angle, .. }, Surface::Torus { .. }) => (a, b, true, half_angle),
            (Surface::Torus { .. }, &Surface::Cone { half_angle, .. }) => (b, a, false, half_angle),
            _ => return None,
        };
        let cone_axis = cone.axis_line()?;
        let ring = Ring::of(torus)?;
        Some((|| {
            let apex = cone_axis.origin;
            let ball = ring.ball();
            let (sin, cos) = half_angle.sin_cos();
            aperture(apex, (sin, cos), ball, band)?;
            let stance = match axes(ring, cone_axis, band) {
                AxisPose::Coaxial { slack, .. } => KtStance::Coaxial { slack },
                AxisPose::Undecided(diag) => return Err(undecided(KtQuestion::Axis, diag)),
                AxisPose::Parallel { .. } | AxisPose::Other => {
                    let (contact, apex_off) =
                        apex_on_torus(ring, apex, cone_axis.dir.get(), sin, band)?;
                    match contact {
                        Some(contact) => KtStance::Apex(contact),
                        None => KtStance::Apart(
                            super::torus::swept(
                                ring,
                                Spine::Cone {
                                    axis: cone_axis,
                                    cos,
                                    sin,
                                },
                                [ring.radii()[1], T::zero()],
                                &crate::rows::KT_GAP,
                                band,
                            )
                            .map_err(|refusal| match refusal {
                                // A gap undecided beside an apex barely off
                                // the torus is the near-node's: its two
                                // branches are what the sweep cannot part.
                                TorusPoseRefusal::Undecided { diag, .. } => {
                                    let near = matches!(
                                        decide(
                                            ConeTorusRead::ApexNear,
                                            Margin::of(
                                                ring.radii()[1] / T::from_f64(NEAR_APEX_FRACTION)
                                                    - apex_off,
                                            ),
                                            band,
                                        ),
                                        Ok(Sign::Positive)
                                    );
                                    let question = if near {
                                        KtQuestion::Apex
                                    } else {
                                        KtQuestion::Gap
                                    };
                                    undecided(question, diag)
                                }
                                other => {
                                    unreachable!("the gap's sweep refuses undecided, not {other:?}")
                                }
                            })?,
                        ),
                    }
                }
            };
            Ok(Self {
                cone: cone.clone(),
                torus: torus.clone(),
                cone_first,
                ring,
                stance,
            })
        })())
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        if self.cone_first {
            (&self.cone, &self.torus)
        } else {
            (&self.torus, &self.cone)
        }
    }

    /// The cone, as given.
    pub fn cone(&self) -> &Surface<T> {
        &self.cone
    }

    /// The torus, as given.
    pub fn torus(&self) -> &Surface<T> {
        &self.torus
    }

    /// The torus, guarded.
    pub fn ring(&self) -> Ring<T> {
        self.ring
    }

    /// The torus's ball, which holds the section.
    pub fn ball(&self) -> ExtentBall<T> {
        self.ring.ball()
    }

    /// How the cone stands.
    pub fn stance(&self) -> KtStance<T> {
        self.stance
    }

    /// **Why the pose is not marched**, if it is not (module docs, the
    /// section): coaxial, or the apex on the torus.
    pub fn unmarched(&self) -> Option<Unmarched> {
        match self.stance {
            KtStance::Coaxial { .. } => Some(Unmarched::Coaxial(
                "a cone off the torus's axis: the coaxial pose is the closed form's \
                 (cone_torus_section)",
            )),
            KtStance::Apex(ApexContact::Node) => Some(Unmarched::Apex(
                "the cone's apex lies on the torus with its form there indefinite, a node of the \
                 section, and no sweep counts the arcs through it for the ℝ³ march to end at",
            )),
            KtStance::Apex(ApexContact::Touch) => Some(Unmarched::Apex(
                "the cone's apex touches the torus with its form there definite, an isolated \
                 point of the section, which the ℝ³ march does not account",
            )),
            KtStance::Apart(_) => None,
        }
    }

    /// **The tangency the pose decided**, if any: the critical gap's
    /// `Zero`, classification data at every reader.
    pub fn tangency(&self) -> Option<ZeroVerdict> {
        match self.stance {
            KtStance::Apart(gap) => gap.tangency(),
            KtStance::Coaxial { .. } | KtStance::Apex(_) => None,
        }
    }
}

/// The cone's axis against the torus's ([`axis_pose`]), over the torus's
/// own ball.
fn axes<T: Decide>(ring: Ring<T>, cone_axis: geom::Line<T>, band: Band) -> AxisPose<T> {
    axis_pose(
        ring.frame().axis_line(),
        cone_axis,
        // The coaxial arm reads the torus centre's station along
        // the cone's axis from the apex: the turn onto the torus
        // axis moves it by that station times `1 − cos` (at most
        // `sin²`), and by the offset's part along the tilted axis.
        // The pivot is the foot of the torus's ball's centre, so
        // both are second order beside the swing.
        |t: &Turn<T>| {
            (ring.center() - t.at).dot(ring.axis()).abs() * t.tilt.powi(2) + t.offset * t.tilt
        },
        ring.ball(),
        band,
    )
}

/// **Every circle a cone and a torus on its axis touch along**, each with
/// the margins that decided it, and whether the two meet anywhere else:
/// the cone is both its nappes, and a torus one nappe touches can cross or
/// touch the other. No circle for a torus off the axis, whose critical gap
/// is not read here, so an undecided one refuses nothing.
///
/// # Errors
///
/// The axes in band, and [`cone_torus_section_read`]'s, its angles
/// levered from the apex over the torus's own ball.
pub(super) fn coaxial_touches<T: Decide>(
    cone: &Surface<T>,
    torus: &Surface<T>,
    band: Band,
) -> Result<super::CoaxialTouches<T>, SectionError> {
    let none = super::CoaxialTouches::none;
    let (Some(cone_axis), Some(ring)) = (cone.axis_line(), Ring::of(torus)) else {
        return Ok(none());
    };
    match axes(ring, cone_axis, band) {
        AxisPose::Coaxial { .. } => {}
        AxisPose::Undecided(diag) => {
            return Err(SectionError::Escalated(crate::SectionMargin::pose(diag)));
        }
        AxisPose::Parallel { .. } | AxisPose::Other => return Ok(none()),
    }
    let below = lever(cone_axis.origin, ring.ball());
    let (section, rows) = cone_torus_section_read(cone, torus, below, band)?;
    let touched_on = rows.tangent.iter().map(|&m| rows.coaxial.jointly(m));
    Ok(super::CoaxialTouches {
        meet_elsewhere: !section.crossing.is_empty(),
        circles: section.tangent.into_iter().zip(touched_on).collect(),
    })
}

fn undecided(question: KtQuestion, diag: Indeterminate) -> ConeTorusRefusal {
    ConeTorusRefusal::Undecided { question, diag }
}

/// The cone's convention `0 < α < π/2`, its sine and cosine each levered
/// from the apex over `ball`.
fn aperture<T: Decide>(
    apex: Point3<T>,
    (sin, cos): (T, T),
    ball: ExtentBall<T>,
    band: Band,
) -> Result<(), ConeTorusRefusal> {
    for (name, margin, at_edge, outside) in [
        (
            ConeTorusRead::ApertureSin,
            sin,
            "the cone's half-angle is zero within the tolerance",
            "the cone's half-angle is negative, outside its convention 0 < α < π/2",
        ),
        (
            ConeTorusRead::ApertureCos,
            cos,
            "the cone's half-angle is a right angle within the tolerance",
            "the cone's half-angle is past a right angle, outside its convention 0 < α < π/2",
        ),
    ] {
        match decide(name, Margin::levered(margin, lever(apex, ball)), band)
            .map_err(|diag| undecided(KtQuestion::Aperture, diag.erased()))?
        {
            Sign::Positive => {}
            Sign::Zero => {
                return Err(ConeTorusRefusal::Aperture {
                    at_band: true,
                    what: at_edge,
                });
            }
            Sign::Negative => {
                return Err(ConeTorusRefusal::Aperture {
                    at_band: false,
                    what: outside,
                });
            }
        }
    }
    Ok(())
}

/// **A point's stand off a torus's tube** ([`ConeTorusRead::ApexOnTorus`]): its
/// meridian distance from the core circle, `‖(ρ − R, h)‖`, less `r`, for
/// a point `ρ` off the axis and `h` along it
/// ([`super::torus::off_the_core`]). The admission floor's family rows
/// read it at `f64` and at `Interval`.
pub(crate) fn off_the_tube<T: Real>(big_r: T, r: T, (rho, h): (T, T)) -> T {
    Vec2::new(rho - big_r, h).norm() - r
}

/// **The apex against the torus** (module docs, reading 3): `None` where
/// it is clear of it, with its distance from the torus.
fn apex_on_torus<T: Decide>(
    ring: Ring<T>,
    apex: Point3<T>,
    axis: Vec3<T>,
    sin: T,
    band: Band,
) -> Result<(Option<ApexContact>, T), ConeTorusRefusal> {
    let [big_r, r] = ring.radii();
    let q = apex - ring.center();
    let (perp, s, h) = super::torus::off_the_core(apex, ring.center(), ring.axis());
    let off = off_the_tube(big_r, r, (s, h));
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let (sign, _) = decide_across_reported(
        APEX_ON_TORUS,
        off,
        rounding_charge(ring.size() + q.norm()),
        band,
    )
    .map_err(|diag| undecided(KtQuestion::Apex, diag.erased()))?;
    if sign != Sign::Zero {
        return Ok((None, off.abs()));
    }
    // On the torus, the apex stands `r` from the core point in its
    // meridian half-plane, off the axis since `R > r`.
    let foot = ring.center() + perp * (big_r / s);
    let n = (apex - foot).normalize();
    let form = axis.dot(n).abs() - sin;
    match geom_core::k_stats::decide_reported(
        ConeTorusRead::ApexForm,
        Margin::levered(form, lever(apex, ring.ball())),
        band,
    )
    .map_err(|diag| undecided(KtQuestion::Apex, diag.erased()))?
    {
        geom_core::Decided {
            sign: Sign::Positive,
            ..
        } => Ok((Some(ApexContact::Touch), T::zero())),
        geom_core::Decided {
            sign: Sign::Negative,
            ..
        } => Ok((Some(ApexContact::Node), T::zero())),
        geom_core::Decided {
            sign: Sign::Zero,
            margin,
        } => Err(ConeTorusRefusal::ApexRuling { margin }),
    }
}

/// The cone × torus section over its decided pose, off the axis.
///
/// # Errors
///
/// [`SectionError::RoutesToGeneralRung`] where the apex lies on the
/// torus: a node or a touch, which no march here ends a branch at or
/// accounts.
pub fn cone_torus<T: Decide>(pose: ConeTorusPose<T>) -> Result<PairSection<T>, SectionError> {
    match pose.unmarched() {
        Some(Unmarched::Coaxial(expected)) => return Err(SectionError::WrongLane { expected }),
        Some(Unmarched::Apex(why)) => {
            return Err(SectionError::RoutesToGeneralRung {
                pair: "cone×torus",
                why,
            });
        }
        None => {}
    }
    let components = match pose.stance {
        KtStance::Coaxial { .. } | KtStance::Apex(_) => {
            unreachable!("`unmarched` answers every pose but an apart one")
        }
        KtStance::Apart(TorusGap::Tangent { .. }) => {
            Components::Counted(vec![super::torus::tangent_component(None, [false, false])])
        }
        KtStance::Apart(TorusGap::Transverse) => Components::Marched,
    };
    Ok(PairSection {
        lever: crate::uniform_curvature_arm(&pose.torus),
        decided: pose.tangency().into_iter().collect(),
        pose: PairPose::ConeTorus(pose),
        components,
        nodes: Vec::new(),
        node_sets: Vec::new(),
    })
}
