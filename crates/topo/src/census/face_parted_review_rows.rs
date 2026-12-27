//! Review rows of PR 11902, beside [`super::face_parted_rows`]: what the depth
//! attempt leaves where one site is undecided and another clears, and what a
//! face with no cover leaves.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::k_stats::Bracket;
use geom_core::sym::with_session;
use geom_core::{
    Band, Interval, ParamSymbol, Point3, RigidMotion, Sign, Sym, SymBudget, Tol, Vec3,
};

use super::faces_stand_apart;
use crate::body::Body;
use crate::entity::FaceKey;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};

/// What a pair answers, its verdicts' signs, and the names it leaves open.
type Left = (Option<bool>, Vec<Sign>, Vec<String>);

fn read<T: geom_brep::ScalarLanes>(x: (&Body<T>, FaceKey), y: (&Body<T>, FaceKey)) -> Left {
    let band = Band::linear(Tol::witness()).unwrap();
    let bracket = Bracket::open();
    let answer = faces_stand_apart(x, y, &[], band);
    let run = bracket.finish();
    let open = run.escalations.iter().map(|e| e.predicate().to_string());
    let signs = run.verdicts.iter().map(|v| v.sign);
    (answer, signs.collect(), open.collect())
}

/// **A pin lifted in a half-round cradle is apart whichever of the two is
/// handed in first.** The pin's lower half wall is half a millimetre under the
/// cradle's and lifted by 0.3 to 0.7 mm. The gap in depth about the cradle's axis
/// clears at every member, and about the pin's own it is undecided over the box.
/// RED at 05ef7bf511 in the second order, as on main: the depths are read
/// as steps of one attempt, so the undecided ones stay beside the answer.
#[test]
fn a_depth_that_clears_leaves_no_other_depth_open() {
    let tol = Tol::witness();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session(budget, || {
        let (lo, hi) = (3e-4, 7e-4);
        let id = ParamSymbol::new(test_utils::symbol_id("lift"));
        let lift = Sym::param_over(id, Interval::from_bounds(lo, hi), lo, hi);
        let zero = <Sym<Interval> as geom_core::Real>::zero();
        let (mut cradle, mut pin) = (Body::new(), Body::new());
        let lower = (PI, 2.0 * PI);
        let of = |r| CylFrame::canonical(r);
        let a = cyl_wall_sheet(&mut cradle, of(0.25), lower, (0.0, 0.2), tol);
        let b = cyl_wall_sheet(&mut pin, of(0.2495), lower, (0.0, 0.2), tol);
        let by = RigidMotion::translation(Vec3::new(zero, lift, zero)).unwrap();
        let pin = crate::transform::transform_rigid(&pin, &by).unwrap();
        let one = (Some(true), vec![Sign::Positive], Vec::new());
        assert_eq!(read((&cradle, a), (&pin, b)), one, "the cradle first");
        assert_eq!(read((&pin, b), (&cradle, a)), one, "the pin first");
    });
}

/// **A face with no cover is no answer**: `None`, and nothing said of the
/// pair. Red where a refusal is read as "not shown apart".
#[test]
fn a_pair_with_an_uncovered_face_is_refused_and_not_answered() {
    let tol = Tol::witness();
    let mut wall = Body::<f64>::new();
    let on_wall = cyl_wall_sheet(
        &mut wall,
        CylFrame::canonical(0.25),
        (0.0, PI),
        (0.0, 0.2),
        tol,
    );
    let mut bare = Body::<f64>::new();
    let seed = bare
        .mvfs(Point3::new(3.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let none = (None, Vec::new(), Vec::new());
    assert_eq!(read((&wall, on_wall), (&bare, seed.face)), none);
}
