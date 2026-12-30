//! **How far two faces part off their edge** over the run that both have:
//! what an edge's class is read by, a crease or not
//! (`crates/topo/README.md`, "How the wedge at an edge is read").
//!
//! At a station the faces leave the edge at the angle `θ` between their
//! tangent planes, off the nearest of `0`, `π` and `2π`, and bend by their
//! relative normal curvature across the edge, `κ_rel`. Over the shorter
//! face's run `R`, bending toward each other at worst, they part by
//!
//! `m = max over 0 ≤ s ≤ R of (sin θ·s − ½|κ_rel|·s²)`,
//!
//! `sin θ·R − ½|κ_rel|R²` where the run ends first (`|κ_rel|·R ≤ sin θ`) and
//! `sin²θ / 2|κ_rel|` where the bend turns the faces back first. The edge is
//! a crease where `m` is past the band.
//!
//! # The sine that is just past the band
//!
//! `m` grows with `sin θ`, so one sine parts the faces by exactly `E`, the
//! band's escalation. With `h = ½|κ_rel|R²/E`, the first form gives
//! `sin θ = (E/R)·(1 + h)`, which its own condition holds to `h ≤ 1`, and the
//! second `sin θ = √(2|κ_rel|E) = (E/R)·2√h` past that. So `m ≥ E` exactly
//! where `sin θ·L ≥ E`, with
//!
//! `L = R / (2·√max(h, 1) + min(h, 1) − 1)`,
//!
//! an arm that holds no sine. **Every reader of a crease levers its sine at
//! this one arm** ([`Shorter::lever`]): a station's class, the turn that
//! carries it between stations, and the reading of the whole edge.
//!
//! # The relative curvature from above
//!
//! The plane across the edge holds both normals, so each face's section by
//! it is a normal section, of the curvature `kᵢ` that the face has along
//! `n̂ᵢ × τ̂`. Take `k₂` with the sign of `n̂₁·n̂₂`, so that both are read
//! against normals on one side. In the frame of the first face the second's
//! section has the second-order coefficient `k₂·cos θ − k₁·cos²θ`, twice
//! over, which is `cos θ·[(k₂ − k₁) + k₁(1 − cos θ)]`. As
//! `1 − cos θ ≤ sin²θ` on `[0, π/2]`, and the frame may be either face's,
//!
//! `|κ_rel| ≤ min(|k₁ − k₂| + sin²θ·K, |k₁| + |k₂|)`, `K = max(|k₁|, |k₂|)`.
//!
//! `|k₁ − k₂|` alone is no bound: two faces of one large curvature at a
//! shallow angle read zero by it.

use geom::{Curve3, Surface};
use geom_core::{Band, Decide, Held, Indeterminate, Lever, Margin, Point3, Real, Vec3};

use crate::dihedral::{FaceJet, WedgeRead};

/// **The shorter face's run, and how the two faces bend over it**: the
/// lengths a crease's sine is levered by (module docs).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shorter<T: Real> {
    /// The run, from below.
    run: Lever<Held<T>>,
    /// The bend, from above; `None` where neither face bends.
    bend: Option<Held<T>>,
    band: Band,
}

impl<T: Real> Shorter<T> {
    /// `run`, from below, over which nothing bends.
    pub(crate) fn flat(run: Lever<T>, band: Band) -> Self {
        Self {
            run: run.held_read(),
            bend: None,
            band,
        }
    }

    /// With `bend` more, from above.
    pub(crate) fn bent(self, bend: Held<T>) -> Self {
        Self {
            bend: Some(self.bend.map_or(bend, |held| held + bend)),
            ..self
        }
    }

    /// **The arm `L` that a crease's sine is levered at** (module docs), from
    /// below: the one home of it.
    pub(crate) fn lever(self) -> Lever<Held<T>> {
        let escalate = Held::read(self.band.escalate_width().at());
        self.bend
            .map_or(self.run, |bend| self.run.within_bend(bend, escalate))
    }

    /// The parting `m` itself (module docs) at the sine `sin`, over a run that
    /// is one.
    fn parting(self, sin: Held<T>) -> Held<T> {
        use geom_core::Arithmetic;
        let run = self.run.length();
        let bend = self.bend.unwrap_or_else(|| Held::read(T::zero()));
        let farthest = sin / Arithmetic::max(bend, sin / run);
        sin * farthest - bend * Arithmetic::powi(farthest, 2) / Held::read(T::integer(2))
    }
}

/// **`|κ_rel|` from above** (module docs), the one home of the bound: of two
/// faces whose bends across the edge, the second's read against the first's
/// side, are `apart` from each other, bend by `most` each, and whose normals
/// stand at a sine whose square is `squared`, each from above.
fn relative<T: Real>(apart: T, most: [T; 2], squared: T) -> T {
    let [a, b] = most;
    (apart + spread(squared, most)).min(a + b)
}

/// `sin²θ·K`: what is lost by reading two bends each against its own normal.
pub(crate) fn spread<T: Real>(squared: T, [k1, k2]: [T; 2]) -> T {
    squared * k1.abs().max(k2.abs())
}

/// **How `face` bends across an edge along the unit direction `tau` at `p`**,
/// against its own normal, which is given with it.
pub(crate) fn across<T: Decide>(face: &FaceJet<'_, T>, p: Point3<T>, tau: Vec3<T>) -> (T, Vec3<T>) {
    let n = face.normal(p);
    let bend = match face {
        // Across `τ` a cylinder turns off its rulings by as much as `τ` turns
        // onto them. Read so, off no normal, a rim held in a box still bends
        // by none.
        FaceJet::Implicit(Surface::Cylinder { frame, radius }) => {
            tau.dot(frame.axis()).powi(2) / radius.get()
        }
        _ => face.bend(p, n.cross(tau).normalize(), n.norm()),
    };
    (bend, n)
}

/// How far the two faces' bends across an edge stand from each other at a
/// point, the second's read against the normal on the first's side, and each
/// unsigned.
fn apart_at<T: Decide>(faces: [FaceJet<'_, T>; 2], p: Point3<T>, tau: Vec3<T>) -> (T, [T; 2]) {
    let [(k1, n1), (k2, n2)] = faces.map(|face| across(&face, p, tau));
    // copysign-mint: asked — the second face's curvature is read against the normal on the first's side
    let apart = (k1 - k2 * n1.dot(n2).unit_sign()).abs();
    (apart, [k1.abs(), k2.abs()])
}

/// The faces' relative curvature across the edge along `tangent` at `p`,
/// unsigned and from above, their normals at the sine `sin` (module docs);
/// `None` where both are planes.
fn bend_across<T: Decide>(
    faces: [FaceJet<'_, T>; 2],
    p: Point3<T>,
    tangent: Vec3<T>,
    sin: T,
) -> Option<T> {
    if faces
        .iter()
        .all(|f| matches!(f, FaceJet::Implicit(Surface::Plane { .. })))
    {
        return None;
    }
    let (apart, most) = apart_at(faces, p, tangent.normalize());
    Some(relative(apart, most, sin.powi(2)))
}

/// **Two analytic faces' relative curvature across a stretch of their edge**,
/// unsigned and from above, as [`bend_across`] reads it at a point; `None`
/// where neither bends.
///
/// Each bends by `most` at the most (`None` for one that does not bend). What
/// they bend from each other is read at the stretch's middle, and moves from
/// there by no more than each face's own bend does
/// ([`crate::curvature_arm::bend_rate_along`]); `joint` is a bound of it that
/// the caller holds. It takes the two on one side of each other, which they
/// are at every point where they are at one, unless their normals come square:
/// `squared` is the most that the square of their sine is, and where that is
/// not under one, or a face's bend has no rate, they bend by both together.
pub(crate) fn bend_over<T: Decide>(
    faces: [&Surface<T>; 2],
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    most: [Option<T>; 2],
    squared: Option<T>,
    joint: impl FnOnce() -> Option<T>,
) -> Option<T> {
    let [a, b] = match most {
        [None, None] => return None,
        [Some(one), None] | [None, Some(one)] => return Some(one),
        [Some(a), Some(b)] => [a, b],
    };
    let together = Some(a + b);
    let Some(squared) = squared.filter(|s| (T::one() - *s).structure_positive()) else {
        return together;
    };
    let middle = || {
        let rate = |face| crate::curvature_arm::bend_rate_along(face, carrier, (t0, t1));
        let rates = rate(faces[0])? + rate(faces[1])?;
        let t = geom::mid_param(t0, t1);
        let half = geom::carrier_speed::length_hi(carrier, t0, t)
            .max(geom::carrier_speed::length_hi(carrier, t, t1));
        let tau = carrier.deriv(t).normalize();
        let (apart, _) = apart_at(faces.map(FaceJet::Implicit), carrier.eval(t), tau);
        Some(apart + rates * half)
    };
    let apart = match (middle(), joint()) {
        (Some(a), Some(b)) => a.min(b),
        (Some(one), None) | (None, Some(one)) => one,
        (None, None) => return together,
    };
    Some(relative(apart, [a, b], squared))
}

/// The run and the bend at one station of an edge along `tangent`.
fn shorter_at<T: Decide>(
    faces: [FaceJet<'_, T>; 2],
    p: Point3<T>,
    tangent: Vec3<T>,
    sin: T,
    (run, band): (Lever<T>, Band),
) -> Shorter<T> {
    let shorter = Shorter::flat(run, band);
    bend_across(faces, p, tangent, sin).map_or(shorter, |bend| shorter.bent(Held::read(bend)))
}

/// **The arm a crease's sine is levered at, at one station** of an edge
/// along `tangent` whose shorter face runs `run` from it: [`Shorter::lever`]
/// over the faces' own bend there.
pub(crate) fn station_lever<T: Decide>(
    faces: [FaceJet<'_, T>; 2],
    p: Point3<T>,
    tangent: Vec3<T>,
    sin: T,
    over: (Lever<T>, Band),
) -> Lever<Held<T>> {
    shorter_at(faces, p, tangent, sin, over).lever()
}

/// **Whether two faces at the sine `sin` part past the band** over the run
/// that both have (module docs), at a station of their edge: a crease there,
/// where the tangent planes differ.
///
/// # Errors
///
/// The parting `m`, not past the band. A run from below and a bend from above
/// show nothing where they do not show a crease, so it is open.
pub(crate) fn parts<T: Decide>(
    faces: [FaceJet<'_, T>; 2],
    p: Point3<T>,
    tangent: Vec3<T>,
    sin: T,
    (run, band): (Lever<T>, Band),
) -> Result<(), Indeterminate> {
    let past = |margin: Margin<T::Value, geom_core::HeldTerms>| {
        crate::dihedral::decide_positive(WedgeRead::Parting, margin.lower_bound(), band)
    };
    let sine = Held::read(sin);
    let shorter = shorter_at(faces, p, tangent, sin, (run, band));
    past(Margin::held_levered(sine, shorter.lever())).map_err(|undecided| {
        // A run that may be none has no parting to quote.
        if !run.length().structure_positive() {
            return undecided.erased();
        }
        // The refusal quotes the parting, whose own tolerance decides it: the
        // arm is another at another band.
        match past(Margin::held(shorter.parting(sine))) {
            Err(quoted) => quoted.erased(),
            Ok(()) => undecided.erased(),
        }
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom::Frame;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Size, Vec3};

    /// **A bore known to a wide box is a crease at its rim over all of it**: a
    /// radius anywhere from `0.09` to `0.41` and a height anywhere from `0.34`
    /// to `0.66` leave the rim its right angle, a wall that runs its height and
    /// does not bend along it, and a plate whose corner stands clear.
    ///
    /// Red if the wall's bend is read along a direction taken off its normal,
    /// or if the rim's axis is read off its points or a corner's distance from
    /// it through a region's bounds, each of which the box widens.
    #[test]
    fn a_boxed_bores_rim_is_a_crease_over_its_box() {
        let boxed = |a, b| Interval::from_bounds(a, b);
        let at = Interval::from_f64;
        let (radius, height) = (boxed(0.09, 0.41), boxed(0.34, 0.66));
        let zero = at(0.0);
        let axis = Vec3::new(zero, zero, at(-1.0));
        let along = Vec3::new(at(1.0), zero, zero);
        let centre = Point3::new(zero, zero, height);
        let rim = Curve3::circle(centre, axis, Size::fixture(radius), along);
        let corner = Point3::new(at(1.0), at(1.0), height);
        let run =
            crate::BoundaryStations::of_boundary([], [corner]).run_from_edge(&rim, (zero, at(1.0)));
        let least = 2.0_f64.sqrt() - 0.41;
        let read = run.length().lo();
        assert!(read > least - 1e-12 && read <= least + 1e-12, "{read}");

        let wall = Surface::Cylinder {
            frame: Frame::new(centre, axis, along),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let plate = Surface::Plane {
            frame: Frame::new(centre, axis, along),
        };
        let t = at(0.7);
        let faces = [&wall, &plate].map(FaceJet::Implicit);
        let (p, tangent) = (rim.eval(t), rim.deriv(t));
        let bend = bend_across(faces, p, tangent, at(1.0)).unwrap();
        assert_eq!(bend.hi(), 0.0);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let depth = geom_core::test_support::fixture_lever(at(0.34));
        assert!(parts(faces, p, tangent, at(1.0), (depth, band)).is_ok());
    }

    /// **Two walls that bend the same way bend from each other by the
    /// difference**, over a whole edge as at a point of it: two unit cylinders
    /// along a ruling, one leaning off the other by a hundredth, by a
    /// ten-thousandth of what each bends; and by the sum where one is turned to
    /// bend the other way. Two tubes along one parallel likewise, whose bends
    /// differ by a tenth.
    ///
    /// Red, at two and at the tubes' sum, where the two bends are added.
    #[test]
    fn walls_that_bend_one_way_bend_from_each_other_by_the_difference() {
        let tol = geom_core::Tol::witness();
        let wall = |angle: f64| Surface::Cylinder {
            frame: Frame::new(
                Point3::new(0.0, 0.0, 0.0) - Vec3::new(angle.cos(), angle.sin(), 0.0),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(1.0, tol),
        };
        let bend = |faces: [&Surface<f64>; 2], edge: &Curve3<f64>, sin: f64| {
            let span = (0.0, 1.0);
            let most =
                faces.map(|face| crate::curvature_arm::sharpest_bend_along(face, edge, span));
            let sin2 = Some(sin.powi(2));
            bend_over(faces, edge, span, most, sin2, || None).unwrap()
        };
        let ruling = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_z());
        let one = wall(0.0);
        for (angle, least, most) in [
            (0.01, 0.9e-4, 1.1e-4),
            (core::f64::consts::PI - 0.01, 2.0 - 1e-12, 2.0 + 1e-12),
        ] {
            let got = bend([&one, &wall(angle)], &ruling, 0.01_f64.sin());
            assert!((least..=most).contains(&got), "{angle}: {got}");
        }

        // Two tubes that hold the unit circle about z, their middles a hair
        // from in line with it.
        let tube = |r: f64, up: f64| Surface::Torus {
            frame: Frame::new(
                Point3::new(0.0, 0.0, -r * up.sin()),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            ring: geom::RingTorus::fixture(1.0 + r * up.cos(), r, tol),
        };
        let rim = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let got = bend([&tube(0.5, 0.0), &tube(0.4, 0.01)], &rim, 0.01_f64.sin());
        assert!((0.5..0.501).contains(&got), "{got}");
    }
}
