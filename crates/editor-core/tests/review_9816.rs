//! **Review probes of the connectedness check** (PR 9816): its rule, the
//! operation it names, its sentence and its button.
//!
//! `random_booleans_against_voxels` is a sweep, run by hand.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::fixture::{self, insert, len, on_frame};
use editor_core::names::{EntityKey, EntityRef};
use editor_core::*;
use geom_core::Tol;
use std::collections::BTreeSet;

pub(crate) type N = RecipeNodeId;
pub(crate) type Bx = [[f64; 2]; 3];

pub(crate) struct W {
    pub(crate) doc: ProfileDoc,
    pub(crate) root: Option<N>,
}
impl W {
    pub(crate) fn new(id: &str) -> Self {
        W {
            doc: ProfileDoc::empty_derived(id, Tol::witness()),
            root: None,
        }
    }
    pub(crate) fn ins(&mut self, n: AuthoredNode) -> N {
        let (d, id) = insert(self.doc.clone(), n);
        self.doc = d;
        id
    }
    pub(crate) fn bx(&mut self, b: Bx) -> N {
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
            slide: editor_core::straight(),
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
    pub(crate) fn cut(&mut self, a: N, b: N) -> N {
        self.ins(Node::Subtract {
            from: a.into(),
            tool: b.into(),
        })
    }
    pub(crate) fn uni(&mut self, m: &[N]) -> N {
        self.ins(Node::Union {
            members: Bodies::spelled(m.iter().map(|&n| n.into()).collect()),
        })
    }
    pub(crate) fn meet(&mut self, m: &[N]) -> N {
        self.ins(Node::Intersect {
            members: Bodies::spelled(m.iter().map(|&n| n.into()).collect()),
        })
    }
    pub(crate) fn set(&mut self, m: &[N]) -> N {
        self.ins(Node::Assemble {
            members: Bodies::spelled(m.iter().map(|&n| n.into()).collect()),
        })
    }
    pub(crate) fn place(&mut self, n: N) -> N {
        let (d, p) = fixture::place(self.doc.clone(), n);
        self.doc = d;
        p
    }
    pub(crate) fn assert_solids(&mut self, n: N, k: i64) -> N {
        self.assert_related(n.into(), AssertionRelation::Equal, Formula::count(k))
    }
    pub(crate) fn assert_related(
        &mut self,
        of: Operand,
        relation: AssertionRelation,
        bound: Formula,
    ) -> N {
        let m = self.ins(Node::Measure {
            primitive: MeasurePrimitive::Solids { of },
        });
        let v = self.doc.output(m, 0).unwrap();
        self.ins(Node::Assertion(Claim::Value {
            value: Formula::var(v, Dimension::Count),
            bound,
            relation,
        }))
    }
}
pub(crate) fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    editor_core::test_support::evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}
fn found_with(doc: &ProfileDoc, o: &EvalOptions) -> Vec<CheckFinding> {
    let ev = editor_core::test_support::evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        o,
        Tol::witness(),
    );
    // This check alone: the others take their own census of the product.
    let cfg = ChecksConfig {
        connectedness: Advisory::Warn,
        at_rest: Severity::Off,
        unproven_coincidence: Advisory::Off,
        unused: Advisory::Off,
    };
    run_checks(doc, &ev, &cfg, &Stop::default(), Tol::witness())
        .unwrap_or_else(|e| panic!("checks: {}", e.spoken(doc)))
        .findings
        .into_iter()
        .filter(|f| f.check == CheckId::Connectedness)
        .collect()
}
pub(crate) fn found(doc: &ProfileDoc) -> Vec<CheckFinding> {
    found_with(doc, &EvalOptions::default())
}
/// A body as a finding names it: its operation, its port, and its member.
pub(crate) type Whose = (N, u8, Vec<u32>);

/// The one body `n` builds.
pub(crate) fn whole(n: N) -> Whose {
    (n, 0, Vec::new())
}
/// Whose pieces, how many, how many are stated, and whether it is loud.
pub(crate) fn row(doc: &ProfileDoc, f: &CheckFinding) -> (Whose, u32, u32, bool) {
    match (&f.subject, &f.evidence) {
        (
            FindingSubject::Output { read, member },
            CheckEvidence::Connectedness {
                actual, expected, ..
            },
        ) => {
            let (node, port) = doc.defined_by(*read).expect("an operation's output");
            (
                (node, port, member.clone()),
                *actual,
                *expected,
                f.quiet.is_none(),
            )
        }
        _ => panic!("{f:?}"),
    }
}
pub(crate) fn say(doc: &ProfileDoc, what: &str) -> Vec<(Whose, u32, u32, bool)> {
    let f = found(doc);
    println!("== {what}: {} finding(s)", f.len());
    for f in &f {
        println!(
            "   [{}] {}",
            if f.quiet.is_some() { "quiet" } else { "LOUD" },
            Said(f, Speaker::of(doc)).sentence()
        );
    }
    f.iter().map(|f| row(doc, f)).collect()
}
/// Press the first loud finding's button.
pub(crate) fn press(doc: &ProfileDoc) -> Option<ProfileDoc> {
    let f = found(doc);
    Some(match f.iter().find_map(|f| f.carried_assertion())? {
        CarriedAssertion::Claim(claim) => {
            claim
                .edits(doc, Tol::witness())
                .unwrap_or_else(|e| panic!("REFUSED {e}"))
                .doc
        }
        CarriedAssertion::Recount(recount) => {
            fixture::step(doc.clone(), recount.edit(doc).unwrap()).0
        }
        CarriedAssertion::Pair(pair) => panic!("{pair:?}"),
    })
}
/// Every assertion of `doc`, and whether it holds.
pub(crate) fn verdicts(doc: &ProfileDoc) -> Vec<bool> {
    let ev = eval(doc);
    (doc.ids().into_iter())
        .filter(|&id| matches!(doc.node(id), Some(Node::Assertion(_))))
        .map(|id| {
            matches!(
                ev.value(id).unwrap().payload,
                ValuePayload::Assertion(AssertionVerdict::Holds { .. })
            )
        })
        .collect()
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
pub(crate) const PLATE: Bx = [[0.0, 10.0], [0.0, 4.0], [0.0, 1.0]];
pub(crate) fn saw(x: f64) -> Bx {
    [[x, x + 0.5], [-1.0, 5.0], [-1.0, 2.0]]
}

/// **Pieces are counted, not followed** (CHECKS DS6): cut 1 lops an offcut
/// off, cut 2 removes the offcut and severs the rest. Two pieces go in and
/// two come out, so the finding is at cut 1, whose own offcut is gone,
/// where the part in the product broke at cut 2. The limit's row is
/// `work/coincide/connectedness-counts-pieces-and-does-not-follow-them.md`.
#[test]
fn a_cut_that_removes_one_piece_and_severs_another_is_blamed_on_the_earlier_cut() {
    let mut w = W::new("r-two-cuts");
    let p = w.bx(PLATE);
    let s1 = w.bx(saw(8.0));
    let c1 = w.cut(p, s1);
    let off = w.bx([[8.2, 11.0], [-1.0, 5.0], [-1.0, 2.0]]);
    let mid = w.bx(saw(4.0));
    let t = w.uni(&[off, mid]);
    let c2 = w.cut(c1, t);
    w.place(c2);
    assert_eq!(
        say(&w.doc, "offcut removed and rest severed"),
        [(whole(c1), 2, 1, true)]
    );
    assert_eq!(presses(&w.doc, "offcut"), 1);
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

/// **A `∪` states one piece**: two posts are united, then a crossbar meant
/// to join them reaches only one. Said of the posts, two pieces are what
/// the document means, and the union that was to join them is found.
///
/// *Breaks if* a `∪` states the most any one operand does, which is two.
#[test]
fn a_crossbar_that_misses_a_post() {
    let mut w = W::new("r-crossbar");
    let a = w.bx([[0.0, 1.0], [0.0, 1.0], [0.0, 4.0]]);
    let b = w.bx([[6.0, 7.0], [0.0, 1.0], [0.0, 4.0]]);
    let posts = w.uni(&[a, b]);
    let bar = w.bx([[0.5, 5.0], [0.25, 0.75], [2.0, 3.0]]);
    let all = w.uni(&[posts, bar]);
    w.place(all);
    assert_eq!(
        say(&w.doc, "crossbar misses a post"),
        [(whole(posts), 2, 1, true)]
    );
    w.assert_solids(posts, 2);
    assert_eq!(
        say(&w.doc, "crossbar misses, posts asserted 2"),
        [(whole(all), 2, 1, true), (whole(posts), 2, 1, false)]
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

/// A plate cut twice, the first count said right and the second as `bound`
/// has it: the document, the second cut, and the assertion over it.
pub(crate) fn a_failing_count(id: &str, bound: impl FnOnce(&mut W) -> Formula) -> (W, N, N) {
    let mut w = W::new(id);
    let p = w.bx(PLATE);
    let s1 = w.bx(saw(3.0));
    let c1 = w.cut(p, s1);
    let s2 = w.bx(saw(7.0));
    let c2 = w.cut(c1, s2);
    w.place(c2);
    w.assert_solids(c1, 2);
    let bound = bound(&mut w);
    let said = w.assert_related(c2.into(), AssertionRelation::Equal, bound);
    (w, c2, said)
}

/// **One body has one count**: where `solids(c2) = 2` is written and fails,
/// the button writes 3 in it, one edit, and both reports clear.
///
/// *Breaks if* the button writes a second assertion beside the first.
#[test]
fn the_button_beside_a_failing_count() {
    let (w, c2, said) = a_failing_count("r-stale", |_| Formula::count(2));
    let f = found(&w.doc);
    assert_eq!(row(&w.doc, &f[0]), (whole(c2), 3, 2, true));
    let Some(CarriedAssertion::Recount(recount)) = f[0].carried_assertion() else {
        panic!("{:?}", f[0])
    };
    assert_eq!(
        (recount.assertion(), recount.was(), recount.now()),
        (said, 2, 3)
    );
    let by = Speaker::of(&w.doc);
    let change = recount.said(by).to_string();
    assert!(change.ends_with(") = 2 to 3"), "{change}");
    let whole_said = Said(&f[0], by).sentence().to_string();
    assert!(
        whole_said.contains(&format!("if the pieces are meant, change {change}")),
        "{whole_said}"
    );
    let beside = f[0].headline_beside_its_assertion(by).to_string();
    assert!(!beside.contains("change solids"), "{beside}");

    assert_eq!(verdicts(&w.doc), [true, false]);
    let d = press(&w.doc).unwrap();
    assert_eq!(d.ids(), w.doc.ids(), "nothing is written beside it");
    assert_eq!(verdicts(&d), [true, true]);
    assert!(found(&d).iter().all(|f| !f.is_loud()));
}

/// **A failing count no one press can right has no button**, and the
/// finding points at it: a number a variable names, a computed one, an
/// inequality, and one of two that both fail.
///
/// *Breaks if* any is offered a rewrite, or an assertion beside it.
#[test]
fn a_failing_count_that_is_no_plain_number_is_pointed_at() {
    let named = a_failing_count("r-named", |w| {
        let n = VarName::new("n").unwrap();
        let def = VarDecl::defined(Formula::count(2));
        w.doc = fixture::step(
            w.doc.clone(),
            DocEdit::DeclareVar {
                name: n.clone(),
                def,
            },
        )
        .0;
        Formula::var(w.doc.var_named("n").unwrap(), Dimension::Count)
    });
    let computed = a_failing_count("r-computed", |_| {
        Formula::add(Formula::count(1), Formula::count(1)).unwrap()
    });
    let several = {
        let (mut w, c2, said) = a_failing_count("r-several", |_| Formula::count(2));
        w.assert_solids(c2, 4);
        (w, c2, said)
    };
    let at_most = {
        let mut w = W::new("r-at-most");
        let p = w.bx(PLATE);
        let s = w.bx(saw(3.0));
        let c = w.cut(p, s);
        w.place(c);
        let said = w.assert_related(c.into(), AssertionRelation::AtMost, Formula::count(1));
        (w, c, said)
    };
    for (what, (w, at, said)) in [
        ("named", named),
        ("computed", computed),
        ("several", several),
        ("at most", at_most),
    ] {
        let f = found(&w.doc);
        assert_eq!(row(&w.doc, &f[0]).0, whole(at), "{what}");
        assert!(
            f[0].is_loud() && f[0].carried_assertion().is_none(),
            "{what}: {:?}",
            f[0]
        );
        assert!(
            !f[0].evidence.never_refuses(),
            "{what}: the document can say it"
        );
        let by = Speaker::of(&w.doc);
        let words = Said(&f[0], by).sentence().to_string();
        let pointed = format!(
            "change {}, which counts them and fails",
            editor_core::sentence!(by.node_as(said, "assertion"))
        );
        assert!(
            words.contains(&pointed),
            "{what}: {pointed:?} is not in: {words}"
        );
    }
}

/// **A failing count of a whole family is not rewritten for one member**:
/// at the new number it would fail at the others, so the members need a
/// count each, which the finding says.
#[test]
fn a_failing_count_that_holds_at_other_members_is_pointed_at() {
    let (mut w, c) = one_of_three_in_two();
    let every = fixture::member_here(&w.doc, c.into());
    let said = w.assert_related(
        Operand::source(every),
        AssertionRelation::Equal,
        Formula::count(1),
    );
    let f = found(&w.doc);
    assert_eq!(row(&w.doc, &f[0]), ((c, 0, vec![1]), 2, 1, true));
    let CheckEvidence::Connectedness { answer, .. } = &f[0].evidence else {
        panic!("{:?}", f[0])
    };
    assert_eq!(*answer, PiecesAnswer::Each(said));
    let words = Said(&f[0], Speaker::of(&w.doc)).sentence().to_string();
    assert!(
        words.contains("if the pieces are meant, count each member by itself in place of"),
        "{words}"
    );
}

/// **A member with a count of its own is not counted again**: member 1 is
/// said to be two, and then every member comes out in two. The other two
/// are each offered their own count.
///
/// *Breaks if* they are offered one over the whole family.
#[test]
fn members_beside_a_counted_one_are_offered_their_own() {
    let mut w = W::new("r-fam-own");
    let a = w.bx([[0.0, 2.0], [0.0, 2.0], [0.0, 1.0]]);
    let s = w.bx([[-1.0, 10.0], [0.75, 1.25], [-1.0, 2.0]]);
    let (d, _, r) = fixture::row(w.doc.clone(), a, ("k", 3), TargetAxis::X, 3.0);
    w.doc = d;
    let from = fixture::member_here(&w.doc, r.into());
    let c = w.ins(Node::Subtract {
        from,
        tool: s.into(),
    });
    w.doc = fixture::yielded(w.doc.clone(), c);
    w.doc = fixture::place_each(w.doc.clone(), c).0;
    let one = Operand::source(BodyRead::indexed(c, vec![Formula::count(1)]));
    w.assert_related(one, AssertionRelation::Equal, Formula::count(2));
    let by = Speaker::of(&w.doc);
    let xs = w.doc.output(c, 0).unwrap();
    let offered: Vec<_> = (found(&w.doc).iter())
        .filter(|f| f.is_loud())
        .map(|f| match f.carried_assertion() {
            Some(CarriedAssertion::Claim(claim)) => claim.said(by).to_string(),
            other => panic!("{other:?}"),
        })
        .collect();
    let own = |k| format!("solids({}) = 2", by.body(xs, &[k]));
    assert_eq!(offered, [own(0), own(2)]);
    assert_eq!(presses(&w.doc, "one counted"), 2);
}

/// **A new number is written over the number it was found failing at, and
/// over nothing else**: a formula written since, another number, or the
/// new number itself refuses it.
///
/// *Breaks if* the edit writes over whatever the assertion now says.
#[test]
fn a_changed_count_is_not_written_over() {
    let (w, _, said) = a_failing_count("r-outdated", |_| Formula::count(2));
    let f = found(&w.doc);
    let Some(CarriedAssertion::Recount(recount)) = f[0].carried_assertion() else {
        panic!("{:?}", f[0])
    };
    let Some(Node::Assertion(Claim::Value { bound, .. })) = w.doc.node(said) else {
        panic!("a value claim")
    };
    let sum = Formula::add(Formula::count(2), Formula::count(1)).unwrap();
    for since in [sum, Formula::count(4), Formula::count(3)] {
        let (d, _) = fixture::step(
            w.doc.clone(),
            DocEdit::DefineVar {
                var: (*bound).into(),
                def: VarDecl::defined(since.clone()),
                fresh: Vec::new(),
            },
        );
        let refused = recount.edit(&d).expect_err("it says something else now");
        assert!(
            matches!(refused, EditError::CountOutdated { ref assertion }
                if assertion.id() == said),
            "{since:?}: {refused:?}"
        );
    }
    assert!(recount.edit(&w.doc).is_ok());
}

/// **A copy has as many pieces as what it copies**, so a count of either is
/// the count of one body: where `solids(copy) = 3` is written and fails, the
/// break's button writes 2 in it, and that quiets the break and its every
/// copy.
///
/// *Breaks if* a count is read of the body it is written over alone: the
/// button then writes `solids(cut) = 2` beside it.
fn counted_through(id: &str, copy: impl FnOnce(&mut W, N) -> Operand) {
    let mut w = W::new(id);
    let p = w.bx(PLATE);
    let s = w.bx(saw(4.0));
    let c = w.cut(p, s);
    w.place(c);
    let of = copy(&mut w, c);
    let said = w.assert_related(of, AssertionRelation::Equal, Formula::count(3));
    let f = found(&w.doc);
    let [f] = f.as_slice() else { panic!("{f:?}") };
    assert_eq!(row(&w.doc, f), (whole(c), 2, 1, true));
    let Some(CarriedAssertion::Recount(recount)) = f.carried_assertion() else {
        panic!("{f:?}")
    };
    assert_eq!(
        (recount.assertion(), recount.was(), recount.now()),
        (said, 3, 2)
    );
    let (d, _) = fixture::step(w.doc.clone(), recount.edit(&w.doc).unwrap());
    assert_eq!(d.ids(), w.doc.ids(), "nothing is written beside it");
    let f = found(&d);
    let [f] = f.as_slice() else { panic!("{f:?}") };
    assert_eq!(row(&d, f), (whole(c), 2, 1, false));
    assert_eq!(f.quiet, Some(said));
}

#[test]
fn a_count_of_a_placement_is_the_bodys_own() {
    counted_through("r-of-placed", |w, c| w.place(c).into());
}

#[test]
fn a_count_of_a_mirror_image_is_the_bodys_own() {
    counted_through("r-of-mirrored", |w, c| {
        let root = w.root.unwrap();
        let plane = fixture::plane_on(&w.doc, root, [0.0, -10.0, 0.0], [0.0, 1.0, 0.0]);
        let m = w.ins(Node::Mirror {
            body: c.into(),
            plane,
        });
        w.place(m);
        m.into()
    });
}

/// A copy of a copy, one of a family.
#[test]
fn a_count_of_one_of_a_row_is_the_bodys_own() {
    counted_through("r-of-row", |w, c| {
        let once = w.place(c);
        let (d, _, r) = fixture::row(w.doc.clone(), once, ("k", 3), TargetAxis::Y, 30.0);
        w.doc = fixture::place_each(d, r).0;
        Operand::source(BodyRead::indexed(r, vec![Formula::count(1)]))
    });
}

/// **A count whose number cannot be worked out is pointed at**: its
/// assertion has no verdict, and is a count of the body all the same.
///
/// *Breaks if* the finding offers a claim, which its own edit then refuses.
#[test]
fn a_count_with_no_verdict_is_pointed_at() {
    // Past an i64, so the count refuses at evaluation.
    let unworkable = || Formula::mul(Formula::count(i64::MAX), Formula::count(2)).unwrap();
    let mut w = W::new("r-no-verdict");
    let p = w.bx(PLATE);
    let s = w.bx(saw(4.0));
    let c = w.cut(p, s);
    w.place(c);
    let said = w.assert_related(c.into(), AssertionRelation::Equal, unworkable());
    assert!(eval(&w.doc).value(said).is_none(), "it has no verdict");
    let f = found(&w.doc);
    let [f] = f.as_slice() else { panic!("{f:?}") };
    assert_eq!(row(&w.doc, f), (whole(c), 2, 1, true));
    assert!(f.carried_assertion().is_none(), "{f:?}");
    let CheckEvidence::Connectedness { answer, .. } = &f.evidence else {
        panic!("{f:?}")
    };
    assert_eq!(*answer, PiecesAnswer::Failing(said));
}

/// **A count of a member the family lacks does not stop the others'
/// answer**: `solids(xs[9])` counts nothing, so member 1 is offered its own
/// count, and the press is taken.
#[test]
fn a_count_of_no_member_stops_no_answer() {
    let (mut w, c) = one_of_three_in_two();
    let none = Operand::source(BodyRead::indexed(c, vec![Formula::count(9)]));
    w.assert_related(none, AssertionRelation::Equal, Formula::count(2));
    let d = press(&w.doc).expect("a button");
    assert!(found(&d).iter().all(|f| !f.is_loud()));
}

/// **A claim is written once, and never beside a count written since**: said
/// already, of the body, of a copy or of its whole family, the edit answers
/// that assertion and writes nothing; another count of it, or an inequality
/// the count fails, refuses the claim as out of date. An inequality it
/// meets is no count of it.
///
/// *Breaks if* the edit writes beside either, or refuses the last.
#[test]
fn a_claim_is_not_written_beside_another_count_of_its_body() {
    let mut w = W::new("r-since");
    let p = w.bx(PLATE);
    let s = w.bx(saw(4.0));
    let c = w.cut(p, s);
    let copy = w.place(c);
    let (d, _, r) = fixture::row(w.doc.clone(), copy, ("k", 3), TargetAxis::Y, 30.0);
    w.doc = fixture::place_each(d, r).0;
    let f = found(&w.doc);
    let Some(CarriedAssertion::Claim(claim)) = f[0].carried_assertion() else {
        panic!("{:?}", f[0])
    };
    let of = [
        ("the body", c.into()),
        ("a copy", copy.into()),
        (
            "one of a row",
            Operand::source(BodyRead::indexed(r, vec![Formula::count(1)])),
        ),
    ];
    use AssertionRelation::{AtLeast, AtMost, Equal};
    for (what, of) in of {
        for (relation, bound, written) in [
            (Equal, 2, Some(true)),
            (Equal, 3, Some(false)),
            (AtMost, 1, Some(false)),
            (AtLeast, 1, None),
        ] {
            let mut w = W {
                doc: w.doc.clone(),
                root: w.root,
            };
            let since = w.assert_related(of.clone(), relation, Formula::count(bound));
            let made = claim.edits(&w.doc, Tol::witness());
            let what = format!("solids({what}) {relation:?} {bound}");
            match written {
                Some(true) => {
                    assert_eq!(claim.held_in(&w.doc), Some(since), "{what}");
                    assert!(made.unwrap().edits.is_empty(), "{what}");
                }
                Some(false) => assert!(
                    matches!(&made, Err(EditError::CountOutdated { assertion })
                        if assertion.id() == since),
                    "{what}: {:?}",
                    made.map(|made| made.edits)
                ),
                None => assert!(!made.unwrap().edits.is_empty(), "{what}"),
            }
        }
    }
}

/// **Two counts of one body that both fail are pointed at**, one written
/// on it and one on its copy: rewriting either leaves the other failing.
#[test]
fn a_failing_count_of_a_body_and_of_its_copy() {
    let mut w = W::new("r-both");
    let p = w.bx(PLATE);
    let s = w.bx(saw(4.0));
    let c = w.cut(p, s);
    let copy = w.place(c);
    let first = w.assert_solids(copy, 3);
    w.assert_solids(c, 4);
    let f = found(&w.doc);
    let CheckEvidence::Connectedness { answer, .. } = &f[0].evidence else {
        panic!("{:?}", f[0])
    };
    assert_eq!(*answer, PiecesAnswer::Failing(first));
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
    assert_eq!(got[0].0, whole(c));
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
    let other = w.bx([[0.0, 1.0], [20.0, 21.0], [0.0, 1.0]]);
    let set = w.set(&[other, c]);
    let sp = fixture::space(&w.doc, a);
    let copy = w.ins(Node::place(
        BodyRead::plain(Operand::Node(set)),
        Operand::Var(sp),
        stand().bundle(),
    ));
    let base = w.doc.clone();
    let v = |n: N| base.output(n, 0).unwrap();
    for (what, of, want) in [
        ("the whole piece", v(other), 0),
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
        assert!(got.iter().all(|r| r.0 == whole(c)), "{what}: {got:?}");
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
    assert_eq!(got, [(whole(c), 2, 1, true)]);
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
/// **A finding says which body it is about, as its button does**: the
/// half of a split, and the member of a family, member 0 among them.
///
/// *Breaks if* the sentence names the operation alone, or a family of
/// splits drops the half or the member.
#[test]
fn each_finding_about_a_split_says_which_body() {
    for (family, bodies) in [
        (false, vec!["'s above", "'s below"]),
        (
            true,
            vec!["member 0 of ", "member 1 of ", "'s above", "'s below"],
        ),
    ] {
        let doc = split_n(family);
        let f = found(&doc);
        let by = Speaker::of(&doc);
        let said: Vec<String> = (f.iter())
            .map(|f| f.headline_beside_its_assertion(by).to_string())
            .collect();
        let whose: BTreeSet<_> = f.iter().map(|f| row(&doc, f).0).collect();
        assert_eq!(whose.len(), if family { 4 } else { 2 }, "{said:?}");
        assert_eq!(BTreeSet::from_iter(&said).len(), said.len(), "{said:?}");
        for body in bodies {
            assert_eq!(
                said.iter().filter(|said| said.contains(body)).count(),
                f.len() / 2,
                "{body:?}: {said:?}"
            );
        }
        for f in &f {
            let Some(CarriedAssertion::Claim(claim)) = f.carried_assertion() else {
                panic!("{f:?}")
            };
            let FindingSubject::Output { read, .. } = &f.subject else {
                panic!("{f:?}")
            };
            // Each member comes out alike, so one claim is over them all.
            assert_eq!(
                claim.said(by).to_string(),
                format!("solids({}) = 2", by.body(*read, &[]))
            );
        }
    }
}

/// Three boxes in a row, the middle one cut in two: the document, and the
/// cut, a family a binder yields.
pub(crate) fn one_of_three_in_two() -> (W, N) {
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
    (w, c)
}

/// **One member of a family is answered alone**: the button says
/// `solids(xs[1]) = 2`, the body the sentence names, and the finding is
/// quiet under it, as it is under the same claim written by hand.
///
/// *Breaks if* the claim is over the whole family, which fails at the
/// other two, or is withheld.
#[test]
fn one_member_of_a_family_can_be_answered() {
    let (mut w, c) = one_of_three_in_two();
    let f = found(&w.doc);
    let [f] = f.as_slice() else { panic!("{f:?}") };
    assert_eq!(row(&w.doc, f), ((c, 0, vec![1]), 2, 1, true));
    assert!(!f.evidence.never_refuses());
    let by = Speaker::of(&w.doc);
    let xs = w.doc.output(c, 0).unwrap();
    let body = by.body(xs, &[1]).to_string();
    assert!(body.starts_with("member 1 of "), "{body}");
    let Some(CarriedAssertion::Claim(claim)) = f.carried_assertion() else {
        panic!("{f:?}")
    };
    assert_eq!(claim.said(by).to_string(), format!("solids({body}) = 2"));
    let beside = f.headline_beside_its_assertion(by).to_string();
    assert!(beside.contains(&body), "{beside}");

    let d = press(&w.doc).unwrap();
    assert!(claim.held_in(&d).is_some() && claim.held_in(&w.doc).is_none());
    assert_eq!(say(&d, "pressed"), [((c, 0, vec![1]), 2, 1, false)]);
    assert_eq!(verdicts(&d), [true]);

    let one = Operand::source(BodyRead::indexed(c, vec![Formula::count(1)]));
    w.assert_related(one, AssertionRelation::Equal, Formula::count(2));
    assert_eq!(say(&w.doc, "by hand"), [((c, 0, vec![1]), 2, 1, false)]);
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
    assert_eq!(
        f.iter().map(|f| row(&doc, f)).collect::<Vec<_>>(),
        [(whole(u), 4, 1, true)]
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
        got.contains(&(whole(c2), 3, 2, true)),
        "the second cut's own pieces come next"
    );
    let d = press(&d).unwrap();
    assert_eq!(
        say(&d, "both answered"),
        [(whole(c2), 3, 2, false), (whole(c1), 2, 1, false)]
    );
}

/// **Pieces are counted, not followed** (CHECKS DS6): a cut over two parts
/// that takes one away whole and breaks the other leaves two, as many as
/// the parts, and is no finding. The limit's row is
/// `work/coincide/connectedness-counts-pieces-and-does-not-follow-them.md`.
#[test]
fn a_part_broken_beside_one_removed_is_no_finding() {
    let mut w = W::new("r-set");
    let a = w.bx([[0.0, 4.0], [0.0, 1.0], [0.0, 1.0]]);
    let b = w.bx([[0.0, 1.0], [3.0, 4.0], [0.0, 1.0]]);
    let s = w.set(&[a, b]);
    let t1 = w.bx([[2.0, 2.5], [-1.0, 2.0], [-1.0, 2.0]]);
    let t2 = w.bx([[-1.0, 2.0], [2.5, 5.0], [-1.0, 2.0]]);
    let t = w.uni(&[t1, t2]);
    let c = w.cut(s, t);
    w.place(c);
    let read = w.doc.output(c, 0).unwrap();
    let (body, _) = subject_body(&w.doc, &eval(&w.doc), read, &[]).unwrap();
    assert_eq!(body.body().solids().count(), 2, "the premise");
    assert_eq!(
        say(&w.doc, "one of two parts removed, the other broken"),
        []
    );
}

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
    assert_eq!(say(&w.doc, "a U met with a bar"), [(whole(m), 2, 1, true)]);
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
    assert_eq!(say(&m.doc, "mirrored"), [(whole(c), 2, 1, true)]);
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
    assert_eq!(say(&d, "split"), [(whole(c), 2, 1, true)]);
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
        [(whole(c), 2, 1, true)]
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
    assert_eq!(say(&d, "4 feet, fused"), [(whole(u), 4, 1, true)]);
    assert_eq!(presses(&d, "feet"), 1);
}

/// **A holding assertion states its count, fewer than the recipe's too**:
/// a cut over two parts that takes one away, said to leave one, then a cut
/// that breaks it. Two went into the first and two come out of the second,
/// and the second is found; answered, it stays a note through a further
/// operation.
///
/// *Breaks if* an assertion can only raise what a body states.
#[test]
fn a_count_said_to_fall_is_what_the_next_cut_starts_with() {
    let mut w = W::new("r-fewer");
    let a = w.bx([[0.0, 4.0], [0.0, 1.0], [0.0, 1.0]]);
    let b = w.bx([[0.0, 1.0], [3.0, 4.0], [0.0, 1.0]]);
    let s = w.set(&[a, b]);
    let t = w.bx([[-1.0, 2.0], [2.5, 5.0], [-1.0, 2.0]]);
    let one = w.cut(s, t);
    let saw = w.bx([[2.0, 2.5], [-1.0, 2.0], [-1.0, 2.0]]);
    let two = w.cut(one, saw);
    let far = w.bx([[-1.0, 0.5], [-1.0, 0.5], [-1.0, 2.0]]);
    let trimmed = w.cut(two, far);
    w.place(trimmed);
    assert_eq!(say(&w.doc, "one part taken, the other broken"), []);
    w.assert_solids(one, 1);
    assert_eq!(say(&w.doc, "said to be one"), [(whole(two), 2, 1, true)]);
    let d = press(&w.doc).unwrap();
    assert_eq!(say(&d, "answered"), [(whole(two), 2, 1, false)]);
}

/// **A blend and a shell state what the body they work on states**: a plate
/// cut in two, then filleted, chamfered or hollowed, is found at the cut.
///
/// *Breaks if* any is read as building its body anew, which states
/// whatever it comes out in, and finds nothing.
#[test]
fn a_break_is_followed_through_a_fillet_a_chamfer_and_a_shell() {
    let mut w = W::new("r-blends");
    let p = w.bx(PLATE);
    let s = w.bx(saw(4.0));
    let c = w.cut(p, s);
    let ev = eval(&w.doc);
    // The two ends of the plate the cut left alone, each on its own piece.
    let ends = |doc: &ProfileDoc| -> Vec<StableName> {
        let read = doc.output(c, 0).unwrap();
        let (body, _) = subject_body(doc, &ev, read, &[]).unwrap();
        let table = fixture::table(&ev, c);
        (body.body().edges())
            .filter(|(e, _)| {
                (fixture::ends(body.body(), *e).into_iter())
                    .map(|v| fixture::point_modulo_position(body.body(), v).unwrap())
                    .all(|p| p.y == 0.0 && (p.x == 0.0 || p.x == 10.0))
            })
            .map(|(e, _)| {
                table
                    .name_of(&EntityRef {
                        body: 0,
                        key: EntityKey::Edge(e),
                    })
                    .unwrap()
                    .clone()
            })
            .collect()
    };
    let edges = Operand::select(c, ends(&w.doc));
    let top = all_faces(&ev, c)
        .into_iter()
        .filter(|name| {
            let table = fixture::table(&ev, c);
            let read = w.doc.output(c, 0).unwrap();
            let (body, _) = subject_body(&w.doc, &ev, read, &[]).unwrap();
            let face = fixture::face_of(table, "a face", name);
            fixture::face_vertices(body.body(), face)
                .into_iter()
                .all(|v| fixture::point_modulo_position(body.body(), v).unwrap().z == 1.0)
        })
        .collect();
    for (what, node) in [
        (
            "fillet",
            Node::Fillet {
                radius: len(0.1),
                selection: edges.clone(),
            },
        ),
        (
            "chamfer",
            Node::Chamfer {
                distance: len(0.1),
                selection: edges.clone(),
            },
        ),
        (
            "shell",
            Node::Shell {
                thickness: len(0.1),
                open: Operand::select(c, top),
            },
        ),
    ] {
        let mut x = W {
            doc: w.doc.clone(),
            root: w.root,
        };
        let made = x.ins(node);
        x.place(made);
        assert_eq!(say(&x.doc, what), [(whole(c), 2, 1, true)], "{what}");
    }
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
    pub(crate) fn bx(b: Bx) -> Self {
        let inside = |i: usize| {
            let at = [i / (G * G), i / G % G, i % G].map(|c| (c as f64 + 0.5) / 4.0);
            (0..3).all(|k| b[k][0] < at[k] && at[k] < b[k][1])
        };
        Vox((0..G * G * G).map(inside).collect())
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
    let mut r = Rng(0x0098_1620_2612_2277);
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
                0..=2 => (w.cut(cur, t), cv.zip(&tv, |a, b| a && !b), vec![cur], "cut"),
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
        let f: Vec<_> = f.into_iter().map(|f| row(&w.doc, f)).collect();
        let n = all[&cur].0.comps().1;
        // skip touching-at-an-edge disagreements
        let read = w.doc.output(cur, 0).unwrap();
        let kernel =
            subject_body(&w.doc, &ev, read, &[]).map_or(0, |(b, _)| b.body().solids().count());
        if kernel != n {
            wrong_count += 1;
            continue;
        }
        // true breaks: operations on the chain where one component of an operand parts, or a union that joins nothing
        let broke = |at: N| -> bool {
            let (v, from, k) = &all[&at];
            match *k {
                "box" => false,
                "union" => v.comps().1 > 1,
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
                if !broke(x.0.0) {
                    misblamed += 1;
                    samples.push(format!("misblamed {round}"))
                }
                // did the pieces blamed survive? the blamed op's components, restricted to the final body
                let blamed = &all[&x.0.0].0;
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
