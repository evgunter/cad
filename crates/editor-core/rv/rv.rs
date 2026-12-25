#![allow(clippy::all, dead_code, unused)]
#[path = "../tests/fixture/mod.rs"] mod fixture;
#[path = "../tests/corpus/mod.rs"] mod corpus;
#[path = "../tests/blocks/mod.rs"] mod blocks;
#[path = "../tests/intent_s6_c_trace.rs"] mod intent_s6_c_trace;
#[path = "../tests/intent_s6_d_tangency.rs"] mod intent_s6_d_tangency;
mod probe6 {
    use crate::fixture::{self, len, len2, scl};
    use crate::intent_s6_c_trace::{RADIUS, boss_on, boss_steps, cylinder, eval, face, traced_boss};
    use editor_core::coincide::{self, Proof};
    use editor_core::*;
    use geom_core::Tol;
    const REACH: f64 = 1.0; const BACK: f64 = -0.25;
    /// The proof of the union's tangency, or why there is none.
    fn proof(radius: f64, steps: Vec<ProgramStep<Formula>>) -> String {
        let s = traced_boss(radius, None, steps);
        let (doc, union) = fixture::insert(s.doc, Node::Union { members: Bodies::spelled(vec![Operand::output(s.cylinder, 0).into(), Operand::output(s.boss, 0).into()]) });
        let ev = eval(&doc);
        if let Some(e) = ev.node_error(s.footprint) { return format!("profile refuses: {}", e.kind.to_string().chars().take(150).collect::<String>()); }
        if let Some(e) = ev.node_error(union) { return format!("union refuses: {}", e.kind.to_string().chars().take(220).collect::<String>()); }
        let rows = &ev.value(union).unwrap().coincidences;
        let proofs = coincide::prove(&doc, &[(union, &rows[..])], None, Tol::witness(), &Stop::default()).unwrap();
        let t: Vec<_> = rows.iter().zip(&proofs[0]).filter(|(r, _)| r.relation == topo::Relation::SurfaceTangent).map(|(r, p)| match p { Proof::Structural(r) => format!("Structural({r:?})"), p => format!("{p:?}").chars().take(90).collect() }).collect();
        format!("{} rows, tangent: {t:?}", rows.len())
    }
    fn with(first: ProgramStep<Formula>, leg: ProgramStep<Formula>, x: f64) -> Vec<ProgramStep<Formula>> {
        let mut b = boss_steps(); b[3] = first; b[4] = leg; b[5] = ProgramStep::LineTo(ProgramTarget::Point(len2([x, BACK]))); b
    }
    fn to(x: f64, y: f64) -> ProgramStep<Formula> { ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]))) }
    #[test] fn claim6() {
        let along = || boss_steps()[3].clone(); let typed = || ProgramStep::Toward { dx: scl(1.0), dy: scl(0.0) };
        let (eps, k) = (Tol::witness().eps(), Tol::witness().k()); println!("eps {eps:e} k {k}");
        println!("AtX                      {}", proof(RADIUS, boss_steps()));
        println!("typed heading, AtX       {}", proof(RADIUS, with(typed(), boss_steps()[4].clone(), REACH)));
        for m in [0.0, 0.9, -0.9] {
            println!("along, point {m:+} eps off  {}", proof(RADIUS, with(along(), to(REACH, RADIUS + m * eps), REACH)));
            println!("typed, point {m:+} eps off  {}", proof(RADIUS, with(typed(), to(REACH, RADIUS + m * eps), REACH)));
        }
        for x in [1e-2, 1e-4, 1e-6, 1e-7, 30.0 * eps, 12.0 * eps] { for m in [0.0, 0.9, -0.9] {
            println!("along, leg {x:e} long, {m:+} eps off (tilt {:.1e} rad)  {}", m * eps / x, proof(RADIUS, with(along(), to(x, RADIUS + m * eps), x)));
        } }
        for dr in [0.9 * eps, -0.9 * eps, 1e-6, 1e-3] {
            println!("radius {dr:+e}: point {}", proof(RADIUS + dr, with(along(), to(REACH, RADIUS), REACH)));
            println!("radius {dr:+e}: AtX   {}", proof(RADIUS + dr, boss_steps()));
        }
    }

    #[test] fn claim6b() {
        let along = || boss_steps()[3].clone(); let eps = Tol::witness().eps();
        let ell = |dx: f64| ProgramStep::EllipseTo { c: len2([dx, RADIUS + 0.5]), along: [scl(1.0), scl(0.0)], factor: scl(2.0), winding: profile::ArcSweep::Ccw, target: ProgramTarget::Point(len2([1.0, RADIUS + 0.5])) };
        let start = |y: f64| vec![ProgramStep::At(len2([REACH, y])), to(REACH, BACK), to(0.0, BACK), ProgramStep::Toward { dx: scl(0.0), dy: scl(1.0) }, boss_steps()[2].clone(), along(), ProgramStep::LineTo(ProgramTarget::Start)];
        match std::env::var("CASE").unwrap_or_default().as_str() {
            "ell" | "ell9" => { let dx = if std::env::var("CASE").unwrap() == "ell" { 0.0 } else { 1.5 * eps }; let mut b = with(along(), ell(dx), REACH); b[5] = to(2.0, 1.0); b.insert(6, to(2.0, BACK)); println!("C6B ellipse dx {dx:e} {}", proof(RADIUS, b)) }
            "ellarc" => println!("C6B tangent arc {}", proof(RADIUS, with(along(), ProgramStep::TangentArcTo(ProgramTarget::Point(len2([1.0, 1.0]))), REACH))),
            "start0" => println!("C6B start +0 {}", proof(RADIUS, start(RADIUS))),
            "start9" => println!("C6B start +0.9eps {}", proof(RADIUS, start(RADIUS + 0.9 * eps))),
            _ => {}
        }
    }
}
