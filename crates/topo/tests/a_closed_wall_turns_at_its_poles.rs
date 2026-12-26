//! **A spline wall that closes round to a pole, at rest**
//! (`topo::test_support::PoledWall`). At the pole one edge runs up and back
//! or two edges meet, and the joint between them is the face's turn about the
//! point. A wrong turn bounds the rest of the wall, so every body is held to a
//! volume that no chart is read for.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Interval, Tol};
use topo::Body;
use topo::test_support::{PoledWall, finished, pinned_volume};

fn tol() -> Tol {
    Tol::witness()
}

/// `body` finishes and its volume is `want`.
#[track_caller]
fn measures(what: &str, body: Body<f64>, want: f64) {
    let body = finished(what, body, tol());
    let read = pinned_volume(what, &body, tol());
    let off = (read.volume - want).abs();
    println!(
        "{what}: {} off {off:e} pad {:e}",
        read.volume, read.volume_pad
    );
    assert!(
        off <= read.volume_pad + 1e-12 && read.volume_pad < 1e-4 * want,
        "{what}: {} for {want}, {off:e} off, half-width {:e}",
        read.volume,
        read.volume_pad
    );
}

/// **A wall of one face has its volume**, its seam run up and back: past one
/// pole and past both, a pole at each side of the chart under either sense, the
/// seam at the chart's own and off it.
#[test]
fn a_wall_of_one_face_has_its_volume() {
    for cup in [false, true] {
        for wall in PoledWall::every_chart(cup) {
            for u in if cup { vec![0.0] } else { vec![0.0, 0.3125] } {
                let what = format!("{wall:?}, its seam at {u}");
                measures(&what, wall.whole(u, tol()), wall.volume());
            }
        }
    }
}

/// **A wall of two faces has its volume**, each face past the poles by its own
/// part of the turn, the smaller and the larger, one of them across the seam.
#[test]
fn a_wall_of_two_faces_has_its_volume() {
    for cup in [false, true] {
        for wall in PoledWall::every_chart(cup) {
            for cuts in [(0.0, 0.25), (0.25, 0.75), (0.125, 0.8125)] {
                let what = format!("{wall:?}, cut at {cuts:?}");
                measures(&what, wall.halved(cuts, tol()), wall.volume());
            }
        }
    }
}

/// The wedges of an egg: a half, and less and more than one, clear of the
/// seam, across it and with an edge on it.
const WEDGES: [(f64, f64); 7] = [
    (0.0, 0.5),
    (0.75, 1.25),
    (0.25, 0.375),
    (0.875, 1.125),
    (0.125, 0.875),
    (0.625, 1.375),
    (0.5, 1.3125),
];

/// **A wedge of an egg has its share of the volume**, the part of the turn that
/// it is and not the rest.
#[test]
fn a_wedge_of_an_egg_has_its_share() {
    for wall in PoledWall::every_chart(false) {
        for cuts in WEDGES {
            let what = format!("{wall:?}, over {cuts:?}");
            let want = wall.volume() * (cuts.1 - cuts.0);
            measures(&what, wall.wedge(cuts, tol()), want);
        }
    }
}

/// **At `Interval` the same bodies store the same joints.**
#[test]
fn an_egg_at_the_interval_scalar_turns_as_at_f64() {
    fn joints<T: topo::AtRestPolicy>(body: &Body<T>) -> Vec<topo::joint::Deck> {
        body.joints().map(|(_, e)| e.deck()).collect()
    }
    for wall in PoledWall::every_chart(false) {
        for cuts in WEDGES {
            let (mut a, mut b) = (
                wall.wedge::<f64>(cuts, tol()),
                wall.wedge::<Interval>(cuts, tol()),
            );
            topo::mint_pcurves(&mut a, tol()).unwrap();
            topo::mint_pcurves(&mut b, tol()).unwrap();
            assert_eq!(joints(&a), joints(&b), "{wall:?}, over {cuts:?}");
        }
    }
}

/// **A strut is a spur and a seam is not**: of the edges the wall's one loop
/// runs up and back, its chart image keeps the seam, whose two images are a
/// period apart, and drops the strut beside it, whose two are one.
#[test]
fn a_wall_drops_a_strut_and_keeps_its_seam() {
    for wall in PoledWall::every_chart(true) {
        let (mut body, strut) = wall.strutted(0.4375, tol());
        topo::mint_pcurves(&mut body, tol()).unwrap();
        let face = body.face_of_half_edge(strut[0]).unwrap();
        let cycle: Vec<_> = {
            let mut at = strut[0];
            let mut cycle = Vec::new();
            loop {
                cycle.push(at);
                at = body.get_half_edge(at).unwrap().next;
                if at == strut[0] {
                    break cycle;
                }
            }
        };
        assert_eq!(cycle.len(), 5, "{wall:?}: the seam, the strut and the rim");
        for start in 0..cycle.len() {
            let mut from = cycle.clone();
            from.rotate_left(start);
            let image = topo::surface_boundary::chart_image(&body, &from).unwrap();
            let want: Vec<_> = (from.iter().copied())
                .filter(|he| !strut.contains(he))
                .collect();
            assert_eq!(image.half_edges, want, "{wall:?}, {face:?} from {start}");
            assert_eq!(image.tips.len(), 1, "{wall:?}: the strut's tip");
        }
    }
}
