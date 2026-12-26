//! **The runs of a line in the faces whose carriers hold it**: where a
//! line on one face's carrier, or a tangent line on two faces' carriers,
//! lies inside them.
//!
//! One reading ([`line_runs_through_faces`]) cuts the line wherever a
//! face's boundary meets it and places each run by its middle. The
//! boolean's glue door and the census read a tangent line of two faces by
//! it ([`line_through_both_faces`]), and the census a line edge lying in
//! a curved face ([`line_runs_in_face`]). What bounds each run of a touch
//! is read off the same cuts ([`touch_ends`]). A face that leaves a point of
//! the line unread says why ([`FaceUnread`]), and each caller turns that
//! into its own refusal.

// census-origin: crates/topo/src/boolean/mod.rs (the tangent line's runs, which
// the glue door and the census both read)

use geom_brep::curve_face::{Located, OnBoundary};
use geom_brep::curve_pair::{Hit, SpanEnd};
use geom_core::{Band, Margin, Point3, Sign};

use crate::body::Body;
use crate::contain::FaceContainment;
use crate::entity::{EntityId, FaceKey};
use crate::face_boundary::FaceBoundary;
use crate::validate::decide;

/// **A station's placement, read** ([`line_runs_through_faces`]):
/// in, out, or on the face's boundary; a curved trim with no verdict is
/// [`FaceUnread::Trim`], the door's refusal its own. A station read
/// definitely off a curved face's carrier (a planar face's placement
/// never says so) breaks the read's premise ([`FaceUnread::Fault`]).
///
/// # Errors
///
/// Why the face left the station unread.
pub(crate) fn station_place(
    read: Result<crate::contain::CurvedPlacement, crate::contain::ContainError>,
) -> Result<FaceContainment, FaceUnread> {
    match read {
        Ok(crate::contain::CurvedPlacement::Trim(Some(at))) => Ok(at),
        Ok(crate::contain::CurvedPlacement::OffCarrier) => {
            Err(FaceUnread::Fault(STATION_OFF_CARRIER))
        }
        Ok(crate::contain::CurvedPlacement::Trim(None)) => Err(FaceUnread::Trim),
        Err(e) => Err(FaceUnread::Placement(e)),
    }
}

/// [`FaceUnread::Fault`]'s invariant where a station of the locus reads
/// off a face's carrier.
pub(crate) const STATION_OFF_CARRIER: &str = "a station of a tangent locus is off a face's carrier";

/// [`FaceUnread::Fault`]'s invariant where a face's boundary holds an edge
/// with no certified curve: the op's operand gate and tier 2 at rest
/// (`NoCarrierAtRest`) admit none.
pub(crate) const UNCERTIFIED_BOUNDARY: &str = "a face's boundary holds an edge with no certified \
     curve, which the operand gate and tier 2 (`NoCarrierAtRest`) refuse";

/// Why one face left a point of a tangent line unread
/// ([`line_through_both_faces`]).
pub(crate) enum FaceUnread {
    /// A curved trim the chart door gives no verdict for.
    Trim,
    /// The placement's own refusal.
    Placement(crate::contain::ContainError),
    /// The boundary pass's refusal of the locus against the face's
    /// boundary ([`boundary_cuts`]): over a member's window, or over the
    /// whole face where the pass faults, its meetings, so the runs, are
    /// unknown.
    Boundary(geom_brep::curve_face::BoundaryRefusal),
    /// A premise of the caller's broken, the kernel's invariant it names
    /// ([`UNCERTIFIED_BOUNDARY`], [`STATION_OFF_CARRIER`]), which each
    /// mapper raises as its invariant.
    Fault(&'static str),
}

/// **Whether a tangent line runs through two faces' interiors**
/// ([`line_runs_through_faces`], the one reading): some run of it
/// over `overlap` lies strictly inside both faces.
///
/// # Errors
///
/// As [`line_runs_through_faces`] where no run answers.
pub(crate) fn line_through_both_faces<T: geom_brep::ScalarLanes, E>(
    faces: [(&Body<T>, FaceKey); 2],
    locus: &geom::Curve3<T>,
    overlap: (T, T),
    band: Band,
    unread: impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<bool, Vec<E>> {
    line_runs_through_faces(faces, locus, overlap, (band, false), unread)
        .map(|runs| runs.iter().any(|r| r.interior))
}

/// **The runs of a line on one face's carrier that lie strictly inside
/// the face**, over `span`: [`line_runs_through_faces`] of the one face,
/// so an edge lying in a face is cut and placed by the reading a tangent
/// line is.
///
/// # Errors
///
/// As [`line_runs_through_faces`].
pub(crate) fn line_runs_in_face<T: geom_brep::ScalarLanes, E>(
    (body, face): (&Body<T>, FaceKey),
    line: &geom::Curve3<T>,
    span: (T, T),
    (band, all): (Band, bool),
    unread: impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<Vec<(T, T)>, Vec<E>> {
    let runs = line_runs_through_faces([(body, face)], line, span, (band, all), unread)?;
    Ok(runs
        .into_iter()
        .filter(|run| run.interior)
        .map(|run| run.span)
        .collect())
}

/// **Where a tangent line runs through two faces' interiors**, or a line
/// on one face's carrier through that face's ([`line_runs_in_face`]): the
/// runs of it over `overlap`, between the cuts where any of the faces'
/// boundaries meets it, that lie strictly inside every one, each read at
/// its middle; the locus a touch along the line is read over. The
/// locus is a tangent line of the pair, on both faces' carriers to
/// within the band: the op's touch verified within ε, a given pair's
/// line its deciding operation's, the rest pair's derived line. So each
/// station is held on them in band ([`crate::held::Held::in_band`]) and
/// placed with no on-plane decision ([`crate::contain::placement_on_carrier`]);
/// a station read definitely off a curved face's carrier breaks that
/// premise ([`station_place`], [`FaceUnread::Fault`]). The
/// one reading the op's glue door (`boolean::locus_through_both_faces`) and
/// the census's face–face confirm (`census::confirm_face_pair`) make
/// of it.
///
/// The overlap is cut wherever either face's boundary meets the locus
/// ([`boundary_cuts`]), so no boundary crosses the open run between two
/// cuts and one station, its middle, answers for each run. A station
/// both faces read in answers `true` whatever the cuts. A member of a
/// face's boundary the pass cannot read is undecided over a window of
/// the locus, whose ends are cuts; there, and over the whole locus where
/// the face's cuts are unknown, that face's out settles no run: a run
/// only it reads out leaves the line unread, and its refusal is pushed.
/// A run inside the zero band is one cut met twice and is not read; a
/// run in band is read, and may hold.
///
/// Each station is read by both faces, as `census::in_both`
/// reads a point: either face deciding it out settles it (a face whose
/// cuts are known), both in answers `true`. A station neither decides
/// out but one leaves unread is held, and only where no station answers
/// are the first held station's refusals returned, so a run in band of
/// one face's boundary does not stop the line answering at the next.
///
/// `unread(i, why, held)` pushes face `i`'s refusal, at a station or of
/// its boundary. With `all`, every run must be read: a run left unread
/// refuses even where another answers, as a touch's ends read off the
/// runs need (`boolean::touch_reach_of`); without it, one run inside both faces
/// answers ([`line_through_both_faces`]).
///
/// # Errors
///
/// Where no run answers inside both faces, or with `all` where any run is
/// left unread: the boundary refusals of the faces whose cuts are unknown
/// and of the first window of each face that held a run only it read out,
/// where there was such a run; else the first held station's refusals.
pub(crate) fn line_runs_through_faces<T: geom_brep::ScalarLanes, E, const N: usize>(
    faces: [(&Body<T>, FaceKey); N],
    locus: &geom::Curve3<T>,
    overlap: (T, T),
    (band, all): (Band, bool),
    unread: impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<Vec<LineRun<T>>, Vec<E>> {
    let read = read_runs(faces, locus, overlap, (band, all), unread)?;
    let answered = !all && read.runs.iter().any(|run| run.interior);
    match read.unread.into_iter().next() {
        Some((_, why)) if !answered => Err(why),
        _ => Ok(read.runs),
    }
}

/// The runs of a locus as [`read_runs`] reads them.
struct RunsRead<'b, T: geom_core::Real, E, const N: usize> {
    /// Those that lie in every face, inside or along a boundary.
    runs: Vec<LineRun<T>>,
    /// Those whose middle no face decides out and one leaves unread, each
    /// with the refusals there.
    unread: Vec<((T, T), Vec<E>)>,
    /// Each face's boundary against the locus, or why its cuts are unknown.
    met: [Result<Met<'b, T>, FaceUnread>; N],
}

/// [`line_runs_through_faces`]' one body.
fn read_runs<'b, T: geom_brep::ScalarLanes, E, const N: usize>(
    faces: [(&'b Body<T>, FaceKey); N],
    locus: &geom::Curve3<T>,
    overlap: (T, T),
    (band, all): (Band, bool),
    unread: impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<RunsRead<'b, T, E, N>, Vec<E>> {
    let place = |i: usize, p, held: &mut Vec<E>| {
        let (body, face) = faces[i];
        let station = crate::held::Held::in_band(p);
        let read =
            crate::contain::placement_on_carrier(body, face, station, band).map(|(at, ..)| at);
        match station_place(read) {
            Ok(at) => Some(at),
            Err(why) => {
                unread(i, why, held);
                None
            }
        }
    };
    let inside = |at: Option<FaceContainment>| at.map(|at| at == FaceContainment::In);
    let holds = |at: Option<FaceContainment>| {
        matches!(
            at,
            Some(FaceContainment::In | FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_))
        )
    };
    // Each face's located boundary pass, or why its cuts are unknown.
    let read = faces.map(|(body, face)| boundary_cuts(body, face, locus, overlap, band));
    let mut cuts: Vec<T> = [overlap.0, overlap.1]
        .into_iter()
        .chain(
            read.iter()
                .flat_map(|r| r.as_ref().map(|met| met.located.cuts()).unwrap_or_default()),
        )
        .filter(|t| !t.is_poison())
        .map(|t| t.max(overlap.0).min(overlap.1))
        .collect();
    sort(&mut cuts);
    let swept = geom_brep::curve_pair::Span::new(locus, overlap);
    // The first of face `i`'s undecided windows the run reaches into.
    let undecided_over = |i: usize, run: &[T]| {
        read[i]
            .as_ref()
            .ok()
            .and_then(|met| met.located.undecided_over(&swept, (run[0], run[1]), band))
            .map(|u| u.why)
    };
    // A face's out at a station settles the run only where its cuts are
    // known over it: no boundary of it crosses the run.
    let settles = |i: usize, at: Option<bool>, run: &[T]| {
        at == Some(false) && read[i].is_ok() && undecided_over(i, run).is_none()
    };
    let mut held = Vec::new();
    let mut runs: Vec<LineRun<T>> = Vec::new();
    // With `all`, a run held by one face on its boundary whose other
    // face's placement does not read.
    let mut unknown = false;
    let mut open: Vec<(usize, geom_brep::curve_face::BoundaryRefusal)> = Vec::new();
    let mut open_unknown = false;
    for run in cuts.windows(2) {
        // A run inside the zero band is one cut met twice.
        if matches!(
            cuts_apart(&swept, (run[0], run[1]), band),
            Ok(Sign::Zero | Sign::Negative)
        ) {
            continue;
        }
        let p = locus.eval(geom::mid_param(run[0], run[1]));
        let mut station = Vec::new();
        let mut at = Vec::with_capacity(N);
        let mut settled = false;
        while at.len() < N && !settled {
            let i = at.len();
            at.push(place(i, p, &mut station));
            settled = settles(i, inside(at[i]), run);
        }
        if settled {
            // Faces holding the run along a boundary: whether every other
            // holds it too.
            if all && at.iter().all(|&at| holds(at)) {
                let rest: Vec<_> = (at.len()..N)
                    .map(|i| place(i, p, &mut Vec::new()))
                    .collect();
                if rest.iter().all(|&at| holds(at)) {
                    runs.push(LineRun {
                        span: (run[0], run[1]),
                        interior: false,
                    });
                } else if rest.iter().any(Option::is_none) {
                    unknown = true;
                }
            }
            continue;
        }
        if at.iter().all(|&at| inside(at) == Some(true)) {
            runs.push(LineRun {
                span: (run[0], run[1]),
                interior: true,
            });
        } else if at.iter().any(|&at| inside(at) == Some(false)) {
            for i in (0..N).filter(|&i| inside(at[i]) == Some(false)) {
                if read[i].is_err() {
                    open_unknown = true;
                } else if let Some(why) = undecided_over(i, run)
                    && !open.iter().any(|&(f, _)| f == i)
                {
                    open.push((i, why));
                }
            }
        } else {
            held.push(((run[0], run[1]), station));
        }
    }
    if !all && runs.iter().any(|r| r.interior) {
        return Ok(RunsRead {
            runs,
            unread: held,
            met: read,
        });
    }
    if open_unknown || !open.is_empty() || unknown {
        let mut why = Vec::new();
        for (i, face_read) in read.into_iter().enumerate() {
            if let Err(u) = face_read {
                unread(i, u, &mut why);
            }
        }
        for (i, refusal) in open {
            unread(i, FaceUnread::Boundary(refusal), &mut why);
        }
        return Err(why);
    }
    Ok(RunsRead {
        runs,
        unread: held,
        met: read,
    })
}

/// `params` in order, by compare and exchange: `min` and `max` order any
/// scalar.
fn sort<T: geom_core::Real>(params: &mut [T]) {
    for i in 0..params.len() {
        for j in (i + 1)..params.len() {
            let (lo, hi) = (params[i].min(params[j]), params[i].max(params[j]));
            params[i] = lo;
            params[j] = hi;
        }
    }
}

/// How far apart two cuts of the locus `swept` lie, metred at its greatest
/// speed: the length between them is no more than what is read, so cuts read
/// `Zero` are one. A line and a circle run at one speed, so there it is the
/// length itself, and cuts read `Positive` are two.
fn cuts_apart<T: geom::StoresFoot>(
    swept: &geom_brep::curve_pair::Span<'_, T>,
    (from, to): (T, T),
    band: Band,
) -> Result<Sign, geom_core::Indeterminate> {
    decide(
        crate::boolean::BooleanSiteRead::TangentLineRun,
        Margin::metered_sup(to - from, swept.speed_sup()),
        band,
    )
    .map_err(geom_core::decision::Escalation::erased)
}

/// **One end of a run of a touch** ([`touch_ends`]).
pub(crate) struct RunEnd<T: geom_core::Real> {
    /// Where the run ends.
    pub(crate) point: Point3<T>,
    /// The cells of each face there: of its boundary, or the face itself
    /// where no boundary of it is there. A seam of the face, both of whose
    /// sides are the face, stands beside it.
    pub(crate) cells: [Vec<EndCell<T>>; 2],
    /// Where only a run that is unread stands beside it, that run's place in
    /// [`TouchEnds::unread`]: an end if the run is inside both faces.
    pub(crate) unread: Option<usize>,
}

/// The ends of a touch ([`touch_ends`]).
pub(crate) struct TouchEnds<T: geom_core::Real, E> {
    pub(crate) ends: Vec<RunEnd<T>>,
    /// The refusals at the middle of each run that is unread.
    pub(crate) unread: Vec<Vec<E>>,
}

/// A cell at an end of a run ([`RunEnd`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct EndCell<T> {
    pub(crate) cell: EntityId,
    /// The end's parameter on the edge's course
    /// ([`crate::straight_edge::carrier_read`]), where the cell is an edge
    /// the locus meets inside its span.
    pub(crate) on_edge: Option<T>,
}

/// **The ends of the touch of two faces along `locus`** (C3): each bound of
/// each run of it inside both faces ([`line_runs_through_faces`]), with the
/// cells of each face there. A run whose middle is unread, a web or a slot
/// too thin for it to stand clear of the sides, may be inside both, and its
/// bounds are handed on as that ([`RunEnd::unread`]). A bound where only a face's own
/// seam crosses is no end, nor is where a closed locus starts (`closed`), so
/// a touch round a whole circle has none. Two runs that meet at a bound have
/// one end there.
///
/// A cell is at a bound where the length of the locus between the two is
/// within the zero band ([`cuts_apart`]), and one whose place is in band is
/// refused ([`end_at`]).
///
/// `overlap` is what the two faces' extents share, so a boundary that ends
/// the touch may meet the locus at its very end or in band of it, which the
/// boundary pass does not decide. A line is then read a little past it
/// ([`past_extents`]), at one end or both, where the two may be told apart. A
/// boundary that leaves the end at a shallow angle is decided only by the
/// reading that stops there. Each reading is of a stretch that holds every
/// end of the touch and is sound alone, so the first that reads answers.
///
/// # Errors
///
/// Where a face's boundary is unread, or a member of it over a run, read alone
/// too ([`cells_alone`]), which may end there; where a cell's place is in band of an end ([`end_at`]).
/// All of `overlap` itself, where no stretch past it reads either.
pub(crate) fn touch_ends<T: geom_brep::ScalarLanes, E>(
    faces: [(&Body<T>, FaceKey); 2],
    (locus, overlap, closed): (&geom::Curve3<T>, (T, T), bool),
    band: Band,
    unread: impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<TouchEnds<T, E>, Vec<E>> {
    let read = |over| ends_over(faces, (locus, over, closed), band, &unread);
    read(overlap).or_else(|why| {
        let (lo, hi) = past_extents(overlap, band);
        let past = [(lo, hi), (lo, overlap.1), (overlap.0, hi)];
        let mut past = past.into_iter().filter(|_| !closed);
        if crate::te_probe::mutant(11) {
            return Err(why);
        }
        let r = past.find_map(|over| read(over).ok()).ok_or(why);
        if r.is_ok() {
            crate::te_probe::note(|l| l.wide += 1);
        }
        r
    })
}

/// [`touch_ends`] read over the stretch `over` of the locus.
fn ends_over<T: geom_brep::ScalarLanes, E>(
    faces: [(&Body<T>, FaceKey); 2],
    (locus, over, closed): (&geom::Curve3<T>, (T, T), bool),
    band: Band,
    unread: &impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<TouchEnds<T, E>, Vec<E>> {
    let read = read_runs(faces, locus, over, (band, true), unread)?;
    let inside = read.runs.iter().filter(|run| run.interior);
    let inside: Vec<_> = inside.map(|run| run.span).collect();
    let (perhaps, held): (Vec<_>, Vec<_>) = read.unread.into_iter().unzip();
    let spans = || inside.iter().chain(&perhaps).copied();
    let swept = geom_brep::curve_pair::Span::new(locus, over);
    let mut along = Vec::with_capacity(2);
    for (i, (read, (body, face))) in read.met.into_iter().zip(faces).enumerate() {
        let cells = read.and_then(|met| {
            let mut cells: Vec<_> = met.cells(over, closed).collect();
            for run in spans() {
                if let Some(window) = met.located.undecided_over(&swept, run, band) {
                    let alone = (!closed)
                        .then(|| cells_alone((body, face), locus, run, band))
                        .flatten();
                    if alone.is_some() {
                        crate::te_probe::note(|l| l.alone += 1);
                    }
                    cells.extend(alone.ok_or(FaceUnread::Boundary(window.why))?);
                }
            }
            Ok(cells)
        });
        match cells {
            Ok(cells) => along.push(
                cells
                    .into_iter()
                    .map(|(at, cell)| (at, cell, is_seam_of(body, cell.cell, face)))
                    .collect::<Vec<_>>(),
            ),
            Err(why) => {
                let mut held = Vec::new();
                unread(i, why, &mut held);
                return Err(held);
            }
        }
    }
    let one = |t, at| matches!(cuts_apart(&swept, (t, at), band), Ok(Sign::Zero));
    let mut at: Vec<T> = spans().flat_map(|(lo, hi)| [lo, hi]).collect();
    sort(&mut at);
    let mut bounds: Vec<T> = Vec::new();
    for t in at {
        if !bounds.last().is_some_and(|&last| one(t, last)) {
            bounds.push(t);
        }
    }
    // A closed locus starts where it ends: the two are one place.
    if let [first, .., last] = bounds[..]
        && closed
        && one(first, over.0)
        && one(last, over.1)
    {
        bounds.pop();
    }
    let turns = |t| closed && (one(t, over.0) || one(t, over.1));
    let [x, y] = &along[..] else {
        unreachable!("each of the two faces was read")
    };
    let mut ends = Vec::with_capacity(bounds.len());
    for t in bounds {
        let at = |at| cuts_apart(&swept, (t, at), band);
        let point = locus.eval(t);
        match end_at(point, faces.map(|(_, f)| f), [x, y], at, turns(t)) {
            Ok(Some(mut end)) => {
                let bounds = |&(lo, hi): &(T, T)| one(t, lo) || one(t, hi);
                if !inside.iter().any(bounds) {
                    end.unread = perhaps.iter().position(bounds);
                }
                ends.push(end);
            }
            Ok(None) => {}
            Err((i, diag)) => {
                let why = geom_brep::curve_face::BoundaryRefusal::Escalated(diag);
                let mut held = Vec::new();
                unread(i, FaceUnread::Boundary(why), &mut held);
                return Err(held);
            }
        }
    }
    Ok(TouchEnds { ends, unread: held })
}

/// **The cells of `face`'s boundary along `run`, a run of a line, read with
/// no more of the line than that** ([`past_extents`]), each with its place.
/// What a whole boundary leaves undecided is a stretch as long as the edge
/// that does ([`geom_brep::curve_pair::Span::window_near`]), though the place
/// in doubt may be far along it, where the run is not.
///
/// `None` where the face's boundary is undecided over the run here too, and
/// where it meets the run between its bounds.
fn cells_alone<T: geom_brep::ScalarLanes>(
    (body, face): (&Body<T>, FaceKey),
    locus: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
) -> Option<Vec<(T, EndCell<T>)>> {
    let over = past_extents(run, band);
    let met = boundary_cuts(body, face, locus, over, band).ok()?;
    let swept = geom_brep::curve_pair::Span::new(locus, over);
    if met.located.undecided_over(&swept, run, band).is_some() {
        return None;
    }
    let cells: Vec<_> = met.cells(over, false).collect();
    // At or before the run's start, or at or past its end.
    let past = |from, to| {
        matches!(
            cuts_apart(&swept, (from, to), band),
            Ok(Sign::Zero | Sign::Negative)
        )
    };
    let between = |at| !past(run.0, at) && !past(at, run.1);
    (!cells.iter().any(|&(at, _)| between(at))).then_some(cells)
}

/// `overlap`, a stretch of a line, widened either way past anything in band
/// of its ends: by four times [`crate::tangent_line::witness_pad`], so the
/// middle of what is added stands clear of the band too.
fn past_extents<T: geom_core::Real>(overlap: (T, T), band: Band) -> (T, T) {
    let past = crate::tangent_line::witness_pad::<T>(band) * T::from_f64(4.0);
    (overlap.0 - past, overlap.1 + past)
}

/// **The end at `point`**, from each face's cells `along` the locus, each
/// with its place and whether it is a seam of its own face. `apart` reads how
/// far a place is from the end, and `turns` is whether a closed locus starts
/// there. `None` where nothing ends there.
///
/// # Errors
///
/// The face, by index, a cell of which has its place in band of the end: it
/// may stand there.
fn end_at<T: geom_core::Real>(
    point: Point3<T>,
    faces: [FaceKey; 2],
    along: [&Vec<(T, EndCell<T>, bool)>; 2],
    apart: impl Fn(T) -> Result<Sign, geom_core::Indeterminate>,
    turns: bool,
) -> Result<Option<RunEnd<T>>, (usize, geom_core::Indeterminate)> {
    let mut cells = [Vec::new(), Vec::new()];
    let (mut seam_there, mut edge_there) = (false, false);
    for (i, there) in cells.iter_mut().enumerate() {
        let mut seams: Vec<EndCell<T>> = Vec::new();
        for &(at, cell, seam) in along[i] {
            if crate::te_probe::mutant(5) && apart(at).is_err() {
                continue;
            }
            if apart(at).map_err(|diag| (i, diag))? != Sign::Zero {
                continue;
            }
            let list = if seam { &mut seams } else { &mut *there };
            if list.iter().all(|c| c.cell != cell.cell) {
                list.push(cell);
            }
        }
        seam_there |= !seams.is_empty();
        edge_there |= !there.is_empty();
        if there.is_empty() {
            there.push(EndCell {
                cell: EntityId::Face(faces[i]),
                on_edge: None,
            });
            there.extend(seams);
        }
    }
    let ends = edge_there || !(turns || seam_there);
    Ok(ends.then_some(RunEnd {
        point,
        cells,
        unread: None,
    }))
}

/// Whether `cell` is an edge both of whose sides are `face`.
fn is_seam_of<T: geom_core::Real>(body: &Body<T>, cell: EntityId, face: FaceKey) -> bool {
    let EntityId::Edge(edge) = cell else {
        return false;
    };
    crate::readback::edge_sides(body, edge).is_ok_and(|sides| sides.faces() == (face, face))
}

/// A face's boundary read against a locus ([`boundary_cuts`]).
pub(crate) struct Met<'b, T: geom_core::Real> {
    boundary: FaceBoundary<'b, T>,
    located: Located<T>,
}

impl<T: geom_core::Decide> Met<'_, T> {
    /// Each meeting's place along the locus, read over `span`, and the
    /// boundary's cell there. Of a `closed` locus, one at its start is at
    /// both ends of `span`.
    pub(crate) fn cells(
        &self,
        span: (T, T),
        closed: bool,
    ) -> impl Iterator<Item = (T, EndCell<T>)> + '_ {
        self.located.meetings().iter().flat_map(move |m| {
            let at = match m.on_span {
                Hit::On { t, .. } => [Some(t), None],
                Hit::End(_) if closed => [Some(span.0), Some(span.1)],
                Hit::End(SpanEnd::Start) => [Some(span.0), None],
                Hit::End(SpanEnd::Stop) => [Some(span.1), None],
            };
            let edges = &self.boundary.edges;
            let vertex = |v| (EntityId::Vertex(v), None);
            let (cell, on_edge) = match m.on_boundary {
                OnBoundary::Vertex(i) => vertex(edges[i].start.0),
                OnBoundary::Lone(i) => vertex(self.boundary.lone[i].0),
                OnBoundary::Edge(i, Hit::On { t, .. }) => (EntityId::Edge(edges[i].key), Some(t)),
                OnBoundary::Edge(i, Hit::End(end)) => vertex(match end {
                    SpanEnd::Start => edges[i].ends[0],
                    SpanEnd::Stop => edges[i].ends[1],
                }),
            };
            let cell = EndCell { cell, on_edge };
            at.into_iter().flatten().map(move |at| (at, cell))
        })
    }
}

/// **A run of a tangent line both faces hold** ([`line_runs_through_faces`]):
/// its span, and whether it lies in both faces' interiors (otherwise along
/// a boundary of one or both).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LineRun<T> {
    /// The run's span along the line.
    pub(crate) span: (T, T),
    /// Whether the run lies strictly inside both faces.
    pub(crate) interior: bool,
}

/// **Where `face`'s boundary meets `locus` over `span`**: the parameter
/// of every meeting the located boundary pass reads
/// ([`crate::face_boundary::FaceBoundary::located`], each boundary vertex and
/// edge read against the span through the curve-pair table), and the
/// two ends of the window each member it could not read is undecided
/// over ([`geom_brep::curve_pair::Span::window_near`]). A run the locus
/// shares with a boundary edge ends at a boundary vertex or at the
/// span's end, each a cut already.
///
/// # Errors
///
/// [`FaceUnread::Boundary`] where a member's reading faults, and as a
/// fault where `face` does not resolve; [`FaceUnread::Fault`]
/// ([`UNCERTIFIED_BOUNDARY`]) where a boundary edge holds no certified
/// curve.
///
/// # Panics
///
/// As [`crate::face_boundary::face_boundary`]'s, where a record past
/// `face` does not resolve.
pub(crate) fn boundary_cuts<'b, T: geom::StoresFoot>(
    body: &'b Body<T>,
    face: FaceKey,
    locus: &geom::Curve3<T>,
    span: (T, T),
    band: Band,
) -> Result<Met<'b, T>, FaceUnread> {
    use geom_brep::curve_face::BoundaryRefusal;
    let boundary = crate::face_boundary::face_boundary(body, face)
        .map_err(|e| {
            // A face the caller read its placement on that the walk
            // cannot resolve: a kernel fault, as the walk names it.
            FaceUnread::Boundary(BoundaryRefusal::Met(
                geom_brep::curve_pair::MeetKind::Fault { what: e.what() },
            ))
        })?
        .ok_or(FaceUnread::Fault(UNCERTIFIED_BOUNDARY))?;
    let swept = geom_brep::curve_pair::Span::new(locus, span);
    let located = boundary.located(&swept, band);
    match located.fault() {
        Some(fault) => Err(FaceUnread::Boundary(fault)),
        None => Ok(Met { boundary, located }),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod rows {
    use geom::{Curve3, NurbsCurve3};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// **A locus that stops at its middle leaves an unread corner
    /// unread**: the curve `(s³, s²)` in a brick's top plane stops at its
    /// cusp, outside the face, and passes the face's one near corner in
    /// the band's gap at `s = -1/2`. The face holds none of it that was
    /// read, and the corner is refused rather than settled by the
    /// middle's out. Red where a run's gap to a window is metred at the
    /// middle's speed, which is zero.
    #[test]
    fn a_locus_stopping_at_its_middle_refuses_past_a_corner_in_band() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let net = [
            (-1.0, 1.0),
            (1.0, -1.0 / 3.0),
            (-1.0, -1.0 / 3.0),
            (1.0, 1.0),
        ]
        .map(|(x, y)| Point3::new(x, y, 0.0));
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let cusp = Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(knots, net.to_vec(), vec![1.0; 4]).unwrap(),
        ));
        let corner = cusp.eval(0.25) + Vec3::new(-1.0, -0.75, 0.0) * (3.0 * tol.eps() / 1.25);
        let body = crate::test_support::brick((-1.0, corner.x), (-1.0, corner.y), (-1.0, 0.0), tol);
        let top = crate::test_support::face_facing(&body, 1.0);
        let read = super::line_runs_in_face(
            (&body, top),
            &cusp,
            (0.0, 1.0),
            (band, false),
            |_, why, out: &mut Vec<bool>| out.push(matches!(why, super::FaceUnread::Boundary(_))),
        );
        assert_eq!(read, Err(vec![true]), "refused on its boundary");
    }

    /// **Where a closed locus starts is no end**, though nothing of either
    /// face is there: a circle round the middle of a drum's wall, which has
    /// no ruling in its boundary. Read as a locus that does not close, it
    /// ends twice, with only the faces there.
    ///
    /// Mutant: the start of a closed locus read as an end, red.
    #[test]
    fn a_circle_round_a_seamless_wall_has_no_end() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let body = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 2.0, tol);
        let wall = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
            .unwrap();
        let start = Point3::new(-1.0, 0.0, 1.0);
        let stated = crate::test_support_fixtures::unit_circle_from(start).carrier;
        let geom::Curve3::Circle(foot) = (*stated).clone() else {
            unreachable!("a circle")
        };
        let turn = foot.period().length();
        let round = Curve3::Circle(foot);
        for (closed, ends) in [(true, 0), (false, 2)] {
            let faces = [(&body, wall); 2];
            let read = super::touch_ends(
                faces,
                (&round, (0.0, turn), closed),
                band,
                |_, _, out: &mut Vec<()>| out.push(()),
            );
            assert_eq!(
                read.map(|read| read.ends.len()),
                Ok(ends),
                "closed: {closed}"
            );
        }
    }

    /// The ends of the touch of two faces along `y = 0`, or for each refusal
    /// whether it is of a face's boundary.
    type Ends = Result<super::TouchEnds<f64, bool>, Vec<bool>>;

    /// The tops of two plates `z < 0`, read along `y = 0` over `over`: by
    /// [`super::touch_ends`], and by [`super::ends_over`] that stretch alone.
    fn ends_on(outlines: [&[(f64, f64)]; 2], over: (f64, f64)) -> [Ends; 2] {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let plates =
            outlines.map(|o| crate::test_support_fixtures::prism_z::<f64>(o, -1.0, 0.0, tol));
        let line = Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: geom_core::UnitVec3::exact_x(),
        });
        let faces = [0, 1].map(|i| (&plates[i].body, plates[i].top_face));
        let unread = |_, why, out: &mut Vec<bool>| {
            out.push(matches!(why, super::FaceUnread::Boundary(_)));
        };
        let locus = (&line, over, false);
        [
            super::touch_ends(faces, locus, band, unread),
            super::ends_over(faces, locus, band, &unread),
        ]
    }

    /// A square past the line's stretch on every side.
    const WIDE: [(f64, f64); 4] = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];

    /// **Every piece of a touch has its ends**: a notch through the line
    /// leaves two pieces of it.
    #[test]
    fn a_touch_in_two_pieces_ends_four_times() {
        let notched = [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (0.25, 1.0),
            (0.25, -0.5),
            (-0.25, -0.5),
            (-0.25, 1.0),
            (-1.0, 1.0),
        ];
        let [ends, _] = ends_on([&notched, &WIDE], (-1.0, 1.0));
        let read = ends.unwrap();
        assert!(read.unread.is_empty());
        let at: Vec<f64> = read.ends.iter().map(|end| end.point.x).collect();
        assert_eq!(at, [-1.0, -0.25, 0.25, 1.0]);
    }

    /// **A boundary left undecided beside a stretch may end it**: the line
    /// leaves a plate by a side that stands steep to it, in band of where the
    /// plate's extent stops at the side's corner. Read as far as the corner,
    /// that side is undecided along a stretch whose middle is well inside the
    /// plate, and the reading refuses. Read past the corner, the side ends
    /// the touch.
    ///
    /// Mutants, each red: what the boundary leaves undecided over a run
    /// passed by; the line read no further than the faces' extents.
    #[test]
    fn a_side_steep_to_the_line_ends_a_touch_only_read_past_its_corner() {
        let tip = 20.0 * Tol::witness().eps();
        let pointed = [
            (-1.0, -0.5),
            (0.1, -0.5),
            (0.2, -tip),
            (0.1, 0.5),
            (-1.0, 0.5),
        ];
        let [ends, short] = ends_on([&pointed, &WIDE], (-1.0, 0.2));
        assert_eq!(short.map(|read| read.ends.len()), Err(vec![true]));
        assert_eq!(ends.unwrap().ends.len(), 2);
    }

    /// **A side left undecided over a stretch outside a face may bring the
    /// line back into it**: past a notch, the plate comes to a corner just
    /// under the line's end, and holds the last few eps of the line there. The
    /// corner's side leans back over the notch, so it is undecided over a
    /// stretch whose middle is well outside the plate, and that middle does not
    /// answer for it.
    ///
    /// Mutant: a run left unread passed by where another is inside, red.
    #[test]
    fn a_side_undecided_along_a_notch_refuses() {
        let tip = 20.0 * Tol::witness().eps();
        let notched = [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-0.2, 1.0),
            (0.2, -tip),
            (0.3, -0.5),
            (-0.5, -0.5),
            (-0.5, 1.0),
            (-1.0, 1.0),
        ];
        let [_, short] = ends_on([&notched, &WIDE], (-1.0, 0.2));
        assert_eq!(short.map(|read| read.ends.len()), Err(vec![true]));
    }

    /// **What an edge leaves undecided far from a run does not leave the run's
    /// ends undecided**: a side falls towards the line all along the touch, and
    /// ends in band of it past where the other plate has stopped.
    ///
    /// Mutant: the run not read alone, red.
    #[test]
    fn a_side_in_band_of_the_line_past_a_touch_leaves_its_ends_read() {
        let tip = 5.0 * Tol::witness().eps();
        let falling = [(-1.0, -1.0), (1.0, -1.0), (1.0, tip), (-1.0, 0.5)];
        let notched = [
            (-2.0, -1.0),
            (2.0, -1.0),
            (2.0, 1.0),
            (1.5, 1.0),
            (1.5, -0.5),
            (0.0, -0.5),
            (0.0, 1.0),
            (-2.0, 1.0),
        ];
        let [ends, _] = ends_on([&falling, &notched], (-1.0, 1.0));
        let at: Vec<f64> = ends.unwrap().ends.iter().map(|end| end.point.x).collect();
        assert_eq!(at, [-1.0, 0.0]);
    }

    /// **A web too thin to be read has its ends all the same**, each handed
    /// on with the run that is unread: two holes leave 15 eps of a plate
    /// between them, whose middle is in band of both.
    ///
    /// Mutant: a run whose middle is unread left out, red.
    #[test]
    fn a_web_too_thin_to_read_hands_on_its_ends_as_unread() {
        let web = 15.0 * Tol::witness().eps();
        let holed = [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (web + 0.5, 1.0),
            (web + 0.5, -0.5),
            (web, -0.5),
            (web, 1.0),
            (0.0, 1.0),
            (0.0, -0.5),
            (-0.5, -0.5),
            (-0.5, 1.0),
            (-1.0, 1.0),
        ];
        let [read, _] = ends_on([&holed, &WIDE], (-1.0, 1.0));
        let read = read.unwrap();
        assert_eq!(read.unread.len(), 1);
        let unread: Vec<_> = read.ends.iter().map(|end| end.unread).collect();
        assert_eq!(unread, [None, None, Some(0), Some(0), None, None]);
        let want = [-1.0, -0.5, 0.0, web, web + 0.5, 1.0];
        for (end, want) in read.ends.iter().zip(want) {
            assert!((end.point.x - want).abs() < 0.1 * web, "{:?}", end.point);
        }
    }

    /// **A cell whose place is in band of an end is refused there**, whichever
    /// face it is of, and one past the band is not there.
    ///
    /// Mutant: an in-band cell read as elsewhere, red.
    #[test]
    fn a_cell_in_band_of_an_end_is_refused() {
        let eps = Tol::witness().eps();
        let band = Band::linear(Tol::witness()).unwrap();
        let read = |off: [f64; 2]| {
            let cells = off.map(|at| {
                let cell = crate::EntityId::Edge(crate::EdgeKey::default());
                vec![(
                    at,
                    super::EndCell {
                        cell,
                        on_edge: None,
                    },
                    false,
                )]
            });
            let line = Curve3::Line(geom::Line {
                origin: Point3::origin(),
                dir: geom_core::UnitVec3::exact_x(),
            });
            let swept = geom_brep::curve_pair::Span::new(&line, (0.0, 1.0));
            let apart = |at: f64| super::cuts_apart(&swept, (0.0, at), band);
            let faces = [crate::FaceKey::default(); 2];
            let along = [&cells[0], &cells[1]];
            super::end_at(Point3::origin(), faces, along, apart, false)
                .map(|end| end.is_some())
                .map_err(|(face, _)| face)
        };
        assert_eq!(read([0.0, 0.9 * eps]), Ok(true));
        assert_eq!(read([0.0, 20.0 * eps]), Ok(true));
        assert_eq!(read([0.0, 5.0 * eps]), Err(1));
        assert_eq!(read([-5.0 * eps, 0.0]), Err(0));
    }
}
