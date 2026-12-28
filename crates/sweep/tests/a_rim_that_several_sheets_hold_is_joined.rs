//! **A solid that stands on a circle which several sheets of the other hold is
//! joined to it in every operation.** A cylinder has a ring cut from under its
//! top, whose apex runs a circle in that top: the top is parted there and the
//! ring's two cones meet there. A half ball stands on that circle.
//!
//! **And one that is cut by the wall that two solids of the other share** is cut
//! twice there, once by each, and both of its pieces are in material.
//!
//! The ball's wall reads what the cylinder holds above the circle, and its
//! flat face what it holds beside it, off all four sheets.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{brick, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanOp, BooleanResult};

// Gated to the reader and to its two callers.
test_utils::gated_to![
    "crates/topo/src/boolean/join.rs",
    "crates/topo/src/boolean/shell_witness.rs",
    "crates/topo/src/link.rs",
];

fn tol() -> Tol {
    Tol::witness()
}

/// `profile`, its corners each with the bulge of the side that leaves it, a
/// full turn about the `y` axis.
fn turned(name: &str, profile: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let at = |&(x, y, bulge)| (Point2::new(x, y), bulge);
    let body = revolved_about_y(profile.iter().map(at).collect(), Revolution::Full, tol());
    finished(name, body, tol())
}

/// The volume of `op` of `a` and `b`, a body valid by its own records.
fn op(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<f64, BooleanError> {
    volume_of(op, (a, b), &|_| false)
}

/// [`op`], or a body whose findings are `excused`.
fn volume_of(
    op: BooleanOp,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    excused: &dyn Fn(&topo::ValidationError) -> bool,
) -> Result<f64, BooleanError> {
    let out = topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol())?;
    let BooleanResult::Body(out) = out else {
        return Ok(0.0);
    };
    let valid = topo::validate_pseudomanifold(&out.body, out.contacts(), tol());
    let sound = valid
        .as_ref()
        .map_or_else(|e| e.iter().all(excused), |_| true);
    assert!(sound, "{op:?}: {valid:?}");
    let mass = topo::mass_properties_structural(&out.body, tol()).unwrap();
    Ok(mass.volume)
}

/// The ring under `y = 0`, its apex on the unit circle there.
fn ring() -> AtRestBody<f64> {
    turned(
        "the ring",
        &[(1.0, 0.0, 0.0), (0.7, -0.5, 0.0), (1.3, -0.5, 0.0)],
    )
}

/// The ring's section, a triangle of area 0.15 about `x = 1`.
const RING: f64 = 0.3 * PI;

/// The half of the unit ball over `y = 0`, its pole on the axis.
fn dome() -> AtRestBody<f64> {
    let quarter = core::f64::consts::FRAC_PI_8.tan();
    turned(
        "the half ball",
        &[(0.0, 0.0, 0.0), (1.0, 0.0, quarter), (0.0, 1.0, 0.0)],
    )
}

/// Red where a circle that more than one sheet holds is left unread.
#[test]
fn a_dome_on_a_rings_apex_circle_builds_in_every_operation() {
    let cylinder = turned(
        "the cylinder",
        &[
            (0.0, -1.0, 0.0),
            (2.0, -1.0, 0.0),
            (2.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
        ],
    );
    let block = brick::<f64>((-2.0, 2.0), (-1.0, 0.0), (-2.0, 2.0), tol());
    let block = finished("the block", block, tol());
    let dome = dome();
    let half = 2.0 * PI / 3.0;
    for (name, whole, base) in [("cylinder", 4.0 * PI, &cylinder), ("block", 16.0, &block)] {
        let cut = topo::subtract(base, &ring(), tol()).unwrap();
        let grooved = &cut.body().unwrap().body;
        let v = whole - RING;
        for (what, a, b, verb, want) in [
            ("union", grooved, &dome, BooleanOp::Union, v + half),
            ("union turned", &dome, grooved, BooleanOp::Union, v + half),
            ("meet", grooved, &dome, BooleanOp::Intersect, 0.0),
            ("meet turned", &dome, grooved, BooleanOp::Intersect, 0.0),
            ("less the dome", grooved, &dome, BooleanOp::Subtract, v),
            (
                "the dome less it",
                &dome,
                grooved,
                BooleanOp::Subtract,
                half,
            ),
        ] {
            let got = op(verb, a, b).unwrap_or_else(|e| panic!("{name}, {what}: {e:?}"));
            assert!(
                (got - want).abs() < 1e-6,
                "{name}, {what}: {got} for {want}"
            );
        }
    }
}

/// **A ring inserted as a void under a face that is not parted at its apex**,
/// by a caller who claims that it is strictly inside. The body says nothing of
/// the touch, and what meets it there refuses, typed: no side is read of it.
#[test]
fn a_dome_on_a_ring_void_that_touches_a_whole_face_refuses_typed() {
    let cylinder = turned(
        "the cylinder",
        &[
            (0.0, -1.0, 0.0),
            (2.0, -1.0, 0.0),
            (2.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
        ],
    );
    let cavity = topo::Body::clone(&ring());
    let evidence = topo::VoidEvidence {
        shells: cavity
            .shells()
            .map(|(shell, _)| {
                let sign = geom_core::Sign::Positive;
                (shell, topo::VoidContainment::Carried { sign })
            })
            .collect(),
    };
    let mut body = topo::Body::clone(&cylinder);
    let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
    topo::insert_voids(&mut body, &solids, cavity, &evidence).unwrap();
    let hollow = topo::finish(topo::Built::of(body), tol()).unwrap();
    for verb in [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract] {
        for (a, b) in [(&hollow, &dome()), (&dome(), &hollow)] {
            let out = op(verb, a, b);
            assert!(
                matches!(
                    out,
                    Err(BooleanError::VertexReadTwice { .. }
                        | BooleanError::PartnerAlongFace { .. })
                ),
                "{verb:?}: {out:?}"
            );
        }
    }
}

/// `solids` as one operand, whatever faces they share.
fn assembled<'a>(solids: impl IntoIterator<Item = &'a AtRestBody<f64>>) -> AtRestBody<f64> {
    let mut all = topo::Assembled::<f64>::new();
    for solid in solids {
        all.graft_finished(solid, None, tol()).unwrap();
    }
    topo::finish_assembled(all, tol()).unwrap().body
}

/// The unit cube at `(x, y)`.
fn cube((x, y): (f64, f64)) -> AtRestBody<f64> {
    let body = brick::<f64>((x, x + 1.0), (y, y + 1.0), (0.0, 1.0), tol());
    finished("a cube", body, tol())
}

/// The area that a side of unit length and this bulge cuts off its circle.
fn segment(bulge: f64) -> f64 {
    let turn = 4.0 * bulge.atan();
    let r = (1.0 + bulge * bulge) / (4.0 * bulge);
    0.5 * r * r * (turn - turn.sin())
}

/// The prism of unit height over `corners`, each with the bulge of the side
/// that leaves it.
fn upright(corners: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let at = |&(x, y, bulge)| (Point2::new(x, y), bulge);
    let body = prism_at(corners.iter().map(at).collect(), 0.0, 1.0, tol());
    finished("the prism", body, tol())
}

/// Every operation of `cubes`, whose union holds `within`, with it, `v` its
/// volume, both ways round. `refuses` are those that refuse still.
fn holds_the_whole_of(
    what: &str,
    (cubes, volume): (&AtRestBody<f64>, f64),
    (within, v): (&AtRestBody<f64>, f64),
    refuses: &[&str],
) {
    // The cubes are assembled, and nothing records that they touch, so neither
    // does what is left of them. Nor does the census read a round face near
    // another solid yet.
    let of_the_cubes = |e: &topo::ValidationError| {
        use topo::ValidationError::{CensusUndecidable, UnrecordedContact};
        matches!(e, CensusUndecidable { .. } | UnrecordedContact { .. })
    };
    for (name, a, b, verb, want) in [
        ("union", cubes, within, BooleanOp::Union, volume),
        ("union turned", within, cubes, BooleanOp::Union, volume),
        ("meet", cubes, within, BooleanOp::Intersect, v),
        ("meet turned", within, cubes, BooleanOp::Intersect, v),
        (
            "the cubes less it",
            cubes,
            within,
            BooleanOp::Subtract,
            volume - v,
        ),
        ("it less the cubes", within, cubes, BooleanOp::Subtract, 0.0),
    ] {
        let got = volume_of(verb, (a, b), &of_the_cubes);
        if refuses.contains(&name) {
            assert!(got.is_err(), "{what}, {name}: {got:?}");
            continue;
        }
        let got = got.unwrap_or_else(|e| panic!("{what}, {name}: {e:?}"));
        assert!(
            (got - want).abs() < 1e-9,
            "{what}, {name}: {got} for {want}"
        );
    }
}

/// **Two cubes flush along a wall, and a prism that lies in the one and bows
/// through the wall into the other**, or a round one across it. The body is cut
/// at the wall by each cube, and both of its pieces are in material, one in each.
/// Red where a side is read off the one cut's null face as off a region of the
/// other's: both loops read inside then, in no order.
///
/// *Not yet*: a prism that bows away from the wall leaves the cubes four sheets
/// on the line where its tip meets it, and that cut refuses
/// (`BooleanError::LineWedges`).
#[test]
fn a_prism_through_the_wall_of_two_flush_cubes_builds_in_every_operation() {
    let bowed = |bulge: f64| upright(&[(2.0, 1.0, bulge), (3.0, 1.0, 0.0), (2.0, 2.0, 0.0)]);
    let tools = [
        ("bowed out", bowed(0.1), 0.5 + segment(0.1), &[][..]),
        (
            "bowed in",
            bowed(-0.1),
            0.5 - segment(0.1),
            &["the cubes less it"][..],
        ),
    ];
    let [low, high] = [(2.0, 0.0), (2.0, 1.0)].map(cube);
    for (order, both) in [("low first", [&low, &high]), ("high first", [&high, &low])] {
        let both = assembled(both);
        for (what, tool, v, refuses) in &tools {
            let what = format!("{what}, {order}");
            holds_the_whole_of(&what, (&both, 2.0), (tool, *v), refuses);
        }
    }
}

/// The document that the least one comes from: five cubes in a C, the prism in
/// the last. *Not yet*: the prism less them refuses, where the union of the
/// cubes that the cut needs leaves two of its vertices at one place.
#[test]
fn a_prism_through_a_wall_of_five_flush_cubes_builds() {
    let cubes = [(0.0, 1.0), (1.0, 0.0), (0.0, 0.0), (2.0, 0.0), (2.0, 1.0)].map(cube);
    let v = 0.5 + segment(0.1);
    let prism = upright(&[(2.0, 1.0, 0.1), (3.0, 1.0, 0.0), (2.0, 2.0, 0.0)]);
    let five = assembled(&cubes);
    holds_the_whole_of("five", (&five, 5.0), (&prism, v), &["it less the cubes"]);
}

/// **Three cubes end to end along the wall of a fourth solid**, and a bar that
/// stands on that wall over all three, its side there bowed through: the wall is
/// cut by one solid on the one side and by three on the other, one after
/// another.
///
/// *Not yet*: the unions refuse, for the cubes' own walls, which the bar crosses
/// (`work/sectarms/two-runs-tied-at-one-end-refuse-where-the-far-ends-read-apart.md`),
/// and where the faces that touch are the second operand's
/// (`BooleanError::TouchesItself`).
#[test]
fn a_bar_on_a_wall_that_three_cubes_share_in_turn_is_cut() {
    let long = brick::<f64>((0.0, 3.0), (0.0, 1.0), (0.0, 1.0), tol());
    let long = finished("the long solid", long, tol());
    let [a, b, c] = [(0.0, 1.0), (1.0, 1.0), (2.0, 1.0)].map(cube);
    let bar = upright(&[
        (0.0, 1.0, 0.05),
        (3.0, 1.0, 0.0),
        (2.5, 1.75, 0.0),
        (0.5, 1.75, 0.0),
    ]);
    let v = 1.875 + 9.0 * segment(0.05);
    for (order, solids) in [
        ("long first", [&long, &a, &b, &c]),
        ("long last", [&a, &b, &c, &long]),
    ] {
        let unions = ["union", "union turned"];
        holds_the_whole_of(order, (&assembled(solids), 6.0), (&bar, v), &unions);
    }
}
