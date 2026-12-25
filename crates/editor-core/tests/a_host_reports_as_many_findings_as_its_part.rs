//! **A host reports as many findings as its part does, by every shape that
//! reads the part's copy** (DESIGN `[assertions]`: a finding "is reported
//! once there, however many times its body is placed or read"): a mirror's
//! image, a pattern and its members, an instance that is itself a family,
//! several instances, and documents four deep. No fewer either: a part with
//! two equal findings has two in every host.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, len, on_frame, square};
use editor_core::{
    AtRestEvidence, Bodies, BodyRead, CheckEvidence, CheckFinding, DocEdit, DocRef, EvalOptions,
    Formula, Node, Operand, ProfileDoc, RecipeNodeId, VarId,
};
use fixture::resolver::{PartStore, with_resolver};
use geom_core::Tol;

fn doc(label: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(label, Tol::witness())
}

/// `node` inserted alone: no product written over the world's copies.
fn put(doc: ProfileDoc, node: editor_core::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let (doc, minted) = fixture::step(
        doc,
        DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
    );
    (doc, minted.expect("an insert mints its node"))
}

/// `node`, a placement, as a family of `count` copies 5 apart along y.
fn put_family(
    doc: ProfileDoc,
    count: i64,
    node: impl FnOnce(Vec<editor_core::Constraint<Formula>>) -> editor_core::AuthoredNode,
) -> (ProfileDoc, RecipeNodeId) {
    let name = fixture::fresh_index_name(&doc);
    let (doc, k) = fixture::index(doc, &name, count);
    let along = fixture::slides_along(k, [0.0, 1.0, 0.0], 5.0);
    let placed = editor_core::Placed::of(&doc, Vec::new(), along);
    let (doc, row) = put(doc, node(placed.bundle()));
    let copy = doc.output(row, 0).expect("a placement defines its copy");
    (fixture::yield_more(doc, k, &[copy]), row)
}

/// An instance that is itself a family.
fn instance_family(doc: ProfileDoc, part: DocRef, count: i64) -> (ProfileDoc, RecipeNodeId) {
    put_family(doc, count, |bundle| {
        Node::instantiate_part(part, Operand::Var(VarId::WORLD), bundle)
    })
}

fn member(doc: ProfileDoc, family: RecipeNodeId, i: i64) -> (ProfileDoc, RecipeNodeId) {
    let node = fixture::member_node(&doc, family, vec![Formula::count(i)]);
    put(doc, node)
}

/// A block at `(x, y)` of half-width `half`, `height` tall, its body and
/// its copy in the world, read by nothing.
fn block(
    doc: ProfileDoc,
    [x, y]: [f64; 2],
    half: f64,
    height: f64,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(x, y, half)],
    );
    let (doc, body) = put(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    );
    let (doc, copy) = put(doc, fixture::stood(body));
    (doc, body, copy)
}

fn members(nodes: &[RecipeNodeId]) -> Bodies<BodyRead<Formula>> {
    Bodies::spelled(
        nodes
            .iter()
            .map(|&n| BodyRead::plain(Operand::Node(n)))
            .collect(),
    )
}

fn assembled(doc: ProfileDoc, nodes: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    put(
        doc,
        Node::Assemble {
            members: members(nodes),
        },
    )
}

fn set_product(doc: ProfileDoc, at: RecipeNodeId) -> ProfileDoc {
    fixture::step(
        doc,
        DocEdit::SetProduct {
            product: Some(Operand::output(at, 0)),
        },
    )
    .0
}

const OVERLAPS: f64 = 0.45;

fn in_band() -> f64 {
    0.5 + 3.0 * Tol::witness().eps()
}

const KINDS: [&str; 2] = ["overlap", "in-band"];

fn at(kind: &str) -> f64 {
    if kind == "overlap" {
        OVERLAPS
    } else {
        in_band()
    }
}

/// A unit block and a smaller one whose −x wall stands at `x`.
fn pair(doc: ProfileDoc, x: f64) -> (ProfileDoc, [RecipeNodeId; 2], [RecipeNodeId; 2]) {
    let (doc, a, p) = block(doc, [0.0, 0.0], 0.5, 1.0);
    let (doc, b, q) = block(doc, [x + 0.3, 0.1], 0.3, 0.5);
    let up = editor_core::Frame::translation([0.0, 0.0, 0.25]);
    let doc = fixture::pin(doc, q, &up, &EvalOptions::default());
    (doc, [a, b], [p, q])
}

/// A part whose product is `a ⊔ b`, the pair of `kind`.
fn part(kind: &str) -> ProfileDoc {
    let (d, _, pq) = pair(doc(&format!("shape-part-{kind}")), at(kind));
    let (d, both) = assembled(d, &pq);
    set_product(d, both)
}

/// As [`part`], with a second `⊔` over the same two copies.
fn part_twice(kind: &str) -> ProfileDoc {
    let (d, _, pq) = pair(doc(&format!("shape-part-twice-{kind}")), at(kind));
    let (d, both) = assembled(d, &pq);
    let (d, _) = assembled(d, &pq);
    set_product(d, both)
}

fn store_of(parts: &[&ProfileDoc]) -> (Vec<DocRef>, EvalOptions) {
    let mut store = PartStore::new();
    let refs = parts
        .iter()
        .map(|p| store.insert((*p).clone(), Tol::witness()))
        .collect();
    (refs, with_resolver(store))
}

/// `(the parts' findings, the host's own)`.
fn counts(doc: &ProfileDoc, opts: &EvalOptions) -> (usize, usize) {
    let found = fixture::at_rest(doc, &fixture::run(doc, opts)).expect("the check runs");
    let carried = found.iter().filter(|f| is_carried(f)).count();
    (carried, found.len() - carried)
}

/// Whether `f` is a part's.
fn is_carried(f: &CheckFinding) -> bool {
    matches!(
        f.evidence,
        CheckEvidence::CarriedInterference { .. }
            | CheckEvidence::AtRest {
                evidence: AtRestEvidence::Carried(_)
            }
    )
}

fn instance(doc: ProfileDoc, part: DocRef) -> (ProfileDoc, RecipeNodeId) {
    put(doc, fixture::mated_instance(part))
}

/// An instance pinned `[x, y]` off.
fn instance_at(doc: ProfileDoc, part: DocRef, [x, y]: [f64; 2]) -> (ProfileDoc, RecipeNodeId) {
    let (doc, i) = instance(doc, part);
    let at = editor_core::Frame::translation([x, y, 0.0]);
    let doc = fixture::pin(doc, i, &at, &EvalOptions::default());
    (doc, i)
}

/// The image of `of` across `x = -3`, stood in the world.
fn mirrored(doc: ProfileDoc, of: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let (doc, _, k) = block(doc, [-3.5, 0.0], 0.1, 0.1);
    let plane = fixture::plane_on(&doc, k, [-3.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let (doc, image) = put(
        doc,
        Node::Mirror {
            body: Operand::output(of, 0).into(),
            plane,
        },
    );
    put(doc, fixture::stood(image))
}

/// **The part's one finding is reported once, by every shape.**
///
/// *Breaks if* a finding is reported once for each route, copy or member
/// it is reached through.
#[test]
fn a_parts_one_finding_is_reported_once_by_every_shape() {
    let mut wrong = Vec::new();
    for kind in KINDS {
        let p = part(kind);
        let n = counts(&p, &EvalOptions::default()).1;
        assert_eq!(n, 1, "the premise");
        let (refs, opts) = store_of(&[&p]);
        let r = refs[0];
        let clean = |label: &str| {
            let (d, _, c) = block(doc(&format!("shape-{kind}-{label}")), [80.0, 0.0], 0.5, 1.0);
            (d, c)
        };
        let mut hosts: Vec<(&str, ProfileDoc)> = Vec::new();
        // Nothing reads the instance, in the world; no product at all.
        let (d, _) = instance(doc(&format!("shape-{kind}-alone")), r);
        hosts.push(("alone, no product", d));
        let (d, c) = clean("unread");
        let (d, _) = instance(d, r);
        hosts.push(("unread in the world", set_product(d, c)));
        // Two instances, one mirrored, one patterned, a member picked.
        let (d, c) = clean("many");
        let (d, i) = instance(d, r);
        let (d, j) = instance_at(d, r, [0.0, 9.0]);
        let (d, image) = mirrored(d, i);
        let (d, family) = put_family(d, 3, |bundle| {
            Node::place(j, Operand::Var(VarId::WORLD), bundle)
        });
        let (d, first) = member(d, family, 0);
        let (d, second) = member(d, family, 2);
        let (d, _) = assembled(d, &[first, second]);
        hosts.push((
            "two instances, a mirror, a pattern, two picks; product clean",
            set_product(d.clone(), c),
        ));
        let (d, all) = assembled(d, &[i, image]);
        hosts.push((
            "the same, product reads it and its image",
            set_product(d, all),
        ));
        // The image alone.
        let (d, i) = instance(doc(&format!("shape-{kind}-image")), r);
        let (d, image) = mirrored(d, i);
        hosts.push(("mirror alone", set_product(d, image)));
        // An instance that is itself a family.
        let (d, c) = clean("family");
        let (d, _) = instance_family(d, r, 3);
        hosts.push(("an instance that is a family", set_product(d, c)));
        for (what, host) in hosts {
            let got = counts(&host, &opts);
            if got != (1, 0) {
                wrong.push(format!("{kind}: {what}: {got:?}"));
            }
        }
        // Mid holds the part three times, top holds mid twice and the part.
        let (mid, a) = instance(doc(&format!("shape-{kind}-mid")), r);
        let (mid, b) = instance_at(mid, r, [0.0, 9.0]);
        let (mid, _) = instance_at(mid, r, [0.0, 18.0]);
        let (mid, ab) = assembled(mid, &[a, b]);
        let mid = set_product(mid, ab);
        let (refs, opts) = store_of(&[&p, &mid]);
        let (top3, x) = instance(doc(&format!("shape-{kind}-top3")), refs[1]);
        let top3 = set_product(top3, x);
        let (refs, opts4) = store_of(&[&p, &mid, &top3]);
        for direct_first in [true, false] {
            let mut d = clean(&format!("deep-{direct_first}")).0;
            let mut order = vec![
                (refs[0], 0.0),
                (refs[1], 30.0),
                (refs[1], 60.0),
                (refs[2], 90.0),
            ];
            if !direct_first {
                order.reverse();
            }
            for (r, y) in order {
                d = instance_at(d, r, [0.0, y]).0;
            }
            let got = counts(&d, &opts4);
            if got != (1, 0) {
                wrong.push(format!("{kind}: deep {direct_first}: {got:?}"));
            }
        }
        let got = counts(&mid, &opts);
        if got != (1, 0) {
            wrong.push(format!("{kind}: mid: {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A part of two pairs of `kind`, 20 apart, under one `⊔`.
fn part_two_pairs(kind: &str) -> ProfileDoc {
    let (d, _, pq) = pair(doc(&format!("shape-part-two-pairs-{kind}")), at(kind));
    let (d, image) = mirrored(d, pq[0]);
    let (d, image_q) = mirrored(d, pq[1]);
    let (d, both) = assembled(d, &[pq[0], pq[1], image, image_q]);
    set_product(d, both)
}

/// **Every host of a part reports as many findings as the part does**,
/// an instance that is a family among them: a part of two `⊔`s over one
/// pair, and a part of two pairs under one `⊔`.
///
/// *Breaks if* an overlap crosses without the `⊔` that found it and a
/// family drops a finding equal to one it holds: the family of the part
/// with two `⊔`s then reports one. (The family's rule alone is held by
/// `eval::carry::tests::a_family_keeps_two_equal_findings_of_one_part`.)
#[test]
fn a_part_of_two_equal_findings_has_two_in_every_host() {
    let mut wrong = Vec::new();
    for kind in KINDS {
        for (shape, p) in [
            ("two assembles", part_twice(kind)),
            ("two pairs", part_two_pairs(kind)),
        ] {
            let n = counts(&p, &EvalOptions::default()).1;
            assert_eq!(n, 2, "{kind}, {shape}: the premise");
            let (refs, opts) = store_of(&[&p]);
            let label = |host: &str| doc(&format!("many-{kind}-{shape}-{host}"));
            let (plain, i) = instance(label("plain"), refs[0]);
            let plain = set_product(plain, i);
            let (family, i) = instance_family(label("family"), refs[0], 2);
            let (family, one) = member(family, i, 0);
            let family = set_product(family, one);
            for (what, host) in [("plain", plain), ("family", family)] {
                let got = counts(&host, &opts);
                if got != (n, 0) {
                    wrong.push(format!(
                        "{kind}, {shape}, {what}: the part says {n}, the host {got:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
