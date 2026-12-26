//! **A path sweep's turn leg** (`crate::path_sweep`): a partial revolve
//! of the profile, standing at a station of the path, about an axis in
//! the station's plane. It is classified as [`super::revolve`]'s partial
//! turn is — the axis, the side the profile lies on, the angle, every
//! vertex and segment against the axis — and its struts and walls are
//! the partial build's ([`super::partial::mint_loop`]), swept from the
//! ring the previous leg left rather than from a lamina.

use geom_core::decision::Escalation;
use geom_core::scalar_map::resting_on;
use geom_core::{
    ArcSweep, Band, Decide, Indeterminate, Margin, MarginDiag, Point3, RigidMotion, Sign, Tol,
};
use profile::ValidatedProfile;
use topo::Body;

use super::axis::{AxisFrame, RadialReach, WallClass, WallKind, classify_loop};
pub(crate) use super::partial::join_refused;
use super::partial::{Minted, mint_loop};
use super::runs::{Collapsed, collapse_runs};
use super::{RevolveAxis, RevolveError, held_segments, partial_angle_reverses};
use crate::swept::Placing;

/// A turn leg, classified and ready to sweep (module docs).
pub(crate) struct TurnLeg<T: geom_core::Real> {
    frame: AxisFrame<T>,
    cols: Vec<Collapsed<T>>,
    theta: T,
    far: Placing<T>,
    backward: bool,
    /// The profile's widest radius about the axis, the lever its angle
    /// and its axis are read at.
    r_max: T,
    /// The profile's least and greatest axial coordinates along the
    /// axis, from its origin: where along the axis the section stands.
    axial: (T, T),
}

geom_core::decisions! {
    /// How one turn of a path sweep stands to the next.
    pub enum PathTurnRead {
        /// The two turns' axes are parallel, as a planar path's are.
        Planar,
        /// The two turns share one axis.
        Coaxial,
    }
}

/// **A turn's axis direction and the lever it is read at**, kept from
/// the chain's first turn so every later turn is read against it
/// ([`Heading::parallel`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Heading<T: geom_core::Real> {
    dir: geom_core::Vec2<T>,
    lever: T,
}

impl<T: Decide> Heading<T> {
    /// **Whether `next` turns about an axis parallel to this one**, as a
    /// planar path's turns all do: the sine between the two directions,
    /// read at the section's whole reach about and along the first
    /// turn's axis, decided zero (`PathTurnRead::Planar`).
    ///
    /// # Errors
    ///
    /// The decision's escalation, in band.
    pub(crate) fn parallel(self, next: &TurnLeg<T>, band: Band) -> Result<bool, Indeterminate> {
        let sine = self.dir.perp_dot(next.frame.dir_sk).abs();
        let decided =
            crate::swept::decide(PathTurnRead::Planar, Margin::of(sine * self.lever), band)
                .map_err(Escalation::erased)?;
        Ok(decided == Sign::Zero)
    }
}

impl<T: Decide + topo::AtRestPolicy> TurnLeg<T> {
    /// The turn by the signed `angle` about `axis`, in the section's own
    /// coordinates, of `profile` standing at `station`. Every loop is
    /// read forward, as a sweep along the station's normal reads it.
    ///
    /// # Errors
    ///
    /// The partial revolve's refusals of its axis, its angle, and of a
    /// profile the axis crosses ([`RevolveError::VertexCrossesAxis`],
    /// [`RevolveError::ArcCrossesAxis`], [`RevolveError::SliverRadius`]
    /// and the rest of [`classify_loop`]'s).
    pub(crate) fn new(
        profile: &ValidatedProfile<T>,
        station: RigidMotion<T>,
        axis: &RevolveAxis<T>,
        angle: T,
        band: Band,
    ) -> Result<Self, RevolveError> {
        let authored = AxisFrame::build_on(station, axis, band)?;
        let reach = RadialReach::of(profile, &authored);
        let (frame, theta) = if reach.lies_left(band) {
            (authored.reflected(), T::zero() - angle)
        } else {
            (authored, angle)
        };
        let r_max = reach.extent();
        let axial = axial_reach(profile, &frame);
        let reverse = partial_angle_reverses(theta, r_max, band)?;
        let mut cols = Vec::with_capacity(profile.loops().len());
        for (li, lp) in profile.loops().iter().enumerate() {
            let segs = held_segments(lp, false);
            let cls = classify_loop(&segs, &frame, li, false, band)?;
            cols.push(collapse_runs(&segs, &cls, li, band)?);
        }
        let far = Placing::turned(frame.motion, frame.origin3, frame.axis, theta)
            .map_err(RevolveError::Turn)?;
        Ok(Self {
            frame,
            cols,
            theta,
            far,
            backward: reverse,
            r_max,
            axial,
        })
    }

    /// This turn's axis direction and the section's whole reach about
    /// and along it, for the planarity of the turns after it.
    pub(crate) fn heading(&self) -> Heading<T> {
        let (lo, hi) = self.axial;
        Heading {
            dir: self.frame.dir_sk,
            lever: self.r_max + lo.abs() + hi.abs(),
        }
    }

    /// **Whether `next`, the turn after this one, turns about the same
    /// axis line**: `next`'s axis read off this one at both ends of the
    /// section's reach along this axis, where the turns carry it, plus
    /// the sine between the two directions read at the profile's widest
    /// radius about this axis, together decided zero
    /// (`PathTurnRead::Coaxial`). The answer is that Zero, `None` where
    /// the axes are two. The distance between two lines is linear along
    /// either, so the two ends bound it over the whole section; an axis
    /// point authored far from the section levers its
    /// tilt over that distance, not at the point. The section
    /// coordinates of a turn's axis are the same at both its ends, since
    /// the turn fixes its axis and carries the section, so the two axes
    /// are read where the legs were written.
    ///
    /// # Errors
    ///
    /// The decision's escalation, in band.
    pub(crate) fn coaxial(
        &self,
        next: &Self,
        band: Band,
    ) -> Result<Option<MarginDiag>, Indeterminate> {
        let (a, b) = (&self.frame, &next.frame);
        let (lo, hi) = self.axial;
        let off = b.r(a.origin_sk + a.dir_sk * lo).abs() + b.r(a.origin_sk + a.dir_sk * hi).abs();
        let tilt = a.dir_sk.perp_dot(b.dir_sk).abs() * self.r_max;
        crate::swept::decide_reported(PathTurnRead::Coaxial, Margin::of(off + tilt), band)
            .map(|decided| decided.at_zero())
            .map_err(Escalation::erased)
    }

    /// **This turn continued by `next`**, which turns about the same axis
    /// ([`Self::coaxial`]) the same way, both carrying the profile
    /// forward: one turn by the two angles summed, about this one's axis
    /// as it built (the profile at `r ≥ 0` of it), from this one's
    /// station. `next`'s walls are read about this one's axis only where
    /// `coaxial` is Zero, so the axis rests on it.
    ///
    /// # Errors
    ///
    /// [`Self::new`]'s, of the summed turn: a sum that reaches a whole
    /// turn refuses as [`RevolveError::FullRangeAngle`].
    pub(crate) fn continued(
        &self,
        next: &Self,
        coaxial: MarginDiag,
        profile: &ValidatedProfile<T>,
        band: Band,
    ) -> Result<Self, RevolveError> {
        let axis = RevolveAxis {
            origin: resting_on(&self.frame.origin_sk, coaxial),
            dir: resting_on(&self.frame.dir_sk, coaxial),
        };
        Self::new(
            profile,
            self.frame.motion,
            &axis,
            self.theta + next.theta,
            band,
        )
    }

    /// Whether the turn carries the profile against its station's normal:
    /// for a positive angle in the frame it builds in, toward `−n`
    /// (`super`'s winding convention), which is the reversed traversal.
    pub(crate) fn backward(&self) -> bool {
        self.backward
    }

    /// The station the leg ends at: its own turned.
    pub(crate) fn far(&self) -> RigidMotion<T> {
        self.far.frame()
    }

    /// The first vertex the axis passes through, as `(loop, canonical
    /// vertex)`: the rotation fixes it, so it has no strut.
    pub(crate) fn pinned(&self) -> Option<(usize, usize)> {
        self.cols.iter().enumerate().find_map(|(li, col)| {
            col.cls
                .verts
                .iter()
                .position(|v| v.pinned)
                .map(|j| (li, col.segs[j].canonical_vertex))
        })
    }

    /// Per collapsed segment of loop `li`, the canonical segments its run
    /// holds.
    pub(crate) fn members(&self, li: usize) -> &[Vec<usize>] {
        &self.cols[li].members
    }

    /// Whether collapsed segment `j` of loop `li` sweeps a plane annulus:
    /// a line perpendicular to the axis.
    pub(crate) fn plane_wall(&self, li: usize, j: usize) -> bool {
        matches!(
            self.cols[li].cls.walls[j],
            WallClass::Wall {
                kind: WallKind::Plane { .. },
                ..
            }
        )
    }

    /// The leg's far vertex for each collapsed segment of loop `li`: its
    /// start turned.
    pub(crate) fn far_points(&self, li: usize) -> Vec<Point3<T>> {
        self.cols[li]
            .segs
            .iter()
            .map(|s| self.far.point(s.a))
            .collect()
    }

    /// The leg's struts over loop `li` from its ring `hes`, and its walls
    /// where `walled` ([`mint_loop`]), the latitudes' θ-signed axis that
    /// of a forward turn.
    ///
    /// # Errors
    ///
    /// [`mint_loop`]'s.
    pub(crate) fn mint(
        &self,
        body: &mut Body<T>,
        li: usize,
        hes: &[topo::HalfEdgeKey],
        rq: &[Point3<T>],
        tol: Tol,
        walled: impl Fn(usize) -> bool,
    ) -> Result<Minted, RevolveError> {
        mint_loop(
            body,
            &self.cols[li],
            hes,
            (rq, crate::swept::Far::Placed),
            &self.frame,
            self.theta,
            ArcSweep::Cw,
            self.far,
            tol,
            walled,
        )
    }
}

/// **The section's least and greatest axial coordinates** along
/// `frame`'s axis: every segment's start, and an arc's whole circle
/// (its centre's coordinate, widened by its radius) or whole ellipse,
/// which bounds the arc whichever way it turns.
fn axial_reach<T: Decide>(profile: &ValidatedProfile<T>, frame: &AxisFrame<T>) -> (T, T) {
    let mut reach: Option<(T, T)> = None;
    for lp in profile.loops() {
        for s in lp.segments() {
            let at = frame.axial(s.start);
            let (mut lo, mut hi) = reach.map_or((at, at), |(lo, hi)| (lo.min(at), hi.max(at)));
            match s.kind {
                profile::SegmentKind::Line { .. } => {}
                profile::SegmentKind::Arc { arc, .. } => {
                    let c = frame.axial(arc.centre);
                    lo = lo.min(c - arc.radius);
                    hi = hi.max(c + arc.radius);
                }
                profile::SegmentKind::Ellipse {
                    ellipse,
                    turn,
                    phases,
                } => {
                    let c = frame.axial(ellipse.centre);
                    let arc = crate::swept::SweptEllipse {
                        ellipse,
                        turn,
                        phases,
                    };
                    let (most, _) = arc.reach_along(frame.dir_sk);
                    lo = lo.min(c - most);
                    hi = hi.max(c + most);
                }
            }
            reach = Some((lo, hi));
        }
    }
    reach.unwrap_or((T::zero(), T::zero()))
}
