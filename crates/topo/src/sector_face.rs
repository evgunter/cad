//! The vertex-neighborhood **sector face**: which face a sector belongs
//! to, and that face's outward normal at the base vertex — one
//! implementation, shared by the two lanes that ask this question.
//!
//! # What the question is
//!
//! Both the splitting lane (`splitting::neighborhood`) and the boolean
//! lane (`crate::boolean::sectors`) walk a vertex orbit and, for the
//! sector CW-after orbit half-edge `he`, must resolve two things before
//! any predicate can run:
//!
//! 1. **Whose corner is this?** The sector after `he` is the corner of
//!    `face(loop(mate(he)))` — the traversal is the same on both sides,
//!    and its derivation lives in `splitting::neighborhood`'s module
//!    docs, which own it.
//! 2. **Which way is out, HERE?** Sector predicates meter against the
//!    face's outward normal **at the base vertex**, which for a charted
//!    face is a local quantity: a plane hands back its stored normal, a
//!    cylinder its chart-outward radial at the vertex point, an elliptic
//!    cylinder its implicit gradient there, a sphere
//!    the radial from its centre, a torus the offset from the vertex's
//!    foot on its core circle, a cone its chart normal off the
//!    generator through the vertex, a spline face its chart's
//!    `S_u × S_v` at the vertex's chart parameters. A cone has no
//!    tangent plane at its apex, and is read there as its circle of
//!    rulings ([`VertexFace::Apex`]), each with its own normal: a
//!    reader takes the normal along the ruling it means
//!    ([`ConeApex::normal_along`]), and none is NaN.
//!
//! **Every arm folds in the face's `sense` bit** (S10) by minting an
//! [`OutwardNormal`]: each reads a CHART normal and returns it as the
//! face's OUTWARD normal, and the chart is the only encoding of
//! orientation the face has. This function is therefore the chokepoint
//! for both vertex-neighborhood lanes: everything downstream —
//! `splitting::rules::apply_rule_a`'s `geom_brep::EntersRead::Enters` call, the
//! boolean's `within` / `side_code` / `sector_overlap` / `germ_dir` /
//! `pierce_germ_dir`, and the sector-shape rungs on both sides — is
//! sense-invariant GIVEN this value and must NOT multiply again. Those
//! sites pair the normal with the STORED orbit order, which `revert`
//! reverses in the same breath as the sense bit, so a second
//! sense fold would cancel this one.
//!
//! A carrier a caller has no arm for is reported as a [`SectorCarrier`]
//! and refused by that caller.
//!
//! Its home follows `[topo.homes]` (`crates/topo/README.md`).

use geom::SurfaceKind;
use geom_brep::{Nappe, OutwardNormal};
use geom_core::UnitVec3;
use geom_core::{Band, Decide, Point3, Vec3};

use crate::face_normal::ConePoint;

use crate::body::Body;
use crate::entity::{EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::face_normal::face_outward_normal;

/// Which charted carrier a sector's face sits on — the arms with a
/// wired outward-normal-at-the-vertex construction.
///
/// This is a **capability** report, not a surface taxonomy: the kinds
/// with no arm never reach it (they refuse as
/// [`SectorFaceError::Unsupported`]), and a caller whose own pipeline
/// does not execute one of these arms refuses on it by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SectorCarrier {
    /// A plane: the normal is the stored chart normal.
    Plane,
    /// A cylinder: the normal is the chart-outward radial at the vertex.
    Cylinder,
    /// An elliptic cylinder: the normal is the implicit gradient at the
    /// vertex, which the way from the axis is not.
    EllipticCylinder,
    /// A sphere: the normal is the radial from the centre.
    Sphere,
    /// A spheroid: the normal is the outward gradient at the vertex.
    Spheroid,
    /// A ring torus: the normal is the point minus its foot on the
    /// core circle.
    Torus,
    /// A cone: the normal is the chart-outward one off the generator
    /// through the vertex, on that vertex's nappe.
    Cone,
    /// A spline chart (a `Nurbs` or an `Approx` face, the kind named):
    /// the normal is `S_u × S_v` at the vertex's chart parameters, read
    /// off the face's own pcurve of the edge into the vertex.
    Spline(SurfaceKind),
}

/// The resolved sector face.
#[derive(Debug)]
pub(crate) struct SectorFace<T: geom_core::Real> {
    /// The face the sector is a corner of.
    pub face: FaceKey,
    /// What the face is at the base vertex: a tangent plane, or a cone's
    /// apex.
    pub at_vertex: VertexFace<T>,
    /// Which arm read it.
    pub carrier: SectorCarrier,
}

/// **What a face is at a vertex.** Every arm but one has a tangent plane
/// there. A cone has none at its apex, where its directions are the
/// circle of its rulings, each with a normal of its own: a reader that
/// asks for one normal at the vertex has to say which ruling it means.
#[derive(Clone, Copy, Debug)]
pub(crate) enum VertexFace<T: geom_core::Real> {
    /// The face's OUTWARD unit normal at the vertex, minted here from the
    /// chart normal and the face's `sense` bit — the type carries the
    /// obligation not to re-apply the sense downstream.
    Tangent(OutwardNormal<T>),
    /// A cone face's tangent plane at a vertex within the band of the
    /// cone's axis but definitely off its apex
    /// ([`ConePoint::NearAxis`]): read, ill-conditioned, for a lane that
    /// reads it (the split, as it did before the apex was read); the
    /// Boolean refuses it under its own name.
    NearAxis(OutwardNormal<T>),
    /// The vertex is the apex of the face's cone.
    Apex(ConeApex<T>),
}

impl<T: Decide> VertexFace<T> {
    /// The tangent plane's outward normal; a row that read an apex
    /// panics naming it.
    #[cfg(test)]
    #[allow(clippy::panic)]
    pub(crate) fn tangent(&self) -> Vec3<T> {
        match self {
            Self::Tangent(normal) | Self::NearAxis(normal) => normal.vec(),
            Self::Apex(apex) => panic!("a tangent plane, not {apex:?}"),
        }
    }
}

/// **A cone at its apex**: the face's cone, read as the circle of rulings
/// the face leaves its apex along, and the face's `sense` bit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ConeApex<T: geom_core::Real> {
    /// The cone's frame, as its surface holds it: its origin the apex and
    /// its axis the cone's ([`Self::apex`], [`Self::axis`]).
    pub frame: geom::Frame<T>,
    /// The slope of a ruling off the axis.
    pub slope: geom::ConeSlope<T>,
    /// The face's `sense` bit.
    pub sense: geom_brep::FaceSense,
    /// The half of the double cone the face lies on, read where its
    /// corners stand ([`crate::offset_nappe::face_nappe_reading`]) and
    /// never off the way an edge leaves the apex.
    pub nappe: Nappe,
}

impl<T: geom_core::Real> ConeApex<T> {
    /// The apex, the frame's origin.
    pub(crate) fn apex(&self) -> Point3<T> {
        self.frame.origin()
    }

    /// The cone's unit axis, the frame's.
    pub(crate) fn axis(&self) -> UnitVec3<T> {
        self.frame.axis_unit()
    }
}

#[cfg(test)]
impl<T: geom_core::Real> ConeApex<T> {
    /// A fixture's cone at `apex`, its frame stated by `axis` and the seam
    /// `u_ref` and squared ([`geom::Frame::new`]).
    pub(crate) fn stated(
        apex: Point3<T>,
        axis: UnitVec3<T>,
        half_angle: T,
        u_ref: geom_core::Vec3<T>,
        sense: geom_brep::FaceSense,
    ) -> Self {
        Self {
            frame: geom::Frame::new(apex, axis.get(), u_ref),
            slope: geom::ConeSlope::fixture_half_angle(half_angle),
            sense,
            nappe: Nappe::Opening,
        }
    }

    /// The fixture's face on the cone's other half, the one below its apex.
    pub(crate) fn mirrored(self) -> Self {
        Self {
            nappe: Nappe::Mirror,
            ..self
        }
    }
}

impl<T: Decide> ConeApex<T> {
    /// The cone as a surface, on the frame its surface holds.
    pub(crate) fn surface(&self) -> geom::Surface<T> {
        geom::Surface::Cone(geom::Cone::at_apex(self.frame, self.slope))
    }

    /// The outward normal along the ruling `d` of the face's nappe: the
    /// chart normal at the ruling's point a unit from the apex, the face's
    /// sense folded once. A cone's normal is constant along a ruling, so
    /// this is the normal at every point of it, and the limit of the face's
    /// normal at points approaching the apex along it.
    pub(crate) fn normal_along(&self, d: Vec3<T>) -> OutwardNormal<T> {
        let chart = geom_brep::implicit_gradient(&self.surface(), self.apex() + d.normalize());
        OutwardNormal::from_chart(chart.normalize(), self.sense)
    }

    /// The cone's unit axis turned to the half the face lies on
    /// ([`ConeApex::nappe`]): exact.
    pub(crate) fn nappe_axis(&self) -> UnitVec3<T> {
        match self.nappe {
            Nappe::Opening => self.axis(),
            Nappe::Mirror => self.axis().reversed(),
        }
    }

    /// The unit ruling of the face's nappe on the line through the apex
    /// along `d`: the line holds one ruling of each nappe, opposite in
    /// azimuth.
    pub(crate) fn onto_nappe(&self, d: Vec3<T>) -> Vec3<T> {
        d.normalize().turned_toward(self.nappe_axis().get())
    }

    /// The circle the face's rulings run through on the unit sphere about
    /// the apex.
    pub(crate) fn rulings(&self) -> RulingCircle<T> {
        let (sin, cos) = self.slope.sin_cos();
        RulingCircle {
            about: self.nappe_axis(),
            sin,
            cos,
        }
    }

    /// Which way round the axis the face's interior leaves each of its
    /// rulings `r` (`n × r`, `n` the outward normal along it: the orbit's
    /// interior-left convention), as `±1` against `axis × r`.
    ///
    /// With `A` the axis turned to the nappe and `ê` the ruling's unit
    /// across it, `r = A cos α + ê sin α` and the cone's own outward normal
    /// is `ê cos α − A sin α`, so `n × r = −A × ê` and `A × r = sin α·(A × ê)`:
    /// `−1` against `A`, turned over once by each of the mirror nappe and a
    /// face against its chart.
    pub(crate) fn sweep(&self) -> T {
        self.sense.signed(self.nappe.turn(-T::one()))
    }

    /// How far the face's sweep turns from the ruling along `from` to the
    /// one along `to`, both of the face's nappe, as the chord between their
    /// points a unit out from the apex, signed by [`ConeApex::sweep`]:
    /// positive where `to` lies less than a half-turn into the sweep.
    pub(crate) fn turn(&self, from: Vec3<T>, to: Vec3<T>) -> T {
        let (f, t) = (from.normalize(), to.normalize());
        (t - f)
            .norm()
            // copysign-mint: asked — the signed turn chord between two rulings
            .copysign(f.cross(t).dot(self.axis().get()) * self.sweep())
    }

    /// The azimuth the face's sweep turns through from the ruling at
    /// `from`'s to the one at `d`'s, in `(0, 2π]`: zero along `from`,
    /// increasing the way the face's interior leaves it
    /// ([`ConeApex::sweep`]).
    pub(crate) fn azimuth_from(&self, from: Vec3<T>, d: Vec3<T>) -> T {
        let (e1, e2) = self.sweep_frame(from);
        // atan2: turn — the angle between two directions, atan2(cross, dot)
        let a = d.dot(e2).atan2(d.dot(e1));
        a.select_le_zero(a + T::tau(), a)
    }

    /// The unit ruling the face's sweep reaches from the one at `from`'s
    /// azimuth after turning through `azimuth`
    /// ([`ConeApex::azimuth_from`]).
    pub(crate) fn ruling_from(&self, from: Vec3<T>, azimuth: T) -> Vec3<T> {
        let (e1, e2) = self.sweep_frame(from);
        // A cone's slope is positive and bounded, held by its type, so
        // `cos α > 0` and scaling the nappe axis by it keeps the nappe.
        let (sin, cos) = self.slope.sin_cos();
        let along = self.nappe_axis().get() * cos;
        along + (e1 * azimuth.cos() + e2 * azimuth.sin()) * sin
    }

    /// The sweep's frame square to the axis at `from`'s azimuth: `e1`
    /// along it, `e2` the way the face's interior leaves it.
    fn sweep_frame(&self, from: Vec3<T>) -> (Vec3<T>, Vec3<T>) {
        let from = from.normalize();
        let e1 = (from - self.axis().get() * from.dot(self.axis().get())).normalize();
        (e1, self.axis().get().cross(e1) * self.sweep())
    }

    /// Whether the face's material lies inside its cone: the outward
    /// normal points off the axis on both nappes exactly where the
    /// face's sense keeps the chart normal. Inside, the cone bends into
    /// its material along every ruling.
    pub(crate) const fn material_inside(&self) -> bool {
        self.sense.same_sense()
    }
}

/// Why a sector face could not be resolved. Each lane maps this onto
/// its own error type — the boolean's twins additionally carry the
/// `Operand`, which is why the adaptation stays with the callers.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SectorFaceError {
    /// The face has no surface yet.
    Pending {
        /// The pending face.
        face: FaceKey,
    },
    /// The face's surface has no wired sector arm.
    Unsupported {
        /// The face whose carrier has no arm.
        face: FaceKey,
        /// The kind that has none.
        kind: SurfaceKind,
    },
    /// A spline face's chart has no one normal at the vertex on the
    /// sector's side: the vertex lies within the band of an irregular point
    /// of the chart (a pole, coincident control rows), or of a line its
    /// normal is not continuous across (an interior knot run of
    /// multiplicity at least the degree, a corner at a closed chart's seam)
    /// whose side the sector lies on the band does not read
    /// ([`geom_brep::chart_normal_beside`]).
    Crease {
        /// The spline face.
        face: FaceKey,
        /// Its kind, `Nurbs` or `Approx`.
        kind: SurfaceKind,
        /// The vertex's distance from the line or point, as decided:
        /// zero, or in band.
        reading: geom_brep::CreaseReading,
    },
    /// A spline face's half-edge into the vertex has no chart image to
    /// read the vertex's chart parameters off: it stores no pcurve, or
    /// its edge no certified carrier.
    Unplaced {
        /// The spline face.
        face: FaceKey,
        /// Its kind, `Nurbs` or `Approx`.
        kind: SurfaceKind,
    },
    /// A cone face's vertex lies in the band of the cone's axis
    /// ([`crate::face_normal::cone_point`] escalated): neither a
    /// tangent plane nor the apex is decided.
    ApexUndecided {
        /// The cone face.
        face: FaceKey,
        /// The escalation.
        diag: geom_core::Indeterminate,
    },
    /// The vertex is the apex of a cone face, and the rulings the face
    /// leaves it along are not read.
    ApexUnread {
        /// The cone face.
        face: FaceKey,
        /// What is not read.
        why: ApexUnread,
    },
}

geom_core::decisions! {
    /// How a curved edge leaves its cone's apex.
    pub enum ApexSlopeRead {
        /// The two faces beside the edge cross along the ruling it leaves
        /// by, and neither coincide nor touch there.
        Crosses,
        /// Which of the two rulings they share the edge's tangent is nearer.
        Nearer,
        /// The edge's tangent has a part across the axis.
        AcrossAxis,
    }
}

/// **The straight ways a face leaves a cone's apex**, as the circle they run
/// through on the unit sphere about it: a cone's half about its axis, or a
/// plane through the apex, the circle square to its normal.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RulingCircle<T: geom_core::Real> {
    /// The unit axis the circle is about.
    about: UnitVec3<T>,
    /// The sine of the angle between the axis and each ruling.
    sin: T,
    /// Its cosine.
    cos: T,
}

impl<T: Decide> RulingCircle<T> {
    /// The straight ways out of a point of the plane square to `normal`.
    pub(crate) fn of_plane(normal: UnitVec3<T>) -> Self {
        Self {
            about: normal,
            sin: T::one(),
            cos: T::zero(),
        }
    }

    /// **The ruling a curved edge between this cone's half and `other`
    /// leaves the apex along**, `slope` its tangent there and `extent` how
    /// far it runs.
    ///
    /// The edge lies on both faces, so it leaves along a ruling they share,
    /// and its certificate, which bounds where it lies, leaves its slope
    /// free: the slope may lean off the ruling as far as the other half.
    /// So the slope only chooses:
    ///
    /// - Where the two circles cross, at two rulings, it is **the one nearer
    ///   the slope**. It lies on both faces, and the slope's error is not in
    ///   it while that is under half the angle between the two.
    /// - Else (one cone's two faces along a seam, two faces that touch along
    ///   the edge, or a surface that is no plane and no cone at its apex,
    ///   `other` then `None`) it is **this circle's nearest to the slope**,
    ///   at the slope's azimuth. The slope's part along the axis is not read,
    ///   and the ruling is off the true one by at most twice the slope's
    ///   error, which nothing bounds (*not yet*:
    ///   `work/embedgate/a-spline-seams-slope-says-where-round-the-axis-it-leaves-an-apex.md`).
    ///
    /// They cross where the square of the sine they cross at, over the
    /// edge's extent, is decided off zero: an edge within ε of both is then
    /// within the root of ε over its extent of the shared ruling, as an
    /// angle.
    ///
    /// # Errors
    ///
    /// [`ApexUnread::NoRuling`] where whether they cross is in band, or the
    /// slope does not choose: it is not decided nearer one shared ruling than
    /// the other, or its part across the axis is not decided off zero.
    pub(crate) fn left_by(
        &self,
        other: Option<Self>,
        slope: UnitVec3<T>,
        extent: geom_core::Lever<T>,
        band: Band,
    ) -> Result<UnitVec3<T>, ApexUnread> {
        use crate::validate::decide;
        use geom_core::{Margin, Sign};
        let (slope, a) = (slope.get(), self.about.get());
        let sign = |read: ApexSlopeRead, margin: Margin<T>| {
            decide(read, margin, band).map_err(|why| ApexUnread::NoRuling {
                diag: Some(why.erased()),
            })
        };
        let unread = Err(ApexUnread::NoRuling { diag: None });
        if let Some(other) = other {
            let b = other.about.get();
            let (k, turn) = a.cross(b).direction_and_length();
            // The planes of both circles meet in a line along `k`, which stands
            // `across / turn` off `a`'s own foot in the plane of the two axes,
            // and meets the sphere at the root of `sin² − (across / turn)²` on
            // either side of it. `turn` divides only what is decided to cross.
            let across = other.cos - a.dot(b) * self.cos;
            let crossing = (self.sin * turn).powi(2) - across.powi(2);
            let crosses = Margin::levered(crossing, extent);
            if sign(ApexSlopeRead::Crosses, crosses)? == Sign::Positive {
                let off = crossing.sqrt() / turn;
                let off = match sign(ApexSlopeRead::Nearer, Margin::levered(slope.dot(k), extent))?
                {
                    Sign::Positive => off,
                    Sign::Negative => -off,
                    Sign::Zero => return unread,
                };
                let ruling = a * self.cos + k.cross(a) * (across / turn) + k * off;
                return Ok(UnitVec3::along(ruling));
            }
        }
        let across = slope - a * slope.dot(a);
        let round = Margin::levered(across.norm(), extent);
        if sign(ApexSlopeRead::AcrossAxis, round)? != Sign::Positive {
            return unread;
        }
        let ruling = a * self.cos + across.normalize() * self.sin;
        Ok(UnitVec3::along(ruling))
    }
}

/// **What of a cone's apex is not read**, the vertex decided to be the apex.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// A Rust caller can already name and match it — `pncad` re-exports
/// `topo` whole — and each refusal's sentence says which it is and states
/// its own recourse: move the parts, or the plane, clear of the cone's tip.
/// No arm asks another act of a caller.
///
/// **The falsifier is a caller that acts on the arm by itself**: a driver
/// that tightens its tolerance on `HalfInBand` and redraws an edge on
/// `NoRuling`. Then carry it and delete this paragraph and the disposition
/// row with it.
#[derive(Clone, Copy, Debug)]
pub enum ApexUnread {
    /// Which half of the double cone the face lies on is undecided: a corner
    /// of the face stands in band of the apex's height, and its other corners
    /// do not settle it ([`crate::face_nappe`]).
    HalfInBand {
        /// The escalation.
        diag: geom_core::Indeterminate,
    },
    /// The face stands on both halves, or on neither: its corners stand on
    /// both sides of the apex, or all at it.
    BothHalves,
    /// Which ruling a curved edge leaves the apex along is undecided
    /// ([`RulingCircle::left_by`]): it leaves along the axis, or midway
    /// between the two rulings its faces share, or in band of either, or
    /// whether its faces cross or touch there is in band.
    NoRuling {
        /// The escalation, where it is in band.
        diag: Option<geom_core::Indeterminate>,
    },
}

impl ApexUnread {
    /// What it says of the cone, for a refusal's sentence.
    pub(crate) const fn what(&self) -> &'static str {
        match self {
            Self::HalfInBand { .. } => {
                "another corner of the face is so nearly level with the tip that this tolerance \
                 does not say which side of the tip the face is on"
            }
            Self::BothHalves => {
                "the face has corners on both sides of the tip, or none away from it, so it lies \
                 on no one half of the cone"
            }
            Self::NoRuling { .. } => {
                "a curved edge of the face leaves the tip in a direction that names no one \
                 straight line of the cone, so it is not known which way round the cone it runs"
            }
        }
    }

    /// What may cure it: a reading in band stands as every reading in band
    /// of an apex does, and a face or an edge decided to be as it is is a
    /// limit.
    pub(crate) const fn standing(&self) -> geom_core::ladder::Refusal {
        match self {
            Self::HalfInBand { .. } | Self::NoRuling { diag: Some(_) } => {
                geom_core::ladder::Refusal::of_apex()
            }
            Self::BothHalves | Self::NoRuling { diag: None } => geom_core::ladder::Refusal::Limit,
        }
    }
}

/// The face orbit half-edge `he`'s sector at `vertex` is a corner of:
/// the face of its mate's loop. `vertex` and `he` are as for
/// [`resolve`].
#[track_caller]
pub(crate) fn face_of<T: Decide>(body: &Body<T>, vertex: VertexKey, he: HalfEdgeKey) -> FaceKey {
    let mate = body.proven_mate(he, crate::live::link(EntityId::Vertex(vertex), "orbit"));
    body.face_of_linked(mate.mate)
}

/// **Which half of its cone the face `face` lies on**, for a corner of it at
/// the apex: where its corners stand
/// ([`crate::offset_nappe::face_nappe_reading`]). The way an edge leaves the
/// apex does not say it, since a spline's may point at the other half.
///
/// The least and the greatest of the corners' heights above the apex are
/// asked, which hold every other between them. Tier 3 refuses a face that
/// runs on both halves (`geom_brep::props::PropsError::NappeSpanning`), so the
/// second refusal answers only a body that no gate has passed.
///
/// # Errors
///
/// [`ApexUnread::HalfInBand`] where one of the two is in band of the apex's
/// height and the other does not settle it; [`ApexUnread::BothHalves`] where
/// they are on both sides of it, or both at it.
pub(crate) fn half_at_apex<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<Nappe, ApexUnread> {
    use crate::offset_nappe::NappeRefusal;
    crate::offset_nappe::face_nappe_reading(body, face, band).map_err(|why| match why {
        NappeRefusal::Stale => unreachable!("{face:?} was read off this body's own orbit"),
        NappeRefusal::Escalated(diag) => ApexUnread::HalfInBand { diag },
        NappeRefusal::Straddles { .. } => ApexUnread::BothHalves,
    })
}

/// `face`'s cone at `vertex`, where that is decided to be its apex; `None`
/// for any other face or vertex, and where that is not decided.
///
/// # Errors
///
/// [`half_at_apex`]'s.
pub(crate) fn cone_at_apex<T: Decide>(
    body: &Body<T>,
    vertex: VertexKey,
    face: FaceKey,
    band: Band,
) -> Result<Option<ConeApex<T>>, ApexUnread> {
    let view = body.proven_face(face);
    let Ok(geom::Surface::Cone(cone)) = view.surface() else {
        return Ok(None);
    };
    let at = body.point_of(
        vertex,
        crate::live::proven(&body.vertices, vertex, EntityId::Vertex),
    );
    let Ok(ConePoint::Apex) = crate::face_normal::cone_point(cone, at, band) else {
        return Ok(None);
    };
    Ok(Some(ConeApex {
        frame: cone.apex_frame(),
        slope: cone.slope(),
        sense: view.sense(),
        nappe: half_at_apex(body, face, band)?,
    }))
}

/// Resolves the sector CW-after `he` (`face(loop(mate(he)))`) to its
/// face, what that face is at `vertex` (its outward normal there, or a
/// cone's apex, decided by [`crate::face_normal::cone_point`]), and
/// the carrier arm that read it.
///
/// Named `resolve` rather than `sector_face`: the module is the noun,
/// and each lane's thin wrapper keeps that name for its own callers,
/// so `sector_face` in prose means one thing per scope instead of
/// three.
///
/// `vertex` and `he` are the caller's orbit walk's — a vertex it
/// resolved and a member of its orbit — so every hop from them is a
/// link of a record, and a miss panics naming it (D2 row 4).
///
/// `band` decides whether a spline face's vertex lies on a crease of
/// its chart.
///
/// # Errors
///
/// [`SectorFaceError`] — a carrier with no arm, a spline face with no
/// one normal at the vertex or no chart image to read it at, or a cone
/// face whose vertex lies in the band of its axis.
#[track_caller]
pub(crate) fn resolve<T: Decide>(
    body: &Body<T>,
    vertex: VertexKey,
    he: HalfEdgeKey,
    band: Band,
) -> Result<SectorFace<T>, SectorFaceError> {
    let into = body
        .proven_mate(he, crate::live::link(EntityId::Vertex(vertex), "orbit"))
        .mate;
    let face = body.face_of_linked(into);
    // The planar arm goes through the crate's ONE sense-flip door
    // ([`crate::face_normal`]) rather than re-deriving the flip, and
    // reads nothing else: a plane's outward normal is a property of
    // the face alone.
    if let Some(normal) = face_outward_normal(body, face) {
        return Ok(SectorFace {
            face,
            at_vertex: VertexFace::Tangent(normal),
            carrier: SectorCarrier::Plane,
        });
    }
    // The charted arms need the face's own chart and the base vertex.
    let view = body.proven_face(face);
    let sense = view.sense();
    let point = || {
        body.point_of(
            vertex,
            crate::live::proven(&body.vertices, vertex, EntityId::Vertex),
        )
    };
    let charted = |chart, carrier| {
        Ok(SectorFace {
            face,
            at_vertex: VertexFace::Tangent(OutwardNormal::from_chart(chart, sense)),
            carrier,
        })
    };
    let surface = view
        .surface()
        .map_err(|_| SectorFaceError::Pending { face })?;
    if let Some(chart) = surface.spline_chart() {
        let kind = surface.kind();
        let normal = spline_normal(body, point(), into, (face, sense), (chart, kind), band)?;
        return Ok(SectorFace {
            face,
            at_vertex: VertexFace::Tangent(normal),
            carrier: SectorCarrier::Spline(kind),
        });
    }
    match surface {
        geom::Surface::Cylinder { frame, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis_unit());
            charted(
                geom::Line { origin, dir: axis }.offset(point()).normalize(),
                SectorCarrier::Cylinder,
            )
        }
        s @ geom::Surface::EllipticCylinder { .. } => charted(
            geom_brep::implicit_gradient(s, point()).normalize(),
            SectorCarrier::EllipticCylinder,
        ),
        geom::Surface::Sphere { frame, .. } => {
            let center = frame.origin();
            charted((point() - center).normalize(), SectorCarrier::Sphere)
        }
        // `(ρ/a², z/c²)` in the meridian's plane, never zero on the
        // surface.
        s @ geom::Surface::Spheroid { .. } => charted(
            geom_brep::implicit_gradient(s, point()).normalize(),
            SectorCarrier::Spheroid,
        ),
        // The chart normal of a ring torus at `p` is `p` minus its foot
        // on the core circle, over `r` — the implicit gradient, read from
        // its one home rather than re-derived here. It is `0/0` only on
        // the axis, which no point of a ring torus's tube reaches
        // (`ρ ≥ R − r > 0`); a vertex there poisons the normal, and
        // poison escalates typed at the first decide that reads it.
        s @ geom::Surface::Torus { .. } => charted(
            geom_brep::implicit_gradient(s, point()).normalize(),
            SectorCarrier::Torus,
        ),
        // A cone's implicit gradient IS its chart normal, nappe sign
        // included, everywhere off its axis. On the axis it is `0/0`, and
        // the axis point of the surface is the apex, read as its rulings.
        s @ &geom::Surface::Cone(cone) => {
            let p = point();
            match crate::face_normal::cone_point(&cone, p, band) {
                Ok(ConePoint::OffAxis) => charted(
                    geom_brep::implicit_gradient(s, p).normalize(),
                    SectorCarrier::Cone,
                ),
                Ok(ConePoint::NearAxis) => Ok(SectorFace {
                    face,
                    at_vertex: VertexFace::NearAxis(OutwardNormal::from_chart(
                        geom_brep::implicit_gradient(s, p).normalize(),
                        sense,
                    )),
                    carrier: SectorCarrier::Cone,
                }),
                Ok(ConePoint::Apex) => Ok(SectorFace {
                    face,
                    at_vertex: VertexFace::Apex(ConeApex {
                        frame: cone.apex_frame(),
                        slope: cone.slope(),
                        sense,
                        nappe: half_at_apex(body, face, band)
                            .map_err(|why| SectorFaceError::ApexUnread { face, why })?,
                    }),
                    carrier: SectorCarrier::Cone,
                }),
                Err(diag) => Err(SectorFaceError::ApexUndecided { face, diag }),
            }
        }
        // The planar and spline arms returned above; anything else has
        // no arm.
        s => Err(SectorFaceError::Unsupported {
            face,
            kind: s.kind(),
        }),
    }
}

/// A spline face's outward normal at the vertex `at`, which ends the
/// face's half-edge `into`.
///
/// The vertex's chart parameters are that half-edge's pcurve (C4) at the
/// edge's parameter of the vertex, not a projection foot: the pcurve is
/// the edge's image in this face's own chart, so the parameters are on
/// the face's sheet by construction, where a foot of the point could
/// land on another sheet of the carrier that passes within the band.
/// The normal is read where the chart has one there, over the carrier's
/// farthest reach from the vertex, its control net's (the face is a trim
/// of the carrier, so it reaches no farther). On a line the chart's
/// normal is not continuous across (a crease run, a closed chart's seam)
/// it is the normal on the side the face's corner lies on, read off its
/// two bounding edges in this face's loop, `into` and the half-edge
/// after it, each by its pcurve's box over its edge's half at the vertex,
/// and read only where the corner is convex there, by the chords the two
/// edges leave along ([`geom_brep::chart_normal_beside`]). A corner that
/// may hold both sides of a fold (straddling it, or reflex), a side the
/// band cannot read, and an irregular point refuse as a crease.
fn spline_normal<T: Decide>(
    body: &Body<T>,
    at: geom_core::Point3<T>,
    into: HalfEdgeKey,
    (face, sense): (FaceKey, geom_brep::FaceSense),
    (chart, kind): (&geom::NurbsSurface<T>, SurfaceKind),
    band: Band,
) -> Result<OutwardNormal<T>, SectorFaceError> {
    let unplaced = SectorFaceError::Unplaced { face, kind };
    let vertex = body.proven_half_edge_end(into);
    // The sector's two bounding edges in this face's loop: `into`,
    // ending at the vertex, and the half-edge after it, leaving it. Each
    // as the vertex's chart parameters off its own pcurve, and its
    // pcurve's chart box over its edge's half at the vertex.
    let bound = |half: HalfEdgeKey, leaves: bool| {
        let data = crate::live::proven(&body.half_edges, half, EntityId::HalfEdge);
        let edge = body.linked_edge(data.edge, EntityId::HalfEdge(half), "edge");
        let curve = edge.certified().ok_or(unplaced)?;
        let pcurve = body.pcurve(half).ok_or(unplaced)?.pcurve();
        let (t0, t1) = curve.params();
        // A half-edge walking its carrier forward starts at the carrier's
        // first end.
        let at_first = (half == edge.record().he_plus) == leaves;
        let (t, near) = if at_first {
            (t0, (t0, geom::mid_param(t0, t1)))
        } else {
            (t1, (geom::mid_param(t0, t1), t1))
        };
        let uv = pcurve.eval(t);
        // How the edge leaves the vertex, as the sector predicates take
        // it: the half-edge leaving, or `half`'s mate where `half` arrives.
        let leaving = if leaves {
            half
        } else {
            body.mate(half).ok_or(unplaced)?
        };
        let departure = crate::star::Departure::of(body, vertex, leaving).map_err(|_| unplaced)?;
        Ok(((uv.x, uv.y), pcurve.chart_box(near.0, near.1), departure))
    };
    let out = crate::live::proven(&body.half_edges, into, EntityId::HalfEdge).next;
    let (uv, arriving, own) = bound(into, false)?;
    let (_, leaving, next) = bound(out, true)?;
    let net = geom::cover::Cover::net(chart.control().to_vec());
    let reach = geom_brep::ExtentBall::of_cover_from(net.as_ref(), at).lever();
    // The face's corner sweeps counter-clockwise about its outward
    // normal from the edge leaving the vertex to the one arriving.
    geom_brep::chart_normal_beside(
        chart,
        sense,
        uv,
        [&arriving, &leaving],
        (
            (own.dir(), next.dir()),
            geom_brep::sector_shape::CornerArm::of(own.reach(), next.reach()),
        ),
        reach,
        band,
    )
    .map(|(normal, _)| normal)
    .map_err(|reading| SectorFaceError::Crease {
        face,
        kind,
        reading,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod tests {
    use super::*;
    use crate::fixtures::raw_prism;
    use geom_core::Tol;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A sphere face, installed on a prism's side face so the orbit
    /// around one of its vertices walks a sphere-carried sector.
    fn sphere_sided_prism() -> (crate::Body<f64>, crate::entity::FaceKey) {
        let p = raw_prism(3, Tol::witness());
        let face = p.face_side[0];
        let mut body = p.body;
        body.set_face_surface(
            face,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Sphere {
                    frame: geom::Frame::new(
                        geom_core::Point3::new(0.0, 0.0, 0.0),
                        geom_core::Vec3::new(0.0, 0.0, 1.0),
                        geom_core::Vec3::new(1.0, 0.0, 0.0),
                    ),
                    radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        (body, face)
    }

    /// A torn link panics naming the record that holds it: the orbit
    /// member's `parent_loop`, not the base vertex the lanes' public
    /// arms are limited to.
    #[test]
    fn a_torn_link_panics_naming_its_record() {
        let p = raw_prism(3, Tol::witness());
        let mut body = p.body;
        let (orbit_he, _) = body.half_edges().next().expect("a half-edge");
        let vertex = body.get_half_edge(orbit_he).unwrap().start;
        let mate = body.mate(orbit_he).unwrap();
        body.get_half_edge_mut(mate).unwrap().parent_loop = crate::entity::LoopKey::default();
        let report = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
            let _ = resolve(&body, vertex, orbit_he, band());
        }));
        let premise = format!(
            "{}'s parent_loop names {}, which does not resolve",
            EntityId::HalfEdge(mate),
            EntityId::Loop(crate::entity::LoopKey::default())
        );
        assert!(
            report.contains(&premise) && report.contains(crate::live::NAMES_ONLY_LIVE),
            "{report}"
        );
    }

    /// The charted arms read the base vertex, which the caller's walk
    /// resolved, so a vertex that does not resolve panics.
    #[test]
    fn a_charted_arm_panics_on_a_vertex_that_does_not_resolve() {
        let (body, face) = sphere_sided_prism();
        let he = body
            .get_loop(body.get_face(face).unwrap().outer)
            .and_then(|l| match l.boundary {
                crate::entity::LoopBoundary::Cycle { first } => Some(first),
                crate::entity::LoopBoundary::Empty { .. } => None,
            })
            .unwrap();
        // The sector CW-after `mate(he)` is this face's corner.
        let orbit_he = body.mate(he).unwrap();
        let bogus = crate::entity::VertexKey::default();
        let report = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
            let _ = resolve(&body, bogus, orbit_he, band());
        }));
        assert!(
            report.contains(&format!(
                "{}, which this call minted and kept, resolved, or read out of a record, does not \
                 resolve",
                EntityId::Vertex(bogus)
            )),
            "{report}"
        );
    }

    /// The sphere arm is WIRED here (the boolean lane executes it) and
    /// reports its carrier, so the lane without a sphere arm can refuse
    /// by name rather than by kind-matching a surface itself.
    #[test]
    fn the_sphere_arm_is_wired_and_names_its_carrier() {
        let (body, face) = sphere_sided_prism();
        let he = body
            .get_loop(body.get_face(face).unwrap().outer)
            .and_then(|l| match l.boundary {
                crate::entity::LoopBoundary::Cycle { first } => Some(first),
                crate::entity::LoopBoundary::Empty { .. } => None,
            })
            .unwrap();
        let orbit_he = body.mate(he).unwrap();
        let vertex = body.get_half_edge(orbit_he).unwrap().start;
        let resolved = resolve(&body, vertex, orbit_he, band()).expect("the sphere arm resolves");
        assert_eq!(resolved.carrier, SectorCarrier::Sphere);
        assert_eq!(resolved.face, face);
    }

    /// **A cone face reads its apex only at its apex.** A 2° needle cone
    /// is installed on a prism side face with one of the face's vertices
    /// on a generator: at the apex the vertex reads the apex's rulings;
    /// a hundred band widths along the generator, within the band of
    /// the axis but definitely off the apex, it reads its tangent plane
    /// (marked near the axis, which the Boolean refuses); a generator's
    /// length out it reads its tangent plane plainly.
    #[test]
    fn a_cone_reads_its_apex_only_at_the_apex() {
        let alpha = 2f64.to_radians();
        let g = Vec3::new(alpha.sin(), 0.0, alpha.cos());
        let eps = band().zero();
        for (along, want) in [(0.0, "apex"), (100.0 * eps, "near"), (1.0, "off")] {
            let p = raw_prism(3, Tol::witness());
            let face = p.face_side[0];
            let mut body = p.body;
            let he = body
                .get_loop(body.get_face(face).unwrap().outer)
                .and_then(|l| match l.boundary {
                    crate::entity::LoopBoundary::Cycle { first } => Some(first),
                    crate::entity::LoopBoundary::Empty { .. } => None,
                })
                .unwrap();
            let orbit_he = body.mate(he).unwrap();
            let vertex = body.get_half_edge(orbit_he).unwrap().start;
            let at = *body
                .get_point(body.get_vertex(vertex).unwrap().point)
                .unwrap();
            body.set_face_surface(
                face,
                crate::construction::FaceSurface::New {
                    surface: geom::Surface::Cone(geom::Cone::at_apex(
                        geom::Frame::new(
                            at - g * along,
                            Vec3::new(0.0, 0.0, 1.0),
                            Vec3::new(1.0, 0.0, 0.0),
                        ),
                        geom::ConeSlope::fixture_half_angle(alpha),
                    )),
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
            let got = resolve(&body, vertex, orbit_he, band()).expect("the cone arm resolves");
            let read = match got.at_vertex {
                VertexFace::Apex(_) => "apex",
                VertexFace::NearAxis(_) => "near",
                VertexFace::Tangent(_) => "off",
            };
            assert_eq!(read, want, "{along} along the generator");
        }
    }

    /// **The spheroid arm answers the outward normal at the base vertex**,
    /// at 1.5:1 and a hundred to one either way, with the face's sense
    /// folded once: `(cos v/a, sin v/c)` in the meridian of a vertex at
    /// chart latitude `v`, normalised.
    ///
    /// Mutant: the normal from the centre, a sphere's.
    #[test]
    fn the_spheroid_arm_reads_the_outward_normal_at_the_vertex() {
        for (a, c) in [(1.0, 1.5), (1.5, 1.0), (1.0, 100.0), (100.0, 1.0)] {
            for (sense, sign) in [
                (geom_brep::FaceSense::ALONG, 1.0),
                (geom_brep::FaceSense::AGAINST, -1.0),
            ] {
                let p = raw_prism(3, Tol::witness());
                let face = p.face_side[0];
                let mut body = p.body;
                let vertex = corners(&body, face)[0];
                let at = *body
                    .get_point(body.get_vertex(vertex).unwrap().point)
                    .unwrap();
                let (sin, cos) = 0.6_f64.sin_cos();
                let centre = at - Vec3::new(a * cos, 0.0, c * sin);
                body.set_face_surface(
                    face,
                    crate::construction::FaceSurface::New {
                        surface: geom::Surface::Spheroid {
                            frame: geom::Frame::new(centre, Vec3::unit_z(), Vec3::unit_y()),
                            radii: geom::SpheroidRadii::fixture(a, c, Tol::witness()),
                        },
                        sense,
                    },
                )
                .unwrap();
                let got = resolve(&body, vertex, sector_of(&body, vertex, face), band())
                    .expect("the spheroid arm resolves");
                assert_eq!(got.carrier, SectorCarrier::Spheroid);
                let want = Vec3::new(cos / a, 0.0, sin / c).normalize() * sign;
                let n = got.at_vertex.tangent();
                assert!((n - want).norm() < 1e-12, "({a}, {c}), {sense:?}: {n:?}");
            }
        }
    }

    /// **The torus arm answers the tube's outward normal at the base
    /// vertex.** A torus is installed on a prism side face so that one
    /// of the face's vertices sits on the tube at a general minor angle
    /// `v`; the chart normal there is `cos v·x̂ + sin v·ẑ` (the offset
    /// from the vertex's foot on the core circle, over `r`). The pose
    /// separates it from both wrong constructions a torus arm could
    /// fall into — the axis radial (`x̂`, a cylinder's) and the offset
    /// from the centre (a sphere's) — and the face's sense bit is
    /// folded exactly once.
    #[test]
    fn the_torus_arm_is_the_tube_normal_at_the_base_vertex() {
        let p = raw_prism(3, Tol::witness());
        let face = p.face_side[0];
        let mut body = p.body;
        let he = body
            .get_loop(body.get_face(face).unwrap().outer)
            .and_then(|l| match l.boundary {
                crate::entity::LoopBoundary::Cycle { first } => Some(first),
                crate::entity::LoopBoundary::Empty { .. } => None,
            })
            .unwrap();
        let orbit_he = body.mate(he).unwrap();
        let vertex = body.get_half_edge(orbit_he).unwrap().start;
        let at = *body
            .get_point(body.get_vertex(vertex).unwrap().point)
            .unwrap();
        let (big_r, r, v) = (2.0, 0.5, 2.3_f64);
        let (sv, cv) = v.sin_cos();
        let x = geom_core::Vec3::new(1.0, 0.0, 0.0);
        let z = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let center = at - x * (big_r + r * cv) - z * (r * sv);
        body.set_face_surface(
            face,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Torus {
                    frame: geom::Frame::new(center, z, x),
                    ring: geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let resolved = resolve(&body, vertex, orbit_he, band()).expect("the torus arm resolves");
        assert_eq!(resolved.carrier, SectorCarrier::Torus);
        assert_eq!(resolved.face, face);
        let tube = x * cv + z * sv;
        let want = OutwardNormal::from_chart(tube, body.get_face(face).unwrap().sense).vec();
        assert!(
            (resolved.at_vertex.tangent() - want).norm() < 1e-12,
            "{:?} is not the tube's outward normal {want:?}",
            resolved.at_vertex.tangent()
        );
    }

    /// **A spindle's face has no sector**, wherever its vertex stands: its
    /// kind is refused, so no reader of a sector meets the points where the
    /// sheet comes to its axis.
    ///
    /// Red where the kind is given an arm: `boolean::sectors::recorded_on`
    /// then needs a rule at those points, as it has at a cone's apex.
    #[test]
    fn a_spindles_face_is_refused_by_its_kind() {
        let p = raw_prism(3, Tol::witness());
        let face = p.face_side[0];
        let mut body = p.body;
        let he = body
            .get_loop(body.get_face(face).unwrap().outer)
            .and_then(|l| match l.boundary {
                crate::entity::LoopBoundary::Cycle { first } => Some(first),
                crate::entity::LoopBoundary::Empty { .. } => None,
            })
            .unwrap();
        let orbit_he = body.mate(he).unwrap();
        let vertex = body.get_half_edge(orbit_he).unwrap().start;
        let at = *body
            .get_point(body.get_vertex(vertex).unwrap().point)
            .unwrap();
        // A horn: its two ends on the axis are one point, its centre.
        let sheet = geom::SpindleSheet::fixture(1.0, 1.0, geom_core::Tol::witness());
        let z = geom_core::Vec3::unit_z();
        for center in [at, at - geom_core::Vec3::unit_x() * 2.0] {
            let surface = geom::Surface::Spindle {
                frame: geom::Frame::new(center, z, geom_core::Vec3::unit_x()),
                sheet,
            };
            let sense = geom_brep::FaceSense::ALONG;
            body.set_face_surface(
                face,
                crate::construction::FaceSurface::New { surface, sense },
            )
            .unwrap();
            let refused = resolve(&body, vertex, orbit_he, band()).map(|r| r.face);
            assert!(
                matches!(
                    refused,
                    Err(SectorFaceError::Unsupported { face: f, kind: SurfaceKind::Spindle })
                        if f == face
                ),
                "{refused:?}"
            );
        }
    }

    /// The bilinear-in-`v` chart over the unit square at `z = 1` whose
    /// `u` columns stand at `xs` on the knots `ku`, `u` running along `x`
    /// and `v` along `y`: the plane `z = 1`, chart normal `+z`.
    pub(crate) fn planar_chart(
        ku: Vec<f64>,
        degree_u: usize,
        xs: &[f64],
    ) -> geom::NurbsSurface<f64> {
        use geom_core::spline::KnotVector;
        let ku = KnotVector::clamped(ku, degree_u).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control: Vec<_> = xs
            .iter()
            .flat_map(|&x| [0.0, 1.0].map(|y| geom_core::Point3::new(x, y, 1.0)))
            .collect();
        let n = control.len();
        geom::NurbsSurface::new(ku, kv, control, vec![1.0; n]).unwrap()
    }

    /// The unit cube with its top face recarried on `chart` at `sense`,
    /// its pcurves minted, and the top face.
    pub(crate) fn spline_topped_cube(
        chart: geom::NurbsSurface<f64>,
        sense: geom_brep::FaceSense,
    ) -> (Body<f64>, FaceKey) {
        let cube = crate::test_support_fixtures::prism::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            1.0,
            Tol::witness(),
        );
        let mut body = cube.body;
        body.set_face_surface_unvouched_for_tests(
            cube.top_face,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Nurbs(std::sync::Arc::new(chart)),
                sense,
            },
        )
        .unwrap();
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
        (body, cube.top_face)
    }

    /// [`spline_topped_cube`] with the top face's `y = 0` edge split at
    /// `x = ½`: the body, the top face and the new vertex.
    pub(crate) fn split_at_half(chart: geom::NurbsSurface<f64>) -> (Body<f64>, FaceKey, VertexKey) {
        split_at(chart, 0.5)
    }

    /// [`spline_topped_cube`] with the top face's `y = 0` edge split at
    /// `x`: the body, the top face and the new vertex.
    pub(crate) fn split_at(
        chart: geom::NurbsSurface<f64>,
        x: f64,
    ) -> (Body<f64>, FaceKey, VertexKey) {
        let (mut body, top) = spline_topped_cube(chart, geom_brep::FaceSense::ALONG);
        let edge = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let c = body.stored_curve(e).unwrap();
                let (t0, t1) = c.params();
                let (a, b) = (c.carrier().eval(t0), c.carrier().eval(t1));
                a.z == 1.0 && b.z == 1.0 && a.y == 0.0 && b.y == 0.0
            })
            .expect("the top face's y = 0 edge");
        let c = body.stored_curve(edge).unwrap();
        let (t0, t1) = c.params();
        // The edge's parameter is affine in `x` along it, either way.
        let x0 = c.carrier().eval(t0).x;
        let t = t0 + (x - x0) / (c.carrier().eval(t1).x - x0) * (t1 - t0);
        let mid = body.split_edge(edge, t, Tol::witness()).unwrap().vertex;
        (body, top, mid)
    }

    /// **A house-shaped prism whose roof is one face, folded along its
    /// ridge**: the profile `(0,0) (1,0) (1,1) (½,1½) (0,1)` extruded up
    /// `z ∈ [0, 1]`, its vertical ridge edge at `(½, 1½)` killed so the
    /// two roof slopes are one face, carried on a degree-1 chart creased
    /// at `u = ½` along the ridge: `u` runs down the roof from `(1, 1)`
    /// over the ridge to `(0, 1)`, `v` up `z`. The body, the roof and the
    /// ridge's bottom vertex `(½, 1½, 0)`, where the roof's corner runs
    /// down both slopes: the normal is `(1, 1, 0)/√2` on one side of the
    /// fold and `(−1, 1, 0)/√2` on the other.
    pub(crate) fn roof_ridge() -> (Body<f64>, FaceKey, VertexKey) {
        let house = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.5), (0.0, 1.0)];
        // Built undescribed: the kill below merges two faces, which a
        // described edge's description would outlive.
        let mut body = Body::<f64>::new();
        let ops = crate::test_support_fixtures::prism_ops(
            &mut body,
            &house,
            (0.0, 1.0),
            geom_core::Point3::new,
            crate::test_support_fixtures::FaceGeometry::Certified,
            Tol::witness(),
        );
        let side_faces: Vec<FaceKey> = ops.sides.iter().map(|f| f.face).collect();
        let ridge_bottom = ops.chain[2].vertex;
        let ridge_top = ops.struts[3].vertex;
        let ridge = body
            .edges()
            .find(|(_, edge)| {
                let ends = |he: HalfEdgeKey| body.half_edges[he].start;
                let v = [ends(edge.he_plus), ends(edge.he_minus)];
                v.contains(&ridge_bottom) && v.contains(&ridge_top)
            })
            .map(|(e, _)| e)
            .expect("the ridge edge");
        let he = body.edges[ridge].he_plus;
        let killed = body.kef(he).unwrap();
        let roof = [side_faces[2], side_faces[3]]
            .into_iter()
            .find(|&f| f != killed.killed_face)
            .unwrap();
        use geom_core::spline::KnotVector;
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control: Vec<_> = [(1.0, 1.0), (0.5, 1.5), (0.0, 1.0)]
            .into_iter()
            .flat_map(|(x, y)| [0.0, 1.0].map(|z| geom_core::Point3::new(x, y, z)))
            .collect();
        let chart = geom::NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap();
        body.set_face_surface_unvouched_for_tests(
            roof,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Nurbs(std::sync::Arc::new(chart)),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
        (body, roof, ridge_bottom)
    }

    /// **A vertex within the band of a crease refuses in band**: the top
    /// face's `y = 0` edge split three of the band's zero past the
    /// degree-1 chart's knot `u = ½`. The edge's half toward `x = 0`
    /// reaches past the crease by an in-band distance, so its side is not
    /// read, and the refusal is the side decision's own, a margin.
    #[test]
    fn a_vertex_within_the_band_of_a_crease_refuses_in_band() {
        let creased = planar_chart(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1, &[0.0, 0.5, 1.0]);
        let (body, top, v) = split_at(creased, 0.5 + 3.0 * band().zero());
        let got = resolve(&body, v, sector_of(&body, v, top), band());
        assert!(
            matches!(
                got,
                Err(SectorFaceError::Crease { face, kind: SurfaceKind::Nurbs, reading: Err(_) }) if face == top
            ),
            "{got:?}"
        );
    }

    /// **A corner on a fold's ridge whose edges run down both slopes
    /// refuses typed** (review of 6749, M2): the roof's corner at the
    /// ridge's foot holds both sides of the crease, whose normals differ,
    /// so it has no one normal there ([`geom_brep::chart_normal_beside`]).
    /// Each other corner of the roof lies on one slope and reads it.
    #[test]
    #[ignore = "disabled red: work/onecopy/an-edge-ending-on-a-degree-one-crease-mints-no-pcurve"]
    fn a_corner_on_a_folds_ridge_with_edges_down_both_slopes_refuses() {
        let (body, roof, ridge) = roof_ridge();
        let got = resolve(&body, ridge, sector_of(&body, ridge, roof), band());
        assert!(
            matches!(got, Err(SectorFaceError::Crease { face, kind: SurfaceKind::Nurbs, .. }) if face == roof),
            "{got:?}"
        );
        let s = 0.5f64.sqrt();
        for (corner, want) in [
            (
                geom_core::Point3::new(1.0, 1.0, 0.0),
                geom_core::Vec3::new(s, s, 0.0),
            ),
            (
                geom_core::Point3::new(0.0, 1.0, 1.0),
                geom_core::Vec3::new(-s, s, 0.0),
            ),
        ] {
            let v = body
                .vertex_points()
                .find(|(_, p)| (*p - corner).norm() < 1e-12)
                .map(|(k, _)| k)
                .unwrap();
            let n = resolve(&body, v, sector_of(&body, v, roof), band())
                .unwrap_or_else(|e| panic!("{corner:?}: {e:?}"))
                .at_vertex
                .tangent();
            assert!((n - want).norm() < 1e-12, "{corner:?}: {n:?}");
        }
    }

    /// The orbit half-edge at `vertex` whose sector is a corner of `face`.
    pub(crate) fn sector_of(body: &Body<f64>, vertex: VertexKey, face: FaceKey) -> HalfEdgeKey {
        body.vertex_orbit_linked(vertex)
            .into_iter()
            .find(|&he| face_of(body, vertex, he) == face)
            .expect("the vertex is a corner of the face")
    }

    /// The vertices of `face`'s outer loop.
    fn corners(body: &Body<f64>, face: FaceKey) -> Vec<VertexKey> {
        let crate::entity::LoopBoundary::Cycle { first } = body
            .get_loop(body.get_face(face).unwrap().outer)
            .unwrap()
            .boundary
        else {
            panic!("the face's outer loop is a cycle");
        };
        body.loop_cycle(first)
            .unwrap()
            .into_iter()
            .map(|he| body.get_half_edge(he).unwrap().start)
            .collect()
    }

    /// **A spline face's sector normal is its chart's `S_u × S_v` at the
    /// vertex, with the face's sense folded once.** The cube's top face on
    /// a planar spline chart reads `+z` at each corner whichever way the
    /// chart runs: on the chart along `(x, y)`, normal `+z`, sense true;
    /// and on its transpose, normal `−z`, sense false.
    #[test]
    fn a_spline_face_reads_its_outward_chart_normal_at_each_corner() {
        let chart = planar_chart(vec![0.0, 0.0, 1.0, 1.0], 1, &[0.0, 1.0]);
        for (chart, sense) in [(chart.clone(), true), (chart.transposed(), false)] {
            let (body, top) = spline_topped_cube(chart, geom_brep::FaceSense::of_same_sense(sense));
            let vertices = corners(&body, top);
            assert_eq!(vertices.len(), 4, "the top face has four corners");
            for v in vertices {
                let resolved = resolve(&body, v, sector_of(&body, v, top), band())
                    .unwrap_or_else(|e| panic!("sense {sense}, corner {v:?}: {e:?}"));
                assert_eq!(resolved.face, top);
                assert_eq!(
                    resolved.carrier,
                    SectorCarrier::Spline(SurfaceKind::Nurbs),
                    "sense {sense}"
                );
                let n = resolved.at_vertex.tangent();
                assert!(
                    (n - geom_core::Vec3::new(0.0, 0.0, 1.0)).norm() < 1e-12,
                    "sense {sense}, corner {v:?}: {n:?} is not the outward +z"
                );
            }
        }
    }

    /// **A reverted body's spline face reads `−z` at each corner.** The
    /// cube's top on the planar chart along `(x, y)` reads `+z` as built;
    /// `Body::revert` keeps the chart and flips the face's `sense`, so the
    /// sector normal at each corner of the reverted top is `−z`. A spline
    /// arm that read the chart's `S_u × S_v` without the bit would read
    /// `+z` on both.
    #[test]
    fn a_reverted_spline_face_reads_its_inward_chart_normal_at_each_corner() {
        let chart = planar_chart(vec![0.0, 0.0, 1.0, 1.0], 1, &[0.0, 1.0]);
        let (body, top) = spline_topped_cube(chart, geom_brep::FaceSense::ALONG);
        let reverted = body.revert().unwrap();
        assert!(
            reverted.get_face(top).unwrap().sense == geom_brep::FaceSense::AGAINST,
            "the reverted top is the sense-false one"
        );
        for (b, z, what) in [(&body, 1.0, "as built"), (&reverted, -1.0, "reverted")] {
            let vertices = corners(b, top);
            assert_eq!(vertices.len(), 4, "{what}: the top face has four corners");
            for v in vertices {
                let resolved = resolve(b, v, sector_of(b, v, top), band())
                    .unwrap_or_else(|e| panic!("{what}, corner {v:?}: {e:?}"));
                assert_eq!(
                    resolved.carrier,
                    SectorCarrier::Spline(SurfaceKind::Nurbs),
                    "{what}"
                );
                let n = resolved.at_vertex.tangent();
                assert!(
                    (n - geom_core::Vec3::new(0.0, 0.0, z)).norm() < 1e-12,
                    "{what}, corner {v:?}: {n:?}, want z = {z}"
                );
            }
        }
    }

    /// **A vertex on a crease of the chart reads its sector's side; the
    /// same vertex on a smooth knot reads.** The top face's `y = 0` edge is
    /// split at `x = ½`, where the chart's `u` knot `½` lies. On a degree-1
    /// chart that knot is a crease run (multiplicity at least the degree),
    /// where the face has a normal on each side: the vertex reads the one
    /// on the side its sector's edge leaves along, `+z` on this flat chart
    /// ([`geom_brep::chart_normal_beside`]). On a degree-2 chart the same
    /// simple knot is smooth, and the vertex reads `+z` as well.
    #[test]
    fn a_vertex_on_a_crease_of_the_chart_reads_its_sides_normal_and_one_on_a_smooth_knot_reads() {
        let creased = planar_chart(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1, &[0.0, 0.5, 1.0]);
        let smooth = planar_chart(
            vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
            2,
            &[0.0, 0.25, 0.75, 1.0],
        );
        for (chart, what) in [(creased, "on the crease"), (smooth, "on a smooth knot")] {
            let (body, top, mid) = split_at_half(chart);
            let got = resolve(&body, mid, sector_of(&body, mid, top), band());
            let n = got
                .unwrap_or_else(|e| panic!("a vertex {what} reads: {e:?}"))
                .at_vertex
                .tangent();
            assert!(
                (n - geom_core::Vec3::new(0.0, 0.0, 1.0)).norm() < 1e-12,
                "{what}: {n:?}"
            );
        }
    }

    /// **A vertex at an irregular point of the chart refuses.** The top
    /// face of the prism over `(0, 0), (1, 0), (½, ½), (0, 1)` on the
    /// bilinear chart through those four corners: its Jacobian is
    /// `1 − (u + v)/2`, which vanishes at the corner `(½, ½)` alone, where
    /// `S_u` and `S_v` run back along the two collinear edges that meet
    /// there. `S_u × S_v` has no direction at that corner and the face
    /// no normal to read, though it is a plane; the other three corners
    /// read `+z`.
    #[test]
    fn a_vertex_at_an_irregular_point_of_the_chart_refuses() {
        use geom_core::Point3;
        use geom_core::spline::KnotVector;
        let lin = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let chart = geom::NurbsSurface::new(
            lin(),
            lin(),
            vec![
                Point3::new(0.0, 0.0, 1.0),
                Point3::new(0.0, 1.0, 1.0),
                Point3::new(1.0, 0.0, 1.0),
                Point3::new(0.5, 0.5, 1.0),
            ],
            vec![1.0; 4],
        )
        .unwrap();
        let prism = crate::test_support_fixtures::prism::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (0.5, 0.5), (0.0, 1.0)],
            1.0,
            Tol::witness(),
        );
        let (mut body, top) = (prism.body, prism.top_face);
        body.set_face_surface_unvouched_for_tests(
            top,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Nurbs(std::sync::Arc::new(chart)),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
        let vertices = corners(&body, top);
        assert_eq!(vertices.len(), 4, "the top face has four corners");
        for v in vertices {
            let at = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let got = resolve(&body, v, sector_of(&body, v, top), band());
            if at.x == 0.5 {
                assert!(
                    matches!(got, Err(SectorFaceError::Crease { face, kind: SurfaceKind::Nurbs, .. }) if face == top),
                    "{at:?}: the irregular corner refuses: {got:?}"
                );
            } else {
                let n = got.expect("a regular corner reads").at_vertex.tangent();
                assert!(
                    (n - geom_core::Vec3::new(0.0, 0.0, 1.0)).norm() < 1e-12,
                    "{at:?}: {n:?}"
                );
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod review_5802 {
    use super::*;
    use geom_core::spline::KnotVector;
    use geom_core::{Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The tensor chart over the unit square, `u` along `x` at columns
    /// `xs` on `ku`, `v` along `y` at rows `ys` on `kv`, height `z(i, j)`.
    fn chart(
        (ku, du, xs): (Vec<f64>, usize, &[f64]),
        (kv, dv, ys): (Vec<f64>, usize, &[f64]),
        z: impl Fn(usize, usize) -> f64,
    ) -> geom::NurbsSurface<f64> {
        let ku = KnotVector::clamped(ku, du).unwrap();
        let kv = KnotVector::clamped(kv, dv).unwrap();
        let mut control = Vec::new();
        for (i, &x) in xs.iter().enumerate() {
            for (j, &y) in ys.iter().enumerate() {
                control.push(Point3::new(x, y, z(i, j)));
            }
        }
        let n = control.len();
        geom::NurbsSurface::new(ku, kv, control, vec![1.0; n]).unwrap()
    }

    fn topped(chart: geom::NurbsSurface<f64>, sense: geom_brep::FaceSense) -> (Body<f64>, FaceKey) {
        let cube = crate::test_support_fixtures::prism::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            1.0,
            Tol::witness(),
        );
        let mut body = cube.body;
        body.set_face_surface_unvouched_for_tests(
            cube.top_face,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Nurbs(std::sync::Arc::new(chart)),
                sense,
            },
        )
        .unwrap();
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
        (body, cube.top_face)
    }

    /// Splits the top edge whose ends satisfy `on` at its middle.
    fn split_top(body: &mut Body<f64>, on: impl Fn(Point3<f64>) -> bool) -> VertexKey {
        let edge = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let c = body.stored_curve(e).unwrap();
                let (t0, t1) = c.params();
                let (a, b) = (c.carrier().eval(t0), c.carrier().eval(t1));
                a.z == 1.0 && b.z == 1.0 && on(a) && on(b)
            })
            .expect("the top edge");
        let (t0, t1) = body.stored_curve(edge).unwrap().params();
        body.split_edge(edge, 0.5 * (t0 + t1), Tol::witness())
            .unwrap()
            .vertex
    }

    fn sector_of(body: &Body<f64>, vertex: VertexKey, face: FaceKey) -> HalfEdgeKey {
        body.vertex_orbit_linked(vertex)
            .into_iter()
            .find(|&he| face_of(body, vertex, he) == face)
            .expect("the vertex is a corner of the face")
    }

    /// The bump: biquadratic, boundary at `z = 1`, centre raised `h`. At
    /// the middle of the `y = 0` edge the chart has `S_u = (1, 0, 0)` and
    /// `S_v = (0, 1, h)`, so the outward normal is `(0, −h, 1)/‖·‖`,
    /// which no corner reads (each corner reads `+z`): a vertex end read
    /// at the wrong end of the edge reads `+z`.
    #[test]
    fn a_bumped_chart_reads_its_tilted_normal_at_an_edge_middle_both_ways_and_reverted() {
        let h = 0.3;
        let q = || (vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2, &[0.0, 0.5, 1.0][..]);
        let bump = chart(
            q(),
            q(),
            |i, j| if (i, j) == (1, 1) { 1.0 + h } else { 1.0 },
        );
        let want = Vec3::new(0.0, -h, 1.0).normalize();
        for (chart, sense) in [(bump.clone(), true), (bump.transposed(), false)] {
            let (mut body, top) = topped(chart, geom_brep::FaceSense::of_same_sense(sense));
            let mid = split_top(&mut body, |p| p.y == 0.0);
            let n = resolve(&body, mid, sector_of(&body, mid, top), band())
                .unwrap_or_else(|e| panic!("sense {sense}: {e:?}"))
                .at_vertex
                .tangent();
            assert!(
                (n - want).norm() < 1e-9,
                "sense {sense}: {n:?} not {want:?}"
            );
            let rev = body.revert().unwrap();
            let n = resolve(&rev, mid, sector_of(&rev, mid, top), band())
                .unwrap_or_else(|e| panic!("reverted, sense {sense}: {e:?}"))
                .at_vertex
                .tangent();
            assert!(
                (n + want).norm() < 1e-9,
                "reverted, sense {sense}: {n:?} not {:?}",
                -want
            );
        }
    }

    /// The same bump, every split edge: each edge middle tilts away from
    /// the bump, along the edge's own outward side.
    #[test]
    fn a_bumped_chart_reads_each_edge_middle() {
        let h = 0.3;
        let q = || (vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2, &[0.0, 0.5, 1.0][..]);
        let bump = chart(
            q(),
            q(),
            |i, j| if (i, j) == (1, 1) { 1.0 + h } else { 1.0 },
        );
        type On = fn(Point3<f64>) -> bool;
        let rows: [(On, Vec3<f64>); 4] = [
            (|p| p.y == 0.0, Vec3::new(0.0, -h, 1.0)),
            (|p| p.y == 1.0, Vec3::new(0.0, h, 1.0)),
            (|p| p.x == 0.0, Vec3::new(-h, 0.0, 1.0)),
            (|p| p.x == 1.0, Vec3::new(h, 0.0, 1.0)),
        ];
        for (chart, sense) in [(bump.clone(), true), (bump.transposed(), false)] {
            for (on, want) in rows {
                let (mut body, top) =
                    topped(chart.clone(), geom_brep::FaceSense::of_same_sense(sense));
                let mid = split_top(&mut body, on);
                let n = resolve(&body, mid, sector_of(&body, mid, top), band())
                    .unwrap_or_else(|e| panic!("{e:?}"))
                    .at_vertex
                    .tangent();
                assert!(
                    (n - want.normalize()).norm() < 1e-9,
                    "sense {sense}: {n:?} not {want:?}"
                );
            }
        }
    }

    /// A kink with no knot: degree 2 in `u` on a simple knot `½`, columns
    /// 1 and 2 coincident at `x = ½`, so `S_u` vanishes along `u = ½`
    /// though no knot run reaches the degree. The body cannot be built
    /// (its `y = 0` edge's pcurve does not certify across the kink), so
    /// the arm's two checks are read at the point the walk would hand
    /// them: one of them refuses.
    #[test]
    fn a_coincident_control_row_kink_refuses() {
        let kinked = chart(
            (
                vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
                2,
                &[0.0, 0.5, 0.5, 1.0],
            ),
            (vec![0.0, 0.0, 1.0, 1.0], 1, &[0.0, 1.0]),
            |_, _| 1.0,
        );
        for uv in [(0.5, 0.0), (0.5, 0.5)] {
            let read = geom_brep::regular_jet(&kinked, uv, 1.0, band()).and_then(|jet| {
                let reach = geom_core::test_support::fixture_lever(1.0);
                geom_brep::chart_normal_at(
                    &kinked,
                    geom_brep::FaceSense::ALONG,
                    &jet,
                    uv,
                    reach,
                    band(),
                )
            });
            assert!(read.is_err(), "{uv:?}: {:?}", read.map(|(n, _)| n.vec()));
        }
    }

    /// A crease in `v` (degree 1, knot `½` along `y`), the vertex at the
    /// middle of the `x = 0` edge, which runs along `v` across it; and the
    /// same crease in `u` reached through the transpose. The edge leaves
    /// the vertex across the crease, so its side is read, and the vertex
    /// reads the flat chart's `±z` on it.
    #[test]
    fn a_crease_in_v_reads_its_sectors_side() {
        let creased = chart(
            (vec![0.0, 0.0, 1.0, 1.0], 1, &[0.0, 1.0]),
            (vec![0.0, 0.0, 0.5, 1.0, 1.0], 1, &[0.0, 0.5, 1.0]),
            |_, _| 1.0,
        );
        for (chart, sense) in [(creased.clone(), true), (creased.transposed(), false)] {
            let (mut body, top) = topped(chart, geom_brep::FaceSense::of_same_sense(sense));
            let mid = split_top(&mut body, |p| p.x == 0.0);
            let got = resolve(&body, mid, sector_of(&body, mid, top), band());
            let n = got
                .unwrap_or_else(|e| panic!("sense {sense}: {e:?}"))
                .at_vertex
                .tangent();
            assert!(
                (n.z.abs() - 1.0).abs() < 1e-12 && n.x.abs() < 1e-12 && n.y.abs() < 1e-12,
                "sense {sense}: {n:?}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod apex_half_rows {
    use super::*;

    /// **The sweep's sense, stated, is the one measured**: `n × r` against
    /// `axis × r` at rulings `r` round the cone, `n` the outward normal as the
    /// chart and the sense give it at a point of `r`; on both halves and in
    /// both senses. A slope that leans from its ruling as far as the other half
    /// names that ruling, and one that leans down the axis names none.
    #[test]
    fn the_sweep_stated_is_the_sweep_measured() {
        let axis = UnitVec3::along(Vec3::new(0.3, -0.8, 0.5));
        let across = Vec3::new(0.8, 0.3, 0.0);
        let at = Point3::new(1.0, 2.0, -3.0);
        for (alpha, sense) in [0.2, 0.8, 1.4]
            .into_iter()
            .flat_map(|alpha| [true, false].map(|sense| (alpha, sense)))
        {
            let sense = geom_brep::FaceSense::of_same_sense(sense);
            let up = ConeApex::stated(at, axis, alpha, across, sense);
            for cone in [up, up.mirrored()] {
                for turn in 0..7 {
                    let r = cone.ruling_from(across, f64::from(turn));
                    assert!(r.dot(cone.nappe_axis().get()) > 0.0, "{cone:?}: {r:?}");
                    let chart = geom_brep::implicit_gradient(&cone.surface(), at + r);
                    let n = OutwardNormal::from_chart(chart.normalize(), sense).vec();
                    let measured = n.cross(r).dot(axis.get().cross(r));
                    assert!(measured * cone.sweep() > 0.0, "{cone:?}: {measured}");
                    assert!((cone.normal_along(r).vec() - n).norm() < 1e-12);
                    let leaning = UnitVec3::along(r - cone.nappe_axis().get() * 2.0);
                    let got = left(cone.rulings(), None, leaning.get()).unwrap();
                    assert!((got - r).norm() < 1e-12, "{cone:?}: {got:?}");
                }
            }
        }
    }
    /// The band at an ε of 1e-9, over which the rows' figures are stated.
    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// How far the rows' edges run.
    const LONG: f64 = 0.5;

    /// The ruling an edge leaves along by `slope`, between two circles.
    fn left(
        circle: RulingCircle<f64>,
        other: Option<RulingCircle<f64>>,
        slope: Vec3<f64>,
    ) -> Result<Vec3<f64>, ApexUnread> {
        let slope = UnitVec3::along(slope);
        let extent = geom_core::test_support::fixture_lever(LONG);
        let ruling = circle.left_by(other, slope, extent, band())?;
        Ok(ruling.get())
    }

    /// The circle of the rulings that stand `alpha` from `about`.
    fn circle(about: Vec3<f64>, alpha: f64) -> RulingCircle<f64> {
        let (sin, cos) = alpha.sin_cos();
        let about = UnitVec3::along(about);
        RulingCircle { about, sin, cos }
    }

    /// `v` turned by `angle` about the unit `about`.
    fn turned(v: Vec3<f64>, about: Vec3<f64>, angle: f64) -> Vec3<f64> {
        let (sin, cos) = angle.sin_cos();
        v * cos + about.cross(v) * sin + about * (about.dot(v) * (1.0 - cos))
    }

    /// The ruling at azimuth 0 of the cone up `z` of half-angle `alpha`, and
    /// the way round it there.
    fn at_zero(alpha: f64) -> (Vec3<f64>, Vec3<f64>) {
        let ruling = Vec3::new(alpha.sin(), 0.0, alpha.cos());
        (ruling, Vec3::unit_y())
    }

    /// **An edge between two faces that cross along a ruling leaves along it,
    /// from whichever face it is read, and its slope's error is not in it**:
    /// a cone and a plane through that ruling, and two cones that share it,
    /// the slope leaning 0.25 rad every way. Red where the ruling is read at
    /// the slope's azimuth.
    #[test]
    fn an_edge_leaves_along_the_ruling_its_faces_share() {
        for alpha in [0.5, 1.4] {
            let (r, round) = at_zero(alpha);
            let cone = circle(Vec3::unit_z(), alpha);
            let steps = (1..12).map(|k| f64::from(k) * 0.25);
            let planes = steps.clone().map(|by| {
                let normal = turned(round, r, by);
                RulingCircle::of_plane(UnitVec3::along(normal))
            });
            let cones = steps.map(|by| circle(turned(r, turned(round, r, by), 0.9), 0.9));
            // The other ruling shared is this one's mirror image in the plane
            // of the two axes, and stands clear of every slope.
            let clear = |other: &RulingCircle<f64>| {
                let across = cone.about.get().cross(other.about.get()).normalize();
                2.0 * r.dot(across).abs() > 0.6
            };
            let others: Vec<_> = planes.chain(cones).filter(clear).collect();
            assert!(others.len() > 8, "{alpha}: {}", others.len());
            for other in others {
                for lean in 0..12 {
                    let aside = turned(round, r, f64::from(lean) * 0.5);
                    let slope = r * 0.25_f64.cos() + aside * 0.25_f64.sin();
                    for (one, two) in [(cone, other), (other, cone)] {
                        let got = left(one, Some(two), slope).unwrap();
                        let off = (got - r).norm();
                        assert!(off < 1e-12, "{alpha}, {other:?}, {lean}: {off}");
                    }
                }
            }
        }
    }

    /// **Where the faces barely cross, their crossing says nothing of where
    /// the edge runs**: two cones about axes 4e-8 rad apart, an edge within ε
    /// of both all the way round, and leaving a quarter-turn from where they
    /// cross. Red where the crossing is given whenever there is one: the edge
    /// then reads past a neighbour a tenth of a turn off.
    #[test]
    fn faces_that_barely_cross_leave_the_edge_where_its_slope_is() {
        let (r, _) = at_zero(1.0);
        let cone = circle(Vec3::unit_z(), 1.0);
        let other = circle(Vec3::new(4e-8, 0.0, 1.0), 1.0);
        for (one, two) in [(cone, other), (other, cone)] {
            let got = left(one, Some(two), r).unwrap();
            assert!((got - r).norm() < 1e-7, "{got:?}");
        }
    }

    /// **Apexes that stand 0.6 ε apart do not move a crossing that is
    /// given by more than the root of ε over the edge's length**: each such
    /// step, along an axis or across it, moves a face's circle at the edge's
    /// far end by up to 0.6 ε over that length.
    #[test]
    fn apexes_a_part_of_eps_apart_hardly_move_the_ruling_given() {
        let (r, round) = at_zero(0.8);
        let step = 0.6e-9 / LONG;
        let most = (1e-9 / LONG).sqrt();
        let moved = |c: RulingCircle<f64>, by: f64| circle(c.about.get(), c.cos.acos() + by);
        let mut taken = 0;
        // From a tangent plane to one that crosses the cone squarely.
        for k in 0..=60 {
            let off_tangent = 10_f64.powf(-6.0 + f64::from(k) * 0.1);
            let outward = r.cross(round);
            let cone = circle(Vec3::unit_z(), 0.8);
            let plane = RulingCircle::of_plane(UnitVec3::along(turned(outward, r, off_tangent)));
            // A slope clear of the ruling's own midway point.
            let slope = r + round * (0.1 * off_tangent.sin());
            let slope = [slope, r - round * (0.1 * off_tangent.sin())]
                .into_iter()
                .map(|s| (s, left(cone, Some(plane), s)))
                .filter_map(|(s, got)| Some((s, got.ok()?)))
                .find(|(_, got)| (*got - r).norm() < 1e-9);
            let Some((slope, got)) = slope else { continue };
            for (a, b) in [(step, 0.0), (-step, 0.0), (0.0, step), (0.0, -step)] {
                // A step may leave the crossing in band, which refuses.
                let near = left(moved(cone, a), Some(moved(plane, b)), slope);
                let Ok(near) = near else { continue };
                let off = (near - got).norm();
                assert!(off <= most, "{off_tangent}: {off} past {most}");
                taken += 1;
            }
        }
        assert!(taken > 100, "{taken}");
    }

    /// **A slope that chooses no ruling refuses**: one down the axis or a
    /// rounding off it, and one midway between the two rulings shared. Red
    /// where the slope's azimuth is read as it comes.
    #[test]
    fn a_slope_that_chooses_no_ruling_refuses() {
        let (r, _) = at_zero(0.5);
        let cone = circle(Vec3::unit_z(), 0.5);
        for off in [0.0, 1e-16, 1e-11, 1e-9, 1e-8] {
            for along in [1.0, -1.0] {
                let slope = Vec3::new(0.0, off, along);
                let got = left(cone, None, slope);
                assert!(matches!(got, Err(ApexUnread::NoRuling { .. })), "{got:?}");
            }
        }
        // The plane through the axis shares two opposite rulings.
        let plane = RulingCircle::of_plane(UnitVec3::along(Vec3::unit_y()));
        for (slope, chosen) in [(r, true), (Vec3::unit_z(), false)] {
            let got = left(cone, Some(plane), slope);
            assert_eq!(got.is_ok(), chosen, "{got:?}");
        }
    }
    /// **Each of an apex's unread readings says what it is**, in the
    /// Boolean's words and in the split's, and stands in band where a finer
    /// tolerance may answer it and as a limit where none does.
    #[test]
    fn an_apex_unread_says_why() {
        use geom_core::ladder::Refusal;
        let aslant = left(circle(Vec3::unit_z(), 0.5), None, Vec3::new(0.0, 6e-9, 1.0));
        let Err(ApexUnread::NoRuling {
            diag: Some(in_band),
        }) = aslant
        else {
            panic!("in band of the axis: {aslant:?}")
        };
        let (half, both, ruling) = (
            "so nearly level with the tip",
            "both sides of the tip",
            "names no one straight line of the cone",
        );
        for (why, says, stands) in [
            (
                ApexUnread::HalfInBand { diag: in_band },
                half,
                Refusal::of_apex(),
            ),
            (ApexUnread::BothHalves, both, Refusal::Limit),
            (ApexUnread::NoRuling { diag: None }, ruling, Refusal::Limit),
            (
                ApexUnread::NoRuling {
                    diag: Some(in_band),
                },
                ruling,
                Refusal::of_apex(),
            ),
        ] {
            let (face, vertex) = (FaceKey::default(), VertexKey::default());
            let split = crate::SplitReduceError::ConeApexUnread { vertex, face, why }.to_string();
            let operand = crate::Operand::A;
            let boolean = crate::BooleanError::ConeApexUnread { operand, face, why }.to_string();
            for said in [split, boolean] {
                assert!(said.contains(says) && said.contains("Recourse: "), "{said}");
            }
            assert_eq!(why.standing(), stands, "{why:?}");
        }
    }
}
