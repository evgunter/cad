//! **A pattern that names a loft entity's whole matches its pieces**
//! (`names/README.md`, N1): a piece is a part of the same thing, so a
//! pattern may leave out which one a name is. A joint, a strut's end and a
//! turn are other things. An edge that the kernel ends where it turns is in
//! pieces too, and one that a later operation cuts is not left out.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, insert, len, len2, scl};
use editor_core::names::Qualifier;
use editor_core::{
    Axis3, CapEnd, DrawnPiece, EntityKind, EvalOptions, Evaluation, Formula, LoftMatch,
    LoftSection, LoftStrut, LoftStrutEnd, LoopProgram, NamePat, Node, PartEnd, PieceRole,
    ProfileDoc, ProfileEdgeRef, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget,
    RecipeNodeId, RoleSeg, SectionId, SegPat, SegTag, Selector, SplitHalf, StableName, StationMove,
    StepId, StrutId,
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
            ProgramStep::Start(len2([r, 0.0])),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([-r, 0.0])),
                b: scl(1.0 + k * 1e-14),
            }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]);
        let (d, p) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![half_disc.into()],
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
    editor_core::test_support::selected(ev, *at, &Selector::of(NamePat::of_kind(kind).path(path)))
        .len()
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
    assert_eq!(faces(&[wall, sub_arc]), 2, "the sub-arc pieces alone");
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
    let rim = vec![tag(SegTag::RimEdge).side(CapEnd::Start)];
    assert_eq!(
        count(&loft, EntityKind::Edge, rim),
        4,
        "the start cap's edges"
    );
}

/// Whether `path` spells every segment of `name`.
fn spells(name: &StableName, path: &[SegTag]) -> bool {
    name.path.len() == path.len() && name.path.iter().zip(path).all(|(s, t)| SegTag::of(s) == *t)
}

/// **Over the names three built lofts publish, a pattern matches what it
/// spells, and beside that only names with a `SubArc` or a `Between` left
/// out**: every path of up to three tags against every name.
#[test]
fn a_pattern_matches_what_it_spells_and_pieces_beside() {
    use SegTag as T;
    let tags = [
        T::LoftWall,
        T::LoftSeam,
        T::RimEdge,
        T::LoftSectionEdge,
        T::CapVertex,
        T::Between,
        T::SubArc,
        T::SubArcJoint,
        T::AtStrut,
        T::Turn,
        T::Fragment,
    ];
    let mut paths: Vec<Vec<SegTag>> = vec![Vec::new()];
    let mut longer = paths.clone();
    for _ in 0..3 {
        longer = longer
            .iter()
            .flat_map(|p| {
                tags.iter()
                    .map(move |t| p.iter().copied().chain([*t]).collect())
            })
            .collect();
        paths.extend(longer.iter().cloned());
    }
    let paths: Vec<(Vec<SegTag>, NamePat)> = paths
        .into_iter()
        .map(|path| {
            let pat = NamePat::any().path(path.iter().copied().map(tag));
            (path, pat)
        })
        .collect();
    let mut beside = 0;
    for split in [None, Some(0.1), Some(0.5)] {
        let (ev, loft) = evaluated(half_discs(split));
        let names = editor_core::test_support::selected(&ev, loft, &Selector::of(NamePat::any()));
        for name in &names {
            for (path, pat) in &paths {
                let (spelled, matched) = (spells(name, path), pat.matches(name));
                assert!(matched || !spelled, "{path:?} misses {:?}", name.path);
                if matched && !spelled {
                    beside += 1;
                    let kept: Vec<SegTag> = name.path.iter().map(SegTag::of).collect();
                    let left = |ts: &[SegTag]| -> Vec<SegTag> {
                        ts.iter()
                            .copied()
                            .filter(|t| !matches!(t, T::SubArc | T::Between))
                            .collect()
                    };
                    assert_eq!(left(&kept), left(path), "{path:?} matches {:?}", name.path);
                }
            }
        }
    }
    assert!(beside > 0);
}

/// **One operation later**, a split across the stack at `z = 1.5`: a
/// pattern of the whole wall inside a split's wrapper reaches every wall
/// (three, two of them pieces) and every section line, in each half.
#[test]
fn a_whole_inside_a_splits_names_reaches_the_pieces() {
    let (doc, loft) = half_discs(None);
    let tool = fixture::plane_on(&doc, loft, [0.0, 0.0, 1.5], [0.0, 0.0, 1.0]);
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: loft.into(),
            tool,
        },
    );
    let ev = fixture::run(&doc, &EvalOptions::default());
    let wall = || NamePat::of_kind(EntityKind::Face).seg(tag(SegTag::LoftWall));
    for half in [SplitHalf::Above, SplitHalf::Below] {
        let table = fixture::half(&ev, split, half);
        let found = |kind, t| {
            let pat = Selector::of(NamePat::of_kind(kind).seg(tag(t).of([wall()])));
            table.iter().filter(|(n, _)| pat.matches(n)).count()
        };
        assert_eq!(
            found(EntityKind::Face, SegTag::SplitFragment),
            3,
            "{half:?} walls"
        );
        assert_eq!(
            found(EntityKind::Edge, SegTag::SectionEdge),
            3,
            "{half:?} lines"
        );
    }
}

/// How far [`house`] rises.
const RISE: f64 = 4.0;

/// A house's outline under one whose roof is a valley: five seams, of which
/// the ridge's turns from convex to concave a third of the way up, where the
/// roof is level, and the other four stand upright.
fn house() -> (ProfileDoc, RecipeNodeId) {
    let outline = |ridge: f64| {
        let eaves = [(0.0, 3.0), (0.0, 0.0), (4.0, 0.0), (4.0, 3.0)];
        LoopProgram::polygon(eaves.into_iter().chain([(2.0, ridge)])).unwrap()
    };
    stacked("a-ridge-that-turns", [outline(4.0), outline(1.0)], RISE)
}

/// A loft of `loops` at v-degree 1, each `rise` above the one before it.
fn stacked<const N: usize>(
    label: &str,
    loops: [LoopProgram<Formula>; N],
    rise: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let mut doc = ProfileDoc::empty_derived(label, Tol::witness());
    let mut profiles = Vec::new();
    for loop_ in loops {
        let (d, p) = profile(doc, loop_);
        doc = d;
        profiles.push(p);
    }
    let then = (profiles[1..].iter().zip(1..))
        .map(|(&p, k)| LoftSection {
            id: None,
            profile: p.into(),
            station: vec![StationMove::Slide {
                along: Axis3::Z,
                by: len(f64::from(k) * rise),
            }],
        })
        .collect();
    insert(
        doc,
        Node::Loft {
            first: profiles[0].into(),
            first_id: None,
            then,
            matching: LoftMatch::InOrder,
            v_degree: Formula::count(1),
        },
    )
}

fn profile(doc: ProfileDoc, loop_: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![loop_.into()],
            ids: Vec::new(),
            on: None,
        }),
    )
}

/// [`house`] less a cube of side 0.4 about `at`.
fn notched(at: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
    let (doc, loft) = house();
    let (doc, base) = profile(doc, LoopProgram::rectangle(0.0, 0.0, 0.4, 0.4).unwrap());
    let (doc, cube) = insert(
        doc,
        Node::Extrude {
            profile: base.into(),
            distance: len(0.4),
            slide: editor_core::straight(),
        },
    );
    let (doc, tool) = fixture::slid(doc, loft, cube, [at[0], at[1], at[2] - 0.2]);
    insert(
        doc,
        Node::Subtract {
            from: loft.into(),
            tool: tool.into(),
        },
    )
}

/// **"Every seam of this loft" selects the seam that turns, and a cut takes
/// from the selection what it reaches, turned or not.** The kernel ends the
/// ridge where it turns, and both its pieces are selected, and not the vertex
/// between them. A cut above the turn leaves the piece below it selected. The
/// piece between the turn and the cut has an end of each kind, and goes with
/// the one past the cut, as both parts of a plain seam do.
#[test]
fn a_pattern_of_a_seam_selects_its_pieces_but_what_a_cut_reaches() {
    use EntityKind::{Edge, Vertex};
    let up = 0.7;
    let ridge = [2.0, 4.0 - 3.0 * up, RISE * up];
    for (what, body, [every, pieces, turns]) in [
        ("whole", house(), [6, 2, 1]),
        ("cut across the ridge", notched(ridge), [5, 3, 1]),
        (
            "cut across a plain seam",
            notched([0.0, 0.0, 2.0]),
            [5, 4, 1],
        ),
        ("cut across no seam", notched([2.0, 0.0, 2.0]), [6, 2, 1]),
    ] {
        let body = evaluated(body);
        let found = |kind, after: Option<SegTag>| {
            let path = core::iter::once(SegTag::LoftSeam).chain(after);
            count(&body, kind, path.map(tag).collect())
        };
        assert_eq!(found(Edge, None), every, "{what}: every seam");
        assert_eq!(
            found(Edge, Some(SegTag::Fragment)),
            pieces,
            "{what}: pieces"
        );
        assert_eq!(found(Vertex, None), 0, "{what}: no turn is a seam");
        assert_eq!(found(Vertex, Some(SegTag::Turn)), turns, "{what}: the turn");
    }
}

/// **So does a pattern of the sides of an inner section**: three circles, each
/// aside from the one below it, whose walls meet convex on one side of the
/// waist and concave on the other.
#[test]
fn a_pattern_of_an_inner_side_selects_its_pieces_where_it_turns() {
    let circle = |phase: f64| LoopProgram::circle_split(0.0, 0.0, 1.0, 4, phase).unwrap();
    let side = || tag(SegTag::LoftSectionEdge);
    for (bulge, pieces) in [(0.0, 0), (0.25, 4)] {
        let mut waist = [circle(0.0), circle(0.0), circle(0.0)];
        waist[1] = LoopProgram::circle_split(bulge, bulge, 1.0, 4, 0.0).unwrap();
        let loft = evaluated(stacked("sides-that-turn", waist, 1.0));
        let path = vec![side(), tag(SegTag::Fragment)];
        assert_eq!(count(&loft, EntityKind::Edge, path), pieces, "{bulge}");
        let whole = 4 - pieces / 2;
        let every = count(&loft, EntityKind::Edge, vec![side()]);
        assert_eq!(every, whole + pieces, "{bulge}: every side");
    }
}

/// **Whose the ends are decides whether a pattern leaves them out**: an edge's
/// own, a turn among them, and not a later operation's, nor the turn of another
/// edge. It is asked of a name inside a name alike.
#[test]
fn only_the_ends_that_an_edge_turns_at_are_left_out() {
    let seam = || vec![RoleSeg::LoftSeam(Vec::new())];
    let at = |node, kind, path| StableName {
        kind,
        node: RecipeNodeId::new(0, node),
        path,
    };
    let vertex = |path| at(9, EntityKind::Vertex, path);
    let turn = |mut edge: Vec<RoleSeg>, to| {
        edge.push(RoleSeg::Turn(to));
        vertex(edge)
    };
    use editor_core::EdgeTurnTo::{Concave, Convex};
    let foot = || {
        let strut = RoleSeg::AtStrut(StrutId::new(0, 5));
        vertex(vec![RoleSeg::SubArcJoint(1), strut])
    };
    let cut = || at(10, EntityKind::Vertex, vec![RoleSeg::OutputBody]);
    let side = || {
        vec![
            RoleSeg::LoftSectionEdge(SectionId::new(0, 3), a_side()),
            RoleSeg::SubArc(0),
        ]
    };
    let piece = |mut edge: Vec<RoleSeg>, ends: [StableName; 2]| {
        edge.push(RoleSeg::Fragment(Qualifier::Ends(ends.into())));
        at(9, EntityKind::Edge, edge)
    };
    let by = |tags: &[SegTag]| NamePat::any().path(tags.iter().copied().map(tag));
    for (what, edge, ends, found) in [
        (
            "an end and a turn",
            seam(),
            [foot(), turn(seam(), Convex)],
            true,
        ),
        (
            "two turns",
            seam(),
            [turn(seam(), Convex), turn(seam(), Concave)],
            true,
        ),
        (
            "a cut and a turn",
            seam(),
            [cut(), turn(seam(), Convex)],
            false,
        ),
        ("an end and a cut", seam(), [foot(), cut()], false),
        ("two cuts", seam(), [cut(), cut()], false),
        ("no turn", seam(), [foot(), foot()], false),
        (
            "another edge's turn",
            seam(),
            [foot(), turn(side(), Convex)],
            false,
        ),
        (
            "a side's piece",
            side(),
            [foot(), turn(side(), Convex)],
            true,
        ),
        (
            "a side's turn left short",
            side(),
            [foot(), turn(seam(), Convex)],
            false,
        ),
    ] {
        let head = SegTag::of(&edge[0]);
        let name = piece(edge, ends);
        assert_eq!(by(&[head]).matches(&name), found, "{what}");
        assert!(by(&name.path.iter().map(SegTag::of).collect::<Vec<_>>()).matches(&name));
        let band = at(11, EntityKind::Edge, vec![RoleSeg::BandCut(name.into())]);
        let inside = NamePat::any().seg(tag(SegTag::BandCut).of([by(&[head])]));
        assert_eq!(inside.matches(&band), found, "{what}, inside a name");
    }
}

/// A piece of a drawn profile.
fn a_side() -> ProfileEdgeRef {
    ProfileEdgeRef::Piece {
        step: StepId::new(0, 3),
        role: PieceRole::Leg,
        member: Vec::new(),
    }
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
        (vec![whole(), part(), sub_arc()], vec![0, 1, 2, 3]),
        (vec![whole(), joint()], vec![4]),
        (vec![whole(), part(), joint()], vec![4]),
        (vec![whole(), RoleSeg::AtStrut(StrutId::new(0, 5))], vec![5]),
        (vec![whole(), turn()], vec![6]),
        (vec![whole(), joint(), turn()], vec![]),
        (vec![whole(), sub_arc(), turn()], vec![6]),
        (vec![whole(), fragment()], vec![7]),
        (vec![whole(), sub_arc(), fragment()], vec![7, 8]),
        (vec![whole(), part(), sub_arc(), fragment()], vec![7, 8]),
        // Every path-swept wall says its leg, so there is no whole beside it.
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
    let edge = a_side();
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

/// **A pattern of a seam, or of a set of flush edges, finds each stretch of it**,
/// since such an edge states its ends wherever another shares its line. One that
/// states the ends finds the stretches alone. A section line is not left out so:
/// its pattern finds the lines that nothing divides.
#[test]
fn a_pattern_of_a_seam_finds_each_stretch_of_it() {
    let name = |kind, path| StableName {
        kind,
        node: RecipeNodeId::new(0, 9),
        path,
    };
    let face = |path| name(EntityKind::Face, path);
    let edge = |line: &RoleSeg, ends: Option<u64>| {
        let mut path = vec![line.clone()];
        if let Some(at) = ends {
            let end = |i| StableName {
                kind: EntityKind::Vertex,
                node: RecipeNodeId::new(0, i),
                path: vec![RoleSeg::OutputBody],
            };
            let ends = vec![end(at), end(at + 1)];
            path.push(RoleSeg::Fragment(Qualifier::Ends(ends)));
        }
        name(EntityKind::Edge, path)
    };
    let top = face(vec![editor_core::test_support::synthetic_cap(CapEnd::End)]);
    let wall = face(vec![RoleSeg::LoftWall(Vec::new())]);
    let seam = RoleSeg::Seam {
        a: top.clone().into(),
        b: wall.into(),
    };
    let rim = |i| StableName {
        kind: EntityKind::Edge,
        node: RecipeNodeId::new(0, i),
        path: vec![RoleSeg::OutputBody],
    };
    let set = RoleSeg::Merged(vec![rim(1), rim(2)]);
    let section = RoleSeg::SectionEdge { face: top.into() };

    let by = |tags: &[SegTag]| {
        NamePat::of_kind(EntityKind::Edge).path(tags.iter().copied().map(SegPat::tag))
    };
    for (line, tag, stretches) in [
        (&seam, SegTag::Seam, true),
        (&set, SegTag::Merged, true),
        (&section, SegTag::SectionEdge, false),
    ] {
        let (whole, one, other) = (edge(line, None), edge(line, Some(20)), edge(line, Some(30)));
        let bare = by(&[tag]);
        assert!(bare.matches(&whole), "{tag:?}");
        assert_eq!(bare.matches(&one), stretches, "{tag:?}");
        assert_eq!(bare.matches(&other), stretches, "{tag:?}");
        let ends = by(&[tag, SegTag::Fragment]);
        assert!(!ends.matches(&whole), "{tag:?}");
        assert!(ends.matches(&one) && ends.matches(&other), "{tag:?}");
    }
    // The two walls are asked for alike, stretch or no.
    let cap = NamePat::any().seg(SegPat::tag(SegTag::Cap));
    let loft = NamePat::any().seg(SegPat::tag(SegTag::LoftWall));
    let pat = NamePat::any().seg(SegPat::tag(SegTag::Seam).of([cap.clone(), loft]));
    assert!(pat.matches(&edge(&seam, Some(20))));
    let pat = NamePat::any().seg(SegPat::tag(SegTag::Seam).of([cap.clone(), cap]));
    assert!(!pat.matches(&edge(&seam, Some(20))));
}
