//! **A side of a screw's section that runs along the axis draws a cylinder**
//! (`sweep::screw_sweep`): one face however many turns there are, which a
//! shank of a thread's own radius then lies on, and an edge beside it in half
//! turns.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::Surface;
use geom::surfaces::screw::general_routes_of;
use geom_brep::FaceSense;
use profile::PlanarChain;
use sweep::{ScrewSeam, ScrewSection, ScrewSwept, screw_sweep};

use super::screw_walls_cut_square::{Pose, bar_volume, holds_walls, made, stands_walls};
use super::screw_walls_turned_and_bored::{M6, Size};
use super::sections_swept_along_a_screw::{
    DEPTH, P, R, axis, box_at, m6, none_but_a_ray, outline, tol,
};

/// The screw of `section` about `pose`'s axis, with no general reading.
fn wound(pose: &Pose, section: &PlanarChain<f64>, climb: f64, turns: f64) -> ScrewSwept<f64> {
    let section = ScrewSection::Around {
        outline: section,
        plane: pose.along(0.0),
        axis: axis(0.0),
    };
    let (swept, general) = general_routes_of(|| screw_sweep(section, climb, turns, tol()));
    assert!(none_but_a_ray(&general), "{general:?}");
    swept.unwrap_or_else(|e| panic!("{e}"))
}

/// The radius of each wall that is a cylinder, and whether its material is
/// inside it, by segment; `None` for a fit.
fn cylinders(swept: &ScrewSwept<f64>) -> Vec<Option<(f64, bool)>> {
    (swept.walls.iter().flatten())
        .map(|walls| {
            let [face] = walls[..] else {
                panic!("a wall a segment")
            };
            let sense = swept.body.get_face(face).unwrap().sense;
            match swept.body.face_surface(face).unwrap() {
                Surface::Cylinder { radius, .. } => Some((radius.get(), sense == FaceSense::ALONG)),
                wall => {
                    assert!(wall.screw().is_some(), "a fit knows its screw");
                    None
                }
            }
        })
        .collect()
}

/// **A bolt**: a thread, a shank of the crest's own radius on its end, and a
/// head on that. The shank and the crest lie on one cylinder.
///
/// *Red where* the crest is a fit, which such a shank runs along.
fn bolted(what: &str, size: Size, pose: &Pose, (slide, hand): (f64, f64), turns: f64) {
    let thread = size.thread(pose, (slide, hand), turns);
    let (len, crest) = (turns * size.pitch, size.crest);
    let (foot, top) = (len + 0.7 * crest, len + 1.1 * crest);
    let shank = pose.bar(crest, (len, foot));
    let shanked = made(what, || topo::union(&thread, &shank, tol()));
    let held = turns * size.within(crest) + bar_volume(crest, foot - len);
    stands_walls(&format!("{what}: shank"), &shanked, held, 2);

    let head = pose.bar(1.6 * crest, (foot, top));
    let bolt = made(what, || topo::union(&shanked.body, &head, tol()));
    let held = held + bar_volume(1.6 * crest, top - foot);
    stands_walls(&format!("{what}: head"), &bolt, held, 2);
}

#[test]
fn a_shank_as_wide_as_the_crest_and_a_head_make_a_bolt() {
    for (d, p) in [(6.0, 1.0), (3.0, 0.5), (8.0, 1.0), (12.0, 1.75)] {
        for (pose, start, turns) in [
            (Pose::upright(), (0.1, 1.0), 2.0),
            (Pose::leaning(), (0.7, -1.0), 1.6),
        ] {
            bolted(&format!("M{d} x {p}"), Size::of(d, p), &pose, start, turns);
        }
    }
}

/// The thread may start anywhere about the axis.
#[test]
fn a_bolts_thread_starts_at_any_angle() {
    for k in 0..8_u8 {
        let (pose, hand) = if k % 2 == 0 {
            (Pose::upright(), 1.0)
        } else {
            (Pose::leaning(), -1.0)
        };
        let slide = f64::from(k) / 8.0;
        bolted(&format!("{k} of 8"), M6, &pose, (slide, hand), 1.3);
    }
}

/// *Red where* a face that goes round its cylinder twenty times is read by
/// what goes round it once.
#[test]
fn a_bolt_of_twenty_turns() {
    let turns = if tol().eps() < 1.0e-10 { 4.0 } else { 20.0 };
    let pose = Pose::leaning();
    let thread = M6.thread(&pose, (0.3, 1.0), turns);
    let (len, more) = (turns * P, 2.0e-3);
    let shank = pose.bar(R, (len, len + more));
    let bolt = made("long", || topo::union(&thread, &shank, tol()));
    let want = turns * M6.within(R) + bar_volume(R, more);
    holds_walls("long", &bolt, want, 2);
}

/// **Which walls are cylinders, of which radius and which way out**: the
/// sides that run along the axis, of either stance and either hand, and the
/// side of a root that faces a void outside it.
#[test]
fn the_sides_along_the_axis_are_cylinders() {
    let low = R - DEPTH;
    for (pose, hand) in [(Pose::upright(), 1.0), (Pose::leaning(), -1.0)] {
        let thread = m6(0.1 * P);
        let swept = wound(&pose, &thread, hand * P, 1.6);
        let found = cylinders(&swept);
        assert_eq!(found.len(), 4);
        for (at, want) in [(0, R), (2, low)] {
            let (radius, out) = found[at].expect("a cylinder");
            assert_eq!(radius.to_bits(), want.to_bits());
            assert!(out, "a rod's material is inside its walls");
        }
        assert!(found[1].is_none() && found[3].is_none(), "{found:?}");

        // A square wire: its outer side holds the material inside it and its
        // inner side outside.
        let wire = box_at(4.5e-3, (P, 0.7 * P), pose.along(0.0));
        let section = ScrewSection::Beside {
            profile: &wire,
            axis: axis(0.0),
        };
        let swept = screw_sweep(section, hand * P, 1.6, tol()).unwrap();
        let mut found: Vec<_> = cylinders(&swept).into_iter().flatten().collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(found.len(), 2, "{found:?}");
        for ((radius, inside), want) in found.into_iter().zip([(4.0e-3, false), (5.0e-3, true)]) {
            assert!(
                (radius - want.0).abs() < 1e-15 && inside == want.1,
                "{radius:e}"
            );
        }
    }
}

/// **By structure, and not by the band**: a side that leans by one step of
/// its last bit keeps its fit, and so do the two halves of a crest that the
/// outline starts in the middle of. A thread whose root is a corner has its crest alone.
#[test]
fn a_side_that_only_measures_as_parallel_keeps_its_fit() {
    let low = R - DEPTH;
    let at = |r: f64, h: f64| (r, (0.1 + h) * P);
    let leans = outline(&[
        at(R, 0.0),
        at(R, 0.125),
        at(low, 0.4375),
        at(low.next_up(), 0.6875),
        at(R, 1.0),
    ]);
    let split = outline(&[
        at(R, 0.0),
        at(R, 0.0625),
        at(low, 0.375),
        at(low, 0.625),
        at(R, 0.9375),
        at(R, 1.0),
    ]);
    let sharp = outline(&[at(R, 0.0), at(R, 0.125), at(low, 0.5), at(R, 1.0)]);
    let pose = Pose::leaning();
    for (what, section, want) in [
        ("leans", &leans, &[true, false, false, false][..]),
        ("split", &split, &[false, false, true, false, false]),
        ("sharp", &sharp, &[true, false, false]),
    ] {
        let swept = wound(&pose, section, P, 1.2);
        let round: Vec<_> = cylinders(&swept).iter().map(Option::is_some).collect();
        assert_eq!(round, want, "{what}");
    }
}

/// **An edge beside a cylinder is cut every half turn from the near end**, at
/// no round part of a turn, and its last piece is never under a quarter of one. Piece `q` starts at
/// one place whatever the turns, for the names that say so.
#[test]
fn an_edge_beside_a_cylinder_is_in_half_turns() {
    let pose = Pose::upright();
    let thread = m6(0.1 * P);
    for (turns, pieces) in [
        (0.2, 1),
        (0.55, 1),
        (0.6, 2),
        (1.0, 2),
        (1.7, 4),
        (2.0, 4),
        (3.3, 7),
    ] {
        let swept = wound(&pose, &thread, P, turns);
        for (corner, seam) in swept.seams[0].iter().enumerate() {
            let ScrewSeam::ByHalfTurns(edges) = seam else {
                panic!("{turns}: {seam:?}")
            };
            assert_eq!(edges.len(), pieces, "{turns}: corner {corner}");
            for (q, &edge) in edges.iter().enumerate() {
                let ends = swept.body.get_edge(edge).unwrap();
                let mut up = [ends.he_plus, ends.he_minus].map(|he| {
                    let v = swept.body.get_half_edge(he).unwrap().start;
                    topo::readback::vertex_point(&swept.body, v).unwrap().z / P
                });
                up.sort_by(f64::total_cmp);
                let cut = |q: usize| 0.5 * (q as f64 - 1.0) + 0.309_016_994;
                let from = if q == 0 { 0.0 } else { cut(q) };
                let to = if q + 1 == pieces { turns } else { cut(q + 1) };
                assert!(
                    (up[0] - from).abs() < 1e-6 && (up[1] - to).abs() < 1e-6,
                    "{turns}: corner {corner}, piece {q}: {up:?}"
                );
            }
        }
    }
}

/// **The volume of a long thread is as close as a short one's**, turn for
/// turn, and its area is its walls': the crest's and the root's in closed
/// form.
#[test]
fn a_long_threads_measure_is_as_close_as_a_short_ones() {
    let pose = Pose::upright();
    let thread = m6(0.1 * P);
    let width = |turns: f64| {
        let swept = wound(&pose, &thread, P, turns);
        let measured = topo::mass_properties(
            &swept.body,
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap()
        .met()
        .expect("the resolution is met")
        .enclosure();
        let want = turns * M6.within(R);
        let (lo, hi) = measured.volume.expect("a volume").pair();
        let stray = 0.3 * tol().eps() * measured.surface_area;
        assert!(lo - stray <= want && want <= hi + stray, "{turns}");
        // The flanks' area is a little over their cones'.
        let low = R - DEPTH;
        let cone = PI * (R + low) * (DEPTH * DEPTH + (0.3125 * P).powi(2)).sqrt();
        let walls = turns * (TAU * (0.125 * R + 0.25 * low) * P + 2.0 * cone);
        let ends = 2.0 * M6.within(R) / P;
        let area = measured.surface_area;
        assert!(
            (area - walls - ends).abs() <= 2.0e-3 * area,
            "{turns}: {area:e} for {:e}",
            walls + ends
        );
        (hi - lo) / want
    };
    let (short, long) = (width(3.0), width(12.0));
    assert!(long <= 6.0 * short, "{long:e} for {short:e}");
}
