//! **No edge of a spheroid's face meets another but at a vertex**, which its
//! measure asks: the sum over a hole that crosses its face's outline is a
//! number, and the measure of nothing.
//!
//! **What it shows and what it leaves.** Loops that meet nowhere are nested
//! or beside each other, whole. Which of the two they are is the
//! validator's to read, at a vertex of each (`topo`'s `one_region`), and
//! with this one vertex tells it. Edges of one loop are asked alike, since
//! a face of one loop has nothing else to be read against. Edges of two
//! loops that share a vertex meet at it, and refuse.
//!
//! **How.** Each edge is a circle's arc on the sphere ([`super::carried`]).
//! Two whose reaches about their middles leave a distance between them are
//! apart. Otherwise two arcs are apart where a plane has them on its two
//! sides, or one of them in it and the other on a side. The planes asked are
//! the two arcs' own circles', and those that stand square to an arc at its
//! two ends, which part two arcs of one circle. Where none does it, the arcs
//! are halved in turn. Arcs that are apart are straighter by halves and come
//! to such a plane. Arcs that meet never do. They refuse where one is seen
//! to pass through the other, or where they run out of the pairs that are
//! given them.
//!
//! Two edges of a loop that share a vertex are on circles that meet at most
//! once more, and are asked whether that is on both ([`Stretch::part_once`]),
//! or are asked by their pieces where the two circles all but agree.
//! Two that share both of their vertices have nothing left to meet at.
//!
//! **In whose metres.** The least height of an arc over a plane is read on
//! the sphere, exactly, so its sign is the arc's side. Over the rate at
//! which that height grows along the spheroid itself, square to the plane's
//! section, it is a distance on the spheroid, to first order. That is the
//! one the band is asked of. On a flat spheroid the height alone may be a
//! ten-thousandth of it.

use geom_core::{Band, Decide, Margin, Real, Sign, Vec3};

use super::super::{SphereFaceRead, classify_as};
use super::{OnSphere, Stretch};
use crate::props::{LoopEdge, PropsCheck, PropsError};

/// The pairs of pieces that two edges are read by at most. Nearly all take
/// the sixteen that they start as, and two at twelve ε some hundred.
// work-bound: cap — two edges that these do not show apart refuse the face's measure
const PAIRS: usize = 256;

/// The pieces that every edge is read in at least: none is over a quarter
/// turn, so each is on one side of a plane square to it at an end.
// work-bound: construction — how finely an edge is first cut
const PIECES: u32 = 4;

/// What a pair that no plane parts is counted as, every plane having been
/// asked of it and whether it is a crossing: some 18 µs at an enclosure,
/// where most take two.
// work-bound: unspendable — no loop: what a pair is counted as
const HALVED: usize = 9;

/// The parts of an arc that are asked whether they pass through another.
// work-bound: construction — a crossing that these do not show is asked of the arcs' halves
const NARROWED: usize = 5;

/// The refusal of two edges that meet.
const MEET: PropsError = PropsError::SphereLoop {
    what: SphereFaceRead::EdgesApart.key(),
};

/// A circle's arc on the unit sphere.
#[derive(Clone, Copy)]
struct Arc<T: Real> {
    n: Vec3<T>,
    u: Vec3<T>,
    v: Vec3<T>,
    height: T,
    radius: T,
    mid: T,
    half: T,
    /// Out from the circle's axis to its middle, and its direction there.
    out: Vec3<T>,
    on: Vec3<T>,
}

/// The plane `x·n = at`.
#[derive(Clone, Copy)]
struct Plane<T: Real> {
    n: Vec3<T>,
    at: T,
}

impl<T: Real> Arc<T> {
    /// It over the turn of `2·half` about `mid`.
    fn over(self, mid: T, half: T) -> Self {
        let (cos, sin) = (mid.cos(), mid.sin());
        Self {
            mid,
            half,
            out: self.u * cos + self.v * sin,
            on: self.v * cos - self.u * sin,
            ..self
        }
    }

    /// Its two halves.
    fn halves(self) -> [Self; 2] {
        let half = self.half * T::from_f64(0.5);
        [self.mid - half, self.mid + half].map(|mid| self.over(mid, half))
    }

    /// Its middle.
    fn middle(&self) -> Vec3<T> {
        self.at(self.out)
    }

    /// Its circle's point in the direction `out` from the axis.
    fn at(&self, out: Vec3<T>) -> Vec3<T> {
        self.n * self.height + out * self.radius
    }

    /// Its two ends, the lesser parameter's first.
    fn tips(&self) -> [Vec3<T>; 2] {
        let (cos, sin) = (self.half.cos(), self.half.sin());
        [-sin, sin].map(|sin| self.at(self.out * cos + self.on * sin))
    }

    /// It in so many pieces of one turn that each is a quarter's at most.
    fn pieces(self) -> impl Iterator<Item = Self> {
        let half = self.half / T::integer(PIECES);
        let from = self.mid - self.half;
        (0..PIECES).map(move |i| self.over(from + half * T::integer(2 * i + 1), half))
    }

    /// Its first quarter turn from an end, or as much as it has, and what is
    /// left of it, which may be the other end alone.
    fn quarter_from(self, end: usize) -> [Self; 2] {
        let near = self.half.min(T::pi() * T::from_f64(0.25));
        let left = (self.half - near).max(T::zero());
        let inward = |turn: T| if end == 0 { turn } else { -turn };
        [
            self.over(self.mid - inward(self.half - near), near),
            self.over(self.mid + inward(near), left),
        ]
    }

    /// How far a point of it is from its middle, at most.
    fn reach(&self) -> T {
        T::from_f64(2.0) * self.radius * (self.half * T::from_f64(0.5)).sin()
    }

    /// Its circle's plane.
    fn plane(&self) -> Plane<T> {
        Plane {
            n: self.n,
            at: self.height,
        }
    }

    /// The planes along its circle's axis that are square to it at its two
    /// ends, each with it below.
    fn ends(&self) -> [Plane<T>; 2] {
        let (cos, sin) = (self.half.cos(), self.half.sin());
        [self.on, -self.on].map(|on| Plane {
            n: on * cos - self.out * sin,
            at: T::zero(),
        })
    }

    /// Its least height over `plane`, and its least depth under it. Over
    /// `|δ| ≤ half` the height is `C·cos δ + D·sin δ` and a constant, whose
    /// least is at an end, or `−√(C² + D²)` where the turn holds that.
    fn clear_of(&self, plane: Plane<T>) -> [T; 2] {
        let level = self.height * self.n.dot(plane.n) - plane.at;
        let (cos, sin) = (self.half.cos(), self.half.sin());
        let (by_cos, by_sin) = (
            self.radius * self.out.dot(plane.n),
            self.radius * self.on.dot(plane.n),
        );
        let least = |level: T, by_cos: T| {
            let end = by_cos * cos - by_sin.abs() * sin;
            let foot = -(by_cos.powi(2) + by_sin.powi(2)).sqrt();
            let holds = by_sin.abs() * cos - by_cos.abs() * sin;
            level + by_cos.select_le_zero(holds.select_le_zero(foot, end), end)
        };
        [least(level, by_cos), least(-level, -by_cos)]
    }
}

impl<T: Real> Plane<T> {
    /// How far `x` is over it.
    fn under(&self, x: Vec3<T>) -> T {
        x.dot(self.n) - self.at
    }
}

/// An edge's arc, and its vertices' tags in the order of its parameter.
struct Edge<T: Real> {
    arc: Arc<T>,
    tags: [u32; 2],
}

/// **The vertex that two edges of a loop share alone**: which end of each it
/// is.
fn shared(p: [u32; 2], q: [u32; 2]) -> Option<[usize; 2]> {
    let at = |v: u32| q.iter().position(|&w| w == v);
    match (at(p[0]), at(p[1])) {
        (Some(_), Some(_)) if p[0] != p[1] => None,
        (Some(j), _) => Some([0, j]),
        (None, j) => j.map(|j| [1, j]),
    }
}

impl<T: Decide> Stretch<T> {
    /// An edge that the sphere reads, over the sphere's radius.
    #[expect(
        clippy::disallowed_methods,
        reason = "a carried circle's centre and axes, about the sphere's own centre: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn arc(self, e: &LoopEdge<T>) -> Result<Edge<T>, PropsError> {
        let conic = e.carrier.conic().ok_or(PropsError::Defect {
            what: "a spheroid's edge carried back as no circle",
        })?;
        let (frame, a) = (conic.frame(), self.radius.get());
        let whole = Arc {
            n: frame.axis(),
            u: frame.u_ref(),
            v: frame.v_ref(),
            height: (frame.origin() - self.center).dot(frame.axis()) / a,
            radius: conic.semi_diameters().0.norm() / a,
            mid: e.t0,
            half: T::zero(),
            out: frame.u_ref(),
            on: frame.v_ref(),
        };
        let half = (e.t1 - e.t0) * T::from_f64(0.5);
        Ok(Edge {
            arc: whole.over(e.t0 + half, half),
            tags: if e.forward {
                [e.start, e.end]
            } else {
                [e.end, e.start]
            },
        })
    }

    /// The height `over` a plane of this normal as a distance on the
    /// spheroid, the rate read at `at`: at most `a`, since the rate is
    /// nothing where the spheroid is level with the plane, farthest from it.
    fn along(self, over: T, normal: Vec3<T>, at: Vec3<T>) -> T {
        let (normal, at) = (self.back(normal), self.back(at));
        let rate = normal.cross(at).norm() / at.norm();
        over * self.radius.get() / rate.max(over.abs())
    }

    /// The side of zero that a distance on the spheroid is on.
    fn side_of(self, distance: T, band: Band) -> Result<Sign, PropsError> {
        classify_as(
            SphereFaceRead::EdgesApart,
            Margin::of(distance),
            band,
            PropsCheck::Inventory,
        )
    }

    /// Whether `arc`, which clears a plane of this normal by `clear`, is on
    /// one side of it.
    fn beside(
        self,
        arc: &Arc<T>,
        normal: Vec3<T>,
        clear: T,
        band: Band,
    ) -> Result<bool, PropsError> {
        let clear = self.along(clear, normal, arc.middle());
        Ok(self.side_of(clear, band)? == Sign::Positive)
    }

    /// Whether the two edges' reaches about their middles leave a distance
    /// between them. The stretch shortens no chord by more than `min(1, κ)`.
    fn far_apart(self, p: &Arc<T>, q: &Arc<T>, band: Band) -> bool {
        let between = (p.middle() - q.middle()).norm() - p.reach() - q.reach();
        let least = self.radius.get() * self.ratio().min(T::one());
        self.side_of(between * least, band) == Ok(Sign::Positive)
    }

    /// Whether `p` is seen to pass through `q`: from one side of `q`'s plane
    /// to the other, and between the planes at `q`'s ends all the way. That
    /// is asked of `p` and then of the part of it that is about the place
    /// where it meets the plane, a half of the last each time.
    fn passes(self, p: &Arc<T>, q: &Arc<T>, band: Band) -> bool {
        let plane = q.plane();
        let through = |p: &Arc<T>| {
            let [from, to] = p.tips().map(|x| {
                let over = self.along(plane.under(x), plane.n, x);
                self.side_of(over, band).unwrap_or(Sign::Zero)
            });
            from != Sign::Zero && to != Sign::Zero && from != to
        };
        let within = |p: &Arc<T>| {
            (q.ends().into_iter())
                .all(|end| self.beside(p, end.n, p.clear_of(end)[1], band) == Ok(true))
        };
        let mut part = through(p).then_some(*p);
        for _ in 0..NARROWED {
            let Some(p) = part else {
                return false;
            };
            if within(&p) {
                return true;
            }
            let [first, last] = p.halves();
            let middle = p.over(p.mid, p.half * T::from_f64(0.5));
            part = [first, last, middle].into_iter().find(through);
        }
        false
    }

    /// **Two edges of a loop that share one vertex meet nowhere else**, or
    /// the refusal. `at` is which end of each the vertex is.
    ///
    /// Their circles meet at it and at most once more. From the vertex on,
    /// an arc is on the side of the other's plane that it leaves for, until
    /// it passes that second point: so it holds the point where its far end
    /// is on the other side, and the two meet there where both hold it. Each
    /// leaves by the one triple product of the vertex and the two normals.
    /// At a smooth junction that is of no sign, and the arcs are apart by
    /// either, since what one bends to the one side the other bends to the
    /// other.
    ///
    /// That is a distance to a plane, and so nothing where the planes all but
    /// agree: two arcs along one circle, or that go on nearly straight. Those
    /// are asked by their pieces ([`Self::go_on`]).
    fn part_once(
        self,
        p: &Arc<T>,
        q: &Arc<T>,
        [i, j]: [usize; 2],
        band: Band,
        pairs: &mut usize,
    ) -> Result<(), PropsError> {
        // The way in from the vertex, along the parameter or against it.
        let inward = |end: usize, x: T| if end == 0 { x } else { -x };
        let far = |arc: &Arc<T>, end: usize, other: &Arc<T>| {
            let (x, plane) = (arc.tips()[1 - end], other.plane());
            self.along(plane.under(x), plane.n, x)
        };
        let vertex = p.tips()[i];
        let leaves = vertex.dot(p.n.cross(q.n));
        let (by_q, by_p) = (inward(j, far(q, j, p)), -inward(i, far(p, i, q)));
        let short = leaves.select_le_zero((-by_q).max(-by_p), by_q.max(by_p));
        let read = self.side_of(short, band);
        match read {
            Ok(Sign::Positive) => return Ok(()),
            Ok(Sign::Negative) => return Err(MEET),
            // discard: not-a-search — held in `read`, and the answer where the
            // pieces show nothing
            Ok(Sign::Zero) | Err(_) => {}
        }
        if self.go_on(p, q, [i, j], band, pairs)? {
            return Ok(());
        }
        read.and(Err(MEET))
    }

    /// **Whether two arcs from one vertex are seen to go on from each other
    /// there and to stay apart.** A quarter turn's chords are within an eighth
    /// of a turn of where the arc leaves for. So where the two leave at over
    /// a right angle, their first quarters meet at the vertex alone, and what
    /// is left of each is apart from the other as any pair is.
    fn go_on(
        self,
        p: &Arc<T>,
        q: &Arc<T>,
        [i, j]: [usize; 2],
        band: Band,
        pairs: &mut usize,
    ) -> Result<bool, PropsError> {
        let ([near_p, far_p], [near_q, far_q]) = (p.quarter_from(i), q.quarter_from(j));
        // Each arc's way out through the vertex.
        let out = |arc: &Arc<T>, end: usize| arc.ends()[1 - end].n;
        let past = -out(p, i).dot(out(q, j)) * near_p.reach().min(near_q.reach());
        let least = self.radius.get() * self.ratio().min(T::one());
        if self.side_of(past * least, band) != Ok(Sign::Positive) {
            return Ok(false);
        }
        for (p, q) in [(near_p, far_q), (far_p, near_q), (far_p, far_q)] {
            self.pair_apart(&p, &q, band, pairs)?;
        }
        Ok(true)
    }

    /// Whether a plane shows the two apart. An escalation is kept in
    /// `banded`, since another plane, or a half, may decide.
    fn parted(self, p: &Arc<T>, q: &Arc<T>, band: Band, banded: &mut Option<PropsError>) -> bool {
        let mut shown = |arc: &Arc<T>, plane: Plane<T>, clear: T| {
            self.beside(arc, plane.n, clear, band).unwrap_or_else(|e| {
                *banded = Some(e);
                false
            })
        };
        [(p, q), (q, p)].into_iter().any(|(arc, other)| {
            let plane = other.plane();
            let [over, under] = arc.clear_of(plane);
            shown(arc, plane, over.max(under))
                || (other.ends().into_iter()).any(|end| shown(arc, end, arc.clear_of(end)[0]))
        })
    }

    /// The two edges shown apart, or the refusal. The pairs of pieces read
    /// are counted, one that is halved as [`HALVED`].
    fn pair_apart(
        self,
        p: &Arc<T>,
        q: &Arc<T>,
        band: Band,
        pairs: &mut usize,
    ) -> Result<(), PropsError> {
        *pairs += 1;
        if self.far_apart(p, q, band) {
            return Ok(());
        }
        let mut left: Vec<_> = (p.pieces())
            .flat_map(|p| q.pieces().map(move |q| (p, q)))
            .collect();
        let mut banded = None;
        for _ in 0..PAIRS {
            let Some((p, q)) = left.pop() else {
                return Ok(());
            };
            *pairs += 1;
            if self.parted(&p, &q, band, &mut banded) {
                continue;
            }
            if self.passes(&p, &q, band) || self.passes(&q, &p, band) {
                return Err(MEET);
            }
            // In turn: the pair comes back with the other one first.
            left.extend(q.halves().map(|q| (q, p)));
            *pairs += HALVED - 1;
        }
        Err(banded.unwrap_or(MEET))
    }
}

impl<T: Decide> OnSphere<T> {
    /// **Every two edges shown to meet at no point but a vertex of their
    /// loop** (the module docs). `pairs` counts the pairs of pieces read.
    ///
    /// # Errors
    ///
    /// [`PropsError::SphereLoop`] for two that are seen to cross, and
    /// [`PropsError::Escalated`] for two within the band of each other: a
    /// corner on an edge, two along one circle, and a crossing by so little,
    /// or at so small an angle, that no piece is past the band on both sides.
    pub(super) fn edges_apart(&self, band: Band, pairs: &mut usize) -> Result<(), PropsError> {
        let by = self.by;
        let mut edges: Vec<(usize, Edge<T>)> = Vec::new();
        for (i, lp) in self.loops.iter().enumerate() {
            for e in lp {
                let e = by.arc(e)?;
                for (j, other) in &edges {
                    let (p, q) = (&e.arc, &other.arc);
                    let joined = other.tags.iter().any(|v| e.tags.contains(v));
                    if i != *j || !joined {
                        by.pair_apart(p, q, band, pairs)?;
                    } else if let Some(at) = shared(e.tags, other.tags) {
                        by.part_once(p, q, at, band, pairs)?;
                    }
                }
                edges.push((i, e));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use geom_core::{Point3, Tol};

    fn stretch(polar: f64) -> Stretch<f64> {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        Stretch::of(
            frame,
            geom::SpheroidRadii::fixture(1.0, polar, Tol::witness()),
        )
    }

    fn band() -> Band {
        Band::linear_at(Tol::witness(), 1e-9).unwrap()
    }

    /// The great circle's arc square to `n`, between two angles from `u`.
    fn great(n: Vec3<f64>, u: Vec3<f64>, (from, to): (f64, f64)) -> Arc<f64> {
        let whole = Arc {
            n,
            u,
            v: n.cross(u),
            height: 0.0,
            radius: 1.0,
            mid: 0.0,
            half: 0.0,
            out: u,
            on: u,
        };
        whole.over(0.5 * (from + to), 0.5 * (to - from))
    }

    /// **An arc passes through another where it crosses between that one's
    /// ends**, however near to an end, and not where it crosses the plane
    /// past one: a level arc along the equator and an upright one over it.
    ///
    /// Mutants: the ends not asked; the whole arc asked and no part of it.
    #[test]
    fn an_arc_passes_through_another_between_its_ends_alone() {
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let along = great(z, x, (0.0, 0.8));
        for polar in [0.01, 1.0, 100.0] {
            let by = stretch(polar);
            for (at, meets) in [(-0.3, false), (-0.01, false), (0.4, true), (0.9, false)] {
                let out = x * f64::cos(at) + y * f64::sin(at);
                let up = great(out.cross(z), out, (-0.5, 0.6));
                assert_eq!(by.passes(&up, &along, band()), meets, "{polar} {at}");
                assert_eq!(by.passes(&along, &up, band()), meets, "{polar} {at}");
            }
            // One that leans, over the equator by an end of it, so that the
            // whole of it is on both sides of the plane there.
            let lean = great((z - x * 0.5).normalize(), y, (-0.7, 0.7));
            let half = great(z, x, (1.5, 2.3));
            assert!(by.passes(&lean, &half, band()), "{polar}");
        }
    }

    /// **Two arcs that go on nearly straight through their vertex are asked
    /// past it**: along one circle, or on two whose planes stand no further
    /// than the band from each other, apart where they leave some of the turn between their
    /// far ends and refused where they lap.
    ///
    /// Mutant: what is left past their first quarters not asked.
    #[test]
    fn two_arcs_that_go_on_straight_are_asked_past_their_vertex() {
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        for polar in [0.1, 1.0, 10.0] {
            for lean in [0.0, 1e-10, 3e-9, 1e-8] {
                let p = great(z, x, (0.0, 3.5));
                let leans = (z + y * (lean / f64::max(1.0, polar))).normalize();
                for (back, apart) in [(1.0, true), (2.7, true), (2.9, false)] {
                    let q = great(leans, x, (-back, 0.0));
                    let got = stretch(polar).part_once(&p, &q, [0, 1], band(), &mut 0);
                    assert_eq!(got.is_ok(), apart, "{polar} {lean} {back}: {got:?}");
                }
            }
        }
    }

    /// **Two arcs far apart are so along the spheroid**: two of one meridian
    /// about a flat spheroid's equator, whose gap is a hundredth of what it
    /// is on the sphere.
    ///
    /// Mutant: the gap read on the sphere.
    #[test]
    fn a_distance_between_two_reaches_is_the_spheroids() {
        let (x, y) = (Vec3::unit_x(), Vec3::unit_y());
        let by = stretch(0.01);
        for (gap, apart) in [(3e-9, false), (3e-8, true)] {
            let angle = gap / 0.01;
            let below = great(-y, x, (-1e-3, 0.0));
            let above = great(-y, x, (angle, angle + 1e-3));
            assert_eq!(by.far_apart(&below, &above, band()), apart, "{gap:e}");
        }
    }
}
