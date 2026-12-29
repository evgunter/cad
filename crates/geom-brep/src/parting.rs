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

use geom::Surface;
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
    let tau = tangent.normalize();
    let [(k1, n1), (k2, n2)] = faces.map(|f| {
        let n = f.normal(p);
        let length = n.norm();
        let k = match f {
            // Across `τ` a cylinder turns off its rulings by as much as `τ`
            // turns onto them. Read so, off no normal, a rim held in a box
            // still bends by none.
            FaceJet::Implicit(Surface::Cylinder { frame, radius }) => {
                tau.dot(frame.axis()).powi(2) / radius.get()
            }
            _ => f.bend(p, n.cross(tau).normalize(), length),
        };
        (k, n)
    });
    // copysign-mint: asked — the second face's curvature is read against the normal on the first's side
    let k2 = k2 * n1.dot(n2).unit_sign();
    let turn = sin.powi(2) * k1.abs().max(k2.abs());
    Some(((k1 - k2).abs() + turn).min(k1.abs() + k2.abs()))
}

/// **The arm a crease's sine is levered at, at one station** of an edge
/// along `tangent` whose shorter face runs `run` from it: [`Shorter::lever`]
/// over the faces' own bend there.
pub(crate) fn station_lever<T: Decide>(
    faces: [FaceJet<'_, T>; 2],
    p: Point3<T>,
    tangent: Vec3<T>,
    sin: T,
    (run, band): (Lever<T>, Band),
) -> Lever<Held<T>> {
    let shorter = Shorter::flat(run, band);
    bend_across(faces, p, tangent, sin)
        .map_or(shorter, |bend| shorter.bent(Held::read(bend)))
        .lever()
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
    let lever = station_lever(faces, p, tangent, sin, (run, band));
    past(Margin::held_levered(Held::read(sin), lever)).map_err(|undecided| {
        // A run that may be none has no parting to quote.
        if !run.length().structure_positive() {
            return undecided.erased();
        }
        // The refusal quotes the parting, whose own tolerance decides it: the
        // arm is another at another band.
        let bend = bend_across(faces, p, tangent, sin).unwrap_or_else(T::zero);
        let farthest = sin / bend.max(sin / run.length());
        let parting = sin * farthest - bend * farthest.powi(2) / T::integer(2);
        match past(Margin::held(Held::bound_read(parting))) {
            Err(quoted) => quoted.erased(),
            Ok(()) => undecided.erased(),
        }
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom::{Curve3, Frame};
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
}
