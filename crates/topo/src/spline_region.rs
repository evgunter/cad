//! **Where a point lies against a spline face**: the NURBS and
//! approximating-surface arm of [`crate::contain::curved_face_placement`],
//! reached once the boundary walk has placed the point off every edge.
//!
//! # The carrier: a foot, or a lower bound past the band
//!
//! A spline face has no implicit form and is given no signed residual
//! (C5, the curve × face clause). The point is decided ON the carrier by
//! a foot, a point of the chart decided within the band of it, and OFF
//! the carrier by a lower bound on its distance past the band. Both come
//! from one walk over the chart's Bézier cells, subdivided: a cell whose
//! control hull lies definitely past the band of the point holds no point
//! of the carrier near it and is dropped, and the centre of a cell that
//! is kept is its foot candidate. Nothing reads a derivative of the chart
//! at a point, so a crease (a C⁰ knot run) is a cell boundary like any
//! other, and a fold or a stationary point of the chart is no foot unless
//! its distance decides.
//!
//! # The foot's sheet
//!
//! A carrier can pass within the band of the point on a sheet the face
//! does not use (one folded back over the face, or a span that comes
//! round), so no one foot is the face's. Every kept cell is placed in the
//! face's trim, and the reading is:
//!
//! - **In** where some foot decided within the band lies in the trim: the
//!   point is within the band of a point of the face, and the foot's
//!   margin is the decision that put it there;
//! - **Out** where some foot decided within the band exists and every
//!   kept cell lies wholly outside the trim: no point of the face is
//!   within the band, and the point is on the carrier;
//! - **off the carrier** where no cell is kept;
//! - otherwise unsettled. An in-band reading escalates and never prunes.
//!
//! # What the reading leaves on the record
//!
//! **Its answer, and what the answer rests on** (`SplineRegionRead::Face`): not
//! how many cells the walk took, which a box and a member of it differ in. By
//! the answer:
//!
//! - whether a cell is past the band, and where a cell lies in the trim, are
//!   asked only to pass over it. One left undecided is quartered, and whichever
//!   way it would have gone the answer is the same: a cell that holds a foot is
//!   past the band at no member. So these leave nothing;
//! - **off the carrier** and **Out** hand on no foot, and hold at every member
//!   whatever foot it decides: off the carrier has none, and Out has every cell
//!   that is left outside the trim. A middle left undecided leaves nothing;
//! - **In** hands on its foot, whose place its readers build from
//!   ([`crate::face_normal::spline_outward_normal_at`]), so it rests on every
//!   foot tried ahead of it that a member may hand on instead. A middle in band
//!   throughout the box is no foot at any member, and each walks on past it to
//!   the same one: it leaves nothing. At a point there is no other member, and
//!   nothing is left. What a member may read otherwise stays open: a middle that
//!   straddles the band's edge, one whose place in the trim is not read, a cell
//!   that the box stops at and a member may quarter once more, and a guess made
//!   ahead of the walk, which is another place at another member ([`Tried`]).
//!
//! **A guess that the box cannot make** is one more, on a screw's wall: the
//! wall's rows by the point's height are told from points alone
//! ([`screw_rows_near`]), so a box about a moving one walks where its members
//! guess ([`members_guess`]). A member's guess in the trim is another foot, and one
//! in band of the trim refuses it, so **In** stays open there. **Out** does not: a
//! guess that is a foot lies in a cell that the box kept, and each of those is
//! outside the trim whole. Off the carrier no guess is a foot. *Not yet*: a guess
//! that a box makes as its members do, so that such a box may close
//! (`work/attempts/a-guess-on-a-screws-wall-hands-on-a-foot-of-the-box-read.md`).
//!
//! An unsettled reading rests on all that it left open, which goes back on the
//! record as one escalation, so the leaf is split.
//!
//! # The trim
//!
//! The face's trim in its chart, the query's placement in it and the
//! chart's Bézier cells that meter both are the crate root's
//! ([`crate::spline_trim`], whose docs say how a query is read and why
//! its cut is well conditioned); this arm walks the cells and places each
//! kept cell and foot through it.

use core::cell::{OnceCell, RefCell};
use std::collections::VecDeque;

use geom::NurbsSurface;
use geom_brep::screw_stand::screw_rows_near;
use geom_core::k_stats::{
    Answer, Answered, AttemptEnd, CandidateRead, OpenRuns, Says, SearchSite, Wanting, ask,
    one_sided, read_candidate,
};
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, Point3, Real, Sign};
use geom_core::{GOLDEN_SECTION, SizedPass, one_member};

use crate::Escalation;
use crate::body::Body;
use crate::chain_parity::{ChainSideUnread, Side};
use crate::contain::{ContainDecision, ContainError, CurvedPlacement, FaceContainment};
use crate::entity::FaceKey;
use crate::pcurves::PIECE_VISITS;
use crate::spline_trim::{ChartBands, ChartCells, Patch, Rect, Trim, bezier_cells};
use crate::validate::decide_reported;
// What this arm's rows read of the trim beside what the arm itself does.
#[cfg(test)]
use crate::spline_trim::{Piece, bezier_pieces};

geom_core::decisions! {
    /// Whether a point is on a spline face's carrier.
    pub enum SplineRegionRead {
        /// The point is on the carrier.
        Carrier,
        /// Where a point lies to the face: in its trim, on its carrier and
        /// outside the trim, or off the carrier ([`read`]).
        Face,
        /// A cell of the chart lies past a ball ([`none_within`]).
        Ball,
    }
}

/// How many times a kept cell is quartered at most. It stands
/// behind the band's own floor ([`Patch::extent`]): it is met first only
/// where a cell's bracket does not narrow, or a chart is some `2⁴⁸` half
/// bands across. Either stop, and [`CELL_VISITS`], leaves the reading
/// unsettled with no word of which: its callers hold one `None` for a
/// reading that stopped on no decision in band.
// work-bound: unsettled — two faces on one carrier that are not shown apart are glued as if they met (`one_carrier::stand`); every other reader refuses (work/scalar/a-reached-cap-picks-whether-two-faces-are-glued-and-how-a-rest-is-recorded)
const CELL_DEPTH: usize = 48;

/// The kept cells one reading may visit ([`Caps`]).
// work-bound: unsettled — as `CELL_DEPTH`: two faces not shown apart are glued; every other reader refuses (work/scalar/a-reached-cap-picks-whether-two-faces-are-glued-and-how-a-rest-is-recorded)
const CELL_VISITS: usize = 1 << 13;

/// The work one reading may do before it stands unsettled: bounds on
/// the work, not on the geometry.
#[derive(Clone, Copy, Debug)]
struct Caps {
    /// The kept cells the carrier walk may visit.
    cells: usize,
    /// The pieces one query's trim reading may visit.
    pieces: usize,
}

impl Caps {
    /// The caps every caller reads at.
    const READ: Self = Self {
        cells: CELL_VISITS,
        pieces: PIECE_VISITS,
    };
}

/// **The spline arm of [`crate::contain::curved_face_placement`]** (module
/// docs): the point `q`, already off every boundary edge, against `face`,
/// a face whose carrier is a spline chart.
///
/// # Errors
///
/// [`ContainError::Escalated`] where the reading stopped on an in-band
/// decision; an unsettled reading with no such decision is
/// `Trim(None)`, the curved door's remainder.
///
/// An `In` placement comes with the in-trim foot it was decided at.
pub(super) fn spline_face_placement<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T::Value>,
    band: Band,
) -> Result<(CurvedPlacement, Option<Foot>), ContainError> {
    // Reached on a face the caller read as a spline chart (the curved
    // door) or a finished body's (the boolean's slit).
    let linked = body.proven_face(face).expect_described();
    let Some(chart) = linked.spline_chart() else {
        unreachable!("the spline arm is reached on a spline chart")
    };
    Ok(match read(body, face, chart, q, band) {
        Reading::OffCarrier => (CurvedPlacement::OffCarrier, None),
        Reading::In(foot) => (CurvedPlacement::Trim(Some(FaceContainment::In)), Some(foot)),
        Reading::Out => (CurvedPlacement::Trim(Some(FaceContainment::Out)), None),
        Reading::Unsettled(None) => (CurvedPlacement::Trim(None), None),
        Reading::Unsettled(Some(diag)) => {
            // The carrier rows are the carrier decision's; the trim's and
            // the arm's have no decision of the door's to name.
            let decision = (diag.predicate == SplineRegionRead::Carrier.erased())
                .then_some(ContainDecision::Carrier);
            return Err(ContainError::Escalated {
                decision,
                escalation: Escalation::Margin,
                diag,
            });
        }
    })
}

/// **Where a place of a spline face's chart lies against its trim**
/// ([`spline_chart_placement`]): what the chart alone says, and no more. What to make of
/// a place it gives no side is each caller's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ChartSide {
    /// Inside the trim, decided clear of it.
    In,
    /// Outside it, decided clear of it.
    Out,
    /// Not decided clear of the trim: the decision in band. The chart meters
    /// the gap by its slowest speed over a window about the place, so the
    /// place may stand off the trim in space by many times the band.
    Near(Indeterminate),
    /// No side, and no decision to name: the trim is not read, or the place is
    /// on it, where no halving parts the two.
    Unread,
}

/// **A place `(u, v)` of a spline face's chart, against the face's trim**,
/// placed by the trim alone ([`Trim::place`]), so it is read on the sheet it
/// lies on. A point read in space, as [`spline_face_placement`] reads one, is
/// in where any sheet within the band of it is, and the place's own sheet may
/// be outside the trim where another passing within the band is inside it.
///
/// `bands` says what the chart is decided at and how far off the trim the
/// place must lie ([`ChartBands`]).
pub(super) fn spline_chart_placement<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    (u, v): (f64, f64),
    bands: ChartBands,
) -> ChartSide {
    // Reached on a finished body's spline face: a boolean operand's, or one
    // the clearance engine places a station of (`cell_region`).
    let linked = body.proven_face(face).expect_described();
    let Some(chart) = linked.spline_chart() else {
        unreachable!("the spline arm is reached on a spline chart")
    };
    let Some(cells) = ChartCells::of(linked, chart) else {
        return ChartSide::Unread;
    };
    if let ChartCells::Every(_) = cells {
        geom::surfaces::screw::screw_took_general_route(linked, "a chart point against a face");
    }
    let cells = cells.for_trim();
    let Some(trim) = Trim::of(body, face, chart, cells, PIECE_VISITS, bands.chart) else {
        return ChartSide::Unread;
    };
    match trim.place_at(cells, Rect::point(u, v), bands) {
        Side::In => ChartSide::In,
        Side::Out => ChartSide::Out,
        Side::Near(ChainSideUnread::Stopped(_)) => ChartSide::Unread,
        Side::Near(ChainSideUnread::InBand(diag)) => ChartSide::Near(diag),
    }
}

/// A chart's Bézier cells and a face's trim over them.
type CellsAndTrim<V> = (Vec<Patch<V>>, Trim<V>);

/// **What of a spline face's chart lies off the face**, read box by box for
/// a walk over the chart ([`geom_brep::curve_face::spline_face::OffTheFace`]).
/// The trim is read once, where a first box is asked about.
pub(super) struct OffTheTrim<'b, T: Decide> {
    body: &'b Body<T>,
    face: FaceKey,
    chart: &'b NurbsSurface<T>,
    band: Band,
    read: OnceCell<Option<CellsAndTrim<T::Value>>>,
    /// The boxes read in band, which their halves replace.
    pending: RefCell<OpenRuns>,
}

impl<'b, T: Decide> OffTheTrim<'b, T> {
    /// `face`'s, on its `chart`.
    pub(super) fn of(
        body: &'b Body<T>,
        face: FaceKey,
        chart: &'b NurbsSurface<T>,
        band: Band,
    ) -> Self {
        Self {
            body,
            face,
            chart,
            band,
            read: OnceCell::new(),
            pending: RefCell::default(),
        }
    }

    /// Whether the whole chart box `[u, v]` is decided `Out` of the trim
    /// ([`Trim::place`]): every piece of every loop is clear of it past the
    /// band, in metres along the surface, in each copy a period apart, and
    /// it lies outside. So one that holds any of the boundary, a whole hole
    /// say, is not off. `false` where the trim is not read.
    pub(super) fn holds(&self, [u, v]: [(f64, f64); 2]) -> bool {
        let read = self.read.get_or_init(|| {
            let cells = bezier_cells(&self.chart.value_view())?;
            let trim = Trim::of(
                self.body,
                self.face,
                self.chart,
                &cells,
                PIECE_VISITS,
                self.band,
            )?;
            Some((cells, trim))
        });
        let Some((cells, trim)) = read else {
            return false;
        };
        let side = self.pending.borrow_mut().hold_on(
            || trim.place(cells, Rect { u, v }, self.band),
            |side| match side {
                Side::Near(why) => why.in_band(),
                Side::In | Side::Out => None,
            },
        );
        matches!(side, Side::Out)
    }

    /// The walk answered, so whatever box was read in band was settled by
    /// its halves. Without this the readings in band stand, beside the
    /// walk's refusal.
    pub(super) fn answered(self) {
        self.pending
            .into_inner()
            .passed("the walk answered, so the halves of each box settled it");
    }
}

/// **A foot in a spline face's trim**: its chart point, and the margin
/// its distance from the query was decided within the band at, the
/// decision that puts the query on the face.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Foot {
    /// The foot's chart point.
    pub(crate) uv: (f64, f64),
    /// The query's distance from the foot, decided Zero.
    pub(crate) margin: MarginDiag,
}

/// What [`read`] found (module docs).
#[derive(Clone, Debug)]
pub(crate) enum Reading {
    /// No point of the carrier is within the band of the point.
    OffCarrier,
    /// A foot within the band lies in the trim.
    In(Foot),
    /// A foot lies within the band, and every point of the carrier near
    /// the point lies outside the trim.
    Out,
    /// Neither, with the in-band decision the walk stopped on, if any.
    Unsettled(Option<Indeterminate>),
}

/// **The reading of `q` against `face` on its spline `chart`** (module
/// docs).
pub(crate) fn read<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    chart: &NurbsSurface<T>,
    q: Point3<T::Value>,
    band: Band,
) -> Reading {
    read_capped(body, face, chart, q, band, Caps::READ)
}

/// **The farthest `off` puts a point inside a spline face, its edges
/// aside.** The points are, in each Bézier cell of its chart, cut to the
/// window the trim lies in, a grid of one more point a side than the
/// chart's degree; each counts where the trim places it `In`, so past the
/// band from every edge. The cells are asked in turn, and no further once a
/// point stands past `band` on its value: one is enough to say the face
/// leaves what `off` measures from. `None` where no point is placed so, or
/// the trim is not read ([`Trim::of`]).
///
/// The degrees set the grid: over one cell, a polynomial of the chart's own
/// degrees that is zero at every point of it is zero. So a whole cell's
/// points miss how it parts from another patch on its basis only where the
/// two agree. That is a reason to look there, and not a claim that a reader
/// makes: points that all lie on another surface do not show the face to.
pub(crate) fn farthest_inside<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
    off: impl Fn(Point3<T>) -> T,
) -> Option<T> {
    let chart = body.proven_face(face).expect_described().spline_chart()?;
    let cells = bezier_cells(&chart.value_view())?;
    let trim = Trim::of(body, face, chart, &cells, PIECE_VISITS, band)?;
    let window = trim.window();
    let mut far: Option<T> = None;
    for cell in &cells {
        let Some(Rect { u, v }) = cell.rect.overlap(window) else {
            continue;
        };
        let mut grid: Vec<((f64, f64), T)> = grid_over(cell, (u, v))
            .map(|at| (at, off(chart.eval(grid_place(at.0), grid_place(at.1)))))
            .collect();
        // The farthest first, so the trim is asked of no more points than
        // it takes to find one inside.
        grid.sort_by(|(_, a), (_, b)| b.value_channel().total_cmp(&a.value_channel()));
        let inside = grid
            .into_iter()
            .find(|&((u, v), _)| matches!(trim.place(&cells, Rect::point(u, v), band), Side::In));
        if let Some((_, here)) = inside {
            far = Some(far.map_or(here, |far| far.max(here)));
            if here.value_channel() > band.escalate() {
                break;
            }
        }
    }
    far
}

/// The chart points tried over the part `[u, v]` of a cell: a grid of one
/// more point a side than the chart's degree, none on the part's own edge.
fn grid_over<T: Decide>(
    cell: &Patch<T>,
    (u, v): ((f64, f64), (f64, f64)),
) -> impl Iterator<Item = (f64, f64)> + use<T> {
    let (nu, nv) = (cell.pu + 2, cell.pv + 2);
    let at = |(lo, hi): (f64, f64), i: usize, n: usize| lo + (hi - lo) * (i as f64 / n as f64);
    (1..nu).flat_map(move |i| (1..nv).map(move |j| (at(u, i, nu), at(v, j, nv))))
}

/// **A point of a spline face inside its trim**: the first of the grid
/// [`farthest_inside`] asks that the trim places `In`, so past the band from
/// every edge along the chart, evaluated on the chart. Beside it, whether a
/// point tried ahead of it was left undecided. `None` where the trim itself
/// is not read ([`Trim::of`]).
pub(crate) fn point_inside<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Option<(Option<Point3<T>>, bool)> {
    let Some(chart) = body.proven_face(face).expect_described().spline_chart() else {
        unreachable!("the spline arm is reached on a spline chart")
    };
    let cells = bezier_cells(&chart.value_view())?;
    let trim = Trim::of(body, face, chart, &cells, PIECE_VISITS, band)?;
    let window = trim.window();
    let mut open = false;
    for cell in &cells {
        let Some(Rect { u, v }) = cell.rect.overlap(window) else {
            continue;
        };
        for (u, v) in grid_over(cell, (u, v)) {
            match trim.place(&cells, Rect::point(u, v), band) {
                Side::In => {
                    return Some((Some(chart.eval(grid_place(u), grid_place(v))), open));
                }
                Side::Out => {}
                Side::Near(_) => open = true,
            }
        }
    }
    Some((None, open))
}

/// A coordinate of a chart grid ([`grid_over`]), a place it chose, at the
/// chart's scalar.
fn grid_place<T: Decide>(x: f64) -> T {
    T::from_place(x)
}

/// The first in-band decision a walk stops on is the one it reports.
fn keep(pending: &mut Option<Indeterminate>, diag: Option<Indeterminate>) {
    if pending.is_none() {
        *pending = diag;
    }
}

/// What a reading says on the record: `Positive` in the trim, `Negative` on the
/// carrier and outside the trim, `Zero` off the carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placed {
    In,
    Out,
    OffCarrier,
}

impl Answer for Placed {
    fn says(self) -> Says {
        let sign = match self {
            Self::In => Sign::Positive,
            Self::Out => Sign::Negative,
            Self::OffCarrier => Sign::Zero,
        };
        sign.says()
    }

    fn carries(self) -> bool {
        self == Self::In
    }
}

/// **`reading` as one question**: on the record its answer, and what it left
/// standing beside it (module docs, "What the reading leaves on the record"),
/// or the one escalation of a reading that is unsettled.
fn asked(reading: impl FnOnce() -> Reading) -> Reading {
    let read = ask(
        SplineRegionRead::Face,
        || match reading() {
            Reading::In(Foot { uv, margin }) => Ok(Answered::with(Placed::In, (uv, margin))),
            Reading::Out => Ok(Answered::bare(Placed::Out)),
            Reading::OffCarrier => Ok(Answered::bare(Placed::OffCarrier)),
            Reading::Unsettled(why) => Err(why),
        },
        |why| why.map_or(AttemptEnd::Unread, AttemptEnd::Undecided),
    );
    match read {
        Ok(Answered { answer, value }) => match (answer, value) {
            (Placed::In, Some((uv, margin))) => Reading::In(Foot { uv, margin }),
            (Placed::In, None) => unreachable!("a point in the trim is there by a foot"),
            (Placed::Out, _) => Reading::Out,
            (Placed::OffCarrier, _) => Reading::OffCarrier,
        },
        Err(why) => Reading::Unsettled(why),
    }
}

/// The feet that a box went past on no margin, where a member may hand one on.
const FEET_PASSED: SearchSite = SearchSite::new(
    "spline_region_feet_passed",
    "the feet that a point's reading on a spline face went past, which a member may stop at",
);

/// **What a walk went past undecided**, off the record until its reading is
/// known (module docs, "What the reading leaves on the record").
#[derive(Default)]
struct Tried {
    /// What only a refusal rests on.
    search: Wanting,
    /// What a member may decide, and hand on another foot for.
    feet: Wanting,
    /// Whether a member may find a foot where the box looked no farther, with
    /// no reading to say so.
    unread: bool,
}

/// Says that a member may stop at a foot which the box went past.
pub(crate) fn leaves_a_foot() {
    read_candidate(FEET_PASSED, [0, 0], || (CandidateRead::Unread, ()));
}

/// **Whether `surface` is a screw's wall on which every member of a box guesses
/// a foot near `q`, and the box cannot** (module docs, "What the reading leaves on
/// the record"): the wall's rows by `q`'s height are told from points alone.
pub(crate) fn members_guess<T: Decide>(
    surface: &geom::Surface<T>,
    q: Point3<T::Value>,
    band: Band,
) -> bool {
    !one_member::<T::Value>()
        && surface.screw().is_some()
        && screw_rows_near(surface, (q, <T::Value as Real>::zero()), band).is_none()
}

impl Tried {
    /// Notes a foot that was not handed on, and what reading it `left`:
    /// `passed` where every member goes past it too.
    fn foot<T: Decide>(&mut self, left: Wanting, passed: bool) {
        if passed || one_member::<T>() {
            self.search = self.search.then(left);
        } else {
            self.unread |= left == Wanting::default();
            self.feet = self.feet.then(left);
        }
    }

    /// Leaves on the record what `reading` rests on, and hands it back. A refusal
    /// is final only where all that was left is: where a narrower box may decide
    /// another of the readings, the one that it names says so too.
    ///
    /// By hand, and not by `k_stats::ask_of_several`: that keeps the escalations of
    /// what it asks, and a foot passed on no margin leaves none.
    fn settle(self, reading: Reading) -> Reading {
        match reading {
            Reading::Out | Reading::OffCarrier => {}
            Reading::In(_) => {
                self.feet.rests();
                if self.unread {
                    leaves_a_foot();
                }
            }
            Reading::Unsettled(why) => {
                let left = self.search.then(self.feet).rests();
                let open = left.is_some_and(|left| !left.terminal_sliver);
                return Reading::Unsettled(match why {
                    Some(why) if open => Some(why.a_split_may_decide()),
                    why => why,
                });
            }
        }
        reading
    }
}

/// [`read`] under `caps`.
fn read_capped<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    chart: &NurbsSurface<T>,
    q: Point3<T::Value>,
    band: Band,
    caps: Caps,
) -> Reading {
    asked(|| read_by_cells(body, face, chart, q, band, caps))
}

/// [`read_capped`], whose readings [`asked`] takes off the record.
fn read_by_cells<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    chart: &NurbsSurface<T>,
    q: Point3<T::Value>,
    band: Band,
    caps: Caps,
) -> Reading {
    let on_chart = chart.value_view();
    let Ok(surface) = body.proven_face(face).surface() else {
        return Reading::Unsettled(None);
    };
    let nought = <T::Value as Real>::zero();
    let Some(held) = ChartCells::of(surface, chart) else {
        return Reading::Unsettled(None);
    };
    // A point is near a screw's wall at the rows of its own height alone.
    let near = match held {
        ChartCells::Uncut => screw_rows_near(surface, (q, nought), band),
        ChartCells::Every(_) => None,
    };
    if near.is_none() {
        geom::surfaces::screw::screw_took_general_route(surface, "a point against a face");
    }
    let Some(cells) = held.about(surface, (q, nought), band) else {
        return Reading::Unsettled(None);
    };
    if cells.is_empty() {
        return Reading::OffCarrier;
    }
    let trimming = held.for_trim();
    let Some(trim) = Trim::of(body, face, chart, trimming, caps.pieces, band) else {
        return Reading::Unsettled(None);
    };
    let mut tried = Tried {
        unread: near.is_none() && members_guess(surface, q, band),
        ..Tried::default()
    };
    if let Some((lo, hi)) = near {
        let uv = nearest_on_row(&on_chart, &cells, q, geom::bracket_mid((lo, hi)));
        let off = Margin::of((on_chart.eval_at(uv.0, uv.1) - q).norm());
        let (guess, left) = Wanting::reading(
            "a guess that is no foot leaves the walk to find one, which does not start from it",
            || decide_reported(SplineRegionRead::Carrier, off, band),
        );
        // A guess is made of the values read, so a member guesses another place.
        tried.foot::<T::Value>(left, false);
        if let Ok(geom_core::Decided {
            sign: Sign::Zero,
            margin,
            ..
        }) = guess
        {
            match trim.place(trimming, Rect::point(uv.0, uv.1), band) {
                // A foot in the trim is the answer, however it was found.
                Side::In => return Reading::In(Foot { uv, margin }),
                // On the trim's edge every foot is as near to it as this
                // one is, to the band, and the walk would read them all.
                Side::Near(why) => return Reading::Unsettled(why.in_band()),
                Side::Out => {}
            }
        }
    }
    carrier_walk(&on_chart, &cells, q, band, caps, tried, |rect| {
        trim.place(trimming, rect, band)
    })
}

/// **A guess at the point of the chart's row `v` nearest `q`**: the
/// nearest of some samples of each of `cells`, and then a golden section
/// about it. A guess may be anywhere, so its reader decides what it is.
fn nearest_on_row<T: Decide<Value = T>>(
    chart: &NurbsSurface<T>,
    cells: &[Patch<T>],
    q: Point3<T>,
    v: f64,
) -> (f64, f64) {
    // A piece of a section, of degree 5 at most, is not nearest twice
    // within an eighth of its span but where it is about as near.
    // work-bound: unspendable — every sample is read, and where the guess starts turns on how many
    const SAMPLES: u32 = 8;
    // `GOLDEN_SECTION^48` of a sample's step is under 1e-10 of it.
    // work-bound: unspendable — every step is made, and how near the guess comes turns on how many
    const STEPS: u32 = 48;
    let (v0, v1) = chart.knot_values_v().domain();
    let v = v.clamp(v0.value_channel(), v1.value_channel());
    let off = |u: f64| (chart.eval_at(u, v) - q).norm_squared().value_channel();
    let (mut lo, mut hi, mut least) = (0.0, 0.0, f64::INFINITY);
    for cell in cells {
        let (u0, u1) = cell.rect.u;
        let step = (u1 - u0) / f64::from(SAMPLES);
        for i in 0..SAMPLES {
            let u = u0 + step * (f64::from(i) + 0.5);
            let d = off(u);
            if d < least {
                (lo, hi, least) = ((u - step).max(u0), (u + step).min(u1), d);
            }
        }
    }
    for _ in 0..STEPS {
        let (a, b) = (
            hi - (hi - lo) * GOLDEN_SECTION,
            lo + (hi - lo) * GOLDEN_SECTION,
        );
        if off(a) < off(b) {
            hi = b;
        } else {
            lo = a;
        }
    }
    (geom::bracket_mid((lo, hi)), v)
}

/// **The carrier walk of [`read_capped`]** over the chart's `cells`,
/// each kept cell and foot placed in the trim by `place`: the reading,
/// every way it ends. [`read_capped`] reads exactly this with its
/// [`Trim::place`]; a row may hand it another placement.
///
/// `tried` holds what a guess ahead of it left ([`Tried`]).
fn carrier_walk<T: Decide<Value = T>>(
    chart: &NurbsSurface<T>,
    cells: &[Patch<T>],
    q: Point3<T>,
    band: Band,
    caps: Caps,
    mut tried: Tried,
    place: impl Fn(Rect) -> Side,
) -> Reading {
    let reading = walked(chart, cells, q, band, caps, &mut tried, place);
    tried.settle(reading)
}

/// [`carrier_walk`], what it left undecided held in `tried`.
///
/// **A member walks the box's cells in the box's order**, but for one that it
/// shows past the band, or outside the trim where the box did not, and those
/// hold no foot to hand on; and for the quarters of a cell that the box stops
/// at, which [`Tried::unread`] says. So of two walks that pass the same middles
/// the first foot is one.
fn walked<T: Decide<Value = T>>(
    chart: &NurbsSurface<T>,
    cells: &[Patch<T>],
    q: Point3<T>,
    band: Band,
    caps: Caps,
    tried: &mut Tried,
    place: impl Fn(Rect) -> Side,
) -> Reading {
    // Breadth first, so the shallowest foot is found before any cell
    // beside it is walked to the floor.
    let mut queue: VecDeque<(Patch<T>, Option<bool>, usize)> =
        cells.iter().map(|c| (c.clone(), None, 0)).collect();
    let (mut leaf, mut foot, mut open) = (false, false, false);
    let mut visits = 0usize;
    let mut pending: Option<Indeterminate> = None;
    while let Some((cell, known, depth)) = queue.pop_front() {
        let past = one_sided(
            SplineRegionRead::Carrier,
            cell.floor(q),
            band,
            "a proof: a cell with a foot of any member's is past the band at none, so a member that \
             drops this one drops no foot of the box's",
        );
        if past.prunes(SizedPass::Positive).is_some() {
            continue;
        }
        keep(&mut pending, past.undecided());
        tried.search.note(&past);
        visits += 1;
        if visits > caps.cells {
            return Reading::Unsettled(pending);
        }
        let extent = cell.extent();
        // A cell no wider than the band is not placed, a bound on the
        // work: its window's way out is no longer than the cell, so its
        // placement could read nothing but near. Over a box, one no wider at
        // some member is not either, as that member's walk does not place it.
        let placeable = extent > band.escalate();
        let inside = known.or_else(|| {
            if !placeable {
                return None;
            }
            let (side, open) = Wanting::reading(
                "a proof: a cell not placed is quartered, and its parts and their feet are placed",
                || place(cell.rect),
            );
            tried.search = tried.search.then(open);
            match side {
                Side::In => Some(true),
                Side::Out => Some(false),
                Side::Near(why) => {
                    keep(&mut pending, why.in_band());
                    None
                }
            }
        });
        if inside == Some(false) && foot {
            leaf = true;
            continue;
        }
        let (cu, cv) = cell.rect.centre();
        let at = chart.eval_at(cu, cv);
        let off = Margin::of((at - q).norm());
        let (middle, left) = Wanting::reading(
            "a middle in band at every member is a foot at none, and any other stays beside a foot \
             that is handed on past it",
            || decide_reported(SplineRegionRead::Carrier, off, band),
        );
        if let Err(diag) = &middle {
            // One of a cell outside the trim is outside it at every member.
            let passed = inside == Some(false) || diag.erased().terminal_sliver;
            tried.foot::<T>(left, passed);
        }
        match middle {
            Ok(geom_core::Decided {
                sign: Sign::Zero,
                margin,
                ..
            }) => {
                foot = true;
                let placed = inside.or_else(|| {
                    let (side, left) = Wanting::reading(
                        "a foot whose place in the trim is not read stays beside one handed on \
                         past it",
                        || place(Rect::point(cu, cv)),
                    );
                    match side {
                        Side::In => Some(true),
                        Side::Out => None,
                        Side::Near(why) => {
                            keep(&mut pending, why.in_band());
                            tried.foot::<T>(left, false);
                            None
                        }
                    }
                });
                if placed == Some(true) {
                    return Reading::In(Foot {
                        uv: (cu, cv),
                        margin,
                    });
                }
                if inside == Some(false) {
                    leaf = true;
                    continue;
                }
            }
            Ok(_) => {}
            Err(diag) => keep(&mut pending, Some(diag.erased())),
        }
        if depth == CELL_DEPTH || extent.is_nan() || extent <= band.zero() * 0.5 {
            leaf = true;
            if inside != Some(false) {
                open = true;
                // The box stops at the least size that a member's cell can have.
                tried.foot::<T>(Wanting::default(), false);
            }
            continue;
        }
        let ((a, b), (c, d)) = cell.quartered();
        queue.extend([a, b, c, d].map(|child| (child, inside, depth + 1)));
    }
    match (foot, leaf, open) {
        (false, false, _) => Reading::OffCarrier,
        (true, _, false) => Reading::Out,
        _ => Reading::Unsettled(pending),
    }
}

/// The cells [`none_within`] may visit before it proves nothing.
// work-bound: cap — nothing is proved: a point in a solid refuses as `RegionRayExhausted`, and a ray is left to another ray, each of which that answers agrees
const BALL_VISITS: usize = 1 << 10;

/// **Whether a spline face holds no point within `r` of `c`, nor within
/// the band past it**: every one of its chart's `cells`, quartered as far
/// as it takes, is shown past that ball ([`Patch::floor`]) or lies
/// wholly outside the face's `trim`.
///
/// `true` is a proof and `false` is none. A cell neither shows is
/// quartered to half the ball's radius and no further, so what the
/// walk costs goes by the ball and not by the band. Over a box it is
/// quartered to where some member's walk may stop ([`Patch::extent`]), at
/// the ball's largest radius. One left there, or
/// the visits spent, is `false`. The carrier is not placed: whether `c`
/// is on it is no question about the face. A caller refuses on `false`,
/// so what the cells were quartered for want of is on the record then
/// ([`Wanting`]); under `true` the ball's readings leave nothing.
pub(crate) fn none_within<T: Decide<Value = T>>(
    cells: &[Patch<T>],
    trim: &Trim<T>,
    (c, r): (Point3<T>, T),
    band: Band,
) -> bool {
    // The ball's largest radius at any member, whose walk stops first: where
    // the walk stops, and no part of a reading.
    let most = r.structure_ends().map_or(f64::NAN, geom_core::Ends::hi);
    let least = (most + band.escalate()) / 2.0;
    let mut open: Vec<Patch<T>> = cells.to_vec();
    let mut visits = 0;
    let mut wanting = Wanting::default();
    while let Some(cell) = open.pop() {
        visits += 1;
        if visits > BALL_VISITS {
            wanting.rests();
            return false;
        }
        let past = one_sided(
            SplineRegionRead::Ball,
            Margin::of(cell.floor(c).value() - r),
            band,
            "a proof: a member's cell past the ball has every part past it, and a refusal rests on \
             what was not shown",
        );
        if past.prunes(SizedPass::Positive).is_some() {
            continue;
        }
        wanting.note(&past);
        if matches!(trim.place(cells, cell.rect, band), Side::Out) {
            continue;
        }
        let extent = cell.extent();
        if extent.is_nan() || least.is_nan() || extent <= least {
            wanting.rests();
            return false;
        }
        let (lower, upper) = cell.quartered();
        open.extend([lower.0, lower.1, upper.0, upper.1]);
    }
    true
}

#[cfg(test)]
#[path = "spline_region_rows.rs"]
pub(crate) mod rows;

#[cfg(test)]
#[path = "spline_region_member_rows.rs"]
mod member_rows;
