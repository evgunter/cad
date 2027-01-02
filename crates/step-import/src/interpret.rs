//! **The interpretation layer's readings** (`[import]`, D7): what the
//! file's statements are evidence of, read at the file's band.
//!
//! The file declares a coincidence distance ε_in. A question import asks
//! of the file's evidence (does this point lie on that sphere, are these
//! two planes one locus, is this patch a cylinder) is a distance in
//! metres read through the kernel's one classification funnel
//! (`geom_core::k_stats::decide`) against the file's band
//! ([`file_band`]), with the three arms `[verdicts]` gives every reading:
//! [`Read::Zero`] (one, within ε_in), [`Read::InBand`] (undecided at the
//! file's precision) and [`Read::Apart`] (definitely not). A reading
//! that is a lane choice takes its closed form at Zero and its general
//! lane otherwise; a structural one acts at Zero, keeps apart where
//! apart, and in band refuses where something is built on the answer
//! ([`Refusal::Ambiguous`]), naming what would decide it. Where nothing
//! is, in band changes nothing: two records undecided as one locus over
//! faces that share no edge stay two ([`crate::one_record`]). One pass still reads ε_in as a raw distance: the C⁰-knot
//! split (`knot_split`,
//! `work/importgate/the-c0-knot-split-reads-eps-in-raw-not-at-the-file-band.md`).

use geom_core::predicate::Band;
use geom_core::{Margin, Tol, k_stats};

/// **The band the file is read at** (D3: import reads the kernel's
/// readings with the file's own coincidence distance as the band):
/// `(e, K·e)` for `e` the larger of ε_in and the run's ε, the run's K. A
/// file declaring less than the run's tolerance is still read no finer
/// than the run can certify, so a declared ε_in of `0` reads at the
/// run's ε like any other value below it. (A declaration that is
/// negative or not finite never gets here: it refuses where it is read,
/// as an invalid root.) `None` where the pair makes no band (`K·e`
/// overflowing, or rounding back onto `e`).
pub(crate) fn file_band(eps_in: f64, tol: Tol) -> Option<Band> {
    band_at(eps_in, tol.eps(), tol.k())
}

geom_core::decisions! {
    /// **What the import decides of the file's evidence**: each reading
    /// of a distance, a sine or a sign at the file's band (or, where its
    /// row says so, the run's or the least), and the one a refusal names
    /// ([`Refusal`]'s `reading`). Its key, `step_import::Reading::<Variant>`,
    /// is what a refusal prints.
    pub enum Reading {
        /// Whether a built spline carrier's end stands at one of its domain's
        /// ends, read at the run's band.
        AtDomainEnd,
        /// Whether an edge's vertex stands at its own end of the domain of the
        /// spline the edge is stated on, read at the file's band.
        AtPrintedDomainEnd,
        /// Whether a seamless band's rim circle is coaxial with its surface (its
        /// tilt at its radius, and its centre's distance off the axis): Zero
        /// takes the band re-mint.
        BandRimCoaxial,
        /// Whether a rim vertex already sits at a band's seam azimuth: Zero uses
        /// it, apart splits the rim there.
        BandSeamVertex,
        /// How far a point of a face's bound stands off the face's spline
        /// wall, in metres, read at the file's band.
        BoundOnWall,
        /// The cosine between a built carrier and the printed one at the printed
        /// middle: its sign is the built carrier's sense.
        BuiltSense,
        /// A NURBS net side's spread, the farthest its control points lie from
        /// the side's first: Zero makes the side that one point.
        CollapsedSide,
        /// Whether a printed carrier lies on the description built for it: how
        /// far it stands off the built carrier over its trim (`on_built::printed_on`),
        /// read at the file's band.
        EdgeOnDescription,
        /// What the section of an edge's two surfaces decides on (how they
        /// stand to each other, where the section is cut), read at the file's
        /// band: a length of the surfaces' own, and no gap of the edge's.
        EdgeSection,
        /// Whether an end of a loop's cut stands at the edge's printed vertex: the
        /// distance between them, read at the run's band, as the built edge's own
        /// end is.
        EndAtVertex,
        /// Whether a wall's column lies on the arc of an edge's printed circle (a
        /// promoted spline's, or a stated `CIRCLE`) that it covers: the column's
        /// `recognize_curve::arc_residual` against that circle's frame,
        /// in metres, read at the file's band.
        IsoCircle,
        /// Whether a straight iso's ends are an edge's printed vertices, read at
        /// the file's band.
        IsoEnds,
        /// Whether a wall's boundary row or column lies in a cap plane: the
        /// farthest of its controls from the plane, read at the file's band.
        IsoInPlane,
        /// Whether a wall's polynomial iso is straight: each control's distance
        /// from its end-to-end segment, read at the file's band.
        IsoStraight,
        /// Whether a face lies on a surface record of its own record's kind,
        /// and so whether two records state one locus: the farthest it, or
        /// its own surface over it, lies from that record, read at the file's
        /// band.
        OneRecord,
        /// Which way two unit vectors point relative to each other, read for
        /// its sign alone: whether two faces on one locus face one way, and
        /// whether a face's facing agrees with a record's normal.
        OneRecordFacing,
        /// The decision whether an assembly placement pair places anything: the
        /// farthest a point of the session box moves under its motion, read at
        /// the file's band (Zero takes the identity).
        PlacementIdentity,
        /// Whether the two ways to read a pair of placements that the
        /// representations list crosswise place a part alike: the farthest a
        /// point of the session box stands between them, read at the file's
        /// band (only Zero is alike).
        PlacementReadings,
        /// Whether two planes an edge lies on cross: the sine of their normals'
        /// angle levered at the faces' run from below, read at the file's band.
        PlanesCross,
        /// A length a construction takes only positive: it reads as a length only
        /// apart from zero.
        PositiveLength,
        /// Whether a carrier closes on itself (its end on its start): Zero is the
        /// closed class.
        RecognizedClosure,
        /// A recognition estimator's conditioning (a span, a sagitta, a radius,
        /// a chord): Zero determines no candidate; in band and apart go on to
        /// the certificate, which does not rest on the answer.
        RecognizedConditioning,
        /// How far an edge runs round a recognized kind past one whole turn, in
        /// metres along it: Zero keeps the kind, whose chart has one period to
        /// image the edge on.
        RecognizedPeriod,
        /// Whether an edge's printed points fix a plane: the farthest that any
        /// stands off the line from its start to the farthest,
        /// read at the file's band. Only apart fixes one.
        PrintedPlane,
        /// Whether an edge's printed plane, put through its built start, holds
        /// its built end: the end's distance off it, read at the run's band.
        /// Zero keeps the plane; otherwise it is leaned to hold both.
        PrintedPlaneAtTheEnd,
        /// A recognized kind's certified residual against the file's statement
        /// (a NURBS patch or carrier promoted to an analytic one): Zero promotes.
        RecognizedResidual,
        /// Whether one face bound lies clear of another's chart polygon, in
        /// metres: only apart decides which bound contains which.
        RingContainment,
        /// How far the seam or wrap edge the import adds stands clear of a
        /// face's interior rings, in metres: only apart is clear.
        SeamClearance,
        /// A point the pass reads coincident with another (a singular point, a
        /// boundary vertex, a carrier's foot): Zero at the pass's band.
        SingularityPoint,
        /// How far a catalogue construction moves a surface, in metres, read at
        /// the file's band: only `Zero` is applied.
        SnapMove,
        /// Whether the two planes a cylinder is tangent to are parallel: the sine
        /// between their normals levered at the cylinder's faces' reach, read at
        /// the file's band.
        SnapParallel,
        /// A catalogue relation's gap between two surfaces, in metres: at the
        /// file's band `Zero` is a relation; at the run's, an exact one.
        SnapRelation,
        /// Which side of a plane a cylinder's axis lies, signed along one of two
        /// parallel planes' normals, read at the file's band: the axis lies
        /// between the two where its sides differ.
        SnapSide,
        /// Whether a built spline carrier's end projects to a foot on it, so
        /// that the end is cut at the foot's parameter.
        SplineEnd,
        /// Whether a spline projection's best iterate reads as a foot on the
        /// point at the file's band, so that its parameter is read as the
        /// foot's.
        SplineFoot,
        /// Whether a spline the kernel holds reads as the straight MAP its chord
        /// parameterizes affinely (metres, its Greville hull): Zero reads it.
        StraightMap,
        /// How far an edge's trim runs past the range its promoted carrier
        /// covers (metres along the carrier): Zero is inside.
        TrimCovered,
        /// Whether a printed vertex point lies where the build put its vertex,
        /// read at the file's band.
        VertexBuilt,
        /// Whether an edge's vertex, off both ends of the spline the edge is
        /// stated on, lies on that spline, read at the file's band: Zero cuts
        /// the edge's part of it there.
        VertexOnSpline,
        /// How far an edge's vertex stands off the other place where the edge's
        /// spline passes it: Zero leaves open which pass the edge runs from or
        /// to (`geometry::spline_trim`).
        VertexToOtherPass,
        /// Whether a `VERTEX_LOOP`'s point lies on its face's sphere: the
        /// point's distance from the sphere must read Zero.
        VertexLoopOnSphere,
    }
}

geom_core::decisions! {
    /// **The frames the import mints**: the row each frame's directions
    /// are decided under at the least band, where a placement, a recognized
    /// kind or a snapped surface comes to have a frame.
    pub enum Frame {
        /// The K row a line's frame is built under where its direction triple is
        /// read for unit length within its rounding.
        LineDirectionUnit,
        /// The K row a placement frame's two directions are decided under where
        /// `build_axes` mints it.
        PlacementAxes,
        /// A recognized circle's frame: its plane's normal, a direction already,
        /// and its seam radial's part square to it, each length read at the
        /// least band, as a carrier of revolution's frame is. The certificate,
        /// not this, decides the circle.
        RecognizedCircle,
        /// A promoted plane's frame: its estimated normal and its roll (the
        /// patch's `∂u`), each length read at the least band — the certificate,
        /// not this, decides the plane.
        RecognizedPlane,
        /// A promoted carrier of revolution's frame (a cylinder's, cone's,
        /// sphere's or torus's): its estimated axis, already a direction, and
        /// its seam radial's part square to it, that length read at the least
        /// band, as the plane's frame is. The certificate, not this, decides
        /// the carrier.
        RecognizedRevolution,
        /// A Nurbs-adjacent line rim's `PlacedSegment` frame: the line's
        /// direction and its residual completion, each length read at the least
        /// band.
        RimLine,
        /// A snapped carrier's frame: its new axis, a direction already, and
        /// the seam it keeps squared to it, that length read at the least band.
        Snap,
    }
}

impl core::fmt::Display for Reading {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.key())
    }
}

/// [`file_band`] for a run of ε `run_eps` and `k`.
pub(crate) fn band_at(eps_in: f64, run_eps: f64, k: f64) -> Option<Band> {
    let e = eps_in.max(run_eps);
    Band::new(e, k * e).ok()
}

/// The file's ε_in and the band it is read at. The band is always a
/// band: a file whose ε_in makes none refuses where it is read
/// ([`FileBand::of_import`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct FileBand {
    eps_in: f64,
    /// The run's own ε, which floors the band.
    run_eps: f64,
    band: Band,
}

/// A reading of one distance at the file's band (`[verdicts]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Read {
    /// Within the band's zero: one, as far as the file can say.
    Zero,
    /// Between the band's zero and its escalation, or unreadable: the
    /// file's precision does not decide it.
    InBand,
    /// Past the band: definitely apart.
    Apart,
}

impl FileBand {
    /// [`Self::of_import`] for a declared `eps_in`: a unit test's band
    /// as production reads it.
    ///
    /// # Errors
    ///
    /// [`Self::of_import`]'s.
    #[cfg(test)]
    pub(crate) fn new(eps_in: f64, tol: Tol) -> Result<Self, crate::StepImportError> {
        Self::of_import(eps_in, false, tol)
    }

    /// The band for `eps_in` under the run's `tol` ([`file_band`]), where
    /// `overridden` says whether `eps_in` is the caller's override or
    /// the file's declaration, as a refusal names it.
    ///
    /// # Errors
    ///
    /// [`crate::StepImportError::UnbandedUncertainty`] where `eps_in`
    /// makes no band (`K·ε_in` past the format).
    pub(crate) fn of_import(
        eps_in: f64,
        overridden: bool,
        tol: Tol,
    ) -> Result<Self, crate::StepImportError> {
        Self::built(eps_in, overridden, tol.eps(), file_band(eps_in, tol))
    }

    /// [`Self::new`] for a run of ε `run_eps` and `k`: a unit test's
    /// band as production reads it, at a run it names.
    ///
    /// # Errors
    ///
    /// [`Self::new`]'s.
    #[cfg(test)]
    pub(crate) fn with_run(
        eps_in: f64,
        run_eps: f64,
        k: f64,
    ) -> Result<Self, crate::StepImportError> {
        Self::built(eps_in, false, run_eps, band_at(eps_in, run_eps, k))
    }

    /// The file band from its parts, refused where `band` is none.
    fn built(
        eps_in: f64,
        overridden: bool,
        run_eps: f64,
        band: Option<Band>,
    ) -> Result<Self, crate::StepImportError> {
        let band =
            band.ok_or(crate::StepImportError::UnbandedUncertainty { eps_in, overridden })?;
        Ok(Self {
            eps_in,
            run_eps,
            band,
        })
    }

    /// The band `(eps_in, K·eps_in)` at the default K, with no run floor:
    /// a unit test's budget read as the file states it.
    #[cfg(test)]
    #[allow(clippy::expect_used)]
    pub(crate) fn test(eps_in: f64) -> Self {
        Self {
            eps_in,
            run_eps: 0.0,
            band: Band::new(eps_in, geom_core::Tol::witness().k() * eps_in)
                .expect("a test's budget makes a band"),
        }
    }

    /// No budget, read as an exact comparison would: the unit pass's
    /// resolver, which reads enumerations and one uncertainty literal.
    /// It reads no coordinate and resolves no surface, so no radius is
    /// minted on this band ([`Self::radius`]), which would decide one
    /// against no tolerance.
    pub(crate) fn unread() -> Self {
        Self {
            eps_in: 0.0,
            run_eps: 0.0,
            band: Band::least(),
        }
    }

    /// The file's declared coincidence distance, in metres.
    pub(crate) fn eps_in(self) -> f64 {
        self.eps_in
    }

    /// The run's ε, which floors the band.
    pub(crate) fn run_eps(self) -> f64 {
        self.run_eps
    }

    /// **The band what the kernel built is read at**: the run's own. A
    /// built carrier is true to the run's ε however coarse the file, so
    /// a simpler form of it stands in for it only where the two are one
    /// there. (A band read with no run, a unit test's, is as it is.)
    pub(crate) fn of_the_build(self) -> Self {
        let run = band_at(self.run_eps, self.run_eps, self.band.k());
        Self {
            eps_in: self.run_eps,
            run_eps: self.run_eps,
            band: run.unwrap_or(self.band),
        }
    }

    /// Whether healing that moved a surface by at most `by` metres may have
    /// moved it past the run's ε, so that the surface no longer reads at the
    /// run's band as the file's own numbers do.
    pub(crate) fn moves(self, by: f64) -> bool {
        by.is_nan() || by > self.run_eps
    }

    /// The band itself, for a kernel reading that takes one.
    pub(crate) fn band(self) -> Band {
        self.band
    }

    /// **`gap` (metres, a distance) read at the file's band** under the
    /// decision `name`. A gap the band cannot read (a non-finite gap) is
    /// [`Read::InBand`]: nothing is decided from it.
    pub(crate) fn read(self, name: Reading, gap: f64) -> Read {
        Self::read_at(name, gap, self.band)
    }

    /// [`Self::read`] at `band`: the run's own, for a reading that chooses
    /// a form by whether it holds as it will be built.
    pub(crate) fn read_at(name: Reading, gap: f64, band: Band) -> Read {
        match k_stats::decide(name, Margin::of(gap.abs()), band) {
            Ok(sign) if sign.is_zero() => Read::Zero,
            Ok(_) => Read::Apart,
            Err(_) => Read::InBand,
        }
    }

    /// The refusal of `gap` read Zero under `reading`, where the act needs
    /// the two apart.
    pub(crate) fn touching(self, reading: Reading, gap: f64) -> Refusal {
        Refusal::Touching {
            reading,
            gap: gap.abs(),
            k: self.band.k(),
            run_eps: self.run_eps,
        }
    }

    /// The refusal of an edge whose `vertex` stands on two passes of its spline,
    /// `gap` off the second.
    pub(crate) fn two_passes(self, vertex: u64, gap: f64) -> Refusal {
        Refusal::TwoPasses {
            vertex,
            gap: gap.abs(),
            run_eps: self.run_eps,
        }
    }

    /// The refusal of `gap` read in band under `reading`, where the act
    /// needs the two apart: reading them one would refuse too
    /// ([`Self::touching`]), so only the levers that read them apart are
    /// offered.
    pub(crate) fn apart_in_band(self, reading: Reading, gap: f64) -> Refusal {
        Refusal::ApartInBand {
            reading,
            gap: gap.abs(),
            k: self.band.k(),
            run_eps: self.run_eps,
        }
    }

    /// The ambiguity of `gap` read in band under `reading`, a decision
    /// whose two answers are both the file's to mean.
    pub(crate) fn ambiguous(self, reading: Reading, gap: f64) -> Refusal {
        Refusal::Ambiguous {
            reading,
            gap: gap.abs(),
            k: self.band.k(),
            run_eps: self.run_eps,
        }
    }

    /// **A length a construction takes only positive** (a radius, a
    /// semi-axis, or a length the import derives, such as a minted seam
    /// generator's), in metres, read at `id`: minted as a size
    /// ([`geom_core::Size::given`]) and refused as an invalid root where
    /// it is none, and refused as a length the band cannot tell from zero
    /// where it does not read apart.
    ///
    /// # Errors
    ///
    /// [`Refusal::InvalidRoot`] or [`Refusal::LengthUnread`].
    pub(crate) fn positive_length(
        self,
        id: u64,
        what: &'static str,
        length: f64,
    ) -> Result<geom_core::Size<f64>, crate::StepImportError> {
        let size = geom_core::Size::given(length).map_err(|_| {
            self.refused(
                id,
                Refusal::InvalidRoot {
                    what,
                    value: length,
                    unit: "m",
                },
            )
        })?;
        match self.read(Reading::PositiveLength, length) {
            Read::Apart => Ok(size),
            Read::Zero | Read::InBand => Err(self.refused(id, self.length_unread(what, length))),
        }
    }

    /// **A cylinder's or a sphere's radius**, the file's number at `id`
    /// in metres, minted as the witness its surface holds ([`geom::Radius`])
    /// on the file's band: the one decision of its sign, here, where the
    /// imported surface comes to exist. The file's band is the run's
    /// widened to the file's ε_in ([`file_band`]), so the witness holds
    /// for every reading of the surface at either.
    ///
    /// # Errors
    ///
    /// [`Refusal::InvalidRoot`] for a radius that is no positive finite
    /// number, [`Refusal::LengthUnread`] for one the band does not tell
    /// from zero.
    pub(crate) fn radius(
        self,
        id: u64,
        what: &'static str,
        length: f64,
    ) -> Result<geom::Radius<f64>, crate::StepImportError> {
        let invalid = Refusal::InvalidRoot {
            what,
            value: length,
            unit: "m",
        };
        if !(length.is_finite() && length > 0.0) {
            return Err(self.refused(id, invalid));
        }
        geom::Radius::given(length, self.band).map_err(|not| {
            self.refused(
                id,
                match not {
                    geom::NotARadius::NotPositive(_) => self.length_unread(what, length),
                    geom::NotARadius::Unbounded(_) => invalid,
                },
            )
        })
    }

    /// **The cylinder a conic sweeps**, stated by the file at `id`: minted
    /// by the kernel's door for a cylinder over a conic on the file's band.
    ///
    /// **A circle, written as one or as an ellipse whose semi-axes the file
    /// states equal**, sweeps a wall that is circular or elliptic as that
    /// door reads it ([`geom::Surface::swept_from_conic`]): square to its
    /// plane it is a circular cylinder, and leaned by so little that the
    /// circle still rises by at most half of ε along it, one that the wall
    /// leaves by the square of that rise over four radii.
    ///
    /// **Any other ellipse's is elliptic**, however nearly round
    /// ([`geom::Surface::elliptic_from_conic`]). A circular stand-in may
    /// leave it by up to a quarter of ε, and the edges of the faces on it
    /// are not read here, so nothing shows that the stand-in holds them.
    ///
    /// The file may draw the conic anywhere along the wall, so the point that
    /// its axis is held at is brought into the session box, as a stated
    /// cylinder's is ([`geom_core::stored_point`]).
    ///
    /// # Errors
    ///
    /// [`Refusal::LengthUnread`] where the vector runs in the conic's
    /// plane, as far as the band tells: the swept strip has no width there.
    pub(crate) fn swept_wall(
        self,
        id: u64,
        conic: &dyn geom::Conic<f64>,
        along: geom_core::UnitVec3<f64>,
    ) -> Result<geom::Surface<f64>, crate::StepImportError> {
        const WHAT: &str = "the narrow half-width of an extruded conic's wall, which must be \
                            positive: the extrusion runs along the conic's own plane";
        let (a, b) = conic.semi_axes();
        // The file's own two numbers, compared as it states them.
        let door = if a == b {
            geom::Surface::swept_from_conic
        } else {
            geom::Surface::elliptic_from_conic
        };
        let swept = door(conic, along, geom_core::SizeRole::Computed, self.band);
        let mut wall = swept.map_err(|_| {
            let lean = conic.axis().dot(along.get()).abs();
            self.refused(id, self.length_unread(WHAT, a.min(b) * lean))
        })?;
        if let geom::Surface::Cylinder { frame, .. }
        | geom::Surface::EllipticCylinder { frame, .. } = &mut wall
        {
            *frame = frame.with_origin(geom_core::stored_point::of_line(
                frame.origin(),
                frame.axis(),
            ));
        }
        Ok(wall)
    }

    /// **A torus's radii**, the file's numbers at `id` in metres, minted as the
    /// ring its surface holds ([`geom::RingTorus`]) on the file's band:
    /// the one decision of the tube's sign and of the ring half `R − r`,
    /// here, where the imported torus comes to exist, as [`Self::radius`]
    /// mints a cylinder's.
    ///
    /// # Errors
    ///
    /// [`Refusal::InvalidRoot`] for a radius, or a ring half, that is no
    /// positive finite number (`what` naming which: `[major, minor,
    /// ring]`), [`Refusal::LengthUnread`] for a tube or a ring half the
    /// band does not tell from zero.
    pub(crate) fn ring(
        self,
        id: u64,
        what: [&'static str; 3],
        (major, minor): (f64, f64),
    ) -> Result<geom::RingTorus<f64>, crate::StepImportError> {
        let [major_what, minor_what, ring_what] = what;
        let invalid = |what, value| {
            self.refused(
                id,
                Refusal::InvalidRoot {
                    what,
                    value,
                    unit: "m",
                },
            )
        };
        for (what, value) in [
            (major_what, major),
            (minor_what, minor),
            (ring_what, major - minor),
        ] {
            if !(value.is_finite() && value > 0.0) {
                return Err(invalid(what, value));
            }
        }
        geom::RingTorus::given(major, minor, self.band).map_err(|not| match not {
            geom::NotARingTorus::NotARing(geom::NotARing::Tube { .. }) => {
                self.refused(id, self.length_unread(minor_what, minor))
            }
            geom::NotARingTorus::NotARing(geom::NotARing::Ring { .. }) => {
                self.refused(id, self.length_unread(ring_what, major - minor))
            }
            geom::NotARingTorus::Unbounded(_) => invalid(major_what, major),
        })
    }

    /// **A ring the import derived** (a recognized torus candidate's),
    /// minted on the file's band as a stated one is ([`Self::ring`]), so
    /// no torus leaves the import with a ring the file's band does not
    /// read.
    ///
    /// # Errors
    ///
    /// The mint's refusal, which the deriver types as its own.
    pub(crate) fn derived_ring(
        self,
        major: f64,
        minor: f64,
    ) -> Result<geom::RingTorus<f64>, geom::NotARingTorus> {
        geom::RingTorus::new(major, minor, self.band)
    }

    /// **A radius the import derived** (a recognized candidate's, a
    /// snapped cylinder's), minted on the file's band as a stated one is
    /// ([`Self::radius`]), so no surface leaves the import with a radius
    /// the file's band does not read positive.
    ///
    /// # Errors
    ///
    /// The mint's refusal, which the deriver types as its own.
    pub(crate) fn derived_radius(self, radius: f64) -> Result<geom::Radius<f64>, geom::NotARadius> {
        geom::Radius::new(radius, self.band)
    }

    /// The refusal of a positive `length` the band does not tell from
    /// zero.
    pub(crate) fn length_unread(self, what: &'static str, length: f64) -> Refusal {
        Refusal::LengthUnread {
            what,
            length,
            k: self.band.k(),
            run_eps: self.run_eps,
        }
    }

    /// `gap` read under `name` at `id`, refused as the import's typed
    /// interpretation refusal unless it reads Zero ([`Self::agree`]).
    pub(crate) fn agree_at(
        self,
        id: u64,
        name: Reading,
        gap: f64,
    ) -> Result<(), crate::StepImportError> {
        self.agree(name, gap)
            .map_err(|refusal| self.refused(id, refusal))
    }

    /// `refusal` at the file entity `id`, as the import door's error.
    pub(crate) fn refused(self, id: u64, refusal: Refusal) -> crate::StepImportError {
        crate::StepImportError::Interpretation {
            id,
            refusal,
            file: geom_core::FileCoincidence::new(self.eps_in),
        }
    }

    /// The refusal of a set no record of which holds every face
    /// ([`Refusal::Unheld`]).
    pub(crate) fn unheld(self, reading: Reading, gap: f64, step: f64) -> Refusal {
        Refusal::Unheld {
            reading,
            gap,
            step,
            k: self.band.k(),
            run_eps: self.run_eps,
        }
    }

    /// `gap` read under `name`, refused unless it reads Zero: a decision
    /// whose one passing arm is "the file's statements agree within its
    /// band", so its refused arms are misses, past the band
    /// ([`Refusal::EvidenceMiss`]) or in it ([`Refusal::MissInBand`]),
    /// and none offers a finer ε_in.
    pub(crate) fn agree(self, name: Reading, gap: f64) -> Result<(), Refusal> {
        self.agree_within(name, gap, || AgreesAt::TheMiss)
    }

    /// [`Self::agree`] of a gap proved to be `gap` at least, which reads as
    /// one as `agrees_at` says, asked only of a miss.
    pub(crate) fn agree_within(
        self,
        name: Reading,
        gap: f64,
        agrees_at: impl FnOnce() -> AgreesAt,
    ) -> Result<(), Refusal> {
        let (reading, miss) = (name, gap.abs());
        match self.read(name, gap) {
            Read::Zero => Ok(()),
            Read::InBand => Err(Refusal::MissInBand {
                reading,
                miss,
                agrees_at: agrees_at(),
            }),
            Read::Apart => Err(Refusal::EvidenceMiss {
                reading,
                miss,
                agrees_at: agrees_at(),
            }),
        }
    }
}

/// **Which lever decides**: moving `value` (ε_in, or the run's ε) below
/// `below` reads a distance of `below · K` apart from zero exactly where
/// `value` is not already below it. The one spelling of the rule: every
/// ending that names a finer ε_in or tolerance asks it here.
pub(crate) fn lever_decides(value: f64, below: f64) -> bool {
    value >= below
}

/// What reads a distance `below` apart from zero: every one of ε_in and
/// the run's ε that is not already below it, moved below it
/// ([`lever_decides`]).
fn finer(below: f64, eps_in: f64, run_eps: f64) -> String {
    use geom_core::Readable;
    let mut levers = Vec::new();
    if lever_decides(eps_in, below) {
        levers.push(format!(
            "import with ε_in below {} m (re-export with a smaller declared uncertainty, or pass \
             the override)",
            Readable(below)
        ));
    }
    if lever_decides(run_eps, below) {
        levers.push(format!("tighten the tolerance below {} m", Readable(below)));
    }
    levers.join(" and ")
}

/// The distance (metres, a magnitude) and the band's K of an escalation
/// whose margin is a finite point value: what an in-band ambiguity quotes.
pub(crate) fn in_band_gap(cause: &geom_core::Indeterminate) -> Option<(f64, f64)> {
    let gap = cause.margin.diagnostic_f64_for_error_text().value()?;
    if !gap.is_finite() {
        return None;
    }
    Some((gap.abs(), cause.band.k()))
}

/// The ending of an in-band ambiguity of `gap` at a band of `k`
/// ([`Refusal::Ambiguous`]), with the decision's own `lever`.
pub(crate) fn ambiguous_ending(
    lever: &str,
    (gap, k): (f64, f64),
    run_eps: f64,
    eps_in: f64,
) -> String {
    use geom_core::Readable;
    format!(
        "Recourse: {lever}, or, if this distance is intended, {}, or, if it is not, import with \
         ε_in ≥ {} m",
        finer(gap / k, eps_in, run_eps),
        Readable(gap)
    )
}

/// **What is known of the ε_in that reads a miss as one.** It is said of
/// the misses found and of nothing else: a file that is read at it may still
/// refuse, at an edge no reading came to or on another question.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AgreesAt {
    /// The miss itself, which is computed.
    TheMiss,
    /// The miss is what is proved of the distance, so an ε_in at it need not
    /// read the two as one: `eps_in` does.
    Found {
        /// Past a certified bound of every miss found of a printed curve
        /// from its edge's description, over the edges of the file, in
        /// metres.
        eps_in: f64,
        /// What this refusal stands before, where another edge of the file
        /// refused too.
        rest: Rest,
    },
    /// The miss is what is proved of the distance, and no ε_in is offered:
    /// the escalation of a band that reads the two as one would reach the
    /// edge's own length, so it is no want of exactness.
    AsLongAsTheEdge,
    /// The miss is what is proved of the distance, and no ε_in is offered:
    /// none is known, or the built edge runs out behind the printed one,
    /// which is its shape.
    NotOffered,
    /// The miss is what is proved of the distance, and no ε_in is offered:
    /// the printed curve leaves the edge that its two vertices bound, past one
    /// of them or the other way round a loop.
    LeavesItsEnds,
}

/// **What a miss with an ε_in is told in place of**, the edges read after it
/// ([`AgreesAt::Found`]): the later of these where there are several.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rest {
    /// No other refusal, of the edges read.
    Nothing,
    /// A refusal on something else than such a miss.
    Refusal,
    /// Another such miss, for which no ε_in is offered.
    Miss,
}

/// **An interpretation refusal** (D7): the file's evidence read at its
/// band says no description, or more than one. Each names the reading,
/// the distance in metres, and (with the file's ε_in the error carries)
/// the recourse in the terms that decide it.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// **An evidence miss**: two of the file's statements that must agree
    /// for its reading to hold disagree past its band. Either the file is
    /// damaged, or it is less exact than it declares; importing with an
    /// ε_in at least the miss reads them as one.
    EvidenceMiss {
        /// The reading (its decision).
        reading: Reading,
        /// The miss, in metres: where it is enclosed and not computed, what
        /// is proved of it.
        miss: f64,
        /// The ε_in at which it reads as one, where one is known.
        agrees_at: AgreesAt,
    },
    /// **A miss in band**: two of the file's statements that must agree
    /// for its reading to hold lie in the band the file is read at, so
    /// whether they agree is undecided. Only agreement passes, so the one
    /// lever is an ε_in at least the miss.
    MissInBand {
        /// The reading (its decision).
        reading: Reading,
        /// The miss, in metres: where it is enclosed and not computed, what
        /// is proved of it.
        miss: f64,
        /// The ε_in at which it reads as one, where one is known.
        agrees_at: AgreesAt,
    },
    /// **An in-band ambiguity**: the distance lies in the band the file
    /// is read at, `(e, K·e)` for `e` the larger of ε_in and the run's ε,
    /// where it is undecided whether the two are one. An ε_in at or above
    /// `gap` reads them one; reading them apart takes a band whose zero
    /// is below `gap / K`, so both ε_in and the run's ε below it.
    Ambiguous {
        /// The reading (its decision).
        reading: Reading,
        /// The distance, in metres.
        gap: f64,
        /// The band's K.
        k: f64,
        /// The run's ε (metres), which floors the band.
        run_eps: f64,
    },
    /// **A section undecided**: a length of an edge's two surfaces (how far
    /// they stand from touching, or a place their section is cut) lies in
    /// the band the file is read at, where how they meet is not decided. It
    /// is no gap between two statements of the file, so no ε_in at least it
    /// makes them one, and it may be a length of the band's own, so none
    /// just below it is known to decide it either. A band small beside the
    /// edge does, so a smaller one is offered, and no value for it.
    SectionInBand {
        /// The reading (its decision).
        reading: Reading,
        /// The length, in metres.
        length: f64,
        /// The run's ε (metres), which floors the band.
        run_eps: f64,
    },
    /// **An invalid root**: a value no kernel construction takes,
    /// whatever ε_in is (a radius that is not positive).
    InvalidRoot {
        /// What the value is, and what a construction needs.
        what: &'static str,
        /// The value as read, in `unit`: the file's number in the kernel's
        /// unit, or a length the import derived from the file's.
        value: f64,
        /// The value's unit, as the refusal prints it (`m`, `rad`).
        unit: &'static str,
    },
    /// **A cone's semi-angle no surface holds**, whatever ε_in is: the
    /// file's number in radians (its plane-angle unit applied), read by
    /// [`geom::ConeSlope::from_half_angle`], whose refusal tells that value
    /// exactly and says which end of the range it fails, so the range is the
    /// type's and is stated nowhere else.
    HalfAngle {
        /// The door's refusal.
        refusal: geom::HalfAngleRefusal,
    },
    /// **An edge that could run from or to either of two places**: its spline
    /// passes one of its vertices twice at the band the file is read at, and its
    /// faces hold both runs. An ε_in below `gap` takes the second pass off the
    /// vertex, where the run's own tolerance is below it too.
    TwoPasses {
        /// The `VERTEX_POINT`.
        vertex: u64,
        /// How far the vertex stands off the second pass, in metres.
        gap: f64,
        /// The run's ε (metres), which floors the band.
        run_eps: f64,
    },
    /// **Two statements that read as one where the act needs them
    /// apart**: the distance reads Zero at the band the file is read at
    /// (a face's bound touching another). Reading them apart takes a band
    /// whose escalation is below the distance, so both ε_in and the run's
    /// ε below `gap / K`; at a distance of zero, no band does.
    Touching {
        /// The reading (its decision).
        reading: Reading,
        /// The distance, in metres.
        gap: f64,
        /// The band's K.
        k: f64,
        /// The run's ε (metres), which floors the band.
        run_eps: f64,
    },
    /// **A distance in band where the act needs the two apart**: the
    /// distance lies in the band the file is read at, and the act (a
    /// bound's containment of another) passes only where it reads apart;
    /// an ε_in that read it Zero would end at [`Self::Touching`] instead.
    /// Reading it apart takes both ε_in and the run's ε below `gap / K`.
    ApartInBand {
        /// The reading (its decision).
        reading: Reading,
        /// The distance, in metres.
        gap: f64,
        /// The band's K.
        k: f64,
        /// The run's ε (metres), which floors the band.
        run_eps: f64,
    },
    /// **A set of records no one of which holds every face**: each reads
    /// one locus with the next at the band the file is read at, and the
    /// farthest face stands `gap` off the first of them stated, more than
    /// the band's zero, as some face does off every other. An ε_in at or
    /// above `gap` lets the first hold them all; a band that reads `step`
    /// apart, so both ε_in and the run's ε below `step / K`, parts that
    /// face from the first.
    Unheld {
        /// The reading (its decision).
        reading: Reading,
        /// The farthest face's distance from the first record, in metres.
        gap: f64,
        /// The widest step that the chain of records between the two
        /// cannot do without, in metres.
        step: f64,
        /// The band's K.
        k: f64,
        /// The run's ε (metres), which floors the band.
        run_eps: f64,
    },
    /// **A length the band cannot tell from zero**: a positive length a
    /// construction takes only positive (a radius, a semi-axis) that does
    /// not read apart from zero at the band the file is read at. Reading
    /// it as a length takes a band whose escalation is below it, so both
    /// ε_in and the run's ε below `length / K`.
    LengthUnread {
        /// What the length is.
        what: &'static str,
        /// The length, in metres.
        length: f64,
        /// The band's K.
        k: f64,
        /// The run's ε (metres), which floors the band.
        run_eps: f64,
    },
}

/// How a miss is said: a proved one, which reads as one only past it, as
/// what it is at least.
fn at_least(agrees_at: AgreesAt) -> &'static str {
    match agrees_at {
        AgreesAt::TheMiss => "",
        AgreesAt::Found { .. }
        | AgreesAt::AsLongAsTheEdge
        | AgreesAt::NotOffered
        | AgreesAt::LeavesItsEnds => "at least ",
    }
}

impl Refusal {
    /// Whether this is a printed curve's miss of its edge's description.
    pub(crate) fn is_printed_miss(&self) -> bool {
        matches!(
            self,
            Self::EvidenceMiss {
                reading: Reading::EdgeOnDescription,
                ..
            } | Self::MissInBand {
                reading: Reading::EdgeOnDescription,
                ..
            }
        )
    }

    /// The distance of such a miss, and what is said of the ε_in that reads
    /// it as one.
    pub(crate) fn printed_miss(&self) -> Option<(f64, AgreesAt)> {
        match *self {
            Self::EvidenceMiss {
                miss, agrees_at, ..
            }
            | Self::MissInBand {
                miss, agrees_at, ..
            } if self.is_printed_miss() => Some((miss, agrees_at)),
            _ => None,
        }
    }

    /// The ε_in found for a miss, and what it stands before
    /// ([`AgreesAt::Found`]).
    pub(crate) fn found(&mut self) -> Option<(&mut f64, &mut Rest)> {
        match self {
            Self::EvidenceMiss {
                agrees_at: AgreesAt::Found { eps_in, rest },
                ..
            }
            | Self::MissInBand {
                agrees_at: AgreesAt::Found { eps_in, rest },
                ..
            } => Some((eps_in, rest)),
            _ => None,
        }
    }

    /// The refusal of an edge whose section escalated at the file's band
    /// with `cause` under a run of ε `run_eps`, where the margin is a point
    /// value.
    pub(crate) fn section_in_band(cause: &geom_core::Indeterminate, run_eps: f64) -> Option<Self> {
        let (length, _) = in_band_gap(cause)?;
        Some(Self::SectionInBand {
            reading: Reading::EdgeSection,
            length,
            run_eps,
        })
    }

    /// The reading whose distance is no finite number, where it is not:
    /// computed from numbers of the file too large or too degenerate to
    /// measure by. No ε_in or tolerance reads such a distance, so the
    /// refusal quotes none and offers neither.
    fn unmeasured(&self) -> Option<Reading> {
        let (reading, finite) = match *self {
            Self::EvidenceMiss { reading, miss, .. } | Self::MissInBand { reading, miss, .. } => {
                (reading, miss.is_finite())
            }
            Self::Ambiguous { reading, gap, .. }
            | Self::Touching { reading, gap, .. }
            | Self::ApartInBand { reading, gap, .. }
            | Self::SectionInBand {
                reading,
                length: gap,
                ..
            } => (reading, gap.is_finite()),
            Self::TwoPasses { gap, .. } => (Reading::VertexToOtherPass, gap.is_finite()),
            Self::Unheld {
                reading, gap, step, ..
            } => (reading, gap.is_finite() && step.is_finite()),
            // A value the file states or a length minted finite.
            Self::InvalidRoot { .. } | Self::HalfAngle { .. } | Self::LengthUnread { .. } => {
                return None;
            }
        };
        (!finite).then_some(reading)
    }

    /// The refusal's payload: the reading and its distance, against the
    /// file's `eps_in`.
    pub(crate) fn payload(&self, eps_in: f64) -> String {
        use geom_core::Readable;
        if let Some(reading) = self.unmeasured() {
            return format!(
                "a distance its statements are read by ({reading}) is not a finite number: the \
                 numbers it is computed from are too large, or too degenerate, to measure"
            );
        }
        match *self {
            Self::EvidenceMiss {
                reading,
                miss,
                agrees_at,
            } => format!(
                "the file's statements miss each other by {}{} m ({reading}), past the band it is \
                 read at (its declared coincidence distance ε_in = {} m)",
                at_least(agrees_at),
                Readable(miss),
                Readable(eps_in)
            ),
            Self::MissInBand {
                reading,
                miss,
                agrees_at,
            } => format!(
                "the file's statements miss each other by {}{} m ({reading}), in the band it is \
                 read at (its declared coincidence distance ε_in = {} m), where whether they \
                 agree is undecided",
                at_least(agrees_at),
                Readable(miss),
                Readable(eps_in)
            ),
            Self::Ambiguous {
                reading,
                gap,
                run_eps,
                ..
            } => format!(
                "the distance {} m ({reading}) lies in the band the file is read at (from the \
                 larger of its declared ε_in = {} m and this run's tolerance {} m), where it is \
                 undecided whether the two are one",
                Readable(gap),
                Readable(eps_in),
                Readable(run_eps)
            ),
            Self::SectionInBand {
                reading,
                length,
                run_eps,
            } => format!(
                "the length {} m ({reading}) lies in the band the file is read at (from the \
                 larger of its declared ε_in = {} m and this run's tolerance {} m), where how \
                 the edge's two surfaces meet is undecided",
                Readable(length),
                Readable(eps_in),
                Readable(run_eps)
            ),
            Self::Touching {
                reading,
                gap,
                run_eps,
                ..
            } => format!(
                "the distance {} m ({reading}) reads as none at the band the file is read at (from \
                 the larger of its declared ε_in = {} m and this run's tolerance {} m), where the \
                 two must stand apart",
                Readable(gap),
                Readable(eps_in),
                Readable(run_eps)
            ),
            Self::ApartInBand {
                reading,
                gap,
                run_eps,
                ..
            } => format!(
                "the distance {} m ({reading}) lies in the band the file is read at (from the \
                 larger of its declared ε_in = {} m and this run's tolerance {} m), where the \
                 two must stand apart and do not read so",
                Readable(gap),
                Readable(eps_in),
                Readable(run_eps)
            ),
            Self::Unheld {
                reading,
                gap,
                run_eps,
                ..
            } => format!(
                "a set of surface records reads each as one with the next at the band the file is \
                 read at (from the larger of its declared ε_in = {} m and this run's tolerance \
                 {} m), and no record of it holds every face: a face on this one stands {} m \
                 ({reading}) off the first stated",
                Readable(eps_in),
                Readable(run_eps),
                Readable(gap)
            ),
            Self::InvalidRoot { what, value, unit } => format!(
                "{what}: it reads {value} {unit}, which no kernel construction takes at any ε_in"
            ),
            Self::TwoPasses {
                vertex,
                gap,
                run_eps,
            } => format!(
                "its curve passes its vertex #{vertex} twice, the second time {} m off it \
                 ({}), which reads as none at the band the file is read at (from the larger of \
                 its declared ε_in = {} m and this run's tolerance {} m), and its faces hold the \
                 curve either way, so nothing in the file says which stretch the edge is",
                Readable(gap),
                Reading::VertexToOtherPass,
                Readable(eps_in),
                Readable(run_eps)
            ),
            Self::HalfAngle { ref refusal } => format!(
                "a cone whose {refusal}, as read in radians, which no kernel construction takes \
                 at any ε_in"
            ),
            Self::LengthUnread {
                what,
                length,
                run_eps,
                ..
            } => format!(
                "{what}: it reads {} m, which the band it is read at (from the larger of \
                 its declared ε_in = {} m and this run's tolerance {} m) does not tell from zero",
                Readable(length),
                Readable(eps_in),
                Readable(run_eps)
            ),
        }
    }

    /// The refusal's one ending at the import door: its recourse, in the
    /// terms that decide it.
    pub(crate) fn ending(&self, eps_in: f64) -> String {
        self.ending_with("re-export the file", eps_in)
    }

    /// [`Self::ending`] with the decision's own `lever` (the move that
    /// makes the reading true) in place of re-exporting the file. A set no
    /// record holds ([`Self::Unheld`]) names neither: the file may state
    /// its surfaces exactly, and stating it again changes nothing.
    pub(crate) fn ending_with(&self, lever: &str, eps_in: f64) -> String {
        use geom_core::Readable;
        if self.unmeasured().is_some() {
            return format!("Recourse: {lever} from a valid model");
        }
        match *self {
            Self::EvidenceMiss {
                miss, agrees_at, ..
            }
            | Self::MissInBand {
                miss, agrees_at, ..
            } => {
                let wider = |eps_in: f64| {
                    format!(
                        "Recourse: {lever}, or, if the file is less exact than it declares, \
                         import with ε_in ≥ {} m",
                        Readable(eps_in)
                    )
                };
                match agrees_at {
                    AgreesAt::TheMiss => wider(miss),
                    AgreesAt::Found { eps_in, rest } => {
                        let rest = match rest {
                            Rest::Nothing => {
                                "which reads every such miss found as one (the file may still \
                                 refuse on something else)"
                            }
                            Rest::Refusal => {
                                "which reads every such miss found as one (another edge of the \
                                 file refuses on something else)"
                            }
                            Rest::Miss => {
                                "which does not read the whole file: another edge misses, and no \
                                 ε_in is offered for it"
                            }
                        };
                        format!("{}, {rest}", wider(eps_in))
                    }
                    AgreesAt::AsLongAsTheEdge => format!(
                        "Recourse: {lever}; no ε_in is offered, since the band of one that read \
                         the miss as one would reach the edge's own length"
                    ),
                    AgreesAt::NotOffered => format!("Recourse: {lever}"),
                    AgreesAt::LeavesItsEnds => format!(
                        "The printed curve runs past one of the edge's two vertices, or the other \
                         way round between them. Recourse: {lever} with a curve that stays between \
                         them"
                    ),
                }
            }
            Self::Ambiguous {
                gap, k, run_eps, ..
            } => ambiguous_ending(lever, (gap, k), run_eps, eps_in),
            Self::Touching {
                gap, k, run_eps, ..
            } => {
                if gap > 0.0 {
                    format!(
                        "Recourse: {lever}, or, if this distance is intended, {}",
                        finer(gap / k, eps_in, run_eps)
                    )
                } else {
                    format!("Recourse: {lever}, moving the two apart")
                }
            }
            Self::ApartInBand {
                gap, k, run_eps, ..
            } => format!(
                "Recourse: {lever}, or, if this distance is intended, {}",
                finer(gap / k, eps_in, run_eps)
            ),
            Self::LengthUnread {
                length, k, run_eps, ..
            } => format!(
                "Recourse: {lever}, or, if this length is intended, {}",
                finer(length / k, eps_in, run_eps)
            ),
            Self::Unheld {
                gap,
                step,
                k,
                run_eps,
                ..
            } => format!(
                "Recourse: to keep the records apart, {}, or, to make them one, import with \
                 ε_in ≥ {} m",
                finer(step / k, eps_in, run_eps),
                Readable(gap)
            ),
            Self::SectionInBand { run_eps, .. } => {
                let levers = match () {
                    () if eps_in > run_eps => "import with a much smaller ε_in",
                    () if eps_in < run_eps => "import at a much smaller tolerance",
                    () => "import with a much smaller ε_in and tolerance",
                };
                format!("Recourse: {levers}, so that the band is small beside the edge")
            }
            // No band parts a curve from itself where it crosses itself, so the
            // lever is the curve, and a band only where the run's own allows it.
            Self::TwoPasses { gap, run_eps, .. } => {
                let cut = "Recourse: state the edge on a curve cut to the edge's own stretch";
                if gap > run_eps {
                    format!(
                        "{cut}, or, if the file is exact enough, import with ε_in below {} m",
                        Readable(gap)
                    )
                } else {
                    cut.to_owned()
                }
            }
            Self::InvalidRoot { .. } | Self::HalfAngle { .. } => {
                format!("Recourse: {lever} from a valid model")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Refusal;

    /// **Touching bounds end in what parts them**: at a distance of zero
    /// no band reads them apart, so the ending is the lever alone, never a
    /// value of zero; at a positive distance it names the levers that do.
    #[test]
    fn touching_names_what_parts_them_and_no_lever_at_zero() {
        let touching = |gap: f64| Refusal::Touching {
            reading: super::Reading::OneRecord,
            gap,
            k: 10.0,
            run_eps: 1e-9,
        };
        let at_zero = touching(0.0).ending(1e-6);
        assert!(
            !at_zero.contains("below") && !at_zero.contains("≥") && !at_zero.contains(" 0 m"),
            "{at_zero}"
        );
        let apart = touching(5e-7).ending(1e-6);
        assert!(apart.contains("import with ε_in below 5e-8 m"), "{apart}");
        assert!(
            !apart.contains("tighten"),
            "the run's ε is already below: {apart}"
        );
        assert!(
            !apart.contains("≥"),
            "no lever that reads them one: {apart}"
        );
    }

    /// **A distance that is no finite number offers no value of ε_in and
    /// no tolerance**, whichever refusal carries it: none reads it.
    #[test]
    fn an_unmeasured_distance_names_no_epsilon() {
        let reading = super::Reading::OneRecord;
        let (k, run_eps) = (10.0, 1e-9);
        for bad in [f64::NAN, f64::INFINITY] {
            for refusal in [
                Refusal::EvidenceMiss {
                    reading,
                    miss: bad,
                    agrees_at: crate::AgreesAt::TheMiss,
                },
                Refusal::MissInBand {
                    reading,
                    miss: bad,
                    agrees_at: crate::AgreesAt::TheMiss,
                },
                Refusal::Ambiguous {
                    reading,
                    gap: bad,
                    k,
                    run_eps,
                },
                Refusal::Touching {
                    reading,
                    gap: bad,
                    k,
                    run_eps,
                },
                Refusal::ApartInBand {
                    reading,
                    gap: bad,
                    k,
                    run_eps,
                },
                Refusal::Unheld {
                    reading,
                    gap: 1.0,
                    step: bad,
                    k,
                    run_eps,
                },
            ] {
                assert_eq!(
                    refusal.ending(1e-6),
                    "Recourse: re-export the file from a valid model",
                    "{refusal:?}"
                );
                let payload = refusal.payload(1e-6);
                assert!(payload.contains("is not a finite number"), "{payload}");
                assert!(
                    !payload.contains("NaN") && !payload.contains(" inf"),
                    "{payload}"
                );
            }
        }
    }

    /// **An ambiguity's ending names exactly the levers that decide it.**
    /// Apart takes a band whose zero is below `gap / K`, and the band's
    /// zero is the larger of ε_in and the run's ε, so each of the two
    /// that is not already below it is named, and neither that is.
    #[test]
    fn an_ambiguity_names_each_lever_not_already_below_the_distance_over_k() {
        let ending = |eps_in: f64, run_eps: f64| {
            Refusal::Ambiguous {
                reading: super::Reading::OneRecord,
                gap: 3e-6,
                k: 10.0,
                run_eps,
            }
            .ending(eps_in)
        };
        for (eps_in, run_eps, file, run) in [
            (1e-6, 1e-9, true, false),
            (5e-7, 1e-6, true, true),
            (1e-7, 1e-6, false, true),
            (3e-7, 3e-7, true, true),
        ] {
            let text = ending(eps_in, run_eps);
            assert_eq!(
                text.contains("import with ε_in below 3e-7 m"),
                file,
                "ε_in {eps_in}, ε {run_eps}: {text}"
            );
            assert_eq!(
                text.contains("tighten the tolerance below 3e-7 m"),
                run,
                "ε_in {eps_in}, ε {run_eps}: {text}"
            );
            assert!(text.contains("with ε_in ≥ 3e-6 m"), "{text}");
        }
    }
}
