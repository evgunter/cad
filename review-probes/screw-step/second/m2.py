R='/root/rv/h2/crates/'
def sub(f,a,b):
    s=open(R+f).read(); assert s.count(a)==1,(f,a,s.count(a)); open(R+f,'w').write(s.replace(a,b))
s=open(R+'geom-core/src/lib.rs').read()+'''
/// Which mutant runs.
#[doc(hidden)]
#[allow(missing_docs, clippy::all, clippy::pedantic, clippy::disallowed_methods)]
pub fn rv_mut(k: &str) -> bool {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("RV_MUT").unwrap_or_default()) == k
}
'''
open(R+'geom-core/src/lib.rs','w').write(s)
rc='step-import/src/recognize.rs'; ch='step-import/src/chart.rs'; g='step-import/src/geometry.rs'; e='step-import/src/entities.rs'
sub(rc,"let over = (angle(greatest) - angle(least) - turn).max(0.0);",'let over = (angle(greatest) - angle(least) - turn - if geom_core::rv_mut("slack") { 1.5 } else { 0.0 }).max(0.0);')
sub(rc,"file.read(Reading::RecognizedPeriod, over * a_unit) != Read::Zero",'{ let r = file.read(Reading::RecognizedPeriod, over * if geom_core::rv_mut("metres") { 1.0 } else { a_unit }); if geom_core::rv_mut("inband") { r == Read::Apart } else { r != Read::Zero } }')
sub(rc,"|| (periodic_v && past(",'|| (periodic_v && !geom_core::rv_mut("onlyu") && past(')
sub(ch,"let steps = u32::try_from(8 * (degree + 1)).unwrap_or(u32::MAX);",'let steps = if geom_core::rv_mut("steps") { 2 } else { u32::try_from(8 * (degree + 1)).unwrap_or(u32::MAX) };')
sub(ch,"(Some(Err(_)), _) if t - from > least => {",'(Some(Err(_)), _) if t - from > least && !geom_core::rv_mut("halve") => {')
sub(g,".min_by(|x, y| (x.1 - x.0).total_cmp(&(y.1 - y.0)))",'.min_by(|x, y| if geom_core::rv_mut("longest") { (y.1 - y.0).total_cmp(&(x.1 - x.0)) } else { (x.1 - x.0).total_cmp(&(y.1 - y.0)) })')
sub(g,"a < b && (!closed || j > i + 1)",'a < b && (geom_core::rv_mut("closed") || !closed || j > i + 1)')
sub(e,"&& self.runs_past(surface_id, &read.surface, citing, (edges, vertices))",'&& !geom_core::rv_mut("never") && self.runs_past(surface_id, &read.surface, citing, (edges, vertices))')
sub(e,"citing.faces.entry(surface).or_default().push(face);",'let v = citing.faces.entry(surface).or_default(); if !(geom_core::rv_mut("first") && !v.is_empty()) { v.push(face); }')
w='geom-brep/src/curve_pair/walk.rs'
sub(w,"let knot_spans = ra.knot_spans() + rb.knot_spans();",'let knot_spans = ra.knot_spans() + if geom_core::rv_mut("onlya") { 0 } else { rb.knot_spans() };')
sub(w,"Budget::past(PIECES_PER_KNOT_SPAN * knot_spans)",'Budget::past(if geom_core::rv_mut("eight") { 8 } else { PIECES_PER_KNOT_SPAN } * knot_spans)')
