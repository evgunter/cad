The two door probes, as they are (unpolished; they print rows, they assert nothing). They sit in a `mod review_probe` appended to crates/editor-core/tests/coincidence_door.rs and use that file's own `run`, `proved_rows`, `proof_words`, `len`. Run with `--nocapture`; `PROBE_CELLS=1` also prints each row's cells.

```rust
mod review_probe {
    use super::*;
    use crate::corpus::{CorpusDoc, PlacePart, Recorder, placed_in};
    use editor_core::{
        BodyRead, Coord, Dimension, DocEdit, FreeVar, Operand, SlotId, TargetAxis, VarDecl,
        VarName,
    };

    fn var(r: &mut Recorder, name: &'static str, v: f64) {
        r.push(DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, v)),
        });
    }
    fn rd(name: &'static str) -> Formula {
        Formula::named(VarName::from_static(name), Dimension::Length)
    }
    fn revolve(r: &mut Recorder, steps: Vec<ProgramStep<Formula>>, angle: Formula) -> RecipeNodeId {
        let profile = r.insert(Node::Profile(editor_core::ProfileProgram {
            loops: vec![LoopProgram::Chain(steps)],
            ids: Vec::new(),
            on: None,
        }));
        r.insert(crate::fixture::revolve_about(
            profile,
            (0.0, 0.0),
            crate::fixture::along_y(),
            angle,
        ))
    }
    fn ring(r: &mut Recorder, p: [[Formula; 2]; 4], angle: Formula) -> RecipeNodeId {
        let [a, b, c, d] = p;
        revolve(
            r,
            vec![
                ProgramStep::At(a),
                ProgramStep::LineTo(ProgramTarget::Point(b)),
                ProgramStep::LineTo(ProgramTarget::Point(c)),
                ProgramStep::LineTo(ProgramTarget::Point(d)),
                ProgramStep::LineTo(ProgramTarget::Start),
            ],
            angle,
        )
    }
    fn full() -> Formula {
        Formula::turn_over(1).expect("a turn")
    }
    fn finish(mut r: Recorder, a: Operand, b: RecipeNodeId, root: RecipeNodeId) -> CorpusDoc {
        let whole = r.insert(Node::Union {
            members: editor_core::Bodies::spelled(vec![BodyRead::plain(a), b.into()]),
        });
        r.place_part(whole);
        CorpusDoc {
            name: "review_probe",
            about: "probe",
            edits: Some(r.edits),
            doc: r.doc,
            result: Some(whole),
            pin: None,
            bump: DocEdit::SetParam {
                node: root,
                slot: SlotId::RevolveAngle,
                value: full().into(),
                fresh: Vec::new(),
            },
            bump_root: root,
        }
    }
    fn show(tag: &str, cd: &CorpusDoc) -> Vec<String> {
        let ev = run(&cd.doc);
        let fails = crate::corpus::failures(&ev);
        if !fails.is_empty() {
            println!("PROBE {tag}: FAILS {fails:?}");
            return Vec::new();
        }
        let mut lines = Vec::new();
        for (_, rows, proofs) in proved_rows(&cd.doc, &ev) {
            for (row, proof) in rows.iter().zip(&proofs) {
                lines.push(format!("{:?} {:?} {}", row.relation, row.site, proof_words(proof)));
                if std::env::var_os("PROBE_CELLS").is_some() {
                    lines.push(format!("        cells {:?}", row.cells));
                }
            }
        }
        println!("PROBE {tag}:");
        for l in &lines {
            println!("    {l}");
        }
        lines
    }

    /// A half disc touching the axis: its caps are one kept plane. The copy spun in that plane.
    #[test]
    fn probe_half_turn_on_axis() {
        for (tag, angle) in [
            ("typed", crate::fixture::ang(std::f64::consts::PI)),
            ("turn/2", Formula::turn_over(2).expect("half")),
        ] {
            let mut r = Recorder::new();
            var(&mut r, "w", 0.5);
            var(&mut r, "h", 1.0);
            let zero = || Formula::zero(Dimension::Length);
            let first = ring(
                &mut r,
                [[zero(), zero()], [rd("w"), zero()], [rd("w"), rd("h")], [zero(), rd("h")]],
                angle.clone(),
            );
            let body = Operand::output(first, 0);
            let copy = placed_in(
                &mut r,
                &body.clone(),
                body,
                editor_core::Placed {
                    mates: Vec::new(),
                    values: [TargetAxis::X, TargetAxis::Y, TargetAxis::Z]
                        .into_iter()
                        .map(|ax| (Coord::slide(ax), Formula::zero(Dimension::Length)))
                        .chain([
                            (Coord::Spin(Some(TargetAxis::X)), Formula::zero(Dimension::Angle)),
                            (Coord::Spin(Some(TargetAxis::Y)), Formula::zero(Dimension::Angle)),
                            (Coord::Spin(Some(TargetAxis::Z)), Formula::turn_over(8).expect("eighth")),
                        ])
                        .collect(),
                },
            );
            let cd = finish(r, Operand::output(first, 0), copy, first);
            show(&format!("half_turn_on_axis {tag} spun Z"), &cd);
        }
    }

    /// Rung 1: a ring rested by a mate on an annulus typed by two heights.
    #[test]
    fn probe_mate_on_an_annulus() {
        use crate::fixture::plane;
        for h2 in [1.0, 1.1] {
            let mut r = Recorder::new();
            var(&mut r, "a", 0.25);
            var(&mut r, "w", 0.5);
            var(&mut r, "h", 1.0);
            var(&mut r, "h2", h2);
            var(&mut r, "g", 0.0);
            let at = |x: Formula, y: Formula| ProgramTarget::Point([x, y]);
            let first = crate::corpus::revolved(
                &mut r,
                vec![
                    ProgramStep::At([rd("a"), len(0.0)]),
                    ProgramStep::LineTo(at(rd("w"), len(0.0))),
                    ProgramStep::LineTo(at(rd("w"), rd("h"))),
                    ProgramStep::LineTo(at(rd("a"), rd("h2"))),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ],
            );
            let second = crate::corpus::revolved(
                &mut r,
                vec![
                    ProgramStep::At([rd("a"), rd("g")]),
                    ProgramStep::LineTo(at(rd("w"), rd("g"))),
                    ProgramStep::LineTo(at(rd("w"), len(0.5))),
                    ProgramStep::LineTo(at(rd("a"), len(0.5))),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ],
            );
            let placed = r.insert(crate::fixture::stood(BodyRead::plain(
                crate::fixture::body_read(&r.doc, second.body()),
            )));
            let on = plane(Operand::select(second.body(), vec![second.wall(&r, 1)]));
            let to = plane(Operand::select(first.body(), vec![first.wall(&r, 3)]));
            let applied = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                r.constrain(
                    placed,
                    crate::fixture::opposed(on, to),
                    vec![
                        (Coord::slide(TargetAxis::X), Formula::zero(Dimension::Length)),
                        (Coord::slide(TargetAxis::Z), Formula::zero(Dimension::Length)),
                        (Coord::SPIN, Formula::zero(Dimension::Angle)),
                    ],
                );
            }));
            if applied.is_err() {
                println!("PROBE mate_on_annulus h2={h2}: the mate edit did not apply");
                continue;
            }
            let cd = finish(r, first.body(), placed, first.revolve);
            show(&format!("mate_on_annulus h2={h2}"), &cd);
        }
    }
}
```

What they printed at 2ce089be:
- half_turn_on_axis typed: `SameOriented PlaneLadder unproven/Numeric/Mate(Plane)`; turn/2: `SameOriented PlaneLadder CarrierVerdict`. With the kept-plane mark (topo/src/one_record.rs:1230) removed, typed also reads `CarrierVerdict`.
- mate_on_annulus h2=1.0 (h and h2 two variables of one value): the pair reads `SameOpposite PlaneLadder SameConstruction`. h2=1.1: the mate edit does not apply (`Mate(SideUnevaluated … PoseRead { pose: Plane, fault: NotPlanar { carrier: Cone } })`).
Caveat on the second: wall indices 1 and 3 are the ones that worked for me by trial; I did not confirm them against the builder's ordering beyond the printed cells.
