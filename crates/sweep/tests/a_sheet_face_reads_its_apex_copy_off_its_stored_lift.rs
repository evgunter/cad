//! **A sheet face reads which copy of its apex it passes off its stored
//! lift.** On a horn the two apexes are one cusp, so which copy a face
//! reaches is the face's, decided once where the joint was
//! (`topo::pcurves`) and held by the stored lift. The closed form takes
//! it from there (`geom_brep::props::LiftedEnd`, stated by `topo`'s loop
//! flattening): at a junction of two meridians at the cusp, and at a
//! wrap tip the chart image drops.
//!
//! Each face is read as the integrators take it, its chart image with
//! the tips it drops held, at `f64` and at `Interval`. Its stored lift
//! flipped to the other copy moves the reading, and its lift left unread
//! refuses, so the copy is read off the lift and nowhere else. The
//! conical-ended football's band passes no apex: neither moves it. Each
//! body's volume is the one its own row measures
//! (`the_football_revolves`, `a_conical_ended_football_revolves`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common::validated;
use core::f64::consts::PI;
use geom_brep::props::{FaceContribution, LiftedEnd, LoopEdge, PropsError, curved_face_holding};
use geom_core::interval::middle_of;
use geom_core::scalar_map::Reads;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point2, Point3, Tol, Vec2};
use profile::test_support::bulge_loop;
use sweep::{Revolution, RevolveAxis, revolve};

fn y_axis() -> RevolveAxis<f64> {
    RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    }
}

/// The lower needle: the horn's cusp reached from below.
fn lower_needle() -> profile::ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(0.0, -1.0), 0.0),
        (Point2::new(1.0, -1.0), -(PI / 8.0).tan()),
        (Point2::new(0.0, 0.0), 0.0),
    ])
}

/// The lemon's band `|v| ≤ 0.8` between two cones
/// (`a_conical_ended_football_revolves`' `LEMON`).
fn conical_football() -> profile::ProfileLoop<f64> {
    let (big, r, half, tip) = (-0.5_f64, 1.0_f64, 0.8_f64, 1.2_f64);
    let (rho, z) = (big + r * half.cos(), r * half.sin());
    bulge_loop(vec![
        (Point2::new(0.0, -tip), 0.0),
        (Point2::new(rho, -z), (half / 2.0).tan()),
        (Point2::new(rho, z), 0.0),
        (Point2::new(0.0, tip), 0.0),
    ])
}

/// Each edge's stored lift moved by `f`, `None` where it is gone.
fn relifted(
    edges: &[LoopEdge<f64>],
    f: impl Fn(LiftedEnd<f64>) -> Option<LiftedEnd<f64>>,
) -> Vec<LoopEdge<f64>> {
    edges
        .iter()
        .map(|e| LoopEdge {
            lifted: e.lifted.and_then(&f),
            ..e.clone()
        })
        .collect()
}

/// The face's closed form, at `f64` and with the same loops, surface and
/// tips read at `Interval` by their brackets.
fn read(
    surface: &geom::Surface<f64>,
    edges: &[LoopEdge<f64>],
    held: &[Point3<f64>],
    sense: geom_brep::FaceSense,
    band: geom_core::Band,
) -> (
    Result<FaceContribution<f64>, PropsError>,
    Result<FaceContribution<Interval>, PropsError>,
) {
    let at = curved_face_holding(surface, &[edges], held, sense, band);
    let edges_iv: Vec<LoopEdge<Interval>> = edges.iter().map(Reads::read_brackets).collect();
    let held_iv: Vec<Point3<Interval>> = held.iter().map(Reads::read_brackets).collect();
    let iv = curved_face_holding(
        &surface.read_brackets(),
        &[&edges_iv],
        &held_iv,
        sense,
        band,
    );
    (at, iv)
}

#[test]
fn a_sheet_face_reads_its_apex_copy_off_its_stored_lift() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    // `passes`: the loop passes an apex; `tip`: it does so at a wrap
    // tip the chart image drops, not at a junction of two meridians.
    for (what, lp, by, passes, tip) in [
        (
            "the needle",
            crate::revolve_common::needle_tip(PI / 2.0),
            Revolution::Full,
            true,
            true,
        ),
        (
            "the needle part way",
            crate::revolve_common::needle_tip(PI / 2.0),
            Revolution::Partial(2.0),
            true,
            false,
        ),
        (
            "the lower needle",
            lower_needle(),
            Revolution::Full,
            true,
            true,
        ),
        (
            "the lower needle part way",
            lower_needle(),
            Revolution::Partial(2.0),
            true,
            false,
        ),
        (
            "the conical-ended football",
            conical_football(),
            Revolution::Full,
            false,
            false,
        ),
    ] {
        let body = revolve(&validated(vec![lp]), y_axis(), by, tol)
            .unwrap_or_else(|e| panic!("{what}: {e}"))
            .body;
        let mut sheets = 0;
        for (fk, f) in body.faces() {
            let surface = body.face_surface(fk).unwrap();
            if !matches!(surface, geom::Surface::Spindle { .. }) {
                continue;
            }
            sheets += 1;
            let lp = || body.cycle_loop(f.outer).expect("a cycle loop");
            let (edges, _) = topo::props::chart_image_edges(lp()).unwrap();
            let (_, cycle) = topo::props::loop_edges(lp()).unwrap();
            let held: Vec<Point3<f64>> = topo::surface_boundary::tips(&body, &cycle)
                .unwrap()
                .into_iter()
                .map(|v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap())
                .collect();
            assert!(
                edges.iter().all(|e| e.lifted.is_some()),
                "{what}: every edge of a sheet face carries its stored lift"
            );
            let tips_read = edges
                .iter()
                .filter(|e| e.lifted.is_some_and(|l| l.tip.is_some()))
                .count();
            assert_eq!(
                (tips_read, held.len()),
                if tip { (1, 1) } else { (0, 0) },
                "{what}: an edge carries the lift's `v` at the one tip the image drops"
            );
            let (at, iv) = read(surface, &edges, &held, f.sense, band);
            let at = at.unwrap_or_else(|e| panic!("{what}: at f64: {e:?}"));
            let iv = iv.unwrap_or_else(|e| panic!("{what}: at Interval: {e:?}"));
            assert!(
                iv.flux.lo() <= at.flux
                    && at.flux <= iv.flux.hi()
                    && iv.area.lo() <= at.area
                    && at.area <= iv.area.hi(),
                "{what}: the interval reading {iv:?} holds the f64 one {at:?}"
            );
            // The other copy of every apex the loop reaches.
            let flipped = relifted(&edges, |l| {
                Some(LiftedEnd {
                    exit: -l.exit,
                    tip: l.tip.map(|t| -t),
                })
            });
            let unread = relifted(&edges, |_| None);
            let (moved_at, moved_iv) = read(surface, &flipped, &held, f.sense, band);
            let (refused_at, refused_iv) = read(surface, &unread, &held, f.sense, band);
            for (lane, own, moved, refused) in [
                (
                    "f64",
                    at.flux,
                    moved_at.map(|c| c.flux),
                    refused_at.map(|c| c.flux),
                ),
                (
                    "Interval",
                    middle_of(iv.flux),
                    moved_iv.map(|c| middle_of(c.flux)),
                    refused_iv.map(|c| middle_of(c.flux)),
                ),
            ] {
                if passes {
                    assert!(
                        match &moved {
                            Ok(m) => (m - own).abs() > 1e-6 * own.abs(),
                            Err(e) => matches!(e, PropsError::LoopsWindChart),
                        },
                        "{what} at {lane}: the other copy reads {moved:?}, not a move from {own}"
                    );
                    assert!(
                        matches!(refused, Err(PropsError::Defect { .. })),
                        "{what} at {lane}: an unread lift reads {refused:?}"
                    );
                } else {
                    assert_eq!(moved, Ok(own), "{what} at {lane}: the copy moves a band");
                    assert_eq!(refused, Ok(own), "{what} at {lane}: a band reads a lift");
                }
            }
        }
        assert_eq!(sheets, 1, "{what}: one sheet face");
    }
}
