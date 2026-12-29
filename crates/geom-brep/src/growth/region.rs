//! **The region a growth sweeps**, readable a piece at a time: what the
//! blend takes off or fills, between the two supports and the band.
//!
//! **The region is the union of its arcs.** At a station `s` and a radius
//! `ρ` the ball about `c` touches the supports at `c − ρ·m₀` and
//! `c − ρ·m₁`, and `A(s, ρ)` is the short arc of it between them. The arcs
//! over every `s` and every `ρ` up to the final radius are a continuous
//! image of a solid, whose boundary goes once onto the two strips and the
//! band, the boundary of the region (and, for an open edge, onto the arcs
//! at its ends, where the next edge's region begins). A point of the
//! region that no arc passes through would be one that this image misses
//! while its boundary winds once about it, which cannot be. That the band
//! meets itself nowhere is shown of a closed edge ([`apart`](super::apart)).
//!
//! **Where the region meets its supports.** `φ` is 1-Lipschitz, so a point
//! `p` of an arc has `φᵢ(p) ≥ φᵢ(c) − ρ = 0`, and zero only where `p` is
//! the contact `c − ρ·mᵢ` itself. So all of the region is on the ball's
//! side of the whole of each support, however the support comes back, and
//! meets it in the strip its contacts sweep and nowhere else. A strip in
//! turn meets the other support only in the edge: its point there would be
//! the contact with both, and the supports' slopes are independent.
//!
//! **Nothing of the region is outside its pieces.** Each is the image of a
//! whole range of stations and radii, and no plane, line or side is used to
//! cut one:
//!
//! - *Past a cone's apex.* `φ` is that of one nappe, with the height
//!   counted from the apex by its sign and not its size. So it is positive
//!   all round the axis past the apex, where the nappe's outside is, and a
//!   ball whose centre is there is held like any other.
//! - *Behind the edge.* A piece follows from the ball's centre and its two
//!   contacts, and nothing asks on which side of the edge they are.
//! - *At an open edge's ends.* The pieces hold the start and the end at
//!   every radius, and go past them by no more than each is enclosed to.
//!   What they do not hold is a band that goes on past those two sections,
//!   in a face that leans out ([`Region::pieces`]).
//!
//! **It is of the size asked for.** The growth itself goes on past that, to
//! find a stop that is near, and the pieces end where the size does.

use geom::Surface;
use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Bounds, CertifiedBounds, Interval, Point3, Vec3};

use super::ask::Stretch;
use super::support::{Support, length, one_box, position, vector};
use super::tube::{Cell, Layer, Pair, Span, jets};
use super::{V3, boxed, greatest, halves, least};
use crate::SurfaceSide;

/// The edge's own stretch of every layer up to the final radius, with the
/// supports the cells were proved of.
#[derive(Clone, Debug)]
pub struct Region {
    pub(super) pair: Pair,
    pub(super) parts: Vec<Part>,
    pub(super) size: Interval,
    pub(super) along: Along,
    pub(super) slender: f64,
}

/// What of the edge's stretch one cell holds, at the radii of its layer.
#[derive(Clone, Debug)]
pub(super) struct Part {
    pub(super) cell: Cell,
    pub(super) stations: Interval,
    /// Where the path comes in from the part before and where it goes on
    /// into the next, each over every radius of the layer. The two parts
    /// overlap by as much as these are wide.
    pub(super) seams: [Interval; 2],
    /// As offsets from the cell's own radius.
    pub(super) radii: Interval,
}

/// **What a growth swept in one layer**: the edge's whole stretch, in order
/// along it, at the radii `sizes`.
#[derive(Clone, Debug)]
pub(super) struct Swept {
    pub(super) sizes: Interval,
    pub(super) parts: Vec<Part>,
}

impl Swept {
    /// What `layer` holds up to the radius `size`: nothing of one above it.
    pub(super) fn of(layer: &Layer, size: f64) -> Option<Self> {
        let (from, to) = (least(layer.radii), greatest(layer.radii).min(size));
        (from < size).then(|| {
            let sizes = Interval::from_bounds(from, to);
            let part = |(cell, span): (&Cell, &Span)| {
                let (a, b) = span.outer()?;
                Some(Part {
                    cell: cell.clone(),
                    stations: Interval::from_bounds(a, b),
                    seams: span.ends(),
                    radii: cell.offsets(sizes),
                })
            };
            Self {
                sizes,
                parts: layer
                    .cells
                    .iter()
                    .zip(&layer.spans)
                    .filter_map(part)
                    .collect(),
            }
        })
    }
}

/// The stretch the growth was asked to go along, as it was asked.
#[derive(Clone, Copy, Debug)]
pub(super) struct Along {
    pub(super) from: V3,
    pub(super) toward: V3,
    pub(super) to: Option<V3>,
}

/// **A piece of the region**: a range of stations, of radii and of places
/// along the arc, `0` at the first support's contact and `1` at the
/// second's.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    cell: usize,
    station: Interval,
    radius: Interval,
    arc: Interval,
    /// The ball's centre over the piece.
    center: V3,
    /// Each support's slope there.
    slopes: [V3; 2],
}

/// The two halves of `x`, or `x` twice where no number lies between its
/// ends.
fn halved(x: Interval) -> [Interval; 2] {
    halves(x).unwrap_or([x; 2])
}

impl Region {
    /// **Whether this is the region of a growth over `edge`** between
    /// `supports`, on `sides` of them, and in that order: of one asked for
    /// with the same surfaces and the same places, to the last bit. A closed
    /// edge is gone round whichever way it is told, so its way along is not
    /// compared.
    #[must_use]
    pub fn went_over<T: CertifiedBounds>(
        &self,
        supports: [&Surface<T>; 2],
        sides: [SurfaceSide; 2],
        edge: Stretch<T>,
    ) -> bool {
        let from = position(edge.from);
        let on = |i: usize| {
            Support::of(supports[i], sides[i], from).is_some_and(|s| s.is(&self.pair[i]))
        };
        let along = &self.along;
        let ends = match (along.to, edge.to) {
            (None, None) => true,
            (Some(mine), Some(to)) => {
                one_box(mine, position(to)) && least(along.toward.dot(vector(edge.toward))) > 0.0
            }
            _ => false,
        };
        ends && one_box(along.from, from) && on(0) && on(1)
    }

    /// About how many times its size the edge is long: what cutting the
    /// region costs goes with it. A proposal, which no enclosure rests on.
    #[must_use]
    pub fn slenderness(&self) -> f64 {
        self.slender
    }

    /// Pieces that cover the region. An open edge's goes from the section at
    /// its start to the section at its end, each in the plane square to the
    /// edge, and the pieces go past both by no more than the width the ends
    /// are enclosed to. A band that ends in a face which leans out may go
    /// farther than they do.
    #[must_use]
    pub fn pieces(&self) -> Vec<Piece> {
        self.over(Interval::from_bounds(0.0, 1.0))
    }

    /// Pieces that cover **the strip on `support`** (`0` or `1`): every
    /// contact with it, from the edge out to the trim.
    #[must_use]
    pub fn strip(&self, support: usize) -> Vec<Piece> {
        self.over(Interval::point(if support == 0 { 0.0 } else { 1.0 }))
    }

    fn over(&self, arc: Interval) -> Vec<Piece> {
        self.parts
            .iter()
            .enumerate()
            .map(|(cell, part)| self.piece(cell, (part.stations, part.radii), arc))
            .collect()
    }

    /// The piece of `cell` over a range of its stations and radii.
    ///
    /// A cell is proved to hold one centre at each of its stations and
    /// radii, inside its own box of offsets. A part of it is read by
    /// meeting that box with images that keep every centre the box holds,
    /// so it encloses the same one and proves nothing afresh.
    fn piece(&self, cell: usize, (station, radius): (Interval, Interval), arc: Interval) -> Piece {
        let center = self.parts[cell].cell.over(&self.pair, station, radius);
        Piece {
            cell,
            station,
            radius,
            arc,
            center,
            slopes: jets(&self.pair, center).map(|j| j.m),
        }
    }

    /// The radii of a piece. They are rounded outward, and no ball's radius
    /// is below nought.
    fn radii(&self, p: &Piece) -> Interval {
        (Interval::point(self.parts[p.cell].cell.rho) + p.radius).clamped_to(0.0, f64::MAX)
    }

    /// A box about every point of the region in the piece.
    #[must_use]
    pub fn hold(&self, p: &Piece) -> Point3<Interval> {
        let [a, b] = p.slopes;
        let along = p.arc;
        let toward = if along.width() > 0.0 {
            // Linear in the place, so its range is between its ends'.
            let w = |k: fn(V3) -> Interval| {
                let at = |l: f64| {
                    let l = Interval::point(l);
                    k(a) * (Interval::one() - l) + k(b) * l
                };
                along
                    .ends()
                    .map_or(along, |e| Interval::hull(at(e.lo()), at(e.hi())))
            };
            let w = Vec3::new(w(|v| v.x), w(|v| v.y), w(|v| v.z));
            // `|w|² = 1 − 2λ(1 − λ)(1 − a·b)`, and `λ(1 − λ)` is
            // `1/4 − (λ − 1/2)²`.
            let bulge = Interval::point(0.25) - (along - Interval::point(0.5)).sqr();
            let square =
                Interval::one() - Interval::point(2.0) * bulge * (Interval::one() - a.dot(b));
            // An arc of nearly half a turn may leave `|w|` unread, and a
            // direction is within one of nought in each coordinate.
            if least(square) > 0.0 {
                let n = square.sqrt();
                let unit = |x: Interval| (x / n).clamped_to(-1.0, 1.0);
                Vec3::new(unit(w.x), unit(w.y), unit(w.z))
            } else {
                let any = Interval::from_bounds(-1.0, 1.0);
                Vec3::new(any, any, any)
            }
        } else if middle_of(along) < 0.5 {
            a
        } else {
            b
        };
        boxed(p.center - toward * self.radii(p))
    }

    /// The piece's two halves, across what it is longest in.
    #[must_use]
    pub fn halves(&self, p: &Piece) -> [Piece; 2] {
        let [a, b] = p.slopes;
        // A choice of where to cut, which no enclosure rests on: the arc is
        // at most `π/2` times its chord.
        let turn = greatest(length(a - b)).min(2.0) * core::f64::consts::FRAC_PI_2;
        let station = p.station.width();
        let radius = p.radius.width();
        let arc = p.arc.width() * greatest(self.radii(p)) * turn;
        if arc >= station && arc >= radius {
            halved(p.arc).map(|arc| Piece { arc, ..*p })
        } else if station >= radius {
            halved(p.station).map(|station| self.piece(p.cell, (station, p.radius), p.arc))
        } else {
            halved(p.radius).map(|radius| self.piece(p.cell, (p.station, radius), p.arc))
        }
    }

    /// **How far past the trim a point `x` of `support` is**: the distance
    /// from the other support of the centre of the ball of the final radius
    /// that rests at `x`, less that radius. **Positive proves that `x` is
    /// not in the strip. Zero or less proves nothing**: `x` may be in the
    /// strip, or in one that another edge of the two supports would have.
    ///
    /// A point of the strip is the contact of a ball of some radius `ρ ≤ r`
    /// about `c`, with `φ(c) = ρ` on the other support. `x` is `c − ρ·m`,
    /// `m` the support's slope at `c`, and the slope is the same all the way
    /// between them, since the growth reached `c` short of the support's own
    /// centre of curvature. So `x + r·m` is `r − ρ` from `c`, and there
    /// `φ ≤ ρ + (r − ρ) = r`. That rests on the other support's `φ` being
    /// 1-Lipschitz on the segment between, and each kind's is on all of
    /// space, across its axis too: it is the distance from a point, a line,
    /// a plane or a circle, or for one nappe of a cone `d·cos − h·sin`, up
    /// to a sign and a constant. Of `x + r·m` itself nothing is asked: no
    /// ball need fit there.
    ///
    /// Read over a box it holds for each point of it, and a point that is
    /// off the support by `δ` along its normal moves the reading by `δ` at
    /// most.
    #[must_use]
    pub fn beyond<T: CertifiedBounds>(&self, support: usize, x: Point3<T>) -> Interval {
        let x = position(x);
        let m = self.pair[support].jet(x).m;
        self.pair[1 - support].value(x + m * self.size) - self.size
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use geom_core::{Band, Tol};

    use super::*;
    use crate::growth::{Grown, grow};

    /// **The region ends at the size asked for**, read on two pipes of the
    /// radii 10 and 6 that cross. The band is coarse, so that how far the
    /// growth goes on past the size is far more than any rounding.
    #[test]
    fn no_piece_is_of_a_larger_ball_than_was_asked_for() {
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let pipe = |axis, u, r| Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), axis, u),
            radius: geom::Radius::fixture(r, Tol::witness()),
        };
        let growth = grow(
            [&pipe(z, x, 10.0), &pipe(x, z, 6.0)],
            [SurfaceSide::Outer; 2],
            Stretch {
                from: Point3::new(8.0, 6.0, 0.0),
                toward: z,
                to: None,
            },
            39.0,
            (Grown::Ball, 1.0),
            Band::new(1e-3, 1e-2).unwrap(),
        )
        .expect("the seam takes the ball");
        let region = growth.region().unwrap();
        let largest = region
            .pieces()
            .iter()
            .map(|p| greatest(region.radii(p)))
            .fold(0.0, f64::max);
        assert!((largest - 1.0).abs() < 1e-9, "{largest}");
        // And of every smaller one, from the edge itself.
        let mut sizes: Vec<(f64, f64)> = region
            .pieces()
            .iter()
            .map(|p| (least(region.radii(p)), greatest(region.radii(p))))
            .collect();
        sizes.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut reached = 0.0;
        for (from, to) in sizes {
            assert!(from <= reached, "none between {reached} and {from}");
            reached = to.max(reached);
        }
    }
}
