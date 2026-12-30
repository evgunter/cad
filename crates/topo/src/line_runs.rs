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

use geom_brep::curve_face::{Located, OnBoundary, UnreadMember};
use geom_brep::curve_pair::{Hit, SpanEnd};
use geom_core::{Band, Decide, Margin, Point3, Sign};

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

impl FaceUnread {
    /// [`Self::reading`], where it may find a member of a box inside the face.
    /// A station from the zero of the face's boundary into its gap is inside at
    /// no member: on the boundary at some and in band of it at the others. At
    /// any other question a zero goes on, and may find it inside.
    pub(crate) fn may_be_inside(self) -> Option<geom_core::Indeterminate> {
        use crate::contain::{ContainDecision, ContainError};
        let on_the_boundary = matches!(
            self,
            Self::Placement(ContainError::Escalated {
                decision: Some(ContainDecision::Loop(
                    crate::containment::LoopDecision::Boundary
                )),
                ..
            })
        );
        (self.reading()).filter(|left| !(on_the_boundary && left.edge_reach().inside()))
    }

    /// The reading in band that left the run unread: a station placed in band
    /// of the face's boundary, or the boundary pass meeting the line in band;
    /// `None` for any other. Some of the others are undecided too, and carry no
    /// reading to hand on: a trim with no verdict, a schedule of rays that ran
    /// out, and a boundary that the pass could not read.
    pub(crate) fn reading(self) -> Option<geom_core::Indeterminate> {
        use geom_brep::curve_face::BoundaryRefusal;
        use geom_brep::curve_pair::MeetKind;
        match self {
            Self::Placement(crate::contain::ContainError::Escalated { diag, .. })
            | Self::Boundary(
                BoundaryRefusal::Escalated(diag)
                | BoundaryRefusal::Met(MeetKind::Escalated(diag) | MeetKind::Touch(diag)),
            ) => Some(diag),
            _ => None,
        }
    }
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

/// **Whether `curve` over `span` keeps to `face`**: no run of it between two
/// crossings of the face's boundary is out of the face ([`run_in_face`]). The
/// runs are read over `within`, which holds `span` and which the face's surface
/// holds to the zero band: a run that goes on past `span` with no crossing is
/// one run, and may stand clear of the boundary only there, at its middle or
/// at an end of it that is no crossing. What some of the
/// boundary is undecided over may be crossed, so there only the part in `span`
/// speaks for it.
///
/// A run too short for its middle to stand clear of its ends, by the
/// escalation either way and as much again for a side at a slant, keeps to the
/// face where it is unread: no gap that short is told from the band. Where the
/// boundary itself is in band of the curve all along a run, a middle that is in
/// the face answers.
///
/// # Errors
///
/// Why a longer run was left unread.
pub(crate) fn keeps_to_face<T: geom_brep::ScalarLanes>(
    (body, face): (&Body<T>, FaceKey),
    curve: &geom::Curve3<T>,
    (span, within): ((T, T), (T, T)),
    band: Band,
) -> Result<bool, FaceUnread> {
    let swept = geom_brep::curve_pair::Span::new(curve, within);
    let met = boundary_met(body, face, curve, within, band)?;
    let mut cuts = vec![within.0, within.1];
    cuts.extend(met.located.cuts());
    sort(&mut cuts);
    let short = band.escalate_width().at::<T>() * T::from_f64(3.0);
    let undecided = met.located.undecided();
    for run in cuts.windows(2).map(|run| (run[0], run[1])) {
        if stops_by(&swept, (run.1, run.0), band) || !overlaps(&swept, run, span, band) {
            continue;
        }
        let doubted = !crate::te_probe::mutant(4)
            && undecided
                .iter()
                .any(|u| overlaps(&swept, u.window, run, band));
        let read = if doubted {
            run_in_face(
                (body, face),
                curve,
                (run.0.max(span.0), run.1.min(span.1)),
                band,
            )
        } else {
            let clear =
                |at: &FaceContainment| matches!(at, FaceContainment::In | FaceContainment::Out);
            let end = |t| {
                place_in_face((body, face), curve, t, band)
                    .ok()
                    .filter(clear)
            };
            run_in_face((body, face), curve, run, band)
                .or_else(|why| [run.0, run.1].into_iter().find_map(end).ok_or(why))
        };
        match read {
            Ok(FaceContainment::Out) => return Ok(false),
            Ok(_) => {}
            Err(why) => {
                let length = (run.1 - run.0) * swept.speed_sup().get();
                let long = decide(
                    crate::BooleanSiteRead::TangentLineRun,
                    Margin::of(length - short),
                    band,
                );
                if matches!(long, Ok(Sign::Positive)) {
                    return Err(why);
                }
            }
        }
    }
    Ok(true)
}

/// **Where a run of `curve` between two cuts by `face`'s boundary stands
/// against the face**, read at its middle.
///
/// # Errors
///
/// As [`place_in_face`].
fn run_in_face<T: geom_brep::ScalarLanes>(
    (body, face): (&Body<T>, FaceKey),
    curve: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
) -> Result<FaceContainment, FaceUnread> {
    place_in_face((body, face), curve, geom::mid_param(run.0, run.1), band)
}

/// Where the point of `curve` at `t`, on `face`'s surface to the zero band,
/// stands against the face.
///
/// # Errors
///
/// Why the point was left unread.
fn place_in_face<T: geom_brep::ScalarLanes>(
    (body, face): (&Body<T>, FaceKey),
    curve: &geom::Curve3<T>,
    t: T,
    band: Band,
) -> Result<FaceContainment, FaceUnread> {
    let at = crate::held::Held::in_band(curve.eval(t));
    let at = crate::contain::placement_on_carrier(body, face, at, band);
    station_place(at.map(|(at, ..)| at))
}

/// Whether two stretches of the locus `swept` share more than a place.
fn overlaps<T: geom::StoresFoot>(
    swept: &geom_brep::curve_pair::Span<'_, T>,
    window: (T, T),
    run: (T, T),
    band: Band,
) -> bool {
    !stops_by(swept, (run.1, window.0), band) && !stops_by(swept, (window.1, run.0), band)
}

/// **Where a tangent line runs through two faces' interiors**, or a line
/// on one face's carrier through that face's ([`line_runs_in_face`]): the
/// runs of it over `overlap`, between the cuts where any of the faces'
/// boundaries meets it, that lie strictly inside every one, each read at
/// its middle; the locus a touch along the line is read over. The
/// locus is a tangent line of the pair, on both faces' carriers to
/// within the band: the op's touch verified within ε, a given pair's
/// line its deciding operation's, the rest pair's derived line. So each
/// station is settled on them ([`crate::held::Held::settled`]) and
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
/// its boundary. It is called for each run left unread beside one that
/// answers, though what it pushes is then dropped: a caller for which the
/// other run is another answer notes it there
/// (`census::wall_comes_back`). With `all`, every run must be read: a run left unread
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
    let place = |i: usize, p, held: &mut Vec<E>| {
        let (body, face) = faces[i];
        let station = crate::held::Held::settled(p);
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
                .flat_map(|r| r.as_ref().map(|l| l.cuts()).unwrap_or_default()),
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
            .and_then(|l| l.undecided_over(&swept, (run[0], run[1]), band))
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
    // Handed on before a run answers too: a caller that reads which runs there
    // are, and not that there is one, went without these.
    let mut why = Vec::new();
    if open_unknown || !open.is_empty() || unknown {
        for (i, face_read) in read.into_iter().enumerate() {
            if let Err(u) = face_read {
                unread(i, u, &mut why);
            }
        }
        for (i, refusal) in open {
            unread(i, FaceUnread::Boundary(refusal), &mut why);
        }
        if all || !interior {
            return Err(why);
        }
    }
    if interior && !all {
        return Ok(runs);
    }
    match held {
        Some(why) if all || !interior => Err(why),
        _ => Ok(runs),
    }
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
    lengths_apart(Margin::metered_sup(to - from, swept.speed_sup()), band)
}

/// Whether two places on one locus are one: decided no further apart than the
/// zero band.
pub(crate) fn one_place<T: Decide>(a: Point3<T>, b: Point3<T>, band: Band) -> bool {
    matches!(
        lengths_apart(Margin::of((a - b).norm()), band),
        Ok(Sign::Zero)
    )
}

/// How far apart two places on a touch's locus lie.
fn lengths_apart<T: Decide>(
    apart: Margin<T>,
    band: Band,
) -> Result<Sign, geom_core::Indeterminate> {
    decide(crate::BooleanSiteRead::TangentLineRun, apart, band)
        .map_err(geom_core::decision::Escalation::erased)
}

/// **One end of a run of a touch** ([`touch_ends`]): a place where the
/// boundary of one of the faces crosses the locus. What else cuts a locus, the
/// edge of a window that a boundary left undecided, a face's own seam, the
/// start of a closed one, has no cell of a boundary and is no end
/// ([`crossing_at`], the only constructor).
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
    /// The first face, by index, with a cell whose place is in band of here,
    /// which may stand here too.
    pub(crate) near: Option<(usize, geom_core::Indeterminate)>,
}

/// **A run of the locus that may be inside both faces, or in part**
/// ([`touch_ends`]).
pub(crate) struct UnreadRun<T, E> {
    /// What left it unread.
    pub(crate) held: Vec<E>,
    /// What may cross it: each member of a face's boundary that is undecided
    /// over it. Where there is none, the run is a web or a slot too thin for
    /// its middle to stand clear of the sides.
    pub(crate) doubts: Vec<Doubt<T>>,
}

/// A member of a face's boundary that is undecided over a run
/// ([`UnreadRun::doubts`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Doubt<T> {
    /// The face, by index.
    pub(crate) face: usize,
    /// The vertex, or the edge and the part of it beside the run, by its
    /// course's parameters ([`crate::straight_edge::carrier_read`]).
    pub(crate) cell: EntityId,
    pub(crate) part: Option<(T, T)>,
}

/// The ends of a touch ([`touch_ends`]).
pub(crate) struct TouchEnds<T: geom_core::Real, E> {
    pub(crate) ends: Vec<RunEnd<T>>,
    /// The runs that are unread.
    pub(crate) unread: Vec<UnreadRun<T, E>>,
    /// The runs read inside both faces.
    pub(crate) inside: Vec<(T, T)>,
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

/// What a stretch of the locus between two cuts is ([`touch_ends`]).
enum Run {
    /// Inside both faces.
    Inside,
    /// Out of one of them, or along its boundary.
    Out,
    /// It may be inside both, or in part. Its place in
    /// [`TouchEnds::unread`].
    Unread(usize),
}

/// **The ends of the touch of two faces along `locus`** (C3): each crossing of
/// the locus by a boundary of one of the faces that a run inside both stops
/// at, with the cells of each face there. A run whose middle is unread, or that
/// a boundary is undecided over, may be inside both, and its ends are handed on
/// as that ([`RunEnd::unread`]), with what may cross it ([`UnreadRun`]). A
/// place where only a face's own seam crosses is no end, nor is where a closed
/// locus starts (`closed`), so a touch round a whole circle has none. Two runs
/// that meet at a crossing have one end there.
///
/// A cell is at a crossing where the length of the locus between the two is
/// within the zero band ([`cuts_apart`]), and one whose place is in band may
/// be ([`RunEnd::near`]).
///
/// The locus is a line, or a circle that closes. `extents` is what the two
/// faces' extents share, so nothing past it is in both, and a boundary that
/// ends the touch may meet a line at its very end or in band of it, which the
/// boundary pass does not decide. So a line is read a little past it
/// ([`past_extents`]). Each face's boundary is one reading ([`along`]).
///
/// # Errors
///
/// Where a face's boundary is unread. Where a run inside both faces stops at a
/// place that no boundary crosses: [`FaceUnread::Fault`], or the cell in band
/// of there.
pub(crate) fn touch_ends<T: geom_brep::ScalarLanes, E>(
    faces: [(&Body<T>, FaceKey); 2],
    (locus, extents, closed): (&geom::Curve3<T>, (T, T), bool),
    band: Band,
    unread: impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<TouchEnds<T, E>, Vec<E>> {
    let refused = |i, why| {
        let mut held = Vec::new();
        unread(i, why, &mut held);
        held
    };
    let over = if closed {
        extents
    } else {
        past_extents(extents, band)
    };
    let swept = geom_brep::curve_pair::Span::new(locus, over);
    let read = |i: usize| along(faces[i], (locus, over, closed), band).map_err(|e| refused(i, e));
    let boundaries = [read(0)?, read(1)?];
    let mut cuts = vec![over.0, over.1];
    for boundary in &boundaries {
        cuts.extend(boundary.cells.iter().map(|&(at, ..)| at));
        cuts.extend(
            boundary
                .undecided
                .iter()
                .flat_map(|u| [u.window.0, u.window.1]),
        );
    }
    sort(&mut cuts);
    let mut runs: Vec<((T, T), Run)> = Vec::new();
    let mut held = Vec::new();
    for run in cuts.windows(2).map(|run| (run[0], run[1])) {
        // A run inside the zero band is one cut met twice.
        if !stops_by(&swept, (run.1, run.0), band) {
            let of = (locus, &swept, run);
            let read = run_between(faces, &boundaries, of, band, &unread, &mut held);
            runs.push((run, read));
        }
    }
    // The places between two runs; a closed locus starts where it ends.
    let mut between: Vec<_> = runs
        .windows(2)
        .map(|w| (w[0].0.1, [&w[0], &w[1]]))
        .collect();
    if closed && let (Some(first), Some(last)) = (runs.first(), runs.last()) {
        between.insert(0, (first.0.0, [last, first]));
    }
    let mut ends = Vec::new();
    for (t, beside) in between {
        let inside = beside.map(|(_, read)| matches!(read, Run::Inside));
        let unsure = beside.iter().find_map(|(_, read)| match read {
            Run::Unread(at) => Some(*at),
            _ => None,
        });
        if inside == [false; 2] && unsure.is_none() {
            continue;
        }
        let apart = |at| cuts_apart(&swept, (t, at), band);
        let cells = [&boundaries[0].cells, &boundaries[1].cells];
        let (end, near) = crossing_at(locus.eval(t), faces.map(|(_, f)| f), cells, apart);
        match end {
            Some(mut end) => {
                end.unread = unsure.filter(|_| inside == [false; 2]);
                end.near = near;
                ends.push(end);
            }
            None if inside != [true; 2] && unsure.is_none() => {
                let (i, why) = near.map_or(
                    (0, FaceUnread::Fault(ENDS_WHERE_NOTHING_CROSSES)),
                    |(i, diag)| {
                        let why = geom_brep::curve_face::BoundaryRefusal::Escalated(diag);
                        (i, FaceUnread::Boundary(why))
                    },
                );
                return Err(refused(i, why));
            }
            None => {}
        }
    }
    Ok(TouchEnds {
        ends,
        unread: held,
        inside: (runs.iter())
            .filter(|(_, read)| matches!(read, Run::Inside))
            .map(|&(run, _)| run)
            .collect(),
    })
}

/// [`FaceUnread::Fault`]'s invariant where a run of a touch stops at a place
/// that no boundary of either face crosses: the placement of a run's middle
/// and the boundary pass disagree.
const ENDS_WHERE_NOTHING_CROSSES: &str = "a touch of two faces stops where no boundary of either \
     face crosses it";

/// **One run of the locus between two cuts, read against each face**
/// ([`touch_ends`], [`run_in_face`]). A face that is out there settles it,
/// unless its own boundary is undecided over the run. A run that is unread is
/// pushed on `held`.
///
/// Only a face's own boundary ends its run, so each is read over its own
/// ([`own_run`]): the other's cut may leave a stretch of it too short to read.
fn run_between<T: geom_brep::ScalarLanes, E>(
    faces: [(&Body<T>, FaceKey); 2],
    boundaries: &[Along<'_, T>; 2],
    (locus, swept, run): (
        &geom::Curve3<T>,
        &geom_brep::curve_pair::Span<'_, T>,
        (T, T),
    ),
    band: Band,
    unread: &impl Fn(usize, FaceUnread, &mut Vec<E>),
    held: &mut Vec<UnreadRun<T, E>>,
) -> Run {
    let (mut why, mut doubts) = (Vec::new(), Vec::new());
    for (i, (body, face)) in faces.into_iter().enumerate() {
        // A window is as wide as what may be near the whole line; an edge no part
        // of which is near a stretch is no doubt of it.
        let over = |u: &Undecided<T>, stretch: (T, T)| {
            let beside = geom_brep::curve_pair::Span::new(locus, stretch);
            let edge = u.edge.map(|e| &boundaries[i].boundary.edges[e]);
            let part = edge.map_or(Some(None), |e| e.part_beside(&beside, band).map(Some));
            let doubt = |part| Doubt {
                face: i,
                cell: u.cell,
                part,
            };
            part.map(|part| (u.why, doubt(part)))
        };
        let near =
            (boundaries[i].undecided.iter()).filter(|u| overlaps(swept, u.window, run, band));
        let own = own_run(&boundaries[i], swept, run, band);
        let sure = crate::te_probe::mutant(3) || near.clone().all(|u| over(u, own).is_none());
        let mut over = near.filter_map(|u| over(u, run)).peekable();
        let stretch = if sure { own } else { run };
        let at = run_in_face((body, face), locus, stretch, band);
        match (at, over.peek()) {
            (Ok(FaceContainment::In), None) => {}
            (Ok(_), None) => return Run::Out,
            (_, Some(&(first, _))) => unread(i, FaceUnread::Boundary(first), &mut why),
            (Err(e), None) => unread(i, e, &mut why),
        }
        doubts.extend(over.map(|(_, doubt)| doubt));
    }
    if why.is_empty() {
        return Run::Inside;
    }
    held.push(UnreadRun { held: why, doubts });
    Run::Unread(held.len() - 1)
}

/// The stretch about `run`, a run between two cuts of the locus `swept`, that
/// no cut by the boundary `along` it divides, nor an end of what that leaves
/// undecided. A cut that is not told to stand before the run or after it bounds
/// the stretch both ways.
fn own_run<T: geom_brep::ScalarLanes>(
    along: &Along<'_, T>,
    swept: &geom_brep::curve_pair::Span<'_, T>,
    run: (T, T),
    band: Band,
) -> (T, T) {
    let windows = (along.undecided.iter()).flat_map(|u| [u.window.0, u.window.1]);
    let cuts = along.cells.iter().map(|&(at, ..)| at).chain(windows);
    cuts.fold(swept.params(), |(lo, hi), at| {
        let before = stops_by(swept, (at, run.0), band);
        let after = stops_by(swept, (run.1, at), band);
        (
            if after { lo } else { lo.max(at.min(run.0)) },
            if before { hi } else { hi.min(at.max(run.1)) },
        )
    })
}

/// A stretch of a locus that a member of a face's boundary is undecided over,
/// outside which it does not meet the locus.
struct Undecided<T> {
    window: (T, T),
    why: geom_brep::curve_face::BoundaryRefusal,
    /// The member, and an edge's place in the walk.
    cell: EntityId,
    edge: Option<usize>,
}

/// A face's boundary along a locus ([`along`]).
struct Along<'b, T: geom_core::Real> {
    boundary: FaceBoundary<'b, T>,
    /// Each crossing: its place, the cell there, and whether that is a seam
    /// of the face.
    cells: Vec<(T, EndCell<T>, bool)>,
    undecided: Vec<Undecided<T>>,
}

/// **`face`'s boundary along the locus over `over`** ([`boundary_met`]).
///
/// An edge that leaves a corner on the locus at a shallow angle is decided
/// against a stretch that stops at the corner, where the two share an end, and
/// not against one that runs on past it. So where a member is undecided over a
/// window that holds a vertex on the locus, the two sides of that vertex are
/// read each alone. Together they are the whole stretch, so nothing is passed
/// by. What is still undecided is then a window that no vertex divides.
///
/// # Errors
///
/// As [`boundary_cuts`].
fn along<'b, T: geom_brep::ScalarLanes>(
    (body, face): (&'b Body<T>, FaceKey),
    (locus, over, closed): (&geom::Curve3<T>, (T, T), bool),
    band: Band,
) -> Result<Along<'b, T>, FaceUnread> {
    let met = boundary_met(body, face, locus, over, band)?;
    let swept = geom_brep::curve_pair::Span::new(locus, over);
    let cells: Vec<_> = met.cells(over, closed).collect();
    let undecided = met.located.undecided().iter().zip(met.located.unread());
    let undecided = undecided.map(|(u, &member)| {
        let (cell, edge) = met.member(member);
        Undecided {
            window: u.window,
            why: u.why,
            cell,
            edge,
        }
    });
    let undecided: Vec<_> = undecided.collect();
    let inside = |(lo, hi), t| !stops_by(&swept, (t, lo), band) && !stops_by(&swept, (hi, t), band);
    let holds = |(lo, hi), t| {
        let beyond = |from, to| matches!(cuts_apart(&swept, (from, to), band), Ok(Sign::Positive));
        !beyond(t, lo) && !beyond(hi, t)
    };
    let corner = cells.iter().find(|&&(t, cell)| {
        matches!(cell.cell, EntityId::Vertex(_))
            && inside(over, t)
            && undecided.iter().any(|u| holds(u.window, t))
    });
    if let Some(&(t, _)) = corner {
        let mut read = along((body, face), (locus, (over.0, t), false), band)?;
        let after = along((body, face), (locus, (t, over.1), false), band)?;
        read.cells.extend(after.cells);
        read.undecided.extend(after.undecided);
        return Ok(read);
    }
    let seam = |(at, cell): (T, EndCell<T>)| (at, cell, is_seam_of(body, cell.cell, face));
    Ok(Along {
        cells: cells.into_iter().map(seam).collect(),
        undecided,
        boundary: met.boundary,
    })
}

/// Whether what ends at `end` of the locus `swept` is done by `start`: the two
/// are one place to the zero band, or `start` is past it.
fn stops_by<T: geom::StoresFoot>(
    swept: &geom_brep::curve_pair::Span<'_, T>,
    (end, start): (T, T),
    band: Band,
) -> bool {
    matches!(
        cuts_apart(swept, (start, end), band),
        Ok(Sign::Zero | Sign::Negative)
    )
}

/// `extents`, a stretch of a line, widened either way past anything in band
/// of its ends: by four times [`crate::tangent_line::witness_pad`], so the
/// middle of what is added stands clear of the band too.
fn past_extents<T: geom_core::Real>(extents: (T, T), band: Band) -> (T, T) {
    let past = crate::tangent_line::witness_pad::<T>(band) * T::from_f64(4.0);
    (extents.0 - past, extents.1 + past)
}

/// **What crosses the locus at `point`**, from each face's cells `along` it,
/// each with its place and whether it is a seam of its own face. `apart` reads
/// how far a place is from the point. `None` where no boundary of either face
/// is there but a seam of its own. With it, the first face, by index, a cell of
/// which has its place in band of the point.
fn crossing_at<T: geom_core::Real>(
    point: Point3<T>,
    faces: [FaceKey; 2],
    along: [&Vec<(T, EndCell<T>, bool)>; 2],
    apart: impl Fn(T) -> Result<Sign, geom_core::Indeterminate>,
) -> (Option<RunEnd<T>>, Option<(usize, geom_core::Indeterminate)>) {
    let mut cells = [Vec::new(), Vec::new()];
    let mut near = None;
    let mut crossed = false;
    for (i, there) in cells.iter_mut().enumerate() {
        let mut seams: Vec<EndCell<T>> = Vec::new();
        for &(at, cell, seam) in along[i] {
            match apart(at) {
                Ok(Sign::Zero) => {}
                Ok(_) => continue,
                Err(diag) => {
                    near.get_or_insert((i, diag));
                    continue;
                }
            }
            let list = if seam { &mut seams } else { &mut *there };
            if list.iter().all(|c| c.cell != cell.cell) {
                list.push(cell);
            }
        }
        crossed |= !there.is_empty();
        if there.is_empty() {
            there.push(EndCell {
                cell: EntityId::Face(faces[i]),
                on_edge: None,
            });
            there.extend(seams);
        }
    }
    let end = RunEnd {
        point,
        cells,
        unread: None,
        near: None,
    };
    (crossed.then_some(end), near)
}

/// Whether `cell` is an edge both of whose sides are `face`.
fn is_seam_of<T: geom_core::Real>(body: &Body<T>, cell: EntityId, face: FaceKey) -> bool {
    let EntityId::Edge(edge) = cell else {
        return false;
    };
    crate::readback::edge_sides(body, edge).is_ok_and(|sides| sides.faces() == (face, face))
}

/// A face's boundary read against a locus ([`boundary_met`]).
pub(crate) struct Met<'b, T: geom_core::Real> {
    boundary: FaceBoundary<'b, T>,
    located: Located<T>,
}

impl<T: geom_core::Decide> Met<'_, T> {
    /// The cell that a member the pass did not read is, and an edge's place in
    /// the walk.
    fn member(&self, member: UnreadMember<T>) -> (EntityId, Option<usize>) {
        let edges = &self.boundary.edges;
        match member {
            UnreadMember::Vertex(OnBoundary::Vertex(i)) => {
                (EntityId::Vertex(edges[i].start.0), None)
            }
            UnreadMember::Vertex(OnBoundary::Lone(i)) => {
                (EntityId::Vertex(self.boundary.lone[i].0), None)
            }
            UnreadMember::Edge(i, _) | UnreadMember::Vertex(OnBoundary::Edge(i, _)) => {
                (EntityId::Edge(edges[i].key), Some(i))
            }
        }
    }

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
pub(crate) fn boundary_cuts<T: geom::StoresFoot>(
    body: &Body<T>,
    face: FaceKey,
    locus: &geom::Curve3<T>,
    span: (T, T),
    band: Band,
) -> Result<Located<T>, FaceUnread> {
    let swept = geom_brep::curve_pair::Span::new(locus, span);
    faultless(boundary_of(body, face)?.located(&swept, band))
}

/// **What of `face`'s boundary meets `locus` over `span`**, cells and all
/// ([`boundary_cuts`]), each edge it could not read undecided no farther than
/// it comes near the locus.
///
/// # Errors
///
/// As [`boundary_cuts`].
///
/// # Panics
///
/// As [`boundary_cuts`]'.
pub(crate) fn boundary_met<'b, T: geom::StoresFoot>(
    body: &'b Body<T>,
    face: FaceKey,
    locus: &geom::Curve3<T>,
    span: (T, T),
    band: Band,
) -> Result<Met<'b, T>, FaceUnread> {
    let swept = geom_brep::curve_pair::Span::new(locus, span);
    let boundary = boundary_of(body, face)?;
    let located = faultless(boundary.located_closely(&swept, band))?;
    Ok(Met { boundary, located })
}

/// `face`'s boundary, or [`boundary_cuts`]' refusal of one that does not walk.
fn boundary_of<T: geom_core::Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<FaceBoundary<'_, T>, FaceUnread> {
    crate::face_boundary::face_boundary(body, face)
        .map_err(|e| {
            // A face the caller read its placement on that the walk
            // cannot resolve: a kernel fault, as the walk names it.
            FaceUnread::Boundary(geom_brep::curve_face::BoundaryRefusal::Met(
                geom_brep::curve_pair::MeetKind::Fault { what: e.what() },
            ))
        })?
        .ok_or(FaceUnread::Fault(UNCERTIFIED_BOUNDARY))
}

/// `located`, or the fault of the member that faulted.
fn faultless<T: geom_core::Decide>(located: Located<T>) -> Result<Located<T>, FaceUnread> {
    match located.fault() {
        Some(fault) => Err(FaceUnread::Boundary(fault)),
        None => Ok(located),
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
    /// no ruling in its boundary.
    ///
    /// Mutant: a place that no boundary crosses read as an end, red.
    #[test]
    fn a_circle_round_a_seamless_wall_has_no_end() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let body = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 2.0, tol);
        let wall = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                matches!(
                    body.proven_face(f).surface(),
                    Ok(geom::Surface::Cylinder { .. })
                )
            })
            .unwrap();
        let start = Point3::new(-1.0, 0.0, 1.0);
        let stated = crate::test_support_fixtures::unit_circle_from(start).carrier;
        let geom::Curve3::Circle(foot) = (*stated).clone() else {
            unreachable!("a circle")
        };
        let turn = foot.period().length();
        let round = Curve3::Circle(foot);
        let read = super::touch_ends(
            [(&body, wall); 2],
            (&round, (0.0, turn), true),
            band,
            |_, _, out: &mut Vec<()>| out.push(()),
        );
        assert_eq!(read.map(|read| read.ends.len()), Ok(0));
    }

    /// The ends of the touch of two faces along `y = 0`, or for each refusal
    /// whether it is of a face's boundary.
    type Ends = Result<super::TouchEnds<f64, bool>, Vec<bool>>;

    /// The tops of two plates `z < 0`, read along `y = 0` over `over`.
    fn ends_on(outlines: [&[(f64, f64)]; 2], over: (f64, f64)) -> Ends {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let plates =
            outlines.map(|o| crate::test_support_fixtures::prism_z::<f64>(o, -1.0, 0.0, tol));
        let line = Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: geom_core::UnitVec3::exact_x(),
        });
        let faces = [0, 1].map(|i| (&plates[i].body, plates[i].top_face));
        super::touch_ends(faces, (&line, over, false), band, |_, why, out| {
            out.push(matches!(why, super::FaceUnread::Boundary(_)));
        })
    }

    /// Where each end stands along the line.
    fn places(ends: Ends) -> Result<Vec<f64>, Vec<bool>> {
        ends.map(|read| read.ends.iter().map(|end| end.point.x).collect())
    }

    /// The ends stand at `want`, each to within the band.
    fn assert_ends(ends: Ends, want: &[f64]) {
        let at = places(ends).unwrap();
        let near = |(x, y): (&f64, &f64)| (x - y).abs() <= Tol::witness().eps();
        let all = at.len() == want.len() && at.iter().zip(want).all(near);
        assert!(all, "{at:?}, not {want:?}");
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
        let read = ends_on([&notched, &WIDE], (-1.0, 1.0)).unwrap();
        assert!(read.unread.is_empty());
        assert_ends(Ok(read), &[-1.0, -0.25, 0.25, 1.0]);
    }

    /// **A side steep to the line ends a touch where the plate's extent stops
    /// in band of it**: the line leaves a plate by a side just under the corner
    /// that the plate's extent stops at, which is undecided on a stretch that
    /// stops there too.
    ///
    /// Mutant: the line read no further than the faces' extents, red.
    #[test]
    fn a_side_steep_to_the_line_ends_a_touch_beside_its_corner() {
        let tip = 20.0 * Tol::witness().eps();
        let pointed = [
            (-1.0, -0.5),
            (0.1, -0.5),
            (0.2, -tip),
            (0.1, 0.5),
            (-1.0, 0.5),
        ];
        let ends = places(ends_on([&pointed, &WIDE], (-1.0, 0.2))).unwrap();
        assert_eq!(ends.len(), 2);
        assert!((ends[1] - 0.2).abs() <= tip, "{ends:?}");
    }

    /// **A corner on the line ends a touch whose side leaves it at a shallow
    /// angle**: the side comes back over the touch in band of the line for
    /// longer than the band, and the two are read apart only from the corner
    /// that they share.
    ///
    /// Mutant: the two sides of a corner not read alone, red.
    #[test]
    fn a_corner_ends_a_touch_that_its_side_leaves_shallow() {
        let fall = 200.0 * Tol::witness().eps();
        let pointed = [(-1.0, -fall), (0.5, 0.0), (0.4, 0.5), (-1.0, 0.5)];
        assert_ends(ends_on([&pointed, &WIDE], (-1.0, 0.5)), &[-1.0, 0.5]);
    }

    /// **A side undecided along a touch leaves it unread there, and ends
    /// nothing**: it stands in band of the line for the last half of the touch,
    /// and may cross it anywhere there. The place where that stretch starts is
    /// no end, for no boundary crosses the line at it.
    ///
    /// Mutants, each red: a place that no boundary crosses read as an end; what
    /// a boundary leaves undecided over a run passed by.
    #[test]
    fn a_side_undecided_along_a_touch_ends_nothing() {
        let near = 5.0 * Tol::witness().eps();
        let sided = [
            (-1.0, -0.5),
            (0.0, -near),
            (1.0, -near),
            (1.0, 0.5),
            (-1.0, 0.5),
        ];
        let read = ends_on([&sided, &WIDE], (-1.0, 1.0)).unwrap();
        assert_eq!(read.inside.len(), 1);
        assert!(!read.unread.is_empty());
        for run in &read.unread {
            assert!(!run.doubts.is_empty() && run.doubts.iter().all(|d| d.face == 0));
        }
        assert_ends(Ok(read), &[-1.0]);
    }

    /// **What an edge leaves undecided far from a run does not leave the run's
    /// ends undecided**: a side falls towards the line all along the touch, and
    /// ends in band of it past where the other plate has stopped.
    ///
    /// Mutant: a side undecided along its whole length, red.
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
        assert_ends(ends_on([&falling, &notched], (-1.0, 1.0)), &[-1.0, 0.0]);
    }

    /// **The ends of a touch are the crossings of the line by the plates'
    /// sides, however much of the line past the plates is read**: seeded
    /// plates, whose corners stand off the line by anything from a fraction of
    /// the band to 0.03, each against another, read over three stretches
    /// that hold both. Readings that decide agree, and each end is a crossing
    /// to within what the band allows on a side of that slope.
    ///
    /// Mutants, each red: a place that no boundary crosses read as an end; the
    /// two sides of a corner read alone and one of them dropped.
    #[test]
    fn readings_of_a_touch_that_decide_agree() {
        let eps = Tol::witness().eps();
        let mut draws = test_utils::fuzz::start("line_runs::readings_that_decide_agree");
        let (mut decided, mut twice) = (0, 0);
        let count = test_utils::fuzz::scaled(12);
        for i in 0..count {
            let off = |draws: &mut test_utils::fuzz::Rng| {
                let side = [1.0, -1.0, 0.0][draws.below(3)];
                side * draws.log_uniform(0.3 * eps, 0.03)
            };
            let mut plate = || {
                // The upper side, right to left: corners near the line, each
                // beside one far from it, and no three in a row.
                let mut tall = |x| (x, [0.3, -0.3][draws.below(2)]);
                let ups = [tall(0.7), tall(0.1), tall(-0.7)];
                let near = [0.4, 0.3, -0.1].map(|x| (x, off(&mut draws)));
                let mut outline = vec![(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5)];
                outline.extend([ups[0], near[0], near[1], ups[1], near[2], ups[2]]);
                outline.push((-1.0, 0.5));
                outline
            };
            let (a, b) = (plate(), plate());
            let what = format!("case {i}: {a:?} on {b:?}; {}", test_utils::fuzz::replay());
            let mut before: Option<Vec<f64>> = None;
            for past in [0.0, 13.0 * eps, 0.3] {
                let Ok(read) = ends_on([&a, &b], (-1.0 - past, 1.0 + past)) else {
                    continue;
                };
                decided += 1;
                for end in &read.ends {
                    let crossed = [&a, &b].into_iter().any(|outline| {
                        let next = outline.iter().cycle().skip(1);
                        outline.iter().zip(next).any(|(&(x0, y0), &(x1, y1))| {
                            let at = end.point.x;
                            let near = (at - x0) * (at - x1) <= 0.0
                                || (at - x0).abs().min((at - x1).abs()) <= 2.0 * eps;
                            let t = ((at - x0) / (x1 - x0)).clamp(0.0, 1.0);
                            let y = if x0 == x1 { 0.0 } else { y0 + t * (y1 - y0) };
                            near && y.abs() <= 2.0 * eps
                        })
                    });
                    assert!(crossed, "{what}: an end at {}", end.point.x);
                }
                let at: Vec<f64> = read.ends.iter().map(|end| end.point.x).collect();
                if let Some(before) = &before {
                    twice += 1;
                    let agree = before.len() == at.len()
                        && before
                            .iter()
                            .zip(&at)
                            .all(|(x, y)| (x - y).abs() <= 2.0 * eps);
                    assert!(agree, "{what}: {before:?} and, {past:e} past it, {at:?}");
                }
                before = Some(at);
            }
        }
        assert!(
            decided >= count && twice >= count / 2,
            "{decided} readings decided and {twice} compared: {}",
            test_utils::fuzz::replay()
        );
    }

    /// **What is past a corner on the line is read**, where the touch starts at
    /// the corner and a side leaves it so slowly that the little of the line
    /// read before it is in band of that side: the two sides of the corner are
    /// read each alone, and both count.
    ///
    /// Mutant: one of the two sides dropped, red.
    #[test]
    fn a_touch_that_starts_at_a_slow_corner_has_both_ends() {
        let slow = [
            (-0.5, -0.5),
            (1.0, -0.5),
            (1.0, 0.5),
            (-0.9, 0.5),
            (-0.8, 0.05),
            (-0.5, 0.0),
        ];
        let from = [(-0.5, -2.0), (2.0, -2.0), (2.0, 2.0), (-0.5, 2.0)];
        assert_ends(ends_on([&slow, &from], (-0.5, 1.0)), &[-0.5, 1.0]);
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
        let read = ends_on([&holed, &WIDE], (-1.0, 1.0)).unwrap();
        assert_eq!(read.unread.len(), 1);
        let unread: Vec<_> = read.ends.iter().map(|end| end.unread).collect();
        assert_eq!(unread, [None, None, Some(0), Some(0), None, None]);
        let want = [-1.0, -0.5, 0.0, web, web + 0.5, 1.0];
        for (end, want) in read.ends.iter().zip(want) {
            assert!((end.point.x - want).abs() < 0.1 * web, "{:?}", end.point);
        }
    }

    /// **A cell whose place is in band of an end is named beside it**, whichever
    /// face it is of, and one past the band is not.
    ///
    /// Mutant: an in-band cell read as elsewhere, red.
    #[test]
    fn a_cell_in_band_of_an_end_is_named_beside_it() {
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
            let (end, near) = super::crossing_at(Point3::origin(), faces, along, apart);
            (end.is_some(), near.map(|(face, _)| face))
        };
        assert_eq!(read([0.0, 0.9 * eps]), (true, None));
        assert_eq!(read([0.0, 20.0 * eps]), (true, None));
        assert_eq!(read([0.0, 5.0 * eps]), (true, Some(1)));
        assert_eq!(read([-5.0 * eps, 0.0]), (true, Some(0)));
    }

    /// **A run left unread beside one that answers is handed on**: a line along
    /// a plate, inside it at first, and then out of it past the apex of a tooth in
    /// the band's gap below the line. The first run answers; each side of the
    /// tooth leaves its own window of the line undecided, whose middle is well off
    /// the plate. Red where a run that answers drops what the others were not
    /// read for.
    #[test]
    fn a_run_left_unread_beside_one_that_answers_is_handed_on() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let profile = [
            (0.0, -1.0),
            (3.0, -1.0),
            (3.0, -0.5),
            (2.1, -0.5),
            (2.0, -5.0 * tol.eps()),
            (1.9, -0.5),
            (1.0, -0.5),
            (1.0, 1.0),
            (0.0, 1.0),
        ];
        let plate = crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol);
        let line = Curve3::line(Point3::new(0.0, 0.0, 1.0), geom_core::UnitVec3::exact_x());
        let handed = std::cell::Cell::new(0);
        let read = super::line_runs_in_face(
            (&plate.body, plate.top_face),
            &line,
            (0.2, 2.8),
            (band, false),
            |_, why, _: &mut Vec<()>| {
                handed
                    .set(handed.get() + usize::from(matches!(why, super::FaceUnread::Boundary(_))));
            },
        );
        let runs = read.unwrap();
        assert!(
            matches!(runs[..], [(a, b)] if a == 0.2 && (b - 1.0).abs() < 1e-9),
            "{runs:?}"
        );
        assert!(handed.get() > 0, "nothing handed on");
    }
}
