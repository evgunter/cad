//! **A plane that a loft's spline wall is tangent to along an edge they
//! share** (`topo`'s `census::stands_on`, "stands beside"): the wall stands
//! on one side of the plane and touches it only along that edge, so the
//! split and the Boolean read which side it is and ask the two surfaces for
//! no section. A wall that is not shown to refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_touch_on_record_clears_no_more_of_its_wall::bent_tube_from;
use core::f64::consts::{PI, TAU};
use geom_core::{NonzeroSign, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Section;
use sweep::test_support::{finished, prism_on, sketch_from_axes, stacked_at};
use topo::splitting::{SplitPart, split};
use topo::{AtRestBody, Body, BooleanError, BooleanResult, SplitError, SplitReduceError};

fn tol() -> Tol {
    Tol::witness()
}

/// The corner's radius, tangent to `y = 0`.
const Q: f64 = 0.3;

/// The bulge of a quarter turn.
fn quarter() -> f64 {
    (TAU / 16.0).tan()
}

/// The degree-2 loft at `z = 0`, `1`, `2` of the sections `at` gives for
/// half-widths 1, 1.4 and 1.
fn barrel(what: &str, at: impl Fn(f64) -> Vec<((f64, f64), f64)>) -> AtRestBody<f64> {
    lofted(what, [1.0, 1.4, 1.0], at)
}

/// The degree-2 loft at `z = 0`, `1`, `2` of the sections `at` gives for
/// `values`.
fn lofted(
    what: &str,
    values: [f64; 3],
    at: impl Fn(f64) -> Vec<((f64, f64), f64)>,
) -> AtRestBody<f64> {
    let section = |r| -> Section {
        let corners = at(r).into_iter();
        vec![bulge_loop(
            corners.map(|((x, y), b)| (Point2::new(x, y), b)).collect(),
        )]
    };
    let lofted = sweep::loft_body::<f64>(
        &values.map(section),
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .unwrap_or_else(|e| panic!("{what}: the loft builds: {e:?}"));
    finished(what, lofted.body.into_body(), tol())
}

/// A bar standing on `y = 0`, its two lower corners rounded with a wall
/// tangent to that plane: the material is above it, as the walls are.
fn rounded() -> AtRestBody<f64> {
    barrel("the rounded bar", |r| {
        vec![
            ((-r + Q, 0.0), 0.0),
            ((r - Q, 0.0), quarter()),
            ((r, Q), 0.0),
            ((r, 1.0), 0.0),
            ((-r, 1.0), 0.0),
            ((-r, Q), quarter()),
        ]
    })
}

/// [`rounded`]'s volume. The section at `z` is `2·r(z)` wide and 1 high, less
/// its two corners, with `r(z) = 1.4 − 0.4·(z − 1)²`.
fn rounded_volume() -> f64 {
    2.0 * (2.8 - 0.8 / 3.0) - 2.0 * 2.0 * Q * Q * (1.0 - PI / 4.0)
}

/// A step whose floor is `y = 0`, its material below, with a fillet tangent
/// to the floor rising from it: the wall is above the plane and its material
/// across.
fn filleted() -> AtRestBody<f64> {
    barrel("the filleted step", |r| {
        let x = r - 0.5;
        vec![
            ((-1.0, -1.0), 0.0),
            ((2.0, -1.0), 0.0),
            ((2.0, 1.0), 0.0),
            ((x, 1.0), 0.0),
            ((x, Q), -quarter()),
            ((x - Q, 0.0), 0.0),
            ((-1.0, 0.0), 0.0),
        ]
    })
}

/// A bar on `y = 0` with one spline wall, from the edge at `(0.7, 0)` to
/// `(1, height)` at `bulge` times a quarter turn's, both as they stand at the
/// three sections.
fn one_wall(what: &str, height: [f64; 3], bulge: [f64; 3]) -> AtRestBody<f64> {
    lofted(what, [0.0, 1.0, 2.0], |k| {
        let k = k as usize;
        vec![
            ((-1.0, 0.0), 0.0),
            ((0.7, 0.0), bulge[k] * quarter()),
            ((1.0, height[k]), 0.0),
            ((1.0, 1.0), 0.0),
            ((-1.0, 1.0), 0.0),
        ]
    })
}

/// [`sides_of`] the plane `y = 0`.
fn sides(body: &AtRestBody<f64>) -> Vec<Option<bool>> {
    sides_of(body, Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0))
}

/// Which side of the plane through `origin` each spline wall of `body` is
/// read to stand on, `Some(true)` the one `up` points to.
fn sides_of(body: &Body<f64>, origin: Point3<f64>, up: Vec3<f64>) -> Vec<Option<bool>> {
    let walls = body.faces().filter(|(_, f)| {
        let kind = body.get_surface(f.surface).map(|s| s.kind());
        kind == Ok(geom::SurfaceKind::Nurbs)
    });
    let read = |f, up| topo::test_support::stands_beside((body, f), (origin, up), tol());
    walls
        .map(|(f, _)| {
            let (side, other) = (read(f, up), read(f, -up));
            assert_eq!(side, other.map(NonzeroSign::flip), "either way up");
            side.map(|side| side == NonzeroSign::Positive)
        })
        .collect()
}

/// [`rounded`] with a round hole through it from top to bottom, whose rim
/// comes within `gap` of a corner's edge in the plane.
fn drilled(gap: f64) -> AtRestBody<f64> {
    let r = 0.05;
    let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let frame = sketch_from_axes(Point3::new(1.4 - Q + r + gap, 2.0, 1.0), x, z, tol());
    let round = [(-r, 1.0), (r, 1.0)].map(|(x, b)| (Point2::new(x, 0.0), b));
    let drill = finished(
        "the drill",
        prism_on(frame, round.to_vec(), 3.0, tol()),
        tol(),
    );
    match topo::subtract(&rounded(), &drill, tol()) {
        Ok(BooleanResult::Body(got)) => got.body,
        got => panic!("the hole {gap:e} off the edge: {got:?}"),
    }
}

/// **A cup**: two corner walls that meet smoothly at an edge in the plane,
/// both above it. Every sector there but the caps' is a wall the plane
/// grazes, so the split has them alone to read the edge by, and lands the cup
/// whole on their side.
#[test]
fn two_walls_that_meet_on_the_plane_are_grazed_together() {
    let cup = barrel("the cup", |r| {
        let x = r - 0.7;
        vec![
            ((x, 0.0), quarter()),
            ((x + Q, Q), 0.0),
            ((x + Q, 1.0), 0.0),
            ((x - Q, 1.0), 0.0),
            ((x - Q, Q), quarter()),
        ]
    });
    let read: Vec<_> = sides(&cup).into_iter().flatten().collect();
    assert_eq!(read, [true; 2], "the two corners, and neither side");
    let got = halves(&cup).unwrap_or_else(|e| panic!("the split: {e:?}"));
    assert!(matches!(got.below, SplitPart::Empty), "nothing is below");
    let want = 2.0 * (2.0 * Q - 2.0 * Q * Q * (1.0 - PI / 4.0));
    holds("the cup", got.above.body().expect("the cup above"), want);
}

/// **A wall with two edges in the plane** stands on its side as one with one
/// does: an arch over the plane, from one edge to the other.
#[test]
fn a_wall_with_two_edges_in_the_plane_stands_on_its_side() {
    let vault = barrel("the vault", |r| vec![((-r, 0.0), 0.0), ((r, 0.0), 0.3)]);
    assert_eq!(sides(&vault), [Some(true)]);
}

/// **A split of an overhang** builds with the plane's normal away from the
/// wall and refuses with it toward the wall, where the crossing of the shared
/// edge is put on the wall
/// (`work/sectarms/a-split-puts-a-mixed-edges-crossing-on-the-wall-it-grazes.md`).
#[test]
fn an_overhangs_split_goes_by_the_planes_normal() {
    let overhang = barrel("the overhang", |r| {
        let s = 0.8 + (r - 1.0);
        vec![
            ((-1.0, -0.6), 0.0),
            ((s - 0.5, -0.6), 0.0),
            ((s, 0.0), quarter()),
            ((s + Q, Q), 0.0),
            ((s + Q, 1.0), 0.0),
            ((-1.0, 1.0), 0.0),
        ]
    });
    let cut = |up| {
        let (o, n) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, up, 0.0));
        let plane = topo::test_support::split_plane(o, n, tol());
        split(&overhang, &plane, tol())
    };
    let got = cut(-1.0).unwrap_or_else(|e| panic!("the split: {e:?}"));
    // The section's length at `z` over `s(z)`, whose mean is 0.8 + 0.8/3.
    let s = 0.8 + 0.8 / 3.0;
    let wall_side = 2.0 * ((s + 1.0 + Q) - Q * Q * (1.0 - PI / 4.0));
    let other = 2.0 * 0.6 * (s + 1.0 - 0.25);
    holds(
        "the wall's side",
        got.below.body().expect("a piece"),
        wall_side,
    );
    holds("the other", got.above.body().expect("a piece"), other);
    assert!(
        matches!(
            cut(1.0),
            Err(SplitError::Reduce(SplitReduceError::WallSection { .. }))
        ),
        "the crossing is on the wall"
    );
}

/// The box 6 deep that stands on `y = 0` above it (`side` 1) or below
/// (`side` −1) and reaches past every loft here.
fn deep_box(side: f64) -> AtRestBody<f64> {
    let (z, x) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    let (a, b) = if side > 0.0 { (z, x) } else { (x, z) };
    let frame = sketch_from_axes(Point3::new(0.0, 0.0, 0.0), a, b, tol());
    let ends = [(-7.0, -8.0), (9.0, -8.0), (9.0, 7.5), (-7.0, 7.5)];
    let ends = ends.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    finished("the box", prism_on(frame, ends, 6.0, tol()), tol())
}

const BOX: f64 = 16.0 * 15.5 * 6.0;

/// `body` split by `y = 0`.
fn halves(body: &AtRestBody<f64>) -> Result<topo::splitting::SplitResult<f64>, SplitReduceError> {
    let (o, up) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    split(body, &topo::test_support::split_plane(o, up, tol()), tol()).map_err(|e| match e {
        SplitError::Reduce(e) => e,
        e => panic!("refused past the reduction: {e:?}"),
    })
}

/// That `body` holds `want`.
fn holds(what: &str, body: &AtRestBody<f64>, want: f64) {
    let read = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure;
    assert!(
        (read.volume - want).abs() <= read.volume_pad + 1e-9 * want && read.volume_pad < 1e-2,
        "{what}: {} ± {:e}, and the closed form is {want}",
        read.volume,
        read.volume_pad
    );
}

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

/// **The split lands the bar whole on its walls' side**: the convex graze.
#[test]
fn a_wall_tangent_from_its_materials_side_is_grazed() {
    let bar = rounded();
    let got = halves(&bar).unwrap_or_else(|e| panic!("the split: {e:?}"));
    assert!(
        matches!(got.below, SplitPart::Empty),
        "no material is below the plane"
    );
    let above = got.above.body().expect("the bar is above the plane");
    assert_eq!(above.faces().count(), bar.faces().count());
    holds("above", above, rounded_volume());
}

/// **A wall whose material is across from it is a knife edge**: the plane
/// would part two slivers vanishing to the shared edge.
#[test]
fn a_wall_tangent_from_across_its_material_is_a_knife_edge() {
    let got = halves(&filleted());
    assert!(
        matches!(got, Err(SplitReduceError::KnifeEdge(_))),
        "the filleted step: {got:?}"
    );
}

/// **What the reading shows, and what it does not.** A wall stands where all
/// of it is off the plane on one side past the edge it touches it along, and
/// is shown nowhere else.
#[test]
fn a_wall_stands_on_a_side_only_where_all_of_it_does() {
    // Two rounded corners and the two upright walls beside them, which have
    // no edge in the plane.
    let mut rounded = sides(&rounded());
    rounded.sort_unstable();
    assert_eq!(rounded, [None, None, Some(true), Some(true)]);
    // Its material is across, and that is not this reading's to say.
    let mut step = sides(&filleted());
    step.sort_unstable();
    assert_eq!(step, [None, Some(true)]);

    let one = |what, height, bulge| {
        let bar = one_wall(what, height, bulge);
        (sides(&bar), halves(&bar))
    };
    let (up, got) = one("a wall that rises", [Q, Q, Q], [1.0, 0.8, 1.0]);
    assert_eq!(up, [Some(true)]);
    assert!(got.is_ok(), "a wall that rises: {got:?}");

    // A wall that turns from up to down along its edge.
    let (turning, got) = one("a wall that turns", [Q, 0.5 * Q, -Q], [1.0, 0.5, -1.0]);
    assert_eq!(turning, [None]);
    assert!(
        matches!(got, Err(SplitReduceError::TangencyUnsupported { .. })),
        "a wall that turns: {got:?}"
    );

    // A tube that stands on its rim and comes back down, no edge of it there
    // lower than 0.01 over the plane: its belly clear, on the plane, and below it.
    for (belly, want) in [(0.02, 0), (0.0, 1), (-0.01, 1)] {
        let tube = bent_tube_from(1.2 + belly, TAU / 12.0);
        let got = sides_of(&tube, Point3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, 1.0));
        let low = got.iter().filter(|side| side.is_none()).count();
        assert_eq!(
            (got.len(), low),
            (6, want),
            "a belly {belly} over the plane"
        );
        assert!(!got.contains(&Some(false)), "none stands below: {got:?}");
    }

    // It comes back to the plane at one point past the strip, off every edge
    // that lies in it.
    let touching = one_wall("a wall that comes back", [Q, 0.0, Q], [1.0, -0.5, 1.0]);
    assert_eq!(sides(&touching), [None]);
}

/// **A hole in the strip.** The corner stands within the band of the plane
/// for `√(2·Q·ε)` past its edge. A hole whose rim comes into that strip has a
/// point on the plane that is no point of the edge, so the wall is not shown;
/// one past it changes nothing.
#[test]
fn a_hole_in_the_strip_beside_the_edge_is_not_read_past() {
    let strip = (2.0 * Q * tol().eps()).sqrt();
    let shown = |gap| {
        let bar = drilled(gap);
        let shown = sides(&bar).into_iter().filter(Option::is_some).count();
        (shown, halves(&bar))
    };
    let (walls, got) = shown(0.05);
    assert_eq!(walls, 2, "the hole past the strip");
    let above = got.unwrap_or_else(|e| panic!("the hole past the strip: {e:?}"));
    assert!(matches!(above.below, SplitPart::Empty));

    let (walls, got) = shown(0.3 * strip);
    assert_eq!(walls, 1, "the hole in the strip: the other corner alone");
    assert!(got.is_err(), "the hole in the strip: {got:?}");
}

/// **The Booleans of the rounded bar and a box on its plane** that need no
/// germ along the shared edge: seven of the twelve. The other five refuse
/// where the join asks that edge's germ of the two surfaces' section
/// (`work/sectarms/a-germ-along-an-edge-two-faces-are-tangent-on-asks-their-section.md`).
#[test]
fn a_tangent_wall_reads_its_side_in_a_boolean() {
    let (bar, own) = (rounded(), rounded_volume());
    for (side, name, op, boxed_first, want) in [
        (1.0, "∩", topo::intersect as Op, false, Some(Some(own))),
        (1.0, "∩", topo::intersect, true, None),
        (1.0, "∖", topo::subtract, false, Some(None)),
        (1.0, "∖", topo::subtract, true, None),
        (1.0, "∪", topo::union, false, None),
        (1.0, "∪", topo::union, true, Some(Some(BOX))),
        (-1.0, "∩", topo::intersect, false, Some(None)),
        (-1.0, "∩", topo::intersect, true, Some(None)),
        (-1.0, "∖", topo::subtract, false, Some(Some(own))),
        (-1.0, "∖", topo::subtract, true, Some(Some(BOX))),
        (-1.0, "∪", topo::union, false, None),
        (-1.0, "∪", topo::union, true, None),
    ] {
        let cut = deep_box(side);
        let (what, got) = if boxed_first {
            (
                format!("side {side}: box {name} bar"),
                op(&cut, &bar, tol()),
            )
        } else {
            (
                format!("side {side}: bar {name} box"),
                op(&bar, &cut, tol()),
            )
        };
        match (want, got) {
            (Some(Some(want)), Ok(BooleanResult::Body(got))) => holds(&what, &got.body, want),
            (Some(None), Ok(BooleanResult::Empty)) => {}
            (None, Err(BooleanError::GermSectionUnbuilt { .. })) => {}
            (_, got) => panic!("{what}: {got:?}"),
        }
    }
}

/// **A plane that holds a loft's flat wall whole between two stations**: the
/// square loft of half-widths 1.4, 1, 1.3, 1 and 1.2, whose wall from `z = 1`
/// to `2` lies in the plane. The wall is stored as a plane, and the cut keeps
/// what is past it below `z = 1` alone.
#[test]
fn a_flat_wall_in_the_plane_between_two_stations_splits() {
    let section = |r: f64| -> Section {
        let corners = [(-r, -r), (r, -r), (r, r), (-r, r)];
        vec![bulge_loop(
            corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(),
        )]
    };
    let radii = [1.4, 1.0, 1.3, 1.0, 1.2];
    let loft = sweep::loft_body::<f64>(
        &radii.map(section),
        &stacked_at(&[0.0, 1.0, 2.0, 3.0, 4.0]),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the loft builds: {e:?}"));
    let loft = finished("the loft", loft.body.into_body(), tol());
    let (o, n) = (Point3::new(1.0, 0.0, 1.0), Vec3::new(1.0, 0.0, -0.3));
    let plane = topo::test_support::split_plane(o, n, tol());
    let got = split(&loft, &plane, tol()).unwrap_or_else(|e| panic!("the split: {e:?}"));
    let whole: f64 = (radii.windows(2))
        .map(|r| 4.0 / 3.0 * (r[0] * r[0] + r[0] * r[1] + r[1] * r[1]))
        .sum();
    // ∫₀¹ 0.7·(1 − z) · 2·(1.4 − 0.4·z) dz.
    let above = 1.4 * (0.7 - 0.4 / 6.0);
    holds("above", got.above.body().expect("a piece above"), above);
    holds(
        "below",
        got.below.body().expect("a piece below"),
        whole - above,
    );
}

/// **The Booleans of the filleted step that build**: its fillet rises from
/// the plane with its material across, so its sector lies on the other side
/// of the box's face from the step's own solid.
#[test]
fn a_tangent_wall_reads_its_side_with_its_material_across() {
    let step = filleted();
    // The step below the plane is 3 by 1 by 2, and none of it above is outside
    // the box there.
    let under = 6.0;
    let (over, below) = (deep_box(1.0), deep_box(-1.0));
    for (what, got, want) in [
        ("step ∪ box", topo::union(&step, &over, tol()), BOX + under),
        ("box ∪ step", topo::union(&over, &step, tol()), BOX + under),
        (
            "box below ∩ step",
            topo::intersect(&below, &step, tol()),
            under,
        ),
        (
            "box below ∖ step",
            topo::subtract(&below, &step, tol()),
            BOX - under,
        ),
    ] {
        let Ok(BooleanResult::Body(got)) = got else {
            panic!("{what}: {got:?}")
        };
        holds(what, &got.body, want);
    }
}
