//! **A slot is as narrow as it likes: its two walls go in away from each
//! other**, so a grooved part shells where its material holds two walls,
//! and refuses where that does not. Every volume is counted on a grid of
//! the part's own planes, or is a closed form
//! ([`sweep::test_support::cut_block`], [`sweep::test_support::drawn_in`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::{Affine3, Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use sweep::test_support::crossed_run::{BIG, REACH, rod_of_arcs, tee_volume};
use sweep::test_support::cut_block::{CutBlock, Ranges};
use sweep::test_support::drawn_in::{SLOTTED_BAR_LENGTH, prism_walls, slotted_bar};
use sweep::test_support::{corners, cylinder_of_arcs_at, finished, prism, revolved_about_y_at};
use test_utils::fuzz::{Rng, effort, replay, scaled, start};
use topo::{AtRestBody, Body, FaceKey, FinishedBody, Isometry, ReplaceFaceError, ShellError};

test_utils::gated_to!["crates/topo/src/shell.rs"];

const MM: f64 = 1e-3;
const BLOCK: Ranges = [(0.0, 60.0 * MM), (0.0, 40.0 * MM), (0.0, 30.0 * MM)];
const PI: f64 = core::f64::consts::PI;

fn mm(of: Ranges) -> Ranges {
    of.map(|(lo, hi)| (lo * MM, hi * MM))
}

fn block_less(cuts: &[Ranges]) -> CutBlock {
    CutBlock {
        block: BLOCK,
        cuts: cuts.iter().copied().map(mm).collect(),
    }
}

/// A groove `width` across the top at `x`, in millimetres, 20 deep.
fn groove(x: f64, width: f64) -> Ranges {
    [(x, x + width), (-1.0, 41.0), (10.0, 31.0)]
}

fn shell(
    body: &AtRestBody<f64>,
    t: f64,
    open: &[FaceKey],
) -> Result<AtRestBody<f64>, ShellError<f64>> {
    crate::common::shell_flat(body, t, open, Tol::witness(), geom_core::WorkAllowance::ONE)
        .map(|s| s.body)
}

/// `body`, shelled, has the volume `want` and passes tier 3.
fn holds(label: &str, body: &AtRestBody<f64>, want: f64) {
    let tol = Tol::witness();
    assert_eq!(topo::validate_geometric(body, tol), Ok(()), "{label}");
    let got = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the walls are measured")
        .enclosure;
    // The corners are placed to the tolerance, over the walls' area.
    let slack = got.volume_pad + tol.eps() * 0.1 + 1e-15;
    assert!(
        (got.volume - want).abs() <= slack,
        "{label}: volume {} (pad {}), want {want}",
        got.volume,
        got.volume_pad
    );
}

fn shells(label: &str, body: &AtRestBody<f64>, t: f64, want: f64) {
    let out = shell(body, t, &[]).unwrap_or_else(|e| panic!("{label}: shells, got {e}"));
    holds(label, &out, want);
}

/// **A groove, a closed slot and a void inside the block shell however
/// narrow they are**.
#[test]
fn a_block_shells_across_a_slot_of_any_width() {
    let tol = Tol::witness();
    for width in [4.0, 3.0, 0.5] {
        for (kind, cut) in [
            ("groove", groove(28.0, width)),
            ("slot", [(28.0, 28.0 + width), (10.0, 30.0), (10.0, 31.0)]),
            (
                "through",
                [(28.0, 28.0 + width), (10.0, 30.0), (-1.0, 31.0)],
            ),
            ("void", [(28.0, 28.0 + width), (10.0, 30.0), (10.0, 20.0)]),
        ] {
            let part = block_less(&[cut]);
            let body = part.body(tol);
            let t = 2.0 * MM;
            let label = format!("{kind} {width} mm wide");
            shells(&label, &body, t, part.walls(t));
        }
    }
}

/// The gap and the need of a refusal for walls too near.
fn too_near(label: &str, body: &AtRestBody<f64>, t: f64) -> (f64, f64) {
    let refused = shell(body, t, &[]).expect_err(label);
    let ShellError::WallClearance { gap, needed, .. } = refused else {
        panic!("{label}: got {refused}");
    };
    let said = refused.to_string();
    assert!(said.contains("of material"), "{label}: {said}");
    (gap, needed)
}

/// **Material thinner than two walls still refuses, and is the pair that is
/// named**: a slot's side beside the block's, two slots a rib apart, and a
/// slot's floor over the block's foot, each with a narrower slot's air in
/// the same part.
#[test]
fn a_thin_wall_beside_a_slot_refuses_for_the_wall() {
    let tol = Tol::witness();
    for (kind, cuts) in [
        ("side", vec![groove(3.0, 1.0)]),
        ("rib", vec![groove(20.0, 1.0), groove(24.0, 1.0)]),
        (
            "floor",
            vec![[(28.0, 29.0), (-1.0, 41.0), (3.0, 31.0)], groove(40.0, 1.0)],
        ),
    ] {
        let part = block_less(&cuts);
        let body = part.body(tol);
        assert!(!part.has_room(2.0 * MM), "{kind}");
        let (gap, needed) = too_near(kind, &body, 2.0 * MM);
        assert!(
            (gap - 3.0 * MM).abs() < 1e-9 + 10.0 * tol.eps(),
            "{kind}: {gap}"
        );
        assert!((needed - 4.0 * MM).abs() < 1e-12, "{kind}: {needed}");
        shells(kind, &body, 1.4 * MM, part.walls(1.4 * MM));
    }
}

/// **A thin wall is refused as one before any face moves**: a disc too thin
/// for two walls, whose round wall the thickness would use up as well.
#[test]
fn a_thin_disc_refuses_for_its_thickness() {
    let tol = Tol::witness();
    let disc = cylinder_of_arcs_at(2, 0.1, Point2::new(0.0, 0.0), 0.0, 0.2, tol);
    let (gap, needed) = too_near("a disc", &finished("the disc", disc, tol), 0.15);
    assert!((gap - 0.2).abs() < 1e-12 + 10.0 * tol.eps(), "{gap}");
    assert!((needed - 0.3).abs() < 1e-12, "{needed}");
}

/// **A slot whose sides lean a little toward each other or apart shells as
/// an upright one**, and so does one that closes to a hair at its floor.
#[test]
fn a_slot_whose_sides_lean_shells() {
    for (mouth, floor) in [
        (1.0, 1.0 + 1e-7),
        (1.0, 1.001),
        (1.0, 0.9),
        (0.9, 1.0),
        (3.0, 2.0),
        (1.0, 0.1),
    ] {
        for t in [2.0 * MM, 4.0 * MM] {
            let label = format!("mouth {mouth}, floor {floor}, wall {t}");
            prism_shells(&label, &slotted_bar(mouth, floor), SLOTTED_BAR_LENGTH, t);
        }
    }
}

/// The prism over `outline`, `h` high, shells by `t` to its closed form.
fn prism_shells(label: &str, outline: &[(f64, f64)], h: f64, t: f64) {
    let tol = Tol::witness();
    let body = finished(label, prism(corners(outline), h, tol), tol);
    shells(label, &body, t, prism_walls(outline, h, t));
}

/// **One way round is enough**: a side that ends at a ledge leans so that its
/// plane, run on, crosses the upright side below the ledge. The upright side
/// is not outside the leaning one's plane, and the leaning one is outside the
/// upright one's. Mirrored, the two are met in the other order.
#[test]
fn an_undercut_slot_shells_whichever_side_leans() {
    let outline = [
        (-20.0, 0.0),
        (30.0, 0.0),
        (30.0, 30.0),
        (0.21, 30.0),
        (0.01, 20.0),
        (8.0, 20.0),
        (8.0, 5.0),
        (0.0, 5.0),
        (0.0, 30.0),
        (-20.0, 30.0),
    ]
    .map(|(x, z)| (x / 10.0, z / 10.0));
    for (label, outline) in [
        ("undercut", outline),
        ("its mirror image", mirrored(outline)),
    ] {
        prism_shells(label, &outline, 1.0, 0.2);
    }
}

/// `outline` with `x` turned about, still running counterclockwise.
fn mirrored<const N: usize>(mut outline: [(f64, f64); N]) -> [(f64, f64); N] {
    outline.reverse();
    outline.map(|(x, y)| (-x, y))
}

/// **A face is outside a plane only where all of it is**: a void's floor leans
/// through the level of the block's shallow foot, inside it at one end and
/// outside it at the other, where the block runs deeper.
#[test]
fn a_wall_that_leans_through_the_level_of_another_is_material() {
    let tol = Tol::witness();
    let slab = |outline: &[(f64, f64)], h| prism(corners(outline), h, tol);
    let block = [
        (-1.0, 0.0),
        (1.0, 0.0),
        (1.0, -1.0),
        (4.0, -1.0),
        (4.0, 2.0),
        (-1.0, 2.0),
    ];
    // Between these, wherever along the floor its plane is placed, that place
    // is outside the foot's plane in one of them.
    for [near, far] in [[(0.2, 0.03), (1.8, -0.02)], [(0.8, 0.02), (2.6, -0.06)]] {
        let void = [near, far, (far.0, 0.8), (near.0, 0.8)];
        for (label, block, void) in [
            ("a leaning floor", block, void),
            ("its mirror image", mirrored(block), mirrored(void)),
        ] {
            let void = moved(&slab(&void, 0.6), Vec3::new(0.0, 0.0, 0.7));
            let body = less(&finished("the block", slab(&block, 2.0), tol), void);
            too_near(&format!("{label}, {near:?} to {far:?}"), &body, 0.25);
        }
    }
}

fn moved(body: &Body<f64>, by: Vec3<f64>) -> Body<f64> {
    let by = RigidMotion::translation(by).expect("a move");
    topo::transform_rigid(body, &by).expect("a moved body")
}

/// `from` less `tool`, finished.
fn less(from: &AtRestBody<f64>, tool: Body<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let out = topo::subtract(from, &finished("the tool", tool, tol), tol).expect("the cut builds");
    let left = out.body().expect("a part is left");
    finished("the part", Body::clone(&left.body), tol)
}

/// A rod of radius 1 and height 2 with a flat round void of radius `r` and
/// height `high` in its middle.
fn rod_around_a_coin(r: f64, high: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let disc = |r, z, h| cylinder_of_arcs_at(2, r, Point2::new(0.0, 0.0), z, h, tol);
    let rod = finished("the rod", disc(1.0, -1.0, 2.0), tol);
    less(&rod, disc(r, -high / 2.0, high))
}

/// The volume of its walls, each `t` thick.
fn coin_walls(r: f64, high: f64, t: f64) -> f64 {
    let hollow = 2.0 * (1.0 - t).powi(3) - (r + t).powi(2) * (high + 2.0 * t);
    PI * (2.0 - r * r * high - hollow)
}

/// **Round walls beside the air shell too, where they have room**: a flat
/// round void in a rod, a groove between two coaxial walls, and a block
/// with a groove and a drilled hole.
#[test]
fn round_walls_beside_a_slot_shell() {
    let tol = Tol::witness();
    let t: f64 = 0.15;
    let (r, high): (f64, f64) = (0.6, 0.1);
    let hollow = 2.0 * (1.0 - t).powi(3) - (r + t).powi(2) * (high + 2.0 * t);
    let part = 2.0 - r * r * high;
    let label = "a coin in a rod";
    shells(label, &rod_around_a_coin(r, high), t, PI * (part - hollow));

    let (a, b): (f64, f64) = (1.5, 1.55);
    let ring = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (b, 3.0),
        (b, 1.0),
        (a, 1.0),
        (a, 3.0),
        (0.0, 3.0),
    ];
    let turned = revolved_about_y_at::<f64>(corners(&ring), sweep::Revolution::Full, tol);
    let part = 27.0 - (b * b - a * a) * 2.0;
    let hollow = (3.0 - t).powi(2) * (3.0 - 2.0 * t) - ((b + t).powi(2) - (a - t).powi(2)) * 2.0;
    let body = finished("the turned part", turned, tol);
    shells("a groove round an axis", &body, t, PI * (part - hollow));

    let grooved = block_less(&[groove(24.0, 3.0)]);
    let (r, t) = (5.0 * MM, 2.0 * MM);
    let hole = cylinder_of_arcs_at(
        2,
        r,
        Point2::new(45.0 * MM, 20.0 * MM),
        -5.0 * MM,
        40.0 * MM,
        tol,
    );
    let skin = PI * ((r + t).powi(2) * 26.0 * MM - r * r * 30.0 * MM);
    let body = less(&grooved.body(tol), hole);
    shells("a drilled block", &body, t, grooved.walls(t) + skin);
}

/// **A round wall that runs through another refuses though the flat faces
/// beside it part**: the void's two ends have air between them, and its rim
/// is nearer the rod's wall than two walls. No flat pair says so, and the
/// cavity is asked.
#[test]
fn a_round_wall_too_near_refuses_beside_a_slot() {
    for high in [0.1, 0.29] {
        let refused = shell(&rod_around_a_coin(0.9, high), 0.15, &[]).expect_err("no room");
        assert!(
            matches!(refused, ShellError::CavityCrosses { .. }),
            "{high}: {refused}"
        );
    }
}

/// **Every solid of a body with a narrow slot is asked**, whichever of them
/// holds it: a rod round a sound flat void, and beside it one whose void is
/// higher than two walls, with a rim that runs through the wall round it.
#[test]
fn a_second_solids_round_wall_too_near_refuses_beside_the_firsts_slot() {
    let tol = Tol::witness();
    let t: f64 = 0.15;
    let beside_a_slot = |r, high| {
        let mut two = Body::clone(&rod_around_a_coin(0.6, 0.1));
        let other = moved(&rod_around_a_coin(r, high), Vec3::new(5.0, 0.0, 0.0));
        topo::graft_disjoint(&mut two, &other).expect("two solids");
        finished("two rods", two, tol)
    };
    let refused = shell(&beside_a_slot(0.9, 0.35), t, &[]).expect_err("no room");
    assert!(
        matches!(refused, ShellError::CavityCrosses { .. }),
        "{refused}"
    );
    let want = coin_walls(0.6, 0.1, t) + coin_walls(0.6, 0.35, t);
    shells("two rods with room", &beside_a_slot(0.6, 0.35), t, want);
}

/// The rod of [`BIG`] about `z` with its two seams 40.1° from the axis of a
/// 6 mm hole along `x`, and beside it a block with a narrow groove. A wall of
/// 1 mm moves the seams into the hole (`shell_pipe_tee`), which cuts each in
/// two and parts the round wall anew.
fn drilled_rod_beside_a_slot(void: Option<Ranges>) -> (AtRestBody<f64>, CutBlock) {
    let tol = Tol::witness();
    let rod = finished(
        "the rod",
        rod_of_arcs(BIG, (-REACH, REACH), 2, 40.1, tol),
        tol,
    );
    let along_x = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), PI / 2.0);
    let along_x = geom_core::test_support::rigid(&along_x, tol);
    let hole = rod_of_arcs(6.0 * MM, (-REACH, REACH), 2, 0.0, tol);
    let hole = topo::transform_rigid(&hole, &along_x).expect("a turned body");
    let mut part = less(&rod, hole);
    if let Some([x, y, z]) = void {
        part = less(&part, sweep::test_support::brick(x, y, z, tol));
    }
    let slotted = block_less(&[groove(28.0, 1.0)]);
    let mut two = Body::clone(&part);
    let other = moved(&slotted.body(tol), Vec3::new(5.0 * REACH, 0.0, 0.0));
    topo::graft_disjoint(&mut two, &other).expect("two solids");
    (finished("the rod and the block", two, tol), slotted)
}

/// **A round wall that the inset parts anew is asked as it stands on the
/// cavity**: its volume is the drawing's. Red where the faces asked are those
/// of the part, one of which is gone from the cavity.
#[test]
fn a_drilled_rod_whose_seam_moves_into_its_hole_shells_beside_a_slot() {
    let t = 1.0 * MM;
    let (body, slotted) = drilled_rod_beside_a_slot(None);
    let rod = |inset: f64| tee_volume(BIG - inset, REACH - inset, 6.0 * MM + inset, 0.0, 0.0, 2.0);
    let want = rod(0.0) - rod(t) + slotted.walls(t);
    shells("a drilled rod beside a slot", &body, t, want);
}

/// **A crossing in a face that the move made is found**: the void on one side
/// of the rod grows through the half of the round wall that keeps its key, and
/// the void on the other through the half that is new. Red where only the
/// part's faces that are still there are asked, which shells the second. A
/// lower void there has room.
#[test]
fn a_void_that_grows_through_a_new_face_refuses() {
    let at = |side: f64, reach: f64| {
        let (a, b) = (5.0 * MM * side, reach * MM * side);
        let void = [(-MM, MM), (a.min(b), a.max(b)), (12.0 * MM, 16.0 * MM)];
        shell(&drilled_rod_beside_a_slot(Some(void)).0, 1.0 * MM, &[])
    };
    for side in [1.0, -1.0] {
        let refused = at(side, 8.2).expect_err("no room");
        assert!(
            matches!(refused, ShellError::CavityCrosses { .. }),
            "{side}: {refused}"
        );
    }
    assert!(at(-1.0, 7.4).is_ok(), "a void with room");
}

/// **A part with an opened face shells across its slot too**, the opened
/// face being the one that the slot opens in.
#[test]
fn a_grooved_block_opens_at_its_foot() {
    let tol = Tol::witness();
    let part = block_less(&[groove(28.0, 1.0)]);
    let body = part.body(tol);
    let foot = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame })
                if frame.axis().z.abs() > 0.9 && frame.origin().z.abs() < 1e-9)
        })
        .expect("the foot");
    let t = 2.0 * MM;
    let out = shell(&body, t, &[foot]).expect("the block opens");
    // The hollow runs on down to the foot.
    let under = 56.0 * 36.0 * 2.0 * MM.powi(3);
    holds("open at its foot", &out, part.walls(t) - under);
}

/// Four cuts that take `by` off the four sides of a block of `size` by
/// `size`, from under its foot up to `h`: a flange is left round its top.
fn undercut(size: f64, by: f64, h: f64) -> [Ranges; 4] {
    let (all, up) = ((-1.0, size + 1.0), (-1.0, h));
    let (near, far) = ((-1.0, by), (size - by, size + 1.0));
    [
        [near, all, up],
        [far, all, up],
        [all, near, up],
        [all, far, up],
    ]
}

/// A cup 6 wide and 3 high with a pocket 2 wide down to 1.0, cut back by
/// `by` all round up to `h`.
fn flanged_cup(by: f64, h: f64) -> CutBlock {
    let pocket = [(2.0, 4.0), (2.0, 4.0), (1.0, 4.0)];
    CutBlock {
        block: [(0.0, 6.0), (0.0, 6.0), (0.0, 3.0)],
        cuts: undercut(6.0, by, h).into_iter().chain([pocket]).collect(),
    }
}

/// `body` turned about a line that is square to none of its edges.
fn turned(body: &AtRestBody<f64>, angle: f64) -> AtRestBody<f64> {
    let axis = UnitVec3::along(Vec3::new(1.0, 2.0, 3.0));
    let turn = RigidMotion::rotation(axis, angle).expect("a turn");
    let turned = FinishedBody::moved_by(body, &Isometry::Proper(turn), Tol::witness());
    turned.expect("a turned body is a body")
}

/// **A pocket's floor beside the foot of a flange round it is no thin wall**,
/// whichever of the two is higher: their boxes face each other and the faces
/// do not. Where the pocket is as wide as the foot of the part the two faces
/// touch as seen from above, and what stands between them is the neck.
#[test]
fn a_pockets_floor_beside_a_flanges_foot_shells() {
    let tol = Tol::witness();
    for h in [1.01, 1.0, 0.99, 0.7] {
        for t in [0.2, 0.45] {
            let part = flanged_cup(1.0, h);
            assert!(part.has_room(t), "FIXTURE: {h}, {t}");
            let body = part.body(tol);
            let label = format!("the foot at {h}, by {t}");
            shells(&label, &body, t, part.walls(t));
            shells(&label, &turned(&body, 0.7), t, part.walls(t));
        }
    }
    let part = flanged_cup(2.0, 0.5);
    shells("a neck of 0.5", &part.body(tol), 0.2, part.walls(0.2));
    // The floor and the foot are 0.3 apart. The pocket's sides and the foot's
    // stand in one plane and meet once moved too, and are not the ones named.
    let part = flanged_cup(2.0, 0.7);
    assert!(!part.has_room(0.2), "FIXTURE");
    let (gap, needed) = too_near("a neck of 0.3", &part.body(tol), 0.2);
    let slack = 1e-12 + 10.0 * tol.eps();
    assert!((gap - 0.3).abs() < slack, "{gap}");
    assert!((needed - 0.4).abs() < 1e-12, "{needed}");
}

/// **The same cup turned round an axis shells**, its flat faces rings and
/// discs, and its round walls are asked whether they cross.
#[test]
fn a_round_pocket_beside_a_flanges_foot_shells() {
    let tol = Tol::witness();
    let t: f64 = 0.2;
    for h in [1.01, 1.0, 0.99] {
        let outline = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, h),
            (3.0, h),
            (3.0, 3.0),
            (1.0, 3.0),
            (1.0, 1.0),
            (0.0, 1.0),
        ];
        let turned = revolved_about_y_at::<f64>(corners(&outline), sweep::Revolution::Full, tol);
        let body = finished("the turned cup", turned, tol);
        let part = 4.0 * h + 9.0 * (3.0 - h) - 2.0;
        let (foot, top, floor) = (h + t, 3.0 - t, 1.0 - t);
        let hollow = (2.0 - t).powi(2) * (foot - t) + (3.0 - t).powi(2) * (top - foot)
            - (1.0 + t).powi(2) * (top - floor);
        shells(&format!("the foot at {h}"), &body, t, PI * (part - hollow));
    }
}

/// **Two faces of one plane whose walls meet are told so**, and not that
/// they stand 0 m apart: a round pocket's floor level with the foot of the
/// flange, 0.1 in from it.
#[test]
fn a_floor_level_with_a_foot_too_near_it_refuses_as_level() {
    let tol = Tol::witness();
    let outline = [
        (0.0, 0.0),
        (1.1, 0.0),
        (1.1, 1.0),
        (3.0, 1.0),
        (3.0, 3.0),
        (1.0, 3.0),
        (1.0, 1.0),
        (0.0, 1.0),
    ];
    let turned = revolved_about_y_at::<f64>(corners(&outline), sweep::Revolution::Full, tol);
    let body = finished("the turned cup", turned, tol);
    let refused = shell(&body, 0.2, &[]).expect_err("the walls meet");
    let ShellError::WallsLevel { needed, .. } = refused else {
        panic!("{refused}");
    };
    assert!((needed - 0.4).abs() < 1e-12, "{needed}");
    let said = refused.to_string();
    assert!(said.contains("lie in one plane"), "{said}");
}

/// **Two slots corner to corner refuse where their walls run into each other**:
/// 2.2 mm apart in x and 1.0 in y, so by a wall of more than 1.1 each. No two of
/// their sides lie over each other. The outline of the block's top crosses
/// itself, and the refusal names the thin wall and not the edges there.
#[test]
fn two_slots_corner_to_corner_refuse_a_wall_that_joins_theirs() {
    let part = block_less(&[
        [(23.1, 25.0), (21.0, 41.0), (-1.0, 31.0)],
        [(27.2, 27.5), (12.8, 20.0), (15.0, 31.0)],
    ]);
    let body = part.body(Tol::witness());
    for t in [0.4, 0.6, 1.0] {
        assert!(part.has_room(t * MM), "FIXTURE: {t}");
        shells(&format!("by {t}"), &body, t * MM, part.walls(t * MM));
    }
    let t = 1.3 * MM;
    assert!(!part.has_room(t), "FIXTURE");
    let (gap, needed) = too_near("the walls join", &body, t);
    let slack = 1e-12 + 10.0 * Tol::witness().eps();
    assert!(
        [1.0, 2.2].iter().any(|g| (gap - g * MM).abs() < slack),
        "{gap}"
    );
    assert!((needed - 2.6 * MM).abs() < 1e-12, "{needed}");
}

/// **Beside a floor and a foot that part by their faces every solid with a
/// round wall is asked too**: the cup, and by it a rod whose void is higher
/// than two walls, with a rim that has room or runs through the wall round it.
#[test]
fn a_round_wall_too_near_refuses_beside_a_flanges_foot() {
    let tol = Tol::witness();
    let t: f64 = 0.15;
    let cup = flanged_cup(1.0, 0.99);
    let beside_a_cup = |r| {
        let mut two = Body::clone(&cup.body(tol));
        let other = moved(&rod_around_a_coin(r, 0.35), Vec3::new(10.0, 0.0, 0.0));
        topo::graft_disjoint(&mut two, &other).expect("two solids");
        finished("a cup and a rod", two, tol)
    };
    let refused = shell(&beside_a_cup(0.9), t, &[]).expect_err("no room");
    assert!(
        matches!(refused, ShellError::CavityCrosses { .. }),
        "{refused}"
    );
    let want = cup.walls(t) + coin_walls(0.6, 0.35, t);
    shells("a cup and a rod with room", &beside_a_cup(0.6), t, want);
}

/// The refusal of a round wall that runs through another.
fn crosses(label: &str, body: &AtRestBody<f64>, t: f64) {
    let refused = shell(body, t, &[]).expect_err(label);
    assert!(
        matches!(refused, ShellError::CavityCrosses { .. }),
        "{label}: {refused}"
    );
}

/// **Two level faces side by side have the round walls beside them asked**:
/// the turned cup again, its foot a little under the floor, with a round void
/// in its stem whose rim comes within `rib` of the stem's wall.
#[test]
fn a_void_beside_a_flanged_cup_is_asked() {
    let tol = Tol::witness();
    let t: f64 = 0.1;
    let outline = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.99),
        (3.0, 1.99),
        (3.0, 3.0),
        (1.0, 3.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let turned = |outline: &[(f64, f64)]| {
        revolved_about_y_at::<f64>(corners(outline), sweep::Revolution::Full, tol)
    };
    let with_a_rib = |rib: f64| {
        let r = 2.0 - rib;
        let coin = [(0.0, 0.5), (r, 0.5), (r, 1.2), (0.0, 1.2)];
        less(&finished("the cup", turned(&outline), tol), turned(&coin))
    };
    for rib in [0.1, 0.15] {
        crosses(&format!("a rib of {rib}"), &with_a_rib(rib), t);
    }
    let r: f64 = 1.7;
    let part = 4.0 * 1.99 + 9.0 * 1.01 - 1.0 - r * r * 0.7;
    let hollow = (2.0 - t).powi(2) * 1.99 + (3.0 - t).powi(2) * (1.01 - 2.0 * t)
        - (1.0 + t).powi(2)
        - (r + t).powi(2) * (0.7 + 2.0 * t);
    shells("a rib of 0.3", &with_a_rib(0.3), t, PI * (part - hollow));
}

/// **So they are where the two faces' boxes part once moved**: a drum with
/// two arms out of its wall, 0.1 apart, the second one's foot over the first
/// one's top or under it, and a round void 0.1 from the drum's wall.
#[test]
fn a_void_beside_two_arms_of_a_drum_is_asked() {
    let tol = Tol::witness();
    let united = |body: &AtRestBody<f64>, tool| {
        let tool = finished("an arm", tool, tol);
        let out = topo::union(body, &tool, tol).expect("the arm joins");
        let whole = out.body().expect("a part");
        finished("the part", Body::clone(&whole.body), tol)
    };
    let arm = |x, z| sweep::test_support::brick::<f64>(x, (0.0, 1.5), z, tol);
    let drum = cylinder_of_arcs_at(3, 4.0, Point2::new(1.0, 5.0), -1.0, 4.0, tol);
    let one = united(
        &finished("the drum", drum, tol),
        arm((0.0, 1.0), (0.0, 1.0)),
    );
    for foot in [1.1, 0.9] {
        let two = united(&one, arm((1.1, 2.1), (foot, 2.0)));
        let coin = cylinder_of_arcs_at(2, 2.9, Point2::new(1.0, 6.0), 1.35, 0.3, tol);
        crosses(
            &format!("the second foot at {foot}"),
            &less(&two, coin),
            0.1,
        );
    }
}

/// A block with one to four cuts, each a groove, a slot or a void, of
/// widths from a fraction of a wall to several.
fn cut_block(rng: &mut Rng) -> CutBlock {
    let size = BLOCK.map(|(_, hi)| hi / MM);
    let mut cuts = (0..1 + rng.below(4))
        .map(|_| {
            let across = rng.below(3);
            let mut cut = [(0.0, 0.0); 3];
            for axis in 0..3 {
                let whole = size[axis];
                cut[axis] = if axis == across {
                    let width = rng.log_uniform(0.2, 8.0);
                    let at = rng.range(1.0, whole - width - 1.0);
                    (at, at + width)
                } else {
                    let (lo, hi) = (rng.range(1.0, 0.6 * whole), rng.range(0.1, 0.9));
                    let hi = lo + hi * (whole - lo);
                    match rng.below(4) {
                        0 => (-1.0, whole + 1.0),
                        1 => (lo, whole + 1.0),
                        2 => (-1.0, hi),
                        _ => (lo, hi),
                    }
                };
            }
            cut
        })
        .collect::<Vec<_>>();
    // One in two is cut back all round its foot, to about where a cut ends:
    // the ring that is left faces that cut's floor by their boxes alone.
    if rng.below(2) == 0 {
        let by = rng.range(1.0, 8.0);
        let near = cuts[rng.below(cuts.len())][2].0;
        let h = if near > 0.0 { near } else { 15.0 };
        let h = h + [0.0, rng.range(-3.0, 3.0)][rng.below(2)];
        let [x, y, _] = size;
        let ((wide, deep), up) = (((-1.0, x + 1.0), (-1.0, y + 1.0)), (-1.0, h.max(1.0)));
        cuts.extend([
            [(-1.0, by), deep, up],
            [(x - by, x + 1.0), deep, up],
            [wide, (-1.0, by), up],
            [wide, (y - by, y + 1.0), up],
        ]);
    }
    block_less(&cuts)
}

/// **A cut block shells where it has room for two walls, to its volume, and
/// only there**, square to the axes or turned off them. Its faces often stand
/// level with each other, which those of `shell_flat_parts` do not; that sweep
/// has leaning walls and opened faces, and judges each by its polygons.
///
/// Two refusals are no word on the walls, and are excused by name. Two level
/// faces on one surface that look opposite ways are no shape the shell moves
/// (`work/shell/shell-refuses-a-finished-body-wearing-one-chart-both-ways.md`),
/// and a corner of four planes would split
/// (`work/shell/a-corner-of-four-flat-faces-whose-moved-planes-part-refuses-a-shell.md`).
/// Any other is judged but where the room is within the band of running out:
/// there a gap that is not decided wide enough refuses.
#[test]
fn cut_blocks_shell_to_the_grids_volume() {
    let mut rng = start("a_slots_air_is_no_wall");
    let tol = Tol::witness();
    // Two walls together are short of a decided gap by less than the band.
    let in_band = Band::linear(tol).expect("a band").escalate() / 2.0;
    let wanted = scaled(12);
    let (mut served, mut parts, mut unbuilt) = (0, 0, 0);
    let mut refused: BTreeMap<&str, usize> = BTreeMap::new();
    while served < wanted {
        parts += 1;
        assert!(parts <= 40 * wanted, "{served} served; {}", replay());
        let part = cut_block(&mut rng);
        let Ok(body) = std::panic::catch_unwind(|| part.body(tol)) else {
            unbuilt += 1;
            continue;
        };
        let body = if rng.below(2) == 0 {
            turned(&body, rng.range(0.1, 3.0))
        } else {
            body
        };
        for _ in 0..3 {
            let t = rng.log_uniform(0.3, 5.0) * MM;
            let label = format!("{part:?} by {t}; {}", replay());
            let room = part.has_room(t);
            match shell(&body, t, &[]) {
                Ok(out) => {
                    served += 1;
                    assert!(room, "{label}: served where a wall is too thin");
                    holds(&label, &out, part.walls(t));
                }
                Err(e) => {
                    let (kind, excused) = match &e {
                        ShellError::ChartSenseMixed { .. } => ("one surface both ways", true),
                        ShellError::Escalated { .. } => ("in band", false),
                        ShellError::Face { error, .. } => match &**error {
                            ReplaceFaceError::TogetherCorner { planes: 4.., .. } => {
                                ("a corner splits", true)
                            }
                            ReplaceFaceError::Escalated { .. } => ("in band", false),
                            ReplaceFaceError::MovedEdgesMeet { .. } => ("edges meet", false),
                            _ => ("a face", false),
                        },
                        ShellError::WallClearance { .. } => ("walls too near", false),
                        _ => ("another", false),
                    };
                    let judged = room && part.has_room(t + in_band);
                    assert!(!judged || excused, "{label}: refused with room: {e:?}");
                    *refused.entry(kind).or_default() += 1;
                }
            }
        }
    }
    println!(
        "[fuzz] a_slots_air_is_no_wall: {served} served of {parts} parts at effort {}, {unbuilt} \
         unbuilt, refused {refused:?}",
        effort()
    );
}
