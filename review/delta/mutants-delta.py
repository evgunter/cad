import sys
root='/home/user/rv/delta/crates/topo/src/'
V='boolean/carrier_pair/verdict.rs'
KC='(read(a, fa, &self.sides[0]) && read(b, fb, &self.sides[1])).then_some(CarrierUse {'
M={
 # seat 0 keeps membership only; seat 1 keeps record only
 'kc-m0-r1': (V,KC,'(self.sides[0].faces.contains(&fa) && a.get_face(fa).is_some() && b.get_face(fb).is_some_and(|f| f.surface == self.sides[1].record) && { let _ = &read; true }).then_some(CarrierUse {'),
 # seat 0 keeps record only; seat 1 keeps membership only
 'kc-r0-m1': (V,KC,'(a.get_face(fa).is_some_and(|f| f.surface == self.sides[0].record) && self.sides[1].faces.contains(&fb) && b.get_face(fb).is_some() && { let _ = &read; true }).then_some(CarrierUse {'),
 'moved-A-arm-decided-only': ('boolean/ops.rs','            Operand::A => glue.used_on((a, f), (b, fb)),','            Operand::A => { let _ = f; glue.used_on((a, fa), (b, fb)) }'),
 'shell-mixed-unseen': ('boolean/shell_witness.rs','Some(first) if read.all(|x| x.aligned() == first.aligned()) => Ok(first),','Some(first) if read.all(|x| { let _ = x; true }) => Ok(first),'),
 'shell-mutual-unseen': ('boolean/shell_witness.rs','if partner == at_rest && theirs.aligned() == verdict.aligned()','if partner == at_rest && { let _ = (theirs, verdict); true }'),
 'census-curved-opposed-kept': ('census.rs','            if !verdict.aligned() {\n                continue;\n            }\n            let margin = verdict.margin();','            let margin = verdict.margin();'),
 'wall-graze-escalation-arm': ('splitting/rules.rs','                    .map_err(|diag| refuse(SectorReading::Escalated(diag)))?;\n                if material != side {','                    .unwrap_or_else(|diag| { let _ = (&refuse, diag); unreachable!("MUTANT wall_graze arm") });\n                if material != side {'),
 'glued-use-order': ('boolean/mod.rs','        let (a, b) = if o1 == Operand::A {\n            ((b1, f1), (b2, f2))','        let (a, b) = if o1 == Operand::A || true {\n            ((b1, f1), (b2, f2))'),
 'given-arm-always': (V,'Glued::Given { aligned } => (a.get_face(fa).is_some() && b.get_face(fb).is_some())','Glued::Given { aligned } => ({ let _ = (a, b); true })'),
 'read-extends-wrong-seat': (V,'sides[side.index()].faces.extend(moved.iter().copied());','sides[1 - side.index()].faces.extend(moved.iter().copied());'),
 'given-class-flipped-unread': ('boolean/mod.rs','Origin::Given(_) => self.class().aligned().map(OneCarrierGlue::given_unread),','Origin::Given(_) => self.class().aligned().map(|x| OneCarrierGlue::given_unread(!x)),'),
}
M.update({
 'kc-s0-membership-dropped': (V,KC,'(a.get_face(fa).is_some_and(|f| f.surface == self.sides[0].record) && read(b, fb, &self.sides[1])).then_some(CarrierUse {'),
 'kc-s1-membership-dropped': (V,KC,'(read(a, fa, &self.sides[0]) && b.get_face(fb).is_some_and(|f| f.surface == self.sides[1].record)).then_some(CarrierUse {'),
 'kc-s0-record-dropped': (V,KC,'(self.sides[0].faces.contains(&fa) && a.get_face(fa).is_some() && read(b, fb, &self.sides[1])).then_some(CarrierUse {'),
 'kc-s1-record-dropped': (V,KC,'(read(a, fa, &self.sides[0]) && self.sides[1].faces.contains(&fb) && b.get_face(fb).is_some()).then_some(CarrierUse {'),
})
for name in sys.argv[1:]:
    f,old,new=M[name]; p=root+f; s=open(p).read(); assert s.count(old)==1,(name,s.count(old)); open(p,'w').write(s.replace(old,new))
