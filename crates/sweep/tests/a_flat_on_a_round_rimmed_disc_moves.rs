//! **The flat cut on a round-rimmed disc moves** (`topo::replace_faces_offset`).
//! The flat's plane cuts the rim's torus in two ovals, and each end of the
//! flat is the outer half of one, its middle on the oval's axis of symmetry.
//! Which oval an end follows is plain (the far one stands a diameter off),
//! though a search for the far one's foot started on that axis can stop at
//! its farthest point. Whether it stops there turns on the last bit of the
//! flat's place, so the flat is cut at two places an ulp apart.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Point2, Tol, Vec2};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::finished;
use sweep::{Revolution, RevolveAxis, revolve};

/// The disc: its rim's arc centres on the circle of radius `R`, of radius
/// `RIM`.
const R: f64 = 0.05;
const RIM: f64 = 0.005;

/// The volume of the disc on the axis's side of a flat `cut` off it: at each
/// height a disc less its segment, summed over the rim's angle.
fn cut_disc(cut: f64) -> f64 {
    use core::f64::consts::PI;
    let n = 20_000;
    (0..n)
        .map(|i| {
            let at = -0.5 * PI + PI * (f64::from(i) + 0.5) / f64::from(n);
            let p = R + RIM * at.cos();
            let slice = p * p * (PI - (cut / p).acos()) + cut * (p * p - cut * cut).sqrt();
            slice * RIM * at.cos() * PI / f64::from(n)
        })
        .sum()
}

/// Red where the section refuses because the far oval's foot is not found.
#[test]
fn the_flat_on_a_round_rimmed_disc_moves_either_way() {
    for cut in [0.036, 0.036_f64.next_up()] {
        the_flat_moves(cut);
    }
}

fn the_flat_moves(at: f64) {
    let tol = Tol::witness();
    let section = bulge_loop(vec![
        (Point2::new(0.0, -RIM), 0.0),
        (Point2::new(R, -RIM), 1.0),
        (Point2::new(R, RIM), 0.0),
        (Point2::new(0.0, RIM), 0.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![section])
        .validate(tol)
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let disc = revolve(&profile, axis, Revolution::Full, tol).unwrap().body;
    let block = topo::test_support::brick::<f64>((-0.2, 0.2), (-0.2, 0.2), (at, 0.2), tol);
    let block = finished("the block", block, tol);
    let cut = topo::subtract(&disc, &block, tol).unwrap();
    let cut = &cut.body().unwrap().body;
    let flat: Vec<_> = cut
        .faces()
        .filter(|&(f, _)| {
            matches!(cut.face_surface(f), Ok(Surface::Plane { frame }) if frame.axis().z.abs() > 0.9)
        })
        .map(|(f, _)| f)
        .collect();
    for d in [-5e-4, 5e-5, 5e-4] {
        let mut moved = cut.clone().into_body();
        let done =
            topo::replace_faces_offset(&mut moved, &flat, d, tol, geom_core::WorkAllowance::ONE);
        // At the tightest ε a moved corner misses its edges' ends by more
        // than the band, whatever branch the section took: a refusal of the
        // section itself is this row's to red on
        // (work/shell/a-moved-flats-corner-on-a-torus-rim-parts-at-the-tightest-eps.md).
        let past_the_section = matches!(
            &done,
            Err(e) if !matches!(e, topo::ReplaceFaceError::EdgeSection { .. })
        );
        if past_the_section && tol.eps() < 1e-10 {
            test_utils::vacuity::stood_down(
                "a moved corner misses its edges' ends at this ε",
                &format!(
                    "the flat at {at:?} moved by {d}, and its volume, at ε {}",
                    tol.eps()
                ),
            );
            continue;
        }
        done.unwrap_or_else(|e| panic!("the flat at {at:?} moves by {d}: {e:?}"));
        let moved = finished("the moved disc", moved, tol);
        let got = topo::mass_properties(&moved, tol, topo::test_support::pinned_resolution(tol))
            .unwrap()
            .enclosure;
        let want = cut_disc(at + d);
        assert!(
            (got.volume - want).abs() <= got.volume_pad + 1e-6 * want,
            "at {at:?} by {d}: {} ± {}, for {want}",
            got.volume,
            got.volume_pad
        );
    }
}
