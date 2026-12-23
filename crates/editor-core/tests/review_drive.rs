use crate::fixture::{insert, len, slid, step};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, RefusalReason, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand,
    ProfileDoc, ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;
fn uniform(w: f64) -> Distribution { Distribution::Uniform { lo: -w, hi: w } }
/// The cut, and the pocket under it where `roof` is given.
fn tilt_doc(lift: f64, half: f64, hole: bool, band: bool) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("boxfinish-m20-pruning", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("lift"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: lift,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let lift = || Formula::named(VarName::from_static("lift"), Dimension::Length);
    let (doc, p) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: {
                let mut l = vec![LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).unwrap()];
                if hole {
                    l.push(LoopProgram::circle(0.5, 0.45, 0.4).unwrap());
                }
                l
            },
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, stock) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
        },
    );
    let (doc, q) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![if band {
                let up = |v: f64| Formula::add(lift(), len(v)).unwrap();
                LoopProgram::polygon_expr([
                    [len(-1.0), lift()],
                    [len(2.0), up(0.9)],
                    [len(2.0), up(1.2)],
                    [len(-1.0), up(0.3)],
                ])
            } else { LoopProgram::polygon_expr([
                [len(-1.0), lift()],
                [len(2.0), len(0.9)],
                [len(2.0), len(3.0)],
                [len(-1.0), len(3.0)],
            ])}],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, tool) = insert(
        doc,
        Node::Extrude {
            profile: q.into(),
            distance: len(3.0),
        },
    );
    let (doc, placed) = slid(doc, stock, tool, [0.0, 0.0, -1.0]);
    let (doc, _cut) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(stock)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
        },
    );
    doc
}

fn go(lift: f64, half: f64, band: bool) {
    let doc = tilt_doc(lift, half, true, band);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let lanes = editor_core::test_support::lanes_at_the_nominal(&doc, &analyzed, &DriveConfig::default(), Tol::witness());
    match &lanes {
        Ok(l) => println!("at the nominal the lanes part: {}", l.first.is_some()),
        Err(e) => println!("lanes: {:.300}", format!("{e:?}")),
    }
    let config = DriveConfig { max_leaves: 2, ..DriveConfig::default() };
    match drive(&doc, &analyzed, &config, &editor_core::Stop::default(), Tol::witness()) {
        Ok(v) => {
            let r = v.receipt();
            println!("lift {lift} half {half:e} band {band}: certified {} refused {} splits {}", r.certified, r.refused, r.splits);
            for l in v.refused() { println!("   refused: {:.300}", format!("{:?}", l.reason)); }
        }
        Err(e) => println!("lift {lift} half {half:e}: {:.300}", format!("{e:?}")),
    }
}
#[test]
fn p_tilt_a() { go(0.9, 1e-3, false); }
#[test]
fn p_tilt_b() { go(0.1, 1e-3, true); }
#[test]
fn p_tilt_c() { go(0.1, 1e-6, true); }
#[test]
fn p_tilt_d() { go(0.9, 1e-6, false); }

#[test]
fn p_lane_counts() {
    use crate::corpus as c;
    for d in [
        c::die_tool::document(),
        c::boss::document(),
    ] {
        let doc = crate::lanes::driven(&d.doc);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let l = editor_core::test_support::lanes_at_the_nominal(&doc, &analyzed, &DriveConfig::default(), Tol::witness()).unwrap();
        let n = |v: &editor_core::VerdictVector| format!("{v:?}").matches("bool_pair_gap").count();
        println!("{}: f64 {} box {}", d.name, n(&l.vectors[0]), n(&l.vectors[1]));
    }
}
