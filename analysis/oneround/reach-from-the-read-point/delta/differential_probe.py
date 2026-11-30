import os
os.chdir('/home/user/head')
def sub(p, old, new):
    s=open(p).read(); assert s.count(old)==1,(p,old[:60],s.count(old)); open(p,'w').write(s.replace(old,new))
sub('crates/geom-brep/src/lib.rs', "pub use fitted_lane::{", '''/// Review probe (not for merge).
#[doc(hidden)]
#[allow(missing_docs)]
pub fn review_probe(site: &str, scalar: &str, old: String, new: String, ov: String, nv: String) {
    if let Ok(dir) = std::env::var("REVIEW_PROBE_DIR") {
        use std::io::Write;
        let test = std::thread::current().name().unwrap_or("?").to_string();
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(format!("{dir}/{}.log", std::process::id())) {
            let _ = writeln!(f, "{site}\\t{scalar}\\t{test}\\t{old}\\t{new}\\t{ov}\\t{nv}");
        }
    }
}
#[doc(hidden)]
#[allow(missing_docs)]
pub fn review_v<E>(r: &Result<geom_core::Sign, E>) -> String {
    match r { Ok(s) => format!("{s:?}"), Err(_) => "esc".into() }
}
pub use fitted_lane::{''')
O='crates/topo/src/offset_derive.rs'
sub(O, '''        let arm = crate::cover::piece_reach_bounds(edge, span, ends, at).below();
        (''', '''        let arm = crate::cover::piece_reach_bounds(edge, span, ends, at).below();
        {
            let old = geom_brep::edge_extent_inf(edge, span.0, span.1);
            let ov = geom_core::k_stats::detached(|| decide("offset_corner_graze", Margin::levered(sine, old), band)).0;
            let nv = geom_core::k_stats::detached(|| decide("offset_corner_graze", Margin::levered(sine, arm), band)).0;
            geom_brep::review_probe("corner_graze", T::NAME, format!("{:?}", old.length()), format!("{:?}", arm.length()), geom_brep::review_v(&ov), geom_brep::review_v(&nv));
        }
        (''')
T='crates/topo/src/boolean/trace.rs'
sub(T, '''            let arm = crate::cover::piece_reach_bounds(&carrier, params, ends, point).below();
            crossing(surface, sense, t, point, dir, arm, band)''', '''            let arm = crate::cover::piece_reach_bounds(&carrier, params, ends, point).below();
            {
                let outward = crate::face_normal::surface_outward_normal(surface, point, sense).vec();
                let x = outward.dot(dir) / outward.norm();
                let old = geom_core::Lever::unsourced(reach);
                let ov = geom_core::k_stats::detached(|| decide(TRACE_CROSSING_SENSE, Margin::levered(x, old), band)).0;
                let nv = geom_core::k_stats::detached(|| decide(TRACE_CROSSING_SENSE, Margin::levered(x, arm), band)).0;
                geom_brep::review_probe("ray_crossings", T::NAME, format!("{:?}", old.length()), format!("{:?}", arm.length()), geom_brep::review_v(&ov), geom_brep::review_v(&nv));
            }
            crossing(surface, sense, t, point, dir, arm, band)''')
B='crates/step-import/src/build.rs'
sub(B, '''            let edge = span_on(carrier, printed_edge).map_or(printed_edge, |span| (carrier, span));''', '''            let edge = span_on(carrier, printed_edge).map_or(printed_edge, |span| (carrier, span));
            {
                let fell = span_on(carrier, printed_edge).is_none();
                let old = root_on_review(surface, carrier, printed, printed_edge, band);
                let new = root_on_review(surface, carrier, printed, edge, band);
                geom_brep::review_probe("import_root", "f64", if fell { "fallback".into() } else { "span".into() }, String::new(), old, new);
            }''')
sub(B, '''/// **The root of `surface` along `carrier` from `printed`, settled**''', '''fn root_on_review(surface: &Surface<f64>, carrier: &Curve3<f64>, printed: Point3<f64>, edge: (&Curve3<f64>, (f64, f64)), band: geom_core::Band) -> String {
    let r = geom_core::k_stats::detached(|| root_on(surface, carrier, printed, edge, band)).0;
    match r { Ok(Ok(_)) => "root".into(), Ok(Err(v)) => format!("{v:?}").split([' ', '{', '(']).next().unwrap_or("?").to_string(), Err(_) => "esc".into() }
}

/// **The root of `surface` along `carrier` from `printed`, settled**''')
print("ok")
