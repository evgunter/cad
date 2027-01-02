//! **Whether a chord wants a joint that no face places**
//! ([`super::refuse_wanted`]), read off the germs of a brick's pocket in a
//! closed spline wall's side.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::sealed;
use geom_core::{Band, Tol};

use super::{BooleanError, UnplacedJoint, refuse_wanted};
use crate::boolean::BooleanReduction;
use crate::test_support::{barrel_solid, brick, finished, straight_barrel};
use crate::{Body, BooleanOp, Operand, boolean_reduce};

const PLACED: &str = "the row's own placement";

/// The reduction of the wall, as operand `wall`, and `tool`.
fn met(tool: Body<f64>, wall: Operand) -> BooleanReduction<f64> {
    let tol = Tol::witness();
    let solid = barrel_solid(&straight_barrel(), (0.2, 0.7), tol);
    let solid = finished("the wall", solid, tol);
    let tool = finished("the tool", tool, tol);
    let (a, b) = match wall {
        Operand::A => (&solid, &tool),
        Operand::B => (&tool, &solid),
    };
    boolean_reduce(BooleanOp::Intersect, a, b, tol).unwrap()
}

/// The reduction of the wall, as operand `wall`, and a brick over `y`, 0.3
/// high.
fn pocket(y: (f64, f64), wall: Operand) -> BooleanReduction<f64> {
    met(brick((0.5, 1.5), y, (0.3, 0.6), Tol::witness()), wall)
}

/// Asks after every joint of the sections that `red`'s germs ride, each
/// taken for one that no face places, of the germs that do not leave it: how
/// many there are, and whether all are refused by their placement, or none.
fn asked(red: &BooleanReduction<f64>, keep: bool) -> (usize, bool) {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut pairs: Vec<_> = (red.null_edges.iter())
        .flat_map(|r| r.germs.map(|g| (g.a_face, g.b_face)))
        .collect();
    pairs.sort();
    pairs.dedup();
    let own = || BooleanError::JoinDesync { what: PLACED };
    let mut answers = Vec::new();
    for (fa, fb) in pairs {
        let Some(Ok(_)) = red.sections.carried((&red.a, fa), (&red.b, fb)) else {
            continue;
        };
        let listed = red.sections.listed((&red.a, fa), (&red.b, fb));
        let joints = listed.unwrap().as_ref().unwrap().joints().to_vec();
        for joint in joints {
            let off = |r: &crate::boolean::BoolNullEdgeRecord<f64>| {
                r.operand != crate::Operand::A || {
                    let site = red.a.half_edge_start_point(r.germs[0].he).unwrap();
                    (site - joint.point).norm() > 1e-3
                }
            };
            let germs: Vec<_> = (red.null_edges.iter().copied())
                .filter(|r| keep && off(r))
                .collect();
            let unplaced = UnplacedJoint {
                faces: (fa, fb),
                ends: joint.joined.unwrap(),
                placed: [sealed(|| Err(own())), sealed(|| Err(own()))],
            };
            let read = refuse_wanted(
                &red.sections,
                (&red.a, &red.b),
                &germs,
                vec![unplaced],
                band,
            );
            match read {
                Ok(()) => answers.push(false),
                Err(BooleanError::JoinDesync { what: PLACED }) => {
                    answers.push(true);
                }
                Err(e) => panic!("a germ is unread: {e:?}"),
            }
        }
    }
    let wanted = answers
        .first()
        .copied()
        .expect("a germ's section has a joint");
    assert!(answers.iter().all(|&a| a == wanted), "{answers:?}");
    (answers.len(), wanted)
}

/// **A joint is wanted where a chord runs through it, and only there**: a
/// pocket across the seam wants the joint of its floor's section and of its
/// roof's, and one that stands off it, on either side, wants neither. With no
/// germ to say, it is wanted.
///
/// Red against: the need not asked, either way; the germ farthest from the
/// joint asked for the nearest.
#[test]
fn a_joint_is_wanted_where_a_chord_runs_through_it() {
    for wall in [Operand::A, Operand::B] {
        for (y, wanted) in [
            ((-0.13, 0.17), true),
            ((0.05, 0.17), false),
            ((-0.17, -0.05), false),
        ] {
            let red = pocket(y, wall);
            assert_eq!(asked(&red, true), (2, wanted), "{y:?}, the wall {wall:?}");
            assert_eq!(
                asked(&red, false),
                (2, true),
                "{y:?}, the wall {wall:?}, no germ"
            );
        }
    }
}
