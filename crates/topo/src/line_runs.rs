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
#[derive(Clone)]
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
    read_runs(faces, locus, overlap, (band, all), unread).map(|(runs, _)| runs)
}

/// The runs [`line_runs_through_faces`] answers, beside each face's
/// boundary against the locus, or why its cuts are unknown.
type RunsRead<'b, T, const N: usize> = (Vec<LineRun<T>>, [Result<Met<'b, T>, FaceUnread>; N]);

/// [`line_runs_through_faces`]' one body.
fn read_runs<'b, T: geom_brep::ScalarLanes, E, const N: usize>(
    faces: [(&'b Body<T>, FaceKey); N],
    locus: &geom::Curve3<T>,
    overlap: (T, T),
    (band, all): (Band, bool),
    unread: impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<RunsRead<'b, T, N>, Vec<E>> {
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
    // A compare-exchange sort: `min`/`max` order any scalar.
    for i in 0..cuts.len() {
        for j in (i + 1)..cuts.len() {
            let (lo, hi) = (cuts[i].min(cuts[j]), cuts[i].max(cuts[j]));
            cuts[i] = lo;
            cuts[j] = hi;
        }
    }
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
    let mut held = None;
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
            held.get_or_insert(station);
        }
    }
    let interior = runs.iter().any(|r| r.interior);
    if interior && !all {
        return Ok((runs, read));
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
    match held {
        Some(why) if all || !interior => Err(why),
        _ => Ok((runs, read)),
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
    /// What stands there of each face.
    pub(crate) cells: [CellsAt<T>; 2],
    /// Whether the run ends here whatever the band's reads are: `false` where
    /// all that is decided here is a seam, or where a closed locus starts.
    pub(crate) is_end: bool,
    /// The face, by index, and the decision on the first of its cells whose
    /// place against this point is in band.
    pub(crate) in_band: Option<(usize, FaceUnread)>,
}

/// **The cells of one face at an end of a run** ([`RunEnd`]): of its
/// boundary, or the face itself where no boundary of it is there. A seam of
/// the face, both of whose sides are the face, stands beside it.
pub(crate) struct CellsAt<T> {
    /// Each list of cells that could be the one there: one, but where the
    /// face has none decided here and the place of some is in band.
    pub(crate) readings: Vec<Vec<EndCell<T>>>,
    /// Every cell that is there or whose place is in band.
    pub(crate) any: Vec<EndCell<T>>,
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
/// each run of it inside both faces ([`line_runs_through_faces`], every run
/// read), with the cells of each face there. A bound where only a face's own
/// seam crosses is no end, nor is where a closed locus starts (`closed`), so
/// a touch round a whole circle has none. Two runs that meet at a bound have
/// one end there.
///
/// A cell is at a bound where the length of the locus between the two is
/// within the zero band ([`cuts_apart`]). One whose place is in band is
/// handed on as perhaps there ([`CellsAt`]), for the caller to refuse where
/// its answer turns on it.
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
/// As [`line_runs_through_faces`] with every run asked for. Also where a
/// member of a face's boundary is unread over a run, which may end there.
/// Both of `overlap` itself, where no stretch past it reads either.
pub(crate) fn touch_ends<T: geom_brep::ScalarLanes, E>(
    faces: [(&Body<T>, FaceKey); 2],
    (locus, overlap, closed): (&geom::Curve3<T>, (T, T), bool),
    band: Band,
    unread: impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<Vec<RunEnd<T>>, Vec<E>> {
    let read = |over| ends_over(faces, (locus, over, closed), band, &unread);
    read(overlap).or_else(|why| {
        let (lo, hi) = past_extents(overlap, band);
        let past = [(lo, hi), (lo, overlap.1), (overlap.0, hi)];
        let mut past = past.into_iter().filter(|_| !closed);
        past.find_map(|over| read(over).ok()).ok_or(why)
    })
}

/// [`touch_ends`] read over the stretch `over` of the locus.
fn ends_over<T: geom_brep::ScalarLanes, E>(
    faces: [(&Body<T>, FaceKey); 2],
    (locus, over, closed): (&geom::Curve3<T>, (T, T), bool),
    band: Band,
    unread: &impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<Vec<RunEnd<T>>, Vec<E>> {
    let (runs, read) = read_runs(faces, locus, over, (band, true), unread)?;
    let runs: Vec<_> = runs.iter().filter(|run| run.interior).collect();
    let swept = geom_brep::curve_pair::Span::new(locus, over);
    let mut along = Vec::with_capacity(2);
    for (i, (read, (body, face))) in read.into_iter().zip(faces).enumerate() {
        let reaches = |met: &Met<'_, T>| {
            runs.iter()
                .find_map(|run| met.located.undecided_over(&swept, run.span, band))
                .map(|u| FaceUnread::Boundary(u.why))
        };
        let read = read.and_then(|met| reaches(&met).map_or(Ok(met), Err));
        match read {
            Ok(met) => along.push(
                met.cells(over, closed)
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
    let mut bounds: Vec<T> = Vec::new();
    for t in runs.iter().flat_map(|run| [run.span.0, run.span.1]) {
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
    Ok(bounds
        .into_iter()
        .filter_map(|t| {
            let at = |at| cuts_apart(&swept, (t, at), band);
            let [x, y] = &along[..] else {
                unreachable!("each of the two faces was read")
            };
            end_at(locus.eval(t), faces.map(|(_, f)| f), [x, y], at, turns(t))
        })
        .collect())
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
fn end_at<T: geom_core::Real>(
    point: Point3<T>,
    faces: [FaceKey; 2],
    along: [&Vec<(T, EndCell<T>, bool)>; 2],
    apart: impl Fn(T) -> Result<Sign, geom_core::Indeterminate>,
    turns: bool,
) -> Option<RunEnd<T>> {
    let mut in_band = None;
    let mut seam_there = false;
    let mut edge_there = false;
    let mut perhaps_there = false;
    let cells = [0, 1].map(|i| {
        let (mut there, mut perhaps) = (Vec::new(), Vec::new());
        let (mut seams, mut perhaps_seams) = (Vec::new(), Vec::new());
        for &(at, cell, seam) in along[i] {
            let list = match apart(at) {
                Ok(Sign::Zero) if seam => &mut seams,
                Ok(Sign::Zero) => &mut there,
                Ok(Sign::Positive | Sign::Negative) => continue,
                Err(diag) => {
                    in_band.get_or_insert((
                        i,
                        FaceUnread::Boundary(geom_brep::curve_face::BoundaryRefusal::Escalated(
                            diag,
                        )),
                    ));
                    if seam {
                        &mut perhaps_seams
                    } else {
                        &mut perhaps
                    }
                }
            };
            if list.iter().all(|c: &EndCell<T>| c.cell != cell.cell) {
                list.push(cell);
            }
        }
        seam_there |= !seams.is_empty();
        edge_there |= !there.is_empty();
        perhaps_there |= !perhaps.is_empty();
        let readings = if there.is_empty() {
            let bare = EndCell {
                cell: EntityId::Face(faces[i]),
                on_edge: None,
            };
            let bare = core::iter::once(bare).chain(seams.iter().copied());
            core::iter::once(bare.collect())
                .chain(perhaps.iter().map(|&cell| vec![cell]))
                .collect()
        } else {
            vec![there]
        };
        let mut any = readings.concat();
        any.extend(perhaps);
        any.extend(perhaps_seams);
        CellsAt { readings, any }
    });
    let is_end = edge_there || !(turns || seam_there);
    (is_end || perhaps_there).then_some(RunEnd {
        point,
        cells,
        is_end,
        in_band,
    })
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
            assert_eq!(read.map(|ends| ends.len()), Ok(ends), "closed: {closed}");
        }
    }

    /// The ends of the touch of two faces along `y = 0`, or for each refusal
    /// whether it is of a face's boundary.
    type Ends = Result<Vec<super::RunEnd<f64>>, Vec<bool>>;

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
    ///
    /// Mutant: the runs read as far as the first inside both, red.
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
        let ends = ends.expect("read");
        let at: Vec<f64> = ends.iter().map(|end| end.point.x).collect();
        assert_eq!(at, [-1.0, -0.25, 0.25, 1.0]);
        assert!(ends.iter().all(|end| end.is_end && end.in_band.is_none()));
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
        assert_eq!(short.map(|ends| ends.len()), Err(vec![true]));
        let ends = ends.expect("read past the corner");
        assert_eq!(ends.len(), 2);
        assert!(ends.iter().all(|end| end.is_end && end.in_band.is_none()));
    }

    /// **A cell in band of an end is one that may stand there.** The band
    /// takes three cuts as one, each in the zero band of the next: the two
    /// sides of a slot in one plate, and past it the side of the other, which
    /// is in band of the first.
    ///
    /// Mutant: an in-band cell read as elsewhere, red.
    #[test]
    fn a_boundary_in_band_of_an_end_may_stand_there() {
        let step = 0.9 * Tol::witness().eps();
        let slotted = [
            (-2.0, -2.0),
            (2.0, -2.0),
            (2.0, 2.0),
            // The slot's sides meet a tenth below the line, `step` apart on
            // it, and are clear of the band by the plate's side.
            (1.0 + 21.0 * step, 2.0),
            (1.0, -0.1),
            (1.0, 2.0),
            (-2.0, 2.0),
        ];
        let by = 1.0 + 2.0 * step;
        let square = [(-1.0, -1.0), (by, -1.0), (by, 1.0), (-1.0, 1.0)];
        let [ends, _] = ends_on([&slotted, &square], (-1.0, by));
        let ends = ends.expect("read");
        let [start, last] = &ends[..] else {
            panic!("{} ends", ends.len())
        };
        assert!(start.is_end && start.in_band.is_none());
        assert!(last.is_end && last.in_band.is_some());
        assert_eq!(last.cells[0].readings.len(), 1);
        assert_eq!(last.cells[1].readings.len(), 2);
    }
}
