//! The twisted loft's wall offset fit: a bilinear saddle, whose fit
//! bound falls at the bicubic rate and needs more samples in one
//! direction than in the other.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::{SADDLE_WALL_CAP_REACH, band, nurbs_walls, twisted_loft};
use geom_brep::OffsetFitError;
use geom_brep::offset_fit::{OFFSET_FIT_SAMPLE_CAP, fit_offset, fit_offset_at};
use geom_core::Tol;
use geom_core::test_support::work_factor as times;

/// **The sample cap is a total, not a per-direction count.** At
/// `d = ±0.05` and 1e-9 the wall certifies on a 49 x 26 grid, round 9:
/// 49 samples in `u` alone, which a per-direction cap at
/// `sqrt(OFFSET_FIT_SAMPLE_CAP)` refuses on the grid before (41 x 26,
/// 1.008e-9 m, 0.8% over the tolerance). The certified bound is
/// `3.8445e-10`: `3.8503e-10` before the floor on `‖E‖` became the
/// coefficient hull's, and `3.8534e-10` before the regularity floor became the
/// area quotient's inf (PR 4984), which floors this integral wall at
/// `1.97751` on the 64-rung cells against a sampled least
/// `‖S_u × S_v‖` of `1.97754` (`1.97616` before), and the
/// tangential term divides by that floor.
#[test]
fn a_saddle_wall_certifies_on_a_grid_longer_in_one_direction_than_a_square_cap() {
    let walls = nurbs_walls(&twisted_loft(0.3));
    let (_, wall) = &walls[0];
    for d in [0.05, -0.05] {
        let (fit, cert) = fit_offset_at(wall, d, 1e-9, band(), geom_core::WorkAllowance::ONE)
            .unwrap_or_else(|e| {
                panic!(
                    "d = {d}: the saddle wall's fit refused at 1e-9: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            });
        let grid = fit.control_counts();
        assert_eq!((grid, cert.rounds), ((49, 26), 9), "d = {d}");
        assert!(
            grid.0 * grid.0 > OFFSET_FIT_SAMPLE_CAP.size()
                && grid.0 * grid.1 <= OFFSET_FIT_SAMPLE_CAP.size(),
            "d = {d}: the grid {grid:?} no longer outgrows a square of the cap in one direction"
        );
        assert!(
            (cert.hull_sup - 3.8445e-10).abs() < 1e-13,
            "d = {d}: the wall certifies at {:e}",
            cert.hull_sup
        );
    }
}

/// **A wall's fit at the run's ε, at both thicknesses and signs.** The
/// four walls are one saddle by symmetry, and the bound is linear in
/// `|d|` and even in its sign, so one wall at `d = ±0.05` and
/// `d = ±0.01` stands for the rest. Each certifies wherever ε is above
/// what the cap's last grid reaches, 62 x 35 on round 10:
/// [`SADDLE_WALL_CAP_REACH`] at `|d| = 0.05`, a fifth of it at
/// `|d| = 0.01`. Below that each
/// stops at the cap, carrying that bound.
#[test]
fn a_saddle_wall_fits_at_the_runs_eps_or_stops_at_the_cap() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let walls = nurbs_walls(&twisted_loft(0.3));
    let (_, wall) = &walls[0];
    for (d, reach) in [
        (0.05, SADDLE_WALL_CAP_REACH),
        (-0.05, SADDLE_WALL_CAP_REACH),
        (0.01, SADDLE_WALL_CAP_REACH / 5.0),
        (-0.01, SADDLE_WALL_CAP_REACH / 5.0),
    ] {
        match fit_offset(wall, d, tol, geom_core::WorkAllowance::ONE) {
            Ok((_, cert)) => assert!(
                eps >= reach && cert.hull_sup <= eps,
                "eps {eps:e}, d = {d}: certified at {:e}",
                cert.hull_sup
            ),
            Err(OffsetFitError::WallReached {
                capped,
                grid,
                achieved,
                ..
            }) => assert!(
                capped.ran_out().cap() == geom_brep::offset_fit::OFFSET_FIT_SAMPLE_CAP
                    && eps < reach
                    && grid == (62, 35)
                    && (achieved - reach).abs() < reach * 1e-3,
                "eps {eps:e}, d = {d}: the cap stopped {grid:?} at {achieved:e}"
            ),
            Err(e) => panic!("eps {eps:e}, d = {d}: {e:?}"),
        }
    }
}

/// **A fit out of allowed work answers at a larger factor, and one that
/// answers never moves.** The saddle wall at `d = 0.05` reaches
/// [`SADDLE_WALL_CAP_REACH`] on its last grid within the sample cap, so a
/// tolerance of half that is a cap reached at a factor of 1, whatever ε
/// the run is at, and is met at 2. A tolerance of twice it is met within
/// the cap, and at 1, 2 and 8 it is met by the same fit and certificate,
/// bit for bit. So does the box's bumped cap, moved: the whole body that
/// the door builds is the same. At 1e-12 that cap is fitted and then
/// stops at its section with a side, along the fit's window edge
/// (`work/ssiedge/a-plane-section-along-a-fits-window-edge-proves-no-one-arc.md`),
/// and the refusal is the same.
///
/// Mutants: a factor that multiplies no cap refuses at 2; one that
/// reaches the seed or the marking moves the fit.
#[test]
fn a_larger_factor_answers_where_the_cap_stopped_and_moves_no_fit() {
    let walls = nurbs_walls(&twisted_loft(0.3));
    let (_, wall) = &walls[0];
    let fit =
        |tolerance: f64, factor: u32| fit_offset_at(wall, 0.05, tolerance, band(), times(factor));
    let past_the_cap = SADDLE_WALL_CAP_REACH / 2.0;
    match fit(past_the_cap, 1) {
        Err(e @ OffsetFitError::WallReached { .. }) => {
            let capped = e.capped().expect("a cap reached");
            assert_eq!(capped.ran_out().cap(), OFFSET_FIT_SAMPLE_CAP);
        }
        other => panic!("the cap stops it at a factor of 1: {other:?}"),
    }
    let (_, cert) = fit(past_the_cap, 2).expect("twice the cap is enough");
    assert!(cert.hull_sup <= past_the_cap, "{:e}", cert.hull_sup);
    assert_eq!(cert.need.factor().get(), 2);

    let within = SADDLE_WALL_CAP_REACH * 2.0;
    let bits = |factor| format!("{:?}", fit(within, factor).expect("within the cap"));
    let at_1 = bits(1);
    assert!(at_1.contains("need: WorkNeed { factor: 1 }"), "{at_1}");
    assert_eq!(at_1, bits(2));
    assert_eq!(at_1, bits(8));

    let moved = |factor| {
        let (mut body, cap) = crate::common::approx::box_with_bumped_cap(0.01);
        let d = 0.005;
        let tol = Tol::witness();
        match topo::replace_face_offset(&mut body, cap, d, tol, times(factor)) {
            Ok(_) => format!("{body:?}"),
            Err(e @ topo::ReplaceFaceError::EdgeSection { .. }) if tol.eps() < 1e-9 => {
                format!("{e:?}")
            }
            Err(e) => panic!("the bumped cap moves by {d:e}: {e:?}"),
        }
    };
    let at_1 = moved(1);
    assert_eq!(at_1, moved(2));
    assert_eq!(at_1, moved(8));
}
#[test]
fn probe_need() {
    for bump in [0.01, 0.02, 0.05, 0.1, 0.2, 0.4] {
        for d in [0.005, 0.02, 0.05] {
            let (mut body, cap) = crate::common::approx::box_with_bumped_cap(bump);
            let t = std::time::Instant::now();
            let r = topo::replace_face_offset(&mut body, cap, d, Tol::witness(), times(4));
            let s = match r { Ok(o) => format!("{:?}", o.need), Err(e) => format!("{e:?}").chars().take(140).collect() };
            eprintln!("PROBE {bump} {d} {s} {:?}", t.elapsed());
        }
    }
}
