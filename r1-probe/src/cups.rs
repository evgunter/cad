//! Drafted cups, sharp and rounded, held to a pointwise definition, then used.
use crate::*;
pub fn uses(what: &str, cup: &AtRestBody<f64>, h: f64, t: f64) {
    let say = |k: &str, r: String| println!("   use {k}: {r}  [{what}]");
    let v = volume(cup);
    let clock = std::time::Instant::now();
    let text = quiet(|| step_export::step_string(cup, &step_export::StepOptions::default(), tol()));
    match text {
        Ok(Ok(s)) => match quiet(|| step_import::import_step(&s, &step_import::ImportOptions::default(), tol())) {
            Ok(Ok(step_import::StepImport::Solid { body, .. })) => say("step", format!("back, dv {:.1e}", volume(&body) - v)),
            Ok(Ok(_)) => say("step", "other".into()),
            Ok(Err(e)) => say("step", format!("import refuses: {}", e.to_string().chars().take(250).collect::<String>())),
            Err(p) => say("step", p),
        },
        Ok(Err(e)) => say("step", format!("export refuses {e}")),
        Err(p) => say("step", p),
    }
    let m0 = meshed(cup, 0.02).unwrap();
    let mv = |m: &Tri| m.volume();
    for (name, bx) in [("box across the flat end", [(0.0, 0.5), (-0.003, 0.003), (h * 1e-3 - 0.004, h * 1e-3 + 0.01)]),
                       ("box across a corner", [(0.0, 0.5), (0.0, 0.5), (h * 1e-3 - 0.004, h * 1e-3 + 0.01)]),
                       ("plane cut", [(-0.5, 0.5), (-0.5, 0.5), ((h - 2.0 * t) * 1e-3, 0.5)])] {
        let tool = posed_box("tool", bx, &Pose::rest(), tol());
        // Reference: Monte-Carlo on the cup's own mesh is too coarse; use the identity instead.
        let c = std::time::Instant::now();
        let a = quiet(|| topo::subtract(cup, &tool, tol()));
        let b = quiet(|| topo::intersect(cup, &tool, tol()));
        let vol = |r: &Result<Result<topo::BooleanResult<f64>, _>, String>| -> Result<f64, String> {
            match r {
                Ok(Ok(r)) => match r.body() { Some(b) => Ok(volume(&redo(&b.body))), None => Ok(0.0) },
                Ok(Err(e)) => { let e: &topo::BooleanError = e; Err(e.to_string().chars().take(220).collect()) }
                Err(p) => Err(p.clone()),
            }
        };
        match (vol(&a), vol(&b)) {
            (Ok(x), Ok(y)) => say(name, format!("{} minus+meet-whole = {:.1e} ({:.0}ms)", if (x + y - v).abs() < 1e-5 * v { "ok" } else { "BAD" }, x + y - v, c.elapsed().as_secs_f64() * 1e3)),
            (x, y) => say(name, format!("minus {x:?} meet {y:?}")),
        }
    }
    match open(cup, &[], 0.3) { Ok(s) => say("shell again", format!("vol {:.3}", volume(&s.body))), Err(e) => say("shell again", e.chars().take(200).collect()) }
    let _ = (mv(&m0), clock);
}
pub fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mode = std::env::args().nth(2).unwrap_or_default();
    let w = [20., 18., 14., 15.];
    let cases: Vec<([f64; 4], f64, f64, f64)> = vec![
        ([0.0875; 4], 20., 0., 2.), ([-0.0875; 4], 20., 0., 2.), ([0.1, -0.05, 0., 0.25], 20., 0., 2.),
        ([0.0875; 4], 20., 4., 2.), ([-0.0875; 4], 20., 4., 2.), ([0.1, -0.05, 0., 0.25], 20., 4., 2.),
        ([0.25, 0.25, -0.1, 0.], 12., 5., 1.), ([-0.25, 0.1, -0.25, 0.1], 12., 5., 1.),
        ([0.1, 0.1, 0.1, 0.1], 20., 4., 3.9), ([-0.2, -0.2, 0.2, 0.2], 20., 4., 3.0),
        ([0.5, 0.5, 0.5, 0.5], 12., 6., 2.), ([-0.5, -0.5, -0.5, -0.5], 12., 6., 2.), ([-0.5, 0.5, -0.5, 0.5], 12., 6., 2.),
    ];
    let only: Option<usize> = std::env::args().nth(3).and_then(|s| s.parse().ok());
    for (i, (k, h, r, t)) in cases.into_iter().enumerate() {
        if only.is_some_and(|o| i % 4 != o) { continue }
        let what = format!("cup {k:?} h{h} r{r}");
        let Some(b) = frustum(w, k, h) else { println!("NOBODY {what}"); continue };
        let b = if r > 0. { match fillet_some(&b, r, |a, b| (a[2] - b[2]).abs() > h / 2.) { Some(b) => b, None => { println!("NOBODY {what}"); continue } } } else { b };
        let f = on_plane(&b, [0., 0., h], [0., 0., 1.]);
        let o = |p: [f64; 3]| in_cup(p, w, k.map(|x| -x), h, r, t); // `frustum` leans in for k > 0
        if let Some(c) = audit(&what, &b, &f, t, None, Some(&o)) { if mode == "use" { uses(&what, &c, h, t); } }
    }
}
