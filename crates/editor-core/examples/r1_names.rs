//! Review probe: every face name of a shell at one thickness, looked for at
//! another, and whether the face it finds stands where the first did.
#![allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    dead_code,
    unused,
    missing_docs
)]
#[path = "../tests/corpus/mod.rs"]
mod corpus;
#[path = "../tests/fixture/mod.rs"]
mod fixture;
use corpus::{body_of, eval, failures};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::test_support::{axes_at, frame_on};
use editor_core::{
    CapEnd, DocEdit, EntityKind, LoopProgram, Node, Operand, ProfileProgram, RecipeNodeId,
    Resolution, RoleSeg, SlotId, StableName,
    names::{EntityKey, Entry, Qualifier},
    program::DrawnOn,
};
use fixture::{ang, len, len2, minted};
use geom_core::Tol;
const ROD: f64 = 0.010;
const LONG: f64 = 0.060;

fn doc(arcs: u32, phase: f64, holes: &[(f64, f64)], rev: bool) -> (corpus::Recorder, RecipeNodeId) {
    let mut r = corpus::Recorder::new();
    let ex = |r: &mut corpus::Recorder, outline: LoopProgram<editor_core::Formula>, on| {
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![outline.into()],
            ids: Vec::new(),
            on,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(LONG),
            slide: editor_core::straight(),
        })
    };
    let round = LoopProgram::CircleSplit {
        centre: len2([0.0, 0.0]),
        radius: len(ROD),
        n: arcs,
        phase: ang(phase.to_radians()),
    };
    let rod = ex(&mut r, round, None);
    let mut cut = rod;
    for &(up, rad) in holes {
        let across = axes_at(
            [-LONG / 2.0, 0.0, LONG / 2.0 + up],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        );
        let frame = frame_on(&r.doc, &Operand::output(rod, 0), &across, Tol::witness());
        let bit = ex(
            &mut r,
            LoopProgram::circle(0.0, 0.0, rad).unwrap(),
            Some(DrawnOn {
                frame,
                faces: Vec::new(),
            }),
        );
        cut = r.insert(Node::Subtract {
            from: cut.into(),
            tool: bit.into(),
        });
    }
    (r, cut)
}

fn place(body: &topo::Body<f64>, f: topo::FaceKey) -> ([f64; 3], [f64; 3]) {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for (e, _) in body.edges() {
        if !topo::edge_faces(body, e).contains(&f) {
            continue;
        }
        let Some(c) = body.edge(e).unwrap().certified() else {
            continue;
        };
        let (a, b) = c.params();
        for i in 0..=16 {
            let p = c.carrier().eval(a + (b - a) * f64::from(i) / 16.0);
            for (k, x) in [p.x, p.y, p.z].into_iter().enumerate() {
                lo[k] = lo[k].min(x);
                hi[k] = hi[k].max(x);
            }
        }
    }
    (lo, hi)
}

fn main() {
    let h = 0.006;
    let cases: Vec<(&str, u32, f64, Vec<(f64, f64)>, Vec<f64>)> = vec![
        (
            "four, one hole",
            4,
            45.0,
            vec![(0.0, h)],
            vec![0.0002, 0.0006, 0.001, 0.0014],
        ),
        (
            "two, waist",
            2,
            40.541601873,
            vec![(-0.0045, h), (0.0045, h)],
            vec![0.0003, 0.001, 0.0015],
        ),
        (
            "four, two holes",
            4,
            45.0,
            vec![(-0.010, h), (0.010, h)],
            vec![0.0003, 0.001, 0.0014],
        ),
        (
            "six, two holes",
            6,
            38.0,
            vec![(-0.010, 0.0055), (0.010, 0.0062)],
            vec![0.0003, 0.0006, 0.001],
        ),
        (
            "three holes overlapped",
            2,
            33.0,
            vec![(-0.010, h), (0.0, h), (0.010, h)],
            vec![0.0003, 0.0007, 0.001],
        ),
    ];
    let only = std::env::args().nth(1).unwrap_or_default();
    for (label, arcs, phase, holes, ts) in cases {
        if !label.contains(&only) {
            continue;
        }
        let (mut r, cut) = doc(arcs, phase, &holes, false);
        let shell = r.insert(Node::shell(Operand::output(cut, 0), len(ts[0]), None));
        let mut at = Vec::new();
        for &t in &ts {
            let edit = DocEdit::SetParam {
                node: shell,
                slot: SlotId::ShellThickness,
                value: len(t).into(),
                fresh: Vec::new(),
            };
            let (d, _) = fixture::step(r.doc.clone(), edit);
            let start = std::time::Instant::now();
            let ev = eval::<f64>(&d);
            let bad = failures(&ev);
            if !bad.is_empty() {
                println!(
                    "{label} t {t}: refuses: {}",
                    bad.join(" / ").chars().take(300).collect::<String>()
                );
                continue;
            }
            let mut names = Vec::new();
            let mut ties = 0;
            for (n, e) in ev.table_at(shell).unwrap().iter() {
                if !matches!(e, Entry::Unique(_)) {
                    ties += 1;
                    println!("{label} t {t}: TIE {n:?}");
                }
                if n.node == shell && n.kind == EntityKind::Face {
                    names.push(n.clone());
                }
            }
            let parts = names
                .iter()
                .filter(|n| matches!(n.path.last(), Some(RoleSeg::Fragment(_))))
                .count();
            println!(
                "{label} t {t}: {} faces of the shell, {parts} parts, {ties} ties, {:.1}s",
                names.len(),
                start.elapsed().as_secs_f64()
            );
            at.push((t, d, ev, names));
        }
        for (t1, d1, e1, names) in &at {
            for (t2, d2, e2, _) in &at {
                if t1 == t2 {
                    continue;
                }
                let run = editor_core::RunCtx { doc: d2, eval: e2 };
                let out = d2.output(shell, 0).unwrap();
                let (mut same, mut lost, mut wrong) = (0, 0, 0);
                for n in names {
                    let Some(Entry::Unique(was)) = e1.table_at(shell).unwrap().lookup(n) else {
                        continue;
                    };
                    let EntityKey::Face(was) = was.key else {
                        continue;
                    };
                    match editor_core::resolve(run, out, n) {
                        Ok(Resolution::Resolved(_)) => {
                            let Some(Entry::Unique(now)) = e2.table_at(shell).unwrap().lookup(n)
                            else {
                                println!("  resolved elsewhere {n:?}");
                                wrong += 1;
                                continue;
                            };
                            let EntityKey::Face(now) = now.key else {
                                continue;
                            };
                            let (a, b) = (
                                place(body_of(e1, shell), was),
                                place(body_of(e2, shell), now),
                            );
                            let far = (0..3)
                                .map(|k| (a.0[k] - b.0[k]).abs().max((a.1[k] - b.1[k]).abs()))
                                .fold(0.0, f64::max);
                            if far > 6.0 * (t1 - t2).abs() {
                                wrong += 1;
                                println!(
                                    "  {label} {t1}->{t2}: moved {far}: {a:?} -> {b:?} {}",
                                    format!("{:?}", n.path).len()
                                );
                            } else {
                                same += 1;
                            }
                        }
                        Ok(Resolution::Failed(_)) => lost += 1,
                        Ok(Resolution::Indeterminate(i)) => {
                            println!("  indeterminate");
                            lost += 1
                        }
                        Err(e) => {
                            println!("  err");
                            lost += 1
                        }
                    }
                }
                println!("{label} {t1} -> {t2}: {same} stand, {lost} loud, {wrong} moved far");
            }
        }
    }
}
