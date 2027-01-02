//! **Which side of a curved face its loops bound, read at a point clear of
//! them** (`docs/DESIGN.md` `[topology.operators]`, "Which way a loop
//! turns").
//!
//! # What is asked
//!
//! The side is read where the loops wind round **a point `q` of the chart
//! that a movement of the loops' points by less than ε carries none of
//! them over**. It is the sign of that winding: a loop that runs
//! counterclockwise in `(u, v)` has its interior on the left about the
//! chart normal `S_u × S_v`, whichever way the chart is folded elsewhere,
//! since `(S_u, S_v, S_u × S_v)` is right-handed wherever it is not zero.
//!
//! # What a movement in space is in the chart
//!
//! A point `C` of a loop stands in the chart where its foot does. It is a
//! point of an edge's carrier, up to ε off the sheet where the edge is a
//! fit ([`geom_brep::PcurveCheck::MapResidual`] and
//! [`geom_brep::PcurveCheck::Envelope`]); or of the segment from a vertex to
//! the carrier's end, up to ε off that end
//! ([`geom_brep::CertCheck::EndpointStart`] and
//! [`geom_brep::CertCheck::EndpointEnd`]), so up to 2ε off the sheet.
//! Nothing holds a vertex to a spline sheet itself.
//!
//! A movement carries a loop over `q` only if some moved point `C'` has
//! its foot at `q`, so stands on the sheet's normal at `S(q)`. Then `C`,
//! within ε of `C'`, is within ε of that line, and it is as high as it
//! stands off the sheet: `√2·ε` from `S(q)` at the most on a carrier, and
//! `√5·ε` at a vertex. So `q` is safe where every point `C` of every edge
//! stands
//!
//! - farther than ε from the whole normal line at `S(q)`: its
//!   **sideways** distance `|(C − S(q)) × n|`; or
//! - farther than 3ε from `S(q)` itself, which is past `√5·ε` and leaves
//!   some room for a sheet that bends away from its tangent plane.
//!
//! *Premise:* the foot moves continuously as the point does. It fails on a
//! sheet that curves within a few ε, that comes that near to itself, or
//! that folds. What is asked there is no weaker. The points of every edge
//! are measured from `q` in space, whichever part of the sheet they belong
//! to, so another part that comes near makes a point fail, and never pass;
//! at a crease or where the chart has no normal, `q` has no line to be
//! beside and the 3ε alone is asked; and the winding is counted in the
//! chart, where a sheet that lies on itself is still laid out flat.
//!
//! The plain distance alone does not do: a point ε off the sheet whose
//! foot is `0.1ε` beside `q` is `1.005ε` from `S(q)`, and a movement by
//! `0.1ε` carries it over.
//!
//! No reading of the chart's metric enters, so no window and no arm. Nor
//! does a fit's own allowance. The winding is counted on the images: each is
//! certified on the sheet within ε of its carrier at the same parameter, so
//! the loop of them is one that the carriers may be moved to. An iso image is
//! drawn from meet to meet of its line with its neighbours'
//! ([`super::image_pieces`]), and a meet is within ε of the image's own end
//! by the joint's certificate (`crate::pcurves::decision`'s
//! `spline_gap_closes`), so within 2ε of the carrier's. *Not yet:* the way
//! from that end to the meet is neither measured from `q` nor proved clear of
//! it (`work/scalar/an-iso-images-meets-are-not-held-clear-of-the-point.md`).
//!
//! # How it is read
//!
//! - **The winding** is counted in the chart, on the chains: the signed
//!   crossings of a ray from `q`, each piece halved until its box is off
//!   `q` or off the ray ([`Sheet::winds_round`]). On a channel the chart is
//!   closed in, over every copy of `q` a period apart. Where loops wind a
//!   closed channel the ray runs across it, and the count is a winding
//!   round `q` since their windings sum to zero ([`super::strip_channel`]).
//! - **The clearance** is measured in space, on the carriers
//!   ([`Sheet::stands_clear`]), each cut until every piece is clear or one
//!   is shown not to be; and on the segments that close the chain's joints,
//!   which no carrier stands for.
//! - **The point** is searched for ([`crate::clear_point`]).
//!
//! # What the loops are held to
//!
//! They wind round every point 0 times or `s` times, one `s` of 1 or −1.
//! In a figure of eight the two lobes disagree. So `s` is accepted only
//! where every other clear point **of the same level of the search** agrees,
//! and one that says otherwise refuses ([`SideUnread::NoOneRegion`]). Most
//! faces are read at the first level, whose points stand on both sides of
//! some places of each loop, half way to the rest of the loops
//! ([`crate::clear_point::beside`]). That is evidence and no certificate. A
//! lobe that holds none of those points is not seen, nor is one so narrow
//! that half way into it is not clear: a lobe 4ε wide beside a wide one
//! (`work/restfront/no-check-reads-whether-a-spline-faces-loop-crosses-itself.md`).
//!
//! # What `f64` rounds
//!
//! No rounding is charged (`docs/DESIGN.md` `[simple.conditioned]`), so at
//! `f64` a loop whose coordinates are coarser than ε may read either way. No
//! door asks a spline for its stored extent (`geom::cover`), so what keeps
//! such a loop out is the session box, asked at the finish; and for a net
//! that reaches far past its own face, nothing does
//! (`work/oneround/splines-and-approx-surfaces-list-no-stored-lengths.md`).

use core::ops::Range;
use geom_core::work::OnceHere;

use geom::{Curve3, NurbsSurface};
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::k_stats::{Pick, steer};
use geom_core::work::{Allowed, Cap, Counted, Counter, RanOut};
use geom_core::{
    Band, Decide, Indeterminate, Interval, Margin, Point3, Real, Sign, SizedPass, Vec3, lit,
};

use super::{Node, Patch, Piece, Rect, bezier_cells, middle, periods_onto};
use crate::clear_point::{Field, Found, Touch, beside, levels};
use crate::edge_pieces::{FINEST_PIECE, MOST_PIECES, off_piece, piece_length};
use crate::validate::decide;

pub(super) mod revolved;

geom_core::decisions! {
    /// What the reader of a curved face's side decides.
    pub enum CurvedSideRead {
        /// Whether a point stands clear of every edge.
        Clearance,
        /// How far off every edge the deepest point found stands.
        Gap,
        /// Whether a piece of an edge is cut again.
        Piece,
    }
}

/// How many pieces one face's reading may cut its edges into, over all the
/// points it is asked about. What each edge starts as is not counted: a face
/// of many edges is no more work to show clear than its size, and the points
/// tried are bounded.
// work-bound: cap — the side is not decided, and the bound is named (`CurvedSideWhy::RanOut`)
pub(crate) const PIECES: Cap = Cap::new(
    &Counted {
        name: "curved_side_pieces",
        unit: "cuts of a face's edges",
    },
    1 << 16,
);

/// The most periods that a point is moved by: a chart that takes more has
/// no bits left for a place in it.
const MOST_PERIODS: f64 = 1e12;

/// How far past the end of an open channel, in shares of the channel, a
/// place is still taken to be at that end: a chain held about the chart's
/// start ends a rounding off the domain's own.
const PAST_THE_END: f64 = 1e-12;

/// How near to where a loop starts, in shares of the coordinates, a ray may
/// not pass: a loop that winds the channel starts and ends on two copies of
/// one place, and a rounding may put them on either side of the ray.
const NEAR_A_SEAM: f64 = 1e-12;

/// The cosine of the turn past which two pieces run on into each other, and
/// a disc that touches the one touches the other.
const RUNS_ON: f64 = 1.0 - 1e-4;

/// The chords that the search reads a curved edge as.
// work-bound: unspendable — every chord is read, and which points are tried turns on how many
const CHORDS: usize = 16;

/// How often the search moves a parameter towards an edge's nearest point.
// work-bound: construction — a point's clearance reads greater than it is, so another point may be tried first; the side is certified at whichever is found
const FOOT_STEPS: usize = 6;

/// **An edge of a loop in space**: its carrier over its span, and the
/// points of the vertices at the span's start and end.
#[derive(Clone, Debug)]
pub(super) struct Edge<S: Real> {
    pub(super) carrier: Curve3<S>,
    pub(super) span: (S, S),
    pub(super) ends: [Point3<S>; 2],
}

/// Which of a chain's pieces are an edge's image, and the edge.
#[derive(Clone, Debug)]
pub(super) struct Row<S: Real> {
    pub(super) pieces: Range<usize>,
    pub(super) edge: Edge<S>,
    /// Whether the loop runs the edge forward.
    pub(super) forward: bool,
}

/// A loop as the reader takes it: its chain, closed or winding, and the
/// rows its edges are. The pieces that no row holds close its joints. Of a
/// chain with no row at all, every piece is an edge of its own that its
/// image alone states.
#[derive(Clone, Copy)]
pub(super) struct Loop<'a, S: Real, P = Piece<S>> {
    pub(super) pieces: &'a [P],
    pub(super) rows: &'a [Row<S>],
}

/// Why the loops' side is not read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SideUnread {
    /// No point that they wind round was found to stand clear of them:
    /// there is none, the loops being too thin, or the search missed it
    /// ([`crate::clear_point`]). The gap is how far off every edge the
    /// deepest one found stands.
    NotFound(Indeterminate),
    /// **The loops bound no one region**: they wind round one clear point as
    /// they do not round another, or more than once round one. A loop
    /// crosses itself or another, or two run alike, or a ring lies outside
    /// the outline.
    NoOneRegion,
    /// The cuts that would show a point clear ran past their cap. Which
    /// side the loops bound is left open, though one point may have been
    /// shown: whether another winds otherwise was not told.
    RanOut(RanOut),
    /// A piece of a chain has no box: a weight not shown positive, or a
    /// coordinate with no finite bracket.
    NoBox,
    /// The chart cuts into no Bézier cells, and a joint is closed by a
    /// segment that is measured on them.
    NoCells,
}

/// **A stretch of a loop's chain in the chart**: what the winding asks of
/// it, a box that shrinks as it is halved and the points that it runs
/// between; and its points, for the search.
pub(super) trait Stretch<S>: Clone {
    /// The stretch as the search draws it.
    type Drawn;

    /// How often one is halved before a point beside it is given up: the
    /// bits of its coordinates.
    // work-bound: floor — a piece halved this often is `2⁻⁶⁰` of its chain, far under the band: a point still not clear of it is not clear of the edge, and is passed over
    const HALVED: usize = 60;

    /// The straight stretch between two chart points, in homogeneous form.
    fn segment(a: Node<S>, b: Node<S>) -> Self;
    fn first(&self) -> Node<S>;
    fn last(&self) -> Node<S>;
    /// Run the other way.
    fn reversed(self) -> Self;
    /// A box that holds it; `None` where it has none.
    fn bbox(&self) -> Option<Rect>;
    fn halves(&self) -> (Self, Self);
    /// The middles of the points it runs between. Two stretches that meet
    /// agree on the one they share.
    fn ends(&self) -> ([f64; 2], [f64; 2]);
    /// The boxes of its two ends, where it is straight between them.
    fn straight(&self) -> Option<[Rect; 2]>;
    fn drawn(&self) -> Self::Drawn;
    /// Its chart point this share along it, and the way it runs there;
    /// `None` for the way where its edge's carrier says it.
    fn at(drawn: &Self::Drawn, share: f64) -> ([f64; 2], Option<[f64; 2]>);
}

/// **What a chart says of itself** to the reader of the loops on it.
pub(super) trait Chart<S: Decide<Value = S>> {
    /// A stretch of an edge's image on it, or of what closes a joint.
    type Stretch: Stretch<S>;

    /// The point at `(u, v)` and the two partials there.
    fn frame(&self, at: [S; 2]) -> (Point3<S>, Vec3<S>, Vec3<S>);
    /// Whether it may have two normals at `at`.
    fn creased(&self, at: [f64; 2]) -> bool;
    /// Points whose hull holds the chart over `over`, a box in its domain;
    /// `None` where it has none to say.
    fn hull(&self, over: Rect) -> Option<Vec<Point3<S>>>;
}

/// **A spline chart**, its Bézier cells cut where a joint's closing first
/// asks.
pub(super) struct Net<'a, S: Real> {
    chart: &'a NurbsSurface<S>,
    cells: OnceHere<Option<Vec<Patch<S>>>>,
}

impl<'a, S: Real> Net<'a, S> {
    pub(super) fn of(chart: &'a NurbsSurface<S>) -> Self {
        Self {
            chart,
            cells: OnceHere::new(),
        }
    }
}

impl<S: Decide<Value = S>> Chart<S> for Net<'_, S> {
    type Stretch = Piece<S>;

    fn frame(&self, [u, v]: [S; 2]) -> (Point3<S>, Vec3<S>, Vec3<S>) {
        let jet = self.chart.ders(u, v);
        (jet.point, jet.du, jet.dv)
    }

    /// On a knot of either channel.
    fn creased(&self, at: [f64; 2]) -> bool {
        [self.chart.knot_values_u(), self.chart.knot_values_v()]
            .iter()
            .zip(at)
            .any(|(knots, x)| {
                #[allow(clippy::float_cmp)] // the one knot the place stands on
                let on = knots.runs().any(|(k, _)| k.value_channel() == x);
                on
            })
    }

    /// The control points of the cells cut to it.
    fn hull(&self, over: Rect) -> Option<Vec<Point3<S>>> {
        let cells = self.cells.get_or_init(|| bezier_cells(self.chart));
        let mut points = Vec::new();
        for cell in cells.as_ref()? {
            if let Some(part) = cell.rect.meet(over) {
                let cut = cell.restricted(part);
                points.extend(cut.points().map(|p| p + cut.centre));
            }
        }
        Some(points)
    }
}

impl<S: Decide<Value = S>> Stretch<S> for Piece<S> {
    type Drawn = Vec<[f64; 3]>;

    fn segment(a: Node<S>, b: Node<S>) -> Self {
        Piece::segment(a, b)
    }

    fn first(&self) -> Node<S> {
        Piece::first(self)
    }

    fn last(&self) -> Node<S> {
        Piece::last(self)
    }

    fn reversed(self) -> Self {
        Piece::reversed(self)
    }

    fn bbox(&self) -> Option<Rect> {
        Piece::bbox(self)
    }

    fn halves(&self) -> (Self, Self) {
        Piece::halves(self)
    }

    fn ends(&self) -> ([f64; 2], [f64; 2]) {
        Piece::ends(self)
    }

    fn straight(&self) -> Option<[Rect; 2]> {
        let tip = |h| Piece::segment(h, h).bbox();
        (self.net.len() == 2).then_some(())?;
        Some([tip(Piece::first(self))?, tip(Piece::last(self))?])
    }

    fn drawn(&self) -> Self::Drawn {
        self.net.iter().map(|h| h.map(middle)).collect()
    }

    fn at(net: &Self::Drawn, share: f64) -> ([f64; 2], Option<[f64; 2]>) {
        let (at, d) = bezier(net, share);
        (at, Some(d))
    }
}

/// The sheet and the loops on it, as the reader measures them.
pub(super) struct Sheet<'a, S: Decide<Value = S>, C: Chart<S>> {
    chart: C,
    /// The chart's domain in its own coordinates, and its start, which the
    /// chains are held about.
    domain: Rect,
    start: [S; 2],
    periods: [Option<S>; 2],
    /// The channel a loop winds, if one does.
    wound: Option<super::Channel>,
    /// Every loop's chain, boxed.
    chains: Vec<Boxed<'a, C::Stretch>>,
    /// Where each loop that winds starts: a ray through it is not read.
    seams: Vec<[f64; 2]>,
    reach: Rect,
    edges: Vec<Run<'a, S, C::Stretch>>,
    /// Which of them are each loop's.
    loops: Vec<Range<usize>>,
    /// The pieces that close a joint.
    closing: Vec<&'a C::Stretch>,
    eps: f64,
    /// No disc on the sheet is wider.
    across: f64,
}

/// **A chain with a box over each run of its pieces**: a run past the point
/// that a ray leaves crosses the ray as its two ends say, so a count reads
/// only the pieces near the ray.
struct Boxed<'a, P> {
    pieces: &'a [P],
    /// The box over all, then over each half, and so on, each run's halves
    /// after it.
    runs: Vec<Boxes>,
}

struct Boxes {
    of: Range<usize>,
    rect: Rect,
    /// Where the second half's box is, the first half's being next; `None`
    /// at one piece.
    second: Option<usize>,
}

/// An edge as the search reads it.
struct Run<'a, S: Real, P: Stretch<S>> {
    /// Its chart image, in the loop's direction.
    image: Vec<P::Drawn>,
    /// Its carrier; `None` where its one piece alone states it.
    edge: Option<&'a Edge<S>>,
    pieces: &'a [P],
    forward: bool,
    /// The points at equal parameters along the carrier (or the image,
    /// where that alone states it), and how far each chord sags.
    at: Vec<(f64, Point3<f64>)>,
    sag: Vec<f64>,
    ball: (Point3<f64>, f64),
    /// The edge before it on its loop.
    before: usize,
}

/// A place of the chart as the search reads it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    /// In the chart's own coordinates, inside the domain.
    at: [f64; 2],
    point: Point3<f64>,
    normal: Vec3<f64>,
}

/// A touch made ready: the chart point, the step in the chart that goes a
/// metre from it, and the point in space that the disc touches.
pub(super) struct Grown {
    chart: [f64; 2],
    step: [f64; 2],
    touches: Point3<f64>,
    /// Which edge, and the share along it; `None` at a corner.
    on: Option<(usize, f64)>,
}

/// A point of the sheet the certificate is made at.
struct Spot<S: Real> {
    point: Point3<S>,
    /// The unit normal; `None` where the chart has none or may have two.
    normal: Option<Vec3<S>>,
}

fn mid_point<S: Decide>(p: Point3<S>) -> Point3<f64> {
    p.map(middle)
}

/// A coordinate that the search chose, entered at the scalar to read the
/// chart at and never held.
fn at_a_searched_point<S: Decide<Value = S>>(x: f64) -> S {
    // from_computed: found — side::at_a_searched_point: a point the search chose, never held
    S::from_computed(x)
}

fn mid_vec<S: Decide>(v: Vec3<S>) -> Vec3<f64> {
    Vec3::new(middle(v.x), middle(v.y), middle(v.z))
}

/// **How far a point of an edge stands, so that more than ε is clear**
/// (module docs): `sideways`, its distance from the sheet's normal line at
/// `q`, or `plain`, its distance from `q`, less the 2ε that a moved point
/// can stand up that line. `None` for `sideways` where the chart has no
/// one normal at `q`.
fn stands<S: Real>(sideways: Option<S>, plain: S, eps: S) -> S {
    let past = plain - eps * S::lit(lit!(2.0));
    sideways.map_or(past, |s| s.max(past))
}

/// [`stands`], of the vector `v` from `q`.
fn vector_stands(v: Vec3<f64>, normal: Vec3<f64>, eps: f64) -> f64 {
    stands(Some(v.cross(normal).norm()), v.norm(), eps)
}

impl<'a, P> Boxed<'a, P> {
    /// `pieces`, boxed; `None` where one has no box, or there is none.
    fn of<S>(pieces: &'a [P]) -> Option<Self>
    where
        P: Stretch<S>,
    {
        let mut chain = Boxed {
            pieces,
            runs: Vec::with_capacity(2 * pieces.len()),
        };
        chain.boxed::<S>(0..pieces.len())?;
        Some(chain)
    }

    fn boxed<S>(&mut self, of: Range<usize>) -> Option<Rect>
    where
        P: Stretch<S>,
    {
        let at = self.runs.len();
        self.runs.push(Boxes {
            of: of.clone(),
            rect: Rect::point(0.0, 0.0),
            second: None,
        });
        let rect = if of.len() <= 1 {
            self.pieces.get(of.start)?.bbox()?
        } else {
            let half = of.start + of.len() / 2;
            let first = self.boxed::<S>(of.start..half)?;
            self.runs[at].second = Some(self.runs.len());
            first.hull(self.boxed::<S>(half..of.end)?)
        };
        self.runs[at].rect = rect;
        Some(rect)
    }

    /// How often the run `at` crosses the ray ([`crossings`]).
    fn crossings<S>(&self, at: usize, (q, across): (Rect, f64), up: usize) -> Option<i64>
    where
        P: Stretch<S>,
    {
        let Boxes { of, rect, second } = &self.runs[at];
        let ends = || {
            let last = &self.pieces[of.end - 1];
            (self.pieces[of.start].ends().0, last.ends().1)
        };
        if let Some(count) = by_box(*rect, ends, (q, across), up) {
            return Some(count);
        }
        match second {
            Some(second) => Some(
                self.crossings::<S>(at + 1, (q, across), up)?
                    + self.crossings::<S>(*second, (q, across), up)?,
            ),
            None => crossings(&self.pieces[of.start], *rect, (q, across), up, P::HALVED),
        }
    }
}

/// The value and derivative at `t` of a Bézier net in homogeneous form.
fn bezier(net: &[[f64; 3]], t: f64) -> ([f64; 2], [f64; 2]) {
    let mut row = net.to_vec();
    let mut last = [row[0], row[0]];
    while row.len() > 1 {
        if row.len() == 2 {
            last = [row[0], row[1]];
        }
        row = row
            .windows(2)
            .map(|w| core::array::from_fn(|c| w[0][c] + (w[1][c] - w[0][c]) * t))
            .collect();
    }
    let [x, y, w] = row[0];
    #[allow(clippy::cast_precision_loss)] // a piece's degree
    let n = (net.len() - 1) as f64;
    let d: [f64; 3] = core::array::from_fn(|c| (last[1][c] - last[0][c]) * n);
    let at = [x / w, y / w];
    (at, [(d[0] - d[2] * at[0]) / w, (d[1] - d[2] * at[1]) / w])
}

impl<S: Decide<Value = S>, P: Stretch<S>> Run<'_, S, P> {
    /// The chart point this share along the edge as its loop runs it, and
    /// the way it runs there.
    fn image_at(&self, share: f64) -> ([f64; 2], Option<[f64; 2]>) {
        let (piece, t) = self.piece_at(share);
        P::at(&self.image[piece], t)
    }

    /// Which piece of the image this share along the edge is on, and the
    /// share along that.
    fn piece_at(&self, share: f64) -> (usize, f64) {
        #[allow(clippy::cast_precision_loss)] // a chain's pieces
        let along = share * self.image.len() as f64;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // in 0..len
        let k = (along as usize).min(self.image.len() - 1);
        #[allow(clippy::cast_precision_loss)]
        let t = along - k as f64;
        (k, t)
    }

    /// The way its carrier runs in space, as the loop runs it, this share
    /// along its piece `k`.
    fn carried(&self, k: usize, t: f64) -> Option<Vec3<f64>> {
        let edge = self.edge?;
        #[allow(clippy::cast_precision_loss)] // a chain's pieces
        let share = (k as f64 + t) / self.image.len() as f64;
        let (t0, t1) = (middle(edge.span.0), middle(edge.span.1));
        let way = |d: S::Value| middle(d);
        let (at, sign) = if self.forward {
            (t0 + (t1 - t0) * share, 1.0)
        } else {
            (t1 - (t1 - t0) * share, -1.0)
        };
        let (_, d) = edge.carrier.ders1_at(at);
        Some(Vec3::new(way(d.x), way(d.y), way(d.z)) * sign)
    }
}

impl<'a, S: Decide<Value = S>, C: Chart<S>> Sheet<'a, S, C> {
    /// The loops `loops` on `chart`.
    pub(super) fn of(
        chart: C,
        (domain, start): (Rect, [S; 2]),
        periods: [Option<S>; 2],
        loops: &[Loop<'a, S, C::Stretch>],
        wound: Option<super::Channel>,
        band: Band,
    ) -> Result<Self, SideUnread> {
        let mut sheet = Self {
            chart,
            domain,
            start,
            periods,
            wound,
            chains: Vec::new(),
            seams: Vec::new(),
            reach: Rect::point(0.0, 0.0),
            edges: Vec::new(),
            loops: Vec::new(),
            closing: Vec::new(),
            eps: band.zero(),
            across: 0.0,
        };
        for l in loops {
            sheet
                .chains
                .push(Boxed::of(l.pieces).ok_or(SideUnread::NoBox)?);
            if wound.is_some()
                && let Some(first) = l.pieces.first()
            {
                sheet.seams.push(first.ends().0);
            }
            let first = sheet.edges.len();
            if l.rows.is_empty() {
                for piece in l.pieces {
                    sheet.push(core::slice::from_ref(piece), None, true);
                }
            }
            let mut next = 0;
            for row in l.rows {
                sheet.closing.extend(&l.pieces[next..row.pieces.start]);
                next = row.pieces.end;
                sheet.push(&l.pieces[row.pieces.clone()], Some(&row.edge), row.forward);
            }
            if !l.rows.is_empty() {
                sheet.closing.extend(&l.pieces[next..]);
            }
            // Each edge follows the one before it, the first the last.
            let last = sheet.edges.len();
            if first < last {
                sheet.edges[first].before = last - 1;
                sheet.loops.push(first..last);
            }
        }
        let boxes = sheet.chains.iter().map(|c| c.runs[0].rect);
        sheet.reach = boxes.reduce(Rect::hull).ok_or(SideUnread::NoBox)?;
        let mut points = sheet.edges.iter().flat_map(|e| &e.at).map(|&(_, p)| p);
        if let Some(first) = points.next() {
            sheet.across = 2.0 * points.map(|p| (p - first).norm()).fold(0.0, f64::max);
        }
        Ok(sheet)
    }

    /// Takes an edge up: its image, and the points the search reads it as.
    fn push(&mut self, pieces: &'a [C::Stretch], edge: Option<&'a Edge<S>>, forward: bool) {
        let image = pieces.iter().map(Stretch::drawn).collect();
        let mut run = Run {
            image,
            edge,
            pieces,
            forward,
            at: Vec::new(),
            sag: Vec::new(),
            ball: (Point3::new(0.0, 0.0, 0.0), 0.0),
            before: self.edges.len().wrapping_sub(1),
        };
        let (t0, t1) = edge.map_or((0.0, 1.0), |e| (middle(e.span.0), middle(e.span.1)));
        let straight = edge.is_some_and(|e| e.carrier.as_line().is_some());
        let n = if straight { 1 } else { CHORDS };
        #[allow(clippy::cast_precision_loss)] // twice the chords
        let t = |i: usize, of: usize| t0 + (t1 - t0) * (i as f64 / of as f64);
        for i in 0..=n {
            let t = t(i, n);
            run.at.push((t, self.on(&run, t).0));
        }
        for i in 0..n {
            let (a, b) = (run.at[i].1, run.at[i + 1].1);
            run.sag.push(if straight {
                0.0
            } else {
                // Twice what the middle stands off, for a chord that sags
                // more elsewhere.
                2.0 * (self.on(&run, t(2 * i + 1, 2 * n)).0 - a.mid(b)).norm()
            });
        }
        let centre = run.at[0].1.mid(run.at[n].1);
        let reach = run.at.iter().map(|&(_, p)| (p - centre).norm());
        let sag = run.sag.iter().copied().fold(0.0, f64::max);
        run.ball = (centre, reach.fold(0.0, f64::max) + sag);
        self.edges.push(run);
    }

    /// The point at `t` along an edge and its derivative.
    fn on(&self, run: &Run<'_, S, C::Stretch>, t: f64) -> (Point3<f64>, Vec3<f64>) {
        if let Some(edge) = run.edge {
            let (p, d) = edge.carrier.ders1_at(t);
            return (mid_point(p), mid_vec(d));
        }
        let (at, d) = run.image_at(t);
        let (Some((p, du, dv)), Some(d)) = (self.frame(at), d) else {
            let nan = f64::NAN;
            return (Point3::new(nan, nan, nan), Vec3::new(nan, nan, nan));
        };
        (p, du * d[0] + dv * d[1])
    }

    /// `held`, about the chart's start, in its own coordinates and inside
    /// its domain; `None` past the end of a channel it is not closed in by
    /// more than rounding.
    fn inside(&self, held: [f64; 2]) -> Option<[f64; 2]> {
        let ends = [self.domain.u, self.domain.v];
        let mut at = [0.0; 2];
        for k in 0..2 {
            let (lo, hi) = ends[k];
            let x = held[k] + middle(self.start[k]);
            at[k] = match self.periods[k] {
                Some(p) => {
                    let p = middle(p);
                    (x - ((x - lo) / p).floor() * p).clamp(lo, hi)
                }
                None => {
                    let by = (hi - lo) * PAST_THE_END;
                    if !(x >= lo - by && x <= hi + by) {
                        return None;
                    }
                    x.clamp(lo, hi)
                }
            };
        }
        Some(at)
    }

    /// The point and the partials at `held`, for the search.
    fn frame(&self, held: [f64; 2]) -> Option<(Point3<f64>, Vec3<f64>, Vec3<f64>)> {
        let at = self.inside(held)?;
        let (point, du, dv) = self.chart.frame(at.map(at_a_searched_point));
        Some((mid_point(point), mid_vec(du), mid_vec(dv)))
    }

    /// What the nearest edge but `but` stands from `q` at most: the end of
    /// the nearest ball.
    fn within(&self, q: &Place, but: Option<usize>) -> f64 {
        self.edges
            .iter()
            .enumerate()
            .filter(|&(k, _)| Some(k) != but)
            .map(|(_, run)| (run.ball.0 - q.point).norm() + run.ball.1)
            .fold(f64::INFINITY, f64::min)
    }

    /// The least that `run` stands from `q`, or `least` where it is no
    /// nearer.
    fn off_run(&self, run: &Run<'_, S, C::Stretch>, q: &Place, least: f64) -> f64 {
        self.nearest(run, q, least).0
    }

    /// [`Self::off_run`], and the point of the edge that stands there.
    fn nearest(&self, run: &Run<'_, S, C::Stretch>, q: &Place, least: f64) -> (f64, Point3<f64>) {
        let stands = |p: Point3<f64>| vector_stands(p - q.point, q.normal, self.eps);
        let (centre, reach) = run.ball;
        if (centre - q.point).norm() - reach - 2.0 * self.eps >= least {
            return (least, q.point);
        }
        // Chords within what the nearest of them stands off at most.
        let near = |i: usize| {
            let ((_, a), (_, b)) = (run.at[i], run.at[i + 1]);
            let along = b - a;
            let share = ((q.point - a).dot(along) / along.norm_squared()).clamp(0.0, 1.0);
            let share = if share.is_nan() { 0.0 } else { share };
            let near = a + along * share;
            (share, near, (near - q.point).norm())
        };
        let chords = 0..run.sag.len();
        let within = chords
            .clone()
            .map(|i| near(i).2 + run.sag[i])
            .fold(f64::INFINITY, f64::min);
        let mut best = (least, q.point);
        let nearer = |best: (f64, Point3<f64>), p| {
            let d = stands(p);
            if d < best.0 { (d, p) } else { best }
        };
        for i in chords {
            let (share, near, plain) = near(i);
            if plain - run.sag[i] - 2.0 * self.eps > best.0.min(within) {
                continue;
            }
            let (ta, tb) = (run.at[i].0, run.at[i + 1].0);
            if run.at.len() == 2 {
                best = nearer(best, near);
                continue;
            }
            // Towards the nearest point of this stretch.
            let mut t = ta + (tb - ta) * share;
            let (mut p, mut d) = self.on(run, t);
            for _ in 0..FOOT_STEPS {
                let next = t + (q.point - p).dot(d) / d.norm_squared();
                let next = next.clamp(ta.min(tb), ta.max(tb));
                #[allow(clippy::float_cmp)] // the step has no bits left
                if next.is_nan() || next == t {
                    break;
                }
                t = next;
                (p, d) = self.on(run, t);
            }
            best = nearer(best, p);
        }
        best
    }

    /// Which way the loops wind round `at`, a place of the chart, exactly;
    /// `None` where a piece is not told from it.
    fn winds_round(&self, at: [f64; 2]) -> Option<i64> {
        let mut held = [(0.0, 0.0); 2];
        let mut copies: [Vec<(f64, f64)>; 2] = [Vec::new(), Vec::new()];
        let reach = [self.reach.u, self.reach.v];
        for k in 0..2 {
            let x = at_a_searched_point::<S>(at[k]) - self.start[k];
            held[k] = x.structure_ends()?.pair();
            match self.periods[k] {
                None => copies[k].push(held[k]),
                Some(p) => {
                    for n in periods_onto(held[k], reach[k], middle(p)) {
                        #[allow(clippy::cast_possible_truncation)] // whole, and told small
                        let n = (n.abs() < MOST_PERIODS).then_some(n as i64)?;
                        let moved = x + p * S::integer(n);
                        copies[k].push(moved.structure_ends()?.pair());
                    }
                }
            }
        }
        // The ray runs across the channel that is wound, along `v` where
        // none is.
        let up = usize::from(self.wound != Some(super::Channel::V));
        let mut sum = 0;
        for &u in &copies[0] {
            for &v in &copies[1] {
                let q = Rect { u, v };
                let (cu, cv) = q.centre();
                let across = [cu, cv][1 - up];
                let tie =
                    |x: f64| (x - across).abs() <= NEAR_A_SEAM * (1.0 + x.abs() + across.abs());
                if self.seams.iter().any(|s| tie(s[1 - up])) {
                    return None;
                }
                for chain in &self.chains {
                    sum += chain.crossings::<S>(0, (q, across), up)?;
                }
            }
        }
        // A run towards `+u` that a ray along `+v` meets has `q` on its
        // right.
        Some(if up == 1 { -sum } else { sum })
    }

    /// **Whether the loops bound the one point that a side of the chart is**,
    /// `along` some places of that side, where every edge stands off the point
    /// ([`Self::stands_off`]); `None` where no place is read.
    ///
    /// No image reaches the side then, so the loops wind one number of times
    /// round every place of it, and any one that is read says it. An image
    /// stands within ε of its carrier at one parameter, and the carrier more
    /// than 3ε from the point. The run of an iso image past its carrier's end
    /// to its meet is not measured (*not yet*, the module docs); the meet is
    /// within 2ε of that end, so off the point, and an iso line touches an end
    /// of the chart only where it ends itself.
    pub(super) fn holds_a_point(&self, along: impl IntoIterator<Item = [f64; 2]>) -> Option<bool> {
        let winds = along.into_iter().find_map(|at| self.winds_round(at));
        winds.map(|n| n != 0)
    }

    /// Whether every edge stands more than 3ε from `point`, a point of the
    /// sheet that no one normal is read at ([`Self::stands_clear`]).
    ///
    /// # Errors
    ///
    /// [`Self::stands_clear`]'s.
    pub(super) fn stands_off(&self, point: Point3<S>, band: Band) -> Result<bool, SideUnread> {
        let spot = Spot {
            point,
            normal: None,
        };
        self.stands_clear(&spot, band, &mut Counter::new(Allowed::fixed(PIECES)))
    }

    /// The certificate's reading of the place `at`.
    fn spot(&self, at: [f64; 2]) -> Spot<S> {
        let (point, du, dv) = self.chart.frame(at.map(at_a_searched_point));
        let (normal, length) = du.cross(dv).direction_and_length();
        Spot {
            point,
            normal: (!self.chart.creased(at) && length.structure_positive()).then_some(normal),
        }
    }

    /// **Whether every edge stands clear of `spot`** (module docs): decided
    /// once, on the least of the pieces' clearances.
    ///
    /// What a piece's ends and its length say of it ([`off_piece`]) holds
    /// of its image on the plane across the normal too, so of its distance
    /// from the normal line as from the point.
    fn stands_clear(
        &self,
        spot: &Spot<S>,
        band: Band,
        spent: &mut Counter,
    ) -> Result<bool, SideUnread> {
        let eps: S = band.zero_width().at();
        let finest: S = band.zero_width().times(FINEST_PIECE).at();
        let mut clearances: Vec<S> = Vec::new();
        let positive =
            |x: S| steer(CurvedSideRead::Piece, Margin::sign_of(x), "F74") == Pick::Positive;
        let off = |a: Point3<S>, b: Point3<S>, length: S| {
            let (a, b) = (a - spot.point, b - spot.point);
            let sideways = spot
                .normal
                .map(|n| off_piece(n.cross(a).norm() + n.cross(b).norm(), length));
            stands(sideways, off_piece(a.norm() + b.norm(), length), eps)
        };
        let off_line = |a: Point3<S>, b: Point3<S>| {
            let origin = Point3::new(S::zero(), S::zero(), S::zero());
            let from = |a: Vec3<S>, b: Vec3<S>| {
                let (line, length) = geom::Line::chord(origin + a, origin + b);
                line.distance_within(origin, (S::zero(), length))
            };
            let (a, b) = (a - spot.point, b - spot.point);
            let sideways = spot.normal.map(|n| from(n.cross(a), n.cross(b)));
            stands(sideways, from(a, b), eps)
        };
        for run in &self.edges {
            let Some(edge) = run.edge else {
                for piece in run.pieces {
                    match self.closing_off(piece, spot, eps, finest, spent)? {
                        Some(d) => clearances.push(d),
                        None => return Ok(false),
                    }
                }
                continue;
            };
            let (t0, t1) = edge.span;
            let (first, last) = (edge.carrier.eval(t0), edge.carrier.eval(t1));
            // What joins the carrier's ends to the vertices.
            for (a, b) in [(edge.ends[0], first), (last, edge.ends[1])] {
                let d = off(a, b, (b - a).norm());
                if !positive(d - eps) {
                    return Ok(false);
                }
                clearances.push(d);
            }
            let straight = edge.carrier.as_line().is_some();
            let at = |i: u64, n: u64| S::station(t0, t1, i, n);
            let mut pieces = vec![((0_u64, 1_u64), first, last)];
            let search = geom_core::work::Search::open();
            while let Some(((i, n), a, b)) = pieces.pop() {
                search.round();
                let (length, d) = if straight {
                    ((b - a).norm(), off_line(a, b))
                } else {
                    let length = piece_length(&edge.carrier, (at(i, n), at(i + 1, n)));
                    (length, off(a, b, length))
                };
                if positive(d - eps) {
                    clearances.push(d);
                    continue;
                }
                let m = edge.carrier.eval(at(2 * i + 1, 2 * n));
                if n < MOST_PIECES
                    && positive(off(m, m, S::zero()) - eps)
                    && positive(length - finest)
                {
                    cut(spent)?;
                    pieces.push(((2 * i, 2 * n), a, m));
                    pieces.push(((2 * i + 1, 2 * n), m, b));
                } else {
                    return Ok(false);
                }
            }
        }
        for piece in &self.closing {
            match self.closing_off(piece, spot, eps, finest, spent)? {
                Some(d) => clearances.push(d),
                None => return Ok(false),
            }
        }
        // A point not clear is passed over, not refused, so whether one is
        // held to it is a choice.
        let Some(least) = clearances
            .into_iter()
            .reduce(S::min)
            .filter(|&d| positive(d - eps))
        else {
            return Ok(false);
        };
        let stands_off = decide(
            CurvedSideRead::Clearance,
            Margin::sign_of(least - eps),
            Band::enclosure_sign(),
        )
        .map_err(|e| SideUnread::NotFound(e.erased()))?;
        Ok(stands_off == Sign::Positive)
    }

    /// **How far a piece that no carrier stands for is off `spot`**, a lower
    /// bound; `None` where some of it is not clear.
    ///
    /// The sheet over the piece's box lies in the hull of the points that
    /// [`Self::hull_over`] gives, so it stands as far off as the nearest of
    /// them in any one direction.
    fn closing_off(
        &self,
        piece: &C::Stretch,
        spot: &Spot<S>,
        eps: S,
        finest: S,
        spent: &mut Counter,
    ) -> Result<Option<S>, SideUnread> {
        let positive =
            |x: S| steer(CurvedSideRead::Piece, Margin::sign_of(x), "F74") == Pick::Positive;
        let mut least: Option<S> = None;
        let mut pieces = vec![(1_u64, piece.clone())];
        let search = geom_core::work::Search::open();
        while let Some((n, piece)) = pieces.pop() {
            search.round();
            let points = self.hull_over(piece.bbox().ok_or(SideUnread::NoBox)?)?;
            let Some(&first) = points.first() else {
                return Ok(None);
            };
            let nought = Vec3::new(S::zero(), S::zero(), S::zero());
            let from: Vec<Vec3<S>> = points.iter().map(|&p| p - spot.point).collect();
            let sum = from.iter().fold(nought, |s, &v| s + v);
            let along = |way: Vec3<S>| -> Option<S> {
                let length = way.norm();
                if !length.structure_positive() {
                    return None;
                }
                from.iter().map(|v| v.dot(way) / length).reduce(S::min)
            };
            let sideways = spot.normal.and_then(|n| {
                let flat = sum - n * n.dot(sum);
                let run = n.cross(points[points.len() - 1] - first);
                [along(flat), along(run), along(-run)]
                    .into_iter()
                    .flatten()
                    .reduce(S::max)
            });
            // With no one way to the points, the normal line alone is asked.
            let off = along(sum).map_or(sideways, |plain| Some(stands(sideways, plain, eps)));
            if let Some(d) = off
                && positive(d - eps)
            {
                least = Some(least.map_or(d, |l| l.min(d)));
                continue;
            }
            let size = points
                .iter()
                .map(|&p| (p - first).norm())
                .fold(S::zero(), S::max);
            if n >= MOST_PIECES || !positive(size - finest) {
                return Ok(None);
            }
            let (a, b) = piece.halves();
            cut(spent)?;
            pieces.push((2 * n, a));
            pieces.push((2 * n, b));
        }
        Ok(least)
    }

    /// Points whose hull holds the chart ([`Chart::hull`]) over `held`, a box
    /// about its start, on every sheet of a closed channel that it meets.
    fn hull_over(&self, held: Rect) -> Result<Vec<Point3<S>>, SideUnread> {
        let ends = [self.domain.u, self.domain.v];
        let mut boxes: [Vec<(f64, f64)>; 2] = [Vec::new(), Vec::new()];
        for (k, side) in [held.u, held.v].into_iter().enumerate() {
            let Some(start) = self.start[k].structure_ends().map(geom_core::Ends::pair) else {
                return Ok(Vec::new());
            };
            let (lo, hi) = ends[k];
            let at =
                Interval::from_bounds(side.0, side.1) + Interval::from_bounds(start.0, start.1);
            let ends = |x: Interval| (certified_lo(x), certified_hi(x));
            match self.periods[k] {
                None => {
                    let at = ends(at);
                    boxes[k].push((at.0.clamp(lo, hi), at.1.clamp(lo, hi)));
                }
                Some(p) => {
                    let Some((p0, p1)) = p.structure_ends().map(geom_core::Ends::pair) else {
                        return Ok(Vec::new());
                    };
                    for n in periods_onto(ends(at), (lo, hi), middle(p)) {
                        let by = Interval::from_bounds(p0, p1) * Interval::from_bounds(n, n);
                        let moved = ends(at + by);
                        if moved.1 >= lo && moved.0 <= hi {
                            boxes[k].push((moved.0.max(lo), moved.1.min(hi)));
                        }
                    }
                }
            }
        }
        let mut points = Vec::new();
        for &u in &boxes[0] {
            for &v in &boxes[1] {
                points.extend(self.chart.hull(Rect { u, v }).ok_or(SideUnread::NoCells)?);
            }
        }
        Ok(points)
    }

    /// **The side** (module docs): `Positive` where the loops run
    /// counterclockwise in the chart about what they bound.
    pub(super) fn side(&self, band: Band) -> Result<Sign, SideUnread> {
        self.side_at(band).map(|(side, _)| side)
    }

    /// [`Self::side`], and the place that it is read at.
    ///
    /// A certificate that reaches the cap ends the reading, whatever it was
    /// asked for. A point that winds otherwise and could not be tried would
    /// leave the answer to the cap.
    fn side_at(&self, band: Band) -> Result<(Sign, Place), SideUnread> {
        self.side_within(band, PIECES)
    }

    /// [`Self::side_at`], within `cuts`.
    fn side_within(&self, band: Band, cuts: Cap) -> Result<(Sign, Place), SideUnread> {
        let mut spent = Counter::new(Allowed::fixed(cuts));
        let mut deepest = 0.0_f64;
        let looked = core::iter::once_with(|| beside(self, self.eps)).chain(levels(self, self.eps));
        for mut found in looked {
            found.sort_by(|a, b| b.clear.total_cmp(&a.clear));
            for f in found.iter().filter(|f| f.winds != 0) {
                deepest = deepest.max(f.clear);
            }
            let mut shown = |f: &Found<Place>| -> Result<bool, SideUnread> {
                if f.clear.is_nan() || f.clear <= self.eps {
                    return Ok(false);
                }
                self.stands_clear(&self.spot(f.at.at), band, &mut spent)
            };
            let mut side = None;
            for f in found.iter().filter(|f| f.winds.abs() == 1) {
                if shown(f)? {
                    side = Some((f.winds, f.at));
                    break;
                }
            }
            // With no side read, each that they wind round once was tried.
            let read = side.map(|(s, _)| s);
            let once = |f: &&Found<Place>| f.winds.abs() != 1 || read.is_some();
            for f in found.iter().filter(once) {
                if f.winds != 0 && Some(f.winds) != read && shown(f)? {
                    return Err(SideUnread::NoOneRegion);
                }
            }
            if let Some((side, at)) = side {
                let side = if side > 0 {
                    Sign::Positive
                } else {
                    Sign::Negative
                };
                return Ok((side, at));
            }
        }
        Err(SideUnread::NotFound(gap::<S>(deepest, band)))
    }
}

/// Charges one cut of a piece in two.
fn cut(spent: &mut Counter) -> Result<(), SideUnread> {
    if !spent.admits(1) {
        return Err(SideUnread::RanOut(spent.ran_out()));
    }
    spent.spend(1);
    Ok(())
}

/// The distance `d`, measured at the one point found, as a refusal quotes
/// it: no bound of a longer one, so both ends are `d`.
fn gap<S: Decide>(d: f64, band: Band) -> Indeterminate {
    let read =
        geom_core::k_stats::decide_reported(CurvedSideRead::Gap, Margin::<S>::between(d, d), band);
    match read {
        Ok(decided) => {
            let passes = match decided.sign {
                Sign::Positive => SizedPass::Zero,
                Sign::Zero | Sign::Negative => SizedPass::Positive,
            };
            geom_core::k_stats::gate_rejection(CurvedSideRead::Gap, decided, band, passes).erased()
        }
        Err(source) => source.erased(),
    }
}

/// Which way a run goes over the line that the ray lies on, by its ends.
fn sides_changed((a, b): ([f64; 2], [f64; 2]), across: f64, up: usize) -> i64 {
    let past = |p: [f64; 2]| i64::from(p[1 - up] >= across);
    past(b) - past(a)
}

/// [`crossings`] where the box alone tells it.
fn by_box(
    rect: Rect,
    ends: impl Fn() -> ([f64; 2], [f64; 2]),
    (q, across): (Rect, f64),
    up: usize,
) -> Option<i64> {
    let (sides, at) = ([rect.u, rect.v], [q.u, q.v]);
    let along = sides[1 - up];
    if along.1 < across || along.0 > across || sides[up].1 < at[up].0 {
        return Some(0);
    }
    (sides[up].0 > at[up].1).then(|| sides_changed(ends(), across, up))
}

/// **How often `piece` crosses the ray from `q`** along the channel `up`,
/// counted by the way it runs along the other. A piece whose box is off
/// the ray crosses it nowhere; one whose box is wholly past `q` as its ends
/// say, whatever it does between; any other is halved.
///
/// An end stands on one side of the ray by its middle, so two pieces that
/// share it agree, and moving it there within its box moves the chain over
/// nothing nearer than the box.
fn crossings<S, P: Stretch<S>>(
    piece: &P,
    rect: Rect,
    (q, across): (Rect, f64),
    up: usize,
    halvings: usize,
) -> Option<i64> {
    let ends = || piece.ends();
    if let Some(count) = by_box(rect, ends, (q, across), up) {
        return Some(count);
    }
    if let Some(ends) = piece.straight()
        && let Some(above) = segment_past(ends, q, up)
    {
        return Some(if above {
            sides_changed(piece.ends(), across, up)
        } else {
            0
        });
    }
    let halvings = halvings.checked_sub(1)?;
    let (x, y) = piece.halves();
    let (rx, ry) = (x.bbox()?, y.bbox()?);
    Some(
        crossings(&x, rx, (q, across), up, halvings)?
            + crossings(&y, ry, (q, across), up, halvings)?,
    )
}

/// Whether a segment whose ends, in the boxes `a` and `b`, stand clearly either side of `q` across
/// the ray passes past it along `up`; `None` where that is not told.
fn segment_past([a, b]: [Rect; 2], q: Rect, up: usize) -> Option<bool> {
    let held = |(lo, hi): (f64, f64)| Interval::from_bounds(lo, hi);
    let of = |r: Rect| [held(r.u), held(r.v)];
    let (a, b, q) = (of(a), of(b), of(q));
    let x = 1 - up;
    let turn = (b[x] - a[x]) * (q[up] - a[up]) - (b[up] - a[up]) * (q[x] - a[x]);
    let ends = |x: Interval| (certified_lo(x), certified_hi(x));
    let (run, (lo, hi)) = (ends(b[x] - a[x]), ends(turn));
    match (run.0 > 0.0, run.1 < 0.0) {
        (true, _) if hi < 0.0 => Some(true),
        (true, _) if lo > 0.0 => Some(false),
        (_, true) if lo > 0.0 => Some(true),
        (_, true) if hi < 0.0 => Some(false),
        _ => None,
    }
}

impl<S: Decide<Value = S>, C: Chart<S>> Field for Sheet<'_, S, C> {
    type Place = Place;
    type Grown = Grown;

    fn loops(&self) -> &[Range<usize>] {
        &self.loops
    }

    fn pieces(&self, i: usize) -> usize {
        self.edges[i].image.len()
    }

    fn grown(&self, touch: Touch) -> Option<Grown> {
        // On a piece of an edge, this share along it.
        let left_at = |(i, piece, t): (usize, usize, f64)| {
            let (at, d) = C::Stretch::at(&self.edges[i].image[piece], t);
            let (p, du, dv) = self.frame(at)?;
            let normal = du.cross(dv).normalize();
            let run = match d {
                Some(d) => du * d[0] + dv * d[1],
                None => self.edges[i].carried(piece, t)?,
            };
            let left = normal.cross(run).normalize();
            left.norm().is_finite().then_some((at, p, (du, dv), left))
        };
        let (at, touches, (du, dv), way, on) = match touch {
            Touch::Edge(i, share, side) => {
                let (piece, t) = self.edges[i].piece_at(share);
                let (at, p, d, left) = left_at((i, piece, t))?;
                let place = Place {
                    at,
                    point: p,
                    normal: d.0.cross(d.1).normalize(),
                };
                let (_, foot) = self.nearest(&self.edges[i], &place, f64::INFINITY);
                (at, foot, d, left * side, Some((i, share)))
            }
            Touch::Corner(i, piece, share, side) => {
                let (at, p, d, own) = left_at((i, piece, 0.0))?;
                let last = self.edges[i].before;
                let before = match piece.checked_sub(1) {
                    Some(k) => (i, k, 1.0),
                    None => (last, self.edges[last].image.len() - 1, 1.0),
                };
                let (_, _, _, before) = left_at(before)?;
                if own.dot(before) > RUNS_ON {
                    return None;
                }
                let way = (before * (1.0 - share) + own * share).normalize();
                (at, p, d, way * side, None)
            }
        };
        // The step in the chart that goes a metre along `way`.
        let (e, f, g) = (du.dot(du), du.dot(dv), dv.dot(dv));
        let (x, y) = (way.dot(du), way.dot(dv));
        let det = e * g - f.powi(2);
        let step = [(g * x - f * y) / det, (e * y - f * x) / det];
        (step[0].is_finite() && step[1].is_finite()).then_some(Grown {
            chart: at,
            step,
            touches,
            on,
        })
    }

    fn centre(&self, at: &Grown, r: f64) -> Option<Place> {
        let held = [0, 1].map(|k| at.chart[k] + at.step[k] * r);
        let within = self.inside(held)?;
        let (point, du, dv) = self.frame(held)?;
        let normal = du.cross(dv).normalize();
        normal.norm().is_finite().then_some(Place {
            at: within,
            point,
            normal,
        })
    }

    fn off_touch(&self, at: &Grown, q: &Place) -> f64 {
        vector_stands(at.touches - q.point, q.normal, self.eps)
    }

    fn room(&self, at: &Grown) -> f64 {
        let Some((i, share)) = at.on else {
            return 0.0;
        };
        let plain = Place {
            at: at.chart,
            point: at.touches,
            normal: Vec3::new(0.0, 0.0, 0.0),
        };
        let mut least = self.across.min(self.within(&plain, Some(i)));
        for (k, run) in self.edges.iter().enumerate() {
            if k != i {
                least = self.off_run(run, &plain, least);
            }
        }
        // What of the edge itself is not beside the place.
        let run = &self.edges[i];
        let n = run.at.len() - 1;
        let forward = run.forward;
        for (j, c) in run.at.windows(2).enumerate() {
            #[allow(clippy::cast_precision_loss)] // the chords
            let (a, b) = (j as f64 / n as f64, (j + 1) as f64 / n as f64);
            let share = if forward { share } else { 1.0 - share };
            if n > 1 && (a - share > 0.2 || share - b > 0.2) {
                let near = |p: Point3<f64>| (p - at.touches).norm();
                least = least.min(near(c[0].1)).min(near(c[1].1));
            }
        }
        least
    }

    fn clear(&self, q: &Place) -> f64 {
        self.edges.iter().fold(self.within(q, None), |least, run| {
            self.off_run(run, q, least)
        })
    }

    fn winds(&self, q: &Place) -> Option<i64> {
        self.winds_round(q.at)
    }

    fn widest(&self) -> f64 {
        self.across
    }
}

#[cfg(test)]
#[path = "side_rows.rs"]
mod side_rows;
