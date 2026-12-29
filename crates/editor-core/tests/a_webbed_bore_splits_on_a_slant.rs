//! **A bore with a web across it is split by a plane that leans.** The section
//! has two holes, each with an arc of the one ellipse in which the plane cuts
//! the bore. The two arcs stand apart, so the holes are disjoint.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{ang, desc, insert, len, run, stood_in};
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::{
    Bodies, EvalOptions, Formula, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram,
    RecipeNodeId,
};
use geom_core::Tol;

/// Red where two arcs of one ellipse that stand apart are not read clear of each
/// other: the leaning splits refuse, "two holes of one outline of the section
/// cannot be shown apart". The level one, whose arcs are of one circle, does not.
#[test]
fn a_bore_with_a_web_across_it_splits_level_and_on_a_slant() {
    let doc = ProfileDoc::empty_derived("a_webbed_bore", Tol::witness());
    // `profile` 2.5 high about the brick's axis, in the brick's space.
    let up = |doc, profile: ProfileProgram<Formula>, brick: Option<RecipeNodeId>| {
        let (doc, profile) = insert(doc, Node::Profile(profile));
        let (doc, body) = insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(2.5),
                slide: editor_core::straight(),
            },
        );
        match brick {
            Some(brick) => stood_in(doc, body, brick),
            None => (doc, body),
        }
    };
    let block = |x: f64, y: f64| desc(vec![vec![(-x, -y), (x, -y), (x, y), (-x, y)]]);
    let bore = ProfileProgram {
        loops: vec![LoopProgram::circle(0.0, 0.0, 1.0).unwrap().into()],
        ids: Vec::new(),
        on: None,
    };
    let (doc, brick) = up(doc, block(2.0, 2.0), None);
    let (doc, rod) = up(doc, bore, Some(brick));
    let (doc, web) = up(doc, block(0.1, 2.0), Some(brick));
    let (doc, bored) = insert(
        doc,
        Node::Subtract {
            from: brick.into(),
            tool: rod.into(),
        },
    );
    let (mut doc, webbed) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![bored.into(), web.into()]),
        },
    );
    let own = editor_core::test_support::frame_on(
        &doc,
        &Operand::from(webbed),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let pose = |def| Operand::Pose(Box::new(def));
    let half_way = pose(PoseDef::Slide {
        pose: RoleRead::plain(own.clone()),
        along: RoleRead::through(own, PoseRole::Z),
        by: len(1.25),
    });
    let splits = [
        (PoseRole::Y, 0.0),
        (PoseRole::Y, 0.3),
        (PoseRole::X, 0.3),
        (PoseRole::X, -0.2),
    ]
    .map(|(about, by)| {
        let leaning = pose(PoseDef::Spin {
            pose: RoleRead::plain(half_way.clone()),
            about: RoleRead::through(half_way.clone(), about),
            by: ang(by),
        });
        let split;
        (doc, split) = insert(
            doc.clone(),
            Node::Split {
                target: webbed.into(),
                tool: RoleRead::through(leaning, PoseRole::Xy),
            },
        );
        (split, about, by)
    });
    let ev = run(&doc, &EvalOptions::default());
    for (split, about, by) in splits {
        assert!(
            ev.usable(split).is_ok(),
            "leaning {by} about {about:?}: {:?}",
            ev.node_error(split)
        );
    }
}
