//! **A run holds a member budget** (DESIGN.md Band 1, Cancelation): the
//! listing steps every family of an evaluation may take together,
//! charged at admission in the schedule's order before anything is
//! built. Running out is [`Halted::Exhausted`], the completed prefix
//! kept, the crossing family and everything after it holding no result.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::block;
use crate::fixture;
use crate::g_index_families::ring;
use editor_core::{
    CancelToken, Coord, DEFAULT_MEMBER_BUDGET, Dimension, EvalOptions, Evaluation, Formula, Halted,
    Node, Owed, PriorRun, ProfileDoc, RecipeNodeId, TargetAxis, Underway,
};
use geom_core::Tol;

type Ran = Result<Evaluation<f64>, Underway<f64>>;

fn run(doc: &ProfileDoc, prior: Option<&dyn PriorRun<f64>>, opts: &EvalOptions) -> Ran {
    editor_core::evaluate::<f64>(doc, prior, &CancelToken::new(), opts, Tol::witness())
}

/// Where a run stopped, and for what.
fn halted(ran: Ran) -> Option<Halted> {
    ran.err().and_then(|run| run.halted())
}

fn budget(member_budget: u64, parallel: bool) -> EvalOptions {
    EvalOptions {
        member_budget,
        parallel,
        ..Default::default()
    }
}

/// **Two families off one block**: `a` over `i = index(3)` and, inserted
/// after it, `b` over `j = index(5)`, each sliding a copy along `x` by
/// its index. So `a` is charged 3 listing steps and `b` 5, `a` first in
/// the schedule's order, and both stand in one level.
fn two_families() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("budget-two", Tol::witness());
    let (doc, i) = fixture::index(doc, "i", 3);
    let (doc, j) = fixture::index(doc, "j", 5);
    let (doc, cell) = block(doc, (0.0, 0.5), (0.0, 0.5), 0.5);
    let slide = |index| Formula::mul(fixture::scalar_of(index), fixture::len(1.0)).unwrap();
    let (doc, a) = fixture::family_of(doc, cell, vec![(Coord::slide(TargetAxis::X), slide(i))]);
    let (doc, b) = fixture::family_of(doc, cell, vec![(Coord::slide(TargetAxis::X), slide(j))]);
    (doc, a, b)
}

/// The run out at `b` under a budget of 6: `a`'s 3 steps admitted, and
/// `b`'s 5 passing the 3 left.
const OUT_AT_B: u64 = 6;

/// `ran` ran out at `b` after `a`, holding `a` and not `b`, and hands out
/// what a reader asks of `a` alone. Red if a run that stopped hands out
/// nothing, lets a reader have the family it did not build, or counts it
/// out of what it was asked for.
fn out_at_b(ran: Ran, a: RecipeNodeId, b: RecipeNodeId, what: &str) -> Underway<f64> {
    let run = ran.expect_err(what);
    assert_eq!(
        run.halted(),
        Some(Halted::Exhausted {
            at: b,
            held: 3,
            budget: OUT_AT_B
        }),
        "{what}: the run runs out at the second family, the first's 3 steps held"
    );
    assert!(
        run.stand(a).is_ok(),
        "{what}: the first family is in the prefix"
    );
    assert_eq!(
        run.owed(b),
        Some(Owed::Stopped),
        "{what}: the crossing family holds no result"
    );
    let (far, settled) = (run.how_far(), run.stands().count());
    assert_eq!(
        (far.settled, far.of),
        (settled, settled + 1),
        "{what}: `b` alone is short of the count"
    );
    let settled = run.reads(&[a]).expect("the first family settled");
    assert!(
        settled.stands().any(|(node, _)| node == a),
        "{what}: a reader of the first family is handed it"
    );
    assert_eq!(
        run.reads(&[a, b]).expect_err("the second did not"),
        (b, Owed::Stopped),
        "{what}: a reader of both is refused at the one owed"
    );
    run
}

/// **A ring of `u32::MAX` copies, evaluated headless with no cancel,
/// runs out at admission** instead of building members until the
/// allocator aborts: the ring holds no result, the block it copies
/// does, on the serial walk and the level schedule alike. Red (it never
/// returns) where nothing bounds a run nobody cancels.
#[test]
fn a_huge_ring_nobody_cancels_runs_out_before_it_builds() {
    let (doc, the_block, ring) = ring(i64::from(u32::MAX));
    for parallel in [false, true] {
        let run = run(&doc, None, &budget(DEFAULT_MEMBER_BUDGET, parallel))
            .expect_err("the ring is past the default budget");
        assert_eq!(
            run.halted(),
            Some(Halted::Exhausted {
                at: ring,
                held: 0,
                budget: DEFAULT_MEMBER_BUDGET
            }),
            "parallel {parallel}: the ring runs out of the default budget"
        );
        assert_eq!(
            run.owed(ring),
            Some(Owed::Stopped),
            "parallel {parallel}: the ring holds no result"
        );
        assert!(
            run.stand(the_block).is_ok(),
            "parallel {parallel}: the block before it is in the prefix"
        );
    }
}

/// **The serial walk and the level schedule run out at the same family,
/// holding the same steps**: two families in one level, the second
/// crossing. Red if the level schedule charges a level as a whole, or
/// in another order than the schedule's.
#[test]
fn both_schedules_run_out_at_the_same_family() {
    let (doc, a, b) = two_families();
    for parallel in [false, true] {
        let ev = run(&doc, None, &budget(OUT_AT_B, parallel));
        out_at_b(ev, a, b, &format!("parallel {parallel}"));
    }
}

/// **The level schedule charges in the schedule's order, not level by
/// level**: a placement `p` over `i = index(3)` copies a block, and an
/// extrude `c` whose depth reads `j = index(5)`, inserted after it,
/// stands a level BELOW `p` (its profile reads nothing) yet after it in
/// the schedule's order. Under a budget of 6, `p`'s 3 steps are
/// admitted and `c`'s 5 cross, on both schedules. Red if a level is
/// charged before the next is: `c`, a level earlier, would be charged
/// first and `p` would cross.
#[test]
fn a_family_a_level_down_and_later_in_order_crosses_after() {
    let doc = ProfileDoc::empty_derived("budget-levels", Tol::witness());
    let (doc, i) = fixture::index(doc, "i", 3);
    let (doc, j) = fixture::index(doc, "j", 5);
    let (doc, cell) = block(doc, (0.0, 0.5), (0.0, 0.5), 0.5);
    let slide = Formula::mul(fixture::scalar_of(i), fixture::len(1.0)).unwrap();
    let (doc, p) = fixture::family_of(doc, cell, vec![(Coord::slide(TargetAxis::X), slide)]);
    let (doc, profile) = fixture::on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![fixture::square(0.0, 0.0, 0.5)],
    );
    let depth = Formula::mul(
        Formula::count_to_scalar(
            Formula::add(Formula::var(j, Dimension::Count), Formula::count(1)).unwrap(),
        )
        .unwrap(),
        fixture::len(0.25),
    )
    .unwrap();
    let (doc, c) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: depth,
            slide: editor_core::straight(),
        },
    );
    let doc = fixture::yielded(doc, c);
    let ev = run(&doc, None, &EvalOptions::default()).expect("the default admits both");
    let at = |id| ev.order.iter().position(|&n| n == id).unwrap();
    assert!(
        at(p) < at(c),
        "the placement precedes the extrude in the order"
    );
    for parallel in [false, true] {
        let ev = run(&doc, None, &budget(OUT_AT_B, parallel));
        out_at_b(ev, p, c, &format!("parallel {parallel}"));
    }
}

/// **The verdict is the document's and the budget's alone**: a run over
/// a warm memo that holds both families, and a cold run of the
/// document saved and loaded, run out where a cold run does. Red if a
/// memo-served family is not charged, or a run out enters the memo.
#[test]
fn a_warm_memo_and_a_cold_load_run_out_alike() {
    let (doc, a, b) = two_families();
    let full = run(&doc, None, &EvalOptions::default()).expect("the default admits both");
    out_at_b(run(&doc, None, &budget(OUT_AT_B, false)), a, b, "cold");
    let warm = run(&doc, Some(&full), &budget(OUT_AT_B, false));
    let warm = out_at_b(warm, a, b, "warm");
    assert!(
        warm.reused() > 0,
        "the warm run served its prefix from the memo"
    );
    let text = editor_core::save(&doc, Tol::witness()).expect("saves");
    let loaded = editor_core::load(&text, Tol::witness()).expect("loads");
    out_at_b(run(&loaded, None, &budget(OUT_AT_B, false)), a, b, "loaded");
}

/// **Raising the budget on the same prior evaluates the family**: the
/// run that ran out is the next run's memo, and a budget that admits
/// `b` builds all five of its members. Red if running out entered a
/// node result the memo serves.
#[test]
fn raising_the_budget_over_the_run_that_ran_out_evaluates_it() {
    let (doc, a, b) = two_families();
    let out = run(&doc, None, &budget(OUT_AT_B, false));
    let out = out_at_b(out, a, b, "the prior");
    let raised = run(&doc, Some(&out), &budget(8, false)).expect("8 admits 3 + 5");
    let members = raised
        .stand(b)
        .ok()
        .and_then(editor_core::Stand::family)
        .map(|family| &family.members)
        .expect("the second family evaluates");
    assert_eq!(members.members.len(), 5, "every member of it");
}

/// **Listing steps count the outer values that bind no member**: an
/// outer `index(10^6)` over an inner index of count 0 lists no member
/// and still runs out at admission, of a budget of a thousand. Red if
/// the budget counts members.
#[test]
fn outer_values_over_empty_inner_indices_run_out() {
    let doc = ProfileDoc::empty_derived("budget-empty-inner", Tol::witness());
    let (doc, i) = fixture::index(doc, "i", 1_000_000);
    let (doc, j) = fixture::index_of(doc, "j", Formula::count(0), Some(i));
    let (doc, cell) = block(doc, (0.0, 0.5), (0.0, 0.5), 0.5);
    let slide = |index| Formula::mul(fixture::scalar_of(index), fixture::len(1.0)).unwrap();
    let (doc, grid) = fixture::family_of(
        doc,
        cell,
        vec![
            (Coord::slide(TargetAxis::X), slide(i)),
            (Coord::slide(TargetAxis::Y), slide(j)),
        ],
    );
    let ev = run(&doc, None, &budget(1_000, false)).expect_err("the budget is a thousand");
    assert_eq!(
        ev.halted(),
        Some(Halted::Exhausted {
            at: grid,
            held: 0,
            budget: 1_000
        }),
        "a million outer values are a million listing steps"
    );
}

/// **A part of `n` copies**: a document `name` holding a row of `n`
/// copies of a block, over `k = index(n)`, its world the row.
fn row_part(name: &str, n: i64) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (doc, k) = fixture::index(doc, "k", n);
    let (doc, cell) = block(doc, (0.0, 0.5), (0.0, 0.5), 0.5);
    let slide = Formula::mul(fixture::scalar_of(k), fixture::len(1.0)).unwrap();
    fixture::family_of(doc, cell, vec![(Coord::slide(TargetAxis::X), slide)])
}

/// A document `name` instancing each of `parts`, in order, and its
/// instances.
fn instances_of(name: &str, parts: &[editor_core::DocRef]) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let mut doc = ProfileDoc::empty_derived(name, Tol::witness());
    let mut instances = Vec::new();
    for &part in parts {
        let (next, instance) = fixture::insert(doc, fixture::mated_instance(part));
        doc = next;
        instances.push(instance);
    }
    (doc, instances)
}

/// `doc` evaluated under `member_budget` through `store`, the prior
/// `prior`.
fn through(
    doc: &ProfileDoc,
    store: &fixture::resolver::PartStore,
    prior: Option<&dyn PriorRun<f64>>,
    member_budget: u64,
) -> Ran {
    run(
        doc,
        prior,
        &EvalOptions {
            member_budget,
            ..fixture::resolver::with_resolver(store.clone())
        },
    )
}

/// A row part of `n` copies in `store`: its row listed twice (the row,
/// and its world's placement of it), so `2n` steps.
fn row_part_in(
    store: &mut fixture::resolver::PartStore,
    name: &str,
    n: i64,
) -> editor_core::DocRef {
    store
        .insert_family_part(row_part(name, n), Tol::witness())
        .0
}

/// **A part is charged at its instance, warm or cold**: a part of 10
/// steps runs out of a budget of 3 at its instance, cold and over a
/// prior that carries its row. Red if a carried row is not charged.
#[test]
fn a_carried_part_is_charged_as_an_evaluated_one() {
    let mut store = fixture::resolver::PartStore::new();
    let part = row_part_in(&mut store, "budget-part-five", 5);
    let (doc, instances) = instances_of("budget-carried", &[part]);
    let out = Some(Halted::Exhausted {
        at: instances[0],
        held: 0,
        budget: 3,
    });
    assert_eq!(halted(through(&doc, &store, None, 3)), out, "cold");
    let full = through(&doc, &store, None, DEFAULT_MEMBER_BUDGET).expect("the default admits it");
    assert_eq!(halted(through(&doc, &store, Some(&full), 3)), out, "warm");
}

/// **Parts share the run's one budget**: parts of 4 and 6 steps each
/// fit a budget of 8 and together cross it at the second instance, the
/// first's 4 held, on both schedules. Red if each part's build is a run
/// of its own under the whole budget.
#[test]
fn two_parts_that_each_fit_together_run_out() {
    let mut store = fixture::resolver::PartStore::new();
    let two = row_part_in(&mut store, "budget-part-two", 2);
    let three = row_part_in(&mut store, "budget-part-three", 3);
    let (doc, instances) = instances_of("budget-two-parts", &[two, three]);
    for parallel in [false, true] {
        let ev = run(
            &doc,
            None,
            &EvalOptions {
                member_budget: 8,
                parallel,
                ..fixture::resolver::with_resolver(store.clone())
            },
        )
        .expect_err("the two cross");
        assert_eq!(
            ev.halted(),
            Some(Halted::Exhausted {
                at: instances[1],
                held: 4,
                budget: 8
            }),
            "parallel {parallel}: the second instance crosses"
        );
        assert!(ev.stand(instances[0]).is_ok(), "the first is in the prefix");
    }
}

/// **A part is charged before anything is built**: `p` instances two
/// parts of 6 steps, so its build is 12. Under 11 the run runs out at
/// `p`'s instance having built nothing; under 12 it builds all three.
/// Red if a part's parts are built before they are charged.
#[test]
fn nested_parts_run_out_before_any_is_built() {
    let mut store = fixture::resolver::PartStore::new();
    let q1 = row_part_in(&mut store, "budget-q-one", 3);
    let q2 = row_part_in(&mut store, "budget-q-two", 3);
    let p = store.insert(instances_of("budget-p", &[q1, q2]).0, Tol::witness());
    let (doc, instances) = instances_of("budget-nested", &[p]);
    let out = through(&doc, &store, None, 11).expect_err("11 is one short");
    assert_eq!(
        out.halted(),
        Some(Halted::Exhausted {
            at: instances[0],
            held: 0,
            budget: 11
        }),
        "the instance runs out"
    );
    assert_eq!(out.part_evaluations(), 0, "and no part was built");
    let fits = through(&doc, &store, None, 12).expect("12 admits it");
    assert_eq!(fits.part_evaluations, 3, "and every part is built");
}

/// **A part whose build refuses is charged its listing all the same**:
/// two parts with no world product, rows of 5 and 6 copies, fault at
/// their instances, and together list 11 steps, so a budget of 10 runs
/// out at the second. Red if a faulted part charges nothing.
#[test]
fn faulting_parts_are_charged_what_they_list() {
    let mut store = fixture::resolver::PartStore::new();
    let five = store.insert(row_part("budget-fault-five", 5).0, Tol::witness());
    let six = store.insert(row_part("budget-fault-six", 6).0, Tol::witness());
    let (doc, instances) = instances_of("budget-faulting", &[five, six]);
    let ev = through(&doc, &store, None, 10).expect_err("10 is one short");
    assert_eq!(
        ev.halted(),
        Some(Halted::Exhausted {
            at: instances[1],
            held: 5,
            budget: 10
        }),
        "the second instance crosses"
    );
    assert!(
        matches!(
            ev.stand(instances[0]),
            Err(editor_core::NotStanding::Settled(
                editor_core::NodeStanding::Failed { .. }
            ))
        ),
        "the first, admitted, refuses its faulted part"
    );
}

/// **The top's instances of one part share its build, and its charge**:
/// two instances of a part of 6 steps fit a budget of 6 and build it
/// once, and run out of 5 at the first. Red if each instance is charged.
#[test]
fn a_part_instanced_twice_at_the_top_is_charged_once() {
    let mut store = fixture::resolver::PartStore::new();
    let part = row_part_in(&mut store, "budget-twice", 3);
    let (doc, instances) = instances_of("budget-twice-top", &[part, part]);
    let fits = through(&doc, &store, None, 6).expect("charged once, 6 fits");
    assert_eq!(fits.part_evaluations, 1, "and built once");
    assert_eq!(
        halted(through(&doc, &store, None, 5)),
        Some(Halted::Exhausted {
            at: instances[0],
            held: 0,
            budget: 5
        }),
        "and 5 does not, at the first instance"
    );
}

/// **A child two parents share is charged where each builds it**: `a`
/// and `b` each instance `c` (6 steps), and the build builds `c` once per
/// parent, so each parent charges 6 and the run 12, the listing of both
/// builds of `c`. 12 admits it and builds four documents; 11 runs out at
/// `b` with `a`'s 6 held. Red if `c` is charged once for two builds.
#[test]
fn a_diamond_is_charged_the_builds_it_makes() {
    let mut store = fixture::resolver::PartStore::new();
    let c = row_part_in(&mut store, "budget-diamond-c", 3);
    let a = store.insert(instances_of("budget-diamond-a", &[c]).0, Tol::witness());
    let b = store.insert(instances_of("budget-diamond-b", &[c]).0, Tol::witness());
    let (doc, instances) = instances_of("budget-diamond", &[a, b]);
    let fits = through(&doc, &store, None, 12).expect("12 admits the diamond");
    assert_eq!(fits.part_evaluations, 4, "a, b and c twice");
    assert_eq!(
        halted(through(&doc, &store, None, 11)),
        Some(Halted::Exhausted {
            at: instances[1],
            held: 6,
            budget: 11
        }),
        "11 runs out at b"
    );
}

/// **A part built at the top and inside another is charged twice**:
/// the top instances `p` (which instances `q`, 6 steps) and `q` itself;
/// the build builds `q` in `p`'s descent and again at the top, so 12 is
/// charged for its two builds, and 11 runs out at `q`'s instance with
/// `p`'s 6 held. Red if `q` is charged once.
#[test]
fn a_part_at_the_top_and_below_it_is_charged_at_both() {
    let mut store = fixture::resolver::PartStore::new();
    let q = row_part_in(&mut store, "budget-both-q", 3);
    let p = store.insert(instances_of("budget-both-p", &[q]).0, Tol::witness());
    let (doc, instances) = instances_of("budget-both", &[p, q]);
    let fits = through(&doc, &store, None, 12).expect("12 admits both");
    assert_eq!(fits.part_evaluations, 3, "p, and q twice");
    assert_eq!(
        halted(through(&doc, &store, None, 11)),
        Some(Halted::Exhausted {
            at: instances[1],
            held: 6,
            budget: 11
        }),
        "11 runs out at q's instance"
    );
}

/// **A lattice is charged as the build it makes, and refuses**: four
/// levels of two documents, each instancing both below, over two row
/// parts of one copy with no world (1 step each, built and faulted).
/// Each level's document is built once per parent, so a level charges
/// twice the one below: 2, 4, 8, 16, and the top's two instances 32,
/// over 62 builds. 32 admits it and builds all 62; 31 runs out at the
/// second instance, having built the first's 31. Red if a shared
/// document is charged once for the builds the descent repeats.
#[test]
fn a_lattice_is_charged_its_builds() {
    let mut store = fixture::resolver::PartStore::new();
    let mut level = [
        store.insert(row_part("budget-lattice-0a", 1).0, Tol::witness()),
        store.insert(row_part("budget-lattice-0b", 1).0, Tol::witness()),
    ];
    for depth in 1..=4 {
        level = [
            store.insert(
                instances_of(&format!("budget-lattice-{depth}a"), &level).0,
                Tol::witness(),
            ),
            store.insert(
                instances_of(&format!("budget-lattice-{depth}b"), &level).0,
                Tol::witness(),
            ),
        ];
    }
    let (doc, instances) = instances_of("budget-lattice", &level);
    let fits = through(&doc, &store, None, 32).expect("32 admits the lattice");
    assert_eq!(fits.part_evaluations, 62, "every build the charge counted");
    let out = through(&doc, &store, None, 31).expect_err("31 is one short");
    assert_eq!(
        out.halted(),
        Some(Halted::Exhausted {
            at: instances[1],
            held: 16,
            budget: 31
        }),
        "31 runs out at the second instance"
    );
    assert_eq!(out.part_evaluations(), 31, "having built the first alone");
}
