#!/usr/bin/env python3
"""The fix pass's mutants, each planted alone on the merged head: python3 mutants.py <name>, run from anywhere;
the tree is restored with `git checkout -- crates/topo/src`. Not product code."""

import sys

root='/home/user/cad/crates/topo/src/'
V='boolean/carrier_pair/verdict.rs'
M={
 'keycheck-always': (V,'(read(a, fa, &self.sides[0]) && read(b, fb, &self.sides[1])).then_some(CarrierUse {','{ let _ = read; true }.then_some(CarrierUse {'),
 'keycheck-no-membership': (V,'            side.faces.contains(&face)\n                && body','            true\n                && body'),
 'keycheck-no-record': (V,'''                    .is_some_and(|f| f.surface == side.record)''','''                    .is_some()'''),
 'keycheck-first-seat-only': (V,'(read(a, fa, &self.sides[0]) && read(b, fb, &self.sides[1])).then_some(CarrierUse {','(read(a, fa, &self.sides[0]) && (read(b, fb, &self.sides[1]) || true)).then_some(CarrierUse {'),
 'region-not-the-read-one': (V,'            region: extent.reach,','            region: geom_brep::ExtentBall::point(extent.reach.center()),'),
 'on-checks-nothing': (V,'        if self.faces != [fa, fb] {','        if false && self.faces != [fa, fb] {'),
 'fan-drops-on': ('boolean/fan.rs','        verdict.on(fa, fb)\n','        let _ = (fa, fb);\n        verdict\n'),
 'recl-drops-on': ('boolean/recl.rs','super::fan::Coincident::Glued(verdict) => verdict.on(sa.face, sb.face),','super::fan::Coincident::Glued(verdict) => verdict,'),
 'settled-restates': ('boolean/mod.rs','                let verdict = glue.used_on((a, fa), (b, fb)).unwrap_or_else(|| {','                let verdict = CarrierUse::from_aligned_for_mutant(glue.aligned(), fa, fb); let _ = (|| {'),
 'glued-use-restates': ('boolean/mod.rs','        Some(glue.used_on(a, b).unwrap_or_else(|| {','        return Some(CarrierUse::from_aligned_for_mutant(glue.aligned(), a.1, b.1));\n        Some(glue.used_on(a, b).unwrap_or_else(|| {'),
 'glued-use-none': ('boolean/mod.rs','        Some(glue.used_on(a, b).unwrap_or_else(|| {','        return glue.used_on(a, b);\n        Some(glue.used_on(a, b).unwrap_or_else(|| {'),
 'of-result-decided-only': ('boolean/ops.rs','            Operand::B => glue.used_on((a, fa), (b, f)),','            Operand::B => { let _ = f; glue.used_on((a, fa), (b, fb)) }'),
 'mg-reread-forced': ('boolean/glue.rs','if census.moved.len() == 1 && census.moved.contains(&census.decided_face((fa, fb))) {','if true || census.moved.len() == 1 && census.moved.contains(&census.decided_face((fa, fb))) {'),
 'run-retires-one': ('one_record.rs','            .filter(|&&((k, _), _)| k != kept.0)','            .filter(|&&((k, _), _)| k != kept.0)\n            .take(1)'),
}
f, old, new = M[sys.argv[1]]
p = root + f
s = open(p).read()
assert s.count(old) == 1, (sys.argv[1], s.count(old))
s = s.replace(old, new)
if "from_aligned_for_mutant" in new:
    v = root + V
    t = open(v).read()
    t=t.replace('impl CarrierUse {','impl CarrierUse {\n    pub(in crate::boolean) fn from_aligned_for_mutant(aligned: bool, a: FaceKey, b: FaceKey) -> Self { Self { aligned, faces: [a, b] } }',1)
    open(v,'w').write(t)
open(p,'w').write(s)
