//! Review probe: a keyed shaft's shell through edits of the wall's thickness.
#![allow(clippy::all, dead_code, unused_imports)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
mod blocks;
mod corpus;
mod fixture;
mod wire;
use corpus::{body_of, eval, failures};
use editor_core::test_support::{axes_at, frame_on};
use editor_core::{
    DocEdit, EntityKind, LoopProgram, Node, Operand, ProfileProgram, SlotId, StableName,
    names::Entry, program::DrawnOn,
};
use fixture::{ang, len, len2};
use geom_core::Tol;
use std::collections::BTreeSet;

#[test]
fn a_wall_edited_over_the_seam_and_back_keeps_its_names() {
    let (rod_r, long) = (0.010, 0.060);
    for (n, seam, up, out) in [
        ("in", 20.0_f64, 0.25, 0.5),
        ("out", 25.0, 0.5, 1.0),
        ("four", 20.0, 0.25, 0.5),
    ] {
        let mut r = corpus::Recorder::new();
        let mut extruded =
            |r: &mut corpus::Recorder, outline: LoopProgram<editor_core::Formula>, long, on| {
                let profile = r.insert(Node::Profile(ProfileProgram {
                    loops: vec![outline.into()],
                    ids: Vec::new(),
                    on,
                }));
                r.insert(Node::Extrude {
                    profile: profile.into(),
                    distance: len(long),
                    slide: editor_core::straight(),
                })
            };
        let round = LoopProgram::CircleSplit {
            centre: len2([0.0, 0.0]),
            radius: len(rod_r),
            n: if n == "four" { 4 } else { 2 },
            phase: ang(seam.to_radians()),
        };
        let rod = extruded(&mut r, round, long, None);
        let lifted = axes_at([0.0, 0.0, long * up], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let frame = frame_on(&r.doc, &Operand::output(rod, 0), &lifted, Tol::witness());
        let keyway = [
            (0.0065, -0.003),
            (0.02, -0.003),
            (0.02, 0.003),
            (0.0065, 0.003),
        ];
        let bit = extruded(
            &mut r,
            LoopProgram::polygon(keyway).unwrap(),
            long * out,
            Some(DrawnOn {
                frame,
                faces: Vec::new(),
            }),
        );
        let cut = r.insert(Node::Subtract {
            from: rod.into(),
            tool: bit.into(),
        });
        let shell = r.insert(Node::shell(
            Operand::output(cut, 0),
            len(0.0001),
            Vec::new(),
        ));
        let mut doc = r.doc.clone();
        let mut seen: Vec<BTreeSet<StableName>> = Vec::new();
        for t in [0.0001, 0.001, 0.0001, 0.0015, 0.001, 0.0001] {
            doc = fixture::step(
                doc,
                DocEdit::SetParam {
                    node: shell,
                    slot: SlotId::ShellThickness,
                    value: len(t).into(),
                    fresh: Vec::new(),
                },
            )
            .0;
            let ev = eval::<f64>(&doc);
            assert!(
                failures(&ev).is_empty(),
                "{n} {t}: {}",
                failures(&ev).join("\n")
            );
            let table = ev.table_at(shell).unwrap();
            assert!(
                table.iter().all(|(_, e)| matches!(e, Entry::Unique(_))),
                "{n} {t}"
            );
            seen.push(table.iter().map(|(n, _)| n.clone()).collect());
        }
        let faces = |s: &BTreeSet<StableName>| {
            s.iter()
                .filter(|n| n.kind == EntityKind::Face)
                .cloned()
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(seen[0], seen[2], "{n}");
        assert_eq!(seen[0], seen[5], "{n}");
        assert_eq!(seen[1], seen[4], "{n}");
        for s in &seen {
            assert_eq!(faces(s), faces(&seen[0]), "{n}: a face's name went");
        }
        println!(
            "{n}: {} names thin, {} thick, {} in both",
            seen[0].len(),
            seen[1].len(),
            seen[0].intersection(&seen[1]).count()
        );
    }
}
