//! **Review probes of the connectedness check** (PR 9816): its rule, the
//! operation it names, its sentence and its button.
//!
//! Red at f157bba0e7, each a finding of the review:
//! `a_crossbar_that_misses_a_post`,
//! `a_second_cut_that_severs_the_kept_part_is_found_at_that_cut`,
//! `a_part_broken_beside_one_removed_is_found`,
//! `the_button_beside_a_failing_count`, `every_answered_count_stays_a_note`,
//! `each_finding_about_a_split_says_which_body`,
//! `a_split_halfs_sentence_names_the_half` and
//! `one_member_of_a_family_can_be_answered`.
//! `random_booleans_against_voxels` is a sweep, run by hand.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::fixture::{self, insert, len, on_frame};
use editor_core::*;
use geom_core::Tol;
use std::collections::BTreeSet;

type N = RecipeNodeId;
type Bx = [[f64; 2]; 3];

struct W {
    doc: ProfileDoc,
    root: Option<N>,
}
impl W {
    fn new(id: &str) -> Self {
        W {
            doc: ProfileDoc::empty_derived(id, Tol::witness()),
            root: None,
        }
    }
    fn ins(&mut self, n: AuthoredNode) -> N {
        let (d, id) = insert(self.doc.clone(), n);
        self.doc = d;
        id
    }
    fn bx(&mut self, b: Bx) -> N {
        let [[x0, x1], [y0, y1], [z0, z1]] = b;
        let (d, p) = on_frame(
            self.doc.clone(),
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            vec![vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]],
        );
        self.doc = d;
        let e = self.ins(Node::Extrude {
            profile: p.into(),
            distance: len(z1 - z0),
        });
        match self.root {
            None => {
                assert_eq!(z0, 0.0);
                self.root = Some(e);
                e
            }
            Some(r) => {
                let (d, p) = fixture::slid(self.doc.clone(), r, e, [0.0, 0.0, z0]);
                self.doc = d;
                p
            }
        }
    }
    fn cut(&mut self, a: N, b: N) -> N {
        self.ins(Node::Subtract {
            from: a.into(),
            tool: b.into(),
        })
    }
    fn uni(&mut self, m: &[N]) -> N {
        self.ins(Node::Union {
            members: Bodies::spelled(m.iter().map(|&n| n.into()).collect()),
        })
    }
    fn meet(&mut self, m: &[N]) -> N {
        self.ins(Node::Intersect {
            members: Bodies::spelled(m.iter().map(|&n| n.into()).collect()),
        })
    }
    fn set(&mut self, m: &[N]) -> N {
        self.ins(Node::Assemble {
            members: Bodies::spelled(m.iter().map(|&n| n.into()).collect()),
        })
    }
    fn place(&mut self, n: N) -> N {
        let (d, p) = fixture::place(self.doc.clone(), n);
        self.doc = d;
        p
    }
    fn assert_solids(&mut self, n: N, k: i64) -> N {
        let m = self.ins(Node::Measure {
            primitive: MeasurePrimitive::Solids { of: n.into() },
        });
        let v = self.doc.output(m, 0).unwrap();
        self.ins(Node::Assertion(Claim::Value {
            value: Formula::var(v, Dimension::Count),
            bound: Formula::count(k),
            relation: AssertionRelation::Equal,
        }))
    }
    fn found(&self) -> Vec<CheckFinding> {
        found(&self.doc)
    }
}
fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}
fn found_with(doc: &ProfileDoc, o: &EvalOptions) -> Vec<CheckFinding> {
    let ev = evaluate::<f64>(doc, None, &CancelToken::new(), o, Tol::witness());
    run_checks(
        doc,
        &ev,
        &ChecksConfig::default(),
        &Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("checks: {}", e.spoken(doc)))
    .findings
    .into_iter()
    .filter(|f| f.check == CheckId::Connectedness)
    .collect()
}
fn found(doc: &ProfileDoc) -> Vec<CheckFinding> {
    found_with(doc, &EvalOptions::default())
}
fn row(f: &CheckFinding) -> (N, u32, u32, u32, bool) {
    match (f.subject, &f.evidence) {
        (
            FindingSubject::Output { node, output_ix },
            CheckEvidence::Connectedness {
                actual, expected, ..
            },
        ) => (node, output_ix, *actual, *expected, f.quiet.is_none()),
        _ => panic!("{f:?}"),
    }
}
fn say(doc: &ProfileDoc, what: &str) -> Vec<(N, u32, u32, u32, bool)> {
    let f = found(doc);
    println!("== {what}: {} finding(s)", f.len());
    for f in &f {
        println!(
            "   [{}] {}",
            if f.quiet.is_some() { "quiet" } else { "LOUD" },
            Said(f, Speaker::of(doc)).sentence()
        );
    }
    f.iter().map(row).collect()
}
/// Press the first loud finding's button.
fn press(doc: &ProfileDoc) -> Option<ProfileDoc> {
    let f = found(doc);
    let c = f.iter().find_map(|f| f.carried_assertion())?;
    let CarriedAssertion::Claim(c) = c else {
        panic!()
    };
    Some(
        c.edits(doc, Tol::witness())
            .unwrap_or_else(|e| panic!("REFUSED {e}"))
            .doc,
    )
}
fn presses(doc: &ProfileDoc, what: &str) -> u32 {
    let mut d = doc.clone();
    let mut n = 0;
    while found(&d).iter().any(|f| f.quiet.is_none()) {
        let Some(next) = press(&d) else {
            println!("   {what}: loud with no button");
            return 99;
        };
        d = next;
        n += 1;
        say(&d, &format!("{what}, after press {n}"));
        if n > 6 {
            break;
        }
    }
    n
}
const PLATE: Bx = [[0.0, 10.0], [0.0, 4.0], [0.0, 1.0]];
fn saw(x: f64) -> Bx {
    [[x, x + 0.5], [-1.0, 5.0], [-1.0, 2.0]]
}

/// Cut 1 lops an offcut off, cut 2 removes the offcut and severs the rest.
#[test]
fn a_second_cut_that_severs_the_kept_part_is_found_at_that_cut() {
    let mut w = W::new("r-two-cuts");
    let p = w.bx(PLATE);
    let s1 = w.bx(saw(8.0));
    let c1 = w.cut(p, s1);
    let off = w.bx([[8.2, 11.0], [-1.0, 5.0], [-1.0, 2.0]]);
    let mid = w.bx(saw(4.0));
    let t = w.uni(&[off, mid]);
    let c2 = w.cut(c1, t);
    w.place(c2);
    let got = say(&w.doc, "offcut removed and rest severed");
    println!("   c1={c1:?} c2={c2:?}");
    presses(&w.doc, "offcut");
    assert_eq!(
        got.iter().map(|r| r.0).collect::<Vec<_>>(),
        [c2],
        "the part in the product broke at the second cut"
    );
}

#[test]
fn add_then_remove_is_clean() {
    let mut w = W::new("r-add-rm");
    let p = w.bx(PLATE);
    let s1 = w.bx(saw(8.0));
    let c1 = w.cut(p, s1);
    let off = w.bx([[8.2, 11.0], [-1.0, 5.0], [-1.0, 2.0]]);
    let c2 = w.cut(c1, off);
    w.place(c2);
    assert_eq!(say(&w.doc, "add then remove"), []);
}

/// Two posts in one union (2 pieces), then a crossbar meant to join them that
/// reaches only one.
#[test]
fn a_crossbar_that_misses_a_post() {
    let mut w = W::new("r-crossbar");
    let a = w.bx([[0.0, 1.0], [0.0, 1.0], [0.0, 4.0]]);
    let b = w.bx([[6.0, 7.0], [0.0, 1.0], [0.0, 4.0]]);
    let posts = w.uni(&[a, b]);
    let bar = w.bx([[0.5, 5.0], [0.25, 0.75], [2.0, 3.0]]);
    let all = w.uni(&[posts, bar]);
    w.place(all);
    let got = say(&w.doc, "crossbar misses a post");
    println!("   posts={posts:?} all={all:?}");
    let mut said = W {
        doc: w.doc.clone(),
        root: w.root,
    };
    said.assert_solids(posts, 2);
    let after = say(&said.doc, "crossbar misses, posts asserted 2");
    assert!(
        after.iter().any(|r| r.4),
        "nothing says the bar missed: before {got:?}"
    );
}

/// The crossbar joins both: clean.
#[test]
fn a_crossbar_that_joins_both_posts_is_clean() {
    let mut w = W::new("r-crossbar-ok");
    let a = w.bx([[0.0, 1.0], [0.0, 1.0], [0.0, 4.0]]);
    let b = w.bx([[6.0, 7.0], [0.0, 1.0], [0.0, 4.0]]);
    let posts = w.uni(&[a, b]);
    let bar = w.bx([[0.5, 6.5], [0.25, 0.75], [2.0, 3.0]]);
    let all = w.uni(&[posts, bar]);
    w.place(all);
    assert_eq!(say(&w.doc, "crossbar joins"), []);
}

/// A wrong count already asserted: what the button does.
#[test]
fn the_button_beside_a_failing_count() {
    let mut w = W::new("r-stale");
    let p = w.bx(PLATE);
    let s1 = w.bx(saw(3.0));
    let c1 = w.cut(p, s1);
    let s2 = w.bx(saw(7.0));
    let c2 = w.cut(c1, s2);
    w.place(c2);
    w.assert_solids(c1, 2);
    w.assert_solids(c2, 2);
    say(&w.doc, "asserted 2, comes out 3");
    let d = press(&w.doc).unwrap();
    say(&d, "after the button");
    let ev = eval(&d);
    let mut verdicts = vec![];
    for id in d.ids() {
        if let Some(Node::Assertion(_)) = d.node(id) {
            verdicts.push(matches!(
                ev.value(id).unwrap().payload,
                ValuePayload::Assertion(AssertionVerdict::Holds { .. })
            ));
        }
    }
    println!("   assertions hold: {verdicts:?}");
    assert!(
        verdicts.iter().all(|&h| h),
        "pressing leaves a violated solids(x) = 2 beside solids(x) = 3"
    );
}

/// Undoable: applying to the doc where the assertion already exists.
#[test]
fn mirrors_copies_and_twice() {
    let mut w = W::new("r-copies");
    let p = w.bx(PLATE);
    let s = w.bx(saw(4.0));
    let c = w.cut(p, s);
    let (d, m) = {
        let plane = fixture::plane_on(&w.doc, p, [0.0, -10.0, 0.0], [0.0, 1.0, 0.0]);
        insert(
            w.doc.clone(),
            Node::Mirror {
                body: c.into(),
                plane,
            },
        )
    };
    w.doc = d;
    w.place(c);
    w.place(m);
    let (d, _, r) = fixture::row(w.doc.clone(), c, ("k", 3), TargetAxis::Y, 30.0);
    let (d, _, rr) = {
        let (d, j) = fixture::index_of(d.clone(), "j", Formula::count(2), d.var_named("k"));
        let slide = Formula::mul(fixture::scalar_of(j), len(200.0)).unwrap();
        let (d, rr) = fixture::family_of_members(d, r, vec![(Coord::slide(TargetAxis::X), slide)]);
        (d, j, rr)
    };
    let (d, _) = fixture::place_each(d, rr);
    let got = say(
        &d,
        "one cut body shipped plain, mirrored, and as a row of rows",
    );
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].0, c);
    println!("  presses {}", presses(&d, "copies"));
}

/// An instance of a part that is broken inside, and instances fused apart.
#[test]
fn instances() {
    let mut store = fixture::resolver::PartStore::default();
    let mut p = W::new("r-part");
    let a = p.bx(PLATE);
    let s = p.bx(saw(4.0));
    let c = p.cut(a, s);
    let (part, _) = store.insert_part((p.doc, c), Tol::witness());
    let o = fixture::resolver::with_resolver(store);
    let doc = ProfileDoc::empty_derived("r-asm", Tol::witness());
    let (doc, _) = fixture::insert_pinned(doc, fixture::mated_instance(part), &o);
    let f = found_with(&doc, &o);
    println!(
        "== instance of a part broken inside: {} finding(s)",
        f.len()
    );
    for f in f {
        println!("   {}", Said(&f, Speaker::of(&doc)).sentence());
    }
}

/// A ⊔ of a whole box and a cut-in-two slab, copied: picks of each piece.
#[test]
fn picks_of_a_placed_set() {
    let mut w = W::new("r-pick");
    let a = w.bx(PLATE);
    let s = w.bx(saw(4.0));
    let c = w.cut(a, s);
    let whole = w.bx([[0.0, 1.0], [20.0, 21.0], [0.0, 1.0]]);
    let set = w.set(&[whole, c]);
    let sp = fixture::space(&w.doc, a);
    let copy = w.ins(Node::place(
        BodyRead::plain(Operand::Node(set)),
        Operand::Var(sp),
        stand().bundle(),
    ));
    let base = w.doc.clone();
    let v = |n: N| base.output(n, 0).unwrap();
    for (what, of, want) in [
        ("the whole piece", v(whole), 0),
        ("the broken piece", v(c), 1),
    ] {
        let pick = Operand::pick(Operand::Node(copy), vec![of]);
        // Read by an operation that adds nothing: a cut by a far box.
        let mut x = W {
            doc: base.clone(),
            root: w.root,
        };
        let far = x.bx([[50.0, 51.0], [0.0, 1.0], [0.0, 1.0]]);
        let cut = x.ins(Node::Subtract {
            from: BodyRead::plain(pick),
            tool: far.into(),
        });
        x.place(cut);
        let got = say(&x.doc, &format!("a pick of {what}, trimmed and shipped"));
        // The ⊔'s own arrival (the cut) is a subject too, whatever is shipped.
        println!("   picked={what} want at least {want}: {got:?}");
        assert!(got.iter().all(|r| r.0 == c), "{what}: {got:?}");
        assert_eq!(got.len(), 1);
    }
}

/// A ⊔ in a space that is not the world, read by nothing, one arrival cut in two.
#[test]
fn a_set_in_its_own_space() {
    let mut w = W::new("r-space");
    let a = w.bx(PLATE);
    let s = w.bx(saw(4.0));
    let c = w.cut(a, s);
    let b = w.bx([[0.0, 1.0], [20.0, 21.0], [0.0, 1.0]]);
    let set = w.set(&[c, b]);
    let got = say(&w.doc, "a loose set, one arrival cut in two");
    assert_eq!(got.iter().map(|r| r.0).collect::<Vec<_>>(), [c]);
    let mut t = W {
        doc: w.doc.clone(),
        root: w.root,
    };
    t.assert_solids(set, 3);
    say(&t.doc, "solids(the set) = 3 asserted");
    assert_eq!(presses(&w.doc, "loose set"), 1);
}

/// An N: both halves of its split come out in two.
fn split_n(family: bool) -> ProfileDoc {
    let mut w = W::new("r-n");
    let blk = w.bx([[0.0, 5.0], [0.0, 6.0], [0.0, 1.0]]);
    let t = w.bx([[1.0, 2.0], [-1.0, 5.0], [-1.0, 2.0]]);
    let b = w.bx([[3.0, 4.0], [1.0, 7.0], [-1.0, 2.0]]);
    let n = w.uni(&[t, b]);
    let n = w.cut(blk, n);
    let tool = fixture::plane_on_frame(&w.doc, n, [0.0, 3.0, 0.0], [0.0, 1.0, 0.0]);
    if family {
        let (d, _, r) = fixture::row(w.doc.clone(), n, ("k", 2), TargetAxis::X, 10.0);
        w.doc = d;
        let target = fixture::member_here(&w.doc, r.into());
        let s = w.ins(Node::Split { target, tool });
        w.doc = fixture::yielded(w.doc.clone(), s);
        for port in 0..2u8 {
            let read = fixture::member_here(&w.doc, Operand::output(s, port));
            let (d, p) = insert(w.doc.clone(), fixture::stood(read));
            w.doc = fixture::yielded(d, p);
        }
    } else {
        let s = w.ins(Node::Split {
            target: n.into(),
            tool,
        });
        for port in 0..2u8 {
            let (d, _) = insert(
                w.doc.clone(),
                fixture::stood(BodyRead::plain(Operand::output(s, port))),
            );
            w.doc = test_support::assemble_world_copies(d, Tol::witness());
        }
    }
    w.doc
}
#[test]
fn each_finding_about_a_split_says_which_body() {
    for family in [false, true] {
        let doc = split_n(family);
        let got = say(
            &doc,
            &format!("both halves of an N in two, family {family}"),
        );
        let distinct: BTreeSet<_> = got.iter().map(|r| (r.0, r.1)).collect();
        assert_eq!(
            distinct.len(),
            got.len(),
            "two findings about two bodies have one subject"
        );
    }
}

/// The sentence of a split half's finding says which half.
#[test]
fn a_split_halfs_sentence_names_the_half() {
    let doc = split_n(false);
    for f in &found(&doc) {
        let said = f.said_beside_its_assertion(Speaker::of(&doc)).to_string();
        assert!(said.contains("above") || said.contains("below"), "{said}");
    }
}

/// One member of a family broken: can the author answer it at all?
#[test]
fn one_member_of_a_family_can_be_answered() {
    let mut w = W::new("r-fam1");
    let a = w.bx([[0.0, 2.0], [0.0, 2.0], [0.0, 1.0]]);
    let s = w.bx([[4.0, 4.5], [-1.0, 3.0], [-1.0, 2.0]]);
    let (d, _, r) = fixture::row(w.doc.clone(), a, ("k", 3), TargetAxis::X, 3.0);
    w.doc = d;
    let from = fixture::member_here(&w.doc, r.into());
    let c = w.ins(Node::Subtract {
        from,
        tool: s.into(),
    });
    let d = fixture::yielded(w.doc.clone(), c);
    w.doc = fixture::place_each(d, c).0;
    say(&w.doc, "one member of three cut in two");
    let outside = found(&w.doc)[0].evidence.never_refuses();
    let m = w.ins(Node::Measure {
        primitive: MeasurePrimitive::Solids {
            of: Operand::source(BodyRead::indexed(c, vec![Formula::count(1)])),
        },
    });
    let v = w.doc.output(m, 0).unwrap();
    w.ins(Node::Assertion(Claim::Value {
        value: Formula::var(v, Dimension::Count),
        bound: Formula::count(2),
        relation: AssertionRelation::Equal,
    }));
    let got = say(&w.doc, "solids(xs[1]) = 2 asserted by hand");
    assert!(
        got.iter().all(|r| !r.4),
        "a claim on the one member answers it"
    );
    assert!(
        !outside,
        "`never_refuses` says no assertion can answer what solids(xs[1]) = 2 just did"
    );
}

/// Two instances of a broken part fused apart; and one fused to a block.
#[test]
fn fused_instances() {
    let mut store = fixture::resolver::PartStore::default();
    let mut p = W::new("r-part2");
    let a = p.bx(PLATE);
    let s = p.bx(saw(4.0));
    let c = p.cut(a, s);
    let (part, _) = store.insert_part((p.doc, c), Tol::witness());
    let o = fixture::resolver::with_resolver(store);
    let doc = ProfileDoc::empty_derived("r-asm2", Tol::witness());
    let (doc, i) = fixture::insert_pinned(doc, fixture::mated_instance(part), &o);
    let slide = vec![(Coord::slide(TargetAxis::Y), len(20.0))];
    let (doc, j) = fixture::copy_of(doc, i, slide);
    let (doc, u) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![i.into(), j.into()]),
        },
    );
    let (doc, _) = fixture::place(doc, u);
    let f = found_with(&doc, &o);
    println!(
        "== a 2-piece part's instance and its copy fused apart: {}",
        f.len()
    );
    for f in &f {
        println!("   {:?}", row(f));
    }
    assert_eq!(
        f.iter()
            .map(row)
            .map(|r| (r.0, r.2, r.3))
            .collect::<Vec<_>>(),
        [(u, 4, 2)]
    );
}

/// Every count that was said to be meant stays a note naming its assertion.
#[test]
fn every_answered_count_stays_a_note() {
    let mut w = W::new("r-two-add");
    let p = w.bx(PLATE);
    let s1 = w.bx(saw(3.0));
    let c1 = w.cut(p, s1);
    let s2 = w.bx(saw(7.0));
    let c2 = w.cut(c1, s2);
    w.place(c2);
    let d = press(&w.doc).unwrap();
    let got = say(&d, "the first count answered");
    assert!(
        got.iter().any(|r| (r.0, r.4) == (c2, true)),
        "the second cut's own pieces come next"
    );
    let d = press(&d).unwrap();
    let noted: Vec<_> = say(&d, "both answered").iter().map(|r| r.0).collect();
    assert_eq!(BTreeSet::from_iter(noted), BTreeSet::from([c1, c2]));
}

/// A cut over two parts that takes one away whole and breaks the other.
#[test]
fn a_part_broken_beside_one_removed_is_found() {
    let mut w = W::new("r-set");
    let a = w.bx([[0.0, 4.0], [0.0, 1.0], [0.0, 1.0]]);
    let b = w.bx([[0.0, 1.0], [3.0, 4.0], [0.0, 1.0]]);
    let s = w.set(&[a, b]);
    let t1 = w.bx([[2.0, 2.5], [-1.0, 2.0], [-1.0, 2.0]]);
    let t2 = w.bx([[-1.0, 2.0], [2.5, 5.0], [-1.0, 2.0]]);
    let t = w.uni(&[t1, t2]);
    let c = w.cut(s, t);
    w.place(c);
    assert!(!say(&w.doc, "one of two parts removed, the other broken").is_empty());
}

// ---- pins: green at the head, each red under a mutant dsc_checks.rs passes ----

/// A `⊔` states its arrivals together: trimming a set of two is no finding.
#[test]
fn a_set_states_the_sum_of_its_arrivals() {
    let mut w = W::new("r-sum");
    let a = w.bx(PLATE);
    let b = w.bx([[0.0, 1.0], [20.0, 21.0], [0.0, 1.0]]);
    let s = w.set(&[a, b]);
    let t = w.bx([[9.0, 11.0], [-1.0, 5.0], [-1.0, 2.0]]);
    let c = w.cut(s, t);
    w.place(c);
    assert_eq!(say(&w.doc, "a set of two, trimmed"), []);
}

/// An `∩` states every meeting: two sets of two bars crossing are four.
#[test]
fn a_meet_states_the_product_and_a_new_piece_is_found_at_it() {
    let mut w = W::new("r-meet");
    let a = w.bx([[0.0, 9.0], [0.0, 1.0], [0.0, 1.0]]);
    let b = w.bx([[0.0, 9.0], [4.0, 5.0], [0.0, 1.0]]);
    let c = w.bx([[1.0, 2.0], [-1.0, 6.0], [-1.0, 2.0]]);
    let d = w.bx([[6.0, 7.0], [-1.0, 6.0], [-1.0, 2.0]]);
    let (s, t) = (w.set(&[a, b]), w.set(&[c, d]));
    let m = w.meet(&[s, t]);
    w.place(m);
    assert_eq!(say(&w.doc, "2 x 2 bars met"), []);

    let mut w = W::new("r-meet-u");
    let u = w.bx([[0.0, 6.0], [0.0, 1.0], [0.0, 1.0]]);
    let n = w.bx([[2.0, 4.0], [-1.0, 0.5], [-1.0, 2.0]]);
    let u = w.cut(u, n);
    let bar = w.bx([[-1.0, 7.0], [-1.0, 0.25], [-1.0, 2.0]]);
    let m = w.meet(&[u, bar]);
    w.place(m);
    assert_eq!(say(&w.doc, "a U met with a bar"), [(m, 0, 2, 1, true)]);
}

/// A broken body shipped only as its mirror image, or as a split's half, is
/// found at the cut that broke it.
#[test]
fn a_break_is_followed_through_a_mirror_and_a_split() {
    let mut w = W::new("r-through");
    let p = w.bx(PLATE);
    let s = w.bx(saw(4.0));
    let c = w.cut(p, s);
    let mut m = W {
        doc: w.doc.clone(),
        root: w.root,
    };
    let plane = fixture::plane_on(&m.doc, p, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let image = m.ins(Node::Mirror {
        body: c.into(),
        plane,
    });
    m.place(image);
    assert_eq!(
        say(&m.doc, "mirrored")
            .iter()
            .map(|r| r.0)
            .collect::<Vec<_>>(),
        [c]
    );
    let tool = fixture::plane_on_frame(&w.doc, p, [0.0, 2.0, 0.0], [0.0, 1.0, 0.0]);
    let h = w.ins(Node::Split {
        target: c.into(),
        tool,
    });
    let (d, _) = insert(
        w.doc.clone(),
        fixture::stood(BodyRead::plain(Operand::output(h, 0))),
    );
    let d = test_support::assemble_world_copies(d, Tol::witness());
    assert_eq!(
        say(&d, "split").iter().map(|r| r.0).collect::<Vec<_>>(),
        [c]
    );
}

/// A pick of one whole piece of a placed set of two states one piece, so
/// cutting it in two is found.
#[test]
fn a_cut_in_two_of_a_picked_piece_is_found_at_the_cut() {
    let mut w = W::new("r-pick-cut");
    let a = w.bx(PLATE);
    let b = w.bx([[0.0, 1.0], [20.0, 21.0], [0.0, 1.0]]);
    let set = w.set(&[a, b]);
    let sp = fixture::space(&w.doc, a);
    let copy = w.ins(Node::place(
        BodyRead::plain(Operand::Node(set)),
        Operand::Var(sp),
        stand().bundle(),
    ));
    let of = w.doc.output(a, 0).unwrap();
    let s = w.bx(saw(4.0));
    let pick = BodyRead::plain(Operand::pick(Operand::Node(copy), vec![of]));
    let c = w.ins(Node::Subtract {
        from: pick,
        tool: s.into(),
    });
    w.place(c);
    assert_eq!(
        say(&w.doc, "a picked plate cut in two"),
        [(c, 0, 2, 1, true)]
    );
}

/// Separate feet: unfused say nothing, fused are one finding one press answers.
#[test]
fn separate_feet() {
    let mut w = W::new("r-feet");
    let f = w.bx([[0.0, 1.0], [0.0, 1.0], [0.0, 1.0]]);
    let (d, _, r) = fixture::row(w.doc.clone(), f, ("k", 4), TargetAxis::X, 3.0);
    assert_eq!(
        say(&fixture::place_each(d.clone(), r).0, "4 feet, unfused"),
        []
    );
    let (d, u) = fixture::union_of_families(d, &[r]);
    let (d, _) = fixture::place(d, u);
    assert_eq!(say(&d, "4 feet, fused"), [(u, 0, 4, 1, true)]);
    assert_eq!(presses(&d, "feet"), 1);
}

// ---- random documents against a voxel count ----

struct Rng(u64);
impl Rng {
    fn n(&mut self, k: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % k
    }
}
const G: usize = 40;
#[derive(Clone)]
struct Vox(Vec<bool>);
impl Vox {
    fn bx(b: Bx) -> Self {
        let mut v = vec![false; G * G * G];
        for i in 0..G * G * G {
            let at = [i / (G * G), i / G % G, i % G].map(|c| (c as f64 + 0.5) / 4.0);
            v[i] = (0..3).all(|k| b[k][0] < at[k] && at[k] < b[k][1]);
        }
        Vox(v)
    }
    fn zip(&self, o: &Self, f: impl Fn(bool, bool) -> bool) -> Self {
        Vox(self.0.iter().zip(&o.0).map(|(&a, &b)| f(a, b)).collect())
    }
    fn comps(&self) -> (Vec<usize>, usize) {
        let mut l = vec![0; self.0.len()];
        let mut n = 0;
        for s in 0..l.len() {
            if !self.0[s] || l[s] != 0 {
                continue;
            }
            n += 1;
            let mut open = vec![s];
            l[s] = n;
            while let Some(i) = open.pop() {
                let c = [i / (G * G), i / G % G, i % G];
                for (k, st) in [(0, G * G), (1, G), (2, 1)] {
                    if c[k] > 0 && self.0[i - st] && l[i - st] == 0 {
                        l[i - st] = n;
                        open.push(i - st)
                    }
                    if c[k] + 1 < G && self.0[i + st] && l[i + st] == 0 {
                        l[i + st] = n;
                        open.push(i + st)
                    }
                }
            }
        }
        (l, n)
    }
    /// Whether some one component of `self` is in two components of `after`.
    fn broken_by(&self, after: &Self) -> bool {
        let (a, _) = self.comps();
        let (b, _) = after.comps();
        let mut of = std::collections::BTreeMap::<usize, BTreeSet<usize>>::new();
        for i in 0..a.len() {
            if a[i] != 0 && b[i] != 0 {
                of.entry(a[i]).or_default().insert(b[i]);
            }
        }
        of.values().any(|s| s.len() > 1)
    }
}

#[test]
#[ignore = "a sweep"]
fn random_booleans_against_voxels() {
    let mut r = Rng(0x9816_2026_1222_77);
    let (mut docs, mut multi, mut silent, mut misblamed, mut late, mut wrong_count, mut raised) =
        (0, 0, 0, 0, 0, 0, 0);
    let rounds: u64 = std::env::var("REV_ROUNDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(150);
    let mut samples = vec![];
    'doc: for round in 0..rounds {
        let mut w = W::new(&format!("r-rand-{round}"));
        // every operation's nodes, voxels, inputs whose pieces it keeps, and kind.
        let mut all: std::collections::BTreeMap<N, (Vox, Vec<N>, &str)> = Default::default();
        let cor = |r: &mut Rng, serial: &mut u64| -> Bx {
            // distinct planes: every coordinate's quarter differs by box parity, so no coplanar faces are forced
            *serial += 1;
            [0, 1, 2].map(|_| {
                let a = r.n(28);
                let l = 3 + r.n(16);
                [(a as f64 + 1.0) / 4.0, ((a + l).min(38) as f64 + 1.0) / 4.0]
            })
        };
        let mut serial = 0;
        let mut base = cor(&mut r, &mut serial);
        let h = base[2][1] - base[2][0];
        base[2] = [0.0, h.max(2.0)];
        let b = w.bx(base);
        let mut cur = b;
        all.insert(b, (Vox::bx(base), vec![], "box"));
        for _ in 0..(2 + r.n(4)) {
            let tb = cor(&mut r, &mut serial);
            let t = w.bx(tb);
            let tv = Vox::bx(tb);
            all.insert(t, (tv.clone(), vec![], "box"));
            let cv = all[&cur].0.clone();
            let (n, v, from, k) = match r.n(5) {
                0 | 1 | 2 => (w.cut(cur, t), cv.zip(&tv, |a, b| a && !b), vec![cur], "cut"),
                3 => (
                    w.uni(&[cur, t]),
                    cv.zip(&tv, |a, b| a || b),
                    vec![cur, t],
                    "union",
                ),
                _ => (
                    w.meet(&[cur, t]),
                    cv.zip(&tv, |a, b| a && b),
                    vec![cur, t],
                    "meet",
                ),
            };
            all.insert(n, (v, from, k));
            cur = n;
        }
        let ev = eval(&w.doc);
        if ev.value(cur).is_none() {
            continue 'doc;
        }
        w.place(cur);
        let ev = eval(&w.doc);
        let Ok(rep) = run_checks(
            &w.doc,
            &ev,
            &ChecksConfig::default(),
            &Stop::default(),
            Tol::witness(),
        ) else {
            continue;
        };
        let f: Vec<_> = rep
            .findings
            .iter()
            .filter(|f| f.check == CheckId::Connectedness)
            .collect();
        if f.iter()
            .any(|f| !matches!(f.evidence, CheckEvidence::Connectedness { .. }))
        {
            continue;
        }
        docs += 1;
        let f: Vec<_> = f.into_iter().map(row).collect();
        let n = all[&cur].0.comps().1;
        // skip touching-at-an-edge disagreements
        let kernel = subject_body(&ev, cur, 0).map_or(0, |(b, _)| b.body().solids().count());
        if kernel != n {
            wrong_count += 1;
            continue;
        }
        // true breaks: operations on the chain where one component of an operand parts, or a union that joins nothing
        let broke = |at: N| -> bool {
            let (v, from, k) = &all[&at];
            match *k {
                "box" => false,
                "union" => {
                    let c: usize = from.iter().map(|i| all[i].0.comps().1).max().unwrap_or(0);
                    v.comps().1 > c
                }
                _ => from.iter().any(|i| all[i].0.broken_by(v)),
            }
        };
        if n > 1 {
            multi += 1;
            if f.is_empty() {
                silent += 1;
                samples.push(format!("silent {round}"))
            }
            // The LAST break: after it no operation adds a piece; blame should name an operation some shipped piece parted at.
            for x in &f {
                if !broke(x.0) {
                    misblamed += 1;
                    samples.push(format!("misblamed {round}"))
                }
                // did the pieces blamed survive? the blamed op's components, restricted to the final body
                let blamed = &all[&x.0].0;
                let fin = &all[&cur].0;
                let (l, _) = blamed.comps();
                let kept: BTreeSet<_> = (0..l.len())
                    .filter(|&i| fin.0[i] && l[i] != 0)
                    .map(|i| l[i])
                    .collect();
                if kept.len() < 2 {
                    late += 1;
                    samples.push(format!(
                        "blames an operation whose extra pieces are gone {round} ({} ops)",
                        all.values().filter(|a| a.2 != "box").count()
                    ))
                }
            }
            let p = presses_quiet(&w.doc);
            if p > 1 {
                raised += 1
            }
        } else if !f.is_empty() {
            samples.push(format!("cried wolf {round}"))
        }
    }
    println!(
        "docs {docs}, in pieces {multi}, silent {silent}, misblamed {misblamed}, blamed op's extra pieces gone {late}, more than one press {raised}, kernel/voxel count disagree {wrong_count}"
    );
    for s in samples.iter().take(40) {
        println!("  {s}")
    }
}
fn presses_quiet(doc: &ProfileDoc) -> u32 {
    let mut d = doc.clone();
    let mut n = 0;
    while found(&d).iter().any(|f| f.quiet.is_none()) && n < 9 {
        let Some(next) = press(&d) else { return 99 };
        d = next;
        n += 1;
    }
    n
}
