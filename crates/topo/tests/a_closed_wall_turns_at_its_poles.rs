//! **A spline wall that closes round to a pole, at rest**
//! (`topo::test_support::PoledWall`). At the pole one edge runs up and back
//! or two edges meet, and the joint between them is the face's turn about the
//! point. A wrong turn bounds the rest of the wall, so every body is held to a
//! volume that no chart is read for.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Sign, Tol};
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

/// **A wall of two faces has its volume**, each face past the pole by its own
/// part of the turn, the smaller and the larger, one of them across the seam or
/// from it.
#[test]
fn a_wall_of_two_faces_has_its_volume() {
    for (cup, cuts) in [
        (true, (0.0, 0.25)),
        (true, (0.125, 0.8125)),
        (false, (0.125, 0.8125)),
    ] {
        for wall in PoledWall::every_chart(cup) {
            let what = format!("{wall:?}, cut at {cuts:?}");
            measures(&what, wall.halved(cuts, tol()), wall.volume());
        }
    }
}

/// **A face from pole to pole encodes no side, and one past a single pole
/// does**: the whole of an egg along its seam, and each part of it between two
/// meridians, bound a region under either bit; a cup's wall, whole or in two,
/// says its own.
///
/// *Breaks if* the corners of a net's face at its poles are not told as a
/// sphere's are: its side is then the bit it was lifted by.
#[test]
fn a_face_from_pole_to_pole_encodes_no_side() {
    for cup in [false, true] {
        for wall in PoledWall::every_chart(cup) {
            let own = if wall.sense().same_sense() {
                Sign::Positive
            } else {
                Sign::Negative
            };
            let want = if cup {
                Ok(own)
            } else {
                Err("Unencoded".to_owned())
            };
            let cut = wall.halved((0.125, 0.8125), tol());
            for (mut body, walls) in [(wall.whole(0.0, tol()), 1), (cut, 2)] {
                topo::mint_pcurves(&mut body, tol()).unwrap();
                let faces: Vec<_> = body.faces().map(|(face, _)| face).collect();
                let says = |&face| topo::test_support::spline_chart_side(&body, face, tol());
                let flat = Err("NoChart".to_owned());
                let says: Vec<_> = faces.iter().map(says).filter(|s| *s != flat).collect();
                assert_eq!(says, vec![want.clone(); walls], "{wall:?}");
            }
        }
    }
}

/// **A window in a face from pole to pole is a hole of it**, and not under the
/// other bit: there the outline turns at the poles the other way, and closes on
/// the wall beside the face, with the window a second outline apart from it.
#[test]
fn a_window_between_the_poles_is_a_hole_under_one_bit() {
    for wall in PoledWall::every_chart(false).into_iter().step_by(2) {
        let (body, face) = wall.windowed((0.25, 0.625), (0.3125, 0.4375), tol());
        let mut body = body;
        topo::mint_pcurves(&mut body, tol()).unwrap();
        // Raw door: the window's face is on its host's spline wall, off both
        // poles, and tier 3 decides neither their join (JoinUndecidedAtRest)
        // nor that the face does not hold a pole (ChartSingularityUndecided).
        let read = topo::test_support::measure_unvalidated(
            &body,
            tol(),
            topo::test_support::pinned_resolution(tol()),
        );
        let read = read.unwrap_or_else(|e| panic!("{wall:?}: {e:?}"));
        let read = read.met().unwrap();
        let off = (read.volume - wall.volume()).abs();
        assert!(
            off <= read.volume_pad + 1e-12 && read.volume_pad < 1e-4,
            "{wall:?}: {off:e} off"
        );
        let own = topo::test_support::spline_chart_side(&body, face, tol()).unwrap();
        assert_eq!(own == Sign::Positive, wall.sense().same_sense(), "{wall:?}");
        let flipped = body.flipped_face_sense_for_tests(face, tol()).unwrap();
        let side = topo::test_support::spline_chart_side(&flipped, face, tol());
        assert_eq!(side, Err("Refused(NoOneRegion)".to_owned()), "{wall:?}");
    }
}

/// The wedges of an egg: a half, and less and more than one, clear of the
/// seam, across it and with an edge on it.
const WEDGES: [(f64, f64); 5] = [
    (0.0, 0.5),
    (0.75, 1.25),
    (0.25, 0.375),
    (0.125, 0.875),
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

/// **At `Interval` an egg and a wedge past the half of one hold their volumes**,
/// under either sense.
#[test]
fn an_egg_at_the_interval_scalar_holds_its_volume() {
    let resolution = topo::test_support::pinned_resolution::<Interval>;
    for wall in &PoledWall::every_chart(false)[..2] {
        for (body, share) in [
            (wall.whole::<Interval>(0.0, tol()), 1.0),
            (wall.wedge(WEDGES[4], tol()), 0.8125),
        ] {
            let what = format!("{wall:?}, {share} of it");
            let read = finished(&what, body, tol()).measure(resolution(tol()));
            let read = read.unwrap_or_else(|e| panic!("{what}: {e:?}")).enclosure;
            let (v, pad) = (read.volume, read.volume_pad.hi());
            let want = wall.volume() * share;
            let slack = 1e-12 * want;
            assert!(
                v.lo() - pad - slack <= want && want <= v.hi() + pad + slack && pad < 1e-4 * want,
                "{what}: {v:?} by {pad:e} for {want}"
            );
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
