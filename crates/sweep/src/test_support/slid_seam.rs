//! **A rod's end where the inset slides a seam past a corner**, for the
//! shell's rows on an opening there, from the `sweep` and `step-import`
//! suites.
//!
//! The rod is 10 mm round about `z`, 60 mm long, its far end cut 3 mm lower
//! over `y < 0`. The end that is left, at its full height, is a segment of a
//! disc between a wall crossing it square and the rod's own arc, on which a
//! seam of the rod can come to end.

use geom_core::{Point2, Tol, Vec3};
use topo::{AtRestBody, BooleanResult, FaceKey};

use super::crossed_run::{BIG, REACH, rod_of_arcs};
use super::{finished, prism_at};

/// What crosses the end, round about `x` at the height of the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Across {
    /// A groove of 6.1 mm radius, with a post standing up through the middle
    /// of the arc. The seam at 40.1° stands on the arc of the end
    /// (`10·sin 40.1° = 6.44 > 6.1`), and on the inset walls in the groove
    /// (`9·sin 40.1° = 5.80 < 7.1`): the two arcs it parted are one.
    Groove,
    /// A bar of 6.3 mm radius, 40 mm long. The seam at 37.5° ends under it
    /// (`10·sin 37.5° = 6.09 < 6.3`), and on the inset walls on the arc
    /// (`9·sin 37.5° = 5.48 > 5.3`): the one arc is two.
    Bar,
}

/// The rod with `across` its end and every wall but that end inset by `t`.
///
/// Where the cut of the two rounds stops marching depends on their radii. At
/// these it stops clear of the band of 1e-6, as well as of the smaller ones
/// (`work/ssi/ssi-r3-a-state-landing-in-band-outside-the-slab-escalates-the-open-end.md`).
///
/// # Panics
///
/// If a step of the build refuses.
#[must_use]
pub fn slid_seam(across: Across, t: f64, tol: Tol) -> AtRestBody<f64> {
    let one = |made: Result<BooleanResult<f64>, _>| match made {
        Ok(BooleanResult::Body(made)) => made.body,
        other => panic!("{across:?}: one body, and not {other:?}"),
    };
    let block = |x: f64, (y0, y1): (f64, f64), (z0, z1): (f64, f64)| {
        let corners = [(-x, y0), (x, y0), (x, y1), (-x, y1)];
        let corners = corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
        finished("a block", prism_at(corners, z0, z1 - z0, tol), tol)
    };
    let round = |r: f64, half: f64| {
        let rod = finished("a rod", rod_of_arcs(r, (-half, half), 2, 0.0, tol), tol);
        let shift = Vec3::new(0.0, 0.0, REACH);
        super::crossed_run::placed(
            &rod,
            (Vec3::unit_y(), core::f64::consts::FRAC_PI_2),
            shift,
            tol,
        )
    };
    let seam = match across {
        Across::Groove => 40.1,
        Across::Bar => 37.5,
    };
    let rod = rod_of_arcs(BIG - t, (t - REACH, REACH), 2, seam, tol);
    let low = block(0.020, (-0.020, 0.0), (0.027 - t, 0.050));
    let rod = one(topo::subtract(&finished("the rod", rod, tol), &low, tol));
    match across {
        Across::Groove => {
            let grooved = one(topo::subtract(&rod, &round(0.0061 + t, REACH), tol));
            let post = block(0.003 - t, (0.0075 + t, 0.014 - t), (0.020 + t, 0.040 - t));
            one(topo::union(&grooved, &post, tol))
        }
        Across::Bar => one(topo::union(&rod, &round(0.0063 - t, 0.020 - t), tol)),
    }
}

/// The end's face on `body`, [`slid_seam`]'s.
///
/// # Panics
///
/// If there is not one.
#[must_use]
pub fn slid_end(body: &AtRestBody<f64>) -> FaceKey {
    let at_the_end = |&face: &FaceKey| {
        topo::face_normal::face_plane(body, face).is_some_and(|plane| {
            plane.normal.z > 1.0 - 1e-9 && (plane.origin.z - REACH).abs() < 1e-9
        })
    };
    let found: Vec<FaceKey> = body.faces().map(|f| f.0).filter(at_the_end).collect();
    let [end] = found[..] else {
        panic!("{} faces at the end", found.len())
    };
    end
}
