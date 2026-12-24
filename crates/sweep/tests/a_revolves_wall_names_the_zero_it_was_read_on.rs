//! **A revolve's wall names the Zero it was read on.** A meridian leg is
//! a cylinder, a plane or a sphere because a margin between its two ends,
//! or its centre and the axis, read Zero, and the wall it mints states
//! nothing of that margin. So the wall's numbers carry it
//! (`geom_core::sym::resting`): a proof that reads the wall answers for
//! it (`docs/DESIGN.md` `[coincidence.structural]`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::sym::deferred::{rests_or_why, with_deferred_session};
use geom_core::sym::resting::Rests;
use geom_core::{ParamSymbol, Point2, Real, Sym, SymBudget, SymRetry, SymRules, Tol};
use sweep::Revolution;
use sweep::test_support::revolved_about_y_at;

type S = Sym<f64>;

fn p(name: &str, v: f64) -> S {
    Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), v)
}

/// The kinds of `meridian`'s walls, revolved a full turn, each with
/// whether every Zero it rests on is an identity.
fn walls(meridian: impl FnOnce() -> Vec<(Point2<S>, S)>) -> Vec<(&'static str, bool)> {
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 128,
    };
    with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), || {
        let body = revolved_about_y_at::<S>(meridian(), Revolution::Full, Tol::witness());
        body.described_surfaces()
            .map(|(_, s)| {
                let kind = match s {
                    Surface::Plane { .. } => "plane",
                    Surface::Cylinder { .. } => "cylinder",
                    Surface::Sphere { .. } => "sphere",
                    Surface::Torus { .. } => "torus",
                    Surface::Cone { .. } => "cone",
                    _ => "other",
                };
                (kind, rests_or_why(Rests::of_all(s)).is_ok())
            })
            .collect()
    })
    .0
}

/// A washer whose bore, wall, foot and top are each two variables of one
/// value: four walls, none a cylinder or a plane at every value. With
/// each pair one variable, every one of them is.
///
/// Red if a wall is minted without its Zero, or an identity stops
/// discharging.
#[test]
fn a_washers_walls_rest_on_their_ends_agreeing() {
    let washer = |names: [&str; 8]| {
        let [bore, bore_top, wall, wall_top, foot, foot_out, top, top_out] = names;
        let straight = S::from_f64(0.0);
        vec![
            (Point2::new(p(bore, 0.5), p(foot, 0.0)), straight),
            (Point2::new(p(wall, 1.0), p(foot_out, 0.0)), straight),
            (Point2::new(p(wall_top, 1.0), p(top_out, 2.0)), straight),
            (Point2::new(p(bore_top, 0.5), p(top, 2.0)), straight),
        ]
    };
    for (names, holds) in [
        (["a", "b", "c", "d", "e", "f", "g", "h"], false),
        (["a", "a", "c", "c", "e", "e", "g", "g"], true),
    ] {
        let mut got = walls(|| washer(names));
        got.sort_unstable();
        assert_eq!(
            got,
            [
                ("cylinder", holds),
                ("cylinder", holds),
                ("plane", holds),
                ("plane", holds),
            ],
            "{names:?}"
        );
    }
}

/// A cone rests on nothing: its two ends' radii and heights differ
/// definitely, and every number of it is read off both.
#[test]
fn a_cones_wall_rests_on_no_zero() {
    let got = walls(|| {
        let straight = S::from_f64(0.0);
        vec![
            (Point2::new(p("a", 0.5), p("b", 0.0)), straight),
            (Point2::new(p("c", 1.5), p("b", 0.0)), straight),
            (Point2::new(p("d", 1.0), p("e", 2.0)), straight),
            (Point2::new(p("f", 0.5), p("e", 2.0)), straight),
        ]
    });
    assert!(got.contains(&("cone", true)), "{got:?}");
}

/// A bead: an arc about a centre on the axis, closed by a bore. The wall
/// is a sphere while the arc's centre stands on the axis, which a bulge
/// of its own variable makes true at one value only.
///
/// Red if the sphere is minted without that Zero.
#[test]
fn a_beads_sphere_rests_on_its_centre_being_on_the_axis() {
    // The arc from (0.3, -0.4) to (0.3, 0.4) about the origin: half
    // the included angle is atan2(0.4, 0.3), and its bulge the tangent
    // of half of that.
    let bulge = (0.4_f64.atan2(0.3) * 0.5).tan();
    let got = walls(|| {
        vec![
            (Point2::new(p("a", 0.3), p("lo", -0.4)), p("b", bulge)),
            (Point2::new(p("a", 0.3), p("hi", 0.4)), S::from_f64(0.0)),
        ]
    });
    assert!(got.contains(&("sphere", false)), "{got:?}");
    assert!(got.contains(&("cylinder", true)), "{got:?}");
}
