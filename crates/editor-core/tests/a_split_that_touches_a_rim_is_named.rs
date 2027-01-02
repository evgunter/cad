//! **A split whose plane touches a cylinder's rim and does not cross it is
//! named** (`names/README.md`, Vertices): the rim lies on one side of the
//! plane, so the half that holds it says that the touch is `Inside`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{FRAC_PI_2, PI};

use editor_core::appearance::{Attr, Rgba8};
use editor_core::names::{Entry, Sense};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::test_support::{axes_at, evaluate, in_world, len, len2, moves_at, scl};
use editor_core::{
    CancelToken, DocEdit, EntityKind, EvalOptions, Evaluation, Formula, LoopProgram, Node, Operand,
    ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId,
    Resolution, RoleSeg, RunCtx, SplitHalf, StableName,
};
use geom_core::Tol;

use crate::fixture::{half, insert, step};

/// How the cylinder's bottom rim is made.
#[derive(Clone, Copy, Debug)]
enum Rim {
    /// One closed edge: a full revolve, its seam at the azimuth given.
    Closed(f64),
    /// Two arcs that meet at azimuths 0 and pi: an extruded disc.
    TwoArcs,
    /// One open arc on `y >= 0`: an extruded half disc.
    Open,
}

/// The rims whose own vertices stand clear of every touch of [`POSES`]. The
/// second closed one has its seam where some of the planes cut the wall.
const RIMS: [Rim; 4] = [
    Rim::Closed(PI),
    Rim::Closed(FRAC_PI_2),
    Rim::TwoArcs,
    Rim::Open,
];

/// The lean off the wall's tangent plane and the azimuth of each touch.
const POSES: [[f64; 2]; 6] = [
    [1e-3, 0.4],
    [1e-3, 2.2],
    [0.1, 0.4],
    [0.3, 2.2],
    [0.7, 0.4],
    [0.3, 1.0],
];

fn profile(doc: ProfileDoc, outline: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![outline.into()],
            ids: Vec::new(),
            on: None,
        }),
    )
}

/// The cylinder of radius 1 about `z`, from the height `foot` up by `height`,
/// standing in the world.
fn rod(doc: ProfileDoc, rim: Rim, foot: f64, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let foot = [0.0, 0.0, foot];
    let flat = axes_at(foot, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let outline = match rim {
        Rim::Closed(seam) => {
            let outline = [(0.0, 0.0), (1.0, 0.0), (1.0, height), (0.0, height)];
            let (doc, section) = profile(doc, LoopProgram::polygon(outline).unwrap());
            let turn = Formula::turn_over(1).unwrap();
            let up = crate::fixture::along_y();
            let (doc, rod) = insert(
                doc,
                crate::fixture::revolve_about(section, (0.0, 0.0), up, turn),
            );
            let (s, c) = seam.sin_cos();
            let at = axes_at(foot, [c, s, 0.0], [0.0, 0.0, 1.0]);
            return in_world(doc, Operand::output(rod, 0), &at, Tol::witness());
        }
        Rim::TwoArcs => LoopProgram::Circle {
            centre: [len(0.0), len(0.0)].into(),
            radius: len(1.0),
        },
        Rim::Open => half_disc(),
    };
    let (doc, section) = profile(doc, outline);
    let (doc, rod) = insert(
        doc,
        Node::Extrude {
            profile: section.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    );
    in_world(doc, rod, &flat, Tol::witness())
}

/// The split of [`rod`] by the plane that touches its bottom rim at azimuth
/// `phi` and leans `psi` off the wall's tangent plane there. `Above` is the
/// sliver.
fn touched(rim: Rim, [psi, phi]: [f64; 2]) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a_rim_touched", Tol::witness());
    let (doc, rod) = rod(doc, rim, 0.0, 1.0);
    split_at_the_touch(doc, rod, 1.0, [psi, phi])
}

/// The split of `target` by the plane that touches the circle of `radius`
/// about `z` on `z = 0`, at azimuth `phi`, and leans `psi` off the upright
/// plane there.
fn split_at_the_touch(
    doc: ProfileDoc,
    target: RecipeNodeId,
    radius: f64,
    [psi, phi]: [f64; 2],
) -> (ProfileDoc, RecipeNodeId) {
    let ((sp, cp), (sf, cf)) = (psi.sin_cos(), phi.sin_cos());
    // The rim's tangent, and the line down the lean: their cross product is
    // the normal, which leaves the wall and leans up.
    let on = [radius * cf, radius * sf, 0.0];
    let at = axes_at(on, [-sf, cf, 0.0], [-sp * cf, -sp * sf, cp]);
    let placed = editor_core::Placed::of(&doc, Vec::new(), moves_at(&at));
    let world = Operand::Var(editor_core::VarId::WORLD);
    let (doc, datum) = insert(doc, Node::datum(world, placed.bundle()));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    insert(
        doc,
        Node::Split {
            target: target.into(),
            tool: RoleRead::through(Operand::Var(frame), PoseRole::Xy),
        },
    )
}

/// The half of the unit disc on `y >= 0`, its rim one open arc.
fn half_disc() -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        ProgramStep::Start(len2([1.0, 0.0]).into()),
        ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: ProgramTarget::Point(len2([-1.0, 0.0]).into()),
            b: scl(1.0),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}

fn run(doc: &ProfileDoc, node: RecipeNodeId) -> Evaluation<f64> {
    let ev = evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    if let Some(e) = ev.node_error(node) {
        panic!("it builds and names: {}", e.kind);
    }
    ev
}

/// The names of `side`'s half, none of them tied.
fn names(ev: &Evaluation<f64>, split: RecipeNodeId, side: SplitHalf) -> Vec<StableName> {
    let rows = half(ev, split, side).iter();
    rows.map(|(name, entry)| {
        assert!(matches!(entry, Entry::Unique(_)), "tied: {name}");
        name.clone()
    })
    .collect()
}

/// How many of `names` are vertices that touch the plane from inside, that
/// touch it from outside, and that are the operand's own corner on it.
fn on_the_plane(names: &[StableName]) -> [usize; 3] {
    let mut found = [0; 3];
    for name in names {
        match name.path.first() {
            Some(RoleSeg::CrossingVertex { sense, .. }) => match sense {
                Sense::Inside => found[0] += 1,
                Sense::Outside => found[1] += 1,
                _ => {}
            },
            Some(RoleSeg::OnToolVertex { .. }) => found[2] += 1,
            _ => {}
        }
    }
    found
}

/// **A touch between a rim's vertices is a vertex of the half that holds
/// the rim, `Inside` it**, however the rim is made. The sliver has none: its
/// section runs through the touch as one edge. *Breaks if* a touch is read as
/// a crossing, or a rim that closes at the touch is not seen to pass it.
#[test]
fn a_touch_is_inside_the_half_that_holds_the_rim() {
    for pose in POSES {
        for rim in RIMS {
            let (doc, split) = touched(rim, pose);
            let ev = run(&doc, split);
            let found = [SplitHalf::Below, SplitHalf::Above]
                .map(|side| on_the_plane(&names(&ev, split, side)));
            assert_eq!(found, [[1, 0, 0], [0; 3]], "{rim:?} at {pose:?}");
        }
    }
}

/// **A plane that touches both rims touches each from inside its own half**:
/// on a slant from the foot to the head opposite, wherever the seam stands.
/// Where the plane passes a rim's own vertex, the touch is that vertex.
/// *Breaks if* a half names the other's touch, or none.
#[test]
fn a_slant_that_touches_both_rims_is_named_in_both_halves() {
    let across = 2.0_f64.atan2(1.0);
    for (rim, foot, head) in [
        (Rim::Closed(0.0), [0, 0, 1], [1, 0, 0]),
        (Rim::Closed(PI), [1, 0, 0], [0, 0, 1]),
        (Rim::Closed(FRAC_PI_2), [1, 0, 0], [1, 0, 0]),
        (Rim::Closed(1.3), [1, 0, 0], [1, 0, 0]),
        (Rim::TwoArcs, [0, 0, 1], [0, 0, 1]),
    ] {
        for (azimuth, below, above) in [(0.0, foot, head), (PI, head, foot)] {
            let (doc, split) = touched(rim, [across, azimuth]);
            let ev = run(&doc, split);
            let found = [SplitHalf::Below, SplitHalf::Above]
                .map(|side| on_the_plane(&names(&ev, split, side)));
            assert_eq!(found, [below, above], "{rim:?} touched at {azimuth}");
        }
    }
}

/// The block over `x`, `y` and `z`, standing in the world.
fn block(doc: ProfileDoc, [x, y, z]: [(f64, f64); 3]) -> (ProfileDoc, RecipeNodeId) {
    let outline = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    let (doc, section) = profile(doc, LoopProgram::polygon(outline).unwrap());
    let (doc, block) = insert(
        doc,
        Node::Extrude {
            profile: section.into(),
            distance: len(z.1 - z.0),
            slide: editor_core::straight(),
        },
    );
    let flat = axes_at([0.0, 0.0, z.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    in_world(doc, block, &flat, Tol::witness())
}

/// The square block of side 4 and height 1 about `z`, bored through by
/// [`rod`].
fn bored(doc: ProfileDoc, rim: Rim) -> (ProfileDoc, RecipeNodeId) {
    let (doc, block) = block(doc, [(-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0)]);
    let (doc, tool) = rod(doc, rim, -0.5, 2.0);
    insert(
        doc,
        Node::Subtract {
            from: block.into(),
            tool: editor_core::Bodies::spelled(vec![Operand::Node(tool).into()]),
        },
    )
}

/// The half of [`bored`] that a plane touching the bore's foot pinches there,
/// two vertices with a name each, and `others` beside it.
fn pinched_beside(doc: ProfileDoc, others: &[[(f64, f64); 3]]) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let (doc, whole) = bored(doc, Rim::TwoArcs);
    let (doc, split) = split_at_the_touch(doc, whole, 1.0, [0.3, 0.4]);
    let pinched = Operand::output(split, SplitHalf::Below.port());
    let here = axes_at([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (mut doc, half) = in_world(doc, pinched, &here, Tol::witness());
    let mut members = vec![half];
    for &spans in others {
        let (next, other) = block(doc, spans);
        doc = next;
        members.push(other);
    }
    (doc, members)
}

/// A block sunk in the far side of [`bored`], and a peg in a corner of its
/// bottom.
const SUNK: [(f64, f64); 3] = [(-2.5, -1.5), (-0.5, 0.5), (0.2, 0.8)];
const PEG: [(f64, f64); 3] = [(-1.8, -1.4), (-1.8, -1.4), (-0.5, 0.5)];

/// A pinched half and one body clear of its pinch, by what the body is.
pub(crate) const PINCHED_AND_ONE: [(&str, crate::name_invariance::Members); 4] = [
    ("a block sunk in the far side", |doc| {
        pinched_beside(doc, &[SUNK])
    }),
    ("a peg in a far corner", |doc| pinched_beside(doc, &[PEG])),
    ("a block apart", |doc| {
        pinched_beside(doc, &[[(-7.0, -6.0), (-0.5, 0.5), (0.0, 1.0)]])
    }),
    ("a plate on the top", |doc| {
        pinched_beside(doc, &[[(-3.0, 3.0), (-3.0, 3.0), (1.0, 1.5)]])
    }),
];

/// A pinched half, a block sunk in its far side and a peg in its bottom, both
/// clear of the pinch and of each other.
pub(crate) fn pinched_and_clear(doc: ProfileDoc) -> (ProfileDoc, Vec<RecipeNodeId>) {
    pinched_beside(doc, &[SUNK, PEG])
}

/// A pinched half and two blocks that hold the pinch inside.
pub(crate) fn pinched_and_held(doc: ProfileDoc) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let inner = [(-1.5, 1.5), (-1.4, 1.4), (-0.3, 0.4)];
    let outer = [(-1.7, 1.7), (-1.6, 1.6), (-0.4, 0.6)];
    pinched_beside(doc, &[inner, outer])
}

/// **A pinched half cut by two tools keeps a name for each cusp**, in both
/// orders of the tools. *Breaks if* a vertex of the result is read as the
/// half's two at once, since both stand at its point.
#[test]
fn a_pinched_half_less_two_notches_keeps_its_cusps() {
    for swapped in [false, true] {
        let doc = ProfileDoc::empty_derived("a_pinched_half_cut", Tol::witness());
        let (doc, members) = pinched_and_clear(doc);
        let [half, mut tools @ ..] = [members[0], members[1], members[2]];
        if swapped {
            tools.reverse();
        }
        let (doc, cut) = insert(
            doc,
            Node::Subtract {
                from: half.into(),
                tool: editor_core::Bodies::spelled(
                    tools.map(|tool| Operand::Node(tool).into()).to_vec(),
                ),
            },
        );
        let ev = run(&doc, cut);
        let table = ev.output_var(cut, 0).and_then(|var| ev.table(var));
        let table = table.expect("the cut has a table");
        let cusps = table.iter().filter(|(name, entry)| {
            let said = format!("{name:?}");
            let foot = said.contains("CrossingVertex") && said.contains("Cap(Start,");
            foot && name.kind == EntityKind::Vertex && matches!(entry, Entry::Unique(_))
        });
        assert_eq!(cusps.count(), 2, "swapped: {swapped}");
    }
}

/// The senses of `side`'s crossings of the bore's foot, each with how many
/// vertices hold it: the crossings of a seam that runs along the block's
/// bottom, its other seam being the bore's head.
fn at_the_foot(ev: &Evaluation<f64>, split: RecipeNodeId, side: SplitHalf) -> Vec<(Sense, usize)> {
    let rows = half(ev, split, side).iter();
    rows.filter_map(|(name, entry)| match name.path.first() {
        Some(RoleSeg::CrossingVertex { edge, sense })
            if matches!(edge.path.first(), Some(RoleSeg::Seam { .. }))
                && format!("{edge:?}").contains("Cap(Start,") =>
        {
            let held = match entry {
                Entry::Unique(_) => 1,
                Entry::Tied(held) => held.len(),
            };
            Some((sense.clone(), held))
        }
        _ => None,
    })
    .collect()
}

/// **A plane that touches a bore's foot and leans into the bore crosses it
/// at two cusps of the half that holds it**: the half is pinched there, and
/// the rim runs whole from one cusp round to the other, so each holds one
/// side of the touch and the two names differ. The other half touches the
/// rim from outside, at one vertex. The cusps' names are those of the two
/// crossings where the plane stands a little further in. *Breaks if* a rim
/// joined back whole from cusp to cusp is not read at its ends, or against
/// the rim's way, or the touch is confirmed by one vertex alone.
#[test]
fn a_touch_on_a_bores_rim_is_two_cusps_with_a_name_each() {
    for rim in RIMS {
        for [lean, azimuth] in [[0.05, 0.4], [0.3, 0.4], [0.3, 1.0], [0.7, 2.2]] {
            let at = format!("{rim:?}, a lean of {lean} at {azimuth}");
            let doc = ProfileDoc::empty_derived("a_bore_touched", Tol::witness());
            let (doc, block) = bored(doc, rim);
            let (doc, split) = split_at_the_touch(doc, block, 1.0, [lean, azimuth]);
            let ev = run(&doc, split);
            let cusps = at_the_foot(&ev, split, SplitHalf::Below);
            let entering: Vec<_> = cusps
                .iter()
                .map(|(sense, held)| match sense {
                    Sense::Through { entering } if *held == 1 => entering,
                    _ => panic!("{at}: a cusp says {sense:?}, held by {held}"),
                })
                .collect();
            let [one, other] = entering.as_slice() else {
                panic!("{at}: {cusps:?}")
            };
            assert_ne!(one, other, "{at}: the rim enters by one face at each");
            let outside = at_the_foot(&ev, split, SplitHalf::Above);
            assert_eq!(outside, [(Sense::Outside, 1)], "{at}");
            if lean != 0.7 {
                continue;
            }
            let doc = ProfileDoc::empty_derived("a_bore_touched", Tol::witness());
            let (doc, block) = bored(doc, rim);
            let (doc, further_in) = split_at_the_touch(doc, block, 0.95, [lean, azimuth]);
            let ev = run(&doc, further_in);
            let crossings = at_the_foot(&ev, further_in, SplitHalf::Below);
            assert_eq!(cusps, crossings, "{at}, beside a plane further in");
        }
    }
}

/// **A touch from outside is two vertices of the other half, tied**: the
/// plane touches the foot of a boss on a plate and leans over the boss, so
/// the half above it is pinched there, into the plate on one side of the
/// touch and the boss on the other. The half below holds the foot's rim on
/// both sides, `Inside`. *Breaks if* a half that holds no piece of the rim
/// refuses beside one that holds both.
#[test]
fn a_touch_at_a_bosss_foot_is_outside_the_pinched_half() {
    for lean in [0.3, 0.9] {
        let doc = ProfileDoc::empty_derived("a_boss_touched", Tol::witness());
        let flat = |z| axes_at([0.0, 0.0, z], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let square = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
        let mut members = Vec::new();
        let mut doc = doc;
        for (outline, z, height) in [
            (LoopProgram::polygon(square).unwrap(), -0.5, 0.5),
            (
                LoopProgram::Circle {
                    centre: [len(0.0), len(0.0)].into(),
                    radius: len(0.5),
                },
                0.0,
                1.0,
            ),
        ] {
            let (with, section) = profile(doc, outline);
            let (with, solid) = insert(
                with,
                Node::Extrude {
                    profile: section.into(),
                    distance: len(height),
                    slide: editor_core::straight(),
                },
            );
            let (with, placed) = in_world(with, solid, &flat(z), Tol::witness());
            members.push(Operand::Node(placed).into());
            doc = with;
        }
        let members = editor_core::Bodies::spelled(members);
        let (doc, stood) = insert(doc, Node::Union { members });
        let (doc, split) = split_at_the_touch(doc, stood, 0.5, [lean, 0.4]);
        let ev = run(&doc, split);
        let touches = [SplitHalf::Below, SplitHalf::Above].map(|side| {
            let mut found: Vec<(Sense, usize)> = half(&ev, split, side)
                .iter()
                .filter_map(|(name, entry)| match name.path.first() {
                    Some(RoleSeg::CrossingVertex { sense, .. })
                        if matches!(sense, Sense::Inside | Sense::Outside) =>
                    {
                        let held = match entry {
                            Entry::Unique(_) => 1,
                            Entry::Tied(held) => held.len(),
                        };
                        Some((sense.clone(), held))
                    }
                    _ => None,
                })
                .collect();
            found.sort();
            found
        });
        assert_eq!(
            touches,
            [vec![(Sense::Inside, 1)], vec![(Sense::Outside, 2)]],
            "a lean of {lean}"
        );
    }
}

/// `name`'s kind and the first words of its path's segments: its shape,
/// whatever nodes and steps it cites.
fn shape(name: &StableName) -> String {
    let word = |seg: &RoleSeg| {
        let text = format!("{seg:?}");
        let end = text.find(|c: char| !c.is_alphanumeric());
        text[..end.unwrap_or(text.len())].to_owned()
    };
    let path: Vec<String> = name.path.iter().map(word).collect();
    format!("{:?} {}", name.kind, path.join("/"))
}

/// **What the plane draws is named in one shape however the rim is made**:
/// every name of the sliver, and in the rim's half the section's face, its
/// edges and the crossings.
#[test]
fn a_whole_disc_and_a_half_disc_give_the_section_names_of_one_shape() {
    let drawn = |rim| {
        let (doc, split) = touched(rim, [0.3, 2.2]);
        let ev = run(&doc, split);
        [SplitHalf::Below, SplitHalf::Above].map(|side| {
            let drawn = names(&ev, split, side).into_iter().filter(|name| {
                side == SplitHalf::Above
                    || matches!(
                        name.path.first(),
                        Some(
                            RoleSeg::SectionFace
                                | RoleSeg::SectionEdge { .. }
                                | RoleSeg::CrossingVertex { .. }
                        )
                    )
            });
            let mut shapes: Vec<_> = drawn.map(|name| shape(&name)).collect();
            shapes.sort();
            shapes
        })
    };
    let open = drawn(Rim::Open);
    for rim in [Rim::Closed(0.0), Rim::TwoArcs] {
        assert_eq!(drawn(rim), open, "{rim:?} beside a half disc");
    }
}

/// **A touch at the rim's own vertex is that vertex on the plane**, and no
/// crossing of the rim: where two arcs meet, and where a revolve's seam
/// ends.
#[test]
fn a_touch_at_the_rims_own_vertex_is_that_vertex() {
    for rim in [Rim::TwoArcs, Rim::Closed(0.0)] {
        let (doc, split) = touched(rim, [0.3, 0.0]);
        let ev = run(&doc, split);
        let found =
            [SplitHalf::Below, SplitHalf::Above].map(|side| on_the_plane(&names(&ev, split, side)));
        assert_eq!(found, [[0, 0, 1], [0; 3]], "{rim:?}");
    }
}

/// **Each piece's name reads again in the saved document**: every name of
/// both halves resolves after it is reopened, and the paint on each face is
/// still there.
#[test]
fn every_name_of_a_touched_rims_halves_reads_after_a_reopen() {
    let tol = Tol::witness();
    for rim in RIMS {
        let (mut doc, split) = touched(rim, [0.3, 2.2]);
        let ev = run(&doc, split);
        let halves = [SplitHalf::Below, SplitHalf::Above].map(|side| {
            let body = doc.output(split, side.port()).unwrap();
            (body, names(&ev, split, side))
        });
        for (body, names) in &halves {
            for name in names.iter().filter(|n| n.kind == EntityKind::Face) {
                let paint = DocEdit::SetAppearance {
                    body: *body,
                    name: name.clone(),
                    attr: Attr::Color(Rgba8::opaque(9, 8, 7)),
                };
                doc = step(doc, paint).0;
            }
        }
        let text = editor_core::persist::save(&doc, tol).unwrap();
        let opened = editor_core::persist::load(&text, tol).unwrap();
        let ev = run(&opened, split);
        let ctx = RunCtx {
            doc: &opened,
            eval: &ev,
        };
        for (body, names) in &halves {
            for name in names {
                let read = editor_core::resolve(ctx, *body, name).unwrap();
                assert!(matches!(read, Resolution::Resolved(_)), "{name}: {read:?}");
                let painted = opened.appearance_of(*body, name).is_some();
                assert_eq!(painted, name.kind == EntityKind::Face, "{name}");
            }
        }
    }
}
