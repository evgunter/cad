//! Review probe (PR 12076): each mutant of the corner's carry, run against
//! rows of this binary. Every row here reports by failing.
#![allow(clippy::all, clippy::pedantic, clippy::restriction)]

fn run(mutant: &str) {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(FILTERS)
        .env("CAD_REVIEW_MUTANT", mutant)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let red: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("test ") && l.ends_with("FAILED") && !l.starts_with("test result"))
        .map(|l| l.trim_start_matches("test ").trim_end_matches(" ... FAILED"))
        .collect();
    let sum: Vec<&str> = text.lines().filter(|l| l.starts_with("test result")).collect();
    panic!("MATRIX {mutant}: {} red {red:?} of {sum:?}", red.len());
}
macro_rules! rows { ($($m:ident)*) => { $(#[test] fn $m() { run(stringify!($m)); })* } }
rows! { none side foot noscale loose tight oldcorner imageonly anycircles nocircles noonpair nonear noazimuth azimuthside nolatecarry bandzero }
const FILTERS: &[&str] = &["shell_smooth_joints", "shell_curved_mouth", "sf2b_axial"];
