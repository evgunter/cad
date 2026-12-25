//! **A cylinder wall unrolled**, so that the planar reader ([`super::turn`])
//! reads a loop on it: the wall laid out as a plane, and the curves that a
//! wall's edges are there.
//!
//! # What a movement in space is on the unrolled wall
//!
//! The point at azimuth `u` and height `v` lies at `(R·u, v)`, in metres. A
//! vertex stands within 2ε of the wall: within ε of the end of an edge's
//! curve, by the edge's endpoint pins, and that end within ε of the wall,
//! by the edge's residual on it. No check asks it of the vertex itself. A
//! movement carries it less than ε farther. A point at distance
//! `ρ ≥ R − 2ε` from the axis that moves by `a` across the axis and `b`
//! along it turns through at most `asin(a/ρ)`, and so its image moves by at
//! most `R·asin(a/ρ) ≤ a/c` round the wall and by `b` along it, where
//!
//! ```text
//!   c = √(1 − 4ε/R)
//! ```
//!
//! since `asin x ≤ x/√(1 − x²)` and `(R − 2ε)² − ε² ≥ R²·c²`. The distance
//! that a point `q` has to stand off the loop is this one, along the wall:
//! an arc and not its chord, since a moved point can pass over `q` at
//! another distance from the axis and never come within ε of it. **So the
//! wall is laid out at `c` of its size round the axis**, and there the image
//! moves by `√(a² + b²)`, less than ε, which is all that [`super::turn`]'s
//! proofs ask, of the point and of the area alike. `a/c` covers what a
//! movement does; none is known that attains it. Every wall is wide enough
//! to have such a `c`: a [`geom::Radius`] is decided positive by its mint
//! ([`geom::Radius::of`]), at the one ε of the run, so it is past `10·ε`.
//!
//! # Where the closing is laid
//!
//! The curve that closes a run is the chord that the join mints: the wall's
//! section by the segment's plane, trimmed to the feet of the run's two
//! ends on it ([`WallClosing::Section`]). It is not laid through the ends
//! themselves, nor from azimuth to azimuth of theirs. An end may stand up
//! to ε off the plane, and where the section climbs at a slope `S` its
//! height at the end's own azimuth is then up to `ε·√(1 + S²)` off the end.
//! Laid through the end, the whole curve would be off by that, and could
//! pass on the wrong side of the run.
//!
//! The chord's certificate holds each foot within ε of its vertex, so the
//! gap there is an edge's gap like any other, and [`super::turn`] joins it.
//! Where the plane does not hold an end so, the turn is read of a chord that
//! is then refused, and orders nothing that is built.
//!
//! Between its feet the closing's azimuth runs one way. So a run that
//! stands at one azimuth, all rulings, and its closing lie in a strip no
//! wider round the wall than the feet stand off it, less than ε either way.
//! A loop in a strip 2ε wide has no point ε off it, and its area is no more
//! than ε times its length: no turn is read of it.
//!
//! # A loop that winds round the wall
//!
//! The wall is unrolled and not cut, so a loop across the chart's seam is a
//! loop like any other. An edge that the run goes along both ways is left
//! out where its two images are one curve. Two images a period apart are a
//! seam, whose two sides the region lies between, and both stay.
//!
//! *Not yet:* a run whose chord goes on round the wall, so that the two wind
//! round the axis and have no turn, is closed the long way back and read
//! (`work/scalar/a-run-that-winds-round-a-whole-wall-is-read-as-an-island.md`).

use geom_brep::props::SegmentTerm;
use geom_brep::{Channel, Pcurve};
use geom_core::{Band, Decide, Point3, Real, UnitVec3, Vec3, lit};

use super::turn::{Carried, LoopTurnEdge, Region, Side};
use super::{Body, Unwound};
use crate::entity::{EdgeKey, EntityId};
use crate::live::Proven;
use crate::pcurves::{Lift, LiftedRow};
use crate::props::AtRestPolicy;

/// How many pieces [`Wave::term`] bounds the length over: the bound on a
/// piece is loose by its bend squared, and this many hold the whole of a
/// section to a thousandth of its length, at 32 square roots an edge
/// (`wall_rows::a_sections_area_and_length_are_its_own`).
// work-bound: unspendable — every piece is read, and how loose the length is turns on how many
const LENGTH_PIECES: usize = 32;

/// **A plane section of a cylinder, unrolled**: `x` linear in `t`, and `y`
/// a harmonic of it, stated from the start of its span, so that a steep
/// one far along the axis keeps the digits of its own height. A conic is all
/// that a cylinder's edge can be beside a ruling, and its height has no
/// linear part.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wave<T> {
    /// The parameter it is stated from, and where it stands there.
    start: (T, [T; 2]),
    /// `x`'s rate.
    rate: T,
    /// The coefficients of `cos t` and `sin t` in `y`.
    height: [T; 2],
}

impl<T: Real> Wave<T> {
    /// The wave of `height` at the azimuth itself, for the rows.
    #[cfg(test)]
    pub(crate) fn stated_for_tests(height: [T; 2]) -> Self {
        Self {
            start: (T::zero(), [T::zero(); 2]),
            rate: T::one(),
            height,
        }
    }

    /// The point at `t`.
    pub(crate) fn eval(&self, t: T) -> Point3<T> {
        let (t0, [x, y]) = self.start;
        let [a, b] = self.height;
        let along = t - t0;
        let half = along * T::lit(lit!(0.5));
        let (sin, cos) = (t0 + half).sin_cos();
        let rise = (b * cos - a * sin) * half.sin() * T::lit(lit!(2.0));
        Point3::new(x + self.rate * along, y + rise, T::zero())
    }

    /// The span's middle and half its length.
    fn middle((t0, t1): (T, T)) -> (T, T) {
        let half = (t1 - t0) * T::lit(lit!(0.5));
        (t0 + half, half)
    }

    /// An upper bound on the length between `a` and `b`, no sup but a mean:
    /// `√(Δt·∫|c′|²)`, by Cauchy and Schwarz. About the middle `m`,
    /// `y′(m + s) = q·cos s − r·sin s`, whose square integrates to at most
    /// `Δt·(q² + r²·h²/3)`, `h` half of `Δt`: the product of the two is odd.
    pub(crate) fn length_hi(&self, span: (T, T)) -> T {
        let [a, b] = self.height;
        let (middle, half) = Self::middle(span);
        let (sin, cos) = middle.sin_cos();
        let (q, r) = (b * cos - a * sin, a * cos + b * sin);
        let bent = r.powi(2) * half.powi(2) / T::integer(3);
        let mean = self.rate.powi(2) + q.powi(2) + bent;
        mean.sqrt() * half.abs() * T::lit(lit!(2.0))
    }

    /// Its term in the area's sum, run as `forward` says: the bulge is
    /// `∮ x dy − y dx` round the stretch and its chord, in which a
    /// constant height drops out. The lens `sin h − h·cos h`,
    /// `h³/3` of a short span, is `2h·sin²(h/2) − (h − sin h)`, of which
    /// the one is three times the other there, so that it keeps its digits.
    pub(crate) fn term(&self, span: (T, T), forward: bool) -> SegmentTerm<T> {
        let [a, b] = self.height;
        let (middle, half) = Self::middle(span);
        let (sin, cos) = middle.sin_cos();
        let two = T::lit(lit!(2.0));
        let lens = half * two * (half / two).sin().powi(2) - half.less_sin();
        let twice = -(self.rate * lens * (a * cos + b * sin) * T::lit(lit!(4.0)));
        let at = |i| T::station(span.0, span.1, i, LENGTH_PIECES);
        let pieces = (0..LENGTH_PIECES).map(|i| self.length_hi((at(i), at(i + 1))));
        SegmentTerm {
            bulge: Vec3::unit_z() * if forward { twice } else { -twice },
            length: pieces.fold(T::zero(), |sum, piece| sum + piece),
        }
    }
}

/// The wall a run is unrolled off.
struct Unrolled<'a, T: Real> {
    frame: &'a geom::Frame<T>,
    /// The radius.
    radius: T,
    /// The radius that it is laid out at: `c` of its own (module docs).
    round: T,
}

impl<T: Decide> Unrolled<'_, T> {
    /// Where the chart's `(u, v)` is laid out.
    fn lay(&self, [u, v]: [T; 2]) -> [T; 2] {
        [u * self.round, v]
    }

    /// The chart point of `p`, on the turn nearest the azimuth `near`.
    fn chart(&self, p: Point3<T>, near: T) -> [T; 2] {
        let (x, y) = self.frame.in_plane(p);
        [geom::Azimuth::of(y, x).near(near), self.frame.height(p)]
    }

    /// The laid-out curve of the height `a·cos t + b·sin t` over an azimuth
    /// that runs at `winding`, through the chart point `from` at `t0`.
    fn wave(&self, t0: T, from: [T; 2], winding: T, height: [T; 2]) -> Wave<T> {
        Wave {
            start: (t0, self.lay(from)),
            rate: winding * self.round,
            height,
        }
    }
}

/// The curve that closes a wall's run, from its end back to its start: the
/// chord that the join mints (module docs).
///
/// It is no [`super::RunClosing`]: that one's interval runs forward, and
/// which way round the wall the chord runs is not decided until the run's
/// turn is.
#[derive(Clone, Copy, Debug)]
pub(crate) enum WallClosing<T: Real> {
    /// A ruling, straight on the unrolled wall between the run's two ends.
    Ruling,
    /// The section by a plane: `v = k − R·(n·r̂(u))/(n·â)`.
    Section {
        /// The plane's normal, whose component along the axis is not zero.
        normal: UnitVec3<T>,
        /// Where the chord is trimmed, two points of the section: the feet
        /// on it of the run's end and of its start.
        feet: [Point3<T>; 2],
    },
}

/// Why a wall's run has no region: an edge's image has no closed form.
#[derive(Debug)]
pub(crate) struct NoClosedForm;

/// One edge of a run on a wall: its image on the lift, and the points of
/// the vertices that the run leaves and enters by it.
pub(crate) struct WallEdge<'a, T: Real> {
    pub(crate) edge: EdgeKey,
    pub(crate) from: Point3<T>,
    pub(crate) to: Point3<T>,
    pub(crate) row: &'a LiftedRow<T>,
}

impl<T: Decide> WallEdge<'_, T> {
    /// Whether it is `other`, run on the same sheet of the unrolled wall:
    /// one curve there.
    fn is_one_with(&self, other: &Self) -> bool {
        self.edge == other.edge && self.row.lift == other.row.lift
    }
}

/// **The region that a lifted run bounds with its `closing`**, on the wall
/// of `frame` and `radius` unrolled, about its normal out of the axis
/// (module docs). A side runs from the chart point of its vertex to the
/// next one's, as a planar one runs from vertex to vertex.
///
/// A distance that its refusal quotes is the one laid out: round the wall
/// it is short by `1 − c` of itself. It was held against ε there, so the two
/// numbers that are quoted agree.
///
/// # Errors
///
/// [`NoClosedForm`] for an image that is no harmonic of the parameter.
///
/// # Panics
///
/// Where the run has no edge.
pub(crate) fn unrolled<T: AtRestPolicy>(
    run: &[WallEdge<'_, T>],
    (frame, radius): (&geom::Frame<T>, geom::Radius<T>),
    closing: WallClosing<T>,
    band: Band,
) -> Result<Region<'static, T>, NoClosedForm> {
    let (Some(first), Some(last)) = (run.first(), run.last()) else {
        unreachable!("a wall's run has a charted edge")
    };
    let (radius, eps): (T, T) = (radius.get(), band.zero_width().at());
    let shy = T::one() - eps * T::lit(lit!(4.0)) / radius;
    let wall = Unrolled {
        frame,
        radius,
        round: radius * shy.sqrt(),
    };
    let leaves = |e: &WallEdge<'_, T>| wall.chart(e.from, e.row.entry_exit_points().0.x);
    let enters = |e: &WallEdge<'_, T>| wall.chart(e.to, e.row.entry_exit_points().1.x);
    let side = |name, from, to, curve: Option<_>| {
        let point = |at| {
            let [x, y] = wall.lay(at);
            Point3::new(x, y, T::zero())
        };
        Side {
            name,
            from: point(from),
            to: point(to),
            curve: curve.map(|(wave, span, forward)| ((Carried::Wave(wave), span), forward)),
        }
    };
    let (mut sides, mut dropped) = (Vec::with_capacity(run.len() + 1), 0);
    for (i, e) in run.iter().enumerate() {
        if let Some(k) = run
            .iter()
            .enumerate()
            .position(|(k, o)| k != i && o.is_one_with(e))
        {
            dropped += usize::from(k < i);
            continue;
        }
        let row = e.row;
        // A rim and a ruling are straight there.
        let curve = if row.coordinate_line().is_some() {
            None
        } else {
            let image = row.image.placed().ok_or(NoClosedForm)?;
            // Its azimuth is linear by type.
            let Pcurve::Harmonic {
                u: Channel::Angle { .. },
                ..
            } = image
            else {
                return Err(NoClosedForm);
            };
            let (_, a, b, l) = image.stated_form().ok_or(NoClosedForm)?;
            let span = row.params();
            let start = image.eval(span.0);
            let wave = wall.wave(span.0, [start.x, start.y], l.x, [a.y, b.y]);
            Some((wave, span, row.plus))
        };
        sides.push(side(
            LoopTurnEdge::Edge(e.edge),
            leaves(e),
            enters(e),
            curve,
        ));
    }
    let (from, to) = (enters(last), leaves(first));
    let curve = match closing {
        WallClosing::Ruling => None,
        WallClosing::Section { normal, feet } => {
            let normal = normal.get();
            let steep = -(wall.radius / normal.dot(frame.axis()));
            let height = [frame.u_ref(), frame.v_ref()].map(|r| normal.dot(r) * steep);
            let start = wall.chart(feet[0], from[0]);
            let end = wall.chart(feet[1], to[0]);
            let wave = wall.wave(start[0], start, T::one(), height);
            Some((wave, (start[0], end[0]), true))
        }
    };
    sides.push(side(LoopTurnEdge::Closing, from, to, curve));
    match Region::of(sides, dropped, Vec3::unit_z()) {
        Ok(region) => Ok(region),
        Err(Unwound::Uncertified | Unwound::Undescribed) => {
            unreachable!("a chord and a wave have closed forms")
        }
    }
}

impl<T: AtRestPolicy> Body<T> {
    /// The edges of the lifted run, for [`unrolled`].
    pub(crate) fn wall_run<'a>(&self, lift: &'a Lift<T>) -> Vec<WallEdge<'a, T>> {
        let point = |v| self.resolve_vertex_point(v, Proven);
        lift.iter()
            .map(|row| {
                let he = row.half_edge;
                let half = crate::live::proven(&self.half_edges, he, EntityId::HalfEdge);
                WallEdge {
                    edge: half.edge,
                    from: point(half.start),
                    to: point(self.half_end(he)),
                    row,
                }
            })
            .collect()
    }
}
