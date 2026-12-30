//! **A loft whose one smooth wall comes back on itself in space, and what
//! passes it** (`work/embedgate/the-at-rest-gate-certifies-embedding.md`).
//! A square bar goes up one leg, over the top and down the other, and the
//! legs lean in to a waist. The wall inside the bend is one spline face
//! with both legs on it. With a belly on it, the wall alone comes back on
//! itself. Flat, its two edges do so with it, and check 9 reads those.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Affine3, Band, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, loft_body_construction};
use topo::clearance::{
    Budgets, CellBudget, Crossing, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded,
};
use topo::{AtRestBody, Body, FaceKey, Geometric, ValidationError};

/// The bulge of the bar's side inside the bend: none, or one that swells it
/// by 0.04.
const FLAT: f64 = 0.0;
const BELLY: f64 = 0.2;

/// The bar before its finish, its stations at the waist centred `reach` off
/// the middle, and its side inside the bend of bulge `inside`.
fn bar(inside: f64, reach: f64) -> Body<f64> {
    let h = 0.2;
    let square = vec![bulge_loop(vec![
        (Point2::new(-h, -h), 0.0),
        (Point2::new(h, -h), 0.0),
        (Point2::new(h, h), 0.0),
        (Point2::new(-h, h), inside),
    ])];
    let put = |x: f64, z: f64, along: Vec3<f64>, across: Vec3<f64>| {
        SketchPlane::from_frame(RigidMotion::squared(Point3::new(x, 0.0, z), along, across))
    };
    let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let places = [
        put(0.7, 0.0, z, x),
        put(reach, 1.0, z, x),
        put(0.7, 2.0, z, x),
        put(0.0, 3.2, -x, z),
        put(-0.7, 2.0, -z, -x),
        put(-reach, 1.0, -z, -x),
        put(-0.7, 0.0, -z, -x),
    ];
    let sections = vec![square; places.len()];
    let order = sweep::LoftMatch::InOrder;
    loft_body_construction::<f64>(&sections, &places, &order, 2, Tol::witness())
        .expect("the bar lofts")
        .body
}

/// The wall inside the bend, and how far apart its legs are where they are
/// nearest: the way across `x = 0`, which is the legs' mirror. A flat
/// wall is straight along `y` and a belly is deepest in its middle row, so that
/// row stands for either.
fn waist(body: &Body<f64>) -> (FaceKey, f64) {
    body.faces()
        .filter_map(|(face, _)| {
            let Ok(Surface::Nurbs(wall)) = body.face_surface(face) else {
                return None;
            };
            let (u0, u1) = wall.knot_values_u().domain();
            let (v0, v1) = wall.knot_values_v().domain();
            let row = |t: f64| wall.eval(0.5 * (u0 + u1), v0 + t * (v1 - v0));
            let leg = |from: f64, side: f64| {
                let x = |t: f64| side * row(t).x;
                let mut at = (0..=1000)
                    .map(|i| from + f64::from(i) / 2000.0)
                    .filter(|&t| row(t).z < 1.8)
                    .min_by(|&s, &t| x(s).total_cmp(&x(t)))
                    .unwrap();
                let mut step = 1.0 / 2000.0;
                for _ in 0..60 {
                    for t in [at - step, at + step] {
                        if x(t) < x(at) {
                            at = t;
                        }
                    }
                    step *= 0.7;
                }
                x(at)
            };
            let (y, way) = (row(0.0).y, leg(0.0, 1.0) + leg(0.5, -1.0));
            (y.abs() < 0.1 && way < 0.1).then_some((face, way))
        })
        .next()
        .expect("a wall inside the bend")
}

/// The bar before its finish whose legs are `gap` apart where they are
/// nearest.
fn unfinished_with_gap(inside: f64, gap: f64) -> Body<f64> {
    let mut reach = if inside > 0.0 { 0.26 } else { 0.22 };
    for _ in 0..8 {
        reach += 0.5 * (gap - waist(&bar(inside, reach)).1);
    }
    bar(inside, reach)
}

/// [`unfinished_with_gap`], finished.
fn bar_with_gap(inside: f64, gap: f64) -> AtRestBody<f64> {
    let bar = unfinished_with_gap(inside, gap);
    finished("the bar", bar, Tol::witness())
}

/// **Tier 3 passes a wall that touches itself in space**: at no gap, and at
/// half an ε and five, as at a hundred. This is what happens and not what
/// is right.
///
/// *Changes when* a gate asks the embedding question ([`embedded`]).
#[test]
fn a_bar_whose_legs_touch_passes_at_rest() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for gap in [0.0, 0.5, 5.0, 100.0] {
        let bar = bar_with_gap(BELLY, gap * eps);
        let (_, way) = waist(&bar);
        assert!((way - gap * eps).abs() < 0.1 * eps, "{gap} ε: {way:e}");
        assert_eq!(topo::validate_geometric(&bar, tol), Ok(()), "{gap} ε");
    }
}

/// **A flat wall's edges come back with it, and check 9 refuses them**: the
/// two planar sides of the bar are pinched shut at the waist. Where the legs
/// pass through each other by a hundred ε the edge of either side crosses
/// itself, where they touch or stand five ε apart the edge is undecided, and a
/// hundred ε apart the bar passes.
#[test]
fn a_bar_whose_edges_touch_is_refused_at_rest() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let said = |gap: f64| {
        let bar = unfinished_with_gap(FLAT, gap * eps);
        topo::validate_geometric(&bar, tol)
    };
    let crossed = |e: &ValidationError| match e {
        ValidationError::LoopCrossesItself { parts, .. } => parts[0] == parts[1],
        _ => false,
    };
    let near = |e: &ValidationError| match e {
        ValidationError::LoopSelfMeetingUndecided { parts, .. } => parts[0] == parts[1],
        _ => false,
    };
    let errors = said(-100.0).unwrap_err();
    assert!(errors.iter().any(crossed), "{errors:?}");
    for gap in [0.0, 0.5, 5.0] {
        let errors = said(gap).unwrap_err();
        assert!(errors.iter().any(near), "{gap} ε: {errors:?}");
    }
    assert_eq!(said(100.0), Ok(()));
}

/// The embedding question, asked of the whole bar that `facts` are of.
fn question(facts: &Geometric<'_, f64>) -> Embedding {
    embedded(
        facts,
        facts.body().faces().map(|(face, _)| face).collect(),
        Band::linear(Tol::witness()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    )
    .verdict
}

/// A bar that check 9 refuses for its edges, on fixture facts: construction
/// state, of which nothing else can be asked.
fn refused(bar: &Body<f64>) -> Geometric<'_, f64> {
    let passed = topo::geometric(bar, Tol::witness()).is_ok();
    assert!(!passed, "tier 3 passes the bar: ask it on its verdict");
    Geometric::fixture(bar)
}

/// Whether `said` is that the wall inside the bend meets itself.
fn meets_itself(bar: &Body<f64>, said: &Embedding) -> bool {
    let (wall, _) = waist(bar);
    matches!(
        said,
        Embedding::Crosses(Crossing::Coincidence { faces, .. }) if *faces == (wall, wall)
    )
}

/// **The bar is embedded once its legs stand clear**, a millimetre apart,
/// turned off the axes. Its square edges run down both legs, so beside the waist a
/// cell on one leg is near the other leg's stretch of the same edge, and turned
/// as it is a stretch of either is as long along each axis as its box is.
///
/// Its legs at no gap and half an ε apart are one place, and the question says so. Five
/// ε apart they are inside the band, where it answers neither way: the wall
/// against itself spends the pairs.
///
/// Red if a stretch of the edge is told from the cell only while it is some
/// hundredths of the edge long.
#[test]
fn a_bar_is_embedded_once_its_legs_stand_clear() {
    let eps = Tol::witness().eps();
    let axis = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let turn = Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.1), axis, 0.7);
    let turn = geom_core::test_support::rigid(&turn, Tol::witness());
    let clear = topo::transform_rigid(&bar_with_gap(FLAT, 1e-3), &turn).unwrap();
    let clear = finished("a turned bar", clear, Tol::witness());
    let facts = topo::geometric(&*clear, Tol::witness()).unwrap();
    assert_eq!(question(&facts), Embedding::Embedded);

    for gap in [0.0, 0.5] {
        let touching = unfinished_with_gap(FLAT, gap * eps);
        let said = question(&refused(&touching));
        assert!(meets_itself(&touching, &said), "{gap} ε: {said:?}");
    }

    let near = unfinished_with_gap(FLAT, 5.0 * eps);
    let (wall, _) = waist(&near);
    let said = question(&refused(&near));
    let spent = matches!(
        said,
        Embedding::Refused(EngineRefusal::Budget {
            stop: CellBudget::Pairs { .. },
            a,
            b,
        }) if (a, b) == (wall, wall)
    );
    assert!(spent, "{said:?}");
}

/// **Two rings on it that touch are refused**: a slot through both legs leaves
/// one on each, and a side of either runs through the point where the legs
/// meet. Along the wall they are metres apart, but check 9 reads two loops'
/// edges in space.
#[test]
fn two_rings_that_touch_in_space_are_refused_at_rest() {
    let tol = Tol::witness();
    let bar = bar_with_gap(BELLY, 0.0);
    let slot = brick::<f64>((-0.1, 0.1), (0.0, 0.1), (0.7, 0.95), tol);
    let said = topo::subtract(&bar, &finished("a slot", slot, tol), tol);
    let refused = format!("{:?}", said.unwrap_err());
    let met = ["RingMeetsRing", "RingPairContactEscalated"];
    assert!(met.iter().any(|met| refused.contains(met)), "{refused}");
}
