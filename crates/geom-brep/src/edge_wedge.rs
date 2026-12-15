//! **The whole-edge wedge fold**: what an edge's two faces make of the
//! wedge between them along the edge, read at the edge's stations and
//! folded into one verdict ([`edge_wedge_over`]).
//!
//! At each station the class is read first ([`crate::classify_dihedral`]),
//! unsigned and sense-free. A corner station then reads its sign
//! ([`crate::Corner::convexity`]), so every corner is signed where it is
//! read. The signed dihedral is continuous along the edge, so two
//! neighbouring stations that disagree — a corner beside a tangency, or a
//! convex corner beside a concave one — bracket a point in the band that
//! no station read, and the edge is [`WedgeVerdict::Mixed`] (D2).
//!
//! An edge tangent at every station descends one order, through the one
//! [`crate::dihedral::second_order_walk`]. Before each station's
//! second-order decision the walk reads its tangency's material pairing
//! ([`crate::Tangency::pairing`]); after a positive one, which end of the
//! wedge the faces make, the jet's κ_rel signed into the plus face's
//! outward frame ([`crate::material_kappa_rel`]). The flags those reads
//! leave are folded into the material verdict (D1's tier-3 table): the
//! π seam, the cusp and the slit where the tangency is jet-determinate,
//! the lamina where the opposed faces' jets osculate, and a split where
//! the stations disagree about the pairing or the end.
//!
//! Every escalation along the way stops the fold and is its verdict
//! ([`WedgeVerdict::InBand`]), tagged with the rung that raised it
//! ([`crate::WedgeRung`]); no verdict is read past one.

use core::ops::ControlFlow;

use geom_core::NonzeroSign;
use geom_core::k_stats::{Role, recorded_as};
use geom_core::{Band, Decide, Margin, Real};

use crate::dihedral::{
    Convexity, Dihedral, FaceJet, JetStation, MaterialPairing, MixedStations, SecondOrderWalk,
    SpanBend, Station, StationHook, Tangency, WalkSpan, WedgeEnd, WedgeEscalation, WedgeRung,
    classify_faces, decide_nonzero_reported, interior_stations, material_kappa_rel,
    second_order_walk,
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
    /// zero between stations).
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
    /// A corner at every station, of one sign.
    Crease {
        /// The sign every station decided.
        convexity: Convexity,
        /// The margin the first station's sign was decided on
        /// ([`crate::DIHEDRAL_SIGN`]).
        margin: geom_core::MarginDiag,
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
        /// ([`crate::MATERIAL_CUSP_SIDE`]).
        margin: geom_core::MarginDiag,
    },
    /// Tangent with the outward normals opposed and the jets osculating
    /// at a station: conformal contact along the locus.
    Lamina,
    /// Neighbouring stations disagree about the class, the sign, the
    /// pairing or the end.
    Mixed(MixedStations),
    /// A decision at a station escalated.
    InBand(WedgeEscalation),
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

/// Why an edge's wedge read whole demands no description
/// ([`WedgeWalk::description`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WedgeRefusal {
    /// A decision at a station escalated.
    InBand(WedgeEscalation),
    /// Neighbouring stations disagree ([`MixedStations`]).
    Mixed(MixedStations),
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
    /// Whether plus's half-edge walks the carrier's increasing parameter
    /// and minus's the other way, as an edge's walk does; a rim's faces
    /// ride it on their own edges, whose ways the walk does not know.
    walked: bool,
    first: (u32, Station<T>),
    rest: Vec<(u32, Station<T>)>,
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
            walked: true,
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

    /// **The walk with its spline faces' curvature bounded over every
    /// span**, an edge's from its start through its stations to its end
    /// and a rim's from phase to phase, read through `lane` on each face's image
    /// ([`Self::on_charts`], whose images it reads, so it is called after
    /// them): the chart's certified curvature over the image's box of
    /// the span ([`crate::NurbsLane::window_curvatures`]). Without it, or
    /// where a span's image has no box or no bound, what the stations
    /// agree on beside a spline face certifies nothing
    /// ([`WedgeRung::Span`]).
    #[must_use]
    pub fn bounded_by(self, lane: Option<impl crate::NurbsLaneOf<T>>) -> Self {
        Self {
            reader: lane.map(crate::NurbsLaneOf::window_reader),
            ..self
        }
    }

    /// One face's bend over `span`, its chart cut into cells at
    /// `resolution` ([`crate::CellResolution`]): `None` where the face is
    /// analytic, the walk has no reader, the face no image, or the span's
    /// image no box or no bound.
    fn chart_bend(
        &self,
        face: crate::SideFace<'a, T>,
        image: Option<&SideImage<T>>,
        resolution: crate::CellResolution,
        span: &WalkSpanEnds<T>,
    ) -> Option<SpanBend<T>> {
        let (chart, image, reader) = (face.surface.spline_chart()?, image?, self.reader?);
        let bound = reader(chart, &[image.window(span)?], resolution)
            .into_iter()
            .next()??;
        // from_computed: owed(lever-arms-read-as-f64-bounds-still-enter-lever-t) — chart_bend:
        //   a chart's certified curvature bound over a span, entering T
        let lift = T::from_computed;
        // The cells read `κ = II/I` about `S_u × S_v`; the walk's bend is
        // its negation about the same normal.
        Some(SpanBend {
            sum_lo: -lift(bound.sum_hi),
            sum_hi: -lift(bound.sum_lo),
            torsion: lift(bound.torsion),
        })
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
            let phase = core::f64::consts::TAU * (f64::from(i) / f64::from(n.get()));
            // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
            //   place: a fixed station of a rim's uniform-phase schedule (WedgeWalk::around_circle)
            T::from_f64(phase)
        };
        let phase = |i: u32| Station::on(circle, at(i));
        Self {
            plus,
            minus,
            carrier: circle,
            span: (T::from_f64(0.0), T::from_f64(core::f64::consts::TAU)),
            around: Some(at(1)),
            images: [None, None],
            reader: None,
            walked: false,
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
    /// no drift bound covers its span: its faces' bends enclosed over
    /// each span do ([`WalkSpan::enclosed`], [`Self::span_bends`]).
    fn walk_span(&self) -> WalkSpan<'_, T> {
        let (s1, s2) = (self.plus.surface, self.minus.surface);
        if s1.spline_chart().is_some() || s2.spline_chart().is_some() {
            return WalkSpan::enclosed(self);
        }
        match self.around {
            None => WalkSpan::along(s1, s2, self.carrier, self.span.0, self.span.1),
            Some(step) => WalkSpan::around(s1, s2, self.carrier, step),
        }
    }

    /// Both faces' bends over `span`, plus's first: an analytic face's its
    /// kind's ([`SpanBend::of_implicit`]), a spline face's its chart's at
    /// `resolution` ([`Self::chart_bend`]). `None` where a face has none
    /// there.
    fn span_bend(
        &self,
        span: &WalkSpanEnds<T>,
        resolution: crate::CellResolution,
    ) -> Option<[SpanBend<T>; 2]> {
        let side = |face: crate::SideFace<'a, T>, image: &Option<SideImage<T>>| match face
            .surface
            .spline_chart()
        {
            None => SpanBend::of_implicit(face.surface),
            Some(_) => self.chart_bend(face, image.as_ref(), resolution, span),
        };
        Some([
            side(self.plus, &self.images[0])?,
            side(self.minus, &self.images[1])?,
        ])
    }

    /// Both faces' bends over every span ([`Self::spans`],
    /// [`crate::dihedral::SpanBends`]); `None` where a face has none over
    /// some span.
    fn span_bends(&self, resolution: crate::CellResolution) -> Option<Vec<[SpanBend<T>; 2]>> {
        self.spans()
            .iter()
            .map(|span| self.span_bend(span, resolution))
            .collect()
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
            .map(|(jets, split)| (jets.map(FaceJet::Chart), split))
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
        let settled = bend.map_or(Settled::Corner, |bend| {
            Settled::tangency(bend, self.carrier, self.plus.surface, self.minus.surface)
        });
        let (t0, t1) = self.span;
        Ok(settled.description(pair, self.carrier.mid_point(t0, t1)))
    }
}

impl<T: Decide> crate::dihedral::SpanBends<T> for WedgeWalk<'_, T> {
    fn span_bends(&self, resolution: crate::CellResolution) -> Option<Vec<[SpanBend<T>; 2]>> {
        Self::span_bends(self, resolution)
    }
}

/// **A spline face's image of a walk's locus on its chart**, the chart
/// parameters a station's jet is read at ([`WedgeWalk::on_charts`]): the
/// face's pcurve of the walk's own edge, on the carrier's parameter
/// ([`SideImage::of_edge`]), or the pcurve of the face's own edge along a
/// rim the walk goes round, read at the parameter of the station's point
/// on that edge's carrier ([`SideImage::along`]).
#[derive(Clone, Debug)]
pub struct SideImage<T: Real> {
    pcurve: crate::Pcurve<T>,
    /// The face's own edge's carrier and the parameter a station's is
    /// read near; `None` where the pcurve is on the walk's own carrier.
    own: Option<(geom::Curve3<T>, T)>,
}

impl<T: Decide> SideImage<T> {
    /// The face's pcurve of the walk's own edge, on its carrier's
    /// parameter (C4).
    #[must_use]
    pub const fn of_edge(pcurve: crate::Pcurve<T>) -> Self {
        Self { pcurve, own: None }
    }

    /// The face's pcurve of its own edge on `carrier`, a closed curve the
    /// walk's locus is decided one with, read at the parameter of each
    /// station's point within half a turn of `near`
    /// ([`geom::Curve3::param_near`]): the edge's whole turn where `near`
    /// is its span's middle.
    #[must_use]
    pub const fn along(carrier: geom::Curve3<T>, near: T, pcurve: crate::Pcurve<T>) -> Self {
        Self {
            pcurve,
            own: Some((carrier, near)),
        }
    }

    /// The image's box of `span` on the chart ([`crate::Pcurve::chart_box`]):
    /// over the parameters between its two ends', on the walk's carrier or
    /// on the face's own. `None` where an end's point has no parameter on
    /// the face's own carrier.
    fn window(&self, span: &WalkSpanEnds<T>) -> Option<crate::ChartWindow<T>> {
        let [a, b] = span.ends.map(|end| match &self.own {
            None => Some(end.param()),
            Some((carrier, near)) => carrier.param_near(end.point(), *near),
        });
        let (a, b) = (a?, b?);
        Some(self.pcurve.chart_box(a.min(b), a.max(b)))
    }

    /// The chart parameters at `station`; `None` where its point has no
    /// parameter on the face's own carrier.
    fn at(&self, station: &Station<T>) -> Option<(T, T)> {
        let t = match &self.own {
            None => station.param(),
            Some((carrier, near)) => carrier.param_near(station.point(), *near)?,
        };
        let q = self.pcurve.eval(t);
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
/// Every station is classified, and every corner signed, before any is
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

/// [`edge_wedge_over`], each corner's sign ([`crate::DIHEDRAL_SIGN`])
/// and each tangency's end ([`crate::MATERIAL_CUSP_SIDE`]) recorded as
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
                crate::dihedral_side::unread("wedge_chart_image", band),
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
    let stations = match read_stations(walk, reach, band) {
        Ok(stations) => stations,
        Err(escalation) => return WedgeVerdict::InBand(escalation),
    };
    let verdict = station_fold(walk, &stations, reach, band, side, in_band);
    walk.spanned(verdict, &stations, reach, band)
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
type StationRead<'f, T> = (u32, Station<T>, [FaceJet<'f, T>; 2]);

/// What a span carries from its stations ([`WedgeWalk::spanned`]).
#[derive(Clone, Copy)]
enum Carried {
    /// A crease's class and sign: `(n₊ × n₋)·τ̂`, the sine of the
    /// dihedral.
    Sine,
    /// A tangency's pairing: `n₊·n₋`, its cosine.
    Cosine,
}

impl<T: Decide> WedgeWalk<'_, T> {
    /// **What the stations' reading certifies of the whole walk.** A
    /// station's reading proves what it sees there: a sign or class that
    /// changes between stations is mixed, a lamina is one, an escalation
    /// is the station's. Beside a spline face a reading the stations
    /// agree on is a class of the whole walk only where the faces'
    /// curvature bounds carry it across every span between them
    /// ([`Self::covers`]); where they do not, a crease, a seam or a wedge
    /// end read there escalates at [`WedgeRung::Span`] and certifies
    /// nothing. Beside analytic faces alone the stations' reading stands.
    fn spanned(
        &self,
        verdict: WedgeVerdict,
        stations: &[StationRead<'_, T>],
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> WedgeVerdict {
        let spline_beside = self.plus.surface.spline_chart().is_some()
            || self.minus.surface.spline_chart().is_some();
        let carried = match verdict {
            WedgeVerdict::Crease { .. } => Carried::Sine,
            WedgeVerdict::Seam { .. } | WedgeVerdict::End { .. } => Carried::Cosine,
            verdict => return verdict,
        };
        if !spline_beside {
            return verdict;
        }
        match self.covers(carried, stations, reach, band) {
            Ok(()) => verdict,
            Err(cause) => WedgeVerdict::InBand(cause),
        }
    }

    /// **Whether the faces' curvature carries the stations' reading across
    /// every span** ([`Self::spans`]). Along a curve on both faces each
    /// face's normal turns about the curve's tangent at the curve's
    /// geodesic torsion on that face, at most half its principal
    /// curvatures' spread ([`SpanBend::torsion`]), so the dihedral `θ`
    /// turns by at most `L·(τ₊ + τ₋)` over a span of length at most `L`
    /// ([`geom::carrier_speed::length_hi`]), and its sine and cosine by
    /// no more. A crease carries its sine's magnitude from a station into
    /// the span, a tangency its cosine's, each as the least over the
    /// station's reads: a span ending at one station keeps `|x| − L·τ`, and
    /// one between two keeps the larger of `(|a| + |b| − L·τ)/2` and
    /// `max(|a|, |b|) − L·τ`. Where that is decided positive at the
    /// stations' least arm (`"wedge_chart_span"`), the sign of the sine,
    /// or of the cosine, holds over the span, and with it the crease's
    /// class and turn or the tangency's pairing.
    ///
    /// Each span is read on the ladder of the charts' cells
    /// ([`crate::CellResolution::LADDER`], [`geom_core::ladder::climb`]):
    /// one cell per knot-span cell first, and finer pieces only where the
    /// coarser do not carry it.
    ///
    /// # Errors
    ///
    /// [`WedgeRung::Span`] at the first span not carried, with its
    /// margin, or unread where a face has no bound over the span.
    fn covers(
        &self,
        carried: Carried,
        stations: &[StationRead<'_, T>],
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Result<(), WedgeEscalation> {
        use geom_core::ladder::{Answering, Climb, Rung, climb};
        let unread = || crate::dihedral_side::unread("wedge_chart_span", band);
        let reading = |station: &Station<T>, [f1, f2]: [FaceJet<'_, T>; 2]| {
            let p = station.point();
            let (n1, n2) = (f1.normal(p).normalize(), f2.normal(p).normalize());
            let x = match carried {
                Carried::Sine => n1.cross(n2).dot(station.tangent().normalize()),
                Carried::Cosine => n1.dot(n2),
            };
            (x.abs(), reach.folded(f1.arm(p)).folded(f2.arm(p)))
        };
        let at = |sample: u32| {
            stations
                .iter()
                .filter(|&&(i, ..)| i == sample)
                .map(|&(_, station, faces)| reading(&station, faces))
                .reduce(|(x, a), (y, b)| (x.min(y), a.least(b)))
        };
        let ladder = crate::CellResolution::LADDER;
        for span in &self.spans() {
            let [a, b] = span.ends;
            let length = geom::carrier_speed::length_hi(self.carrier, a.param(), b.param());
            let ends: Vec<_> = span.read.iter().flatten().map(|&i| (i, at(i))).collect();
            let (sample, carried, arm) = match ends[..] {
                [(i, Some((x, arm)))] => (i, (x, None), arm),
                [(i, Some((x, a))), (_, Some((y, b)))] => (i, (x, Some(y)), a.least(b)),
                _ => return Err(WedgeEscalation::at(WedgeRung::Span, unread())),
            };
            let climbed = climb(
                Answering::Any,
                ladder.iter().enumerate(),
                |(rung, &resolution)| {
                    // Past the second rung a span is cut finer only where the
                    // rung before bounded it: a cell refused there (a normal
                    // not bounded from zero) is not cut again for nothing.
                    let read = rung < 2 || self.span_bend(span, ladder[rung - 1]).is_some();
                    let Some([plus, minus]) =
                        read.then(|| self.span_bend(span, resolution)).flatten()
                    else {
                        return Rung::kept(unread());
                    };
                    let turn = length * (plus.torsion + minus.torsion);
                    let lower = match carried {
                        (x, None) => x - turn,
                        (x, Some(y)) => ((x + y - turn) / T::integer(2)).max(x.max(y) - turn),
                    };
                    match crate::dihedral::decide_positive(
                        "wedge_chart_span",
                        Margin::levered(lower, arm.below()),
                        band,
                    ) {
                        Ok(()) => Rung::Answers(()),
                        Err(cause) => Rung::kept(cause),
                    }
                },
            );
            let cause = match climbed {
                Climb::Answered { .. } => continue,
                Climb::Undecided(cause) => cause,
                Climb::Passed => unread(),
            };
            return Err(WedgeEscalation::at(WedgeRung::Span, cause).at_station(sample));
        }
        Ok(())
    }
}

/// The fold's reading at the stations alone, before [`WedgeWalk::spanned`]
/// asks what it certifies of the spans between them.
fn station_fold<T: Decide>(
    walk: &WedgeWalk<'_, T>,
    stations: &[StationRead<'_, T>],
    reach: crate::ReachBounds<'_, T>,
    band: Band,
    side: Role,
    in_band: BendInBand,
) -> WedgeVerdict {
    let (plus, minus) = (walk.plus, walk.minus);
    let senses = [plus.sense, minus.sense];
    let classes = match class_pass(stations.iter().copied(), reach, band) {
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
    let class: Vec<_> = reads
        .iter()
        .map(|&(i, r)| (i, matches!(r, Read::Corner(..))))
        .collect();
    if let Some(mixed) = MixedStations::class(&class) {
        return WedgeVerdict::Mixed(mixed);
    }
    let corners: Vec<_> = reads
        .iter()
        .filter_map(|&(i, r)| match r {
            Read::Corner(c, margin) => Some((i, c, margin)),
            Read::Tangent(..) => None,
        })
        .collect();
    if let Some(&(_, convexity, margin)) = corners.first() {
        let signs: Vec<_> = corners.iter().map(|&(i, c, _)| (i, c)).collect();
        return MixedStations::sign(&signs).map_or(
            WedgeVerdict::Crease { convexity, margin },
            WedgeVerdict::Mixed,
        );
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
/// the two read one class at one schedule. Its escalation is the levered
/// reading's, the arm or the wedge, the only rungs a class raises.
pub(crate) fn class_pass<'f, T: Decide>(
    stations: impl Iterator<Item = (u32, Station<T>, [FaceJet<'f, T>; 2])>,
    reach: crate::ReachBounds<'_, T>,
    band: Band,
) -> Result<Vec<ClassRead<'f, T>>, (u32, crate::LeverEscalation)> {
    stations
        .map(|(sample, station, [f1, f2])| {
            classify_faces(f1, f2, station.point(), reach, band)
                .map(|(dihedral, margin)| ClassRead {
                    sample,
                    station,
                    faces: [f1, f2],
                    dihedral,
                    margin,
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
    sense_plus: bool,
    senses: [bool; 2],
    band: Band,
    /// What each end does for the reader ([`edge_wedge_over_as`]'s side).
    end: Role,
    pairings: Vec<(u32, MaterialPairing)>,
    ends: Vec<(u32, WedgeEnd, geom_core::MarginDiag)>,
}

impl MaterialReads {
    /// No station read yet.
    const fn new(sense_plus: bool, senses: [bool; 2], band: Band, end: Role) -> Self {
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
        let signed = material_kappa_rel(station.jet.kappa_rel, self.sense_plus);
        let (end, margin) = match recorded_as(self.end, || {
            decide_nonzero_reported(
                crate::MATERIAL_CUSP_SIDE,
                Margin::sagitta(signed, station.arm),
                self.band,
            )
        }) {
            Ok((NonzeroSign::Positive, margin)) => (WedgeEnd::Cusp, margin),
            Ok((NonzeroSign::Negative, margin)) => (WedgeEnd::Slit, margin),
            Err(cause) => {
                return ControlFlow::Break(
                    WedgeEscalation::at(WedgeRung::End, cause).at_station(i),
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
    match MaterialReads::new(true, [true, true], band, Role::Choice)
        .after_positive(&station, &(1, tangency))
    {
        ControlFlow::Break(stop) => stop,
        ControlFlow::Continue(()) => panic!("a zero end stops the walk"),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom::Surface;
    use geom_core::test_support::fixture_lever;
    use geom_core::{MarginDiag, Point3, Sign, Vec3};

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

    fn face(surface: &Surface<f64>, sense: bool) -> crate::SideFace<'_, f64> {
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
                face(&floor, true),
                face(&wall, true),
                &line(1.0, -1.0)
            )),
            Some(Convexity::Convex)
        );
        assert_eq!(
            crease(read(face(&floor, true), face(&wall, true), &line(0.0, 1.0))),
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
        assert_eq!(sign(face(&floor, true), face(&wall, true), &back), convex);
        assert_eq!(sign(face(&floor, true), face(&wall, false), &back), concave);
        assert_eq!(sign(face(&wall, true), face(&floor, true), &back), concave);
        assert_eq!(sign(face(&wall, true), face(&floor, true), &forth), convex);
    }

    /// **A tangency reads its material through the walk**: coplanar faces
    /// with one material side are the seam, under-determined (the planes'
    /// κ_rel is zero); with opposed sides and no bend, the lamina.
    #[test]
    fn coplanar_faces_read_the_seam_or_the_lamina_by_their_senses() {
        let floor = plane(Vec3::unit_z());
        let axis = line(0.0, 1.0);
        let seam = read(face(&floor, true), face(&floor, true), &axis);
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
            read(face(&floor, true), face(&floor, false), &axis),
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
        let edge = WedgeWalk::along_edge(face(&floor, true), face(&floor, true), &axis, 0.0, 1.0);
        let samples: Vec<u32> = edge.stations().map(|(i, _)| i).collect();
        assert_eq!(samples, (1..crate::CERT_SAMPLES - 1).collect::<Vec<_>>());
        let circle = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let n = core::num::NonZeroU32::new(5).unwrap();
        let rim = WedgeWalk::around_circle(face(&floor, true), face(&floor, true), &circle, n);
        let phases: Vec<u32> = rim.stations().map(|(i, _)| i).collect();
        assert_eq!(phases, vec![0, 1, 2, 3, 4]);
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
                Some("material_cusp_side"),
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
    fn floor_row() -> SideImage<f64> {
        SideImage::of_edge(crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 2.0)))
    }

    /// The fold's reading at the stations alone, before it asks what the
    /// reading certifies across the spans ([`WedgeWalk::spanned`]): what a
    /// spline face's station reader reads.
    fn stations_over(walk: &WedgeWalk<'_, f64>) -> WedgeVerdict {
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let stations = read_stations(walk, reach, band()).expect("every station read");
        station_fold(
            walk,
            &stations,
            reach,
            band(),
            Role::Check,
            BendInBand::SeamStands,
        )
    }

    /// **What a spline face's stations agree on certifies a class only
    /// under its chart's curvature bound.** A spline floor's edge against
    /// the wall `+y`, which its stations read convex as the block's top
    /// front edge, escalates whole at the span, unread, where the walk
    /// holds no bound; bounded, the flat chart carries the crease over
    /// every span, as the plane in its place does.
    #[test]
    fn a_spline_faces_agreeing_stations_certify_a_class_only_under_its_bound() {
        let wall = plane(Vec3::unit_y());
        let edge = line(1.0, -1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let floor = ruled_chart(
            &[Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 0.0, 0.0)],
            [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)],
        );
        // The chart normal `S_u × S_v` is `−z`; the edge is its column `u = 1`.
        let image = SideImage::of_edge(crate::Pcurve::iso_column(1.0, (1.0, 0.0), (0.0, 1.0)));
        let walk = WedgeWalk::along_edge(face(&floor, false), face(&wall, true), &edge, 0.0, 1.0)
            .on_charts(Some(image), None);
        assert_eq!(crease(stations_over(&walk)), Some(Convexity::Convex));
        match edge_wedge_over(&walk, reach, band()) {
            WedgeVerdict::InBand(stop) => {
                assert_eq!(stop.rung(), WedgeRung::Span);
                assert_eq!(stop.diag().predicate, Some("wedge_chart_span"));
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
        let walk = WedgeWalk::along_edge(face(&flat, true), face(&wall, true), &edge, 0.0, 1.0);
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
        let (floor_side, wall_side) = (face(&floor, false), face(wall, true));
        let walk = if wall_first {
            WedgeWalk::along_edge(wall_side, floor_side, &axis, 0.0, 2.0)
                .on_charts(Some(floor_row()), None)
        } else {
            WedgeWalk::along_edge(floor_side, wall_side, &axis, 0.0, 2.0)
                .on_charts(None, Some(floor_row()))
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
        let walk = WedgeWalk::along_edge(face(&wall, true), face(&floor, false), &axis, 0.0, 2.0);
        match edge_wedge_over(&walk, crate::ReachBounds::exact(fixture_lever(1.0)), band()) {
            WedgeVerdict::InBand(stop) => {
                assert_eq!(stop.rung(), WedgeRung::Image);
                assert_eq!(stop.diag().predicate, Some("wedge_chart_image"));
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
        let image = SideImage::of_edge(crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0)));
        let walk =
            WedgeWalk::along_edge(face(&sheared, true), face(&floor, false), &edge, 0.0, 1.0)
                .on_charts(Some(image), None);
        match edge_wedge_over(&walk, crate::ReachBounds::exact(fixture_lever(1.0)), band()) {
            WedgeVerdict::InBand(stop) => {
                assert_eq!(stop.rung(), WedgeRung::Normal);
                assert_eq!(stop.diag().predicate, Some("wedge_chart_conditioning"));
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
        let walk = WedgeWalk::along_edge(face(&wall, true), face(&floor, false), &axis, 0.0, 2.0)
            .on_charts(Some(floor_row()), None);
        match edge_wedge_over(&walk, crate::ReachBounds::exact(fixture_lever(1.0)), band()) {
            WedgeVerdict::InBand(stop) => {
                assert_eq!(stop.rung(), WedgeRung::Normal);
                assert_eq!(stop.diag().predicate, Some("dihedral_side_regular"));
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
            let walk =
                WedgeWalk::along_edge(face(wall, true), face(&floor, false), &axis, 0.0, 2.0)
                    .on_charts(Some(floor_row()), None);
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
        let image = SideImage::of_edge(crate::Pcurve::iso_column(0.5, (1.0, 0.0), (0.0, 1.0)));
        let walk = WedgeWalk::along_edge(face(&floor, false), face(&wall, true), &edge, 0.0, 1.0)
            .on_charts(Some(image), None);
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
        let image = || SideImage::of_edge(crate::Pcurve::iso_column(0.0, (0.0, 1.0), (0.0, 1.0)));
        let walk = WedgeWalk::along_edge(face(&tube, true), face(&tube, true), &seam, 0.0, 1.0)
            .on_charts(Some(image()), Some(image()));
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

    /// A bilinear chart: `A(u) = a0 + u·(a1 − a0)` along `v = 0` and
    /// `B(u)` likewise along `v = 1`, each row straight.
    fn bilinear(a: [Point3<f64>; 2], b: [Point3<f64>; 2]) -> Surface<f64> {
        let k = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = vec![a[0], b[0], a[1], b[1]];
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap(),
        ))
    }

    /// The bend a face reads along `d` at `p`, in its own normal's sense
    /// ([`crate::dihedral::FaceJet::bend`]).
    fn bend_at(face: crate::dihedral::FaceJet<'_, f64>, p: Point3<f64>, d: Vec3<f64>) -> f64 {
        let n = face.normal(p);
        face.bend(p, d.normalize(), n.norm())
    }

    /// The sum and the half-difference of `face`'s bends at `p` along
    /// two orthogonal directions of its tangent plane, the first `k/12`
    /// of a turn round from a fixed one: Euler's, `κ₁ + κ₂` whatever the
    /// pair, and at most `|κ₁ − κ₂|/2`.
    fn euler_pair(face: crate::dihedral::FaceJet<'_, f64>, p: Point3<f64>, k: u32) -> (f64, f64) {
        let n = face.normal(p).normalize();
        let e = n.cross(Vec3::new(0.3, 0.5, 0.8)).normalize();
        let f = n.cross(e);
        let a = f64::from(k) * core::f64::consts::PI / 12.0;
        let (d, d_perp) = (e * a.cos() + f * a.sin(), f * a.cos() - e * a.sin());
        let (x, y) = (bend_at(face, p, d), bend_at(face, p, d_perp));
        (x + y, (x - y).abs() / 2.0)
    }

    /// **An analytic face's bend over a span holds every bend it reads**
    /// ([`SpanBend::of_implicit`]): at points of a plane, a sphere, a
    /// cylinder and a torus, the sum of [`crate::dihedral::FaceJet::bend`]
    /// along any two orthogonal directions lies in the kind's range, and
    /// half their difference within its torsion, which the readings reach.
    #[test]
    fn an_analytic_faces_span_bend_holds_its_read_bends() {
        use crate::dihedral::FaceJet;
        let frame = geom::Frame::new(Point3::new(0.3, -0.2, 0.1), Vec3::unit_z(), Vec3::unit_x());
        let tol = geom_core::Tol::witness();
        let sphere = Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(2.0, tol),
        };
        let cylinder = Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(0.5, tol),
        };
        let torus = Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(3.0, 1.0, tol),
        };
        let flat = plane(Vec3::new(1.0, 2.0, 2.0).normalize());
        for surface in [&flat, &sphere, &cylinder, &torus] {
            let bend = SpanBend::of_implicit(surface).expect("a bound");
            let (mut sums, mut halves) = (Vec::new(), Vec::new());
            for (s, t) in [(0.1, 0.2), (1.3, 0.7), (2.9, 2.5), (4.4, 3.1), (5.8, 0.0)] {
                let p = surface.eval(s, t);
                for k in 0..12 {
                    let (sum, half) = euler_pair(FaceJet::Implicit(surface), p, k);
                    assert!(
                        bend.sum_lo - 1e-12 <= sum && sum <= bend.sum_hi + 1e-12,
                        "{:?} at ({s}, {t}) along {k}: {sum} outside {bend:?}",
                        surface.kind()
                    );
                    assert!(
                        half <= bend.torsion + 1e-12,
                        "{:?}: {half} past {bend:?}",
                        surface.kind()
                    );
                    sums.push(sum);
                    halves.push(half);
                }
            }
            let reached = halves.iter().copied().fold(0.0, f64::max);
            assert!(
                reached >= bend.torsion * 0.75 - 1e-12,
                "{:?}: the torsion is read, not padded: {reached} in {bend:?}",
                surface.kind()
            );
        }
    }

    /// **A spline wall's bound over a span holds every bend its chart
    /// reads there, in the walk's sense, and encloses its analytic
    /// twin's**: the rational spline cylinder's top rim against the plane
    /// `z = 1` it meets square reads, span by span, a principal sum and a
    /// torsion holding the chart's own at points of the span and, turned
    /// into the cylinder's outward sense, the analytic cylinder's `1` and
    /// `½`; both walks certify one crease.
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
        let image = SideImage::of_edge(crate::Pcurve::iso_row(1.0, (0.0, 1.0), (0.0, 2.0)));
        // The chart normal's sense against the cylinder's outward one: the
        // spline face is turned outward by it, as its twin is.
        let sigma = {
            let jet = chart.ders(0.5, 1.0);
            let p = jet.point;
            FaceJet::Chart(jet)
                .normal(p)
                .dot(FaceJet::Implicit(&twin).normal(p))
                .signum()
        };
        let lane = || Some(crate::NurbsLane::<f64>::certified());
        let spline =
            WedgeWalk::along_edge(face(&wall, sigma > 0.0), face(&cap, true), &rim, 0.0, 2.0)
                .on_charts(Some(image), None)
                .bounded_by(lane());
        let analytic = WedgeWalk::along_edge(face(&twin, true), face(&cap, true), &rim, 0.0, 2.0)
            .bounded_by(lane());
        for resolution in crate::CellResolution::LADDER {
            let (bends, twins) = (
                spline.span_bends(resolution).expect("bounded"),
                analytic.span_bends(resolution).expect("an analytic pair"),
            );
            for (k, (span, ([b, _], [t, _]))) in spline
                .spans()
                .iter()
                .zip(bends.iter().zip(&twins))
                .enumerate()
            {
                let (lo, hi) = if sigma > 0.0 {
                    (b.sum_lo, b.sum_hi)
                } else {
                    (-b.sum_hi, -b.sum_lo)
                };
                let at = format!("{resolution:?} span {k}: {b:?} against {t:?}");
                assert!(lo <= t.sum_lo && t.sum_hi <= hi, "{at}");
                assert!(b.torsion >= t.torsion, "{at}");
                let [a, z] = span.ends.map(|e| e.param());
                for j in 0..=4 {
                    let x = -1.0 + a + (z - a) * f64::from(j) / 4.0;
                    let jet = chart.ders(0.5 * (x + 1.0), 1.0);
                    for turn in 0..6 {
                        let (sum, half) = euler_pair(FaceJet::Chart(jet), jet.point, turn);
                        assert!(
                            b.sum_lo - 1e-12 <= sum && sum <= b.sum_hi + 1e-12,
                            "{at} at {x}: {sum}"
                        );
                        assert!(half <= b.torsion + 1e-12, "{at} at {x}: {half}");
                    }
                }
            }
        }
        // The span cell whole bounds the chart too loosely to carry the
        // rim's right angle over a span; a finer rung carries it.
        let spans = spline.spans();
        let [coarse, _] = spline
            .span_bend(&spans[0], crate::CellResolution::Span)
            .expect("a coarse bound");
        let length = spans[0].ends[1].param() - spans[0].ends[0].param();
        assert!(
            length * coarse.torsion > 1.0,
            "the coarse rung is kept: {coarse:?}"
        );
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let (a, b) = (
            crease(edge_wedge_over(&spline, reach, band())),
            crease(edge_wedge_over(&analytic, reach, band())),
        );
        assert!(a.is_some(), "the spline rim certifies a crease");
        assert_eq!(a, b, "and its twin's");
    }

    /// **A bend the coarsest cells cannot read is read on finer ones.**
    /// A cubic wall leaving the floor along the `x` axis and turning back
    /// over it, `(y, z)` through `(0, 0)`, `(1, 0)`, `(1, 1)`, `(0, 1)`:
    /// its tangent's hull over the whole span cell reaches zero, so the
    /// span cell bounds no curvature, and the walk reads the cusp's bend
    /// determinate on finer cells, where the wall's principal sum clears
    /// zero.
    #[test]
    fn a_bend_the_span_cell_cannot_read_is_read_on_finer_cells() {
        let ku = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let kv =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap();
        let profile = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let control = [-1.0, 1.0]
            .into_iter()
            .flat_map(|x| profile.map(|(y, z)| Point3::new(x, y, z)))
            .collect();
        let wall = Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku, kv, control, vec![1.0; 8]).unwrap(),
        ));
        let floor = plane(Vec3::unit_z());
        let axis = line(-1.0, 1.0);
        let walk = WedgeWalk::along_edge(face(&wall, true), face(&floor, false), &axis, 0.0, 2.0)
            .on_charts(Some(floor_row()), None)
            .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
        assert!(
            walk.span_bends(crate::CellResolution::Span).is_none(),
            "the span cell bounds no curvature"
        );
        match edge_wedge_over(&walk, crate::ReachBounds::exact(fixture_lever(1.0)), band()) {
            WedgeVerdict::End { bend, .. } => assert_eq!(bend, Bend::Determinate),
            other => panic!("a cusp: {other:?}"),
        }
    }

    /// **A spline wall tangent to the floor along a ruling bends as its
    /// analytic twin does.** The rational spline cylinder leaves the floor
    /// along the `x` axis: the faces' principal sums, `1` and `0`, put
    /// `κ_rel` at `1` over every span, so the bounded walk certifies the
    /// cusp's bend determinate, as the analytic cylinder's drift bound
    /// does; unbounded, the walk certifies nothing.
    #[test]
    fn a_spline_wall_tangent_along_a_ruling_bends_as_its_twin() {
        let floor = plane(Vec3::unit_z());
        let axis = line(-1.0, 1.0);
        let wall = spline_cylinder();
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let bend = |walk: &WedgeWalk<'_, f64>| match edge_wedge_over(walk, reach, band()) {
            WedgeVerdict::End { end, bend, .. } => (end, bend),
            other => panic!("a cusp: {other:?}"),
        };
        let walk = |lane: Option<crate::NurbsLane<f64>>| {
            WedgeWalk::along_edge(face(&wall, true), face(&floor, false), &axis, 0.0, 2.0)
                .on_charts(Some(floor_row()), None)
                .bounded_by(lane)
        };
        let (end, bounded) = bend(&walk(Some(crate::NurbsLane::certified())));
        assert_eq!(bounded, Bend::Determinate, "{end:?}");
        assert!(
            matches!(
                edge_wedge_over(&walk(None), reach, band()),
                WedgeVerdict::InBand(stop) if stop.rung() == WedgeRung::Span
            ),
            "unbounded, the cusp certifies nothing"
        );
        let twin = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::unit_x(),
                Vec3::new(0.0, 0.0, -1.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let analytic =
            WedgeWalk::along_edge(face(&twin, false), face(&floor, false), &axis, 0.0, 2.0);
        assert_eq!(bend(&analytic), (end, Bend::Determinate), "the twin");
    }

    /// **A span whose normal turns past the dihedral's sign is not
    /// covered.** A ruled wall on the floor along the `x` axis leans
    /// across it by `z = x − 0.05` at its far row, so its dihedral with
    /// the floor is negative before `x = 0.05` and positive after: every
    /// station, the first at `x = 0.125`, reads one crease. The wall's
    /// twist bounds its normal's turn over the first span by more than
    /// the first station's sine, so the walk escalates at that station's
    /// span and certifies nothing; the same wall leaning by `z = x + 0.05`,
    /// whose sign holds, certifies its crease.
    #[test]
    fn a_span_whose_normal_turns_past_the_sign_is_not_covered() {
        let floor = plane(Vec3::unit_z());
        let edge = line(0.0, 1.0);
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let walk_over = |lean: f64| {
            let wall = bilinear(
                [Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
                [
                    Point3::new(0.0, 1.0, -lean),
                    Point3::new(1.0, 1.0, 1.0 - lean),
                ],
            );
            let image = SideImage::of_edge(crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0)));
            let walk =
                WedgeWalk::along_edge(face(&wall, true), face(&floor, true), &edge, 0.0, 1.0)
                    .on_charts(Some(image), None)
                    .bounded_by(Some(crate::NurbsLane::<f64>::certified()));
            (
                crease(stations_over(&walk)),
                edge_wedge_over(&walk, reach, band()),
            )
        };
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
    }
}
