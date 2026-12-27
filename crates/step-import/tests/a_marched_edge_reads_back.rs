//! **A result with a marched section edge reads back from the file we
//! write**: the native body's census, face kinds and volume.
//!
//! The kernel holds such an edge as a part of a marched spline, and the
//! file states that spline whole, past the edge's vertices.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::{Affine3, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::{AtRestBody, BooleanResult};

use crate::common::{arena_census, at_rest};

type Frame = RigidMotion<f64>;

fn tol() -> Tol {
    Tol::witness()
}

/// The polygon `(x, y)` turned whole about the y axis.
fn turned(polygon: &[(f64, f64)]) -> AtRestBody<f64> {
    let corners = polygon
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    at_rest(&ts::revolved_about_y(corners, Revolution::Full, tol()))
}

/// [`rod`], turned a quarter about `about` and moved by `by`.
fn laid_rod(r: f64, about: Vec3<f64>, by: Vec3<f64>) -> AtRestBody<f64> {
    laid(rod(r), about, by)
}

/// A rod of radius `r` and half length 1.5 about the y axis.
fn rod(r: f64) -> AtRestBody<f64> {
    length_of_rod(r, (-1.5, 1.5))
}

/// A taper about the y axis, of half length `half`, from radius `from` to
/// `to`.
fn taper((from, to): (f64, f64), half: f64) -> AtRestBody<f64> {
    turned(&[(0.0, -half), (from, -half), (to, half), (0.0, half)])
}

/// `body` turned by `turn` about `about` through the origin, and then moved
/// by `by`.
fn turned_by(
    body: AtRestBody<f64>,
    (about, turn): (Vec3<f64>, f64),
    by: Vec3<f64>,
) -> AtRestBody<f64> {
    let turn = Affine3::rotation_about_axis(Point3::origin(), about, turn);
    [turn, Affine3::translation(by)]
        .iter()
        .fold(body, |body, step| {
            let step = geom_core::test_support::rigid(step, tol());
            at_rest(&topo::transform_rigid(&body, &step).unwrap())
        })
}

/// `body` turned a quarter about `about` and moved by `by`.
fn laid(body: AtRestBody<f64>, about: Vec3<f64>, by: Vec3<f64>) -> AtRestBody<f64> {
    turned_by(body, (about, core::f64::consts::FRAC_PI_2), by)
}

/// A rod of radius `r` about the y axis, from `y = from` to `to`.
fn length_of_rod(r: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
    turned(&[(0.0, from), (r, from), (r, to), (0.0, to)])
}

/// How many faces lie on each kind of surface.
fn kinds(body: &AtRestBody<f64>) -> BTreeMap<String, usize> {
    let mut kinds = BTreeMap::new();
    for (_, face) in body.faces() {
        let kind = body.get_surface(face.surface).unwrap().kind();
        *kinds.entry(format!("{kind:?}")).or_default() += 1;
    }
    kinds
}

/// `made`, a Boolean's result, written and read back is the body written.
fn reads_back(what: &str, made: BooleanResult<f64>) {
    reads_back_to(what, made, 0.0);
}

/// [`reads_back`], the volumes apart by no more than `slack` past what
/// their own pads allow.
fn reads_back_to(what: &str, made: BooleanResult<f64>, slack: f64) {
    let BooleanResult::Body(made) = made else {
        panic!("{what}: a body")
    };
    let native = at_rest(&made.body);
    let text =
        step_export::step_string(&native, &step_export::StepOptions::default(), tol()).unwrap();
    assert!(
        text.contains("B_SPLINE_CURVE_WITH_KNOTS"),
        "{what}: an edge is marched"
    );
    let back = match import_step(&text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(other) => panic!("{what}: one solid: {other:?}"),
        Err(e) => panic!("{what}: imports: {}", e.render()),
    };
    assert_eq!(arena_census(&back), arena_census(&native), "{what}: census");
    assert_eq!(kinds(&back), kinds(&native), "{what}: face kinds");
    let [(want, held), (got, pad)] = [&native, &back].map(|body| {
        let read = topo::test_support::pinned_volume(what, body, tol());
        (read.volume, read.volume_pad)
    });
    assert!(
        (got - want).abs() <= held + pad + 1e-13 * want + slack,
        "{what}: volume {got} within {pad} against the native {want} within {held}"
    );
}

/// Whether the row stands down: at the least ε a march's stations are so
/// close that one of these bodies takes minutes.
fn stands_down() -> bool {
    let least = tol().eps() <= test_utils::least_eps();
    if least {
        test_utils::vacuity::stood_down("the least eps", "a marched body takes minutes there");
    }
    least
}

/// **A ball bored off its centre**, along its poles and clear of both.
#[test]
fn a_ball_bored_off_its_centre_reads_back() {
    if stands_down() {
        return;
    }
    let ball = at_rest(&ts::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()));
    let rod = laid_rod(0.3, Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.1, 0.0, 0.0));
    reads_back(
        "the bored ball",
        topo::subtract(&ball, &rod, tol()).unwrap(),
    );
}

/// **A cross hole that parts a shaft's chamfer.** The hole leaves the
/// chamfer's cone as two faces, each bounded by two arcs and two marched
/// edges and winding no turn about the axis. Which side of each the apex
/// lies is read off the edges' own parts of their splines: the whole of
/// one ends 0.22 past its vertex.
#[test]
fn a_cross_hole_through_a_chamfer_reads_back() {
    if stands_down() {
        return;
    }
    let shaft = turned(&[(0.0, -1.0), (0.5, -1.0), (0.5, 0.9), (0.4, 1.0), (0.0, 1.0)]);
    let hole = laid_rod(0.1, Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.92, 0.0));
    reads_back(
        "the bored chamfer",
        topo::subtract(&shaft, &hole, tol()).unwrap(),
    );
}

/// **A blind bore that meets a through bore off its axis.** The two meet in
/// one loop, which touches the sphere of its own ball. Red if the loop's
/// section is read over that ball: whether the loop is inside it is
/// undecided at a branch point of the sweep, at every tolerance.
#[test]
fn a_blind_bore_into_a_through_bore_reads_back() {
    if stands_down() {
        return;
    }
    let block = at_rest(&ts::brick(
        (-0.09, 0.09),
        (-0.12, 0.12),
        (-0.12, 0.12),
        tol(),
    ));
    let through = topo::subtract(&block, &length_of_rod(0.03, (-0.5, 0.5)), tol()).unwrap();
    let BooleanResult::Body(through) = through else {
        panic!("a bored block is a body")
    };
    let blind = laid(
        length_of_rod(0.0256, (0.0, 0.2)),
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(0.0, 0.0, 0.0077),
    );
    reads_back(
        "the two bores",
        topo::subtract(&at_rest(&through.body), &blind, tol()).unwrap(),
    );
}

/// `body` less `tool`, a body.
fn less(body: &AtRestBody<f64>, tool: &AtRestBody<f64>) -> AtRestBody<f64> {
    let BooleanResult::Body(cut) = topo::subtract(body, tool, tol()).unwrap() else {
        panic!("what is left is a body")
    };
    at_rest(&cut.body)
}

/// **A side bore into a through bore a third again as wide**, both of a few
/// millimetres. Red at 1e-6 if a branch that a wider ball lists and the march
/// does not certify is an answer: one runs on toward where the two walls are
/// nearly tangent, past the edge.
#[test]
fn a_small_side_bore_into_a_through_bore_reads_back() {
    if stands_down() {
        return;
    }
    let block = at_rest(&ts::brick(
        (-0.02, 0.02),
        (-0.03, 0.03),
        (-0.02, 0.02),
        tol(),
    ));
    let through = less(&block, &length_of_rod(0.005, (-0.1, 0.1)));
    for side in [0.003527, 0.00424] {
        let bore = laid(
            length_of_rod(side, (0.0, 0.1)),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::zero(),
        );
        reads_back(
            &format!("the side bore of {side}"),
            topo::subtract(&through, &bore, tol()).unwrap(),
        );
    }
}

/// **Two holes through a slab, one leaned, whose walls cross.** Red at 1e-6 if
/// a carrier that stops short of an end of the edge is taken: with no foot of
/// that end on it, it is cut there as one is that stops beside it.
#[test]
fn an_upright_hole_and_a_leaned_one_across_it_read_back() {
    if stands_down() {
        return;
    }
    let slab = at_rest(&ts::brick(
        (-0.03, 0.03),
        (-0.03, 0.03),
        (-0.0045833, 0.0045833),
        tol(),
    ));
    let hole = |r: f64, lean: f64, by: Vec3<f64>| {
        let upright = laid(length_of_rod(r, (-0.3, 0.2)), Vec3::unit_x(), Vec3::zero());
        turned_by(upright, (Vec3::unit_x(), lean), by)
    };
    let upright = hole(0.0059234, 0.0, Vec3::new(-0.0078503, -0.0022373, 0.0));
    let leaned = hole(
        0.0042952,
        -0.186303,
        Vec3::new(-0.0035755, 0.0245318, 0.0982695),
    );
    reads_back(
        "the two holes",
        topo::subtract(&less(&slab, &upright), &leaned, tol()).unwrap(),
    );
}

/// **A square hole into the wall of a lofted round post.** Red at 1e-6 if the
/// section with the wall is asked from the middle of the edge alone
/// (`geom_brep::section_domain::seed_shares`): that march meets a step that the
/// band does not decide.
#[test]
fn a_square_hole_into_a_lofted_wall_reads_back() {
    if stands_down() {
        return;
    }
    let up = |z: f64| Frame::world_at(Point3::new(0.0, 0.0, z)).unwrap();
    let round = |(r, z): (f64, f64)| {
        let ends = [(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)];
        let ring = profile::test_support::bulge_loop(ends.to_vec());
        profile::Profile::new(profile::SketchPlane::from_frame(up(z)), vec![ring])
            .validate(tol())
            .unwrap()
    };
    let rings = [(0.4, 0.0), (0.5, 0.5), (0.35, 1.0)].map(round);
    let post = sweep::loft_profiles(&rings, &sweep::LoftMatch::InOrder, 2, tol()).unwrap();
    let frame = [(UnitVec3::exact_y(), 1.876), (UnitVec3::exact_z(), 5.2)]
        .into_iter()
        .fold(up(0.664), |frame, (about, angle)| {
            frame
                .compose(Frame::rotation(about, angle).unwrap())
                .unwrap()
        });
    let square = [
        (-0.05, -0.085),
        (0.05, -0.085),
        (0.05, 0.085),
        (-0.05, 0.085),
    ];
    let square = square.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let plane = profile::SketchPlane::from_frame(frame);
    let hole = at_rest(&ts::prism_on(plane, square, 1.0, tol()));
    reads_back(
        "the hole",
        topo::subtract(&post.body, &hole, tol()).unwrap(),
    );
}

/// **A leaned hole that breaks out through a rod's side.** Its two marched
/// edges run at a small angle between the walls. Red at 1e-9 if their
/// sections are read over the edges' own balls, whose spheres cut them at the
/// edges' own ends: a march's fit is loosest beside its cut, and there it
/// stands past the band from the curve the file prints.
#[test]
fn a_leaned_hole_out_through_a_rods_side_reads_back() {
    if stands_down() {
        return;
    }
    let rod = length_of_rod(0.031089, (-0.0566, 0.0566));
    let hole = turned_by(
        length_of_rod(0.0088662, (-0.229, 0.01)),
        (Vec3::new(0.0, 0.0, -1.0), 0.1172),
        Vec3::new(0.0009175, 0.2383536, -0.0265104),
    );
    reads_back(
        "the leaned hole",
        topo::subtract(&rod, &hole, tol()).unwrap(),
    );
}

/// The tolerances the row below runs at: the widest is a few millionths of
/// the bodies' size, and at the finest one body alone, the two tapers', has a
/// loop that its own ball leaves undecided.
const BANDS: [f64; 3] = [3e-6, 1e-6, 1e-8];

/// **An edge whose section runs along the sphere of the edge's own ball
/// reads back at any tolerance**: a whole loop of the section, which touches
/// the sphere at its farthest points, and an arc whose loop runs close to it
/// past the arc's ends. The section is read over a wider ball there
/// (`geom_brep::section_domain`), the pose still levered at the edge's own.
/// Red, at one tolerance or another, for every body, if it is read over the
/// edge's ball alone. A process has one tolerance, so each is a child's.
#[test]
fn a_loop_along_its_own_ball_reads_back_at_every_band() {
    for eps in BANDS {
        let row = "a_marched_edge_reads_back::loops_along_their_own_balls";
        assert_eq!(
            test_utils::offer::run(row, eps),
            test_utils::offer::Outcome::Pass,
            "at {eps:e}"
        );
    }
}

/// The child row of [`a_loop_along_its_own_ball_reads_back_at_every_band`],
/// at its process's own tolerance.
#[test]
#[ignore = "a child row, run at the tolerance its host names"]
fn loops_along_their_own_balls() {
    // Each body's marched edges are a fit of the true ones at ε, so the two
    // bodies' part by about 2ε. An edge moved by that on its faces'
    // surfaces changes the volume by its length times that times the body's
    // reach from the origin, over 3: these run under 6 m, within 1.6 m.
    let slack = 2.0 * tol().eps() * 6.0 * 1.6 / 3.0;
    let across = Vec3::new(0.0, 0.0, -1.0);
    let by = |x, y, z| Vec3::new(x, y, z);
    let taper_and_rod = (
        taper((0.6, 0.4), 1.0),
        laid_rod(0.2, across, by(0.0, 0.0, 0.15)),
    );
    let tapers = (
        taper((0.6, 0.4), 1.0),
        laid(taper((0.3, 0.1), 1.5), across, by(0.0, 0.0, 0.0)),
    );
    reads_back_to(
        "a taper bored across, off its axis",
        topo::subtract(&taper_and_rod.0, &taper_and_rod.1, tol()).unwrap(),
        slack,
    );
    reads_back_to(
        "the common part of two tapers",
        topo::intersect(&tapers.0, &tapers.1, tol()).unwrap(),
        slack,
    );
    reads_back_to(
        "a rod bored by another that all but leaves it",
        topo::subtract(&rod(0.5), &laid_rod(0.3, across, by(0.0, 0.0, 0.19)), tol()).unwrap(),
        slack,
    );
    let crossed = topo::union(&rod(0.5), &laid_rod(0.3, across, by(0.0, 0.0, 0.0)), tol());
    let BooleanResult::Body(crossed) = crossed.unwrap() else {
        panic!("two crossing rods unite in a body")
    };
    let slot = at_rest(&ts::brick((-0.1, 0.1), (0.2, 2.0), (-2.0, 2.0), tol()));
    reads_back_to(
        "two crossing rods and a slot that parts their loops",
        topo::subtract(&at_rest(&crossed.body), &slot, tol()).unwrap(),
        slack,
    );
    test_utils::offer::report("loops", &test_utils::offer::Outcome::Pass);
}

/// `text` with each marched edge of two crossing rods, of 0.5 about y and 0.3
/// about x, stated on its whole loop as one closed spline that starts `start`
/// of the way along the edge, and how many edges were.
fn on_whole_loops(text: &str, start: f64) -> (String, usize) {
    use core::f64::consts::TAU;
    let arguments = |id: &str| {
        let found = text.lines().find(|l| l.starts_with(&format!("{id} = ")));
        found.unwrap().split_once("'', ").unwrap().1.to_owned()
    };
    let refs = |of: &str| -> Vec<String> {
        of.split(|c: char| c != '#' && !c.is_ascii_digit())
            .filter(|w| w.starts_with('#'))
            .map(str::to_owned)
            .collect()
    };
    let at = |point: &str| -> [f64; 3] {
        let of = arguments(point);
        let of = of.trim_start_matches('(').trim_end_matches([')', ';']);
        let read: Vec<f64> = of.split(", ").map(|v| v.parse().unwrap()).collect();
        read.try_into().unwrap()
    };
    let round = |point: &str| {
        let [_, y, z] = at(point);
        z.atan2(y)
    };
    let (mut out, mut next, mut edges) = (Vec::new(), 900_000, 0);
    for line in text.lines() {
        let Some((id, of)) = line.split_once(" = EDGE_CURVE('', ") else {
            out.push(line.to_owned());
            continue;
        };
        let [from, to, curve] = refs(of).try_into().unwrap();
        let stated = text.lines().find(|l| l.starts_with(&format!("{curve} = ")));
        if !stated.unwrap().contains("B_SPLINE_CURVE_WITH_KNOTS") {
            out.push(line.to_owned());
            continue;
        }
        assert!(of.contains(".T."), "the edge runs with its curve");
        edges += 1;
        let net = refs(&arguments(&curve));
        let (middle, after) = (net.len() / 2, net.len() / 2 + 1);
        let turn = (round(&net[after]) - round(&net[middle]) + TAU / 2.0).rem_euclid(TAU);
        let way = (turn - TAU / 2.0).signum();
        let ends = [&from, &to].map(|v| round(&refs(&arguments(v))[0]));
        let arc = (way * (ends[1] - ends[0])).rem_euclid(TAU);
        let side = at(&net[middle])[0].signum();
        let points: Vec<_> = (0..=960)
            .map(|k| {
                let turned = TAU * f64::from(k % 960) / 960.0;
                let (s, c) = (ends[0] + way * (start * arc + turned)).sin_cos();
                let (y, z) = (0.3 * c, 0.3 * s);
                Point3::new(side * (0.25 - z * z).sqrt(), y, z)
            })
            .collect();
        let whole = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
        let first = next;
        for p in whole.control() {
            out.push(format!(
                "#{next} = CARTESIAN_POINT('', ({:?}, {:?}, {:?}));",
                p.x, p.y, p.z
            ));
            next += 1;
        }
        let net: Vec<_> = (first..next).map(|k| format!("#{k}")).collect();
        let (values, counts): (Vec<_>, Vec<_>) = whole
            .knot_values()
            .runs()
            .map(|(value, count)| (format!("{value:?}"), count.to_string()))
            .unzip();
        let listed = |of: Vec<String>| of.join(", ");
        out.push(format!(
            "#{next} = B_SPLINE_CURVE_WITH_KNOTS('', 3, ({}), .UNSPECIFIED., .T., .F., \
             ({}), ({}), .UNSPECIFIED.);",
            listed(net),
            listed(counts),
            listed(values),
        ));
        out.push(format!(
            "{id} = EDGE_CURVE('', {from}, {to}, #{next}, .T.);"
        ));
        next += 1;
    }
    (out.join("\n") + "\n", edges)
}

/// **A marched edge may run through the start of the closed spline that it is
/// stated on**: rods crossing, each arc of their loops stated on its whole
/// loop, from inside the arc and from outside it.
#[test]
fn a_marched_edge_reads_back_across_its_closed_splines_start() {
    if stands_down() {
        return;
    }
    let small = laid_rod(0.3, Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, 0.0));
    let BooleanResult::Body(made) = topo::union(&rod(0.5), &small, tol()).unwrap() else {
        panic!("one body")
    };
    let native = at_rest(&made.body);
    let options = step_export::StepOptions::default();
    let text = step_export::step_string(&native, &options, tol()).unwrap();
    let want = topo::test_support::pinned_volume("the rods", &native, tol());
    for start in [0.5, 0.1, -0.2] {
        let (stated, edges) = on_whole_loops(&text, start);
        assert!(edges >= 2, "{edges} marched edges");
        let what = format!("from {start}");
        let back = match import_step(&stated, &ImportOptions::default(), tol()) {
            Ok(StepImport::Solid { body, .. }) => body,
            Ok(other) => panic!("{what}: one solid: {other:?}"),
            Err(e) => panic!("{what}: imports: {}", e.render()),
        };
        assert_eq!(arena_census(&back), arena_census(&native), "{what}: census");
        let got = topo::test_support::pinned_volume(&what, &back, tol());
        assert!(
            (got.volume - want.volume).abs() <= got.volume_pad + want.volume_pad,
            "{what}: volume {} against {}",
            got.volume,
            want.volume
        );
    }
}
