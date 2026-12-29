//! **A solid whose spline wall closes, asked whether it is embedded**
//! (`topo::clearance::embedded` on `topo::test_support::barrel_solid_closed_in`).
//! A face across its wall's seam is read in the one lap of the wall's cover it
//! lies in, on the net the volume is read on, and one beside the seam stops
//! short of its other side: the seam's two sides are one place, and no pair
//! asks how far apart they are.
//!
//! The two faces of one wall meet smoothly along the generators that cut it,
//! and are read apart there by the planes through the generator.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{NurbsSurface, SurfaceKind};
use geom_brep::ChartAxis;
use geom_core::{Affine3, Band, Interval, Point3, Tol, Vec3};
use topo::clearance::{
    BoundVerdict, Budgets, CellFloor, CertificateArm, ClearanceBound, Crossing,
    DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, Side, Sweep, Which, embedded, min_separation,
};
use topo::test_support::{
    barrel, barrel_moved, barrel_solid_at, barrel_solid_closed_in, barrel_solid_cut_along,
    barrel_solid_one_face, barrel_solid_split_on_the_seam, barrel_solid_with_a_pocket,
    barrel_solid_wrapped_once, barrel_weighted, read_from_another_edge, straight_barrel,
};
use topo::{Body, FaceKey};

const AXES: [ChartAxis; 2] = [ChartAxis::U, ChartAxis::V];

fn tol() -> Tol {
    Tol::witness()
}

/// `faces` of `body` against each other and themselves.
fn asked(what: &str, body: &Body<f64>, faces: Vec<FaceKey>) -> Embedding {
    asked_at(what, body, faces, 65_536)
}

/// [`asked`] with a budget of `max_cell_pairs`.
fn asked_at(what: &str, body: &Body<f64>, faces: Vec<FaceKey>, max_cell_pairs: usize) -> Embedding {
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

/// **Each face of a closed wall is embedded, wherever it is cut**: across the
/// seam, beside it, and along it on either side; closed in either channel; with
/// a quarter of ε between the seam's two rows; and with knots that do not move
/// a whole lap exactly.
///
/// *Breaks if* a station past the domain is read on the boundary cell's
/// extension, or the seam's row is one side's.
#[test]
fn each_face_of_a_closed_wall_is_embedded() {
    let gap = 0.25 * tol().eps();
    for axis in AXES {
        for (wall, cuts) in [
            (barrel(1.0, 0.0), (0.3, 0.95)),
            (barrel(1.0, 0.0), (0.05, 0.6)),
            (barrel(1.0, 0.0), (0.0, 0.5)),
            (barrel(1.0, gap), (0.3, 0.95)),
            (barrel(1.1, 0.0), (0.33, 1.045)),
        ] {
            let body = solid(&wall, axis, cuts);
            for wall in walls(&body).0 {
                let what = format!("{axis:?} {cuts:?}: {wall:?}");
                let read = asked(&what, &body, vec![wall]);
                assert_eq!(read, Embedding::Embedded, "{what}");
            }
        }
    }
}

/// The ε from which a face's rest beside a wall's rim is read here. Under it
/// the reading stops at the cutter's floor, typed
/// (`work/embed/a-spline-walls-rest-against-its-cap-refuses-at-the-cutters-floor-at-the-least-eps.md`):
/// refused at 1.37e-12, the least ε, and read at 5e-12.
const REST_READ: f64 = 5e-12;

fn stopped_at_the_floor(read: &Embedding) -> bool {
    matches!(
        read,
        Embedding::Refused(EngineRefusal::Floor {
            at: CellFloor::Run { .. },
            ..
        })
    )
}

/// **A solid whose wall closes is embedded, every face asked**: with the seam
/// inside one of its two wall faces, and with its rims cut on the seam, each a
/// span of the rim's one closed curve.
#[test]
fn a_solid_whose_wall_closes_is_embedded() {
    let wall = barrel(1.0, 0.0);
    let cut_on_it = barrel_solid_split_on_the_seam(&wall, ChartAxis::U, (0.3, 0.95), tol());
    for (what, body) in [
        ("across it", solid(&wall, ChartAxis::V, (0.3, 0.95))),
        ("cut on it", cut_on_it),
    ] {
        let read = asked(what, &body, body.faces().map(|(k, _)| k).collect());
        if tol().eps() < REST_READ {
            assert!(stopped_at_the_floor(&read), "{what}: {read:?}");
        } else {
            assert_eq!(read, Embedding::Embedded, "{what}");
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
/// leaving the knot domain while its loop, lifted to the cover, does. So is a
/// wall of one face cut on the seam, read from the half-edge that lifts it to
/// the lap below.
#[test]
fn a_face_of_iso_rows_across_its_walls_seam_is_embedded() {
    for axis in AXES {
        let body = barrel_solid_one_face(&barrel(1.1, 0.0), axis, false, tol()).unwrap();
        let wall = |k: &FaceKey| body.face_surface(*k).unwrap().kind() == SurfaceKind::Nurbs;
        let wall = body.faces().map(|(k, _)| k).find(wall).unwrap();
        let body = read_from_another_edge(body.clone(), wall, 0, 3);
        let read = asked("one face", &body, vec![wall]);
        assert_eq!(read, Embedding::Embedded, "{axis:?}");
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

/// **At the interval scalar the faces of a closed wall are embedded too**, and a
/// sharp corner inside one is no crossing there.
///
/// *Breaks if* a loop's reach is taken off the enclosures' middles, or two
/// neighbours there for a crossing.
#[test]
fn a_boxed_closed_wall_is_embedded() {
    let sharp = [(1, (0.4, 0.35)), (16, (0.4, -0.35))];
    for (columns, embeds) in [(&[][..], true), (&sharp[..], false)] {
        let wall = barrel_moved(1.0, columns);
        let body: Body<Interval> = barrel_solid_at(&wall, ChartAxis::U, (0.3, 0.7), tol());
        let of = topo::geometric(&body, tol()).unwrap_or_else(|e| panic!("tier 3: {e:?}"));
        let wall = |k: &FaceKey| body.face_surface(*k).unwrap().kind() == SurfaceKind::Nurbs;
        let faces: Vec<_> = body.faces().map(|(k, _)| k).filter(wall).collect();
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 512,
        };
        let read = embedded(&of, vec![faces[1]], Band::linear(tol()).unwrap(), budgets).verdict;
        let as_owed = match read {
            Embedding::Embedded => embeds,
            Embedding::Refused(_) => !embeds,
            Embedding::Crosses(_) => false,
        };
        assert!(as_owed, "{columns:?}: {read:?}");
    }
}

/// **A face cut a little short of its wall's seam, or a little past it, is
/// embedded**: by a part of ε, by five and by a hundred.
///
/// *Breaks if* the window of a face that stops short of the seam holds the
/// seam's other side: two cells there are apart by the little it stops short.
#[test]
fn a_face_cut_a_little_off_its_walls_seam_is_embedded() {
    for off in [0.14, 5.0, 100.0].map(|k| k * tol().eps()) {
        let body = solid(&barrel(1.0, 0.0), ChartAxis::U, (off, 0.5));
        for wall in walls(&body).0 {
            let read = asked("off the seam", &body, vec![wall]);
            assert_eq!(read, Embedding::Embedded, "{off:e}: {wall:?}");
        }
    }
}

/// **A clearance from a closed wall is what it is whether or not its face can be
/// asked if it is embedded**: a brick 0.35 off a wall with no edge along its
/// seam, and off one whose net does not repeat past it. The brick stands beside
/// the seam.
///
/// *Breaks if* a clearance is read off the embedding question's windows: both
/// are then refused.
#[test]
fn a_clearance_from_a_closed_wall_needs_no_window_of_the_embedding_question() {
    let off = topo::test_support::brick::<f64>((1.5, 2.0), (-0.2, 0.2), (0.3, 0.6), tol());
    let band = Band::linear(tol()).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let seamless = barrel_solid_wrapped_once(&barrel(1.0, 0.0), ChartAxis::U, 0.3, true, tol());
    let uneven = solid(&barrel_weighted(1.1, 0.8), ChartAxis::V, (0.33, 0.77));
    for (what, body) in [("seamless", seamless), ("uneven", uneven)] {
        let wall = |k: &FaceKey| body.face_surface(*k).unwrap().kind() == SurfaceKind::Nurbs;
        let faces: Vec<_> = body.faces().map(|(k, _)| k).filter(wall).collect();
        let refused = asked(what, &body, vec![*faces.last().unwrap()]);
        assert!(
            matches!(
                refused,
                Embedding::Refused(EngineRefusal::Unsupported { .. })
            ),
            "{what}: {refused:?}"
        );
        let a = Side { body: &body, faces };
        let b = Side {
            body: &off,
            faces: off.faces().map(|(k, _)| k).collect(),
        };
        let least = min_separation(&a, &b, false, band, budgets).unwrap();
        assert!(0.34 < least.lo(), "{what}: {}", least.lo());
        let sweep = Sweep {
            bound: ClearanceBound::at_least(0.2),
            band,
            budgets,
        };
        let (a, b) = (a.windows(Which::First), b.windows(Which::Second));
        let read = sweep.run(&a.unwrap(), &b.unwrap(), false, |_| {
            Err::<(), _>("no witness".to_owned())
        });
        assert_eq!(read.verdict, BoundVerdict::Holds, "{what}");
    }
}

/// **The two faces of one wall are embedded against each other**, at the
/// generators that cut them, where they are one smooth surface: on a wall that
/// bulges and a straight one, cut off the seam and on it, with a quarter of ε
/// between the seam's two rows, with knots that do not move a whole lap
/// exactly, and along a corner the wall turns at its seam.
#[test]
fn the_two_faces_of_one_wall_are_embedded_at_their_generators() {
    let gap = 0.25 * tol().eps();
    for (wall, axis, cuts) in [
        (straight_barrel(), ChartAxis::U, (0.3, 0.95)),
        (barrel(1.0, gap), ChartAxis::V, (0.3, 0.95)),
        (barrel(1.1, 0.0), ChartAxis::U, (0.33, 1.045)),
        (barrel_moved(1.0, &CORNERED), ChartAxis::V, (0.0, 0.5)),
    ] {
        let body = solid(&wall, axis, cuts);
        let read = asked("two walls", &body, walls(&body).0.to_vec());
        if tol().eps() < REST_READ {
            assert!(stopped_at_the_floor(&read), "{axis:?} {cuts:?}: {read:?}");
        } else {
            assert_eq!(read, Embedding::Embedded, "{axis:?} {cuts:?}");
        }
    }
}

/// The columns of a wall whose middle turns back on itself about its seam:
/// one loop, crossing itself three times at each height, a thirteenth of the
/// turn or less to either side of it.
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
            // At each height the wall crosses itself three times about its
            // seam, at a pair of places on its two sides each time. Which one
            // is told is the walk's; that it is one is asked of the wall.
            let mut at = stations.map(|(u, v)| match axis {
                ChartAxis::U => (u, v),
                ChartAxis::V => (v, u),
            });
            at.sort_by(|p, q| p.0.total_cmp(&q.0));
            let [(u, z), (w, y)] = at;
            assert!(
                0.92 * period < u && u < period,
                "{axis:?}, {period}: {at:?}"
            );
            assert!(
                period < w && w < 1.08 * period,
                "{axis:?}, {period}: {at:?}"
            );
            assert!(w - u > 0.06 * period, "{axis:?}, {period}: {at:?}");
            let wall = barrel_moved(period, &CURLED);
            let apart = wall.eval(u, z).distance(wall.eval(w - period, y));
            assert!(apart <= tol().eps(), "{axis:?}, {period}: {apart:e} apart");
        }
    }
}

/// The columns of a wall that turns a corner outward at its closing line,
/// about 117° at mid-height, and passes through itself nowhere.
const CORNERED: [(usize, (f64, f64)); 2] = [(1, (0.4, 0.35)), (16, (0.4, -0.35))];

/// **A face that ends on a corner its wall turns at the seam is embedded**,
/// on either side of it, from whichever half-edge its loop is read: the wall
/// is cut along the seam, so the corner is the two faces' edge and lies inside
/// neither.
///
/// *Breaks if* a face beside the seam is read past it: the corner then runs
/// along the face's edge inside its window, where no cell across it is one to
/// one, and two points of it a part of ε apart read `Crosses`. Read from the
/// generator on the seam, the face over `[0.5, 1]` lifts to `[−0.5, 0]`.
#[test]
fn a_face_beside_a_corner_at_the_seam_is_embedded() {
    for axis in AXES {
        let body = solid(&barrel_moved(1.0, &CORNERED), axis, (0.0, 0.5));
        for wall in walls(&body).0 {
            for n in 0..4 {
                let what = format!("{axis:?}: {wall:?} from {n}");
                let body = read_from_another_edge(body.clone(), wall, 0, n);
                assert_eq!(
                    asked(&what, &body, vec![wall]),
                    Embedding::Embedded,
                    "{what}"
                );
            }
        }
    }
}

/// **A face that lies across a corner its wall turns at the seam is never told
/// to cross itself**: it is embedded where the corner turns 44° or 82° at
/// mid-height, and refused at 85°, 95° and 117°, where no cell across the
/// corner is one to one, however small, on a wall that bulges besides. The
/// sharpest is asked turned off its axes too. Whether a face may lie across
/// such a corner is open
/// (`work/topo/a-corner-at-a-closed-charts-closing-line-is-cut-by-no-door-and-refused-by-no-tier.md`).
///
/// *Breaks if* two neighbours on the two sides of the corner, a part of ε
/// apart, are taken for two places the face meets itself at (`Crosses`).
#[test]
fn a_face_across_a_corner_at_the_seam_is_no_crossing() {
    let turned =
        Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.1), Vec3::new(0.48, 0.6, 0.64), 0.7);
    let turned = geom_core::test_support::rigid(&turned, tol());
    for ((x, y), axis, embeds) in [
        ((1.1, 0.3), ChartAxis::U, true),
        ((0.823, 0.35), ChartAxis::V, true),
        ((0.797, 0.35), ChartAxis::U, false),
        ((0.701, 0.35), ChartAxis::V, false),
        ((0.4, 0.35), ChartAxis::U, false),
        ((0.4, 0.35), ChartAxis::V, false),
    ] {
        let wall = barrel_moved(1.0, &[(1, (x, y)), (16, (x, -y))]);
        let body = solid(&wall, axis, (0.3, 0.7));
        let poses = if x > 0.5 || axis == ChartAxis::V {
            vec![body]
        } else {
            vec![topo::transform_rigid(&body, &turned).unwrap(), body]
        };
        for body in poses {
            let across = walls(&body).0[1];
            let read = asked_at("across a corner", &body, vec![across], 512);
            let as_owed = match read {
                Embedding::Embedded => embeds,
                Embedding::Refused(_) => !embeds,
                Embedding::Crosses(_) => false,
            };
            assert!(as_owed, "({x}, {y}), {axis:?}: {read:?}");
        }
    }
}

/// **A face whose loop reaches both ends of a lap, and is not the whole patch,
/// is never told to cross itself**: at a vertex at each end, which the wall
/// names twice; along part of an edge at each; and at the tip of a cut at each.
/// It is refused there
/// (`work/embedwalk/a-face-that-touches-both-ends-of-its-lap-is-split-to-the-floor-and-refused.md`),
/// and one that stays a little short of both ends is embedded, as is the other
/// face of the wall where its loop reaches less than a lap.
///
/// *Breaks if* one place of the wall, named a lap apart, is taken for two.
#[test]
fn a_face_that_reaches_both_ends_of_its_lap_is_no_crossing() {
    let vertices = [[(0.0, 0.0), (0.5, 1.0)], [(0.5, 0.0), (1.0, 1.0)]];
    let narrower = [[(0.0, 0.0), (0.3, 1.0)], [(0.7, 0.0), (1.0, 1.0)]];
    let short = [[(0.05, 0.0), (0.3, 1.0)], [(0.7, 0.0), (0.95, 1.0)]];
    let along = [
        [(0.0, 0.0), (0.0, 0.4), (0.3, 1.0)],
        [(0.5, 0.0), (1.0, 0.6), (1.0, 1.0)],
    ];
    let tips = [
        [(0.3, 0.0), (0.0, 0.35), (0.3, 1.0)],
        [(0.7, 0.0), (1.0, 0.65), (0.7, 1.0)],
    ];
    for axis in AXES {
        for (what, cuts, embeds) in [
            ("vertices", [&vertices[0][..], &vertices[1]], [false, false]),
            ("narrower", [&narrower[0], &narrower[1]], [false, true]),
            ("short", [&short[0], &short[1]], [true, true]),
            ("along", [&along[0], &along[1]], [false, true]),
            ("tips", [&tips[0], &tips[1]], [false, true]),
        ] {
            let body = barrel_solid_cut_along(axis, cuts, tol());
            for (wall, embeds) in walls(&body).0.into_iter().zip(embeds) {
                let read = asked_at(what, &body, vec![wall], 512);
                let as_owed = match read {
                    Embedding::Embedded => embeds,
                    Embedding::Refused(_) => !embeds,
                    Embedding::Crosses(_) => false,
                };
                assert!(as_owed, "{axis:?}, {what}, {wall:?}: {read:?}");
            }
        }
    }
}

/// The wall whose columns 8 and 9, half a turn from its seam, change places by
/// `back`: about mid-height it turns back on itself there, in one loop.
fn looped(back: f64) -> NurbsSurface<f64> {
    let y = (std::f64::consts::PI / 16.0).tan() + back;
    barrel_moved(1.0, &[(8, (-1.0, -y)), (9, (-1.0, y))])
}

/// Where [`looped`]'s mid-height passes through itself, `(½ − s, ½ + s)`, and
/// how far its loop stands off that place.
fn crossing(wall: &NurbsSurface<f64>) -> (f64, f64) {
    let y = |s: f64| wall.eval(0.5 + s, 0.5).y;
    // It runs back from the middle of the loop, and on past its two ends.
    let (mut lo, mut hi) = (0.0, 0.06);
    while y(lo) * y(hi) >= 0.0 {
        lo = if lo == 0.0 { 1e-7 } else { 2.0 * lo };
        assert!(lo < hi, "the mid-height loops");
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if y(lo) * y(mid) <= 0.0 {
            hi = mid
        } else {
            lo = mid
        }
    }
    let height = (wall.eval(0.5 + lo, 0.5).x - wall.eval(0.5, 0.5).x).abs();
    (lo, height)
}

/// **A trimmed face that crosses itself in a small loop is never certified**: the
/// loop a millimetre and four high at mid-height, and less toward the rims,
/// where it closes up, so that its two sheets are within the band of each other
/// at some heights and past it beside. It is told, or refused. (Loops of 5 ε and
/// of 500 ε are refused; the wall all but stands still there, and each takes
/// minutes.)
///
/// *Breaks if* two places near in the chart, taken for one, let their cells
/// pass.
#[test]
fn a_small_loop_in_a_trimmed_face_is_never_certified() {
    for want in [1e-3, 4e-3] {
        let (mut lo, mut hi) = (0.0, 0.5);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if crossing(&looped(mid)).1 < want {
                lo = mid
            } else {
                hi = mid
            }
        }
        let wall = looped(hi);
        let (s, height) = crossing(&wall);
        assert!((height / want - 1.0).abs() < 0.1, "{height:e} for {want:e}");
        let apart = wall.eval(0.5 - s, 0.5).distance(wall.eval(0.5 + s, 0.5));
        assert!(apart < 1e-14, "one point: {apart:e}");
        let body = solid(&wall, ChartAxis::U, (0.3, 0.7));
        let read = asked_at("a small loop", &body, vec![walls(&body).0[0]], 512);
        assert_ne!(read, Embedding::Embedded, "{want}");
    }
}

/// **A face wrapped once round its wall is refused at its own cut**, off the
/// seam, where its two ends meet smoothly along one generator
/// (`work/embedsmooth/a-face-wrapped-once-round-a-closed-spline-wall-is-refused-at-its-own-cut.md`).
/// The solid is embedded, so the row says what is read, not what is owed.
#[test]
fn a_face_wrapped_once_is_refused_at_its_cut() {
    for axis in AXES {
        let body = barrel_solid_wrapped_once(&barrel(1.0, 0.0), axis, 0.3, false, tol());
        let wall = |k: &FaceKey| body.face_surface(*k).unwrap().kind() == SurfaceKind::Nurbs;
        let wall = body.faces().map(|(k, _)| k).find(wall).unwrap();
        let read = asked("wrapped once", &body, vec![wall]);
        let Embedding::Refused(EngineRefusal::Uncertified { a, b, arm, .. }) = read else {
            panic!("{axis:?}: {read:?}");
        };
        assert_eq!((a, b, arm), (wall, wall, CertificateArm::Departure));
    }
}

/// **A face wrapped once round its wall and cut on the seam is embedded**,
/// where its rims are the wall's own iso rows: the face is the whole patch.
#[test]
fn a_face_wrapped_once_and_cut_on_the_seam_is_embedded() {
    for axis in AXES {
        for last in [false, true] {
            let body = barrel_solid_one_face(&barrel(1.0, 0.0), axis, last, tol()).unwrap();
            let on_net = |k: &FaceKey| body.face_surface(*k).unwrap().spline_chart().is_some();
            let wall = body.faces().map(|(k, _)| k).filter(on_net).collect();
            let read = asked("one face", &body, wall);
            assert_eq!(read, Embedding::Embedded, "{axis:?}, stated last: {last}");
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
            let ([_, across], _) = walls(&body);
            assert_eq!(body.get_face(across).unwrap().rings.len(), 1);
            let what = format!("{axis:?}, a mouth over {mouth:?}");
            assert_eq!(
                asked(&what, &body, vec![across]),
                Embedding::Embedded,
                "{what}"
            );
        }
    }
}

/// Scratch: outside the slow set's list.
#[test]
fn zz_a_solid_whose_wall_closes_is_e() {
    a_solid_whose_wall_closes_is_embedded();
}

/// Scratch: outside the slow set's list.
#[test]
fn zz_the_two_faces_of_one_wall_are_() {
    the_two_faces_of_one_wall_are_embedded_at_their_generators();
}
