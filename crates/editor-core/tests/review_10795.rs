//! Review probes for PR 10795: how many findings of a part a host's
//! at-rest check reports, by the shape that reads the part's copy.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, len, on_frame, square};
use editor_core::{
    AssertionRelation, Bodies, BodyRead, CheckFinding, DocEdit, DocRef, EvalOptions, Formula, Node,
    Operand, ProfileDoc, RecipeNodeId, VarId,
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
    let (d, _, pq) = pair(doc(&format!("rv-part-{kind}")), at(kind));
    let (d, both) = assembled(d, &pq);
    set_product(d, both)
}

/// As [`part`], with a second `⊔` over the same two copies.
fn part_twice(kind: &str) -> ProfileDoc {
    let (d, _, pq) = pair(doc(&format!("rv-part-twice-{kind}")), at(kind));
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

fn report(doc: &ProfileDoc, opts: &EvalOptions) -> Result<Vec<CheckFinding>, String> {
    fixture::at_rest(doc, &fixture::run(doc, opts)).map_err(|e| format!("{e:?}"))
}

fn is_carried(f: &CheckFinding) -> bool {
    format!("{:?}", f.evidence).contains("Route {")
}

/// `(the parts' findings, the host's own)`, printed.
fn counts(what: &str, doc: &ProfileDoc, opts: &EvalOptions) -> (usize, usize) {
    match report(doc, opts) {
        Ok(found) => {
            let (parts, own): (Vec<_>, Vec<_>) = found.iter().partition(|f| is_carried(f));
            println!("## {what}: parts' {}, own {}", parts.len(), own.len());
            for f in &found {
                println!("   {} quiet={}", f, f.quiet.is_some());
            }
            (parts.len(), own.len())
        }
        Err(e) => {
            println!("## {what}: no report: {}", &e[..e.len().min(200)]);
            (usize::MAX, usize::MAX)
        }
    }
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
#[test]
fn once_by_every_shape() {
    let mut wrong = Vec::new();
    for kind in KINDS {
        let p = part(kind);
        let n = counts(&format!("{kind}: the part"), &p, &EvalOptions::default()).1;
        assert_eq!(n, 1, "the premise");
        let (refs, opts) = store_of(&[&p]);
        let r = refs[0];
        let clean = |label: &str| {
            let (d, _, c) = block(doc(&format!("rv-{kind}-{label}")), [80.0, 0.0], 0.5, 1.0);
            (d, c)
        };
        let mut hosts: Vec<(&str, ProfileDoc)> = Vec::new();
        // Nothing reads the instance, in the world; no product at all.
        let (d, _) = instance(doc(&format!("rv-{kind}-alone")), r);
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
        let (d, i) = instance(doc(&format!("rv-{kind}-image")), r);
        let (d, image) = mirrored(d, i);
        hosts.push(("mirror alone", set_product(d, image)));
        // An instance that is itself a family.
        let (d, c) = clean("family");
        let (d, _) = instance_family(d, r, 3);
        hosts.push(("an instance that is a family", set_product(d, c)));
        for (what, host) in hosts {
            let got = counts(&format!("{kind}: {what}"), &host, &opts);
            if got != (1, 0) {
                wrong.push(format!("{kind}: {what}: {got:?}"));
            }
        }
        // Mid holds the part three times, top holds mid twice and the part.
        let (mid, a) = instance(doc(&format!("rv-{kind}-mid")), r);
        let (mid, b) = instance_at(mid, r, [0.0, 9.0]);
        let (mid, _) = instance_at(mid, r, [0.0, 18.0]);
        let (mid, ab) = assembled(mid, &[a, b]);
        let mid = set_product(mid, ab);
        let (refs, opts) = store_of(&[&p, &mid]);
        let (top3, x) = instance(doc(&format!("rv-{kind}-top3")), refs[1]);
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
            let got = counts(
                &format!("{kind}: four deep, direct first {direct_first}"),
                &d,
                &opts4,
            );
            if got != (1, 0) {
                wrong.push(format!("{kind}: deep {direct_first}: {got:?}"));
            }
        }
        let got = counts(&format!("{kind}: mid itself"), &mid, &opts);
        if got != (1, 0) {
            wrong.push(format!("{kind}: mid: {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A part of two pairs of `kind`, 20 apart, under one `⊔`.
fn part_two_pairs(kind: &str) -> ProfileDoc {
    let (d, _, pq) = pair(doc(&format!("rv-part-two-pairs-{kind}")), at(kind));
    let (d, image) = mirrored(d, pq[0]);
    let (d, image_q) = mirrored(d, pq[1]);
    let (d, both) = assembled(d, &[pq[0], pq[1], image, image_q]);
    set_product(d, both)
}

/// **Every host of a part reports as many findings as the part does**,
/// an instance that is a family among them: a part of two `⊔`s over one
/// pair, and a part of two pairs under one `⊔`.
#[test]
fn a_host_reports_as_many_as_the_part() {
    let mut wrong = Vec::new();
    for kind in KINDS {
        for (shape, p) in [
            ("two assembles", part_twice(kind)),
            ("two pairs", part_two_pairs(kind)),
        ] {
            let n = counts(
                &format!("{kind}, {shape}: the part"),
                &p,
                &EvalOptions::default(),
            )
            .1;
            assert_eq!(n, 2, "{kind}, {shape}: the premise");
            let (refs, opts) = store_of(&[&p]);
            let label = |host: &str| doc(&format!("rv2-{kind}-{shape}-{host}"));
            let (plain, i) = instance(label("plain"), refs[0]);
            let plain = set_product(plain, i);
            let (family, i) = instance_family(label("family"), refs[0], 2);
            let (family, one) = member(family, i, 0);
            let family = set_product(family, one);
            for (what, host) in [("plain", plain), ("family", family)] {
                let got = counts(&format!("{kind}, {shape}: {what}"), &host, &opts);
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

/// **What a cut's second report says, and what quiets it**: in a host of
/// a part, the part's pair asserted and not; and in one document.
#[test]
fn what_a_cut_repeats_and_what_quiets_it() {
    for kind in KINDS {
        for asserted in [false, true] {
            if asserted && kind != "overlap" {
                continue;
            }
            let (d, bodies, pq) = pair(doc(&format!("rv3-{kind}-{asserted}")), at(kind));
            let walls = (
                crate::intent_s5_b_interference::plus_x(&d, bodies[0]),
                crate::intent_s5_b_interference::minus_x(&d, bodies[1]),
            );
            let d = if asserted {
                crate::intent_s5_b_interference::gap_at_copies(
                    d,
                    (pq[0], walls.0),
                    (pq[1], walls.1),
                    AssertionRelation::AtMost,
                    -0.01,
                )
                .0
            } else {
                d
            };
            let (d, both) = assembled(d, &pq);
            let p = set_product(d.clone(), both);
            let cut = |d: ProfileDoc, from: RecipeNodeId| {
                let (d, _, tool) = block(d, [-0.5, 0.25], 0.1, 0.25);
                let (d, cut) = put(
                    d,
                    Node::Subtract {
                        from: Operand::output(from, 0).into(),
                        tool: tool.into(),
                    },
                );
                set_product(d, cut)
            };
            counts(
                &format!("{kind}, asserted {asserted}: one document, cut over its assemble"),
                &cut(d, both),
                &EvalOptions::default(),
            );
            let (refs, opts) = store_of(&[&p]);
            let (h, i) = instance(doc(&format!("rv3-host-{kind}-{asserted}")), refs[0]);
            counts(
                &format!("{kind}, asserted {asserted}: a host's cut"),
                &cut(h, i),
                &opts,
            );
        }
    }
}

/// **What a part's findings cost a host's check**: gathers and time, by
/// how many spaces the part has and how many copies the host places.
#[test]
#[ignore = "a measurement, printed"]
fn what_a_hosts_check_costs() {
    use editor_core::gathers_on_this_thread as gathers;
    for spaces in [1usize, 5, 17] {
        let label = format!("rv4-{spaces}");
        let (d, _, c) = block(doc(&label), [80.0, 0.0], 0.5, 1.0);
        let mut d = set_product(d, c);
        for _ in 0..spaces {
            let (next, _, pq) = pair(d, OVERLAPS);
            d = assembled(next, &pq).0;
        }
        let t = std::time::Instant::now();
        let before = gathers();
        let ev = fixture::run(&d, &EvalOptions::default());
        let evaluated = gathers();
        let found = fixture::at_rest(&d, &ev).unwrap().len();
        let once = gathers();
        fixture::at_rest(&d, &ev).unwrap();
        println!(
            "part of {spaces}: {found} findings; gathers: evaluate {}, check {}, again {}; {:?}",
            evaluated - before,
            once - evaluated,
            gathers() - once,
            t.elapsed()
        );
        let (refs, opts) = store_of(&[&d]);
        for copies in [1usize, 4, 100] {
            let (mut h, i) = instance(doc(&format!("rv4-host-{spaces}-{copies}")), refs[0]);
            for _ in 1..copies {
                h = put(h, fixture::stood(i)).0;
            }
            let h = set_product(h, i);
            let before = gathers();
            let ev = fixture::run(&h, &opts);
            let evaluated = gathers();
            let found = fixture::at_rest(&h, &ev).unwrap().len();
            let checked = gathers();
            let t = std::time::Instant::now();
            fixture::at_rest(&h, &ev).unwrap();
            println!(
                "  host of {copies}: {found}; gathers: evaluate {}, check {}, again {}; again {:?}",
                evaluated - before,
                checked - evaluated,
                gathers() - checked,
                t.elapsed()
            );
        }
    }
}
