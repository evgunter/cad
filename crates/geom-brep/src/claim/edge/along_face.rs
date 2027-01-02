//! **Two edges read along the face**: how far one stands beside the other in
//! the face's own tangent plane, and to which side.
//!
//! Two edges that leave a point on two walls that touch there, each cut at
//! its own slope, lie in no common plane and on no wall that is square to
//! the face. Off the face they part as the walls do, and along it as their
//! slopes do, and a distance off a leaning plane adds the two. So the stand
//! along the face is read by itself: at a point of one edge, the way from its
//! foot on the other, taken square to that edge in the tangent plane of the
//! face there.
//!
//! The walk goes out from the point piece by piece. A side is open until the
//! edge stands off it the other way, past the band's zero of the other edge.
//! The first point past the band beside the other edge on a side still open
//! is the answer. Where no side is shown and the edge stays within the zero
//! beside the other while it leaves it along the normal, it is over it
//! ([`Stood::Over`]).

use super::*;

/// The pair, and the face whose normal says what is beside.
struct Along<'a, V: Real> {
    part: &'a EdgeRun<V>,
    against: &'a EdgeRun<V>,
    normals: Normals<V>,
    /// Metres of the face the two run over.
    length: V,
    band: Band,
}

/// A point of the edge read, against its foot on the other.
#[derive(Clone, Copy, Debug)]
struct Stand<V: Real> {
    foot: Foot<V>,
    /// How far it stands from the foot, and how much of that is to the
    /// foot's left along the face.
    gap: V,
    beside: V,
    /// How much of it is along the face's normal.
    above: V,
    /// How fast the stand beside changes along the edge read, by its heading
    /// alone.
    rate: V,
    /// The sine and the cosine the two edges run at.
    sine: V,
    ahead: V,
    /// How far the foot's heading stands from the face's normal, as the sine
    /// between them.
    square: V,
}

/// What a piece of the edge read keeps to: the range of its stand beside, and
/// the most it stands off the other edge.
#[derive(Clone, Copy, Debug)]
struct Kept<V> {
    beside: (V, V),
    most: V,
}

/// What the pieces so far leave open, and the most each was read off it.
#[derive(Clone, Copy, Debug)]
struct Open<V> {
    /// The left and the right, with the most a point stood off each its
    /// other way.
    sides: [Option<V>; 2],
    /// Neither, with the most a point stood beside.
    level: Option<V>,
    /// Where the side closed last stood off its other way.
    closed: Option<V>,
}

/// The pieces a walk may read. Two edges that bend alike are bounded as if
/// they bent apart, so a piece is some `√(zero/κ)` long while the two stand
/// within the zero. A curve that keeps within it of a rim of 1 m for 15 mm,
/// and then leaves it, takes more than [`PIECE_BUDGET`] at `1e-9`.
const PIECES: usize = 2 * PIECE_BUDGET;

const SIDES: [NonzeroSign; 2] = [NonzeroSign::Positive, NonzeroSign::Negative];

impl<V: StoresFoot<Value = V>> Along<'_, V> {
    fn stand(&self, share: u64, near: V) -> Option<Stand<V>> {
        let t = self.part.param(share);
        let q = self.part.carrier.eval(t);
        let foot = foot_on(self.against, q, near, self.band);
        let normal = self.normals.at(foot.at, self.length)?;
        let across = normal.cross(foot.heading);
        let (left, heading, way) = (across.normalize(), self.part.heading(t), q - foot.at);
        Some(Stand {
            foot,
            gap: way.norm(),
            beside: way.dot(left),
            above: way.dot(foot.heading.cross(left)),
            rate: heading.dot(left).abs(),
            sine: heading.cross(foot.heading).norm(),
            ahead: heading.dot(foot.heading),
            square: across.norm(),
        })
    }

    /// **What the piece from `lo` to `hi` keeps to**, read at its middle;
    /// `None` where it is too long to bound.
    ///
    /// While the piece stays in the foot's neighbourhood the foot moves at
    /// most twice as fast as the point does. Within `ℓ` of a point that
    /// stands `d` from its foot, the edges bending by `κ₁` and `κ₂`, the way
    /// between the two changes along the middle's left by at most
    /// `ℓ·r + κ₁ℓ²/2 + 2κ₂ℓ²`, `r` the heading's part along it: the foot
    /// leaves its own tangent by the last. The left itself turns with the
    /// foot's heading and the face, and moves the reading by that turn times
    /// the length of the way.
    fn kept(&self, mid: &Stand<V>, (lo, hi): (u64, u64), from: Point3<V>) -> Option<Kept<V>> {
        let two = V::integer(2);
        let run = ascending((self.part.param(lo), self.part.param(hi)));
        let ell = half_length(&self.part.carrier, run) + mid.foot.along.abs();
        let slack = two * ell + self.band.escalate_width().at::<V>();
        if !at_least(slack, (mid.foot.at - from).norm()) || !at_least(mid.square, half()) {
            return None;
        }
        let here = self.against.carrier.deriv(mid.foot.t).norm();
        let reach = two * (two * ell) / here;
        let window = (mid.foot.t - reach, mid.foot.t + reach);
        if !at_least(two * speeds_over(&self.against.carrier, window).0, here) {
            return None;
        }
        let bends = [
            bend_over(&self.part.carrier, run),
            bend_over(&self.against.carrier, window),
        ];
        if !at_least(half(), bends[1] * (mid.gap + ell)) {
            return None;
        }
        // The feet only move out over the piece.
        if !at_least(mid.ahead, (bends[0] + two * bends[1]) * ell) {
            return None;
        }
        let face = self
            .normals
            .over(mid.foot.at, two * ell, two * self.length)?;
        let turns = two * (face.turn + two * ell * bends[1]) / mid.square;
        let squared = ell.powi(2);
        let swing = ell * mid.rate
            + squared * (bends[0] * half() + two * bends[1])
            + (mid.gap + ell) * turns;
        Some(Kept {
            beside: (mid.beside - swing, mid.beside + swing),
            most: mid.gap + ell * mid.sine + squared * (bends[0] + bends[1]) * half(),
        })
    }

    /// Whether no point of the other edge is nearer to `q` than its foot,
    /// `gap` away. Along a curve of curvature at most `κ` none less than
    /// `π/κ` from the foot is.
    fn nearest(&self, share: u64, stand: &Stand<V>) -> Result<(), Unread> {
        let other = &self.against.carrier;
        let whole = self.against.params;
        let q = self.part.carrier.eval(self.part.param(share));
        let beside_foot = |span: (V, V)| {
            let length = V::integer(2) * half_length(other, span);
            at_least(V::integer(3), bend_over(other, span) * length)
        };
        if beside_foot(whole) {
            return Ok(());
        }
        let speed = geom::carrier_speed::speed_sup_between(other, whole.0, whole.1);
        let walked = other.point_walk(q, whole, speed, |piece| {
            let (lo, hi) = piece.span;
            if at_least(piece.gap - piece.reach, stand.gap)
                || beside_foot((lo.min(stand.foot.t), hi.max(stand.foot.t)))
            {
                geom::PieceStep::Settled
            } else if at_least(stand.gap, V::integer(4) * piece.reach) {
                geom::PieceStep::Stop(())
            } else {
                geom::PieceStep::Halve
            }
        });
        match walked {
            Ok(None) => Ok(()),
            Ok(Some(())) => Err(Unread::ComesBack),
            Err(_) => Err(Unread::Budget),
        }
    }
}

impl<V: Decide> Open<V> {
    /// What stays open over a piece `kept` to, its middle at `mid`; `None`
    /// where the piece is to be halved: nothing is proved over it, or
    /// something is neither proved nor closed at the middle. On a piece that
    /// is the `least` one read, what is not proved is closed. So is a side on
    /// one `short` against the way out that stands clear with neither side:
    /// at that pace no side is shown within the pieces a walk may read.
    fn after(
        self,
        kept: Option<Kept<V>>,
        mid: &Stand<V>,
        zero: V,
        (least, short): (bool, bool),
    ) -> Option<Self> {
        let within = kept.is_some_and(|kept| at_least(zero, kept.most));
        let widest = kept.map(|kept| kept.beside.0.abs().max(kept.beside.1.abs()));
        let level = self.level.is_some() && widest.is_some_and(|widest| at_least(zero, widest));
        let (mut proved, mut undecided) = (false, false);
        let mut next = self;
        for (side, open) in SIDES.into_iter().zip(&mut next.sides) {
            let Some(most) = open else { continue };
            let lowest = kept.map(|kept| match side {
                NonzeroSign::Positive => kept.beside.0,
                NonzeroSign::Negative => -kept.beside.1,
            });
            if lowest.is_some_and(|lowest| at_least(lowest, V::zero())) {
                proved = true;
            } else if within {
                proved = true;
                *most = kept.map_or(*most, |kept| most.max(kept.most));
            } else if !least
                && (at_least(zero, mid.gap)
                    || (!(short && level) && !at_least(V::zero(), mid.beside * side.unit::<V>())))
            {
                undecided = true;
            } else {
                *open = None;
                next.closed = Some(mid.gap);
            }
        }
        if let Some(most) = &mut next.level {
            match widest {
                Some(widest) if level => {
                    proved = true;
                    *most = most.max(widest);
                }
                _ if !least && at_least(zero, mid.beside.abs()) => undecided = true,
                _ => next.level = None,
            }
        }
        (proved && !undecided).then_some(next)
    }
}

/// Whether `part` is shown to either side of `against` by no more than the
/// band's zero, over the whole part where both run. It decides nothing.
pub(super) fn level<T: crate::ScalarLanes>(
    (part, against): (&EdgeRun<T::Value>, &EdgeRun<T::Value>),
    face: FaceAt<'_, T>,
    band: Band,
) -> bool {
    let zero = band.zero_width().at::<T::Value>();
    let length = T::Value::integer(2) * half_length(&part.carrier, part.params);
    let Some(normals) = Normals::of(face, against.start(), length) else {
        return false;
    };
    let along = Along {
        part,
        against,
        normals,
        length,
        band,
    };
    let Some(mut last) = along.stand(0, against.outward().0) else {
        return false;
    };
    let (mut at, mut step, mut stop) = (0, SHARES, SHARES);
    for _ in 0..PIECES {
        if at == stop {
            return true;
        }
        step = step.min(stop - at);
        let Some(mid) = along.stand(at + step / 2, last.foot.t) else {
            return false;
        };
        let kept = along.kept(&mid, (at, at + step), last.foot.at);
        let within = |kept: Kept<T::Value>| {
            let (lo, hi) = kept.beside;
            at_least(zero, lo.abs().max(hi.abs()))
        };
        if !kept.is_some_and(within) {
            if step < 4 || !at_least(zero, mid.beside.abs()) {
                return false;
            }
            step /= 2;
            continue;
        }
        let Some(end) = along.stand(at + step, mid.foot.t) else {
            return false;
        };
        if mid.foot.past || end.foot.past {
            stop = last_share((at, at + step), |share| {
                let stand = along.stand(share, last.foot.t);
                stand.is_some_and(|stand| !stand.foot.past)
            });
            continue;
        }
        at += step;
        step = step.saturating_mul(2);
        last = end;
    }
    false
}

/// **Two edges in no common plane, read along the face** (module docs).
///
/// # Errors
///
/// [`EdgeSideRefusal`]: a stand beside in the band where no side is shown,
/// and what the walk could not read.
pub(super) fn along_the_face<T: crate::ScalarLanes>(
    (part, against, told): (&EdgeRun<T::Value>, &EdgeRun<T::Value>, NonzeroSign),
    face: FaceAt<'_, T>,
    band: Band,
) -> Result<Walked<T::Value>, EdgeSideRefusal> {
    let zero = band.zero_width().at::<T::Value>();
    let past = band.escalate_width().at::<T::Value>();
    let length = T::Value::integer(2) * half_length(&part.carrier, part.params);
    let along = Along {
        part,
        against,
        normals: Normals::of(face, against.start(), length).ok_or(Unread::Wall)?,
        length,
        band,
    };
    let stand = |share, near| along.stand(share, near).ok_or(Unread::Wall);
    let mut open = Open {
        sides: [Some(T::Value::zero()); 2],
        level: Some(T::Value::zero()),
        closed: None,
    };
    // The most the part stands off the other edge, and where it first stands
    // clear of it with nothing beside.
    let mut most = T::Value::zero();
    let mut over_at = None;
    let mut last = stand(0, against.outward().0)?;
    let (mut at, mut step, mut stop) = (0, SHARES, SHARES);
    let mut why = Unread::Budget;
    for _ in 0..PIECES {
        if at == stop {
            why = Unread::BothWays;
            break;
        }
        step = step.min(stop - at);
        let share = at + step / 2;
        let mid = stand(share, last.foot.t)?;
        let kept = along.kept(&mid, (at, at + step), last.foot.at);
        // A piece from the point is within the zero while it is a share of it
        // long, however far apart the two edges leave.
        let run = (part.param(at), part.param(at + step));
        let least = step < 4
            || at_least(
                zero,
                T::Value::integer(64) * half_length(&part.carrier, run),
            );
        let Some(next) = open.after(kept, &mid, zero, (least, step < at / 64)) else {
            step /= 2;
            if least {
                why = Unread::BothWays;
                break;
            }
            continue;
        };
        let end = stand(at + step, mid.foot.t)?;
        if mid.foot.past || end.foot.past {
            stop = last_share((at, at + step), |share| {
                along
                    .stand(share, last.foot.t)
                    .is_some_and(|stand| !stand.foot.past)
            });
            continue;
        }
        open = next;
        most = kept.map_or(most, |kept| most.max(kept.most));
        for (share, stand) in [(share, mid), (at + step, end)] {
            for (side, open) in SIDES.into_iter().zip(open.sides) {
                if let Some(other_way) = open
                    && at_least(stand.beside * side.unit::<T::Value>(), past)
                {
                    along.nearest(share, &stand)?;
                    // question-mark: not-a-search — the first point past the band is the known one.
                    let (side, margin) = stands_clear(stand.beside, told, band)?;
                    // question-mark: not-a-search — what the part up to that point stands the other way.
                    one_sided(other_way, band)?;
                    return Ok(Walked::Read {
                        upto: stop,
                        found: Some(Found {
                            stands: Stood::Beside(side),
                            at: part.param(share),
                            floor: stand.gap,
                            margin,
                        }),
                    });
                }
            }
            if over_at.is_none()
                && let Some(beside) = open.level
                && at_least(stand.gap, past + past / T::Value::integer(16))
            {
                over_at = Some((share, stand, beside));
            }
        }
        // On a plane an edge is over another as far as it runs, and on any
        // other face where the two first stand clear.
        let flat = along.normals.flat();
        if open.sides.iter().all(Option::is_none)
            && (open.level.is_none() || (over_at.is_some() && !flat))
        {
            why = Unread::BothWays;
            break;
        }
        at += step;
        step = step.saturating_mul(2);
        last = end;
    }
    let ended = at == stop;
    match over_at {
        Some((share, stand, beside))
            if !along.normals.flat() || (ended && open.level.is_some()) =>
        {
            along.nearest(share, &stand)?;
            let (_, margin) = stands_clear(stand.above, told, band)?;
            over(open.level.filter(|_| ended).unwrap_or(beside), band)?;
            Ok(Walked::Read {
                upto: stop,
                found: Some(Found {
                    stands: Stood::Over,
                    at: part.param(share),
                    floor: stand.gap,
                    margin,
                }),
            })
        }
        None if ended && at_least(past, most) => Ok(Walked::Read {
            upto: stop,
            found: together(most, band)?,
        }),
        _ => {
            // A stand in the band is what refused it, where one is.
            over(last.beside, band)?;
            if let Some(stood) = open.closed {
                one_sided(stood, band)?;
            }
            Err(why.into())
        }
    }
}

#[cfg(test)]
#[path = "along_face/rows.rs"]
mod rows;
