//! **The runs of a line in the faces whose carriers hold it**: where a
//! line on one face's carrier, or a tangent line on two faces' carriers,
//! lies inside them.
//!
//! One reading ([`line_runs_through_faces`]) cuts the line wherever a
//! face's boundary meets it and places each run by its middle. The
//! boolean's glue door and the census read a tangent line of two faces by
//! it ([`line_through_both_faces`]), and the census a line edge lying in
//! a curved face ([`line_runs_in_face`]). A face that leaves a point of
//! the line unread says why ([`FaceUnread`]), and each caller turns that
//! into its own refusal.

// census-origin: crates/topo/src/boolean/mod.rs (the tangent line's runs, which
// the glue door and the census both read)

use geom_core::{Band, Decide, Margin, Real, Sign};

use crate::body::Body;
use crate::contain::FaceContainment;
use crate::entity::FaceKey;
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
    in_order(&mut cuts);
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
        if no_length((run[0], run[1]), band) {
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

/// Whether a run of the curve is inside the zero band, or runs backward. One in
/// band of that is taken for a run: it is read, and may hold.
fn no_length<T: Decide>((from, to): (T, T), band: Band) -> bool {
    matches!(
        decide(
            crate::boolean::BooleanSiteRead::TangentLineRun,
            Margin::of(to - from),
            band
        ),
        Ok(Sign::Zero | Sign::Negative)
    )
}

/// A compare-exchange sort: `min`/`max` order any scalar.
fn in_order<T: Real>(cuts: &mut [T]) {
    for i in 0..cuts.len() {
        for j in (i + 1)..cuts.len() {
            let (lo, hi) = (cuts[i].min(cuts[j]), cuts[i].max(cuts[j]));
            cuts[i] = lo;
            cuts[j] = hi;
        }
    }
}

/// **What a face holds of a curve on its carrier** ([`pieces_in_face`]), its
/// boundary included.
pub(crate) struct Pieces<T> {
    /// Stretches of the curve that the face holds; a point is one of no length.
    pub(crate) held: Vec<(T, T)>,
    /// Whether it holds nothing else of the curve.
    pub(crate) whole: bool,
}

/// **The pieces of `locus` over `span` that `face` holds**, its boundary
/// included: each run between two cuts of its boundary ([`boundary_cuts`])
/// that its middle places in the face, and each place where the boundary meets
/// the curve, which is on the face by how it was found and is not placed.
///
/// Where a member of the boundary is not read, a run's middle speaks for
/// itself alone; there, and where a middle is not placed or rests on something
/// undecided, the pieces are not known to be the whole.
pub(crate) fn pieces_in_face<T: geom_brep::ScalarLanes>(
    (body, face): (&Body<T>, FaceKey),
    locus: &geom::Curve3<T>,
    span: (T, T),
    band: Band,
) -> Pieces<T> {
    use geom_brep::curve_pair::{Hit, Span, SpanEnd};
    // Whether the face holds the curve at the middle of `run`; `None` where that
    // is not placed, or rests on something undecided.
    let holds = |middle: T| {
        // The carriers' touch is what holds the point, and may have been read
        // within the band only: one definitely off this carrier says nothing.
        let station = crate::held::Held::settled(locus.eval(middle));
        let surface = body.proven_face(face).surface().ok()?;
        if station.is_off(surface, band) {
            return None;
        }
        let (at, undecided) = geom_core::k_stats::rests_undecided(|| {
            let at = crate::contain::placement_on_carrier(body, face, station, band);
            station_place(at.map(|(at, ..)| at))
        });
        (at.ok().filter(|_| !undecided)).map(|at| at != FaceContainment::Out)
    };
    // A stretch inside the zero band is one point, and so is one whose ends stand
    // the other way round: two extents that do not meet have no more between them.
    if no_length(span, band) {
        let at = geom::mid_param(span.0, span.1);
        let held = holds(at);
        return Pieces {
            held: held
                .filter(|&held| held)
                .map(|_| (at, at))
                .into_iter()
                .collect(),
            whole: held.is_some(),
        };
    }
    let read = boundary_cuts(body, face, locus, span, band).ok();
    let mut out = Pieces {
        held: Vec::new(),
        whole: read.is_some(),
    };
    let mut cuts = vec![span.0, span.1];
    if let Some(located) = &read {
        out.held
            .extend(located.meetings().iter().map(|m| match m.on_span {
                Hit::On { t, .. } => (t, t),
                Hit::End(SpanEnd::Start) => (span.0, span.0),
                Hit::End(SpanEnd::Stop) => (span.1, span.1),
            }));
        let inside = located.cuts().into_iter().filter(|t| !t.is_poison());
        cuts.extend(inside.map(|t| t.max(span.0).min(span.1)));
    }
    in_order(&mut cuts);
    let swept = Span::new(locus, span);
    for run in cuts.windows(2) {
        let run = (run[0], run[1]);
        // A run inside the zero band is one cut met twice, and is held as such.
        if no_length(run, band) {
            continue;
        }
        let known = (read.as_ref()).is_some_and(|l| l.undecided_over(&swept, run, band).is_none());
        let middle = geom::mid_param(run.0, run.1);
        let held = holds(middle);
        if held == Some(true) {
            out.held.push(if known { run } else { (middle, middle) });
        }
        out.whole &= known && held.is_some();
    }
    out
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
fn boundary_cuts<T: geom::StoresFoot>(
    body: &Body<T>,
    face: FaceKey,
    locus: &geom::Curve3<T>,
    span: (T, T),
    band: Band,
) -> Result<geom_brep::curve_face::Located<T>, FaceUnread> {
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

    /// **Where a member of the boundary is not read, what the face holds is not
    /// known whole**, and a run's middle speaks for that point alone: the plate
    /// with a tooth of the row above, its apex in the band's gap below the line.
    #[test]
    fn a_face_with_an_unread_corner_beside_the_line_is_not_known_whole() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let line = Curve3::line(Point3::new(0.0, 0.0, 1.0), geom_core::UnitVec3::exact_x());
        let pieces = |apex: f64| {
            let profile = [
                (0.0, -1.0),
                (3.0, -1.0),
                (3.0, -0.5),
                (2.1, -0.5),
                (2.0, apex),
                (1.9, -0.5),
                (1.0, -0.5),
                (1.0, 1.0),
                (0.0, 1.0),
            ];
            let plate = crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol);
            super::pieces_in_face((&plate.body, plate.top_face), &line, (0.2, 2.8), band)
        };
        let read = pieces(-0.3);
        assert!(read.whole, "a tooth well below the line");
        assert!(
            read.held
                .iter()
                .any(|&(a, b)| a == 0.2 && (b - 1.0).abs() < 1e-9)
        );
        assert!(
            read.held.iter().all(|&(_, b)| b < 1.0 + 1e-9),
            "{:?}",
            read.held
        );
        assert!(!pieces(-5.0 * tol.eps()).whole, "one in the band's gap");
    }
}
