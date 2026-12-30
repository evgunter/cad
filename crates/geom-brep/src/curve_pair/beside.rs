//! Whether two spans that share an end stand apart past it, and the parts
//! of one span that may meet each other.
//!
//! Two edges that leave one vertex stand within the band of each other
//! beside it, on every body, so [`super::meet`] may refuse them there: how
//! they leave the vertex is the corner's question and not the pair's. A
//! refusal does not say where along the spans it could not read, and one
//! about somewhere else must not be taken for one about the vertex. This
//! reads where.
//!
//! **Away from every shared end** the two are read by their control nets
//! ([`mod@super::apart`]): two spans that share no end, and what is left of
//! two that a line parts beside the end they share ([`parted_by_lines`]). A
//! span with no net, a spiric, is read by the walk below instead.
//!
//! **The walk.** Each span is read against the other. It is cut into
//! pieces, and a piece is done where every point of it reads past the
//! escalation from the other span ([`clear_of`]). Else it is cut at a
//! point that reads clear by the escalation and a [`SPARE`] more, one of
//! nine shares of it ([`crate::half_angle::SPLITS`]), down to a quarter of
//! that spare ([`Shares`] holds no cut without its floor). A piece with no
//! such share is a stretch where the two may stand in the band of each
//! other. Where it runs from an end the spans share to a point shown past
//! the escalation it is that end's; anywhere else it is halved, down to
//! pieces so short that one of them left unread is a place the spans may
//! meet, and they do not stand apart. So how far the end's stretch runs is
//! read off the two carriers, and no length is chosen for it.
//!
//! **An end the spans do not share is no corner's.** Each is read past the
//! escalation first, or nothing is shown: a span that stops within the band
//! of the other touches it there, however near a shared end that is. An end
//! joined to a vertex ([`Span::joined`]) may stand off its carrier's own, so
//! the vertex is read as well ([`named_ends_clear`]); the control nets hold it.
//!
//! **What the spare costs.** A piece beside a cut has only the spare to be
//! read clear in, and is as short as it; and a point's own clearance is a
//! walk down to pieces the zero band long ([`point_clear`]). So a place
//! where the spans stand past the escalation by less than the zero band and
//! a sixteenth of the escalation may read as not apart. So may two that run
//! that near each other for long: a piece as long as `h`
//! curving at `κ` clears by no less than about `κh²/8`, and the walk ends at
//! its budget ([`geom_core::bisect::PIECE_BUDGET`]).
//!
//! **Nothing crosses inside the end's stretch.** The shares are nine
//! points of it, so they alone would not show an edge that crosses the
//! other, leaves the band and comes back before the cut. So the stretch is
//! the end's only where the span is shown to keep to one side of the other
//! all along it, never past it by the escalation on its other side
//! ([`keeps_a_side`]). What it still allows is a pass over the other span
//! less than the escalation deep, and a return into the band on the side it
//! left on, neither a crossing by the band.
//!
//! **Two spans in one plane that must meet at their shared ends and nowhere
//! else** are read without the walk beside an end ([`parted_past_ends`]), since
//! it allows that pass: by the line through the end, and by nets.
//!
//! **One span against itself** is two spans of one curve: the parts of it
//! that run on ([`parts_that_run_on`]), none of which meets itself, read
//! against each other. Two parts beside each other share the cut between
//! them as an end.

use core::convert::Infallible;

use geom::{Curve3, CurveKind};
use geom_core::bisect::{Step, bisect, reach};
use geom_core::k_stats::{Ended, read_in_turn};
use geom_core::{Band, Margin, MarginTerms, Point3, Sign, SupSpeed, Vec3, poison};

use super::apart::{NotApart, PAIR_VISITS, PartsUnread, least_way, parts};
use super::on_face::EdgeOnFace;
use super::span::{Span, SpanEnd, halves};
use crate::dihedral::decide_positive;
use crate::shares::{Shares, param_at};

geom_core::decisions! {
    /// How the pieces of two spans stand to each other past an end.
    pub enum BesideRead {
        /// The balls about two pieces stand apart.
        Balls,
        /// A slab stands between two pieces.
        Slab,
        /// Two pieces stand apart, whichever reading answers.
        Clear,
        /// Two spans stand apart by their control nets.
        Nets,
        /// Two pieces stand farther apart than a side is asked of them.
        Far,
        /// A line rises out of the plane of the conic it leaves an end with.
        Rises,
        /// The same, as the question its one reading answers.
        LeavesPlane,
        /// A span runs on past the line between it and the one it leaves
        /// a shared end with.
        Leaves,
        /// The same, as the question its one reading answers.
        RunsOn,
        /// A span has run on, near the shared end, past what the two carriers'
        /// own ends there overlap by.
        Joined,
        /// A piece keeps to one side of the other.
        Side,
        /// A piece keeps to its side or stands far, whichever reading
        /// answers.
        Kept,
    }
}

/// How far past the escalation a cut reads clear, in escalations: what the
/// pieces beside it have to be read clear in (module docs). A piece is cut
/// down to a quarter of it.
const SPARE: geom_core::Lit = geom_core::lit!(0.0625);

/// How steeply a line leaves a conic's plane where [`leaves_a_plane`] reads
/// the two: the sine of a third of a right angle.
const STEEP: geom_core::Lit = geom_core::lit!(0.5);

/// The most a surface's normal turns over a part that a side is measured
/// from ([`keeps_a_side`]), in radians.
const TURN: geom_core::Lit = geom_core::lit!(0.125);

/// The two spans as edges of the one face they bound, the first's and the
/// second's: what says which way is across an edge.
type OnFace<'e, 'a, T> = [&'e EdgeOnFace<'a, T>; 2];

/// **Whether `a` and `b` stand more than the band's escalation apart but
/// beside the ends they share** (module docs), `ends` naming each shared
/// end on `a` and on `b`. `false` where that is not shown: an end that is
/// not shared or a stretch away from every shared end not read past the
/// escalation, a stretch from one shared end to another, one whose side is
/// not kept, or a walk past its budget.
///
/// `on` is the two as edges of one face, which lie on one surface. Which
/// side of one span the other keeps to ([`keeps_a_side`]) is asked across
/// the edge within the face, so with `None` two spans that leave a shared end
/// along one ray are not shown apart. Every other reading measures a
/// distance in space, whatever surface holds the two.
pub fn apart_past_ends<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    ends: &[(SpanEnd, SpanEnd)],
    on: Option<OnFace<'_, '_, T>>,
    band: Band,
) -> bool {
    match ends {
        [] => stand_apart(a, b, on, PAIR_VISITS, band),
        ends if leaves_a_plane(a, b, ends, band) => true,
        ends if parted_by_lines((a, b), ends, on, PAIR_VISITS, OwnEnds::Certified, band) => true,
        // A walk settles the shared end's stretch by its side alone.
        _ => on.is_some_and(|[face_a, face_b]| {
            let (on_a, on_b) = shared_ends(ends);
            named_ends_clear(a, b, on_a, band)
                && named_ends_clear(b, a, on_b, band)
                && past_ends(a, b, on_a, Some([face_a, face_b]), band)
                && past_ends(b, a, on_b, Some([face_b, face_a]), band)
        }),
    }
}

/// Which of each span's ends, its start and its stop, `ends` names as shared.
fn shared_ends(ends: &[(SpanEnd, SpanEnd)]) -> ([bool; 2], [bool; 2]) {
    let shared = |on: fn(&(SpanEnd, SpanEnd)) -> SpanEnd| {
        [SpanEnd::Start, SpanEnd::Stop].map(|which| ends.iter().any(|pair| on(pair) == which))
    };
    (shared(|pair| pair.0), shared(|pair| pair.1))
}

/// **Whether each end of `a` that is not `shared` stands past the escalation
/// from `b`, as `a` names it** ([`Span::joined`]): from every point of `b`'s
/// carrier on its run, and from `b`'s ends as `b` names them.
fn named_ends_clear<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    shared: [bool; 2],
    band: Band,
) -> bool {
    let named = |span: &Span<'_, T>| -> [Point3<T>; 2] { span.end_points().into() };
    let clear = |p: Point3<T>| {
        named(b).into_iter().all(|q| {
            let way = || (p - q).norm();
            any_past(BesideRead::Clear, [(BesideRead::Balls, &way)], band)
        }) && point_clear(b, p, T::zero(), band)
    };
    named(a)
        .into_iter()
        .zip(shared)
        .all(|(p, shared)| shared || clear(p))
}

/// **[`apart_past_ends`] by a line at each shared end alone**, and by nets
/// everywhere else: no walk beside an end, and so no pass over the other span
/// there, however shallow (module docs, "Nothing crosses inside the end's
/// stretch"). Two that it shows apart meet at the ends they share and nowhere
/// else. `up` is the plane's normal, and `visits` what each reading of two nets may
/// cost.
///
/// **An end that is not shared is read first, where its holder has it**: it can stand
/// up to the zero off its carrier's own, which is all that the lines and nets read. One
/// that is not past the escalation settles it, and is the cheaper thing to find.
pub(super) fn parted_past_ends<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    ends: &[(SpanEnd, SpanEnd)],
    up: Vec3<T>,
    visits: usize,
    band: Band,
) -> bool {
    let on = EdgeOnFace::in_plane(up);
    let on = Some([&on, &on]);
    if ends.is_empty() {
        let ends_near = |a: &Span<'_, T>, b| {
            let (p, q) = a.end_points();
            [p, q].into_iter().any(|p| in_reach(b, p, band))
        };
        return !ends_near(a, b) && !ends_near(b, a) && stand_apart(a, b, on, visits, band);
    }
    let (on_a, on_b) = shared_ends(ends);
    named_ends_clear(a, b, on_a, band)
        && named_ends_clear(b, a, on_b, band)
        && parted_by_lines((a, b), ends, on, visits, OwnEnds::AsRead, band)
}

/// **Whether `a` and `b` stand past the escalation all along**, no end of
/// theirs shared: by their control nets ([`least_way`]), and by the walk
/// ([`past_ends`]) where one has none, the spiric above all.
fn stand_apart<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    on: Option<OnFace<'_, '_, T>>,
    visits: usize,
    band: Band,
) -> bool {
    let up = on.and_then(|[on_a, _]| {
        let (t0, t1) = a.params();
        let t = geom::mid_param(t0, t1);
        on_a.normal(t, a.carrier().eval(t))
    });
    match least_way(a, b, up, visits, band) {
        Ok(least) => {
            let nets = || attempt(BesideRead::Nets, Margin::<T>::at_least(least), band);
            matches!(
                read_in_turn(BesideRead::Clear, [nets], |ask| Ok::<_, Infallible>(ask())),
                Ok(Ok(_))
            )
        }
        Err(NotApart::NotShown) => false,
        // The points of `a` past the band of `b` leave none of `b`'s in it,
        // but for the ends that `b` names off its carrier.
        Err(NotApart::Unread) => {
            named_ends_clear(a, b, [false; 2], band)
                && named_ends_clear(b, a, [false; 2], band)
                && past_ends(a, b, [false; 2], on, band)
        }
    }
}

/// **Whether one of the two is a line that rises steeply out of the plane
/// of the other, a circle or an ellipse, from the one end of it they
/// share**: at a sine of [`STEEP`] or more. It meets that plane nowhere
/// else, and a point of it within the escalation of the plane is within two
/// of the end. So the two stand in the band of each other only within three
/// escalations of the end, whatever the conic's size: beside a rim of a few
/// eps, no net tells a seam from the rim's far side. An end of the conic that
/// is not shared is read past the band all the same (module docs).
fn leaves_a_plane<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    ends: &[(SpanEnd, SpanEnd)],
    band: Band,
) -> bool {
    let once =
        |on: fn(&(SpanEnd, SpanEnd)) -> SpanEnd| ends.iter().all(|pair| on(pair) == on(&ends[0]));
    type On = fn(&(SpanEnd, SpanEnd)) -> SpanEnd;
    let (line, conic, on_conic): (_, _, On) = match (a.carrier(), b.carrier()) {
        (Curve3::Line(_), _) if once(|pair| pair.0) => (a, b, |pair| pair.1),
        (_, Curve3::Line(_)) if once(|pair| pair.1) => (b, a, |pair| pair.0),
        _ => return false,
    };
    let axis = match conic.carrier() {
        Curve3::Circle(circle) => circle.axis(),
        Curve3::Ellipse(ellipse) => ellipse.axis(),
        Curve3::Line(_) | Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_) => {
            return false;
        }
    };
    let (t0, t1) = line.params();
    let run = line.carrier().eval(t1) - line.carrier().eval(t0);
    let rise = || run.dot(axis).abs() - run.norm() * T::lit(STEEP);
    let shared = [SpanEnd::Start, SpanEnd::Stop]
        .map(|which| ends.iter().any(|pair| on_conic(pair) == which));
    named_ends_clear(conic, line, shared, band)
        && any_past(BesideRead::LeavesPlane, [(BesideRead::Rises, &rise)], band)
}

/// **What is known of how far a span's own end stands from the vertex it is at**, at every
/// member of a box.
#[derive(Clone, Copy)]
enum OwnEnds {
    /// Within the band's zero (C5's premise, [`Span::joined`]): an edge of a body, whose
    /// endpoint certificate says so. Then neither of two stands past the other by more
    /// than two of it, however wide the box.
    Certified,
    /// What the carriers say: a sketch's segment, which can be read before anything has
    /// checked it (`plane.rs`). Over a box that is as wide as the box.
    AsRead,
}

/// **Whether a line through each shared end parts the two spans beside
/// it, and the rest of each stands past the band of the other**: the
/// cheap reading of a corner whose sides leave along two directions, or
/// run on through it. The part of each beside an end is halved until it runs on
/// from the line there ([`run_beside`]). A span whose two ends are both the one end
/// they share, as a whole turn's are its seam's, is read half by half.
/// `false` claims nothing: two spans that leave an end along one ray have no
/// such line.
fn parted_by_lines<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    ends: &[(SpanEnd, SpanEnd)],
    on: Option<OnFace<'_, '_, T>>,
    visits: usize,
    own_ends: OwnEnds,
    band: Band,
) -> bool {
    const ENDS: [SpanEnd; 2] = [SpanEnd::Start, SpanEnd::Stop];
    let half = T::from_f64(0.5);
    let turned = on.map(|[on_a, on_b]| [on_b, on_a]);
    let apart = |a: &Span<'_, T>, b: &Span<'_, T>| stand_apart(a, b, on, visits, band);
    let b_apart = |b: &Span<'_, T>, a: &Span<'_, T>| stand_apart(b, a, turned, visits, band);
    let (x, y) = match *ends {
        [] => return apart(a, b),
        [pair] => pair,
        // One span ends at two of the places, or is closed on one: each
        // half of it has its own end's.
        [first, ..] => {
            let of_a = ends.iter().any(|pair| pair.0 != first.0);
            return ENDS.into_iter().all(|end| {
                let own = |on: fn(&(SpanEnd, SpanEnd)) -> SpanEnd| -> Vec<_> {
                    ends.iter().copied().filter(|p| on(p) == end).collect()
                };
                let read =
                    |a, b, own: Vec<_>| parted_by_lines((a, b), &own, on, visits, own_ends, band);
                if of_a {
                    read(&parts_at(a, end, half)[0], b, own(|pair| pair.0))
                } else {
                    read(a, &parts_at(b, end, half)[0], own(|pair| pair.1))
                }
            });
        }
    };
    let (d, over) = way_apart((a, x), (b, y), own_ends, band);
    let Some((near_a, far_a)) = run_beside(a, x, (d, over), band) else {
        return false;
    };
    let Some((_, far_b)) = run_beside(b, y, (-d, over), band) else {
        return false;
    };
    far_a.is_none_or(|far| apart(&far, b)) && far_b.is_none_or(|far| b_apart(&far, &near_a))
}

/// `span`'s part beside `end`, `share` of it long in parameter, and the
/// rest of it.
fn parts_at<'a, T: geom::StoresFoot>(
    span: &Span<'a, T>,
    end: SpanEnd,
    share: T,
) -> [Span<'a, T>; 2] {
    let (t0, t1) = span.params();
    let (at, far) = match end {
        SpanEnd::Start => (t0 + (t1 - t0) * share, SpanEnd::Stop),
        SpanEnd::Stop => (t1 - (t1 - t0) * share, SpanEnd::Start),
    };
    [span.cut(end, at), span.cut(far, at)]
}

/// **The unit across a line through the one end that two spans share**, from `b`'s
/// side to `a`'s, and how far `a`'s own end there stands from `b`'s along it. The unit
/// halves the turn from the one's way into the end to the other's way out.
///
/// A part of `a` beside the end that runs on along it ([`runs_on`]), and a part of `b`
/// that runs on the other way, are at least as far apart as the sum of how far each
/// has run. So they stand within the band of each other only beside the end, each on
/// its own side.
///
/// **The two carriers' own ends there are not one point**, and `own_ends` says what is known
/// of how far one stands past the other.
fn way_apart<T: geom::StoresFoot>(
    (a, on_a): (&Span<'_, T>, SpanEnd),
    (b, on_b): (&Span<'_, T>, SpanEnd),
    own_ends: OwnEnds,
    band: Band,
) -> (Vec3<T>, T) {
    let out = |span: &Span<'_, T>, end: SpanEnd| {
        let (t0, t1) = span.params();
        match end {
            SpanEnd::Start => span.carrier().deriv(t0),
            SpanEnd::Stop => -span.carrier().deriv(t1),
        }
        .normalize()
    };
    let d = (out(a, on_a) - out(b, on_b)).normalize();
    let own = |span: &Span<'_, T>, end: SpanEnd| span.carrier().eval(span.end(end).0);
    let over = (own(a, on_a) - own(b, on_b)).dot(d);
    let over = match own_ends {
        OwnEnds::Certified => over.max(band.zero_width().at::<T>() * T::from_f64(-2.0)),
        OwnEnds::AsRead => over,
    };
    (d, over)
}

/// **The part of `span` beside `end` that [`runs_on`]**, and the rest of it, if any:
/// the whole, or the half of it, or the half of that. `None` where one no longer than
/// the escalation does not. Each span is halved by how it bends itself: a leg a few
/// escalations long beside one that bends sharply for its length would be halved to
/// nothing with it.
fn run_beside<'a, T: geom::StoresFoot>(
    span: &Span<'a, T>,
    end: SpanEnd,
    (d, over): (Vec3<T>, T),
    band: Band,
) -> Option<(Span<'a, T>, Option<Span<'a, T>>)> {
    let e = band.escalate_width().at::<T>();
    let half = T::from_f64(0.5);
    let (mut near, mut far, mut share) = (*span, None, half);
    while !runs_on(&near, end, (d, over), band) {
        if !halves(stretch(&near, near.params()), e) {
            return None;
        }
        let [beside, rest] = parts_at(span, end, share);
        (near, far, share) = (beside, Some(rest), share * half);
    }
    Some((near, far))
}

/// **Whether `span` runs on from `end` along the unit `d`, at every point of it**, and
/// past the band by its far end.
///
/// Where the two carriers' own ends there stand past each other along `d`, by `-over`
/// ([`way_apart`]), the spans can cross where the two have run that far between them,
/// which a sharp corner's do only far down the legs. So each has to have run it within
/// the escalation of its end ([`BesideRead::Joined`]). `over` is one number for the two:
/// `b` is read along `-d`, and stands from `a` along that by what `a` stands from `b`
/// along `d`.
fn runs_on<T: geom::StoresFoot>(
    span: &Span<'_, T>,
    end: SpanEnd,
    (d, over): (Vec3<T>, T),
    band: Band,
) -> bool {
    let along = match end {
        SpanEnd::Start => d,
        SpanEnd::Stop => -d,
    };
    let far = || run_along(span.carrier(), span.params(), along);
    any_past(BesideRead::RunsOn, [(BesideRead::Leaves, &far)], band) && {
        let long = stretch(span, span.params()) * T::from_f64(2.0);
        let near = far() * (band.escalate_width().at::<T>() / long);
        shown(BesideRead::Joined, near + over)
    }
}

/// [`least_run`] of the run `(l, r)` of `carrier` along the unit `d`, by its slope
/// at the middle. [`mod@super::apart`]'s parts read the same of a spline's control
/// net; this is any carrier's, a spiric's too, and one margin at the scalar for the
/// funnel to decide.
fn run_along<T: geom::StoresFoot>(carrier: &Curve3<T>, (l, r): (T, T), d: Vec3<T>) -> T {
    least_run(carrier, (l, r), carrier.deriv(geom::mid_param(l, r)).dot(d))
}

/// **The least metres that the run `(l, r)` of `carrier`, `l < r`, goes along a unit
/// direction**, `slope` being its velocity along that, metres per parameter, at the
/// run's middle or at either end of it.
///
/// With `h` the run's length in the parameter and `A` a bound on `|C″|` over it, it is
/// `(slope − ½·A·h)·h`. Read at the middle, the slope stays above the bracket at every
/// point of the run, so where that is positive every point goes on along the direction.
/// Read at an end, the points `u` of the parameter from it have gone
/// `u·slope − ½·A·u²` at least, which is concave in `u` and zero at that end: where it
/// is positive for the whole run, no other point of the run is back at the end's height.
/// `A` is infinite over a crease, where the velocity may jump, and nothing is shown there.
pub fn least_run<T: geom_core::SpanLocate>(carrier: &Curve3<T>, (l, r): (T, T), slope: T) -> T {
    let h = (r - l).abs();
    let turn = geom::carrier_speed::accel_hi_over(carrier, (l, r)) * h * T::from_f64(0.5);
    (slope - turn) * h
}

/// **The parts of `span` none of which meets itself**, in order, each the
/// next's start: two points of one within the band of each other have all
/// of the part between them there ([`parts`], which reads a spline's
/// control nets). Whether the span meets itself is then whether two of its
/// parts meet anywhere but at the cut between them. A line and a turn of a
/// conic or a spiric are each one part, which their closed forms show.
///
/// # Errors
///
/// [`PartsUnread`] where a spline is not shown to be made of such parts.
pub fn parts_that_run_on<T: geom::StoresFoot>(
    span: &Span<'_, T>,
    band: Band,
) -> Result<Vec<(T, T)>, PartsUnread> {
    match span.carrier().kind() {
        CurveKind::Line | CurveKind::Circle | CurveKind::Ellipse | CurveKind::Spiric => {
            Ok(vec![span.params()])
        }
        CurveKind::Nurbs | CurveKind::Periodic => parts(span, band),
    }
}

/// [`apart_past_ends`] of the points of `a`, whose start and stop are
/// `shared` or not.
pub(super) fn past_ends<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    shared: [bool; 2],
    on: Option<OnFace<'_, '_, T>>,
    band: Band,
) -> bool {
    let ends = a.params();
    let spare = band.escalate_width().at::<T>() * T::lit(SPARE);
    let floor = spare * T::from_f64(0.25);
    let clear = |t: T, by: T| {
        let q = a.carrier().eval(t);
        point_clear(b, q, by, band)
    };
    let bare = |(t, shared): (T, bool)| !shared && !clear(t, T::zero());
    if [ends.0, ends.1].into_iter().zip(shared).any(bare) {
        return false;
    }
    let walk = bisect([(Shares::WHOLE, shared)], |(shares, held)| {
        let run = shares.of(ends);
        let piece = Piece::new(a, run);
        if clear_of(&piece, b, on, band) {
            return Step::Settled;
        }
        let cut = |at: f64| {
            let [l, r] = shares.cut_at(at);
            Step::Halve([(l, [held[0], false]), (r, [false, held[1]])])
        };
        // A piece at the floor that holds a point clear by the spare is
        // itself clear, so no cut of it shows what it does not.
        let long = halves(piece.reach, floor);
        let past = shares
            .cuts(long)
            .and_then(|mut cuts| cuts.find(|cut| clear(param_at(cut.at, ends), spare)));
        match (past, held) {
            (Some(s), _) => cut(s.at),
            (None, [true, false] | [false, true])
                if on.is_some_and(|[_, on_b]| {
                    let sides = [Hand::Left, Hand::Right];
                    sides
                        .into_iter()
                        .any(|hand| keeps_a_side(a, run, (b, on_b), hand, band))
                }) =>
            {
                Step::Settled
            }
            (None, [false, false]) if long => shares.middle().map_or(Step::Stop(()), cut),
            (None, _) => Step::Stop(()),
        }
    });
    matches!(walk, Ok(None))
}

/// A side of an edge within its face, about the normal the surface gives.
#[derive(Clone, Copy)]
enum Hand {
    Left,
    Right,
}

/// A run of a span, as its two ends, its middle and what bounds it.
struct Piece<T: geom::StoresFoot> {
    ends: [Point3<T>; 2],
    middle: Point3<T>,
    /// The span's parameter at its middle.
    at: T,
    /// The most metres a point of it lies from its middle.
    reach: T,
    bend: Bend<T>,
}

/// What bounds how far a [`Piece`] stands off its chord.
enum Bend<T: geom::StoresFoot> {
    /// On a circle or an ellipse: `C″` at the middle, how far `C″` may turn
    /// from it on the piece, and `h²/8` for a piece of parameter length
    /// `h`. `C‴ = −C′` on both, no longer than the greatest speed on the
    /// piece, so the turn is at most the piece's reach. A height whose second
    /// derivative is at most `m` falls at most `m·h²/8` under its chord's.
    Turning { along: Vec3<T>, turn: T, over: T },
    /// On any other carrier: `m·h²/8`, `m` the most `|C″|` is on the piece.
    Within(T),
}

impl<T: geom::StoresFoot> Bend<T> {
    /// The most metres the piece falls under its chord along the unit `up`.
    fn fall(&self, up: Vec3<T>) -> T {
        match *self {
            Self::Turning { along, turn, over } => (along.dot(up) + turn).max(T::zero()) * over,
            Self::Within(sagitta) => sagitta,
        }
    }
}

impl<T: geom::StoresFoot> Piece<T> {
    fn new(span: &Span<'_, T>, (l, r): (T, T)) -> Self {
        let carrier = span.carrier();
        let reach = stretch(span, (l, r));
        let middle = geom::mid_param(l, r);
        let bend = match carrier.kind() {
            CurveKind::Circle | CurveKind::Ellipse => Bend::Turning {
                along: carrier.deriv2(middle),
                turn: reach,
                over: (r - l).powi(2) * T::from_f64(0.125),
            },
            CurveKind::Line | CurveKind::Spiric | CurveKind::Nurbs | CurveKind::Periodic => {
                let turning = geom::carrier_speed::accel_hi_over(carrier, (l, r));
                Bend::Within(turning * (r - l).powi(2) * T::from_f64(0.125))
            }
        };
        Self {
            ends: [carrier.eval(l), carrier.eval(r)],
            middle: carrier.eval(middle),
            at: middle,
            reach,
            bend,
        }
    }

    /// The surface's normal at the piece's middle, `on` its span's edge.
    fn up(&self, on: &EdgeOnFace<'_, T>) -> Option<Vec3<T>> {
        on.normal(self.at, self.middle)
    }

    /// The unit to the left of the piece's chord about `up`.
    fn left(&self, up: Vec3<T>) -> Vec3<T> {
        up.cross(self.ends[1] - self.ends[0]).normalize()
    }

    /// The least metres `self` stands over `other` along the unit `up`:
    /// between their nearest ends, less what each falls toward the other
    /// from its chord ([`Bend::fall`]).
    fn over(&self, other: &Self, up: Vec3<T>) -> T {
        let [p, q] = self.ends.map(|x| {
            let [c, d] = other.ends.map(|y| (x - y).dot(up));
            c.min(d)
        });
        p.min(q) - self.bend.fall(up) - other.bend.fall(-up)
    }

    /// The most metres `self` stands to one side or the other of `other`
    /// across a slab run along the chord of `along`, square to the surface at
    /// its middle, of normal `up` there. Any slab is sound: across it the two
    /// are at least as far apart as their nearest ends, less what each falls
    /// toward the other from its chord ([`Bend::fall`]). Its normal is read
    /// off a chord where `up` is known, and not off the way between the two:
    /// over enclosures a way shorter than the pieces are long names a
    /// direction too loosely to measure along. Without `up` there is only
    /// that way to read, less its part along the chord.
    fn across(&self, other: &Self, along: &Self, up: Option<Vec3<T>>) -> T {
        let over = up.map_or_else(
            || {
                let chord = (along.ends[1] - along.ends[0]).normalize();
                let way = self.middle - other.middle;
                (way - chord * way.dot(chord)).normalize()
            },
            |up| along.left(up),
        );
        self.over(other, over).max(self.over(other, -over))
    }

    /// Whether no point of `self` is within the band of one of `other`:
    /// the balls about their middles are clear, or the two lie on either
    /// side of a slab along the one's chord or the other's.
    fn clear_of(&self, other: &Self, on: Option<OnFace<'_, '_, T>>, band: Band) -> bool {
        let balls = || (self.middle - other.middle).norm() - self.reach - other.reach;
        let gaps: [(_, &dyn Fn() -> T); 3] = [
            (BesideRead::Balls, &balls),
            (BesideRead::Slab, &|| {
                self.across(other, self, on.and_then(|on| self.up(on[0])))
            }),
            (BesideRead::Slab, &|| {
                self.across(other, other, on.and_then(|on| other.up(on[1])))
            }),
        ];
        any_past(BesideRead::Clear, gaps, band)
    }
}

/// **Whether `b` reads `settled` all along**: it is halved until each part
/// of it does, or is no longer than `floor` and does not.
fn all_along<T: geom::StoresFoot>(
    b: &Span<'_, T>,
    floor: T,
    settled: impl Fn(&Piece<T>) -> bool,
) -> bool {
    let walk = bisect([b.params()], |run| {
        let part = Piece::new(b, run);
        if settled(&part) {
            Step::Settled
        } else if halves(part.reach, floor) {
            halved(run)
        } else {
            Step::Stop(())
        }
    });
    matches!(walk, Ok(None))
}

/// **Whether every point of `b` is more than `by` past the band from `q`**,
/// read by balls about the middles of its parts, down to the zero band long. Each
/// part's ball is as wide as the carrier runs on that part: at the slow end
/// of a long ellipse the whole carrier's speed would spend the budget.
fn point_clear<T: geom::StoresFoot>(b: &Span<'_, T>, q: Point3<T>, by: T, band: Band) -> bool {
    let floor = band.zero_width().at::<T>();
    let walk = bisect([b.params()], |(l, r)| {
        let part = stretch(b, (l, r));
        let gap = (b.carrier().eval(geom::mid_param(l, r)) - q).norm() - part - by;
        if any_past(BesideRead::Clear, [(BesideRead::Balls, &|| gap)], band) {
            Step::Settled
        } else if halves(part, floor) {
            halved((l, r))
        } else {
            Step::Stop(())
        }
    });
    matches!(walk, Ok(None))
}

/// **Whether a point of `b` is certainly no farther from `q` than the band's
/// escalation**, tried at the one place nearest it on a line or a circle: two
/// spans of which an end is there are not shown apart, and their nets would take
/// some two hundred readings to say so. `false` claims nothing.
fn in_reach<T: geom::StoresFoot>(b: &Span<'_, T>, q: Point3<T>, band: Band) -> bool {
    let ((t0, t1), carrier) = (b.params(), b.carrier());
    let geom::Nearest::At(foot) = carrier.nearest(q, geom::mid_param(t0, t1)) else {
        return false;
    };
    (carrier.eval(foot.max(t0).min(t1)) - q)
        .norm()
        .structure_ends()
        .is_some_and(|off| off.hi() <= band.escalate())
}

/// The most metres a point of the run `(l, r)` of `span` lies from its
/// middle, at the greatest speed on the run where the speed varies: on a
/// spline, whose nets bound the whole, the middle's and what `C″` can add
/// to it on the run, where that is less.
fn stretch<T: geom::StoresFoot>(span: &Span<'_, T>, (l, r): (T, T)) -> T {
    let carrier = span.carrier();
    let fastest = match carrier.kind() {
        CurveKind::Line | CurveKind::Circle => geom::carrier_speed::speed_sup(carrier),
        CurveKind::Ellipse | CurveKind::Spiric => {
            geom::carrier_speed::speed_sup_between(carrier, l, r)
        }
        CurveKind::Nurbs | CurveKind::Periodic => {
            let whole = span.speed_sup();
            let gains = geom::carrier_speed::accel_hi_over(carrier, (l, r)) * (r - l).abs();
            let here = carrier.deriv(geom::mid_param(l, r)).norm() + gains * T::from_f64(0.5);
            if geom_core::is_finite_length(here) {
                SupSpeed::new(here.min(whole.get()))
            } else {
                whole
            }
        }
    };
    reach(fastest, (l, r))
}

/// The run `(l, r)` cut at its middle.
fn halved<T: geom::StoresFoot>((l, r): (T, T)) -> Step<(T, T), ()> {
    let m = geom::mid_param(l, r);
    Step::Halve([(l, m), (m, r)])
}

/// **Whether every point of `piece` is past the band from `b`**, `on` as
/// [`apart_past_ends`]'s, read against parts of `b` as long as the
/// piece: one too long for the answer is the caller's to cut.
fn clear_of<T: geom::StoresFoot>(
    piece: &Piece<T>,
    b: &Span<'_, T>,
    on: Option<OnFace<'_, '_, T>>,
    band: Band,
) -> bool {
    all_along(b, piece.reach, |part| piece.clear_of(part, on, band))
}

/// **Whether the run `run` of `a` keeps to the side `hand` of `b` within
/// the face**: no point of it is past `b` on the other by the band's
/// escalation and a hundredth of it, read against every part of `b` within
/// two escalations of it. The run starts or ends on `b`, so one that reached
/// farther past `b` would first have passed through that reach. A piece no
/// longer than the escalation that does not read so ends the walk.
///
/// **Across `b` within the face** is square to the part of `b` and to the
/// surface's normal at its middle, one fixed direction for the part. So the
/// part is no longer than the normal turns [`TURN`] over
/// ([`EdgeOnFace::least_radius`]): what is past the part by `x` along the
/// surface is past it by `x·cos(TURN)` or more in that direction. A plane's
/// normal turns nowhere, and there the hundredth is nothing.
fn keeps_a_side<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    run: (T, T),
    (b, on_b): (&Span<'_, T>, &EdgeOnFace<'_, T>),
    hand: Hand,
    band: Band,
) -> bool {
    let e = band.escalate_width().at::<T>();
    let kept = |piece: &Piece<T>| {
        all_along(b, piece.reach, |part| {
            let far = || (piece.middle - part.middle).norm() - piece.reach - part.reach - e;
            let side = || {
                let Some(up) = part.up(on_b) else {
                    return poison();
                };
                let up = match hand {
                    Hand::Left => up,
                    Hand::Right => -up,
                };
                let turned = on_b.least_radius(part.middle, part.reach) * T::lit(TURN) - part.reach;
                turned.min(piece.over(part, part.left(up)) + e + e)
            };
            let gaps: [(_, &dyn Fn() -> T); 2] =
                [(BesideRead::Far, &far), (BesideRead::Side, &side)];
            any_past(BesideRead::Kept, gaps, band)
        })
    };
    let walk = bisect([run], |on_a| {
        let piece = Piece::new(a, on_a);
        if kept(&piece) {
            Step::Settled
        } else if halves(piece.reach, e) {
            halved(on_a)
        } else {
            Step::Stop(())
        }
    });
    matches!(walk, Ok(None))
}

/// Whether some of `gaps` reads past the band, asked in turn as the one
/// question `name`.
fn any_past<T: geom::StoresFoot, const N: usize>(
    name: BesideRead,
    gaps: [(BesideRead, &dyn Fn() -> T); N],
    band: Band,
) -> bool {
    let read = read_in_turn(name, gaps, |(name, gap)| {
        Ok::<_, Infallible>(attempt(name, Margin::of(gap()), band))
    });
    matches!(read, Ok(Ok(_)))
}

/// Whether `margin` is proved positive, as a proof's inequality with no band.
fn shown<T: geom::StoresFoot>(name: BesideRead, margin: T) -> bool {
    let read = read_in_turn(name, [margin], |margin| {
        let sign = geom_core::k_stats::prove(name, Margin::of(margin));
        Ok::<_, Infallible>(match sign.map_err(geom_core::Escalation::erased) {
            Ok(Sign::Positive) => Ok(Sign::Positive),
            Ok(_) => Err(Ended {
                ending: geom_core::k_stats::AttemptEnd::Unread,
                report: (),
            }),
            Err(open) => Err(Ended {
                ending: open.into(),
                report: (),
            }),
        })
    });
    matches!(read, Ok(Ok(_)))
}

/// Whether `margin` reads past the band, as one attempt of a question read
/// in turn.
fn attempt<T: geom::StoresFoot, A: MarginTerms>(
    name: BesideRead,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Sign, Ended<()>> {
    decide_positive(name, margin, band)
        .map(|()| Sign::Positive)
        .map_err(|cause| Ended {
            ending: cause.erased().into(),
            report: (),
        })
}
