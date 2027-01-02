//! **The whole-edge wedge fold**: what an edge's two faces make of the
//! wedge between them along the edge, read at the edge's stations and
//! folded into one verdict ([`edge_wedge_over`]).
//!
//! **The whole edge is read first** ([`WedgeWalk::contact_read`], C7): where
//! its faces part past the band to one side somewhere, and nowhere to the
//! other by more than ε, it is a crease of that side ([`WedgeWalk::crease`]).
//! No station refutes one, for one that reads no corner is a stretch where
//! the faces come close and not a turn; a station that decides a corner of
//! the other sign contradicts it, and is refused.
//!
//! Else the stations are read, the class at each first
//! ([`crate::classify_dihedral`]), unsigned and sense-free, and a corner
//! station then its sign ([`crate::Corner::convexity`]), so every corner is
//! signed where it is read. The signed dihedral is continuous along the edge,
//! so a convex corner beside a concave one brackets a point in the band that
//! no station read, and the edge is [`WedgeVerdict::Mixed`] (D2). A corner
//! beside a tangency is no turn, and is undecided where nothing proved the
//! crease ([`faded`]).
//!
//! An edge tangent at every station descends one order, through the one
//! [`crate::dihedral::second_order_walk`]. Before each station's
//! second-order decision the walk reads its tangency's material pairing
//! ([`crate::Tangency::pairing`]); after a positive one, which end of the
//! wedge the faces make, the jet's κ_rel signed into the plus face's
//! outward frame ([`crate::TangentJet::material_bend`]). The flags those reads
//! leave are folded into the material verdict (D1's tier-3 table): the
//! π seam, the cusp and the slit where the tangency is jet-determinate,
//! the lamina where the opposed faces' jets osculate, and a split where
//! the stations disagree about the pairing or the end.
//!
//! Every escalation along the way stops the fold and is its verdict
//! ([`WedgeVerdict::InBand`]), tagged with the rung that raised it
//! ([`crate::WedgeRung`]); no verdict is read past one.

mod change;

pub use change::{Change, ChangeKind, EachChange, EdgeEnd};

use crate::contact::ContactRead;
use crate::dihedral::WedgeRead;
use crate::dihedral_side::WedgeChartRead;
use core::ops::ControlFlow;

use geom_core::NonzeroSign;
use geom_core::k_stats::{AttemptEnd, Role, recorded_as};
use geom_core::work::{Allowed, Cap, Counted, Counter};
use geom_core::{Band, Decide, Held, Margin, Real};

use crate::contact::fold::{Ends, Folded, folds_open_over};
use crate::contact::{Contact, ContactArms, LazyArm};
use crate::contact_certificate::ContactRead as ContactReading;
use crate::dihedral::{
    Convexity, Dihedral, FaceJet, JetStation, MaterialPairing, MixedStations, SecondOrderWalk,
    SpanCap, Station, StationHook, Tangency, WalkSpan, WedgeEnd, WedgeEscalation, WedgeRung,
    decide_nonzero_reported, interior_stations, read_faces, second_order_walk,
};

/// Whether two faces that meet smoothly along an edge separate at second
/// order along the whole edge: the surfaces determine the locus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bend {
    /// Every station's second-order separation read definitely positive,
    /// and `|κ_rel|` is certified bounded away from zero between them
    /// (`second_order_walk`'s span).
    Determinate,
    /// A station's read definitely zero or negative (a G2 join, a
    /// same-surface split, coplanar planes), or every station's read
    /// positive and the span not certified (a bend whose `κ_rel` crosses
    /// zero between stations), or no bound on the bend of a touch that a
    /// blend's band states ([`crate::DescribedContact`]). So it says that no
    /// separation is known, and not that the faces agree to a higher order.
    UnderDetermined,
}

/// [`edge_wedge_over`]'s verdict: **D1's tier-3 table, in one enum.**
///
/// The first-order class compares tangent planes and is unsigned: wedge
/// 0, π and 2π all read tangent. The verdict signs it by the two faces'
/// outward normals (each face's chart normal selected by its
/// `Face::sense` bit):
///
/// | verdict | wedge | legality |
/// |---|---|---|
/// | [`Crease`](Self::Crease) | ∈ (0, 2π) at the θ = ε/r margin | legal |
/// | [`Seam`](Self::Seam) | π | legal |
/// | [`End`](Self::End) (`Cusp`) | 0 | legal iff jet-determinate |
/// | [`End`](Self::End) (`Slit`) | 2π | legal iff jet-determinate |
/// | [`Lamina`](Self::Lamina) | 0 or 2π, osculating | refused |
///
/// The fold hands out an end only over a tangency whose jets separate at
/// every station, and "jet-determinate" here is read at the stations: an
/// end it returns is legal. Whether that separation is certified along
/// the whole edge is the end's and the seam's [`Bend`], which decides the
/// description they store and not their legality
/// (`work/select/a-wedge-end-is-legal-by-its-stations-not-certified-along-the-edge.md`). In-band readings escalate
/// ([`InBand`](Self::InBand)); stations that disagree are
/// [`Mixed`](Self::Mixed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WedgeVerdict {
    /// A crease of one sign along the whole edge: its faces part past the
    /// band to that side, and nowhere to the other by more than ε (C7).
    Crease {
        /// Its sign.
        convexity: Convexity,
        /// The margin its sign was decided on (`WedgeRead::Sign`): a bound
        /// from below of the most its faces part over the edge, or, where the
        /// turn bound carries it between its stations, what they part at the
        /// first. **It says that they part past the band, and not how far**:
        /// it is read off the coarsest cut of the edge and of the faces'
        /// arms that decides, so it can be a hundredth of the most.
        margin: geom_core::MarginDiag,
        /// Whether its faces come short of the band along some of it: then
        /// the crease does not say that they part there, and a reader that
        /// needs it asks ([`WedgeWalk::opens_where_folded`]). A fact of how
        /// closely the edge was read, which a box and its member may differ
        /// in.
        short: bool,
    },
    /// Tangent at every station with the outward normals aligned: the
    /// wedge is π, the legal seam, whatever the bend.
    ///
    /// **Not `topo::ContactMark::Seam`**, which is a statement about an
    /// edge's DESCRIPTION (a chart seam, exempt by kind) rather than a
    /// material verdict; each name is load-bearing in its own vocabulary.
    Seam {
        /// Whether the surfaces determine the locus along the edge.
        bend: Bend,
        /// The margin the first station's class was decided smooth on;
        /// `None` where the seam is read by the faces' identity, with no
        /// margin read (`topo`'s one-surface seam).
        margin: Option<geom_core::MarginDiag>,
    },
    /// Tangent at every station with the outward normals opposed and the
    /// jets separating at every station: one end of the wedge range,
    /// jet-determinate.
    End {
        /// Which end every station decided.
        end: WedgeEnd,
        /// Whether the separation is certified along the whole edge, as
        /// [`Seam`](Self::Seam)'s.
        bend: Bend,
        /// The margin the first station's end was decided on
        /// (`WedgeRead::CuspSide`).
        margin: geom_core::MarginDiag,
    },
    /// Tangent with the outward normals opposed and the jets osculating
    /// at a station: conformal contact along the locus.
    Lamina,
    /// Readings of the edge disagree: neighbouring stations about the
    /// sign, the pairing or the end, or the stations and the
    /// contact reader about the class.
    Mixed(MixedStations),
    /// A decision at a station escalated.
    InBand(WedgeEscalation),
}

impl WedgeVerdict {
    /// **Whether how the faces meet is undecided along the whole edge**: a
    /// reading of the class lands in the band, or two readings of the whole
    /// edge disagree ([`MixedStations::is_undecided`]). The one spelling of
    /// it, for tier 3's check of an edge at rest and for whoever tells of
    /// such an edge.
    ///
    /// Not an edge whose sign is decided and changes along it, nor
    /// one whose stations are read and not carried over the spans between
    /// them ([`WedgeRung::Span`]): there the stations do say how the faces
    /// meet.
    #[must_use]
    pub fn is_undecided(&self) -> bool {
        match self {
            Self::InBand(escalation) => escalation.rung() != WedgeRung::Span,
            Self::Mixed(stations) => stations.is_undecided(),
            Self::Crease { .. } | Self::Seam { .. } | Self::End { .. } | Self::Lamina => false,
        }
    }
}

/// **A [`WedgeVerdict`] with its side erased**: the class a reader that
/// reads the class alone routes on (a constructor storing what the wedge
/// demands, the split finish's join), which records the sign and end as
/// checks ([`edge_wedge_over_as`] at [`Role::Check`]). Neither a crease's
/// turn nor an end's side is in it, so such a reader cannot build from
/// what it recorded as a check.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WedgeClass {
    /// [`WedgeVerdict::Crease`], of either turn.
    Crease,
    /// [`WedgeVerdict::Seam`], whole: a seam has no side.
    Seam {
        /// Whether the surfaces determine the locus along the edge.
        bend: Bend,
        /// As [`WedgeVerdict::Seam`]'s.
        margin: Option<geom_core::MarginDiag>,
    },
    /// [`WedgeVerdict::End`], of either side.
    End {
        /// As [`WedgeVerdict::End`]'s.
        bend: Bend,
    },
    /// [`WedgeVerdict::Lamina`].
    Lamina,
    /// [`WedgeVerdict::Mixed`].
    Mixed(MixedStations),
    /// [`WedgeVerdict::InBand`].
    InBand(WedgeEscalation),
}

impl From<WedgeVerdict> for WedgeClass {
    fn from(verdict: WedgeVerdict) -> Self {
        match verdict {
            WedgeVerdict::Crease { .. } => Self::Crease,
            WedgeVerdict::Seam { bend, margin } => Self::Seam { bend, margin },
            WedgeVerdict::End { bend, .. } => Self::End { bend },
            WedgeVerdict::Lamina => Self::Lamina,
            WedgeVerdict::Mixed(stations) => Self::Mixed(stations),
            WedgeVerdict::InBand(escalation) => Self::InBand(escalation),
        }
    }
}

impl From<WedgeRefusal> for WedgeVerdict {
    fn from(refusal: WedgeRefusal) -> Self {
        match refusal {
            WedgeRefusal::InBand(escalation) => Self::InBand(escalation),
            WedgeRefusal::Mixed(stations) => Self::Mixed(stations),
        }
    }
}

/// Why an edge's wedge read whole demands no description
/// ([`WedgeWalk::description`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WedgeRefusal {
    /// A decision at a station escalated.
    InBand(WedgeEscalation),
    /// Neighbouring stations disagree ([`MixedStations`]).
    Mixed(MixedStations),
}

/// **Why the contact reader refused the stations' class**
/// ([`WedgeWalk::contact_class`]): a refusal of the wedge's own, or the
/// other class decided over the whole walk, a definite finding rather
/// than an escalation.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ContactRefusal {
    /// The wedge's own refusal: a turn inside the walk, or a reading that
    /// decides nothing.
    Wedge(WedgeRefusal),
    /// The reader decided the class the stations did not: a crossing of
    /// either sign where they read a tangency (`crossing`), a touch where
    /// they read a crease.
    Contrary {
        /// The reader decided a crossing.
        crossing: bool,
    },
}

impl ContactRefusal {
    /// The refusal as the wedge reads it. A contrary class is a decided
    /// disagreement, the reader's class against the stations', so it is
    /// [`MixedStations::Contrary`], not an edge nothing reads.
    pub(crate) fn wedge(self) -> WedgeRefusal {
        match self {
            Self::Wedge(refusal) => refusal,
            Self::Contrary { crossing } => {
                WedgeRefusal::Mixed(MixedStations::Contrary { crossing })
            }
        }
    }
}

/// **The faces and stations of one wedge read, built together**, so the
/// face order and the walk cannot be paired by hand ([`Convexity`]'s
/// convention). Non-empty by construction: each door yields at least one
/// station.
#[derive(Clone, Debug)]
pub struct WedgeWalk<'a, T: Real> {
    plus: crate::SideFace<'a, T>,
    minus: crate::SideFace<'a, T>,
    /// The curve the stations lie on, and the span they are read over.
    carrier: &'a geom::Curve3<T>,
    span: (T, T),
    /// A closed rim's phase step, where the stations go all the way
    /// round, with no end; `None` across an edge's span.
    around: Option<T>,
    /// Each face's image of the carrier on its chart, plus's first, where
    /// the face is a spline face: the chart parameters its jet is read at,
    /// station by station ([`Self::on_charts`]).
    images: [Option<SideImage<T>>; 2],
    /// The reader of a spline face's chart curvature over each span's
    /// image ([`Self::bounded_by`]); `None` where the walk has none.
    reader: Option<crate::WindowReader<T>>,
    /// The reader of a spline face's chart curvature arm at a point
    /// ([`Self::bounded_by`]), which bounds the face's arm over the walk;
    /// `None` where the walk has none.
    arm_reader: Option<crate::ArmReader<T>>,
    /// Whether plus's half-edge walks the carrier's increasing parameter
    /// and minus's the other way, as an edge's walk does; a rim's faces
    /// ride it on their own edges, whose ways the walk does not know.
    walked: bool,
    /// The contact a blend's band states of the edge
    /// ([`Self::described_by`]); `None` on an edge that is read.
    described: Option<crate::DescribedContact<T>>,
    first: (u32, Station<T>),
    rest: Vec<(u32, Station<T>)>,
}

/// **An edge as the way its two faces meet along it is read**: the one
/// home of the contact's reading and its arm, which check 4 asks of a walk
/// at its scalar, and [`WedgeWalk::changes`] on the scalar's value channel
/// before an edge is cut.
#[derive(Clone, Copy)]
struct EdgeContact<'a, T: Real> {
    /// The two faces, each with the image that a certificate holds of the
    /// edge on its chart, plus's first.
    faces: crate::contact::EdgeFaces<'a, T>,
    carrier: &'a geom::Curve3<T>,
    span: (T, T),
    /// The reader of a spline face's curvature arm; `None` where there is
    /// none.
    arm_reader: Option<crate::ArmReader<T>>,
}

impl<T: Decide> EdgeContact<'_, T> {
    /// **What the identity means read of the edge**
    /// ([`crate::contact::contact_held`]), a spline face's arm read off as
    /// few of its cells as decide a crossing: any certified bound of the arm
    /// from below that decides the sine off zero does, so the cheapest cut of
    /// the cells is read first, and the next only where the reading is no
    /// crossing and asked an arm that a finer cut bounds more tightly
    /// ([`crate::ChartArmCells::beside_edge`]).
    ///
    /// **Which cut decided is not on the record.** A longer arm raises how far
    /// the faces are read to part, and the lean against a crease is read at
    /// the reach, which holds no such arm. So a finer cut turns no answer, and
    /// a crossing's record is one decision at every cut. A box and its members
    /// answer alike whichever cuts they stop at. Held by
    /// `a_closing_end_of_a_flat_wall_records_alike_at_a_short_reach`.
    fn read(&self, reach: crate::ReachBounds<'_, T>, band: Band) -> ContactReading<T> {
        self.on_ladder(
            reach,
            |arms| crate::contact::contact_held(self.faces, self.carrier, self.span, arms, band),
            |read| matches!(read, Some(Ok(Contact::Crossing(_)))),
        )
    }

    /// `ask`, at the crossing's arm read off the cheapest cut of the spline
    /// faces' cells, and off the next while it is not `settled` and asked an
    /// arm that a finer cut bounds more tightly.
    fn on_ladder<R>(
        &self,
        reach: crate::ReachBounds<'_, T>,
        ask: impl Fn(ContactArms<'_, T>) -> R,
        settled: impl Fn(&R) -> bool,
    ) -> R {
        // What is read at `cut`, and the cut to read next where it does not
        // stand.
        let read_at = |cut: crate::CellResolution| {
            let (cell, finer) = (core::cell::OnceCell::new(), core::cell::Cell::new(None));
            let held = core::cell::OnceCell::new();
            let cells = || held.get_or_init(|| self.arm_cells(cut));
            let read_arm = || {
                let read = self.crossing_arm(reach, cells(), self.span);
                finer.set(read.finer);
                read.arm
            };
            let over = |stretch| self.crossing_arm(reach, cells(), stretch).arm;
            let read = ask(ContactArms {
                crossing: LazyArm::new(&cell, &read_arm, &over),
                touching: reach,
            });
            let next = finer.get().filter(|_| !settled(&read));
            (read, next)
        };
        let mut cut = crate::CellResolution::Span;
        loop {
            // A step and no attempt of `read_in_turn`, which records one sign
            // under one name: a class has its own decisions for its record.
            let read = geom_core::k_stats::step(
                "the contact is read again, at a longer arm",
                || read_at(cut),
                |(_, next)| next.is_some(),
            );
            match read {
                (_, Some(finer)) => cut = finer,
                (read, None) => return read,
            }
        }
    }

    /// Each spline face's cells at `cut`, to read its arm off over any
    /// stretch of the edge; `None` where they are not read.
    fn arm_cells(&self, cut: crate::CellResolution) -> [Option<crate::ArmCells<T>>; 2] {
        self.faces
            .map(|(surface, _)| self.arm_reader?(surface.spline_chart()?, cut).ok())
    }

    /// **The caller's arm a crossing is decided over**
    /// ([`crate::contact::ContactArms`]): the reach's bound from below,
    /// folded with each spline face's curvature arm off its `cells` bounded
    /// from below over `stretch` of the edge's span through the edge's arm reader
    /// ([`crate::curvature_arm::chart_arm_over`]). An analytic face's arm
    /// the reader folds over each piece of its cover itself. No arm where a
    /// spline face's is not read.
    fn crossing_arm(
        &self,
        reach: crate::ReachBounds<'_, T>,
        cells: &[Option<crate::ArmCells<T>>; 2],
        stretch: (T, T),
    ) -> crate::curvature_arm::EdgeArm<Held<T>> {
        let points = reach.below();
        let mut finer = None;
        let arm = self.faces.iter().zip(cells).try_fold(
            points.held_read(),
            |arm, ((surface, _), cells)| {
                if surface.spline_chart().is_none() {
                    return Some(arm);
                }
                let read = crate::curvature_arm::chart_arm_over(
                    cells.as_ref()?,
                    self.carrier,
                    stretch,
                    points,
                );
                finer = finer.or(read.finer);
                read.arm.map(|below| arm.min(below.held_bound()))
            },
        );
        crate::curvature_arm::EdgeArm { arm, finer }
    }
}

/// **The contact of two analytic faces along an edge**
/// ([`EdgeContact::read`]), read from its support and nothing else.
pub(crate) fn analytic_contact<T: Decide>(
    support: crate::contact_certificate::ContactSupport<'_, '_, T>,
) -> crate::contact_certificate::ContactRead<T> {
    let crate::contact_certificate::ContactSupport {
        faces: [plus, minus],
        carrier,
        span,
        reach,
        band,
    } = support;
    let edge = EdgeContact {
        faces: [(plus, None), (minus, None)],
        carrier,
        span,
        arm_reader: None,
    };
    edge.read(reach, band)
}

impl<'a, T: Decide> WedgeWalk<'a, T> {
    /// **An edge's walk**: `plus` is the face of the edge's `he_plus`,
    /// `minus` the face of its `he_minus`, and the stations are the
    /// certification schedule's interior over `[t0, t1]` on `carrier`,
    /// the edge's own curve, whose increasing parameter is the way
    /// `he_plus` walks the edge. `topo`'s one caller builds it from an
    /// edge key (`topo::validate`'s `edge_wedge_walk`).
    #[must_use]
    pub fn along_edge(
        plus: crate::SideFace<'a, T>,
        minus: crate::SideFace<'a, T>,
        carrier: &'a geom::Curve3<T>,
        t0: T,
        t1: T,
    ) -> Self {
        let mut stations = interior_stations(carrier, t0, t1);
        let Some(first) = stations.next() else {
            unreachable!("the certification schedule has an interior")
        };
        let rest = stations.collect();
        Self {
            plus,
            minus,
            carrier,
            span: (t0, t1),
            around: None,
            images: [None, None],
            reader: None,
            arm_reader: None,
            walked: true,
            described: None,
            first,
            rest,
        }
    }

    /// **The walk with its spline faces' images**: `plus` and `minus`,
    /// each the face's image of the walk's locus on its chart
    /// ([`SideImage`]), so a spline face's jet is read at each station's
    /// chart parameters on the face's own sheet. An analytic face's image
    /// is not read. A spline face given none reads no normal, and the
    /// fold escalates there ([`WedgeRung::Normal`]).
    #[must_use]
    pub fn on_charts(self, plus: Option<SideImage<T>>, minus: Option<SideImage<T>>) -> Self {
        Self {
            images: [plus, minus],
            ..self
        }
    }

    /// [`Self::on_charts`] of each face's pcurve of the walk's edge,
    /// certified on the walk's own faces, carrier and span.
    #[cfg(test)]
    #[allow(clippy::unwrap_used)]
    fn on_rows(self, plus: Option<crate::Pcurve<T>>, minus: Option<crate::Pcurve<T>>) -> Self {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let (t0, t1) = self.span;
        let held = |face: &geom::Surface<T>, image| {
            crate::PcurveCache::certify(image, t0, t1, self.carrier, face, band)
                .map(SideImage::of_edge)
                .unwrap()
        };
        let (p, m) = (self.plus.surface, self.minus.surface);
        let images = (plus.map(|i| held(p, i)), minus.map(|i| held(m, i)));
        self.on_charts(images.0, images.1)
    }

    /// **The walk with its spline faces' normals bounded over every
    /// span**, an edge's from its start through its stations to its end
    /// and a rim's from phase to phase, read through `lane` on each face's
    /// image ([`Self::on_charts`], whose images it reads, so it is called
    /// after them): how far the chart's normal turns over the image's
    /// boxes of the span ([`crate::NurbsLane::window_normal_turn`]).
    /// Without it, or where a span's image has no box or no bound, what
    /// the stations agree on beside a spline face certifies nothing
    /// ([`WedgeRung::Span`]).
    #[must_use]
    pub fn bounded_by(self, lane: Option<impl crate::NurbsLaneOf<T>>) -> Self {
        Self {
            reader: lane.map(crate::NurbsLaneOf::window_reader),
            arm_reader: lane.map(crate::NurbsLaneOf::arm_reader),
            ..self
        }
    }

    /// **The walk of an edge whose contact its band's description states**
    /// ([`crate::DescribedContact`], read of this walk's two faces, plus's
    /// first): what it demands stored is the band's row. A fillet's class
    /// is the description's, over the whole edge, and its stations read
    /// only which way the faces stand. A chamfer's crease is proved over
    /// the edge as any other is, and stations that read a touch refute it.
    #[must_use]
    pub fn described_by(self, described: Option<crate::DescribedContact<T>>) -> Self {
        Self { described, ..self }
    }

    /// The carrier the walk goes along, and the span of it.
    pub(crate) fn course(&self) -> (&'a geom::Curve3<T>, (T, T)) {
        (self.carrier, self.span)
    }

    /// The walk's faces, plus's first.
    pub(crate) fn sides(&self) -> [crate::SideFace<'a, T>; 2] {
        [self.plus, self.minus]
    }

    /// The box of `image` over the whole walk, the chain its spans' boxes
    /// make. `None` where the walk goes all the way round, or the image is
    /// of the face's own closed edge, whose chain need have no ends.
    fn image_box(&self, image: &SideImage<T>) -> Option<crate::ChartWindow<T>> {
        let (t0, t1) = self.span;
        (self.around.is_none())
            .then(|| image.on_carrier())
            .flatten()
            .map(|pcurve| pcurve.chart_box(t0.min(t1), t0.max(t1)))
    }

    /// **How far one face's normal, as the stations read it, turns over
    /// `span`**, in radians, `length` the carrier's length over it: a
    /// spline face's over its image's boxes of the span, its chart cut
    /// into cells at `resolution` ([`crate::CellResolution`],
    /// [`SideImage::windows`]); an analytic face's, read at the carrier's
    /// own points ([`implicit_turn`]). `None` where the face is a spline
    /// face and the walk has no reader, the face no image, or the span's
    /// image no box or no bound, or where an analytic face's kind bounds
    /// no turn. A bound either way: a spline face's is a
    /// reader's `f64`, an analytic face's is formed at `T`.
    fn face_turn(
        &self,
        face: crate::SideFace<'a, T>,
        image: Option<&SideImage<T>>,
        span: &WalkSpanEnds<T>,
        (resolution, length): (crate::CellResolution, T),
        band: Band,
    ) -> Option<Held<T>> {
        let Some(chart) = face.surface.spline_chart() else {
            return implicit_turn(face.surface, span.ends[0].point(), length, band)
                .map(Held::bound_read);
        };
        let (image, reader) = (image?, self.reader?);
        // The image runs in the chart's cover, and the chart's cells are its
        // knot domain's.
        let chain = self.image_box(image);
        let (windows, across) = crate::chart_cover::windows_in_domain(
            chart,
            &image.windows(span)?,
            chain.as_ref(),
            band,
        )?;
        let turn = reader(chart, &windows, resolution)?;
        Some(Held::bound(turn) + Held::read(across))
    }

    /// **The walk's spans**: each pair of neighbouring points of its
    /// schedule, with the stations among them. An edge's run from its
    /// start through its stations to its end, so its first and last span
    /// each have one station; a rim's go from each phase to the next all
    /// the way round, the last back to the first a turn on.
    fn spans(&self) -> Vec<WalkSpanEnds<T>> {
        let stations: Vec<_> = self.stations().collect();
        let between = |a: (Option<u32>, Station<T>), b: (Option<u32>, Station<T>)| WalkSpanEnds {
            ends: [a.1, b.1],
            read: [a.0, b.0],
        };
        let read = |&(i, station): &(u32, Station<T>)| (Some(i), station);
        let mut points: Vec<_> = stations.iter().map(read).collect();
        match self.around {
            None => {
                let (t0, t1) = self.span;
                points.insert(0, (None, Station::on(self.carrier, t0)));
                points.push((None, Station::on(self.carrier, t1)));
            }
            Some(step) => {
                let (first, _) = stations[0];
                let (_, last) = stations[stations.len() - 1];
                points.push((Some(first), Station::on(self.carrier, last.param() + step)));
            }
        }
        points.windows(2).map(|w| between(w[0], w[1])).collect()
    }

    /// **A closed rim's walk**: the circle `circle` at `n` uniform phases
    /// from its `u_ref`, numbered `0..n`, with `plus` read first. A rim
    /// is no loop's walk, so the sign a crease reads here is the
    /// circle's, not either face's; what a rim reads of it is only
    /// whether it holds all the way round, which no reversal of the
    /// circle changes.
    #[must_use]
    pub fn around_circle(
        plus: crate::SideFace<'a, T>,
        minus: crate::SideFace<'a, T>,
        circle: &'a geom::Curve3<T>,
        n: core::num::NonZeroU32,
    ) -> Self {
        let at = |i: u32| {
            // period: angle — an angle by construction at f64, where Period::angle() would read the
            // same τ
            let phase = core::f64::consts::TAU * (f64::from(i) / f64::from(n.get()));
            // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
            //   place: a fixed station of a rim's uniform-phase schedule (WedgeWalk::around_circle)
            T::from_f64(phase)
        };
        let phase = |i: u32| Station::on(circle, at(i));
        Self {
            // period: angle — an angle by construction at f64, where Period::angle() would read the
            // same τ
            plus,
            minus,
            carrier: circle,
            span: (T::from_f64(0.0), T::from_f64(core::f64::consts::TAU)),
            around: Some(at(1)),
            images: [None, None],
            reader: None,
            arm_reader: None,
            walked: false,
            described: None,
            first: (0, phase(0)),
            rest: (1..n.get()).map(|i| (i, phase(i))).collect(),
        }
    }

    /// The stations in schedule order, each with its sample.
    fn stations(&self) -> impl Iterator<Item = (u32, Station<T>)> + '_ {
        core::iter::once(self.first).chain(self.rest.iter().copied())
    }

    /// The span the second-order walk certifies the bend over: an edge's
    /// at the certification schedule, ends included; a rim's at its
    /// phases' own step, all the way round.
    /// A walk with a spline face is outside the certificate's lane, so
    /// no drift bound covers its span.
    fn walk_span(&self) -> WalkSpan<'a, T> {
        let (s1, s2) = (self.plus.surface, self.minus.surface);
        if s1.spline_chart().is_some() || s2.spline_chart().is_some() {
            return WalkSpan::undrifted();
        }
        match self.around {
            None => WalkSpan::along(s1, s2, self.carrier, self.span.0, self.span.1),
            Some(step) => WalkSpan::around(s1, s2, self.carrier, step),
        }
    }

    /// **How far both faces' normals turn over `span`**, together, as the
    /// stations read them ([`Self::face_turn`]), `length` the carrier's
    /// length over it; `None` where a face bounds none there.
    fn span_turn(
        &self,
        span: &WalkSpanEnds<T>,
        read: (crate::CellResolution, T),
        band: Band,
    ) -> Option<Held<T>> {
        let plus = self.face_turn(self.plus, self.images[0].as_ref(), span, read, band)?;
        let minus = self.face_turn(self.minus, self.images[1].as_ref(), span, read, band)?;
        Some(plus + minus)
    }

    /// The two faces at `station`, each read by its kind
    /// ([`FaceJet`]), as the pairs the fold reads there: a spline face at
    /// the station's chart parameters on its image
    /// ([`crate::dihedral_side::chart_station_jets`]), `reach` levering its
    /// gates. One pair, or where a spline face's station lies on a line
    /// its normal may break across, two: each face just before the
    /// station along the walk against the other just before, and just
    /// after against just after.
    fn faces_at(
        &self,
        station: &Station<T>,
        reach: T,
        band: Band,
    ) -> Result<Vec<[FaceJet<'a, T>; 2]>, StationStop> {
        let read = |face: crate::SideFace<'a, T>,
                    image: &Option<SideImage<T>>,
                    runs: crate::dihedral_side::Runs| {
            let Some(chart) = face.surface.spline_chart() else {
                return Ok(([FaceJet::Implicit(face.surface); 2], false));
            };
            let uv = image
                .as_ref()
                .and_then(|image| image.at(station))
                .ok_or(StationStop::Image)?;
            crate::dihedral_side::chart_station_jets(
                chart,
                uv,
                station,
                (face.sense, runs),
                reach,
                band,
            )
            .map(|(jets, split)| {
                let row = image
                    .as_ref()
                    .and_then(|image| image.edge_on_row(self.carrier, station));
                (jets.map(|jet| FaceJet::on_row(jet, row)), split)
            })
            .map_err(StationStop::Normal)
        };
        use crate::dihedral_side::Runs;
        let (plus_runs, minus_runs) = if self.walked {
            (Runs::Along, Runs::Against)
        } else {
            (Runs::Unknown, Runs::Unknown)
        };
        let (plus, split_plus) = read(self.plus, &self.images[0], plus_runs)?;
        let (minus, split_minus) = read(self.minus, &self.images[1], minus_runs)?;
        Ok(if split_plus || split_minus {
            vec![[plus[0], minus[0]], [plus[1], minus[1]]]
        } else {
            vec![[plus[0], minus[0]]]
        })
    }

    /// **What the walked edge stores, by its wedge** (D2's
    /// prefer-intrinsic), `class` being [`edge_wedge_over`]'s verdict over
    /// this walk, its side erased ([`WedgeClass`]): what an edge stores is
    /// the same for a crease of either turn and an end of either side. A
    /// crease is the pair's `Intersection` and a tangency the
    /// must-carry rule's description, intrinsic where the bend is
    /// jet-determinate and the pair inside the certificate's lane over
    /// the walk's carrier, conventional otherwise. `pair` names the
    /// walk's two surfaces; the witness is the carrier's middle over the
    /// walk's span. A settled tangency (the seam, an end, the lamina) is
    /// stored by its bend, and its material verdict is tier 3's to judge;
    /// a tangency the fold could not settle, its pairing or end in band
    /// or mixed between stations, is refused like any other.
    ///
    /// # Errors
    ///
    /// [`WedgeRefusal`] on an in-band or mixed verdict.
    pub fn description(
        &self,
        class: WedgeClass,
        pair: crate::SurfacePair,
    ) -> Result<crate::MustCarryDescription<T>, WedgeRefusal> {
        use crate::dihedral::Settled;
        let bend = match class {
            WedgeClass::Crease => None,
            WedgeClass::Seam { bend, .. } => Some(bend),
            WedgeClass::End { bend } => Some(bend),
            WedgeClass::Lamina => Some(Bend::UnderDetermined),
            WedgeClass::Mixed(stations) => return Err(WedgeRefusal::Mixed(stations)),
            WedgeClass::InBand(escalation) => return Err(WedgeRefusal::InBand(escalation)),
        };
        // A settled class the band's description states is stored as the
        // band's row, whatever the class.
        if let Some(described) = &self.described {
            return Ok(crate::MustCarryDescription::Intrinsic(
                crate::EdgeDescriptionSpec::Intersection {
                    pair,
                    selector: crate::CurveSelector::Structural(crate::Structural::BandRow(
                        described.row(),
                    )),
                },
            ));
        }
        let settled = bend.map_or(Settled::Corner, |bend| {
            Settled::tangency(bend, self.carrier, self.plus.surface, self.minus.surface)
        });
        let (t0, t1) = self.span;
        Ok(settled.description(pair, self.carrier.mid_point(t0, t1)))
    }
}

/// **A spline face's image of a walk's locus on its chart**, the chart
/// parameters a station's jet is read at ([`WedgeWalk::on_charts`]): the
/// face's pcurve of the walk's own edge, on the carrier's parameter
/// ([`SideImage::of_edge`]), or the pcurve of the face's own edge along a
/// rim the walk goes round, read at the parameter of the station's point
/// on that edge's carrier ([`SideImage::along`]).
#[derive(Clone, Debug)]
pub struct SideImage<T: Real>(Image<T>);

#[derive(Clone, Debug)]
enum Image<T: Real> {
    /// The face's certified image of the walk's own edge, on its carrier's
    /// parameter.
    Held(crate::PcurveCache<T>),
    /// An image of the walk's own edge that nothing certified.
    Derived(crate::Pcurve<T>),
    /// The pcurve of the face's own edge, with that edge's carrier, the
    /// parameter a station's is read near and the edge's span.
    Along(crate::Pcurve<T>, geom::Curve3<T>, T, (T, T)),
}

impl<T: Decide> SideImage<T> {
    /// The face's certified pcurve of the walk's own edge, on its
    /// carrier's parameter (C4): the face holds the edge within the band
    /// there, which the contact reader stands on ([`crate::contact`]).
    ///
    /// That `held` was certified on THIS walk's carrier and face is the
    /// caller's to know: a certificate names neither, and one of another
    /// edge is read as this one's. A stored body's rows are certified again
    /// on their own edges at rest (`topo::validate`), which refuses a row
    /// stored on the wrong half-edge whatever a wedge read of it.
    #[must_use]
    pub const fn of_edge(held: crate::PcurveCache<T>) -> Self {
        Self(Image::Held(held))
    }

    /// The face's image of the walk's own edge as [`Self::of_edge`], where
    /// no certificate holds it: a station's jet and the turn bound are read
    /// on it, and the contact reader does not read the face's row along it.
    #[must_use]
    pub const fn derived(pcurve: crate::Pcurve<T>) -> Self {
        Self(Image::Derived(pcurve))
    }

    /// The face's pcurve of its own edge on `carrier`, a closed curve the
    /// walk's locus is decided one with, over the edge's span `(t0, t1)`,
    /// a whole turn: read at the parameter of each station's point within
    /// half a turn of the span's middle ([`geom::Curve3::param_near`]).
    #[must_use]
    pub fn along(carrier: geom::Curve3<T>, (t0, t1): (T, T), pcurve: crate::Pcurve<T>) -> Self {
        Self(Image::Along(
            pcurve,
            carrier,
            geom::mid_param(t0, t1),
            (t0, t1),
        ))
    }

    /// The certified image on the walk's own carrier's parameter, where it
    /// is one: what the contact reader reads the face's chart along.
    fn held(&self) -> Option<&crate::PcurveCache<T>> {
        match &self.0 {
            Image::Held(held) => Some(held),
            Image::Derived(_) | Image::Along(..) => None,
        }
    }

    /// The image on the walk's own carrier's parameter, where it is one.
    fn on_carrier(&self) -> Option<&crate::Pcurve<T>> {
        match &self.0 {
            Image::Held(_) | Image::Derived(_) => Some(self.pcurve()),
            Image::Along(..) => None,
        }
    }

    /// The edge at `station` as the row of the chart this image runs along,
    /// where it is one: the walk's own edge, on `carrier`, or the face's
    /// along the rim.
    fn edge_on_row(
        &self,
        carrier: &geom::Curve3<T>,
        station: &Station<T>,
    ) -> Option<crate::contact::EdgeOnRow<T>> {
        let (carrier, t) = match &self.0 {
            Image::Held(_) | Image::Derived(_) => (carrier, station.param()),
            Image::Along(_, own, near, _) => (own, own.param_near(station.point(), *near)?),
        };
        crate::contact::EdgeOnRow::at(self.pcurve(), carrier, t)
    }

    fn pcurve(&self) -> &crate::Pcurve<T> {
        match &self.0 {
            Image::Held(held) => held.pcurve(),
            Image::Derived(pcurve) | Image::Along(pcurve, ..) => pcurve,
        }
    }

    /// **The image's boxes of `span` on the chart**
    /// ([`crate::Pcurve::chart_box`]), a tree of boxes: each wrapped
    /// piece meets the box over the inner arc through the joining box at
    /// its end, so a path between any two of the image's points over the
    /// span runs through the boxes on the tree's path between them. On
    /// the walk's own carrier, one box over the parameters between the
    /// span's ends.
    ///
    /// On a face's own closed edge the span is the shorter arc between
    /// its ends' parameters, the second read within half a turn of the
    /// first, which may pass the edge's end `t1` (or its start `t0`) and
    /// go on a turn back from its start (or its end): then its image is
    /// the box over the arc up to the end, the box joining the image's
    /// points at the end and the start (one point where the image closes
    /// on the chart, across the chart's whole width where it closes a
    /// period on), and the box over the rest from the start. Where it
    /// passes neither, those collapse to its one box's end points, which
    /// carry no turn. `None` where an end's point has no parameter on
    /// the face's own carrier.
    fn windows(&self, span: &WalkSpanEnds<T>) -> Option<Vec<crate::ChartWindow<T>>> {
        let [a, b] = span.ends;
        let Image::Along(_, carrier, near, (t0, t1)) = &self.0 else {
            let (a, b) = (a.param(), b.param());
            return Some(vec![self.pcurve().chart_box(a.min(b), a.max(b))]);
        };
        let (t0, t1) = (*t0, *t1);
        let ta = carrier.param_near(a.point(), *near)?;
        let tb = carrier.param_beside(b.point(), ta)?;
        let (lo, hi) = (ta.min(tb), ta.max(tb));
        let (inner_lo, inner_hi) = (lo.max(t0), hi.min(t1));
        let turn = T::pi() + T::pi();
        let piece = |s: T, e: T| self.pcurve().chart_box(s, e);
        let at = |t: T| piece(t, t);
        // Where the arc runs past the end, the start it goes on from;
        // otherwise its own top, an empty continuation.
        let past_end = (hi - t1).select_le_zero(inner_hi, t0);
        let before_start = (t0 - lo).select_le_zero(inner_lo, t1);
        Some(vec![
            piece(inner_lo, inner_hi),
            at(inner_hi).hull(at(past_end)),
            piece(past_end, (hi - turn).max(past_end)),
            at(inner_lo).hull(at(before_start)),
            piece((lo + turn).min(before_start), before_start),
        ])
    }

    /// The chart parameters at `station`; `None` where its point has no
    /// parameter on the face's own carrier.
    fn at(&self, station: &Station<T>) -> Option<(T, T)> {
        let t = match &self.0 {
            Image::Held(_) | Image::Derived(_) => station.param(),
            Image::Along(_, carrier, near, _) => carrier.param_near(station.point(), *near)?,
        };
        let q = self.pcurve().eval(t);
        Some((q.x, q.y))
    }
}

/// **One span of a walk** ([`WedgeWalk::spans`]): its two ends, each
/// with its station's sample where it is one.
#[derive(Clone, Copy, Debug)]
struct WalkSpanEnds<T: Real> {
    ends: [Station<T>; 2],
    read: [Option<u32>; 2],
}

/// One station's first-order read: a signed corner, or a tangency with
/// the station it was read at.
#[derive(Clone, Copy)]
enum Read<'f, T: Real> {
    Corner(Convexity, geom_core::MarginDiag),
    Tangent(Station<T>, [FaceJet<'f, T>; 2], Tangency<T>),
}

/// **The whole-edge wedge fold** (module docs): the wedge `walk`'s faces
/// make along its stations, the class metered over `reach`, the faces'
/// extent (`topo::wedge_reach`).
///
/// A crease that the reader of the whole edge proves is the verdict. Else
/// every station is classified, and every corner signed, before any is
/// metered second-order: an escalation anywhere is the verdict, else a
/// disagreement anywhere, and only an edge tangent at every station
/// descends into the second-order walk, where the first station not
/// positive decides the material verdict and the certified span the
/// bend.
#[must_use]
pub fn edge_wedge_over<T: Decide>(
    walk: &WedgeWalk<'_, T>,
    reach: crate::ReachBounds<'_, T>,
    band: Band,
) -> WedgeVerdict {
    edge_wedge_over_as(walk, reach, band, Role::Choice)
}

/// [`edge_wedge_over`], each corner's sign (`WedgeRead::Sign`)
/// and each tangency's end (`WedgeRead::CuspSide`) recorded as
/// `side`: the two reads that tell a reader which side of the edge its
/// material lies on. A reader that builds from the side passes
/// [`Role::Choice`] (the blend, whose ball rolls on it; tier 3, whose
/// check scope makes every read a check anyway); one that reads the
/// class alone and refuses on the side passes [`Role::Check`] (a
/// constructor storing what the wedge demands, the same for a crease of
/// either turn and an end of either side). The class, its pairing and
/// its bend are recorded in the reader's own scope: every reader routes
/// on them.
#[must_use]
pub fn edge_wedge_over_as<T: Decide>(
    walk: &WedgeWalk<'_, T>,
    reach: crate::ReachBounds<'_, T>,
    band: Band,
    side: Role,
) -> WedgeVerdict {
    fold(walk, reach, band, side, BendInBand::Refuses)
}

/// **The fold a rim's routing reads** ([`edge_wedge_over_as`] at
/// [`Role::Check`]), where a bend in band at a station is an undecided
/// bend and not an undecided wedge: two faces whose outward normals are
/// aligned at every station meet at π whatever their bend, so the
/// routing reads that π seam, its bend under-determined. The routing
/// stores nothing; every reader that stores or judges a description
/// reads [`edge_wedge_over_as`], where the bend in band refuses.
#[must_use]
pub fn rim_routing_wedge<T: Decide>(
    walk: &WedgeWalk<'_, T>,
    reach: crate::ReachBounds<'_, T>,
    band: Band,
) -> WedgeVerdict {
    fold(walk, reach, band, Role::Check, BendInBand::SeamStands)
}

/// **Whether the walk's two faces touch along all of it**: the whole-edge
/// fold ([`edge_wedge_over_as`], its sides recorded as checks), and where
/// that is in band, its stations one by one.
///
/// "Along all of it" is a claim about every point, so one point where the
/// faces definitely cross settles it as false, whatever a reading
/// elsewhere leaves open: an edge whose class the fold leaves undecided for
/// how its faces lie along one part of it may be a corner along another.
///
/// # Errors
///
/// The fold's escalation, where no station reads a corner.
pub fn touches_throughout<T: Decide>(
    walk: &WedgeWalk<'_, T>,
    reach: crate::ReachBounds<'_, T>,
    band: Band,
) -> Result<bool, WedgeEscalation> {
    let escalation = match edge_wedge_over_as(walk, reach, band, Role::Check) {
        WedgeVerdict::Seam { .. } | WedgeVerdict::End { .. } | WedgeVerdict::Lamina => {
            return Ok(true);
        }
        WedgeVerdict::Crease { .. } | WedgeVerdict::Mixed(_) => return Ok(false),
        WedgeVerdict::InBand(escalation) => escalation,
    };
    let creased = walk.stations().any(|(i, station)| {
        walk.faces_at(&station, reach.below().length(), band)
            .is_ok_and(|pairs| {
                pairs.into_iter().any(|faces| {
                    class_pass(core::iter::once((i, station, faces)), reach, band).is_ok_and(
                        |read| {
                            read.iter()
                                .any(|at| matches!(at.dihedral, Dihedral::Corner(_)))
                        },
                    )
                })
            })
    });
    if creased { Ok(false) } else { Err(escalation) }
}

/// What an aligned pair's bend in band reads as ([`material_outcome`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BendInBand {
    /// The bend's escalation is the verdict.
    Refuses,
    /// The seam stands, its bend under-determined.
    SeamStands,
}

/// Why a station's faces were not read ([`WedgeWalk::faces_at`]).
#[derive(Clone, Copy, Debug)]
enum StationStop {
    /// A spline face's normal there, undecided
    /// ([`WedgeRung::Normal`]).
    Normal(geom_core::Indeterminate),
    /// A spline face with no image of the station on its chart
    /// ([`WedgeRung::Image`]).
    Image,
}

impl StationStop {
    fn escalation(self, band: Band) -> WedgeEscalation {
        match self {
            Self::Normal(diag) => WedgeEscalation::at(WedgeRung::Normal, diag),
            Self::Image => WedgeEscalation::at(
                WedgeRung::Image,
                crate::dihedral_side::unread(WedgeChartRead::Image, band),
            ),
        }
    }
}

fn fold<T: Decide>(
    walk: &WedgeWalk<'_, T>,
    reach: crate::ReachBounds<'_, T>,
    band: Band,
    side: Role,
    in_band: BendInBand,
) -> WedgeVerdict {
    // A touch that is stated has no sign or end decided on a margin, so
    // there is none to record under `side`, and its seam stands whatever
    // its bend reads, so `in_band` has nothing to choose. Nor is its contact
    // read: the description says it.
    if let Some(described) = &walk.described
        && !described.crosses()
    {
        return match read_stations(walk, reach, band) {
            Ok(stations) => described.touch(walk, &stations, reach, band),
            Err(escalation) => WedgeVerdict::InBand(escalation),
        };
    }
    let contact = walk.contact_read(reach, band);
    if let Some(read) = walk.crease(contact, reach, band, side) {
        return match read {
            Ok(crease) => crease.verdict(),
            Err(refusal) => refusal.into(),
        };
    }
    let stations = match read_stations(walk, reach, band) {
        Ok(stations) => stations,
        Err(escalation) => return WedgeVerdict::InBand(escalation),
    };
    let classes = class_pass(stations.iter().copied(), reach, band);
    let verdict = station_fold(walk, classes, contact, reach, band, side, in_band);
    walk.spanned(verdict, &stations, contact, reach, band)
}

/// **A crease that the reader of the whole edge proved**
/// ([`WedgeWalk::crease`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ProvenCrease {
    convexity: Convexity,
    margin: geom_core::MarginDiag,
    short: bool,
}

impl ProvenCrease {
    const fn verdict(self) -> WedgeVerdict {
        WedgeVerdict::Crease {
            convexity: self.convexity,
            margin: self.margin,
            short: self.short,
        }
    }
}

/// The faces at every station of `walk`, in schedule order
/// ([`WedgeWalk::faces_at`]); the first station whose faces are not read
/// stops it with its escalation.
fn read_stations<'a, T: Decide>(
    walk: &WedgeWalk<'a, T>,
    reach: crate::ReachBounds<'_, T>,
    band: Band,
) -> Result<Vec<StationRead<'a, T>>, WedgeEscalation> {
    let stations: Result<Vec<_>, WedgeEscalation> = walk
        .stations()
        .map(|(i, station)| {
            walk.faces_at(&station, reach.below().length(), band)
                .map(|pairs| pairs.into_iter().map(move |faces| (i, station, faces)))
                .map_err(|stop| stop.escalation(band).at_station(i))
        })
        .collect();
    Ok(stations?.into_iter().flatten().collect())
}

/// The faces read at a station, with its sample: two entries for one
/// station where it lies on a line a spline face's normal may break
/// across ([`WedgeWalk::faces_at`]).
pub(crate) type StationRead<'f, T> = (u32, Station<T>, [FaceJet<'f, T>; 2]);

impl<T: Decide> WedgeWalk<'_, T> {
    /// **The crease that `contact` proves of the whole walk** (C7), `None`
    /// where it proves none: the sign it parts to, read off the faces' senses
    /// ([`Self::convexity_of`]) and recorded once as `side`, on the most that
    /// they part by.
    ///
    /// **No station is on its record.** A station is a point of the edge, and
    /// the crease holds at every one: one that reads smooth, or lands in the
    /// band, refutes nothing, and a box that leaves one open where its member
    /// decides it proves the same crease. So the two record alike, and an
    /// edge whose stations always land in the band is a crease that a drive
    /// can certify.
    ///
    /// # Errors
    ///
    /// [`MixedStations::Contrary`] where a station decides a corner to the
    /// other side ([`Self::contradicted`]): no geometry reads so, and one of
    /// the two readings is of something else.
    pub(crate) fn crease(
        &self,
        contact: ContactReading<T>,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
        side: Role,
    ) -> Option<Result<ProvenCrease, WedgeRefusal>> {
        let Some(Ok(Contact::Crossing(crossed))) = contact else {
            return None;
        };
        let proven = self.convexity_of(crossed.sign);
        let contrary = geom_core::k_stats::step(
            "a crease proved over the whole edge rests on no station",
            || {
                let stations = self.stations().filter_map(|(i, station)| {
                    let faces = self.faces_at(&station, reach.below().length(), band).ok()?;
                    Some(faces.into_iter().map(move |faces| (i, station, faces)))
                });
                self.contradicted(proven, stations.flatten(), reach, band)
            },
            |contrary| !contrary,
        );
        if contrary {
            let mixed = MixedStations::Contrary { crossing: true };
            return Some(Err(WedgeRefusal::Mixed(mixed)));
        }
        let parted = match proven {
            Convexity::Convex => crossed.parted,
            Convexity::Concave => -crossed.parted,
        };
        let margin = Margin::held(parted).hull_bound();
        let read = recorded_as(side, || {
            decide_nonzero_reported(WedgeRead::Sign, margin, band)
        });
        Some(
            read.map(|(_, margin)| ProvenCrease {
                convexity: proven,
                margin,
                short: crossed.short,
            })
            .map_err(|cause| {
                WedgeRefusal::InBand(WedgeEscalation::at(WedgeRung::Sign, cause.erased()))
            }),
        )
    }

    /// Whether some one of `stations` decides a corner whose convexity is not
    /// `proven`: every one that decides is compared, and one that does not
    /// is passed over.
    fn contradicted<'f>(
        &self,
        proven: Convexity,
        stations: impl Iterator<Item = StationRead<'f, T>>,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> bool
    where
        T: 'f,
    {
        let senses = [self.plus.sense, self.minus.sense];
        stations
            .filter_map(|(_, station, [f1, f2])| {
                let tangent = Some(station.tangent());
                let read = read_faces(f1, f2, station.point(), tangent, reach, band);
                match read.ok()?.0 {
                    Dihedral::Corner(corner) => corner.convexity(&station, senses, band).ok(),
                    Dihedral::Tangent(_) => None,
                }
            })
            .any(|(read, _)| read != proven)
    }

    /// **Whether a crease's faces part along all of it** (C7,
    /// `crates/topo/README.md`, "How the wedge at an edge is read"): what a
    /// body at rest asks of one whose faces come short of the band somewhere
    /// ([`WedgeVerdict::Crease`]'s `short`). Its class does not say so there.
    /// Where the faces lie flat they run on to opposite sides; where they do
    /// not, the stretch has to run from an end of the edge, with the faces
    /// opening steadily from it (`crate::contact::fold`).
    ///
    /// A crease of an edge that no identity means reaches is carried by the
    /// turn bound, which holds its sine off zero all along it.
    ///
    /// # Errors
    ///
    /// [`WedgeRung::Wedge`]: the reading of the first stretch where the faces
    /// are folded and close, or are not decided to do neither.
    pub fn opens_where_folded(
        &self,
        convexity: Convexity,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Result<(), WedgeEscalation> {
        let ends = self.around.map_or(Ends::Vertices, |_| Ends::None);
        let sign = [NonzeroSign::Positive, NonzeroSign::Negative]
            .into_iter()
            .find(|&sign| self.convexity_of(sign) == convexity);
        let sign = sign.unwrap_or_else(|| unreachable!("a crossing has one of two convexities"));
        let crease = Folded {
            sign,
            senses_agree: self.plus.sense == self.minus.sense,
            ends,
        };
        let edge = self.contact();
        edge.on_ladder(
            reach,
            |arms| folds_open_over(edge.faces, edge.carrier, edge.span, crease, arms, band),
            |read| !matches!(read, Some(Err(_))),
        )
        .unwrap_or(Ok(()))
        .map_err(|cause| WedgeEscalation::at(WedgeRung::Wedge, cause))
    }

    /// **What the stations' reading certifies of the whole walk** (C7):
    /// the stations refute, and one reader of the faces' contact over the
    /// whole walk establishes ([`Self::contact_class`]). A sign that changes
    /// between stations is mixed, a lamina is one, an escalation is the
    /// station's. A crease or a tangency the stations agree on stands only
    /// where the reader proves that class over the whole walk.
    fn spanned(
        &self,
        verdict: WedgeVerdict,
        stations: &[StationRead<'_, T>],
        contact: ContactReading<T>,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> WedgeVerdict {
        let tangency = match verdict {
            WedgeVerdict::Crease { .. } => false,
            WedgeVerdict::Seam { .. } | WedgeVerdict::End { .. } => true,
            verdict => return verdict,
        };
        // A chamfer's edge is the one described that comes here, and it is
        // never read as a touch (`described_contact`): its angle is too
        // shallow to tell at every station.
        if self.described.is_some() && tangency {
            return WedgeVerdict::InBand(WedgeEscalation::at(
                WedgeRung::Wedge,
                crate::dihedral_side::unread(WedgeRead::Wedge, band),
            ));
        }
        self.contact_class(tangency, stations, contact, reach, band)
            .map_err(ContactRefusal::wedge)
            .and_then(|()| self.pairing_holds(verdict, reach, band))
            .map_or_else(WedgeVerdict::from, |()| verdict)
    }

    /// **That a tangency's faces stand all along the edge as its stations
    /// read them**, on across it or folded back ([`MaterialPairing`]): a
    /// touch reads the angle between two tangent planes and not which way
    /// either face leaves the edge, so a wall that turns over between two
    /// stations, or past the last, touches its neighbour on both sides of the
    /// place ([`crate::contact::sides_along`]). A crease has nothing to ask.
    ///
    /// # Errors
    ///
    /// [`WedgeRefusal::Mixed`] where a face is read to turn over along the edge
    /// ([`MixedStations::Fold`]), and [`WedgeRefusal::InBand`] at
    /// [`WedgeRung::Span`] where which way the faces leave it is not decided
    /// all along, or not as the stations read it.
    fn pairing_holds(
        &self,
        verdict: WedgeVerdict,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Result<(), WedgeRefusal> {
        use crate::contact::Leaving;
        let span = |cause| WedgeRefusal::InBand(WedgeEscalation::at(WedgeRung::Span, cause));
        let aligned = match verdict {
            WedgeVerdict::Seam { .. } => true,
            WedgeVerdict::End { .. } => false,
            _ => return Ok(()),
        };
        let edge = self.contact();
        let arm = reach.below();
        let Some(read) =
            crate::contact::sides_along(edge.faces, edge.carrier, edge.span, arm, band)
        else {
            return Ok(());
        };
        let sign = match read.map_err(span)? {
            Leaving::OneWay(sign) => sign,
            Leaving::Turns { from, to } => {
                return Err(WedgeRefusal::Mixed(MixedStations::Fold { from, to }));
            }
        };
        let one_way = (sign == NonzeroSign::Positive) == (self.plus.sense == self.minus.sense);
        if one_way == aligned {
            Ok(())
        } else {
            Err(span(crate::dihedral_side::unread(
                ContactRead::RowSide,
                band,
            )))
        }
    }

    /// The convexity a crossing of raw sign `raw` reads (in the faces'
    /// chart normals and the carrier's direction): each normal turned
    /// outward by its face's sense, as [`crate::Corner::convexity`] reads
    /// a station.
    fn convexity_of(&self, raw: NonzeroSign) -> Convexity {
        let outward = self.plus.sense == self.minus.sense;
        match (raw, outward) {
            (NonzeroSign::Positive, true) | (NonzeroSign::Negative, false) => Convexity::Convex,
            _ => Convexity::Concave,
        }
    }

    /// **What the reading of the whole walk makes of the class its stations
    /// agree on** (C7, [`crate::contact`]; `tangency`, else a crease), where
    /// `contact` proved no crease ([`Self::crease`]): a tangency stands where
    /// `contact` is a touch, and a crease where no identity means reaches the
    /// walk and the turn bound carries it ([`Self::covers`]).
    ///
    /// # Errors
    ///
    /// [`WedgeRefusal::Mixed`] where the reader finds the crease changing sign
    /// inside the walk ([`MixedStations::Turn`]);
    /// [`ContactRefusal::Contrary`] where it decides the other class over
    /// the whole walk; [`WedgeRefusal::InBand`] at [`WedgeRung::Span`]
    /// where it decides nothing: a tangency no identity reaches is unread.
    pub(crate) fn contact_class(
        &self,
        tangency: bool,
        stations: &[StationRead<'_, T>],
        contact: ContactReading<T>,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Result<(), ContactRefusal> {
        let span = |cause| {
            ContactRefusal::Wedge(WedgeRefusal::InBand(WedgeEscalation::at(
                WedgeRung::Span,
                cause,
            )))
        };
        match contact {
            None if tangency => Err(span(crate::dihedral_side::unread(
                WedgeChartRead::Span,
                band,
            ))),
            None => self
                .covers(stations, reach, band)
                .map_err(|cause| ContactRefusal::Wedge(WedgeRefusal::InBand(cause))),
            Some(Err(cause)) => Err(span(cause)),
            Some(Ok(Contact::Mixed { from, to, .. })) => Err(ContactRefusal::Wedge(
                WedgeRefusal::Mixed(MixedStations::Turn { from, to }),
            )),
            Some(Ok(Contact::Touching)) if tangency => Ok(()),
            // A crease whose sign jumps at a knot of a face's chart is no
            // one convexity, and no turn the stations' words name.
            Some(Ok(Contact::Crossings)) => Err(span(crate::dihedral_side::unread(
                ContactRead::Crossing,
                band,
            ))),
            Some(Ok(Contact::Crossing(_))) if !tangency => Ok(()),
            Some(Ok(Contact::Touching | Contact::Crossing(_))) => {
                Err(ContactRefusal::Contrary { crossing: tangency })
            }
        }
    }

    /// [`EdgeContact::read`] of the walk's edge.
    pub(crate) fn contact_read(
        &self,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> ContactReading<T> {
        self.contact().read(reach, band)
    }

    /// The edge as its contact is read ([`EdgeContact`]).
    fn contact(&self) -> EdgeContact<'_, T> {
        let held = |k: usize| {
            let image: Option<&SideImage<T>> = self.images[k].as_ref();
            image
                .and_then(SideImage::held)
                .map(crate::contact::HeldImage::of)
        };
        EdgeContact {
            faces: [(self.plus.surface, held(0)), (self.minus.surface, held(1))],
            carrier: self.carrier,
            span: self.span,
            arm_reader: self.arm_reader,
        }
    }

    /// **Whether the faces' normals carry a crease's sign across every
    /// span** ([`Self::spans`]), the means for a crease no identity of
    /// [`crate::contact`] reaches. The stations read the sine of the
    /// dihedral as `x = (n₊ × n₋)·τ̂`, the faces' unit normals at their
    /// own points of the edge (a spline face's on its image, an analytic
    /// face's at the carrier's) and the carrier's unit tangent, all unit
    /// vectors, so from a station `s` to any point `t` of a span
    ///
    /// `x(t) ≥ x(s)·cos φ − |w⊥(s)|·sin φ − (Δn₊ + Δn₋)`,
    ///
    /// with `x(s) > 0` in the sign the crease is read in about the edge
    /// (a spline face's stored normal can be tilted along its row past the
    /// other sign, and then nothing is carried), `w⊥(s)` the part of
    /// `n₊ × n₋` square to `τ̂` at the station, `φ` the angle `τ̂` turns
    /// between them and `Δn` how far each normal turns (`w(t)·τ̂(t)` less
    /// `w(s)·τ̂(t)` is at most `|w(t) − w(s)| ≤ Δn₊ + Δn₋`, and `w(s)·τ̂(t)`
    /// is its parts along and square to `τ̂(s)` against `τ̂(t)`'s). Nothing
    /// assumes the faces' images run along the carrier: where they do,
    /// `w⊥` vanishes; where they leave it within their tolerance, the
    /// station reads by how much. Over a span `φ` is at most
    /// `Θ = κ·L`, the carrier's curvature bound over it times its length
    /// bound ([`geom::carrier_speed::curvature_hi_over`],
    /// [`geom::carrier_speed::length_hi`]), so `cos φ ≥ 1 − Θ²/2` and
    /// `sin φ ≤ Θ`; and `Δn₊ + Δn₋` is the faces' turn over it
    /// ([`Self::span_turn`]). The span keeps the larger of its ends'
    /// bounds (one at an edge's end span), the least over a station's
    /// reads, and where that is decided positive at the ends' least arm
    /// (`geom_brep::WedgeChartRead::Span`) the sine holds its sign over the span, and
    /// with it the crease's class and turn.
    ///
    /// Each span is read on the ladder of the charts' cells
    /// ([`crate::CellResolution::LADDER`], [`geom_core::ladder::climb`]):
    /// one cell per knot-span cell first, finer pieces only where the
    /// coarser do not carry it, and past the second rung only where the
    /// rung before bounded the turn at all. A span the ladder does not
    /// carry is halved: a station is read at its middle, which must read
    /// the crease's sign definitely, and each half is carried on its own,
    /// up to [`SPAN_HALVINGS`] times and [`SPAN_STATIONS`] new stations
    /// over the walk, or a band's own caps on its edge
    /// ([`Self::span_caps`]).
    ///
    /// **Both are caps, and the walk's floor is a span that no cut
    /// carries.** A shorter span turns less, so its bound rises to the
    /// larger of its ends' own stored sines and no further. Where that is
    /// not decided positive, as where the stored sine stands against the
    /// station's sign, halving does not help, and the span is undecided
    /// at its margin whichever cap it stopped at.
    ///
    /// **The record holds one verdict for each span carried**, whole or in
    /// pieces: a box halves a span that its member carries whole, and the two
    /// answer the same question alike.
    ///
    /// # Errors
    ///
    /// [`WedgeRung::Span`] at the station of the first span not carried:
    /// with its margin, and the cap that ran out where a cut could carry it
    /// ([`WedgeEscalation::spent`]), or unread where a face has no bound
    /// over it, which no cut is known to give; a middle station's own
    /// escalation where its faces are not read.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F95): how a span is cut turns on how wide the box is, and the span's one verdict is logged once it is carried"
    )]
    fn covers(
        &self,
        stations: &[StationRead<'_, T>],
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Result<(), WedgeEscalation> {
        let at = |sample: u32| {
            stations
                .iter()
                .filter(|&&(i, ..)| i == sample)
                .map(|&(_, station, faces)| sine_reading(&station, faces, reach))
                .reduce(SineReading::least)
        };
        let [_, new_stations] = self.span_caps();
        let mut budget = Counter::new(Allowed::fixed(new_stations.cap()));
        for span in &self.spans() {
            let reads = span.read.map(|i| i.and_then(at));
            let Some(sample) = span.read.iter().flatten().next().copied() else {
                return Err(WedgeEscalation::at(
                    WedgeRung::Span,
                    crate::dihedral_side::unread(WedgeChartRead::Span, band),
                ));
            };
            // How the span is cut is no decision, and the one verdict that it
            // is carried is logged below. What a carried piece leaves open
            // stands (`carry`).
            let carried = geom_core::k_stats::unlogged_but_escalations(
                "F95",
                || self.carry(span.ends, reads, 0, &mut budget, reach, band),
                |_| true,
            );
            carried.map_err(|e| e.at_station(sample))?;
            geom_core::k_stats::answered(WedgeChartRead::Span, geom_core::Sign::Positive);
        }
        Ok(())
    }

    /// The caps that [`Self::covers`] halves a span under, and reads its new
    /// stations under.
    fn span_caps(&self) -> [SpanCap; 2] {
        if self.described.is_some() {
            [SpanCap::BandHalvings, SpanCap::BandStations]
        } else {
            [SpanCap::Halvings, SpanCap::Stations]
        }
    }

    /// [`Self::covers`] over one span `ends`, its ends read `reads` (an
    /// edge's own end unread), `depth` halvings into its span, under
    /// the walk's caps ([`Self::span_caps`]), its `budget` the stations'.
    fn carry(
        &self,
        ends: [Station<T>; 2],
        reads: [Option<SineReading<T>>; 2],
        depth: usize,
        budget: &mut Counter,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Result<(), WedgeEscalation> {
        use geom_core::k_stats::Wanting;
        use geom_core::ladder::{Answering, Climb, Rung, climb};
        let unread = || crate::dihedral_side::unread(WedgeChartRead::Span, band);
        let [a, b] = ends;
        let (ta, tb) = (a.param(), b.param());
        let length = geom::carrier_speed::length_hi(self.carrier, ta, tb);
        let carrier_turn =
            geom::carrier_speed::curvature_hi_over(self.carrier, (ta.min(tb), ta.max(tb))) * length;
        let (held, arm) = match reads {
            [Some(r), None] | [None, Some(r)] => ([r, r], r.arm),
            [Some(r), Some(s)] => ([r, s], r.arm.least(s.arm)),
            [None, None] => return Err(WedgeEscalation::at(WedgeRung::Span, unread())),
        };
        let kept = |r: SineReading<T>| kept_across(r.x, r.off, carrier_turn);
        let carried = kept(held[0]).max(kept(held[1]));
        let span = WalkSpanEnds {
            ends,
            read: [None, None],
        };
        // Whether the rung before bounded the faces' turn: past the
        // second rung a span is cut finer only where it did, so a cell
        // refused there (a normal not bounded from zero) is not cut
        // again for nothing.
        let mut bounded_before = true;
        let (climbed, went_without) = Wanting::reading(
            "a span its ladder does not carry is halved, and each half carried on its own",
            || {
                // any-climb: pin — a_spline_cylinder_bounds_its_rim_as_its_analytic_twin
                climb(
                    Answering::Any,
                    crate::CellResolution::LADDER.into_iter().enumerate(),
                    |(rung, resolution)| {
                        if rung >= 2 && !bounded_before {
                            return Rung::kept(unread());
                        }
                        let turn = self.span_turn(&span, (resolution, length), band);
                        bounded_before = turn.is_some();
                        let Some(turn) = turn else {
                            return Rung::kept(unread());
                        };
                        // The turn is a bound from above on what the sine may
                        // lose inside the span, so a length not past the band,
                        // below zero too, is open: the sine may lose less.
                        match crate::dihedral::decide_positive(
                            WedgeChartRead::Span,
                            Margin::held_levered(
                                Held::read(carried) - turn,
                                arm.below().held_read(),
                            )
                            .lower_bound(),
                            band,
                        ) {
                            Ok(()) => Rung::Answers(()),
                            Err(cause) => Rung::kept(cause.erased()),
                        }
                    },
                )
            },
        );
        let cause = match climbed {
            Climb::Answered { .. } => {
                // The size that carries the span may read past something it
                // left undecided, as whether a wall closes at a seam that
                // the span may reach. Its bound holds only where that is so.
                let _ = went_without.rests();
                return Ok(());
            }
            Climb::Undecided(cause) => cause,
            Climb::Passed => unread(),
        };
        let [halvings, stations] = self.span_caps();
        let ran_out = if depth >= Allowed::fixed(halvings.cap()).limit() {
            Some(halvings)
        } else {
            (!budget.admits(1)).then_some(stations)
        };
        if let Some(out) = ran_out {
            let _ = went_without.rests();
            // A turn never bounded is no margin that a cut narrows, and no
            // cut carries a span whose ends would not with nothing turned.
            let still = |r: SineReading<T>| kept_across(r.x, r.off, T::zero());
            let carriable = !cause.margin.is_invalid()
                && geom_core::k_stats::one_sided(
                    WedgeChartRead::Span,
                    Margin::levered(still(held[0]).max(still(held[1])), arm.below()),
                    band,
                    "a proof: the span is refused either way, and this picks which end is said",
                )
                .prunes(geom_core::SizedPass::Positive)
                .is_some();
            return Err(if carriable {
                WedgeEscalation::spent(cause, out)
            } else {
                WedgeEscalation::at(WedgeRung::Span, cause)
            });
        }
        budget.spend(1);
        #[cfg(test)]
        HALVED.with(|halved| halved.set(halved.get() + 1));
        let (carried, left) = Wanting::reading(
            "what the halves leave undecided is said after what the span whole did",
            || self.carry_halves(ends, reads, held[0].about, depth, budget, reach, band),
        );
        // Halves that carry the span and leave nothing open say what its own
        // ladder did not. Otherwise the span's reading leads: a narrower box
        // may carry it whole, and then reads no middle.
        if carried.is_err() || left.undecided().is_some() {
            let _ = went_without.then(left).rests();
        }
        carried
    }

    /// [`Self::carry`] over each half of a span, its ends read `reads`, about
    /// a station read at its middle, which must read the sign of `reference`,
    /// its ends'.
    #[expect(
        clippy::too_many_arguments,
        reason = "`carry`'s own, and the sign that the middle is held against"
    )]
    fn carry_halves(
        &self,
        [a, b]: [Station<T>; 2],
        reads: [Option<SineReading<T>>; 2],
        reference: T,
        depth: usize,
        budget: &mut Counter,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Result<(), WedgeEscalation> {
        let (ta, tb) = (a.param(), b.param());
        let middle = Station::on(self.carrier, geom::mid_param(ta, tb));
        let faces = self
            .faces_at(&middle, reach.below().length(), band)
            .map_err(|stop| stop.escalation(band))?;
        let read = faces
            .into_iter()
            .map(|faces| sine_reading(&middle, faces, reach))
            .reduce(SineReading::least)
            .unwrap_or_else(|| unreachable!("a station's faces are read in one pair at least"));
        crate::dihedral::decide_positive(
            WedgeChartRead::Span,
            Margin::levered(read.about * reference / reference.abs(), read.arm.below()),
            band,
        )
        .map_err(|cause| WedgeEscalation::at(WedgeRung::Span, cause.erased()))?;
        self.carry(
            [a, middle],
            [reads[0], Some(read)],
            depth + 1,
            budget,
            reach,
            band,
        )?;
        self.carry(
            [middle, b],
            [Some(read), reads[1]],
            depth + 1,
            budget,
            reach,
            band,
        )
    }
}

impl<T: Decide> WedgeWalk<'_, T> {
    /// **Whether the faces run on to opposite sides of the edge along all
    /// of it**: their outward normals agree, `n₊·n₋ > 0`, at every point.
    /// Each face leaves the edge square to its normal, the two on opposite
    /// hands of the walk, so the directions they leave it in have the
    /// product `−n₊·n₋`: where the normals agree the faces part at first
    /// order, whatever their angle, their bend and their width, and the
    /// wedge is legal with its class undecided (`crates/topo/README.md`,
    /// "How the wedge at an edge is read").
    ///
    /// The angle is read over the reach alone: how the faces bend is no part
    /// of it.
    ///
    /// Between two analytic faces it is an identity along the whole carrier
    /// (`crate::contact`'s `normals_agree`). Beside a spline face it is read at
    /// the stations, and carried across each span ([`Self::spans`]) by how
    /// far the two normals turn over it ([`Self::span_turn`]): the product of
    /// unit normals moves by no more than they do together. A span that is
    /// not carried is halved, as [`Self::covers`]' is.
    ///
    /// `false` says nothing: the normals oppose, or are not read to agree.
    ///
    /// It is one question, and every reading of it, a span whole and in its
    /// halves, goes through the reader door ([`runs_on_in_turn`]): the record
    /// holds the answer once, or one escalation where a margin that was not
    /// decided positive kept it from answering.
    #[must_use]
    pub fn runs_on(&self, reach: crate::ReachBounds<'_, T>, band: Band) -> bool {
        runs_on_in_turn([()], |()| self.run_on_read(reach.below(), band)).is_ok()
    }

    /// [`Self::runs_on`]'s reading, inside its door.
    fn run_on_read(&self, arm: geom_core::Lever<T>, band: Band) -> Result<(), AttemptEnd> {
        let faces = [self.plus, self.minus];
        if let Some(agree) =
            crate::contact::normals_agree(faces, self.carrier, self.span, arm, band)
        {
            return agree;
        }
        let mut budget = Counter::new(Allowed::fixed(SPAN_STATIONS));
        self.spans().iter().try_for_each(|span| {
            // A station that does not read is no span's to carry.
            let read = |k: usize| {
                span.read[k]
                    .map(|_| self.agreement_at(&span.ends[k], arm, band))
                    .transpose()
            };
            let reads = [read(0)?, read(1)?];
            self.agrees_over(span.ends, reads, 0, &mut budget, (arm, band))
        })
    }

    /// **Whether two stations decide a convex corner and a concave one.** Each
    /// station is read alone, so one in the band hides no difference between
    /// its two sides, as it does from the fold, which stops there. A smooth
    /// station beside a corner is no difference: one crease reads both (C7).
    ///
    /// `true` too where the walk's stations do not read at all: nothing then
    /// shows that they agree.
    #[must_use]
    pub fn stations_differ(&self, reach: crate::ReachBounds<'_, T>, band: Band) -> bool {
        let senses = [self.plus.sense, self.minus.sense];
        let Ok(stations) = read_stations(self, reach, band) else {
            return true;
        };
        let signs: Vec<Convexity> = stations
            .into_iter()
            .filter_map(|station| class_pass(core::iter::once(station), reach, band).ok())
            .flatten()
            .filter_map(|read| match read.dihedral {
                Dihedral::Corner(c) => c.convexity(&read.station, senses, band).ok().map(|s| s.0),
                Dihedral::Tangent(_) => None,
            })
            .collect();
        signs.windows(2).any(|pair| pair[0] != pair[1])
    }

    /// The least product of the faces' unit outward normals at `station`
    /// over the pairs read there, each pair's decided positive.
    fn agreement_at(
        &self,
        station: &Station<T>,
        arm: geom_core::Lever<T>,
        band: Band,
    ) -> Result<T, AttemptEnd> {
        let p = station.point();
        let pairs = self
            .faces_at(station, arm.length(), band)
            .map_err(|stop| match stop {
                StationStop::Normal(diag) => diag.into(),
                StationStop::Image => AttemptEnd::Unsettled,
            })?;
        let mut least = None;
        for [f1, f2] in pairs {
            let outward = |jet: &FaceJet<'_, T>, sense| {
                crate::OutwardNormal::from_chart(jet.normal(p).normalize(), sense).vec()
            };
            let cosine = outward(&f1, self.plus.sense).dot(outward(&f2, self.minus.sense));
            agreed(Held::read(cosine), arm, band)?;
            least = Some(least.map_or(cosine, |least: T| least.min(cosine)));
        }
        least.ok_or(AttemptEnd::Unsettled)
    }

    /// [`Self::runs_on`] over one span `ends`, its ends read `reads` (an
    /// edge's own end unread): carried whole from an end, or halved, at most
    /// `SPAN_HALVINGS − depth` times more.
    fn agrees_over(
        &self,
        ends: [Station<T>; 2],
        reads: [Option<T>; 2],
        depth: usize,
        budget: &mut Counter,
        (arm, band): (geom_core::Lever<T>, Band),
    ) -> Result<(), AttemptEnd> {
        #[derive(Clone, Copy)]
        enum Read<T> {
            /// Whole, from an end's product, the turn read at a resolution.
            Whole(T, crate::CellResolution),
            Halves,
        }
        let [a, b] = ends;
        let (ta, tb) = (a.param(), b.param());
        let length = geom::carrier_speed::length_hi(self.carrier, ta, tb);
        let span = WalkSpanEnds {
            ends,
            read: [None, None],
        };
        let whole = reads.into_iter().flatten().flat_map(|cosine| {
            crate::CellResolution::LADDER
                .into_iter()
                .map(move |resolution| Read::Whole(cosine, resolution))
        });
        runs_on_in_turn(whole.chain([Read::Halves]), |read| match read {
            Read::Whole(cosine, resolution) => {
                let turn = self
                    .span_turn(&span, (resolution, length), band)
                    .ok_or(AttemptEnd::Unsettled)?;
                agreed(Held::read(cosine) - turn, arm, band)
            }
            Read::Halves => {
                if depth >= Allowed::fixed(SPAN_HALVINGS).limit() || !budget.admits(1) {
                    return Err(AttemptEnd::Unsettled);
                }
                budget.spend(1);
                let middle = Station::on(self.carrier, geom::mid_param(ta, tb));
                let read = self.agreement_at(&middle, arm, band)?;
                [
                    ([a, middle], [reads[0], Some(read)]),
                    ([middle, b], [Some(read), reads[1]]),
                ]
                .into_iter()
                .try_for_each(|(ends, reads)| {
                    self.agrees_over(ends, reads, depth + 1, budget, (arm, band))
                })
            }
        })
    }
}

/// **[`WedgeWalk::runs_on`]'s question, or its part over one piece of the
/// edge, asked of `attempts` in turn** ([`geom_core::k_stats::read_in_turn`]):
/// the first that shows the normals to agree answers, and none that ended
/// before it stays on the record. An error is the part's ending in the
/// attempt around it. It claims nothing read, and that hides nothing: the
/// escalation that the door records for a part on a margin, and that one did
/// not settle, stand in the frame of the attempt around it, which ends on
/// them.
pub(crate) fn runs_on_in_turn<I>(
    attempts: impl IntoIterator<Item = I>,
    mut read: impl FnMut(I) -> Result<(), AttemptEnd>,
) -> Result<(), AttemptEnd> {
    let Ok(answer) = geom_core::k_stats::read_in_turn(WedgeRead::RunsOn, attempts, |attempt| {
        Ok::<_, core::convert::Infallible>(match read(attempt) {
            Ok(()) => Ok(geom_core::Sign::Positive),
            Err(ending) => Err(geom_core::k_stats::Ended { ending, report: () }),
        })
    });
    answer.map(|_| ()).map_err(|_| AttemptEnd::Unread)
}

/// Whether a product of two outward normals ([`WedgeWalk::runs_on`]) is
/// decided positive over `arm`. Less a turn, it is what the product keeps
/// at least.
fn agreed<T: Decide>(
    cosine: Held<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<(), AttemptEnd> {
    let least = Margin::held_levered(cosine, arm.held_read()).lower_bound();
    Ok(crate::dihedral::decide_positive(
        WedgeRead::RunsOn,
        least,
        band,
    )?)
}

#[cfg(test)]
std::thread_local! {
    /// How many spans the walks of this thread have halved.
    static HALVED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// How many times [`WedgeWalk::covers`] halves one span it does not carry.
// work-bound: unsettled — the walk is left undecided, and a body at rest stands on it without a word (work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on)
pub(crate) const SPAN_HALVINGS: Cap = Cap::new(
    &Counted {
        name: "wedge_span_halvings",
        unit: "halvings",
    },
    6,
);

/// How many middle stations [`WedgeWalk::covers`] reads over one walk.
// work-bound: unsettled — as `SPAN_HALVINGS`: undecided, and a body at rest stands on it (work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on)
pub(crate) const SPAN_STATIONS: Cap = Cap::new(
    &Counted {
        name: "wedge_span_stations",
        unit: "stations",
    },
    64,
);

/// [`SPAN_HALVINGS`] on the edge of a band that its description answers for
/// (a chamfer's). Its fit has some hundred knot spans, and a piece has to be
/// about as short as one before its faces' turn is bounded closely.
// work-bound: unsettled — as `SPAN_HALVINGS`: undecided, and a body at rest stands on it (work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on)
pub(crate) const BAND_HALVINGS: Cap = Cap::new(
    &Counted {
        name: "band_edge_halvings",
        unit: "halvings",
    },
    10,
);

/// [`SPAN_STATIONS`] on such an edge.
// work-bound: unsettled — as `SPAN_HALVINGS`: undecided, and a body at rest stands on it (work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on)
pub(crate) const BAND_STATIONS: Cap = Cap::new(
    &Counted {
        name: "band_edge_stations",
        unit: "stations",
    },
    256,
);

/// **A station's first-order reading for the turn bound**
/// ([`WedgeWalk::covers`]): the sine `about` the edge that the station's
/// class is read from; the sine `x = (n₊ × n₋)·τ̂` in the faces' stored
/// chart normals, which the bound carries, in `about`'s sign, so below zero
/// where the two are of opposite signs; the part `off` of that `n₊ × n₋`
/// square to `τ̂`; and the arm.
#[derive(Clone, Copy)]
struct SineReading<'r, T: Real> {
    about: T,
    x: T,
    off: T,
    arm: crate::ReachBounds<'r, T>,
}

impl<T: Decide> SineReading<'_, T> {
    /// The weaker of two readings at one point: the smaller sine, the
    /// larger part off the tangent, the lesser arm.
    fn least(self, other: Self) -> Self {
        Self {
            about: (self.about.abs() - other.about.abs()).select_le_zero(self.about, other.about),
            x: self.x.min(other.x),
            off: self.off.max(other.off),
            arm: self.arm.least(other.arm),
        }
    }
}

/// The reading at `station` of its two faces, as they are stored: the turn
/// bound it is carried by is of the stored charts' normals, held against the
/// sign their class is read in.
fn sine_reading<'r, T: Decide>(
    station: &Station<T>,
    [f1, f2]: [FaceJet<'_, T>; 2],
    reach: crate::ReachBounds<'r, T>,
) -> SineReading<'r, T> {
    let p = station.point();
    let tangent = station.tangent().normalize();
    let w = f1
        .stored_normal(p)
        .normalize()
        .cross(f2.stored_normal(p).normalize());
    let stored = w.dot(tangent);
    let off = (w.dot(w) - stored.powi(2)).max(T::zero()).sqrt();
    let on_a_row = [f1, f2].iter().any(|f| matches!(f, FaceJet::Row { .. }));
    // Off a row the class is read from the stored normals themselves.
    let (about, x) = if on_a_row {
        let [n1, n2] = FaceJet::normals_about([f1, f2], p, Some(station.tangent()));
        let about = n1.normalize().cross(n2.normalize()).dot(tangent);
        // Where the angle about the edge is zero it has no sign to carry.
        let signed = stored * about / about.abs();
        (about, about.abs().select_le_zero(T::zero(), signed))
    } else {
        (stored, stored.abs())
    };
    SineReading {
        about,
        x,
        off,
        arm: reach.folded(f1.arm(p)).folded(f2.arm(p)),
    }
}

/// **What a station's sine `x` keeps of itself** while the carrier's
/// unit tangent turns by at most `theta` and `n₊ × n₋` holds still: the
/// tangent at `φ ≤ theta` from the station's has `cos φ` of it along the
/// station's and `sin φ` square to it, so `x(φ) ≥ x·cos φ − off·sin φ`,
/// `off` the part of `n₊ × n₋` square to the station's tangent; and
/// `cos φ ≥ 1 − θ²/2`, `sin φ ≤ θ`. The faces' own turn is
/// [`WedgeWalk::covers`]' to take off.
///
/// A sine against the stations' sign, `x < 0`, keeps no more than itself:
/// `x·cos φ ≥ x`, where `x·(1 − θ²/2)` is no bound from below, and is
/// positive past `θ = √2`.
fn kept_across<T: Real>(x: T, off: T, theta: T) -> T {
    (x * (T::one() - theta.powi(2) / T::integer(2))).min(x) - off * theta
}

/// **How far an analytic face's normal, read at the carrier's points,
/// turns along `length` of it**, in radians, `at` any point of the face:
/// the unit implicit gradient is the normal of the face's parallel
/// surface through the point (a plane's constant, a sphere's, a
/// cylinder's or a torus's pointing from its centre, axis or core
/// circle), which turns per metre at most at the parallel's greatest
/// principal curvature, `1/(ρ − δ)` for the face's least principal
/// radius `ρ` ([`crate::implicit::min_radius_of_curvature`]) and a point
/// within `δ` of the face. An edge's carrier lies within the run's ε of
/// each face (C2's limb 2), the zero of the linear band the fold is read
/// at, which `δ` is. That is checked where the carrier is certified
/// (limb 2's reader, `crate::carrier_net`, or a structural row's
/// chart-image certificate), not again here or at rest: check 5
/// (`topo::validate`) tests a carrier against a planar face alone.
///
/// A cone's unit implicit gradient is `cos α·ŵ − sin α·sign(h)·â`, its
/// azimuth's alone while the point keeps to one side of the apex plane,
/// so it turns at most `cos α` per radian of azimuth, and the azimuth at
/// most `1/ρ` per metre at distance `ρ` from the axis. Along `length`
/// from `at` the carrier keeps `ρ ≥ ρ(at) − length`, and within `δ` of
/// the cone a point that far from the axis is `|h| ≥ ρ·cot α − δ/sin α`
/// from the apex plane, on the side it started: the bound is
/// `cos α·length/(ρ(at) − length − δ/cos α)`, none where that reaches the
/// axis.
///
/// A spheroid's unit gradient is `n̂ + e` made unit, `n̂` the normal of the
/// homothetic spheroid through the point and `e = −(G/|∇G|²)·Mn̂`
/// (`crate::implicit`'s module docs). A point within `δ` of the face is on
/// the homothet of scale `σ ≥ 1 − k`, `k = δ/min(a, c)`, so `n̂` turns at
/// most `1/(ρ(1 − k))` per metre, and `|e| ≤ |G|/|∇G|` over that radius,
/// with `|G|/|∇G| ≤ max(a, c)·k·(1 + k)/(1 − k)`. `e` turns the direction
/// by at most `(π/2)·|e|` at each end of the length.
///
/// `None` for a spindle and a face with no implicit form
/// (`work/embedsmooth/a-cone-or-spindle-beside-a-spline-face-earns-no-span-bound.md`).
fn implicit_turn<T: Decide>(
    surface: &geom::Surface<T>,
    at: geom_core::Point3<T>,
    length: T,
    band: Band,
) -> Option<T> {
    use geom::Surface;
    match surface {
        Surface::Plane { .. } => Some(T::zero()),
        Surface::Sphere { .. } | Surface::Cylinder { .. } | Surface::Torus { .. } => {
            let radius = crate::implicit::min_radius_of_curvature(surface, at);
            let off = band.zero_width().at::<T>();
            Some(length / (radius - off).max(T::zero()))
        }
        Surface::Cone(cone) => {
            let (_, c_a) = cone.slope().sin_cos();
            let (_, w) = crate::implicit::axial_radial(at, cone.held_point(), cone.axis());
            let off = band.zero_width().at::<T>();
            let apart = w.norm() - length - off / c_a;
            Some(c_a * length / apart.max(T::zero()))
        }
        Surface::Spheroid { radii, .. } => {
            let one = T::one();
            let k = band.zero_width().at::<T>() / radii.least();
            let inside = (one - k).max(T::zero());
            let radius = crate::implicit::min_radius_of_curvature(surface, at) * inside;
            let slack = radii.greatest() * k * (one + k) / inside;
            Some((length + T::pi() * slack) / radius)
        }
        Surface::EllipticCylinder { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => None,
    }
}

/// The fold's reading at the stations alone, before [`WedgeWalk::spanned`]
/// asks what it certifies of the spans between them.
fn station_fold<T: Decide>(
    walk: &WedgeWalk<'_, T>,
    classes: Result<Vec<ClassRead<'_, T>>, (u32, crate::dihedral::FirstOrderEscalation)>,
    contact: ContactReading<T>,
    reach: crate::ReachBounds<'_, T>,
    band: Band,
    side: Role,
    in_band: BendInBand,
) -> WedgeVerdict {
    let (plus, minus) = (walk.plus, walk.minus);
    let senses = [plus.sense, minus.sense];
    let classes = match classes {
        Ok(classes) => classes,
        Err((i, escalation)) => {
            return WedgeVerdict::InBand(WedgeEscalation::from(escalation).at_station(i));
        }
    };
    let margin = classes.first().map(|read| read.margin);
    let reads: Result<Vec<_>, WedgeEscalation> = classes
        .into_iter()
        .map(|read| match read.dihedral {
            Dihedral::Corner(c) => recorded_as(side, || c.convexity(&read.station, senses, band))
                .map(|(sign, margin)| (read.sample, Read::Corner(sign, margin)))
                .map_err(|e| e.at_station(read.sample)),
            Dihedral::Tangent(t) => Ok((read.sample, Read::Tangent(read.station, read.faces, t))),
        })
        .collect();
    let reads = match reads {
        Ok(reads) => reads,
        Err(escalation) => return WedgeVerdict::InBand(escalation),
    };
    let corners: Vec<_> = reads
        .iter()
        .filter_map(|&(i, r)| match r {
            Read::Corner(c, margin) => Some((i, c, margin)),
            Read::Tangent(..) => None,
        })
        .collect();
    if let Some(&(_, convexity, margin)) = corners.first() {
        let signs: Vec<_> = corners.iter().map(|&(i, c, _)| (i, c)).collect();
        if let Some(mixed) = MixedStations::sign(&signs) {
            return WedgeVerdict::Mixed(mixed);
        }
        let smooth = reads.iter().find(|(_, r)| matches!(r, Read::Tangent(..)));
        return match smooth {
            None => WedgeVerdict::Crease {
                convexity,
                margin,
                short: false,
            },
            Some(&(i, _)) => faded(contact, i, band).into(),
        };
    }
    let tangents: Vec<_> = reads
        .iter()
        .filter_map(|&(i, r)| match r {
            Read::Tangent(station, faces, t) => Some((station, faces, (i, t))),
            Read::Corner(..) => None,
        })
        .collect();
    let mut reads = MaterialReads::new(plus.sense, senses, band, side);
    let separation = match second_order_walk(tangents, &walk.walk_span(), reach, band, &mut reads) {
        SecondOrderWalk::Determinate => Separation::Certified,
        SecondOrderWalk::Separated => Separation::AtStations,
        SecondOrderWalk::UnderDetermined => Separation::None,
        SecondOrderWalk::InBand(cause) => Separation::Undecided(cause),
        SecondOrderWalk::Stopped(escalation) => return WedgeVerdict::InBand(escalation),
    };
    material_outcome(&reads.pairings, separation, &reads.ends, margin, in_band)
}

/// **What refuses an edge some of whose stations read a corner and one,
/// `smooth`, a tangency**, where the reading of the whole edge, `contact`,
/// proved no crease of it (C7): they refute the tangency, and nothing carries
/// the crease across the stretch where it fades. *Not yet*: on an edge that no
/// identity means reaches, the turn bound carries a crease between corners
/// alone
/// (`work/embedsmooth/a-crease-that-fades-on-an-edge-no-identity-reaches-is-undecided.md`).
///
/// It is the wedge's rung and not the span's: a station here is no corner,
/// so a body at rest may not stand on the stations as it does where they
/// agree.
pub(crate) fn faded<T: Decide>(
    contact: ContactReading<T>,
    smooth: u32,
    band: Band,
) -> WedgeRefusal {
    let cause = match contact {
        Some(Ok(Contact::Touching)) => {
            return WedgeRefusal::Mixed(MixedStations::Contrary { crossing: false });
        }
        Some(Ok(Contact::Mixed { from, to, .. })) => {
            return WedgeRefusal::Mixed(MixedStations::Turn { from, to });
        }
        Some(Err(cause)) => cause,
        Some(Ok(Contact::Crossing(_) | Contact::Crossings)) | None => {
            crate::dihedral_side::unread(WedgeChartRead::Span, band)
        }
    };
    WedgeRefusal::InBand(WedgeEscalation::at(WedgeRung::Wedge, cause).at_station(smooth))
}

/// One station's class read.
pub(crate) struct ClassRead<'f, T: Real> {
    /// The station's schedule sample.
    pub(crate) sample: u32,
    /// The station.
    pub(crate) station: Station<T>,
    /// The two faces read there.
    pub(crate) faces: [FaceJet<'f, T>; 2],
    /// Its class's token.
    pub(crate) dihedral: Dihedral<T>,
    /// The margin the class was decided on.
    pub(crate) margin: geom_core::MarginDiag,
}

/// **The class pass**: [`crate::classify_dihedral`] at every station, in
/// schedule order; the first escalation is the pass's, with its
/// station's sample. The one first-order loop of the fold and of the
/// must-carry rule over an edge ([`crate::must_carry_over_edge`]), so
/// the two read one class at one schedule. Its escalation is the
/// first-order reading's: a face's kind, the arm or the wedge, the only
/// rungs a class raises.
pub(crate) fn class_pass<'f, T: Decide>(
    stations: impl Iterator<Item = (u32, Station<T>, [FaceJet<'f, T>; 2])>,
    reach: crate::ReachBounds<'_, T>,
    band: Band,
) -> Result<Vec<ClassRead<'f, T>>, (u32, crate::dihedral::FirstOrderEscalation)> {
    stations
        .map(|(sample, station, [f1, f2])| {
            read_faces(
                f1,
                f2,
                station.point(),
                Some(station.tangent()),
                reach,
                band,
            )
            .map(|(dihedral, decided)| ClassRead {
                sample,
                station,
                faces: [f1, f2],
                dihedral,
                margin: decided.margin,
            })
            .map_err(|e| (sample, e))
        })
        .collect()
}

/// **The material reads at each tangent station**, taken inside the
/// second-order walk, each station handed its own tangency beside it:
/// the pairing before the station's second-order decision, and the end
/// after a positive one. A read that escalates stops the walk with its
/// rung.
struct MaterialReads {
    sense_plus: crate::FaceSense,
    senses: [crate::FaceSense; 2],
    band: Band,
    /// What each end does for the reader ([`edge_wedge_over_as`]'s side).
    end: Role,
    pairings: Vec<(u32, MaterialPairing)>,
    ends: Vec<(u32, WedgeEnd, geom_core::MarginDiag)>,
}

impl MaterialReads {
    /// No station read yet.
    const fn new(
        sense_plus: crate::FaceSense,
        senses: [crate::FaceSense; 2],
        band: Band,
        end: Role,
    ) -> Self {
        Self {
            sense_plus,
            senses,
            band,
            end,
            pairings: Vec::new(),
            ends: Vec::new(),
        }
    }
}

impl<T: Decide> StationHook<T> for MaterialReads {
    type Break = WedgeEscalation;
    type Item = (u32, Tangency<T>);

    fn before_decision(
        &mut self,
        _station: &JetStation<T>,
        &(i, tangency): &(u32, Tangency<T>),
    ) -> ControlFlow<WedgeEscalation> {
        match tangency.pairing(self.senses, self.band) {
            Ok(pairing) => self.pairings.push((i, pairing)),
            Err(escalation) => return ControlFlow::Break(escalation.at_station(i)),
        }
        ControlFlow::Continue(())
    }

    /// Which end, decided only where it is asked: the SIGN, in the
    /// material frame, of the quantity whose magnitude just classified
    /// definitely positive — so neither `Zero` nor an escalation is
    /// reachable through a margin the run can read. Both are announced
    /// anyway, through the gate that refuses a `Zero` with its margin.
    fn after_positive(
        &mut self,
        station: &JetStation<T>,
        &(i, _): &(u32, Tangency<T>),
    ) -> ControlFlow<WedgeEscalation> {
        let bend = station.jet.material_bend(self.sense_plus);
        let (end, margin) = match recorded_as(self.end, || {
            decide_nonzero_reported(WedgeRead::CuspSide, bend.at(station.arm), self.band)
        }) {
            Ok((NonzeroSign::Positive, margin)) => (WedgeEnd::Cusp, margin),
            Ok((NonzeroSign::Negative, margin)) => (WedgeEnd::Slit, margin),
            Err(cause) => {
                return ControlFlow::Break(
                    WedgeEscalation::at(WedgeRung::End, cause.erased()).at_station(i),
                );
            }
        };
        self.ends.push((i, end, margin));
        ControlFlow::Continue(())
    }
}

/// **The material fold**: the readings one contact's tangent stations
/// left, in schedule order, resolved into the one verdict that contact
/// earns. Total and pure.
///
/// Pairings that differ, or ends that differ, are [`WedgeVerdict::Mixed`]
/// naming the stations, never the wedge seen first. Opposed faces
/// whose bend is not determinate are the lamina, and so are opposed
/// faces with no end read: an end is read after every positive bend, so
/// none read means no station's bend decided positive.
pub(crate) fn material_outcome(
    pairings: &[(u32, MaterialPairing)],
    separation: Separation,
    ends: &[(u32, WedgeEnd, geom_core::MarginDiag)],
    margin: Option<geom_core::MarginDiag>,
    in_band: BendInBand,
) -> WedgeVerdict {
    let decided: Vec<_> = ends.iter().map(|&(i, end, _)| (i, end)).collect();
    if let Some(mixed) = MixedStations::pairing(pairings) {
        return WedgeVerdict::Mixed(mixed);
    }
    let bend = separation.bend();
    let aligned = matches!(pairings.first(), Some((_, MaterialPairing::Aligned)));
    match pairings.first() {
        // An undecided bend: facing each other it is an undecided wedge
        // (an end where the jets separate, the lamina where they
        // osculate); facing one way, an undecided description, which
        // only the routing reads past.
        _ if let Separation::Undecided(cause) = separation
            && !(aligned && in_band == BendInBand::SeamStands) =>
        {
            WedgeVerdict::InBand(WedgeEscalation::at(WedgeRung::Bend, cause))
        }
        Some((_, MaterialPairing::Aligned)) => WedgeVerdict::Seam { bend, margin },
        _ if separation == Separation::None => WedgeVerdict::Lamina,
        _ => match (MixedStations::end(&decided), ends.first()) {
            (Some(mixed), _) => WedgeVerdict::Mixed(mixed),
            (None, Some(&(_, end, margin))) => WedgeVerdict::End { end, bend, margin },
            (None, None) => WedgeVerdict::Lamina,
        },
    }
}

/// **How far a tangency's jets separate**, as the second-order walk read
/// it: the material verdict reads the stations (the lamina is a station
/// that osculates), the bend the certified span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Separation {
    /// Every station positive, and the span certified.
    Certified,
    /// Every station positive, the span not certified.
    AtStations,
    /// A station read zero or negative.
    None,
    /// A station's bend in band, none zero or negative: a seam's bend is
    /// under-determined, an opposed contact's wedge undecided.
    Undecided(geom_core::Indeterminate),
}

impl Separation {
    /// The bend it leaves: determinate only where certified.
    const fn bend(&self) -> Bend {
        match self {
            Self::Certified => Bend::Determinate,
            Self::AtStations | Self::None | Self::Undecided(_) => Bend::UnderDetermined,
        }
    }
}

/// **The end read's stop on a zero κ_rel**, raised by the fold's own hook
/// after a positive bend: the contradiction no margin the walk reads can
/// reach, for a reader's row that must see the stop the fold raises.
///
/// # Panics
///
/// Never: a plane meets itself smoothly, and a zero end always stops.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
#[allow(clippy::panic)]
#[expect(
    clippy::disallowed_methods,
    reason = "a test fixture states its frame raw (clippy.toml, the frame mints)"
)]
pub fn zero_end_stop(band: Band) -> WedgeEscalation {
    let floor = geom::Surface::Plane {
        frame: geom::Frame::new(
            geom_core::Point3::new(0.0, 0.0, 0.0),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        ),
    };
    let arm = geom_core::test_support::fixture_lever(1.0);
    let Ok(Dihedral::Tangent(tangency)) = crate::classify_dihedral(
        &floor,
        &floor,
        geom_core::Point3::new(0.0, 0.0, 0.0),
        crate::ReachBounds::exact(arm),
        band,
    ) else {
        panic!("a plane meets itself smoothly");
    };
    let station = JetStation {
        jet: crate::TangentJet {
            sin_theta: 0.0,
            kappa_rel: 0.0,
        },
        arm,
    };
    match MaterialReads::new(
        crate::FaceSense::ALONG,
        [crate::FaceSense::ALONG; 2],
        band,
        Role::Choice,
    )
    .after_positive(&station, &(1, tangency))
    {
        ControlFlow::Break(stop) => stop,
        ControlFlow::Continue(()) => panic!("a zero end stops the walk"),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    #[cfg(test)]
    mod carry_rows;

    use super::*;
    use geom::Surface;
    use geom_core::test_support::fixture_lever;
    use geom_core::{MarginDiag, Point3, Sign, Vec3};

    /// **A spheroid's turn holds between points inside it by the band**, at
    /// its hardest bend, where the band's depth is a tenth of the radius the
    /// bound sees: a pole of a long one and the equator of a flat one.
    ///
    /// Mutant: the turn without its slack, a hundredth short here.
    #[test]
    fn a_spheroids_turn_holds_a_band_inside_it() {
        let deep = Band::new(1e-3, 1e-2).unwrap();
        for ((a, c), hardest) in [
            ((0.1, 1.0), core::f64::consts::FRAC_PI_2),
            ((1.0, 0.1), 0.0),
            ((1.0, 1.5), core::f64::consts::FRAC_PI_2),
            ((1.0, 1.5), 0.4),
        ] {
            let surface = Surface::Spheroid {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radii: geom::SpheroidRadii::fixture(a, c, geom_core::Tol::witness()),
            };
            let inside = |v: f64, by: f64| surface.eval(0.0, v) - surface.normal(0.0, v) * by;
            for step in [1e-6, 1e-4, 1e-3] {
                for (near, far) in [(1e-3, 1e-3), (1e-3, -1e-3), (0.0, 1e-3)] {
                    let (p, q) = (inside(hardest, near), inside(hardest + step, far));
                    let turned = {
                        let normal =
                            |p| crate::implicit::implicit_gradient(&surface, p).normalize();
                        let (m, n) = (normal(p), normal(q));
                        m.cross(n).norm().atan2(m.dot(n))
                    };
                    let bound = implicit_turn(&surface, p, p.distance(q), deep).unwrap();
                    assert!(
                        turned <= bound,
                        "({a}, {c}) by {step}: {turned} past {bound}"
                    );
                }
            }
        }
    }

    /// The number a turn is read as at `f64`.
    fn turned_by(turn: Held<f64>) -> f64 {
        turn.ends().expect("a turn at f64 is a number").hi()
    }

    /// **The material fold, state by state**, including the states no
    /// certified geometry is known to reach: pairings or ends that differ
    /// name their stations, never the wedge seen first.
    #[test]
    fn the_material_fold_names_the_stations_that_disagree() {
        use MaterialPairing::{Aligned, Opposed};
        use WedgeEnd::{Cusp, Slit};
        use WedgeVerdict as V;
        let (det, under) = (Bend::Determinate, Bend::UnderDetermined);
        let (certified, stations, none) = (
            Separation::Certified,
            Separation::AtStations,
            Separation::None,
        );
        type Row<'a> = (
            &'a [(u32, MaterialPairing)],
            Separation,
            &'a [(u32, WedgeEnd, MarginDiag)],
            V,
        );
        let m = MarginDiag::value(1e-3);
        let rows: [Row<'_>; 13] = [
            (
                &[(1, Aligned), (2, Aligned)],
                certified,
                &[(1, Cusp, m)],
                V::Seam {
                    bend: det,
                    margin: None,
                },
            ),
            (
                &[(1, Aligned)],
                none,
                &[],
                V::Seam {
                    bend: under,
                    margin: None,
                },
            ),
            (
                &[(1, Opposed), (2, Opposed)],
                certified,
                &[(1, Cusp, m), (2, Cusp, m)],
                V::End {
                    end: Cusp,
                    bend: det,
                    margin: m,
                },
            ),
            (
                &[(1, Opposed)],
                certified,
                &[(1, Slit, m)],
                V::End {
                    end: Slit,
                    bend: det,
                    margin: m,
                },
            ),
            (&[(1, Opposed)], none, &[], V::Lamina),
            (
                &[(1, Opposed), (2, Opposed)],
                none,
                &[(1, Cusp, m)],
                V::Lamina,
            ),
            (
                &[(1, Opposed), (2, Opposed)],
                certified,
                &[(1, Slit, m), (2, Cusp, m)],
                V::Mixed(MixedStations::End { cusp: 2, slit: 1 }),
            ),
            (&[(1, Opposed)], certified, &[], V::Lamina),
            (
                &[(1, Opposed), (2, Aligned)],
                certified,
                &[(1, Cusp, m)],
                V::Mixed(MixedStations::Pairing {
                    aligned: 2,
                    opposed: 1,
                }),
            ),
            // Separated at every station, the span not certified (a
            // `κ_rel` crossing zero between stations): the material verdict
            // is the stations', and only the bend is under-determined.
            (
                &[(1, Aligned)],
                stations,
                &[],
                V::Seam {
                    bend: under,
                    margin: None,
                },
            ),
            (
                &[(1, Opposed), (2, Opposed)],
                stations,
                &[(1, Cusp, m), (2, Cusp, m)],
                V::End {
                    end: Cusp,
                    bend: under,
                    margin: m,
                },
            ),
            (
                &[(1, Opposed), (2, Opposed)],
                stations,
                &[(1, Cusp, m), (2, Slit, m)],
                V::Mixed(MixedStations::End { cusp: 1, slit: 2 }),
            ),
            (&[(1, Opposed)], stations, &[], V::Lamina),
        ];
        for (pairings, separation, ends, want) in rows {
            assert_eq!(
                material_outcome(pairings, separation, ends, None, BendInBand::Refuses),
                want,
                "{pairings:?} {separation:?} {ends:?}"
            );
        }
    }

    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).unwrap()
    }

    fn plane(normal: Vec3<f64>) -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                normal,
                Vec3::unit_y().cross(normal).normalize(),
            ),
        }
    }

    fn face(surface: &Surface<f64>, sense: crate::FaceSense) -> crate::SideFace<'_, f64> {
        crate::SideFace { surface, sense }
    }

    /// The unit stretch of the x axis from `from`, walked along `dir`.
    fn line(from: f64, dir: f64) -> geom::Curve3<f64> {
        geom::Curve3::line(
            Point3::new(from, 0.0, 0.0),
            geom::stated_direction(Vec3::new(dir, 0.0, 0.0)),
        )
    }

    /// The fold over `plus` then `minus`, walked along `carrier`.
    fn read(
        plus: crate::SideFace<'_, f64>,
        minus: crate::SideFace<'_, f64>,
        carrier: &geom::Curve3<f64>,
    ) -> WedgeVerdict {
        let walk = WedgeWalk::along_edge(plus, minus, carrier, 0.0, 1.0);
        edge_wedge_over(&walk, crate::ReachBounds::exact(fixture_lever(1.0)), band())
    }

    /// A crease's sign, `None` for any other verdict.
    fn crease(verdict: WedgeVerdict) -> Option<Convexity> {
        match verdict {
            WedgeVerdict::Crease { convexity, .. } => Some(convexity),
            _ => None,
        }
    }

    /// **The sign convention, pinned** ([`Convexity`]): a floor whose
    /// outward normal is `+z` (the plus face) and a wall whose outward
    /// normal is `+y`, the floor walking the edge along `−x`, is a block's
    /// top front edge, convex; walked along `+x` the same pair is the
    /// inside corner, concave. A flipped convention reds both rows.
    #[test]
    fn the_top_front_edge_of_a_block_reads_convex() {
        let (floor, wall) = (plane(Vec3::unit_z()), plane(Vec3::unit_y()));
        assert_eq!(
            crease(read(
                face(&floor, crate::FaceSense::ALONG),
                face(&wall, crate::FaceSense::ALONG),
                &line(1.0, -1.0)
            )),
            Some(Convexity::Convex)
        );
        assert_eq!(
            crease(read(
                face(&floor, crate::FaceSense::ALONG),
                face(&wall, crate::FaceSense::ALONG),
                &line(0.0, 1.0)
            )),
            Some(Convexity::Concave)
        );
    }

    /// **A corner is signed by its faces' senses, the face order and the
    /// walk**: flipping one face's material flips the sign, swapping the
    /// faces against the same walk flips it (the reader's order matters,
    /// which is why the walk builds both), and swapping them while
    /// reversing the walk — the edge read through its other half —
    /// keeps it.
    #[test]
    fn a_crease_reads_its_sign_off_the_senses_the_order_and_the_walk() {
        let (floor, wall) = (plane(Vec3::unit_z()), plane(Vec3::unit_y()));
        let (back, forth) = (line(1.0, -1.0), line(0.0, 1.0));
        let (convex, concave) = (Some(Convexity::Convex), Some(Convexity::Concave));
        let sign = |plus, minus, walk| crease(read(plus, minus, walk));
        assert_eq!(
            sign(
                face(&floor, crate::FaceSense::ALONG),
                face(&wall, crate::FaceSense::ALONG),
                &back
            ),
            convex
        );
        assert_eq!(
            sign(
                face(&floor, crate::FaceSense::ALONG),
                face(&wall, crate::FaceSense::AGAINST),
                &back
            ),
            concave
        );
        assert_eq!(
            sign(
                face(&wall, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::ALONG),
                &back
            ),
            concave
        );
        assert_eq!(
            sign(
                face(&wall, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::ALONG),
                &forth
            ),
            convex
        );
    }

    /// **A tangency reads its material through the walk**: coplanar faces
    /// with one material side are the seam, under-determined (the planes'
    /// κ_rel is zero); with opposed sides and no bend, the lamina.
    #[test]
    fn coplanar_faces_read_the_seam_or_the_lamina_by_their_senses() {
        let floor = plane(Vec3::unit_z());
        let axis = line(0.0, 1.0);
        let seam = read(
            face(&floor, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::ALONG),
            &axis,
        );
        assert!(
            matches!(
                seam,
                WedgeVerdict::Seam {
                    bend: Bend::UnderDetermined,
                    margin: Some(_)
                }
            ),
            "the seam, under-determined, on its first station's margin: {seam:?}"
        );
        assert_eq!(
            read(
                face(&floor, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::AGAINST),
                &axis
            ),
            WedgeVerdict::Lamina
        );
    }

    /// **An edge's walk numbers its stations as the schedule does**
    /// (`1..CERT_SAMPLES-1`), and a rim's from phase 0, so a bracket
    /// names the samples its own schedule read.
    #[test]
    fn the_walks_number_their_stations_by_their_schedules() {
        let floor = plane(Vec3::unit_z());
        let axis = line(0.0, 1.0);
        let edge = WedgeWalk::along_edge(
            face(&floor, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::ALONG),
            &axis,
            0.0,
            1.0,
        );
        let samples: Vec<u32> = edge.stations().map(|(i, _)| i).collect();
        assert_eq!(samples, (1..crate::CERT_SAMPLES - 1).collect::<Vec<_>>());
        let circle = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let n = core::num::NonZeroU32::new(5).unwrap();
        let rim = WedgeWalk::around_circle(
            face(&floor, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::ALONG),
            &circle,
            n,
        );
        let phases: Vec<u32> = rim.stations().map(|(i, _)| i).collect();
        assert_eq!(phases, vec![0, 1, 2, 3, 4]);
    }

    /// **Faces whose outward normals agree run on, at any angle short of
    /// square, and no others.** Two planes on the x axis at an angle that the
    /// class does not decide run on where their outward normals agree, and
    /// where one is reversed, a thin blade or a slit, they do not. Two
    /// cylinders along their shared ruling answer the same, and so does a
    /// plane against a cylinder that it leaves a hair off tangent.
    #[test]
    fn faces_whose_normals_agree_run_on_and_no_others() {
        use crate::FaceSense;
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let axis = line(0.0, 1.0);
        let runs = |a: &Surface<f64>, b: &Surface<f64>, reversed: bool| {
            let sense = if reversed {
                FaceSense::AGAINST
            } else {
                FaceSense::ALONG
            };
            WedgeWalk::along_edge(face(a, FaceSense::ALONG), face(b, sense), &axis, 0.0, 1.0)
                .runs_on(reach, band())
        };
        let tilted = |angle: f64| plane(Vec3::new(0.0, -angle.sin(), angle.cos()));
        let floor = tilted(0.0);
        for angle in [0.0, 3.0 * band().zero(), 1e-3, 1.5] {
            for turn in [angle, -angle] {
                let other = tilted(turn);
                assert!(runs(&floor, &other, false), "{turn}: agree");
                assert!(!runs(&floor, &other, true), "{turn}: oppose");
            }
        }
        assert!(!runs(&floor, &tilted(1.6), false), "past square");
        let tube = |r: f64, angle: f64| {
            let out = Vec3::new(0.0, -angle.sin(), angle.cos());
            Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0) - out * r,
                    Vec3::unit_x(),
                    Vec3::unit_y(),
                ),
                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
            }
        };
        for (a, b) in [(0.5, 2.0), (2.0, 0.5)] {
            let (a, b) = (tube(a, 0.0), tube(b, 3.0 * band().zero()));
            assert!(runs(&a, &b, false), "two walls on one ruling");
            assert!(!runs(&a, &b, true), "one over the other");
        }
        let round = tube(0.5, 3.0 * band().zero());
        assert!(runs(&floor, &round, false), "a plane onto a cylinder");
        assert!(!runs(&floor, &round, true), "a plane over a cylinder");
    }

    /// **Whether the faces run on is one question on the record**: two walls
    /// round enough across a long edge are read to agree in halves and not
    /// whole, and the record holds the answer once, with nothing of the
    /// reading that the halves answered past. Turned over, the same two leave
    /// one escalation and no verdict. *Breaks if* a reading is caught outside
    /// the reader door: an escalation stands beside the answer.
    #[test]
    fn a_question_answered_in_halves_is_recorded_once() {
        use crate::FaceSense;
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let askew = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, -0.5),
                Vec3::new(1.0, 1.0, 0.0).normalize(),
                Vec3::unit_z(),
            ),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        let axis = line(-1.0, 1.0);
        for (sense, agree) in [(FaceSense::ALONG, true), (FaceSense::AGAINST, false)] {
            let faces = [FaceSense::ALONG, sense].map(|sense| face(&askew, sense));
            let walk = WedgeWalk::along_edge(faces[0], faces[1], &axis, 0.0, 2.0);
            let asked = geom_core::k_stats::Bracket::open();
            assert_eq!(walk.runs_on(reach, band()), agree);
            let left = asked.finish();
            let verdicts: Vec<_> = left
                .verdicts
                .iter()
                .map(|v| (v.predicate, v.sign))
                .collect();
            let runs_on = WedgeRead::RunsOn.erased();
            let answer = (runs_on, geom_core::Sign::Positive);
            assert_eq!(verdicts, if agree { vec![answer] } else { vec![] });
            let open: Vec<_> = left.escalations.iter().map(|e| e.predicate()).collect();
            assert_eq!(open, if agree { vec![] } else { vec![runs_on] });
        }
    }

    /// **A station in the band hides no change on its two sides**: a floor
    /// against a tube lying askew under it turns across the edge from one
    /// way to the other, with the middle station in the band. The fold stops
    /// there, and the change is told. Past the crossing the turn is of one
    /// sign, and in the band along the whole edge it is of none.
    #[test]
    fn a_change_of_turn_is_told_past_a_station_in_the_band() {
        use crate::FaceSense;
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let eps = band().zero();
        let floor = plane(Vec3::unit_z());
        let askew = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, -1.0),
                Vec3::new(1.0, 1.0, 0.0).normalize(),
                Vec3::unit_z(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let leaning = plane(Vec3::new(0.0, -(3.0 * eps).sin(), (3.0 * eps).cos()));
        // The tube's normal leans across the edge by half its `x`.
        for (what, other, from, in_band, changes) in [
            ("across the crossing", &askew, 6.0 * eps - 0.5, true, true),
            ("past the crossing", &askew, 0.1, false, false),
            ("in the band throughout", &leaning, 0.0, true, false),
        ] {
            let axis = line(from, 1.0);
            let of = |s| face(s, FaceSense::ALONG);
            let walk = WedgeWalk::along_edge(of(&floor), of(other), &axis, 0.0, 1.0);
            let verdict = edge_wedge_over(&walk, reach, band());
            assert_eq!(
                matches!(verdict, WedgeVerdict::InBand(_)),
                in_band,
                "{what}: {verdict:?}"
            );
            assert_eq!(walk.stations_differ(reach, band()), changes, "{what}");
            assert!(walk.runs_on(reach, band()), "{what}: the normals agree");
        }
    }

    /// **A bracket names the first disagreeing neighbours** by their
    /// samples, each in its role, whichever side it lies on.
    #[test]
    fn the_brackets_name_the_first_disagreeing_neighbours() {
        use Convexity::{Concave, Convex};
        assert_eq!(
            MixedStations::sign(&[(1, Convex), (2, Convex), (3, Concave), (4, Concave)]),
            Some(MixedStations::Sign {
                convex: 2,
                concave: 3
            })
        );
        assert_eq!(
            MixedStations::sign(&[(0, Concave), (1, Convex)]),
            Some(MixedStations::Sign {
                convex: 1,
                concave: 0
            })
        );
        assert_eq!(MixedStations::sign(&[(1, Convex), (2, Convex)]), None);
    }

    /// **The end read stops with its gate's decided Zero**, not a
    /// hand-minted poison: a jet whose κ_rel is zero after a positive
    /// second-order decision is a contradiction the walk cannot reach
    /// through a margin it reads, so the hook is called directly.
    #[test]
    fn a_zero_end_stops_with_its_decided_margin() {
        let stop = zero_end_stop(band());
        assert_eq!(
            (
                stop.rung(),
                stop.diag().predicate,
                stop.diag().margin.rejected_sign(),
                stop.diag().margin == MarginDiag::INVALID
            ),
            (
                WedgeRung::End,
                WedgeRead::CuspSide.erased(),
                Some(Sign::Zero),
                false
            )
        );
    }

    /// A spline wall on the floor along the `x` axis, `x ∈ [−1, 1]`,
    /// `u` running along it and `v` across it through the quadratic
    /// `profile` with `weights`; its chart normal at the edge is `+z`
    /// where the profile leaves along `+y`.
    fn spline_wall(profile: [Vec3<f64>; 3], weights: [f64; 3]) -> Surface<f64> {
        let ku = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let kv =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = [-1.0, 1.0]
            .into_iter()
            .flat_map(|x| profile.map(|d| Point3::new(x, 0.0, 0.0) + d))
            .collect();
        let w = [weights, weights].concat();
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku, kv, control, w).unwrap(),
        ))
    }

    /// The wall `z = c·y²`, `y ∈ [0, 1]`: its normal curvature across
    /// the edge is `2c`.
    fn parabola(c: f64) -> Surface<f64> {
        spline_wall(
            [
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.5, 0.0),
                Vec3::new(0.0, 1.0, c),
            ],
            [1.0; 3],
        )
    }

    /// The quarter of the cylinder of radius 1 about the line `y = 0,
    /// z = 1` from the floor up toward `+y`, as a rational spline.
    fn spline_cylinder() -> Surface<f64> {
        spline_wall(
            [
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 1.0, 1.0),
            ],
            [1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
        )
    }

    /// The wall's image of [`line`]`(−1, 1)` over `[0, 2]`: its row
    /// `v = 0`, `u` running `0` to `1`.
    fn floor_row() -> crate::Pcurve<f64> {
        crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 2.0))
    }

    /// The fold's reading at the stations alone, before it asks what the
    /// reading certifies across the spans ([`WedgeWalk::spanned`]): what a
    /// spline face's station reader reads.
    fn stations_over(walk: &WedgeWalk<'_, f64>) -> WedgeVerdict {
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let stations = read_stations(walk, reach, band()).expect("every station read");
        station_fold(
            walk,
            class_pass(stations.iter().copied(), reach, band()),
            None,
            reach,
            band(),
            Role::Check,
            BendInBand::SeamStands,
        )
    }

    /// A wall `[−1, 1] × [0, 1]` in the plane `z = 0`, of degree `p` across
    /// the edge `y = 0` with a first span `h` long there, its first row at
    /// the height `off`, its lines across leaning `skew` along the edge.
    fn wall_off_its_edge(p: usize, h: f64, off: &[f64], skew: f64) -> Surface<f64> {
        let n = off.len();
        let along = {
            let mut k = vec![-1.0; 2];
            k.extend((1..n - 1).map(|i| -1.0 + 2.0 * i as f64 / (n - 1) as f64));
            k.extend([1.0; 2]);
            geom_core::spline::KnotVector::clamped(k, 1).unwrap()
        };
        let mut across = vec![0.0; p + 1];
        across.push(h);
        across.extend(vec![1.0; p + 1]);
        let across = geom_core::spline::KnotVector::clamped(across, p).unwrap();
        let greville: Vec<f64> = across.greville_abscissae().collect();
        let control = (0..n)
            .flat_map(|i| {
                let x = -1.0 + 2.0 * i as f64 / (n - 1) as f64;
                greville
                    .iter()
                    .enumerate()
                    .map(move |(j, &y)| {
                        Point3::new(x + skew * y, y, if j == 0 { off[i] } else { 0.0 })
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let count = n * greville.len();
        let chart = geom::NurbsSurface::new(along, across, control, vec![1.0; count]).unwrap();
        Surface::Nurbs(std::sync::Arc::new(chart))
    }

    /// A flat wall beside the x axis from 0 to 1, straight across, that leaves
    /// it at `x` along `(1, side(x), 0)`, `side` the Bézier form of the given
    /// coefficients. Its row is turned out of the floor `z = 0` by `tip` of ε
    /// from end to end.
    fn turning_wall(side: &[f64], tip: f64) -> Surface<f64> {
        use geom_core::spline::KnotVector;
        let n = side.len();
        let z = |x: f64| tip * band().zero() * (x - 0.5);
        let control = side
            .iter()
            .enumerate()
            .flat_map(|(i, &y)| {
                let x = i as f64 / (n - 1) as f64;
                [Point3::new(x, 0.0, z(x)), Point3::new(x + 1.0, y, z(x))]
            })
            .collect();
        let clamped = |count: usize| {
            let ends = [0.0, 1.0].into_iter();
            let knots = ends.flat_map(|end| core::iter::repeat_n(end, count));
            KnotVector::clamped(knots.collect(), count - 1).unwrap()
        };
        let chart =
            geom::NurbsSurface::new(clamped(n), clamped(2), control, vec![1.0; 2 * n]).unwrap();
        Surface::Nurbs(std::sync::Arc::new(chart))
    }

    /// The edge along the x axis from 0 to 1 between `wall` and `other`, read
    /// whole, `other` facing `sense`.
    fn beside(
        wall: &Surface<f64>,
        other: &Surface<f64>,
        sense: crate::FaceSense,
        wall_first: bool,
    ) -> WedgeVerdict {
        beside_along(wall, other, sense, wall_first, &line(0.0, 1.0))
    }

    /// [`beside`], the edge on `axis`.
    fn beside_along(
        wall: &Surface<f64>,
        other: &Surface<f64>,
        sense: crate::FaceSense,
        wall_first: bool,
        axis: &geom::Curve3<f64>,
    ) -> WedgeVerdict {
        let row = |face: &Surface<f64>| {
            face.spline_chart()
                .map(|_| crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0)))
        };
        let (plus, minus) = if wall_first {
            (face(wall, crate::FaceSense::ALONG), face(other, sense))
        } else {
            (face(other, sense), face(wall, crate::FaceSense::ALONG))
        };
        let walk = WedgeWalk::along_edge(plus, minus, axis, 0.0, 1.0)
            .on_rows(row(plus.surface), row(minus.surface))
            .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
        edge_wedge_over(&walk, crate::ReachBounds::exact(fixture_lever(1.0)), band())
    }

    /// **A wall that turns over along its edge is no seam**: it
    /// leaves the edge on the far side of its neighbour, and from `x = at` on
    /// back over it. The two touch all along, and no station refuses the turn: on a
    /// flat wall the first alone is asked which way the faces leave the edge. (Where they see the folded side,
    /// the verdict is a lamina, which is refused as well.) Beside a plane and beside a
    /// second spline wall, whichever is the plus face, with the wall's row flat
    /// in the floor, where its chart has no normal at the place, and turned
    /// out of it by half of ε, where it has one.
    #[test]
    fn a_wall_that_turns_over_along_its_edge_is_no_seam() {
        let floor = plane(Vec3::unit_z());
        let straight = turning_wall(&[-1.0, -1.0], 0.0);
        let senses = [crate::FaceSense::ALONG, crate::FaceSense::AGAINST];
        for tip in [0.0, 0.5] {
            for at in [0.97, 0.03, 0.45, 0.99] {
                let read = |k: f64, other, sense, first| {
                    let wall = turning_wall(&[k * at, k * (at - 1.0)], tip);
                    beside(&wall, other, sense, first)
                };
                for (k, other) in [(1.0, &floor), (4.0, &floor), (1.0, &straight)] {
                    for first in [true, false] {
                        let got = senses.map(|sense| read(k, other, sense, first));
                        let folds = |got: &WedgeVerdict| {
                            matches!(got, WedgeVerdict::Mixed(MixedStations::Fold { .. }))
                        };
                        let refused =
                            |got: &WedgeVerdict| folds(got) || matches!(got, WedgeVerdict::Lamina);
                        assert!(
                            got.iter().any(folds) && got.iter().all(refused),
                            "turns at {at}, slope {k}, tip {tip}, first {first}: {got:?}"
                        );
                    }
                }
            }
        }
    }

    /// **A wall that comes to a point at its edge's end and turns over beside
    /// it is no seam**: it leaves the edge at `x` along `(1, x(x − 0.03), 0)`,
    /// and what is left with the point divided out changes side.
    #[test]
    fn a_wall_that_comes_to_a_point_and_turns_over_beside_it_is_no_seam() {
        let floor = plane(Vec3::unit_z());
        for side in [&[0.0, -0.015, 0.97][..], &[0.97, -0.015, 0.0]] {
            let wall = turning_wall(side, 0.0);
            let got = beside(&wall, &floor, crate::FaceSense::ALONG, true);
            assert!(
                matches!(got, WedgeVerdict::Mixed(MixedStations::Fold { .. })),
                "{side:?}: {got:?}"
            );
        }
    }

    /// **Two walls that come to a point at one end of their edge, one faster
    /// than the other, keep their seam.**
    #[test]
    fn two_walls_that_come_to_a_point_at_different_rates_keep_their_seam() {
        for (side, other) in [
            (&[1.0, 0.0][..], &[-1.0, 0.0, 0.0][..]),
            (&[0.0, 0.0, 1.0], &[0.0, -1.0]),
            (&[0.0, 0.0, 1.0], &[-1.0, 0.0]),
        ] {
            let (wall, other) = (turning_wall(side, 0.0), turning_wall(other, 0.0));
            // The second's chart runs away from the edge on the other side.
            for first in [true, false] {
                let got = beside(&wall, &other, crate::FaceSense::AGAINST, first);
                assert!(
                    matches!(got, WedgeVerdict::Seam { .. }),
                    "{side:?}: {got:?}"
                );
            }
        }
    }

    /// A flat wall in the floor `z = 0` beside the x axis, both Bézier along the
    /// axis: the axis has the control points `xs` and the first of the weights
    /// `ws`, and the wall leaves it at each along `(1, y, 0)`, `y` that point's of
    /// `side`, to a row of the second.
    fn weighted_wall(
        xs: &[f64],
        [ws, next]: [&[f64]; 2],
        side: &[f64],
    ) -> (Surface<f64>, geom::Curve3<f64>) {
        use geom_core::spline::KnotVector;
        let clamped = |count: usize| {
            let knots = [0.0, 1.0].map(|end| core::iter::repeat_n(end, count));
            KnotVector::clamped(knots.into_iter().flatten().collect(), count - 1).unwrap()
        };
        let row = xs.iter().map(|&x| Point3::new(x, 0.0, 0.0)).collect();
        let axis = geom::NurbsCurve3::new(clamped(xs.len()), row, ws.to_vec()).unwrap();
        let control = (xs.iter().zip(side))
            .flat_map(|(&x, &y)| [Point3::new(x, 0.0, 0.0), Point3::new(x + 1.0, y, 0.0)])
            .collect();
        let weights = ws.iter().zip(next).flat_map(|(&w, &n)| [w, n]).collect();
        let wall =
            geom::NurbsSurface::new(clamped(xs.len()), clamped(2), control, weights).unwrap();
        (
            Surface::Nurbs(std::sync::Arc::new(wall)),
            geom::Curve3::Nurbs(std::sync::Arc::new(axis)),
        )
    }

    /// **How fast the edge runs at its end, and what the wall weighs there, hide
    /// no wall that lies the wrong way beside it**: a wall that is
    /// folded back over the first quarter of its edge is no seam where its
    /// weight at that end is a thousandth to a millionth of the other's, and one
    /// folded over the first tenth is none where the edge starts from it at some
    /// 20 ε for each unit of its parameter. At either end. (A lamina is the verdict
    /// where a station is on the folded stretch, and is refused as well.) (An edge much slower than
    /// that has no certified pcurve.)
    #[test]
    fn a_wall_that_starts_slow_or_light_and_turns_over_is_no_seam() {
        let floor = plane(Vec3::unit_z());
        // The weights slow the edge down at one end: long enough, it is no slower
        // there than a pcurve is certified for.
        const LONG: f64 = 1e3;
        let line = |n: usize| -> Vec<f64> { (0..=n).map(|i| i as f64 / n as f64).collect() };
        let side = |xs: &[f64], turn: f64| -> Vec<f64> { xs.iter().map(|x| x - turn).collect() };
        let mut poses = Vec::new();
        for w in [1e-3_f64, 1e-4, 1e-5, 1e-6] {
            for n in [1, 2] {
                let xs = line(n);
                // These weights reparametrise the wall, and move no point of it.
                let ws: Vec<f64> = xs.iter().map(|x| w.powf(1.0 - x)).collect();
                poses.push((format!("weight {w}, degree {n}"), xs, ws, 0.25, LONG));
            }
        }
        for slow in [8.0, 12.0] {
            let xs = vec![0.0, slow * band().zero(), 1.0];
            poses.push((format!("a start of {slow} ε"), xs, vec![1.0; 3], 0.1, 1.0));
        }
        for (name, xs, ws, turn, long) in poses {
            let y = side(&xs, turn);
            let back = |of: &[f64]| -> Vec<f64> { of.iter().rev().copied().collect() };
            let turned: Vec<f64> = xs.iter().rev().map(|x| 1.0 - x).collect();
            for (end, xs, ws, y) in [
                ("start", xs.clone(), ws.clone(), y.clone()),
                ("finish", turned, back(&ws), back(&y)),
            ] {
                let xs: Vec<f64> = xs.iter().map(|x| long * x).collect();
                let (wall, axis) = weighted_wall(&xs, [&ws, &ws], &y);
                let got = beside_along(&wall, &floor, crate::FaceSense::ALONG, true, &axis);
                assert!(
                    matches!(
                        got,
                        WedgeVerdict::Mixed(MixedStations::Fold { .. })
                            | WedgeVerdict::Lamina
                            | WedgeVerdict::InBand(_)
                    ),
                    "{name}, at the {end}: {got:?}"
                );
            }
        }
    }

    /// **What the wall's next row weighs hides no wall that lies the wrong way
    /// beside its edge**: one folded back by a quarter, over a stretch at the start
    /// where the next row weighs a few ε. At either end.
    #[test]
    fn a_wall_whose_next_row_is_light_and_turns_over_is_no_seam() {
        let floor = plane(Vec3::unit_z());
        let eps = band().zero();
        let third = 1.0 / 3.0;
        let cubic = [0.0, third, 2.0 * third, 1.0];
        let falling = cubic.map(|x| 4.0 * eps * (1.0 / (4.0 * eps)).powf(0.5 * x));
        for (xs, next, side) in [
            (&cubic[..], &falling[..], &cubic.map(|x| x - 0.25)[..]),
            (
                &[0.0, 0.5, 1.0],
                &[3.0 * eps, 100.0 * eps, 100.0 * eps],
                &[-0.25, 1.0, 1.0],
            ),
        ] {
            let back = |of: &[f64]| -> Vec<f64> { of.iter().rev().copied().collect() };
            for (next, side) in [(next.to_vec(), side.to_vec()), (back(next), back(side))] {
                let (wall, axis) = weighted_wall(xs, [&vec![1.0; xs.len()], &next], &side);
                let got = beside_along(&wall, &floor, crate::FaceSense::ALONG, true, &axis);
                // A station where the wall leaves by less than the band of its own
                // derivative refuses as well; `Span` alone would stand.
                let refused = match got {
                    WedgeVerdict::Mixed(MixedStations::Fold { .. }) | WedgeVerdict::Lamina => true,
                    WedgeVerdict::InBand(cause) => cause.rung() != WedgeRung::Span,
                    _ => false,
                };
                assert!(refused, "{next:?}, {side:?}: {got:?}");
            }
        }
    }

    /// **A wall is folded beside an end only where it lies the wrong way past the
    /// band**: with the zero at the end divided out, what is left may
    /// turn where the wall itself does not, or not past the band. Such an edge is
    /// undecided, and neither a fold nor a seam.
    #[test]
    fn a_turn_within_the_band_beside_an_edges_end_is_no_fold() {
        let floor = plane(Vec3::unit_z());
        let seam = a_seam();
        let (eps, past) = (band().zero(), band().escalate() / band().zero());
        // `c + s·x(x − 2m)`, deepest `c − s·m²` at `x = m`.
        let dips = |c: f64, depth: f64| {
            // Before the first station, and many of the reading's pieces wide.
            let m = 0.01;
            let s = (c + depth) / (m * m);
            [c, c - s * m, c + s * (1.0 - 2.0 * m)]
        };
        // A fold no wider than one of the reading's least pieces, or two.
        let narrow = |m: f64| [0.0, -50.0 * m / eps, 100.0 * (1.0 - m) / eps];
        let to = |tail: [f64; 3]| [tail[0], tail[1], tail[2], 0.3 / eps, 0.6 / eps];
        for (side, folds) in [
            (&to([0.5, -5.0, 0.0])[..], false),
            (&to([0.0, -3.0, 0.0]), false),
            (&dips(0.0, 0.9 * past), false),
            (&dips(0.5, 0.9 * past), false),
            (&dips(0.0, 1.2 * past), true),
            (&dips(0.5, 1.2 * past), true),
            (&narrow(1e-3), true),
            (&narrow(1.5e-3), true),
            (&narrow(1.9e-3), true),
        ] {
            let at_start: Vec<f64> = side.iter().map(|c| c * eps).collect();
            let at_finish = at_start.iter().rev().copied().collect();
            for side in [at_start, at_finish] {
                // Asked of the whole edge alone: a station may refuse a wall this
                // close to its edge first.
                let got = pairing(
                    &turning_wall(&side, 0.0),
                    &floor,
                    crate::FaceSense::ALONG,
                    seam,
                );
                let right = match got {
                    Err(WedgeRefusal::Mixed(MixedStations::Fold { .. })) => folds,
                    Err(WedgeRefusal::InBand(cause)) => !folds && cause.rung() == WedgeRung::Span,
                    _ => false,
                };
                assert!(right, "{side:?}, folds {folds}: {got:?}");
            }
        }
    }

    /// **What a wall's weights are all multiplied by is no part of the answer**: it
    /// moves no point. A wall flush with the floor keeps its seam and one square to
    /// it its crease, one folded back over the floor is refused, and one whose next row
    /// lies some ε from the edge gains no class.
    #[test]
    fn a_wall_reads_alike_at_every_scale_of_its_weights() {
        let (floor, upright) = (plane(Vec3::unit_z()), plane(Vec3::unit_y()));
        let near = 4.0 * band().zero();
        let xs = [0.0, 1.0];
        let read = |y: [f64; 2], other: &Surface<f64>, scale: f64| {
            let (wall, axis) = weighted_wall(&xs, [&[scale; 2]; 2], &y);
            let senses = [crate::FaceSense::ALONG, crate::FaceSense::AGAINST];
            senses.map(|sense| beside_along(&wall, other, sense, true, &axis))
        };
        for scale in [1e-6, 1e-4, 1e-2, 0.1, 1.0, 1e2, 1e4, 1e6] {
            let flush = read([0.3; 2], &floor, scale);
            let seams = |got: &WedgeVerdict| matches!(got, WedgeVerdict::Seam { .. });
            assert!(flush.iter().any(seams), "scale {scale}: {flush:?}");
            let square = read([0.3; 2], &upright, scale);
            let creases = |got: &WedgeVerdict| matches!(got, WedgeVerdict::Crease { .. });
            assert!(square.iter().all(creases), "scale {scale}: {square:?}");
            let folded = read([-0.03, 0.97], &floor, scale);
            let folds =
                |got: &WedgeVerdict| matches!(got, WedgeVerdict::Mixed(MixedStations::Fold { .. }));
            assert!(folded.iter().any(folds), "scale {scale}: {folded:?}");
            let close = read([near; 2], &upright, scale);
            let open = |got: &WedgeVerdict| matches!(got, WedgeVerdict::InBand(_));
            assert!(close.iter().all(open), "scale {scale}: {close:?}");
        }
    }

    /// **The way the faces leave is bounded from below**: a wall whose slope
    /// dips to 0.225 of its greatest between the ends keeps its seam, in one knot
    /// span and in the first of two.
    #[test]
    fn a_wall_that_dips_toward_its_edge_keeps_its_seam() {
        use geom_core::spline::KnotVector;
        let floor = plane(Vec3::unit_z());
        let two_spans = |side: [f64; 5]| {
            let control = side
                .iter()
                .enumerate()
                .flat_map(|(i, &y)| {
                    let x = i as f64 / 4.0;
                    [Point3::new(x, 0.0, 0.0), Point3::new(x + 1.0, y, 0.0)]
                })
                .collect();
            let along = vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0];
            let along = KnotVector::clamped(along, 2).unwrap();
            let across = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let chart = geom::NurbsSurface::new(along, across, control, vec![1.0; 10]).unwrap();
            Surface::Nurbs(std::sync::Arc::new(chart))
        };
        for wall in [
            turning_wall(&[-1.0, 0.55, -1.0], 0.0),
            two_spans([-1.0, 0.55, -1.0, -1.0, -1.0]),
        ] {
            let senses = [crate::FaceSense::ALONG, crate::FaceSense::AGAINST];
            let got = senses.map(|sense| beside(&wall, &floor, sense, true));
            assert!(
                got.iter()
                    .any(|got| matches!(got, WedgeVerdict::Seam { .. }))
                    && got.iter().any(|got| matches!(got, WedgeVerdict::Lamina)),
                "{got:?}"
            );
        }
    }

    /// **A wall with a fold in each of very many spans is undecided**: halving
    /// them all is past what the reading spends, so no turn is looked for in any.
    #[test]
    fn a_wall_that_folds_in_each_of_many_spans_is_undecided() {
        use geom_core::spline::KnotVector;
        let floor = plane(Vec3::unit_z());
        for (spans, spent) in [(48, false), (128, true)] {
            let count = 2 * spans + 1;
            let inner = (1..spans).flat_map(|j| [j as f64 / spans as f64; 2]);
            let knots = [0.0; 3].into_iter().chain(inner).chain([1.0; 3]).collect();
            let control = (0..count)
                .flat_map(|i| {
                    let x = i as f64 / (count - 1) as f64;
                    let y = if i % 2 == 0 { 1.0 } else { -1.3 };
                    [Point3::new(x, 0.0, 0.0), Point3::new(x + 1.0, y, 0.0)]
                })
                .collect();
            let along = KnotVector::clamped(knots, 2).unwrap();
            let across = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let weights = vec![1.0; 2 * count];
            let chart = geom::NurbsSurface::new(along, across, control, weights).unwrap();
            let wall = Surface::Nurbs(std::sync::Arc::new(chart));
            let got = beside(&wall, &floor, crate::FaceSense::ALONG, true);
            let right = match got {
                WedgeVerdict::Mixed(MixedStations::Fold { .. }) => !spent,
                WedgeVerdict::InBand(cause) => spent && cause.rung() == WedgeRung::Span,
                _ => false,
            };
            assert!(right, "{spans} spans: {got:?}");
        }
    }

    /// **A cusp whose wall turns over is refused as well**: a wall folded back
    /// over the floor that opens from it as a parabola, and past `x = 0.97` goes on
    /// across the edge.
    #[test]
    fn a_wall_that_turns_over_along_a_cusp_is_refused() {
        use geom_core::spline::KnotVector;
        let floor = plane(Vec3::unit_z());
        let read = |side: [f64; 2], sense| {
            let control = [0.0, 1.0]
                .into_iter()
                .zip(side)
                .flat_map(|(x, y)| {
                    let at = |s: f64, z: f64| Point3::new(x + s, s * y, z);
                    [at(0.0, 0.0), at(0.5, 0.0), at(1.0, 0.5)]
                })
                .collect();
            let clamped = |count: usize| {
                let knots = [0.0, 1.0].map(|end| core::iter::repeat_n(end, count));
                KnotVector::clamped(knots.into_iter().flatten().collect(), count - 1).unwrap()
            };
            let chart =
                geom::NurbsSurface::new(clamped(2), clamped(3), control, vec![1.0; 6]).unwrap();
            let wall = Surface::Nurbs(std::sync::Arc::new(chart));
            beside(&wall, &floor, sense, true)
        };
        let senses = [crate::FaceSense::ALONG, crate::FaceSense::AGAINST];
        let straight = senses.map(|sense| read([1.0, 1.0], sense));
        assert!(
            straight
                .iter()
                .any(|got| matches!(got, WedgeVerdict::End { .. })),
            "one is a cusp: {straight:?}"
        );
        for sense in senses {
            let got = read([0.97, -0.03], sense);
            assert!(
                matches!(got, WedgeVerdict::Mixed(MixedStations::Fold { .. })),
                "{sense:?}: {got:?}"
            );
        }
    }

    /// The verdict of a wall that runs on from the floor.
    fn a_seam() -> WedgeVerdict {
        let (wall, floor) = (turning_wall(&[1.0, 1.0], 0.0), plane(Vec3::unit_z()));
        [crate::FaceSense::ALONG, crate::FaceSense::AGAINST]
            .map(|sense| beside(&wall, &floor, sense, true))
            .into_iter()
            .find(|got| matches!(got, WedgeVerdict::Seam { .. }))
            .expect("the wall runs on from the floor on one of its sides")
    }

    /// What the whole edge along the x axis from 0 to 1, between `wall` and
    /// `floor` facing `sense`, says to stations that read `verdict`.
    fn pairing(
        wall: &Surface<f64>,
        floor: &Surface<f64>,
        sense: crate::FaceSense,
        verdict: WedgeVerdict,
    ) -> Result<(), WedgeRefusal> {
        let image = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        let axis = line(0.0, 1.0);
        let (wall, floor) = (face(wall, crate::FaceSense::ALONG), face(floor, sense));
        WedgeWalk::along_edge(wall, floor, &axis, 0.0, 1.0)
            .on_rows(Some(image), None)
            .bounded_by(Some(crate::NurbsLane::<f64>::certified()))
            .pairing_holds(
                verdict,
                crate::ReachBounds::exact(fixture_lever(1.0)),
                band(),
            )
    }

    /// **Stations that read the other way than the whole edge does are not
    /// believed**: the walk's verdict turned round, over a wall that leaves its
    /// edge one way all along.
    #[test]
    fn stations_that_the_whole_edge_contradicts_are_undecided() {
        let (wall, floor) = (turning_wall(&[1.0, 1.0], 0.0), plane(Vec3::unit_z()));
        let senses = [crate::FaceSense::ALONG, crate::FaceSense::AGAINST];
        let answers = senses.map(|sense| pairing(&wall, &floor, sense, a_seam()));
        assert!(
            answers.iter().any(Result::is_ok)
                && answers.iter().any(|got| matches!(
                    got,
                    Err(WedgeRefusal::InBand(cause)) if cause.rung() == WedgeRung::Span
                )),
            "{answers:?}"
        );
    }

    /// **How slowly the walls leave the edge is no part of the answer**: two that
    /// leave it at a ten-thousandth of its own speed keep their seam.
    #[test]
    fn two_walls_that_leave_their_edge_slowly_keep_their_seam() {
        let [wall, other] = [1e-4, -1e-4].map(|y| turning_wall(&[y, y], 0.0));
        let got = beside(&wall, &other, crate::FaceSense::AGAINST, true);
        assert!(matches!(got, WedgeVerdict::Seam { .. }), "{got:?}");
    }

    /// **A wall of many knot spans that turns over within one of them is no
    /// seam**, and with no turn it is one: more spans than the reading halves
    /// pieces in all.
    #[test]
    fn a_wall_of_many_spans_that_turns_over_in_one_is_no_seam() {
        use geom_core::spline::KnotVector;
        let floor = plane(Vec3::unit_z());
        let spans = 600;
        let at = |i: usize| (i as f64 - 2.0).clamp(0.0, spans as f64) / spans as f64;
        let knots: Vec<f64> = (0..spans + 5).map(at).collect();
        let along = KnotVector::clamped(knots, 2).unwrap();
        let places: Vec<f64> = along.greville_abscissae().collect();
        // The one low control value reads `(1 + 3·low)/4` in the middle of its
        // span, 0.44 of the way along.
        for (low, folds) in [(-0.2, false), (-0.4, true)] {
            let control = (0..spans + 2)
                .flat_map(|i| {
                    let x = places[i];
                    let y = if i == 265 { low } else { 1.0 };
                    [Point3::new(x, 0.0, 0.0), Point3::new(x + 1.0, y, 0.0)]
                })
                .collect();
            let across = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let weights = vec![1.0; 2 * (spans + 2)];
            let chart = geom::NurbsSurface::new(along.clone(), across, control, weights).unwrap();
            let wall = Surface::Nurbs(std::sync::Arc::new(chart));
            let got = beside(&wall, &floor, crate::FaceSense::ALONG, true);
            let right = match got {
                WedgeVerdict::Seam { .. } => !folds,
                WedgeVerdict::Mixed(MixedStations::Fold { .. }) => folds,
                _ => false,
            };
            assert!(right, "low {low}: {got:?}");
        }
    }

    /// **A wall that comes within ε of its edge between two stations and turns
    /// back out is undecided**: which side of the edge it is on there is no
    /// question that its direction answers.
    #[test]
    fn a_wall_that_comes_within_the_band_of_its_edge_is_undecided() {
        let floor = plane(Vec3::unit_z());
        // `(x − 7/16)²` and a clearance, least on a boundary of halved pieces.
        let read = |clear: f64| {
            let least = 7.0 / 16.0;
            let side = [least * least, least * (least - 1.0), (1.0 - least).powi(2)];
            let wall = turning_wall(&side.map(|c| c + clear), 0.0);
            beside(&wall, &floor, crate::FaceSense::ALONG, true)
        };
        let got = read(0.3 * band().zero());
        assert!(
            matches!(got, WedgeVerdict::InBand(cause) if cause.rung() == WedgeRung::Span),
            "{got:?}"
        );
        let clear = read(1e3 * band().zero());
        assert!(matches!(clear, WedgeVerdict::Seam { .. }), "{clear:?}");
    }

    /// **A wall that turns over nearer the edge's end than the reading's least
    /// piece is undecided**, and no seam: the last ten-thousandth of the edge.
    #[test]
    fn a_wall_that_turns_over_beside_its_edges_end_is_undecided() {
        let floor = plane(Vec3::unit_z());
        let wall = turning_wall(&[0.9999, -0.0001], 0.0);
        let got = beside(&wall, &floor, crate::FaceSense::ALONG, true);
        assert!(
            matches!(got, WedgeVerdict::InBand(cause) if cause.rung() == WedgeRung::Span),
            "{got:?}"
        );
    }

    /// **A wall that comes to a point at its edge's end keeps its seam**: how
    /// far it leaves the edge falls to nothing at the vertex, once or twice
    /// over, at either end or at both.
    #[test]
    fn a_wall_that_comes_to_a_point_at_its_edges_end_keeps_its_seam() {
        let floor = plane(Vec3::unit_z());
        for side in [
            &[1.0, 1.0][..],
            &[1.0, 0.0],
            &[0.0, 1.0],
            &[1.0, 0.0, 0.0],
            &[0.0, 0.0, 1.0],
            &[0.0, 1.0, 0.0],
            &[0.0, 0.0, 1.0, 0.0, 0.0],
        ] {
            for first in [true, false] {
                let wall = turning_wall(side, 0.0);
                let got = beside(&wall, &floor, crate::FaceSense::ALONG, first);
                assert!(
                    matches!(got, WedgeVerdict::Seam { .. }),
                    "{side:?}: {got:?}"
                );
            }
        }
    }

    /// What the stations read, and what the whole edge does, of a wall
    /// beside the floor `z = 0` along the x axis, over a run of 0.1.
    fn beside_the_floor(wall: &Surface<f64>) -> (WedgeVerdict, WedgeVerdict) {
        read_beside_the_floor(wall, true)
    }

    /// [`beside_the_floor`], on an image the contact reader may read the row
    /// along (`held`) or on one it does not, where the turn bound is all
    /// that carries a class.
    fn read_beside_the_floor(wall: &Surface<f64>, held: bool) -> (WedgeVerdict, WedgeVerdict) {
        let floor = plane(Vec3::unit_z());
        let axis = line(0.0, 1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(0.1));
        let row = crate::Pcurve::iso_row(0.0, (-1.0, 1.0), (-1.0, 1.0));
        let walk = WedgeWalk::along_edge(
            face(wall, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::ALONG),
            &axis,
            -1.0,
            1.0,
        );
        let walk = if held {
            walk.on_rows(Some(row), None)
        } else {
            walk.on_charts(Some(SideImage::derived(row)), None)
        }
        .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
        let stations = read_stations(&walk, reach, band()).expect("every station read");
        let (check, bend) = (Role::Check, BendInBand::SeamStands);
        (
            station_fold(
                &walk,
                class_pass(stations.iter().copied(), reach, band()),
                None,
                reach,
                band(),
                check,
                bend,
            ),
            edge_wedge_over(&walk, reach, band()),
        )
    }

    /// **How a crease's faces stand where its edge ends**
    /// ([`WedgeWalk::stands_at`]). A wall over the floor's x axis leans up
    /// from it at `x = 0` and leaves the edge by `step` at its far end: level
    /// on its own side it lies flat there, level on the other side it is
    /// folded, and at no step it pinches. At a step in the band none of the
    /// three is told. So it is with the edge turned round, at its start. Two
    /// analytic faces are read by their own normals, here a sphere and a
    /// cylinder that touch inside it.
    #[test]
    fn a_creases_faces_lie_flat_fold_or_pinch_at_its_end() {
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        // The wall leaves the edge by `at[0]` at its start and `at[1]` at its
        // finish.
        let wall = |at: [[f64; 3]; 2]| {
            let control = [0.0, 1.0]
                .into_iter()
                .zip(at)
                .flat_map(|(x, [dx, dy, dz])| {
                    [Point3::new(x, 0.0, 0.0), Point3::new(x + dx, dy, dz)]
                });
            let knots = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1);
            let chart = geom::NurbsSurface::new(
                knots().unwrap(),
                knots().unwrap(),
                control.collect(),
                vec![1.0; 4],
            );
            Surface::Nurbs(std::sync::Arc::new(chart.unwrap()))
        };
        let (floor, axis) = (plane(Vec3::unit_z()), line(0.0, 1.0));
        let beside = |wall: &Surface<f64>, ask: &dyn Fn(&WedgeWalk<'_, f64>)| {
            let row = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
            let walk = WedgeWalk::along_edge(
                face(wall, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::ALONG),
                &axis,
                0.0,
                1.0,
            );
            ask(&walk.on_rows(Some(row), None));
        };
        let leans = [0.0, 1.0, 1.0];
        let read = |step: [f64; 3]| {
            let got = core::cell::RefCell::new(Vec::new());
            for (at, end) in [
                ([leans, step], EdgeEnd::Finish),
                ([step, leans], EdgeEnd::Start),
            ] {
                beside(&wall(at), &|walk| {
                    let stands = walk.stands_at(end, reach, band());
                    got.borrow_mut().push(stands.expect("a row of the wall"));
                });
            }
            let got = got.into_inner();
            assert_eq!(got[0].is_ok(), got[1].is_ok(), "{step:?}: {got:?}");
            got[0].inspect(|&kind| {
                assert_eq!(got[1], Ok(kind), "{step:?}: the same at the start");
            })
        };
        for (step, kind) in [
            ([0.0, 1.0, 0.0], ChangeKind::Flat),
            ([0.0, -1.0, 0.0], ChangeKind::Fold),
            ([0.0; 3], ChangeKind::Pinch),
        ] {
            assert_eq!(read(step), Ok(kind), "{step:?}");
        }
        let near = read([0.0, 3.0 * band().zero(), 0.0]);
        assert!(near.is_err(), "a step in the band: {near:?}");

        // A plain crease turns one way beside both its ends, though one piece
        // decides it from the one to the other.
        beside(&wall([leans, leans]), &|walk| {
            let turns =
                [EdgeEnd::Start, EdgeEnd::Finish].map(|end| walk.turn_beside(end, reach, band()));
            assert!(turns[0].is_some() && turns[0] == turns[1], "{turns:?}");
        });

        let frame =
            |x: f64| geom::Frame::new(Point3::new(x, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
        let radius = |r: f64| geom::Radius::fixture(r, geom_core::Tol::witness());
        let sphere = Surface::Sphere {
            frame: frame(0.0),
            radius: radius(2.0),
        };
        let cylinder = Surface::Cylinder {
            frame: frame(1.0),
            radius: radius(1.0),
        };
        let touch = geom::Curve3::line(
            Point3::new(2.0, 0.0, 0.0),
            geom::stated_direction(Vec3::new(0.0, 1.0, 1.0).normalize()),
        );
        for (sense, kind) in [
            (crate::FaceSense::ALONG, ChangeKind::Flat),
            (crate::FaceSense::AGAINST, ChangeKind::Fold),
        ] {
            let walk = WedgeWalk::along_edge(
                face(&sphere, crate::FaceSense::ALONG),
                face(&cylinder, sense),
                &touch,
                0.0,
                1.0,
            );
            let got = walk.stands_at(EdgeEnd::Start, reach, band());
            assert_eq!(got, Some(Ok(kind)), "{sense:?}");
        }
    }

    /// **A flat wall lies flat however short its chart's first knot span
    /// is**: a net row a third of ε from the edge, whose span is as short, is
    /// a chart as steep there as any other, with a normal as sound. Red, a
    /// pinch, where the row's own distance is read.
    #[test]
    fn a_wall_with_a_short_first_span_lies_flat() {
        let floor = plane(Vec3::unit_z());
        let axis = line(0.0, 1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        for degree in [1, 3] {
            for spans in [0.3, 3.0, 30.0] {
                let wall = wall_off_its_edge(degree, spans * band().zero(), &[0.0, 0.0], 0.0);
                let row = crate::Pcurve::iso_row(0.0, (-1.0, 1.0), (-1.0, 1.0));
                let walk = WedgeWalk::along_edge(
                    face(&wall, crate::FaceSense::ALONG),
                    face(&floor, crate::FaceSense::ALONG),
                    &axis,
                    -1.0,
                    1.0,
                )
                .on_rows(Some(row), None);
                for end in [EdgeEnd::Start, EdgeEnd::Finish] {
                    let stands = walk.stands_at(end, reach, band());
                    assert_eq!(
                        stands,
                        Some(Ok(ChangeKind::Flat)),
                        "degree {degree}, a span of {spans} eps, {end:?}"
                    );
                }
            }
        }
    }

    /// **A flat wall lies flat whatever its weights are scaled by**: its rate
    /// across the edge is over its own row's weight squared. Red at a scale of
    /// 1e6, a pinch, where it is over the square of the two rows' product.
    #[test]
    fn a_wall_lies_flat_at_any_scale_of_its_weights() {
        let floor = plane(Vec3::unit_z());
        let axis = line(0.0, 1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let knots = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1);
        for scale in [1e-6, 1.0, 1e6] {
            let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];
            let chart = geom::NurbsSurface::new(
                knots().unwrap(),
                knots().unwrap(),
                control.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
                vec![scale; 4],
            );
            let wall = Surface::Nurbs(std::sync::Arc::new(chart.unwrap()));
            let row = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
            let walk = WedgeWalk::along_edge(
                face(&wall, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::ALONG),
                &axis,
                0.0,
                1.0,
            )
            .on_rows(Some(row), None);
            for end in [EdgeEnd::Start, EdgeEnd::Finish] {
                let stands = walk.stands_at(end, reach, band());
                assert_eq!(stands, Some(Ok(ChangeKind::Flat)), "{scale:e}, {end:?}");
            }
        }
    }

    /// **Each turn of an edge has its own answer**
    /// ([`WedgeWalk::each_change`]). A wall leans up from the floor, down past
    /// its middle and up again, and is level at a quarter and at three
    /// quarters of the way: 3 ε wide at the first, which nothing decides, and
    /// a metre wide on the floor's own side at the second, a fold. The one
    /// answer of [`WedgeWalk::changes`] is the first one's.
    #[test]
    fn a_fold_is_told_beside_a_turn_that_is_not_decided() {
        let near = 6.0 * band().zero();
        let steps = [[near, 1.0], [0.0, -1.0], [-2.0, 1.0]];
        on_the_floor(&steps, &|walk| {
            let reach = crate::ReachBounds::exact(fixture_lever(1.0));
            let each = walk.each_change(reach, band()).expect("a row of the wall");
            let kinds: Vec<_> = each
                .expect("it is read")
                .into_iter()
                .map(|change| change.map(|c| c.kind).map_err(|e| e.rung()))
                .collect();
            assert_eq!(kinds, [Err(WedgeRung::Normal), Ok(ChangeKind::Fold)]);
            let one = walk.changes(reach, band()).expect("a row of the wall");
            assert_eq!(
                one.map(|_| ()).map_err(|e| e.rung()),
                Err(WedgeRung::Normal)
            );
        });
    }

    /// **So has a fold beside a stretch that may hide turns.** A wall has no
    /// width over a stretch of the edge, so nothing says which way it leans
    /// there; past the stretch it folds. Where the stretch starts the edge,
    /// no side is told beside that end.
    #[test]
    fn a_fold_is_told_beside_a_stretch_that_is_not() {
        let fold = [[0.0, -1.0], [-2.0, 1.0]];
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        for (before, beside) in [
            (&[[0.0, -1.0], [0.0; 2], [0.0; 2]][..], true),
            (&[[0.0, 1.0], [0.0; 2], [0.0; 2]], true),
            (&[[0.0; 2]; 2], false),
        ] {
            on_the_floor(&[before, &fold].concat(), &|walk| {
                let each = walk.each_change(reach, band()).expect("a row of the wall");
                let kinds: Vec<_> = (each.expect("it is read").into_iter())
                    .map(|change| change.map(|c| c.kind).map_err(|e| e.rung()))
                    .collect();
                let want = [Err(WedgeRung::Span), Ok(ChangeKind::Fold)];
                assert_eq!(kinds, want, "{before:?}");
                let start = walk.turn_beside(EdgeEnd::Start, reach, band());
                assert_eq!(start.is_some(), beside, "{before:?}: {start:?}");
            });
        }
    }

    /// Asks a walk along the floor's x axis from 0 to 1, between it and a
    /// wall that leaves it by `steps`, each a `[y, z]`, at even places, and
    /// in straight lines between them.
    fn on_the_floor(steps: &[[f64; 2]], ask: &dyn Fn(&WedgeWalk<'_, f64>)) {
        let places: Vec<f64> = (0..steps.len())
            .map(|k| k as f64 / (steps.len() - 1) as f64)
            .collect();
        let control = steps
            .iter()
            .zip(&places)
            .flat_map(|(&[y, z], &x)| [Point3::new(x, 0.0, 0.0), Point3::new(x, y, z)])
            .collect();
        let knots = |k: Vec<f64>| geom_core::spline::KnotVector::clamped(k, 1).unwrap();
        let along = [&[0.0], &places[..], &[1.0]].concat();
        let chart = geom::NurbsSurface::new(
            knots(along),
            knots(vec![0.0, 0.0, 1.0, 1.0]),
            control,
            vec![1.0; 2 * steps.len()],
        );
        let wall = Surface::Nurbs(std::sync::Arc::new(chart.unwrap()));
        let (floor, axis) = (plane(Vec3::unit_z()), line(0.0, 1.0));
        let row = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        let walk = WedgeWalk::along_edge(
            face(&wall, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::ALONG),
            &axis,
            0.0,
            1.0,
        );
        ask(&walk.on_rows(Some(row), None));
    }

    /// **A wall whose first row alone strays by less than ε reads a crease
    /// where it bends across**, at the stations and over the whole edge: it
    /// leaves the edge at `p·δ/h`, `p` its degree and `h` its first span, a
    /// true angle, levered over the whole reach though the wall bends back
    /// within `h` and parts from the floor by less than the band. So the
    /// class is wrong, and pinned as it reads
    /// (`work/restfront/a-curved-wall-whose-first-row-strays-by-less-than-eps-reads-a-crease.md`).
    /// A wall of degree 1 across reads the crease at its stations and no
    /// class over the edge.
    #[test]
    fn a_stray_first_row_reads_a_crease() {
        let stray = 0.9 * band().zero();
        for p in [2_u8, 3] {
            let wall = wall_off_its_edge(usize::from(p), 1e-3, &[stray, stray], 0.0);
            let slope = f64::from(p) * stray / 1e-3;
            let (stations, whole) = beside_the_floor(&wall);
            for (what, read) in [("the stations", stations), ("the whole edge", whole)] {
                let WedgeVerdict::Crease { margin, .. } = read else {
                    panic!("degree {p}: {what} read {read:?}")
                };
                let geom_core::ErrorTextReading::Value(margin) =
                    margin.diagnostic_f64_for_error_text()
                else {
                    panic!("degree {p}: {what} read {margin:?}")
                };
                // The sine of the slope over the reach, a tenth of a metre.
                let sine = slope / slope.hypot(1.0);
                assert!(
                    (margin / (0.1 * sine) - 1.0).abs() < 1e-9,
                    "degree {p}: {what} read {margin:e}"
                );
            }
        }
        let wall = wall_off_its_edge(1, 1e-3, &[stray, stray], 0.0);
        let (stations, whole) = beside_the_floor(&wall);
        assert!(crease(stations).is_some(), "{stations:?}");
        assert!(matches!(whole, WedgeVerdict::InBand(_)), "{whole:?}");
    }

    /// **A row that ripples along the edge within the band turns no wall**,
    /// whether its lines across leave the edge square or at 45°: up and down
    /// by 0.4 of the band every centimetre, it is a seam at every station.
    /// Red (a crease, or a station in band) where a station reads the
    /// chart's own normal, which the ripple tilts along the edge, and at 45°
    /// about it.
    #[test]
    fn a_row_rippling_along_the_edge_is_a_seam_to_every_station() {
        let e = band().zero();
        let ripple: Vec<f64> = (0..200)
            .map(|i| if i % 2 == 0 { 0.4 * e } else { -0.4 * e })
            .collect();
        for skew in [0.0, 1.0] {
            let wall = wall_off_its_edge(1, 0.5, &ripple, skew);
            let (stations, whole) = beside_the_floor(&wall);
            assert!(
                matches!(stations, WedgeVerdict::Seam { .. }),
                "skew {skew}: {stations:?}"
            );
            assert!(
                !matches!(whole, WedgeVerdict::Crease { .. } | WedgeVerdict::Mixed(_)),
                "skew {skew}: {whole:?}"
            );
        }
    }

    /// A degree-one wall over `x ∈ [0, xs.last()]`, its row at the heights
    /// `z` and its lines across level but for `lean`, `skew` along the edge.
    fn level_wall(xs: &[f64], z: &[f64], skew: f64, lean: f64) -> Surface<f64> {
        let clamped = |v: &[f64]| {
            let ends = [v[0], v[v.len() - 1]];
            let k = [&ends[..1], v, &ends[1..]].concat();
            geom_core::spline::KnotVector::clamped(k, 1).unwrap()
        };
        let control = xs
            .iter()
            .zip(z)
            .flat_map(|(&x, &z)| [Point3::new(x, 0.0, z), Point3::new(x + skew, 1.0, z + lean)])
            .collect();
        let chart = geom::NurbsSurface::new(
            clamped(xs),
            clamped(&[0.0, 1.0]),
            control,
            vec![1.0; 2 * xs.len()],
        );
        Surface::Nurbs(std::sync::Arc::new(chart.unwrap()))
    }

    /// **An edge that itself strays off the plane beside it, within the band,
    /// turns the plane by nothing**: the edge is a spline wall's own row,
    /// rippling by 0.4 of the band about the plane, the wall's lines across
    /// level. Red where the plane's normal is not taken square to the edge.
    #[test]
    fn an_edge_that_ripples_about_a_plane_is_a_seam_to_every_station() {
        let e = band().zero();
        for step in [1e-2, 1e3 * e] {
            let xs: Vec<f64> = (0..41).map(|i| f64::from(i) * step).collect();
            let z: Vec<f64> = (0..41)
                .map(|i| if i % 2 == 0 { 0.4 * e } else { -0.4 * e })
                .collect();
            let wall = level_wall(&xs, &z, 0.0, 0.0);
            let row = xs.iter().zip(&z).map(|(&x, &z)| Point3::new(x, 0.0, z));
            let len = 40.0 * step;
            let knots = [&[0.0], &xs[..], &[len]].concat();
            let knots = geom_core::spline::KnotVector::clamped(knots, 1).unwrap();
            let edge = geom::NurbsCurve3::new(knots, row.collect(), vec![1.0; 41]).unwrap();
            let edge = geom::Curve3::Nurbs(std::sync::Arc::new(edge));
            let floor = plane(Vec3::unit_z());
            let walk = WedgeWalk::along_edge(
                face(&wall, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::ALONG),
                &edge,
                0.0,
                len,
            )
            .on_rows(
                Some(crate::Pcurve::iso_row(0.0, (0.0, len), (0.0, len))),
                None,
            );
            let reach = crate::ReachBounds::exact(fixture_lever(0.1));
            let stations = read_stations(&walk, reach, band()).unwrap();
            let (check, bend) = (Role::Check, BendInBand::SeamStands);
            let read = station_fold(
                &walk,
                class_pass(stations.iter().copied(), reach, band()),
                None,
                reach,
                band(),
                check,
                bend,
            );
            assert!(
                matches!(read, WedgeVerdict::Seam { .. }),
                "step {step:e}: {read:?}"
            );
        }
    }

    /// A wall whose row ripples by 0.4 of the band about the x axis every
    /// `step`, its lines across at 45° to it, over `[0, 40·step]`.
    fn rippling_wall(step: f64) -> Surface<f64> {
        let e = band().zero();
        let xs: Vec<f64> = (0..41).map(|i| f64::from(i) * step).collect();
        let z: Vec<f64> = (0..41)
            .map(|i| if i % 2 == 0 { 0.4 * e } else { -0.4 * e })
            .collect();
        level_wall(&xs, &z, 1.0, 0.0)
    }

    /// **A seam between two spline walls, and a shared row's stations, read
    /// the angle about the edge**: a wall whose copy ripples beside a flat
    /// one, which the edge's own direction reads as a touch and the stored
    /// normal as a lean past the band (as the same seam is read with no
    /// row stated).
    #[test]
    fn a_seam_and_a_shared_rows_stations_read_about_the_edge() {
        let step = 1e3 * band().zero();
        let len = 40.0 * step;
        let (flat, rippling) = (
            level_wall(&[0.0, len], &[0.0; 2], 1.0, 0.0),
            rippling_wall(step),
        );
        let (Surface::Nurbs(a), Surface::Nurbs(b)) = (&flat, &rippling) else {
            unreachable!("both are splines")
        };
        let image = crate::Pcurve::iso_row(0.0, (0.0, len), (0.0, len));
        let axis = line(0.0, 1.0);
        let extent = fixture_lever(0.1);
        let t = 0.3 * step;
        let station = Station::on(&axis, t);
        let seam = |stated: bool| {
            let side = |chart| crate::SeamFace::Spline {
                chart,
                uv: (t, 0.0),
                allowance: None,
                row: crate::EdgeOnRow::at(&image, &axis, t).filter(|_| stated),
            };
            let lane = Some(crate::NurbsLane::<f64>::certified());
            let reach = crate::ReachBounds::exact(extent);
            crate::classify_seam(
                [side(a), side(b)],
                station.point(),
                Some(station.tangent()),
                reach,
                lane,
                band(),
            )
        };
        assert_eq!(seam(true), Ok(crate::DihedralClass::Smooth));
        assert_ne!(seam(false), Ok(crate::DihedralClass::Smooth));
        let read = crate::edge_nurbs::row_transversality(
            &axis,
            (0.0, len),
            (a, &image),
            (b, &image),
            extent,
            band(),
        );
        assert!(read.is_err(), "the stations read a crossing");
    }

    /// **The turn bound carries no crease of the sign its stations do not
    /// read**: a wall whose row climbs by 1.8 of the band over a micrometre,
    /// its lines across at 45° and leaning, beside the floor. Its stored
    /// normal reads one sign at either lean and the angle about the edge
    /// two, so at one lean the bound's sign is not the stations', and the
    /// edge is left unread. Red where the bound takes the sine's size.
    #[test]
    fn the_turn_bound_is_held_to_the_stations_sign() {
        let e = band().zero();
        let len = 1e3 * e;
        let floor = plane(Vec3::unit_z());
        let axis = line(0.0, 1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(0.1));
        let mut parted = 0;
        for lean in [-5e-4, 5e-4] {
            let wall = level_wall(&[0.0, len], &[0.9 * e, -0.9 * e], 1.0, lean);
            let image = crate::Pcurve::iso_row(0.0, (0.0, len), (0.0, len));
            let walk = WedgeWalk::along_edge(
                face(&wall, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::ALONG),
                &axis,
                0.0,
                len,
            )
            .on_charts(Some(SideImage::derived(image)), None)
            .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
            let stations = read_stations(&walk, reach, band()).unwrap();
            let (_, station, faces) = &stations[0];
            let read = sine_reading(station, *faces, reach);
            let whole = edge_wedge_over(&walk, reach, band());
            if read.x < 0.0 {
                parted += 1;
                assert!(crease(whole).is_none(), "lean {lean}: {whole:?}");
            }
        }
        assert_eq!(parted, 1, "one lean parts the two signs");
    }

    /// **A span whose station's sine is against the crease's sign spends no
    /// cap**: what a span keeps is never above that sine, so no halving
    /// carries it, and a walk given more would refuse it the same. The wall
    /// is [`the_turn_bound_is_held_to_the_stations_sign`]'s, at the lean
    /// that parts the two signs. Mutant: every bounded turn past the
    /// halvings told as the cap.
    #[test]
    fn a_sine_against_the_stations_sign_is_no_spent_cap() {
        let e = band().zero();
        let len = 1e3 * e;
        let floor = plane(Vec3::unit_z());
        let axis = line(0.0, 1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(0.1));
        let mut parted = 0;
        for lean in [-5e-4, 5e-4] {
            let wall = level_wall(&[0.0, len], &[0.9 * e, -0.9 * e], 1.0, lean);
            let image = crate::Pcurve::iso_row(0.0, (0.0, len), (0.0, len));
            let walk = WedgeWalk::along_edge(
                face(&wall, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::ALONG),
                &axis,
                0.0,
                len,
            )
            .on_charts(Some(SideImage::derived(image)), None)
            .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
            let stations = read_stations(&walk, reach, band()).unwrap();
            let (_, station, faces) = &stations[0];
            if sine_reading(station, *faces, reach).x < 0.0 {
                parted += 1;
                let WedgeVerdict::InBand(stop) = edge_wedge_over(&walk, reach, band()) else {
                    panic!("lean {lean}: the walk decides nothing")
                };
                assert_eq!(stop.ran_out(), None, "lean {lean}: {stop:?}");
            }
        }
        assert_eq!(parted, 1, "one lean parts the two signs");
    }

    /// **A stored sine against the stations' sign carries nothing,
    /// however far the edge is bounded to turn.** A flat wall leaning off the
    /// floor, its lines across at 45°; the edge, a smooth spline within the
    /// band of its row, ripples in step with the stations, so each reads the
    /// ripple's climb and not the wall's lean. The edge's own angle turns
    /// between any two of them. Red where the
    /// sine is taken times `1 − θ²/2` past `θ = √2`, where that is negative.
    #[test]
    fn a_sine_against_the_stations_sign_is_not_carried_by_a_long_turn() {
        let e = band().zero();
        let floor = plane(Vec3::unit_z());
        let reach = crate::ReachBounds::exact(fixture_lever(0.1));
        let (mut wrong, mut against) = (0, 0);
        for waves in [16_u32, 32, 64, 128] {
            for len in [1e3 * e, 1e4 * e, 1e5 * e] {
                // Degree 3, eight spans a wave, over `[0, len]`: no bend at a
                // station, which stands where the ripple crosses its row.
                let spans = waves * 8;
                let at = |i: f64| len * i / f64::from(spans);
                let mut k = vec![0.0; 4];
                k.extend((1..spans).map(|i| at(f64::from(i))));
                k.extend([len; 4]);
                let amp = 0.45 * e;
                let turn = std::f64::consts::TAU * f64::from(waves) / len;
                let knots = geom_core::spline::KnotVector::clamped(k, 3).unwrap();
                let row: Vec<_> = knots
                    .greville_abscissae()
                    .map(|x| Point3::new(x, 0.0, amp * (turn * x).sin()))
                    .collect();
                let count = row.len();
                let edge = geom::NurbsCurve3::new(knots, row, vec![1.0; count]).unwrap();
                let edge = geom::Curve3::Nurbs(std::sync::Arc::new(edge));
                let climb = amp * turn;
                for part in [-0.3, 0.3] {
                    let wall = level_wall(&[0.0, len], &[0.0; 2], 1.0, climb * part);
                    let image = crate::Pcurve::iso_row(0.0, (0.0, len), (0.0, len));
                    let walk = WedgeWalk::along_edge(
                        face(&wall, crate::FaceSense::ALONG),
                        face(&floor, crate::FaceSense::ALONG),
                        &edge,
                        0.0,
                        len,
                    )
                    .on_charts(Some(SideImage::derived(image)), None)
                    .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
                    let stations = read_stations(&walk, reach, band()).unwrap();
                    let (_, station, faces) = &stations[0];
                    let read = sine_reading(station, *faces, reach);
                    let whole = edge_wedge_over(&walk, reach, band());
                    against += usize::from(read.x < 0.0);
                    wrong += usize::from(read.x < 0.0 && crease(whole).is_some());
                }
            }
        }
        assert!(against > 0, "no case tells");
        assert_eq!(wrong, 0, "creases carried by a sine of the other sign");
    }

    /// **The turn bound gives a rippled wall no class its stations do not
    /// read**: it carries the sign of the stored charts' normals, which the
    /// ripple of [`a_row_rippling_along_the_edge_is_a_seam_to_every_station`]
    /// tilts past the band at 45°, and it is asked only of a crease that every
    /// station reads about the edge. With the row reader switched off, the
    /// touching wall is left unread.
    #[test]
    fn the_turn_bound_reads_no_crease_off_a_ripple() {
        let e = band().zero();
        let ripple: Vec<f64> = (0..200)
            .map(|i| if i % 2 == 0 { 0.4 * e } else { -0.4 * e })
            .collect();
        for skew in [0.0, 1.0] {
            let (stations, whole) =
                read_beside_the_floor(&wall_off_its_edge(1, 0.5, &ripple, skew), false);
            assert!(
                matches!(stations, WedgeVerdict::Seam { .. }),
                "skew {skew}: {stations:?}"
            );
            assert!(
                matches!(whole, WedgeVerdict::InBand(_)),
                "skew {skew}: {whole:?}"
            );
        }
    }

    /// **What a spline face's stations agree on certifies a class only
    /// under its chart's normal bound.** A spline floor's edge against
    /// a wall of radius 10 holding the edge as a ruling, outward `+y`
    /// along it, which the stations read convex as the block's top front
    /// edge, escalates whole at the span, unread, where the walk holds no
    /// bound (no identity reaches a spline chart beside a cylinder);
    /// bounded, the flat chart carries the crease over every span, as the
    /// plane in its place does.
    #[test]
    fn a_spline_faces_agreeing_stations_certify_a_class_only_under_its_bound() {
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, -10.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
            radius: geom::Radius::fixture(10.0, geom_core::Tol::witness()),
        };
        let edge = line(1.0, -1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let floor = ruled_chart(
            &[Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 0.0, 0.0)],
            [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)],
        );
        // The chart normal `S_u × S_v` is `−z`; the edge is its column `u = 1`.
        let image = crate::Pcurve::iso_column(1.0, (1.0, 0.0), (0.0, 1.0));
        let walk = WedgeWalk::along_edge(
            face(&floor, crate::FaceSense::AGAINST),
            face(&wall, crate::FaceSense::ALONG),
            &edge,
            0.0,
            1.0,
        )
        .on_rows(Some(image), None);
        assert_eq!(crease(stations_over(&walk)), Some(Convexity::Convex));
        match edge_wedge_over(&walk, reach, band()) {
            WedgeVerdict::InBand(stop) => {
                assert_eq!(stop.rung(), WedgeRung::Span);
                assert_eq!(stop.diag().predicate, WedgeChartRead::Span.erased());
                assert!(stop.diag().margin.is_invalid(), "unread: {stop:?}");
            }
            other => panic!("a spline face's crease certified unbounded: {other:?}"),
        }
        let bounded = walk.bounded_by(Some(crate::NurbsLane::<f64>::certified()));
        assert_eq!(
            crease(edge_wedge_over(&bounded, reach, band())),
            Some(Convexity::Convex),
            "the bound carries the crease"
        );
        let flat = plane(Vec3::unit_z());
        let walk = WedgeWalk::along_edge(
            face(&flat, crate::FaceSense::ALONG),
            face(&wall, crate::FaceSense::ALONG),
            &edge,
            0.0,
            1.0,
        );
        assert_eq!(
            crease(edge_wedge_over(&walk, reach, band())),
            Some(Convexity::Convex)
        );
    }

    /// The fold of the floor (outward `−z`) and a wall over it (outward
    /// `+z`): material between them, a wedge-0 cusp wherever the wall
    /// bends away, either face read first.
    fn cusp_fold(wall: &Surface<f64>, wall_first: bool) -> WedgeVerdict {
        let floor = plane(Vec3::unit_z());
        let axis = line(-1.0, 1.0);
        let (floor_side, wall_side) = (
            face(&floor, crate::FaceSense::AGAINST),
            face(wall, crate::FaceSense::ALONG),
        );
        let walk = if wall_first {
            WedgeWalk::along_edge(wall_side, floor_side, &axis, 0.0, 2.0)
                .on_rows(Some(floor_row()), None)
        } else {
            WedgeWalk::along_edge(floor_side, wall_side, &axis, 0.0, 2.0)
                .on_rows(None, Some(floor_row()))
        };
        stations_over(&walk)
    }

    /// **A spline face's wedge is read off its chart's jet.** A wall that
    /// bends off the floor at `κ_rel = 1`, past the band, is the
    /// jet-determinate cusp whichever face is read first; one whose
    /// `κ_rel` puts the sagitta over the unit reach inside the band
    /// escalates at the bend; a wall that stays on the floor is the
    /// lamina.
    #[test]
    fn a_spline_cusp_is_read_at_its_jet_and_refused_in_band() {
        // The wall `z = c·y²` bends off the floor at `κ_rel = 2c`, its
        // sagitta over the unit reach `c`: midway into the band.
        let in_band = (band().zero() * band().escalate()).sqrt();
        for wall_first in [true, false] {
            let at = |c: f64| cusp_fold(&parabola(c), wall_first);
            assert!(
                matches!(
                    at(0.5),
                    WedgeVerdict::End {
                        end: WedgeEnd::Cusp,
                        bend: Bend::UnderDetermined,
                        ..
                    }
                ),
                "κ_rel 1, wall first {wall_first}: {:?}",
                at(0.5)
            );
            match at(in_band) {
                WedgeVerdict::InBand(stop) => {
                    assert_eq!(stop.rung(), WedgeRung::Bend, "wall first {wall_first}");
                }
                other => panic!("sagitta {in_band:e} in band, wall first {wall_first}: {other:?}"),
            }
            assert_eq!(
                at(0.0),
                WedgeVerdict::Lamina,
                "flat, wall first {wall_first}"
            );
        }
    }

    /// **A spline face with no image reads no normal**: the fold
    /// escalates at the image, a kernel gap, at the first station.
    #[test]
    fn a_spline_face_with_no_image_escalates_at_its_image() {
        let floor = plane(Vec3::unit_z());
        let wall = parabola(0.5);
        let axis = line(-1.0, 1.0);
        let walk = WedgeWalk::along_edge(
            face(&wall, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::AGAINST),
            &axis,
            0.0,
            2.0,
        );
        match edge_wedge_over(&walk, crate::ReachBounds::exact(fixture_lever(1.0)), band()) {
            WedgeVerdict::InBand(stop) => {
                assert_eq!(stop.rung(), WedgeRung::Image);
                assert_eq!(stop.diag().predicate, WedgeChartRead::Image.erased());
                assert_eq!(stop.station(), Some(1));
            }
            other => panic!("no image: {other:?}"),
        }
    }

    /// **A chart whose tangents are near parallel reads no normal**: a
    /// sheared bilinear patch, `S_v` turned `1e-12` off `S_u`, has a
    /// normal nowhere near vanishing by its own rate of change (it does
    /// not change), and escalates on its conditioning.
    #[test]
    fn a_station_on_a_sheared_chart_escalates_on_its_conditioning() {
        let ku = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 1e-12, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(2.0, 1e-12, 0.0),
        ];
        let sheared = Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku, kv, control, vec![1.0; 4]).unwrap(),
        ));
        let floor = plane(Vec3::unit_z());
        let edge = line(0.0, 1.0);
        let image = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        let walk = WedgeWalk::along_edge(
            face(&sheared, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::AGAINST),
            &edge,
            0.0,
            1.0,
        )
        .on_rows(Some(image), None);
        match edge_wedge_over(&walk, crate::ReachBounds::exact(fixture_lever(1.0)), band()) {
            WedgeVerdict::InBand(stop) => {
                assert_eq!(stop.rung(), WedgeRung::Normal);
                assert_eq!(stop.diag().predicate, WedgeChartRead::Conditioning.erased());
            }
            other => panic!("sheared: {other:?}"),
        }
    }

    /// **A station at an irregular point of its chart reads no normal**:
    /// a wall whose first two profile controls coincide has `S_v = 0`
    /// all along the edge, so `S_u × S_v` vanishes at every station.
    #[test]
    fn a_station_at_an_irregular_chart_point_escalates_at_its_normal() {
        let wall = spline_wall(
            [
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.5),
            ],
            [1.0; 3],
        );
        let floor = plane(Vec3::unit_z());
        let axis = line(-1.0, 1.0);
        let walk = WedgeWalk::along_edge(
            face(&wall, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::AGAINST),
            &axis,
            0.0,
            2.0,
        )
        .on_rows(Some(floor_row()), None);
        match edge_wedge_over(&walk, crate::ReachBounds::exact(fixture_lever(1.0)), band()) {
            WedgeVerdict::InBand(stop) => {
                assert_eq!(stop.rung(), WedgeRung::Normal);
                assert_eq!(stop.diag().predicate, crate::SideRead::Regular.erased());
            }
            other => panic!("irregular: {other:?}"),
        }
    }

    /// **An edge crossing a line the chart's normal may break across
    /// reads the face on both sides of it**: a wall whose `u` knots break
    /// at the edge's midpoint (degree 1, so the knot is a crease run)
    /// reads the verdict its knot-free twin reads, the edge crossing the
    /// crease meeting one normal on both sides.
    #[test]
    fn an_edge_crossing_a_charts_crease_reads_both_its_sides() {
        let wall = |knots: Vec<f64>, xs: &[f64]| {
            let ku = geom_core::spline::KnotVector::clamped(knots, 1).unwrap();
            let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
                .unwrap();
            let control: Vec<_> = xs
                .iter()
                .flat_map(|&x| [0.0, 0.5, 1.0].map(|y| Point3::new(x, y, 0.5 * y * y)))
                .collect();
            let weights = vec![1.0; control.len()];
            Surface::Nurbs(std::sync::Arc::new(
                geom::NurbsSurface::new(ku, kv, control, weights).unwrap(),
            ))
        };
        let creased = wall(vec![0.0, 0.0, 0.5, 1.0, 1.0], &[-1.0, 0.0, 1.0]);
        let twin = wall(vec![0.0, 0.0, 1.0, 1.0], &[-1.0, 1.0]);
        let floor = plane(Vec3::unit_z());
        let axis = line(-1.0, 1.0);
        let verdict = |wall: &Surface<f64>| {
            let walk = WedgeWalk::along_edge(
                face(wall, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::AGAINST),
                &axis,
                0.0,
                2.0,
            )
            .on_rows(Some(floor_row()), None);
            stations_over(&walk)
        };
        let read = verdict(&creased);
        assert!(
            !matches!(read, WedgeVerdict::InBand(_)),
            "on a crease: {read:?}"
        );
        assert_eq!(read, verdict(&twin), "the crease reads as its twin");
    }

    /// A degree-1 chart through `columns` across `u` (uniform breaks, so
    /// each inner column is a crease run) and `rows` along `v`: control
    /// `(x, y, z)` of column `i` at row `j` is `columns[i] + rows[j]`.
    fn ruled_chart(columns: &[Vec3<f64>], rows: [Vec3<f64>; 2]) -> Surface<f64> {
        let n = columns.len();
        let mut ku = vec![0.0, 0.0];
        ku.extend((1..n - 1).map(|i| i as f64 / (n - 1) as f64));
        ku.extend([1.0, 1.0]);
        let ku = geom_core::spline::KnotVector::clamped(ku, 1).unwrap();
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control: Vec<_> = columns
            .iter()
            .flat_map(|&c| rows.map(|r| Point3::new(0.0, 0.0, 0.0) + c + r))
            .collect();
        let weights = vec![1.0; control.len()];
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku, kv, control, weights).unwrap(),
        ))
    }

    /// **An edge along a crease reads the side its loop's material lies
    /// on**: a floor `y ∈ [−1, 0]` folded back over itself at `y = 0`
    /// (the crease run `u = ½`) meets the wall `+y` along the fold, its
    /// material on the floor's side by its loop, and reads the block's
    /// top front edge, convex. The folded span would read concave, and
    /// the two together mixed.
    #[test]
    fn an_edge_along_a_charts_crease_reads_its_loops_side() {
        let floor = ruled_chart(
            &[
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, -1.0, 1.0),
            ],
            [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)],
        );
        let wall = plane(Vec3::unit_y());
        let edge = line(1.0, -1.0);
        // The chart normal `S_u × S_v` is `−z` on the floor's span.
        let image = crate::Pcurve::iso_column(0.5, (1.0, 0.0), (0.0, 1.0));
        let walk = WedgeWalk::along_edge(
            face(&floor, crate::FaceSense::AGAINST),
            face(&wall, crate::FaceSense::ALONG),
            &edge,
            0.0,
            1.0,
        )
        .on_rows(Some(image), None);
        let read = stations_over(&walk);
        assert_eq!(crease(read), Some(Convexity::Convex), "{read:?}");
    }

    /// **A wrap edge on a closed chart's creased seam reads the face
    /// against itself across the seam**: a square tube, degree 1 around,
    /// seamed at its corner `(1, 1)`, its outward normal its chart's. Its
    /// seam edge pairs the side `x = 1` (plus's loop) with the side
    /// `y = 1` (minus's) and reads the corner convex; pairing either side
    /// with itself would read it smooth there, and mixed along it.
    #[test]
    fn a_wrap_edge_on_a_creased_seam_reads_its_two_sides_paired() {
        let tube = ruled_chart(
            &[
                Vec3::new(1.0, 1.0, 0.0),
                Vec3::new(-1.0, 1.0, 0.0),
                Vec3::new(-1.0, -1.0, 0.0),
                Vec3::new(1.0, -1.0, 0.0),
                Vec3::new(1.0, 1.0, 0.0),
            ],
            [Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)],
        );
        let seam = geom::Curve3::line(
            Point3::new(1.0, 1.0, 0.0),
            geom::stated_direction(Vec3::unit_z()),
        );
        let image = || crate::Pcurve::iso_column(0.0, (0.0, 1.0), (0.0, 1.0));
        let walk = WedgeWalk::along_edge(
            face(&tube, crate::FaceSense::ALONG),
            face(&tube, crate::FaceSense::ALONG),
            &seam,
            0.0,
            1.0,
        )
        .on_rows(Some(image()), Some(image()));
        let read = stations_over(&walk);
        assert_eq!(crease(read), Some(Convexity::Convex), "{read:?}");
    }

    /// **The two spellings of a face's jet are one reading.** The
    /// rational spline cylinder against the analytic cylinder it lies on
    /// reads their normals parallel and `κ_rel` zero to rounding, in
    /// either order; against the floor it reads the cylinder's curvature,
    /// `1`, as the analytic cylinder does.
    #[test]
    fn a_spline_face_and_its_analytic_twin_read_one_jet() {
        use crate::dihedral::FaceJet;
        let geom::Surface::Nurbs(chart) = spline_cylinder() else {
            panic!("a spline");
        };
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::unit_x(),
                Vec3::new(0.0, 0.0, -1.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let floor = plane(Vec3::unit_z());
        let tau = Vec3::unit_x();
        for (x, v) in [(0.0, 0.0), (0.3, 0.4), (-0.7, 0.9)] {
            let jet = chart.ders(0.5 * (x + 1.0), v);
            let p = jet.point;
            let (spline, analytic) = (FaceJet::Chart(jet), FaceJet::Implicit(&cylinder));
            for (a, b) in [(spline, analytic), (analytic, spline)] {
                let read = crate::tangent::jet_of(a, b, p, tau);
                assert!(read.sin_theta.abs() < 1e-12, "{x} {v}: {read:?}");
                assert!(read.kappa_rel.abs() < 1e-12, "{x} {v}: {read:?}");
            }
        }
        let jet = chart.ders(0.5, 0.0);
        for wall in [FaceJet::Chart(jet), FaceJet::Implicit(&cylinder)] {
            let read = crate::tangent::jet_of(FaceJet::Implicit(&floor), wall, jet.point, tau);
            assert!(
                (read.kappa_rel.abs() - 1.0).abs() < 1e-12,
                "{wall:?}: {read:?}"
            );
        }
    }

    /// The unit circle about the `z` axis, its parameter the angle from
    /// `u_ref`'s direction `phase` round from `+x`.
    fn circle_from(phase: f64) -> geom::Curve3<f64> {
        geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::new(phase.cos(), phase.sin(), 0.0),
        )
    }

    /// **An analytic face's turn holds its normals' turn**
    /// ([`implicit_turn`]): along a great circle of a sphere, the equator
    /// of a cylinder and the inner equator of a torus, the angle between
    /// the faces' normals at two of the carrier's points stays within the
    /// turn read over the length between them, and reaches it to the
    /// band's pad, so the turn is read and not padded past it; a plane's
    /// is zero.
    #[test]
    fn an_analytic_faces_turn_holds_its_normals_turn() {
        use crate::dihedral::FaceJet;
        let tol = geom_core::Tol::witness();
        let frame = geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
        let sphere = Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(1.0, tol),
        };
        let cylinder = Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(1.0, tol),
        };
        // The inner equator of the ring `R = 3`, `r = 1` is the unit circle:
        // its normal turns round the axis at `1/(R − r)`, the ring's
        // tightest bend.
        let torus = Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(2.0, 1.0, tol),
        };
        let equator = circle_from(0.0);
        for surface in [&sphere, &cylinder, &torus] {
            let n = |t: f64| {
                let p = equator.eval(t);
                FaceJet::Implicit(surface).normal(p).normalize()
            };
            for (a, b) in [(0.0, 0.3), (1.0, 2.5), (0.2, 3.0)] {
                let length = geom::carrier_speed::length_hi(&equator, a, b);
                let turn = implicit_turn(surface, equator.eval(a), length, band()).expect("bound");
                let read = n(a).dot(n(b)).clamp(-1.0, 1.0).acos();
                assert!(
                    read <= turn,
                    "{:?} over [{a}, {b}]: {read} past {turn}",
                    surface.kind()
                );
                // Each bend here is one, so the band pads the turn by
                // `length·δ/(1 − δ)`; the read reaches it within twice that.
                let pad = 2.0 * length * band().zero_width().at::<f64>() + 1e-9;
                assert!(
                    read >= turn - pad,
                    "{:?} over [{a}, {b}]: {turn} padded past {read}",
                    surface.kind()
                );
            }
        }
        let flat = plane(Vec3::unit_z());
        assert_eq!(
            implicit_turn(&flat, Point3::new(0.0, 0.0, 0.0), 5.0, band()),
            Some(0.0)
        );
        let cone = Surface::Cone(geom::Cone::at_apex(
            frame,
            geom::ConeSlope::fixture_half_angle(0.5),
        ));
        // The cone's normal turns `cos α` per radian of azimuth: a
        // quarter-metre of carrier three metres from the axis turns it by
        // at most `cos α·¼/(3 − ¼ − δ/cos α)`, and a metre from one
        // metre off the axis may reach the apex, where no bound holds.
        let (_, c_a) = 0.5_f64.sin_cos();
        let turn = implicit_turn(&cone, Point3::new(3.0, 0.0, 6.0), 0.25, band()).unwrap();
        let off = band().zero_width().at::<f64>();
        assert!(
            (turn - c_a * 0.25 / (2.75 - off / c_a)).abs() < 1e-15,
            "{turn}"
        );
        let apex = implicit_turn(&cone, Point3::new(1.0, 0.0, 0.0), 1.0, band()).unwrap();
        assert!(apex.is_infinite(), "{apex}");
    }

    /// **A station's sine is kept as the tangent turns away from it.**
    /// With `n₊ × n₋` held still and the carrier's tangent turned by `φ`
    /// toward or away from its part square to the tangent, the sine read
    /// there is never below what [`kept_across`] keeps for a turn of
    /// `θ ≥ φ`, and reaches it at `φ = θ` to `θ³`, so neither the
    /// tangent's turn nor the square part is dropped.
    #[test]
    fn a_stations_sine_is_kept_as_its_tangent_turns() {
        for (x, off) in [(0.3_f64, 0.9), (0.9, 0.1), (0.05, 0.5)] {
            for theta in [0.0_f64, 0.01, 0.1, 0.4] {
                let kept = kept_across(x, off, theta);
                for k in 0..=16 {
                    let phi = theta * f64::from(k) / 16.0;
                    for sense in [1.0, -1.0] {
                        let read = x * phi.cos() - sense * off * phi.sin();
                        assert!(
                            read >= kept - 1e-15,
                            "x {x} off {off} at {phi} of {theta}: read {read} below {kept}"
                        );
                    }
                }
                let worst = x * theta.cos() - off * theta.sin();
                assert!(
                    worst - kept <= theta.powi(3) + 1e-15,
                    "x {x} off {off} over {theta}: kept {kept} short of {worst}"
                );
            }
        }
    }

    /// The angle a face's unit normal turns between two of its points.
    fn normal_angle(
        face: crate::dihedral::FaceJet<'_, f64>,
        p: Point3<f64>,
        q: Point3<f64>,
    ) -> f64 {
        let (a, b) = (face.normal(p).normalize(), face.normal(q).normalize());
        a.dot(b).clamp(-1.0, 1.0).acos()
    }

    /// **A spline wall's turn over a span holds its normals' turn there,
    /// and its rim certifies the crease its analytic twin does**: the
    /// rational spline cylinder's top rim against the plane `z = 1` it
    /// meets square turns, span by span, by no less than its chart's
    /// normals do between points of the span's image. The span cell whole
    /// bounds the chart's curvature too loosely to carry the right angle
    /// over the walk's first span, and a finer rung carries it, so the
    /// spline rim certifies the crease its twin's analytic walk does.
    #[test]
    fn a_spline_cylinder_bounds_its_rim_as_its_analytic_twin() {
        use crate::dihedral::FaceJet;
        let geom::Surface::Nurbs(chart) = spline_cylinder() else {
            panic!("a spline");
        };
        let wall = spline_cylinder();
        let twin = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::unit_x(),
                Vec3::new(0.0, 0.0, -1.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let cap = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 1.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
        };
        let rim = geom::Curve3::line(
            Point3::new(-1.0, 1.0, 1.0),
            geom::stated_direction(Vec3::unit_x()),
        );
        let image = crate::Pcurve::iso_row(1.0, (0.0, 1.0), (0.0, 2.0));
        // The chart normal's sense against the cylinder's outward one: the
        // spline face is turned outward by it, as its twin is.
        let outward = {
            let jet = chart.ders(0.5, 1.0);
            FaceJet::Chart(jet)
                .normal(jet.point)
                .dot(FaceJet::Implicit(&twin).normal(jet.point))
                > 0.0
        };
        let lane = || Some(crate::NurbsLane::<f64>::certified());
        let spline = WedgeWalk::along_edge(
            face(&wall, crate::FaceSense::of_same_sense(outward)),
            face(&cap, crate::FaceSense::ALONG),
            &rim,
            0.0,
            2.0,
        )
        .on_rows(Some(image), None)
        .bounded_by(lane());
        let analytic = WedgeWalk::along_edge(
            face(&twin, crate::FaceSense::ALONG),
            face(&cap, crate::FaceSense::ALONG),
            &rim,
            0.0,
            2.0,
        );
        let spans = spline.spans();
        for resolution in crate::CellResolution::LADDER {
            for (k, span) in spans.iter().enumerate() {
                let [a, z] = span.ends.map(|e| e.param());
                let length = z - a;
                let Some(turn) = spline.face_turn(
                    face(&wall, crate::FaceSense::of_same_sense(outward)),
                    spline.images[0].as_ref(),
                    span,
                    (resolution, length),
                    band(),
                ) else {
                    continue;
                };
                let turn = turned_by(turn);
                let at = |j: u32| chart.ders(0.5 * (a + (z - a) * f64::from(j) / 4.0), 1.0);
                for (i, j) in [(0, 4), (1, 3), (0, 2)] {
                    let (p, q) = (at(i), at(j));
                    let read = normal_angle(FaceJet::Chart(p), p.point, q.point);
                    assert!(
                        read <= turn + 1e-12,
                        "{resolution:?} span {k}: {read} past {turn}"
                    );
                }
            }
        }
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let coarse = spline
            .span_turn(&spans[0], (crate::CellResolution::Span, 0.25), band())
            .map(turned_by)
            .expect("a coarse bound");
        assert!(coarse > 1.0, "the coarse rung is kept: {coarse}");
        let (a, b) = (
            crease(edge_wedge_over(&spline, reach, band())),
            crease(edge_wedge_over(&analytic, reach, band())),
        );
        assert!(a.is_some(), "the spline rim certifies a crease");
        assert_eq!(a, b, "and its twin's");
    }

    /// The walk of [`spline_cylinder`]'s own edge at the floor, over
    /// enclosures, its lane read: what `read` makes of it.
    fn over_the_spline_cylinder<R>(
        read: impl FnOnce(&WedgeWalk<'_, geom_core::Interval>) -> R,
    ) -> R {
        type I = geom_core::Interval;
        let i = I::from_f64;
        let wall = spline_cylinder().fixture_at(geom_core::lift::Stated(i));
        let floor = plane(Vec3::unit_z()).fixture_at(geom_core::lift::Stated(i));
        let edge = line(-1.0, 1.0).fixture_at(geom_core::lift::Stated(i));
        let row = crate::Pcurve::iso_row(i(0.0), (i(0.0), i(1.0)), (i(0.0), i(2.0)));
        let side = |surface| crate::SideFace {
            surface,
            sense: crate::FaceSense::ALONG,
        };
        let walk = WedgeWalk::along_edge(side(&wall), side(&floor), &edge, i(0.0), i(2.0))
            .on_rows(Some(row), None)
            .bounded_by(Some(crate::NurbsLane::<I>::certified()));
        read(&walk)
    }

    /// A length in the band: decided neither zero nor off it.
    fn in_band() -> f64 {
        let b = band();
        (b.zero() * b.escalate()).sqrt()
    }

    /// `margin`'s refusal: whether it lies in the band, and whether it is
    /// final.
    fn refused_in_band<T: Decide, A: geom_core::MarginTerms>(margin: Margin<T, A>) -> (bool, bool) {
        let e = geom_core::k_stats::decide_reported(WedgeChartRead::Span, margin, band())
            .expect_err("the margin lies in the band")
            .erased();
        (e.in_band(), e.terminal_sliver)
    }

    /// **A crossing's refusal is final only where its arm is read**: the
    /// spline cylinder's arm over the walk is the reader's bound, shorter
    /// than a reach of 10 m, which a smaller box may lengthen, so a sine
    /// in band there stays open, running up without end; at the reach alone,
    /// a reading, the same margin is final. Red where the bound is taken for
    /// a reading.
    #[test]
    fn a_crossing_arm_off_a_chart_leaves_its_refusal_open() {
        type I = geom_core::Interval;
        let i = I::from_f64;
        let (bounded, at) = over_the_spline_cylinder(|walk| {
            let reach = crate::ReachBounds::exact(fixture_lever(i(10.0)));
            let arm = walk
                .contact()
                .crossing_arm(
                    reach,
                    &walk.contact().arm_cells(crate::CellResolution::Sixteenths),
                    walk.span,
                )
                .arm
                .expect("the chart's arm is read");
            let at = arm.length().ends().expect("a number").lo();
            assert!(at < 2.0, "the premise, the chart's arm the shorter: {at}");
            let sine = Held::read(i(in_band() / at));
            (
                refused_in_band(Margin::held_levered(sine, arm).lower_bound()),
                at,
            )
        });
        assert_eq!(bounded, (false, false), "at the chart's bound: open");
        let read = fixture_lever(i(at)).held_read();
        let sine = Held::read(i(in_band() / at));
        assert_eq!(
            refused_in_band(Margin::held_levered(sine, read).lower_bound()),
            (true, true),
            "at a reading of the same length: final"
        );
    }

    /// **What a face's turn is taken from is final only where the turn is
    /// read**, and it never is: a spline face's is its reader's bound, an
    /// analytic face's a bound formed at the scalar. A cosine that stands
    /// off the turn by a length in band stays open beside either, where
    /// the same length read is final. Red where either bound is taken for
    /// a reading.
    #[test]
    fn a_faces_turn_leaves_its_refusal_open() {
        type I = geom_core::Interval;
        let i = I::from_f64;
        let ball = Surface::Sphere {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
        .fixture_at(geom_core::lift::Stated(i));
        over_the_spline_cylinder(|walk| {
            let span = &walk.spans()[1];
            let read = (*crate::CellResolution::LADDER.last().unwrap(), i(0.25));
            let ball = crate::SideFace {
                surface: &ball,
                sense: crate::FaceSense::ALONG,
            };
            for (face, image) in [(walk.plus, walk.images[0].as_ref()), (ball, None)] {
                let turn = walk
                    .face_turn(face, image, span, read, band())
                    .expect("a bound");
                let at = turn.ends().expect("a number").hi();
                // Scaled so that the turn's own width is no part of it.
                let scaled = |turn: Held<I>| Margin::held(turn * Held::read(i(in_band() / at)));
                assert_eq!(
                    refused_in_band(scaled(turn)),
                    (true, false),
                    "a bound: open"
                );
                assert_eq!(
                    refused_in_band(scaled(Held::read(i(at)))),
                    (true, true),
                    "read: final"
                );
            }
        });
    }

    /// The wall `(u, v, v·f(u) + c·v²)` over `u, v ∈ [0, 1]` on the floor
    /// `z = 0`: `f` the quadratic spline on knots `i/8` through the
    /// controls `0, a, −a, …, a, −a, 0`, zero at every knot and `∓a/2`
    /// between, so the wall is tangent to the floor at `x = i/8` and
    /// leans off it either way between, with no crease knot.
    fn wavy_wall(a: f64, c: f64) -> Surface<f64> {
        wavy_wall_out(1.0, a, c)
    }

    /// [`wavy_wall`] carried on to `out` from the edge: `(u, y, y·f(u) + c·y²)`
    /// over `y ∈ [0, out]`.
    fn wavy_wall_out(out: f64, a: f64, c: f64) -> Surface<f64> {
        let mut ku = vec![0.0; 3];
        ku.extend((1..8).map(|i| f64::from(i) / 8.0));
        ku.extend([1.0; 3]);
        let ku = geom_core::spline::KnotVector::clamped(ku, 2).unwrap();
        let greville: Vec<f64> = ku.greville_abscissae().collect();
        let kv =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let f: Vec<f64> = (0..10)
            .map(|i| match i {
                0 | 9 => 0.0,
                i if i % 2 == 1 => a,
                _ => -a,
            })
            .collect();
        let control = (0..10)
            .flat_map(|i| {
                let (x, f) = (greville[i], f[i]);
                [
                    Point3::new(x, 0.0, 0.0),
                    Point3::new(x, 0.5 * out, 0.5 * out * f),
                    Point3::new(x, out, out * f + c * out * out),
                ]
            })
            .collect();
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku, kv, control, vec![1.0; 30]).unwrap(),
        ))
    }

    /// **A tangency beside a spline face is never carried across a span**
    /// (`work/embedsmooth/a-tangency-beside-a-spline-face-is-not-carried-across-its-spans.md`).
    /// The wavy wall is tangent to the floor at every station and creases
    /// it by up to `±a/2` between them, its sign turning at each: the
    /// stations read a seam (both normals up) or a cusp (the wall's turned
    /// down), and the bounded walk escalates at the span, unread, rather
    /// than certify either; at `a = 0.02` the crease between stations is
    /// `0.57°`, which a bound on how far the normals turn from a smooth
    /// station would read as tangent. The rational spline cylinder, tangent
    /// to the floor along its whole ruling, escalates the same way, while
    /// its analytic twin's walk certifies its cusp jet-determinate. The
    /// floor is a cylinder of radius 10 holding the edge as a ruling,
    /// outward `+z` along it, so the row is no chart's of both faces and
    /// no identity of the contact reader reaches it: a tangency it does
    /// not read stays unread. On the plane `z = 0` in its place the row's
    /// reading finds the wavy wall's turn at a knot, as a spline floor
    /// holding the row does
    /// ([`the_wavy_wall_on_its_rows_spline_floor_turns_at_a_knot`]).
    #[test]
    fn a_tangency_beside_a_spline_face_is_never_carried() {
        let floor = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, -10.0), Vec3::unit_x(), Vec3::unit_z()),
            radius: geom::Radius::fixture(10.0, geom_core::Tol::witness()),
        };
        let flat = plane(Vec3::unit_z());
        let edge = line(0.0, 1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let image = || crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        let lane = || Some(crate::NurbsLane::<f64>::certified());
        let unread_span = |verdict: WedgeVerdict| match verdict {
            WedgeVerdict::InBand(stop) => {
                stop.rung() == WedgeRung::Span && stop.diag().margin.is_invalid()
            }
            _ => false,
        };
        for a in [0.02, 0.1] {
            let wall = wavy_wall(a, 0.5);
            for wall_sense in [true, false] {
                let walk = WedgeWalk::along_edge(
                    face(&wall, crate::FaceSense::of_same_sense(wall_sense)),
                    face(&floor, crate::FaceSense::ALONG),
                    &edge,
                    0.0,
                    1.0,
                )
                .on_rows(Some(image()), None)
                .bounded_by(lane());
                let stations = stations_over(&walk);
                assert!(
                    matches!(
                        stations,
                        WedgeVerdict::Seam { .. } | WedgeVerdict::End { .. }
                    ),
                    "a = {a}, {wall_sense}: the stations read a tangency: {stations:?}"
                );
                let read = edge_wedge_over(&walk, reach, band());
                assert!(
                    unread_span(read),
                    "a = {a}, {wall_sense}: a crease between stations certified as {read:?}"
                );
                let on_flat = WedgeWalk::along_edge(
                    face(&wall, crate::FaceSense::of_same_sense(wall_sense)),
                    face(&flat, crate::FaceSense::ALONG),
                    &edge,
                    0.0,
                    1.0,
                )
                .on_rows(Some(image()), None)
                .bounded_by(lane());
                let read = edge_wedge_over(&on_flat, reach, band());
                assert!(
                    matches!(read, WedgeVerdict::Mixed(MixedStations::Turn { .. })),
                    "a = {a}, {wall_sense}: on the plane the row turns: {read:?}"
                );
            }
        }
        let wall = spline_cylinder();
        let axis = line(-1.0, 1.0);
        let walk = WedgeWalk::along_edge(
            face(&wall, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::AGAINST),
            &axis,
            0.0,
            2.0,
        )
        .on_rows(Some(floor_row()), None)
        .bounded_by(lane());
        assert!(matches!(stations_over(&walk), WedgeVerdict::End { .. }));
        let read = edge_wedge_over(&walk, reach, band());
        assert!(unread_span(read), "{read:?}");
        let twin = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::unit_x(),
                Vec3::new(0.0, 0.0, -1.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let analytic = WedgeWalk::along_edge(
            face(&twin, crate::FaceSense::AGAINST),
            face(&floor, crate::FaceSense::AGAINST),
            &axis,
            0.0,
            2.0,
        );
        assert!(matches!(
            edge_wedge_over(&analytic, reach, band()),
            WedgeVerdict::End {
                bend: Bend::Determinate,
                ..
            }
        ));
    }

    /// The floor `z = 0` as a spline chart `(u, −out·v, 0)` holding the wavy
    /// wall's row `v = 0` ([`wavy_wall`]) exactly: the same knots in `u`,
    /// the same controls along it, one linear span across.
    fn wavy_floor(out: f64) -> Surface<f64> {
        let mut ku = vec![0.0; 3];
        ku.extend((1..8).map(|i| f64::from(i) / 8.0));
        ku.extend([1.0; 3]);
        let ku = geom_core::spline::KnotVector::clamped(ku, 2).unwrap();
        let greville: Vec<f64> = ku.greville_abscissae().collect();
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = greville
            .iter()
            .flat_map(|&x| [Point3::new(x, 0.0, 0.0), Point3::new(x, -out, 0.0)])
            .collect();
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku, kv, control, vec![1.0; 20]).unwrap(),
        ))
    }

    /// **The wavy wall on a spline floor sharing its row turns at a
    /// knot** (`work/embedsmooth/a-tangency-beside-a-spline-face-is-not-carried-across-its-spans.md`).
    /// Where the floor is a spline chart too, the edge is a row of both
    /// faces' charts, and the contact reader reads `det(C′, D₊, D₋) = f(u)`,
    /// the wall's
    /// lean, which changes sign at every interior knot: the stations read
    /// a tangency and the edge refuses as a turn of the crease's sign
    /// between the first two knot spans, the knot `u = 1/8`. On the
    /// analytic floor the row is no chart's of both faces and the edge is
    /// left unread ([`a_tangency_beside_a_spline_face_is_never_carried`]).
    #[test]
    fn the_wavy_wall_on_its_rows_spline_floor_turns_at_a_knot() {
        let floor = wavy_floor(1.0);
        let edge = line(0.0, 1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let image = || crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        for a in [0.02, 0.1] {
            let wall = wavy_wall(a, 0.5);
            for wall_sense in [true, false] {
                let sense = crate::FaceSense::of_same_sense;
                let walk = WedgeWalk::along_edge(
                    face(&wall, sense(wall_sense)),
                    face(&floor, sense(!wall_sense)),
                    &edge,
                    0.0,
                    1.0,
                )
                .on_rows(Some(image()), Some(image()))
                .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
                let read = edge_wedge_over(&walk, reach, band());
                assert!(
                    matches!(
                        read,
                        WedgeVerdict::Mixed(MixedStations::Turn {
                            from: crate::contact::CoverPoint { piece: 0, .. },
                            to: crate::contact::CoverPoint { piece: 1, .. },
                        })
                    ),
                    "a = {a}, {wall_sense}: a turn at the knot 1/8, not {read:?}"
                );
            }
        }
    }

    /// The patch `(x, y, z)` over `u, v ∈ [0, 1]`: linear in `u` along
    /// the x axis, quadratic in `v` through the cross-section `profile`.
    fn ruled_patch(profile: [[f64; 2]; 3]) -> Surface<f64> {
        let ku = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let kv =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = [0.0, 1.0]
            .into_iter()
            .flat_map(|x| profile.map(|[y, z]| Point3::new(x, y, z)))
            .collect();
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap(),
        ))
    }

    /// **A G1 junction minted as a row of both charts reads tangent over
    /// its whole edge.** The two Bézier halves of the cylinder-like sheet
    /// `z = y²`, `y ∈ [−1, 0]` ending at its row `v = 1` and `y ∈ [0, 1]`
    /// starting at its row `v = 0`, meet along the x axis with one tangent
    /// plane: the contact reader reads the touch over the whole row and the
    /// edge is a seam. Folded to `z = y` past the junction, the same row
    /// is a crease it carries.
    #[test]
    fn a_g1_junction_of_two_charts_reads_tangent_over_its_row() {
        let left = ruled_patch([[-1.0, 1.0], [-0.5, 0.0], [0.0, 0.0]]);
        let right = ruled_patch([[0.0, 0.0], [0.5, 0.0], [1.0, 1.0]]);
        let folded = ruled_patch([[0.0, 0.0], [0.5, 0.5], [1.0, 1.0]]);
        let edge = line(0.0, 1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let row = |v: f64| crate::Pcurve::iso_row(v, (0.0, 1.0), (0.0, 1.0));
        let walk = |other: &'_ Surface<f64>| {
            let walk = WedgeWalk::along_edge(
                face(&left, crate::FaceSense::ALONG),
                face(other, crate::FaceSense::ALONG),
                &edge,
                0.0,
                1.0,
            )
            .on_rows(Some(row(1.0)), Some(row(0.0)))
            .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
            edge_wedge_over(&walk, reach, band())
        };
        let smooth = walk(&right);
        assert!(matches!(smooth, WedgeVerdict::Seam { .. }), "{smooth:?}");
        let creased = walk(&folded);
        assert!(crease(creased).is_some(), "{creased:?}");
    }

    /// **A spline wall's row on a plane reads its class over the whole
    /// row.** The half `z = y²`, `y ∈ [0, 1]`, starts at its row `v = 0`
    /// along the x axis tangent to the plane `z = 0`: the plane's one
    /// normal against the wall's chart normal along the row reads the
    /// touch over the whole edge and the edge is a seam, where no turn
    /// bound carries a tangency. Folded to `z = y`, the same row is a
    /// crease.
    #[test]
    fn a_spline_walls_row_on_a_plane_reads_its_class_over_the_row() {
        let right = ruled_patch([[0.0, 0.0], [0.5, 0.0], [1.0, 1.0]]);
        let folded = ruled_patch([[0.0, 0.0], [0.5, 0.5], [1.0, 1.0]]);
        let floor = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let edge = line(0.0, 1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let row = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        for plane_plus in [true, false] {
            let walk = |wall: &'_ Surface<f64>| {
                let (plane, wall) = (
                    face(&floor, crate::FaceSense::ALONG),
                    face(wall, crate::FaceSense::ALONG),
                );
                let walk = if plane_plus {
                    WedgeWalk::along_edge(plane, wall, &edge, 0.0, 1.0)
                        .on_rows(None, Some(row.clone()))
                } else {
                    WedgeWalk::along_edge(wall, plane, &edge, 0.0, 1.0)
                        .on_rows(Some(row.clone()), None)
                };
                let walk = walk.bounded_by(Some(crate::NurbsLane::<f64>::certified()));
                edge_wedge_over(&walk, reach, band())
            };
            let smooth = walk(&right);
            assert!(matches!(smooth, WedgeVerdict::Seam { .. }), "{smooth:?}");
            let creased = walk(&folded);
            assert!(crease(creased).is_some(), "{creased:?}");
        }
    }

    /// A flat spline chart over the square `[−2, 2]²` of the plane `z = 0`,
    /// its chart normal `+z`.
    fn flat_square() -> Surface<f64> {
        let k = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = vec![
            Point3::new(-2.0, -2.0, 0.0),
            Point3::new(-2.0, 2.0, 0.0),
            Point3::new(2.0, -2.0, 0.0),
            Point3::new(2.0, 2.0, 0.0),
        ];
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap(),
        ))
    }

    /// The image on [`flat_square`] of the unit circle about the `z` axis
    /// whose parameter starts `phase` round from `+x`: a circle of radius
    /// `¼` about the chart's middle, closing on itself.
    fn circle_on_square(phase: f64) -> crate::Pcurve<f64> {
        let (c, s) = (phase.cos() / 4.0, phase.sin() / 4.0);
        crate::Pcurve::free_harmonic(
            geom_core::Point2::new(0.5, 0.5),
            geom_core::Vec2::new(c, s),
            geom_core::Vec2::new(-s, c),
            geom_core::Vec2::new(0.0, 0.0),
        )
    }

    /// **A rim's span across the face's own seam is boxed over its own
    /// arc** ([`SideImage::windows`]). The unit circle walked round from
    /// `+x` at nine phases rides a face's own closed edge on the same
    /// circle, its parameter starting `50°` round, so the span from `40°`
    /// to `80°` runs across the edge's end into its start: every point of
    /// every span's image lies in one of that span's boxes, and the boxes
    /// of the spans that do not cross collapse past the first to points of
    /// it. Read through the chart's real lane, the flat face's rim against
    /// the unit cylinder standing on it certifies the crease all the way
    /// round, the crossing span included.
    #[test]
    fn a_rim_span_across_the_faces_own_seam_is_bounded_over_its_own_arc() {
        let seam = 50f64.to_radians();
        let tau = core::f64::consts::TAU;
        let floor = flat_square();
        let own = circle_from(seam);
        let image = || SideImage::along(own.clone(), (0.0, tau), circle_on_square(seam));
        let rim = circle_from(0.0);
        let tol = geom_core::Tol::witness();
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, tol),
        };
        let phases = core::num::NonZeroU32::new(crate::CERT_SAMPLES).unwrap();
        let walk = WedgeWalk::around_circle(
            face(&floor, crate::FaceSense::ALONG),
            face(&cylinder, crate::FaceSense::ALONG),
            &rim,
            phases,
        )
        .on_charts(Some(image()), None)
        .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
        let side = image();
        let mut crossed = 0;
        for (k, span) in walk.spans().iter().enumerate() {
            let windows = side.windows(span).expect("boxed");
            let [a, b] = span.ends.map(|e| e.param());
            for j in 0..=16 {
                let angle = a + (b - a) * f64::from(j) / 16.0;
                let t = (angle - seam).rem_euclid(tau);
                let q = side.pcurve().eval(t);
                let inside = windows.iter().any(|w| {
                    w.u_min - 1e-12 <= q.x
                        && q.x <= w.u_max + 1e-12
                        && w.v_min - 1e-12 <= q.y
                        && q.y <= w.v_max + 1e-12
                });
                assert!(inside, "span {k} at {angle}: {q:?} outside {windows:?}");
            }
            let points = windows[1..]
                .iter()
                .filter(|w| w.u_min == w.u_max && w.v_min == w.v_max)
                .count();
            if points < 4 {
                crossed += 1;
            }
        }
        assert_eq!(crossed, 1, "one span crosses the edge's own seam");
        let reach = crate::ReachBounds::exact(fixture_lever(2.0));
        let read = edge_wedge_over(&walk, reach, band());
        assert!(crease(read).is_some(), "{read:?}");
    }

    /// A teardrop tube over `domain` of `u`: smooth but for the corner its
    /// seam is at, where its tangent turns from `(−2, 1)` to `(2, 1)`.
    fn teardrop((lo, hi): (f64, f64)) -> Surface<f64> {
        let knots = |ks| geom_core::spline::KnotVector::clamped(ks, 2).unwrap();
        let control = [(0.0, 0.0), (2.0, 1.0), (2.0, -1.0), (0.0, 0.0)]
            .iter()
            .flat_map(|&(x, y)| [0.0, 0.5, 1.0].map(|z| Point3::new(x, y, z)))
            .collect();
        let us = vec![lo, lo, lo, lo + 0.5 * (hi - lo), hi, hi, hi];
        let vs = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(knots(us), knots(vs), control, vec![1.0; 12]).unwrap(),
        ))
    }

    /// How far `wall`'s normal is read to turn over a walk whose image is
    /// the line `u` from `from` to `to` along `v = 0`, its spans summed.
    fn turned(wall: &Surface<f64>, from: f64, to: f64) -> f64 {
        let floor = plane(Vec3::unit_z());
        let axis = line(-1.0, 1.0);
        let walk = WedgeWalk::along_edge(
            face(wall, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::AGAINST),
            &axis,
            0.0,
            1.0,
        );
        turned_on(walk, ((0.0, from), (1.0, to)))
    }

    /// How far `walk`'s plus face is read to turn, its spans summed, where
    /// its image is the line of `u` through two parameters' values along
    /// `v = 0`.
    fn turned_on(
        walk: WedgeWalk<'_, f64>,
        ((t0, from), (t1, to)): ((f64, f64), (f64, f64)),
    ) -> f64 {
        let knots = geom_core::spline::KnotVector::clamped(vec![t0, t0, t1, t1], 1).unwrap();
        let control = [from, to].map(|u| geom_core::Point2::new(u, 0.0)).to_vec();
        let image = geom::NurbsCurve2::new(knots, control, vec![1.0; 2]).unwrap();
        let image = crate::Pcurve::General(std::sync::Arc::new(image));
        let walk = walk
            .on_charts(Some(SideImage::derived(image)), None)
            .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
        let read = (*crate::CellResolution::LADDER.last().unwrap(), 1.0);
        walk.spans()
            .iter()
            .map(|span| {
                walk.face_turn(walk.plus, walk.images[0].as_ref(), span, read, band())
                    .map(turned_by)
                    .unwrap()
            })
            .sum()
    }

    /// **A span across a seam's crease carries the crease's turn**: the rim
    /// of a teardrop tube, smooth but for the corner its seam is at, turns
    /// there by what the two sides' tangents do, `(−2, 1)` and `(2, 1)`,
    /// where beside the seam it hardly turns.
    #[test]
    fn a_span_across_a_seams_crease_turns_by_it() {
        let wall = teardrop((0.0, 1.0));
        let turned = |from, to| turned(&wall, from, to);
        let across = turned(0.999, 1.001);
        let parts = turned(0.998, 0.999) + turned(1.001, 1.002);
        let corner = 2.0 * 2f64.atan();
        assert!(
            parts < 0.1 && corner <= across,
            "{across} of {corner}, {parts}"
        );
    }

    /// **A rim that starts on a creased seam reads its crease on every copy
    /// it is stated on.** The rim of a teardrop wall over the first fifth of
    /// its domain, stated in the domain and a period to each side, placed by
    /// [`crate::placed_on_net`]. On a domain no double holds the length of,
    /// the placed copy starts a rounding before the domain, and none of the
    /// rim is on the seam's other side.
    ///
    /// *Breaks if* the span's turn is charged the seam's corner for an end a
    /// rounding past the seam.
    #[test]
    fn a_placed_rim_beside_a_creased_seam_reads_its_crease() {
        use crate::pcurve_cache::closed_seam_rows::{line as image, on_wall};
        let unit = teardrop((0.0, 1.0));
        let carrier = on_wall(unit.spline_chart().unwrap(), (0.0, 0.0), (0.2, 0.0));
        let floor = plane(Vec3::unit_z());
        let mut unread = Vec::new();
        for (lo, hi) in [(0.0, 1.0), (0.1, 0.8), (0.1, 0.75), (-0.3, 0.4)] {
            let chart = teardrop((lo, hi));
            let length = hi - lo;
            for start in [lo, hi, lo - length] {
                let stated = image((start, 0.0), (start + 0.2 * length, 0.0));
                let stated = crate::Pcurve::General(std::sync::Arc::new(stated));
                let placed = crate::placed_on_net(&stated, (0.0, 1.0), &chart, band())
                    .unwrap()
                    .unwrap_or(stated);
                let from = placed.eval(0.0).x - lo;
                let walk = WedgeWalk::along_edge(
                    face(&chart, crate::FaceSense::ALONG),
                    face(&floor, crate::FaceSense::AGAINST),
                    &carrier,
                    0.0,
                    1.0,
                )
                .on_charts(Some(SideImage::derived(placed)), None)
                .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
                let reach = crate::ReachBounds::exact(fixture_lever(2.0));
                let read = edge_wedge_over(&walk, reach, band());
                if crease(read).is_none() {
                    unread.push(format!("[{lo}, {hi}] stated from {start}, {from:e} off"));
                }
            }
        }
        assert!(unread.is_empty(), "no crease read: {unread:#?}");
    }

    /// **A crease between two spans that both stop in its band is
    /// charged**: a rim across a teardrop's seam whose image is a rounding
    /// past the seam, or short of it, at a station. The two spans that meet
    /// there each reach the seam's band and no further, and the walk
    /// crosses the corner.
    ///
    /// *Breaks if* a span's end in a seam's band is left out where the walk
    /// goes on from it.
    #[test]
    fn a_crease_between_two_spans_that_stop_in_its_band_is_charged() {
        let wall = teardrop((0.0, 1.0));
        let axis = line(-1.0, 1.0);
        let floor = plane(Vec3::unit_z());
        let bare = WedgeWalk::along_edge(
            face(&wall, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::AGAINST),
            &axis,
            0.0,
            1.0,
        );
        let station = bare.spans()[1].ends[0].param();
        for off in [8.0 * f64::EPSILON, -8.0 * f64::EPSILON] {
            let (from, to) = (
                1.0 + off - 0.01 * station,
                1.0 + off + 0.01 * (1.0 - station),
            );
            let turn = turned(&wall, from, to);
            assert!(turn >= 2.0 * 2f64.atan(), "{off:e} off: {turn}");
        }
    }

    /// **A closed rim is charged a crease where it closes**: its image runs
    /// a rounding past the seam at the turn's end and starts as far past it
    /// a period back, so the rim crosses the corner there and has no end to
    /// leave out.
    #[test]
    fn a_closed_rim_is_charged_the_crease_it_closes_on() {
        let (wall, floor) = (teardrop((0.0, 1.0)), plane(Vec3::unit_z()));
        let circle = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let walk = WedgeWalk::around_circle(
            face(&wall, crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::AGAINST),
            &circle,
            core::num::NonZeroU32::new(8).unwrap(),
        );
        // The corner is what the turn is over that of an image that stops
        // short of the seam.
        let off = 8.0 * f64::EPSILON;
        let turn = |from: f64, to: f64| {
            turned_on(walk.clone(), ((0.0, from), (core::f64::consts::TAU, to)))
        };
        let (closing, within) = (turn(off, 1.0 + off), turn(off, 1.0 - 1e-4));
        assert!(
            closing - within >= 2.0 * 2f64.atan(),
            "{closing} over {within}"
        );
    }

    /// A bilinear chart: `A(u) = a0 + u·(a1 − a0)` along `v = 0` and
    /// `B(u)` likewise along `v = 1`, each row straight.
    fn bilinear(a: [Point3<f64>; 2], b: [Point3<f64>; 2]) -> Surface<f64> {
        let k = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = vec![a[0], b[0], a[1], b[1]];
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap(),
        ))
    }

    /// Two walls sharing a quarter of the unit circle, both turning with it,
    /// at the sine `lean` all along: the unit cylinder, and a spline wall
    /// leaning off it.
    fn turning_together(lean: f64) -> (Surface<f64>, Surface<f64>, geom::Curve3<f64>) {
        let row = |r: f64, z: f64| [(r, 0.0), (r, r), (0.0, r)].map(|(x, y)| Point3::new(x, y, z));
        let w = [1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0];
        let ku = || {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
        };
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let (foot, top) = (row(1.0, 0.0), row(1.0 + lean, (1.0 - lean * lean).sqrt()));
        let control = (0..3).flat_map(|i| [foot[i], top[i]]).collect();
        let weights = w.iter().flat_map(|&w| [w, w]).collect();
        let wall = Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku(), kv, control, weights).unwrap(),
        ));
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let edge = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(ku(), foot.to_vec(), w.to_vec()).unwrap(),
        ));
        (cylinder, wall, edge)
    }

    /// **A walk that spends a cap holds it, and its verdict is the one it
    /// gives a span no bound carries**: two walls turning together, whose
    /// normals turn by far more over a span than the sine they meet at. At
    /// `0.5` the spans carry; at `0.03` each takes halvings enough that the
    /// walk's stations run out; at `0.003` the first runs out of its own.
    #[test]
    fn walls_turning_together_say_which_cap_of_the_walk_ran_out() {
        for (lean, want) in [
            (0.5, None),
            (0.03, Some(SpanCap::Stations)),
            (0.003, Some(SpanCap::Halvings)),
        ] {
            let (cylinder, wall, edge) = turning_together(lean);
            let row = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
            let walk = WedgeWalk::along_edge(
                face(&wall, crate::FaceSense::ALONG),
                face(&cylinder, crate::FaceSense::ALONG),
                &edge,
                0.0,
                1.0,
            )
            .on_rows(Some(row), None)
            .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
            let stations = crease(stations_over(&walk));
            assert!(stations.is_some(), "{lean}: every station reads one crease");
            let reach = crate::ReachBounds::exact(fixture_lever(1.0));
            let read = edge_wedge_over(&walk, reach, band());
            let Some(want) = want else {
                assert_eq!(crease(read), stations, "{lean}: the spans carry it");
                continue;
            };
            let WedgeVerdict::InBand(stop) = read else {
                panic!("{lean}: a walk out of its cap decides nothing: {read:?}")
            };
            assert_eq!(stop.rung(), WedgeRung::Span, "{lean}: {stop:?}");
            assert_eq!(stop.ran_out(), Some(want.ran_out()), "{lean}: {stop:?}");
            assert!(!stop.diag().margin.is_invalid(), "{lean}: {stop:?}");
        }
    }

    /// **A turn that is never bounded names no cap**: the walls of the row
    /// above with no reader of a chart's bounds, unread however often the
    /// span is cut. Mutant: every walk past the halvings told as the cap.
    #[test]
    fn a_turn_never_bounded_names_no_cap() {
        let (cylinder, wall, edge) = turning_together(0.003);
        let row = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        let walk = WedgeWalk::along_edge(
            face(&wall, crate::FaceSense::ALONG),
            face(&cylinder, crate::FaceSense::ALONG),
            &edge,
            0.0,
            1.0,
        )
        .on_rows(Some(row), None);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let read = edge_wedge_over(&walk, reach, band());
        let WedgeVerdict::InBand(stop) = read else {
            panic!("an unbounded turn decides nothing: {read:?}")
        };
        assert_eq!(stop.rung(), WedgeRung::Span, "{stop:?}");
        assert!(stop.diag().margin.is_invalid(), "{stop:?}");
        assert_eq!(stop.ran_out(), None, "{stop:?}");
    }

    /// **A span whose carrier turns past the dihedral's sign is not
    /// covered.** Two flat faces, a spline floor and a standing plane,
    /// read along an arc of the unit circle on the floor: their normals
    /// never turn, so only the carrier's tangent moves the sine, which
    /// reads `sin(θ₀ − θ)`. With the sign's zero `θ₀` at `0.02`, inside the arc's first span, every station
    /// reads one crease and the walk escalates at the first station's
    /// span; with the zero `0.7` before the arc starts, the sign holds and
    /// the crease certifies. A bound that left out the tangent's turn
    /// (`Θ`) would certify both.
    #[test]
    fn a_span_whose_carrier_turns_past_the_sign_is_not_covered() {
        let floor = flat_square();
        let arc = circle_from(0.0);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let walk_over = |zero: f64| {
            // `n₊ × n₋` is `(cos θ₀, sin θ₀, 0)`, so `x = sin(θ₀ − θ)`.
            let wall = plane(Vec3::new(zero.sin(), -zero.cos(), 0.0));
            let walk = WedgeWalk::along_edge(
                face(&floor, crate::FaceSense::ALONG),
                face(&wall, crate::FaceSense::ALONG),
                &arc,
                0.0,
                0.9,
            )
            .on_charts(Some(SideImage::derived(circle_on_square(0.0))), None)
            .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
            (
                crease(stations_over(&walk)),
                edge_wedge_over(&walk, reach, band()),
            )
        };
        let (stations, turned) = walk_over(0.02);
        assert!(stations.is_some(), "every station reads one crease");
        match turned {
            WedgeVerdict::InBand(stop) => {
                assert_eq!(stop.rung(), WedgeRung::Span, "{stop:?}");
                assert_eq!(stop.station(), Some(1), "{stop:?}");
                assert!(!stop.diag().margin.is_invalid(), "a margin read: {stop:?}");
            }
            other => panic!("a tangent turned past the sign certified: {other:?}"),
        }
        let (stations, held) = walk_over(-0.7);
        assert!(stations.is_some());
        assert_eq!(crease(held), stations, "a sign that holds certifies");
    }

    /// **The same on a closed spline, wherever the arc lies along its
    /// loop**: run back, past its turn's end and across it, the arc of
    /// the unit circle turns as far, so the zero inside its first span is
    /// refused there too. A length read off the loop's stored opening is
    /// zero in all three, and certifies it.
    #[test]
    fn a_closed_splines_span_that_turns_past_the_sign_is_not_covered() {
        let tau = core::f64::consts::TAU;
        // The unit circle as a periodic cubic, its parameter the angle.
        let n = 16u32;
        let step = tau / f64::from(n);
        let radius = 3.0 / (2.0 + step.cos());
        let angles: Vec<f64> = (0..n).map(|i| step * f64::from(i)).collect();
        let control = angles
            .iter()
            .map(|a| Point3::new(radius * a.cos(), radius * a.sin(), 0.0))
            .collect();
        let hoop = geom::PeriodicNurbs3::new(3, angles, control, tau).unwrap();
        let floor = plane(Vec3::unit_z());
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        for (what, turn, spline, start) in [
            ("in the base turn", 1.0, hoop.clone(), 0.2),
            ("across the turn's end", 1.0, hoop.clone(), tau - 0.05),
            ("past the turn", 1.0, hoop.clone(), tau + 0.2),
            ("run back", -1.0, hoop.reversed(), -1.5),
        ] {
            let arc = geom::Curve3::Periodic(std::sync::Arc::new(spline));
            // The arc at `t` stands at the angle `turn·t`.
            let walk_over = |ahead: f64| {
                let zero = turn * (start + ahead);
                let wall = plane(Vec3::new(zero.sin(), -zero.cos(), 0.0));
                let walk = WedgeWalk::along_edge(
                    face(&floor, crate::FaceSense::ALONG),
                    face(&wall, crate::FaceSense::ALONG),
                    &arc,
                    start,
                    start + 0.9,
                );
                (
                    crease(stations_over(&walk)),
                    edge_wedge_over(&walk, reach, band()),
                )
            };
            let (stations, turned) = walk_over(0.02);
            assert!(stations.is_some(), "{what}: every station reads one crease");
            assert!(
                matches!(&turned, WedgeVerdict::InBand(stop) if stop.rung() == WedgeRung::Span),
                "{what}: a tangent turned past the sign: {turned:?}"
            );
            let (stations, held) = walk_over(-0.7);
            assert!(stations.is_some(), "{what}");
            assert_eq!(
                crease(held),
                stations,
                "{what}: a sign that holds certifies"
            );
        }
    }

    /// **A span whose normal turns past the dihedral's sign is not
    /// covered.** A ruled wall on the floor along the `x` axis leans
    /// across it by `z = x − 0.05` at its far row, so its dihedral with
    /// the floor is negative before `x = 0.05` and positive after: every
    /// station, the first at `x = 0.125`, reads one crease. The wall's
    /// twist bounds its normal's turn over the first span by more than
    /// the first station's sine, so the walk escalates at that station's
    /// span and certifies nothing; the same wall leaning by `z = x + 0.05`,
    /// whose sign holds, certifies its crease. The floor is a cylinder of
    /// radius 10 holding the axis as a ruling, outward `+z` along it, which
    /// no identity reaches beside a spline chart; on the plane `z = 0` in
    /// its place the row's reading finds the turn itself.
    #[test]
    fn a_span_whose_normal_turns_past_the_sign_is_not_covered() {
        let floor = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, -10.0), Vec3::unit_x(), Vec3::unit_z()),
            radius: geom::Radius::fixture(10.0, geom_core::Tol::witness()),
        };
        let flat = plane(Vec3::unit_z());
        let edge = line(0.0, 1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let walk_on = |floor: &Surface<f64>, lean: f64| {
            let wall = bilinear(
                [Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
                [
                    Point3::new(0.0, 1.0, -lean),
                    Point3::new(1.0, 1.0, 1.0 - lean),
                ],
            );
            let image = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
            let walk = WedgeWalk::along_edge(
                face(&wall, crate::FaceSense::ALONG),
                face(floor, crate::FaceSense::ALONG),
                &edge,
                0.0,
                1.0,
            )
            .on_rows(Some(image), None)
            .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
            (
                crease(stations_over(&walk)),
                edge_wedge_over(&walk, reach, band()),
            )
        };
        let walk_over = |lean: f64| walk_on(&floor, lean);
        let (stations, turned) = walk_over(0.05);
        assert!(stations.is_some(), "every station reads one crease");
        match turned {
            WedgeVerdict::InBand(stop) => {
                assert_eq!(stop.rung(), WedgeRung::Span, "{stop:?}");
                assert_eq!(stop.station(), Some(1), "{stop:?}");
                assert!(!stop.diag().margin.is_invalid(), "a margin read: {stop:?}");
            }
            other => panic!("a turn past the sign certified: {other:?}"),
        }
        let (stations, held) = walk_over(-0.05);
        assert!(stations.is_some());
        assert_eq!(crease(held), stations, "a sign that holds certifies");
        let (_, exact) = walk_on(&flat, 0.05);
        assert!(
            matches!(exact, WedgeVerdict::Mixed(MixedStations::Turn { .. })),
            "the row on the plane turns: {exact:?}"
        );
        let (stations, held) = walk_on(&flat, -0.05);
        assert_eq!(
            crease(held),
            stations,
            "on the plane a sign that holds certifies"
        );
    }

    /// A bound from above read on first ask.
    struct Far(geom_core::Lever<f64>);

    impl crate::ReadAbove<f64> for Far {
        fn above(&self) -> Option<geom_core::Lever<f64>> {
            Some(self.0)
        }
    }

    /// **A touch is decided at the reach's bound from above** (C7, D1),
    /// as a station's is. The wavy wall leaning by half the zero band on
    /// its row's spline floor, both `10³` wide, reads a sine of zero at every
    /// station. With the reach known exactly at `10³`, the sine between the stations is
    /// a crossing there and the edge turns. With the reach known from
    /// below at `1` and from above at `10³`, the same sine is within the
    /// band at the bound from below and past it at the bound from above: a
    /// straddle, refused as a station's straddle is, and never a seam.
    #[test]
    fn a_touch_is_decided_at_the_reachs_bound_from_above() {
        let floor = wavy_floor(1e3);
        let edge = line(0.0, 1.0);
        let image = || crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        let wall = wavy_wall_out(1e3, 0.5 * band().zero(), 1e-3);
        let walk = WedgeWalk::along_edge(
            face(&wall, crate::FaceSense::of_same_sense(true)),
            face(&floor, crate::FaceSense::of_same_sense(false)),
            &edge,
            0.0,
            1.0,
        )
        .on_rows(Some(image()), Some(image()))
        .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
        let far = Far(fixture_lever(1e3));
        let lazy = edge_wedge_over(
            &walk,
            crate::ReachBounds::lazy(fixture_lever(1.0), &far),
            band(),
        );
        let exact = edge_wedge_over(&walk, crate::ReachBounds::exact(fixture_lever(1e3)), band());
        assert!(
            matches!(exact, WedgeVerdict::Mixed(MixedStations::Turn { .. })),
            "{exact:?}"
        );
        assert!(
            matches!(
                lazy,
                WedgeVerdict::InBand(e)
                    if e.rung() == WedgeRung::Span
                        && e.diag().predicate == ContactRead::TouchStraddle.erased()
            ),
            "{lazy:?}"
        );
    }

    /// The fillet mitre: two unit cylinders about the x and the y axes,
    /// meeting along the ellipse `(cos θ, cos θ, sin θ)` in the plane
    /// `x = y`, which runs up to the point `(0, 0, 1)` where both are
    /// tangent to the plane `z = 1`.
    fn mitre() -> (Surface<f64>, Surface<f64>, geom::Curve3<f64>) {
        let cylinder = |axis: Vec3<f64>, u: Vec3<f64>| Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, u),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let ellipse = geom::Curve3::ellipse(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0).normalize(),
            geom_core::Size::fixture(2.0_f64.sqrt()),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 1.0, 0.0).normalize(),
        )
        .unwrap();
        (
            cylinder(Vec3::unit_x(), Vec3::unit_z()),
            cylinder(Vec3::unit_y(), Vec3::unit_z()),
            ellipse,
        )
    }

    /// **A crease may close at an end of its edge** (C7). The fillet mitre's
    /// sine falls to zero at the corner where both cylinders are tangent to
    /// the top face, linearly in the angle, so check 4 reads the crease of a
    /// stretch past it: the faces close flat, their outward normals one
    /// there. With one face turned they close folded at that corner, the
    /// vertex's tie, and the edge still reads its crease, never a turn: the
    /// vertex reads the tie, and the faces open from it.
    #[test]
    fn a_fillet_mitre_closes_flat_at_its_corner() {
        let (a, b, ellipse) = mitre();
        let quarter = core::f64::consts::FRAC_PI_2;
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        for (what, sense_b) in [("flat", true), ("folded", false)] {
            for (t0, t1) in [(0.0, quarter), (quarter, 2.0 * quarter)] {
                let walk = WedgeWalk::along_edge(
                    face(&a, crate::FaceSense::of_same_sense(true)),
                    face(&b, crate::FaceSense::of_same_sense(sense_b)),
                    &ellipse,
                    t0,
                    t1,
                );
                let read = edge_wedge_over(&walk, reach, band());
                let WedgeVerdict::Crease {
                    convexity, short, ..
                } = read
                else {
                    panic!("{what}, from {t0}: {read:?}");
                };
                assert!(short, "{what}, from {t0}");
                let opens = walk.opens_where_folded(convexity, reach, band());
                assert_eq!(opens, Ok(()), "{what}, from {t0}");
            }
        }
        let class = crate::dihedral::pair_contact_class(
            &a,
            &b,
            &ellipse,
            (0.0, quarter),
            false,
            reach,
            band(),
        );
        assert!(matches!(class, Ok(())), "{class:?}");
    }
}

/// **A cone's ruling is read at D1's arm, piece by piece** (C7: the
/// tangency band is the same angle at a point and over a stretch). The
/// cone has half-angle 0.5 and its apex at the origin; a plane through
/// the apex is turned by `θ` about the ruling `(sin α, 0, cos α)`, at
/// reach 1 in the witness band. D1 meters `sin θ · r(t)`, `r` the
/// parallel radius, `0.479·t` along the ruling; the reader decides the
/// same margin over each piece of its cover. The angles are review
/// delta2's at `ε = 1e-9`, scaled with the run's ε ([`tilt`]).
#[cfg(test)]
mod cone_ruling_rows {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use geom::Surface;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Point3, Vec3};

    const ALPHA: f64 = 0.5;

    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).unwrap()
    }

    /// The angle whose sine is `sine` at `ε = 1e-9`, scaled with the run's
    /// ε, so every margin keeps its place against the band.
    fn tilt(sine: f64) -> f64 {
        (sine * band().zero() / 1e-9).asin()
    }

    fn reach() -> crate::ReachBounds<'static, f64> {
        crate::ReachBounds::exact(fixture_lever(1.0))
    }

    fn cone() -> Surface<f64> {
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(ALPHA),
        ))
    }

    /// The cone's ruling in the `xz` plane, from its apex.
    fn ruling() -> geom::Curve3<f64> {
        let (s, c) = ALPHA.sin_cos();
        geom::Curve3::line(
            Point3::new(0.0, 0.0, 0.0),
            geom::stated_direction(Vec3::new(s, 0.0, c)),
        )
    }

    /// The plane tangent to the cone along the ruling, turned by `theta`
    /// about it.
    fn plane(theta: f64) -> Surface<f64> {
        let (sa, ca) = ALPHA.sin_cos();
        let (st, ct) = theta.sin_cos();
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(ca * ct, st, -sa * ct),
                Vec3::new(sa, 0.0, ca),
            ),
        }
    }

    /// What D1 reads at each of `ts`: `S` smooth, `T` a corner, `E` an
    /// escalation.
    fn d1(s1: &Surface<f64>, s2: &Surface<f64>, carrier: &geom::Curve3<f64>, ts: &[f64]) -> String {
        ts.iter()
            .map(|&t| {
                match crate::dihedral::classify_dihedral(s1, s2, carrier.eval(t), reach(), band()) {
                    Ok(crate::Dihedral::Tangent(_)) => 'S',
                    Ok(crate::Dihedral::Corner(_)) => 'T',
                    Err(_) => 'E',
                }
            })
            .collect()
    }

    /// The reader's class over `span`, read as a touch, then as a crease.
    fn reader(
        s1: &Surface<f64>,
        s2: &Surface<f64>,
        carrier: &geom::Curve3<f64>,
        span: (f64, f64),
    ) -> [Result<(), ContactRefusal>; 2] {
        [true, false].map(|tangency| {
            crate::dihedral::pair_contact_class(s1, s2, carrier, span, tangency, reach(), band())
        })
    }

    fn must_carry(
        s1: &Surface<f64>,
        s2: &Surface<f64>,
        carrier: &geom::Curve3<f64>,
        (t0, t1): (f64, f64),
    ) -> crate::MustCarryVerdict {
        crate::dihedral::must_carry_over_edge(s1, s2, carrier, t0, t1, reach(), band())
    }

    /// **P1, P2: a ruling D1 reads tangent at every point reads a touch.**
    /// Over `(1e-4, 1e-3)` the margin is at most `sin θ · 4.8e-4`, within
    /// ε at `θ = 1e-7` and `3.3e-7` (`0.05ε` and `0.16ε`): D1 reads
    /// smooth at every station, and so must the reader. Red where the
    /// ruling is levered at the reach (a crossing, the touch read
    /// contrary), and where must-carry refuses the edge at its span.
    #[test]
    fn a_ruling_near_the_apex_within_the_band_reads_a_touch() {
        let (cone, carrier) = (cone(), ruling());
        let span = (1e-4, 1e-3);
        for theta in [tilt(1e-7), tilt(3.3e-7)] {
            let plane = plane(theta);
            let stations = d1(&cone, &plane, &carrier, &[1e-4, 5.5e-4, 1e-3]);
            assert_eq!(stations, "SSS", "D1 at θ = {theta}");
            let [touch, crease] = reader(&cone, &plane, &carrier, span);
            assert!(
                matches!(touch, Ok(())),
                "the touch at θ = {theta}: {touch:?}"
            );
            assert!(
                matches!(crease, Err(ContactRefusal::Contrary { crossing: false })),
                "a crease read is refuted at θ = {theta}: {crease:?}"
            );
            let verdict = must_carry(&cone, &plane, &carrier, span);
            assert!(
                matches!(
                    verdict,
                    crate::MustCarryVerdict::UnderDetermined
                        | crate::MustCarryVerdict::JetDeterminate
                ),
                "must-carry at θ = {theta}: {verdict:?}"
            );
        }
    }

    /// **P4: a crease that reaches the apex is decided.** At `θ = 0.5` over
    /// `(0, 1)` the arm closes at the apex, so no piece touching it is past
    /// the band; the margin leans to the crease's side there, or is within ε.
    /// Red where the arm is bounded over the whole edge (unread), and where a
    /// piece short of the band refutes the crease.
    #[test]
    fn a_crease_to_the_apex_is_decided() {
        let (cone, carrier, plane) = (cone(), ruling(), plane(0.5));
        let span = (0.0, 1.0);
        assert_eq!(d1(&cone, &plane, &carrier, &[0.25, 0.5, 1.0]), "TTT");
        let [touch, crease] = reader(&cone, &plane, &carrier, span);
        assert!(crease.is_ok(), "the crease read: {crease:?}");
        assert!(
            matches!(touch, Err(ContactRefusal::Contrary { crossing: true })),
            "a touch read is refuted: {touch:?}"
        );
        let verdict = must_carry(&cone, &plane, &carrier, span);
        assert_eq!(verdict, crate::MustCarryVerdict::Transverse);
        let walk = WedgeWalk::along_edge(
            crate::SideFace {
                surface: &cone,
                sense: crate::FaceSense::ALONG,
            },
            crate::SideFace {
                surface: &plane,
                sense: crate::FaceSense::ALONG,
            },
            &carrier,
            span.0,
            span.1,
        );
        let wedge = edge_wedge_over(&walk, reach(), band());
        assert!(
            matches!(wedge, WedgeVerdict::Crease { .. }),
            "check 4: {wedge:?}"
        );
    }

    /// **P5: a cylinder's ruling reads as the cone's does away from its
    /// apex.** A cylinder of radius `1e-3` and a plane turned by `1e-7`
    /// about its ruling: the margin is `1e-10` everywhere, a touch at
    /// every station and over the whole edge.
    #[test]
    fn a_cylinders_ruling_within_the_band_reads_a_touch() {
        let r = 1e-3;
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let carrier = geom::Curve3::line(
            Point3::new(r, 0.0, 0.0),
            geom::stated_direction(Vec3::unit_z()),
        );
        let theta = tilt(1e-7);
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(r, 0.0, 0.0),
                Vec3::new(theta.cos(), theta.sin(), 0.0),
                Vec3::unit_z(),
            ),
        };
        let span = (0.0, 1.0);
        assert_eq!(d1(&cylinder, &plane, &carrier, &[0.0, 0.5, 1.0]), "SSS");
        let [touch, _] = reader(&cylinder, &plane, &carrier, span);
        assert!(matches!(touch, Ok(())), "the touch: {touch:?}");
        let verdict = must_carry(&cylinder, &plane, &carrier, span);
        assert!(
            matches!(
                verdict,
                crate::MustCarryVerdict::UnderDetermined | crate::MustCarryVerdict::JetDeterminate
            ),
            "must-carry: {verdict:?}"
        );
    }
}

/// **A crease's ends, on real faces** (C7): what an edge reads where its
/// faces stay within the band beside an end, by the fold, the must-carry
/// rule and the reader, at every scalar. The slopes are stated at
/// `ε = 1e-9` and scaled with the run's ε, so every margin keeps its place
/// against the band.
#[cfg(test)]
mod a_crease_beside_its_ends {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use core::fmt::Debug;
    use geom::{Curve3, Surface};
    use geom_core::{Interval, Point3, Sym, Vec3};

    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).unwrap()
    }

    fn c<T: Real>(x: f64) -> T {
        T::from_f64(x)
    }

    fn v<T: Real>(x: f64, y: f64, z: f64) -> Vec3<T> {
        Vec3::new(c(x), c(y), c(z))
    }

    /// `x` at `ε = 1e-9`, at the run's.
    fn scaled(x: f64) -> f64 {
        x * band().zero() / 1e-9
    }

    /// A pair of faces and a carrier they meet along.
    type Pair<T> = ([Surface<T>; 2], Curve3<T>);

    /// Two unit cylinders whose axes are `tilt` apart, and the circle they
    /// meet along to within `tilt²/8`: at the parameter `t` the sine
    /// between them is `sin tilt · cos t`, zero at the tangent point
    /// `π/2`.
    fn cylinders<T: Decide>(tilt: f64) -> Pair<T> {
        let (s, k) = (tilt / 2.0).sin_cos();
        let cylinder = |s: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(c(0.0), c(0.0), c(0.0)),
                v(s, 0.0, k),
                v(0.0, 1.0, 0.0),
            ),
            radius: geom::Radius::fixture(c(1.0), geom_core::Tol::witness()),
        };
        let circle = Curve3::circle(
            Point3::new(c(0.0), c(0.0), c(0.0)),
            v(0.0, 0.0, 1.0),
            geom_core::Size::fixture(c(1.0)),
            v(1.0, 0.0, 0.0),
        );
        ([cylinder(s), cylinder(-s)], circle)
    }

    /// A cone of half-angle 0.5 and a plane through its apex, turned by the
    /// angle of sine `sine` about a ruling, and that ruling from the apex:
    /// the margin along it is `sine · 0.479·t`.
    fn ruling<T: Decide>(sine: f64) -> Pair<T> {
        let ((sa, ca), (st, ct)) = (0.5_f64.sin_cos(), sine.asin().sin_cos());
        let apex = Point3::new(c(0.0), c(0.0), c(0.0));
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(apex, v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            geom::ConeSlope::fixture_half_angle(c(0.5)),
        ));
        let plane = Surface::Plane {
            frame: geom::Frame::new(apex, v(ca * ct, st, -sa * ct), v(sa, 0.0, ca)),
        };
        let carrier = Curve3::line(apex, geom_core::UnitVec3::along(v(sa, 0.0, ca)));
        ([cone, plane], carrier)
    }

    /// Whether the fold, the must-carry rule and the reader each read the
    /// pair a crease over `span`.
    fn creases<T: Decide + Debug>(([a, b], carrier): &Pair<T>, (t0, t1): (f64, f64)) -> [bool; 3] {
        let reach = crate::ReachBounds::exact(geom_core::test_support::fixture_lever(T::one()));
        let (t0, t1) = (c(t0), c(t1));
        let side = |surface| crate::SideFace {
            surface,
            sense: crate::FaceSense::ALONG,
        };
        let walk = WedgeWalk::along_edge(side(a), side(b), carrier, t0, t1);
        let wedge = edge_wedge_over(&walk, reach, band());
        let must = crate::must_carry_over_edge(a, b, carrier, t0, t1, reach, band());
        let read =
            crate::dihedral::pair_contact_class(a, b, carrier, (t0, t1), false, reach, band());
        [
            matches!(wedge, WedgeVerdict::Crease { .. }),
            matches!(must, crate::MustCarryVerdict::Transverse),
            read.is_ok(),
        ]
    }

    /// Asserts it of `pair`.
    fn reads<T: Decide + Debug>(pair: Pair<T>, span: (f64, f64), crease: bool, what: &str) {
        assert_eq!(creases::<T>(&pair, span), [crease; 3], "{what}");
    }

    /// Whether the fold reads `pair` a crease over `span`, what it logs of
    /// it, and whether it left a decision open.
    fn logged<T: Decide>(
        ([a, b], carrier): &Pair<T>,
        (t0, t1): (T, T),
    ) -> (bool, Vec<(geom_core::Predicate, geom_core::Sign)>, bool) {
        let reach = crate::ReachBounds::exact(geom_core::test_support::fixture_lever(T::one()));
        let side = |surface| crate::SideFace {
            surface,
            sense: crate::FaceSense::ALONG,
        };
        let walk = WedgeWalk::along_edge(side(a), side(b), carrier, t0, t1);
        let bracket = geom_core::k_stats::Bracket::open();
        let wedge = edge_wedge_over(&walk, reach, band());
        let log = bracket.finish();
        (
            matches!(wedge, WedgeVerdict::Crease { .. }),
            log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
            !log.escalations.is_empty(),
        )
    }

    /// **A station the box leaves open is on no record of a proved crease**:
    /// cylinders of rising tilt from their tangent point to about a radian on,
    /// the far end a box a twentieth of a radian wide. At some tilts the first
    /// stations are decided corners at the member and not over the box, and
    /// the two read one crease and record alike, with nothing left open, so
    /// that a drive certifies the box. Red where a station's escalation or a
    /// station's sign is on the crease's log.
    #[test]
    fn a_box_whose_stations_stay_open_records_what_its_member_does() {
        let tangent = core::f64::consts::FRAC_PI_2;
        for k in 0..16 {
            let tilt = scaled(7.5e-8 * 1.015_f64.powi(k));
            let at = (tangent, tangent + 1.05);
            let member = logged(&cylinders::<f64>(tilt), at);
            let far = Interval::from_bounds(tangent + 1.0, tangent + 1.05);
            let boxed = logged(&cylinders::<Interval>(tilt), (c(tangent), far));
            assert_eq!(member, boxed, "{tilt}");
            let (crease, _, open) = boxed;
            assert!(crease && !open, "{tilt}");
        }
    }

    /// **A proved crease is compared with every station that decides a
    /// corner**, whichever reads the other way: of three stations of two
    /// crossing planes, one read across a face turned over. Red where the
    /// comparison is dropped, and where the first corner alone is compared.
    #[test]
    #[allow(clippy::panic)]
    fn a_crease_is_compared_with_every_station_that_decides() {
        let plane = |n: [f64; 3]| {
            let o = Point3::new(0.0, 0.0, 0.0);
            let ([x, y, z], along) = (n, Vec3::unit_y());
            Surface::Plane {
                frame: geom::Frame::new(o, Vec3::new(x, y, z), along),
            }
        };
        let (floor, wall, turned) = (
            plane([0.0, 0.0, 1.0]),
            plane([1.0, 0.0, 0.0]),
            plane([-1.0, 0.0, 0.0]),
        );
        let carrier = Curve3::line(
            Point3::new(0.0, 0.0, 0.0),
            geom::stated_direction(Vec3::unit_y()),
        );
        let side = |surface| crate::SideFace {
            surface,
            sense: crate::FaceSense::ALONG,
        };
        let walk = WedgeWalk::along_edge(side(&floor), side(&wall), &carrier, 0.0, 1.0);
        let over = WedgeWalk::along_edge(side(&floor), side(&turned), &carrier, 0.0, 1.0);
        let reach = crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0));
        let right = read_stations(&walk, reach, band()).unwrap();
        let wrong = read_stations(&over, reach, band()).unwrap();
        let WedgeVerdict::Crease { convexity, .. } = edge_wedge_over(&walk, reach, band()) else {
            panic!("two crossing planes are a crease");
        };
        let contradicted = |stations: Vec<StationRead<'_, f64>>| {
            walk.contradicted(convexity, stations.into_iter(), reach, band())
        };
        assert!(!contradicted(right.clone()));
        for at in 0..right.len() {
            let mut stations = right.clone();
            stations[at] = wrong[at];
            assert!(contradicted(stations), "at station {at}");
        }
    }

    /// **Edges the same to within ε read the same** (PR 9884's case). Two
    /// unit cylinders 1e-6 rad apart: from 0.9 mm before their tangent
    /// point (the faces lean `0.9ε` against the crease there), from it, and
    /// from 0.9 mm past it, each to a radian on, one crease closing at its
    /// start. From 1.5 mm before (`1.5ε`) and from 20 mm before (`20ε`, a
    /// decided lean) it is none. Red where the start is read by its sign,
    /// where a lean past ε is conceded, or where one is dropped by the fold
    /// alone.
    fn edges_the_same_within_eps_read_one_crease_at<T: Decide + Debug>() {
        let tangent = core::f64::consts::FRAC_PI_2;
        for before in [0.9e-3, 0.0, -0.9e-3] {
            let span = (tangent - before, tangent + 1.0);
            let what = format!("{before} before");
            reads::<T>(cylinders(scaled(1e-6)), span, true, &what);
        }
        for before in [1.5e-3, 20e-3] {
            let span = (tangent - before, tangent + 1.0);
            let what = format!("{before} before");
            reads::<T>(cylinders(scaled(1e-6)), span, false, &what);
        }
    }

    #[test]
    fn edges_the_same_within_eps_read_one_crease() {
        edges_the_same_within_eps_read_one_crease_at::<f64>();
        edges_the_same_within_eps_read_one_crease_at::<Interval>();
    }

    /// The same at the symbolic scalars.
    #[test]
    fn edges_the_same_within_eps_read_one_crease_symbolically() {
        edges_the_same_within_eps_read_one_crease_at::<Sym<f64>>();
        edges_the_same_within_eps_read_one_crease_at::<Sym<Interval>>();
    }

    /// **How long the faces stay in the band is read by nothing.** The
    /// margin of cylinders `2e-8` rad apart grows to `17ε` over a radian,
    /// so it is within ε for 5 cm and short of decided for half of it, past
    /// the first of the cover's eight cuts and the first stations. Where it
    /// grows to `11.8ε` over the quarter turn, only the last stations are
    /// decided. Up to `9.6ε` it is no crease. Red where an end's stretch is
    /// read within one cut, or at its length.
    fn a_crease_that_opens_slowly_is_one_at<T: Decide + Debug>() {
        let tangent = core::f64::consts::FRAC_PI_2;
        for (tilt, turn, crease) in [
            (2e-8, 1.0, true),
            (1.18e-8, tangent, true),
            (9.6e-9, tangent, false),
        ] {
            let pair = format!("{tilt} rad");
            let span = (tangent, tangent + turn);
            reads::<T>(cylinders(scaled(tilt)), span, crease, &pair);
        }
    }

    #[test]
    fn a_crease_that_opens_slowly_is_one() {
        a_crease_that_opens_slowly_is_one_at::<f64>();
        a_crease_that_opens_slowly_is_one_at::<Interval>();
    }

    /// The same at the symbolic scalars.
    #[test]
    fn a_crease_that_opens_slowly_is_one_symbolically() {
        a_crease_that_opens_slowly_is_one_at::<Sym<f64>>();
        a_crease_that_opens_slowly_is_one_at::<Sym<Interval>>();
    }

    /// **Cutting off a crease's shallow start leaves the crease.** Along the
    /// cone's ruling only the arm closes. At `1e-3` rad
    /// the ruling from 1 µm to 1 m is the crease the whole one is; so is it
    /// at `3.3e-7` rad from 1 mm, within ε for its first 5 mm; and at
    /// `2.19e-8` rad, whose margin is `10.5ε` at its end and undecided at
    /// every station. Red, the
    /// last, where the fold needs a station that reads a corner.
    fn a_crease_cut_short_of_the_apex_is_one_at<T: Decide + Debug>() {
        for (sine, from) in [
            (1e-3, 0.0),
            (1e-3, 1e-6),
            (3.3e-7, 0.0),
            (3.3e-7, 1e-3),
            (2.19e-8, 0.0),
        ] {
            let what = format!("{sine} from {from}");
            let sine = scaled(sine).min(1.0);
            reads::<T>(ruling(sine), (from, 1.0), true, &what);
        }
        let shallow = ruling(scaled(1.9e-8));
        reads::<T>(shallow, (0.0, 1.0), false, "9.1ε at its end");
    }

    #[test]
    fn a_crease_cut_short_of_the_apex_is_one() {
        a_crease_cut_short_of_the_apex_is_one_at::<f64>();
        a_crease_cut_short_of_the_apex_is_one_at::<Interval>();
    }

    /// The same at the symbolic scalars.
    #[test]
    fn a_crease_cut_short_of_the_apex_is_one_symbolically() {
        a_crease_cut_short_of_the_apex_is_one_at::<Sym<f64>>();
        a_crease_cut_short_of_the_apex_is_one_at::<Sym<Interval>>();
    }
}

#[cfg(test)]
mod a_crease_within_a_bracketed_reach {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use geom::Surface;
    use geom_core::spline::KnotVector;
    use geom_core::{Interval, Point3, Tol, Vec3};

    /// **A crease between the reach's two ends is logged alike.** A
    /// rational wall creased 1 above the edge it stands on: the witness's
    /// reach is past the crease, so it reads no arm, and the box's reach
    /// straddles it. Either lane decides no touch, leaves the crossing
    /// unread, and escalates on it. Red where the box's arm is read over the
    /// reach's lower end alone: the box decides the crossing the witness
    /// leaves unread. Red too where the unread crossing is not logged.
    #[test]
    fn a_crease_between_the_reachs_ends_is_logged_alike() {
        fn over<T: Decide>(
            reach: T,
            lane: impl crate::NurbsLaneOf<T>,
        ) -> (String, Vec<String>, Vec<geom_core::Predicate>) {
            let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
            let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let prof = [(0.0, 0.0), (0.0, 0.5), (0.0, 1.0), (0.5, 1.5), (1.0, 2.0)];
            let w = [1.0, 0.8, 1.0, 0.8, 1.0];
            let (mut c, mut ws) = (vec![], vec![]);
            for x in [-1.0, 1.0] {
                for (k, (y, z)) in prof.iter().enumerate() {
                    c.push(Point3::new(x, *y, *z));
                    ws.push(w[k]);
                }
            }
            let t = T::from_f64;
            let chart = geom::NurbsSurface::new(ku, kv, c, ws)
                .unwrap()
                .fixture_at(t);
            let wall = Surface::Nurbs(std::sync::Arc::new(chart));
            let floor = Surface::Plane {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x())
                    .fixture_at(t),
            };
            let edge = geom::Curve3::line(
                Point3::new(-0.05, 0.0, 0.0),
                geom::stated_direction(Vec3::unit_x()),
            )
            .fixture_at(geom_core::lift::Embed);
            let image = crate::Pcurve::iso_row(t(0.0), (t(0.475), t(0.525)), (t(0.0), t(0.1)));
            let sense = crate::FaceSense::ALONG;
            let walk = WedgeWalk::along_edge(
                crate::SideFace {
                    surface: &wall,
                    sense,
                },
                crate::SideFace {
                    surface: &floor,
                    sense,
                },
                &edge,
                t(0.0),
                t(0.1),
            )
            .on_rows(Some(image), None)
            .bounded_by(Some(lane));
            let bracket = geom_core::k_stats::Bracket::open();
            let got = walk.contact_read(
                crate::ReachBounds::exact(geom_core::Lever::curvature_radius(reach)),
                Band::linear(Tol::witness()).unwrap(),
            );
            let log = bracket.finish();
            (
                format!("{got:?}").chars().take(160).collect(),
                log.verdicts
                    .iter()
                    .map(|v| format!("{} {:?}", v.predicate, v.sign))
                    .collect(),
                log.escalations.iter().map(|e| e.source.predicate).collect(),
            )
        }
        let witness = over::<f64>(1.2, crate::NurbsLane::certified());
        let boxed = over::<Interval>(
            Interval::from_bounds(0.5, 1.5),
            crate::NurbsLane::certified(),
        );
        let unread = vec![crate::contact::ContactRead::Crossing.erased()];
        assert_eq!(
            (witness.2, boxed.2),
            (unread.clone(), unread),
            "each lane escalates on the crossing it leaves unread"
        );
        assert_eq!(witness.1, boxed.1, "one record in both lanes");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::cast_precision_loss)]
mod narrow_wall_rows;
#[cfg(test)]
mod rational_arm_rows;

#[cfg(test)]
mod apex_rows;
