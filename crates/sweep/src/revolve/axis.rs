//! The revolve axis frame and the trilean axis-contact / half-plane
//! classification (the ratified case split — see the module docs).
//!
//! Everything topology-determining here goes through the named
//! [`decide`] funnel: per-vertex radial classes (on-axis /
//! off-axis / crossing / sliver), per-segment surface classes
//! (parallel / perpendicular / oblique lines; on-axis-centered /
//! off-axis-centered arcs, the circle's reach of the axis; an ellipse
//! arc's centre and which of its principal directions lies along the
//! axis), and the arc-interior half-plane check (whether the arc reaches
//! its carrier's point of least radius — a vertex check alone cannot see
//! an arc bulging across the axis).

use geom_core::scalar_map::resting_on;
use geom_core::{
    Affine3, Arc2, ArcSweep, Band, Decide, Decided, Ellipse2, InfSpeed, Margin, MarginDiag, Point2,
    Point3, Real, RigidMotion, Sign, UnitVec2, UnitVec3, UnitVec3Error, Vec2, Vec3,
};
use profile::{SketchPlane, ValidatedProfile};

use super::{ClearanceDecision, EllipseOffAxis, RevolveAxis, RevolveError, RevolveRead, SweptSeg};
use crate::swept::{EllipseArm, Placing, SweptEllipse, SweptKind, decide, decide_reported};

/// The classified axis in both coordinate systems: the sketch-plane
/// line plus its placed 3-D frame. `azimuth` is the **shared
/// azimuthal frame** every revolution surface of this call uses
/// (module docs): its `u_ref` points at the angle-0 (seam) meridian
/// half-plane.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AxisFrame<T: Real> {
    /// Axis origin, sketch coordinates.
    pub(super) origin_sk: Point2<T>,
    /// Unit axis direction, sketch coordinates.
    pub(crate) dir_sk: Vec2<T>,
    /// The sketch placement (carried for convenience): [`Self::motion`]
    /// as a map.
    pub(super) place: Affine3<T>,
    /// The sketch plane's rigid frame, which `place` is
    /// ([`geom_core::RigidMotion::to_affine`]).
    pub(crate) motion: RigidMotion<T>,
    /// **The shared azimuthal frame**, standing at the placed axis
    /// origin: `w` the placed axis, `u` the placed seam radial. On a
    /// sketch plane it is the plane's frame turned onto the sketch axis
    /// and its axes re-chosen among their own, so it is rigid by
    /// construction and every revolution surface stores it re-anchored,
    /// nothing re-squared.
    pub(super) azimuth: geom::Frame<T>,
    /// The sketch axis's origin, placed.
    pub(super) origin3: Point3<T>,
    /// The placed axis direction as the witness it is: the sketch axis's
    /// decided direction turned by the sketch frame, the axis the
    /// revolve turns about. The frame's one copy of it; the axis line
    /// reads it ([`Self::line3`]).
    pub(crate) axis: UnitVec3<T>,
    /// The profile lies to the AUTHORED axis's left, so this frame is
    /// the authored one turned half a turn about its seam radial
    /// ([`Self::reflected`]): `d̂`, the axis and `z` run against the
    /// authored ones, and what the revolve hands out reads them back
    /// ([`Self::chart`]).
    pub(super) reflected: bool,
}

impl<T: Real> AxisFrame<T> {
    /// **A latitude circle's carrier**: the shared azimuthal frame
    /// carried to `station` ([`Placing::carry_frame`]; the sketch's own
    /// station leaves it as it is), centred at `center`, and run back
    /// where `sense` is clockwise (the θ-signed axis): normal the
    /// signed placed axis, seam the radial `u₃` carried with it. A rigid
    /// image of a rigid frame, so nothing is re-squared.
    pub(super) fn latitude(
        &self,
        center: Point3<T>,
        radius: geom_core::Size<T>,
        sense: ArcSweep,
        station: Placing<T>,
    ) -> geom::Curve3<T> {
        let carried = station.carry_frame(self.azimuth.motion());
        let signed = match sense {
            ArcSweep::Cw => carried.reversed_as_difference(),
            ArcSweep::Ccw => carried,
        };
        geom::Curve3::Circle(geom::Circle::new(
            geom::Frame::of_motion(&signed.with_origin(center)),
            radius,
        ))
    }
}

impl<T: Decide> AxisFrame<T> {
    /// Classifies the axis direction and builds the frame.
    ///
    /// The sketch axis's direction is decided once, as a direction
    /// witness in the plane (`(dir.x, dir.y, 0)` through
    /// [`UnitVec3::new`] under `RevolveRead::AxisDirection`), and the
    /// placed axis is the sketch frame turning it
    /// ([`geom_core::RigidMotion::turn`]): a rigid motion carries a
    /// unit vector to a unit vector, so nothing is decided in space.
    ///
    /// The decision's questions and their order — finiteness, then
    /// underflow, then which side of zero the length lies on — are
    /// [`geom_core::decide_unit_direction`]'s, each refusal mapped to
    /// the revolve's own name for it. An axis past the overflow band
    /// has an infinite length the classifier would call maximally
    /// definite, and one below the underflow band a length of exactly
    /// zero for a direction that is perfectly good; both are refused
    /// before the sign, and neither contributes a sample.
    ///
    /// # Errors
    ///
    /// [`RevolveError::NonFiniteAxis`] on a direction whose length is
    /// not a finite number; [`RevolveError::UnderflowedAxis`] on one
    /// whose length underflowed out of the format;
    /// [`RevolveError::DegenerateAxis`] on a definitely-zero (or
    /// coincident-with-zero) direction; [`RevolveError::AxisEscalated`]
    /// on a sliver length.
    pub(crate) fn build(
        plane: SketchPlane<T>,
        axis: &RevolveAxis<T>,
        band: Band,
    ) -> Result<Self, RevolveError> {
        let dir = Self::sketch_direction(axis, band)?;
        let motion = plane.frame();
        Ok(Self::placed(motion, axis, dir, Some(motion.turn(dir))))
    }

    /// [`Self::build`] over a placement the caller assembled. The
    /// placed axis is the azimuthal frame's own `w`, the placement's
    /// column the sketch axis's radial turns it onto, so no caller
    /// states it: the tube door's sketch frame has its axis along
    /// sketch `ŷ`, and that `w` is its placement's second column, the
    /// spine axis it built the placement from.
    ///
    /// # Errors
    ///
    /// [`Self::build`]'s.
    pub(super) fn build_on(
        motion: RigidMotion<T>,
        axis: &RevolveAxis<T>,
        band: Band,
    ) -> Result<Self, RevolveError> {
        let dir = Self::sketch_direction(axis, band)?;
        Ok(Self::placed(motion, axis, dir, None))
    }

    /// The sketch axis's direction, decided (the questions are
    /// [`Self::build`]'s).
    fn sketch_direction(axis: &RevolveAxis<T>, band: Band) -> Result<UnitVec3<T>, RevolveError> {
        let in_plane = Vec3::new(axis.dir.x, axis.dir.y, T::zero());
        UnitVec3::new(in_plane, RevolveRead::AxisDirection, band).map_err(|e| match e {
            UnitVec3Error::NonFiniteLength => RevolveError::NonFiniteAxis,
            UnitVec3Error::UnderflowedLength => RevolveError::UnderflowedAxis,
            UnitVec3Error::Degenerate => RevolveError::DegenerateAxis,
            UnitVec3Error::Escalated(source) => RevolveError::AxisEscalated { source },
        })
    }

    /// The frame from its decided parts, its shared azimuthal frame the
    /// placement turned onto the sketch radial, so both doors place it
    /// one way. The placed axis is `turn_axis` where the caller turned
    /// the decided direction itself ([`Self::build`]), else the
    /// azimuthal frame's `w`.
    fn placed(
        motion: RigidMotion<T>,
        axis: &RevolveAxis<T>,
        dir: UnitVec3<T>,
        turn_axis: Option<UnitVec3<T>>,
    ) -> Self {
        let place = motion.to_affine();
        let dir_sk = Vec2::new(dir.get().x, dir.get().y);
        let origin3 = place.transform_point(Point3::new(axis.origin.x, axis.origin.y, T::zero()));
        // The placement turned onto the sketch radial `ê_r = (d.y,
        // 0 − d.x)` ([`radial_of`]'s spelling, over the authored axis) has
        // `u` the placed radial and `v` its left normal, the placed axis;
        // the azimuthal frame keeps `u`, takes `w` that axis and `v = −w`
        // of the plane, so `w = u × v` is the placed axis.
        let Some(azimuth) = motion
            .spun_toward(radial_of(axis.dir))
            .with_signed_axes((0, false), (2, true))
        else {
            unreachable!("u and w are two axes")
        };
        Self {
            origin_sk: axis.origin,
            dir_sk,
            place,
            motion,
            azimuth: geom::Frame::of_motion(&azimuth.with_origin(origin3)),
            origin3,
            axis: turn_axis.unwrap_or_else(|| azimuth.w()),
            reflected: false,
        }
    }
}

impl<T: Real> AxisFrame<T> {
    /// **This frame for a profile to its left**: a turn by θ about `d̂`
    /// is the turn by `−θ` about `−d̂`, so the builders read the profile
    /// at `r ≥ 0` about the reversed axis. The frame turned half a turn
    /// about the radial: `d̂`, the axis, `ê_r` and the azimuth's `u` and
    /// `w` negated, its `v` kept — exact negations, nothing decided.
    pub(crate) fn reflected(self) -> Self {
        let Some(azimuth) = self
            .azimuth
            .motion()
            .with_signed_axes((0, true), (1, false))
        else {
            unreachable!("u and v are two axes")
        };
        Self {
            dir_sk: -self.dir_sk,
            azimuth: geom::Frame::of_motion(&azimuth),
            axis: -self.axis,
            reflected: !self.reflected,
            ..self
        }
    }

    /// **The frame a wall surface is minted in**, a cone's apart
    /// ([`Self::opening`]): the azimuth about
    /// the AUTHORED axis, `w` the authored heading placed and `u` the
    /// seam radial towards the profile. The azimuth itself where the
    /// frame is not [`Self::reflected`]; run back (`v`, `w` reversed)
    /// where it is, so a wall's chart axis is the heading the caller
    /// wrote whichever side its profile lies on.
    pub(crate) fn chart(&self) -> geom::Frame<T> {
        if self.reflected {
            self.azimuth.reversed()
        } else {
            self.azimuth
        }
    }

    /// **The frame a cone wall is minted in**: [`Self::chart`]'s seam, and
    /// the axis along which the wall widens. A cone is the one half that
    /// its axis runs into from the apex (`docs/DESIGN.md` `[surfaces]`).
    pub(super) fn opening(&self, widens: bool) -> geom::Frame<T> {
        if widens || true {
            self.azimuth
        } else {
            self.azimuth.reversed()
        }
    }
}

/// The unit radial direction in sketch coordinates for a unit axis
/// direction `d̂`: `d̂` turned −90°, so `(ê_r, d̂)` is right-handed and
/// [`AxisFrame::r`] is the coordinate along it. The frame's one
/// spelling of `ê_r`.
fn radial_of<T: Real>(dir_sk: Vec2<T>) -> Vec2<T> {
    Vec2::new(dir_sk.y, T::zero() - dir_sk.x)
}

/// **Whether an arc holds a point of its carrier**, as a turn: the turn
/// from the arc's start `from` to the point `toward`, taken in the sense
/// `turn`, less the arc's `span`. `from` and `toward` are vectors about
/// the carrier's centre, of any length: a circle's in the sketch, an
/// ellipse's as phases, where the turn is the eccentric anomaly's.
/// Positive: the arc stops short of the point. Negative: its interior
/// passes the point. Zero: the point is its end (or its start, on a full
/// turn).
///
/// The turn is `δ = π + atan2(−y, −x)` in `(0, 2π]`, comparison-free:
/// `−y` is `0 − y`, never `−0`, so `atan2` stays in `(−π, π]` and a
/// start AT the point reads a whole turn. A full turn's span is `2π`,
/// so it holds every point of its carrier. The revolve's one reading of
/// arc membership: the interior check ([`classify_segment`]) and the
/// radial reach's interior extrema ([`RadialReach`]) both read it.
fn turn_past<T: Real>(from: Vec2<T>, toward: Vec2<T>, turn: ArcSweep, span: T) -> T {
    let along = match turn {
        ArcSweep::Cw => T::zero() - T::one(),
        ArcSweep::Ccw => T::one(),
    };
    let y = along * (from.x * toward.y - from.y * toward.x);
    let x = from.dot(toward);
    // atan2: past-at-real — arc_past's (0, τ] read at T: Real, where Azimuth::near (Decide) does
    // not apply
    let to_point = T::pi() + (T::zero() - y).atan2(T::zero() - x);
    to_point - span
}

/// **An ellipse's reach from its centre along the unit `along`**, as a
/// vector of phases: its point at phase `φ` stands `φ · reach` from the
/// centre along `along`, so the farthest is at the phase the vector
/// points to, by its length. A principal direction square to `along`
/// contributes nothing.
fn phase_reach<T: Real>(ellipse: Ellipse2<T>, along: Vec2<T>) -> Vec2<T> {
    let principal = ellipse.principal;
    Vec2::new(
        ellipse.semi_u * principal.get().dot(along),
        ellipse.semi_v * principal.quarter_turn().get().dot(along),
    )
}

impl<T: Real> AxisFrame<T> {
    /// **The placed axis line**: [`Self::origin3`] along the decided unit
    /// [`Self::axis`]. Read off the frame's two fields, so the direction
    /// is held once.
    pub(super) fn line3(&self) -> geom::Line<T> {
        geom::Line {
            origin: self.origin3,
            dir: self.axis,
        }
    }

    /// The unit radial direction `ê_r` in sketch coordinates.
    pub(super) fn e_r(&self) -> Vec2<T> {
        radial_of(self.dir_sk)
    }

    /// The sketch axis as a line.
    fn line_sk(&self) -> geom_core::Line2<T> {
        geom_core::Line2 {
            origin: self.origin_sk,
            dir: self.dir_sk,
        }
    }

    /// The signed radial coordinate of a sketch point (module docs):
    /// its [`geom_core::Line2::side`] off the axis, negated, positive
    /// to the axis's right.
    pub(super) fn r(&self, p: Point2<T>) -> T {
        T::zero() - self.line_sk().side(p)
    }

    /// The axial coordinate of a sketch point: its
    /// [`geom_core::Line2::height`] along the axis.
    pub(crate) fn axial(&self, p: Point2<T>) -> T {
        self.line_sk().height(p)
    }

    /// The placed axis point at a sketch point's axial coordinate —
    /// the axis foot, computed **on the axis line** (revolution-surface
    /// anchors and rim centers all come from here, so every anchor of
    /// one call shares the axis bitwise).
    pub(super) fn foot3(&self, p: Point2<T>) -> Point3<T> {
        self.foot3_at(self.axial(p))
    }

    /// The placed axis point at the axial coordinate `h`, computed on
    /// the axis line ([`Self::foot3`]).
    pub(super) fn foot3_at(&self, h: T) -> Point3<T> {
        let on_axis = self.origin_sk + self.dir_sk * h;
        self.place
            .transform_point(Point3::new(on_axis.x, on_axis.y, T::zero()))
    }

    /// A sketch point placed into 3-space.
    pub(super) fn world(&self, p: Point2<T>) -> Point3<T> {
        self.place.transform_point(Point3::new(p.x, p.y, T::zero()))
    }
}

/// **The profile's radial reach**: its greatest and least signed
/// radial coordinates, `hi` and `lo`, over every loop vertex and every
/// **arc-interior radial extremum**. Read once, against the authored
/// axis; [`Self::extent`] and [`Self::lies_left`] are its two readings.
///
/// On an arc's carrier, `r` is extremal at `c ± R·ê_r` (carrier angles
/// 0 and π of the radial direction), and on an ellipse's at two opposite
/// phases ([`phase_reach`]), so the arc's own extremes are its
/// ends or whichever of those two points lies on it. Membership is
/// [`turn_past`], the revolve's one reading of whether an arc holds a
/// point of its carrier (a full turn holds both), folded
/// **comparison-free**: the candidate enters as the arc's start value
/// moved by its distance from it, signed by the membership margin, so
/// an off-arc candidate moves the wrong way and never wins. A zero
/// margin means the extremum is an endpoint, already folded.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RadialReach<T> {
    hi: T,
    /// The least.
    pub(crate) lo: T,
}

impl<T: geom_core::SpanLocate> RadialReach<T> {
    /// The fold over `profile`, against `frame`.
    pub(super) fn of(profile: &ValidatedProfile<T>, frame: &AxisFrame<T>) -> Self {
        let segments = profile.loops().iter().flat_map(|lp| {
            lp.segments().iter().enumerate().map(|(j, s)| {
                let Ok(kind) = SweptKind::<T, SweptEllipse<T>>::of(s.kind, j);
                (s.start, kind)
            })
        });
        Self::over(segments, frame)
    }

    /// The fold over `segments`, each its start and its kind, against
    /// `frame`. An open chain's last end starts no segment, so the caller
    /// reads it.
    pub(crate) fn over<E: EllipseArm<T>>(
        segments: impl Iterator<Item = (Point2<T>, SweptKind<T, E>)>,
        frame: &AxisFrame<T>,
    ) -> Self {
        let e_r = frame.e_r();
        let mut reach: Option<Self> = None;
        for (start, kind) in segments {
            let at = frame.r(start);
            let Self { mut hi, mut lo } = reach.map_or(Self { hi: at, lo: at }, |r| Self {
                hi: r.hi.max(at),
                lo: r.lo.min(at),
            });
            // The candidate at radial coordinate `r`, met `past` the
            // arc's end, as its distance from the start's.
            let reached = |r: T, past: T| {
                // copysign-mint: asked — the radial extent takes the held side's sign
                (r - at).abs().copysign(T::zero() - past)
            };
            match kind {
                SweptKind::Line { .. } => {}
                SweptKind::Arc { arc, turn, .. } => {
                    let toward = |toward: Vec2<T>| {
                        let from = start - arc.centre;
                        reached(
                            frame.r(arc.centre + toward * arc.radius),
                            turn_past(from, toward, turn, arc.angle_swept(turn)),
                        )
                    };
                    hi = hi.max(at + toward(e_r));
                    lo = lo.min(at - toward(e_r * (T::zero() - T::one())));
                }
                SweptKind::Ellipse(arc) => {
                    let SweptEllipse {
                        ellipse,
                        turn,
                        phases: [from, _],
                    } = arc.get();
                    let out = phase_reach(ellipse, e_r);
                    let (rc, by) = (frame.r(ellipse.centre), out.norm());
                    let past =
                        |toward| turn_past(from.get(), toward, turn, ellipse.angle_swept(turn));
                    hi = hi.max(at + reached(rc + by, past(out)));
                    lo = lo.min(at - reached(rc - by, past(Vec2::zero() - out)));
                }
            }
            reach = Some(Self { hi, lo });
        }
        reach.unwrap_or(Self {
            hi: T::zero(),
            lo: T::zero(),
        })
    }

    /// The profile's maximum radial extent (meters), `max(hi, −lo)`:
    /// the named lever arm the angle predicates meter through (D4 ¶1).
    /// Never topology-determining — it only meters angle-sliver margins
    /// (`RevolveRead::Angle`, `RevolveRead::AngleHeadroom`), so it stays outside
    /// the `decide` funnel; deterministic per D9 (a pure fold, no
    /// branching on values). The same on either side of the axis.
    pub(super) fn extent(self) -> T {
        self.hi.max(T::zero() - self.lo)
    }
}

impl<T: Decide> RadialReach<T> {
    /// **Whether the profile lies to the axis's LEFT** (`r < 0`): the
    /// sign of `hi + lo`. A profile wholly on either side has
    /// `|hi + lo| ≥` [`Self::extent`], definite; one that reaches both
    /// sides is refused by [`classify_loop`] in whichever frame it is
    /// read, so an undecided side reads as not left and that
    /// classification names the crossing.
    pub(crate) fn lies_left(self, band: Band) -> bool {
        matches!(
            decide(
                RevolveRead::ProfileSide,
                Margin::of(self.hi + self.lo),
                band
            ),
            Ok(Sign::Negative)
        )
    }
}

/// A vertex's axis-contact class (swept order).
#[derive(Clone, Copy, Debug)]
pub(super) struct VertexClass<T: Real> {
    /// Definitely on the axis (pole/apex/shared-cap class).
    pub(super) pinned: bool,
    /// The raw radial coordinate (kept for carrier radii).
    pub(super) r: T,
    /// The radial coordinate as a cylinder wall's radius: the witness
    /// its classification minted where it decided `r` positive, or the
    /// verdict that pinned the vertex.
    pub(super) radius: Result<geom::Radius<T>, Decided>,
}

impl<T: Real> VertexClass<T> {
    /// **The radius of a latitude through this vertex**: its witness's
    /// size, where its classification decided its distance from the axis
    /// positive; `None` at a pinned vertex, which no latitude passes.
    pub(super) fn latitude(&self) -> Option<geom_core::Size<T>> {
        self.radius.ok().map(geom::Radius::size)
    }
}

/// [`RevolveError::WallInvariant`]'s premise for a latitude through a
/// vertex its loop's classes put off the axis.
pub(super) const LATITUDE_OFF_THE_AXIS: &str = "a latitude through a vertex the loop's \
     classes put off the axis, whose witness its classification minted";

/// A segment's wall class in swept order: `OnAxis` (no wall), or the
/// surface of revolution it sweeps as sketch-level data
/// ([`WallKind`], placed into 3-space by `surfaces::wall_surface`)
/// plus the wall face's orientation sense (M5 S11).
#[derive(Clone, Copy, Debug)]
pub(super) enum WallClass<T: Real> {
    /// A line segment on the axis: sweeps to nothing.
    OnAxis,
    /// An off-axis segment: sweeps this surface of revolution.
    Wall {
        /// The classified surface of revolution.
        kind: WallKind<T>,
        /// The wall face's orientation sense (`topo::Face::sense`,
        /// M5 S11): `false` iff the material lies AGAINST the placed
        /// surface's chart normal. Derived from the profile's stored
        /// winding structure in the meridian half-plane (material is
        /// left of the canonical traversal; the profile lives at
        /// r ≥ 0 — see `classify_segment`), never from sampled
        /// normals.
        sense: geom_brep::FaceSense,
    },
}

impl<T: Decide> WallClass<T> {
    /// **This class, of a wall that is one surface only where `zero`
    /// holds** ([`Decide::resting_on`]): every number of its surface but
    /// the axis, which is the revolve's whatever the wall is.
    pub(super) fn resting_on(self, zero: MarginDiag) -> Self {
        let Self::Wall { kind, sense } = self else {
            return self;
        };
        let kind = match kind {
            WallKind::Plane { level, outward } => WallKind::Plane {
                level: level.jointly(zero),
                outward,
            },
            WallKind::Cylinder { radius } => WallKind::Cylinder {
                radius: resting_on(&radius, zero),
            },
            WallKind::Cone {
                apex_axial,
                slope,
                widens,
            } => WallKind::Cone {
                apex_axial: apex_axial.resting_on(zero),
                slope: resting_on(&slope, zero),
                widens,
            },
            WallKind::Sphere { center_sk, radius } => WallKind::Sphere {
                center_sk: resting_on(&center_sk, zero),
                radius: resting_on(&radius, zero),
            },
            WallKind::Spheroid { center_sk, radii } => WallKind::Spheroid {
                center_sk: resting_on(&center_sk, zero),
                radii: resting_on(&radii, zero),
            },
            WallKind::Torus { center_sk, ring } => WallKind::Torus {
                center_sk: resting_on(&center_sk, zero),
                ring: resting_on(&ring, zero),
            },
            WallKind::Spindle { center_sk, sheet } => WallKind::Spindle {
                center_sk: resting_on(&center_sk, zero),
                sheet: resting_on(&sheet, zero),
            },
        };
        Self::Wall { kind, sense }
    }
}

impl<T: Real> WallClass<T> {
    /// The wall kind, if the segment sweeps one.
    pub(super) fn kind(&self) -> Option<&WallKind<T>> {
        match self {
            WallClass::OnAxis => None,
            WallClass::Wall { kind, .. } => Some(kind),
        }
    }
}

/// The classified surface-of-revolution catalog (ratified in M2-PLAN
/// PR 5): line ∥ axis ⇒ cylinder, line ⊥ axis ⇒ plane annulus,
/// oblique line ⇒ cone, arc centered on axis ⇒ sphere, ellipse arc
/// centered on axis with a principal direction along it ⇒ spheroid, arc
/// centered off axis ⇒ ring torus where its circle clears the axis and one
/// spindle sheet where it reaches it (`crates/topo/README.md`'s
/// structural conventions).
#[derive(Clone, Copy, Debug)]
pub(super) enum WallKind<T: Real> {
    /// Line ⊥ axis: a plane annulus/disc.
    Plane {
        /// The axial delta decided zero, which the surface's normal rests
        /// on ([`Decide::resting_on`]).
        level: MarginDiag,
        /// The swept chord runs away from the axis (its radial delta
        /// decided positive), so its start is the wall's inner circle.
        outward: bool,
    },
    /// Line ∥ axis: a cylinder.
    Cylinder {
        /// Radius = the start vertex's radial coordinate, decided
        /// positive where the vertex was classified, resting on the
        /// radial delta decided zero ([`Decide::resting_on`]): the end
        /// vertex's own is no part of it.
        radius: geom::Radius<T>,
    },
    /// Oblique line: a cone.
    Cone {
        /// The generator line's axis crossing, as its axial coordinate
        /// ([`AxisFrame::axial`]): the apex is on the axis by
        /// construction ([`AxisFrame::foot3_at`]).
        apex_axial: T,
        /// The generator's slope off the axis.
        slope: geom::ConeSlope<T>,
        /// The wall widens along the frame's heading ([`AxisFrame::axis`]),
        /// so it stands ahead of its apex there, and behind it where it
        /// narrows. By this the cone's axis runs from the apex into the wall.
        widens: bool,
    },
    /// Arc centered on the axis: a sphere (endpoints on the axis are
    /// poles), its centre and radius resting on the centre's radial
    /// coordinate decided zero ([`Decide::resting_on`]).
    Sphere {
        /// The carrier center (on the axis), sketch coordinates.
        center_sk: Point2<T>,
        /// The carrier radius, decided positive where the wall was
        /// classified.
        radius: geom::Radius<T>,
    },
    /// Ellipse arc centered on the axis with a principal direction along
    /// it: a spheroid (endpoints on the axis are poles). A form, whatever
    /// the radii's difference is.
    Spheroid {
        /// The carrier center (on the axis), sketch coordinates, resting
        /// on its radial coordinate decided zero ([`Decide::resting_on`]).
        center_sk: Point2<T>,
        /// The semi-axis across the axis and the one along it, resting on
        /// the principal direction's tilt off the axis decided zero, which
        /// is what makes them these two.
        radii: geom::SpheroidRadii<T>,
    },
    /// Arc centered off the axis on a circle clear of it: a ring torus.
    Torus {
        /// The carrier center, sketch coordinates.
        center_sk: Point2<T>,
        /// `R` = the center's radial coordinate over `r` = the carrier
        /// radius, decided a ring where the wall was classified.
        ring: geom::RingTorus<T>,
    },
    /// Arc centered off the axis on a circle that reaches it: one sheet
    /// of a spindle or horn torus.
    Spindle {
        /// The carrier center, sketch coordinates.
        center_sk: Point2<T>,
        /// Signed major radius `R`, the center's radial coordinate or the
        /// horn's `r`, which rests on the reach decided zero
        /// ([`Decide::resting_on`]), over `r` = the carrier radius, decided a sheet
        /// where the wall was classified.
        sheet: geom::SpindleSheet<T>,
    },
}

/// One loop's classification, parallel to its swept segments.
#[derive(Debug)]
pub(super) struct LoopClasses<T: Real> {
    /// Per swept vertex `j` (= segment `j`'s start).
    pub(super) verts: Vec<VertexClass<T>>,
    /// Per swept segment `j`.
    pub(super) walls: Vec<WallClass<T>>,
}

/// **The premise a vertex's radius stands on**, as the revolve names it
/// where the radius witness finds the distance no finite length: a
/// validated profile's coordinates square without leaving the format,
/// and the axis is finite, so a vertex's distance from it is finite.
const VERTEX_RADIUS_IS_A_LENGTH: &str = "a profile vertex's distance from the axis, decided \
     positive, was no finite length where its wall's radius is minted";

/// Classifies one swept loop: per-vertex radial classes, per-segment
/// wall classes, and the arc-interior half-plane checks (file docs).
/// Error indices are canonical (carried by the swept segments).
pub(super) fn classify_loop<T: Decide, E: EllipseArm<T>>(
    segs: &[SweptSeg<T, E>],
    frame: &AxisFrame<T>,
    loop_index: usize,
    reverse: bool,
    band: Band,
) -> Result<LoopClasses<T>, RevolveError> {
    let n = segs.len();
    let mut verts = Vec::with_capacity(n);
    for s in segs {
        let r = frame.r(s.a);
        // The vertex's class is the radius witness's mint, under the
        // vertex's own row: a radial coordinate decided positive is the
        // radius of the cylinder a line through it parallel to the axis
        // sweeps, and is decided once.
        let radius = match geom::Radius::of(
            r,
            geom_core::SizeRole::Computed,
            geom::RadiusMint::RevolveVertex,
            band,
        ) {
            Ok(radius) => Ok(radius),
            Err(geom::NotARadius::NotPositive(geom::RadiusNotPositive { verdict, .. })) => {
                match verdict {
                    Err(source) => {
                        return Err(RevolveError::SliverRadius {
                            loop_index,
                            vertex_index: s.canonical_vertex,
                            source,
                        });
                    }
                    Ok(decided) if decided.sign == Sign::Negative => {
                        return Err(RevolveError::VertexCrossesAxis {
                            loop_index,
                            vertex_index: s.canonical_vertex,
                        });
                    }
                    Ok(decided) => Err(decided),
                }
            }
            // A validated profile's coordinates square without leaving
            // the format (its length gates), and the axis is finite, so
            // a distance between them is a finite length.
            Err(geom::NotARadius::Unbounded(_)) => {
                return Err(RevolveError::WallInvariant {
                    loop_index,
                    segment_index: s.canonical_segment,
                    detail: VERTEX_RADIUS_IS_A_LENGTH,
                });
            }
        };
        verts.push(VertexClass {
            pinned: radius.is_err(),
            r,
            radius,
        });
    }
    let mut walls = Vec::with_capacity(n);
    for (j, s) in segs.iter().enumerate() {
        let (va, vb) = (&verts[j], &verts[(j + 1) % n]);
        walls.push(classify_segment(
            s, va, vb, frame, loop_index, reverse, band,
        )?);
    }
    Ok(LoopClasses { verts, walls })
}

/// Classifies one swept segment against the axis (file docs), and
/// derives its wall face's orientation sense (M5 S11).
///
/// **The sense derivation** (exact stored structure, never sampled
/// normals). Work in the meridian half-plane with frame coordinates
/// `(r, z)` — an orientation-preserving image of the sketch plane
/// (`ê_r = d̂ rotated −90°`, so `(ê_r, d̂)` is right-handed) with the
/// profile at `r ≥ 0`. The profile's canonical winding is
/// material-left (outers counterclockwise, holes clockwise), so the
/// material side of a wall segment is the LEFT of its canonical
/// traversal; the swept traversal (reversed for θ > 0) only relabels
/// the same stored signs, undone here via `reverse`. Every placed
/// revolution surface's chart normal points AWAY from the axis at
/// physical points (cylinder/cone: the outward radial family; sphere,
/// spheroid and torus: outward from the on-meridian center),
/// or along `+a₃` for plane annuli. `sense` is `true` iff the chart
/// normal points away from the material:
///
/// - **Cylinder & cone** (chart normal away from the axis,
///   ⊥ generator): material is at smaller radius exactly when the
///   canonical traversal climbs, so `sense = (canonical Δz > 0)` —
///   whichever way the cone's own axis runs (the normal's meridian
///   form is `(cos α, −w·sin α)`, `w` the axis's sign along `z`, and the
///   algebra collapses to the axial sign; the cylinder is the α → 0
///   case).
/// - **Plane annulus** (chart normal `+a₃`, i.e. `+z`): material is
///   above exactly when the canonical traversal runs outward, so
///   `sense = (canonical Δr < 0)` — negated in a reflected frame, whose
///   wall charts take the authored axis `−a₃` ([`AxisFrame::chart`]);
///   every other wall's chart normal points away from the axis in
///   either chart.
/// - **Sphere, spheroid & torus** (chart normal away from the
///   on-meridian carrier center): the sense is
///   [`crate::swept::centre_on_material_side`] of the canonical turn —
///   one body, shared with extrude's cylinder walls, which carries the
///   derivation and the `Zero` totality posture.
///
/// **What a closed form rests on**: a class taken on a Zero states a
/// surface the drawn segment sweeps only while that margin is zero, so
/// the numbers that are the surface's for that reason alone carry the
/// Zero ([`Decide::resting_on`]). A cylinder's axis is the revolve's
/// whatever the wall is, so only its radius does.
///
/// Unreachable `Zero` signs on the LINE arms (a degenerate segment
/// survives to here only as a kernel bug) keep the convex/outward arm,
/// `sense: true` — the `turn_axis` totality posture.
#[allow(clippy::too_many_arguments)] // classify_loop's, and a full revolve's pocket wire's.
pub(super) fn classify_segment<T: Decide, E: EllipseArm<T>>(
    s: &SweptSeg<T, E>,
    va: &VertexClass<T>,
    vb: &VertexClass<T>,
    frame: &AxisFrame<T>,
    loop_index: usize,
    reverse: bool,
    band: Band,
) -> Result<WallClass<T>, RevolveError> {
    let classify = |decision: ClearanceDecision, margin: Margin<T>| {
        decide_reported(decision, margin, band).map_err(|e| RevolveError::SliverAxisClearance {
            loop_index,
            segment_index: s.canonical_segment,
            decision: e.decision(),
            source: e.erased(),
        })
    };
    // An arc wall's sense (doc above), through the shared rule: the same
    // body extrude's cylinder walls read.
    let arc_sense = |turn: ArcSweep| {
        geom_brep::FaceSense::of_same_sense(crate::swept::centre_on_material_side(if reverse {
            turn.reversed()
        } else {
            turn
        }))
    };
    // A stored sign in the CANONICAL basis: the swept reversal negated
    // chord deltas and flipped turns, so `reverse` undoes it exactly.
    let canonical = |sign: Sign| if reverse { sign.flip() } else { sign };
    match s.kind.get() {
        SweptKind::Line { .. } => {
            if va.pinned && vb.pinned {
                return Ok(WallClass::OnAxis);
            }
            // Radial and axial deltas of the wall's two stored vertices
            // (meters), not the stride's: a collapsed run's stride holds
            // its first member's director and misses its stored last
            // vertex by up to the cosurface margin, and the wall of
            // revolution passes through both vertices.
            let dr = vb.r - va.r;
            let dz = frame.axial(s.b) - frame.axial(s.a);
            let sr = classify(ClearanceDecision::LineRadial, Margin::of(dr))?;
            let sz = classify(ClearanceDecision::LineAxial, Margin::of(dz))?;
            // Line walls' sense (doc above): cylinder and cone read
            // the canonical axial direction, the plane annulus the
            // canonical radial one.
            if matches!(sr.sign, Sign::Zero) {
                // A pinned start whose line runs parallel to the axis
                // (a band whose escalation edge lies within twice its
                // zero, which no run admits) has a radius the band read
                // zero.
                let radius = va.radius.map_err(|decided| RevolveError::WallRadius {
                    loop_index,
                    segment_index: s.canonical_segment,
                    refusal: geom::RadiusRefusal::Band(
                        geom_core::k_stats::gate_rejection(
                            geom::RadiusMint::RevolveVertex,
                            decided,
                            band,
                            geom_core::SizedPass::Positive,
                        )
                        .erased(),
                    ),
                })?;
                // The axis is the revolve's whatever the wall is; its one
                // radius is the Zero's.
                return Ok(WallClass::Wall {
                    kind: WallKind::Cylinder {
                        radius: resting_on(&radius, sr.margin),
                    },
                    sense: geom_brep::FaceSense::of_same_sense(!matches!(
                        canonical(sz.sign),
                        Sign::Negative
                    )),
                });
            }
            if matches!(sz.sign, Sign::Zero) {
                return Ok(WallClass::Wall {
                    kind: WallKind::Plane {
                        level: sz.margin,
                        outward: matches!(sr.sign, Sign::Positive),
                    },
                    // The chart's normal is the AUTHORED axis
                    // ([`AxisFrame::chart`]), against this frame's
                    // where it is reflected.
                    sense: geom_brep::FaceSense::of_same_sense(
                        !matches!(canonical(sr.sign), Sign::Positive) != frame.reflected,
                    ),
                });
            }
            // Oblique: the generator crosses the axis at the affine
            // zero of r along the line (r is linear on a line), that
            // fraction of the way between its two stored vertices: its
            // height is read off the same vertices as `dr`, `dz` and the
            // slope, and it stands on the axis.
            let sstar = (T::zero() - va.r) / dr;
            let apex_axial = frame.axial(s.a) + dz * sstar;
            let slope = geom::ConeSlope::new(dr.abs() / dz.abs()).map_err(|refusal| {
                RevolveError::WallSlope {
                    loop_index,
                    segment_index: s.canonical_segment,
                    refusal,
                }
            })?;
            Ok(WallClass::Wall {
                kind: WallKind::Cone {
                    apex_axial,
                    slope,
                    widens: sr.sign == sz.sign,
                },
                sense: geom_brep::FaceSense::of_same_sense(!matches!(
                    canonical(sz.sign),
                    Sign::Negative
                )),
            })
        }
        SweptKind::Arc { arc, turn, .. } => {
            let Arc2 { centre, radius, .. } = arc;
            let sense = arc_sense(turn);
            let rc = frame.r(centre);
            // The arc's interior against the axis: whether it reaches
            // `m = c − r·ê_r`, its circle's point of least radius
            // ([`turn_past`] toward `−ê_r`, metered at the radius). Its
            // endpoints are at r ≥ 0, so an arc that dips across the
            // axis holds `m`, and one that stops short of `m` stays at
            // r ≥ 0. Zero is `m` at an end of the arc.
            let interior = || {
                let margin = Margin::metered(
                    turn_past(
                        s.a - centre,
                        Vec2::zero() - frame.e_r(),
                        turn,
                        arc.angle_swept(turn),
                    ),
                    InfSpeed::new(radius),
                );
                classify(ClearanceDecision::ArcInterior, margin).map(|d| d.sign)
            };
            let crosses = || RevolveError::ArcCrossesAxis {
                loop_index,
                segment_index: s.canonical_segment,
            };
            let on_axis = classify(ClearanceDecision::ArcCenter, Margin::of(rc))?;
            if matches!(on_axis.sign, Sign::Zero) {
                // A sphere's `m` is at r = −radius, never an end.
                if !matches!(interior()?, Sign::Positive) {
                    return Err(crosses());
                }
                let radius =
                    geom::Radius::new(radius, band).map_err(|_| RevolveError::WallInvariant {
                        loop_index,
                        segment_index: s.canonical_segment,
                        detail: crate::swept::ARC_RADIUS_PAST_THE_BAND,
                    })?;
                return Ok(WallClass::Wall {
                    kind: WallKind::Sphere {
                        // The radius is the arc's whatever the wall is.
                        center_sk: resting_on(&centre, on_axis.margin),
                        radius,
                    },
                    sense,
                });
            }
            // Off the axis, the circle's reach picks the kind: a
            // circle clear of the axis sweeps a ring torus, one that
            // reaches it (a horn at zero) one sheet of a spindle torus,
            // the side of the axis the arc lies on, with `R = rc`.
            let reach = classify(ClearanceDecision::ArcReach, Margin::of(rc - radius))?;
            if matches!(reach.sign, Sign::Positive) {
                let ring = geom::RingTorus::new(rc, radius, band).map_err(|_| {
                    RevolveError::WallInvariant {
                        loop_index,
                        segment_index: s.canonical_segment,
                        detail: crate::swept::ARC_RING_PAST_THE_BAND,
                    }
                })?;
                return Ok(WallClass::Wall {
                    kind: WallKind::Torus {
                        center_sk: centre,
                        ring,
                    },
                    sense,
                });
            }
            // The interior first (the arc rule): an arc that passes `m`
            // crosses the axis whatever its ends. `m` at an end is a
            // horn's cusp, which only an end on the axis reaches. Every
            // point the circle shares with the axis is an apex of the
            // sheet, a vertex in the pole form; one the loop touches
            // outside an on-axis run is the full revolve's pinch.
            let interior = interior()?;
            if matches!(interior, Sign::Negative) {
                return Err(crosses());
            }
            if matches!(interior, Sign::Zero) && !(va.pinned || vb.pinned) {
                return Err(crosses());
            }
            let major = sheet_major(
                s,
                (va, vb),
                frame,
                (rc, radius),
                reach,
                loop_index,
                &classify,
            )?;
            // `m` at both ends: the arc runs from the horn's cusp round
            // to it again, so its face reaches the cusp from both sides
            // and pinches there, however far it is revolved.
            if matches!(interior, Sign::Zero) && va.pinned && vb.pinned {
                return Err(RevolveError::NonManifoldAxisContact {
                    loop_index,
                    vertex_index: s.canonical_vertex,
                });
            }
            let sheet = geom::SpindleSheet::new(major, radius, band).map_err(|_| {
                RevolveError::WallInvariant {
                    loop_index,
                    segment_index: s.canonical_segment,
                    detail: crate::swept::ARC_SHEET_PAST_THE_BAND,
                }
            })?;
            Ok(WallClass::Wall {
                kind: WallKind::Spindle {
                    center_sk: centre,
                    sheet,
                },
                sense,
            })
        }
        SweptKind::Ellipse(arc) => {
            let arc = arc.get();
            let kind = spheroid(
                arc,
                frame,
                (loop_index, s.canonical_segment),
                band,
                &classify,
            )?;
            Ok(WallClass::Wall {
                kind,
                sense: arc_sense(arc.turn),
            })
        }
    }
}

/// **The spheroid an ellipse arc sweeps**, `at` its loop and segment:
/// centred on the axis with a principal direction along it, and short of
/// the ellipse's point of least radius.
///
/// The wall stands on the axis, turned to the nearer principal direction,
/// so it is the arc's own once the centre's distance and the tilt's
/// displacement are zero TOGETHER: the second verdict reads their sum,
/// and two readings each inside the band do not put the wall past it. An
/// ellipse turned by φ about its centre moves by at most
/// `φ·|semi_u − semi_v|`, its support function's steepest slope, so a
/// nearly round arc may stand well askew.
///
/// The displacement is the nearer direction's, whichever of the two names
/// the ellipse, so one ellipse has one verdict and one wall in either
/// spelling. Which is nearer is a verdict of its own, which only an arc as
/// near half a right angle to both as the band can leave open, and one
/// that near reads zero above only where its semi-axes differ by less
/// than twice the band's zero. At zero either direction serves.
///
/// # Errors
///
/// [`RevolveError::ArcCrossesAxis`] for an arc that certainly passes the
/// axis, wherever its centre is; [`RevolveError::EllipseUnbuilt`] for one
/// that does not and sweeps no spheroid; the verdicts' escalations.
fn spheroid<T: Decide>(
    SweptEllipse {
        ellipse,
        turn,
        phases: [start, _],
    }: SweptEllipse<T>,
    frame: &AxisFrame<T>,
    (loop_index, segment_index): (usize, usize),
    band: Band,
    classify: &impl Fn(ClearanceDecision, Margin<T>) -> Result<Decided, RevolveError>,
) -> Result<WallKind<T>, RevolveError> {
    let crosses = RevolveError::ArcCrossesAxis {
        loop_index,
        segment_index,
    };
    let rc = frame.r(ellipse.centre);
    let out = phase_reach(ellipse, frame.e_r());
    // Whether the arc stops short of its ellipse's point of least radius,
    // the anomaly metered at the lesser semi-axis, its least speed.
    let interior = Margin::metered(
        turn_past(
            start.get(),
            Vec2::zero() - out,
            turn,
            ellipse.angle_swept(turn),
        ),
        InfSpeed::new(ellipse.semi_min()),
    );
    // Both of its ends are at r ≥ 0, so an arc whose wall is unbuilt
    // crosses the axis where it passes a point of least radius beyond it.
    // Undecided, the arc is refused as unbuilt, which it is.
    let refused = |off: EllipseOffAxis| {
        let unbuilt = RevolveError::EllipseUnbuilt {
            loop_index,
            segment_index,
            off,
        };
        let beyond = |decision: ClearanceDecision, margin| {
            decide(decision, margin, band)
                .map(|sign| sign == Sign::Negative)
                .map_err(|_| unbuilt.clone())
        };
        if beyond(ClearanceDecision::ArcReach, Margin::of(rc - out.norm()))?
            && beyond(ClearanceDecision::ArcInterior, interior)?
        {
            Err(crosses.clone())
        } else {
            Err(unbuilt)
        }
    };
    let on_axis = classify(ClearanceDecision::ArcCenter, Margin::of(rc))?;
    if !matches!(on_axis.sign, Sign::Zero) {
        return refused(EllipseOffAxis::Centre);
    }
    let apart = (ellipse.semi_u - ellipse.semi_v).abs();
    // The sines of the angles from the axis to the ellipse's two axes.
    let sine = |direction: UnitVec2<T>| direction.get().perp_dot(frame.dir_sk).abs();
    let named = sine(ellipse.principal);
    let other = sine(ellipse.principal.quarter_turn());
    let Some(off) = classify(
        ClearanceDecision::EllipsePrincipal,
        Margin::of(rc.abs() + named.min(other) * apart),
    )?
    .at_zero() else {
        return refused(EllipseOffAxis::Principal);
    };
    // Read last: an arc that sweeps no spheroid never has it asked.
    let nearer = classify(
        ClearanceDecision::NearerPrincipal,
        Margin::of((other - named) * ellipse.semi_max()),
    )?;
    let (equatorial, polar) = match nearer.sign {
        Sign::Positive | Sign::Zero => (ellipse.semi_v, ellipse.semi_u),
        Sign::Negative => (ellipse.semi_u, ellipse.semi_v),
    };
    // The point of least radius is at r = −equatorial, never an end.
    if !matches!(
        classify(ClearanceDecision::ArcInterior, interior)?.sign,
        Sign::Positive
    ) {
        return Err(crosses);
    }
    let radii = geom::SpheroidRadii::new(equatorial, polar, band).map_err(|_| {
        RevolveError::WallInvariant {
            loop_index,
            segment_index,
            detail: crate::swept::ELLIPSE_RADII_PAST_THE_BAND,
        }
    })?;
    Ok(WallKind::Spheroid {
        center_sk: resting_on(&ellipse.centre, on_axis.margin),
        radii: resting_on(&radii, off),
    })
}

/// **The sheet's major radius, read where the arc ends on the axis.**
/// The circle meets the axis at the sheet's apexes, `±√(r² − R²)` along
/// it from the centre's foot, so an end on the axis is an apex. A reach
/// decided zero has two readings: the horn (`R = r`), whose one cusp is
/// the centre's foot, and the drawn circle (`R = rc`). Their apexes part
/// by `√(2r·|rc − r|)` along the axis, far more than `|rc − r|`, so the
/// band asks which reading holds every end on the axis at an apex
/// (`ClearanceDecision::ApexEnd`), not the reach:
/// - the horn first: where it holds, the drawn apexes, if any, are
///   within the band of its cusp and of each other, and a sheet whose
///   two apexes the band cannot part is the horn (the needle, a circle a
///   hair off tangency drawn to its foot);
/// - then the drawn circle, the one reading a clear reach has (an apple
///   near the horn drawn to where it crosses the axis is its own sheet);
/// - an end neither holds lies on the stretch where a circle near
///   tangency runs within the band of the axis: `ApexEndOffSheet`.
///
/// The horn rests on the reach's Zero alone: `axis_arc_apex_end` chooses
/// between the two readings, which are one where the reach is an
/// identity, and refuses where it holds neither.
///
/// With no end on the axis the drawn circle stands. The horn moves the
/// circle by `|rc − r|` everywhere, inside the band the reach was
/// decided zero in, so its volume and area move by at most that times
/// the area and the length of the meridian.
fn sheet_major<T: Decide, E: EllipseArm<T>>(
    s: &SweptSeg<T, E>,
    (va, vb): (&VertexClass<T>, &VertexClass<T>),
    frame: &AxisFrame<T>,
    (rc, radius): (T, T),
    reach: Decided,
    loop_index: usize,
    classify: &impl Fn(ClearanceDecision, Margin<T>) -> Result<Decided, RevolveError>,
) -> Result<T, RevolveError> {
    let SweptKind::Arc { arc, .. } = s.kind.get() else {
        unreachable!("sheet_major: only an arc sweeps a sheet")
    };
    let foot = frame.axial(arc.centre);
    let ends: Vec<T> = [(va, s.a), (vb, s.b)]
        .into_iter()
        .filter(|(v, _)| v.pinned)
        .map(|(_, p)| (frame.axial(p) - foot).abs())
        .collect();
    if ends.is_empty() {
        return Ok(rc);
    }
    // The farthest end from its nearest apex on the reading.
    let off = |major: T| {
        let height = geom::sheet_apex(major, radius).height;
        ends.iter()
            .map(|&a| (a - height).abs())
            .fold(T::zero(), |m, d| m.max(d))
    };
    let holds = |major: T| {
        classify(ClearanceDecision::ApexEnd, Margin::of(off(major))).map(|d| d.sign == Sign::Zero)
    };
    if reach.sign == Sign::Zero && holds(radius)? {
        return Ok(radius.resting_on(reach.margin));
    }
    if holds(rc)? {
        return Ok(rc);
    }
    Err(RevolveError::ApexEndOffSheet {
        loop_index,
        segment_index: s.canonical_segment,
    })
}

/// One of a full revolve's axis-contact runs: a maximal cyclic run of
/// on-axis segments, in **swept** indices.
#[derive(Clone, Copy, Debug)]
pub(super) struct AxisRun {
    /// First on-axis segment of the run (swept index).
    pub(super) start: usize,
    /// Number of consecutive on-axis segments.
    pub(super) len: usize,
}

/// Analyzes a full revolve's axis contact (module docs): every maximal
/// cyclic run of on-axis segments, in swept order of their first
/// segment — none for the lamina case, one or more for the wire case —
/// provided their closures account for every pinned vertex; an
/// isolated pinned vertex is a typed error.
pub(super) fn analyze_contact<T: Real>(
    segs: &[SweptSeg<T>],
    classes: &LoopClasses<T>,
    loop_index: usize,
) -> Result<Vec<AxisRun>, RevolveError> {
    let n = segs.len();
    let on_axis: Vec<bool> = classes
        .walls
        .iter()
        .map(|w| matches!(w, WallClass::OnAxis))
        .collect();
    if on_axis.iter().all(|&b| b) {
        // Every segment on-axis: a degenerate profile the validator
        // cannot produce (a loop needs area); surfaced as non-manifold
        // contact rather than trusted.
        return Err(RevolveError::NonManifoldAxisContact {
            loop_index,
            vertex_index: segs[0].canonical_vertex,
        });
    }
    // A run starts at an on-axis segment whose predecessor is off-axis.
    let runs: Vec<AxisRun> = (0..n)
        .filter(|&j| on_axis[j] && !on_axis[(j + n - 1) % n])
        .map(|start| AxisRun {
            start,
            len: (0..n).take_while(|k| on_axis[(start + k) % n]).count(),
        })
        .collect();
    // Every pinned vertex must lie in some run's closed vertex range
    // (run start vertex … run end vertex); an isolated pinned vertex
    // revolves to a non-manifold point (module docs).
    for (j, v) in classes.verts.iter().enumerate() {
        if !v.pinned {
            continue;
        }
        let allowed = runs
            .iter()
            .any(|r| (0..=r.len).any(|k| (r.start + k) % n == j));
        if !allowed {
            return Err(RevolveError::NonManifoldAxisContact {
                loop_index,
                vertex_index: segs[j].canonical_vertex,
            });
        }
    }
    Ok(runs)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::Tol;

    use profile::{Profile, SketchPlane, test_support::bulge_loop};

    use super::*;

    /// Circular-segment profile on the carrier centered at (2, 0) with
    /// radius 1: an arc from carrier angle `phi_a` counterclockwise to
    /// `phi_b`, closed by its chord. Axis = the sketch y-axis, so
    /// `r(p) = p.x`.
    fn segment_profile(phi_a: f64, phi_b: f64) -> ValidatedProfile<f64> {
        let (cx, r) = (2.0, 1.0);
        let at = |phi: f64| Point2::new(cx + r * phi.cos(), r * phi.sin());
        let span = phi_b - phi_a; // counterclockwise, radians
        let lp = bulge_loop(vec![(at(phi_a), (span / 4.0).tan()), (at(phi_b), 0.0)]);
        Profile::new(SketchPlane::xy(), vec![lp])
            .validate(Tol::witness())
            .unwrap()
    }

    fn frame_y(vp: &ValidatedProfile<f64>) -> AxisFrame<f64> {
        let axis = RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        };
        AxisFrame::build(*vp.plane(), &axis, Band::linear(Tol::witness()).unwrap()).unwrap()
    }

    /// NIT-1 regression: an arc from −90° to 130° contains the carrier
    /// angle-0 point (3, 0) — the interior radial maximum, r = 3 —
    /// which is neither an endpoint (r = 2, ≈1.357) nor the apex (at
    /// 20°, r = 2 + cos 20° ≈ 2.9397). The fold must report 3.
    #[test]
    fn radial_extent_sees_arc_interior_maximum() {
        let vp = segment_profile(-90f64.to_radians(), 130f64.to_radians());
        let ext = RadialReach::of(&vp, &frame_y(&vp)).extent();
        assert!((ext - 3.0).abs() < 1e-9, "extent {ext}, want 3.0");
    }

    /// The membership gate: an arc from 30° to 150° does NOT contain
    /// either carrier radial extremum (3, 0) or (1, 0); the fold stays
    /// at the true maximum — the 30° endpoint, r = 2 + cos 30°.
    #[test]
    fn radial_extent_gates_off_arc_extremum() {
        let vp = segment_profile(30f64.to_radians(), 150f64.to_radians());
        let ext = RadialReach::of(&vp, &frame_y(&vp)).extent();
        let want = 2.0 + 30f64.to_radians().cos();
        assert!((ext - want).abs() < 1e-9, "extent {ext}, want {want}");
    }
}
