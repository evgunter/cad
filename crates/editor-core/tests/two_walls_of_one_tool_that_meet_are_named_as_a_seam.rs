//! **An edge of a result between two faces of one operand, along no edge that
//! they share, is named from its two faces, as a seam is**, whatever the
//! operation (`names/README.md`, Edges). A lump of wedges that touch along a line
//! holds two edges on that line and shares neither, so where a slab is cut by it
//! the two walls left on either side of the line meet in such an edge: the crest of
//! a ridge between two grooves.
//!
//! The crest's ends are named as any seam's are. An end inside the slab is a corner
//! of a wedge. Where the wedges run out of the slab, its cap crosses their two edges,
//! which are flush on one line.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::body_of;
use crate::emit_boolean_vertex_keys::named_geometry;
use crate::fixture::{self, Recorder, len, run};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::names::{EntityKey, Entry};
use editor_core::resolve::VerdictVector;
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, EntityKind, EvalOptions, Evaluation, Formula, FreeValue,
    FreeVar, LoopProgram, NamingError, Node, NodeErrorKind, ProfileDoc, ProfileProgram,
    RecipeNodeId, RoleSeg, SeamVertexShape, StableName, UnitSym, VarDecl, VarId, VarName,
};
use geom_core::{RigidMotion, Vec3};

/// A prism's section, and where it runs from and to along the line.
type Prism = (&'static [(f64, f64)], (f64, f64));

/// The line `x = 2, y = 1` of the slab's top.
const LINE: (f64, f64) = (2.0, 1.0);
/// A wedge on the line, through the slab's top.
const CROSS: &[(f64, f64)] = &[LINE, (1.5, 1.5), (1.5, 0.5)];
/// One on the line's other side, flush under the slab's top.
const FLUSH: &[(f64, f64)] = &[LINE, (2.5, 0.5), (2.5, 1.0)];
/// One on that side, through the slab's top.
const AHEAD: &[(f64, f64)] = &[LINE, (2.5, 0.5), (2.5, 1.5)];
/// All about the line but a right angle under it.
const AROUND: &[(f64, f64)] = &[LINE, (2.5, 0.5), (2.5, 1.5), (1.5, 1.5), (1.5, 0.5)];
/// The slab's section.
const SLAB: &[(f64, f64)] = &[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];
/// The slab, from 0 to 6 along the line.
const ONE_SLAB: &[Prism] = &[(SLAB, (0.0, 6.0))];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    /// The slab less the lump.
    Less,
    /// The two together.
    And,
}

/// A slab and a lump, the lump the union of its wedges.
struct Cut {
    doc: ProfileDoc,
    /// `s`, zero at the nominal, which every wedge's length is longer by.
    s: VarId,
    lump: RecipeNodeId,
    wedges: Vec<BodyRead<Formula>>,
    out: RecipeNodeId,
}

fn prism(r: &mut Recorder, section: &[(f64, f64)], long: Formula) -> RecipeNodeId {
    let outline = LoopProgram::polygon(section.iter().copied()).unwrap();
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![outline.into()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: long,
        slide: editor_core::straight(),
    })
}

/// `op` of the slab of `slab`'s blocks and the lump of `wedges`, `s` over `0 ± half`.
fn cut(slab: &[Prism], wedges: &[Prism], op: Op, half: f64) -> Cut {
    let mut r = Recorder::new();
    let node = r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(uniform(half)),
        }),
    });
    assert!(node.is_none(), "a variable is no node");
    let longer = || Formula::named(VarName::from_static("s"), Dimension::Length);
    let along = |z| RigidMotion::translation(Vec3::new(0.0, 0.0, z)).unwrap();
    let first = prism(&mut r, slab[0].0, len(slab[0].1.1));
    let mut blocks: Vec<BodyRead<Formula>> = vec![first.into()];
    for (section, (from, to)) in &slab[1..] {
        let block = prism(&mut r, section, len(to - from));
        blocks.push(r.against(first, block, &along(*from)).into());
    }
    let slab: BodyRead<Formula> = match &blocks[..] {
        [one] => one.clone(),
        _ => r
            .insert(Node::Union {
                members: Bodies::spelled(blocks),
            })
            .into(),
    };
    let wedges: Vec<BodyRead<Formula>> = wedges
        .iter()
        .map(|(section, (from, to))| {
            let long = Formula::add(len(to - from), longer()).unwrap();
            let wedge = prism(&mut r, section, long);
            r.against(first, wedge, &along(*from)).into()
        })
        .collect();
    let lump = r.insert(Node::Union {
        members: Bodies::spelled(wedges.clone()),
    });
    let out = r.insert(match op {
        Op::Less => Node::Subtract {
            from: slab,
            tool: Bodies::spelled(vec![lump.into()]),
        },
        Op::And => Node::Union {
            members: Bodies::spelled(vec![slab, lump.into()]),
        },
    });
    let s = r.doc.var_named("s").expect("declared above");
    Cut {
        doc: r.doc,
        s,
        lump,
        wedges,
        out,
    }
}

/// Every name of `cut`'s result beside where it stands, checked to be the same with
/// the lump's wedges listed the other way round.
#[track_caller]
fn named_alike_in_both_orders(cut: &Cut) -> Evaluation<f64> {
    let ev = run(&cut.doc, &EvalOptions::default());
    let (turned, _) = fixture::step(
        cut.doc.clone(),
        DocEdit::SetMembers {
            node: cut.lump,
            members: Bodies::spelled(cut.wedges.iter().rev().cloned().collect()),
        },
    );
    let turned = run(&turned, &EvalOptions::default());
    assert_eq!(
        named_geometry(&ev, cut.out),
        named_geometry(&turned, cut.out),
        "the names follow the order of the wedges"
    );
    ev
}

/// Each edge of the result on the line, as where it runs from and to and its name,
/// and each vertex there with its own.
#[expect(clippy::type_complexity, reason = "two lists of rows")]
fn on_the_line(
    ev: &Evaluation<f64>,
    out: RecipeNodeId,
) -> (Vec<((f64, f64), StableName)>, Vec<(f64, StableName)>) {
    let body = body_of(ev, out);
    let at = |v| {
        let p = fixture::point(&body, v);
        ((p.x, p.y) == LINE).then_some(p.z)
    };
    let (mut edges, mut vertices) = (Vec::new(), Vec::new());
    for (name, entry) in fixture::table(ev, out).iter() {
        // A tie is of two cells that nothing tells apart, and none is on the line.
        let Entry::Unique(held) = entry else {
            continue;
        };
        match held.key {
            EntityKey::Edge(e) => {
                if let [Some(p), Some(q)] = fixture::ends(&body, e).map(at) {
                    edges.push(((p.min(q), p.max(q)), name.clone()));
                }
            }
            EntityKey::Vertex(v) => vertices.extend(at(v).map(|z| (z, name.clone()))),
            EntityKey::Face(_) | EntityKey::Body => {}
        }
    }
    edges.sort_by(|x, y| x.0.0.total_cmp(&y.0.0));
    vertices.sort_by(|x, y| x.0.total_cmp(&y.0));
    (edges, vertices)
}

/// The segment that `name` is made of first.
#[track_caller]
fn head(name: &StableName) -> &RoleSeg {
    name.path.first().expect("a name has a segment")
}

/// The one edge of the result on the line runs `along` and is the seam of two walls.
#[track_caller]
fn one_crest(cut: &Cut, along: (f64, f64)) -> Vec<(f64, StableName)> {
    let ev = named_alike_in_both_orders(cut);
    let (edges, ends) = on_the_line(&ev, cut.out);
    let [(got, name)] = &edges[..] else {
        panic!("one crest: {edges:?}");
    };
    assert_eq!(*got, along);
    let RoleSeg::Seam { a, b } = head(name) else {
        panic!("the crest is a seam: {name:?}");
    };
    assert_ne!(a, b, "of two walls");
    ends
}

/// **The crest between two grooves is the seam of their walls**, and each end is a
/// corner of both wedges, named as the set of the two. Red where the crest is sought along an edge
/// that the two walls share: they share none.
#[test]
fn the_crest_between_two_grooves_is_the_seam_of_their_walls() {
    for other in [FLUSH, AHEAD] {
        let wedges = [(CROSS, (1.0, 2.0)), (other, (1.0, 2.0))];
        let ends = one_crest(&cut(ONE_SLAB, &wedges, Op::Less, 1e-3), (1.0, 2.0));
        for (_, name) in &ends {
            let RoleSeg::Merged(corners) = head(name) else {
                panic!("a corner of each wedge is there: {name:?}");
            };
            assert_eq!(corners.len(), 2, "{name:?}");
        }
    }
}

/// **Two walls that share an edge and touch along its line beyond it.** The tool is
/// solid about the line but for a right angle for a metre, and two wedges on the line
/// for another, so its two walls share an edge of a metre and the crest is two metres
/// long.
///
/// Red where a chord off the one edge that its faces share is taken for a kernel bug.
#[test]
fn a_crest_longer_than_the_edge_its_walls_share_is_their_seam() {
    let wedges = [
        (AROUND, (1.0, 2.0)),
        (CROSS, (2.0, 3.0)),
        (FLUSH, (2.0, 3.0)),
    ];
    one_crest(&cut(ONE_SLAB, &wedges, Op::Less, 1e-3), (1.0, 3.0));
}

/// **A crest is a piece of the edge that its walls share for as long as it lies within
/// it, and their seam once it runs past its end**, by a tenth of a millimetre here: past
/// the band at every ε that the suite runs at. Nothing in the naming asks why it does: a
/// body that held the first crest too long would be named as the second.
#[test]
fn a_crest_is_a_piece_of_the_edge_its_walls_share_up_to_its_end() {
    const PAST: f64 = 2.0 + 1e-4;
    let around = (AROUND, (1.0, 2.0));
    let within = cut(ONE_SLAB, &[around], Op::Less, 1e-3);
    let ev = run(&within.doc, &EvalOptions::default());
    let (edges, _) = on_the_line(&ev, within.out);
    let [((1.0, 2.0), name)] = &edges[..] else {
        panic!("one crest: {edges:?}");
    };
    assert!(matches!(head(name), RoleSeg::From { .. }), "{name:?}");
    let past = [around, (CROSS, (2.0, PAST)), (FLUSH, (2.0, PAST))];
    one_crest(&cut(ONE_SLAB, &past, Op::Less, 1e-3), (1.0, PAST));
}

/// **A crest that runs out of the slab ends where the slab's cap crosses the wedges'
/// two edges**, which are flush on one line: a `Crossing` of the two as a set. The
/// same where the two are joined with the slab and stand out of its top.
///
/// Red where a seam of one operand is no line at a vertex.
#[test]
fn a_crest_that_leaves_the_slab_ends_at_a_crossing_of_both_edges() {
    let leaves = (1.0, 7.0);
    for (other, op) in [(FLUSH, Op::Less), (AHEAD, Op::Less), (AHEAD, Op::And)] {
        let cut = cut(ONE_SLAB, &[(CROSS, leaves), (other, leaves)], op, 1e-3);
        let ev = named_alike_in_both_orders(&cut);
        let (_, ends) = on_the_line(&ev, cut.out);
        let (_, end) = ends.iter().find(|(z, _)| *z == 6.0).expect("on the cap");
        let RoleSeg::Crossing { edge, .. } = head(end) else {
            panic!("{op:?}: {end:?}");
        };
        let RoleSeg::Merged(both) = head(edge) else {
            panic!("{op:?}: the two edges are one line: {edge:?}");
        };
        assert_eq!(both.len(), 2, "{op:?}: {both:?}");
        assert!(both.iter().all(|e| e.kind == EntityKind::Edge), "{both:?}");
    }
}

/// **Where another part of the tool has a corner at the point where the crest leaves the
/// slab, the end is that corner**, and no edge of it joins the crest's line.
#[test]
fn a_crest_that_ends_at_a_corner_of_a_third_wedge_takes_its_name() {
    const THIRD: &[(f64, f64)] = &[LINE, (2.125, 2.0), (1.875, 2.0)];
    let leaves = (1.0, 7.0);
    let wedges = [(CROSS, leaves), (AHEAD, leaves), (THIRD, (6.0, 7.0))];
    let cut = cut(ONE_SLAB, &wedges, Op::Less, 1e-3);
    let ev = named_alike_in_both_orders(&cut);
    let (_, ends) = on_the_line(&ev, cut.out);
    let (_, end) = ends.iter().find(|(z, _)| *z == 6.0).expect("on the cap");
    assert!(matches!(head(end), RoleSeg::From { .. }), "{end:?}");
}

/// **Two crests between the same two walls are told apart by their ends**: the slab is
/// in two pieces along the line and the wedges run through both.
#[test]
fn two_crests_between_two_walls_are_told_apart_by_their_ends() {
    let slab = [(SLAB, (0.0, 3.0)), (SLAB, (4.0, 6.0))];
    let through = (1.0, 5.0);
    let cut = cut(&slab, &[(CROSS, through), (FLUSH, through)], Op::Less, 1e-3);
    let ev = named_alike_in_both_orders(&cut);
    let (edges, _) = on_the_line(&ev, cut.out);
    let [(first, x), (second, y)] = &edges[..] else {
        panic!("two crests: {edges:?}");
    };
    assert_eq!([*first, *second], [(1.0, 3.0), (4.0, 5.0)]);
    assert_eq!(head(x), head(y), "of one pair of walls");
    assert_ne!(x, y);
}

/// **An edit that parts nothing renames nothing, and the names of a box are its
/// members'**: the wedges are a millimetre longer or shorter, and over all of those
/// lengths at once the document takes the decisions that it takes at each. Two ends in
/// the slab, and one of them out of it.
#[test]
fn a_crest_keeps_its_names_and_its_record_as_the_wedges_grow() {
    const HALF: f64 = 1e-3;
    fn read<T: topo::AtRestPolicy + geom_core::Decide>(
        ev: &Evaluation<T>,
        out: RecipeNodeId,
    ) -> (Vec<StableName>, VerdictVector) {
        let [table] = fixture::tables(ev, out)[..] else {
            panic!("one body: {:?}", fixture::own_failure(ev, out));
        };
        let names = table.iter().map(|(name, _)| name.clone()).collect();
        (names, VerdictVector::of(ev))
    }
    for along in [(1.0, 2.0), (1.0, 7.0)] {
        let cut = cut(ONE_SLAB, &[(CROSS, along), (FLUSH, along)], Op::Less, HALF);
        let analyzed = analyzed_box(&cut.doc, &AnalysisPolicy::default());
        let options = EvalOptions {
            param_box: Some(std::sync::Arc::new(ParamBox::of(&analyzed))),
            ..EvalOptions::default()
        };
        let over = fixture::run_over(&cut.doc, &options);
        let (names, record) = read(&over, cut.out);
        for value in [-HALF, HALF / 3.0, HALF] {
            let edit = DocEdit::SetVarValue {
                var: cut.s.into(),
                value: FreeValue::Continuous(value),
            };
            let (doc, _) = fixture::step(cut.doc.clone(), edit);
            let member = read(&run(&doc, &EvalOptions::default()), cut.out);
            assert_eq!(member.0, names, "{along:?}, {value:e}");
            assert!(member.1 == record, "{along:?}, {value:e}: another record");
        }
    }
}

/// **A member's corner that is itself a set is read as the corners it holds**: four
/// wedges make a lump with two vertices at a point, one of them where three of the
/// wedges end, and the slab is joined with it. Its vertex there is named for the
/// corners that the lump names there.
///
/// Red where the lump's name for a vertex is looked for as one of the set's: a set
/// cites what a set holds.
#[test]
fn a_member_whose_corner_is_a_set_is_joined_by_name() {
    let span = (1.0, 3.0);
    let wedges = [
        (&[LINE, (2.5, 1.0), (2.5, 1.5)][..], span),
        (&[LINE, (1.5, 1.0), (1.5, 0.5)][..], span),
        (AHEAD, span),
        (&[LINE, (1.5, 1.5), (1.5, 1.0)][..], span),
    ];
    let cut = cut(ONE_SLAB, &wedges, Op::And, 1e-3);
    let ev = named_alike_in_both_orders(&cut);
    let (_, corners) = on_the_line(&ev, cut.out);
    assert!(!corners.is_empty());
    for (_, name) in &corners {
        assert!(matches!(head(name), RoleSeg::Merged(_)), "{name:?}");
    }
}

/// *Not yet*: a wedge flush under the slab's top carries that top on past the cap, so
/// the edge between the two is gone on its side, and on the other it is inside the
/// wedge. The line then meets two of the slab's faces at a point where the result
/// holds none of their edge
/// (`work/partorder/a-line-across-two-flat-faces-has-no-name-where-their-edge-is-gone.md`).
#[test]
fn a_flush_wedge_joined_with_the_slab_it_leaves_refuses_its_names() {
    let leaves = (1.0, 7.0);
    let cut = cut(ONE_SLAB, &[(CROSS, leaves), (FLUSH, leaves)], Op::And, 1e-3);
    let ev = run(&cut.doc, &EvalOptions::default());
    let error = fixture::own_failure(&ev, cut.out).map(|e| &e.kind);
    assert!(
        matches!(
            error,
            Some(NodeErrorKind::Naming(NamingError::UnsupportedSeamVertex {
                shape: SeamVertexShape::LineAcrossSeveralFaces,
                ..
            }))
        ),
        "{error:?}"
    );
}
