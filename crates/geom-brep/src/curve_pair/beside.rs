//! Whether two spans that share an end stand apart past it.
//!
//! Two edges that leave one vertex stand within the band of each other
//! beside it, on every body, so [`super::meet`] may refuse them there: how
//! they leave the vertex is the corner's question and not the pair's. A
//! refusal does not say where along the spans it could not read, and one
//! about somewhere else must not be taken for one about the vertex. This
//! reads where.
//!
//! **The reading.** Each span is read against the other. It is cut into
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
//! of the other touches it there, however near a shared end that is.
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
//! the end's only where one of two readings shows that it does not.
//!
//! *The spans part at the corner* ([`parts`]). They leave it along units `u`
//! and `v`, and the points `s` and `t` metres along them stand at least
//! `m·|u − v|/2` apart, `m` the greater of the two, less what each span
//! turns off its unit: `κs²/2` for one that curves at most `κ`. Where each
//! turns by less than `|u − v|/2` on its own stretch, `κs` less than that,
//! what they turn off is less than what they part by, however far along
//! each is: they meet at the corner and nowhere else on the two stretches. The rest of either span is
//! shown past the escalation from all of the other. It asks for no plane.
//!
//! *The span keeps to one side of the other* all along the stretch, never
//! past it by the escalation on its other side ([`keeps_a_side`]). It reads
//! spans that leave the corner along one tangent, and asks for a plane that
//! holds both. What it still allows is a pass over the other span less than
//! the escalation deep, and a return into the band on the side it left on,
//! neither a crossing by the band.

use geom::CurveKind;
use geom_core::bisect::{Step, bisect, reach};
use geom_core::k_stats::{Ended, read_in_turn};
use geom_core::{Band, Margin, Point3, Sign, Vec3};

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
        /// Two pieces stand farther apart than a side is asked of them.
        Far,
        /// A piece keeps to one side of the other.
        Side,
        /// A piece keeps to its side or stands far, whichever reading
        /// answers.
        Kept,
        /// A span turns less beside an end than the two part there.
        Turn,
        /// A span's stretch beside an end is short of halfway to another
        /// end the two share.
        Halfway,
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
/// not shown to be its corner's, or a walk past its budget. `plane` is the
/// normal of a plane that holds both spans, where one is known: without it,
/// two that leave a shared end along one tangent are not read there.
pub fn apart_past_ends<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    ends: &[(SpanEnd, SpanEnd)],
    plane: Option<Vec3<T>>,
    band: Band,
) -> bool {
    let turned: Vec<_> = ends.iter().map(|&(on_a, on_b)| (on_b, on_a)).collect();
    past_ends(a, b, ends, plane, band) && past_ends(b, a, &turned, plane, band)
}

/// [`apart_past_ends`] of the points of `a`.
fn past_ends<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    ends: &[(SpanEnd, SpanEnd)],
    plane: Option<Vec3<T>>,
    band: Band,
) -> bool {
    let shared = [SpanEnd::Start, SpanEnd::Stop].map(|end| ends.iter().any(|&(x, _)| x == end));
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
            (None, [true, false] | [false, true]) => {
                let end = if held[0] {
                    SpanEnd::Start
                } else {
                    SpanEnd::Stop
                };
                let sided = |up| keeps_a_side(a, run, b, up, band);
                if parts(a, (run, end), b, ends, band)
                    || plane.is_some_and(|up| sided(up) || sided(-up))
                {
                    Step::Settled
                } else {
                    Step::Stop(())
                }
            }
            (None, [false, false]) if halves(piece.reach, floor) => cut(geom::mid_param(l, r)),
            (None, [true, true] | [false, false]) => Step::Stop(()),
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
    /// On any other carrier: `κ·ℓ²/8`, over a run of length `ℓ` curving at
    /// most `κ`.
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
                let curving = geom::carrier_speed::curvature_hi_over(carrier, (l, r));
                Bend::Within(curving * reach.powi(2) * T::from_f64(0.5))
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
/// middle, at the greatest speed on the run where the speed varies.
fn stretch<T: geom::StoresFoot>(span: &Span<'_, T>, (l, r): (T, T)) -> T {
    let carrier = span.carrier();
    let fastest = match carrier.kind() {
        CurveKind::Line | CurveKind::Circle => geom::carrier_speed::speed_sup(carrier),
        CurveKind::Ellipse | CurveKind::Spiric | CurveKind::Nurbs | CurveKind::Periodic => {
            geom::carrier_speed::speed_sup_between(carrier, l, r)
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
/// one plane of normal `plane` where it is known, read against parts of `b` as long as the
/// piece: one too long for the answer is the caller's to cut.
fn clear_of<T: geom::StoresFoot>(
    piece: &Piece<T>,
    b: &Span<'_, T>,
    plane: Option<Vec3<T>>,
    band: Band,
) -> bool {
    all_along(b, piece.reach, |part| piece.clear_of(part, plane, band))
}

/// **Whether the run `run` of `a`, from its end `end`, meets `b` at no point
/// of the stretch beside an end that `b` shares but at the corner itself**
/// (module docs, "The spans part at the corner"). `b`'s own stretch is read
/// by the same rule in its own turn.
///
/// Each end of `b` that shares `end` is read by how the two turn. Any other
/// that `a` shares is another corner, and both stretches stay short of
/// halfway to it by the escalation.
///
/// How the two part is an angle, metered by how far the middle of `a` stands
/// from the corner.
fn parts<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    (run, end): ((T, T), SpanEnd),
    b: &Span<'_, T>,
    ends: &[(SpanEnd, SpanEnd)],
    band: Band,
) -> bool {
    let ((corner, u), long) = (leaving(a, end), stretch(a, run) * T::from_f64(2.0));
    let turn = geom::carrier_speed::curvature_hi_over(a.carrier(), run) * long;
    let (t0, t1) = a.params();
    let arm = (a.carrier().eval(geom::mid_param(t0, t1)) - corner).norm();
    let reads = |name, gap: T| any_past(name, [(name, &|| gap)], band);
    ends.iter().all(|&(_, on_b)| {
        let (other, v) = leaving(b, on_b);
        if ends.contains(&(end, on_b)) {
            let part = (u - v).norm() * T::from_f64(0.5);
            reads(BesideRead::Turn, (part - turn) * arm)
        } else {
            let apart = (other - corner).norm();
            reads(BesideRead::Halfway, apart - long * T::from_f64(2.0))
        }
    })
}

/// The end `end` of a span and the unit along which the span leaves it.
fn leaving<T: geom::StoresFoot>(span: &Span<'_, T>, end: SpanEnd) -> (Point3<T>, Vec3<T>) {
    let (t0, t1) = span.params();
    let (t, along) = match end {
        SpanEnd::Start => (t0, T::one()),
        SpanEnd::Stop => (t1, -T::one()),
    };
    let (point, rate) = span.carrier().ders1(t);
    (point, (rate * along).normalize())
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
        let read = decide_positive(name, Margin::of(gap()), band);
        Ok::<_, core::convert::Infallible>(read.map(|()| Sign::Positive).map_err(|cause| {
            let ending = cause.erased().into();
            Ended { ending, report: () }
        }))
    });
    matches!(read, Ok(Ok(_)))
}
