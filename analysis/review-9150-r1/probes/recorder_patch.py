#!/usr/bin/env python3
"""Review 9150 r1: plants a scratch recorder at the conic x quadric arm's two doors
(curve_face::pose::conic_quadric and conic_quadric::conic_quadric_method). Usage: recorder_patch.py TREE"""
import sys
t = sys.argv[1]
lib = t + '/crates/geom-brep/src/lib.rs'
s = open(lib).read()
if 'mod review_rec' not in s:
    s += '''
#[allow(warnings, clippy::all, clippy::pedantic, clippy::unwrap_used)]
pub(crate) mod review_rec {
    pub(crate) fn rec(door: &str, input: &str, output: &str) {
        use std::io::Write;
        let Ok(path) = std::env::var("REVIEW_REC") else { return };
        let test = std::thread::current().name().unwrap_or("?").to_string();
        let line = format!("{test}\\t{door}\\t{input}\\t{output}\\n").replace("\\n", " ") + "\\n";
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = f.write_all(line.as_bytes());
        }
    }
}
'''
    open(lib, 'w').write(s)
p = t + '/crates/geom-brep/src/curve_face/pose.rs'
s = open(p).read()
if 'conic_quadric_inner' not in s:
    s = s.replace('''fn conic_quadric<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {''', '''fn conic_quadric<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    let got = conic_quadric_inner(span, surface, band);
    crate::review_rec::rec(
        "pose",
        &format!("{:?}|{:?}|{:?}|{:?}", span.carrier(), span.params(), surface, band),
        &match &got {
            Ok(p) => format!("Ok {p:?}"),
            Err(r) => format!("Err {:?}", r.why),
        },
    );
    got
}

fn conic_quadric_inner<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {''', 1)
    assert 'conic_quadric_inner' in s
    open(p, 'w').write(s)
p = t + '/crates/geom-brep/src/curve_face/conic_quadric.rs'
s = open(p).read()
if 'conic_quadric_method_inner' not in s:
    old = '''pub(super) fn conic_quadric_method<T: Decide>(
    span: &crate::curve_pair::Span<'_, T>,
    surface: &geom::Surface<T>,
    form: super::pose::Formed<T>,
    band: Band,
) -> Result<Walked<T>, &'static str> {'''
    assert old in s
    s = s.replace(old, old + '''
    let key = format!("{:?}|{:?}|{:?}|{:?}", span.carrier(), span.params(), surface, band);
    let got = conic_quadric_method_inner(span, surface, form, band);
    crate::review_rec::rec(
        "method",
        &key,
        &match &got {
            Ok(w) => format!(
                "Ok roots={} {:?} windows={} [{}]",
                w.roots.len(),
                w.roots,
                w.windows.len(),
                w.windows.iter().map(|(_, f)| format!("{f:?}")).collect::<Vec<_>>().join(";")
            ),
            Err(e) => format!("Err {e}"),
        },
    );
    got
}

fn conic_quadric_method_inner<T: Decide>(
    span: &crate::curve_pair::Span<'_, T>,
    surface: &geom::Surface<T>,
    form: super::pose::Formed<T>,
    band: Band,
) -> Result<Walked<T>, &'static str> {''', 1)
    open(p, 'w').write(s)
print("patched", t)
