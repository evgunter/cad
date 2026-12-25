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
            loops: vec![outline],
            ids: Vec::new(),
            on: None,
        }),
    )
}

/// The cylinder of radius 1 and height 1 about `z`, standing in the world.
fn rod(doc: ProfileDoc, rim: Rim) -> (ProfileDoc, RecipeNodeId) {
    let flat = axes_at([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let outline = match rim {
        Rim::Closed(seam) => {
            let outline = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            let (doc, section) = profile(doc, LoopProgram::polygon(outline).unwrap());
            let turn = Formula::turn_over(1).unwrap();
            let up = crate::fixture::along_y();
            let (doc, rod) = insert(
                doc,
                crate::fixture::revolve_about(section, (0.0, 0.0), up, turn),
            );
            let (s, c) = seam.sin_cos();
            let at = axes_at([0.0; 3], [c, s, 0.0], [0.0, 0.0, 1.0]);
            return in_world(doc, Operand::output(rod, 0), &at, Tol::witness());
        }
        Rim::TwoArcs => LoopProgram::Circle {
            centre: [len(0.0), len(0.0)],
            radius: len(1.0),
        },
        Rim::Open => half_disc(),
    };
    let (doc, section) = profile(doc, outline);
    let (doc, rod) = insert(
        doc,
        Node::Extrude {
            profile: section.into(),
            distance: len(1.0),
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
    let (doc, rod) = rod(doc, rim);
    let ((sp, cp), (sf, cf)) = (psi.sin_cos(), phi.sin_cos());
    // The rim's tangent, and the line down the lean: their cross product is
    // the normal, which leaves the wall and leans up.
    let at = axes_at([cf, sf, 0.0], [-sf, cf, 0.0], [-sp * cf, -sp * sf, cp]);
    let placed = editor_core::Placed::of(&doc, Vec::new(), moves_at(&at));
    let world = Operand::Var(editor_core::VarId::WORLD);
    let (doc, datum) = insert(doc, Node::datum(world, placed.bundle()));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    insert(
        doc,
        Node::Split {
            target: rod.into(),
            tool: RoleRead::through(Operand::Var(frame), PoseRole::Xy),
        },
    )
}

/// The half of the unit disc on `y >= 0`, its rim one open arc.
fn half_disc() -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        ProgramStep::At(len2([1.0, 0.0])),
        ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: ProgramTarget::Point(len2([-1.0, 0.0])),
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
/// crossing of the rim. A closed rim's vertex is a convention, so there the
/// touch is the rim's.
#[test]
fn a_touch_at_the_rims_own_vertex_is_that_vertex_where_it_is_a_corner() {
    for (rim, below) in [(Rim::TwoArcs, [0, 0, 1]), (Rim::Closed(0.0), [1, 0, 0])] {
        let (doc, split) = touched(rim, [0.3, 0.0]);
        let ev = run(&doc, split);
        let found =
            [SplitHalf::Below, SplitHalf::Above].map(|side| on_the_plane(&names(&ev, split, side)));
        assert_eq!(found, [below, [0; 3]], "{rim:?}");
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
