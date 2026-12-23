//! NEVER MERGE. The certification sweep of the switch's deletion: each case
//! is one document over a narrow box (`ZZ_H` half-width, default eps/16),
//! driven with 8 leaves. `ZZ_CASE` is a case's index or its name
//! (`zz_list` prints both), `zz_case` drives it and prints where each node's
//! record parts from the witness's, and `zz_hist::zz_part` prints both
//! records around the parting.
//!
//! A case is built only when it is driven: `ZZ_SET=narrow` (the default) is
//! the list above, `ZZ_SET=every` that list with every variable singly,
//! `ZZ_SET=wide` the one at real widths, `ZZ_LEAVES` the leaf
//! budget (8), several cases go in one process as `ZZ_CASE='a;b'`, and `zz_vars` prints each wide case's boxed variables.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, unused)]
use crate::fixture::{self, Recorder, len};
use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, CancelToken, Dimension, Distribution, DocEdit, EvalOptions, Evaluation, Formula,
    FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, TargetAxis,
    UnitSym, VarId, VarName, evaluate,
};
use geom_core::{Interval, Sym, SymRules, Tol};
use std::collections::BTreeMap;
use std::sync::Arc;
type SI = Sym<Interval>;

fn uni(h: f64) -> Distribution {
    Distribution::Uniform { lo: -h, hi: h }
}
fn vars(doc: &ProfileDoc) -> Vec<(VarId, f64)> {
    doc.free_vars()
        .filter_map(|(id, p)| match *p {
            FreeVar::Continuous { value, .. } => Some((id, value)),
            _ => None,
        })
        .collect()
}
/// `doc` with the variables of `h` boxed at those half-widths and no other.
fn boxed_by(doc: &ProfileDoc, h: &BTreeMap<VarId, f64>) -> ProfileDoc {
    let mut d = doc.clone();
    for id in vars(doc).into_iter().map(|v| v.0) {
        let distribution = h.get(&id).map(|h| uni(*h));
        let held = d.free_vars().any(|(i, p)| {
            i == id
                && matches!(
                    p,
                    FreeVar::Continuous {
                        distribution: Some(_),
                        ..
                    }
                )
        });
        if distribution.is_none() && !held {
            continue;
        }
        d = d
            .apply(
                &DocEdit::SetVarDistribution {
                    var: editor_core::VarRef::Id(id),
                    distribution,
                },
                Tol::witness(),
            )
            .expect("distribution")
            .doc;
    }
    d
}
fn boxed(doc: &ProfileDoc, ids: &[VarId], h: f64) -> ProfileDoc {
    boxed_by(doc, &ids.iter().map(|i| (*i, h)).collect())
}
/// Each of `ids` boxed at `w` of its own value. A variable at zero has no
/// value to be relative to: it takes `w` of the smallest nonzero value of its
/// dimension in the document, or `w` itself where there is none.
fn relative(doc: &ProfileDoc, ids: &[VarId], w: f64) -> ProfileDoc {
    let all: Vec<(VarId, Dimension, f64)> = doc
        .free_vars()
        .filter_map(|(id, p)| match *p {
            FreeVar::Continuous { dim, value, .. } => Some((id, dim, value.abs())),
            _ => None,
        })
        .collect();
    let h = all
        .iter()
        .filter(|(id, ..)| ids.contains(id))
        .map(|(id, dim, v)| {
            let of = if *v > 0.0 {
                *v
            } else {
                let least = all
                    .iter()
                    .filter(|(_, d, v)| d == dim && *v > 0.0)
                    .map(|x| x.2)
                    .fold(f64::INFINITY, f64::min);
                if least.is_finite() { least } else { 1.0 }
            };
            (*id, w * of)
        })
        .collect();
    boxed_by(doc, &h)
}
fn declare(r: &mut Recorder, n: &'static str, dim: Dimension, value: f64, h: f64) {
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static(n),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim,
            value,
            display_unit: UnitSym::canonical_for(dim),
            distribution: (h > 0.0).then(|| uni(h)),
        }),
    });
}
fn p(n: &'static str) -> Formula {
    Formula::named(VarName::from_static(n), Dimension::Length)
}
/// What moves on the loft.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum M {
    Width,
    Height,
    Placement,
    Other,
    Nothing,
}
pub(crate) fn loft(m: M, arc: bool, h: f64, union: bool) -> ProfileDoc {
    let mut r = Recorder::new();
    let on = |x: M| if x == m { h } else { 0.0 };
    declare(&mut r, "w", Dimension::Length, 2.0, on(M::Width));
    declare(&mut r, "ht", Dimension::Length, 1.0, on(M::Height));
    declare(&mut r, "th", Dimension::Angle, 0.0, on(M::Placement));
    declare(&mut r, "o", Dimension::Length, 1.0, on(M::Other));
    let section = || {
        let top = ProgramTarget::Point([len(0.0), len(1.0)]);
        let third = if arc {
            ProgramStep::ArcTo(editor_core::ProgramArcData::Bulge {
                target: top,
                b: fixture::scl(0.4),
            })
        } else {
            ProgramStep::LineTo(top)
        };
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![
                ProgramStep::At([len(0.0), len(0.0)]),
                ProgramStep::LineTo(ProgramTarget::Point([p("w"), len(0.0)])),
                ProgramStep::LineTo(ProgramTarget::Point([p("w"), len(1.0)])),
                third,
                ProgramStep::LineTo(ProgramTarget::Start),
            ])],
            ids: Vec::new(),
            on: None,
        })
    };
    let a = r.insert(section());
    let b = r.insert(section());
    let l = r.insert(Node::Loft {
        first: a.into(),
        then: vec![editor_core::LoftSection {
            id: None,
            profile: b.into(),
            station: vec![editor_core::StationMove::Slide {
                along: editor_core::Axis3::Z,
                by: p("ht"),
            }],
        }],
        v_degree: Formula::count(1),
        first_id: None,
    });
    if m == M::Placement {
        r.in_world_by(
            l,
            fixture::turned_to(
                [5.0, 0.0, 0.0],
                &[(
                    TargetAxis::Z,
                    Formula::named(VarName::from_static("th"), Dimension::Angle),
                )],
            ),
        );
        r.assemble_world_copies();
    }
    if m == M::Other || union {
        let q = r.insert(Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon(fixture::square(10.0, 0.0, 0.5)).expect("sq")],
            ids: Vec::new(),
            on: None,
        }));
        let e = r.insert(Node::Extrude {
            profile: q.into(),
            distance: p("o"),
        });
        if union {
            let e = r.against(l, e, &editor_core::Frame::IDENTITY);
            r.insert(Node::Union {
                members: Bodies::spelled(vec![l.into(), e.into()]),
            });
        }
    }
    r.doc
}
type Build = Box<dyn Fn() -> ProfileDoc>;
type Cases = Vec<(String, Build)>;
fn put(out: &mut Cases, n: impl Into<String>, f: impl Fn() -> ProfileDoc + 'static) {
    out.push((n.into(), Box::new(f)));
}
/// A corpus document's sets of boxed variables: all, and up to four singly;
/// each singly in the `every` list (the narrow one, whole) and the wide one.
fn sets(name: &str, doc: &ProfileDoc) -> Vec<(String, Vec<VarId>)> {
    let ids: Vec<VarId> = vars(doc).iter().map(|x| x.0).collect();
    if ids.is_empty() {
        println!("NOVARS {name}");
        return vec![];
    }
    let mut out = vec![(format!("{name}#all{}", ids.len()), ids.clone())];
    if std::env::var("ZZ_SET").is_ok_and(|s| s != "narrow") {
        out.extend(
            ids.iter()
                .enumerate()
                .map(|(i, id)| (format!("{name}#v{i}"), vec![*id])),
        );
        return out;
    }
    let k = ids.len().min(4);
    for j in 0..k {
        let i = (2 * j + 1) * ids.len() / (2 * k);
        out.push((format!("{name}#v{i}"), vec![ids[i]]));
    }
    out
}
pub(crate) fn cases() -> Cases {
    if std::env::var("ZZ_SET").is_ok_and(|s| s == "wide") {
        wide()
    } else {
        narrow()
    }
}
fn narrow() -> Cases {
    let tol = Tol::witness();
    let h = std::env::var("ZZ_H")
        .ok()
        .and_then(|h| h.parse().ok())
        .unwrap_or(tol.eps() / 16.0);
    let mut out: Cases = vec![];
    for (n, m, a, u) in [
        ("loft_width", M::Width, false, false),
        ("loft_height", M::Height, false, false),
        ("loft_placed", M::Placement, false, false),
        ("loft_other", M::Other, false, false),
        ("arcloft_width", M::Width, true, false),
        ("arcloft_height", M::Height, true, false),
        ("arcloft_placed", M::Placement, true, false),
        ("arcloft_other", M::Other, true, false),
        ("loft_other_union", M::Other, false, true),
        ("arcloft_other_union", M::Other, true, true),
    ] {
        put(&mut out, n, move || loft(m, a, h, u));
    }
    let s = (1.0e-4 - 20.0 * tol.eps()) / 1.6e-4;
    put(&mut out, "plate_below_flip", move || {
        crate::m10_7_plate::plate(5.0e-5 * s, 1.0e-5 * s, tol).0
    });
    for study in crate::m10_9_pins_interval::measured_studies(tol) {
        let (name, by, at) = (
            study.name,
            study.certifies_at * tol.eps(),
            std::rc::Rc::new(study.at),
        );
        let at2 = at.clone();
        put(&mut out, format!("m10_9:{name}"), move || (*at)(by));
        put(&mut out, format!("m10_9:{name}/16"), move || {
            (*at2)(by / 16.0)
        });
    }
    put(&mut out, "slab_wide", || {
        crate::m10_3_driver_interval::slab(1.0, 0.25)
    });
    put(&mut out, "chamber", move || {
        crate::m10_3_r1_probes_interval::bounded_chamber(
            60.0 * tol.eps(),
            30.0 * tol.eps(),
            100.0 * tol.eps(),
        )
    });
    for d in [false, true] {
        put(&mut out, format!("boss_tilted_{d}"), move || {
            crate::m10_derived_frame_tilted_interval::boss_on_tilted(tol.eps(), d)
        });
    }
    for cd in crate::corpus::documents() {
        for (n, ids) in sets(cd.name, &cd.doc) {
            let doc = cd.doc.clone();
            put(&mut out, n, move || boxed(&doc, &ids, h));
        }
    }
    out
}
/// The list at real widths. `NAME~w` boxes each variable at `w` of its value;
/// `row:` and `study:` are the widths a test or a study itself drives.
fn wide() -> Cases {
    let tol = Tol::witness();
    let mut out: Cases = vec![];
    // `ZZ_W` replaces the two widths, as `1e-5,1e-6`.
    let widths: Vec<f64> = std::env::var("ZZ_W").map_or_else(
        |_| vec![1.0e-4, 1.0e-3],
        |w| w.split(',').map(|w| w.parse().unwrap()).collect(),
    );
    for cd in crate::corpus::documents() {
        for (n, ids) in sets(cd.name, &cd.doc) {
            for w in widths.clone() {
                let (doc, ids) = (cd.doc.clone(), ids.clone());
                put(&mut out, format!("{n}~{w:e}"), move || {
                    relative(&doc, &ids, w)
                });
            }
        }
    }
    type At = std::rc::Rc<dyn Fn(f64) -> ProfileDoc>;
    let mut studies: Vec<(&str, At)> = vec![];
    for study in crate::m10_9_pins_interval::measured_studies(tol) {
        let at = study.at;
        studies.push((study.name, std::rc::Rc::new(move |s| at(s))));
    }
    studies.push((
        "segment_boss",
        std::rc::Rc::new(move |s| crate::m10_10_r1_probes_interval::segment_boss(s, tol).0),
    ));
    studies.push((
        "split_bore_disc",
        std::rc::Rc::new(move |s| crate::m10_9_r1_probes_interval::split_bore_disc(s, tol).0),
    ));
    studies.push((
        "d_tab_literal",
        std::rc::Rc::new(move |s| crate::m10_10_r2_probes_interval::d_tab(s, false, tol).0),
    ));
    studies.push((
        "d_tab_param",
        std::rc::Rc::new(move |s| crate::m10_10_r2_probes_interval::d_tab(s, true, tol).0),
    ));
    studies.push((
        "r1_bracket",
        std::rc::Rc::new(move |s| {
            crate::m10_7_r1_probes_interval::bracket_pub(0.5e-3 * s, false, tol).0
        }),
    ));
    for (n, at) in studies {
        let a = at.clone();
        put(&mut out, format!("study:{n}@1"), move || a(1.0));
        for w in widths.clone() {
            let a = at.clone();
            put(&mut out, format!("{n}~{w:e}"), move || {
                let doc = a(1.0);
                let ids: Vec<VarId> = doc
                    .free_vars()
                    .filter(|(_, p)| {
                        matches!(
                            p,
                            FreeVar::Continuous {
                                distribution: Some(_),
                                ..
                            }
                        )
                    })
                    .map(|x| x.0)
                    .collect();
                relative(&doc, &ids, w)
            });
        }
    }
    for bore in [false, true] {
        use crate::gap_reads_a_cell_against_a_round_face as gap;
        let n = if bore { "bore" } else { "pin" };
        put(&mut out, format!("row:round_gap_{n} 1e-4"), move || {
            let (doc, wall, edge, _) = gap::round_wall(bore, gap::corner(bore));
            gap::gap_node(&doc, &wall, &edge).0
        });
    }
    for h in [1.0e-4, 1.0e-3, 1.0e-2, 5.0e-2, 0.1, 0.25] {
        for taken in [false, true] {
            put(
                &mut out,
                format!("row:slab taken={taken} {h:e}"),
                move || crate::a_taken_slab_over_a_box_is_never_refused_as_a_flip::slab(h, taken),
            );
        }
    }
    use crate::a_boxed_rectangle_certifies_over_its_box as rect;
    put(&mut out, "row:rect_pen 5e-2", || {
        rect::slab(0.05, rect::Form::PenTurns).0
    });
    put(&mut out, "row:rect_corners 5e-2", || {
        rect::slab(0.05, rect::Form::Corners).0
    });
    put(&mut out, "row:wall_normals 5e-2", || {
        crate::a_driven_leaf_holds_its_members_wall_normals::slab(false).0
    });
    for h in [1.0e-3, 1.0e-2, 5.0e-2] {
        put(&mut out, format!("row:two_param_plate {h:e}"), move || {
            crate::m10_3_driver_interval::two_param_plate(uni(h), uni(h))
        });
    }
    for h in [1.0e-3, 5.0e-2, 0.1] {
        put(
            &mut out,
            format!("row:three_param_plate {h:e}"),
            move || crate::read_door_cost_interval::three_parameter_plate(h),
        );
    }
    for h in [1.0e-3, 2.5e-2, 5.0e-2, 0.1, 0.2, 0.4] {
        put(&mut out, format!("row:tilted_cut {h:e}"), move || {
            crate::a_tilted_cut_is_read_through_the_door_interval::tilted_cut(0.5, h)
        });
    }
    put(&mut out, "row:tilted_cut_pocket 2e-1", || {
        crate::a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip::pruning_doc(
            -0.1,
            0.2,
            Some(0.2),
        )
    });
    for takers in [0, 1, 2] {
        put(
            &mut out,
            format!("row:gathered takers={takers} 1e-2"),
            move || crate::a_gather_records_its_gate_at_its_door::gathered(0.01, takers).0,
        );
    }
    for h in [1.0e-3, 5.0e-2] {
        use crate::m10_derived_frame_interval as frame;
        put(&mut out, format!("row:boss_derived {h:e}"), move || {
            frame::boss_on_widened_box(h).0
        });
        put(&mut out, format!("row:boss_authored {h:e}"), move || {
            frame::boss_on_widened_authored_frame(h).0
        });
        put(&mut out, format!("row:boss_lifted {h:e}"), move || {
            frame::transform_lifted_boss(h)
        });
        for d in [false, true] {
            put(
                &mut out,
                format!("row:boss_tilted derived={d} {h:e}"),
                move || crate::m10_derived_frame_tilted_interval::boss_on_tilted(h, d),
            );
        }
    }
    put(&mut out, "row:docm9_two_param_slab 1e-1", || {
        crate::docm9_range::two_param_slab()
    });
    put(&mut out, "row:web_plate 5e-2", || {
        crate::m10_6_r1_probes_interval::web_plate(1.0, uni(0.05)).0
    });
    put(&mut out, "row:neck 1e-3", || {
        crate::m10_6_r1_probes_interval::neck(0.3, 9, uni(1.0e-3)).0
    });
    put(&mut out, "row:stackup_slab 5e-2", || {
        crate::m10_4_stackup_interval::slab(0.05).0
    });
    put(&mut out, "row:channel_and_slider 5e-2", || {
        crate::m10_5_r1_probes_interval::channel_and_slider(0.05).0
    });
    put(&mut out, "row:planted_flip 2.5e-1", || {
        crate::m10_3_driver_interval::notch(0.0, 0.25)
    });
    out
}
/// The case `ZZ_CASE` names, by index or by name.
pub(crate) fn case() -> (usize, String, ProfileDoc) {
    let want = std::env::var("ZZ_CASE").expect("ZZ_CASE names a case");
    let mut all = cases();
    let i = want.parse().unwrap_or_else(|_| {
        all.iter()
            .position(|(n, _)| *n == want)
            .expect("a case's name")
    });
    let (name, build) = all.swap_remove(i);
    (i, name, build())
}
#[test]
fn zz_list() {
    for (i, (n, _)) in cases().iter().enumerate() {
        println!("CASE {i} {n}");
    }
}
#[test]
fn zz_vars() {
    for (i, (n, build)) in cases().iter().enumerate() {
        let doc = build();
        let boxed: Vec<String> = doc
            .free_vars()
            .filter_map(|(id, p)| match p {
                FreeVar::Continuous {
                    value,
                    distribution: Some(d),
                    ..
                } => Some(format!(
                    "{}={value:e} {d:?}",
                    doc.var_name(id)
                        .map_or_else(String::new, |n| format!("{n:?}"))
                )),
                _ => None,
            })
            .collect();
        let mut hash = std::hash::DefaultHasher::new();
        std::hash::Hash::hash(&format!("{doc:?}"), &mut hash);
        println!(
            "VARS {i} {n} {:016x} {} {}",
            std::hash::Hasher::finish(&hash),
            boxed.len(),
            boxed.iter().take(6).cloned().collect::<Vec<_>>().join("; ")
        );
    }
}

fn hist<'a>(it: impl Iterator<Item = &'a str>) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for p in it {
        *m.entry(p.to_owned()).or_default() += 1;
    }
    m
}

#[test]
fn zz_case() {
    let all = cases();
    for want in std::env::var("ZZ_CASE")
        .expect("ZZ_CASE names cases")
        .split(';')
    {
        let i = want
            .parse()
            .unwrap_or_else(|_| all.iter().position(|(n, _)| n == want).expect("a case"));
        println!("== {want}");
        one(i, &all[i].0, &all[i].1());
        println!("== end");
    }
}
/// One case: its drive's row, and each node that parts, escalates or fails.
fn one(i: usize, name: &str, doc: &ProfileDoc) {
    let tol = Tol::witness();
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let t = std::time::Instant::now();
    let v = drive(
        doc,
        &analyzed,
        &DriveConfig {
            max_leaves: std::env::var("ZZ_LEAVES").map_or(8, |n| n.parse().unwrap()),
            parallel: false,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        tol,
    );
    let secs = t.elapsed().as_secs_f64();
    match v {
        Err(e) => println!(
            "ROW {i}|{name}|DRIVE-ERR|{}|{secs:.1}",
            format!("{e:?}").chars().take(300).collect::<String>()
        ),
        Ok(v) => {
            let r = v.receipt();
            let why = v
                .refused()
                .first()
                .map(|l| {
                    format!("{:?}", l.reason)
                        .chars()
                        .take(500)
                        .collect::<String>()
                })
                .unwrap_or_default();
            println!(
                "ROW {i}|{name}|c{} r{} s{}|{why}|{secs:.1}",
                r.certified, r.refused, r.splits
            );
            println!(
                "MASS {i}|{name}|{:?}|{:?}|{:?}",
                v.accounting().certified,
                v.accounting().refused,
                hist(
                    v.refused()
                        .iter()
                        .map(|l| format!("{:?}", l.reason))
                        .collect::<Vec<_>>()
                        .iter()
                        .map(|s| s.split([' ', '{']).next().unwrap())
                )
            );
            if r.refused > 0 {
                let opts = EvalOptions {
                    param_box: Some(Arc::new(ParamBox::of(&analyzed))),
                    ..EvalOptions::default()
                };
                let w: Evaluation<f64> =
                    evaluate(doc, None, &CancelToken::new(), &EvalOptions::default(), tol);
                geom_core::sym::with_session_rules(
                    DriveConfig::default().symbolic.budget(),
                    SymRules::shipped(),
                    || {
                        let ev: Evaluation<SI> =
                            evaluate(doc, None, &CancelToken::new(), &opts, tol);
                        for id in &ev.order {
                            let (a, b) = (w.result(*id), ev.result(*id));
                            let ea = a
                                .and_then(|r| r.escalations())
                                .map(|v| hist(v.iter().map(|e| e.predicate())))
                                .unwrap_or_default();
                            let eb = b
                                .and_then(|r| r.escalations())
                                .map(|v| hist(v.iter().map(|e| e.predicate())))
                                .unwrap_or_default();
                            let (va, vb) =
                                (a.and_then(|r| r.verdicts()), b.and_then(|r| r.verdicts()));
                            let part = va.zip(vb).and_then(|(x, y)| {
                                let c = x.iter().zip(y.iter()).take_while(|(p, q)| p == q).count();
                                (c < x.len().max(y.len())).then(|| {
                                    format!(
                                        "{c}: {:?} | {:?}",
                                        x.iter().nth(c).map(|v| (v.predicate, v.sign)),
                                        y.iter().nth(c).map(|v| (v.predicate, v.sign))
                                    )
                                })
                            });
                            if let Some(e) = b
                                .and_then(|r| r.escalations())
                                .and_then(|v| v.iter().next().map(|e| format!("{e:?}")))
                            {
                                println!(
                                    "   ESC {i} {id:?} {}",
                                    e.chars().take(900).collect::<String>()
                                );
                            }
                            let err = ev.node_error(*id).map(|e| {
                                format!("{:?}", e.kind)
                                    .chars()
                                    .take(300)
                                    .collect::<String>()
                            });
                            if !ea.is_empty() || !eb.is_empty() || part.is_some() || err.is_some() {
                                println!(
                                    "   NODE {i} {:?} esc_f64 {ea:?} esc_box {eb:?} part {part:?} err {err:?}",
                                    doc.node(*id).map(|n| format!("{n:?}")
                                        .chars()
                                        .take(12)
                                        .collect::<String>())
                                );
                            }
                        }
                    },
                );
            }
        }
    }
}
/// The case's own build at `f64` at the box's low end, middle and high end:
/// each node's verdicts, and where the ends part from the middle.
#[test]
fn zz_ends() {
    let tol = Tol::witness();
    let (_, name, doc) = case();
    let run = |t: f64| {
        let mut d = doc.clone();
        let vs: Vec<(VarId, f64)> = doc
            .free_vars()
            .filter_map(|(id, p)| match p {
                FreeVar::Continuous { value, distribution: Some(Distribution::Uniform { lo, hi }), .. } => {
                    Some((id, *value + if t < 0.0 { -t * *lo } else { t * *hi }))
                }
                _ => None,
            })
            .collect();
        for (id, v) in vs {
            println!("  at {t}: {:?} = {v}", doc.var_name(id));
            d = d
                .apply(&DocEdit::SetVarValue { var: editor_core::VarRef::Id(id), value: editor_core::FreeValue::Continuous(v) }, tol)
                .expect("value")
                .doc;
        }
        evaluate::<f64>(&d, None, &CancelToken::new(), &EvalOptions::default(), tol)
    };
    let mid = run(0.0);
    for (id, _) in doc.free_vars().filter(|(_, p)| matches!(p, FreeVar::Continuous { distribution: Some(Distribution::Uniform { .. }), .. })) {
        println!("  at VAR {}", editor_core::test_support::var_text(&doc.spoken_var(id)));
        for n in &mid.order {
            let d = doc.node(*n).map(|n| format!("{n:?}")).unwrap_or_default();
            if d.contains(&format!("{id:?}")) { println!("  at IN {n:?} {}", d.chars().take(1500).collect::<String>()); }
        }
    }
    for t in [-1.0, -0.5, 0.5, 1.0] {
        let ev = run(t);
        for id in &mid.order {
            let v = |e: &Evaluation<f64>| e.result(*id).and_then(|r| r.verdicts()).map(|v| v.iter().map(|x| (x.predicate, x.sign)).collect::<Vec<_>>());
            let (a, b) = (v(&mid), v(&ev));
            let esc = ev.result(*id).and_then(|r| r.escalations()).map_or(0, |e| e.len());
            let err = ev.node_error(*id).map(|e| format!("{:?}", e.kind).chars().take(200).collect::<String>());
            let at = a.as_ref().zip(b.as_ref()).and_then(|(a, b)| {
                let c = a.iter().zip(b).take_while(|(p, q)| p == q).count();
                (c < a.len().max(b.len())).then(|| format!("{c}: {:?} | {:?} len {} {}", a.get(c), b.get(c), a.len(), b.len()))
            });
            if at.is_some() || err.is_some() || esc > 0 {
                println!("ENDS {name} t={t} {:?} part {at:?} esc {esc} err {err:?}", doc.node(*id).map(|n| format!("{n:?}").chars().take(16).collect::<String>()));
            }
        }
        println!("ENDS {name} t={t} done");
    }
}

/// A unit cube cut by a plane through `(0.5, 1, 0.5)` whose normal leans
/// `slope` in x and `lean` radians in z off the wall `y = 1`: the wall's
/// section edge is cut at a sine of about `√(slope² + lean²)`, and one end
/// of the slope is a length that moves by `± half`.
fn shallow_cut(slope: f64, lean: f64, half: f64) -> ProfileDoc {
    use crate::fixture::{against, desc, insert};
    use editor_core::{BodyRead, Operand};
    let mut r = Recorder::new();
    declare(&mut r, "m", Dimension::Length, -1.5 * slope, half);
    let (doc, p_) = insert(
        r.doc,
        Node::Profile(desc(vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]])),
    );
    let (doc, stock) = insert(doc, Node::Extrude { profile: p_.into(), distance: len(1.0) });
    let (doc, q) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr([
                [len(-1.5), p("m")],
                [len(1.5), len(1.5 * slope)],
                [len(1.5), len(3.0)],
                [len(-1.5), len(3.0)],
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, tool) = insert(doc, Node::Extrude { profile: q.into(), distance: len(4.0) });
    // Turned about x, then the tool's middle put on the wall's centre.
    let (s, c) = lean.sin_cos();
    let mid = [0.0, -2.0 * s, 2.0 * c];
    let at = [0.5 - mid[0], 1.0 - mid[1], 0.5 - mid[2]];
    let frame = editor_core::Frame::rotate_then_translate([1.0, 0.0, 0.0], lean, at, geom_core::Band::linear(geom_core::Tol::witness()).expect("a band")).expect("a frame");
    let (doc, placed) = against(doc, stock, tool, &frame);
    let (doc, _) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(stock)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
        },
    );
    doc
}
#[test]
fn zz_shallow() {
    // (slope, lean, half)
    for case in std::env::var("ZZ_SHALLOW").unwrap().split(';') {
        let v: Vec<f64> = case.split(',').map(|x| x.parse().unwrap()).collect();
        one(0, &format!("shallow {case}"), &shallow_cut(v[0], v[1], v[2]));
    }
}
