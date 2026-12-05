import sys, pathlib
M = {
 "M1-fan-meeting-drops-on": ("crates/topo/src/boolean/fan.rs",
   "        verdict.on(fa, fb)\n    });", "        let _ = (fa, fb);\n        verdict\n    });"),
 "M2-recl-drops-on": ("crates/topo/src/boolean/recl.rs",
   "super::fan::Coincident::Glued(verdict) => verdict.on(sa.face, sb.face),",
   "super::fan::Coincident::Glued(verdict) => verdict,"),
 "M4-of-result-checks-decided-pair-only": ("crates/topo/src/boolean/ops.rs",
   """                            let used = match side {
                                Operand::A => glue.used_on((a, f), (b, pair.b)),
                                Operand::B => glue.used_on((a, pair.a), (b, f)),
                            };""",
   """                            let _ = (f, side);
                            let used = glue.used_on((a, pair.a), (b, pair.b));"""),
 "M6-lineage-takes-the-accumulations-key": ("crates/topo/src/boolean/nary.rs",
   "                into.insert((member, worn.surface));",
   "                let _ = worn;\n                into.insert((member, face.surface));"),
 "M7-key-check-skips-the-second-seat": ("crates/topo/src/boolean/carrier_pair/verdict.rs",
   "(read(a, fa, &self.sides[0]) && read(b, fb, &self.sides[1])).then_some(CarrierUse {",
   "(read(a, fa, &self.sides[0]) && (read(b, fb, &self.sides[1]) || true)).then_some(CarrierUse {"),
 "M8-key-check-ignores-the-record": ("crates/topo/src/boolean/carrier_pair/verdict.rs",
   """            side.faces.contains(&face)
                && body
                    .get_face(face)
                    .is_some_and(|f| f.surface == side.record)""",
   """            side.faces.contains(&face) && body.get_face(face).is_some()"""),
 "M9-split-mint-unchecked": ("crates/topo/src/splitting/parallel_face.rs",
   "if star.vertex != reach.vertex || sector.face != reach.face {",
   "if false && (star.vertex != reach.vertex || sector.face != reach.face) {"),
 "MG-glue-reread-forced-true": ("crates/topo/src/boolean/glue.rs",
   "if census.moved.len() == 1 && census.moved.contains(&census.decided_face((fa, fb))) {",
   "if true || (census.moved.len() == 1 && census.moved.contains(&census.decided_face((fa, fb)))) {"),
 "M10-glued-use-skips-on-a-failed-check": ("crates/topo/src/boolean/mod.rs",
   """        Some(glue.used_on(a, b).unwrap_or_else(|| {
            unreachable!(
                "the verdict the glue read on {key:?} is no use on those faces as they stand"
            )
        }))""",
   "        glue.used_on(a, b)"),
 "M11-run-token-gives-every-record-the-first-reading": ("crates/topo/src/one_record.rs",
   "                faces: [kept_face, f],\n                records: [worn(kept_face)?, worn(f)?],",
   "                faces: [kept_face, records[0].1],\n                records: [worn(kept_face)?, worn(records[0].1)?],"),
}
name = sys.argv[1]
path, old, new = M[name]
p = pathlib.Path(path); s = p.read_text()
assert s.count(old) == 1, (name, s.count(old))
p.write_text(s.replace(old, new))
