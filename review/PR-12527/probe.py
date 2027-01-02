import sys
head=sys.argv[1]=='head'; d='crates/step-import/src/'
t=open(d+'interpret.rs').read(); t=t.replace("    #[cfg(test)]\n    #[allow(clippy::expect_used)]\n    pub(crate) fn test(eps_in","    #[allow(clippy::expect_used)]\n    pub(crate) fn test(eps_in",1); open(d+'interpret.rs','w').write(t)
g=open(d+'geometry.rs').read(); i=g.index("#[cfg(test)]\n")
call="[(1, a), (if closed { 1 } else { 2 }, b)]" if head else "(a, b, closed)"
pas="passes(&n, b, file).iter().map(|p| format!(\"{:.9}\", p.at)).collect::<Vec<_>>().join(\" \")" if head else "passes(&n, b, file).iter().map(|p| format!(\"{p:.9}\")).collect::<Vec<_>>().join(\" \")"
pas2=pas.replace("&n, b","&n, a")
code='''
/// Review probe.
#[allow(missing_docs, clippy::all, warnings)]
pub fn probe_trim(p: usize, u: Vec<f64>, c: Vec<[f64; 3]>, a: [f64; 3], b: [f64; 3], closed: bool, eps: f64) -> String {
    let pt = |x: [f64; 3]| Point3::new(x[0], x[1], x[2]);
    let w = vec![1.0; c.len()];
    let n = std::sync::Arc::new(geom::NurbsCurve3::new(geom_core::spline::KnotVector::clamped(u, p).unwrap(), c.into_iter().map(pt).collect(), w).unwrap());
    let (a, b) = (pt(a), pt(b));
    let file = FileBand::test(eps);
    let s = std::time::Instant::now();
    let r = spline_trim(9, &n, CALL, file);
    let ms = s.elapsed().as_secs_f64() * 1e3;
    let r = match r {
        Ok(c) => format!("OK {:.12} {:.12} {:.12} {:.12}", c.trim.0, c.trim.1, c.once.0, c.once.1),
        Err(e) => format!("ERR {}", e.render().replace('\\n', " ")),
    };
    format!("{r}\\t{ms:.3}\\t[{}] [{}]", P1, P2)
}

'''.replace("CALL",call).replace("P1",pas2).replace("P2",pas)
open(d+'geometry.rs','w').write(g[:i]+code+g[i:])
l=open(d+'lib.rs').read(); open(d+'lib.rs','w').write(l.replace("mod geometry;","#[allow(missing_docs)]\npub mod geometry;",1))
open('crates/step-import/examples/pt.rs','w').write('''//! Review probe driver.
#![allow(warnings, clippy::all)]
use std::io::BufRead;
fn main() {
    for l in std::io::stdin().lock().lines() {
        let l = l.unwrap(); let f: Vec<&str> = l.split(';').collect();
        let v = |s: &str| s.split_whitespace().map(|x| x.parse::<f64>().unwrap()).collect::<Vec<_>>();
        let t = |s: &str| v(s).chunks(3).map(|c| [c[0], c[1], c[2]]).collect::<Vec<_>>();
        let r = std::panic::catch_unwind(|| step_import::geometry::probe_trim(f[1].parse().unwrap(), v(f[2]), t(f[3]), t(f[4])[0], t(f[5])[0], f[6] == "1", f[7].parse().unwrap()));
        println!("{}\\t{}", f[0], r.unwrap_or_else(|_| "PANIC".into()));
    }
}
''')
