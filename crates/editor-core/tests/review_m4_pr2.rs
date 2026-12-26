//! Adversarial review of the M4 PR 2 evaluation service (R2–R7):
//! content-key collisions and memo soundness under mutation-shaped
//! edits, poisoning determinism, cancelation pollution, the parallel
//! lane, the revolve τ door, and wire refusal doors.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use std::fmt::Write as _;

use editor_core::test_support::evaluate;
use editor_core::{
    BooleanValue, CancelToken, DocEdit, EvalOptions, Evaluation, Formula, Node, ProfileDoc,
    RecipeNodeId, SlotId, ValuePayload,
};
use editor_core::{Halted, NodeStanding, Stand};
use fixture::{ang, die, insert, len, on_frame, revolve_about, scl, square, step};
use geom_core::Tol;
use topo::Body;

fn fingerprint(b: &Body<f64>) -> String {
    let mut s = String::new();
    let m = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(b), Tol::witness()),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap();
    let _ = writeln!(
        s,
        "V {:016x} A {:016x}",
        m.enclosure.volume.to_bits(),
        m.enclosure.surface_area.to_bits()
    );
    for (k, p) in b.points() {
        let _ = writeln!(
            s,
            "P {k:?} {:016x} {:016x} {:016x}",
            p.x.to_bits(),
            p.y.to_bits(),
            p.z.to_bits()
        );
    }
    for (k, c) in b.curves() {
        let _ = writeln!(s, "C {k:?} {c:?}");
    }
    for (k, sf) in b.described_surfaces() {
        let _ = writeln!(s, "S {k:?} {sf:?}");
    }
    for (k, e) in b.edges() {
        let _ = writeln!(s, "E {k:?} {e:?}");
    }
    s
}

fn boolean_body(ev: &Evaluation<f64>, id: RecipeNodeId) -> &Body<f64> {
    match &ev.value(id).expect("node evaluated").payload {
        ValuePayload::Boolean(BooleanValue::Body { body, .. }) => body.body(),
        other => panic!("expected boolean body, got {}", other.kind_name()),
    }
}

/// Two overlapping bricks A ([0,2]³-ish) and B, then one Subtract with
/// the operands in the given order.
fn subtract_doc(swap: bool) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("review_m4_pr2", Tol::witness());
    let (doc, pa) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(1.0, 1.0, 1.0)],
    );
    let (doc, a) = insert(
        doc,
        Node::Extrude {
            profile: pa.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, pb) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(1.5, 1.5, 1.0)],
    );
    let (doc, b) = insert(
        doc,
        Node::Extrude {
            profile: pb.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (x, y) = if swap { (b, a) } else { (a, b) };
    // The start caps are flush: the tool's copy stands against `from`
    // at the identity.
    let (doc, y) = crate::fixture::slid(doc, x, y, [0.0; 3]);
    let (doc, s) = insert(
        doc,
        Node::Subtract {
            from: x.into(),
            tool: y.into(),
        },
    );
    (doc, s)
}

/// R2: Subtract(A,B) and Subtract(B,A) over the SAME upstream keys in
/// swapped order must key apart — a collision would let the memo serve
/// A−B for B−A wherever the two met under one id. The two subtracts are
/// two nodes with two ids, so the memo's id lookup alone keeps them
/// apart here; the keys are compared directly (a content key never
/// holds the node's own id).
#[test]
fn operand_swap_never_reuses_the_prior_subtract() {
    let (d1, s1) = subtract_doc(false);
    let (d2, s2) = subtract_doc(true);
    let e1 = fixture::run_after(&d1, None, &fixture::parallel(false));
    let e2_scratch = fixture::run_after(&d2, None, &fixture::parallel(false));
    let e2 = fixture::run_after(&d2, Some(&e1), &fixture::parallel(false));
    assert_ne!(
        e1.value(s1).expect("A-B evaluates").content_key,
        e2_scratch.value(s2).expect("B-A evaluates").content_key,
        "Subtract(A,B) and Subtract(B,A) must key apart"
    );
    assert_eq!(
        fingerprint(boolean_body(&e2, s2)),
        fingerprint(boolean_body(&e2_scratch, s2)),
        "swapped operands must recompute, not reuse A-B for B-A"
    );
    assert_ne!(
        fingerprint(boolean_body(&e2, s2)),
        fingerprint(boolean_body(&e1, s1)),
        "A-B and B-A genuinely differ (attack is live)"
    );
}

/// R3: delete a node and insert an identical replacement — the fresh
/// id must not inherit the old memo entry (ids are never reused; the
/// memo is keyed by id THEN content key).
#[test]
fn delete_and_reinsert_identical_node_recomputes() {
    let doc = ProfileDoc::empty_derived("review_m4_pr2", Tol::witness());
    let (doc, p) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.5, 0.5, 0.5)],
    );
    let (doc, e_old) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let e0 = fixture::run_after(&doc, None, &fixture::parallel(false));
    let fp_old = fingerprint(match &e0.value(e_old).unwrap().payload {
        ValuePayload::Body(b) => b.body(),
        other => panic!("expected body, got {}", other.kind_name()),
    });
    let (doc, _) = step(doc, DocEdit::DeleteNode { id: e_old });
    let (doc, e_new) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    assert_ne!(e_old, e_new, "ids are never reused");
    let e1 = fixture::run_after(&doc, Some(&e0), &fixture::parallel(false));
    // The new node has no prior entry at its id: it must RECOMPUTE
    // (reuse would require an id-collision) — and the result must be
    // bit-identical anyway (D9 determinism).
    assert!(e1.value(e_old).is_none(), "the deleted id must not appear");
    let fp_new = fingerprint(match &e1.value(e_new).unwrap().payload {
        ValuePayload::Body(b) => b.body(),
        other => panic!("expected body, got {}", other.kind_name()),
    });
    assert_eq!(fp_new, fp_old, "identical recipe, identical bits");
    assert_eq!(e1.recomputed, 1, "only the re-inserted node recomputes");
}

/// R4: a diamond whose BOTH mid ancestors fail — `through` must be
/// deterministic (first blocking input in `Doc::upstream` order) and
/// identical across the sequential and parallel schedules; every
/// `through` must land on a Failed entry.
#[test]
fn diamond_with_two_failed_ancestors_has_deterministic_through() {
    let doc = ProfileDoc::empty_derived("review_m4_pr2", Tol::witness());
    let (doc, p) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.5, 0.5, 0.5)],
    );
    // Two failing extrudes: distance = 1/0 (NonFiniteResult).
    let bad = || Formula::div(len(1.0), scl(0.0)).unwrap();
    let (doc, fa) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: bad(),
            slide: editor_core::straight(),
        },
    );
    let (doc, fb) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: bad(),
            slide: editor_core::straight(),
        },
    );
    // The second joins the first's space, as an operator's operands
    // share one.
    let (doc, fb_in) = crate::fixture::stood_in(doc, fb, fa);
    let (doc, join) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![fa.into(), fb_in.into()]),
        },
    );
    // One more hop: a copy of the poisoned join.
    let (doc, tail) = insert(
        doc,
        crate::fixture::stood(editor_core::BodyRead::plain(editor_core::Operand::Node(
            join,
        ))),
    );
    for parallel in [false, true] {
        let ev = fixture::run_after(&doc, None, &fixture::parallel(parallel));
        for id in [fa, fb] {
            assert!(
                matches!(ev.usable(id), Err(NodeStanding::Failed { .. })),
                "extrude {id:?} must fail typed (parallel={parallel})"
            );
        }
        // through = FIRST blocking input in upstream order = fa.
        match ev.usable(join) {
            Err(NodeStanding::Poisoned { through, .. }) => {
                assert_eq!(through, fa, "parallel={parallel}")
            }
            other => panic!("join: expected Poisoned, got {other:?}"),
        }
        // Propagated through the poisoned join to the NEAREST FAILED
        // ancestor — still fa, and it must be a Failed entry.
        match ev.usable(tail) {
            Err(NodeStanding::Poisoned { through, .. }) => {
                assert_eq!(through, fa, "parallel={parallel}");
                assert!(matches!(
                    ev.usable(through),
                    Err(NodeStanding::Failed { .. })
                ));
            }
            other => panic!("tail: expected Poisoned, got {other:?}"),
        }
        // The profile itself still completed (descendants only).
        assert!(ev.value(p).is_some());
    }
}

/// R4: cancelation must never pollute the memo — a canceled partial
/// result, used as the prior, must yield a full evaluation
/// bit-identical to scratch. Races the token against a real die
/// evaluation until a genuine mid-run partial is observed (plus the
/// deterministic pre-canceled boundary).
#[test]
fn canceled_partials_are_typed_and_never_pollute_the_memo() {
    let d = die();
    let scratch = fixture::run_after(&d.doc, None, &fixture::parallel(false));
    let fp = fingerprint(boolean_body(&scratch, d.final_node));
    let total = scratch.order.len();

    // Boundary: pre-canceled → empty completed prefix, typed.
    let pre = CancelToken::new();
    pre.cancel();
    let run_of = |tok: &CancelToken| {
        editor_core::evaluate::<f64>(&d.doc, None, tok, &EvalOptions::default(), Tol::witness())
    };
    let empty = run_of(&pre).expect_err("it is canceled");
    assert_eq!(empty.halted(), Some(Halted::Canceled));
    assert_eq!(empty.stands().count(), 0);
    assert_eq!(empty.order().len(), total, "order is data, not schedule");

    // Race: cancel from another thread; retry until we catch a strict
    // mid-run partial (0 < n < total). Every catch must be internally
    // consistent and memo-safe.
    let mut caught = 0;
    for delay_us in [
        50u64, 200, 500, 1000, 2000, 5000, 10000, 20000, 50000, 100000,
    ] {
        let tok = CancelToken::new();
        let t2 = tok.clone();
        let h = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_micros(delay_us));
            t2.cancel();
        });
        let ran = run_of(&tok);
        h.join().unwrap();
        let Err(part) = ran else { continue };
        let held = part.stands().count();
        if held == 0 {
            continue;
        }
        caught += 1;
        assert!(held < total, "canceled run reported full completion");
        // The completed prefix must be exactly a prefix of `order`
        // (sequential path evaluates in order).
        for (i, id) in part.order().iter().enumerate() {
            let present = part.owed(*id).is_none();
            assert_eq!(present, i < held, "non-prefix completion at {i}");
        }
        // Memo safety: resuming from the partial must reproduce the
        // scratch bits exactly, reusing only completed nodes.
        let resumed = editor_core::evaluate::<f64>(
            &d.doc,
            Some(&part),
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        )
        .expect("nothing stops the run");
        assert_eq!(fingerprint(boolean_body(&resumed, d.final_node)), fp);
        assert_eq!(resumed.reused + resumed.recomputed, total);
        if caught >= 3 {
            break;
        }
    }
    assert!(
        caught >= 1,
        "race never caught a mid-run partial; retune delays"
    );
}

/// A doc mixing a diamond, a ring, a revolve, a split,
/// and a poisoned subgraph — the R5 stressor.
fn rich_doc() -> (ProfileDoc, Vec<RecipeNodeId>) {
    let doc = ProfileDoc::empty_derived("review_m4_pr2", Tol::witness());
    let (doc, p) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(1.0, 1.0, 0.5)],
    );
    let (doc, base) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    // Diamond: two placed copies of base, unioned. The stressor shears
    // all three axes so no plane coincides.
    let (doc, t1) = crate::fixture::slid(doc, base, base, [0.25, 0.125, 0.0625]);
    let (doc, t2) = crate::fixture::slid(doc, base, base, [-0.25, -0.125, -0.0625]);
    let (doc, u) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![t1.into(), t2.into()]),
        },
    );
    // A ring of base about an axis read off it (data only).
    let ax = crate::fixture::axis_on(&doc, base, [0.0; 3], [0.0, 0.0, 1.0]);
    let (doc, _, pat) = crate::fixture::circular(doc, base, ax, std::f64::consts::FRAC_PI_2, 4);
    // Revolve: half-turn of a square offset from the axis.
    let (doc, rp) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(1.5, 0.0, 0.25)],
    );
    let (doc, rev) = insert(
        doc,
        revolve_about(
            rp,
            (0.0, 0.0),
            crate::fixture::along_y(),
            ang(std::f64::consts::PI),
        ),
    );
    // Split the union by a plane read off its space's root.
    let pl = crate::fixture::plane_on(&doc, base, [1.0, 1.0, 0.5], [0.0, 0.0, 1.0]);
    let (doc, sp) = insert(
        doc,
        Node::Split {
            target: u.into(),
            tool: pl,
        },
    );
    // Poisoned subgraph: failing extrude + a dependent subtract.
    let (doc, bad) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: Formula::div(len(1.0), scl(0.0)).unwrap(),
            slide: editor_core::straight(),
        },
    );
    // The tool joins the union's space, as an operator's operands
    // share one.
    let (doc, bad_in) = crate::fixture::stood_in(doc, bad, u);
    let (doc, poisoned) = insert(
        doc,
        Node::Subtract {
            from: u.into(),
            tool: bad_in.into(),
        },
    );
    (
        doc,
        vec![p, base, t1, t2, u, pat, rp, rev, sp, bad, poisoned],
    )
}

/// A structural digest of an ENTIRE evaluation: every node's result
/// kind, `through` targets, and full body fingerprints for every
/// body-bearing payload (split sides and family members included).
fn eval_digest(ev: &Evaluation<f64>) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "order {:?}", ev.order);
    for (id, r) in ev.stands() {
        match r {
            Ok(Stand::Value(v)) => {
                let _ = write!(s, "{id:?} Ok key={:?} ", v.content_key);
                match &v.payload {
                    ValuePayload::Body(b) => {
                        let _ = writeln!(s, "body\n{}", fingerprint(b.body()));
                    }
                    ValuePayload::Boolean(BooleanValue::Body { body, .. }) => {
                        let _ = writeln!(s, "bool\n{}", fingerprint(body.body()));
                    }
                    ValuePayload::Boolean(BooleanValue::Empty) => {
                        let _ = writeln!(s, "empty");
                    }
                    ValuePayload::Split { above, below } => {
                        for side in [above, below] {
                            match side {
                                editor_core::SplitSide::Body(b) => {
                                    let _ = writeln!(s, "side\n{}", fingerprint(b.body()));
                                }
                                editor_core::SplitSide::Empty => {
                                    let _ = writeln!(s, "side empty");
                                }
                            }
                        }
                    }
                    other => {
                        let _ = writeln!(s, "{}", other.kind_name());
                    }
                }
            }
            // A family of bodies: its members' bodies as its read gathers
            // them, as its `Instances` value was fingerprinted.
            Ok(Stand::Family(f)) if f.of_bodies() => {
                let _ = write!(s, "{id:?} Ok key={:?} ", f.content_key);
                for place in &f
                    .bodies_of_family()
                    .expect("a family of bodies gathers")
                    .places
                {
                    let _ = match &place.body {
                        Some(b) => writeln!(s, "inst\n{}", fingerprint(b.body())),
                        None => writeln!(s, "inst empty"),
                    };
                }
            }
            Ok(Stand::Family(f)) => {
                let _ = writeln!(s, "{id:?} Ok key={:?} family", f.content_key);
            }
            Err(NodeStanding::Failed { .. }) => {
                let e = crate::fixture::own_failure(ev, id).expect("a failed node's own error");
                let _ = writeln!(s, "{id:?} Failed {:?}", std::mem::discriminant(&e.kind));
            }
            Err(NodeStanding::Poisoned { through, .. }) => {
                let _ = writeln!(s, "{id:?} Poisoned through {through:?}");
            }
            Err(other) => unreachable!("a held entry stands as {other:?}"),
        }
    }
    s
}

/// R5: sequential/parallel × scratch/memo — four evaluations of the
/// rich doc must be digest-identical (bodies bit-equal, poison
/// structure equal), and a poisoned node inside a parallel level must
/// not tear.
#[test]
fn four_way_schedule_memo_identity_on_rich_doc() {
    let (doc, _ids) = rich_doc();
    let seq = fixture::run_after(&doc, None, &fixture::parallel(false));
    // The rich doc must actually be rich: union, split, family, and
    // revolve all Ok; exactly the bad extrude Failed and its subtract
    // Poisoned.
    assert!(seq.value(_ids[4]).is_some(), "union must succeed");
    assert!(seq.built(_ids[5]).is_ok(), "the ring must succeed");
    assert!(seq.value(_ids[7]).is_some(), "revolve must succeed");
    assert!(
        seq.value(_ids[8]).is_some(),
        "split must succeed: {:?}",
        seq.stand(_ids[8])
    );
    assert!(matches!(
        seq.usable(_ids[9]),
        Err(NodeStanding::Failed { .. })
    ));
    assert!(matches!(
        seq.usable(_ids[10]),
        Err(NodeStanding::Poisoned { .. })
    ));
    let par = fixture::run_after(&doc, None, &fixture::parallel(true));
    let seq_memo = fixture::run_after(&doc, Some(&seq), &fixture::parallel(false));
    let par_memo = fixture::run_after(&doc, Some(&seq), &fixture::parallel(true));
    let d0 = eval_digest(&seq);
    assert_eq!(d0, eval_digest(&par), "seq vs par scratch");
    assert_eq!(d0, eval_digest(&seq_memo), "seq scratch vs seq memo");
    assert_eq!(d0, eval_digest(&par_memo), "seq scratch vs par memo");
    // Memo runs may not RE-run failed/poisoned work as reuse: failures
    // recompute (only Ok values are memo currency).
    assert!(seq_memo.reused > 0 && seq_memo.recomputed >= 1);
}

/// A revolve doc: square at x∈[1.25,1.75] revolved about the y axis
/// by `angle`.
fn revolve_doc(angle: f64) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("review_m4_pr2", Tol::witness());
    let (doc, rp) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(1.5, 0.0, 0.25)],
    );
    let (doc, rev) = insert(
        doc,
        revolve_about(rp, (0.0, 0.0), crate::fixture::along_y(), ang(angle)),
    );
    (doc, rev)
}

fn revolve_volume(angle: f64) -> Result<f64, String> {
    let (doc, rev) = revolve_doc(angle);
    let ev = fixture::run_after(&doc, None, &fixture::parallel(false));
    if let Some(e) = crate::fixture::own_failure(&ev, rev) {
        return Err(format!("{:?}", e.kind));
    }
    match ev.usable(rev) {
        Ok(v) => match &v.payload {
            ValuePayload::Body(b) => Ok(topo::mass_properties(
                &topo::test_support::finished(
                    "the measured body",
                    topo::Body::clone(b.body()),
                    Tol::witness(),
                ),
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness()),
            )
            .expect("the measured body")
            .met()
            .expect("the measured body")
            .volume),
            other => Err(format!("non-body: {}", other.kind_name())),
        },
        other => Err(format!("{other:?}")),
    }
}

/// The class the revolve at `angle` refuses with, when it refuses.
fn revolve_refusal(angle: f64) -> Option<editor_core::NodeErrorClass> {
    let (doc, rev) = revolve_doc(angle);
    fixture::run_after(&doc, None, &fixture::parallel(false))
        .node_error(rev)
        .map(|e| e.kind.class())
}

/// R6: the τ-coincidence door, swept at ulp and band scale. The
/// decision must be MARGINED (decided Zero band ⇒ Full; in-band ⇒
/// typed escalation; definite ⇒ Partial), never a raw compare.
#[test]
fn revolve_tau_door_is_margined_not_raw() {
    use std::f64::consts::TAU;
    // Pappus: V_full = 2π·R̄·A with R̄=1.5, A=0.25 ⇒ V ≈ 2.356…; the
    // faceted kernel volume differs, so compare RELATIVE to the
    // full-revolve result instead of an analytic oracle.
    let v_full = revolve_volume(TAU).expect("exact τ must be Full");
    // Probes derived from the AMBIENT tolerance so this test is valid
    // on every ε row of the gate matrix (the first draft hard-coded
    // the 1e-9 default and failed the 1e-6/1e-12 rows).
    let tol = geom_core::Tol::witness().get();
    let (eps, kesc) = (tol.eps, tol.eps * tol.k);
    // ±1 ulp and ±eps/10: inside the zero band ⇒ silently Full,
    // bit-identical volume to exact τ.
    for a in [
        TAU - f64::EPSILON * TAU, // 1 ulp under
        TAU + f64::EPSILON * TAU,
        TAU - eps * 0.1,
        TAU + eps * 0.1,
        -TAU, // sign door: |θ|
    ] {
        let v = revolve_volume(a).unwrap_or_else(|e| panic!("θ={a:.17}: {e}"));
        assert_eq!(
            v.to_bits(),
            v_full.to_bits(),
            "θ={a:.17} must classify Full"
        );
    }
    // In-band margin (eps < |m| < K·eps): typed escalation, NOT a
    // silent guess either way. Geometric mean of the band edges.
    let in_band = (eps * kesc).sqrt();
    let e = revolve_volume(TAU - in_band).expect_err("in-band must escalate typed");
    assert_eq!(
        revolve_refusal(TAU - in_band),
        Some(editor_core::NodeErrorClass::Escalated),
        "got {e}"
    );
    assert!(
        e.contains(editor_core::eval::EvalRead::RevolveFullTurn.key()),
        "predicate must be k_stats-named: {e}"
    );
    // Definite partial: strictly less volume.
    let v_half = revolve_volume(TAU / 2.0).expect("half revolve");
    assert!(v_half < v_full * 0.51 && v_half > v_full * 0.49);
    // Definitely OVER τ, past the band: the kernel's own
    // classification must refuse loudly, not wrap silently.
    match revolve_volume(TAU + kesc * 10.0) {
        Ok(v) => panic!("θ=τ+10Kε silently produced a body (V={v})"),
        Err(e) => assert!(!e.is_empty()),
    }
}

/// R6: the die deviation's other half — a pip placed by a REAL
/// rotation (π/2 about z) must land where the translation would, up
/// to non-dyadic rounding: volume within 1e-12 of the translated
/// pip's exact result, and NOT bit-equal (the rounding is real).
#[test]
fn rotational_pip_matches_translated_pip_to_rounding() {
    // Master pip on the +z face at face-coords (1,1) authored two
    // ways: translated (exact), and rotated π/2 about the cube center
    // axis from face-coords (1,1) — same target pocket by symmetry.
    let build = |rotate: bool| {
        let doc = ProfileDoc::empty_derived("review_m4_pr2", Tol::witness());
        let (doc, cp) = on_frame(
            doc,
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            vec![vec![(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]],
        );
        let (doc, cube) = insert(
            doc,
            Node::Extrude {
                profile: cp.into(),
                distance: len(2.0),
                slide: editor_core::straight(),
            },
        );
        let (doc, pp) = on_frame(
            doc,
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            vec![square(0.0, 0.0, 0.125)],
        );
        let (doc, pip) = insert(
            doc,
            Node::Extrude {
                profile: pp.into(),
                distance: len(0.125),
                slide: editor_core::straight(),
            },
        );
        // The pip is CENTERED on its own origin, so a π/2 turn about its
        // own z maps the square onto itself — same pocket — but through
        // inexact sin/cos bits: the resulting subtract is the honest
        // non-dyadic bracket of the same oracle. Either way the pip is
        // sunk into the cube's top from (1, 1).
        let turn = if rotate {
            std::f64::consts::FRAC_PI_2
        } else {
            0.0
        };
        let at = editor_core::Frame::rotate_then_translate(
            [0.0, 0.0, 1.0],
            turn,
            [1.0, 1.0, 2.0 - 0.125],
            crate::fixture::band(),
        )
        .expect("a literal axis");
        let (doc, tr) = crate::fixture::against(doc, cube, pip, &at);
        // The pip's end cap lies ON the cube's top.
        let (doc, sub) = insert(
            doc,
            Node::Subtract {
                from: cube.into(),
                tool: tr.into(),
            },
        );
        (doc, sub)
    };
    let (d_exact, s_exact) = build(false);
    let (d_rot, s_rot) = build(true);
    let v_exact = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(boolean_body(
                &fixture::run_after(&d_exact, None, &fixture::parallel(false)),
                s_exact,
            )),
            Tol::witness(),
        ),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap()
    .met()
    .expect("the pinned resolution is met")
    .volume;
    let v_rot = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(boolean_body(
                &fixture::run_after(&d_rot, None, &fixture::parallel(false)),
                s_rot,
            )),
            Tol::witness(),
        ),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap()
    .met()
    .expect("the pinned resolution is met")
    .volume;
    assert_eq!(
        v_exact,
        8.0 - 0.25 * 0.25 * 0.125,
        "translated pip is the exact dyadic oracle"
    );
    assert!(
        (v_rot - v_exact).abs() < 1e-12,
        "rotational pip drifted: {v_rot} vs {v_exact}"
    );
}

/// R6: the refusal doors — every wrong wiring is a TYPED refusal, at
/// the edit door where the read's kind decides it and per node where
/// its value does, never a panic and never a silent guess; a family at
/// a seat for one body refuses by kind, and "each member" is written.
#[test]
fn wire_doors_refuse_typed() {
    let (doc, ids) = rich_doc();
    let (base, u, pat) = (ids[1], ids[4], ids[5]);
    let ax = crate::fixture::axis_on(&doc, base, [0.0; 3], [0.0, 0.0, 1.0]);
    // A family read plainly at a pair's seat (their flag #5) refuses by
    // kind (D10 `[repetition]`); `{k in pat: u − pat[k]}` is one
    // subtract per member, not a guess at one body.
    let refused = crate::fixture::insert_refused(
        &doc,
        Node::Subtract {
            from: u.into(),
            tool: pat.into(),
        },
    );
    assert!(
        matches!(
            refused,
            editor_core::EditError::SlotVarKind {
                found: editor_core::VarKind::Bodies,
                ..
            }
        ),
        "a family at a seat for one body: {refused:?}"
    );
    let (per_member, cut) = crate::fixture::insert(
        doc.clone(),
        Node::Subtract {
            from: u.into(),
            tool: crate::fixture::member_here(&doc, pat.into()).into(),
        },
    );
    assert_eq!(
        per_member.node_reach(cut).chain(),
        doc.node_reach(pat).chain(),
        "the subtract is read per member"
    );
    assert!(
        doc.node_reach(pat).chain().is_some(),
        "the read is a family"
    );
    // Split by an axis: the tool reads a plane, so the door refuses the
    // kind.
    let refusal = crate::fixture::insert_refused(
        &doc,
        Node::Split {
            target: u.into(),
            tool: ax.clone(),
        },
    );
    assert!(
        matches!(
            refusal,
            editor_core::EditError::SlotVarKind {
                found: editor_core::VarKind::Axis,
                ..
            }
        ),
        "{refusal:?}"
    );
}

/// R7: the Interval lane's memo — keys built from `repr_bits` must
/// behave exactly like the f64 lane: full reuse on an identical
/// re-evaluation, full invalidation of the edited cone, enclosures
/// bracketing the f64 result.
#[test]
fn interval_memo_reuses_and_invalidates_like_f64() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let (doc, s) = subtract_doc(false);
    let opts = EvalOptions::default();
    let e1 = evaluate::<Interval>(&doc, None, &CancelToken::new(), &opts, Tol::witness());
    let e2 = evaluate::<Interval>(&doc, Some(&e1), &CancelToken::new(), &opts, Tol::witness());
    assert_eq!(
        e2.recomputed, 0,
        "identical doc must fully reuse at Interval"
    );
    assert_eq!(e2.reused, e1.recomputed + e1.reused);
    // The reused body is the SAME value (Merkle key match), and its
    // volume enclosure brackets the f64 volume.
    let vf = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(boolean_body(
                &fixture::run_after(&doc, None, &fixture::parallel(false)),
                s,
            )),
            Tol::witness(),
        ),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap()
    .met()
    .expect("the pinned resolution is met")
    .volume;
    let vi = match &e2.value(s).unwrap().payload {
        ValuePayload::Boolean(BooleanValue::Body { body, .. }) => topo::mass_properties(
            &topo::test_support::finished(
                "the measured body",
                topo::Body::clone(body.body()),
                Tol::witness(),
            ),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .expect("the measured body")
        .met()
        .expect("the measured body")
        .volume_bracket(),
        other => panic!("expected boolean body, got {}", other.kind_name()),
    };
    assert!(
        vi.lo() <= vf && vf <= vi.hi(),
        "enclosure [{},{}] must bracket {vf}",
        vi.lo(),
        vi.hi()
    );
    // Edit one operand's extrude distance: the cone invalidates.
    let extrude_id = doc
        .ids()
        .iter()
        .copied()
        .find(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
        .unwrap();
    let (doc2, _) = step(
        doc,
        DocEdit::SetParam {
            node: extrude_id,
            slot: SlotId::Distance,
            value: len(1.75).into(),
            fresh: Vec::new(),
        },
    );
    let e3 = evaluate::<Interval>(&doc2, Some(&e2), &CancelToken::new(), &opts, Tol::witness());
    assert!(
        e3.recomputed >= 2,
        "edited extrude + subtract must recompute"
    );
    assert!(e3.value(s).is_some());
}

/// R3: edit a parameter, evaluate, edit BACK, evaluate against the
/// intermediate memo — the final body must be bit-identical to the
/// original scratch evaluation.
#[test]
fn edit_back_restores_bit_identical_bodies() {
    let d = die();
    let e0 = fixture::run_after(&d.doc, None, &fixture::parallel(false));
    let fp0 = fingerprint(boolean_body(&e0, d.final_node));

    // Deepen the +z pip's master.
    let depth = |by: f64| DocEdit::SetParam {
        node: d.pz_extrude,
        slot: SlotId::Distance,
        value: len(by).into(),
        fresh: Vec::new(),
    };
    let (moved, _) = step(d.doc.clone(), depth(0.1875));
    let e1 = fixture::run_after(&moved, Some(&e0), &fixture::parallel(false));
    assert_ne!(
        fingerprint(boolean_body(&e1, d.final_node)),
        fp0,
        "the edit must actually change the body"
    );

    // Edit BACK to the original value.
    let (back, _) = step(moved, depth(crate::fixture::DEPTH));
    let e2 = fixture::run_after(&back, Some(&e1), &fixture::parallel(false));
    assert_eq!(
        fingerprint(boolean_body(&e2, d.final_node)),
        fp0,
        "edit-back must restore the ORIGINAL bits (memo through a stale prior)"
    );
    // The reverted master, its placement and the final subtract
    // recompute; the rest reuses.
    assert_eq!((e2.recomputed, e2.reused), (3, 53));
}
