//! **Review probes of the connectedness check's answers** (PR 9816, the
//! delta to c96178cb7): one body, one count.
//!
//! Red at c96178cb7, each a finding of the review:
//! `a_member_already_counted_is_not_counted_again`,
//! `a_change_found_earlier_does_not_write_over_a_formula`,
//! `a_count_through_a_copy`,
//! `a_count_written_the_other_way_round_is_heard` and
//! `a_count_of_the_last_cut_is_not_cited_for_the_first`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::fixture::{self, step};
use crate::review_9816::{PLATE, W, found, press, saw, say, verdicts, whole};
use editor_core::*;
use geom_core::Tol;

/// Every body `doc`'s assertions count, by the read each writes.
fn counts(doc: &ProfileDoc) -> usize {
    (doc.ids().into_iter())
        .filter(|&id| matches!(doc.node(id), Some(Node::Assertion(_))))
        .count()
}

/// Three boxes in a row, each cut in two, the cut a yielded family.
fn three_in_two() -> (W, RecipeNodeId) {
    let mut w = W::new("d-three");
    let a = w.bx([[0.0, 2.0], [0.0, 2.0], [0.0, 1.0]]);
    let saws: Vec<_> = [1.0, 4.0, 7.0]
        .map(|x| w.bx([[x, x + 0.5], [-1.0, 3.0], [-1.0, 2.0]]))
        .to_vec();
    let s = w.uni(&saws);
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

/// **A member already counted is not counted again by the claim over its
/// family.** `solids(xs[1]) = 2` holds, and every member comes out in two;
/// the others' button must not write a second count for member 1.
#[test]
fn a_member_already_counted_is_not_counted_again() {
    let (mut w, c) = three_in_two();
    let one = Operand::source(BodyRead::indexed(c, vec![Formula::count(1)]));
    w.assert_related(one, AssertionRelation::Equal, Formula::count(2));
    let before = say(&w.doc, "xs[1] = 2 held, all in two");
    println!("{before:?}");
    let f = found(&w.doc);
    let loud = f.iter().find(|f| f.is_loud()).expect("members 0 and 2");
    let Some(CarriedAssertion::Claim(claim)) = loud.carried_assertion() else {
        panic!("{loud:?}")
    };
    println!("offers {}", claim.said(Speaker::of(&w.doc)));
    assert!(
        !claim.references()[0].member().is_empty(),
        "the claim over the whole family counts member 1 a second time"
    );
}

/// **The kernel's edit rewrites only the plain number it was minted over**:
/// a change found before the bound became a formula is not that number's
/// any more.
#[test]
fn a_change_found_earlier_does_not_write_over_a_formula() {
    let mut w = W::new("d-stale");
    let p = w.bx(PLATE);
    let s = w.bx(saw(3.0));
    let c = w.cut(p, s);
    w.place(c);
    let said = w.assert_solids(c, 1);
    let f = found(&w.doc);
    let Some(CarriedAssertion::Recount(recount)) = f[0].carried_assertion() else {
        panic!("{:?}", f[0])
    };
    let Some(Node::Assertion(Claim::Value { bound, .. })) = w.doc.node(said) else {
        panic!()
    };
    let bound = *bound;
    let (doc, _) = step(
        w.doc.clone(),
        DocEdit::DefineVar {
            var: bound.into(),
            def: VarDecl::defined(Formula::add(Formula::count(2), Formula::count(1)).unwrap()),
            fresh: Vec::new(),
        },
    );
    let written = doc.apply(&recount.edit(), Tol::witness());
    let over = written
        .as_ref()
        .is_ok_and(|w| w.doc.var(bound).unwrap().def() != doc.var(bound).unwrap().def());
    assert!(!over, "a formula was written over by a number");
}

/// `assert(2 = solids(x))`, the count written on the right.
#[test]
fn a_count_written_the_other_way_round_is_heard() {
    let mut w = W::new("d-flipped");
    let p = w.bx(PLATE);
    let s = w.bx(saw(3.0));
    let c = w.cut(p, s);
    w.place(c);
    let m = w.ins(Node::Measure {
        primitive: MeasurePrimitive::Solids { of: c.into() },
    });
    let v = w.doc.output(m, 0).unwrap();
    w.ins(Node::Assertion(Claim::Value {
        value: Formula::count(2),
        bound: Formula::var(v, Dimension::Count),
        relation: AssertionRelation::Equal,
    }));
    assert_eq!(verdicts(&w.doc), [true]);
    assert_eq!(say(&w.doc, "2 = solids(c)"), [(whole(c), 2, 1, false)]);
}

/// **A pattern apart on purpose is told so in one press.** What the row's
/// new number is offered as is `offers.rs`'s.
#[test]
fn a_pattern_apart_on_purpose_stays_told() {
    let mut w = W::new("d-pads");
    let a = w.bx([[0.0, 1.0], [0.0, 1.0], [0.0, 1.0]]);
    let (d, _, r) = fixture::row(w.doc.clone(), a, ("k", 4), TargetAxis::X, 3.0);
    let (d, u) = fixture::union_of_families(d, &[r]);
    w.doc = fixture::place(d, u).0;
    assert_eq!(say(&w.doc, "4 pads"), [(whole(u), 4, 1, true)]);
    let told = press(&w.doc).unwrap();
    assert!(found(&told).iter().all(|f| !f.is_loud()));
}

/// A count of a copy that fails, and the original's button.
#[test]
fn a_count_through_a_copy() {
    for k in [2, 3] {
        let mut w = W::new("d-copy");
        let p = w.bx(PLATE);
        let s = w.bx(saw(3.0));
        let c = w.cut(p, s);
        let (d, copy) = fixture::slid(w.doc.clone(), p, c, [0.0, 9.0, 0.0]);
        w.doc = d;
        w.place(copy);
        w.assert_solids(copy, k);
        say(&w.doc, &format!("solids(copy) = {k}"));
        let mut d = w.doc.clone();
        while let Some(next) = press(&d) {
            d = next;
            println!("pressed: {} counts, {:?}", counts(&d), verdicts(&d));
            say(&d, "after");
        }
        assert!(
            verdicts(&d).iter().all(|&held| held),
            "solids(copy) = {k}: a failing count left beside the one written"
        );
    }
}

/// **An assertion speaks for its own body**: `solids(c2) = 3` says nothing
/// of the first cut, which comes out in two, so the note that the first cut's
/// two are meant must not cite it (DESIGN `[assertions.quiet]`: "over that
/// body, with `n` the count found").
#[test]
fn a_count_of_the_last_cut_is_not_cited_for_the_first() {
    let mut w = W::new("d-last");
    let p = w.bx(PLATE);
    let s1 = w.bx(saw(3.0));
    let c1 = w.cut(p, s1);
    let s2 = w.bx(saw(6.0));
    let c2 = w.cut(c1, s2);
    w.place(c2);
    w.assert_solids(c2, 3);
    let got = say(&w.doc, "solids(c2) = 3 alone");
    assert!(!got.contains(&(whole(c1), 2, 1, false)), "{got:?}");
}

/// A set of two, one part taken by a cut: the scene, the cut, and a tool
/// that breaks the part left.
fn fewer() -> (W, RecipeNodeId, RecipeNodeId) {
    let mut w = W::new("d-fewer");
    let a = w.bx([[0.0, 4.0], [0.0, 1.0], [0.0, 1.0]]);
    let b = w.bx([[0.0, 1.0], [3.0, 4.0], [0.0, 1.0]]);
    let s = w.set(&[a, b]);
    let t = w.bx([[-1.0, 2.0], [2.5, 5.0], [-1.0, 2.0]]);
    let one = w.cut(s, t);
    let tool = w.bx([[2.0, 2.5], [-1.0, 2.0], [-1.0, 2.0]]);
    (w, one, tool)
}

/// **A count said to fall is heard through a copy, a set and a mirror, and
/// taking the assertion away takes the finding with it.**
#[test]
fn a_count_said_to_fall_through_what_is_built_on_it() {
    // Said of the copied body, and of the copy itself.
    for on_the_copy in [false, true] {
        let (mut w, one, tool) = fewer();
        let (d, copy) = fixture::slid(w.doc.clone(), one, one, [0.0, 0.0, 0.0]);
        w.doc = d;
        let two = w.cut(copy, tool);
        w.place(two);
        assert_eq!(say(&w.doc, "copy, unsaid"), []);
        let said = w.assert_solids(if on_the_copy { copy } else { one }, 1);
        assert_eq!(say(&w.doc, "copy, said"), [(whole(two), 2, 1, true)]);
        let (undone, _) = step(w.doc.clone(), DocEdit::DeleteNode { id: said });
        assert_eq!(say(&undone, "assertion deleted"), []);
        let d = press(&w.doc).unwrap();
        assert_eq!(say(&d, "answered"), [(whole(two), 2, 1, false)]);
        let (d, _) = step(d, DocEdit::DeleteNode { id: said });
        println!("{:?}", say(&d, "answered, then the lower count deleted"));
    }
    // In a set beside another part: one and one state two.
    let (mut w, one, tool) = fewer();
    w.assert_solids(one, 1);
    let far = w.bx([[20.0, 21.0], [0.0, 1.0], [0.0, 1.0]]);
    let both = w.set(&[one, far]);
    let cut = w.cut(both, tool);
    w.place(cut);
    assert_eq!(say(&w.doc, "in a set"), [(whole(cut), 3, 2, true)]);
}

/// **A break answered, taken away and said to be one, then a new break**:
/// only what the body still holds is noted.
#[test]
fn a_break_answered_then_taken_away() {
    let mut w = W::new("d-gone");
    let p = w.bx(PLATE);
    let s = w.bx(saw(8.0));
    let c = w.cut(p, s);
    w.assert_solids(c, 2);
    let off = w.bx([[8.2, 11.0], [-1.0, 5.0], [-1.0, 2.0]]);
    let one = w.cut(c, off);
    let mid = w.bx(saw(4.0));
    let two = w.cut(one, mid);
    w.place(two);
    println!("{:?}", say(&w.doc, "offcut gone, unsaid"));
    w.assert_solids(one, 1);
    assert_eq!(say(&w.doc, "offcut gone, said"), [(whole(two), 2, 1, true)]);
    let d = press(&w.doc).unwrap();
    assert_eq!(say(&d, "answered"), [(whole(two), 2, 1, false)]);
}
