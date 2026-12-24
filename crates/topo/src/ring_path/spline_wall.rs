//! **A ring lane's paths on a spline wall**: the cylinder's ruled paths
//! ([`super::Quadric::paths`]) on the wall's own chart, where a ruling
//! and a parallel are the chart's two iso curves.
//!
//! A path runs from one point's foot on the chart to the other's along
//! the iso curve through the first to the corner the two feet share,
//! then along the iso curve through the second: the two orders are the
//! wall's two paths. An iso curve is the de Boor collapse of the wall's
//! net ([`geom_brep::interior_iso_u`]), exact in ℝ, so a piece lies on
//! the wall and its meeting with a loop arc that lies on the wall within
//! the band ([`super::SplineArc`]) is a meeting in space, which the
//! curve-pair table reads ([`super::spline_crossings`]).
//!
//! The parity is the path's own to say where the curve bounds a disc of
//! the wall, the premise a torus's paths rest on (the module docs): the
//! curve lies on one face, and a loop of a face of a wall closed along
//! a parameter does not wind round it. A path stays in the chart's
//! rectangle and crosses no seam.
//!
//! **A foot is a place, and the wall is held without its tangent.** A
//! foot is found on the `f64` shadow chart and only evaluated at, to
//! decide (`geom-core`'s README, DL5.2's place row), so everything built
//! on one (an iso curve, a piece, a path, the normal at a foot) exists
//! only at a scalar that carries no tangent: [`SplineWall`],
//! [`IsoPiece`] and [`WallPath`] are declared over `V: Real<Value = V>`,
//! which no dual meets. A build at a scalar `T` reaches them through its
//! value view, as `SplineWall<T::Value>` ([`super::Carrier`]), and is
//! handed selections: a lean's [`Sign`], a parity
//! ([`super::CarrierPath`]).

use std::sync::Arc;

use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Indeterminate, Lever, Margin, Point3, Real, Sign, Vec3};

use super::{PathRefusal, PieceSpan, SplineArc, charge, pairs_parity, resolution, spline_flips};
use crate::validate::decide;

geom_core::decisions! {
    /// What a ring's path on a spline wall is minted on.
    pub enum SplineWallPathRead {
        /// An end is on the wall.
        Foot,
        /// The path arrives at its end.
        Arrival,
    }
}

/// **The step from a foot on the wall's chart to the wall's scalar**: a
/// foot's parameter, or an end of the span between two feet. Private,
/// and called only by [`SplineWall::normal`] and [`SplineWall::piece`]
/// (`the_walls_step_to_a_place_is_this_files_own` pins both), at a
/// scalar that carries no tangent, so the foot has none to claim.
///
/// A foot is found by iteration, so this is not `geom::places::at_place`
/// written a second time: what it means at each scalar the bound admits
/// is
///
/// - `f64` and the probe: the number itself.
/// - `Interval`: the point `[x, x]`; an iso curve cut there, a normal
///   read there and a span ended there enclose the wall's exact ones at
///   that point.
/// - `Sym`: its own unknown ([`Real::from_computed`]). A foot is found by
///   iteration and stands in for each member's own foot, so it is no
///   place the code chose (DL5.2): no read over the box takes its number
///   as its enclosure, the identity test keeps it an unknown, and a
///   re-valuation of what is read there at other values refuses.
///
/// No dual meets the bound, and neither does a `Sym` over one.
fn at_place<V: Real<Value = V>>(x: f64) -> V {
    // from_computed: found — spline_wall::at_place: a projection run's foot, or a span end
    //   between two feet, found by iteration and read at, never held
    V::from_computed(x)
}

/// A spline wall whose iso curves a path's pieces are cut from.
#[derive(Clone)]
pub(crate) struct SplineWall<V: Real<Value = V>> {
    chart: Arc<geom::NurbsSurface<V>>,
    /// The chart with its parameters swapped, whose rows are the chart's
    /// curves of constant `v`.
    swapped: Arc<geom::NurbsSurface<V>>,
    /// The chart at `f64` (`SpanLocate::value_channel`), which a foot is
    /// sought on: the search is structure found at `f64`. At `f64` it is
    /// a second copy of the chart; elsewhere it is the one `f64` copy a
    /// search needs.
    shadow: Arc<geom::NurbsSurface<f64>>,
}

/// Which of the chart's parameters a piece holds fixed.
#[derive(Clone, Copy)]
enum Held {
    U,
    V,
}

impl<V: Decide<Value = V>> SplineWall<V> {
    /// The wall of `surface`; `None` for any other kind, and for a net
    /// whose weights are constant along neither parameter, which the iso
    /// collapse does not cut
    /// ([`geom_brep::IsoRowError::WeightsNotSeparable`]): a product net
    /// `wu ⊗ wv` with both factors varying is one.
    pub(crate) fn of(surface: &geom::Surface<V>) -> Option<Self> {
        let geom::Surface::Nurbs(chart) = surface else {
            return None;
        };
        let wall = Self {
            chart: chart.clone(),
            swapped: Arc::new(chart.transposed()),
            shadow: Arc::new(geom_core::scalar_map::Reads::point_values(&**chart)),
        };
        let (u, v) = (
            chart.knot_values_u().domain().0,
            chart.knot_values_v().domain().0,
        );
        (wall.iso(Held::U, u).is_some() && wall.iso(Held::V, v).is_some()).then_some(wall)
    }

    /// The iso curve holding `held` at `at`, its parameter the chart's
    /// other one.
    fn iso(&self, held: Held, at: V) -> Option<Arc<geom::NurbsCurve3<V>>> {
        let net = match held {
            Held::U => &self.chart,
            Held::V => &self.swapped,
        };
        geom_brep::interior_iso_u(net, at).ok().map(Arc::new)
    }

    /// The chart parameters of the projection run's best iterate for `p`,
    /// whatever stopped the run, and whether it was read for the nearest
    /// ([`geom::SurfaceProjectionRun::nearest`]); `None` where it holds no iterate, as
    /// from a point with no one value. [`Self::paths`] reads it against
    /// `p` at the band before anything is built on it.
    fn foot(&self, p: Point3<V>) -> Option<((f64, f64), bool)> {
        let p = Point3::new(
            p.x.value_channel(),
            p.y.value_channel(),
            p.z.value_channel(),
        );
        let run = self.shadow.project(p);
        run.best.map(|foot| ((foot.u, foot.v), run.nearest))
    }

    /// Whether the projection run for `p` holds an iterate, which is not
    /// read against `p` here (a path to `p` reads it, [`Self::paths`]).
    pub(crate) fn has_foot(&self, p: Point3<V>) -> bool {
        self.foot(p).is_some()
    }

    /// The chart's unit normal at the foot `(u, v)`.
    fn normal(&self, (u, v): (f64, f64)) -> Vec3<V> {
        let jet = self.chart.ders(at_place(u), at_place(v));
        jet.du.cross(jet.dv).normalize()
    }

    /// **The two paths from `from` to `to`**, in the order they are
    /// asked; none where an end has no foot on the wall, or its foot is
    /// not decided the end itself (**`SplineWallPathRead::Foot`**: the
    /// distance between them).
    ///
    /// - along the `u` iso through `from`'s foot to `to`'s `v`, then
    ///   along that `v` iso, arriving along it;
    /// - along the `v` iso through `from`'s foot to `to`'s `u`, then
    ///   along that `u` iso, arriving along it.
    ///
    /// A path is asked only where the piece it arrives along is decided
    /// of some length (**`SplineWallPathRead::Arrival`**: its extent from
    /// below, how far apart two of its points stand at least, charged the
    /// [`resolution`] of the ends and the wall's net), so its arrival is a
    /// direction it travels; its first piece may have none. A piece whose
    /// ends meet round a closed wall has a length all the same. The pieces meet at the corner, each iso curve's own point
    /// at the other's held parameter. Each path states the arm its
    /// arrival's lean is levered at ([`IsoPiece::reach`]) and the chart's
    /// normal at `to`'s foot, which the lean reads the chord's left by.
    pub(crate) fn paths(
        &self,
        (from, to): (Point3<V>, Point3<V>),
        band: Band,
    ) -> Result<Vec<WallPath<V>>, Indeterminate> {
        let (Some((a, a_nearest)), Some((b, b_nearest))) = (self.foot(from), self.foot(to)) else {
            return Ok(Vec::new());
        };
        // A far foot not read for the nearest says nothing of the wall.
        let on_wall = |p: Point3<V>, (u, v): (f64, f64), nearest: bool| {
            let off = self.chart.eval_at(u, v) - p;
            let read = |off: V| decide(SplineWallPathRead::Foot, Margin::of(off), band);
            match read(off.norm())? {
                Sign::Zero => Ok(true),
                _ if nearest => Ok(false),
                _ => read(V::from_f64(f64::NAN)).map(|_| false),
            }
        };
        if !(on_wall(from, a, a_nearest).map_err(Escalation::erased)?
            && on_wall(to, b, b_nearest).map_err(Escalation::erased)?)
        {
            return Ok(Vec::new());
        }
        let mut stored = vec![from, to];
        stored.extend_from_slice(self.chart.control());
        let slack = resolution(&stored);
        // The path whose first piece holds `first` at `from`'s foot and
        // whose second holds the other parameter at `to`'s.
        let path = |first: Held| -> Result<Option<WallPath<V>>, Indeterminate> {
            let (lead, arriving) = match first {
                Held::U => (
                    self.piece(Held::U, a.0, (a.1, b.1)),
                    self.piece(Held::V, b.1, (a.0, b.0)),
                ),
                Held::V => (
                    self.piece(Held::V, a.1, (a.0, b.0)),
                    self.piece(Held::U, b.0, (a.1, b.1)),
                ),
            };
            let (Some(lead), Some(arriving)) = (lead, arriving) else {
                return Ok(None);
            };
            let (extent, arrival) = arriving.travel();
            let reach = arriving.reach();
            let arrives = decide(
                SplineWallPathRead::Arrival,
                Margin::of(charge(extent.length(), slack)),
                band,
            )
            .map_err(Escalation::erased)?;
            Ok((arrives != Sign::Zero).then(|| WallPath {
                pieces: [lead, arriving],
                arrival: arrival.normalize(),
                reach,
                normal: self.normal(b),
            }))
        };
        Ok([path(Held::U)?, path(Held::V)?]
            .into_iter()
            .flatten()
            .collect())
    }

    /// The piece holding `held` at `at` from the other parameter's
    /// `from` to its `to`.
    fn piece(&self, held: Held, at: f64, (from, to): (f64, f64)) -> Option<IsoPiece<V>> {
        Some(IsoPiece {
            curve: self.iso(held, at_place(at))?,
            span: (at_place(from.min(to)), at_place(from.max(to))),
            forward: from <= to,
        })
    }
}

/// **A path on a spline wall between two points' feet**: its two iso
/// pieces, its unit direction of travel where it arrives, the arm that
/// arrival's lean is levered at ([`IsoPiece::reach`]), and the chart's
/// unit normal at the foot it arrives at. All of it is read at feet, so
/// none of it is a value a body holds: a reader is handed the lean's
/// sign and the path's parity.
#[derive(Clone)]
pub(crate) struct WallPath<V: Real<Value = V>> {
    pub(super) pieces: [IsoPiece<V>; 2],
    pub(super) arrival: Vec3<V>,
    pub(super) reach: Lever<V>,
    normal: Vec3<V>,
}

impl<V: Decide<Value = V>> WallPath<V> {
    /// The path's arrival, its arm, and the left normal of a chord that
    /// travels along `travel` where the path arrives, on a face of sense
    /// `sense`: the face's outward normal there crossed with `travel`.
    pub(super) fn arriving(
        &self,
        sense: geom_brep::FaceSense,
        travel: Vec3<V>,
    ) -> (Vec3<V>, Vec3<V>, Lever<V>) {
        let outward = geom_brep::OutwardNormal::from_chart(self.normal, sense).vec();
        (self.arrival, outward.cross(travel), self.reach)
    }

    /// **The parity of the path's crossings of the closed curve `arcs`**:
    /// every piece against every arc ([`pairs_parity`]) through the
    /// curve-pair table ([`spline_flips`], the reading a quadric's piece
    /// takes against a spline arc), charged the [`resolution`] of the
    /// pieces' and the arcs' ends. `None` where the path says nothing at
    /// some pair.
    pub(super) fn parity(
        &self,
        arcs: &[SplineArc<V>],
        arrives_on: Option<usize>,
        band: Band,
    ) -> Result<Option<bool>, PathRefusal>
    where
        V: geom::StoresFoot,
    {
        let ends = self.pieces.iter().flat_map(|piece| {
            let (start, stop) = piece.ends();
            [start, stop]
        });
        let points: Vec<Point3<V>> = ends.chain(arcs.iter().flat_map(SplineArc::ends)).collect();
        let slack = resolution(&points);
        pairs_parity(&self.pieces, arcs, arrives_on, |piece, arc, arrival| {
            spline_flips(piece.spanned(), arc, arrival, slack, band)
        })
    }
}

/// A piece of a path on a spline wall: an iso curve of its chart over
/// the increasing `span`, travelled with the parameter (`forward`) or
/// against it.
#[derive(Clone)]
pub(crate) struct IsoPiece<V: Real<Value = V>> {
    pub(super) curve: Arc<geom::NurbsCurve3<V>>,
    pub(super) span: (V, V),
    pub(super) forward: bool,
}

impl<V: Decide<Value = V>> IsoPiece<V> {
    /// The piece's carrier.
    pub(super) fn carrier(&self) -> geom::Curve3<V> {
        geom::Curve3::Nurbs(self.curve.clone())
    }

    /// What [`super::spline_crossings`] reads of the piece. Its extent is
    /// not charged a slack, where a quadric's piece charges its own
    /// ([`super::Piece::spanned`]): it is read only to say a piece has no
    /// length, and it is a span of parameters at a speed, with no two
    /// stored points for a rounding to part.
    pub(super) fn spanned(&self) -> PieceSpan<V> {
        PieceSpan {
            curve: self.carrier(),
            params: self.span,
            // No longer than its span at the curve's greatest speed: a
            // chord says nothing of the length of a curve that turns.
            extent: Margin::metered_sup(self.span.1 - self.span.0, self.curve.speed_upper_bound()),
            stop: if self.forward {
                geom_brep::curve_pair::SpanEnd::Stop
            } else {
                geom_brep::curve_pair::SpanEnd::Start
            },
        }
    }

    /// The piece's ends, in its order of travel.
    pub(super) fn ends(&self) -> (Point3<V>, Point3<V>) {
        let (lo, hi) = (self.curve.eval(self.span.0), self.curve.eval(self.span.1));
        if self.forward { (lo, hi) } else { (hi, lo) }
    }

    /// The piece's extent from below ([`geom_brep::edge_extent_inf`], no
    /// longer than the piece), which the wall's arrival reads as its
    /// length, and its direction of travel where it stops.
    pub(super) fn travel(&self) -> (Lever<V>, Vec3<V>) {
        let carrier = self.carrier();
        let extent = geom_brep::edge_extent_inf(&carrier, self.span.0, self.span.1);
        let along = if self.forward {
            carrier.deriv(self.span.1)
        } else {
            -carrier.deriv(self.span.0)
        };
        (extent, along)
    }

    /// **The arm the lean of an arrival along this piece is levered
    /// at**: the piece's reach from where it stops, from below
    /// ([`crate::cover::piece_reach_bounds`]), no longer than the piece's
    /// radius of curvature there.
    ///
    /// The lean is the cosine between the piece's direction where it
    /// stops and the closing chord's left normal, and it says which side
    /// of the chord the path arrives from. Moving the stop by a length
    /// `δ` along the piece turns that direction by `δ·κ`, so a cosine is
    /// decided against a displacement only at an arm of `1/κ` or less;
    /// and the piece runs on the side its stop's direction names only
    /// as far as it reaches from the stop, which its reach from below
    /// does not exceed: the lean's verdict is its definite sign. The lesser
    /// of the two is an arm no reading of the stop within the band
    /// overturns: shorter than either, it only stands a lean down.
    pub(super) fn reach(&self) -> Lever<V> {
        let carrier = self.carrier();
        let stop = if self.forward {
            self.span.1
        } else {
            self.span.0
        };
        let ends = (self.curve.eval(self.span.0), self.curve.eval(self.span.1));
        // cover-reader: two-sided — an iso piece's reach from where it stops, read from below, levers the arrival's lean, whose definite sign is the side and whose Zero says nothing: a looser cover could only lengthen the arm above the samples' reach, which is the bound read, so it does not reach the verdict
        let reach =
            crate::cover::piece_reach_bounds(&carrier, self.span, ends, carrier.eval(stop)).below();
        geom_brep::within_carrier_bend(reach, &carrier, stop)
    }
}
