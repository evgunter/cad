import sys
INJ='crates/topo/src/injective.rs'
VAL='crates/topo/src/validate.rs'
EXT='crates/geom-brep/src/extent.rs'
EDC='crates/editor-core/src/clearance.rs'
M={
 'second_bare':[(EDC,'Ok(w) if strict_same => match facts(w, body_b.body()) {','Ok(w) if false && strict_same => match facts(w, body_b.body()) {')],
 'lesser_to_greater':[(INJ,"Some(of(x)?.min(of(y)?))","Some(of(x)?.max(of(y)?))")],
 'sum_to_one_sine':[(INJ,"parts([ra, rb], &psi, extent, band)","parts([ra], &psi, extent, band)")],
 'no_ratio':[(INJ,"(extent, psi.lipschitz())","(extent, Some(at(1.0)))")],
 'seam_as_crease':[(INJ,".all(|(_, class)| matches!(class, None | Some(crate::EdgeClass::Crease(_))));",".all(|(_, class)| matches!(class, None | Some(crate::EdgeClass::Crease(_) | crate::EdgeClass::Seam)));")],
 'end_as_crease':[(INJ,".find(|(_, class)| matches!(class, Some(crate::EdgeClass::End(_))))",".find(|(_, class)| matches!(class, Some(crate::EdgeClass::End(_))) && false)"),
                  (INJ,".all(|(_, class)| matches!(class, None | Some(crate::EdgeClass::Crease(_))));",".all(|(_, class)| matches!(class, None | Some(crate::EdgeClass::Crease(_) | crate::EdgeClass::End(_))));")],
 'turn_off':[(INJ,"Some(read_turn) if read_turn == *turn => {}","Some(read_turn) if read_turn == *turn || true => {}")],
 'turn_unreadable_certifies':[(INJ,"match turn_read(&psi, sep, read.side()) {","match turn_read(&psi, sep, read.side()).or(Some(*turn)) {")],
 'turn_every_cell':[(INJ,"if !p.zero.along(*edge) {","if false && !p.zero.along(*edge) {")],
 'turn_first_edge_only':[(INJ,"for (edge, class) in &classes {","for (edge, class) in classes.iter().take(1) {")],
 'along_not_past':[(INJ,"Self::Curve(_, c) => on(&c.along),","Self::Curve(_, c) => c.past.is_none() && on(&c.along),")],
 'factless_not_refused':[(INJ,"if piece.boundary.facts.is_none() {","if false && piece.boundary.facts.is_none() {")],
 'pole_any_vertex':[(INJ,"if !b.facts.as_ref().is_some_and(|f| f.singular.contains(&v)) {","if false {")],
 'stations_upper':[(EXT,"at.range_about(around).0)","at.range_about(around).1)")],
 'facts_not_carried':[(VAL,"facts: std::sync::Arc::clone(&self.facts),","facts: std::sync::Arc::new(crate::Tier3Facts::default()),")],
}
name=sys.argv[1]
for f,a,b in M[name]:
    s=open(f).read()
    n=s.count(a)
    assert n==1,(name,f,a,n)
    open(f,'w').write(s.replace(a,b))
print('applied',name)
