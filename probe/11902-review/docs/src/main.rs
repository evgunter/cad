#![allow(dead_code, unused_imports, clippy::all)]
#[path = "../../wdoc/crates/editor-core/tests/fixture/mod.rs"]
mod fixture;
#[path = "../../wdoc/crates/editor-core/tests/corpus/mod.rs"]
mod corpus;
use corpus::PlacePart as _;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{Bodies, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, VarName};
use fixture::{Recorder, len, square};
use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};

fn extruded(r: &mut Recorder, loops: Vec<LoopProgram<Formula>>) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram { loops: loops.into_iter().map(Into::into).collect(), ids: Vec::new(), on: None }));
    r.insert(Node::Extrude { profile: profile.into(), distance: len(0.01), slide: editor_core::straight() })
}
#[derive(Clone, Copy)]
struct Case { what: &'static str, clear: f64, at: f64, lo: f64, hi: f64, along: usize, tilt: f64, union: bool }
fn doc(c: Case) -> ProfileDoc {
    let mut r = Recorder::new();
    let aside = VarName::from_static("aside");
    r.push(DocEdit::DeclareVar { name: aside.clone(), def: editor_core::VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value: c.at, display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(editor_core::Distribution::Uniform { lo: c.lo, hi: c.hi }) }) });
    let round = |x: Formula, y: Formula, radius: f64| LoopProgram::Circle { centre: [x, y], radius: len(radius) };
    let ring = extruded(&mut r, vec![round(len(0.0), len(0.0), 0.75), round(len(0.0), len(0.0), 0.25)]);
    let a = || Formula::named(aside.clone(), Dimension::Length);
    let (x, y) = match c.along { 0 => (a(), len(0.0)), 1 => (len(0.0), a()), _ => (a(), a()) };
    let pin = extruded(&mut r, vec![round(x, y, 0.25 - c.clear)]);
    let axis = UnitVec3::new(Vec3::new(1.0, 0.3, 0.0), geom_core::test_support::StandIn::Reading, Band::linear(Tol::witness()).unwrap()).unwrap();
    let m = RigidMotion::rotation_about_axis(Point3::origin(), axis, c.tilt).unwrap().translated(Vec3::new(0.0, 0.0, 0.002)).unwrap();
    let (ring, pin) = if c.tilt == 0.0 { (ring, r.against(ring, pin, &editor_core::test_support::shift([0.0, 0.0, 0.002]))) } else { (r.in_world(ring, &editor_core::test_support::shift([0.0; 3])), r.in_world(pin, &m)) };
    let both = r.insert(Node::Assemble { members: Bodies::spelled(vec![ring.into(), pin.into()]) });
    let both = if c.tilt == 0.0 { r.place_part(both) } else { both };
    if c.union {
        let block = extruded(&mut r, vec![LoopProgram::polygon(square(0.0, 0.0, 0.005)).unwrap()]);
        let block = r.in_world(block, &editor_core::test_support::shift([2.0, 0.0, 0.0]));
        r.insert(Node::Union { members: Bodies::spelled(vec![both.into(), block.into()]) });
    }
    r.doc
}
fn main() {
    let b = Case { what: "", clear: 5e-4, at: 0.0, lo: -1e-4, hi: 1e-4, along: 1, tilt: 0.0, union: false };
    let cases = [
        Case { what: "author's, no union", ..b },
        Case { what: "author's", union: true, ..b },
        Case { what: "along x", along: 0, ..b },
        Case { what: "diagonal", along: 2, ..b },
        Case { what: "ten times narrower", lo: -1e-5, hi: 1e-5, ..b },
        Case { what: "off the nominal", at: 2e-4, ..b },
        Case { what: "nominal at one end", lo: 0.0, hi: 2e-4, ..b },
        Case { what: "clearance 20 um, +-15 um", clear: 2e-5, lo: -1.5e-5, hi: 1.5e-5, ..b },
        Case { what: "tilt 1e-6", tilt: 1e-6, ..b },
        Case { what: "tilt 1e-3", tilt: 1e-3, ..b },
        Case { what: "tilt 1e-3 along x", tilt: 1e-3, along: 0, ..b },
        Case { what: "TOUCH at the upper end", lo: 0.0, hi: 5e-4, ..b },
        Case { what: "TOUCH at both ends", lo: -5e-4, hi: 5e-4, ..b },
        Case { what: "TOUCH along x", lo: -1e-4, hi: 5e-4, along: 0, ..b },
        Case { what: "OVERLAP past the end", lo: 0.0, hi: 6e-4, ..b },
    ];
    let which: Vec<usize> = std::env::args().nth(1).map_or((0..cases.len()).collect(), |a| a.split(',').map(|x| x.parse().unwrap()).collect());
    for i in which { for mode in [0u8, 8] {
        let c = cases[i];
        topo::hunt11902::MODE.store(mode, std::sync::atomic::Ordering::Relaxed);
        let t = std::time::Instant::now();
        let d = doc(c);
        let analyzed = analyzed_box(&d, &AnalysisPolicy::default());
        let config = DriveConfig { max_leaves: 16, ..DriveConfig::default() };
        let out = drive(&d, &analyzed, &config, &editor_core::Stop::default(), Tol::witness());
        let who = if mode == 0 { "head" } else { "main" };
        match out {
            Ok(v) => {
                let rc = v.receipt();
                println!("{i:2} {:28} {who}: certified {} refused {}  {:.1}s", c.what, rc.certified, rc.refused, t.elapsed().as_secs_f64());
                for l in v.certified().iter().take(4) { println!("      cert {}", format!("{:?}", l.box_).chars().take(230).collect::<String>()); }
                for l in v.refused().iter().take(2) { println!("      ref {}", format!("{l:?}").chars().take(500).collect::<String>()); }
            }
            Err(e) => println!("{i:2} {:28} {who}: ERR {}", c.what, format!("{e:?}").chars().take(300).collect::<String>()),
        }
    } }
}
