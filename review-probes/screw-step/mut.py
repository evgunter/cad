import re
R='/root/rv/mut/crates/'
def sub(f,a,b,n=1):
    s=open(R+f).read(); assert s.count(a)>=1,(f,a); assert n==0 or s.count(a)==n,(f,a,s.count(a)); open(R+f,'w').write(s.replace(a,b))
lib='geom-core/src/lib.rs'
s=open(R+lib).read()
s+='''
/// Which mutant runs.
#[doc(hidden)]
#[allow(missing_docs, clippy::all, clippy::pedantic, clippy::disallowed_methods)]
pub fn rv_mut(k: &str) -> bool {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("RV_MUT").unwrap_or_default()) == k
}
'''
open(R+lib,'w').write(s)
pb='geom-brep/src/patch_bound.rs'
sub(pb,"let mut key = vec![splits as u64, su.degree() as u64, sv.degree() as u64];",'let mut key = if geom_core::rv_mut("deg") { vec![splits as u64] } else { vec![splits as u64, su.degree() as u64, sv.degree() as u64] };')
sub(pb,"key.extend(held[i - p..=i + p + 1].iter().flat_map(|&k| ends(k)));",'''let far = usize::from(!geom_core::rv_mut("endknots"));
            key.extend(held[i - p + 1 - far..=i + p + far].iter().flat_map(|&k| ends(k)));''')
om='geom-brep/src/offset_meters.rs'
sub(om,"""                spans: false,
                finer: Some(CellResolution::Sixteenths),""","""                spans: geom_core::rv_mut("spans"),
                finer: (!geom_core::rv_mut("nofiner")).then_some(CellResolution::Sixteenths),""")
sub(om,"        [u.0, u.1, v.0, v.1].map(f64::to_bits)",'''        if geom_core::rv_mut("extents") { return [u.0, u.1, 0.0, 0.0].map(f64::to_bits); }
        [u.0, u.1, v.0, v.1].map(f64::to_bits)''')
sub(om,"        + cells.capacity() * size_of::<PatchCell>()",'        + if geom_core::rv_mut("weight") { 0 } else { cells.capacity() * size_of::<PatchCell>() }')
w='geom-brep/src/curve_pair/walk.rs'
sub(w,"Budget::past(PIECES_PER_KNOT_SPAN * (knot_spans(a) + knot_spans(b)))",'''Budget::past(if geom_core::rv_mut("onlya") { PIECES_PER_KNOT_SPAN * knot_spans(a) } else if geom_core::rv_mut("eight") { 8 * (knot_spans(a) + knot_spans(b)) } else if geom_core::rv_mut("huge") { 1 << 20 } else { PIECES_PER_KNOT_SPAN * (knot_spans(a) + knot_spans(b)) })''')
d='geom-core/src/spline/derivative.rs'
sub(d,"if whole.polynomial() && whole.second.is_some() && counts != (1, 1) {",'if whole.polynomial() && whole.second.is_some() && (counts != (1, 1) || crate::rv_mut("whole")) && !crate::rv_mut("raised") {')
sub(d,"    let area = product(&whole.au, &whole.av, cross)?;\n    let out",'''    let area = if crate::rv_mut("areaflip") { product(&whole.av, &whole.au, cross)? } else { product(&whole.au, &whole.av, cross)? };
    let out''')
r='step-import/src/recognize.rs'
sub(r,"let steps = u32::try_from(8 * (degree + 1)).unwrap_or(u32::MAX);",'let steps = if geom_core::rv_mut("steps") { 2 } else { u32::try_from(8 * (degree + 1)).unwrap_or(u32::MAX) };')
sub(r,"let over = (hi - lo - period.length()).max(0.0) * metres;",'let over = (hi - lo - period.length() - if geom_core::rv_mut("slack") { 1.5 } else { 0.0 }).max(0.0) * if geom_core::rv_mut("metres") { 1.0 } else { metres };')
sub(r,"                else {\n                    continue;\n                };\n                if let Some(last) = last {",'                else {\n                    if geom_core::rv_mut("pole") { last = None; }\n                    continue;\n                };\n                if let Some(last) = last {')
sub(r,"periodic && file.read(Reading::RecognizedPeriod, over) != Read::Zero",'periodic && !(geom_core::rv_mut("inband") && file.read(Reading::RecognizedPeriod, over) != Read::Apart) && file.read(Reading::RecognizedPeriod, over) != Read::Zero')
sub(r,"        .any(|v| past(&|u| patch.eval(u, v), &bu, ku.degree()))",'        .any(|v| !(geom_core::rv_mut("lowside") && v == v1) && past(&|u| patch.eval(u, v), &bu, ku.degree()))')
