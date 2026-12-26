//! Review probes of a step's point argument as one read of a `Point2`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, insert, len, len2, step};
use editor_core::{
    AuthoredNode, Dimension, DocEdit, EvalOptions, Formula, FreeVar, LoopProgram, Node, Operand,
    OperandSlot, PointArg, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId,
    SlotId, SlotValue, VarDecl, VarId, VarName, load, save,
};
use geom_core::Tol;
use std::collections::BTreeSet;
use std::sync::Arc;

const AT: [f64; 2] = [0.5, -0.25];

fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("selfref_review_r1", Tol::witness())
}
fn name(t: &str) -> VarName {
    VarName::new(t).unwrap()
}
fn circle(c: impl Into<Operand>, r: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: c.into(),
        radius: len(r),
    }
}
fn profile(loops: Vec<LoopProgram<Formula>>) -> AuthoredNode {
    Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    })
}
fn extrude(of: RecipeNodeId) -> AuthoredNode {
    Node::Extrude {
        profile: of.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    }
}
fn centre(loop_: u32) -> SlotId {
    SlotId::Operand(OperandSlot::Point {
        loop_,
        step: 0,
        arg: PointArg::Center,
    })
}
fn coord(loop_: u32, arg: editor_core::StepArg) -> SlotId {
    SlotId::Profile {
        loop_,
        step: 0,
        arg,
    }
}
fn declare(doc: ProfileDoc, n: &str, def: VarDecl) -> ProfileDoc {
    step(doc, DocEdit::DeclareVar { name: name(n), def }).0
}
fn free(v: f64) -> VarDecl {
    VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length,
        value: v,
        display_unit: editor_core::UnitSym::canonical_for(Dimension::Length),
        distribution: Some(editor_core::Distribution::Normal { sigma: 1e-4 }),
    })
}
fn try_edit(doc: &ProfileDoc, what: &str, e: DocEdit<ProfileProgram>) -> Option<ProfileDoc> {
    match editor_core::apply(doc, &e, Tol::witness()) {
        Ok(a) => {
            eprintln!("{what}: accepted; maintenance {:?}", a.maintenance);
            Some(a.doc)
        }
        Err(e) => {
            eprintln!("{what}: refused: {e}\n    {e:?}");
            None
        }
    }
}
fn set(node: RecipeNodeId, slot: SlotId, value: impl Into<SlotValue>) -> DocEdit<ProfileProgram> {
    DocEdit::SetParam {
        node,
        slot,
        value: value.into(),
        fresh: Vec::new(),
    }
}
/// c = (w, 0.25) named; a tube of two circles about it.
fn bore() -> (ProfileDoc, RecipeNodeId, RecipeNodeId, VarId) {
    let doc = declare(empty(), "w", free(0.5));
    let w = || Formula::named(name("w"), Dimension::Length);
    let doc = declare(doc, "c", VarDecl::Point2([w(), len(0.25)]));
    let c = doc.var_named("c").unwrap();
    let (doc, p) = insert(
        doc,
        profile(vec![
            circle(Operand::Var(c), 2.0),
            circle(Operand::Name(name("c")), 1.0),
        ]),
    );
    let (doc, t) = insert(doc, extrude(p));
    (doc, p, t, c)
}

/// A split carries a shared point as one shared point.
#[test]
fn split_and_inline_keep_a_shared_point_shared() {
    let (doc, p, t, c) = bore();
    let (doc, pl) = fixture::place(doc, t);
    let _ = c;
    let out = fixture::split_world(
        &doc,
        &BTreeSet::from([p, t, pl]),
        editor_core::DocumentId::derive("r1-part"),
        Tol::witness(),
        None,
    );
    let out = match out {
        Ok(out) => out,
        Err(e) => panic!("split refused: {e:?}"),
    };
    let shared = |doc: &ProfileDoc, what: &str| {
        let p = doc
            .ids()
            .iter()
            .copied()
            .find(|&id| matches!(doc.node(id), Some(Node::Profile(_))))
            .expect("a profile");
        let (a, b) = (
            doc.slot(p, centre(0)).unwrap(),
            doc.slot(p, centre(1)).unwrap(),
        );
        eprintln!(
            "{what}: {a:?} {:?} / {b:?} {:?}",
            doc.var_name(a),
            doc.var_name(b)
        );
        a == b
    };
    let part_shared = shared(&out.part, "part");
    // The person moves the part's `c`: do both walls follow?
    let c = out.part.var_named("c").unwrap();
    let moved = step(
        out.part.clone(),
        DocEdit::DefineVar {
            var: c.into(),
            def: VarDecl::Point2(len2([3.0, 3.0])),
            fresh: Vec::new(),
        },
    )
    .0;
    let q = moved
        .ids()
        .iter()
        .copied()
        .find(|&id| matches!(moved.node(id), Some(Node::Profile(_))))
        .unwrap();
    for l in [0, 1] {
        let at = [PointArg::Center.x(), PointArg::Center.y()]
            .map(|a| moved.slot_value(q, coord(l, a)).map(|v| v.0));
        eprintln!("loop {l} centre after the part's c is moved: {at:?}");
    }
    let mut store = fixture::resolver::PartStore::default();
    // The inline of a part that shares its point, whole.
    let (whole, _) = fixture::place(bore().0, t);
    let r = store.insert(whole, Tol::witness());
    let host = ProfileDoc::empty_derived("host", Tol::witness());
    let (host, inst) = insert(host, fixture::mated_instance(r));
    let store: Arc<dyn editor_core::PartResolver> = Arc::new(store);
    let inl = editor_core::inline(&host, inst, &store, Tol::witness()).expect("inlines");
    let host_shared = shared(&inl.doc, "inlined");
    assert!(
        part_shared && host_shared,
        "part {part_shared} inlined {host_shared}"
    );
}

/// Two profiles of one part share across nodes, for contrast.
#[test]
fn doors_over_a_shared_point() {
    let (doc, p, t, c) = bore();
    // address set
    let slots = doc.slots(p);
    eprintln!("slots {slots:?}");
    let w = doc.var_named("w").unwrap();
    eprintln!("the_slot_reading(w) {:?}", doc.the_slot_reading(w));
    let y = doc.slot(p, coord(0, PointArg::Center.y())).unwrap();
    eprintln!(
        "the_slot_reading(y) {:?} counts {:?}",
        doc.the_slot_reading(y),
        doc.reader_counts()
    );
    eprintln!("var_readers(w) {:?}", doc.var_readers(w));
    try_edit(
        &doc,
        "value of a point",
        DocEdit::SetVarValue {
            var: c.into(),
            value: editor_core::FreeValue::Continuous(1.0),
        },
    );
    try_edit(
        &doc,
        "point redefined as a length",
        DocEdit::DefineVar {
            var: c.into(),
            def: free(1.0),
            fresh: Vec::new(),
        },
    );
    try_edit(
        &doc,
        "unnaming a shared point",
        DocEdit::RenameVar {
            var: c.into(),
            name: None,
        },
    );
    try_edit(
        &doc,
        "a fresh table's point",
        DocEdit::SetParam {
            node: p,
            slot: coord(0, PointArg::Center.x()),
            value: len(1.0).into(),
            fresh: vec![editor_core::FreshEntry {
                name: Some(name("d")),
                decl: VarDecl::Point2(len2(AT)),
            }],
        },
    );
    try_edit(
        &doc,
        "a length read as a point",
        set(p, centre(0), Operand::Var(w)),
    );
    try_edit(
        &doc,
        "one reader taken off",
        set(p, centre(1), Operand::from(len2(AT))),
    );
    try_edit(
        &doc,
        "a point read by a radius",
        set(
            p,
            coord(0, editor_core::StepArg::Radius),
            Formula::var(c, Dimension::Length),
        ),
    );
    try_edit(
        &doc,
        "an unnamed coordinate read again",
        set(
            p,
            coord(0, editor_core::StepArg::Radius),
            Formula::var(y, Dimension::Length),
        ),
    );
    try_edit(
        &doc,
        "a point defined by a point",
        DocEdit::DefineVar {
            var: c.into(),
            def: VarDecl::Point2([Formula::var(c, Dimension::Length), len(0.0)]),
            fresh: Vec::new(),
        },
    );
    let gone = try_edit(&doc, "w deleted", DocEdit::DeleteVar { var: w.into() }).unwrap();
    let ev = fixture::run(&gone, &EvalOptions::default());
    eprintln!(
        "evaluation without w: {:?}",
        fixture::own_failure(&ev, p).map(|e| format!("{:?}", e.kind))
    );
    let text = save(&gone, Tol::witness()).unwrap();
    assert!(load(&text, Tol::witness()).unwrap() == gone);
    // the program rewritten whole keeps the deleted number
    let loops = |doc: &ProfileDoc| {
        let Some(Node::Profile(p)) = doc.node(p) else {
            panic!()
        };
        p.loops
            .iter()
            .map(LoopProgram::authored)
            .collect::<Vec<_>>()
    };
    let ids = |doc: &ProfileDoc| {
        let Some(Node::Profile(p)) = doc.node(p) else {
            panic!()
        };
        p.ids
            .iter()
            .map(|l| l.iter().map(|&s| Some(s)).collect())
            .collect::<Vec<Vec<_>>>()
    };
    let same = try_edit(
        &gone,
        "program rewritten as authored",
        DocEdit::SetProgram {
            node: p,
            loops: loops(&gone),
            ids: ids(&gone),
            fresh: Vec::new(),
        },
    );
    assert!(same.is_some());
    let no_c = try_edit(&doc, "c deleted", DocEdit::DeleteVar { var: c.into() }).unwrap();
    eprintln!("slots without c {:?}", no_c.slots(p));
    let same = try_edit(
        &no_c,
        "program rewritten without c",
        DocEdit::SetProgram {
            node: p,
            loops: loops(&no_c),
            ids: ids(&no_c),
            fresh: Vec::new(),
        },
    );
    assert!(same.is_some());
    try_edit(
        &no_c,
        "a coordinate written with no point",
        set(p, coord(0, PointArg::Center.x()), len(1.0)),
    );
    let _ = t;
}

/// A deleted length the profile read is admitted at a point's seat?
#[test]
fn a_deleted_number_is_no_point() {
    let doc = declare(empty(), "r", free(1.0));
    let r = doc.var_named("r").unwrap();
    let lp = |c: Operand| LoopProgram::Circle {
        centre: c,
        radius: Formula::var(r, Dimension::Length),
    };
    let (doc, p) = insert(doc, profile(vec![lp(len2(AT).into())]));
    let doc = step(doc, DocEdit::DeleteVar { var: r.into() }).0;
    let e = DocEdit::SetProgram {
        node: p,
        loops: vec![lp(Operand::Var(r))],
        ids: vec![vec![None]],
        fresh: Vec::new(),
    };
    let took = try_edit(&doc, "dead length as a point", e);
    if let Some(d) = &took {
        let text = save(d, Tol::witness());
        eprintln!(
            "saves {:?}",
            text.as_ref().map(|t| load(t, Tol::witness()).map(|_| ()))
        );
    }
    assert!(took.is_none(), "a deleted length is accepted as a point");
}

/// A plate whose rounded corners share their centres with holes, and one
/// point driven by an expression.
#[test]
fn a_plate_with_shared_corner_centres() {
    let doc = declare(empty(), "w", free(4.0));
    let half = || {
        Formula::mul(
            Formula::literal(0.5, Dimension::Scalar).unwrap(),
            Formula::named(name("w"), Dimension::Length),
        )
        .unwrap()
    };
    let doc = declare(doc, "ne", VarDecl::Point2([half(), len(1.0)]));
    let ne = || Operand::Name(name("ne"));
    // Outline: rounded at ne only, by an arc about ne.
    let pt = |x: Formula, y: Formula| ProgramTarget::Point([x, y].into());
    let outer = || Formula::add(half(), len(0.5)).unwrap();
    let outline = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([-2.0, -1.0]).into()),
        ProgramStep::LineTo(pt(outer(), len(-1.0))),
        ProgramStep::LineTo(pt(outer(), len(1.0))),
        ProgramStep::Tangent,
        ProgramStep::ArcTo(editor_core::ProgramArcData::Center {
            c: ne(),
            winding: geom_core::ArcSweep::Ccw,
            target: pt(half(), len(1.5)),
        }),
        ProgramStep::Tangent,
        ProgramStep::LineTo(pt(len(-2.0), len(1.5))),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let hole = LoopProgram::Circle {
        centre: ne(),
        radius: len(0.2),
    };
    let (doc, p) = insert(doc, profile(vec![outline, hole]));
    let (doc, t) = insert(doc, extrude(p));
    let vol = |doc: &ProfileDoc| {
        let ev = fixture::run(doc, &EvalOptions::default());
        let v = ev
            .usable(t)
            .unwrap_or_else(|_| panic!("{:?}", fixture::own_failure(&ev, p)));
        let editor_core::ValuePayload::Body(b) = &v.payload else {
            panic!()
        };
        topo::test_support::pinned_volume(
            "v",
            &topo::test_support::finished("v", topo::Body::clone(b.body()), Tol::witness()),
            Tol::witness(),
        )
        .volume
    };
    let area = |w: f64| {
        (w / 2.0 + 2.5) * 2.5
            - 0.25 * (1.0 - std::f64::consts::FRAC_PI_4)
            - 0.04 * std::f64::consts::PI
    };
    eprintln!("{} {}", vol(&doc), area(4.0));
    assert!((vol(&doc) - area(4.0)).abs() < 1e-9);
    let w = doc.var_named("w").unwrap();
    let wide = step(
        doc.clone(),
        DocEdit::SetVarValue {
            var: w.into(),
            value: editor_core::FreeValue::Continuous(6.0),
        },
    )
    .0;
    assert!((vol(&wide) - area(6.0)).abs() < 1e-9);
    let back = load(&save(&wide, Tol::witness()).unwrap(), Tol::witness()).unwrap();
    assert!(back == wide);
    assert_eq!(vol(&back).to_bits(), vol(&wide).to_bits());
}

/// Sensitivity through a shared point: one entry, counted once.
#[test]
fn a_shared_points_number_moves_a_measure_once() {
    use editor_core::stackup::sensitivities;
    let mut r = fixture::Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name("w"),
        def: free(0.5),
    });
    r.push(DocEdit::DeclareVar {
        name: name("c"),
        def: VarDecl::Point2([Formula::named(name("w"), Dimension::Length), len(0.25)]),
    });
    let c = || Operand::Name(name("c"));
    let square = LoopProgram::Rectangle {
        centre: c(),
        width: len(1.0),
        height: len(1.0),
    };
    let p = r.insert(profile(vec![
        LoopProgram::rectangle(0.0, 0.0, 10.0, 10.0).unwrap(),
        square,
    ]));
    let q = r.insert(profile(vec![
        LoopProgram::rectangle(0.0, 0.0, 10.0, 10.0).unwrap(),
    ]));
    let _ = q;
    let t = r.insert(extrude(p));
    let ev = fixture::run(&r.doc, &EvalOptions::default());
    let at = |p: [f64; 3]| {
        let v = editor_core::all_vertices(&ev, t)
            .into_iter()
            .find(|v| {
                let q = editor_core::vertex_position(&ev, t, v).unwrap();
                (q.x - p[0]).abs() + (q.y - p[1]).abs() + (q.z - p[2]).abs() < 1e-9
            })
            .expect("vertex");
        editor_core::SitedRef::new(t, v)
    };
    // (5,5,0) to the hole's corner (1, .75, 0)
    let refs = vec![at([5.0, 5.0, 0.0]), at([1.0, 0.75, 0.0])];
    let m = r.measure(
        &[editor_core::MeasurePrimitive::Distance { a: 0, b: 1 }],
        &refs,
    );
    let entries = sensitivities(
        &r.doc,
        m.outputs[0],
        None,
        None,
        false,
        None,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("runs");
    let d = (16.0f64 + 4.25 * 4.25).sqrt();
    eprintln!("{entries:?} want {}", -4.0 / d);
    assert_eq!(entries.len(), 1);
}

/// Malformed files.
#[test]
fn malformed_points_refuse_at_load() {
    let (doc, p, _, c) = bore();
    let text = save(&doc, Tol::witness()).unwrap();
    let say = |what: &str, t: &str| match load(t, Tol::witness()) {
        Ok(_) => {
            eprintln!("{what}: LOADED");
            false
        }
        Err(e) => {
            eprintln!("{what}: {e}");
            true
        }
    };
    let y = doc.slot(p, coord(0, PointArg::Center.y())).unwrap();
    let w = doc.var_named("w").unwrap();
    let mut all = true;
    let cs = c.0.to_string();
    for (what, v) in [
        ("itself", c.0.to_string()),
        ("unminted", "999:0123456789abcdef".to_owned()),
        ("not an id", "x".to_owned()),
    ] {
        let t = crate::wire::doctored(&text, |j| {
            j["snapshot"]["vars"][&cs]["def"]["Pose2"]["Written"]["at"][0] = v.clone().into();
        });
        all &= say(&format!("coordinate {what}"), &t);
    }
    for (what, v) in [
        ("a length", w.0.to_string()),
        ("unminted", "999:0123456789abcdef".to_owned()),
    ] {
        let t = crate::wire::doctored(&text, |j| {
            j["snapshot"]["nodes"][p.0.to_string()]["Profile"]["loops"][0]["Circle"]["centre"] =
                v.clone().into();
        });
        all &= say(&format!("centre reads {what}"), &t);
    }
    let t = crate::wire::doctored(&text, |j| {
        j["snapshot"]["nodes"][p.0.to_string()]["Profile"]["loops"][0]["Circle"]["centre"] =
            serde_json::json!([w.0.to_string(), y.0.to_string()]);
    });
    all &= say("centre is two numbers (the old form)", &t);
    let t = crate::wire::doctored(&text, |j| {
        let n = j["snapshot"]["vars"][&cs]["def"]["Pose2"]["Written"]["at"]
            .as_array_mut()
            .unwrap();
        n.push(w.0.to_string().into());
    });
    all &= say("three coordinates", &t);
    let t = crate::wire::doctored(&text, |j| {
        let v = j["snapshot"]["vars"].as_object_mut().unwrap();
        v.remove(&cs);
    });
    say("point gone, name left", &t);
    let t = crate::wire::doctored(&text, |j| {
        let n = j["snapshot"]["vars"][&cs]["def"]["Pose2"]["Written"]["at"]
            .as_array_mut()
            .unwrap();
        let y = n[1].clone();
        n[0] = y;
    });
    all &= say("x and y one unnamed number (loads)", &t) || true;
    assert!(all);
}

/// A path and a profile.
#[test]
fn a_path_reads_a_point() {
    let doc = declare(empty(), "c", VarDecl::Point2(len2(AT)));
    let path = || {
        Node::Path(ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![
                ProgramStep::Start(Operand::Name(name("c"))),
                ProgramStep::Angle(fixture::ang(0.0)),
                ProgramStep::Line(len(2.0)),
            ])],
            ids: Vec::new(),
            on: None,
        })
    };
    let ins = |node| DocEdit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    };
    let doc = try_edit(&doc, "path reads c", ins(path())).unwrap();
    try_edit(&doc, "a second path reads c", ins(path()));
    try_edit(
        &doc,
        "a free profile reads c",
        ins(profile(vec![circle(Operand::Name(name("c")), 1.0)])),
    );
}

/// One anonymous number read for both coordinates, at the edit door.
#[test]
fn one_unnamed_number_for_both_coordinates() {
    let (doc, p, _, _) = bore();
    let lone = try_edit(
        &doc,
        "loop 1 on its own point",
        set(p, centre(1), Operand::from(len2(AT))),
    )
    .unwrap();
    let x = lone.slot(p, coord(1, PointArg::Center.x())).unwrap();
    let r = || Formula::var(x, Dimension::Length);
    try_edit(
        &lone,
        "x read as x and y",
        set(p, centre(1), Operand::from([r(), r()])),
    );
    try_edit(
        &lone,
        "x read as y",
        set(p, coord(1, PointArg::Center.y()), r()),
    );
}
