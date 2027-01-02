//! **A boundary's feet on a surface of revolution, read to first order in
//! how far the boundary stands off it** (`[geom-brep.face-anchored.strip]`).
//!
//! A face is its surface out to the feet of its stored boundary, and the
//! strip from each foot to its boundary point. Both are line integrals of
//! the boundary: with `k` the axis, `z` a point's level along it, `ρ` its
//! distance from it and `u` its azimuth, the feet's region is read by the
//! forms in `du` at the boundary's own `z` and `u`, and the strip by the
//! same forms weighted by the stand-off.
//!
//! A rim is a circle that the axis passes through the middle of only to
//! within the band: its centre stands `p` off the axis, its plane tips by a
//! small angle, and its radius is its own ([`RimFeet`]). A ruling, and the
//! short path that joins two edges at a vertex, is a segment, whose level is
//! read at its mean over its turn. What each reading leaves out is of the
//! second order in the edge's stand ([`second_order`]), and is stated by the
//! reader as a bound ([`Real::left_out`]).
//!
//! What a rim turns, how far its tip lifts it and the moment of its offset
//! read the axis and the circle alone, so a cone's or a torus's rim has them
//! too.

use geom_core::{Real, RestsOn, Vec3};

use super::closure::turn_arms;

/// **The square of an edge's stand over its radius**, the unit in which a
/// first-order reading's remainder is bounded: `(s/(b − 8s))²`, `s` a bound
/// on how far the edge stands from where its reading takes it (m) and `b`
/// the least radius it stands at (m). The divisor holds the powers of
/// `1 + 2s/b` that the radii along the edge bring to a bound; where it
/// reaches zero there is none.
pub(super) fn second_order<T: Real>(stand: T, radius: T) -> T {
    let clear = (radius - stand * T::from_f64(8.0)).max(T::zero());
    (stand / clear).powi(2)
}

/// **How fast a first-order reading's remainder can move**, as its edge or
/// what it is read against moves by a metre: `8s/(b − 16s)²` a metre, of the
/// size that [`second_order`]'s bound multiplies.
///
/// A remainder `E` is analytic in every number that it is read from, and
/// `|E| ≤ C·second_order(s, b)·W` on complex ones too, its bound being of
/// sizes alone. Moving one number by up to `s` metres puts the stand under
/// `2s` and `W`, whose terms are levels, turns and the radius, under `2W`. So by
/// Cauchy's estimate over that disc `|E′| ≤ C·second_order(2s, b)·2W/s`,
/// which is `C·W` times this. It is zero where nothing stands off, where the
/// remainder is at its least.
pub(super) fn second_order_rate<T: Real>(stand: T, radius: T) -> T {
    let clear = (radius - stand * T::from_f64(16.0)).max(T::zero());
    stand * T::from_f64(8.0) / clear.powi(2)
}

/// **The turn about the unit `axis` of a segment `step` whose middle stands
/// `arm` off it**, `(axis × arm)·step/|arm|²`: to the second order in the
/// step over the arm, relative to itself. The step's own difference is read,
/// so the turn is as wide as it, and the segment walked the other way turns
/// by the exact negative.
pub(super) fn short_turn<T: Real>(axis: Vec3<T>, arm: Vec3<T>, step: Vec3<T>) -> T {
    let across = arm - axis * arm.dot(axis);
    axis.cross(across).dot(step) / across.norm_squared()
}

/// **A coaxial circle's arc as its feet read it**, in its traversal: a
/// circle whose axis is the surface's to within the band.
#[derive(Clone, Copy, Debug)]
pub(super) struct RimFeet<T: Real> {
    /// Its signed turn about its own centre.
    own: T,
    /// Its radius.
    radius: T,
    /// Its unit axis `m`, on the side of the surface's `k`.
    normal: Vec3<T>,
    /// `m × k`: what its plane tips by.
    tip: Vec3<T>,
    /// Its centre's offset from the surface's axis.
    off: Vec3<T>,
    /// Its ends' offsets from its centre.
    from: [Vec3<T>; 2],
    /// `k·(off × chord)`: the offset's moment.
    moment: T,
}

impl<T: Real> RimFeet<T> {
    /// The arc turning `own` about a centre `off` the axis along the unit
    /// `axis`, between the offsets `from` of its ends from that centre;
    /// `normal` is its unit axis on `axis`'s side.
    pub(super) fn of(
        axis: Vec3<T>,
        normal: Vec3<T>,
        (radius, own): (T, T),
        off: Vec3<T>,
        from: [Vec3<T>; 2],
    ) -> Self {
        Self {
            own,
            radius,
            normal,
            tip: normal.cross(axis),
            off,
            from,
            moment: axis.dot(off.cross(from[1] - from[0])),
        }
    }

    /// Its ends' offsets from a point of the axis.
    pub(super) fn arms(&self) -> [Vec3<T>; 2] {
        self.from.map(|a| a + self.off)
    }

    /// **`∫du`**, its turn about the axis: its own less the offset's moment
    /// over the radius' square.
    pub(super) fn turn(&self) -> T {
        self.own - self.moment / self.radius.powi(2)
    }

    /// **`∫(z − z_c) du`**, `z_c` its centre's level: what its tip lifts it
    /// over its turn, `chord·(m × k)`.
    pub(super) fn lifted(&self) -> T {
        (self.from[1] - self.from[0]).dot(self.tip)
    }

    /// **`∫(z − z_c)·(1 − cos u) du`**, `u` the azimuth from the unit `e`
    /// across the axis: what its tip adds to a curvature term. `less` is its
    /// turn less its sine, `∫(1 − cos u) du`. Each factor is as small as the
    /// arc is narrow about `e`, so a wide radius levers no difference of two
    /// integrals its arc nearly shares.
    pub(super) fn lifted_versed(&self, axis: Vec3<T>, e: Vec3<T>, less: T) -> T {
        let [(s0, v0), (s1, v1)] = self.from.map(|a| {
            let (cos, sin) = turn_arms(axis, e, a);
            let length = (cos.powi(2) + sin.powi(2)).sqrt();
            let (cos, sin) = (cos / length, sin / length);
            let versed = cos.select_le_zero(T::one() - cos, sin.powi(2) / (T::one() + cos));
            (sin, versed)
        });
        let along = e.dot(self.normal) * (s1 * v1 - s0 * v0 - less);
        let aside = e.dot(self.tip) * (v1 - v0) * (v1 + v0);
        (along + aside) * self.radius * T::from_f64(-0.5)
    }

    /// **`½∫(ρ² − R²) du`**, `R` the surface's radius at its level: the
    /// strip between it and the surface, per unit of level.
    pub(super) fn gain(&self, surface: T) -> T {
        let grown = (self.radius - surface) * (self.radius + surface);
        grown * self.own * T::from_f64(0.5) + self.moment
    }

    /// Every number it is read from that is a length, its directions' by its
    /// radius: what [`second_order_rate`] is a rate in. `axis` is the
    /// surface's.
    pub(super) fn rests(&self, axis: Vec3<T>, slope: T) -> RestsOn<T> {
        let [a, b] = self.from;
        let (m, off) = (self.normal, self.off);
        RestsOn::at_most(slope, [off.x, off.y, off.z, self.radius])
            .and(RestsOn::at_most(slope, [a.x, a.y, a.z, b.x, b.y, b.z]))
            .and(RestsOn::at_most(
                slope * self.radius,
                [self.own, m.x, m.y, m.z, axis.x, axis.y, axis.z],
            ))
    }

    /// The least radius it and the circle about the axis at the radius
    /// `surface` stand at.
    pub(super) fn least_radius(&self, surface: T) -> T {
        surface.min(self.radius)
    }

    /// How far it stands from the circle about the axis at the radius `R`:
    /// its centre's offset, its tip and its radius' excess, each at its
    /// longest.
    pub(super) fn stand(&self, surface: T) -> T {
        self.off.norm() + self.radius * self.tip.norm() + (self.radius - surface).abs()
    }
}
