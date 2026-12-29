//! INTENT stage 3 E acceptance — an operation computes in a frame of
//! its reads (`docs/INTENT-STAGE3-SPEC.md` §6; D10 `[placement.frame]`,
//! tests 13 and 27).
//!
//! A body value is its body in its own coordinates, shared, and one map
//! into its space's (`Framed`). A copy keeps its source's `Arc` under the
//! composed map and builds nothing. An operation over operands of one
//! space computes in a frame chosen for conditioning
//! (`[placement.frame]`): its first operand in its space's coordinates,
//! else its first (`Framed::computing_among`). It reads the rest through
//! `relative`, so the frame is no part of meaning: computed in a second
//! frame, every corpus document is the same bodies where they stand, the
//! same names and the same verdicts.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::fixture;
use editor_core::test_support::evaluate;
use editor_core::{
    BooleanValue, CancelToken, ComputingTwist, DocumentId, EvalCounters, EvalOptions, Evaluation,
    Framed, Node, NodeStanding, ProfileDoc, RecipeNodeId, SplitSide, Stand, ValuePayload,
    names::EntityKey, names::Entry,
};
use fixture::{len, on_frame, square};
use geom_core::Tol;

/// A unit block, a construction in a space of its own.
fn block(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.5, 0.5, 0.5)],
    );
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    )
}

/// The one body a node's value holds, as it holds it.
fn framed(ev: &Evaluation<f64>, node: RecipeNodeId) -> Framed<f64> {
    match ev.value(node).map(|v| &v.payload) {
        Some(ValuePayload::Body(b) | ValuePayload::Boolean(BooleanValue::Body { body: b, .. })) => {
            b.clone()
        }
        other => panic!("{node:?} holds one body, not {other:?}"),
    }
}

/// A copy of `body` in the world under `at`'s values, the product left
/// alone: no `⊔` reads the copies, so the copies are all that runs.
fn in_world(
    doc: ProfileDoc,
    body: RecipeNodeId,
    at: &geom_core::RigidMotion<f64>,
) -> (ProfileDoc, RecipeNodeId) {
    editor_core::test_support::in_world(doc, body, at, Tol::witness())
}

/// **A copy shares its source, and a third builds nothing** (test 27).
/// Three placements of one block, each moved by values: every copy's
/// body is the block's own `Arc`, the evaluation maps no body, and the
/// third placement, added after the first two evaluated, is the one
/// node that recomputes and maps nothing either.
///
/// *Breaks if* `wire_place` maps its source body into the target (each
/// copy a body of its own, and one rigid map per copy).
#[test]
fn two_copies_share_one_arc_and_a_third_builds_nothing() {
    let doc = ProfileDoc::empty(DocumentId::derive("e-copies"), Tol::witness());
    let (doc, source) = block(doc);
    let (doc, first) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([2.0, 0.0, 0.0]),
    );
    let (doc, second) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([0.0, 3.0, 0.0]),
    );
    let before = EvalCounters::on_this_thread();
    let ev = fixture::run_after(&doc, None, &EvalOptions::default());
    let built = EvalCounters::on_this_thread().since(before);
    let own = framed(&ev, source);
    for (copy, which) in [(first, "first"), (second, "second")] {
        assert!(
            Arc::ptr_eq(framed(&ev, copy).holding().arc(), own.holding().arc()),
            "the {which} copy is the block's own Arc"
        );
    }
    assert_eq!(built.rigid_maps, 0, "two copies map no body: {built:?}");

    let (doc, third) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([0.0, 0.0, 4.0]),
    );
    let before = EvalCounters::on_this_thread();
    let again = fixture::run_after(&doc, Some(&ev), &EvalOptions::default());
    let built = EvalCounters::on_this_thread().since(before);
    assert_eq!(again.recomputed, 1, "the third placement alone runs");
    assert_eq!(built.rigid_maps, 0, "and it maps no body: {built:?}");
    assert!(
        Arc::ptr_eq(
            framed(&again, third).holding().arc(),
            framed(&again, source).holding().arc()
        ),
        "the third copy is the block's own Arc"
    );
    // Each copy stands where its values put it.
    for (copy, at) in [
        (first, [2.0, 0.0, 0.0]),
        (second, [0.0, 3.0, 0.0]),
        (third, [0.0, 0.0, 4.0]),
    ] {
        let lo = fixture::in_space(&framed(&again, copy))
            .points()
            .fold([f64::INFINITY; 3], |m, (_, p)| {
                [m[0].min(p.x), m[1].min(p.y), m[2].min(p.z)]
            });
        assert!(
            lo.iter().zip(at).all(|(a, b)| (a - b).abs() < 1e-12),
            "{copy:?} stands at {lo:?}, placed at {at:?}"
        );
    }
}

/// **The counter counts** (the positive control of
/// [`two_copies_share_one_arc_and_a_third_builds_nothing`]): a union of
/// two copies of a block standing under different frames reads the
/// second into the first's frame through `read_in`, and that read is a
/// rigid map the counter sees. A counter that never counted would pass
/// the row above by counting nothing.
#[test]
fn a_union_over_a_moved_copy_counts_its_rigid_map() {
    let doc = ProfileDoc::empty(DocumentId::derive("e-counter"), Tol::witness());
    let (doc, source) = block(doc);
    let (doc, first) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([0.0, 0.0, 0.5]),
    );
    let (doc, copy) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([0.5, 0.25, 0.0]),
    );
    let (doc, union) = fixture::union_over(doc, &[first, copy]);
    let before = EvalCounters::on_this_thread();
    let ev = fixture::run_after(&doc, None, &EvalOptions::default());
    let counted = EvalCounters::on_this_thread().since(before);
    assert!(
        ev.value(union).is_some(),
        "the union builds: {:?}",
        ev.node_error(union)
    );
    assert!(
        counted.rigid_maps > 0,
        "the union reads its moved member through one rigid map: {counted:?}"
    );
}

/// **The second computing frame**: a turn by an irrational angle about
/// an irrational axis, then a translation off every axis.
fn twist() -> ComputingTwist {
    let n = 6.0_f64.sqrt();
    ComputingTwist {
        axis: [1.0 / n, 2.0_f64.sqrt() / n, 3.0_f64.sqrt() / n],
        angle: std::f64::consts::FRAC_1_SQRT_2,
        by: [0.37, -1.25, 2.5],
    }
}

/// **Text with every float masked**: a refusal, a verdict or a census
/// finding compared whole, its words, keys, counts and variants, while
/// the numbers a frame's rounding moves (margins, witnesses) read `#`.
/// An integer (a key's index, a count) is kept: only a token with a
/// decimal point or an exponent is masked.
fn masked(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let starts = chars[i].is_ascii_digit()
            || (chars[i] == '-' && chars.get(i + 1).is_some_and(char::is_ascii_digit));
        let after_word = i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
        if starts && !after_word {
            let mut j = i + 1;
            while j < chars.len()
                && (chars[j].is_ascii_digit()
                    || chars[j] == '.'
                    || ((chars[j] == 'e' || chars[j] == 'E')
                        && chars
                            .get(j + 1)
                            .is_some_and(|c| c.is_ascii_digit() || *c == '-'))
                    || ((chars[j] == '-' || chars[j] == '+') && matches!(chars[j - 1], 'e' | 'E')))
            {
                j += 1;
            }
            let token: String = chars[i..j].iter().collect();
            if token.contains('.') || token.contains('e') || token.contains('E') {
                out.push('#');
            } else {
                out.push_str(&token);
            }
            i = j;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out.replace("NaN", "#").replace("inf", "#")
}

/// A named entity where it stands in its space: its points, and for a
/// face its carrier's kind, distinguished point, principal direction and
/// sense (`topo::readback::face_pose`), where the carrier has one.
#[derive(Debug)]
struct Named {
    points: Vec<[f64; 3]>,
    surface: Option<(String, [f64; 3], [f64; 3], bool)>,
}

/// What one node is, read where it stands in its space: its standing
/// (a refusal whole), and for a body each name's points and each face's
/// carrier; for a measure its value; for an assertion its verdict whole.
#[derive(Debug)]
enum Reading {
    Refused { whole: String },
    Bodies(Vec<BTreeMap<String, Named>>),
    Measure(f64),
    Verdict(String),
    Other(&'static str),
}

fn reading(ev: &Evaluation<f64>, node: RecipeNodeId) -> Option<Reading> {
    // A family of bodies: the bodies its read gathers, in member order.
    let mut gathered: Vec<Framed<f64>> = Vec::new();
    let value = match ev.stand(node) {
        Err(NodeStanding::NotInDocument { .. }) => {
            return None;
        }
        Ok(Stand::Value(value)) => Some(value),
        Ok(Stand::Family(family)) if family.of_bodies() => {
            gathered = fixture::gathered(ev, node).into_iter().flatten().collect();
            None
        }
        other => {
            return Some(match ev.node_error(node) {
                Some(e) => Reading::Refused {
                    whole: masked(&format!("{:?}", e.kind)),
                },
                None => Reading::Refused {
                    whole: masked(&format!("{other:?}")),
                },
            });
        }
    };
    let bodies: Vec<&Framed<f64>> = match value.map(|value| &value.payload) {
        None => gathered.iter().collect(),
        Some(ValuePayload::Body(b) | ValuePayload::Boolean(BooleanValue::Body { body: b, .. })) => {
            vec![b]
        }
        Some(ValuePayload::Split { above, below }) => [above, below]
            .into_iter()
            .filter_map(|s| match s {
                SplitSide::Body(b) => Some(b),
                SplitSide::Empty => None,
            })
            .collect(),
        Some(ValuePayload::Measure { value, .. }) => return Some(Reading::Measure(*value)),
        Some(ValuePayload::Assertion(verdict)) => {
            return Some(Reading::Verdict(masked(&format!("{verdict:?}"))));
        }
        Some(other) => return Some(Reading::Other(other.kind_name())),
    };
    let ports = u8::try_from(bodies.len()).expect("a handful of bodies");
    let read = (0..ports)
        .zip(&bodies)
        .map(|(i, body)| {
            let placed = fixture::in_space(body);
            // A split's half reads its own output's table; every other
            // body indexes the node's one table.
            let (var, index) = ev.body_read_of(node, u32::from(i)).expect("a body's read");
            let mut by_name: BTreeMap<String, Named> = BTreeMap::new();
            for (name, entry) in ev.table(var).expect("a table").iter() {
                let Entry::Unique(e) = entry else {
                    by_name.insert(
                        format!("{name:?}"),
                        Named {
                            points: Vec::new(),
                            surface: None,
                        },
                    );
                    continue;
                };
                if e.body != index {
                    continue;
                }
                let at = |v| {
                    let p = fixture::point(&placed, v);
                    [p.x, p.y, p.z]
                };
                let (points, surface) = match e.key {
                    EntityKey::Vertex(v) => (vec![at(v)], None),
                    EntityKey::Edge(k) => (fixture::ends(&placed, k).map(at).to_vec(), None),
                    EntityKey::Face(f) => {
                        let kind = topo::readback::face_carrier_kind(&placed, f).ok();
                        let pose = topo::readback::face_pose(&placed, f).ok();
                        let surface = kind.zip(pose).map(|(kind, pose)| {
                            (
                                format!("{kind:?}"),
                                [pose.origin.x, pose.origin.y, pose.origin.z],
                                [pose.axis.x, pose.axis.y, pose.axis.z],
                                pose.sense.same_sense(),
                            )
                        });
                        (Vec::new(), surface)
                    }
                    EntityKey::Body => (Vec::new(), None),
                };
                by_name.insert(format!("{name:?}"), Named { points, surface });
            }
            by_name
        })
        .collect();
    Some(Reading::Bodies(read))
}

/// Whether two readings agree: the same standing and the same refusal
/// whole, the same names, every named point within `tol` once sorted (an
/// edge's two ends are a set), every face's carrier the same kind and
/// sense with its point and direction within `tol`, measures within
/// `tol` and the same verdicts whole.
fn agree(a: &Reading, b: &Reading, tol: f64) -> Result<(), String> {
    let close = |p: &[f64; 3], q: &[f64; 3]| p.iter().zip(q).all(|(x, y)| (x - y).abs() <= tol);
    match (a, b) {
        (Reading::Refused { whole: x, .. }, Reading::Refused { whole: y, .. })
        | (Reading::Verdict(x), Reading::Verdict(y)) => {
            (x == y).then_some(()).ok_or_else(|| format!("{x} vs {y}"))
        }
        (Reading::Other(x), Reading::Other(y)) => {
            (x == y).then_some(()).ok_or_else(|| format!("{x} vs {y}"))
        }
        (Reading::Measure(x), Reading::Measure(y)) => ((x - y).abs() <= tol)
            .then_some(())
            .ok_or_else(|| format!("measured {x} vs {y}")),
        (Reading::Bodies(x), Reading::Bodies(y)) => {
            if x.len() != y.len() {
                return Err(format!("{} bodies vs {}", x.len(), y.len()));
            }
            for (bx, by) in x.iter().zip(y) {
                if bx.keys().ne(by.keys()) {
                    let only: Vec<_> = bx.keys().filter(|k| !by.contains_key(*k)).collect();
                    let other: Vec<_> = by.keys().filter(|k| !bx.contains_key(*k)).collect();
                    return Err(format!("names differ: {only:?} vs {other:?}"));
                }
                for (name, nx) in bx {
                    let ny = &by[name];
                    let mut px = nx.points.clone();
                    let mut py = ny.points.clone();
                    // Ordered at a grid far coarser than the rounding, so
                    // two ends a rounding apart sort alike.
                    let grid = |a: &[f64; 3]| a.map(|c| (c * 1e6).round());
                    let order =
                        |a: &[f64; 3], b: &[f64; 3]| grid(a).partial_cmp(&grid(b)).expect("finite");
                    px.sort_by(order);
                    py.sort_by(order);
                    if px.len() != py.len() || !px.iter().zip(&py).all(|(p, q)| close(p, q)) {
                        return Err(format!("{name} stands at {px:?} vs {py:?}"));
                    }
                    let same = match (&nx.surface, &ny.surface) {
                        (None, None) => true,
                        (Some(x), Some(y)) => same_carrier(x, y, tol),
                        _ => false,
                    };
                    if !same {
                        return Err(format!(
                            "{name}'s carrier reads {:?} vs {:?}",
                            nx.surface, ny.surface
                        ));
                    }
                }
            }
            Ok(())
        }
        _ => {
            let short = |r: &Reading| match r {
                Reading::Bodies(b) => format!("{} bodies", b.len()),
                other => format!("{other:?}"),
            };
            Err(format!("{} vs {}", short(a), short(b)))
        }
    }
}

/// **Whether two face carriers are one surface where they stand**, by
/// what the surface is rather than how its chart was minted (a chart's
/// origin and pole follow the frame it was built in): a plane by its
/// outward normal and offset, a sphere by its centre, a carrier about an
/// axis (cylinder, cone, torus) by its axis line, direction up to sign;
/// any other by its kind.
fn same_carrier(
    (kx, ox, ax, sx): &(String, [f64; 3], [f64; 3], bool),
    (ky, oy, ay, sy): &(String, [f64; 3], [f64; 3], bool),
    tol: f64,
) -> bool {
    let dot = |a: &[f64; 3], b: &[f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let sub = |a: &[f64; 3], b: &[f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let near = |a: f64, b: f64| (a - b).abs() <= tol;
    if kx != ky {
        return false;
    }
    match kx.as_str() {
        "Plane" => {
            let side = |axis: &[f64; 3], sense: bool| {
                let s = if sense { 1.0 } else { -1.0 };
                axis.map(|c| s * c)
            };
            let (nx, ny) = (side(ax, *sx), side(ay, *sy));
            nx.iter().zip(&ny).all(|(a, b)| near(*a, *b)) && near(dot(&nx, ox), dot(&ny, oy))
        }
        "Sphere" => ox.iter().zip(oy).all(|(a, b)| near(*a, *b)),
        "Cylinder" | "Cone" | "Torus" => {
            let parallel = near(dot(ax, ay).abs(), 1.0);
            let off = sub(oy, ox);
            let along = dot(&off, ax);
            let across = sub(&off, &ax.map(|c| c * along));
            parallel && near(dot(&across, &across).sqrt(), 0.0)
        }
        _ => true,
    }
}

/// A document's product census as both runs gather it: every finding
/// whole, its numbers masked and each cell it cites said by its name, or
/// the gather's refusal whole. Sorted, since the census walks a body's
/// arena: an operation computed in a turned frame may build the same
/// body with its cells in another order, so a key and the order say
/// nothing of which cell a finding is about.
fn census(doc: &ProfileDoc, ev: &Evaluation<f64>) -> Vec<String> {
    let product = match editor_core::product_recorded(doc, ev, Tol::witness()) {
        Ok(product) => product,
        Err(refusal) => return vec![masked(&format!("gather refused: {refusal:?}"))],
    };
    let mut cells: Vec<(String, String)> = Vec::new();
    for (name, entry) in product.names.iter() {
        let held = match entry {
            Entry::Unique(one) => core::slice::from_ref(one),
            Entry::Tied(several) => several,
        };
        for cell in held {
            let key = match cell.key {
                EntityKey::Body => continue,
                EntityKey::Face(f) => format!("{f:?}"),
                EntityKey::Edge(e) => format!("{e:?}"),
                EntityKey::Vertex(v) => format!("{v:?}"),
            };
            cells.push((key, format!("{name:?}")));
        }
    }
    let mut findings: Vec<String> = product
        .census
        .iter()
        .map(|finding| {
            cells
                .iter()
                .fold(masked(&format!("{finding:?}")), |said, (key, name)| {
                    said.replace(key, name)
                })
        })
        .collect();
    findings.sort();
    findings
}

/// **The computing frame is no part of meaning** (test 13). Every
/// corpus document evaluated as built and again with every construction
/// computed in a second frame of its own — each its node's variation of
/// a turn by an irrational angle about an irrational axis and a
/// translation (`ComputingTwist::for_node`), a part's constructions
/// too, so every operation downstream computes over operands in frames
/// turned apart — reads the same:
/// - each node refuses alike (the refusal compared whole) or builds
///   alike, and a node with a result in one run has one in the other;
/// - every body stands where it stood in its space to the rounding of
///   the frames, under the same names, every face on the same carrier;
/// - every measure is the same number and every assertion the same
///   verdict, whole;
/// - every document's product census finds the same findings.
///
/// A union over a family's rigid images certifies its pairs apart by
/// axis-aligned boxes, which a turned frame fattens; a pair it does not
/// certify is judged, so what it builds reads the same.
///
/// *Breaks if* an operation reads an operand's coordinates as its own
/// computing frame's without `relative` (a measure, a union member, a
/// gathered source lands elsewhere), a minted reference follows the
/// computing axes (a name changes), or a census reads a frame's axes.
/// Both reviewers' mutants of E — `wire_measure` reading an operand
/// raw, and `Member::in_frame_of` returning a member unmapped — go red
/// here.
#[test]
fn every_corpus_document_reads_alike_in_a_second_computing_frame() {
    let twisted = EvalOptions {
        computing_twist: Some(twist()),
        ..EvalOptions::default()
    };
    let mut compared = 0usize;
    let mut apart: Vec<String> = Vec::new();
    let mut unmoved: Vec<&str> = Vec::new();
    for d in crate::corpus::documents() {
        let plain = fixture::run_after(&d.doc, None, &EvalOptions::default());
        let turned = evaluate::<f64>(&d.doc, None, &CancelToken::new(), &twisted, Tol::witness());
        let mut bodies = 0usize;
        let mut moved = 0usize;
        for node in d.doc.ids() {
            let (a, b) = match (reading(&plain, node), reading(&turned, node)) {
                (None, None) => continue,
                (Some(a), Some(b)) => (a, b),
                (a, b) => {
                    apart.push(format!(
                        "{}: node {node:?} has a result in one run alone: {:?} vs {:?}",
                        d.name,
                        a.is_some(),
                        b.is_some()
                    ));
                    continue;
                }
            };
            if let Err(why) = agree(&a, &b, 1e-9) {
                apart.push(format!(
                    "{}: node {node:?} ({}) reads apart: {}",
                    d.name,
                    d.doc.node(node).map_or("?", crate::corpus::node_kind),
                    why.chars().take(600).collect::<String>()
                ));
            }
            compared += 1;
            if let (Some(p), Some(t)) = (plain.value(node), turned.value(node))
                && let (ValuePayload::Body(p), ValuePayload::Body(t)) = (&p.payload, &t.payload)
            {
                bodies += 1;
                if !Arc::ptr_eq(p.holding().arc(), t.holding().arc())
                    && p.relative(t).is_ok_and(|m| m.is_some())
                {
                    moved += 1;
                }
            }
        }
        // The twist reached this document's operations: a document
        // whose second run computed nothing in another frame compared
        // itself with itself.
        if bodies > 0 && moved == 0 {
            unmoved.push(d.name);
        }
        let (cx, cy) = (census(&d.doc, &plain), census(&d.doc, &turned));
        if cx != cy {
            apart.push(format!(
                "{}: the product census reads apart: {cx:?} vs {cy:?}",
                d.name
            ));
        }
    }
    assert!(
        apart.is_empty(),
        "{} readings apart:\n{}",
        apart.len(),
        apart.join("\n")
    );
    assert!(
        unmoved.is_empty(),
        "documents with bodies none of which computed in another frame: {unmoved:?}"
    );
    assert!(compared > 100, "{compared} nodes compared");
}

/// **A value edit moves a frame, not a mesh** (§6, the viewer's
/// drawing): the pick memo serves a copy whose values moved the
/// tessellation it built for the copy's body, which the copy still
/// shares, under the frame the copy stands in now.
///
/// *Breaks if* the memo keys a copy by its content and naming keys alone (the edited
/// copy misses and is tessellated again), or serves the old frame.
#[test]
fn a_value_edit_moves_a_copys_frame_and_not_its_mesh() {
    let doc = ProfileDoc::empty(DocumentId::derive("e-value-edit"), Tol::witness());
    let (doc, source) = block(doc);
    let (doc, copy) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([2.0, 0.0, 0.0]),
    );
    let tol = Tol::witness();
    let first = fixture::run_after(&doc, None, &EvalOptions::default());
    let mut memo = editor_core::PickMemo::new();
    let before = editor_core::NodePick::build_with(&first, copy, 0, 0.1, tol, &mut memo)
        .expect("the copy tessellates");
    memo.end_picture();
    let slid = editor_core::Coord::slide(editor_core::TargetAxis::X);
    let edit = fixture::value_bump(&doc, copy, slid, 1.5);
    let moved = editor_core::apply(&doc, &edit, tol)
        .expect("the value moves")
        .doc;
    let second = fixture::run_after(&moved, Some(&first), &EvalOptions::default());
    let after = editor_core::NodePick::build_with(&second, copy, 0, 0.1, tol, &mut memo)
        .expect("the moved copy tessellates");
    memo.end_picture();
    // The counts are the closed picture's: the second.
    assert_eq!(
        (memo.node_misses(), memo.node_hits()),
        (0, 1),
        "the moved copy is served the tessellation its body already has"
    );
    assert!(
        std::ptr::eq(before.mesh(), after.mesh()),
        "one mesh, under two frames"
    );
    let x = |pick: &editor_core::NodePick| {
        editor_core::in_space(pick).map_or(0.0, |map| map.origin().x)
    };
    assert_eq!(
        (x(&before), x(&after)),
        (2.0, 3.5),
        "the frame moved with the value"
    );
}

/// **The pick memo serves no tessellation across computing frames**:
/// a block's index built from a run as built, then asked of a run of the
/// same document in a second frame. Both keys are the same in the two
/// runs, by design (no key hashes the frame), and the body is not: its
/// points are in the frame the run turned. The second build misses.
///
/// *Breaks if* the memo reuses on the node's keys alone: the twisted
/// run's body is drawn with the mesh of the body as built, under the
/// twisted run's frame.
#[test]
fn the_pick_memo_serves_no_mesh_across_computing_frames() {
    let doc = ProfileDoc::empty(DocumentId::derive("e-pick-frames"), Tol::witness());
    let (doc, source) = block(doc);
    let tol = Tol::witness();
    let built = fixture::run_after(&doc, None, &EvalOptions::default());
    let twisted = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions {
            computing_twist: Some(twist()),
            ..EvalOptions::default()
        },
        tol,
    );
    let keys = |ev: &Evaluation<f64>| {
        let value = ev.value(source).expect("the block builds");
        (value.content_key, value.naming_key)
    };
    assert_eq!(keys(&built), keys(&twisted), "one node, one pair of keys");
    let mut memo = editor_core::PickMemo::new();
    let before = editor_core::NodePick::build_with(&built, source, 0, 0.1, tol, &mut memo)
        .expect("the block tessellates");
    memo.end_picture();
    let after = editor_core::NodePick::build_with(&twisted, source, 0, 0.1, tol, &mut memo)
        .expect("the twisted block tessellates");
    memo.end_picture();
    assert_eq!(
        (memo.node_misses(), memo.node_hits()),
        (1, 0),
        "the twisted run's body is tessellated, not served"
    );
    assert!(
        !std::ptr::eq(before.mesh(), after.mesh()),
        "two bodies, two meshes"
    );
}

/// **A measure between two copies moves neither body**
/// (`[placement.frame]`: "a reading within one operand is made in its own
/// coordinates, and only a reading between two goes through their
/// relative motion"). One block, placed twice: once slid up, once turned
/// a half turn about `z` and slid 3 along `x`. Each copy keeps the
/// block's `Arc`, so the measure's two references are one body in two
/// frames, and the distance between the first copy's `+x` wall (at
/// `x = 1`) and the second's (turned to face `−x`, at `x = 2`) is 1. The
/// measure reads each wall off the block as it stands and the second's
/// carrier through the relative motion, so the evaluation maps no body.
///
/// *Breaks if* the measure reads its other reference by moving its body
/// (`Framed::read_in`: one rigid map counted), or reads it without the
/// relative motion (the second wall read where the block stands, at
/// `x = 1`: a distance of 0).
#[test]
fn a_measure_between_two_copies_maps_no_body() {
    use editor_core::{MeasurePrimitive, SitedRef};
    let doc = ProfileDoc::empty(DocumentId::derive("e-measure-seats"), Tol::witness());
    let (doc, source) = block(doc);
    let (doc, up) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([0.0, 0.0, 0.25]),
    );
    let turned = editor_core::rotate_then_translate(
        [0.0, 0.0, 1.0],
        std::f64::consts::PI,
        [3.0, 0.0, 0.0],
        geom_core::Band::linear(Tol::witness()).unwrap(),
    )
    .unwrap();
    let (doc, over) = in_world(doc, source, &turned);
    let wall = fixture::fname(source, fixture::wall(&doc, source, 1));
    let (doc, measure) = fixture::measure_node(
        &doc,
        MeasurePrimitive::Distance { a: 0, b: 1 },
        vec![SitedRef::new(up, wall.clone()), SitedRef::new(over, wall)],
    );
    let before = EvalCounters::on_this_thread();
    let ev = fixture::run_after(&doc, None, &EvalOptions::default());
    let counted = EvalCounters::on_this_thread().since(before);
    let value = match ev.value(measure).map(|v| &v.payload) {
        Some(ValuePayload::Measure { value, .. }) => *value,
        other => panic!("the measure reads: {other:?}, {:?}", ev.node_error(measure)),
    };
    assert!(
        (value - 1.0).abs() < 1e-12,
        "the walls stand 1 apart where the copies put them: {value}"
    );
    assert_eq!(
        counted.rigid_maps, 0,
        "the measure maps neither copy's body: {counted:?}"
    );
    assert!(
        Arc::ptr_eq(
            framed(&ev, up).holding().arc(),
            framed(&ev, over).holding().arc()
        ),
        "the premise: both references are the block's own Arc"
    );
}

/// **A direction read off a turned copy is turned** (`[placement.frame]`,
/// a reading between two operands through their relative motion). One
/// block, placed twice: slid up, and turned a quarter turn about `z`. The
/// angle between the two copies' end-cap rims over the profile's first
/// segment is a right angle: the second rim's direction is read off the
/// block as it stands and turned through the relative motion.
///
/// *Breaks if* a line edge's direction is read in its own coordinates
/// and not mapped into the reader's frame (`topo::Seat::vec` as the
/// identity: the two rims read parallel, an angle of 0).
#[test]
fn an_angle_to_a_turned_copys_edge_reads_the_turn() {
    use editor_core::{MeasurePrimitive, SitedRef};
    let doc = ProfileDoc::empty(DocumentId::derive("e-angle-seats"), Tol::witness());
    let (doc, source) = block(doc);
    let (doc, up) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([0.0, 0.0, 0.25]),
    );
    let turned = editor_core::rotate_then_translate(
        [0.0, 0.0, 1.0],
        std::f64::consts::FRAC_PI_2,
        [3.0, 0.0, 0.0],
        geom_core::Band::linear(Tol::witness()).unwrap(),
    )
    .unwrap();
    let (doc, over) = in_world(doc, source, &turned);
    let rim = fixture::end_rim(&doc, source, 0);
    let (doc, measure) = fixture::measure_node(
        &doc,
        MeasurePrimitive::Angle { a: 0, b: 1 },
        vec![SitedRef::new(up, rim.clone()), SitedRef::new(over, rim)],
    );
    let ev = fixture::run_after(&doc, None, &EvalOptions::default());
    let value = match ev.value(measure).map(|v| &v.payload) {
        Some(ValuePayload::Measure { value, .. }) => *value,
        other => panic!("the angle reads: {other:?}, {:?}", ev.node_error(measure)),
    };
    assert!(
        (value - std::f64::consts::FRAC_PI_2).abs() < 1e-12,
        "the turned copy's rim reads a quarter turn off the first's: {value}"
    );
}

/// The one node of `doc` whose refusal every refusal reports (a node
/// reading a refused one reports that node's refusal), and its refusal:
/// the session box's finding alone, a point of the body shown past it,
/// naming the door `stood` says stood the body there, given the
/// refusing node.
fn the_one_box_refusal(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    stood: impl Fn(RecipeNodeId) -> editor_core::StoodBy,
) -> RecipeNodeId {
    let mut refusals: Vec<_> = doc
        .ids()
        .into_iter()
        .filter_map(|id| ev.node_error(id))
        .collect();
    refusals.dedup_by(|a, b| a.node == b.node);
    let [refused] = &refusals[..] else {
        panic!("one node refuses: {refusals:?}")
    };
    assert!(
        matches!(
            &refused.kind,
            editor_core::NodeErrorKind::PastSessionBox {
                stood: by,
                found: topo::BoxFinding::Outside(_),
            } if *by == stood(refused.node)
        ),
        "with the session box's finding alone, naming {:?}: {refused:?}",
        stood(refused.node)
    );
    refused.node
}

/// Its own placement stood the copy there.
fn its_placement(node: RecipeNodeId) -> editor_core::StoodBy {
    editor_core::StoodBy::Placement { placement: node }
}

/// **A copy placed past the session box refuses at its placement**
/// (`[placement.frame]`; the ruling on PR 7088): the door that places a
/// copy asks the box of where it stands (`topo::session_box_at`, the
/// question a move asks of its image, read off the copy's own data), and
/// no reader asks it. One block in the world, its copy 2 km along `x`,
/// and a measure between their `+x` walls: the far copy's placement
/// refuses with the session box's finding alone, and the measure,
/// poisoned by it, reads nothing. So does the same document with its
/// copies under a `⊔`: the placement refuses before the `⊔` grafts.
///
/// *Breaks if* no door asks the placement: the document with no `⊔`
/// then refuses nowhere and its measure reads 2 km, and the one with a
/// `⊔` refuses at the `⊔`.
#[test]
fn a_copy_placed_past_the_box_refuses_at_its_placement() {
    use editor_core::{MeasurePrimitive, SitedRef};
    let tol = Tol::witness();
    let doc = ProfileDoc::empty(DocumentId::derive("e-past-the-box"), tol);
    let (doc, source) = block(doc);
    let (doc, near) = in_world(doc, source, &editor_core::test_support::shift([0.0; 3]));
    let (doc, far) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([2000.0, 0.0, 0.0]),
    );
    let wall = fixture::fname(source, fixture::wall(&doc, source, 1));
    let (doc, measure) = fixture::measure_node(
        &doc,
        MeasurePrimitive::Distance { a: 0, b: 1 },
        vec![SitedRef::new(near, wall.clone()), SitedRef::new(far, wall)],
    );
    for doc in [doc.clone(), fixture::assemble_world_copies(doc)] {
        let ev = fixture::run_after(&doc, None, &EvalOptions::default());
        assert_eq!(
            the_one_box_refusal(&doc, &ev, its_placement),
            far,
            "the far placement refuses"
        );
        assert!(
            ev.value(measure).is_none(),
            "the measure reads nothing past a refused copy"
        );
    }
}

/// **A copy whose faces' bound alone reaches past the box refuses at its
/// placement as a limit, the body maybe inside** (`BoxFinding::Unshown`
/// at a door that moves a body). The loft prism (`sweep::test_support`'s
/// `loft_prism`: a square, a trapezoid flared to `x = ±1.375`, a square,
/// at `z = 0, 1, 2`, interpolated at degree 2) has a spline `+x` wall
/// whose points reach `x = 1.375` and whose control net, its cover,
/// reaches `x = 1.75`. Placed 998.5 m along `x`, the wall stands at
/// 999.875 m, inside the box, and its cover at 1000.25 m, past it: the
/// placement refuses naming itself, the `+x` face and 0.25 m, and its
/// sentence says the copy may stand past the box, never that it does.
/// *Breaks if* the door's box finding is read as a point past the box
/// (`Outside`), or the limit is said as a body past it.
#[test]
fn a_copy_whose_cover_alone_is_past_the_box_refuses_at_its_placement_as_a_limit() {
    let tol = Tol::witness();
    let doc = ProfileDoc::empty(DocumentId::derive("e-cover-past-the-box"), tol);
    let mut profiles = Vec::new();
    let mut doc = doc;
    for corners in [
        fixture::square(0.0, 0.0, 1.0),
        vec![(-1.375, -1.0), (1.375, -1.0), (1.0, 1.0), (-1.0, 1.0)],
        fixture::square(0.0, 0.0, 1.0),
    ] {
        let (d, p) = fixture::insert(doc, Node::Profile(fixture::desc(vec![corners])));
        doc = d;
        profiles.push(p);
    }
    let up = |profile: RecipeNodeId, z: f64| editor_core::LoftSection {
        id: None,
        profile: profile.into(),
        station: vec![editor_core::StationMove::Slide {
            along: editor_core::Axis3::Z,
            by: len(z),
        }],
    };
    let (doc, loft) = fixture::insert(
        doc,
        Node::Loft {
            first: profiles[0].into(),
            first_id: None,
            then: vec![up(profiles[1], 1.0), up(profiles[2], 2.0)],
            points: Default::default(),
            matching: editor_core::LoftMatch::InOrder,
            v_degree: editor_core::Formula::count(2),
        },
    );
    let (doc, copy) = in_world(
        doc,
        loft,
        &editor_core::test_support::shift([998.5, 0.0, 0.0]),
    );
    let ev = fixture::run_after(&doc, None, &EvalOptions::default());
    assert!(ev.value(loft).is_some(), "the loft stands inside the box");
    let refused = ev.node_error(copy).expect("the copy refuses");
    let editor_core::NodeErrorKind::PastSessionBox {
        stood: editor_core::StoodBy::Placement { placement },
        found: topo::BoxFinding::Unshown(walls),
    } = &refused.kind
    else {
        panic!("the copy's placement refuses as a limit: {refused:?}")
    };
    assert_eq!(*placement, copy, "naming its own placement");
    let read: Vec<_> = walls
        .iter()
        .map(|p| (p.wall, p.margin.readable_below_zero().to_string()))
        .collect();
    assert!(
        matches!(&read[..], [(wall, by)] if *wall == topo::BoxWall::ALL[0]
            && by.parse::<f64>().is_ok_and(|m| (m - 0.25).abs() < 1e-6)),
        "the cover past the +x face by 0.25 m: {read:?}"
    );
    let said = refused.kind.to_string();
    assert!(
        said.contains("may stand its copy past the session box")
            && said.contains("may lie inside")
            && !said.contains(" stands its copy"),
        "the sentence says the copy may stand past the box: {said}"
    );
}

/// **A mirror of a placed copy that stands past the box refuses at the
/// mirror** (`[placement.frame]`; the one-input operations whose result
/// can stand past their operand ask where it stands, as a placement
/// does). A block's copy at 998.5 m along `x` stands inside the box;
/// mirrored across its own `+x` wall it reaches 1000.5 m. The mirror
/// refuses with the session box's finding alone, naming its reflection,
/// and a measure from a block at the origin to the image reads nothing.
/// The image stands at `x ∈ [1, 2]` in the copy's own coordinates, inside
/// the box, so this is the mirror's second ask, of where its result
/// stands in the copy's frame; its first, of the reflected body in its
/// own coordinates, is
/// `a_mirror_is_a_construction::a_mirror_standing_its_image_past_the_box_refuses_naming_the_reflection`.
///
/// *Breaks if* the mirror keeps the copy's frame without asking: the
/// image then builds, and the measure reads it about 999 m off.
#[test]
fn a_mirror_past_the_box_refuses_at_the_mirror() {
    use editor_core::{MeasurePrimitive, Operand, SitedRef};
    let tol = Tol::witness();
    let doc = ProfileDoc::empty(DocumentId::derive("e-mirror-past-the-box"), tol);
    let (doc, source) = block(doc);
    let (doc, near) = in_world(doc, source, &editor_core::test_support::shift([0.0; 3]));
    let (doc, copy) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([998.5, 0.0, 0.0]),
    );
    let plane = fixture::plane_on(&doc, copy, [1.0, 0.5, 0.5], [1.0, 0.0, 0.0]);
    let (doc, mirror) = fixture::insert(
        doc,
        Node::Mirror {
            body: Operand::output(copy, 0).into(),
            plane,
        },
    );
    let wall = fixture::fname(source, fixture::wall(&doc, source, 1));
    let (doc, measure) = fixture::measure_node(
        &doc,
        MeasurePrimitive::Distance { a: 0, b: 1 },
        vec![
            SitedRef::new(near, wall.clone()),
            SitedRef::new(mirror, wall),
        ],
    );
    let ev = fixture::run_after(&doc, None, &EvalOptions::default());
    assert!(ev.value(copy).is_some(), "the copy stands inside the box");
    assert_eq!(
        the_one_box_refusal(&doc, &ev, |_| editor_core::StoodBy::Reflection),
        mirror,
        "the mirror refuses"
    );
    assert!(
        ev.value(measure).is_none(),
        "the measure reads nothing past a refused mirror"
    );
}

/// **Each copy is asked where it stands in its space, not relative to
/// another**: two copies of one block at 1999 m and 2002 m along `x`,
/// under a `⊔`, both past the 1 km box. Each placement asks the box of
/// where its copy stands in the world (`Framed::asked_where_it_stands`,
/// the copy's own frame into its space), and both refuse, each at its
/// own placement, before the `⊔` reads either.
///
/// The `⊔`'s own ask is not this row's lever: a gather asks of each
/// image read into its computing frame (`Framed::read_in`), a frame
/// artefact that refuses two copies at +900 m and −900 m, a valid
/// document (`work/onehome/an-operation-over-far-apart-copies-has-no-conditioned-computing-frame.md`).
///
/// *Breaks if* the placement asks relative to an operand's frame, or no
/// placement asks (then no node refuses, as on main before the door).
#[test]
fn two_far_copies_refuse_each_at_its_placement() {
    let tol = Tol::witness();
    let doc = ProfileDoc::empty(DocumentId::derive("e-two-far-copies"), tol);
    let (doc, source) = block(doc);
    let (doc, a) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([1999.0, 0.0, 0.0]),
    );
    let (doc, b) = in_world(
        doc,
        source,
        &editor_core::test_support::shift([2002.0, 0.0, 0.0]),
    );
    let doc = fixture::assemble_world_copies(doc);
    let ev = fixture::run_after(&doc, None, &EvalOptions::default());
    for copy in [a, b] {
        assert!(
            matches!(
                ev.node_error(copy).map(|e| (e.node, &e.kind)),
                Some((node, editor_core::NodeErrorKind::PastSessionBox {
                    stood: editor_core::StoodBy::Placement { placement },
                    found: topo::BoxFinding::Outside(_),
                }))
                    if node == copy && *placement == copy
            ),
            "the copy refuses at its own placement: {:?}",
            ev.node_error(copy)
        );
    }
}

/// **The placement's ask reads the image's own reach, an edge's arc
/// included**: a disc of radius 10 extruded 1 m, its circular rims'
/// vertices on its own `+x`, turned onto the world's `+y` by a quarter
/// turn about `z` and placed 995 m along `x`. Every vertex stands inside the box (the premise, read off
/// the copy in the world), and each rim's arc reaches 1005 m along `x`,
/// so the placement refuses with the session box's finding, as the
/// moved image's ask refuses it (`session_box::body_reach`: each
/// vertex, and each edge's coordinate reach read off its cover).
/// *Breaks if* the door's ask reads the vertices alone.
#[test]
fn a_copy_whose_rim_reaches_past_the_box_refuses_at_its_placement() {
    let tol = Tol::witness();
    let doc = ProfileDoc::empty(DocumentId::derive("e-rim-past-the-box"), tol);
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(editor_core::ProfileProgram {
            loops: vec![
                editor_core::LoopProgram::circle(0.0, 0.0, 10.0)
                    .expect("a circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, disc) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let at = |x: f64| {
        editor_core::test_support::pose(
            [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            [x, 0.0, 0.0],
        )
    };
    let (inside, copy) = in_world(doc.clone(), disc, &at(900.0));
    let ev = fixture::run_after(&inside, None, &EvalOptions::default());
    let Some(ValuePayload::Body(framed)) = ev.value(copy).map(|v| &v.payload) else {
        panic!("the copy at 900 m evaluates: {:?}", ev.node_error(copy))
    };
    let world = fixture::in_space(framed);
    let vertex_reach = world
        .vertex_points()
        .map(|(_, p)| p.x.abs().max(p.y.abs()).max(p.z.abs()))
        .fold(0.0_f64, f64::max);
    assert!(
        (vertex_reach - 900.0).abs() < 1e-9,
        "the premise: the rims' vertices stand on the copy's own +y, at 900 m along x: {vertex_reach}"
    );
    let (past, far) = in_world(doc, disc, &at(995.0));
    let ev = fixture::run_after(&past, None, &EvalOptions::default());
    assert_eq!(
        the_one_box_refusal(&past, &ev, its_placement),
        far,
        "the placement refuses"
    );
}

/// **A placed copy whose bulge alone stands past the box refuses at its
/// placement**
/// (`work/oneround/the-session-box-reach-misses-a-curved-faces-bulge.md`,
/// the third example: a one-input operation on a placed copy, which no
/// door re-asks, would mint edges on that bulge). A ball of radius 50
/// revolved about its own `y`, copied into the world 975 m along `z`: its
/// top, at 1025 m, is interior to a face, on no vertex or edge, and the
/// placement's ask reads it off the face (its sphere's pole placed on
/// it). The copy refuses with the session box's finding alone, so no
/// operation reads it. The same ball copied 940 m along `z` evaluates.
/// A split of the copy itself is not this row's: a split through a
/// sphere face is a typed frontier (`CurvedBooleanUnsupported`).
///
/// *Breaks if* the placing door reads the copy's vertices and edges
/// alone: the far copy then evaluates.
#[test]
fn a_copy_whose_bulge_alone_is_past_the_box_refuses_at_its_placement() {
    use crate::fixture::{ang, len2, revolve_about, scl};
    use editor_core::{LoopProgram, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget};
    let tol = Tol::witness();
    let r = 50.0;
    let doc = ProfileDoc::empty(DocumentId::derive("e-bulge-past-the-box"), tol);
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Chain(vec![
                    ProgramStep::Start(len2([0.0, -r])),
                    ProgramStep::ArcTo(ProgramArcData::Bulge {
                        target: ProgramTarget::Point(len2([0.0, r])),
                        b: scl(1.0),
                    }),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ])
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ball) = fixture::insert(
        doc,
        revolve_about(
            profile,
            (0.0, 0.0),
            fixture::along_y(),
            ang(std::f64::consts::TAU),
        ),
    );
    for (z, past) in [(975.0, true), (940.0, false)] {
        let (doc, copy) = editor_core::test_support::in_world(
            doc.clone(),
            editor_core::Operand::output(ball, 0),
            &editor_core::test_support::shift([0.0, 0.0, z]),
            tol,
        );
        let ev = fixture::run_after(&doc, None, &EvalOptions::default());
        if past {
            assert_eq!(
                the_one_box_refusal(&doc, &ev, its_placement),
                copy,
                "the copy refuses"
            );
        } else {
            assert!(
                ev.value(copy).is_some(),
                "the copy at {z} m evaluates: {:?}",
                ev.node_error(copy)
            );
        }
    }
}
