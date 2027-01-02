//! **The link at a point inside a line edge** ([`EdgeLink`]), and the one
//! question that only an edge's link is asked: the least offset along a
//! segment ([`EdgeLink::lowest_on`]).

use geom_core::{Band, Decide, Point3, Real, Sign, UnitVec3, Vec3};

use super::metric::{self, Distance, Reading};
use super::{Link, LinkRead, LinkRefusal, Round, TouchUnread, holds_a_box, signed};

/// **The link at a point inside a line edge** ([`Link::on_edge`]): each of its
/// sectors is a half-plane that the edge's line bounds, so the boundary near
/// the point is the faces' planes and that one line.
pub struct EdgeLink<T: Decide> {
    link: Link<T>,
    /// The edge's line, through the link's point.
    line: geom::Line<T>,
}

impl<T: Decide> EdgeLink<T> {
    /// `link`, whose every sector is a half-plane that the line `along`
    /// through its point bounds.
    pub(super) fn of(link: Link<T>, along: Vec3<T>) -> Self {
        let line = geom::Line {
            origin: link.point(),
            dir: UnitVec3::along(along),
        };
        Self { link, line }
    }

    /// The link itself: what any link is asked, a point's offset among it.
    pub fn link(&self) -> &Link<T> {
        &self.link
    }

    /// **The lowest [`Link::offset`] along the segment `x0`–`x1`**, over
    /// a finite closed-form candidate set, with no sampling.
    ///
    /// Along the segment, `x(t) = x0 + t·(x1 − x0)`, the distance from
    /// the boundary is the least of the distances from the cone's
    /// half-planes, each convex. A half-plane's distance is its plane's where
    /// `x` stands over it and the edge's line's elsewhere, each squared a
    /// quadratic in `t`, and it is C1, so where the two meet nothing turns.
    /// Off the material the offset is the distance, lowest at an end or at a
    /// piece's nearest point (a plane's nearest is its crossing, where the
    /// boundary is met); in it the offset is minus the distance, lowest at an
    /// end or where two planes stand equally far. So the candidates are:
    /// - the ends, each plane's crossing, and the line's nearest point;
    /// - where two planes stand equally far, the two roots of their
    ///   offsets equal and opposed.
    ///
    /// Every candidate is a real point of the segment, read in full by
    /// [`Link::reading`], so the least value read is a value the segment
    /// takes, and no candidate the minimum is not at can pull it down.
    /// A candidate whose parity refuses takes the membership of a read
    /// candidate inside the ball its distance clears (nothing of the
    /// boundary is in it), read through the door as the read point's
    /// signed distance from the ball's sphere; it refuses the
    /// segment only where no read candidate is that near.
    ///
    /// Over a box a root may have no place: its divisor holds zero, and the
    /// members that do not vanish it have the root. Nothing is read there, and
    /// [`past_lost_roots`] takes the low end down by what such roots can hide.
    /// A turned edge parallel to a face has one for no more than rounding, so
    /// reading the whole segment instead would refuse it.
    ///
    /// **Its record is empty where it read nothing in band**
    /// ([`geom_core::k_stats::step`]): the least is the answer, and the places
    /// read for it are the route. A box reads no place that it loses, and its
    /// members read each. A refusal, or any reading in band, keeps the whole
    /// record.
    ///
    /// **Its derivative** is the envelope's ([`geom::StoresFoot::found`]).
    /// Each candidate is read with its root along the segment held fixed,
    /// since moving the root of a least moves the least at second order
    /// only, and the least's tangent is the least candidate's: at a point
    /// scalar the first listed of those tied, as `T::min` keeps the first,
    /// and at an enclosure the hull of every one that can be the least.
    /// Only a dual reads for a tangent, and what it decides there moves no
    /// value and no refusal.
    ///
    /// What a candidate's own tangent is, `b` a nearest plane's offset
    /// differentiated at the fixed root and `a` its run along the segment:
    /// - one plane nearest, or the line alone: the distance's own derivative;
    /// - two planes whose runs are decidedly opposite (a kink the segment
    ///   crosses): `λ·b_i + (1 − λ)·b_j`, `λ = a_j / (a_j − a_i)`, the tie's
    ///   own motion;
    /// - a tie in which a plane's run is not decided, or at an end of the
    ///   segment runs into it: that plane alone counts too, as `b`;
    /// - of several that count so, the first listed, which is one side's
    ///   derivative. The `f64` tangent that carries both slopes, which Ev
    ///   ratified on #8890, makes each side's exact
    ///   (`work/atrest/an-f64-dual-tangent-carries-left-and-right-slopes.md`);
    /// - a candidate whose own side refused: the same, on the side it took;
    /// - a root that is an enclosure of some width: that root's own
    ///   tangent and the piece's, by the chain rule, since no one point of
    ///   it can be held. It encloses the derivative;
    /// - a root that a box leaves without a place, where the least may be
    ///   there: the pieces' own derivatives over the whole segment.
    ///
    /// The line is nearest together with a plane only where the plane's
    /// half-plane ends, and there the two are one smooth distance, the plane's.
    ///
    /// # Errors
    ///
    /// A candidate's refusal of [`Link::offset`] that no nearer reading
    /// settles, or a link with no wedge.
    pub fn lowest_on(&self, on: (Point3<T>, Point3<T>), band: Band) -> Result<T, LinkRefusal>
    where
        T: geom::StoresFoot,
    {
        let (least, _) = geom_core::k_stats::step(
            LEAST_OF_EVERY_MEMBER,
            || geom_core::k_stats::rests_undecided(|| self.least_along(on, band)),
            |(least, undecided)| least.is_ok() && !undecided,
        );
        least
    }

    /// [`EdgeLink::lowest_on`]'s reading, every place it reads on the record.
    pub(super) fn least_along(
        &self,
        (x0, x1): (Point3<T>, Point3<T>),
        band: Band,
    ) -> Result<T, LinkRefusal>
    where
        T: geom::StoresFoot,
    {
        let run = Run {
            edge: self,
            x0,
            x1,
            along: x1 - x0,
            band,
        };
        let rd = Reading::carried_out(band);
        let (ts, lost) = run.roots();
        let mut read: Vec<Candidate<T>> = Vec::new();
        let mut refused: Vec<(T, Point3<T>, T, LinkRefusal)> = Vec::new();
        for t in ts {
            if t.is_poison() || !t.is_bounded() {
                continue;
            }
            let x = run.at(t);
            match self.link.reading(x, rd) {
                Ok((d, held)) => {
                    let v = signed(d, held);
                    read.push(Candidate { t, x, v, held, d });
                }
                Err(why) => refused.push((
                    t,
                    x,
                    self.link
                        .distance(x, rd)
                        .ok_or(LinkRefusal::Unread(TouchUnread::Corrupt))?,
                    why,
                )),
            }
        }
        for (t, x, d, why) in refused {
            let held = read.iter().find_map(|c| {
                let ball = Round::sphere(x, d, true);
                let inside = Distance::at(&ball, c.x)
                    .and_then(|o| metric::sign_as(LinkRead::OffsetBall, o, band))
                    == Some(Sign::Negative);
                if inside { c.held } else { None }
            });
            if held.is_none() {
                return Err(why);
            }
            let v = signed(d, held);
            read.push(Candidate { t, x, v, held, d });
        }
        let least = read.iter().map(|c| c.v).reduce(T::min);
        // Whether `v` is past the least, so that its tangent is nobody's:
        // structure, and a saving alone (`T::min` drops it either way).
        let past = |v: T| least.is_some_and(|m| (v - m).structure_positive());
        // A candidate's offset with its envelope tangent, its root `t`
        // held fixed.
        let envelope = |c: &Candidate<T>, v: T, t: T| {
            if t.point_value().is_none() || past(v) {
                return c.v;
            }
            let x = run.at(t);
            run.tie(x, c.d, v, c.held != Some(true)).unwrap_or_else(|| {
                let Some(d) = self.link.distance(x, rd) else {
                    unreachable!("a link with no wedge refused at its first candidate")
                };
                signed(d, c.held)
            })
        };
        let least = read
            .iter()
            .map(|c| {
                let [v, _] = T::found([c.v, c.t].map(T::without_tangent), |[v, t]| {
                    [envelope(c, v, t), c.t]
                });
                v
            })
            .reduce(T::min)
            .ok_or(LinkRefusal::Unread(TouchUnread::Corrupt))?;
        let (value, owed) = past_lost_roots(least, &lost);
        // The least may be at a lost root, where its tangent is that of a
        // piece nearest there, the root held fixed: somewhere on the segment.
        let [value] = T::found([value.without_tangent()], |_| {
            let x = x0 + run.along * whole();
            let hull = owed.into_iter().fold(least, |all, piece| {
                all.enclosure_hull(match piece {
                    Piece::Plane(j) => self.off_plane(j, x),
                    Piece::Line => (x - self.line.foot(x)).norm(),
                })
            });
            [hull]
        });
        Ok(value)
    }

    /// How far `x` stands out of sector `j`'s plane.
    fn off_plane(&self, j: usize, x: Point3<T>) -> T {
        let s = &self.link.cone.sectors[j];
        s.outward.dot(x - s.apex)
    }
}

/// Why [`EdgeLink::lowest_on`]'s answer rests on none of the places it reads.
const LEAST_OF_EVERY_MEMBER: &str =
    "the least encloses every member's, whichever places it is read at (`past_lost_roots`)";

/// A segment's whole parameter; no number at a scalar that holds points.
fn whole<T: Decide>() -> T {
    T::zero().enclosure_hull(T::one())
}

/// The segment that [`EdgeLink::lowest_on`] is asked of.
struct Run<'e, T: Decide> {
    edge: &'e EdgeLink<T>,
    x0: Point3<T>,
    x1: Point3<T>,
    /// `x1 − x0`.
    along: Vec3<T>,
    band: Band,
}

impl<T: Decide> Run<'_, T> {
    /// The segment's place at `t`, held to it. Its end is `x1`: `x0 + along` is
    /// that a rounding off, and over a box as wide as both ends together.
    /// Of two places that tie, the rounding can say which one's tangent a
    /// dual takes: each is one side's slope.
    fn at(&self, t: T) -> Point3<T> {
        let t = t.max(T::zero()).min(T::one());
        if t.point_value() == Some(1.0) {
            self.x1
        } else {
            self.x0 + self.along * t
        }
    }

    /// Where along the segment its least can be, and the roots that a box
    /// leaves without a place.
    fn roots(&self) -> (Vec<T>, LostRoots<T>) {
        let two = T::from_f64(2.0);
        let (edge, e, span) = (self.edge, self.along, whole::<T>());
        // Each plane's offset from `x(t)`, as `[t, 1]`.
        let planes: Vec<[T; 2]> = (0..edge.link.cone.sectors.len())
            .map(|j| {
                [
                    edge.link.cone.sectors[j].outward.dot(e),
                    edge.off_plane(j, self.x0),
                ]
            })
            .collect();
        // Each piece's squared distance from `x(t)`, as `[t², t, 1]`, and its
        // nearest point.
        let (w, u) = (self.x0 - edge.line.origin, edge.line.dir.get());
        let (wp, ep) = (w - u * u.dot(w), e - u * u.dot(e));
        let line = [ep.norm_squared(), two * wp.dot(ep), wp.norm_squared()];
        let pieces = planes
            .iter()
            .enumerate()
            .map(|(j, &[o1, o0])| {
                let square = [o1.powi(2), two * o0 * o1, o0.powi(2)];
                (Piece::Plane(j), square, -o0 / o1)
            })
            .chain([(Piece::Line, line, -line[1] / (two * line[0]))]);
        // Both ends are always read: `past_lost_roots` rests on it.
        let mut ts = vec![T::zero(), T::one()];
        let mut lost = LostRoots {
            nearest: Vec::new(),
            ties: Vec::new(),
        };
        // Whether a box leaves a root without a place. A quotient is poison
        // only where its divisor is zero at every member, and no member has a
        // root there. At a scalar that holds points a root with no place is no
        // root.
        let placeless = |t: T| holds_a_box::<T>() && !t.is_bounded() && !t.is_poison();
        for (piece, [a, b, c], t) in pieces {
            ts.push(t);
            if placeless(t) {
                lost.nearest.push(LostNearest {
                    piece,
                    bend: a,
                    range: c + span * (b + a * span),
                });
            }
        }
        // The greatest of a convex quadratic over the segment is an end's.
        let top = |[o1, o0]: [T; 2]| o0.powi(2).max((o0 + o1).powi(2));
        for (i, &[a1, a0]) in planes.iter().enumerate() {
            for (j, &[b1, b0]) in planes.iter().enumerate().skip(i + 1) {
                let tie = -(a0 - b0) / (a1 - b1);
                ts.extend([tie, -(a0 + b0) / (a1 + b1)]);
                // The planes nearest a point of the material each have it on
                // their inner side, so of the two roots only this one is a
                // tie there, where some place on the segment can have it.
                if placeless(tie) && !geom_core::structure_nonzero(a0 - b0 + span * (a1 - b1)) {
                    let sum = a0 + b0;
                    lost.ties.push(LostTie {
                        planes: [i, j],
                        drop: (a1 - b1).abs() * sum.abs().max((sum + a1 + b1).abs()),
                        top: top([a1, a0]).min(top([b1, b0])),
                    });
                }
            }
        }
        (ts, lost)
    }

    /// Whether a reading joins two points: decided within the band's zero,
    /// or, for a segment of points, in band, since rounding cannot part what
    /// the band does not. An enclosure read in band stands for points the band
    /// does not join, so it joins nothing.
    fn joined(&self, d: Distance<T>) -> bool {
        match metric::sign_as(LinkRead::OffsetTie, d, self.band) {
            Some(Sign::Zero) => true,
            None => [self.x0, self.x1]
                .iter()
                .all(|p| [p.x, p.y, p.z].iter().all(|v| v.point_value().is_some())),
            Some(_) => false,
        }
    }

    /// **The value `v` with a tie's tangent, where planes tie at `x`**, a point
    /// of a root held fixed that stands `d` from the boundary ("Its
    /// derivative", [`EdgeLink::lowest_on`]); `None` where no two are nearest.
    fn tie(&self, x: Point3<T>, d: T, v: T, outside: bool) -> Option<T>
    where
        T: geom::StoresFoot,
    {
        let link = &self.edge.link;
        let rd = Reading::carried_out(self.band);
        // A plane is nearest where its foot is on the sphere of the distance
        // and on its half.
        let nearest: Vec<usize> = (0..link.cone.sectors.len())
            .filter(|&j| {
                let s = &link.cone.sectors[j];
                let foot = x - s.outward * self.edge.off_plane(j, x);
                let on_sphere = Distance::at(&Round::sphere(x, d, true), foot)
                    .unwrap_or_else(|| Distance::apart(x, foot));
                self.joined(on_sphere)
                    && s.wedges
                        .iter()
                        .any(|&w| link.wedge(s, w, x, rd).1 != Some(false))
            })
            .collect();
        if nearest.len() < 2 {
            return None;
        }
        let (start, end) = (
            self.joined(Distance::apart(x, self.x0)),
            self.joined(Distance::apart(x, self.x1)),
        );
        let runs: Vec<(T, T, Option<Sign>)> = nearest
            .iter()
            .map(|&j| self.plane_run(j, x, outside))
            .collect();
        let point = |w: &T| w.point_value().is_some();
        let mut admissible = Vec::new();
        for (i, &(oi, ai, si)) in runs.iter().enumerate() {
            let alone = match si {
                None | Some(Sign::Zero) => true,
                Some(Sign::Positive) => start,
                Some(Sign::Negative) => end,
            };
            if alone && point(&oi) {
                let [alone] = T::found([v.without_tangent()], |_| [oi]);
                admissible.push(alone);
            }
            for &(oj, aj, sj) in &runs[i + 1..] {
                let opposite = matches!(
                    (si, sj),
                    (Some(Sign::Positive), Some(Sign::Negative))
                        | (Some(Sign::Negative), Some(Sign::Positive))
                );
                if opposite && [oi, oj, ai, aj].iter().all(point) {
                    // `λ`, held fixed as the root is.
                    let lambda = aj / (aj - ai);
                    let [tie, _] = T::found([v, lambda].map(T::without_tangent), |[_, l]| {
                        [oi * l + oj * (T::one() - l), lambda]
                    });
                    admissible.push(tie);
                }
            }
        }
        // All of the value `v`, so the first listed.
        admissible.into_iter().reduce(T::max)
    }

    /// Plane `j`'s own offset at `x`, outside the material or not (the point
    /// held still, its tangent the plane's own derivative), its run along the
    /// segment, and that run's decided sign.
    fn plane_run(&self, j: usize, x: Point3<T>, outside: bool) -> (T, T, Option<Sign>) {
        let s = &self.edge.link.cone.sectors[j];
        // The plane's signed offset, smooth through contact, read on the side
        // the reading stands.
        let side = metric::sign_over(
            LinkRead::Plane,
            Distance::of(x, s.apex, s.outward),
            Reading::carried_out(self.band),
        );
        let run = metric::sign_as(
            LinkRead::OffsetTie,
            Distance::of(x + self.along, x, s.outward),
            self.band,
        );
        let (off, along) = (self.edge.off_plane(j, x), s.outward.dot(self.along));
        match (side, outside) {
            (Some(Sign::Negative), true) | (Some(Sign::Positive), false) => {
                (-off, -along, run.map(Sign::flip))
            }
            _ => (off, along, run),
        }
    }
}

/// A candidate that [`EdgeLink::lowest_on`] read.
struct Candidate<T: Real> {
    /// Its root along the segment.
    t: T,
    /// Its point.
    x: Point3<T>,
    /// Its offset.
    v: T,
    /// The side it is read on: its own ([`Link::reading`]), or where that
    /// refused a nearer candidate's.
    held: Option<bool>,
    /// Its distance from the boundary.
    d: T,
}

/// What an edge's link reads a segment against: a sector's plane, by the
/// sector's index, or the edge's line.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Plane(usize),
    Line,
}

/// **The roots of [`EdgeLink::lowest_on`] that a box leaves without a place**:
/// the quotient that gives each divides by an enclosure that holds zero.
struct LostRoots<T> {
    nearest: Vec<LostNearest<T>>,
    ties: Vec<LostTie<T>>,
}

/// A piece's nearest point that a box leaves without a place.
#[derive(Clone, Copy)]
struct LostNearest<T> {
    piece: Piece,
    /// The leading coefficient of its squared distance.
    bend: T,
    /// Its squared distance over the whole segment.
    range: T,
}

/// Where two planes stand equally far, which a box leaves without a place.
struct LostTie<T> {
    planes: [usize; 2],
    /// At least how much less one's squared distance runs than the other's
    /// there.
    drop: T,
    /// At least the squared distance there.
    top: T,
}

/// **The least over a segment, from the least `least` of the offsets read and
/// the roots `lost`**: its enclosure over the box, and the pieces at whose
/// roots a member's least may be. No sign is decided here and no point read:
/// the low end goes down by what the lost roots can hide, and nothing refuses.
///
/// **It answers for every place that the box loses**, and
/// [`EdgeLink::lowest_on`] leaves its places off the record on that word. A
/// member's least is at an end of the segment, at a piece's nearest point, or
/// at a tie of two planes. Outside the material it is at no tie alone, since
/// there the nearer of two pieces changes, and inside it is at no piece's
/// nearest point alone.
///
/// The two bounds rest on [`Run::roots`]: both ends are read, and every
/// nearest point and every tie that has no place is in `lost`.
///
/// Write `G` for the square of a member's distance from the boundary along the
/// segment, of length one in its parameter: the least over the half-planes,
/// each one's square convex and C1.
///
/// **Inside, `G ≤ M² + Σ drop`**, `M` the depth read, 0 where none is. Walk
/// from `G`'s greatest point towards an end. Between kinks `G`'s slope only
/// grows, and at a kink, a tie, it falls by the difference of the two runs (of
/// the steepest pair, where more tie). The walk is done at a tie that is read,
/// at the end and at the boundary, with `G ≤ M²`. Every kink before that is a
/// lost tie, passed once. So the slope is nowhere under `−Σ drop`, and `G`
/// comes down by no more. `G` is also at most the greatest `top` or `M²`, since
/// its greatest point is a lost tie or a read place. A tie whose `top` is under
/// `M²` is on no walk.
///
/// **Outside, `G ≥ least² − Σ bend`.** `G` is least at some piece's nearest
/// point. Where that is lost, follow the piece's square to the segment's end,
/// going on with the line's square where a plane's foot leaves its half, and
/// never back. What is followed is smooth, never under `G`, and turns along
/// each piece at twice its `bend`. So it rises by no more than `Σ bend`, up to
/// an end or to the line where its nearest point is read, which is then behind
/// it and no farther. A piece that stays farther than `least` is on no walk,
/// and one that stays nearer than the bound is nowhere nearest.
///
/// Where the low ends of `least` and of `least² − Σ bend` are positive, no
/// member has an inside, and that bound is the answer. Otherwise the inside's is
/// given too. A scalar that holds points has no lost root and is given `least`
/// back, so the choice is not one that a member could make otherwise.
fn past_lost_roots<T: Decide>(least: T, lost: &LostRoots<T>) -> (T, Vec<Piece>) {
    let square = least.powi(2);
    let below = |x: T, y: T| (y - x).structure_positive();
    let (outside, inside) = (least.structure_positive(), (-least).structure_positive());
    let mut near: Vec<LostNearest<T>> = lost
        .nearest
        .iter()
        .copied()
        .filter(|root| !inside && !below(square, root.range))
        .collect();
    let owed = |near: &[LostNearest<T>]| near.iter().map(|root| root.piece).collect::<Vec<_>>();
    let bent = |near: &[LostNearest<T>]| near.iter().fold(square, |sum, root| sum - root.bend);
    let floor = bent(&near);
    if outside && below(T::zero(), floor) {
        near.retain(|root| !below(root.range, floor));
        if near.is_empty() {
            return (least, Vec::new());
        }
        return (least.enclosure_hull(bent(&near).sqrt()), owed(&near));
    }
    let mut owed = owed(&near);
    let depth = (-least).max(T::zero()).powi(2);
    let (mut fall, mut top) = (depth, depth);
    for tie in lost.ties.iter().filter(|tie| !below(tie.top, depth)) {
        fall = fall + tie.drop;
        top = top.max(tie.top);
        owed.extend(tie.planes.map(Piece::Plane));
    }
    if owed.is_empty() {
        return (least, owed);
    }
    (least.enclosure_hull(-fall.min(top).sqrt()), owed)
}

#[cfg(test)]
mod tests {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;

    use super::{LostNearest, LostRoots, LostTie, Piece, past_lost_roots};

    /// **Each term of the bound on lost roots** ([`past_lost_roots`]), given
    /// the roots by hand: a nearest point outside takes the square down by its
    /// `bend`, a tie inside takes it up by its `drop` and to no more than its
    /// `top`, a root that no member's least can be at gives nothing, and where
    /// a nearest point may reach the boundary the ties inside count too.
    #[test]
    fn each_lost_root_takes_the_least_down_by_its_own_term() {
        let of = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
        let near = |bend: f64, lo: f64, hi: f64| LostNearest {
            piece: Piece::Line,
            bend: of(0.0, bend),
            range: of(lo, hi),
        };
        let tie = |drop: f64, top: f64| LostTie {
            planes: [0, 1],
            drop: of(0.0, drop),
            top: of(0.0, top),
        };
        let (out, inside, level) = (of(0.5, 0.6), of(-0.6, -0.5), of(-0.1, 0.1));
        let of_nearest = |nearest| LostRoots {
            nearest,
            ties: vec![],
        };
        let of_ties = |ties| LostRoots {
            nearest: vec![],
            ties,
        };
        let meets = LostRoots {
            nearest: vec![near(0.3, 0.0, 1.0)],
            ties: vec![tie(0.04, 1.0)],
        };
        let two = vec![near(0.05, 0.0, 1.0), near(0.04, 0.0, 1.0)];
        let alone = |bend, lo, hi| of_nearest(vec![near(bend, lo, hi)]);
        let tied = |drop, top| of_ties(vec![tie(drop, top)]);
        for (what, least, lost, low, owed) in [
            ("none", out, of_ties(vec![]), 0.5, 0),
            ("a nearest point", out, alone(0.09, 0.0, 1.0), 0.4, 1),
            ("two of them", out, of_nearest(two), 0.4, 2),
            ("one farther off", out, alone(0.09, 0.5, 1.0), 0.5, 0),
            ("one nearer than any", out, alone(0.09, 0.0, 0.1), 0.5, 0),
            ("a tie, read outside", out, tied(0.13, 1.0), 0.5, 0),
            (
                "a nearest point that may meet the boundary, and a tie",
                out,
                meets,
                -0.2,
                3,
            ),
            ("a tie", inside, tied(0.13, 1.0), -0.7, 2),
            (
                "two ties",
                inside,
                of_ties(vec![tie(0.1, 1.0), tie(0.03, 1.0)]),
                -0.7,
                4,
            ),
            ("a tie under its top", inside, tied(0.13, 0.4225), -0.65, 2),
            ("a tie less deep", inside, tied(0.13, 0.2), -0.6, 0),
            (
                "a nearest point, inside",
                inside,
                alone(0.09, 0.0, 1.0),
                -0.6,
                0,
            ),
            ("a tie, at the boundary", level, tied(0.03, 1.0), -0.2, 2),
        ] {
            let (got, pieces) = past_lost_roots(least, &lost);
            assert!(
                (got.lo() - low).abs() < 1e-12 && (got.hi() - least.hi()).abs() < 1e-12,
                "{what}: [{}, {}], not [{low}, {}]",
                got.lo(),
                got.hi(),
                least.hi()
            );
            assert_eq!(pieces.len(), owed, "{what}: the pieces owed");
        }
    }
}
