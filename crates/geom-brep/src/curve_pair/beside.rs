//! Whether two spans that share an end stand apart past it.
//!
//! Two edges that leave one vertex stand within the band of each other
//! beside it, on every body, so [`super::meet`] may refuse them there: how
//! they leave the vertex is the corner's question and not the pair's. A
//! refusal does not say where along the spans it could not read, and one
//! about somewhere else must not be taken for one about the vertex. This
//! reads where.
//!
//! **The reading.** The first span is cut into pieces, each cut at a point
//! that reads clear of the second span by twice the band's escalation. A
//! piece is done where every point of it reads past the escalation from
//! the second span ([`clear_of`]). A piece none of whose shares
//! ([`SPLITS`]) is such a cut is a stretch where the two stand in the band
//! of each other. Where it holds an end the spans share it is that end's;
//! anywhere else it is a place they may meet, and the spans do not stand
//! apart. So how far the end's stretch runs is read off the two carriers,
//! and no length is chosen for it. The second escalation at a cut is what
//! a piece beside it has to spare, so the walk ends there.
//!
//! **Nothing crosses inside the end's stretch.** The shares are nine
//! points of it, and a cut asks for two escalations, so they alone would
//! not show an edge that crosses the other, leaves the band and comes back
//! before the cut. So the stretch is the end's only where the first span
//! is shown to keep to one side of the second all along it, never past it
//! by the escalation on the other ([`keeps_a_side`]). The two leave it at
//! the cut, two escalations off, on that side. What it still allows is a
//! pass over the second span less than the escalation deep, and a return
//! into the band on the side it left on, neither a crossing by the band.

use geom_core::bisect::{Step, bisect, reach};
use geom_core::k_stats::{Ended, read_in_turn};
use geom_core::{Band, Margin, Point3, Sign, Vec3};

use super::span::{Span, SpanEnd, halves};
use crate::dihedral::decide_positive;
use crate::half_angle::SPLITS;

/// **Whether `a` and `b` stand more than the band's escalation apart but
/// beside the ends they share** (module docs), `ends` naming each shared
/// end on `a` and on `b`. `false` where that is not shown: a stretch in
/// band away from every shared end, one that runs from one shared end to
/// another, one whose side is not kept, or a walk past its budget. The
/// spans lie in one plane, of normal `normal`.
pub fn apart_past_ends<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    ends: &[(SpanEnd, SpanEnd)],
    normal: Vec3<T>,
    band: Band,
) -> bool {
    let e = band.escalate_width().at::<T>();
    let shared = |which| ends.iter().any(|&(on_a, _)| on_a == which);
    let whole = (a.params(), [shared(SpanEnd::Start), shared(SpanEnd::Stop)]);
    let walk = bisect([whole], |((l, r), held): ((T, T), [bool; 2])| {
        if clear_of(&Piece::new(a, (l, r)), b, band) {
            return Step::Settled;
        }
        let cut = SPLITS
            .iter()
            .map(|&share| l + (r - l) * T::lit(share))
            .find(|&t| b.clear_by(a.carrier().eval(t), e, band));
        match (cut, held) {
            (Some(t), [at_l, at_r]) => {
                Step::Halve([((l, t), [at_l, false]), ((t, r), [false, at_r])])
            }
            (None, [true, false] | [false, true])
                if [normal, -normal]
                    .into_iter()
                    .any(|up| keeps_a_side(a, (l, r), b, up, band)) =>
            {
                Step::Settled
            }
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
    /// `h`. `C‴` is no longer than the greatest speed there, so the turn is
    /// at most the piece's reach. A height whose second derivative is at
    /// most `m` falls at most `m·h²/8` under its chord's.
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
        let reach = reach(geom::carrier_speed::speed_range(carrier).1, (l, r));
        let middle = geom::mid_param(l, r);
        let bend = if carrier.conic().is_some() {
            Bend::Turning {
                along: carrier.deriv2(middle),
                turn: reach,
                over: (r - l).powi(2) * T::from_f64(0.125),
            }
        } else {
            let curving = geom::carrier_speed::curvature_hi_over(carrier, (l, r));
            Bend::Within(curving * reach.powi(2) * T::from_f64(0.5))
        };
        Self {
            ends: [carrier.eval(l), carrier.eval(r)],
            middle: carrier.eval(middle),
            reach,
            bend,
        }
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

    /// Whether no point of `self` is within the band of one of `other`:
    /// the balls about their middles are clear, or the two lie on either
    /// side of a slab. The slab's normal is the way between the middles
    /// square to the one's chord or to the other's, and any normal is
    /// sound: along it the two are at least as far apart as their nearest
    /// ends, less what each falls toward the other from its chord
    /// ([`Bend::fall`]).
    fn clear_of(&self, other: &Self, band: Band) -> bool {
        let way = self.middle - other.middle;
        let balls = || way.norm() - self.reach - other.reach;
        let slab = |square_to: &Self| {
            let chord = square_to.ends[1] - square_to.ends[0];
            let across = way - chord * (way.dot(chord) / chord.norm_squared());
            let normal = across.normalize();
            self.over(other, normal)
        };
        let gaps: [(_, &dyn Fn() -> T); 3] = [
            ("curve_pair_beside_balls", &balls),
            ("curve_pair_beside_slab", &|| slab(self)),
            ("curve_pair_beside_slab", &|| slab(other)),
        ];
        any_past("curve_pair_beside_clear", gaps, band)
    }
}

/// **Whether every point of `piece` is past the band from `b`**: `b` is
/// halved until each part is clear of the piece, or is no longer than the
/// piece and is not. A longer piece than the gap allows is the caller's
/// to cut.
fn clear_of<T: geom::StoresFoot>(piece: &Piece<T>, b: &Span<'_, T>, band: Band) -> bool {
    let walk = bisect([b.params()], |(l, r)| {
        let part = Piece::new(b, (l, r));
        if piece.clear_of(&part, band) {
            Step::Settled
        } else if halves(part.reach, piece.reach) {
            let m = geom::mid_param(l, r);
            Step::Halve([(l, m), (m, r)])
        } else {
            Step::Stop(())
        }
    });
    matches!(walk, Ok(None))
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
    let halved = |(l, r): (T, T)| {
        let m = geom::mid_param(l, r);
        Step::Halve([(l, m), (m, r)])
    };
    let kept = |piece: &Piece<T>| {
        bisect([b.params()], |on_b| {
            let part = Piece::new(b, on_b);
            let far = || (piece.middle - part.middle).norm() - piece.reach - part.reach - e;
            let side = || {
                let left = up.cross(part.ends[1] - part.ends[0]).normalize();
                piece.over(&part, left) + e + e
            };
            let gaps: [(_, &dyn Fn() -> T); 2] = [
                ("curve_pair_beside_far", &far),
                ("curve_pair_beside_side", &side),
            ];
            if any_past("curve_pair_beside_kept", gaps, band) {
                Step::Settled
            } else if halves(part.reach, piece.reach) {
                halved(on_b)
            } else {
                Step::Stop(())
            }
        })
    };
    let walk = bisect([run], |on_a| {
        let piece = Piece::new(a, on_a);
        if matches!(kept(&piece), Ok(None)) {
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
    name: &'static str,
    gaps: [(&'static str, &dyn Fn() -> T); N],
    band: Band,
) -> bool {
    let read = read_in_turn(name, gaps, |(name, gap)| {
        let read = decide_positive(name, Margin::of(gap()), band);
        Ok::<_, core::convert::Infallible>(read.map(|()| Sign::Positive).map_err(|cause| {
            let ending = cause.into();
            Ended { ending, report: () }
        }))
    });
    matches!(read, Ok(Ok(_)))
}
