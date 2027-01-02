//! **Two walls of two threads, asked how far apart they are**: told to stand
//! farther than a bound by their sections ([`crate::screw_faces::between`]),
//! and where they are not, a pair of points to measure.
//!
//! A flank stands as far from another all along its thread, so a walk of
//! cells would have to cut the whole of both before it told a bound near that
//! distance. The points that [`nearest`] finds are a candidate like a cell's
//! own and prove nothing: the verifier places each on its face and measures.

use geom::Surface;
use geom_core::interval::certified_hi;
use geom_core::scalar_map::Reads as _;
use geom_core::{Band, Interval, Point3, Real, RigidMotion};

use super::{Window, station_jet};
use crate::screw_faces::between::{Placed, faces_stand_apart, turns};

/// How many places are tried along a section, and how many round a turn. They
/// choose where the search starts.
const ACROSS: u32 = 5;
const ROUND: f64 = 16.0;
/// The most places that are tried along a thread, however long it is.
const MOST: f64 = 512.0;
/// How many times the search goes from one wall to the other and back, and the
/// steps of each.
const TURNS: usize = 12;
const STEPS: usize = 3;

type Station = (f64, f64);

/// A window's motion at the reading's enclosure. The outer `None` is a motion
/// that has none.
#[allow(clippy::option_option)] // a window that stands in the question's frame has no motion
fn motion<T: geom_brep::ScalarLanes>(w: &Window<'_, T>) -> Option<Option<RigidMotion<Interval>>> {
    match &w.placed {
        None => Some(None),
        Some(through) => through.motion.structure_brackets().map(Some),
    }
}

/// Whether the two windows' faces stand farther apart than `bound` and the
/// band, by a thread's section.
pub(super) fn apart<T: geom_brep::ScalarLanes>(
    x: &Window<'_, T>,
    y: &Window<'_, T>,
    bound: Interval,
    band: Band,
) -> bool {
    let (Some(one), Some(two)) = (motion(x), motion(y)) else {
        return false;
    };
    let (x, y) = (
        Placed {
            body: x.body,
            face: x.face,
            at: one.as_ref(),
        },
        Placed {
            body: y.body,
            face: y.face,
            at: two.as_ref(),
        },
    );
    faces_stand_apart(x, y, certified_hi(bound).max(0.0), band)
}

/// The stations of a wall's window that the search starts from, with their
/// points.
fn starts<T: geom_brep::ScalarLanes>(w: &Window<'_, T>) -> Option<Vec<(Station, Point3<f64>)>> {
    let turns = turns(w.body, w.face)?;
    let along = (turns * ROUND).clamp(ROUND, MOST).ceil();
    let between = |(a, b): (f64, f64), share: f64| a + (b - a) * share;
    let mut found = Vec::new();
    for i in 0..ACROSS {
        let u = between(w.u, f64::from(i) / f64::from(ACROSS - 1));
        let mut k = 0.0;
        while k <= along {
            let at = (u, between(w.v, k / along));
            found.push((at, station_jet(&w.surface, at).0));
            k += 1.0;
        }
    }
    Some(found)
}

/// **A station of each wall, as near each other as a search finds**: from the
/// nearest two of the starts, each carried in turn to its foot on the other
/// wall, and held in its window. `None` where either face is no thread's wall.
pub(super) fn nearest<T: geom_brep::ScalarLanes>(
    x: &Window<'_, T>,
    y: &Window<'_, T>,
) -> Option<(Station, Station)> {
    let (a, b) = (starts(x)?, starts(y)?);
    let pairs = a.iter().flat_map(|p| b.iter().map(move |q| (p, q)));
    let (&(mut p, _), &(mut q, _)) = pairs.min_by(|(p, q), (r, s)| {
        (p.1 - q.1)
            .norm_squared()
            .total_cmp(&(r.1 - s.1).norm_squared())
    })?;
    for _ in 0..TURNS {
        q = foot(y, q, station_jet(&x.surface, p).0);
        p = foot(x, p, station_jet(&y.surface, q).0);
    }
    Some((p, q))
}

/// The foot of `of` on a wall, sought from the station `at` and held in the
/// window.
fn foot<T: Real>(w: &Window<'_, T>, mut at: Station, of: Point3<f64>) -> Station {
    let surface: &Surface<Interval> = &w.surface;
    for _ in 0..STEPS {
        let (p, du, dv) = station_jet(surface, at);
        let off = of - p;
        let (uu, uv, vv) = (du.dot(du), du.dot(dv), dv.dot(dv));
        let (ou, ov) = (off.dot(du), off.dot(dv));
        let det = uu * vv - uv * uv;
        let u = (at.0 + (ou * vv - ov * uv) / det).clamp(w.u.0, w.u.1);
        // Where the one is held at its window's end, the other goes alone.
        let v = at.1 + (ov - uv * (u - at.0)) / vv;
        let next = (u, v.clamp(w.v.0, w.v.1));
        if !(next.0.is_finite() && next.1.is_finite()) {
            break;
        }
        at = next;
    }
    at
}
