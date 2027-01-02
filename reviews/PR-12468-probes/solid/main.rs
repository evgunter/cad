//! `name|outline A|outline B` a line: each extruded 2 m, then A ∪ B. Prints
//! each step's refusal, or the volume and the union's solids.
#[allow(dead_code)]
#[path = "../../probe/src/main.rs"]
mod p;
use sweep::{ExtrudeSide, Extrusion, extrude};
use geom_core::Tol;
fn cut<E: std::fmt::Debug>(what: &str, e: E) -> String { format!("{what}: {e:?}").chars().take(220).collect() }
fn body(s: &str, tol: Tol) -> Result<topo::AtRestBody<f64>, String> {
    let l = profile::replay(&p::parse(s, &|(v, _)| v), tol).map_err(|e| cut("replay", e))?;
    let v = profile::ConstructedProfile::new(profile::SketchPlane::xy(), vec![l]).validate(tol).map_err(|e| cut("validate", e))?;
    let b = extrude(&v, Extrusion::straight(2.0, ExtrudeSide::Along), tol).map_err(|e| cut("extrude", e))?;
    topo::finish(b.body.into(), tol).map_err(|e| cut("finish", e))
}
fn main() {
    let tol = Tol::witness();
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split('|').collect();
        print!("{:34} ", t[0]);
        let r = body(t[1], tol).and_then(|a| {
            let n = format!("A builds, {} faces", a.faces().count());
            let Some(b) = t.get(2) else { return Ok(n) };
            let b = body(b, tol).map_err(|e| format!("B {e}"))?;
            match topo::union(&a, &b, tol) {
                Ok(topo::BooleanResult::Body(out)) => Ok(format!("{n}; union {} solids, {} faces", out.body.solids().count(), out.body.faces().count())),
                Ok(_) => Ok(format!("{n}; union empty")),
                Err(e) => Ok(format!("{n}; {}", cut("union", e))),
            }
        });
        println!("{}", r.unwrap_or_else(|e| e));
    }
}
