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
//! nine shares of it ([`SPLITS`]). A piece with no such share is a stretch
//! where the two may stand in the band of each other. Where it runs from an
//! end the spans share to a point shown past the escalation it is that
//! end's; anywhere else it is halved, down to pieces so short that one of
//! them left unread is a place the spans may meet, and they do not stand
//! apart. So how far the end's stretch runs is read off the two carriers,
//! and no length is chosen for it.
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
//! **One span against itself** is two spans of one curve: the parts of it
//! that run on ([`parts_that_run_on`]), none of which meets itself, read
//! against each other. Two parts beside each other share the cut between
//! them as an end.

use core::convert::Infallible;

use geom::{Curve3, CurveKind};
use geom_core::bisect::{Step, bisect, reach};
use geom_core::k_stats::{Ended, read_in_turn};
use geom_core::{Band, Margin, MarginTerms, Point3, Sign, SupSpeed, Vec3};

use super::apart::{NotApart, PartsUnread, least_way, parts};
use super::span::{Span, SpanEnd, halves};
use crate::dihedral::decide_positive;
use crate::half_angle::SPLITS;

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
        /// A span runs on past the line between it and the one it leaves
        /// a shared end with.
        Leaves,
        /// The same, as the question its one reading answers.
        RunsOn,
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

/// **Whether `a` and `b` stand more than the band's escalation apart but
/// beside the ends they share** (module docs), `ends` naming each shared
/// end on `a` and on `b`. `false` where that is not shown: an end that is
/// not shared or a stretch away from every shared end not read past the
/// escalation, a stretch from one shared end to another, one whose side is
/// not kept, or a walk past its budget. `plane` is the normal of a plane that
/// holds both spans, where one is known: without it, two that leave a shared
/// end along one tangent are not read there. Of two that share no end it is
/// only a direction that the slabs between their pieces stand along, any of
/// which is sound.
pub fn apart_past_ends<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    ends: &[(SpanEnd, SpanEnd)],
    plane: Option<Vec3<T>>,
    band: Band,
) -> bool {
    let shared = |on: fn(&(SpanEnd, SpanEnd)) -> SpanEnd| {
        [SpanEnd::Start, SpanEnd::Stop].map(|which| ends.iter().any(|pair| on(pair) == which))
    };
    match ends {
        [] => stand_apart(a, b, plane, band),
        ends if parted_by_lines(a, b, ends, plane, band) => true,
        _ => {
            let (on_a, on_b) = (shared(|pair| pair.0), shared(|pair| pair.1));
            named_ends_clear(a, b, on_a, band)
                && named_ends_clear(b, a, on_b, band)
                && past_ends(a, b, on_a, plane, band)
                && past_ends(b, a, on_b, plane, band)
        }
    }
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

/// **Whether `a` and `b` stand past the escalation all along**, no end of
/// theirs shared: by their control nets ([`least_way`]), and by the walk
/// ([`past_ends`]) where one has none, the spiric above all, or where there
/// is no plane to stand the strips between the nets in.
fn stand_apart<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    plane: Option<Vec3<T>>,
    band: Band,
) -> bool {
    let nets = plane.map_or(Err(NotApart::Unread), |normal| {
        least_way(a, b, normal, band)
    });
    match nets {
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
                && past_ends(a, b, [false; 2], plane, band)
        }
    }
}

/// **Whether a line through each shared end parts the two spans beside
/// it, and the rest of each stands past the band of the other**: the
/// cheap reading of a corner whose sides leave along two directions, or
/// run on through it. The parts beside an end are halved until a line
/// parts them ([`leave_apart`]). A span whose two ends are both the one end
/// they share, as a whole turn's are its seam's, is read half by half.
/// `false` claims nothing: two spans that leave an end along one ray have no
/// such line.
fn parted_by_lines<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    ends: &[(SpanEnd, SpanEnd)],
    plane: Option<Vec3<T>>,
    band: Band,
) -> bool {
    let half = T::from_f64(0.5);
    let apart = |a: &Span<'_, T>, b: &Span<'_, T>| stand_apart(a, b, plane, band);
    match *ends {
        [(x, y)] => {
            if leave_apart((a, x), (b, y), band) {
                return true;
            }
            let e = band.escalate_width().at::<T>();
            let mut share = half;
            loop {
                let ([near_a, far_a], [near_b, far_b]) =
                    (parts_at(a, x, share), parts_at(b, y, share));
                if leave_apart((&near_a, x), (&near_b, y), band) {
                    return apart(&far_a, b) && apart(&far_b, &near_a);
                }
                let long = |span: &Span<'_, T>| halves(stretch(span, span.params()), e);
                if !(long(&near_a) && long(&near_b)) {
                    return false;
                }
                share = share * half;
            }
        }
        [(x, y), (z, w)] if x != z && y != w => {
            let ([at_x, at_z], [at_y, at_w]) = (parts_at(a, x, half), parts_at(b, y, half));
            parted_by_lines(&at_x, &at_y, &[(x, y)], plane, band)
                && parted_by_lines(&at_z, &at_w, &[(z, w)], plane, band)
                && apart(&at_x, &at_w)
                && apart(&at_z, &at_y)
        }
        // One span is closed at the end they share: a half of it has one.
        [(x, y), (z, w)] if x == z && y != w => {
            let read = |end| {
                let [part, _] = parts_at(b, end, half);
                parted_by_lines(a, &part, &[(x, end)], plane, band)
            };
            read(y) && read(w)
        }
        [(x, y), (z, w)] if x != z && y == w => {
            parted_by_lines(b, a, &[(y, x), (w, z)], plane, band)
        }
        _ => false,
    }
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

/// **Whether a line through the one end they share stands between two
/// spans**: each runs on along the one unit `d`, away from the end and
/// from the other, at every point of it. Their distance is then at least
/// the sum of how far each has run along `d`, so they stand within the
/// band of each other only beside the end, each on its own side, and each
/// one's far end is past the band. `d` halves the turn from the one's way
/// into the end to the other's way out.
fn leave_apart<T: geom::StoresFoot>(
    (a, on_a): (&Span<'_, T>, SpanEnd),
    (b, on_b): (&Span<'_, T>, SpanEnd),
    band: Band,
) -> bool {
    let out = |span: &Span<'_, T>, end: SpanEnd| {
        let (t0, t1) = span.params();
        match end {
            SpanEnd::Start => span.carrier().deriv(t0),
            SpanEnd::Stop => -span.carrier().deriv(t1),
        }
        .normalize()
    };
    let d = (out(a, on_a) - out(b, on_b)).normalize();
    let runs = |span: &Span<'_, T>, end: SpanEnd, d: Vec3<T>| {
        let along = match end {
            SpanEnd::Start => d,
            SpanEnd::Stop => -d,
        };
        let far = || run_along(span.carrier(), span.params(), along);
        any_past(BesideRead::RunsOn, [(BesideRead::Leaves, &far)], band)
    };
    runs(a, on_a, d) && runs(b, on_b, -d)
}

/// The least metres the run `(l, r)` of `carrier` goes along the unit `d`,
/// were each point of it to go on at the least rate any does: positive only
/// where every one of them goes on. [`mod@super::apart`]'s parts read the same
/// of a spline's control net; this is any carrier's, a spiric's too, and one
/// margin at the scalar for the funnel to decide.
fn run_along<T: geom::StoresFoot>(carrier: &Curve3<T>, (l, r): (T, T), d: Vec3<T>) -> T {
    let h = (r - l).abs();
    let turn = geom::carrier_speed::accel_hi_over(carrier, (l, r)) * h * T::from_f64(0.5);
    (carrier.deriv(geom::mid_param(l, r)).dot(d) - turn) * h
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
fn past_ends<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    shared: [bool; 2],
    plane: Option<Vec3<T>>,
    band: Band,
) -> bool {
    let (t0, t1) = a.params();
    let spare = band.escalate_width().at::<T>() * T::lit(SPARE);
    let floor = spare * T::from_f64(0.25);
    let clear = |t: T, by: T| {
        let q = a.carrier().eval(t);
        point_clear(b, q, by, band)
    };
    let bare = |(t, shared): (T, bool)| !shared && !clear(t, T::zero());
    if [t0, t1].into_iter().zip(shared).any(bare) {
        return false;
    }
    // A piece is a pair of shares of the span: a cut taken of the piece's own
    // parameters would double an enclosure's width at each level.
    let at = |share: T| t0 + (t1 - t0) * share;
    let whole = ((T::zero(), T::one()), shared);
    let walk = bisect([whole], |((l, r), held): ((T, T), [bool; 2])| {
        let run = (at(l), at(r));
        let piece = Piece::new(a, run);
        if clear_of(&piece, b, plane, band) {
            return Step::Settled;
        }
        let cut = |s: T| {
            let [at_l, at_r] = held;
            Step::Halve([((l, s), [at_l, false]), ((s, r), [false, at_r])])
        };
        let past = SPLITS
            .iter()
            .map(|&share| l + (r - l) * T::lit(share))
            .find(|&s| clear(at(s), spare));
        match (past, held) {
            (Some(s), _) => cut(s),
            (None, [true, false] | [false, true])
                if plane.is_some_and(|normal| {
                    [normal, -normal]
                        .into_iter()
                        .any(|up| keeps_a_side(a, run, b, up, band))
                }) =>
            {
                Step::Settled
            }
            (None, [false, false]) if halves(piece.reach, floor) => cut(geom::mid_param(l, r)),
            (None, _) => Step::Stop(()),
        }
    });
    matches!(walk, Ok(None))
}

/// A run of a span, as its two ends, its middle and what bounds it.
struct Piece<T: geom::StoresFoot> {
    ends: [Point3<T>; 2],
    middle: Point3<T>,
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
            reach,
            bend,
        }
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
    /// across a slab run along the chord of `along`. Any slab is sound:
    /// across it the two are at least as far apart as their nearest ends,
    /// less what each falls toward the other from its chord
    /// ([`Bend::fall`]). Where both lie in the plane of normal `plane` the
    /// slab's normal is read off the chord, since over enclosures a way
    /// between the two that is shorter than the pieces are long names a
    /// direction too loosely to measure along. With no plane it is that way,
    /// squared to the chord.
    fn across(&self, other: &Self, along: &Self, plane: Option<Vec3<T>>) -> T {
        let up = plane.map_or_else(
            || {
                let chord = (along.ends[1] - along.ends[0]).normalize();
                let way = self.middle - other.middle;
                (way - chord * way.dot(chord)).normalize()
            },
            |plane| along.left(plane),
        );
        self.over(other, up).max(self.over(other, -up))
    }

    /// Whether no point of `self` is within the band of one of `other`:
    /// the balls about their middles are clear, or the two lie on either
    /// side of a slab along the one's chord or the other's.
    fn clear_of(&self, other: &Self, plane: Option<Vec3<T>>, band: Band) -> bool {
        let balls = || (self.middle - other.middle).norm() - self.reach - other.reach;
        let gaps: [(_, &dyn Fn() -> T); 3] = [
            (BesideRead::Balls, &balls),
            (BesideRead::Slab, &|| self.across(other, self, plane)),
            (BesideRead::Slab, &|| self.across(other, other, plane)),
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

/// **Whether every point of `piece` is past the band from `b`**, the two in
/// one plane of normal `plane` where one is known, read against parts of `b`
/// as long as the piece: one too long for the answer is the caller's to cut.
fn clear_of<T: geom::StoresFoot>(
    piece: &Piece<T>,
    b: &Span<'_, T>,
    plane: Option<Vec3<T>>,
    band: Band,
) -> bool {
    all_along(b, piece.reach, |part| piece.clear_of(part, plane, band))
}

/// **Whether the run `run` of `a` keeps to one side of `b`**, the one `b`
/// has on its left about `up`: no point of it is past `b` on the other by
/// the band's escalation, read against every part of `b` within two
/// escalations of it. The run starts or ends on `b`, so one that reached
/// farther past `b` would first have passed through that reach. A piece no
/// longer than the escalation that does not read so ends the walk.
fn keeps_a_side<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    run: (T, T),
    b: &Span<'_, T>,
    up: Vec3<T>,
    band: Band,
) -> bool {
    let e = band.escalate_width().at::<T>();
    let kept = |piece: &Piece<T>| {
        all_along(b, piece.reach, |part| {
            let far = || (piece.middle - part.middle).norm() - piece.reach - part.reach - e;
            let side = || piece.over(part, part.left(up)) + e + e;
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
