//! **A rod's end where the inset slides a seam past a corner**, for the
//! shell's rows on an opening there, from the `sweep` and `step-import`
//! suites.
//!
//! The rod is 100 mm round about `z`, 600 mm long, its far end cut 30 mm lower
//! over `y < 0`. The end that is left, at its full height, is a segment of a
//! disc between a wall crossing it square and the rod's own arc, on which a
//! seam of the rod can come to end.

use geom_core::{Point2, Tol, Vec3};
use topo::{AtRestBody, BooleanResult, FaceKey};

use super::crossed_run::rod_of_arcs;
use super::{finished, prism_at};

/// The rod's radius.
const BIG: f64 = 0.1;

/// The height of its end, and its foot as far below.
const REACH: f64 = 0.3;

/// What crosses the end, round about `x` at the height of the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Across {
    /// A groove of 60 mm radius, with a post standing up through the middle of
    /// the arc. The seam at 40.1° stands on the arc of the end
    /// (`100·sin 40.1° = 64.4 > 60`), and on the walls inset by 10 in the
    /// groove (`90·sin 40.1° = 58.0 < 70`): the two arcs it parted are one.
    Groove,
    /// A bar of 60 mm radius, 400 mm long. The seam at 35.45° ends under it
    /// (`100·sin 35.45° = 58.0 < 60`), and on the walls inset by 10 on the arc
    /// (`90·sin 35.45° = 52.2 > 50`): the one arc is two.
    Bar,
}

/// The rod with `across` its end and every wall but that end inset by `t`.
///
/// The march along two of its rounds stops where one of its steps leaves the
/// box, and refuses where that lands within ten ε of the box. On a rod of
/// 10 mm that is most radii at ε 1e-6, and this one is ten times the size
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
        Across::Bar => 35.45,
    };
    let rod = rod_of_arcs(BIG - t, (t - REACH, REACH), 2, seam, tol);
    let low = block(0.2, (-0.2, 0.0), (0.27 - t, 0.5));
    let rod = one(topo::subtract(&finished("the rod", rod, tol), &low, tol));
    match across {
        Across::Groove => {
            let grooved = one(topo::subtract(&rod, &round(0.06 + t, REACH), tol));
            let post = block(0.03 - t, (0.075 + t, 0.14 - t), (0.2 + t, 0.4 - t));
            one(topo::union(&grooved, &post, tol))
        }
        Across::Bar => one(topo::union(&rod, &round(0.06 - t, 0.2 - t), tol)),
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
