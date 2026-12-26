//! Review probe of the open-question rule: documents whose witness leaves
//! a question open, what a drive over a small box answers for them, and the
//! open questions of the corpus by site. Prints and asserts nothing.
#![allow(clippy::all, clippy::pedantic, dead_code, unused_imports)]

#[path = "../blocks/mod.rs"]
mod blocks;
#[path = "../corpus/mod.rs"]
mod corpus;
#[path = "../fixture/mod.rs"]
mod fixture;

use corpus::revolved;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive, witness_options};
use editor_core::{
    Bodies, BodyRead, Dimension, Distribution, DocEdit, Evaluation, Formula, FreeVar, LoopProgram,
    Node, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId,
    TargetAxis, UnitSym, VarName,
};
use fixture::{Recorder, len, len2, scl, turned_to};
use geom_core::Tol;
use std::collections::BTreeMap;

/// The open questions of each node of the witness, by site.
pub fn open_at(ev: &Evaluation<f64>) -> Vec<String> {
    let unanswered = geom_core::k_stats::DoorRead::Unanswered.erased();
    let mut out = Vec::new();
    for &id in &ev.order {
        let (verdicts, marks) = match ev.stand(id) {
            Ok(s) => (s.verdicts().to_vec(), s.marks().to_vec()),
            Err(_) => match ev.node_error(id) {
                Some(e) => (e.verdicts.to_vec(), e.marks.to_vec()),
                None => continue,
            },
        };
        let mut n: BTreeMap<&str, usize> = BTreeMap::new();
        for m in &marks {
            if let Some((read, _)) = m.candidate() {
                if !read.answered() {
                    *n.entry(m.site.name).or_default() += 1;
                }
            }
        }
        let u = verdicts.iter().filter(|v| v.predicate == unanswered).count();
        if u > 0 {
            n.insert("UNANSWERED", u);
        }
        if !n.is_empty() {
            out.push(format!("{id:?}:{n:?}"));
        }
    }
    out
}

pub fn answer(name: &str, doc: &ProfileDoc, max_leaves: usize) {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let stop = editor_core::Stop::default();
    let ev = editor_core::test_support::evaluate::<f64>(
        doc,
        None,
        &stop.cancel,
        &witness_options(&analyzed, &stop),
        Tol::witness(),
    );
    let failed: Vec<String> = (ev.order.iter())
        .filter_map(|&id| ev.usable(id).err().map(|e| (id, e)))
        .map(|(id, e)| {
            let why = ev.node_error(id).map(|e| e.kind_spoken(doc, &ev).to_string());
            format!("{e:?} {why:?}").chars().take(400).collect()
        })
        .collect();
    println!("== {name}\n   witness open {:?}  failed {failed:?}", open_at(&ev));
    if std::env::var_os("RV_DUMP").is_some() {
        for &id in &ev.order {
            let Ok(st) = ev.stand(id) else { continue };
            if !st.marks().iter().any(|m| m.candidate().is_some_and(|(r, _)| !r.answered())) {
                continue;
            }
            let mut n: BTreeMap<String, usize> = BTreeMap::new();
            for m in st.marks().iter() {
                *n.entry(format!("mark {} {:?}", m.site.name, m.candidate().map(|c| c.0))).or_default() += 1;
            }
            for v in st.verdicts().iter() {
                *n.entry(format!("{:?} {:?}", v.predicate, v.sign)).or_default() += 1;
            }
            println!("   DUMP {n:#?}");
        }
    }
    let config = DriveConfig { max_leaves, ..DriveConfig::default() };
    let t = std::time::Instant::now();
    match drive(doc, &analyzed, &config, &stop, Tol::witness()) {
        Ok(v) => {
            let why: Vec<String> = (v.refused().iter().take(3))
                .map(|l| format!("{:?}", l.reason).chars().take(500).collect())
                .collect();
            println!(
                "   DRIVE certified {} refused {} {why:?} [{:?}]",
                v.certified().len(),
                v.refused().len(),
                t.elapsed()
            );
        }
        Err(e) => println!("   DRIVE REFUSES: {e} [{:?}]", t.elapsed()),
    }
}

pub fn var(r: &mut Recorder, name: &'static str, value: f64, half: f64) -> Formula {
    let name = VarName::from_static(name);
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
        }),
    });
    Formula::named(name, Dimension::Length)
}

pub fn pts(r: &mut Recorder, points: Vec<[Formula; 2]>) -> RecipeNodeId {
    let mut points = points.into_iter();
    let first = points.next().unwrap();
    let chain = std::iter::once(ProgramStep::Start(first))
        .chain(points.map(|p| ProgramStep::LineTo(ProgramTarget::Point(p))))
        .chain([ProgramStep::LineTo(ProgramTarget::Start)])
        .collect();
    revolved(r, chain).revolve
}

/// A rod of radius `rad` about its own y, from `lo` to `hi`.
pub fn rod(r: &mut Recorder, rad: Formula, lo: f64, hi: Formula) -> RecipeNodeId {
    let zero = || Formula::zero(Dimension::Length);
    pts(r, vec![[zero(), len(lo)], [rad.clone(), len(lo)], [rad, hi.clone()], [zero(), hi]])
}

/// A torus about its own y.
pub fn donut(r: &mut Recorder, big: Formula, small: Formula) -> RecipeNodeId {
    let zero = Formula::zero(Dimension::Length);
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Circle { centre: [big, zero], radius: small }.into()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(fixture::revolve_about(
        profile,
        (0.0, 0.0),
        fixture::along_y(),
        fixture::ang(std::f64::consts::TAU),
    ))
}

pub fn ball(r: &mut Recorder, rad: f64) -> RecipeNodeId {
    revolved(
        r,
        vec![
            ProgramStep::Start(len2([0.0, -rad])),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([0.0, rad])),
                b: scl(1.0),
            }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    )
    .revolve
}

pub fn union(r: &mut Recorder, a: RecipeNodeId, b: RecipeNodeId) -> RecipeNodeId {
    r.insert(Node::Union { members: Bodies::spelled(vec![a.into(), b.into()]) })
}

pub fn cut(r: &mut Recorder, a: RecipeNodeId, b: RecipeNodeId) -> RecipeNodeId {
    r.insert(Node::Subtract { from: a.into(), tool: b.into() })
}

/// The flange: a hub on a disc with a concave fillet of radius `f` between
/// them, revolved about y, its disc `t` thick.
pub fn flange(r: &mut Recorder, t: Formula) -> RecipeNodeId {
    let at = |x: f64, y: f64| ProgramTarget::Point(len2([x, y]));
    let zero = || Formula::zero(Dimension::Length);
    revolved(
        r,
        vec![
            ProgramStep::Start([zero(), Formula::neg(t.clone()).unwrap()]),
            ProgramStep::LineTo(ProgramTarget::Point([len(3.0), Formula::neg(t).unwrap()])),
            ProgramStep::LineTo(at(3.0, 0.0)),
            // The fillet, centre (1.5, 0.5), from (1.5, 0) to (1, 0.5).
            ProgramStep::Toward { dx: scl(-1.0), dy: scl(0.0) },
            ProgramStep::Fillet(len(0.5)),
            ProgramStep::Toward { dx: scl(0.0), dy: scl(1.0) },
            ProgramStep::FarEndTo(len2([1.0, 2.0])),
            ProgramStep::LineTo(at(0.0, 2.0)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    )
    .revolve
}

/// A square plate under the floor, `t` thick.
pub fn plate(r: &mut Recorder, t: Formula) -> RecipeNodeId {
    let zero = || Formula::zero(Dimension::Length);
    pts(r, vec![[zero(), Formula::neg(t.clone()).unwrap()], [len(4.0), Formula::neg(t).unwrap()], [len(4.0), zero()], [zero(), zero()]])
}

/// A peg of radius 0.5 and height `t` whose top edge is rounded by 0.2.
pub fn peg(r: &mut Recorder, t: Formula, round: f64) -> RecipeNodeId {
    let zero = || Formula::zero(Dimension::Length);
    revolved(
        r,
        vec![
            ProgramStep::Start([zero(), zero()]),
            ProgramStep::LineTo(ProgramTarget::Point([len(0.5), zero()])),
            ProgramStep::Toward { dx: scl(0.0), dy: scl(1.0) },
            ProgramStep::Fillet(len(round)),
            ProgramStep::Toward { dx: scl(-1.0), dy: scl(0.0) },
            ProgramStep::FarEndTo([zero(), t]),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    )
    .revolve
}

/// A disc of radius 1 and thickness 0.5 whose top edge is rounded by 0.1.
pub fn rounded_disc(r: &mut Recorder, t: Formula) -> RecipeNodeId {
    let zero = || Formula::zero(Dimension::Length);
    revolved(
        r,
        vec![
            ProgramStep::Start([zero(), Formula::neg(t.clone()).unwrap()]),
            ProgramStep::LineTo(ProgramTarget::Point([len(1.0), Formula::neg(t).unwrap()])),
            ProgramStep::Toward { dx: scl(0.0), dy: scl(1.0) },
            ProgramStep::Fillet(len(0.1)),
            ProgramStep::Toward { dx: scl(-1.0), dy: scl(0.0) },
            ProgramStep::FarEndTo([zero(), zero()]),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    )
    .revolve
}

pub fn put(r: &mut Recorder, b: RecipeNodeId, at: [f64; 3], turn: &[(TargetAxis, f64)]) -> RecipeNodeId {
    let turn: Vec<_> = turn.iter().map(|&(a, by)| (a, fixture::ang(by))).collect();
    r.in_world_by(b, turned_to(at, &turn))
}

type Scene = (&'static str, fn(&mut Recorder, f64));

pub fn scenes() -> Vec<Scene> {
    vec![
        ("donut, rod in its hole off its axis: union", |r, h| {
            let v = var(r, "v", 1.5, h);
            let d = donut(r, len(3.0), len(1.0));
            let p = rod(r, len(0.5), -2.0, v);
            let (d, p) = (put(r, d, [0.0; 3], &[]), put(r, p, [0.4, 0.0, 0.0], &[]));
            union(r, d, p);
        }),
        ("donut, ball in its hole off its axis: union", |r, h| {
            let v = var(r, "v", 1.0, h);
            let d = donut(r, len(3.0), v);
            let p = ball(r, 0.75);
            let (d, p) = (put(r, d, [0.0; 3], &[]), put(r, p, [0.4, 0.0, 0.0], &[]));
            union(r, d, p);
        }),
        ("two links of a chain: union", |r, h| {
            let v = var(r, "v", 0.5, h);
            let d = donut(r, len(3.0), v);
            let p = donut(r, len(3.0), len(0.5));
            let q = put(r, p, [3.0, 0.0, 0.0], &[(TargetAxis::X, std::f64::consts::FRAC_PI_2)]);
            let d = put(r, d, [0.0; 3], &[]);
            union(r, d, q);
        }),
        ("flange with a filleted hub, a bolt hole beside the fillet, v its thickness: cut", |r, h| {
            let v = var(r, "v", 0.5, h);
            let f = flange(r, v);
            let p = rod(r, len(0.2), -2.0, len(1.0));
            let (f, p) = (put(r, f, [0.0; 3], &[]), put(r, p, [1.3, 0.0, 1.3], &[]));
            cut(r, f, p);
        }),
        ("flange, v the hole's radius: cut", |r, h| {
            let v = var(r, "v", 0.2, h);
            let f = flange(r, len(0.5));
            let p = rod(r, v, -2.0, len(1.0));
            let (f, p) = (put(r, f, [0.0; 3], &[]), put(r, p, [1.3, 0.0, 1.3], &[]));
            cut(r, f, p);
        }),
        ("flange, the hole far from the fillet (control): cut", |r, h| {
            let v = var(r, "v", 0.2, h);
            let f = flange(r, len(0.5));
            let p = rod(r, v, -2.0, len(1.0));
            let (f, p) = (put(r, f, [0.0; 3], &[]), put(r, p, [2.2, 0.0, 0.0], &[]));
            cut(r, f, p);
        }),
        ("mug: a ring handle through a rod's wall: union", |r, h| {
            let v = var(r, "v", 2.0, h);
            let d = donut(r, len(1.0), len(0.2));
            let p = rod(r, len(1.5), -2.0, v);
            let q = put(r, d, [1.5, 0.0, 0.0], &[(TargetAxis::X, std::f64::consts::FRAC_PI_2)]);
            let p = put(r, p, [0.0; 3], &[]);
            union(r, p, q);
        }),
        ("Q1 unlike links hooked, thin, apart: union", |r, h| {
            let v = var(r, "v", 0.25, h);
            let d = donut(r, len(1.0), v);
            let p = donut(r, len(1.0), len(0.3));
            let q = put(r, p, [1.0, 0.0, 0.0], &[(TargetAxis::X, std::f64::consts::FRAC_PI_2)]);
            let d = put(r, d, [0.0; 3], &[]);
            union(r, d, q);
        }),
        ("Q1 unlike rings side by side on parallel axes, apart: union", |r, h| {
            let v = var(r, "v", 0.25, h);
            let d = donut(r, len(1.0), v);
            let p = donut(r, len(1.0), len(0.3));
            let (d, p) = (put(r, d, [0.0; 3], &[]), put(r, p, [2.0, 0.0, 2.0], &[]));
            union(r, d, p);
        }),
        ("Q1 a small ring inside a big one, off its axis: union", |r, h| {
            let v = var(r, "v", 0.25, h);
            let d = donut(r, len(3.0), len(0.5));
            let p = donut(r, len(1.0), v);
            let (d, p) = (put(r, d, [0.0; 3], &[]), put(r, p, [0.4, 0.0, 0.0], &[]));
            union(r, d, p);
        }),
        ("Q1 a cone in a ring's hole, off its axis: union", |r, h| {
            let v = var(r, "v", 1.0, h);
            let zero = || Formula::zero(Dimension::Length);
            let d = donut(r, len(3.0), v);
            let p = pts(r, vec![[zero(), len(-1.3)], [len(0.6), len(-1.3)], [len(0.3), len(1.4)], [zero(), len(1.4)]]);
            let (d, p) = (put(r, d, [0.0; 3], &[]), put(r, p, [0.4, 0.0, 0.0], &[]));
            union(r, d, p);
        }),
        ("Q3 two rounded pegs, diagonal, on one plate: union", |r, h| {
            let v = var(r, "v", 1.0, h);
            let plate = plate(r, len(0.5));
            let (p, q) = (peg(r, v, 0.2), peg(r, len(0.9), 0.15));
            let plate = put(r, plate, [0.0; 3], &[]);
            let (p, q) = (put(r, p, [0.0; 3], &[]), put(r, q, [0.8, 0.0, 0.8], &[]));
            let u = union(r, plate, p);
            union(r, u, q);
        }),
        ("Q3 two rounded pegs, diagonal, no plate: union", |r, h| {
            let v = var(r, "v", 1.0, h);
            let (p, q) = (peg(r, v, 0.2), peg(r, len(0.9), 0.15));
            let (p, q) = (put(r, p, [0.0; 3], &[]), put(r, q, [0.8, 0.0, 0.8], &[]));
            union(r, p, q);
        }),
        ("Q3 a rounded boss beside a countersink: cut", |r, h| {
            let v = var(r, "v", 0.5, h);
            let zero = || Formula::zero(Dimension::Length);
            let f = flange(r, v);
            // A hole of radius v, sunk at the top to 0.4.
            let p = pts(r, vec![[zero(), len(-2.0)], [len(0.1), len(-2.0)], [len(0.1), len(-0.25)], [len(0.4), len(0.05)], [zero(), len(0.05)]]);
            let (f, p) = (put(r, f, [0.0; 3], &[]), put(r, p, [1.36, 0.0, 1.36], &[]));
            cut(r, f, p);
        }),
        ("Q3 a rounded plug's rim beside a drilled hole: cut", |r, h| {
            let v = var(r, "v", 0.5, h);
            let f = rounded_disc(r, v);
            let p = rod(r, len(0.1), -2.0, len(1.0));
            let (f, p) = (put(r, f, [0.0; 3], &[]), put(r, p, [0.55, 0.0, 0.55], &[]));
            cut(r, f, p);
        }),
        ("Q3 fixed: a donut and a rod that read no variable, beside a rod that does", |r, h| {
            let v = var(r, "v", 1.5, h);
            let d = donut(r, len(3.0), len(1.0));
            let p = rod(r, len(0.5), -2.0, len(1.5));
            let (d, p) = (put(r, d, [0.0; 3], &[]), put(r, p, [0.4, 0.0, 0.0], &[]));
            union(r, d, p);
            let w = rod(r, len(0.5), -2.0, v);
            put(r, w, [9.0, 0.0, 0.0], &[]);
        }),
        ("coincident: a rod and a longer one on the same wall: union", |r, h| {
            let v = var(r, "v", 2.0, h);
            let p = rod(r, len(0.5), -1.0, len(1.0));
            let q = rod(r, len(0.5), -1.0, v);
            let (p, q) = (put(r, p, [0.0; 3], &[]), put(r, q, [0.0; 3], &[]));
            union(r, p, q);
        }),
        ("coincident: a flange's own hole filled: cut then union", |r, h| {
            let v = var(r, "v", 0.2, h);
            let f = flange(r, len(0.5));
            let p = rod(r, v.clone(), -0.5, len(0.0));
            let (f, p) = (put(r, f, [0.0; 3], &[]), put(r, p, [2.2, 0.0, 0.0], &[]));
            let c = cut(r, f, p);
            union(r, c, p);
        }),
        ("coincident: a ball and the same ball: union", |r, h| {
            let v = var(r, "v", 2.0, h);
            let p = ball(r, 0.75);
            let q = ball(r, 0.75);
            let (p, q) = (put(r, p, [0.0; 3], &[]), put(r, q, [0.0; 3], &[]));
            let u = union(r, p, q);
            let w = rod(r, len(0.5), -1.0, v);
            let w = put(r, w, [5.0, 0.0, 0.0], &[]);
            union(r, u, w);
        }),
        ("donut, a rod across its hole: union", |r, h| {
            let v = var(r, "v", 1.5, h);
            let d = donut(r, len(3.0), len(1.0));
            let p = rod(r, len(0.5), -1.5, v);
            let q = put(r, p, [0.0; 3], &[(TargetAxis::X, 0.3)]);
            let d = put(r, d, [0.0; 3], &[]);
            union(r, d, q);
        }),
    ]
}

fn leaves() -> usize {
    std::env::var("RV_LEAVES").map_or(4, |v| v.parse().unwrap())
}

fn halves() -> Vec<f64> {
    std::env::var("RV_HALF").map_or(vec![1e-6, 1e-3], |v| v.split(',').map(|x| x.parse().unwrap()).collect())
}

#[test]
fn scenes_driven() {
    let only = std::env::var("RV_ONLY").unwrap_or_default();
    for (name, scene) in scenes() {
        if !only.split('|').any(|o| name.contains(o)) {
            continue;
        }
        for half in halves() {
            let mut r = Recorder::new();
            scene(&mut r, half);
            answer(&format!("{name} ± {half:e}"), &r.doc, leaves());
        }
    }
}

#[test]
fn corpus_witnesses() {
    let stop = editor_core::Stop::default();
    let mut docs = corpus::documents();
    docs.extend(corpus::stage6_beside_the_registry());
    for d in docs {
        let analyzed = analyzed_box(&d.doc, &AnalysisPolicy::default());
        let ev = editor_core::test_support::evaluate::<f64>(
            &d.doc,
            None,
            &stop.cancel,
            &witness_options(&analyzed, &stop),
            Tol::witness(),
        );
        println!("{:<28} {} nodes, open {:?}", d.name, ev.order.len(), open_at(&ev));
    }
}

/// What the reader door leaves of an inner question that ended on no margin.
mod doors {
    use geom_core::Sign;
    use geom_core::k_stats::{self, AttemptEnd, CandidateRead, DoorRead, Ended, SearchSite};
    const SITE: SearchSite = SearchSite::new("rv", "the planted candidates");
    geom_core::decisions! {
        pub enum Rv { Inner, Outer }
    }
    fn inner() -> Result<Sign, ()> {
        k_stats::ask_in_turn(
            Rv::Inner,
            [()],
            |()| Err::<k_stats::Answered<Sign, ()>, ()>(()),
            |_| Ok(AttemptEnd::Unread),
        )
        .map(|a| a.answer)
    }
    fn open(work: impl FnOnce()) -> (usize, usize) {
        let b = k_stats::Bracket::open();
        work();
        let r = b.finish();
        let u = DoorRead::Unanswered.erased();
        (
            r.verdicts.iter().filter(|v| v.predicate == u).count(),
            (r.marks.iter())
                .filter(|m| m.candidate().is_some_and(|(read, _)| !read.answered()))
                .count(),
        )
    }
    #[test]
    fn an_inner_unanswered_question() {
        println!("bare                         {:?}", open(|| { let _ = inner(); }));
        println!("in an attempt that answers   {:?}", open(|| {
            let _ = k_stats::read_in_turn(Rv::Outer, [()], |()| {
                let _ = inner();
                Ok::<_, ()>(Ok::<_, Ended<()>>(Sign::Positive))
            });
        }));
        println!("under a candidate read clear {:?}", open(|| {
            k_stats::read_candidate(SITE, [0, 0], || { let _ = inner(); (CandidateRead::Clear, ()) });
        }));
        println!("beside: unread candidate in a clear one {:?}", open(|| {
            k_stats::read_candidate(SITE, [0, 0], || {
                k_stats::read_candidate(SITE, [1, 1], || (CandidateRead::Unread, ()));
                (CandidateRead::Clear, ())
            });
        }));
    }
}
