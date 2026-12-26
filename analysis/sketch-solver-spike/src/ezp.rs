//! Calls ezpz with this crate's constraints.
use crate::cons::*;
use ezpz::{Config, Id};

pub struct EOut {
    pub x: Vec<f64>,
    pub res: f64,
    pub iters: usize,
    pub converged: bool,
    pub unsat: Vec<usize>,
    pub warned: Vec<usize>,
}
pub fn default() -> Config {
    Config::default()
}
/// As tight as its interface lets it be asked.
pub fn tight() -> Config {
    Config::default()
        .with_convergence_tolerance(0.0)
        .with_step_tolerance(1e-15)
        .with_max_iterations(200)
}
fn guesses(x: &[f64]) -> Vec<(Id, f64)> {
    x.iter().enumerate().map(|(i, &v)| (i as Id, v)).collect()
}
pub fn solve(cs: &[C], x0: &[f64], cfg: Config) -> Result<EOut, String> {
    let reqs: Vec<_> = cs.iter().map(|c| c.request()).collect();
    match ezpz::solve(&reqs, guesses(x0), cfg) {
        Err(e) => Err(e.error.to_string()),
        Ok(o) => {
            let x = o.final_values().to_vec();
            let mut warned: Vec<usize> = o
                .warnings()
                .iter()
                .filter_map(|w| w.about_constraint)
                .collect();
            warned.sort();
            warned.dedup();
            Ok(EOut {
                res: max_abs(&residual(cs, &x)),
                x,
                iters: o.iterations(),
                converged: o.converged(),
                unsat: o.unsatisfied().to_vec(),
                warned,
            })
        }
    }
}
/// The variables ezpz's analysis calls under-constrained.
pub fn free(cs: &[C], x0: &[f64]) -> Result<Vec<usize>, String> {
    let reqs: Vec<_> = cs.iter().map(|c| c.request()).collect();
    ezpz::solve_analysis(&reqs, guesses(x0), default())
        .map(|o| {
            o.analysis
                .underconstrained()
                .iter()
                .map(|&i| i as usize)
                .collect()
        })
        .map_err(|e| e.error.to_string())
}
