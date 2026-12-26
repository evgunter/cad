//! **A body cut by a rod, and the rod subtracted from it again**
//! (`work/sectarms/a-ball-cut-by-a-rod-combines-with-neither-again.md`).
//!
//! A rod off its partner's axis meets it in a curve no conic is, so the
//! cut keeps a fitted spline edge between the partner's face and the
//! rod's. Taken with the rod again, the hole's wall is glued to the rod's
//! wall, and that edge bounds the glued face: it lies on the rod's wall by
//! the glue's record (`crates/topo/README.md`, C4). Every stage reads the
//! record: the crossing search, a corner where the two solids share a
//! vertex, and a corner that pierces the rod's wall inside it. The answer
//! is the cut body itself.
//!
//! The volumes are read against the partner's chord along the rod,
//! integrated over the rod's disc, which no part of the kernel computes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled, finished, revolved_about_y};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::{AtRestBody, BooleanDecision, BooleanError, BooleanResult, Coincide};

/// A `z` rod: its axis `(x, y)`, its radius, and its span.
struct Rod {
    at: (f64, f64),
    r: f64,
    z: (f64, f64),
}

impl Rod {
    fn body(&self, tol: Tol) -> AtRestBody<f64> {
        let disc = profile::circle(Point2::new(self.at.0, self.at.1), self.r, tol).unwrap();
        let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, self.z.0));
        let p = profile::Profile::new(plane, vec![disc.into()])
            .validate(tol)
            .unwrap();
        let (depth, side) = (self.z.1 - self.z.0, ExtrudeSide::Along);
        let rod = extrude(&p, Extrusion::straight(depth, side), tol).unwrap();
        finished("the rod", rod.body.into_body(), tol)
    }

    /// `∫ chord` over the rod's disc, by midpoints in radius and angle.
    fn shares(&self, chord: impl Fn(f64, f64) -> f64) -> f64 {
        let (rings, turns) = (1500, 1500);
        let (dr, da) = (self.r / f64::from(rings), TAU / f64::from(turns));
        (0..rings)
            .map(|i| {
                let r = (f64::from(i) + 0.5) * dr;
                let ring: f64 = (0..turns)
                    .map(|j| {
                        let (s, c) = ((f64::from(j) + 0.5) * da).sin_cos();
                        chord(self.at.0 + r * c, self.at.1 + r * s)
                    })
                    .sum();
                ring * r * dr * da
            })
            .sum()
    }
}

/// Half of the zero band and just under it, along `x` and along `y`. A move
/// between them can refuse
/// (`work/splice/a-cut-body-less-its-tool-moved-within-the-band-refuses-past-the-glue.md`).
const EVERY_WAY: [(f64, f64); 4] = [(0.5, 0.0), (0.0, 0.5), (0.99, 0.0), (0.0, 0.99)];

fn volume(body: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let asked = topo::test_support::pinned_resolution(tol);
    let read = topo::mass_properties(body, tol, asked).unwrap().enclosure;
    (read.volume, read.volume_pad)
}

fn built(r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the operation builds: {other:?}"),
    }
}

fn counts(b: &AtRestBody<f64>) -> [usize; 3] {
    [b.vertices().count(), b.edges().count(), b.faces().count()]
}

/// `(A ∖ B) ∖ B` is `A ∖ B`: its volume within the two pads, the same
/// vertices, edges and faces, and a closed mesh. `A ∖ B`'s own volume is
/// `kept`, within `close`, the quadrature's error.
///
/// So it is with `B` moved by each of `moves`, in zero bands along `x` and
/// `y`: the walls glue as before, and no stage measures between them.
fn holds(
    a: &AtRestBody<f64>,
    rod: &Rod,
    (kept, close): (f64, f64),
    want: [usize; 3],
    moves: &[(f64, f64)],
) {
    let tol = Tol::witness();
    let b = rod.body(tol);
    let cut = built(topo::subtract(a, &b, tol));
    let (v, pad) = volume(&cut, tol);
    assert!(
        (v - kept).abs() <= pad + close,
        "{v} ± {pad:e} against {kept}"
    );
    assert_eq!(counts(&cut), want, "the cut");
    let again = built(topo::subtract(&cut, &b, tol));
    let (w, pad_again) = volume(&again, tol);
    assert!(
        (w - v).abs() <= pad + pad_again,
        "{w} ± {pad_again:e} against {v} ± {pad:e}"
    );
    assert_eq!(counts(&again), want, "cut again");
    for &(dx, dy) in moves {
        let at = (rod.at.0 + dx * tol.eps(), rod.at.1 + dy * tol.eps());
        let moved = Rod { at, ..*rod }.body(tol);
        let again = built(topo::subtract(&cut, &moved, tol));
        let (w, pad_again) = volume(&again, tol);
        // The rod's wall is under 2π · 0.4 · 4 square.
        let slid = 11.0 * tol.eps();
        assert!(
            (w - v).abs() <= pad + pad_again + slid,
            "moved ({dx}, {dy}): {w} ± {pad_again:e} against {v} ± {pad:e}"
        );
        assert_eq!(counts(&again), want, "moved ({dx}, {dy})");
    }
    let mesh = mesh::tessellate(&again, 5e-2, tol).unwrap();
    mesh::validate::check_mesh(&mesh).unwrap();
}

/// The refusal of a corner whose dividing ray leaves along the hole's edge
/// within the band
/// (`work/splice/a-corners-divider-along-the-partners-edge-in-band-refuses-the-corner.md`),
/// or, for the cylinder at the least ε, of a bound the partner's curvature
/// charge does not clear.
/// Red where the operation builds: hold it as the others are then.
fn refuses_at_the_divider(r: Result<BooleanResult<f64>, BooleanError>) {
    let at_the_divider = matches!(
        &r,
        Err(BooleanError::Escalated(asked)) if matches!(
            asked.decision(),
            BooleanDecision::Coincidence(Coincide::SectorSide, _) | BooleanDecision::PierceCurvature
        )
    );
    assert!(at_the_divider, "{r:?}");
}

/// A ball of radius 1, by a rod through it: the cut's edges are two closed
/// splines, one at each side of the ball. At the least ε the hole's edge leaves
/// the rod's seam off its dividing ray by more than the zero band, and the
/// corner refuses ([`refuses_at_the_divider`]).
#[test]
fn a_ball_cut_by_a_rod() {
    let tol = Tol::witness();
    let ball = finished(
        "the ball",
        ball_poled(1.0, Vec3::zero(), Vec3::unit_z(), tol),
        tol,
    );
    let rod = Rod {
        at: (0.3, 0.0),
        r: 0.4,
        z: (-2.0, 2.0),
    };
    let gone = rod.shares(|x, y| 2.0 * (1.0 - x * x - y * y).sqrt());
    if tol.eps() < 1e-10 {
        let b = rod.body(tol);
        let cut = built(topo::subtract(&ball, &b, tol));
        refuses_at_the_divider(topo::subtract(&cut, &b, tol));
        return;
    }
    holds(
        &ball,
        &rod,
        (4.0 / 3.0 * PI - gone, 1e-6),
        [4, 7, 3],
        &[(0.99, 0.0)],
    );
}

/// A body of revolution about `y`, its profile given corner by corner with
/// each side's bulge.
fn revolved(what: &str, side: &[(f64, f64, f64)], tol: Tol) -> AtRestBody<f64> {
    let side = side.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    let body = revolved_about_y(side.collect(), Revolution::Full, tol);
    finished(what, body, tol)
}

/// A cylinder of radius 1 about `y`, by a thinner rod across it. At the
/// least ε the hole's edge reads no bound on how it curves away at a corner
/// of the rod's seam, and the rod refuses to be taken again.
///
/// The rod is moved half the zero band and no more: at 0.99 of it the cut's
/// edge, fitted, lies 1.04 zero bands off the moved wall, and refuses
/// (`work/splice/a-cut-body-less-its-tool-moved-within-the-band-refuses-past-the-glue.md`).
#[test]
fn a_cylinder_cut_by_a_rod() {
    let tol = Tol::witness();
    let side = [
        (0.0, -2.0, 0.0),
        (1.0, -2.0, 0.0),
        (1.0, 2.0, 0.0),
        (0.0, 2.0, 0.0),
    ];
    let cylinder = revolved("the cylinder", &side, tol);
    let rod = Rod {
        at: (0.3, 0.1),
        r: 0.4,
        z: (-2.0, 2.0),
    };
    let gone = rod.shares(|x, _| 2.0 * (1.0 - x * x).sqrt());
    if tol.eps() < 1e-10 {
        let b = rod.body(tol);
        let cut = built(topo::subtract(&cylinder, &b, tol));
        let (v, pad) = volume(&cut, tol);
        assert!((v - (4.0 * PI - gone)).abs() <= pad + 1e-6, "{v} ± {pad:e}");
        assert_eq!(counts(&cut), [6, 9, 5], "the cut");
        let again = topo::subtract(&cut, &b, tol);
        assert!(
            matches!(&again, Err(BooleanError::Escalated(asked))
                if asked.decision() == BooleanDecision::PierceCurvature),
            "{again:?}"
        );
        return;
    }
    holds(
        &cylinder,
        &rod,
        (4.0 * PI - gone, 1e-6),
        [6, 9, 5],
        &[(0.5, 0.0)],
    );
}

/// A cone's frustum about `y`, by a rod across it.
#[test]
fn a_cone_cut_by_a_rod() {
    let tol = Tol::witness();
    let side = [
        (0.0, -1.0, 0.0),
        (1.5, -1.0, 0.0),
        (0.5, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ];
    let cone = revolved("the cone", &side, tol);
    let rod = Rod {
        at: (0.3, 0.1),
        r: 0.3,
        z: (-2.0, 2.0),
    };
    let gone = rod.shares(|x, y| 2.0 * ((1.0 - 0.5 * y).powi(2) - x * x).sqrt());
    let whole = PI * 2.0 / 3.0 * (1.5 * 1.5 + 1.5 * 0.5 + 0.5 * 0.5);
    holds(&cone, &rod, (whole - gone, 1e-6), [6, 9, 5], &[(0.99, 0.0)]);
}

/// A torus about `y`, by a rod across its tube. An edge of the hole runs
/// between a vertex both solids share and one inside the rod's wall, so
/// its two ends are read by two stages, both by the record.
#[test]
fn a_torus_cut_by_a_rod() {
    let tol = Tol::witness();
    let torus = revolved("the torus", &[(1.5, 0.0, 1.0), (2.5, 0.0, 1.0)], tol);
    let rod = Rod {
        at: (2.0, 0.1),
        r: 0.2,
        z: (-2.0, 2.0),
    };
    // At `(x, y)` the tube is `2 − h ≤ √(x² + z²) ≤ 2 + h`.
    let gone = rod.shares(|x, y| {
        let h = (0.25 - y * y).sqrt();
        let up_to = |r: f64| (r * r - x * x).max(0.0).sqrt();
        2.0 * (up_to(2.0 + h) - up_to(2.0 - h))
    });
    let whole = 2.0 * PI * PI * 2.0 * 0.25;
    holds(&torus, &rod, (whole - gone, 1e-4), [10, 16, 4], &EVERY_WAY);
}

/// **A torus cut by a plane off its axis answers the cutting brick
/// again.** The cut's edges are fitted splines in the plane the brick's
/// flat side is glued on: an end of one is on that plane by the record, and
/// no bend is asked of it there. The near half less the brick is the near
/// half, and the far half less it is nothing, with the brick where it was
/// and moved up to just under the zero band either way across the cut.
///
/// The two halves refuse their union. At 1e-6 and 1e-9 it is at the result's
/// own seam, the cut edge left between two faces of the one torus, which no
/// reading carries as smooth over its whole span
/// (`work/splice/a-cut-torus-united-with-its-other-half-finds-no-ray-to-read-its-face.md`).
/// At the least ε it is at a corner before that, where two copies of the cut
/// edge are read against each other
/// (`work/splice/two-copies-of-one-cut-edge-are-measured-as-sector-bounds.md`).
#[test]
fn a_torus_cut_by_a_plane_answers_the_brick_again() {
    let tol = Tol::witness();
    let torus = revolved("the torus", &[(1.0, 0.0, 1.0), (3.0, 0.0, 1.0)], tol);
    let beyond = |x: f64| {
        let brick = sweep::test_support::brick::<f64>((x, 5.0), (-3.0, 3.0), (-5.0, 5.0), tol);
        finished("the brick", brick, tol)
    };
    let near = built(topo::subtract(&torus, &beyond(1.5), tol));
    let far = built(topo::intersect(&torus, &beyond(1.5), tol));
    let ((v, pad), (w, pad_far)) = (volume(&near, tol), volume(&far, tol));
    assert!(
        (v + w - 4.0 * PI * PI).abs() <= pad + pad_far,
        "{v} ± {pad:e} and {w} ± {pad_far:e}"
    );
    for k in [0.0, 0.99, -0.99] {
        let brick = beyond(1.5 + k * tol.eps());
        let again = built(topo::subtract(&near, &brick, tol));
        let (u, pad_again) = volume(&again, tol);
        // The cut is under 2 · 6 square.
        let slid = 12.0 * tol.eps();
        assert!(
            (u - v).abs() <= pad + pad_again + slid,
            "moved {k}: {u} ± {pad_again:e} against {v} ± {pad:e}"
        );
        assert_eq!(counts(&again), counts(&near), "moved {k}");
        let gone = topo::subtract(&far, &brick, tol);
        assert!(matches!(gone, Ok(BooleanResult::Empty)), "{k}: {gone:?}");
    }
    for (first, second) in [(&near, &far), (&far, &near)] {
        let united = topo::union(first, second, tol);
        let stops = if tol.eps() < 1e-10 {
            matches!(
                &united,
                Err(BooleanError::Escalated(asked))
                    if matches!(
                        asked.decision(),
                        topo::BooleanDecision::Coincidence(topo::Coincide::SectorSide, _)
                    )
            )
        } else {
            matches!(united, Err(BooleanError::SeamUnspanned { .. }))
        };
        assert!(stops, "{united:?}");
    }
}
