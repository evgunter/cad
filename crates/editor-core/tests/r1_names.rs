//! Review probe: the names of a shelled drilled rod or tee over thicknesses,
//! each with a point of its cell, for a reading beside main's.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use crate::corpus::{self, body_of, eval, failures};
use crate::fixture::{ang, len, len2};
use editor_core::names::Entry;
use editor_core::test_support::{axes_at, frame_on};
use editor_core::{LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, program::DrawnOn};
use geom_core::Tol;

fn document(t: f64, seam: f64, spin: f64, off: f64, hole: bool, n: usize) -> (ProfileDoc, RecipeNodeId) {
    let mut r = corpus::Recorder::new();
    let long = 0.060;
    let circle = |c: [f64; 2], radius: f64, n: usize, phase: f64| LoopProgram::CircleSplit { centre: len2(c), radius: len(radius), n: n as u32, phase: ang(phase) };
    let extruded = |r: &mut corpus::Recorder, outline, on, d| {
        let profile = r.insert(Node::Profile(ProfileProgram { loops: vec![outline], ids: Vec::new(), on }));
        r.insert(Node::Extrude { profile: profile.into(), distance: len(d), slide: editor_core::straight() })
    };
    let rod = extruded(&mut r, circle([0.0, 0.0], 0.010, n, seam), None, long);
    let from = if hole { -long / 2.0 } else { 0.0 };
    let across = axes_at([from, 0.0, long / 2.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let frame = frame_on(&r.doc, &Operand::output(rod, 0), &across, Tol::witness());
    let bit = extruded(&mut r, circle([off, 0.0], if n == 3 { 0.0045 } else { 0.006 }, 2, spin), Some(DrawnOn { frame, faces: Vec::new() }), if hole { long } else { long / 2.0 });
    let made = if hole { r.insert(Node::Subtract { from: rod.into(), tool: bit.into() }) } else { r.insert(Node::Union { members: editor_core::Bodies::spelled(vec![rod.into(), bit.into()]) }) };
    let shell = r.insert(Node::shell(Operand::output(made, 0), len(t), Vec::new()));
    (r.doc, shell)
}

#[test]
fn r1_names_over_thickness() {
    let deg = |d: f64| d.to_radians();
    for (label, seam, spin, off, hole, n) in [
        ("bore40", deg(40.1), 0.0, 0.0, true, 2),
        ("bore0", 0.0, 0.7, 0.0, true, 2),
        ("bore90", deg(88.0), 0.7, 0.0, true, 2),
        ("tee.37", 0.0, 0.37, 0.002, false, 2),
        ("teeoff", 0.595_f64.asin(), 0.3, 0.0, false, 2),
        ("bore5", deg(40.1), 0.4, 0.0, true, 5),
    ] {
        for t in [0.0001, 0.0002, 0.0005, 0.0009, 0.001, 0.0012] {
            let (doc, shell) = document(t, seam, spin, off, hole, n);
            let ev = eval::<f64>(&doc);
            let bad = failures(&ev);
            if !bad.is_empty() { println!("@@{label}|{t}|BAD|{}", bad.join(" ").chars().take(300).collect::<String>()); continue; }
            let body = body_of(&ev, shell);
            for (name, entry) in ev.table_at(shell).unwrap().iter() {
                let Entry::Unique(e) = entry else { println!("@@{label}|{t}|TIED|{name:?}"); continue };
                use editor_core::names::EntityKey as K;
                let (kind, p) = match e.key {
                    K::Edge(k) => { let c = body.get_curve_geom(body.get_edge(k).unwrap().curve).and_then(topo::CurveGeom::certified).unwrap(); let (a, b) = c.params(); ("E", format!("{:?}|{:?}|{:?}", c.carrier().eval(a), c.carrier().eval((a + b) / 2.0), c.carrier().eval(b))) }
                    K::Vertex(k) => ("V", format!("{:?}", body.vertex_points().find(|v| v.0 == k).unwrap().1)),
                    K::Face(_) => ("F", String::new()),
                    K::Body => ("B", String::new()),
                };
                println!("@@{label}|{t}|{kind}|{name:?}|{p}");
            }
        }
    }
}

#[test]
fn r1_document_of_a_three_arc_rod() {
    for at in [-50.0_f64, -40.0, -35.0, -30.0, -25.0, -20.0, 0.0, 30.0] {
        let got = std::panic::catch_unwind(|| {
            let (doc, _) = document(0.001, at.to_radians(), 0.2, 0.0, true, 3);
            failures(&eval::<f64>(&doc)).join(" ").chars().take(260).collect::<String>()
        });
        println!("##{at}: {}", got.map_or_else(|_| "PANIC".into(), |b| if b.is_empty() { "ok".into() } else { b }));
    }
}
