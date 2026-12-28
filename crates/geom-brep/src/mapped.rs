//! The **sketch pushforward**: one authoritative sketch entity and the
//! map that carries it into 3-space ([`MappedCurve`]).
//!
//! A pushforward is not a class of locus. It is a statement about who
//! DETERMINED the locus — a modeler's sketch entity under a sweep map,
//! never two peer representations — and U2
//! (`docs/PCURVE-UNIFY-DESIGN.md`) puts it where that statement
//! belongs: it is the payload of [`crate::EdgeAuthority::Declared`],
//! the per-edge record tier 3's prefer-intrinsic rules read, and the
//! payload of [`crate::EdgeDescription::Scaffold`], the fenced door
//! through which an edge whose surfaces do not exist yet is described
//! at all. It is no longer a description arm competing with a chart
//! image: `Seam`, `IsoCurve` and `MappedCurve` collapsed into
//! [`crate::ChartCurve`], and what survives here is the sketch data
//! and its evaluation.
//!
//! # The payload
//!
//! A [`MappedCurve`] is a whole source under its map ([`MappedSource`])
//! and the sub-range of that source's parameter the edge covers
//! ([`SubRange`]). The source/map pairs are combined per variant so
//! that incoherent pairings (a 1-D source under a 1-parameter motion,
//! which would describe a surface, not a curve) are unrepresentable:
//!
//! - [`MappedSource::PlacedSegment`] — a sketch-plane segment under a
//!   placement (an isometry, improper on a mirrored body): profile rim
//!   edges of caps, revolve meridians (the placement pre-composes any
//!   rotation/translation of the sweep).
//! - [`MappedSource::ExtrudedPoint`] — a sketch point's trajectory under
//!   a translation family: extrude side struts (lines).
//! - [`MappedSource::RevolvedPoint`] — a sketch point's trajectory under
//!   a rotation family: revolve latitude arcs (circles).
//!
//! Sketch segments use the profile's canonical segment form: a line
//! held once, its start and the stride its profile side records
//! ([`SketchLine`]), so a line edge's description and its carrier read
//! one line; and an arc's endpoints stored verbatim, its carrier and
//! signed sweep the one arc value the `profile` crate's segments also
//! hold ([`geom_core::Arc2`], [`geom_core::Ellipse2`] for an ellipse
//! arc), so the sweep hands a validated arc across whole. The
//! **line/arc split is structural** ([`SketchSegment`]), mirroring the
//! upstream trilean classification: by the time a description exists,
//! straightness was already *decided* (profile validation), so
//! evaluation here never re-decides it (no value branch).
//!
//! # Natural parameterization (the certification contract)
//!
//! Every description evaluates over the **normalized parameter
//! s ∈ [0, 1]** ([`MappedCurve::eval`]), affinely aligned with the
//! cached carrier's parameter interval: sample i of the certification
//! schedule compares `carrier(t₀ + (t₁ − t₀)·s)` against
//! `description(s)`. The sweep constructs both sides, so the alignment
//! is a construction invariant — and certification is exactly what
//! makes it checked rather than trusted.

use geom::{Curve3, EllipseInvalid};
use geom_core::spline::SpanLocate;
use geom_core::{
    Affine3, Arc2, ArcSweep, Decide, Ellipse2, Point2, Point3, Real, Size, UnitVec2, Vec3,
};

/// **A sketch line, held once**: its start and the stride from it, a
/// unit director and a signed length, so its point at `s ∈ [0, 1]` is
/// `start + (s·length)·director` ([`SketchLine::eval`]) and its far end
/// is that at `s = 1`. The fields are private and two makers write
/// them, so no line holds a far vertex beside a stride that could part
/// from it:
///
/// - [`SketchLine::along`]: a side whose stride its profile minted, as
///   the mint made it (a sweep's swept side; an importer's line laid on
///   an axis it states). The carrier a sweep lays beside the
///   description reads the same two values, so the two are one line.
/// - [`SketchLine::through`]: a line stated from two points, its stride
///   the chord's unit and norm from one read ([`UnitVec2::chord`]),
///   refused where the two points are not decided apart
///   ([`ChordRefusal`]).
///
/// The far end is the stride's: to rounding of the far vertex at `f64`,
/// enclosed at `Interval` (a box wherever the director is a chord's
/// quotient), as a form at `Sym`. A reader that wants the vertex as a
/// point reads its own vertex: the skin lays its wall nets on the
/// profile side's two vertices (`sweep::skin`).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct SketchLine<T: Real> {
    start: Point2<T>,
    director: UnitVec2<T>,
    length: T,
}

impl<T: Real> SketchLine<T> {
    /// **The line from `start` along a minted stride**: `director` and
    /// `length` as one mint wrote them together (a profile side's
    /// `profile::Stride`, or an axis and an extent the caller states as
    /// exact). The caller holds the pair; this maker re-derives
    /// nothing.
    #[must_use]
    pub fn along(start: Point2<T>, director: UnitVec2<T>, length: T) -> Self {
        Self {
            start,
            director,
            length,
        }
    }

    /// The start (`s = 0`), verbatim.
    #[must_use]
    pub fn start(self) -> Point2<T> {
        self.start
    }

    /// The unit director, start to end.
    #[must_use]
    pub fn director(self) -> UnitVec2<T> {
        self.director
    }

    /// The signed length along the director, start to end.
    #[must_use]
    pub fn length(self) -> T {
        self.length
    }

    /// `start + (s·length)·director`: the start itself at `s = 0`, the
    /// stride's far end at `s = 1`.
    #[must_use]
    pub fn eval(self, s: T) -> Point2<T> {
        self.start + self.director.get() * (s * self.length)
    }
}

impl<T: SpanLocate> SketchLine<T> {
    /// **The line from `a` to `b`**: its stride the chord `b − a`'s unit
    /// and norm from one read ([`UnitVec2::chord`]), the quotient arm,
    /// for a description stated from two points. Its `s = 1` is `b` to
    /// the chord's rounding.
    ///
    /// # Errors
    ///
    /// [`ChordRefusal::NotApart`] where the chord's length is not
    /// positive for every value the scalar stands for (two equal points;
    /// an enclosure whose box holds zero; poison): such a chord has no
    /// direction, and its unit would be NaN, or unbounded at `Interval`,
    /// at every `s`. [`ChordRefusal::Unbounded`] where the length is
    /// positive but not finite (an infinite end; a difference that
    /// overflows): the unit is then NaN and the far end no point.
    pub fn through(a: Point2<T>, b: Point2<T>) -> Result<Self, ChordRefusal> {
        let (director, length) = UnitVec2::chord(b - a);
        if !length.structure_positive() {
            return Err(ChordRefusal::NotApart);
        }
        if !length.is_bounded() {
            return Err(ChordRefusal::Unbounded);
        }
        Ok(Self::along(a, director, length))
    }
}

/// **Why a line stated from two points has no stride**
/// ([`SketchLine::through`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordRefusal {
    /// The two points are not decided apart: they coincide, or their
    /// distance is not decided positive at the scalar's width.
    NotApart,
    /// The two points are apart by more than a length holds: an end is
    /// not finite, or their difference overflows.
    Unbounded,
}

impl core::fmt::Display for ChordRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotApart => write!(
                f,
                "a sketch line's two ends coincide, or their distance is not decided at this \
                 width, so it has no direction to run along; {}",
                geom_core::COINCIDENCE_RECOURSE
            ),
            Self::Unbounded => write!(
                f,
                "a sketch line's two ends are farther apart than a length holds (an end is not \
                 finite, or their difference overflows). Recourse: state the line's ends as \
                 finite coordinates within the representation's range"
            ),
        }
    }
}

impl std::error::Error for ChordRefusal {}

/// A 2-D sketch-plane segment in the canonical form (module docs): a
/// line held once ([`SketchLine`]), or a circular or elliptic arc's
/// verbatim endpoints, carrier and signed sweep. The split between the
/// kinds is structural — decided
/// upstream, never re-decided here.
///
/// This is the profile's segment as authored, and only that: a split
/// edge's restriction lives on the description ([`MappedCurve::range`]),
/// never in these fields, so they always state the authored side.
///
/// An arc's fields are redundant by design — the endpoints lie on the
/// carrier, and the sweep turns `a` into `b` about the centre — and
/// nothing re-decides that redundancy at this type's door: every
/// reader of the locus reads the same fields, so no reader can see a
/// different circle from the one certification meters.
///
/// - [`SketchSegment::eval`] (and so certification, which meters the
///   description against its carrier through it) reads `a`, the centre
///   and the sweep only, through [`Arc2::point_from`]: the locus is `a`
///   turned about the centre.
/// - `sweep::skin::segment_curve`, public through `sweep` and `pncad`,
///   converts that same locus: its on-arc control points are `eval`'s
///   own points and its others the spoke `a − centre` turned about the
///   centre. It never reads `b` or the radius.
///
/// The radius is read by the carrier a sweep builds beside the
/// description, and certification meters the one against the other. A
/// segment the sweep mints from a validated profile carries the
/// profile's arc, whose consistency validation holds (checked for a
/// table, by construction for a constructed loop:
/// `crates/profile/README.md`, "Where an arc's consistency is decided").
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub enum SketchSegment<T: Real> {
    /// The line ([`SketchLine`]); `s` sweeps it affinely.
    Line(SketchLine<T>),
    /// The circular arc from `a` to `b` on `arc`'s carrier, turning
    /// through its signed sweep (positive counterclockwise), with
    /// 0 < |Δθ| ≤ 2π — a full turn closes on its start, `b = a` (D1).
    Arc {
        /// Start point (s = 0), stored verbatim.
        a: Point2<T>,
        /// End point (s = 1), stored verbatim.
        b: Point2<T>,
        /// The carrier and the signed sweep from `a` to `b`.
        arc: Arc2<T>,
    },
    /// The ellipse arc from `a` to `b` on `ellipse`'s carrier, through
    /// its signed sweep in the eccentric anomaly (positive
    /// counterclockwise), with 0 < |ΔE| ≤ 2π. Its fields are redundant
    /// as an arc's are and read as an arc's are: [`SketchSegment::eval`]
    /// takes `a`, the carrier and the sweep. Its carrier in space is
    /// [`placed_ellipse`]'s.
    Ellipse {
        /// Start point (s = 0), stored verbatim.
        a: Point2<T>,
        /// End point (s = 1), stored verbatim.
        b: Point2<T>,
        /// The carrier and the signed sweep from `a` to `b`.
        ellipse: Ellipse2<T>,
    },
}

impl<T: Real> SketchSegment<T> {
    /// The point at normalized parameter `s ∈ [0, 1]` (module docs).
    ///
    /// Line: [`SketchLine::eval`], the start itself at `s = 0` and the
    /// stride's far end at `s = 1`. Arc: `a` rotated about the centre
    /// by `s·sweep`, [`Arc2::point_from`] — exact at `s = 0`, within the
    /// rotation's rounding of `b` at `s = 1`. Ellipse arc: `a` carried
    /// along the ellipse by `s·sweep` of the anomaly,
    /// [`Ellipse2::point_from`]. Those are the AUTHORED
    /// ends: a split edge evaluates this at its range's `u`
    /// ([`MappedCurve::eval`]), so its own ends carry that parameter's
    /// rounding (`work/nurbs/revolved-point-eval-levers-angle-width-by-the-coordinates.md`).
    /// Endpoint authority is held elsewhere: the topology's endpoints
    /// are the vertices, never this evaluation, and certification
    /// meters the evaluation against the carrier at every sample,
    /// `s = 1` included.
    pub fn eval(&self, s: T) -> Point2<T> {
        match *self {
            SketchSegment::Line(line) => line.eval(s),
            SketchSegment::Arc { a, arc, .. } => arc.point_from(a, s),
            SketchSegment::Ellipse { a, ellipse, .. } => ellipse.point_from(a, s),
        }
    }
}

/// **A sketch ellipse arc's carrier in space, and its span**: the
/// ellipse a [`SketchSegment::Ellipse`] from `a` describes under
/// `place`, as a [`Curve3::Ellipse`] running the arc's way from
/// parameter 0 at `a` to the span `|ΔE|`, minted by the ellipse's
/// deciding door ([`Curve3::ellipse_anchored_at`]).
///
/// `turn` is the sense of the sweep and `start` the phase of `a`
/// ([`Ellipse2::phase_at`]), as profile validation records them. The
/// phase is the parameter's zero, so no anomaly is recovered by an
/// `atan2` and the parameter is the description's `s·|ΔE|` at every `s`
/// (module docs). A clockwise arc runs about the opposite axis, where the
/// same point's phase has the opposite sine.
///
/// The axis is the placed principal frame's cross product and not the
/// placed sketch normal, so a placement that reflects
/// ([`MappedSource`]) carries the arc's own way round.
///
/// # Errors
///
/// [`EllipseInvalid`], where the placed frame decides no basis (a
/// placement that is no isometry, or a poisoned one).
///
/// # Panics
///
/// Where a semi-axis is no [`Size`]: validation decided each positive,
/// so that is a kernel defect.
pub fn placed_ellipse<T: Decide>(
    a: Point2<T>,
    ellipse: Ellipse2<T>,
    turn: ArcSweep,
    start: UnitVec2<T>,
    place: Affine3<T>,
) -> Result<(Curve3<T>, T), EllipseInvalid> {
    let placed = |v: UnitVec2<T>| {
        let v = v.get();
        place.transform_vec(Vec3::new(v.x, v.y, T::zero()))
    };
    let principal = placed(ellipse.principal);
    let ccw = principal.cross(placed(ellipse.principal.quarter_turn()));
    let phase = start.get();
    let (axis, sin) = match turn {
        ArcSweep::Ccw => (ccw, phase.y),
        ArcSweep::Cw => (-ccw, -phase.y),
    };
    let size = |semi: T| match Size::new(semi) {
        Ok(size) => size,
        #[allow(clippy::panic)]
        Err(refusal) => panic!("a validated ellipse arc's semi-axis is no length: {refusal}"),
    };
    let carrier = Curve3::ellipse_anchored_at(
        place_point(place, a),
        axis,
        principal,
        (size(ellipse.semi_u), size(ellipse.semi_v)),
        (phase.x, sin),
    )?;
    Ok((carrier, ellipse.angle_swept(turn)))
}

/// The sketch pushforward (module docs): one authoritative sketch
/// source carried into 3-space ([`MappedSource`]), and the part of that
/// whole pushforward's normalized parameter this edge covers
/// ([`SubRange`]).
///
/// Restriction lives on the range and never in the source:
/// [`MappedCurve::restrict`] narrows the range and leaves the sketch
/// datum and the placement as built, so however often an edge is split
/// its evaluation reads the authored source once.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct MappedCurve<T: Real> {
    /// The authoritative sketch entity under its map, whole.
    pub source: MappedSource<T>,
    /// The part of the whole source's normalized parameter `u ∈ [0, 1]`
    /// this edge covers: [`SubRange::whole`], or a sub-range of it
    /// after [`MappedCurve::restrict`].
    pub range: SubRange<T>,
}

/// A sketch source under the map that carries it into 3-space,
/// combined per variant so incoherent pairings are unrepresentable,
/// and evaluated over the whole pushforward's normalized parameter
/// ([`MappedSource::eval`]).
///
/// Placements map sketch coordinates `(x, y)` to `place · (x, y, 0)`.
/// Rigidity of the placement (orthonormal linear part) is not decided
/// here and not re-examined here: what arrives is whatever built the
/// map, and a placement minted from a frame witness
/// (`profile::SketchPlane::from_frame`, over `geom_core::RigidMotion`)
/// carries that decision with it while one assigned by hand carries
/// only its own source's.
///
/// **A placement is an isometry, not always a rigid motion.** A sweep
/// mints a proper one, but `topo`'s mirror composes its reflection into
/// every description's `place` (`topo::transform`'s `map_mapped_curve`),
/// so a mirrored body's descriptions carry a `place` of determinant −1.
/// A reader that derives an orientation from `place` (an arc's sense, a
/// strut's side) reads it reflected on such a body.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub enum MappedSource<T: Real> {
    /// A sketch segment under a placement — cap rims, revolve
    /// meridians (any sweep rotation/translation is pre-composed into
    /// `place`).
    PlacedSegment {
        /// The authoritative sketch-plane source.
        segment: SketchSegment<T>,
        /// The placement of the sketch plane in 3-space: an isometry,
        /// proper or improper (a mirrored body's is improper).
        place: Affine3<T>,
    },
    /// A sketch point's trajectory under a translation family — extrude
    /// side struts: `u ↦ place(point) + vec·u`.
    ExtrudedPoint {
        /// The authoritative sketch point.
        point: Point2<T>,
        /// The placement of the sketch plane in 3-space: an isometry,
        /// proper or improper (a mirrored body's is improper).
        place: Affine3<T>,
        /// The **full** extrusion vector (meters) of the whole strut:
        /// its normalized parameter 1 lands at the far end.
        vec: Vec3<T>,
    },
    /// A sketch point's trajectory under a rotation family — revolve
    /// latitude arcs: `u ↦ rotate(place(point))` about the axis by
    /// `u·angle`.
    RevolvedPoint {
        /// The authoritative sketch point.
        point: Point2<T>,
        /// The placement of the sketch plane in 3-space: an isometry,
        /// proper or improper (a mirrored body's is improper).
        place: Affine3<T>,
        /// The revolution axis; its direction is normalized internally by
        /// the rotation (`Affine3::rotate_point_about_axis`'s documented
        /// posture).
        axis: geom::Line<T>,
        /// The **full** signed revolve angle of the whole sweep
        /// (radians, right-hand rule about `axis.dir`): its normalized
        /// parameter 1 lands at the far end.
        angle: T,
    },
}

/// The sub-range of a whole pushforward's normalized parameter
/// `u ∈ [0, 1]` an edge covers, as `u` at s = 0 and the signed span
/// from there to s = 1.
///
/// In `u` a dyadic split is exact, so a chain of them from either end
/// stores no rounding at all, and any chain stores one rounding of the
/// start per split rather than a re-derived point.
///
/// The whole range's start `0` and span `1` are held as absent rather
/// than as values, so [`SubRange::at`] reads `s` itself on a whole
/// range: an unrestricted description evaluates in exactly the
/// unrestricted form at every scalar, and a caller can tell an exact
/// start from a computed one.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct SubRange<T: Real> {
    start: Option<T>,
    span: Option<T>,
}

impl<T: Real> SubRange<T> {
    /// The whole pushforward, `u ∈ [0, 1]`.
    pub fn whole() -> Self {
        SubRange {
            start: None,
            span: None,
        }
    }

    /// Whether this is the whole range, read structurally.
    pub fn is_whole(self) -> bool {
        self.start.is_none() && self.span.is_none()
    }

    /// `u` at s = 0, or `None` at the whole range's exact start `0`.
    pub fn start(self) -> Option<T> {
        self.start
    }

    /// The signed span of `u` from s = 0 to s = 1, or `None` for the
    /// whole range's `1`.
    pub fn span(self) -> Option<T> {
        self.span
    }

    /// `u` at station `i` of `n` of this range: `start + span·(i/n)`,
    /// the share formed at `T` from the two integers and each absent
    /// term dropped as [`Self::at`] drops it, so the whole range's
    /// station is the rational itself. The range's own station: it
    /// holds a start and a span, never a far end to hand
    /// [`Real::station`].
    ///
    /// A schedule that names an end assigns it: station `0` is
    /// [`Self::at`] of zero and station `n` is [`Self::at`] of one, the
    /// nodes every other reader of the range's ends builds (`0/n = 0`
    /// and `n/n = 1` are identities of the integers, not a test of any
    /// rounding). At `Sym` a fact registered on the range's end is
    /// stated on that node, and reaches no other spelling of it.
    ///
    /// # Panics
    ///
    /// On `n = 0` and on `i > n`, a schedule's broken precondition:
    /// what returns is a point of the range.
    pub fn station(self, i: u32, n: u32) -> T {
        assert!(n > 0, "SubRange::station: {i} of {n}, a share of nothing");
        assert!(
            i <= n,
            "SubRange::station: {i} of {n}, a point off the span"
        );
        self.at(match i {
            0 => T::zero(),
            _ if i == n => T::one(),
            _ => T::integer(i) / T::integer(n),
        })
    }

    /// `u` at normalized parameter `s`: `start + span·s`, each absent
    /// term dropped, so the whole range reads `s` itself.
    pub fn at(self, s: T) -> T {
        let along = match self.span {
            None => s,
            Some(span) => span * s,
        };
        match self.start {
            None => along,
            Some(start) => start + along,
        }
    }

    /// The sub-range covering `[s0, s1]` of this one: the start moves
    /// to [`SubRange::at`]`(s0)` and the span scales by `s1 − s0`.
    /// The difference is formed once, from the split parameters, and
    /// never from two stored ends.
    pub fn restrict(self, s0: T, s1: T) -> Self {
        let width = s1 - s0;
        SubRange {
            start: Some(self.at(s0)),
            span: Some(match self.span {
                None => width,
                Some(span) => span * width,
            }),
        }
    }

    /// The same range with its start moved by `d0` and its end by `d1`,
    /// both in `u`. An end given `None` stays where it was in exact
    /// arithmetic; the start then keeps its stored value bit for bit,
    /// while the end is re-read as the moved start plus the moved span,
    /// so it can differ from before in the last bits.
    pub fn moved(self, d0: Option<T>, d1: Option<T>) -> Self {
        let span = self.span.unwrap_or_else(T::one);
        SubRange {
            start: match (self.start, d0) {
                (start, None) => start,
                (None, Some(d0)) => Some(d0),
                (Some(start), Some(d0)) => Some(start + d0),
            },
            span: match (d0, d1) {
                (None, None) => self.span,
                (Some(d0), None) => Some(span - d0),
                (None, Some(d1)) => Some(span + d1),
                (Some(d0), Some(d1)) => Some(span + (d1 - d0)),
            },
        }
    }
}

impl<T: Real> MappedCurve<T> {
    /// The whole pushforward of `source`.
    pub fn whole(source: MappedSource<T>) -> Self {
        MappedCurve {
            source,
            range: SubRange::whole(),
        }
    }

    /// The sub-curve covering `[s0, s1]`, reparameterized to `[0, 1]`
    /// (for `split_edge`): the same source with its range narrowed
    /// ([`SubRange::restrict`]). In exact arithmetic
    /// `restrict(s0, s1).eval(s) = eval(s0 + (s1 − s0)·s)`; the float
    /// discrepancy is metered by the caller's re-certification of the
    /// restricted spec (D4 ¶2 — nothing is trusted untested).
    pub fn restrict(&self, s0: T, s1: T) -> Self {
        MappedCurve {
            source: self.source,
            range: self.range.restrict(s0, s1),
        }
    }

    /// The described point at normalized parameter `s ∈ [0, 1]` — the
    /// authoritative locus the cached carrier is certified against
    /// (module docs): the source at `range.at(s)`. Total; fixed
    /// evaluation orders as written (D9).
    pub fn eval(&self, s: T) -> Point3<T> {
        self.source.eval(self.range.at(s))
    }

    /// The described point at station `i` of `n` of this edge's range
    /// ([`SubRange::station`]): the source there.
    ///
    /// # Panics
    ///
    /// As [`SubRange::station`].
    pub fn at_station(&self, i: u32, n: u32) -> Point3<T> {
        self.source.eval(self.range.station(i, n))
    }
}

impl<T: Real> MappedSource<T> {
    /// The source's point at the whole pushforward's normalized
    /// parameter `u ∈ [0, 1]`. Total; fixed evaluation orders as
    /// written (D9).
    pub fn eval(&self, u: T) -> Point3<T> {
        match *self {
            MappedSource::PlacedSegment { segment, place } => place_point(place, segment.eval(u)),
            MappedSource::ExtrudedPoint { point, place, vec } => {
                place_point(place, point) + vec * u
            }
            MappedSource::RevolvedPoint {
                point,
                place,
                axis,
                angle,
            } => {
                let p = place_point(place, point);
                Affine3::rotate_point_about_axis(axis.origin, axis.dir.get(), u * angle, p)
            }
        }
    }
}

/// A sketch-plane point under a placement: `place · (x, y, 0)`.
fn place_point<T: Real>(place: Affine3<T>, p: Point2<T>) -> Point3<T> {
    place.transform_point(Point3::new(p.x, p.y, T::zero()))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::f64::consts::{FRAC_PI_2, PI};

    use super::*;

    /// A schedule that names an end assigns it: at `Sym` the range's
    /// station `n` of `n` is the very node [`SubRange::at`] of one
    /// builds and station `0` the node of zero, so a fact registered on
    /// the range's end reaches the station. An interior station is the
    /// integers' quotient.
    #[test]
    fn a_ranges_end_stations_are_its_end_nodes_at_sym() {
        use geom_core::{Sym, SymBudget};
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 64,
        };
        let ((), _) = geom_core::sym::with_session(budget, || {
            let range =
                SubRange::<Sym<f64>>::whole().restrict(Sym::opaque(0.25), Sym::opaque(0.75));
            for n in [1_u32, 3, 8] {
                assert_eq!(range.station(n, n).node(), range.at(Sym::one()).node());
                assert_eq!(range.station(0, n).node(), range.at(Sym::zero()).node());
            }
            let third = Sym::<f64>::integer(1_u32) / Sym::<f64>::integer(3_u32);
            assert_eq!(range.station(1, 3).node(), range.at(third).node());
        });
    }

    /// **An ellipse arc's description and its carrier are one curve in
    /// one parameter**: `carrier(s·span)` is the placed description's
    /// point at every `s`, for both senses, a full turn, either semi-axis
    /// the longer, and a placement that reflects.
    #[test]
    fn an_ellipse_arcs_carrier_runs_its_description() {
        use geom_core::{ArcSweep, Mat3, UnitVec2};
        let turned = Affine3::rotation_about_axis(
            Point3::new(0.3, -0.2, 0.9),
            Vec3::new(1.0, 2.0, -0.5),
            1.1,
        );
        let mirror = Affine3 {
            linear: Mat3::from_cols(
                Vec3::new(-1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ),
            translation: Vec3::new(0.0, 0.0, 0.0),
        };
        for place in [turned, mirror * turned] {
            for (semi_u, semi_v) in [(3.0, 0.4), (0.4, 3.0)] {
                for sweep in [1.2, -2.9, 2.0 * PI, -2.0 * PI] {
                    let ellipse = geom_core::Ellipse2 {
                        centre: Point2::new(0.5, -2.0),
                        principal: UnitVec2::of_angle(0.3),
                        semi_u,
                        semi_v,
                        sweep,
                    };
                    let start = UnitVec2::of_angle(0.8);
                    let a = ellipse.on_phase(start);
                    let segment = SketchSegment::Ellipse {
                        a,
                        b: ellipse.landing(a),
                        ellipse,
                    };
                    let source = MappedSource::PlacedSegment { segment, place };
                    let turn = if sweep > 0.0 {
                        ArcSweep::Ccw
                    } else {
                        ArcSweep::Cw
                    };
                    let (carrier, span) =
                        placed_ellipse(a, ellipse, turn, start, place).expect("a rigid placement");
                    assert!(matches!(carrier, Curve3::Ellipse(_)));
                    assert_eq!(span.to_bits(), sweep.abs().to_bits());
                    for i in 0..=8 {
                        let s = f64::from(i) / 8.0;
                        let gap = (carrier.eval(s * span) - source.eval(s)).norm();
                        assert!(gap < 1e-14, "{semi_u} {sweep} at {s}: {gap:e}");
                    }
                }
            }
        }
    }

    #[test]
    fn line_segment_sweeps_its_stride() {
        let seg = SketchSegment::Line(SketchLine::along(
            Point2::new(1.0, 2.0),
            geom_core::UnitVec2::exact_y_sensed(geom_core::ArcSweep::Cw),
            4.0,
        ));
        let p0 = seg.eval(0.0);
        let p1 = seg.eval(1.0);
        assert_eq!((p0.x, p0.y), (1.0, 2.0), "the start is `a`");
        assert_eq!(
            (p1.x, p1.y),
            (1.0, -2.0),
            "the end is `a + length·director`"
        );
        let pm = seg.eval(0.5);
        assert_eq!(
            (pm.x, pm.y),
            (1.0, 0.0),
            "the middle is half the length along"
        );
        let chord = SketchLine::through(Point2::new(1.0, 2.0), Point2::new(4.0, 6.0))
            .expect("two distinct points");
        let p1 = chord.eval(1.0);
        assert_eq!((p1.x, p1.y), (4.0, 6.0), "a 3-4-5 chord's end, bit for bit");
    }

    /// **A line through two points not decided apart is refused at its
    /// maker**: equal points at `f64`, and at `Interval` a pair whose
    /// chord's box holds zero, where the chord's unit is NaN (or
    /// unbounded) at every `s`, `s = 0` included. Two points apart by
    /// one ulp, and two boxes decided apart, make a line.
    #[test]
    fn a_line_through_coincident_points_is_refused() {
        let p = Point2::new(0.3, -1.7);
        assert_eq!(
            SketchLine::through(p, p).map(|_| ()),
            Err(ChordRefusal::NotApart)
        );
        let q = Point2::new(f64::from_bits(0.3_f64.to_bits() + 1), -1.7);
        assert!(SketchLine::through(p, q).is_ok(), "one ulp apart is apart");
        let poisoned = Point2::new(f64::NAN, -1.7);
        assert_eq!(
            SketchLine::through(p, poisoned).map(|_| ()),
            Err(ChordRefusal::NotApart),
            "a poisoned end names no direction"
        );
        use geom_core::Interval;
        let at = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
        let a = Point2::new(at(0.0, 0.0), at(0.0, 0.0));
        let straddles = Point2::new(at(-1e-9, 1e-9), at(0.0, 0.0));
        assert_eq!(
            SketchLine::through(a, straddles).map(|_| ()),
            Err(ChordRefusal::NotApart),
            "a box whose chord holds zero"
        );
        let apart = Point2::new(at(1.0, 1.0 + 1e-9), at(0.0, 0.0));
        assert!(SketchLine::through(a, apart).is_ok(), "a box decided apart");
    }

    /// **A line through two points farther apart than a length holds is
    /// refused at its maker** ([`ChordRefusal::Unbounded`]): an infinite
    /// end, and two finite ends whose difference overflows. Each would
    /// otherwise make a line with a NaN director and an infinite length.
    #[test]
    fn a_line_through_an_unbounded_chord_is_refused() {
        let a = Point2::new(1.0, 2.0);
        assert_eq!(
            SketchLine::through(a, Point2::new(f64::INFINITY, 2.0)).map(|_| ()),
            Err(ChordRefusal::Unbounded),
            "an infinite end"
        );
        assert_eq!(
            SketchLine::through(Point2::new(-1e308, 2.0), Point2::new(1e308, 2.0)).map(|_| ()),
            Err(ChordRefusal::Unbounded),
            "a difference that overflows"
        );
        let wide = SketchLine::through(Point2::new(-4e307, 2.0), Point2::new(4e307, 2.0))
            .expect("a difference that fits");
        assert!(wide.length().is_finite(), "its length is a number");
    }

    /// The quarter circle from (1, 0) to (0, 1) on the unit circle,
    /// counterclockwise (`sweep = π/2`), or its clockwise mirror about
    /// the unit circle centred at (1, 1) (`sweep = −π/2`).
    fn quarter(ccw: bool) -> SketchSegment<f64> {
        SketchSegment::Arc {
            a: Point2::new(1.0, 0.0),
            b: Point2::new(0.0, 1.0),
            arc: Arc2 {
                centre: if ccw {
                    Point2::new(0.0, 0.0)
                } else {
                    Point2::new(1.0, 1.0)
                },
                radius: 1.0,
                sweep: if ccw { FRAC_PI_2 } else { -FRAC_PI_2 },
            },
        }
    }

    #[test]
    fn arc_segment_turns_the_start_about_the_carrier() {
        let seg = quarter(true);
        // The start comes back as stored, bit for bit; the end is the
        // start turned by the whole sweep.
        let p0 = seg.eval(0.0);
        assert_eq!((p0.x, p0.y), (1.0, 0.0));
        let p1 = seg.eval(1.0);
        assert!(p1.x.abs() < 1e-15 && (p1.y - 1.0).abs() < 1e-15);
        // Midpoint is the arc apex at 45°.
        let pm = seg.eval(0.5);
        let r = (FRAC_PI_2 / 2.0).cos(); // cos(π/4)
        assert!((pm.x - r).abs() < 1e-15 && (pm.y - r).abs() < 1e-15);
        // Every sample lies on the unit carrier circle.
        for i in 0..=8 {
            let p = seg.eval(f64::from(i) / 8.0);
            assert!((p.x * p.x + p.y * p.y - 1.0).abs() < 1e-15);
        }
        // The clockwise mirror: its carrier is the unit circle centred
        // at (1, 1), and its apex bows toward the origin.
        let neg = quarter(false);
        let pm_neg = neg.eval(0.5);
        let d_center = pm_neg.distance(Point2::new(1.0, 1.0));
        assert!((d_center - 1.0).abs() < 1e-15);
        assert!(pm_neg.x * pm_neg.x + pm_neg.y * pm_neg.y < 1.0);
        let p1 = neg.eval(1.0);
        assert!(p1.x.abs() < 1e-15 && (p1.y - 1.0).abs() < 1e-15);
    }

    #[test]
    fn extruded_point_is_the_translation_trajectory() {
        let mc = MappedCurve::whole(MappedSource::ExtrudedPoint {
            point: Point2::new(0.5, 0.25),
            place: Affine3::identity(),
            vec: Vec3::new(0.0, 0.0, 2.0),
        });
        let p = mc.eval(0.75);
        assert_eq!((p.x, p.y, p.z), (0.5, 0.25, 1.5));
    }

    #[test]
    fn revolved_point_is_the_rotation_trajectory() {
        let mc = MappedCurve::whole(MappedSource::RevolvedPoint {
            point: Point2::new(2.0, 0.0),
            place: Affine3::identity(),
            axis: geom::Line {
                origin: Point3::origin(),
                dir: geom_core::UnitVec3::exact_y(),
            },
            angle: PI,
        });
        // s = 0: the placed point itself.
        let p0 = mc.eval(0.0);
        assert_eq!((p0.x, p0.y, p0.z), (2.0, 0.0, 0.0));
        // s = 1/2: quarter turn about +y takes +x to −z.
        let ph = mc.eval(0.5);
        assert!((ph.x).abs() < 1e-12 && (ph.z + 2.0).abs() < 1e-12);
        // s = 1: half turn lands at −x.
        let p1 = mc.eval(1.0);
        assert!((p1.x + 2.0).abs() < 1e-12 && p1.z.abs() < 1e-12);
    }

    #[test]
    fn placed_segment_composes_placement() {
        // Place the sketch xy-plane at z = 3 rotated 90° about x:
        // sketch (x, y) ↦ world (x, −0·…): use a simple translation to
        // keep the check exact.
        let place = Affine3::translation(Vec3::new(0.0, 0.0, 3.0));
        let mc = MappedCurve::whole(MappedSource::PlacedSegment {
            segment: SketchSegment::Line(
                SketchLine::through(Point2::new(0.0, 0.0), Point2::new(1.0, 0.0))
                    .expect("two distinct points"),
            ),
            place,
        });
        let p = mc.eval(0.5);
        assert_eq!((p.x, p.y, p.z), (0.5, 0.0, 3.0));
    }
}
