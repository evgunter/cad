//! **Threads by their size, one call each** (`pncad::thread`): a shank
//! threaded at either end and a hole threaded from either face, as M6,
//! and then as M8 by one edit of the size.
//!
//! It prints how long each build and each edit take, and each volume
//! beside the exact one: a threaded body's cut square to its axis has one
//! area at every height.
//!
//! Run: `cargo run --release -p pncad --example thread_by_size -- 3`

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;
use std::time::Instant;

use pncad::document::{
    BooleanValue, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, LoopProgram,
    Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, ThreadName, ThreadSize, ThreadTable,
    ValuePayload, VarDecl, VarName, evaluate, parse_formula,
};
use pncad::geom_core::Tol;
use pncad::prelude::StableName;
use pncad::select::{CapEnd, EntityKind, PieceRole, ProfileEdgeRef, RegionRef, RoleSeg};
use pncad::thread::{DEPTH, Thread, Threaded, Threading, thread};

const FIT: f64 = 0.05;

fn edit(doc: &ProfileDoc, edit: &DocEdit<ProfileProgram>) -> (ProfileDoc, Option<RecipeNodeId>) {
    let applied = doc.apply(edit, Tol::witness());
    let applied = applied.unwrap_or_else(|e| panic!("the edit applies: {e}"));
    (applied.doc, applied.record.minted)
}

fn declare(doc: &ProfileDoc, name: &'static str, def: VarDecl) -> ProfileDoc {
    let name = VarName::from_static(name);
    edit(doc, &DocEdit::DeclareVar { name, def }).0
}

fn size(name: &str) -> VarDecl {
    let name = ThreadName::new(name).expect("a name");
    VarDecl::size(VarName::from_static("threads"), ThreadSize::Row(name))
}

fn f(text: &str) -> Formula {
    parse_formula(text, &std::collections::BTreeMap::new())
        .unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn insert(doc: &ProfileDoc, node: pncad::pattern::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let (node, fresh) = (Box::new(node), Vec::new());
    let (doc, minted) = edit(doc, &DocEdit::InsertNode { node, fresh });
    (doc, minted.expect("minted"))
}

/// A bar twice the size across in a shank, or a square plate with a hole
/// drilled between the thread's two diameters, and the thread cut in it
/// from `cap`.
fn threaded(of: Threading, cap: CapEnd, length: f64) -> Threaded {
    let doc = ProfileDoc::empty_derived("thread-by-size", Tol::witness());
    let table = VarDecl::Threads(ThreadTable::iso_metric_coarse());
    let doc = declare(&declare(&doc, "threads", table), "screw", size("M6"));
    let zero = || Formula::zero(Dimension::Length);
    let circle = |radius| LoopProgram::Circle {
        centre: [zero(), zero()],
        radius: f(radius),
    };
    let (loops, tall) = match of {
        Threading::Shank => (vec![circle("screw.diameter / 2")], 2.0 * length),
        Threading::Hole => {
            let (a, b) = ("-screw.diameter", "screw.diameter");
            let at = |x: &str, y: &str| [f(x), f(y)];
            use pncad::document::{ProgramStep as S, ProgramTarget as T};
            let square = vec![
                S::Start(at(a, a)),
                S::LineTo(T::Point(at(b, a))),
                S::LineTo(T::Point(at(b, b))),
                S::LineTo(T::Point(at(a, b))),
                S::LineTo(T::Start),
            ];
            let hole = circle("(screw.diameter - screw.pitch) / 2");
            (vec![LoopProgram::Chain(square), hole], length)
        }
    };
    let at = loops.len() - 1;
    let (doc, profile) = insert(
        &doc,
        Node::Profile(ProfileProgram {
            loops: loops.into_iter().map(Into::into).collect(),
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, solid) = insert(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: f(&format!("{tall} mm")),
            slide: pncad::document::straight(),
        },
    );
    let Some(Node::Profile(drawn)) = doc.node(profile) else {
        panic!("a profile")
    };
    let piece = ProfileEdgeRef::Piece {
        step: drawn.ids[at][0],
        role: PieceRole::Piece(0),
        member: Vec::new(),
    };
    let region = RegionRef::Drawn {
        step: drawn.ids[0][0],
        member: Vec::new(),
    };
    let name = |kind, seg| StableName {
        kind,
        node: solid,
        path: vec![seg],
    };
    let long = match of {
        Threading::Shank => length,
        Threading::Hole => length + 1.0,
    };
    let cut = Thread {
        body: Operand::from(solid),
        of,
        end: name(EntityKind::Face, RoleSeg::Cap(cap, region)),
        rim: name(EntityKind::Edge, RoleSeg::RimEdge(cap, piece.into())),
        size: VarName::from_static("screw").into(),
        length: f(&format!("{long} mm")),
        fit: f(&format!("{FIT} mm")),
    };
    thread(&doc, &cut, Tol::witness()).unwrap_or_else(|e| panic!("the thread is written: {e}"))
}

/// The area of a thread cut square to its axis, `crest` its outer radius,
/// together with a bar of radius `core` about the same axis: `core` stands
/// in for whatever of the thread is nearer the axis.
fn area(crest: f64, pitch: f64, core: f64) -> f64 {
    let root = crest - DEPTH * pitch;
    let least = root.max(core);
    let flank = 0.625 * (crest - least) / (crest - root);
    let mean = (crest * crest + crest * least + least * least) / 3.0;
    PI * (crest * crest / 8.0 + mean * flank + least * least * (0.875 - flank))
}

/// Builds `doc` over `prior`'s results and says what came of it, `want` in
/// cubic millimetres.
fn report(
    what: &str,
    doc: &ProfileDoc,
    cut: &Threaded,
    prior: Option<&Evaluation<f64>>,
    want: f64,
) -> Evaluation<f64> {
    let tol = Tol::witness();
    let prior = prior.map(|ev| ev as &dyn pncad::document::PriorRun<f64>);
    let from = Instant::now();
    let ev = evaluate(
        doc,
        prior,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let ev = ev.unwrap_or_else(|_| panic!("nothing stops it"));
    let took = from.elapsed().as_secs_f64();
    let Some(value) = ev.value(cut.body) else {
        println!("{what}: refused after {took:.2} s");
        for failed in doc.ids().iter().filter_map(|&id| ev.node_error(id)) {
            println!("    {failed}");
        }
        return ev;
    };
    let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &value.payload else {
        panic!("a cut body")
    };
    let fine = pncad::topo::Settle::Resolution(pncad::quantity::Length::from_meters(1.0e-6))
        .within(pncad::topo::Budget::readings(65_536.0));
    let props =
        pncad::topo::mass_properties(&*body.holding().finished(tol).expect("finished"), tol, fine)
            .expect("props");
    let volume = props.met().expect("met").volume * 1.0e9;
    println!("{what}: {took:.2} s, {volume:.6} mm3 for {want:.6}");
    for check in cut.checks {
        println!("    {:?}", ev.value(check).map(|v| &v.payload));
    }
    ev
}

fn main() {
    let length: f64 = std::env::args()
        .nth(1)
        .map_or(3.0, |a| a.parse().expect("a length in mm"));
    let shank = |d: f64, p: f64| (PI * d * d / 4.0 + area((d - FIT) / 2.0, p, 0.0)) * length;
    let hole = |d: f64, p: f64| (4.0 * d * d - area((d + FIT) / 2.0, p, (d - p) / 2.0)) * length;
    for (of, want) in [
        (Threading::Shank, &shank as &dyn Fn(f64, f64) -> f64),
        (Threading::Hole, &hole),
    ] {
        for cap in [CapEnd::End, CapEnd::Start] {
            let cut = threaded(of, cap, length);
            let doc = &cut.recorded.doc;
            let what = format!("{of:?} from its {cap:?}");
            let ev = report(&format!("{what}, M6"), doc, &cut, None, want(6.0, 1.0));
            let var = doc.var_named("screw").expect("the size").into();
            let (def, fresh) = (size("M8"), Vec::new());
            let (doc, _) = edit(doc, &DocEdit::DefineVar { var, def, fresh });
            let what = format!("{what}, made M8");
            report(&what, &doc, &cut, Some(&ev), want(8.0, 1.25));
        }
    }
}
