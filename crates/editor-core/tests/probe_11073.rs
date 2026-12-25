//! Review probes of PR 11073: rows of a grid in a list.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::fixture::{self, insert, step};
use editor_core::{
    AuthoredNode, Bodies, BodyRead, Coord, Dimension, DocEdit, Evaluation, Formula, FreeVar, Node,
    Operand, ProfileDoc, RecipeNodeId, Spell, TargetAxis, VarDecl, VarId, VarName,
};
use geom_core::Tol;

fn count(i: i64) -> Formula {
    Formula::count(i)
}

fn block() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("probe-11073", Tol::witness());
    let square = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let (doc, block) = fixture::prism(doc, square, 1.0);
    BLOCK.with(|b| b.set(Some(block)));
    (doc, block)
}

thread_local! {
    static BLOCK: std::cell::Cell<Option<RecipeNodeId>> = const { std::cell::Cell::new(None) };
}

/// `i`, `j` in i, `k` in j, by the counts given.
fn grid(doc: ProfileDoc, body: RecipeNodeId, counts: Vec<Formula>) -> (ProfileDoc, RecipeNodeId, Vec<VarId>) {
    let mut doc = doc;
    let mut over = Vec::new();
    let mut slides = Vec::new();
    for ((count, name), axis) in counts.into_iter().zip(["i", "j", "k"]).zip([
        TargetAxis::X,
        TargetAxis::Y,
        TargetAxis::Z,
    ]) {
        let (next, index) = fixture::index_of(doc, name, count, over.last().copied());
        doc = next;
        over.push(index);
        let by = Formula::mul(fixture::scalar_of(index), fixture::len(2.0)).unwrap();
        slides.push((Coord::slide(axis), by));
    }
    let (doc, grid) = fixture::family_of(doc, body, slides);
    (doc, grid, over)
}

fn entry(grid: RecipeNodeId, row: &[i64], less: &[Vec<i64>]) -> Spell<Formula> {
    let key = |key: &[i64]| key.iter().map(|&i| count(i)).collect::<Vec<_>>();
    Spell::less(
        BodyRead::indexed(Operand::Node(grid), key(row)),
        less.iter().map(|at| key(at)).collect(),
    )
}

fn assemble(entries: Vec<Spell<Formula>>) -> AuthoredNode {
    Node::Assemble { members: Bodies::Spelled(entries) }
}

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &editor_core::EvalOptions::default())
}

/// The cells standing in `id`, read in the frame of `block`, or its refusal.
fn held(ev: &Evaluation<f64>, id: RecipeNodeId) -> Result<BTreeSet<[i64; 3]>, String> {
    let block = BLOCK.with(|b| b.get()).expect("the block");
    let still = match ev.value(block).map(|v| v.payload.one_body()) {
        Some(Some(Some(body))) => body,
        _ => panic!("the block builds"),
    };
    let body = match ev.value(id).map(|v| v.payload.one_body()) {
        Some(Some(Some(body))) => body,
        Some(Some(None)) => return Ok(BTreeSet::new()),
        _ => {
            return Err(format!(
                "{:?}",
                fixture::own_failure(ev, id).map(|failed| failed.kind.clone())
            ));
        }
    };
    let motion = still.relative(body).expect("one space");
    let at = |v: f64| (v / 2.0 + 0.1).floor() as i64;
    Ok(body
        .body()
        .vertex_points()
        .map(|(_, p)| motion.map_or(p, |m| m.transform_point(p)))
        .map(|p| [at(p.x), at(p.y), at(p.z)])
        .collect())
}

fn free(doc: ProfileDoc, name: &'static str, value: i64) -> (ProfileDoc, Formula) {
    let def = VarDecl::Free(FreeVar::Count { value });
    let (doc, _) = step(doc, DocEdit::DeclareVar { name: VarName::new(name).unwrap(), def });
    (doc, Formula::named(VarName::from_static(name), Dimension::Count))
}

fn set(doc: &ProfileDoc, name: &'static str, value: i64) -> ProfileDoc {
    let edit = DocEdit::DefineVar {
        var: VarName::new(name).unwrap().into(),
        def: VarDecl::Free(FreeVar::Count { value }),
        fresh: Vec::new(),
    };
    step(doc.clone(), edit).0
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % n
    }
}

/// What the rule says an entry holds of the members `every`, whose counts are
/// `counts`; `None` where it is unresolved.
fn oracle(
    counts: &dyn Fn(&[i64]) -> i64,
    rank: usize,
    row: &[i64],
    less: &[Vec<i64>],
) -> Option<BTreeSet<Vec<i64>>> {
    let there = |key: &[i64]| (0..key.len()).all(|d| (0..counts(&key[..d])).contains(&key[d]));
    let mut every: Vec<Vec<i64>> = vec![vec![]];
    for _ in 0..rank {
        every = every
            .into_iter()
            .flat_map(|at| (0..counts(&at)).map(move |v| [&at[..], &[v]].concat()))
            .collect();
    }
    if !there(row) {
        return None;
    }
    let one = |a: &[i64], b: &[i64]| a.iter().zip(b).all(|(a, b)| a == b);
    for (i, key) in less.iter().enumerate() {
        if !there(key) || !one(row, key) || less[..i].iter().any(|b| one(b, key)) {
            return None;
        }
    }
    Some(
        every
            .into_iter()
            .filter(|at| at.starts_with(row) && !less.iter().any(|key| at.starts_with(key)))
            .collect(),
    )
}

/// Kept runs against fresh ones and against the rule, over random counts and
/// entries, for even grids of rank 2 and 3 and a ragged one.
#[test]
fn p1_kept_fresh_and_the_rule_agree() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut resolved = 0;
    let mut unresolved = 0;
    for (rank, ragged) in [(2usize, false), (3, false), (2, true), (3, true)] {
        let (doc, body) = block();
        let (doc, a) = free(doc, "a", 2);
        let (doc, b) = free(doc, "b", 2);
        let (doc, c) = free(doc, "c", 2);
        // Ragged: `j in 0..b*i`, so row 0 is there with no member in it.
        let (doc, of, _) = if ragged {
            let (doc, i) = fixture::index_of(doc, "i", a, None);
            let ji = Formula::mul(b, Formula::var(i, Dimension::Count)).unwrap();
            let (doc, j) = fixture::index_of(doc, "j", ji, Some(i));
            let mut over = vec![i, j];
            let mut doc = doc;
            if rank == 3 {
                let (next, k) = fixture::index_of(doc, "k", c, Some(j));
                doc = next;
                over.push(k);
            }
            let slides = over
                .iter()
                .zip([TargetAxis::X, TargetAxis::Y, TargetAxis::Z])
                .map(|(&v, axis)| {
                    let by = Formula::mul(fixture::scalar_of(v), fixture::len(2.0)).unwrap();
                    (Coord::slide(axis), by)
                })
                .collect();
            let (doc, of) = fixture::family_of(doc, body, slides);
            (doc, of, over)
        } else {
            grid(doc, body, [a, b, c].into_iter().take(rank).collect())
        };
        let mut n = [2i64, 2, 2];
        let mut doc = doc;
        let mut lists: Vec<(RecipeNodeId, Vec<i64>, Vec<Vec<i64>>)> = Vec::new();
        for _ in 0..6 {
            let (next, id) = insert(doc, assemble(vec![entry(of, &[], &[])]));
            doc = next;
            lists.push((id, vec![], vec![]));
        }
        let mut prior = run(&doc);
        for turn in 0..60 {
            if rng.below(2) == 0 {
                let which = usize::try_from(rng.below(3)).unwrap();
                n[which] = i64::try_from(rng.below(4)).unwrap();
                doc = set(&doc, ["a", "b", "c"][which], n[which]);
            } else {
                let at = usize::try_from(rng.below(6)).unwrap();
                let mut key = |least: u64| {
                    let len = least + rng.below(rank as u64 + 1 - least);
                    (0..len).map(|_| rng.below(3) as i64).collect::<Vec<i64>>()
                };
                let row = key(0);
                let less: Vec<Vec<i64>> = (0..turn % 3).map(|_| key(1)).collect();
                let edit = DocEdit::SetMembers {
                    node: lists[at].0,
                    members: Bodies::Spelled(vec![entry(of, &row, &less)]),
                };
                // A key twice is refused at the door.
                match editor_core::apply(&doc, &edit, Tol::witness()) {
                    Ok(next) => {
                        doc = next.doc;
                        lists[at].1 = row;
                        lists[at].2 = less;
                    }
                    Err(error) => {
                        let one = |a: &[i64], b: &[i64]| a.iter().zip(b).all(|(a, b)| a == b);
                        assert!(less.len() == 2 && one(&less[0], &less[1]), "{error:?} {row:?} {less:?}");
                    }
                }
            }
            let kept = fixture::run_with_prior(&doc, &prior);
            let fresh = run(&doc);
            let counts = |outer: &[i64]| match outer.len() {
                0 => n[0],
                1 if ragged => n[1] * outer[0],
                d => n[d],
            };
            for (id, row, less) in &lists {
                let (k, f) = (held(&kept, *id), held(&fresh, *id));
                assert_eq!(k, f, "rank {rank} ragged {ragged} turn {turn} {n:?} {row:?} less {less:?}");
                let want = oracle(&counts, rank, row, less);
                let got = f.ok().map(|cells| {
                    cells.into_iter().map(|c| c[..rank].to_vec()).collect::<BTreeSet<_>>()
                });
                if want.is_some() { resolved += 1 } else { unresolved += 1 }
                assert_eq!(got, want, "rank {rank} ragged {ragged} turn {turn} {n:?} {row:?} less {less:?}");
            }
            prior = kept;
        }
        let text = editor_core::save(&doc, Tol::witness()).unwrap();
        let back = editor_core::load(&text, Tol::witness()).unwrap();
        assert!(back.bit_eq(&doc));
        assert_eq!(editor_core::save(&back, Tol::witness()).unwrap(), text);
    }
    println!("resolved {resolved} unresolved {unresolved}");
}

/// A splice at a FULL key, and a row less itself: what each door says.
#[test]
fn p2_a_splice_at_a_full_key_and_a_row_less_itself() {
    let (doc, body) = block();
    let (doc, of, over) = grid(doc, body, vec![count(3), count(2)]);
    for (what, e) in [
        ("…g[1,0]", entry(of, &[1, 0], &[])),
        ("…g[1,0] less g[1,0]", entry(of, &[1, 0], &[vec![1, 0]])),
        ("…g[1] less g[1]", entry(of, &[1], &[vec![1]])),
        ("…g[1,0] less g[1]", entry(of, &[1, 0], &[vec![1]])),
        ("…g less g[]", entry(of, &[], &[vec![]])),
        ("…g[1,0,0]", entry(of, &[1, 0, 0], &[])),
    ] {
        let edit = DocEdit::InsertNode { node: Box::new(assemble(vec![e])), fresh: Vec::new() };
        match editor_core::apply(&doc, &edit, Tol::witness()) {
            Err(error) => println!("{what}: door refuses {error}"),
            Ok(next) => {
                let id = next.record.minted.unwrap();
                let more = fixture::recount(next.doc.clone(), over[1], count(4));
                let text = editor_core::save(&next.doc, Tol::witness()).unwrap();
                println!(
                    "{what}: {:?}; at 4 {:?}; loads {}",
                    held(&run(&next.doc), id),
                    held(&run(&more), id),
                    editor_core::load(&text, Tol::witness()).is_ok()
                );
            }
        }
    }
}

/// Every malformed form in a FILE is refused by load.
#[test]
fn p3_load_refuses_each_malformed_form() {
    let (doc, body) = block();
    let (doc, of, _) = grid(doc, body, vec![count(3), count(2)]);
    // `less [[1, 0], [2]]`; the ids are moved about in the text.
    let (doc, list) = insert(doc, assemble(vec![entry(of, &[], &[vec![1, 0], vec![2]])]));
    let text = editor_core::save(&doc, Tol::witness()).unwrap();
    let slot = |key, k| {
        let slot = editor_core::SlotId::LeftOut { entry: 0, key, k };
        serde_json::to_string(&doc.slot(list, slot).unwrap()).unwrap()
    };
    let (one, zero, two) = (slot(0, 0), slot(0, 1), slot(1, 0));
    // The `less` array in the text, by its brackets.
    let from = text.find("\"less\"").expect("less");
    let open = from + text[from..].find('[').expect("open");
    let mut depth = 0;
    let close = open
        + text[open..]
            .char_indices()
            .find_map(|(i, c)| {
                match c {
                    '[' => depth += 1,
                    ']' => depth -= 1,
                    _ => {}
                }
                (depth == 0).then_some(i + 1)
            })
            .expect("close");
    println!("the file says {}", text[open..close].split_whitespace().collect::<String>());
    let try_less = |keys: String| {
        editor_core::load(&format!("{}{keys}{}", &text[..open], &text[close..]), Tol::witness())
            .map(|_| ())
            .map_err(|e| format!("{e}"))
    };
    assert!(try_less(format!("[[{one},{zero}],[{two}]]")).is_ok());
    for (what, keys) in [
        ("too long", format!("[[{one},{zero},{two}]]")),
        ("inner after its row", format!("[[{one}],[{one},{zero}]]")),
        ("inner before its row", format!("[[{one},{zero}],[{one}]]")),
        ("empty key", "[[]]".to_owned()),
        ("the same row", format!("[[{one}],[{one}]]")),
    ] {
        let said = try_less(keys);
        println!("{what}: {said:?}");
        assert!(said.is_err(), "{what}");
    }
}

/// Deleting by continuation hands a row on as the row it is.
#[test]
fn p4_a_delete_hands_a_row_on() {
    let (doc, body) = block();
    let (doc, of, over) = grid(doc, body, vec![count(3), count(2)]);
    let edge = editor_core::all_edges(&run(&doc), body)[0].clone();
    let own: Vec<Formula> = over.iter().map(|&v| Formula::var(v, Dimension::Count)).collect();
    let (doc, each) = insert(
        doc,
        Node::Fillet {
            radius: fixture::len(0.1),
            selection: Operand::select(BodyRead::indexed(Operand::Node(of), own), vec![edge]),
        },
    );
    let doc = fixture::yielded(doc, each);
    let (doc, list) = insert(
        doc,
        assemble(vec![entry(each, &[1], &[vec![1, 0]]), entry(each, &[], &[vec![0], vec![1]])]),
    );
    println!("before {:?}", held(&run(&doc), list));
    let splice = editor_core::continuation::splice(&doc, each).unwrap().unwrap();
    let mut rec = editor_core::Recording::start(&doc, Tol::witness());
    splice.apply(&mut rec).unwrap();
    let after = rec.finish().unwrap().doc;
    let Some(node @ Node::Assemble { .. }) = after.node(list) else { panic!("gone") };
    println!("{:?}", node);
    assert_eq!(held(&run(&after), list), held(&run(&doc), list));
}

/// Files for the older build: one of the old vocabulary and one with a row.
#[test]
fn p5_files_for_an_older_build() {
    let dir = std::env::var("PROBE_DIR").unwrap_or_default();
    if dir.is_empty() {
        return;
    }
    let (doc, body) = block();
    let (doc, of, _) = grid(doc, body, vec![count(3), count(2)]);
    let one = |i, j| Spell::One(BodyRead::indexed(Operand::Node(of), vec![count(i), count(j)]));
    let (old, _) = insert(doc.clone(), assemble(vec![entry(of, &[], &[vec![0, 1]])]));
    let (old, _) = insert(old, assemble(vec![one(1, 0), one(1, 1)]));
    let (old, _) = insert(old, assemble(vec![entry(of, &[], &[])]));
    let mine = editor_core::save(&old, Tol::witness()).unwrap();
    let who = std::env::var("PROBE_WHO").unwrap();
    std::fs::write(format!("{dir}/old-{who}.json"), &mine).unwrap();
    for name in ["old-new.json", "old-base.json", "row.json", "less-row.json"] {
        if let Ok(text) = std::fs::read_to_string(format!("{dir}/{name}")) {
            match editor_core::load(&text, Tol::witness()) {
                Ok(d) => {
                    let same = editor_core::save(&d, Tol::witness()).unwrap() == text;
                    println!("{who} opens {name}, saves the same: {same}, is mine: {}", d.bit_eq(&old));
                }
                Err(e) => println!("{who} refuses {name}: {e}"),
            }
        }
    }
    if who == "new" {
        for (name, e) in [("row", entry(of, &[1], &[])), ("less-row", entry(of, &[], &[vec![0]]))] {
            let (doc, _) = insert(doc.clone(), assemble(vec![e]));
            let text = editor_core::save(&doc, Tol::witness()).unwrap();
            std::fs::write(format!("{dir}/{name}.json"), text).unwrap();
        }
    }
}

/// The at-rest check over a row: every finding, not interference alone.
#[test]
fn p6_every_at_rest_finding_over_a_row() {
    let (doc, body) = block();
    let (doc, of, _) = grid(doc, body, vec![count(3), count(2)]);
    for (what, entries) in [
        ("whole", vec![entry(of, &[], &[])]),
        ("a row", vec![entry(of, &[1], &[])]),
        ("a row less one", vec![entry(of, &[1], &[vec![1, 0]])]),
        ("less a row", vec![entry(of, &[], &[vec![1]])]),
    ] {
        let (doc, list) = insert(doc.clone(), assemble(entries));
        let (doc, _) = fixture::place(doc, list);
        let findings = fixture::at_rest(&doc, &run(&doc)).expect("answers");
        println!("{what}: {}", format!("{findings:?}").chars().take(700).collect::<String>());
    }
}

/// A row less a member, with a fillet of that member written after it, in
/// the slot; the fillet deleted leaves the row, and not the family.
#[test]
fn p7_the_last_row_left_is_not_the_family() {
    let (doc, body) = block();
    let (doc, of, _) = grid(doc, body, vec![count(3), count(2)]);
    let edge = editor_core::all_edges(&run(&doc), body)[0].clone();
    let (doc, world) = fixture::place_each(doc, of);
    let at = vec![count(1), count(0)];
    let (doc, one) = insert(
        doc,
        Node::Fillet {
            radius: fixture::len(0.1),
            selection: Operand::select(BodyRead::indexed(Operand::Node(world), at), vec![edge]),
        },
    );
    let (doc, list) = insert(
        doc,
        assemble(vec![entry(world, &[1], &[vec![1, 0]]), Spell::One(BodyRead::plain(one))]),
    );
    let (doc, _) = step(doc, DocEdit::SetProduct { product: Some(Operand::Node(list)) });
    let splice = editor_core::continuation::splice(&doc, one).unwrap().unwrap();
    let mut rec = editor_core::Recording::start(&doc, Tol::witness());
    splice.apply(&mut rec).unwrap();
    let after = rec.finish().unwrap().doc;
    println!("p7 list stays: {}; slot is the family: {}", after.node(list).is_some(), after.product() == doc.output(world, 0));
    assert!(after.node(list).is_some(), "the row is no family for the slot to read");
}

/// The piece count over a row: a union, an intersection and a gather of it.
#[test]
fn p8_the_piece_count_over_a_row() {
    let (doc, body) = block();
    let (doc, of, _) = grid(doc, body, vec![count(3), count(2)]);
    for (what, entries) in [
        ("whole", vec![entry(of, &[], &[])]),
        ("a row", vec![entry(of, &[1], &[])]),
        ("less a row", vec![entry(of, &[], &[vec![1]])]),
    ] {
        let members = Bodies::Spelled(entries);
        let nodes = [
            ("union", Node::Union { members: members.clone() }),
            ("gather", Node::Assemble { members }),
        ];
        for (made, node) in nodes {
            let (doc, list) = insert(doc.clone(), node);
            let (doc, _) = fixture::place(doc, list);
            let cfg = editor_core::ChecksConfig::default();
            let said = editor_core::run_checks(
                &doc,
                &run(&doc),
                &cfg,
                &editor_core::Stop::default(),
                Tol::witness(),
            )
            .map(|report| report.findings);
            println!("p8 {made} of {what}: {}", format!("{said:?}").chars().take(600).collect::<String>());
        }
    }
}
