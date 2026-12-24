# gap-end b2 lane: scratch switches (never committed). apply: python3 instrument.py <repo>
import sys
R=sys.argv[1]
def sub(f, a, b):
    p = R + '/' + f
    with open(p) as fh:
        s = fh.read()
    assert s.count(a) == 1, (f, a)
    with open(p, 'w') as fh:
        fh.write(s.replace(a, b))
sub('crates/geom-brep/src/curve_face/cross.rs','''    let unwindowed = ends.map(|(t, _)| {''','''    if std::env::var("ZZ_GATE").as_deref() == Ok("whole") && !pieces.is_empty() {
        return;
    }
    let unwindowed = ends.map(|(t, _)| {''')
sub('crates/geom-brep/src/curve_pair/span.rs','''                if a.margin.binds_before(b.margin) {''','''                if std::env::var("ZZ_QUOTE").as_deref() == Ok("first") || a.margin.binds_before(b.margin) {''')
sub('crates/geom-brep/src/curve_face/cross.rs','''|m: &Meeting<T>| (m.on_span.end() == Some(other) || run_on(m, t_other)) && run_on(m, t);''','''|m: &Meeting<T>| ((std::env::var("ZZ_OTHER").as_deref() != Ok("drop") && m.on_span.end() == Some(other)) || run_on(m, t_other)) && run_on(m, t);''')
sub('crates/geom-brep/src/curve_face.rs','''#[cfg(test)]
mod gap_end_rows;''','''#[cfg(test)]
mod gap_end_rows;
#[cfg(test)]
mod zz_probe;
#[cfg(test)]
mod zz_ends_gen;
#[cfg(test)]
mod zz_gapend;
#[cfg(test)]
mod zz_gapjudge;
#[cfg(test)]
mod zz_review_probe;
#[cfg(test)]
mod zz_uncovered_end_probe;''')
