use probes_10954::*;
use std::collections::BTreeMap;
use geom_core::{Vec3, WorkAllowance};
use sweep::test_support::finished;

fn faces(b: &Body<f64>) -> Vec<(String, Vec<FaceKey>)> {
    let mut g: BTreeMap<String, Vec<FaceKey>> = BTreeMap::new();
    for (k, f) in b.faces() {
        let kind = b.face_surface(k).map(|s| format!("{:?}", s.kind())).unwrap_or_default();
        g.entry(format!("{:?} {kind}", f.surface)).or_default().push(k);
    }
    g.into_iter().collect()
}
fn show(label: &str, op: &str, r: Result<Body<f64>, String>) {
    match r {
        Err(e) => println!("{label} | {op} | REFUSED {e}"),
        Ok(b) => {
            let v = match quiet(|| topo::finish(topo::Built::of(b.clone()), tol()).map_err(|e| format!("{e:?}"))) { Ok(_) => "yes".into(), Err(e) => format!("{e:.200}") };
            println!("{label} | {op} | OK valid={v}");
            for r in records(&b) { println!("{label} | {op} |   {r}"); }
        }
    }
}
fn quiet<R>(f: impl FnOnce() -> Result<R, String>) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| Err("PANIC".into()))
}
fn run(label: &str, body: &Body<f64>) {
    for r in records(body) { println!("{label} | rest |   {r}"); }
    for (name, group) in faces(body) {
        for d in [-0.3, 0.3] {
            let r = quiet(|| {
                let mut b = body.clone();
                topo::replace_faces_offset(&mut b, &group, d, tol(), WorkAllowance::ONE)
                    .map_err(|e| format!("{:.90} :: {}", format!("{e:?}"), e.render(geom_brep::recourse::Reading::Build)))?;
                Ok(b)
            });
            show(label, &format!("{name} {d}"), r);
        }
    }
    let r = quiet(|| {
        let at = finished("zoo", body.clone(), tol());
        topo::shell(&at, 0.3, tol(), WorkAllowance::ONE).map(|s| s.body.into_body())
            .map_err(|e| format!("{:.120}", format!("{e:?}")))
    });
    show(label, "shell", r);
}
fn main() {
    let only = std::env::args().nth(1).unwrap_or_default();
    std::panic::set_hook(Box::new(|_| {}));
    for (label, body) in zoo() {
        if !label.contains(&only) { continue }
        run(&label, &body);
        let Ok(at) = quiet(|| Ok(finished("z", body.clone(), tol()))) else { println!("{label} | not finished"); continue };
        // Turned out of every coordinate plane, then through STEP.
        let turned = placed(&body, Vec3::new(0.3, 0.5, -0.8), 0.9, Vec3::new(3.0, -7.0, 11.0));
        run(&format!("{label} turned"), &turned);
        let about_z = placed(&body, Vec3::unit_x(), std::f64::consts::FRAC_PI_2, Vec3::new(0.0, 0.0, 0.0));
        for (how, b) in [("step", &at), ("turned step", &turned), ("about-z step", &about_z)] {
            match quiet(|| stepped(b)) {
                Ok(b) => run(&format!("{label} {how}"), &b),
                Err(e) => println!("{label} {how} | IMPORT {e:.200}"),
            }
        }
        // Mirrored.
        let m = quiet(|| {
            let r = geom_core::Reflection::across(geom_core::Point3::new(1.0, 2.0, 3.0), Vec3::new(0.2, 1.0, 0.7), tol()).map_err(|e| format!("{e:?}"))?;
            topo::mirror_body(&body, &r, tol()).map_err(|e| format!("{e:?}"))
        });
        match m { Ok(m) => run(&format!("{label} mirrored"), &m), Err(e) => println!("{label} mirror {e}") }
    }
}
