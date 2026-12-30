//! Review probe: the names of shelled bodies through a document.
#![allow(warnings, clippy::all)]
mod blocks;
mod corpus;
mod fixture;
mod wire;
use corpus::{body_of, eval, failures};
use editor_core::test_support::{axes_at, frame_on};
use editor_core::{
    Bodies, CapEnd, DocEdit, EntityKind, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram,
    RecipeNodeId, Resolution, RoleSeg, SlotId, StableName,
    names::{Entry, Qualifier},
    program::DrawnOn,
};
use fixture::{ang, len, len2, minted};
use geom_core::Tol;

type R = corpus::Recorder;
fn solid(
    r: &mut R,
    loops: Vec<LoopProgram<editor_core::Formula>>,
    long: f64,
    on: Option<DrawnOn<Operand>>,
) -> RecipeNodeId {
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
        ids: Vec::new(),
        on,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(long),
        slide: editor_core::straight(),
    })
}
fn round(r: f64, n: u32, phase: f64) -> LoopProgram<editor_core::Formula> {
    LoopProgram::CircleSplit {
        centre: len2([0.0, 0.0]),
        radius: len(r),
        n,
        phase: ang(phase.to_radians()),
    }
}
fn frame(
    r: &R,
    on: RecipeNodeId,
    o: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
) -> Option<DrawnOn<Operand>> {
    Some(DrawnOn {
        frame: frame_on(
            &r.doc,
            &Operand::output(on, 0),
            &axes_at(o, x, y),
            Tol::witness(),
        ),
        faces: Vec::new(),
    })
}
fn short(n: &StableName) -> String {
    n.path
        .iter()
        .map(|s| match s {
            RoleSeg::Inner(of) => format!("Inner({})", short(of.name())),
            RoleSeg::Merged(of) => format!(
                "Merged{{{}}}",
                of.iter().map(short).collect::<Vec<_>>().join(" + ")
            ),
            RoleSeg::Fragment(Qualifier::Keeps(l)) => format!(
                "Keeps[{}]",
                l.iter().map(short).collect::<Vec<_>>().join(" | ")
            ),
            RoleSeg::Fragment(Qualifier::Ends(l)) => format!(
                "Ends[{}]",
                l.iter().map(short).collect::<Vec<_>>().join(" | ")
            ),
            RoleSeg::Seam { a, b } => format!("Seam({} x {})", short(a), short(b)),
            RoleSeg::Crossing { edge, face, sense } => format!(
                "Crossing({} , {} {sense:?})",
                short(edge.name()),
                short(face.name())
            ),
            o => format!("{o:?}")
                .replace("\n", " ")
                .chars()
                .take(160)
                .collect(),
        })
        .collect::<Vec<_>>()
        .join(".")
}
fn shell(r: &mut R, body: RecipeNodeId, t: f64) -> RecipeNodeId {
    r.insert(Node::shell(Operand::output(body, 0), len(t), None))
}
fn report(label: &str, doc: &ProfileDoc, sh: RecipeNodeId) -> Vec<(StableName, bool)> {
    let ev = eval::<f64>(doc);
    let bad = failures(&ev);
    println!(
        "== {label}: failures {:?}",
        bad.iter()
            .map(|b| b.chars().take(500).collect::<String>())
            .collect::<Vec<_>>()
    );
    let Some(t) = ev.table_at(sh) else {
        return vec![];
    };
    let mut out = vec![];
    for (n, e) in t.iter() {
        let one = matches!(e, Entry::Unique(_));
        if !one {
            println!("  TIED {:?} {} -> {e:?}", n.kind, short(n));
        }
        if n.node == sh && n.kind == EntityKind::Face {
            if !matches!(&n.path[..], [RoleSeg::Inner(_)]) {
                println!("  {} {}", if one { "one " } else { "TIED" }, short(n));
            }
            out.push((n.clone(), one));
        }
    }
    println!("  {} cavity faces named", out.len());
    out
}
fn edit(doc: ProfileDoc, sh: RecipeNodeId, t: f64) -> ProfileDoc {
    fixture::step(
        doc,
        DocEdit::SetParam {
            node: sh,
            slot: SlotId::ShellThickness,
            value: len(t).into(),
            fresh: Vec::new(),
        },
    )
    .0
}
fn follow(doc: &ProfileDoc, sh: RecipeNodeId, names: &[(StableName, bool)]) {
    let ev = eval::<f64>(doc);
    let run = editor_core::RunCtx { doc, eval: &ev };
    let at = doc.output(sh, 0).unwrap();
    for (n, _) in names {
        let got = format!("{:?}", editor_core::resolve(run, at, n)).replace("\n", " ");
        println!(
            "  ref {} => {}",
            short(n).chars().take(150).collect::<String>(),
            got.chars().take(170).collect::<String>()
        );
    }
}
fn main() {
    let which: Vec<String> = std::env::args().skip(1).collect();
    let on = |k: &str| which.is_empty() || which.iter().any(|w| w == k);
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    // A rod of n arcs with a through hole of radius h along x.
    let rod = |n, phase, h: f64| {
        let mut r = R::new();
        let a = solid(&mut r, vec![round(0.010, n, phase)], 0.060, None);
        let f = frame(&r, a, [-0.03, 0.0, 0.03], y, z);
        let b = solid(
            &mut r,
            vec![LoopProgram::circle(0.0, 0.0, h).unwrap()],
            0.060,
            f,
        );
        let c = r.insert(Node::Subtract {
            from: a.into(),
            tool: b.into(),
        });
        (r, c)
    };
    if on("foreign") {
        let (mut r, c) = rod(36, 8.0, 0.006);
        let sh = shell(&mut r, c, 0.001);
        report("foreign: 36 arcs, corners at 8+10k", &r.doc, sh);
    }
    if on("spoke") {
        for (n, phase, bn, bp) in [(4, 45.0, 2, 0.0), (4, 45.0, 2, 90.0)] {
            let mut r = R::new();
            let tube = solid(
                &mut r,
                vec![round(0.030, 2, bp), round(0.020, bn, bp)],
                0.040,
                None,
            );
            let f = frame(&r, tube, [-0.025, 0.0, 0.02], y, z);
            let pin = solid(&mut r, vec![round(0.005, n, phase)], 0.050, f);
            let u = r.insert(Node::Union {
                members: Bodies::spelled(vec![tube.into(), pin.into()]),
            });
            let f = frame(&r, tube, [0.0, 0.0, 0.0], x, y);
            let drill = solid(&mut r, vec![round(0.003, 2, 10.0)], 0.040, f);
            let c = r.insert(Node::Subtract {
                from: u.into(),
                tool: drill.into(),
            });
            let sh = shell(&mut r, c, 0.0005);
            let names = report(&format!("spoke, bore of {bn} arcs at {bp}"), &r.doc, sh);
            let doc = edit(r.doc.clone(), sh, 0.0001);
            let thin = report("the same, 0.1 mm", &doc, sh);
            follow(
                &r.doc,
                sh,
                &thin
                    .into_iter()
                    .filter(|n| short(&n.0).contains("Side"))
                    .take(12)
                    .collect::<Vec<_>>(),
            );
        }
    }
    if on("far") {
        for (label, at) in [
            ("the far hole clear of the seam", 80.0f64),
            ("the far hole on the seam", 45.0),
        ] {
            let (mut r, c) = rod(4, 45.0, 0.006);
            let (s, co) = at.to_radians().sin_cos();
            let f = frame(&r, c, [0.0, 0.0, 0.052], [-s, co, 0.0], z);
            let b = solid(&mut r, vec![round(0.002, 2, 0.0)], 0.030, f);
            let c = r.insert(Node::Subtract {
                from: c.into(),
                tool: b.into(),
            });
            let sh = shell(&mut r, c, 0.001);
            report(label, &r.doc, sh);
        }
    }
    if on("follow") {
        let (mut r, c) = rod(4, 45.0, 0.006);
        let sh = shell(&mut r, c, 0.0001);
        let thin = report("4 arcs, 0.1", &r.doc, sh);
        let thick = edit(r.doc.clone(), sh, 0.001);
        let parted = report("4 arcs, 1.0", &thick, sh);
        follow(&thick, sh, &thin);
        println!(" back:");
        follow(&r.doc, sh, &parted);
    }
}
