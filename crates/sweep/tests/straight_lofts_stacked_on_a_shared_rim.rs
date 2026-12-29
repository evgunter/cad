//! **Two lofts of square sections, one standing on the other.** Each side
//! wall is a spline surface, and the rim that two walls share is straight:
//! a side row of both, and so their edge, as a round rim is.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, prism, stacked_at};
use topo::test_support::{pinned_volume, volume_at};
use topo::{AtRestBody, BooleanDecision, BooleanError, BooleanResult};

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

fn tol() -> Tol {
    Tol::witness()
}

/// The loft through centred squares of these half-widths at `zs`,
/// quadratic along `z`.
fn loft(halves: [f64; 3], zs: [f64; 3]) -> AtRestBody<f64> {
    let sections = halves.map(|h| {
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let at = |(x, y): (f64, f64)| (Point2::new(h * x, h * y), 0.0);
        vec![bulge_loop(corners.map(at).to_vec())]
    });
    let lofted = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&zs),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("it lofts");
    finished("the loft", lofted.body.into_body(), tol())
}

/// The volume of the loft of half-widths `1, 1 + d, 1` over a unit of
/// height: its middle section halves the loft's parameter, so its half-width
/// at height `s` is `1 + 4d·s(1 − s)`, and `4∫(1 + 4d·s(1 − s))² ds` is this.
fn barrel_volume(d: f64) -> f64 {
    4.0 * (1.0 + 4.0 * d / 3.0 + 8.0 * d * d / 15.0)
}

/// `got` is a closed body, one solid of `faces` faces and volume `want`.
fn holds(what: &str, got: Result<BooleanResult<f64>, BooleanError>, faces: usize, want: f64) {
    holds_within(what, got, faces, want, 1e-12);
}

/// [`holds`], with the volume to `slack` beyond its own pad.
fn holds_within(
    what: &str,
    got: Result<BooleanResult<f64>, BooleanError>,
    faces: usize,
    want: f64,
    slack: f64,
) {
    let body = built(what, got, faces);
    let v = pinned_volume(what, &body, tol());
    weighs_and_meshes(what, &body, &v, want, slack);
}

/// `got`'s body, of `faces` faces.
fn built(
    what: &str,
    got: Result<BooleanResult<f64>, BooleanError>,
    faces: usize,
) -> AtRestBody<f64> {
    let body = match got {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    };
    assert_eq!(body.solids().count(), 1, "{what}: solids");
    assert_eq!(body.faces().count(), faces, "{what}: faces");
    body
}

/// `body`'s volume, measured as `v`, is `want` to `slack` beyond its pad,
/// and its mesh is closed.
fn weighs_and_meshes(
    what: &str,
    body: &AtRestBody<f64>,
    v: &topo::MassProperties<f64>,
    want: f64,
    slack: f64,
) {
    assert!(
        (v.volume - want).abs() <= v.volume_pad + slack,
        "{what}: {} against {want} within {:e} and {slack:e}",
        v.volume,
        v.volume_pad
    );
    let mesh = mesh::tessellate(body, 5e-3, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: mesh {e:?}"));
}

/// Every op of `low` and `high`, bodies of these volumes that meet in one
/// square alone, in both orders: the union is their eight walls and two
/// caps, a difference is what it is taken from, and nothing is common.
fn stacked(what: &str, low: (&AtRestBody<f64>, f64), high: (&AtRestBody<f64>, f64)) {
    stacked_in(what, 10, low, high);
}

/// [`stacked`], with a union of this many faces.
fn stacked_in(
    what: &str,
    faces: usize,
    (low, l): (&AtRestBody<f64>, f64),
    (high, h): (&AtRestBody<f64>, f64),
) {
    for (order, a, b, va) in [("low, high", low, high, l), ("high, low", high, low, h)] {
        let what = |op| format!("{what}, {op} of {order}");
        let run = |op: Op| op(a, b, tol());
        holds(&what("union"), run(topo::union), faces, l + h);
        holds(&what("difference"), run(topo::subtract), 6, va);
        let common = run(topo::intersect);
        assert!(
            matches!(common, Ok(BooleanResult::Empty)),
            "{}: {common:?}",
            what("intersection")
        );
    }
}

/// The two walls at each side of the rim meet at a crease.
#[test]
fn two_square_lofts_stacked_at_a_crease_unite() {
    let low = loft([1.0, 1.3, 1.0], [0.0, 0.5, 1.0]);
    let high = loft([1.0, 1.2, 1.0], [1.0, 1.5, 2.0]);
    stacked(
        "a crease",
        (&low, barrel_volume(0.3)),
        (&high, barrel_volume(0.2)),
    );
}

/// The upper loft is turned over, so its walls' charts run along the rim
/// against the lower ones'.
#[test]
fn a_square_loft_turned_over_unites_with_the_one_below() {
    let low = loft([1.0, 1.3, 1.0], [0.0, 0.5, 1.0]);
    let up = loft([1.0, 1.2, 1.0], [-2.0, -1.5, -1.0]).into_body();
    let over = topo::transform_rigid(&up, &RigidMotion::half_turn_x()).unwrap();
    let high = finished("the loft turned over", over, tol());
    stacked(
        "turned over",
        (&low, barrel_volume(0.3)),
        (&high, barrel_volume(0.2)),
    );
}

/// The walls run on from one another within 1.5° of smoothly. Their middle
/// sections do not halve the lofts' parameters, so the union is held to the
/// two volumes as measured.
#[test]
fn two_square_lofts_stacked_almost_smoothly_unite() {
    let low = loft([0.7, 0.9, 1.0], [0.0, 0.5, 1.0]);
    let high = loft([1.0, 1.0, 0.9], [1.0, 1.5, 2.0]);
    let volume = |what, b| pinned_volume(what, b, tol()).volume;
    let (l, h) = (volume("low", &low), volume("high", &high));
    stacked("almost smooth", (&low, l), (&high, h));
}

/// The lower loft of a smooth pair, and the upper one whose middle
/// half-width is `d` off running on from it exactly smoothly: the walls
/// lean in at slopes `4·0.2` and `4·(0.2 − d)` at the rim.
fn run_on(d: f64) -> [(AtRestBody<f64>, f64); 2] {
    [
        (loft([1.0, 1.2, 1.0], [0.0, 0.5, 1.0]), barrel_volume(0.2)),
        (
            loft([1.0, 0.8 + d, 1.0], [1.0, 1.5, 2.0]),
            barrel_volume(d - 0.2),
        ),
    ]
}

/// The walls run on into one another smoothly, exactly or off it by a
/// rounding or a hundredth of ε to either side. The seam reads smooth, and
/// it is the row both walls share, so it is described as that.
#[test]
fn two_square_lofts_stacked_smoothly_unite() {
    for d in [0.0, 1e-16, -1e-16, 1e-2 * tol().eps(), -1e-2 * tol().eps()] {
        let [(low, l), (high, h)] = run_on(d);
        stacked(&format!("smooth but for {d:e}"), (&low, l), (&high, h));
    }
}

/// **An operation after the smooth union reads its seam like any other
/// edge**: a cut through the rim takes the united body into its two parts,
/// by a slab that crosses two of the rim's sides and by a brick in the
/// middle of one. With `h(z)` the half-width, whose integral over the stack
/// is 2, the slab holds `∫ 2h (h + 0.1) dz`, half the body and 0.4. The brick
/// holds `∫ 0.3 (h − 0.5) dz` over 0.6 about the rim, where `h` is as far
/// over 1 below as it is under 1 above: 0.09.
#[test]
fn a_smooth_union_is_cut_across_its_seam() {
    let [(low, l), (high, h)] = run_on(0.0);
    let v = l + h;
    let Ok(BooleanResult::Body(whole)) = topo::union(&low, &high, tol()) else {
        panic!("the smooth pair unites");
    };
    let slab = ((-3.0, 3.0), (-3.0, 0.1), (-1.0, 3.0));
    let peg = ((0.5, 3.0), (0.2, 0.5), (0.7, 1.3));
    // The peg leaves a notch of five faces and takes two of the walls along.
    for (what, (x, y, z), inside, [kept, taken]) in [
        ("a slab", slab, v / 2.0 + 0.4, [9, 9]),
        ("a brick", peg, 0.09, [15, 7]),
    ] {
        let cut = finished(what, brick::<f64>(x, y, z, tol()), tol());
        let part = |what: String, got, faces, want| {
            let body = built(&what, got, faces);
            // A wall trimmed across its rulings is measured by cells, which
            // run out before they meet the pinned resolution at the least ε.
            let measured = volume_at(&what, &body, tol(), 1e-6);
            weighs_and_meshes(&what, &body, &measured, want, 1e-12);
        };
        let less = topo::subtract(&whole.body, &cut, tol());
        part(format!("less {what}"), less, kept, v - inside);
        let common = topo::intersect(&whole.body, &cut, tol());
        part(format!("within {what}"), common, taken, inside);
    }
}

/// How a stack is cut in two about its rim, at `z = 1`.
#[derive(Clone, Copy, Debug)]
enum Cut {
    /// The part below `y = 0.1`.
    Upright,
    /// The part below this height.
    Level(f64),
    /// The part below a plane through the middle of the rim's square, which
    /// falls along `y`.
    Leaning,
}

impl Cut {
    fn tool(self) -> AtRestBody<f64> {
        let wide = (-3.0, 3.0);
        let body = match self {
            Self::Upright => brick::<f64>(wide, (-3.0, 0.1), (-1.0, 3.0), tol()),
            Self::Level(z) => brick::<f64>(wide, wide, (-1.0, z), tol()),
            Self::Leaning => {
                let lean = RigidMotion::from_axis_and_reference(
                    Point3::new(0.0, 0.0, 1.0),
                    Vec3::new(0.0, 0.3, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                    geom_core::test_support::StandIn::Reading,
                    geom_core::Band::linear(tol()).unwrap(),
                )
                .unwrap();
                let flat = brick::<f64>(wide, wide, (-4.0, 0.0), tol());
                topo::transform_rigid(&flat, &lean).unwrap()
            }
        };
        finished("the tool", body, tol())
    }
}

/// The stack whose upper loft is `1, m, 1` wide, cut in two and united
/// again, in both orders: the stack's volume, its ten faces and a closed
/// mesh.
fn halves_unite(m: f64, cuts: &[Cut]) {
    let low = loft([1.0, 1.2, 1.0], [0.0, 0.5, 1.0]);
    let high = loft([1.0, m, 1.0], [1.0, 1.5, 2.0]);
    let v = barrel_volume(0.2) + barrel_volume(m - 1.0);
    let whole = built("the stack", topo::union(&low, &high, tol()), 10);
    for cut in cuts {
        let tool = cut.tool();
        let part = |op: Op| match op(&whole, &tool, tol()) {
            Ok(BooleanResult::Body(b)) => b.body,
            other => panic!("{cut:?}: {other:?}"),
        };
        let (rest, taken) = (part(topo::subtract), part(topo::intersect));
        for (order, a, b) in [
            ("rest first", &rest, &taken),
            ("taken first", &taken, &rest),
        ] {
            let what = format!("{m}, {cut:?}, {order}");
            holds(&what, topo::union(a, b, tol()), 10, v);
        }
    }
}

/// **The parts of a stack cut in two about its rim are the stack again.** A
/// wall of the one part and the wall round the corner from it of the other
/// have one chart corner in common, on the rim, and where the cut took it no
/// face has a vertex there. Red where only a face's own corners are handed
/// to the pair's reading.
///
/// The smooth stack cut across its rim refuses elsewhere
/// (`work/sectarms/two-parts-of-a-smooth-stack-of-lofts-cut-across-its-rim-refuse-to-unite.md`).
#[test]
fn a_smooth_stack_cut_level_beside_its_rim_unites_again() {
    halves_unite(0.8, &[Cut::Level(1.001), Cut::Level(0.999)]);
}

/// [`a_smooth_stack_cut_level_beside_its_rim_unites_again`], over a crease.
#[test]
fn a_creased_stack_cut_level_beside_its_rim_unites_again() {
    halves_unite(1.2, &[Cut::Level(1.001), Cut::Level(0.999)]);
}

/// [`a_smooth_stack_cut_level_beside_its_rim_unites_again`], cut across the
/// rim.
#[test]
fn a_creased_stack_cut_across_its_rim_unites_again() {
    halves_unite(1.2, &[Cut::Upright, Cut::Leaning]);
}

/// [`a_smooth_stack_cut_level_beside_its_rim_unites_again`], over a sharper
/// crease and every cut.
#[test]
fn a_sharply_creased_stack_cut_in_two_unites_again() {
    let level = [Cut::Level(1.001), Cut::Level(0.999)];
    halves_unite(1.4, &[Cut::Upright, Cut::Leaning, level[0], level[1]]);
}

/// **The smooth seam holds at rest in another pose, and on faces turned
/// inside out**: the pair stands along a direction that no axis is, and
/// their union, taken out of a block around it, leaves the block and a void
/// with the union's ten faces reversed.
#[test]
fn a_smooth_union_builds_leaning_and_as_a_void() {
    let pair = run_on(0.0);
    let v = pair[0].1 + pair[1].1;
    let lean = RigidMotion::from_axis_and_reference(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(1.0, 2.0, 3.0),
        Vec3::new(1.0, 0.0, 0.0),
        geom_core::test_support::StandIn::Reading,
        geom_core::Band::linear(tol()).unwrap(),
    )
    .unwrap();
    let [low, high] = pair.map(|(b, _)| {
        let moved = topo::transform_rigid(&b.into_body(), &lean).unwrap();
        finished("a leaning loft", moved, tol())
    });
    let whole = match topo::union(&low, &high, tol()) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("leaning: {other:?}"),
    };
    let r = (-4.0, 4.0);
    let block = finished("the block", brick::<f64>(r, r, r, tol()), tol());
    let void = topo::subtract(&block, &whole, tol());
    holds("the void", void, 16, 512.0 - v);
    holds("leaning", topo::union(&low, &high, tol()), 10, v);
}

/// The upper loft's section at the rim is wider by 100 ε, so no wall's row
/// is within ε of the other's: the union keeps the ring by which the upper
/// loft's foot overhangs the lower's cap, and shares no rim.
#[test]
fn square_lofts_whose_rims_are_apart_keep_the_ring_between_them() {
    let low = loft([1.0, 1.3, 1.0], [0.0, 0.5, 1.0]);
    let high = loft([1.0 + 100.0 * tol().eps(), 1.2, 1.0], [1.0, 1.5, 2.0]);
    let h = pinned_volume("high", &high, tol()).volume;
    stacked_in("apart", 11, (&low, barrel_volume(0.3)), (&high, h));
}

/// The same with the upper loft turned over, so that the walls' charts run
/// along the rim against each other.
#[test]
fn a_loft_turned_over_unites_smoothly_with_the_one_below() {
    let low = loft([1.0, 1.2, 1.0], [0.0, 0.5, 1.0]);
    let up = loft([1.0, 0.8, 1.0], [-2.0, -1.5, -1.0]).into_body();
    let over = topo::transform_rigid(&up, &RigidMotion::half_turn_x()).unwrap();
    let high = finished("the loft turned over", over, tol());
    stacked(
        "smooth, turned over",
        (&low, barrel_volume(0.2)),
        (&high, barrel_volume(-0.2)),
    );
}

/// The prism one unit deep over the trapezoid of these half-widths at these
/// heights.
fn trapezoid([w0, w1]: [f64; 2], [y0, y1]: [f64; 2]) -> AtRestBody<f64> {
    let corners = [(-w0, y0), (w0, y0), (w1, y1), (-w1, y1)];
    let section = corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    finished("the prism", prism::<f64>(section, 1.0, tol()), tol())
}

/// **A rim whose angle is in the band refuses, and says it is the seam's
/// wedge**, to either side of smooth. The slopes there differ by 1.2 ε. Flat
/// walls that meet at the same angle do not come to that question: the merge
/// takes each pair as one plane, and the union has six faces. Which plane it
/// keeps moves the volume by up to `2|d|`, for walls of height 1 and depth 1
/// whose far edges move by `2|d|`.
#[test]
fn a_rim_in_the_band_refuses_between_spline_walls_and_merges_between_planes() {
    for d in [0.3 * tol().eps(), -0.3 * tol().eps()] {
        let [(low, _), (high, _)] = run_on(d);
        let flat = [
            trapezoid([1.4, 1.0], [-0.5, 0.0]),
            trapezoid([1.0, 0.6 + 2.0 * d], [0.0, 0.5]),
        ];
        for (order, i, j) in [("low, high", 0, 1), ("high, low", 1, 0)] {
            let what = format!("{d:e} off, {order}");
            let lofts = [&low, &high];
            let got = topo::union(lofts[i], lofts[j], tol());
            assert!(
                matches!(&got, Err(BooleanError::Escalated(asked))
                    if matches!(asked.decision(), BooleanDecision::SeamWedge)),
                "{what}: {got:?}"
            );
            let merged = topo::union(&flat[i], &flat[j], tol());
            let slack = 2.0 * d.abs() + 1e-12;
            holds_within(&format!("{what}, planes"), merged, 6, 2.0 + d, slack);
        }
    }
}
