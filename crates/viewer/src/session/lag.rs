//! **What the offer of one mate for two refused costs beside the tour's
//! composed die, and what each cure would cost instead**: a measurement on
//! the clock, by hand, in a release build. It asserts nothing about time.
//! Kept at one commit as the record of
//! `work/ux/a-placement-trial-re-assembles-the-product-on-the-window-thread.md`,
//! and taken out in the next.
//!
//! The scene: the corpus die, and two tubes placed into the world beside it
//! (x = 0.1 and 0.15 m), the right one's copy mated to the left by an axis
//! mate (landed) and then a plane mate between their ends (refused as
//! overconstrained). Each line prints: the refusal; the offer
//! (`DocSession::way_out`) as it is, and judged by the placement's own reads
//! alone; the press after the offer; a pair that lands judged cold (the door's
//! whole trial over the kept results) and its press; the scratch document run
//! from nothing, by the placement's reads, by every copy's reads; `savable`
//! and one proposal; and the landing run (`pump`) after an offer, after a cold
//! door, and after a press that no trial preceded. The first run also traces
//! the whole trial node by node.
//!
//! `cargo test -j 2 --release -p viewer --lib session::lag -- --ignored --nocapture --test-threads 1`
//! (`LAG_RUNS` runs, 3 by default; `LAG_NO_DIE` drops the die).
#![allow(clippy::expect_used, clippy::panic, clippy::print_stderr)]

use std::time::Instant;

use super::{DocSession, SessionOp};
use crate::placement::{MatePick, PlacementEditor};
use crate::session::{EdgeSelection, FaceSelection};
use crate::test_support::{MATING_HEIGHT, inserted, len, placed, tube_section};
use pncad::document::{Doc, Node, ProfileProgram, RecipeNodeId, VarKind};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};

const DIE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../editor-core/tests/corpus/tour/die_composed_tour.pncad"
);
const AT: [f64; 2] = [0.1, 0.15];

fn die(tol: Tol) -> Doc<ProfileProgram> {
    let text = std::fs::read_to_string(DIE).expect("die");
    let text = editor_core::test_support::restamped_at(&text, tol);
    pncad::document::load(&text, tol).expect("loads")
}

struct Scene {
    session: DocSession,
    tool: PlacementEditor,
    copies: [RecipeNodeId; 2],
    refusal_ms: f64,
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}

thread_local! { static PUMP: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) }; }

fn offered(session: &mut DocSession, tool: &mut PlacementEditor) -> (bool, f64, f64) {
    let t = Instant::now();
    let op = {
        let s = &*session;
        tool.offer_proposed(|tool| s.placement_proposal(tool), |op| s.bundle_door(op))
    };
    let door = ms(t);
    let Some(op) = op else {
        return (false, door, 0.0);
    };
    let t = Instant::now();
    let outcome = session.perform(op);
    let press = ms(t);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let t = Instant::now();
    session.pump();
    PUMP.with(|p| p.set(ms(t)));
    let _ = tool.landed(session.committed_doc());
    (true, door, press)
}

fn scene(tol: Tol, with_die: bool) -> Scene {
    let mut doc = if with_die {
        die(tol)
    } else {
        Doc::empty_derived("two", tol)
    };
    let mut bodies = [RecipeNodeId::WORLD; 2];
    let mut copies = [RecipeNodeId::WORLD; 2];
    for i in 0..2 {
        let (with, profile) = inserted(&doc, tube_section([AT[i], 0.0]), tol);
        let (with, body) = inserted(
            &with,
            Node::Extrude {
                profile: profile.into(),
                distance: len(MATING_HEIGHT[i]),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let (with, copy) = placed(&with, body, tol);
        doc = with;
        bodies[i] = body;
        copies[i] = copy;
    }
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let rim = |session: &DocSession, at: usize| -> MatePick {
        let (_, ev) = session.landed_pair().expect("landed");
        let name = pncad::select::all_edges(ev, bodies[at])
            .into_iter()
            .find(|name| {
                pncad::select::edge_carrier_kind(ev, bodies[at], name)
                    .is_ok_and(|kind| kind == pncad::select::CurveKind::Circle)
            })
            .expect("a rim");
        EdgeSelection {
            name,
            node: copies[at],
            body: 0,
        }
        .into()
    };
    let end = |at: usize, end| -> MatePick {
        FaceSelection {
            name: StableName {
                kind: EntityKind::Face,
                node: bodies[at],
                path: vec![RoleSeg::Cap(end)],
            },
            node: copies[at],
            body: 0,
        }
        .into()
    };
    let mut tool = PlacementEditor::edit(session.committed_doc(), copies[1]).expect("placement");
    let mate = |session: &DocSession, tool: &mut PlacementEditor, kind, picks: [MatePick; 2]| {
        tool.add_mate(kind);
        for pick in picks {
            assert!(tool.pick(session.committed_doc(), pick).is_none());
        }
    };
    let rims = [rim(&session, 1), rim(&session, 0)];
    mate(&session, &mut tool, VarKind::Axis, rims);
    let (landed, _, _) = offered(&mut session, &mut tool);
    assert!(landed, "axis lands: {:?}", tool.pending());
    mate(
        &session,
        &mut tool,
        VarKind::Plane,
        [end(1, CapEnd::Start), end(0, CapEnd::End)],
    );
    let (landed, refusal_ms, _) = offered(&mut session, &mut tool);
    assert!(!landed, "plane refused");
    Scene {
        session,
        tool,
        copies,
        refusal_ms,
    }
}

#[test]
#[ignore = "measurement"]
fn lag() {
    let tol = Tol::witness();
    let with_die = std::env::var("LAG_NO_DIE").is_err();
    let runs: usize = std::env::var("LAG_RUNS")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(3);
    for run in 0..runs {
        // The offer, then its press with the memo.
        let mut s = scene(tol, with_die);
        let t = Instant::now();
        let way = s.session.way_out(&s.tool);
        let way_kept = way.clone();
        let offer = ms(t);
        let one = way.one.clone().expect("offered");
        let mut tool = s.tool.clone();
        one.put(s.session.committed_doc(), &mut tool);
        let (landed, door_after_offer, press_after_offer) = offered(&mut s.session, &mut tool);
        assert!(landed);
        let pump_after_offer = PUMP.with(std::cell::Cell::get);

        // A pair that lands, judged cold (no offer before it).
        let mut c = scene(tol, with_die);
        let narrow_find = |session: &DocSession, tool: &PlacementEditor| {
            let (doc, ev) = session.landed_pair().expect("landed");
            crate::one_mate::WayOut::find(doc, ev, tol, tool, |op| {
                let SessionOp::SetBundle { placement, target, constraints, .. } = op else {
                    return None;
                };
                let mut rec = pncad::document::Recording::start(doc, tol);
                super::bundle_run(&mut rec, *placement, target, constraints.clone()).ok()?;
                let scratch = rec.doc().clone();
                super::savable(&scratch, tol).ok()?;
                let ev = session.read_run(&scratch, session.landed_evaluation(), &[*placement]).ok()?;
                let kept = session.kept.trying();
                let stood = DocSession::standing_at(&scratch, *placement, ev, &kept).ok()?;
                Some(stood.copies.get(placement)?.1)
            })
        };
        let t = Instant::now();
        let way_n = narrow_find(&c.session, &c.tool);
        let offer_narrow = ms(t);
        assert_eq!(way_n, way_kept, "the narrow offer's answer is the whole one's");
        let one = way_n.one.expect("offered");
        let mut tool = c.tool.clone();
        one.put(c.session.committed_doc(), &mut tool);
        let proposal = {
            let (doc, ev) = c.session.landed_pair().expect("landed");
            tool.proposal(doc, ev, tol).expect("bundle")
        };
        let SessionOp::SetBundle {
            placement,
            target,
            constraints,
            ..
        } = proposal.op()
        else {
            panic!()
        };
        let doc = c.session.committed_doc().clone();
        let mut rec = pncad::document::Recording::start(&doc, tol);
        super::bundle_run(&mut rec, placement, &target, constraints).expect("runs");
        let scratch = rec.doc().clone();
        let prior = c.session.landed_evaluation().expect("landed");
        let t = Instant::now();
        let narrow = c.session.read_run(&scratch, Some(prior), &[placement]);
        let narrow_ms = ms(t);
        let narrow = narrow.expect("narrow");
        let pose_n = pncad::document::SolvedPoses::of(&scratch, &narrow).relative(placement);
        let t = Instant::now();
        let every = c.session.read_run(&scratch, Some(prior), &scratch.placements());
        let every_ms = ms(t);
        assert!(every.is_ok());
        let t = Instant::now();
        let _ = super::savable(&scratch, tol);
        let savable_ms = ms(t);
        let t = Instant::now();
        let _ = {
            let (doc, ev) = c.session.landed_pair().expect("landed");
            c.tool.proposal(doc, ev, tol)
        };
        let proposal_ms = ms(t);
        // The cold door: the whole run over the kept results.
        let (landed, door_cold, press_cold) = offered(&mut c.session, &mut tool);
        assert!(landed);
        let pump_cold = PUMP.with(std::cell::Cell::get);
        // A landing whose trial ran nothing past the copies: the run of the
        // pressed document from the landed one, with no trial before it.
        let mut e = scene(tol, with_die);
        let mut tool_e = e.tool.clone();
        one.put(e.session.committed_doc(), &mut tool_e);
        let op = {
            let (doc, ev) = e.session.landed_pair().expect("landed");
            tool_e.proposal(doc, ev, tol).expect("bundle").op()
        };
        let SessionOp::SetBundle { placement: pl, base, target: tg, constraints: cs } = op else { panic!() };
        let t = Instant::now();
        let outcome = e.session.set_bundle(pl, &base, tg, cs);
        let press_bare = ms(t);
        assert!(outcome.refusal.is_none());
        let t = Instant::now();
        e.session.pump();
        let pump_bare = ms(t);
        let (doc2, ev2) = c.session.landed_pair().expect("landed");
        let pose_w = pncad::document::SolvedPoses::of(doc2, ev2).relative(placement);
        assert!(pose_n.expect("n").bit_eq(&pose_w.expect("w")), "same pose");
        let t = Instant::now();
        let fresh = editor_core::eval::evaluate::<f64>(
            &scratch,
            None,
            &pncad::document::CancelToken::new(),
            &c.session.eval_options(),
            tol,
        );
        let fresh_ms = ms(t);
        assert!(fresh.is_ok());

        // What the whole run over the kept results spends, node by node.
        if run == 0 {
            let d = scene(tol, with_die);
            let doc = d.session.committed_doc().clone();
            let mut rec = pncad::document::Recording::start(&doc, tol);
            let SessionOp::SetBundle { placement, target, constraints, .. } = proposal.op() else {
                panic!()
            };
            super::bundle_run(&mut rec, placement, &target, constraints).expect("runs");
            let scratch = rec.doc().clone();
            let log = std::sync::Mutex::new(Vec::<(Instant, Vec<RecipeNodeId>, usize, usize)>::new());
            let order = scratch.ids().to_vec();
            let told = |u: &pncad::document::Underway<f64>| {
                let settled = order.iter().copied().filter(|&id| u.owed(id).is_none()).collect();
                log.lock().expect("log").push((Instant::now(), settled, u.recomputed(), u.reused()));
            };
            let watch = pncad::document::RunWatch::telling(&told);
            let kept = d.session.kept.trying();
            let t0 = Instant::now();
            let ran = pncad::document::evaluate_kept(
                &scratch,
                (&kept, pncad::document::RunOf::Trial),
                &pncad::document::CancelToken::new(),
                &d.session.eval_options(),
                &watch,
                tol,
            );
            let total = ms(t0);
            drop(watch);
            assert!(ran.is_ok());
            let log = log.into_inner().expect("log");
            let (_, _, re, us) = log.last().expect("steps");
            eprintln!("traced whole-kept {total:.1} ms, recomputed {re} reused {us}");
            let mut seen = std::collections::BTreeSet::new();
            let mut last = t0;
            for (at, settled, _, _) in &log {
                let new: Vec<_> = settled.iter().filter(|id| seen.insert(**id)).copied().collect();
                if !new.is_empty() {
                    let took = (*at - last).as_secs_f64() * 1e3;
                    if took > 2.0 {
                        let kinds: Vec<String> = new.iter().map(|id| {
                            let k = format!("{:?}", scratch.node(*id).expect("node"));
                            format!("{id:?}:{}", &k[..k.len().min(40)])
                        }).collect();
                        eprintln!("  +{took:.1} ms settles {kinds:?}");
                    }
                    last = *at;
                }
            }
            eprintln!("  tail {:.1} ms", (Instant::now() - last).as_secs_f64() * 1e3);
        }
        eprintln!(
            "run {run}: refusal {:.1} | offer {offer:.1} narrow-offer {offer_narrow:.1} | after offer: door {door_after_offer:.1} press {press_after_offer:.1} | cold: door {door_cold:.1} press {press_cold:.1} | scratch: from-nothing {fresh_ms:.1} narrow {narrow_ms:.1} every-copy {every_ms:.1} savable {savable_ms:.1} proposal {proposal_ms:.1} | landing run: after offer {pump_after_offer:.1} after cold door {pump_cold:.1} bare press {press_bare:.1} + run {pump_bare:.1} | nodes {} placements {}",
            s.refusal_ms,
            scratch.ids().len(),
            scratch.placements().len(),
        );
        let _ = c.copies;
    }
}
