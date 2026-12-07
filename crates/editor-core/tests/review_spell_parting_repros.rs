#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::f64::consts::TAU;

use crate::blocks::{failure, run};
use crate::fixture::{against, ang, axes_at, desc, insert, len, revolve_about, slid, along_y};
use editor_core::{BodyRead, Node, Operand, ProfileDoc};
use geom_core::Tol;

fn report(doc: &ProfileDoc, out: editor_core::RecipeNodeId, what: &str) {
    let ev = run(doc);
    panic!("REPRO {what}: {:?}", failure(&ev, out));
}

#[test]
fn repro_v_ring() {
    let doc = ProfileDoc::empty_derived("repro-v-ring", Tol::witness());
    let (doc, vp) = insert(doc, Node::Profile(desc(vec![vec![(1.7, 1.5), (2.0, 0.0), (2.3, 1.5)]])));
    let (doc, ring) = insert(doc, revolve_about(vp, (0.0, 0.0), along_y(), ang(TAU)));
    let (doc, bp) = insert(doc, Node::Profile(desc(vec![vec![(-3.0, 0.0), (3.0, 0.0), (3.0, 2.0), (-3.0, 2.0)]])));
    let (doc, b) = insert(doc, Node::Extrude { profile: bp.into(), distance: len(6.0) });
    let (doc, block) = slid(doc, Operand::output(ring, 0), b, [0.0, 0.0, -3.0]);
    let (doc, out) = insert(doc, Node::Subtract { from: block.into(), tool: BodyRead::plain(Operand::output(ring, 0)).into() });
    report(&doc, out, "v-ring");
}

fn trench(at: editor_core::Frame, what: &str) {
    let doc = ProfileDoc::empty_derived("repro-trench", Tol::witness());
    let (doc, cp) = insert(doc, Node::Profile(desc(vec![vec![(0.0, 0.0), (2.0, 0.0), (2.0, 4.0), (0.0, 4.0)]])));
    let (doc, cyl) = insert(doc, revolve_about(cp, (0.0, 0.0), along_y(), ang(TAU)));
    let (doc, tp) = insert(doc, Node::Profile(desc(vec![vec![(0.0, 0.0), (1.5, 0.6), (1.5, -0.6)]])));
    let (doc, prism) = insert(doc, Node::Extrude { profile: tp.into(), distance: len(5.0) });
    let (doc, tr) = against(doc, Operand::output(cyl, 0), prism, &at);
    let (doc, out) = insert(doc, Node::Subtract { from: BodyRead::plain(Operand::output(cyl, 0)).into(), tool: tr.into() });
    report(&doc, out, what);
}

#[test]
fn repro_trench_z2() { trench(axes_at([0.0, 4.5, 2.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]), "trench-z2"); }
#[test]
fn repro_trench_xm2() { trench(axes_at([-2.0, 4.5, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), "trench-x-2"); }
#[test]
fn repro_trench_seam() { trench(axes_at([2.0, -0.5, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), "trench-seam"); }
