//! **Rows on two walls held apart in their own frames**
//! ([`OwnFrames`]), each in three placements: as it is drawn, turned 45° about `y`, and turned 0.7 rad
//! about an axis that keeps none of the world's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{NurbsSurface, Surface};
use geom_core::interval::certification::Certification as _;
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Bounds as _, Interval, Point3, Vec3};

use super::carry_rows::Sheet;
use crate::pair_section::domain_about;
use crate::pair_section::spline_implicit::carry_rows::{band, pt, wall};
use crate::ssi::Section;
use crate::ssi::enclose::{NurbsBoxes, UvWindow};
use crate::ssi::own_frames::OwnFrames;

/// The three placements, each an axis and an angle.
const PLACED: [([f64; 3], f64); 3] = [
    ([0.0, 1.0, 0.0], 0.0),
    ([0.0, 1.0, 0.0], std::f64::consts::FRAC_PI_4),
    ([0.3, -0.5, 0.81], 0.7),
];

/// `net` turned by `angle` about the line through the origin along `axis`,
/// and then moved by `by`.
fn turned(
    net: &NurbsSurface<f64>,
    (axis, angle): ([f64; 3], f64),
    by: Vec3<f64>,
) -> NurbsSurface<f64> {
    let [x, y, z] = axis;
    let axis = Vec3::new(x, y, z).normalize();
    let turn = Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    net.map_points(|p| turn.transform_point(p) + by)
}

fn net(s: &Surface<f64>) -> NurbsSurface<f64> {
    let Surface::Nurbs(net) = s else {
        unreachable!("the fixtures are splines")
    };
    (**net).clone()
}

const HOME: Vec3<f64> = Vec3::new(0.0, 0.0, 0.0);

/// **A pair of walls turned together is read as it was where it was
/// drawn**: the same arcs, over as many cells to within a quarter and a
/// few. The bulged wall against a level sheet close under its top, against
/// a leaning bent one, and against itself turned 0.8 rad across it. These
/// poses keep to that bound; one whose arc halves its tube in one placement
/// and not in another takes several times the cells
/// (`work/sectarms/a-low-angle-pairs-arc-certifies-as-drawn-and-escalates-once-turned.md`).
///
/// Red against: the world's axes read in place of the walls' own, which run
/// out of cells under the third placement.
#[test]
fn a_pair_turned_in_space_is_read_as_where_it_was_drawn() {
    let bulged = net(&wall(1.0));
    let sheet = |c: f64, by: f64, k: f64| net(&Sheet { c, by, k }.surface());
    let across = turned(&bulged, ([1.0, 0.0, 0.0], 0.8), Vec3::new(0.013, 0.95, 0.4));
    let poses = [
        ("level", sheet(1.15 - 0.15 * 0.0081, 0.0, 0.0), 2),
        ("leaning", sheet(1.10, 0.02, 0.02), 2),
        ("across", across, 1),
    ];
    for (what, other, arcs) in poses {
        let read = PLACED.map(|by| {
            let (a, b) = (turned(&bulged, by, HOME), turned(&other, by, HOME));
            let domain = domain_about(a.control()[0], 8.0, 16.0);
            let out = Section::of(&a, &b, domain, band()).unwrap().all();
            let out = out.unwrap_or_else(|e| panic!("{what} at {by:?}: {e:?}"));
            assert_eq!(out.branches.len(), arcs, "{what} at {by:?}");
            out.exhaustiveness.examined
        });
        let (least, most) = (read.iter().min().unwrap(), read.iter().max().unwrap());
        assert!(4 * most <= 5 * least + 32, "{what}: cells {read:?}");
    }
}

/// Whether the walls are held apart over their whole charts, in each
/// placement.
fn apart(a: &NurbsSurface<f64>, b: &NurbsSurface<f64>, past: f64) -> [Option<bool>; 3] {
    let whole = UvWindow::new(0.0, 1.0, 0.0, 1.0).unwrap();
    PLACED.map(|by| {
        let walls = [a, b].map(|w| turned(w, by, HOME));
        let boxes = [&walls[0], &walls[1]].map(NurbsBoxes::new);
        OwnFrames::of(boxes).apart([whole; 2], past)
    })
}

/// **Two walls nearly parallel are told apart over their whole width**, by
/// a gap a hundredth of it: their normals share a line that is all
/// rounding, or none at all, and no direction is asked of it. The distance
/// asked is held from both sides.
///
/// Red against: the world's axes, and the distance dropped.
#[test]
fn walls_nearly_parallel_are_apart_by_their_gap_in_every_placement() {
    let gap = 0.02;
    let level = net(&Sheet {
        c: 1.0,
        by: 0.0,
        k: 0.0,
    }
    .surface());
    for lean in [0.0, 1e-15, 1e-9, 1e-4] {
        let other = turned(&level, ([0.0, 0.0, 1.0], lean), Vec3::new(0.0, gap, 0.0));
        for (a, b) in [(&level, &other), (&other, &level)] {
            assert_eq!(apart(a, b, 0.0), [Some(true); 3], "lean {lean}");
            assert_eq!(apart(a, b, 0.9 * gap), [Some(true); 3], "lean {lean}");
            assert_eq!(apart(a, b, 1.1 * gap), [Some(false); 3], "lean {lean}");
        }
    }
}

/// **A wall that bends is apart from a flat one along the flat one's
/// normal**, where its own middle's shows nothing: the bulged wall, which
/// leaves its foot at a slope of 0.3, and a flat sheet of that slope over
/// it, nearest at the foot. The gap over the pair is an interval, and the
/// distance asked is held against its near end.
///
/// Red against: the first wall's frame alone, or the second's, and the
/// gap's far end read.
#[test]
fn a_wall_that_bends_is_apart_along_a_flat_partners_normal() {
    let bulged = net(&wall(1.0));
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = [-1.0, 1.0].map(|x| [0.0, 2.0].map(|z| pt(x, 1.02 + 0.3 * z, z)));
    let sheet = NurbsSurface::new(k(), k(), control.concat(), vec![1.0; 4]).unwrap();
    let gap = 0.02 / 1.09_f64.sqrt();
    for (a, b) in [(&bulged, &sheet), (&sheet, &bulged)] {
        assert_eq!(apart(a, b, 0.0), [Some(true); 3]);
        assert_eq!(apart(a, b, 0.9 * gap), [Some(true); 3]);
        assert_eq!(apart(a, b, 1.1 * gap), [Some(false); 3]);
    }
}

/// **Over a window of many cells the control points' box holds the wall**
/// ([`NurbsBoxes::framed_read`]), and over one of few the wall's own box is
/// read: a rippled wall of six cells by four, in its own frame.
///
/// Red against: the control points of the window's first cells left out,
/// or its last, and a row's length taken for a column's.
#[test]
fn a_wide_windows_box_holds_the_walls_points() {
    let k = |cells: i32| {
        let inner = (1..cells).map(|k| f64::from(k) / f64::from(cells));
        let knots = [0.0; 4].into_iter().chain(inner).chain([1.0; 4]);
        KnotVector::clamped(knots.collect(), 3).unwrap()
    };
    let at = |i: i32, j: i32| {
        let (x, z) = (f64::from(i) / 4.0, f64::from(j) / 4.0);
        pt(x, 0.2 * (3.0 * x).sin() * (2.0 * z).cos(), z)
    };
    let control = (0..9).flat_map(|i| (0..7).map(move |j| at(i, j))).collect();
    let weights = (0..63).map(|k| 1.0 + f64::from(k % 3)).collect();
    let rippled = turned(
        &NurbsSurface::new(k(6), k(4), control, weights).unwrap(),
        PLACED[2],
        HOME,
    );
    let boxes = NurbsBoxes::new(&rippled);
    let window = |[u0, u1]: [f64; 2], [v0, v1]: [f64; 2]| UvWindow::new(u0, u1, v0, v1).unwrap();
    for w in [
        window([0.0, 1.0], [0.0, 1.0]),
        window([0.2, 0.7], [0.4, 0.95]),
        window([0.1, 0.12], [0.05, 0.99]),
        window([0.2, 0.3], [0.4, 0.45]),
    ] {
        let seat = boxes.own_seat(boxes.own_station(w));
        let boxed = boxes.in_seat(seat).framed_read(w).met();
        for (i, j) in (0..=8).flat_map(|i| (0..=8).map(move |j| (i, j))) {
            let along = |r: geom_core::spline::ParamRange, k: i32| {
                let t = r.start() + (r.end() - r.start()) * f64::from(k) / 8.0;
                t.clamp(r.start(), r.end())
            };
            let p = rippled.eval(along(w.u, i), along(w.v, j));
            let p = seat.point([p.x, p.y, p.z].map(Interval::point));
            for (axis, (b, p)) in [boxed.x, boxed.y, boxed.z].into_iter().zip(p).enumerate() {
                let (b, p) = (b.ends().unwrap(), p.ends().unwrap());
                assert!(b.lo() <= p.hi() && p.lo() <= b.hi(), "{w:?}, axis {axis}");
            }
        }
    }
}

/// **Knots that stand together leave a search as short as it was.** A
/// bicubic wall and its copy, 0.05 m off, are cleared in no more than twice
/// the cells with a knot of the middle two or three times on either axis or
/// both, and in no more than four times with three knots there a nanometre
/// apart: one shape in one chart, cut into cells of no size or next to none.
///
/// Red against: a window's empty spans counted as cells of it.
#[test]
fn walls_with_knots_that_stand_together_are_cleared_as_soon() {
    let k = || KnotVector::clamped([[0.0; 4], [1.0; 4]].concat(), 3).unwrap();
    let wall = |off: f64| {
        let control = (0..16).map(|n| {
            let (i, j) = (n / 4, n % 4);
            let y = 0.1 * f64::from((7 * n + 3) % 11) / 11.0;
            pt(f64::from(i) / 3.0, y + off, f64::from(j) / 3.0)
        });
        NurbsSurface::new(k(), k(), control.collect(), vec![1.0; 16]).unwrap()
    };
    let hair = [0.5 - 1e-9, 0.5, 0.5 + 1e-9];
    let cuts: [[&[f64]; 2]; 6] = [
        [&[], &[]],
        [&[0.5; 2], &[0.5]],
        [&[0.5], &[0.5; 2]],
        [&[0.5; 2], &[0.5; 2]],
        [&[0.5; 3], &[0.5; 3]],
        [&hair, &hair],
    ];
    for turn in PLACED {
        let mut uncut = None;
        for [us, vs] in cuts {
            let [a, b] = [0.0, 0.05].map(|off| {
                let cut = wall(off).refine_knots_u(us).unwrap();
                turned(&cut.refine_knots_v(vs).unwrap(), turn, HOME)
            });
            let about = domain_about(pt(0.0, 0.0, 0.0), 6.0, 12.0);
            let read = Section::of(&a, &b, about, band()).and_then(|s| s.all());
            let read = read.unwrap_or_else(|e| panic!("{us:?} by {vs:?}, {turn:?}: {e:?}"));
            assert!(read.branches.is_empty());
            let cells = read.exhaustiveness.examined;
            let uncut = *uncut.get_or_insert(cells);
            let times = if us == hair { 4 } else { 2 };
            assert!(
                cells <= times * uncut,
                "{us:?} by {vs:?}, {turn:?}: {cells} cells, {uncut} uncut"
            );
        }
    }
}

/// **What the world's axes clear is cleared**: two flat strips beside one
/// another in one plane, half a millimetre between them along `y` and along
/// no axis of either's own frame. Each is ten metres long and a tenth wide,
/// its chart's `u` running at 45° across it. One cell clears them as drawn;
/// in the walls' own frames a cell has to be as short as the gap.
///
/// Red against: the walls' own frames alone, which spend the budget.
#[test]
fn walls_apart_along_an_axis_of_the_worlds_are_cleared_in_one_cell() {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let strip = |y: f64| {
        let control = [0.0, 0.1].map(|u| [0.0, 10.0].map(|v| pt(u + v, u + y, 0.0)));
        NurbsSurface::new(k(), k(), control.concat(), vec![1.0; 4]).unwrap()
    };
    let [a, b] = [0.0, 0.1005].map(strip);
    let about = domain_about(pt(5.0, 0.0, 0.0), 6.0, 12.0);
    let read = Section::of(&a, &b, about, band()).and_then(|s| s.all());
    let read = read.unwrap();
    assert!(read.branches.is_empty());
    assert_eq!(read.exhaustiveness.examined, 1);
}

/// **Where a wall refuses its box, nothing is known**: a wall across the
/// other, whose weights are so far apart that their products leave the
/// numbers.
///
/// Red against: a refused box read as one that is not apart.
#[test]
fn a_refused_box_is_no_answer() {
    let bulged = net(&wall(1.0));
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = [-1.0, 1.0].map(|x| [0.0, 2.0].map(|z| pt(x, 1.1, z)));
    let weights = vec![1e200, 1e-200, 1e200, 1e-200];
    let refused = NurbsSurface::new(k(), k(), control.concat(), weights).unwrap();
    let whole = UvWindow::new(0.0, 1.0, 0.0, 1.0).unwrap();
    let own = OwnFrames::of([&bulged, &refused].map(NurbsBoxes::new));
    assert_eq!(own.apart([whole; 2], 0.0), None);
}

/// **A wall with no normal along the middle of its chart is read in the
/// frame beside it**: a flat strip whose `x` runs as `(2u − 1)³`, so that it
/// stands still at `u = ½` and nowhere else, and a second one over it.
///
/// Red against: a frame looked for along the way to the chart's middle
/// alone, which finds none here and takes the world's axes.
#[test]
fn a_wall_with_no_normal_along_its_middle_is_read_beside_it() {
    let (ku, kv) = (
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
    );
    let strip = |y: f64| {
        let control = [-1.0, 1.0, -1.0, 1.0].map(|x| [0.0, 2.0].map(|z| pt(x, y, z)));
        let (ku, kv) = (
            KnotVector::clamped(ku.clone(), 3),
            KnotVector::clamped(kv.clone(), 1),
        );
        NurbsSurface::new(ku.unwrap(), kv.unwrap(), control.concat(), vec![1.0; 8]).unwrap()
    };
    assert_eq!(apart(&strip(0.0), &strip(0.02), 0.0), [Some(true); 3]);
}

/// **A wall whose corner is a pole is read in the frame beside it.** The
/// wall is a flat triangle, one side of its chart shrunk to its tip, so its
/// first partial and its normal vanish there, and the window's middle
/// stands nearest that side. A second triangle stands over it.
///
/// Red against: the frame taken at the pole itself, and the world's axes.
#[test]
fn a_wall_at_its_pole_is_read_in_a_frame_that_turns_with_it() {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let triangle = |y: f64| {
        let tip = pt(0.0, y, 0.0);
        let control = vec![tip, pt(-1.0, y, 1.0), tip, pt(1.0, y, 1.0)];
        NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap()
    };
    let (lower, upper) = (triangle(0.0), triangle(1e-3));
    let tip = UvWindow::new(0.0, 1.0, 0.0, 0.1).unwrap();
    for by in PLACED {
        let walls = [&lower, &upper].map(|w| turned(w, by, HOME));
        let boxes = [&walls[0], &walls[1]].map(NurbsBoxes::new);
        assert_eq!(boxes[0].own_station(tip).1, 0, "the pole's station");
        let read = OwnFrames::of(boxes).apart([tip; 2], 0.0);
        assert_eq!(read, Some(true), "{by:?}");
    }
}

/// **Two walls 20 m long and a metre wide cross in one branch from end to
/// end**, in either order and wherever they stand. The first's crossing
/// stands on its side, and settled once more it is 7e-12 m past it at
/// ε 1e-9.
///
/// Red against: a crossing marched from where it settles alone, which has no
/// branch to start there (`SeedOffDomain`).
#[test]
fn long_thin_walls_section_from_end_to_end() {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let net = |at: [[f64; 3]; 9]| {
        let control = at.map(|[x, y, z]| pt(x, y, z)).to_vec();
        NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap()
    };
    let level = net([
        [-10.0, 0.069, -0.5],
        [-10.0, 0.03, 0.0],
        [-10.0, 0.114, 0.5],
        [0.0, -0.038, -0.5],
        [0.0, -0.112, 0.0],
        [0.0, -0.101, 0.5],
        [10.0, -0.056, -0.5],
        [10.0, 0.009, 0.0],
        [10.0, 0.039, 0.5],
    ]);
    let steep = net([
        [-10.98, 0.714, -0.209],
        [-10.98, 0.03, -0.008],
        [-10.98, -0.548, 0.397],
        [0.02, 0.661, -0.312],
        [0.02, 0.04, 0.01],
        [0.02, -0.615, 0.266],
        [11.02, 0.677, -0.281],
        [11.02, 0.005, -0.058],
        [11.02, -0.597, 0.301],
    ]);
    let more = [
        (([0.9, 0.2, -0.4], 1.9), HOME),
        (([-0.35, 0.6, 0.7], 2.6), Vec3::new(3.0, -2.0, 5.0)),
    ];
    for (turn, by) in PLACED.map(|turn| (turn, HOME)).into_iter().chain(more) {
        let [level, steep] = [&level, &steep].map(|wall| turned(wall, turn, by));
        let about = domain_about(pt(by.x, by.y, by.z), 20.0, 40.0);
        for (order, a, b) in [("drawn", &level, &steep), ("swapped", &steep, &level)] {
            let read = Section::of(a, b, about, band()).and_then(|s| s.all());
            let read = read.unwrap_or_else(|e| panic!("{order}, turned {turn:?}: {e:?}"));
            let [branch] = &read.branches[..] else {
                panic!("{order}: {} branches", read.branches.len());
            };
            let (t0, t1) = branch.params();
            let run = (branch.carrier().eval(t1) - branch.carrier().eval(t0)).norm();
            assert!((run - 20.0).abs() < 0.01, "{order}: {run} m end to end");
        }
    }
}
