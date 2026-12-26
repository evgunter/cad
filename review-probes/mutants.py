import re
def sub(p,a,b,n=1):
    s=open(p).read(); assert s.count(a)>=1,(p,a[:60],s.count(a)); s=s.replace(a,b,n); open(p,'w').write(s)
g='crates/geom/src/surfaces/screw_fit.rs'
sub(g,'mod bend;','''/// Review mutants: whether the run plants fault `n`.
pub fn planted(n: u32) -> bool {
    static AT: OnceLock<u32> = OnceLock::new();
    *AT.get_or_init(|| std::env::var("MUT").ok().and_then(|x| x.parse().ok()).unwrap_or(0)) == n
}
mod bend;''')
st='crates/geom-brep/src/screw_stand.rs'
M='geom::surfaces::screw_fit::planted'
sub(st,'let gap = (other.0 - wall.1).max(wall.0 - other.1) - slack;',f'let gap = (other.0 - wall.1).max(wall.0 - other.1) - slack;\n    let gap = if {M}(1) {{ gap + slack + slack + T::from_f64(20.0 * band.escalate()) }} else {{ gap }};')
sub(st,'Sign::Negative => Heights::Shared,',f'Sign::Negative => if {M}(2) {{ Heights::Touch }} else {{ Heights::Shared }},')
sub(st,'Sign::Zero => Heights::Touch,',f'Sign::Zero => if {M}(3) {{ Heights::Shared }} else {{ Heights::Touch }},')
sub(st,'Ok(if columns.is_empty() {',f'if {M}(5) {{ columns.pop(); }}\n        if {M}(6) {{ for c in &mut columns {{ c.u = c.u + Self::bound(2.0e-8); }} }}\n        if {M}(7) {{ for c in &mut columns {{ c.across *= 10.0; }} }}\n        Ok(if columns.is_empty() {{')
sub(st,'    let kept = runs.into_iter().filter(|r| r.0 < r.1);',f'    if {M}(19) {{ runs.pop(); }}\n    let kept = runs.into_iter().filter(|r| r.0 < r.1);')
sr='crates/geom-brep/src/ssi/square_row.rs'
sub(sr,'let sup = max_bound(off_round, off_wall);',f'let off_round = if {M}(8) {{ 0.0 }} else {{ off_round }};\n    let sup = max_bound(off_round, off_wall);')
sub(sr,'let certificate = SsiCertificate {\n        samples: 0,\n        on_locus_max: sup,\n        hull_sup: sup,\n        tube: SsiTube::WholeChart,\n        tube_transversality: certified_lo(across.value()),',f'let pad = if {M}(9) {{ 0.0 }} else {{ pad }};\n    let certificate = SsiCertificate {{\n        samples: 0,\n        on_locus_max: sup,\n        hull_sup: sup,\n        tube: SsiTube::WholeChart,\n        tube_transversality: certified_lo(across.value()),',1) if False else None
s=open(sr).read()
i=s.index('pub(crate) fn column_limbs'); j=s.index('    let certificate = SsiCertificate {',i)
s=s[:j]+f'    let pad = if {M}(9) {{ 0.0 }} else {{ pad }};\n'+s[j:]; open(sr,'w').write(s)
q='crates/topo/src/props/quad_lane.rs'
sub(q,'(sides[k].way != sides[lowest].way, rect)',f'({M}(10) || sides[k].way != sides[lowest].way, rect)')
sub(q,'let turn = if sides[lowest].way == Way::WithChannel {',f'let turn = if (sides[lowest].way == Way::WithChannel) != {M}(11) {{')
sub(q,'let defect = walk.defect(surface, &jumps);\n    let parts',f'let defect = if {M}(12) {{ 0.0 }} else {{ walk.defect(surface, &jumps) }};\n    let parts')
c='crates/topo/src/solid_contain.rs'
sub(c,'let Some(far) = (faces.iter().map(|&f| reach(f)))',f'let Some(far) = (faces.iter().filter(|&&f| !{M}(13) || wall(f).is_some()).map(|&f| reach(f)))')
sub(c,'let clear = past_a_screws_faces(body, faces, q, band);',f'let clear = !{M}(14) && past_a_screws_faces(body, faces, q, band);')
sub(c,'if stands_past(off.dot(out) - far, band) {',f'let far = if {M}(15) {{ far - T::from_f64(3.0e-6) }} else {{ far }};\n        if stands_past(off.dot(out) - far, band) {{')
w='crates/geom-brep/src/curve_face/composite/walk.rs'
sub(w,'if !matches!(read(end_value(end?, at_start)), Reading::Near(_)) {',f'if {M}(16) || !matches!(read(end_value(end?, at_start)), Reading::Near(_)) {{')
sub(w,'let thin = |p: &Piece<T>| p.shadow.1',f'let thin = |p: &Piece<T>| !{M}(17) && p.shadow.1')
r='crates/topo/src/boolean/reduce.rs'
sub(r,'Ok(Heights::Touch) if matches!(stand, ScrewStand::Crosses) => {',f'Ok(Heights::Touch) if {M}(18) || matches!(stand, ScrewStand::Crosses) => {{')
sub(r,'Some(AgainstScrew::Boundary) => column_of((y, face), edge).is_some(),',f'Some(AgainstScrew::Boundary) => !{M}(4) && column_of((y, face), edge).is_some(),')
sub(r,'            heights: cover.range_along(stated.screw.frame.axis()),\n            row,',f'            heights: cover.range_along(stated.screw.frame.axis()),\n            row: if {M}(20) {{ None }} else {{ row }},')
o='crates/geom-brep/src/offset_meters.rs'
sub(o,'let point = |x: f64| Interval::from_bounds(x, x);\n    // A wall that does not bend',f'let bend = if {M}(21) {{ bend / 1000.0 }} else {{ bend }};\n    let point = |x: f64| Interval::from_bounds(x, x);\n    // A wall that does not bend')
k='crates/geom-brep/src/screw_contact.rs'
sub(k,'wall.along_column(at, bracket(apart)?.ends()?.hi())?',f'{{ let x = wall.along_column(at, bracket(apart)?.ends()?.hi())?; if {M}(22) {{ -x }} else {{ x }} }}')
