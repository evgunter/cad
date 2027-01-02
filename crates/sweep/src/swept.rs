//! The lowering every profile sweep shares: the swept-traversal record
//! and the builder that fills it, the carrier class of one swept
//! segment, the sketch-level quantities derived from it (apex, span,
//! turn-signed axis), the arc material-side rule, a sliver join's
//! sentence, the edge spec a
//! placed segment mints, the cap-plane point list, the cosurface
//! decision, and the two crate-wide accessors (the classification
//! funnel, a face's surface key).
//!
//! This module is a sibling of the sweep verbs, not a member of one:
//! its consumers are `extrude`, `revolve` and `loft`, and a core
//! hosted inside one of its consumers is the shape that drifts.
//!
//! What is deliberately NOT here: anything a verb decides
//! differently. The **wall-orientation sense** is per-verb, and the
//! split is by segment kind: on ARC walls every verb that has them
//! reads the canonical turn, which is why that arm is here as
//! [`centre_on_material_side`] and is called from both verbs rather
//! than spelled twice. On LINE walls they diverge and no body is
//! shared — extrude's face outward by construction and are always `true`, revolve's
//! read a canonical Δz (cylinder, cone) or Δr (plane annulus), and
//! loft is uniform `true`. The **strut carrier** is per-verb: a
//! translation trajectory is a line, a rotation trajectory is a
//! circle, and the two specs agree on neither arity, carrier nor
//! `MappedCurve` variant.
//!
//! The **swept-traversal builder** is not in that list: it is here.
//! [`swept_segments`] is the one place a validated loop is relabelled
//! into traversal order, forward or reversed, and [`SweptSeg`] the
//! record it fills, its kind carrying the segment's recorded directions
//! and a line's recorded length through the relabelling ([`Traversed`]),
//! which every door reads ([`sketch_direction`]). Each verb still decides *whether* to reverse for
//! its own reason — extrude for `w·n < 0`, revolve for θ > 0, loft
//! never — but the relabelling is one rule with one implementation.
//! Extrude needs one field more than the record carries, and takes it
//! the way [`SweptChord`] prescribes: its own record
//! (`extrude::WallSeg`) wraps these fields and adds the orientation
//! bit, and every shared body below reads it through the trait, so no
//! shared body can see that bit.
//!
//! **One qualifier, and it is load-bearing: `from a validated loop`.**
//! `revolve::tube` mints its two-arc traversal directly from the
//! caller's intent values, because its whole purpose is to store the
//! given centre and radii bit-exactly, with no loop to validate — so it
//! cannot take a `ValidatedLoop` and cannot come through here. It
//! applies the same reversal convention by hand and
//! **says so at its own site**; that marker is the only thing tying
//! the two together, and it is deliberately not deleted.

use core::convert::Infallible;

use geom::{Curve3, Surface};
use geom_brep::{
    EdgeCurveSpec, EdgeDescriptionSpec, MappedCurve, MappedSource, MustCarryDescription,
    SketchSegment, WedgeRefusal,
};
use geom_core::decision::{Escalation, Names};
use geom_core::{
    Affine3, Arc2, ArcSweep, Band, Decide, Ellipse2, Indeterminate, Margin, MarginDiag, Point2,
    Point3, Real, RigidMotion, RigidMotionError, Sign, Tol, UnitVec2, UnitVec3, Vec3,
    scalar_map::{MapScalar, resting_on, slope_resting_on},
};
use profile::SegmentKind;
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite, MevSite};
use topo::{Body, EdgeKey, EulerOpError, FaceKey, HalfEdgeKey, SurfaceKey};

/// Where a copy of the sketch stands: its placement, then for a
/// revolve's far copy the turn about the revolution axis.
///
/// A point is placed and then turned on its offset from the axis
/// ([`Affine3::rotate_point_about_unit_axis`]'s spelling, W1 in
/// `crates/geom-core/README.md`). A description that carries a
/// placement rather than a point carries [`Placing::map`], the turn
/// composed into the placement once.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Placing<T: Real> {
    /// The rigid frame the copy is placed by: a sketch plane's frame, or
    /// one a rigid motion carried (an extrude's translated copy).
    motion: RigidMotion<T>,
    /// `motion` as the placement map ([`RigidMotion::to_affine`]), the
    /// map a point and a description are placed through.
    place: Affine3<T>,
    turn: Option<Turn<T>>,
}

/// A revolve's turn: the axis point, the axis witness and the angle a
/// point and a direction are turned by
/// ([`Affine3::rotate_point_about_unit_axis`], W1's spelling), and the
/// same rotation minted anchored at the axis point, which turns a
/// placement.
///
/// It holds the axis as a decided unit direction ([`UnitVec3`]) beside its
/// point, minted once where the turn is built and carried here as the
/// value the rotation takes; a [`geom::Line`] would hold the same pair
/// with an arc-length parameter the turn has no use for.
#[derive(Clone, Copy, Debug)]
struct Turn<T: Real> {
    origin: Point3<T>,
    axis: UnitVec3<T>,
    angle: T,
    anchored: RigidMotion<T>,
}

impl<T: Real> From<RigidMotion<T>> for Placing<T> {
    fn from(motion: RigidMotion<T>) -> Self {
        Placing {
            motion,
            place: motion.to_affine(),
            turn: None,
        }
    }
}

impl<T: Real> Placing<T> {
    /// `place`, then the turn by `angle` about the axis through
    /// `origin` along `dir`, both rigid motions by construction.
    ///
    /// # Errors
    ///
    /// The mint's refusal of an angle or axis point that is not a
    /// finite number.
    pub(crate) fn turned(
        motion: RigidMotion<T>,
        origin: Point3<T>,
        dir: UnitVec3<T>,
        angle: T,
    ) -> Result<Self, RigidMotionError> {
        Ok(Placing {
            motion,
            place: motion.to_affine(),
            turn: Some(Turn {
                origin,
                axis: dir,
                angle,
                anchored: RigidMotion::rotation_about_axis(origin, dir, angle)?,
            }),
        })
    }

    /// Whether a turn follows the placement.
    pub(crate) fn is_turned(self) -> bool {
        self.turn.is_some()
    }

    /// The placement a description carries: the turn composed into
    /// `place`.
    pub(crate) fn map(self) -> Affine3<T> {
        match self.turn {
            None => self.place,
            Some(turn) => turn.anchored.to_affine() * self.place,
        }
    }

    /// A sketch direction carried by the station's frame: the `u` of
    /// the station's frame turned onto `d` ([`RigidMotion::spun_onto`],
    /// then carried by the turn), so it is [`Self::frame_onto`]'s `u`
    /// by one rule, each move taken to its nearest rotation with its
    /// frame. The placement and the turn are rigid, so
    /// a unit direction comes out unit, and the result carries that as
    /// its type ([`Unit3`]); nothing is re-derived from placed points.
    pub(crate) fn direction(self, d: UnitVec2<T>) -> Unit3<T> {
        Unit3(self.carry_frame(self.motion.spun_onto(d)).u())
    }

    /// **The station's frame**: the rigid frame this placing's
    /// placement is ([`RigidMotion::to_affine`] of it), carried by the
    /// turn where there is one ([`RigidMotion::carried_by`]). A rigid
    /// image of a rigid frame, so nothing is decided.
    pub(crate) fn frame(self) -> RigidMotion<T> {
        self.carry_frame(self.motion)
    }

    /// **The station's frame turned onto a unit sketch direction** the
    /// sweep holds as one ([`UnitVec2`]), turned about its normal with
    /// nothing normalized ([`RigidMotion::spun_onto`]), then carried by
    /// the turn: its `u` is [`Self::direction`] of that direction, node
    /// for node, and its `w` the station's normal. A line's wall is
    /// turned onto its recorded director or its right normal, and an
    /// arc's carrier and wall onto its recorded start radial.
    pub(crate) fn frame_onto(self, d: UnitVec2<T>) -> RigidMotion<T> {
        self.carry_frame(self.motion.spun_onto(d))
    }

    /// A frame of the placed copy carried by the turn, or as it is when
    /// there is none.
    pub(crate) fn carry_frame(self, frame: RigidMotion<T>) -> RigidMotion<T> {
        match self.turn {
            None => frame,
            Some(turn) => frame.carried_by(turn.anchored),
        }
    }

    /// A sketch point placed, then turned.
    pub(crate) fn point(self, p: Point2<T>) -> Point3<T> {
        let placed = self.place.transform_point(Point3::new(p.x, p.y, T::zero()));
        match self.turn {
            None => placed,
            Some(turn) => {
                Affine3::rotate_point_about_unit_axis(turn.origin, turn.axis, turn.angle, placed)
            }
        }
    }
}

/// The classification funnel of this shared lowering, and of `extrude`
/// and `revolve` above it (the `geom-brep` pattern).
///
/// Delegates to the unified recorder funnel
/// [`geom_core::k_stats::decide`], so every decision's predicate name
/// reaches the margin-telemetry recorder. The name is a parameter —
/// each verb keeps its own predicate names through one shared body.
///
/// **This is not the crate's only funnel, nor its only door to the
/// recorder**, and the population is a grep rather than a list here:
/// `rg 'geom_core::k_stats::decide' crates/sweep/src` catches every
/// module that reaches the recorder, because the only two ways to
/// reach it are that path written out at the call site and that path
/// imported at the top of a module — the second is why grepping for
/// `decide(` instead finds neither this funnel's callers nor
/// `revolve::tube`'s four. It over-catches by the doc comments that
/// name the funnel, which are prose, not calls; that is the price of
/// having no false negatives.
///
/// There is a **third path**, and the grep does not see it: a
/// `geom-brep` predicate this crate calls records under its own name,
/// from its own crate. `geom_brep::classify_dihedral`,
/// `geom_brep::Tangency::pairing` and — since FILLET-H6 hoisted the
/// must-carry rule out of two hand-rolled spellings here —
/// `geom_brep::tangent_second_order` each reach the recorder that way,
/// so `geom_brep::WedgeRead::Arm`, `geom_brep::WedgeRead::Wedge`, `geom_brep::WedgeRead::MaterialSide` and
/// `geom_brep::WedgeRead::SecondOrder` appear in this crate's K stream with no
/// `k_stats::decide` anywhere in `crates/sweep/src` to grep for. That
/// is the intended shape (one home per predicate, wherever the
/// predicate lives), not a leak — but a reader counting this crate's
/// recorder sites from the command above will undercount by it.
/// Stated as the command plus its one blind spot, rather than as a
/// count or a list of names.
pub(crate) fn decide<T: Decide, N: Names>(
    name: N,
    margin: Margin<T>,
    band: Band,
) -> Result<Sign, N::Escalation> {
    geom_core::k_stats::decide(name, margin, band)
}

/// [`decide`], keeping the reporting margin the classifier decided on,
/// for a refusal that quotes the value it refused
/// ([`geom_core::k_stats::decide_reported`]). Classification and
/// recording are [`decide`]'s.
pub(crate) fn decide_reported<T: Decide, N: Names>(
    name: N,
    margin: Margin<T>,
    band: Band,
) -> Result<geom_core::Decided, N::Escalation> {
    geom_core::k_stats::decide_reported(name, margin, band)
}

geom_core::decisions! {
    /// Whether two adjacent swept walls share one surface, one decision
    /// per verb and segment kind, so the K stream meters each apart.
    pub enum CosurfaceRead {
        /// An extrude's two line walls: the chords are collinear.
        SidePlanes,
        /// An extrude's two arc walls: the arcs' carriers are one circle.
        SideCylinders,
        /// A revolve's two line walls: the chords are collinear.
        WallLines,
        /// A revolve's two arc walls: the arcs' carriers are one circle, or
        /// one ellipse.
        WallArcs,
    }
}

/// The two decisions one verb's cosurface reading takes, handed to the
/// shared body by its caller.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CosurfaceRows {
    /// Line against line (chord collinearity).
    lines: CosurfaceRead,
    /// Arc against arc, both of circles or both of ellipses (carrier
    /// identity).
    arcs: CosurfaceRead,
}

/// The extrude's side walls.
pub(crate) const SIDE_COSURFACE: CosurfaceRows = CosurfaceRows {
    lines: CosurfaceRead::SidePlanes,
    arcs: CosurfaceRead::SideCylinders,
};

/// The revolve's walls.
pub(crate) const WALL_COSURFACE: CosurfaceRows = CosurfaceRows {
    lines: CosurfaceRead::WallLines,
    arcs: CosurfaceRead::WallArcs,
};

/// Whether an arc's carrier centre lies on the material side of its
/// chord, from the segment's CANONICAL turn: `true` exactly when it is
/// counterclockwise.
///
/// The profile's canonical winding is material-left (outers
/// counterclockwise, holes clockwise) and a counterclockwise arc curves
/// around its centre, so the centre is left of the chord — the material
/// side — exactly when the canonical turn is counterclockwise. Concavity is a
/// property of the 2-D region against the carrier alone, so the sweep
/// direction never enters; callers pass a canonical turn, never a swept
/// one. Decided here once rather than at each consumer, which is the
/// reason this is a function and not a rule each verb spells for itself.
pub(crate) fn centre_on_material_side(canonical_turn: ArcSweep) -> bool {
    matches!(canonical_turn, ArcSweep::Ccw)
}

/// A sliver join's or rim's sentence, `what` naming the edge, by the
/// rung of its wedge that escalated: the class could call it neither a
/// corner nor smooth; the rest leave a question of its corner or of its
/// smooth faces undecided, in the coincidence levers its payload's own
/// sentence ends in. A limit of the kernel's reading
/// ([`geom_brep::WedgeRung::is_chart_limit`]) is no margin of the edge's,
/// so it ends at `at` as one and offers no lever. Where the caller has a
/// `lever` of its own, a corner's question ends in it, along the whole edge
/// too: what the reading cannot carry between two stations is then the
/// wall's bend, which the lever eases.
pub(crate) fn sliver_text(
    f: &mut core::fmt::Formatter<'_>,
    what: &str,
    escalation: geom_brep::WedgeEscalation,
    lever: Option<&'static str>,
    at: Option<geom_brep::recourse::ReadAt>,
) -> core::fmt::Result {
    use geom_brep::WedgeRung;
    let source = &escalation.diag();
    let station = escalation
        .station()
        .map_or_else(String::new, |i| format!(" at sample {i}"));
    let question = match escalation.rung() {
        WedgeRung::Arm | WedgeRung::Wedge if lever.is_some() => {
            format!("whether {what} is a corner or smooth{station}")
        }
        WedgeRung::Span if lever.is_some() => {
            format!("whether {what} is a corner or smooth along all of it")
        }
        WedgeRung::Arm | WedgeRung::Wedge => {
            return write!(
                f,
                "{what} is neither a definite corner nor definitely smooth{station}: {source}"
            );
        }
        WedgeRung::Normal => format!("whether the spline face at {what} has one normal{station}"),
        WedgeRung::Image => format!(
            "where {what} lies on its spline face's chart{station}, which the kernel does not yet \
             read"
        ),
        WedgeRung::Span => format!(
            "whether the faces at {what} meet the same way along all of it, between the points \
             it is read at, which no reading of the whole edge decides there"
        ),
        WedgeRung::Sign => format!("whether the corner at {what} is convex or concave{station}"),
        WedgeRung::Pairing => {
            format!("whether the material of the smooth faces at {what} lies on one side{station}")
        }
        WedgeRung::Bend => {
            format!("whether the faces at {what} curve apart there or share their curvature")
        }
        WedgeRung::End => format!("whether the faces at {what} close a cusp or a slit{station}"),
    };
    let eased = escalation.rung() == WedgeRung::Span && lever.is_some();
    let ending = if escalation.rung().is_chart_limit() && !eased {
        at.and_then(|at| escalation.limit_ending(at))
    } else {
        let lever = lever.unwrap_or(geom_core::COINCIDENCE_RECOURSE);
        Some(source.ending(lever).to_string())
    };
    write!(
        f,
        "{}",
        geom_brep::recourse::undecided_at(source, question, ending)
    )
}

/// **What a verb's traversal holds of an ellipse arc**, said by a type: the
/// arc itself ([`SweptEllipse`]) where the verb builds its wall, and
/// nothing ([`Infallible`]) where it refuses, so no body below a refusing
/// verb's traversal can meet one. [`Self::admit`] is the one crossing.
pub(crate) trait EllipseArm<T: Real>: Copy + core::fmt::Debug {
    /// What the verb answers of an ellipse arc in place of a traversal.
    type Refused;
    /// Canonical segment `segment_index`'s ellipse arc, where the verb
    /// takes it.
    ///
    /// # Errors
    ///
    /// The verb's refusal of it.
    fn admit(arc: SweptEllipse<T>, segment_index: usize) -> Result<Self, Self::Refused>;
    /// The arc.
    fn get(self) -> SweptEllipse<T>;
    /// This arc rewritten.
    fn map(self, f: impl FnOnce(SweptEllipse<T>) -> SweptEllipse<T>) -> Self;
}

impl<T: Real> EllipseArm<T> for Infallible {
    type Refused = EllipseUnbuilt;
    fn admit(_: SweptEllipse<T>, segment_index: usize) -> Result<Self, EllipseUnbuilt> {
        Err(EllipseUnbuilt { segment_index })
    }
    fn get(self) -> SweptEllipse<T> {
        match self {}
    }
    fn map(self, _: impl FnOnce(SweptEllipse<T>) -> SweptEllipse<T>) -> Self {
        self
    }
}

impl<T: Real> EllipseArm<T> for SweptEllipse<T> {
    type Refused = Infallible;
    fn admit(arc: SweptEllipse<T>, _: usize) -> Result<Self, Infallible> {
        Ok(arc)
    }
    fn get(self) -> SweptEllipse<T> {
        self
    }
    fn map(self, f: impl FnOnce(SweptEllipse<T>) -> SweptEllipse<T>) -> Self {
        f(self)
    }
}

/// An ellipse arc, as [`SegmentKind::Ellipse`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct SweptEllipse<T: Real> {
    /// The carrier and the signed sweep of the anomaly.
    pub(crate) ellipse: Ellipse2<T>,
    /// Which way the arc winds.
    pub(crate) turn: ArcSweep,
    /// The phases at the start and at the end.
    pub(crate) phases: [UnitVec2<T>; 2],
}

/// **The kinds a sweep builds a wall of**, held as a validated segment's
/// [`SegmentKind`] holds them. `E` says whether an ellipse arc is one
/// ([`EllipseArm`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum SweptKind<T: Real, E = Infallible> {
    /// A line, as [`SegmentKind::Line`].
    Line {
        /// The director and length.
        stride: profile::Stride<T>,
    },
    /// A circular arc, as [`SegmentKind::Arc`].
    Arc {
        /// The carrier and the signed sweep.
        arc: Arc2<T>,
        /// Which way the arc winds.
        turn: ArcSweep,
        /// The unit radials at the start and at the end.
        radials: [UnitVec2<T>; 2],
    },
    /// An ellipse arc, where the verb builds its wall.
    Ellipse(E),
}

/// A canonical segment is an ellipse arc, whose wall the verb does not
/// build yet: each door names the loop and refuses in its own error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EllipseUnbuilt {
    /// The segment's canonical index in its loop.
    pub(crate) segment_index: usize,
}

/// What a sweep that builds no ellipse arc's wall says of one, after naming
/// the segment.
pub(crate) const ELLIPSE_UNBUILT: &str = "is an ellipse arc, whose wall the kernel does not build yet, so a valid profile refuses \
     here too. Recourse: draw that side with lines and circular arcs";

impl<T: Real, E: EllipseArm<T>> SweptKind<T, E> {
    /// Canonical segment `segment_index`'s kind, as a sweep reads it.
    ///
    /// # Errors
    ///
    /// The verb's refusal of an ellipse arc ([`EllipseArm::admit`]).
    pub(crate) fn of(kind: SegmentKind<T>, segment_index: usize) -> Result<Self, E::Refused> {
        Ok(match kind {
            SegmentKind::Line { stride } => Self::Line { stride },
            SegmentKind::Arc { arc, turn, radials } => Self::Arc { arc, turn, radials },
            SegmentKind::Ellipse {
                ellipse,
                turn,
                phases,
            } => Self::Ellipse(E::admit(
                SweptEllipse {
                    ellipse,
                    turn,
                    phases,
                },
                segment_index,
            )?),
        })
    }
}

/// A carrier class in SWEPT traversal order: the validated
/// kind ([`SweptKind`]) as a traversal carries it, its sweep, turn and
/// recorded directions the traversal's — the sweep negated, the turn
/// flipped, a director negated and an arc's radials swapped where the
/// traversal runs the canonical segment backwards.
///
/// A type of its own, not the canonical kind: a validated segment's
/// kind is oriented by the profile's canonical winding, and a body that
/// reads a traversal's orientation must not be handed that one. The
/// mints are the two traversals below, [`Traversed::half_turn`] and
/// [`SweptSeg::of_leg`], which take no validated kind, so a canonical
/// kind reaches a traversal's reader through [`swept_segments`] or not at
/// all.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Traversed<T: Real, E = Infallible>(SweptKind<T, E>);

impl<T: Real, E: EllipseArm<T>> Traversed<T, E> {
    /// A canonical kind traversed forward: itself.
    fn forward(kind: SweptKind<T, E>) -> Self {
        Self(kind)
    }

    /// A canonical kind traversed backward: a line's director negated;
    /// an arc's carrier kept, its sweep reversed ([`Arc2::reversed`]),
    /// its turn flipped and its two radials swapped, and an ellipse arc's
    /// phases likewise. Nothing turns, so the directions stay the ones the
    /// profile recorded.
    ///
    /// Every variant answered by name, so a new sweep-bearing kind
    /// stops this compiling until its reversal is written here.
    fn backward(kind: SweptKind<T, E>) -> Self {
        Self(match kind {
            SweptKind::Arc {
                arc,
                turn,
                radials: [start, end],
            } => SweptKind::Arc {
                arc: arc.reversed(),
                turn: turn.reversed(),
                radials: [end, start],
            },
            SweptKind::Line { stride } => SweptKind::Line {
                stride: stride.reversed(),
            },
            SweptKind::Ellipse(arc) => SweptKind::Ellipse(arc.map(
                |SweptEllipse {
                     ellipse,
                     turn,
                     phases: [start, end],
                 }| SweptEllipse {
                    ellipse: ellipse.reversed(),
                    turn: turn.reversed(),
                    phases: [end, start],
                },
            )),
        })
    }

    /// This traversal run the other way: the reversal involution
    /// [`swept_segments`] applies to a canonical kind, applied to a
    /// traversed one (an arc's sweep negated and its turn flipped, the
    /// carrier kept). On a collapsed run ([`Self::continued`],
    /// `revolve::full` reverses one) it swaps what the run carries: the
    /// reversed run's start radial is the last member's end radial, so
    /// it misses the run's carrier at its start by up to the cosurface
    /// margin, and a line run's director is the first member's,
    /// negated. (`profile::ConstructedSegment::reversed` reverses segment
    /// by segment, never a run, so a constructed loop's directions are
    /// each segment's own, negated or swapped exactly.)
    pub(crate) fn reversed(self) -> Self {
        Self::backward(self.0)
    }

    /// The half turn about `centre` of radius `radius`, traversed in
    /// the sense `turn` from the vertex the unit `radial` points at —
    /// for a builder with no validated loop to traverse
    /// (`revolve::tube`, which stores its caller's centre and radius).
    /// It takes no kind, so a canonical one cannot pass through it: the
    /// traversal is built here, in `turn`'s own orientation. A half turn
    /// ends on the opposite radial, `−radial`, whatever its sense, so
    /// both radials are the caller's construction and nothing divides.
    ///
    /// The half-turn is spelled as the arc lowering spells a unit-bulge
    /// arc's sweep (`4·atan 1`), not as `T::pi()`: the certifier samples
    /// it at fractions `i/8`, and the symbolic tier folds the trig of
    /// `q·atan 1` in closed form (rule D) where a fraction of `π` other
    /// than a half-multiple stays an atom.
    pub(crate) fn half_turn(
        centre: Point2<T>,
        radius: T,
        turn: ArcSweep,
        radial: UnitVec2<T>,
    ) -> Self {
        let half = Arc2 {
            centre,
            radius,
            sweep: T::from_f64(4.0) * T::one().atan(),
        };
        let arc = match turn {
            ArcSweep::Cw => half.reversed(),
            ArcSweep::Ccw => half,
        };
        Self(SweptKind::Arc {
            arc,
            turn,
            radials: [radial, -radial],
        })
    }

    /// The run this traversal continues into `next` on one carrier
    /// (a collapsed run, [`collapse_runs`]): a line keeps ITS director
    /// and its length is the two summed ([`profile::Stride::continued`]);
    /// an arc keeps ITS centre, radius, turn and start radial —
    /// `next`'s carrier is the same one only within the cosurface
    /// margin — its sweep is the two summed (same turn, so same sign),
    /// and its end radial is `next`'s, the one recorded at the run's
    /// stored last endpoint. The end the run's carrier implies
    /// therefore differs from that endpoint by at most the margin plus
    /// rounding; the collapsed segment keeps the stored endpoint, and
    /// certification meters the carrier against it. The same holds of
    /// the end radial: it is `next`'s, about `next`'s centre, so
    /// `centre + radius·end` with the run's own centre and radius misses
    /// the stored last endpoint by up to the cosurface margin. A pair of
    /// different kinds is no run: the cosurface verdict never joins
    /// one. A line run's carried director is its first member's and its
    /// length the members' summed: the cosurface verdict admits a
    /// near-collinear pair within the band, so the director can differ
    /// from the run's chord `a_first → b_last` by about margin/ℓ, and the
    /// end it reaches from the stored last endpoint by about the margin.
    /// A door takes the stored endpoint for the run's vertex and the
    /// stride for its carrier and wall (the certifier meters the one
    /// against the other); the revolve's line wall, which must pass
    /// through both vertices, reads the endpoints. An ellipse arc is
    /// continued as a circle's is, its end phase the one of `next`'s end
    /// on ITS carrier: the two may measure their anomalies from different
    /// principal directions.
    pub(crate) fn continued(self, next: Self) -> Self {
        Self(match (self.0, next.0) {
            (SweptKind::Line { stride }, SweptKind::Line { stride: more }) => SweptKind::Line {
                stride: stride.continued(more),
            },
            (
                SweptKind::Arc {
                    arc,
                    turn,
                    radials: [start, _],
                },
                SweptKind::Arc {
                    arc: more,
                    radials: [_, end],
                    ..
                },
            ) => SweptKind::Arc {
                arc: Arc2 {
                    sweep: arc.sweep + more.sweep,
                    ..arc
                },
                turn,
                radials: [start, end],
            },
            (SweptKind::Ellipse(arc), SweptKind::Ellipse(more)) => {
                let SweptEllipse {
                    ellipse: next,
                    phases: [_, end],
                    ..
                } = more.get();
                SweptKind::Ellipse(arc.map(|arc| SweptEllipse {
                    ellipse: Ellipse2 {
                        sweep: arc.ellipse.sweep + next.sweep,
                        ..arc.ellipse
                    },
                    phases: [arc.phases[0], arc.ellipse.phase_at(next.on_phase(end))],
                    ..arc
                }))
            }
            _ => unreachable!("a run never joins two kinds"),
        })
    }

    /// This traversal, its carrier one only where `zero` holds
    /// ([`Decide::resting_on`]): a line's director and length, an arc's
    /// circle and sweep, an ellipse arc's ellipse and sweep. The radials
    /// and phases are the vertices' own.
    fn resting_on(self, zero: MarginDiag) -> Self
    where
        T: Decide,
    {
        Self(match self.0 {
            SweptKind::Line { stride } => SweptKind::Line {
                stride: stride.resting_on(zero),
            },
            SweptKind::Arc { arc, turn, radials } => SweptKind::Arc {
                arc: resting_on(&arc, zero),
                turn,
                radials,
            },
            SweptKind::Ellipse(arc) => SweptKind::Ellipse(arc.map(|arc| SweptEllipse {
                ellipse: resting_on(&arc.ellipse, zero),
                ..arc
            })),
        })
    }

    /// The carrier class, in this traversal's orientation.
    pub(crate) fn get(self) -> SweptKind<T, E> {
        self.0
    }
}

impl<T: Real> Traversed<T> {
    /// Part of this arc, from a point on it onward: it keeps its
    /// centre, radius and turn, sweeps `sweep` and takes `radials`, its
    /// unit radials at the part's two ends (a loft's sub-arc piece,
    /// `loft::segment_pieces`, which hands in the arc's own at the
    /// segment's ends and its start radial turned by the cut's angle
    /// between them). A line's part is [`Self::line_part`].
    pub(crate) fn part(self, sweep: T, radials: [UnitVec2<T>; 2]) -> Self {
        Self(match self.0 {
            SweptKind::Line { .. } => unreachable!("a line's part is `line_part`"),
            SweptKind::Arc { arc, turn, .. } => SweptKind::Arc {
                arc: Arc2 { sweep, ..arc },
                turn,
                radials,
            },
        })
    }

    /// Part of this line, `fraction` of its length long from a point on
    /// it onward ([`profile::Stride::part`]): its director kept.
    pub(crate) fn line_part(self, fraction: T) -> Self {
        Self(match self.0 {
            SweptKind::Line { stride } => SweptKind::Line {
                stride: stride.part(fraction),
            },
            SweptKind::Arc { .. } => unreachable!("an arc's part is `part`"),
        })
    }
}

/// The sketch-level chord data this module's lowering reads from a
/// swept segment: endpoints in swept traversal order, and the carrier
/// class (with an arc's carrier and sweep, and the directions the kind
/// records) in that order.
///
/// It is a trait and not just [`SweptSeg`] because a verb may carry
/// more than a swept traversal does — extrude's record adds a
/// wall-orientation bit, derived from the canonical turn, that would
/// be wrong for the other verbs. Everything below this line reads a
/// chord and nothing else; anything a verb adds stays above it.
pub(crate) trait SweptChord<T: Real> {
    /// What the verb holds of an ellipse arc.
    type Ellipse: EllipseArm<T>;
    /// Start point, sketch coordinates.
    fn a(&self) -> Point2<T>;
    /// End point, sketch coordinates.
    fn b(&self) -> Point2<T>;
    /// The carrier class in swept traversal order.
    fn kind(&self) -> Traversed<T, Self::Ellipse>;
    /// This chord with its traversal rewritten by `f`: every chord holds
    /// one [`SweptSeg`].
    fn with_seg(
        self,
        f: impl FnOnce(SweptSeg<T, Self::Ellipse>) -> SweptSeg<T, Self::Ellipse>,
    ) -> Self;
    /// The traversal record.
    fn seg(&self) -> &SweptSeg<T, Self::Ellipse>;
}

/// One segment of a swept loop in swept traversal order, with the
/// canonical indices it came from.
///
/// This is what a swept traversal *is*, for every verb: the canonical
/// loop's chord data relabelled into traversal order. A verb that
/// needs more attaches its own field to its own record and reaches
/// this one through [`SweptChord`] — see `extrude::WallSeg`, whose
/// extra field is the wall face's orientation bit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SweptSeg<T: Real, E = Infallible> {
    /// Start point, sketch coordinates. Vertex `j` of the swept chain
    /// is segment `j`'s start.
    pub(crate) a: Point2<T>,
    /// End point.
    pub(crate) b: Point2<T>,
    /// The carrier class in swept traversal order.
    pub(crate) kind: Traversed<T, E>,
    /// Canonical index of the start vertex. Error reporting only.
    pub(crate) canonical_vertex: usize,
    /// Canonical index of the segment: the index in the loop's
    /// CANONICAL segment slice that this traversal segment retraces.
    ///
    /// Not error reporting only — `extrude::wall_segments` indexes the
    /// canonical slice with it to read the turn that decides a wall
    /// face's orientation, so a wrong value here is wrong geometry,
    /// not a wrong message. It is set from the traversal's own
    /// relabelling below and never from anything else.
    pub(crate) canonical_segment: usize,
}

impl<T: Real, E: EllipseArm<T>> SweptChord<T> for SweptSeg<T, E> {
    type Ellipse = E;
    fn a(&self) -> Point2<T> {
        self.a
    }
    fn b(&self) -> Point2<T> {
        self.b
    }
    fn kind(&self) -> Traversed<T, E> {
        self.kind
    }
    fn with_seg(self, f: impl FnOnce(Self) -> Self) -> Self {
        f(self)
    }
    fn seg(&self) -> &Self {
        self
    }
}

impl<T: Real, E: EllipseArm<T>> SweptSeg<T, E> {
    /// This segment continued into `next` on one carrier: `next`'s end,
    /// the kind [`Traversed::continued`], and this segment's start and
    /// canonical indices (a collapsed run's, [`collapse_runs`]).
    pub(crate) fn continued(self, next: &Self) -> Self {
        Self {
            b: next.b,
            kind: self.kind.continued(next.kind),
            ..self
        }
    }

    /// This segment traversed the other way ([`Traversed::reversed`]),
    /// starting at the vertex whose canonical index is
    /// `canonical_vertex` (this segment's end); it retraces the same
    /// canonical segment.
    pub(crate) fn reversed(self, canonical_vertex: usize) -> Self {
        Self {
            a: self.b,
            b: self.a,
            kind: self.kind.reversed(),
            canonical_vertex,
            canonical_segment: self.canonical_segment,
        }
    }

    /// Segment `j` of the FORWARD traversal of `lp` — canonical segment
    /// `j` as itself, which is what [`swept_segments`] builds for every
    /// `j` when it does not reverse.
    ///
    /// # Errors
    ///
    /// The verb's refusal of an ellipse arc ([`EllipseArm::admit`]).
    pub(crate) fn forward(lp: &profile::ValidatedLoop<T>, j: usize) -> Result<Self, E::Refused> {
        let s = &lp.segments()[j];
        Ok(Self {
            a: s.start,
            b: s.end,
            kind: Traversed::forward(SweptKind::of(s.kind, j)?),
            canonical_vertex: j,
            canonical_segment: j,
        })
    }
}

impl<T: Real> SweptSeg<T> {
    /// Leg `j` of an open chain, forward: no loop, so no canonical winding
    /// and no canonical form, and its vertices are numbered as the chain
    /// has them. `turn` is the sense the caller decided its arc's sweep
    /// has; a line's is not read. Where the chain recorded no radials they
    /// are the ends' offsets from the centre, made unit.
    ///
    /// # Errors
    ///
    /// [`EllipseUnbuilt`], of an ellipse arc.
    pub(crate) fn of_leg(
        leg: &profile::Leg<T>,
        j: usize,
        turn: ArcSweep,
    ) -> Result<Self, EllipseUnbuilt> {
        let kind = match leg.segment {
            profile::ConstructedSegment::Line { stride } => SweptKind::Line { stride },
            profile::ConstructedSegment::Arc { arc, radials } => SweptKind::Arc {
                arc,
                turn,
                radials: radials.unwrap_or_else(|| {
                    [leg.from, leg.to].map(|p| UnitVec2::normalized(p - arc.centre))
                }),
            },
            profile::ConstructedSegment::Ellipse { .. } => {
                return Err(EllipseUnbuilt { segment_index: j });
            }
        };
        Ok(Self {
            a: leg.from,
            b: leg.to,
            kind: Traversed(kind),
            canonical_vertex: j,
            canonical_segment: j,
        })
    }
}

/// **A segment cut at `parts` of its length**, ascending and each
/// strictly inside it: one traversal per stretch, the first from the
/// segment's own start and the last to its own end, every stretch between
/// on the points and radials the two beside it hold. With no cut it is
/// the segment itself.
///
/// A line's point is its stride's part, and an arc's its start turned by
/// the part of its sweep (`Arc2::point_from`), its radial there the start
/// radial turned the same way, so nothing divides.
pub(crate) fn cut_at<T: Real>(seg: SweptSeg<T>, parts: &[T]) -> Vec<SweptSeg<T>> {
    if parts.is_empty() {
        return vec![seg];
    }
    let bounds: Vec<T> = core::iter::once(T::zero())
        .chain(parts.iter().copied())
        .chain(core::iter::once(T::one()))
        .collect();
    let last = bounds.len() - 2;
    bounds
        .windows(2)
        .enumerate()
        .map(|(i, f)| {
            let part = f[1] - f[0];
            let (a, b, kind) = match seg.kind.get() {
                SweptKind::Line { stride } => {
                    let at = |u: T| stride.part(u).end_from(seg.a);
                    (at(f[0]), at(f[1]), seg.kind.line_part(part))
                }
                SweptKind::Arc {
                    arc,
                    radials: [start, end],
                    ..
                } => {
                    let radial = |u: T| arc.radial_from(start, u);
                    let radials = [
                        if i == 0 { start } else { radial(f[0]) },
                        if i == last { end } else { radial(f[1]) },
                    ];
                    (
                        arc.point_from(seg.a, f[0]),
                        arc.point_from(seg.a, f[1]),
                        seg.kind.part(arc.sweep * part, radials),
                    )
                }
            };
            SweptSeg {
                a: if i == 0 { seg.a } else { a },
                b: if i == last { seg.b } else { b },
                kind,
                ..seg
            }
        })
        .collect()
}

/// Builds the swept traversal of one canonical loop: forward, or
/// reversed via the profile crate's reversal involution (endpoints
/// swapped, sweep negated, turn flipped; the carrier kept).
///
/// **The one home of that involution for a validated loop** — every
/// caller that has one comes through here. Each verb reverses for its
/// own reason (extrude for `w·n < 0`, revolve for θ > 0, loft never),
/// but the relabelling itself is one rule, and reversal is a
/// relabelling only: the carrier class is carried through, never
/// re-decided from scalar data. Swept segment `j` retraces canonical
/// segment `n − 1 − j`, and swept vertex `j` is canonical vertex
/// `(n − j) mod n`: the relabelling `profile` reverses its own loops by
/// (its crate-private `retraced_chain`), written here over a validated
/// loop's segments.
///
/// **The qualifier is not a hedge.** `revolve::tube` has no validated
/// loop — it stores the caller's radii instead of reconstructing them
/// — so it writes the same relabelling out by hand for its two known
/// arcs, and its site says so. A change to the rule here is a change
/// to those constants (S131).
///
/// # Errors
///
/// The verb's refusal of an ellipse arc of the loop ([`EllipseArm::admit`]).
pub(crate) fn swept_segments<T: Real, E: EllipseArm<T>>(
    lp: &profile::ValidatedLoop<T>,
    reverse: bool,
) -> Result<Vec<SweptSeg<T, E>>, E::Refused> {
    let segs = lp.segments();
    let n = segs.len();
    (0..n)
        .map(|j| {
            if !reverse {
                return SweptSeg::forward(lp, j);
            }
            let s = &segs[n - 1 - j];
            Ok(SweptSeg {
                a: s.end,
                b: s.start,
                kind: Traversed::backward(SweptKind::of(s.kind, n - 1 - j)?),
                canonical_vertex: (n - j) % n,
                canonical_segment: n - 1 - j,
            })
        })
        .collect()
}

/// The segment as a `geom-brep` sketch segment (the description's
/// authoritative source data): a line's start and stride, an arc's
/// or an ellipse arc's endpoints verbatim and its carrier and sweep, as
/// the traversal carries them. A
/// line's description and its carrier ([`placed_segment_spec`])
/// read the one stride.
///
/// A free function over the accessors rather than a provided method:
/// the point of the trait is that the three accessors are all a verb
/// gets to supply, and a provided method is one an impl may quietly
/// override — which would put the body back to two.
pub(crate) fn sketch_segment<T: Real, S: SweptChord<T>>(seg: &S) -> SketchSegment<T> {
    let a = seg.a();
    match seg.kind().get() {
        SweptKind::Line { stride } => SketchSegment::Line(geom_brep::SketchLine::along(
            a,
            stride.director(),
            stride.length(),
        )),
        SweptKind::Arc { arc, .. } => SketchSegment::Arc { a, b: seg.b(), arc },
        SweptKind::Ellipse(arc) => SketchSegment::Ellipse {
            a,
            b: seg.b(),
            ellipse: arc.get().ellipse,
        },
    }
}

/// **A unit world direction the sweep holds by construction**: a
/// [`UnitVec2`] or a station axis carried by a rigid frame
/// ([`Placing::direction`], or an axis of [`Placing::frame`]), a
/// sketch plane's own normal
/// ([`Unit3::from_frame`]), or, on the vector arm alone, the user's
/// direction normalized once ([`Unit3::normalized`]). It is unwrapped where
/// a [`Surface`] stores it, and carried on as the kernel's witness where
/// a line does ([`Unit3::unit`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Unit3<T: Real>(UnitVec3<T>);

impl<T: Real> Unit3<T> {
    /// The direction, for a carrier that stores bare vectors.
    pub(crate) fn get(self) -> Vec3<T> {
        self.0.get()
    }

    /// **The direction as the kernel's witness**, for a carrier that
    /// stores one (a line's direction): the one this type holds.
    pub(crate) fn unit(self) -> UnitVec3<T> {
        self.0
    }

    /// A frame's decided axis.
    pub(crate) fn from_frame(u: UnitVec3<T>) -> Self {
        Self(u)
    }

    /// **The direction along a vector** ([`UnitVec3::along`]): the
    /// vector arm's direction, the signed sketch normal plus the
    /// vector's lean. Where the lean is zero `v` is a frame's axis.
    pub(crate) fn normalized(v: Vec3<T>) -> Self {
        Self(UnitVec3::along(v))
    }

    /// The opposite direction.
    pub(crate) fn reversed(self) -> Self {
        Self(-self.0)
    }
}

/// **The sketch direction a placed copy of the segment carries**, in
/// swept order: a line's director, an arc's radial at its swept start and
/// an ellipse arc's principal direction, each as the profile recorded it,
/// carried through the traversal's relabelling ([`Traversed`]). Every
/// placed copy is the
/// station's frame turning it ([`Placing::direction`]), so no door
/// divides a difference of points by its own length.
pub(crate) fn sketch_direction<T: Real, S: SweptChord<T>>(seg: &S) -> UnitVec2<T> {
    match seg.kind().get() {
        SweptKind::Line { stride } => stride.director(),
        SweptKind::Arc {
            radials: [start, _],
            ..
        } => start,
        SweptKind::Ellipse(arc) => arc.get().ellipse.principal,
    }
}

/// **A line's right normal**, its recorded director turned a quarter
/// clockwise (the quarter turn negated), so a frame turned onto it
/// ([`Placing::frame_onto`]) holds it placed node for node.
pub(crate) fn sketch_right_normal<T: Real>(stride: profile::Stride<T>) -> UnitVec2<T> {
    -stride.director().quarter_turn()
}

/// **A placed arc's carrier ends ARE its sketch carrier's ends, placed**:
/// the one fact the sweep registers about a profile arc, rigidity,
/// stated where it is guaranteed
/// ([`geom_core::Real::register_equal`]), per component, at the
/// carrier's start and at its span.
///
/// **The invariant, and its premise.** For a unit `radial` and a rigid
/// placement, the carrier (the circle about `place(centre)` of radius
/// `radius`, its frame turned onto `radial`, [`Placing::frame_onto`])
/// is `place(centre + radius·radial)` at parameter 0
/// ([`Arc2::on_radial`]) and `place` of that radial turned by the sweep
/// at its span ([`Arc2::on_turned_radial`]). Neither takes a root or
/// reads a vertex, so each is one function of the centre, the radius,
/// the radial and the sweep at every value of them, either sign of the
/// radius included.
///
/// The premise is that `radial` is a unit, which its type holds
/// ([`UnitVec2`]): the frame mint keeps it as its `u` node for node. A
/// placement is a rigid motion by its type.
///
/// **Why they are stated.** A frame's axes are atoms to the symbolic
/// tier, which does not know they are orthonormal, so the carrier at a
/// span that is no half turn does not meet the placed sketch point as a
/// form.
///
/// **What it touches: nothing.** `Conic::point_at` over the spec's
/// own carrier and span is the node the certifier evaluates; the
/// placed carrier end is built here and thrown away.
fn register_placed_carrier_ends<T: Real>(
    carrier: &Curve3<T>,
    param_end: T,
    place: Placing<T>,
    arc: Arc2<T>,
    radial: UnitVec2<T>,
    tol: Tol,
) {
    let Some(circle) = carrier.as_circle() else {
        return;
    };
    for (param, sketch, fact) in [
        (
            T::zero(),
            arc.on_radial(radial),
            "a placed arc's carrier start from its placed sketch radial",
        ),
        (
            param_end,
            arc.on_turned_radial(radial.get()),
            "a placed arc's carrier end from its placed sketch carrier end",
        ),
    ] {
        let built = geom::Conic::point_at(circle, param);
        let held = place.point(sketch);
        for (b, h) in [(built.x, held.x), (built.y, held.y), (built.z, held.z)] {
            b.register_equal(h, tol).handle(fact);
        }
    }
}

/// The edge spec of a profile segment carried into 3-space by one
/// placement: `PlacedSegment` description, line, circle or ellipse
/// carrier per the crate docs' carrier conventions (arc axis =
/// turn-signed plane normal, span |Δθ| from the segment's sweep and turn
/// — see [`Arc2::angle_swept`]). An arc's carrier is `place`'s frame
/// turned onto a direction the arc records ([`sketch_direction`],
/// [`Placing::frame_onto`]) and run back where the turn negates the
/// axis: rigid by construction, nothing re-squared.
///
/// `place` and `normal` are the placement the segment is lowered
/// through and its plane normal — the sketch placement for a base
/// lamina, the translated one for an extrude's swept copy, the turned
/// [`Placing`] for a revolve's. `q_from` is the placed start vertex,
/// where the carrier starts; its direction is the placement turning
/// [`sketch_direction`], and a line's span is its recorded length,
/// which a rigid placement keeps. `tol` is the run's ε,
/// carried through to the rigidity the arc arm states at its carrier's
/// two ends ([`register_placed_carrier_ends`]) and used for nothing
/// else here.
pub(crate) fn placed_segment_spec<T: geom_core::SpanLocate, S: SweptChord<T>>(
    seg: &S,
    place: impl Into<Placing<T>>,
    q_from: Point3<T>,
    tol: Tol,
) -> EdgeCurveSpec<T> {
    let place = place.into();
    let description =
        EdgeDescriptionSpec::Scaffold(MappedCurve::whole(MappedSource::PlacedSegment {
            segment: sketch_segment(seg),
            place: place.map(),
        }));
    match seg.kind().get() {
        // The bounds from the line's recorded length and the direction
        // its recorded director (geom-brep README, "Parameterization
        // conventions"), the director turned by the station's frame.
        // Nothing is registered: the far end folds to `place(b)` as a
        // form
        // (`the_placed_lines_far_end_folds_to_the_far_vertex_in_the_plain_tier`).
        SweptKind::Line { stride } => EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(Curve3::line(
                q_from,
                place.direction(stride.director()).unit(),
            )),
            param_start: T::zero(),
            param_end: stride.length(),
        },
        SweptKind::Arc { arc, turn, .. } => {
            let radius = validated_arc_radius(arc.radius);
            let turned = place.frame_onto(sketch_direction(seg));
            let signed = match turn {
                ArcSweep::Cw => turned.reversed_as_difference(),
                ArcSweep::Ccw => turned,
            };
            let carrier = Curve3::Circle(geom::Circle::new(
                geom::Frame::of_motion(&signed.with_origin(place.point(arc.centre))),
                radius,
            ));
            let param_end = arc.angle_swept(turn);
            // The carrier end, stated where it is guaranteed
            // (`register_placed_carrier_ends` carries the proof), about the
            // very carrier and span the spec carries.
            register_placed_carrier_ends(
                &carrier,
                param_end,
                place,
                arc,
                sketch_direction(seg),
                tol,
            );
            EdgeCurveSpec {
                description,
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: T::zero(),
                param_end,
            }
        }
        // Held on its arc at the start ([`geom::Ellipse::anchored_at`]),
        // at the start's own phase, whose sine turns with the axis: the
        // frame is `place`'s turned onto the principal direction, rigid as
        // the arc's is.
        SweptKind::Ellipse(arc) => {
            let SweptEllipse {
                ellipse,
                turn,
                phases: [start, _],
            } = arc.get();
            let turned = place.frame_onto(sketch_direction(seg));
            let phase = start.get();
            let (signed, sin) = match turn {
                ArcSweep::Cw => (turned.reversed_as_difference(), -phase.y),
                ArcSweep::Ccw => (turned, phase.y),
            };
            EdgeCurveSpec {
                description,
                carrier: geom_brep::StatedCurve::new(Curve3::Ellipse(geom::Ellipse::anchored_at(
                    geom::Frame::of_motion(&signed.with_origin(q_from)),
                    (
                        validated_semi_axis(ellipse.semi_u),
                        validated_semi_axis(ellipse.semi_v),
                    ),
                    (phase.x, sin),
                ))),
                param_start: T::zero(),
                param_end: ellipse.angle_swept(turn),
            }
        }
    }
}

/// Which end of a sweep a cap closes. The start cap's loop runs the
/// swept chain reversed (the closing `mef` of the start lamina), the end
/// cap's runs it forward (the swept face that survives).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CapEnd {
    /// The cap at the sketch's own station: outward normal opposite the
    /// sweep.
    Start,
    /// The cap the sweep carries to its far station: outward normal
    /// along the sweep.
    End,
}

/// **A sweep's cap is its station's frame.** The plane's origin is the
/// station's origin (sketch (0, 0) carried there), its `u_ref` the
/// station's first axis, and its normal the station's normal, signed by
/// the region's winding: a validated outer loop winds counterclockwise
/// about its sketch normal (`profile` decides it at validation), so the
/// swept chain's region normal is the station's normal, negated when
/// the traversal `reversed` the canonical chain; the start cap faces
/// opposite it, the end cap along it.
///
/// `station` is a sketch plane's frame, or one a rigid motion carried
/// (an extrude's translated copy, a revolve's turned one,
/// [`Placing::frame`]), and the cap is that frame as it stands, run back
/// ([`RigidMotion::reversed`]) where the normal is negated: every cap
/// vertex, being a sketch point placed by that frame, lies on the
/// plane. Nothing is fitted to the vertices and the frame is taken as it
/// stands, so nothing is decided here.
pub(crate) fn cap_plane<T: Real>(
    station: RigidMotion<T>,
    reversed: bool,
    end: CapEnd,
) -> Surface<T> {
    let frame = if reversed == (end == CapEnd::Start) {
        station
    } else {
        station.reversed()
    };
    Surface::Plane {
        frame: geom::Frame::of_motion(&frame),
    }
}

/// What [`build_full_turn`] minted.
pub(crate) struct FullTurn {
    /// The far rim's plus half, kept by the loop the turn was built in.
    pub(crate) far_kept: HalfEdgeKey,
    /// The far rim.
    pub(crate) far: EdgeKey,
    /// The wall.
    pub(crate) wall: FaceKey,
    /// The strut, from the far vertex to the near one.
    pub(crate) strut: EdgeKey,
    /// The near rim's plus half, in the wall.
    pub(crate) near_in_wall: HalfEdgeKey,
    /// The near rim.
    pub(crate) near: EdgeKey,
    /// The face holding the near rim's minus half.
    pub(crate) near_face: FaceKey,
}

/// Where a sweep's far vertices sit (or a full turn's near one): placed at their own points (a
/// partial turn), or copies of the near ones on their stored points
/// (the full turn, whose far end is the near end).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Far {
    /// Each at its own point.
    Placed,
    /// Each a copy of its near vertex.
    Copies,
}

/// **Sweeps a one-segment loop** — D1's full turn, one vertex and one
/// self-loop edge — whose far copy is the lone vertex of the empty loop
/// `r#loop`, and whose near copy is `near`.
///
/// **Far first**, because the new face of a self-loop `mef` is always
/// the one-half-edge loop. `mef(Lone)` lays the far rim (`far_spec`):
/// `r#loop` keeps its plus half and the new face, minted on `wall`,
/// takes the minus. A strut `mev` runs from the far vertex back to
/// `near` (`strut_spec` reads far to near). A self-loop `mef` at the
/// near vertex lays the near rim (`near_spec`): the new face, on
/// `near_cap`, takes its minus half and the wall its plus. So the face
/// that held `r#loop` keeps the far rim — the seed face stays the far
/// cap and a ring stays its ring — and the wall's cycle is strut⁺
/// (down), near rim⁺, strut⁻ (up), far rim⁻: a quad wall's, with both
/// strut halves in it.
///
/// Both rim specs run in the swept traversal's direction, so the far
/// cap runs its rim forward and the near face backward, as the chain
/// builders leave them. Where `near` is [`Far::Copies`] the near
/// vertex is a copy of the far one, on its stored point.
#[allow(clippy::too_many_arguments)] // the specs and surfaces each verb supplies
pub(crate) fn build_full_turn<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    r#loop: topo::LoopKey,
    (near, copy): (Point3<T>, Far),
    far_spec: EdgeCurveSpec<T>,
    wall: FaceSurface<T>,
    strut_spec: EdgeCurveSpec<T>,
    near_spec: EdgeCurveSpec<T>,
    near_cap: FaceSurface<T>,
    tol: Tol,
) -> Result<FullTurn, EulerOpError> {
    let far = body.mef(MefSite::Lone { r#loop }, far_spec, wall, tol)?;
    let site = MevSite::Fan {
        he1: far.he_minus,
        he2: far.he_minus,
    };
    let strut = match copy {
        Far::Placed => body.mev(site, near, strut_spec, tol)?,
        Far::Copies => body.mev_copy(site, strut_spec, tol)?,
    };
    let near = body.mef(
        MefSite::Chords {
            he1: strut.he_minus,
            he2: strut.he_minus,
        },
        near_spec,
        near_cap,
        tol,
    )?;
    Ok(FullTurn {
        far_kept: far.he_plus,
        far: far.edge,
        wall: far.face,
        strut: strut.edge,
        near_in_wall: near.he_plus,
        near: near.edge,
        near_face: near.face,
    })
}

/// **Plants a hole's ring** in the face `anchor` runs in (§9.3's
/// state): a bridge strut from `anchor`'s start to `at`, killed at once
/// into an empty ring whose lone vertex, returned beside it, sits at
/// `at`. The bridge is construction scaffolding and does not outlive
/// this call.
pub(crate) fn plant_hole_ring<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    anchor: HalfEdgeKey,
    at: Point3<T>,
    tol: Tol,
) -> Result<(topo::LoopKey, topo::VertexKey), EulerOpError> {
    let bridge = body.mev_line(
        MevSite::Fan {
            he1: anchor,
            he2: anchor,
        },
        at,
        tol,
    )?;
    let ring = body.kemr(bridge.he_plus, bridge.he_minus)?.ring;
    Ok((ring, bridge.vertex))
}

/// The transient disc a hole closes in its ring, on its cap's surface
/// `cap`: `kfmrh` consumes it into that cap at once, so nothing reads
/// its bit.
pub(crate) fn transient_disc<T: Real>(cap: SurfaceKey) -> FaceSurface<T> {
    FaceSurface::Shared {
        key: cap,
        sense: geom_brep::FaceSense::AGAINST,
    }
}

/// A swept one-segment loop's result, read by [`full_turn_hole`]: the
/// face holding its near rim's minus half, which the hole's near cap
/// consumes.
pub(crate) trait NearFace {
    /// The face holding the near rim's minus half.
    fn near_face(&self) -> FaceKey;
}

impl NearFace for FullTurn {
    fn near_face(&self) -> FaceKey {
        self.near_face
    }
}

/// **A one-segment hole, whole**: its ring planted at its FAR vertex
/// `far` ([`plant_hole_ring`]) — it is swept whole there, far rim first
/// ([`build_full_turn`]), so the ring keeps the far rim — the turn
/// swept into that ring by `sweep`, handed the [`transient_disc`] on
/// `near_cap`'s surface as its near face, and that disc consumed into
/// `near_cap`: its loop becomes the cap's ring. The turn is one
/// [`FullTurn`] for extrude and revolve, and a stack of them for a
/// degree-1 loft's slabs.
pub(crate) fn full_turn_hole<T, R, S, E>(
    body: &mut Body<T>,
    anchor: HalfEdgeKey,
    far: Point3<T>,
    near_cap: FaceKey,
    tol: Tol,
    sweep: impl FnOnce(&mut Body<T>, topo::LoopKey, FaceSurface<T>) -> Result<(R, S), E>,
) -> Result<(R, S), E>
where
    T: Decide + topo::AtRestPolicy,
    R: NearFace,
    E: From<EulerOpError>,
{
    let (ring, _) = plant_hole_ring(body, anchor, far, tol)?;
    let disc = transient_disc(face_surface_key(body, near_cap));
    let (turn, swept) = sweep(body, ring, disc)?;
    body.kfmrh(near_cap, turn.near_face())?;
    Ok((turn, swept))
}

/// What is asked first of an edge between two walls ([`rest_by_wedge`]).
#[derive(Clone, Copy)]
enum AskedFirst {
    /// Whether it is a row of both charts that the walls run on from.
    Row,
    /// Whether the walls cross: they are two planes, whose line their pair
    /// names ([`geom_brep::analytic_shared_row`]).
    Crossing,
}

impl AskedFirst {
    fn of<T: Decide + topo::AtRestPolicy>(body: &Body<T>, edge: EdgeKey) -> Self {
        let walls = topo::edge_faces(body, edge).map(|face| {
            body.get_surface(face_surface_key(body, face))
                .unwrap_or_else(|_| unreachable!("{edge:?}'s walls carry their surfaces"))
        });
        if geom::Surface::are_planes(walls) {
            Self::Crossing
        } else {
            Self::Row
        }
    }
}

/// **An edge described where it rests**, once both its faces exist
/// (`extrude`'s module docs, step 4): the one spelling of the rule the
/// sweep verbs store a join, rim or hinge by.
///
/// Where the faces run on to opposite sides of the edge
/// ([`topo::edge_faces_run_on`]), an edge that is a row of both walls'
/// charts is stated as that row ([`rest_shared_row`]), and how the walls
/// meet is not asked. Two planes that cross name their line by their pair,
/// so they are asked first whether they do, and their edge is the row where
/// that is undecided. Where the faces are not read to run on, they may
/// stand over each other, and how they meet is all that holds them apart, so
/// it is decided before a row is stated.
///
/// An edge that is no row is described by what its wedge demands
/// ([`topo::edge_wedge_description`], [`store_demanded`]). A wedge that has
/// to be decided and is not leaves as the caller's typed error through
/// `refuse`.
///
/// The wedge's description is interim under DESIGN `[edges]` (D2): a
/// construction never classifies its own joins by measurement, and SELECT's
/// unit 2 replaces this with structural selectors
/// (`work/select/onpair-has-no-incidence-lane-on-a-spline-adjacent-pair.md`).
/// New code does not copy it.
///
/// # Panics
///
/// On a kernel bug: an edge this sweep minted with a certified carrier
/// whose wedge cannot be read, or as [`store_demanded`].
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: where the row states two planes' edge, its undecided class decides nothing"
)]
pub(crate) fn rest_by_wedge<T: Decide + topo::AtRestPolicy, E: From<EulerOpError>>(
    body: &mut Body<T>,
    edge: EdgeKey,
    band: Band,
    tol: Tol,
    refuse: impl FnOnce(WedgeRefusal) -> E,
) -> Result<(), E> {
    let row_where_they_run_on = |body: &mut Body<T>| {
        Ok::<_, E>(
            topo::edge_faces_run_on(body, edge, band) && rest_shared_row(body, edge, band, tol)?,
        )
    };
    let demanded = |body: &Body<T>| {
        topo::edge_wedge_description(body, edge, band).unwrap_or_else(|| {
            unreachable!(
                "{edge:?} was minted by this sweep with a certified carrier between two walls"
            )
        })
    };
    let demanded = match AskedFirst::of(body, edge) {
        AskedFirst::Row => {
            if row_where_they_run_on(body)? {
                return Ok(());
            }
            let demanded = demanded(body).map_err(refuse)?;
            if rest_shared_row(body, edge, band, tol)? {
                return Ok(());
            }
            demanded
        }
        AskedFirst::Crossing => {
            let demanded = geom_core::k_stats::sealed(|| demanded(body));
            let row = demanded.look().is_err() && row_where_they_run_on(body)?;
            let demanded = demanded.splice_where(|_| !row);
            if row {
                return Ok(());
            }
            demanded.map_err(refuse)?
        }
    };
    store_demanded(body, edge, demanded, tol)?;
    Ok(())
}

/// Stores what an edge's wedge demands: an intrinsic description
/// restated over the stored carrier ([`Body::restate_stored_edge`]), a
/// conventional one at rest ([`Body::describe_at_rest`], which can
/// still refuse as `RestJoinUndecided` or `RestJoinMixed`).
///
/// # Panics
///
/// As [`Body::restate_stored_edge`], on a kernel bug.
pub(crate) fn store_demanded<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    demanded: MustCarryDescription<T>,
    tol: Tol,
) -> Result<(), EulerOpError> {
    match demanded {
        MustCarryDescription::Intrinsic(description) => {
            body.restate_stored_edge(edge, description, tol)?;
        }
        MustCarryDescription::Conventional => body.describe_at_rest(edge, tol)?,
    }
    Ok(())
}

/// Re-describes `edge`, both of whose halves bound one face on `wall`,
/// as that face's wrap edge (D1, `EdgeDescriptionSpec::wrap`): the
/// stored carrier and interval restated ([`Body::restate_stored_edge`]).
/// A one-segment loop's strut — extrude's and a revolve's — and a full
/// revolve's periodic meridian all go through here.
///
/// # Panics
///
/// As [`Body::restate_stored_edge`], on a kernel bug.
pub(crate) fn describe_wrap_edge<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    wall: SurfaceKey,
    tol: Tol,
) -> Result<(), EulerOpError> {
    body.restate_stored_edge(edge, EdgeDescriptionSpec::wrap(wall), tol)?;
    Ok(())
}

/// [`describe_wrap_edge`], and then the edge restated once more from
/// what it stores, so its stored certificate is the run a fresh
/// re-certification mints: the wrap restatement derives the edge's
/// chart image, and a run over a derived image can differ in the last
/// bits from a run over the same image stated
/// (`work/select/a-run-over-a-derived-chart-image-certifies-apart-from-the-same-image-stated.md`).
/// A revolve's wrap edges take it (the full revolve's meridian, the
/// full-turn torus's latitude); extrude's strut is one of that row's
/// sites.
///
/// # Panics
///
/// As [`Body::restate_stored_edge`], on a kernel bug.
pub(crate) fn describe_wrap_edge_fresh<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    wall: SurfaceKey,
    tol: Tol,
) -> Result<(), EulerOpError> {
    describe_wrap_edge(body, edge, wall, tol)?;
    let stored = body
        .edge(edge)
        .and_then(topo::EdgeView::certified)
        .unwrap_or_else(|| unreachable!("the edge was restated certified just above"))
        .restated_spec()
        .description;
    body.restate_stored_edge(edge, stored, tol)?;
    Ok(())
}

/// **What makes a swept segment's carrier the one before it's**.
#[derive(Clone, Copy, Debug)]
pub(crate) enum OneCarrier {
    /// The two carriers read one within the band ([`cosurface`]): one
    /// only while this Zero holds, so whatever states the pair's one
    /// carrier rests on it ([`collapse_runs`]).
    Zero(MarginDiag),
    /// Both segments lie on a revolve's axis: they sweep nothing and
    /// state no carrier.
    Axis,
}

/// **The Zero two consecutive segments sweep one surface on** (crate
/// docs, cosurface sharing), `None` where they sweep two: collinear
/// lines share one surface, same-carrier same-turn arcs of circles or of
/// ellipses share one. The two surfaces are one while that margin is zero and not by
/// construction, two arcs of radii typed apart being two cylinders at
/// other values; so the answer is the Zero, which the run's carrier
/// rests on. The sweep's own surface family does not enter — swept
/// surfaces of identical generators under one motion coincide, so the
/// margins are the sketch-level ones for every verb. Mixed kinds never
/// share (structurally); arcs with opposite turns never share
/// (structurally — a same-carrier opposite-turn pair is an overlap the
/// profile validator already refused; checked defensively).
pub(crate) fn cosurface<T: Decide, S: SweptChord<T>>(
    prev: &S,
    next: &S,
    rows: CosurfaceRows,
    band: Band,
) -> Result<Option<MarginDiag>, Indeterminate> {
    let (row, margin) = match (prev.kind().get(), next.kind().get()) {
        // Margin: perpendicular distance of the next chord's far
        // endpoint from the previous line's carrier, its start along
        // its recorded director (meters, direct displacement).
        (SweptKind::Line { stride }, SweptKind::Line { .. }) => (
            rows.lines,
            stride.director().get().perp_dot(next.b() - prev.a()),
        ),
        // Margin: center distance plus radius difference (meters,
        // direct — the profile crate's carrier-identity pattern).
        (
            SweptKind::Arc {
                arc: a1, turn: t1, ..
            },
            SweptKind::Arc {
                arc: a2, turn: t2, ..
            },
        ) if t1 == t2 => (
            rows.arcs,
            a1.centre.distance(a2.centre) + (a1.radius - a2.radius).abs(),
        ),
        // Margin: how far a point of either ellipse can lie from the
        // other (meters, direct — the profile crate's carrier-identity
        // reading, by the same reader, which takes every validated arc).
        (SweptKind::Ellipse(e1), SweptKind::Ellipse(e2)) if e1.get().turn == e2.get().turn => {
            let span = |seg: &S, arc: SweptEllipse<T>| {
                geom_brep::curve_pair::SketchSpan::ellipse(seg.a(), seg.b(), arc.ellipse)
                    .unwrap_or_else(|why| {
                        unreachable!("a validated ellipse arc is no span: {}", why.sentence())
                    })
            };
            let gap = span(prev, e1.get())
                .carriers_gap(&span(next, e2.get()))
                .unwrap_or_else(|| unreachable!("an ellipse arc's span has a conic's carrier"));
            (rows.arcs, gap)
        }
        _ => return Ok(None),
    };
    decide_reported(row, Margin::of(margin), band)
        .map(|decided| decided.at_zero())
        .map_err(Escalation::erased)
}

/// One wall's run of a swept loop (crate README, "Walls: one per
/// run"): segments `first, first + 1, …, first + len − 1` (mod n) in
/// swept order. Vertex `first` leads the run; the `len − 1` vertices
/// after it are the run's stations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    /// The run's first segment (and leading vertex), swept order.
    pub(crate) first: usize,
    /// How many segments the run holds (≥ 1).
    pub(crate) len: usize,
}

impl Run {
    /// The run's segments, swept order, wrapping at `n`.
    pub(crate) fn segments(self, n: usize) -> impl Iterator<Item = usize> {
        (0..self.len).map(move |k| (self.first + k) % n)
    }
}

/// How segment `j`'s wall meets segment `j − 1 mod n`'s, by swept
/// position (`joins[0]` is the wrap join): which joins a run crosses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Join {
    /// Two carriers, or a side that sweeps no wall: the joint is a
    /// corner between walls on their own surfaces.
    Corner,
    /// One carrier, inside a run: one wall crosses the joint, and the
    /// station has no strut.
    Run,
    /// One carrier, two walls: a strut between walls that share one
    /// surface key — the canonical cut of a circle or an ellipse (C12.5).
    Cut,
}

/// A loop's [`Join`]s, read off its cosurface verdicts `pair`
/// ([`cosurface_pairs`], which is `None` across a side that sweeps no
/// wall): a one-carrier join is a [`Join::Run`]. A loop whose every
/// join continues one carrier is a circle or an ellipse cut into arcs —
/// collinear lines cannot close a simple loop — and it keeps its canonical
/// cut (C12.5): every join a `Cut`.
fn joins<T: Real, S: SweptChord<T>>(segs: &[S], pair: &[Option<OneCarrier>]) -> Vec<Join> {
    if pair.iter().all(Option::is_some) {
        // A cosurface pair never mixes kinds, so the loop is all lines
        // or all arcs.
        if matches!(segs[0].kind().get(), SweptKind::Line { .. }) {
            unreachable!(
                "a run of collinear lines closes the whole loop, which validation refuses"
            );
        }
        return vec![Join::Cut; pair.len()];
    }
    pair.iter()
        .map(|p| match p {
            Some(_) => Join::Run,
            None => Join::Corner,
        })
        .collect()
}

/// The wall runs of one swept loop, in ascending order of their first
/// segment: a run starts at every join that is not a [`Join::Run`]
/// (crate README, "Walls: one per run").
///
/// No run is the whole loop. That needs every join but one to continue
/// one carrier while the last does not, and the carrier closes through
/// it: the arcs of a circle or an ellipse all lie on it, a line's collinear pieces cannot
/// close. The verdicts at the joins only part from the geometry inside
/// the cosurface band, and profile validation escalates a carrier pair
/// that near-coincides before any sweep sees it, so such a loop is a
/// kernel defect, refused here rather than built as one full-period
/// wall with one strut. A one-segment loop never reaches here: each
/// verb sweeps it whole or refuses it before its runs are read.
pub(crate) fn wall_runs(joins: &[Join]) -> Vec<Run> {
    let n = joins.len();
    let starts: Vec<usize> = (0..n).filter(|&j| joins[j] != Join::Run).collect();
    if starts.len() == 1 {
        unreachable!(
            "joint {} is the loop's one corner and every other joint continues one carrier: \
             profile validation escalates the carrier pair this needs",
            starts[0]
        );
    }
    starts
        .iter()
        .enumerate()
        .map(|(i, &first)| {
            let next = starts.get(i + 1).copied().unwrap_or(starts[0] + n);
            Run {
                first,
                len: next - first,
            }
        })
        .collect()
}

/// A loop's cosurface verdicts, decided UP FRONT from the segments
/// alone (deterministic — no body state) and before any wall is minted:
/// `pair[j]` is what makes segment `j` continue segment `j − 1 mod n`'s
/// carrier, so `pair[0]` is the wrap join. A pair across an unwalled
/// segment (`walled`) is structurally `None`. Deciding all n first is
/// what lets a run crossing the canonical start vertex resolve to ONE
/// wall. `escalated(j, source)` is the verb's typed refusal for an
/// in-band verdict at vertex `j`.
pub(crate) fn cosurface_pairs<T: Decide, S: SweptChord<T>, E>(
    segs: &[S],
    walled: impl Fn(usize) -> bool,
    rows: CosurfaceRows,
    band: Band,
    escalated: impl Fn(usize, Indeterminate) -> E,
) -> Result<Vec<Option<OneCarrier>>, E> {
    let n = segs.len();
    (0..n)
        .map(|j| {
            let p = (j + n - 1) % n;
            if !(walled(p) && walled(j)) {
                return Ok(None);
            }
            cosurface(&segs[p], &segs[j], rows, band)
                .map(|zero| zero.map(OneCarrier::Zero))
                .map_err(|source| escalated(j, source))
        })
        .collect()
}

/// A swept loop with each wall run collapsed to one segment (crate
/// README, "Walls: one per run"), so a station inside a run reaches no
/// builder: the run's wall is one face and each of its rims one edge.
pub(crate) struct Collapsed<S> {
    /// The collapsed segments, in run order: each run's first segment
    /// continued to the run's end.
    pub(crate) segs: Vec<S>,
    /// Per collapsed segment, how its wall meets the previous one's: a
    /// [`Join::Corner`], or a [`Join::Cut`] on a circle or an ellipse cut
    /// into arcs.
    pub(crate) joins: Vec<Join>,
    /// Per collapsed segment, the swept positions its run holds, in
    /// swept order.
    pub(crate) members: Vec<Vec<usize>>,
    /// [`Collapsed::members`], each swept position read as its
    /// canonical segment.
    pub(crate) canonical: Vec<Vec<usize>>,
    /// Per collapsed segment, the Zeros its carrier is one on, as one
    /// margin: its segment's own numbers rest on them, and a caller that
    /// read a carrier off an uncollapsed segment marks it with this.
    pub(crate) one_on: Vec<Option<MarginDiag>>,
}

impl<S> Collapsed<S> {
    /// A loop of one segment: no joint to read, and no run.
    pub(crate) fn whole<T: Real>(seg: S) -> Self
    where
        S: SweptChord<T>,
    {
        Self {
            canonical: vec![vec![seg.seg().canonical_segment]],
            segs: vec![seg],
            joins: vec![Join::Corner],
            members: vec![vec![0]],
            one_on: vec![None],
        }
    }
}

/// Collapses a swept loop's wall runs ([`Collapsed`]), from its
/// cosurface verdicts ([`cosurface_pairs`]): each run is its first
/// segment continued to its end on one carrier ([`SweptSeg::continued`]).
/// The verdicts made the run one carrier, so nothing is re-decided, and
/// that carrier rests on every Zero that did. The walls of a circle's
/// canonical cut share one, so each of its arcs rests on every joint's.
pub(crate) fn collapse_runs<T: Decide, S: SweptChord<T> + Copy>(
    segs: &[S],
    pair: &[Option<OneCarrier>],
) -> Collapsed<S> {
    let n = segs.len();
    let joins = joins(segs, pair);
    let runs = wall_runs(&joins);
    let jointly = |at: &mut dyn Iterator<Item = usize>| {
        at.filter_map(|j| match pair[j] {
            Some(OneCarrier::Zero(zero)) => Some(zero),
            Some(OneCarrier::Axis) | None => None,
        })
        .reduce(MarginDiag::jointly)
    };
    let one_on: Vec<Option<MarginDiag>> = runs
        .iter()
        .map(|run| match joins[run.first] {
            Join::Cut => jointly(&mut (0..n)),
            Join::Corner | Join::Run => jointly(&mut run.segments(n).skip(1)),
        })
        .collect();
    Collapsed {
        segs: runs
            .iter()
            .zip(&one_on)
            .map(|(run, one_on)| {
                let run = run.segments(n).skip(1).fold(segs[run.first], |seg, s| {
                    seg.with_seg(|seg| seg.continued(segs[s].seg()))
                });
                match *one_on {
                    Some(zero) => run.with_seg(|seg| SweptSeg {
                        kind: seg.kind.resting_on(zero),
                        ..seg
                    }),
                    None => run,
                }
            })
            .collect(),
        joins: runs.iter().map(|run| joins[run.first]).collect(),
        members: runs.iter().map(|run| run.segments(n).collect()).collect(),
        canonical: runs
            .iter()
            .map(|run| {
                run.segments(n)
                    .map(|s| segs[s].seg().canonical_segment)
                    .collect()
            })
            .collect(),
        one_on,
    }
}

/// The wall whose SURFACE KEY wall `j` of a [`Collapsed`] loop shares,
/// across a [`Join::Cut`]: the previous wall's, and for a chain of cuts
/// reaching wall 0 through the wrap, wall 0's. Wall 0 shares nothing.
/// `faces` holds the walls minted so far.
pub(crate) fn shared_wall(joins: &[Join], faces: &[Option<FaceKey>], j: usize) -> Option<FaceKey> {
    let n = joins.len();
    let cut = |k: usize| joins[k] == Join::Cut;
    if j == 0 {
        None
    } else if cut(j) {
        faces[j - 1]
    } else if cut(0) && ((j + 1)..n).all(cut) {
        faces[0]
    } else {
        None
    }
}

/// What [`build_walls`] minted, by position in the collapsed loop:
/// each wall, and its far-side edge (extrude's top rim, a partial
/// revolve's end meridian). `None` where a segment sweeps no wall.
pub(crate) struct Walls {
    pub(crate) faces: Vec<Option<FaceKey>>,
    pub(crate) tops: Vec<Option<EdgeKey>>,
    /// Each far-side edge's plus half, which the face the walls were
    /// split off keeps: the ring a further sweep from that face grows.
    pub(crate) top_hes: Vec<Option<HalfEdgeKey>>,
}

/// **The one wall builder** extrude and the partial revolve share,
/// over a [`Collapsed`] loop of `n` segments: for each segment in
/// order, one `mef` from `at(j)` — the strut's minus half at its lead —
/// lays its far-side edge and splits the wall off. It closes against
/// the far-side half the first wall laid when the segment ends at
/// vertex 0 (the strut minus there was consumed), and against
/// `at(j + 1)` otherwise. `wall(body, j, faces)` gives the far-side
/// edge's spec and the wall's surface, or `None` for a segment that
/// sweeps no wall (a revolve's on-axis segment).
pub(crate) fn build_walls<T: Decide + topo::AtRestPolicy, E: From<EulerOpError>>(
    body: &mut Body<T>,
    n: usize,
    at: impl Fn(usize) -> HalfEdgeKey,
    mut wall: impl FnMut(
        &mut Body<T>,
        usize,
        &[Option<FaceKey>],
    ) -> Result<Option<(EdgeCurveSpec<T>, FaceSurface<T>)>, E>,
    tol: Tol,
) -> Result<Walls, E> {
    let mut faces: Vec<Option<FaceKey>> = vec![None; n];
    let mut tops: Vec<Option<EdgeKey>> = vec![None; n];
    let mut top_hes: Vec<Option<HalfEdgeKey>> = vec![None; n];
    let mut first_top: Option<HalfEdgeKey> = None;
    for j in 0..n {
        let Some((far, surface)) = wall(body, j, &faces)? else {
            continue;
        };
        let end = (j + 1) % n;
        let he2 = match first_top {
            Some(top) if end == 0 => top,
            _ => at(end),
        };
        let mef = body.mef(MefSite::Chords { he1: at(j), he2 }, far, surface, tol)?;
        if j == 0 {
            first_top = Some(mef.he_plus);
        }
        tops[j] = Some(mef.edge);
        top_hes[j] = Some(mef.he_plus);
        faces[j] = Some(mef.face);
    }
    Ok(Walls {
        faces,
        tops,
        top_hes,
    })
}

/// The surface key of `face`, a face the calling driver minted.
///
/// # Panics
///
/// If `face` is not live: every caller passes a face its own driver
/// minted and never killed, so a miss is a kernel bug.
#[track_caller]
pub(crate) fn face_surface_key<T: Real>(body: &Body<T>, face: FaceKey) -> SurfaceKey {
    body.get_face(face)
        .unwrap_or_else(|| {
            unreachable!(
                "face {face:?} was minted by this driver and no step kills it before this read"
            )
        })
        .surface
}

/// What one chain left behind ([`build_chain`]).
pub(crate) struct Chain {
    /// Chain half-edges in swept order: `hes[j]` runs swept position
    /// `j` → `j + 1`, carrying segment `j`, the closing `mef`'s
    /// half-edge last.
    pub(crate) hes: Vec<HalfEdgeKey>,
    /// The chain's vertex per swept position: the anchor, then each
    /// `mev`'s new vertex.
    pub(crate) verts: Vec<topo::VertexKey>,
    /// The face the closing `mef` minted.
    pub(crate) face: FaceKey,
}

/// A cell of a chain a sweep lays ([`build_chain`]), by its index in the
/// loop's swept order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChainCell {
    /// The vertex at swept position `j`.
    Vertex(usize),
    /// Segment `j`'s edge.
    Edge(usize),
}

/// No cell of the chain stands for another copy of itself
/// ([`build_chain`]'s `gaps`).
pub(crate) fn no_gaps<T>(_: ChainCell) -> Vec<T> {
    Vec::new()
}

/// **`x` as the data of a cell that stands for every copy `gaps` are
/// measured to**: each of its numbers with no known slope along a parameter
/// that moves one of the gaps ([`geom_core::Decide::slope_resting_on`]), and
/// no value moved.
pub(crate) fn resting_on_gaps<T: Decide, X: MapScalar<T, At<T> = X>>(x: X, gaps: &[T]) -> X {
    gaps.iter().fold(x, |x, gap| slope_resting_on(&x, *gap))
}

/// **The chain a sweep lays down before it sweeps**: `segs` — two or
/// more; a one-segment loop is swept whole ([`build_full_turn`]) — grown
/// as a closed chain in `r#loop` from `anchor` (the loop's only vertex,
/// an `mvfs` seed or a bridge tip), one `mev` per swept position, closed
/// by an `mef` whose new face takes `cap`. Every edge is the segment
/// placed by `place` ([`placed_segment_spec`]) from its start in `qs`.
/// `gaps` says what each cell's numbers hold only while it stays zero
/// ([`resting_on_gaps`]; [`no_gaps`] where the chain's cells are its own
/// alone). The anchor's point is the caller's.
///
/// A start lamina's outer chain, each of its hole rings and a full
/// revolve's seam lamina differ only in the loop they grow from and the
/// surface the closing face takes, so the operator sequence exists once.
#[allow(clippy::too_many_arguments)] // the 8th is the run-tolerance witness, not a duty of its own
pub(crate) fn build_chain<T: Decide + topo::AtRestPolicy, S: SweptChord<T>>(
    body: &mut Body<T>,
    place: RigidMotion<T>,
    r#loop: topo::LoopKey,
    anchor: topo::VertexKey,
    segs: &[S],
    qs: &[Point3<T>],
    gaps: &dyn Fn(ChainCell) -> Vec<T>,
    cap: FaceSurface<T>,
    tol: Tol,
) -> Result<Chain, EulerOpError> {
    let n = segs.len();
    let vertex = |j: usize| resting_on_gaps(qs[j], &gaps(ChainCell::Vertex(j)));
    let edge = |j: usize| {
        let spec = placed_segment_spec(&segs[j], place, qs[j], tol);
        resting_on_gaps(spec, &gaps(ChainCell::Edge(j)))
    };
    let mut hes = Vec::with_capacity(n);
    let first = body.mev(MevSite::Lone { r#loop }, vertex(1), edge(0), tol)?;
    hes.push(first.he_plus);
    let mut verts = vec![anchor, first.vertex];
    let mut prev = first;
    for j in 2..n {
        let m = body.mev(
            MevSite::Fan {
                he1: prev.he_minus,
                he2: prev.he_minus,
            },
            vertex(j),
            edge(j - 1),
            tol,
        )?;
        hes.push(m.he_plus);
        verts.push(m.vertex);
        prev = m;
    }
    let close = body.mef(
        MefSite::Chords {
            he1: prev.he_minus,
            he2: first.he_plus,
        },
        edge(n - 1),
        cap,
        tol,
    )?;
    hes.push(close.he_plus);
    Ok(Chain {
        hes,
        verts,
        face: close.face,
    })
}

/// One region's part of a start lamina ([`lay_lamina`]): the solid the
/// sweep of that region grows from.
pub(crate) struct Sheet {
    /// The `mvfs` seed. Its face holds the ring of each of the region's
    /// loops and is the face the sweep carries: it survives as the
    /// region's end cap.
    pub(crate) seed: topo::construction::MvfsCreated,
    /// The region's start cap.
    pub(crate) start_face: FaceKey,
}

/// What a start lamina left ([`lay_lamina`]). Loops are the profile's
/// canonical ones.
pub(crate) struct Lamina<R> {
    /// Per region, its sheet.
    pub(crate) sheets: Vec<Sheet>,
    /// Per loop, its chain's half-edges in the seed face (`hes[j]` runs
    /// swept position `j` → `j + 1`), or a one-segment loop's near rim's
    /// plus half, in its wall.
    pub(crate) hes: Vec<Vec<HalfEdgeKey>>,
    /// Per loop, the vertex at each swept position of its chain on the
    /// start cap.
    pub(crate) verts: Vec<Vec<topo::VertexKey>>,
    /// Per loop, a one-segment loop's sweep, built whole here.
    pub(crate) early: Vec<Option<R>>,
}

/// **The start lamina every profile sweep lays** (`extrude`'s module
/// docs, steps 1, 2 and 7), region by region, each a solid of its own:
/// the outer loop's chain on an `mvfs` seed, closed by an `mef` whose
/// new face is the region's start cap on a fresh `start_cap()`; then
/// each of its holes planted as a ring in the seed face
/// ([`plant_hole_ring`]), grown as a chain whose closing face is a
/// [`transient_disc`] the same-shell `kfmrh` demotes into the start cap.
/// Genus rises by one per hole. `regions` says which of `loops` bound
/// each region, and between them they name every one; `place` places the
/// chains and `points` are their swept positions placed. `gaps` is each
/// loop's [`build_chain`] one.
///
/// A one-segment loop (D1's full turn) has no chain: it is swept whole
/// where its chain would be laid, far rim first, by `full_turn(body,
/// loop_index, ring, near_cap)`, from a lone vertex at `far(loop_index)`
/// — the seed for an outer loop, a ring planted there for a hole
/// ([`full_turn_hole`]) — its near face the start cap, or a disc
/// demoted into it.
///
/// # Errors
///
/// An operator's refusal, or `full_turn`'s.
#[allow(clippy::too_many_arguments)] // the sweep's fixed context
pub(crate) fn lay_lamina<T, S, R, E>(
    body: &mut Body<T>,
    place: RigidMotion<T>,
    regions: &[profile::RegionLoops],
    loops: &[&[S]],
    points: &[Vec<Point3<T>>],
    gaps: &dyn Fn(usize, ChainCell) -> Vec<T>,
    far: impl Fn(usize) -> Point3<T>,
    start_cap: impl Fn() -> FaceSurface<T>,
    mut full_turn: impl FnMut(
        &mut Body<T>,
        usize,
        topo::LoopKey,
        FaceSurface<T>,
    ) -> Result<(FullTurn, R), E>,
    tol: Tol,
) -> Result<Lamina<R>, E>
where
    T: Decide + topo::AtRestPolicy,
    S: SweptChord<T>,
    E: From<EulerOpError>,
{
    let start_of = |body: &Body<T>, he: HalfEdgeKey| {
        body.get_half_edge(he)
            .unwrap_or_else(|| unreachable!("half-edge {he:?} was minted just now"))
            .start
    };
    let first = |li: usize| resting_on_gaps(points[li][0], &gaps(li, ChainCell::Vertex(0)));
    let mut sheets = Vec::with_capacity(regions.len());
    let mut hes: Vec<Vec<HalfEdgeKey>> = vec![Vec::new(); loops.len()];
    let mut verts: Vec<Vec<topo::VertexKey>> = vec![Vec::new(); loops.len()];
    let mut early: Vec<Option<R>> = (0..loops.len()).map(|_| None).collect();
    for region in regions {
        let li = region.outer;
        let segs = loops[li];
        let (seed, start_face, anchor) = if profile::validate::is_full_turn(segs) {
            let seed = body.mvfs(far(li), geom_brep::FaceSense::ALONG)?;
            let (turn, swept) = full_turn(body, li, seed.r#loop, start_cap())?;
            hes[li] = vec![turn.near_in_wall];
            verts[li] = vec![start_of(body, turn.near_in_wall)];
            early[li] = Some(swept);
            (seed, turn.near_face, turn.far_kept)
        } else {
            let seed = body.mvfs(first(li), geom_brep::FaceSense::ALONG)?;
            let chain = build_chain(
                body,
                place,
                seed.r#loop,
                seed.vertex,
                segs,
                &points[li],
                &|cell| gaps(li, cell),
                start_cap(),
                tol,
            )?;
            let anchor = chain.hes[0];
            hes[li] = chain.hes;
            verts[li] = chain.verts;
            (seed, chain.face, anchor)
        };
        let start_surface = face_surface_key(body, start_face);
        for &li in &region.holes {
            let segs = loops[li];
            if profile::validate::is_full_turn(segs) {
                let (turn, swept) =
                    full_turn_hole(body, anchor, far(li), start_face, tol, |b, ring, disc| {
                        full_turn(b, li, ring, disc)
                    })?;
                hes[li] = vec![turn.near_in_wall];
                verts[li] = vec![start_of(body, turn.near_in_wall)];
                early[li] = Some(swept);
                continue;
            }
            // The ring keeps the forward chain, and the face the chain
            // closes is the transient disc, consumed into the start cap:
            // its loop becomes the cap's ring, the same-shell genus
            // supplier.
            let (ring, ring_vertex) = plant_hole_ring(body, anchor, first(li), tol)?;
            let chain = build_chain(
                body,
                place,
                ring,
                ring_vertex,
                segs,
                &points[li],
                &|cell| gaps(li, cell),
                transient_disc(start_surface),
                tol,
            )?;
            body.kfmrh(start_face, chain.face)?;
            hes[li] = chain.hes;
            verts[li] = chain.verts;
        }
        sheets.push(Sheet { seed, start_face });
    }
    for (li, chain) in hes.iter().enumerate() {
        if chain.is_empty() {
            unreachable!("loop {li} bounds one of the regions");
        }
    }
    Ok(Lamina {
        sheets,
        hes,
        verts,
        early,
    })
}

/// One wall's rims on a sweep's caps: `near` on the start cap and `far`
/// on the end cap, where the wall reaches it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CapRims {
    pub(crate) near: EdgeKey,
    pub(crate) far: Option<EdgeKey>,
}

/// **The rim phase every profile sweep ends with** (`extrude`'s module
/// docs, step 6; the ratified rim decision), once both cap planes
/// exist: per loop, per wall in swept order, the start-cap rim and then
/// the end-cap rim are described where they rest ([`rest_by_wedge`]): a
/// rim that is a row of its cap's and its wall's charts states that row
/// where the two run on, and of any other a crease is the pair's
/// `Intersection` and a smooth rim stores what the must-carry rule demands.
/// `rims[li][j]` is `None` where collapsed
/// segment `j` sweeps no wall, which `unwalled(body, li, j)` takes in
/// its place, in the same order. A refusal leaves as `refuse(li, j,
/// edge, refusal)`.
///
/// # Errors
///
/// `refuse`'s, `unwalled`'s, and an operator's.
pub(crate) fn rest_cap_rims<T, E>(
    body: &mut Body<T>,
    rims: &[Vec<Option<CapRims>>],
    band: Band,
    tol: Tol,
    refuse: impl Fn(usize, usize, EdgeKey, WedgeRefusal) -> E,
    mut unwalled: impl FnMut(&mut Body<T>, usize, usize) -> Result<(), E>,
) -> Result<(), E>
where
    T: Decide + topo::AtRestPolicy,
    E: From<EulerOpError>,
{
    for (li, walls) in rims.iter().enumerate() {
        for (j, wall) in walls.iter().enumerate() {
            let Some(CapRims { near, far }) = *wall else {
                unwalled(body, li, j)?;
                continue;
            };
            for edge in core::iter::once(near).chain(far) {
                rest_by_wedge(body, edge, band, tol, |refusal| {
                    refuse(li, j, edge, refusal)
                })?;
            }
        }
    }
    Ok(())
}

/// **A join between two walls of one loop, described where it rests**
/// (`extrude`'s module docs, step 4): on one surface key (a circle's
/// canonical cut, [`Join::Cut`]) the walls under-determine it and it
/// rests as an image in that one chart; across two surfaces its whole
/// wedge decides ([`rest_by_wedge`]).
///
/// # Errors
///
/// `refuse`'s, and the rest's refusal ([`Body::describe_at_rest`]).
pub(crate) fn rest_join<T: Decide + topo::AtRestPolicy, E: From<EulerOpError>>(
    body: &mut Body<T>,
    edge: EdgeKey,
    walls: [FaceKey; 2],
    band: Band,
    tol: Tol,
    refuse: impl FnOnce(WedgeRefusal) -> E,
) -> Result<(), E> {
    if face_surface_key(body, walls[0]) == face_surface_key(body, walls[1]) {
        body.describe_at_rest(edge, tol)?;
        return Ok(());
    }
    rest_by_wedge(body, edge, band, tol, refuse)
}

/// **An edge that is a row of both its walls' charts, stated as one**
/// (D2's structural selector, [`geom_brep::analytic_shared_row`]): the
/// two walls' `Intersection` along the edge's stored carrier and
/// interval, selected by the shared row, so the certificate reads that
/// the row lies on both walls and nothing of how they meet along it. A
/// construction that knows its edge is such a row by construction states
/// it here.
///
/// `Ok(false)` where the edge's images in the two charts are not read as
/// one row at `band`: nothing is stored then.
///
/// # Errors
///
/// The restatement's refusal ([`Body::restate_stored_edge`]), the shared
/// row's certificate's among them: a picked row that does not certify is
/// a finding.
///
/// # Panics
///
/// Where `edge` is not a certified edge between two faces on two
/// surface records: every caller passes an edge its own build minted
/// between two walls.
pub(crate) fn rest_shared_row<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    band: Band,
    tol: Tol,
) -> Result<bool, EulerOpError> {
    let [f1, f2] = topo::edge_faces(body, edge);
    if f1 == f2 {
        unreachable!("{edge:?} bounds two walls, not one face {f1:?}")
    }
    let (k1, k2) = (face_surface_key(body, f1), face_surface_key(body, f2));
    let spec = body
        .edge(edge)
        .and_then(topo::EdgeView::certified)
        .unwrap_or_else(|| unreachable!("{edge:?} was minted certified"))
        .restated_spec();
    let (Ok(s1), Ok(s2)) = (body.get_surface(k1), body.get_surface(k2)) else {
        unreachable!("{edge:?}'s walls carry their surfaces")
    };
    let pair = geom_brep::SurfacePair::new(k1, k2);
    let Some(selector) = geom_brep::analytic_shared_row(
        pair,
        [(k1, s1), (k2, s2)],
        &spec.carrier,
        (spec.param_start, spec.param_end),
        band,
    ) else {
        return Ok(false);
    };
    body.restate_stored_edge(
        edge,
        EdgeDescriptionSpec::Intersection { pair, selector },
        tol,
    )?;
    Ok(true)
}

/// Every edge of `face` still described through the **scaffolding
/// door**, re-stated as an image in that face's OWN chart — carrier
/// and interval verbatim, the pushforward it was scaffolded from kept
/// as its authority record (`EdgeCurveSpec::at_rest_in_chart`).
///
/// D3's transience fence: the door is for edges whose surfaces do not
/// exist yet. A cap's rim is minted before the cap's plane is known
/// (the plane is fitted THROUGH the rim), so it must go through the
/// door — and the moment the plane exists the rim is at rest in it and
/// says so. Edges the construction has already described some other
/// way (a wall's boundary iso, a rim a dihedral pass upgraded to an
/// intersection) are left alone: this states what THIS face knows
/// about its own boundary, it does not re-derive anyone else's
/// description.
///
/// No dihedral is read here. Its one caller is loft's two caps, whose
/// every edge is a cap–wall rim between a plane and a `Surface::Nurbs`
/// wall; D2 exempts NURBS-adjacent edges from the must-carry demand,
/// and the loft door classifies no cap–wall dihedral (loft's module
/// doc); check 4 reads these rims at rest.
///
/// # Panics
///
/// As [`Body::restate_stored_edge`], on a kernel bug.
pub(crate) fn describe_face_rim_at_rest<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    tol: Tol,
) -> Result<(), EulerOpError> {
    let chart = face_surface_key(body, face);
    let edges: Vec<topo::EdgeKey> = body
        .face(face)
        .unwrap_or_else(|| unreachable!("face {face:?} resolved just above"))
        .half_edges()
        .into_iter()
        .map(|he| {
            body.get_half_edge(he)
                .unwrap_or_else(|| {
                    unreachable!("half-edge {he:?} is on a closed cycle of {face:?}")
                })
                .edge
        })
        .collect();
    for edge in edges {
        let Some(view) = body.edge(edge) else {
            unreachable!("edge {edge:?} was read off a live half-edge of face {face:?}")
        };
        // Null scaffolding carries no description at all.
        let Some(curve) = view.certified() else {
            continue;
        };
        if !curve.description().is_scaffold() {
            continue;
        }
        // The rim is the cap's own profile, the plane fitted through it,
        // stated in that chart. The pair's incidence lane
        // (`geom_brep::plane_nurbs_incidence`) certifies a LINE rim but
        // not yet an arc rim, whose limb-2 hull reads the lane's fitted
        // chart image rather than the exact boundary row, and no lane
        // exists at the interval or dual scalars; a door does not pick
        // its description by what the lane can certify, so every rim
        // stays in the cap's chart until the pair certifies them all
        // (`work/select/onpair-has-no-incidence-lane-on-a-spline-adjacent-pair.md`).
        let description = curve
            .restated_spec()
            .at_rest_in_chart(chart, false)
            .description;
        body.restate_stored_edge(edge, description, tol)?;
    }
    Ok(())
}

/// **A validated arc's radius as the size it is**: the profile's
/// `arc_radius` gate decided it positive on the run's band, and a
/// validated profile's coordinates square within the format, so it is a
/// finite positive length.
///
/// # Panics
///
/// Where it is no size: the validated profile's premise failed, a kernel
/// defect (`work/germ/a-swept-arcs-radius-is-decided-at-the-profile-and-again-at-its-walls-witness.md`).
pub(crate) fn validated_arc_radius<T: Real>(radius: T) -> geom_core::Size<T> {
    match geom_core::Size::new(radius) {
        Ok(size) => size,
        #[allow(clippy::panic)]
        Err(refusal) => panic!("{ARC_RADIUS_PAST_THE_BAND}: {refusal}"),
    }
}

/// **A validated ellipse arc's semi-axis as the size it is**: the
/// profile's gate decided it positive on the run's band, and a validated
/// profile's coordinates square within the format.
///
/// # Panics
///
/// Where it is no size, as [`validated_arc_radius`] does.
fn validated_semi_axis<T: Real>(semi: T) -> geom_core::Size<T> {
    match geom_core::Size::new(semi) {
        Ok(size) => size,
        #[allow(clippy::panic)]
        Err(refusal) => panic!("{ELLIPSE_RADII_PAST_THE_BAND}: {refusal}"),
    }
}

/// **The premise an ellipse arc's edge and its spheroid stand on**, where
/// a size or the spheroid's witness refuses: the profile's gate decided
/// both semi-axes positive on the run's band, so the same two read on the
/// same band are positive.
pub(crate) const ELLIPSE_RADII_PAST_THE_BAND: &str = "a validated ellipse arc's semi-axes, which \
     the profile's semi-axis gate decided past the band, were not decided positive where its \
     edge or its wall is minted";

/// **The premise a swept arc's wall stands on**, as a sweep names it
/// where the wall's radius witness refuses: the profile's
/// `Gate::ArcRadius` decided the arc's radius positive on the run's band,
/// so the same radius read on the same band is positive.
pub(crate) const ARC_RADIUS_PAST_THE_BAND: &str = "a validated arc's radius, which the profile's \
     arc-radius gate decided past the band, was not decided positive where its wall is minted";

/// **The premise a revolved arc's ring stands on**, where the torus's
/// ring witness refuses: the profile's `Gate::ArcRadius` decided the
/// tube positive, and the revolve's `ClearanceDecision::ArcReach` the ring half
/// `R − r`, each on the run's band, so the same two margins read on the
/// same band are positive.
pub(crate) const ARC_RING_PAST_THE_BAND: &str = "a revolved arc's torus, whose tube the profile's \
     arc-radius gate and whose ring half the revolve's arc-reach reading decided past the \
     band, was not decided a ring where its wall is minted";

/// **The premise a revolved arc's sheet stands on**, where the spindle
/// sheet's witness refuses: the profile's `Gate::ArcRadius` decided the
/// tube positive; the revolve's `ClearanceDecision::ArcCenter` decided the centre's
/// radial coordinate `rc` nonzero and `ClearanceDecision::ArcReach` decided `rc − r`
/// not positive, each on the run's band, so a sheet at `R = rc` or at the
/// horn's `R = r` reads its tube, its sphere end and its horn end as the
/// range asks on the same band. Its far end `R + r`, the arc's farthest
/// reach from the axis, is at least the radial coordinate of an end off
/// the axis, which the vertex's class decided past the band; with both
/// ends on the axis it is the arc's sagitta over its chord along the
/// axis, which the profile's straightness gate decided past the band.
pub(crate) const ARC_SHEET_PAST_THE_BAND: &str = "a revolved arc's spindle sheet, whose tube the \
     profile's arc-radius gate and whose centre and reach the revolve's readings decided past \
     the band, was not decided a sheet where its wall is minted";

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::sym::{session_counts, with_session_rules};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, ParamSymbol, Sym, SymBudget};

    /// A line from `a` to `b` with the stride validation mints from its
    /// points where no axis is proven: the chord's unit and norm
    /// ([`profile::Stride::fixture_chord`]).
    pub(super) fn line_from<T: Real>(a: Point2<T>, b: Point2<T>) -> SweptKind<T> {
        SweptKind::Line {
            stride: profile::Stride::fixture_chord(b - a),
        }
    }

    /// An arc from `a` to `b` with the radials validation mints from its
    /// points where no axis is proven: each vertex's offset over its own
    /// length, a unit by construction (`seg::mint_radial`'s quotient).
    /// A second spelling of `profile`'s private mint, for the reason
    /// [`line_from`] gives.
    pub(super) fn arc_from<T: Real>(
        arc: Arc2<T>,
        turn: ArcSweep,
        a: Point2<T>,
        b: Point2<T>,
    ) -> SweptKind<T> {
        SweptKind::Arc {
            arc,
            turn,
            radials: [
                UnitVec2::normalized(a - arc.centre),
                UnitVec2::normalized(b - arc.centre),
            ],
        }
    }

    /// **A run of collinear lines joined into one takes its first
    /// member's director and the members' lengths summed**
    /// ([`Traversed::continued`]), traversed either way: the second
    /// member's director is a hair off the first's, as the cosurface
    /// verdict admits, and the run keeps the first's bit for bit. Red when
    /// the run keeps its first member's stride whole, or takes the last
    /// member's director.
    #[test]
    fn a_run_of_lines_takes_its_first_director_and_its_summed_length() {
        let (a, b, c) = (
            Point2::new(0.0, 0.0),
            Point2::new(2.0, 0.0),
            Point2::new(3.0, 1e-13),
        );
        let first = Traversed::forward(line_from(a, b));
        let second = Traversed::forward(line_from(b, c));
        let SweptKind::Line { stride: s1 } = first.get() else {
            unreachable!("a line")
        };
        let SweptKind::Line { stride: s2 } = second.get() else {
            unreachable!("a line")
        };
        let bits = |v: geom_core::Vec2<f64>| [v.x.to_bits(), v.y.to_bits()];
        for (what, run, lead, lengths) in [
            ("forward", first.continued(second), s1, [s1, s2]),
            (
                "backward",
                second.reversed().continued(first.reversed()),
                s2.reversed(),
                [s2, s1],
            ),
        ] {
            let SweptKind::Line { stride } = run.get() else {
                panic!("{what}: a run of lines is a line")
            };
            assert_eq!(
                bits(stride.director().get()),
                bits(lead.director().get()),
                "{what}: the run's director is its first member's"
            );
            assert_eq!(
                stride.length().to_bits(),
                (lengths[0].length() + lengths[1].length()).to_bits(),
                "{what}: the run's length is its members' summed"
            );
        }
    }

    /// **A must-carry escalation keeps which question escalated**: the
    /// first-order arm and wedge each at its rung, read off the rule.
    #[test]
    fn the_must_carry_reading_keeps_which_question_escalated() {
        use geom_brep::MustCarryRung;
        use must_carry_fixtures::{arm, wedge};
        for (escalation, want) in [(arm(), MustCarryRung::Arm), (wedge(), MustCarryRung::Wedge)] {
            assert_eq!(escalation.rung(), want, "{escalation:?}");
        }
    }

    /// A run starts at every join that is not [`Join::Run`]; a loop of
    /// cuts is one run per segment.
    #[test]
    fn runs_start_at_every_join_a_run_does_not_cross() {
        use Join::{Corner, Cut, Run as R};
        let runs = |j: &[Join]| {
            wall_runs(j)
                .iter()
                .map(|r| (r.first, r.len))
                .collect::<Vec<_>>()
        };
        assert_eq!(runs(&[Corner, R, Corner, R]), vec![(0, 2), (2, 2)]);
        assert_eq!(
            runs(&[R, Corner, Cut, R]),
            vec![(1, 1), (2, 3)],
            "a run wraps the start"
        );
        assert_eq!(runs(&[Cut, Cut, Cut]), vec![(0, 1), (1, 1), (2, 1)]);
    }

    /// One corner and every other join a run would be one full-period
    /// wall with one strut; it is a kernel defect and panics.
    #[test]
    #[should_panic(expected = "the loop's one corner")]
    fn a_loop_with_one_corner_is_refused() {
        wall_runs(&[Join::Run, Join::Corner, Join::Run]);
    }

    /// **The cap apex stays at the chord's scale at `Interval`.** Over
    /// the shallow-arc grid (chord `L` ∈ {1e-3, 1, 50}, bulge down to
    /// 1e-5, exact endpoints), the apex enclosure is no wider than a
    /// few ulps of the chord. The carrier spelling
    /// `centre − n̂·σ·radius` fails this by five decades on the flat
    /// arcs (3.6e-12 at unit chord and b = 1e-4): the centre carries
    /// the chord's width amplified by the radius.
    #[test]
    fn the_apex_enclosure_is_chord_scale_on_flat_arcs() {
        let iv = Interval::from_f64;
        for l in [1e-3, 1.0, 50.0] {
            for b in [0.5, 1e-2, 1e-3, 1e-4, 1e-5] {
                let (a, e) = (
                    Point2::new(iv(-l / 2.0), iv(0.0)),
                    Point2::new(iv(l / 2.0), iv(0.0)),
                );
                let lp = profile::test_support::bulge_loop(vec![
                    (a, iv(b)),
                    (e, iv(0.0)),
                    (Point2::new(iv(0.0), iv(-l)), iv(0.0)),
                ]);
                let profile::Segment::Arc(arc) = lp.segments()[0] else {
                    panic!("a nonzero bulge lowers to an arc");
                };
                let apex = arc.apex(a, e);
                let width = (apex.x.hi() - apex.x.lo()).max(apex.y.hi() - apex.y.lo());
                assert!(
                    width <= 16.0 * f64::EPSILON * l,
                    "L = {l:e}, b = {b:e}: the apex enclosure is {width:e} wide, past the \
                     chord's own scale"
                );
            }
        }
    }

    /// Where the arc [`placed_arc_readings`] places comes from.
    #[derive(Clone, Copy)]
    enum Carrier {
        /// Constructed at `Sym<Interval>` through the lattice, over a
        /// box of bulges, with the radials its lowering recorded; its
        /// lowering registers the endpoint facts.
        Constructed,
        /// Constructed at f64 and copied into `Sym<Interval>` field by
        /// field, as the pinned lift copies it: nothing registers its
        /// endpoint facts, its radials are its vertices' offsets over
        /// their rims (validation's mint), and its rim is the radius only
        /// up to the f64 rounding it was built with.
        Copied,
    }

    /// What the first arc of a lattice-lowered loop decides, placed, at
    /// `Sym<Interval>` under `rules`: the carrier's start against the
    /// placed start vertex (a distance), the placed start's gap off the
    /// carrier circle (`‖q − c‖² − r²`), the carrier's far end against
    /// the far vertex (one row per component), and the session's
    /// receipt.
    fn placed_arc_readings(
        place: RigidMotion<geom_core::Sym<Interval>>,
        carrier: Carrier,
        rules: geom_core::SymRules,
    ) -> ([Option<Sign>; 5], geom_core::SymCounts) {
        use geom_core::sym::with_session_rules;
        use geom_core::{ParamSymbol, Sym, SymBudget};
        use profile::{Bulge, Start, start};
        type S = Sym<Interval>;
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        with_session_rules(budget, rules, || {
            let lit = |x: f64| <S as Real>::from_f64(x);
            let (a, e, kind) = match carrier {
                Carrier::Constructed => {
                    // A clockwise arc bowing up off the top of a unit
                    // square, over a bulge box wide enough that the
                    // numeric channel cannot decide the rim.
                    let b = S::param(
                        ParamSymbol::new(test_utils::symbol_id("b")),
                        Interval::from_bounds(-0.55, -0.45),
                    );
                    let closed = start(Point2::new(lit(0.0), lit(0.0)))
                        .arc_to(
                            Bulge {
                                p: Point2::new(lit(1.0), lit(0.0)),
                                b,
                            },
                            tol,
                        )
                        .expect("the arc authors")
                        .line_to(Point2::new(lit(1.0), lit(-1.0)), tol)
                        .expect("a leg down")
                        .line_to(Point2::new(lit(0.0), lit(-1.0)), tol)
                        .expect("a leg back")
                        .line_to(Start, tol)
                        .expect("the seam closes");
                    // The lowered arc straight off the stored loop: the
                    // chain under test is the lowering's registrations
                    // and the sweep's, and validation is not in it.
                    let lp = closed.loop_;
                    let profile::ConstructedSegment::Arc {
                        arc,
                        radials: Some(radials),
                    } = lp.segments()[0]
                    else {
                        panic!("the first segment is the authored arc, recording its radials");
                    };
                    let (a, e) = (lp.vertices()[0], lp.vertices()[1]);
                    let kind = SweptKind::<_, Infallible>::Arc {
                        arc,
                        turn: ArcSweep::Cw,
                        radials,
                    };
                    (a, e, kind)
                }
                Carrier::Copied => {
                    // An ordinary arc whose f64 rim and radius enclose
                    // disjointly once copied into `Interval`.
                    let (a, e) = (
                        Point2::new(-79.674_068_761_865_71, -8.743_422_184_344_226),
                        Point2::new(-79.456_229_843_363_16, -7.494_651_585_468_935),
                    );
                    let closed = start(a)
                        .arc_to(
                            Bulge {
                                p: e,
                                b: 1.649_230_685_601_469_6,
                            },
                            tol,
                        )
                        .expect("the arc authors at f64")
                        .line_to(Start, tol)
                        .expect("the seam closes at f64");
                    let profile::Segment::Arc(arc) = closed.loop_.segments()[0].segment() else {
                        panic!("the first segment is the authored arc");
                    };
                    let (a, e) = (a.map(lit), e.map(lit));
                    let arc = arc.fixture_at(lit);
                    // Minted as validation mints a carrier that records
                    // no radial: each vertex's offset over its own length.
                    let radials = [
                        UnitVec2::normalized(a - arc.centre),
                        UnitVec2::normalized(e - arc.centre),
                    ];
                    let kind = SweptKind::<_, Infallible>::Arc {
                        arc,
                        turn: ArcSweep::Ccw,
                        radials,
                    };
                    (a, e, kind)
                }
            };
            let seg = SweptSeg {
                a,
                b: e,
                kind: Traversed::forward(kind),
                canonical_vertex: 0,
                canonical_segment: 0,
            };
            // The placed vertices as the doors place them.
            let placing = Placing::from(place);
            let (q_from, q_to) = (placing.point(seg.a), placing.point(seg.b));
            let spec = placed_segment_spec(&seg, place, q_from, tol);
            let Curve3::Circle(circle) = *spec.carrier else {
                panic!("an arc places onto a circle carrier");
            };
            let center = circle.frame().origin();
            let radius = circle.radius();
            let sign = |m: S| m.sign_within(band).map(|d| d.sign).ok();
            let start =
                Curve3::circle_at(&circle.frame(), geom_core::Size::fixture(radius), lit(0.0));
            let rim = q_from - center;
            let end = Curve3::circle_at(
                &circle.frame(),
                geom_core::Size::fixture(radius),
                spec.param_end,
            );
            [
                sign(start.distance(q_from)),
                sign(rim.dot(rim) - radius.powi(2)),
                sign(end.x - q_to.x),
                sign(end.y - q_to.y),
                sign(end.z - q_to.z),
            ]
        })
    }

    /// A quarter turn about z followed by `shift`, at `Sym<Interval>`.
    fn quarter_turn_placement(shift: [f64; 3]) -> RigidMotion<geom_core::Sym<Interval>> {
        let lit = |x: f64| <geom_core::Sym<Interval> as Real>::from_f64(x);
        RigidMotion::turned(
            Point3::new(lit(shift[0]), lit(shift[1]), lit(shift[2])),
            UnitVec3::exact_z(),
            geom_core::Turns::quarters(1),
        )
    }

    /// **A copied carrier places with nothing claimed about it.** The
    /// arc was constructed at f64 and copied into `Sym<Interval>`, so no
    /// construction registered its endpoint facts at this scalar, and
    /// its f64 rim and radius enclose disjointly there. The sweep
    /// registers nothing, so no witness is asked; the start and the far
    /// end decide from their values, the same with the door shut.
    #[test]
    fn a_copied_carrier_places_with_nothing_claimed() {
        let readings =
            |rules| placed_arc_readings(quarter_turn_placement([0.0; 3]), Carrier::Copied, rules);
        let ([start, _, end @ ..], counts) = readings(geom_core::SymRules::shipped());
        assert_eq!(counts.registrations_refused, 0, "no refusal: {counts:?}");
        let (_, shut) = readings(geom_core::SymRules::shipped_without_the_door());
        assert_eq!(
            (counts.symbolic, counts.numeric),
            (shut.symbolic, shut.numeric),
            "no decision rests on a registered identity: {counts:?} {shut:?}"
        );
        assert_eq!(
            start,
            Some(Sign::Zero),
            "the start, numerically: {counts:?}"
        );
        assert_eq!(
            end,
            [Some(Sign::Zero); 3],
            "the far end, numerically: {counts:?}"
        );
    }

    /// **A constructed arc places with rigidity registered at its carrier's
    /// ends, and here only the far end needs it.** A clockwise bulge arc
    /// over a box of bulges wide
    /// enough that no enclosure decides, placed by a translation (a
    /// frame whose axes are literals, as a sketch plane's are):
    ///
    /// - its carrier starts at the placed start vertex and that vertex
    ///   is on the carrier's circle, each proven by the tier with the
    ///   registered-identity door shut: the carrier is the placed centre
    ///   plus the stored radius along the placed recorded radial, and
    ///   the lowering stores `σ·L(1 + b²)/(4b)` with the radial `σ·(…)`,
    ///   so the start folds by `σ² = 1`;
    /// - the carrier at its span is the placed far vertex through the
    ///   door ([`register_placed_carrier_ends`]), and with the door shut
    ///   its two in-plane components do not decide: the frame's axes are
    ///   atoms to the tier.
    ///
    /// Red on a lowering that stores the radius as a magnitude
    /// (`Arc2::from_chord_radials` with `.abs()` on the radius): the
    /// start and the gap read `None` with the door shut.
    #[test]
    fn a_constructed_arc_places_with_rigidity_registered_at_its_far_end() {
        let lit = |x: f64| <geom_core::Sym<Interval> as Real>::from_f64(x);
        let readings = |rules| {
            let shift = RigidMotion::translation(Vec3::new(lit(2.0), lit(3.0), lit(5.0)))
                .expect("a finite shift");
            placed_arc_readings(shift, Carrier::Constructed, rules)
        };
        let (open, counts) = readings(geom_core::SymRules::shipped());
        assert_eq!(
            open,
            [Some(Sign::Zero); 5],
            "the start, the gap and the far end: {counts:?}"
        );
        assert_eq!(counts.registrations_refused, 0, "no refusal: {counts:?}");
        let (shut, counts) = readings(geom_core::SymRules::shipped_without_the_door());
        assert_eq!(
            shut,
            [
                Some(Sign::Zero),
                Some(Sign::Zero),
                None,
                None,
                Some(Sign::Zero)
            ],
            "the door shut: the start and the gap are forms, the far end is the door's: \
             {counts:?}"
        );
    }

    /// **The placed line's far end folds to the far vertex in the plain
    /// tier**, so the line arm registers nothing where the arc arm
    /// registers its carrier end. This row records why no registration is
    /// owed; it holds for a direction read off the placed vertices too,
    /// so it guards no spelling (the span row,
    /// `a_placed_lines_span_is_its_segments_length_and_it_ends_at_the_far_vertex`,
    /// does). A segment from `(0.3, 0.7)` to
    /// `(2.9, p)`, `p` a box at `Sym<Interval>`, under a quarter turn and
    /// a translation: the carrier's end `q_from + L·dir·span` against the
    /// far vertex `place(b)` decides `Zero` on every component with no
    /// rule at all (`SymRules::none`), as many decisions as under the
    /// shipped rules, and none of them numeric.
    #[test]
    fn the_placed_lines_far_end_folds_to_the_far_vertex_in_the_plain_tier() {
        use geom_core::sym::with_session_rules;
        use geom_core::{ParamSymbol, Sym};
        type S = Sym<Interval>;
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let readings = |rules| {
            with_session_rules(budget(), rules, || {
                let lit = |x: f64| <S as Real>::from_f64(x);
                let p = S::param(
                    ParamSymbol::new(test_utils::symbol_id("p")),
                    Interval::from_bounds(0.45, 0.55),
                );
                let (a, b) = (Point2::new(lit(0.3), lit(0.7)), Point2::new(lit(2.9), p));
                let seg = SweptSeg {
                    a,
                    b,
                    kind: Traversed::forward(line_from(a, b)),
                    canonical_vertex: 0,
                    canonical_segment: 0,
                };
                let place = quarter_turn_placement([2.0, 3.0, 5.0]);
                let to3 = |q: Point2<S>| place.transform_point(Point3::new(q.x, q.y, lit(0.0)));
                let (q_from, q_to) = (to3(seg.a), to3(seg.b));
                let spec = placed_segment_spec(&seg, place, q_from, tol);
                let Curve3::Line(line) = *spec.carrier else {
                    panic!("a line places onto a line carrier");
                };
                let end = line.at(spec.param_end);
                let sign = |m: S| m.sign_within(band).map(|d| d.sign).ok();
                [
                    sign(end.x - q_to.x),
                    sign(end.y - q_to.y),
                    sign(end.z - q_to.z),
                ]
            })
        };
        let (end, plain) = readings(geom_core::SymRules::none());
        assert_eq!(end, [Some(Sign::Zero); 3], "the far end, plain: {plain:?}");
        assert_eq!(plain.numeric, 0, "no numeric decision: {plain:?}");
        let (shipped_end, shipped) = readings(geom_core::SymRules::shipped());
        assert_eq!(
            shipped_end, end,
            "the shipped rules read the same: {shipped:?}"
        );
        assert_eq!(
            shipped.symbolic, plain.symbolic,
            "no rule is needed: {shipped:?} {plain:?}"
        );
    }

    /// The swept line sides of the table `[0, w] × [0, 1]`, validated:
    /// every side's stride is validation's mint (the axis wherever a
    /// component is proved zero as an expression).
    fn validated_sides<T: geom::StoresFoot>(w: T) -> Vec<SweptSeg<T>> {
        let z = T::zero();
        let lp = profile::test_support::bulge_loop(vec![
            (Point2::new(z, z), z),
            (Point2::new(w, z), z),
            (Point2::new(w, T::one()), z),
            (Point2::new(z, T::one()), z),
        ]);
        let vp = profile::Profile::new(profile::SketchPlane::xy(), vec![lp])
            .validate(Tol::witness())
            .expect("the table validates");
        swept_segments(vp.regions()[0].outer(), false).expect("lines")
    }

    /// **A placed line's carrier ends at its placed far vertex, read from
    /// the stride validation minted**, the one the edge's description
    /// also reads: within rounding at `f64`; at
    /// `Interval` the difference encloses zero in every component; at
    /// `Sym<Interval>`, where the width `w` is a parameter and the moving
    /// sides are axes by the tier's proof, the difference decides `Zero`
    /// with no rule and no numeric decision. Red when the line arm's span
    /// loses the axis's sense (the carrier then ends `2·length` short).
    #[test]
    fn a_placed_lines_carrier_ends_at_its_far_vertex_from_the_minted_stride() {
        let tol = Tol::witness();
        // f64, under a placement that turns off every axis.
        let axis = geom_core::UnitVec3::new(
            Vec3::new(0.48, -0.6, 0.64),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).expect("the witness band"),
        )
        .expect("a unit axis");
        let place = RigidMotion::translation(Vec3::new(12.5, -3.25, 7.0))
            .and_then(|shift| {
                shift.compose(RigidMotion::rotation_about_axis(
                    Point3::origin(),
                    axis,
                    0.83,
                )?)
            })
            .expect("a rigid placement");
        for (k, seg) in validated_sides(1.3).iter().enumerate() {
            let to3 = |p: Point2<f64>| place.transform_point(Point3::new(p.x, p.y, 0.0));
            let (q_from, q_to) = (to3(seg.a), to3(seg.b));
            let spec = placed_segment_spec(seg, place, q_from, tol);
            let Curve3::Line(line) = *spec.carrier else {
                panic!("a line places onto a line carrier");
            };
            let scale = q_to.x.abs().max(q_to.y.abs()).max(q_to.z.abs());
            let miss = (line.at(spec.param_end) - q_to).norm();
            assert!(
                miss <= 8.0 * f64::EPSILON * scale,
                "f64 side {k}: the carrier ends {miss:e} from the placed far vertex"
            );
        }
        // Interval: the box of the difference holds zero.
        let w = Interval::from_bounds(1.3 - 1e-9, 1.3 + 1e-9);
        let lit = |x: f64| Interval::from_f64(x);
        let place = RigidMotion::<Interval>::translation(Vec3::new(lit(2.0), lit(3.0), lit(5.0)))
            .expect("a translation");
        for (k, seg) in validated_sides(w).iter().enumerate() {
            let to3 = |p: Point2<Interval>| place.transform_point(Point3::new(p.x, p.y, lit(0.0)));
            let (q_from, q_to) = (to3(seg.a), to3(seg.b));
            let spec = placed_segment_spec(seg, place, q_from, tol);
            let Curve3::Line(line) = *spec.carrier else {
                panic!("a line places onto a line carrier");
            };
            let end = line.at(spec.param_end);
            for (axis, d) in [
                ("x", end.x - q_to.x),
                ("y", end.y - q_to.y),
                ("z", end.z - q_to.z),
            ] {
                assert!(
                    d.lo() <= 0.0 && 0.0 <= d.hi(),
                    "Interval side {k}: the carrier's end encloses the far vertex in {axis}: {d:?}"
                );
            }
        }
        // Sym<Interval>, plain tier: a formula on the axis arm.
        let band = Band::linear(tol).expect("the witness band");
        let ((signs, numeric), _) =
            with_session_rules(budget(), geom_core::SymRules::none(), || {
                type S = Sym<Interval>;
                let w = S::param(
                    ParamSymbol::new(test_utils::symbol_id("w")),
                    Interval::from_bounds(1.3 - 1e-9, 1.3 + 1e-9),
                );
                let place = quarter_turn_placement([2.0, 3.0, 5.0]);
                let lit = |x: f64| <S as Real>::from_f64(x);
                let sides = validated_sides(w);
                let before = session_counts().expect("a session").numeric;
                let signs = sides
                    .iter()
                    .map(|seg| {
                        let to3 =
                            |q: Point2<S>| place.transform_point(Point3::new(q.x, q.y, lit(0.0)));
                        let (q_from, q_to) = (to3(seg.a), to3(seg.b));
                        let spec = placed_segment_spec(seg, place, q_from, tol);
                        let Curve3::Line(line) = *spec.carrier else {
                            panic!("a line places onto a line carrier");
                        };
                        let end = line.at(spec.param_end);
                        let sign = |m: S| m.sign_within(band).map(|d| d.sign).ok();
                        [
                            sign(end.x - q_to.x),
                            sign(end.y - q_to.y),
                            sign(end.z - q_to.z),
                        ]
                    })
                    .collect::<Vec<_>>();
                let numeric = session_counts().expect("a session").numeric - before;
                (signs, numeric)
            });
        assert!(
            signs.iter().all(|s| *s == [Some(Sign::Zero); 3]),
            "Sym: every side's carrier ends at its far vertex: {signs:?}"
        );
        assert_eq!(numeric, 0, "Sym: the ends decide with no numeric decision");
    }

    /// **A placed line's description and its carrier are one form at
    /// one parameter**: over the boxes of the width `w` and the
    /// parameter `s`, at `Sym<Interval>` with no rule, the description
    /// at `s` and the carrier at `s` of its span differ by the zero form
    /// on every side of a triangle, its slanted side on the chord's
    /// quotient arm included, traversed either way, with no numeric
    /// decision. Red where the description reads a stride the carrier
    /// does not (one not reversed with its traversal runs from `a` the
    /// other way).
    #[test]
    fn a_placed_lines_description_and_carrier_are_one_form() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let ((signs, numeric), _) =
            with_session_rules(budget(), geom_core::SymRules::none(), || {
                type S = Sym<Interval>;
                let param = |name: &str, at: f64| {
                    S::param(
                        ParamSymbol::new(test_utils::symbol_id(name)),
                        Interval::from_bounds(at - 1e-9, at + 1e-9),
                    )
                };
                let (w, s) = (param("w", 1.3), param("s", 0.375));
                let z = S::zero();
                let lp = profile::test_support::bulge_loop(vec![
                    (Point2::new(z, z), z),
                    (Point2::new(w, z), z),
                    (Point2::new(z, S::one()), z),
                ]);
                let vp = profile::Profile::new(profile::SketchPlane::xy(), vec![lp])
                    .validate(tol)
                    .expect("the triangle validates");
                let place = quarter_turn_placement([2.0, 3.0, 5.0]);
                let before = session_counts().expect("a session").numeric;
                let signs = [false, true]
                    .into_iter()
                    .flat_map(|reverse| {
                        swept_segments::<_, Infallible>(vp.regions()[0].outer(), reverse)
                            .expect("lines")
                    })
                    .map(|seg| {
                        let a = seg.a;
                        let q_from = place.transform_point(Point3::new(a.x, a.y, z));
                        let spec = placed_segment_spec(&seg, place, q_from, tol);
                        let Curve3::Line(line) = *spec.carrier else {
                            panic!("a line places onto a line carrier");
                        };
                        let EdgeDescriptionSpec::Scaffold(mapped) = spec.description else {
                            panic!("a placed line is described by its sketch segment");
                        };
                        let on_carrier =
                            line.at(spec.param_start + s * (spec.param_end - spec.param_start));
                        let described = mapped.eval(s);
                        let sign = |m: S| m.sign_within(band).map(|d| d.sign).ok();
                        [
                            sign(described.x - on_carrier.x),
                            sign(described.y - on_carrier.y),
                            sign(described.z - on_carrier.z),
                        ]
                    })
                    .collect::<Vec<_>>();
                let numeric = session_counts().expect("a session").numeric - before;
                (signs, numeric)
            });
        assert_eq!(signs.len(), 6, "the triangle sweeps three sides each way");
        assert!(
            signs.iter().all(|s| *s == [Some(Sign::Zero); 3]),
            "every side's description is its carrier at s: {signs:?}"
        );
        assert_eq!(
            numeric, 0,
            "the two read one form, with no numeric decision"
        );
    }

    /// **Under the identity placement a line's description is its
    /// carrier, bit for bit, at `f64` and at `Interval`**: on every side
    /// of a pentagon with no side along an axis, traversed either way,
    /// at parameters between the ends, the two evaluate
    /// `a + director·(s·length)` in the same order, so their bits are
    /// one. Under a placement that turns off every axis they are one
    /// point to rounding. Red where the description lerps its two
    /// points, or reads a stride its carrier does not.
    #[test]
    fn a_placed_lines_description_is_its_carrier_bit_for_bit_unplaced() {
        let tol = Tol::witness();
        fn sides<T: geom::StoresFoot>(lit: impl Fn(f64) -> T) -> Vec<SweptSeg<T>> {
            let z = T::zero();
            let lp = profile::test_support::bulge_loop(
                [(0.0, 0.0), (1.3, 0.2), (1.7, 1.1), (0.4, 1.9), (-0.3, 0.7)]
                    .into_iter()
                    .map(|(x, y)| (Point2::new(lit(x), lit(y)), z))
                    .collect(),
            );
            let vp = profile::Profile::new(profile::SketchPlane::xy(), vec![lp])
                .validate(Tol::witness())
                .expect("the pentagon validates");
            [false, true]
                .into_iter()
                .flat_map(|reverse| {
                    swept_segments(vp.regions()[0].outer(), reverse).expect("lines")
                })
                .collect()
        }
        let stations = [0.0, 0.1, 1.0 / 3.0, 0.5, 0.7, 0.9, 1.0];
        // f64, unplaced: the bits.
        let place = RigidMotion::<f64>::identity();
        let at_f64 = sides(|x| x);
        assert_eq!(at_f64.len(), 10, "five sides each way");
        for (k, seg) in at_f64.iter().enumerate() {
            let q_from = Point3::new(seg.a.x, seg.a.y, 0.0);
            let spec = placed_segment_spec(seg, place, q_from, tol);
            let (Curve3::Line(line), EdgeDescriptionSpec::Scaffold(mapped)) =
                (spec.carrier.curve().clone(), spec.description)
            else {
                panic!("a placed line is a line carrier under a sketch segment");
            };
            for s in stations {
                let on = line.at(spec.param_start + s * (spec.param_end - spec.param_start));
                let described = mapped.eval(s);
                assert_eq!(
                    [described.x, described.y, described.z].map(f64::to_bits),
                    [on.x, on.y, on.z].map(f64::to_bits),
                    "f64 side {k} at {s}: {described:?} against {on:?}"
                );
            }
        }
        // f64, turned off every axis: one point to rounding.
        let axis = geom_core::UnitVec3::new(
            Vec3::new(0.48, -0.6, 0.64),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).expect("the witness band"),
        )
        .expect("a unit axis");
        let turned = RigidMotion::translation(Vec3::new(12.5, -3.25, 7.0))
            .and_then(|shift| {
                shift.compose(RigidMotion::rotation_about_axis(
                    Point3::origin(),
                    axis,
                    0.83,
                )?)
            })
            .expect("a rigid placement");
        for (k, seg) in at_f64.iter().enumerate() {
            let q_from = turned.transform_point(Point3::new(seg.a.x, seg.a.y, 0.0));
            let spec = placed_segment_spec(seg, turned, q_from, tol);
            let (Curve3::Line(line), EdgeDescriptionSpec::Scaffold(mapped)) =
                (spec.carrier.curve().clone(), spec.description)
            else {
                panic!("a placed line is a line carrier under a sketch segment");
            };
            for s in stations {
                let on = line.at(spec.param_start + s * (spec.param_end - spec.param_start));
                let miss = (mapped.eval(s) - on).norm();
                assert!(
                    miss <= 16.0 * f64::EPSILON * 16.0,
                    "f64 side {k} at {s}, placed: the description is {miss:e} off its carrier"
                );
            }
        }
        // Interval, unplaced: the two enclosures, end for end.
        let place = RigidMotion::<Interval>::identity();
        for (k, seg) in sides(Interval::from_f64).iter().enumerate() {
            let q_from = Point3::new(seg.a.x, seg.a.y, Interval::zero());
            let spec = placed_segment_spec(seg, place, q_from, tol);
            let (Curve3::Line(line), EdgeDescriptionSpec::Scaffold(mapped)) =
                (spec.carrier.curve().clone(), spec.description)
            else {
                panic!("a placed line is a line carrier under a sketch segment");
            };
            for s in stations.map(Interval::from_f64) {
                let on = line.at(spec.param_start + s * (spec.param_end - spec.param_start));
                let described = mapped.eval(s);
                let ends = |p: Point3<Interval>| {
                    [p.x, p.y, p.z].map(|c| (c.lo().to_bits(), c.hi().to_bits()))
                };
                assert_eq!(
                    ends(described),
                    ends(on),
                    "Interval side {k} at {s:?}: {described:?} against {on:?}"
                );
            }
        }
    }

    fn budget() -> SymBudget {
        SymBudget {
            max_terms: 4096,
            max_degree: 128,
        }
    }

    /// How the tier answers a residual at the scalar door: the scalar's
    /// own `Decide::sign_within` on the residual (no recorder funnel, so
    /// no predicate name joins the crate's roster), read off the
    /// session's receipt.
    fn how<T: Decide>(m: T) -> &'static str {
        let band = Band::linear(Tol::witness()).expect("the witness tolerance has a linear band");
        let before = session_counts().expect("inside a session");
        let _ = m.sign_within(band);
        let after = session_counts().expect("inside a session");
        if after.symbolic > before.symbolic {
            "proven"
        } else {
            "numeric"
        }
    }

    /// One arc at the bulge `bulge` (a form) with the turn `turn`, on
    /// the chord `(0, 0) → (2, 0)`, lowered from the chord
    /// ([`Arc2::from_chord`], its radius signed by the turn) and through
    /// [`placed_segment_spec`] at the identity placement.
    fn lowered<T: geom_core::SpanLocate>(bulge: T, turn: ArcSweep) -> EdgeCurveSpec<T> {
        let lit = T::from_f64;
        let (a, b) = (
            Point2::new(lit(0.0), lit(0.0)),
            Point2::new(lit(2.0), lit(0.0)),
        );
        let seg = SweptSeg {
            a,
            b,
            kind: Traversed::forward(arc_from(Arc2::from_chord(a, b, bulge, turn), turn, a, b)),
            canonical_vertex: 0,
            canonical_segment: 0,
        };
        let q = |p: Point2<T>| Point3::new(p.x, p.y, lit(0.0));
        placed_segment_spec(&seg, RigidMotion::identity(), q(a), Tol::witness())
    }

    /// The carrier's samples against the pushforward's, at `s = i/8`:
    /// the carrier at `t = s·param_end` about the turn-signed axis, the
    /// pushforward (`SketchSegment::eval`) at `s·θ`, `θ` the sweep the
    /// description carries. About `−n` the carrier turns by `−t` in the
    /// sketch plane, so its sine enters with the turn's sign. Per
    /// sample, how the tier answers the cosine and the sine.
    fn samples<T: Decide>(
        spec: &EdgeCurveSpec<T>,
        turn: ArcSweep,
    ) -> Vec<(&'static str, &'static str)> {
        let lit = T::from_f64;
        let EdgeDescriptionSpec::Scaffold(MappedCurve {
            source:
                MappedSource::PlacedSegment {
                    segment: SketchSegment::Arc { arc, .. },
                    ..
                },
            ..
        }) = spec.description
        else {
            panic!("an arc lowers to a placed arc segment");
        };
        let theta = arc.sweep;
        let sigma = lit(match turn {
            ArcSweep::Cw => -1.0,
            ArcSweep::Ccw => 1.0,
        });
        (0..=8)
            .map(|i| {
                let s = lit(f64::from(i) / 8.0);
                let t = spec.param_start + (spec.param_end - spec.param_start) * s;
                let (st, ct) = t.sin_cos();
                let sin = (s * theta).sin();
                let cos = lit(1.0) - lit(2.0) * (s * theta * lit(0.5)).sin().powi(2);
                (how(ct - cos), how(sigma * st - sin))
            })
            .collect()
    }

    /// **The carrier's span meets the pushforward's as a THEOREM at a
    /// parameter bulge of either sign**, at `Sym<f64>` (a point) and at
    /// `Sym<Interval>` (a box that keeps the sign). The span is the
    /// stored sweep signed by the decided turn ([`Arc2::angle_swept`]), so the
    /// carrier and the pushforward read the one `atan b` atom and rule D
    /// folds both. Spelled through `abs` (`|sweep|`), the carrier mints
    /// an atom related to `atan b` only through the sign of `b`, and the
    /// sine stays numeric — so this row reds if the carrier's span goes
    /// back to `abs`. Per scalar, three arcs: a positive parameter
    /// bulge, a negative one, and the reversal of the positive one (the
    /// bulge `0 − b`, the turn flipped: `swept_segments`' involution).
    #[test]
    fn the_carriers_span_meets_the_pushforwards_at_a_parameter_bulge_of_either_sign() {
        let cases: [(&str, bool, bool, ArcSweep); 3] = [
            ("b > 0", false, false, ArcSweep::Ccw),
            ("b < 0", true, false, ArcSweep::Cw),
            ("0 − b, b > 0 (reversed)", false, true, ArcSweep::Cw),
        ];
        // The registry shut, so a sample the door alone would answer
        // reads `numeric`: these meet in the tier's own algebra.
        let door_shut = geom_core::SymRules::shipped_without_the_door();
        for (name, negative, reversed, turn) in cases {
            let at = |b: f64| if negative { -b } else { b };
            let (rows, counts) = with_session_rules(budget(), door_shut, || {
                let b =
                    Sym::<f64>::param(ParamSymbol::new(test_utils::symbol_id("bulge")), at(0.7));
                let bulge = if reversed { Sym::zero() - b } else { b };
                samples(&lowered(bulge, turn), turn)
            });
            assert!(
                rows.iter().all(|r| *r == ("proven", "proven")),
                "Sym<f64>, {name}: every sample's cosine and sine must be proven: \
                 {rows:?} ({counts:?})"
            );
            let (lo, hi) = if negative {
                (-0.77, -0.63)
            } else {
                (0.63, 0.77)
            };
            let (rows, counts) = with_session_rules(budget(), door_shut, || {
                let b = Sym::<Interval>::param(
                    ParamSymbol::new(test_utils::symbol_id("bulge")),
                    Interval::from_bounds(lo, hi),
                );
                let bulge = if reversed { Sym::zero() - b } else { b };
                samples(&lowered(bulge, turn), turn)
            });
            assert!(
                rows.iter().all(|r| *r == ("proven", "proven")),
                "Sym<Interval> over [{lo}, {hi}], {name}: every sample's cosine and sine \
                 must be proven: {rows:?} ({counts:?})"
            );
        }
    }
    /// **A placed line's span is its sketch segment's length, and its
    /// carrier ends at the placed far vertex.** A segment from `(0.3, 0.7)`
    /// to `(2.9, −1.4)` under a rigid placement that turns the sketch
    /// plane about a tilted axis and moves it off the origin: `param_end`
    /// is `‖b − a‖` bit for bit, the carrier's direction is unit within
    /// rounding, and the carrier at `param_end` lies within a few ulps of
    /// `q_to`, the placed far vertex. A span that disagrees with the
    /// placed length (twice it, say) leaves the carrier's end that far
    /// from `q_to`, so this row and the certifier's far-end check (check
    /// 3) go red on it; a direction read off the placed vertices would
    /// make that end `q_to` whatever the span.
    #[test]
    fn a_placed_lines_span_is_its_segments_length_and_it_ends_at_the_far_vertex() {
        let tol = Tol::witness();
        let (a, b) = (Point2::new(0.3, 0.7), Point2::new(2.9, -1.4));
        let seg = SweptSeg {
            a,
            b,
            kind: Traversed::forward(line_from(a, b)),
            canonical_vertex: 0,
            canonical_segment: 0,
        };
        let axis = geom_core::UnitVec3::new(
            Vec3::new(0.48, -0.6, 0.64),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).expect("the witness band"),
        )
        .expect("a unit axis");
        let place = RigidMotion::translation(Vec3::new(12.5, -3.25, 7.0))
            .and_then(|shift| {
                shift.compose(RigidMotion::rotation_about_axis(
                    Point3::origin(),
                    axis,
                    0.83,
                )?)
            })
            .expect("a rigid placement");
        let to3 = |p: Point2<f64>| place.transform_point(Point3::new(p.x, p.y, 0.0));
        let (q_from, q_to) = (to3(a), to3(b));
        let spec = placed_segment_spec(&seg, place, q_from, tol);
        let Curve3::Line(line) = *spec.carrier else {
            panic!("a line places onto a line carrier");
        };
        assert_eq!(
            spec.param_end.to_bits(),
            a.distance(b).to_bits(),
            "the span is the segment's own length"
        );
        let scale = q_to.x.abs().max(q_to.y.abs()).max(q_to.z.abs());
        assert!(
            (line.dir.get().norm() - 1.0).abs() <= 4.0 * f64::EPSILON,
            "the direction is unit: {}",
            line.dir.get().norm()
        );
        let miss = (line.at(spec.param_end) - q_to).norm();
        assert!(
            miss <= 8.0 * f64::EPSILON * scale,
            "the carrier ends {miss:e} from the placed far vertex"
        );
    }
}

/// One must-carry escalation per reading, for the rows that pin how each
/// caller ends them: no fixture a verb builds reaches a first-order
/// station past a witness that read smooth.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
pub(crate) mod must_carry_fixtures {
    use geom::{Curve3, Surface};
    use geom_brep::{MustCarryEscalation, MustCarryRung, MustCarryVerdict, must_carry_over_edge};
    use geom_core::{Band, Indeterminate, MarginDiag, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the run's band forms")
    }

    /// The band's geometric mean: strictly inside `(ε, K·ε)` at every ε.
    pub(crate) fn in_band() -> f64 {
        (band().zero() * band().escalate()).sqrt()
    }

    fn in_band_at(
        s1: &Surface<f64>,
        s2: &Surface<f64>,
        line: &Curve3<f64>,
        extent: f64,
    ) -> MustCarryEscalation {
        let reach = geom_core::test_support::fixture_lever(extent);
        match must_carry_over_edge(
            s1,
            s2,
            line,
            0.0,
            extent,
            geom_brep::ReachBounds::exact(reach),
            band(),
        ) {
            MustCarryVerdict::InBand(escalation) => escalation,
            other => panic!("the fixture must read in band, not {other:?}"),
        }
    }

    /// The first-order arm: a cylinder resting on a plane, over an
    /// extent in band.
    pub(crate) fn arm() -> MustCarryEscalation {
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.25, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(0.25, geom_core::Tol::witness()),
        };
        in_band_at(&plane, &cylinder, &z_axis(), in_band())
    }

    /// The first-order wedge: two planes through the z axis at a sliver
    /// angle whose wedge over the extent is in band.
    pub(crate) fn wedge() -> MustCarryEscalation {
        let extent = 0.25;
        let sin_theta = in_band() / extent;
        let cos_theta = (1.0 - sin_theta * sin_theta).sqrt();
        let flat = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let tilted = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(-sin_theta, cos_theta, 0.0),
                Vec3::new(cos_theta, sin_theta, 0.0),
            ),
        };
        in_band_at(&flat, &tilted, &z_axis(), extent)
    }

    /// The second-order sagitta, in band.
    pub(crate) fn second_order() -> MustCarryEscalation {
        MustCarryEscalation::at(
            MustCarryRung::Bend,
            Indeterminate {
                margin: MarginDiag::value(in_band()),
                band: band(),
                predicate: geom_brep::WedgeRead::SecondOrder.erased(),
                terminal_sliver: false,
            },
        )
    }

    /// The stations' class with no bound carrying it across the edge:
    /// the reading the rule gives a span it cannot carry.
    pub(crate) fn span() -> MustCarryEscalation {
        MustCarryEscalation::at(
            MustCarryRung::Span,
            Indeterminate {
                margin: MarginDiag::value(-0.5),
                band: band(),
                predicate: geom_brep::WedgeChartRead::Span.erased(),
                terminal_sliver: false,
            },
        )
    }

    /// [`span`], where the walk's halvings ran out.
    pub(crate) fn spent_span() -> geom_brep::WedgeEscalation {
        geom_brep::WedgeEscalation::spent(span().diag(), geom_brep::SpanCap::Halvings)
    }

    fn z_axis() -> Curve3<f64> {
        Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_z())
    }
}

/// The readings an undecided refusal's pins render, one escalation per
/// kind of margin it can carry, and the literal text each ending class
/// gives them.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) mod undecided_fixtures {
    use geom_core::{Band, Decided, Indeterminate, MarginDiag, Sign};

    /// The three readings an escalation of `name` can carry against
    /// `(1e-9, 1e-8)`: a value in the band, a straddle of the band, and
    /// a margin nobody could read.
    pub(crate) fn readings(name: geom_core::Predicate) -> [Indeterminate; 3] {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let value = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band,
            predicate: name,
            terminal_sliver: false,
        };
        let straddle = geom_core::k_stats::straddle(
            geom_core::Handed(name),
            Decided {
                sign: Sign::Zero,
                margin: MarginDiag::value(0.5e-9),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
            Decided {
                sign: Sign::Positive,
                margin: MarginDiag::value(3e-8),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
            band,
        );
        let poison = Indeterminate {
            margin: MarginDiag::INVALID,
            ..value
        };
        [value, straddle, poison]
    }

    /// The payload of each of [`readings`].
    const PAYLOADS: [&str; 3] = [
        "margin 5e-9 lies inside the ambiguity band (1e-9, 1e-8). ",
        "enclosure [5e-10, 3e-8] cannot be classified against the ambiguity band (1e-9, 1e-8). ",
        "margin is invalid (NaN or a refused enclosure) against the ambiguity band (1e-9, 1e-8). ",
    ];

    /// A size's ending on each of [`readings`]: the tolerance a value
    /// gives, the subdividable enclosure, the inputs and the note.
    pub(crate) const SIZED: [&str; 3] = [
        "Recourse: move the geometry, or, if this size is intended, tighten the tolerance below \
         5e-10 m",
        "Recourse: subdivide the parameter box for a tighter enclosure, or move the geometry, or, \
         if this size is intended, tighten the tolerance below 5e-11 m",
        "Recourse: check the operation's inputs upstream, then move the geometry; an unreadable \
         margin may indicate a kernel bug worth reporting",
    ];

    /// The lever-only ending on each of [`readings`].
    pub(crate) const LEVER: [&str; 3] = [
        geom_core::MOVE_RECOURSE,
        geom_core::MOVE_RECOURSE,
        "Recourse: move the geometry; an unreadable margin may indicate a kernel bug worth \
         reporting",
    ];

    /// The sentence `subject` gives each of [`readings`] under `endings`.
    pub(crate) fn expected(subject: &str, endings: [&str; 3]) -> [String; 3] {
        [0, 1, 2].map(|k| format!("{subject} is undecided: {}{}", PAYLOADS[k], endings[k]))
    }
}

/// The directions a traversal carries agree with the ends it carries,
/// through every relabelling — forward, backward and a collapsed run —
/// so a mutant on `Traversed::backward` or `Traversed::continued` reds
/// here though no door reads them.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod carried_directions {
    use super::tests::{arc_from, line_from};
    use super::*;
    use geom_core::{Tol, Vec2};
    use profile::{Profile, SketchPlane, test_support::bulge_loop};

    /// Every carried direction against the ends it is carried with: a
    /// line's director is the chord's unit, an arc's radials are the
    /// centre-to-end units over its radius, at `f64` to 1e-12.
    fn agree(what: &str, seg: &SweptSeg<f64>) {
        let close = |u: UnitVec2<f64>, v: UnitVec2<f64>| (u.get() - v.get()).norm() < 1e-12;
        match seg.kind.get() {
            SweptKind::Line { stride } => {
                let SweptKind::Line { stride: chord } = line_from(seg.a, seg.b) else {
                    unreachable!("a line's own kind")
                };
                let (director, chord) = (stride.director(), chord.director());
                assert!(
                    close(director, chord),
                    "{what}: the director {director:?} is not {:?}→{:?}'s unit",
                    seg.a,
                    seg.b
                );
            }
            SweptKind::Arc {
                arc,
                turn,
                radials: [rs, re],
            } => {
                let SweptKind::Arc {
                    radials: [at_a, at_b],
                    ..
                } = arc_from(arc, turn, seg.a, seg.b)
                else {
                    unreachable!("an arc's own kind")
                };
                assert!(
                    close(rs, at_a),
                    "{what}: the start radial {rs:?} is not at the start {:?}",
                    seg.a
                );
                assert!(
                    close(re, at_b),
                    "{what}: the end radial {re:?} is not at the end {:?}",
                    seg.b
                );
            }
        }
    }

    /// A "D": two collinear lines along the bottom, then the upper half
    /// of the unit circle about (1, 0) as two quarter arcs, so each kind
    /// has a two-member run, with a corner between the runs.
    fn d_loop() -> profile::ValidatedLoop<f64> {
        let q = (std::f64::consts::PI / 8.0).tan();
        Profile::new(
            SketchPlane::<f64>::xy(),
            vec![bulge_loop(vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(1.0, 0.0), 0.0),
                (Point2::new(2.0, 0.0), q),
                (Point2::new(1.0, 1.0), q),
            ])],
        )
        .validate(Tol::witness())
        .expect("the D validates")
        .regions()[0]
            .outer()
            .clone()
    }

    /// A stated join.
    const ONE: OneCarrier = OneCarrier::Zero(geom_core::MarginDiag::value(0.0));

    #[test]
    fn a_traversal_carries_directions_that_agree_with_its_ends_forward_backward_and_collapsed() {
        let lp = d_loop();
        assert_eq!(lp.segments().len(), 4, "the D keeps its four segments");
        for reverse in [false, true] {
            let segs = swept_segments(&lp, reverse).expect("lines and arcs");
            for (j, s) in segs.iter().enumerate() {
                agree(&format!("reverse {reverse}, segment {j}"), s);
            }
            // The two runs: a segment continues the one before it where
            // both are of one kind (the D's runs are exact, so no
            // cosurface verdict is needed to say so).
            let n = segs.len();
            let pair: Vec<Option<OneCarrier>> = (0..n)
                .map(|j| {
                    matches!(
                        (segs[(j + n - 1) % n].kind.get(), segs[j].kind.get()),
                        (SweptKind::Line { .. }, SweptKind::Line { .. })
                            | (SweptKind::Arc { .. }, SweptKind::Arc { .. })
                    )
                    .then_some(ONE)
                })
                .collect();
            let collapsed = collapse_runs(&segs, &pair);
            assert_eq!(collapsed.segs.len(), 2, "reverse {reverse}: two runs");
            for (j, s) in collapsed.segs.iter().enumerate() {
                agree(&format!("reverse {reverse}, run {j}"), s);
            }
        }
    }

    /// **A collapsed line run carries its FIRST member's director**, not
    /// the second's: a run joined over two lines whose directors differ
    /// in bits (a bottom edge bent by 1e-3 at its midpoint) keeps the
    /// first one bit for bit, and so does that run reversed, negated.
    #[test]
    fn a_collapsed_line_run_carries_its_first_members_director() {
        let lp = Profile::new(
            SketchPlane::<f64>::xy(),
            vec![bulge_loop(vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(1.0, 0.0), 0.0),
                (Point2::new(2.0, 1e-3), 0.0),
                (Point2::new(2.0, 1.0), 0.0),
                (Point2::new(0.0, 1.0), 0.0),
            ])],
        )
        .validate(Tol::witness())
        .expect("the bent rectangle validates")
        .regions()[0]
            .outer()
            .clone();
        let segs = swept_segments(&lp, false).expect("lines");
        let director = |s: &SweptSeg<f64>| match s.kind.get() {
            SweptKind::Line { stride } => stride.director().get(),
            SweptKind::Arc { .. } => panic!("the loop is lines"),
        };
        let bits = |v: Vec2<f64>| (v.x.to_bits(), v.y.to_bits());
        let first = segs
            .iter()
            .position(|s| s.a.x == 0.0 && s.a.y == 0.0)
            .expect("the bottom edge's first member");
        let second = (first + 1) % segs.len();
        let (d0, d1) = (director(&segs[first]), director(&segs[second]));
        assert_ne!(bits(d0), bits(d1), "the two members' directors differ");
        // Join exactly the bent bottom edge, as a cosurface verdict
        // within the band would.
        let pair: Vec<_> = (0..segs.len())
            .map(|j| (j == second).then_some(ONE))
            .collect();
        let collapsed = collapse_runs(&segs, &pair);
        let run = collapsed
            .segs
            .iter()
            .find(|s| s.a.x == 0.0 && s.a.y == 0.0)
            .expect("the joined run");
        assert_eq!(
            bits(director(run)),
            bits(d0),
            "the run carries the first member's director"
        );
        assert_eq!(
            bits(director(&(*run).reversed(run.canonical_vertex))),
            bits(-d0),
            "the run reversed carries it negated"
        );
    }
}
