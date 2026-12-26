//! **A pattern that names a loft entity's whole matches the pieces the
//! kernel cut it into** (`names/README.md`, N1, "A loft's sub-arc
//! pieces"): the author wrote one segment and asked for no cut, so the
//! pattern need not say it. A joint, a strut's end and a turn are other
//! things, and a piece the pattern does spell keeps its exact meaning.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, insert, len, len2, scl};
use editor_core::names::Qualifier;
use editor_core::{
    Axis3, CapEnd, DrawnPiece, EntityKind, EvalOptions, Evaluation, Formula, LoftMatch,
    LoftSection, LoftStrut, LoftStrutEnd, LoopProgram, NamePat, Node, PartEnd, PieceRole,
    ProfileDoc, ProfileEdgeRef, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget,
    RecipeNodeId, RoleSeg, SegPat, SegTag, Selector, StableName, StationMove, StepId, StrutId,
    select,
};
use geom_core::Tol;

/// Four half discs at v-degree 2, their bulges a rounding apart, so that no
/// one row holds them all exactly at a low degree and the half turn's wall
/// is cut at the joint between its two sub-arcs. With `split`, a strut also
/// ends that fraction along every arc.
fn half_discs(split: Option<f64>) -> (ProfileDoc, RecipeNodeId) {
    let mut doc = ProfileDoc::empty_derived("cut-half-discs", Tol::witness());
    let mut profiles = Vec::new();
    for (r, k) in [(1.0, 0.0), (0.9, 1.0), (1.1, 2.0), (0.8, 3.0)] {
        let half_disc = LoopProgram::Chain(vec![
            ProgramStep::At(len2([r, 0.0])),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([-r, 0.0])),
                b: scl(1.0 + k * 1e-14),
            }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]);
        let (d, p) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![half_disc],
                ids: Vec::new(),
                on: None,
            }),
        );
        doc = d;
        profiles.push(p);
    }
    let drawn: Vec<(DrawnPiece, DrawnPiece)> = profiles
        .iter()
        .map(|&p| {
            let Some(Node::Profile(program)) = doc.node(p) else {
                panic!("a profile")
            };
            let leg = |step| DrawnPiece {
                step,
                role: PieceRole::Leg,
                member: Vec::new(),
            };
            (leg(program.ids[0][1]), leg(program.ids[0][2]))
        })
        .collect();
    let matching = split.map_or(LoftMatch::InOrder, |fraction| {
        let strut = |end: &dyn Fn(&(DrawnPiece, DrawnPiece)) -> LoftStrutEnd<Formula>| LoftStrut {
            ends: drawn.iter().map(end).collect(),
            id: None,
        };
        LoftMatch::Struts(vec![
            strut(&|(arc, _)| LoftStrutEnd::Vertex { piece: arc.clone() }),
            strut(&|(arc, _)| LoftStrutEnd::Along {
                piece: arc.clone(),
                fraction: scl(fraction),
            }),
            strut(&|(_, line)| LoftStrutEnd::Vertex {
                piece: line.clone(),
            }),
        ])
    });
    insert(
        doc,
        Node::Loft {
            first: profiles[0].into(),
            first_id: None,
            then: profiles[1..]
                .iter()
                .zip(1..)
                .map(|(&p, z)| LoftSection {
                    id: None,
                    profile: p.into(),
                    station: vec![StationMove::Slide {
                        along: Axis3::Z,
                        by: len(f64::from(z)),
                    }],
                })
                .collect(),
            matching,
            v_degree: Formula::count(2),
        },
    )
}

fn evaluated((doc, loft): (ProfileDoc, RecipeNodeId)) -> (Evaluation<f64>, RecipeNodeId) {
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert!(ev.table_at(loft).is_some(), "{:?}", ev.node_error(loft));
    (ev, loft)
}

fn tag(tag: SegTag) -> SegPat {
    SegPat::tag(tag)
}

/// How many names of `at` a pattern of `kind` and `path` selects.
fn count((ev, at): &(Evaluation<f64>, RecipeNodeId), kind: EntityKind, path: Vec<SegPat>) -> usize {
    select(ev, *at, &Selector::of(NamePat::of_kind(kind).path(path))).len()
}

/// **A whole's pattern selects a built loft's pieces, and none of its
/// joints.** The half turn's wall in two sub-arcs and the diameter's: three
/// walls, and one joint seam, which an edge pattern of the wall alone does
/// not reach.
#[test]
fn a_whole_selects_the_walls_and_rims_a_loft_cut() {
    let loft = evaluated(half_discs(None));
    let wall = || tag(SegTag::LoftWall);
    let rim = || tag(SegTag::RimEdge).side(CapEnd::Start);
    let joint = || tag(SegTag::SubArcJoint);
    use EntityKind::{Edge, Face, Vertex};
    for (what, kind, path, want) in [
        ("every wall", Face, vec![wall()], 3),
        (
            "the cut wall's pieces",
            Face,
            vec![wall(), tag(SegTag::SubArc)],
            2,
        ),
        ("the start cap's rims", Edge, vec![rim()], 3),
        ("no seam is a wall", Edge, vec![wall()], 0),
        ("the joint seam", Edge, vec![wall(), joint()], 1),
        ("no cap vertex is a rim", Vertex, vec![rim()], 0),
        ("the joint's cap vertex", Vertex, vec![rim(), joint()], 1),
    ] {
        assert_eq!(count(&loft, kind, path), want, "{what}");
    }
}

/// **Cuts compose.** A strut a tenth of the way along the arc parts it in
/// two, and the longer part is cut at a sub-arc joint, so its walls are
/// `[LoftWall, Between, SubArc]`: a pattern reaches them from the whole,
/// and from the part the strut makes.
#[test]
fn a_whole_selects_the_pieces_of_a_part_between_two_struts() {
    let loft = evaluated(half_discs(Some(0.1)));
    let (wall, between, sub_arc) = (SegTag::LoftWall, SegTag::Between, SegTag::SubArc);
    let faces = |path: &[SegTag]| {
        count(
            &loft,
            EntityKind::Face,
            path.iter().copied().map(tag).collect(),
        )
    };
    assert_eq!(faces(&[wall, between, sub_arc]), 2, "the fixture has both");
    assert_eq!(
        faces(&[wall]),
        4,
        "with the diameter's and the short part's"
    );
    assert_eq!(faces(&[wall, between]), 3, "the parts, however cut");
    assert_eq!(faces(&[wall, sub_arc]), 0, "a whole wall cut by no strut");
    let joints = |path: &[SegTag]| {
        count(
            &loft,
            EntityKind::Edge,
            path.iter().copied().map(tag).collect(),
        )
    };
    assert_eq!(joints(&[wall, SegTag::SubArcJoint]), 1, "the part's joint");
    assert_eq!(joints(&[wall, SegTag::AtStrut]), 1, "the strut's seam");
    assert_eq!(joints(&[wall]), 0, "neither is a wall");
}

fn name(kind: EntityKind, path: Vec<RoleSeg>) -> StableName {
    StableName {
        kind,
        node: RecipeNodeId::new(0, 9),
        path,
    }
}

/// **Which tails a whole reaches, over the names a loft and a cut of one
/// write.** Each row is a name's path and every pattern path that matches
/// it out of `PATTERNS`. No kind is asked for, so what a pattern leaves out
/// it leaves out by the path alone.
#[test]
fn a_pattern_leaves_out_pieces_and_nothing_else() {
    use SegTag as T;
    const PATTERNS: [&[SegTag]; 9] = [
        &[T::LoftWall],
        &[T::LoftWall, T::Between],
        &[T::LoftWall, T::SubArc],
        &[T::LoftWall, T::Between, T::SubArc],
        &[T::LoftWall, T::SubArcJoint],
        &[T::LoftWall, T::AtStrut],
        &[T::LoftWall, T::Turn],
        &[T::LoftWall, T::Fragment],
        &[T::LoftWall, T::SubArc, T::Fragment],
    ];
    let whole = || RoleSeg::LoftWall(Vec::new());
    let part = || RoleSeg::Between(PartEnd::Vertex, PartEnd::Strut(StrutId::new(0, 5)));
    let sub_arc = || RoleSeg::SubArc(0);
    let joint = || RoleSeg::SubArcJoint(1);
    let turn = || RoleSeg::Turn(editor_core::EdgeTurnTo::Convex);
    let fragment = || RoleSeg::Fragment(Qualifier::Borders(Vec::new()));
    for (path, want) in [
        (vec![whole()], vec![0]),
        (vec![whole(), sub_arc()], vec![0, 2]),
        (vec![whole(), part()], vec![0, 1]),
        (vec![whole(), part(), sub_arc()], vec![0, 1, 3]),
        (vec![whole(), joint()], vec![4]),
        (vec![whole(), part(), joint()], vec![4]),
        (vec![whole(), RoleSeg::AtStrut(StrutId::new(0, 5))], vec![5]),
        (vec![whole(), turn()], vec![6]),
        (vec![whole(), joint(), turn()], vec![]),
        (vec![whole(), sub_arc(), turn()], vec![6]),
        (vec![whole(), fragment()], vec![7]),
        (vec![whole(), sub_arc(), fragment()], vec![7, 8]),
        (vec![whole(), part(), sub_arc(), fragment()], vec![7]),
        // A leg is one the author drew, and every path-swept wall says it.
        (vec![whole(), RoleSeg::Leg(0)], vec![]),
        // A piece heads no name, so there is no whole to leave it for.
        (vec![sub_arc()], vec![]),
    ] {
        let name = name(EntityKind::Face, path);
        let matched: Vec<usize> = (0..PATTERNS.len())
            .filter(|&i| {
                NamePat::any()
                    .path(PATTERNS[i].iter().copied().map(tag))
                    .matches(&name)
            })
            .collect();
        assert_eq!(matched, want, "{:?}", name.path);
    }
}

/// **A name inside a name is matched alike, at any depth and in a set.** A
/// seam between a half turn's two pieces, one of them carried in through a
/// read, and the vertex where two such seams meet.
#[test]
fn a_whole_inside_a_seam_or_a_junction_matches_a_piece() {
    let step = StepId::new(0, 3);
    let edge = ProfileEdgeRef::Piece {
        step,
        role: PieceRole::Leg,
        member: Vec::new(),
    };
    let face = |path| name(EntityKind::Face, path);
    let wall = |q| face(vec![RoleSeg::LoftWall(Vec::new()), RoleSeg::SubArc(q)]);
    let lateral = || face(vec![RoleSeg::Lateral(edge.clone().into())]);
    let carried = |of: StableName| {
        face(vec![RoleSeg::From {
            read: editor_core::VarId::new(0, 4),
            of: of.into(),
        }])
    };
    let seam = |a: StableName, b: StableName| RoleSeg::Seam {
        a: a.into(),
        b: b.into(),
    };
    let any_wall = || NamePat::of_kind(EntityKind::Face).seg(tag(SegTag::LoftWall));
    let any_carried = || NamePat::any().seg(tag(SegTag::From).of([any_wall()]));
    let across = |sides: Vec<NamePat>| tag(SegTag::Seam).of(sides);

    let two_pieces = name(EntityKind::Edge, vec![seam(wall(0), carried(wall(1)))]);
    for (what, sides, want) in [
        ("both", vec![any_wall(), any_carried()], true),
        ("the other way round", vec![any_carried(), any_wall()], true),
        (
            "one bare wall holds one pattern",
            vec![any_wall(), any_wall()],
            false,
        ),
    ] {
        let pat = NamePat::any().seg(across(sides));
        assert_eq!(pat.matches(&two_pieces), want, "{what}");
    }

    let junction = name(
        EntityKind::Vertex,
        vec![seam(wall(0), lateral()), seam(lateral(), carried(wall(1)))],
    );
    for (what, lines, want) in [
        ("both lines", vec![any_wall(), any_carried()], true),
        ("either order", vec![any_carried(), any_wall()], true),
        ("a line is no piece", vec![any_wall()], false),
        ("one line twice", vec![any_wall(), any_wall()], false),
    ] {
        let pat = NamePat::any().path(lines.into_iter().map(|side| across(vec![side])));
        assert_eq!(pat.matches(&junction), want, "{what}");
    }
}
