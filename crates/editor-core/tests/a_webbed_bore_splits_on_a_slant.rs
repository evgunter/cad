//! **A bore with a web across it is split by a plane that leans.** The section
//! has two holes, each with an arc of the one ellipse in which the plane cuts
//! the bore. The two arcs stand apart, so the holes are disjoint.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::Recorder;
use crate::fixture::{ang, desc, len};
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, CancelToken, EvalOptions, LoopProgram, Node, Operand, ProfileProgram, RecipeNodeId,
};
use geom_core::Tol;

/// Red where two arcs of one ellipse that stand apart are not read clear of each
/// other: the leaning splits refuse, "two holes of one outline of the section
/// cannot be shown apart". The level one, whose arcs are of one circle, does not.
#[test]
fn a_bore_with_a_web_across_it_splits_level_and_on_a_slant() {
    let mut r = Recorder::new();
    let up = |r: &mut Recorder, profile: ProfileProgram| -> RecipeNodeId {
        let profile = r.insert(Node::Profile(profile));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(2.5),
            slide: editor_core::straight(),
        })
    };
    let block = |x: f64, y: f64| desc(vec![vec![(-x, -y), (x, -y), (x, y), (-x, y)]]);
    let brick = up(&mut r, block(2.0, 2.0));
    let rod = up(
        &mut r,
        ProfileProgram {
            loops: vec![LoopProgram::circle(0.0, 0.0, 1.0).unwrap()],
            ids: Vec::new(),
            on: None,
        },
    );
    let web = up(&mut r, block(0.1, 2.0));
    let bored = r.insert(Node::Subtract {
        from: brick.into(),
        tool: rod.into(),
    });
    let webbed = r.insert(Node::Union {
        members: Bodies::spelled(vec![bored.into(), web.into()]),
    });
    let own = editor_core::test_support::frame_on(
        &r.doc,
        &Operand::from(webbed),
        &editor_core::Frame::IDENTITY,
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
        let split = r.insert(Node::Split {
            target: webbed.into(),
            tool: RoleRead::through(leaning, PoseRole::Xy),
        });
        (split, about, by)
    });
    let ev = evaluate::<f64>(
        &r.doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    for (split, about, by) in splits {
        assert!(
            ev.usable(split).is_ok(),
            "leaning {by} about {about:?}: {:?}",
            ev.node_error(split)
        );
    }
}
