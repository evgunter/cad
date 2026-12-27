//! Review hunt, not for merging: a certified box's record against its members' own.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::corpus::{PlacePart, placed_in, revolved};
use crate::fixture::{Recorder, len, len2, scl};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, certifying_vector, drive};
use editor_core::*;
use geom_core::Tol;

fn slot(value: f64) -> (Formula, FreeVar) {
    let name = VarName::from_static("p");
    (Formula::named(name, Dimension::Length), FreeVar::continuous(Dimension::Length, value))
}
fn declare(r: &mut Recorder, value: f64, half: f64) -> Formula {
    let (f, _) = slot(value);
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("p"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
        }),
    });
    f
}
fn poly(v: &[(f64, f64)]) -> LoopEntry<Formula> {
    LoopEntry::Drawn(LoopProgram::polygon(v.iter().copied()).unwrap())
}
fn extrude(r: &mut Recorder, loops: Vec<LoopEntry<Formula>>, h: Formula) -> Operand {
    let profile = r.insert(Node::Profile(ProfileProgram { loops, ids: Vec::new(), on: None }));
    r.insert(Node::Extrude { profile: profile.into(), distance: h, slide: straight() }).into()
}
/// A meridian (radius, height) revolved about y.
fn turned(r: &mut Recorder, pts: Vec<[Formula; 2]>) -> Operand {
    let mut it = pts.into_iter();
    let mut steps = vec![ProgramStep::Start(it.next().unwrap())];
    steps.extend(it.map(|p| ProgramStep::LineTo(ProgramTarget::Point(p))));
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    revolved(r, steps).body()
}
fn ball(r: &mut Recorder, rad: f64) -> Operand {
    revolved(r, vec![
        ProgramStep::Start(len2([0.0, -rad])),
        ProgramStep::ArcTo(ProgramArcData::Bulge { target: ProgramTarget::Point(len2([0.0, rad])), b: scl(1.0) }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]).body()
}
/// `quarter`: which axis takes a quarter turn (0 x, 1 y, 2 z, 3 none).
fn at(slide: [Formula; 3], quarter: usize) -> Placed {
    let [x, y, z] = slide;
    let spin = |k: usize| if k == quarter { Formula::turn_over(4).unwrap() } else { Formula::zero(Dimension::Angle) };
    Placed { mates: Vec::new(), values: [
        (Coord::slide(TargetAxis::X), x), (Coord::slide(TargetAxis::Y), y), (Coord::slide(TargetAxis::Z), z),
        (Coord::Spin(Some(TargetAxis::X)), spin(0)), (Coord::Spin(Some(TargetAxis::Y)), spin(1)), (Coord::Spin(Some(TargetAxis::Z)), spin(2)),
    ].into_iter().collect() }
}
fn plus(a: Formula, b: f64) -> Formula { Formula::add(a, len(b)).unwrap() }

/// The documents, each at `value` and within `half` of it.
fn document(kind: &str, op: usize, value: f64, half: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let p = declare(&mut r, value, half);
    let square = |h: f64| vec![(-h, -h), (h, -h), (h, h), (-h, h)];
    let (a, b): (Operand, Operand) = match kind {
        // the PR's
        "ball" => {
            let block = extrude(&mut r, vec![poly(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)])], len(1.0));
            let b = ball(&mut r, 0.5);
            let b = placed_in(&mut r, &block, b, at([len(1.0), len(0.9), p], 0));
            (block, b.into())
        }
        // a rod lying in the block's top, out past both its ends
        "rod" => {
            let block = extrude(&mut r, vec![poly(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)])], len(1.0));
            let b = turned(&mut r, vec![len2([0.0, -2.0]), len2([0.5, -2.0]), len2([0.5, 2.0]), len2([0.0, 2.0])]);
            let b = placed_in(&mut r, &block, b, at([len(0.9), len(1.0), p], 3));
            (block, b.into())
        }
        // a rod standing across the block's side, its radius boxed
        "notch" => {
            let block = extrude(&mut r, vec![poly(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)])], len(1.0));
            let b = turned(&mut r, vec![len2([0.0, -2.0]), [p.clone(), len(-2.0)], [p, len(2.0)], len2([0.0, 2.0])]);
            let b = placed_in(&mut r, &block, b, at([len(1.1), len(0.2), len(0.4)], 0));
            (block, b.into())
        }
        // a cone's frustum sunk in the block's top, its axis up
        "cone" => {
            let block = extrude(&mut r, vec![poly(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)])], len(1.0));
            let b = turned(&mut r, vec![len2([0.0, -0.4]), len2([0.3, -0.4]), len2([0.7, 0.6]), len2([0.0, 0.6])]);
            let b = placed_in(&mut r, &block, b, at([len(1.0), len(0.9), p], 0));
            (block, b.into())
        }
        // the ball past the block's corner edge: it meets the top and a side
        "ballside" => {
            let block = extrude(&mut r, vec![poly(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)])], len(1.0));
            let b = ball(&mut r, 0.5);
            let b = placed_in(&mut r, &block, b, at([len(1.0), len(0.2), p], 0));
            (block, b.into())
        }
        // a plate with one corner rounded, a bar cut out through the round
        "round" | "roundrod" => {
            let toward = |x: f64, y: f64| ProgramStep::Toward { dx: scl(x), dy: scl(y) };
            let plate = LoopProgram::Chain(vec![
                ProgramStep::Start(len2([0.0, 0.0])),
                ProgramStep::LineTo(ProgramTarget::Point([p, len(0.0)])),
                toward(0.0, 1.0),
                ProgramStep::Fillet(len(0.4)),
                toward(-1.0, 0.0),
                ProgramStep::FarEndTo(len2([0.0, 2.0])),
                ProgramStep::LineTo(ProgramTarget::Start),
            ]);
            let block = extrude(&mut r, vec![plate.into()], len(1.0));
            if kind == "roundrod" {
                let rod = turned(&mut r, vec![len2([0.0, -2.0]), len2([0.3, -2.0]), len2([0.3, 2.0]), len2([0.0, 2.0])]);
                let b = placed_in(&mut r, &block, rod, at([len(1.8), len(1.85), len(0.0)], 0));
                return finish(r, op, block, b.into());
            }
            let bar = extrude(&mut r, vec![poly(&[(1.3, 1.85), (3.0, 1.85), (3.0, 3.0), (1.3, 3.0)])], len(3.0));
            let b = placed_in(&mut r, &block, bar, at([len(0.0), len(0.0), len(-1.0)], 3));
            (block, b.into())
        }
        // the author's costly pair: a square tube through a ball, its bore boxed
        "tube" | "tubez" | "tubem" => {
            let b0 = ball(&mut r, 1.0);
            let hole = |s: [f64; 2]| [s[0], s[1]].map(|k| if k > 0.0 { p.clone() } else { Formula::neg(p.clone()).unwrap() });
            let inner = LoopProgram::Chain(vec![
                ProgramStep::Start(hole([-1.0, -1.0])),
                ProgramStep::LineTo(ProgramTarget::Point(hole([1.0, -1.0]))),
                ProgramStep::LineTo(ProgramTarget::Point(hole([1.0, 1.0]))),
                ProgramStep::LineTo(ProgramTarget::Point(hole([-1.0, 1.0]))),
                ProgramStep::LineTo(ProgramTarget::Start),
            ]);
            let tube = extrude(&mut r, vec![poly(&square(0.2)), inner.into()], len(3.0));
            let b = placed_in(&mut r, &b0, tube, at(match kind { "tube" => [len(-1.5), len(0.3), len(0.0)], "tubez" => [len(-1.5), len(0.0), len(0.3)], _ => [len(-1.5), len(0.0), len(0.0)] }, 1));
            (b0, b.into())
        }
        // a round tube through a ball, its bore boxed
        "pipe" => {
            let b0 = ball(&mut r, 1.0);
            let pipe = turned(&mut r, vec![[p.clone(), len(-2.0)], len2([0.4, -2.0]), len2([0.4, 2.0]), [p, len(2.0)]]);
            let b = placed_in(&mut r, &b0, pipe, at([len(0.3), len(0.0), len(0.0)], 0));
            (b0, b.into())
        }
        // the PR's other document: a rod and the flare on its rim, their radius boxed
        "flare" => {
            let turn = core::f64::consts::FRAC_PI_3;
            let (out, up) = (0.5 * (1.0 - turn.cos()), 0.5 * turn.sin());
            let line = |x: Formula, y: f64| ProgramStep::LineTo(ProgramTarget::Point([x, len(y)]));
            let rod = revolved(&mut r, vec![ProgramStep::Start(len2([0.0, -2.0])), line(p.clone(), -2.0), line(p.clone(), 0.0), line(len(0.0), 0.0), ProgramStep::LineTo(ProgramTarget::Start)]).body();
            let flare = revolved(&mut r, vec![
                ProgramStep::Start(len2([0.0, 0.0])),
                line(p.clone(), 0.0),
                ProgramStep::ArcTo(ProgramArcData::Bulge { target: ProgramTarget::Point([plus(p, out), len(up)]), b: scl(-(turn / 4.0).tan()) }),
                line(len(0.0), up),
                ProgramStep::LineTo(ProgramTarget::Start),
            ]).body();
            let b = placed_in(&mut r, &rod, flare, stand());
            (rod, b.into())
        }
        _ => panic!("{kind}"),
    };
    finish(r, op, a, b)
}
fn finish(mut r: Recorder, op: usize, a: Operand, b: Operand) -> ProfileDoc {
    let both = || Bodies::spelled(vec![BodyRead::plain(a.clone()), BodyRead::plain(b.clone())]);
    let whole = match op {
        0 => r.insert(Node::Subtract { from: BodyRead::plain(a.clone()), tool: b.clone().into() }),
        1 => r.insert(Node::Intersect { members: both() }),
        _ => r.insert(Node::Union { members: both() }),
    };
    r.place_part(whole);
    r.doc
}

/// `RV_DOC=kind,op,value,half[;…]`: each driven in one leaf, and where it closes, its record
/// against those of its corners, middle and drawn members.
#[test]
#[ignore]
fn rv_box_against_members() {
    for spec in std::env::var("RV_DOC").unwrap().split(';') {
        let f: Vec<&str> = spec.split(',').collect();
        let (kind, op, value, half) = (f[0], f[1].parse::<usize>().unwrap(), f[2].parse::<f64>().unwrap(), f[3].parse::<f64>().unwrap());
        let doc = document(kind, op, value, half);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let mut config = DriveConfig { max_leaves: 1, max_depth: 0, ..DriveConfig::default() };
        if std::env::var_os("RV_SHUT").is_some() { config.symbolic.rules = shut(config.symbolic.rules); }
        let t = std::time::Instant::now();
        let v = match drive(&doc, &analyzed, &config, &Stop::default(), Tol::witness()) {
            Ok(v) => v,
            Err(e) => { println!("{spec}: NOT DRIVEN {}", format!("{e}").chars().take(300).collect::<String>()); continue; }
        };
        let took = t.elapsed().as_millis();
        if v.certified().is_empty() {
            let why = format!("{:?}", v.refused()[0].reason);
            println!("{spec}: refused in {took} ms: {}", why.chars().take(330).collect::<String>());
            continue;
        }
        let key = v.witness_vector().key();
        let mut wrong = Vec::new();
        let mut seed = 0x1234_5678_9abc_def1_u64;
        let mut fs = vec![0.0, 1.0, 0.5, 0.25, 0.999];
        for _ in 0..12 { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; fs.push((seed >> 11) as f64 / (1u64 << 53) as f64); }
        let n = fs.len();
        for f in fs {
            let m = (value - half) + f * 2.0 * half;
            let doc = document(kind, op, m, half);
            let ev = crate::blocks::run(&doc);
            match certifying_vector(&doc, &ev) {
                Ok(k) if k.key() == key => {}
                Ok(_) => wrong.push(format!("RECORD at {m:?}")),
                Err(_) => wrong.push(format!("NO BUILD at {m:?}")),
            }
        }
        println!("{spec}: certified in {took} ms, {:?}; {n} members, DIFFER {wrong:?}", v.decisions());
    }
}

fn shut(r: geom_core::SymRules) -> geom_core::SymRules { geom_core::SymRules { trig_of_asin: false, ..r } }
