//! **A loft's edge lying in a face of the other operand**
//! (`topo::boolean::slit`). Square sections stacked at degree 1 meet at
//! ring edges, each between two spline walls, and a block's face holds
//! one of the edges. Where both walls leave the edge into the face's
//! material the edge is parted in two, one for each wall, and a wall's
//! side of the face is read from its control net all along the edge.
//!
//! The lofts: the **waist**, half-widths 1.4, 1, 1.4, whose ring is
//! reflex; **five stations**, 1.4, 1, 1.4, 1, 1.4, two such rings; the
//! **belly**, 1, 1.4, 1, and the **frustum**, 1, 1.4, whose widest ring
//! rests in the face from inside. Sections are a metre apart, from
//! `z = 0`.
#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Point2, Tol};
use sweep::test_support::{brick, finished, stacked_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

const WAIST: [f64; 3] = [1.4, 1.0, 1.4];
const BELLY: [f64; 3] = [1.0, 1.4, 1.0];

/// Squares of half-widths `widths`, a metre apart, lofted at `degree`.
fn lofted(widths: &[f64], degree: usize) -> AtRestBody<f64> {
    let square = |&w: &f64| [(-w, -w), (w, -w), (w, w), (-w, w)];
    let squares: Vec<_> = widths.iter().map(square).collect();
    lofted_through(&squares, degree)
}

/// The sections of these corners, a metre apart, lofted at `degree`.
fn lofted_through(sections: &[[(f64, f64); 4]], degree: usize) -> AtRestBody<f64> {
    let heights: Vec<_> = (0u32..).map(f64::from).take(sections.len()).collect();
    let sections: Vec<_> = sections
        .iter()
        .map(|corners| {
            let corners = corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
            vec![profile::test_support::bulge_loop(corners)]
        })
        .collect();
    let tol = Tol::witness();
    let built = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&heights),
        &sweep::LoftMatch::InOrder,
        degree,
        tol,
    );
    finished("the loft", built.unwrap().body.into_body(), tol)
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished("the block", brick::<f64>(x, y, z, tol), tol)
}

fn built(what: &str, r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what} builds: {other:?}"),
    }
}

/// Holds `body` to `solids` solids and to the volume `want`, a closed
/// form, within the reading's own pad and the rounding of the two. The pad is
/// held to the resolution asked, or to a hundredth of a micron over the
/// surface where a finer one was: a narrow curved wall can spend its rounds
/// before it meets that.
fn holds(what: &str, body: &AtRestBody<f64>, solids: usize, want: f64) {
    let tol = Tol::witness();
    assert_eq!(body.solids().count(), solids, "{what}: solids");
    let resolution = topo::test_support::pinned_resolution(tol);
    let read = topo::mass_properties(body, tol, resolution)
        .unwrap()
        .enclosure;
    let asked = topo::test_support::pinned_len(tol).max(1e-8) * read.surface_area;
    assert!(
        read.volume_pad <= asked,
        "{what}: {read:?} pads past {asked:e}"
    );
    assert!(
        (read.volume - want).abs() <= read.volume_pad + 1e-12,
        "{what}: {want} for {read:?}"
    );
}

/// Holds `body`'s mesh closed.
fn meshes(what: &str, body: &AtRestBody<f64>) {
    let mesh = mesh::tessellate(body, 0.01, Tol::witness())
        .unwrap_or_else(|e| panic!("{what} meshes: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: the mesh: {e:?}"));
}

/// **What of a waist lies past the plane of its ring is two solids**, one
/// above the ring and one below, meeting along the ring's edge: the whole
/// edge, the piece of it between a brick's sides, a piece past one of its
/// ends, and two rings at once. Above the ring, over a block's width `w`,
/// the depth past the plane is `0.4·s` at height `s`.
///
/// Red where a wall is read at a point alone (`EdgeInFace`), where the
/// parted edge's image is not copied (`PcurveMint`) or its edge is drawn
/// afresh (`ResultInvalid`), and where the finish reads a straight edge's
/// spline wall by the point alone.
#[test]
fn a_waist_past_the_plane_of_its_ring_is_two_solids() {
    let waist = lofted(&WAIST, 1);
    // `∫ 0.4·s·2(1 + 0.4·s) ds` over a metre, each side of the ring.
    let whole = 2.0 * (0.4 + 0.32 / 3.0);
    for (what, x, y, z, want) in [
        ("a wide block", (1.0, 3.0), (-3.0, 3.0), (-1.0, 3.0), whole),
        ("one on -x", (-3.0, -1.0), (-3.0, 3.0), (-1.0, 3.0), whole),
        // Half a metre each way over a width of one: `0.2·s²`, twice.
        (
            "a brick inside the edge",
            (1.0, 3.0),
            (-0.5, 0.5),
            (0.5, 1.5),
            0.1,
        ),
        (
            "one as wide as it",
            (1.0, 3.0),
            (-1.0, 1.0),
            (-1.0, 3.0),
            0.8,
        ),
        // From `y = 1/4` to the wall at `1 + 0.4·s`.
        (
            "one past an end",
            (1.0, 3.0),
            (0.25, 3.0),
            (-1.0, 3.0),
            2.0 * (0.15 + 0.16 / 3.0),
        ),
    ] {
        let common = built(
            what,
            topo::intersect(&waist, &block(x, y, z), Tol::witness()),
        );
        holds(what, &common, 2, want);
        meshes(what, &common);
    }
}

/// **The same with the operands the other way round, and past two rings**:
/// three solids, the middle one between the rings.
#[test]
fn a_block_and_two_waists_part_alike_in_either_order() {
    let whole = 2.0 * (0.4 + 0.32 / 3.0);
    let far = block((1.0, 3.0), (-3.0, 3.0), (-1.0, 5.0));
    let what = "a block and a waist";
    let common = topo::intersect(&far, &lofted(&WAIST, 1), Tol::witness());
    let common = built(what, common);
    holds(what, &common, 2, whole);
    meshes(what, &common);
    let what = "five stations";
    let five = lofted(&[1.4, 1.0, 1.4, 1.0, 1.4], 1);
    let common = built(what, topo::intersect(&five, &far, Tol::witness()));
    holds(what, &common, 3, 2.0 * whole);
    meshes(what, &common);
}

/// **A block less a loft whose widest ring rests in its face from inside**
/// keeps the face whole, the ring's edge a slit of zero width in it: the
/// belly, which the material borders on both sides of the edge, a frustum
/// on its rim, whose cap is the edge's other face, and a wall that flares
/// to its rim at degree 2. The belly's edge parted off lies along the ring,
/// so along the boundary of the walls beside it, and is not asked whether
/// it lies in one. Red where it is (`EdgeInFace`, `SplineFace`).
///
/// The belly's rest meshes. The other two refuse typed, *not yet* meshed:
/// the slit's two edges are chorded apart
/// (`work/tesslane/a-ties-edges-are-chorded-alike-from-its-contact-records.md`).
/// Where one meshes, hold it closed as the belly's.
#[test]
fn a_block_less_a_loft_that_reaches_its_face() {
    let x = (-3.0, 1.4);
    let y = (-3.0, 3.0);
    // A frustum of half-widths 1 and 1.4, a metre high.
    let frustum = 4.0 * (1.0 + 0.4 + 0.16 / 3.0);
    let what = "the block less the belly";
    let rest = topo::subtract(
        &block(x, y, (-1.0, 3.0)),
        &lofted(&BELLY, 1),
        Tol::witness(),
    );
    let rest = built(what, rest);
    holds(what, &rest, 1, 4.4 * 24.0 - 2.0 * frustum);
    meshes(what, &rest);
    let what = "the block less the frustum";
    let rest = topo::subtract(
        &block(x, y, (-1.0, 3.0)),
        &lofted(&[1.0, 1.4], 1),
        Tol::witness(),
    );
    let rest = built(what, rest);
    holds(what, &rest, 1, 4.4 * 24.0 - frustum);
    let mesh = mesh::tessellate(&rest, 0.01, Tol::witness()).map(|_| ());
    assert!(
        matches!(mesh, Err(mesh::TessellateError::TrimLoopOrientation { .. })),
        "{what}: {mesh:?}"
    );
    let what = "the block less the flare";
    let rest = topo::subtract(
        &block(x, y, (-1.0, 4.0)),
        &lofted(&[1.0, 1.1, 1.4], 2),
        Tol::witness(),
    );
    let rest = built(what, rest);
    holds(what, &rest, 1, 4.4 * 30.0 - flare());
    let mesh = mesh::tessellate(&rest, 0.01, Tol::witness()).map(|_| ());
    assert!(
        matches!(mesh, Err(mesh::TessellateError::Triangulation { .. })),
        "{what}: {mesh:?}"
    );
}

/// The volume of the degree-2 loft of half-widths 1, 1.1 and 1.4 at
/// `z = 0, 1, 2`. Its sections sit at chord-length parameters 0, `p` and
/// 1, a corner's chords being `√1.02` and `√1.18`; its half-width
/// `1 + a·v + b·v²` and height `c·v + d·v²` pass through them, and the
/// volume is `∫ 4w² dz` over `v`.
fn flare() -> f64 {
    let (first, second) = (1.02_f64.sqrt(), 1.18_f64.sqrt());
    let p = first / (first + second);
    let b = (0.4 - 0.1 / p) / (1.0 - p);
    let d = (2.0 - 1.0 / p) / (1.0 - p);
    let (a, c) = (0.4 - b, 2.0 - d);
    let squared = [1.0, 2.0 * a, a * a + 2.0 * b, 2.0 * a * b, b * b];
    (1u32..)
        .map(f64::from)
        .zip(squared)
        .map(|(k, w)| 4.0 * w * (c / k + 2.0 * d / (k + 1.0)))
        .sum()
}

/// **A block that a loft was cut from takes another cut**, clear of the slit
/// the first left in its face, along its length's end, and across it: the slit's
/// two edges lie each in a face the other bounds, and the second operation
/// finds them there. Red where only an operation's own parted edges are known
/// for one line (`EdgeInFace`, `SplineFace`).
#[test]
fn a_block_a_loft_was_cut_from_is_cut_again() {
    let tol = Tol::witness();
    let far = (-3.0, 3.0);
    let what = "the block less the belly";
    let part = topo::subtract(
        &block((-3.0, 1.4), far, (-1.0, 4.0)),
        &lofted(&BELLY, 1),
        tol,
    );
    let part = built(what, part);
    let whole = 132.0 - 8.0 * (1.0 + 0.4 + 0.16 / 3.0);
    let through = (-2.0, 5.0);
    // The hole across the slit is 0.4 wide and 0.2 deep, less the two parts of
    // the belly past `x = 1.2`: `0.4·∫ (0.4·s − 0.2) ds` from the half metre.
    for (what, hole, want) in [
        (
            "drilled clear of the slit",
            block((-2.9, -2.5), (-2.9, -2.5), through),
            whole - 0.8,
        ),
        (
            "drilled across it",
            block((1.2, 1.5), (-0.2, 0.2), through),
            whole - 0.36,
        ),
        (
            "cut in half across it",
            block((-4.0, 4.0), (0.0, 4.0), through),
            whole / 2.0,
        ),
    ] {
        let again = built(what, topo::subtract(&part, &hole, tol));
        holds(what, &again, 1, want);
        meshes(what, &again);
    }
}

/// **A loft's corner on the middle of a block's edge is cut there**: the
/// waist less the square bore through its ring's corners, which is as wide as
/// the ring and leaves two solids touching along it, and a block less the belly
/// whose widest corner is on its edge.
#[test]
fn a_lofts_corner_on_the_middle_of_a_blocks_edge_is_cut() {
    let tol = Tol::witness();
    // Two spans of `∫ 4·(1 + 0.4·s)² ds`, the waist's volume and the belly's.
    let loft = 8.0 * (1.0 + 0.4 + 0.16 / 3.0);
    let what = "the waist less the bore";
    let bore = block((-1.0, 1.0), (-1.0, 1.0), (-1.0, 3.0));
    let rest = built(what, topo::subtract(&lofted(&WAIST, 1), &bore, tol));
    holds(what, &rest, 2, loft - 8.0);
    meshes(what, &rest);
    let what = "the block less the belly in its corner";
    let corner = block((-3.0, 1.4), (-3.0, 1.4), (-1.0, 3.0));
    let rest = built(what, topo::subtract(&corner, &lofted(&BELLY, 1), tol));
    holds(what, &rest, 1, 4.4 * 4.4 * 4.0 - loft);
    meshes(what, &rest);
}

/// **Two solids that touch along a loft's ring are cut again**: what lies past
/// the waist's ring, cut across the edge the two touch along, clear of it, and
/// through one of the two alone. The two edges' record names their run and not
/// their ends. Red where such a pair's ends are not read, but for the last.
#[test]
fn two_solids_that_touch_along_a_ring_are_cut_again() {
    let tol = Tol::witness();
    let what = "past the waist's ring";
    let past = block((1.0, 3.0), (-3.0, 3.0), (-1.0, 3.0));
    let part = built(what, topo::intersect(&lofted(&WAIST, 1), &past, tol));
    // `∫ 0.4·s·2(1 + 0.4·s) ds` over a height of `h` from the ring.
    let one = |h: f64| 0.4 * h * h + 0.32 * h * h * h / 3.0;
    for (what, keeps, solids, want) in [
        (
            "cut across the edge",
            block((0.0, 4.0), (-4.0, 0.3), (-2.0, 4.0)),
            2,
            2.0 * (0.2 * 1.3 + 0.16 / 3.0),
        ),
        (
            "cut above the ring",
            block((0.0, 4.0), (-4.0, 4.0), (-2.0, 1.5)),
            2,
            one(1.0) + one(0.5),
        ),
        (
            "cut below it",
            block((0.0, 4.0), (-4.0, 4.0), (-2.0, 0.5)),
            1,
            one(1.0) - one(0.5),
        ),
    ] {
        let again = built(what, topo::intersect(&part, &keeps, tol));
        holds(what, &again, solids, want);
        meshes(what, &again);
    }
}

/// **A block's face holding a part of a rim that a curved wall runs through**:
/// the degree-2 waist, half-width `1 + 0.4·(z − 1)²`, whose two walls meet its
/// rim at the block's face `x = 1.4`. The block holds the rim from its middle to
/// short of its corner and stands past the loft's end, and what is left of it is
/// two solids that touch along the rim.
#[test]
fn a_block_holding_a_part_of_a_curved_walls_rim() {
    let what = "the block less the degree-2 waist";
    let block = block((0.8, 1.4), (0.0, 0.9), (0.9, 3.0));
    let rest = built(
        what,
        topo::subtract(&block, &lofted(&WAIST, 2), Tol::witness()),
    );
    // `0.9 · (0.6 · 2.1 − ∫ (0.2 + 0.4·s²) ds)`, `s` from −0.1 to 1.
    holds(what, &rest, 2, 0.9 * (1.26 - 0.22 - 0.4 * 1.001 / 3.0));
    meshes(what, &rest);
}

/// **A wall that keeps to one side of the face refuses where its control
/// points beside the edge stand on both**
/// (`work/sectarms/a-wall-that-keeps-to-one-side-refuses-by-its-control-points.md`):
/// a loft whose side, an arc at each end section, bows out no further than
/// `x = 1.2` in the block's face at 1.4. At the smaller bow every point stands
/// inside, and the block less the loft builds.
///
/// *Not yet* built at the larger: hold it to a body when it is.
#[test]
fn a_wall_that_keeps_to_one_side_by_points_on_both_refuses() {
    let tol = Tol::witness();
    let section = |w: f64, bulge: f64| {
        let chain = [(-w, -w, 0.0), (w, -w, bulge), (w, w, 0.0), (-w, w, 0.0)];
        let chain = chain.map(|(x, y, k)| (Point2::new(x, y), k)).to_vec();
        vec![profile::test_support::bulge_loop(chain)]
    };
    let rest = |bulge: f64| {
        let sections = [section(1.0, -bulge), section(1.4, 0.0), section(1.0, bulge)];
        let heights = stacked_at(&[0.0, 1.0, 2.0]);
        let loft = sweep::loft_body::<f64>(&sections, &heights, &sweep::LoftMatch::InOrder, 1, tol);
        let loft = finished("the loft", loft.unwrap().body.into_body(), tol);
        topo::subtract(&block((-3.0, 1.4), (-3.0, 3.0), (-1.0, 3.0)), &loft, tol)
    };
    built("the block less the flatter loft", rest(0.1));
    let bowed = rest(0.2);
    assert!(
        matches!(
            bowed,
            Err(BooleanError::EdgeInFace {
                gap: topo::EdgeInFaceGap::SideTurns,
                ..
            })
        ),
        "{bowed:?}"
    );
}

/// **Two lofts whose walls turn along the edge they touch along are united
/// as two solids**: the second is the first turned half a turn about the
/// edge's middle, so the two edges run opposite ways, and the walls' normals
/// differ from one end of the edge to the other. No one direction parts the
/// sheets; they are told apart piece by piece along the edge. Red where a
/// spline wall's sheet is not read along it (`CoincidentWedgesOverlapUndecided`).
#[test]
fn two_lofts_whose_walls_turn_along_the_edge_they_share_are_united() {
    let sections = [
        [(-1.0, -1.0), (0.5, -1.0), (0.8, 1.0), (-1.0, 1.0)],
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)],
        [(-1.0, -1.0), (0.8, -1.0), (0.5, 1.0), (-1.0, 1.0)],
    ];
    let one = lofted_through(&sections, 1);
    let turned = sections.map(|s| s.map(|(x, y)| (2.0 - x, -y)));
    let other = lofted_through(&turned, 1);
    for (what, a, b) in [
        ("one and the other", &one, &other),
        ("the other and one", &other, &one),
    ] {
        let both = built(what, topo::union(a, b, Tol::witness()));
        // Each section's area is linear in the height: 3.3, 4, 3.3.
        holds(what, &both, 2, 2.0 * 7.3);
        meshes(what, &both);
    }
}

/// The block from `side` back, less `loft`, and the two united again in either
/// order: the block whole, with a closed mesh.
fn given_back(what: &str, side: f64, loft: &AtRestBody<f64>) -> [AtRestBody<f64>; 2] {
    let tol = Tol::witness();
    let block = block((-3.0, side), (-3.0, 3.0), (-1.0, 4.0));
    let hollow = built(what, topo::subtract(&block, loft, tol));
    let orders = [("", &hollow, loft), (", the loft first", loft, &hollow)];
    let [whole, _] = orders.map(|(order, a, b)| {
        let what = format!("{what}{order}");
        let whole = built(&what, topo::union(a, b, tol));
        holds(&what, &whole, 1, (3.0 + side) * 6.0 * 5.0);
        assert_eq!(whole.faces().count(), 6, "{what}");
        meshes(&what, &whole);
        whole
    });
    [hollow, whole]
}

/// **A block a loft was cut from takes the loft back**, where the loft's
/// widest edge lies in the block's side between flat walls, and is cut again
/// as it was. Red where a wall's normal is not read at the edge's image.
#[test]
fn a_block_a_loft_was_cut_from_takes_it_back() {
    for (what, widths) in [("the frustum", &[1.0, 1.4][..]), ("the belly", &BELLY)] {
        let loft = lofted(widths, 1);
        let [hollow, whole] = given_back(what, 1.4, &loft);
        let again = built(what, topo::subtract(&whole, &loft, Tol::witness()));
        let count = |b: &AtRestBody<f64>| (b.faces().count(), b.edges().count());
        assert_eq!(count(&again), count(&hollow), "{what}, cut again");
    }
}

/// The same between curved walls: a flare at its rim, and the degree-2 waist,
/// which reaches the side at either end.
#[test]
fn a_block_takes_a_curved_loft_back() {
    given_back("the flare", 1.4, &lofted(&[1.0, 1.1, 1.4], 2));
    given_back("the waist", 1.4, &lofted(&WAIST, 2));
}

/// The same where the walls turn along the edge, so that the gap between
/// them opens and narrows from one of its ends to the other.
#[test]
fn a_block_takes_a_loft_back_whose_walls_turn_along_the_edge() {
    let turning = [
        [(-1.0, -1.0), (0.5, -1.0), (0.8, 1.0), (-1.0, 1.0)],
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)],
        [(-1.0, -1.0), (0.8, -1.0), (0.5, 1.0), (-1.0, 1.0)],
    ];
    given_back("the turning loft", 1.0, &lofted_through(&turning, 1));
}
