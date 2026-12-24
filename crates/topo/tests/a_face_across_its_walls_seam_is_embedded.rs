//! **A solid whose spline wall closes, asked whether it is embedded**
//! (`topo::clearance::embedded` on `topo::test_support::barrel_solid_closed_in`).
//! A face across its wall's seam is read in the one lap of the wall's cover it
//! lies in, on the net the volume is read on, and one beside the seam stops
//! short of its other side: the seam's two sides are one place, and no pair
//! asks how far apart they are.
//!
//! The two faces of one wall meet smoothly along the generators that cut it,
//! where no plane parts them: the pair is read in the wall's one chart
//! (`injective::one_wall`), and the whole solid is asked at once.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{NurbsSurface, SurfaceKind};
use geom_brep::ChartAxis;
use geom_core::{Band, Tol};
use topo::clearance::{
    Budgets, Crossing, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded,
};
use topo::test_support::{
    barrel, barrel_moved, barrel_solid_closed_in, barrel_solid_split_on_the_seam,
    barrel_solid_with_a_pocket, barrel_weighted, straight_barrel,
};
use topo::{Body, FaceKey};

const AXES: [ChartAxis; 2] = [ChartAxis::U, ChartAxis::V];

fn tol() -> Tol {
    Tol::witness()
}

/// `faces` of `body` against each other and themselves.
fn asked(what: &str, body: &Body<f64>, faces: Vec<FaceKey>) -> Embedding {
    asked_within(65_536, what, body, faces)
}

/// [`asked`] with `max_cell_pairs` pairs of cells to spend.
fn asked_within(
    max_cell_pairs: usize,
    what: &str,
    body: &Body<f64>,
    faces: Vec<FaceKey>,
) -> Embedding {
    let of =
        topo::geometric(body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3 refuses it: {e:?}"));
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs,
    };
    embedded(&of, faces, Band::linear(tol()).unwrap(), budgets).verdict
}

/// `body`'s wall faces, the one across the seam last, and its others.
fn walls(body: &Body<f64>) -> ([FaceKey; 2], Vec<FaceKey>) {
    let (walls, others): (Vec<_>, Vec<_>) = body
        .faces()
        .map(|(k, _)| k)
        .partition(|&k| body.face_surface(k).unwrap().kind() == SurfaceKind::Nurbs);
    (walls.try_into().unwrap(), others)
}

/// The barrel on `wall` cut at `cuts`, its closed channel `axis`.
fn solid(wall: &NurbsSurface<f64>, axis: ChartAxis, cuts: (f64, f64)) -> Body<f64> {
    barrel_solid_closed_in(wall, axis, cuts, tol())
}

/// Every face of `body`, against each other and itself, is embedded.
fn the_solid_holds(what: &str, body: &Body<f64>) {
    let faces = body.faces().map(|(k, _)| k).collect();
    assert_eq!(asked(what, body, faces), Embedding::Embedded, "{what}");
}

/// **A face across its wall's seam is embedded.**
///
/// *Breaks if* a spline face's window is its chart's knot domain wherever the
/// face lies (`Crosses`, at two stations a lap apart).
#[test]
fn a_face_across_its_walls_seam_is_embedded() {
    let body = solid(&barrel(1.0, 0.0), ChartAxis::U, (0.3, 0.95));
    let ([_, across], _) = walls(&body);
    assert_eq!(
        asked("the barrel", &body, vec![across]),
        Embedding::Embedded
    );
}

/// **A station past the seam is placed by its copy in the knot domain**: the
/// face over `[0.95, 1.3]` holds `u = 1.1` as it holds `0.1`, and `1.5` no
/// more than `0.5`.
///
/// *Breaks if* a station past the domain is read on the boundary cell's
/// extension, which is no point of the wall.
#[test]
fn a_station_past_the_seam_is_placed_by_its_copy() {
    use topo::FaceContainment::{In, Out};
    let band = Band::linear(tol()).unwrap();
    for axis in AXES {
        let body = solid(&barrel(1.0, 0.0), axis, (0.3, 0.95));
        let ([_, across], _) = walls(&body);
        let placed = [0.1, 1.1, 0.5, 1.5].map(|u| {
            let at = match axis {
                ChartAxis::U => (u, 0.4),
                ChartAxis::V => (0.4, u),
            };
            topo::cell_region::station_region(&body, across, at, band)
        });
        assert_eq!(
            placed,
            [Some(In), Some(In), Some(Out), Some(Out)],
            "{axis:?}"
        );
    }
}

/// **A solid whose wall closes is embedded, wherever the wall is cut**, its
/// two wall faces against each other too: across the seam, beside it, and along it on either side; closed in
/// either channel; with a quarter of ε between the seam's two rows; and with
/// knots that do not move a whole lap exactly.
///
/// *Breaks if* a station past the domain is read on the boundary cell's
/// extension, the seam's row is one side's, or the two faces of one wall wait
/// for a plane that parts them (`Departure`, at a generator).
#[test]
fn a_solid_whose_wall_closes_is_embedded_wherever_it_is_cut() {
    let gap = 0.25 * tol().eps();
    for axis in AXES {
        for (wall, cuts) in [
            (barrel(1.0, 0.0), (0.3, 0.95)),
            (barrel(1.0, 0.0), (0.05, 0.6)),
            (barrel(1.0, 0.0), (0.0, 0.5)),
            (barrel(1.0, gap), (0.3, 0.95)),
            (barrel(1.1, 0.0), (0.33, 1.045)),
        ] {
            the_solid_holds(&format!("{axis:?} {cuts:?}"), &solid(&wall, axis, cuts));
        }
    }
}

/// **A face nearly a whole turn wide is embedded**: its lap's two ends lie in
/// what is left of the turn, half a thousandth of it from the face.
///
/// *Breaks if* the lap is laid off the face's middle.
#[test]
fn a_face_nearly_a_whole_turn_wide_is_embedded() {
    for axis in AXES {
        // Cut on the seam: one rim over the whole of it certifies at no fine ε.
        let wall = barrel(1.0, 0.0);
        let body = barrel_solid_split_on_the_seam(&wall, axis, (0.3, 0.301), tol());
        let ([_, across], _) = walls(&body);
        assert_eq!(
            asked("wide", &body, vec![across]),
            Embedding::Embedded,
            "{axis:?}"
        );
    }
}

/// **A face whose rims are cut on the seam is embedded**, no image of it
/// leaving the knot domain while its loop, lifted to the cover, does.
#[test]
fn a_face_of_iso_rows_across_its_walls_seam_is_embedded() {
    for axis in AXES {
        for cuts in [(0.3, 0.95), (0.25, 0.5)] {
            let body = barrel_solid_split_on_the_seam(&barrel(1.0, 0.0), axis, cuts, tol());
            for wall in walls(&body).0 {
                let what = format!("{axis:?} {cuts:?}: {wall:?}");
                assert_eq!(
                    asked(&what, &body, vec![wall]),
                    Embedding::Embedded,
                    "{what}"
                );
            }
        }
    }
}

/// **The two faces of one flat stretch of wall are embedded**: a wall that is
/// straight across its rims, where the faces leave their generator in one
/// plane's two halves.
#[test]
fn a_solid_whose_straight_wall_is_cut_is_embedded() {
    for axis in AXES {
        let body = solid(&straight_barrel(), axis, (0.3, 0.95));
        the_solid_holds(&format!("{axis:?}"), &body);
    }
}

/// The columns of a wall whose middle turns back on itself about its seam:
/// one loop, crossing itself a sixteenth or less to either side of it.
const CURLED: [(usize, (f64, f64)); 2] = [(1, (2.0, -2.0)), (16, (2.0, 2.0))];

/// **A closed wall that crosses itself beside its seam is still refused**,
/// at two points of the wall, one on each side of the seam.
///
/// *Breaks if* two places of one closed wall are taken for one because they
/// are near its seam.
#[test]
fn a_closed_wall_that_crosses_itself_beside_its_seam_is_read_crossing() {
    for axis in AXES {
        for period in [1.0, 1.1] {
            let cuts = (0.3 * period, 0.7 * period);
            let body = solid(&barrel_moved(period, &CURLED), axis, cuts);
            let ([_, across], _) = walls(&body);
            let read = asked("curled", &body, vec![across]);
            let Embedding::Crosses(Crossing::Coincidence {
                faces,
                stations,
                distance,
            }) = read
            else {
                panic!("{axis:?}, period {period}: {read:?}");
            };
            assert_eq!(faces, (across, across));
            assert!(distance <= tol().eps(), "{distance:e}");
            let mut at = stations.map(|(u, v)| match axis {
                ChartAxis::U => u / period,
                ChartAxis::V => v / period,
            });
            at.sort_by(f64::total_cmp);
            assert!(
                0.9 < at[0] && at[0] < 0.96 && 1.04 < at[1] && at[1] < 1.1,
                "{axis:?}, period {period}: {at:?}"
            );
        }
    }
}

/// The columns of a wall that turns a corner outward at its closing line,
/// about 117° at mid-height, and passes through itself nowhere.
const CORNERED: [(usize, (f64, f64)); 2] = [(1, (0.4, 0.35)), (16, (0.4, -0.35))];

/// **A face that ends on a corner its wall turns at the seam is embedded**,
/// on either side of it: the wall is cut along the seam, so the corner is
/// the two faces' edge and lies inside neither.
///
/// *Breaks if* a face beside the seam is read past it: the corner then runs
/// along the face's edge inside its window, where no cell across it is one to
/// one, and two points of it a part of ε apart read `Crosses`.
#[test]
fn a_face_beside_a_corner_at_the_seam_is_embedded() {
    for axis in AXES {
        let body = solid(&barrel_moved(1.0, &CORNERED), axis, (0.0, 0.5));
        for wall in walls(&body).0 {
            let what = format!("{axis:?}: {wall:?}");
            assert_eq!(
                asked(&what, &body, vec![wall]),
                Embedding::Embedded,
                "{what}"
            );
        }
    }
}

/// **A wall whose net does not repeat is refused, typed**, never read as
/// crossing itself: weights that are not equal, on knots that do not move a
/// whole lap exactly. The same weights over `[0, 1]` repeat, and hold.
#[test]
fn a_wall_that_does_not_repeat_is_refused_typed() {
    for axis in AXES {
        let ask = |period: f64| {
            let cuts = (0.3 * period, 0.95 * period);
            let body = solid(&barrel_weighted(period, 0.8), axis, cuts);
            let ([_, across], _) = walls(&body);
            asked("weighted", &body, vec![across])
        };
        assert_eq!(ask(1.0), Embedding::Embedded, "{axis:?}");
        let read = ask(1.1);
        let Embedding::Refused(EngineRefusal::Unsupported { carrier, .. }) = read else {
            panic!("{axis:?}: {read:?}");
        };
        assert!(carrier.contains("unequal weights"), "{carrier}");
    }
}

/// **A ring is read in its outer loop's lap**, whichever side of the seam it
/// stands on, and across it: the face over `[0.7, 1.3]` with the mouth of a
/// pocket in it.
///
/// *Breaks if* a ring's rim is read in the lap its own loop lifts to: the
/// face is then over more than one lap, and refused.
#[test]
fn a_ring_beside_the_seam_is_read_in_its_faces_lap() {
    for axis in AXES {
        for mouth in [(0.94, 0.98), (1.02, 1.06), (0.98, 1.02)] {
            let body =
                barrel_solid_with_a_pocket(&barrel(1.0, 0.0), axis, (0.3, 0.7), mouth, tol());
            let ([other, across], _) = walls(&body);
            assert_eq!(body.get_face(across).unwrap().rings.len(), 1);
            let what = format!("{axis:?}, a mouth over {mouth:?}");
            assert_eq!(
                asked(&what, &body, vec![other, across]),
                Embedding::Embedded,
                "{what}"
            );
        }
    }
}

/// The columns of a wall whose far side reaches across and out through the
/// near one about its seam, in a loop that runs through a mouth over
/// `[0.94, 0.98]`.
const PIERCING: [(usize, (f64, f64)); 2] = [(8, (4.0, 0.3)), (9, (4.0, -0.3))];

/// **A wall face that crosses the other at the rim of a hole in it is not
/// passed**: the two faces share a wall and two generators, and cross far
/// from both, at the mouth of a pocket.
///
/// *Breaks if* two faces of one wall are taken to be apart because the wall is
/// one to one over each cell.
#[test]
fn a_wall_that_crosses_itself_at_a_holes_rim_is_told() {
    let body = barrel_solid_with_a_pocket(
        &barrel_moved(1.0, &PIERCING),
        ChartAxis::U,
        (0.3, 0.7),
        (0.94, 0.98),
        tol(),
    );
    let ([far, holed], _) = walls(&body);
    // The crossing is told as a sliver within this many pairs.
    match asked_within(2_000, "piercing", &body, vec![far, holed]) {
        Embedding::Refused(EngineRefusal::Sliver { a, b, near, .. }) => {
            assert_eq!((a, b), (far, holed));
            assert!(near.is_some(), "at an edge's part");
        }
        Embedding::Crosses(Crossing::Coincidence { faces, .. }) => {
            assert_eq!(faces, (far, holed));
        }
        read => panic!("{read:?}"),
    }
}
