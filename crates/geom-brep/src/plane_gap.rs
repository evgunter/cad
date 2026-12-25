//! **Two planes' gap, read over the faces a verdict is used over**
//! ([`PlaneGap`], [`FacesReach`]).
//!
//! Two planes part by an affine function of the point: the first's
//! signed offset less the second's ([`PlaneGap`]). An affine function's
//! largest magnitude over a planar region is reached on the region's
//! boundary, so two planar faces' boundaries bound how far the two
//! carriers part anywhere over both faces. The face-pair door reads a
//! plane pair's coincidence by it
//! ([`crate::carrier_eq::pair_door_reading_over`]), and topo's class
//! reading reads a moved face's own plane against the kept one by it.
//!
//! The region travels as geometry the reader reads itself
//! ([`FacesReach`]: boundary points and covers, `crates/geom-core/README.md`,
//! the consumed extent: "built only from the geometry consumed ...
//! never from a length a caller vouches for"); no caller hands the door
//! a bound.

use geom::cover::Cover;
use geom_core::{Point3, Real, RigidMotion, Vec3};

use crate::carrier_eq::CarrierRelation;
use crate::plane_eq::PlaneDesc;

/// **Two planes' gap as an affine function of the point**,
/// `normal·(x − origin) + offset`: the second plane's signed offset (its
/// normal turned where the two face apart) less the first's. On either
/// plane it is the point's signed distance from the other, up to sign,
/// so its largest magnitude over a region of the two is how far the two
/// carriers part there.
///
/// **Rounding.** At `f64` each reading is the plain affine evaluation
/// `(p − o)·n + c`, `n = s·n₂ − n₁` formed by cancellation of two unit
/// normals the plane ladder already read parallel within the band. Its
/// error is of the order of the coordinates' rounding times `|n|`, which
/// is the band's order over the region, so second order: the same
/// rounding the ball's bound `‖n₁ × n₂‖·R + |e|` carries. At `Interval`
/// each reading encloses the gap at every pose the descriptions admit.
#[derive(Clone, Copy, Debug)]
pub struct PlaneGap<T: Real> {
    origin: Point3<T>,
    normal: Vec3<T>,
    offset: T,
}

impl<T: Real> PlaneGap<T> {
    /// The gap of `other` against `first`, `relation` the orientation
    /// their senses make (`Distinct` reads as aligned): `s·n₂·(x − o₂) −
    /// n₁·(x − o₁)`, `s` the sign `relation` makes, read off `first`'s
    /// origin as `(s·n₂ − n₁)·(x − o₁) + s·n₂·(o₁ − o₂)`.
    ///
    /// A wrong `s` changes the gap by twice a point's signed distance from
    /// `other`'s plane: at a point of that plane by nothing, at a point of
    /// `first`'s it turns the gap's sign and keeps its magnitude. It moves
    /// a reading only at points off both planes (a face a glue moves
    /// beside the pair), where it can read larger or smaller.
    #[must_use]
    pub fn of(first: &PlaneDesc<T>, other: &PlaneDesc<T>, relation: CarrierRelation) -> Self {
        let turned = match relation {
            CarrierRelation::SameOpposite => -other.normal,
            CarrierRelation::SameOriented | CarrierRelation::Distinct => other.normal,
        };
        Self {
            origin: first.origin,
            normal: turned - first.normal,
            offset: turned.dot(first.origin - other.origin),
        }
    }

    /// **The gap at a piece of a region**: at a point, its signed value;
    /// over a cover, the larger magnitude of its range there
    /// ([`Cover::range_along`]), a sound bound over all of
    /// the cover whatever its kind.
    #[must_use]
    pub fn at(&self, piece: &RegionPiece<T>) -> T {
        match &piece.0 {
            Piece::Point(p) => (*p - self.origin).dot(self.normal) + self.offset,
            Piece::Cover(cover) => {
                let (lo, hi) = cover.range_along(self.origin, self.normal);
                (lo + self.offset).abs().max((hi + self.offset).abs())
            }
        }
    }

    /// The gap read in a body's own frame, `motion` carrying that frame
    /// into this gap's: `n·(M p − o) + c` is `(Lᵀn)·p + n·(M 0 − o) + c`,
    /// `L` the motion's linear part.
    #[must_use]
    fn pulled_back(self, motion: &RigidMotion<T>) -> Self {
        Self {
            origin: Point3::origin(),
            normal: motion.linear().transpose() * self.normal,
            offset: self.offset
                + self
                    .normal
                    .dot(motion.transform_point(Point3::origin()) - self.origin),
        }
    }
}

/// **A piece of a face's region**: a point of its boundary, or a cover
/// holding part of it (a curved boundary edge, or a whole face that is
/// not planar). Geometry only: no piece carries a length.
#[derive(Clone, Debug)]
pub struct RegionPiece<T: Real>(Piece<T>);

#[derive(Clone, Debug)]
enum Piece<T: Real> {
    Point(Point3<T>),
    Cover(Cover<T>),
}

impl<T: Real> RegionPiece<T> {
    /// A point of a face's boundary (a vertex, a line edge's end).
    #[must_use]
    pub fn point(p: Point3<T>) -> Self {
        Self(Piece::Point(p))
    }

    /// A cover holding part of a face's region.
    #[must_use]
    pub fn cover(cover: Cover<T>) -> Self {
        Self(Piece::Cover(cover))
    }

    /// Whether the piece is a point, at which [`PlaneGap::at`] measures the
    /// gap; over a cover it bounds the gap from above.
    #[must_use]
    pub fn is_point(&self) -> bool {
        matches!(self.0, Piece::Point(_))
    }
}

/// **The faces a verdict is read over, as their region's pieces**: per
/// seat, the pieces of each face read there, in that seat's body frame,
/// and the motion carrying that frame into the reader's. The pieces of a
/// planar face are its boundary's (each vertex, each line edge's ends,
/// each other edge's cover), which bound an affine function over its
/// whole region; a face of another kind is its whole cover. A null
/// scaffold edge is zero long, its locus its ends, which are its
/// vertices: the boundary reading relies on that.
///
/// Empty, it reads nothing, and the door reads the ball's bound.
#[derive(Clone, Debug)]
pub struct FacesReach<T: Real> {
    seats: Vec<SeatPieces<T>>,
}

/// One seat's pieces and the motion carrying its frame into the reader's.
type SeatPieces<T> = (Option<RigidMotion<T>>, Vec<RegionPiece<T>>);

impl<T: Real> Default for FacesReach<T> {
    fn default() -> Self {
        Self { seats: Vec::new() }
    }
}

impl<T: Real> FacesReach<T> {
    /// No faces: the door reads the ball's bound.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// Adds a seat's pieces, `motion` carrying its frame into the
    /// reader's (`None`: one frame).
    pub fn seat(&mut self, motion: Option<RigidMotion<T>>, pieces: Vec<RegionPiece<T>>) {
        self.seats.push((motion, pieces));
    }

    /// **The gap's largest magnitude over every piece**, each seat's read
    /// in its own frame; `None` where there is no piece.
    #[must_use]
    pub fn sup(&self, gap: &PlaneGap<T>) -> Option<T> {
        let mut sup: Option<T> = None;
        for (motion, pieces) in &self.seats {
            let gap = motion.as_ref().map_or(*gap, |m| gap.pulled_back(m));
            for piece in pieces {
                let value = gap.at(piece).abs();
                sup = Some(sup.map_or(value, |s| s.max(value)));
            }
        }
        sup
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::carrier_eq::fixtures::plane;

    /// **Two planes' gap is each one's distance off the other**: at a
    /// point of either plane, aligned or facing apart, the gap's
    /// magnitude is the point's distance from the other plane. Mutant:
    /// the second normal left unturned on an opposite pair reads the
    /// first plane's points twice off.
    #[test]
    fn a_plane_gap_reads_each_planes_distance_off_the_other() {
        let t: f64 = 0.01;
        let p1 = plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        for (sign, relation) in [
            (1.0, CarrierRelation::SameOriented),
            (-1.0, CarrierRelation::SameOpposite),
        ] {
            let p2 = plane([0.0, 0.0, 0.25], [sign * t.sin(), 0.0, sign * t.cos()]);
            let gap = PlaneGap::of(&p1, &p2, relation);
            let value = |x: Point3<f64>| gap.at(&RegionPiece::point(x)).abs();
            let off = |p: &PlaneDesc<f64>, x: Point3<f64>| p.normal.dot(x - p.origin).abs();
            let (u, v) = (Vec3::new(t.cos(), 0.0, -t.sin()), Vec3::new(0.0, 1.0, 0.0));
            for (a, b) in [(0.0, 0.0), (3.0, -2.0), (-5.0, 1.5)] {
                let x = p2.origin + u * a + v * b;
                assert!(
                    (value(x) - off(&p1, x)).abs() < 1e-12,
                    "{relation:?} at {x:?}"
                );
            }
            for (a, b) in [(0.0, 0.0), (4.0, 1.0), (-2.0, -3.0)] {
                let x = Point3::new(a, b, 0.0);
                assert!(
                    (value(x) - off(&p2, x)).abs() < 1e-12,
                    "{relation:?} at {x:?}"
                );
            }
        }
    }

    /// **A seat's pieces are read in its own frame**: a face read through
    /// a quarter turn about `z` and a lift reads the gap of the same
    /// points placed in the reader's frame by hand. Mutant: the gap
    /// pushed through the motion rather than its transpose.
    #[test]
    fn a_seats_pieces_read_the_gap_through_its_motion() {
        let p1 = plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let p2 = plane([0.0, 0.0, 0.0], [0.003_f64.sin(), 0.0, 0.003_f64.cos()]);
        let gap = PlaneGap::of(&p1, &p2, CarrierRelation::SameOriented);
        let z = geom_core::UnitVec3::new(
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::test_support::StandIn::Reading,
            geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
        )
        .unwrap();
        let m = RigidMotion::translation(Vec3::new(2.0, -1.0, 0.5))
            .unwrap()
            .compose(RigidMotion::rotation(z, core::f64::consts::FRAC_PI_2).unwrap())
            .unwrap();
        let own = [Point3::new(1.0, 0.0, 0.0), Point3::new(3.0, 2.0, 0.0)];
        let mut seated = FacesReach::none();
        seated.seat(
            Some(m),
            own.iter().map(|&p| RegionPiece::point(p)).collect(),
        );
        let mut placed = FacesReach::none();
        placed.seat(
            None,
            own.iter()
                .map(|&p| RegionPiece::point(m.transform_point(p)))
                .collect(),
        );
        let (a, b) = (seated.sup(&gap).unwrap(), placed.sup(&gap).unwrap());
        assert!((a - b).abs() < 1e-12 && b > 1e-3, "{a} against {b}");
    }
}
