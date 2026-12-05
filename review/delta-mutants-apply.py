import sys, pathlib
R = "/tmp/claude-0/s/186654936786/scratchpad/d-tree/crates/topo/src/"
V = "boolean/carrier_pair/verdict.rs"
M = {
 "D-A-of-result-never-calls-the-moved-face-check": ("boolean/ops.rs",
   "                    used_on_every_moved_face(&glue, (a, b), (pair.a, pair.b), &census);\n", ""),
 "D-B-glued-use-keeps-the-order-asked": ("boolean/mod.rs",
   "        let (a, b) = if o1 == Operand::A {\n            ((b1, f1), (b2, f2))\n        } else {\n            ((b2, f2), (b1, f1))\n        };\n        Some(glue.used_on(a, b)",
   "        let (a, b) = ((b1, f1), (b2, f2));\n        let _ = o1;\n        Some(glue.used_on(a, b)"),
 "D-C-moved-face-check-skips-a-moving-side-A": ("boolean/ops.rs",
   "            Operand::A => glue.used_on((a, f), (b, fb)),",
   "            Operand::A => { let _ = f; glue.used_on((a, fa), (b, fb)) }"),
 "D-D-key-check-second-seat-only": (V,
   "(read(a, fa, &self.sides[0]) && read(b, fb, &self.sides[1])).then_some(CarrierUse {",
   "((read(a, fa, &self.sides[0]) || true) && read(b, fb, &self.sides[1])).then_some(CarrierUse {"),
 "D-E-given-use-on-faces-that-do-not-resolve": (V,
   "Glued::Given { aligned } => (a.get_face(fa).is_some() && b.get_face(fb).is_some())",
   "Glued::Given { aligned } => (a.get_face(fa).is_some() || b.get_face(fb).is_some() || true)"),
 "D-G-a-moved-readings-region-is-the-pairs-ball": (V,
   "            region: extent.reach,",
   "            region: match *over {\n                Over::Pair => extent.reach,\n                Over::Moved(..) => seated_extent((a, fa), (b, fb), band)\n                    .map_or(extent.reach, |pair| pair.reach),\n            },"),
 "D-I-a-run-retires-every-moved-face-under-each-record": ("one_record.rs",
   "                    .filter(|&g| self.get_face(g).is_some_and(|face| face.surface == k))",
   "                    .filter(|&g| { let _ = k; self.get_face(g).is_some() })"),
 "D-J-moved-faces-recorded-on-both-seats": (V,
   "        sides[side.index()].faces.extend(moved.iter().copied());",
   "        sides[side.index()].faces.extend(moved.iter().copied());\n        sides[1 - side.index()].faces.extend(moved.iter().copied());"),
 "D-W-wall-graze-escalation-reads-as-a-graze-against-neighbours": ("splitting/rules.rs",
   """                let (material, margin) = wall
                    .material_side()
                    .map_err(|diag| refuse(SectorReading::Escalated(diag)))?;""",
   """                let (material, margin) = wall
                    .material_side()
                    .map_err(|diag| refuse(SectorReading::GrazeAgainstNeighbours { margin: diag.margin }))?;"""),
}
path, old, new = M[sys.argv[1]]
p = pathlib.Path(R + path); s = p.read_text()
assert s.count(old) == 1, (sys.argv[1], s.count(old))
p.write_text(s.replace(old, new))
