//! **A split's section line that runs on along an operand edge in the plane
//! is a chord of the face it crosses, all along** (N2,
//! `crates/editor-core/src/names/README.md`).
//!
//! The operand is two blocks united: a bar over x `[0, 2.5]` and a post at
//! its end, x `[2, 2.5]`, that runs on below the bar and behind it. So the
//! two inside corners between them are edges over the post's width only, and
//! the plane `y = z` holds both. In the half over the plane, each inside
//! corner is no edge of the operand any more, since the cut drew one of its
//! two faces, and it continues the line that the plane draws across the bar.
//!
//! Each row asks for both facings of the plane: one half holds the operand's
//! edge and the other a copy of it, and which is which follows the facing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, run};
use crate::fixture::{self, insert, len};
use editor_core::{
    Bodies, EntityKind, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId, RoleSeg, SplitHalf,
    StableName,
    names::{EntityKey, Entry, Qualifier},
};
use geom_core::Tol;
use topo::{Body, EdgeKey};

/// An edge's ends, least first.
type Line = [[f64; 3]; 2];

/// Where the plane meets the bar's underside and its back wall, over the
/// whole of the bar.
const UNDER: Line = [[0.0, 1.5, 1.5], [2.5, 1.5, 1.5]];
const BEHIND: Line = [[0.0, 2.0, 2.0], [2.5, 2.0, 2.0]];

/// The plane's facings, each the sign of its normal on `z`, and the half
/// that holds what lies over it.
const FACINGS: [(f64, SplitHalf, SplitHalf); 2] = [
    (1.0, SplitHalf::Above, SplitHalf::Below),
    (-1.0, SplitHalf::Below, SplitHalf::Above),
];

/// `of` split by the plane `z = y − back`, facing up its `z` where `up` is 1.
fn halved(
    doc: ProfileDoc,
    frame: RecipeNodeId,
    of: RecipeNodeId,
    (back, up): (f64, f64),
) -> (ProfileDoc, RecipeNodeId) {
    let normal = [0.0, -up, up];
    let tool = fixture::plane_on_frame(&doc, frame, [0.0, 1.0 + back, 1.0], normal);
    let target = of.into();
    insert(doc, Node::Split { target, tool })
}

/// The bar and post united: the document, the post and the union.
fn bar_and_post() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("chord-runs-on", Tol::witness());
    let (doc, post) = block(doc, (2.0, 2.5), (1.5, 2.5), 2.0);
    let (doc, bar) = block_on(doc, post, (0.0, 2.5), (1.0, 2.0), 1.5, 1.0);
    let members = Bodies::spelled(vec![post.into(), bar.into()]);
    let (doc, whole) = insert(doc, Node::Union { members });
    (doc, post, whole)
}

fn half_body(ev: &Evaluation<f64>, cut: RecipeNodeId, half: SplitHalf) -> &Body<f64> {
    let value = ev
        .value(cut)
        .unwrap_or_else(|| panic!("the split builds: {:?}", fixture::own_failure(ev, cut)));
    let framed = value.payload.output_body(half.port().into());
    framed.expect("the half has a body").body()
}

fn line_of(body: &Body<f64>, e: EdgeKey) -> Line {
    let mut at = fixture::ends(body, e).map(|v| {
        let p = fixture::point(body, v);
        [p.x, p.y, p.z]
    });
    at.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    at
}

/// Whether two lines are one, to rounding.
fn same_line(a: Line, b: Line) -> bool {
    let apart = |(x, y): (&f64, &f64)| (x - y).abs() > 1e-9;
    !a.iter().flatten().zip(b.iter().flatten()).any(apart)
}

/// The one name of the edge of `half` that runs over `line`.
fn on_line(ev: &Evaluation<f64>, cut: RecipeNodeId, half: SplitHalf, line: Line) -> StableName {
    let body = half_body(ev, cut, half);
    let mut rows = fixture::half(ev, cut, half)
        .iter()
        .filter(|(_, entry)| match entry {
            Entry::Unique(r) => {
                matches!(r.key, EntityKey::Edge(e) if same_line(line_of(body, e), line))
            }
            Entry::Tied(_) => false,
        })
        .map(|(name, _)| name.clone());
    let name = rows.next().unwrap_or_else(|| {
        let held: Vec<Line> = body.edges().map(|(e, _)| line_of(body, e)).collect();
        panic!("{line:?} is one named edge of {held:?}")
    });
    assert_eq!(rows.next(), None, "{line:?} has one name");
    name
}

/// The face that a section line's name says it crosses, and its qualifiers.
fn chord_of(name: &StableName) -> (&StableName, &[RoleSeg]) {
    match name.path.as_slice() {
        [RoleSeg::SectionEdge { face }, rest @ ..] => (face, rest),
        _ => panic!("a chord of one face: {name:?}"),
    }
}

/// The axis along which operand face `name` is flat, and its place there.
fn flat_at(ev: &Evaluation<f64>, of: RecipeNodeId, name: &StableName) -> (usize, f64) {
    let body = crate::corpus::body_of(ev, of);
    let f = fixture::face_of(fixture::table(ev, of), "the crossed face", name);
    let at: Vec<[f64; 3]> = fixture::face_vertices(&body, f)
        .into_iter()
        .map(|v| fixture::point(&body, v))
        .map(|p| [p.x, p.y, p.z])
        .collect();
    let axis = (0..3).find(|&i| at.iter().all(|p| p[i] == at[0][i]));
    let axis = axis.expect("a block's face is flat along one axis");
    (axis, at[0][axis])
}

/// **Each line is one edge, a chord of the face of the bar that it runs
/// along.** The half under the plane holds each inside corner beside a face
/// of the post instead, so there the line stops at the post and each stretch
/// is a chord of its own face. Red where the longer line refuses, or is named
/// for the edge that it covers in part, in either facing.
#[test]
fn a_line_that_runs_on_along_an_inside_corner_is_a_chord_of_the_bars_face() {
    for (up, over, under) in FACINGS {
        let (doc, post, whole) = bar_and_post();
        let (doc, cut) = halved(doc, post, whole, (0.0, up));
        let ev = run(&doc);
        for (line, want) in [(UNDER, (2, 1.5)), (BEHIND, (1, 2.0))] {
            let long = on_line(&ev, cut, over, line);
            let (face, rest) = chord_of(&long);
            assert_eq!(flat_at(&ev, whole, face), want, "{line:?}");
            assert_eq!(rest, &[], "the face's one chord there says no ends");

            let [mut start, mut end] = line;
            (start[0], end[0]) = (2.0, 2.0);
            let mut faces = Vec::new();
            for stretch in [[line[0], end], [start, line[1]]] {
                let short = on_line(&ev, cut, under, stretch);
                let (face, _) = chord_of(&short);
                let (axis, at) = flat_at(&ev, whole, face);
                assert!((stretch[0][axis] - at).abs() < 1e-9, "{stretch:?} {face:?}");
                faces.push(face.clone());
            }
            assert_ne!(faces[0], faces[1], "the line turns onto the post's face");
        }
    }
}

/// **A section that merged from several pieces is the plane alone still**, so
/// a line that runs on beside it is a chord too, and no seam. A slab over x
/// `[1, 2.5]` with a post behind its low end, x `[2, 2.5]`, and a rib running
/// back out of its top: the plane's pieces in the slab and in the rib meet
/// along the slab's back, over the rib's width.
#[test]
fn a_line_that_runs_on_beside_a_merged_section_is_a_chord() {
    for (up, over, _) in FACINGS {
        let doc = ProfileDoc::empty_derived("chord-beside-sections", Tol::witness());
        let (doc, post) = block(doc, (2.0, 2.5), (2.0, 2.5), 1.0);
        let (doc, slab) = block_on(doc, post, (1.0, 2.5), (1.5, 2.0), 0.5, 1.5);
        let (doc, rib) = block_on(doc, post, (1.0, 1.5), (0.5, 2.5), 1.0, 0.5);
        let members = Bodies::spelled(vec![post.into(), slab.into(), rib.into()]);
        let (doc, whole) = insert(doc, Node::Union { members });
        let (doc, cut) = halved(doc, post, whole, (1.0, up));
        let ev = run(&doc);
        let line = [[1.5, 2.0, 1.0], [2.5, 2.0, 1.0]];
        let name = on_line(&ev, cut, over, line);
        assert_eq!(flat_at(&ev, whole, chord_of(&name).0), (1, 2.0));
    }
}

/// **Two chords of one face are told by their ends, whether or not one runs
/// on along an edge.** A slot across the bar parts each line in two.
#[test]
fn a_chord_that_runs_on_is_told_from_its_siblings_by_its_ends() {
    for (up, over, _) in FACINGS {
        let (doc, post, whole) = bar_and_post();
        let (doc, slot) = block_on(doc, post, (0.5, 1.0), (0.0, 1.75), 0.0, 1.75);
        let (doc, slotted) = insert(
            doc,
            Node::Subtract {
                from: whole.into(),
                tool: slot.into(),
            },
        );
        let (doc, cut) = halved(doc, post, slotted, (0.0, up));
        let ev = run(&doc);
        let names = [(0.0, 0.5), (1.0, 2.5)].map(|(x0, x1)| {
            let line = [[x0, 1.5, 1.5], [x1, 1.5, 1.5]];
            on_line(&ev, cut, over, line)
        });
        let table = fixture::half(&ev, cut, over);
        let [short, long] = names.each_ref().map(chord_of);
        assert_eq!(short.0, long.0, "both cross the bar's underside");
        let ends = [short, long].map(|(_, rest)| match rest {
            [RoleSeg::Fragment(Qualifier::Ends(ends))] => ends.clone(),
            _ => panic!("told by its ends: {rest:?}"),
        });
        assert_ne!(ends[0], ends[1]);
        for end in ends.iter().flatten() {
            fixture::vertex_of(table, "an end", end);
        }
    }
}

/// **What cites the line works**: it is picked, saved, reopened and
/// resolved; rounded; and cut by a later boolean, whose pieces are pieces of
/// it.
#[test]
fn a_chord_that_runs_on_is_rounded_cut_and_reopened_by_its_name() {
    for (up, over, _) in FACINGS {
        cites_the_lines(up, over);
    }
}

fn cites_the_lines(up: f64, over: SplitHalf) {
    let (doc, post, whole) = bar_and_post();
    let (doc, cut) = halved(doc, post, whole, (0.0, up));
    let ev = run(&doc);
    let names = [UNDER, BEHIND].map(|line| on_line(&ev, cut, over, line));
    let kept = Operand::Output {
        node: cut,
        port: over.port(),
    };
    let radius = 0.05;
    let (doc, rounded) = insert(
        doc,
        Node::Fillet {
            radius: len(radius),
            selection: Operand::select(kept.clone(), names.to_vec()),
        },
    );
    let (doc, notch) = block_on(doc, post, (1.0, 1.25), (1.0, 1.6), 0.0, 1.6);
    let (doc, notched) = insert(
        doc,
        Node::Subtract {
            from: kept.into(),
            tool: notch.into(),
        },
    );

    let text = editor_core::save(&doc, Tol::witness()).expect("the document is saved");
    let doc = editor_core::load(&text, Tol::witness()).expect("and opened");
    let ev = run(&doc);
    let read = ev.output_var(cut, over.port()).expect("a half");
    let ctx = editor_core::RunCtx {
        doc: &doc,
        eval: &ev,
    };
    for (name, line) in names.iter().zip([UNDER, BEHIND]) {
        let found = editor_core::resolve(ctx, read, name).expect("the read is a body");
        assert!(
            matches!(found, editor_core::Resolution::Resolved(_)),
            "{name:?}: {found:?}"
        );
        let e = fixture::edge_of(fixture::half(&ev, cut, over), "the pick", name);
        let at = line_of(half_body(&ev, cut, over), e);
        assert!(same_line(at, line), "{name:?} is at {at:?}");
    }

    // A convex edge whose faces turn by `t` over a length `l` gives up
    // `l r² (tan(t/2) − t/2)`. Both lines turn by a quarter of a half turn.
    let volume = |body: &Body<f64>| {
        let body = topo::test_support::finished("the measured half", body.clone(), Tol::witness());
        topo::test_support::pinned_volume("a half", &body, Tol::witness()).volume
    };
    let half_turn = core::f64::consts::FRAC_PI_8;
    let gone = 2.0 * 2.5 * radius * radius * (half_turn.tan() - half_turn);
    assert!(
        fixture::own_failure(&ev, rounded).is_none(),
        "{:?}",
        fixture::own_failure(&ev, rounded)
    );
    let left = volume(&crate::corpus::body_of(&ev, rounded));
    let whole = volume(half_body(&ev, cut, over));
    assert!(
        (whole - left - gone).abs() < 1e-9,
        "{whole} less {gone} is {left}"
    );

    let pieces = fixture::table(&ev, notched).iter().filter(|(n, _)| {
        let of = |line: &StableName| n.path.starts_with(&line.path);
        n.kind == EntityKind::Edge && n.path.len() > names[0].path.len() && of(&names[0])
    });
    assert_eq!(pieces.count(), 2, "the notch leaves the line in two");
}
